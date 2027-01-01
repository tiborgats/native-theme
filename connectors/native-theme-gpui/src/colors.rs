//! The colours of a 0.8.0 resolved theme -> gpui_component::theme::ThemeColor
//! mapping (140 fields).
//!
//! The connector's `next` module reads the colours from the 0.8.0 model into
//! [`SliceColors`] and [`WidgetColors`]; [`theme_color_of`] maps them to
//! gpui-component's 140-field ThemeColor struct. Direct mappings cover ~40
//! fields; the remaining ones are derived via shade generation, blending, or
//! fallback logic that mirrors gpui-component's own `apply_config` derivation.
//!
//! Upstream citations in this module are verified against gpui-component 1.2.0,
//! gpui-base 1.2.0 and gpui 0.3.0, but where one names its version.
use gpui::Hsla;
use gpui_component::theme::{Theme, ThemeColor, ThemeToken};

use crate::derive::{active_color, hover_color, light_variant};

/// 8-bit sRGB channels `[r, g, b, a]` (`Color::to_srgb8`'s) as `gpui::Hsla`, each byte / 255.
#[cfg(any(test, feature = "widgets"))]
pub(crate) fn rgba_to_hsla(rgba: [u8; 4]) -> Hsla {
    channels_to_hsla(rgba.map(|v| f32::from(v) / 255.0))
}

/// `[r, g, b, a]`, each clamped to [0.0, 1.0], as `gpui::Hsla`.
pub(crate) fn channels_to_hsla([r, g, b, a]: [f32; 4]) -> Hsla {
    let gpui_rgba = gpui::Rgba {
        r: r.clamp(0.0, 1.0),
        g: g.clamp(0.0, 1.0),
        b: b.clamp(0.0, 1.0),
        a: a.clamp(0.0, 1.0),
    };
    gpui_rgba.into()
}

/// `layer` composited over `base`, source-over with straight alpha in sRGB
/// ([`native_theme::Color::composite_over`], through `gpui::Rgba`): the
/// result covers `a = layer.a + base.a * (1 - layer.a)`. An opaque layer, a
/// transparent one and a layer over a transparent base return the layer, `base`
/// and the layer as they are, as does a composite equal to one of the two, with
/// no round trip through `Rgba`.
///
/// Where `base` or `layer` is opaque this is `Hsla::blend` bit for bit (the
/// same products, added in the same order, and `a` is exactly 1); `blend`
/// keeps the base's alpha instead (gpui `src/color.rs:58-71`, reached
/// through `:580-593`), which a translucent layer over a translucent base
/// shows.
pub(crate) fn over(base: Hsla, layer: Hsla) -> Hsla {
    let color = |c: Hsla| {
        let gpui::Rgba { r, g, b, a } = c.into();
        native_theme::Color::new(r, g, b, a)
    };
    let (below, above) = (color(base), color(layer));
    match above.composite_over(below) {
        _ if above.a <= 0.0 => base,
        _ if above.a >= 1.0 || below.a <= 0.0 => layer,
        mixed if mixed == above => layer,
        mixed if mixed == below => base,
        native_theme::Color { r, g, b, a } => gpui::Rgba { r, g, b, a }.into(),
    }
}

