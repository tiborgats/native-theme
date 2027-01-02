//! The showcase's state, theme switching, and the view that renders it.

use gpui::{
    Action, App, Context, Decorations, Entity, FocusHandle, Hsla, ImageSource, IntoElement,
    KeyBinding, ParentElement, Pixels, Render, SharedString, Styled, Subscription, Task, Window,
    actions, div, prelude::*,
};
use gpui_base::LayoutDirection;
use gpui_component::{
    ActiveTheme, IconName, IconNamed as _, ResizableState,
    attachment::AttachmentStatus,
    carousel::CarouselState,
    color_picker::ColorPickerState,
    command::CommandState,
    diff::{DiffFile, DiffState},
    grid_layout::{GridArea, GridLayoutState},
    input::{
        EditorState, InlineToken, InputState, NumberInputEvent, OtpState, StepAction, TextareaState,
    },
    list::ListState,
    message_scroller::MessageScrollerState,
    searchable_list::{SearchableListDelegate, SearchableListItem, SearchableVec},
    setting::SettingsState,
    slider::{SliderEvent, SliderState},
    speech::SpeechState,
    table::{Column, TableEvent},
    theme::Theme,
    time_field::TimeFieldState,
    tree::{TreeItem, TreeState},
    v_flex,
};
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::Duration;

use native_theme::detect::{system_icon_set, system_icon_theme};
use native_theme::icons::IconSet;
use native_theme::icons::{
    AnimatedIcon, FreedesktopLoader, IconData, IconRole, IconSetChoice, TransformAnimation,
    default_icon_choice, list_freedesktop_themes, load_icon_indicator,
};
#[cfg(any(test, feature = "watch"))]
use native_theme::watch::UnwatchedSettings;
use native_theme::{Contrast, Direction, MotionPreference, Palette, Preset, Scheme, ThemeContext};
#[cfg(feature = "svg-rasterize")]
use native_theme_gpui::icons::{ThemeIcons, WidgetIcons, WidgetIconsReport};
use native_theme_gpui::icons::{animated_frames_to_image_sources_for, to_image_source};
use native_theme_gpui::{AccessibilityPreferences, ActiveNativeTheme as _};
use native_theme_showcase_support::{rows, title_bar};

use crate::chrome;
use crate::elements;
use crate::info::InfoRegistry;
use crate::inspector::{Inspector, PanelLook};
use crate::speech::{SilentRecognizer, SyntheticAudio};
use crate::support::{
    CAROUSEL_SLIDES, ChatMessage, ChromeIcon, DIFF_SAMPLE, DialogIcons, EDITOR_SAMPLE, GPUI_ICONS,
    GRID_LAYOUT_ITEMS, IconEntry, IconMask, IconSource, PresetDelegate, SampleIcon,
    SampleListDelegate, SampleTableDelegate, SampleTableState, SharedDialogIcons, h_row,
    initial_chat_messages, load_all_icons, load_gpui_icons, parse_icon_set_choice, release_sources,
    role_for_gpui_icon, role_icon_masks,
};
use crate::{
    CHROME_CLIENT_AREA, CONTENT_ALERT, CONTENT_PANEL, CONTENT_SCROLL, LEFT_PANEL_WIDTH, PAGE_ROOT,
    POINTER_SHIELD, Page, demo,
};

/// gpui-component's mode for the showcase's light/dark flag.
fn gpui_theme_mode(is_dark: bool) -> gpui_component::theme::ThemeMode {
    if is_dark {
        gpui_component::theme::ThemeMode::Dark
    } else {
        gpui_component::theme::ThemeMode::Light
    }
}

/// The accessibility preferences of `ctx`, as the connector reads a 0.8.0
/// theme's context back as them (`NativeTheme::accessibility`;
/// docs/archive/v0.8.0-spec.md §5, the table of homes: `reduce_motion` is a motion
/// other than `Full`, `high_contrast` a contrast other than `Normal`).
fn preferences_of(ctx: &ThemeContext) -> AccessibilityPreferences {
    let mut prefs = AccessibilityPreferences::DEFAULT.clone();
    prefs.text_scaling_factor = ctx.text_scale;
    prefs.reduce_motion = ctx.motion != MotionPreference::Full;
    prefs.high_contrast = ctx.contrast != Contrast::Normal;
    prefs.reduce_transparency = ctx.reduced_transparency;
    prefs
}

/// The colour `color` as the icon loaders draw it, its 8-bit sRGB channels.
fn loader_colour(color: native_theme::Color) -> native_theme::Color {
    let [r, g, b, a] = color.to_srgb8();
    native_theme::Color::from_srgb8(r, g, b, a)
}

// ---------------------------------------------------------------------------
// Actions (showcase-app spec §2.2)
// ---------------------------------------------------------------------------
//
// One action backs a menu item, its key binding, a toolbar button or a
// status-bar toggle, and a command-palette entry, where each has one.

actions!(
    showcase,
    [
        Quit,
        ToggleSidePanel,
        OpenCommandPalette,
        ReloadTheme,
        OpenPreferences,
        OpenAbout
    ]
);

// The rows the macOS menu bar's app, File and Window menus add
// (`chrome::macos_menus`), each with the HIG's key (`macos_bindings`):
// gpui offers them as calls, not as menu items of its own.

actions!(
    showcase,
    [
        /// Hide the application (`App::hide`): the app menu's Hide ⌘H.
        Hide,
        /// Hide the other applications (`App::hide_other_apps`): the app
        /// menu's Hide Others ⌥⌘H.
        HideOthers,
        /// Show the other applications again (`App::unhide_other_apps`): the
        /// app menu's Show All.
        ShowAll,
        /// Close the window: File's Close ⌘W. The showcase has one window,
        /// so this quits, as the title bar's X does (`demo::title_bar`).
        CloseWindow,
        /// Minimize the active window (`Window::minimize_window`): the
        /// Window menu's Minimize ⌘M.
        Minimize,
        /// Zoom the active window (`Window::zoom_window`): the Window
        /// menu's Zoom.
        Zoom
    ]
);

/// Show the page at this position of [`Page::ALL`].
///
/// `no_json`: gpui builds an action from JSON only for a keymap file, which
/// the showcase does not read; its menus and key bindings hold the value
/// itself (gpui action.rs, `Action`).
#[derive(Clone, PartialEq, Debug, Action)]
#[action(namespace = showcase, no_json)]
pub(crate) struct ShowPage(pub usize);

/// Install a colour mode, as the theme settings' colour-mode Select does.
#[derive(Clone, PartialEq, Debug, Action)]
#[action(namespace = showcase, no_json)]
pub(crate) struct SetColorMode(pub AppColorMode);

/// Install the preset of this key, as the theme settings' preset switch
/// does, and show it chosen there.
#[derive(Clone, PartialEq, Debug, Action)]
#[action(namespace = showcase, no_json)]
pub(crate) struct SetPreset(pub SharedString);

/// Bind the showcase's keys (showcase-app spec §2.2) and quit on [`Quit`].
///
/// The bindings take gpui's `secondary` modifier, Cmd on macOS and Ctrl
/// elsewhere (gpui keystroke.rs:158-168), as gpui-component's own do,
/// so the menus show each platform's own shortcut.
///
/// Each is built by [`load`], through `KeyBinding::load`, which resolves
/// `secondary` with gpui's runtime OS (gpui keymap/binding.rs:51-68)
/// and returns a parse error, where gpui-pre 0.3.12's `KeyBinding::new`
/// panics on one (keymap/binding.rs:32-47): a binding that does not parse
/// is left out, and no binding can panic. `load` also maps each key
/// through the platform's keyboard mapper, which on Windows round-trips the
/// key through the current keyboard layout (gpui_platform_windows
/// keyboard.rs:39-87, :139-145).
///
/// `Quit` is handled here, for the whole application, so it quits whatever
/// has the focus; the actions that change the showcase are handled around
/// the whole window, view and overlays, by `host::ShowcaseHost`, which this
/// registers before any window opens.
///
/// On macOS it also binds and handles the rows the system menu bar's app,
/// File and Window menus add (`chrome::macos_menus`, [`macos_bindings`]).
pub(crate) fn init(cx: &mut App) {
    let bindings: Vec<KeyBinding> = [
        load("secondary-q", Box::new(Quit), cx),
        load("secondary-b", Box::new(ToggleSidePanel), cx),
        load("secondary-k", Box::new(OpenCommandPalette), cx),
        load("secondary-,", Box::new(OpenPreferences), cx),
    ]
    .into_iter()
    .flatten()
    .collect();
    cx.bind_keys(bindings);
    cx.on_action(|_: &Quit, cx| quit(cx));
    if cfg!(target_os = "macos") {
        let mac = macos_bindings(cx);
        cx.bind_keys(mac);
        cx.on_action(|_: &Hide, cx| cx.hide());
        cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
        cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
        cx.on_action(|_: &CloseWindow, cx| quit(cx));
        cx.on_action(|_: &Minimize, cx| {
            on_active_window(cx, |window| window.minimize_window());
        });
        cx.on_action(|_: &Zoom, cx| on_active_window(cx, |window| window.zoom_window()));
    }
    crate::host::register(cx);
}

