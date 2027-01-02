# native-theme-gpui

Native desktop theming for [GPUI](https://gpui.rs/) +
[gpui-component](https://crates.io/crates/gpui-component) powered by
[`native-theme`](https://crates.io/crates/native-theme) — reads the live OS
theme or applies any bundled preset and palette.

![gpui theme switching](docs/assets/theme-switching.gif "Theme switching")

[What it does](#what-it-does) · [Compatibility](#compatibility) · [Quick start](#quick-start) · [Core API](#core-api) · [Geometry & variants](#geometry--variants) · [Theme-drawn widgets](#theme-drawn-widgets) · [Widget icons](#widget-icons) · [Features & backends](#features--backends) · [Common recipes](#common-recipes) · [Limits](#limits) · [Showcase & gallery](#showcase)

## What it does

`native-theme-gpui` maps a `native_theme::ResolvedTheme` into
`gpui-component` and `gpui-base` and keeps it installed across light/dark
switches:

- **All 140 `ThemeColor` fields**, including all 28 `button*` fields so buttons
  keep native solid surfaces rather than upstream's tinted house style. A
  colour the theme does not state is `gpui-component`'s own: its own value
  (`magenta`, `cyan`, and `overlay` where no scrim is stated), its own step
  over the stated colours (`muted`, as far from the window's fill toward its
  text as `gpui-component`'s own lies) or its
  own formula over them (the hover and pressed fills, the
  `_light` hues, a selected row's line, the drag and drop colours, the group
  box and description list fills).
- **Fonts, radii, focus ring, caret blink, and timings**: families,
  scaled sizes, `radius`, `window_radius`, `shadow`, `focus_ring` (with a
  `Root` plugin enforcing keyboard-only focus rings when the platform requires
  it), `scrollbar_mode`, `cursor_blink`, the three values of `TooltipDefaults`
  (show delay, grace period, move transition), and `motion.duration_fast` and
  `duration_normal` from `motion_tokens`.
- **Base layer & persistence**: writes native scrollbar geometry/colours and
  `gpui-base` splitter handle colours, and installs a global observer that
  restores private base-palette colours, uncapped `list_active` /
  `table_active` alphas, and scrollbar metrics after any `Theme::change` or
  `sync_system_appearance` rebuild.
- **Per-widget geometry & button variants** (`geometry::*`, `variants::*`):
  pure `StyleRefinement` builders for widget heights, paddings, radii, borders,
  and fonts, plus native flat/bordered/default/toolbar button variants.
- **Theme-drawn widgets** (`widgets::*`, feature `widgets`, default): native
  `Button`, `Link`, `Checkbox`, `Radio`, `RadioGroup`, `Switch`, `Slider`,
  `ProgressBar`, `Spinner`, `TabBar`, `SegmentedControl`, `TextField`,
  `DropDown`, `DateField`, `Pagination`, `Expander` and `Separator`, a code
  editor's search panel, and dialogs, sheets and toasts, built on
  `gpui-base`'s headless primitives.
- **Widget icons** (`icons::WidgetIcons`, feature `svg-rasterize`, default):
  serves the icons `gpui-component`'s widgets draw by its 108 `IconName`s from
  the theme's icon set (Lucide, Material, a freedesktop icon theme, SF Symbols on
  macOS or Segoe Fluent on Windows) in place
  of `gpui-component`'s Lucide glyphs.

`native-theme-gpui` re-exports `native-theme` as
`native_theme_gpui::native_theme`, so you don't need a separate `native-theme`
dependency in `Cargo.toml`. The [workspace README](../../README.md) shows where
each crate sits.

## Compatibility

**Required** — the versions stated in `Cargo.toml`:

| Crate | Required |
|---|---|
| `gpui-component` | =1.2.0 |
| `gpui-base` | =1.2.0 |
| `gpui` (official GPUI, named `gpui` in the manifest) | 0.3.0 |
| `gpui-kit` (GPUI as the code names it; the showcase) | =1.2.0 |
| `rust-version` | 1.100.0 |

GPUI Kit is pinned exactly, because a minor release of it changes how its
controls behave (1.2.0 made a toggle group one Tab stop, and a number field's
page keys step by ten). Every other row is a floor. Cargo
may resolve any later semver-compatible release, but only the *Verified* line
below claims the connector builds on one: patch releases of these crates have
broken it before (gpui-component 0.6.2 removed `ThemeColor::tiles`, which the
published 0.5.8 wrote).

With feature `gpui-fast`, builds on GPUI Fast (`gpui-fast`) exactly 0.1.25,
the release `gpui-kit` 1.2.0 was built with; the connector's feature pins it.

**Known limitation:** an application that also uses egui 0.38 cannot resolve
with GPUI Kit 1.2.0: `gpui_platform_web` 0.3.0, which official GPUI's platform
crate requires exactly, pins `unicode-properties` at `=0.1.3`, and egui 0.38's
`epaint` asks for 0.1.5 ([zed-industries/gpui#565](https://github.com/zed-industries/gpui/issues/565)).
Upstream's fix, PR #567, lifts it once a `gpui_platform_web` with it is
released.

**Verified** — the versions `scripts/update_compatibility.sh run` last resolved
and ran this connector's gates against:

<!-- compat:begin -->
Verified against gpui 0.3.0, gpui-macros 0.3.0, gpui-pre-macros 0.3.16, gpui_derive_refineable 0.3.0, gpui_http_client 0.3.0, gpui_platform 0.3.0, gpui_platform_apple 0.3.0, gpui_platform_linux 0.3.0, gpui_platform_macos 0.3.0, gpui_platform_windows 0.3.0, gpui_refineable 0.3.0, gpui_renderer_d3d11 0.3.0, gpui_renderer_wgpu 0.3.0, gpui_scheduler 0.3.0, gpui_shared_string 0.3.0, gpui_sum_tree 0.3.0, gpui_util 0.3.0, gpui-base 1.1.0, gpui-component 1.1.0, gpui-fast 0.1.24, gpui-fast-apple 0.1.24, gpui-fast-d3d11 0.1.24, gpui-fast-ios 0.1.24, gpui-fast-linux 0.1.24, gpui-fast-macos 0.1.24, gpui-fast-macros 0.1.24, gpui-fast-platform 0.1.24, gpui-fast-scheduler 0.1.24, gpui-fast-web 0.1.24, gpui-fast-wgpu 0.1.24, gpui-fast-windows 0.1.24, gpui-kit 1.1.0 and gpui-kit-assets 1.1.0 on 2026-12-31.
<!-- compat:end -->

Newer upstream releases are tested nightly by
`.github/workflows/dependency-canary.yml`; a break it finds is recorded in the
CHANGELOG.

## Quick start

```toml
[dependencies]
native-theme-gpui = { version = "0.8", features = ["native"] }
gpui-kit = "=1.2.0"       # or gpui-component + gpui-base + gpui directly
```

Initialize `gpui-kit`, install `WidgetIcons` (optional, for themed built-in
widget icons), and `apply` both light and dark resolved themes (the active OS
scheme last so both schemes are cached for `Theme::change`):

```rust,no_run
use gpui_kit::{App, AppContext as _, WindowOptions};
use native_theme_gpui::icons::{ThemeIcons, WidgetIcons};
use native_theme_gpui::native_theme::{Scheme, Theme};
use native_theme_gpui::{apply, display_backend};
# use gpui_kit::{Context, IntoElement, Render, Window, div};
# struct MyView;
# impl Render for MyView {
#     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
#         div()
#     }
# }

fn install(icons: &WidgetIcons, cx: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let theme = Theme::from_system_or_default();
    let mut os = theme.context().clone();
    os.display_backend = display_backend(cx);
    let light = theme.resolve(&os.clone().with_scheme(Scheme::Light));
    let dark = theme.resolve(&os.clone().with_scheme(Scheme::Dark));
    let (other, shown) = if os.scheme == Scheme::Dark {
        (&light, &dark)
    } else {
        (&dark, &light)
    };
    apply(other, cx)?;
    apply(shown, cx)?;
    icons.set_theme_icons(
        ThemeIcons::new(light.icons.set, light.icons.theme.as_deref(), dark.icons.theme.as_deref()),
        cx,
    );
    Ok(())
}

let icons = WidgetIcons::new();
gpui_kit::application()
    .with_assets(icons.assets(gpui_kit::assets::Assets))
    .run(move |cx| {
        gpui_kit::init(cx);
        icons.install(cx);
        if let Err(error) = install(&icons, cx) {
            eprintln!("the theme was not installed: {error}");
        }
        let opening = gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| MyView));
        cx.spawn(async move |_| {
            if let Err(error) = opening.await {
                eprintln!("could not open the window: {error}");
            }
        })
        .detach();
    });
```

> **Setup rules:**
> - Call `gpui_kit::init(cx)` (or `gpui_component::init`) **before** `apply`
>   and before opening a window. A window opened earlier lacks the root state
>   that hosts dialogs, sheets and notifications (its first one panics) and
>   sets the rem (its text does not scale); an `init` after `apply` switches
>   the theme to light mode and resets the scroll bar mode.
> - Open windows with `gpui_kit::open_window`: its `Root` fills the window with
>   the theme's background and draws text in the theme's font and colour. A
>   view opened with GPUI's own `cx.open_window` has no background until it
>   paints `cx.theme().background`.
> - `gpui_kit::open_window` returns a task: await it or detach it, since a
>   pending task that is dropped cancels the window. Its builder is `'static`
>   and cannot borrow locals.
> - Do not call `Theme::sync_system_appearance` right after `apply`: on Linux
>   GPUI reports a light appearance until the desktop portal answers. Call it
>   when the appearance changes, or follow the OS with `on_theme_change`.
> - `apply` returns `Unmapped`, and installs nothing, where the theme leaves a
>   value the connector installs unstated or states it in a form GPUI cannot
>   take; `Unmapped::home` names it (such as `colors.window.background`).

The theme sets the colours and the global font and radius; a widget's own
native height, padding, radius and font reach it only through the `geometry`
builder applied to it ([Geometry & variants](#geometry--variants)).

The examples name GPUI and gpui-component through gpui-kit
(`gpui_kit::Window`, `gpui_kit::component`). An application that depends on
gpui-component and GPUI directly, official GPUI as gpui-component takes it
(`gpui = "0.3.0"`), names them `gpui::…`
and `gpui_component::…`.

### Bundled preset (light + dark)

```rust,no_run
use native_theme_gpui::native_theme::{Preset, Scheme, Theme};
use native_theme_gpui::{apply, display_backend};

# fn f(cx: &mut gpui_kit::App) -> Result<(), Box<dyn std::error::Error>> {
let mut os = Theme::from_system_or_default().context().clone();
os.display_backend = display_backend(cx);
let theme = Theme::preset(Preset::Adwaita);
apply(&theme.resolve(&os.clone().with_scheme(Scheme::Light)), cx)?;
apply(&theme.resolve(&os.with_scheme(Scheme::Dark)), cx)?;
# Ok(())
# }
```

With both schemes applied, gpui-component's own `Theme::change` and
`Theme::sync_system_appearance` switch between the two native palettes, and
the connector's observer restores what a `ThemeConfig` cannot carry. With one
scheme applied, a switch to the other shows upstream's built-in light colours.
The two must be one theme's: `apply` drops the other scheme's stored theme when
a theme of another name stored it.

## Core API

- `apply(&resolved, cx)` installs a resolved theme as gpui-component's theme
  for its scheme, with its `ThemeConfig`, the base layer, the timings,
  the caret blink and the reduced-motion request; stores it; installs the
  re-apply observer once; and repaints every window. A theme carries the
  context it was resolved for: to follow a change of the context (text scale,
  display scale, contrast, motion), resolve again and `apply`.
- `to_theme(&resolved)` builds the gpui-component `Theme` alone, without
  installing it.
- The body's weight and slant, which gpui-component's `Root` sets neither of,
  are set on every window's gpui-base `Root` by a plugin `apply` registers,
  so a text that sets none of its own takes them; a `Root`'s own style wins.
  `root_text(&resolved)` gives the same refinement, for a `Root` styled
  without `apply` or made before it.
- The connector draws the theme it is given. A desktop that states another
  look for an inactive window (KDE's `window_active: false`) has it drawn
  only where the application resolves the theme for that context and calls
  `apply` when its window loses the focus, and again when it gets it back.
- `cx.native_theme()` (`ActiveNativeTheme`) is the installed `NativeTheme`:
  `resolved(cx)` is the theme stored for the mode gpui-component shows,
  `accessibility()` its context as preferences.
- `Mapped<T>` is `Result<T, Unmapped>`, which the builders, the variants and
  the widgets' looks return where the theme may leave a value unstated. Where
  the theme states nothing for a value gpui-component has one of its own for,
  gpui-component's stays.
- `to_hsla(color)` is the connector's colour conversion and
  `layer_over(base, layer)` its source-over composite, for an application that
  draws something of its own alike.

## Geometry & variants

Read the installed `ResolvedTheme` for the active colour mode via
`cx.native_theme().and_then(|t| t.resolved(cx))` (`ActiveNativeTheme`), and
apply pure `StyleRefinement` builders from `geometry::*` (returning `Mapped<T>`)
to `gpui-component` widgets:

```rust,no_run
use gpui_kit::{ParentElement, Styled, div};
use gpui_kit::component::{StyledExt, button::Button};
use native_theme_gpui::{ActiveNativeTheme, geometry};

# fn f(cx: &gpui_kit::App) {
let refined = cx
    .native_theme()
    .and_then(|theme| theme.resolved(cx))
    .and_then(|r| Some((geometry::button(r).ok()?, geometry::button_label(r).ok()?)));
let _button = match refined {
    Some((body, label)) => Button::new("save")
        .refine_style(&body)
        .child(
            div().min_w_0().whitespace_nowrap().text_ellipsis()
                .refine_style(&label)
                .child("Save"),
        )
        .accessibility_label("Save"),
    None => Button::new("save").label("Save"),
};
# }
```

The label goes in as the button's child: gpui-component sizes a `.label()` on
an inner element after the button's refinement, and `button_label` gives the
child the platform's size. Build refinements in `render`: they read the
installed theme, so they follow a light/dark switch.

Key builders in `geometry` (see the API reference on docs.rs for the full list):

- **Controls:** `button`, `button_label`, `button_disabled`, `button_checked`,
  `toggle`, `toggle_checked` (a `Toggle` that is on, disabled or not),
  `toggle_segment_checked` (one that is on in a segmented `ToggleGroup`),
  `input`, `input_height`, `input_fill`, `text_area`,
  `text_area_xsmall`, `editor`,
  `inline_code`, `blockquote`, `list_marker`, `paragraph_gap`, `input_token`, `input_token_selected`, `select`, `combobox`, `combo_box_fill`, `checkbox`, `radio`, `link`,
  `progress`, `input_group_button`.
- **Chrome & containers:** `title_bar`, `title_bar_inactive`, `toolbar`,
  `toolbar_button_rest`, `toolbar_button_checked`, `status_bar`, `list`,
  `list_item`, `list_item_selected`, `table`, `data_table_size`,
  `list_header_height`, `data_table_bordered` (whether the theme states a line
  round a list, for `DataTable::bordered`), `group_box` (the frame, the title and the content of a
  `Normal` `GroupBox`), `group_box_content` (a card's look), `sidebar` (its
  width), `calendar` (its box on a page), `tag`, `status_tag`, `accordion`, `accordion_title`,
  `accordion_hover`, `accordion_content`, `scrollbar_gutter`.
- **Overlays & layout:** `dialog`, `dialog_max_width`, `dialog_entrance`,
  `dialog_placement`, `dialog_footer`, `dialog_title`, `dialog_description`, `popover`, `tooltip`,
  `tooltip_content`, `menu_item`, `spinner_size`, `icon_size_*`, `widget_gap`,
  `container_margin`, `window_margin`, `section_gap`.

Where the theme places the window's icon in the title bar (kde-breeze's
`window.window_icon_rule`, KWin's Breeze decoration), `icons::window_icon`
gives the element to put before the title in `widgets::TitleBar` (after it from right to
left in the title bar's direction, `ThemeContext::title_bar_direction`), the two in one child
as high as the bar, which spreads its children; from the application's icon
converted once with `icons::WindowIcon::new`, from its theme icon with
`WindowIcon::named` (a monochrome one drawn in `window.caption_icon(WindowIcon).color`,
the inactive window's from the theme resolved for one), or the rule's own for a window
with none, `WindowIcon::fallback` (`wayland`, under the freedesktop set
alone); `geometry::title_bar` then states no leading padding, and gives the bar
`window.title_bar(normal).min_size[1]` as its height where the theme states it. Under that
rule's `KWinDecoration` `geometry::title_bar` fills the bar
flat with `window.title_bar(normal).fill`, as KWin's Breeze decoration fills it (kde-more.md
K1037), in place of gpui-component's gradient. A window that is not the active one takes
`geometry::title_bar` of the theme resolved for an inactive window, refined by
`geometry::title_bar_inactive`, which draws gpui-component's gradient from that theme's fill
under any other rule, and gives the line along the bar's foot that theme's frame line, so that
no active value lies on its bar; 0.8.2's order, `geometry::title_bar` of the installed theme
and then `geometry::title_bar_inactive`, draws the same colours, gpui-component's own where the
inactive theme leaves a value unstated. The
client frame gpui-component draws round a client-decorated window keeps the installed theme's
line in an inactive window, as it reads the one installed `window_border`, which knows no
window's activation (`[toolkit]`), and in a tiled one, whose own line (`window.tiled.line`)
`widgets::tiled_line_unmapped` then names. Where the theme leaves the title bar's fill, the title's
colour or the window's frame line unstated (a scheme colour the reader could not read), the
bar keeps gpui-component's own there, the other values drawn as stated, and
`geometry::title_bar_unmapped` and `geometry::title_bar_inactive_unmapped` name what is left
so. `widgets::MenuBar::inactive` gives the menu bar the theme resolved for an inactive window
too, and a title whose colour the theme leaves unstated is lettered in the colour it
inherits, which `widgets::menu_bar_title_unmapped` names. Where the theme
states `window.tools_area_placement` (Qt's `QMainWindow`), the application
draws `window.tools_area` behind and under its top bars: the showcase's
`chrome::tools_area` shows how, drawing no fill and no line the theme leaves
unstated (a scheme colour the reader could not read), with nothing in their place.

Single-line controls (`button`, `input`, `select`, `combobox`, `menu_item`,
`list_item`) take the theme's stated height at `text_scale <= 1.0` and grow
around scaled text when `text_scale > 1.0`, a button at every scale. A button's, a field's and a combo
box's is a least height: where the theme states the text's line, the vertical
padding and the stroke, and they come to more, that sum is the height (KDE's
field, 28 at least, is 32 at its 10 pt font). A text is laid at the line its
style states, in logical pixels (KDE states Qt's whole-pixel text line: a list
row is its label's 18 and its padding, 24), else at
`typography.line_height_multiplier` times its size. gpui lays a line and a
box edge on whole device pixels, where Qt keeps whole logical pixels: under
kde-breeze, measured, a body line of 18 is 17.6 at a display scale of 1.25,
a first title's 25 is 24.8 at 1.25 and 24.67 at 1.5, and a list row of 24 is
23.33 at 1.5; at 1 and 2 each is exact. A text's width is its shaped
advance rounded up to a whole logical pixel, then to a whole device pixel,
and what follows it starts at that edge, so a label and the boxes after it
stand up to a pixel from where its fractional advance would put them; no
element built from gpui's keeps the fraction. A combo box's margin (`select`,
`combobox`; KDE's 1 a side) and its least height are each laid on a device
pixel before layout, halves toward zero, so at 1.25 and 1.5 its box stands up
to one and a half device pixels from KDE's fractional height (measured: 31.2
for 32 at 1.25, 34 for 35 at 1.5). For a `Textarea`, gpui-component's
multi-line field (its `Input::new` takes a single-line state alone), use
`text_area`, which sets no height. It pads the root by what is left of each
stated side once the editor's own padding at `Size::Medium`, the
`Textarea`'s default, is taken off (10 across, 8 down); a stated side below it
stays the editor's. For a `Textarea` sized `with_size(Size::XSmall)`, as
`widgets::TextField::area` sizes it, use `text_area_xsmall`, which takes off
that size's 4 across and 0 down instead; `TextField::area` also draws a side
stated below 4 where it is stated. To fix its height, call
`Styled::h(area, height)` after the builder, fully qualified (`area.h(..)` is
`Textarea::h`, which upstream applies before the refinement).

Text sizes are the resolved theme's, already scaled by its text scale; widths,
paddings, radii and icon sizes are not scaled, as in the platform toolkits. A
builder pads only the sides the theme states, leaving the widget's own padding
on the others.

### Native button variants

`variants::*` replaces upstream button tokens that would otherwise pull
unrelated colours:

- `variants::ghost_button(r, cx)` for flat buttons, which upstream hovers in
  `accent` (a `.ghost()` button) or `muted` (an `InputGroupButton`): the
  platform's button hover and pressed colours, edged in the flat button's
  hovered outline and lettered in its hovered label where the theme states
  them. Refine it after
  `geometry::button` with `geometry::ghost_button_rest` (or
  `ghost_button_rest_own_padding` for a button that keeps the toolkit's
  padding), which hides the edge at rest.
- `variants::bordered_button(r, cx)`: the platform's hover and press border
  (KDE Breeze's highlight), and its hovered label where the theme states one;
  `None` where the theme states no hovered border. Its rest fill
  is a fifth of its border colour, so give an unselected button
  `.bg(cx.theme().button)` after `geometry::button`.
- `variants::default_button(r, cx)` with `geometry::default_button_rest(r)`
  after `geometry::button`: a dialog's default button where the theme gives it
  a look of its own (KDE's tinted fill and frame), with the default button's
  own hovered label where the theme states one; both `None` where it does
  not, and the button is `.primary()`.
- `variants::toolbar_button(r, cx)`: the platform's toolbar button states,
  its hovered label among them. Add
  it with `Toolbar::content`, not `child` (which turns it into a compact
  ghost), refine it with `geometry::toolbar_button_rest`, and a checked one
  after that with `geometry::toolbar_button_checked`. Wrap each tool button
  (not a spacer or a field, whose growth along the row the wrapper would
  take away) in a `widgets::ToolbarItem`, and give each `ToolbarGroup` round
  them, a nested one too, `.self_stretch()`: it
  places the item in the row as Qt places a tool button, its top half the
  spare room rounded down to a whole logical pixel, where the `Toolbar`
  alone centres it on the half pixel, a device pixel higher than KDE's at
  scale 2 where the spare room is odd (kde-more.md K266).
- `variants::switch_color(r)`: the platform's checked track for
  gpui-component's `Switch::color` (`widgets::Switch` draws it itself). The
  label's side is the application's to set, with gpui-component's
  `Switch::label_side` from `switch.label_side` (`Side::Left` for `Leading`,
  `Side::Right` for `Trailing`); `widgets::Switch` does it itself.

Buttons gpui-component builds inside its own widgets take no look from
outside. The theme-drawn widgets stand in for those widgets:
`widgets::open_dialog` for a dialog's close button, `widgets::DateField` for
a calendar's arrows, `widgets::Pagination` for page buttons, `widgets::TabBar`
for the tab bar, `widgets::CodeEditor` for an editor's search panel. A dock's
small buttons stay gpui-component's (see [Limits](#limits)).

```rust,no_run
use gpui_kit::component::IconName;
use gpui_kit::component::StyledExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use native_theme_gpui::{ActiveNativeTheme as _, Mapped, geometry, variants};

# fn f(cx: &gpui_kit::App) -> Mapped<()> {
if let Some(r) = cx.native_theme().and_then(|theme| theme.resolved(cx)) {
    let _close = Button::new("close")
        .icon(IconName::Close)
        .custom(variants::ghost_button(r, cx)?)
        .refine_style(&geometry::button(r)?)
        .refine_style(&geometry::ghost_button_rest(r)?);
}
# Ok(())
# }
```

## Theme-drawn widgets

With feature `widgets` (default), `native_theme_gpui::widgets` renders native
controls on `gpui-base`'s headless primitives (automatically following mode
switches, RTL `LayoutDirection`, and theme focus rings, and falling back to
`gpui-component` if no native theme is installed). What the theme leaves
unstated on a part is drawn as gpui-component draws it: the shadow of a menu, a
drop-down's list, a tooltip, a toast, a dialog or a sheet, the height of a
menu's row, the corners of a highlighted row or day and of a scroll bar's
handle, a table header's lines and the icon of a column that can be sorted, and
the colours of a `Destructive`, an `Outlined` or a `Link` button. A property the
theme states as none stays none, but for an `Outlined` button's line, which is
gpui-component's where the theme's cannot be seen:

| Widget | Replaces `gpui-component` hardcoded look with |
|---|---|
| `Button`, `ButtonIcon` | `button.body`, `button.label` and `button.icon` (or `toolbar.button*`) at each state of its variant: the body drawn by a `PartFrame`, a primary, flat or link button with its own line or none; a toggled button drawn checked that still answers the pointer; the icon at `button.icon`'s size, `icon_text_gap` before the label; a disabled one's body, label and icon each faded once by `button.disabled_opacity` where the theme states them no disabled look, the label and the icon with an opaque body as one; a loading one with the theme's `Spinner` in the icon's place and colour, inert and faded to 0.8 as gpui-component's; the theme's focus ring, kept until the focus moves, faded with a button disabled meanwhile; the tooltip as its description, or its name with no label; a toolbar button that takes no focus, or takes it by the Tab key and not by a press, where `toolbar.button_focus` says so, a toolbar's text-only button drawn as a push button where `toolbar.text_button_as_push_button` is true (GN-51), one that shows a text in `toolbar.text_button_stroke`'s line in each state `toolbar.button` states none for, one showing its icon alone `toolbar.image_button_width` wide where stated, the icon in its middle (MAC-60.59), and `toolbar.button(NONE).margin` round its box, part of the button (a dialog's close button keeps its stated place); with a `Menu` opened under it at a press (`Button::menu`), down while that is open |
| `ToolbarItem` | gpui-component's `Toolbar`'s centring of an item: the item placed in the bar's row as Qt places a tool button, its own height kept, its top half the spare room rounded down to a whole logical pixel |
| `Menu`, `MenuBuilder`, `MenuItem`, `MenuBar`, `ContextMenuExt` | `menu.panel` and rows of `menu.item`, `item_label`, `shortcut` and `icon` per state, a label too long for a row of exact height (`menu.item`'s `max_size`), or for a panel as wide as gpui-component's greatest (31.25 rem) where the theme states no `menu.width_columns`, cut with an ellipsis, separators, section headings, check boxes and radio buttons in a column of their own, their check `menu.check_shape`, else `marks.check`, a mark without a box as `menu.check` states it and in the row's text colour where it states none, and submenus, their arrow `menu.submenu_arrow_shape`, else `marks.arrow`, opening after `timings.menu_hover_open_ms`; one cut to the window with scrollers that go on a step each `menu.scroll_step_ms`, or page keys that scroll it by `menu.page_scroll` of its view, where the theme states them; titles in `menu_bar.*` that open such menus; and one at the pointer on a right click (`native_context_menu`). Keys as `QMenu`'s and `QMenuBar`'s; with `mnemonics`, labels read as Qt reads `&File` and their letters as KDE's keys |
| `Link` | `link.label` at rest, hovered, pressed and disabled: colour, underline (or none) and font, at its stated line; a Tab stop that Enter and a click activate, opening its `href`, ringed by the theme's focus ring after a key |
| `Checkbox`, `Radio`, `RadioGroup` | Theme indicator size, state fills/strokes, the theme's check and half-checked marks (`Marks`) drawn along their line over the indicator's `transition`, or a check alone over `checkbox.check_reveal_transition`, the line under the pointer over the whole row (under `button.interaction` `QAbstractButton` a check box's indicator and text alone, the row past its text neither hovered nor toggled, K1072), exact radio dot diameter growing over the dot's `transition`, and the focus where the theme states it: a ring round the indicator (`checkbox.indicator`, `radio.indicator`), a ring round the indicator with its label or a line under the label (`checkbox.container`, `radio.container`; `CheckboxLook::focus_unmapped` and `radio_focus_unmapped` name one it cannot draw, a fill) |
| `Switch` | Theme track & thumb dimensions, corners, state fills, label side, gap stretching, the marks of on and off (`on_mark`, `off_mark`) where `show_state_glyphs` asks for them, the focus ring round the track, or round the track and the label where `switch.container` states a focus, the thumb sliding over its `transition`, and the track's colour going over its own, that of the state it goes to |
| `Slider` | Theme rail/active/thumb sizes, across at least `slider.container`'s `min_size` with the rail and the thumb in the middle of it, fills, rest/hover/focus thumb outlines, horizontal or vertical axis, the dot of `slider.thumb_dot` in the thumb at each state's size where the theme states one, the focus ring round the thumb, and round the whole slider where the theme states one for `slider.container`, tick marks at the values the application names (`Slider::ticks`), Page Up / Page Down, `SetValue` from assistive technology, and `Release` after a key's `Change`; under `slider.interaction` `QSlider` the wheel and the presses as Qt's `QSlider` takes them, under `GtkScale` these and the keys as GTK's does (Limits) |
| `ProgressBar` | Theme track/fill height, minimum width, corners, border, indeterminate sweep or the theme's moving stripes (against the reading direction where the theme states `indeterminate_reversed`, kde-breeze where Breeze's step moves them more than half a pair a frame, K532; still at a period of 0, and under reduced motion unless the theme states `indeterminate_ignores_motion`, as kde-breeze does: Breeze's stripes move with its animations off, K56, K110), and a known value that jumps where its `transition` is 0; a fill at least `progress_bar.fill`'s stated width long, at 0 and where a busy one rests at an end (`indeterminate_rest_ms`) too; with `show_value` the percent beside the groove in `progress_bar.label`, `label_gap` after it and `label_end_inset` before the bar's end, in room for "100%", or above the groove by `label_gap` where `label_layout` is `GtkProgressBar`, none on a loading bar; `disabled` asks its parts with `DISABLED` and fades each once by `colors.disabled_opacity` where the theme states it no disabled look, the fill and the lines over the window's background, so the groove does not show through them, or over the colour the bar stands on where the application names it (`ProgressBar::backdrop`: a card's, a dialog's, which no theme can tell) |
| `Spinner` | The theme's kind: the icon set's busy icon turned once per period in the theme's square, or the animated loading indicator (or themed 240° arc when absent), sized per `Size` from `min_diameter` to `max_diameter`, centred in a larger place, its arc's stroke `spinner.stroke_at` that size; `running(false)` fades it out over `spinner.fade` and `running(true)` in, its room kept, as Kirigami's busy indicator (K68), one first drawn appearing at once |
| `TabBar`, `Tab` | Theme bar/tab fills, hover states fading over their `transition`, selected outline (below scale 1, where it is open at its bottom as kde-breeze's, the selected tab as Breeze's Qt paints it: one path whose foot lies below the bar, its line's band on the bar's last device row, K440), outward WinUI 3 folder-tab corners, a tab's `margin` as paint alone (its box and those corners drawn off its place, its label where it was), the indicator line on every tab whose `tab.indicator` states a fill for its own state (adwaita's hovered and pressed tabs, GN-78), the line between two tabs where `tab.separator` states a fill for the flags of both, without a `tab.layout` the bar's line whole under every tab but the selected one, the bottom side of `tab.bar`'s stroke where stated, else gpui-component's, and scroll tracking; the focused tab's ring inside its edge, or the line under its label's box centred in the tab inside its padding where the theme states an underline (KDE's), whose tabs Left, Right, Home and End then also select; `disabled` as a whole; under `tab.layout` `GtkNotebook` (adwaita, GN-46, GN-77) the bar's stroke along its whole bottom under the tabs and, where they overflow, a scroll button at each end with only whole tabs between them, widened, the strip moving by whole tabs only to show a current tab it hid; under `tab.interaction` `GtkNotebook` (GN-81) a press on a scroll button steps one tab, never going round, and repeats while held, a right press goes to the end tab, every press focuses the notebook, and Left, Right, Ctrl+Page Up / Page Down (going round), Home and End choose the tab |
| `SegmentedControl`, `Segment` | `segmented_control.segment` per state and position as a `PartFrame`, its `margin` as paint alone, the track only where stated, the line between segments as high as `segmented_control.separator` states, in the middle of the gap and by the states of both its neighbours, the line along a segment's foot where `segmented_control.indicator` states a fill for its state, `segment_gap` (an overlap paints the highlighted segment last), right to left mirrored |
| `TextField` | gpui-component's `Input`, `Textarea` and gpui-base's `NumberInput` framed by `input.field` / `text_area.field` at rest, hovered, focused and disabled as a `PartFrame`, ringed where the theme rings a focused field; the text, placeholder, selected text, caret and a misspelled word's wave in the theme's colours; no caret in a focused read-only field where `caret.shown_in_read_only` is false (the application's `Input::readonly`); where `input.caret_typing` is `SolidUntilRelease`, a single-line field's caret kept shown while keys come and its blink started again, shown, at each key's release; a caret of the field's own where the theme states one gpui-base cannot draw, another width than 1 px (`caret.width`), a fade (`caret.fade_ms`), two unequal blink times or a blink that answers keys as GTK's do (`Unaffected`: a letter leaves it alone, an arrow starts it again; `RestartsAtKey`: every key does; the next fade then a whole cycle less one fade later; under both a press of the pointer leaves its phase and puts its end off), which stays shown after `caret.blink_timeout_ms` and answers typing by `input.caret_typing` or `text_area.caret_typing`; a disabled field's frame, text, placeholder, decorations and arrows each faded once by `disabled_opacity` where the theme states them no disabled look; the number field's step arrows `marks.arrow` in `input.step_arrow`'s colours, placed by `input.step_buttons`: one above the other in a `Column`, beside each other with a minus and a plus in a `Row`, each on `input.step_button`'s box, named by `TextField::step_button_unmapped` where gpui cannot draw it |
| `TextField::time` | gpui-base's `TimeField` in the single-line field's frame, its figures all of one width |
| `TextField::number_field`, `NumberFieldState` | KDE's spin box over the number field's frame: typed text judged as Qt's `QSpinBox` and `QDoubleSpinBox` judge it (refused text keeps the text and the caret; unfinished text gives way to the number on Enter, the loss of the focus and a step; white space at the ends dropped; the decimal separator typed on the separator steps over it; the application's decimal and group separators); a step selects the number; Page Up and Page Down are ten steps, and under Qt's `input.interaction` so is a step with Control (Command on macOS); under `GtkEntry` (adwaita) any text may be typed and is read at Enter, at a step and as the focus leaves, the number it begins with, else 0, brought into the range (GN-89.30), a step leaves the caret before the number, Control with Page Up or Page Down and a secondary click on an arrow go to the range's ends, and a middle press is ten steps (GN-89.27 to GN-89.29); under `WinUiTextBox` (windows-11) Page Up and Page Down move it by `NumberFieldState::large_step`, 10 unless set, and an emptied field holds no number, which `value()` and `NumberFieldEvent::Change` tell as `None` (windows.md E62, E64); a held arrow repeats by `timings.spin_repeat_delay_ms` and `spin_repeat_interval_ms`; the arrows are drawn at their bound by the number, not the text; a focus by Tab selects the number; the wheel steps where `input.wheel_steps` is true, a part of a notch stepping by none and a touchpad's scroll in pixels never (K1081); Escape goes on to the window; a number, range or step that is not finite and a separator that is a digit, a sign, `e` or `E`, or a decimal one that is white space, are refused and reported by `NumberFieldState::fault` (white space such as U+00A0 may group digits) |
| `DropDown`, `DropDownState` | `combo_box.field`, `label` and `chevron` at each state, the arrow from `combo_box.chevron_shape`, else `marks.arrow`, in the middle of the box `combo_box.arrow_button` where that is stated; the list in `combo_box.list` with rows of `combo_box.item`, the selected one's bar of `combo_box.selection_indicator`, fading in, and out over `combo_box.list_exit_transition`; the keys of KDE's combo box, closed and open; one value or several, searched or not, a match set on `colors.find_highlight` (`match_highlighted`); the open list at most as high as `combo_box.list`'s `max_size`; where `combo_box.item_check_placement` states a place, the chosen row's mark there, `marks.check` as `combo_box.item_check` states it; an icon before a row's text by `row_icon`, in `combo_box.item_icon` with `combo_box.item_icon_text_gap` and `combo_box.item_icon_room`. What a theme that states `combo_box.item` leaves of its rows' text to gpui-component is named by `drop_down_rows_unmapped` |
| `EditableDropDown` | A `TextField` over the application's `InputState`, its corners `combo_box.edit_field`'s where the theme states them, else `combo_box.field`'s, which the box behind the arrow takes at the field's end where it states none and the rings where they state none, with the list's arrow, `combo_box.edit_chevron`, at its end: in its own column where the theme states `combo_box.arrow_area_width`, else as far inside the field as a `DropDown`'s, on the box of `combo_box.edit_arrow_button` at the field's end where that is stated, else of `combo_box.arrow_button`; where the theme states `combo_box.edit_arrow_focus` the arrow and the text have a ring each (`combo_box.edit_focus`), none while the list is open; as large and in the colour of a `DropDown`'s where `edit_chevron` states no size or no colour; an icon before a row's text by `row_icon`, as a `DropDown`'s |
| `ColorField` | KDE's colour combo box over the application's own colours, its rows a list's (`list.highlight`, `list.item_label`) round the colours' boxes of `combo_box.swatch`, the chosen one's bar of `combo_box.selection_indicator`; a `ColorChoice::custom` row asks the application for a colour of the user's own, as the field has no picker (gpui-component's `ColorSelect` has one, in its own frame) |
| `DateField`, `DateLocale`, `DateWords` | The drop-down's trigger and, open, a calendar of `calendar.*`, `list.item_label` and `list.highlight` in `calendar.popup`, or in `menu.panel` where the theme states none, its weekday names, other months' days and today KDE's date picker's where `calendar.table_placement` is `KDateTable` and gpui-component's calendar's elsewhere: the month's and the year's button and the arrows, the grid with today, the chosen day, the free days and the days that may not be chosen (`calendar.refused_day_fill`, and `calendar.refused_day_strike`'s line over them, on today in its number's colour), the weekdays' names as `calendar.weekday_label` letters them where no `calendar.table_placement` is stated, each day's box and number as `calendar.day` and `calendar.day_label` state them for a day of the month, today and another month's day, and below it today's button, a field to type the date in and the year's weeks, and where the theme states `calendar.popup_date_actions` a menu's separator and rows of dates counted from today; the controls of each row `layout.widget_gap` apart where the theme states no `KDateTable`; its content scrolls in a window lower than it is; dates are `jiff::civil::Date` (jiff 1) |
| `Pagination` | Flat `Button`s for the pages, the current one checked, and a menu of the pages a gap stands for |
| `group_box_mnemonic` | gpui-component's `GroupBox` in `geometry::group_box`'s styles (`group_box.*`, the title inside the frame or on it as `group_box.title_placement` says), at rest or disabled, its title read with mnemonics: Alt and the letter give the focus to the first Tab stop in it |
| `CodeEditor`, `SearchWords` | An `Editor`'s search panel: `TextField`s and flat `Button`s over gpui-base's search session, opened by the editor's own keys in place of gpui-component's panel, with every option that one has |
| `open_dialog`, `open_sheet`, `show_toast` | Overlays from `dialog.*` (panel, title, body, the buttons' order and icons, how they share or leave a row too narrow for them (`dialog.button_row_shares`, `dialog.button_row_stacks`), the equal shares a theme may divide the row into at every width, a button that needs more having it, the column more than `dialog.button_row_max` buttons stand in, `dialog.button_stack_gap` apart, in a column of three or more `dialog.button_stack_cancel_gap` before the rejecting one, what `dialog.button` states of their own look, where the title and the text stand (`dialog.text_align`), the title's gap before the close button, scrim, place, entrance and exit, the fill of `dialog.button_row` under the buttons, `dialog.area_line` where and while `dialog.area_line_placement` says, with `dialog.area_line_shade` on the one over the buttons), `card.container` over `colors.window.background` (a sheet) and `popover.panel` with `popover.text` (a toast), shown over the window; a dialog keeps the focus within |
| `Popover` | `popover.panel` with `popover.text` on gpui-base's popover, fading in over the panel's `transition` and out over `popover.exit_transition`, at its full size on both ways (Limits, an overlay's growth), hearing nothing on its way out; on the other side of its trigger where the window has room there alone; where `popover.arrow` states its least width and height, a triangle as wide at the panel and as high, in its fill or the panel's, its sides in its stroke, its tip on the trigger's edge at the trigger's middle, clear of the panel's round corners, and none where the panel lies over the trigger |
| `Message` | `message.container`, `message.label` and the theme's own icon of the status kind, in its own colours, or in `message.icon`'s where the theme draws it in one, at `message.icon`'s size, with the symbol a set lays on it (Windows' disc) in `message.symbol`'s size and colour, where an `Alert` draws an icon in one colour; an optional title and close button, the title and the text where `message.label_align` says between the icon and the button |
| `Tag` | `tag.container` and `tag.label` at rest, hovered, pressed and chosen (`Tag::selected`), a Tab stop with `Tag::on_click`, and a button that takes it away with `Tag::on_remove`; a tag that answers nothing is gpui-component's with `geometry::tag`, one of a status `geometry::status_tag` |
| `Badge` | `badge.container` and `badge.label` of a status kind, by itself or counting at the corner of its children; one line high |
| `Breadcrumb`, `BreadcrumbItem` | `breadcrumb.container` as one bar that answers the pointer, its items `breadcrumb.item` and `item_label` at each state, the last at `SELECTED`, with `marks.arrow` in `arrow_room` between two; each item with a handler is a link that Enter activates |
| `Sidebar`, `SidebarItem` | `sidebar.container` with its line on the edge towards the content alone, or on the sides the theme states one by one, `sidebar.item`, `item_label` and `item_icon` at each state (`SELECTED`, and `UNFOCUSED_VIEW` without the focus), the bar of `selection_indicator` at the chosen item's start, sections under `section_header`; what the theme leaves unstated of the panel or of an item at rest is gpui-component's (its fill, line, row height and paddings), and only where it states neither in any state is the whole gpui-component's own `Sidebar`; one Tab stop, its keys gpui-component's `SidebarMenu`'s but where the theme states `sidebar.interaction`: there Up, Down, Home and End choose the item they reach, Page Up and Page Down, with Control too, the item the whole rows it shows less one away, as KDE's page list (probe Q1, K469; probe Q6, K506, K507: none with one whole row and a part, one with less than one whole row, an item taller than the view then shown from its top), Left and Right, with Control too, do nothing and go nowhere else (K468), and Enter and Space choose the current one, Control with Space or with a press on the current item leaving it current and drawn unselected; while it has the focus `item_focus` round the current item, as a list's current row, which `kde-breeze` states on an unselected item alone (K278); after a key the focus ring round the current item, `sidebar.item`'s own where the theme states one for it; a press on an item scrolls nothing, and the double-click interval and 100 ms later the item then current is scrolled whole, a key, a scroll or a double click in between ending the wait, as KDE's page list waits (probe Q1, K465, K466); a right or a middle press chooses the item at the press as a list's, the handler told a click of that button (K467), each press of any button starting the wait anew and pairing into a double click only with the press just before it, the press after a pair a first press (probe Q10, K537; probe Q11, K549); a double click chooses nothing again, so Control and a double click on the current item turn it over once (K446, K554), and of the right or the middle button leaves the wait the first press started (K552); a press on no item gives the side bar the focus and changes nothing else (K538, K539); `disabled` as a whole or item by item, a disabled item passed over by the keys; an item's own context menu (`SidebarItem::context_menu`) at a right press and at Shift+F10, under GNOME's at the Menu key too, there the chosen item's (gnome-rows.md GN-89.14) |
| `Separator` | Theme `separator.thickness` (≥ 1 device px) and `separator.color`; a vertical one as tall as its row |
| `TitleBar`, `CaptionLabels` | gpui-component's `TitleBar` with the window's caption buttons as `window.caption_layout` lays them, in the title bar's direction (`ThemeContext::title_bar_direction`; from right to left close the leftmost, kde-more.md K915, K972): on Linux in a window that draws its own decoration, gpui-component's controls off and the bar's own drawn, each where the window supports it, calling gpui's minimise, zoom or close, at `window.caption_button` and `window.caption_icon` where stated (under `window.window_icon_rule` `KWinDecoration` a hovered or pressed state whose fill is unstated drawn as the button at rest, elsewhere gpui-component's look where not; in an inactive window the looks of the theme given to `TitleBar::inactive`, kde-more.md K1125). Pass the system's colours the theme was resolved from to `TitleBar::system_colors` (KDE: `SystemOverrides::colors_for` the theme's scheme and contrast): where the scheme's title text is one KWin reads as invalid (`OsColors::kde_title_text_invalid`) the bar draws no minimize, maximize or restore glyph and the close glyph only in a state whose colour the theme states, as KWin draws them (kde-more.md K1235, K1242); without them every glyph is drawn. In a full-screen window it draws nothing, its children included, where the theme states `window.fullscreen_title_bar` `false` (`kde-breeze`, K107). The title given to `TitleBar::title` stands at the leading end, in the middle of the bar or at the trailing end as `window.title_align` states; where the theme states none it is a child as the others. In an inactive window the other children are drawn at `window.inactive_content_opacity` where the theme states it, the title and the buttons not. Under a theme with no layout, gpui-component's bar and controls |
| `PartFrame`, `FrameParts` | A part's box as stated: its shadow layers (cut out of the box, CSS's exact blur), fill, line inside the box or per side, the fill ending where its alignment says, inner shadows, opacity; rest, hovered and pressed looks mixed over the stated `transition`; a panel fading in |
| `Mark` | A theme's check mark, half-checked mark or arrow (`Marks`), turned to each side and mirrored right to left |
| `Tooltip`, `hosted_tooltip` | `tooltip.panel` drawn by a `PartFrame` with `tooltip.text` in it, for gpui's `.tooltip()`; `hosted_tooltip(element, text, window, cx)` gives any element with an id one at the theme's times (`timings.tooltip_*`, the sooner next one counted from where `tooltip_reshow_from` says), fading in and out as stated, closed by a press, a key, the wheel, the focus or the window going inactive as `tooltip.dismissal` says: `QToolTip` (K930, K974, K1284), `GtkTooltip` (GN-92.19 to GN-92.21) or `WinUiToolTip` (W-125, W-126), the innermost control's under the pointer, its text as the element's description unless `aria_description` is called after it, and `Button::tooltip` uses it |
| `h_resizable`, `v_resizable`, `splitter_handle`, `DockSkin` | `splitter.handle` at rest, under the pointer and held, `splitter.divider_width` thick, with `splitter.grip` over its middle where the theme states a fill for it, in gpui-base's resize handles and a dock's splits; the pointer takes a handle in gpui-base's band of 9, or in a wider `splitter.grab_width`, and `splitter_unmapped` names a narrower one, or a grip stated in a form that is not drawn |
| `Expander`, `ExpanderItem` | `expander.*` on gpui-base's accordion parts: the title row `expander.header` at rest, hovered and pressed, at least its stated height and growing with its text, its padding, the arrow `expander.arrow_shape`, else `marks.arrow`, at `expander.arrow` on its `arrow_side`, in the middle of the box `expander.arrow_button` where that states a size, `arrow_gap` from the title, the content `content_indent` in, or where `expander.content` is stated in its box, from the title row to the frame's line and rounded below as the frame, each item framed, all in one frame or none by `frame_enabled`, a title row rounded where it meets the frame's corners; each title row a Tab stop that Space and Enter turn, as KDE's `KCollapsibleGroupBox`, ringed by `expander.header(FOCUSED).focus` where stated (`ExpanderLook::ring_unmapped` names it where not); `disabled` as a whole, but for what its items hold |
| `ScrollBar`, `ScrollBars`, `scroll_area`, `WheelChain` | `scrollbar.track` and `scrollbar.thumb` per orientation and state (the track's line per side, its painted width `scrollbar.track_painted_width` in the middle of its own where stated narrower, the handle's pen and corners, the pointer on the bar, a view without the focus), the widths of both by state, gone to over the part's `transition`, as is a floating track's look (GNOME's trough under the pointer); the handle as far from the view's edge as its `margin` on that side states (the left one right to left), gone to with its width, in the middle of the track where the theme states none; the groove as far inside the two ends of its view as the track's `margin` there states, the handle running within it less the track's `padding` there, the pointer's bar whole (gpui-base's own `Scrollbar` takes no such lengths: its groove and its handle's run reach both ends); the handle at its full share and at least `min_thumb_length`, its own `margin` at its two ends counted in and not drawn, a press in it on the handle, a strip beside the content where the bar does not float, what shows one that floats as `scrollbar.reveal` states it and how long (`timings.scrollbar_auto_hide_ms`), coming and going over `scrollbar.reveal_transition` and `scrollbar.hide_transition`, at once where the theme states only what shows it, `layout.overscroll`, `layout.scroll_chaining` and, in a `scroll_area`, `layout.scroll_edge_fade`; told its view by `of_view`, a bar is drawn focused with it and a press on the bar gives the view the focus; `disabled` with its view |
| `diff_sized` | gpui-component's `Diff` with its code at `typography.monospace`'s size, which the `Diff` alone multiplies by the window's rem over 16; its headers and line numbers are then as large as gpui-component draws them at a rem of 16 px |
| `TableSource`, `TableMirror`, `TableCx`, `TablePlace` | A `DataTable`'s columns laid from the right right to left: the application's table asked by its own columns, a column resized from its left edge (under `list.header_line_placement` `AliasedClipped` by the pointer's rounded places in the header, K1118), the widths, the selection and the sort kept across a change of direction, the table at the room's right with `list.header_rest` and its separator in the header's empty area (kde-more.md K246, K256); in a place, a table that selects cells or rows keeps a current cell, moved by the keys and Tab, framed in `list.item_focus`, its disabled rows (`TableSource::row_disabled`) stepped over and drawn disabled (K271, K273 to K277) |
| `CurrentItem`, `CurrentKey`, `CurrentView`, `CurrentAct` | A view's current item apart from its selection, as a Qt view keeps its current index: made current by the focus, a choice and the keys, kept when its selection is cleared, disabled rows stepped over (`CurrentItem::key_skipping`), rows inserted and removed followed (`CurrentItem::inserted`, `CurrentItem::removed_skipping`) (kde-more.md K271, K273 to K277) |
| `ItemSelection`, `SelectionMode`, `SelectionUnit`, `RowSelection` | The selected rows, columns or cells of a view, kept as a Qt item view keeps them in its selection mode (one, several, a run, each turned over by a click, none) from the presses, the headers' sections and the keys, with Shift from an anchor and with Control, and followed through rows inserted, removed and reordered; `TableSource::selection_mode` has a `TableMirror` keep one for its table, `RowSelection` is a list's or a tree's with its current row (kde-more.md K1172, K1173, K1182 to K1184, K1258 to K1279) |
| `SelectingList`, `SelectingListDelegate`, `SelectRow`, `SelectingTree`, `TreePlace`, `TreeArrow`, `TreeSelection` | gpui-component's `List` and `Tree` selecting by a `RowSelection` as the item views of the toolkit do whose `list.interaction` the theme states, a list's rows counted through all its sections, a tree's by its items as folders open and close; elsewhere each as it selects itself. A tree's rows lay `tree.*` themselves: the indentation, the arrow, whose box turns the folder when `tree.toggles_at_press` says, `tree.highlight` and `tree.selection_indicator` where they differ from a list's, the branch lines, and the sliding of a folder's rows (`tree.rows_transition`), mirrored right to left. An application's own lead is `SelectingTree::own_lead` with a `TreeArrow`; gpui-component's own `Tree` takes the look by `ListRow::tree` and a `TreePlace` |
| `KeyMenuPlace`, `KeyMenuSlot` | Where the Menu key opens a table's, a list's or a tree's context menu under Qt's item views, the current item's centre, else the view's middle (`TableSource::menu_key`, `SelectingListDelegate::menu_key`, `SelectingTree::menu_key`), and `NativeContextMenu::key_menu`'s menu opened there (kde-more.md K1185, K1186, K1218 to K1223) |
| `ViewFrame` | `list.container` round a list, a table or a tree and its scroll bars: the fill, the line hovered and focused by the theme's fades or transition, the padding, and the theme's focus indicator where it states no focused line; where it states a focus for `list.row` and a `list.interaction`, the view's current row has that ring and the frame only one of its own |

```rust,no_run
use gpui_kit::SharedString;
use native_theme_gpui::native_theme::icons::IconSet;
use native_theme_gpui::widgets::{Checkbox, Separator, Spinner, Tab, TabBar};

# struct Settings { autosave: bool, page: usize }
# impl Settings {
# fn controls(&self, cx: &mut gpui_kit::Context<Self>) {
Checkbox::new("autosave")
    .label("Autosave")
    .checked(self.autosave)
    .on_change(cx.listener(|this, checked: &bool, _, _| this.autosave = *checked));

TabBar::new("pages")
    .children(["General", "Advanced"].map(Tab::new))
    .selected_index(self.page)
    .on_click(cx.listener(|this, ix: &usize, _, _| this.page = *ix));

Spinner::new("loading")
    .icon_set(IconSet::Freedesktop)
    .icon_theme(SharedString::from("breeze"));

Separator::horizontal();
# }
# }
```

Each has a `…Look` type (`CheckboxLook::of(&resolved, …)`, `TabLook::of(&resolved)`,
…) with the values it paints, or the `Unmapped` home it lacks, for an
application that draws something of its own alike. A `TabBar` over its pages
(`TabBar::over_pages`) draws the line between them where the theme states
`tab.layout` (kde-breeze, adwaita); where it is unstated (`r.tab.layout` is
`None`, every other bundled theme) it draws none there, and the application
puts a `Separator` under the bar. A left click focuses an
enabled tab and reveals it, the strip scrolling a tab the bar clips into view, with or
without an `on_click` handler, and `TabBar::track_scroll` takes the
application's own `ScrollHandle`. A `RadioGroup` is one Tab stop, which Tab
enters on the checked radio, and the arrow keys move the focus and the
selection to the next or previous enabled radio in it. Where the theme
states `button.interaction` `QAbstractButton` a `SegmentedControl` makes every enabled segment
a Tab stop of its own, in order, as Kirigami's segments are; Space chooses
the focused one, at its release, and the arrow keys move nothing; elsewhere
it is one Tab stop, as gpui-base's `ToggleGroup`, the arrow keys moving the
focus and choosing nothing. A theme-drawn `Checkbox`, `Radio` and `Switch` toggle on
Space, at its release, as Qt's buttons do. On all four Enter, its press and
its release, goes on to the window. Where the theme states
`button.interaction` `GtkButton` (adwaita), Space and Enter act on all four
and on a `Button` at the key's press, a held key's repeats and its release
doing nothing, and a press of the pointer gives all but the `Switch` the
focus (gnome-rows.md GN-89.25, GN-89.26). Under `WinUiButton` Space holds each
of them down from the key's press, a `Switch` without drawing it pressed, and acts at its release, another key between
the two dropping it, Enter does the same on a `Button` and a segment and
nothing on the others, a left press gives the focus, the keypad's `+` and `-`
check and uncheck a `Checkbox`, and a `RadioGroup`'s arrows stop at its ends,
Right and Left going to the radio that lies there (none in one column; windows.md E144),
and with Control move the focus alone. Under `NsButton` a press of the pointer
gives none of them the focus. Where `button.takes_tab` is false, Tab passes
all of them by, and a `Slider` and a `DropDown` too. The `Slider` and the number field
(`TextField::number` and `TextField::number_field`, which draw no text of
their own to be named by) take an `accessibility_label`, the name a screen
reader announces.

## Widget icons

`icons::WidgetIcons` (feature `svg-rasterize`, default) intercepts all 108
`gpui-component` `IconName` lookups and serves monochrome glyphs from Lucide,
Material, the active freedesktop icon theme, SF Symbols on macOS or Segoe
Fluent on Windows, a symbol's or a glyph's pixels inside an SVG:

1. Construct `let icons = WidgetIcons::new();`
2. Wrap your asset source and give the wrapper to `Application::with_assets`:
   `.with_assets(icons.assets(gpui_kit::assets::Assets))`. The handle you
   install must be this one; otherwise it serves nothing (its report says
   `NoAssetSource`).
3. Call `icons.install(cx)` after `gpui_kit::init(cx)` and before the first
   `apply`; it sets gpui-component's icon resolver, replacing one installed
   before. Tell it the theme's icons with
   `icons.set_theme_icons(ThemeIcons::new(set, light, dark), cx)`, as the quick
   start does; it follows gpui-component's colour mode itself.

`icons.fix(choice, cx)` fixes the handle to icons the application chose,
`icons.follow_theme(cx)` follows the theme's again, and `icons.switch_off(cx)`
gives every widget gpui-component's glyphs back. An application with an icon
resolver of its own sets it after `install` and asks `icons.lookup(path, cx)`
for the paths it leaves to the handle. `icons.report()` says what is served,
or why nothing is: `NotInstalled`, `Off`, `NoAssetSource`, `NotTold`,
`NotServed`, or `Loaded`, which lists for each mode the names the set has no
icon for, and among them those it has in several colours only.

Told a theme through `apply`, the handle loads a freedesktop icon theme that
follows the colour scheme (Breeze) in the theme's colours, as KDE's own icon
loader does. `WidgetIcons::icon(name, size)` is an element for an
application's own widgets: the theme's drawing for that size (looked up at the
logical size, rasterized at the window's scale), a one-colour icon as a mask
in its `.text_color(...)`, an icon of several colours, or of one that is not the
text's in the theme's colour scheme (Breeze's red trash can), as an image in its
own colours, `.selected(true)` in the selection's colours; `.on_fill(true)`, for
an icon on a coloured fill, draws the second in `.text_color(...)` too, as the
theme-drawn primary and destructive buttons and the badge do. `icons.reload(cx)`
loads the icons again; `apply` does it where the icon theme's `index.theme` or
`icon-theme.cache` changed since they were loaded.

What the handle leaves as it is:

- A set that lacks one of `ESSENTIAL_ICONS` (the window controls, `Close`,
  `ChevronDown`, `Check`, `Minus`, `Plus`) in either mode, or gives no icon at
  all, as SF Symbols off macOS and Segoe Fluent off Windows, is not served, and
  the widgets keep gpui-component's glyphs rather than
  draw controls the user cannot see (`icons.set_essentials` replaces the
  list).
- In a served set, an icon the set lacks is drawn empty, and so is one the set
  has only in several colours in gpui-component's own widgets, since they draw
  icons as one-colour masks (`WidgetIcons::icon` draws it in its colours), and
  an icon whose one colour is its own takes the widget's;
  under Lucide, `StarFill` keeps gpui-component's glyph. gpui-component's
  resolver is given a path and no size, so its widgets' icons are
  looked up at 16 px, but for `Inbox`, which they draw at 48 and at 28 and which
  is looked up at 48; `WidgetIcons::icon` looks up the size it draws at.
- Native menus on macOS and Windows, a `gpui_kit_assets::IconName` rendered by
  itself, the Markdown task box's mark and an `Icon` built from bytes do not go
  through the resolver.
- A reload sees the new bytes of the icon files native-theme's lookup already
  knows: the installed themes, the themes one inherits from, their icons and
  whether a theme follows the colour scheme are read once per process, so an
  icon added or removed, or a changed `Inherits=` or `FollowsColorScheme`,
  show in a new process. The drawings of earlier loads stay in gpui's atlas
  until gpui evicts them.

## Features & backends

| Feature | Default | Enables |
|---|---|---|
| `widgets` | yes | Theme-drawn controls in `widgets::*`; implies `svg-rasterize`, for the greys of a disabled widget's icon and the lightened colours of a hovered tool button's |
| `material-icons`, `lucide-icons` | yes | Bundled Material Symbols and Lucide sets |
| `system-icons` | yes | Platform icons (freedesktop, SF Symbols, Segoe Fluent; implies `material-icons`) |
| `svg-rasterize` | yes | In-process SVG rasterization (`resvg`) and `icons::WidgetIcons` |
| `system-fonts` | yes | Platform font substitution (`fontconfig` on Linux); the bold faces of a variable interface font for official GPUI on Linux |
| `gpui-pre` | yes | Builds on official GPUI (`gpui` 0.3.0); the feature keeps the name gpui-kit gives it |
| `gpui-fast` | no | GPUI Fast (`gpui-fast` 0.1.25) is the engine; with the default features off here and on gpui-kit, a desktop build holds no official GPUI engine crate |
| `native` | no | OS theme readers (`Theme::from_system`) |
| `watch` | no | `on_theme_change(window, cx, ...)` live OS watcher (requires a reader feature) |
| `serde`, `toml` | no | Forwarded to `native-theme` (`Theme::from_toml`, `ThemePatch::from_toml`, etc.) |

Without `native` (or native-theme's `kde`, `portal`, `macos` or `windows`, one
platform each), `Theme::from_system()` returns `Error::FeatureDisabled` on KDE,
macOS and Windows, and the `adwaita` preset on GNOME and Budgie (with a
diagnostic that the desktop's settings are not read) and on another Linux
desktop;
`Theme::from_system_or_default()`, as in the quick start, then gives the
platform's preset. Without `svg-rasterize`, an SVG icon reaches GPUI as bytes it
decodes in the background: an element paints nothing the first time it comes
up, and GPUI picks the raster size (`icons::to_image_source` documents it).

- **GPUI backends:** gpui-kit 1.2.0 builds on official GPUI 0.3.0 (the
  default, through the feature that keeps its name, `gpui-pre`) or GPUI Fast
  0.1.25, a fork of GPUI with retained rendering and layout. The engine is
  a feature of gpui-kit, gpui-component, gpui-base and this crate, and the two
  cores' types are distinct, so they must switch together: this crate's
  default `gpui-pre` feature turns on `gpui-kit/gpui-pre` and
  `gpui-component/gpui-pre`, its `gpui-fast` feature `gpui-kit/gpui-fast` and
  `gpui-component/gpui-fast`, and with both on, GPUI Fast is the engine. An
  application that takes this crate with `default-features = false` names one
  of the two, unless its own `gpui-kit` dependency already turns one on with
  gpui-kit's `component` feature (gpui-kit's default features do). With the
  default features off here and on gpui-kit, and `gpui-fast` named, the build
  holds no official GPUI engine crate on Linux, macOS and Windows (GPUI Fast
  keeps official GPUI's helper crates, such as `gpui_util`). Choose the
  engine through this crate's own feature, never through gpui-kit's or
  gpui-component's: this crate is built for the engine its own feature names
  and cannot see which one gpui-kit was built with, so `gpui-kit/gpui-fast`
  beside this crate's default `gpui-pre` does not build, and
  `gpui-component/gpui-fast` alone leaves gpui-kit on official GPUI, which
  then fails to compile. gpui-kit itself takes both engines' features at
  once, GPUI Fast then its engine (gpui-base 1.2.0 `lib.rs`, which stops the
  build only where neither is on). Linux's `x11` (since gpui-kit 0.11.0)
  and `web-threads` (since 0.12.0) are default features of gpui-kit, which this
  crate does not turn on: an application that turns gpui-kit's default
  features off asks for what it needs there. The documentation on docs.rs is
  built on official GPUI.
- **gpui:** GPUI Kit 1.2.0 requires official GPUI at exactly `=0.3.0`, so
  `gpui` moves with GPUI Kit.
- **Accessibility:** the theme is resolved for a `ThemeContext`
  (`Theme::from_system()` reads the OS's into it). `text_scale` scales the
  theme's fonts and so GPUI's `rem`; a `motion` other than `Full` switches
  `App::reduce_motion` on, unless the application chose otherwise through
  `set_motion_preference`, the call for a motion setting of its own (one made
  through gpui-base's `set_reduce_motion_preference` is not seen here, and the
  next `apply` may switch motion off over it), and a bar drawn by `ScrollBar` still comes and goes as
  the theme states it for `MotionPreference::Reduced` (Windows' fades, windows-rows.md W-99), at once under
  `None` and where the application chose `Reduce`; `reduced_transparency` hides the overlay behind a
  dialog or sheet, which stays modal; `contrast` selects the theme's own
  raised-contrast colours where its preset or the system states them.
  Re-resolve and re-`apply` whenever a setting changes.
- **Font families:** `font_family(&family)` gives the name GPUI draws a stated
  family by, as `apply` and the builders ask it: on macOS GPUI's names of the
  system fonts for "SF Pro" and "SF Mono"; on Windows "Segoe UI Variable
  Text", DirectWrite's name of the text design, for "Segoe UI Variable"; and
  with feature `system-fonts` the family the platform substitutes for one the
  system lacks. Name a family to GPUI yourself through it.
- **Bold text in a variable font on Linux:** official GPUI draws a font file
  with a weight axis, as GNOME's Adwaita Sans is, at its default weight alone.
  With feature `system-fonts`, `apply` makes the weight 700 and those the
  theme's typography states from the file of the interface's family, once
  each, and hands them to GPUI (`TextSystem::add_fonts`), where that family
  has no bold face of its own. gpui-component's medium text (500) is then drawn
  in the regular face, as before, and its semibold (600) in the bold one. The
  outlines carry no hints; the kerning, the glyphs a font puts in the place of
  others by weight (`GSUB`'s feature variations) and its metrics that change
  by weight (`MVAR`) stay the default weight's; italic text and other families
  are drawn as GPUI draws them. A letter the family
  lacks (Arabic or Chinese in Adwaita Sans) is looked for in the text's own
  weight, as GPUI does beside every bold face: a family that has no face of
  that weight is passed over for another that has the letter, and a fallback
  font with a weight axis is laid out at that weight and drawn at its default
  one, so its letters can stand too far apart. GPUI Fast draws the weights
  itself.
- **X11 or Wayland:** `display_backend(cx)` names what GPUI draws its windows
  through on Linux, for the context's `display_backend`, as the quick start
  sets it. GNOME gives a program on X11, Xwayland in a Wayland session too, a
  font size that holds its text scale already; told the backend, the theme
  does not apply that scale twice. `None` headless and on the other systems.
- **Display scale:** `Theme::from_system()` cannot know the window's scale,
  so an application that builds its context sets it from the window it
  draws in, `ctx.with_display_scale(window.scale_factor())`, and resolves
  and `apply`s again when that scale changes (`cx.observe_window_bounds`,
  which GPUI calls on a change of scale too). It changes the theme only
  where the font's hint style is medium or full and the scale is exactly 1;
  a theme resolved before any window opens, as in *Quick start*, is
  resolved without it.
- **Keyboard focus:** where the theme shows its focus ring for keyboard focus
  only (`focus_ring.trigger`), `apply` registers a `Root` plugin that turns
  gpui-component's focus band on only for a focus that followed a key press,
  in every window whose `Root` is made after the first `apply`: it keeps the
  band off a clicked text field, `Select` and `Combobox`. gpui-component's own
  `Button`, `Checkbox`, `Radio`, `Switch` and `Toggle` show their focus look
  only while the last input was the keyboard, under every theme (see
  *Limits*). The theme-drawn `Checkbox`,
  `Radio`, `Switch`, `TabBar` and `SegmentedControl` draw the theme's own ring by the theme's
  trigger (the tab bar inside the tab), and for a focus that followed a key
  press where the theme states none; the theme-drawn `Slider` draws it by the
  theme's trigger, and on any focus where the theme states none. A click on a
  `TabBar` tab focuses it and, where the theme shows the ring for keyboard
  focus only, draws no ring.
  A ring, or a line under a label, whose theme states a time for it
  (`focus_ring.timeout_ms`, or a part's own `focus.timeout_ms`) goes that
  long after the last key press in its window and comes back with the next, a
  modifier alone being none; that of a focus a click gave stays until a key
  is pressed.
  A ring comes over the transition its theme states for it
  (`focus_ring.transition`, or a part's own `focus.transition`) and goes over
  the other (`focus_ring.exit_transition`, `focus.exit_transition`), by its
  colours and, where the theme states how far outside its place it begins
  (`focus_ring.travel`, `focus.travel`), by its edges' places too, and turns
  back from where it stands; under reduced motion, and
  where the one or the other is not stated or lasts 0 ms, it is there or gone
  at once. A line under a label follows the transition of its part.

## Common recipes

### Apply user overrides

For theme data (accent, palette, `ThemePatch`), layer it on `Theme` before
resolving so it survives mode switches and reaches all builders:

```rust,no_run
use native_theme_gpui::native_theme::{Color, Theme};
use native_theme_gpui::{apply, display_backend};

# fn f(cx: &mut gpui_kit::App) -> Result<(), Box<dyn std::error::Error>> {
let theme = Theme::from_system()?.with_accent(Color::from_hex("#ff6600")?);
let mut os = theme.context().clone();
os.display_backend = display_backend(cx);
apply(&theme.resolve(&os), cx)?;
# Ok(())
# }
```

For `gpui-component`-only tweaks (e.g. `theme.focus_ring = false` or a
translucent `table_active`), write them with
`gpui_kit::component::Theme::update` in one function of your own and call it
after every call that replaces them: `apply`, `Theme::change`,
`Theme::sync_system_appearance`, a `ThemeRegistry` reload, and an `init` after
`apply`. The connector keeps the 12 base-palette colours (`red` …
`cyan_light`) at the native value itself, and `list_active` and `table_active`
where they hold gpui-component's alpha cap of the native colour (0.2): an
override there must differ from that capped colour.

### Runtime theme change (`watch` + `native`)

```toml
[dependencies]
native-theme-gpui = { version = "0.8", features = ["native", "watch"] }
```

```rust,no_run
use native_theme_gpui::native_theme::Theme;
use native_theme_gpui::native_theme::watch::ThemeSubscription;
use native_theme_gpui::{apply, display_backend, on_theme_change};

struct MyView {
    _theme_watcher: Option<ThemeSubscription>, // stops watching when dropped
}

# fn f(window: &mut gpui_kit::Window, cx: &mut gpui_kit::Context<MyView>) {
let _theme_watcher = on_theme_change(window, cx, |_event, _window, cx| {
    if let Ok(theme) = Theme::from_system() {
        let mut os = theme.context().clone();
        os.display_backend = display_backend(cx);
        let _ = apply(&theme.resolve(&os), cx);
    }
})
.ok();
# }
```

Register `on_theme_change` on your main window: events stop when that window
closes. It clears native-theme's detection caches before it calls back on
GPUI's foreground thread. In the callback, read the theme as at start
(`Theme::from_system_with_preset` again where a preset was pinned), and apply
both schemes, as the quick start does, to keep `sync_system_appearance`
switching between them. KDE Plasma, GNOME, Budgie, macOS and Windows are
watched; on another desktop, or without a reader feature, `on_theme_change`
returns `Error::WatchUnavailable`, and `Error::ReaderFailed` where the watcher
cannot start.

### Windows: the title bar's scheme, and settings no event reports

On Windows GPUI gives a window's title bar the system's scheme, whatever the
theme shows, and gives it that again when the system's changes. An application
that shows a scheme of its own sets the title bar with
`native_theme::set_title_bar_scheme`, which takes the window's handle: with
each theme it applies, when the window's appearance changed (GPUI's own call is
over by then) and at each activation of the window.

Windows also reports some settings to no watcher: the animation switch, the
caret's blink time, the double-click time and a few more. A user changes them in
the Settings window and comes back, so read `UnwatchedSettings` before the first
theme and again at each activation, and read the theme again where the two
differ. The read runs on a background thread here, so that a slow one does not
hold the window. On the other platforms `UnwatchedSettings` holds nothing, and
no window has a handle the title bar could be set by.

```toml
[dependencies]
native-theme-gpui = { version = "0.8", features = ["native", "watch"] }
raw-window-handle = "0.6"
```

```rust,no_run
use gpui_kit::{Context, Subscription, Task, Window};
use native_theme_gpui::native_theme::watch::UnwatchedSettings;
use native_theme_gpui::native_theme::{Scheme, Theme, detect, set_title_bar_scheme};
use native_theme_gpui::{apply, display_backend};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

struct MyView {
    scheme: Option<Scheme>,       // the applied theme's, `None` before one is
    unwatched: UnwatchedSettings, // read before that theme
    reading: Option<Task<()>>,
    _title_bar: [Subscription; 2],
}

impl MyView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let _title_bar = [
            cx.observe_window_appearance(window, |view: &mut Self, window, _cx| {
                view.show_title_bar(window)
            }),
            cx.observe_window_activation(window, |view: &mut Self, window, cx| {
                if window.is_window_active() {
                    view.on_activated(window, cx);
                }
            }),
        ];
        let mut view = Self {
            scheme: None,
            unwatched: UnwatchedSettings::read(),
            reading: None,
            _title_bar,
        };
        view.read_theme(window, cx);
        view
    }

    // Also what `on_theme_change`'s callback does.
    fn read_theme(&mut self, window: &Window, cx: &mut Context<Self>) {
        detect::invalidate_caches();
        if let Ok(theme) = Theme::from_system() {
            let mut os = theme.context().clone();
            os.display_backend = display_backend(cx); // Linux: X11 or Wayland
            let resolved = theme.resolve(&os);
            if apply(&resolved, cx).is_ok() {
                self.scheme = Some(resolved.context.scheme);
                self.show_title_bar(window);
            }
        }
    }

    fn show_title_bar(&self, window: &Window) {
        if let Some(scheme) = self.scheme
            && let Ok(handle) = HasWindowHandle::window_handle(window)
            && let RawWindowHandle::Win32(handle) = handle.as_raw()
            && let Err(error) = set_title_bar_scheme(handle.hwnd, scheme)
        {
            eprintln!("{error}");
        }
    }

    fn on_activated(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_title_bar(window);
        let read = cx.background_executor().spawn(async { UnwatchedSettings::read() });
        // Kept, so that a newer read ends an older one still under way.
        self.reading = Some(cx.spawn_in(window, async move |view, cx| {
            let now = read.await;
            let _ = view.update_in(cx, |view, window, cx| {
                if view.unwatched != now {
                    view.unwatched = now;
                    view.read_theme(window, cx);
                }
            });
        }));
    }
}
```

### Role icons & custom icons

Load an `IconRole`, or an icon of an enum
[`native-theme-build`](https://crates.io/crates/native-theme-build) generates
(`IconGenerator::new().crate_path("native_theme_gpui::native_theme")`, so the
connector stays the one dependency), in the theme's set and colour with
`load_custom_icon_in`, and hand it to GPUI with `icons::to_image_source` (or
both in one step with `icons::custom_icon_to_image_source`). An icon the set
lacks is `None`; nothing is substituted:

```rust,no_run
use gpui_kit::{Styled, img, px};
use native_theme_gpui::icons::to_image_source;
use native_theme_gpui::native_theme::ResolvedTheme;
use native_theme_gpui::native_theme::icons::{IconRole, load_custom_icon_in};

# fn f(window: &gpui_kit::Window, resolved: &ResolvedTheme) {
let (Some(fg), Some(logical)) = (resolved.colors.window.foreground, resolved.icons.sizes.toolbar)
else {
    return;
};
let physical = (logical * window.scale_factor()).round() as u32;
let icon = load_custom_icon_in(
    &IconRole::ActionCopy,
    resolved.icons.set,
    resolved.icons.theme.as_deref(),
    Some(fg),
    Some(physical),
);
if let Some(source) = icon.and_then(|data| to_image_source(&data, None, Some(physical))) {
    let _icon = img(source).size(px(logical));
}
# }
```

`icons::themed_role_to_image_source(&resolved, role, size)` loads a role's
icon for a theme in one step. It walks every name the role has in a
freedesktop theme, as KDE's `emblem-information` before `dialog-information`,
where `icons::themed_icon_to_image_source` takes one name.

> On official GPUI 0.3.0 and GPUI Fast 0.1.23, gpui frees an image's
> sprite-atlas tiles once its last handle is dropped and no frame paints it.
> Where a rasterized `ImageSource::Render` handle is kept (e.g. one replaced on
> an icon-theme switch but still held), `App::drop_image` frees its tiles: at
> once where no frame paints the image, else once frames stop painting it.

### Animated spinners

`widgets::Spinner` plays the theme's loading indicator automatically. For manual
playback, use `icons::animated_frames_to_image_sources_for` and
`icons::with_spin_animation` while checking `prefers_reduced_motion()`, and
convert the frames once, not on every tick:

```rust,no_run
use gpui_kit::{IntoElement, Styled, px};
use native_theme_gpui::icons::{animated_frames_to_image_sources_for, with_spin_animation};
use native_theme_gpui::native_theme::ResolvedTheme;
use native_theme_gpui::native_theme::detect::prefers_reduced_motion;
use native_theme_gpui::native_theme::icons::{
    AnimatedIcon, IconData, IconSet, TransformAnimation, load_icon_indicator,
};
use native_theme_gpui::to_hsla;

# fn f(resolved: &ResolvedTheme) {
let stated = match resolved.icons.set {
    IconSet::Material | IconSet::Lucide => Some(resolved.spinner.color),
    _ => resolved.colors.window.foreground,
};
let Some(stated) = stated else { return };
let colour = to_hsla(stated);
let diameter = px(resolved.spinner.diameter);
if let Some(anim) = load_icon_indicator(resolved.icons.set, resolved.icons.theme.as_deref()) {
    match &anim {
        AnimatedIcon::Frames(_) => {
            if let Some(frames) =
                animated_frames_to_image_sources_for(resolved.icons.set, &anim, Some(colour), None)
            {
                let _el = if prefers_reduced_motion() {
                    frames.sources.first().cloned().map(gpui_kit::img)
                } else {
                    None // advance through frames.sources every frames.frame_duration_ms
                };
            }
        }
        AnimatedIcon::Transform(_) => {
            if let (Some(IconData::Svg(bytes)), Some(TransformAnimation::Spin { duration_ms })) =
                (anim.icon(), anim.animation())
            {
                let icon = gpui_kit::svg().data(bytes).size(diameter).text_color(colour);
                let _el = if prefers_reduced_motion() {
                    icon.into_any_element()
                } else {
                    with_spin_animation(icon, "loading", *duration_ms).into_any_element()
                };
            }
        }
        _ => {}
    }
}
# }
```

## Limits

- **Out of the caller's reach:** parts gpui-component draws itself, after or
  inside the caller's style: checkbox and radio indicators (their unchecked
  border takes `muted_foreground`), the switch, the slider,
  separator thickness, the splitter's width and colours in the handles
  gpui-component draws inside its own widgets (a dock's outer edge, kept as
  its drag is what reports `DockToggleEvent`, which only gpui-component
  makes; `Settings`' divider), a button's icon gap, the hover of the
  flat buttons it builds internally (`accent`), a `Tab`'s height, radius and
  text size, `PopupMenu` rows (a hovered item's outline, the pressed item, the
  rows' inset, gap, padding and height, and a shortcut's own colour,
  `menu.shortcut`: a row draws its key binding as a `Kbd` in the
  `muted_foreground` token in every state, where `widgets::Menu` draws it as
  text in `menu.shortcut(state)`, in the label's colour where the theme
  states none), `AppMenuBar`'s bar and titles, a
  hovered `ListItem`'s outline, a `DataTable`'s own header and sort button,
  an open `Select`'s fill and frame, and the focus of an open `ColorPicker`'s
  swatches, each a Tab stop drawn with no focus look (gpui-component 1.2.0's
  `ColorPicker` builds gpui-base's `ColorSwatch` with no focus style). The `widgets` module replaces the
  checkbox, radio, switch, slider, progress bar, spinner, tab bar and
  separator, a `List`'s rows (`widgets::ListRow`, a `ListDelegate`'s item)
  and a `DataTable`'s header cells, rows and cells (`widgets::TableParts`,
  for a `TableDelegate`, whose `contents_width` gives a column sized to its
  header label the width of a `QHeaderView`'s `ResizeToContents` section
  where the theme states that header, kde-more.md K1117), `PopupMenu` and `AppMenuBar` (`widgets::Menu`
  built by `widgets::MenuBuilder`, `widgets::MenuBar`, and a context menu
  through `widgets::ContextMenuExt` or under a button through
  `widgets::Button::menu`; a `PopupMenu` an application meets
  elsewhere, as a `DropdownButton`'s, a `TableDelegate::context_menu`, a
  dock's menus and an `Input`'s outside `widgets::TextField`, keeps the look
  above), and draws a splitter's line in the groups `widgets::h_resizable`
  and `v_resizable` build and in a dock's splits (`widgets::DockSkin`), a
  `Select`, a `Combobox`, a `DatePicker` and a `Pagination`
  (`widgets::DropDown`, `DateField`, `Pagination`), and the scroll bars
  round content whose handle the application holds
  (`widgets::ScrollBars`, `widgets::scroll_area`; an editor's through
  `set_scrollbar_renderer`, each bar told the editor's focus handle by
  `ScrollBar::of_view` and its side by `ScrollBar::placement`, the context's
  `placement()`). Right to left an editor's bar stays at the right unless the
  application places it at the left, where gpui-base keeps the text off the
  bar's width while there is no bar too; and a text of several lines begins at
  the left, as gpui-base aligns a single line alone. A `MessageScroller`
  (its list's handle is private), a `Tree`, a `Command` and `Settings` keep gpui-base's bar, which
  `apply` themes. The roadmap's
  [Upstream receivers for the gpui connector](../../ROADMAP.md#upstream-receivers-for-the-gpui-connector)
  lists the changes proposed upstream.
- **gpui-component's `Sidebar`:** its `SidebarMenuItem` fills the chosen item
  with `sidebar_accent`, the theme's `sidebar.item(SELECTED)` fill, and the item
  under the pointer with the same colour at 80 %, lettered
  `sidebar_accent_foreground` (gpui-component 1.2.0 `sidebar/menu.rs`,
  `PreparedItem::render`), laid over the item's own style: no other colour
  reaches the hovered item, so `sidebar.item(HOVER)` is not drawn there.
  `widgets::Sidebar` draws it.
- **gpui-component's `InputGroup`:** it fills itself in a dark theme alone, with
  its border's colour (gpui-component 1.2.0 `input/group.rs`,
  `GroupAppearance::new`). Refine an enabled one with
  `geometry::input_fill(r, false)` for the platform's fill, as the showcase
  does; a disabled one lays its own over the caller's.
- **gpui-component's `AlertDialog`:** the buttons it builds from its
  `DialogButtonProps` are gpui-component's, a `Danger` one solid in
  `button_danger` (gpui-component 1.2.0 `dialog/dialog.rs`,
  `DialogButtonProps::render_ok`). Give it a footer of `widgets::Button`s
  (`AlertDialog::footer`) for the platform's destructive button.
- **Dialogs, sheets and toasts:** `widgets::open_dialog`, `open_sheet` and
  `show_toast` draw the theme's in a window whose `Root` was opened after the
  first `apply` (`widgets::has_overlay_host`); in one opened before, or where
  the theme states what cannot be drawn, gpui-component's opens in its place,
  and in a window without a `Root` nothing does. gpui-component's overlays lie
  below ours, one opened later too, so from a dialog of ours open another of
  ours: gpui-component's, opened from one of ours, takes the focus while ours
  covers it. Each of the three returns whose overlay it opened
  (`widgets::Shown`). A toast goes where `Theme::notification`'s `delivery`
  says, the system's notification centre through gpui-component. A dialog
  opened with gpui-component's own `open_dialog` keeps its close button, a
  ghost button no style reaches; its panel takes `geometry::dialog` and its
  place `geometry::dialog_placement`. Enter in a dialog presses the button
  that has the focus where that is a `widgets::Button`; on gpui-component's
  own `Button` it accepts the dialog, as gpui-component binds it. The Enter
  that opened a dialog, held on, does nothing there until it is let go; in
  gpui-component's dialog, which opens where the theme's cannot, it accepts as
  gpui-component binds it. An entrance
  stated as `ScaleFade` grows the dialog's box from `dialog.entrance_scale`
  about its middle, its title, body and buttons at their full size and cut
  off at the box, as gpui scales no element, and the pointer finds them where
  they are at rest from the start; it is a fade where the theme
  states no scale, and in gpui-component's dialog. A dialog's opacity comes
  over `dialog.entrance_fade_transition` where the theme states one, else
  over `dialog.entrance_transition`, and goes over `dialog.exit_transition`,
  as the dialog does; the scrim behind it comes over
  `dialog.scrim_transition` where the theme states one, else with that
  opacity, and goes with the dialog, but in gpui-component's dialog, whose
  scrim comes by its own. How far a
  sheet reaches into the window is the application's to say, as no field of
  the model states it, and gpui-component's own extent where it does not.
  `dialog.text_align` places a dialog's title and its text (`Dialog::text`);
  its children stand at the leading edge, as a child does not say what it is.
  Under `StartWithBody` only the application can say that a child counts as
  the text, as the check box that keeps the dialog from being shown again
  does (`Dialog::has_body_text`). Under `StartWithContent` any child counts as
  a control of the application's, and the lines of the text are counted from
  its laid height, so a long one stands in the middle in the first frame. A
  dialog of
  gpui-component's own reads none of `dialog.button`,
  `dialog.button_row_shares`, `dialog.button_row_max`,
  `dialog.button_stack_gap`, `dialog.button_stack_cancel_gap` and
  `dialog.text_align`.
- **Paint off a tab's place:** gpui-component's own `TabBar`, of every
  variant, draws each tab at its place, whatever `tab.tab`'s `margin`.
- **An inactive title bar's content:** gpui fades no group of elements as
  one, so at `window.inactive_content_opacity` each child of a
  `widgets::TitleBar` is faded by itself, and where two overlap the lower one
  shows through; gpui-component's own `TitleBar` fades none.
- **Date field:** where the theme states `calendar.table_placement`
  `KDateTable` (kde-breeze), its calendar follows KDE's date picker, measured at scales
  1, 1.25, 1.5 and 2: right to left its columns are mirrored, the highlight
  and the number at the same place in a cell as left to right; the names'
  line and ground end where KDE's do, above scale 1 a device pixel before
  the right end and at scale 1 by the table's width and its left edge in
  the panel. The
  language is the application's
  (`DateLocale`, with `DateWords` for what a screen reader says and the rows
  of dates), English with the week from Monday by default.
- **KDE's placings only where the theme states them:** a `widgets::ToolbarItem`
  puts an odd spare pixel below its child where the theme states
  `toolbar.item_centring` (K266), and is centred as gpui-component's
  `Toolbar` centres elsewhere; a `widgets::Badge`'s icon stands
  `badge.icon_text_gap` before its text (K123), and none where that is
  unstated, as gpui-component's `Tag`; a closable `widgets::Tag`'s remove
  button stands `tag.remove_gap` after the text (K756), and after the tag's
  end padding where that is unstated; a `widgets::Message`'s icon is
  centred beside a text up to `message.icon_centred_up_to` high and 4 below
  the content's top beside a taller one (K757, K758), and 5 below the top
  beside every text where that is unstated, as gpui-component's `Alert`; a
  `widgets::ProgressBar` shows its value (`show_value`) only where the theme
  states `progress_bar.label_layout` (K237), and none elsewhere, as
  gpui-component's `Progress`; a `widgets::Checkbox`'s mark is drawn along
  its line only where the theme states `checkbox.check_reveal` (K178), over
  `checkbox.check_reveal_transition` at full strength where that is stated, is
  whole and gone at once where the theme states none beside the indicator's
  `transition` (adwaita, GN-92.9), and fades in whole on gpui-component's
  spring elsewhere.
- **Keys and presses only where the theme states them:** the connector's own
  widgets take KDE's keys and press rules where the theme states their
  interaction (kde-breeze), and elsewhere a press or a click chooses, the
  application's handlers are told, and gpui's own focus traversal, text
  editing and click kinds stand, with no key of a platform's: a
  `widgets::Sidebar` answers no right or middle press without
  `sidebar.interaction` (K278), but a right press on an item that has a
  context menu, which it opens, and its keys are gpui-component's
  `SidebarMenu`'s there: Up, Down, Home and End move the current item and
  choose nothing, Enter and Space choose it; a `widgets::Menu` and `widgets::MenuBar`
  answer no key without `menu.interaction` (K555) but Escape, which closes
  a menu with those it opened from as gpui-component's `PopupMenu` does,
  and a button's menu then
  opens at the left press as gpui-base's `Popover` does, and at Enter and
  Space by gpui's keyboard click; a `widgets::DropDown` chooses by no key
  when closed without `combo_box.interaction` (K185), gpui's click on Enter
  and Space opening it, its open list taking gpui-component's `List`'s keys,
  the pointer not moving the current row, a single choice checked and
  Escape closing it, as gpui-component's `Select`; a
  number field's keys are gpui-base's without `input.interaction` (K264), Up
  and Down stepping by one and Page Up and Page Down by ten, and Control
  (Command on macOS) adds no step to them, to an arrow or to the wheel; a
  `widgets::SegmentedControl` is gpui-base's `ToggleGroup` without
  `button.interaction`, one Tab stop whose Left, Right, Home and End move
  the focus and choose nothing, Enter and Space choosing the focused
  segment; the date field's month menu opens under its button, not over it
  with the shown month's row, without `calendar.table_placement` `KDateTable` (K187); a
  drop-down's arrow turns on the focus a click gives only where the theme
  states `combo_box.interaction` (K44); a sorting table header answers the
  pointer and keeps its click from the table, and a disabled `ViewFrame`
  stops the wheel and focuses its view at a press on its frame, only where
  the theme states `list.interaction` `QtItemView` (K248, K470), which also
  hands a disabled view's focus on to the next Tab stop, and in whose list,
  tree and table (a `ViewFrame`'s or a `TablePlace`'s) Shift+F10 opens no
  context menu but goes on to the window (K1185, K1221), where
  gpui-component's `Tree` and `DataTable` open the selected row's. Likewise a button,
  a check box, a radio, a switch and a segment leave Enter to the dialog and
  are drawn pressed while Space is held only under `button.interaction`
  `QAbstractButton`; a dialog takes Qt's keys, first focus and close button
  under `dialog.interaction` `QDialog`, its arrows on a push button walking
  the Tab order round the dialog (K959), and Kirigami's (Enter pressing
  nothing, the first focus on the dialog the first time it opens, its close
  at a release outside, Left and Right among the footer's buttons stopping
  at the row's ends, K958) under `KirigamiDialog`, gpui-base's Enter, Escape
  and first focus and no arrow elsewhere; a date field's calendar takes KDE's date
  picker's keys under `calendar.interaction` `KDatePicker` (K235, K925),
  gpui-base's calendar's elsewhere; its closed field steps by Up, Down,
  Page Up and Page Down and opens at Space, Alt+Down and F4 under it, and
  takes gpui-component's `DatePicker`'s keys elsewhere (Enter opens, Delete
  and Backspace take the date away); a
  tab bar selects by Left and Right, stopping at the ends, Home and End
  doing nothing, and a notch of the wheel over it chooses the tab beside,
  a touchpad's scroll none, only under `tab.interaction` `QTabBar` (K231,
  K936, K937), gpui-base's `Tabs` elsewhere; the Alt+letter keys answer only where
  `typography.mnemonic_underline` is stated; a scroll bar's track press
  focuses the view and takes every button, and its held handle keeps its
  hover, only under `scrollbar.interaction` `QScrollBar` (K212, K206),
  gpui-base's bar elsewhere, but that a press on the track holds the handle
  that jumped there under every theme, as Qt's does (K345), and a press in line with a floating handle holds it on all of
  the bar's width and, at an end of its track, in the track's margin there,
  where the track states no `padding` at that end;
  a scroll bar that hides is shown by a pointer that moves
  anywhere in the view (`scrollbar.reveal` `ScrollOrPointer`), and waits
  `timings.scrollbar_auto_hide_ms`, only where the connector draws it: a bar
  gpui-component places itself has gpui-base's modes, none of which is that
  (gpui-base 1.2.0 `src/scrollbar.rs`, `ScrollbarMode`), its wait of 2
  seconds and its own fades; a bar the pointer leaves for the outside of the window hides as
  one it leaves for the page, where Windows' stays shown until the pointer is
  back (windows-rows.md W-79, W-99), which no field of the model states; a
  held slider thumb is drawn pressed only under
  `slider.interaction` `QSlider`, hovered as gpui-component's elsewhere,
  but that WinUI's (`WinUiSlider`) takes the focus and the thumb at a left
  press anywhere on it and no page key, and AppKit's (`NsSlider`) takes the
  focus at no press, moves a twentieth of its range by Right from left to
  right, alone and with Option, no less than one step, and goes to its ends by Page Up and Page Down;
  and only under `QSlider` a slider of one value takes the wheel over it, three
  single steps a notch, a page step with Control or Shift, sideways too, and
  no touchpad's turn in pixels (K919, K1013), gives the focus at every
  press, pages towards a left press on the rail and on to the range's end
  while it is held, 500 ms and then every 50 ms (K920, K1014, K1033), and
  puts the thumb under a middle press and holds it (K920), gpui-base's
  slider, which takes no wheel and puts the thumb under a left press,
  elsewhere, but that GNOME's (`GtkScale`) has its own keys, wheel and
  presses too (gnome-rows.md GN-93.1 to GN-93.3). Not so under `GtkScale`: a
  thumb held still for 1.2 s and then dragged goes with the pointer, where
  GTK's goes slower by an amount that was not measured; a vertical slider has
  its greatest value at the top, where GTK's has its least unless the
  application turns it round, and up goes up in both; and a turn of the wheel
  that another part of the window takes first, drawn before the slider, is no
  input between a key and a press, whose ring then shows. Not so under
  `QSlider`: a thumb taken off its centre is
  dragged by its centre, which gpui-base's thumb puts under the pointer
  at the first move, where Qt keeps the place it was taken at (K1015); a
  range of two thumbs keeps gpui-base's pointer, as `QSlider` has none; a
  radio's dot grows under `radio.dot_reveal`, and is whole and gone at once
  where `radio.dot`'s `transition` takes no time; a switch's track fills up
  to the thumb under `switch.slide_fill`, gpui-component's spring and
  state colours elsewhere. Not so: a tab bar's Control with Left and Right
  and Control with Tab (K936), which gpui-base's `Tabs` leaves unanswered
  under every theme; the bar could choose the tab, but not move the focus
  onto it, as each tab's focus handle is gpui-base's own (`tabs.rs`,
  `Tab::render`), and from the page Control with Tab never reaches a bar
  that does not hold the page.
- **GNOME's, macOS's and Windows' keys and presses:** where the theme states
  GNOME's, macOS's or Windows' `interaction`, a `SelectingList`, a
  `SelectingTree`, a `Sidebar`, a `Menu`, a `MenuBar`, a `DropDown`, an
  `EditableDropDown`, a number field (not macOS's) and a text field (macOS's
  alone) answer the keys and the buttons as measured or read there
  (gnome-rows.md GN-23, GN-27 to GN-29, GN-83, GN-84, GN-86, GN-89, GN-92.22 to GN-92.35;
  macos-rows.md F2I, MENUS, MAC-57; windows.md E35 to E67, E103 to E109, E116 to E126;
  windows-rows.md W-127). In
  GNOME's `EditableDropDown` a typed text is no row's, also where it is a
  row's title, and a text the application sets is the row's of that title. A
  key of a closed control that was not measured does what it does where the
  theme states nothing; an open menu or list keeps it, an application's
  shortcut alone going on. Only the keys of Windows' and GNOME's menus, the
  letters of Windows' drop-down and GNOME's Tab in an open list go round at
  an end. A list's row and a side bar's item are chosen at the button's
  release under GNOME's and Windows', at the press under macOS's, unless
  `list.selects_at_press` or `sidebar.selects_at_press` states the other;
  whether a press gives the list
  the focus is `list.takes_focus_at_press`, under Windows' the release gives
  it. A letter goes to the first row that begins with what was typed under
  macOS's, the typed beginning given up when no row has it and at any other
  key, a press or the focus leaving, since the time after which the platform
  gives it up was not measured; under Windows' it chooses in a drop-down
  alone, a new word after a second, and neither case, accents nor width are
  told apart (E149), in no language: Windows keeps the letters a user's
  language has as its own apart, as Hungarian's ö from o. A `TableMirror` table
  that selects rows answers under GNOME's as a `GtkColumnView` and under
  macOS's as the list, both an `NSTableView` (macos-rows.md F2I-3, MAC-48.1):
  the letters go by the first column's text, Left, Right and the page keys,
  which no row reads, do as gpui-component's, and so do Shift and Command in a
  table whose source names no selection mode. Every other table keeps
  gpui-component's keys under all three: GTK's column view and macOS' table
  select rows alone, and WinUI has no table with columns (windows.md E102).
- **Where the GNOME rules are not GTK's:** a list of one selectable row
  follows `GtkListBox`, one of several, a tree and a table of rows
  `GtkListView` and `GtkColumnView`. A disabled row is passed over by the
  keys and never selected, where GTK selects an insensitive one while the
  focus stays (GN-89.10). A press held longer than the double-click time
  still selects at its release, where a `GtkListBox` does nothing (GN-89.9):
  the model holds no double-click time. In a list of several rows a plain
  Down after Ctrl+Down goes to the next row and selects it, where GTK
  selects the focused one (GN-89.2). A press on a tree's arrow let go on the
  ground off the rows does nothing, where GTK's selects the row (GN-95.6). A
  `Switch` is not dragged (GN-89.25).
- **A tree's folders:** a click turns a folder on its arrow alone where the
  theme states when it does (`tree.toggles_at_press`: kde-breeze, adwaita,
  windows-11); under macOS's rules, where that was not read, and in a tree
  whose rows draw no arrow, a click anywhere on the row does. gpui-component's
  own `Tree` turns it at every click on the row, draws no arrow, line or
  indentation of its own and slides no rows: it takes the theme's look from
  its rows (`ListRow::tree`), and the rest only through `SelectingTree`. A
  disabled folder stays as it is under every theme, which gpui-base's tree
  has so, where Qt's arrow turns one in an enabled view (kde-more.md K1306).
  While a folder's rows slide, the rows under it are drawn by a sheet laid
  for the while: a press goes to the row at its new place, whatever the
  application lays in the sliding one, and a selected row of a folder that
  closes shows without its highlight. The application's closure is asked for
  the closing rows too, each with its own entry and the index it had, which
  is another row's by then or past the last one: it draws from the entry. The
  branch lines are known down to 64 levels. macOS' arrow is drawn on a
  selected, a pressed and a disabled row as at rest, its colours there not
  read.
- **Where the WinUI and AppKit buttons are not theirs:** gpui names the
  keypad's `+` and `-` apart from the main keyboard's on Linux alone
  (`gpui_platform_linux` 0.3.0 `src/linux/platform.rs`, `keystroke_from_xkb`;
  `gpui_platform_windows` 0.3.0 `src/keyboard.rs`, `get_key_from_vkey`), so on
  Windows and macOS the main keyboard's check and uncheck a `Checkbox` under
  `WinUiButton` too. A modifier key pressed alone while Space or Enter is held
  does not drop the press, as gpui tells it as no key's press. Which key works
  a focused button under `NsButton`, and under `NsSlider` a slider's Left, Up,
  Down, Home and End, its Right from right to left, on a vertical one and with
  a modifier other than Option, and the press on its rail, were not measured:
  gpui's and gpui-base's own stand. `Radio`s outside a `RadioGroup` leave the arrow keys
  alone, where WinUI's move the focus among those of one parent, round the
  ends, and choose nothing: gpui hands an element that renders neither its
  parent nor its siblings (`RenderOnce::render`), and gpui-base's radios know
  each other only inside its group.
- **A selected row's edge tints:** a selected alternate row of a striped
  `TableMirror` table tints the device row its edge cuts by
  `list.selected_edge_fill` (kde-breeze, K747 to K752) only where Qt and gpui
  both give that device row to it (Qt to the row holding its centre, K715;
  gpui to the box its layout snaps over it). At a tie, which gpui gives the
  lower row and Qt the upper, and where the rows' height times the scale is
  no whole number of device pixels (30 at 0.75 and 1.25), whose boxes gpui
  snaps off their unrounded places, the device row is drawn in the
  selection's fill or the neighbour's: GPUI Kit snaps every box halves
  toward zero, each on its own. A table drawn by gpui-component's
  `TableState` alone tints none, as the connector does not know its rows'
  places.
- **The caret beyond its blink:** a text area's caret takes gpui-base's
  blink at a key's press (shown 300 ms, then a new phase) where
  `text_area.caret_typing` `ShownAtPress` keeps Qt's blink's own phase
  (K807), and a line of both directions draws no direction flag where
  `caret.direction_mark` `QtFlag` states Qt's (K808): gpui-base keeps its
  blink's phase and state to itself. `caret.width`, `caret.fade_ms`, two
  unequal blink times and the blink's answer to keys and presses under
  `Unaffected` and `RestartsAtKey` are `widgets::TextField`'s:
  gpui-component's own `Input` and `Textarea` outside it,
  `widgets::CodeEditor`, the time field and a text area with several carets
  keep gpui-base's caret, 1 px wide, in equal phases that change at once.
- **Tooltips:** `widgets::hosted_tooltip`, and so `widgets::Button`'s, needs a
  window whose `Root` was opened after the first `apply`
  (`widgets::has_overlay_host`); in another, and on a phone, it is gpui's own
  `.tooltip()` with `timings.tooltip_show_ms`. gpui-component's tooltips keep
  gpui-component's look, with the theme's show delay, grace period and
  `tooltip.glides`. The two kinds do not know of each other: the short
  `tooltip_reshow_delay_ms` holds from one of ours to the next alone, and
  after one of gpui-component's, or before one, the whole delay is waited.
  Under kde-breeze the last 200 of the 600 ms over which ours vanishes, at an
  opacity of 0.013 and less, fall under one of gpui-component's that comes.
  What a press, a key or the wheel does to a tooltip still to come is measured
  for KDE and GNOME, where ours does the same; under `WinUiToolTip` a left
  press calls it off and Ctrl does not. Under
  `GtkTooltip` a modifier alone closes at its press only while something in the
  window has the focus, else at its release, as gpui tells it. Under
  `WinUiToolTip` ours cannot tell whether a control captures the pointer, so a
  left press closes a label's tooltip too; and a container that has the focus
  itself counts as the control in it having it, where a focused part inside
  the control does not.
- **Menus and lists that vanish:** `widgets::Menu` leaves over
  `menu.exit_transition`, a drop-down's list over
  `combo_box.list_exit_transition`. A menu unrolls by `menu.unroll`, a submenu
  by `menu.submenu_unroll`, a list by `combo_box.list_unroll`, rolling up by
  `combo_box.list_exit_unroll`: cut off at the end away from its opener, its
  place, its width and what it covers the whole panel's from the first frame;
  rows that slide (`content_moves`) answer the pointer where they are drawn.
  A menu or a list without a text field closed by a click on a row stands
  `timings.menu_linger_ms` first, whole and hearing nothing, the row's item
  run at once; a submenu, and one closed otherwise, goes without it.
  gpui-component removes its own menus and
  lists at once. A list that was searched goes at once too, as its other rows
  come back when the search ends.
- **Mnemonics:** `MenuBar::mnemonics` and `MenuBuilder::mnemonics` read the
  menus' labels as Qt does, `&File`, and give their letters KDE's keys where
  the theme states a mnemonic mode (`kde-breeze`); without them a label shows
  its `&` as written. The connectors give no automatic mnemonics: the
  application writes `&` as in Qt; KXmlGui's automatic choice of letters is
  KDE's application framework's. `Button`, `Checkbox`, `Radio` and `TabBar`
  read theirs with their own `mnemonics`, a group box's title is read by
  `widgets::group_box_mnemonic`. The line under the marked letter
  shows as `typography.mnemonic_underline` says: while Alt is held, once it
  has been down for `typography.mnemonic_delay_ms` where stated, always or
  never; under `NoMnemonics` (macOS) the keys are off too. For a line that comes and
  goes with Alt the application gives its window's outer element to
  `widgets::mnemonic_line_root`, as gpui tells a modifier's press to the
  elements round the focused one alone; without it the line comes with the
  next frame drawn for another reason. Where the theme places the line as
  Qt's band (`typography.mnemonic_line`, `kde-breeze`) the label is drawn in
  Qt's pieces; where it states no place, the line is the one gpui draws
  under underlined text. Qt's band lies under the
  system's font hinting the theme read (`typography.rendering.hinting`;
  medium or full at a scale of 1 round the face's descent, and its ascent,
  which lays the baseline the line is placed from, K783, K1024); where it
  read none, as under the bundled presets, which read no system, the line
  is laid as under slight hinting, the one K783's session read, and
  `widgets::mnemonic_line_unmapped` names the hinting. No line is drawn
  where gpui draws the letter in a fallback face, and a label laid right to
  left is drawn whole. A window's own binding on Alt and a letter shares the
  letter as Qt's window shortcut does. On X11, under a theme that states
  `layout.popup_placement`, the menus, a drop-down's open list and the date
  field's calendar lie on the device pixel KDE's do, taken from the window's
  place as gpui last heard it: before the window's first move is reported,
  and after a resize by its left or top edge, that place is stale and they
  may lie a device pixel off. Under Wayland they lie where gpui lays them,
  the compositor telling the window neither place.
- **Transitions:** one whose parameters draw no curve leaves its part's look
  as stated and changes it at once; `widgets::transitions_unmapped` names
  each.
- **An overlay's growth:** a popover keeps its full size as it opens and
  closes, whatever `popover.entrance_scale` states, and fades over the
  growth's transition. A dialog's box grows from `dialog.entrance_scale` and
  goes back to it, its content at its full size and cut off at the box.
  gpui scales no element with its text:
  `Window::paint_glyph` paints every glyph at its own size under no
  transformation, in GPUI Fast too, whose `Window::with_glyph_transformation`
  is private to it, and a text laid out at another size in each frame would
  break its lines anew. `widgets::entrance_scales_unmapped` names each scale.
- **Fades by state:** where a theme states a part's `fades`, each following
  some of the part's states with a progress of its own, the widgets mix its
  fill, line, opacity and shadows, a tab's and a check label's focus line and
  a step arrow's and an editable combo box's arrow's colour; a fade that
  follows `DISABLED` is drawn of a button and a segment, any other part being
  disabled at once. A part that
  states fades, an empty list too, does not read its `transition`: a fade of
  any other property, or of a part the widgets draw by its `transition`
  alone, is a change at once, and `widgets::fades_unmapped` names each.
- **A dock's small buttons** (zoom, the panel's menu, a tab's close button,
  the buttons that fold a dock) are gpui-component's ghost buttons, hovered in
  `accent`. Its tab groups build them with no hook, and a panel hands in
  gpui-component's `Button` alone (`Panel::toolbar_buttons`), whose size and
  variant the group then sets. A `TabGroupRenderer` of one's own does not
  draw them as gpui-component does: its tab bar (`TabGroupSkin`) is
  crate-private, so the whole bar would be one's own, and what it needs is
  private too: only gpui-component makes `DockToggleEvent`, which tells an
  application that the user folded or unfolded a dock; the skin's close
  button setting and GPUI Kit 1.2.0's tab variant setting have no getter; the drag preview
  (`DragPanelPreview`) has a private field; and the tooltips and menu
  entries are translated through gpui-component's own locale. A panel's own
  buttons can be `widgets::Button`s in `Panel::title_suffix`.
- **`DataTable` scroll bar width & cell selection:** `DataTable` sizes its own
  scroll bars' box at a fixed 16 px, so a wider groove (21 px under
  `kde-breeze`) is cut to 16 px with its thumb off centre; turn them off with
  `DataTable::scrollbar_visible(false, false)` and lay `widgets::ScrollBars`
  round the table on `TableState`'s `vertical_scroll_handle` and
  `horizontal_scroll_handle`, which draws them at the theme's width. With cell
  selection on (`cell_selectable`) it paints `table_active` *over* a selected
  cell, which hides the text where the theme's row selection is opaque (every
  bundled preset but `windows-11`): wrap the table in `widgets::TableLayer`,
  which paints it in one of gpui's layers, so every text, path and icon of
  the table is drawn above all of its fills while what is painted after the
  table (a bar laid over it, a sheet) stays above the whole of it.
  The focus ring a theme states for `list.row` lies above the cells in it
  too; outside one a selected cell covers the ring where it lies over it.
- **Lists and tables:** a selected row takes the bar of
  `list.selection_indicator` at its highlight's start where the theme states
  its fill. `widgets::ListRow` draws `list.highlight` at the
  row's state inset by its margin, with its outline, and letters the row in
  `list.item_label`, right to left from the right; in a list with alternate
  rows or grid lines, which every row is told (`ListRow::striped`, by a
  `SelectingList` where `SelectingListDelegate::striped` says so), the
  highlight is the row's whole box with square corners where the theme states
  `list.striped_highlight_fills_row`, as a table's rows are in any theme
  here; it draws nothing of its
  own for a right-clicked row (the model states no such state). Tell it and
  `TableParts` whether the view has the focus (`view_focused`): a selected
  row of a view without it is drawn with `UNFOCUSED_VIEW`, Qt's Inactive
  group. Mark the view's current row, the one the keys act on
  (`ListRow::current`): in a view with the focus it takes `list.item_focus`,
  in a row with an icon from the row's leading padding before the text.
  gpui-component's `List` and `DataTable` draw their current item as the
  selected one; `widgets::CurrentItem` keeps one apart from the selection
  as a Qt view does (kde-more.md K271, K273): the focus with none makes the
  first enabled row current, unselected; a press on no enabled item keeps
  the current item, and with none current makes none current; rows
  replaced leave none, and `TableMirror::rows_replaced` clears the table's
  selection and keeps its scroll (K286, K355); its `key` moves it and says what to select, and
  with none current a moving key, a table's Tab and a list's Control with
  Left or Right select the first enabled row (K293). A press of the
  right or the middle button acts as one of the left (K293, K300). A `List`'s application
  holds one in its delegate, marks the row with it, and calls its `key`
  from the List's keys; in a `TablePlace` the mirror holds the table's
  where the theme states a Qt item view (`list.interaction`, `kde-breeze`;
  under any other theme the table has no current cell, and component's
  `DataTable` answers its keys and presses itself, with no wait after a
  press and its own double click) (`TableMirror::current`), its keys move it, and `TableParts` frames the
  current cell, unselected, in `list.item_focus` while the table has the
  focus. In a table that selects rows the current item is still a cell
  (kde-more.md K274): a click makes its cell current, Control with a key
  or a press turns the row it reaches over, unselected where it was
  selected, else selected (K274, K277), a press unselecting it at its
  release over the row, as KDE's views that select one row (probe Q11,
  K554), and the frame stands only while
  its row is unselected; in a table that selects cells Control with a key
  selects the cell it reaches alone, as the key without Control
  (K294). Page Up and Page
  Down move by the rows wholly in view, a list's by one fewer (K274 (1),
  K275 (3)). The keys step over the rows `TableSource::row_disabled` names,
  or stop short of them, Tab leaving the table where its wrap would land on
  one; a press on a disabled row, a column's header or the room below the
  rows gives the focus and keeps the current cell and the selection
  (K274 to K277), also where the theme states no `list.interaction` and the
  keys and presses are gpui-component's `DataTable`'s;
  Control with Home and End moves the current cell in a table that selects
  columns or nothing too, whose source names no selection mode (K256,
  K1182, K1184), and a press on a column's header in one that selects
  nothing makes the column's first cell current (K1184);
  `CurrentItem::removed_skipping` and `inserted` keep the
  current item with its row, and `TableMirror::rows_inserted` and
  `rows_removed` the table's selection too. Where the current row is
  removed, the row made current in its place is chosen, and the view
  scrolls the least that shows wholly the place that row itself held
  before the removal (the first row after the removed rows, or the row
  before them where none follows), none where that place is wholly in
  view, then as far as the rows left allow, as KDE's views do (K275 (7),
  K285, K297, K298, K354). The new current row then stands as many rows
  above that place as were removed before it: it can lie out of view
  above, by one row for one removed above the view, by n for n, and also
  where the current row lay below the view and at least as many rows were
  removed before it as the view shows whole. With every row left disabled
  the row before the removed ones is current, unselected (K287). Two
  differences are gpui's list's, below the widget: where a scroll reaches
  the end, gpui stands the last row at the view's bottom, where KDE's view
  stops at the rows left less the whole rows it shows and leaves the
  fraction blank below (K298: 5.28 rows for 6; End and Page Down alike);
  and the mirror scrolls a row into view by whole rows, as KDE's default
  views do (K274 (1), K296), so in a view the wheel left at part of a row a
  row below the view is brought to a whole row's top, where KDE's
  per-pixel view scrolls the least pixels (K354: 84 where whole rows give
  96 in a list, 134 where they give 150 in a table). A row taller than
  the view is shown from its top, from above, from below and where it
  covers the view, as Qt shows one (probe Q10, K540).
  `CurrentItem::reordered` and `TableMirror::rows_reordered`, told
  of a sort or a move, keep the current item and its selection on their
  item, and scroll nothing (K289). A press on a row of a `TablePlace`
  table, of any button and with Control or Shift too, scrolls nothing: the
  double-click interval and `timings.row_reveal_extra_ms` later (kde-breeze's
  100 ms; `timings.row_reveal_wait_ms()`,
  counted from the press, a second press that
  makes no double click starting it anew; probe Q6, K503, at 250, 400
  and 900 ms) the view scrolls the least whole
  rows that show the item then current, wherever a sort, a move, an insert
  or a removal took it, as KDE's views do (kde-more.md K348, K303, K362,
  K363); any key the table receives with the focus, one that changes
  nothing too, Ctrl+Tab and a Tab the table keeps, and any scroll in
  between end the wait with nothing scrolled, while the focus leaving does
  not, nor a key that reaches another widget, a Tab or Shift+Tab that takes
  the focus out included, nor a press on the scroll bar's handle released
  where it was pressed (a move under half a device pixel is no scroll); a
  press on a disabled row or below the rows starts none, and a theme that
  states no interval or no `timings.row_reveal_extra_ms` none; a
  `SelectingList` and a `SelectingTree` wait by the same rule. A second press of the same button on the same
  cell, less than the interval after the first press and within the
  theme's double-click distance of it on each axis
  (`timings.double_click_distance_px`, kde-breeze's 5 px; gpui's own count
  where the theme states none), the press just before it anywhere in the
  table, is a
  double click: it changes neither the current cell nor the
  selection and tells `TableEvent::DoubleClickedRow` (probes Q1 and Q6,
  K465, K500 to K505; probe Q10, K537, K541: left, right, left
  within the interval are three presses, each starting the wait anew, and
  (4, 4) px apart is a double click); of the left button it ends the wait
  with nothing scrolled, of the right or the middle it leaves the wait the
  first press started (probe Q11, K552). The press after a pair is a
  first press, where the pair lay on two rows or its second on a disabled
  row too (K549, K550). `widgets::PressSeen` tells a double click by
  that rule for an application's own view. A click on a disabled row tells
  the application nothing (KDE's views tell `clicked` at its release,
  K551; `TableEvent` has no click). A
  press on component's scroll bars, which it
  lays over the rows' far end and over the table's bottom, is the bar's,
  not the row's under it.
  Escape on a focused `TablePlace` table changes neither the current cell
  nor the selection, and the table keeps the focus, as KDE's views do
  (kde-more.md K381), where gpui-component's table clears its
  selection; with nothing selected the key goes on as component lets it;
  in a dialog it closes the dialog, the selection kept (probe G5,
  K445).
  A modifier pressed alone ends the wait as a key does; a key's release,
  Control's after Control and a press too, ends nothing (probe G4,
  K444). A scroll put back before the next frame is not seen. A press
  on an enabled row's header in a cell-selecting
  table selects the row and scrolls it into view at once, with no wait,
  as gpui-component's strip and KDE's do, the row's first cell current
  and Down then the one below (K273 (1)). Two of KDE's
  measured results are taken for defects and not copied (the design
  ruling's D1 and D2). A list's Home, End, Page Up and Page Down where the
  row they would reach is disabled: KDE's list does nothing, even with
  enabled rows on the way (kde-more.md K275 (2), (3)), while KDE's table
  goes to the nearest enabled row short of it. The list's is taken for a
  KDE defect and not copied: both views go to the nearest enabled row short
  of the key's target. A table taking the focus while its first row is
  disabled: KDE's table makes no cell current, and Down, Up and Space then
  do nothing, so the keyboard reaches no row (kde-more.md K275 (2)); KDE's
  list makes its first enabled row current. The table's is taken for a KDE
  defect and not copied: the table makes the first enabled row's first
  cell current, unselected, and with none current a moving key makes it
  current and selected. Right to left a press on a row's header in KDE's
  table leaves nothing current and nothing selected, as its `selectRow`
  there does from code too (kde-more.md K1272): Qt 6.12.1 breaks
  `QTableView::selectRow`'s documented contract (doc.qt.io: it "Selects the
  given row in the table view if the current SelectionMode and
  SelectionBehavior allows rows to be selected") right to left (left to
  right, a press selects the row). A known
  deviation, not copied: a press on a row's header makes the row's first
  cell current and selects the row in both directions. `TableParts` draws a
  disabled row of an enabled view at `DISABLED`, never selected, its hover
  (where the theme states `list.interaction`) on the hovered cell alone, and its current cell's frame with `DISABLED`
  too (K275 (1), (5)). `widgets::TableParts` draws a `DataTable`'s header cells (`list.header`
  over the whole cell, hovered and pressed where the cell sorts, at
  `SELECTED` where `HeadCell::selected` says so; `list.header_separator`
  after every section but the one `HeadCell::last` marks; the sort arrow),
  the grid's lines `list.grid_width` wide (K818; gpui-component's 1 px
  where the theme states none),
  a row's selected fill, the fill and outline under the pointer (where the
  theme states `list.interaction` the hovered cell's, as KDE's table draws
  it, K217, K275 (1); elsewhere what a click selects: the whole row, past
  the last column too, and in a table that selects cells, which a
  `TablePlace` tells, the cell), the grid
  (`list.grid_shown`) and a selected row's or cell's text (`TableCell`), and
  lays a cell's content in the middle of a row higher than it, where
  gpui-component's own cell lays it at the top.
  Hand it the table's `header_row_height` and a column's own paddings
  (`HeadCell::paddings`, `TableCell::paddings`), so its parts fill the cells
  gpui-component lays. The application sorts in `HeadCell::on_sort`, which a
  click anywhere on the cell runs and which selects no column, one column at
  a time, telling the mirror of the new order (`TableMirror::rows_reordered`),
  and leaves its columns unsortable for gpui-component, whose own
  sort buttons, and its sort by several keys, an application that needs
  them keeps instead. Where a column is resizable gpui-component paints its
  own 1 px line in `table_row_border` (`list.grid_color`), `border` under
  the pointer, at the column's right edge after the cell; inside a
  `widgets::TableLayer` the header's separator is drawn over it, outside one
  under it. On GPUI Fast 0.1.25 the line lies over the separator in every
  table, `[toolkit]`: there the line comes after the separator in the scene
  that holds both, at a later draw order in a bordered table and in a
  borderless one outside a `widgets::TableLayer`, at the same order and a
  later place in a borderless one inside it; painted after the table the separators
  doubled, and drawn deferred they lay over what the window paints after
  the table too. gpui-component lays a `DataTable`'s columns from the left under
  a right-to-left layout as well; `widgets::TableMirror` lays them from the
  right, as a reversed `QHeaderView` does. The application implements
  `widgets::TableSource` (`TableDelegate`'s methods, the same defaults, each
  asked by the application's own column, and its own `row_disabled`) and makes the state with
  `TableMirror::state`; `widgets::TablePlace` takes the `DataTable` and sets
  its border itself, none unless `TablePlace::bordered` asks for
  gpui-component's (which keeps its rounded line and header round the
  table's own box, the box then as much wider, and `TableParts` round the
  header's fills at its outer top corners as gpui-component rounds its
  header; a `DataTable` bordered outside a place keeps theirs square), and,
  right to left, sets it
  at the room's right edge, as wide as its columns, with the header's empty
  area at its left; `TablePlace::around` lays an element of the
  application's own round the table in its box. Right to left the mirror resizes a column from its left edge,
  pins a column fixed at the start at the right, and its `TableParts` draw a
  section's separator at its left edge and its content one pixel right of
  its column, as Breeze does, and the empty area's on the column past its
  edge against the sections (K454); below scale 1 a section's separator
  is drawn at every scale, where KDE's clip leaves it out at some, which
  depend on the section's logical place that gpui's layout rounds away
  (K454: 4 of 12 readings); Home and End move to the first and the last
  column, at the right and the left. Left to right `TablePlace` ends the
  rows at the last column only where the theme says so
  (`list.rows_end_at_last_column`), else the table takes the room; right to
  left it ends them there under every theme, as gpui-component lays its box
  after the last column at its own end, which the mirror puts at the left.
  Each cell draws the grid's line on its own far edge, so a theme that
  states no line after the last column (`list.grid_line_after_last_column`
  `false`) under a shown grid leaves the parts gpui-component's
  (`Unmapped`). `TableState`'s own calls and events
  carry the indices component lays (`set_selected_col`, `selected_col`,
  `TableEvent::SelectColumn`, `MoveColumn`, `ColumnWidthsChanged` and the
  cells'): `TableMirror::column_at` maps one either way, and
  `TableMirror::follow` maps an event and keeps the widths it reports.
  Right to left a table opens at the application's first column that is not
  pinned; to open it elsewhere, scroll it with `TableMirror::scroll_to_column`
  before its first frame: a `TableState::scroll_to_col` made then, after the
  application turned the pinning off (`col_fixed`) in a table whose source
  pins a column, is replaced by that first column. A
  screen reader is still told a column's index from the left
  (gpui-component's `TableState::a11y_cell`). In a `TablePlace` a
  cell-selecting table's strip of row headers stands at the side of the
  application's first column, right to left at the right, in the
  header's fill with the header separator's line at its inner edge and
  under each section, a section whose row holds a selected cell in the
  header's selected fill, as KDE's vertical header (K152;
  `TableSource::row_headers` turns it off); outside one it is gpui-component's, at the left. It draws a 1 px
  line in `border` along the header row's lower edge, outside the cells it
  clips, so a theme whose header has a bottom line of its own (`kde-breeze`)
  shows two lines there, unless `render_header` hands its row through
  `TableParts::header`, which draws the header's own line in that one's place
  and `list.header_rest` beyond the last section. It fills a
  whole row under the pointer, in the `table_hover` token
  (`list.highlight(HOVER)`'s fill), without the theme's outline, where
  KDE's table fills the hovered cell alone: `TableParts::row` covers it
  with the row's own ground, and draws the hover over the whole row, or
  `TableParts::cell` on the hovered cell where the theme states
  `list.interaction` (kde-more.md K217, K275 (1)).
  `widgets::ViewFrame` draws `list.container` round a view and its scroll
  bars: give it, and the bars by `of_view`, the view's focus handle, and turn
  a `DataTable`'s own line and ring off (`bordered(false)`, as a
  `TablePlace` sets it unless asked, and `FocusableExt::focus_ring(false)`),
  as its frame shows the keyboard focus
  under every theme that states a way to. Where the frame's corners are too
  round for a square view (`adwaita`) the view is cut by the line's inner
  edge, its rows at the frame's full inner width: GPUI Fast clips it there.
  Official GPUI clips to rectangles only: there a view of the connector's
  rows alone (`ViewFrame::rows_cut`, a list of `ListRow`s) has them cut their
  fills by that edge. Any other view, whose own square fills (a `DataTable`'s
  ground, a `Tree`'s rows) nothing can cut there, runs the full inner width
  where the frame is told what lies round it (`ViewFrame::ground`, the
  showcase's `colors.window.background`): the frame draws its round corners
  again after the view and under its focus ring, past the curve in that
  ground and its line over it, where its looks allow it (one look on quarter
  circles, no shadow, a line of one colour or none). A frame laid smaller than
  twice its corners' radius, whose corners are then quarter ellipses, keeps
  its view at the full inner width without the corners drawn again (a view's
  frame is normally larger). The theme cannot know
  what stands behind a frame (a card, a sidebar), so pass the ground your
  frame stands on. Told no ground, or of another look, such a view is moved
  in until its corners touch that edge, by 2.3 px under `adwaita`. Not measured: whether GTK draws a line on a
  boxed list's first or last row (a focus ring) at the round corner, which a
  `ListRow`'s square focus line would cross under `rows_cut` alone.
- **Disabled views:** a view is disabled as a whole: every part of it is asked
  with `DISABLED`, its selected row with `SELECTED` too. Under the pointer a
  disabled part is asked with `HOVER` as well, as Qt draws a disabled view,
  only where the theme states how its kind behaves: `list.interaction` for a
  list's, a tree's and a table's rows, `sidebar.interaction`,
  `tab.interaction` `QTabBar`, `scrollbar.interaction` `QScrollBar`,
  `menu.interaction` for a `MenuBar`'s title, `input.interaction` for a field,
  `combo_box.interaction` for a `DropDown`'s text and `button.interaction` for an
  `Expander`'s header and a segment, which have none of their own
  (`kde-breeze` states them all). Elsewhere it stays as at rest, as
  gpui-component's disabled parts take no hover. A label the theme gives no
  `DISABLED` colour of its own and no `colors.disabled_opacity` below 1 (the
  tabs, side bar items, table headers and expander titles of `material-3`,
  `windows-11` and the macOS presets) takes `colors.disabled_text`, and so does a
  drop-down's arrow whose colour the theme leaves unstated and a mark beside a
  label (an expander's arrow, a button's or an item's icon) in a colour the
  theme states no `DISABLED` one for; a chosen part (an
  item, a segment, a tab) keeps its selected label where the disabled text
  could hardly be read on its fill (the macOS presets' accent fills). Where the
  opacity is below 1 a disabled widget fades as a whole (platform-facts.md
  §2.1.6): gpui has no group opacity, so a label or a mark on a fill that fades
  with it and is opaque as stated (a chosen item, segment, tab or row, a primary
  button, a check box) is drawn in the opaque colour that its own at the opacity
  gives over what lies under that fill.
  `Sidebar`, `TabBar`, `Expander`, `ScrollBar`, `ScrollBars`, `scroll_area`, `ViewFrame` and
  `TableParts` take `disabled`, a `MenuBar` `disabled` and `set_disabled` (its
  fill and every title, and no menu opens); a `ListRow` takes `view_disabled` for that and
  `disabled` where the row alone is. gpui-component's `List`, `Tree` and
  `DataTable` have no such state, so there the application draws the parts
  disabled in a disabled `ViewFrame`, which takes presses and the focus from
  the view, and, where the theme states `list.interaction` `QtItemView`
  (kde-breeze), stops the wheel over it, so the view keeps its place as a
  disabled Qt view does (K470), the kit's view scrolling elsewhere; the area
  round it scrolls by that wheel, as Qt's does (K776), only where the frame
  is given its handle (`ViewFrame::wheel_to`): the kit's views take the
  wheel themselves (a `DataTable`'s `ScrollableMask` stops it in the capture
  phase), and GPUI Kit has no way to make their scrolling inert, so the
  frame stops the wheel and steps that area itself. A disabled
  `DataTable` needs all of `TableParts`' parts, `header` included, which
  paints the room below its last row in the disabled colours, inside a
  `TableLayer`, and `striped` where the application stripes it; its own
  scroll bars stay as they are, so lay `ScrollBars` there.
  A `Tree` takes the rows as `ListItem::from(ListRow)`, each given its place
  (`ListRow::tree`).
- **Theme parts with no widget to draw them:** `list.drop_indicator` (no list,
  tree or table here takes a drag and drop of its rows), `toolbar.handle` (no
  toolbar can be moved), `toolbar.extension_button` with its
  `toolbar.extension_arrow` (no toolbar gathers the items it has no room for
  into a menu: gpui-base's `Toolbar` lays them out and moves the focus,
  nothing more), `toolbar.menu_arrow_room` (a `Button` with a menu opens it
  from anywhere on it, and has no part of its own for that), and
  `input.helper_text` and `text_area.helper_text` (no field here shows a text
  beside itself). The theme states them, and no call of this connector reads
  them.
- **Labels of several lines:** a `Button`, `Checkbox`, `Radio`, `Switch`,
  `SegmentedControl`, `Expander` title, `Message`, tooltip, dialog title and
  toast lay their lines at the style's `line_height` with its `line_gap`
  between two of them, and a push button's label stands in a box of an even
  width and height where `button.even_label_box` says so (KDE's). What
  gpui-component draws, and what an application puts into a `Link` or a
  `ListRow` itself, is laid by GPUI at one line height, without the gap.
  A text area (`TextField::area`) lays its lines at `text_area.text`'s line
  height, but a `line_gap` other than 0 between the wrapped lines of one
  paragraph (KDE's below 0, under a face with a negative leading) is not drawn:
  gpui-base lays every line of its editor one line height below the one
  before, wrapped or not, and has no setting for the space between them.
- **Strokes, corners, fills:** GPUI paints a border over the fill inside its
  bounds, so a translucent `Center` or `Outside` stroke shows the whole fill
  under it, and gives a quad one border colour: a per-side stroke of one width
  with at least three solid sides of one colour is drawn as that uniform
  stroke (`Stroke::prevailing`), the fourth side's colour not drawn. Another
  per-side stroke leaves gpui-component's own line on its widgets (the
  sidebar's takes the stated side's colour), and `lines_unmapped` names each
  such line of a theme by its home; `geometry::status_bar` and
  `geometry::toolbar` draw every side the theme states, each its own width,
  and the theme-drawn controls draw one whose sides share one colour on
  those sides; both report one of several colours `Unmapped`, but for the
  controls whose frame draws each side in its own (the switch's track and
  knob, the progress bar, a chosen tab without flares; `border_colors` of
  their looks), which report only sides no two opposite ones of which are
  one line.
  `widgets::PartFrame` draws a part's box itself: its line lies inside the box
  and its fill ends where the line's alignment says (under the whole line, at
  its centre line or at its inner edge), and a per-side stroke is a quad per
  side, each in its own colour; beside a round corner, where all four sides
  have a line and the left and the right, or the top and the bottom one,
  share theirs, that line is the corners' and a side of another colour or
  width (Windows' darker bottom edge on its round buttons, combo boxes and
  text fields) is drawn on its own edge, as high as it is wide. Of other sides it
  draws the prevailing line there (`Stroke::prevailing`) where they reduce
  to one, and reports the part `Unmapped` where they do not.
  Every other painter, every widget gpui-component draws, fills a part under
  the whole of its line. A selected tab that curves out at its feet
  (`tab.active_outward_corner_radius`) or whose line `PartFrame` cannot draw
  (kde-breeze's, open at its bottom beside its round upper corners, K249)
  ends its fill by the line's alignment too, and down its flares a
  translucent line outside the fill is drawn in its colour on the bar. A
  slider's handle whose theme states its line is a `PartFrame` in every
  state. Under an opaque line that shows on
  the pixels the line covers partly, the rim of a round corner, where Breeze shows what
  lies behind the part (kde-more.md K215): a button up to 20 steps of 255 on 56
  pixels, a slider's handle 37 on 96, a selected row 83 on 64, a pressed menu
  item 71 on 64, a text field 7 on 40, a panel on its window 9 on 40, on a
  contrasting ground 112 on 60 (design run 13, `kde-measure/fill-extent/`).
  `widgets::PartFrame` draws continuous corners (macOS 26's and iOS's) as a
  path of their own, the shadows round them on the same curve, and a linear
  gradient as gpui's between each two of its stops, one of more than two only
  along a side; an inner shadow, a focus ring, a view cut to its frame's
  corners and every part gpui-component draws render them circular. A pill is gpui-component's full radius; differing per-corner
  radii outside `PartFrame`, and concentric ones, are `Unmapped`. Any other
  layered fill is drawn in its fallback solid colour, and one of other
  gradients alone is `Unmapped`. gpui-component's own theme takes one colour a
  part: `apply` fails for a fill of gradients alone at rest where it takes that
  part's (a button, a progress bar, a slider, a switch), not for a checked
  one. A table's header
  (`list.header`) or its rest (`list.header_rest`) with a line along its top,
  left or right side is `Unmapped` for every table, `widgets::TableParts::new`
  failing: a bordered `TablePlace` rounds the header's top corners, which such
  a line would run square past, and the parts are made before the table
  knows whether it is bordered. A line along its bottom alone maps.
- **A radio's ring:** GPUI anti-aliases its 1 px line in its own way: at scale
  1 a pixel of an unchecked radio is up to 3 steps of 255 off Breeze's in the
  light scheme and 4 in the dark. A path of two discs, the other way GPUI has,
  is further off. A checked one's line is laid twice, as Breeze lays it
  (kde-more.md K211), and GPUI's difference with it: up to 21 and 24 steps on
  the eight pixels where the ring leaves its box's edge, at most 9 elsewhere. A
  disabled check box's or radio's line is laid once, not twice.
- **No font at all:** GPUI panics where neither a text's family nor one of its
  own fallback families is installed (`TextSystem::resolve_font`, on both
  engines), and it has no form that reports it instead.
- **A part's outer shadows:** `widgets::PartFrame` computes them per device
  pixel as a nine-slice (its four corners and four strips, built once for a
  look and the box's place within a device pixel, and laid out at any size),
  or, where the box is too small for strips, within the window's content
  mask; at most 8 MiB a shadow, its tables and its patches (the budget of
  the iced connector's painter), and at most 8 MiB of them kept from one
  frame to the next. A part whose shadow numbers are not finite, or whose
  shadow passes that round an empty box at scale 1, is `Unmapped`; a larger
  part or scale that passes it is drawn without its outer shadows, and
  `widgets::dropped_shadows()` names it. A pixel the part's edge crosses holds the shadow by the
  share the box leaves of it, as the fill's anti-aliasing lays the fill over
  it; GPUI puts a quad's straight edges on device pixels, so off the device
  grid such a pixel shows the fill wholly or not at all, and the two mix by
  area at the round corners only.
- **Toggles:** gpui-component fills a `Toggle` that is on with `accent`, its
  menus' highlight, and has no token of its own for it. Lay
  `geometry::toggle_checked` over it for the theme's checked push button, or
  `geometry::toggle_segment_checked` in a segmented `ToggleGroup` for the
  theme's selected segment; `widgets::SegmentedControl` draws the whole
  control. The hover of a `Toggle` that is off stays `accent`: it sets that
  style itself, over the caller's.
- **Buttons:** this is gpui-component's `Button` with `geometry::*` and
  `variants::*`; `widgets::Button` draws each variant's line and a checked
  button's hover and press. gpui-component draws a `.primary()` Button without
  a border, so the primary body's stroke is not drawn. It gives a selected Button no hover
  or press style, so a checked button (`geometry::button_checked`,
  `toolbar_button_checked`, `ghost_button_checked`) keeps its checked look
  under the pointer and pressed; `button_checked` draws the checked edge at
  `geometry::button`'s width, and a checked stroke stated at another width is
  `Unmapped`, its fill and label then not applied either. The bordered,
  default and toolbar variants are custom variants, with one border colour for
  hover and press, so a pressed stroke stated apart from the hovered one is not
  drawn. A custom variant draws the hovered label and keeps the rest label
  pressed, so a pressed label stated apart from the rest one is not drawn; a
  hovered label stated without the stroke or fill that builds the bordered or
  default variant is not drawn either. A tinted `Icon` takes one colour, the
  tint of the state its button is built in
  (`geometry::toolbar_button_icon_color`, `ghost_button_icon_color`), and
  keeps it under the pointer and pressed; an untinted one takes the button's
  text colour, so under the pointer it follows the hovered label. The
  lightened icon `kde-breeze` states for a hovered or pressed tool button
  (`IconRenderingMode::Lightened`) is drawn by `widgets::Button`, in one
  colour or its own.
  `geometry::button` and `geometry::toolbar_button_rest` lay the theme's margin
  round the frame (KDE's 1 a side) as gpui's margin, outside the Button's own
  box, which gpui tests a press against, so a press in the margin does not
  reach the Button, where KDE's push buttons take it on their left, right
  and top (K1075) and tool buttons on every side (K149); room inside that box would
  put the Button's fill and border at its edge, and a wrapper round the
  Button with the margin as its padding and an `on_click` would take the
  press without the pressed look, which the Button draws from its own box
  alone. `widgets::Button` lays the margin as room of its own, which takes
  the press and shows it, but for a push button's below its frame under
  `button.interaction` `QAbstractButton`, which takes neither (K1075).
- **Text fields:** `widgets::TextField` fades each part of a disabled field
  once, by `disabled_opacity`, but not one the theme states another look for
  while disabled; an opacity stated for a step button's arrow while disabled
  is that button's own, at its bound too, and a disabled field's comes over
  it; the selection and a misspelled word's wave, which no theme
  states a disabled look of, are always faded; the text on a faded fill, the
  selected text on the selection's, as one with it where that fill is opaque,
  but the letters an application decorates, which fade alone. gpui-base halves the alpha
  of a disabled field's text and placeholder, and gpui-component fades a
  prefix and a suffix by half in their own boxes, so they are handed the
  colours at twice their alpha and are drawn in exactly the stated ones. A
  masked (password) field draws no decoration: its whole text takes the
  selected text's colour while all of it is selected, and so do a prefix and
  a suffix that take the field's text colour; with a part of it selected it
  keeps the text's colour. A column of the number field's step buttons is placed by
  `TextField` itself, at the trailing end, so it is mirrored right to left
  (gpui-base lays its own column in a row it does not mirror).
  Under a theme that states `input.wheel_steps` true, `TextField::number_field`
  takes a notch of the wheel as 3 of gpui's lines. That is what gpui sends on
  Linux, and on Windows while the system's wheel setting is 3; with another
  setting a notch there is more or less than a step. On macOS gpui hands on the
  lines the system counts, so a turn it counts as one line is a third of a step
  (macos-rows.md F2I-8). Under `WinUiTextBox` each event of the wheel is one
  step, whatever its size, and only while the field has the focus (windows.md
  E66).
  A text field's context
  menu is a `widgets::Menu` with gpui-component's rows where the menu is not
  the system's (all but macOS and Windows), lettered in English unless the
  application sets `widgets::InputMenuLabels` (`InputMenuLabels::set_global`),
  as gpui-component's translations of them are private. A menu set on the
  `Input` itself (`Input::context_menu`) does not show, as its rows cannot be
  read: `TextField::context_menu` hands the application the menu's rows to
  add to, or to replace.
- **gpui-component's own fields, selects and segments:** drawn by the
  application without `widgets`, they keep upstream's look whatever the
  theme states. A `Textarea` pads its text by its `Size`'s editor padding
  inside the root (`Size::Medium`, upstream's default, 10 across and 8 down);
  sized `Size::XSmall` that is 4 across and 0 down, and a stated side below
  it (adwaita's 0 across) stays the editor's there as well
  (`geometry::text_area`, at `Size::Medium`, and
  `geometry::text_area_xsmall`); `widgets::TextField::area` draws it as
  stated. An `Input` halves the
  alpha of a disabled field's text and placeholder (gpui-base 1.2.0
  `input/base/element.rs`), and rings a focused field in `ring` as *Focus
  look* says; `widgets::TextField` hands that text at twice its alpha and
  draws the theme's frame and ring in place of upstream's. A `Select` draws
  its arrow in `muted_foreground` in every state (gpui-component 1.2.0
  `select.rs`, `Caret`); `widgets::DropDown` draws it in
  `combo_box.chevron(state)`. A segmented `TabBar` pads its segments
  `SEGMENTED_TRACK_PADDING` (0.25 rem) left and right inside its track;
  `widgets::SegmentedControl` pads them by `segmented_control.track`'s stated
  sides, kde-breeze's 0, and draws the track's fill and line only where the
  theme states them.
- **A Markdown `TextView`'s lists and quotes:** the connector refines inline
  code (`geometry::inline_code`: `rich_text.code` and `code_label`), a
  quote's fill, line, padding, text and margins (`geometry::blockquote`;
  kde-breeze's 40 at either side, K745), the markers' colour and, where the
  theme states `block_spacing`, the marker's column (`geometry::list_marker`:
  `list_indent` its least width, `bullet_gap` after the marker, kde-breeze's
  40 and 3, K743), each where the theme states it, and `geometry::paragraph_gap`
  gives `block_spacing` (kde-breeze's 6, K797) for
  `TextViewStyle::paragraph_gap`, divided by the window's rem size. gpui-base
  refines only the marker's column of an item's first line (gpui-base 1.2.0
  `text/node.rs`, `render_list_item_row`), so the rest of the list stays its
  own: the glyph "•" or the number, not `rich_text.bullet`'s disc
  (kde-breeze's 6 x 6, K743); a continuation paragraph and a nested list
  indented 1.4 body sizes, not `list_indent`; the items a quarter body size
  apart, not `block_spacing`. One refinement serves every level of quote,
  so a quote inside a quote takes its right margin again, where Qt keeps
  one (K796). A `MarkdownExtensions` entry of one's own does not reach these
  either: gpui-base draws a block of one's own that stands for a list item
  as an empty box, and a whole list or quote of one's own is one block, so
  a selection or a range highlight inside it takes all of it.
- **A struck-out text's line:** gpui draws a strike-through at its own
  place in the line, worked out from the line's height and the font's ascent
  (gpui 0.3.0 `text_system/line.rs`, the strikethrough's origin in
  `paint`), the caller giving only its thickness and colour, so KDE's place,
  `strikeOutPos` a third of the ascent above the baseline (kde-more.md
  K1006), is not laid where gpui-base's Markdown strikes a text out.
- **A password field's mask:** gpui-base draws each character of a masked
  `Input` as its own `MASK_CHAR`, "•" U+2022 (gpui-base 1.2.0 `input/mod.rs`,
  crate-private), so `input.password_mask` (kde-breeze's "●" U+25CF, K823)
  cannot be honoured; nor can an `input.password_reveal_ms` above 0, as
  gpui-base's `Input` has no setting for how long a typed character shows.
- **Focus look:** gpui-component styles a focused control after the caller's
  style, with no hook: its border turns `ring`, or a borderless one gets a
  1 px line inside it (on a borderless button that is neither a ghost nor
  unpadded, in its text colour at 60 %), with a 3 px band of `ring` at alpha
  0.5 round it while `Theme::focus_ring` is on (see *Keyboard focus* under
  [Features & backends](#features--backends)). Its text field, `Select` and
  `Combobox` show it on any focus, a click's as well as a key's;
  `widgets::DropDown` shows the theme's ring by the theme's trigger. A `Button`,
  `Checkbox`, `Radio`, `Switch` and `Toggle` show it only while the last input
  was the keyboard: not at a click, also under a theme whose ring shows on any
  focus; at the next key press, whichever way the focus arrived (under a
  keyboard-only theme the 1 px line or the border in `ring` then, since the
  band is off for a focus that arrived by a click); and no longer once the
  pointer moves. Its `Tab` and `Slider` keep rings of their own that
  `Theme::focus_ring` does not switch. `widgets::Button` draws the theme's ring
  in its place, kept from the focus's start until the focus moves.
- **Expander edge:** `geometry::accordion` gives the edge's colour (and a width
  of 0 where the stroke is stated as none or `frame_enabled` is false, as
  under `kde-breeze`) but not a stated visible width: its one refinement lands
  on the `Accordion`, edged on every side, and on each `AccordionItem`, edged
  at the bottom, so upstream's 1 px stands where the macOS presets and
  `ios-13` state 0.5 px. `geometry::accordion_content`, for
  `AccordionItem::content_style`, gives `expander.content`'s fill and padding
  but leaves the last item's lower corners square, which
  `widgets::Expander` rounds. gpui-component's `Accordion` draws its arrow, a
  `ChevronDown` after the title, itself; `widgets::Expander` draws the theme's
  arrow, side and frame.
- **Match highlight:** a `Select`, `Combobox` or `Command` with
  `highlight_matches(true)` draws the match in `list_highlight_foreground`,
  which `apply` fills with the resting text colour, since the model states no
  match colour; `SearchableListItem::render_highlighted` draws a match that
  keeps the row's own text colour. `widgets::match_highlighted` sets each
  match on `colors.find_highlight` where the theme states it, as
  `widgets::DropDown::highlight_matches` does.
- **Select key:** Qt's buttons also toggle on the Select key; gpui names no
  such key, so the theme-drawn `Checkbox`, `Radio` and `Switch` answer Space
  alone.
- **Markdown task box:** gpui-base draws its box and mark from two pictures in
  its own file (`text/node.rs`); a Markdown extension can replace the list item
  but not keep its click, whose handler is private to gpui-base's node
  rendering, so the theme's mark does not reach it.
- **Scroll bounce and the wheel's chain** follow `layout.overscroll` and
  `layout.scroll_chaining` where the theme states them in `widgets::scroll_area`
  and `widgets::WheelChain` only. Elsewhere gpui-base bounces by build target
  (macOS, iOS and Android), never under reduced motion, and hands the wheel on
  at an area's end.
- **Composed text is underlined by gpui-base's own line:** 1 px, solid, in the
  text's colour, in gpui-component's inputs and `widgets::TextField`, a fixed
  `UnderlineStyle` with no setting, so it equals KDE's line only where the
  font's underline is 1 px thick.
- **Text rendering:** `apply` sets the `App`'s text rendering mode from the
  theme's `typography.rendering` (KDE's from `kdeglobals`): LCD where it
  states a subpixel order or subpixel antialiasing, greyscale otherwise, and
  greyscale for antialiasing off too, as gpui has no mode without
  antialiasing (the edges stay smoothed). gpui obeys no hinting: its Linux
  text systems rasterise hinted and lay out unhinted whatever the setting
  (gpui_renderer_wgpu 0.3.0 and gpui-fast-wgpu 0.1.23 `cosmic_text_system.rs`,
  `rasterize_glyph`, `layout_line_no_separators`), and the subpixel order is the
  platform's, read from the output (gpui_platform_linux 0.3.0 `window.rs`):
  the theme only switches LCD on or off. A theme that states neither
  antialiasing nor a subpixel order leaves the application's mode. windows-11
  states greyscale, as WinUI draws its text greyscale with ClearType on too:
  gpui's text then has no LCD colours on Windows or elsewhere, and a mode the
  application set itself is replaced while the theme is installed. How a
  glyph's coverage becomes its alpha (`typography.rendering.coverage`) has no
  public setting: gpui's wgpu renderer corrects it by a gamma and a contrast
  only its environment variables change (`GPUI_FONTS_GAMMA`,
  `GPUI_FONTS_GRAYSCALE_ENHANCED_CONTRAST`,
  `GPUI_FONTS_SUBPIXEL_ENHANCED_CONTRAST`; gpui_renderer_wgpu 0.3.0
  `wgpu_renderer.rs`), so there dark text is lighter than GNOME's and KDE's and
  light text heavier, as both lay the coverage as it is. Unset, the variables
  stand at a gamma of 1.8 and a greyscale contrast of 1, what windows-11
  states for its greyscale text. On Windows gpui takes the gamma and the
  contrasts of DirectWrite's own settings instead (gpui_platform_windows 0.3.0
  `direct_write.rs`, `system_font_rendering_params`), whatever the theme
  states.
- **A text's width as Qt measures it:** where the theme states
  `typography.text_metrics` `QtFontMetrics` (kde-breeze), a
  `widgets::DropDown` sized to its rows measures each row and its placeholder as KDE's Qt does
  (`QFontMetrics::boundingRect`, kde-more.md K251, through
  `native_theme::fonts::qt_bounding_width`; a text of Latin, Greek and
  Cyrillic items, or with U+200F, item by item as Qt boxes it, through
  `native_theme::fonts::qt_bounding_width_items`, K323) on Linux and FreeBSD
  with feature `system-fonts`, from the face `native_theme::fonts::system_face`
  chooses for the family, weight and slant gpui is asked for, a variable face
  at its default instance where that is the weight and slant asked
  (`TextWidthFace::at_default_instance`, K323): gpui gives no face's bytes, so
  where gpui draws another face (a family of several widths, fonts the
  application added) the width is that face's. Elsewhere, and for a text of
  other scripts mixed or with a right-to-left character, a face of another
  weight or slant than asked, a variable face at another instance, a
  character the face lacks, or at a scale of 1 a glyph FreeType's
  auto-hinter does not hint as Latin, it takes the text's advance, up to a
  few pixels off Qt's.
- **Observer assumptions:** `apply` assumes it owns `gpui_base::Theme` and the
  12 private base-palette fields; loading a theme via `ThemeRegistry` under the
  same display name replaces the connector's colours.

## Showcase

```sh
cargo run -p native-theme-gpui --example showcase-gpui
# Live OS theme tracking via on_theme_change:
cargo run -p native-theme-gpui --example showcase-gpui --features watch
```

It shows gpui-component's widgets under the native presets and palettes, with
live theme switching, a widget inspector that shows what the theme sets on the
widget under the pointer, a 140-field colour map and a 108-icon gallery. Its
flags include `--theme`, `--palette`, `--variant`, `--tab`, `--icon-set` and
`--screenshot` (macOS and Windows; on Linux the capture scripts take the
window).

## Gallery

### Linux

| Light | Dark |
|---|---|
| **KDE Breeze**<br>![KDE Breeze Light](docs/assets/linux-kde-breeze-light.png "KDE Breeze, light") | **KDE Breeze**<br>![KDE Breeze Dark](docs/assets/linux-kde-breeze-dark.png "KDE Breeze, dark") |
| **Material 3**<br>![Material Light](docs/assets/linux-material-3-light.png "Material, light") | **Material 3**<br>![Material Dark](docs/assets/linux-material-3-dark.png "Material, dark") |
| **Adwaita + Catppuccin Latte**<br>![Adwaita with Catppuccin Latte, light](docs/assets/linux-catppuccin-latte-light.png "Adwaita with the Catppuccin Latte palette, light") | **Adwaita + Catppuccin Mocha**<br>![Adwaita with Catppuccin Mocha, dark](docs/assets/linux-catppuccin-mocha-dark.png "Adwaita with the Catppuccin Mocha palette, dark") |

### macOS

Captured on GitHub's `macos-26` runner (macOS 26.7.2); `macos-monterey` covers
macOS 12–15, `macos-tahoe` is macOS 26. `macos-golden-gate`,
macOS 27, is not captured on that runner.

| Light | Dark |
|---|---|
| **macOS Monterey**<br>![macOS Monterey Light](docs/assets/macos-macos-monterey-light.png "macOS Monterey, light") | **macOS Monterey**<br>![macOS Monterey Dark](docs/assets/macos-macos-monterey-dark.png "macOS Monterey, dark") |
| **macOS Tahoe**<br>![macOS Tahoe Light](docs/assets/macos-macos-tahoe-light.png "macOS Tahoe, light") | **macOS Tahoe**<br>![macOS Tahoe Dark](docs/assets/macos-macos-tahoe-dark.png "macOS Tahoe, dark") |

### Windows

Captured on GitHub's `windows-2025` runner (Windows Server 2025, build 26100;
GitHub has no x64 Windows 11 image). It reports the same metrics, fonts and
system colours as Windows 11 25H2, except the animation and drop-shadow
settings, which are off on Server.

| Light | Dark |
|---|---|
| **Windows 11**<br>![Windows 11 Light](docs/assets/windows-windows-11-light.png "Windows 11, light") | **Windows 11**<br>![Windows 11 Dark](docs/assets/windows-windows-11-dark.png "Windows 11, dark") |

## Links

- [API reference on docs.rs](https://docs.rs/native-theme-gpui)
- [Showcase source](examples/showcase-gpui/)
- [CHANGELOG](../../CHANGELOG.md)

## License

Licensed under any of

- [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0)
- [MIT License](https://opensource.org/licenses/MIT)
- [0BSD License](https://opensource.org/license/0bsd)

at your option.