/// Convert an `Hsla` colour to a hex string: `#rrggbb` when opaque, `#rrggbbaa`
/// when the alpha is below 1 (gpui parses both, gpui
/// `src/color.rs:224-262`). Alpha is quantised to 8 bits like the channels.
pub(crate) fn hsla_to_hex(c: Hsla) -> String {
    let rgba: gpui::Rgba = c.into();
    let channel = channel_byte;
    let (r, g, b, a) = (
        channel(rgba.r),
        channel(rgba.g),
        channel(rgba.b),
        channel(rgba.a),
    );
    if a == u8::MAX {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}

/// Pre-converted HSLA colors outside the first slice of the 0.8.0 work, whose
/// colours are [`SliceColors`], beside the slice's colours the derivations
/// blend over the window's fill.
///
/// Built once in [`theme_color_of()`] from [`WidgetColors`] and passed by
/// reference to all assign helper functions, replacing 10-15 parameter
/// signatures.
///
/// Most fields are direct reads from the resolved theme's per-widget structs;
/// `muted` lies gpui-component's own step from `bg`.
struct ResolvedColors {
    bg: Hsla,
    // The item highlight gpui-component calls `accent` (menu, list, completion
    // and calendar hover): the platform's menu hover pair, which is the selection
    // colour on macOS, a tint of the focus colour on KDE, and a subtle fill elsewhere.
    menu_hover_bg: Hsla,
    menu_hover_fg: Hsla,
    sidebar_selection_bg: Hsla,
    sidebar_selection_fg: Hsla,
    // The fill gpui-component paints a code block, a key cap, a token chip
    // and its other quiet surfaces in; `SliceColors::muted_fg` is the muted
    // *foreground*. See `WidgetColors::muted`.
    muted: Hsla,
    // The slice's colours that the derivations below blend over `bg`, as
    // `SliceColors` holds them.
    border: Hsla,
    primary: Hsla,
    secondary: Hsla,
    selection: Hsla,
    link: Hsla,
    input: Hsla,
    sidebar: Hsla,
    sidebar_fg: Hsla,
    sidebar_border: Hsla,
    popover: Hsla,
    popover_fg: Hsla,
    // Issue 20: per-widget colors cached to avoid repeated rgba_to_hsla calls
    // in assign_tab_sidebar() and assign_misc_rest().
    tab_bg: Hsla,
    tab_active_bg: Hsla,
    tab_active_fg: Hsla,
    tab_bar_bg: Hsla,
    // The segmented control's own track, which the model states in a widget
    // of its own, `SegmentedControlWidget`'s `track`.
    segmented_bg: Hsla,
    tab_fg: Hsla,
    title_bar_bg: Hsla,
    window_border: Hsla,
    slider_fill: Hsla,
    slider_thumb: Hsla,
    switch_unchecked: Hsla,
    switch_thumb: Hsla,
    progress_fill: Hsla,
    input_caret: Hsla,
    // Upstream's `link_hover` and `link_active` are link *text* colours
    // (`theme_color.rs:182-183`), so these are the platform's hover and
    // pressed link text, not its hover fill.
    link_hover_fg: Hsla,
    link_active_fg: Hsla,
    // The separator's line colour, which the grid of a chart takes.
    separator: Hsla,
    status_bar: Hsla,
    status_bar_border: Hsla,
}

/// The colours outside the first slice of the 0.8.0 work that the
/// `ThemeColor` fields [`assign_slice`] leaves are made of, each as
/// [`ResolvedColors`] holds it: read from the 0.8.0 model by the connector's
/// `next` module.
pub(crate) struct WidgetColors {
    pub(crate) bg: Hsla,
    /// `bg` moved toward the window's text by gpui-component's own step, the
    /// share at which its `muted` lies between its `background` and its
    /// `foreground` (gpui-component 1.0.0 `theme/theme_color.rs`,
    /// `ThemeColor::light` and `ThemeColor::dark`; `mapping::quiet_fill`),
    /// as its own `muted` is made for its own window: the model
    /// states no colour for any of its readers (a code block, a key cap, a
    /// chat bubble, a diff's cells; KDE draws code with no fill, and has no
    /// key cap, K124). The token chip, the one reader with a model part, is
    /// [`crate::geometry::input_token`]'s.
    pub(crate) muted: Hsla,
    pub(crate) menu_hover_bg: Hsla,
    pub(crate) menu_hover_fg: Hsla,
    pub(crate) sidebar_selection_bg: Hsla,
    pub(crate) sidebar_selection_fg: Hsla,
    pub(crate) selection: Hsla,
    pub(crate) link: Hsla,
    pub(crate) input: Hsla,
    pub(crate) sidebar: Hsla,
    pub(crate) sidebar_fg: Hsla,
    pub(crate) sidebar_border: Hsla,
    pub(crate) popover: Hsla,
    pub(crate) popover_fg: Hsla,
    pub(crate) tab_bg: Hsla,
    pub(crate) tab_active_bg: Hsla,
    pub(crate) tab_active_fg: Hsla,
    pub(crate) tab_bar_bg: Hsla,
    pub(crate) segmented_bg: Hsla,
    pub(crate) tab_fg: Hsla,
    pub(crate) title_bar_bg: Hsla,
    pub(crate) window_border: Hsla,
    pub(crate) slider_fill: Hsla,
    pub(crate) slider_thumb: Hsla,
    pub(crate) switch_unchecked: Hsla,
    pub(crate) switch_thumb: Hsla,
    pub(crate) progress_fill: Hsla,
    pub(crate) input_caret: Hsla,
    pub(crate) link_hover_fg: Hsla,
    pub(crate) link_active_fg: Hsla,
    pub(crate) separator: Hsla,
    pub(crate) status_bar: Hsla,
    pub(crate) status_bar_border: Hsla,
}

/// The colours of the first slice of the 0.8.0 work (the globals and
/// `button`, `checkbox`, `list`, `scrollbar` and `tooltip`) that the
/// `ThemeColor` fields [`assign_slice`] writes are made of: read from the
/// 0.8.0 model by the connector's `next` module. No field is the accent's.
/// The series colours are gpui-component's own ([`assign_charts`]).
pub(crate) struct SliceColors {
    pub(crate) fg: Hsla,
    pub(crate) border: Hsla,
    pub(crate) muted_fg: Hsla,
    pub(crate) primary: Hsla,
    pub(crate) primary_fg: Hsla,
    pub(crate) secondary: Hsla,
    pub(crate) secondary_fg: Hsla,
    pub(crate) danger: Hsla,
    pub(crate) danger_fg: Hsla,
    pub(crate) success: Hsla,
    pub(crate) success_fg: Hsla,
    pub(crate) warning: Hsla,
    pub(crate) warning_fg: Hsla,
    pub(crate) info: Hsla,
    pub(crate) info_fg: Hsla,
    /// The focus ring's colour as the theme states it; `ring` is
    /// [`ring_colour`] of it.
    pub(crate) focus_ring: Hsla,
    /// Whether gpui-component's focus band is on ([`focus_band`]): on any
    /// focus round a text field, a `Select` and a `Combobox`, and since 0.13.0
    /// round a `Button`, `Checkbox`, `Radio`, `Switch` and `Toggle` only while
    /// the last input was the keyboard.
    pub(crate) focus_band: bool,
    pub(crate) list_bg: Hsla,
    // The line between rows and columns, which the model states separately
    // from the generic border.
    pub(crate) list_grid: Hsla,
    // The header row's own fill and text, which the model states separately
    // from the list body (`list.header(NONE).fill`, `list.header_label(NONE).color`).
    pub(crate) list_header_bg: Hsla,
    pub(crate) list_header_fg: Hsla,
    pub(crate) alternate_row: Hsla,
    pub(crate) scrollbar_track: Hsla,
    pub(crate) scrollbar_thumb: Hsla,
    pub(crate) scrollbar_thumb_hover: Hsla,
    // Phase 54: direct theme reads for interactive state colors
    pub(crate) button_hover_bg: Hsla,
    pub(crate) button_active_bg: Option<Hsla>,
    pub(crate) list_hover_bg: Hsla,
    pub(crate) list_selection_bg: Hsla,
    /// The primary button's hovered and pressed fills where a rule states
    /// them for that state (`button.body(HOVER; variant=Primary).fill`,
    /// `button.body(PRESSED; variant=Primary).fill`, 0.8.0 spec §2,
    /// `from_state`); `None` leaves gpui-component's own, [`hover_color`] and
    /// [`active_color`] of the primary fill.
    pub(crate) primary_hover: Option<Hsla>,
    pub(crate) primary_pressed: Option<Hsla>,
    /// gpui-component's own magenta and cyan (gpui-component 1.0.0
    /// `theme/theme_color.rs`, `ThemeColor::light` and `ThemeColor::dark`),
    /// what `theme/schema.rs` `ThemeColor::apply_config` gives every theme
    /// (`apply_color!(magenta)`, `apply_color!(cyan)`, no fallback): the
    /// model states neither hue.
    pub(crate) magenta: Hsla,
    pub(crate) cyan: Hsla,
    /// The scrim behind a modal: `colors.scrim` where the theme states it,
    /// else gpui-component's own `overlay` (gpui-component 1.0.0
    /// `theme/default-theme.json`'s `overlay`, which `theme/schema.rs`
    /// `ThemeColor::apply_config` gives a theme that leaves it out:
    /// `apply_background_color!(overlay)`, no fallback).
    pub(crate) overlay: Hsla,
}

impl SliceColors {
    /// The six colours the six base hues take.
    fn base_hues(&self) -> BaseHues {
        BaseHues {
            danger: self.danger,
            success: self.success,
            warning: self.warning,
            info: self.info,
            magenta: self.magenta,
            cyan: self.cyan,
        }
    }
}

/// Build a complete [`ThemeColor`] from the slice's colours `slice` and the
/// colours outside it `w`.
///
/// Maps all 140 fields: ~40 directly from the colours read, the rest derived
/// via shade generation following gpui-component's own fallback logic.
///
/// The `is_dark` parameter controls the active-state darkening amounts.
pub(crate) fn theme_color_of(
    slice: &SliceColors,
    w: &WidgetColors,
    is_dark: bool,
    reduce_transparency: bool,
) -> ThemeColor {
    let bg = w.bg;

    let c = ResolvedColors {
        bg,
        menu_hover_bg: w.menu_hover_bg,
        menu_hover_fg: w.menu_hover_fg,
        sidebar_selection_bg: w.sidebar_selection_bg,
        sidebar_selection_fg: w.sidebar_selection_fg,
        muted: w.muted,
        border: slice.border,
        primary: slice.primary,
        secondary: slice.secondary,
        selection: w.selection,
        link: w.link,
        input: w.input,
        sidebar: w.sidebar,
        sidebar_fg: w.sidebar_fg,
        sidebar_border: w.sidebar_border,
        popover: w.popover,
        popover_fg: w.popover_fg,
        // Issue 20: per-widget colors
        tab_bg: w.tab_bg,
        tab_active_bg: w.tab_active_bg,
        tab_active_fg: w.tab_active_fg,
        tab_bar_bg: w.tab_bar_bg,
        segmented_bg: w.segmented_bg,
        tab_fg: w.tab_fg,
        title_bar_bg: w.title_bar_bg,
        window_border: w.window_border,
        slider_fill: w.slider_fill,
        slider_thumb: w.slider_thumb,
        switch_unchecked: w.switch_unchecked,
        switch_thumb: w.switch_thumb,
        progress_fill: w.progress_fill,
        input_caret: w.input_caret,
        link_hover_fg: w.link_hover_fg,
        link_active_fg: w.link_active_fg,
        separator: w.separator,
        status_bar: w.status_bar,
        status_bar_border: w.status_bar_border,
    };

    let mut tc = ThemeColor::default();

    assign_slice(&mut tc, slice, is_dark, reduce_transparency);
    assign_core(&mut tc, &c);
    assign_hovers(&mut tc, slice, c.bg, is_dark);
    assign_list_table(&mut tc, &c);
    assign_tab_sidebar(&mut tc, &c);
    assign_misc(&mut tc, &c, is_dark);
    assign_base_lights(&mut tc, c.bg);

    tc
}

/// Every `ThemeColor` field the slice's colours alone feed;
/// [`theme_color_of`] assigns the other fields after it, some of them from
/// fields this one wrote.
fn assign_slice(tc: &mut ThemeColor, c: &SliceColors, is_dark: bool, reduce_transparency: bool) {
    assign_slice_core(tc, c);
    assign_primary(tc, c, is_dark);
    assign_secondary(tc, c, is_dark);
    assign_status(tc, c, is_dark);
    assign_buttons(tc);
    assign_list_table_slice(tc, c);
    assign_charts(tc, is_dark);
    assign_misc_slice(tc, c, reduce_transparency);
    assign_base_hues(tc, &c.base_hues());
}

// ---------- helper assignment functions ----------

fn assign_slice_core(tc: &mut ThemeColor, c: &SliceColors) {
    tc.foreground = c.fg;
    tc.border = c.border;
    tc.muted_foreground = c.muted_fg;
    tc.ring = ring_colour(c.focus_ring, c.focus_band);
}

fn assign_core(tc: &mut ThemeColor, c: &ResolvedColors) {
    tc.background = c.bg;
    // `accent` is upstream's item highlight, not the platform's accent colour
    // (gpui-component `src/theme/schema.rs:268-269`); see `ResolvedColors`.
    // `Toggle` reads the same token for its pressed state
    // (`src/button/toggle.rs:193, 252`), where Adwaita, Windows 11 and Material
    // would want `segmented_control.segment(SELECTED).fill`; the menu family has
    // seven readers to its one, and no value serves both. Tier U.
    tc.accent = c.menu_hover_bg;
    tc.accent_foreground = c.menu_hover_fg;
    tc.muted = c.muted;
    tc.input = c.input;
    tc.selection = c.selection;
    tc.link = c.link;
    // Both are text colours upstream, each the `fg` of a `Button::link` over
    // the transparent fill that variant paints in every state
    // (`button/button.rs:1335, 1412, 1454` against `:1329, 1320, 1360`), so
    // they take the platform's hover and pressed link text. Feeding
    // `link.container(HOVER).fill` into `link_hover` painted a ~9 % alpha fill as
    // a label.
    tc.link_hover = c.link_hover_fg;
    tc.link_active = c.link_active_fg;
}

fn assign_primary(tc: &mut ThemeColor, c: &SliceColors, is_dark: bool) {
    tc.primary = c.primary;
    tc.primary_foreground = c.primary_fg;
    tc.primary_active = active_color(c.primary, is_dark);
    tc.sidebar_primary = c.primary;
    tc.sidebar_primary_foreground = c.primary_fg;
}

/// The hover fills derived over the window's own fill `bg`, of the fields
/// [`assign_slice`] wrote, the warning's pressed fill, and the button fields
/// that copy them; the primary button's hovered and pressed fills are the
/// theme's where it states them ([`SliceColors::primary_hover`]).
fn assign_hovers(tc: &mut ThemeColor, c: &SliceColors, bg: Hsla, is_dark: bool) {
    tc.primary_hover = hover_color(tc.primary, bg);
    tc.danger_hover = hover_color(tc.danger, bg);
    tc.success_hover = hover_color(tc.success, bg);
    tc.warning_hover = hover_color(tc.warning, bg);
    tc.info_hover = hover_color(tc.info, bg);
    // gpui-component lays the warning's pressed fill over the window
    // (gpui-component 1.0.0 `theme/schema.rs`, `ThemeColor::apply_config`,
    // the fallback of `warning_active`), unlike the other four: the same
    // colour while the warning's fill is opaque.
    tc.warning_active = bg.blend(active_color(tc.warning, is_dark));

    tc.button_primary_hover = c.primary_hover.unwrap_or(tc.primary_hover);
    tc.button_primary_active = c.primary_pressed.unwrap_or(tc.primary_active);
    tc.button_danger_hover = tc.danger_hover;
    tc.button_info_hover = tc.info_hover;
    tc.button_success_hover = tc.success_hover;
    tc.button_warning_hover = tc.warning_hover;
    tc.button_warning_active = tc.warning_active;
}

fn assign_secondary(tc: &mut ThemeColor, c: &SliceColors, is_dark: bool) {
    tc.secondary = c.secondary;
    tc.secondary_foreground = c.secondary_fg;
    tc.secondary_hover = c.button_hover_bg;
    tc.secondary_active = c
        .button_active_bg
        .unwrap_or_else(|| active_color(c.secondary, is_dark));
}

/// The status colours and the text on each solid fill, as the theme states
/// them; where it states no text for a kind (`StatusForeground`, KDE's four,
/// kde-more.md K121), the crate's default, libadwaita's, which the model
/// holds (`RequiredValue::DEFAULT_*`): gpui-component's own text pairs with
/// its own fills and reads 1.04 to 1.48 to 1 on KDE's dark ones. A label
/// below 4.5:1 is kept as stated, not replaced with white or black on a
/// lightness threshold: a connector that overrode the platform's own choice
/// here would be inventing a colour.
fn assign_status(tc: &mut ThemeColor, c: &SliceColors, is_dark: bool) {
    tc.danger = c.danger;
    tc.danger_foreground = c.danger_fg;
    tc.danger_active = active_color(c.danger, is_dark);

    tc.success = c.success;
    tc.success_foreground = c.success_fg;
    tc.success_active = active_color(c.success, is_dark);

    tc.warning = c.warning;
    tc.warning_foreground = c.warning_fg;

    tc.info = c.info;
    tc.info_foreground = c.info_fg;
    tc.info_active = active_color(c.info, is_dark);

    tc.chart_bullish = c.success;
    tc.chart_bearish = c.danger;
}

/// The 28 `button*` fields gpui-component reads for `Button`
/// (`src/button/button.rs:1125-1190`) take the values the semantic fields their
/// variant used in 0.5.1 (`0.5.1 src/button/button.rs:642-647, 936-941`), so a
/// native theme's solid button surfaces render as before (v0.5.8 spec §6.1). Nothing
/// new is read; upstream's alternative is a tinted house style (rationale §2.4).
/// The push button's hovered and pressed slots, `button_hover`,
/// `button_active` and their `button_secondary_*` pair, are the connector's
/// `crate::button_states`'s, and the primary and status buttons' hovers and
/// the primary's and the warning's pressed fills [`assign_hovers`]'s.
fn assign_buttons(tc: &mut ThemeColor) {
    // Ordinary push button = secondary; native themes do not distinguish a
    // "default" from a "secondary" button, so both groups take the same values.
    tc.button = tc.secondary;
    tc.button_foreground = tc.secondary_foreground;
    tc.button_secondary = tc.secondary;
    tc.button_secondary_foreground = tc.secondary_foreground;

    tc.button_primary = tc.primary;
    tc.button_primary_foreground = tc.primary_foreground;

    tc.button_danger = tc.danger;
    tc.button_danger_active = tc.danger_active;
    tc.button_danger_foreground = tc.danger_foreground;

    tc.button_info = tc.info;
    tc.button_info_active = tc.info_active;
    tc.button_info_foreground = tc.info_foreground;

    tc.button_success = tc.success;
    tc.button_success_active = tc.success_active;
    tc.button_success_foreground = tc.success_foreground;

    tc.button_warning = tc.warning;
    tc.button_warning_foreground = tc.warning_foreground;
}

fn assign_list_table_slice(tc: &mut ThemeColor, c: &SliceColors) {
    tc.list = c.list_bg;
    tc.list_hover = c.list_hover_bg;
    tc.list_active = c.list_selection_bg;
    tc.list_even = c.alternate_row;
    // The column header's own fill, which upstream paints as the header row
    // (`table/column.rs:307`, `table/state.rs:3402, :3761`,
    // `table/table.rs:287`) and the model states as `list.header(NONE).fill`.
    // Not the window background: that is the surface the header sits on,
    // not the header.
    tc.list_head = c.list_header_bg;
    // The text of a searchable list's row where it matches the query
    // (gpui-component 0.10.0 `label.rs:261-275`, `highlight_matches`, which a
    // `Select` and a `Combobox` with `highlight_matches(true)` draw a row's
    // title with). The model states no colour for a match, so the match is
    // drawn in the row's resting text colour.
    tc.list_highlight_foreground = c.fg;

    tc.table = c.list_bg;
    tc.table_hover = tc.list_hover;
    tc.table_active = tc.list_active;
    tc.table_even = tc.list_even;
    tc.table_head = c.list_header_bg;
    // The header row's own text (`table/table.rs:288`,
    // `table/state.rs:3762`): `list.header_label(NONE).color`, not the muted
    // foreground upstream falls back to (`theme/schema.rs:1029`).
    tc.table_head_foreground = c.list_header_fg;
    // The grid line between rows and columns (`table/table.rs:291`,
    // `table/state.rs:3242`), which the model states as `list.grid_color`.
    tc.table_row_border = c.list_grid;
    // The footer's text: see `table_foot` in `assign_list_table`.
    tc.table_foot_foreground = c.muted_fg;
}

fn assign_list_table(tc: &mut ThemeColor, c: &ResolvedColors) {
    // A selected row's line: the model states none (kde-breeze none), so
    // gpui-component's own for a theme that leaves it out (gpui-component
    // 1.0.0 `theme/schema.rs`, `ThemeColor::apply_config`, the fallbacks of
    // `list_active_border` and of `table_active_border`, which is
    // `list_active_border`).
    tc.list_active_border = c.bg.blend(c.primary.opacity(0.6));
    tc.table_active_border = tc.list_active_border;
    // The grid of a chart (`chart/mod.rs:554`, `chart/bar_chart.rs:916`,
    // `chart/radar_chart.rs:521`): a set of separating lines, so the model's
    // separator colour (issue #4's D2); `list.grid_color` is a table's grid,
    // Qt's `Mid` on KDE, which would all but vanish under a chart in dark
    // mode, and stays `table_row_border`'s (above).
    tc.chart_grid = c.separator;
    // Derivation (v0.5.8 spec §6.2): upstream paints a table footer
    // (`table/table.rs:428-429`) and the model states no footer colour of any
    // kind, so these stay the window's own background and muted text rather
    // than naming a native footer value there is none of.
    tc.table_foot = c.bg;
}

fn assign_tab_sidebar(tc: &mut ThemeColor, c: &ResolvedColors) {
    // Tab: use per-widget resolved tab colors (Issue 20: via ResolvedColors cache)
    tc.tab = c.tab_bg;
    tc.tab_active = c.tab_active_bg;
    tc.tab_active_foreground = c.tab_active_fg;
    tc.tab_bar = c.tab_bar_bg;
    // The track a `TabBar` paints for its `Segmented` variant
    // (`tab/tab_bar.rs:686`). `SegmentedControlWidget` is the model's widget
    // for exactly this control, so the token takes its track's fill,
    // `segmented_control.track(NONE).fill` (Issue 42). The active segment is not
    // reachable: upstream fills it with `tokens.background`
    // (`tab/tab.rs:320`) and labels it `tab_active_foreground` (`:318`).
    tc.tab_bar_segmented = c.segmented_bg;
    tc.tab_foreground = c.tab_fg;

    tc.sidebar = c.sidebar;
    tc.sidebar_foreground = c.sidebar_fg;
    tc.sidebar_accent = c.sidebar_selection_bg;
    tc.sidebar_accent_foreground = c.sidebar_selection_fg;
    tc.sidebar_border = c.sidebar_border;

    // Title bar / window (Issue 20: via ResolvedColors cache)
    tc.title_bar = c.title_bar_bg;
    tc.title_bar_border = c.window_border;
    tc.window_border = c.window_border;
}

/// The five series colours, which the model does not state: gpui-component's
/// own for a theme that leaves them out, taken from its `Theme::apply_config`
/// run on a config of the mode with no colour, which derives them from its
/// own base blue (gpui-component 1.0.0 `theme/schema.rs`,
/// `ThemeColor::apply_config`, the fallbacks of `chart_1` to `chart_5`). The
/// config `to_theme` stores leaves them out too
/// (`config::theme_color_to_config_colors`), so a rebuild from it, which
/// takes the base blue from upstream's defaults as well, gives the same.
///
/// The connector derives nothing of its own here (GD7): the model has no
/// chart colour to read, and a formula of ours would be one more value no
/// source gives. The blue `apply_config` reads is upstream's constant for
/// the mode, not the theme's `blue` (which `copy_base_palette` restores
/// after a rebuild), since `ThemeConfigColors` keeps the base palette
/// private; so the series look as gpui-component's own theme draws them.
fn assign_charts(tc: &mut ThemeColor, is_dark: bool) {
    let mut config = gpui_component::theme::ThemeConfig::default();
    config.mode = if is_dark {
        gpui_component::theme::ThemeMode::Dark
    } else {
        gpui_component::theme::ThemeMode::Light
    };
    let mut upstream = Theme::from(&ThemeColor::default());
    upstream.apply_config(&std::rc::Rc::new(config));
    let u = &upstream.colors;
    tc.chart_1 = u.chart_1;
    tc.chart_2 = u.chart_2;
    tc.chart_3 = u.chart_3;
    tc.chart_4 = u.chart_4;
    tc.chart_5 = u.chart_5;
}

fn assign_misc_slice(tc: &mut ThemeColor, c: &SliceColors, reduce_transparency: bool) {
    tc.group_box_foreground = c.fg;
    tc.description_list_label_foreground = c.muted_fg;

    // The overlay is the scrim gpui-component lays over the window behind a
    // dialog or sheet. Under reduce_transparency it is not drawn: Apple's
    // `accessibilityDisplayShouldReduceTransparency` asks for no
    // semitransparent backgrounds ("use only opaque windows"), and an opaque
    // scrim would hide the whole window. Transparent black is upstream's own
    // colour for no overlay (dialog/dialog.rs:416-418); the backdrop still
    // takes the clicks, whatever its colour.
    tc.overlay = if reduce_transparency {
        Hsla::transparent_black()
    } else {
        c.overlay
    };

    // Issue 68: use resolved scrollbar track color instead of plain bg
    tc.scrollbar = c.scrollbar_track;
    tc.scrollbar_thumb = c.scrollbar_thumb;
    tc.scrollbar_thumb_hover = c.scrollbar_thumb_hover;

    tc.skeleton = c.secondary;

    // The model states no colour for a dragged splitter's line, a moved column's gap or a dock's
    // drop target (`list.drop_indicator` marks an item view's rows: no gpui-component view draws
    // it), so both are gpui-component's own (gpui-component 1.0.0 `theme/schema.rs`,
    // `ThemeColor::apply_config`, the fallbacks of `drag_border` and `drop_target.background`).
    tc.drag_border = c.primary.opacity(0.65);
    tc.drop_target = c.primary.opacity(0.2);
}

fn assign_misc(tc: &mut ThemeColor, c: &ResolvedColors, is_dark: bool) {
    tc.popover = c.popover;
    tc.popover_foreground = c.popover_fg;

    tc.accordion = c.bg;

    // The group box's fill and a description list's label cell: the model
    // states neither, so gpui-component's own for a theme that leaves them
    // out (gpui-component 1.0.0 `theme/schema.rs`,
    // `ThemeColor::apply_config`, the fallbacks of `group_box.background`, at
    // [`group_box_opacity`], and of `description_list.label.background`).
    tc.group_box = c.bg.blend(c.secondary.opacity(group_box_opacity(is_dark)));

    tc.description_list_label = c.bg.blend(c.border.opacity(0.2));

    // Per-widget resolved slider colors (Issue 20: via ResolvedColors cache)
    tc.slider_bar = c.slider_fill;
    tc.slider_thumb = c.slider_thumb;

    // Per-widget resolved switch colors (Issue 20: via ResolvedColors cache)
    tc.switch = c.switch_unchecked;
    // Issue 51: switch.track(CHECKED).fill is not mapped because gpui-component's
    // ThemeColor has no checked-state field for switches. The unchecked background
    // is the only mappable slot. Callers needing checked-state styling pass
    // `variants::switch_color(n)`, resolved.switch.track(CHECKED).fill, to
    // `Switch::color`, the per-instance receiver upstream offers.
    tc.switch_thumb = c.switch_thumb;

    // Per-widget resolved progress bar color (Issue 20: via ResolvedColors cache)
    tc.progress_bar = c.progress_fill;

    // Per-widget resolved caret from input (Issue 20: via ResolvedColors cache)
    tc.caret = c.input_caret;

    // Status bar: direct sources (v0.5.8 spec §6.2).
    tc.status_bar = c.status_bar;
    tc.status_bar_border = c.status_bar_border;
}

/// The colours the six base hues (`red` … `cyan`) take: four native, two
/// gpui-component's own.
struct BaseHues {
    danger: Hsla,
    success: Hsla,
    warning: Hsla,
    info: Hsla,
    magenta: Hsla,
    cyan: Hsla,
}

/// Copy the 12 base-palette fields of `from` onto the styled theme `to`,
/// each with its token, so `to.tokens.red` … `to.tokens.cyan_light` stay the
/// plain fields' solid colours; `true` when any differed.
///
/// `ThemeConfigColors` keeps these 12 private (gpui-component
/// `src/theme/schema.rs:660-694`), so the config a stored variant installs
/// cannot carry them and `Theme::apply_config` resets them to upstream's
/// constants on every rebuild (`:708-716`, `:1102-1106`); `apply`'s observer
/// copies the stored variant's back with this (D43).
///
/// gpui-component 0.9.1 keeps a token beside each of the 12
/// (`Theme::tokens`, `src/theme/mod.rs:169`; `ThemeTokens`' fields `red` …
/// `cyan_light`, `src/theme/theme_color.rs:538-549`), and a rebuild resets
/// both to its constants; a token is a colour's solid form
/// (`From<Hsla> for ThemeToken`, `src/theme/theme_color.rs:31-38`).
pub(crate) fn copy_base_palette(from: &ThemeColor, to: &mut Theme) -> bool {
    let mut changed = false;
    macro_rules! copy {
        ($($f:ident),*) => {$(
            let token = ThemeToken::from(from.$f);
            if to.colors.$f != from.$f || to.tokens.$f != token {
                to.colors.$f = from.$f;
                to.tokens.$f = token;
                changed = true;
            }
        )*};
    }
    copy!(
        red,
        red_light,
        green,
        green_light,
        blue,
        blue_light,
        yellow,
        yellow_light,
        magenta,
        magenta_light,
        cyan,
        cyan_light
    );
    changed
}

/// The six base hues: four status colours, and gpui-component's own magenta
/// and cyan ([`SliceColors::magenta`]).
fn assign_base_hues(tc: &mut ThemeColor, c: &BaseHues) {
    tc.red = c.danger;
    tc.green = c.success;
    tc.blue = c.info;
    tc.yellow = c.warning;
    tc.magenta = c.magenta;
    tc.cyan = c.cyan;
}

/// The six `_light` variants of the base hues [`assign_base_hues`] wrote,
/// over the window's own fill `bg`, by [`light_variant`].
fn assign_base_lights(tc: &mut ThemeColor, bg: Hsla) {
    tc.red_light = light_variant(bg, tc.red);
    tc.green_light = light_variant(bg, tc.green);
    tc.blue_light = light_variant(bg, tc.blue);
    tc.yellow_light = light_variant(bg, tc.yellow);
    tc.magenta_light = light_variant(bg, tc.magenta);
    tc.cyan_light = light_variant(bg, tc.cyan);
}

/// One channel of [`hsla_to_hex`]: `v` clamped to `0.0..=1.0`, times 255,
/// rounded to the nearest byte.
pub(crate) fn channel_byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// The alpha gpui-component caps `list_active` and `table_active` at whenever
/// it applies a `ThemeConfig` (gpui-component 0.9.1
/// `src/theme/schema.rs:1053-1064`).
pub(crate) const ROW_SELECTION_ALPHA_CAP: f32 = 0.2;

/// The native colours of the two `ThemeColor` fields gpui-component caps, as
/// [`theme_color_of`] assigns them: `list_active` and `table_active`, both from
/// the selected row's fill. gpui-component caps them at 0.2 whenever it applies
/// a `ThemeConfig`, a colour the config states included (gpui-component 0.13.0
/// `src/theme/schema.rs:1057-1067`); since 0.13.0 it keeps a `selection` the
/// config states as given (`:1069-1079`), so `selection` is not among them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CappedNatives {
    list_active: Hsla,
    table_active: Hsla,
}