/// The keys of the macOS menu bar's own rows (Apple's HIG, *The menu bar*):
/// ⌘H Hide, ⌥⌘H Hide Others, ⌘M Minimize and ⌘W Close, which the rows show
/// beside their titles. Show All and Zoom have none.
///
/// Built by [`load`], as [`init`]'s are, so a key that does not parse is
/// left out rather than panicking in `KeyBinding::new`.
pub(crate) fn macos_bindings(cx: &App) -> Vec<KeyBinding> {
    [
        load("cmd-h", Box::new(Hide), cx),
        load("alt-cmd-h", Box::new(HideOthers), cx),
        load("cmd-m", Box::new(Minimize), cx),
        load("cmd-w", Box::new(CloseWindow), cx),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The binding of `keys` to `action` in every context, or `None`, with one
/// stderr line, where `keys` does not parse: the binding is left out, with
/// no fallback key.
fn load(keys: &str, action: Box<dyn Action>, cx: &App) -> Option<KeyBinding> {
    match KeyBinding::load(keys, action, None, false, None, cx) {
        Ok(binding) => Some(binding),
        Err(error) => {
            eprintln!("showcase: the key binding {keys:?} did not parse: {error:?}");
            None
        }
    }
}

/// Run `act` on the active window, where there is one: the Window menu acts
/// on the window in front.
fn on_active_window(cx: &mut App, act: impl FnOnce(&mut Window)) {
    if let Some(window) = cx.active_window() {
        let _ = window.update(cx, |_, window, _| act(window));
    }
}

/// Quit the showcase: take the focus off every field, let the windows paint
/// that, close them, then quit the application.
///
/// A focused text field hands the platform window, at paint, an input handler
/// holding its state (gpui-base's `InputBaseState`), and the platform window
/// keeps the last frame's handler. `App::quit`, or closing the window in the
/// same tick, leaves that handle to outlive the application, which gpui's
/// leak detector (on in the showcase's build: the dev-dependency's
/// `test-support` enables `leak-detection`) reports by panicking — as the
/// Basic page's focused field did on the Windows screenshot runner, whose
/// quit drops the application. Blurring, then letting a frame paint with no
/// focused field, replaces the handler before the windows go; each step
/// waits [`QUIT_SETTLE`].
pub(crate) fn quit(cx: &mut App) {
    for window in cx.windows() {
        let _ = window.update(cx, |_, window, cx| {
            window.blur(cx);
            window.refresh();
        });
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(QUIT_SETTLE).await;
        cx.update(|cx| {
            for window in cx.windows() {
                let _ = window.update(cx, |_, window, _| window.remove_window());
            }
        });
        cx.background_executor().timer(QUIT_SETTLE).await;
        cx.update(|cx| cx.quit());
    })
    .detach();
}

/// How long [`quit`] waits between its steps: for the windows to paint a frame
/// with no focused field, then for the platform to take the closed windows
/// down. Six frames at 60 Hz; not a platform value.
const QUIT_SETTLE: std::time::Duration = std::time::Duration::from_millis(100);

// ---------------------------------------------------------------------------
// Color mode (light / dark / system)
// ---------------------------------------------------------------------------

/// The colour-mode Select's rows, the Theme menu's and the command
/// palette's modes: the shared crate's, which `--variant` names
/// (`cli::color_mode`).
pub(crate) use native_theme_showcase_support::cli::ColorModeChoice as AppColorMode;

/// A drop-down's state: the connector's `widgets::DropDownState` where the
/// theme-drawn widgets are built, gpui-component's `SelectState` otherwise.
#[cfg(feature = "widgets")]
pub(crate) type ChoiceState<D> = native_theme_gpui::widgets::DropDownState<D>;
/// A drop-down's state: the connector's `widgets::DropDownState` where the
/// theme-drawn widgets are built, gpui-component's `SelectState` otherwise.
#[cfg(not(feature = "widgets"))]
pub(crate) type ChoiceState<D> = gpui_component::select::SelectState<D>;

/// The preset switch's state: the connector's `widgets::DropDownState`
/// where the theme-drawn widgets are built, gpui-component's
/// `ComboboxState` otherwise.
#[cfg(feature = "widgets")]
pub(crate) type PresetState = native_theme_gpui::widgets::DropDownState<PresetDelegate>;
/// The preset switch's state: the connector's `widgets::DropDownState`
/// where the theme-drawn widgets are built, gpui-component's
/// `ComboboxState` otherwise.
#[cfg(not(feature = "widgets"))]
pub(crate) type PresetState = gpui_component::combobox::ComboboxState<PresetDelegate>;

/// The value of a row of `D`.
type RowValue<D> = <<D as SearchableListDelegate>::Item as SearchableListItem>::Value;

/// A drop-down's state over `delegate`, the row at `selected` chosen.
fn choice_state<D: SearchableListDelegate>(
    delegate: D,
    selected: Option<usize>,
    window: &mut Window,
    cx: &mut Context<Showcase>,
) -> Entity<ChoiceState<D>> {
    let at = selected.map(|row| gpui_component::IndexPath::default().row(row));
    #[cfg(feature = "widgets")]
    let state = cx.new(|cx| ChoiceState::new(delegate, at.into_iter().collect(), window, cx));
    #[cfg(not(feature = "widgets"))]
    let state = cx.new(|cx| ChoiceState::new(delegate, at, window, cx));
    state
}

/// Runs `f` with the value of each row chosen in `state`.
fn on_choice<D: SearchableListDelegate>(
    state: &Entity<ChoiceState<D>>,
    window: &mut Window,
    cx: &mut Context<Showcase>,
    f: impl Fn(&mut Showcase, &RowValue<D>, &mut Window, &mut Context<Showcase>) + 'static,
) {
    #[cfg(feature = "widgets")]
    cx.subscribe_in(
        state,
        window,
        move |this, _, event: &native_theme_gpui::widgets::DropDownEvent<D>, window, cx| {
            let native_theme_gpui::widgets::DropDownEvent::Change(values) = event;
            if let Some(value) = values.first() {
                f(this, value, window, cx);
            }
        },
    )
    .detach();
    #[cfg(not(feature = "widgets"))]
    cx.subscribe_in(
        state,
        window,
        move |this, _, event: &gpui_component::select::SelectEvent<D>, window, cx| {
            if let gpui_component::select::SelectEvent::Confirm(Some(value)) = event {
                f(this, value, window, cx);
            }
        },
    )
    .detach();
}

/// Whether the window's title bar is given the theme's mode and an
/// activation of the window reads the settings no event reports: both are
/// Windows' alone, and elsewhere an activation does nothing. A self-test
/// takes Windows' path on every host.
const ON_WINDOWS: bool = cfg!(any(target_os = "windows", test));

// ---------------------------------------------------------------------------
// Main view
// ---------------------------------------------------------------------------

pub(crate) struct Showcase {
    /// The theme settings' preset switch (unstated-sizes spec §3.3).
    pub(crate) preset_combobox: Entity<PresetState>,
    /// The key of the installed theme: `default`, the desktop's own, or a
    /// preset's. Set once a theme installs, so a theme that fails to load
    /// leaves the one still installed named.
    pub(crate) current_theme_name: String,
    /// The platform preset the "default" theme is built on, which the preset
    /// switch's `default` row and the status bar both name
    /// (`Showcase::default_label`): the preset of the desktop's settings as
    /// the 0.8.0 model read them (`native_theme_gpui::Theme::preset_id`), or
    /// `Preset::detect` where they could not be read.
    pub(crate) default_preset: String,
    /// The desktop's settings as the 0.8.0 model reads them
    /// (`native_theme_gpui::Theme::from_system`), the OS's preferences in its context:
    /// what `default` installs, and the context every theme is resolved in
    /// starts from (`Showcase::context`). A colour-mode switch under
    /// `default` resolves them in its other scheme without reading the OS
    /// again, which only a reload (Reload System Theme, the theme watcher)
    /// does. `None` before a read; a failed read is kept as its error, as a
    /// read that succeeded is, until a reload reads again
    /// (`reload_system_theme`).
    pub(crate) system: Option<Result<native_theme::Theme, String>>,
    /// The palette chosen in the theme settings' palette Select, laid over
    /// whichever theme is installed: a name of `Palette::BUNDLED_NAMES`, or
    /// `None`, the theme's own colours.
    pub(crate) palette: Option<&'static str>,
    /// The theme settings' palette Select.
    pub(crate) palette_select: Entity<ChoiceState<SearchableVec<SharedString>>>,
    /// Re-installs the theme when the Preferences sheet changes a
    /// preference (`demo::PreferenceOverrides`) or the layout direction
    /// (`demo::set_layout_direction`), so the theme is resolved again for
    /// the context they make.
    _preferences: Subscription,
    /// Re-installs the theme when the window's display scale changes, so
    /// it is resolved again at that scale (`ThemeContext::display_scale`).
    _display_scale: Subscription,
    pub(crate) is_dark: bool,
    pub(crate) color_mode: AppColorMode,
    /// The installed theme's body text style (`typography.body`), which the
    /// status bar and the inspector name; before a theme installs,
    /// `TextStyle::default()`, which states nothing.
    pub(crate) original_font: native_theme::TextStyle,
    /// The installed theme's monospace text style (`typography.monospace`),
    /// as `original_font` is its body's.
    pub(crate) original_mono_font: native_theme::TextStyle,

    pub(crate) active_page: Page,
    /// Whether the side panel -- the theme settings and the inspector -- is
    /// shown (showcase-layout S4).
    pub(crate) side_panel_visible: bool,
    /// The window's resizable group's state, owned here so a change of its
    /// arrangement can start it afresh (`Showcase::rearrange`).
    body_layout: Entity<ResizableState>,
    /// The layout direction that state's panels are arranged in.
    body_direction: LayoutDirection,
    /// The side panel's width, as dragged, less the strip it keeps clear for
    /// the splitter (`demo::side_panel_strip`), which it takes again when it
    /// leaves the group and comes back.
    side_panel_width: Pixels,

    /// Where the showcase's widgets report their info (showcase-app spec §4).
    pub(crate) info_ui: Entity<InfoRegistry>,
    /// The application's menus as the showcase draws them, with their
    /// keyboard (`demo::MenuBar`).
    pub(crate) menus: Entity<demo::MenuBar>,
    /// Where the content panel's page is scrolled (`support::gutter_scroll`).
    pub(crate) content_scroll: gpui::ScrollHandle,
    /// Where the side panel's content is scrolled, where it is taller than
    /// the panel (`support::gutter_scroll`).
    pub(crate) side_panel_scroll: gpui::ScrollHandle,
    /// Where the Layout page's scroll area sample is scrolled
    /// (`demo::scroll_area`).
    pub(crate) layout_scroll: gpui::ScrollHandle,
    /// The inspector, in the side panel, which shows the info the registry
    /// settles on.
    pub(crate) inspector: Entity<Inspector>,
    /// What the inspector's Widget tab is drawn in and reads its rows' values
    /// from under the installed native theme (`PanelLook`), built once an
    /// install; `None` where none is installed, and from an install until
    /// the next frame builds it. Every install --
    /// `install_system`, `install_preset`, `demo::change_preferences`, the
    /// connector's own re-apply after a mode switch upstream -- writes the
    /// connector's `NativeTheme`, whose observer (`_native_theme`) drops it.
    pub(crate) panel_look: Option<PanelLook>,
    /// Drops `panel_look` whenever the connector's `NativeTheme` is written.
    _native_theme: Subscription,
    /// The title the status bar's hover label showed in the last frame;
    /// `None` where it showed none.
    pub(crate) status_title_drawn: Option<SharedString>,
    /// The layout of the status bar's environment text in the last frame:
    /// the text it drew, cut short with an ellipsis where the bar left it
    /// too little room (`TextLayout::text`).
    #[cfg(test)]
    pub(crate) status_environment_drawn: gpui::TextLayout,
    /// The decorations the self-tests say the window was granted. gpui's test
    /// platform grants server-side decorations whatever it is asked for (gpui
    /// platform.rs, `PlatformWindow::window_decorations`), so this is how a test
    /// reaches the client-side arm of `Showcase::frame`.
    #[cfg(test)]
    pub(crate) frame_for_test: Option<Decorations>,
    /// The appearance `Showcase::show_window_appearance` last asked gpui to
    /// give the window's own frame: gpui's test platform keeps no record of
    /// it (gpui platform.rs, `Platform::set_window_appearance`, a no-op
    /// there), so this is what the self-tests read.
    #[cfg(test)]
    pub(crate) window_appearance_asked: Option<gpui::WindowAppearance>,
    /// The accessibility preferences the self-tests say the OS has, which a
    /// preset install then reads in place of the host's
    /// (`Showcase::os_preferences`): a test cannot change the desktop's.
    /// `install_system` takes the desktop's theme, preferences and
    /// all, from its caller, so it needs none.
    #[cfg(test)]
    pub(crate) os_preferences_for_test: Option<AccessibilityPreferences>,
    /// The system icon theme's detection as the self-tests say it went,
    /// which the Icons page's label then shows in place of the host's
    /// (`Showcase::detected_icon_theme`): a test cannot change the desktop's.
    #[cfg(test)]
    pub(crate) icon_theme_detection_for_test: Option<fn() -> native_theme::Result<String>>,
    /// The command palette's query and highlighted row (showcase-app spec §2.8).
    pub(crate) palette_state: Entity<CommandState>,
    /// The view's focus, so an action dispatched with nothing else focused
    /// still reaches the handlers `render` puts on the view.
    focus_handle: FocusHandle,
    /// Takes the focus back to the view when the focused element stops being
    /// drawn -- a page's widget whose page was left keeps its handle, and
    /// gpui would dispatch from the window's root instead (gpui
    /// window.rs:6815-6823), out of the view's handlers' reach.
    _refocus: Subscription,

    /// The icons of the Overlays page's dialogs, of the chosen icon theme,
    /// set as each frame starts: gpui-component's `WindowState` root plugin
    /// builds them anew for every frame from builders that cannot borrow the
    /// view (root.rs, `WindowState::dialog_layer`), so this is how they show
    /// the icon theme installed now, not the one they opened under.
    pub(crate) dialog_icons: SharedDialogIcons,

    /// Whether a box over the whole window takes the pointer, so what is
    /// drawn does not depend on where the pointer happens to be: set for a
    /// capture (`--capture`, `--screenshot`) and a layout dump
    /// (`--dump-layout`) that hold no pointer of their own (`--pointer`).
    pub(crate) pointer_shield: bool,

    /// While held, every keystroke is stopped before gpui dispatches it, so
    /// a key the desktop hands the window types into no field and runs no
    /// binding: held for a capture (`--capture`, `--screenshot`) and a layout
    /// dump (`--dump-layout`), which record the run as it started
    /// (`CliArgs::shields_keyboard`). An interceptor runs before the keymap,
    /// the key listeners and the input handler, and a stopped keystroke
    /// reaches none of them (gpui-pre 0.3.12 `src/app.rs`,
    /// `App::intercept_keystrokes`; `src/window.rs`, `dispatch_key_event` and
    /// `dispatch_keystroke`). On macOS the system's own keys pass it: ⌘Q, ⌘W,
    /// ⌘H, ⌥⌘H and ⌘M (`crate::passes_the_shield`).
    ///
    /// Its limit: an input method's commit of more than one character is no
    /// keystroke. gpui hands it straight to the focused field's input handler
    /// (gpui-pre-linux 0.3.12 `src/linux/wayland/client.rs:2315-2337`,
    /// `CommitString`; `src/linux/wayland/window.rs:1479-1489`, `handle_ime`),
    /// with no hook ahead of the handler, so where an input method runs, the
    /// Basic page's focused field, which keeps the focus for its focus border,
    /// still takes such a commit. A one-character commit comes as a keystroke
    /// and is stopped.
    pub(crate) keyboard_shield: Option<Subscription>,

    // Basic page
    /// The Basic page's three text fields: empty with a placeholder, filled,
    /// and disabled.
    pub(crate) basic_hint_state: Entity<InputState>,
    pub(crate) basic_text_state: Entity<InputState>,
    pub(crate) basic_disabled_state: Entity<InputState>,
    /// The Basic page's drop-down, Apple chosen.
    pub(crate) basic_select: Entity<ChoiceState<SearchableVec<SharedString>>>,
    pub(crate) basic_slider_state: Entity<SliderState>,
    pub(crate) basic_radio: Option<usize>,
    /// Whether the Basic page's edit-mode switch, the checked tool button, is
    /// on: on at start, a click switches it.
    pub(crate) basic_edit: bool,
    /// The Basic page's text area: three rows, three lines of text.
    pub(crate) basic_textarea: Entity<TextareaState>,
    /// The Basic page's List: eight rows, the second selected.
    pub(crate) basic_list: Entity<ListState<SampleListDelegate>>,
    /// The selected tab of the Basic page's tab bar.
    pub(crate) basic_tab: usize,
    /// The selected segment of the Basic page's segmented control.
    pub(crate) basic_segment: usize,
    /// Whether each of the Basic page's two expanders is open.
    pub(crate) basic_expanded: [bool; 2],
    /// The Basic page's number field, at `BASIC_NUMBER`, stepping by one:
    /// gpui-component's, where the theme cannot be drawn.
    pub(crate) basic_number_state: Entity<InputState>,
    /// The same, KDE's spin box, the connector's own, where the theme is
    /// drawn: an `i32`'s range, as the iced showcase's.
    #[cfg(feature = "widgets")]
    pub(crate) basic_number_field: Entity<native_theme_gpui::widgets::NumberFieldState>,
    /// The Basic page's text field that holds the keyboard focus at start.
    pub(crate) basic_focused_state: Entity<InputState>,

    // Inputs page
    pub(crate) input_state: Entity<InputState>,
    /// The field sized by `geometry::input_height` alone.
    pub(crate) input_height_state: Entity<InputState>,
    /// The multi-line field of the Textarea demo, beside the single-line
    /// `Input` it shares a surface with.
    pub(crate) textarea_demo: Entity<TextareaState>,
    /// The Inputs page's `Select`: the same trigger as a Combobox, with the
    /// platform's font colour carried as well.
    pub(crate) select_demo: Entity<ChoiceState<SearchableVec<SharedString>>>,
    /// The Inputs page's searchable `Select`, which highlights the part of
    /// each row that matches what is typed.
    pub(crate) highlight_select: Entity<ChoiceState<SearchableVec<SharedString>>>,
    /// The Inputs page's editable combo box: its rows and its text.
    #[cfg(feature = "widgets")]
    pub(crate) editable_select: Entity<ChoiceState<SearchableVec<SharedString>>>,
    #[cfg(feature = "widgets")]
    pub(crate) editable_input: Entity<InputState>,
    /// The Inputs page's disabled drop-down.
    #[cfg(feature = "widgets")]
    pub(crate) disabled_select: Entity<ChoiceState<SearchableVec<SharedString>>>,
    /// The Inputs page's colour field.
    #[cfg(feature = "widgets")]
    pub(crate) color_field_state: Entity<native_theme_gpui::widgets::ColorFieldState>,
    /// The Inputs page's date field.
    #[cfg(feature = "widgets")]
    pub(crate) date_field_state: Entity<native_theme_gpui::widgets::DateFieldState>,
    pub(crate) input_group_state: Entity<InputState>,
    pub(crate) input_group_button_state: Entity<InputState>,
    pub(crate) input_group_textarea_state: Entity<TextareaState>,
    pub(crate) number_input_state: Entity<InputState>,
    /// The Inputs page's number field where the theme is drawn, the
    /// connector's own, from `NUMBER_INPUT_MIN` to an `i32`'s greatest.
    #[cfg(feature = "widgets")]
    pub(crate) number_field: Entity<native_theme_gpui::widgets::NumberFieldState>,
    /// The Form section's three fields. Held here, not built in `render`: a
    /// state created per frame loses whatever was typed into it.
    pub(crate) form_name_state: Entity<InputState>,
    pub(crate) form_email_state: Entity<InputState>,
    pub(crate) form_username_state: Entity<InputState>,
    pub(crate) slider_state: Entity<SliderState>,
    /// The Inputs page's range slider, and its vertical one.
    pub(crate) range_slider_state: Entity<SliderState>,
    pub(crate) vertical_slider_state: Entity<SliderState>,
    /// Its disabled one, which nothing moves.
    pub(crate) disabled_slider_state: Entity<SliderState>,
    pub(crate) otp_state: Entity<OtpState>,
    pub(crate) color_picker_state: Entity<ColorPickerState>,
    /// The Inputs page's ColorSelect, empty until a colour is picked.
    pub(crate) color_select_state: Entity<ColorPickerState>,
    /// The Inputs page's SpeechWaveform and SpeechIndicator: a synthetic
    /// input and a recognizer that hears nothing. It runs until Stop,
    /// whichever page is shown.
    pub(crate) speech_state: Entity<SpeechState>,
    /// The focus of the stop button the Inputs page's SpeechIndicator fills,
    /// which shows the button's name instead while it has keyboard focus.
    pub(crate) speech_stop_focus: FocusHandle,
    pub(crate) date_picker_state: Entity<gpui_component::date_picker::DatePickerState>,
    /// The Inputs page's TimeField (GPUI Kit 0.7 spec §8.3).
    pub(crate) time_field_state: Entity<TimeFieldState>,
    /// The Inputs page's Input holding one inline token (GPUI Kit 0.7 spec §8.3).
    pub(crate) token_input_state: Entity<InputState>,
    /// The Inputs page's Input with a suggestion list, and the list it
    /// offers (`Input::list`).
    pub(crate) list_input_state: Entity<InputState>,
    pub(crate) list_input_suggestions: Entity<ListState<demo::SuggestionListDelegate>>,
    /// The Inputs page's spell-checked Input (`demo::SampleSpellChecker`).
    pub(crate) spelling_input_state: Entity<InputState>,
    pub(crate) calendar_state: Entity<gpui_component::calendar::CalendarState>,
    /// The Inputs page's Select and Combobox with rows of their own heights
    /// and its DatePicker of another time zone.
    pub(crate) inputs_kit: demo::inputs_kit::InputsKit,
    /// The Inputs page's Questionnaire.
    pub(crate) questionnaire: demo::questionnaire::QuestionnaireKit,
    pub(crate) checkbox_a: bool,
    pub(crate) checkbox_b: bool,
    pub(crate) checkbox_c: bool,
    pub(crate) switch_on: bool,
    pub(crate) radio_index: Option<usize>,
    pub(crate) slider_value: f32,
    /// Stars the `Rating` currently shows; its `on_click` writes here.
    pub(crate) rating_value: usize,

    // Layout page
    /// Whether the page's first `Sidebar` sample is collapsed to its icons.
    pub(crate) sidebar_collapsed: bool,
    pub(crate) collapsible_open: bool,
    /// Whether each item of the Layout page's Accordion is open.
    pub(crate) accordion_open: [bool; 3],
    pub(crate) carousel_state: Entity<CarouselState>,
    /// The `Stepper`'s current step, written by its `on_click`.
    pub(crate) step: usize,
    /// The selected tab of the Folder TabBar, written by its `on_click`.
    pub(crate) folder_tab: usize,
    /// The Layout page's TabBar whose tabs the user puts in another order.
    pub(crate) layout_kit: demo::layout_kit::LayoutKit,
    /// The Layout page's DockArea and the settings its controls change.
    pub(crate) dock_kit: demo::dock_kit::DockKit,
    /// The Layout page's GridLayout: GRID_LAYOUT_ITEMS's areas, which a drag or a
    /// resize changes.
    pub(crate) grid_layout_state: Entity<GridLayoutState>,
    /// The Layout page's `Settings` state, which its "Reveal Word Wrap"
    /// button asks to reveal an item.
    pub(crate) settings_state: Entity<SettingsState>,

    // Typography page
    /// The Typography page's code editor, with the inlay hints of
    /// `demo::SampleInlayHints` and the popovers and highlights of
    /// `demo::editor::SampleLanguage`.
    pub(crate) editor_state: Entity<EditorState>,
    /// The Typography page's editor of tagged diagnostics.
    pub(crate) diagnosed_state: Entity<EditorState>,
    /// The Typography page's `Diff`, over `DIFF_SAMPLE`.
    pub(crate) diff_state: Entity<DiffState>,
    /// The Typography page's second `Diff`, over
    /// `demo::diff::SPLIT_DIFF_SAMPLE`, side by side.
    pub(crate) split_diff_state: Entity<DiffState>,

    // Data page
    pub(crate) table_state: Entity<SampleTableState>,
    pub(crate) list_state: Entity<ListState<SampleListDelegate>>,
    pub(crate) tree_state: Entity<TreeState>,
    /// The Data page's tables, List and Tree of several selected cells and
    /// rows.
    pub(crate) data_kit: demo::data_kit::DataKit,
    /// The Data page's List with a separator and its table, which the Load
    /// button sets loading.
    pub(crate) list_kit: demo::list_kit::ListKit,
    /// Which files of the Data page's `AttachmentGroup` are pinned.
    pub(crate) chat_kit: demo::chat_kit::ChatKit,
    /// The page the `Pagination` is on, written by its `on_click`.
    pub(crate) page: usize,
    /// The chat thread the `MessageScroller` renders. The data stays with the
    /// caller; the state below owns only the virtual list's bookkeeping.
    pub(crate) chat_messages: Vec<ChatMessage>,
    pub(crate) chat_scroller: Entity<MessageScrollerState>,
    /// The status the third `Attachment` card is in; clicking it advances.
    /// It starts at one upstream draws still: a card under way animates, and
    /// the page would draw on with nothing pressed.
    pub(crate) attachment_status: AttachmentStatus,
    /// The checkable list's checks, a row's box toggling its own, and the
    /// row selected (`demo::check_list`).
    pub(crate) check_rows: ([bool; demo::CHECK_ROWS.len()], Option<usize>),

    // Buttons page
    pub(crate) toggle_bold: bool,
    pub(crate) toggle_italic: bool,
    /// The checked segment of the segmented `ToggleGroup`, none where a click
    /// cleared it.
    pub(crate) toggle_period: Option<usize>,

    // Overlays page
    /// What the last `AlertDialog` was answered with, written by its `on_ok`
    /// and `on_cancel` so the section reports a real outcome.
    pub(crate) alert_choice: Option<SharedString>,

    // Feedback page
    /// How often the `LiveRegion` section's Count button was pressed, which
    /// the `LiveRegion` beside it reads out.
    pub(crate) live_count: usize,
    /// Whether the Success Alert's close button was clicked, which hides the
    /// Alert until the Feedback page is shown again (`show_page`).
    pub(crate) success_alert_closed: bool,
    /// Whether the filter's tag is chosen.
    #[cfg(feature = "widgets")]
    pub(crate) filter_tag_chosen: bool,
    /// Whether the removable tag was taken away, until the Feedback page is
    /// shown again (`show_page`).
    #[cfg(feature = "widgets")]
    pub(crate) filter_tag_removed: bool,
    /// The item chosen in the Layout page's `widgets::Sidebar`.
    #[cfg(feature = "widgets")]
    pub(crate) sidebar_choice: usize,

    /// The theme settings' colour-mode Select (unstated-sizes spec §3.3): a row per
    /// `AppColorMode::ALL`, reading its `short_label`.
    pub(crate) color_mode_select: Entity<ChoiceState<SearchableVec<SharedString>>>,

    /// The theme settings' icon-theme Select, its rows rebuilt on every
    /// theme install (`Showcase::show_icon_choice`).
    pub(crate) icon_theme_select: Entity<ChoiceState<SearchableVec<SharedString>>>,
    /// The chosen icon theme's name as the Icons page gives it: its
    /// `IconSet`'s name, or "gpui-builtin" for gpui-component's own icons.
    pub(crate) icon_theme_name: String,
    /// Parsed `IconSet` for the current selection (`None` for "gpui-builtin").
    pub(crate) icon_set_enum: Option<IconSet>,
    /// The window's icon in the title bar where the installed theme places
    /// one (`native_theme_gpui::icons::window_icon`): the showcase has no
    /// icon of its own, so the rule's for a window with none, in the chosen
    /// set; loaded again with the icons (`reload_icons`).
    pub(crate) window_icon: Option<native_theme_gpui::icons::WindowIcon>,
    pub(crate) loaded_icons: Vec<(IconRole, Option<IconData>, IconSource)>,
    pub(crate) gpui_icons: Vec<IconEntry>,
    /// Cached ImageSource per native icon (same indexing as loaded_icons).
    pub(crate) loaded_icon_sources: Vec<Option<ImageSource>>,
    /// Cached ImageSource per gpui icon (same indexing as gpui_icons).
    pub(crate) gpui_icon_sources: Vec<Option<ImageSource>>,
    /// What a mask of one colour makes of each native icon (same indexing as
    /// loaded_icons).
    pub(crate) loaded_icon_masks: Vec<IconMask>,
    /// The same of each gpui icon, as `load_gpui_icons` judged it (same
    /// indexing as gpui_icons).
    pub(crate) gpui_icon_masks: Vec<IconMask>,
    /// Foreground color used when building the image source caches.
    pub(crate) icon_cache_fg: Hsla,
    /// What the loaded icons were loaded as; `None` before the first load
    /// and, for a system set's, after a reload of the desktop's settings, so
    /// the next loads.
    pub(crate) icon_load: Option<IconLoad>,
    /// The icon-theme choice (library type).
    pub(crate) icon_set_choice: IconSetChoice,
    /// Whether the choice follows the preset: it is `default_icon_choice`'s
    /// for the installed theme -- its `default`, or `system` where the
    /// preset's own icon theme is not installed -- and is taken again on
    /// every theme install. False once the user picks any other row of the
    /// icon-theme Select, or `--icon-set` names a set: that choice stays;
    /// true again after `--icon-set default`.
    pub(crate) icon_choice_follows_preset: bool,
    /// Cached list of installed freedesktop icon themes (populated once at init).
    pub(crate) installed_themes: Vec<String>,
    /// The current resolved theme's preferred icon theme (e.g. "breeze", "Lucide");
    /// `None` where the theme names none and the system's cannot be detected.
    pub(crate) current_icon_theme: Option<String>,
    /// The current resolved theme's icon set (loading mechanism).
    pub(crate) current_icon_set: IconSet,
    /// Whether the current theme's TOML specified `icon_theme` (before resolution).
    pub(crate) has_toml_icon_theme: bool,
    /// The current theme's preferred icon theme in the colour mode not shown,
    /// as `current_icon_theme` is the shown mode's; the icon set is one per
    /// theme, `current_icon_set`. Read by the widget icons alone, which
    /// serve both modes (`Showcase::tell_widget_icons`).
    #[cfg(feature = "svg-rasterize")]
    pub(crate) other_icon_theme: Option<String>,
    /// Whether the current theme specified the other mode's icon theme, as
    /// `has_toml_icon_theme` is the shown mode's.
    #[cfg(feature = "svg-rasterize")]
    pub(crate) other_icon_theme_explicit: bool,

    // Animated Icons state
    /// Cached frame ImageSources for frame-based animations (set name, frames).
    pub(crate) animated_frame_sources: Vec<(String, Vec<ImageSource>)>,
    /// Frame duration in ms for each frame-based animation (parallel to animated_frame_sources).
    pub(crate) animated_frame_durations: Vec<u32>,
    /// Current frame index for each frame-based animation.
    pub(crate) animated_frame_indices: Vec<usize>,
    /// The SVG of each transform-based (spin) animation, which the page
    /// turns with `with_spin_animation` (set name, SVG bytes, duration_ms).
    pub(crate) animated_spin_sources: Vec<(String, Vec<u8>, NonZeroU32)>,
    /// Timer task handle for frame cycling (dropped to cancel).
    pub(crate) animation_timer: Option<Task<()>>,

    /// Why the last theme failed to load, which an Alert at the top of the
    /// content reports (showcase-app spec §2.5); `None` once a theme loads.
    pub(crate) error_message: Option<String>,

    /// The OS theme watcher (`native_theme_gpui::on_theme_change`), which
    /// stops when this is dropped.
    #[cfg(feature = "watch")]
    pub(crate) _theme_watcher: Option<native_theme_gpui::ThemeSubscription>,

    /// Whether the run follows the OS theme's changes: an interactive one
    /// does (`CliArgs::follows_os`), a self-test only where it says so.
    #[cfg(any(test, feature = "watch"))]
    pub(crate) follows_os: bool,
    /// The settings no event of the OS reports, as they were before the OS
    /// theme was last read: each activation of the window compares them
    /// (`Showcase::on_unwatched_settings`). `None` where none were read.
    #[cfg(any(test, feature = "watch"))]
    pub(crate) unwatched: Option<UnwatchedSettings>,
    /// The reading of those settings the last activation started; dropped,
    /// it ends.
    #[cfg(any(test, feature = "watch"))]
    pub(crate) unwatched_read: Option<Task<()>>,
    /// The title bar given the scheme shown again where gpui gives it the
    /// system's, and at each activation of the window; `None` off Windows
    /// (`ON_WINDOWS`).
    _title_bar: Option<[Subscription; 2]>,
}

/// The icon-theme Select's row for gpui-component's own icons, which no
/// `IconSetChoice` names.
pub(crate) const GPUI_BUILTIN_ROW: &str = "gpui-component built-in (Lucide)";

/// The connector's widget icons, which serve gpui-component's widgets their
/// own icons from the chosen icon set: the handle whose asset source `main`
/// gave the application, installed. Absent where none is installed, as in
/// the self-tests' windows (`tests::open_with`); every reader handles that.
#[cfg(feature = "svg-rasterize")]
pub(crate) struct ShowcaseWidgetIcons(pub(crate) WidgetIcons);

#[cfg(feature = "svg-rasterize")]
impl gpui::Global for ShowcaseWidgetIcons {}

/// Install `icons`, whose `assets` the application was given, as
/// gpui-component's icon resolver and as the showcase's widget icons
/// (`ShowcaseWidgetIcons`), which `Showcase::reload_icons` tells the
/// chosen icons.
#[cfg(feature = "svg-rasterize")]
pub(crate) fn install_widget_icons(icons: &WidgetIcons, cx: &mut App) {
    icons.install(cx);
    cx.set_global(ShowcaseWidgetIcons(icons.clone()));
}

/// What the showcase's widget icons serve; `None` where none are installed.
#[cfg(feature = "svg-rasterize")]
pub(crate) fn widget_icons_report(cx: &App) -> Option<WidgetIconsReport> {
    cx.try_global::<ShowcaseWidgetIcons>()
        .map(|icons| icons.0.report())
}

/// The Basic page's slider value, on 0 to 100: the datum on display, as the
/// page's `BASIC_PROGRESS` is.
const BASIC_SLIDER: f32 = 40.0;

/// The Inputs page's number field's minimum, the value it opens at: its
/// decrement opens disabled at the bound (gpui-base's `NumberInput`,
/// `is_number_step_at_bound`).
const NUMBER_INPUT_MIN: f64 = 0.0;

/// The Basic page's number field: the value it opens at and its step, the
/// iced and egui showcases' too.
const BASIC_NUMBER: i32 = 42;
const BASIC_NUMBER_STEP: i32 = 1;

/// The rows the Basic page's text area is tall, and the text it holds: one
/// line per row.
const BASIC_TEXTAREA_ROWS: usize = 3;
const BASIC_TEXTAREA_TEXT: &str = "Line one\nLine two\nLine three";

/// The Basic page's List: its rows, `Item 1` to `Item 8`, the one
/// selected, `Item 2`, and the one disabled, `Item 3` (`basic.list.row_3`
/// in docs/showcase-elements.toml, kde-more.md K275 (1)).
const BASIC_LIST_ROWS: usize = 8;
const BASIC_LIST_SELECTED: usize = 1;
const BASIC_LIST_DISABLED: usize = 2;

/// `list` with its own scroll handed to its delegate
/// (`SampleListDelegate::scroll`).
fn list_scroll(mut list: ListState<SampleListDelegate>) -> ListState<SampleListDelegate> {
    let scroll = list.scroll_handle().base_handle().clone();
    list.delegate_mut().scroll = Some(scroll);
    list
}

/// `list` with its own focus handed to its delegate, whose rows are drawn as
/// a view's without the focus while the list has none.
#[cfg(feature = "widgets")]
fn list_focus(mut list: ListState<SampleListDelegate>, cx: &App) -> ListState<SampleListDelegate> {
    let focus = gpui::Focusable::focus_handle(&list, cx);
    list.delegate_mut().focus = Some(focus);
    list
}

/// The Data page's `DataTable` columns. With the `widgets` feature none is
/// sortable for gpui-component: the header cells sort the rows themselves
/// (`widgets::TableParts::head_cell`, `SampleTableDelegate::step_sort`), as
/// a click on a Qt header section does. Without it the Role and Status
/// columns show gpui-component's sort buttons and its sort by several keys.
fn sample_table_columns() -> Vec<Column> {
    let (name, role, status) = (
        Column::new("name", "Name"),
        Column::new("role", "Role"),
        Column::new("status", "Status"),
    );
    if cfg!(feature = "widgets") {
        vec![name, role, status]
    } else {
        vec![name, role.sortable(), status.sortable()]
    }
}

/// The colour the system icon sets' loaders recolour a symbolic icon in
/// (`load_all_icons`, `load_gpui_icons`): the installed native theme's
/// `typography.body.color` (`font`) where the theme states it, and none
/// without a native theme or where `font` states no colour, so an icon
/// keeps its own colours. The text style kept before a theme installs
/// (`TextStyle::default()`) states no colour, and its black is not the
/// theme's.
pub(crate) fn icon_tint(
    native_installed: bool,
    font: &native_theme::TextStyle,
) -> Option<native_theme::Color> {
    (native_installed && font.stated.contains(native_theme::TextStated::COLOR))
        .then(|| loader_colour(font.color))
}

#[cfg(test)]
thread_local! {
    /// How often a tick of the animation timer (`start_animation_timer`)
    /// stepped the frames and asked for a redraw on this thread; a test reads
    /// how much an action adds to it.
    pub(crate) static ANIMATION_STEPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What the Icons page's icons were loaded as (`Showcase::reload_icons`),
/// so a theme install loads them again only where this changed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IconLoad {
    /// The set chosen; `None` for gpui-component's own icons.
    set: Option<IconSet>,
    /// The set the choice loads from.
    effective: IconSet,
    /// The freedesktop theme a freedesktop set loads from; `None` is the
    /// system's own.
    theme: Option<String>,
    /// The colour a system set's loaders recoloured a symbolic icon in
    /// (`icon_tint`); `None` for a bundled set, whose icons are coloured
    /// where they are drawn.
    tint: Option<native_theme::Color>,
    /// The installed theme's colours a freedesktop icon's style sheet is
    /// written in (`IconColors::from_theme`); `None` for another set, or
    /// with no native theme installed.
    colors: Option<native_theme::icons::IconColors>,
}

/// The icon-theme Select's rows for a theme of `icon_set` naming
/// `icon_theme`: the shared crate's (`rows::icon_rows`) -- its `default` row,
/// where the theme names an icon theme that is available
/// (`default_icon_choice`), then `system`, the installed freedesktop themes
/// and the bundled sets -- with gpui-component's own icons after the
/// installed themes.
fn icon_theme_rows(
    icon_set: IconSet,
    icon_theme: Option<&str>,
    installed: &[String],
) -> Vec<SharedString> {
    rows::icon_rows(icon_set, icon_theme, installed)
        .into_iter()
        .flat_map(|choice| {
            let builtin = (choice == IconSetChoice::Lucide).then(|| GPUI_BUILTIN_ROW.into());
            builtin
                .into_iter()
                .chain([SharedString::from(choice.to_string())])
        })
        .collect()
}

impl Showcase {
    /// Rebuild cached `ImageSource` objects for all loaded icons.
    ///
    /// Called when icons are loaded or the theme foreground color changes,
    /// so that `render_icons_tab` can reuse the cached sources instead of
    /// re-creating `Image` + `Arc` allocations and re-colorizing SVGs on
    /// every frame.
    pub(crate) fn rebuild_icon_caches(&mut self, fg: Hsla, window: &mut Window, cx: &mut App) {
        release_sources(
            std::mem::take(&mut self.loaded_icon_sources)
                .into_iter()
                .chain(std::mem::take(&mut self.gpui_icon_sources))
                .flatten()
                .chain(crate::support::SizedImages::take(cx)),
            window,
            cx,
        );
        self.icon_cache_fg = fg;
        self.loaded_icon_sources = self
            .loaded_icons
            .iter()
            .map(|(_, data, source)| {
                data.as_ref().and_then(|d| {
                    if *source == IconSource::System {
                        to_image_source(d, None, None)
                    } else {
                        to_image_source(d, Some(fg), None)
                    }
                })
            })
            .collect();
        self.gpui_icon_sources = self
            .gpui_icons
            .iter()
            .map(|(_, _, _, data, source)| {
                data.as_ref().and_then(|d| {
                    if *source == IconSource::System {
                        to_image_source(d, None, None)
                    } else {
                        to_image_source(d, Some(fg), None)
                    }
                })
            })
            .collect();
    }

    /// Rebuild cached animated icon data from `load_icon_indicator()`.
    ///
    /// Called at init and whenever the icon theme changes so that animated icon
    /// rendering can use pre-built `ImageSource` objects without re-rasterizing
    /// SVGs on every frame tick.
    pub(crate) fn rebuild_animation_caches(&mut self, window: &mut Window, cx: &mut App) {
        release_sources(
            std::mem::take(&mut self.animated_frame_sources)
                .into_iter()
                .flat_map(|(_name, frames)| frames),
            window,
            cx,
        );
        self.animated_spin_sources.clear();
        self.animated_frame_durations.clear();

        // gpui-builtin is not a native-theme icon set; load_indicator would
        // fall back to the system set, showing the wrong spinner. A
        // freedesktop spinner comes from the theme the icons come from, not
        // the system's, so the page never mixes two themes.
        let anim = match self.icon_set_enum {
            Some(IconSet::Freedesktop) => {
                FreedesktopLoader::load_indicator(self.freedesktop_theme())
                    .map(|anim| (IconSet::Freedesktop, anim))
            }
            Some(icon_set) => load_icon_indicator(icon_set, None).map(|anim| (icon_set, anim)),
            None => None,
        };
        let set_name = &self.icon_theme_name;
        let fg = self.icon_cache_fg;
        if let Some((icon_set, anim)) = anim {
            match &anim {
                // Coloured as the set colours it: a freedesktop theme's
                // frames keep the colour their stylesheet sets, as the
                // connector's Spinner draws them.
                AnimatedIcon::Frames(data) => {
                    if let Some(anim_sources) =
                        animated_frames_to_image_sources_for(icon_set, &anim, Some(fg), None)
                    {
                        self.animated_frame_durations
                            .push(data.frame_duration_ms().get());
                        self.animated_frame_sources
                            .push((set_name.to_string(), anim_sources.sources));
                    }
                }
                // gpui turns an SVG element but not an image, so a spin is
                // kept as the SVG it is (gpui elements/svg.rs, Svg).
                AnimatedIcon::Transform(data) => {
                    if let (IconData::Svg(bytes), TransformAnimation::Spin { duration_ms }) =
                        (data.icon(), data.animation())
                    {
                        self.animated_spin_sources.push((
                            set_name.to_string(),
                            bytes.to_vec(),
                            *duration_ms,
                        ));
                    }
                }
                _ => {}
            }
        }

        self.animated_frame_indices = vec![0; self.animated_frame_sources.len()];
    }

    /// Start (or restart) the frame-cycling timer for animated icons.
    ///
    /// Cancels any previous timer. Does nothing when there are no frame-based
    /// animations cached, or while a page other than Icons, the one page that
    /// draws the frames, is shown: `show_page` starts it as the Icons page
    /// opens and drops it as the page closes, the page showing a paused
    /// frame from where it stopped. A tick does nothing while gpui's
    /// `reduce_motion` is on: the page then shows each animation's first
    /// frame, as gpui holds its own animations at their start.
    pub(crate) fn start_animation_timer(&mut self, cx: &mut Context<Self>) {
        // Drop old timer (cancels the task)
        self.animation_timer = None;

        if self.animated_frame_sources.is_empty() || self.active_page != Page::Icons {
            return;
        }

        // Invariant: animated_frame_durations is pushed in lockstep with
        // animated_frame_sources (see rebuild_animation_caches). If sources
        // is non-empty, durations is non-empty, so min() returns Some.
        let Some(min_duration) = self
            .animated_frame_durations
            .iter()
            .copied()
            .min()
            .map(u64::from)
        else {
            return;
        };

        let task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(min_duration))
                    .await;
                let Ok(()) = this.update(cx, |this, cx| {
                    if cx.reduce_motion() {
                        return;
                    }
                    for (i, (_name, frames)) in this.animated_frame_sources.iter().enumerate() {
                        if let Some(idx) = this.animated_frame_indices.get_mut(i)
                            && let Some(next) = idx.saturating_add(1).checked_rem(frames.len())
                        {
                            *idx = next;
                        }
                    }
                    #[cfg(test)]
                    ANIMATION_STEPS.with(|steps| steps.set(steps.get().saturating_add(1)));
                    cx.notify();
                }) else {
                    break;
                };
            }
        });

        self.animation_timer = Some(task);
    }

    /// The freedesktop theme the page's icons load from where the set is
    /// freedesktop: the theme the choice names; `None` is the system's own.
    pub(crate) fn freedesktop_theme(&self) -> Option<&str> {
        self.icon_set_choice.freedesktop_theme()
    }

    /// The content panel's width: the page's scroll area's, as the last frame
    /// laid it out (the area spans the panel; the scrollbar is drawn over
    /// it). Before a first layout, the window's width less the side panel
    /// where it is shown -- its width, the strip it keeps clear for the
    /// splitter's line (`demo::splitter_reserve`) and the resize handle
    /// (`demo::HANDLE_SIZE`) -- as the body lays a newly opened window out.
    pub(crate) fn content_width(&self, window: &Window, cx: &App) -> Pixels {
        let laid = self.content_scroll.bounds().size.width;
        if laid > gpui::px(0.) {
            return laid;
        }
        let viewport = window.viewport_size().width;
        if !self.side_panel_visible {
            return viewport;
        }
        gpui::px(
            f32::from(viewport)
                - f32::from(self.side_panel_width)
                - f32::from(crate::demo::splitter_reserve(cx).unwrap_or_default())
                - f32::from(crate::demo::HANDLE_SIZE),
        )
    }

    /// The icon set the theme-drawn Spinner draws its indicator from: the
    /// page's own, with the freedesktop theme its icons load from.
    pub(crate) fn spinner_icons(&self) -> crate::demo::SpinnerIcons {
        crate::demo::SpinnerIcons {
            set: self.icon_set_enum,
            theme: self
                .freedesktop_theme()
                .map(|t| SharedString::from(t.to_owned())),
            indicator: !self.animated_frame_sources.is_empty()
                || !self.animated_spin_sources.is_empty(),
            spins: !self.animated_spin_sources.is_empty(),
        }
    }

    /// The icon theme as the Icons page names it: a freedesktop set with the
    /// theme its icons load from -- where that is the system's and it cannot
    /// be detected, `unavailable`, as no theme's icons load then. A label is
    /// short: the reason is the icon-theme Select's hover text and the
    /// page's line under its Native Theme Icons heading
    /// ([`Self::icon_theme_unavailable`]).
    pub(crate) fn icon_set_label(&self) -> String {
        match self.icon_set_enum {
            Some(IconSet::Freedesktop) => match self.freedesktop_theme() {
                Some(theme) => format!("freedesktop ({theme})"),
                None => match self.detected_icon_theme() {
                    Ok(theme) => format!("freedesktop ({theme})"),
                    Err(_) => "freedesktop (unavailable)".to_string(),
                },
            },
            _ => self.icon_theme_name.clone(),
        }
    }

    /// Why the system icon theme is unavailable
    /// (`rows::icon_theme_unavailable`), where its detection failed: the
    /// icon-theme Select's hover text, its info's `system` line and the
    /// Icons page's line under its Native Theme Icons heading, as the
    /// Select's `system` row and the Icons page's label leave the reason
    /// out. `None` where it is detected.
    pub(crate) fn icon_theme_unavailable(&self) -> Option<String> {
        self.detected_icon_theme()
            .err()
            .map(|e| rows::icon_theme_unavailable(&e))
    }

    /// The system icon theme, or why none was detected; in the self-tests,
    /// what `icon_theme_detection_for_test` gives, where it is set.
    fn detected_icon_theme(&self) -> native_theme::Result<String> {
        #[cfg(test)]
        if let Some(detect) = self.icon_theme_detection_for_test {
            return detect();
        }
        system_icon_theme()
    }

    /// The decorations the window was granted (showcase-layout S8), which decide who
    /// draws its frame: the window manager, or the application with `Root`'s
    /// client frame and a `TitleBar`.
    pub(crate) fn frame(&self, window: &Window) -> Decorations {
        #[cfg(test)]
        if let Some(frame) = self.frame_for_test {
            return frame;
        }
        window.window_decorations()
    }

    /// The chrome's icon for gpui-component's `icon`, from the chosen icon
    /// set: its own icons where the built-in set is chosen, never another
    /// set's. A name with a role takes the icon the set has for the role
    /// (`loaded_icons`) first, under the gallery's name; any other name, or
    /// one whose role the set has no icon for, the gallery's entry
    /// (`gpui_icons`). Under SF Symbols and Segoe Fluent every name takes the
    /// gallery's: a symbol in the box of its set, and a glyph where the role
    /// has one of Windows' stock icons in several colours.
    pub(crate) fn chrome_icon(&self, icon: &IconName) -> ChromeIcon {
        let role_first = !matches!(
            self.icon_set_enum,
            None | Some(IconSet::SfSymbols | IconSet::SegoeFluent)
        );
        if role_first && let Some(drawn) = self.role_icon_for(icon) {
            return drawn;
        }
        ChromeIcon::of(
            &self.gpui_icons,
            &self.gpui_icon_sources,
            &self.gpui_icon_masks,
            self.icon_set_enum.is_none(),
            icon,
        )
    }

    /// The icon the chosen set has for the role the showcase maps `icon` to
    /// (`role_for_gpui_icon`), as the Icons page loaded it, under the
    /// gallery's name of `icon`; `None` where no role maps to it or the set
    /// has no icon for the role.
    fn role_icon_for(&self, icon: &IconName) -> Option<ChromeIcon> {
        let role = role_for_gpui_icon(icon)?;
        let path = icon.clone().path();
        let name = GPUI_ICONS
            .iter()
            .find(|(_, listed)| listed.clone().path() == path)
            .map(|(name, _)| *name)?;
        let (ix, (_, data, _)) = self
            .loaded_icons
            .iter()
            .enumerate()
            .find(|(_, (loaded, ..))| *loaded == role)?;
        data.as_ref()?;
        Some(self.loaded_icon(name, ix))
    }

    /// The native icon at `ix` (`loaded_icons`), under `name`.
    fn loaded_icon(&self, name: &'static str, ix: usize) -> ChromeIcon {
        ChromeIcon::loaded(name, &self.loaded_icon_sources, &self.loaded_icon_masks, ix)
    }

    /// The text field of the Basic page's number field that is drawn: the
    /// connector's own `NumberFieldState`'s where the theme is drawn
    /// (`demo::number_input`), else gpui-component's.
    pub(crate) fn basic_number_shown<'a>(&'a self, cx: &'a gpui::App) -> &'a Entity<InputState> {
        #[cfg(feature = "widgets")]
        if demo::number_field_drawn(cx) {
            return self.basic_number_field.read(cx).input();
        }
        let _ = cx;
        &self.basic_number_state
    }

    /// Where the Basic page's fields laid their text out, as the elements of
    /// docs/showcase-elements.toml the text is: each value's box as the
    /// field's state reports it (`range_to_bounds`, gpui-base
    /// input/base/state.rs), one line tall; the text area's as the box round
    /// its lines. A field whose text is not laid out, or empty, reports
    /// nothing: the placeholder is drawn by the field's element, which
    /// reports no bounds of it.
    pub(crate) fn field_text_bounds(
        &self,
        cx: &gpui::App,
    ) -> Vec<(&'static str, gpui::Bounds<Pixels>)> {
        let line = |state: &Entity<InputState>| {
            let state = state.read(cx);
            let len = state.value().len();
            (len > 0)
                .then(|| state.range_to_bounds(&(0..len)))
                .flatten()
        };
        let fields = [
            ("basic.text_inputs.filled.text", &self.basic_text_state),
            (
                "basic.text_inputs.disabled.text",
                &self.basic_disabled_state,
            ),
            ("basic.text_inputs.focused.text", &self.basic_focused_state),
            ("basic.number_input.field.text", self.basic_number_shown(cx)),
        ];
        let mut found: Vec<(&'static str, gpui::Bounds<Pixels>)> = fields
            .into_iter()
            .filter_map(|(id, state)| line(state).map(|b| (id, b)))
            .collect();
        let area = self.basic_textarea.read(cx);
        let text = area.value();
        let mut start: usize = 0;
        let mut lines: Option<gpui::Bounds<Pixels>> = None;
        for piece in text.split('\n') {
            let end = start.saturating_add(piece.len());
            if let Some(b) = area.range_to_bounds(&(start..end)) {
                lines = Some(lines.map_or(b, |so_far| so_far.union(&b)));
            }
            start = end.saturating_add(1);
        }
        found.extend(lines.map(|b| ("basic.text_area.field.text", b)));
        found
    }

    /// The chrome's icon for native-theme's `role`, from the chosen icon set
    /// as the Icons page loaded it (`loaded_icons`): gpui-component's own
    /// icon for the role where its built-in set is chosen, with the IconName
    /// to draw; the set's as a mask draws it, or, in its own colours, as the
    /// page decoded it (`loaded_icon_sources`), otherwise; `Missing` where
    /// the set has none
    /// for the role -- never another set's.
    pub(crate) fn role_chrome_icon(&self, role: IconRole) -> (ChromeIcon, Option<IconName>) {
        if self.icon_set_enum.is_none() {
            return match native_theme_gpui::icons::icon_name(role) {
                Some(icon) => (ChromeIcon::Builtin(icon.clone().path()), Some(icon)),
                None => (ChromeIcon::Missing(role.name()), None),
            };
        }
        let loaded = self
            .loaded_icons
            .iter()
            .enumerate()
            .find(|(_, (loaded, ..))| *loaded == role);
        let drawn = match loaded {
            Some((ix, (_, Some(_), _))) => self.loaded_icon(role.name(), ix),
            _ => ChromeIcon::Missing(role.name()),
        };
        (drawn, None)
    }

    /// A page sample's icon for gpui-component's `icon`: the chosen icon
    /// theme's, found as the chrome's are (`chrome_icon`), with the name the
    /// sample's info gives that theme.
    pub(crate) fn sample_icon(&self, icon: IconName) -> SampleIcon {
        SampleIcon {
            drawn: self.chrome_icon(&icon),
            icon,
            set: self.icon_set_label().into(),
        }
    }

    /// Load the icon theme the icon-theme Select names `display`, as the
    /// Select does when it is confirmed. The user's pick: only its `default`
    /// row follows the preset from now on.
    pub(crate) fn select_icon_set(
        &mut self,
        display: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.choose_icon_row(display);
        self.reload_icons(window, cx);
    }

    /// Choose the icon theme of the icon-theme Select's row `display`,
    /// without loading its icons: only its `default` row follows the preset
    /// from now on.
    pub(crate) fn choose_icon_row(&mut self, display: &str) {
        let is_gpui_builtin = display == GPUI_BUILTIN_ROW;
        self.icon_set_choice = parse_icon_set_choice(display);
        self.icon_choice_follows_preset = matches!(self.icon_set_choice, IconSetChoice::Default(_));
        let effective = self
            .icon_set_choice
            .effective_icon_set(self.current_icon_set);
        // The page tells gpui-component's own icons by this name, which
        // `effective` (Lucide, for the built-in entry) would not give.
        self.icon_theme_name = if is_gpui_builtin {
            "gpui-builtin".to_string()
        } else {
            effective.name().to_string()
        };
        // For gpui-builtin, icon_set_enum is None (uses gpui-component's
        // built-in icons rather than native-theme's loader).
        self.icon_set_enum = if is_gpui_builtin {
            None
        } else {
            Some(effective)
        };
    }

    /// Load the icons of the chosen set and rebuild what the Icons page
    /// draws from them, where what they are loaded as (`IconLoad`) changed
    /// since the last load: the set, its icon theme, or a system set's
    /// colour. Otherwise the loaded icons stay, and what is drawn from them
    /// is recoloured with the theme's foreground, as a bundled set's icons
    /// are coloured where they are drawn.
    pub(crate) fn reload_icons(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(feature = "svg-rasterize")]
        self.tell_widget_icons(cx);
        let effective = self
            .icon_set_choice
            .effective_icon_set(self.current_icon_set);
        let theme = self.freedesktop_theme().map(str::to_string);
        // Before the early return below: the place and size are the theme's,
        // which may change while the set and its icon theme stay.
        self.window_icon = self.icon_set_enum.and_then(|set| {
            let r = cx.native_theme()?.resolved(cx)?;
            native_theme_gpui::icons::WindowIcon::fallback(r, set, theme.as_deref())
        });
        let fg_color = icon_tint(cx.native_theme().is_some(), &self.original_font);
        let colors = cx
            .native_theme()
            .and_then(|native| native.resolved(cx))
            .map(native_theme::icons::IconColors::from_theme)
            .filter(|_| effective == IconSet::Freedesktop);
        let load = IconLoad {
            set: self.icon_set_enum,
            effective,
            theme,
            tint: fg_color.filter(|_| crate::support::is_system_set(effective)),
            colors,
        };
        let fg = cx.theme().foreground;
        if self.icon_load.as_ref() == Some(&load) {
            if fg != self.icon_cache_fg {
                self.rebuild_icon_caches(fg, window, cx);
                self.rebuild_animation_caches(window, cx);
                self.start_animation_timer(cx);
                cx.notify();
            }
            return;
        }
        // gpui-builtin draws gpui-component's own icons: nothing to load.
        if self.icon_set_enum.is_some() {
            self.loaded_icons =
                load_all_icons(effective, load.theme.as_deref(), fg_color, load.colors);
            self.loaded_icon_masks = role_icon_masks(
                &self.loaded_icons,
                effective,
                load.theme.as_deref(),
                fg_color,
                load.colors,
            );
        }
        (self.gpui_icons, self.gpui_icon_masks) = load_gpui_icons(
            self.icon_set_enum,
            load.theme.as_deref(),
            fg_color,
            load.colors,
        );
        self.icon_load = Some(load);
        self.rebuild_icon_caches(fg, window, cx);
        self.rebuild_animation_caches(window, cx);
        self.start_animation_timer(cx);
        cx.notify();
    }

    /// Tell the showcase's widget icons, where they are installed, what to
    /// serve, so gpui-component's widgets draw the set the chrome draws.
    ///
    /// First the theme's icons in both modes, each as `default_icon_choice`
    /// chooses it from the theme's icon theme for that mode: the choice's
    /// own icon theme, else, for a freedesktop set, the showcase's detection
    /// (`detected_icon_theme`), so the widget icons never detect one on their
    /// own. Where both modes' choices give one set, both modes; else the
    /// shown mode's for both. Then the row's state: the built-in row
    /// switches them off, the row that follows the theme makes them follow
    /// it, the `system` row fixes them to the system's set and detected icon
    /// theme, and any other row to its own set and icon theme.
    ///
    /// Where the row's own icons depend on the detection -- the row that
    /// follows the theme, whose choice is a freedesktop set naming no icon
    /// theme, and the `system` row where the system's set is freedesktop --
    /// and it fails, the showcase loads no freedesktop icon itself, so the
    /// widget icons are told nothing and switched off; a later reload whose
    /// detection gives a theme puts them back in the row's state. Under any
    /// other row a failed detection tells them nothing of the theme's icons,
    /// and the row's state is set as usual.
    #[cfg(feature = "svg-rasterize")]
    fn tell_widget_icons(&self, cx: &mut App) {
        let Some(icons) = cx
            .try_global::<ShowcaseWidgetIcons>()
            .map(|icons| icons.0.clone())
        else {
            return;
        };
        // A mode's set and icon theme, and whether the detection its icon
        // theme fell to failed.
        let mode_icons = |icon_theme: Option<&str>| {
            let choice = default_icon_choice(self.current_icon_set, icon_theme);
            let set = choice.effective_icon_set(self.current_icon_set);
            match choice.freedesktop_theme() {
                Some(theme) => (set, Some(theme.to_string()), false),
                None if set == IconSet::Freedesktop => match self.detected_icon_theme() {
                    Ok(theme) => (set, Some(theme), false),
                    Err(_) => (set, None, true),
                },
                None => (set, None, false),
            }
        };
        let shown = mode_icons(self.preset_icon_theme());
        let other = mode_icons(
            self.other_icon_theme
                .as_deref()
                .filter(|_| self.other_icon_theme_explicit),
        );
        let told = if shown.0 == other.0 {
            let (light, dark) = if self.is_dark {
                (&other, &shown)
            } else {
                (&shown, &other)
            };
            (!light.2 && !dark.2)
                .then(|| ThemeIcons::new(shown.0, light.1.as_deref(), dark.1.as_deref()))
        } else {
            (!shown.2).then(|| ThemeIcons::new(shown.0, shown.1.as_deref(), shown.1.as_deref()))
        };

        let builtin = self.icon_set_enum.is_none();
        let following = !builtin && self.icon_choice_follows_preset;
        let system_row = !builtin && !following && self.icon_set_choice == IconSetChoice::System;
        let system_detected = (system_row && system_icon_set() == IconSet::Freedesktop)
            .then(|| self.detected_icon_theme().ok());
        if (following && told.is_none()) || system_detected == Some(None) {
            icons.switch_off(cx);
            return;
        }
        if let Some(told) = told {
            icons.set_theme_icons(told, cx);
        }
        if builtin {
            icons.switch_off(cx);
        } else if following {
            icons.follow_theme(cx);
        } else if system_row {
            let detected = system_detected.flatten();
            icons.fix(
                ThemeIcons::new(system_icon_set(), detected.as_deref(), detected.as_deref()),
                cx,
            );
        } else {
            let theme = self.icon_set_choice.freedesktop_theme();
            let set = self
                .icon_set_choice
                .effective_icon_set(self.current_icon_set);
            icons.fix(ThemeIcons::new(set, theme, theme), cx);
        }
    }

    /// The icon-theme Select's rows for the installed theme.
    pub(crate) fn icon_set_dropdown_names(&self) -> Vec<SharedString> {
        icon_theme_rows(
            self.current_icon_set,
            self.preset_icon_theme(),
            &self.installed_themes,
        )
    }

    /// The icon theme the installed theme names, where it names one.
    fn preset_icon_theme(&self) -> Option<&str> {
        self.current_icon_theme
            .as_deref()
            .filter(|_| self.has_toml_icon_theme)
    }

    /// The icon-theme Select's row for the icons drawn: the current
    /// choice's, or gpui-component's own icons' row.
    fn icon_choice_row(&self) -> SharedString {
        match self.icon_set_enum {
            None => GPUI_BUILTIN_ROW.into(),
            Some(_) => self.icon_set_choice.to_string().into(),
        }
    }

    /// Take the installed theme's icon choice where the choice follows the
    /// preset, then rebuild the icon-theme Select's rows for the installed
    /// theme -- its `default` row is the installed preset's, never an
    /// earlier one's -- and show the current choice chosen in it.
    pub(crate) fn show_icon_choice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.icon_choice_follows_preset {
            self.icon_set_choice =
                default_icon_choice(self.current_icon_set, self.preset_icon_theme());
            let effective = self
                .icon_set_choice
                .effective_icon_set(self.current_icon_set);
            self.icon_theme_name = effective.name().to_string();
            self.icon_set_enum = Some(effective);
        }
        let rows = SearchableVec::new(self.icon_set_dropdown_names());
        let chosen = self.icon_choice_row();
        self.icon_theme_select.update(cx, |select, cx| {
            select.set_items(rows, window, cx);
            select.set_selected_value(&chosen, window, cx);
        });
    }

    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let color_mode = AppColorMode::System;
        let color_mode_select = choice_state(
            SearchableVec::new(
                AppColorMode::ALL
                    .map(|m| SharedString::from(m.short_label()))
                    .to_vec(),
            ),
            AppColorMode::ALL.iter().position(|&m| m == color_mode),
            window,
            cx,
        );
        on_choice(
            &color_mode_select,
            window,
            cx,
            |_this, value: &SharedString, window, cx| {
                if let Some(mode) = AppColorMode::ALL
                    .into_iter()
                    .find(|mode| mode.short_label() == value.as_ref())
                {
                    window.dispatch_action(Box::new(SetColorMode(mode)), cx);
                }
            },
        );

        let basic_hint_state = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_placeholder("Placeholder", window, cx);
            state
        });
        let basic_text_state = cx.new(|cx| InputState::new(window, cx).default_value("Text"));
        let basic_disabled_state =
            cx.new(|cx| InputState::new(window, cx).default_value("Disabled"));
        let basic_select = choice_state(
            SearchableVec::new(vec![
                SharedString::from("Apple"),
                SharedString::from("Banana"),
                SharedString::from("Cherry"),
            ]),
            Some(0),
            window,
            cx,
        );
        let basic_slider_state = cx.new(|_cx| SliderState::new().default_value(BASIC_SLIDER));
        let basic_textarea = cx.new(|cx| {
            let mut state = TextareaState::new(window, cx)
                .auto_grow(BASIC_TEXTAREA_ROWS, BASIC_TEXTAREA_ROWS)
                .default_value(BASIC_TEXTAREA_TEXT);
            let focus = gpui::Focusable::focus_handle(&state, cx);
            state.set_scrollbar_renderer(demo::editor_scroll_bar(focus));
            state
        });
        let basic_number_state =
            cx.new(|cx| InputState::new(window, cx).default_value(BASIC_NUMBER.to_string()));
        cx.subscribe_in(
            &basic_number_state,
            window,
            |_this: &mut Self, input, event: &NumberInputEvent, window, cx| {
                let NumberInputEvent::Step(action) = event;
                input.update(cx, |input, cx| {
                    let value = input.value().parse().unwrap_or(BASIC_NUMBER);
                    let value = match action {
                        StepAction::Increment => value.saturating_add(BASIC_NUMBER_STEP),
                        StepAction::Decrement => value.saturating_sub(BASIC_NUMBER_STEP),
                    };
                    input.set_value(SharedString::from(value.to_string()), window, cx);
                });
            },
        )
        .detach();
        #[cfg(feature = "widgets")]
        let basic_number_field = cx.new(|cx| {
            native_theme_gpui::widgets::NumberFieldState::new(
                f64::from(BASIC_NUMBER),
                f64::from(i32::MIN)..=f64::from(i32::MAX),
                window,
                cx,
            )
            .step(f64::from(BASIC_NUMBER_STEP))
        });
        let basic_focused_state = cx.new(|cx| InputState::new(window, cx).default_value("Focused"));

        let input_state = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_placeholder("Type something here...", window, cx);
            state
        });

        let input_height_state = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_placeholder("Height only", window, cx);
            state
        });

        let textarea_demo = cx.new(|cx| TextareaState::new(window, cx));

        let select_demo = choice_state(
            SearchableVec::new(vec![
                SharedString::from("Adwaita"),
                SharedString::from("Breeze"),
                SharedString::from("Yaru"),
            ]),
            None,
            window,
            cx,
        );
        // The connector's drop-down is made searchable on its element
        // (demo::highlighted_select), gpui-component's Select on its state.
        #[cfg(feature = "widgets")]
        let highlight_select = choice_state(
            SearchableVec::new(demo::HIGHLIGHT_SELECT_ROWS.map(SharedString::from).to_vec()),
            None,
            window,
            cx,
        );
        #[cfg(not(feature = "widgets"))]
        let highlight_select = cx.new(|cx| {
            ChoiceState::new(
                SearchableVec::new(demo::HIGHLIGHT_SELECT_ROWS.map(SharedString::from).to_vec()),
                None,
                window,
                cx,
            )
            .searchable(true)
        });
        #[cfg(feature = "widgets")]
        let editable_input =
            cx.new(|cx| InputState::new(window, cx).default_value(demo::HIGHLIGHT_SELECT_ROWS[1]));
        #[cfg(feature = "widgets")]
        let editable_select = choice_state(
            SearchableVec::new(demo::HIGHLIGHT_SELECT_ROWS.map(SharedString::from).to_vec()),
            Some(1),
            window,
            cx,
        );
        #[cfg(feature = "widgets")]
        let disabled_select = choice_state(
            SearchableVec::new(demo::HIGHLIGHT_SELECT_ROWS.map(SharedString::from).to_vec()),
            Some(1),
            window,
            cx,
        );
        #[cfg(feature = "widgets")]
        let color_field_state = cx.new(|cx| {
            native_theme_gpui::widgets::ColorFieldState::colors(
                demo::color_field_choices(),
                None,
                window,
                cx,
            )
        });

        #[cfg(feature = "widgets")]
        let date_field_state =
            cx.new(|cx| native_theme_gpui::widgets::DateFieldState::new(window, cx));

        let palette_state = cx.new(|cx| CommandState::new(window, cx));

        let input_group_state = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_placeholder("Search the palette…", window, cx);
            state
        });

        let input_group_button_state =
            cx.new(|cx| InputState::new(window, cx).default_value("native-theme-gpui"));

        let input_group_textarea_state = cx.new(|cx| {
            let mut state = TextareaState::new(window, cx).auto_grow(3, 8);
            state.set_placeholder("Describe what the theme should look like…", window, cx);
            let focus = gpui::Focusable::focus_handle(&state, cx);
            state.set_scrollbar_renderer(demo::editor_scroll_bar(focus));
            state
        });

        let form_name_state = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_placeholder("Enter your name", window, cx);
            state
        });
        let form_email_state = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_placeholder("you@example.com", window, cx);
            state
        });
        let form_username_state = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_placeholder("Choose a username", window, cx);
            state
        });

        let number_input_state = cx.new(|cx| {
            let mut state = InputState::new(window, cx)
                .min(NUMBER_INPUT_MIN)
                .default_value(NUMBER_INPUT_MIN.to_string());
            state.set_placeholder("0", window, cx);
            state
        });

        cx.subscribe_in(
            &number_input_state,
            window,
            |_this: &mut Self, input, event: &NumberInputEvent, window, cx| {
                let NumberInputEvent::Step(action) = event;
                input.update(cx, |input, cx| {
                    let value = input.value();
                    let num: f64 = value.parse().unwrap_or(0.0);
                    // Issue 57: guard against NaN/Inf from malformed input
                    let num = if num.is_finite() { num } else { 0.0 };
                    let new_value = if *action == StepAction::Increment {
                        num + 1.0
                    } else {
                        (num - 1.0).max(NUMBER_INPUT_MIN)
                    };
                    input.set_value(SharedString::from(new_value.to_string()), window, cx);
                });
            },
        )
        .detach();

        #[cfg(feature = "widgets")]
        let number_field = cx.new(|cx| {
            native_theme_gpui::widgets::NumberFieldState::new(
                NUMBER_INPUT_MIN,
                NUMBER_INPUT_MIN..=f64::from(i32::MAX),
                window,
                cx,
            )
        });

        let slider_state = cx.new(|_cx| SliderState::new().default_value(65.0));

        cx.subscribe_in(
            &slider_state,
            window,
            |this: &mut Self, _entity, event: &SliderEvent, _window, _cx| {
                // 0.6.0 added `SliderEvent::Release`; only value changes matter here.
                if let SliderEvent::Change(val) = event {
                    this.slider_value = val.start();
                }
            },
        )
        .detach();

        let range_slider_state = cx.new(|_cx| SliderState::new().default_value(20.0..80.0));
        let vertical_slider_state = cx.new(|_cx| SliderState::new().default_value(40.0));
        let disabled_slider_state = cx.new(|_cx| SliderState::new().default_value(40.0));

        // The desktop's own theme, which `install_system` installs once the
        // view is built; where it cannot be read, gpui-component's built-in
        // theme, so the window still renders.
        let is_dark = color_mode.is_dark();
        // Following the OS theme (feature `watch`) is for an interactive run
        // only (`CliArgs::follows_os`): a capture and a layout dump show the
        // theme the run started with.
        #[cfg(any(test, feature = "watch"))]
        let follows_os =
            !cfg!(test) && crate::CliArgs::parse(std::env::args().skip(1)).follows_os();
        // Read before the theme, so that a change that comes between the two
        // reads shows at the next activation and is not lost.
        #[cfg(any(test, feature = "watch"))]
        let unwatched = (ON_WINDOWS && follows_os).then(UnwatchedSettings::read);
        let system = crate::support::read_system_theme();
        let initial_default_preset = match &system {
            Ok(system) => system.preset_id().as_str().to_string(),
            Err(_) => Preset::detect().as_str().to_string(),
        };
        // The connector's drop-down is made searchable on its element
        // (demo::preset_combobox), gpui-component's Combobox on its state.
        let preset_combobox = cx.new(|cx| {
            let state = PresetState::new(
                PresetDelegate::new(&initial_default_preset),
                vec![gpui_component::IndexPath::default().row(0)],
                window,
                cx,
            );
            #[cfg(not(feature = "widgets"))]
            let state = state.searchable(true);
            state
        });

        // `Change`, not `Confirm`: gpui-component's Combobox confirms
        // whenever its popup closes, chosen or not (combobox.rs,
        // ComboboxState::toggle_menu); the connector's drop-down emits
        // `Change` alone.
        #[cfg(feature = "widgets")]
        type PresetEvent = native_theme_gpui::widgets::DropDownEvent<PresetDelegate>;
        #[cfg(not(feature = "widgets"))]
        type PresetEvent = gpui_component::combobox::ComboboxEvent<PresetDelegate>;
        cx.subscribe_in(
            &preset_combobox,
            window,
            |this: &mut Self, _entity, event: &PresetEvent, window, cx| {
                #[allow(irrefutable_let_patterns)]
                if let PresetEvent::Change(values) = event
                    && let Some(name) = values.first()
                {
                    this.apply_theme_by_name(name, window, cx);
                    cx.notify();
                }
            },
        )
        .detach();

        let palette_select = choice_state(
            SearchableVec::new(crate::support::palette_rows()),
            Some(0),
            window,
            cx,
        );
        on_choice(
            &palette_select,
            window,
            cx,
            |this, value: &SharedString, window, cx| {
                this.choose_palette(value.as_ref(), window, cx);
                cx.notify();
            },
        );
        let _preferences = cx.observe_global_in::<demo::PreferenceOverrides>(
            window,
            |this: &mut Self, window, cx| {
                let name = this.current_theme_name.clone();
                this.apply_theme_by_name(&name, window, cx);
                cx.notify();
            },
        );
        let _display_scale = cx.observe_window_bounds(window, |this: &mut Self, window, cx| {
            let scale = ThemeContext::default()
                .with_display_scale(window.scale_factor())
                .display_scale;
            let resolved_at = crate::support::requested_context(cx).map(|ctx| ctx.display_scale);
            if resolved_at.is_some_and(|at| at != scale) {
                let name = this.current_theme_name.clone();
                this.apply_theme_by_name(&name, window, cx);
                cx.notify();
            }
        });

        // Its rows and the row chosen are the installed theme's, which
        // `show_icon_choice` sets once the theme is installed.
        let installed_themes = list_freedesktop_themes();
        let icon_theme_select = choice_state(SearchableVec::new(Vec::new()), None, window, cx);
        on_choice(
            &icon_theme_select,
            window,
            cx,
            |this, value: &SharedString, window, cx| {
                this.select_icon_set(value.as_ref(), window, cx);
            },
        );

        // OTP input state (6 digits)
        let otp_state = cx.new(|cx| OtpState::new(6, window, cx));

        // Color picker state
        let color_picker_state = cx.new(|cx| {
            ColorPickerState::new(window, cx).default_value(gpui::hsla(0.6, 0.8, 0.5, 1.0))
        });
        let color_select_state = cx.new(|cx| ColorPickerState::new(window, cx));
        let speech_state = cx.new(|cx| {
            SpeechState::new(cx)
                .recognizer(SilentRecognizer)
                .input(SyntheticAudio::default())
                .system_fallback(false)
        });
        let speech_stop_focus = cx.focus_handle();

        // Date picker state
        let date_picker_state =
            cx.new(|cx| gpui_component::date_picker::DatePickerState::new(window, cx));

        // Time field state, and an input holding one token: inserting it is
        // fallible, so a refused token leaves plain text and says why.
        let time_field_state = cx.new(|cx| TimeFieldState::new(window, cx));
        let token_input_state = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            if let Err(error) =
                state.replace_with_token(InlineToken::new("mention", "@native-theme"), window, cx)
            {
                eprintln!("showcase: the sample token was refused: {error:?}");
            }
            state
        });
        // An input offering the Select's rows as suggestions, and one whose
        // spelling a fixed word list checks.
        let list_input_state = cx
            .new(|cx| InputState::new(window, cx).placeholder("Type an icon theme or press Down…"));
        let list_input_suggestions = cx.new(|cx| {
            ListState::new(
                demo::SuggestionListDelegate::new(list_input_state.clone()),
                window,
                cx,
            )
        });
        let spelling_input_state = cx.new(|cx| {
            InputState::new(window, cx)
                .spell_checker(demo::SampleSpellChecker::default())
                .default_value("Teh parcel will recieve a label.")
        });

        // Calendar state
        let calendar_state = cx.new(|cx| gpui_component::calendar::CalendarState::new(window, cx));
        let inputs_kit = demo::inputs_kit::InputsKit::new(window, cx);
        let questionnaire = demo::questionnaire::QuestionnaireKit::new(window, cx);

        // What the inspector shows. Created before the Data page's states:
        // their delegates build rows that report themselves to it.
        let info_ui = cx.new(|_| InfoRegistry::new());
        let menus = cx.new(|cx| demo::MenuBar::new(info_ui.clone(), cx));

        // Table state with sample data
        let table_state = cx.new(|cx| {
            let rows: Vec<[SharedString; 3]> = vec![
                ["Alice".into(), "Engineer".into(), "Active".into()],
                ["Bob".into(), "Designer".into(), "Away".into()],
                ["Carol".into(), "Manager".into(), "Active".into()],
                ["Dave".into(), "Intern".into(), "Offline".into()],
                ["Eve".into(), "DevOps".into(), "Active".into()],
            ];
            let delegate = SampleTableDelegate {
                ui: info_ui.clone(),
                columns: sample_table_columns(),
                unsorted: rows.clone(),
                order: (0..rows.len()).collect(),
                rows,
                selected_row: None,
                selection_shown: true,
                selected_column: None,
                right_clicked_row: None,
                #[cfg(feature = "widgets")]
                sort: None,
                #[cfg(feature = "widgets")]
                focus: None,
                #[cfg(feature = "widgets")]
                unfocused: true,
                #[cfg(feature = "widgets")]
                parts: native_theme_gpui::widgets::TableParts::of(
                    cx,
                    crate::support::data_table_size(cx),
                ),
            };
            #[cfg(feature = "widgets")]
            let table = {
                let mut table =
                    native_theme_gpui::widgets::TableMirror::state(delegate, window, cx)
                        .multi_sort(true);
                let focus = gpui::Focusable::focus_handle(&table, cx);
                table.delegate_mut().source_mut().focus = Some(focus);
                table
            };
            #[cfg(not(feature = "widgets"))]
            let table =
                gpui_component::table::TableState::new(delegate, window, cx).multi_sort(true);
            table
        });
        // The rows' infos follow what the table selects (support.rs,
        // `SampleTableDelegate::follow`), with the delegate's own columns
        // (`widgets::TableMirror::follow`).
        cx.subscribe(&table_state, |_this, table, event: &TableEvent, cx| {
            table.update(cx, |table, cx| {
                #[cfg(feature = "widgets")]
                let event = &table.delegate_mut().follow(event, cx);
                crate::support::sample_table_mut(table).follow(event);
                cx.notify();
            });
        })
        .detach();

        // List state with sample items
        let list_state = cx.new(|cx| {
            let delegate = SampleListDelegate {
                ui: info_ui.clone(),
                id_prefix: "data-list-row",
                items: vec![
                    "Inbox".into(),
                    "Starred".into(),
                    "Sent".into(),
                    "Drafts".into(),
                    "Trash".into(),
                    "Archive".into(),
                ],
                selected: None,
                scroll: None,
                #[cfg(feature = "widgets")]
                focus: None,
                #[cfg(feature = "widgets")]
                current: Default::default(),
                #[cfg(feature = "widgets")]
                wait: None,
                #[cfg(feature = "widgets")]
                escaping: false,
                #[cfg(feature = "widgets")]
                last_press: None,
                #[cfg(feature = "widgets")]
                unselect: None,
                disabled: None,
            };
            let list = list_scroll(ListState::new(delegate, window, cx));
            #[cfg(feature = "widgets")]
            let list = list_focus(list, cx);
            list
        });
        let basic_list = cx.new(|cx| {
            let delegate = SampleListDelegate {
                ui: info_ui.clone(),
                id_prefix: "basic-list-row",
                items: (1..=BASIC_LIST_ROWS)
                    .map(|n| SharedString::from(format!("Item {n}")))
                    .collect(),
                selected: Some(BASIC_LIST_SELECTED),
                scroll: None,
                #[cfg(feature = "widgets")]
                focus: None,
                #[cfg(feature = "widgets")]
                current: Default::default(),
                #[cfg(feature = "widgets")]
                wait: None,
                #[cfg(feature = "widgets")]
                escaping: false,
                #[cfg(feature = "widgets")]
                last_press: None,
                #[cfg(feature = "widgets")]
                unselect: None,
                disabled: Some(BASIC_LIST_DISABLED),
            };
            let mut state = list_scroll(ListState::new(delegate, window, cx));
            state.set_selected_index(
                Some(gpui_component::IndexPath::default().row(BASIC_LIST_SELECTED)),
                window,
                cx,
            );
            #[cfg(feature = "widgets")]
            let state = list_focus(state, cx);
            state
        });

        // Tree state with sample file structure
        let tree_state = cx.new(|cx| {
            TreeState::new(cx).items(vec![
                TreeItem::new("src", "src")
                    .expanded(true)
                    .child(TreeItem::new("lib", "lib.rs"))
                    .child(TreeItem::new("main", "main.rs"))
                    .child(
                        TreeItem::new("utils", "utils")
                            .child(TreeItem::new("helpers", "helpers.rs")),
                    ),
                TreeItem::new("cargo", "Cargo.toml"),
                TreeItem::new("readme", "README.md"),
            ])
        });

        let data_kit = demo::data_kit::DataKit::new(&info_ui, window, cx);
        let list_kit = demo::list_kit::ListKit::new(&info_ui, window, cx);
        let dock_kit = demo::dock_kit::DockKit::new(window, cx);

        let carousel_state = cx.new(|_cx| CarouselState::new(CAROUSEL_SLIDES.len()));
        let grid_layout_state = cx.new(|cx| {
            GridLayoutState::new(cx).default_areas(GRID_LAYOUT_ITEMS.map(|card| {
                GridArea::new(card.id)
                    .col(card.col)
                    .row(card.row)
                    .col_span(card.col_span)
                    .row_span(card.row_span)
            }))
        });

        let initial_chat = initial_chat_messages();
        let chat_scroller = cx.new(|cx| MessageScrollerState::new(initial_chat.len(), cx));

        let settings_state = cx.new(|cx| SettingsState::new(window, cx));
        let editor_state = cx.new(|cx| {
            let mut state = EditorState::new(window, cx)
                .language("rust")
                .default_value(EDITOR_SAMPLE);
            state.lsp_mut().inlay_hint_provider = Some(Rc::new(demo::SampleInlayHints));
            demo::editor::install_providers(&mut state);
            let focus = gpui::Focusable::focus_handle(&state, cx);
            state.set_scrollbar_renderer(demo::editor_scroll_bar(focus));
            state
        });
        let diagnosed_state = cx.new(|cx| demo::editor::diagnosed_state(window, cx));
        let diff_state =
            cx.new(|cx| DiffState::new(DiffFile::parse(DIFF_SAMPLE).unwrap_or_default(), cx));
        let split_diff_state = cx.new(demo::diff::split_diff_state);

        // Set up application menus: `cx.set_menus` hands them to the
        // platform's own menu bar, which on macOS takes Apple's list
        // (`chrome::macos_menus`); the showcase draws its own menus itself
        // where the platform has none (`demo::menu_bar`, `demo::title_bar`).
        cx.set_menus(if cfg!(target_os = "macos") {
            chrome::macos_menus()
        } else {
            chrome::menus()
        });
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);
        // The Basic page's focused field holds the keyboard focus at start,
        // so its focus border shows; it is inside the view, whose actions
        // it still reaches.
        basic_focused_state.update(cx, |state, cx| state.focus(window, cx));
        let _refocus = cx.on_focus_lost(window, |this: &mut Self, window, cx| {
            this.focus_handle.focus(window, cx)
        });

        // Follow the OS theme's changes (feature `watch`, `on_os_theme_change`)
        // where the run does (`follows_os`): under `--screenshot` the
        // watcher's background thread cleanup races with the Cocoa runtime on
        // macOS CI, causing SIGTRAP on exit, so it is never started there.
        // Skip under `cargo test` too: the watcher puts a file watch on the
        // desktop's own configuration, and the self-tests below build this
        // view for real. Nothing they assert depends on it.
        #[cfg(feature = "watch")]
        let _theme_watcher = if follows_os {
            let showcase = cx.weak_entity();
            // The showcase's one window, so it watches as long as it runs.
            native_theme_gpui::on_theme_change(window, cx, move |_event, window, cx| {
                // Gone once the window closed; nothing to follow then.
                let _ = showcase.update(cx, |this, cx| this.on_os_theme_change(window, cx));
            })
            .ok()
        } else {
            None
        };

        let _title_bar = ON_WINDOWS.then(|| {
            [
                cx.observe_window_appearance(window, |_: &mut Self, window, cx| {
                    Self::show_title_bar(window, cx)
                }),
                cx.observe_window_activation(window, |this: &mut Self, window, cx| {
                    if window.is_window_active() {
                        this.on_window_activated(window, cx);
                    }
                }),
            ]
        });

        // The install below is made before this observer is active (gpui
        // activates it at the end of this update), so the first frame builds
        // the panel's look from `None` too.
        let _native_theme =
            cx.observe_global::<native_theme_gpui::NativeTheme>(|this: &mut Self, _cx| {
                this.panel_look = None
            });

        let inspector = {
            let (ui, showcase) = (info_ui.clone(), cx.weak_entity());
            cx.new(|cx| Inspector::new(ui, showcase, cx))
        };
        let body_layout = cx.new(|_| ResizableState::default());

        let fg = cx.theme().foreground;
        let mut showcase = Self {
            preset_combobox,
            current_theme_name: "default".into(),
            default_preset: initial_default_preset,
            system: None,
            palette: None,
            palette_select,
            _preferences,
            _display_scale,
            is_dark,
            color_mode,
            original_font: native_theme::TextStyle::default(),
            original_mono_font: native_theme::TextStyle::default(),
            active_page: Page::Basic,
            side_panel_visible: true,
            body_layout,
            body_direction: LayoutDirection::global(cx),
            side_panel_width: LEFT_PANEL_WIDTH,
            info_ui,
            menus,
            content_scroll: gpui::ScrollHandle::new(),
            side_panel_scroll: gpui::ScrollHandle::new(),
            layout_scroll: gpui::ScrollHandle::new(),
            inspector,
            panel_look: None,
            _native_theme,
            status_title_drawn: None,
            #[cfg(test)]
            status_environment_drawn: gpui::TextLayout::default(),
            #[cfg(test)]
            frame_for_test: None,
            #[cfg(test)]
            window_appearance_asked: None,
            #[cfg(test)]
            os_preferences_for_test: None,
            #[cfg(test)]
            icon_theme_detection_for_test: None,
            palette_state,
            focus_handle,
            _refocus,
            dialog_icons: SharedDialogIcons::default(),
            pointer_shield: false,
            keyboard_shield: None,
            basic_hint_state,
            basic_text_state,
            basic_disabled_state,
            basic_select,
            basic_slider_state,
            basic_radio: Some(0),
            basic_edit: true,
            basic_textarea,
            basic_list,
            basic_tab: 0,
            basic_segment: 1,
            basic_expanded: [true, false],
            basic_number_state,
            #[cfg(feature = "widgets")]
            basic_number_field,
            basic_focused_state,
            input_state,
            input_height_state,
            textarea_demo,
            select_demo,
            highlight_select,
            #[cfg(feature = "widgets")]
            editable_select,
            #[cfg(feature = "widgets")]
            editable_input,
            #[cfg(feature = "widgets")]
            disabled_select,
            #[cfg(feature = "widgets")]
            color_field_state,
            #[cfg(feature = "widgets")]
            date_field_state,
            input_group_state,
            input_group_button_state,
            input_group_textarea_state,
            number_input_state,
            #[cfg(feature = "widgets")]
            number_field,
            form_name_state,
            form_email_state,
            form_username_state,
            slider_state,
            range_slider_state,
            vertical_slider_state,
            disabled_slider_state,
            otp_state,
            color_picker_state,
            color_select_state,
            speech_state,
            speech_stop_focus,
            date_picker_state,
            time_field_state,
            token_input_state,
            list_input_state,
            list_input_suggestions,
            spelling_input_state,
            calendar_state,
            inputs_kit,
            questionnaire,
            checkbox_a: true,
            checkbox_b: false,
            checkbox_c: false,
            switch_on: false,
            radio_index: Some(0),
            slider_value: 65.0,
            rating_value: 3,
            sidebar_collapsed: false,
            collapsible_open: true,
            accordion_open: [true, false, false],
            carousel_state,
            step: 1,
            folder_tab: 0,
            layout_kit: demo::layout_kit::LayoutKit::new(),
            dock_kit,
            grid_layout_state,
            settings_state,
            editor_state,
            diagnosed_state,
            diff_state,
            split_diff_state,
            table_state,
            list_state,
            tree_state,
            data_kit,
            list_kit,
            chat_kit: demo::chat_kit::ChatKit::default(),
            page: 5,
            chat_messages: initial_chat,
            chat_scroller,
            attachment_status: AttachmentStatus::Pending,
            check_rows: ([true, false, false], Some(1)),
            toggle_bold: false,
            toggle_italic: false,
            toggle_period: Some(1),
            alert_choice: None,
            live_count: 0,
            success_alert_closed: false,
            #[cfg(feature = "widgets")]
            filter_tag_chosen: true,
            #[cfg(feature = "widgets")]
            filter_tag_removed: false,
            #[cfg(feature = "widgets")]
            sidebar_choice: 0,
            color_mode_select,
            icon_theme_select,
            icon_theme_name: String::new(),
            icon_set_enum: None,
            window_icon: None,
            loaded_icons: Vec::new(),
            gpui_icons: Vec::new(),
            loaded_icon_sources: Vec::new(),
            gpui_icon_sources: Vec::new(),
            loaded_icon_masks: Vec::new(),
            gpui_icon_masks: Vec::new(),
            icon_cache_fg: fg,
            icon_load: None,
            icon_set_choice: IconSetChoice::System,
            icon_choice_follows_preset: true,
            installed_themes,
            current_icon_theme: None,
            current_icon_set: system_icon_set(),
            has_toml_icon_theme: false,
            #[cfg(feature = "svg-rasterize")]
            other_icon_theme: None,
            #[cfg(feature = "svg-rasterize")]
            other_icon_theme_explicit: false,
            animated_frame_sources: Vec::new(),
            animated_frame_durations: Vec::new(),
            animated_frame_indices: Vec::new(),
            animated_spin_sources: Vec::new(),
            animation_timer: None,
            error_message: None,
            #[cfg(feature = "watch")]
            _theme_watcher,
            #[cfg(any(test, feature = "watch"))]
            follows_os,
            #[cfg(any(test, feature = "watch"))]
            unwatched,
            #[cfg(any(test, feature = "watch"))]
            unwatched_read: None,
            _title_bar,
        };
        // Where the desktop's theme does not install -- its read failed, or
        // it cannot be installed -- the error is reported (`Showcase::install`
        // reports the last) and gpui-component's built-in theme stays, in
        // the system's mode. A failed read is kept, as `system` keeps
        // one, until a reload.
        let installed = match system {
            Ok(system) => showcase.install_system(system, window, cx),
            Err(e) => {
                let message = format!("Failed to load OS theme: {e}");
                showcase.error_message = Some(message.clone());
                showcase.system = Some(Err(message));
                false
            }
        };
        if !installed {
            Theme::sync_system_appearance(Some(window), cx);
            showcase.current_icon_theme = system_icon_theme().ok();
        }
        showcase.show_window_appearance(window, cx);
        showcase.show_icon_choice(window, cx);
        showcase.reload_icons(window, cx);
        showcase
    }

    fn show_theme_error(&mut self, msg: &str) {
        self.error_message = Some(msg.to_string());
    }

    /// What a theme that failed to load -- the OS theme unread, a preset
    /// unread or unresolved -- leaves on screen.
    ///
    /// With a native theme installed, the window stays exactly as that
    /// theme drew it: its mode too, so `is_dark` goes back to the mode drawn.
    /// Upstream's mode switch would rebuild the palette from its stored
    /// configs, which recomputes upstream's derived colours and, where the
    /// native theme was installed with one variant (`apply`), shows
    /// upstream's own colours for the other mode.
    ///
    /// With none installed -- `Showcase::new` falls back to gpui-component's
    /// built-in theme when the OS read fails, and that theme has both
    /// variants -- the user's light/dark choice still lands through
    /// upstream's mode switch; without it the selector moved `is_dark` and
    /// nothing else, and the interface stayed in the mode it started in.
    fn keep_installed_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if cx.native_theme().is_some() {
            self.is_dark = cx.theme().mode.is_dark();
        } else {
            Theme::change(gpui_theme_mode(self.is_dark), Some(window), cx);
        }
    }

    /// The accessibility preferences a theme is installed with: `os`, the
    /// OS's as read for this install, with the ones the user set in the
    /// Preferences sheet put over them (`PreferenceOverrides`). A preference
    /// the user set stays; one the user did not follows the OS.
    fn install_preferences(cx: &App, os: AccessibilityPreferences) -> AccessibilityPreferences {
        demo::PreferenceOverrides::of(cx).over(os)
    }

    /// The OS's accessibility preferences as last read: those of the
    /// desktop's settings as the 0.8.0 model read them (`system`, its
    /// context, `preferences_of`), which a reload reads again
    /// (`reload_system_theme`), so a preset switch runs no platform reader;
    /// where that read failed, the detection cache's, which a reload clears.
    /// In the self-tests, the ones `os_preferences_for_test` holds, where it
    /// holds any.
    fn os_preferences(&mut self) -> AccessibilityPreferences {
        #[cfg(test)]
        if let Some(prefs) = &self.os_preferences_for_test {
            return prefs.clone();
        }
        self.system().map_or_else(
            |_| native_theme::detect::accessibility_preferences(),
            |system| preferences_of(system.context()),
        )
    }

    /// Install the desktop's own theme with `system` as its settings, as
    /// `native_theme_gpui::Theme::from_system` reads them, and keep them
    /// (`Showcase::system`): what `default` installs, at startup too
    /// (`Showcase::install`). Its accessibility preferences are the OS's in
    /// its context, with the user's over them. False, with the error
    /// reported and the settings and the installed theme left as they are,
    /// where the theme cannot be installed.
    pub(crate) fn install_system(
        &mut self,
        system: native_theme::Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let kept = self.system.replace(Ok(system));
        let installed = self.install("default", window, cx);
        if !installed {
            self.system = kept;
        }
        installed
    }

    /// The desktop's settings as the 0.8.0 model reads them
    /// (`native_theme_gpui::Theme::from_system`, `support::read_system_theme`), read
    /// where no read is kept (`Showcase::system`); the error to report
    /// where the read failed. The failure is kept as the settings are, so a
    /// preset switch or a preference change does not read the desktop
    /// again; a reload does (`reload_system_theme`). No preset stands in for
    /// the desktop's settings.
    fn system(&mut self) -> Result<&native_theme::Theme, String> {
        self.system
            .get_or_insert_with(|| {
                crate::support::read_system_theme()
                    .map_err(|e| format!("Failed to load OS theme: {e}"))
            })
            .as_ref()
            .map_err(String::clone)
    }

    /// The context a theme is installed in (0.8.0 spec §6): the desktop's, as the
    /// 0.8.0 model read it -- where the read fails, the default context
    /// every preset alone is resolved in (`native_theme_gpui::Theme::preset`), which only
    /// a preset is installed in: `default` reports the failed read
    /// (`theme`) -- in the mode shown (`is_dark`), for an active
    /// window, in `direction`, the one the showcase is laid out in, with
    /// `prefs` as its text scale, motion, contrast and reduced transparency:
    /// the accessibility preferences the theme is installed with, the OS's
    /// with the user's over them (`try_install`). A preference set
    /// keeps the desktop's own level where that is one of its kind (a
    /// contrast `Increased`, a motion `None`); the connector reads the
    /// context back as these preferences (`NativeTheme::accessibility`).
    /// At `window`'s display scale, which the theme is resolved again for
    /// when it changes (`_display_scale`).
    fn context(
        &mut self,
        prefs: &AccessibilityPreferences,
        direction: Direction,
        window: &Window,
    ) -> ThemeContext {
        let mut ctx = self
            .system()
            .map(|system| system.context().clone())
            .unwrap_or_default();
        ctx.scheme = if self.is_dark {
            Scheme::Dark
        } else {
            Scheme::Light
        };
        ctx.text_scale = prefs.text_scaling_factor;
        ctx.motion = match (prefs.reduce_motion, ctx.motion) {
            (false, _) => MotionPreference::Full,
            (true, MotionPreference::Full) => MotionPreference::Reduced,
            (true, reduced) => reduced,
        };
        ctx.contrast = match (prefs.high_contrast, ctx.contrast) {
            (false, _) => Contrast::Normal,
            (true, Contrast::Normal) => Contrast::High,
            (true, raised) => raised,
        };
        ctx.reduced_transparency = prefs.reduce_transparency;
        ctx.direction = direction;
        ctx.window_active = true;
        ctx.with_display_scale(window.scale_factor())
    }

    /// The 0.8.0 theme of `name` -- `default`, the desktop's own as the
    /// 0.8.0 model read it (`system`), or a preset alone -- with the
    /// palette chosen laid over it (`Theme::with_palette`, which locks the
    /// scheme to the palette's); the error to report where there is none.
    fn theme(&mut self, name: &str) -> Result<native_theme::Theme, String> {
        let theme = self.theme_alone(name)?;
        match self.palette {
            None => Ok(theme),
            Some(palette) => Palette::from_name(palette)
                .map(|palette| theme.with_palette(palette))
                .ok_or_else(|| format!("Failed to load palette '{palette}': no bundled palette")),
        }
    }

    /// The 0.8.0 theme of `name`, as [`theme`](Self::theme) builds
    /// it, without the palette.
    fn theme_alone(&mut self, name: &str) -> Result<native_theme::Theme, String> {
        if name == "default" {
            return self.system().cloned();
        }
        let preset = Preset::from_name(name).ok_or_else(|| {
            format!("Failed to load preset '{name}': the 0.8.0 model has no preset of that name")
        })?;
        Ok(native_theme::Theme::preset(preset))
    }

    /// Why `resolved`, the 0.8.0 theme of `name` with the palette chosen
    /// resolved in `ctx`, is at a lower contrast level than `ctx` asks for
    /// (docs/archive/v0.8.0-spec.md §6, resolution step 1): the palette holds `High`
    /// back where the theme without it, resolved in the palette's scheme,
    /// reaches `High`; else the theme defines the level for none of its
    /// sources. `None` where it is at the level asked.
    fn contrast_held(
        &mut self,
        name: &str,
        ctx: &ThemeContext,
        resolved: &native_theme::ResolvedTheme,
    ) -> Result<Option<crate::support::ContrastHeld>, String> {
        let (asked, used) = (ctx.contrast, resolved.context.contrast);
        if used == asked {
            return Ok(None);
        }
        let by_palette = asked == Contrast::High && self.palette.is_some() && {
            let mut alone = ctx.clone();
            alone.scheme = resolved.context.scheme;
            self.theme_alone(name)?
                .with_context(alone)
                .resolve_current()
                .context
                .contrast
                == Contrast::High
        };
        Ok(Some(crate::support::ContrastHeld {
            asked,
            used,
            by_palette,
        }))
    }

    /// Install the theme of `name` -- `default`, the desktop's own, or a
    /// preset's -- with the palette chosen: the one place that builds the
    /// theme from the theme settings' choice. It is resolved in the context
    /// of the mode shown and the preferences (`context`) and installed
    /// (`native_theme_gpui::apply`); the mode shown becomes the scheme
    /// it resolved to, the palette's where one is chosen. The showcase keeps
    /// its fonts and icon choice (`keep_installed`), the theme resolved for
    /// an inactive window (`support::Inactive`), and the preferences
    /// asked for, with why the theme's contrast is lower than they ask where
    /// it is and the palette High contrast set aside where it set one aside
    /// (`support::Requested`). Where the theme cannot be built or installed
    /// nothing is installed or changed, the error is reported and false is
    /// returned.
    fn install(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        match self.try_install(name, window, cx) {
            Ok(()) => {
                self.error_message = None;
                true
            }
            Err(e) => {
                self.show_theme_error(&e);
                false
            }
        }
    }

    /// [`install`](Self::install), with the error to report.
    fn try_install(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let theme = self.theme(name)?;
        // Accessibility is orthogonal to the theme choice, so a preset is
        // installed with the OS's preferences and the user's over them, as
        // the desktop's own theme is.
        let os = self.os_preferences();
        let prefs = Self::install_preferences(cx, os);
        // The direction gpui-base lays the application out in, so the theme's
        // and the toolkit's never differ (`demo::set_layout_direction`).
        let direction = match LayoutDirection::global(cx) {
            LayoutDirection::Ltr => Direction::Ltr,
            LayoutDirection::Rtl => Direction::Rtl,
        };
        let mut ctx = self.context(&prefs, direction, window);
        ctx.display_backend = native_theme_gpui::display_backend(cx);
        let mut inactive_ctx = ctx.clone();
        inactive_ctx.window_active = false;
        let inactive = theme.resolve(&inactive_ctx);
        let theme = theme.with_context(ctx.clone());
        let resolved = theme.resolve_current();
        let contrast_held = self.contrast_held(name, &ctx, &resolved)?;
        // `High` meets a palette only where the theme preserves it, which
        // the showcase never asks for: resolved at `High`, the theme was
        // resolved without the palette chosen (0.8.0 spec §6, resolution step 1).
        let palette_set_aside = self
            .palette
            .filter(|_| resolved.context.contrast == Contrast::High);
        native_theme_gpui::apply(&resolved, cx)
            .map_err(|e| format!("Theme '{name}' cannot be installed: {e}"))?;
        self.is_dark = resolved.is_dark();
        self.keep_installed(name, &theme, &ctx, &resolved, window, cx);
        cx.set_global(crate::support::Requested {
            context: ctx,
            preferences: prefs,
            contrast_held,
            palette_set_aside,
        });
        cx.set_global(crate::support::Inactive(Rc::new(inactive)));
        #[cfg(feature = "widgets")]
        {
            let system_colors = theme
                .system_overrides()
                .and_then(|system| {
                    system.colors_for(resolved.context.scheme, resolved.context.contrast)
                })
                .cloned()
                .map(Rc::new);
            cx.set_global(crate::support::SystemColors(system_colors));
        }
        Ok(())
    }

    /// Keep what the showcase reads of `resolved`, the theme of `name` --
    /// `theme` resolved in `ctx` -- installed in the mode shown: its body
    /// and monospace text styles (`typography.body`, `typography.monospace`)
    /// and its icons (`icons.set`, `icons.theme`, `icons.theme_explicit`),
    /// and, for the widget icons, which serve both modes, the icon theme of
    /// `theme` resolved in the other scheme.
    ///
    /// Under `default`, the preset of the desktop's settings is what the
    /// preset switch's `default` row and the status bar name, so a change of
    /// it relabels that row.
    fn keep_installed(
        &mut self,
        name: &str,
        #[cfg_attr(not(feature = "svg-rasterize"), allow(unused_variables))]
        theme: &native_theme::Theme,
        #[cfg_attr(not(feature = "svg-rasterize"), allow(unused_variables))] ctx: &ThemeContext,
        resolved: &native_theme::ResolvedTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.original_font = resolved.typography.body.clone();
        self.original_mono_font = resolved.typography.monospace.clone();
        self.current_icon_set = resolved.icons.set;
        self.current_icon_theme = resolved.icons.theme.as_deref().map(str::to_owned);
        self.has_toml_icon_theme = resolved.icons.theme_explicit;
        #[cfg(feature = "svg-rasterize")]
        {
            let mut other_ctx = ctx.clone();
            other_ctx.scheme = if resolved.is_dark() {
                Scheme::Light
            } else {
                Scheme::Dark
            };
            let other = theme.resolve(&other_ctx).icons;
            self.other_icon_theme_explicit = other.theme_explicit;
            self.other_icon_theme = other.theme.as_deref().map(str::to_owned);
        }
        let preset = resolved.preset.as_str();
        if name == "default" && self.default_preset != preset {
            self.default_preset = preset.to_string();
            let rows = PresetDelegate::new(&self.default_preset);
            self.preset_combobox.update(cx, |combobox, cx| {
                let chosen = combobox.selected_values();
                combobox.set_items(rows, window, cx);
                combobox.set_selected_values(&chosen, window, cx);
            });
        }
    }

    /// Install the theme of `name`: `default`, the desktop's own, or a
    /// preset's, with the palette chosen (`Showcase::install`). Every
    /// preset, colour-mode, palette, preference and reload switch installs
    /// through here. A theme that fails to load leaves the installed one --
    /// its name, layout, mode and every colour
    /// (`Showcase::keep_installed_theme`) -- and false is returned.
    ///
    /// `default` installs the desktop's theme kept from its last install
    /// (`Showcase::system`), in the mode now shown, and reads the OS
    /// only where none is kept: at the first install and after a reload
    /// (`reload_system_theme`). A failed read is kept, as the settings are,
    /// until the reload.
    pub(crate) fn apply_theme_by_name(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.info_ui.update(cx, |r, _| r.screen_changed());
        let installed = self.install(name, window, cx);
        if installed {
            self.current_theme_name = name.to_string();
        } else {
            self.keep_installed_theme(window, cx);
        }
        self.show_window_appearance(window, cx);
        self.show_installed_theme(window, cx);
        self.show_icon_choice(window, cx);
        self.reload_icons(window, cx);
        installed
    }

    /// Give the window's own frame the mode the installed theme is drawn in,
    /// the title bar the platform draws included: every install, mode
    /// switch and reload runs through here (`apply_theme_by_name`), and the
    /// first install (`Showcase::new`).
    ///
    /// gpui's `App::set_window_appearance` sets `NSApplication.appearance` on
    /// macOS (gpui_platform_macos 0.3.0 and gpui-fast-macos 0.1.25), which
    /// the system's own dark-mode reading does not follow:
    /// `native_theme::detect::system_is_dark` reads the global
    /// `AppleInterfaceStyle` default. It is a no-op on every other platform
    /// (`Platform::set_window_appearance`'s default, gpui 0.3.0 and gpui-fast
    /// 0.1.25): Windows' title bar is `show_title_bar`'s.
    fn show_window_appearance(&mut self, window: &Window, cx: &App) {
        if ON_WINDOWS {
            Self::show_title_bar(window, cx);
        }
        let appearance = if cx.theme().mode.is_dark() {
            gpui::WindowAppearance::Dark
        } else {
            gpui::WindowAppearance::Light
        };
        cx.set_window_appearance(Some(appearance));
        #[cfg(test)]
        {
            self.window_appearance_asked = Some(appearance);
        }
    }

    /// Give the title bar Windows draws the mode the installed theme is
    /// drawn in (`title_bar::show_scheme`).
    ///
    /// gpui gives it the system's mode when the window opens and when the
    /// system's changes (`configure_dwm_dark_mode`, gpui_platform_windows
    /// 0.3.0 and gpui-fast-windows 0.1.25). So it is given the theme's with
    /// every install, and again when gpui tells the window's appearance
    /// changed: gpui does so from a task it spawns while it handles the
    /// system's message, and its own call, made in that message, is over by
    /// then.
    fn show_title_bar(window: &Window, cx: &App) {
        let scheme = if cx.theme().mode.is_dark() {
            Scheme::Dark
        } else {
            Scheme::Light
        };
        title_bar::show_scheme(window, scheme);
    }

    /// The window became the active one: its title bar takes the theme's
    /// mode again, which a change no event reported may have replaced, and,
    /// where the run follows the OS, the settings no event reports are read
    /// again, on a background thread, so that a slow read does not hold the
    /// window.
    pub(crate) fn on_window_activated(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        Self::show_title_bar(window, cx);
        #[cfg(any(test, feature = "watch"))]
        if self.follows_os {
            let read = cx
                .background_executor()
                .spawn(async { UnwatchedSettings::read() });
            // In the place of an earlier read still under way, which would
            // else come after this one with older settings.
            self.unwatched_read = Some(cx.spawn_in(window, async move |this, cx| {
                let now = read.await;
                // An error is a window closed, and nothing to follow then.
                let _ = this.update_in(cx, |this, window, cx| {
                    this.on_unwatched_settings(now, window, cx)
                });
            }));
        }
    }

    /// Where `now`, the settings no event reports as just read, differ from
    /// the last ones read, the OS theme changed, and is read again as after
    /// an event of the watcher's.
    #[cfg(any(test, feature = "watch"))]
    pub(crate) fn on_unwatched_settings(
        &mut self,
        now: UnwatchedSettings,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.unwatched.as_ref() != Some(&now) {
            self.unwatched = Some(now);
            self.on_os_theme_change(window, cx);
        }
    }

    /// Show the installed theme chosen in the preset switch, whichever way
    /// it was installed -- and the one still installed where another failed
    /// to load.
    fn show_installed_theme(&self, window: &mut Window, cx: &mut Context<Self>) {
        let key = SharedString::from(self.current_theme_name.clone());
        if self.preset_combobox.read(cx).selected_values().first() == Some(&key) {
            return;
        }
        self.preset_combobox.update(cx, |combobox, cx| {
            combobox.set_selected_values(&[key], window, cx)
        });
    }

    /// The preset switch's and the status bar's name for `default`: the
    /// platform preset it is built on.
    pub(crate) fn default_label(&self) -> String {
        rows::default_label(&self.default_preset)
    }

    /// Install `mode`: the current theme again, in that mode. Where that
    /// fails with a native theme installed, the window keeps the mode it
    /// was drawn in, and so does the colour-mode Select.
    fn set_color_mode(&mut self, mode: AppColorMode, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.current_theme_name.clone();
        self.install_in_mode(&name, mode, window, cx);
    }

    /// Install the theme of `name` in `mode`. Where that fails with a
    /// native theme installed, the window keeps the mode it was drawn in,
    /// and so does the colour-mode Select.
    pub(crate) fn install_in_mode(
        &mut self,
        name: &str,
        mode: AppColorMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let before = self.color_mode;
        self.color_mode = mode;
        self.is_dark = mode.is_dark();
        if !self.apply_theme_by_name(name, window, cx) && cx.native_theme().is_some() {
            self.color_mode = before;
        }
        self.show_color_mode(window, cx);
    }

    /// The key of the preset the installed theme is: the current theme's,
    /// or, under "default", the platform preset it is built on.
    pub(crate) fn platform_preset(&self) -> &str {
        if self.current_theme_name == "default" {
            &self.default_preset
        } else {
            &self.current_theme_name
        }
    }

    /// Show the current colour mode chosen in the theme settings' colour-mode
    /// Select, whichever way it was chosen.
    pub(crate) fn show_color_mode(&self, window: &mut Window, cx: &mut Context<Self>) {
        let label = SharedString::from(self.color_mode.short_label());
        self.color_mode_select.update(cx, |select, cx| {
            select.set_selected_value(&label, window, cx);
        });
    }

    /// Lay the palette of the palette Select's row `row` over the installed
    /// theme, none for `support::NO_PALETTE`, and install the theme again
    /// in the mode chosen, which a palette's scheme replaced while it was
    /// laid over. Where that fails, the palette laid over before stays, and
    /// so does the Select's row.
    pub(crate) fn choose_palette(
        &mut self,
        row: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let before = self.palette;
        self.palette = crate::support::palette_of_row(row);
        if self.palette == before {
            return;
        }
        self.is_dark = self.color_mode.is_dark();
        let name = self.current_theme_name.clone();
        if !self.apply_theme_by_name(&name, window, cx) {
            self.palette = before;
            self.show_palette(window, cx);
        }
    }

    /// Show the palette laid over the installed theme chosen in the palette
    /// Select, whichever way it was chosen.
    pub(crate) fn show_palette(&self, window: &mut Window, cx: &mut Context<Self>) {
        let row = SharedString::from(self.palette.unwrap_or(crate::support::NO_PALETTE));
        self.palette_select.update(cx, |select, cx| {
            select.set_selected_value(&row, window, cx);
        });
    }

    /// What the theme watcher does when the OS theme changes, in every colour
    /// mode: read the desktop's settings again and re-install the current
    /// theme in the mode chosen (`reload_system_theme`). A chosen Light or
    /// Dark picks only the variant; the OS still owns the accent, the fonts
    /// and the icon theme `default` shows.
    #[cfg(any(test, feature = "watch"))]
    pub(crate) fn on_os_theme_change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reload_system_theme(window, cx);
        cx.notify();
    }

    /// Read the desktop's settings again and re-install the current theme
    /// from them, in the mode chosen: what the theme watcher does when the
    /// OS theme changes, and what `ReloadTheme` asks for.
    fn reload_system_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        native_theme::detect::invalidate_caches();
        // The desktop's theme is read again, and a system set's icons
        // loaded again: the system icon theme may have changed with it. A
        // bundled set's cannot, and stay.
        self.system = None;
        self.icon_load = self
            .icon_load
            .take()
            .filter(|load| !load.set.is_some_and(crate::support::is_system_set));
        self.is_dark = self.color_mode.is_dark();
        let name = self.current_theme_name.clone();
        self.apply_theme_by_name(&name, window, cx);
    }

    /// Show `page`. Every way to a page -- the page TabBar, the View menu,
    /// the command palette, the Layout page's Breadcrumb, `--tab` -- goes
    /// through here, so the info of what the page change takes off the
    /// screen does not stay on show (showcase-app spec §4.3.4), and the animation timer
    /// runs while the Icons page is shown, and only then.
    pub(crate) fn show_page(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.active_page != page {
            self.active_page = page;
            if page == Page::Feedback {
                self.success_alert_closed = false;
                #[cfg(feature = "widgets")]
                {
                    self.filter_tag_removed = false;
                }
            }
            self.info_ui.update(cx, |r, _| r.screen_changed());
            // Running on the Icons page alone, which draws its frames.
            self.start_animation_timer(cx);
        }
        cx.notify();
    }

    pub(crate) fn on_show_page(
        &mut self,
        action: &ShowPage,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(page) = Page::at(action.0) {
            self.show_page(page, cx);
        }
    }

    /// Hide the side panel or show it again. Hidden, its widgets leave the
    /// screen, so the info of one of them does not stay on show (showcase-app spec
    /// §4.3.4), as on a page change.
    pub(crate) fn on_toggle_side_panel(
        &mut self,
        _: &ToggleSidePanel,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.rearrange(cx, |this| {
            this.side_panel_visible = !this.side_panel_visible
        });
        self.info_ui.update(cx, |r, _| r.screen_changed());
    }

    /// Add or take away the side panel.
    ///
    /// The group's state keeps its sizes by panel position (gpui-base
    /// resizable/mod.rs, `ResizableState::sync_panels_count`, which truncates
    /// them), so a panel leaving the group would hand its width to its
    /// neighbour. So the width the side panel has now is kept here, and a new
    /// state takes over, the panel taking that width again as its first size.
    /// Since gpui-base 0.12.0 a hidden `ResizablePanel` takes no part in a
    /// drag and `ResizableState::clear` resets the index of a handle being
    /// dragged (gpui-base 0.12.0 resizable/mod.rs:214-232, :314-318,
    /// :336-354); the new state is kept because a change to this would have
    /// no visible effect. The old state stays with the listeners the last
    /// frame painted, whole.
    fn rearrange(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Self)) {
        self.start_body_afresh(cx, change);
        cx.notify();
    }

    /// [`rearrange`](Self::rearrange) without asking for another frame.
    fn start_body_afresh(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Self)) {
        let sizes = self.body_layout.read(cx).sizes().clone();
        let panels = usize::from(self.side_panel_visible).saturating_add(1);
        // The side panel stands where a line starts (`demo::window_body`).
        let laid = if self.body_direction.is_rtl() {
            sizes.last()
        } else {
            sizes.first()
        };
        if self.side_panel_visible
            && sizes.len() == panels
            && let Some(&width) = laid
        {
            let strip = demo::side_panel_strip(cx, self.body_direction);
            self.side_panel_width = gpui::px((width.as_f32() - strip.as_f32()).max(0.));
        }
        change(self);
        self.body_layout = cx.new(|_| ResizableState::default());
    }

    pub(crate) fn on_set_color_mode(
        &mut self,
        action: &SetColorMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_color_mode(action.0, window, cx);
        cx.notify();
    }

    pub(crate) fn on_reload_theme(
        &mut self,
        _: &ReloadTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reload_system_theme(window, cx);
        cx.notify();
    }

    pub(crate) fn on_set_preset(
        &mut self,
        action: &SetPreset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_theme_by_name(&action.0, window, cx);
        cx.notify();
    }

    pub(crate) fn on_open_command_palette(
        &mut self,
        _: &OpenCommandPalette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        chrome::open_command_palette(self, window, cx);
    }

    pub(crate) fn on_open_preferences(
        &mut self,
        _: &OpenPreferences,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        chrome::open_preferences(self, window, cx);
    }

    pub(crate) fn on_open_about(
        &mut self,
        _: &OpenAbout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        chrome::open_about(self, window, cx);
    }
}

