# native-theme-egui

Native desktop theming for [egui](https://github.com/emilk/egui) powered by
[`native-theme`](https://crates.io/crates/native-theme) — reads the live OS
theme or applies any bundled preset and palette in a few lines of code.

![egui theme switching](docs/assets/theme-switching.gif "Theme switching")

[What it does](#what-it-does) · [Compatibility](#compatibility) · [Quick start](#quick-start) · [Core concepts](#core-concepts) · [Fonts & icons](#fonts--icons) · [Features](#features) · [Common recipes](#common-recipes) · [Limits](#limits) · [Showcase & gallery](#showcase)

## What it does

A `ThemeAtlas` compiles a `native_theme::ResolvedTheme` (light & dark, active &
inactive) into egui's own types once per theme change and plugs into egui's
native extension points:

1. **Base style (`ThemeAtlas::install`).** Installs light and dark
   `egui::Style`s via `Context::set_style_of` (colours, strokes, corner radii,
   spacing, text styles, scrollbars, shadows, reduced motion) plus a plugin
   that paints the theme's focus ring round the focused widget (after a key
   press only, where `focus_ring.trigger` says so) and, on Linux, where the
   platform integration reports no colour scheme, tells egui the OS one the
   atlas carries (`Builder::os_mode`). A widget whose ring is not a rounded
   rectangle round its own rect tells the plugin its outline with
   `register_focus_shape`.
2. **Role styles (`NativeThemeUiExt`).** Because egui's global `Style` shares
   one set of `WidgetVisuals` across all widget types, per-widget tokens (input
   borders, checked checkbox fills, menu items, button fonts, list grids) are
   precompiled per `(Role, RoleVariant)` and applied via
   `ui.native_scope(role, variant, |ui| ...)` or `ui.native_set_style(...)`, and
   via `role_modifier` / `menu_bar_modifier` for popups and menus.
3. **Surface frames (`ui.native_frame(surface)`).** Prebuilt `egui::Frame`s for
   windows, title bars, dialogs, popovers, tooltips, cards, and panels.

Key base-style mappings (see the full manifest in [`mapping.toml`](mapping.toml)
or the API reference on docs.rs):

| From `native-theme` | Into `egui::Style` |
|---|---|
| `colors.window.background` | `visuals.panel_fill` |
| `menu.panel(NONE).fill` | `visuals.window_fill`, which every egui `Window`, `Modal`, menu, popup, tooltip and `ComboBox` list fills from; give a window `Window::frame(ui.native_frame(Surface::Window))` for the window colour, a tooltip `native_tooltip` or `on_native_hover_text`, and a drop-down the `ComboBox` of `native-theme-egui-widgets` |
| `colors.window.foreground`, `.foreground_muted` | `visuals.widgets.*.fg_stroke`, `visuals.weak_text_color` |
| `button.body` (rest, hover, pressed) | `visuals.widgets.{inactive,hovered,active,open}`, `spacing.button_padding`, `spacing.interact_size.y` |
| `colors.{selection,link,warning,error}` | `visuals.{selection,hyperlink_color,warn_fg_color,error_fg_color}` |
| `typography.body.line_height` where stated (a line box in logical pixels, as kde-breeze states Qt's text line), else `typography.line_height_multiplier` times the body's size | `spacing.extra_text_line_spacing`, less epaint's row of the body's face: egui has one spacing for every text in a scope, so every line is the body's but a field's, which `input.text(NONE).line_height` sets where stated (kde-breeze's font height, as Qt lays a line edit's text), and epaint puts each row on whole physical pixels, so the line is exact at one pixel per point |
| `tab.label(NONE).line_height` with the padding above and below it in `tab.tab(NONE)` (kde-breeze: Breeze's tab, max(30, F + 8) high, F the font height) | the `Role::Tab` scope's `spacing.interact_size.y`, the line and that padding, each side counted from the inner edge of the selected tab's line there (`tab.tab(SELECTED).stroke`, whose room every tab keeps: S §2; kde-breeze's padding 7 inside its line 1 puts the label 8 from the sides), at least `tab.tab(NONE).min_size[1]`, and its `spacing.button_padding.y`, half a point less than the stated padding, floored, so that egui's whole-point margin and a text row on whole device pixels never make a tab taller; egui centres the label in it in a row of tabs (`ui.horizontal`) |
| `window.frame(normal)` corners and shadow | `visuals.{window_corner_radius,window_shadow}` |
| `colors.window.border` at `layout.border_width`, `layout.corner_radius_lg` | `visuals.{window_stroke,menu_corner_radius}` |
| `menu.panel(NONE)` shadow (else `popover.panel`'s), where `layout.shadow_enabled` | `visuals.popup_shadow` |
| `input.field`, `colors.caret`, `caret.{width,blink_*,fade_ms}` | `visuals.text_edit_bg_color`, `visuals.text_cursor`; where the theme states a fade or a time-out of the blink, the install plugin draws the blink of the focused text field |
| `typography.rendering.hinting` | `visuals.text_options.font_hinting` (off for `None`; the others are egui's one way of it, see [Limits](#limits)) |
| `typography.rendering.coverage` | `visuals.text_options.color_transfer_function`: how heavy text looks; straight where the theme lays a glyph's coverage as it is, a power of the coverage where it corrects it as DirectWrite does (see [Limits](#limits)) |
| `typography.composition_underline` | both strokes of `visuals.ime_composition` |
| `scrollbar.{track,thumb}` | `spacing.scroll`, thumb fills; the rest by `ui.native_scroll`, see [Scroll bars](#scroll-bars) |
| `layout.{overscroll,scroll_edge_fade}` | `spacing.scroll.kinetic.rubber_band`, `spacing.scroll.fade.strength` (0 where the theme fades no edge) |
| `layout.widget_gap`, slider/checkbox/combo metrics | `spacing.{item_spacing,slider_rail_height,icon_width,icon_spacing,combo_width}` |
| `timings.tooltip_show_ms`, `.tooltip_reshow_ms`, `tooltip.panel` | `interaction.{tooltip_delay,tooltip_grace_time}`, `spacing.tooltip_width` |
| `timings.drag_threshold_px` | `InputOptions::max_click_dist`, set by the install plugin inside each pass and the application's put back at its end: a press that moves farther is a drag and no click, for every egui widget, as KDE's `StartDragDist` for Qt's views (K544), farther as the move across plus the move down (K565, K566: in a pass where a move goes past it so the plugin sets the distance over √2, which egui's straight line then exceeds); egui also counts a double click within it, as a straight line; a negative or not finite distance is reported and the application's stays |
| `typography` (body, monospace, caption, headline) | `text_styles` (`Body`, `Monospace`, `Small`, `Heading`) |
| `context.motion` (reduced motion) | `animation_time`, `scroll_animation`, `spacing.scroll.kinetic` (no coasting, no springing back) |

### Companion crates & dependencies

- `native-theme-egui` re-exports both `egui` and `native_theme`, so you don't
  need separate dependencies that might drift in version.
- For widgets egui lacks or cannot style through `Style` alone (switch,
  segmented control, themed slider, spinner, links, combo box, radio button,
  progress bar, expander), add
  [`native-theme-egui-widgets`](../native-theme-egui-widgets/README.md) beside
  this crate.

## Compatibility

**Required** — the floors stated in `Cargo.toml`:

| Crate | Required |
|---|---|
| `egui` | 0.38.0 |
| `skrifa` | 0.49.0 |
| `eframe` (dev-dependency: the showcase) | 0.38.0 |
| `egui_extras` (dev-dependency: the showcase) | 0.38.0 |
| `egui_kittest` (dev-dependency: the showcase's tests) | 0.38.0 |
| `rust-version` | 1.95 |

`egui = "0.38.0"` accepts 0.38 patch updates (`>=0.38.0, <0.39.0`). Because
Cargo cannot unify two semver-incompatible `egui` versions, each minor of
`egui` corresponds to a breaking release line of `native-theme-egui`.

**Verified** — the versions `scripts/update_compatibility.sh run` last resolved
and ran this connector's tests (in all three feature configurations), clippy
and docs against; the script writes the line:

<!-- compat:begin -->
Verified against ecolor 0.38.1, eframe 0.38.1, egui 0.38.1, egui-wgpu 0.38.1, egui-winit 0.38.1, egui_extras 0.38.1, egui_kittest 0.38.1, emath 0.38.1, epaint 0.38.1, epaint_default_fonts 0.38.1 and kittest 0.5.0 on 2026-12-31.
<!-- compat:end -->

## Quick start

```toml
[dependencies]
eframe = "0.38.0"
native-theme-egui = { version = "0.8", features = ["native"] }
raw-window-handle = "0.6"
```

Install the OS theme once when `eframe` gives you `egui::Context`. The atlas
holds a theme for each of egui's two schemes, each resolved for an active and
an inactive window; where the OS theme cannot be read (no reader feature, a
reader that fails), `Theme::from_system_or_default` gives the platform's
preset:

```rust,no_run
use native_theme_egui::egui;
use native_theme_egui::native_theme::{DisplayBackend, Scheme, Theme};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

struct MyApp;

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.label("Hello");
    }

    // See "Window background" below.
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.panel_fill.to_normalized_gamma_f32()
    }
}

// See "The window's display backend" below.
fn display_backend(window: &impl HasWindowHandle) -> Option<DisplayBackend> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_) => Some(DisplayBackend::X11),
        RawWindowHandle::Wayland(_) => Some(DisplayBackend::Wayland),
        _ => None,
    }
}

fn install(
    ctx: &egui::Context,
    backend: Option<DisplayBackend>,
) -> Result<(), Box<dyn std::error::Error>> {
    let theme = Theme::from_system_or_default();
    let mut os = theme.context().clone().with_display_scale(ctx.pixels_per_point());
    if let Some(backend) = backend {
        os = os.with_display_backend(backend);
    }
    let [light, light_inactive, dark, dark_inactive] = [
        os.clone().with_scheme(Scheme::Light),
        os.clone().with_scheme(Scheme::Light).with_window_active(false),
        os.clone().with_scheme(Scheme::Dark),
        os.clone().with_scheme(Scheme::Dark).with_window_active(false),
    ]
    .map(|context| Box::new(theme.resolve(&context)));
    native_theme_egui::to_theme(&light, &light_inactive, &dark, &dark_inactive)?.install(ctx);
    ctx.set_theme(if os.scheme == Scheme::Dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });
    Ok(())
}

fn main() -> eframe::Result {
    eframe::run_native(
        "my-app",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            if let Err(error) = install(&cc.egui_ctx, display_backend(cc)) {
                eprintln!("the theme was not installed: {error}");
            }
            Ok(Box::new(MyApp))
        }),
    )
}
```

The themes are boxed for the stack's sake. A resolved theme is 32 kB: with the
four on the stack the recipe needs 1117 KiB of it in an unoptimised build, more
than the 1 MiB of a Windows program's main thread; with the four boxed, 566 KiB
(measured on Linux x86_64 under kde-breeze).

The atlas `to_theme` builds carries no OS colour mode, so the recipe pins the
scheme the OS was in when it was read. To have egui follow the OS with
`egui::ThemePreference::System`, build the atlas with `ThemeAtlas::builder`
and give it the OS's mode with `Builder::os_mode`: the plugin feeds it to egui
where the integration reports no scheme (Linux). The builder also takes a font
plan (`Builder::fonts`) and a `Builder::style_patch` applied after the mapping.

### The window's scale

`ThemeContext::with_display_scale` tells a theme the scale it is drawn at,
physical pixels per egui point: `Context::pixels_per_point`, which eframe knows
before it makes the application. kde-breeze reads it: where the system's font
hinting is medium or full, Qt takes a font's ascent and descent in whole pixels
at the scale 1 and at no other, so its lines are some a pixel lower or higher
there. Without the scale the theme has the lines of the other scales. A theme
whose hinting was not read (the bundled kde-breeze reads no system's) has its
mnemonic lines laid as under slight hinting, the one the measuring KDE session
read (kde-more.md K783), and the atlas reports it as `Note::Unread`, as
`widgets::mnemonic_line_unmapped` names it for a theme of the application's. The
connector resolves no theme of an application's, so the application resolves
and installs its themes again when the scale changes, as when the window moves
to another display:

```rust,no_run
use native_theme_egui::egui;

struct MyApp {
    display_scale: f32,
}

impl MyApp {
    /// Called each pass, with a closure that runs the Quick start's
    /// `install(ctx, display_backend(frame))`.
    fn follow_scale(&mut self, ctx: &egui::Context, install: impl Fn(&egui::Context)) {
        let scale = ctx.pixels_per_point();
        if self.display_scale != scale {
            self.display_scale = scale;
            install(ctx);
        }
    }
}
```

### The window's display backend

On Linux a window stands on an X server or on a Wayland compositor, and
`ThemeContext::with_display_backend` tells a theme which. X11's font size holds
the desktop's text scale already, and the window takes its scale from that
size, so a theme on X11 must not apply the text scale again. Without the call
the session's type decides, and that is wrong for a program that runs through
Xwayland in a GNOME Wayland session: its text is scaled twice. eframe has made
the window before it makes the application, so the Quick start reads the
window's handle from the `CreationContext`, and no frame is drawn without the
backend; `eframe::Frame` gives the same handle later. On macOS and Windows
there is no backend to tell.

### Bundled preset + palette

A palette locks both schemes to its own (`catppuccin-mocha` is dark), so both
scheme slots resolve dark and the recipe pins the scheme:

```rust,no_run
use native_theme_egui::egui::{self, ThemePreference};
use native_theme_egui::native_theme::{Palette, Preset, Theme, ThemeContext};

fn install_preset(ctx: &egui::Context) -> Result<(), Box<dyn std::error::Error>> {
    let palette = Palette::from_name("catppuccin-mocha").ok_or("not a bundled palette")?;
    let theme = Theme::preset(Preset::Material3).with_palette(palette);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|context| Box::new(theme.resolve(&context)));
    native_theme_egui::to_theme(&light, &light_inactive, &dark, &dark_inactive)?
        .install(ctx);
    ctx.set_theme(ThemePreference::Dark);
    Ok(())
}
```

### A window in the background

A window without the keyboard focus (`RawInput::focused`) is drawn in the
themes for an inactive window: before egui builds a pass's root `Ui`, the
plugin sets the base styles of that pair, and puts the outer window's back
after a nested immediate viewport's pass; `native_scope`, `native_set_style`,
`native_frame`, `role_modifier(ui, ..)`, `menu_bar_modifier(ui)` and the
widgets crate follow the same window, and `ThemeAtlas::resolved(ctx)` gives
its theme. `ThemeAtlas::resolved_for`, `role_modifier`, `menu_bar_modifier`
and `surface_frame`, which take an `egui::Theme`, keep meaning the active
window. Only the atlas's own style is replaced: a style the application set or
changed through `Context::set_style_of` or `style_mut_of` stays in both states.
What the application wants in every state belongs in `Builder::style_patch`,
which runs on all four styles. The focus ring keeps the active window's look,
as no widget of a window without the focus has it.

### Window background

eframe paints `App::clear_color` behind every panel, and its default is a
translucent near-black. A panel fill the theme states translucent or
transparent (`windows-11`'s sidebar) lies over that colour, so return the base
style's `panel_fill`, the theme's `colors.window.background`, from
`clear_color`, as the Quick start's `MyApp` does.

### A long press

Where the theme states `timings.long_press_clicks` (kde-breeze), a mouse press
clicks at its release however long it was held, and the widget stays pressed,
as a Qt button does (K759). egui ends a click after
`InputOptions::max_click_duration` (0.8 s); while such an atlas is installed,
the connector sets that limit aside for every pass in which no finger touches the
window and puts it back at the pass's end. A touch keeps it: held still that
long it is egui's long touch (a context menu), not a click. A mouse press
already held when a finger touches stays a click; where the integration makes a
press of the touch, as egui-winit does, the press is then the finger's. To keep
the limit for the mouse too, build the atlas with `keep_click_limit()`.

### Three passes a frame

A view's key shows the row it reaches in the key's own frame, as KDE's views
do, which takes egui up to three passes: the key's, one laid at the new scroll,
and for a row taller than the view one at the offset that shows its top. The
first `install` into a `Context` of an atlas whose theme states Qt's item view
(`list.interaction` `qt_item_view`, kde-breeze) raises `Options::max_passes`
(egui's own 2) to three where it is lower and keeps a higher one; an atlas
whose theme states none leaves it. The cost: a frame in which a
pass asks to run again (`Context::request_discard`) runs up to three passes in
place of two; a frame that asks for none still runs one. To keep a value of
your own, set it after that first `install`
(`ctx.options_mut(|o| o.max_passes = …)`): no later `install`, of the same
atlas or another, and no `ThemeAtlas::clear` touches it again; a row the key
reaches is then shown a frame later where the passes run out.

## Core concepts

- **`Role` & `RoleVariant`** — precompiled `Arc<egui::Style>`s per widget kind
  (`Button`, `Input`, `Menu`, `Checkbox`, `List`, `Toolbar`, `Sidebar`, …) and
  state (`Normal`, `Selected`, `Disabled`, `SelectedDisabled`).
- **`Surface`** — precompiled `egui::Frame`s (`Window`, `Dialog`, `Card`,
  `GroupBox`, `Popover`, `Tooltip`, `Panel(PanelSide)`, …) via
  `ui.native_frame(surface)`. `Panel(Top)` is the tool bar's and
  `Panel(Bottom)` the status bar's; a tool bar at the window's foot takes
  `ToolbarAtFoot`, which shows the window's colour where the bar paints no
  fill. A group box with its title where the theme lays
  it is the `group_box` of
  [`native-theme-egui-widgets`](../native-theme-egui-widgets/README.md).
- **`Area`-based containers** (`Window`, `Modal`, `Popup`, menus, `ComboBox`)
  read from `Context`'s style rather than an outer `Ui` scope: pass
  `role_modifier(ui, role, variant)` / `menu_bar_modifier(ui)` to popups and
  menus (a menu bar's title takes the menu rows' look where the theme states no
  look of a title; where it states some, as kde-breeze does, what it leaves
  unstated is egui's own; a title's colour left unstated at rest or disabled is
  named by `widgets::menu_bar_title_unmapped` and reported by the atlas as
  `Note::Unread`), and give a `Window` or `Modal` its frame from `ui.native_frame` and
  make `ui.native_set_style(role, variant)` the first statement inside its
  closure. `ui.native_entrance()` beside it brings a `Window` in as the theme's
  dialogs come in; a dialog that also leaves by the theme, with its header,
  footer and buttons, is the `Dialog` of
  [`native-theme-egui-widgets`](../native-theme-egui-widgets/README.md).
  A popover of your own with an arrow grows out of it where the theme states
  `popover.entrance_scale`: give its role by `register_popup` or its style, and
  call `grow_popup_from(ctx, layer, tip)` each pass after you drew it, as
  `popover::show` of `native-theme-egui-widgets` does.
  A menu and a drop-down's list unroll from the edge they opened at where the
  theme states `menu.unroll`, `menu.submenu_unroll` or `combo_box.list_unroll`
  (Windows), and the list rolls up by `combo_box.list_exit_unroll`: their shapes
  are cut, a press finds their rows at rest from the first frame on.
  A menu, a drop-down's list, a popover and a tooltip appear along their part's
  stated `transition`, at once where it is 0 ms or stated as none; the ones a
  theme says nothing of keep egui's own fade (*Limits*).
- **Tooltips** — `native_tooltip(&response)` is egui's `Tooltip` in the
  theme's `Surface::Tooltip` frame and `Role::Tooltip` style, shown and hidden
  at the theme's `timings.tooltip_*` times: the next tooltip within
  `tooltip_reshow_ms` of the last one's showing, or of its closing where
  `tooltip_reshow_from` is `closed`, after its short delay, closing after `tooltip_hide_ms`,
  lingering `tooltip_linger_ms` after the pointer leaves, and closing at once
  as `tooltip.dismissal` says: `q_tool_tip` (kde-breeze, K98) on a click, the
  wheel, and a change of focus or of the active window, where a key, Shift
  alone too, cancels a tooltip that still waits, until the pointer moves
  (K1284), and leaves an open one; `gtk_tooltip` (adwaita, GN-92.19 to
  GN-92.21) on a click, a key or the wheel, the pointer's next movement on the
  widget starting its wait anew; `win_ui_tool_tip` (windows-11, W-125, W-126)
  on the primary button's press, Ctrl alone at its release, the widget's
  losing the focus and its moving, until the pointer has left it, the tooltip
  of its container coming at the pointer's next movement but after Ctrl (a
  container is a `Ui`'s response: egui knows no other); stated none,
  on a click or the wheel. After a click egui itself shows no tooltip before
  the pointer has moved a tenth of a second or more later.
  `response.on_native_hover_text(text)`
  (`NativeThemeResponseExt`) shows a label in it, kept longer for a long text
  by `tooltip_hide_per_char`. A time the theme leaves unstated is egui's own.
- **Menus** — a menu given `role_modifier(ui, Role::Menu, ..)` takes the
  theme's frame (`menu.panel`, else `popover.panel`). Its rows in each state's
  look, with the theme's paddings, check column, submenu arrow, delay and place,
  an open menu-bar title and the separator's line, are the `menu` module of
  [`native-theme-egui-widgets`](../native-theme-egui-widgets/README.md):
  `Item`, `SubMenu`, `BarTitle`, `separator` and `section`. A drop-down's list
  with KDE's one current row is that crate's `ComboBox` and `combo_box::row`.
- **What neither egui nor this crate draws** — an inline `message`, a `tag`, a
  `badge` and a `breadcrumb`. The theme states them; an application's own reads
  them with the public readers: a part's `fill_of`, `stroke_color_of`,
  `stroke_width_of`, `radius_of` and `padding_of`, a text style's
  `text_color_of`. The showcase's error banner is such a `message`, its icon
  the role `IconRole::for_message` gives its status kind, and on it the picture
  `icons::message_symbol_name` names where the icon set has one.
- **`Mapped<T>` & `Note`** — a value the theme may leave unstated, or state in
  a form egui cannot take, is returned as `Mapped<T>`: `Ok(value)`, or
  `Err(Unmapped)` naming its theme path (`Unmapped::home`). Unstated
  properties keep egui's defaults; each value the atlas draws otherwise than
  stated is reported as a `Note` in `ThemeAtlas::notes()`.
- **Without an atlas** every helper degrades to plain egui and never panics;
  `role_modifier(ui, ..)` returns `None` then, and the popup or menu keeps
  egui's own style.

### Scroll bars

`ui.native_scroll(area, focused, |ui| ...)` shows an `egui::ScrollArea` with the
theme's scroll bars: the groove with its line beside the content, painted in the
middle of its own width where the theme states a narrower one
(`scrollbar.track_painted_width`), and the handle
in the fill and the line of its state, fading as the theme states. `focused`
says whether the view in the area has the focus, as KDE's handle of such a view
is another; only the application knows what its view is. A press on a bar gives
a KDE view the focus, which the application asks for:

```rust,no_run
use native_theme_egui::egui;
use native_theme_egui::{NativeThemeUiExt, scroll_bar_focuses_view};

fn log(ui: &mut egui::Ui, text: &mut String) {
    let id = egui::Id::unique("log");
    let focused = ui.memory(|m| m.has_focus(id));
    let area = egui::ScrollArea::vertical().max_height(200.0);
    let out = ui.native_scroll(area, focused, |ui| {
        ui.add(egui::TextEdit::multiline(text).id(id));
    });
    scroll_bar_focuses_view(ui, out.id, id);
}
```

A view inside another takes the wheel alone until it is at its end, and then the
outer one, where the theme says so (`layout.scroll_chaining`): a notch that
still moves the inner one is used up there. A widget that shows its
`ScrollArea` itself, as `egui_extras`' table does, takes `ScrollBars::begin(ui)`
before it and `.paint(ui, view, focused)` after it, in the same `Ui`, whose
`spacing.scroll` is another in between; a popup egui lays such an area in
itself, as its `ComboBox` does, takes `ScrollBars::popup_style`. There
egui runs the handle along the whole view, and a handle dragged from the one
end to the other leaves the pointer by as much as the groove's margin and
padding at both ends are together, 6 points under macos-tahoe.

The handle stands as far from the view's edge as its margin on that side states
in the bar's state (windows-11's 3, adwaita's 4 at rest and 8 under the
pointer): the right one of a vertical bar, the left one from right to left,
where egui still keeps the bar at the right, and the bottom one of a horizontal
bar. Where the theme states none it is in the middle of the bar, or of what the
groove's lines leave of it (kde-breeze's). The painted groove ends as far inside
the ends of the view as `scrollbar.track`'s margin there states (macos-tahoe's
3), and the handle runs from its one end to the other, or as far inside them as
the track's padding there states. The handle's own margin at its two ends is
room it is not drawn in: its length, the view's share of what it runs in and
`scrollbar.min_thumb_length` at least, has that in it, and a press there takes
the handle. `native_scroll` has egui run the handle in the same range
(`ScrollArea::scroll_bar_rect`), so it stays under the pointer that holds it; an
area that has a rectangle of its own there keeps that, where it has had it since
it was first shown. In a view so short that the handle has no way to go a press
or a drag on it leaves the offset where it is.

The shadow layers the handle states in its state lie round it: the line of one
point outside macOS 15's and adwaita's.

A bar laid over the content (`scrollbar.overlay_mode`) is hidden until the view
scrolls, or also until the pointer moves in it, as `scrollbar.reveal` says, and
hides `timings.scrollbar_auto_hide_ms` after the last such event, but not under
the pointer; it comes by `scrollbar.reveal_transition` and goes by
`scrollbar.hide_transition`, at once where the theme states none or the user
asked for less motion; it goes as stated under `MotionPreference::Reduced` too
where the theme still states a time then, as Windows' does. Where the theme does not state both the event and the
time, egui shows it while the pointer is over the view. Hidden, it still takes a press, as egui's does. Bar
and handle are as wide as the theme states at rest and under the pointer
(adwaita's 11 with a handle of 3, and 24 with one of 8). They widen over the
handle's transition, or egui's own time where the theme states none. The groove has its state's fill, adwaita's
trough and windows-11's bar under the pointer, which comes by the groove's own
transition, or as the bar widens where the theme states none. All of the bar
as it is drawn takes the press: one in line with the handle holds the handle
where it is, one elsewhere on the groove brings the handle's middle there, and
what lies under the rest of the widened bar keeps its own.

A `ScrollArea` shown without either keeps egui's bar in the theme's sizes and
fills: the groove painted over its whole width, in a bar laid over the content
as wide as the handle and with it, and the handle of a view without
the focus, without its line, fading in over the theme's time and out at once.

### Per-widget geometry & free accessors

```rust,no_run
use native_theme_egui::egui;
use native_theme_egui::native_theme::ResolvedTheme;
use native_theme_egui::{NativeThemeUiExt, Role, RoleVariant, Surface};

fn form(ui: &mut egui::Ui, t: &ResolvedTheme, name: &mut String) {
    ui.native_frame(Surface::Card).show(ui, |ui| {
        let id = egui::Id::unique("name");
        ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
            let field = egui::TextEdit::singleline(name).id(id);
            let field = match native_theme_egui::input_frame(ui, id, t) {
                Ok(frame) => field.frame(frame),
                Err(_) => field,
            };
            ui.add(field);
        });
        ui.native_scope(Role::Button, RoleVariant::Normal, |ui| {
            let _ = ui.button("Save");
        });
    });
}
```

Free functions at the crate root expose tokens that don't fit in `egui::Style`:
`input_frame` / `input_margin` / `text_area_frame` / `text_area_margin` /
`text_area_line`,
`expander_icon`, `text_role_font` / `text_role_line_height` /
`text_role_weight`, `window_title_bar_font` / `window_title_bar_text_color`,
`window_title` (the title of an egui `Window` where `window.title_align` says),
`highlight_matches` (a search's matches on `colors.find_highlight`, in a label or a
`TextEdit`'s layouter),
`dialog_button_order`, `list_header_height` / `list_header_font` /
`list_header_hover_background` / `list_header_active_background`,
`default_button`, `flat_button`, `drop_zone`, `mixed_checkbox`,
`mixed_checkbox_state`,
`toolbar_button_checked`,
`icon_size`, `tooltip_show_delay`, `selection_inactive_*`, `info_*`,
`warning_text_color`, `disabled_text_color`, `disabled_label`, and part converters (`fill_of`,
`stroke_color_of`, `stroke_width_of`, `radius_of`, `padding_of`, …, `None`
where the theme states none). Text sizes are already scaled by
`ThemeContext::text_scale`. `expander_icon` paints egui's own triangle in the
theme's colour at the header's state and in its size; a stock
`CollapsingHeader` takes the theme's arrow (`marks.arrow`) through
`CollapsingHeader::icon` and `native-theme-egui-widgets`' `marks::shape`.

A stroke on some sides only, which no one `egui::Stroke` holds, is read side
by side with `edge_strokes_of` and drawn with `paint_edges`, a line per side
the theme states one on, over a box the application frames itself. A text
field's line on some sides only is such a stroke: `input_frame` and
`text_area_frame` then give a frame with no stroke, its margin holding each
side's line, and the
application paints the lines of the field's state over it. Where only the
focused field's line is such (windows-11's), the frame has no stroke while the
field has the focus. Each of the two also fills the field as the theme does in
its state (windows-11's focused field is white), where egui's own `TextEdit`
has one fill for every state. A `Role::Input`
scope lays text at the single-line field's line (`input.text(NONE).line_height`,
kde-breeze's font height, as Qt lays a line edit's text); call
`text_area_line(ui, theme)` in a text area's scope, before its
`TextEdit::multiline`, so that its lines are `text_area.text(NONE).line_height`
apart, the text line Qt lays a plain text edit's blocks at (where the theme
states none, the font's size times `typography.line_height_multiplier`). A
line lies inside its box whatever its `StrokeAlign`, which says where the fill
ends under it: `fill_insets_of` gives how far in, side by side, for a box the
application fills itself. A side panel's
width is the application's in egui (`Panel::default_size`): `sidebar_panel`
gives it the theme's where it states one, which may be a part of the window's
and then follows the window:

```rust,no_run
use native_theme_egui::egui;
use native_theme_egui::native_theme::{ResolvedTheme, WidgetState};
use native_theme_egui::{NativeThemeUiExt, Role, RoleVariant};

fn sidebar(ui: &mut egui::Ui, t: &ResolvedTheme, filter: &mut String) {
    let panel = egui::Panel::left("sidebar").resizable(true);
    let width = t.sidebar.width;
    let panel = native_theme_egui::sidebar_panel(ui, panel, ("sidebar", 0.0), width);
    panel.show(ui, |ui| {
        ui.take_available_width();
        let id = egui::Id::unique("filter");
        ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
            let field = egui::TextEdit::singleline(filter).id(id);
            let response = match native_theme_egui::input_frame(ui, id, t) {
                Ok(frame) => ui.add(field.frame(frame)),
                Err(_) => ui.add(field),
            };
            let state = if response.has_focus() {
                WidgetState::FOCUSED
            } else {
                WidgetState::NONE
            };
            let line = t.input.field(state);
            // a line on some sides only: input_frame strokes none of them
            if native_theme_egui::stroke_width_of(&line).is_none() {
                native_theme_egui::paint_edges(ui.painter(), response.rect, &line);
            }
        });
    });
}
```

A side bar's rows, a list of pages each in `sidebar.item`'s look of its state
and one Tab stop for the keys, are `native-theme-egui-widgets`'
`sidebar::Sidebar`, shown inside such a panel framed by
`Surface::Panel(PanelSide::Left)`; the panel draws the side bar's fill and
line, the rows draw none of them.

A button in `Role::Toolbar` is a flat tool button: make it flat with
`Button::frame_when_inactive(false)`, or in a scope whose resting fill and
border colour are transparent; both keep its size.

## Fonts & icons

- **Fonts (`system-fonts`, default on):** `to_theme` installs the theme's
  system typefaces at the head of egui's `Proportional` and `Monospace`
  families, preserving `FontDefinitions::default()` as fallback; without the
  feature it leaves the `Context`'s fonts alone. Every other text a widget
  draws in another family, weight or slant than the light theme's body (a
  menu's heading in bold, a dark theme's own body family, a window's title)
  is drawn in that face, in a `FontFamily::Name` the atlas makes and a font
  provider of the crate serves (`ThemeAtlas::font_family`; the atlas's
  `window_title_bar_font`, `list_header_font`, `text_role_font` and
  `role_font_is_italic` answer with it). egui logs once per font reload, for
  each such name, that `FontDefinitions` binds no font to it; the provider
  does. An application that replaces egui's font providers
  (`Context::set_font_providers`) drops this one, and those texts are drawn
  as boxes. An application with fonts of its own passes them as the plan's
  base (`FontPlan::with_base`) on the builder `to_theme` is the shortcut of:

```rust,no_run
use native_theme_egui::egui;
use native_theme_egui::native_theme::ResolvedTheme;
use native_theme_egui::{ThemeAtlas, Unmapped, font_plan_from_system_for};

fn atlas(
    [light, light_inactive, dark, dark_inactive]: [&ResolvedTheme; 4],
    defs: egui::FontDefinitions,
) -> Result<ThemeAtlas, Unmapped> {
    ThemeAtlas::builder(light, light_inactive, dark, dark_inactive)
        .fonts(
            font_plan_from_system_for(&[light, light_inactive, dark, dark_inactive])
                .with_base(defs),
        )
        .build()
}
```

  A family the platform lacks is drawn in the family the platform substitutes
  (fontconfig's best match on Linux, the system's own font on macOS and, with
  the `native` feature, on Windows) and reported as `Note::FontFamilyUnavailable`; a family with no substitute, or a
  face epaint cannot read, leaves egui's own and is reported too.
  Installing the installed atlas again (the one `ThemeAtlas::from_ctx`
  returns) restores only its base styles and keeps the fonts and icons the
  application added since; `ThemeAtlas::clear` then `install` brings back the
  atlas's fonts.
- **Icons:** Register `egui_extras::install_image_loaders` (with its `svg`
  feature) in your app. An SVG icon's URI is the hash of its final bytes, so
  it changes whenever the pixels do. An icon no theme holds is `None`; nothing
  is substituted. Installing another atlas, and `ThemeAtlas::clear`, release
  the icons this crate cached (`icons::forget_icons`) and free a raster
  icon's texture, so call `icons::to_image_source` in each pass rather than
  keeping its result (the texture is cached; a pass uploads nothing new).

## Features

| Feature | Default | Effect |
|---|---|---|
| `material-icons` | on | Bundled Material Symbols icon set |
| `lucide-icons` | on | Bundled Lucide icon set |
| `system-icons` | on | Platform icon lookup (freedesktop, SF Symbols, Segoe Fluent; native-theme's feature also turns `material-icons` on) |
| `system-fonts` | on | System typeface loading via `font_plan_from_system` and `font_plan_from_system_for` |
| `svg-rasterize` | off | native-theme's in-process SVG rasteriser, whose RGBA output `icons::to_color_image` converts |
| `native` | off | OS theme readers (`Theme::from_system`) |
| `watch` | off | Live OS theme watcher (`ThemeWatcher`; requires a reader feature) |
| `serde`, `toml` | off | `serde`: `Serialize`/`Deserialize` on the theme's input types, `Serialize` on `ResolvedTheme`; `toml`: `Theme::from_toml`, `Palette::from_toml`, `ThemePatch::from_toml`. This crate uses neither itself |

Each forwards to the `native-theme` feature of the same name. Without
`native` (or a `native-theme` dependency of your own naming its finer `kde`,
`portal`, `macos` or `windows`), `Theme::from_system()` returns
`Error::FeatureDisabled` on KDE, macOS and Windows, and the `adwaita` preset on
GNOME and Budgie (with a diagnostic that the desktop's settings are not read)
and on another Linux desktop.

### Accessibility

Text sizes are the theme's, already multiplied by `ThemeContext::text_scale`
(the OS's text-scaling factor in a theme `Theme::from_system` read), so do not
scale them again by `ThemeAtlas::accessibility`; geometry (paddings, radii,
widths, icon sizes) is not scaled. A motion other than `Full` sets
`animation_time` to zero and turns scroll animation off.
`Context::set_zoom_factor` is the user's zoom, and this crate never touches
it. Re-resolve and install a new atlas whenever accessibility preferences
change.

## Common recipes

### Apply user overrides to the OS theme

A change of the application's own is laid over the theme before it is
resolved, so it reaches both schemes: an accent with `Theme::with_accent`, a
palette with `with_palette`, anything else with a `ThemePatch` (`with_patch`).

```rust,no_run
use native_theme_egui::egui;
use native_theme_egui::native_theme::{Color, DisplayBackend, Scheme, Theme};

// `backend` is the Quick start's `display_backend(cc)`.
fn install_customised(
    ctx: &egui::Context,
    backend: Option<DisplayBackend>,
) -> Result<(), Box<dyn std::error::Error>> {
    let theme = Theme::from_system()?.with_accent(Color::from_hex("#ff6600")?);
    let mut os = theme.context().clone().with_display_scale(ctx.pixels_per_point());
    if let Some(backend) = backend {
        os = os.with_display_backend(backend);
    }
    let [light, light_inactive, dark, dark_inactive] = [
        os.clone().with_scheme(Scheme::Light),
        os.clone().with_scheme(Scheme::Light).with_window_active(false),
        os.clone().with_scheme(Scheme::Dark),
        os.with_scheme(Scheme::Dark).with_window_active(false),
    ]
    .map(|context| Box::new(theme.resolve(&context)));
    native_theme_egui::to_theme(&light, &light_inactive, &dark, &dark_inactive)?.install(ctx);
    Ok(())
}
```

### Runtime theme change (`watch` + `native`)

```rust,no_run
use native_theme_egui::egui;
use native_theme_egui::native_theme::{DisplayBackend, Scheme, Theme};
use native_theme_egui::{ThemeAtlas, ThemeWatcher};

struct MyApp {
    watcher: Option<ThemeWatcher>,
}

fn rebuild(
    display_scale: f32,
    backend: Option<DisplayBackend>,
) -> native_theme_egui::native_theme::Result<ThemeAtlas> {
    let theme = Theme::from_system()?;
    let mut os = theme.context().clone().with_display_scale(display_scale);
    if let Some(backend) = backend {
        os = os.with_display_backend(backend);
    }
    let [light, light_inactive, dark, dark_inactive] = [
        os.clone().with_scheme(Scheme::Light),
        os.clone().with_scheme(Scheme::Light).with_window_active(false),
        os.clone().with_scheme(Scheme::Dark),
        os.with_scheme(Scheme::Dark).with_window_active(false),
    ]
    .map(|context| Box::new(theme.resolve(&context)));
    native_theme_egui::to_theme(&light, &light_inactive, &dark, &dark_inactive).map_err(|unmapped| {
        native_theme_egui::native_theme::Error::InvalidTheme {
            path: unmapped.home().to_owned(),
            reason: unmapped.to_string(),
        }
    })
}

impl MyApp {
    // `backend` is the Quick start's `display_backend(cc)`.
    fn new(cc: &eframe::CreationContext<'_>, backend: Option<DisplayBackend>) -> Self {
        let ctx = cc.egui_ctx.clone();
        let rebuilt = move || rebuild(ctx.pixels_per_point(), backend);
        let watcher = ThemeWatcher::start(&cc.egui_ctx, rebuilt).ok();
        Self { watcher }
    }
}

impl eframe::App for MyApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(atlas) = self.watcher.as_ref().and_then(ThemeWatcher::take) {
            atlas.install(ctx);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.label("Hello");
    }
}
```

`rebuild` runs on the watcher thread on every OS theme change and must build
exactly what the application built at start-up, every builder input included;
`ThemeWatcher::system_rebuild` is the ready-made one for an application with
no fonts or style patch of its own; it tells the themes no display scale and no
display backend (see "The window's scale" and "The window's display backend").
The watcher clears native-theme's
detection caches before each rebuild, wakes egui, keeps the installed atlas
when a rebuild fails (its message in `last_error`), and stops when dropped.
KDE Plasma, GNOME and Budgie, macOS and Windows are watched; where no
watcher backend serves the desktop, `start` returns
`Error::WatchUnavailable`.

### Windows: the title bar's scheme, and settings no event reports

On Windows egui gives a window's title bar the scheme of its theme preference
when that changes, but winit gives it the system's again each time Windows
reports a changed setting. An application that shows a scheme of its own sets the
title bar with `native_theme::set_title_bar_scheme`, which takes the window's
handle: with each atlas the watcher rebuilt, when the scheme shown or the
system's (`Context::system_theme`) changes, and at each activation of the window.
Don't send `ViewportCommand::SetTheme` at an activation: on Windows egui-winit
tells a focused window with it that it was left and activated again, so each
command brings on the next.

Windows also reports some settings to no watcher: the animation switch, the
caret's blink time, the double-click time and a few more. A user changes them in
the Settings window and comes back, so read `UnwatchedSettings` before the first
theme and again at each activation, and read the theme again where the two
differ. The read has a thread of its own here, so that a slow one does not hold
the window. On the other platforms `UnwatchedSettings` holds nothing, and no
window has a handle the title bar could be set by.

```toml
[dependencies]
native-theme-egui = { version = "0.8", features = ["native", "watch"] }
raw-window-handle = "0.6"
```

```rust,no_run
use native_theme_egui::native_theme::watch::UnwatchedSettings;
use native_theme_egui::native_theme::{Scheme, set_title_bar_scheme};
use native_theme_egui::{ThemeWatcher, egui};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::mpsc;

struct MyApp {
    watcher: Option<ThemeWatcher>,
    unwatched: UnwatchedSettings, // read before the first atlas was built
    reading: Option<mpsc::Receiver<UnwatchedSettings>>,
    activation: Option<f64>, // the input time of the last one
    schemes: Option<(egui::Theme, Option<egui::Theme>)>, // shown, the system's
}

impl eframe::App for MyApp {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // Each activation once: for a hidden window eframe calls this without a
        // pass, and the input is then still the last pass's.
        let activation = ctx.input(|i| {
            let activated = i.events.contains(&egui::Event::WindowFocused(true));
            activated.then_some(i.time)
        });
        let activated = activation.is_some() && activation != self.activation;
        if activated {
            self.activation = activation;
        }
        let mut atlas = self.watcher.as_ref().and_then(ThemeWatcher::take);

        if let Some(now) = self.reading.as_ref().and_then(|reading| reading.try_recv().ok()) {
            self.reading = None;
            if now != self.unwatched {
                self.unwatched = now;
                // or your own `rebuild`
                match ThemeWatcher::system_rebuild() {
                    Ok(read) => atlas = Some(read),
                    Err(error) => eprintln!("{error}"),
                }
            }
        }
        if activated {
            let (sender, reading) = mpsc::channel();
            let ctx = ctx.clone();
            self.reading = Some(reading);
            std::thread::spawn(move || {
                let _ = sender.send(UnwatchedSettings::read());
                ctx.request_repaint();
            });
        }

        let rebuilt = atlas.is_some();
        if let Some(atlas) = atlas {
            atlas.install(ctx);
        }
        let schemes = Some((ctx.theme(), ctx.system_theme()));
        if activated || rebuilt || schemes != self.schemes {
            self.schemes = schemes;
            show_title_bar(ctx, frame);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.label("Hello");
    }
}

fn show_title_bar(ctx: &egui::Context, frame: &eframe::Frame) {
    let scheme = match ctx.theme() {
        egui::Theme::Light => Scheme::Light,
        egui::Theme::Dark => Scheme::Dark,
    };
    if let Ok(handle) = frame.window_handle()
        && let RawWindowHandle::Win32(handle) = handle.as_raw()
        && let Err(error) = set_title_bar_scheme(handle.hwnd, scheme)
    {
        eprintln!("{error}");
    }
}
```

### Role icons & custom icons

`IconRole` implements `IconProvider`, so both built-in roles and
[`native-theme-build`](https://crates.io/crates/native-theme-build) enums
(configured with `.crate_path("native_theme_egui::native_theme")`) load through
`icons::custom_icon_to_image`:

```rust,no_run
use native_theme_egui::egui;
use native_theme_egui::icons::{IconContext, IconKey, custom_icon_to_image};
use native_theme_egui::{IconRole, ThemeAtlas, icon_size};

fn warning_icon(ui: &mut egui::Ui) {
    let Some(atlas) = ThemeAtlas::from_ctx(ui.ctx()) else { return };
    let scheme = ui.ctx().theme();
    let Some(theme) = atlas.resolved_for(scheme) else { return };
    let Ok(side) = icon_size(theme, IconContext::Toolbar) else { return };

    let role = IconRole::DialogWarning;
    let mut key = IconKey::role(role, atlas.icon_set())
        .size(side)
        .tint(ui.visuals().warn_fg_color);
    if let Some(name) = atlas.icon_theme(scheme) {
        key = key.icon_theme(name);
    }
    if let Some(image) = custom_icon_to_image(ui.ctx(), &role, &key) {
        ui.add(image.fit_to_exact_size(egui::Vec2::splat(side)));
    }
}
```

The icon comes from the installed theme's icon set (`ThemeAtlas::icon_set`)
and, for a freedesktop set, its icon theme for the scheme egui draws
(`ThemeAtlas::icon_theme`). For an application's own provider, build the key
with `IconKey::name(n, set)`, `n` its `icon_name(set)` where it has one, which
is also the alt text. `icon_size` is `Unmapped` where the theme states no size
for the context; the recipe then draws no icon. `icons::to_image` takes icon
data the application loaded itself.

An icon of a theme that follows the colour scheme, as Breeze does
(`FollowsColorScheme` in its `index.theme`), is drawn in the installed theme's
own colours (`native_theme::icons::IconColors`), as KDE draws it. For a picture
on a selected row add `IconKey::selected(true)`: KDE's selected colours, which
the widgets crate's `menu::Item::icon_selected` draws over the highlight. An
icon theme that does not follow the scheme keeps its own colours.

A disabled control's icon is the greys of its colours where the theme says so
(`IconRenderingMode::Grayscale`), as KDE draws it, and egui's tint, which
multiplies, makes no greys. `icons::custom_icon_to_gray_image` loads that
picture from the same key, for the widgets crate's `menu::Item::icon_disabled`
and `button::Button::image_disabled`, which draw it where the theme states it
and add the stated opacity themselves:

```rust,no_run
use native_theme_egui::egui;
use native_theme_egui::icons::{IconKey, custom_icon_to_gray_image, custom_icon_to_image};
use native_theme_egui::{IconRole, ThemeAtlas};

/// The picture of an enabled control and of a disabled one.
fn save_icons(ui: &egui::Ui, atlas: &ThemeAtlas, side: f32) -> [Option<egui::Image<'static>>; 2] {
    let role = IconRole::ActionSave;
    let key = IconKey::role(role, atlas.icon_set()).size(side);
    [
        custom_icon_to_image(ui.ctx(), &role, &key),
        custom_icon_to_gray_image(ui.ctx(), &role, &key),
    ]
}
```

An SVG that cannot be greyed as an SVG (`native_theme::icons::gray_icon` says
which) is rasterised with the `svg-rasterize` feature and is `None` without it.

A hovered or pressed tool button's icon is drawn with its colours lightened
where the theme says so (`IconRenderingMode::Lightened`), as KDE draws an
auto-raised tool button's: an icon of one colour takes the colour the theme
states, lightened already, and one in its own colours is the picture
`icons::custom_icon_to_lightened_image` loads from the same key
(`native_theme::icons::lightened_icon`), for the widgets crate's
`button::Button::image_lightened`, rasterised as the grey picture is where the
SVG cannot be lightened as an SVG.

For a picture a draw-time tint colours, as the widgets crate's
`button::Button::image_tint_follows_icon_color` does in each state,
`icons::custom_icon_to_image_in(ctx, provider, &key, Color32::WHITE)` loads the
icon white: a key's tint alone does not reach an icon whose own stylesheet
colours it, as Breeze's do. It gives `None` for an icon drawn in several
colours (two of Breeze's colour-scheme classes, a second colour, a gradient, a
fill the colouring does not reach), which is then drawn in its own colours,
untinted.

### Animated spinners

`native_theme_egui_widgets::spinner::Spinner` draws the theme's spinner: KDE's
turning cog, an icon set's animated indicator or an arc, faded in and, with
`Spinner::running(false)`, out again as the theme states. To drive an indicator
manually with `animated_frame_index` and
`spin_angle` (both respect reduced motion and schedule repaints):

```rust,no_run
use native_theme_egui::egui;
use native_theme_egui::icons::{IconKey, animated_frame_index, spin_angle, to_image};
use native_theme_egui::native_theme::icons::{IconColors, load_icon_indicator_with_scheme};
use native_theme_egui::{AnimatedIcon, ThemeAtlas};

/// Loads the indicator in the theme's own colours, which Breeze's follows; load it again where
/// the scheme or the installed atlas changes.
fn load_indicator(atlas: &ThemeAtlas, scheme: egui::Theme) -> Option<AnimatedIcon> {
    let colors = atlas.resolved_for(scheme).map(IconColors::from_theme);
    load_icon_indicator_with_scheme(atlas.icon_set(), atlas.icon_theme(scheme), colors)
}

fn spinner(ui: &mut egui::Ui, anim: &AnimatedIcon) {
    let Some(atlas) = ThemeAtlas::from_ctx(ui.ctx()) else { return };
    let scheme = ui.ctx().theme();
    let Some(theme) = atlas.resolved_for(scheme) else { return };
    let side = theme.spinner.diameter;
    let reduce_motion = atlas.accessibility().reduce_motion;

    let mut key = IconKey::name("indicator", atlas.icon_set())
        .size(side)
        .tint(ui.visuals().text_color());
    if let Some(name) = atlas.icon_theme(scheme) {
        key = key.icon_theme(name);
    }
    let frame = animated_frame_index(ui.ctx(), anim, reduce_motion)
        .and_then(|i| anim.frame_list()?.get(i))
        .unwrap_or_else(|| anim.first_frame());
    if let Some(mut image) = to_image(ui.ctx(), &key, frame) {
        if let Some(angle) = spin_angle(ui.ctx(), anim, reduce_motion) {
            image = image.rotate(angle, egui::Vec2::splat(0.5));
        }
        ui.add(image.fit_to_exact_size(egui::Vec2::splat(side)));
    }
}
```

## Limits

egui 0.38.0 cannot show everything a platform theme states: some values have
no `Style` field (an accent colour, a text colour per role), and some parts
egui draws in a way no style changes (a `Window` or `Modal` only fades in; the
`Dialog` of `native-theme-egui-widgets` and, for a `Window`,
`ui.native_entrance()` bring it in as the theme says).
Each such value is a [`mapping.toml`](mapping.toml)
row marked `unmappable`, with the reason; the mapping document in the API
reference lists them all. A value the atlas draws otherwise than stated is
reported as a `Note` in `ThemeAtlas::notes()`.

- **Popups of which the theme does not say how they appear:** the macOS
  presets' menus, drop-down lists and tooltips, windows-11's popovers and
  tooltips and every popup of ios-13 and material-3 fade in as egui fades every
  `Area`, over `Style::animation_time`; no source states how the platform's
  appear. Nor does a stated transition that is shorter than that fade, one of
  0 ms excepted, bring a popup in faster than it.
- **Qt's pixels where the theme states them:** a stroke thinner than a device
  pixel is laid as Qt's thin pen, a tab's focus line and a current tab below
  scale 1 as Breeze's Qt lays them, only where the theme states
  `layout.raster_rule` `qt_raster` (kde-breeze; K252, K249). Every other preset
  states none, and egui's own strokes stand there.
- **Qt's fields and views where the theme states them:** a focused text field
  in `Role::Input` keeps the focus at Escape only where the theme states
  `input.interaction` `q_line_edit` (kde-breeze; K264, K270), `gtk_entry` (GN-23)
  or `ns_text_field` (F2I-1.7), and Home and End leave its caret only under
  `ns_text_field` (F2I-1.1); elsewhere egui's field lets the focus go. The third pass a frame a view's key takes (K569) is asked
  only by an atlas whose theme states `list.interaction` `qt_item_view`
  (kde-breeze); under any other egui's own two stay.
- **Shared `Style` slots:** egui shares `visuals.extreme_bg_color` (scrollbar
  track, progress bar track, canvas) and `widgets.inactive.bg_fill` (unfocused
  scrollbar thumb, unscoped slider rail and handle, checkbox, radio button);
  wrap controls in their matching `Role` scope (`Role::ProgressBar`,
  `Role::Slider`, etc.) so they get their dedicated colours. A menu's shortcut
  takes `menu.shortcut(NONE).color` through `visuals.weak_text_color`, egui's
  one weak colour: its hovered, pressed and disabled colours are not drawn, and
  other weak text inside the menu's scope (a hint, `RichText::weak()`) takes it
  too.
- **Strokes & borders:** egui draws one uniform stroke per rect and ends the
  fill at the stroke's inner edge. A per-side stroke whose four sides have one
  width and solid colours, at least three of them one colour, is handed to egui
  as that uniform stroke (`Stroke::prevailing`), and the install plugin draws
  the fourth side in its own colour (`part_box`; what it can name is under
  *Corners*). A line on one side of a panel, on the
  edge that faces the content (a status bar's top, a toolbar's bottom, a side
  bar's right or left), is drawn as the panel's separator line. Any other
  stroke a toolbar or a status bar states is drawn by the bar's frame, which
  cuts none of its sides: a line on every side as the frame's outline, and
  sided lines as on the frames below. An application's own `Panel` with such a
  bar's frame must turn the panel's line off, with
  `.show_separator_line(ui.native_separator_line(surface))`, so the line is
  drawn once; the bar's scope keeps the base style's
  `noninteractive.bg_stroke`, so a `Separator` or a group in the bar keeps its
  line. Where the theme states `toolbar.separator`'s fill and the toolbar
  draws no line of its own (kde-breeze's, kde-more.md K239, K951) or its
  frame draws its stroke, the toolbar's scope takes that separator's line
  instead, its fill and its least width, and
  `ui.native_separator_line(surface)` is false: a `Separator` in the bar draws
  the tool bar separator's line, and an application's `Panel` that does not
  ask `native_separator_line` draws that line under the bar too. On a window's, dialog's,
  popover's, tooltip's, card's, group box's, toolbar's or status bar's frame,
  and on a popup's in the style `role_modifier` gives for a menu or a drop-down's
  open list (`Role::Menu`, `Role::ComboBoxList`),
  the install plugin draws each side's line, held in the frame's inner margin,
  and in a round corner from the one side's width to the other's, the colour
  changing halfway. Any other per-side stroke keeps egui's own and is reported as a `Note::Unmapped`; a box
  the application paints itself, a text field in the frame of `input_frame`
  or `text_area_frame`, and the progress bar of `native-theme-egui-widgets`, draw it side by side
  with `paint_edges`. A
  translucent `Inside` or `Center` stroke is composited over the fill
  (`stroke_color_over` does the same for a stroke the application hands a
  widget). The switch, the sliders, the indicators, a busy bar's bands and a
  table's frame and rows, which
  `native-theme-egui-widgets` paints itself, have their fill end where the
  stroke's `StrokeAlign` says, under the line as stated.
  Round the parts egui's own widgets draw the fill ends at the line's inner
  edge, where Breeze fills on under it, so the partly covered pixels of a corner
  differ under an opaque line. Measured against Breeze's, the largest difference
  of a channel (of 255) and the pixels more than 2 off: a button 19 on 44
  pixels, a slider's handle 35 on 73, a selected row 64 on 52, a pressed menu
  item 56 on 52, a text field 5 on 28, a panel 7 on 18 on its window and 69 on
  52 on a contrasting ground. Under a translucent line the composite is exact at
  scale 1 and one tone where Breeze draws two at scale 2, about half those
  differences (computed, not measured).
  A line thinner than a device pixel, below scale 1 or a hairline stated
  under a point, is drawn as Breeze's Qt draws a thin pen where the theme
  states `layout.raster_rule` `qt_raster`, the lines of egui's
  own widgets and the application's own painting included: while such an atlas
  is installed this crate hands epaint a straight line segment (an aliased line in
  Qt, rule PEN, K416) one device pixel wide at the share of its colour Qt lays
  where its pen wholly covers a pixel, and lays a rectangle's, a circle's and a
  path's line, which Qt draws antialiased, as Qt's thin line drawer lays it: its
  passes on the line's logical path, over two device pixels across it, each
  pixel the line's colour at their coverage, where epaint alone would draw a
  ridge two device pixels wide. A line segment's place is egui's: below scale 1
  a `Separator` sits on the device pixels egui rounds its place to from an
  `f32` product, which at 0.7 rounds some ties the other way, and not on
  Breeze's row. The parts this crate and `native-theme-egui-widgets` paint
  themselves follow Breeze's rule under that datum too (`pixels::ThinPen`,
  `pixels::DeviceBox`); where it is unstated every line is epaint's own.
  A path egui gives as points (`Shape::Path`) has its line laid along those
  points, not Qt's own cut of its curves; an ellipse's, a Bézier curve's and
  a rounded box's thin line (the scroll bar's thumb) are laid on Qt's own path
  of the shape (`pixels::qt_box_line`). The thin line of a frame egui's own
  widget or container draws lies on its part's stated path, the part's
  `stroke_inset` and its stated corners, where the install plugin can name the
  part: a surface's or a popup's by its carrier, a widget's by the width, corners
  and colour the atlas wrote for it and, where those are shared, its fill (egui's
  `Ui::group` frame is the group box's); a frame whose colour changed after that (an
  opacity, a fade while it runs) keeps egui's place. Below scale 1 the showcase's selected tab is
  laid as Breeze's Qt paints its current tab (`pixels::qt_current_tab`), its
  foot's line on the bar's last device row.
- **The run-out after a touch drag is egui's:** egui coasts only after a drag
  on a touch screen, slowing by its own time constant
  (`spacing.scroll.kinetic.decay_time`, 0 under reduced motion), where Qt
  Quick's flick slows at a constant rate; the model has no field for it.
- **Scroll bars:** from right to left a vertical scroll bar stays at the right
  (egui's `ScrollArea` has no side option); its line is drawn on the inner side.
  egui senses the pointer in the handle's strip alone, not in the rest of the
  groove beside it, so a press there moves nothing; it still lights the handle
  and counts as a press on the bar. A bar laid over the content is sensed on all
  of its width by `native_scroll` and `ScrollBars`; in an area shown without
  either the strip is the handle's under the pointer, also while the handle is
  narrower: adwaita's, 8 to 16 from the view's edge, begins beside its handle at
  rest. As everywhere, egui gives a press within its `interact_radius` (5) of a
  bar to the bar where nothing else lies under it. In a view that shows its
  `ScrollArea` itself (`ScrollBars`, `egui_extras`' table with it) egui runs the
  handle along the whole view, not within the groove's ends. A theme whose wheel
  stays in a view at its end is reported as a `Note::Unmapped`.
- **The mark on a splitter's line:** egui's panel paints its line alone, so
  `splitter.grip` is drawn by a call of its own, `splitter_grip`, after the
  panel and what lies beside it are shown. It follows the pointer at once,
  where egui's line fades to its colour under the pointer.
- **The strip a panel's edge is dragged in:** egui centres it on the panel's
  outer edge and draws the divider just inside that edge, so the strip of
  `splitter.grab_width` lies half the divider's width off the divider's middle
  (egui 0.38.1, `Panel::resize_panel`).
- **Corners:** epaint rounds a rectangle by circular arcs. A continuous
  (squircle) corner, and a side or a gradient epaint's rectangle cannot hold,
  are drawn by the install plugin in the rectangle's place (`part_box`), the
  corner on the curve measured of macOS 26, at the radius the theme states: on
  every surface and popup, and on a frame egui's own button, drop-down field,
  text field, group or menu row draws, which the plugin knows by the line, the
  corners and the fill the atlas wrote for it, a text field's also by its place
  and the keyboard's focus. Two parts that share those and differ in such a box
  are drawn as egui's rectangles, and a
  `Note::FramePathShared` says so; so is a frame an application gave a fill or
  a line of its own (`DefaultButton`'s too). egui's own check box, radio
  button, slider and progress bar are egui's: those of
  `native-theme-egui-widgets` draw their boxes as stated. Uniform radii
  map directly, and a pill is drawn as 255, which epaint clamps to half the
  rect's shorter side. The scroll bar's handle and the boxes
  `native-theme-egui-widgets` paints on Qt's path cut an over-long radius to
  half each side alone, a quarter ellipse, only where the theme states
  `layout.raster_rule` `qt_raster`, else as epaint clamps it. Radii that differ per corner, or are concentric with a
  container, keep egui's own and are reported as a `Note::Unmapped`; the
  segments of `native-theme-egui-widgets`' `SegmentedControl` that are boxes of
  their own draw radii that differ per corner.
- **Text rendering:** egui smooths every glyph in shades of grey: a theme that
  states no antialiasing (`typography.rendering.antialiasing`), or colour
  fringes for a display's subpixels, is drawn so too, as egui's renderers
  blend a pixel with one alpha. Hinting is one switch for every face and
  has one style: a theme's `Slight` (KDE's default), `Medium` and `Full` are
  drawn alike, and the letters stand by their unfitted widths under each, up
  to 3.4 px in a word of 15 letters from the fitted ones (measured with Hack
  and Ubuntu Light at 9, 10 and 13.5 pt).
  A theme's coverage (`typography.rendering.coverage`) is one curve for every
  text of a scheme, a power of the glyph's coverage: a straight one is drawn
  as stated; DirectWrite's correction (windows-11) goes by each text's own
  colour, and the power is the one that lays as much ink under the theme's
  text colour, every coverage counted alike. Under windows-11 a pixel's alpha
  is then off by up to 0.03 for black text and 0.07 for white, the most where
  a glyph covers about a tenth of it or less (computed from the formula). A
  text of another lightness keeps the same curve: a white label on the light
  theme's accent button is about 0.2 of the alpha lighter at half coverage
  than DirectWrite draws it.
- **The row a text stands on:** egui centres a text's line box and paints it from
  the nearest whole pixel; Qt centres the letters' own height
  (`TextStyle::centre_baseline`), so a text egui's own `Button` or `Label`
  places can stand a pixel off KDE's row. Measured at one pixel per point in
  boxes 30, 32 and 34 high, with Hack and Ubuntu Light: a pixel low at 7 pt in
  both and at 13.5 pt in Hack, on KDE's row at 9 and 10 pt in both and at
  13.5 pt in Ubuntu Light. At 1.25, 1.5 and 2 pixels per point it is a pixel
  off, up or down, in some boxes. No setting of egui's moves a row inside its line
  (`FontTweak::y_offset` moves a face at every size and in every box). The
  widgets of `native-theme-egui-widgets` put their texts on KDE's row.
- **Composed text:** the line under text an input method is composing
  (`typography.composition_underline`) is one solid line at the row's foot,
  where egui draws it, not at the font's underline position. Its thickness,
  where the theme states none, is that of the underline of the face the
  field's text is drawn in, rounded to a whole point, so at a fractional scale
  it can differ from Qt's by part of a pixel. egui has no wave, no line
  through and no bold there: another kind keeps egui's two lines and is
  reported as a `Note::Unmapped`. On Windows egui shows composed text as a
  selection (`ImeComposition::legacy_visuals`), without a line.
- **Fills & shadows:** egui paints one solid colour per fill. A fill with a
  linear gradient is drawn by the install plugin where it can name the frame
  (*Corners*), 0 degrees running to the top, 90 to the right and 180 to the
  bottom, as CSS's, and by `part_fill` for a polygon an application paints;
  elsewhere it is the fill's fallback colour, or, where its
  layers are gradients alone, the colour halfway along. It changes at once
  with the state, where a fade would mix two colours. Another layered fill is
  drawn in its fallback colour, and one of radial gradients only, or of
  gradients blended otherwise than plainly, keeps egui's own and is reported as
  a `Note::Unmapped`. A frame's shadows
  are drawn by the install plugin, every layer (`shadow_shape`); egui's own
  `Frame` shadow carries only the frame's place to it. The widgets of
  `native-theme-egui-widgets` draw theirs, `native_scroll` and `ScrollBars` a
  scroll handle's, and a slider's scope those of the handle of egui's own
  `Slider` and `RangeSlider`, as `slider.thumb` states them in its state;
  egui's other widgets, and a slider outside that scope, cast none; an inner
  layer of a part whose label
  egui draws with its fill (a button's body, a drop-down's field, an
  expander's header) is not drawn and is reported as a `Note::Unmapped`. A
  shadow is drawn within the clip it is painted in. A shadow whose mesh would
  take more than the cache holds (32 MiB; every kde-breeze shadow together
  takes some 16 MB at two pixels per point) is not drawn: a theme's layers far
  from their part, or a box far past any screen, would otherwise allocate
  without bound. It is no note, as it depends on the box drawn, not on the
  theme alone.
- **Focus rings:** the plugin strokes the ring outward from the widget's edge
  grown by its offset (`offset_sides` at the left and right, where the theme
  states one), and a second ring inward where the theme states
  `inner_stroke`. For the global ring (`focus_ring`), a `Fill` or `Underline`
  kind, a second ring stated per side and concentric corners make `to_theme`
  fail with `Unmapped`; a ring stated per side is drawn as no ring. A widget
  in a role's scope takes the ring of the part its cell reads, where that part
  states one (`PartStyle.focus`); a part's ring egui cannot draw is none,
  reported as a `Note::Unmapped`. A focus line under a label
  (`FocusKind::Underline`) of `expander.header`, `checkbox.container` and
  `radio.container` is no ring: the `Expander`, `CheckBox` and `RadioButton` of
  `native-theme-egui-widgets` draw it, egui's own `CollapsingHeader`,
  `Checkbox` and `RadioButton` do not. A `FocusKind::Ring` stated on
  `checkbox.container`, `radio.container`, `slider.container` or
  `switch.container` goes round the
  whole widget, its label included, beside the ring the indicator or the handle
  states; where it states no corners of its own, the container's grow by the
  offset. A container that states no focus, a line or a fill, beside an indicator
  or a handle that states nothing of a focus, has no ring, the global one neither;
  the fill is a `Note::Unmapped`. `list.container`'s and `sidebar.container`'s
  ring goes round the list or the side bar where its widget names it with
  `register_focus_container`, as `native-theme-egui-widgets`' do: their scopes
  hold widgets of your own too. Where a
  ring states a time
  (`timeout_ms`), it goes that long after the last key press since the widget
  has the focus, however the focus came, and is back at the next one; after a
  click with no key since, it stays. A
  focus line (`FocusKind::Underline`) goes and comes back by the same rule; a
  widget of your own asks `focus_in_time` for it. A press gives a focus that
  follows no key; a widget of your own that is ringed after a press too, where
  a key was pressed last before it, as the arrow of GTK's editable combo box,
  calls `focus_as_before_press` with its `request_focus`. Where a ring states a
  `transition`, its opacity comes along it, and where it states an
  `exit_transition`, it goes along that one, the ring of the widget the focus
  leaves as the next one's comes; with none, or one of 0 ms (macOS's going), it
  is there or gone at once. Where it states a `travel`, its two edges come from
  that far outside their place, and go back there, by the same share. A ring whose widget is no longer drawn is gone at
  once, as every ring is under reduced motion. The parts:

  | Role | Part |
  |---|---|
  | `Button` | `button.body` |
  | `Input` | `input.field` |
  | `Checkbox` | `checkbox.indicator` |
  | `Radio` | `radio.indicator` |
  | `Slider` | `slider.thumb` |
  | `Tab` | `tab.tab` |
  | `Switch` | `switch.track` |
  | `ComboBox` | `combo_box.field` |
  | `SegmentedControl` | `segmented_control.segment` |
  | `Expander` | `expander.header` |
  | `Menu` | `menu.item` |
  | `List` | `list.row` |
  | `Toolbar` | `toolbar.button` |
  | `Sidebar` | `sidebar.item` |

  A widget in no scope takes `button.body`'s ring; every other role, and a
  scope `native_set_style_with_ring` styled, the global ring. The ring of
  `checkbox.indicator` and of `radio.indicator` goes round the box or the
  circle egui painted, and round the whole widget where it painted none (a
  button in a `Role::Checkbox` scope). `slider.thumb`'s goes round the handle
  of `native-theme-egui-widgets`' `Slider` and `RangeSlider`; egui's own
  `Slider` is ringed whole, as it tells nobody where its handle is, with the
  corners of a widget in no scope. `slider.container`'s goes round the whole
  slider, egui's own too, from either handle of a `RangeSlider`, as thick
  across the rail as that part's `min_size` states it where egui lays it
  thinner. The number beside egui's slider has a text field's ring and its
  focused line (`input.field`); any widget of your own in a slider's scope has
  the ring of `slider.thumb`, or, where that part has none, a push button's.
  `list.row`'s goes round the whole current row
  of `native-theme-egui-widgets`' `Table` and `List`, `sidebar.item`'s round the
  current item of its `Sidebar`; where that
  part says nothing and the container states any focus, none included, the
  widget that holds the focus has no ring. A widget
  of your own names its shape with `register_focus_shape`, the row it stands for
  with `register_focus_item`, and a current item that moved while the focus
  stayed with `focus_item_moved`. An editable combo
  box's field, a text field in a `Role::Input` scope, takes
  `combo_box.edit_focus` where the theme states it, else `combo_box.field`'s
  ring, once its scope's `Ui` is passed to `ring_as_editable_combo_box`, as
  `native-theme-egui-widgets`' editable `ComboBox` does (K948); its arrow there,
  whatever is no text field, takes `combo_box.edit_arrow_focus` where the theme
  states it (GN-92.28). A field whose
  frame `text_area_frame` gave takes `text_area.field`'s ring, the global one
  where that states none.
- **The caret's blink:** egui paints the caret or leaves it out, for ever. Where
  the theme states a fade (`caret.fade_ms`, read beside both blink times) or a
  time-out (`caret.blink_timeout_ms`), the plugin draws the blink of the
  focused `egui::TextEdit` itself: in the window's base styles and in the role
  scopes `text_cursor.on_duration` is then infinite while the field has the
  focus, and the caret's opacity is set at the end of the pass, with a repaint
  asked for at its next change alone and none after the time-out. A
  `text_cursor` with `blink` off, or with times of the application's own, in
  the base style or in a style given to `native_set_style_with_ring`, is left
  to egui; one changed on a `Ui` inside a role's scope is not seen: a caret in
  another stroke than the scope's is then shown without a blink. In a menu or
  a popup styled by `role_modifier` egui's own clock goes on beside the fade,
  after the time-out too. In a `Role::Input` scope the theme's
  `input.caret_typing`, in a text area `text_area.caret_typing`, says what a key
  does to the blink.
- **Tables:** inside `native_scope(Role::List, …)` a `TableBuilder` (and an
  `egui_table` table, which reads the same style) draws the header's fill, the
  line under it, the column lines and the row's padding from the theme. To
  leave a part out, set its field of `ui.visuals_mut().table` inside the scope.
  `native-theme-egui-widgets`' `table::Table` (feature `tables`) draws the
  rest from the theme: the frame and its four corners, the heights, the
  titles with their sections, lines and sort arrow, and every row state; that
  crate's README lists what it still cannot draw. The list below is a bare `TableBuilder`'s.
  - *Heights:* egui 0.38 takes inner heights. A row of the theme's height,
    `list.row(NONE).min_size[1]`, is that height less the top and bottom of
    `visuals.table.cell_margin`; a header's, `list_header_height`, is also less
    the width of the line under it, and never below the title's line.
  - *Frame:* the list's frame stays the application's, since egui_extras' own
    outline leaves the table's scroll bar outside it. Put one `Frame` round the
    table with `list.container(NONE)`'s fill, stroke and corners (`fill_of`,
    `stroke_width_of`, `stroke_color_of`, `radius_of`), which encloses the
    scroll bar. Set `visuals.table.corner_radius` to the frame's inner radius
    on the corners the cells touch: all four, or the left two where the scroll
    bar takes room. Add the rows with `TableBody::rows`, which rounds the last
    row's fill.
  - *Stripes:* tables are striped by default in egui 0.38;
    `TableBuilder::striped(false)` turns it off.
  - *Not drawn from the theme:*
    - the titles' colour and font: set each title's own;
    - a hovered or pressed header section's fill;
    - a colour of its own for the line between two header sections: one column
      line runs through header and body;
    - a pressed row's fill, a hovered row's outline and the fill of a hovered
      selected row;
    - the margin and corners of a row's highlight, and an unfocused view's
      selection;
    - a header side padded less than the row's, which shows the row's padding.
  - *Drawn differently:*
    - the lines take their width as space, so a header sized to its content is
      taller by the line under it;
    - no row fill covers that line, so a translucent one shows what is behind
      the table;
    - a column's resize line fades to the hovered widget's stroke under the
      pointer, and takes the active widget's while it is dragged;
    - a scrolled table in a rounded frame leaves a band below it, the frame's
      inner radius rounded up: egui clips a scroll area to a rectangle, rounds
      only the header's and the last row's fills, and `TableBuilder` has no
      `scroll_bar_rect`, so without it a cut row and the scroll bar cover the
      frame's bottom corners. An application with a rounded frame does the same:
      the frame's `inner_margin.bottom`, and square bottom corners in
      `visuals.table.corner_radius`, while the rows do not fit.
  - egui_extras' date picker keeps egui's look: the list's style does not
    reach it. `date_picker::DatePickerButton` of
    [`native-theme-egui-widgets`](../native-theme-egui-widgets/README.md)
    (feature `datepicker`) draws the theme's calendar.
- **Embedded views:** around an `EmbeddedView` native-theme themes egui and the
  view's focus ring, not the view.
- **Buttons:** egui fills and letters a selected `Button` from
  `visuals.selection` in every state; `native-theme-egui-widgets`' `Button`
  draws a button that is on, and a tool button, in each state's own look, and
  leaves a tool button out of the Tab order, and the focus where it is at a
  press on one, where the theme says (`toolbar.button_focus`); a button of
  the application's own in a bar tells the plugin so with
  `keep_focus_at_press`. `toolbar_button_checked` stays for an
  application that draws egui's own. egui tints a button's image by
  multiplying, so for the state's icon colour load the icon white
  (`IconKey::tint(Color32::WHITE)`) and switch the widget's
  `image_tint_follows_icon_color` on. In a disabled `Ui` egui fades each
  shape by `Visuals::disabled_alpha`, so where the theme dims by an opacity
  (adwaita, ios-13) the letters of egui's own `Button` and the mark of its own
  `Checkbox` and `RadioButton` fade apart from the fill under them, paler on it
  than where the platform fades the finished widget; no style changes it, the
  widgets of `native-theme-egui-widgets` fade the two as one. A disabled primary
  `egui::Button` takes the push button's disabled outline: egui takes a
  selected button's fill and letters from `visuals.selection`, its outline from
  its state alone (egui 0.38.0 `src/theme/default_style.rs`,
  `StyleProvider<ButtonStyle>`), and a provider of one's own is of egui's
  experimental feature; the widgets crate's `Button` takes the outline the theme
  states. A flat button's hovered or pressed
  outline stated narrower than its resting one, but wider than none, is drawn
  at its width and the button grows by the difference (no bundled preset
  states such a width). egui's style has no least width for a button: give
  egui's own `button.body(NONE).min_size[0]` by `Button::min_size` where it
  shows a text, not an icon alone; `native-theme-egui-widgets`' `Button` takes
  it itself.
- **Widgets:** egui's `Slider` paints its handle in the rail's fill and the
  text's colour. `native_scope(Role::Slider, ..)` lays the theme's fill,
  outline and shadows over it once its contents are added, and puts the rail in
  the middle of the number beside it; `native_set_style(Role::Slider, ..)` has
  no such end and leaves egui's. The pointer finds the lowered handle as egui
  finds a widget near it, within `interaction.interact_radius`; in a popup, a
  modal dialog or a window that does not move, whose background takes a press
  that is on no widget, a press on the strip of it below egui's own place for
  the slider, 5 points high under material-3 and less than 3 under kde-breeze,
  is the background's. What egui has no widget for, or paints otherwise,
  `native-theme-egui-widgets`' `Slider`, `Switch` and `SegmentedControl` draw.
- **Progress bar:** egui's `ProgressBar::animate(true)` draws a small turning
  arc at the end of its filled part, which in a thin bar is a dot.
  `native_scope(Role::ProgressBar, ..)` takes it away once its contents are
  added, and the fill pulses alone; outside that scope give the bar a
  `corner_radius`, with which egui draws none.
- **Drop-down lists:** in egui's own `ComboBox` given
  `role_modifier(ui, Role::ComboBoxList, …)` for its `popup_style`, the chosen
  row is filled and lettered as the list states (`combo_box.item(SELECTED)`, or
  `combo_box.item(HOVER)` where no rule states that fill, and
  `combo_box.item_label(SELECTED)`), under the pointer too, but with the pointer
  elsewhere it is outlined in the resting `bg_stroke`, not the list's line:
  egui takes a selected `Button`'s fill and text from `visuals.selection` and
  its outline from its state (`Style::interact_selectable`), where KDE outlines
  the list's one current row (`combo_box.item(HOVER)`).
  `native-theme-egui-widgets`' `combo_box::row` draws that row with its line,
  and keeps the row the pointer was on last.
- **Theme parts no egui widget draws:** `list.drop_indicator` (no list of
  egui's or of `native-theme-egui-widgets` takes a drag and drop of its rows),
  `toolbar.handle` (no toolbar moves) and `toolbar.extension_button` with
  `toolbar.extension_arrow` (no toolbar gathers the items it has no room for
  into a menu). Neither the gpui nor the iced connector has these widgets
  either.
- **A rich text's parts:** egui has no view of rich text, so of `rich_text` only
  inline code is drawn (`RichText::code`); headings, lists, quotes, rules,
  tables, links and task boxes are an application's own to lay.
- **A password field's mask:** egui's `TextEdit::password` draws each character
  as its own constant "•" (egui 0.38.1 `widgets/text_edit/builder.rs`,
  `mask_if_password`), so `input.password_mask` (kde-breeze's "●", K823) cannot
  be honoured; nor can an `input.password_reveal_ms` above 0, as it masks the
  character just typed too.
- **A field's helper text:** egui's `TextEdit` has none, so `input.helper_text`
  and `text_area.helper_text` are for an application's own label to read
  (`text_color_of`).
- **A misspelled word's mark:** egui has no spell checker and its text field marks
  no words, so `colors.spelling_error` is not drawn.
- **A tooltip that glides:** egui opens each widget's tooltip where that widget
  is, and the model states no time of the glide, so where `tooltip.glides` is
  true it jumps there as where it is false (KDE's).
- **The title of an egui `Window`:** egui centres it between its two buttons and
  takes no place for it; `window_title` gives the title as contents that fill
  that room, the text at the end `window.title_align` names. Not
  for an `auto_sized` window, which is as wide as its contents: the title would
  take all the width there is.
- **The window's title bar:** the window system draws it (eframe's
  `ViewportBuilder::with_decorations(true)`), and egui hands it light or dark
  alone (`ViewportCommand::SetTheme`, `Options::sync_window_theme`), not the
  theme's title-bar colours. KWin 6.8.4 takes a window's colours as a colour
  scheme file, named by the X11 property `_KDE_NET_WM_COLOR_SCHEME` or the
  Wayland object `org_kde_kwin_server_decoration_palette`. Under Wayland the
  second needs new `unsafe`, which the connector does not take; the X11 route
  could not be tried, as Plasma 6.8 has no X11 session and no `kwin_x11` is
  in its distribution's repositories (2026-12-26). So the bar keeps the
  desktop's own colours. The frame round the window is the window system's too,
  and egui lays nothing of an application's in the title bar: the line of a
  tiled window (`window.tiled`) and the opacity of the application's own content
  of an inactive window's title bar (`window.inactive_content_opacity`) are
  drawn by none. An application that draws its own title bar and frame
  (`with_decorations(false)`) reads them from the theme:
  `r.window.frame(state)`, whose `stroke_inset` may be below zero, the line
  outside the frame's edge, and `r.window.inactive_content_opacity`, for
  `Ui::multiply_opacity` of the scope its content is laid in, the title and the
  caption buttons outside that scope.

## Semver

- Matches the workspace version; bumping the supported `egui` minor version is
  a breaking change.
- Numeric mapping refinements inside a produced `egui::Style` are not breaking.
- Every public enum except `PanelSide` is `#[non_exhaustive]`, so a new
  variant is additive; the tuple variants `Surface::Panel` and `FontBytes`'s
  are left constructible. `ThemeAtlas`, `Builder`, `FontPlan`, `IconKey` and
  `ThemeWatcher` are opaque and `NativeThemeUiExt` is sealed, so a new method
  on any of them is additive, as is a new free accessor.

## Showcase

```sh
cargo run -p native-theme-egui --example showcase-egui
# Live OS theme tracking via ThemeWatcher:
cargo run -p native-theme-egui --example showcase-egui --features watch
```

The flags `--theme`, `--palette`, `--variant`, `--icon-set` and `--tab` start
it on a given preset, palette, variant, icon set and tab; `--screenshot`
captures the window with its title bar to a PNG (macOS and Windows; on Linux
the capture scripts take it). The window opens at 1280 × 720; with
`--screenshot` it does so whatever size the desktop remembers for it.

## Gallery

### Linux

| Light | Dark |
|---|---|
| **KDE Breeze**<br>![KDE Breeze Light](docs/assets/linux-kde-breeze-light.png "KDE Breeze, light") | **KDE Breeze**<br>![KDE Breeze Dark](docs/assets/linux-kde-breeze-dark.png "KDE Breeze, dark") |
| **Material 3**<br>![Material Light](docs/assets/linux-material-3-light.png "Material, light") | **Material 3**<br>![Material Dark](docs/assets/linux-material-3-dark.png "Material, dark") |
| **Adwaita + Catppuccin Latte**<br>![Adwaita with Catppuccin Latte, light](docs/assets/linux-catppuccin-latte-light.png "Adwaita with the Catppuccin Latte palette, light") | **Adwaita + Catppuccin Mocha**<br>![Adwaita with Catppuccin Mocha, dark](docs/assets/linux-catppuccin-mocha-dark.png "Adwaita with the Catppuccin Mocha palette, dark") |

### macOS

The `macos-monterey` preset, which covers macOS 12 to 15, and `macos-tahoe`,
macOS 26's own look, both captured on GitHub's `macos-26` runner (macOS
26.7.2), so the Monterey pair shows that preset drawn on macOS 26. The third
macOS preset, `macos-golden-gate`, macOS 27's own look, is not pictured here.

| Light | Dark |
|---|---|
| **macOS Monterey**<br>![macOS Monterey Light](docs/assets/macos-macos-monterey-light.png "macOS Monterey, light") | **macOS Monterey**<br>![macOS Monterey Dark](docs/assets/macos-macos-monterey-dark.png "macOS Monterey, dark") |
| **macOS Tahoe**<br>![macOS Tahoe Light](docs/assets/macos-macos-tahoe-light.png "macOS Tahoe, light") | **macOS Tahoe**<br>![macOS Tahoe Dark](docs/assets/macos-macos-tahoe-dark.png "macOS Tahoe, dark") |

### Windows

Captured on GitHub's `windows-2025` runner, Windows Server 2025 (build 26100),
which reports the same metrics, fonts and system colours as Windows 11 25H2
except the animation and drop-shadow settings, which are off on Server.

| Light | Dark |
|---|---|
| **Windows 11**<br>![Windows 11 Light](docs/assets/windows-windows-11-light.png "Windows 11, light") | **Windows 11**<br>![Windows 11 Dark](docs/assets/windows-windows-11-dark.png "Windows 11, dark") |

## Links

- [API reference on docs.rs](https://docs.rs/native-theme-egui)
- [Companion widgets: `native-theme-egui-widgets`](../native-theme-egui-widgets/README.md)
- [Showcase source](examples/showcase-egui/)
- [Mapping manifest](mapping.toml)
- [CHANGELOG](../../CHANGELOG.md)

## License

Licensed under any of

- [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0)
- [MIT License](https://opensource.org/licenses/MIT)
- [0BSD License](https://opensource.org/license/0bsd)

at your option.

This crate also includes code ported from Microsoft's Windows Terminal under
the MIT License (DirectWrite's correction of a glyph's coverage), noted in
[`NOTICE`](NOTICE), so its Cargo license expression is
`(MIT OR Apache-2.0 OR 0BSD) AND MIT`.