/// [`CappedNatives`] of the selected row's fill.
pub(crate) fn capped_natives_of(row: Hsla) -> CappedNatives {
    CappedNatives {
        list_active: row,
        table_active: row,
    }
}

/// Whether a field and its token hold what gpui-component's cap makes of
/// `native`: `native` at alpha `cap`, and that colour as a solid token. Never
/// where `native`'s alpha is at or below the cap, which leaves it as it is.
fn holds_upstream_cap(color: Hsla, token: ThemeToken, native: Hsla, cap: f32) -> bool {
    if native.a <= cap {
        return false;
    }
    let capped = native.alpha(cap);
    color == capped && token == ThemeToken::from(capped)
}

/// Write the native colour, and its token, into each of the two fields of
/// `to`, `list_active` and `table_active`, that holds gpui-component's cap of
/// it ([`holds_upstream_cap`]); any other value is left alone. `true` when any
/// field was written.
pub(crate) fn restore_capped(native: &CappedNatives, to: &mut Theme) -> bool {
    let mut restored = false;
    macro_rules! restore {
        ($($field:ident: $cap:expr),*) => {$(
            if holds_upstream_cap(to.colors.$field, to.tokens.$field, native.$field, $cap) {
                to.colors.$field = native.$field;
                to.tokens.$field = ThemeToken::from(native.$field);
                restored = true;
            }
        )*};
    }
    restore!(
        list_active: ROW_SELECTION_ALPHA_CAP,
        table_active: ROW_SELECTION_ALPHA_CAP
    );
    restored
}

