//! Demo helpers the pages share.

use std::{cell::RefCell, num::NonZeroU32, ops::Range, rc::Rc, time::Duration};

#[cfg(feature = "widgets")]
use crate::OVERLAYS_ROLE_DIALOG_CONTENT;
#[cfg(not(feature = "widgets"))]
use crate::{OVERLAYS_DIALOG_CLOSE, OVERLAYS_DIALOG_FOOTER};
use gpui::DefiniteLength;
use gpui::Focusable as _;
use gpui::{
    Action, AnyElement, App, Axis, ClickEvent, ClipboardItem, Context, Div, ElementId, Entity,
    FontWeight, Global, Hsla, ImageSource, Keystroke, Length, Pixels, Rems, RenderOnce,
    SharedString, Stateful, StyleRefinement, StyledText, Task, Window, div, prelude::*, px,
    relative, rems,
};
#[cfg(not(feature = "widgets"))]
use gpui::{KeyDownEvent, MouseButton, anchored, deferred};

#[cfg(not(feature = "widgets"))]
use crate::support::demo_border_width;
use gpui_base::{
    LayoutDirection, LogicalStyledExt as _, ResizeHandleContext, ResizeHandleRenderer,
};
use gpui_component::{
    ActiveTheme, ChildElement, Collapsible, Disableable as _, Icon, IconName, IndexPath,
    ResizablePanelGroup, ResizableState, Selectable, Side, Sizable, Size, StyledExt as _, TitleBar,
    WindowExt as _,
    accordion::Accordion,
    alert::Alert,
    attachment::{
        Attachment, AttachmentActions, AttachmentContent, AttachmentDescription, AttachmentMedia,
        AttachmentStatus, AttachmentTitle,
    },
    avatar::{Avatar, AvatarGroup},
    badge::Badge,
    breadcrumb::{Breadcrumb, BreadcrumbItem},
    bubble::{Bubble, BubbleVariant},
    button::{
        Button, ButtonCustomVariant, ButtonGroup, ButtonVariant, ButtonVariants, DropdownButton,
        Toggle, ToggleGroup, ToggleVariants as _,
    },
    calendar::{Calendar, CalendarState},
    carousel::{
        Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPagination,
        CarouselPaginationItem, CarouselPrevious, CarouselState,
    },
    chart::{AreaChart, BarChart, CandlestickChart, LineChart, PieChart, RadarChart, SankeyChart},
    checkbox::Checkbox,
    clipboard::Clipboard,
    color_picker::{ColorPicker, ColorPickerState, ColorSelect},
    command::{Command, CommandGroup, CommandItem, CommandState},
    date_picker::{DatePicker, DatePickerState},
    description_list::DescriptionList,
    dialog::{
        AlertDialog, Dialog, DialogButtonProps, DialogDescription, DialogEntrance, DialogTitle,
    },
    diff::{
        Diff, DiffDecoration, DiffHoverHighlight, DiffLinePosition, DiffLineRange, DiffSide,
        DiffSpanHighlight, DiffState,
    },
    empty::{
        Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant,
        EmptyTitle,
    },
    form::{Field, Form},
    grid_layout::{GridItem, GridLayoutState, grid_layout},
    group_box::{GroupBox, GroupBoxVariant, GroupBoxVariants as _},
    hover_card::HoverCard,
    input::{
        Editor, EditorState, InlayHintProvider, Input, InputGroup, InputGroupAddon,
        InputGroupAddonAlignment, InputGroupButton, InputGroupText, InputGroupTextarea, InputState,
        InputToken, NumberInput, OtpInput, OtpState, Rope, RopeExt as _, SpellChecker, Textarea,
        TextareaState,
    },
    kbd::Kbd,
    label::Label,
    link::Link,
    list::{List, ListDelegate, ListItem, ListState},
    live_region::LiveRegion,
    marker::{Marker, MarkerContent, MarkerIcon, MarkerLoadingStyle, MarkerVariant},
    menu::{DropdownMenu as _, PopupMenu, PopupMenuItem},
    message::{Message, MessageAlignment, MessageContent},
    message_scroller::{MessageScroller, MessageScrollerState},
    pagination::Pagination,
    plot::shape::SankeyLink,
    progress::{Progress, ProgressCircle},
    radio::{Radio, RadioGroup},
    rating::Rating,
    resizable_panel,
    select::SearchableVec,
    separator::Separator,
    setting::{
        NumberFieldOptions, SettingField, SettingGroup, SettingItem, SettingPage, SettingSection,
        Settings, SettingsState,
    },
    sheet::Sheet,
    shimmer::ShimmerText,
    sidebar::{
        Sidebar, SidebarFooter, SidebarHeader, SidebarItem, SidebarMenuItem, SidebarToggleButton,
    },
    skeleton::Skeleton,
    slider::{Slider, SliderState},
    speech::{SpeechButton, SpeechIndicator, SpeechState, SpeechWaveform},
    spinner::Spinner,
    status_bar::StatusBar,
    stepper::{Stepper, StepperItem},
    switch::Switch,
    tab::{Tab, TabBar},
    table::{
        DataTable, Table, TableBody, TableCaption, TableCell, TableDelegate, TableFooter,
        TableHead, TableHeader, TableRow, TableState,
    },
    tag::{Tag, TagVariant},
    text::{TextView, TextViewStyle},
    time_field::{TimeField, TimeFieldState},
    toolbar::{Toolbar, ToolbarGroup},
    tooltip::Tooltip,
    tree::{Tree, TreeState},
    v_flex,
};
#[cfg(not(feature = "widgets"))]
use gpui_component::{
    ThemeStyled as _,
    dialog::{DialogClose, DialogFooter},
    h_flex, h_resizable,
    menu::ContextMenuExt as _,
    notification::Notification,
    popover::Popover,
};
use lsp_types::{InlayHint, InlayHintKind, InlayHintLabel};
use native_theme::WidgetState;
use native_theme::icons::IconSet;
use native_theme_gpui::icons::with_spin_animation;
#[cfg(feature = "widgets")]
use native_theme_gpui::widgets;
#[cfg(feature = "widgets")]
use native_theme_gpui::widgets::{ContextMenuExt as _, h_resizable};
use native_theme_gpui::{AccessibilityPreferences, ActiveNativeTheme as _};

use crate::app::{ChoiceState, Quit, ShowPage};
use crate::elements;
#[cfg(not(feature = "widgets"))]
use crate::elements::ListedExt as _;
use crate::info::buttons::GhostChecked;
use crate::info::{self, InfoExt, InfoRegistry, WidgetInfo, as_rgba, native_info};
use crate::support::{
    CAROUSEL_SLIDES, ChatMessage, ChromeIcon, DIFF_DECORATED_LINE, DIFF_DECORATED_PATH,
    DIFF_SPAN_LINE, DIFF_SPAN_RANGE, GRID_LAYOUT_ITEMS, NativeStyled as _, RasterIcon,
    STEPPER_STEPS, SampleIcon, SampleListDelegate, SampleTableState, contrast_held, drawn_fill,
    drawn_state_fill, geometry, ghost_variant, h_row, inactive, metric, refined,
    requested_preferences, resolved, toolbar_variant, value, with_gap, with_padding,
};
use crate::{
    CHROME_APP_MENU_BAR, CHROME_SIDE_PANEL, CHROME_SIDE_PANEL_CONTENT, CHROME_SIDE_PANEL_SCROLL,
    CHROME_THEME_SETTINGS, DATA_TABLE_HEADER, FEEDBACK_LIVE_BUTTON, FEEDBACK_LIVE_REGION,
    INPUTS_GROUP_COPY, LAYOUT_SETTINGS_REVEAL, LAYOUT_SETTINGS_WORD_WRAP, OVERLAY_ABOUT_LINK,
    OVERLAY_ABOUT_NAME, OVERLAY_ABOUT_TEXT, OVERLAY_ABOUT_TITLE, OVERLAY_PALETTE,
    OVERLAY_PALETTE_TITLE, OVERLAY_PREFERENCES, PREF_HIGH_CONTRAST, PREF_REDUCE_MOTION,
    PREF_REDUCE_TRANSPARENCY, PREF_RIGHT_TO_LEFT, PROBE_CAROUSEL_LAST, PROBE_SETTINGS_ROW, Page,
    STATUS_ENVIRONMENT, STATUS_HOVERED, STATUS_MIDDLE, TREE_DEMO, probe,
};

pub(crate) mod charts;
pub(crate) mod chat_kit;
pub(crate) mod data_kit;
pub(crate) mod diff;
pub(crate) mod dock_kit;
pub(crate) mod editor;
pub(crate) mod inputs_kit;
pub(crate) mod layout_kit;
pub(crate) mod list_kit;
pub(crate) mod questionnaire;

/// The `Icon` `drawn` is: gpui-component's `icon` where the built-in set is
/// chosen, the chosen set's as an SVG otherwise, and `None` where that set
/// has none, or one in colours of its own, which an `Icon` would draw as a
/// mask of one colour (icon.rs, `IconSource`): for a widget that takes an
/// `Icon` and nothing else (`ChromeIcon::svg_only`). An SVG is drawn as
/// every `Icon` is, as a mask in the colour its widget gives it (gpui
/// window.rs, `Window::paint_svg`).
/// A part: the helper that places it reports.
fn chrome_icon(drawn: &ChromeIcon, icon: &IconName) -> Option<Icon> {
    match drawn {
        ChromeIcon::Builtin(_) => Some(Icon::new(icon.clone())),
        ChromeIcon::Loaded(_, bytes) => Some(Icon::default().data(bytes)),
        ChromeIcon::Raster(..) | ChromeIcon::Missing(_) | ChromeIcon::Unlisted(_) => None,
    }
}

/// What `drawn` is drawn as where its widget takes any element: the `Icon`
/// [`chrome_icon`] gives, or the chosen set's in colours of its own, as an
/// image, as the Icons page draws it; `None` where the set has none.
fn chrome_glyph(drawn: &ChromeIcon, icon: &IconName) -> Option<Glyph> {
    match drawn {
        ChromeIcon::Raster(name, raster) => Some(Glyph::Raster(name, raster.clone(), None)),
        other => chrome_icon(other, icon).map(Glyph::svg),
    }
}

/// The debug selector of a raster glyph of the icon `name`, for the
/// self-tests: `raster-<name>`.
pub(crate) fn raster_selector(name: &str) -> String {
    format!("raster-{name}")
}

/// An icon of the chosen set as a widget that takes any element draws it:
/// one a mask carries as an `Icon`, one in colours of its own as an
/// image (`gpui::img`), which takes no text colour.
#[derive(Clone, IntoElement)]
pub(crate) enum Glyph {
    Svg(Box<Icon>),
    /// The icon's name, its image, and the size it is drawn at;
    /// `None` draws it at the text size, as an `Icon` given no size is drawn
    /// (icon.rs, `Icon::into_svg`).
    Raster(&'static str, RasterIcon, Option<Size>),
}

impl Glyph {
    /// `icon` as a glyph.
    fn svg(icon: Icon) -> Self {
        Self::Svg(Box::new(icon))
    }

    /// The glyph at `size`, as `Sizable::with_size` sizes an `Icon`.
    fn with_size(self, size: Size) -> Self {
        match self {
            Self::Svg(icon) => Self::svg(icon.with_size(size)),
            Self::Raster(name, raster, _) => Self::Raster(name, raster, Some(size)),
        }
    }

    /// The glyph in `colour`: an `Icon`'s mask; an image keeps its own.
    fn text_color(self, colour: Hsla) -> Self {
        match self {
            Self::Svg(icon) => Self::svg(icon.text_color(colour)),
            raster @ Self::Raster(..) => raster,
        }
    }
}

impl RenderOnce for Glyph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self {
            Self::Svg(icon) => icon.into_any_element(),
            // Square, at the side an `Icon` of the same `Size` takes
            // (icon.rs, `Icon::into_svg`: `size_3`, `size_3p5`, `size_4`,
            // `size_6`, or the text size where it has none).
            Self::Raster(name, raster, size) => {
                let rem = window.rem_size();
                let side = match size {
                    Some(Size::Size(side)) => side,
                    Some(Size::XSmall) => rems(0.75).to_pixels(rem),
                    Some(Size::Small) => rems(0.875).to_pixels(rem),
                    Some(Size::Medium) => rems(1.).to_pixels(rem),
                    Some(Size::Large) => rems(1.5).to_pixels(rem),
                    None => window.text_style().font_size.to_pixels(rem),
                };
                gpui::img(raster.at(side, window, cx))
                    .flex_shrink_0()
                    .size(side)
                    .debug_selector(move || raster_selector(name))
                    .into_any_element()
            }
        }
    }
}

impl SampleIcon {
    /// The `Icon` a page sample draws where its widget takes an `Icon`
    /// alone, as `chrome_icon` gives it: `None` where the chosen icon theme
    /// has none a mask carries (`SampleIcon::svg_only`). A part: the
    /// sample that shows it reports.
    fn icon(&self) -> Option<Icon> {
        chrome_icon(&self.drawn, &self.icon)
    }

    /// The `Icon` at `size`, a size of the installed 0.8.0 theme, or at its
    /// own where that is `None`; `None` where the chosen icon theme has none.
    fn sized(&self, size: Option<Size>) -> Option<Icon> {
        self.icon().map(|icon| match size {
            Some(size) => icon.with_size(size),
            None => icon,
        })
    }

    /// The glyph a page sample draws where its widget takes any element,
    /// as `chrome_glyph` gives it: `None` where the chosen icon theme has
    /// none.
    fn glyph(&self) -> Option<Glyph> {
        chrome_glyph(&self.drawn, &self.icon)
    }

    /// The glyph at the installed 0.8.0 theme's size for the role the
    /// builder names, as [`sized_glyph`] sizes it; `None` where the
    /// chosen icon theme has none.
    #[cfg(not(feature = "widgets"))]
    fn glyph_sized(
        &self,
        cx: &App,
        role: fn(&native_theme::ResolvedTheme) -> native_theme_gpui::Mapped<Size>,
    ) -> Option<Glyph> {
        self.glyph().map(|glyph| sized_glyph(cx, glyph, role))
    }

    /// The glyph at `size`, a size builder's value as
    /// [`info::built`] evaluated it; its own size where that is `None`
    /// (0.8.0 spec §10, rule 0), and `None` where the chosen icon theme has none.
    fn glyph_at(&self, size: Option<&Size>) -> Option<Glyph> {
        self.glyph().map(|glyph| match size {
            Some(size) => glyph.with_size(*size),
            None => glyph,
        })
    }

    /// This sample for a widget that takes an `Icon` alone
    /// (`ChromeIcon::svg_only`), whose info then says what it shows.
    fn svg_only(&self) -> Self {
        Self {
            drawn: self.drawn.clone().svg_only(),
            ..self.clone()
        }
    }
}

/// `glyph` at the size the
/// `native_theme_gpui::geometry` builder `role` gives the installed 0.8.0 theme; its own
/// size where the theme states none, or before `native_theme_gpui::apply` ran (0.8.0 spec §10,
/// rule 0).
fn sized_glyph(
    cx: &App,
    glyph: Glyph,
    role: fn(&native_theme::ResolvedTheme) -> native_theme_gpui::Mapped<Size>,
) -> Glyph {
    match value(cx, role) {
        Some(Ok(size)) => glyph.with_size(size),
        _ => glyph,
    }
}

/// `glyph` at `size`, the size `info::native_value` gives a
/// `native_theme_gpui::geometry` icon-size builder (recording its line), or at its own
/// where that is `None`.
fn glyph_at(glyph: Glyph, size: Option<Size>) -> Glyph {
    match size {
        Some(size) => glyph.with_size(size),
        None => glyph,
    }
}

/// The side of the box a theme-drawn Button lays its icon in for an icon at
/// `size` ([`glyph_at`]), so that the box is the icon's: `None` for a size
/// upstream names (`Size::Medium`, ...), whose box stays the Button's own.
fn size_px(size: Option<Size>) -> Option<Pixels> {
    match size {
        Some(Size::Size(side)) => Some(side),
        _ => None,
    }
}

/// The window's icon for a title bar's leading end
/// (`native_theme_gpui::icons::window_icon`), and `info` with what the theme
/// leaves unstated for it.
fn window_icon_lead(
    cx: &App,
    icon: Option<&native_theme_gpui::icons::WindowIcon>,
    info: info::WidgetInfo,
) -> (Option<Div>, info::WidgetInfo) {
    match resolved(cx).map(|r| (r, native_theme_gpui::icons::window_icon(r, icon))) {
        Some((r, Ok(Some(lead)))) => {
            let line = format!(
                "laid out in the title bar's direction, {:?}: ThemeContext::title_bar_direction, the context's decoration_direction where set, else its direction; the showcase's context takes the direction the showcase is laid out in (app.rs, context) and leaves decoration_direction None, so its title bars follow the layout (kde-more.md K972)",
                r.context.title_bar_direction()
            );
            let gap = match metric(cx, native_theme_gpui::geometry::widget_gap) {
                Some(gap) => format!(
                    "{}px from the title, layout.widget_gap: the theme states no distance between the two",
                    info::px_text(gap.as_f32())
                ),
                None => "no distance from the title: the theme states none, nor layout.widget_gap"
                    .to_owned(),
            };
            let info = info
                .config("window icon", line)
                .config("window icon gap", gap);
            (Some(lead), info)
        }
        Some((_, Ok(None))) => (None, info),
        Some((_, Err(unstated))) => {
            let line = format!(
                "none placed: the theme states no value gpui can take at {}",
                unstated.home()
            );
            (None, info.config("window icon", line))
        }
        None => (None, info),
    }
}

/// The window's icon `lead` and the title `label` as one child of a title
/// bar, at its start: the icon first, last from right to left in the title
/// bar's direction. gpui-component's bar and the connector's spread their
/// children (title_bar.rs, `justify_between`), which would part the two.
/// They stand `layout.widget_gap` apart, no theme stating a distance of its
/// own there.
fn icon_and_title(cx: &App, lead: Option<Div>, label: SharedString) -> Div {
    let rtl = title_bar_rtl(cx);
    let (first, last) = if rtl { (None, lead) } else { (lead, None) };
    div()
        .debug_selector(|| "title-bar-title".into())
        .flex()
        .flex_row()
        .items_center()
        .gap(metric(cx, native_theme_gpui::geometry::widget_gap).unwrap_or_default())
        // The icon stands at its margin from the bar's top.
        .h_full()
        .min_w_0()
        .when(rtl, |title| title.ml_auto())
        .children(first)
        // Plain text, not a Label: `Label::render` sets `foreground` on its own
        // element (label.rs:244), which would hide the title-bar font's colour
        // `native_theme_gpui::geometry::title_bar` gives the bar.
        .child(
            div()
                .debug_selector(|| "title-bar-label".into())
                .min_w_0()
                .child(label),
        )
        .children(last)
}

/// A `TitleBar` refined by `native_theme_gpui::geometry::title_bar`, reading `label`,
/// holding the application's menus (`app_menus`) where the platform has no
/// menu bar of its own and the bar is not the window manager's own
/// ([`title_bar_holds_menus`]), and quitting the application from its close
/// button: the window's title bar, where the window was granted client-side
/// decorations (showcase-layout S8). While the window is not `active` the bar is
/// `native_theme_gpui::geometry::title_bar` of the theme resolved for an inactive window
/// (`support::inactive`), not of the active one, refined by
/// `native_theme_gpui::geometry::title_bar_inactive` in turn, so that no value of the
/// active window lies under the inactive bar.
pub(crate) fn title_bar(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    label: impl Into<SharedString>,
    menus: &Entity<MenuBar>,
    active: bool,
    icon: Option<&native_theme_gpui::icons::WindowIcon>,
) -> Stateful<Div> {
    let holds_menus = cfg!(not(target_os = "macos")) && title_bar_holds_menus(cx);
    let label: SharedString = label.into();
    let inactive_theme = (!active).then(|| inactive(cx)).flatten();
    // After `native_theme_gpui::geometry::title_bar` of the theme resolved for an
    // inactive window: upstream's gradient (title_bar.rs:527-530) drawn from that
    // theme's fill, flat under KWin's decoration, upstream's where the theme states
    // no fill (0.8.0 spec §10, rule 0); that theme's title colour and foot line too.
    let inactive = resolved(cx)
        .zip(inactive_theme)
        .map(|(r, inactive)| native_theme_gpui::geometry::title_bar_inactive(r, inactive));
    let applied = inactive.as_ref().and_then(|built| built.as_ref().ok());
    let mut bar_info = info::title_bar(cx.theme(), &label, resolved(cx), inactive_theme);
    let bar = match inactive_theme
        .or(resolved(cx))
        .map(native_theme_gpui::geometry::title_bar)
    {
        Some(Ok(style)) => {
            bar_info = bar_info.geometry("title_bar");
            refined(WindowTitleBar::new(), Some(&style))
        }
        Some(Err(unstated)) => {
            bar_info = bar_info.unmapped("title_bar", unstated);
            WindowTitleBar::new()
        }
        None => WindowTitleBar::new(),
    };
    // The caption buttons' looks of an inactive window (K1125).
    #[cfg(feature = "widgets")]
    let bar = match crate::support::inactive_shared(cx) {
        Some(theme) => bar.inactive(theme),
        None => bar,
    };
    // The glyphs KWin leaves out under an invalid title text (K1235, K1242).
    #[cfg(feature = "widgets")]
    let bar = match crate::support::system_colors(cx) {
        Some(colors) => bar.system_colors(&colors),
        None => bar,
    };
    bar_info = match &inactive {
        Some(Ok(_)) => bar_info.geometry("title_bar_inactive"),
        Some(Err(unstated)) => bar_info.unmapped("title_bar_inactive", *unstated),
        None => bar_info,
    };
    let (lead, bar_info) = window_icon_lead(cx, icon, bar_info);
    let bar = refined(bar, applied)
        // Linux only: upstream drops the handler on every other platform
        // (title_bar.rs:115-124). On Windows the OS acts on the X itself; macOS
        // draws its own controls.
        .on_close_window(|_, window, cx| window.dispatch_action(Box::new(Quit), cx));
    let title = icon_and_title(cx, lead, label);
    #[cfg(feature = "widgets")]
    let bar = bar.title(title);
    #[cfg(not(feature = "widgets"))]
    let bar = bar.child(title);
    let bar = bar.when(holds_menus, |bar| {
        bar.child(app_menus(ui, cx, info::MenuHost::TitleBar, menus))
    });
    bar.info(ui, "chrome-title-bar", bar_info)
}

/// Whether the window's title bar holds the application's menus under
/// client-side decorations: not where the theme states KWin's decoration
/// (`window.window_icon_rule` `KWinDecoration`, whose doc states the whole
/// bar KWin draws), the window manager's own bar (kde-breeze: KWin's bar,
/// kde-more.md K914, K1109, its height stated under the default title font
/// alone), which holds only the window's icon, its caption and its
/// buttons, the menus in a menu-bar row of their own under it (K809); else,
/// as gpui-component's bar lets them, in it.
pub(crate) fn title_bar_holds_menus(cx: &App) -> bool {
    !resolved(cx).is_some_and(|r| {
        r.window.window_icon_rule == Some(native_theme::WindowIconRule::KWinDecoration)
    })
}

/// The window's title bar: the connector's, which lays the caption buttons
/// out as the theme's `window.caption_layout` states them, where its widgets
/// are built; gpui-component's otherwise.
#[cfg(feature = "widgets")]
type WindowTitleBar = widgets::TitleBar;
#[cfg(not(feature = "widgets"))]
type WindowTitleBar = TitleBar;

/// Whether the installed theme lays the title bar out from right to left
/// (`ThemeContext::title_bar_direction`): in a direction the decoration
/// states of its own, else in the layout's ([`set_layout_direction`]).
fn title_bar_rtl(cx: &App) -> bool {
    resolved(cx).is_some_and(|r| r.context.title_bar_direction() == native_theme::Direction::Rtl)
}

/// A menu title's side and top/bottom padding where neither
/// `menu_bar.item(NONE)` nor `menu.item(NONE)` states the side's padding: upstream's for a title of its `AppMenuBar`, a Small
/// compact Button (button/button.rs:777-780, `px_1p5`) given `py_0p5`
/// (menu/app_menu_bar.rs:535).
#[cfg(not(feature = "widgets"))]
const MENU_TITLE_PADDING_X: Rems = rems(0.375);
#[cfg(not(feature = "widgets"))]
const MENU_TITLE_PADDING_Y: Rems = rems(0.125);

/// A menu row's side padding where `menu.item(NONE)` states no side's padding,
/// and its height where neither `menu.item(NONE).max_size[1]` nor a vertical padding
/// side is stated: upstream's `PopupMenu` row at the default Size, in rems
/// since gpui-component 0.9.0 (gpui-component 0.9.1
/// menu/popup_menu.rs:1328, `INNER_PADDING`; :1334, the item height), so
/// both follow the window's rem, the theme's font size. The height takes
/// the connector's control-height rule (geometry.rs, `height_rule`): it
/// is the row's height at a text scale of 1 or less and its minimum above.
#[cfg(not(feature = "widgets"))]
pub(crate) const MENU_ROW_PADDING_X: Rems = rems(0.5);
pub(crate) const MENU_ROW_HEIGHT: Rems = rems(1.625);

/// What upstream's `PopupMenu` leaves round and between its rows, and
/// between a row's label and its shortcut (menu/popup_menu.rs:2045-2047,
/// `p_1`, `gap_y_0p5`, `min_w(rems(8.))`; :1762, `gap_3`); the model states
/// none of them.
#[cfg(not(feature = "widgets"))]
const MENU_POPUP_PADDING: Rems = rems(0.25);
#[cfg(not(feature = "widgets"))]
pub(crate) const MENU_POPUP_ROW_GAP: Rems = rems(0.125);
#[cfg(not(feature = "widgets"))]
const MENU_POPUP_MIN_WIDTH: Rems = rems(8.);
#[cfg(not(feature = "widgets"))]
const MENU_SHORTCUT_GAP: Rems = rems(0.75);

/// A menu separator's thickness without a native theme: the height of
/// upstream's `PopupMenu` separator row (menu/popup_menu.rs:1664-1672,
/// `h(px(2.))`, with a 1px line along its bottom). With one, it is
/// `separator.thickness`.
#[cfg(not(feature = "widgets"))]
const MENU_SEPARATOR: Pixels = px(2.);

/// The two blurred layers of the popup's drop shadow where `popover.panel`
/// leaves its shadows unstated, as (y offset, blur radius, spread radius),
/// drawn in `colors.shadow`, as the connector's tooltip builder draws an
/// unstated shadow (native-theme-gpui mapping/builders.rs, `tooltip`): these
/// are gpui-component's popup surface shadow's (gpui-component 0.10.0
/// src/styled.rs:59, `popover_shadow`, its layers at :68-73), without its
/// ring (:65-67), whose place the frame takes.
#[cfg(not(feature = "widgets"))]
const MENU_POPUP_SHADOW: [(Pixels, Pixels, Pixels); 2] =
    [(px(4.), px(3.), px(-1.)), (px(2.), px(2.), px(-2.))];

/// The menu popup's drop shadow as `panel`, the popover's panel, states it:
/// upstream's [`MENU_POPUP_SHADOW`] in `ink` where its shadows are
/// unstated (0.8.0 spec §10, rule 0), none where they are stated as none, and
/// `popover.panel.shadows` where it states layers, a geometry the
/// connector's builders have no form for (native-theme-gpui
/// mapping/builders.rs, `tooltip`).
#[cfg(not(feature = "widgets"))]
pub(crate) fn menu_popup_shadow(
    panel: &native_theme::PartStyle,
    ink: Hsla,
) -> Result<Vec<gpui::BoxShadow>, &'static str> {
    match (
        panel.stated.contains(native_theme::PartStated::SHADOWS),
        &panel.shadows,
    ) {
        (false, _) => Ok(MENU_POPUP_SHADOW
            .iter()
            .map(|&(y, blur, spread)| {
                gpui::BoxShadow::new(px(0.), y, ink)
                    .blur_radius(blur)
                    .spread_radius(spread)
            })
            .collect()),
        (true, None) => Ok(Vec::new()),
        (true, Some(_)) => Err("popover.panel.shadows"),
    }
}

/// `over`'s stated sides, each in place of `under`'s, as
/// `native_theme_gpui::padding_of` gives a part's sides (top, right, bottom, left).
#[cfg(not(feature = "widgets"))]
fn padding_over(over: [Option<f32>; 4], under: [Option<f32>; 4]) -> [Option<f32>; 4] {
    let [top, right, bottom, left] = over;
    let [under_top, under_right, under_bottom, under_left] = under;
    [
        top.or(under_top),
        right.or(under_right),
        bottom.or(under_bottom),
        left.or(under_left),
    ]
}

/// The outline a pressed menu row takes in place of the hover one, from
/// `pressed`, `menu.item(PRESSED)` asked of the pressed state alone (0.8.0 spec
/// §2, `from_state`): the stroke a rule states for it, at its width, a
/// stroke stated as none transparent and 0 wide (0.8.0 spec §10, rule 2). `None`
/// where no rule states one: the row keeps its hover outline, gpui's own
/// treatment of a pressed item, which gpui-component draws as a hovered one
/// (menu/menu_item.rs, `MenuItemElement::render`: a hover style and no
/// pressed one).
#[cfg(not(feature = "widgets"))]
pub(crate) fn menu_pressed_edge(pressed: &native_theme::PartStyle) -> Option<(Hsla, Pixels)> {
    native_theme_gpui::state_stroke_color_of(pressed)
        .zip(native_theme_gpui::stroke_width_of(pressed))
        .map(|(colour, width)| (colour, px(width)))
}

/// Whether a rule states `part`'s stroke for the queried state (0.8.0 spec §2,
/// `from_state`) in a form gpui cannot draw, not one stroke of one colour
/// nor none (`Stroke::Complex`, per side and not reduced by
/// `Stroke::prevailing`): the home is then unmapped, not unstated,
/// and the row keeps gpui's own outline for the state (0.8.0 spec §10, rule 0).
pub(crate) fn state_stroke_unmapped(part: &native_theme::PartStyle) -> bool {
    part.from_state.contains(native_theme::PartStated::STROKE)
        && native_theme_gpui::state_stroke_color_of(part).is_none()
}

/// A hovered menu row's fill and text, as the connector's hover rule writes
/// them into gpui's `accent` and `accent_foreground` (native-theme-gpui
/// native-theme-gpui/mapping.rs, `menu_hover_fill`, `menu_hover_label`): the fill a rule
/// states for `menu.item(HOVER)` (0.8.0 spec §2, `from_state`), else `t`'s
/// `accent`, the hovered item's fill gpui-component paints (gpui-component
/// 0.10.0 `menu/menu_item.rs:134-137`); the text a rule states for
/// `menu.item_label(HOVER)`, else over a stated hover fill the label at
/// rest, `label` (0.8.0 spec §10, rule 0a: a label is chosen for the fill it lies
/// on), else `t`'s `accent_foreground` (0.8.0 spec §10, rule 0). The value at rest
/// is never taken for a hover no rule states.
#[cfg(not(feature = "widgets"))]
pub(crate) fn menu_hover_of(
    hovered: &native_theme::PartStyle,
    hovered_label: &native_theme::TextStyle,
    label: &native_theme::TextStyle,
    t: &gpui_component::theme::Theme,
) -> (Hsla, Hsla) {
    let fill = drawn_state_fill(hovered);
    let text = native_theme_gpui::state_text_color_of(hovered_label)
        .or_else(|| fill.and_then(|_| native_theme_gpui::text_color_of(label)));
    (
        fill.unwrap_or(t.accent),
        text.unwrap_or(t.accent_foreground),
    )
}

/// The pressed outline a row's edge box draws: `pressed` where the row
/// has a hover outline it replaces, or is itself a line; `None` where
/// there is neither, so a pressed outline of no width adds no box.
#[cfg(not(feature = "widgets"))]
fn pressed_edge_drawn(
    hover: Option<(Hsla, Pixels)>,
    pressed: Option<(Hsla, Pixels)>,
) -> Option<(Hsla, Pixels)> {
    pressed.filter(|(_, width)| hover.is_some() || width.as_f32() > 0.0)
}

/// The installed 0.8.0 theme's menu, as the showcase draws a menu title and
/// a menu row, property by property (0.8.0 spec §10, rule 0): the rows' look the
/// Overlays page's menu rows take too ([`MenuRowsLook`], over
/// [`MenuRowsParts`]), `menu.item_label(NONE)`'s font and a row's size as
/// `native_theme_gpui::geometry::menu_item` refines a menu item, a title's `menu_bar.item`
/// fills, text and padding, `menu.item(NONE)`'s padding sides
/// (platform-facts §2.6: the items are rectangular), and the popup's
/// separator, row inset and shadow; each property the theme leaves without
/// a value gpui can take is upstream's own for that property alone.
#[cfg(not(feature = "widgets"))]
#[derive(Clone)]
pub(crate) struct MenuLook {
    /// `native_theme_gpui::geometry::menu_item`: a row's font, stated padding sides and
    /// height; `None` where `menu.item_label(NONE)`'s font has no value gpui
    /// can take, the rows and titles then in upstream's `text_sm`
    /// (menu/popup_menu.rs, `PopupMenu::render_item`).
    item: Option<StyleRefinement>,
    /// `menu_bar.item_label(NONE).color`, a title's text, else
    /// `menu.item_label(NONE).color`; `None` where neither is stated: the
    /// title keeps the text it sits in.
    title_text: Option<Hsla>,
    /// The rows' look: their text, hover, press, outlines and corners, the
    /// popup's fill and frame.
    rows: MenuRowsLook,
    /// A title's fill under the pointer and while its menu is open, and its
    /// text in each: the fill and the colour a rule states for
    /// `menu_bar.item(HOVER)` and `menu_bar.item_label(HOVER)`, else the
    /// hovered row's; and for `menu_bar.item(OPEN)` and
    /// `menu_bar.item_label(OPEN)`, else gpui-component's own open title, a
    /// selected Ghost button (gpui-component 0.10.0 menu/app_menu_bar.rs,
    /// `AppMenu::render`: `.ghost()` and `.open(is_open)`): the fill
    /// `secondary_active` (button/button.rs, `ButtonVariant::selected`), the
    /// text the title's at rest, `title_text` (a Ghost's text is
    /// `secondary_foreground` at rest and selected alike,
    /// `ButtonVariant::text_color`).
    bar_hover: Hsla,
    bar_open: Hsla,
    bar_hover_text: Hsla,
    bar_open_text: Option<Hsla>,
    /// `menu.item(NONE)`'s padding sides.
    padding: [Option<f32>; 4],
    /// A title's padding: `menu_bar.item(NONE)`'s sides over `padding`.
    title_padding: [Option<f32>; 4],
    /// `menu.item(NONE).max_size[1]` and `min_size[1]`, which
    /// `native_theme_gpui::geometry::menu_item` sets as the row's height and least height.
    row_height: Option<Pixels>,
    min_row_height: Option<Pixels>,
    /// Whether the theme's text scale is above 1, where a fixed height
    /// becomes a minimum (geometry.rs, `height_rule`).
    text_scaled_up: bool,
    /// `menu.separator(NONE).fill`, else the `border` token the popup's
    /// separator takes before a theme is installed.
    separator: Hsla,
    /// `menu.panel(NONE)`'s padding sides over `popover.panel`'s: round the
    /// popup's rows.
    popup_padding: [Option<f32>; 4],
    /// The gap between the popup's rows: none where `menu.panel(NONE)`
    /// states a top or bottom padding (Breeze's rows touch), else
    /// upstream's [`MENU_POPUP_ROW_GAP`].
    popup_row_gap: Option<Rems>,
    /// The popup's drop shadow ([`menu_popup_shadow`]); `None` where
    /// `popover.panel` states layers gpui cannot take: `popover_style`'s own
    /// stays.
    popup_shadow: Option<Vec<gpui::BoxShadow>>,
}

#[cfg(not(feature = "widgets"))]
impl MenuLook {
    /// The menu's look under `r`, property by property over `t`, the
    /// installed gpui theme: the rows' as [`MenuRowsLook::of`] gives it, the
    /// popup's frame where neither panel states one `popover_style`'s own
    /// (gpui-component 0.10.0 src/styled.rs:186-194: no border, its ring
    /// and shadow, rounded `radius`).
    pub(crate) fn of(r: &native_theme::ResolvedTheme, t: &gpui_component::theme::Theme) -> Self {
        Self::of_parts(r, &MenuRowsParts::of(r), t)
    }

    /// [`of`](Self::of) with the rows' and the popup's parts
    /// `parts`, `MenuRowsParts::of(r)` there.
    pub(crate) fn of_parts(
        r: &native_theme::ResolvedTheme,
        parts: &MenuRowsParts,
        t: &gpui_component::theme::Theme,
    ) -> Self {
        let (m, bar) = (&r.menu, &r.menu_bar);
        let rows = MenuRowsLook::of(parts, t, px(0.));
        let bar_hover = drawn_state_fill(&bar.item(WidgetState::HOVER)).unwrap_or(rows.hover);
        let bar_hover_text =
            native_theme_gpui::state_text_color_of(&bar.item_label(WidgetState::HOVER))
                .unwrap_or(rows.hover_text);
        let padding = native_theme_gpui::padding_of(&parts.rest);
        let [panel_top, _, panel_bottom, _] = native_theme_gpui::padding_of(&parts.panel);
        let title_text = native_theme_gpui::text_color_of(&bar.item_label(WidgetState::NONE))
            .or_else(|| native_theme_gpui::text_color_of(&parts.label));
        Self {
            item: native_theme_gpui::geometry::menu_item(r).ok(),
            title_text,
            bar_hover,
            bar_open: drawn_state_fill(&bar.item(WidgetState::OPEN)).unwrap_or(t.secondary_active),
            bar_hover_text,
            bar_open_text: native_theme_gpui::state_text_color_of(
                &bar.item_label(WidgetState::OPEN),
            )
            .or(title_text),
            padding,
            title_padding: padding_over(
                native_theme_gpui::padding_of(&bar.item(WidgetState::NONE)),
                padding,
            ),
            row_height: parts.rest.max_size[1].map(px),
            min_row_height: parts.rest.min_size[1].map(px),
            text_scaled_up: r.context.text_scale > 1.0,
            separator: drawn_fill(&m.separator(WidgetState::NONE)).unwrap_or(t.border),
            popup_padding: padding_over(
                native_theme_gpui::padding_of(&parts.panel),
                native_theme_gpui::padding_of(&parts.popover),
            ),
            popup_row_gap: (panel_top.is_none() && panel_bottom.is_none())
                .then_some(MENU_POPUP_ROW_GAP),
            popup_shadow: menu_popup_shadow(&parts.popover, info::stated(r.colors.shadow)).ok(),
            rows,
        }
    }

    /// The look with a resting title lettered as in an inactive window,
    /// `r` the theme resolved for one (`support::inactive`): no menu is open
    /// and nothing answers the pointer there but by the active look.
    fn in_inactive_window(self, r: &native_theme::ResolvedTheme) -> Self {
        Self {
            title_text: native_theme_gpui::text_color_of(&r.menu_bar.item_label(WidgetState::NONE))
                .or(self.title_text),
            ..self
        }
    }

    /// The rows' look.
    pub(crate) fn rows(&self) -> &MenuRowsLook {
        &self.rows
    }

    /// `el` in the font `native_theme_gpui::geometry::menu_item` sets, else upstream's
    /// `text_sm`.
    fn font<E: Styled>(&self, mut el: E) -> E {
        match &self.item {
            Some(item) => {
                el.text_style().refine(&item.text);
                el
            }
            None => el.text_sm(),
        }
    }

    /// `title` as a menu title, in the font `native_theme_gpui::geometry::menu_item`
    /// sets, padded by `title_padding`, and filled `bar_open` and lettered
    /// `bar_open_text` where `selected` (its menu is open, under the pointer
    /// too; where that is `None`, in the text it sits in), filled `bar_hover`
    /// and lettered `bar_hover_text` under the pointer.
    pub(crate) fn title(&self, title: Stateful<Div>, selected: bool) -> Stateful<Div> {
        let (hover, hover_text) = (self.bar_hover, self.bar_hover_text);
        padded(
            self.font(title),
            self.title_padding,
            Some(MENU_TITLE_PADDING_X),
            Some(MENU_TITLE_PADDING_Y),
        )
        .when_some(self.rows.radius, |title, radius| title.rounded(radius))
        .map(|title| {
            if selected {
                title
                    .bg(self.bar_open)
                    .when_some(self.bar_open_text, |title, text| title.text_color(text))
            } else {
                title
                    .when_some(self.title_text, |title, text| title.text_color(text))
                    .hover(move |style| style.bg(hover).text_color(hover_text))
            }
        })
    }

    /// A popup row, refined by `native_theme_gpui::geometry::menu_item` before the
    /// caller's own style (its label-to-shortcut gap replaces the builder's
    /// icon gap), with the fallbacks on what the theme leaves unstated: an
    /// unstated left or right is padded by `MENU_ROW_PADDING_X`
    /// ([`padded`], over the stated sides the builder set already), an
    /// unstated top or bottom by nothing. Where the builder has no font gpui
    /// can take, the row is upstream's `text_sm` and, unless a top or bottom
    /// padding is stated, `MENU_ROW_HEIGHT` tall. Its sides follow the
    /// theme's direction already ([`padded`]); its children run left to
    /// right, which the menu turns with the layout direction.
    pub(crate) fn row(&self, lit: bool) -> Div {
        // The shortcut is the plain text of a Kbd without its appearance
        // (kbd.rs:251-253), which takes the row's font and line box.
        let row = match &self.item {
            Some(item) => h_flex().refine_style(item),
            None => h_flex().text_sm(),
        };
        let row = padded(row, self.padding, Some(MENU_ROW_PADDING_X), None)
            .when_some(self.rows.radius, |row, radius| row.rounded(radius))
            .relative()
            .group(MENU_ROW_GROUP);
        let no_height =
            self.item.is_none() || (self.row_height.is_none() && self.min_row_height.is_none());
        let [top, _, bottom, _] = self.padding;
        let row = match (no_height, top, bottom) {
            (true, None, None) if self.text_scaled_up => row.min_h(MENU_ROW_HEIGHT).h_auto(),
            (true, None, None) => row.h(MENU_ROW_HEIGHT),
            _ => row,
        };
        if lit {
            row.bg(self.rows.hover).text_color(self.rows.hover_text)
        } else {
            row.text_color(self.rows.text)
        }
    }
}

/// `el` padded by the sides of `sides`, a part's padding as
/// `native_theme_gpui::padding_of` reads it (top, right, bottom, left, each `None` where
/// unstated), and on a side it leaves unstated by `x` (left and right) or
/// `y` (top and bottom), where given: a side neither states is left as it
/// is. Physical sides, set as they are in either layout direction: a
/// resolved theme's follow its context's direction already
/// (`native_theme::ThemeContext::direction`), which is the layout's
/// (`app.rs`, `try_install`).
fn padded<E: Styled, L: Into<DefiniteLength> + Copy>(
    el: E,
    sides: [Option<f32>; 4],
    x: Option<L>,
    y: Option<L>,
) -> E {
    let [top, right, bottom, left] = sides;
    let side = |stated: Option<f32>, unstated: Option<L>| -> Option<DefiniteLength> {
        stated.map(|v| px(v).into()).or(unstated.map(Into::into))
    };
    let el = match side(top, y) {
        Some(v) => el.pt(v),
        None => el,
    };
    let el = match side(right, x) {
        Some(v) => el.pr(v),
        None => el,
    };
    let el = match side(bottom, y) {
        Some(v) => el.pb(v),
        None => el,
    };
    match side(left, x) {
        Some(v) => el.pl(v),
        None => el,
    }
}

/// A menu's title in the showcase's menu bar: the Popover's trigger,
/// selected while its menu is open.
#[cfg(not(feature = "widgets"))]
#[derive(IntoElement)]
struct MenuTitle {
    ix: usize,
    name: SharedString,
    look: Option<MenuLook>,
    selected: bool,
    /// Where the title records the colour its text is laid out in, for the
    /// self-tests (`elements::label_probe`).
    #[cfg(test)]
    ui: Entity<InfoRegistry>,
}

#[cfg(not(feature = "widgets"))]
impl Selectable for MenuTitle {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    fn is_selected(&self) -> bool {
        self.selected
    }
}

#[cfg(not(feature = "widgets"))]
impl RenderOnce for MenuTitle {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let title = div()
            .id(("menu-title", self.ix))
            .flex()
            .items_center()
            .cursor_default()
            .debug_selector({
                let name = self.name.clone();
                move || format!("menu-title-{name}")
            })
            .child(self.name.clone());
        #[cfg(test)]
        let title = title.child(crate::elements::label_probe(
            &self.ui,
            format!("menu-title-{}", self.name),
        ));
        match self.look {
            Some(look) => look.title(title, self.selected),
            None => title
                .px(MENU_TITLE_PADDING_X)
                .py(MENU_TITLE_PADDING_Y)
                .text_sm(),
        }
    }
}

/// One row of a menu the showcase draws.
#[cfg(not(feature = "widgets"))]
enum MenuRow {
    Separator,
    Action(SharedString, Box<dyn Action>),
}

/// The application's menus (`chrome::menus`), each as its title and rows.
#[cfg(not(feature = "widgets"))]
fn app_menu_rows() -> Vec<(SharedString, Vec<MenuRow>)> {
    crate::chrome::menus()
        .into_iter()
        .map(|menu| {
            let rows = menu
                .items
                .into_iter()
                .filter_map(|item| match item {
                    gpui::MenuItem::Separator => Some(MenuRow::Separator),
                    gpui::MenuItem::Action { name, action, .. } => {
                        Some(MenuRow::Action(name, action))
                    }
                    _ => None,
                })
                .collect();
            (menu.name, rows)
        })
        .collect()
}

/// The next of `menu`'s rows a key moves the highlight to from `from`:
/// forward (`down`) or back, over the separators, wrapping at the ends, and
/// the first (or last) where nothing is highlighted yet.
#[cfg(not(feature = "widgets"))]
fn next_row(menu: &[MenuRow], from: Option<usize>, forward: bool) -> Option<usize> {
    let actions: Vec<usize> = menu
        .iter()
        .enumerate()
        .filter(|(_, row)| matches!(row, MenuRow::Action(..)))
        .map(|(ix, _)| ix)
        .collect();
    let at = from.and_then(|from| actions.iter().position(|&ix| ix == from));
    let next = match (at, forward) {
        (None, true) => Some(0),
        (None, false) => actions.len().checked_sub(1),
        (Some(at), true) => at.saturating_add(1).checked_rem(actions.len()),
        (Some(at), false) => at
            .saturating_add(actions.len().saturating_sub(1))
            .checked_rem(actions.len()),
    };
    next.and_then(|at| actions.get(at).copied())
}

/// The application's menus (`chrome::menus`) as the showcase draws them: a
/// title per menu, each opening its popup under it, with the keyboard of
/// upstream's `AppMenuBar` and `PopupMenu` (menu/app_menu_bar.rs,
/// `AppMenuBar`: Left and Right move to the neighbouring menu, Escape closes
/// it; menu/popup_menu.rs, `PopupMenu`: Up and Down move between the items,
/// Enter runs one). An open menu holds the keyboard focus and hands it back
/// on closing, as `AppMenuBar` restores its action context, so an item's
/// action is dispatched from the element that had the focus.
///
/// Not upstream's `AppMenuBar`: its titles are Small ghost Buttons and its
/// menus `PopupMenu`s, which set `text_sm`, a rounded hover in `accent` and
/// the `popover` fill on themselves (menu/app_menu_bar.rs,
/// `AppMenu::render`; menu/popup_menu.rs, `PopupMenu::render_item`), so the
/// model's `menu.item_label`, its rectangular items and `menu.panel(NONE).fill`
/// would not reach them. The row that holds it reports it
/// ([`app_menus`]). Built without `widgets`, which draws
/// `native_theme_gpui::widgets::MenuBar` in its place.
#[cfg(not(feature = "widgets"))]
pub(crate) struct MenuBar {
    /// Where the titles and the Theme menu's rows report their layout.
    ui: Entity<InfoRegistry>,
    open: Option<usize>,
    highlighted: Option<usize>,
    focus: gpui::FocusHandle,
    restore: Option<gpui::FocusHandle>,
}

/// The application's menus (`chrome::menus`) as
/// `native_theme_gpui::widgets::MenuBar` draws them, its titles and the
/// Theme menu's panel, rows and shortcut recorded as the elements of
/// docs/showcase-elements.toml they are. The row that holds it reports it
/// ([`app_menus`]).
#[cfg(feature = "widgets")]
pub(crate) struct MenuBar {
    bar: Entity<widgets::MenuBar>,
}

#[cfg(feature = "widgets")]
impl MenuBar {
    pub(crate) fn new(ui: Entity<InfoRegistry>, cx: &mut Context<Self>) -> Self {
        let bar = cx.new(|cx| {
            // The row draws the bar's fill and its line, its own padding
            // included (`menu_bar`); in the title bar the title bar's fill
            // shows through.
            let mut bar = widgets::MenuBar::of(crate::chrome::marked(crate::chrome::menus()), cx)
                .unfilled()
                .mnemonics();
            bar.part_bounds(Rc::new(move |part, bounds, window, cx| {
                if let Some(id) = menu_part_element(part) {
                    #[cfg(test)]
                    let colour = window.text_style().color;
                    let presence = crate::info::begin_record(&ui, id.into(), window, cx);
                    ui.update(cx, |r, _| {
                        r.record_layout(id, bounds, presence);
                        #[cfg(test)]
                        r.text_colours.insert(id, colour);
                    });
                }
            }));
            bar
        });
        // The theme resolved for an inactive window, which the bar is drawn
        // from while the window is not the active one: the one installed now,
        // then each install's as it replaces it.
        let inactive = crate::support::inactive_shared(cx);
        bar.update(cx, |bar, cx| bar.set_inactive(inactive, cx));
        cx.observe_global::<crate::support::Inactive>(|this: &mut Self, cx| {
            let inactive = crate::support::inactive_shared(cx);
            this.bar
                .update(cx, |bar, cx| bar.set_inactive(inactive, cx));
        })
        .detach();
        Self { bar }
    }

    /// The bar the showcase draws.
    #[cfg(test)]
    pub(crate) fn bar(&self) -> &Entity<widgets::MenuBar> {
        &self.bar
    }

    /// The open menu, by its index in `chrome::menus`.
    #[cfg(test)]
    pub(crate) fn open_menu(&self, cx: &App) -> Option<usize> {
        self.bar.read(cx).open_menu().map(|(ix, _)| ix)
    }

    /// Opens the menu titled `name`, compared without case and with the
    /// title's mnemonic marks stripped, as it shows (`--open-menu`);
    /// an error naming the menus where none is titled so, and for every name
    /// where `menus_are_the_systems`: the macOS system menu bar holds the
    /// menus there, and the window draws none
    /// (`native_theme_showcase_support::cli::open_menu`).
    pub(crate) fn open_named(
        &mut self,
        name: &str,
        menus_are_the_systems: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let bar = self.bar.read(cx);
        let titles: Vec<String> = (0..bar.len())
            .filter_map(|ix| bar.title_of(ix))
            .map(|title| native_theme::fonts::qt_strip_mnemonics(title).into_owned())
            .collect();
        let names: Vec<&str> = titles.iter().map(|title| title.as_ref()).collect();
        let name =
            native_theme_showcase_support::cli::open_menu(name, &names, menus_are_the_systems)?;
        if let Some(ix) = names.iter().position(|title| title.to_lowercase() == name) {
            self.bar
                .update(cx, |bar, cx| bar.open(ix, false, window, cx));
        }
        Ok(())
    }
}

/// The element of docs/showcase-elements.toml the menu bar's `part` is:
/// a title, or the Theme menu's panel, a row or its shortcut.
#[cfg(feature = "widgets")]
fn menu_part_element(part: widgets::MenuPart) -> Option<&'static str> {
    match part {
        widgets::MenuPart::Title(ix) => MENU_TITLES.get(ix).copied(),
        widgets::MenuPart::Panel(THEME_MENU) => Some(THEME_MENU_FRAME),
        widgets::MenuPart::Row(THEME_MENU, ix) => THEME_MENU_ROWS.get(ix).copied(),
        widgets::MenuPart::Shortcut(THEME_MENU, ix) => (THEME_MENU_ROWS.get(ix).copied()
            == Some(THEME_MENU_PREFERENCES))
        .then_some(THEME_MENU_PREFERENCES_SHORTCUT),
        _ => None,
    }
}

#[cfg(feature = "widgets")]
impl Render for MenuBar {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.bar.clone()
    }
}

#[cfg(not(feature = "widgets"))]
impl MenuBar {
    pub(crate) fn new(ui: Entity<InfoRegistry>, cx: &mut Context<Self>) -> Self {
        Self {
            ui,
            open: None,
            highlighted: None,
            focus: cx.focus_handle(),
            restore: None,
        }
    }

    /// The open menu, by its index in `chrome::menus`.
    #[cfg(test)]
    pub(crate) fn open_menu(&self) -> Option<usize> {
        self.open
    }

    /// Opens the menu titled `name`, compared without case (`--open-menu`);
    /// an error naming the menus where none is titled so, and for every name
    /// where `menus_are_the_systems`: the macOS system menu bar holds the
    /// menus there, and the window draws none
    /// (`native_theme_showcase_support::cli::open_menu`).
    pub(crate) fn open_named(
        &mut self,
        name: &str,
        menus_are_the_systems: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let menus = app_menu_rows();
        let titles: Vec<&str> = menus.iter().map(|(title, _)| title.as_ref()).collect();
        let name =
            native_theme_showcase_support::cli::open_menu(name, &titles, menus_are_the_systems)?;
        if let Some(ix) = titles.iter().position(|title| title.to_lowercase() == name) {
            self.open(ix, window, cx);
        }
        Ok(())
    }

    fn open(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_none() {
            self.restore = window.focused(cx);
            self.focus.focus(window, cx);
        }
        self.open = Some(ix);
        self.highlighted = None;
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.take().is_none() {
            return;
        }
        self.highlighted = None;
        match self.restore.take() {
            Some(focus) => focus.focus(window, cx),
            None => window.blur(cx),
        }
        cx.notify();
    }

    /// Close the menu, then dispatch `action` from the focus it handed back.
    fn run(&mut self, action: &dyn Action, window: &mut Window, cx: &mut Context<Self>) {
        let action = action.boxed_clone();
        self.close(window, cx);
        window.dispatch_action(action, cx);
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.open else {
            return;
        };
        let menus = app_menu_rows();
        let count = menus.len();
        let rows = menus
            .get(open)
            .map(|(_, rows)| rows.as_slice())
            .unwrap_or(&[]);
        // Right to left the next menu stands to the left.
        let key = match event.keystroke.key.as_str() {
            "left" if LayoutDirection::global(cx).is_rtl() => "right",
            "right" if LayoutDirection::global(cx).is_rtl() => "left",
            key => key,
        };
        match key {
            "escape" => self.close(window, cx),
            "left" => {
                if let Some(ix) = open
                    .saturating_add(count.saturating_sub(1))
                    .checked_rem(count)
                {
                    self.open(ix, window, cx);
                }
            }
            "right" => {
                if let Some(ix) = open.saturating_add(1).checked_rem(count) {
                    self.open(ix, window, cx);
                }
            }
            "down" | "up" => {
                self.highlighted = next_row(rows, self.highlighted, event.keystroke.key == "down");
                cx.notify();
            }
            "enter" => {
                let action = self.highlighted.and_then(|ix| match rows.get(ix) {
                    Some(MenuRow::Action(_, action)) => Some(action.boxed_clone()),
                    _ => None,
                });
                if let Some(action) = action {
                    self.run(action.as_ref(), window, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
    }

    /// The popup of the open menu: its `rows`, drawn in `look` where a
    /// native theme is installed; a click, or Enter on the highlighted row,
    /// runs a row's action and closes the popup, and a press outside it
    /// closes it.
    fn popup(
        &self,
        rows: &[MenuRow],
        look: Option<&MenuLook>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let highlighted = self.highlighted;
        let ui = &self.ui;
        let listed = |ix: usize| {
            self.open
                .filter(|&open| open == THEME_MENU)
                .and_then(|_| THEME_MENU_ROWS.get(ix).copied())
        };
        let body = match look {
            Some(look) => padded(
                v_flex(),
                look.popup_padding,
                Some(MENU_POPUP_PADDING),
                Some(MENU_POPUP_PADDING),
            )
            .when_some(look.popup_row_gap, |body, gap| body.gap(gap)),
            None => v_flex().p(MENU_POPUP_PADDING).gap(MENU_POPUP_ROW_GAP),
        };
        let body = body
            .min_w(MENU_POPUP_MIN_WIDTH)
            .children(rows.iter().enumerate().map(|(ix, row)| {
                match row {
                    // Under a native theme the line is `widgets::Separator`'s
                    // in the menu's separator colour, one device pixel at
                    // least, where a box `separator.thickness` 0.5 thick
                    // (the macOS presets) rounds to nothing at scale 1
                    // (M9-165).
                    MenuRow::Separator => match look {
                        Some(l) => div()
                            .relative()
                            .w_full()
                            .child(widgets::Separator::horizontal().bg(l.separator))
                            .children(listed(ix).map(|id| elements::record(ui, id)))
                            .into_any_element(),
                        None => div()
                            .h(MENU_SEPARATOR)
                            .w_full()
                            .bg(cx.theme().border)
                            .children(listed(ix).map(|id| elements::record(ui, id)))
                            .into_any_element(),
                    },
                    MenuRow::Action(name, action) => {
                        let lit = highlighted == Some(ix);
                        // The shortcut is plain text in the row's own text
                        // style, lettered by the box round it where a native
                        // theme is installed, which a probe in it records.
                        let shortcut = Kbd::global_binding_for_action(action.as_ref(), window)
                            .map(|kbd| kbd.appearance(false))
                            .map(|kbd| {
                                let shortcut = match look {
                                    Some(look) => look.rows.shortcut(lit, kbd),
                                    None => div().id("menu-row-shortcut").child(kbd),
                                }
                                .debug_selector({
                                    let name = name.clone();
                                    move || format!("menu-row-shortcut-{name}")
                                });
                                #[cfg(test)]
                                let shortcut = shortcut.child(crate::elements::label_probe(
                                    ui,
                                    format!("menu-row-shortcut-{name}"),
                                ));
                                match listed(ix) {
                                    Some(THEME_MENU_PREFERENCES) => shortcut
                                        .listed(ui, THEME_MENU_PREFERENCES_SHORTCUT)
                                        .into_any_element(),
                                    _ => shortcut.into_any_element(),
                                }
                            });
                        let dispatched = action.boxed_clone();
                        let row = match look {
                            Some(look) => look.row(lit).flex_row_dir(cx),
                            None => h_row(cx)
                                .px(MENU_ROW_PADDING_X)
                                .h(MENU_ROW_HEIGHT)
                                .text_sm()
                                .when(lit, |row| {
                                    row.bg(cx.theme().accent)
                                        .text_color(cx.theme().accent_foreground)
                                }),
                        };
                        let row = row.id(("menu-row", ix));
                        let row = match look {
                            Some(look) => look.rows.pressed(row),
                            None => row,
                        };
                        let label = div()
                            .debug_selector({
                                let name = name.clone();
                                move || format!("menu-row-label-{name}")
                            })
                            .child(name.clone());
                        #[cfg(test)]
                        let label = label.child(crate::elements::label_probe(
                            ui,
                            format!("menu-row-label-{name}"),
                        ));
                        let row =
                            row.w_full()
                                .gap(MENU_SHORTCUT_GAP)
                                .justify_between()
                                .items_center()
                                .cursor_default()
                                .debug_selector({
                                    let name = name.clone();
                                    move || format!("menu-row-{name}")
                                })
                                .child(label)
                                .children(shortcut)
                                .children(listed(ix).map(|id| elements::record(ui, id)))
                                .children(look.and_then(|look| {
                                    look.rows.edge(Some(lit), cx.theme().transparent)
                                }))
                                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                                    if *hovered && this.highlighted != Some(ix) {
                                        this.highlighted = Some(ix);
                                        cx.notify();
                                    }
                                }))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.run(dispatched.as_ref(), window, cx);
                                }));
                        row.into_any_element()
                    }
                }
            }));
        let frame = div()
            .occlude()
            .popover_style(cx)
            .p_0()
            .on_mouse_down_out(cx.listener(|this, _, window, cx| this.close(window, cx)))
            .child(body);
        // Where neither panel states the frame's stroke, popover_style's
        // ring, inside its shadow, is the popup's edge, and its shadow stays.
        let frame = match look {
            Some(look) => {
                let rows = &look.rows;
                let frame = frame.bg(rows.background).rounded(rows.frame_radius.0);
                match (rows.frame_width.1, &look.popup_shadow) {
                    (None, _) => frame,
                    (Some(_), shadow) => frame
                        .border(rows.frame_width.0)
                        .border_color(rows.frame_colour)
                        .when_some(shadow.clone(), |frame, shadow| frame.shadow(shadow)),
                }
            }
            None => frame,
        };
        match self.open {
            Some(THEME_MENU) => frame.listed(ui, THEME_MENU_FRAME).into_any_element(),
            _ => frame.into_any_element(),
        }
    }
}

/// The Theme menu's index in `chrome::menus`: the one menu whose rows the
/// three showcases share (docs/showcase-elements.toml).
const THEME_MENU: usize = 2;

/// The Theme menu's popup and its rows, in `chrome::menus` order, as the
/// elements of docs/showcase-elements.toml they are.
const THEME_MENU_FRAME: &str = "chrome.menu.theme";
const THEME_MENU_ROWS: [&str; 7] = [
    "chrome.menu.theme.reload",
    "chrome.menu.theme.separator_1",
    "chrome.menu.theme.system",
    "chrome.menu.theme.light",
    "chrome.menu.theme.dark",
    "chrome.menu.theme.separator_2",
    THEME_MENU_PREFERENCES,
];
const THEME_MENU_PREFERENCES: &str = "chrome.menu.theme.preferences";
const THEME_MENU_PREFERENCES_SHORTCUT: &str = "chrome.menu.theme.preferences.shortcut";

/// The menu titles, in `chrome::menus` order, as the elements of
/// docs/showcase-elements.toml they are.
const MENU_TITLES: [&str; 4] = [
    "chrome.menu_bar.file",
    "chrome.menu_bar.view",
    "chrome.menu_bar.theme",
    "chrome.menu_bar.help",
];

#[cfg(not(feature = "widgets"))]
impl Render for MenuBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = resolved(cx).map(|r| MenuLook::of(r, cx.theme()));
        let look = match crate::support::inactive(cx).filter(|_| !window.is_window_active()) {
            Some(r) => look.map(|look| look.in_inactive_window(r)),
            None => look,
        };
        let open = self.open;
        let menus = app_menu_rows();
        let mut popup = open.and_then(|ix| menus.get(ix)).map(|(_, rows)| {
            self.popup(rows, look.as_ref(), window, cx)
                .into_any_element()
        });
        let ui = self.ui.clone();
        #[cfg(feature = "gpui-fast")]
        let beyond = gpui_base::popups_beyond_window(cx);
        // A popup hangs from the edge its title's text starts at.
        let rtl = LayoutDirection::global(cx).is_rtl();
        let corner = if rtl {
            gpui::Anchor::TopRight
        } else {
            gpui::Anchor::TopLeft
        };
        h_row(cx)
            .id("app-menus")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .children(menus.into_iter().enumerate().map(|(ix, (name, _))| {
                let selected = open == Some(ix);
                div()
                    .id(("app-menu", ix))
                    .relative()
                    .child(MenuTitle {
                        ix,
                        name,
                        look: look.clone(),
                        selected,
                        #[cfg(test)]
                        ui: ui.clone(),
                    })
                    .children(MENU_TITLES.get(ix).map(|id| elements::record(&ui, id)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                            if selected {
                                this.close(window, cx);
                            } else {
                                this.open(ix, window, cx);
                            }
                        }),
                    )
                    .on_hover(cx.listener(move |this, hovered: &bool, window, cx| {
                        if *hovered && this.open.is_some() && this.open != Some(ix) {
                            this.open(ix, window, cx);
                        }
                    }))
                    // Placed as upstream's `AppMenu` popup: with GPUI Fast it
                    // extends beyond the window while popups_beyond_window is
                    // on, its default (gpui-base/beyond_window.rs). The press
                    // that closes it is heard in the layer (`Self::popup`).
                    .when_some(selected.then(|| popup.take()).flatten(), |menu, popup| {
                        let layer = deferred(
                            anchored()
                                .anchor(corner)
                                .snap_to_window_with_margin(MENU_POPUP_WINDOW_MARGIN)
                                .child(popup),
                        );
                        #[cfg(feature = "gpui-fast")]
                        let layer = if beyond { layer.beyond_window() } else { layer };
                        if rtl {
                            // Under the title's right edge, where the block
                            // would lay it at the left.
                            menu.child(div().absolute().bottom_0().right_0().size_0().child(layer))
                        } else {
                            menu.child(layer)
                        }
                    })
            }))
    }
}

/// How near the window's edge a menu's popup may come: upstream's
/// `AppMenu` popup's (menu/app_menu_bar.rs, `AppMenu::render`,
/// `snap_to_window_with_margin(px(8.))`); beyond the window, with GPUI Fast,
/// the edge of the screen's area.
#[cfg(not(feature = "widgets"))]
const MENU_POPUP_WINDOW_MARGIN: Pixels = px(8.);

/// The application's menus, `menus`, reporting themselves as the menus of
/// `host`. A part: the helper that places it reports its host.
fn app_menus(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    host: info::MenuHost,
    menus: &Entity<MenuBar>,
) -> Stateful<Div> {
    let menus_info = info::app_menus(cx.theme(), host, resolved(cx));
    #[cfg(feature = "widgets")]
    let menus_info = info::chrome::menu_titles_unread(menus_info, resolved(cx), inactive(cx));
    div()
        .child(menus.clone())
        .info(ui, "chrome-app-menu-bar", menus_info)
        .debug_selector(|| CHROME_APP_MENU_BAR.into())
}

/// The menu-bar row's side padding where the theme states no
/// `layout.container_margin` (unstated-sizes spec §3.1). The model states no menu bar -- its
/// menu is the popup a menu opens (platform-facts §2.6) -- so the row is the
/// showcase's own element, with no toolkit default to fall back on, and this
/// is the showcase's own choice, not a platform's value; the row's info says
/// so.
pub(crate) const MENU_BAR_PADDING: Pixels = px(8.);

/// The menu-bar row (showcase-layout S8): at the top of a window whose frame the window
/// manager draws, the application's own row holding its menus (`app_menus`),
/// as a KDE application places its menus, filled with the installed 0.8.0
/// theme's `menu_bar.bar(NONE).fill` where it states one, and, built with
/// `widgets`, lined by its stroke. Each side is
/// `menu_bar.bar(NONE).padding`'s where the theme states it (kde-breeze: 0,
/// kde-more.md K809), counted once: built with `widgets`, the bar
/// (`widgets::MenuBar`) lays it and the row none; a side it leaves unstated borrows `container_margin`,
/// the installed layout's `layout.container_margin`, and where that is
/// unstated takes [`MENU_BAR_PADDING`]; the menu titles set its height.
/// `active` is whether the window is the active one, whose tools area under
/// the row the row's info describes.
pub(crate) fn menu_bar(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    container_margin: Option<Pixels>,
    menus: &Entity<MenuBar>,
    active: bool,
) -> Stateful<Div> {
    let resolved = resolved(cx);
    // No geometry line: the row reads the bar's padding where stated and
    // otherwise borrows container_margin, which its info says in its own
    // words.
    let mut row_info = info::menu_bar(
        cx.theme(),
        resolved,
        crate::chrome::tools_theme(active, cx),
        container_margin,
        MENU_BAR_PADDING,
    );
    let [_, right, _, left] = resolved.map_or([None; 4], |r| {
        native_theme_gpui::padding_of(&r.menu_bar.bar(WidgetState::NONE))
    });
    if left.is_some() || right.is_some() {
        row_info = row_info.instance(
            "padding",
            "the sides menu_bar.bar(NONE).padding states, in place of the borrowed inset (kde-more.md K809)",
        );
    }
    let borrowed = container_margin.unwrap_or(MENU_BAR_PADDING);
    // A stated side is the bar's own: `widgets::MenuBar` pads its titles by it, and the row adds
    // none there; the showcase's own menus, built without `widgets`, are padded by the row.
    let side = |stated: Option<f32>| match stated {
        #[cfg(feature = "widgets")]
        Some(_) => px(0.),
        #[cfg(not(feature = "widgets"))]
        Some(stated) => px(stated),
        None => borrowed,
    };
    // Physical sides, as the theme states the bar's (`padded`).
    let row = h_row(cx).pl(side(left)).pr(side(right)).child(app_menus(
        ui,
        cx,
        info::MenuHost::Row,
        menus,
    ));
    // The bar's fill and its line along the whole row, the line below the
    // titles (GN-48), which `widgets::MenuBar` leaves to the row
    // (`MenuBar::unfilled`).
    #[cfg(feature = "widgets")]
    let row = {
        const HOME: &str = "menu_bar.bar(NONE)";
        let part = resolved.map(|r| r.menu_bar.bar(WidgetState::NONE));
        let sides = part
            .as_ref()
            .and_then(|part| widgets::stroke_sides_of(part, HOME).ok())
            .unwrap_or_default();
        let [top, right, bottom, left] =
            sides.map(|side| side.map_or(px(0.), |(_, width)| px(width)));
        let frame = part.and_then(|part| widgets::PartFrame::new(&part, HOME).ok());
        // The stroke's sides, as `PartFrame` draws them: physical ones.
        div()
            .relative()
            .pt(top)
            .pr(right)
            .pb(bottom)
            .pl(left)
            .children(frame.map(|frame| frame.absolute().top_0().left_0().size_full()))
            .child(row)
    };
    // Of the theme for the window as it is, active or not, as the tools area's.
    #[cfg(not(feature = "widgets"))]
    let row = row.when_some(
        crate::chrome::tools_theme(active, cx)
            .and_then(|r| drawn_fill(&r.menu_bar.bar(WidgetState::NONE))),
        |row, fill| row.bg(fill),
    );
    row.info(ui, "chrome-menu-bar", row_info)
}

/// A `TitleBar` sample, refined by `native_theme_gpui::geometry::title_bar` and reading
/// `label`:
/// the window's own title bar as it is drawn where the window manager leaves
/// the frame to the application (showcase-layout S8), shown while it does not.
///
/// A TitleBar acts on the window it is in: a drag moves it and a double
/// click zooms it (title_bar.rs, RenderOnce for TitleBar), and on Windows the
/// OS hit-tests its controls as the window's own (title_bar.rs,
/// ControlIcon::render). So a box laid over the sample takes the pointer,
/// which leaves every hitbox under it out of the hit test (gpui
/// window.rs, `HitboxBehavior::BlockMouse`), and the box carries the bar's
/// info.
pub(crate) fn title_bar_sample(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: impl Into<SharedString>,
    icon: Option<&native_theme_gpui::icons::WindowIcon>,
) -> Div {
    let label: SharedString = label.into();
    let mut bar_info = info::title_bar_sample(cx.theme(), &label, resolved(cx));
    let bar = native_info(
        TitleBar::new(),
        cx,
        native_theme_gpui::geometry::title_bar,
        "title_bar",
        &mut bar_info,
    );
    let (lead, bar_info) = window_icon_lead(cx, icon, bar_info);
    let bar = bar.child(icon_and_title(cx, lead, label));
    div().relative().child(bar).child(
        div()
            .info(ui, id, bar_info)
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude(),
    )
}

/// The toolbar row's padding on a side the theme leaves unstated twice over:
/// neither `toolbar.bar(NONE)` nor `layout.container_margin` states it (unstated-sizes spec
/// §3.1). The row is the showcase's own element, with no toolkit default to
/// fall back on, so this is the showcase's own choice, not a platform's
/// value, and the row's info says so.
pub(crate) const TOOLBAR_PADDING: Pixels = px(native_theme_showcase_support::TOOLBAR_PADDING);

/// The gap between the toolbar row's items where the theme leaves it
/// unstated twice over: neither `toolbar.item_gap` nor `layout.widget_gap`
/// states it. The row is the showcase's own element, with no toolkit default
/// to fall back on, so this is the showcase's own choice, not a platform's
/// value, and the row's info says so.
pub(crate) const TOOLBAR_GAP: Pixels = px(native_theme_showcase_support::TOOLBAR_GAP);

/// The element id of the window's toolbar.
const TOOLBAR_ROW: &str = "chrome-toolbar-row";

/// The name a screen reader says for the window's toolbar.
pub(crate) const TOOLBAR_NAME: &str = "Main toolbar";

/// The window's toolbar (showcase-app spec §2.3): gpui-base's `Toolbar`, which draws
/// nothing of its own, refined by
/// `native_theme_gpui::geometry::toolbar`, holding `items`. It is a toolbar
/// to a screen reader, and the arrow keys, Home and End move the focus
/// between its items (gpui-base toolbar.rs, `Toolbar`).
///
/// A side `toolbar.bar(NONE)` leaves unstated is padded with
/// `container_margin`, the installed layout's `layout.container_margin`, and
/// where that is unstated too with [`TOOLBAR_PADDING`] (unstated-sizes spec §3.1). Where
/// `toolbar.item_gap` is unstated the items are `widget_gap` apart, the
/// installed layout's `layout.widget_gap`, and where that is unstated too
/// [`TOOLBAR_GAP`]. Both go on first, so the refinement's stated sides and
/// gap land over them. `active` is whether the window is the active one,
/// whose tools area under the row the row's info describes.
pub(crate) fn toolbar(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    active: bool,
    container_margin: Option<Pixels>,
    widget_gap: Option<Pixels>,
    items: impl IntoIterator<Item = AnyElement>,
) -> Stateful<Div> {
    let stated = value(cx, |r| {
        native_theme_gpui::padding_of(&r.toolbar.bar(WidgetState::NONE))
    })
    .unwrap_or_default();
    let item_gap = value(cx, |r| r.toolbar.item_gap).flatten();
    let mut row_info = info::toolbar(
        stated,
        container_margin,
        TOOLBAR_PADDING,
        info::ToolbarGap {
            stated: item_gap,
            widget_gap,
            own: TOOLBAR_GAP,
        },
    );
    if stated.iter().any(Option::is_none) && container_margin.is_some() {
        row_info = row_info.geometry("container_margin");
    }
    if item_gap.is_none() && widget_gap.is_some() {
        row_info = row_info.geometry("widget_gap");
    }
    let (undrawn, unstated): (Vec<&str>, Vec<&str>) = crate::chrome::tools_theme(active, cx)
        .and_then(crate::chrome::tools_area_paints)
        .map(|paints| (paints.undrawn().collect(), paints.unstated().collect()))
        .unwrap_or_default();
    for home in undrawn {
        row_info = row_info.config(
            "tools area",
            format!("not drawn: the theme states no value gpui can take at {home}"),
        );
    }
    for home in unstated {
        row_info = row_info.config(
            "tools area",
            format!("not drawn: the theme states no {home}, and nothing stands in"),
        );
    }
    let row = gpui_base::Toolbar::new(TOOLBAR_ROW)
        .aria_label(TOOLBAR_NAME)
        .flex_row_dir(cx)
        .items_center()
        .p(container_margin.unwrap_or(TOOLBAR_PADDING))
        .gap(widget_gap.unwrap_or(TOOLBAR_GAP));
    let row = native_info(
        row,
        cx,
        native_theme_gpui::geometry::toolbar,
        "toolbar",
        &mut row_info,
    )
    .children(items);
    row.info(ui, "chrome-toolbar", row_info)
}

/// The window's `StatusBar` (showcase-app spec §2.7; unstated-sizes spec §3.2), refined by
/// `native_theme_gpui::geometry::status_bar`: on the left `toggle`, then `environment_text`
/// drawing `environment`; on the right `shown`, the title of what the
/// inspector shows, where it shows one.
pub(crate) fn status_bar(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    toggle: impl IntoElement,
    environment: &str,
    environment_text: StyledText,
    shown: Option<SharedString>,
    widget_gap: Option<Pixels>,
) -> Stateful<Div> {
    // What `native_info` applies the builder under.
    let built = value(cx, native_theme_gpui::geometry::status_bar).and_then(Result::ok);
    let styled = built.is_some();
    let item_gap = value(cx, |r| r.status_bar.item_gap)
        .flatten()
        .filter(|gap| gap.is_finite() && *gap >= 0.0)
        .map(px);
    // The sides `native_theme_gpui::geometry::status_bar` draws, the
    // theme's `status_bar.bar.stroke`, over upstream's `border_t_1`
    // (status_bar.rs, `RenderOnce for StatusBar`), which the bar's style is
    // refined over; upstream's where the theme states none.
    let sides = built.as_ref().and_then(|built| {
        let edges = &built.border_widths;
        let width = |side: Option<gpui::AbsoluteLength>| match side {
            Some(gpui::AbsoluteLength::Pixels(width)) => Some(width.as_f32()),
            _ => None,
        };
        Some([
            width(edges.top)?,
            width(edges.right)?,
            width(edges.bottom)?,
            width(edges.left)?,
        ])
    });
    let mut bar_info = info::status_bar(cx.theme(), styled, sides.is_some(), environment);
    let text_line =
        value(cx, |r| px(line_box(&r.typography, &r.status_bar.label))).filter(|_| styled);
    if let Some(sides) = sides {
        let drawn: Vec<String> = ["top", "right", "bottom", "left"]
            .into_iter()
            .zip(sides)
            .filter(|&(_, width)| width > 0.0)
            .map(|(side, width)| format!("{side} {}px", info::px_text(width)))
            .collect();
        bar_info = bar_info.config(
            "edges",
            if drawn.is_empty() {
                "none: status_bar.bar.stroke states no line, and native_theme_gpui::geometry::status_bar sets every side 0px over upstream's border_t_1".to_string()
            } else {
                format!(
                    "{}, status_bar.bar.stroke as native_theme_gpui::geometry::status_bar draws it, over upstream's border_t_1",
                    drawn.join(", ")
                )
            },
        );
    }
    let bar = native_info(
        StatusBar::new(),
        cx,
        native_theme_gpui::geometry::status_bar,
        "status_bar",
        &mut bar_info,
    )
    // Its text one line of `status_bar.label` tall (`line_box`).
    .when_some(text_line, |bar, line| bar.line_height(line))
    // The toggle and the environment as one item, `status_bar.item_gap`
    // apart, `layout.widget_gap` where the theme leaves that unstated
    // (kde-more.md K811): a region spaces its items by a `gap_2` of its own (status_bar.rs,
    // `RenderOnce for StatusBar`), which no style reaches. Plain text, not
    // Labels, as in the title bar: a Label would paint foreground over the
    // colour `native_theme_gpui::geometry::status_bar` gives the bar.
    //
    // The item opens the middle region, before an empty box that fills the
    // rest of it, so its edges are where the two ends stop. Upstream's left
    // and right regions both start at their content's width and both shrink,
    // `overflow_hidden` (status_bar.rs:89) with gpui's flex-shrink 1
    // (gpui style.rs:802), each by its share of what the bar lacks, so an
    // environment wider than the bar would cut the shown title short too; the
    // middle region, `flex_1` (status_bar.rs:109), starts at none and takes
    // what the right one leaves it. There the environment shrinks alone: it
    // is cut short with an ellipsis (`truncate`), the toggle keeps its width,
    // and the bar's info carries the whole text. With no left region the
    // middle one starts at the bar's left padding, where the left one did.
    .child(
        with_gap(h_row(cx), item_gap.or(widget_gap))
            .min_w_0()
            .items_center()
            .child(div().flex_shrink_0().child(toggle))
            .child(
                div()
                    .relative()
                    .min_w_0()
                    .truncate()
                    .debug_selector(|| STATUS_ENVIRONMENT.into())
                    .child(environment_text)
                    .child(elements::record(ui, "chrome.status_bar.environment")),
            ),
    )
    .child(div().flex_1().debug_selector(|| STATUS_MIDDLE.into()))
    .when_some(shown, |bar, title| {
        bar.right(
            div()
                .relative()
                .debug_selector(|| STATUS_HOVERED.into())
                .child(title)
                .child(elements::record(ui, "chrome.status_bar.shown")),
        )
    });
    bar.info(ui, "chrome-status-bar", bar_info)
}

/// The preset switch: a searchable `Combobox` over `state`'s presets,
/// refined by `native_theme_gpui::geometry::combobox`, as wide as the theme settings it
/// is in.
pub(crate) fn preset_combobox(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    state: &Entity<crate::app::PresetState>,
) -> Stateful<Div> {
    #[cfg_attr(feature = "widgets", allow(unused_mut))]
    let mut combobox_info = info::preset_combobox(cx.theme(), resolved(cx));
    #[cfg(feature = "widgets")]
    let combobox = div().child(
        native_theme_gpui::widgets::DropDown::new(state)
            .placeholder("Pick a preset…")
            .search_placeholder("Filter by name or key…")
            .searchable(true)
            .w_full()
            .when_some(
                elements::frame_observer(ui, "chrome-settings-preset"),
                |d, observer| d.on_part_bounds(observer),
            ),
    );
    #[cfg(not(feature = "widgets"))]
    let combobox = {
        let combobox = native_info(
            gpui_component::combobox::Combobox::new(state)
                .placeholder("Pick a preset…")
                .search_placeholder("Filter by name or key…"),
            cx,
            native_theme_gpui::geometry::combobox,
            "combobox",
            &mut combobox_info,
        );
        combo_surface(cx, refined(combobox, combo_fill(cx).as_ref()))
    };
    combobox
        .w_full()
        .info(ui, "chrome-settings-preset", combobox_info)
}

/// The connector's drop-down over `state`, as wide as its room, standing in
/// for gpui-component's Select where the theme-drawn widgets are built; its
/// field recorded as the element of the list `info_id` is
/// ([`elements::frame_observer`]).
#[cfg(feature = "widgets")]
fn drop_down(
    ui: &Entity<InfoRegistry>,
    state: &Entity<ChoiceState<SearchableVec<SharedString>>>,
    info_id: &str,
) -> Div {
    div().child(
        native_theme_gpui::widgets::DropDown::new(state)
            .w_full()
            .when_some(elements::frame_observer(ui, info_id), |d, observer| {
                d.on_part_bounds(observer)
            }),
    )
}

/// gpui-component's Select over `state`, refined by
/// `native_theme_gpui::geometry::select` with its geometry line in `info`,
/// as wide as its room, over its surface ([`combo_surface`]).
#[cfg(not(feature = "widgets"))]
fn drop_down_refined(
    cx: &App,
    state: &Entity<ChoiceState<SearchableVec<SharedString>>>,
    info: &mut WidgetInfo,
) -> Div {
    let select = native_info(
        gpui_component::select::Select::new(state),
        cx,
        native_theme_gpui::geometry::select,
        "select",
        info,
    );
    combo_surface(cx, refined(select, combo_fill(cx).as_ref()))
}

/// The colour-mode `Select` over `state`, refined by
/// `native_theme_gpui::geometry::select`, as wide as the theme settings it is in: System,
/// Light and Dark, and the choice dispatches `SetColorMode` (`Showcase::new`).
pub(crate) fn color_mode_select(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    state: &Entity<ChoiceState<SearchableVec<SharedString>>>,
) -> Stateful<Div> {
    #[cfg_attr(feature = "widgets", allow(unused_mut))]
    let mut select_info = info::color_mode_select(cx.theme(), resolved(cx));
    #[cfg(feature = "widgets")]
    let select = drop_down(ui, state, "chrome-settings-color-mode");
    #[cfg(not(feature = "widgets"))]
    let select = drop_down_refined(cx, state, &mut select_info);
    select
        .w_full()
        .info(ui, "chrome-settings-color-mode", select_info)
}

/// The icon-theme `Select` over `state`, refined by
/// `native_theme_gpui::geometry::select`, as wide as the theme settings it is in; where
/// the system icon theme cannot be
/// detected, `unavailable` gives the reason, which the Select shows in a
/// tooltip built as [`built_tooltip_button`]'s is, and its info in a `system`
/// line: the `system` row's label is short, `system (unavailable)`
/// (`IconSetChoice`'s `Display`).
pub(crate) fn icon_set_select(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    state: &Entity<ChoiceState<SearchableVec<SharedString>>>,
    unavailable: Option<String>,
) -> Stateful<Div> {
    let mut select_info = info::icon_set_select(cx.theme(), resolved(cx));
    if let Some(reason) = &unavailable {
        select_info = select_info.instance("system", reason.clone());
    }
    #[cfg(feature = "widgets")]
    let select = drop_down(ui, state, "chrome-settings-icon-theme");
    #[cfg(not(feature = "widgets"))]
    let select = drop_down_refined(cx, state, &mut select_info);
    let select = select
        .w_full()
        .info(ui, "chrome-settings-icon-theme", select_info);
    match unavailable {
        Some(reason) => settings_tooltip(cx, select, reason.into()),
        None => select,
    }
}

/// `control` of the theme settings with a tooltip reading `text`, built as
/// [`built_tooltip_button`]'s is.
fn settings_tooltip(cx: &App, control: Stateful<Div>, text: SharedString) -> Stateful<Div> {
    let style = geometry(cx, native_theme_gpui::geometry::tooltip).and_then(Result::ok);
    let content = geometry(cx, native_theme_gpui::geometry::tooltip_content).and_then(Result::ok);
    control
        .tooltip(move |window, cx| {
            let (text, content) = (text.clone(), content.clone());
            refined(
                Tooltip::element(move |_window, _cx| {
                    refined(div().child(text.clone()), content.as_ref())
                }),
                style.as_ref(),
            )
            .build(window, cx)
        })
        .when_some(tooltip_delay(cx), |control, delay| {
            control.tooltip_show_delay(delay)
        })
}

/// What the palette Select's tooltip says: what is drawn from which model
/// under a palette, which has no 0.7.2 equivalent.
pub(crate) const PALETTE_TOOLTIP: &str = "A palette recolours the preset (0.8.0 model): \
     gpui-component's theme colours, the connector's own widgets and the showcase's own \
     refinements are drawn from the 0.8.0 theme with the palette, and so is the colour the \
     icons of the chosen icon theme are tinted with.";

/// The palette Select over `state`, refined by `native_theme_gpui::geometry::select`, as wide
/// as the theme settings it is in: `none`, the theme's own colours, and the
/// bundled palettes (`support::palette_rows`); the choice installs the theme
/// again with the palette laid over it (`Showcase::choose_palette`). Its
/// tooltip says what a palette recolours ([`PALETTE_TOOLTIP`]); its info
/// says where High contrast set the
/// palette chosen aside (`support::palette_set_aside`).
pub(crate) fn palette_select(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    state: &Entity<ChoiceState<SearchableVec<SharedString>>>,
) -> Stateful<Div> {
    let mut select_info = info::palette_select(cx.theme(), resolved(cx));
    if let Some(palette) = crate::support::palette_set_aside(cx) {
        select_info =
            select_info.instance("set aside", crate::support::palette_set_aside_text(palette));
    }
    #[cfg(feature = "widgets")]
    let select = drop_down(ui, state, "chrome-settings-palette");
    #[cfg(not(feature = "widgets"))]
    let select = drop_down_refined(cx, state, &mut select_info);
    let select = select
        .w_full()
        .info(ui, "chrome-settings-palette", select_info);
    settings_tooltip(cx, select, PALETTE_TOOLTIP.into())
}

/// One of the toolbar's icon Buttons.
pub(crate) struct ToolbarButton<'a> {
    pub button_id: &'static str,
    /// gpui-component's icon of the button, which `drawn` is of.
    pub icon: IconName,
    /// That icon as the chosen icon theme gives it.
    pub drawn: ChromeIcon,
    /// The chosen icon theme, as the Icons page names it.
    pub set: &'a str,
    /// The tooltip's text; the action's key binding follows it. The button's
    /// label where the chosen set has no icon for it.
    pub tooltip: &'static str,
    pub action: &'a dyn Action,
    /// The info's "action" line: what the button is for.
    pub about: &'static str,
}

/// A flat `Button` for the toolbar, built with `native_theme_gpui::variants::toolbar_button` and
/// refined by `geometry::toolbar_button_rest` after its box -- dispatching
/// its action, its icon of the chosen icon theme at
/// `geometry::icon_size_toolbar` and its tooltip showing the action's key
/// binding. Where the icon theme has no icon for it, it
/// shows its tooltip's text instead, never another icon theme's icon.
///
/// The icon is the Button's child, not its `icon`: `Button::icon` resizes
/// whatever it is given to a size derived from the Button's own
/// (button/button.rs:712-715, 891-896), and the size an `Icon` is given last
/// wins over its style (icon.rs:257-264).
pub(crate) fn toolbar_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    spec: ToolbarButton<'_>,
) -> Stateful<Div> {
    let ToolbarButton {
        button_id: id,
        icon,
        drawn,
        set,
        tooltip,
        action,
        about,
    } = spec;
    let (tip, styled) = action_tooltip(cx, tooltip, action);
    let delay = tooltip_delay(cx);
    // Under a native theme, the theme-drawn toolbar Button, under the
    // tooltip the showcase builds on the element around it.
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        let drawn_as = info::buttons::NativeButton {
            query: native_theme::ButtonQuery::default(),
            toolbar: true,
            icon: chrome_glyph(&drawn, &icon).is_some() && !drawn.is_raster(),
            loading: false,
        };
        let size = widgets::ButtonLook::of(r, drawn_as.query, true)
            .ok()
            .and_then(|look| look.icon_size);
        let glyph = chrome_glyph(&drawn, &icon).map(|glyph| {
            listed_icon(
                ui,
                glyph_at(glyph, size.map(Size::Size)),
                elements::icon_of(id),
            )
        });
        let dispatched = action.boxed_clone();
        let button = widgets::Button::new(id)
            .toolbar()
            .on_click(move |_, window, cx| window.dispatch_action(dispatched.boxed_clone(), cx))
            .map(|button| match glyph {
                Some(glyph) => button.icon(glyph).accessibility_label(tooltip),
                None => button.label(tooltip),
            })
            .when_some(
                elements::button_observer(ui, id, &format!("chrome-button-{id}")),
                |button, observer| button.on_part_bounds(observer),
            );
        let mut button_info = info::action_tooltip(
            theme_drawn_button_info(r, drawn_as),
            cx.theme(),
            styled,
            delay,
        )
        .instance(
            "icon",
            info::chrome_icon_note(
                &drawn,
                set,
                "the button shows the tooltip's text as its label instead",
            ),
        )
        .instance("action", about);
        if styled {
            button_info = button_info.geometry("tooltip");
        }
        return button
            .info(
                ui,
                SharedString::from(format!("chrome-button-{id}")),
                button_info,
            )
            .tooltip(tip)
            .when_some(delay, |button, delay| button.tooltip_show_delay(delay));
    }
    if text_tool_pushed(cx) && chrome_glyph(&drawn, &icon).is_none() {
        let dispatched = action.boxed_clone();
        let pushed = PushedTool {
            on_click: Some(Box::new(move |_, window, cx| {
                window.dispatch_action(dispatched.boxed_clone(), cx)
            })),
            notes: Box::new(|info| {
                let info = info::action_tooltip(info, cx.theme(), styled, delay)
                    .instance(
                        "icon",
                        info::chrome_icon_note(
                            &drawn,
                            set,
                            "the button shows the tooltip's text as its label instead",
                        ),
                    )
                    .instance("action", about);
                if styled {
                    info.geometry("tooltip")
                } else {
                    info
                }
            }),
        };
        return pushed_tool_button(ui, cx, id, tooltip, (ButtonState::Idle, false), pushed)
            .tooltip(tip)
            .when_some(delay, |button, delay| button.tooltip_show_delay(delay));
    }
    let (variant, from) = toolbar_variant(cx);
    let mut button_info = info::toolbar_button(
        cx.theme(),
        about,
        &drawn,
        set,
        styled,
        delay,
        resolved(cx),
        from,
    );
    if styled {
        button_info = button_info.geometry("tooltip");
    }
    let icon = chrome_glyph(&drawn, &icon).map(|icon| {
        let size = info::native_value(
            cx,
            native_theme_gpui::geometry::icon_size_toolbar,
            "icon_size_toolbar",
            &mut button_info,
        );
        tool_icon_tinted(
            cx,
            glyph_at(icon, size),
            WidgetState::NONE,
            &TOOLBAR_ICON_TINT,
            &mut button_info,
        )
    });
    let dispatched = action.boxed_clone();
    let button = native_info(
        refined(
            Button::new(id).custom(variant),
            tool_button_box(cx).as_ref(),
        ),
        cx,
        native_theme_gpui::geometry::toolbar_button_rest,
        "toolbar_button_rest",
        &mut button_info,
    )
    .map(|button| match icon {
        Some(icon) => button.child(listed_icon(ui, icon, elements::icon_of(id))),
        None => labelled(ui, cx, button, id, tooltip),
    })
    .on_click(move |_, window, cx| window.dispatch_action(dispatched.boxed_clone(), cx));
    // `InfoExt::info` by path: `ButtonVariants::info` picks the Info variant.
    InfoExt::info(
        button,
        ui,
        SharedString::from(format!("chrome-button-{id}")),
        button_info,
    )
    .tooltip(tip)
    .when_some(delay, |button, delay| button.tooltip_show_delay(delay))
}

/// One ghost icon Button of the Buttons page's component `Toolbar`.
pub(crate) struct ToolItem {
    pub id: &'static str,
    /// gpui-component's icon of the button, which `drawn` is of.
    pub icon: IconName,
    /// That icon as the chosen icon theme gives it.
    pub drawn: ChromeIcon,
    /// The button's name: its accessible label, and its text where the
    /// chosen icon theme has no icon for it.
    pub label: &'static str,
}

/// The Buttons page's component `Toolbar` (GPUI Kit 0.7 spec §8.2): gpui-component
/// 0.9.1's own, refined by `geometry::toolbar` alone -- the height, fill,
/// font, gap, padding sides and bottom edge the theme states, and no
/// fallback, since the section shows the widget and not the chrome's row -- holding
/// the `edit` and `view` Buttons in two labelled `ToolbarGroup`s with a
/// vertical `Separator` between them. Each group spaces its Buttons by
/// `toolbar.item_gap` where the theme states one, else by the Toolbar's own
/// Small gap, `gap_1` (toolbar.rs, `RenderOnce for Toolbar`): a group spaces
/// nothing itself (gpui-base toolbar.rs, `RenderOnce for ToolbarGroup`).
///
/// Every item goes in through `content()`: `child()` would make a Button a
/// compact ghost and wrap it in an `input_h` box (toolbar.rs, `ToolbarItem`;
/// button/button.rs, `Button::prepare_for_toolbar`). With `widgets`, each
/// Button is a `widgets::ToolbarItem`, placed in the row as KDE places a
/// tool button (kde-more.md K266), in a group stretched to the row
/// (`self_stretch`). `active` is whether the window is the active one, whose
/// tools area the bar's info describes.
pub(crate) fn component_toolbar(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    active: bool,
    set: &str,
    edit: Vec<ToolItem>,
    view: Vec<ToolItem>,
) -> Stateful<Div> {
    let item_gap = value(cx, |r| r.toolbar.item_gap).flatten();
    let group = |id: &'static str, label: &'static str, items: Vec<ToolItem>| {
        // Upstream mirrors the Toolbar's row, not a group's.
        let group = ToolbarGroup::new(id).label(label).flex_row_dir(cx);
        #[cfg(feature = "widgets")]
        let group = group.self_stretch();
        let group = match item_gap {
            Some(gap) => group.gap(px(gap)),
            None => group.gap_1(),
        };
        items.into_iter().fold(group, |group, item| {
            let button = toolbar_item(ui, cx, set, item);
            #[cfg(feature = "widgets")]
            let button = widgets::ToolbarItem::new(button);
            group.content(button)
        })
    };
    let refined_by = resolved(cx).filter(|r| native_theme_gpui::geometry::toolbar(r).is_ok());
    let mut toolbar_info =
        info::buttons::toolbar(item_gap, refined_by, crate::chrome::tools_theme(active, cx));
    let toolbar = native_info(
        Toolbar::new("buttons-toolbar-row"),
        cx,
        native_theme_gpui::geometry::toolbar,
        "toolbar",
        &mut toolbar_info,
    )
    .content(group("buttons-toolbar-edit", "Edit", edit))
    .content(separator(
        ui,
        cx,
        "buttons-toolbar-separator",
        SeparatorKind::Vertical,
    ))
    .content(group("buttons-toolbar-view", "View", view));
    toolbar.info(ui, "buttons-toolbar", toolbar_info)
}

/// One of the component `Toolbar`'s Buttons: a flat `Button` built as
/// [`toolbar_button`] builds the chrome's, without an action or a tooltip,
/// its icon of the chosen icon theme at `geometry::icon_size_toolbar`, and
/// its label as its text where the icon theme has no icon for it, never
/// another icon theme's icon.
fn toolbar_item(ui: &Entity<InfoRegistry>, cx: &App, set: &str, item: ToolItem) -> Stateful<Div> {
    let ToolItem {
        id,
        icon,
        drawn,
        label,
    } = item;
    if text_tool_pushed(cx) && chrome_glyph(&drawn, &icon).is_none() {
        let pushed = PushedTool {
            on_click: None,
            notes: Box::new(|info| {
                info.instance(
                    "icon",
                    info::chrome_icon_note(
                        &drawn,
                        set,
                        "the button shows its name as its label instead",
                    ),
                )
                .instance(
                    "action",
                    "none: the section shows the Toolbar, so its Buttons run nothing",
                )
            }),
        };
        return pushed_tool_button(ui, cx, id, label, (ButtonState::Idle, false), pushed);
    }
    let (variant, from) = toolbar_variant(cx);
    let mut button_info = info::buttons::toolbar_item(cx.theme(), &drawn, set, resolved(cx), from);
    let icon = chrome_glyph(&drawn, &icon).map(|icon| {
        let size = info::native_value(
            cx,
            native_theme_gpui::geometry::icon_size_toolbar,
            "icon_size_toolbar",
            &mut button_info,
        );
        tool_icon_tinted(
            cx,
            glyph_at(icon, size),
            WidgetState::NONE,
            &TOOLBAR_ICON_TINT,
            &mut button_info,
        )
    });
    let button = native_info(
        refined(
            Button::new(id).custom(variant),
            tool_button_box(cx).as_ref(),
        ),
        cx,
        native_theme_gpui::geometry::toolbar_button_rest,
        "toolbar_button_rest",
        &mut button_info,
    )
    .map(|button| match icon {
        Some(icon) => button.accessibility_label(label).child(icon),
        None => labelled(ui, cx, button, id, label),
    });
    // `InfoExt::info` by path: `ButtonVariants::info` picks the Info variant.
    InfoExt::info(button, ui, id, button_info).debug_selector(move || id.into())
}

/// The installed 0.8.0 theme's `timings.tooltip_show_ms`, for GPUI's own
/// `.tooltip()` on an element, which waits GPUI's 500 ms unless the element
/// is given another (gpui `elements/div.rs:52, 1754`); `None` where the
/// theme states none or before `native_theme_gpui::apply` ran.
pub(crate) fn tooltip_delay(cx: &App) -> Option<Duration> {
    value(cx, native_theme_gpui::tooltip_show_delay).flatten()
}

/// A tooltip reading `text` and the key binding of `action`, built by the
/// application and refined by `native_theme_gpui::geometry::tooltip`, for the element that
/// wraps a chrome Button; and whether a native theme refined it.
///
/// Not `Button::tooltip_with_action`: the Button builds that Tooltip itself
/// as it renders (button/button.rs, `RenderOnce for Button`), so the
/// platform's tooltip fill, edge, padding, radius and text colour would not
/// reach it. It is `Tooltip::new(text)` with `tooltip.panel.max_size[0]` on
/// the bubble, which keeps the bubble, key binding included, within the
/// platform's outer width and wraps the text beside the key. The text as an
/// element refined by `native_theme_gpui::geometry::tooltip_content` would not: that width
/// counts the text alone, and with a key binding the bubble grows past
/// `tooltip.panel.max_size[0]` by the key and the gap before it; without one the two
/// are the same bubble (`tests/seams.rs`, `geometry::tooltip`).
fn action_tooltip(
    cx: &App,
    text: &'static str,
    action: &dyn Action,
) -> (
    impl Fn(&mut Window, &mut App) -> gpui::AnyView + 'static,
    bool,
) {
    let style = geometry(cx, native_theme_gpui::geometry::tooltip).and_then(Result::ok);
    let max_width = value(cx, |r| {
        let [width, _] = r.tooltip.panel.max_size;
        width
    })
    .flatten()
    .map(px);
    let styled = style.is_some();
    let action = action.boxed_clone();
    let build = move |window: &mut Window, cx: &mut App| {
        refined(
            Tooltip::new(text).action(action.as_ref(), None),
            style.as_ref(),
        )
        .when_some(max_width, |tooltip, max| tooltip.max_w(max))
        .build(window, cx)
    };
    (build, styled)
}

/// The status bar's panel toggle (unstated-sizes spec §3.2; showcase-layout S4).
pub(crate) struct PanelToggle<'a> {
    pub button_id: &'static str,
    /// gpui-component's icon of the toggle, which `drawn` is of.
    pub icon: IconName,
    /// That icon as the chosen icon theme gives it.
    pub drawn: ChromeIcon,
    /// The chosen icon theme, as the Icons page names it.
    pub set: &'a str,
    /// The tooltip's text; the action's key binding follows it. The toggle's
    /// label where the chosen set has no icon for it.
    pub tooltip: &'static str,
    pub action: &'a dyn Action,
    /// Whether the panel it toggles is open, which shows it selected.
    pub open: bool,
    /// The info's "action" line: what the toggle does.
    pub about: &'static str,
    /// The info's "state" line: the panel's state, which the selection shows.
    pub state: &'static str,
}

/// The flat buttons' variant for a toggle that is on, checked (0.8.0 spec §10,
/// rule 0a), under the installed 0.8.0 theme `r`:
/// `native_theme_gpui::variants::ghost_button`, its `active` colour
/// `button.body(CHECKED; variant=Flat).fill` and its `foreground`
/// `button.label(CHECKED; variant=Flat).color` where a rule states each for
/// the state, since upstream fills a selected custom variant with its
/// `active` colour and letters it in its `foreground` (gpui-component 0.10.0
/// `button/button.rs:1332-1360`, `selected`). Where none does, each is
/// gpui-component's own selected ghost's (`secondary_active`,
/// `secondary_foreground`), as `native_theme_gpui::geometry::toolbar_button_checked` takes
/// it for the checked tool button, never another state's stated value. With
/// it, the two colours it took, which the toggle's info claims.
fn ghost_checked_variant(
    r: &native_theme::ResolvedTheme,
    cx: &App,
) -> native_theme_gpui::Mapped<(ButtonCustomVariant, GhostChecked)> {
    let checked = native_theme::ButtonQuery::flat().state(WidgetState::CHECKED);
    let variant = native_theme_gpui::variants::ghost_button(r, cx)?;
    let fill = native_theme_gpui::state_fill_of(
        &r.button.body(checked),
        "button.body(CHECKED; variant=Flat).fill",
    )?;
    let text = native_theme_gpui::state_text_color_of(&r.button.label(checked));
    let variant = match fill {
        Some(fill) => variant.active(fill),
        None => variant,
    };
    let variant = variant.foreground(text.unwrap_or(cx.theme().secondary_foreground));
    Ok((variant, GhostChecked::Checked { fill, text }))
}

/// What the side-panel toggle is drawn with while it is on: the checked
/// variant, [`ghost_checked_variant`], for the installed 0.8.0 theme; where
/// no theme is installed, or it states a home that variant needs in a form
/// gpui cannot take, no variant, the toggle staying gpui-component's own
/// selected ghost. With it, what it is drawn with, which the toggle's info
/// claims its colours by and which names the home lacked.
fn checked_toggle(cx: &App) -> (Option<ButtonCustomVariant>, GhostChecked) {
    match resolved(cx).map(|r| ghost_checked_variant(r, cx)) {
        Some(Ok((variant, drawn))) => (Some(variant), drawn),
        Some(Err(unmapped)) => (None, GhostChecked::Ghost(Some(unmapped))),
        None => (None, GhostChecked::Ghost(None)),
    }
}

/// A small Ghost `Button` for the status bar -- built with
/// `native_theme_gpui::variants::ghost_button` ([`ghost_variant`]) and, while not
/// selected, refined by `native_theme_gpui::geometry::ghost_button_rest` after its box,
/// not the toolbar's variant; while selected, checked, built with
/// [`ghost_checked_variant`] -- dispatching its action,
/// selected while its panel is open, its icon of the chosen icon theme at
/// `geometry::icon_size_small`, tinted in [`FLAT_ICON_TINT`]'s colour for
/// the state it is built in where stated ([`tool_icon_tinted`]), and its
/// tooltip showing the action's key
/// binding. Where the icon theme has no icon for it, it shows its tooltip's
/// text instead, never another icon theme's icon. The icon is the Button's
/// child, not its `icon`, for the reason `toolbar_button` gives.
pub(crate) fn panel_toggle(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    spec: PanelToggle<'_>,
) -> Stateful<Div> {
    let (tip, styled) = action_tooltip(cx, spec.tooltip, spec.action);
    let delay = tooltip_delay(cx);
    // Under a native theme, the theme-drawn flat Button, toggled while its
    // panel is open, under the tooltip the showcase builds around it.
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        let PanelToggle {
            button_id: id,
            icon,
            drawn,
            set,
            tooltip,
            action,
            open,
            about,
            state,
        } = spec;
        let query = native_theme::ButtonQuery::flat().state(if open {
            WidgetState::CHECKED
        } else {
            WidgetState::NONE
        });
        let glyph = chrome_glyph(&drawn, &icon);
        let drawn_as = info::buttons::NativeButton {
            query,
            toolbar: false,
            icon: glyph.is_some() && !drawn.is_raster(),
            loading: false,
        };
        // `button.icon(state).size` where stated, else the chrome's small
        // icon, `icons.sizes.small`, as the other showcases size it; the
        // Button's own 1 rem only where neither is.
        let stated = widgets::ButtonLook::of(r, query, false)
            .ok()
            .and_then(|look| look.icon_size)
            .map(Size::Size);
        let small = native_theme_gpui::geometry::icon_size_small(r)
            .ok()
            .filter(|_| stated.is_none());
        let size = stated.or(small);
        let glyph =
            glyph.map(|glyph| listed_icon(ui, glyph_at(glyph, size), elements::icon_of(id)));
        let dispatched = action.boxed_clone();
        let button = widgets::Button::new(id)
            .variant(native_theme::ButtonVariant::Flat)
            .when_some(size_px(size), |button, side| button.icon_sized(side))
            .toggled(open)
            .on_click(move |_, window, cx| window.dispatch_action(dispatched.boxed_clone(), cx))
            .map(|button| match glyph {
                Some(glyph) => button.icon(glyph).accessibility_label(tooltip),
                None => button.label(tooltip),
            })
            .when_some(
                elements::button_observer(ui, id, &format!("chrome-button-{id}")),
                |button, observer| button.on_part_bounds(observer),
            );
        let mut button_info = info::action_tooltip(
            theme_drawn_button_info(r, drawn_as),
            cx.theme(),
            styled,
            delay,
        )
        .instance(
            "icon",
            info::chrome_icon_note(
                &drawn,
                set,
                "the button shows the tooltip's text as its label instead",
            ),
        )
        .instance("action", about)
        .instance("state", state);
        if let (Some(side), Some(note)) = (
            size_px(small),
            button_info
                .config
                .iter_mut()
                .find(|note| note.what == "icon size"),
        ) {
            note.text = format!(
                "{}px, icons.sizes.small: the theme states no button.icon size, and the toggle asks for it (native_theme_gpui::widgets::Button::icon_sized)",
                info::px_text(side.as_f32())
            );
        }
        if styled {
            button_info = button_info.geometry("tooltip");
        }
        return button
            .info(
                ui,
                SharedString::from(format!("chrome-button-{id}")),
                button_info,
            )
            .tooltip(tip)
            .when_some(delay, |button, delay| button.tooltip_show_delay(delay));
    }
    // Open, the toggle is checked (0.8.0 spec §10, rule 0a): the flat button's
    // checked colours where a rule states them, else gpui-component's own
    // selected ghost's ([`checked_toggle`]).
    let (checked, drawn) = match spec.open.then(|| checked_toggle(cx)) {
        Some((checked, drawn)) => (checked, Some(drawn)),
        None => (None, None),
    };
    let mut button_info = info::panel_toggle(cx.theme(), &spec, styled, delay, resolved(cx), drawn);
    let PanelToggle {
        button_id: id,
        icon,
        drawn,
        tooltip,
        action,
        open,
        ..
    } = spec;
    if styled {
        button_info = button_info.geometry("tooltip");
    }
    let icon = chrome_glyph(&drawn, &icon).map(|icon| {
        let size = info::native_value(
            cx,
            native_theme_gpui::geometry::icon_size_small,
            "icon_size_small",
            &mut button_info,
        );
        tool_icon_tinted(
            cx,
            glyph_at(icon, size),
            if open {
                WidgetState::CHECKED
            } else {
                WidgetState::NONE
            },
            &FLAT_ICON_TINT,
            &mut button_info,
        )
    });
    let dispatched = action.boxed_clone();
    let base = match checked {
        Some(checked) => Button::new(id).custom(checked),
        None => ButtonKind::Ghost.apply(Button::new(id), cx),
    };
    let button = refined(base.small(), tool_button_box(cx).as_ref());
    // Selected, it is not refined at rest: upstream replays the refinement
    // over the selected style (button/button.rs, RenderOnce for Button), so
    // `ghost_button_rest`'s transparent fill would hide the selected one, and
    // a selected Button takes no hover or press style to outline; it is
    // edged in the checked flat body's stroke instead, where stated.
    let button = if open {
        native_info(
            button,
            cx,
            native_theme_gpui::geometry::ghost_button_checked,
            "ghost_button_checked",
            &mut button_info,
        )
    } else {
        ButtonKind::Ghost.at_rest(button, cx, &mut button_info)
    };
    let button = button
        .selected(open)
        .toggled(open)
        .map(|button| match icon {
            Some(icon) => button.child(listed_icon(ui, icon, elements::icon_of(id))),
            None => labelled(ui, cx, button, id, tooltip),
        })
        .on_click(move |_, window, cx| window.dispatch_action(dispatched.boxed_clone(), cx));
    // `InfoExt::info` by path: `ButtonVariants::info` picks the Info variant.
    InfoExt::info(
        button,
        ui,
        SharedString::from(format!("chrome-button-{id}")),
        button_info,
    )
    .tooltip(tip)
    .when_some(delay, |button, delay| button.tooltip_show_delay(delay))
}

/// The gap between the theme settings' rows, and between each row's label
/// and its control, where `layout.widget_gap` is unstated (unstated-sizes spec §3.1). The
/// settings are the showcase's own element, with no toolkit default to fall
/// back on, so this is the showcase's own choice, not a platform's value,
/// and the settings' info says so.
pub(crate) const THEME_SETTINGS_GAP: Pixels = px(8.);

/// The theme settings (unstated-sizes spec §3.3; showcase-layout S2): `rows`, each `(id, text,
/// control)`, a `label` reading `text` above `control`. The rows, and each row's label and
/// control, are `widget_gap` apart, or [`THEME_SETTINGS_GAP`] where that is
/// unstated. The side panel pads around them (`side_panel`), so they add no
/// margin of their own; they take the width they are given, and so do the
/// controls.
pub(crate) fn theme_settings<const N: usize>(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    widget_gap: Option<Pixels>,
    rows: [(&'static str, &'static str, AnyElement); N],
) -> Stateful<Div> {
    let gap = widget_gap.unwrap_or(THEME_SETTINGS_GAP);
    let mut settings_info = info::theme_settings(widget_gap, THEME_SETTINGS_GAP);
    if widget_gap.is_some() {
        settings_info = settings_info.geometry("widget_gap");
    }
    v_flex()
        .w_full()
        .gap(gap)
        .children(rows.map(|(id, text, control)| {
            v_flex()
                .w_full()
                .gap(gap)
                .child(sidebar_label(ui, cx, id, text))
                .child(control)
        }))
        .info(ui, CHROME_THEME_SETTINGS, settings_info)
        .w_full()
        .min_w_0()
        .debug_selector(|| CHROME_THEME_SETTINGS.into())
}

/// A label of the side panel reading `text`, `id` its info's id and debug
/// selector: plain text in the installed 0.8.0 theme's
/// `sidebar.item_label(NONE)` ([`text_in`]) where it gives a font gpui
/// can letter it in, else `text_sm`, in the colour the side panel sets. Not
/// a `Label`: `Label::render` paints `foreground` on its own element
/// (label.rs:244), over the sidebar's text colour.
fn sidebar_label(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    text: &'static str,
) -> Stateful<Div> {
    let native = resolved(cx);
    let text_div = native
        .and_then(|r| {
            text_in(
                &r.typography,
                &r.sidebar.item_label(WidgetState::NONE),
                "sidebar.item_label(NONE)",
                text,
            )
        })
        .unwrap_or_else(|| div().text_sm().child(text));
    text_div
        .info(ui, id, info::sidebar_label(cx.theme(), native))
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// The side panel (showcase-layout S2): `settings` over `separator`, over `inspector`,
/// which fills the rest of the panel's height and scrolls its own content;
/// filled with the model's sidebar colour and lettered in its font's colour.
/// The three are one content, scrolled on `scroll` where it is taller than
/// the panel ([`crate::support::gutter_scroll`], `relayout` its frame's
/// relayout): the inspector then keeps its own height, its TabBar's and its
/// info's down to the first row (`inspector::PanelLook::body_min_height`),
/// so every control stays reachable at every text scale in the fixed
/// window, and the panel never runs past its bounds.
/// Where the theme states any padding side of `sidebar.container(NONE)`
/// ([`sidebar_padding`]), the whole panel is padded by it, a side it leaves
/// unstated by `container_margin`, and the content adds none; where it
/// states no side, `container_margin` pads the settings
/// ([`side_panel_content_margin`]). Its `container_margin` line is recorded
/// only where the margin pads something.
///
/// Plain elements, not upstream's `Sidebar`: a Sidebar's children must
/// implement `SidebarItem` (sidebar/mod.rs:229), and neither the settings
/// nor the inspector is an item.
#[allow(clippy::too_many_arguments)]
pub(crate) fn side_panel(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    container_margin: Option<Pixels>,
    settings: impl IntoElement,
    separator: impl IntoElement,
    inspector: impl IntoElement,
    scroll: &gpui::ScrollHandle,
    relayout: impl Fn(&mut App) + 'static,
) -> Stateful<Div> {
    let own = sidebar_padding(cx);
    let mut panel_info = info::side_panel(cx.theme(), container_margin, own);
    if container_margin.is_some() && own.is_none_or(|sides| sides.iter().any(Option::is_none)) {
        panel_info = panel_info.geometry("container_margin");
    }
    // The model's sidebar: `sidebar.container(NONE).fill` and
    // `sidebar.item_label(NONE).color`, which the connector installs as the
    // `sidebar` and `sidebar_foreground` tokens.
    v_flex()
        .size_full()
        .bg(cx.theme().sidebar)
        .text_color(cx.theme().sidebar_foreground)
        .when_some(own, |panel, sides| {
            padded(panel, sides, container_margin, container_margin)
        })
        .child(
            crate::support::gutter_scroll(
                CHROME_SIDE_PANEL_SCROLL,
                scroll,
                v_flex()
                    .w_full()
                    .debug_selector(|| CHROME_SIDE_PANEL_CONTENT.into())
                    .child(
                        with_padding(
                            div().w_full(),
                            side_panel_content_margin(cx, container_margin),
                        )
                        .child(settings),
                    )
                    .child(separator)
                    // Grown from nothing over the room the settings leave, so
                    // it is never the inspector's own content that makes the
                    // panel's content taller than the panel.
                    .child(
                        div()
                            .w_full()
                            .flex_grow_1()
                            .flex_basis(px(0.))
                            .child(inspector),
                    ),
                relayout,
                cx,
            )
            .w_full()
            .flex_1()
            .min_h_0(),
        )
        .info(ui, CHROME_SIDE_PANEL, panel_info)
        .size_full()
}

/// `sidebar.container(NONE)`'s padding sides (top, right, bottom, left) in
/// the installed 0.8.0 theme, where it states any side of them: the side
/// panel's own padding. It then pads the whole panel, a side it leaves
/// unstated by `layout.container_margin`, and the panel's content adds none
/// ([`side_panel_content_margin`]), as the egui showcase's side panel takes
/// it. `None` where it states no side.
pub(crate) fn sidebar_padding(cx: &App) -> Option<[Option<f32>; 4]> {
    value(cx, |r| {
        native_theme_gpui::padding_of(&r.sidebar.container(WidgetState::NONE))
    })
    .filter(|sides| sides.iter().any(Option::is_some))
}

/// The padding of the side panel's settings and of the inspector's content:
/// `layout.container_margin`, or none where the theme states the panel's own
/// padding ([`sidebar_padding`]), which pads them already.
pub(crate) fn side_panel_content_margin(
    cx: &App,
    container_margin: Option<Pixels>,
) -> Option<Pixels> {
    match sidebar_padding(cx) {
        Some(_) => None,
        None => container_margin,
    }
}

/// One of the Layout page's `Sidebar` samples (showcase-layout S5).
pub(crate) struct SidebarSample {
    /// Its info's id and its debug selector.
    pub id: &'static str,
    /// Whether it is collapsed to its icon rail.
    pub collapsed: bool,
    /// The text its `SidebarHeader` reads.
    pub header: &'static str,
    /// The text its `SidebarFooter` reads, in the rail its first letter.
    pub footer: &'static str,
    /// Its items, as `(id, label, icon, drawn)`: `drawn` is `icon` as the
    /// chosen icon theme gives it. The first is active.
    pub items: [(&'static str, &'static str, IconName, ChromeIcon); 3],
    /// The chosen icon theme, as the Icons page names it.
    pub set: SharedString,
    /// Its height, which a Sidebar needs, its items being a list that takes
    /// the height it is given (sidebar/mod.rs, `RenderOnce for Sidebar`).
    pub height: Rems,
    /// The window's width, its own shadow left out, which a theme's width may be a part of.
    pub window_width: Pixels,
}

/// A `Sidebar` sample (showcase-layout S5): its items between its header and its
/// footer, collapsed to its icon rail where the sample says so; the texts of the
/// two are tagged `{id}-header` and `{id}-footer`. Its width expanded is
/// `geometry::sidebar`'s, where the theme states one, else upstream's
/// default, and collapsed upstream's fixed rail (sidebar/mod.rs,
/// `DEFAULT_WIDTH` and `COLLAPSED_WIDTH`).
pub(crate) fn sidebar(ui: &Entity<InfoRegistry>, cx: &App, sample: SidebarSample) -> Stateful<Div> {
    let SidebarSample {
        id,
        collapsed,
        header,
        footer,
        items,
        set,
        height,
        window_width,
    } = sample;
    let items = items
        .into_iter()
        .enumerate()
        .map(|(ix, (item_id, label, icon, drawn))| SampleItem {
            ui: ui.clone(),
            id: item_id,
            label,
            active: ix == 0,
            collapsed: false,
            icon,
            // `SidebarMenuItem::icon` takes an `Icon` alone (sidebar/menu.rs).
            drawn: drawn.svg_only(),
            set: set.clone(),
        });
    // Plain text, not a Label: `Label::render` sets `foreground` on its own
    // element (label.rs:244), which would hide the sidebar_foreground the
    // Sidebar gives its content.
    let mut sidebar_info = info::layout::sidebar(cx.theme(), collapsed, header, footer);
    let end = |text: &'static str| div().min_w_0().truncate().child(text);
    let shown_footer = if collapsed {
        footer.get(..1).unwrap_or(footer)
    } else {
        footer
    };
    native_info(
        Sidebar::new(id)
            .collapsed(collapsed)
            // In the rail the header is without its own side padding, which
            // would leave its text a third of the width; a SidebarFooter's
            // cannot be taken away, so there it reads an initial.
            .header(
                SidebarHeader::new()
                    .when(collapsed, |slot| slot.px_0())
                    .child(end(header).debug_selector(move || format!("{id}-header"))),
            )
            // The footer lays its children from the left either way
            // (sidebar/footer.rs, `SidebarFooter::new`), so the text's row
            // is the showcase's own.
            .footer(
                SidebarFooter::new().child(
                    h_row(cx)
                        .w_full()
                        .min_w_0()
                        .child(end(shown_footer).debug_selector(move || format!("{id}-footer"))),
                ),
            )
            .children(items),
        cx,
        |r| native_theme_gpui::geometry::sidebar(r, window_width),
        "sidebar",
        &mut sidebar_info,
    )
    .info(ui, id, sidebar_info)
    .h(height)
    .debug_selector(move || id.into())
}

/// The `SidebarToggleButton` that collapses a [`sidebar`] sample to its icon
/// rail and expands it again, showing `collapsed`. Upstream's own: it builds
/// its small ghost Button and its icon itself, so no geometry builder
/// reaches it.
pub(crate) fn sidebar_toggle(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    collapsed: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    SidebarToggleButton::new()
        .collapsed(collapsed)
        .accessibility_label(if collapsed {
            "Expand the sidebar"
        } else {
            "Collapse the sidebar"
        })
        .on_click(on_click)
        .info(ui, id, info::layout::sidebar_toggle(cx.theme(), collapsed))
        .debug_selector(move || id.into())
}

/// What a choice in [`native_sidebar`] runs, given the item's index.
#[cfg(feature = "widgets")]
pub(crate) type OnChoose = std::rc::Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The connector's `widgets::Sidebar`, as large as `size`, over
/// `items`, `(label, icon, drawn)`, `drawn` being `icon` as the chosen icon
/// theme gives it, the last of them under a section header, `chosen` the one
/// chosen; a choice hands `on_choose` its index.
#[cfg(feature = "widgets")]
pub(crate) fn native_sidebar(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    items: [(&'static str, IconName, ChromeIcon); 3],
    chosen: usize,
    size: gpui::Size<gpui::Length>,
    on_choose: OnChoose,
) -> Stateful<Div> {
    let labels = items
        .iter()
        .map(|(label, ..)| *label)
        .collect::<Vec<_>>()
        .join(", ");
    let last = items.len().saturating_sub(1);
    items
        .into_iter()
        .enumerate()
        .fold(
            widgets::Sidebar::new(SharedString::from(format!("{id}-panel"))),
            |sidebar, (ix, (label, icon, drawn))| {
                let on_choose = on_choose.clone();
                let item = widgets::SidebarItem::new(label)
                    .selected(ix == chosen)
                    .on_click(move |_, window, cx| on_choose(ix, window, cx));
                let item = match chrome_icon(&drawn.svg_only(), &icon) {
                    Some(icon) => item.icon(icon),
                    None => item,
                };
                let sidebar = if ix == last {
                    sidebar.section("More")
                } else {
                    sidebar
                };
                sidebar.item(item)
            },
        )
        .w_full()
        .info(
            ui,
            id,
            info::layout::native_sidebar(cx.theme(), resolved(cx), &labels),
        )
        .w(size.width)
        .h(size.height)
        .narrow_dir(cx)
        .debug_selector(move || id.into())
}

/// How wide and how high a box of the Layout page's disabled section is: the
/// showcase's own, wide enough for the table's two columns and lower than
/// the sidebar's and the scroll area's content, so their bars show.
#[cfg(feature = "widgets")]
const DISABLED_BOX: [f32; 2] = [240.0, 110.0];

/// The width and the height of each of the Data page's views that select
/// under a selection mode (`selection_tables`): room for five rows and the
/// header, or six list rows; the showcase's own.
#[cfg(feature = "widgets")]
const SELECTION_BOX: [f32; 2] = [240.0, 220.0];

/// The Data page's views that select as a Qt item view under a selection
/// mode, where the theme states Qt's item views (`list.interaction`
/// `QtItemView`): a table selecting several rows, one selecting columns, one
/// selecting nothing, and a list and a tree selecting several rows
/// (kde-more.md K1172, K1173, K1182 to K1184, K1258 to K1279); under
/// another theme each is gpui-component's, selecting one row, one column or
/// nothing.
#[cfg(feature = "widgets")]
pub(crate) fn selection_tables(
    ui: &Entity<InfoRegistry>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Stateful<Div>> {
    use gpui_component::tree::TreeItem;
    use info::data::selection_sample;
    use widgets::{SelectionMode, SelectionUnit};

    let [width, height] = SELECTION_BOX.map(px);
    let boxed = |element: AnyElement, id: &'static str, about: WidgetInfo| {
        div()
            .flex()
            .flex_col()
            .h(height)
            .child(element)
            .info(ui, id, about)
            .w(width)
            .debug_selector(move || id.into())
    };
    let tables = "native_theme_gpui::widgets::TablePlace and TableMirror, the mirror keeping the selection (TableSource::selection_mode)";
    let rows = selection_table(
        ("data-modes-rows-state", "data-modes-rows-view"),
        (SelectionMode::Extended, SelectionUnit::Rows),
        window,
        cx,
    );
    let columns = selection_table(
        ("data-modes-columns-state", "data-modes-columns-view"),
        (SelectionMode::Extended, SelectionUnit::Columns),
        window,
        cx,
    );
    let nothing = selection_table(
        ("data-modes-none-state", "data-modes-none-view"),
        (SelectionMode::NoSelection, SelectionUnit::Rows),
        window,
        cx,
    );
    let list = window.use_keyed_state("data-modes-list-state", cx, |window, cx| {
        ListState::new(crate::support::SelectListDelegate::new(), window, cx)
    });
    let list_focus = list.focus_handle(cx);
    let list_slot = list.read(cx).delegate().slot().clone();
    let list = selection_rows(
        "data-modes-list-view",
        &list_focus,
        &list_slot,
        widgets::SelectingList::new(&list, List::new(&list).scrollbar_visible(false)),
        cx,
    );
    let tree = window.use_keyed_state("data-modes-tree-state", cx, |_, cx| {
        TreeState::new(cx).items(vec![
            TreeItem::new("src", "src")
                .expanded(true)
                .child(TreeItem::new("lib", "lib.rs"))
                .child(TreeItem::new("main", "main.rs")),
            TreeItem::new("cargo", "Cargo.toml"),
            TreeItem::new("readme", "README.md"),
        ])
    });
    let tree_rows = window.use_keyed_state("data-modes-tree-rows", cx, |_, _| {
        widgets::TreeSelection::new(SelectionMode::Extended)
    });
    let tree_slot = window
        .use_keyed_state("data-modes-tree-menu", cx, |_, _| {
            widgets::KeyMenuSlot::new()
        })
        .read(cx)
        .clone();
    let tree_focus = tree.focus_handle(cx);
    let opened = tree_slot.clone();
    let tree = selection_rows(
        "data-modes-tree-view",
        &tree_focus,
        &tree_slot,
        widgets::SelectingTree::new(&tree, &tree_rows, |ix, entry, _, _| {
            widgets::ListRow::new(("data-modes-tree-row", ix)).child(entry.item().label.clone())
        })
        .menu_key(move |menu, window, cx| opened.open(menu, window, cx)),
        cx,
    );
    vec![
        boxed(
            rows,
            "data-modes-rows",
            selection_sample(
                "DataTable",
                "several rows (ExtendedSelection)",
                tables,
                "a click selects a row alone, Control and a click turn it over, Shift and a click select the range from the anchor; the arrows select alone, with Shift the range, with Control move the current row alone; Space adds it, Control and Space turn it over; Ctrl+A selects every row; the Menu key opens the context menu at the current cell's centre, with none current at the table's middle (kde-more.md K1173, K1185, K1218 to K1223, K1258 to K1263); with a row selected every column's section drawn selected (K248)",
            ),
        ),
        boxed(
            columns,
            "data-modes-columns",
            selection_sample(
                "DataTable",
                "columns (ExtendedSelection, SelectColumns)",
                tables,
                "a click on a cell or a column's section selects its column, with Shift the columns from the anchor, with Control turns it over; the keys as in the table selecting rows, by columns; a selected column's section drawn selected (kde-more.md K1182, K1183, K1258, K1264)",
            ),
        ),
        boxed(
            nothing,
            "data-modes-none",
            selection_sample(
                "DataTable",
                "nothing (NoSelection)",
                tables,
                "presses, the keys and the sections move the current cell, which stays ringed, and select nothing (kde-more.md K1184)",
            ),
        ),
        boxed(
            list,
            "data-modes-list",
            selection_sample(
                "List",
                "several rows (ExtendedSelection)",
                "gpui_component::list::List through native_theme_gpui::widgets::SelectingList, its delegate keeping a RowSelection (SelectingListDelegate), its rows SelectRow over ListRow",
                "as the table selecting several rows; each selected row inset by its own margin (kde-more.md K1172, K1173, K1218 to K1223, K1258 to K1279)",
            ),
        ),
        boxed(
            tree,
            "data-modes-tree",
            selection_sample(
                "Tree",
                "several rows (ExtendedSelection)",
                "gpui_component::tree::Tree through native_theme_gpui::widgets::SelectingTree, a TreeSelection keeping its rows by their items, each row a ListRow that lays the theme's indentation, arrow and branch lines (tree)",
                "as the list selecting several rows; src's arrow, where the theme states when (tree.toggles_at_press), else a plain click anywhere on it, Enter, Left and Right open and close it, the selection following its items, its rows sliding as tree.rows_transition states (kde-more.md K1172, K1173, K1218 to K1223, K1258 to K1279, K1304 to K1309)",
            ),
        ),
    ]
}

/// `rows`, the list or the tree of [`selection_tables`], in its frame named
/// `view_id`, `focus` its focus, inside a context menu that the Menu key
/// opens through `slot` at the current row and a right click at the pointer.
#[cfg(feature = "widgets")]
fn selection_rows(
    view_id: &'static str,
    focus: &gpui::FocusHandle,
    slot: &widgets::KeyMenuSlot,
    rows: impl IntoElement,
    cx: &App,
) -> AnyElement {
    let ground = crate::support::page_ground(cx);
    let frame = widgets::ViewFrame::new(view_id)
        .of_view(focus)
        .when(ground.is_none(), widgets::ViewFrame::rows_cut)
        .when_some(ground, widgets::ViewFrame::ground)
        .size_full()
        .child(div().flex_1().min_h_0().w_full().child(rows));
    selection_menu(view_id, slot, frame)
}

/// `frame`, one of [`selection_tables`]' views named `view_id`, inside a
/// context menu that the view's Menu key opens through `slot` at the
/// current item (kde-more.md K1185, K1218 to K1223) and a right click at
/// the pointer.
#[cfg(feature = "widgets")]
fn selection_menu(
    view_id: &'static str,
    slot: &widgets::KeyMenuSlot,
    frame: impl IntoElement,
) -> AnyElement {
    let [width, height] = SELECTION_BOX.map(px);
    div()
        .w(width)
        .h(height)
        .flex()
        .flex_col()
        .child(frame)
        .native_context_menu(sample_rows)
        .id(SharedString::from(format!("{view_id}-menu")))
        .key_menu(slot)
        .into_any_element()
}

/// One of [`selection_tables`]' tables, its state kept at `keys.0` and its
/// frame named `keys.1`, selecting as `mode` says.
#[cfg(feature = "widgets")]
fn selection_table(
    (state_key, view_id): (&'static str, &'static str),
    mode: (widgets::SelectionMode, widgets::SelectionUnit),
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    use crate::support::ModeTableDelegate;
    use gpui_component::FocusableExt as _;
    let columns = mode.1 == widgets::SelectionUnit::Columns;
    let none = mode.0 == widgets::SelectionMode::NoSelection;
    let table = window.use_keyed_state(state_key, cx, |window, cx| {
        widgets::TableMirror::state(ModeTableDelegate::new(mode, cx), window, cx)
            .row_selectable(!columns && !none)
            .col_selectable(columns)
    });
    let focus = table.focus_handle(cx);
    let slot = table.read(cx).delegate().source().slot().clone();
    let data = widgets::TableMirror::data_table(&table, cx)
        .focus_ring(false)
        .stripe(crate::support::data_table_stripes(cx))
        .scrollbar_visible(false, false);
    let parts = widgets::TableParts::of(cx, crate::support::data_table_size(cx));
    let place = widgets::TablePlace::new(&table, &parts, data, cx);
    let ground = crate::support::page_ground(cx);
    let frame = widgets::ViewFrame::new(view_id)
        .of_view(&focus)
        .when_some(ground, widgets::ViewFrame::ground)
        .size_full()
        .child(
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(widgets::TableLayer::new(place)),
        );
    selection_menu(view_id, &slot, frame)
}

/// The connector's views and bars disabled, each whole: a sidebar, a list, a
/// table, a scroll area, a tab bar and an expander. A wheel over the
/// disabled list or table scrolls `page`, the page's scroll area round
/// them, as Qt's area round a disabled view scrolls (kde-more.md K776).
#[cfg(feature = "widgets")]
pub(crate) fn disabled_widgets(
    ui: &Entity<InfoRegistry>,
    page: &gpui::ScrollHandle,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Stateful<Div>> {
    use crate::support::DisabledTableDelegate;
    use gpui::ScrollHandle;
    use gpui_component::FocusableExt as _;
    use info::layout::disabled_widget;

    let table = window.use_keyed_state("layout-disabled-table-state", cx, |window, cx| {
        widgets::TableMirror::state(DisabledTableDelegate::new(cx), window, cx)
    });
    let table_focus = table.focus_handle(cx);
    let [width, height] = DISABLED_BOX.map(px);
    let boxed = |element: AnyElement, id: &'static str, about: WidgetInfo| {
        div()
            .flex()
            .flex_col()
            .child(element)
            .info(ui, id, about)
            .w(width)
            .debug_selector(move || id.into())
    };
    let labels = ["Home", "Documents", "Downloads", "Pictures", "Music"];
    let sidebar = labels.into_iter().enumerate().fold(
        widgets::Sidebar::new("layout-disabled-sidebar-view").disabled(true),
        |sidebar, (ix, label)| sidebar.item(widgets::SidebarItem::new(label).selected(ix == 0)),
    );
    let rows = labels.into_iter().take(3).enumerate().map(|(ix, label)| {
        widgets::ListRow::new(("layout-disabled-row", ix))
            .view_disabled(true)
            .selected(ix == 0)
            .child(label)
    });
    let ground = crate::support::page_ground(cx);
    let list = widgets::ViewFrame::new("layout-disabled-list-view")
        .when(ground.is_none(), widgets::ViewFrame::rows_cut)
        .when_some(ground, widgets::ViewFrame::ground)
        .disabled(true)
        .wheel_to(page, gpui_base::ScrollbarAxis::Vertical, true)
        .children(rows);
    let data = widgets::TableMirror::data_table(&table, cx)
        .focus_ring(false)
        .stripe(crate::support::data_table_stripes(cx))
        .scrollbar_visible(false, false);
    let parts = widgets::TableParts::of(cx, crate::support::data_table_size(cx)).disabled(true);
    let data = widgets::TablePlace::new(&table, &parts, data, cx);
    let data = widgets::ViewFrame::new("layout-disabled-table-view")
        .of_view(&table_focus)
        .when_some(ground, widgets::ViewFrame::ground)
        .disabled(true)
        .wheel_to(page, gpui_base::ScrollbarAxis::Vertical, true)
        .size_full()
        .child(
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(widgets::TableLayer::new(data)),
        );
    let lines = (1..=12).map(|line| div().child(format!("Line {line} of 12")));
    let scrolled = window.use_keyed_state("layout-disabled-scroll-handle", cx, |_, _| {
        ScrollHandle::new()
    });
    let area = widgets::scroll_area(
        "layout-disabled-scroll-view",
        scrolled.read(cx),
        v_flex().children(lines),
    )
    .disabled(true);
    let tabs = native_tab_strip("layout-disabled-tab-bar")
        .disabled(true)
        .selected_index(0)
        .children(native_tabs(&[
            ("General", "layout-disabled-tab-0"),
            ("Advanced", "layout-disabled-tab-1"),
        ]));
    let expander = widgets::Expander::new("layout-disabled-expander-view")
        .disabled(true)
        .item(
            widgets::ExpanderItem::new("Details")
                .open(true)
                .child("What an item holds is the application's to disable."),
        )
        .item(widgets::ExpanderItem::new("More"));
    // Apart as the Basic page's.
    let expander = match resolved(cx).and_then(|r| r.layout.widget_gap) {
        Some(gap) => expander.gap(px(gap)),
        None => expander,
    };
    let still = "no press, no wheel and no focus";
    vec![
        boxed(
            div()
                .h(height)
                .child(sidebar.size_full())
                .into_any_element(),
            "layout-disabled-sidebar",
            disabled_widget(
                "Sidebar",
                "native_theme_gpui::widgets::Sidebar",
                "sidebar.container, sidebar.item, sidebar.item_label, the chosen item with SELECTED; scrollbar.track and scrollbar.thumb",
                still,
            ),
        ),
        boxed(
            list.into_any_element(),
            "layout-disabled-list",
            disabled_widget(
                "List rows",
                "native_theme_gpui::widgets::ViewFrame and ListRow::view_disabled",
                "list.container, list.highlight, list.item_label, the selected row with SELECTED",
                "none of its own; under list.interaction QtItemView the wheel over it scrolls the page round it (native-theme-gpui/widgets/view_frame.rs, ViewFrame::wheel_to; kde-more.md K776)",
            ),
        ),
        boxed(
            div().h(height).child(data).into_any_element(),
            "layout-disabled-table",
            disabled_widget(
                "DataTable",
                "native_theme_gpui::widgets::ViewFrame and TableParts::disabled, over gpui-component's DataTable, which has no disabled look",
                "list.container, list.header, list.header_rest, list.highlight, list.item_label, and the grid in list.grid_color_disabled",
                "no press, no focus and no sort; under list.interaction QtItemView the wheel over it scrolls the page round it, the table kept still (native-theme-gpui/widgets/view_frame.rs, ViewFrame::wheel_to; kde-more.md K776), elsewhere gpui-component's table, which has no such state, takes it",
            ),
        ),
        boxed(
            div().h(height).child(area).into_any_element(),
            "layout-disabled-scroll",
            disabled_widget(
                "Scroll area",
                "native_theme_gpui::widgets::scroll_area",
                "scrollbar.track and scrollbar.thumb",
                "no press; the wheel goes to what lies round it",
            ),
        ),
        boxed(
            tabs.into_any_element(),
            "layout-disabled-tabs",
            disabled_widget(
                "TabBar",
                "native_theme_gpui::widgets::TabBar",
                "tab.bar, tab.tab, tab.label, the selected tab with SELECTED",
                still,
            ),
        ),
        boxed(
            expander.into_any_element(),
            "layout-disabled-expander",
            disabled_widget(
                "Expander",
                "native_theme_gpui::widgets::Expander",
                "expander.container, expander.header, expander.header_label, expander.arrow",
                "no row opens, closes or takes the focus",
            ),
        ),
    ]
}

/// An item of a Layout page `Sidebar` sample.
///
/// A `Sidebar` renders its items itself, as it lays out its list
/// (sidebar/mod.rs, `RenderOnce for Sidebar`), so an item's info cannot be
/// wrapped around it from outside; this item builds its `SidebarMenuItem`
/// and wraps the info around what that renders.
#[derive(Clone)]
pub(crate) struct SampleItem {
    ui: Entity<InfoRegistry>,
    /// The item's info id and debug selector.
    id: &'static str,
    label: &'static str,
    active: bool,
    collapsed: bool,
    /// gpui-component's icon of the item, which `drawn` is of.
    icon: IconName,
    /// That icon as the chosen icon theme gives it.
    drawn: ChromeIcon,
    /// The chosen icon theme, as the Icons page names it.
    set: SharedString,
}

impl Collapsible for SampleItem {
    fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }
    fn is_collapsed(&self) -> bool {
        self.collapsed
    }
}

impl SidebarItem for SampleItem {
    fn render(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let mut item_info = info::layout::sidebar_item(
            cx.theme(),
            self.label,
            self.active,
            self.collapsed,
            &self.drawn,
            &self.set,
        );
        let icon = chrome_icon(&self.drawn, &self.icon)
            .map(|icon| sidebar_icon_sized(cx, icon, &mut item_info));
        let item = SidebarMenuItem::new(self.label);
        let item = match icon {
            Some(icon) => item.icon(icon),
            None => item,
        };
        let item = item.active(self.active).collapsed(self.collapsed);
        let selector = self.id;
        SidebarItem::render(item, id, window, cx)
            .info(&self.ui, self.id, item_info)
            .w_full()
            .debug_selector(move || selector.into())
    }
}

/// `icon` at the size a Sidebar sample's item shows it at: the platform's
/// small icon size, `native_theme_gpui::geometry::icon_size_small` of the installed 0.8.0
/// theme, which `item_info` is given the line of; the Icon's own size where
/// the theme states no `icons.sizes.small` (0.8.0 spec §10, rule 0).
///
/// Platform-facts §2.1.8 names macOS's small size the sidebar's, and states
/// 16px for Windows, KDE and GNOME. The panel size would not fit: KDE states
/// 48px for its `Panel` group (platform-facts §2.1.8), which fits neither an
/// expanded item's `h_7` row (sidebar/menu.rs:1001) nor the 48px rail
/// (sidebar/mod.rs:35). `SidebarMenuItem` keeps the icon it is given
/// (sidebar/menu.rs:993). The size goes on the Icon's style, which upstream
/// lays out as it would the same size given through `with_size`
/// (icon.rs:254-265), so a test can read it off the Icon this returns.
///
/// It takes the Icon built: a public helper that builds one and does not
/// report it fails `every_widget_reports_itself`, and the item it is handed
/// to reports it.
pub(crate) fn sidebar_icon_sized(cx: &App, icon: Icon, item_info: &mut WidgetInfo) -> Icon {
    match info::native_value(
        cx,
        native_theme_gpui::geometry::icon_size_small,
        "icon_size_small",
        item_info,
    ) {
        Some(Size::Size(size)) => icon.size(size),
        _ => icon,
    }
}

/// The showcase's two `TabBar`s.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TabBarKind {
    /// The inspector's (showcase-app spec §2.6): Widget and Theme.
    Inspector,
    /// The content panel's (showcase-layout S3): a tab per page, with upstream's menu of
    /// every tab (tab/tab_bar.rs, `TabBar::menu`).
    Pages,
}

/// A `TabBar` of `kind`, Underline at upstream's default size, over `tabs`, each
/// `(label, selector)`, `selected` the one shown; a click hands `on_click`
/// the index of the tab clicked.
///
/// Upstream's Underline bar pads neither itself nor its tabs (tab/tab.rs:
/// 140-142, tab/tab_bar.rs:691-701), leaving the inset to its container, so
/// the bar takes `container_margin`, the installed layout's
/// `geometry::container_margin`, on its left and right, as the side panel's
/// settings and the inspector's content do. Its bottom rule is drawn by an
/// absolute child at the bar's full size (tab/tab_bar.rs:1102-1107), so it still
/// runs from edge to edge. Where the layout states no margin, upstream's
/// none stands.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tab_bar(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    kind: TabBarKind,
    container_margin: Option<Pixels>,
    tabs: impl IntoIterator<Item = (&'static str, &'static str)>,
    selected: usize,
    menu_icon: Option<&SampleIcon>,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let menu_icon = menu_icon.and_then(SampleIcon::glyph);
    #[cfg(not(feature = "widgets"))]
    let _ = &menu_icon;
    let native = resolved(cx);
    let (id, info_id, menu, bar_info) = match kind {
        TabBarKind::Inspector => (
            "inspector-tabs",
            "chrome-inspector-tabs",
            false,
            info::inspector_tab_bar(cx.theme(), native),
        ),
        TabBarKind::Pages => (
            "page-tabs",
            "chrome-page-tabs",
            true,
            info::page_tab_bar(cx.theme(), native),
        ),
    };
    let tabs: Vec<(&'static str, &'static str)> = tabs.into_iter().collect();
    #[cfg(feature = "widgets")]
    if let Some(r) = native {
        // The page row's bar stands in the margin where no `tab.layout` says
        // where it stands.
        let margin = container_margin
            .filter(|_| kind == TabBarKind::Inspector || !tab_bar_draws_its_line(r));
        return native_tab_bar(ui, cx, r, kind, margin, tabs, selected, menu_icon, on_click);
    }
    let mut bar_info = info::tab_font(bar_info, native)
        .instance("padding", info::tab_bar_padding(container_margin));
    if container_margin.is_some() {
        bar_info = bar_info.geometry("container_margin");
    }
    let labels: Vec<&'static str> = tabs.iter().map(|&(label, _)| label).collect();
    let on_click = Rc::new(on_click);
    let on_tab = on_click.clone();
    let bar = TabBar::new(id)
        .underline()
        .when_some(container_margin, |bar, margin| bar.px(margin))
        .children(tabs.into_iter().map(|(label, selector)| {
            let tab = match native {
                Some(r) => tab(r, label),
                None => Tab::new().label(label),
            };
            tab.debug_selector(move || selector.into())
        }))
        .selected_index(selected)
        .on_click(move |ix, window, cx| on_tab(ix, window, cx));
    // Upstream's menu of every tab names each by its `label` (tab/tab_bar.rs,
    // `RenderOnce for TabBar`), which a tab whose label is a child has not
    // got, so the showcase builds the same Button and menu as the bar's
    // suffix.
    let bar = if menu {
        bar.suffix(
            Button::new("page-tabs-menu")
                .xsmall()
                .ghost()
                .dropdown_caret(true)
                .dropdown_menu(move |menu, _, _| {
                    labels
                        .iter()
                        .enumerate()
                        .fold(menu.scrollable(true), |menu, (ix, &label)| {
                            let on_click = on_click.clone();
                            menu.item(
                                PopupMenuItem::new(label)
                                    .checked(selected == ix)
                                    .on_click(move |_, window, cx| on_click(&ix, window, cx)),
                            )
                        })
                })
                .anchor(gpui::Anchor::TopRight),
        )
    } else {
        bar
    };
    bar.info(ui, info_id, bar_info)
}

/// What a click on the tab at an index runs.
#[cfg(feature = "widgets")]
type TabClick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// What a click on an expander's title runs, with the items' next state.
#[cfg(feature = "widgets")]
type ExpanderToggle = Rc<dyn Fn(&[bool; 2], &mut Window, &mut App)>;

/// `tabs`, each `(label, debug selector)`, as `widgets::Tab`s.
#[cfg(feature = "widgets")]
fn native_tabs(tabs: &[(&'static str, &'static str)]) -> Vec<widgets::Tab> {
    tabs.iter()
        .map(|&(label, selector)| widgets::Tab::new(label).debug_selector(|| selector.into()))
        .collect()
}

/// A tab row under a 0.8.0 theme: the connector's `widgets::TabBar`, which
/// draws exactly what `tab.*` states (ISSUES D7), as `TabLook::of`
/// reads it, standing on the line the bar draws (`widgets::TabBar`,
/// `Part::TabBarLine`); the page row's bar stands over its pages
/// (`native_tab_bar`).
#[cfg(feature = "widgets")]
fn native_tab_strip(id: &'static str) -> widgets::TabBar {
    widgets::TabBar::new(id)
}

/// `page`, the page a [`tab_bar`] of `labels` with its tab `selected` chosen
/// and `on_click` stands over, for the keys its theme gives a page of tabs
/// (`widgets::TabPage`).
#[cfg(feature = "widgets")]
pub(crate) fn tab_page(
    id: &'static str,
    labels: impl IntoIterator<Item = &'static str>,
    selected: usize,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
    page: impl IntoElement,
) -> widgets::TabPage {
    // Only the keys read this bar; `native_tab_bar` draws its own.
    let bar = native_tab_strip(id)
        .children(labels.into_iter().map(widgets::Tab::new))
        .selected_index(selected)
        .on_click(on_click);
    widgets::TabPage::of(id, &bar).child(page)
}

/// [`tab_bar`] under the 0.8.0 theme `r`: a [`native_tab_strip`] standing
/// where its tab widget stands, its tabs from `tab.bar`'s padding, which the
/// bar lays itself, over its pages, framed, `tab.bar(NONE)`'s
/// (`widgets::TabPages::Framed`), as a `QTabWidget` has them (kde-more.md
/// K813, K814: the first tab 1 in framed, 0 in document mode;
/// gnome-black-box.md GN-80). The page row's tab widget is the window's
/// central widget, with no layout margin (K814: the first tab at window x
/// 1), and where the theme states no `tab.layout` it stands in `margin`,
/// `layout.container_margin`, as the rest of the chrome does, its tabs
/// scrolling sideways where they do not fit, with the menu of
/// every page after them, a flat `widgets::Button`'s, showing `menu_icon`,
/// and under it, where the theme states no line of the bar's
/// ([`tab_bar_draws_its_line`]), a `widgets::Separator` parting it from the
/// page; the inspector's stands in the side panel's content `margin`, its
/// container's layout's, the bar's line and padding inside it.
#[cfg(feature = "widgets")]
#[allow(clippy::too_many_arguments)]
fn native_tab_bar(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    r: &native_theme::ResolvedTheme,
    kind: TabBarKind,
    margin: Option<Pixels>,
    tabs: Vec<(&'static str, &'static str)>,
    selected: usize,
    menu_icon: Option<Glyph>,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (id, info_id, menu, variant) = match kind {
        TabBarKind::Inspector => (
            "inspector-tabs",
            "chrome-inspector-tabs",
            false,
            NATIVE_TAB_BAR,
        ),
        // A GTK notebook draws no menu of its pages (gnome-black-box.md
        // GN-77: `enable-popup` adds no drawn node).
        TabBarKind::Pages if r.tab.layout == Some(native_theme::TabLayout::GtkNotebook) => {
            ("page-tabs", "chrome-page-tabs", false, NATIVE_TAB_BAR)
        }
        TabBarKind::Pages => ("page-tabs", "chrome-page-tabs", true, NATIVE_TAB_BAR_MENU),
    };
    let ruled = kind == TabBarKind::Pages;
    let mut bar_info = info::layout::native_page_tab_row(cx.theme(), r, variant, ruled)
        .instance(
            "padding",
            info::native_tab_bar_padding(r, kind == TabBarKind::Pages, margin),
        )
        .instance(
            "click",
            if r.tab.layout == Some(native_theme::TabLayout::GtkNotebook) {
                "selects the tab; the showcase keeps the state. Where the current tab becomes one the strip of whole tabs between the notebook's scroll buttons does not show, the strip moves by whole tabs as far as puts it in the slot at the end it came in from, in the frame that draws it; a tab already shown, or a focus alone, moves nothing (widgets::TabBar, scroll::Paging::follow; TabLayout::GtkNotebook, gnome-black-box.md GN-81a, GN-81e, GN-81f)"
            } else {
                "selects the tab; the showcase keeps the state. A tab the bar clips is scrolled just into view, as is a tab the menu selects, as QTabBar makes its current tab visible (widgets::TabBar, ScrollHandle::scroll_to_item)"
            },
        );
    let menu_icon = menu_icon.filter(|_| menu).map(|icon| {
        let size = info::native_value(
            cx,
            native_theme_gpui::geometry::icon_size_small,
            "icon_size_small",
            &mut bar_info,
        );
        let raster = matches!(icon, Glyph::Raster(..));
        if let Some(note) = info::buttons::flat_icon_colour(r).filter(|_| !raster) {
            bar_info = bar_info.clone().instance("icon colour", note);
        }
        (glyph_at(icon, size), size_px(size))
    });
    let labels: Vec<&'static str> = tabs.iter().map(|&(label, _)| label).collect();
    let on_click: TabClick = Rc::new(on_click);
    let on_tab = on_click.clone();
    let menu = menu.then(|| {
        bar_info = bar_info.clone().instance("menu", info::buttons::PAGES_MENU);
        // The chosen set's ChevronDown at `native_theme_gpui::geometry::icon_size_small`
        // (its own size where the theme states no `icons.sizes.small`, 0.8.0 spec
        // §10, rule 0); gpui-component's own glyph where the set has none, the
        // button otherwise empty. The least width is for a button with a text
        // (kde-more.md K262); Breeze gives none to an icon alone (not measured).
        widgets::Button::new("page-tabs-menu")
            .variant(native_theme::ButtonVariant::Flat)
            .min_w(px(0.))
            .accessibility_label("Pages")
            .map(|button| match menu_icon {
                Some((icon, side)) => button
                    .when_some(side, |button, side| button.icon_sized(side))
                    .icon(listed_icon(ui, icon, Some("chrome.page_tabs.menu.icon"))),
                None => button.icon(gpui_component::IconName::ChevronDown),
            })
            .when_some(
                elements::part_observer(ui, "chrome-page-tabs-menu"),
                |button, observer| button.on_part_bounds(observer),
            )
            .menu(move |menu| {
                labels.iter().enumerate().fold(menu, |menu, (ix, &label)| {
                    let on_click = on_click.clone();
                    menu.item(
                        widgets::MenuItem::new(label)
                            .checked(selected == ix)
                            .on_click(move |window, cx| on_click(&ix, window, cx)),
                    )
                })
            })
    });
    // Each bar stands over its pages as a framed `QTabWidget`'s, reading
    // `tab.bar(NONE)`, the standard bar the element list names for the page
    // row and the iced and egui showcases read: under `tab.layout` `QTabBar`
    // its padding laid and its line, as thick as the stroke states at its
    // bottom, in the row under the tabs, open under the selected tab
    // (kde-more.md K249, K813, K814), parting the row from the page
    // (`Part::TabBarLine`, the page row's the element
    // `chrome.page_tabs.rule`).
    let bar = native_tab_strip(id)
        .w_full()
        .over_pages(widgets::TabPages::Framed)
        .when_some(elements::part_observer(ui, info_id), |bar, observer| {
            bar.on_part_bounds(observer)
        })
        .children(native_tabs(&tabs))
        .selected_index(selected)
        .on_click(move |ix, window, cx| on_tab(ix, window, cx))
        .when_some(menu, |bar, menu| {
            // Under `tab.layout` `QTabBar` the bar is as high as its tabs and
            // the line (kde-more.md K249), so the menu, centred on the tabs'
            // row, adds no height: it overflows a box of none.
            if r.tab.layout == Some(native_theme::TabLayout::QTabBar) {
                bar.suffix(div().h(px(0.)).flex().items_center().child(menu))
            } else {
                bar.suffix(menu)
            }
        });
    if margin.is_some() {
        bar_info = bar_info.geometry("container_margin");
    }
    if kind == TabBarKind::Inspector {
        // The bar's fill runs on through the margin the bar stands in.
        let fill = native_theme_gpui::fill_of(
            &r.tab.bar(native_theme::TabQuery::new(WidgetState::NONE)),
            "tab.bar(NONE).fill",
        );
        return div()
            .id("inspector-tabs-row")
            .w_full()
            .when_some(margin, |row, margin| row.px(margin))
            .when_some(fill.ok().flatten(), |row, fill| row.bg(fill))
            .child(bar)
            .info(ui, info_id, bar_info);
    }
    let bar = bar
        .when_some(margin, |bar, margin| bar.px(margin))
        .info(ui, info_id, bar_info);
    if tab_bar_draws_its_line(r) {
        return bar;
    }
    // The page row's rule where the theme states no line of the bar's,
    // `separator.thickness` thick in `separator.color`, under the strip,
    // laid out after it: the rule takes the room it is drawn in,
    // `widgets::Separator`'s line, one device pixel at least, so it covers
    // none of the strip's last row of pixels.
    div()
        .id("page-tabs-row")
        .w_full()
        .flex()
        .flex_col()
        .child(bar.flex_none())
        .child(
            div()
                .relative()
                .w_full()
                .child(widgets::Separator::horizontal())
                .child(elements::record(ui, "chrome.page_tabs.rule")),
        )
}

/// Whether a `widgets::TabBar` over its pages draws the line that parts it
/// from them: under `tab.layout` `QTabBar` and `GtkNotebook`, from
/// `tab.bar(NONE)`'s stroke; under no stated layout it draws none
/// (`widgets::TabBar::over_pages`).
#[cfg(feature = "widgets")]
pub(crate) fn tab_bar_draws_its_line(r: &native_theme::ResolvedTheme) -> bool {
    use native_theme::TabLayout;
    matches!(
        r.tab.layout,
        Some(TabLayout::QTabBar | TabLayout::GtkNotebook)
    )
}

/// The variant a theme-drawn tab row's info names.
#[cfg(feature = "widgets")]
pub(crate) const NATIVE_TAB_BAR: &str = "widgets::TabBar";
/// The same, for the page row with its menu.
#[cfg(feature = "widgets")]
pub(crate) const NATIVE_TAB_BAR_MENU: &str = "widgets::TabBar, menu";

/// A `TabBar` of upstream's default variant, `TabVariant::Tab`, over
/// `labels`, `selected` the one shown; a click hands `on_click` the index of
/// the tab clicked.
///
/// What the installed 0.8.0 theme states reaches it per call where upstream
/// leaves a seam ([`tab`]).
pub(crate) fn tab_row(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    labels: &[&'static str],
    selected: usize,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let native = resolved(cx);
    #[cfg(feature = "widgets")]
    if let Some(r) = native {
        let tabs: Vec<(&'static str, &'static str)> =
            labels.iter().map(|&label| (label, label)).collect();
        let shown = labels.get(selected).copied().unwrap_or("none");
        let row_info = info::layout::native_tab_row(cx.theme(), r, NATIVE_TAB_BAR)
            .instance("tabs", labels.join(", "))
            .instance("selected", shown)
            .instance("click", "selects the tab; the showcase keeps the state");
        return native_tab_strip(id)
            .wrap()
            .when_some(elements::part_observer(ui, id), |bar, observer| {
                bar.on_part_bounds(observer)
            })
            .children(native_tabs(&tabs))
            .selected_index(selected)
            .on_click(on_click)
            .info(ui, id, row_info)
            .debug_selector(move || id.into());
    }
    let row_info = info::layout::tab_row(cx.theme(), labels, selected, native);
    let tabs = labels.iter().map(|&label| match native {
        Some(r) => tab(r, label),
        None => Tab::new().label(label),
    });
    TabBar::new(id)
        .children(tabs)
        .selected_index(selected)
        .on_click(on_click)
        .info(ui, id, row_info)
        .debug_selector(move || id.into())
}

/// An upstream `Tab` labelled `label`, given what the 0.8.0 theme `r`
/// states where upstream leaves a seam: the label a child in
/// `tab.label(NONE)` ([`text_in`]), over the `text_sm` the Tab sets on
/// itself (tab/tab.rs, `RenderOnce for Tab`), where the theme gives a font
/// gpui can letter it in, else upstream's own label; the tab at least
/// `tab.tab(NONE)`'s stated least width and height, through the Tab's
/// style, which its own `h` does not clear, upstream's own where unstated.
fn tab(r: &native_theme::ResolvedTheme, label: &'static str) -> Tab {
    let [min_w, min_h] = r.tab.tab(WidgetState::NONE).min_size;
    let tab = match text_in(
        &r.typography,
        &r.tab.label(WidgetState::NONE),
        "tab.label(NONE)",
        label,
    ) {
        Some(text) => Tab::new().child(text),
        None => Tab::new().label(label),
    };
    tab.when_some(min_w, |tab, w| tab.min_w(px(w)))
        .when_some(min_h, |tab, h| tab.min_h(px(h)))
}

/// The height of the panel under the Folder TabBar. The model states none,
/// so this is the showcase's own: room for its one line, in rems, so it
/// grows with the text.
const FOLDER_PANEL_HEIGHT: Rems = rems(4.);

/// A Folder tab's height at the default Size, 2 rem at the theme's font
/// size, upstream's, which it keeps private (tab/tab.rs,
/// `TabVariant::height`, the arm every variant but Underline takes): its
/// corner radius is capped at a third of it (tab/tab.rs,
/// `FolderTabMetrics::new`).
pub(crate) const FOLDER_TAB_HEIGHT: Rems = rems(2.);

/// The Folder bar's space above its tabs at the default Size, 0.25 rem at
/// the theme's font size, upstream's, which it keeps private (tab/tab.rs,
/// `FolderTabMetrics::new`).
pub(crate) const FOLDER_TOP_PADDING: Rems = rems(0.25);

/// A Folder tab's side padding at the default Size, 0.75 rem at the theme's
/// font size, upstream's (tab/tab.rs, `FolderTabMetrics::new`).
pub(crate) const FOLDER_PADDING_X: Rems = rems(0.75);

/// The height of the separator between two Folder tabs at the default
/// Size, 1 rem at the theme's font size, upstream's (tab/tab.rs,
/// `FolderTabMetrics::new`).
pub(crate) const FOLDER_SEPARATOR_HEIGHT: Rems = rems(1.);

/// The room between two Folder tabs that holds their separator, 0.25 rem
/// at the theme's font size: upstream's `FOLDER_TAB_GAP`, which it keeps
/// private (tab/tab.rs).
pub(crate) const FOLDER_TAB_GAP: Rems = rems(0.25);

/// The fill given to a Folder bar whose own, `tab_bar`, is the selected tab's
/// `tab_active` (kde-breeze's, both the window's): upstream's Folder draws
/// nothing behind an unselected tab, so the bar takes those tabs' fill,
/// `tab`, and the selected one shows on it. `None` keeps the bar's own: where
/// the two differ, and where `tab` is no opaque fill of another colour.
pub(crate) fn folder_bar_fill(t: &gpui_component::theme::Theme) -> Option<Hsla> {
    (t.tab_bar == t.tab_active && t.tab != t.tab_active && t.tab.a >= 1.0).then_some(t.tab)
}

/// A `TabBar` of upstream's `TabVariant::Folder` over `labels`, `selected`
/// the one shown and `disabled` the one that takes no click, above a panel
/// filled with `tab_active`, the colour the selected tab's shape is painted
/// in (tab/tab.rs, `folder_tab_shape`), so the tab joins it as the variant
/// is meant to sit, the bar filled so that the tab shows on it
/// ([`folder_bar_fill`]); a click hands `on_click` the index of the tab clicked.
/// Each tab is tagged `{id}-tab-{ix}` for the tests.
///
/// What the installed 0.8.0 theme states reaches it per call: each label a
/// child in `tab.label(NONE)` ([`text_in`]) where the theme gives a
/// font gpui can letter it in, else upstream's own label; each tab at least
/// `tab.tab(NONE)`'s stated least width and height. Upstream's Folder has no
/// seam for the theme's tab shape; `widgets::TabBar` draws that. The bar
/// is tagged `{id}-bar`.
pub(crate) fn folder_tab_row(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    labels: &[&'static str],
    selected: usize,
    disabled: usize,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let native = resolved(cx);
    let row_info = info::layout::folder_tab_row(cx.theme(), labels, selected, disabled, native);
    let tabs = labels.iter().enumerate().map(|(ix, &label)| {
        let tab = match native {
            Some(r) => tab(r, label),
            None => Tab::new().label(label),
        };
        tab.disabled(ix == disabled)
            .debug_selector(move || format!("{id}-tab-{ix}"))
    });
    let shown = labels.get(selected).copied().unwrap_or("none");
    // The bar in a box of its own, which changes none of its sizes, tagged
    // `{id}-bar` for the tests: upstream's `TabBar` takes no debug selector.
    v_flex()
        .child(
            div().debug_selector(move || format!("{id}-bar")).child(
                TabBar::new(id)
                    .folder()
                    .when_some(folder_bar_fill(cx.theme()), |bar, fill| bar.bg(fill))
                    .children(tabs)
                    .selected_index(selected)
                    .on_click(on_click),
            ),
        )
        .child(
            h_row(cx)
                .h(FOLDER_PANEL_HEIGHT)
                .justify_center()
                .bg(cx.theme().tab_active)
                .text_color(cx.theme().tab_active_foreground)
                .child(format!("{shown}: the selected tab's panel")),
        )
        .info(ui, id, row_info)
        .debug_selector(move || id.into())
}

/// The segmented control's look and gpui-component's values where the
/// theme states none, the connector's own widget's.
pub(crate) use native_theme_gpui::{
    SEGMENT_HEIGHT, SEGMENT_LABEL_SIZE, SEGMENT_PADDING, SEGMENTED_TRACK_PADDING, SegmentedLook,
};

/// A tab's side padding in upstream's Tab-variant `TabBar`, the padding
/// `widgets::TabBar` gives a side `tab.tab(NONE).padding` leaves unstated:
/// 0.75 rem at the theme's font size at the default Size
/// (tab/tab.rs:130-137, `TabVariant::inner_paddings`).
pub(crate) const TAB_PADDING: Rems = rems(0.75);

/// The width [`segmented`] lays its control over `labels` out at under `r`,
/// on `t`, the gpui-component theme whose own values stand where `r` states
/// none: each label as gpui's text system shapes it in the font the
/// control letters it in (`segmented_control.label(NONE)`'s family, weight,
/// slant and size, else upstream's `text_sm` in `t`'s font), its width
/// rounded up, as gpui's text element rounds a line's width up (gpui-pre
/// 0.3.12 `src/elements/text.rs:772`), inside the segment's stated side
/// padding ([`SEGMENT_PADDING`] on a side left unstated) and its own line at
/// rest, at least as wide as high where the theme says so
/// ([`SegmentedLook::least_width`]), the `separator_width` line before each segment after the first
/// where one is drawn and no gap is stated, `segment_gap` between neighbours, and the frame's
/// line width and the track's padding at both ends
/// ([`SegmentedLook::drawn_track_padding`]), each padding snapped to the
/// window's device pixel as gpui lays it out. The Basic page's column count
/// holds it
/// (M9-166): the segments stay on one row.
#[cfg(feature = "widgets")]
pub(crate) fn segmented_width(
    window: &Window,
    t: &gpui_component::theme::Theme,
    r: &native_theme::ResolvedTheme,
    labels: &[&str],
) -> f32 {
    use native_theme::FontStyle as NtFontStyle;
    let look = SegmentedLook::of(r);
    let style = &look.font;
    let lettered =
        native_theme_gpui::label_font_unmapped(style, "segmented_control.label(NONE)").is_none();
    let slant = match style.style {
        NtFontStyle::Normal => Some(gpui::FontStyle::Normal),
        NtFontStyle::Italic => Some(gpui::FontStyle::Italic),
        NtFontStyle::Oblique => Some(gpui::FontStyle::Oblique),
        _ => None,
    };
    let (font, size) = match slant.filter(|_| lettered) {
        Some(slant) => (
            gpui::Font {
                weight: FontWeight(f32::from(style.weight)),
                style: slant,
                ..gpui::font(native_theme_gpui::font_family(&style.family))
            },
            px(style.size_px),
        ),
        None => (
            gpui::font(t.font_family.clone()),
            SEGMENT_LABEL_SIZE.to_pixels(window.rem_size()),
        ),
    };
    let snapped = |v: f32| device_snapped(window, v);
    let [_, right, _, left] = look.padding;
    let side = |stated: Option<f32>| {
        snapped(stated.unwrap_or(f32::from(SEGMENT_PADDING.to_pixels(t.font_size))))
    };
    let padding = side(left) + side(right);
    let shaped = |label: &str| label_width(window, &font, size, label);
    let count = labels.len();
    // Each segment's own line at rest, at its position, lies outside its
    // padding, on both sides.
    let own_line = |ix: usize| {
        let at = native_theme_gpui::segment_position(ix, count);
        let part = r
            .segmented_control
            .segment(native_theme::StyleQuery::new(WidgetState::NONE).position(at));
        native_theme_gpui::stroke_width_of(&part).unwrap_or_default()
    };
    let line_box = look.label_line_box(r.typography.line_height_multiplier, window);
    // At least as wide as high where the theme says so (K28).
    let segments: f32 = labels
        .iter()
        .enumerate()
        .map(|(ix, label)| {
            let line = own_line(ix);
            let content = shaped(label) + padding + snapped(line) + snapped(line);
            look.least_width(line_box, line, t.font_size)
                .map_or(content, |least| content.max(snapped(least)))
        })
        .sum();
    // No line between segments and no frame, as upstream's, take no room, nor
    // does a line in the middle of a stated gap, 0 included.
    let line: f32 = look
        .separator_line()
        .iter()
        .filter(|_| look.gap.is_none())
        .map(|(_, width)| width)
        .sum();
    let neighbours = count.saturating_sub(1) as f32;
    let lines = neighbours * line;
    // `segment_gap` between neighbours, a negative one their overlap.
    let gaps = neighbours * look.gap.map(snapped).unwrap_or_default();
    let edges: f32 = look.frame_width().iter().map(|width| width + width).sum();
    let [_, track_right, _, track_left] = look.drawn_track_padding(t.font_size);
    segments + lines + gaps + edges + snapped(track_left) + snapped(track_right)
}

/// gpui-component's gap between the segments of a segmented `TabBar` at the
/// default Size (gpui-component 1.0.0 tab/tab_bar.rs, `TabBar::render`).
#[cfg(not(feature = "widgets"))]
const UPSTREAM_SEGMENT_GAP: gpui::Rems = gpui::rems(0.125);

/// The width [`segmented`] lays its control over `labels` out at without the
/// connector's widgets: upstream's segmented `TabBar` at the default Size,
/// which states its own values whatever the theme says (gpui-component
/// 1.0.0 tab/tab_bar.rs, `TabBar::render`; tab/tab.rs, `RenderOnce for
/// Tab`): each label shaped in `t`'s font at `text_sm`, its width rounded
/// up, inside [`SEGMENT_PADDING`] on each side, [`UPSTREAM_SEGMENT_GAP`]
/// between neighbours, and [`SEGMENTED_TRACK_PADDING`] at both ends, each
/// snapped to the window's device pixel as gpui lays it out. The Basic
/// page's column count holds it (M9-166).
#[cfg(not(feature = "widgets"))]
pub(crate) fn segmented_width(
    window: &Window,
    t: &gpui_component::theme::Theme,
    _r: &native_theme::ResolvedTheme,
    labels: &[&str],
) -> f32 {
    let rem = window.rem_size();
    let font = gpui::font(t.font_family.clone());
    let size = SEGMENT_LABEL_SIZE.to_pixels(rem);
    let snapped = |v: Rems| device_snapped(window, f32::from(v.to_pixels(rem)));
    let padding = snapped(SEGMENT_PADDING) + snapped(SEGMENT_PADDING);
    let segments: f32 = labels
        .iter()
        .map(|label| label_width(window, &font, size, label) + padding)
        .sum();
    let gaps = labels.len().saturating_sub(1) as f32 * snapped(UPSTREAM_SEGMENT_GAP);
    segments + gaps + snapped(SEGMENTED_TRACK_PADDING) + snapped(SEGMENTED_TRACK_PADDING)
}

/// `v` logical pixels as gpui lays a stated length out: snapped to the
/// window's device pixel, a midpoint toward zero (gpui 0.3.0 src/taffy.rs,
/// `to_taffy`; src/util.rs, `round_to_device_pixel`).
fn device_snapped(window: &Window, v: f32) -> f32 {
    let scale = window.scale_factor();
    let device = v * scale;
    (device.abs() - 0.5).ceil().copysign(device) / scale
}

/// The width of `label` shaped by gpui's text system in `font` at `size`,
/// rounded up, as gpui's text element rounds a line's width up (gpui-pre
/// 0.3.12 `src/elements/text.rs:772`).
#[allow(
    clippy::disallowed_methods,
    reason = "shape_line's panic is a debug_assert! on a newline (gpui-pre 0.3.12 \
              src/text_system.rs:679-682): the one non-test caller passes BASIC_SEGMENTS \
              (pages/basic.rs), constants without one, and the showcase tests call it in \
              debug builds, where a newline would fire the assert; its one run is the \
              label's whole length, so no run splits a character or passes the text"
)]
fn label_width(window: &Window, font: &gpui::Font, size: Pixels, label: &str) -> f32 {
    let run = gpui::TextRun {
        len: label.len(),
        font: font.clone(),
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    f32::from(
        window
            .text_system()
            .shape_line(SharedString::from(label.to_owned()), size, &[run], None)
            .width
            .ceil(),
    )
}

/// A segmented control over `labels`, `selected` the one shown; a click
/// hands `on_click` the index of the segment clicked.
///
/// The connector's `widgets::SegmentedControl`, which draws it from the
/// installed theme ([`SegmentedLook`]) and is upstream's segmented `TabBar`
/// without one; its segments and the lines between them are elements of the
/// list ([`elements::part_observer`]).
#[cfg(feature = "widgets")]
pub(crate) fn segmented(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    labels: &[&'static str],
    selected: usize,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let control_info = info::layout::segmented(cx.theme(), labels, selected, resolved(cx));
    div()
        .id(id)
        .flex()
        .child(
            native_theme_gpui::widgets::SegmentedControl::new(id)
                .segments(labels.iter().copied())
                .selected(selected)
                .on_change(on_click)
                .when_some(elements::part_observer(ui, id), |control, observer| {
                    control.on_part_bounds(observer)
                }),
        )
        .info(ui, id, control_info)
        .debug_selector(move || id.into())
}

/// A segmented control over `labels`, `selected` the one shown; a click
/// hands `on_click` the index of the segment clicked: upstream's segmented
/// `TabBar`, as the connector's widgets are off.
#[cfg(not(feature = "widgets"))]
pub(crate) fn segmented(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    labels: &[&'static str],
    selected: usize,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let control_info = info::layout::segmented(cx.theme(), labels, selected, resolved(cx));
    TabBar::new(id)
        .segmented()
        .children(labels.iter().map(|&label| Tab::new().label(label)))
        .selected_index(selected)
        .on_click(on_click)
        .info(ui, id, control_info)
        .debug_selector(move || id.into())
}

/// gpui-base's `HANDLE_PADDING` (resizable/resize_handle.rs:12): the padding
/// a resize handle puts on each side of its line. It is `pub(crate)`
/// upstream, so the showcase names it again to cover the handle's hit area.
const HANDLE_PADDING: Pixels = px(4.);

/// The box a resize handle gives its renderer's element across the
/// boundary: the connector's `widgets::HANDLE_SIZE`, gpui-base's own.
#[cfg(feature = "widgets")]
pub(crate) const HANDLE_SIZE: Pixels = native_theme_gpui::widgets::HANDLE_SIZE;

/// gpui-base's `HANDLE_SIZE` (resizable/resize_handle.rs:13), `pub(crate)`
/// upstream, which the connector names where its `widgets` are on.
#[cfg(not(feature = "widgets"))]
pub(crate) const HANDLE_SIZE: Pixels = px(1.);

/// The room the side panel keeps clear at its right edge for the splitter's
/// line: `native_theme_gpui::widgets::splitter_reserve` of the installed
/// 0.8.0 theme, whose line the connector's handle draws from the boundary
/// back over this strip, so it takes neither panel's content or margin.
/// None without the `widgets` feature, where gpui-component's 1 px line is
/// drawn.
pub(crate) fn splitter_reserve(cx: &App) -> Option<Pixels> {
    #[cfg(feature = "widgets")]
    return resolved(cx).and_then(native_theme_gpui::widgets::splitter_reserve);
    #[cfg(not(feature = "widgets"))]
    {
        let _ = cx;
        None
    }
}

/// What the handle `id` between the two panels `between` paints: the
/// connector's line (`native_theme_gpui::widgets::splitter_handle`; without
/// the `widgets` feature gpui-component's, `resize_handle_appearance`),
/// with an info target over the handle's whole hit area beside it.
///
/// That area is the line's box, which starts at the boundary, and
/// `HANDLE_PADDING` on either side of it: the handle is `straddle_extent`
/// wide, its box padded by `HANDLE_PADDING` each side, absolutely placed
/// `HANDLE_PADDING` left of the boundary (gpui-base
/// resizable/resize_handle.rs, `ResizeHandle::request_layout`). gpui lays
/// boxes out border-box (taffy 0.15.1 style/mod.rs:882; official GPUI's
/// taffy.rs never sets it), so taffy's clamp of an absolute box's min size
/// to its padding (compute/oof.rs:515-516) does not bite: 9px over 8. The
/// target is the handle's child, so a press on it is still the handle's
/// and starts its drag. Its sides are physical: gpui-base lays the handle,
/// and the connector its line, alike in either layout direction.
fn splitter_handle(
    ui: &Entity<InfoRegistry>,
    id: &'static str,
    between: &'static str,
) -> ResizeHandleRenderer {
    let ui = ui.clone();
    #[cfg(feature = "widgets")]
    let inner = native_theme_gpui::widgets::splitter_handle();
    #[cfg(not(feature = "widgets"))]
    let inner = gpui_component::resizable::resize_handle_appearance();
    Rc::new(
        move |handle: &ResizeHandleContext, window: &mut Window, cx: &mut App| {
            let line = inner(handle, window, cx)?;
            let info = info::resize_handle(cx.theme(), between, resolved(cx));
            // The element list's box of the line: where the connector's
            // line lies, from the boundary back over the panel before it,
            // `splitter.divider_width` wide; the handle's own pixel for
            // gpui-component's hairline.
            let width =
                px(HANDLE_SIZE.as_f32() + splitter_reserve(cx).unwrap_or_default().as_f32());
            let recorded = div()
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(width)
                .child(elements::record(&ui, "chrome.splitter"));
            let target = div()
                .size_full()
                .info(&ui, id, info)
                .absolute()
                .top_0()
                .bottom_0()
                .left(-HANDLE_PADDING)
                .right(-HANDLE_PADDING)
                .debug_selector(move || id.into());
            Some(
                div()
                    .flex_none()
                    .relative()
                    .h_full()
                    .w(HANDLE_SIZE)
                    .child(line)
                    .child(recorded)
                    .child(target)
                    .into_any_element(),
            )
        },
    )
}

/// The room the side panel keeps clear for the splitter in `direction`: as
/// the first panel the line's ([`splitter_reserve`]), as the second the
/// handle's own box ([`HANDLE_SIZE`]).
pub(crate) fn side_panel_strip(cx: &App, direction: LayoutDirection) -> Pixels {
    if direction.is_rtl() {
        HANDLE_SIZE
    } else {
        splitter_reserve(cx).unwrap_or_default()
    }
}

/// The window's body, one resizable group (showcase-layout S1): the side
/// panel, `side_panel` with the width its content takes, and `content`. A
/// hidden side panel, `None`, leaves the group, the content taking its room.
///
/// The group reports itself through its handle ([`splitter_handle`]), all
/// it draws of its own. An info target over the group or a panel would be
/// under the pointer all over the window, the inspector included, and would
/// take the place of what the inspector shows as the pointer moves to it
/// (showcase-app spec §4.4).
///
/// Right to left the side panel is the second of the two, at the right: the
/// group lays its panels from the left in either layout direction
/// (gpui-base resizable/mod.rs, `RenderOnce for ResizablePanelGroup`).
pub(crate) fn window_body(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    state: &Entity<ResizableState>,
    side_panel: Option<(Pixels, AnyElement)>,
    content: AnyElement,
) -> ResizablePanelGroup {
    // The splitter's line is painted back from the boundary over the strip
    // the first panel keeps clear for it, and the second's content starts
    // after the pixel of it that lies over that panel's left edge, where the
    // handle is (gpui-base resizable/panel.rs, `ResizablePanel::render`).
    let reserve = splitter_reserve(cx);
    let rtl = LayoutDirection::global(cx).is_rtl();
    let split = side_panel.is_some();
    let first = |panel: AnyElement| {
        div()
            .size_full()
            .when_some(reserve.filter(|_| split), |first, reserve| {
                first.pr(reserve)
            })
            .child(panel)
    };
    let second = |panel: AnyElement| {
        div()
            .size_full()
            .when(split, |second| second.pl(HANDLE_SIZE))
            .child(panel)
    };
    let side_panel = side_panel.map(|(width, panel)| {
        // As wide as its content and the strip, so the content keeps its
        // width whatever the line's; fixed, so a window resize goes to the
        // content panel, as the iced and egui showcases' do (gpui-base
        // resizable/panel.rs, `ResizablePanel::fixed`).
        let strip = side_panel_strip(cx, LayoutDirection::global(cx));
        resizable_panel()
            .size(px(width.as_f32() + strip.as_f32()))
            .fixed()
            .flex_none()
            .child(if rtl { second(panel) } else { first(panel) })
    });
    let content = resizable_panel().child(if rtl { first(content) } else { second(content) });
    let panels: Vec<_> = if rtl {
        [content].into_iter().chain(side_panel).collect()
    } else {
        side_panel.into_iter().chain([content]).collect()
    };
    h_resizable("body")
        .with_state(state)
        .with_handle_appearance(splitter_handle(
            ui,
            crate::CHROME_HANDLE,
            if rtl {
                "content | side panel"
            } else {
                "side panel | content"
            },
        ))
        .children(panels)
}

// ---------------------------------------------------------------------------
// Overlays (showcase-app spec §2.8) and the theme-error Alert (showcase-app spec §2.5)
// ---------------------------------------------------------------------------

/// The entrance `native_theme_gpui::geometry::dialog_entrance` gives the installed 0.8.0
/// theme's `dialog.entrance`, for every Dialog and AlertDialog the showcase
/// opens: `Ok(None)` where the theme states none, and the dialog keeps
/// upstream's; `None` before `native_theme_gpui::apply` ran. Counted in the self-tests
/// (`THEMED_ENTRANCES`).
fn themed_entrance(cx: &App) -> Option<native_theme_gpui::Mapped<Option<DialogEntrance>>> {
    #[cfg(test)]
    THEMED_ENTRANCES.with(|reads| reads.set(reads.get().saturating_add(1)));
    value(cx, native_theme_gpui::geometry::dialog_entrance)
}

/// Whether the theme centres its dialogs, as
/// `native_theme_gpui::geometry::dialog_placement` gives it, recorded in
/// `info` where it states a place; `false` where it states none, and the
/// dialog keeps upstream's.
fn placed(cx: &App, info: &mut WidgetInfo) -> bool {
    match value(cx, native_theme_gpui::geometry::dialog_placement) {
        Some(Ok(Some(centred))) => {
            *info = std::mem::take(info).geometry("dialog_placement");
            centred
        }
        Some(Err(unstated)) => {
            *info = std::mem::take(info).unmapped("dialog_placement", unstated);
            false
        }
        Some(Ok(None)) | None => false,
    }
}

/// How the dialog enters where `entrance` is what [`themed_entrance`]
/// reads: without motion where the theme states `DialogEntrance::None`,
/// upstream's default where it states none gpui can take.
pub(crate) fn entrance_of(
    entrance: &Option<native_theme_gpui::Mapped<Option<DialogEntrance>>>,
) -> info::ThemedEntrance {
    match entrance {
        Some(Ok(Some(DialogEntrance::None))) => info::ThemedEntrance::NoneStated,
        Some(Ok(Some(_))) => info::ThemedEntrance::Stated,
        Some(Err(unmapped)) => info::ThemedEntrance::Unmapped(unmapped.home()),
        Some(Ok(None)) | None => info::ThemedEntrance::Unstated,
    }
}

/// Whether the `native_theme_gpui::geometry` builder `build` applies to the installed
/// 0.8.0 theme: one is installed and states every value the builder reads.
fn applies<T>(
    cx: &App,
    build: fn(&native_theme::ResolvedTheme) -> native_theme_gpui::Mapped<T>,
) -> bool {
    value(cx, build).is_some_and(|value| value.is_ok())
}

#[cfg(test)]
thread_local! {
    /// How often a dialog's build read the theme's entrance
    /// ([`themed_entrance`]) on this thread; a test reads how much a
    /// build adds to it.
    pub(crate) static THEMED_ENTRANCES: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

/// `dialog` refined by `frame`, `native_theme_gpui::geometry::dialog` as
/// [`info::built`] evaluated it, capped at
/// `native_theme_gpui::geometry::dialog_max_width`
/// where the theme states a maximum width, and entering as `entrance`, the
/// theme's ([`themed_entrance`]), each recorded in `info` where it
/// applies, and where the theme states a value gpui cannot take, the home
/// named (0.8.0 spec §10, rule 0).
fn dialog_frame(
    dialog: Dialog,
    frame: info::Built<StyleRefinement>,
    entrance: Option<native_theme_gpui::Mapped<Option<DialogEntrance>>>,
    cx: &App,
    info: &mut WidgetInfo,
) -> Dialog {
    let dialog = refined(dialog, frame.record(info).as_ref());
    let dialog = match entrance {
        Some(Ok(Some(entrance))) => {
            *info = std::mem::take(info).geometry("dialog_entrance");
            dialog.entrance(entrance)
        }
        Some(Err(unstated)) => {
            *info = std::mem::take(info).unmapped("dialog_entrance", unstated);
            dialog
        }
        Some(Ok(None)) | None => dialog,
    };
    let dialog = if placed(cx, info) {
        dialog.centered()
    } else {
        dialog
    };
    match value(cx, native_theme_gpui::geometry::dialog_max_width) {
        Some(Ok(Some(width))) => {
            *info = std::mem::take(info).geometry("dialog_max_width");
            dialog.max_w(width)
        }
        _ => dialog,
    }
}

/// A `DialogTitle` reading `text`, refined by
/// `native_theme_gpui::geometry::dialog_title`, recorded in `info`.
fn dialog_title(cx: &App, text: &'static str, info: &mut WidgetInfo) -> DialogTitle {
    native_info(
        DialogTitle::new().child(text),
        cx,
        native_theme_gpui::geometry::dialog_title,
        "dialog_title",
        info,
    )
}

/// One entry of the command palette.
pub(crate) struct PaletteEntry {
    pub label: SharedString,
    /// What typing finds it by besides its label.
    pub keywords: Vec<SharedString>,
    /// gpui-component's icon of the entry, which `drawn` is of.
    pub icon: IconName,
    /// That icon as the chosen icon theme gives it.
    pub drawn: ChromeIcon,
    pub action: Box<dyn Action>,
}

impl Clone for PaletteEntry {
    fn clone(&self) -> Self {
        Self {
            label: self.label.clone(),
            keywords: self.keywords.clone(),
            icon: self.icon.clone(),
            drawn: self.drawn.clone(),
            action: self.action.boxed_clone(),
        }
    }
}

/// The palette's groups, as `(label, entries)`, each entry with its icon of
/// the chosen icon theme, or with none where that theme has none.
fn palette_groups(groups: Vec<(&'static str, Vec<PaletteEntry>)>) -> Vec<CommandGroup> {
    groups
        .into_iter()
        .map(|(label, entries)| {
            CommandGroup::new()
                .label(label)
                .items(entries.into_iter().map(|entry| {
                    let item = CommandItem::new()
                        .label(entry.label)
                        .keywords(entry.keywords)
                        .action(entry.action);
                    match chrome_icon(&entry.drawn, &entry.icon) {
                        Some(icon) => item.icon(icon),
                        None => item,
                    }
                }))
        })
        .collect()
}

/// The command palette (showcase-app spec §2.8): `dialog`, titled, holding an unbordered
/// `Command` over `state` with `groups`, whose icons are of the icon theme
/// named `set`. Running an entry dispatches its action, then closes the
/// palette.
///
/// The Dialog reports itself on its title: the Command fills the rest of
/// its content, and the surface around them is upstream's, out of reach.
pub(crate) fn command_palette(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    dialog: Dialog,
    state: &Entity<CommandState>,
    groups: Vec<(&'static str, Vec<PaletteEntry>)>,
    set: SharedString,
) -> Dialog {
    let groups = palette_groups(groups);
    let entrance = themed_entrance(cx);
    let frame = info::built(cx, native_theme_gpui::geometry::dialog, "dialog");
    let mut dialog_info = info::palette_dialog(
        cx.theme(),
        cx.reduce_motion(),
        entrance_of(&entrance),
        frame.applies(),
    );
    let dialog = dialog_frame(dialog, frame, entrance, cx, &mut dialog_info);
    let title = dialog_title(cx, "Command Palette", &mut dialog_info)
        .info(ui, "overlay-palette-dialog", dialog_info)
        .debug_selector(|| OVERLAY_PALETTE_TITLE.into());
    let (ui, state) = (ui.clone(), state.clone());
    dialog.title(title).content(move |content, _window, cx| {
        let command = Command::new(&state)
            .bordered(false)
            .placeholder("A page, a preset or a colour mode…")
            .on_confirm(|_, window, cx| window.close_dialog(cx));
        let command = groups.iter().cloned().fold(command, Command::group);
        content.child(
            command
                .info(
                    &ui,
                    "overlay-palette",
                    info::command_palette(cx.theme(), &set),
                )
                .debug_selector(|| OVERLAY_PALETTE.into()),
        )
    })
}

/// The About dialog (showcase-app spec §2.8): `dialog`, titled, stating `name_version`
/// and linking to `compatibility`, its lines the installed theme's
/// `layout.widget_gap` apart, read as each frame builds the content, so a
/// theme switched while it is open reaches it. The Dialog reports itself on
/// its title and on its content, the link on its own.
pub(crate) fn about(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    dialog: Dialog,
    name_version: &'static str,
    compatibility: &'static str,
) -> Dialog {
    let gapped = metric(cx, native_theme_gpui::geometry::widget_gap).is_some();
    let entrance = themed_entrance(cx);
    let frame = info::built(cx, native_theme_gpui::geometry::dialog, "dialog");
    let mut dialog_info = info::about_dialog(
        cx.theme(),
        gapped,
        cx.reduce_motion(),
        entrance_of(&entrance),
        frame.applies(),
    );
    let dialog = dialog_frame(dialog, frame, entrance, cx, &mut dialog_info);
    let title = dialog_title(cx, "About", &mut dialog_info);
    // A `DialogDescription` is built anew for every frame, so what the
    // refinement records is recorded once, here, and applied there.
    let description_style = native_info(
        StyleRefinement::default(),
        cx,
        native_theme_gpui::geometry::dialog_description,
        "dialog_description",
        &mut dialog_info,
    );
    if gapped {
        dialog_info = dialog_info.geometry("widget_gap");
    }
    let title = title
        .info(ui, "overlay-about-title", dialog_info.clone())
        .debug_selector(|| OVERLAY_ABOUT_TITLE.into());
    let ui = ui.clone();
    dialog.title(title).content(move |content, _window, cx| {
        let gap = metric(cx, native_theme_gpui::geometry::widget_gap);
        // Refined as `demo::link` refines every Link: `native_theme_gpui::geometry::link`,
        // the underline it leaves or removes at rest, and one line of
        // `link.label(NONE)` tall.
        let refined_link = value(cx, |r| {
            let label = r.link.label(WidgetState::NONE);
            native_theme_gpui::geometry::link(r).ok().map(|_| {
                (
                    label.decoration.kind == native_theme::DecorationKind::Underline,
                    px(line_box(&r.typography, &label)),
                )
            })
        })
        .flatten();
        let mut link_info = info::about_link(cx.theme(), refined_link.map(|(u, _)| u));
        let link = native_info(
            Link::new("about-compatibility")
                .href(compatibility)
                .child(concat!(
                    "the README's Compatibility table at v",
                    env!("CARGO_PKG_VERSION")
                )),
            cx,
            native_theme_gpui::geometry::link,
            "link",
            &mut link_info,
        )
        .when_some(refined_link, |link, (_, line)| link.line_height(line))
        .info(&ui, "overlay-about-link", link_info)
        .debug_selector(|| OVERLAY_ABOUT_LINK.into());
        content.child(
            with_gap(v_flex(), gap)
                .child(
                    div()
                        .debug_selector(|| OVERLAY_ABOUT_NAME.into())
                        .child(name_version),
                )
                .child(
                    div().debug_selector(|| OVERLAY_ABOUT_TEXT.into()).child(
                        DialogDescription::new()
                            .refine_style(&description_style)
                            .child("The gpui-component, gpui-base and gpui versions it requires, and those it was verified against, are in")
                            .child(link),
                    ),
                )
                .info(&ui, "overlay-about", dialog_info.clone()),
        )
    })
}

/// The preferences a switch flips.
#[derive(Clone, Copy)]
enum Preference {
    ReduceMotion,
    HighContrast,
    ReduceTransparency,
}

impl Preference {
    fn get(self, prefs: &AccessibilityPreferences) -> bool {
        match self {
            Self::ReduceMotion => prefs.reduce_motion,
            Self::HighContrast => prefs.high_contrast,
            Self::ReduceTransparency => prefs.reduce_transparency,
        }
    }
    fn set(self, overrides: &mut PreferenceOverrides, on: bool) {
        match self {
            Self::ReduceMotion => overrides.reduce_motion = Some(on),
            Self::HighContrast => overrides.high_contrast = Some(on),
            Self::ReduceTransparency => overrides.reduce_transparency = Some(on),
        }
    }
    /// The field's name, which its info names.
    fn field(self) -> &'static str {
        match self {
            Self::ReduceMotion => "reduce_motion",
            Self::HighContrast => "high_contrast",
            Self::ReduceTransparency => "reduce_transparency",
        }
    }
    /// The id and debug selector of the preference's switch.
    fn selector(self) -> &'static str {
        match self {
            Self::ReduceMotion => PREF_REDUCE_MOTION,
            Self::HighContrast => PREF_HIGH_CONTRAST,
            Self::ReduceTransparency => PREF_REDUCE_TRANSPARENCY,
        }
    }
}

/// The accessibility preferences the user set in the Preferences sheet, each
/// `None` until set there. Every theme install reads the OS's preferences
/// and puts these over them (`PreferenceOverrides::over`), so a preference
/// the user set stays across theme switches and reloads, and one the user
/// did not set follows the OS, as a native application's does.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PreferenceOverrides {
    pub(crate) text_scaling_factor: Option<f32>,
    pub(crate) reduce_motion: Option<bool>,
    pub(crate) high_contrast: Option<bool>,
    pub(crate) reduce_transparency: Option<bool>,
}

impl Global for PreferenceOverrides {}

impl PreferenceOverrides {
    /// `prefs` with every preference the user set replaced by the user's.
    pub(crate) fn over(&self, mut prefs: AccessibilityPreferences) -> AccessibilityPreferences {
        if let Some(scale) = self.text_scaling_factor {
            prefs.text_scaling_factor = scale;
        }
        if let Some(on) = self.reduce_motion {
            prefs.reduce_motion = on;
        }
        if let Some(on) = self.high_contrast {
            prefs.high_contrast = on;
        }
        if let Some(on) = self.reduce_transparency {
            prefs.reduce_transparency = on;
        }
        prefs
    }

    /// The preferences the user set; none before the Preferences sheet set
    /// one.
    pub(crate) fn of(cx: &App) -> Self {
        cx.try_global::<Self>().cloned().unwrap_or_default()
    }
}

/// Record the user's preferences with `change` made, where a native theme
/// is installed, which the showcase then installs again, resolved for the
/// context they make (`Showcase::new` observes them); tell `ui`: the theme
/// is rebuilt, so an info shown for a target no longer drawn would keep the
/// colours of the theme before.
pub(crate) fn change_preferences(
    ui: &Entity<InfoRegistry>,
    cx: &mut App,
    change: impl FnOnce(&mut PreferenceOverrides),
) {
    if cx.native_theme().is_some() {
        let mut overrides = PreferenceOverrides::of(cx);
        change(&mut overrides);
        cx.set_global(overrides);
        ui.update(cx, |r, _| r.screen_changed());
    }
}

/// The smallest and largest text scale the Preferences sheet offers:
/// Windows' `UISettings.TextScaleFactor` range (platform-facts §1.2.7), the
/// one range the platform facts state. The model states none.
pub(crate) const TEXT_SCALE_MIN: f64 = 1.0;
const TEXT_SCALE_MAX: f64 = 2.25;
/// The step the text scale field moves by: the showcase's own choice, which
/// divides the range above evenly. The model states no step.
pub(crate) const TEXT_SCALE_STEP: f64 = 0.25;

/// The Reduce motion row's description in the Preferences sheet.
pub(crate) const REDUCE_MOTION_DESCRIPTION: &str = "reduce_motion: forwarded to gpui's own reduce-motion flag; off is no request, so an OS request keeps motion reduced whatever the switch shows";

/// `info` with the reason the installed theme's contrast is lower than the
/// preferences ask, where `pref` is High contrast and it is
/// (`support::contrast_held`): the switch shows what was asked for. Where
/// High contrast set the palette chosen aside
/// (`support::palette_set_aside`), the High contrast switch's info says so.
fn with_contrast_held(info: WidgetInfo, pref: Preference, cx: &App) -> WidgetInfo {
    if !matches!(pref, Preference::HighContrast) {
        return info;
    }
    let info = match contrast_held(cx) {
        Some(held) => info.instance("resolved", held.text()),
        None => info,
    };
    match crate::support::palette_set_aside(cx) {
        Some(palette) => info.instance("palette", crate::support::palette_set_aside_text(palette)),
        None => info,
    }
}

/// A row whose field is one of the showcase's own Switches, built as
/// upstream's switch field builds one (setting/fields/bool.rs, `BoolField`)
/// but wrapped in its info, which upstream's field has no room for. The
/// switch shows the preference the installed theme was asked for
/// (`support::requested_preferences`), not the level the theme resolved to,
/// which its info gives where it is lower.
fn preference_item(
    ui: &Entity<InfoRegistry>,
    title: &'static str,
    description: &'static str,
    pref: Preference,
    disabled: bool,
) -> SettingItem {
    let ui = ui.clone();
    let field = SettingField::render(move |options, _window, cx| {
        let clicked = ui.clone();
        sheet_switch(
            &ui,
            cx,
            SheetSwitch {
                selector: pref.selector(),
                field: pref.field(),
                checked: requested_preferences(cx).is_some_and(|p| pref.get(&p)),
                disabled: options.is_disabled(),
                size: options.size(),
            },
            |info| with_contrast_held(info, pref, cx),
            move |on, cx| change_preferences(&clicked, cx, |overrides| pref.set(overrides, on)),
        )
    });
    SettingItem::new(title, field)
        .description(description)
        .disabled(disabled)
}

/// A switch of the Preferences sheet: its id and debug selector, the name of
/// what it sets, which its info says, and how it is shown.
struct SheetSwitch {
    selector: &'static str,
    field: &'static str,
    checked: bool,
    disabled: bool,
    size: Size,
}

/// The Switch `switch` describes, its info completed by `note`; a click
/// hands `on_change` what it was turned to.
fn sheet_switch(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    switch: SheetSwitch,
    note: impl FnOnce(WidgetInfo) -> WidgetInfo,
    on_change: impl Fn(bool, &mut App) + 'static,
) -> Stateful<Div> {
    let SheetSwitch {
        selector,
        field,
        checked,
        disabled,
        size,
    } = switch;
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        let switch_info = note(info::inputs::native_switch(r, field, checked, disabled));
        return widgets::Switch::new(selector)
            .checked(checked)
            .disabled(disabled)
            .on_change(move |on: &bool, _window, cx| on_change(*on, cx))
            .info(ui, selector, switch_info)
            .debug_selector(move || selector.into());
    }
    let native = resolved(cx);
    let checked_background = native.and_then(|r| native_theme_gpui::variants::switch_color(r).ok());
    Switch::new(selector)
        .checked(checked)
        .disabled(disabled)
        .with_size(size)
        .when_some(checked_background, |switch, color| switch.color(color))
        .on_click(move |on: &bool, _window, cx| on_change(*on, cx))
        .info(
            ui,
            selector,
            note(info::preference_switch(
                cx.theme(),
                field,
                checked,
                disabled,
                native,
            )),
        )
        .debug_selector(move || selector.into())
}

/// Lay the application out in `direction`: gpui-base's global, which its
/// widgets, gpui-component's and the connector's read and the showcase's own
/// rows follow (`support::h_row`), and, where a native theme is installed,
/// that theme resolved for it: the showcase installs it again
/// (`Showcase::new` observes the preferences), its context taking the
/// direction from the global. Tell `ui`, as [`change_preferences`] does.
pub(crate) fn set_layout_direction(
    ui: &Entity<InfoRegistry>,
    cx: &mut App,
    direction: LayoutDirection,
) {
    direction.set_global(cx);
    if cx.native_theme().is_some() {
        let overrides = PreferenceOverrides::of(cx);
        cx.set_global(overrides);
    }
    ui.update(cx, |r, _| r.screen_changed());
}

/// The Preferences sheet's row that turns the layout direction
/// ([`set_layout_direction`]), its switch on while the application is laid
/// out from right to left. It works without a native theme too: the toolkit
/// mirrors by itself.
fn direction_item(ui: &Entity<InfoRegistry>) -> SettingItem {
    let ui = ui.clone();
    let field = SettingField::render(move |options, _window, cx| {
        let clicked = ui.clone();
        sheet_switch(
            &ui,
            cx,
            SheetSwitch {
                selector: PREF_RIGHT_TO_LEFT,
                field: "direction",
                checked: LayoutDirection::global(cx).is_rtl(),
                disabled: options.is_disabled(),
                size: options.size(),
            },
            |info| info.instance("direction", info::LAYOUT_DIRECTION),
            move |on, cx| {
                let direction = if on {
                    LayoutDirection::Rtl
                } else {
                    LayoutDirection::Ltr
                };
                set_layout_direction(&clicked, cx, direction);
            },
        )
    });
    SettingItem::new("Right to left", field).description(
        "direction: the showcase is laid out from right to left, and the theme resolved for it",
    )
}

/// The Preferences sheet (showcase-app spec §2.8): `sheet`, `width` wide, holding a
/// Settings page with the four accessibility preferences and, in a group of
/// its own, the layout direction ([`direction_item`]). A change is
/// recorded (`change_preferences`), and the showcase's `_preferences`
/// observer installs the theme again, resolved for the context it makes
/// (`Showcase::install`, through `native_theme_gpui::apply`). Without
/// a native theme there is nothing to re-install, and the preferences' rows
/// are disabled.
///
/// The Sheet reports itself on its title, the one part of it the showcase
/// builds; the Settings below report theirs.
pub(crate) fn preferences(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    sheet: Sheet,
    width: Pixels,
) -> Sheet {
    let disabled = cx.native_theme().is_none();
    let mut settings_info = info::preferences_settings(cx.theme());
    let scaled = ui.clone();
    let text_scale = SettingItem::new(
        "Text scale",
        SettingField::number_input(
            NumberFieldOptions {
                min: TEXT_SCALE_MIN,
                max: TEXT_SCALE_MAX,
                step: TEXT_SCALE_STEP,
            },
            |cx| {
                f64::from(
                    requested_preferences(cx)
                        .unwrap_or_default()
                        .text_scaling_factor,
                )
            },
            move |scale, cx| {
                change_preferences(&scaled, cx, |overrides| {
                    overrides.text_scaling_factor = Some(scale as f32)
                })
            },
        ),
    )
    .description("text_scaling_factor: the theme's font sizes are multiplied by it")
    .disabled(disabled);
    let group = native_info(
        SettingGroup::new(),
        cx,
        native_theme_gpui::geometry::scrollbar_gutter,
        "scrollbar_gutter",
        &mut settings_info,
    )
    .item(text_scale)
    .item(preference_item(
        ui,
        "Reduce motion",
        REDUCE_MOTION_DESCRIPTION,
        Preference::ReduceMotion,
        disabled,
    ))
    .item(preference_item(
        ui,
        "High contrast",
        "high_contrast: the theme is resolved at High contrast where it defines that level; the switch's info says where it does not",
        Preference::HighContrast,
        disabled,
    ))
    .item(preference_item(
        ui,
        "Reduce transparency",
        "reduce_transparency: the backdrop behind a dialog or a sheet is not drawn",
        Preference::ReduceTransparency,
        disabled,
    ));
    let settings = Settings::new("preferences").page(
        SettingPage::new("Accessibility")
            .description(
                "The theme is resolved again for them and installed with native_theme_gpui::apply",
            )
            .resettable(false)
            .default_open(true)
            .group(group)
            .group(
                SettingGroup::new()
                    .title("Layout")
                    .native(cx, native_theme_gpui::geometry::scrollbar_gutter)
                    .item(direction_item(ui)),
            ),
    );
    sheet
        .title(div().child("Preferences").info(
            ui,
            "overlay-preferences-sheet",
            info::preferences_sheet(cx.theme(), cx.reduce_motion()),
        ))
        .size(width)
        .child(
            settings
                .info(ui, "overlay-preferences", settings_info)
                .size_full()
                .debug_selector(|| OVERLAY_PREFERENCES.into()),
        )
}

/// An error `Alert` across the content, under the page TabBar (showcase-app spec §2.5),
/// reading `message`, its icon `drawn`: gpui-component's CircleX as the
/// chosen icon theme named `set` gives it.
///
/// An Alert always holds an `Icon` (alert.rs, `Alert`), so where the icon
/// theme has none it is handed an empty one, sized to nothing and invisible: gpui
/// paints nothing of an invisible element (gpui elements/div.rs,
/// `Interactivity::paint`), so its empty path is never loaded, and no other
/// icon theme's icon stands in.
pub(crate) fn alert(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    message: impl Into<SharedString>,
    drawn: ChromeIcon,
    set: &str,
) -> Stateful<Div> {
    let icon = chrome_icon(&drawn, &IconName::CircleX)
        .unwrap_or_else(|| Icon::empty().size_0().invisible());
    Alert::error(id, message.into())
        .icon(icon)
        .banner()
        .info(ui, id, info::theme_error_alert(cx.theme(), &drawn, set))
        .w_full()
}

// ---------------------------------------------------------------------------
// Page text (showcase-app spec §5.3)
// ---------------------------------------------------------------------------

/// A section heading reading `text`, in the installed 0.8.0 theme's
/// section-heading role ([`heading_role`]): its size, line box and weight,
/// as the iced showcase's section titles are, property by property (0.8.0 spec
/// §10, rule 0): where its role states no size, upstream's `text_base`; no
/// line box, the Label's own; no weight, semibold; and all three without an
/// installed theme. `id` is its info's id and its debug selector.
pub(crate) fn heading(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    text: impl Into<SharedString>,
) -> Stateful<Div> {
    let role = value(cx, |r| heading_role(&r.typography));
    let label = Label::new(text);
    let label = match role.and_then(|role| role.size) {
        Some(size) => label.text_size(size),
        None => label.text_base(),
    };
    let label = match role.and_then(|role| role.line_height) {
        Some(line_height) => label.line_height(line_height),
        None => label,
    };
    let label = match role.and_then(|role| role.weight) {
        Some(weight) => label.font_weight(weight),
        None => label.font_semibold(),
    };
    label
        .info(ui, id, info::text::heading(cx.theme(), role))
        // As wide as its text, not its column: the space beside a heading
        // is not the heading.
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// What a section heading is lettered in ([`heading_role`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HeadingRole {
    /// The text style read: `typography.headline`, laid over
    /// `typography.body`, or `typography.body` where the theme states no
    /// headline.
    pub(crate) home: &'static str,
    /// Its `size_px`, which the theme's text scale has already scaled;
    /// `None` where neither the headline nor the body states one: the
    /// showcase's own `text_base`.
    pub(crate) size: Option<Pixels>,
    /// Its line box ([`line_box`]) where it states a line height or a size;
    /// `None` where it states neither: the Label's own.
    pub(crate) line_height: Option<Pixels>,
    /// Its `weight`; `None` where neither the headline nor the body states
    /// one: the showcase's own semibold.
    pub(crate) weight: Option<FontWeight>,
}

/// The section heading's role in `typography`: `headline`, the platform's
/// section heading (`docs/platform-facts.md` §2.19, 0.7.2's
/// `text_scale.section_heading`), laid over `body`, property by property
/// (0.8.0 spec §4, `Typography::over_body`), or `body` where the theme states no
/// headline. Each property neither states is `None`, where the heading
/// keeps the showcase's own for that property alone (0.8.0 spec §10, rule 0).
pub(crate) fn heading_role(typography: &native_theme::Typography) -> HeadingRole {
    use native_theme::TextStated;
    let home = match typography.headline {
        Some(_) => "typography.headline",
        None => "typography.body",
    };
    let style = typography.over_body(typography.headline.as_ref());
    let stated = |property| style.stated.contains(property);
    HeadingRole {
        home,
        size: stated(TextStated::SIZE_PX).then(|| px(style.size_px)),
        line_height: (stated(TextStated::LINE_HEIGHT) || stated(TextStated::SIZE_PX))
            .then(|| px(line_box(typography, &style))),
        weight: stated(TextStated::WEIGHT).then(|| FontWeight(f32::from(style.weight))),
    }
}

/// The line box of `style`, one of `typography`'s text styles: its
/// `line_height` where stated, else its size by
/// `typography.line_height_multiplier` (0.8.0 spec §4, `Typography`; §5, "A text
/// part's `line_height`").
pub(crate) fn line_box(
    typography: &native_theme::Typography,
    style: &native_theme::TextStyle,
) -> f32 {
    if style.stated.contains(native_theme::TextStated::LINE_HEIGHT) {
        style.line_height
    } else {
        style.size_px * typography.line_height_multiplier
    }
}

/// A caption reading `text`, in the muted colour. `id` is its info's id and
/// its debug selector.
pub(crate) fn caption(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    text: impl Into<SharedString>,
) -> Stateful<Div> {
    Label::new(text)
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .info(ui, id, info::text::caption(cx.theme()))
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// A small Label reading `text`, in the colour the Label paints. `id` is its
/// info's id and its debug selector.
pub(crate) fn label(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: impl Into<SharedString>,
    text: impl Into<SharedString>,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    Label::new(text)
        .text_sm()
        .info(ui, id.clone(), info::text::label(cx.theme()))
        .self_start_dir(cx)
        .debug_selector(move || id.to_string())
}

/// A [`label`] whose info also holds the text it prints, for a label that
/// states values the page reads (the Layout page's spacing summary).
pub(crate) fn printed_label(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    text: impl Into<SharedString>,
) -> Stateful<Div> {
    let text: SharedString = text.into();
    Label::new(text.clone())
        .text_sm()
        .info(
            ui,
            id,
            info::text::label(cx.theme()).instance("text", text.to_string()),
        )
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

// ---------------------------------------------------------------------------
// The Buttons page
// ---------------------------------------------------------------------------

/// The Button variants the showcase builds, so the matches over them in
/// `info::buttons` are exhaustive and the compiler rejects a variant without
/// an arm.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonKind {
    Default,
    Primary,
    Secondary,
    Danger,
    Success,
    Warning,
    Info,
    /// `native_theme_gpui::variants::ghost_button`
    /// ([`ghost_variant`]), not upstream's `.ghost()`.
    Ghost,
    /// `native_theme_gpui::variants::bordered_button`, filled with `ThemeColor`
    /// `button` at rest; built only where that returns `Some`
    /// (`ButtonKind::built`), and never selected: a selected Button takes no
    /// rest fill.
    Bordered,
    Link,
    Text,
    /// Default, outlined.
    DefaultOutline,
    /// Primary, outlined.
    PrimaryOutline,
}

impl ButtonKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Primary => "Primary",
            Self::Secondary => "Secondary",
            Self::Danger => "Danger",
            Self::Success => "Success",
            Self::Warning => "Warning",
            Self::Info => "Info",
            Self::Ghost => "Ghost",
            Self::Bordered => "Bordered",
            Self::Link => "Link",
            Self::Text => "Text",
            Self::DefaultOutline => "Default, outline",
            Self::PrimaryOutline => "Primary, outline",
        }
    }
    /// `button` given this variant.
    fn apply(self, button: Button, cx: &App) -> Button {
        match self {
            Self::Default => button,
            Self::Primary => button.primary(),
            Self::Secondary => button.secondary(),
            Self::Danger => button.danger(),
            Self::Success => button.success(),
            Self::Warning => button.warning(),
            // By path: `InfoExt::info` is in scope too.
            Self::Info => ButtonVariants::info(button),
            Self::Ghost => button.custom(ghost_variant(cx)),
            Self::Bordered => match bordered(cx) {
                Some(v) => button.custom(v).bg(cx.theme().button),
                None => button,
            },
            Self::Link => button.link(),
            Self::Text => button.text(),
            Self::DefaultOutline => button.outline(),
            Self::PrimaryOutline => button.primary().outline(),
        }
    }
    /// `button`, of this kind and refined by its box, at rest: a Ghost
    /// refined by `native_theme_gpui::geometry::ghost_button_rest`, which hides the
    /// variant's outline at rest and lays it out inside the box, `info`
    /// given its line; a Link and a Text button without the edge
    /// `geometry::button` gives every kind; any other as it is. Not for a selected Button:
    /// upstream replays the refinement over the selected style, whose fill
    /// its transparent one would hide.
    pub(crate) fn at_rest(self, button: Button, cx: &App, info: &mut WidgetInfo) -> Button {
        match self {
            Self::Ghost => native_info(
                button,
                cx,
                native_theme_gpui::geometry::ghost_button_rest,
                "ghost_button_rest",
                info,
            ),
            // A button of its text alone has no edge in any state:
            // `geometry::button`'s is a push button's, which upstream's hover
            // and press styles then make transparent.
            Self::Link | Self::Text => button.border_color(cx.theme().transparent),
            _ => button,
        }
    }
    /// native-theme's variant of this kind, which the theme-drawn
    /// `widgets::Button` draws; `None` for a kind only gpui-component has.
    /// `Bordered` stands for the platform's standard button on
    /// gpui-component's, so it is the Standard one.
    #[cfg(feature = "widgets")]
    pub(crate) fn native(self) -> Option<native_theme::ButtonVariant> {
        use native_theme::ButtonVariant;
        match self {
            Self::Default | Self::Bordered => Some(ButtonVariant::Standard),
            Self::Primary => Some(ButtonVariant::Primary),
            Self::Secondary => Some(ButtonVariant::Secondary),
            Self::Danger => Some(ButtonVariant::Destructive),
            Self::Ghost => Some(ButtonVariant::Flat),
            Self::Link => Some(ButtonVariant::Link),
            Self::DefaultOutline => Some(ButtonVariant::Outlined),
            Self::Success | Self::Warning | Self::Info | Self::Text | Self::PrimaryOutline => None,
        }
    }
    /// The kind a Button asked for as `self` is built as under the installed
    /// theme: [`Self::built_with`] whether it states a hover border.
    pub(crate) fn built(self, cx: &App) -> Self {
        self.built_with(bordered(cx).is_some())
    }
    /// The kind a Button asked for as `self` is built as: `Default` for
    /// `Bordered` where the theme states no hover border (`hover_border`
    /// false), `self` otherwise.
    pub(crate) fn built_with(self, hover_border: bool) -> Self {
        match self {
            Self::Bordered if !hover_border => Self::Default,
            kind => kind,
        }
    }
}

/// `variants::bordered_button` under the theme a Button's info is given
/// ([`button_theme`]), where there is one and a rule of it states a hovered
/// button's stroke in a form gpui can take.
fn bordered(cx: &App) -> Option<ButtonCustomVariant> {
    button_theme(cx).and_then(|r| {
        native_theme_gpui::variants::bordered_button(r, cx)
            .ok()
            .flatten()
    })
}

/// What a Button of the Buttons page is doing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonState {
    Idle,
    Disabled,
    Loading,
}

/// One Button of the Buttons page. `id` is its info's id and its debug
/// selector.
pub(crate) struct DemoButton {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: ButtonKind,
    pub state: ButtonState,
    /// Its icon, of the chosen icon theme. A loading Button shows its
    /// spinner in place of its icon, turning this one, or, where the widget
    /// icons serve the chosen set's Loader, that ([`spinner_default`]).
    pub icon: Option<SampleIcon>,
}

/// An application's Button: under a native theme the theme-drawn
/// `widgets::Button` where native-theme has the variant, else
/// gpui-component's, refined by `geometry::button`.
pub(crate) fn button(ui: &Entity<InfoRegistry>, cx: &App, spec: DemoButton) -> Stateful<Div> {
    button_turning(ui, cx, spec, None, true, None)
}

/// gpui-component's Button refined by `geometry::button` and, for the
/// connector's variants, built with `variants::*`, under any theme.
pub(crate) fn component_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    spec: DemoButton,
) -> Stateful<Div> {
    button_turning(ui, cx, spec, None, false, None)
}

/// A loading [`button`], its theme-drawn spinner drawing `icons`'
/// indicator. gpui-component's, where it has no icon of its own, is given
/// `spinner`, of the chosen icon theme, as its loading icon: since
/// gpui-component 0.10.0 a loading Button without an icon shows its spinner
/// where an icon would sit (button/button.rs:866-874). Where the chosen icon
/// theme has none, it is given none, as a loading Button with an icon is
/// given none, and the spinner turns its own default; so it is where the
/// widget icons serve the chosen set's Loader, which that default then is
/// ([`spinner_default`]).
pub(crate) fn loading_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    spec: DemoButton,
    spinner: Option<SampleIcon>,
    icons: &SpinnerIcons,
) -> Stateful<Div> {
    button_turning(ui, cx, spec, spinner, true, Some(icons))
}

/// What the Spinner's own default icon, gpui-component's Loader, is in this
/// window: upstream's glyph, the chosen set's (the widget icons serve it),
/// or nothing (the widget icons serve the set, and it has no Loader).
/// Without `svg-rasterize` there are no widget icons, and it is always
/// upstream's glyph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "svg-rasterize"), allow(dead_code))]
pub(crate) enum SpinnerDefault {
    Upstream,
    Set,
    Empty,
}

/// [`SpinnerDefault`] in this window: what the showcase's widget icons
/// answer for the Loader's path (`WidgetIcons::lookup`), `Upstream` where
/// none are installed or the build has none.
pub(crate) fn spinner_default(cx: &App) -> SpinnerDefault {
    #[cfg(feature = "svg-rasterize")]
    {
        use gpui_component::IconNamed as _;
        use native_theme_gpui::icons::IconAnswer;
        let Some(icons) = cx.try_global::<crate::app::ShowcaseWidgetIcons>() else {
            return SpinnerDefault::Upstream;
        };
        match icons.0.lookup(&IconName::Loader.path(), cx) {
            IconAnswer::Draw(_) => SpinnerDefault::Set,
            IconAnswer::Empty(_) => SpinnerDefault::Empty,
            _ => SpinnerDefault::Upstream,
        }
    }
    #[cfg(not(feature = "svg-rasterize"))]
    {
        let _ = cx;
        SpinnerDefault::Upstream
    }
}

/// What a loading Button's info says its spinner turns: `icon`, of the
/// chosen icon theme, where that theme gives it; where it does not, the
/// Button is given no icon, and the spinner turns its own default,
/// gpui-component's Loader, as `default` says it is drawn.
pub(crate) fn spinner_note(icon: &SampleIcon, default: SpinnerDefault) -> String {
    if icon.shown() {
        return icon.note("");
    }
    let set = &icon.set;
    match default {
        SpinnerDefault::Empty => format!(
            "none: {set} holds no SVG of one colour for it, so the Button is given no icon to turn, and the Spinner's own default, gpui-component's Loader, is answered by the connector's widget icons, which serve {set} and find no Loader in it: the Spinner draws nothing (native-theme-gpui/icons/widget.rs, WidgetIcons)"
        ),
        SpinnerDefault::Set => format!(
            "the widget icons' Loader of {set}: the Button is given no icon to turn, so the Spinner turns its own default, gpui-component's Loader (gpui-component/spinner.rs, Spinner::new), which the connector's widget icons serve from {set} (native-theme-gpui/icons/widget.rs, WidgetIcons)"
        ),
        SpinnerDefault::Upstream => format!(
            "gpui-component's own Loader, the Spinner's default (gpui-component/spinner.rs, Spinner::new): {set} holds no SVG of one colour for it, so the Button is given no icon to turn, and a loading Button given none turns the Spinner's own (button/button.rs:866-874, loading_icon)"
        ),
    }
}

/// What a theme-drawn loading Button's spinner draws, at `place`: the
/// indicator of the page's icon set, `icons`, where it has one, else an arc
/// (`widgets::Spinner`); the system's set where `icons` is not given.
#[cfg(feature = "widgets")]
fn button_spinner_note(icons: Option<&SpinnerIcons>, place: &str) -> String {
    let drawn = match icons {
        Some(icons) if icons.indicator => format!(
            "the {} icon set's own loading indicator, the page's",
            icons.set.map_or("none", |set| set.name())
        ),
        Some(icons) => format!(
            "an arc in spinner.color, spinner.stroke_width wide, as the page's icon set, {}, has no loading indicator",
            icons.set.map_or("none", |set| set.name())
        ),
        None => "the system icon set's own loading indicator, or an arc in spinner.color where it has none".to_owned(),
    };
    format!(
        "{place} while the Button loads, the theme's spinner at the icon's size, native_theme_gpui::widgets::Spinner: {drawn} (native-theme-gpui/widgets/button.rs, Button)"
    )
}

/// [`button`], gpui-component's alone where not `native`
/// ([`component_button`]), and where `spinner` is given, a loading Button
/// without an icon given it as its loading icon ([`loading_button`]); a
/// theme-drawn loading Button's spinner draws `icons`' indicator.
fn button_turning(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    spec: DemoButton,
    spinner: Option<SampleIcon>,
    native: bool,
    icons: Option<&SpinnerIcons>,
) -> Stateful<Div> {
    button_turning_as(ui, cx, spec, spinner, native, icons, None)
}

/// [`button_turning`], gpui-component's Button given `pushed`'s click and
/// notes where it is a toolbar's button drawn as a push button
/// ([`pushed_tool_button`]).
fn button_turning_as(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    spec: DemoButton,
    spinner: Option<SampleIcon>,
    native: bool,
    icons: Option<&SpinnerIcons>,
    pushed: Option<PushedTool<'_>>,
) -> Stateful<Div> {
    let DemoButton {
        id,
        label,
        kind,
        state,
        icon,
    } = spec;
    let asked = kind;
    let kind = kind.built(cx);
    // `Button::icon` and `loading_icon` take an `Icon` (`ButtonIcon`) alone
    // (button/button.rs, button/button_icon.rs).
    let icon = icon.as_ref().map(SampleIcon::svg_only);
    // Under a native theme, the connector's theme-drawn Button for every
    // variant native-theme has: its states' looks and its ring are the
    // theme's there, and a loading one turns the theme's spinner.
    #[cfg(feature = "widgets")]
    if let (Some(r), Some(variant)) = (resolved(cx).filter(|_| native), asked.native()) {
        let disabled = state == ButtonState::Disabled;
        let loading = state == ButtonState::Loading;
        let drawn = icon.as_ref().and_then(SampleIcon::icon);
        let drawn_as = info::buttons::NativeButton {
            query: native_theme::ButtonQuery::from(variant).state(if disabled {
                WidgetState::DISABLED
            } else {
                WidgetState::NONE
            }),
            toolbar: false,
            icon: drawn.is_some() || loading,
            loading,
        };
        let button = widgets::Button::new(id)
            .label(label)
            .variant(variant)
            .disabled(disabled)
            .loading(loading)
            .when_some(drawn, |button, icon| button.icon(icon))
            .when_some(icons.filter(|_| loading), |button, icons| {
                button.spinner_icons(icons.set, icons.theme.clone())
            });
        let place = if icon.is_some() {
            "in place of the button's icon"
        } else {
            "where an icon would sit"
        };
        let spinner = button_spinner_note(icons, place);
        return theme_drawn_button(ui, r, id, button, drawn_as, |info| {
            let info = match &icon {
                Some(icon) => info.instance("icon", icon.note("the Button shows its label alone")),
                None => info,
            };
            if loading {
                info.instance("spinner", spinner)
            } else {
                info
            }
        });
    }
    #[cfg(not(feature = "widgets"))]
    let _ = (native, icons);
    let spinner = spinner.as_ref().map(SampleIcon::svg_only);
    // Where the widget icons draw the chosen set's Loader, the Spinner's own
    // default is already that set's, so no loading icon is given: every
    // Spinner of the window then turns the same icon.
    let default = match state {
        ButtonState::Loading => spinner_default(cx),
        ButtonState::Idle | ButtonState::Disabled => SpinnerDefault::Upstream,
    };
    let served = default == SpinnerDefault::Set;
    let spun = spinner
        .as_ref()
        .and_then(SampleIcon::icon)
        .filter(|_| !served);
    let drawn = icon.as_ref().and_then(SampleIcon::icon);
    let mut button_info = info::buttons::button(
        cx.theme(),
        kind,
        state,
        drawn.is_some(),
        served,
        None,
        button_theme(cx),
    );
    if kind != asked {
        let unmapped = button_theme(cx)
            .is_some_and(|r| state_stroke_unmapped(&r.button.body(WidgetState::HOVER)));
        let why = if unmapped {
            "button.body(HOVER).stroke is not mapped: a rule states it for the hover state in a form gpui cannot draw (not one stroke of one colour, nor none)"
        } else {
            "the installed theme having no rule that states a hovered button's stroke, button.body(HOVER).stroke.color, or no value gpui can take at a home geometry::button reads"
        };
        let built_as = format!(
            "{} asked for, built as {}: variants::bordered_button gives no variant, {why} (native-theme-gpui/mapping/variants.rs, bordered_button)",
            asked.name(),
            kind.name()
        );
        match button_info
            .instance
            .iter_mut()
            .find(|n| n.what == "variant")
        {
            Some(note) => note.text = format!("{built_as}. {}", note.text),
            None => button_info = button_info.instance("variant", built_as),
        }
    }
    if let Some(icon) = &icon {
        button_info = match state {
            ButtonState::Loading if served => button_info.instance(
                "icon",
                icon.note("the Button shows its Spinner and its label"),
            ),
            ButtonState::Loading => {
                button_info.instance("spinner icon", spinner_note(icon, default))
            }
            ButtonState::Idle | ButtonState::Disabled => {
                button_info.instance("icon", icon.note("the Button shows its label alone"))
            }
        };
    } else if let Some(spinner) = spinner
        .as_ref()
        .filter(|_| state == ButtonState::Loading && !served)
    {
        button_info = button_info.instance("spinner icon", spinner_note(spinner, default));
    }
    let button = native_info(
        kind.apply(Button::new(id), cx),
        cx,
        native_theme_gpui::geometry::button,
        "button",
        &mut button_info,
    );
    let button = kind.at_rest(button, cx, &mut button_info);
    // The platform's disabled pair, which upstream's disabled style replays
    // the caller's refinement over (button/button.rs:932-940); a Button that
    // is not disabled must not take it, since it lands at rest too (:851).
    let theme = button_theme(cx);
    let disabled_pair = theme
        .filter(|_| state == ButtonState::Disabled)
        .and_then(|r| native_theme_gpui::geometry::button_disabled(r).ok());
    if disabled_pair.is_some() {
        button_info = button_info.geometry("button_disabled");
    }
    // A disabled Default Button, the variant upstream draws an edge round
    // (button/button.rs, `RenderOnce for Button`: `border_l_1` and its
    // siblings), under a native theme: its fill and its fade go on a surface
    // under it that draws its edge too (`faded_surface`), and the rest of the
    // pair on the Button, which is left without a fill or an edge colour.
    let surface = match (&disabled_pair, theme) {
        (Some(pair), Some(r)) if kind == ButtonKind::Default => {
            SurfaceLine::of(&r.button.body(WidgetState::NONE)).map(|line| (pair.clone(), line))
        }
        _ => None,
    };
    let on_button = match &surface {
        Some((pair, _)) => {
            let mut rest = pair.clone();
            rest.background = None;
            rest.opacity = None;
            Some(rest)
        }
        None => disabled_pair,
    };
    if let Some((_, line)) = &surface {
        button_info = button_info.config("surface", line.disabled_button_note());
    }
    let (on_click, button_info) = PushedTool::noted(pushed, button_info);
    let button = labelled(ui, cx, refined(button, on_button.as_ref()), id, label)
        .when_some(on_click, |button, on_click| button.on_click(on_click))
        .when_some(drawn, |button, icon| match state {
            ButtonState::Loading if served => button.icon(icon),
            ButtonState::Loading => button.loading_icon(icon.clone()).icon(icon),
            ButtonState::Idle | ButtonState::Disabled => button.icon(icon),
        })
        .when_some(spun, |button, spun| button.loading_icon(spun))
        .disabled(state == ButtonState::Disabled)
        .loading(state == ButtonState::Loading);
    let none = cx.theme().transparent;
    let button = match surface {
        Some(_) => button.bg(none).border_color(none),
        None => button,
    };
    // `InfoExt::info` by path: `ButtonVariants::info` picks the Info variant.
    let button = InfoExt::info(button, ui, id, button_info).debug_selector(move || id.into());
    match surface {
        Some((fill, border)) => faded_surface(&border, &fill, button)
            .flex_none()
            .id(SharedString::from(format!("{id}-surface"))),
        None => button,
    }
}

/// The theme-drawn `button` reporting itself as `id`, under the installed
/// 0.8.0 theme `r`, drawn as `drawn_as` says: its info
/// `info::buttons::native_button`'s, given `notes`; where the theme leaves
/// a home its look needs without a value gpui can take, the widget draws
/// gpui-component's own in its place (`widgets::ButtonLook::of`), which its
/// info names. Its label, where an element of the list, is recorded as one.
#[cfg(feature = "widgets")]
pub(crate) fn theme_drawn_button(
    ui: &Entity<InfoRegistry>,
    r: &native_theme::ResolvedTheme,
    id: &'static str,
    button: widgets::Button,
    drawn_as: info::buttons::NativeButton,
    notes: impl FnOnce(WidgetInfo) -> WidgetInfo,
) -> Stateful<Div> {
    let button_info = theme_drawn_button_info(r, drawn_as);
    button
        .when_some(elements::button_observer(ui, id, id), |button, observer| {
            button.on_part_bounds(observer)
        })
        .info(ui, id, notes(button_info))
        .debug_selector(move || id.into())
}

/// The info of a theme-drawn Button under `r`, drawn as `drawn_as` says:
/// `info::buttons::native_button`'s, or where the theme leaves a home its
/// look needs without a value gpui can take, gpui-component's own in its
/// place, named.
#[cfg(feature = "widgets")]
fn theme_drawn_button_info(
    r: &native_theme::ResolvedTheme,
    drawn_as: info::buttons::NativeButton,
) -> WidgetInfo {
    match widgets::ButtonLook::of(r, drawn_as.query, drawn_as.toolbar) {
        Ok(look) => info::buttons::native_button(r, drawn_as, &look),
        Err(unmapped) => {
            let info = info::inputs::drawn_by_upstream(
                WidgetInfo::new("Button"),
                "Button",
                unmapped.home(),
            );
            if drawn_as.toolbar {
                info.variant("Ghost").config(
                    "variant",
                    "Ghost: a toolbar's button falls back on gpui-component's ghost button (native-theme-gpui/widgets/button.rs, Button::fallback)",
                )
            } else {
                info
            }
        }
    }
}

/// A Default Button at `size`, left without `geometry::button`: this row
/// shows upstream's own size scale, which the refinement would overrule
/// (button/button.rs:774-789, then :851).
pub(crate) fn sized_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    size: Size,
) -> Stateful<Div> {
    let button = Button::new(id).label(label).with_size(size);
    InfoExt::info(
        button,
        ui,
        id,
        info::buttons::button(
            cx.theme(),
            ButtonKind::Default,
            ButtonState::Idle,
            false,
            false,
            Some(size),
            None,
        ),
    )
}

/// A `ButtonGroup` of Default Buttons reading `labels`, without
/// `geometry::button`: the group joins its Buttons' corners and edges itself
/// (button/button_group.rs:187-234), which a refinement's radius would undo.
pub(crate) fn button_group(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    labels: &[&'static str],
) -> Stateful<Div> {
    let group = ButtonGroup::new(id).children(
        labels
            .iter()
            .map(|&label| labelled(ui, cx, Button::new(label), label, label)),
    );
    InfoExt::info(group, ui, id, info::buttons::button_group(cx.theme()))
}

/// A `DropdownButton` whose Button, of `kind`, reads `label`, opening
/// `menu`. Neither half takes `geometry::button`: the DropdownButton joins
/// their corners itself (button/dropdown_button.rs:187-224).
pub(crate) fn dropdown_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    kind: ButtonKind,
    menu: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> Stateful<Div> {
    let dropdown = DropdownButton::new(id)
        .button(labelled(
            ui,
            cx,
            kind.apply(Button::new("button"), cx),
            "button",
            label,
        ))
        .dropdown_menu(menu);
    InfoExt::info(
        dropdown,
        ui,
        id,
        info::buttons::dropdown_button(cx.theme(), kind),
    )
}

/// A `Toggle` showing `icon`, of the chosen icon theme, `checked` or not,
/// named by its tooltip, `icon_name`; a click hands `on_click` the state it
/// asks for. Where the icon theme has no such icon the Toggle shows
/// `icon_name` as its label instead. It is refined by `geometry::toggle`, a
/// checked one by `geometry::toggle_checked` after it. `id` is its info's id
/// and its debug selector.
pub(crate) fn toggle(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    icon: &SampleIcon,
    icon_name: &'static str,
    checked: bool,
    on_click: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    // `Toggle::icon` takes an `Icon` alone (button/toggle.rs).
    let icon = &icon.svg_only();
    let mut toggle_info = info::buttons::toggle(
        cx.theme(),
        icon.shown(),
        icon.note("the Toggle shows the icon's name as its label instead"),
        icon_name,
        checked,
        resolved(cx),
    );
    let toggle = match icon.icon() {
        Some(drawn) => Toggle::new(id).icon(drawn).tooltip(icon_name),
        None => Toggle::new(id).label(icon_name),
    };
    let style = info::native_value(
        cx,
        native_theme_gpui::geometry::toggle,
        "toggle",
        &mut toggle_info,
    );
    if style.is_some() {
        toggle_info = info::buttons::styled_toggle(toggle_info);
    }
    let on = if checked {
        info::native_value(
            cx,
            |r| native_theme_gpui::geometry::toggle_checked(r, false),
            "toggle_checked",
            &mut toggle_info,
        )
    } else {
        None
    };
    refined(refined(toggle, style.as_ref()), on.as_ref())
        .checked(checked)
        .on_click(on_click)
        .info(ui, id, toggle_info)
        .debug_selector(move || id.into())
}

/// A `ToggleGroup` of unchecked Toggles reading `labels`, each refined by
/// `geometry::toggle`.
pub(crate) fn toggle_group(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    labels: &[&'static str],
) -> Stateful<Div> {
    let mut group_info = info::buttons::toggle_group(cx.theme());
    // The group's info takes the builder's line, each Toggle its refinement.
    let style = info::native_value(
        cx,
        native_theme_gpui::geometry::toggle,
        "toggle",
        &mut group_info,
    );
    if style.is_some() {
        group_info = info::buttons::styled_toggle(group_info);
    }
    ToggleGroup::new(id)
        .children(
            labels
                .iter()
                .map(|&label| refined(Toggle::new(label).label(label), style.as_ref())),
        )
        .info(ui, id, group_info)
        .debug_selector(move || id.into())
}

/// A segmented `ToggleGroup` of outlined Toggles reading `labels`, each
/// refined by `geometry::toggle`, at most one checked: the one at `checked`,
/// by `geometry::toggle_segment_checked` after it; the last is disabled. A
/// click hands `on_click` the checks it asks for.
pub(crate) fn segmented_toggle_group(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    labels: &[&'static str],
    checked: Option<usize>,
    on_click: impl Fn(&Vec<bool>, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let mut group_info =
        info::buttons::segmented_toggle_group(cx.theme(), labels, checked, resolved(cx));
    let style = info::native_value(
        cx,
        native_theme_gpui::geometry::toggle,
        "toggle",
        &mut group_info,
    );
    if style.is_some() {
        group_info = info::buttons::styled_toggle(group_info);
    }
    let last = labels.len().saturating_sub(1);
    let on = checked.and_then(|ix| {
        let state = if ix == last {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let at = native_theme::StyleQuery::new(state)
            .position(native_theme_gpui::segment_position(ix, labels.len()));
        info::native_value(
            cx,
            |r| native_theme_gpui::geometry::toggle_segment_checked(r, at),
            "toggle_segment_checked",
            &mut group_info,
        )
    });
    ToggleGroup::new(id)
        .outline()
        .segmented()
        .single()
        .children(labels.iter().enumerate().map(|(ix, &label)| {
            let toggle = refined(Toggle::new(label).label(label), style.as_ref());
            let on = on.as_ref().filter(|_| Some(ix) == checked);
            refined(toggle, on)
                .checked(Some(ix) == checked)
                .disabled(ix == last)
        }))
        .on_click(on_click)
        .info(ui, id, group_info)
        .debug_selector(move || id.into())
}

/// A `Clipboard` copying `value`, reading `label` beside its icon where one
/// is given.
pub(crate) fn clipboard(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    value: &'static str,
    label: Option<&'static str>,
) -> Stateful<Div> {
    Clipboard::new(id)
        .value(value)
        .when_some(label, Clipboard::label)
        .info(ui, id, info::buttons::clipboard(cx.theme(), value, label))
}

// ---------------------------------------------------------------------------
// The Inputs page
// ---------------------------------------------------------------------------

/// Which refinement a single-line `Input` of the Inputs page takes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum InputField {
    /// `geometry::input`, the whole refinement.
    Refined,
    /// `geometry::input_height` alone: the height rule `geometry::input`
    /// applies, and nothing else of it.
    HeightOnly,
}

/// A single-line `Input` over `state`, `width` wide, taking the refinement
/// `field` names; `disabled` or not.
pub(crate) fn text_input(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<InputState>,
    field: InputField,
    disabled: bool,
    width: Pixels,
) -> Stateful<Div> {
    text_field(
        ui,
        cx,
        id,
        state,
        field,
        disabled,
        width.into(),
        FieldSample::Plain,
    )
}

/// What a [`text_field`] shows beyond the plain field.
#[derive(Clone, Copy)]
enum FieldSample<'a> {
    /// The field alone.
    Plain,
    /// The state's inline tokens, drawn as `InputToken` chips.
    Token,
    /// The rows of the list, offered in a popup under the field
    /// (`Input::list`).
    List(&'a Entity<ListState<SuggestionListDelegate>>),
    /// The state's spell checking, reported in the info.
    Spelling,
}

/// The chip an input draws for a token, outside an input
/// (`InputToken::label`): `label`, selected.
pub(crate) fn token_label(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
) -> Stateful<Div> {
    let token = InputToken::label(label).selected(true);
    let (token, native) = match geometry(cx, native_theme_gpui::geometry::input_token_selected) {
        Some(Ok(style)) => (token.refine_style(&style), resolved(cx)),
        _ => (token, None),
    };
    token
        .info(ui, id, info::inputs::token_label(cx.theme(), native, label))
        .debug_selector(move || id.into())
}

/// The Inputs page's `Input` holding an inline token (GPUI Kit 0.7 spec §8.3):
/// [`text_input`]'s field, refined whole and enabled, drawing its state's
/// inline tokens as upstream's `InputToken` chips.
pub(crate) fn token_input(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<InputState>,
    width: Pixels,
) -> Stateful<Div> {
    text_field(
        ui,
        cx,
        id,
        state,
        InputField::Refined,
        false,
        width.into(),
        FieldSample::Token,
    )
}

/// The Inputs page's `Input` with a suggestion list (`Input::list`):
/// [`text_input`]'s field, refined whole and enabled, offering `list`'s rows
/// in a popup under it while it has focus.
pub(crate) fn list_input(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<InputState>,
    list: &Entity<ListState<SuggestionListDelegate>>,
    width: Pixels,
) -> Stateful<Div> {
    text_field(
        ui,
        cx,
        id,
        state,
        InputField::Refined,
        false,
        width.into(),
        FieldSample::List(list),
    )
}

/// The Inputs page's spell-checked `Input`: [`text_input`]'s field, refined
/// whole and enabled, over a state checked by [`SampleSpellChecker`], which
/// underlines the words it does not know.
pub(crate) fn spelling_input(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<InputState>,
    width: Pixels,
) -> Stateful<Div> {
    text_field(
        ui,
        cx,
        id,
        state,
        InputField::Refined,
        false,
        width.into(),
        FieldSample::Spelling,
    )
}

/// The suggestions of the Inputs page's Input with a list ([`list_input`]):
/// the rows of [`HIGHLIGHT_SELECT_ROWS`] that hold what is typed, ignoring
/// case, all five for an empty field, so Down opens the popup on one. The row
/// confirmed is written into `input` with `InputState::replace_all`, as
/// `Input::list` asks (gpui-component input/input.rs:393-395).
pub(crate) struct SuggestionListDelegate {
    input: Entity<InputState>,
    rows: Vec<&'static str>,
    selected: Option<usize>,
}

impl SuggestionListDelegate {
    /// The suggestions for `input`, all five rows shown.
    pub(crate) fn new(input: Entity<InputState>) -> Self {
        Self {
            input,
            rows: HIGHLIGHT_SELECT_ROWS.to_vec(),
            selected: None,
        }
    }
}

impl ListDelegate for SuggestionListDelegate {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        _window: &mut Window,
        _cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        let query = query.to_lowercase();
        self.rows = HIGHLIGHT_SELECT_ROWS
            .into_iter()
            .filter(|row| row.to_lowercase().contains(&query))
            .collect();
        Task::ready(())
    }

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.rows.len()
    }

    /// The row a `ListItem` refined by `geometry::list_item`, and the
    /// selected row lettered by `geometry::list_item_selected` after it, as
    /// `ListRow::render` builds a List's row; upstream sets its fill under
    /// the pointer and while selected (list/list_item.rs, `ListItem::render`).
    /// Where a builder errs the row keeps upstream's, and the field's info
    /// says at which home (`text_field`).
    fn render_item(
        &mut self,
        ix: IndexPath,
        _window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        let row = *self.rows.get(ix.row)?;
        let style = value(cx, native_theme_gpui::geometry::list_item).and_then(Result::ok);
        let selected_text = (self.selected == Some(ix.row))
            .then(|| value(cx, native_theme_gpui::geometry::list_item_selected))
            .flatten()
            .and_then(Result::ok);
        let item = refined(ListItem::new(ix.row), style.as_ref());
        Some(refined(item, selected_text.as_ref()).child(row))
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _window: &mut Window,
        _cx: &mut Context<ListState<Self>>,
    ) {
        self.selected = ix.map(|ix| ix.row);
    }

    fn confirm(
        &mut self,
        _secondary: bool,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        let Some(row) = self.selected.and_then(|ix| self.rows.get(ix)).copied() else {
            return;
        };
        self.input
            .update(cx, |input, cx| input.replace_all(row, window, cx));
    }
}

/// The word list of the Inputs page's spell checker ([`SampleSpellChecker`]):
/// each misspelling it marks, and the word it guesses for it.
pub(crate) const SAMPLE_MISSPELLINGS: [(&str, &str); 2] = [("teh", "the"), ("recieve", "receive")];

/// The Inputs page's `SpellChecker`: a fixed table, [`SAMPLE_MISSPELLINGS`],
/// and the words learned from it, both compared ignoring ASCII case.
#[derive(Default)]
pub(crate) struct SampleSpellChecker {
    /// The words *Learn Spelling* accepted.
    learned: RefCell<Vec<String>>,
}

impl SampleSpellChecker {
    /// The table's entry for `word`, unless `word` was learned. A learned set
    /// already borrowed, which nothing here leaves so, counts as none
    /// learned.
    fn misspelling(&self, word: &str) -> Option<&'static (&'static str, &'static str)> {
        let learned = self
            .learned
            .try_borrow()
            .is_ok_and(|learned| learned.iter().any(|w| w.eq_ignore_ascii_case(word)));
        if learned {
            return None;
        }
        SAMPLE_MISSPELLINGS
            .iter()
            .find(|(wrong, _)| wrong.eq_ignore_ascii_case(word))
    }
}

/// The byte ranges of the words of `text`, in order: each a run of
/// alphabetic characters, found by `char_indices`, so every range lies on
/// character boundaries inside `text`.
fn word_ranges(text: &str) -> Vec<Range<usize>> {
    let mut words = Vec::new();
    let mut start = None;
    for (at, ch) in text.char_indices() {
        match (ch.is_alphabetic(), start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                words.push(from..at);
                start = None;
            }
            _ => {}
        }
    }
    if let Some(from) = start {
        words.push(from..text.len());
    }
    words
}

impl SpellChecker for SampleSpellChecker {
    /// The whole words of `text` the table holds and none learned. Upstream
    /// slices the text at these ranges unchecked (gpui-base
    /// input/base/spelling.rs, `misspelling_at`), so each is one of
    /// [`word_ranges`]'.
    fn misspelled_words(&self, text: &str, _cx: &App) -> Vec<Range<usize>> {
        word_ranges(text)
            .into_iter()
            .filter(|range| {
                text.get(range.clone())
                    .is_some_and(|word| self.misspelling(word).is_some())
            })
            .collect()
    }

    fn guesses(&self, word: &str, _cx: &App) -> Vec<SharedString> {
        self.misspelling(word)
            .map(|(_, right)| SharedString::from(*right))
            .into_iter()
            .collect()
    }

    /// Adds `word` to the learned set; where the set is borrowed, which
    /// nothing here leaves so, it learns nothing.
    fn learn(&self, word: &str, _cx: &mut App) {
        if let Ok(mut learned) = self.learned.try_borrow_mut() {
            learned.push(word.to_owned());
        }
    }
}

/// The hints of the Typography page's code editor ([`SampleInlayHints`]), as
/// `(before, after, label, kind)`: each sits between the code `before` and
/// the code `after`, where the two stand together. `: Theme` follows the
/// name in `let theme`, the type `Theme::from_system()?` gives it; `r:`
/// precedes `&resolved` in `apply(&resolved, cx)`, the parameter's name in
/// `native_theme_gpui::apply`.
pub(crate) const SAMPLE_INLAY_HINTS: [(&str, &str, &str, InlayHintKind); 2] = [
    (
        "let theme",
        " = Theme::from_system()?",
        ": Theme",
        InlayHintKind::TYPE,
    ),
    ("apply(", "&resolved", "r:", InlayHintKind::PARAMETER),
];

/// The code editor's `InlayHintProvider`: a fixed list,
/// [`SAMPLE_INLAY_HINTS`], each hint at the code it belongs to in the text
/// it is given.
pub(crate) struct SampleInlayHints;

impl SampleInlayHints {
    /// The hints of [`SAMPLE_INLAY_HINTS`] whose code `text` holds, each
    /// where that code first stands; a hint whose code `text` does not hold
    /// is left out. A parameter hint is followed by a space
    /// (`padding_right`), since the argument it names starts right after it.
    pub(crate) fn hints(&self, text: &Rope) -> Vec<InlayHint> {
        let source = text.to_string();
        SAMPLE_INLAY_HINTS
            .iter()
            .filter_map(|&(before, after, label, kind)| {
                let at = source
                    .find(&format!("{before}{after}"))?
                    .checked_add(before.len())?;
                Some(InlayHint {
                    position: text.offset_to_position(at),
                    label: InlayHintLabel::String(label.to_owned()),
                    kind: Some(kind),
                    text_edits: None,
                    tooltip: None,
                    padding_left: None,
                    padding_right: (kind == InlayHintKind::PARAMETER).then_some(true),
                    data: None,
                })
            })
            .collect()
    }
}

impl InlayHintProvider for SampleInlayHints {
    /// [`SampleInlayHints::hints`] of the whole `text`, ready at once; the
    /// editor asks for the whole document (gpui-base
    /// input/editor/lsp/inlay_hints.rs, `update_inlay_hints`).
    fn inlay_hints(
        &self,
        text: &Rope,
        _range: Range<usize>,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Task<gpui::Result<Vec<InlayHint>>> {
        Task::ready(Ok(self.hints(text)))
    }
}

/// [`text_input`], `width` wide, showing what `sample` names beyond the
/// field ([`FieldSample`]).
#[allow(clippy::too_many_arguments)]
fn text_field(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<InputState>,
    field: InputField,
    disabled: bool,
    width: Length,
    sample: FieldSample<'_>,
) -> Stateful<Div> {
    let theme = resolved(cx);
    let applied = theme.is_some_and(|r| native_theme_gpui::geometry::input(r).is_ok());
    let framed = field == InputField::Refined && field_framed(cx);
    let fill = match field {
        InputField::Refined if !framed => {
            theme.map(|r| native_theme_gpui::geometry::input_fill(r, disabled))
        }
        _ => None,
    };
    let taken = match field {
        InputField::Refined => info::inputs::FieldTaken {
            builder: applied,
            fill: framed || fill.as_ref().is_some_and(Result::is_ok),
            framed,
        },
        InputField::HeightOnly => info::inputs::FieldTaken {
            builder: theme.is_some_and(|r| native_theme_gpui::geometry::input_height(r).is_ok()),
            fill: false,
            framed: false,
        },
    };
    let mut input_info = info::inputs::input(cx.theme(), field, taken);
    if disabled {
        input_info = input_info.variant("disabled");
    }
    let input = Input::new(state)
        .with_size(Size::Medium)
        .disabled(disabled)
        .w(width);
    let input = match sample {
        FieldSample::Plain => input,
        FieldSample::Token => {
            // Where the builder gives `Unmapped`, the chip is upstream's and
            // the info names the home.
            let token_style =
                info::built(cx, native_theme_gpui::geometry::input_token, "input_token");
            input_info = match resolved(cx).filter(|_| token_style.applies()) {
                Some(r) => info::inputs::with_native_token(input_info, cx.theme(), r),
                None => info::inputs::with_token(input_info, cx.theme()),
            };
            token_style.record(&mut input_info);
            input.token(|ctx, _, cx| {
                let token = InputToken::new(ctx);
                let style = if ctx.is_selected() {
                    geometry(cx, native_theme_gpui::geometry::input_token_selected)
                } else {
                    geometry(cx, native_theme_gpui::geometry::input_token)
                };
                match style {
                    Some(Ok(style)) => token.refine_style(&style),
                    _ => token,
                }
            })
        }
        FieldSample::List(list) => {
            input_info = info::inputs::with_list(input_info, cx.theme());
            // The builders the delegate's rows take
            // (`SuggestionListDelegate::render_item`), recorded here, where
            // the field's info is made.
            info::native_value(
                cx,
                native_theme_gpui::geometry::list_item,
                "list_item",
                &mut input_info,
            );
            info::native_value(
                cx,
                native_theme_gpui::geometry::list_item_selected,
                "list_item_selected",
                &mut input_info,
            );
            input.list(list)
        }
        FieldSample::Spelling => {
            input_info = info::inputs::with_spelling(input_info, cx.theme());
            input
        }
    };
    let input = match field {
        InputField::Refined => {
            let input = native_info(
                input,
                cx,
                native_theme_gpui::geometry::input,
                "input",
                &mut input_info,
            );
            #[cfg(feature = "widgets")]
            if let (true, Some(r)) = (framed, theme) {
                input_info = info::inputs::framed_field(input_info, r, disabled);
                return div()
                    .w(width)
                    .child(widgets::TextField::input(state, input).disabled(disabled))
                    .info(ui, id, input_info)
                    .debug_selector(move || id.into());
            }
            match &fill {
                Some(Err(unstated)) => {
                    input_info = input_info.unmapped("input_fill", *unstated);
                }
                Some(Ok(_)) => {
                    input_info = input_info
                        .geometry("input_fill")
                        .config("surface", NO_INPUT_SURFACE);
                }
                None => {}
            }
            // The platform's fill for the state the field is built in,
            // after upstream's (input/input.rs:981, then :992), on the
            // field itself where the connector's field does not frame it.
            refined(input, fill.and_then(Result::ok).as_ref())
        }
        // Through the caller's style, which Input applies after its own
        // height and line height (input/input.rs:969-973, then :992).
        InputField::HeightOnly => native_info(
            input,
            cx,
            native_theme_gpui::geometry::input_height,
            "input_height",
            &mut input_info,
        ),
    };
    input
        .info(ui, id, input_info)
        .debug_selector(move || id.into())
}

/// The "surface" line of a refined field `widgets::TextField` does not
/// frame, though `geometry::input_fill` applies.
const NO_INPUT_SURFACE: &str = "none: native_theme_gpui::widgets::TextField frames the field only with the widgets feature, where geometry::input applies and input.field states its fill, its stroke and its corners in a form gpui can take; the field takes geometry::input_fill's refinement over upstream's fill, after it (input/input.rs, Input::render), and enabled keeps upstream's edge colour, disabled taking the one the refinement carries";

/// The "surface" line of a text area `widgets::TextField::area` does not
/// frame under an installed 0.8.0 theme.
const NO_TEXT_AREA_SURFACE: &str = "none: native_theme_gpui::widgets::TextField::area frames the text area only with the widgets feature, where geometry::text_area_xsmall applies and text_area.field states its fill, its stroke and its corners in a form gpui can take; the text area keeps upstream's fill and edge colour";

/// A field `widgets::TextField` draws: a single-line one, a number field
/// included, or a text area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FramedField {
    Line,
    Area,
}

/// Whether `widgets::TextField` frames `field` under `r`: its geometry
/// builder applies (`geometry::input`, `geometry::text_area_xsmall`), and
/// the field's own predicate holds (`widgets::TextField::frames`).
#[cfg(feature = "widgets")]
pub(crate) fn framed(r: &native_theme::ResolvedTheme, field: FramedField) -> bool {
    match field {
        FramedField::Line => {
            native_theme_gpui::geometry::input(r).is_ok() && widgets::TextField::frames(r, false)
        }
        FramedField::Area => {
            native_theme_gpui::geometry::text_area_xsmall(r).is_ok()
                && widgets::TextField::frames(r, true)
        }
    }
}

/// Without the `widgets` feature no field is framed by the connector.
#[cfg(not(feature = "widgets"))]
pub(crate) fn framed(_: &native_theme::ResolvedTheme, _: FramedField) -> bool {
    false
}

/// Whether the installed 0.8.0 theme's single-line fields are framed
/// ([`framed`]).
fn field_framed(cx: &App) -> bool {
    resolved(cx).is_some_and(|r| framed(r, FramedField::Line))
}

/// The installed 0.8.0 theme where `native_theme_gpui::geometry::button` applies to it:
/// one that states every value the builder reads. What a Button's info is
/// given as the theme that refines it; under any other theme the Button
/// keeps upstream's geometry (0.8.0 spec §10, rule 0).
fn button_theme(cx: &App) -> Option<&native_theme::ResolvedTheme> {
    resolved(cx).filter(|r| native_theme_gpui::geometry::button(r).is_ok())
}

/// The line [`faded_surface`] draws round a disabled control: the control's
/// edge width, corner radius and edge colour.
#[derive(Debug)]
pub(crate) struct SurfaceLine {
    pub(crate) width: f32,
    pub(crate) radius: f32,
    /// `None` where the stroke is stated as none, 0 wide.
    pub(crate) colour: Option<Hsla>,
}

impl SurfaceLine {
    /// The "surface" line of a disabled Default Button's info whose surface
    /// is drawn round by this line, `button.body(NONE)`'s: its fill inside
    /// the line where one is drawn, and with no line where the stroke is
    /// none or 0 wide.
    pub(crate) fn disabled_button_note(&self) -> &'static str {
        if self.colour.is_some() && self.width > 0.0 {
            "geometry::button_disabled's fill inside button.body(NONE).stroke.color's line, drawn by the showcase under the Button, which it leaves without a fill or an edge of its own, the whole faded by button.disabled_opacity: gpui fades each quad on its own (gpui window.rs, paint_quad) and draws a quad's border over its own fill (gpui_renderer_wgpu shaders.wgsl, fs_quad), so a fill under the line would show through the faded line"
        } else {
            "geometry::button_disabled's fill with no line round it, button.body(NONE).stroke being none or 0 wide, drawn by the showcase under the Button, which it leaves without a fill or an edge of its own, the whole faded by button.disabled_opacity (gpui window.rs, paint_quad)"
        }
    }

    /// The line of a part of the 0.8.0 model, where the theme states its
    /// stroke as one width and colour, or as none, which is no line, 0 wide
    /// and of no colour (0.8.0 spec §10, rule 2), and its corners as one radius.
    pub(crate) fn of(part: &native_theme::PartStyle) -> Option<Self> {
        Some(Self {
            width: info::stroke_width_of(part)?,
            radius: info::radius_of(part)?,
            colour: info::stroke_color_of(part),
        })
    }
}

/// A disabled control over its surface: the fill `fill` gives (a disabled
/// Button's `geometry::button_disabled`) inside `border`'s line, the line in
/// `border.colour`, and the whole faded by `fill`'s opacity. The caller
/// leaves the control without a fill or an edge colour of its own, and
/// unfaded.
///
/// The fill is a box of its own inside the line, not under it: gpui fades
/// each primitive it paints on its own (gpui src/window.rs:5496-5504,
/// `paint_quad`), and a quad draws its border over its own background
/// (gpui_renderer_wgpu src/shaders.wgsl:905, `fs_quad`), so a faded control whose
/// fill lay under its line would show the fill through the faded line,
/// where a platform fades the control as one.
fn faded_surface(
    border: &SurfaceLine,
    fill: &gpui::StyleRefinement,
    field: impl IntoElement,
) -> Div {
    let line = border.width.max(0.0);
    let radius = border.radius.max(0.0);
    let inner = div()
        .absolute()
        .top(px(line))
        .left(px(line))
        .right(px(line))
        .bottom(px(line))
        .rounded(px((radius - line).max(0.0)));
    let inner = match fill.background.clone() {
        Some(background) => inner.bg(background),
        None => inner,
    };
    div()
        .relative()
        .when_some(fill.opacity, |surface, fade| surface.opacity(fade))
        .child(inner)
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(px(radius))
                .border(px(line))
                .when_some(border.colour, |edge, colour| edge.border_color(colour)),
        )
        .child(field)
}

/// A `Textarea` over `state`, `width` by `height`, refined by
/// `geometry::text_area_xsmall` or `geometry::text_area`
/// ([`framed_textarea`]): it renders as an `Input` (input/textarea.rs:221),
/// padded by the sides `text_area.field(NONE)` states, the multi-line
/// field's own (docs/platform-facts.md §2.29); its `height` goes on after
/// the builder ([`framed_textarea`]).
pub(crate) fn textarea(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<TextareaState>,
    width: Pixels,
    height: Pixels,
) -> Stateful<Div> {
    let info = info::inputs::textarea(cx.theme(), text_area_taken(cx));
    framed_textarea(ui, cx, id, state, width, Some(height), info)
}

/// A `Textarea` over `state`, `width` wide and as tall as the rows `state`
/// was built to show, refined as [`textarea`]
/// refines its own; the refinement sets no height, and the rows the state
/// holds size it (gpui-base input/base/state.rs,
/// `InputBaseState::auto_grow`).
pub(crate) fn rows_textarea(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<TextareaState>,
    width: Pixels,
) -> Stateful<Div> {
    let info = info::inputs::rows_textarea(cx.theme(), text_area_taken(cx));
    framed_textarea(ui, cx, id, state, width, None, info)
}

/// What a text area takes of the installed 0.8.0 theme: `geometry::text_area`
/// where it applies (`geometry::text_area_xsmall` applies where it does),
/// and the frame `widgets::TextField::area` draws where it frames the field
/// ([`framed`]), whose fill is the one it takes.
fn text_area_taken(cx: &App) -> info::inputs::FieldTaken {
    let framed = resolved(cx).is_some_and(|r| framed(r, FramedField::Area));
    info::inputs::FieldTaken {
        builder: resolved(cx).is_some_and(|r| native_theme_gpui::geometry::text_area(r).is_ok()),
        fill: framed,
        framed,
    }
}

/// A `Textarea` over `state`, `width` wide and `height` tall, or as tall as
/// its rows where `height` is `None`, reporting `textarea_info`. Under a
/// 0.8.0 theme whose text area `widgets::TextField::area` frames
/// ([`framed`]) it is drawn by it, sized `Size::XSmall` and refined by
/// `geometry::text_area_xsmall`; elsewhere it keeps upstream's default
/// size, refined by `geometry::text_area`.
fn framed_textarea(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<TextareaState>,
    width: Pixels,
    height: Option<Pixels>,
    mut textarea_info: WidgetInfo,
) -> Stateful<Div> {
    let framed = resolved(cx).filter(|r| framed(r, FramedField::Area));
    // `widgets::TextField::area` sizes its Textarea XSmall, whose editor
    // padding `geometry::text_area_xsmall` counts from; an unframed one
    // keeps upstream's default Size::Medium, `geometry::text_area`'s.
    let mut textarea = if framed.is_some() {
        native_info(
            Textarea::new(state).with_size(Size::XSmall).w(width),
            cx,
            native_theme_gpui::geometry::text_area_xsmall,
            "text_area_xsmall",
            &mut textarea_info,
        )
    } else {
        native_info(
            Textarea::new(state).w(width),
            cx,
            native_theme_gpui::geometry::text_area,
            "text_area",
            &mut textarea_info,
        )
    };
    if let (None, Some(r)) = (framed, resolved(cx)) {
        textarea_info = textarea_info
            .config("surface", NO_TEXT_AREA_SURFACE)
            .fill_read(
                "surface",
                &native_theme_gpui::fill_of(
                    &r.text_area.field(WidgetState::NONE),
                    "text_area.field(NONE).fill",
                ),
            );
    }
    match height {
        Some(height) => textarea = Styled::h(textarea, height),
        None => {
            let style = Styled::style(&mut textarea);
            style.size.height = None;
            style.min_size.height = None;
        }
    }
    #[cfg(feature = "widgets")]
    if let Some(r) = framed {
        textarea_info = info::inputs::framed_area(textarea_info, r);
        return div()
            .w(width)
            .child(widgets::TextField::area(state, textarea))
            .info(ui, id, textarea_info)
            .debug_selector(move || id.into());
    }
    textarea
        .info(ui, id, textarea_info)
        .debug_selector(move || id.into())
}

/// The states of the three `InputGroup`s, and the icons of the chosen icon
/// theme the first two show.
pub(crate) struct InputGroupStates<'a> {
    /// The field behind the Search icon.
    pub search: &'a Entity<InputState>,
    /// The field the Copy button copies.
    pub copy: &'a Entity<InputState>,
    /// The textarea above the note.
    pub notes: &'a Entity<TextareaState>,
    /// The icon before the first field.
    pub search_icon: SampleIcon,
    /// The Copy button's icon.
    pub copy_icon: SampleIcon,
}

/// Three `InputGroup`s, `width` wide, one above the other `gap` apart (the
/// page's `layout.widget_gap`, none where it is unstated): a field behind a
/// Search icon, a field with a Copy button after it, which puts the field's
/// text on the clipboard and says so in a notification, and a textarea with
/// a note under it. Where the chosen icon theme has no Search icon the first
/// field's addon is empty, and where it has no Copy icon the button shows
/// its label alone. They report as one; `id` is their info's id and debug
/// selector.
pub(crate) fn input_groups(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    states: InputGroupStates<'_>,
    width: Pixels,
    gap: Option<Pixels>,
) -> Stateful<Div> {
    // `Button::icon` takes an `Icon` (`ButtonIcon`) alone (button/button.rs).
    let copy_icon = states.copy_icon.svg_only();
    let mut groups_info = info::inputs::input_groups(cx.theme(), resolved(cx))
        .instance(
            "search icon",
            states.search_icon.note("the first field's addon is empty"),
        )
        .instance(
            "copy icon",
            copy_icon.note("the Copy button shows its label alone"),
        );
    // One refinement, recorded once, for both single-line groups; the
    // textarea group keeps upstream's frame but for its fill. Without its
    // padding: the frame is not the Input, which sits inside it and keeps
    // its own padding (input/group.rs, render_control), so the frame padded
    // as well would inset the field twice.
    let mut frame = native_info(
        StyleRefinement::default(),
        cx,
        native_theme_gpui::geometry::input,
        "input",
        &mut groups_info,
    );
    frame.padding = StyleRefinement::default().padding;
    // The field's own fill: upstream's group has none in a light theme
    // (input/group.rs, `GroupAppearance::new`), so that one whose theme draws
    // its fields by their fill, with a line 0 wide (adwaita), showed no frame.
    let fill = resolved(cx).and_then(|r| {
        native_theme_gpui::fill_of(&r.input.field(WidgetState::NONE), "input.field(NONE).fill")
            .ok()
            .flatten()
    });
    let frame = match fill {
        Some(fill) => frame.bg(fill),
        None => frame,
    };
    // `InputGroupButton::new` is a ghost button that upstream repaints,
    // inside a group, with a hover of `theme.muted` (`input/group.rs:573-630`):
    // a grey that under Breeze is barely distinguishable from the field,
    // while every button around it hovers blue. A custom variant makes
    // upstream skip that repaint: the 0.8.0 flat button's, edged in its
    // hovered outline where the theme states one, around the padding the
    // group gives the button, since the theme states none for it.
    let copy = native_info(
        InputGroupButton::new("input-group-copy"),
        cx,
        native_theme_gpui::geometry::input_group_button,
        "input_group_button",
        &mut groups_info,
    );
    let copy = native_info(
        copy,
        cx,
        native_theme_gpui::geometry::ghost_button_rest_own_padding,
        "ghost_button_rest_own_padding",
        &mut groups_info,
    )
    .custom(ghost_variant(cx))
    .when_some(copy_icon.icon(), |button, icon| button.icon(icon))
    .label("Copy")
    .tooltip("Copy the field to the clipboard")
    .on_click({
        let copied = states.copy.clone();
        move |_, window, cx| {
            let value = copied.read(cx).value();
            cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
            show_message(Severity::Success, "Copied", value, window, cx);
        }
    });
    // Upstream fills a group in a dark theme alone, with its border's colour
    // at 0.3 (input/group.rs, GroupAppearance::new).
    let textarea_fill =
        resolved(cx).and_then(|r| drawn_fill(&r.text_area.field(WidgetState::NONE)));
    if textarea_fill.is_some() {
        groups_info = groups_info.config("textarea group's fill", "text_area.field(NONE).fill");
    }
    with_gap(v_flex(), gap)
        .w(width)
        .child(
            InputGroup::new("input-group-inline")
                .input(Input::new(states.search))
                .addon(
                    InputGroupAddon::new("input-group-inline-addon")
                        .children(states.search_icon.glyph()),
                )
                .refine_style(&frame),
        )
        .child(
            InputGroup::new("input-group-trailing")
                .input(Input::new(states.copy))
                .addon(
                    InputGroupAddon::new("input-group-trailing-addon")
                        .align(InputGroupAddonAlignment::InlineEnd)
                        .child(probe(INPUTS_GROUP_COPY, copy)),
                )
                .refine_style(&frame),
        )
        .child(
            InputGroup::new("input-group-textarea")
                .input(InputGroupTextarea::new(states.notes))
                .addon(
                    InputGroupAddon::new("input-group-textarea-addon")
                        .align(InputGroupAddonAlignment::BlockEnd)
                        .child(InputGroupText::new().child("Markdown supported")),
                )
                .when_some(textarea_fill, |group, fill| group.bg(fill)),
        )
        .info(ui, id, groups_info)
        .debug_selector(move || id.into())
}

/// A number field's two states: gpui-component's, drawn where the theme
/// cannot be, and the connector's `NumberFieldState`, drawn where it can.
pub(crate) struct NumberStates<'a> {
    pub(crate) input: &'a Entity<InputState>,
    #[cfg(feature = "widgets")]
    pub(crate) spin: &'a Entity<widgets::NumberFieldState>,
}

/// Whether a number field is drawn by the connector's
/// `widgets::TextField::number_field` ([`number_input`]).
#[cfg(feature = "widgets")]
pub(crate) fn number_field_drawn(cx: &App) -> bool {
    field_framed(cx)
}

/// A number field over `states`, `width` wide, which a screen reader names
/// `label`: it draws no text of its own to be named by. `bounded`: the
/// field opens at its range's least number, so its decrement is drawn
/// disabled.
///
/// Under a 0.8.0 theme whose single-line field `widgets::TextField` frames
/// ([`framed`]), `widgets::TextField::number_field` over the
/// `NumberFieldState`: KDE's spin box, framed, lettered and ringed as a
/// text field, its own step arrows stacked at the trailing end, as the
/// desktops' spin boxes lay them out (Qt's QSpinBox, GTK's GtkSpinButton),
/// lettered with `marks.arrow` in `input.step_arrow`'s colours, typed text,
/// keys, a held arrow and the wheel taken as Qt's spin box takes them.
/// Otherwise upstream's `NumberInput` over the `InputState`, which draws
/// its own Minus and Plus and disables a step button at a bound
/// (gpui-base's `NumberInput`, `is_number_step_at_bound`).
pub(crate) fn number_input(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    states: NumberStates<'_>,
    width: Pixels,
    bounded: bool,
) -> Stateful<Div> {
    let state = states.input;
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx).filter(|r| framed(r, FramedField::Line)) {
        let number_info = info::inputs::framed_number(r, bounded).geometry("input");
        return div()
            .w(width)
            .child(widgets::TextField::number_field(states.spin).accessibility_label(label))
            .info(ui, id, number_info)
            .debug_selector(move || id.into());
    }
    let unstated = resolved(cx).and_then(|r| {
        native_theme_gpui::geometry::input(r)
            .err()
            .map(|unstated| unstated.home())
    });
    let number_info = info::inputs::number_input(cx.theme(), unstated, bounded);
    NumberInput::new(state)
        .accessibility_label(label)
        .placeholder("Enter a number")
        .with_size(Size::Medium)
        .w(width)
        .info(ui, id, number_info)
        .debug_selector(move || id.into())
}

/// A `Checkbox` reading `label`, `checked` or not, refined by
/// `geometry::checkbox`. A disabled one takes no `on_click`.
pub(crate) fn checkbox(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    checked: bool,
    on_click: Option<impl Fn(&bool, &mut Window, &mut App) + 'static>,
) -> Stateful<Div> {
    let disabled = on_click.is_none();
    // Under a native theme, the connector's theme-drawn checkbox: every part
    // gpui-component draws from literals of its own is the theme's there.
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        let checkbox_info = info::inputs::native_checkbox(r, label, checked, disabled);
        return widgets::Checkbox::new(id)
            .label(label)
            .checked(checked)
            .disabled(disabled)
            .when_some(on_click, |checkbox, on_click| checkbox.on_change(on_click))
            .when_some(elements::part_observer(ui, id), |checkbox, observer| {
                checkbox.on_part_bounds(observer)
            })
            .info(ui, id, checkbox_info)
            .debug_selector(move || id.into());
    }
    let mut checkbox_info = info::inputs::checkbox(cx.theme(), label, checked, disabled);
    let checkbox = native_info(
        Checkbox::new(id),
        cx,
        native_theme_gpui::geometry::checkbox,
        "checkbox",
        &mut checkbox_info,
    )
    .label(label)
    .checked(checked)
    .disabled(disabled)
    .when_some(on_click, |checkbox, on_click| checkbox.on_click(on_click));
    checkbox
        .info(ui, id, checkbox_info)
        .debug_selector(move || id.into())
}

/// The theme [`mixed_checkbox`] draws a theme-drawn box from: the installed
/// native theme's, with the `widgets` feature. `None` where it draws
/// gpui-component's own in its place.
#[cfg(feature = "widgets")]
pub(crate) fn theme_checkbox(cx: &App) -> Option<&native_theme::ResolvedTheme> {
    resolved(cx)
}

/// The theme [`mixed_checkbox`] draws a theme-drawn box from: none without
/// the `widgets` feature, where it draws gpui-component's own.
#[cfg(not(feature = "widgets"))]
pub(crate) fn theme_checkbox(_: &App) -> Option<&native_theme::ResolvedTheme> {
    None
}

/// The Inputs page's label of its theme-drawn mixed checkbox: theme-drawn
/// where [`theme_checkbox`] gives a theme whose look the widget draws, a
/// mixed box's look, the window's colour and the label font being stated
/// (`info::inputs::mixed_checkbox_drawn`), else gpui-component's own, which
/// the widget draws in its place.
pub(crate) fn mixed_checkbox_label(cx: &App) -> &'static str {
    #[cfg(feature = "widgets")]
    let drawn =
        theme_checkbox(cx).is_some_and(|r| info::inputs::mixed_checkbox_drawn(r, false).is_ok());
    #[cfg(not(feature = "widgets"))]
    let drawn = theme_checkbox(cx).is_some();
    mixed_label(drawn)
}

/// The label [`mixed_checkbox_label`] gives: theme-drawn where the widget
/// draws the theme's look (`drawn`), else gpui-component's own.
pub(crate) fn mixed_label(drawn: bool) -> &'static str {
    if drawn {
        "Mixed, theme-drawn"
    } else {
        "Mixed, gpui-component's"
    }
}

/// A `Checkbox` reading `label` in the mixed state, `indeterminate(true)`,
/// with no handler: gpui-component's own, refined by `geometry::checkbox`,
/// or where `theme_drawn` and [`theme_checkbox`] gives a theme, the
/// connector's theme-drawn `widgets::Checkbox`.
pub(crate) fn mixed_checkbox(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    theme_drawn: bool,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let Some(r) = theme_checkbox(cx).filter(|_| theme_drawn) {
        let checkbox_info = info::inputs::native_mixed_checkbox(r, label);
        return widgets::Checkbox::new(id)
            .label(label)
            .indeterminate(true)
            .when_some(elements::part_observer(ui, id), |checkbox, observer| {
                checkbox.on_part_bounds(observer)
            })
            .info(ui, id, checkbox_info)
            .debug_selector(move || id.into());
    }
    #[cfg(not(feature = "widgets"))]
    let _ = theme_drawn;
    let mut checkbox_info = info::inputs::mixed_checkbox(cx.theme(), label);
    native_info(
        Checkbox::new(id),
        cx,
        native_theme_gpui::geometry::checkbox,
        "checkbox",
        &mut checkbox_info,
    )
    .label(label)
    .indeterminate(true)
    .info(ui, id, checkbox_info)
    .debug_selector(move || id.into())
}

/// The space between the radios of a horizontal group, which the model does
/// not state: gpui-component's own `RadioGroup`'s, `gap_3` (radio.rs,
/// `RenderOnce for RadioGroup`).
#[cfg(feature = "widgets")]
const RADIO_GROUP_GAP: Rems = rems(0.75);

/// A horizontal `RadioGroup` of Radios reading `labels`, each refined by
/// `geometry::radio`, the one at `selected` selected; a click hands
/// `on_click` the index of the Radio clicked.
///
/// `RadioGroup::child` takes `impl Into<Radio>`, so a `&str` child would
/// build a `Radio` with no refinement; built here instead, each row carries
/// the platform's label gap and font. The group sets each one's place,
/// disabled and checked (gpui-component `radio.rs:413-417`), not its style.
pub(crate) fn radio_group(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    labels: &[&'static str],
    selected: Option<usize>,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        let group_info =
            info::inputs::native_radio_column(r, labels, selected).variant("horizontal");
        let on_click = Rc::new(on_click);
        return widgets::RadioGroup::new(id)
            .axis(Axis::Horizontal)
            .gap(RADIO_GROUP_GAP)
            .children(labels.iter().enumerate().map(|(ix, &label)| {
                let on_click = on_click.clone();
                widgets::Radio::new((id, ix))
                    .label(label)
                    .checked(selected == Some(ix))
                    .on_change(move |_, window, cx| on_click(&ix, window, cx))
            }))
            .info(ui, id, group_info)
            .debug_selector(move || id.into());
    }
    let mut group_info = info::inputs::radio_group(cx.theme(), labels, selected);
    // One refinement, recorded once, for every Radio of the group.
    let row = native_info(
        StyleRefinement::default(),
        cx,
        native_theme_gpui::geometry::radio,
        "radio",
        &mut group_info,
    );
    RadioGroup::horizontal(id)
        .children(
            labels
                .iter()
                .map(|&label| Radio::new(label).refine_style(&row).label(label)),
        )
        .selected_index(selected)
        .on_click(on_click)
        .info(ui, id, group_info)
        .debug_selector(move || id.into())
}

/// A column of Radios reading `labels`, `gap` apart, each refined by
/// `geometry::radio`, the one at `selected` selected; a click hands
/// `on_click` the index of the Radio clicked.
///
/// Built Radio by Radio, `layout.widget_gap` apart as the page sets its
/// rows, not as a `RadioGroup`, which lays its Radios on the group element
/// itself, `gap_3` apart, its style reaching that gap (radio.rs,
/// `RenderOnce for RadioGroup`). The column reports as the group does.
pub(crate) fn radio_column(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    labels: &[&'static str],
    gap: Option<Pixels>,
    selected: Option<usize>,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        let mut group_info = info::inputs::native_radio_column(r, labels, selected);
        if gap.is_some() {
            group_info = group_info.geometry("widget_gap");
        }
        let on_click = Rc::new(on_click);
        let total = labels.len();
        // gpui-base's headless group, as `widgets::RadioGroup` builds its
        // own (the role and the arrow keys), round Radios that each report
        // themselves: a `widgets::RadioGroup` takes Radios alone, no box
        // round one.
        return gpui_base::RadioGroup::new(id)
            .axis(Axis::Vertical)
            .child(with_gap(v_flex(), gap).items_start_dir(cx).children(
                labels.iter().enumerate().map(|(ix, &label)| {
                    let on_click = on_click.clone();
                    let checked = selected == Some(ix);
                    let item = format!("{id}-{ix}");
                    widgets::Radio::new((id, ix))
                        .label(label)
                        .checked(checked)
                        .set_position(ix.saturating_add(1), total)
                        .on_change(move |_, window, cx| on_click(&ix, window, cx))
                        .when_some(elements::part_observer(ui, &item), |radio, observer| {
                            radio.on_part_bounds(observer)
                        })
                        .info(
                            ui,
                            SharedString::from(item),
                            info::inputs::native_radio_column(r, &[label], checked.then_some(0)),
                        )
                }),
            ))
            .info(ui, id, group_info)
            .debug_selector(move || id.into());
    }
    let mut group_info = info::inputs::radio_column(cx.theme(), labels, selected);
    let row = native_info(
        StyleRefinement::default(),
        cx,
        native_theme_gpui::geometry::radio,
        "radio",
        &mut group_info,
    );
    if gap.is_some() {
        group_info = group_info.geometry("widget_gap");
    }
    let on_click = Rc::new(on_click);
    with_gap(v_flex(), gap)
        .items_start_dir(cx)
        .children(labels.iter().enumerate().map(|(ix, &label)| {
            let on_click = on_click.clone();
            Radio::new((id, ix))
                .refine_style(&row)
                .label(label)
                .checked(selected == Some(ix))
                .on_click(move |_, window, cx| on_click(&ix, window, cx))
        }))
        .info(ui, id, group_info)
        .debug_selector(move || id.into())
}

/// A `Switch` reading `label`, `checked` or not, its checked track in the
/// installed 0.8.0 theme's `switch.track(CHECKED).fill` through
/// `Switch::color` and `native_theme_gpui::variants::switch_color`, its label at
/// the theme's `switch.label_side` where it states one. A disabled one takes
/// no `on_click`. The theme-drawn switch is laid out `stretched` wide where
/// `switch.label_gap_stretches` is true, the label and the track at its ends; elsewhere it
/// is no wider than its content.
pub(crate) fn switch(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    checked: bool,
    on_click: Option<impl Fn(&bool, &mut Window, &mut App) + 'static>,
    stretched: Option<Pixels>,
) -> Stateful<Div> {
    let disabled = on_click.is_none();
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        let switch_info = info::inputs::native_switch(r, label, checked, disabled);
        let width = stretched.filter(|_| r.switch.label_gap_stretches == Some(true));
        return widgets::Switch::new(id)
            .label(label)
            .checked(checked)
            .disabled(disabled)
            .when_some(width, |switch, width| switch.w(width))
            .when_some(on_click, |switch, on_click| switch.on_change(on_click))
            .when_some(elements::part_observer(ui, id), |switch, observer| {
                switch.on_part_bounds(observer)
            })
            .info(ui, id, switch_info)
            .debug_selector(move || id.into());
    }
    #[cfg(not(feature = "widgets"))]
    let _ = stretched;
    let theme = resolved(cx);
    let checked_background = theme.and_then(|r| native_theme_gpui::variants::switch_color(r).ok());
    // Upstream's sides are logical: Left stays before the track and Right
    // after it in a right-to-left layout too (gpui-component switch.rs,
    // `Switch::label_side`). A `switch_color` error is reported by the info.
    let label_side = theme
        .and_then(|r| r.switch.label_side)
        .map(|side| match side {
            native_theme::LabelSide::Leading => Side::Left,
            native_theme::LabelSide::Trailing => Side::Right,
        });
    Switch::new(id)
        .label(label)
        .checked(checked)
        .disabled(disabled)
        .when_some(label_side, |switch, side| switch.label_side(side))
        .when_some(checked_background, |switch, color| switch.color(color))
        .when_some(on_click, |switch, on_click| switch.on_click(on_click))
        .info(
            ui,
            id,
            info::inputs::switch(cx.theme(), label, checked, disabled, theme),
        )
        .debug_selector(move || id.into())
}

/// A `Slider` over `state` along `axis`, `length` long (its width, or a
/// vertical one's height), which a screen reader names `label`: it draws no
/// text of its own to be named by. A range state draws a thumb at each end.
pub(crate) fn slider(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    state: &Entity<SliderState>,
    axis: Axis,
    length: Pixels,
) -> Stateful<Div> {
    let vertical = axis == Axis::Vertical;
    let range = state.read(cx).value().is_range();
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        return widgets::Slider::new(state)
            .accessibility_label(label)
            .axis(axis)
            .map(|slider| {
                if vertical {
                    slider.h(length)
                } else {
                    slider.w(length)
                }
            })
            .when_some(elements::part_observer(ui, id), |slider, observer| {
                slider.on_part_bounds(observer)
            })
            .info(ui, id, info::inputs::native_slider(r, vertical, range))
            .debug_selector(move || id.into());
    }
    Slider::new(state)
        .accessibility_label(label)
        .when(vertical, |slider| slider.vertical())
        .map(|slider| {
            if vertical {
                slider.h(length)
            } else {
                slider.w(length)
            }
        })
        .info(ui, id, info::inputs::slider(cx.theme(), vertical, range))
        .debug_selector(move || id.into())
}

/// A disabled `Slider` over `state`, `width` wide, which a screen reader
/// names `label`.
pub(crate) fn disabled_slider(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    state: &Entity<SliderState>,
    width: Pixels,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        return widgets::Slider::new(state)
            .accessibility_label(label)
            .disabled(true)
            .w(width)
            .info(ui, id, info::disabled::native_slider(r))
            .debug_selector(move || id.into());
    }
    Slider::new(state)
        .accessibility_label(label)
        .disabled(true)
        .w(width)
        .info(ui, id, info::disabled::slider(cx.theme()))
        .debug_selector(move || id.into())
}

/// A `Rating` at `value`, its stars at `geometry::icon_size_small`: they are
/// inline icons, and `Rating` has no geometry builder of its own. A disabled
/// one takes no `on_click`.
pub(crate) fn rating(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    value: usize,
    on_click: Option<impl Fn(&usize, &mut Window, &mut App) + 'static>,
) -> Stateful<Div> {
    let disabled = on_click.is_none();
    let mut rating_info = info::inputs::rating(cx.theme(), value, disabled);
    let rating = Rating::new(id)
        .value(value)
        .disabled(disabled)
        .when_some(on_click, |rating, on_click| rating.on_click(on_click));
    let rating = match info::native_value(
        cx,
        native_theme_gpui::geometry::icon_size_small,
        "icon_size_small",
        &mut rating_info,
    ) {
        Some(size) => rating.with_size(size),
        None => rating,
    };
    rating.info(ui, id, rating_info)
}

/// An `OtpInput` over `state`, its boxes in `groups` groups. It is not
/// `Styled`, so it takes no refinement.
pub(crate) fn otp_input(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<OtpState>,
    groups: usize,
) -> Stateful<Div> {
    OtpInput::new(state)
        .groups(groups)
        .info(ui, id, info::inputs::otp_input(cx.theme()))
}

/// A `Select` over `state`, `width` wide, reading `placeholder` until a
/// choice is made, refined by `geometry::select`.
pub(crate) fn select(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<ChoiceState<SearchableVec<SharedString>>>,
    placeholder: &'static str,
    width: Pixels,
) -> Stateful<Div> {
    select_drawn(ui, cx, id, state, placeholder, width, false)
}

/// The rows of the Inputs page's searchable `Select`, and the suggestions of
/// its Input with a list ([`SuggestionListDelegate`]).
pub(crate) const HIGHLIGHT_SELECT_ROWS: [&str; 5] =
    ["Adwaita", "Breeze", "Breeze Dark", "Papirus", "Yaru"];

/// [`select`] over a searchable `state`, with `highlight_matches(true)`: the
/// part of each row that matches what is typed into its search field is
/// drawn in `list_highlight_foreground` (gpui-component label.rs,
/// `highlight_matches`).
pub(crate) fn highlighted_select(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<ChoiceState<SearchableVec<SharedString>>>,
    placeholder: &'static str,
    width: Pixels,
) -> Stateful<Div> {
    select_drawn(ui, cx, id, state, placeholder, width, true)
}

/// [`select`], with `highlight_matches` set to `highlight`.
fn select_drawn(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<ChoiceState<SearchableVec<SharedString>>>,
    placeholder: &'static str,
    width: Pixels,
    highlight: bool,
) -> Stateful<Div> {
    let theme = resolved(cx);
    let select_info = info::inputs::select(cx.theme(), theme);
    #[cfg(feature = "widgets")]
    let (select_info, select) = (
        if highlight {
            info::inputs::drop_down_match(select_info, theme)
        } else {
            select_info
        },
        div().child(
            native_theme_gpui::widgets::DropDown::new(state)
                .placeholder(placeholder)
                .searchable(highlight)
                .highlight_matches(highlight)
                .w(width)
                .when_some(elements::framed_part_observer(ui, id), |d, observer| {
                    d.on_part_bounds(observer)
                }),
        ),
    );
    #[cfg(not(feature = "widgets"))]
    let (select_info, select) = {
        let mut select_info = if highlight {
            info::inputs::match_highlight(select_info, cx.theme(), theme.is_some())
        } else {
            select_info
        };
        let select = native_info(
            gpui_component::select::Select::new(state)
                .placeholder(placeholder)
                .highlight_matches(highlight),
            cx,
            native_theme_gpui::geometry::select,
            "select",
            &mut select_info,
        );
        (
            select_info,
            combo_surface(cx, refined(select, combo_fill(cx).as_ref())),
        )
    };
    select
        .w(width)
        .info(ui, id, select_info)
        .debug_selector(move || id.into())
}

/// The connector's drop-down over `state`, disabled, `width` wide.
#[cfg(feature = "widgets")]
pub(crate) fn disabled_select(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<ChoiceState<SearchableVec<SharedString>>>,
    width: Pixels,
) -> Stateful<Div> {
    div()
        .w(width)
        .child(
            native_theme_gpui::widgets::DropDown::new(state)
                .disabled(true)
                .w(width),
        )
        .info(
            ui,
            id,
            info::inputs::select(cx.theme(), resolved(cx)).instance(
                "disabled",
                "takes no focus and opens no list; the field, label and arrow in combo_box's DISABLED looks, each that is the look at rest faded once by combo_box.disabled_opacity where stated, the label and the arrow with an opaque field as one (native-theme-gpui/widgets/dim.rs, Dim)",
            ),
        )
        .debug_selector(move || id.into())
}

/// The colours the Inputs page's colour field offers: sample data, gpui's
/// named colours, as an application gives its own, after the row for a
/// colour of the user's.
#[cfg(feature = "widgets")]
pub(crate) fn color_field_choices() -> Vec<native_theme_gpui::widgets::ColorChoice> {
    use native_theme_gpui::widgets::ColorChoice;
    vec![
        ColorChoice::custom("Custom…"),
        ColorChoice::new("Red", gpui::red()),
        ColorChoice::new("Yellow", gpui::yellow()),
        ColorChoice::new("Green", gpui::green()),
        ColorChoice::new("Blue", gpui::blue()),
        ColorChoice::new("Black", gpui::black()),
        ColorChoice::new("White", gpui::white()),
    ]
}

/// The connector's colour field over `state`, `width` wide (`ColorField`,
/// KDE's `KColorCombo`), its custom row taking the colour `picker` holds.
#[cfg(feature = "widgets")]
pub(crate) fn color_field(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<native_theme_gpui::widgets::ColorFieldState>,
    picker: &Entity<ColorPickerState>,
    width: Pixels,
) -> Stateful<Div> {
    let (field, picker) = (state.clone(), picker.clone());
    div()
        .w(width)
        .child(
            native_theme_gpui::widgets::ColorField::new(state)
                .accessibility_label("Colour")
                .on_custom(move |window, cx| {
                    if let Some(colour) = picker.read(cx).value() {
                        field.update(cx, |field, cx| field.set_color(colour, window, cx));
                    }
                })
                .w(width),
        )
        .info(ui, id, info::inputs::color_field(cx.theme(), resolved(cx)))
        .debug_selector(move || id.into())
}

/// The connector's editable combo box over `state` and `input`, `width`
/// wide (`EditableDropDown`).
#[cfg(feature = "widgets")]
pub(crate) fn editable_select(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<ChoiceState<SearchableVec<SharedString>>>,
    input: &Entity<InputState>,
    width: Pixels,
) -> Stateful<Div> {
    div()
        .w(width)
        .child(native_theme_gpui::widgets::EditableDropDown::new(state, input).w(width))
        .info(ui, id, info::inputs::editable_select(resolved(cx)))
        .debug_selector(move || id.into())
}

/// What a drop-down trigger that is not disabled is drawn with under the
/// installed 0.8.0 theme ([`combo_fill`], [`combo_surface`]).
pub(crate) struct ComboLook {
    /// `geometry::combo_box_fill`'s fill, `combo_box.field(NONE).fill`.
    background: Hsla,
    /// `combo_box.field(NONE).stroke.color`, `None` where the stroke is
    /// stated as none.
    edge: Option<Hsla>,
    /// `combo_box.field(NONE).stroke.width`.
    width: f32,
    /// `combo_box.field(NONE)`'s corner radius.
    radius: f32,
    /// `combo_box.field(HOVER).fill` laid over the fill at rest, where a
    /// rule states it.
    hover: Option<Hsla>,
    /// `combo_box.field(HOVER).stroke.color`, where a rule states it;
    /// transparent where it states no stroke.
    pub(crate) hover_edge: Option<Hsla>,
    /// `combo_box.field(NONE).margin`, top, right, bottom, left, 0 on a side
    /// unstated: `geometry::select` lays it round the trigger's frame.
    margin: [f32; 4],
}

impl ComboLook {
    /// The edge [`combo_surface`] draws under the trigger, which then has
    /// none of its own ([`combo_fill`]): at rest `combo_box.field(NONE)`'s,
    /// under the pointer [`hover_edge`](Self::hover_edge), where a rule
    /// states it and the trigger is edged at all.
    fn hover_edges(&self) -> Option<(Option<Hsla>, Hsla)> {
        self.hover_edge
            .filter(|_| self.width > 0.0)
            .map(|hover| (self.edge, hover))
    }
}

/// The [`ComboLook`] `r` states, or the home it leaves without a value gpui
/// can take, which the trigger then keeps upstream's fill and edge for.
pub(crate) fn combo_look(r: &native_theme::ResolvedTheme) -> Result<ComboLook, &'static str> {
    // The builder sets an enabled trigger's fill alone, the one read below
    // (geometry::field_fill); it applies where the theme states every home
    // it reads.
    native_theme_gpui::geometry::combo_box_fill(r, false).map_err(|unstated| unstated.home())?;
    let rest = r.combo_box.field(WidgetState::NONE);
    let hovered = r.combo_box.field(WidgetState::HOVER);
    let background = native_theme_gpui::fill_of(&rest, "combo_box.field(NONE).fill")
        .map_err(|unmapped| unmapped.home())?
        .ok_or("combo_box.field(NONE).fill")?;
    let side = |bit: native_theme::PartStated, v: f32| {
        if rest.stated.contains(bit) { v } else { 0.0 }
    };
    let m = &rest.margin;
    let margin = [
        side(native_theme::PartStated::MARGIN_TOP, m.top),
        side(native_theme::PartStated::MARGIN_RIGHT, m.right),
        side(native_theme::PartStated::MARGIN_BOTTOM, m.bottom),
        side(native_theme::PartStated::MARGIN_LEFT, m.left),
    ];
    Ok(ComboLook {
        margin,
        background,
        edge: native_theme_gpui::stroke_color_of(&rest),
        width: native_theme_gpui::stroke_width_of(&rest).ok_or("combo_box.field(NONE).stroke")?,
        radius: native_theme_gpui::radius_of(&rest).ok_or("combo_box.field(NONE).corners")?,
        hover: native_theme_gpui::state_fill_of(&hovered, "combo_box.field(HOVER).fill")
            .map_err(|unmapped| unmapped.home())?
            .map(|hover| native_theme_gpui::layer_over(background, hover)),
        hover_edge: native_theme_gpui::state_stroke_color_of(&hovered),
    })
}

/// A drop-down trigger's edge, `combo_box.field(NONE).stroke.color` (none
/// where the stroke is stated as none, which `geometry::select` and
/// `geometry::combobox` draw 0 wide; transparent where [`combo_surface`]
/// draws the edge under the trigger, [`ComboLook::hover_edges`]), and no
/// fill of its own, for a `Select` or a `Combobox` that is not disabled,
/// under a 0.8.0 theme that states its [`ComboLook`]; `None` otherwise:
/// [`combo_surface`] paints `geometry::combo_box_fill`'s fill under it. The
/// trigger paints `input_background()` and `input` first and refines itself
/// with the caller's style after (select.rs, `Select::render`; combobox.rs,
/// `Combobox::render`), so these land over them.
fn combo_fill(cx: &App) -> Option<StyleRefinement> {
    // Upstream's own `transparent` token, which the trigger starts its edge
    // with (gpui-component select.rs:675).
    let none = cx.theme().transparent;
    let look = resolved(cx).and_then(|r| combo_look(r).ok())?;
    let fill = StyleRefinement::default().bg(none);
    Some(match (look.hover_edges(), look.edge) {
        (Some(_), _) => fill.border_color(none),
        (None, Some(edge)) => fill.border_color(edge),
        (None, None) => fill,
    })
}

/// The surface under a drop-down `trigger` refined by [`combo_fill`]:
/// `geometry::combo_box_fill`'s fill, `combo_box.field(NONE).fill`, moved
/// under the trigger so that under the pointer `combo_box.field(HOVER).fill`
/// can be laid over it as the connector lays its layers
/// (`native_theme_gpui::layer_over`), rounded as the trigger is
/// (`combo_box.field(NONE)`'s corners, `geometry::select`). Upstream's
/// trigger sets no hover (gpui-component select.rs:666-688,
/// combobox.rs:1084-1104) and neither `Select` nor `Combobox` is an
/// `InteractiveElement` (select.rs:989), so the hover fill is this element's, a child before the
/// trigger laid absolutely under its frame: inside the margin
/// `geometry::select` lays round it (kde-more.md K250, K254). Without a
/// 0.8.0 theme that states the [`ComboLook`] it is a plain box.
///
/// Where a rule states `combo_box.field(HOVER).stroke.color`, the edge is
/// drawn under the trigger, which [`combo_fill`] leaves edged in
/// transparent: `combo_box.field(NONE)`'s at rest and the hovered one under
/// the pointer, which takes the place of the edge at rest (none where the
/// rule states no stroke); the trigger is no `InteractiveElement` either.
/// The edge is a child before the trigger, laid absolutely under it, as
/// wide as `combo_box.field(NONE)`'s stroke, with only a hover style of the
/// surface's group: gpui paints a later child over an earlier one, so the
/// focused trigger's own edge in upstream's `ring` (select.rs:686-688)
/// stays over it, and an element that only has a group-hover style gets a
/// `Normal` hitbox, which leaves the trigger's mouse handling as it is
/// (gpui-pre 0.3.12 `window.rs:891-894`; `elements/div.rs:2460-2468`).
///
/// The trigger takes no width of its own: its frame fills the surface less
/// the margin, as a box of an automatic width fills its block. The surface
/// is a flex column, so the margin stays inside it: in a block it would
/// fold through to the blocks round it.
fn combo_surface(cx: &App, trigger: impl IntoElement) -> Div {
    // Upstream's own `transparent` token, as `combo_fill` takes it.
    let none = cx.theme().transparent;
    let look = resolved(cx).and_then(|r| combo_look(r).ok());
    match look {
        Some(look) => {
            let width = px(look.width.max(0.0));
            let radius = px(look.radius.max(0.0));
            let (fill, hover) = (look.background, look.hover);
            let edges = look.hover_edges();
            // The trigger's frame: the surface less the trigger's margin.
            let [top, right, bottom, left] = look.margin.map(|side| px(side.max(0.0)));
            let frame = move || {
                div()
                    .absolute()
                    .top(top)
                    .right(right)
                    .bottom(bottom)
                    .left(left)
                    .rounded(radius)
            };
            div()
                .relative()
                .flex()
                .flex_col()
                .group(COMBO_HOVER_GROUP)
                .child(frame().bg(fill).when_some(hover, |surface, hover| {
                    surface.group_hover(COMBO_HOVER_GROUP, move |style| style.bg(hover))
                }))
                .when_some(edges, |surface, (rest, hovered)| {
                    surface.child(
                        frame()
                            .border(width)
                            .border_color(rest.unwrap_or(none))
                            .group_hover(COMBO_HOVER_GROUP, move |style| {
                                style.border_color(hovered)
                            })
                            .debug_selector(|| "combo-hover-edge".into()),
                    )
                })
                .child(trigger)
        }
        None => div().flex().flex_col().child(trigger),
    }
}

/// The group [`combo_surface`] names its surface by, whose hover the edge
/// drawn under the trigger listens to.
const COMBO_HOVER_GROUP: &str = "showcase-combo-hover";

/// The group a menu row names itself by, whose hover and press its outline
/// ([`MenuRowsLook::edge`]) follows.
#[cfg(not(feature = "widgets"))]
const MENU_ROW_GROUP: &str = "showcase-menu-row";

/// A `ColorPicker` over `state`, reading `label`.
pub(crate) fn color_picker(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<ColorPickerState>,
    label: &'static str,
) -> Stateful<Div> {
    ColorPicker::new(state)
        .label(label)
        .info(ui, id, info::inputs::color_picker(cx.theme()))
}

/// A `ColorSelect` over `state`, upstream's own: its framed field is an
/// inner element that sizes itself from the Input ladder, so no geometry
/// builder reaches it. gpui redraws the window when `state` notifies, so the
/// panel follows a pick without a subscription.
pub(crate) fn color_select(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<ColorPickerState>,
) -> Stateful<Div> {
    ColorSelect::new(state).placeholder("Pick a color").info(
        ui,
        id,
        info::inputs::color_select(cx.theme(), state.read(cx).value().is_some()),
    )
}

/// How a `SpeechWaveform` draws the input: upstream's bars, or the water
/// surface `SpeechWaveform::liquid` draws across a row (gpui-component
/// speech/waveform.rs:85-101).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum WaveformKind {
    Bars,
    Liquid,
}

/// A `SpeechWaveform` of `kind` over `state`, upstream's own: its size and
/// colours are literals and theme tokens it reads itself, so no geometry
/// builder reaches it. The liquid one spans its row. gpui redraws the window
/// when `state` notifies, once per new level.
pub(crate) fn speech_waveform(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<SpeechState>,
    kind: WaveformKind,
) -> Stateful<Div> {
    let waveform = match kind {
        WaveformKind::Bars => SpeechWaveform::new(state),
        WaveformKind::Liquid => SpeechWaveform::new(state).liquid().w_full(),
    };
    waveform
        .info(ui, id, info::inputs::speech_waveform(cx.theme(), kind))
        .debug_selector(move || id.into())
}

/// The `SpeechButton` that starts and stops `state`'s session, upstream's
/// own: it builds its ghost Button, its icon and its indicator itself, so no
/// geometry builder reaches it.
pub(crate) fn speech_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<SpeechState>,
) -> Stateful<Div> {
    let capturing = state.read(cx).status().is_capturing();
    SpeechButton::new(state)
        .info(ui, id, info::inputs::speech_button(cx.theme(), capturing))
        .debug_selector(move || id.into())
}

/// The stop button for `state` while it captures, as `SpeechIndicator`'s doc
/// asks a caller to build one (speech/indicator.rs:52-58): a selected Ghost
/// Button -- built with `toolkit::variants::ghost_button`, as the toolbar's are, so
/// it letters in the platform's button text colour, which the indicator
/// paints its bars in -- whose only child is the indicator, its padding
/// removed so the indicator fills it. The Button is a square of
/// `button.body(NONE).min_size[1]`, rounded by `button.body(NONE).corners`,
/// where the installed 0.8.0 theme states both, and upstream's icon-Button
/// square otherwise;
/// the indicator's stop glyph takes `geometry::icon_size_toolbar`, the size
/// of the icon the Button stands for. `keyboard_focused` is whether `focus`,
/// the Button's, has keyboard focus: no pointer reveals the stop glyph then,
/// so the Button shows its name instead -- the chosen icon theme has no stop
/// icon, and another theme's is never shown. A click stops the session.
pub(crate) fn speech_indicator(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<SpeechState>,
    focus: &gpui::FocusHandle,
    keyboard_focused: bool,
) -> Stateful<Div> {
    let stated = resolved(cx).and_then(info::inputs::StopSquare::of);
    let mut indicator_info =
        info::inputs::speech_indicator(cx.theme(), resolved(cx), stated, keyboard_focused);
    let square = stated.map(|s| (px(s.width), px(s.side), px(s.radius.max(0.))));
    let glyph = if keyboard_focused {
        None
    } else {
        info::native_value(
            cx,
            native_theme_gpui::geometry::icon_size_toolbar,
            "icon_size_toolbar",
            &mut indicator_info,
        )
    };
    let button = ButtonKind::Ghost
        .apply(Button::new(id), cx)
        .selected(true)
        .track_focus(focus)
        .accessibility_label("Stop");
    // The name keeps upstream's side padding and may widen the square; the
    // indicator fills it, with none.
    let button = match (square, keyboard_focused) {
        (Some((width, side, radius)), false) => button.p_0().w(width).h(side).rounded(radius),
        (Some((width, side, radius)), true) => button.h(side).min_w(width).rounded(radius),
        (None, false) => button.p_0().size_8(),
        (None, true) => button.min_w_8(),
    };
    let button = if keyboard_focused {
        labelled(ui, cx, button, id, "Stop")
    } else {
        let indicator = SpeechIndicator::new(state);
        button.child(match glyph {
            Some(size) => indicator.with_size(size),
            None => indicator,
        })
    };
    let state = state.clone();
    let button = button.on_click(move |_, _, cx| state.update(cx, |s, cx| s.stop(cx)));
    // `InfoExt::info` by path: `ButtonVariants::info` picks the Info variant.
    InfoExt::info(button, ui, id, indicator_info).debug_selector(move || id.into())
}

/// A date field over `state`, its calendar the theme's (`DateField`).
#[cfg(feature = "widgets")]
pub(crate) fn date_field(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<widgets::DateFieldState>,
    width: Pixels,
) -> Stateful<Div> {
    div()
        .w(width)
        .child(
            widgets::DateField::new(state)
                .placeholder("Select a date")
                .accessibility_label("Date")
                .w_full(),
        )
        .info(ui, id, info::inputs::date_field(cx.theme(), resolved(cx)))
        .debug_selector(move || id.into())
}

/// A time field over `state` (GPUI Kit 0.7 spec §8.3): the connector's, framed by the
/// theme's text field, where that frame can be drawn; else upstream's own,
/// its size and radius upstream's.
pub(crate) fn time_field(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<TimeFieldState>,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx).filter(|r| framed(r, FramedField::Line)) {
        return div()
            .child(widgets::TextField::time(state))
            .info(ui, id, info::inputs::framed_time(r).geometry("input"))
            .debug_selector(move || id.into());
    }
    TimeField::new(state)
        .info(ui, id, info::inputs::time_field(cx.theme()))
        .debug_selector(move || id.into())
}

/// A `DatePicker` over `state`, reading `placeholder` until a date is
/// picked.
pub(crate) fn date_picker(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<DatePickerState>,
    placeholder: &'static str,
) -> Stateful<Div> {
    DatePicker::new(state).placeholder(placeholder).info(
        ui,
        id,
        info::inputs::date_picker(cx.theme()),
    )
}

/// A `Calendar` over `state`.
pub(crate) fn calendar(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<CalendarState>,
) -> Stateful<Div> {
    let mut calendar_info = info::inputs::calendar(cx.theme(), resolved(cx));
    native_info(
        Calendar::new(state),
        cx,
        native_theme_gpui::geometry::calendar,
        "calendar",
        &mut calendar_info,
    )
    .info(ui, id, calendar_info)
}

// ---------------------------------------------------------------------------
// The Data page
// ---------------------------------------------------------------------------

/// A `DescriptionList` of `items`, as (label, value, span), in `columns`
/// columns.
pub(crate) fn description_list(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    columns: usize,
    items: &[(&'static str, &'static str, usize)],
) -> Stateful<Div> {
    items
        .iter()
        .fold(
            DescriptionList::new().columns(columns),
            |list, &(label, value, span)| list.item(label, value, span),
        )
        .info(
            ui,
            id,
            info::data::description_list(cx.theme(), items.len(), columns),
        )
}

/// What the theme gives a `DataTable`: its Size
/// (`native_theme_gpui::geometry::data_table_size`), its text's style
/// (`geometry::table`) and, where the theme states one, its header row's
/// height (`geometry::list_header_height`).
struct DataTableLook {
    size: Size,
    style: Option<StyleRefinement>,
    header: Option<Pixels>,
}

impl DataTableLook {
    /// The installed theme's, each builder's geometry line added to
    /// `table_info`.
    fn of(cx: &App, table_info: &mut WidgetInfo) -> Self {
        use native_theme_gpui::geometry;
        let size = info::native_value(cx, geometry::data_table_size, "data_table_size", table_info);
        let style = info::native_value(cx, geometry::table, "table", table_info);
        let header = match value(cx, geometry::list_header_height) {
            Some(Ok(Some(height))) => {
                *table_info = std::mem::take(table_info).geometry("list_header_height");
                Some(height)
            }
            Some(Err(unstated)) => {
                *table_info = std::mem::take(table_info).unmapped("list_header_height", unstated);
                None
            }
            Some(Ok(None)) | None => None,
        };
        Self {
            size: size.unwrap_or_default(),
            style,
            header,
        }
    }

    /// gpui-component's `DataTable` over `state` in this Size and with this
    /// header height, striped where `support::data_table_stripes` says.
    fn table<D: TableDelegate>(&self, cx: &App, state: &Entity<TableState<D>>) -> DataTable<D> {
        DataTable::new(state)
            .with_size(self.size)
            .when_some(self.header, DataTable::header_row_height)
            .stripe(crate::support::data_table_stripes(cx))
    }
}

/// Whether a `DataTable` no frame of the connector's holds draws
/// gpui-component's line and round corners: as
/// `geometry::data_table_bordered` says, its geometry line added to
/// `table_info`; gpui-component's default, that it does, with no native
/// theme.
#[cfg(not(feature = "widgets"))]
fn table_bordered(cx: &App, table_info: &mut WidgetInfo) -> bool {
    use native_theme_gpui::geometry;
    info::native_value(
        cx,
        geometry::data_table_bordered,
        "data_table_bordered",
        table_info,
    )
    .unwrap_or(true)
}

/// The connector's frame round `table`, a `DataTable` over `state` without
/// gpui-component's line and focus ring, and its scroll bars, `height` tall:
/// `widgets::ViewFrame`. The bars are on the table's own handles, in place
/// of gpui-base's, which the table lays in a 16px box (table/state.rs,
/// TableState): `widgets::ScrollBars`.
#[cfg(feature = "widgets")]
fn framed_table<D: TableDelegate>(
    cx: &App,
    id: &'static str,
    state: &Entity<TableState<D>>,
    height: Pixels,
    table: impl IntoElement,
) -> Stateful<Div> {
    let focus = state.focus_handle(cx);
    let state = state.read(cx);
    let barred = widgets::ScrollBars::new(format!("{id}-scroll-bars"), table)
        .vertical(&state.vertical_scroll_handle)
        .horizontal(&state.horizontal_scroll_handle)
        .of_view(&focus);
    div()
        .id(SharedString::from(format!("{id}-bars")))
        .h(height)
        .debug_selector(move || format!("{id}-bars"))
        .child(
            widgets::ViewFrame::new(SharedString::from(format!("{id}-view")))
                .of_view(&focus)
                .when_some(crate::support::page_ground(cx), widgets::ViewFrame::ground)
                .size_full()
                .child(div().flex_1().min_h_0().w_full().child(barred)),
        )
}

/// The Data page's `DataTable` over `state`, striped where
/// `support::data_table_stripes` says, `height` tall, its header
/// row `native_theme_gpui::geometry::list_header_height` tall where the theme states one
/// and its body rows' height otherwise. Its rows report themselves through
/// the delegate, which builds them with `data_table_header` and
/// `data_table_row`.
pub(crate) fn data_table(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<SampleTableState>,
    height: Pixels,
) -> Stateful<Div> {
    let (rows, columns) = {
        let delegate = crate::support::sample_table(state.read(cx));
        (delegate.rows.len(), delegate.columns.len())
    };
    let header = value(cx, native_theme_gpui::geometry::list_header_height);
    let mut table_info = info::data::data_table(
        cx.theme(),
        rows,
        columns,
        resolved(cx).is_some(),
        matches!(header, Some(Ok(Some(_)))),
        resolved(cx),
    );
    let look = DataTableLook::of(cx, &mut table_info);
    let table = look.table(cx, state);
    let style = look.style;
    // The table is in one `widgets::TableLayer`, its header's separators
    // over gpui-component's resize lines, in its place in the room
    // (`widgets::TablePlace`): a box as wide as its columns, at the room's
    // left left to right, the header's empty area beside it; the table keeps
    // component's border where no frame holds it.
    #[cfg(feature = "widgets")]
    {
        use gpui_component::FocusableExt as _;
        let framed = info::data::framed_view(resolved(cx)).is_some();
        let table = table.focus_ring(!framed).scrollbar_visible(false, false);
        let parts = widgets::TableParts::of(cx, look.size).header_row_height(look.header);
        let ui = ui.clone();
        let placed = widgets::TablePlace::new(state, &parts, table, cx)
            .bordered(!framed)
            .around(move |table| {
                refined(table.info(&ui, id, table_info), style.as_ref())
                    .size_full()
                    .debug_selector(move || id.into())
                    .into_any_element()
            });
        // Tagged for the tests, the room its scroll bars leave the table.
        let room = div()
            .size_full()
            .debug_selector(move || format!("{id}-room"))
            .child(widgets::TableLayer::new(placed));
        framed_table(cx, id, state, height, room)
    }
    #[cfg(not(feature = "widgets"))]
    {
        let bordered = table_bordered(cx, &mut table_info);
        refined(
            table.bordered(bordered).info(ui, id, table_info),
            style.as_ref(),
        )
        .h(height)
        .debug_selector(move || id.into())
    }
}

/// The state of one of the `DataTable`'s own rows, as the table's events
/// reported it to the delegate. The table asks for its data's rows alone:
/// a decoration of its body fills the room below them
/// (gpui-component/table/stripe_fill.rs), which `info::data::data_table`
/// reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BodyRow {
    /// An odd row of a striped table (table/state.rs:4273).
    pub striped: bool,
    /// The last of the delegate's rows.
    pub last: bool,
    /// The table's selected row.
    pub selected: bool,
    /// The table is selecting rows, so it paints its selected row as one
    /// (table/state.rs:4274-4276); a column selection keeps the selected row but
    /// not its fill.
    pub selection_shown: bool,
    pub right_clicked: bool,
    /// The table's source names it disabled
    /// (`widgets::TableSource::row_disabled`).
    pub disabled: bool,
    /// The table's view has not the focus, which draws a selected row of
    /// `widgets::TableParts::row` as such a view's.
    pub unfocused: bool,
}

/// The `DataTable`'s header row, reading `columns`, as `render_header` hands
/// it to the table: an empty row the table fills with the header cells.
pub(crate) fn data_table_header(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    columns: &str,
) -> Stateful<Div> {
    div()
        .info(
            ui,
            DATA_TABLE_HEADER,
            info::data::data_table_header(cx.theme(), columns, resolved(cx)),
        )
        .debug_selector(|| DATA_TABLE_HEADER.into())
}

/// The `DataTable`'s row `ix`, reading `cells`, as `render_tr` hands it to
/// the table: an empty row the table fills with its cells.
pub(crate) fn data_table_row(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    ix: usize,
    row: BodyRow,
    cells: Option<String>,
) -> Stateful<Div> {
    let id = format!("data-table-row-{ix}");
    div()
        .info(
            ui,
            SharedString::from(id.clone()),
            info::data::data_table_row(cx.theme(), row, cells, resolved(cx)),
        )
        .debug_selector(move || id)
}

/// A child of a declarative `Table` wrapped in its info: the `Table`, its
/// header and its body take their children as `ChildElement`s, so the
/// wrapper passes on the index and the size the parent gives it.
#[derive(IntoElement)]
pub(crate) struct Reported<E: ChildElement + 'static> {
    inner: E,
    ui: Entity<InfoRegistry>,
    id: SharedString,
    info: WidgetInfo,
}

impl<E: ChildElement + 'static> Reported<E> {
    fn new(
        inner: E,
        ui: &Entity<InfoRegistry>,
        id: impl Into<SharedString>,
        info: WidgetInfo,
    ) -> Self {
        Self {
            inner,
            ui: ui.clone(),
            id: id.into(),
            info,
        }
    }
}

impl<E: ChildElement + 'static> Sizable for Reported<E> {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.inner = self.inner.with_size(size);
        self
    }
}

impl<E: ChildElement + 'static> ChildElement for Reported<E> {
    fn with_ix(mut self, ix: usize) -> Self {
        self.inner = self.inner.with_ix(ix);
        self
    }
}

impl<E: ChildElement + 'static> RenderOnce for Reported<E> {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        self.inner
            .info(&self.ui, self.id, self.info)
            .w_full()
            .debug_selector(move || id.to_string())
    }
}

/// What a [`table`] has beyond its header and its body.
pub(crate) enum TableMore {
    /// A `TableFooter` reading `foot` and a `TableCaption` reading `caption`
    /// below it.
    Ends {
        foot: [&'static str; 2],
        caption: &'static str,
    },
    /// Nothing: it stands in for the showcase's own table, as the installed
    /// theme states no value gpui can take at the home given
    /// ([`files_table`]), which its info names.
    StandIn(Option<&'static str>),
}

/// A declarative `Table` named `label`, refined by `native_theme_gpui::geometry::table`:
/// a header reading `head` above a body row for each of `rows`, and what
/// `more` adds. The header, every body row, the footer and the caption
/// report themselves.
pub(crate) fn table(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    head: [&'static str; 2],
    rows: &[[&'static str; 2]],
    more: TableMore,
) -> Stateful<Div> {
    let t = cx.theme();
    let mut table_info = info::data::table(t, rows.len());
    if let TableMore::StandIn(Some(home)) = more {
        table_info = table_info.instance(
            "drawn by",
            format!("gpui-component's own Table: the theme states no value gpui can take at {home}, which the showcase's own table needs (0.8.0 spec §10, rule 0)"),
        );
    }
    let table = native_info(
        Table::new(),
        cx,
        native_theme_gpui::geometry::table,
        "table",
        &mut table_info,
    )
    .accessibility_label(label);
    let header = Reported::new(
        TableHeader::new().child(TableRow::new().children(head.map(|h| TableHead::new().child(h)))),
        ui,
        format!("{id}-header"),
        info::data::table_header(t, &head.join(", ")),
    );
    let body = rows
        .iter()
        .enumerate()
        .fold(TableBody::new(), |body, (ix, cells)| {
            body.child(Reported::new(
                TableRow::new().children(cells.map(|c| TableCell::new().child(c))),
                ui,
                format!("{id}-row-{ix}"),
                info::data::table_row(t, ix == 0, &cells.join(", ")),
            ))
        });
    let table = table.child(header).child(body);
    let table = match more {
        TableMore::StandIn(_) => table,
        TableMore::Ends { foot, caption } => table
            .child(Reported::new(
                TableFooter::new()
                    .child(TableRow::new().children(foot.map(|c| TableCell::new().child(c)))),
                ui,
                format!("{id}-footer"),
                info::data::table_footer(t, &foot.join(", ")),
            ))
            .child(Reported::new(
                TableCaption::new().child(caption),
                ui,
                format!("{id}-caption"),
                info::data::table_caption(t, caption),
            )),
    };
    table.info(ui, id, table_info)
}

/// One `Pagination` of the Data page. `id` is its info's id and its debug
/// selector.
pub(crate) struct DemoPagination {
    pub id: &'static str,
    pub page: usize,
    pub pages: usize,
    pub compact: bool,
    /// The gap `geometry::widget_gap` gives, where the Pagination takes it.
    pub gap: Option<Pixels>,
}

/// A `Pagination` on `page` of `pages`, `compact` or not, `gap` apart where
/// it is given one; a click hands `on_click` the page asked for.
pub(crate) fn pagination(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    spec: DemoPagination,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let DemoPagination {
        id,
        page,
        pages,
        compact,
        gap,
    } = spec;
    // Under a native theme, the connector's page buttons: the theme's flat
    // buttons, where gpui-component's take no look from outside.
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx).filter(|r| {
        let flat = native_theme::ButtonQuery::flat();
        widgets::ButtonLook::of(r, flat, false).is_ok()
    }) {
        let mut pagination_info = info::data::drawn_pagination(r, compact, page, pages);
        let pagination = widgets::Pagination::new(id)
            .current_page(page)
            .total_pages(pages)
            .on_change(move |page, window, cx| on_click(&page, window, cx));
        let pagination = if compact {
            pagination.compact()
        } else {
            pagination
        };
        let pagination = match gap {
            Some(gap) => {
                pagination_info = pagination_info.geometry("widget_gap");
                pagination.gap(gap)
            }
            None => pagination,
        };
        return pagination
            .info(ui, id, pagination_info)
            .debug_selector(move || id.into());
    }
    let mut pagination_info =
        info::data::pagination(cx.theme(), compact, page, pages, gap.is_some());
    let pagination = Pagination::new(id)
        .current_page(page)
        .total_pages(pages)
        .on_click(on_click);
    let pagination = if compact {
        pagination.compact()
    } else {
        pagination
    };
    let pagination = match gap {
        Some(gap) => {
            pagination_info = pagination_info.geometry("widget_gap");
            pagination.gap(gap)
        }
        None => pagination,
    };
    pagination
        .info(ui, id, pagination_info)
        .debug_selector(move || id.into())
}

/// A box `width` by `height` around the List over `state`, refined by
/// `native_theme_gpui::geometry::list`, which frames it and fills it with
/// `list.container(NONE).fill`; `selector` is its debug selector. A List
/// paints no frame and no fill of its own (list/list.rs, `RenderOnce for
/// List`), so the box is its frame and its fill; the rows report themselves
/// (`ListRow`).
pub(crate) fn list(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    selector: &'static str,
    state: &Entity<ListState<SampleListDelegate>>,
    width: Pixels,
    height: Pixels,
) -> Stateful<Div> {
    let mut list_info = info::data::list(state.read(cx).delegate().items.len(), resolved(cx));
    let focus = state.focus_handle(cx);
    let rows = list_with_bars(ui, id, state, cx);
    framed_rows(
        cx,
        id,
        &focus,
        [width, height],
        (rows, true),
        &mut list_info,
    )
    .info(ui, id, list_info)
    .self_start_dir(cx)
    .debug_selector(move || selector.into())
}

/// The rows of the Data page's checkable list: data, egui's showcase's
/// (`pages/data.rs`, `CHECK_ROWS`).
pub(crate) const CHECK_ROWS: [&str; 3] = ["Show hidden files", "Sort folders first", "Preview"];

/// The row of [`CHECK_ROWS`] that is disabled: the third, as egui's
/// showcase's.
pub(crate) const CHECK_ROW_DISABLED: usize = 2;

/// The checkable list's width: the showcase's layout choice, room for its
/// longest row, egui's showcase's (`pages/data.rs`, `CHECK_LIST_WIDTH`).
const CHECK_LIST_WIDTH: Pixels = px(240.);

/// The Data page's checkable list, `id`: a row of [`CHECK_ROWS`] each,
/// `checks` their boxes, `selected` the row selected, the row
/// [`CHECK_ROW_DISABLED`] disabled. A press on an enabled row's box hands
/// `on_check` the row and its new check and selects no row; a click
/// elsewhere on an enabled row hands `on_choose` the row (kde-more.md
/// K1007). The connector's `widgets::ListRow`s, checkable, in its
/// `widgets::ViewFrame`; the view takes no focus, so its rows are drawn as
/// a view's without it. The list and each row report themselves.
#[cfg(feature = "widgets")]
pub(crate) fn check_list(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    (checks, selected): ([bool; CHECK_ROWS.len()], Option<usize>),
    on_check: impl Fn(&(usize, bool), &mut Window, &mut App) + 'static,
    on_choose: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (on_check, on_choose) = (Rc::new(on_check), Rc::new(on_choose));
    let r = resolved(cx);
    let rows = CHECK_ROWS
        .into_iter()
        .zip(checks)
        .enumerate()
        .map(|(ix, (label, checked))| {
            let disabled = ix == CHECK_ROW_DISABLED;
            let chosen = !disabled && selected == Some(ix);
            let (on_check, on_choose) = (on_check.clone(), on_choose.clone());
            let row_id = format!("{id}-row-{ix}");
            widgets::ListRow::new((id, ix))
                .checked(checked)
                .disabled(disabled)
                .view_focused(false)
                .selected(chosen)
                .on_check(move |checked, window, cx| on_check(&(ix, *checked), window, cx))
                .child(label)
                .info(
                    ui,
                    SharedString::from(row_id.clone()),
                    info::data::check_row(r, label, checked, chosen, disabled),
                )
                .when(!disabled, |row| {
                    row.on_click(move |_, window, cx| on_choose(&ix, window, cx))
                })
                .debug_selector(move || row_id)
        });
    let ground = crate::support::page_ground(cx);
    let view = widgets::ViewFrame::new(SharedString::from(format!("{id}-view")))
        .when(ground.is_none(), widgets::ViewFrame::rows_cut)
        .when_some(ground, widgets::ViewFrame::ground)
        .children(rows);
    div()
        .w(CHECK_LIST_WIDTH)
        .child(view)
        .info(ui, id, info::data::check_list(CHECK_ROWS.len(), r))
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// Without `widgets` the checkable list is gpui-component's `ListItem`s
/// with their check icon, which draw no box apart from the row: a click on
/// an enabled row selects it and turns its check over.
#[cfg(not(feature = "widgets"))]
pub(crate) fn check_list(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    (checks, selected): ([bool; CHECK_ROWS.len()], Option<usize>),
    on_check: impl Fn(&(usize, bool), &mut Window, &mut App) + 'static,
    on_choose: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (on_check, on_choose) = (Rc::new(on_check), Rc::new(on_choose));
    let r = resolved(cx);
    let rows = CHECK_ROWS
        .into_iter()
        .zip(checks)
        .enumerate()
        .map(|(ix, (label, checked))| {
            let disabled = ix == CHECK_ROW_DISABLED;
            let chosen = !disabled && selected == Some(ix);
            let (on_check, on_choose) = (on_check.clone(), on_choose.clone());
            let row_id = format!("{id}-row-{ix}");
            ListItem::new((id, ix))
                .check_icon(IconName::Check)
                .confirmed(checked)
                .disabled(disabled)
                .selected(chosen)
                .when(!disabled, |row| {
                    row.on_click(move |_, window, cx| {
                        on_choose(&ix, window, cx);
                        on_check(&(ix, !checked), window, cx);
                    })
                })
                .child(label)
                .info(
                    ui,
                    SharedString::from(row_id.clone()),
                    info::data::check_row(r, label, checked, chosen, disabled),
                )
                .debug_selector(move || row_id)
        });
    div()
        .flex()
        .flex_col()
        .w(CHECK_LIST_WIDTH)
        .children(rows)
        .info(ui, id, info::data::check_list(CHECK_ROWS.len(), r))
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// A box `size` around `rows`, a list's or a tree's, which take the focus by
/// `focus`: the connector's `widgets::ViewFrame`, which runs the rows the
/// frame's full inner width, cut by its round corners: on the page's ground
/// (`ViewFrame::ground`), which the frame's corners are drawn over again;
/// without one, on official GPUI, only where `parts` alone draw (the List's
/// `ListRow`s, `ViewFrame::rows_cut`), a Tree's own square rows moved in
/// from them.
#[cfg(feature = "widgets")]
fn framed_rows(
    cx: &App,
    id: &'static str,
    focus: &gpui::FocusHandle,
    [width, height]: [Pixels; 2],
    (rows, parts): (impl IntoElement, bool),
    _: &mut WidgetInfo,
) -> Div {
    let ground = crate::support::page_ground(cx);
    div().w(width).h(height).child(
        widgets::ViewFrame::new(SharedString::from(format!("{id}-view")))
            .of_view(focus)
            .when(parts && ground.is_none(), widgets::ViewFrame::rows_cut)
            .when_some(ground, widgets::ViewFrame::ground)
            .size_full()
            .child(div().flex_1().min_h_0().w_full().child(rows)),
    )
}

/// A box `size` around `rows`, refined by `native_theme_gpui::geometry::list`.
#[cfg(not(feature = "widgets"))]
fn framed_rows(
    cx: &App,
    _: &'static str,
    _: &gpui::FocusHandle,
    [width, height]: [Pixels; 2],
    (rows, _): (impl IntoElement, bool),
    rows_info: &mut WidgetInfo,
) -> Div {
    native_info(
        div().w(width).h(height),
        cx,
        native_theme_gpui::geometry::list,
        "list",
        rows_info,
    )
    .child(rows)
}

/// The connector's scroll bars for a text area or the code editor, lying
/// over the editor's viewport at the side it places them, as gpui-base's own
/// do, through gpui-base's `set_scrollbar_renderer` (input/base/state.rs,
/// InputBaseState), the bars of the view that takes the focus by `focus`;
/// without the `widgets` feature none, which keeps gpui-base's. That side is
/// the right in either direction: placed at the left, gpui-base moves the
/// text off the bar's width while there is no bar too.
#[cfg(feature = "widgets")]
pub(crate) fn editor_scroll_bar(
    focus: gpui::FocusHandle,
) -> Option<gpui_base::input::EditorScrollbarRenderer> {
    use native_theme_gpui::widgets::ScrollBar;
    Some(Rc::new(move |context, _, _| {
        let vertical = matches!(
            context.axis(),
            gpui_base::ScrollbarAxis::Vertical | gpui_base::ScrollbarAxis::Both
        )
        .then(|| {
            ScrollBar::vertical(&context)
                .placement(context.placement())
                .of_view(&focus)
        });
        let horizontal = matches!(
            context.axis(),
            gpui_base::ScrollbarAxis::Horizontal | gpui_base::ScrollbarAxis::Both
        )
        .then(|| ScrollBar::horizontal(&context).of_view(&focus));
        div()
            .size_full()
            .children(vertical)
            .children(horizontal)
            .into_any_element()
    }))
}

/// Without the `widgets` feature, gpui-base's own bars.
#[cfg(not(feature = "widgets"))]
pub(crate) fn editor_scroll_bar(
    _: gpui::FocusHandle,
) -> Option<gpui_base::input::EditorScrollbarRenderer> {
    None
}

/// The `List` over `state`, with the connector's scroll bar on the list's
/// own handle in place of gpui-base's (`widgets::ScrollBars`), its current
/// row moved by the keys as a Qt view's (`support::list_key`, kde-more.md
/// K271, K275, K277): the List's Up and Down, Home, End, Page Up, Page
/// Down and Space, each with Control too, and Left and Right with Control
/// or without, which with no current row choose the first (K293, K349)
/// and with one do nothing; a press in it of
/// any button on no enabled row, on the empty part, a scroll bar or a
/// disabled row, keeps the current row and makes none current where none
/// is, as it gives the List the focus. All of it where the theme states a
/// Qt item view (`support::qt_list`); elsewhere the List takes its keys.
/// The bar and its handle are recorded where they are elements of the list
/// (`elements::part_observer`).
#[cfg(feature = "widgets")]
fn list_with_bars(
    ui: &Entity<InfoRegistry>,
    id: &'static str,
    state: &Entity<ListState<SampleListDelegate>>,
    cx: &App,
) -> AnyElement {
    use gpui_base::actions::{SelectDown, SelectUp};
    use native_theme_gpui::widgets::CurrentKey;
    let handle = state.read(cx).scroll_handle().clone();
    let bars = native_theme_gpui::widgets::ScrollBars::new(
        format!("{id}-scroll-bars"),
        List::new(state).scrollbar_visible(false),
    )
    .vertical(&handle)
    .of_view(&state.focus_handle(cx));
    let bars = match elements::part_observer(ui, id) {
        Some(observer) => bars.on_part_bounds(observer),
        None => bars,
    };
    if !crate::support::qt_list(cx) {
        return div().size_full().child(bars).into_any_element();
    }
    let on = |key: CurrentKey| {
        let list = state.downgrade();
        move |window: &mut Window, cx: &mut App| {
            let _ = list.update(cx, |list, cx| {
                crate::support::list_key(list, key, window, cx)
            });
            cx.stop_propagation();
        }
    };
    let (up, down, keyed) = (on(CurrentKey::Up), on(CurrentKey::Down), state.downgrade());
    let (escaped, escape_focus) = (state.downgrade(), state.focus_handle(cx));
    let pressed = state.downgrade();
    // Any key the List receives with the focus, a lone modifier pressed too,
    // ends the wait a press started (`support::end_list_wait`, kde-more.md
    // K363); a modifier let go of, as after a Control+click, does not
    // (probe G4, K444: 5 of 5 releases left the wait running).
    let (typed, typed_alone) = (state.downgrade(), state.downgrade());
    let (focus, alone_focus) = (state.focus_handle(cx), state.focus_handle(cx));
    let held = std::rc::Rc::new(std::cell::Cell::new(gpui::Modifiers::none()));
    let pressed_held = held.clone();
    // Painted after the List, whose layout has then clamped its scroll: a
    // scroll since the wait last saw it ends the wait
    // (`support::list_drawn`).
    let drawn = state.downgrade();
    let seen = gpui::canvas(
        |_, _, _| {},
        move |_, (), window, cx| {
            let scale = window.scale_factor();
            let _ = drawn.update(cx, |list, _| crate::support::list_drawn(list, scale));
        },
    )
    .absolute()
    .size_0();
    div()
        .size_full()
        .child(bars)
        .child(seen)
        .capture_key_down(move |event: &gpui::KeyDownEvent, window, cx| {
            // Tab and Shift+Tab take the focus out of the List, the
            // window's keys, not the List's; Ctrl+Tab is the List's.
            let m = event.keystroke.modifiers;
            let leaves = event.keystroke.key == "tab" && !m.control && !m.alt && !m.platform;
            if !leaves && focus.contains_focused(window, cx) {
                let _ = typed.update(cx, |list, _| crate::support::end_list_wait(list));
            }
        })
        .on_modifiers_changed(move |event: &gpui::ModifiersChangedEvent, window, cx| {
            let before = held.replace(event.modifiers);
            let added = crate::support::modifier_added(before, event.modifiers);
            if added && alone_focus.contains_focused(window, cx) {
                let _ = typed_alone.update(cx, |list, _| crate::support::end_list_wait(list));
            }
        })
        .capture_action(move |_: &SelectUp, window, cx| up(window, cx))
        .capture_action(move |_: &SelectDown, window, cx| down(window, cx))
        // Escape changes neither the current row nor the selection, and
        // the List keeps the focus, as KDE's views do (kde-more.md
        // K381), where the List clears its selection
        // (`ListState::on_action_cancel`); the delegate keeps it
        // (`SampleListDelegate::escaping`), and Escape goes on to what holds
        // the List, as the List lets it: a dialog round it closes, as KDE's
        // does (probe G5, K445: 27 of 27, the current row and the
        // selection kept).
        .capture_action(move |_: &gpui_base::actions::Cancel, window, cx| {
            if !escape_focus.contains_focused(window, cx) {
                return;
            }
            let _ = escaped.update(cx, |list, _| {
                if list.selected_index().is_some() {
                    list.delegate_mut().escaping = true;
                }
            });
        })
        .on_key_down(move |event: &gpui::KeyDownEvent, window, cx| {
            let stroke = &event.keystroke;
            let m = stroke.modifiers;
            if m.shift || m.alt {
                return;
            }
            let control = m.secondary(cx);
            let key = match (stroke.key.as_str(), control) {
                ("home", false) => CurrentKey::Home,
                ("end", false) => CurrentKey::End,
                ("pageup", false) => CurrentKey::PageUp,
                ("pagedown", false) => CurrentKey::PageDown,
                ("space", false) => CurrentKey::Space,
                ("space", true) => CurrentKey::ControlSpace,
                ("left", false) => CurrentKey::Left,
                ("right", false) => CurrentKey::Right,
                ("up", true) => CurrentKey::ControlUp,
                ("down", true) => CurrentKey::ControlDown,
                ("left", true) => CurrentKey::ControlLeft,
                ("right", true) => CurrentKey::ControlRight,
                ("home", true) => CurrentKey::ControlHome,
                ("end", true) => CurrentKey::ControlEnd,
                ("pageup", true) => CurrentKey::ControlPageUp,
                ("pagedown", true) => CurrentKey::ControlPageDown,
                _ => return,
            };
            let _ = keyed.update(cx, |list, cx| {
                crate::support::list_key(list, key, window, cx)
            });
            cx.stop_propagation();
        })
        .capture_any_mouse_down(move |event: &gpui::MouseDownEvent, _, cx| {
            pressed_held.set(event.modifiers);
            let _ = pressed.update(cx, |list, cx| {
                list.delegate_mut().current.pressed();
                crate::support::list_pressed(list, event, cx);
            });
        })
        .into_any_element()
}

/// The `List` over `state`, with gpui-base's scroll bar.
#[cfg(not(feature = "widgets"))]
fn list_with_bars(
    _: &Entity<InfoRegistry>,
    _: &'static str,
    state: &Entity<ListState<SampleListDelegate>>,
    _: &App,
) -> impl IntoElement {
    List::new(state)
}

/// What a `ListItem` row is marked as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ListRowState {
    Idle,
    Selected,
    /// Right-clicked and not selected: the `selection` outline and no fill
    /// (list/list_item.rs:268-277).
    RightClicked,
    /// Selected and right-clicked: the selected fill with the outline over
    /// it (list/list_item.rs:260-277).
    SelectedRightClicked,
}

impl ListRowState {
    fn of(selected: bool, right_clicked: bool) -> Self {
        match (selected, right_clicked) {
            (true, true) => Self::SelectedRightClicked,
            (false, true) => Self::RightClicked,
            (true, false) => Self::Selected,
            (false, false) => Self::Idle,
        }
    }
}

/// Row `ix` of a List, reading `label`: a `ListItem` refined by
/// `geometry::list_item`, its info id and debug selector `{prefix}-{ix}`.
///
/// The List marks a row selected or right-clicked after the delegate built
/// it (list/list.rs, `ListState::render_list_item`), so the row builds its
/// `ListItem` and its info only as it renders, from what it was marked.
#[derive(IntoElement)]
pub(crate) struct ListRow {
    ui: Entity<InfoRegistry>,
    prefix: &'static str,
    ix: usize,
    label: SharedString,
    selected: bool,
    right_clicked: bool,
    /// Whether the row is disabled (`disabled`).
    disabled: bool,
    /// Whether the row is the List's first and its last: there its fill meets
    /// the frame (`at_edges`).
    edges: [bool; 2],
    /// Whether the List has not the focus (`view_focused`).
    #[cfg(feature = "widgets")]
    unfocused: bool,
    /// Whether the row is the List's current one (`current`).
    #[cfg(feature = "widgets")]
    current: bool,
    /// What a press on the row does (`on_press`).
    #[cfg(feature = "widgets")]
    on_press: Option<RowPress>,
    /// What a release over the row does (`on_release`).
    #[cfg(feature = "widgets")]
    on_release: Option<RowRelease>,
}

/// What a press on a [`ListRow`] does: whether the row took it, the List
/// then getting none.
#[cfg(feature = "widgets")]
pub(crate) type RowPress = Rc<dyn Fn(&gpui::MouseDownEvent, &mut Window, &mut App) -> bool>;

/// What a release over a [`ListRow`] does, before the List hears it.
#[cfg(feature = "widgets")]
pub(crate) type RowRelease = Rc<dyn Fn(&gpui::MouseUpEvent, &mut Window, &mut App)>;

impl ListRow {
    pub(crate) fn new(
        ui: &Entity<InfoRegistry>,
        prefix: &'static str,
        ix: usize,
        label: SharedString,
    ) -> Self {
        Self {
            ui: ui.clone(),
            prefix,
            ix,
            label,
            selected: false,
            right_clicked: false,
            disabled: false,
            edges: [false; 2],
            #[cfg(feature = "widgets")]
            unfocused: false,
            #[cfg(feature = "widgets")]
            current: false,
            #[cfg(feature = "widgets")]
            on_press: None,
            #[cfg(feature = "widgets")]
            on_release: None,
        }
    }

    /// What a press on the row does, before the List's own press: where
    /// `pressed` says it took it, the List gets none.
    #[cfg(feature = "widgets")]
    pub(crate) fn on_press(mut self, pressed: RowPress) -> Self {
        self.on_press = Some(pressed);
        self
    }

    /// What a release over the row does, before the List hears it.
    #[cfg(feature = "widgets")]
    pub(crate) fn on_release(mut self, released: RowRelease) -> Self {
        self.on_release = Some(released);
        self
    }

    /// Whether the List has the focus: without it a row the connector's
    /// `widgets::ListRow` draws is drawn as such a view's
    /// (`ListRow::view_focused` there).
    #[cfg(feature = "widgets")]
    pub(crate) fn view_focused(mut self, focused: bool) -> Self {
        self.unfocused = !focused;
        self
    }

    /// Whether the row is the List's current one, which the connector's
    /// `widgets::ListRow` frames in a focused List (`ListRow::current`
    /// there).
    #[cfg(feature = "widgets")]
    pub(crate) fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// The row as the List's `first` and its `last`: its fill is rounded by
    /// the frame's inner radius (`list.container(NONE)`'s corner radius less
    /// its stroke width) on its top corners where it is the first and
    /// on its bottom ones where it is the last, where it meets
    /// `geometry::list`'s frame, as the egui and iced Basic lists round
    /// theirs. GPUI Fast clips the frame's children to its curved padding
    /// edge (gpui-fast 0.1.15 src/fast/rounded_clip.rs:68-104); official
    /// GPUI clips them to rectangles (gpui-pre 0.3.12
    /// src/window.rs:2453-2461, ContentMask), so there `widgets::ViewFrame`
    /// has the row's highlight cut its fill by that edge, a row scrolled
    /// half past a round corner too.
    pub(crate) fn at_edges(mut self, first: bool, last: bool) -> Self {
        self.edges = [first, last];
        self
    }

    /// Whether the row is disabled: drawn at `DISABLED`, never selected
    /// (kde-more.md K275 (1)), and a press on it, which the List would
    /// select, taken by `on_press` with or without Control.
    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for ListRow {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected && !self.disabled;
        self
    }
    fn is_selected(&self) -> bool {
        self.selected
    }
    fn secondary_selected(mut self, selected: bool) -> Self {
        self.right_clicked = selected;
        self
    }
}

/// The group a list row's label takes its hover colour from.
const LIST_ROW_GROUP: &str = "list-row";

/// The colour a List or Tree row under the pointer letters its label in:
/// `list.item_label(HOVER).color`, where a rule states it for `HOVER`, with
/// its config line recorded in `row_info`. The ListItem's own hover sets its
/// fill alone, inside render (list/list_item.rs:243), so the label takes the
/// colour from the row's group hover (`row_label`). `None` on a selected
/// row, which does not hover (:240-241), and where no native theme is
/// installed.
fn list_hover_text(cx: &App, selected: bool, row_info: &mut WidgetInfo) -> Option<Hsla> {
    let hover_text = (!selected)
        .then(|| {
            value(cx, |r| {
                native_theme_gpui::state_text_color_of(&r.list.item_label(WidgetState::HOVER))
            })
        })
        .flatten()
        .flatten();
    if hover_text.is_some() {
        *row_info = std::mem::take(row_info).config(
            "hovered text",
            "list.item_label(HOVER).color, which the showcase sets on the label while the row is hovered",
        );
    }
    hover_text
}

/// The outline a List or Tree row under the pointer is edged in:
/// `list.highlight(HOVER)`'s stroke, where `shown`, a rule states it for
/// `HOVER` and its width is above 0, with its colour claim and config line
/// recorded in `row_info`. A ListItem's own hover sets its fill alone
/// (list/list_item.rs:229-235), so the outline is a box of the showcase's
/// over the row ([`hover_edge`]). `None` where no native theme is installed.
fn list_hover_edge(cx: &App, shown: bool, row_info: &mut WidgetInfo) -> Option<(Hsla, Pixels)> {
    use native_theme_gpui::state_stroke_color_of;
    let r = resolved(cx)?;
    if let Some(text) = info::state_stroke_unmapped(
        &r.list.highlight(WidgetState::HOVER),
        "list.highlight(HOVER).stroke",
        "hover",
        "a hovered row has no outline, as a ListItem's own hover sets its fill alone (list/list_item.rs:229-235)",
    )
    .filter(|_| shown)
    {
        *row_info = std::mem::take(row_info).config("hovered edge", text);
    }
    let width = info::stroke_width_of(&r.list.highlight(WidgetState::HOVER))?;
    let claim = info::edge_claim(
        "hovered edge",
        "list.highlight(HOVER).stroke.color",
        state_stroke_color_of(&r.list.highlight(WidgetState::HOVER)).filter(|_| shown),
        Some(width),
        "showcase",
    )?;
    let edge = claim.value;
    *row_info = std::mem::take(row_info)
        .color(claim)
        .config(
            "hovered edge",
            format!(
                "list.highlight(HOVER).stroke, {}px, a box the showcase lays over the row while it is hovered, on the shape of its hover fill",
                info::px_text(width)
            ),
        );
    Some((edge, px(width)))
}

/// A box laid over the whole of a row in `group`, for the row's last child:
/// `width` wide, transparent at rest (upstream's own `transparent` token, as
/// `combo_surface` takes it) and edged `edge` while the group is under the
/// pointer. Its group-hover style gives it a `Normal` hitbox, which leaves
/// the row's own mouse handling alone (`combo_surface`).
fn hover_edge(cx: &App, edge: Hsla, width: Pixels, group: &'static str) -> Div {
    div()
        .absolute()
        .inset_0()
        .border(width)
        .border_color(cx.theme().transparent)
        .group_hover(group, move |style| style.border_color(edge))
}

/// A Tree row's `ListItem` after `geometry::list_item` (a List row's is
/// lettered and kept clear alike, by `ListRow::render`): lettered by
/// `selected_text` where the row is selected, clear of the scrollbar its view
/// lays over the rows, inset in the row's rectangle by `row_box`
/// ([`RowBox`]), and the `LIST_ROW_GROUP` its label's hover colour follows.
/// The item is the row's only box (`tree_row`), so the gutter is its own
/// right margin, the highlight's added to it.
///
/// Clear of the scrollbar where the theme's is not an overlay: the List and
/// the Tree draw their bar over their rows (list/list.rs, `List::render`;
/// tree.rs, `RenderOnce for Tree`), where a scrollbar that is not an overlay
/// takes the room beside them (`scrollbar.overlay_mode`, its `groove_width`).
fn list_row_item(
    item: ListItem,
    cx: &App,
    selected_text: Option<&StyleRefinement>,
    row_box: Option<RowBox>,
) -> ListItem {
    let gutter = list_gutter(cx);
    refined(item, selected_text)
        .when_some(gutter, |item, gutter| item.mr(gutter))
        .when_some(row_box, |item, b| b.inset(item, gutter))
        .group(LIST_ROW_GROUP)
}

/// A List or Tree row's label, reading `label`, lettered in `hover_text`
/// while its row (`LIST_ROW_GROUP`) is under the pointer. The self-tests
/// read the colour it is laid out in through [`probed_label`].
///
/// Plain text, not a Label: `Label::render` paints foreground on its own
/// element (label.rs:244) over the list font the row carries. It has an id
/// because a text takes its colour as it is laid out, and in layout the
/// group hover is known only from the hover state an element with an id
/// keeps between frames: the group's hitbox is made in paint (gpui
/// src/elements/div.rs, `Interactivity::compute_style_internal` and
/// `GroupHitboxes`), so a label without an id is laid out unhovered.
fn row_label(label: impl IntoElement, hover_text: Option<Hsla>) -> Stateful<Div> {
    div()
        .id("label")
        .child(label)
        .when_some(hover_text, |label, text| {
            label.group_hover(LIST_ROW_GROUP, move |style| style.text_color(text))
        })
}

/// `label`, the row `id`'s, recording the colour its text is laid out in
/// for the self-tests (`elements::label_probe`).
#[cfg(test)]
fn probed_label(label: Stateful<Div>, ui: &Entity<InfoRegistry>, id: &str) -> Stateful<Div> {
    label.child(crate::elements::label_probe(ui, id.to_string()))
}

/// The room a List's or a Tree's row leaves for the scrollbar: its groove,
/// `scrollbar.track(NONE; orientation=Vertical).min_size[0]`, where the
/// theme's scrollbar is not an overlay (`native_theme_gpui::geometry::scrollbar_gutter`'s
/// width); `None` for an overlay, where the theme states no groove width, or
/// before `apply` ran. At the right in either layout direction: gpui-base
/// lays its vertical bar there.
fn list_gutter(cx: &App) -> Option<Pixels> {
    value(cx, |r| {
        (!r.scrollbar.overlay_mode)
            .then(|| native_theme_gpui::scrollbar_groove_width(r).ok().map(px))
            .flatten()
    })
    .flatten()
}

/// The room a List's row leaves for the scrollbar: none with the `widgets`
/// feature, where the List's bar is the connector's, which takes a strip of
/// its own (`list_with_bars`); `list_gutter` without it.
fn list_row_gutter(cx: &App) -> Option<Pixels> {
    if cfg!(feature = "widgets") {
        None
    } else {
        list_gutter(cx)
    }
}

/// The inner radius of `native_theme_gpui::geometry::list`'s frame under `r`:
/// `list.container(NONE)`'s corner radius less its stroke width, none below
/// zero; `None` where the theme states either in no form gpui can take. A
/// fill where a row meets the frame is rounded by it on the corners it meets
/// (`ListRow::at_edges`), as [`list_inner_radius`] rounds it on the 0.7.2
/// model.
pub(crate) fn list_inner_radius(r: &native_theme::ResolvedTheme) -> Option<Pixels> {
    let container = r.list.container(WidgetState::NONE);
    let radius = info::radius_of(&container)?;
    let width = info::stroke_width_of(&container)?;
    Some(px((radius - width).max(0.0)))
}

/// How a List or a Tree row's `ListItem` lies in the row's rectangle under the
/// installed 0.8.0 theme (0.8.0 spec §5, the list's `row` and `highlight`: a
/// connector draws `highlight` inset by its margin). gpui-component's
/// `ListItem` paints a hovered and a selected row's fill over its whole box
/// (list/list_item.rs, `RenderOnce for ListItem`), so its box is the
/// highlight: inset from the row's rectangle by
/// `list.highlight(<state>).margin` on each side the theme states it, and
/// rounded by `list.highlight(<state>).corners` where stated, the state
/// `SELECTED` on a selected row and `HOVER` on another, which only the
/// pointer fills. The content keeps `list.row(NONE)`'s stated padding from
/// the rectangle, so on a side with a margin the box is padded by that
/// padding less the margin, and it is that much lower than
/// `list.row(NONE).min_size[1]`, which `geometry::list_item` gives it. Its
/// sides are physical, as [`padded`]'s are.
struct RowBox {
    margin: [Option<f32>; 4],
    padding: [Option<f32>; 4],
    height: Option<f32>,
    text_scale: f32,
    corners: Option<f32>,
}

impl RowBox {
    fn of(r: &native_theme::ResolvedTheme, selected: bool) -> Self {
        use native_theme::PartStated;
        let state = if selected {
            WidgetState::SELECTED
        } else {
            WidgetState::HOVER
        };
        let highlight = r.list.highlight(state);
        let side = |bit: PartStated, v: f32| highlight.stated.contains(bit).then_some(v);
        let m = &highlight.margin;
        let margin = [
            side(PartStated::MARGIN_TOP, m.top),
            side(PartStated::MARGIN_RIGHT, m.right),
            side(PartStated::MARGIN_BOTTOM, m.bottom),
            side(PartStated::MARGIN_LEFT, m.left),
        ];
        let row = r.list.row(WidgetState::NONE);
        let [pt, pr, pb, pl] = native_theme_gpui::padding_of(&row);
        let [mt, mr, mb, ml] = margin;
        let less = |p: Option<f32>, m: Option<f32>| p.zip(m).map(|(p, m)| (p - m).max(0.0));
        let vertical: f32 = mt.into_iter().chain(mb).sum();
        Self {
            margin,
            padding: [less(pt, mt), less(pr, mr), less(pb, mb), less(pl, ml)],
            height: row.min_size[1]
                .filter(|_| mt.is_some() || mb.is_some())
                .map(|height| (height - vertical).max(0.0)),
            text_scale: r.context.text_scale,
            corners: info::radius_of(&highlight),
        }
    }

    /// `item`, a row's `ListItem` after `geometry::list_item`, inset and
    /// rounded so in the row's rectangle, and clear of `gutter` beside it
    /// where the item is the row's only box ([`list_row_item`]): the
    /// right margin is the gutter and the highlight's together.
    fn inset(&self, item: ListItem, gutter: Option<Pixels>) -> ListItem {
        let [mt, _, mb, ml] = self.margin.map(|m| m.map(px));
        let mr = match (self.margin[1], gutter) {
            (Some(m), Some(gutter)) => Some(px(m + f32::from(gutter))),
            (m, gutter) => m.map(px).or(gutter),
        };
        let [pt, pr, pb, pl] = self.padding.map(|p| p.map(px));
        item.when_some(mt, |item, m| item.mt(m))
            .when_some(mr, |item, m| item.mr(m))
            .when_some(mb, |item, m| item.mb(m))
            .when_some(ml, |item, m| item.ml(m))
            .when_some(pt, |item, p| item.pt(p))
            .when_some(pr, |item, p| item.pr(p))
            .when_some(pb, |item, p| item.pb(p))
            .when_some(pl, |item, p| item.pl(p))
            .when_some(self.height.map(px), |item, height| {
                if self.text_scale <= 1.0 {
                    item.h(height)
                } else {
                    item.min_h(height)
                }
            })
            .when_some(self.corners.map(px), |item, corners| item.rounded(corners))
    }
}

/// Whether `r` states a shape of its own for a selected row's highlight,
/// corners or a margin ([`RowBox`]): each row of a run of selected ones then
/// stands apart, and `ListItem::selected_neighbors`, which draws the run as
/// one block, would square the stated corners (list/list_item.rs,
/// `RenderOnce for ListItem`).
pub(crate) fn selected_row_shaped(r: &native_theme::ResolvedTheme) -> bool {
    let row = RowBox::of(r, true);
    row.corners.is_some() || row.margin.iter().any(Option::is_some)
}

#[cfg(feature = "widgets")]
impl ListRow {
    /// The row as `native_theme_gpui::widgets::ListRow` draws it under the
    /// installed 0.8.0 theme, an odd row marked alternate where the theme
    /// alternates rows (`widgets::TableParts::stripes`); `Err` with the row
    /// where no theme is installed, which then is a `ListItem`.
    fn native(self, cx: &App) -> Result<Stateful<Div>, Self> {
        let Some(r) = resolved(cx) else {
            return Err(self);
        };
        let alternates =
            native_theme_gpui::widgets::TableParts::of(cx, gpui_component::Size::default())
                .stripes();
        let alternate = alternates && !self.ix.is_multiple_of(2);
        let id = format!("{}-{}", self.prefix, self.ix);
        let state = ListRowState::of(self.selected, self.right_clicked);
        let row_info = info::data::native_list_row(
            r,
            &self.label,
            state,
            alternate,
            self.unfocused,
            self.current,
            self.disabled,
        );
        // The text in a box of its own extent, which the layout dump records
        // where the row is one of the list's (`elements::list_row_text`).
        let text = div().relative().child(self.label).children(
            elements::list_row_text(self.prefix, self.ix)
                .map(|listed| elements::record(&self.ui, listed)),
        );
        let label = h_row(cx).child(text);
        #[cfg(test)]
        let label = label.child(crate::elements::label_probe(&self.ui, id.clone()));
        let mut row = native_theme_gpui::widgets::ListRow::new(SharedString::from(id.clone()))
            .alternate(alternate)
            .striped(alternates)
            .view_focused(!self.unfocused)
            .current(self.current)
            .selected(self.selected)
            .disabled(self.disabled)
            .secondary_selected(self.right_clicked)
            .child(label);
        // Rounded where it meets the frame, as `at_edges` says; the row's
        // highlight takes the corners where it reaches them.
        let [first, last] = self.edges;
        if let Some(inner) = list_inner_radius(r) {
            if first {
                row = row.rounded_tl(inner).rounded_tr(inner);
            }
            if last {
                row = row.rounded_bl(inner).rounded_br(inner);
            }
        }
        // A press the row takes itself gets no click from the List, which
        // would select the row: the List's listeners lie on the row's
        // parent, so the row hears the press first as it bubbles. A scroll
        // bar floating over the row hears it before the row and keeps it.
        let (on_press, on_release) = (self.on_press, self.on_release);
        Ok(div()
            .flex()
            .flex_col()
            .child(row)
            .info(&self.ui, SharedString::from(id.clone()), row_info)
            .w_full()
            .when_some(on_press, |row, pressed| {
                row.on_any_mouse_down(move |event, window, cx| {
                    if pressed(event, window, cx) {
                        cx.stop_propagation();
                    }
                })
            })
            .when_some(on_release, |row, released| {
                row.capture_any_mouse_up(move |event, window, cx| released(event, window, cx))
            })
            .debug_selector(move || id))
    }
}

impl RenderOnce for ListRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        #[cfg(feature = "widgets")]
        let this = match self.native(cx) {
            Ok(row) => return row,
            Err(this) => this,
        };
        #[cfg(not(feature = "widgets"))]
        let this = self;
        this.into_list_item(cx)
    }
}

impl ListRow {
    /// The row as a `ListItem` refined by `geometry::list_item`.
    fn into_list_item(self, cx: &App) -> Stateful<Div> {
        let id = format!("{}-{}", self.prefix, self.ix);
        let state = ListRowState::of(self.selected, self.right_clicked);
        let styled = applies(cx, native_theme_gpui::geometry::list_item);
        let mut row_info =
            info::data::list_row(cx.theme(), &self.label, state, styled, list_row_gutter(cx));
        // A selected row's text in `list.item_label(SELECTED).color`, over
        // the list font's colour `native_theme_gpui::geometry::list_item` gives every row:
        // the row refines itself with its style after its own `foreground`
        // (list/list_item.rs, `RenderOnce for ListItem`).
        let selected_text = if self.selected {
            info::native_value(
                cx,
                native_theme_gpui::geometry::list_item_selected,
                "list_item_selected",
                &mut row_info,
            )
        } else {
            None
        };
        // Not on a right-clicked row, which does not hover either
        // (list/list_item.rs, `ListItem::render`).
        let hover_text = (!self.right_clicked)
            .then(|| list_hover_text(cx, self.selected, &mut row_info))
            .flatten();
        let edge = list_hover_edge(cx, !self.selected && !self.right_clicked, &mut row_info);
        let inner = value(cx, list_inner_radius).flatten();
        let row_box = value(cx, |r| RowBox::of(r, self.selected));
        let corners = row_box.as_ref().and_then(|b| b.corners).map(px);
        let [first, last] = self.edges;
        let item = native_info(
            ListItem::new(SharedString::from(id.clone())).disabled(self.disabled),
            cx,
            native_theme_gpui::geometry::list_item,
            "list_item",
            &mut row_info,
        )
        // Clear of the scrollbar by the row's rectangle ([`list_row_item`]'s
        // gutter, below), the row's own box inside it.
        .map(|item| refined(item, selected_text.as_ref()).group(LIST_ROW_GROUP))
        .when_some(inner.filter(|_| first), |item, r| {
            item.rounded_tl(r).rounded_tr(r)
        })
        .when_some(inner.filter(|_| last), |item, r| {
            item.rounded_bl(r).rounded_br(r)
        })
        .when_some(row_box, |item, b| b.inset(item, None))
        // The outline on the row's corners: `ListItem` puts the suffix into
        // its `relative()` root (list/list_item.rs, `RenderOnce for
        // ListItem`), as upstream lays a right-clicked row's outline.
        .when_some(edge, |item, (edge, width)| {
            item.suffix(move |_window, cx| {
                hover_edge(cx, edge, width, LIST_ROW_GROUP)
                    .when_some(inner.filter(|_| first), |b, r| {
                        b.rounded_tl(r).rounded_tr(r)
                    })
                    .when_some(inner.filter(|_| last), |b, r| b.rounded_bl(r).rounded_br(r))
                    .when_some(corners, |b, r| b.rounded(r))
            })
        })
        .child({
            // The text in a box of its own extent, which the layout dump
            // records where the row is one of the list's
            // (`elements::list_row_text`): in a flex row, so it is as wide
            // as its text, not the row.
            let text = div().relative().child(self.label).children(
                elements::list_row_text(self.prefix, self.ix)
                    .map(|listed| elements::record(&self.ui, listed)),
            );
            let label = row_label(h_row(cx).child(text), hover_text);
            #[cfg(test)]
            let label = probed_label(label, &self.ui, &id);
            label
        })
        .selected(self.selected)
        .secondary_selected(self.right_clicked);
        // The row's rectangle, clear of the scrollbar as [`list_row_item`]
        // keeps a Tree row, which the item lies in inset by the highlight's
        // margin ([`RowBox`]): a flex column, whose item keeps its margins
        // inside it.
        div()
            .flex()
            .flex_col()
            .when_some(list_row_gutter(cx), |row, gutter| row.mr(gutter))
            .child(item)
            .info(&self.ui, SharedString::from(id.clone()), row_info)
            .w_full()
            .debug_selector(move || id)
    }
}

/// A box `width` by `height` around the Tree over `state`, refined by
/// `native_theme_gpui::geometry::list`, which frames it and fills it with
/// `list.container(NONE).fill`. A tree is a list view and the model gives it
/// no theme of its own, so its frame and fill are the list's; the rows
/// report themselves (`tree_row`).
pub(crate) fn tree(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<TreeState>,
    [width, height]: [Pixels; 2],
    icons: TreeIcons,
) -> Stateful<Div> {
    let mut tree_info = info::data::tree(resolved(cx));
    let rows = ui.clone();
    let focus = state.focus_handle(cx);
    let view = focus.clone();
    let places = tree_places(state, cx);
    let tree = Tree::new(state, move |ix, entry, selected, window, cx| {
        let id = format!("data-tree-row-{ix}");
        let focused = window.is_window_active() && view.contains_focused(window, cx);
        let label = entry.item().label.clone();
        let icon = Some(icons.of(entry));
        let place = places.get(ix).copied();
        tree_row(&rows, cx, id, label, (selected, focused, place), icon)
    });
    framed_rows(
        cx,
        id,
        &focus,
        [width, height],
        (tree, false),
        &mut tree_info,
    )
    .info(ui, id, tree_info)
    .self_start_dir(cx)
    .debug_selector(|| TREE_DEMO.into())
}

/// Where a Tree's row stands in its tree, which the connector's row lays its
/// indentation and its arrow by; nothing without the `widgets` feature.
#[cfg(feature = "widgets")]
type TreeAt = widgets::TreePlace;
#[cfg(not(feature = "widgets"))]
type TreeAt = ();

/// The places of `state`'s rows, in their order.
#[cfg(feature = "widgets")]
fn tree_places(state: &Entity<TreeState>, cx: &App) -> Vec<TreeAt> {
    TreeAt::all(state.read(cx))
}

/// None: no row is drawn by one.
#[cfg(not(feature = "widgets"))]
fn tree_places(_: &Entity<TreeState>, _: &App) -> Vec<TreeAt> {
    Vec::new()
}

/// The Tree's row `id`, reading `label`, `selected` or not, in a Tree with
/// the focus or not, standing in it at the place given (`kit_row`).
///
/// The Tree marks a row right-clicked only after its closure built it
/// (tree.rs, `RenderOnce for Tree`), and gives the closure no way to learn
/// it, so unlike a List row's this label and outline cannot leave out a
/// right-clicked row, which does not hover. With the `widgets` feature the
/// row is the connector's own ([`native_tree_row`]), whose hovered fill,
/// outline and label colour belong together on such a row too.
///
/// `icon` stands before the label, and is left out where the chosen icon
/// theme has none.
fn tree_row(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: String,
    label: SharedString,
    (selected, focused, place): (bool, bool, Option<TreeAt>),
    icon: Option<&SampleIcon>,
) -> ListItem {
    let noted = |row_info: WidgetInfo| match icon {
        Some(icon) => row_info.instance("icon", icon.note("the row shows its label alone")),
        None => row_info.instance("icon", "none: this sample's rows are their labels alone"),
    };
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        let row_info = info::data::native_tree_row(r, &label, selected, !focused, list_gutter(cx));
        return native_tree_row(
            ui,
            cx,
            id,
            noted(row_info),
            label,
            (selected, focused, place),
            icon.and_then(SampleIcon::glyph),
        );
    }
    #[cfg(not(feature = "widgets"))]
    let _ = (focused, place);
    let styled = applies(cx, native_theme_gpui::geometry::list_item);
    let row_info = info::data::tree_row(cx.theme(), &label, selected, styled, list_gutter(cx));
    let state = ListRowState::of(selected, false);
    let gap = value(cx, |r| r.list.icon_text_gap).flatten().map(px);
    let size = value(cx, |r| r.list.icon_size)
        .flatten()
        .map(|side| Size::Size(px(side)));
    let drawn = icon.and_then(|icon| icon.glyph_at(size.as_ref()));
    let row_info = if drawn.is_some() {
        info::data::tree_row_icon(row_info, resolved(cx))
    } else {
        row_info
    };
    let [icon_place, label_place] = ["icon", "label"].map(|part| format!("{id}-{part}"));
    let content = h_row(cx)
        // The space a ListItem lays between its own parts
        // (list/list_item.rs, `ListItem::render`), as the connector's row
        // keeps where the theme states none.
        .gap_x_1()
        .when_some(gap, |row, gap| row.gap_x(gap))
        .children(drawn.map(|drawn| {
            div()
                .flex_none()
                .debug_selector(move || icon_place)
                .child(drawn)
        }))
        .child(div().debug_selector(move || label_place).child(label));
    kit_row(ui, cx, id, noted(row_info), content, state)
}

/// The icons of the Tree's rows, of the chosen icon theme: a closed folder's,
/// an open one's and a file's.
pub(crate) struct TreeIcons {
    pub folder: SampleIcon,
    pub open: SampleIcon,
    pub file: SampleIcon,
}

impl TreeIcons {
    /// The icon of `entry`.
    fn of(&self, entry: &gpui_component::tree::TreeEntry) -> &SampleIcon {
        match (entry.is_folder(), entry.is_expanded()) {
            (true, true) => &self.open,
            (true, false) => &self.folder,
            (false, _) => &self.file,
        }
    }
}

/// A Tree row as `native_theme_gpui::widgets::ListRow` draws it under the
/// installed theme, in the `ListItem` the Tree takes (`ListItem::from`),
/// clear of the scrollbar the Tree lays over its rows, with its info target
/// in the item's suffix as [`kit_row`]'s is.
#[cfg(feature = "widgets")]
fn native_tree_row(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: String,
    row_info: WidgetInfo,
    label: SharedString,
    (selected, focused, place): (bool, bool, Option<TreeAt>),
    icon: Option<Glyph>,
) -> ListItem {
    let label = h_row(cx).child(label);
    #[cfg(test)]
    let label = label.child(crate::elements::label_probe(ui, id.clone()));
    let row = native_theme_gpui::widgets::ListRow::new(SharedString::from(id.clone()))
        .selected(selected)
        .view_focused(focused)
        .child(label);
    let row = match icon {
        Some(Glyph::Svg(icon)) => row.icon(*icon),
        Some(raster @ Glyph::Raster(..)) => row.icon(raster.into_any_element()),
        None => row,
    };
    let row = match place {
        Some(place) => row.tree(place),
        None => row,
    };
    let ui = ui.clone();
    ListItem::from(row)
        .when_some(list_gutter(cx), |item, gutter| item.mr(gutter))
        .suffix(move |_window, _cx| {
            let id = id.clone();
            div()
                .info(&ui, SharedString::from(id.clone()), row_info.clone())
                .absolute()
                .inset_0()
                .debug_selector(move || id)
        })
}

/// The row `id` of gpui-component's own Tree or List, holding `label`,
/// marked `state`, which reports `row_info`: a `ListItem` refined by
/// `geometry::list_item` and laid out as a List's row is (`list_row_item`,
/// `row_label`).
///
/// `Tree::new` takes a closure that returns the `ListItem` itself and wraps
/// it in a box of its own (gpui-component tree.rs:42-45, 116-125), so nothing
/// can be put around the row. Its info target is its suffix instead:
/// `ListItem` puts the suffix straight into its root, which is `relative()`
/// (list/list_item.rs:212, 269), so an absolute box there covers the
/// item's box, and reaching out by the highlight's margin ([`RowBox`])
/// the row's rectangle. It takes no pointer from the row: an ordinary hitbox blocks
/// nothing under it.
fn kit_row(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: String,
    mut row_info: WidgetInfo,
    label: impl IntoElement,
    state: ListRowState,
) -> ListItem {
    let selected = matches!(
        state,
        ListRowState::Selected | ListRowState::SelectedRightClicked
    );
    let hovers = state == ListRowState::Idle;
    // As a List row's: a selected row's text in
    // `list.item_label(SELECTED).color`, a hovered one's in
    // `list.item_label(HOVER).color`.
    let selected_text = if selected {
        info::native_value(
            cx,
            native_theme_gpui::geometry::list_item_selected,
            "list_item_selected",
            &mut row_info,
        )
    } else {
        None
    };
    let hover_text = list_hover_text(cx, !hovers, &mut row_info);
    let edge = list_hover_edge(cx, hovers, &mut row_info);
    let row_box = value(cx, |r| RowBox::of(r, selected));
    let corners = row_box.as_ref().and_then(|b| b.corners).map(px);
    let [mt, mr, mb, ml] = row_box.as_ref().map_or([None; 4], |b| b.margin);
    let item = native_info(
        ListItem::new(SharedString::from(id.clone())),
        cx,
        native_theme_gpui::geometry::list_item,
        "list_item",
        &mut row_info,
    )
    .map(|item| list_row_item(item, cx, selected_text.as_ref(), row_box));
    let ui = ui.clone();
    let label = row_label(label, hover_text);
    #[cfg(test)]
    let label = probed_label(label, &ui, &id);
    item.child(label)
        .selected(selected)
        .suffix(move |_window, cx| {
            let id = id.clone();
            // The outline is a child of the wrapper `info` makes, which
            // the size is set on: the bare `div()` inside it has no height.
            // The wrapper reaches out by the highlight's margin to the
            // row's rectangle, and the outline back in to the item's box.
            div()
                .info(&ui, SharedString::from(id.clone()), row_info.clone())
                .absolute()
                .inset_0()
                .when_some(mt, |target, m| target.top(px(-m)))
                .when_some(mr, |target, m| target.right(px(-m)))
                .when_some(mb, |target, m| target.bottom(px(-m)))
                .when_some(ml, |target, m| target.left(px(-m)))
                .when_some(edge, |target, (edge, width)| {
                    target.child(
                        hover_edge(cx, edge, width, LIST_ROW_GROUP)
                            .when_some(mt, |b, m| b.top(px(m)))
                            .when_some(mr, |b, m| b.right(px(m)))
                            .when_some(mb, |b, m| b.bottom(px(m)))
                            .when_some(ml, |b, m| b.left(px(m)))
                            .when_some(corners, |b, r| b.rounded(r)),
                    )
                })
                .debug_selector(move || id)
        })
}

/// An `Avatar` named `name`.
pub(crate) fn avatar(
    ui: &Entity<InfoRegistry>,
    id: impl Into<SharedString>,
    name: impl Into<SharedString>,
) -> Stateful<Div> {
    let name = name.into();
    let avatar_info = info::data::avatar(&name);
    Avatar::new().name(name).info(ui, id.into(), avatar_info)
}

/// What an Avatar of the Data page shows beside its name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AvatarKind {
    /// A picture half as high again as it is wide.
    Picture,
    /// A picture that is not there.
    FailedPicture,
    /// The initials alone, [`AVATAR_OWN_SIZE`] on a side.
    OwnSize,
}

/// The side of the Avatar of a size of its own (`Size::Size`): the
/// showcase's own, between upstream's Small and Medium.
pub(crate) const AVATAR_OWN_SIZE: Pixels = px(36.);

/// The picture of [`AvatarKind::Picture`]: a head over shoulders in the
/// theme's primary colours, its top and bottom sixths striped off in the
/// muted one, which the crop to the middle square leaves out.
fn avatar_picture(t: &gpui_component::theme::Theme) -> std::sync::Arc<gpui::Image> {
    let css = |colour: Hsla| {
        let c = gpui::Rgba::from(colour);
        let [r, g, b] = [c.r, c.g, c.b].map(|channel| (channel * 255.).round());
        format!("rgb({r},{g},{b})")
    };
    let [ground, figure, band] = [t.primary, t.primary_foreground, t.muted].map(css);
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="180" viewBox="0 0 120 180"><rect width="120" height="180" fill="{band}"/><rect y="30" width="120" height="120" fill="{ground}"/><circle cx="60" cy="78" r="22" fill="{figure}"/><ellipse cx="60" cy="150" rx="42" ry="38" fill="{figure}"/></svg>"#
    );
    std::sync::Arc::new(gpui::Image::from_bytes(
        gpui::ImageFormat::Svg,
        svg.into_bytes(),
    ))
}

/// An `Avatar` named `name`, as `kind` says.
pub(crate) fn avatar_of(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    name: &'static str,
    kind: AvatarKind,
) -> Stateful<Div> {
    let t = cx.theme();
    let avatar = Avatar::new().name(name);
    match kind {
        AvatarKind::Picture => avatar.src(avatar_picture(t)),
        AvatarKind::FailedPicture => avatar.src("no-such-picture.png"),
        AvatarKind::OwnSize => avatar.with_size(AVATAR_OWN_SIZE),
    }
    .info(ui, id, info::data::avatar_of(t, name, kind))
    .debug_selector(move || id.into())
}

/// An `AvatarGroup` of Avatars named `names`, showing `limit` of them.
pub(crate) fn avatar_group(
    ui: &Entity<InfoRegistry>,
    id: &'static str,
    names: &[&'static str],
    limit: usize,
) -> Stateful<Div> {
    names
        .iter()
        .fold(AvatarGroup::new(), |group, &name| {
            group.child(Avatar::new().name(name))
        })
        .limit(limit)
        .info(ui, id, info::data::avatar_group(names, limit))
}

/// The Bubble variants the Data page builds, so the match over them in
/// `info::data::bubble` is exhaustive and the compiler rejects a variant
/// without an arm.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BubbleKind {
    Filled,
    Secondary,
    Muted,
    Tinted,
    Outline,
    Ghost,
    Destructive,
}

impl BubbleKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Filled => "Filled",
            Self::Secondary => "Secondary",
            Self::Muted => "Muted",
            Self::Tinted => "Tinted",
            Self::Outline => "Outline",
            Self::Ghost => "Ghost",
            Self::Destructive => "Destructive",
        }
    }
    fn variant(self) -> BubbleVariant {
        match self {
            Self::Filled => BubbleVariant::Filled,
            Self::Secondary => BubbleVariant::Secondary,
            Self::Muted => BubbleVariant::Muted,
            Self::Tinted => BubbleVariant::Tinted,
            Self::Outline => BubbleVariant::Outline,
            Self::Ghost => BubbleVariant::Ghost,
            Self::Destructive => BubbleVariant::Destructive,
        }
    }
}

/// A `Bubble` of `kind` reading `text`, at the end of its row where
/// `outgoing`, at the start otherwise.
pub(crate) fn bubble(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    kind: BubbleKind,
    outgoing: bool,
    text: &'static str,
) -> Stateful<Div> {
    let alignment = if outgoing {
        MessageAlignment::End
    } else {
        MessageAlignment::Start
    };
    Bubble::new()
        .alignment(alignment)
        .with_variant(kind.variant())
        .child(text)
        .info(ui, id, info::data::bubble(cx.theme(), kind, outgoing))
}

/// A row of the chat thread, built the same way for the Message section and
/// for every row the `MessageScroller` renders: the sender's Avatar beside a
/// bubble whose variant and alignment say which side sent it. The Avatar
/// reports itself as `{id}-avatar`; the Bubble, which `MessageContent::bubble`
/// takes as it is, reports through the row.
pub(crate) fn message(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: impl Into<SharedString>,
    msg: &ChatMessage,
) -> Stateful<Div> {
    let id = id.into();
    let (alignment, variant) = if msg.outgoing {
        (MessageAlignment::End, BubbleVariant::Filled)
    } else {
        (MessageAlignment::Start, BubbleVariant::Muted)
    };
    Message::new()
        .alignment(alignment)
        .avatar(avatar(ui, format!("{id}-avatar"), msg.sender.clone()))
        .content(
            MessageContent::new()
                .bubble(Bubble::new().with_variant(variant).child(msg.text.clone())),
        )
        .info(
            ui,
            id.clone(),
            info::data::message(cx.theme(), msg.outgoing, &msg.sender, &msg.text),
        )
        .debug_selector(move || id.to_string())
}

/// The `MessageScroller` over `messages`, following `state`, in the
/// showcase's frame `height` tall, its bottom faded into the window's
/// background.
///
/// Its rows kept clear of the scrollbar by `geometry::scrollbar_gutter`: the
/// scroller lays its bar over the viewport that holds the rows
/// (message_scroller.rs, `MessageScroller::render`, `vertical_scrollbar`),
/// absolutely placed, so the viewport's own right padding, which
/// `with_content_style` refines, narrows the rows and not the bar.
pub(crate) fn message_scroller(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<MessageScrollerState>,
    messages: &[ChatMessage],
    height: Pixels,
) -> Stateful<Div> {
    let t = cx.theme();
    let mut scroller_info = info::data::message_scroller(t, messages.len());
    let gutter = info::native_value(
        cx,
        native_theme_gpui::geometry::scrollbar_gutter,
        "scrollbar_gutter",
        &mut scroller_info,
    );
    // The data stays with the caller; the state owns only the virtual
    // list's bookkeeping (message_scroller.rs:20-22).
    let rows = messages.to_vec();
    let row_ui = ui.clone();
    let scroller = MessageScroller::new(id, state.clone(), move |ix, _window, cx| {
        match rows.get(ix) {
            Some(msg) => {
                message(&row_ui, cx, format!("data-scroller-message-{ix}"), msg).into_any_element()
            }
            None => div().into_any_element(),
        }
    })
    .with_bottom_fade(t.background)
    .with_content_style(gutter.unwrap_or_default())
    .size_full();
    div()
        .h(height)
        .demo_frame(cx)
        .child(scroller)
        .info(ui, id, scroller_info)
        .debug_selector(move || id.into())
}

/// The platform's standard Button ([`ButtonKind::Bordered`]) reading
/// `label`, refined by `geometry::button`, that hands `on_click` its click;
/// under a native theme the theme-drawn Standard `widgets::Button`. `about`
/// is its info's "click" line.
pub(crate) fn action_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    about: &'static str,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    action_button_of(ui, cx, ButtonKind::Bordered, id, label, about, on_click)
}

/// [`action_button`] of `kind`.
fn action_button_of(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    kind: ButtonKind,
    id: &'static str,
    label: &'static str,
    about: &'static str,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let (Some(r), Some(variant)) = (resolved(cx), kind.native()) {
        let drawn_as = info::buttons::NativeButton {
            query: native_theme::ButtonQuery::from(variant),
            toolbar: false,
            icon: false,
            loading: false,
        };
        let button = widgets::Button::new(id)
            .label(label)
            .variant(variant)
            .on_click(on_click);
        return theme_drawn_button(ui, r, id, button, drawn_as, |info| {
            info.instance("click", about)
        });
    }
    let kind = kind.built(cx);
    let mut button_info = info::buttons::button(
        cx.theme(),
        kind,
        ButtonState::Idle,
        false,
        false,
        None,
        button_theme(cx),
    )
    .instance("click", about);
    let button = native_info(
        kind.apply(Button::new(id), cx),
        cx,
        native_theme_gpui::geometry::button,
        "button",
        &mut button_info,
    );
    let button = kind.at_rest(button, cx, &mut button_info);
    let button = labelled(ui, cx, button, id, label).on_click(on_click);
    // `InfoExt::info` by path: `ButtonVariants::info` picks the Info variant.
    InfoExt::info(button, ui, id, button_info).debug_selector(move || id.into())
}

/// One `Attachment` card of the Data page: `file`, described by
/// `description`, in `status`, its media `icon` of the chosen icon theme.
/// `id` is its info's id and its debug selector.
pub(crate) struct DemoAttachment {
    pub id: &'static str,
    pub status: AttachmentStatus,
    pub icon: SampleIcon,
    pub file: &'static str,
    pub description: SharedString,
}

/// An `Attachment` card, its media icon at `geometry::icon_size_small`, or
/// an empty media frame where the chosen icon theme has none. A card given
/// `on_click` is clickable as a whole.
pub(crate) fn attachment(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    spec: DemoAttachment,
    on_click: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> Stateful<Div> {
    attachment_with(ui, cx, spec, None, on_click)
}

/// [`attachment`] with `actions` at its end.
fn attachment_with(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    spec: DemoAttachment,
    actions: Option<AttachmentActions>,
    on_click: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> Stateful<Div> {
    let DemoAttachment {
        id,
        status,
        icon,
        file,
        description,
    } = spec;
    let mut card_info = info::data::attachment(cx.theme(), status, file, on_click.is_some(), &icon);
    let small = info::built(
        cx,
        native_theme_gpui::geometry::icon_size_small,
        "icon_size_small",
    );
    let drawn = icon.glyph_at(small.value());
    if icon.shown() {
        let _ = small.record(&mut card_info);
    }
    let card = Attachment::new()
        .status(status)
        .media(AttachmentMedia::new().children(drawn))
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new(file).status(status))
                .description(AttachmentDescription::new(description).status(status)),
        );
    let card = match actions {
        Some(actions) => {
            card_info = card_info.instance(
                "actions",
                "an AttachmentActions slot at the card's end, 0.25rem between its buttons (gpui-component/attachment.rs, RenderOnce for AttachmentActions); each button reports itself",
            );
            card.actions(actions)
        }
        None => card,
    };
    // The whole card is the click target, so the status it is in is the
    // status a click advances.
    let card = match on_click {
        Some(on_click) => card.id(id).on_click(on_click),
        None => card,
    };
    card.info(ui, id, card_info)
        .debug_selector(move || id.into())
}

// ---------------------------------------------------------------------------
// The Feedback page
// ---------------------------------------------------------------------------

/// The four severities an `Alert` and a `Notification` share, so the
/// matches over them in `info::feedback` are exhaustive and the compiler
/// rejects one without an arm.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Severity {
    Info,
    Success,
    Warning,
    Error,
}

impl Severity {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Info => "Info",
            Self::Success => "Success",
            Self::Warning => "Warning",
            Self::Error => "Error",
        }
    }
    /// The icon upstream gives the severity, an Alert's and a
    /// Notification's alike (alert.rs, Alert::info and the other three;
    /// notification.rs, NotificationType::icon).
    pub(crate) fn upstream_icon(self) -> &'static str {
        match self {
            Self::Info => "Info",
            Self::Success => "CircleCheck",
            Self::Warning => "TriangleAlert",
            Self::Error => "CircleX",
        }
    }
    /// The status kind the theme model states a message and a badge at.
    pub(crate) fn status(self) -> native_theme::StatusKind {
        match self {
            Self::Info => native_theme::StatusKind::Information,
            Self::Success => native_theme::StatusKind::Success,
            Self::Warning => native_theme::StatusKind::Warning,
            Self::Error => native_theme::StatusKind::Error,
        }
    }
}

/// What a click on an Alert's close button runs ([`severity_alert`]).
pub(crate) type OnClose = std::rc::Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A message of `severity` reading `message`, titled with the severity's
/// name: the connector's `widgets::Message` where the theme states one, else
/// an `Alert`. One with `on_close` ends in the close button of whichever is
/// drawn, which runs it.
pub(crate) fn severity_alert(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    severity: Severity,
    message: &'static str,
    on_close: Option<OnClose>,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let Some(message_info) = value(cx, |r| {
        info::feedback::native_message(r, severity, on_close.is_some())
    })
    .flatten()
    {
        return widgets::Message::new(
            SharedString::from(format!("{id}-message")),
            severity.status(),
            message,
        )
        .title(severity.name())
        .when_some(on_close, |message, on_close| {
            message.on_close(move |event, window, cx| on_close(event, window, cx))
        })
        .info(
            ui,
            id,
            message_info
                .instance("title", severity.name())
                .instance("message", message),
        )
        .debug_selector(move || id.into());
    }
    let alert = match severity {
        Severity::Info => Alert::info(id, message),
        Severity::Success => Alert::success(id, message),
        Severity::Warning => Alert::warning(id, message),
        Severity::Error => Alert::error(id, message),
    };
    let closable = on_close.is_some();
    alert
        .title(severity.name())
        .when_some(on_close, |alert, on_close| {
            alert.on_close(move |event, window, cx| on_close(event, window, cx))
        })
        .info(
            ui,
            id,
            info::feedback::severity_alert(cx.theme(), severity, closable)
                .instance("title", severity.name())
                .instance("message", message),
        )
        .debug_selector(move || id.into())
}

/// The connector's `widgets::ProgressBar` under the installed theme `r` at
/// `value` percent, the percent beside its groove
/// (`ProgressBar::show_value`), `disabled` or not; `label` names it.
#[cfg(feature = "widgets")]
pub(crate) fn progress_with_value(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    r: &native_theme::ResolvedTheme,
    id: &'static str,
    label: &'static str,
    value: f32,
    disabled: bool,
) -> Stateful<Div> {
    let about = if disabled {
        info::layout::disabled_widget(
            "ProgressBar",
            "native_theme_gpui::widgets::ProgressBar",
            "progress_bar.track, progress_bar.fill, progress_bar.label",
            "a progress bar answers none",
        )
    } else {
        info::feedback::native_progress(r, cx.theme(), label, Some(value), cx.reduce_motion())
    };
    widgets::ProgressBar::new(id)
        .value(value)
        .show_value(true)
        .disabled(disabled)
        .accessibility_label(label)
        .info(
            ui,
            id,
            about.config(
                "percent",
                match r.progress_bar.label_layout {
                    Some(native_theme::ProgressLabelLayout::GtkProgressBar) => {
                        "progress_bar.label, progress_bar.label_gap above the groove, from the bar's start"
                    }
                    Some(native_theme::ProgressLabelLayout::QProgressBar) => {
                        "progress_bar.label, progress_bar.label_gap after the groove and progress_bar.label_end_inset before the bar's end, in room for \"100%\""
                    }
                    _ => "none: the theme states no progress_bar.label_layout",
                },
            ),
        )
        .debug_selector(move || id.into())
}

/// A `Progress` bar at `value` percent, or loading (indeterminate) where
/// `value` is `None`, refined by `native_theme_gpui::geometry::progress`; `label` names
/// it in its info, as the page's label beside it does.
pub(crate) fn progress(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    value: Option<f32>,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        return widgets::ProgressBar::new(id)
            .value(value.unwrap_or_default())
            .loading(value.is_none())
            .accessibility_label(label)
            .when_some(elements::part_observer(ui, id), |bar, observer| {
                bar.on_part_bounds(observer)
            })
            .info(
                ui,
                id,
                info::feedback::native_progress(r, cx.theme(), label, value, cx.reduce_motion()),
            )
            .debug_selector(move || id.into());
    }
    let mut bar_info = info::feedback::progress(cx.theme(), label, value, cx.reduce_motion());
    native_info(
        Progress::new(id)
            .value(value.unwrap_or_default())
            .loading(value.is_none()),
        cx,
        native_theme_gpui::geometry::progress,
        "progress",
        &mut bar_info,
    )
    .info(ui, id, bar_info)
    .debug_selector(move || id.into())
}

/// The ProgressCircles the Feedback page builds.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CircleKind {
    /// At 73%, at the default Size.
    Value,
    /// At 100%, at `Size::Large`.
    ValueLarge,
    /// Loading, at the platform's spinner diameter.
    Indeterminate,
}

impl CircleKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Value => "73%",
            Self::ValueLarge => "100%, Large",
            Self::Indeterminate => "indeterminate",
        }
    }
}

/// A `ProgressCircle` of `kind`. Indeterminate, it is a spinner drawn as an
/// arc, so the platform's spinner diameter is the size it takes.
pub(crate) fn progress_circle(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    kind: CircleKind,
) -> Stateful<Div> {
    let circle = ProgressCircle::new(id);
    let spinner_size = value(cx, native_theme_gpui::geometry::spinner_size);
    let styled = kind == CircleKind::Indeterminate && matches!(spinner_size, Some(Ok(_)));
    let mut circle_info =
        info::feedback::progress_circle(cx.theme(), kind, styled, cx.reduce_motion());
    let circle = match kind {
        CircleKind::Value => circle.value(73.0),
        CircleKind::ValueLarge => circle.value(100.0).with_size(Size::Large),
        CircleKind::Indeterminate => match info::native_value(
            cx,
            native_theme_gpui::geometry::spinner_size,
            "spinner_size",
            &mut circle_info,
        ) {
            // The circle draws a `Size::Size` at 0.75 of it and refines
            // itself with its style last (progress/progress_circle.rs,
            // `RenderOnce for ProgressCircle`), so the style gives it the
            // whole diameter.
            Some(Size::Size(diameter)) => gpui::Styled::size(circle.loading(true), diameter),
            Some(size) => circle.loading(true).with_size(size),
            None => circle.loading(true),
        },
    };
    circle
        .info(ui, id, circle_info)
        .debug_selector(move || id.into())
}

/// The Spinners the Feedback page builds.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpinnerKind {
    Small,
    /// At the platform's spinner diameter where a native theme is
    /// installed, upstream's Medium otherwise.
    Medium,
    Large,
}

impl SpinnerKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    /// The `Size` this kind is drawn at.
    pub(crate) fn size(self) -> Size {
        match self {
            Self::Small => Size::Small,
            Self::Medium => Size::Medium,
            Self::Large => Size::Large,
        }
    }
}

/// The icon set a theme-drawn Spinner draws its indicator from, as the
/// page's icons come: their set (`None` for gpui-component's own icons), the
/// freedesktop theme they load from (`None`: the system's), and whether the
/// set has an indicator (the Icons page's animated icons, loaded the same
/// way) and whether it is one icon that spins rather than frames.
#[derive(Clone, Default)]
#[cfg_attr(not(feature = "widgets"), allow(dead_code))]
pub(crate) struct SpinnerIcons {
    pub(crate) set: Option<IconSet>,
    pub(crate) theme: Option<SharedString>,
    pub(crate) indicator: bool,
    pub(crate) spins: bool,
}

/// A `Spinner` of `kind`; the theme-drawn one draws `icons`' indicator.
pub(crate) fn spinner(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    kind: SpinnerKind,
    icons: &SpinnerIcons,
) -> Stateful<Div> {
    // The theme states one spinner, `spinner.*`: every size is drawn from
    // it, Medium at its diameter and Small and Large at gpui-component's own
    // ratios to that (`widgets::SpinnerLook::of_size`).
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        return widgets::Spinner::new(id)
            .with_size(kind.size())
            .icon_set(icons.set)
            .icon_theme(icons.theme.clone())
            .info(
                ui,
                id,
                info::feedback::native_spinner(r, cx.theme(), kind, cx.reduce_motion(), icons),
            )
            .debug_selector(move || id.into());
    }
    #[cfg(not(feature = "widgets"))]
    let _ = icons;
    let styled = kind == SpinnerKind::Medium
        && matches!(
            value(cx, native_theme_gpui::geometry::spinner_size),
            Some(Ok(_))
        );
    let mut spinner_info =
        info::feedback::spinner(cx.theme(), kind, styled, cx.reduce_motion(), resolved(cx));
    let size = match kind {
        SpinnerKind::Small | SpinnerKind::Large => kind.size(),
        SpinnerKind::Medium => info::native_value(
            cx,
            native_theme_gpui::geometry::spinner_size,
            "spinner_size",
            &mut spinner_info,
        )
        .unwrap_or(kind.size()),
    };
    let fill = value(cx, |r| info::stated(r.spinner.color));
    Spinner::new()
        .with_size(size)
        .when_some(fill, |spinner, fill| spinner.color(fill))
        .info(ui, id, spinner_info)
        .debug_selector(move || id.into())
}

/// A `Skeleton` placeholder, `secondary` or not, `height` tall and `width`
/// wide, or as wide as its column where `width` is `None`. Its rounding is
/// the theme's, `radius_lg` or `radius`, not a number of its own.
pub(crate) fn skeleton(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    secondary: bool,
    height: f32,
    width: Option<f32>,
    radius_lg: bool,
) -> Stateful<Div> {
    let t = cx.theme();
    let skeleton =
        Skeleton::new()
            .h(px(height))
            .rounded(if radius_lg { t.radius_lg } else { t.radius });
    let skeleton = if secondary {
        skeleton.secondary()
    } else {
        skeleton
    };
    let skeleton = match width {
        Some(width) => skeleton.w(px(width)).narrow_dir(cx),
        None => skeleton,
    };
    skeleton
        .info(
            ui,
            id,
            info::feedback::skeleton(t, secondary, height, width, radius_lg, cx.reduce_motion()),
        )
        .debug_selector(move || id.into())
}

/// The ShimmerTexts the Feedback page builds.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShimmerKind {
    /// Upstream's defaults.
    Default,
    /// A 3s sweep, in the muted text colour.
    Slow,
    /// Swept right to left, half the text wide.
    Reverse,
}

impl ShimmerKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Slow => "slow, muted",
            Self::Reverse => "reversed",
        }
    }
}

/// A `ShimmerText` of `kind` reading `text`. The highlight is mixed from the
/// text colour, so each shimmers in whatever colour the native theme gave its
/// own text.
pub(crate) fn shimmer_text(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    kind: ShimmerKind,
    text: &'static str,
) -> Stateful<Div> {
    let t = cx.theme();
    let shimmer = ShimmerText::new(text).id(id);
    let shimmer = match kind {
        ShimmerKind::Default => shimmer,
        ShimmerKind::Slow => shimmer
            .duration(Duration::from_secs(3))
            .text_color(t.muted_foreground),
        ShimmerKind::Reverse => shimmer.reverse(true).spread(0.5),
    };
    shimmer
        .info(
            ui,
            id,
            info::feedback::shimmer_text(t, kind, text, cx.reduce_motion()),
        )
        .debug_selector(move || id.into())
}

/// The `Empty` state, titled `title` over `description`, its media `icon`,
/// of the chosen icon theme, at the platform's large icon size -- an empty
/// media frame where that theme has none -- and its action an outlined
/// Refresh Button, which reports itself as `refresh`.
pub(crate) fn empty(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    refresh: &'static str,
    title: &'static str,
    description: &'static str,
    icon: &SampleIcon,
) -> Stateful<Div> {
    // The size `icon.sized` draws the icon at where a native theme is
    // installed.
    let large = info::built(
        cx,
        native_theme_gpui::geometry::icon_size_large,
        "icon_size_large",
    );
    let drawn = icon.glyph_at(large.value());
    // The frame's least side: the icon's, where that is a size in pixels.
    let least = size_px(large.value().copied()).filter(|_| icon.shown());
    let mut empty_info =
        info::feedback::empty(cx.theme(), title, description, icon, large.value().copied());
    if icon.shown() {
        let _ = large.record(&mut empty_info);
    }
    Empty::new()
        .header(
            EmptyHeader::new()
                .media(
                    EmptyMedia::new()
                        .with_variant(EmptyMediaVariant::Icon)
                        // Upstream's frame is 2 rem, less than the icon
                        // where the text is small.
                        .when_some(least, |media, side| media.min_w(side).min_h(side))
                        // An empty state's icon is the large one; `EmptyMedia`
                        // takes it as a plain child, so the size survives.
                        .children(drawn),
                )
                .title(EmptyTitle::new().child(title))
                .description(EmptyDescription::new().child(description)),
        )
        .content(EmptyContent::new().child(button(
            ui,
            cx,
            DemoButton {
                id: refresh,
                label: "Refresh",
                kind: ButtonKind::DefaultOutline,
                state: ButtonState::Idle,
                icon: None,
            },
        )))
        .info(ui, id, empty_info)
        .debug_selector(move || id.into())
}

/// The Tag variants the showcase builds, so the matches over them in
/// `info::feedback` are exhaustive and the compiler rejects a variant
/// without an arm.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TagKind {
    Primary,
    Secondary,
    Danger,
    Success,
    Warning,
    Info,
}

impl TagKind {
    /// The variant nearest to a status, and to none.
    pub(crate) fn of(severity: Option<Severity>) -> Self {
        match severity {
            None => Self::Secondary,
            Some(Severity::Info) => Self::Info,
            Some(Severity::Success) => Self::Success,
            Some(Severity::Warning) => Self::Warning,
            Some(Severity::Error) => Self::Danger,
        }
    }
    fn variant(self) -> TagVariant {
        match self {
            Self::Primary => TagVariant::Primary,
            Self::Secondary => TagVariant::Secondary,
            Self::Danger => TagVariant::Danger,
            Self::Success => TagVariant::Success,
            Self::Warning => TagVariant::Warning,
            Self::Info => TagVariant::Info,
        }
    }
}

/// A `Tag` of `kind`, `outline` or not, reading `label`.
pub(crate) fn tag(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    kind: TagKind,
    outline: bool,
    label: &'static str,
) -> Stateful<Div> {
    let tag = Tag::new().with_variant(kind.variant());
    let tag = if outline { tag.outline() } else { tag };
    tag.child(label)
        .info(
            ui,
            id,
            info::feedback::tag(cx.theme(), kind, outline, label),
        )
        .debug_selector(move || id.into())
}

/// A `Tag` reading `label` in the theme's own look: of `severity`, refined
/// by `geometry::status_tag`, or of none, by `geometry::tag`, over the
/// variant nearest to it, which stands where the theme states no such part.
pub(crate) fn themed_tag(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    severity: Option<Severity>,
    label: &'static str,
) -> Stateful<Div> {
    let stated = resolved(cx).filter(|r| match severity {
        Some(severity) => !r.badge.container(severity.status()).stated.is_empty(),
        None => !r.tag.container(WidgetState::NONE).stated.is_empty(),
    });
    let mut tag_info = info::feedback::themed_tag(cx.theme(), stated, severity, label);
    let tag = Tag::new().with_variant(TagKind::of(severity).variant());
    let tag = match severity {
        None => native_info(
            tag,
            cx,
            native_theme_gpui::geometry::tag,
            "tag",
            &mut tag_info,
        ),
        Some(severity) => {
            match value(cx, |r| {
                native_theme_gpui::geometry::status_tag(r, severity.status())
            }) {
                Some(Ok(style)) => {
                    tag_info = tag_info.geometry("status_tag");
                    refined(tag, Some(&style))
                }
                Some(Err(unmapped)) => {
                    tag_info = tag_info.unmapped("status_tag", unmapped);
                    tag
                }
                None => tag,
            }
        }
    };
    tag.child(label)
        .info(ui, id, tag_info)
        .debug_selector(move || id.into())
}

/// What a press on a filter's tag or on its remove button runs
/// ([`filter_tag`]).
#[cfg(feature = "widgets")]
pub(crate) type OnPress = std::rc::Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The connector's `widgets::Tag` reading `label`: a filter that is
/// `selected` or not and that a press runs `on_click` of, or, with
/// `on_remove`, one that ends in a button taking it away.
#[cfg(feature = "widgets")]
pub(crate) fn filter_tag(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    selected: bool,
    on_click: Option<OnPress>,
    on_remove: Option<OnPress>,
) -> Stateful<Div> {
    let tag_info = info::feedback::filter_tag(
        cx.theme(),
        resolved(cx),
        selected,
        on_remove.is_some(),
        label,
    );
    widgets::Tag::new(SharedString::from(format!("{id}-tag")), label)
        .selected(selected)
        .map(|tag| match on_click {
            Some(f) => tag.on_click(move |event, window, cx| f(event, window, cx)),
            None => tag,
        })
        .map(|tag| match on_remove {
            Some(f) => tag.on_remove(move |event, window, cx| f(event, window, cx)),
            None => tag,
        })
        .info(ui, id, tag_info)
        .debug_selector(move || id.into())
}

/// The connector's `widgets::Badge` of `severity`, by itself, reading
/// `label`.
#[cfg(feature = "widgets")]
pub(crate) fn status_badge(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    severity: Severity,
    label: &'static str,
) -> Stateful<Div> {
    widgets::Badge::new(severity.status())
        .label(label)
        .info(
            ui,
            id,
            info::feedback::native_badge(cx.theme(), resolved(cx), severity, label, None),
        )
        .debug_selector(move || id.into())
}

/// The connector's `widgets::Badge` of `severity` counting `count` at the
/// corner of a Button reading `label`.
#[cfg(feature = "widgets")]
pub(crate) fn count_badge(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    severity: Severity,
    count: usize,
    label: &'static str,
) -> Stateful<Div> {
    let text = count.to_string();
    let badge_info =
        info::feedback::native_badge(cx.theme(), resolved(cx), severity, &text, Some(label));
    widgets::Badge::new(severity.status())
        .count(count)
        .child(widgets::Button::new(SharedString::from(format!("{id}-button"))).label(label))
        .info(ui, id, badge_info)
        .debug_selector(move || id.into())
}

/// A `Badge` showing `count`, or a dot where `count` is `None`, on a
/// Default Button reading `label` and refined by `geometry::button`. The
/// Badge is exactly as large as the Button, so the Button reports through
/// it. Where `next` is given, the next Badge of the row follows its count
/// that far (the page's `layout.widget_gap`, none where it is unstated):
/// the Badge keeps that and the count's overhang
/// (`pages::badge_count_overhang`) free after it.
pub(crate) fn badge(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    count: Option<usize>,
    label: &'static str,
    next: Option<Option<Pixels>>,
) -> Stateful<Div> {
    let overhang = crate::pages::badge_count_overhang(count);
    let mut badge_info = info::feedback::badge(cx.theme(), count, label, overhang, next);
    let target = labelled(
        ui,
        cx,
        native_info(
            Button::new(id),
            cx,
            native_theme_gpui::geometry::button,
            "button",
            &mut badge_info,
        ),
        id,
        label,
    );
    let badge = match count {
        // The fill it has by default, named, so that the Badge letters its
        // count in black or white, whichever reads better on it; on its own
        // default it letters white (badge.rs, `Badge::content_color`).
        Some(count) => Badge::new().count(count).color(cx.theme().red),
        None => Badge::new().dot(),
    };
    badge
        .child(target)
        .info(ui, id, badge_info)
        .when_some(next, |badge, gap| {
            let room = f32::from(overhang) + f32::from(gap.unwrap_or_default());
            badge.me(px(room), cx)
        })
        .debug_selector(move || id.into())
}

/// The Markers the Feedback page builds.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarkerKind {
    /// Plain, with an icon slot.
    Plain,
    Separator,
    Border,
    /// Loading, with the spinner the Marker adds for itself when no icon
    /// slot is set.
    Spinner,
    /// Loading, shimmering.
    Shimmer,
}

impl MarkerKind {
    /// Whether the Marker shows loading, a style of upstream's loading
    /// Marker rather than a variant of its own.
    pub(crate) const fn is_loading(self) -> bool {
        matches!(self, Self::Spinner | Self::Shimmer)
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Plain => "Plain, with an icon",
            Self::Separator => "Separator",
            Self::Border => "Border",
            Self::Spinner => "loading, Spinner",
            Self::Shimmer => "loading, Shimmer",
        }
    }
}

/// A `Marker` of `kind` reading `text`; a Plain one shows `icon`, of the
/// chosen icon theme, at the platform's small icon size, and its text alone
/// where that theme has none.
pub(crate) fn marker(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    kind: MarkerKind,
    text: &'static str,
    icon: &SampleIcon,
) -> Stateful<Div> {
    let plain_icon = (kind == MarkerKind::Plain).then_some(icon);
    let mut marker_info =
        info::feedback::marker(cx.theme(), kind, text, cx.reduce_motion(), plain_icon);
    let marker = Marker::new();
    let marker = match kind {
        MarkerKind::Plain => {
            let small = info::built(
                cx,
                native_theme_gpui::geometry::icon_size_small,
                "icon_size_small",
            );
            match icon.glyph_at(small.value()) {
                Some(drawn) => {
                    let _ = small.record(&mut marker_info);
                    marker.icon(MarkerIcon::new().child(drawn))
                }
                None => marker,
            }
        }
        MarkerKind::Separator => marker.with_variant(MarkerVariant::Separator),
        MarkerKind::Border => marker.with_variant(MarkerVariant::Border),
        MarkerKind::Spinner => marker.id(id).loading(true),
        MarkerKind::Shimmer => marker
            .id(id)
            .loading(true)
            .with_loading_style(MarkerLoadingStyle::Shimmer),
    };
    marker
        .content(MarkerContent::new().text(text))
        .info(ui, id, marker_info)
        .debug_selector(move || id.into())
}

/// A Default Button reading `label`, refined by `geometry::button`, whose
/// tooltip reads `text`. The Button reports through the tooltip: its popup
/// is drawn on a layer above the page, where nothing can wrap it.
pub(crate) fn tooltip_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    text: impl Into<SharedString>,
) -> Stateful<Div> {
    let text = text.into();
    let mut tooltip_info = info::feedback::tooltip(
        cx.theme(),
        None,
        false,
        tooltip_delay(cx),
        gpui_base::TooltipDefaults::global(cx),
        label,
        &text,
    );
    let button = labelled(
        ui,
        cx,
        native_info(
            Button::new(id),
            cx,
            native_theme_gpui::geometry::button,
            "button",
            &mut tooltip_info,
        ),
        id,
        label,
    )
    .tooltip(text);
    InfoExt::info(button, ui, id, tooltip_info).debug_selector(move || id.into())
}

/// A Button of `kind` (as `ButtonKind::built` gives it) reading `label`,
/// refined by `geometry::button`, under a tooltip the application builds
/// itself, reading `text`.
///
/// `Button::tooltip` takes a string and builds the tooltip itself
/// (`button/button.rs:430`), so the only way to a refined one is to build
/// it: that is what `geometry::tooltip` documents, and the one place the
/// platform's tooltip padding, radius and text colour reach the popup. The
/// width is the content element's, through `Tooltip::element`; without a
/// key binding, as here, `Tooltip::new(text)` with the width on the popup is
/// the same bubble since gpui-component 0.10.0 (`geometry::tooltip`).
pub(crate) fn built_tooltip_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    text: &'static str,
    kind: ButtonKind,
) -> Stateful<Div> {
    let kind = kind.built(cx);
    let styled = applies(cx, native_theme_gpui::geometry::tooltip);
    let delay = tooltip_delay(cx);
    let mut tooltip_info = info::feedback::tooltip(
        cx.theme(),
        Some(kind),
        styled,
        delay,
        gpui_base::TooltipDefaults::global(cx),
        label,
        text,
    );
    let button = match theme_drawn_trigger(ui, cx, id, label) {
        Some(button) => {
            if let Some(note) = tooltip_info
                .instance
                .iter_mut()
                .find(|n| n.what == "trigger")
            {
                note.text = format!(
                    "a Standard Button reading {label}, the theme-drawn native_theme_gpui::widgets::Button, which reports through its tooltip. Its own look is the Buttons page's Standard Button's, which that Button states"
                );
            }
            button
        }
        None => {
            let button = native_info(
                kind.apply(Button::new(id), cx),
                cx,
                native_theme_gpui::geometry::button,
                "button",
                &mut tooltip_info,
            );
            let button = kind.at_rest(button, cx, &mut tooltip_info);
            labelled(ui, cx, button, id, label).into_any_element()
        }
    };
    let style = info::native_value(
        cx,
        native_theme_gpui::geometry::tooltip,
        "tooltip",
        &mut tooltip_info,
    );
    let content = info::native_value(
        cx,
        native_theme_gpui::geometry::tooltip_content,
        "tooltip_content",
        &mut tooltip_info,
    );
    let listed = elements::bubble_of(id).map(|ids| (ui.clone(), ids));
    InfoExt::info(button, ui, id, tooltip_info)
        .debug_selector(move || id.into())
        .tooltip(move |window, cx| {
            let (content, frame, listed) = (content.clone(), style.clone(), listed.clone());
            refined(
                Tooltip::element(move |window, _cx| {
                    refined(div().child(text), content.as_ref()).when_some(
                        listed.as_ref(),
                        |content, (ui, [bubble, text])| {
                            content.child(elements::record(ui, text)).child(
                                bubble_box(frame.as_ref(), window.rem_size())
                                    .child(elements::record(ui, bubble)),
                            )
                        },
                    )
                }),
                style.as_ref(),
            )
            .build(window, cx)
        })
        .when_some(delay, |button, delay| button.tooltip_show_delay(delay))
}

/// A box over the whole bubble of a `Tooltip` refined by `style`, laid out
/// from inside its content element, which the bubble holds within its
/// padding and its edge and nothing else beside (gpui-component tooltip.rs,
/// `Tooltip::render`, without a key binding): out over both, each
/// upstream's where `style` states none. `rem` is the window's rem.
fn bubble_box(style: Option<&StyleRefinement>, rem: Pixels) -> Div {
    let mut upstream = refined(div().border_1().py_0p5().px_2(), style);
    let frame = gpui::Style::default().refined(upstream.style().clone());
    let edge = frame.border_widths.to_pixels(rem);
    // No padding of the theme's is a fraction of its parent's size, which
    // the content does not know.
    let padding = frame
        .padding
        .to_pixels(gpui::size(px(0.).into(), px(0.).into()), rem);
    let out = |edge: Pixels, padding: Pixels| px(-(edge.as_f32() + padding.as_f32()));
    div()
        .absolute()
        .top(out(edge.top, padding.top))
        .right(out(edge.right, padding.right))
        .bottom(out(edge.bottom, padding.bottom))
        .left(out(edge.left, padding.left))
}

/// A notification's first line: the line height of its title and message,
/// and the height of the box its icon is centred in, 1.25 rem at the
/// theme's font size, upstream's, which it keeps private
/// (notification.rs, `first_line_height`).
pub(crate) const NOTIFICATION_FIRST_LINE: Rems = rems(1.25);

/// Shows `message` under `title` as a message of `severity` that goes by
/// itself: the connector's toast, `widgets::show_toast`.
#[cfg(feature = "widgets")]
fn show_message(
    severity: Severity,
    title: &'static str,
    message: SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    let toast = widgets::Toast::new(title)
        .body(message)
        .kind(severity.status());
    tell_unshown(widgets::show_toast(toast, window, cx));
}

/// Says on the error output that an overlay was not shown, where it was
/// not.
#[cfg(feature = "widgets")]
pub(crate) fn tell_unshown(shown: widgets::Shown) {
    if shown == widgets::Shown::Nowhere {
        eprintln!("showcase: the window has no Root, so an overlay is not shown");
    }
}

/// Shows `message` under `title` as a message of `severity` that goes by
/// itself: a `Notification`.
#[cfg(not(feature = "widgets"))]
fn show_message(
    severity: Severity,
    title: &'static str,
    message: SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    let notification = match severity {
        Severity::Info => Notification::info(message),
        Severity::Success => Notification::success(message),
        Severity::Warning => Notification::warning(message),
        Severity::Error => Notification::error(message),
    };
    window.push_notification(notification.title(title).autohide(true), cx);
}

/// A Default Button reading `label`, refined by `geometry::button`, whose
/// click shows a message of `severity` reading `message`, titled with the
/// severity's name ([`show_message`]). It reports through the Button: it is
/// drawn on the Root's layer, where nothing can wrap it.
pub(crate) fn notification_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    severity: Severity,
    label: &'static str,
    message: &'static str,
) -> Stateful<Div> {
    let push = move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
        show_message(severity, severity.name(), message.into(), window, cx);
    };
    let mut button_info = info::feedback::notification(cx.theme(), severity, label, message);
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        if widgets::PartFrame::new(&r.popover.panel, "popover.panel").is_ok() {
            button_info = info::feedback::drawn_toast(cx.theme(), r, severity, label, message);
        }
        return widgets::Button::new(id)
            .label(label)
            .on_click(push)
            .info(ui, id, button_info.instance("trigger", THEME_DRAWN_TRIGGER))
            .debug_selector(move || id.into());
    }
    let button = labelled(
        ui,
        cx,
        native_info(
            Button::new(id),
            cx,
            native_theme_gpui::geometry::button,
            "button",
            &mut button_info,
        ),
        id,
        label,
    )
    .on_click(push);
    InfoExt::info(button, ui, id, button_info).debug_selector(move || id.into())
}

/// A Default Button reading `label`, refined by `geometry::button` (the
/// theme-drawn Standard Button under a native theme), whose click pushes an
/// Info `Notification` titled "Info" reading `message` that the user cannot
/// dismiss: `Notification::closable(false)` draws no close button and
/// ignores a middle click, and its autohide takes it away (notification.rs,
/// `Notification::closable`). gpui-component's own notification in every
/// build, as the connector's `widgets::show_toast` has no such variant. It
/// reports through the Button, as [`notification_button`] does.
pub(crate) fn unclosable_notification_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    message: &'static str,
) -> Stateful<Div> {
    let push = move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
        let notification = gpui_component::notification::Notification::info(message)
            .title(Severity::Info.name())
            .autohide(true)
            .closable(false);
        window.push_notification(notification, cx);
    };
    let mut button_info = info::feedback::unclosable_notification(cx.theme(), label, message);
    #[cfg(feature = "widgets")]
    if resolved(cx).is_some() {
        return widgets::Button::new(id)
            .label(label)
            .on_click(push)
            .info(ui, id, button_info.instance("trigger", THEME_DRAWN_TRIGGER))
            .debug_selector(move || id.into());
    }
    let button = labelled(
        ui,
        cx,
        native_info(
            Button::new(id),
            cx,
            native_theme_gpui::geometry::button,
            "button",
            &mut button_info,
        ),
        id,
        label,
    )
    .on_click(push);
    InfoExt::info(button, ui, id, button_info).debug_selector(move || id.into())
}

/// Under a native theme, the theme-drawn Standard Button reading `label`
/// that reports through what it opens, its label recorded where an element
/// of the list; `None` without one.
#[cfg(feature = "widgets")]
fn theme_drawn_trigger(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
) -> Option<AnyElement> {
    resolved(cx)?;
    Some(
        widgets::Button::new(id)
            .label(label)
            .when_some(elements::button_observer(ui, id, id), |button, observer| {
                button.on_part_bounds(observer)
            })
            .into_any_element(),
    )
}

/// Without the theme-drawn widgets, none.
#[cfg(not(feature = "widgets"))]
fn theme_drawn_trigger(
    _: &Entity<InfoRegistry>,
    _: &App,
    _: &'static str,
    _: &'static str,
) -> Option<AnyElement> {
    None
}

/// The "trigger" line of a sample that reports through what its Button
/// opens, where the Button is the theme-drawn one.
#[cfg(feature = "widgets")]
const THEME_DRAWN_TRIGGER: &str = "the theme-drawn native_theme_gpui::widgets::Button, a Standard one: its own look is the Buttons page's Standard Button's, which that Button states";

/// The `LiveRegion` section's Secondary Button reading Count, whose click
/// `on_count` takes: under a native theme the theme-drawn one, else
/// gpui-component's refined by `geometry::button`.
fn count_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    on_count: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        let drawn_as = info::buttons::NativeButton {
            query: native_theme::ButtonQuery::secondary(),
            toolbar: false,
            icon: false,
            loading: false,
        };
        let button = widgets::Button::new(FEEDBACK_LIVE_BUTTON)
            .label("Count")
            .variant(native_theme::ButtonVariant::Secondary)
            .on_click(on_count);
        return theme_drawn_button(ui, r, FEEDBACK_LIVE_BUTTON, button, drawn_as, |info| info);
    }
    let kind = ButtonKind::Secondary;
    let mut button_info = info::buttons::button(
        cx.theme(),
        kind,
        ButtonState::Idle,
        false,
        false,
        None,
        button_theme(cx),
    );
    let button = labelled(
        ui,
        cx,
        native_info(
            kind.apply(Button::new(FEEDBACK_LIVE_BUTTON), cx),
            cx,
            native_theme_gpui::geometry::button,
            "button",
            &mut button_info,
        ),
        FEEDBACK_LIVE_BUTTON,
        "Count",
    )
    .on_click(on_count);
    InfoExt::info(button, ui, FEEDBACK_LIVE_BUTTON, button_info)
        .debug_selector(|| FEEDBACK_LIVE_BUTTON.into())
}

/// The Feedback page's `LiveRegion` section: a Secondary Button reading
/// Count ([`count_button`]), whose click `on_count` takes, and
/// beside it a `LiveRegion` reading "Counted {count}", empty while `count`
/// is 0, which assistive technology announces as it changes.
pub(crate) fn live_region(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    count: usize,
    gap: Option<Pixels>,
    on_count: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let text = if count == 0 {
        String::new()
    } else {
        format!("Counted {count}")
    };
    with_gap(h_row(cx), gap)
        .items_center()
        .child(count_button(ui, cx, on_count))
        .child(
            LiveRegion::new(FEEDBACK_LIVE_REGION, text)
                .info(
                    ui,
                    FEEDBACK_LIVE_REGION,
                    info::feedback::live_region(cx.theme(), count),
                )
                .debug_selector(|| FEEDBACK_LIVE_REGION.into()),
        )
}

// ---------------------------------------------------------------------------
// The Typography page
// ---------------------------------------------------------------------------

/// The Labels of the Typography page's Label gallery, so the match over
/// them in `info::text` is exhaustive and the compiler rejects one without
/// an arm.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LabelKind {
    Plain,
    /// With the given secondary text after it.
    Secondary(&'static str),
    Masked,
    /// One that joins the window's text selection (`Label::selectable`).
    Selectable,
}

impl LabelKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Secondary(_) => "with secondary",
            Self::Masked => "masked",
            Self::Selectable => "selectable",
        }
    }
}

/// A `Label` of `kind` reading `text`.
pub(crate) fn gallery_label(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    kind: LabelKind,
    text: &'static str,
) -> Stateful<Div> {
    let label = Label::new(text);
    let label = match kind {
        LabelKind::Plain => label,
        LabelKind::Secondary(secondary) => label.secondary(secondary),
        LabelKind::Masked => label.masked(true),
        LabelKind::Selectable => label.selectable(true),
    };
    label
        .info(
            ui,
            id,
            info::text::gallery_label(cx.theme(), resolved(cx), kind, text),
        )
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// Body text reading `text`: a plain `Label` in the theme's line box,
/// `typography.line_height_multiplier` times the text size, where upstream
/// lays a Label out at `rems(1.25)` (label.rs, `Label::render`, before the
/// caller's refinement). Without an installed native theme, upstream's.
pub(crate) fn body_label(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    text: &'static str,
) -> Stateful<Div> {
    let line_height = value(cx, |r| r.typography.line_height_multiplier);
    let mut label_info =
        info::text::gallery_label(cx.theme(), resolved(cx), LabelKind::Plain, text);
    let label = match line_height {
        Some(ratio) => {
            label_info = label_info.config(
                "line height",
                format!("typography.line_height_multiplier, {ratio} times the text size"),
            );
            Label::new(text).line_height(relative(ratio))
        }
        None => Label::new(text),
    };
    label
        .info(ui, id, label_info)
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// The text sizes of the Font Sizes gallery, so the match over them in
/// `info::text` is exhaustive.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TextSize {
    Xs,
    Sm,
    /// text_base, which is gpui's default size too.
    Base,
    Lg,
    Xl,
}

impl TextSize {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Xs => "text_xs",
            Self::Sm => "text_sm",
            Self::Base => "text_base",
            Self::Lg => "text_lg",
            Self::Xl => "text_xl",
        }
    }
    /// The size in rems each sets (gpui styled.rs:545-576).
    pub(crate) fn rems(self) -> f32 {
        match self {
            Self::Xs => 0.75,
            Self::Sm => 0.875,
            Self::Base => 1.0,
            Self::Lg => 1.125,
            Self::Xl => 1.25,
        }
    }
}

/// A `Label` reading `text` at `size`.
pub(crate) fn sized_label(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    size: TextSize,
    text: &'static str,
) -> Stateful<Div> {
    let label = Label::new(text);
    let label = match size {
        TextSize::Xs => label.text_xs(),
        TextSize::Sm => label.text_sm(),
        TextSize::Base => label.text_base(),
        TextSize::Lg => label.text_lg(),
        TextSize::Xl => label.text_xl(),
    };
    label
        .info(
            ui,
            id,
            info::text::sized_label(cx.theme(), resolved(cx), size),
        )
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// The weights of the Font Weights list, Thin to Black.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum WeightKind {
    Thin,
    ExtraLight,
    Light,
    Normal,
    Medium,
    Semibold,
    Bold,
    ExtraBold,
    Black,
}

impl WeightKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Thin => "Thin (100)",
            Self::ExtraLight => "Extra Light (200)",
            Self::Light => "Light (300)",
            Self::Normal => "Normal (400)",
            Self::Medium => "Medium (500)",
            Self::Semibold => "Semibold (600)",
            Self::Bold => "Bold (700)",
            Self::ExtraBold => "Extra Bold (800)",
            Self::Black => "Black (900)",
        }
    }
    /// The weight, and the name of its `FontWeight` constant.
    pub(crate) fn weight(self) -> (FontWeight, &'static str) {
        match self {
            Self::Thin => (FontWeight::THIN, "THIN"),
            Self::ExtraLight => (FontWeight::EXTRA_LIGHT, "EXTRA_LIGHT"),
            Self::Light => (FontWeight::LIGHT, "LIGHT"),
            Self::Normal => (FontWeight::NORMAL, "NORMAL"),
            Self::Medium => (FontWeight::MEDIUM, "MEDIUM"),
            Self::Semibold => (FontWeight::SEMIBOLD, "SEMIBOLD"),
            Self::Bold => (FontWeight::BOLD, "BOLD"),
            Self::ExtraBold => (FontWeight::EXTRA_BOLD, "EXTRA_BOLD"),
            Self::Black => (FontWeight::BLACK, "BLACK"),
        }
    }
}

/// Plain text at `weight`, reading its name.
pub(crate) fn weight_sample(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    weight: WeightKind,
) -> Stateful<Div> {
    div()
        .font_weight(weight.weight().0)
        .child(weight.name())
        .info(ui, id, info::typography::weight(cx.theme(), weight))
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// The styles of the Text Decorations list.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DecorationKind {
    Bold,
    Underline,
    Strikethrough,
    Italic,
}

impl DecorationKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Bold => "bold",
            Self::Underline => "underlined",
            Self::Strikethrough => "struck through",
            Self::Italic => "italic",
        }
    }
}

/// Plain text reading `text`, styled `decoration`.
pub(crate) fn decoration_sample(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    decoration: DecorationKind,
    text: &'static str,
) -> Stateful<Div> {
    let sample = div();
    let sample = match decoration {
        DecorationKind::Bold => sample.font_weight(FontWeight::BOLD),
        DecorationKind::Underline => sample.underline().text_decoration_1(),
        DecorationKind::Strikethrough => sample.line_through(),
        DecorationKind::Italic => sample.italic(),
    };
    sample
        .child(text)
        .info(ui, id, info::typography::decoration(cx.theme(), decoration))
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// Plain text reading `text` in the muted colour.
pub(crate) fn muted_text(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    text: &'static str,
) -> Stateful<Div> {
    div()
        .text_color(cx.theme().muted_foreground)
        .child(text)
        .info(ui, id, info::typography::muted_text(cx.theme()))
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// Plain text reading `text` in the installed 0.8.0 theme's
/// `typography.monospace` ([`mono_sample`]).
pub(crate) fn mono_text(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    text: &'static str,
) -> Stateful<Div> {
    mono_sample(cx, text)
        .info(
            ui,
            id,
            info::typography::mono_text(cx.theme(), resolved(cx)),
        )
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// [`mono_text`]'s text: in the installed 0.8.0 theme's
/// `typography.monospace` ([`text_in`]) where one is installed and
/// states a font gpui can letter it in, else in the mono family alone,
/// gpui's own (0.8.0 spec §10, rule 0).
pub(crate) fn mono_sample(cx: &App, text: &'static str) -> Div {
    resolved(cx)
        .and_then(|r| {
            text_in(
                &r.typography,
                &r.typography.monospace,
                "typography.monospace",
                text,
            )
        })
        .unwrap_or_else(|| {
            div()
                .font_family(cx.theme().mono_font_family.clone())
                .child(text)
        })
}

/// Plain text reading `text` in `style`, a widget's label drawn as the
/// widget's child, one of `typography`'s text styles, which the theme's text
/// scale has already scaled: its family, size, weight and slant, and its
/// line box, the style's
/// `line_height` where stated, else its size by
/// `typography.line_height_multiplier` (0.8.0 spec §4, `Typography`; §5, "A text
/// part's `line_height`"). `None` where `style`, read at its home `home`,
/// gives no font gpui can letter it in (the connector's check,
/// `native_theme_gpui::label_font_unmapped`).
pub(crate) fn text_in(
    typography: &native_theme::Typography,
    style: &native_theme::TextStyle,
    home: &'static str,
    text: &'static str,
) -> Option<Div> {
    use native_theme::FontStyle as NtFontStyle;
    if native_theme_gpui::label_font_unmapped(style, home).is_some() {
        return None;
    }
    let slant = match style.style {
        NtFontStyle::Normal => gpui::FontStyle::Normal,
        NtFontStyle::Italic => gpui::FontStyle::Italic,
        NtFontStyle::Oblique => gpui::FontStyle::Oblique,
        _ => return None,
    };
    let line = line_box(typography, style);
    let mut label = div()
        .font_family(native_theme_gpui::font_family(&style.family))
        .text_size(px(style.size_px))
        .line_height(px(line))
        .font_weight(FontWeight(f32::from(style.weight)))
        .child(text);
    label.text_style().font_style = Some(slant);
    Some(label)
}

/// A `Link` reading `text` that opens `href`, or, `disabled`, does not.
pub(crate) fn link(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    text: &'static str,
    href: &'static str,
    disabled: bool,
) -> Stateful<Div> {
    // Under a native theme, the connector's theme-drawn link: its states'
    // texts and underlines and its focus ring are the theme's there.
    #[cfg(feature = "widgets")]
    if let Some((r, look)) =
        resolved(cx).and_then(|r| widgets::LinkLook::of(r).ok().map(|look| (r, look)))
    {
        let link_info = if disabled {
            info::disabled::native_link(r, &look)
        } else {
            info::typography::native_link(r, &look)
        }
        .instance("text", text)
        .instance("target", href);
        return widgets::Link::new(id)
            .child(text)
            .href(href)
            .disabled(disabled)
            .info(ui, id, link_info)
            .debug_selector(move || id.into());
    }
    // Where `native_theme_gpui::geometry::link` refines it: the underline it leaves or
    // removes at rest, and one line of `link.label(NONE)` tall.
    let refined = value(cx, |r| {
        let label = r.link.label(WidgetState::NONE);
        native_theme_gpui::geometry::link(r).ok().map(|_| {
            (
                label.decoration.kind == native_theme::DecorationKind::Underline,
                px(line_box(&r.typography, &label)),
            )
        })
    })
    .flatten();
    let underline = refined.map(|(u, _)| u);
    let mut link_info = if disabled {
        info::disabled::link(cx.theme(), underline)
    } else {
        info::typography::link(cx.theme(), underline)
    }
    .instance("text", text)
    .instance("target", href);
    native_info(
        Link::new(id).child(text).href(href).disabled(disabled),
        cx,
        native_theme_gpui::geometry::link,
        "link",
        &mut link_info,
    )
    .when_some(refined, |link, (_, line)| link.line_height(line))
    .info(ui, id, link_info)
    .debug_selector(move || id.into())
}

/// A `Kbd` for `keys`, in gpui's keystroke syntax, `secondary` resolved
/// with gpui's runtime OS (gpui keystroke.rs:124-130); `None`, with one
/// stderr line, where they do not parse.
pub(crate) fn kbd(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    keys: &'static str,
) -> Option<Stateful<Div>> {
    let stroke = match Keystroke::parse_with_os(keys, cx.platform_info().os) {
        Ok(stroke) => stroke,
        Err(error) => {
            eprintln!("showcase: the keys {keys:?} did not parse: {error:?}");
            return None;
        }
    };
    let drawn = Kbd::format(&stroke);
    Some(
        Kbd::new(stroke)
            .info(ui, id, info::typography::kbd(cx.theme(), keys, &drawn))
            .debug_selector(move || id.into()),
    )
}

/// A `Kbd` that shows `text` as it is (`Kbd::label`), for a hint that is
/// not a keystroke.
pub(crate) fn kbd_label(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    text: &'static str,
) -> Stateful<Div> {
    Kbd::label(text)
        .info(ui, id, info::typography::kbd_label(cx.theme(), text))
        .debug_selector(move || id.into())
}

/// The Rust code `Editor` over `state`, `height` tall.
pub(crate) fn editor(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<EditorState>,
    height: Pixels,
) -> Stateful<Div> {
    let editor_info = info::code::editor_language(info::typography::editor(cx.theme()), cx.theme());
    editor_with(ui, cx, id, state, height, editor_info)
}

/// The `Editor` over the state of `editor::diagnosed_state`, `height` tall.
pub(crate) fn diagnosed_editor(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<EditorState>,
    height: Pixels,
) -> Stateful<Div> {
    let editor_info = info::code::diagnosed(info::typography::editor(cx.theme()));
    editor_with(ui, cx, id, state, height, editor_info)
}

/// [`editor`] reporting `editor_info`.
fn editor_with(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<EditorState>,
    height: Pixels,
    mut editor_info: WidgetInfo,
) -> Stateful<Div> {
    // Refined by `native_theme_gpui::geometry::editor`, the platform's line height, where
    // a 0.8.0 theme is installed, the info then given the builder's line.
    let editor = native_info(
        Editor::new(state),
        cx,
        native_theme_gpui::geometry::editor,
        "editor",
        &mut editor_info,
    );
    // Under a native theme, its search panel is the connector's too.
    #[cfg(feature = "widgets")]
    if resolved(cx).is_some_and(widgets::CodeEditor::draws_search) {
        return widgets::CodeEditor::new(state, editor)
            .height(height)
            .info(ui, id, info::typography::drawn_search(editor_info))
            .debug_selector(move || id.into());
    }
    let editor_info = info::typography::own_search(editor_info, cx.theme());
    editor
        .h(height)
        .info(ui, id, editor_info)
        .debug_selector(move || id.into())
}

/// A Markdown `TextView` of `source`, selectable, its inline code refined
/// by `geometry::inline_code`, its quotes by `geometry::blockquote`, its
/// list markers by `geometry::list_marker` and its paragraph gap set by
/// `geometry::paragraph_gap` under a 0.8.0 theme. The gap is a `Rems`,
/// which gpui-base turns back into pixels by the window's rem size as it
/// lays the view out, so it is the stated pixels divided by `rem_size`, the
/// window's.
pub(crate) fn markdown(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    source: &'static str,
    rem_size: Pixels,
) -> Stateful<Div> {
    let code = geometry(cx, native_theme_gpui::geometry::inline_code).and_then(Result::ok);
    let quote = geometry(cx, native_theme_gpui::geometry::blockquote).and_then(Result::ok);
    let marker = geometry(cx, native_theme_gpui::geometry::list_marker).and_then(Result::ok);
    let gap = value(cx, |r| {
        native_theme_gpui::geometry::paragraph_gap(r).ok().flatten()
    })
    .flatten();
    let refined = info::typography::MarkdownRefined {
        inline_code: code.is_some(),
        marker: marker
            .as_ref()
            .is_some_and(|marker| marker.text.color.is_some()),
        quote_text: quote
            .as_ref()
            .is_some_and(|quote| quote.text.color.is_some()),
    };
    let html = source == crate::support::MARKDOWN_HTML_SAMPLE;
    let mut info = info::typography::markdown(cx.theme(), resolved(cx), refined, html);
    for (name, built) in [
        ("inline_code", code.is_some()),
        ("blockquote", quote.is_some()),
        ("list_marker", marker.is_some()),
        ("paragraph_gap", gap.is_some()),
    ] {
        if built {
            info = info.geometry(name);
        }
    }
    TextView::markdown(id, source)
        .when_some(code, TextView::inline_code_style)
        .when_some(quote, TextView::blockquote_style)
        .when_some(marker, TextView::list_style)
        .when_some(gap, |view, gap| {
            view.style(
                TextViewStyle::default().paragraph_gap(rems(f32::from(gap) / f32::from(rem_size))),
            )
        })
        .selectable(true)
        .info(ui, id, info)
        .debug_selector(move || id.into())
}

/// A `Diff` over `state`, `height` tall, its hovered line and line number
/// highlighted, one line decorated and one span highlighted, both in
/// upstream's default background, its code at the theme's monospace size
/// (`widgets::diff_sized`). `Diff` is `Styled` and refines its frame last,
/// so the height stands.
pub(crate) fn diff(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<DiffState>,
    height: Pixels,
) -> Stateful<Div> {
    let diff = Diff::new(state)
        .hover_highlight(DiffHoverHighlight::Both)
        .decorations([DiffDecoration::new(DiffLineRange::new(
            DIFF_DECORATED_PATH,
            DiffSide::Modified,
            DIFF_DECORATED_LINE,
            DIFF_DECORATED_LINE,
        ))])
        .span_highlights([DiffSpanHighlight::new(
            DiffLinePosition::new(DIFF_DECORATED_PATH, DiffSide::Modified, DIFF_SPAN_LINE),
            DIFF_SPAN_RANGE,
        )])
        .h(height);
    #[cfg(feature = "widgets")]
    let diff = native_theme_gpui::widgets::diff_sized(diff).into_any_element();
    let sized = cfg!(feature = "widgets");
    diff.info(ui, id, info::typography::diff(cx.theme(), sized))
        // Code, which reads left to right in either layout direction.
        .text_left()
        .debug_selector(move || id.into())
}

// ---------------------------------------------------------------------------
// The Layout page
// ---------------------------------------------------------------------------

/// The two boxes the Layout page applies the four layout accessors to, so
/// the match over them in `info::layout` is exhaustive.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpacingBox {
    /// A column padded by the window margin, its children the section gap
    /// apart.
    Window,
    /// A row padded by the container margin, its children the widget gap
    /// apart.
    Container,
}

/// A spacing box of `kind` in the showcase's frame, holding `children`,
/// padded by `padding` and spacing them by `gap`. Where either is `None`
/// the platform states none and gpui's own spacing stands.
pub(crate) fn spacing_box(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    kind: SpacingBox,
    padding: Option<Pixels>,
    gap: Option<Pixels>,
    children: impl IntoIterator<Item = AnyElement>,
) -> Stateful<Div> {
    let gap_text = match kind {
        SpacingBox::Window => crate::support::section_gap_text(cx),
        SpacingBox::Container => crate::support::layout_value(gap),
    };
    let box_info = info::layout::spacing_box(cx.theme(), kind, padding, gap_text);
    let (frame, box_info) = match kind {
        SpacingBox::Window => {
            let box_info = if padding.is_some() {
                box_info.geometry("window_margin")
            } else {
                box_info
            };
            let box_info = if gap.is_some() {
                box_info.geometry("section_gap")
            } else {
                box_info
            };
            (v_flex(), box_info)
        }
        SpacingBox::Container => {
            let box_info = if padding.is_some() {
                box_info.geometry("container_margin")
            } else {
                box_info
            };
            let box_info = if gap.is_some() {
                box_info.geometry("widget_gap")
            } else {
                box_info
            };
            (h_row(cx), box_info)
        }
    };
    with_padding(with_gap(frame.demo_frame(cx), gap), padding)
        .children(children)
        .info(ui, id, box_info)
        .debug_selector(move || id.into())
}

/// Without the connector's `widgets` feature, the one connector widget the
/// showcase draws its own lines with, the menu separator and the table's grid
/// lines (M9-165): a stand-in for `native_theme_gpui::widgets::Separator`
/// drawn as that one draws (connectors/native-theme-gpui/src/widgets/separator.rs,
/// `RenderOnce for Separator`), a box filled in the installed 0.8.0 theme's
/// `separator.color` (or the colour a caller's `bg` gives),
/// `separator.thickness` thick and at least one device pixel, which every
/// gpui renderer draws; gpui-component's `Separator` without a 0.8.0 theme
/// or with a thickness that is not finite.
#[cfg(not(feature = "widgets"))]
mod widgets {
    use gpui::{
        AnyElement, App, Axis, InteractiveElement as _, IntoElement, RenderOnce, StyleRefinement,
        Styled, Window, div, px,
    };
    use gpui_component::StyledExt as _;

    /// A line across its container, as the connector's `Separator`.
    #[derive(IntoElement)]
    pub(crate) struct Separator {
        axis: Axis,
        style: StyleRefinement,
        width: Option<gpui::Pixels>,
    }

    impl Separator {
        /// A line across the container's width.
        pub(crate) fn horizontal() -> Self {
            Self {
                axis: Axis::Horizontal,
                style: StyleRefinement::default(),
                width: None,
            }
        }

        /// A line down the container's height.
        pub(crate) fn vertical() -> Self {
            Self {
                axis: Axis::Vertical,
                style: StyleRefinement::default(),
                width: None,
            }
        }

        /// The line `width` thick in place of `separator.thickness`, as the
        /// connector's `Separator::thickness`.
        pub(crate) fn thickness(mut self, width: gpui::Pixels) -> Self {
            self.width = Some(width);
            self
        }
    }

    impl Styled for Separator {
        fn style(&mut self) -> &mut StyleRefinement {
            &mut self.style
        }
    }

    impl RenderOnce for Separator {
        fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
            let width = match self.width {
                Some(width) => Some(f32::from(width)),
                None => crate::support::value(cx, |r| r.separator.thickness),
            }
            .filter(|w| w.is_finite() && *w >= 0.0);
            let color = crate::support::value(cx, |r| {
                let c = r.separator.color;
                gpui::Hsla::from(gpui::Rgba {
                    r: c.r,
                    g: c.g,
                    b: c.b,
                    a: c.a,
                })
            });
            let look = color.zip(width.map(px));
            let Some((color, width)) = look else {
                return match self.axis {
                    Axis::Horizontal => gpui_component::separator::Separator::horizontal(),
                    Axis::Vertical => gpui_component::separator::Separator::vertical(),
                }
                .refine_style(&self.style)
                .into_any_element();
            };
            let thickness = width.max(px(1.0 / window.scale_factor()));
            let line = div().flex_none().bg(color);
            let line: AnyElement = match self.axis {
                Axis::Horizontal => line.w_full().h(thickness),
                Axis::Vertical => line.h_full().w(thickness),
            }
            .refine_style(&self.style)
            .debug_selector(|| "native-separator".into())
            .into_any_element();
            line
        }
    }
}

/// The Separators the Layout page builds, so the match over them in
/// `info::layout` is exhaustive.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SeparatorKind {
    Horizontal,
    /// Horizontal, reading the given label.
    Labelled(&'static str),
    /// Horizontal, dashed.
    Dashed,
    /// Vertical, between the groups of a row.
    Vertical,
}

impl SeparatorKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Labelled(_) => "horizontal, labelled",
            Self::Dashed => "horizontal, dashed",
            Self::Vertical => "vertical",
        }
    }
}

/// The room above and below a horizontal Separator sample, which leaves
/// something to point at: the showcase's own, gpui's `py_1`, as the theme
/// states none (unstated-sizes spec §3.1). The connector's plain line, under a native theme
/// with `widgets`, takes it only where it is no element of
/// docs/showcase-elements.toml; upstream's line -- a labelled or dashed
/// one, or any without a native theme or `widgets` -- takes it always. The
/// Separator's info says so.
pub(crate) const SEPARATOR_SAMPLE_ROOM: Rems = rems(0.25);

/// A `Separator` of `kind`, its line in the installed 0.8.0 theme's
/// `separator.color` through `Separator::color`.
pub(crate) fn separator(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    kind: SeparatorKind,
) -> Stateful<Div> {
    // The plain line under a 0.8.0 theme is the connector's: its thickness
    // is `separator.thickness`, which gpui-component's literal 1px line does
    // not take (gpui-component separator.rs:114-119).
    #[cfg(feature = "widgets")]
    if kind == SeparatorKind::Horizontal
        && let Some(look) = resolved(cx).and_then(|r| widgets::SeparatorLook::of(r).ok())
    {
        // A line of docs/showcase-elements.toml takes no room beyond its
        // own, as the iced and egui showcases lay it out; the others keep
        // some to point at.
        let listed = elements::listed_for(id).is_some();
        return widgets::Separator::horizontal()
            .info(
                ui,
                id,
                info::layout::native_separator(cx.theme(), &look, !listed),
            )
            .when(!listed, |separator| separator.py(SEPARATOR_SAMPLE_ROOM))
            .debug_selector(move || id.into());
    }
    let separator = match kind {
        SeparatorKind::Horizontal => Separator::horizontal(),
        SeparatorKind::Labelled(label) => Separator::horizontal().label(label),
        SeparatorKind::Dashed => Separator::horizontal_dashed(),
        SeparatorKind::Vertical => Separator::vertical(),
    };
    let native = resolved(cx);
    let line = native.map(|r| info::stated(r.separator.color));
    separator
        .when_some(line, |separator, line| separator.color(line))
        .info(ui, id, info::layout::separator(cx.theme(), kind, native))
        // A horizontal Separator's box is as tall as its label and no
        // taller: the line is an absolute child (gpui-component
        // separator.rs:114-119). The padding leaves something to point at. A
        // vertical one is as tall as its row: its box is `h_full` of the box
        // that reports it (:65), which stretches to the row.
        .map(|separator| match kind {
            SeparatorKind::Vertical => separator.self_stretch(),
            _ => separator.py(SEPARATOR_SAMPLE_ROOM),
        })
        .debug_selector(move || id.into())
}

/// The GroupBox variants, so the matches over them in `info::layout` are
/// exhaustive.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum GroupBoxKind {
    Normal,
    Fill,
    Outline,
}

impl GroupBoxKind {
    /// The name upstream gives the variant (group_box.rs, GroupBoxVariant).
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Fill => "Fill",
            Self::Outline => "Outline",
        }
    }
    fn variant(self) -> GroupBoxVariant {
        match self {
            Self::Normal => GroupBoxVariant::Normal,
            Self::Fill => GroupBoxVariant::Fill,
            Self::Outline => GroupBoxVariant::Outline,
        }
    }
}

/// A `GroupBox` of `kind` titled `title` around `content`, which `about`
/// describes in its info; its content refined by
/// `native_theme_gpui::geometry::group_box_content`, which sets the sides
/// `card.container(NONE)` states, and padded with `container_margin`, the
/// installed 0.8.0 theme's `layout.container_margin`, on a side it leaves
/// unstated ([`padded`]). A group box is a container, and
/// `layout.container_margin` is the padding inside containers
/// (platform-facts §2.20): it stands in for a Fill or Outline GroupBox's own
/// `p_4` and a Normal one's none (group_box.rs, `GroupBox`), as it does in a
/// card. Where the theme states no value gpui can take at a home the builder
/// reads, the content keeps upstream's look and padding (0.8.0 spec §10, rule 0).
#[allow(clippy::too_many_arguments)]
pub(crate) fn group_box(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    kind: GroupBoxKind,
    title: &'static str,
    content: impl IntoElement,
    about: &'static str,
    container_margin: Option<Pixels>,
) -> Stateful<Div> {
    // The theme the builder refines the content from, where it does.
    let native =
        resolved(cx).filter(|_| applies(cx, native_theme_gpui::geometry::group_box_content));
    let mut box_info = info::layout::group_box(cx.theme(), kind, native, container_margin, title)
        .instance("content", about);
    // `GroupBox::content_style` takes a refinement rather than being one.
    let content_style = native_info(
        StyleRefinement::default(),
        cx,
        native_theme_gpui::geometry::group_box_content,
        "group_box_content",
        &mut box_info,
    );
    let content_style = match (native, container_margin) {
        (Some(r), Some(margin)) => {
            let sides = native_theme_gpui::padding_of(&r.card.container(WidgetState::NONE));
            if sides.iter().any(Option::is_none) {
                box_info = box_info.geometry("container_margin");
            }
            padded(content_style, sides, Some(margin), Some(margin))
        }
        _ => content_style,
    };
    // The Outline variant is its line: the card's fill, its shadow and a
    // line 0 wide would draw it as the others, under adwaita.
    let content_style = if kind == GroupBoxKind::Outline {
        let lined = native.is_some_and(info::layout::card_lined);
        StyleRefinement {
            background: None,
            box_shadow: None,
            border_widths: if lined {
                content_style.border_widths.clone()
            } else {
                Default::default()
            },
            border_color: content_style.border_color.filter(|_| lined),
            ..content_style
        }
    } else {
        content_style
    };
    GroupBox::new()
        .with_variant(kind.variant())
        .content_style(content_style)
        .title(title)
        .child(content)
        .info(ui, id, box_info)
        .debug_selector(move || id.into())
}

/// A Normal `GroupBox` around a line reading `content`, titled `title` or
/// without a title, in the frame `native_theme_gpui::geometry::group_box`
/// gives it: the theme's group box, with its title inside.
pub(crate) fn themed_group_box(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    title: Option<&'static str>,
    content: &'static str,
) -> Stateful<Div> {
    let mut box_info = info::layout::themed_group_box(cx.theme(), resolved(cx), title)
        .instance("content", "a line of plain text");
    let styles = info::native_value(
        cx,
        native_theme_gpui::geometry::group_box,
        "group_box",
        &mut box_info,
    );
    let frame = GroupBox::new().with_variant(GroupBoxVariant::Normal);
    let frame = match styles {
        Some(styles) => {
            let content_style = match title {
                Some(_) => styles.content,
                None => styles.content_untitled,
            };
            refined(frame, Some(&styles.root))
                .title_style(styles.title)
                .content_style(content_style)
        }
        None => frame,
    };
    frame
        .when_some(title, GroupBox::title)
        .child(div().text_sm().child(content))
        .info(ui, id, box_info)
        .debug_selector(move || id.into())
}

/// A card: a Fill `GroupBox` with no title, `width` wide, around the text
/// `text`, whose Label reports itself as `text_id`. Its content is refined
/// by `native_theme_gpui::geometry::group_box_content`, which fills and edges it with
/// `card.container(NONE)`'s fill and stroke over the Fill variant's
/// `group_box` token (group_box.rs, `RenderOnce for GroupBox`) and sets the
/// padding sides it states, and padded with `container_margin`, the
/// installed 0.8.0 theme's `layout.container_margin`, on a side it leaves
/// unstated ([`padded`]), as [`group_box`] pads. Where the theme states
/// no value gpui can take at a home the builder reads, the card keeps
/// upstream's look and padding (0.8.0 spec §10, rule 0).
pub(crate) fn card(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    text_id: &'static str,
    text: &'static str,
    width: Pixels,
    container_margin: Option<Pixels>,
) -> Stateful<Div> {
    let native =
        resolved(cx).filter(|_| applies(cx, native_theme_gpui::geometry::group_box_content));
    let mut card_info = info::layout::card(cx.theme(), native, container_margin);
    let content_style = native_info(
        StyleRefinement::default(),
        cx,
        native_theme_gpui::geometry::group_box_content,
        "group_box_content",
        &mut card_info,
    );
    let content_style = match (native, container_margin) {
        (Some(r), Some(margin)) => {
            let sides = native_theme_gpui::padding_of(&r.card.container(WidgetState::NONE));
            if sides.iter().any(Option::is_none) {
                card_info = card_info.geometry("container_margin");
            }
            padded(content_style, sides, Some(margin), Some(margin))
        }
        _ => content_style,
    };
    GroupBox::new()
        .with_variant(GroupBoxVariant::Fill)
        .content_style(content_style)
        .w(width)
        .child(body_label(ui, cx, text_id, text))
        .info(ui, id, card_info)
        .debug_selector(move || id.into())
}

/// The space between the scroll area's sample labels, and the padding
/// round them: the showcase's own, gpui's `gap_2` and `p_3`, as the theme
/// states no such column (unstated-sizes spec §3.1). The area's info says so.
pub(crate) const SCROLL_SAMPLE_GAP: Rems = rems(0.5);
pub(crate) const SCROLL_SAMPLE_PADDING: Rems = rems(0.75);

/// A column of `items` small Labels, each reporting itself, `height` tall in
/// the showcase's frame, scrolled on `handle`: by the connector's
/// `widgets::scroll_area`, which makes the bar's room itself, or without the
/// `widgets` feature by gpui-component's scrollbar, kept clear of it by
/// `geometry::scrollbar_gutter`.
///
/// The frame is a box of its own around the scrolling viewport: framed
/// itself, the viewport would scroll its border with the content and draw
/// the scrollbar over the border's right edge.
pub(crate) fn scroll_area(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    height: Pixels,
    items: usize,
    handle: &gpui::ScrollHandle,
) -> Stateful<Div> {
    // Whether the connector wrote the installed 0.8.0 theme's scroll bar onto
    // gpui-base (`native_theme_gpui::base_layer::scrollbar_geometry`).
    let styled = applies(cx, native_theme_gpui::base_layer::scrollbar_geometry);
    let area_info = info::layout::scroll_area(cx.theme(), styled, items, resolved(cx));
    let column = v_flex()
        .gap(SCROLL_SAMPLE_GAP)
        .p(SCROLL_SAMPLE_PADDING)
        .children((1..=items).map(|n| {
            label(
                ui,
                cx,
                format!("{id}-item-{n}"),
                format!("Scrollable item #{n} - demonstrates scrollbar theming"),
            )
        }));
    #[cfg(feature = "widgets")]
    let viewport = {
        div()
            .id(SharedString::from(format!("{id}-viewport")))
            .size_full()
            .debug_selector(move || format!("{id}-viewport"))
            .child(native_theme_gpui::widgets::scroll_area(
                SharedString::from(format!("{id}-area")),
                handle,
                column,
            ))
    };
    #[cfg(not(feature = "widgets"))]
    let (viewport, area_info) = {
        use gpui_component::scroll::ScrollableElement as _;
        let _ = handle;
        let mut area_info = area_info;
        let viewport = native_info(
            div()
                .id(SharedString::from(format!("{id}-viewport")))
                .size_full()
                .debug_selector(move || format!("{id}-viewport"))
                .overflow_y_scrollbar(),
            cx,
            native_theme_gpui::geometry::scrollbar_gutter,
            "scrollbar_gutter",
            &mut area_info,
        )
        .child(column);
        (viewport, area_info)
    };
    div()
        .h(height)
        .w_full()
        .demo_frame(cx)
        .debug_selector(move || format!("{id}-frame"))
        .child(viewport)
        .info(ui, id, area_info)
        .debug_selector(move || id.into())
}

/// The Accordion of the Layout page: an item per `(title, answer id,
/// answer)`, open as `open` says, their title rows refined by
/// `native_theme_gpui::geometry::accordion_title`; a click on a title hands
/// `on_toggle` which are open after it. Each answer is a small Label that
/// reports itself.
pub(crate) fn accordion(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    items: [(&'static str, &'static str, SharedString); 3],
    open: [bool; 3],
    on_toggle: impl Fn(&[bool; 3], &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    // Which of the title rows and the edges the builders refine, where a
    // 0.8.0 theme is installed.
    let parts = value(cx, |r| {
        (
            native_theme_gpui::geometry::accordion_title(r).is_ok(),
            native_theme_gpui::geometry::accordion(r).is_ok(),
        )
    });
    let mut accordion_info = info::layout::accordion(cx.theme(), cx.reduce_motion(), open, parts);
    // `AccordionItem::title_style` takes a refinement rather than being one.
    let title_style = native_info(
        StyleRefinement::default(),
        cx,
        native_theme_gpui::geometry::accordion_title,
        "accordion_title",
        &mut accordion_info,
    );
    let edge = geometry(cx, native_theme_gpui::geometry::accordion).and_then(Result::ok);
    let hover = info::native_value(
        cx,
        native_theme_gpui::geometry::accordion_hover,
        "accordion_hover",
        &mut accordion_info,
    );
    let content_style = native_info(
        StyleRefinement::default(),
        cx,
        native_theme_gpui::geometry::accordion_content,
        "accordion_content",
        &mut accordion_info,
    );
    items
        .into_iter()
        .zip(open)
        .fold(
            // The edge colour lands on the Accordion's card and on each
            // item's line (gpui-component accordion.rs:117-123, :440-446).
            native_info(
                Accordion::new(id),
                cx,
                native_theme_gpui::geometry::accordion,
                "accordion",
                &mut accordion_info,
            )
            .on_toggle_click(move |open, window, cx| {
                on_toggle(&[0, 1, 2].map(|ix| open.contains(&ix)), window, cx)
            }),
            |accordion, ((title, answer_id, answer), open)| {
                accordion.item(|item| {
                    let item = refined(item, edge.as_ref())
                        .title_style(title_style.clone())
                        .content_style(content_style.clone())
                        .title(title)
                        .open(open)
                        .child(label(ui, cx, answer_id, answer));
                    match hover.clone() {
                        Some(hover) => item.hover(move |_| hover),
                        None => item,
                    }
                })
            },
        )
        .info(ui, id, accordion_info)
        .debug_selector(move || id.into())
}

/// The Basic page's two expanders, as `spec` describes them: an item per
/// `(title, body id, body)`, open as `open` says; a click on a title hands
/// `on_toggle` which are open after it. Each body is a body-text Label that
/// reports itself. Under an installed 0.8.0 theme the showcase draws them as
/// `expander.*` states them ([`native_expander`]); without one they are
/// upstream's Accordion, an item each.
pub(crate) fn expander(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    spec: ExpanderSpec,
    on_toggle: impl Fn(&[bool; 2], &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx)
        && let Ok(look) = native_theme_gpui::widgets::ExpanderLook::of(r)
    {
        return native_expander(ui, cx, r, &look, spec, Rc::new(on_toggle));
    }
    let ExpanderSpec {
        id,
        items,
        open,
        width,
        ..
    } = spec;
    let expander_info = info::layout::expander(
        cx.theme(),
        cx.reduce_motion(),
        items.map(|(title, _, _)| title),
        open,
    );
    let accordion = Accordion::new(id)
        .w(width)
        .on_toggle_click(move |open, window, cx| {
            on_toggle(&[open.contains(&0), open.contains(&1)], window, cx)
        });
    items
        .into_iter()
        .zip(open)
        .fold(accordion, |accordion, ((title, body_id, body), open)| {
            accordion.item(move |item| {
                item.title(title)
                    .open(open)
                    .child(body_label(ui, cx, body_id, body))
            })
        })
        .info(ui, id, expander_info)
        .debug_selector(move || id.into())
}

/// What [`expander`] draws: the expander `id`, its two items as (title,
/// body id, body), whether each is open, its width, and `layout.widget_gap`,
/// which parts a theme-drawn expander's items and a title from its body
/// where the theme states its frame.
pub(crate) struct ExpanderSpec {
    pub id: &'static str,
    pub items: [(&'static str, &'static str, &'static str); 2],
    pub open: [bool; 2],
    pub width: Pixels,
    #[cfg(feature = "widgets")]
    pub gap: Option<Pixels>,
}

/// [`expander`] under an installed 0.8.0 theme: the connector's
/// `widgets::Expander`, which draws it as `expander.*` states it
/// (`widgets::ExpanderLook`), its items, title rows, arrows and titles
/// recorded as the list's elements (`elements::part_observer`), the whole
/// reporting itself.
#[cfg(feature = "widgets")]
fn native_expander(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    r: &native_theme::ResolvedTheme,
    look: &native_theme_gpui::widgets::ExpanderLook,
    spec: ExpanderSpec,
    on_toggle: ExpanderToggle,
) -> Stateful<Div> {
    use native_theme_gpui::widgets::{Expander, ExpanderItem};
    let ExpanderSpec {
        id,
        items,
        open,
        width,
        gap,
    } = spec;
    let expander_info = info::layout::native_expander(
        r,
        cx.theme(),
        look,
        items.map(|(title, _, _)| title),
        open,
        gap,
    );
    let expander = Expander::new(id).on_toggle(move |ix, now, window, cx| {
        let mut next = open;
        if let Some(item) = next.get_mut(ix) {
            *item = now;
        }
        on_toggle(&next, window, cx);
    });
    let expander = match gap {
        Some(gap) => expander.gap(gap),
        None => expander,
    };
    let expander = match elements::part_observer(ui, id) {
        Some(observer) => expander.parts(observer),
        None => expander,
    };
    items
        .into_iter()
        .zip(open)
        .fold(expander, |expander, ((title, body_id, body), open)| {
            expander.item(
                ExpanderItem::new(title)
                    .open(open)
                    .child(body_label(ui, cx, body_id, body)),
            )
        })
        .w_full()
        .info(ui, id, expander_info)
        .w(width)
        .debug_selector(move || id.into())
}

/// The Layout page's `Collapsible`, `open` or not: `id` is its info's id
/// and debug selector, `toggle` its toggle Button's and `content` its
/// Label's. The Button shows `icon`, of the chosen icon theme: ChevronDown
/// while `open`, ChevronRight while not.
pub(crate) struct DemoCollapsible {
    pub id: &'static str,
    pub toggle: &'static str,
    pub content: &'static str,
    pub open: bool,
    pub icon: SampleIcon,
}

/// The padding round the Collapsible sample's content: the showcase's own,
/// gpui's `p_3`, as the theme states none for it (unstated-sizes spec §3.1). The
/// Collapsible's info says so.
pub(crate) const COLLAPSIBLE_CONTENT_PADDING: Rems = rems(0.75);

/// A `Collapsible` toggled by an upstream Ghost Button that runs
/// `on_toggle`, over a small Label, as `spec` describes it. The Collapsible,
/// the Button and the Label each report themselves.
pub(crate) fn collapsible(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    spec: DemoCollapsible,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let DemoCollapsible {
        id,
        toggle,
        content,
        open,
        icon,
    } = spec;
    // `Button::icon` takes an `Icon` (`ButtonIcon`) alone (button/button.rs).
    let icon = icon.svg_only();
    let text = if open {
        "Click to collapse"
    } else {
        "Click to expand"
    };
    let button = labelled(ui, cx, Button::new(toggle), toggle, text)
        .ghost()
        .when_some(icon.icon(), |button, icon| button.icon(icon))
        .on_click(on_toggle);
    // `InfoExt::info` by path: `ButtonVariants::info` picks the Info variant.
    let button = InfoExt::info(
        button,
        ui,
        toggle,
        info::layout::collapsible_toggle(cx.theme(), open, text, &icon),
    )
    .debug_selector(move || toggle.into());
    gpui_component::collapsible::Collapsible::new()
        .open(open)
        .child(button)
        .content(v_flex().p(COLLAPSIBLE_CONTENT_PADDING).child(label(
            ui,
            cx,
            content,
            "This content is shown when collapsible is open.",
        )))
        .info(ui, id, info::layout::collapsible(cx.theme(), open))
        .debug_selector(move || id.into())
}

/// The padding of a Carousel slide, and between its title and its caption:
/// the showcase's own, gpui's `p_4` and `gap_1`, as the theme states no
/// slide (unstated-sizes spec §3.1). Each slide's info says so.
pub(crate) const CAROUSEL_SLIDE_PADDING: Rems = rems(1.);
pub(crate) const CAROUSEL_SLIDE_GAP: Rems = rems(0.25);

/// The Carousel over `state`, `width` wide with slides `height` tall: a
/// slide per `CAROUSEL_SLIDES` entry, a page button for each, and its
/// previous and next controls. The last page button carries
/// `PROBE_CAROUSEL_LAST`.
pub(crate) fn carousel(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<CarouselState>,
    width: Pixels,
    height: Pixels,
) -> Stateful<Div> {
    let t = cx.theme();
    let selected = state.read(cx).selected_index();
    let slides = CAROUSEL_SLIDES
        .iter()
        .enumerate()
        .map(|(ix, (title, caption))| {
            let slide_id = SharedString::from(format!("{id}-slide-{}", ix.saturating_add(1)));
            let selector = slide_id.clone();
            CarouselItem::new((id, ix), ix, state).child(
                v_flex()
                    .size_full()
                    .justify_center()
                    .gap(CAROUSEL_SLIDE_GAP)
                    .p(CAROUSEL_SLIDE_PADDING)
                    .rounded(t.radius)
                    .bg(t.muted)
                    .child(Label::new(*title).font_semibold())
                    .child(
                        Label::new(*caption)
                            .text_sm()
                            .text_color(t.muted_foreground),
                    )
                    .info(
                        ui,
                        slide_id,
                        info::layout::carousel_slide(t, ix, title, caption),
                    )
                    .size_full()
                    .debug_selector(move || selector.to_string()),
            )
        });
    let last = CAROUSEL_SLIDES.len().saturating_sub(1);
    let pages = (0..CAROUSEL_SLIDES.len()).map(|ix| {
        let page_id = SharedString::from(format!("{id}-page-{}", ix.saturating_add(1)));
        let selector = page_id.clone();
        let page = CarouselPaginationItem::new(page_id.clone(), ix, state)
            .child(SharedString::from(ix.saturating_add(1).to_string()))
            .info(
                ui,
                page_id,
                info::layout::carousel_page(t, ix, selected == Some(ix)),
            )
            .debug_selector(move || selector.to_string());
        // The last page button is the self-test's way into the carousel:
        // the previous and next controls place themselves absolutely
        // outside the frame, so a wrapper around one of those would take
        // it out of the flow.
        if ix == last {
            probe(PROBE_CAROUSEL_LAST, page).into_any_element()
        } else {
            page.into_any_element()
        }
    });
    Carousel::new(id, state)
        .w(width)
        .child(CarouselContent::new(state).h(height).children(slides))
        .child(CarouselPagination::new().children(pages))
        // The carousel's own slide controls. They take the same state as
        // the viewport and position themselves outside the frame
        // (`carousel/carousel.rs:780-791`), so they belong to the carousel
        // rather than beside it.
        .child(CarouselPrevious::new(state))
        .child(CarouselNext::new(state))
        .info(ui, id, info::layout::carousel(t, cx.reduce_motion()))
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// The Steppers of the Layout page.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StepperKind {
    /// Horizontal, each step showing its icon at the platform's small icon
    /// size.
    Icons,
    /// Vertical, each step showing its number.
    Numbers,
}

impl StepperKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Icons => "horizontal, icons",
            Self::Numbers => "vertical, numbered",
        }
    }
}

/// A `Stepper` of `kind` through `STEPPER_STEPS`, `step` the current one; a
/// click on a step hands `on_click` its index. An Icons Stepper's steps show
/// `icons`, one per step, of the chosen icon theme, and their number where
/// that theme has none. Each step's label is a small Label that reports
/// itself.
pub(crate) fn stepper(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    kind: StepperKind,
    step: usize,
    icons: &[SampleIcon],
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let labelled: Vec<(&str, SampleIcon)> = match kind {
        // `StepperItem::icon` takes an `Icon` alone (stepper/item.rs).
        StepperKind::Icons => STEPPER_STEPS
            .iter()
            .map(|(text, _)| *text)
            .zip(icons.iter().map(SampleIcon::svg_only))
            .collect(),
        StepperKind::Numbers => Vec::new(),
    };
    let mut stepper_info =
        info::layout::stepper(cx.theme(), kind, step, STEPPER_STEPS.len(), &labelled);
    // The indicator is a circle (stepper/trigger.rs:142-147) around the
    // icon it is given, which keeps its size (`:162-163`): the installed
    // 0.8.0 theme's `icons.sizes.small`, where it states one.
    let size = if labelled.iter().any(|(_, icon)| icon.shown()) {
        info::native_value(
            cx,
            native_theme_gpui::geometry::icon_size_small,
            "icon_size_small",
            &mut stepper_info,
        )
    } else {
        None
    };
    let stepper = match kind {
        StepperKind::Icons => Stepper::new(id),
        StepperKind::Numbers => Stepper::new(id).vertical(),
    };
    stepper
        .selected_index(step)
        .items(STEPPER_STEPS.iter().enumerate().map(|(ix, (text, _))| {
            let item = StepperItem::new().child(
                label(ui, cx, format!("{id}-step-{}", ix.saturating_add(1)), *text)
                    // Where the step lays its icon, across the two alike.
                    .self_start(),
            );
            let icon = labelled.get(ix).and_then(|(_, icon)| icon.sized(size));
            match icon {
                Some(icon) => item.icon(icon),
                None => item,
            }
        }))
        .on_click(on_click)
        .info(ui, id, stepper_info)
        .debug_selector(move || id.into())
}

/// A `Breadcrumb` through `pages`, each showing its page when clicked, to
/// `current`, the last, which takes no click: the connector's where the
/// theme states one, else gpui-component's.
pub(crate) fn breadcrumb(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    pages: &[Page],
    current: Page,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let Some(crumbs_info) =
        value(cx, |r| info::layout::native_breadcrumb(r, pages, current)).flatten()
    {
        return widgets::Breadcrumb::new("layout-breadcrumb-native")
            .children(pages.iter().map(|&page| {
                widgets::BreadcrumbItem::new(page.label()).on_click(move |_, window, cx| {
                    window.dispatch_action(Box::new(ShowPage(page.index())), cx);
                })
            }))
            .child(current.label())
            .info(ui, id, crumbs_info)
            .self_start_dir(cx)
            .debug_selector(move || id.into());
    }
    Breadcrumb::new()
        .children(pages.iter().map(|&page| {
            BreadcrumbItem::new(page.label()).on_click(move |_, window, cx| {
                window.dispatch_action(Box::new(ShowPage(page.index())), cx)
            })
        }))
        .child(BreadcrumbItem::new(current.label()))
        .info(ui, id, info::layout::breadcrumb(cx.theme(), pages, current))
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// The width the Layout page's Form gives its labels: the showcase's own,
/// narrower than upstream's 140px default (form/field.rs:30). The model
/// states no form.
const FORM_LABEL_WIDTH: Pixels = px(100.);

/// An `Input` over `state` in a Form's field, as wide as the field: the
/// Inputs page's refined, enabled field ([`text_field`]).
fn field_input(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<InputState>,
) -> Stateful<Div> {
    text_field(
        ui,
        cx,
        id,
        state,
        InputField::Refined,
        false,
        relative(1.).into(),
        FieldSample::Plain,
    )
}

/// The error the Layout page's Username field shows, a fixed one.
pub(crate) const FORM_ERROR: &str = "This username is already taken.";

/// The horizontal `Form` of the Layout page: a required Name field over
/// `name`, an Email field over `email` with a description, and a Username
/// field over `username` showing [`FORM_ERROR`]. The Form reports for its
/// Fields, and each field's Input reports itself.
pub(crate) fn form(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    (name_id, name): (&'static str, &Entity<InputState>),
    (email_id, email): (&'static str, &Entity<InputState>),
    (username_id, username): (&'static str, &Entity<InputState>),
) -> Stateful<Div> {
    Form::horizontal()
        .label_width(FORM_LABEL_WIDTH)
        .child(
            Field::new()
                .label("Name")
                .required(true)
                .child(field_input(ui, cx, name_id, name)),
        )
        .child(
            Field::new()
                .label("Email")
                .description("We will never share your email.")
                .child(field_input(ui, cx, email_id, email)),
        )
        .child(
            Field::new()
                .label("Username")
                .error(FORM_ERROR)
                .child(field_input(ui, cx, username_id, username)),
        )
        .info(ui, id, info::layout::form(cx.theme(), FORM_LABEL_WIDTH))
        .debug_selector(move || id.into())
}

/// The Layout page's `Settings`: two sections of one page each, `Appearance`
/// under the heading "General" and `Keyboard` under "Input" (`SettingSection`),
/// their pages of fields upstream builds, each group kept clear of the page's
/// scrollbar by `geometry::scrollbar_gutter`, and a whole-row item carrying
/// `PROBE_SETTINGS_ROW`. A `SettingGroup` is not an element the showcase can
/// wrap, so the Settings reports for them. `state` is the showcase's, which
/// [`reveal_word_wrap`] asks to reveal the item "Word Wrap", whose id is
/// `LAYOUT_SETTINGS_WORD_WRAP`.
pub(crate) fn settings(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<SettingsState>,
) -> Stateful<Div> {
    let mut settings_info = info::layout::settings(cx.theme());
    // One refinement for the three groups, so its line is recorded once.
    let gutter = native_info(
        StyleRefinement::default(),
        cx,
        native_theme_gpui::geometry::scrollbar_gutter,
        "scrollbar_gutter",
        &mut settings_info,
    );
    let group = |title: &'static str| refined(SettingGroup::new(), Some(&gutter)).title(title);
    let appearance = SettingPage::new("Appearance")
        .description("Customize the look and feel")
        .default_open(true)
        .group(
            group("Theme")
                .item(
                    SettingItem::new(
                        "Dark Mode",
                        SettingField::switch(|_cx| false, |_val, _cx| {}),
                    )
                    .description("Toggle dark appearance"),
                )
                // The row probe is a whole-row item
                // (setting/item.rs, SettingItem::render): a field's
                // slot is only as wide as its content, so it would
                // not span the row.
                .item(SettingItem::render(|_, _, _| {
                    div()
                        .w_full()
                        .h(px(1.))
                        .debug_selector(|| PROBE_SETTINGS_ROW.into())
                }))
                .item(SettingItem::new(
                    "Accent Color",
                    SettingField::dropdown(
                        vec![
                            ("blue".into(), "Blue".into()),
                            ("green".into(), "Green".into()),
                            ("red".into(), "Red".into()),
                        ],
                        |_cx| "blue".into(),
                        |_val, _cx| {},
                    ),
                )),
        )
        .group(
            group("Editor")
                .item(SettingItem::new(
                    "Font Size",
                    SettingField::input(|_cx| "14".into(), |_val, _cx| {}),
                ))
                .item(
                    SettingItem::new(
                        "Word Wrap",
                        SettingField::checkbox(|_cx| true, |_val, _cx| {}),
                    )
                    .id(LAYOUT_SETTINGS_WORD_WRAP),
                ),
        );
    let keyboard = SettingPage::new("Keyboard")
        .description("Keyboard shortcuts and input")
        .group(group("Shortcuts").item(SettingItem::new(
            "Vim Mode",
            SettingField::switch(|_cx| false, |_val, _cx| {}),
        )));
    Settings::new(id)
        .state(state)
        .section(SettingSection::new("General").page(appearance))
        .section(SettingSection::new("Input").page(keyboard))
        .info(ui, id, settings_info)
        .size_full()
        .debug_selector(move || id.into())
}

/// The Layout page's Secondary Button reading "Reveal Word Wrap", refined by
/// `geometry::button`, whose click asks `state`, the [`settings`]' own, to
/// reveal the item "Word Wrap" (`SettingsState::reveal_item`), which
/// notifies the state itself.
pub(crate) fn reveal_word_wrap(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    state: &Entity<SettingsState>,
) -> Stateful<Div> {
    let kind = ButtonKind::Secondary;
    let mut button_info = info::layout::reveal_word_wrap(info::buttons::button(
        cx.theme(),
        kind,
        ButtonState::Idle,
        false,
        false,
        None,
        button_theme(cx),
    ));
    let state = state.clone();
    let button = labelled(
        ui,
        cx,
        native_info(
            kind.apply(Button::new(LAYOUT_SETTINGS_REVEAL), cx),
            cx,
            native_theme_gpui::geometry::button,
            "button",
            &mut button_info,
        ),
        LAYOUT_SETTINGS_REVEAL,
        "Reveal Word Wrap",
    )
    .on_click(move |_ev, _window, cx| {
        state.update(cx, |state, cx| {
            #[allow(
                clippy::disallowed_methods,
                reason = "reveal_item's panic is a debug_assert! in the Settings' next render \
                          where two items carry the id (gpui-component 0.13.0 \
                          src/setting/reveal.rs:50-53), and the sample gives \
                          LAYOUT_SETTINGS_WORD_WRAP to one item, Word Wrap"
            )]
            state.reveal_item(LAYOUT_SETTINGS_WORD_WRAP, cx);
        });
    });
    InfoExt::info(button, ui, LAYOUT_SETTINGS_REVEAL, button_info)
        .debug_selector(|| LAYOUT_SETTINGS_REVEAL.into())
}

/// The Layout page's `GridLayout` over `state`, `width` wide: gpui-component's
/// `grid_layout`, its gap, motion, rings, placeholder and grip upstream's
/// (gpui-component grid_layout.rs:40-105), holding GRID_LAYOUT_ITEMS as cards
/// framed as the showcase frames every demonstration.
pub(crate) fn grid_layout_sample(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<GridLayoutState>,
    width: Pixels,
) -> Stateful<Div> {
    grid_layout(id, state, cx)
        .w(width)
        .items(GRID_LAYOUT_ITEMS.map(|card| {
            GridItem::new(card.id).rounded(cx.theme().radius).child(
                div()
                    .size_full()
                    .demo_frame(cx)
                    .bg(cx.theme().background)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .child(card.label)
                    .debug_selector(move || card.id.into()),
            )
        }))
        .info(ui, id, info::layout::grid_layout(cx.theme()))
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

// ---------------------------------------------------------------------------
// The Overlays page
// ---------------------------------------------------------------------------

/// The edges of the window a Sheet of the showcase slides in at, so the
/// matches over them in `info` are exhaustive.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SheetSide {
    Right,
    Bottom,
}

impl SheetSide {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Right => "Right",
            Self::Bottom => "Bottom",
        }
    }
}

/// The overlays the Overlays page's Buttons open.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Overlay {
    Dialog,
    AlertDialog,
    Sheet(SheetSide),
}

impl Overlay {
    /// The variant of the Button that opens it: the AlertDialog asks to
    /// discard, so its Button is a Danger one.
    pub(crate) fn button_kind(self) -> ButtonKind {
        match self {
            Self::AlertDialog => ButtonKind::Danger,
            Self::Dialog | Self::Sheet(_) => ButtonKind::Bordered,
        }
    }
}

/// The items of the Overlays page's two menus: a group, then, after a
/// separator, one more, and, after a second separator, a danger item
/// (`PopupMenuItem::danger`).
pub(crate) const SAMPLE_MENU: ([&str; 3], &str, &str) =
    (["Cut", "Copy", "Paste"], "Select All", "Delete");

/// The row after `SAMPLE_MENU`'s second part that opens a submenu, and the
/// submenu's one item, in the words of egui's showcase.
pub(crate) const SAMPLE_SUBMENU: (&str, &str) = ("A submenu", "A submenu item");

/// `menu` holding `SAMPLE_MENU` and `SAMPLE_SUBMENU`, each item running
/// `gpui::NoAction`.
fn sample_menu(menu: PopupMenu, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let (first, last, danger) = SAMPLE_MENU;
    let (submenu, item) = SAMPLE_SUBMENU;
    first
        .iter()
        .fold(menu, |menu, &label| {
            menu.menu(label, Box::new(gpui::NoAction))
        })
        .separator()
        .menu(last, Box::new(gpui::NoAction))
        .submenu(submenu, window, cx, move |menu, _, _| {
            menu.menu(item, Box::new(gpui::NoAction))
        })
        .separator()
        .item(
            PopupMenuItem::new(danger)
                .action(Box::new(gpui::NoAction))
                .danger(),
        )
}

/// A Button of the variant `overlay` asks for, refined by `geometry::button`,
/// reading `label`; a click runs `on_click`, which opens `overlay`. The
/// AlertDialog's is the connector's destructive button, whose fill and label
/// the theme states: a Danger Button is filled with `ThemeColor`'s one
/// `button_danger`.
pub(crate) fn overlay_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    overlay: Overlay,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let (Some(r), Overlay::AlertDialog) = (resolved(cx), overlay) {
        let variant = native_theme::ButtonVariant::Destructive;
        let drawn_as = info::buttons::NativeButton {
            query: native_theme::ButtonQuery::from(variant),
            toolbar: false,
            icon: false,
            loading: false,
        };
        let button = widgets::Button::new(id)
            .label(label)
            .variant(variant)
            .on_click(on_click);
        return theme_drawn_button(ui, r, id, button, drawn_as, |info| {
            info.instance("opens", info::overlays::ALERT_TRIGGER_OPENS)
        });
    }
    let kind = overlay.button_kind().built(cx);
    let mut button_info = info::overlays::trigger(cx.theme(), overlay, kind, button_theme(cx));
    let button = native_info(
        kind.apply(Button::new(id), cx),
        cx,
        native_theme_gpui::geometry::button,
        "button",
        &mut button_info,
    );
    let button = kind.at_rest(button, cx, &mut button_info);
    let button = labelled(ui, cx, button, id, label).on_click(on_click);
    // `InfoExt::info` by path: `ButtonVariants::info` picks the Info variant.
    InfoExt::info(button, ui, id, button_info).debug_selector(move || id.into())
}

/// The Overlays page's Dialog: `dialog`, titled, holding `icon`, of the
/// chosen icon theme, beside a description, the installed 0.8.0 theme's
/// `layout.widget_gap` apart, read as each frame builds it -- the description
/// alone where that theme has none -- over a footer whose Close Button
/// closes it.
///
/// The Dialog reports itself on its title, its content and its footer; the
/// Button in the footer reports itself (showcase-app spec §4.3.1).
#[cfg(not(feature = "widgets"))]
pub(crate) fn confirm_dialog(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    dialog: Dialog,
    icon: &SampleIcon,
) -> Dialog {
    let gap = metric(cx, native_theme_gpui::geometry::widget_gap);
    let frame = info::built(cx, native_theme_gpui::geometry::dialog, "dialog");
    let description = info::built(
        cx,
        native_theme_gpui::geometry::dialog_description,
        "dialog_description",
    );
    let entrance = themed_entrance(cx);
    let mut dialog_info = info::overlays::dialog(
        cx.theme(),
        cx.reduce_motion(),
        entrance_of(&entrance),
        frame.applies(),
        description.applies(),
        icon,
    );
    let dialog = dialog_frame(dialog, frame, entrance, cx, &mut dialog_info);
    let title = dialog_title(cx, "Confirm Action", &mut dialog_info);
    // A `DialogDescription` is built anew for every frame, so what the
    // refinement records is recorded once, here, and applied there.
    let description_style = refined(
        StyleRefinement::default(),
        description.record(&mut dialog_info).as_ref(),
    );
    let size = message_icon_size(cx, icon.shown(), &mut dialog_info);
    let drawn = icon.glyph_at(size.as_ref());
    if icon.shown() && gap.is_some() {
        dialog_info = dialog_info.geometry("widget_gap");
    }
    let footer = native_info(
        DialogFooter::new(),
        cx,
        native_theme_gpui::geometry::dialog_footer,
        "dialog_footer",
        &mut dialog_info,
    );
    let mut close_info = info::overlays::dialog_close(cx.theme(), button_theme(cx));
    // DialogClose builds the Button and hands it over
    // (dialog/footer.rs:83-88), so the refinement is made here and applied
    // there.
    let close_style = native_info(
        StyleRefinement::default(),
        cx,
        native_theme_gpui::geometry::button,
        "button",
        &mut close_info,
    );
    let close = DialogClose::new().trigger({
        let ui = ui.clone();
        move |button| {
            // In a row, so the Button's info is as wide as the Button:
            // DialogClose puts its trigger in a block, which would stretch
            // it across the footer (gpui-base dialog.rs, DialogClose).
            h_row(cx).justify_flex_end().child(
                InfoExt::info(
                    labelled(&ui, cx, button.refine_style(&close_style), "close", "Close"),
                    &ui,
                    OVERLAYS_DIALOG_CLOSE,
                    close_info,
                )
                .debug_selector(|| OVERLAYS_DIALOG_CLOSE.into()),
            )
        }
    });
    let title = title
        .info(ui, "overlays-dialog-title", dialog_info.clone())
        .debug_selector(|| "overlays-dialog-title".into());
    let footer = footer
        .child(close)
        .info(ui, OVERLAYS_DIALOG_FOOTER, dialog_info.clone())
        .debug_selector(|| OVERLAYS_DIALOG_FOOTER.into());
    let ui = ui.clone();
    dialog
        .title(title)
        .footer(footer)
        .content(move |content, _window, cx| {
            content.child(
                with_gap(h_row(cx), gap)
                    .items_start()
                    .children(drawn.clone())
                    .child(
                        DialogDescription::new()
                            .refine_style(&description_style)
                            .child("This cannot be undone."),
                    )
                    .info(&ui, "overlays-dialog-content", dialog_info.clone())
                    .debug_selector(|| "overlays-dialog-content".into()),
            )
        })
}

/// The Overlays page's AlertDialog: `alert`, refined by `geometry::dialog`,
/// capped at `geometry::dialog_max_width` and entering as
/// `geometry::dialog_entrance` gives, with `icon`, of the chosen
/// icon theme -- none where that theme has none -- a title, a description,
/// and Keep and Discard buttons. It reports itself on the icon, the title
/// and the description, the parts the showcase builds.
pub(crate) fn alert_dialog(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    alert: AlertDialog,
    icon: &SampleIcon,
) -> AlertDialog {
    let frame = info::built(cx, native_theme_gpui::geometry::dialog, "dialog");
    let entrance = themed_entrance(cx);
    let mut alert_info = info::overlays::alert_dialog(
        cx.theme(),
        cx.reduce_motion(),
        entrance_of(&entrance),
        frame.applies(),
        icon,
    );
    let alert = refined(alert, frame.record(&mut alert_info).as_ref());
    let alert = match entrance {
        Some(Ok(Some(entrance))) => {
            alert_info = alert_info.geometry("dialog_entrance");
            alert.entrance(entrance)
        }
        Some(Err(unstated)) => {
            alert_info = alert_info.unmapped("dialog_entrance", unstated);
            alert
        }
        Some(Ok(None)) | None => alert,
    };
    let alert = if placed(cx, &mut alert_info) {
        alert.centered()
    } else {
        alert
    };
    // An AlertDialog has no `max_w` of its own; `Styled::max_w` lands on the
    // surface through the refinement (dialog/dialog.rs:918).
    let alert = match value(cx, native_theme_gpui::geometry::dialog_max_width) {
        Some(Ok(Some(width))) => {
            alert_info = alert_info.geometry("dialog_max_width");
            alert.max_w(width)
        }
        _ => alert,
    };
    let size = message_icon_size(cx, icon.shown(), &mut alert_info);
    let drawn = icon.glyph_at(size.as_ref());
    let footer = alert_footer(ui, cx, &mut alert_info);
    let alert = match drawn {
        Some(drawn) => alert.icon(
            drawn
                .info(ui, "overlays-alert-dialog-icon", alert_info.clone())
                .debug_selector(|| "overlays-alert-dialog-icon".into()),
        ),
        None => alert,
    };
    alert
        // Plain text: upstream names the dialog to a screen reader from a
        // title that is no element (dialog/dialog.rs, `plain_text`).
        .title("Discard changes?")
        .description(
            "The edits made since the last save will be lost."
                .info(ui, "overlays-alert-dialog-description", alert_info)
                .debug_selector(|| "overlays-alert-dialog-description".into()),
        )
        // What Escape and Enter run, whichever buttons the footer holds.
        .button_props(
            DialogButtonProps::default()
                .ok_text("Discard")
                .ok_variant(ButtonVariant::Danger)
                .cancel_text("Keep")
                .show_cancel(true),
        )
        .footer(footer)
}

/// The AlertDialog's footer: upstream's `DialogFooter`, refined by
/// `geometry::dialog_footer`, over the page's own Buttons, Keep and Discard,
/// as high and as wide as the theme's. Each runs the action upstream's own
/// button runs, and as that one from a focus node of its own inside the
/// dialog, wherever the focus is (dialog/dispatch_anchor.rs,
/// `DialogDispatchAnchor`).
fn alert_footer(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    alert_info: &mut WidgetInfo,
) -> gpui_component::dialog::DialogFooter {
    let [keep, discard] = [cx.focus_handle(), cx.focus_handle()];
    let anchor = |handle: &gpui::FocusHandle| div().absolute().size_0().track_focus(handle);
    let (keep_anchor, discard_anchor) = (anchor(&keep), anchor(&discard));
    native_info(
        gpui_component::dialog::DialogFooter::new(),
        cx,
        native_theme_gpui::geometry::dialog_footer,
        "dialog_footer",
        alert_info,
    )
    .child(
        action_button(
            ui,
            cx,
            ALERT_KEEP,
            "Keep",
            "cancels: dispatches Cancel, as Escape does",
            move |_, window, cx| keep.dispatch_action(&gpui_base::actions::Cancel, window, cx),
        )
        .child(keep_anchor),
    )
    .child(
        action_button_of(
            ui,
            cx,
            ButtonKind::Danger,
            ALERT_DISCARD,
            "Discard",
            "confirms: dispatches Confirm, which runs AlertDialog::on_ok and closes the alert",
            move |_, window, cx| {
                let confirm = gpui_base::actions::Confirm { secondary: false };
                discard.dispatch_action(&confirm, window, cx);
            },
        )
        .child(discard_anchor),
    )
}

/// The debug selectors of the AlertDialog's two Buttons.
pub(crate) const ALERT_KEEP: &str = "overlays-alert-dialog-keep";
pub(crate) const ALERT_DISCARD: &str = "overlays-alert-dialog-discard";

/// The size of the icon beside a dialog's message: `dialog.icon`'s where the
/// installed 0.8.0 theme states it, else its icon sizes' dialog size
/// (`geometry::icon_size_dialog`), which is that of the icons in a dialog's
/// window and not of its message (KDE's are 64 and 32). Recorded in
/// `dialog_info` where the icon is `shown`.
fn message_icon_size(cx: &App, shown: bool, dialog_info: &mut WidgetInfo) -> Option<Size> {
    let stated = resolved(cx)
        .map(|r| &r.dialog.icon)
        .filter(|icon| icon.stated.contains(native_theme::IconStated::SIZE))
        .map(|icon| icon.size);
    if let Some(size) = stated {
        if shown {
            *dialog_info = std::mem::take(dialog_info).config(
                "icon size",
                format!("dialog.icon.size, {}px", info::px_text(size)),
            );
        }
        return Some(Size::Size(px(size)));
    }
    let size = info::built(
        cx,
        native_theme_gpui::geometry::icon_size_dialog,
        "icon_size_dialog",
    );
    let value = size.value().copied();
    if shown {
        let _ = size.record(dialog_info);
    }
    value
}

/// The Overlays page's Dialog as the connector's: `dialog`, titled, holding
/// `icon`, of the chosen icon theme, beside a line of text, the installed
/// 0.8.0 theme's `layout.widget_gap` apart, with OK and Cancel. It reports
/// itself on its body, the part the showcase builds.
#[cfg(feature = "widgets")]
pub(crate) fn confirm_dialog(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    dialog: widgets::Dialog,
    icon: &SampleIcon,
) -> widgets::Dialog {
    let drawn = resolved(cx).and_then(|r| Some((r, widgets::DialogLook::of(r).ok()?)));
    let mut body_info = match &drawn {
        Some((r, look)) => info::overlays::drawn_dialog(cx.theme(), r, look, icon),
        None => info::overlays::dialog(
            cx.theme(),
            cx.reduce_motion(),
            info::chrome::ThemedEntrance::Unstated,
            false,
            true,
            icon,
        ),
    };
    let size = message_icon_size(cx, icon.shown(), &mut body_info);
    let glyph = icon.glyph_at(size.as_ref());
    dialog
        .title("Confirm Action")
        .buttons(
            widgets::DialogButton::new("OK"),
            widgets::DialogButton::new("Cancel"),
        )
        .text(
            with_gap(
                h_row(cx),
                metric(cx, native_theme_gpui::geometry::widget_gap),
            )
            .items_start()
            .children(glyph)
            .child("This cannot be undone.")
            .info(ui, "overlays-dialog-content", body_info)
            .debug_selector(|| "overlays-dialog-content".into()),
        )
}

/// The Overlays page's Dialog with a button row by roles: `dialog`, titled,
/// over a line of text it reports itself on, with Help, OK, Apply and Cancel
/// in the application's order, which the theme places
/// (`Dialog::role_buttons`, kde-more.md K66, K375 to K377); OK and Cancel
/// close it, Help and Apply leave it open, as K66's demo has them.
#[cfg(feature = "widgets")]
pub(crate) fn role_dialog(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    dialog: widgets::Dialog,
) -> widgets::Dialog {
    use native_theme::DialogButtonRole as Role;
    let row = resolved(cx).map(|r| {
        let roles = [Role::Help, Role::Accept, Role::Apply, Role::Reject];
        match r.dialog.button_places(&roles) {
            Some(_) => "placed by dialog.button_roles and dialog.button_order (DialogWidget::button_places), at the end dialog.button_align names, dialog.button_gap apart; the default button what dialog.default_button names",
            None => "in the application's order, Help, OK, Apply, Cancel: the theme places no row of these roles (DialogWidget::button_places gives none); the default button the first accepting one where dialog.default_button is unstated",
        }
    });
    let body_info = info::WidgetInfo::new("Dialog")
        .variant("drawn by the connector, a button row by roles")
        .config(
            "buttons",
            row.unwrap_or("the two-button form's place: no 0.8.0 theme is installed"),
        );
    dialog
        .title("Settings")
        .role_buttons([
            (
                Role::Help,
                widgets::DialogButton::new("Help").on_click(|_, _| false),
            ),
            // OK's and Cancel's icons are KDE's (kde-more.md K67); no fact
            // names Help's or Apply's.
            (
                Role::Accept,
                widgets::DialogButton::new("OK").icon("dialog-ok"),
            ),
            (
                Role::Apply,
                widgets::DialogButton::new("Apply").on_click(|_, _| false),
            ),
            (
                Role::Reject,
                widgets::DialogButton::new("Cancel").icon("dialog-cancel"),
            ),
        ])
        .text(
            div()
                .child("Help and Apply keep the dialog open.")
                .info(ui, OVERLAYS_ROLE_DIALOG_CONTENT, body_info)
                .debug_selector(|| OVERLAYS_ROLE_DIALOG_CONTENT.into()),
        )
}

/// The connector's `sheet`, at the window's `side` edge, titled `title`,
/// over a line of text the Sheet reports itself on, as `id`.
#[cfg(feature = "widgets")]
pub(crate) fn sheet(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    sheet: widgets::Sheet,
    side: SheetSide,
    id: &'static str,
    title: &'static str,
) -> widgets::Sheet {
    let drawn = resolved(cx).filter(|r| {
        let part = r.card.container(WidgetState::NONE);
        widgets::PartFrame::new(&part, "card.container").is_ok()
    });
    let body_info = match drawn {
        Some(r) => info::overlays::drawn_sheet(cx.theme(), r, side),
        None => info::overlays::sheet(cx.theme(), side, cx.reduce_motion()),
    };
    sheet.title(title).child(
        "A panel along one edge of the window."
            .info(ui, id, body_info)
            .debug_selector(move || id.into()),
    )
}

/// `sheet`, at the window's `side` edge, titled `title`: the one part of it
/// the showcase builds, so the Sheet reports itself there, as `id`.
#[cfg(not(feature = "widgets"))]
pub(crate) fn sheet(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    sheet: Sheet,
    side: SheetSide,
    id: &'static str,
    title: &'static str,
) -> Sheet {
    sheet.title(
        title
            .info(
                ui,
                id,
                info::overlays::sheet(cx.theme(), side, cx.reduce_motion()),
            )
            .debug_selector(move || id.into()),
    )
}

/// The installed 0.8.0 theme where `native_theme_gpui::geometry::popover` applies to it:
/// one that states every value the builder reads. What a HoverCard's info,
/// and gpui-component's Popover's, is given as the theme that refines it;
/// under any other theme the surface keeps upstream's (0.8.0 spec §10,
/// rule 0).
fn popover_theme(cx: &App) -> Option<&native_theme::ResolvedTheme> {
    resolved(cx).filter(|_| applies(cx, native_theme_gpui::geometry::popover))
}

/// The width the Overlays page's Popover content takes: the showcase's own,
/// as the model states no popover width.
const POPOVER_WIDTH: Pixels = px(200.);

/// The page's popover, opened by a Default Button refined by
/// `geometry::button`, holding a title over a muted line, `gap` apart:
/// `widgets::Popover`, which draws the theme's panel and its arrow, or
/// without `widgets` gpui-component's, refined by `geometry::popover`. The
/// trigger and the content report the Popover: the surface around the
/// content is the popover's own.
pub(crate) fn popover(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    gap: Option<Pixels>,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    let theme = resolved(cx);
    #[cfg(not(feature = "widgets"))]
    let theme = popover_theme(cx);
    let mut popover_info = info::overlays::popover(cx.theme(), theme);
    let trigger = labelled(
        ui,
        cx,
        native_info(
            Button::new("overlays-popover-trigger"),
            cx,
            native_theme_gpui::geometry::button,
            "button",
            &mut popover_info,
        ),
        "overlays-popover-trigger",
        "Click for Popover",
    );
    #[cfg(feature = "widgets")]
    let popover = widgets::Popover::new(id);
    #[cfg(not(feature = "widgets"))]
    let popover = native_info(
        Popover::new(id),
        cx,
        native_theme_gpui::geometry::popover,
        "popover",
        &mut popover_info,
    );
    let popover = popover.trigger(trigger);
    if gap.is_some() {
        popover_info = popover_info.geometry("widget_gap");
    }
    let (content_ui, content_info) = (ui.clone(), popover_info.clone());
    popover
        .content(move |_state, _window, cx| {
            with_gap(v_flex(), gap)
                .w(POPOVER_WIDTH)
                .child(div().font_semibold().child("Popover Content"))
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child("This is a popover panel."),
                )
                .info(
                    &content_ui,
                    "overlays-popover-content",
                    content_info.clone(),
                )
                .debug_selector(|| "overlays-popover-content".into())
        })
        .info(ui, id, popover_info)
        .debug_selector(move || id.into())
}

/// The width the Overlays page's HoverCard content takes: the showcase's
/// own, as the model states no popover width.
const HOVER_CARD_WIDTH: Pixels = px(260.);

/// A `HoverCard` refined by `geometry::popover`, over a Button styled with
/// `toolkit::variants::ghost_button` and refined by `geometry::button`, holding a
/// title over a muted line, `gap` apart. The card pads itself, with the
/// platform's popover padding where `geometry::popover` applies and upstream's
/// otherwise (gpui-component popover.rs:322), so the content adds none. The trigger and the
/// content report the HoverCard.
pub(crate) fn hover_card(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    gap: Option<Pixels>,
) -> Stateful<Div> {
    let mut card_info = info::overlays::hover_card(cx.theme(), popover_theme(cx));
    let trigger = native_info(
        ButtonKind::Ghost.apply(Button::new("overlays-hover-card-trigger"), cx),
        cx,
        native_theme_gpui::geometry::button,
        "button",
        &mut card_info,
    );
    let trigger = ButtonKind::Ghost.at_rest(trigger, cx, &mut card_info);
    let trigger = labelled(ui, cx, trigger, "overlays-hover-card-trigger", "KDE Breeze");
    let card = native_info(
        HoverCard::new(id),
        cx,
        native_theme_gpui::geometry::popover,
        "popover",
        &mut card_info,
    )
    .trigger(trigger);
    if gap.is_some() {
        card_info = card_info.geometry("widget_gap");
    }
    let (content_ui, content_info) = (ui.clone(), card_info.clone());
    card.content(move |_state, _window, cx| {
        with_gap(v_flex(), gap)
            .w(HOVER_CARD_WIDTH)
            .child(div().font_semibold().child("KDE Breeze"))
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("The Plasma preset: the palette of Breeze's own colour schemes, and the Breeze icon theme."),
            )
            .info(&content_ui, "overlays-hover-card-content", content_info.clone())
            .debug_selector(|| "overlays-hover-card-content".into())
    })
    .info(ui, id, card_info)
    .debug_selector(move || id.into())
}

/// The padding inside the Overlays page's ContextMenu area: the showcase's
/// own, gpui's `p_6`, as the theme states no such area (unstated-sizes spec §3.1). The
/// area's info says so.
pub(crate) const CONTEXT_AREA_PADDING: Rems = rems(1.5);

/// The Overlays page's ContextMenu: the showcase's own framed area, which a
/// right-click opens `SAMPLE_MENU` over. The menu's items are upstream's, on
/// a layer above the page, so the area reports the menu.
pub(crate) fn context_menu_area(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
) -> Stateful<Div> {
    let t = cx.theme();
    div()
        .id("overlays-context-menu-area")
        .p(CONTEXT_AREA_PADDING)
        .w_full()
        .demo_frame(cx)
        .bg(t.secondary)
        .child(
            div()
                .text_sm()
                .text_color(t.muted_foreground)
                .child("Right-click anywhere in this area"),
        )
        .map(|area| {
            #[cfg(feature = "widgets")]
            let area = area
                .native_context_menu(sample_rows)
                .id("overlays-context-menu-state");
            #[cfg(not(feature = "widgets"))]
            let area = area.context_menu(sample_menu);
            area
        })
        .info(ui, id, info::overlays::context_menu(t, resolved(cx)))
        .debug_selector(move || id.into())
}

/// The rows of `SAMPLE_MENU` and `SAMPLE_SUBMENU` as `widgets::Menu` builds
/// them, each item running `gpui::NoAction`, the last a danger row.
#[cfg(feature = "widgets")]
fn sample_rows(b: widgets::MenuBuilder) -> widgets::MenuBuilder {
    let (first, last, danger) = SAMPLE_MENU;
    let (submenu, item) = SAMPLE_SUBMENU;
    first
        .iter()
        .fold(b, |b, &label| b.action(label, Box::new(gpui::NoAction)))
        .separator()
        .action(last, Box::new(gpui::NoAction))
        .submenu(submenu, move |b| b.action(item, Box::new(gpui::NoAction)))
        .separator()
        .item(
            widgets::MenuItem::new(danger)
                .action(Box::new(gpui::NoAction))
                .danger(true),
        )
}

/// A Default Button refined by `geometry::button`, reading `label`, whose
/// click opens `SAMPLE_MENU` as a dropdown menu. The menu's items are
/// upstream's, on a layer above the page, so the Button reports the menu.
pub(crate) fn dropdown_menu(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
) -> Stateful<Div> {
    let mut menu_info = info::overlays::dropdown_menu(cx.theme());
    labelled(
        ui,
        cx,
        native_info(
            Button::new(id),
            cx,
            native_theme_gpui::geometry::button,
            "button",
            &mut menu_info,
        ),
        id,
        label,
    )
    .dropdown_menu(sample_menu)
    .info(ui, id, menu_info)
    .debug_selector(move || id.into())
}

/// The rows of the Overlays page's long menu, more than the 720 px high
/// window holds: a datum, egui's showcase's long menu's count
/// (`pages/overlays.rs`, `LONG_MENU_ROWS`).
pub(crate) const LONG_MENU_ROWS: usize = 40;

/// The label of the long menu's row `row`, counted from 1, as egui's
/// showcase writes it.
fn long_menu_label(row: usize) -> SharedString {
    SharedString::from(format!("Item {row}"))
}

/// A Button reading `label` whose press opens a menu of [`LONG_MENU_ROWS`]
/// rows, each running `gpui::NoAction`: the connector's `widgets::Button`
/// and the `widgets::Menu` it opens under itself, which, where the theme
/// states `menu.interaction` `QMenu`, is cut to the window and scrolled by
/// its scrollers, the wheel and the keys as KDE's (kde-more.md K1005, K1090
/// to K1092). The Button reports the menu.
#[cfg(feature = "widgets")]
pub(crate) fn long_menu(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
) -> Stateful<Div> {
    widgets::Button::new(id)
        .label(label)
        .menu(|menu| {
            (1..=LONG_MENU_ROWS).fold(menu, |menu, row| {
                menu.action(long_menu_label(row), Box::new(gpui::NoAction))
            })
        })
        .info(
            ui,
            id,
            info::overlays::long_menu(cx.theme(), resolved(cx), LONG_MENU_ROWS),
        )
        .debug_selector(move || id.into())
}

/// Without `widgets` the long menu is gpui-component's `PopupMenu`, opened
/// by a Default Button refined by `geometry::button`, which reports it.
#[cfg(not(feature = "widgets"))]
pub(crate) fn long_menu(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
) -> Stateful<Div> {
    let mut menu_info = info::overlays::long_menu(cx.theme(), resolved(cx), LONG_MENU_ROWS);
    labelled(
        ui,
        cx,
        native_info(
            Button::new(id),
            cx,
            native_theme_gpui::geometry::button,
            "button",
            &mut menu_info,
        ),
        id,
        label,
    )
    .dropdown_menu(|menu, _window, _cx| {
        (1..=LONG_MENU_ROWS).fold(menu, |menu, row| {
            menu.menu(long_menu_label(row), Box::new(gpui::NoAction))
        })
    })
    .info(ui, id, menu_info)
    .debug_selector(move || id.into())
}

/// The width of the Overlays page's frame of application-drawn menu rows:
/// the showcase's own, as the model states no menu width.
const MENU_ROWS_WIDTH: Pixels = px(220.);

/// The debug selector of the Overlays page's frame of menu rows.
pub(crate) const MENU_ROWS_FRAME: &str = "overlays-menu-rows";

/// Which panel a value of the menu rows' popup frame is the theme's from.
#[cfg(not(feature = "widgets"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FrameFrom {
    /// `menu.panel(NONE)`, the menu's own.
    Menu,
    /// `popover.panel`, the popup frame a connector draws where the menu
    /// states none (docs/archive/v0.8.0-spec.md §5, notes to the table, the menu's
    /// popup frame).
    Popover,
}

/// The value `read` gives the menu's panel `menu` where it states one gpui
/// can take, else the one it gives the popover's `popover`, with the panel
/// it is from; `None` where neither states one.
#[cfg(not(feature = "widgets"))]
pub(crate) fn menu_frame_value<T>(
    menu: &native_theme::PartStyle,
    popover: &native_theme::PartStyle,
    read: fn(&native_theme::PartStyle) -> Option<T>,
) -> Option<(T, FrameFrom)> {
    read(menu)
        .map(|value| (value, FrameFrom::Menu))
        .or_else(|| read(popover).map(|value| (value, FrameFrom::Popover)))
}

/// The parts of the installed 0.8.0 theme the Overlays page's menu rows
/// ([`menu_rows`]) are painted from, each evaluated once; `Default` where
/// no 0.8.0 theme is installed, every part stating nothing.
#[cfg(not(feature = "widgets"))]
#[derive(Clone, Debug, Default)]
pub(crate) struct MenuRowsParts {
    /// `menu.panel(NONE)`.
    pub(crate) panel: native_theme::PartStyle,
    /// `popover.panel`, the frame's where the menu's panel states none.
    pub(crate) popover: native_theme::PartStyle,
    /// `menu.item(NONE)`.
    pub(crate) rest: native_theme::PartStyle,
    /// `menu.item_label(NONE)`.
    pub(crate) label: native_theme::TextStyle,
    /// `menu.item(HOVER)` and `menu.item_label(HOVER)`.
    pub(crate) hovered: native_theme::PartStyle,
    pub(crate) hovered_label: native_theme::TextStyle,
    /// `menu.item(PRESSED)` and `menu.item_label(PRESSED)`, asked of the
    /// pressed state alone (0.8.0 spec §2, `from_state`): a rule stated for the
    /// hover state does not answer for a pressed row.
    pub(crate) pressed: native_theme::PartStyle,
    pub(crate) pressed_label: native_theme::TextStyle,
    /// `menu.shortcut(NONE)`, `menu.shortcut(HOVER)` and
    /// `menu.shortcut(PRESSED)`: a row's shortcut text at rest, on the
    /// highlighted row and while the row is pressed.
    pub(crate) shortcut: native_theme::TextStyle,
    pub(crate) hovered_shortcut: native_theme::TextStyle,
    pub(crate) pressed_shortcut: native_theme::TextStyle,
}

#[cfg(not(feature = "widgets"))]
impl MenuRowsParts {
    pub(crate) fn of(r: &native_theme::ResolvedTheme) -> Self {
        let m = &r.menu;
        Self {
            panel: m.panel(WidgetState::NONE),
            popover: r.popover.panel.clone(),
            rest: m.item(WidgetState::NONE),
            label: m.item_label(WidgetState::NONE),
            hovered: m.item(WidgetState::HOVER),
            hovered_label: m.item_label(WidgetState::HOVER),
            pressed: m.item(WidgetState::PRESSED),
            pressed_label: m.item_label(WidgetState::PRESSED),
            shortcut: m.shortcut(WidgetState::NONE),
            hovered_shortcut: m.shortcut(WidgetState::HOVER),
            pressed_shortcut: m.shortcut(WidgetState::PRESSED),
        }
    }
}

/// The Overlays page's menu rows ([`menu_rows`]) as their parts paint them,
/// the showcase's menus' look, property by property (0.8.0 spec §10, rule 0):
/// what the parts state, and where they leave a property without a value
/// gpui can take, the showcase's own for that property alone.
#[cfg(not(feature = "widgets"))]
#[derive(Clone)]
pub(crate) struct MenuRowsLook {
    /// `menu.panel(NONE).fill`, else the popover's `popover` token.
    pub(crate) background: Hsla,
    /// `menu.item_label(NONE).color`, else `popover_foreground`.
    pub(crate) text: Hsla,
    /// `menu.item(HOVER).fill` where a rule states it for the hover state,
    /// else `accent`, as a PopupMenu's item ([`menu_hover_of`]).
    pub(crate) hover: Hsla,
    /// `menu.item_label(HOVER).color` where a rule states it, else over a
    /// stated hover fill `menu.item_label(NONE).color`, else
    /// `accent_foreground` ([`menu_hover_of`]).
    pub(crate) hover_text: Hsla,
    /// A hovered row's outline, the stroke a rule states for
    /// `menu.item(HOVER)`, at its width; `None` where no rule states one,
    /// or it is 0 wide.
    pub(crate) edge: Option<(Hsla, Pixels)>,
    /// A pressed row's fill and text, `menu.item(PRESSED).fill` and
    /// `menu.item_label(PRESSED).color` where a rule states each for the
    /// pressed state (0.8.0 spec §2, `from_state`: a rule for `HOVER` does not
    /// answer it), the row keeping its hover look otherwise.
    pub(crate) active: Option<Hsla>,
    pub(crate) active_text: Option<Hsla>,
    /// A row's shortcut text at rest, `menu.shortcut(NONE).color` where
    /// stated, else `text`; on the highlighted row
    /// `menu.shortcut(HOVER).color` where a rule states it for the hover
    /// state, else `hover_text`; and while the row is pressed
    /// `menu.shortcut(PRESSED).color` where a rule states it for the pressed
    /// state, else `active_text`, `None` where neither is: the shortcut then
    /// keeps the highlighted row's.
    pub(crate) shortcut: Hsla,
    pub(crate) hover_shortcut: Hsla,
    pub(crate) active_shortcut: Option<Hsla>,
    /// A pressed row's outline ([`menu_pressed_edge`]), `None` where it
    /// keeps the hover one.
    pub(crate) pressed_edge: Option<(Hsla, Pixels)>,
    /// `menu.item(NONE).corners`, `None` where unstated: square rows.
    pub(crate) radius: Option<Pixels>,
    /// The frame's edge width and the panel it is from ([`menu_frame_value`]
    /// on the stroke's width), else the showcase's own frame's
    /// (`NativeStyled::demo_frame`) with no panel.
    pub(crate) frame_width: (Pixels, Option<FrameFrom>),
    /// The frame's edge colour: the stroke colour of the panel its width is
    /// from, transparent where that panel states its stroke as none, else
    /// the showcase's own frame's `border` token.
    pub(crate) frame_colour: Hsla,
    /// The frame's corner radius and the panel it is from, else the
    /// showcase's own frame's `radius` token with no panel.
    pub(crate) frame_radius: (Pixels, Option<FrameFrom>),
    /// `menu.panel(NONE)`'s padding sides, `None` where unstated: no
    /// padding there.
    pub(crate) panel_padding: [Option<f32>; 4],
}

#[cfg(not(feature = "widgets"))]
impl MenuRowsLook {
    /// The rows' look from `p`, over the showcase's own for each property
    /// `p` leaves unstated: the popover's tokens of `t` and the accent
    /// under the pointer, no outline, the hover look while pressed, square
    /// rows, the showcase's own frame (`border_width`, the `border` and
    /// `radius` tokens) and no panel padding.
    pub(crate) fn of(
        p: &MenuRowsParts,
        t: &gpui_component::theme::Theme,
        border_width: Pixels,
    ) -> Self {
        let edge_width =
            native_theme_gpui::stroke_width_of(&p.hovered).filter(|width| *width > 0.0);
        let width = menu_frame_value(&p.panel, &p.popover, native_theme_gpui::stroke_width_of);
        let frame_colour = match width {
            Some((_, FrameFrom::Menu)) => {
                native_theme_gpui::stroke_color_of(&p.panel).unwrap_or(t.transparent)
            }
            Some((_, FrameFrom::Popover)) => {
                native_theme_gpui::stroke_color_of(&p.popover).unwrap_or(t.transparent)
            }
            None => t.border,
        };
        let radius = menu_frame_value(&p.panel, &p.popover, native_theme_gpui::radius_of);
        let (hover, hover_text) = menu_hover_of(&p.hovered, &p.hovered_label, &p.label, t);
        let text = native_theme_gpui::text_color_of(&p.label).unwrap_or(t.popover_foreground);
        let active_text = native_theme_gpui::state_text_color_of(&p.pressed_label);
        Self {
            background: drawn_fill(&p.panel).unwrap_or(t.popover),
            text,
            hover,
            hover_text,
            edge: native_theme_gpui::state_stroke_color_of(&p.hovered)
                .zip(edge_width)
                .map(|(colour, width)| (colour, px(width))),
            active: drawn_state_fill(&p.pressed),
            active_text,
            shortcut: native_theme_gpui::text_color_of(&p.shortcut).unwrap_or(text),
            hover_shortcut: native_theme_gpui::state_text_color_of(&p.hovered_shortcut)
                .unwrap_or(hover_text),
            active_shortcut: native_theme_gpui::state_text_color_of(&p.pressed_shortcut)
                .or(active_text),
            pressed_edge: menu_pressed_edge(&p.pressed),
            radius: native_theme_gpui::radius_of(&p.rest).map(px),
            frame_width: match width {
                Some((width, from)) => (px(width), Some(from)),
                None => (border_width, None),
            },
            frame_colour,
            frame_radius: match radius {
                Some((radius, from)) => (px(radius), Some(from)),
                None => (t.radius, None),
            },
            panel_padding: native_theme_gpui::padding_of(&p.panel),
        }
    }

    /// The outline of a row in `MENU_ROW_GROUP`, for the row's last child:
    /// a box laid over the whole row, its padding included, so nothing
    /// moves, rounded as the row's fill, in `edge` at its width. Lit by
    /// the row's state where `lit` is `Some` (`MenuBar::popup`'s highlighted
    /// row), by the pointer on the row where it is `None` (`menu_rows`);
    /// `None` where the theme draws no outline. `none` is upstream's own
    /// `transparent` token, the box's colour where it is not lit.
    ///
    /// Its group-hover style, a no-op where `lit` is `Some`, gives the box a
    /// `Normal` hitbox, which leaves the row's own mouse handling alone, as
    /// `combo_surface`'s hover edge does (gpui-pre 0.3.12
    /// `elements/div.rs:2460-2486`, `should_insert_hitbox`); its id gives it
    /// the state a group-active style needs (`:3570-3579`): while the row is
    /// pressed the box is `pressed_edge` where a rule states one
    /// ([`menu_pressed_edge`]), else the hover outline stays.
    pub(crate) fn edge(&self, lit: Option<bool>, none: Hsla) -> Option<Stateful<Div>> {
        let pressed = pressed_edge_drawn(self.edge, self.pressed_edge);
        if self.edge.is_none() && pressed.is_none() {
            return None;
        }
        let edge = div()
            .id("menu-row-edge")
            .absolute()
            .inset_0()
            .when_some(self.radius, |edge, radius| edge.rounded(radius));
        let edge = match self.edge {
            Some((edge_colour, width)) => {
                let rest = if lit == Some(true) { edge_colour } else { none };
                let hovered = if lit.is_none() { edge_colour } else { rest };
                edge.border(width)
                    .border_color(rest)
                    .group_hover(MENU_ROW_GROUP, move |style| style.border_color(hovered))
            }
            None => edge,
        };
        Some(match pressed {
            Some((colour, width)) => edge.group_active(MENU_ROW_GROUP, move |style| {
                style.border(width).border_color(colour)
            }),
            None => edge,
        })
    }

    /// A row's shortcut, `kbd`, in a box lettered `shortcut`, or
    /// `hover_shortcut` where the row is `lit` (`MenuBar::popup`'s
    /// highlighted row), and `active_shortcut` while the row in
    /// `MENU_ROW_GROUP` is pressed where that is `Some`. A `Kbd` built with
    /// `appearance(false)` is its bare text, which ignores a style of its own
    /// (gpui-component 0.12.0 kbd.rs:264-266), so the colour sits on this box
    /// around it. Its group-hover style, a no-op, gives the box the hitbox
    /// and its id the state a group-active style needs, as
    /// [`edge`](Self::edge)'s box has.
    pub(crate) fn shortcut(&self, lit: bool, kbd: impl IntoElement) -> Stateful<Div> {
        let colour = if lit {
            self.hover_shortcut
        } else {
            self.shortcut
        };
        let shortcut = div()
            .id("menu-row-shortcut")
            .text_color(colour)
            .group_hover(MENU_ROW_GROUP, move |style| style.text_color(colour));
        match self.active_shortcut {
            Some(pressed) => {
                shortcut.group_active(MENU_ROW_GROUP, move |style| style.text_color(pressed))
            }
            None => shortcut,
        }
        .child(kbd)
    }

    /// `row` while the mouse button is held on it: filled `active` and
    /// lettered `active_text` where a rule states each, the hover fill or
    /// the hover text staying where it states only the other; its outline
    /// is the row's [`edge`](Self::edge)'s, which keeps showing while the
    /// row is pressed. One `active` style, as gpui keeps one (gpui-pre
    /// 0.3.12 `elements/div.rs`, `active`): where neither is stated the row
    /// is left as it is.
    pub(crate) fn pressed(&self, row: Stateful<Div>) -> Stateful<Div> {
        let (fill, text) = (self.active, self.active_text);
        if fill.is_none() && text.is_none() {
            return row;
        }
        row.active(move |style| {
            let style = match fill {
                Some(fill) => style.bg(fill),
                None => style,
            };
            match text {
                Some(text) => style.text_color(text),
                None => style,
            }
        })
    }
}

/// The menu rows an application draws itself, one per `(id, icon, label)`
/// of `rows`, in a frame painted as the showcase's menus are, from the
/// installed 0.8.0 theme ([`MenuRowsLook`]): `menu.panel(NONE).fill` edged
/// and rounded by the menu's panel, or the popover's where the menu states
/// none ([`menu_frame_value`]), and padded by the sides `menu.panel(NONE)`
/// states, the rows in `menu.item_label(NONE).color`, hovered in
/// `menu.item(HOVER).fill` and `menu.item_label(HOVER).color` and outlined
/// in the stroke a rule states for `menu.item(HOVER)`, pressed in what one
/// states for `menu.item(PRESSED)`, rounded by `menu.item(NONE)`'s
/// corners; each property the theme leaves without a value gpui can take,
/// or every one before a theme is installed, takes the showcase's own: the
/// popover's tokens, the accent, the showcase's frame (0.8.0 spec §10, rule 0).
/// Each icon is the chosen icon theme's, and a row whose
/// icon that theme lacks shows its label alone. Upstream's `MenuItemElement` is crate-private and
/// `PopupMenu` builds its own rows, so `geometry::menu_item` has no widget
/// to refine: these rows are the receiver it documents. Built without
/// `widgets`, which draws a `native_theme_gpui::widgets::Menu` in their
/// place.
#[cfg(not(feature = "widgets"))]
pub(crate) fn menu_rows(
    ui: &Entity<InfoRegistry>,
    _: &mut Window,
    cx: &mut App,
    rows: &[(&'static str, SampleIcon, &'static str)],
) -> Div {
    let t = cx.theme();
    let native = resolved(cx);
    let parts = native.map(MenuRowsParts::of).unwrap_or_default();
    let look = MenuRowsLook::of(&parts, t, demo_border_width(cx));
    let frame = padded(
        v_flex()
            .w(MENU_ROWS_WIDTH)
            .bg(look.background)
            .text_color(look.text)
            .border(look.frame_width.0)
            .border_color(look.frame_colour)
            .rounded(look.frame_radius.0)
            .overflow_hidden(),
        look.panel_padding,
        None::<Pixels>,
        None,
    );
    let (hover_bg, hover_text, radius) = (look.hover, look.hover_text, look.radius);
    frame
        .debug_selector(|| MENU_ROWS_FRAME.into())
        .children(rows.iter().map(|(id, icon, label)| {
            let (id, label) = (*id, *label);
            let mut row_info = info::overlays::menu_row(t, native, &parts, &look, label, icon);
            if icon.shown() {
                let _ = info::native_value(
                    cx,
                    native_theme_gpui::geometry::icon_size_small,
                    "icon_size_small",
                    &mut row_info,
                );
            }
            // Plain text, not a Label: a Label paints foreground on its
            // own element (label.rs:244), over the frame's colour.
            let row = div()
                .id("row")
                .relative()
                .group(MENU_ROW_GROUP)
                .flex_row_dir(cx)
                .items_center()
                .when_some(radius, |row, radius| row.rounded(radius))
                .hover(move |this| this.bg(hover_bg).text_color(hover_text))
                .children(icon.glyph_sized(cx, native_theme_gpui::geometry::icon_size_small))
                .child(label)
                .children(look.edge(None, t.transparent));
            #[cfg(test)]
            let row = row.child(crate::elements::label_probe(ui, format!("{id}-label")));
            // Pressed before `info`, which wraps the row in an element of
            // its own: a style set after it would land on the wrapper,
            // under the row's own hover fill and text.
            native_info(
                row,
                cx,
                native_theme_gpui::geometry::menu_item,
                "menu_item",
                &mut row_info,
            )
            .map(|row| look.pressed(row))
            .info(ui, id, row_info)
            .debug_selector(move || id.into())
        }))
}

/// The menu rows of `rows`, `(id, icon, label)`, as an application lays a
/// menu's rows among its own elements: a `native_theme_gpui::widgets::Menu`
/// that stays where it is laid (`Menu::inline`), [`MENU_ROWS_WIDTH`] wide,
/// each icon the chosen icon theme's at the menu's icon size, and a row
/// whose icon that theme lacks shows its label alone. The rows are built
/// again when one of their icons changes, as a light or dark theme's
/// colours change it too.
#[cfg(feature = "widgets")]
pub(crate) fn menu_rows(
    ui: &Entity<InfoRegistry>,
    window: &mut Window,
    cx: &mut App,
    rows: &[(&'static str, SampleIcon, &'static str)],
) -> Stateful<Div> {
    let icons: Vec<ChromeIcon> = rows.iter().map(|(_, icon, _)| icon.drawn.clone()).collect();
    let held = window.use_keyed_state(MENU_ROWS_FRAME, cx, |_, _| None);
    let menu = held
        .read(cx)
        .as_ref()
        .filter(|(of, _)| *of == icons)
        .map(|(_, menu): &(Vec<ChromeIcon>, Entity<widgets::Menu>)| menu.clone());
    let menu = menu.unwrap_or_else(|| {
        let built: Vec<(&'static str, Option<Glyph>)> = rows
            .iter()
            .map(|(_, icon, label)| (*label, icon.glyph()))
            .collect();
        let menu = widgets::Menu::inline(cx, move |b| {
            built.into_iter().fold(b, |b, (label, glyph)| {
                let item = widgets::MenuItem::new(label).action(Box::new(gpui::NoAction));
                b.item(match glyph {
                    Some(glyph) => item.icon_drawn(move |paint| {
                        let glyph = glyph.clone().with_size(Size::Size(paint.size));
                        match paint.colour {
                            Some(colour) => glyph.text_color(colour),
                            None => glyph,
                        }
                        .into_any_element()
                    }),
                    None => item,
                })
            })
        });
        held.update(cx, |held, _| *held = Some((icons, menu.clone())));
        menu
    });
    let t = cx.theme();
    div()
        .w(MENU_ROWS_WIDTH)
        .debug_selector(|| MENU_ROWS_FRAME.into())
        .child(menu)
        .info(
            ui,
            "overlays-menu-rows",
            info::overlays::menu_rows(t, resolved(cx), rows),
        )
}

// ---------------------------------------------------------------------------
// The Charts page
// ---------------------------------------------------------------------------

/// The months the BarChart and the LineChart plot, with their values.
pub(crate) const SAMPLE_MONTHS: [(&str, f64); 6] = [
    ("Jan", 40.),
    ("Feb", 65.),
    ("Mar", 55.),
    ("Apr", 80.),
    ("May", 72.),
    ("Jun", 90.),
];

/// The name of the BarChart's series, its tooltip row's label.
pub(crate) const BAR_SERIES: &str = "Visitors";

/// The months the AreaChart plots, with their values.
pub(crate) const SAMPLE_MONTHS_AREA: [(&str, f64); 6] = [
    ("Jan", 30.),
    ("Feb", 50.),
    ("Mar", 45.),
    ("Apr", 70.),
    ("May", 60.),
    ("Jun", 85.),
];

/// The days the CandlestickChart plots, as `(day, open, high, low, close)`.
pub(crate) const SAMPLE_OHLC: [(&str, f64, f64, f64, f64); 5] = [
    ("Mon", 100., 115., 95., 110.),
    ("Tue", 110., 120., 105., 108.),
    ("Wed", 108., 118., 100., 115.),
    ("Thu", 115., 125., 110., 112.),
    ("Fri", 112., 122., 108., 120.),
];

/// The PieChart's slices, as `(label, value)`, in the order they go round
/// the ring and take `chart_1`, `chart_2` and `chart_3`.
pub(crate) const PIE_SLICES: [(&str, f32); 3] =
    [("Desktop", 55.), ("Mobile", 30.), ("Tablet", 15.)];

/// The dimensions the RadarChart plots, as `(dimension, first series,
/// second series)`, clockwise from 12 o'clock.
pub(crate) const RADAR_DIMENSIONS: [(&str, f64, f64); 6] = [
    ("Speed", 80., 60.),
    ("Power", 65., 85.),
    ("Range", 90., 70.),
    ("Comfort", 55., 75.),
    ("Safety", 85., 80.),
    ("Price", 70., 50.),
];

/// The names of the RadarChart's two series, in the order they are added.
pub(crate) const RADAR_SERIES: [&str; 2] = ["Model A", "Model B"];

/// The value at the RadarChart's outer ring: the showcase's own, as the
/// model states no chart.
pub(crate) const RADAR_MAX_VALUE: f64 = 100.;

/// The strength the RadarChart's fills take their series colours at: the
/// showcase's own, as the model states no chart.
pub(crate) const RADAR_FILL_OPACITY: f32 = 0.3;

/// The SankeyChart's nodes, which take `chart_1` to `chart_5` in this
/// order.
pub(crate) const SANKEY_NODES: [&str; 5] = ["Solar", "Wind", "Grid", "Homes", "Industry"];

/// The SankeyChart's links, as `(source, target, value)`, the nodes by
/// their place in `SANKEY_NODES`.
pub(crate) const SANKEY_LINKS: [(usize, usize, f64); 4] =
    [(0, 2, 40.), (1, 2, 60.), (2, 3, 45.), (2, 4, 55.)];

/// The height of every chart on the Charts page but the PieChart: the
/// showcase's own, as the model states no chart size.
pub(crate) const CHART_HEIGHT: Pixels = px(220.);

/// The PieChart's square box: the showcase's own, as the model states no
/// chart size.
const PIE_SIZE: Pixels = px(250.);

/// The PieChart's inner and outer radii and the angle between its slices,
/// in pixels and radians: the showcase's own, as the model states no chart.
pub(crate) const PIE_INNER_RADIUS: f32 = 40.;
pub(crate) const PIE_OUTER_RADIUS: f32 = 100.;
pub(crate) const PIE_PAD_ANGLE: f32 = 0.03;

/// The strength the AreaChart's fill takes its series colour at: the
/// showcase's own, as the model states no chart.
pub(crate) const AREA_FILL_OPACITY: f32 = 0.3;

/// A `BarChart` of `SAMPLE_MONTHS`, its bars in `chart_1`.
pub(crate) fn bar_chart(ui: &Entity<InfoRegistry>, cx: &App, id: &'static str) -> Stateful<Div> {
    let fill = cx.theme().chart_1;
    BarChart::new(SAMPLE_MONTHS)
        .band(|d: &(&'static str, f64)| d.0)
        .value(|d: &(&'static str, f64)| d.1)
        .fill(move |_: &(&'static str, f64), _, _, _| fill)
        .name(BAR_SERIES)
        .info(ui, id, info::charts::bar_chart(cx.theme()))
        .h(CHART_HEIGHT)
        .w_full()
        .debug_selector(move || id.into())
}

/// A `LineChart` of `SAMPLE_MONTHS`, its line and dots in `chart_2`.
pub(crate) fn line_chart(ui: &Entity<InfoRegistry>, cx: &App, id: &'static str) -> Stateful<Div> {
    LineChart::new(SAMPLE_MONTHS)
        .x(|d: &(&'static str, f64)| d.0)
        .y(|d: &(&'static str, f64)| d.1)
        .stroke(cx.theme().chart_2)
        .dot()
        .info(ui, id, info::charts::line_chart(cx.theme()))
        .h(CHART_HEIGHT)
        .w_full()
        .debug_selector(move || id.into())
}

/// The AreaChart's line and fill: `chart_3`, and `chart_3` at
/// `AREA_FILL_OPACITY`.
pub(crate) fn area_series(t: &gpui_component::theme::Theme) -> (Hsla, Hsla) {
    (t.chart_3, t.chart_3.opacity(AREA_FILL_OPACITY))
}

/// An `AreaChart` of `SAMPLE_MONTHS_AREA`: one series, its line and fill
/// [`area_series`].
pub(crate) fn area_chart(ui: &Entity<InfoRegistry>, cx: &App, id: &'static str) -> Stateful<Div> {
    let t = cx.theme();
    let (stroke, fill) = area_series(t);
    AreaChart::new(SAMPLE_MONTHS_AREA)
        .x(|d: &(&'static str, f64)| d.0)
        .y(|d: &(&'static str, f64)| d.1)
        .stroke(stroke)
        .fill(fill)
        .info(ui, id, info::charts::area_chart(t))
        .h(CHART_HEIGHT)
        .w_full()
        .debug_selector(move || id.into())
}

/// A donut `PieChart` of `PIE_SLICES`, its slices in `chart_1`, `chart_2`
/// and `chart_3`.
pub(crate) fn pie_chart(ui: &Entity<InfoRegistry>, cx: &App, id: &'static str) -> Stateful<Div> {
    let t = cx.theme();
    let slices: Vec<(f32, Hsla)> = PIE_SLICES
        .iter()
        .zip([t.chart_1, t.chart_2, t.chart_3])
        .map(|(&(_, value), color)| (value, color))
        .collect();
    PieChart::new(slices)
        .value(|d: &(f32, Hsla)| d.0)
        .color(|d: &(f32, Hsla)| d.1)
        .inner_radius(PIE_INNER_RADIUS)
        .outer_radius(PIE_OUTER_RADIUS)
        .pad_angle(PIE_PAD_ANGLE)
        .info(ui, id, info::charts::pie_chart(t))
        .size(PIE_SIZE)
        .narrow_dir(cx)
        .debug_selector(move || id.into())
}

/// A `CandlestickChart` of `SAMPLE_OHLC`, in the theme's candle colours.
pub(crate) fn candlestick_chart(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
) -> Stateful<Div> {
    type Day = (&'static str, f64, f64, f64, f64);
    CandlestickChart::new(SAMPLE_OHLC)
        .x(|d: &Day| d.0)
        .open(|d: &Day| d.1)
        .high(|d: &Day| d.2)
        .low(|d: &Day| d.3)
        .close(|d: &Day| d.4)
        .info(ui, id, info::charts::candlestick_chart(cx.theme()))
        .h(CHART_HEIGHT)
        .w_full()
        .debug_selector(move || id.into())
}

/// The RadarChart's two series as `(line, fill)`: `chart_1` and `chart_2`,
/// each over a fill of itself at `RADAR_FILL_OPACITY`.
pub(crate) fn radar_series(t: &gpui_component::theme::Theme) -> [(Hsla, Hsla); 2] {
    [t.chart_1, t.chart_2].map(|line| (line, line.opacity(RADAR_FILL_OPACITY)))
}

/// A `RadarChart` of `RADAR_DIMENSIONS`: two series, their lines and fills
/// [`radar_series`].
pub(crate) fn radar_chart(ui: &Entity<InfoRegistry>, cx: &App, id: &'static str) -> Stateful<Div> {
    type Dimension = (&'static str, f64, f64);
    let t = cx.theme();
    let [first, second] = RADAR_SERIES;
    let [(first_line, first_fill), (second_line, second_fill)] = radar_series(t);
    RadarChart::new(RADAR_DIMENSIONS)
        .label(|d: &Dimension| d.0)
        .value(|d: &Dimension| d.1)
        .stroke(first_line)
        .fill(first_fill)
        .name(first)
        .value(|d: &Dimension| d.2)
        .stroke(second_line)
        .fill(second_fill)
        .name(second)
        .max_value(RADAR_MAX_VALUE)
        .info(ui, id, info::charts::radar_chart(t))
        .h(CHART_HEIGHT)
        .w_full()
        .debug_selector(move || id.into())
}

/// A `SankeyChart` of `SANKEY_NODES` and `SANKEY_LINKS`, its nodes in
/// `chart_1` to `chart_5`.
pub(crate) fn sankey_chart(ui: &Entity<InfoRegistry>, cx: &App, id: &'static str) -> Stateful<Div> {
    let t = cx.theme();
    let nodes: Vec<(&'static str, Hsla)> = SANKEY_NODES
        .into_iter()
        .zip([t.chart_1, t.chart_2, t.chart_3, t.chart_4, t.chart_5])
        .collect();
    let links = SANKEY_LINKS.map(|(source, target, value)| SankeyLink::new(source, target, value));
    SankeyChart::new(nodes, links)
        .node_color(|d: &(&'static str, Hsla)| d.1)
        .node_label(|d: &(&'static str, Hsla)| d.0.into())
        .tooltip_name(|d: &(&'static str, Hsla)| d.0.into())
        .info(ui, id, info::charts::sankey_chart(t))
        .h(CHART_HEIGHT)
        .w_full()
        .debug_selector(move || id.into())
}

// ---------------------------------------------------------------------------
// The Icons page
// ---------------------------------------------------------------------------

/// The size the Icons page draws an icon image at: the showcase's own. The
/// model's icon sizes each belong to a role -- small, large, toolbar,
/// panel, dialog -- and a gallery of every icon belongs to none of them.
pub(crate) const ICON_CELL_SIZE: Pixels = px(20.);

/// The size the Icons page draws an animated icon at: the showcase's own,
/// for the same reason.
pub(crate) const ANIMATED_ICON_SIZE: Pixels = px(32.);

/// The padding round an Icons page gallery cell, and between its icon and
/// its name: the showcase's own, gpui's `p_2` and `gap_1`, as the theme
/// states no icon grid, and a cell is a gallery's, not a widget (unstated-sizes spec
/// §3.1). The cells' infos say so.
pub(crate) const ICON_CELL_PADDING: Rems = rems(0.5);
pub(crate) const ICON_CELL_GAP: Rems = rems(0.25);

/// The padding of an animated icon's card on the Icons page, and between
/// its icon and its label: the showcase's own, gpui's `p_4` and `gap_2`, as
/// the theme states no such card (unstated-sizes spec §3.1). The card's info says so.
pub(crate) const ANIMATED_CARD_PADDING: Rems = rems(1.);
pub(crate) const ANIMATED_CARD_GAP: Rems = rems(0.5);

/// What a cell of the Icons page's galleries draws, so the matches over it
/// in `info::icons` are exhaustive.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum IconDrawn {
    /// gpui-component's own Icon.
    Builtin,
    /// A set bundled with native-theme, recoloured by the showcase.
    Bundled,
    /// The OS icon theme's own file.
    System,
    /// The set has no icon for it: the placeholder.
    Missing,
    /// The set has one that did not convert to an image: the placeholder.
    Unreadable,
}

/// What a cell of the Icons page's galleries draws, and from what.
pub(crate) enum IconArt {
    Builtin(IconName),
    Bundled(ImageSource),
    System(ImageSource),
    Missing,
    Unreadable,
}

impl IconArt {
    fn drawn(&self) -> IconDrawn {
        match self {
            Self::Builtin(_) => IconDrawn::Builtin,
            Self::Bundled(_) => IconDrawn::Bundled,
            Self::System(_) => IconDrawn::System,
            Self::Missing => IconDrawn::Missing,
            Self::Unreadable => IconDrawn::Unreadable,
        }
    }
}

/// One cell of an Icons page gallery: the icon the chosen icon theme gives
/// for `label`, labelled with it.
pub(crate) struct IconCell<'a> {
    /// The role's or the IconName's name.
    pub(crate) label: &'a str,
    /// The chosen icon theme, as the page names it.
    pub(crate) set: &'a str,
    pub(crate) art: IconArt,
}

/// The icon `art` draws above its `label`. A set that has no icon leaves
/// the placeholder the theme names for one, at the theme's own rounding --
/// never another set's icon.
fn icon_cell(cx: &App, art: IconArt, label: &str) -> Div {
    let t = cx.theme();
    let icon = match art {
        IconArt::Builtin(name) => div().child(Icon::new(name).with_size(Size::Medium)),
        IconArt::Bundled(source) | IconArt::System(source) => {
            div().child(gpui::img(source).size(ICON_CELL_SIZE))
        }
        IconArt::Missing | IconArt::Unreadable => {
            div().size(ICON_CELL_SIZE).bg(t.skeleton).rounded(t.radius)
        }
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .p(ICON_CELL_PADDING)
        .gap(ICON_CELL_GAP)
        .child(icon)
        .child(Label::new(label.to_string()).text_xs())
}

/// A cell of the Native Theme Icons grid: native-theme's icon for the role
/// `cell.label` names, which the set calls `name` where the showcase knows
/// it; `builtin` where the set is gpui-component's own. A recoloured icon
/// is painted in `fg`.
pub(crate) fn role_icon(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: impl Into<SharedString>,
    cell: IconCell<'_>,
    builtin: bool,
    name: Option<&str>,
    fg: Hsla,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let drawn = cell.art.drawn();
    let info = info::icons::role_icon(cx.theme(), cell.label, cell.set, builtin, name, drawn, fg);
    icon_cell(cx, cell.art, cell.label)
        .info(ui, id.clone(), info)
        .debug_selector(move || id.to_string())
}

/// A cell of the gpui-component Icons grid: the icon the set gives the
/// IconName `cell.label` names, found by the connector's table.
/// A recoloured icon is painted in `fg`.
pub(crate) fn gpui_icon(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: impl Into<SharedString>,
    cell: IconCell<'_>,
    fg: Hsla,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let drawn = cell.art.drawn();
    let info = info::icons::gpui_icon(cx.theme(), cell.label, cell.set, drawn, fg);
    icon_cell(cx, cell.art, cell.label)
        .info(ui, id.clone(), info)
        .debug_selector(move || id.to_string())
}

/// The icon contexts `icons.sizes` names, in the model's order, so the
/// matches over them are exhaustive.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum IconSizeContext {
    Toolbar,
    Small,
    Large,
    Dialog,
    Panel,
}

impl IconSizeContext {
    pub(crate) const ALL: [Self; 5] = [
        Self::Toolbar,
        Self::Small,
        Self::Large,
        Self::Dialog,
        Self::Panel,
    ];

    /// The context's name, as `icons.sizes` spells its field.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Toolbar => "toolbar",
            Self::Small => "small",
            Self::Large => "large",
            Self::Dialog => "dialog",
            Self::Panel => "panel",
        }
    }

    /// The `native_theme_gpui::geometry` builder that sizes an icon for the context.
    pub(crate) fn builder(
        self,
    ) -> fn(&native_theme::ResolvedTheme) -> native_theme_gpui::Mapped<Size> {
        match self {
            Self::Toolbar => native_theme_gpui::geometry::icon_size_toolbar,
            Self::Small => native_theme_gpui::geometry::icon_size_small,
            Self::Large => native_theme_gpui::geometry::icon_size_large,
            Self::Dialog => native_theme_gpui::geometry::icon_size_dialog,
            Self::Panel => native_theme_gpui::geometry::icon_size_panel,
        }
    }

    /// The home [`Self::builder`] reads (native-theme-gpui mapping/builders.rs).
    pub(crate) const fn home(self) -> &'static str {
        match self {
            Self::Toolbar => "toolbar.button_icon(NONE).size",
            Self::Small => "icons.sizes.small",
            Self::Large => "icons.sizes.large",
            Self::Dialog => "icons.sizes.dialog",
            Self::Panel => "icons.sizes.panel",
        }
    }

    /// The id and debug selector of the context's cell in the Icon Sizes
    /// section.
    pub(crate) const fn cell(self) -> &'static str {
        match self {
            Self::Toolbar => "icons-size-toolbar",
            Self::Small => "icons-size-small",
            Self::Large => "icons-size-large",
            Self::Dialog => "icons-size-dialog",
            Self::Panel => "icons-size-panel",
        }
    }

    /// The debug selector of the box the cell's icon is laid out in, which
    /// is as large as the icon.
    pub(crate) const fn icon_box(self) -> &'static str {
        match self {
            Self::Toolbar => "icons-size-toolbar-icon",
            Self::Small => "icons-size-small-icon",
            Self::Large => "icons-size-large-icon",
            Self::Dialog => "icons-size-dialog-icon",
            Self::Panel => "icons-size-panel-icon",
        }
    }
}

/// A cell of the Icon Sizes section: `drawn`'s icon for `icon`, of the icon
/// set named `set`, at the size `context` names, through that context's
/// `native_theme_gpui::geometry::icon_size_*` builder, above the context's name, under
/// the theme installed as `preset`. Where the set
/// has no such icon the cell shows the name alone, never another set's
/// icon.
pub(crate) fn icon_size_cell(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    context: IconSizeContext,
    drawn: &ChromeIcon,
    icon: &IconName,
    set: &str,
    preset: &str,
) -> Stateful<Div> {
    let size = value(cx, context.builder()).and_then(Result::ok);
    let px_size = match size {
        Some(Size::Size(size)) => Some(size.as_f32()),
        _ => None,
    };
    let mut cell_info = info::icons::icon_size(cx.theme(), context, drawn, set, px_size, preset);
    let icon = chrome_glyph(drawn, icon).map(|icon| glyph_at(icon, size));
    if icon.is_some() {
        let line = &mut cell_info;
        let _ = match context {
            IconSizeContext::Toolbar => info::native_value(
                cx,
                native_theme_gpui::geometry::icon_size_toolbar,
                "icon_size_toolbar",
                line,
            ),
            IconSizeContext::Small => info::native_value(
                cx,
                native_theme_gpui::geometry::icon_size_small,
                "icon_size_small",
                line,
            ),
            IconSizeContext::Large => info::native_value(
                cx,
                native_theme_gpui::geometry::icon_size_large,
                "icon_size_large",
                line,
            ),
            IconSizeContext::Dialog => info::native_value(
                cx,
                native_theme_gpui::geometry::icon_size_dialog,
                "icon_size_dialog",
                line,
            ),
            IconSizeContext::Panel => info::native_value(
                cx,
                native_theme_gpui::geometry::icon_size_panel,
                "icon_size_panel",
                line,
            ),
        };
    }
    let id = context.cell();
    div()
        .flex()
        .flex_col()
        .items_center()
        .p(ICON_CELL_PADDING)
        .gap(ICON_CELL_GAP)
        .when_some(icon, |cell, icon| {
            cell.child(
                div()
                    .debug_selector(move || context.icon_box().into())
                    .child(icon),
            )
        })
        .child(Label::new(context.name()).text_xs())
        .info(ui, id, cell_info)
        .debug_selector(move || id.into())
}

/// The animations the Icons page shows, so the matches over them in
/// `info::icons` are exhaustive.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AnimatedKind {
    /// Frame by frame: `count` frames, `duration_ms` each.
    Frames { count: usize, duration_ms: u32 },
    /// One SVG turned a full circle every `duration_ms`.
    Spin { duration_ms: NonZeroU32 },
}

/// An animated icon, with what the page draws it from.
pub(crate) enum AnimatedArt<'a> {
    /// The frame to show now, of `count`.
    Frames {
        frame: ImageSource,
        count: usize,
        duration_ms: u32,
    },
    /// The SVG to turn.
    Spin {
        svg: &'a [u8],
        duration_ms: NonZeroU32,
    },
}

/// A card holding the animated icon `set` ships as `art`, in the
/// showcase's frame, labelled with what it is. A bundled set's frames are
/// recoloured with `fg`.
pub(crate) fn animated_icon(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: impl Into<SharedString>,
    set: &str,
    art: AnimatedArt<'_>,
    bundled: bool,
    fg: Hsla,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let t = cx.theme();
    let reduce_motion = cx.reduce_motion();
    let (kind, icon, what) = match art {
        AnimatedArt::Frames {
            frame,
            count,
            duration_ms,
        } => (
            AnimatedKind::Frames { count, duration_ms },
            gpui::img(frame).size(ANIMATED_ICON_SIZE).into_any_element(),
            format!("Frames: {count} ({duration_ms}ms)"),
        ),
        // An SVG element paints every shape in its text colour, and gpui
        // turns it where it would not turn an image (gpui
        // elements/svg.rs, Svg::with_transformation).
        AnimatedArt::Spin { svg, duration_ms } => (
            AnimatedKind::Spin { duration_ms },
            with_spin_animation(
                gpui::svg()
                    .data(svg)
                    .size(ANIMATED_ICON_SIZE)
                    .text_color(t.foreground),
                SharedString::from(format!("{id}-spin")),
                duration_ms,
            )
            .into_any_element(),
            format!("Spin ({duration_ms}ms)"),
        ),
    };
    let label = if reduce_motion {
        format!("{set} - {what} (reduced motion)")
    } else {
        format!("{set} - {what}")
    };
    v_flex()
        .items_center()
        .gap(ANIMATED_CARD_GAP)
        .p(ANIMATED_CARD_PADDING)
        .demo_frame(cx)
        .child(icon)
        .child(Label::new(label).text_xs())
        .info(
            ui,
            id.clone(),
            info::icons::animated_icon(t, set, kind, bundled, fg, reduce_motion),
        )
        .debug_selector(move || id.to_string())
}

// ---------------------------------------------------------------------------
// The Theme Map page
// ---------------------------------------------------------------------------

/// The ThemeColor fields the Theme Map shows, a swatch each, so the match
/// over them in `info::theme_map` is exhaustive and the compiler rejects a
/// field without its row.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ThemeToken {
    Background,
    Foreground,
    Accent,
    AccentForeground,
    Border,
    Muted,
    MutedForeground,
    Input,
    Ring,
    Selection,
    Caret,
    Link,
    LinkHover,
    LinkActive,
    Overlay,
    Primary,
    PrimaryForeground,
    PrimaryHover,
    PrimaryActive,
    Secondary,
    SecondaryForeground,
    SecondaryHover,
    SecondaryActive,
    Button,
    ButtonHover,
    ButtonActive,
    ButtonForeground,
    ButtonSecondary,
    ButtonSecondaryHover,
    ButtonSecondaryActive,
    ButtonSecondaryForeground,
    ButtonPrimary,
    ButtonPrimaryHover,
    ButtonPrimaryActive,
    ButtonPrimaryForeground,
    ButtonDanger,
    ButtonDangerHover,
    ButtonDangerActive,
    ButtonDangerForeground,
    ButtonInfo,
    ButtonInfoHover,
    ButtonInfoActive,
    ButtonInfoForeground,
    ButtonSuccess,
    ButtonSuccessHover,
    ButtonSuccessActive,
    ButtonSuccessForeground,
    ButtonWarning,
    ButtonWarningHover,
    ButtonWarningActive,
    ButtonWarningForeground,
    Danger,
    DangerForeground,
    DangerHover,
    DangerActive,
    Red,
    RedLight,
    Success,
    SuccessForeground,
    SuccessHover,
    SuccessActive,
    Green,
    GreenLight,
    Warning,
    WarningForeground,
    WarningHover,
    WarningActive,
    Yellow,
    YellowLight,
    Info,
    InfoForeground,
    InfoHover,
    InfoActive,
    Blue,
    BlueLight,
    List,
    ListActive,
    ListActiveBorder,
    ListEven,
    ListHead,
    ListHover,
    ListHighlightForeground,
    Table,
    TableActive,
    TableActiveBorder,
    TableEven,
    TableHead,
    TableHeadForeground,
    TableFoot,
    TableFootForeground,
    TableHover,
    TableRowBorder,
    Tab,
    TabActive,
    TabActiveForeground,
    TabBar,
    TabBarSegmented,
    TabForeground,
    Sidebar,
    SidebarForeground,
    SidebarAccent,
    SidebarAccentForeground,
    SidebarBorder,
    SidebarPrimary,
    SidebarPrimaryForeground,
    Scrollbar,
    ScrollbarThumb,
    ScrollbarThumbHover,
    Accordion,
    GroupBox,
    GroupBoxForeground,
    Chart1,
    Chart2,
    Chart3,
    Chart4,
    Chart5,
    ChartBullish,
    ChartBearish,
    ChartGrid,
    DescriptionListLabel,
    DescriptionListLabelForeground,
    DragBorder,
    DropTarget,
    Popover,
    PopoverForeground,
    ProgressBar,
    Skeleton,
    SliderBar,
    SliderThumb,
    Switch,
    SwitchThumb,
    StatusBar,
    StatusBarBorder,
    TitleBar,
    TitleBarBorder,
    WindowBorder,
    Magenta,
    MagentaLight,
    Cyan,
    CyanLight,
}

/// A Theme Map swatch of `token`: the installed value of its field in
/// `frame`, the showcase's frame, which the page builds once, labelled with
/// the field's name and the value. Its id is `theme-map-swatch-<field>`.
pub(crate) fn swatch(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    frame: &StyleRefinement,
    token: ThemeToken,
) -> Stateful<Div> {
    let t = cx.theme();
    // What the connector writes the colours under.
    let native = resolved(cx);
    let value = info::theme_map::row(t, token).value;
    let id = SharedString::from(format!("theme-map-swatch-{}", value.field));
    let label = SharedString::from(format!("{} {}", value.field, as_rgba(value.value)));
    // The fill is the datum this swatch exists to show; everything around it
    // is `frame`, the box every other demonstration sits in.
    h_row(cx)
        .gap(crate::pages::SWATCH_LABEL_GAP)
        .items_center()
        .child(refined(
            div().size(crate::pages::SWATCH_SIZE).bg(value.value),
            Some(frame),
        ))
        .child(Label::new(label).text_sm())
        .info(ui, id.clone(), info::theme_map::swatch(t, token, native))
        .debug_selector(move || id.to_string())
}

// ---------------------------------------------------------------------------
// The Basic page's own samples (Basic v3)
// ---------------------------------------------------------------------------

/// `button` labelled `label`. Where the installed 0.8.0 theme states the
/// font `geometry::button_label` reads, or the label is an element of
/// docs/showcase-elements.toml, the label is the Button's child, in the box
/// upstream puts its own `label` in (button/button.rs, `RenderOnce for
/// Button`: `min_w_0`, `whitespace_nowrap`, `text_ellipsis`): in
/// `button.label(NONE)`'s font through `geometry::button_label`, because upstream sizes
/// a `.label()` from the `Size` enum on an element no style reaches, and
/// recording its bounds where it is listed. The Button is named by the label
/// as `Button::label` would name it. Otherwise `Button::label`.
/// `id` is also the label key of docs/showcase-elements.toml: an `id` that
/// is not listed there gets no bounds record, by design.
pub(crate) fn labelled(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    button: Button,
    id: &str,
    label: impl Into<SharedString>,
) -> Button {
    let label = label.into();
    let text = geometry(cx, native_theme_gpui::geometry::button_label).and_then(Result::ok);
    let listed = elements::label_of(id);
    if text.is_none() && listed.is_none() {
        return button.label(label);
    }
    let boxed = div()
        .relative()
        .min_w_0()
        .whitespace_nowrap()
        .text_ellipsis();
    button.accessibility_label(label.clone()).child(
        refined(boxed, text.as_ref())
            .child(label)
            .when_some(listed, |this, listed| {
                this.child(elements::record(ui, listed))
            }),
    )
}

/// `icon` in a box of its own size that records its bounds as the element
/// `listed`, where it is one.
fn listed_icon(
    ui: &Entity<InfoRegistry>,
    icon: impl IntoElement,
    listed: Option<&'static str>,
) -> AnyElement {
    match listed {
        Some(listed) => div()
            .relative()
            .flex_none()
            .child(icon)
            .child(elements::record(ui, listed))
            .into_any_element(),
        None => icon.into_any_element(),
    }
}

/// A tool button's box where the theme states the button's padding: its
/// icon and the padding sides the installed 0.8.0 theme states for
/// `button.body(NONE)` round it, in place of the height and the side padding
/// upstream gives a Button of its Size (button/button.rs, `RenderOnce for
/// Button`: `h_6`/`h_8`, `px_2`/`px_2p5`); a side the theme leaves unstated
/// keeps upstream's. It is rounded by `button.body(NONE).corners` where the
/// theme states a radius gpui can draw, in place of the Theme's radius the
/// Button takes (the same, `rounding`), which stands otherwise. A Ghost
/// Button draws no border at rest (the same, `border_l_1` and its siblings
/// go to the Default and outline variants alone; under a theme that states
/// the toolbar's outline, `native_theme_gpui::geometry::toolbar_button_rest`'s border is
/// transparent at rest). `None` before `native_theme_gpui::apply` ran.
fn tool_button_box(cx: &App) -> Option<StyleRefinement> {
    value(cx, tool_box_of)
}

/// [`tool_button_box`] under the 0.8.0 theme `r`.
fn tool_box_of(r: &native_theme::ResolvedTheme) -> StyleRefinement {
    let info::buttons::ToolBox { sides, radius, .. } = info::buttons::ToolBox::of(r);
    let style = match radius {
        Some(radius) => StyleRefinement::default().rounded(px(radius.max(0.))),
        None => StyleRefinement::default(),
    };
    let [top, _, bottom, _] = sides;
    let style = if top.is_some() || bottom.is_some() {
        style.h_auto()
    } else {
        style
    };
    padded(style, sides, None::<Pixels>, None)
}

/// Where a tool button's icon colour comes from ([`tool_icon_tinted`]): the
/// 0.8.0 builder that gives it for a state, its name, and the homes it reads
/// at rest, in `CHECKED` and in `DISABLED`.
struct IconTint {
    colour: fn(&native_theme::ResolvedTheme, WidgetState) -> Option<Hsla>,
    builder: &'static str,
    rest: &'static str,
    checked: &'static str,
    disabled: &'static str,
}

/// A toolbar Button's icon colour, `toolbar.button_icon`'s.
const TOOLBAR_ICON_TINT: IconTint = IconTint {
    colour: native_theme_gpui::geometry::toolbar_button_icon_color,
    builder: "native_theme_gpui::geometry::toolbar_button_icon_color",
    rest: "toolbar.button_icon(NONE).color",
    checked: "toolbar.button_icon(CHECKED).color",
    disabled: "toolbar.button_icon(DISABLED).color",
};

/// A flat Button's icon colour, `button.icon(<state>; variant=Flat)`'s.
const FLAT_ICON_TINT: IconTint = IconTint {
    colour: native_theme_gpui::geometry::ghost_button_icon_color,
    builder: "native_theme_gpui::geometry::ghost_button_icon_color",
    rest: "button.icon(NONE; variant=Flat).color",
    checked: "button.icon(CHECKED; variant=Flat).color",
    disabled: "button.icon(DISABLED; variant=Flat).color",
};

/// A tool button's icon `glyph`, built in `state`: at rest (`NONE`), in
/// `CHECKED` or in `DISABLED`, in the colour `tint`'s builder gives the
/// installed 0.8.0 theme for that state, [`TOOLBAR_ICON_TINT`]'s
/// `toolbar.button_icon`'s or [`FLAT_ICON_TINT`]'s
/// `button.icon(<state>; variant=Flat)`'s; as it is where that gives none,
/// or before `native_theme_gpui::apply` ran: the Button's text colour then, and an image
/// its own. Its info says so in an "icon colour" line.
fn tool_icon_tinted(
    cx: &App,
    glyph: Glyph,
    state: WidgetState,
    tint: &IconTint,
    button_info: &mut WidgetInfo,
) -> Glyph {
    match value(cx, |r| (tint.colour)(r, state)).flatten() {
        Some(colour) if !matches!(glyph, Glyph::Raster(..)) => {
            let home = if state == WidgetState::CHECKED {
                format!("{}, a rule stating it for the state", tint.checked)
            } else if state == WidgetState::DISABLED {
                format!("{}, a rule stating it for the state", tint.disabled)
            } else {
                tint.rest.to_string()
            };
            *button_info = button_info.clone().instance(
                "icon colour",
                format!(
                    "{home} {}, given the Icon by {}: an Icon takes one colour, so it stays under the pointer and pressed (native-theme-gpui README, Limits)",
                    as_rgba(colour),
                    tint.builder
                ),
            );
            glyph.text_color(colour)
        }
        _ => glyph,
    }
}

/// What an icon of one colour is drawn in on a disabled tool button that
/// stands alone, before its opacity, where the theme greys a disabled tool
/// button's icon (kde-breeze, kde-more.md K224): `button.icon(DISABLED)`'s,
/// the grey of the colour it has enabled, as a push button's icon.
/// `toolbar.button_icon(DISABLED).color` is another button's, one in a tool
/// bar, whose icon takes the bar's own disabled text before it is greyed.
/// `None` where the theme states no greys.
pub(crate) fn stand_alone_disabled_grey(r: &native_theme::ResolvedTheme) -> Option<Hsla> {
    use native_theme::{IconRenderingMode, IconStated};
    let icon = r.button.icon(WidgetState::DISABLED);
    let ruled = |bit| icon.from_state.contains(bit);
    (ruled(IconStated::COLOR)
        && ruled(IconStated::RENDERING_MODE)
        && icon.rendering_mode == IconRenderingMode::Grayscale)
        .then(|| info::stated(icon.color))
}

/// The "icon colour" line of a tool button drawn in
/// [`stand_alone_disabled_grey`]'s `grey`.
fn stand_alone_grey_line(r: &native_theme::ResolvedTheme, grey: Hsla) -> String {
    let icon = r.toolbar.button_icon(WidgetState::DISABLED);
    let opacity = if icon.stated.contains(native_theme::IconStated::OPACITY) {
        format!(
            ", at toolbar.button_icon(DISABLED).opacity, {}",
            info::percent_text(icon.opacity)
        )
    } else {
        String::new()
    };
    format!(
        "{}, the grey of the icon's enabled colour{opacity}: the button stands alone, so it is button.icon(DISABLED).color; toolbar.button_icon(DISABLED).color is the grey of an icon in a tool bar (kde-more.md K224)",
        as_rgba(grey)
    )
}

/// A toggle button reading `label`, `on` or off. Under a native theme the
/// theme-drawn `widgets::Button`, toggled. Else, off, a plain [`button`];
/// on, a Default Button refined by `geometry::button`, shown selected, and
/// refined by
/// `geometry::button_checked` -- filled with `button.body(CHECKED).fill` and
/// lettered in `button.label(CHECKED).color`, each where a rule states it for
/// the state. Upstream's selected style fills it with its `button_active`
/// token and letters it in `button_foreground` (button/button.rs,
/// `ButtonVariant::selected`), which stand where no rule does (0.8.0 spec §10,
/// rule 0a); the Button replays the caller's style over that state
/// (button/button.rs, `RenderOnce for Button`, `styles.selected`), so the
/// stated ones win.
pub(crate) fn toggle_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    on: bool,
) -> Stateful<Div> {
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        let drawn_as = info::buttons::NativeButton {
            query: native_theme::ButtonQuery::default().state(if on {
                WidgetState::CHECKED
            } else {
                WidgetState::NONE
            }),
            toolbar: false,
            icon: false,
            loading: false,
        };
        let button = widgets::Button::new(id).label(label).toggled(on);
        return theme_drawn_button(ui, r, id, button, drawn_as, |info| {
            info.instance(
                "state",
                if on {
                    "toggled on: drawn at CHECKED, and a screen reader is told it is pressed"
                } else {
                    "toggled off: drawn at rest, and a screen reader is told it is not pressed"
                },
            )
        });
    }
    if !on {
        return button(
            ui,
            cx,
            DemoButton {
                id,
                label,
                kind: ButtonKind::Bordered,
                state: ButtonState::Idle,
                icon: None,
            },
        );
    }
    checked_button(ui, cx, id, label, None)
}

/// A toolbar's button of a text and no icon that the installed 0.8.0 theme
/// draws as a push button ([`text_tool_pushed`]): what it runs when clicked,
/// and the lines its info adds to the push button's.
pub(crate) struct PushedTool<'a> {
    pub on_click: Option<ClickHandler>,
    pub notes: Box<dyn FnOnce(WidgetInfo) -> WidgetInfo + 'a>,
}

/// What a [`PushedTool`] runs when clicked.
pub(crate) type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

impl PushedTool<'_> {
    /// Its click, and `info` with [`PUSHED_TOOL_NOTE`] and its notes added;
    /// no click and `info` as it is where there is none.
    fn noted(pushed: Option<Self>, info: WidgetInfo) -> (Option<ClickHandler>, WidgetInfo) {
        match pushed {
            Some(Self { on_click, notes }) => {
                (on_click, notes(info.instance("form", PUSHED_TOOL_NOTE)))
            }
            None => (None, info),
        }
    }
}

/// The "form" line of a toolbar's button drawn as a push button
/// ([`text_tool_pushed`]).
pub(crate) const PUSHED_TOOL_NOTE: &str = "a push button, as the theme draws a toolbar's button \
     of a text and no icon (toolbar.text_button_as_push_button): gpui-component's Default \
     Button refined by native_theme_gpui::geometry::button, in button.body and button.label, as \
     widgets::Button::toolbar() draws it";

/// Whether a toolbar's button showing its text alone, no icon, is drawn as a
/// push button: where the installed 0.8.0 theme states
/// `toolbar.text_button_as_push_button` (adwaita, gnome-black-box.md GN-51),
/// as `widgets::Button::toolbar()` and the egui and iced showcases draw such
/// a button.
pub(crate) fn text_tool_pushed(cx: &App) -> bool {
    resolved(cx).is_some_and(|r| r.toolbar.text_button_as_push_button == Some(true))
}

/// A toolbar's button of a text and no icon drawn as a push button
/// ([`text_tool_pushed`]) without `widgets`: reading `label`, gpui-component's
/// Default Button refined by `geometry::button`, as [`component_button`]
/// builds one in `state`; `checked` for a switch that is on, shown selected
/// and refined by `geometry::button_checked`, as an on [`toggle_button`].
pub(crate) fn pushed_tool_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    (state, checked): (ButtonState, bool),
    pushed: PushedTool<'_>,
) -> Stateful<Div> {
    if checked {
        return checked_button(ui, cx, id, label, Some(pushed));
    }
    button_turning_as(
        ui,
        cx,
        DemoButton {
            id,
            label,
            kind: ButtonKind::Default,
            state,
            icon: None,
        },
        None,
        false,
        None,
        Some(pushed),
    )
}

/// The on half of [`toggle_button`] without `widgets`, or of a toolbar's
/// switch drawn as a push button where `pushed` is given
/// ([`pushed_tool_button`]).
fn checked_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
    pushed: Option<PushedTool<'_>>,
) -> Stateful<Div> {
    let mut button_info = info::buttons::checked_toggle(
        info::buttons::button(
            cx.theme(),
            ButtonKind::Default,
            ButtonState::Idle,
            false,
            false,
            None,
            button_theme(cx),
        ),
        cx.theme(),
        button_theme(cx),
    );
    let button = native_info(
        Button::new(id),
        cx,
        native_theme_gpui::geometry::button,
        "button",
        &mut button_info,
    );
    let checked = info::native_value(
        cx,
        native_theme_gpui::geometry::button_checked,
        "button_checked",
        &mut button_info,
    );
    if let (Some(_), Some(r)) = (&checked, resolved(cx)) {
        let b = &r.button;
        button_info = button_info.instance(
            "state",
            toggle_state_line(
                drawn_state_fill(&b.body(WidgetState::CHECKED)).is_some(),
                native_theme_gpui::state_text_color_of(&b.label(WidgetState::CHECKED)).is_some(),
            ),
        );
    }
    let (on_click, button_info) = PushedTool::noted(pushed, button_info);
    let button = refined(button.selected(true).toggled(true), checked.as_ref());
    let button = labelled(ui, cx, button, id, label)
        .when_some(on_click, |button, on_click| button.on_click(on_click));
    InfoExt::info(button, ui, id, button_info).debug_selector(move || id.into())
}

/// The toggle button's "state" line: what its checked fill and label are
/// painted with, from which of `button.body(CHECKED).fill` and
/// `button.label(CHECKED).color` the theme states.
pub(crate) fn toggle_state_line(checked_fill: bool, checked_label: bool) -> String {
    let fill = if checked_fill {
        "button.body(CHECKED).fill"
    } else {
        "ThemeColor button_active, which native_theme_gpui::apply sets from button.body(PRESSED).fill, gpui-component's own selected fill: no rule states button.body(CHECKED).fill, so geometry::button_checked sets no fill and upstream's selected fill stands (button/button.rs, ButtonVariant::selected; 0.8.0 spec §10, rule 0a)"
    };
    let text = if checked_label {
        "button.label(CHECKED).color"
    } else {
        "gpui-component's own button_foreground: no rule states button.label(CHECKED).color, so geometry::button_checked sets no text colour, not the pressed label"
    };
    format!("selected: on, filled with {fill} and lettered in {text}")
}

/// A dialog's default button, the one Enter activates, reading `label`:
/// under a native theme the theme-drawn `widgets::Button` at DEFAULT.
/// Where the installed 0.8.0 theme gives it a look of its own
/// (`native_theme_gpui::variants::default_button`, a rule stating
/// `button.body(DEFAULT).fill`), a Button on that custom variant, refined by
/// `native_theme_gpui::geometry::button` and then by `native_theme_gpui::geometry::default_button_rest`,
/// its rest fill and frame, which the variant does not give (its own rest
/// fill is a fifth of its border colour, button/button.rs,
/// `ButtonVariant::bg_color`); elsewhere the primary Button, refined by
/// `native_theme_gpui::geometry::button` alone, as macOS and Windows draw it, and
/// upstream's own where the theme leaves a home the look needs without a
/// value gpui can take, which its info names (0.8.0 spec §10, rule 0).
pub(crate) fn dialog_default_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    label: &'static str,
) -> Stateful<Div> {
    // Under a theme that gives the default button a look of its own (a rule
    // stating `button.body(DEFAULT).fill`), the theme-drawn default button;
    // else the theme-drawn primary button, as gpui-component's dialog draws
    // its OK button, and as the iced and egui showcases draw theirs.
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        let own_look = matches!(
            native_theme_gpui::variants::default_button(r, cx),
            Ok(Some(_))
        );
        let query = if own_look {
            native_theme::ButtonQuery::default().state(WidgetState::DEFAULT)
        } else {
            native_theme::ButtonQuery::from(native_theme::ButtonVariant::Primary)
        };
        let drawn_as = info::buttons::NativeButton {
            query,
            toolbar: false,
            icon: false,
            loading: false,
        };
        let button = if own_look {
            widgets::Button::new(id).label(label).default_button(true)
        } else {
            widgets::Button::new(id)
                .label(label)
                .variant(native_theme::ButtonVariant::Primary)
        };
        let note = if own_look {
            "a dialog's default button, Button::default_button: drawn at DEFAULT, as the theme states it; the look alone, as the row holds no dialog"
        } else {
            "a dialog's default button, drawn as the primary Button: the theme gives the default button no look of its own (no rule states button.body(DEFAULT).fill), so it is drawn as gpui-component's dialog draws its OK button; the look alone, as the row holds no dialog"
        };
        return theme_drawn_button(ui, r, id, button, drawn_as, |info| {
            info.instance("default", note)
        });
    }
    let own = resolved(cx).map(|r| -> native_theme_gpui::Mapped<_> {
        let variant = native_theme_gpui::variants::default_button(r, cx)?;
        let rest = native_theme_gpui::geometry::default_button_rest(r)?;
        Ok(variant.zip(rest).map(|look| (r, look)))
    });
    let (button, button_info) = match own {
        Some(Ok(Some((r, (variant, rest))))) => {
            let mut button_info = info::buttons::dialog_default(cx.theme(), r);
            let button = native_info(
                Button::new(id).custom(variant),
                cx,
                native_theme_gpui::geometry::button,
                "button",
                &mut button_info,
            );
            (
                refined(button, Some(&rest)),
                button_info.geometry("default_button_rest"),
            )
        }
        own => {
            let mut button_info = info::buttons::button(
                cx.theme(),
                ButtonKind::Primary,
                ButtonState::Idle,
                false,
                false,
                None,
                button_theme(cx),
            );
            if let Some(Err(unmapped)) = own {
                button_info = button_info.instance(
                    "default look",
                    format!(
                        "the primary Button, gpui-component's own: the theme states no value gpui can take at {}, which native_theme_gpui::variants::default_button and native_theme_gpui::geometry::default_button_rest need",
                        unmapped.home()
                    ),
                );
            }
            let button = native_info(
                Button::new(id).primary(),
                cx,
                native_theme_gpui::geometry::button,
                "button",
                &mut button_info,
            );
            (button, button_info)
        }
    };
    InfoExt::info(labelled(ui, cx, button, id, label), ui, id, button_info)
        .debug_selector(move || id.into())
}

/// One of the Basic page's icon buttons.
pub(crate) struct IconButton<'a> {
    pub id: &'static str,
    /// The button's label where the chosen set has no icon for its role.
    pub name: &'static str,
    /// Its role's icon as the chosen set gives it
    /// (`Showcase::role_chrome_icon`).
    pub drawn: &'a (ChromeIcon, Option<IconName>),
    /// The element of docs/showcase-elements.toml its icon is.
    pub listed: &'static str,
    /// Whether it is a switch that is on: selected, and refined by
    /// `geometry::toolbar_button_checked`.
    pub selected: bool,
    /// Whether it is disabled: `Button::disabled(true)`, refined by
    /// `geometry::toolbar_button_disabled`, its icon tinted for `DISABLED`.
    pub disabled: bool,
}

/// An icon-only button as the toolbar's (`toolbar_button`): the toolbar's
/// variant, its icon native-theme's for a role as the chosen set gives it
/// (`Showcase::role_chrome_icon`), at `toolbar.button_icon(NONE).size`, the icon
/// recording its bounds as the element `listed_icon`. Where the set has no
/// icon for the role the button shows `name` instead -- never another set's
/// icon; a disabled one shows an icon whose one colour is its own in the
/// button's (`ChromeIcon::disabled`). A button given `on_click` is a switch (the edit-mode one,
/// `Showcase::basic_edit`): while `selected` it is shown selected and refined
/// by `geometry::toolbar_button_checked` after its other refinements. A
/// `disabled` one is gpui-component's disabled Button, refined by
/// `geometry::toolbar_button_disabled` after the rest refinement, which
/// upstream replays over its disabled style (button/button.rs,
/// `RenderOnce for Button`), its icon tinted for `DISABLED`.
pub(crate) fn icon_button(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    spec: IconButton<'_>,
    on_click: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> Stateful<Div> {
    let IconButton {
        id,
        name,
        drawn,
        listed,
        selected,
        disabled,
    } = spec;
    let state = if disabled {
        WidgetState::DISABLED
    } else if selected {
        WidgetState::CHECKED
    } else {
        WidgetState::NONE
    };
    let off = disabled.then(|| (drawn.0.clone().disabled(), drawn.1.clone()));
    let drawn = match &off {
        Some(off) => off,
        None => drawn,
    };
    let icon = role_glyph_of(drawn);
    // Under a native theme, the theme-drawn toolbar Button: its body, label
    // and icon in each state are `toolbar.button*`'s, its ring the theme's.
    #[cfg(feature = "widgets")]
    if let Some(r) = resolved(cx) {
        let query = native_theme::ButtonQuery::default().state(state);
        let size = widgets::ButtonLook::of(r, query, true)
            .ok()
            .and_then(|look| look.icon_size);
        // An image keeps its own colours.
        let grey = stand_alone_disabled_grey(r)
            .filter(|_| disabled && icon.is_some() && !drawn.0.is_raster());
        let drawn_as = info::buttons::NativeButton {
            query,
            toolbar: true,
            icon: icon.is_some() && !drawn.0.is_raster() && grey.is_none(),
            loading: false,
        };
        let switch = on_click.is_some();
        let glyph = icon.map(|icon| {
            let icon = listed_icon(ui, glyph_at(icon, size.map(Size::Size)), Some(listed));
            match grey {
                Some(grey) => div()
                    .flex_none()
                    .text_color(grey)
                    .child(icon)
                    .into_any_element(),
                None => icon,
            }
        });
        let button = widgets::Button::new(id)
            .toolbar()
            .disabled(disabled)
            .when(switch, |button| button.toggled(selected))
            .when_some(on_click, |button, on_click| button.on_click(on_click))
            .map(|button| match glyph {
                Some(glyph) => button.icon(glyph).accessibility_label(name),
                None => button.label(name),
            });
        let raster = drawn.0.is_raster();
        return theme_drawn_button(ui, r, id, button, drawn_as, |info| {
            let info = info.instance("icon", format!("{name}, at toolbar.button_icon(NONE).size"));
            let info = if raster {
                info.instance(
                    "icon colour",
                    format!(
                        "its own, drawn as an image (gpui::img), {}",
                        info::chrome::RASTER_ICON_COLOUR
                    ),
                )
            } else if let Some(grey) = grey {
                info.instance("icon colour", stand_alone_grey_line(r, grey))
            } else {
                info
            };
            if switch {
                info.instance(
                    "state",
                    "an edit-mode switch, on at start; a click switches it (Showcase::basic_edit)",
                )
            } else {
                info
            }
        });
    }
    if text_tool_pushed(cx) && icon.is_none() {
        let switch = on_click.is_some();
        let pushed = PushedTool {
            on_click: on_click.map(|on_click| Box::new(on_click) as ClickHandler),
            notes: Box::new(move |info| {
                let info = info.instance(
                    "icon",
                    format!(
                        "none: the chosen icon set has none for its role, so the button shows {name} as its label"
                    ),
                );
                if switch {
                    info.instance(
                        "state",
                        "an edit-mode switch, on at start; a click switches it (Showcase::basic_edit)",
                    )
                } else {
                    info
                }
            }),
        };
        let state = if disabled {
            ButtonState::Disabled
        } else {
            ButtonState::Idle
        };
        return pushed_tool_button(ui, cx, id, name, (state, selected), pushed);
    }
    let (variant, from) = toolbar_variant(cx);
    let mut button_info = info::buttons::icon_button(
        cx.theme(),
        icon.is_some(),
        on_click.as_ref().map(|_| selected),
        resolved(cx),
        from,
    )
    .instance("icon", format!("{name}, at toolbar.button_icon(NONE).size"));
    if drawn.0.is_raster() {
        button_info = button_info.instance(
            "icon colour",
            format!(
                "its own, drawn as an image (gpui::img), {}",
                info::chrome::RASTER_ICON_COLOUR
            ),
        );
    }
    let icon = icon.map(|icon| {
        let size = info::native_value(
            cx,
            native_theme_gpui::geometry::icon_size_toolbar,
            "icon_size_toolbar",
            &mut button_info,
        );
        let glyph = glyph_at(icon, size);
        let greyed = resolved(cx)
            .filter(|_| disabled && !drawn.0.is_raster())
            .and_then(|r| stand_alone_disabled_grey(r).map(|grey| (r, grey)));
        if let Some((r, grey)) = greyed {
            button_info = button_info
                .clone()
                .instance("icon colour", stand_alone_grey_line(r, grey));
            let icon = r.toolbar.button_icon(WidgetState::DISABLED);
            let stated = icon.stated.contains(native_theme::IconStated::OPACITY);
            return glyph.text_color(if stated {
                grey.opacity(icon.opacity)
            } else {
                grey
            });
        }
        tool_icon_tinted(cx, glyph, state, &TOOLBAR_ICON_TINT, &mut button_info)
    });
    let button = native_info(
        refined(
            Button::new(id).custom(variant),
            tool_button_box(cx).as_ref(),
        ),
        cx,
        native_theme_gpui::geometry::toolbar_button_rest,
        "toolbar_button_rest",
        &mut button_info,
    );
    let button = if selected {
        native_info(
            button.selected(true),
            cx,
            native_theme_gpui::geometry::toolbar_button_checked,
            "toolbar_button_checked",
            &mut button_info,
        )
    } else {
        button
    };
    let button = if disabled {
        button_info = button_info.instance(
            "state",
            "disabled: Button::disabled(true), gpui-component's disabled style under native_theme_gpui::geometry::toolbar_button_rest and native_theme_gpui::geometry::toolbar_button_disabled, never hovered or pressed",
        );
        let label = value(cx, |r| {
            native_theme_gpui::state_text_color_of(&r.toolbar.button_label(WidgetState::DISABLED))
        })
        .flatten();
        if let Some(colour) = label {
            let takes = if drawn.0.is_raster() {
                "the label's; the icon, drawn as an image (gpui::img), takes none"
            } else {
                "the label's, and the icon's where no rule tints it for the state"
            };
            button_info = button_info.instance(
                "label colour",
                format!(
                    "toolbar.button_label(DISABLED).color, a rule stating it for the state {}, native_theme_gpui::geometry::toolbar_button_disabled's text colour: {takes}",
                    as_rgba(colour)
                ),
            );
        }
        native_info(
            button.disabled(true),
            cx,
            native_theme_gpui::geometry::toolbar_button_disabled,
            "toolbar_button_disabled",
            &mut button_info,
        )
    } else {
        button
    };
    let button = match on_click {
        Some(on_click) => button.on_click(on_click),
        None => button,
    };
    let button = match icon {
        Some(icon) => button
            .accessibility_label(name)
            .child(listed_icon(ui, icon, Some(listed))),
        None => labelled(ui, cx, button, id, name),
    };
    InfoExt::info(button, ui, id, button_info).debug_selector(move || id.into())
}

/// A line of text of the Basic page's Typography group or of the Typography
/// page's text roles.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TypeRole {
    Caption,
    Body,
    SectionHeading,
    DialogTitle,
    Display,
    Monospace,
}

/// The text style `role` is set in, of `typography`, and its home:
/// `typography.caption`, `headline` (the platform's section heading, as
/// [`heading_role`] reads it), `title1` (0.7.2's
/// `text_scale.dialog_title`) or `display`, each laid over `body`, property by property
/// (0.8.0 spec §4, `Typography::over_body`), and `body` where the theme states no
/// such slot; `body` or `monospace` as they are (`monospace` is never laid
/// over `body`).
pub(crate) fn type_style(
    typography: &native_theme::Typography,
    role: TypeRole,
) -> (native_theme::TextStyle, &'static str) {
    let (slot, home) = match role {
        TypeRole::Body => return (typography.body.clone(), "typography.body"),
        TypeRole::Monospace => return (typography.monospace.clone(), "typography.monospace"),
        TypeRole::Caption => (typography.caption.as_ref(), "typography.caption"),
        TypeRole::SectionHeading => (typography.headline.as_ref(), "typography.headline"),
        TypeRole::DialogTitle => (typography.title1.as_ref(), "typography.title1"),
        TypeRole::Display => (typography.display.as_ref(), "typography.display"),
    };
    let home = if slot.is_some() {
        home
    } else {
        "typography.body"
    };
    (typography.over_body(slot), home)
}

/// What a type line is lettered in ([`type_look`]): each property `None`
/// where the style states none, which leaves the Label's own (0.8.0 spec §10,
/// rule 0).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeLook {
    pub(crate) home: &'static str,
    pub(crate) family: Option<SharedString>,
    /// `size_px`, which the theme's text scale has already scaled.
    pub(crate) size: Option<Pixels>,
    /// The line box ([`line_box`]), where the style states a line height or
    /// a size.
    pub(crate) line_height: Option<Pixels>,
    pub(crate) weight: Option<FontWeight>,
    pub(crate) slant: Option<gpui::FontStyle>,
    pub(crate) colour: Option<Hsla>,
}

/// The look of `role`'s style in `typography` ([`type_style`]), each
/// property where the style states it.
pub(crate) fn type_look(typography: &native_theme::Typography, role: TypeRole) -> TypeLook {
    use native_theme::{FontStyle as NtFontStyle, TextStated};
    let (style, home) = type_style(typography, role);
    let has = |bit| style.stated.contains(bit);
    TypeLook {
        home,
        family: has(TextStated::FAMILY).then(|| native_theme_gpui::font_family(&style.family)),
        size: has(TextStated::SIZE_PX).then(|| px(style.size_px)),
        line_height: (has(TextStated::LINE_HEIGHT) || has(TextStated::SIZE_PX))
            .then(|| px(line_box(typography, &style))),
        weight: has(TextStated::WEIGHT).then(|| FontWeight(f32::from(style.weight))),
        slant: has(TextStated::STYLE)
            .then_some(style.style)
            .and_then(|slant| match slant {
                NtFontStyle::Normal => Some(gpui::FontStyle::Normal),
                NtFontStyle::Italic => Some(gpui::FontStyle::Italic),
                NtFontStyle::Oblique => Some(gpui::FontStyle::Oblique),
                _ => None,
            }),
        colour: native_theme_gpui::text_color_of(&style),
    }
}

/// `text` in `role`'s type, the installed 0.8.0 theme's text style for it
/// ([`type_look`]): its family, size, line box, weight, slant and colour,
/// each the Label's own where the style states none, as without an installed
/// theme.
pub(crate) fn type_line(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    role: TypeRole,
    text: &'static str,
) -> Stateful<Div> {
    let look = value(cx, |r| type_look(&r.typography, role));
    let mut label_info = info::text::label(cx.theme()).variant(text);
    let mut label = Label::new(text);
    if let Some(look) = look {
        let over_body = match look.home {
            "typography.caption"
            | "typography.headline"
            | "typography.title1"
            | "typography.display" => {
                " laid over typography.body, each property it leaves unstated the body's (0.8.0 spec §4, Typography::over_body)"
            }
            _ => "",
        };
        label_info = label_info.config(
            "type",
            format!(
                "{}{over_body}: its family, size_px (which the theme's text scale has already scaled), line box (its line_height where stated, else its size by typography.line_height_multiplier, 0.8.0 spec §4), weight, slant and colour, each where stated, else the Label's own (0.8.0 spec §10, rule 0)",
                look.home
            ),
        );
        label = label
            .when_some(look.size, |l, size| l.text_size(size))
            .when_some(look.line_height, |l, line| l.line_height(line))
            .when_some(look.weight, |l, weight| l.font_weight(weight))
            .when_some(look.family, |l, family| l.font_family(family))
            .when_some(look.colour, |l, colour| l.text_color(colour));
        if let Some(slant) = look.slant {
            label.text_style().font_style = Some(slant);
        }
    }
    label
        .info(ui, id, label_info)
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}

/// The glyph a role's `drawn` icon is (`Showcase::role_chrome_icon`):
/// gpui-component's own where its built-in set is chosen, the chosen set's
/// SVG or pixels otherwise, drawn as `chrome_glyph` draws one; `None` where
/// the set has none for the role.
fn role_glyph_of(drawn: &(ChromeIcon, Option<IconName>)) -> Option<Glyph> {
    match drawn {
        (ChromeIcon::Builtin(_), Some(icon)) => Some(Glyph::svg(Icon::new(icon.clone()))),
        (ChromeIcon::Loaded(_, bytes), _) => Some(Glyph::svg(Icon::default().data(bytes))),
        (ChromeIcon::Raster(name, raster), _) => Some(Glyph::Raster(name, raster.clone(), None)),
        _ => None,
    }
}

/// native-theme's icon for a role, `drawn`, of the chosen set, at the size
/// `role` gives it under the installed 0.8.0 theme
/// (`native_theme_gpui::geometry::icon_size_small`, `_toolbar`, `_large`:
/// `icons.sizes.small`, `toolbar`, `large`), its own size where the theme
/// states none ([`sized_glyph`]), reporting itself as `variant`. Where
/// the set has no icon for the role, nothing is drawn -- never another
/// set's.
pub(crate) fn sized_icon(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    drawn: &(ChromeIcon, Option<IconName>),
    role: fn(&native_theme::ResolvedTheme) -> native_theme_gpui::Mapped<Size>,
    variant: &'static str,
) -> Stateful<Div> {
    let shown = role_glyph_of(drawn).map(|icon| sized_glyph(cx, icon, role));
    let info = WidgetInfo::new("Icon")
        .variant(variant)
        .instance("icon", "IconRole::FolderOpen, of the chosen set");
    div()
        .children(shown)
        .info(ui, id, info)
        .debug_selector(move || id.into())
}

/// One row of [`files_table`]: its two cells' texts, the elements of
/// docs/showcase-elements.toml its cells are, where they are ones, its font
/// and text colour, its fill, the colour of its lines, and whether the
/// header's line closes it.
struct TableLine<'a> {
    cells: [&'static str; 2],
    listed: [Option<&'static str>; 2],
    /// The first part of each cell's element id, its column the second.
    cell_id: &'static str,
    font: &'a native_theme::TextStyle,
    /// `font`'s home, which [`text_in`] names.
    font_home: &'static str,
    text: Hsla,
    fill: Option<Hsla>,
    /// The line down the first cell's right edge and, where `closed`, the
    /// one along the bottom: `list.grid_color` in a body row, the header's
    /// `list.header_separator(NONE).fill`, else that.
    line: Hsla,
    /// The width of the line down the first cell's right edge.
    down_width: Pixels,
    /// The width of the line along the bottom, where `closed`.
    along_width: Pixels,
    closed: bool,
    /// The row's height where it is not a body row's.
    height: Option<Pixels>,
    /// The header's sections' fills; `None` for a body row.
    sections: Option<SectionFills>,
    /// How the cells' texts stand across their cells, at the start where
    /// `None`: `list.header_align` in the header.
    align: Option<native_theme::TitleAlign>,
    /// Whether the last cell has the line down its right edge too.
    after_last: bool,
    /// What the cell under the pointer alone takes; `None` where its row
    /// does, or neither.
    lit: Option<LitCell>,
}

/// The fill, text colour and outline the cell under the pointer takes in a
/// body row of [`files_table`], and the radii of the row's lower corners.
#[derive(Clone, Copy)]
struct LitCell {
    row: usize,
    fill: Hsla,
    text: Option<Hsla>,
    edge: Option<(Hsla, Pixels)>,
    lower_corners: Pixels,
}

/// The fills a header section of [`files_table`] takes on its own, each
/// where a rule states one for its state: under the pointer
/// `list.header(HOVER).fill`; pressed `list.header(PRESSED).fill`, else the
/// hovered fill, a pressed section being under the pointer. Where none is
/// stated a section keeps the header's fill: gpui-component's own table
/// header has no hover or pressed style (table/state.rs, `render_th`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SectionFills {
    pub hover: Option<Hsla>,
    pub active: Option<Hsla>,
}

impl SectionFills {
    /// The fills of a section `hover` fills under the pointer and `pressed`
    /// fills pressed, each `None` where no rule states it.
    pub(crate) fn of(hover: Option<Hsla>, pressed: Option<Hsla>) -> Self {
        Self {
            hover,
            active: pressed.or(hover),
        }
    }
}

/// The state of [`files_table`]'s header sections: `Selected` where the
/// table holds a selected row, so that every section holds a selected cell,
/// which a `QTableView` draws at its selected look, bold (kde-more.md K248,
/// `highlightSections`); else at rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HeadState {
    Rest,
    Selected,
}

/// The homes of the header's values at a [`HeadState`].
pub(crate) struct HeadHomes {
    pub fill: &'static str,
    pub colour: &'static str,
    pub label: &'static str,
    pub hover: &'static str,
    pub pressed: &'static str,
}

impl HeadState {
    /// The state the header's parts are asked at.
    pub(crate) fn state(self) -> WidgetState {
        match self {
            Self::Rest => WidgetState::NONE,
            Self::Selected => WidgetState::SELECTED,
        }
    }

    /// The homes of the values the header reads at this state.
    pub(crate) fn homes(self) -> HeadHomes {
        match self {
            Self::Rest => HeadHomes {
                fill: "list.header(NONE).fill",
                colour: "list.header_label(NONE).color",
                label: "list.header_label(NONE)",
                hover: "list.header(HOVER).fill",
                pressed: "list.header(PRESSED).fill",
            },
            Self::Selected => HeadHomes {
                fill: "list.header(SELECTED).fill",
                colour: "list.header_label(SELECTED).color",
                label: "list.header_label(SELECTED)",
                hover: "list.header(SELECTED|HOVER).fill",
                pressed: "list.header(SELECTED|PRESSED).fill",
            },
        }
    }
}

/// The widths [`files_table`]'s lines are drawn at, each with the home it
/// is read at; where the theme states none, the separator's own,
/// `separator.thickness`, which `widgets::Separator` draws a line at. A line
/// is drawn one device pixel thick at least, and none at a width of 0. A
/// theme whose `list.grid_shown` is `Some(false)` shows no grid
/// ([`GRID_HIDDEN`]): 0 for a body row's lines, and for the header's where
/// it states neither their width nor `list.header_separator(NONE).fill`,
/// so that they would be the grid's own. A theme that states that fill as
/// none has no line between the sections ([`SEPARATOR_UNFILLED`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TableLineWidths {
    /// Each body row's lines: `list.grid_width` (kde-more.md K818).
    pub grid: (f32, &'static str),
    /// The line inside the header's bottom edge: the bottom side of
    /// `list.header`'s stroke at the header's state ([`HeadState`]).
    pub header: (f32, &'static str),
    /// The header's line down the first section's right edge:
    /// `list.header_separator(NONE).min_size[0]` (kde-more.md K818).
    pub section: (f32, &'static str),
}

/// The home [`TableLineWidths`] names for a line the theme's
/// `list.grid_shown`, `Some(false)`, leaves out.
pub(crate) const GRID_HIDDEN: &str = "list.grid_shown";

/// The home [`TableLineWidths`] names for a header's line the theme states
/// as none: GNOME's border between two titles is transparent
/// (measured/gnome-rows.md GN-91.3).
pub(crate) const SEPARATOR_UNFILLED: &str = "list.header_separator(NONE).fill";

impl TableLineWidths {
    /// `r`'s widths, its header at `head`.
    pub(crate) fn of(r: &native_theme::ResolvedTheme, head: HeadState) -> Self {
        let own = (r.separator.thickness, "separator.thickness");
        let l = &r.list;
        let header_home = match head {
            HeadState::Rest => "list.header(NONE).stroke, its bottom side",
            HeadState::Selected => "list.header(SELECTED).stroke, its bottom side",
        };
        let header = bottom_line_width(&l.header(table_query(head.state())))
            .map(|width| (width, header_home));
        let separator = l.header_separator(WidgetState::NONE);
        let separated = separator.stated.contains(native_theme::PartStated::FILL);
        let unfilled = (separated && matches!(separator.fill, native_theme::Paint::None))
            .then_some((0.0, SEPARATOR_UNFILLED));
        let section = unfilled
            .or(separator.min_size[0]
                .map(|width| (width, "list.header_separator(NONE).min_size[0]")));
        let hidden = (l.grid_shown == Some(false)).then_some((0.0, GRID_HIDDEN));
        let head_own = unfilled.or(hidden.filter(|_| !separated)).unwrap_or(own);
        Self {
            grid: hidden
                .unwrap_or_else(|| l.grid_width.map_or(own, |width| (width, "list.grid_width"))),
            header: header.unwrap_or(head_own),
            section: section.unwrap_or(head_own),
        }
    }
}

/// The width of `part`'s line along its bottom side, where the theme states
/// its stroke: one stroke's width, else the bottom side's of a stroke stated
/// side by side, 0 where that side draws none.
fn bottom_line_width(part: &native_theme::PartStyle) -> Option<f32> {
    if !part.stated.contains(native_theme::PartStated::STROKE) {
        return None;
    }
    Some(match &part.stroke {
        native_theme::Stroke::None => 0.0,
        native_theme::Stroke::Uniform { width, .. } => *width,
        native_theme::Stroke::Complex(sides) => match sides.bottom.paint {
            native_theme::Paint::None => 0.0,
            _ => sides.bottom.width,
        },
    })
}

/// Which row of [`files_table`] is selected, and whether its window is
/// active, which decides the selected row's pair (`selection_pair`).
#[derive(Clone, Copy)]
pub(crate) struct TableSelection {
    pub row: usize,
    pub window_active: bool,
}

/// The fill `r` gives the selection of a view without the focus, where it
/// states one other than the selection's: `colors.selection
/// .unfocused_background` other than `colors.selection.background`. Only
/// then does a selected row change with the window's state
/// (`selection_pair`); where the theme states none the row keeps the list's
/// pair, as gpui-component paints a selected row alike in an active and an
/// inactive window (list/list_item.rs, `ListItem::render`).
pub(crate) fn inactive_selection_differs(
    r: &native_theme::ResolvedTheme,
) -> Option<native_theme::Color> {
    let s = &r.colors.selection;
    s.unfocused_background.filter(|fill| *fill != s.background)
}

/// The fill and text colour of a selected row of [`files_table`] under `r`,
/// or the home it leaves without a value gpui can take: while the window is
/// not active and the theme's inactive fill differs from its selection's
/// ([`inactive_selection_differs`]), `colors.selection.unfocused_background`
/// lettered `colors.selection.unfocused_foreground`, or the list's selected
/// text where the theme states no unfocused text (gpui-component letters a
/// selected row alike in either state, list/list_item.rs,
/// `ListItem::render`); otherwise a table's pair for a view without the
/// focus, which the table never takes: `list.highlight` and
/// `list.item_label` at `SELECTED | UNFOCUSED_VIEW` of `ListVariant::Table`
/// ([`table_query`]), as KDE draws a view's selected rows without the focus
/// (kde-more.md K162; the connector's `widgets::TableParts::view_focused`).
pub(crate) fn selection_pair(
    r: &native_theme::ResolvedTheme,
    window_active: bool,
) -> Result<(Hsla, Hsla), &'static str> {
    let at = table_query(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW);
    let fill = native_theme_gpui::fill_of(
        &r.list.highlight(at),
        "list.highlight(SELECTED|UNFOCUSED_VIEW).fill",
    )
    .map_err(|unmapped| unmapped.home())?
    .ok_or("list.highlight(SELECTED|UNFOCUSED_VIEW).fill")?;
    let text = native_theme_gpui::text_color_of(&r.list.item_label(at))
        .ok_or("list.item_label(SELECTED|UNFOCUSED_VIEW).color")?;
    match inactive_selection_differs(r).filter(|_| !window_active) {
        Some(inactive) => Ok((
            info::stated(inactive),
            r.colors
                .selection
                .unfocused_foreground
                .map_or(text, info::stated),
        )),
        None => Ok((fill, text)),
    }
}

/// The group an unselected row of the Basic table names itself by, whose
/// hover its outline follows (`files_table`).
const TABLE_ROW_GROUP: &str = "showcase-table-row";

/// The same of a cell, where the cell under the pointer is lit alone.
const TABLE_CELL_GROUP: &str = "showcase-table-cell";

/// What [`files_table`] paints under a 0.8.0 theme, each value read at its
/// home: where the theme states no value gpui can take at a home the frame,
/// the header or a row needs, [`TableLook::of`] names it and the Basic
/// page shows gpui-component's own table instead (0.8.0 spec §10, rule 0).
/// The query of a table's part at `state`: `ListVariant::Table`, as a
/// `QTableView`'s cells, highlight and header are asked for (the
/// connector's `widgets::TableParts` asks the same).
pub(crate) fn table_query(state: WidgetState) -> native_theme::ListQuery {
    native_theme::ListQuery::new(state).variant(native_theme::ListKind {
        variant: native_theme::ListVariant::Table,
        alternate: false,
    })
}

/// A refinement padding each side of `sides` (top, right, bottom, left,
/// as `native_theme_gpui::padding_of` gives them) that is stated, and no
/// other.
fn sides_padding(sides: [Option<f32>; 4]) -> StyleRefinement {
    let mut refined = StyleRefinement::default();
    let [top, right, bottom, left] = sides.map(|side| side.map(|v| px(v).into()));
    refined.padding.top = top;
    refined.padding.right = right;
    refined.padding.bottom = bottom;
    refined.padding.left = left;
    refined
}

struct TableLook<'a> {
    typography: &'a native_theme::Typography,
    /// `native_theme_gpui::geometry::list`: `list.container(NONE)`'s fill, edge and
    /// corners on the frame, and its padding on the sides it states.
    frame: StyleRefinement,
    /// The frame's inner radius ([`list_inner_radius`]), none where the
    /// theme states none, as macOS, whose frame is square then.
    inner: Pixels,
    /// The padding sides a table's cell states (`list.row` of
    /// `ListVariant::Table`, [`table_query`]), which pad each cell over
    /// gpui-component's own table cell padding on a side the theme states
    /// none for (table/table.rs, `TableCell::render`).
    padding: StyleRefinement,
    /// A table cell's `list.row(NONE).min_size[1]`; where the theme states
    /// none a row is as tall as its cells, as gpui-component's own table
    /// row is, which sets no height (table/table.rs, `TableRow::render`).
    row_height: Option<Pixels>,
    /// `list.grid_shown`: a line in `list.grid_color` on each body row's
    /// last row of pixels where it is `Some(true)` (kde-more.md K75, K256);
    /// none otherwise.
    grid_shown: bool,
    /// `list.grid_line_after_last_column`: the column line at the last
    /// column's right edge too, in the body rows (kde-more.md K256); none
    /// where it is unstated.
    line_after_last: bool,
    /// `list.header_align`, where the theme states it (kde-more.md K170).
    header_align: Option<native_theme::TitleAlign>,
    /// `native_theme_gpui::geometry::list_header_height`; where it gives none the header
    /// is as tall as a body row is.
    header_height: Option<Pixels>,
    /// `list.header_label` at the header's state ([`HeadState`]).
    header_label: native_theme::TextStyle,
    item_label: native_theme::TextStyle,
    /// `list.header`'s fill and `list.header_label`'s colour at the
    /// header's state.
    header: (Hsla, Hsla),
    sections: SectionFills,
    /// `list.grid_color`.
    grid: Hsla,
    /// `list.header_separator(NONE).fill`, else `list.grid_color`, the
    /// colour the connector gives gpui-component's own table lines
    /// (`table_row_border`).
    header_line: Hsla,
    /// The widths the header's and the rows' lines are drawn at.
    widths: TableLineWidths,
    /// `list.item_label(NONE).color`.
    item_text: Hsla,
    /// `list.highlight(HOVER).fill`, `None` where the theme states none,
    /// where an unselected row under the pointer takes the `list_hover`
    /// token a hovered ListItem paints (list/list_item.rs,
    /// `ListItem::render`).
    hover_fill: Option<Hsla>,
    /// `list.item_label(HOVER).color` where a rule states it for `HOVER`;
    /// else a hovered row keeps its text, as a ListItem's hover sets its
    /// fill alone (list/list_item.rs, `ListItem::render`).
    hover_text: Option<Hsla>,
    /// `list.highlight(HOVER)`'s stroke, where a rule states it for `HOVER`
    /// and its width is above 0; else no outline, as gpui-component draws
    /// none round a hovered row.
    hover_edge: Option<(Hsla, Pixels)>,
    /// Whether the pointer lights the cell under it alone, as KDE's table
    /// does (kde-more.md K217), where the theme states `list.interaction`
    /// `QtItemView`; elsewhere the row, which a click selects.
    lights_cells: bool,
    /// The selected row's fill and text ([`selection_pair`]).
    selected: (Hsla, Hsla),
}

impl<'a> TableLook<'a> {
    /// The table's look under `r` in a window that is `window_active` or
    /// not, its header at `head`, or the home `r` leaves without a value
    /// gpui can take that it needs.
    fn of(
        r: &'a native_theme::ResolvedTheme,
        window_active: bool,
        head: HeadState,
    ) -> Result<Self, &'static str> {
        let l = &r.list;
        let homes = head.homes();
        let header_label = l.header_label(head.state());
        let item_label = l.item_label(WidgetState::NONE);
        if let Some(unmapped) = native_theme_gpui::label_font_unmapped(&header_label, homes.label)
            .or_else(|| {
                native_theme_gpui::label_font_unmapped(&item_label, "list.item_label(NONE)")
            })
        {
            return Err(unmapped.home());
        }
        let cell = l.row(table_query(WidgetState::NONE));
        let padding = sides_padding(native_theme_gpui::padding_of(&cell));
        let section_hover = native_theme_gpui::state_fill_of(
            &l.header(table_query(head.state() | WidgetState::HOVER)),
            homes.hover,
        )
        .map_err(|unmapped| unmapped.home())?;
        let hovered = l.highlight(table_query(WidgetState::HOVER));
        let grid = info::stated(l.grid_color);
        let mut frame = native_theme_gpui::geometry::list(r).map_err(|unstated| unstated.home())?;
        frame.padding = sides_padding(native_theme_gpui::padding_of(
            &l.container(WidgetState::NONE),
        ))
        .padding;
        Ok(Self {
            typography: &r.typography,
            frame,
            inner: list_inner_radius(r).unwrap_or_default(),
            padding,
            row_height: cell.min_size[1].map(px),
            grid_shown: l.grid_shown == Some(true),
            line_after_last: l.grid_line_after_last_column == Some(true),
            header_align: l.header_align,
            header_height: native_theme_gpui::geometry::list_header_height(r)
                .map_err(|unstated| unstated.home())?,
            header: (
                native_theme_gpui::fill_of(&l.header(table_query(head.state())), homes.fill)
                    .map_err(|unmapped| unmapped.home())?
                    .ok_or(homes.fill)?,
                native_theme_gpui::text_color_of(&header_label).ok_or(homes.colour)?,
            ),
            sections: SectionFills::of(
                section_hover,
                native_theme_gpui::state_fill_of(
                    &l.header(table_query(head.state() | WidgetState::PRESSED)),
                    homes.pressed,
                )
                .map_err(|unmapped| unmapped.home())?,
            ),
            grid,
            header_line: native_theme_gpui::fill_of(
                &l.header_separator(WidgetState::NONE),
                "list.header_separator(NONE).fill",
            )
            .map_err(|unmapped| unmapped.home())?
            .unwrap_or(grid),
            widths: TableLineWidths::of(r, head),
            item_text: native_theme_gpui::text_color_of(&item_label)
                .ok_or("list.item_label(NONE).color")?,
            hover_fill: native_theme_gpui::fill_of(&hovered, "list.highlight(HOVER).fill")
                .map_err(|unmapped| unmapped.home())?,
            hover_text: native_theme_gpui::state_text_color_of(&l.item_label(WidgetState::HOVER)),
            hover_edge: info::stroke_width_of(&hovered)
                .filter(|width| *width > 0.0)
                .and_then(|width| {
                    Some((
                        native_theme_gpui::state_stroke_color_of(&hovered)?,
                        px(width),
                    ))
                }),
            lights_cells: l.interaction == Some(native_theme::ListInteraction::QtItemView),
            selected: selection_pair(r, window_active)?,
            header_label,
            item_label,
        })
    }
}

/// The Basic page's table, `width` wide across its outer border, laid out
/// as the iced and egui showcases lay theirs out, a table none of the three
/// toolkits' own tables can style so (gpui-component's `TableRow` draws a
/// line of its own between rows, after the caller's style: table/table.rs,
/// `TableRow::render`), on the installed 0.8.0 theme ([`TableLook`]): two
/// columns, each half the width inside the frame; a header row reading
/// `head` over a row for each of `rows`, the table's parts asked for as a
/// `QTableView`'s, `ListVariant::Table` ([`table_query`]); every cell padded
/// as a table's cell states, and every row its `min_size[1]` tall where the
/// theme states it, else as tall as its cells, its padding and one line of
/// its font (`text_in`); each body row closed by a line in
/// `list.grid_color` where `list.grid_shown` is `Some(true)`;
/// the header `native_theme_gpui::geometry::list_header_height` tall where that gives a
/// height, else as a row is; the header in `list.header`'s fill and
/// `list.header_label`, at `SELECTED` where a row is selected, so that each
/// section holds a selected cell, as a `QTableView` draws it (K248), else
/// at rest ([`HeadState`]), its titles placed by `list.header_align`, at the
/// start where that is unstated, each of its two sections filled on its own
/// under the pointer and pressed where the theme states those fills
/// (`SectionFills`); the rows in `list.item_label(NONE)`, the row at
/// `selected` in `selection_pair`'s fill and text colour, which follow the
/// window's state, every other row, or where the theme states
/// `list.interaction` the cell of one under the pointer alone, filled and
/// lettered as [`TableLook`] says under the pointer and outlined in
/// `list.highlight(HOVER)`'s stroke; a line inside the header's bottom edge
/// and one down the first column's right edge through every row, and, where
/// `list.grid_line_after_last_column` is `Some(true)`, down the last
/// column's through the body rows (kde-more.md K256), each a
/// `widgets::Separator` recoloured at its width ([`TableLineWidths`]), so one
/// device pixel at least (M9-165), none at a width of 0, as each is where
/// `list.grid_shown` is `Some(false)` and the header states no line of its
/// own (gnome-black-box.md GN-49), laid over the cell's and a section's
/// fill: in `list.grid_color`, the header's in
/// `list.header_separator(NONE).fill` where the theme states it
/// (platform-facts §2.15: the last section has none of its own, and the
/// two half-width columns leave no space after it); the whole framed and
/// filled by `native_theme_gpui::geometry::list`, inset by
/// `list.container(NONE).padding`. The header, its two cells, their titles'
/// text boxes and every row report themselves. Without a 0.8.0 theme, or
/// where it leaves a home the look needs without a value gpui can take, the
/// Data page's declarative `Table`.
pub(crate) fn files_table(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    head: [(&'static str, &'static str); 2],
    rows: &[[&'static str; 2]],
    selected: TableSelection,
    width: Pixels,
) -> Stateful<Div> {
    let head_state = if selected.row < rows.len() {
        HeadState::Selected
    } else {
        HeadState::Rest
    };
    let looked = resolved(cx).map(|r| (r, TableLook::of(r, selected.window_active, head_state)));
    let (r, look) = match looked {
        Some((r, Ok(look))) => (r, look),
        unthemed => {
            let [(first, _), (second, _)] = head;
            let home = unthemed.and_then(|(_, look)| look.err());
            let more = TableMore::StandIn(home);
            return table(ui, cx, id, "Files", [first, second], rows, more);
        }
    };
    let own = Size::default().table_cell_padding();
    // A fill where a row meets the frame is rounded by the frame's inner
    // radius (`list_inner_radius`) on the corners it meets: the header's
    // top ones and the last row's bottom ones, as the egui and iced Basic
    // tables round theirs. GPUI Fast clips the frame's children to its curved
    // padding edge (gpui-fast 0.1.15 src/fast/rounded_clip.rs:68-104), so a
    // square fill would be cut at the curve; official GPUI clips them to its
    // rectangle (gpui-pre 0.3.12 src/window.rs:2453-2461, ContentMask), so a
    // square fill would show past the curve there.
    let inner = look.inner;
    // The column at each side of the table.
    let [at_left, at_right]: [usize; 2] = if LayoutDirection::global(cx).is_rtl() {
        [1, 0]
    } else {
        [0, 1]
    };
    let row =
        |spec: TableLine<'_>| {
            let (cell_id, sections) = (spec.cell_id, spec.sections);
            let cells = spec.cells.into_iter().zip(spec.listed).enumerate().map(
                |(ix, (content, listed))| {
                    div()
                        .id((cell_id, ix))
                        .relative()
                        .w(relative(0.5))
                        .h_full()
                        .flex_row_dir(cx)
                        .items_center()
                        .pt(own.top)
                        .pr(own.right)
                        .pb(own.bottom)
                        .pl(own.left)
                        .refine_style(&look.padding)
                        .map(|cell| match spec.align {
                            Some(native_theme::TitleAlign::Center) => cell.justify_center(),
                            Some(native_theme::TitleAlign::End) => cell.justify_flex_end(),
                            _ => cell,
                        })
                        .children(
                            text_in(look.typography, spec.font, spec.font_home, content).map(
                                |text| {
                                    let title = listed.and_then(elements::table_title_text);
                                    text.relative()
                                        .children(title.map(|title| elements::record(ui, title)))
                                        .debug_selector(move || format!("{id}-{cell_id}-{ix}-text"))
                                },
                            ),
                        )
                        .when(
                            (ix == 0 || spec.after_last) && spec.down_width > px(0.),
                            |cell| {
                                cell.child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .bottom_0()
                                        .inset_e(px(0.), cx)
                                        .flex()
                                        .child(
                                            widgets::Separator::vertical()
                                                .thickness(spec.down_width)
                                                .bg(spec.line),
                                        ),
                                )
                            },
                        )
                        .children(listed.map(|listed| elements::record(ui, listed)))
                        .when_some(spec.lit, |cell, lit| {
                            let round = lit.lower_corners;
                            let outline = lit.edge.map(|(edge, width)| {
                                hover_edge(cx, edge, width, TABLE_CELL_GROUP)
                                    .when(ix == at_left, |b| b.rounded_bl(round))
                                    .when(ix == at_right, |b| b.rounded_br(round))
                            });
                            cell.group(TABLE_CELL_GROUP)
                                .when(ix == at_left, |cell| cell.rounded_bl(round))
                                .when(ix == at_right, |cell| cell.rounded_br(round))
                                .hover(move |s| {
                                    let s = s.bg(lit.fill);
                                    match lit.text {
                                        Some(text) => s.text_color(text),
                                        None => s,
                                    }
                                })
                                .children(outline)
                                .debug_selector(move || format!("{id}-cell-{}-{ix}", lit.row))
                        })
                        // A header section is filled on its own, as Breeze
                        // fills one; where it meets the frame its fill is
                        // rounded as the header's is.
                        .when_some(sections, |cell, fills| {
                            cell.when(ix == at_left, |cell| cell.rounded_tl(inner))
                                .when(ix == at_right, |cell| cell.rounded_tr(inner))
                                .when_some(fills.hover, |cell, fill| {
                                    cell.hover(move |s| s.bg(fill))
                                })
                                .when_some(fills.active, |cell, fill| {
                                    cell.active(move |s| s.bg(fill))
                                })
                                .debug_selector(move || format!("{id}-header-{ix}"))
                        })
                },
            );
            h_row(cx)
                .relative()
                .w_full()
                .when_some(spec.height, |row, height| row.h(height))
                .text_color(spec.text)
                .when_some(spec.fill, |row, fill| row.bg(fill))
                .children(cells)
                .when(spec.closed && spec.along_width > px(0.), |row| {
                    row.child(
                        div().absolute().left_0().right_0().bottom_0().child(
                            widgets::Separator::horizontal()
                                .thickness(spec.along_width)
                                .bg(spec.line),
                        ),
                    )
                })
        };
    let [first, second] = head;
    let header_info =
        info::data::native_table_header(r, &format!("{}, {}", first.0, second.0), head_state);
    let header_info = if look.header_height.is_some() {
        header_info.geometry("list_header_height")
    } else {
        header_info
    };
    let header = row(TableLine {
        cells: [first.0, second.0],
        listed: [Some(first.1), Some(second.1)],
        cell_id: "table-head",
        font: &look.header_label,
        font_home: head_state.homes().label,
        text: look.header.1,
        fill: Some(look.header.0),
        line: look.header_line,
        down_width: px(look.widths.section.0),
        along_width: px(look.widths.header.0),
        closed: true,
        height: look.header_height.or(look.row_height),
        sections: Some(look.sections),
        align: look.header_align,
        after_last: false,
        lit: None,
    })
    .rounded_tl(inner)
    .rounded_tr(inner)
    .info(ui, SharedString::from(format!("{id}-header")), header_info)
    .debug_selector(move || format!("{id}-header"))
    .w_full();
    let last = rows.len().checked_sub(1);
    // An unselected row's outline under the pointer, a box over the row or
    // the cell under the pointer (`hover_edge`): square but on the last
    // row's bottom corners, which meet the frame.
    let edge = look.hover_edge;
    // Under the pointer, a row that is not the selected one takes the
    // list's hover fill and text colour (`TableLook`).
    let hover = look.hover_fill.unwrap_or(cx.theme().list_hover);
    let hover_text = look.hover_text;
    let body = rows.iter().enumerate().map(|(ix, cells)| {
        let is_selected = ix == selected.row;
        let lights_row = !is_selected && !look.lights_cells;
        let (fill, text) = if is_selected {
            (Some(look.selected.0), look.selected.1)
        } else {
            (None, look.item_text)
        };
        row(TableLine {
            cells: *cells,
            listed: [None, None],
            cell_id: "table-cell",
            font: &look.item_label,
            font_home: "list.item_label(NONE)",
            text,
            fill,
            line: look.grid,
            down_width: px(look.widths.grid.0),
            along_width: px(look.widths.grid.0),
            closed: look.grid_shown,
            height: look.row_height,
            sections: None,
            align: None,
            after_last: look.line_after_last,
            lit: (look.lights_cells && !is_selected).then_some(LitCell {
                row: ix,
                fill: hover,
                text: hover_text,
                edge,
                lower_corners: if Some(ix) == last { inner } else { px(0.) },
            }),
        })
        .id(("table-row", ix))
        .when(Some(ix) == last, |row| {
            row.rounded_bl(inner).rounded_br(inner)
        })
        .when(lights_row, |row| {
            row.hover(move |s| {
                let s = s.bg(hover);
                match hover_text {
                    Some(text) => s.text_color(text),
                    None => s,
                }
            })
        })
        .when_some(edge.filter(|_| lights_row), |row, (edge, width)| {
            row.group(TABLE_ROW_GROUP).child(
                hover_edge(cx, edge, width, TABLE_ROW_GROUP)
                    .when(Some(ix) == last, |b| b.rounded_bl(inner).rounded_br(inner)),
            )
        })
        .info(
            ui,
            SharedString::from(format!("{id}-row-{ix}")),
            info::data::native_table_row(r, cx.theme(), is_selected, &cells.join(", ")),
        )
        .debug_selector(move || format!("{id}-row-{ix}"))
        .w_full()
    });
    v_flex()
        .w(width)
        .refine_style(&look.frame)
        .overflow_hidden()
        .child(header)
        .children(body)
        .info(
            ui,
            id,
            info::data::native_table_frame(r, rows.len()).geometry("list"),
        )
        .self_start_dir(cx)
        .debug_selector(move || id.into())
}