// ---------------------------------------------------------------------------
// Render
// ---------------------------------------------------------------------------

impl Render for Showcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Before the inspector, a child view, renders and borrows it.
        if self.panel_look.is_none() {
            self.panel_look = PanelLook::of(cx);
        }
        self.dialog_icons.set(DialogIcons {
            dialog: self.sample_icon(IconName::CircleX),
            alert: self.sample_icon(IconName::TriangleAlert),
        });
        let (foreground, background) = (cx.theme().foreground, cx.theme().background);
        // Ensure icon image caches match the current foreground color
        if foreground != self.icon_cache_fg {
            self.rebuild_icon_caches(foreground, window, cx);
        }
        // The layout direction is gpui-base's global, whoever sets it, and
        // the group's state keeps its sizes by panel position.
        let direction = LayoutDirection::global(cx);
        if direction != self.body_direction {
            self.start_body_afresh(cx, |this| this.body_direction = direction);
        }

        let active_page = self.active_page;

        // The content panel: the page TabBar, then the Alert of a theme that
        // failed to load, then the page, scrolling. The TabBar comes first so
        // that an Alert appearing never moves the page navigation.
        let content = v_flex()
            .size_full()
            .overflow_hidden()
            .debug_selector(|| CONTENT_PANEL.into())
            .child(elements::record(&self.info_ui, "chrome.content"))
            .child(chrome::page_tabs(self, cx))
            .children(self.error_message.clone().map(|message| {
                demo::alert(
                    &self.info_ui,
                    cx,
                    "content-alert",
                    message,
                    // `Alert::icon` takes an `Icon` alone (alert.rs).
                    self.chrome_icon(&IconName::CircleX).svg_only(),
                    &self.icon_set_label(),
                )
                .debug_selector(|| CONTENT_ALERT.into())
            }))
            .child(
                // The bar is drawn over the edge of the scroll area a line ends
                // at, so while the page overflows it the page keeps that width
                // free (`gutter_scroll`); the page roots' padding is untouched.
                crate::support::gutter_scroll(
                    "content-scroll-outer",
                    &self.content_scroll,
                    div()
                        .debug_selector(|| CONTENT_SCROLL.into())
                        // PAGE_ROOT is what `every_page_lays_out` looks the page up
                        // by, and it goes on each arm rather than on one wrapper
                        // around the match: the test asserts the page's own root
                        // has a size, and a wrapper would report this scroll
                        // container's size for every page -- including a page that
                        // rendered nothing. That is what makes the ten
                        // `impl IntoElement + InteractiveElement` signatures worth
                        // their noise.
                        .child(chrome::under_page_tabs(
                            self,
                            match active_page {
                                Page::Basic => self
                                    .render_basic_page(window, cx)
                                    .debug_selector(|| PAGE_ROOT.into())
                                    .into_any_element(),
                                Page::Buttons => self
                                    .render_buttons_page(window, cx)
                                    .debug_selector(|| PAGE_ROOT.into())
                                    .into_any_element(),
                                Page::Inputs => self
                                    .render_inputs_page(window, cx)
                                    .debug_selector(|| PAGE_ROOT.into())
                                    .into_any_element(),
                                Page::Data => self
                                    .render_data_page(window, cx)
                                    .debug_selector(|| PAGE_ROOT.into())
                                    .into_any_element(),
                                Page::Feedback => self
                                    .render_feedback_page(window, cx)
                                    .debug_selector(|| PAGE_ROOT.into())
                                    .into_any_element(),
                                Page::Typography => self
                                    .render_typography_page(window, cx)
                                    .debug_selector(|| PAGE_ROOT.into())
                                    .into_any_element(),
                                Page::Layout => self
                                    .render_layout_page(window, cx)
                                    .debug_selector(|| PAGE_ROOT.into())
                                    .into_any_element(),
                                Page::Overlays => self
                                    .render_overlays_page(window, cx)
                                    .debug_selector(|| PAGE_ROOT.into())
                                    .into_any_element(),
                                Page::Charts => self
                                    .render_charts_page(cx)
                                    .debug_selector(|| PAGE_ROOT.into())
                                    .into_any_element(),
                                Page::Icons => self
                                    .render_icons_page(cx)
                                    .debug_selector(|| PAGE_ROOT.into())
                                    .into_any_element(),
                                Page::ThemeMap => self
                                    .render_theme_map_page(cx)
                                    .debug_selector(|| PAGE_ROOT.into())
                                    .into_any_element(),
                            },
                        )),
                    {
                        let this = cx.entity().downgrade();
                        move |cx: &mut gpui::App| {
                            this.update(cx, |_, cx| cx.notify()).ok();
                        }
                    },
                    cx,
                )
                .flex_1(),
            );

        // The body: the side panel | content.
        let side_panel = self.side_panel_visible.then(|| {
            (
                self.side_panel_width,
                chrome::side_panel(self, cx).into_any_element(),
            )
        });
        let body = demo::window_body(
            &self.info_ui,
            cx,
            &self.body_layout,
            side_panel,
            content.into_any_element(),
        );

        let shown = self
            .inspector
            .read(cx)
            .shown_title(cx)
            .map(SharedString::from);
        self.status_title_drawn = shown.clone();
        let environment = SharedString::from(chrome::status_environment(self, cx).join(" · "));
        let environment_text = gpui::StyledText::new(environment.clone());
        #[cfg(test)]
        {
            self.status_environment_drawn = environment_text.layout().clone();
        }

        // Main layout: the title bar or the menu-bar row (showcase-layout S8), the
        // toolbar, the body and the status bar. Dialogs, sheets and
        // notifications are drawn beside this view, not inside it, by
        // gpui-component's `WindowState` plugin (gpui-base root.rs,
        // `Root::render`), so the showcase's actions are handled around both
        // by `host::ShowcaseHost`, where an action dispatched from inside an
        // overlay still finds them. The view's fill touches the window's
        // corners, so it rounds them as the window does, a client-decorated
        // one by the theme's `window_radius` (gpui-component 0.9.1
        // window_border.rs:19-27); the status bar rounds the bottom two.
        let corners = gpui_component::window_corner_radii(window, cx);
        let frame = self.frame(window);
        let active = window.is_window_active();
        let (title, tools) = chrome::window_top_and_tools(self, frame, active, cx);
        let borders = chrome::frame_borders(frame, active, window, cx);
        // Inside the frame's borders the status bar rounds its bottom corners
        // by the window's less the border's width.
        let inner = match borders {
            Some((widths, _)) => gpui::Corners {
                bottom_left: gpui::px(
                    (f32::from(corners.bottom_left) - f32::from(widths.left.max(widths.bottom)))
                        .max(0.),
                ),
                bottom_right: gpui::px(
                    (f32::from(corners.bottom_right) - f32::from(widths.right.max(widths.bottom)))
                        .max(0.),
                ),
                ..corners
            },
            None => corners,
        };
        // The corners and the frame's borders are the window's own sides,
        // whatever the layout direction. Right to left the texts are
        // aligned by gpui-component's root (root.rs, `WindowState::style`).
        div()
            .relative()
            .size_full()
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .bg(background)
            .text_color(foreground)
            .track_focus(&self.focus_handle)
            .child(elements::record(&self.info_ui, "chrome.window"))
            .child(
                v_flex().size_full().children(title).child(
                    v_flex()
                        .debug_selector(|| CHROME_CLIENT_AREA.into())
                        .w_full()
                        .flex_1()
                        .min_h_0()
                        .when_some(borders, |area, (widths, fill)| {
                            area.border_l(widths.left)
                                .border_r(widths.right)
                                .border_b(widths.bottom)
                                .border_color(fill)
                                .rounded_bl(corners.bottom_left)
                                .rounded_br(corners.bottom_right)
                        })
                        .child(tools)
                        .child(
                            h_row(cx)
                                .w_full()
                                .flex_1()
                                // A flex item's minimum height is its content's
                                // unless it clips; the body has to fit under the
                                // toolbar, not push the window taller.
                                .overflow_hidden()
                                .child(div().flex_1().min_w_0().h_full().child(body)),
                        )
                        .child(chrome::status_bar(
                            self,
                            cx,
                            &environment,
                            environment_text,
                            shown,
                            inner,
                        )),
                ),
            )
            // Deferred at the highest priority, so it is the topmost hitbox:
            // dialogs, menus and popovers paint deferred themselves (gpui-base
            // dialog.rs, popup.rs), above any ordinary element, and a deferred
            // element is painted by priority wherever it sits in the tree; an
            // occluding box takes the pointer out of the hit test of
            // everything under it (gpui window.rs,
            // `HitboxBehavior::BlockMouse`), so no widget is hovered and the
            // inspector is handed no hover. A popup nested inside a deferred
            // overlay (a submenu) is prepainted later and still lands above.
            .when(self.pointer_shield, |root| {
                root.child(
                    gpui::deferred(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .occlude()
                            .debug_selector(|| POINTER_SHIELD.into()),
                    )
                    .with_priority(usize::MAX),
                )
            })
    }
}