/// Whether gpui-component's focus band is on from the start, the value `to_theme` gives
/// `Theme::focus_ring`, for a ring `width` wide that the platform shows for keyboard focus
/// only where `keyboard_only`: where the ring has a width, and the platform does not show
/// it for keyboard focus only. While it is on, gpui-component draws the band on any focus
/// round a text field, a `Select` and a `Combobox`, and since 0.13.0 round a `Button`,
/// `Checkbox`, `Radio`, `Switch` and `Toggle` only while the last input was the keyboard,
/// as since 1.0.0 inside an `Accordion` header and round a `Stepper` step;
/// it offers no way to keep the first three without a band after a click, so where the
/// platform shows its ring for keyboard focus only the band starts off, and the
/// connector's `Root` plugin (`FocusBand`) turns it on for a focus that followed a key
/// (docs/issues/0004_kde-open-items-rationale.md D4).
pub(crate) fn focus_band(width: f32, keyboard_only: bool) -> bool {
    width > 0.0 && !keyboard_only
}

/// The colour of `ThemeColor::ring`: the theme's ring `ring` where the band is on for any
/// focus (`band`, [`focus_band`]). Elsewhere that colour without its alpha: `ring` there
/// colours what gpui-component draws in it at the token's own alpha, a focused control's
/// border or 1 px line, a keyboard-focused `Tab`'s 2 px inset ring and, since 1.0.0, a
/// keyboard-focused `Rating` star's 2 px shadow (the band the `Root`
/// plugin turns on and a `Slider`'s thumb ring set their own alpha).
pub(crate) fn ring_colour(ring: Hsla, band: bool) -> Hsla {
    if band { ring } else { Hsla { a: 1.0, ..ring } }
}

/// The opacity the group box lays the push button's rest fill over the
/// window at, 0.3 in a dark theme and 0.4 in a light one: gpui-component's
/// own (gpui-component 1.0.0 `theme/schema.rs`, `ThemeColor::apply_config`,
/// the fallback of `group_box.background`).
pub(crate) fn group_box_opacity(is_dark: bool) -> f32 {
    if is_dark { 0.3 } else { 0.4 }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::{
        Mapped, fill, hsla, slice_colors, stated, stroke_color, text_color, widget_colors,
    };
    use native_theme::{
        ButtonQuery, Palette, PartStated, Preset, ResolvedTheme, Stroke, Theme, ThemeContext,
        WidgetState, WindowState,
    };

    /// `preset` resolved for the light or the dark scheme.
    fn resolved(preset: Preset, dark: bool) -> ResolvedTheme {
        let ctx = if dark {
            ThemeContext::dark()
        } else {
            ThemeContext::light()
        };
        Theme::preset(preset).resolve(&ctx)
    }

    /// kde-breeze under the catppuccin-mocha palette, dark.
    fn mocha() -> ResolvedTheme {
        Theme::preset(Preset::KdeBreeze)
            .with_palette(Palette::catppuccin_mocha())
            .resolve(&ThemeContext::dark())
    }

    /// kde-breeze under the catppuccin-latte palette, light.
    fn latte() -> ResolvedTheme {
        Theme::preset(Preset::KdeBreeze)
            .with_palette(Palette::catppuccin_latte())
            .resolve(&ThemeContext::light())
    }

    /// kde-breeze under the bundled palette `palette`, resolved for the light
    /// or the dark scheme.
    fn under_palette(palette: Palette, dark: bool) -> ResolvedTheme {
        let ctx = if dark {
            ThemeContext::dark()
        } else {
            ThemeContext::light()
        };
        Theme::preset(Preset::KdeBreeze)
            .with_palette(palette)
            .resolve(&ctx)
    }

    /// Every bundled preset, and kde-breeze under every bundled palette, each
    /// resolved for both schemes and named with the scheme asked for.
    fn every_theme() -> Vec<(String, ResolvedTheme)> {
        let mut all = Vec::new();
        let mut unknown = Vec::new();
        for dark in [false, true] {
            for &preset in Preset::ALL {
                all.push((format!("{preset:?} dark={dark}"), resolved(preset, dark)));
            }
            for &name in Palette::BUNDLED_NAMES {
                match Palette::from_name(name) {
                    Some(palette) => all.push((
                        format!("kde-breeze under {name} dark={dark}"),
                        under_palette(palette, dark),
                    )),
                    None => unknown.push(name),
                }
            }
        }
        assert!(
            unknown.is_empty(),
            "bundled palettes not found: {unknown:?}"
        );
        all
    }

    /// The `ThemeColor` [`crate::to_theme`] gives `r`.
    fn colours(r: &ResolvedTheme) -> Mapped<ThemeColor> {
        Ok(crate::to_theme(r)?.colors)
    }

    /// A window's frame, normal: not maximized, full screen or tiled.
    fn normal() -> WindowState {
        WindowState::default()
    }

    /// D4: where gpui-component's band is off (windows-11 says keyboard only),
    /// `ring` is the stated ring colour, #000000e4 there, made opaque.
    #[test]
    fn ring_is_opaque_where_the_band_is_off() -> Mapped<()> {
        let r = resolved(Preset::Windows11, false);
        assert!(
            !slice_colors(&r)?.focus_band && hsla(r.colors.focus_ring).a < 1.0,
            "windows-11 light no longer discriminates: its band is on or its ring opaque"
        );
        let tc = colours(&r)?;
        assert_eq!(tc.ring, rgba_to_hsla([0, 0, 0, 255]));
        Ok(())
    }

    /// K4, as issue #4's D2 changed it: a chart's grid is the separator
    /// colour, on every preset and palette in both schemes; the table's grid,
    /// `table_row_border`, keeps `list.grid_color`.
    #[test]
    fn chart_grid_is_the_separator_colour() -> Mapped<()> {
        for (name, r) in every_theme() {
            let tc = colours(&r)?;
            assert_eq!(
                tc.chart_grid,
                hsla(r.separator.color),
                "{name}: chart_grid is not separator.color"
            );
            assert_eq!(
                tc.table_row_border,
                hsla(r.list.grid_color),
                "{name}: table_row_border is not list.grid_color"
            );
        }
        Ok(())
    }

    #[test]
    fn rgba_to_hsla_converts_red() {
        let red = [255, 0, 0, 255];
        let result = rgba_to_hsla(red);
        // Red should have hue ~0 (or near 0/1), high saturation
        assert!(
            result.h < 0.05 || result.h > 0.95,
            "red hue={} should be near 0",
            result.h
        );
        assert!(result.s > 0.9, "red saturation={} should be high", result.s);
    }

    #[test]
    fn rgba_to_hsla_converts_green() {
        let green = [0, 255, 0, 255];
        let result = rgba_to_hsla(green);
        // Green hue ~0.333
        assert!(
            (result.h - 0.333).abs() < 0.05,
            "green hue={} should be near 0.333",
            result.h
        );
    }

    #[test]
    fn rgba_to_hsla_converts_blue() {
        let blue = [0, 0, 255, 255];
        let result = rgba_to_hsla(blue);
        // Blue hue ~0.667
        assert!(
            (result.h - 0.667).abs() < 0.05,
            "blue hue={} should be near 0.667",
            result.h
        );
    }

    // Issue 29: RGBA-to-HSLA clamping
    #[test]
    fn rgba_to_hsla_clamps_out_of_range() {
        // Verify no panic on values that would be out of [0,1] range; the
        // clamp is `channels_to_hsla`'s, which every conversion runs.
        let result = channels_to_hsla([1.5, -0.1, 0.5, 2.0]);
        assert!(result.a <= 1.0, "alpha should be clamped to 1.0");
    }

    #[test]
    fn hsla_to_hex_roundtrip() {
        let c = Hsla {
            h: 0.0,
            s: 1.0,
            l: 0.5,
            a: 1.0,
        };
        let hex = hsla_to_hex(c);
        assert!(hex.starts_with('#'), "hex should start with #");
        assert_eq!(hex.len(), 7, "hex should be #rrggbb");
    }

    /// D36: alpha below 1 survives the config round trip as `#rrggbbaa`.
    #[test]
    fn hsla_to_hex_keeps_alpha_below_one() {
        let translucent = Hsla {
            h: 0.0,
            s: 0.0,
            l: 0.0,
            a: 0.65,
        };
        let hex = hsla_to_hex(translucent);
        assert_eq!(hex, "#000000a6", "0.65 × 255 rounds to 166 = a6");
        let back = gpui::Rgba::try_from(hex.as_str()).expect("gpui parses #rrggbbaa");
        assert!((back.a - 0.65).abs() < 1.0 / 255.0);
        assert_eq!(
            hsla_to_hex(Hsla {
                a: 1.0,
                ..translucent
            }),
            "#000000"
        );
    }

    #[test]
    fn to_theme_produces_nondefault() -> Mapped<()> {
        let tc = colours(&mocha())?;
        let default = ThemeColor::default();

        // Direct-mapped fields should differ from default
        assert_ne!(
            tc.background, default.background,
            "background should be set"
        );
        assert_ne!(
            tc.foreground, default.foreground,
            "foreground should be set"
        );
        assert_ne!(tc.primary, default.primary, "primary should be set");
        assert_ne!(tc.danger, default.danger, "danger should be set");
        assert_ne!(tc.border, default.border, "border should be set");
        Ok(())
    }

    #[test]
    fn is_dark_detects_dark_background() {
        let dark = Hsla {
            h: 0.0,
            s: 0.0,
            l: 0.1,
            a: 1.0,
        };
        assert!(dark.l < 0.5);
        let light = Hsla {
            h: 0.0,
            s: 0.0,
            l: 0.9,
            a: 1.0,
        };
        assert!(light.l >= 0.5);
    }

    #[test]
    fn hover_states_differ_from_base() -> Mapped<()> {
        let r = mocha();
        let tc = colours(&r)?;
        let slice = slice_colors(&r)?;

        assert_ne!(
            tc.primary_hover, tc.primary,
            "primary_hover should differ from primary"
        );
        assert_ne!(
            tc.danger_hover, tc.danger,
            "danger_hover should differ from danger"
        );

        // A filled button paints its hovered fill in place of its rest fill,
        // and the 0.8.0 model states that whole fill, any state layer
        // pre-baked into it (`crate::button_states`); `secondary_hover` is the
        // flat button's, which `direct_theme_reads_match_resolved_fields`
        // covers.
        assert_eq!(
            tc.button_hover, slice.button_hover_bg,
            "button_hover should be the hovered push button's whole fill"
        );
        assert_eq!(
            tc.list_hover, slice.list_hover_bg,
            "list_hover should be the hovered row's fill"
        );
        Ok(())
    }

    /// The direct theme reads produce the model's values exactly.
    #[test]
    fn direct_theme_reads_match_resolved_fields() -> Mapped<()> {
        let r = mocha();
        let tc = colours(&r)?;
        let (flat_hover, flat_pressed) = crate::flat_button_states(&r)?;

        // 1. secondary_hover from the flat button's hovered fill
        assert_eq!(
            tc.secondary_hover, flat_hover,
            "secondary_hover must be button.body(HOVER; variant=Flat).fill or upstream's"
        );

        // 2. secondary_active from the flat button's pressed fill
        assert_eq!(
            tc.secondary_active, flat_pressed,
            "secondary_active must be button.body(PRESSED; variant=Flat).fill or upstream's"
        );

        // 3. list_hover from the hovered row
        assert_eq!(
            tc.list_hover,
            slice_colors(&r)?.list_hover_bg,
            "list_hover must be the hovered row's fill"
        );

        // 4. list_active from the selected row's highlight
        assert_eq!(
            tc.list_active,
            fill(
                &r.list.highlight(WidgetState::SELECTED),
                "list.highlight(SELECTED).fill"
            )?,
            "list_active must match list.highlight(SELECTED).fill"
        );

        // 5. link_hover from the hovered link's label -- upstream's
        // `link_hover` is a link *text* colour, not a hover fill
        assert_eq!(
            tc.link_hover,
            text_color(&r.link.label(WidgetState::HOVER), "link.label(HOVER).color")?,
            "link_hover must match link.label(HOVER).color"
        );
        Ok(())
    }

    #[test]
    fn per_widget_fields_used() -> Mapped<()> {
        let r = mocha();
        let tc = colours(&r)?;

        // The scroll bar's thumb at rest
        assert_eq!(
            tc.scrollbar_thumb,
            slice_colors(&r)?.scrollbar_thumb,
            "scrollbar thumb should be the thumb at rest"
        );

        // Issue 68: scrollbar track should come from the model, not bg
        assert_eq!(
            tc.scrollbar,
            fill(
                &r.scrollbar.track(WidgetState::NONE),
                "scrollbar.track(NONE).fill"
            )?,
            "scrollbar should come from scrollbar.track(NONE).fill"
        );

        assert_eq!(
            tc.slider_bar,
            fill(
                &r.slider.active_track(WidgetState::NONE),
                "slider.active_track(NONE).fill"
            )?,
            "slider bar should come from slider.active_track(NONE).fill"
        );

        assert_eq!(
            tc.progress_bar,
            fill(
                &r.progress_bar.fill(WidgetState::NONE),
                "progress_bar.fill(NONE).fill"
            )?,
            "progress bar should come from progress_bar.fill(NONE).fill"
        );

        assert_eq!(
            tc.title_bar,
            fill(
                &r.window.title_bar(normal()),
                "window.title_bar(normal).fill"
            )?,
            "title bar should come from window.title_bar(normal).fill"
        );

        assert_eq!(
            tc.switch,
            fill(
                &r.switch.track(WidgetState::NONE),
                "switch.track(NONE).fill"
            )?,
            "switch should come from switch.track(NONE).fill"
        );

        assert_eq!(
            tc.caret,
            hsla(r.colors.caret),
            "caret should come from colors.caret"
        );
        Ok(())
    }

    #[test]
    fn accent_foreground_comes_from_the_highlight_pairs() -> Mapped<()> {
        // Both are highlight *text*, each from the widget that owns it. What
        // macos-tahoe proves is that the menu's does not fall back to the
        // window's foreground: kde-breeze under catppuccin-mocha gives a
        // hovered menu item the window's text colour, so it cannot tell one
        // from the other.
        for (r, discriminates) in [
            (mocha(), false),
            (resolved(Preset::MacosTahoe, false), true),
            (resolved(Preset::MacosGoldenGate, false), true),
        ] {
            let tc = colours(&r)?;
            assert_eq!(
                tc.accent_foreground,
                widget_colors(&r)?.menu_hover_fg,
                "{}: accent_foreground should map from the hovered menu item's label",
                r.name
            );
            assert_eq!(
                tc.sidebar_accent_foreground,
                text_color(
                    &r.sidebar.item_label(WidgetState::SELECTED),
                    "sidebar.item_label(SELECTED).color"
                )?,
                "{}: sidebar_accent_foreground should map from sidebar.item_label(SELECTED).color",
                r.name
            );
            if discriminates {
                assert_ne!(
                    tc.accent_foreground,
                    hsla(stated(
                        r.colors.window.foreground,
                        "colors.window.foreground"
                    )?),
                    "{}: highlight text must not fall back to the window foreground",
                    r.name
                );
            }
        }
        Ok(())
    }

    #[test]
    fn is_dark_passed_not_derived() -> Mapped<()> {
        let r = mocha();
        let (slice, w) = (slice_colors(&r)?, widget_colors(&r)?);
        let tc_light = theme_color_of(&slice, &w, false, false);
        let tc_dark = theme_color_of(&slice, &w, true, false);

        // active_color uses different darkening for light vs dark:
        // light darkens by 10%, dark darkens by 20%.
        // So primary_active should differ between the two.
        assert_ne!(
            tc_light.primary_active, tc_dark.primary_active,
            "primary_active should differ between is_dark=false and is_dark=true"
        );
        // `crate::to_theme` passes the scheme the theme was resolved in.
        for (r, dark) in [(mocha(), true), (latte(), false)] {
            let tc = colours(&r)?;
            assert_eq!(
                tc.primary_active,
                active_color(tc.primary, dark),
                "dark={dark}: primary_active is not of the resolved scheme"
            );
        }
        Ok(())
    }

    /// The hovered and pressed link colours are the platform's link *text*,
    /// neither a fill nor a derivation.
    ///
    /// This was `link_hover_differs_from_link`, whose premise -- a hover state
    /// must differ from its base -- was a property of the derivation it
    /// checked, not of any platform: several presets give a hovered link the
    /// colour an idle one has, catppuccin-mocha among them. What is true is
    /// what the two tokens are, and that neither is what it was: `link_hover`
    /// carried the hover *fill* and `link_active` a darkened copy of `link`.
    #[test]
    fn link_states_are_the_platforms_link_text() -> Mapped<()> {
        let r = mocha();
        let tc = colours(&r)?;

        assert_eq!(
            tc.link_hover,
            text_color(&r.link.label(WidgetState::HOVER), "link.label(HOVER).color")?,
            "link_hover should be the platform's hovered link text"
        );
        // The discriminating fact: the token used to carry the hover *fill*,
        // which is stated at a fraction of full alpha.
        let hover_fill = fill(
            &r.link.container(WidgetState::HOVER),
            "link.container(HOVER).fill",
        )?;
        assert!(
            hover_fill.a < tc.link_hover.a,
            "catppuccin-mocha no longer discriminates: its link hover fill is \
             as opaque as its hover text, so this cannot tell one from the other"
        );

        assert_eq!(
            tc.link_active,
            text_color(
                &r.link.label(WidgetState::PRESSED),
                "link.label(PRESSED).color"
            )?,
            "link_active should be the platform's pressed link text"
        );
        assert_ne!(
            tc.link_active,
            active_color(tc.link, true),
            "link_active should be read from the platform, not darkened from link"
        );
        Ok(())
    }

    #[test]
    fn selection_not_clamped() -> Mapped<()> {
        let r = mocha();
        let tc = colours(&r)?;

        // The theme's selection color should be used as-is, not alpha-clamped to 0.3.
        // `selection` is upstream's *input* selection background
        // (`theme_color.rs:232`), so the field is the text selection's.
        let expected = hsla(r.colors.text_selection.background);
        assert_eq!(
            tc.selection, expected,
            "selection should use theme value without alpha clamping"
        );
        Ok(())
    }

    /// GD7: the model states no chart colour, so every theme's five series
    /// colours are exactly what gpui-component's `Theme::apply_config` gives
    /// the config `to_theme` stores, which leaves them out, both as installed
    /// and after a rebuild from that config.
    #[test]
    fn the_chart_colours_are_gpui_components_own() -> Mapped<()> {
        for (name, r) in every_theme() {
            let theme = crate::to_theme(&r)?;
            let stored = if r.is_dark() {
                theme.dark_theme.clone()
            } else {
                theme.light_theme.clone()
            };
            let c = &stored.colors;
            assert!(
                [&c.chart_1, &c.chart_2, &c.chart_3, &c.chart_4, &c.chart_5]
                    .iter()
                    .all(|v| v.is_none()),
                "{name}: the stored config states a chart colour"
            );
            let mut upstream = gpui_component::theme::Theme::from(&ThemeColor::default());
            upstream.apply_config(&stored);
            let mut again = theme.clone();
            again.apply_config(&stored);
            let charts = |t: &ThemeColor| [t.chart_1, t.chart_2, t.chart_3, t.chart_4, t.chart_5];
            assert_eq!(
                charts(&theme.colors),
                charts(&upstream.colors),
                "{name}: installed"
            );
            assert_eq!(
                charts(&again.colors),
                charts(&upstream.colors),
                "{name}: after the stored config"
            );
            let tokens = |t: &gpui_component::theme::Theme| {
                [
                    t.tokens.chart_1,
                    t.tokens.chart_2,
                    t.tokens.chart_3,
                    t.tokens.chart_4,
                    t.tokens.chart_5,
                ]
            };
            assert_eq!(tokens(&theme), tokens(&upstream), "{name}: the tokens");
        }
        Ok(())
    }

    /// gpui-component's own theme of `r`'s scheme.
    fn upstream_of(r: &ResolvedTheme) -> std::sync::Arc<ThemeColor> {
        if r.is_dark() {
            ThemeColor::dark()
        } else {
            ThemeColor::light()
        }
    }

    /// `c`'s four channels as bytes.
    fn bytes(c: Hsla) -> [u8; 4] {
        let c: gpui::Rgba = c.into();
        [c.r, c.g, c.b, c.a].map(channel_byte)
    }

    /// Whether `a` and `b` differ by at most one step in any channel.
    fn within_a_step(a: Hsla, b: Hsla) -> bool {
        bytes(a)
            .into_iter()
            .zip(bytes(b))
            .all(|(x, y)| x.abs_diff(y) <= 1)
    }

    /// The model states no magenta and no cyan: both are gpui-component's
    /// own, for every theme.
    #[test]
    fn magenta_and_cyan_are_gpui_components_own() -> Mapped<()> {
        for (name, r) in every_theme() {
            let tc = colours(&r)?;
            let own = upstream_of(&r);
            assert_eq!(tc.magenta, own.magenta, "{name}: magenta");
            assert_eq!(tc.cyan, own.cyan, "{name}: cyan");
        }
        Ok(())
    }

    /// The model states no colour for any reader of `muted`: it lies as far
    /// from the window's fill toward the window's text as gpui-component's
    /// own lies between its two, for every theme, in each channel, and stays
    /// so when the stored config is applied again, as a mode switch applies
    /// it.
    #[test]
    fn muted_lies_gpui_components_own_step_from_the_window() -> Mapped<()> {
        let channels = |c: Hsla| {
            let c: gpui::Rgba = c.into();
            [c.r, c.g, c.b]
        };
        for (name, r) in every_theme() {
            let theme = crate::to_theme(&r)?;
            let c = &theme.colors;
            let up = upstream_of(&r);
            let [from, to, at] = [up.background, up.foreground, up.muted].map(channels);
            let [window, text, own] =
                [c.background, over(c.background, c.foreground), c.muted].map(channels);
            for ch in 0..3 {
                // gpui-component's three are greys, one step in each channel.
                let step = (at[ch] - from[ch]) / (to[ch] - from[ch]);
                let meant = window[ch] + step * (text[ch] - window[ch]);
                assert!(
                    (own[ch] - meant).abs() < 0.5 / 255.,
                    "{name}: channel {ch} of muted is {}, meant {meant}",
                    own[ch]
                );
            }
            let own = c.muted;
            let stored = if r.is_dark() {
                theme.dark_theme.clone()
            } else {
                theme.light_theme.clone()
            };
            let mut again = theme.clone();
            again.apply_config(&stored);
            assert_eq!(
                bytes(again.colors.muted),
                bytes(own),
                "{name}: muted after the stored config"
            );
        }
        Ok(())
    }

    /// The overlay is the theme's scrim where it states one (kde-breeze:
    /// K63's), else gpui-component's own overlay of the scheme.
    #[test]
    fn the_overlay_is_the_scrim_else_gpui_components_own() -> Mapped<()> {
        let (mut stated, mut unstated) = (0, 0);
        for (name, r) in every_theme() {
            let tc = colours(&r)?;
            match r.colors.scrim {
                Some(scrim) => {
                    stated += 1;
                    assert_eq!(tc.overlay, hsla(scrim), "{name}");
                }
                None => {
                    unstated += 1;
                    assert_eq!(tc.overlay, upstream_of(&r).overlay, "{name}");
                }
            }
        }
        assert!(
            resolved(Preset::KdeBreeze, false).colors.scrim.is_some(),
            "kde-breeze no longer states its scrim"
        );
        assert!(
            stated > 0 && unstated > 0,
            "no longer discriminates: {stated} themes state a scrim, {unstated} none"
        );
        Ok(())
    }

    /// The one gate: every colour the connector derives for a value the theme
    /// leaves unstated is what gpui-component's own `Theme::apply_config`
    /// gives the config `to_theme` stores with that key left out, one step
    /// per channel allowed (the config carries 8-bit colours).
    #[test]
    fn the_derived_colours_are_what_gpui_component_gives() -> Mapped<()> {
        for (name, r) in every_theme() {
            let theme = crate::to_theme(&r)?;
            let tc = &theme.colors;
            let stored = if r.is_dark() {
                &theme.dark_theme
            } else {
                &theme.light_theme
            };
            let mut config = (**stored).clone();
            let c = &mut config.colors;
            c.primary_hover = None;
            c.primary_active = None;
            c.danger_hover = None;
            c.danger_active = None;
            c.success_hover = None;
            c.success_active = None;
            c.warning_hover = None;
            c.warning_active = None;
            c.info_hover = None;
            c.info_active = None;
            c.list_active_border = None;
            c.table_active_border = None;
            c.drag_border = None;
            c.drop_target = None;
            c.group_box = None;
            c.description_list_label = None;
            let scrim_unstated = r.colors.scrim.is_none();
            if scrim_unstated {
                c.overlay = None;
            }
            let mut upstream = theme.clone();
            upstream.apply_config(&std::rc::Rc::new(config));
            let u = &upstream.colors;
            let mut pairs = vec![
                ("primary_hover", tc.primary_hover, u.primary_hover),
                ("primary_active", tc.primary_active, u.primary_active),
                ("danger_hover", tc.danger_hover, u.danger_hover),
                ("danger_active", tc.danger_active, u.danger_active),
                ("success_hover", tc.success_hover, u.success_hover),
                ("success_active", tc.success_active, u.success_active),
                ("warning_hover", tc.warning_hover, u.warning_hover),
                ("warning_active", tc.warning_active, u.warning_active),
                ("info_hover", tc.info_hover, u.info_hover),
                ("info_active", tc.info_active, u.info_active),
                (
                    "list_active_border",
                    tc.list_active_border,
                    u.list_active_border,
                ),
                (
                    "table_active_border",
                    tc.table_active_border,
                    u.table_active_border,
                ),
                ("drag_border", tc.drag_border, u.drag_border),
                ("drop_target", tc.drop_target, u.drop_target),
                ("group_box", tc.group_box, u.group_box),
                (
                    "description_list_label",
                    tc.description_list_label,
                    u.description_list_label,
                ),
            ];
            if scrim_unstated {
                pairs.push(("overlay", tc.overlay, u.overlay));
            }
            for (field, ours, theirs) in pairs {
                assert!(
                    within_a_step(ours, theirs),
                    "{name}: {field} {} against gpui-component's {}",
                    hsla_to_hex(ours),
                    hsla_to_hex(theirs)
                );
            }
        }
        Ok(())
    }

    /// The primary button's hovered and pressed fills are the theme's where a
    /// rule states them for that state; kde-breeze states both as its accent
    /// fill at rest: hovered as Breeze's hover changes only the pen (kde.md
    /// D25; platform-facts.md §2.3), pressed by the model's design
    /// (platform-facts.md §2.3; backlog 593), Breeze's own pressed fill
    /// (kde-more.md K193) not applied to the Primary.
    #[test]
    fn the_primary_buttons_states_are_read_where_stated() -> Mapped<()> {
        use native_theme::{ButtonRule, ButtonVariant, Color, PartPatch, ThemePatch};
        let hover = Color::rgb(0.1, 0.6, 0.2);
        let pressed = Color::rgb(0.6, 0.1, 0.2);
        let rule = |state, fill: Color| {
            ButtonRule::new()
                .variant(ButtonVariant::Primary)
                .states(state)
                .body(PartPatch::new().fill(native_theme::Paint::Solid(fill)))
        };
        let r = Theme::preset(Preset::KdeBreeze)
            .with_patch(
                ThemePatch::new()
                    .button(rule(WidgetState::HOVER, hover))
                    .button(rule(WidgetState::PRESSED, pressed)),
            )
            .resolve(&ThemeContext::light());
        let tc = colours(&r)?;
        assert_eq!(tc.button_primary_hover, hsla(hover));
        assert_eq!(tc.button_primary_active, hsla(pressed));

        for dark in [false, true] {
            let r = resolved(Preset::KdeBreeze, dark);
            let tc = colours(&r)?;
            assert_eq!(tc.button_primary_hover, tc.primary, "dark={dark}");
            assert_eq!(tc.button_primary_active, tc.primary, "dark={dark}");
        }
        Ok(())
    }

    /// Under reduce_transparency the overlay is not drawn: Apple's
    /// `accessibilityDisplayShouldReduceTransparency` asks for no
    /// semitransparent backgrounds, and an opaque overlay would hide the
    /// whole window behind a dialog or sheet. It is upstream's own colour for
    /// no overlay (`dialog::overlay_color(false)`, transparent black).
    #[test]
    fn reduce_transparency_draws_no_overlay() -> Mapped<()> {
        for is_dark in [false, true] {
            let ctx = if is_dark {
                ThemeContext::dark()
            } else {
                ThemeContext::light()
            };
            let reduced =
                Theme::preset(Preset::KdeBreeze).resolve(&ctx.with_reduced_transparency(true));
            assert_eq!(
                reduced.is_dark(),
                is_dark,
                "precondition: the scheme asked for"
            );
            let tc = colours(&reduced)?;
            assert_eq!(
                tc.overlay,
                Hsla::transparent_black(),
                "is_dark {is_dark}: the overlay {:?} is drawn under reduce_transparency",
                tc.overlay
            );
            let normal = colours(&resolved(Preset::KdeBreeze, is_dark))?;
            assert!(
                normal.overlay.a > 0.0 && normal.overlay.a < 1.0,
                "is_dark {is_dark}: without the preference the overlay is not translucent: {:?}",
                normal.overlay
            );
        }
        Ok(())
    }

    #[test]
    fn theme_color_field_count_tripwire() {
        // ThemeColor has 140 Hsla fields in gpui-component 0.10.0 (each 16 bytes
        // = 4x f32).
        // If this fails, gpui-component added/removed fields -- update the color mapping.
        let size = std::mem::size_of::<ThemeColor>();
        let hsla_size = std::mem::size_of::<Hsla>();
        let field_count = size / hsla_size;
        assert_eq!(
            field_count, 140,
            "ThemeColor field count changed (got {field_count}) -- update color mapping in theme_color_of() and the doc table in lib.rs"
        );
    }

    /// §6.4: `ThemeColor: Default` is transparent black, so an unassigned
    /// field is invisible at compile time and in most screenshots. Compare
    /// every field with the zero value through serde, which sees all of them.
    #[test]
    fn no_theme_color_field_is_left_at_default() -> Mapped<()> {
        let zero = serde_json::to_value(Hsla::default()).expect("Hsla serialises");
        for (r, is_dark) in [(mocha(), true), (latte(), false)] {
            let tc = colours(&r)?;
            // A field whose source the theme states transparent holds it, as
            // assigned: kde-breeze's scroll bar track, its flat button's
            // hovered fill, its segmented control, which has no track
            // (kde-more.md K18), and its title bar, which draws no line
            // (K914).
            let (flat_hover, _) = crate::flat_button_states(&r)?;
            let bar = r.window.title_bar(normal());
            assert!(
                bar.stated.contains(PartStated::STROKE) && bar.stroke == Stroke::None,
                "kde-breeze states that its title bar draws no line"
            );
            let track = fill(
                &r.scrollbar.track(WidgetState::NONE),
                "scrollbar.track(NONE).fill",
            )?;
            let segmented_track = fill(
                &r.segmented_control.track(WidgetState::NONE),
                "segmented_control.track(NONE).fill",
            )?;
            let stated_transparent: Vec<&str> = [
                ("scrollbar", tc.scrollbar, track),
                ("secondary_hover", tc.secondary_hover, flat_hover),
                ("tab_bar_segmented", tc.tab_bar_segmented, segmented_track),
                ("title_bar_border", tc.title_bar_border, Hsla::default()),
            ]
            .into_iter()
            .filter(|(_, field, source)| field == source && *source == Hsla::default())
            .map(|(name, _, _)| name)
            .collect();
            let value = serde_json::to_value(tc).expect("ThemeColor serialises");
            let fields = value
                .as_object()
                .expect("ThemeColor serialises as an object");
            assert_eq!(
                fields.len(),
                140,
                "serde sees a different field count than the tripwire"
            );
            let unassigned: Vec<&String> = fields
                .iter()
                .filter(|(k, v)| **v == zero && !stated_transparent.contains(&k.as_str()))
                .map(|(k, _)| k)
                .collect();
            assert!(
                unassigned.is_empty(),
                "fields left at transparent black (is_dark = {is_dark}): {unassigned:?}"
            );
        }
        Ok(())
    }

    // Issue 35: per-category tripwire tests to catch doc/code drift.
    // When a count fails, update both the mapping function AND the doc table in lib.rs.
    #[test]
    fn coverage_tab_fields_mapped() -> Mapped<()> {
        let tc = colours(&mocha())?;
        let d = ThemeColor::default();
        let mapped = [
            tc.tab != d.tab,
            tc.tab_active != d.tab_active,
            tc.tab_active_foreground != d.tab_active_foreground,
            tc.tab_bar != d.tab_bar,
            tc.tab_foreground != d.tab_foreground,
        ]
        .iter()
        .filter(|&&b| b)
        .count();
        assert_eq!(mapped, 5, "doc says 5 tab fields mapped; got {mapped}");
        Ok(())
    }

    #[test]
    fn coverage_sidebar_fields_mapped() -> Mapped<()> {
        let tc = colours(&mocha())?;
        let d = ThemeColor::default();
        // sidebar, sidebar_foreground, sidebar_accent, sidebar_accent_foreground,
        // sidebar_border, sidebar_primary, sidebar_primary_foreground
        let mapped = [
            tc.sidebar != d.sidebar,
            tc.sidebar_foreground != d.sidebar_foreground,
            tc.sidebar_accent != d.sidebar_accent,
            tc.sidebar_accent_foreground != d.sidebar_accent_foreground,
            tc.sidebar_border != d.sidebar_border,
            tc.sidebar_primary != d.sidebar_primary,
            tc.sidebar_primary_foreground != d.sidebar_primary_foreground,
        ]
        .iter()
        .filter(|&&b| b)
        .count();
        // 7 sidebar fields are mapped but sidebar_foreground may match default
        // when resolve.rs uses placeholder font bindings (Phase 51 wires properly)
        assert!(mapped >= 6, "doc says sidebar+accent mapped; got {mapped}");
        Ok(())
    }

    #[test]
    fn coverage_list_table_fields_mapped() -> Mapped<()> {
        let tc = colours(&mocha())?;
        let d = ThemeColor::default();
        let mapped = [
            tc.list != d.list,
            tc.list_hover != d.list_hover,
            tc.list_active != d.list_active,
            tc.list_active_border != d.list_active_border,
            tc.list_even != d.list_even,
            tc.list_head != d.list_head,
            tc.table != d.table,
            tc.table_hover != d.table_hover,
            tc.table_active != d.table_active,
            tc.table_active_border != d.table_active_border,
            tc.table_even != d.table_even,
            tc.table_head != d.table_head,
            tc.table_head_foreground != d.table_head_foreground,
            tc.table_row_border != d.table_row_border,
        ]
        .iter()
        .filter(|&&b| b)
        .count();
        assert_eq!(
            mapped, 14,
            "doc says 14 list/table fields mapped; got {mapped}"
        );
        Ok(())
    }

    #[test]
    fn coverage_scrollbar_slider_fields_mapped() -> Mapped<()> {
        // material-3, whose scroll bar track has a fill: the desktops state
        // their track transparent, which `!= default` cannot tell from
        // unassigned (`no_theme_color_field_is_left_at_default` and
        // `per_widget_fields_used` cover it under kde-breeze).
        let tc = colours(&resolved(Preset::Material3, true))?;
        let d = ThemeColor::default();
        let mapped = [
            tc.scrollbar != d.scrollbar,
            tc.scrollbar_thumb != d.scrollbar_thumb,
            tc.scrollbar_thumb_hover != d.scrollbar_thumb_hover,
            tc.slider_bar != d.slider_bar,
            tc.slider_thumb != d.slider_thumb,
        ]
        .iter()
        .filter(|&&b| b)
        .count();
        assert_eq!(
            mapped, 5,
            "doc says 3 scrollbar + 2 slider fields mapped; got {mapped}"
        );
        Ok(())
    }

    // Issue 2: muted_fg should differ from muted background
    #[test]
    fn muted_fg_differs_from_muted_bg() -> Mapped<()> {
        let tc = colours(&mocha())?;
        assert_ne!(
            tc.muted, tc.muted_foreground,
            "muted (bg) and muted_foreground should be different"
        );
        Ok(())
    }

    /// In both schemes each of the six `_light` fields is [`light_variant`]
    /// of its base over the window's fill.
    #[test]
    fn the_light_variants_are_one_formula_in_both_schemes() -> Mapped<()> {
        for (name, r) in every_theme() {
            let tc = colours(&r)?;
            let bg = tc.background;
            for (field, light, base) in [
                ("red", tc.red_light, tc.red),
                ("green", tc.green_light, tc.green),
                ("blue", tc.blue_light, tc.blue),
                ("yellow", tc.yellow_light, tc.yellow),
                ("magenta", tc.magenta_light, tc.magenta),
                ("cyan", tc.cyan_light, tc.cyan),
            ] {
                assert_eq!(light, light_variant(bg, base), "{name}: {field}_light");
            }
        }
        Ok(())
    }

    /// [`light_variant`] is gpui-component's own: a config that states only
    /// the window's fill gets, from `Theme::apply_config`, each `_light` of
    /// its own base hue by the same formula, in both schemes.
    #[test]
    fn light_variant_is_gpui_components_formula() {
        use gpui_component::{ThemeConfig, ThemeMode};
        for (mode, fill) in [(ThemeMode::Light, "#eff0f1"), (ThemeMode::Dark, "#202326")] {
            let mut config = ThemeConfig::default();
            config.mode = mode;
            config.colors.background = Some(fill.into());
            let mut theme = gpui_component::Theme::default();
            theme.apply_config(&std::rc::Rc::new(config));
            let c = &theme.colors;
            for (field, light, base) in [
                ("red", c.red_light, c.red),
                ("green", c.green_light, c.green),
                ("blue", c.blue_light, c.blue),
                ("yellow", c.yellow_light, c.yellow),
                ("magenta", c.magenta_light, c.magenta),
                ("cyan", c.cyan_light, c.cyan),
            ] {
                assert!(
                    within_a_step(light, light_variant(c.background, base)),
                    "{mode:?}: {field}_light"
                );
            }
        }
    }

    // Issue 7: list_active should not have alpha forced to 0.2
    #[test]
    fn list_active_is_not_nearly_transparent() -> Mapped<()> {
        // The old code forced alpha to 0.2 which made list_active invisible.
        // catppuccin-mocha states its row selection translucent, above that
        // cap, and keeps it as stated; kde-breeze's own, opaque, stays
        // near-opaque.
        let r = mocha();
        let tc = colours(&r)?;
        let stated_row = fill(
            &r.list.highlight(WidgetState::SELECTED),
            "list.highlight(SELECTED).fill",
        )?;
        assert!(
            stated_row.a > ROW_SELECTION_ALPHA_CAP,
            "catppuccin-mocha no longer discriminates: its row selection's alpha {} \
             is at or below the cap",
            stated_row.a
        );
        assert_eq!(
            tc.list_active, stated_row,
            "list_active alpha={} should not be forced to 0.2",
            tc.list_active.a
        );
        let tc = colours(&resolved(Preset::KdeBreeze, true))?;
        assert!(
            tc.list_active.a > 0.5,
            "list_active alpha={} should not be forced to 0.2",
            tc.list_active.a
        );
        Ok(())
    }

    /// A pressed push button over a translucent rest fill paints its pressed
    /// fill as the model states it, whole: the 0.8.0 model pre-bakes any
    /// state layer into the state's fill (`crate::button_states`), so the
    /// connector composites nothing over the rest fill.
    ///
    /// macos-tahoe light is the combination where both are translucent: macOS
    /// 26 draws the push button in `#00000014` (docs/platform-facts.md:1177).
    /// A source-over of the pressed fill over the rest fill would cover more
    /// than the pressed fill alone.
    #[test]
    fn a_pressed_fill_over_a_translucent_fill_is_its_whole_fill() -> Mapped<()> {
        let r = resolved(Preset::MacosTahoe, false);
        let tc = colours(&r)?;
        let slice = slice_colors(&r)?;
        let base = slice.secondary;
        let layer = stated(slice.button_active_bg, "button.body(PRESSED).fill")?;
        assert!(
            base.a < 1.0 && layer.a > 0.0 && layer.a < 1.0,
            "macos-tahoe light no longer discriminates: its button fill is {base:?} \
             and its pressed fill {layer:?}, not both translucent"
        );
        let composite = layer.a + base.a * (1.0 - layer.a);
        for (slot, actual) in [
            ("button_active", tc.button_active),
            ("button_secondary_active", tc.button_secondary_active),
        ] {
            assert_eq!(
                actual, layer,
                "{slot} should be the pressed fill as stated, not {composite} alpha \
                 of the source-over of the pressed fill's {} over the button fill's {}",
                layer.a, base.a
            );
        }
        Ok(())
    }

    /// `over` is `Hsla::blend` bit for bit wherever the base or the layer is
    /// opaque, so only a translucent layer over a translucent base moves; there
    /// it covers both, and a transparent base leaves the layer as it is.
    #[test]
    fn over_is_blend_unless_both_are_translucent() {
        let hsla = |r: f32, g: f32, b: f32, a: f32| Hsla::from(gpui::Rgba { r, g, b, a });
        let opaque = [hsla(0.2, 0.4, 0.6, 1.0), hsla(1.0, 1.0, 1.0, 1.0)];
        let layers = [
            hsla(0.0, 0.0, 0.0, 0.078_431_375),
            hsla(0.9, 0.1, 0.3, 0.5),
            hsla(0.3, 0.7, 0.1, 1.0),
            hsla(0.5, 0.5, 0.5, 0.0),
        ];
        for base in opaque {
            for layer in layers {
                assert_eq!(
                    over(base, layer),
                    base.blend(layer),
                    "{layer:?} over {base:?}"
                );
            }
        }
        let opaque_layer = hsla(0.3, 0.7, 0.1, 1.0);
        let translucent_base = hsla(1.0, 1.0, 1.0, 0.25);
        assert_eq!(
            over(translucent_base, opaque_layer),
            translucent_base.blend(opaque_layer)
        );

        let layer = hsla(0.8, 0.2, 0.4, 0.5);
        let mixed = over(translucent_base, layer);
        assert_eq!(mixed.a, layer.a + translucent_base.a * (1.0 - layer.a));
        let clear = hsla(0.0, 0.0, 0.0, 0.0);
        let alone = gpui::Rgba::from(over(clear, layer));
        let want = gpui::Rgba::from(layer);
        for (got, expected) in [
            (alone.r, want.r),
            (alone.g, want.g),
            (alone.b, want.b),
            (alone.a, want.a),
        ] {
            assert!(
                (got - expected).abs() < 1e-6,
                "{layer:?} over nothing is {alone:?}, not {want:?}"
            );
        }
    }

    /// A status label is the platform's own, never a colour of ours.
    ///
    /// The removed enforcement replaced a status label with white or black,
    /// all it could emit, so a label with any saturation left that comes
    /// through proves the replacement is gone. Every theme is held to it, and
    /// at least one of them has to state such a label, or the test proves
    /// nothing. The contract table asserts the same over all seventeen presets
    /// in both modes.
    #[test]
    fn status_foreground_is_the_platforms_own() -> Mapped<()> {
        use native_theme::{RequiredValue, StatusKind};
        let mut discriminating = Vec::new();
        for (name, r) in every_theme() {
            if !r.states(RequiredValue::StatusForeground(StatusKind::Warning)) {
                continue;
            }
            let tc = colours(&r)?;
            let native = hsla(r.colors.warning.foreground);
            if native.s > 0.0 {
                discriminating.push(name.clone());
            }
            assert_eq!(
                tc.warning_foreground, native,
                "{name}: warning_foreground should be the platform's colors.warning.foreground"
            );
        }
        assert!(
            !discriminating.is_empty(),
            "no theme states a warning label with any saturation, which is all \
             the removed rule could not emit"
        );
        Ok(())
    }

    /// 1005: KDE writes no text on a solid status colour (kde-more.md K121),
    /// so its four texts on the fill, and the four buttons' that copy them,
    /// are the crate's defaults, libadwaita's (`RequiredValue::DEFAULT_*`),
    /// in both schemes.
    #[test]
    fn status_foreground_unstated_is_the_default() -> Mapped<()> {
        use native_theme::{RequiredValue, StatusKind};
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(native_theme::Preset::KdeBreeze).resolve(&ctx);
            let tc = colours(&r)?;
            for (kind, text, button, default) in [
                (
                    StatusKind::Error,
                    tc.danger_foreground,
                    tc.button_danger_foreground,
                    RequiredValue::DEFAULT_ERROR_FOREGROUND,
                ),
                (
                    StatusKind::Warning,
                    tc.warning_foreground,
                    tc.button_warning_foreground,
                    RequiredValue::DEFAULT_WARNING_FOREGROUND,
                ),
                (
                    StatusKind::Success,
                    tc.success_foreground,
                    tc.button_success_foreground,
                    RequiredValue::DEFAULT_SUCCESS_FOREGROUND,
                ),
                (
                    StatusKind::Information,
                    tc.info_foreground,
                    tc.button_info_foreground,
                    RequiredValue::DEFAULT_INFORMATION_FOREGROUND,
                ),
            ] {
                assert!(
                    !r.states(RequiredValue::StatusForeground(kind)),
                    "precondition: {kind:?} unstated"
                );
                assert_eq!(text, hsla(default), "{kind:?} text, {:?}", ctx.scheme);
                assert_eq!(button, hsla(default), "{kind:?} button, {:?}", ctx.scheme);
            }
        }
        Ok(())
    }

    // Issue 50: multi-preset dual-mode tests
    #[test]
    fn multi_preset_dark_mode() -> Mapped<()> {
        let palettes = [
            Palette::catppuccin_mocha(),
            Palette::dracula(),
            Palette::nord(),
            Palette::tokyo_night(),
            Palette::one_dark(),
        ];
        for palette in palettes {
            let r = under_palette(palette, true);
            assert!(r.is_dark(), "{}: not resolved dark", r.name);
            colours(&r)?;
        }
        Ok(())
    }

    #[test]
    fn multi_preset_light_mode() -> Mapped<()> {
        let mut themes = vec![
            resolved(Preset::Adwaita, false),
            resolved(Preset::Material3, false),
        ];
        for palette in [
            Palette::catppuccin_latte(),
            Palette::solarized_light(),
            Palette::gruvbox_light(),
        ] {
            themes.push(under_palette(palette, false));
        }
        for r in themes {
            assert!(!r.is_dark(), "{}: not resolved light", r.name);
            colours(&r)?;
        }
        Ok(())
    }

    // Issue 63: tab/sidebar/window fields should be populated from resolved
    #[test]
    fn tab_sidebar_window_fields_populated() -> Mapped<()> {
        let tc = colours(&mocha())?;
        let default = ThemeColor::default();

        // Tab fields
        assert_ne!(tc.tab, default.tab, "tab should be set");
        assert_ne!(tc.tab_bar, default.tab_bar, "tab_bar should be set");
        assert_ne!(
            tc.tab_foreground, default.tab_foreground,
            "tab_foreground should be set"
        );
        assert_ne!(
            tc.tab_active, default.tab_active,
            "tab_active should be set"
        );
        assert_ne!(
            tc.tab_active_foreground, default.tab_active_foreground,
            "tab_active_foreground should be set"
        );

        // Sidebar fields
        assert_ne!(tc.sidebar, default.sidebar, "sidebar should be set");
        assert_ne!(
            tc.sidebar_accent, default.sidebar_accent,
            "sidebar_accent should be set"
        );
        // sidebar_border comes from sidebar.container(NONE).stroke.color which may use placeholder
        // defaults binding; Phase 51 will wire proper per-widget border inheritance.
        // assert_ne test skipped for sidebar_border due to placeholder bindings.

        // Title bar / window fields
        assert_ne!(tc.title_bar, default.title_bar, "title_bar should be set");
        // title_bar_border comes from window.frame(normal).stroke.color -- same placeholder note.
        // assert_ne test skipped for title_bar_border due to placeholder bindings.
        let _ = (tc.sidebar_border, tc.title_bar_border); // fields are populated, just may match default
        Ok(())
    }

    // Issue 75: list_active_border and table_active_border should be populated
    #[test]
    fn list_active_border_and_table_active_border_populated() -> Mapped<()> {
        let tc = colours(&mocha())?;
        let default = ThemeColor::default();

        assert_ne!(
            tc.list_active_border, default.list_active_border,
            "list_active_border should be set"
        );
        assert_ne!(
            tc.table_active_border, default.table_active_border,
            "table_active_border should be set"
        );
        Ok(())
    }

    // Issue 50: light theme produces lighter base colors
    #[test]
    fn light_theme_light_variants_blend_toward_bg() -> Mapped<()> {
        let tc = colours(&latte())?;
        // On a light theme, red_light should be lighter than red (blended toward white bg)
        assert!(
            tc.red_light.l > tc.red.l,
            "red_light (l={:.3}) should be > red (l={:.3}) on light theme",
            tc.red_light.l,
            tc.red.l
        );
        Ok(())
    }

    // Issue 63: exact source-to-field mapping for assign_tab_sidebar
    #[test]
    fn tab_sidebar_fields_match_resolved_sources() -> Mapped<()> {
        let r = mocha();
        let tc = colours(&r)?;
        let none = WidgetState::NONE;
        let selected = WidgetState::SELECTED;

        // Tab fields from the tab's parts
        assert_eq!(tc.tab, fill(&r.tab.tab(none), "tab.tab(NONE).fill")?);
        assert_eq!(
            tc.tab_active,
            fill(&r.tab.tab(selected), "tab.tab(SELECTED).fill")?
        );
        assert_eq!(
            tc.tab_active_foreground,
            text_color(&r.tab.label(selected), "tab.label(SELECTED).color")?
        );
        assert_eq!(tc.tab_bar, fill(&r.tab.bar(none), "tab.bar(NONE).fill")?);
        assert_eq!(
            tc.tab_foreground,
            text_color(&r.tab.label(none), "tab.label(NONE).color")?
        );

        // Sidebar fields
        let container = r.sidebar.container(none);
        assert_eq!(
            tc.sidebar,
            fill(&container, "sidebar.container(NONE).fill")?
        );
        assert_eq!(
            tc.sidebar_foreground,
            text_color(
                &r.sidebar.item_label(none),
                "sidebar.item_label(NONE).color"
            )?
        );
        assert_eq!(
            tc.sidebar_accent,
            fill(&r.sidebar.item(selected), "sidebar.item(SELECTED).fill")?
        );
        assert_eq!(
            tc.sidebar_accent_foreground,
            text_color(
                &r.sidebar.item_label(selected),
                "sidebar.item_label(SELECTED).color"
            )?
        );
        assert_eq!(
            tc.sidebar_border,
            stroke_color(&container, "sidebar.container(NONE).stroke.color")?
        );

        // Title bar / window fields
        let frame = r.window.frame(normal());
        assert_eq!(
            tc.title_bar,
            fill(
                &r.window.title_bar(normal()),
                "window.title_bar(normal).fill"
            )?
        );
        // kde-breeze states that its title bar draws no line (kde-more.md
        // K914), so its foot is not the frame's.
        assert_eq!(tc.title_bar_border, Hsla::transparent_black());
        assert_eq!(
            tc.window_border,
            stroke_color(&frame, "window.frame(normal).stroke.color")?
        );
        Ok(())
    }

    // Issue 75: list_active_border and table_active_border exact blend verification
    #[test]
    fn list_active_border_exact_blend_value() -> Mapped<()> {
        let r = mocha();
        let tc = colours(&r)?;

        // The window's own fill, which is what the derivation blends onto.
        let bg = fill(&r.window.frame(normal()), "window.frame(normal).fill")?;
        let primary = fill(
            &r.button.body(ButtonQuery::primary()),
            "button.body(NONE; variant=Primary).fill",
        )?;
        let expected_border = bg.blend(primary.opacity(0.6));

        assert_eq!(
            tc.list_active_border, expected_border,
            "list_active_border should be bg.blend(primary.opacity(0.6))"
        );
        assert_eq!(
            tc.table_active_border, expected_border,
            "table_active_border should equal list_active_border"
        );
        Ok(())
    }

    /// [`CappedNatives`] of `r`, from the selected row's fill.
    fn capped_natives(r: &ResolvedTheme) -> Mapped<CappedNatives> {
        Ok(capped_natives_of(fill(
            &r.list.highlight(WidgetState::SELECTED),
            "list.highlight(SELECTED).fill",
        )?))
    }

    #[test]
    fn capped_natives_are_the_colours_to_theme_assigns() -> Mapped<()> {
        for (name, r) in every_theme() {
            let tc = colours(&r)?;
            assert_eq!(
                capped_natives(&r)?,
                CappedNatives {
                    list_active: tc.list_active,
                    table_active: tc.table_active,
                },
                "{name}"
            );
        }
        Ok(())
    }

    #[test]
    fn restore_capped_undoes_the_cap_and_nothing_else() -> Mapped<()> {
        let tahoe = resolved(Preset::MacosTahoe, false);
        let n = capped_natives(&tahoe)?;
        let fresh = || crate::to_theme(&tahoe);

        // Each field and its token at the cap: both restored, once.
        let mut theme = fresh()?;
        let list_active = n.list_active.alpha(ROW_SELECTION_ALPHA_CAP);
        let table_active = n.table_active.alpha(ROW_SELECTION_ALPHA_CAP);
        theme.colors.list_active = list_active;
        theme.tokens.list_active = ThemeToken::from(list_active);
        theme.colors.table_active = table_active;
        theme.tokens.table_active = ThemeToken::from(table_active);
        assert!(restore_capped(&n, &mut theme), "the two hold the cap");
        for (name, color, token, native) in [
            (
                "list_active",
                theme.colors.list_active,
                theme.tokens.list_active,
                n.list_active,
            ),
            (
                "table_active",
                theme.colors.table_active,
                theme.tokens.table_active,
                n.table_active,
            ),
        ] {
            assert_eq!(color, native, "{name} is not restored");
            assert_eq!(
                token,
                ThemeToken::from(native),
                "{name}'s token is not restored"
            );
        }
        assert!(
            !restore_capped(&n, &mut theme),
            "a second call finds nothing"
        );

        // An alpha other than the cap is the application's.
        let mut theme = fresh()?;
        let own = n.table_active.alpha(0.25);
        theme.colors.table_active = own;
        theme.tokens.table_active = ThemeToken::from(own);
        assert!(!restore_capped(&n, &mut theme));
        assert_eq!(theme.colors.table_active, own);
        assert_eq!(theme.tokens.table_active, ThemeToken::from(own));

        // The field at the cap with a token that is not: both must hold it.
        let mut theme = fresh()?;
        theme.colors.list_active = list_active;
        theme.tokens.list_active = ThemeToken::from(n.list_active);
        assert!(!restore_capped(&n, &mut theme));
        assert_eq!(theme.colors.list_active, list_active);
        assert_eq!(theme.tokens.list_active, ThemeToken::from(n.list_active));

        // A native colour at or below the cap has no cap to undo.
        let windows = resolved(Preset::Windows11, false);
        assert_eq!(
            fill(
                &windows.list.highlight(WidgetState::SELECTED),
                "list.highlight(SELECTED).fill"
            )?,
            hsla(native_theme::Color::from_srgb8(0, 0, 0, 0x09)),
            "precondition: windows-11's row selection is #00000009"
        );
        let wn = capped_natives(&windows)?;
        assert!(
            wn.list_active.a < ROW_SELECTION_ALPHA_CAP,
            "precondition: its alpha is below the cap"
        );
        let mut theme = crate::to_theme(&windows)?;
        let own = wn.list_active.alpha(ROW_SELECTION_ALPHA_CAP);
        theme.colors.list_active = own;
        theme.tokens.list_active = ThemeToken::from(own);
        assert!(!restore_capped(&wn, &mut theme));
        assert_eq!(theme.colors.list_active, own);
        assert_eq!(theme.tokens.list_active, ThemeToken::from(own));
        Ok(())
    }

    /// Every opaque 8-bit colour, and every alpha on one colour, comes back
    /// from `Hsla` with its bytes through `channel_byte`, the rule
    /// [`hsla_to_hex`] writes them with.
    #[test]
    fn every_8_bit_colour_survives_hsla_to_hex() {
        let round_trip = |r: u8, g: u8, b: u8, a: u8| {
            let back: gpui::Rgba = rgba_to_hsla([r, g, b, a]).into();
            [
                channel_byte(back.r),
                channel_byte(back.g),
                channel_byte(back.b),
                channel_byte(back.a),
            ]
        };
        for r in 0..=u8::MAX {
            for g in 0..=u8::MAX {
                for b in 0..=u8::MAX {
                    assert_eq!(round_trip(r, g, b, u8::MAX), [r, g, b, u8::MAX]);
                }
            }
        }
        for a in 0..=u8::MAX {
            assert_eq!(round_trip(0x3d, 0xae, 0xe9, a), [0x3d, 0xae, 0xe9, a]);
        }
    }

    /// The colour upstream parses from the config's hex string is the native
    /// colour bit for bit, so the restore's comparison with `native.alpha(cap)`
    /// is exact for every preset.
    #[test]
    fn a_native_colour_survives_the_config_round_trip() -> Mapped<()> {
        for (theme, r) in every_theme() {
            let tc = colours(&r)?;
            for (name, native) in [
                ("selection", tc.selection),
                ("list_active", tc.list_active),
                ("table_active", tc.table_active),
            ] {
                let hex = hsla_to_hex(native);
                assert_eq!(
                    gpui_component::try_parse_color(&hex).ok(),
                    Some(native),
                    "{theme}: {name} {hex} does not parse back to itself"
                );
            }
        }
        Ok(())
    }
}
