//! The connector on the 0.8.0 model ([`native_theme`]), beside the
//! 0.7.2 one until the 0.8.0 cut removes the latter: what the connector
//! hands to iced, computed from a [`native_theme::ResolvedTheme`].
//!
//! [`to_theme`] builds the iced theme; the
//! [`styles`] module holds one function for each style function of
//! [`crate::toolkit::styles`] it has ported, of the same name. Each takes the 0.8.0
//! resolved theme, which carries its name and its scheme, so neither is
//! passed; and each returns [`Mapped`]: the value, or the [`Unmapped`]
//! source it needs that the theme leaves unstated, where the 0.7.2 function,
//! whose fields are always set, returns the value alone. Where the theme
//! states nothing for a value iced has one of its own for, iced's stays
//! (spec §10, rule 0): a value whose home the table of homes allows to be
//! unstated (`unstated_if_unset`, a soft option of a state) keeps iced's,
//! and only a value a resolved theme always states is [`Unmapped`] where it
//! is missing.
//!
//! Each function reads the model where the table of homes
//! (`native-theme/tests/next_homes.toml`, removed at the 0.8.0 cut) placed
//! the 0.7.2 field 0.7.2's mapping read, by the query its row names, and
//! hands the values to the toolkit-side function 0.7.2's mapping handed its
//! own reads to (`toolkit`), so the two shared everything after the read.
//!
//! A 0.7.2 field that is a soft option of a state (`button.active_background`,
//! `scrollbar.thumb_active_color`, `button.checked_background`, ...) is unset
//! where the theme states nothing for the state; a query at a state the theme
//! gives no rule returns the part without that state instead. Such a field is
//! read here only where the property's `from_state` bit is set at the state
//! (spec §2), and is `None` otherwise, so the old path's own fallback for the
//! unset option is taken from both models.
//!
//! A border's stroke is read as stated, with its alignment
//! (`crate::toolkit::styles::Line`), and the shared style function hands iced its
//! colour as iced on wgpu paints it over the fill that state paints: iced
//! ends a widget's fill at the border's inner edge (`iced_wgpu` 0.14.0,
//! `src/shader/quad/solid.wgsl`), so an `Outside` stroke is drawn as stated;
//! an `Inside` one, which the theme lays over the fill, is the stroke
//! composited over the fill; a `Center` one, over the fill at half its
//! alpha, the band's mean (spec §2, `StrokeAlign`). Under an opaque stroke
//! the three are the stated colour, which is the stated picture on every
//! pixel the stroke covers whole; on those it covers partly, a round
//! corner's rim, iced shows its own fill's end in place of the stated one.
//! iced on tiny-skia fills the whole bounds
//! under the border, as gpui does; a style function does not know the
//! renderer, so the connector computes for wgpu and its README records
//! tiny-skia.

// The part readers serve the style functions, which the `widgets` feature
// builds.
#![cfg_attr(not(feature = "widgets"), allow(dead_code))]

#[cfg(feature = "widgets")]
pub(crate) mod borders;
pub(crate) mod ramp;
#[cfg(feature = "widgets")]
pub mod styles;

#[cfg(test)]
mod every_theme;
#[cfg(test)]
mod tests;

use std::fmt;
use std::time::Duration;

use iced_core::{Color as IcedColor, Theme as IcedTheme};
use native_theme::{
    Color, ComplexStroke, DialogButtonOrder, IconSizes, IconStated, InputQuery, Orientation, Paint,
    PartStated, PartStyle, RequiredValue, ResolvedTheme, StatusKind, Stroke, StrokeSide,
    StyleQuery, TextStated, TextStyle, WidgetState,
};

use crate::extended::OverrideColors;
#[cfg(feature = "widgets")]
pub use crate::focus_ring::RingLook;

/// A theme property required by the connector that is either unstated in the
/// [`ResolvedTheme`] or stated in a form iced cannot represent (such as a
/// gradient-only fill, an irreducible per-side stroke, or a concentric corner
/// radius).
///
/// [`home`](Self::home) names the query and property in the theme model (for
/// example `"button.body(NONE).stroke.width"`). The connector reports this
/// error rather than inventing a fallback value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unmapped(pub(crate) &'static str);

impl Unmapped {
    /// The query and property path in the theme model that could not be mapped.
    #[must_use]
    pub fn home(&self) -> &'static str {
        self.0
    }
}

impl fmt::Display for Unmapped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the theme states no value iced can take at {}", self.0)
    }
}

impl std::error::Error for Unmapped {}

/// A mapped iced value, or the [`Unmapped`] theme property it required.
pub type Mapped<T> = Result<T, Unmapped>;

/// Where a border's stroke lies against the widget's edge, as the 0.8.0
/// model states it (`docs/archive/v0.8.0-spec.md` §2, `StrokeAlign`), in the form
/// the shared style functions take it. The 0.7.2 model states none and its
/// stroke is handed to iced as given, which is what `Outside` gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineAlign {
    Outside,
    Inside,
    Center,
}

/// A colour of the model as iced's: the same four gamma-encoded channels
/// with straight alpha, each held to `0.0..=1.0`, the range iced's own
/// constructors assert: a theme's colour may lie beyond sRGB.
#[must_use]
pub fn to_color(c: Color) -> IcedColor {
    IcedColor {
        r: c.r.clamp(0.0, 1.0),
        g: c.g.clamp(0.0, 1.0),
        b: c.b.clamp(0.0, 1.0),
        a: c.a.clamp(0.0, 1.0),
    }
}

/// `v`, or `Unmapped(home)` where it is `None`.
pub(crate) fn stated<T>(v: Option<T>, home: &'static str) -> Mapped<T> {
    v.ok_or(Unmapped(home))
}

/// A part's fill, where stated: its one colour, or, for a layered paint,
/// the colour a toolkit that paints one colour renders in its place
/// (spec §10, rule 2; [`Paint::fallback_color`]). A stated `Paint::None` is
/// no fill, here the transparent colour, a fill iced paints nothing of; a
/// state's fill the style lays over the fill at rest is read as a layer
/// instead (`styles::state_layer`), whose no fill paints nothing in that
/// state rather than the fill at rest under a transparent layer.
pub(crate) fn fill(part: &PartStyle, home: &'static str) -> Mapped<IcedColor> {
    stated(fill_color(part), home)
}

/// A part's fill as [`fill`] reads it, `None` where it is not stated or
/// has no single colour.
pub(crate) fn fill_color(part: &PartStyle) -> Option<IcedColor> {
    if !part.stated.contains(PartStated::FILL) {
        return None;
    }
    match &part.fill {
        Paint::None => Some(IcedColor::TRANSPARENT),
        Paint::Solid(c) => Some(to_color(*c)),
        paint @ Paint::Complex(_) => ramp::Ramp::of(paint)
            .map(|ramp| ramp.middle())
            .or_else(|| paint.fallback_color().map(to_color)),
    }
}

/// A part's fill as the style functions draw it, `None` where it is not
/// stated: iced's own there (spec §10, rule 0). A fill stated as none is
/// transparent, and a layered paint gives its fallback colour (spec §10,
/// rule 2: each solid layer its colour, each material its fallback, the
/// topmost opaque one). Layers that come to one linear gradient give the
/// colour halfway along it: the crate's widgets and the styles the README
/// names under *Limits* draw the gradient itself.
///
/// # Errors
///
/// [`Unmapped`] at `home` where the fill is stated as layers that are all
/// gradients and come to no one linear gradient, which have no single
/// colour for iced to paint (spec §10, rule 4), never iced's own in their
/// place.
pub fn fill_of(part: &PartStyle, home: &'static str) -> Mapped<Option<IcedColor>> {
    if part.stated.contains(PartStated::FILL) {
        fill(part, home).map(Some)
    } else {
        Ok(None)
    }
}

/// A part's fill as [`fill_of`] reads it, where a rule states it for the
/// queried state (its `from_state` bit); `None` where none does, a soft
/// option's unset value. The rule is for some flag of the query, not a
/// given one (spec §2, `from_state`).
///
/// # Errors
///
/// As [`fill_of`].
pub fn state_fill_of(part: &PartStyle, home: &'static str) -> Mapped<Option<IcedColor>> {
    if part.from_state.contains(PartStated::FILL) {
        fill(part, home).map(Some)
    } else {
        Ok(None)
    }
}

/// `stroke` as iced's one border draws it: as [`Stroke::prevailing`] gives
/// it (spec §10, rule 2), and a per-side stroke that does not reduce to one,
/// a line on one edge among them, as no stroke, a border 0 wide that keeps
/// the part's corners. So such a line never fails the theme; it is not
/// drawn (the README's *Limits*).
pub(crate) fn border_stroke(stroke: &Stroke) -> Stroke {
    match stroke.prevailing() {
        Stroke::Complex(_) => Stroke::None,
        reduced => reduced,
    }
}

/// A part's stroke colour as stated, where stated as one stroke of one
/// colour, in any alignment; `None` where it is not stated, or stated in a
/// form iced cannot draw. The style functions take it with its alignment
/// and composite it over the fill each state paints (the module's doc), so
/// this is the theme's colour, not always the one iced draws. A per-side
/// stroke is read as [`Stroke::prevailing`] gives it (spec §10, rule 2): a
/// fourth side's other colour is not drawn; one that does not reduce has no
/// colour iced draws.
pub fn stroke_color_of(part: &PartStyle) -> Option<IcedColor> {
    match &border_stroke(&part.stroke) {
        Stroke::Uniform { color, .. } if part.stated.contains(PartStated::STROKE) => {
            Some(to_color(*color))
        }
        _ => None,
    }
}

/// A part's stroke colour as [`stroke_color_of`] reads it, `None` where no
/// rule states it for the queried state. The rule is for some flag of the
/// query, not a given one (spec §2, `from_state`).
pub fn state_stroke_color_of(part: &PartStyle) -> Option<IcedColor> {
    part.from_state
        .contains(PartStated::STROKE)
        .then(|| stroke_color_of(part))
        .flatten()
}

/// A part's stroke width, where stated as one stroke, in any alignment, or
/// as none, which is no width, as is a per-side stroke
/// [`Stroke::prevailing`] does not reduce, which iced's one border cannot
/// draw; `None` where it is not stated.
pub fn stroke_width_of(part: &PartStyle) -> Option<f32> {
    if !part.stated.contains(PartStated::STROKE) {
        return None;
    }
    match &border_stroke(&part.stroke) {
        Stroke::None => Some(0.0),
        Stroke::Uniform { width, .. } => Some(*width),
        _ => None,
    }
}

/// A part's corner radius as one radius: one radius stated for every
/// corner, square corners, which are no radius, or a pill, which iced rounds
/// by a radius its renderers clamp to half the shorter side
/// (`crate::toolkit::styles::pill`); `None` where it is not stated, or stated as
/// per-corner radii that differ, or as a concentric radius, which needs the
/// container's. iced's corner is circular, so a continuous curve is drawn as
/// the circular corner of its radius (spec §10, rule 2).
#[cfg(feature = "widgets")]
pub fn radius_of(part: &PartStyle) -> Option<f32> {
    use native_theme::CornerRadius;

    if !part.stated.contains(PartStated::CORNERS) {
        return None;
    }
    match part.corners.radius {
        CornerRadius::None => Some(0.0),
        CornerRadius::Uniform(r) => Some(r),
        CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        } => [top_right, bottom_right, bottom_left]
            .iter()
            .all(|&r| r == top_left)
            .then_some(top_left),
        CornerRadius::Pill => Some(crate::toolkit::styles::pill().top_left),
        _ => None,
    }
}

/// A part's padding, top, right, bottom, left, each side where stated.
pub fn padding_of(part: &PartStyle) -> [Option<f32>; 4] {
    let side = |bit: PartStated, v: f32| part.stated.contains(bit).then_some(v);
    let p = &part.padding;
    [
        side(PartStated::PADDING_TOP, p.top),
        side(PartStated::PADDING_RIGHT, p.right),
        side(PartStated::PADDING_BOTTOM, p.bottom),
        side(PartStated::PADDING_LEFT, p.left),
    ]
}

/// `part` with each side of its padding it leaves unstated `other`'s, where
/// that states it.
#[cfg(feature = "widgets")]
pub(crate) fn padded_as(mut part: PartStyle, other: &PartStyle) -> PartStyle {
    let (own, others) = (&mut part.padding, &other.padding);
    for (side, own, theirs) in [
        (PartStated::PADDING_TOP, &mut own.top, others.top),
        (PartStated::PADDING_RIGHT, &mut own.right, others.right),
        (PartStated::PADDING_BOTTOM, &mut own.bottom, others.bottom),
        (PartStated::PADDING_LEFT, &mut own.left, others.left),
    ] {
        if !part.stated.contains(side) && other.stated.contains(side) {
            *own = theirs;
            part.stated |= side;
        }
    }
    part
}

/// A tool button's body at `query`: `toolbar.button`, a side of its padding
/// and the corners it leaves unstated a push button's at rest,
/// `button.body(NONE)`'s.
#[cfg(feature = "widgets")]
pub(crate) fn tool_body(r: &ResolvedTheme, query: StyleQuery) -> PartStyle {
    let push = r.button.body(WidgetState::NONE);
    let mut body = padded_as(r.toolbar.button(query), &push);
    if !body.stated.contains(PartStated::CORNERS) && push.stated.contains(PartStated::CORNERS) {
        body.corners = push.corners;
        body.stated |= PartStated::CORNERS;
    }
    body
}

/// A text style's colour, where stated.
pub(crate) fn text_color(text: &TextStyle, home: &'static str) -> Mapped<IcedColor> {
    stated(text_color_of(text), home)
}

/// A text style's colour as `text_color` reads it, `None` where it is not
/// stated.
pub fn text_color_of(text: &TextStyle) -> Option<IcedColor> {
    text.stated
        .contains(TextStated::COLOR)
        .then(|| to_color(text.color))
}

/// A text style's colour where a rule states it for the queried state, as
/// [`text_color`] reads it; `None` where none does.
pub(crate) fn state_text_color(text: &TextStyle, home: &'static str) -> Mapped<Option<IcedColor>> {
    if text.from_state.contains(TextStated::COLOR) {
        text_color(text, home).map(Some)
    } else {
        Ok(None)
    }
}

/// A text style's colour as `state_text_color` reads it, `None` where no
/// rule states it for the queried state or it is not stated. The rule is
/// for some flag of the query, not a given one (spec §2, `from_state`).
pub fn state_text_color_of(text: &TextStyle) -> Option<IcedColor> {
    text.from_state
        .contains(TextStated::COLOR)
        .then(|| text_color_of(text))
        .flatten()
}

/// iced's six-colour palette: `background` and `text` the window's
/// (`colors.window.background`, `colors.window.foreground`), `primary`,
/// `success`, `warning` and `danger` the accent's, success's, warning's and
/// error's fills (`colors.accent.fill`, `colors.success.fill`,
/// `colors.warning.fill`, `colors.error.fill`), each alpha channel kept.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no window background or foreground.
pub(crate) fn to_palette(r: &ResolvedTheme) -> Mapped<iced_core::theme::Palette> {
    let c = &r.colors;
    Ok(iced_core::theme::Palette {
        background: to_color(stated(c.window.background, "colors.window.background")?),
        text: to_color(stated(c.window.foreground, "colors.window.foreground")?),
        primary: to_color(c.accent.fill),
        success: to_color(c.success.fill),
        warning: to_color(c.warning.fill),
        danger: to_color(c.error.fill),
    })
}

/// The colours the connector writes over iced's generated extended palette.
fn override_colors(r: &ResolvedTheme) -> Mapped<OverrideColors> {
    let c = &r.colors;
    Ok(OverrideColors {
        placeholder: text_color(
            &r.input.placeholder(InputQuery::from(WidgetState::NONE)),
            "input.placeholder(NONE).color",
        )?,
        surface: to_color(stated(c.view.background, "colors.view.background")?),
        foreground: to_color(stated(c.window.foreground, "colors.window.foreground")?),
        accent_fg: to_color(c.accent.foreground),
        success_fg: status_text(r, StatusKind::Success),
        danger_fg: status_text(r, StatusKind::Error),
        warning_fg: status_text(r, StatusKind::Warning),
    })
}

/// The text on the status colour of `kind`
/// (`colors.<kind>.foreground`) where the theme states it
/// (`RequiredValue::StatusForeground`); `None` where it holds the model's
/// default, for which iced's own pair stands (spec §2.1, the toolkit's own
/// value; kde-breeze states none, K121).
pub(crate) fn status_text(r: &ResolvedTheme, kind: StatusKind) -> Option<IcedColor> {
    let c = &r.colors;
    let colors = match kind {
        StatusKind::Error => &c.error,
        StatusKind::Success => &c.success,
        StatusKind::Warning => &c.warning,
        StatusKind::Information => &c.info,
        _ => return None,
    };
    r.states(RequiredValue::StatusForeground(kind))
        .then(|| to_color(colors.foreground))
}

/// The iced theme, named by the theme's name, its light/dark flag
/// (`Extended::is_dark`, which iced uses for the window title bar) the
/// theme's scheme.
///
/// Builds a custom theme using `Theme::custom_with_fn()`, which:
/// 1. Maps the 6 Palette fields from the theme's colours
/// 2. Generates an Extended palette, then overrides `background.base.text`,
///    secondary, background.weak and the status-family `.base.text` entries
///    via `extended::apply_overrides()`
///
/// The resulting theme carries the mapped Palette and Extended palette. iced's
/// built-in `Catalog` implementations for `Theme` -- one in each
/// `iced_widget` module that has a style, among them `button`, `container`,
/// `text_input`, `scrollable`, `checkbox`, `slider` and `progress_bar` --
/// derive their `Style` structs from this palette, so no `Catalog`
/// implementation of ours is needed. A `Tooltip` has no `Catalog` of its own:
/// it is styled as a container (`Theme: container::Catalog`, iced_widget
/// 0.14.2 `src/tooltip.rs:70`, `:139-148`).
///
/// Note: iced has no `info` color family in its Extended palette, so the
/// info colours are not mapped automatically. Use [`info_color()`] and
/// [`info_text_color()`] to access them.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no window background or foreground,
/// no content background or no input placeholder colour.
pub fn to_theme(r: &ResolvedTheme) -> Mapped<iced_core::theme::Theme> {
    Ok(crate::theme_from(
        &r.name,
        to_palette(r)?,
        override_colors(r)?,
        r.context.scheme,
    ))
}

/// The theme `around`, its lines between the cells of iced's own `table` in
/// `list.grid_color`. iced's `Table` has a `Catalog` and a `Style` but no
/// setter for either, and draws its lines in the palette's
/// `background.strong` (iced_widget 0.14.2 `src/table.rs`, `default`): give
/// this to an `iced_widget::themer` round the table alone, as a cell that
/// reads that colour takes it too. [`widgets::Table`](crate::widgets::Table)
/// draws the whole table as the theme states it.
#[must_use]
pub fn table_theme(r: &ResolvedTheme, around: &IcedTheme) -> IcedTheme {
    let mut extended = *around.extended_palette();
    extended.background.strong.color = to_color(r.list.grid_color);
    IcedTheme::custom_with_fn(around.to_string(), around.palette(), move |_| extended)
}

// ---------------------------------------------------------------------------
// The crate root's accessors, each read at its home in the table of homes
// ---------------------------------------------------------------------------

/// The border width, in logical pixels (`layout.border_width`), for a
/// border an application draws itself; each style takes its own part's
/// stroke.
#[must_use]
pub fn border_line_width(r: &ResolvedTheme) -> f32 {
    r.layout.border_width
}

/// The share of the text colour already folded into every stated border
/// colour (`layout.border_opacity`).
#[must_use]
pub fn border_opacity(r: &ResolvedTheme) -> f32 {
    r.layout.border_opacity
}

/// Whether shadows are drawn by default (`layout.shadow_enabled`), for a
/// surface an application shadows itself; each style casts the shadows its
/// own part states (`styles`).
#[must_use]
pub fn border_shadow_enabled(r: &ResolvedTheme) -> bool {
    r.layout.shadow_enabled
}

/// The disabled control opacity: the whole widget's fade on top of its
/// disabled colours (`colors.disabled_opacity`); 1.0 where the platform dims
/// by colour alone.
#[must_use]
pub fn disabled_opacity(r: &ResolvedTheme) -> f32 {
    r.colors.disabled_opacity
}

/// The text colour of disabled elements (`colors.disabled_text`), for text
/// an application draws itself; each style takes its own part's disabled
/// label.
#[must_use]
pub fn disabled_text_color(r: &ResolvedTheme) -> IcedColor {
    to_color(r.colors.disabled_text)
}

/// The focus ring's stroke width, in logical pixels
/// (`focus_ring.stroke.width`); 0 where the ring has no stroke. A stroke
/// per side whose sides differ gives the width the connector's ring draws
/// all round, its widest painted side's (`ring_stroke`, a `[toolkit]`
/// limit: iced's `Border` has one width).
///
/// # Errors
///
/// [`Unmapped`] where every side of a stroke per side that has a width is
/// painted with a gradient alone.
pub fn focus_ring_width(r: &ResolvedTheme) -> Mapped<f32> {
    Ok(
        match ring_stroke(&r.focus_ring.stroke, "focus_ring.stroke.width")? {
            Some((width, _)) => width,
            None => 0.0,
        },
    )
}

/// The gap between an element's edge and its focus ring, in logical pixels
/// (`focus_ring.offset`).
#[must_use]
pub fn focus_ring_offset(r: &ResolvedTheme) -> f32 {
    r.focus_ring.offset
}

/// The per-context icon sizes (`icons.sizes`), each
/// `None` where the theme states none.
#[must_use]
pub fn icon_sizes(r: &ResolvedTheme) -> &IconSizes {
    &r.icons.sizes
}

/// The four text roles of 0.7.2's `text_scale`, each the typography's style
/// at its home laid over the body (`Typography::over_body`), or the body's
/// where the theme defines no such role (the table of homes, rows
/// `text_scale.*`, `home_fallback`).
#[derive(Clone, Debug)]
pub struct TextScale {
    /// `typography.caption`.
    pub caption: TextStyle,
    /// `typography.headline`.
    pub section_heading: TextStyle,
    /// `typography.title1`.
    pub dialog_title: TextStyle,
    /// `typography.display`.
    pub display: TextStyle,
}

/// The text scale: the four text roles 0.7.2 names, `caption`,
/// `section_heading`, `dialog_title` and `display`, each a size,
/// weight and line height as the theme states them, already scaled by the
/// text scale the theme was resolved for, in the body's family, colour and
/// slant where the role states none.
#[must_use]
pub fn text_scale(r: &ResolvedTheme) -> TextScale {
    let t = &r.typography;
    TextScale {
        caption: t.over_body(t.caption.as_ref()),
        section_heading: t.over_body(t.headline.as_ref()),
        dialog_title: t.over_body(t.title1.as_ref()),
        display: t.over_body(t.display.as_ref()),
    }
}

/// The line height multiplier (`typography.line_height_multiplier`), the
/// raw multiplier (e.g., 1.4), for iced's
/// `LineHeight::Relative(native_theme_iced::line_height(&r))` on Text
/// widgets. Font-size agnostic -- works correctly for both the primary UI
/// font and monospace text.
///
/// For absolute pixels (layout math), multiply by the appropriate font
/// size: `line_height(&r) * font_size(&r)`.
#[must_use]
pub fn line_height(r: &ResolvedTheme) -> f32 {
    r.typography.line_height_multiplier
}

/// A text style's weight, where stated.
fn text_weight(text: &TextStyle, home: &'static str) -> Mapped<u16> {
    if text.stated.contains(TextStated::WEIGHT) {
        Ok(text.weight)
    } else {
        Err(Unmapped(home))
    }
}

/// The body text's CSS weight (100-900, `typography.body.weight`), for
/// [`crate::to_iced_weight`].
///
/// iced 0.14 draws a weight only where the family has a face at exactly
/// that weight, and otherwise falls through to another family; see the
/// README's *Fonts* section.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no body weight.
pub fn font_weight(r: &ResolvedTheme) -> Mapped<u16> {
    text_weight(&r.typography.body, "typography.body.weight")
}

/// The monospace text's CSS weight (100-900,
/// `typography.monospace.weight`).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no monospace weight.
pub fn mono_font_weight(r: &ResolvedTheme) -> Mapped<u16> {
    text_weight(&r.typography.monospace, "typography.monospace.weight")
}

/// Which end of a dialog's button row its affirmative button sits at
/// (`dialog.button_order`): the order in which to add a dialog's buttons to
/// the row a consumer lays them out in, whether the affirmative button leads
/// or trails.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no order.
pub fn dialog_button_order(r: &ResolvedTheme) -> Mapped<DialogButtonOrder> {
    stated(r.dialog.button_order, "dialog.button_order")
}

/// The space between a dialog's buttons, in logical pixels
/// (`dialog.button_gap`), for the row a consumer lays them out in: iced has
/// no dialog, so the button row is the consumer's.
#[must_use]
pub fn dialog_button_gap(r: &ResolvedTheme) -> f32 {
    r.dialog.button_gap
}

/// iced's own scroll bar width: `Scrollbar::new()` is `Scrollbar::default()`,
/// `width: 10.0` (iced_widget 0.14.2 `src/scrollable.rs:330-346`), a field
/// the crate exposes no getter for.
pub(crate) const ICED_SCROLLBAR_WIDTH: f32 = 10.0;

/// iced's own scroller width: `Scrollbar::default()`'s `scroller_width: 10.0`
/// (iced_widget 0.14.2 `src/scrollable.rs`, `impl Default for Scrollbar`), a
/// field the crate exposes no getter for.
#[cfg(feature = "widgets")]
pub(crate) const ICED_SCROLLER_WIDTH: f32 = 10.0;

/// The vertical scroll bar's groove
/// width, in logical pixels (`scrollbar.track(NONE; orientation=Vertical)
/// .min_size[0]`), iced's own (10) where the theme states none, as
/// `styles::scrollbar` (feature `widgets`) then leaves it.
///
/// # Errors
///
/// None: a theme that states no groove width gets iced's own.
pub fn scrollbar_groove_width(r: &ResolvedTheme) -> Mapped<f32> {
    let vertical = StyleQuery::<()>::new(WidgetState::NONE).orientation(Orientation::Vertical);
    scrollbar_groove_width_of(r.scrollbar.track(vertical).min_size[0])
}

/// [`scrollbar_groove_width`] of the groove's least width.
fn scrollbar_groove_width_of(width: Option<f32>) -> Mapped<f32> {
    Ok(width.unwrap_or(ICED_SCROLLBAR_WIDTH))
}

/// The fill of a hovered column-header section, where a rule states one
/// (`list.header(HOVER).fill`); `None` where none does, and the header keeps
/// its fill at rest. iced's `table` has no style setter, and a header cell
/// is the application's own element (iced_widget 0.14.2
/// `src/table.rs:35-44`, `:149-187`); for a header the application draws.
///
/// # Errors
///
/// [`Unmapped`] where the fill is stated as a layered paint with no
/// fallback colour.
pub fn list_header_hover_background(r: &ResolvedTheme) -> Mapped<Option<IcedColor>> {
    state_fill_of(
        &r.list.header(WidgetState::HOVER),
        "list.header(HOVER).fill",
    )
}

/// The fill of a pressed column-header section, where a rule states one
/// (`list.header(PRESSED).fill`); `None` where none does. As
/// [`list_header_hover_background`].
///
/// # Errors
///
/// [`Unmapped`] where the fill is stated as a layered paint with no
/// fallback colour.
pub fn list_header_active_background(r: &ResolvedTheme) -> Mapped<Option<IcedColor>> {
    state_fill_of(
        &r.list.header(WidgetState::PRESSED),
        "list.header(PRESSED).fill",
    )
}

/// The delay between the pointer coming to rest on an element and its
/// tooltip showing (`timings.tooltip_show_ms`), as a `Duration`, for
/// `Tooltip::delay` (iced_widget 0.14.2 `src/tooltip.rs:126`); `None` where
/// the theme states none: a `Tooltip` then keeps iced's own delay,
/// `Duration::ZERO` (`:106`), and opens at once.
#[must_use]
pub fn tooltip_show_delay(r: &ResolvedTheme) -> Option<Duration> {
    r.timings
        .tooltip_show_ms
        .map(|ms| Duration::from_millis(u64::from(ms)))
}

// ---------------------------------------------------------------------------
// The crate root's helpers, each read at its home in the table of homes
// ---------------------------------------------------------------------------

/// The border and divider colour
/// (`colors.window.border`), into which the model has already folded the
/// border opacity.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no window border colour.
pub fn border_color(r: &ResolvedTheme) -> Mapped<IcedColor> {
    stated(r.colors.window.border, "colors.window.border").map(to_color)
}

/// The default corner radius
/// (`layout.corner_radius`).
#[must_use]
pub fn border_corner_radius(r: &ResolvedTheme) -> f32 {
    r.layout.corner_radius
}

/// The default large corner radius
/// (`layout.corner_radius_lg`).
#[must_use]
pub fn border_corner_radius_lg(r: &ResolvedTheme) -> f32 {
    r.layout.corner_radius_lg
}

/// The focus indicator's colour
/// (`colors.focus_ring`).
#[must_use]
pub fn focus_ring_color(r: &ResolvedTheme) -> IcedColor {
    to_color(r.colors.focus_ring)
}

/// The hyperlink colour (`colors.link`).
#[must_use]
pub fn link_color(r: &ResolvedTheme) -> IcedColor {
    to_color(r.colors.link)
}

/// The selection highlight's fill
/// (`colors.selection.background`).
#[must_use]
pub fn selection_background(r: &ResolvedTheme) -> IcedColor {
    to_color(r.colors.selection.background)
}

/// The info/attention colour (`colors.info.fill`). iced has no `info`
/// family in its Extended palette, so this colour is not mapped
/// automatically: this helper reads it directly.
#[must_use]
pub fn info_color(r: &ResolvedTheme) -> IcedColor {
    to_color(r.colors.info.fill)
}

/// The text colour on an info fill
/// (`colors.info.foreground`), the model's default where the theme states
/// none: iced has no information family to pair one with (spec S §2.1, the
/// default otherwise). A message or a badge reads the theme's parts
/// `message` and `badge` instead, which put no text on a solid status
/// colour.
#[must_use]
pub fn info_text_color(r: &ResolvedTheme) -> IcedColor {
    to_color(r.colors.info.foreground)
}

/// The text colour on a warning fill: `colors.warning.foreground` where the
/// theme states it (`RequiredValue::StatusForeground`), else the text iced
/// pairs with the warning fill (`Pair::new` against the window's text, as
/// `to_theme`'s `extended_palette().warning.base.text`; the model's own
/// default where the theme states no window text either, which `to_theme`
/// cannot map). The warning fill itself is mapped to `palette.warning`
/// already.
#[must_use]
pub fn warning_text_color(r: &ResolvedTheme) -> IcedColor {
    let c = &r.colors;
    match (status_text(r, StatusKind::Warning), c.window.foreground) {
        (Some(stated), _) => stated,
        (None, Some(text)) => {
            iced_core::theme::palette::Pair::new(to_color(c.warning.fill), to_color(text)).text
        }
        (None, None) => to_color(c.warning.foreground),
    }
}

/// The colour of a dialog's title (`dialog.title.color`), for the title
/// text a consumer puts in the dialog it draws: the title is a text of the
/// consumer's own, coloured with `Text::color`.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no title colour.
pub fn dialog_title_font_color(r: &ResolvedTheme) -> Mapped<IcedColor> {
    text_color(&r.dialog.title, "dialog.title.color")
}

/// The colour of an expander's disclosure arrow (`expander.arrow(NONE)
/// .color`), and the header label's (`expander.header_label(NONE).color`)
/// where the theme states none -- the arrow is then the colour of the title
/// it sits beside.
///
/// For the arrow a consumer draws in the header `styles::expander` styles:
/// iced has no expander, so the arrow is the consumer's own drawing. An open
/// expander's is `expander.arrow(OPEN).color`, which
/// `widgets::expander_arrow` draws.
///
/// # Errors
///
/// [`Unmapped`] where the theme states neither.
pub fn expander_arrow_color(r: &ResolvedTheme) -> Mapped<IcedColor> {
    let x = &r.expander;
    let arrow = x.arrow(WidgetState::NONE);
    if arrow.stated.contains(IconStated::COLOR) {
        return Ok(to_color(arrow.color));
    }
    text_color(
        &x.header_label(WidgetState::NONE),
        "expander.header_label(NONE).color",
    )
}

/// The body text's family as stated (`typography.body.family`). To name
/// the family iced's font database holds for it, use [`system_font_family`]
/// (feature `system-fonts`).
#[must_use]
pub fn font_family(r: &ResolvedTheme) -> &str {
    &r.typography.body.family
}

/// The monospace text's family as stated (`typography.monospace.family`).
/// To name the family iced's font database holds for it, use
/// [`system_font_family`] (feature `system-fonts`).
#[must_use]
pub fn mono_font_family(r: &ResolvedTheme) -> &str {
    &r.typography.monospace.family
}

/// The body text's size in logical pixels (`typography.body.size_px`),
/// already scaled by the text scale the theme was resolved for, so no
/// preferences are passed.
///
/// iced fixes its default text size when the renderer is created
/// (`iced_wgpu` 0.14.0 `window/compositor.rs:294-300`; `text::Renderer` only
/// reads it back), so text given no size stays at that default whatever
/// theme is installed later. Size every text-bearing widget from the theme
/// instead: body text with this size, and a widget whose text the model
/// states, or text in a [`text_scale`] role, with that text style's
/// `size_px`. The receivers are `Text::size` and `font`; `text_size` and
/// `font` on `checkbox`, `radio`, `toggler` and `pick_list`; `size` and
/// `font` on `text_input`, `combo_box` and `text_editor`.
/// [`crate::to_iced_weight`] turns the weight into iced's; the README's
/// *Fonts* section shows the whole `Font`, with the family,
/// and what iced 0.14 draws for a weight the family has no face of.
#[must_use]
pub fn font_size(r: &ResolvedTheme) -> f32 {
    r.typography.body.size_px
}

/// The monospace text's size in logical pixels
/// (`typography.monospace.size_px`), already scaled as [`font_size`]'s.
#[must_use]
pub fn mono_font_size(r: &ResolvedTheme) -> f32 {
    r.typography.monospace.size_px
}

/// A dialog's greatest width in logical pixels (`dialog.panel.max_size[0]`),
/// `None` where the theme states none, for `Container::max_width`
/// (iced_widget 0.14.2 `src/container.rs:133`) on the container a consumer
/// draws a dialog in.
#[must_use]
pub fn dialog_max_width(r: &ResolvedTheme) -> Option<f32> {
    r.dialog.panel.max_size[0]
}

/// A dialog's greatest height in logical pixels
/// (`dialog.panel.max_size[1]`), `None` where the theme states none, for
/// `Container::max_height` (iced_widget 0.14.2 `src/container.rs:139`).
#[must_use]
pub fn dialog_max_height(r: &ResolvedTheme) -> Option<f32> {
    r.dialog.panel.max_size[1]
}

/// A dialog's least width in logical pixels (`dialog.panel.min_size[0]`),
/// `None` where the theme states none. A `Container` takes no minimum, so
/// the floor goes in the content, as [`dialog_min_height`]'s does: below
/// it, in a column, a `space` as wide as this less the container's
/// horizontal padding ([`dialog_padding`]), which the column grows to. A
/// column that holds a `Fill` child is `Fill` itself (iced_widget 0.14.2
/// `src/column.rs:148`), as wide as the container lets it be, and the floor
/// then widens nothing: it holds for content that shrinks to fit.
#[must_use]
pub fn dialog_min_width(r: &ResolvedTheme) -> Option<f32> {
    r.dialog.panel.min_size[0]
}

/// A dialog's least height in logical pixels (`dialog.panel.min_size[1]`),
/// `None` where the theme states none. A `Container` takes no minimum
/// (iced_widget 0.14.2 `src/container.rs`, `max_width` and `max_height` its
/// only bounds), so the floor goes in the content: beside it, in a row, a
/// `space` as tall as this less the container's vertical padding
/// ([`dialog_padding`]), which the row grows to; [`dialog_min_width`]'s
/// floor goes below it, in a column.
#[must_use]
pub fn dialog_min_height(r: &ResolvedTheme) -> Option<f32> {
    r.dialog.panel.min_size[1]
}

/// A table header row's height in logical pixels
/// (`list.header(NONE).min_size[1]`), `None` where the theme states none.
/// iced's `table` has no row height of its own: it makes each row as tall
/// as its tallest cell (iced_widget 0.14.2 `src/table.rs:312`, `:410`) and
/// pads it by `padding_y` above and below, so the height reaches a header
/// through its cells' height, less that padding. Where the theme states
/// none, the header keeps the height the caller gives it otherwise (the
/// showcase's: a row's).
#[must_use]
pub fn list_header_height(r: &ResolvedTheme) -> Option<f32> {
    r.list.header(WidgetState::NONE).min_size[1]
}

/// A toolbar's least outer height in logical pixels
/// (`toolbar.bar(NONE).min_size[1]`), the rule under the bar included, or
/// `None` where the theme states none: KDE's and GNOME's toolbars size to
/// their content (docs/platform-facts.md §2.13), so a consumer leaves the
/// bar's height to its content there. It is a minimum, as the gpui
/// connector's `geometry::toolbar` takes it (`min_h`): the bar grows with
/// items taller than it, as at a text scale above 1. A `Container` takes no
/// minimum (iced_widget 0.14.2 `src/container.rs`), so the floor goes in the
/// content: beside the items, in a row, a `space` as tall as this less the
/// rule's width ([`toolbar_border_line_width`]) and the container's
/// vertical padding ([`toolbar_padding`]), which the row grows to.
#[must_use]
pub fn toolbar_bar_height(r: &ResolvedTheme) -> Option<f32> {
    r.toolbar.bar(WidgetState::NONE).min_size[1]
}

/// The space between a toolbar's items in logical pixels
/// (`toolbar.item_gap`), for `Row::spacing` on the row a consumer lays them
/// out in, or `None` where the theme states none (docs/platform-facts.md
/// §2.13).
#[must_use]
pub fn toolbar_item_gap(r: &ResolvedTheme) -> Option<f32> {
    r.toolbar.item_gap
}

/// The height of the rule under a toolbar in logical pixels, for
/// `rule::horizontal` (`styles::toolbar_rule` styles it): of a stroke per
/// side (`toolbar.bar(NONE).stroke`), which iced's one container border
/// cannot draw, its bottom side's width; 0, which draws none, for a stroke
/// stated as none and for one line all round (a stroke per side that
/// [`Stroke::prevailing`] reduces to one too), which `styles::toolbar`'s
/// container draws as its border; 0 too where the theme states no stroke
/// for the bar (the macOS presets, platform-facts.md §2.13), as iced's
/// container draws no border by default.
///
/// # Errors
///
/// None: every stroke the theme states has a bottom side.
pub fn toolbar_border_line_width(r: &ResolvedTheme) -> Mapped<f32> {
    let bar = r.toolbar.bar(WidgetState::NONE);
    if !bar.stated.contains(PartStated::STROKE) {
        return Ok(iced_core::Border::default().width);
    }
    Ok(match (&bar.stroke.prevailing(), bottom_side(&bar.stroke)) {
        (Stroke::Uniform { .. }, _) => 0.0,
        (_, Stroke::Uniform { width, .. }) => width,
        _ => 0.0,
    })
}

/// The line on the bottom edge of `stroke`, as one stroke: a uniform stroke
/// or none as it is, and of a stroke per side its bottom side, in its
/// colour, or the colour a toolkit that paints one colour renders in place
/// of a layered paint ([`Paint::fallback_color`]); no stroke where that
/// side is 0 wide or has no colour. The rule under a toolbar is that line
/// (spec I2).
pub(crate) fn bottom_side(stroke: &Stroke) -> Stroke {
    one_side(stroke, |sides| &sides.bottom)
}

/// The side `side` picks of `stroke`, as one stroke ([`bottom_side`]).
fn one_side(stroke: &Stroke, side: impl Fn(&ComplexStroke) -> &StrokeSide) -> Stroke {
    let Stroke::Complex(sides) = stroke else {
        return stroke.clone();
    };
    let side = side(sides);
    let color = match &side.paint {
        Paint::Solid(color) => Some(*color),
        paint => paint.fallback_color(),
    };
    match color {
        Some(color) if side.width > 0.0 => Stroke::Uniform {
            width: side.width,
            color,
            align: sides.align,
        },
        _ => Stroke::None,
    }
}

/// A part's stroke width as iced outlines it: the stated one, a stated
/// `Stroke::None` no width, as is a stroke iced's one border cannot draw
/// ([`border_stroke`]), and the width of iced's own border,
/// `Border::default()`, where the theme states none (spec §10, rule 0).
pub(crate) fn line_width(part: &PartStyle) -> f32 {
    if !part.stated.contains(PartStated::STROKE) {
        return iced_core::Border::default().width;
    }
    match border_stroke(&part.stroke) {
        Stroke::Uniform { width, .. } => width,
        _ => 0.0,
    }
}

/// The padding inside a flat look's part `part`, whose framed kind is
/// `framed`: each stated side plus the resting, framed stroke's width (S
/// §2, sizes and states: a flat look never changes the size), the part's
/// own line where it draws one at rest, else `framed`'s; `default`'s side
/// where the theme states none.
pub(crate) fn padding_framed(
    part: &PartStyle,
    framed: &PartStyle,
    default: iced_core::Padding,
) -> iced_core::Padding {
    let own = line_width(part);
    let line = if part.stated.contains(PartStated::STROKE) && own > 0.0 {
        own
    } else {
        line_width(framed)
    };
    padding_with(part, line, default)
}

/// A part's padding, each side the stated side plus `extra`, and
/// `default`'s side where the theme states none.
pub(crate) fn padding_with(
    part: &PartStyle,
    extra: f32,
    default: iced_core::Padding,
) -> iced_core::Padding {
    padding_with_sides(part, [extra; 4], default)
}

/// A part's padding, each side the stated side plus that side's `extra`,
/// top, right, bottom, left, and `default`'s side where the theme states
/// none.
pub(crate) fn padding_with_sides(
    part: &PartStyle,
    extra: [f32; 4],
    default: iced_core::Padding,
) -> iced_core::Padding {
    let side = |bit: PartStated, v: f32, extra: f32, own: f32| {
        if part.stated.contains(bit) {
            v + extra
        } else {
            own
        }
    };
    let p = &part.padding;
    let [top, right, bottom, left] = extra;
    iced_core::Padding {
        top: side(PartStated::PADDING_TOP, p.top, top, default.top),
        right: side(PartStated::PADDING_RIGHT, p.right, right, default.right),
        bottom: side(PartStated::PADDING_BOTTOM, p.bottom, bottom, default.bottom),
        left: side(PartStated::PADDING_LEFT, p.left, left, default.left),
    }
}

/// A part's padding inside its border: each stated side plus the part's
/// stroke width ([`line_width`]), `default`'s side where the theme states
/// none.
///
/// The model's padding lies inside the border, while iced lays a widget's
/// content out `padding` in from the widget's bounds (`layout::padded`,
/// iced_core 0.14.0 `src/layout.rs:170-199`) and paints the border inside
/// those same bounds, over the padding (`renderer::Quad { bounds, border, ..
/// }`, iced_widget 0.14.2 `src/button.rs:382-388`,
/// `src/text_input.rs:473-478`, `src/pick_list.rs:590-595`). So a stated
/// side reaches iced as the side plus the line width, and the content sits
/// where the platform puts it. An unstated side is `default`'s, the widget's
/// own geometry, measured as iced measures it.
pub(crate) fn padding_inside(part: &PartStyle, default: iced_core::Padding) -> iced_core::Padding {
    padding_with(part, line_width(part), default)
}

/// The padding inside a dialog's border as an iced
/// [`Padding`](iced_core::Padding), for the `container` a consumer draws a
/// dialog in (`styles::dialog`, feature `widgets`): each side the stated
/// side of `dialog.panel`'s padding, as it goes round content with neither
/// header nor footer (`native_theme::DialogWidget::content_padding`), plus
/// its stroke width, and `default`'s side where the theme states none. iced has no dialog widget, so it has
/// no default padding of its own; `default` is the caller's, measured from
/// the bounds as iced measures a padding.
///
/// # Errors
///
/// None: a stroke per side that [`Stroke::prevailing`] does not reduce,
/// which iced's one border cannot draw, adds no width.
pub fn dialog_padding(
    r: &ResolvedTheme,
    default: iced_core::Padding,
) -> Mapped<iced_core::Padding> {
    Ok(dialog_content_padding(&r.dialog, [false, false], default))
}

/// The padding of `dialog`'s content inside its panel's border, with or
/// without a header and a footer (`areas`, in that order): each stated side
/// (`native_theme::DialogWidget::content_padding`) plus the panel's stroke
/// width, and `default`'s side where the theme states none.
pub(crate) fn dialog_content_padding(
    dialog: &native_theme::DialogWidget,
    areas: [bool; 2],
    default: iced_core::Padding,
) -> iced_core::Padding {
    let line = line_width(&dialog.panel);
    let [header, footer] = areas;
    let [top, right, bottom, left] = dialog.content_padding(header, footer);
    let side = |stated: Option<f32>, own: f32| stated.map_or(own, |v| v + line);
    iced_core::Padding {
        top: side(top, default.top),
        right: side(right, default.right),
        bottom: side(bottom, default.bottom),
        left: side(left, default.left),
    }
}

/// The padding of a toolbar's bar as an iced
/// [`Padding`](iced_core::Padding), for the `container` a consumer draws its
/// toolbar in (`styles::toolbar`, feature `widgets`): each side
/// `toolbar.bar(NONE).padding` states, and `default`'s side where the theme
/// states none. The bar's edge is the rule under it, so no line width is
/// added. iced has no toolbar, so it has no default padding of its own;
/// `default` is the caller's.
#[must_use]
pub fn toolbar_padding(r: &ResolvedTheme, default: iced_core::Padding) -> iced_core::Padding {
    padding_with(&r.toolbar.bar(WidgetState::NONE), 0.0, default)
}

/// The padding inside a button's border (`button.body(NONE)`), as an iced
/// [`Padding`](iced_core::Padding): each stated side plus the body's stroke
/// width, and iced's own button padding where the theme states none,
/// `iced_widget::button::DEFAULT_PADDING` (iced_widget 0.14.2
/// `src/button.rs:462`), 5 top and bottom, 10 left and right.
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// None: a stroke per side that [`Stroke::prevailing`] does not reduce,
/// which iced's one border cannot draw, adds no width.
#[cfg(feature = "widgets")]
pub fn button_padding(r: &ResolvedTheme) -> Mapped<iced_core::Padding> {
    Ok(crate::widgets::button_kind_padding(
        r,
        crate::widgets::ButtonKind::Plain,
    ))
}

/// The padding inside a text input's border (`input.field(NONE)`), as an
/// iced [`Padding`](iced_core::Padding): each stated side plus the field's
/// stroke width, and iced's own text-input padding where the theme states
/// none, `iced_widget::text_input::DEFAULT_PADDING` (iced_widget 0.14.2
/// `src/text_input.rs:125`), 5 on every side.
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// None: a stroke per side that [`Stroke::prevailing`] does not reduce,
/// which iced's one border cannot draw, adds no width.
#[cfg(feature = "widgets")]
pub fn input_padding(r: &ResolvedTheme) -> Mapped<iced_core::Padding> {
    Ok(padding_inside(
        &r.input.field(InputQuery::from(WidgetState::NONE)),
        iced_widget::text_input::DEFAULT_PADDING,
    ))
}

/// The padding inside a text editor's border (`text_area.field(NONE)`), as
/// an iced [`Padding`](iced_core::Padding), for `TextEditor::padding`: each
/// stated side plus the field's stroke width, and iced's own text-editor
/// padding on a side the theme states none for, 5 on every side
/// (iced_widget 0.14.2 `src/text_editor.rs:152`). A platform pads its
/// multi-line field apart from its single-line one
/// (`docs/platform-facts.md` §2.29: Breeze's QTextEdit 5 where its line edit
/// is 7 / 6, GTK's text view 0 where its entry is 9 / 0).
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// None: a stroke per side that [`Stroke::prevailing`] does not reduce,
/// which iced's one border cannot draw, adds no width.
#[cfg(feature = "widgets")]
pub fn text_area_padding(r: &ResolvedTheme) -> Mapped<iced_core::Padding> {
    Ok(padding_inside(
        &r.text_area.field(InputQuery::from(WidgetState::NONE)),
        iced_core::Padding::new(crate::TEXT_EDITOR_PADDING),
    ))
}

/// The padding inside a drop-down's border (`combo_box.field(NONE)`), as an
/// iced [`Padding`](iced_core::Padding), for `PickList::padding`: each
/// stated side plus the field's stroke width, and iced's own pick-list
/// padding where the theme states none, the button's
/// `iced_widget::button::DEFAULT_PADDING` (iced_widget 0.14.2
/// `src/pick_list.rs:204`). The arrow is drawn right-aligned at the right
/// padding's inner edge (`src/pick_list.rs:636-660`), and the platform
/// centres it in its arrow column (`docs/platform-facts.md` §2.24: Breeze's
/// 10px arrow centred in the 20px `MenuButton_IndicatorWidth` column), so
/// the right side is widened by half the column the chevron
/// (`combo_box.chevron(NONE).size`) leaves in
/// `combo_box.arrow_area_width`, where the theme states the column, the
/// right side and the chevron's size; the column then lies
/// `combo_box.arrow_inset` from the field's trailing edge where stated
/// (kde-breeze's 1, K250: the arrow's centre 12 from the edge), in place of
/// the side's own padding and line.
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// None: a stroke per side that [`Stroke::prevailing`] does not reduce,
/// which iced's one border cannot draw, adds no width.
#[cfg(feature = "widgets")]
pub fn combo_box_padding(r: &ResolvedTheme) -> Mapped<iced_core::Padding> {
    combo_box_padding_with(r, chevron_size(r))
}

/// [`combo_box_padding`] with the chevron `chevron` wide, or none where
/// `None`.
#[cfg(feature = "widgets")]
fn combo_box_padding_with(r: &ResolvedTheme, chevron: Option<f32>) -> Mapped<iced_core::Padding> {
    let c = &r.combo_box;
    let field = c.field(WidgetState::NONE);
    let pad = padding_inside(&field, iced_widget::button::DEFAULT_PADDING);
    Ok(
        match (
            field.stated.contains(PartStated::PADDING_RIGHT),
            c.arrow_area_width,
            chevron,
        ) {
            (true, Some(column), Some(chevron)) => pad.right(
                c.arrow_inset
                    .filter(|inset| inset.is_finite() && *inset >= 0.0)
                    .unwrap_or(pad.right)
                    + crate::arrow_column_margin(column, chevron),
            ),
            _ => pad,
        },
    )
}

/// The smallest content box a themed button has: its least size on each
/// axis (`button.body(NONE).min_size`) less its padding
/// ([`button_padding`]), no less than 0. `None` on an axis the theme states
/// no minimum for (issue #4's `Z1`: a minimum width and no minimum height),
/// where [`crate::at_least_axes`], which takes it round the button's label, puts
/// no floor. The width is for a button that shows text; one that shows an
/// icon alone has the height alone.
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// None: a stroke per side that [`Stroke::prevailing`] does not reduce,
/// which iced's one border cannot draw, adds no width.
#[cfg(feature = "widgets")]
pub fn button_content_min_size(r: &ResolvedTheme) -> Mapped<[Option<f32>; 2]> {
    Ok(crate::widgets::button_kind_content_min_size(
        r,
        crate::widgets::ButtonKind::Plain,
    ))
}

// The crate root's widgets, widget parts and fonts, each read at its home
// ---------------------------------------------------------------------------

/// The line height for a single-line control's text that makes the control
/// at least `min_height` tall inside `padding`: the theme's own line box,
/// `typography.line_height_multiplier` times `text_size`, where that
/// reaches the minimum already, and otherwise the height the minimum leaves
/// inside the padding.
///
/// For `TextInput::line_height`, `PickList::text_line_height` and a button
/// label's `Text::line_height`: iced lays each out one text line plus its
/// padding tall (`text_input.rs:309`, `pick_list.rs:421-432`,
/// `button.rs:242-254`) with no minimum-height setter, and centres the text
/// in its line box (`alignment::Vertical::Center`, `text_input.rs:321`,
/// `pick_list.rs:382`), so a taller line box is the control's minimum
/// height. Pass the text size the control is drawn at (scaled by the
/// text-scaling factor): at a large factor the line box grows past the
/// minimum, and the control with it.
#[must_use]
pub fn control_line_height(
    r: &ResolvedTheme,
    text_size: f32,
    min_height: f32,
    padding: iced_core::Padding,
) -> iced_core::text::LineHeight {
    crate::line_height_from(
        r.typography.line_height_multiplier,
        text_size,
        min_height,
        padding,
    )
}

/// The line height of a single-line control whose text is `text`, one of
/// the theme's text styles, at least `min_height` tall inside `padding`:
/// the line `text` states, which no multiplier changes (the theme states
/// the platform's whole-pixel text line, S §3.1), else its size by
/// `typography.line_height_multiplier`, as [`control_line_height`]; in
/// either case raised to what the minimum leaves inside the padding.
#[must_use]
pub fn text_line_height(
    r: &ResolvedTheme,
    text: &TextStyle,
    min_height: f32,
    padding: iced_core::Padding,
) -> iced_core::text::LineHeight {
    let own =
        crate::stated_line(text).unwrap_or(text.size_px * r.typography.line_height_multiplier);
    crate::line_at_least(own, min_height, padding)
}

/// [`crate::SwitchLook`] of the 0.8.0 model: the track's least size
/// (`switch.track(NONE).min_size`), the thumb's diameter on
/// (`switch.thumb(CHECKED).min_size[0]`) and off
/// (`switch.thumb(NONE).min_size[0]`).
#[cfg(feature = "widgets")]
pub(crate) fn switch_look(r: &ResolvedTheme) -> crate::SwitchLook {
    let s = &r.switch;
    switch_look_of(
        s.track(WidgetState::NONE).min_size,
        s.thumb(WidgetState::CHECKED).min_size,
        s.thumb(WidgetState::NONE).min_size,
    )
}

/// [`switch_look`] of the least sizes of the track, the checked thumb and
/// the unchecked one, each iced's own toggler's where unstated (spec §10,
/// rule 0): the track as iced lays out a toggler with no label, the
/// track's height where stated and `Toggler::DEFAULT_SIZE` where not
/// (iced_widget 0.14.2 `src/toggler.rs:111`, `:272-287`), and a thumb as
/// iced's own draws it in that track, inset on each side by its default
/// style's `padding_ratio` of the track's height, rounded (`:444-455`).
#[cfg(feature = "widgets")]
fn switch_look_of(
    [track_width, track_height]: [Option<f32>; 2],
    [thumb_on, _]: [Option<f32>; 2],
    [thumb_off, _]: [Option<f32>; 2],
) -> crate::SwitchLook {
    use crate::undrawn::Undrawn;
    use iced_core::Widget;
    use iced_widget::toggler;

    type IcedToggler = iced_widget::Toggler<'static, (), iced_core::Theme, Undrawn>;
    let mut iced = IcedToggler::new(false);
    if let Some(height) = track_height {
        iced = iced.size(height);
    }
    let mut tree =
        iced_core::widget::Tree::new(&iced as &dyn Widget<(), iced_core::Theme, Undrawn>);
    let limits = iced_core::layout::Limits::new(iced_core::Size::ZERO, iced_core::Size::INFINITE);
    let track = iced.layout(&mut tree, &Undrawn, &limits).size();
    let height = track_height.unwrap_or(track.height);
    // iced's default style states its ratio alike in every theme and status
    // (`src/toggler.rs:611`); the light theme stands for them all.
    let status = toggler::Status::Active { is_toggled: false };
    let ratio = toggler::default(&iced_core::Theme::Light, status).padding_ratio;
    let iced_thumb = height - 2.0 * (ratio * height).round();
    crate::SwitchLook {
        track_width: track_width.unwrap_or(track.width),
        track_height: height,
        thumb_diameter: thumb_on.unwrap_or(iced_thumb),
        unchecked_thumb_diameter: thumb_off.unwrap_or(iced_thumb),
    }
}

/// A switch at the platform's size: a track `switch.track(NONE).min_size`
/// wide and tall, holding a thumb `switch.thumb(CHECKED).min_size[0]`
/// across (`switch.thumb(NONE).min_size[0]` while not `is_toggled`), at the
/// right end while `is_toggled`, `switch.thumb_inset` from the end, else half
/// the difference of the two heights; a thumb taller than the track overhangs
/// it above and below and, where no inset is stated, sits flush with its
/// ends, and the switch is the thumb's height.
/// `on_toggle` is the message a press sends; `None` is a disabled switch,
/// faded over the window (`colors.window.background`).
///
/// iced's `Toggler` lays its track out as twice its height
/// (`iced_widget` 0.14.2 `src/toggler.rs:287`) and has no width setter, so
/// every platform whose track is not twice its height -- material-3's 52 by 32,
/// adwaita's 46 by 26 -- would get a wider track than it states, and its thumb
/// cannot overhang the track, as kde-breeze's does. This switch is a widget
/// of its own, as the toggler is, the size of its track and of a thumb that
/// overhangs it, all of which is hovered and pressed; a press toggles it, as
/// the toggler's does (`toggler.rs:333-343`). It is coloured by
/// [`styles::toggler`] for its status: `Hovered` under the pointer,
/// `Disabled` without `on_toggle`, `Active` otherwise; held under the
/// pointer, its track is drawn as `switch.track(PRESSED)` states it, or
/// `PRESSED` with `CHECKED` while it is on, where the theme states that. An
/// enabled thumb is filled as `switch.thumb` states it for every state that
/// holds (`HOVER` under the pointer, `PRESSED` while it is held, `CHECKED`
/// while it is on), in its fill at rest where the theme states none for
/// them, where iced's own toggler halves the alpha of a hovered one that is
/// on. The track takes its `border_radius`; the thumb
/// is round, as gpui's and egui's switches draw it, where iced's toggler
/// gives it the track's radius (`toggler.rs:435`, `:461`), and
/// qqc2-desktop-style's 18 handle on its 12 track is `Math.floor(width / 2)`
/// (docs/platform-facts.md §2.21).
///
/// It takes the keyboard focus: `focus_next` and `focus_previous` reach it,
/// a left press on it gives it the focus and a press elsewhere takes it
/// away, Space and Select toggle it at the key's release while it holds the
/// focus, its track drawn pressed while the key holds it, without `HOVER`
/// where the pointer is away, Escape or the focus leaving letting it go
/// untoggled, Enter left to the dialog, and it draws the focus ring round the track
/// (`switch.container`'s own where stated, in that ring's own curves, else
/// `switch.track`'s, else `focus_ring`), which shows for
/// a focus that followed a click only where the ring is not keyboard-only.
/// A disabled switch is no Tab stop and holds no focus.
///
/// Where the theme says that a switch tells on and off without colour
/// (`switch.show_state_glyphs`), it draws `switch.on_mark` and
/// `switch.off_mark` on the track, under the thumb, each at its stated
/// distance from the track's end and only in the states it has a fill or a
/// line in; they stay where they are while the thumb slides and change their
/// colour at once.
///
/// Where the theme states `button.interaction` `GtkButton` (gnome-rows.md
/// GN-89.25, GN-89.26) a press gives it no focus and it changes at the
/// release over it, drawn pressed meanwhile; dragged to its other half or
/// past its end, the half it is let go on says whether it is on, the thumb
/// staying where it is until then; Space and Return toggle it at the key's
/// press. Under `WinUiButton` a press gives it the focus and it changes at
/// the release over it, its thumb not dragged, and Space alone toggles it at
/// its release; under `NsButton` a press toggles it and gives no focus, with
/// the keys first named, as no source gives macOS'. Under `button.takes_tab`
/// `false` Tab passes it by. Where the theme states no `button.interaction` it takes no focus
/// and no key, as iced's toggler.
///
/// Toggled, its thumb slides to the other end as `switch.thumb`'s
/// `transition` states, back from where it stands when toggled again on the
/// way. Where the theme states `switch.slide_fill` `BreezeTrack`, the track
/// holds while it slides the unchecked fill, over it the
/// checked one from the off end to the thumb's far edge, and the line of the
/// state it goes to; elsewhere the track's fill and line go to their new look
/// in every state by `switch.track`'s `transition`, and the thumb's fill by
/// `switch.thumb`'s. Nothing else fades. A
/// change is at once where its
/// transition is unstated, the part states its `fades` (its transition is
/// then not read) or the theme is resolved for less motion. From right to
/// left off is the right end.
///
/// The switch has no label: [`switch_with_label`] takes one.
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no window background, no value the
/// switch needs, or a focus ring in a form iced cannot draw.
#[cfg(feature = "widgets")]
pub fn switch<'a, Message, Renderer>(
    r: &ResolvedTheme,
    is_toggled: bool,
    on_toggle: Option<Message>,
) -> Mapped<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let window = stated(r.colors.window.background, "colors.window.background")?;
    switch_over(r, is_toggled, on_toggle, to_color(window))
}

/// [`switch`] drawn on `backdrop` rather than on the window: a disabled
/// switch is faded as one widget over `backdrop` ([`styles::toggler_over`]),
/// where [`switch`] fades it over `colors.window.background`.
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no value the switch needs.
#[cfg(feature = "widgets")]
pub fn switch_over<'a, Message, Renderer>(
    r: &ResolvedTheme,
    is_toggled: bool,
    on_toggle: Option<Message>,
    backdrop: IcedColor,
) -> Mapped<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let ringed = if switch_rings_whole(r) {
        crate::Ringed::Control
    } else {
        crate::Ringed::Track
    };
    switch_ringed(r, is_toggled, on_toggle, backdrop, ringed)
}

/// [`switch`] with its label: `lay` is handed the switch and lays the label
/// beside it, as `switch.label_side`, `switch.label_gap` and
/// `switch.label_gap_stretches` say where the theme states them. Where
/// `switch.container` states a focus ring, it lies round all that `lay`
/// gives back, and none round the track; elsewhere the switch draws its own.
/// The label takes no press.
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// As [`switch`].
#[cfg(feature = "widgets")]
pub fn switch_with_label<'a, Message, Renderer>(
    r: &ResolvedTheme,
    is_toggled: bool,
    on_toggle: Option<Message>,
    lay: impl FnOnce(
        iced_core::Element<'a, Message, iced_core::Theme, Renderer>,
    ) -> iced_core::Element<'a, Message, iced_core::Theme, Renderer>,
) -> Mapped<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let window = to_color(stated(
        r.colors.window.background,
        "colors.window.background",
    )?);
    let (ringed, (ring, by_key)) = if switch_rings_whole(r) {
        (crate::Ringed::WithLabel, switch_rings(r)?)
    } else {
        (crate::Ringed::Track, (None, None))
    };
    let switch = switch_ringed(r, is_toggled, on_toggle, window, ringed)?;
    Ok(focus_rings_with(ring, by_key, lay(switch)))
}

/// [`switch_over`] with its focus ring round `ringed`.
#[cfg(feature = "widgets")]
fn switch_ringed<'a, Message, Renderer>(
    r: &ResolvedTheme,
    is_toggled: bool,
    on_toggle: Option<Message>,
    backdrop: IcedColor,
    ringed: crate::Ringed,
) -> Mapped<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let look = switch_look(r);
    Ok(crate::switch_from(
        (look, switch_slide(r)),
        crate::SwitchStyles {
            own: Box::new(styles::toggler_with(r, backdrop, WidgetState::NONE)?),
            focused: Box::new(styles::toggler_with(
                r,
                backdrop,
                WidgetState::FOCUS_VISIBLE,
            )?),
            pointed: Box::new(styles::toggler_with(r, backdrop, WidgetState::HOVER)?),
            pressed: Box::new(styles::toggler_pressed_over(
                r,
                backdrop,
                WidgetState::FOCUS_VISIBLE,
            )?),
            pointer_pressed: Box::new(styles::toggler_pressed_over(
                r,
                backdrop,
                WidgetState::HOVER,
            )?),
            thumb: crate::switch_thumb::ThumbShadows::of(r, look.thumb_diameter)?,
            marks: crate::switch_mark::Marks::of(r, backdrop)?,
        },
        is_toggled,
        on_toggle,
        (switch_rings(r)?, ringed),
    ))
}

/// How a switch's thumb slides: by `switch.thumb`'s `transition` in the
/// state it goes to ([`crate::fade::Motion::of_part`]), off at the leading
/// end of the context's direction.
#[cfg(feature = "widgets")]
pub(crate) fn switch_slide(r: &ResolvedTheme) -> crate::SwitchSlide {
    let motion = |state: WidgetState| {
        let thumb = r.switch.thumb(state);
        crate::fade::Motion::of_part(r, &thumb, crate::switch_track::THUMB_HOMES)
    };
    let each = |state: WidgetState| [motion(state), motion(state | WidgetState::CHECKED)];
    crate::SwitchSlide {
        motions: [
            each(WidgetState::NONE),
            each(WidgetState::HOVER),
            each(WidgetState::DISABLED),
        ],
        track: crate::switch_track::FaceMotions::of_track(r),
        thumb: crate::switch_track::FaceMotions::of_thumb(r),
        rtl: r.context.direction == native_theme::Direction::Rtl,
        inset: r.switch.thumb_inset,
        breeze_fill: matches!(
            r.switch.slide_fill,
            Some(native_theme::SlideFill::BreezeTrack)
        ),
        answers: crate::widgets::ButtonAnswers::of(r),
    }
}

/// Whether a switch's focus ring lies round the whole control, its label
/// too: where `switch.container` states a focus.
#[cfg(feature = "widgets")]
fn switch_rings_whole(r: &ResolvedTheme) -> bool {
    let focused = WidgetState::FOCUSED;
    [focused, focused | WidgetState::FOCUS_VISIBLE]
        .into_iter()
        .any(|state| {
            let stated = r.switch.container(state).stated;
            stated.contains(PartStated::FOCUS)
        })
}

/// The focus ring of a switch at `FOCUSED` and at `FOCUS_VISIBLE`. Round
/// the whole control ([`switch_rings_whole`]) the container's own, its
/// curves `switch.container`'s corners; else round the track its own where
/// `switch.track` states one, else the global ring ([`part_ring_look`]), its
/// curves the track's corners.
///
/// # Errors
///
/// As [`part_ring_look`], and where the container states a value the
/// painter cannot draw.
#[cfg(feature = "widgets")]
pub(crate) fn switch_rings(r: &ResolvedTheme) -> Mapped<crate::SwitchRings> {
    let whole = switch_rings_whole(r);
    let ring = |flags: WidgetState| {
        if !whole {
            return part_ring_look(r, &r.switch.track(flags), RingHomes::SWITCH, 0.0);
        }
        let part = r.switch.container(flags);
        if !part.stated.contains(PartStated::FOCUS) {
            return Ok(None);
        }
        let radius = crate::paint::Look::of(&part, "switch.container", None)?.radius();
        part_ring_look(r, &part, RingHomes::SWITCH_CONTAINER, radius)
    };
    Ok((
        ring(WidgetState::FOCUSED)?,
        ring(WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE)?,
    ))
}

/// [`crate::RadioLook`] of the 0.8.0 model: the circle's width
/// (`radio.indicator(NONE).min_size[0]`, iced's own where the theme states
/// none: spec §10 rule 0; the table of homes already writes 0.7.2's
/// check-box fallback into the radio's home on the presets), the gap to the label
/// (`radio.label_gap`), and, where the theme states the dot's size
/// (`radio.dot(NONE).min_size[0]`), the dot in its checked fill
/// (`radio.dot(CHECKED).fill`).
#[cfg(feature = "widgets")]
pub(crate) fn radio_look(r: &ResolvedTheme) -> Mapped<crate::RadioLook> {
    radio_look_of(r, &r.radio.indicator(WidgetState::NONE))
}

/// [`radio_look`] of the resting circle `indicator`.
#[cfg(feature = "widgets")]
fn radio_look_of(
    r: &ResolvedTheme,
    indicator: &native_theme::PartStyle,
) -> Mapped<crate::RadioLook> {
    let w = &r.radio;
    let [own, _] = indicator.min_size;
    let [dot, _] = w.dot(WidgetState::NONE).min_size;
    let dot = match dot {
        Some(d) => Some((
            d,
            fill(&w.dot(WidgetState::CHECKED), "radio.dot(CHECKED).fill")?,
        )),
        None => None,
    };
    Ok(crate::RadioLook {
        width: own,
        label_gap: w.label_gap,
        dot,
    })
}

/// A radio button at the platform's size, with the platform's dot: `radio`
/// sized `radio.indicator(NONE).min_size[0]` across where the theme states
/// it (iced's own, `Radio::DEFAULT_SIZE`, where it does not), set
/// `radio.label_gap` from its label, styled by [`styles::radio`], and, where
/// the theme states the dot's size (`radio.dot(NONE).min_size[0]`), selected
/// with a dot that many pixels across in `radio.dot(CHECKED).fill`, centred
/// in the circle. `is_selected` is the selection `radio` was built with
/// (`Some(value) == selected`), which iced keeps private.
///
/// iced draws its dot at half the circle (`iced_widget` 0.14.2
/// `src/radio.rs:409-433`) and `radio::Style` has no size for it, so where a
/// dot size is stated this paints the radio with a transparent `dot_color`
/// and lays the dot over it in a `Stack`, whose first layer sizes it
/// (`stack.rs:180-187`) and whose upper layers take no input
/// (`stack.rs:249-275`): layout, input, hover and label stay the radio's.
/// Where the theme states no dot size the dot is iced's own.
///
/// Set the label's `text_size` and `font` on `radio` before passing it.
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no value the radio needs.
#[cfg(feature = "widgets")]
pub fn radio<'a, Message, Renderer>(
    r: &ResolvedTheme,
    radio: iced_widget::Radio<'a, Message, iced_core::Theme, Renderer>,
    is_selected: bool,
) -> Mapped<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: iced_core::text::Renderer + 'a,
{
    Ok(crate::radio_from(
        radio_look(r)?,
        styles::radio(r)?,
        radio,
        is_selected,
    ))
}

/// The drop-down arrow's size (`combo_box.chevron(NONE).size`), `None`
/// where the theme states none.
#[cfg(feature = "widgets")]
pub(crate) fn chevron_size(r: &ResolvedTheme) -> Option<f32> {
    let chevron = r.combo_box.chevron(WidgetState::NONE);
    chevron
        .stated
        .contains(IconStated::SIZE)
        .then_some(chevron.size)
}

/// The drop-down arrow the platforms draw, for `pick_list(..).handle(..)`: an
/// open chevron (`docs/platform-facts.md` §2.24, `arrow_icon_size`: Breeze's
/// `renderArrow`, GNOME's `pan-down-symbolic`, WinUI's `ChevronDown`), set at
/// the drop-down arrow's size (`combo_box.chevron(NONE).size`), at the size
/// iced gives its own handle where the theme states none.
///
/// iced's own `Handle::Arrow` is a filled triangle, the renderer's
/// `ARROW_DOWN_ICON` (`iced_widget` 0.14.2 `src/pick_list.rs:600-606`; U+E800
/// in iced's `Iced-Icons` font, `iced_wgpu` 0.14.0 `src/lib.rs:724`). This is
/// the same font's `SCROLL_DOWN_ICON` (U+E803, `:727`), the renderer's own
/// downward chevron, at the size and line height `Handle::Arrow` takes, so no
/// glyph of another icon set is drawn.
///
/// Name the renderer: the handle's font type is the renderer's, which the
/// call cannot infer.
///
/// Requires the `widgets` feature (on by default).
#[cfg(feature = "widgets")]
#[must_use]
pub fn pick_list_handle<Renderer>(
    r: &ResolvedTheme,
) -> iced_widget::pick_list::Handle<Renderer::Font>
where
    Renderer: iced_core::text::Renderer,
{
    crate::handle_at::<Renderer>(chevron_size(r))
}

/// The line's look in the 0.8.0 model: the selected tab's
/// indicator (`tab.indicator(SELECTED)`: its fill, its least height as the
/// line's thickness) along `tab.indicator_side`, rounded on top by its own
/// corners where it runs along the top, square where the theme states none
/// (`native_theme`'s `TabWidget`: not the tab's); `None`
/// where the theme leaves the fill, the thickness or the side unstated, or
/// states a thickness that is not a positive, finite length. Each part is
/// asked with `DISABLED` too where not `enabled`.
#[cfg(feature = "widgets")]
pub(crate) fn tab_indicator_look(
    r: &ResolvedTheme,
    enabled: bool,
) -> Mapped<Option<crate::tab_indicator::IndicatorLook>> {
    if enabled {
        tab_indicator_look_in(r, WidgetState::SELECTED)
    } else {
        tab_indicator_look_in(r, WidgetState::SELECTED | WidgetState::DISABLED)
    }
}

/// [`tab_indicator_look`] of a tab in `state`: `tab.indicator(state)`'s
/// line, a tab in any state whose indicator states a fill getting it
/// (`native_theme::TabWidget::indicator`; adwaita's hovered and pressed
/// unselected tab, GN-78).
#[cfg(feature = "widgets")]
pub(crate) fn tab_indicator_look_in(
    r: &ResolvedTheme,
    state: WidgetState,
) -> Mapped<Option<crate::tab_indicator::IndicatorLook>> {
    use crate::tab_indicator::{IndicatorLook, top_corners};
    use iced_core::alignment::Vertical;
    use native_theme::TabIndicatorSide;

    let t = &r.tab;
    let (fill_home, corner_home) = if state == WidgetState::SELECTED {
        (
            "tab.indicator(SELECTED).fill",
            "tab.indicator(SELECTED).corners",
        )
    } else if state == WidgetState::SELECTED | WidgetState::DISABLED {
        (
            "tab.indicator(SELECTED|DISABLED).fill",
            "tab.indicator(SELECTED|DISABLED).corners",
        )
    } else {
        ("tab.indicator(..).fill", "tab.indicator(..).corners")
    };
    let indicator = t.indicator(state);
    let [_, width] = indicator.min_size;
    let (Some(width), Some(side)) = (width, t.indicator_side) else {
        return Ok(None);
    };
    if !indicator.stated.contains(PartStated::FILL) || !width.is_finite() || width <= 0.0 {
        return Ok(None);
    }
    let color = fill(&indicator, fill_home)?;
    let (align, radius) = match side {
        TabIndicatorSide::Top => {
            let radius = if indicator.stated.contains(PartStated::CORNERS) {
                top_corners(borders::part_radii(&indicator, corner_home)?)
            } else {
                iced_core::border::Radius::default()
            };
            (Vertical::Top, radius)
        }
        TabIndicatorSide::Bottom => (Vertical::Bottom, iced_core::border::Radius::default()),
    };
    Ok(Some(IndicatorLook {
        color,
        width,
        align,
        radius,
    }))
}

/// `tab` marked as the active tab where `active`: [`tab_indicator_line`]
/// laid over it, across its outer edge, in a stack whose size is the tab's
/// (`iced_widget` 0.14.2 `src/stack.rs:14-16`). `tab` as it is where not
/// `active`, or where the theme states no indicator (Windows and macOS mark
/// the active tab by its fill and border alone, docs/platform-facts.md
/// §2.11).
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// [`Unmapped`] where the theme states the indicator in a form iced cannot
/// take.
#[cfg(feature = "widgets")]
pub fn tab_indicator<'a, Message, Renderer>(
    r: &ResolvedTheme,
    tab: impl Into<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>,
    active: bool,
) -> Mapped<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Ok(crate::tab_indicator::tab_indicator_with(
        tab_indicator_look(r, true)?,
        tab,
        active,
    ))
}

/// The line that marks the active tab, alone: a strip as thick as the
/// selected tab's indicator is tall (`tab.indicator(SELECTED).min_size[1]`)
/// in its fill (`tab.indicator(SELECTED).fill`), as wide as the space it is
/// given, along the top or the bottom of that space as `tab.indicator_side`
/// says -- along the top, the tab's rounded outline cut off at the line's
/// thickness, the corners its own (`tab.indicator(SELECTED).corners`;
/// kde-breeze the selected tab's two upper ones, kde-more.md K249), square
/// where the theme states none (docs/platform-facts.md §2.11). `None` where the theme leaves the fill,
/// the thickness or the side unstated, or states a thickness that is not a
/// positive, finite length. Lay it over a tab as [`tab_indicator`] does, or
/// over the active tab's place in a tab bar that takes no per-tab content.
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// [`Unmapped`] where the theme states the indicator in a form iced cannot
/// take.
#[cfg(feature = "widgets")]
pub fn tab_indicator_line<'a, Message, Renderer>(
    r: &ResolvedTheme,
) -> Mapped<Option<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Ok(tab_indicator_look(r, true)?.map(crate::tab_indicator::indicator_line))
}

/// The flares [`tab_flares`] draws: the outward radius
/// (`tab.active_outward_corner_radius`), the selected tab's fill and
/// outline (`tab.tab(SELECTED)`); `None` where the theme states no positive,
/// finite radius, whatever it states for the tab. An outline with no bottom
/// side has no edge for the strip to cover. Each part is asked with
/// `DISABLED` too where not `enabled`.
#[cfg(feature = "widgets")]
pub(crate) fn tab_flares_look(
    r: &ResolvedTheme,
    enabled: bool,
) -> Mapped<Option<crate::tab_flares::FlareLook>> {
    let t = &r.tab;
    let (state, fill_home, stroke_home) = if enabled {
        (
            WidgetState::SELECTED,
            "tab.tab(SELECTED).fill",
            "tab.tab(SELECTED).stroke",
        )
    } else {
        (
            WidgetState::SELECTED | WidgetState::DISABLED,
            "tab.tab(SELECTED|DISABLED).fill",
            "tab.tab(SELECTED|DISABLED).stroke",
        )
    };
    let Some(radius) = t
        .active_outward_corner_radius
        .filter(|radius| radius.is_finite() && *radius > 0.0)
    else {
        return Ok(None);
    };
    let tab = t.tab(state);
    let selected = fill(&tab, fill_home)?;
    if !tab.stated.contains(PartStated::STROKE) {
        return Err(Unmapped(stroke_home));
    }
    let open_foot = open_at_the_foot(&tab.stroke);
    let (width, outline) = match (open_foot, border_stroke(&tab.stroke)) {
        (Some((width, color)), _) | (None, Stroke::Uniform { width, color, .. }) => {
            (width, to_color(color))
        }
        _ => (0.0, IcedColor::TRANSPARENT),
    };
    let bottom_line = tab_indicator_look(r, enabled)?
        .is_some_and(|look| look.align == iced_core::alignment::Vertical::Bottom);
    Ok(crate::tab_flares::flares_look_from(
        Some(radius),
        width,
        selected,
        outline,
        bottom_line || open_foot.is_some(),
    ))
}

/// The width and colour of the left and right sides of an outline with no
/// bottom side, as windows-11 states its selected tab's: the two sides the
/// flares continue. `None` for any other stroke.
#[cfg(feature = "widgets")]
fn open_at_the_foot(stroke: &Stroke) -> Option<(f32, native_theme::Color)> {
    let Stroke::Complex(sides) = stroke else {
        return None;
    };
    match &sides.left.paint {
        Paint::Solid(color) if sides.left == sides.right && sides.bottom.width == 0.0 => {
            Some((sides.left.width, *color))
        }
        _ => None,
    }
}

/// `tabs`, a row of tabs, with the selected tab's outward bottom corners
/// drawn over it, as WinUI 3's `TabView` draws its selected tab, where the
/// theme states `tab.active_outward_corner_radius` (docs/platform-facts.md
/// §2.11, `active_outward_corner_radius`); `tabs` as it is where the theme
/// states none, or one that is not a positive, finite length.
///
/// `selected` is the layout path from `tabs` to the selected tab, a child
/// index at each level: `&[i]` for the `i`-th tab of a `row` of tabs or of
/// an `iced_aw` `TabBar`, `&[0, i]` for an `iced_aw` `Tabs` with its bar on
/// top, whose layout is the bar and then the content (iced_aw 0.14.1
/// `src/widget/tabs.rs:386-394`); an empty path names `tabs` itself. A path
/// that names no node draws nothing more. The wrapper hands `tabs` its tree,
/// its layout and every event as they are, so wrapping keeps its state and
/// its place. Inside a scrollable, wrap its row, not the scrollable: the
/// wrapper draws in the place it is laid out in, so over a scrollable it
/// would reach the tabs' unscrolled layout and draw outside the scrollable's
/// translation and clip.
///
/// With `r` the radius and `w` the width of the selected tab's stroke
/// (`tab.tab(SELECTED).stroke`, 0 where stated as none), after `tabs` it
/// draws:
/// - a strip in the selected tab's fill (`tab.tab(SELECTED).fill`) over its
///   bottom edge between its side edges, `w` tall, since iced's `Border`
///   takes one width for all four sides: the tab's outline has no bottom
///   edge (none where a bottom-side indicator, [`tab_indicator_line`],
///   covers that edge already);
/// - at each of its feet a flare, in an `r` by `r` square at its bottom set
///   `w` in from its outer edge: the square less the quarter disc of radius
///   `r` about its upper outer corner, in the selected tab's fill, and,
///   where `w` is positive, the outline continued down the curve on the
///   disc's side to the bar's bottom edge, `w` wide, in the stroke's colour.
///
/// They are drawn after every tab of the row, over a hovered neighbour too.
/// Each flare reaches `r - w` past the tab, so give the row room of `r` at
/// both ends, inside its clip, or the end tabs' flares are cut: a `row`'s
/// own padding, or a container's padding outside the wrapper for an
/// `iced_aw` bar, which takes none around itself. iced's layers do not nest
/// their clips, so each flare is clipped to its square cut by the viewport
/// the wrapper is drawn in (a scrollable's visible area): a scrolled-away
/// tab's flares go with it. iced clips to whole physical pixels, rounding
/// each edge of a clip to the nearest (iced_wgpu 0.14.0 `src/lib.rs:479`,
/// iced_core 0.14.0 `src/rectangle.rs:249-266`, `src/point.rs:133-138`), so
/// at a fractional scale at most half a physical pixel of the fill can show
/// beside a square; and the flares are not snapped to the pixel grid while
/// the tab is (iced_core 0.14.0 `src/renderer.rs:89-100`, the `crisp`
/// feature), so there the curve can lie up to half a physical pixel off the
/// side edge it continues.
///
/// It is the counterpart of [`tab_indicator_line`]: iced draws nothing
/// outside a widget's bounds but in a widget of its own, and the flares lie
/// outside the selected tab's. An application drawing its own tab bar wraps
/// it in this, as it lays the indicator line. Under `iced_aw` the selected
/// tab under the pointer arrives as `Hovered`, which `styles::aw::tab_bar`
/// draws as an unselected tab, in `tab.tab(NONE)`'s stroke (none where the
/// theme states none, `iced_aw`'s own where it leaves it unstated) with
/// square corners, as iced_aw does not say it is the selected one; its
/// flares, their outline and the strip stay.
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no fill or outline of the selected
/// tab the flares need.
#[cfg(feature = "widgets")]
pub fn tab_flares<'a, Message, Renderer>(
    r: &ResolvedTheme,
    tabs: impl Into<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>,
    selected: &[usize],
) -> Mapped<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let look = tab_flares_look(r, true)?.map(crate::tab_flares::OverTab::Flares);
    Ok(crate::tabs_under(look, tabs, selected))
}

/// What [`tab_selected_line`] draws; `None` where the theme states nothing
/// for it.
#[cfg(feature = "widgets")]
pub(crate) fn tab_selected_line_look(
    r: &ResolvedTheme,
) -> Mapped<Option<crate::tab_flares::LineLook>> {
    let tab = r.tab.tab(WidgetState::SELECTED);
    let sided = tab.stated.contains(PartStated::STROKE)
        && matches!(tab.stroke, Stroke::Complex(_))
        && matches!(border_stroke(&tab.stroke), Stroke::None);
    let outline = if sided {
        let mut line_alone = tab;
        line_alone.fill = Paint::None;
        line_alone.shadows = None;
        Some(crate::paint::Look::of(
            &line_alone,
            "tab.tab(SELECTED).stroke",
            None,
        )?)
    } else {
        None
    };
    let indicator = tab_indicator_look(r, true)?;
    Ok((outline.is_some() || indicator.is_some())
        .then_some(crate::tab_flares::LineLook { outline, indicator }))
}

/// `tabs`, a row of tabs another widget draws by a style function, with the
/// selected tab's line drawn over it as the theme states it: the indicator
/// ([`tab_indicator_line`]'s), and the outline (`tab.tab(SELECTED).stroke`)
/// where it is on some of the tab's sides, as kde-breeze's and windows-11's
/// is, open to the page, which iced's `Border` of one width all round cannot
/// draw and `styles::aw::tab_bar` draws as none. `tabs` as it is where the
/// theme states neither: macos-tahoe's selected tab has its fill alone.
///
/// `selected` is the layout path from `tabs` to the selected tab, as
/// [`tab_flares`] takes it: `&[i]` for the `i`-th tab of an `iced_aw`
/// `TabBar`, `&[0, i]` for an `iced_aw` `Tabs` with its bar on top. Like it
/// the wrapper keeps the state and the place of `tabs`, and inside a
/// scrollable it wraps its row. Where the theme states flares too, wrap the
/// result in [`tab_flares`], which then draws them over the outline's foot.
///
/// The line stays while the pointer is on the selected tab. A row whose
/// tabs draw their line themselves ([`tab_indicator`], `widgets::TabBar`)
/// needs none of this.
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// [`Unmapped`] where the theme states the line or its corners in a form
/// iced cannot draw.
#[cfg(feature = "widgets")]
pub fn tab_selected_line<'a, Message, Renderer>(
    r: &ResolvedTheme,
    tabs: impl Into<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>,
    selected: &[usize],
) -> Mapped<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let look =
        tab_selected_line_look(r)?.map(|look| crate::tab_flares::OverTab::Line(Box::new(look)));
    Ok(crate::tabs_under(look, tabs, selected))
}

/// A focus ring's stroke (`focus_ring.stroke`, or its `inner_stroke` at
/// `home`): its width and colour, `None` where the theme states none.
///
/// A stroke per side is read as [`Stroke::prevailing`] gives it (spec §10,
/// rule 2), and one that does not reduce is drawn all round in its widest
/// painted side's width and colour, of sides equally wide the first of top,
/// right, bottom and left; a layered paint gives its fallback colour. The
/// ring is drawn as an iced `Border`, one width and one colour on every side
/// (iced_core 0.14.0 `src/border.rs:6-15`), and a ring whose sides differ
/// round rounded corners needs a path, which a quad does not draw: that the
/// sides are not drawn apart is a `[toolkit]` limit. The widest side is the
/// one taken because a focus ring is there to be seen: the ring is never
/// thinner than the widest line the theme draws for it, and shows wherever
/// the theme shows one, as a line on one edge alone.
///
/// # Errors
///
/// [`Unmapped`] at `home` where no side is painted in a colour: every side
/// with a width a gradient alone.
pub(crate) fn ring_stroke(stroke: &Stroke, home: &'static str) -> Mapped<Option<(f32, IcedColor)>> {
    let sides = match stroke.prevailing() {
        Stroke::None => return Ok(None),
        Stroke::Uniform { width, color, .. } => return Ok(Some((width, to_color(color)))),
        Stroke::Complex(sides) => sides,
    };
    let drawn = [&sides.top, &sides.right, &sides.bottom, &sides.left]
        .into_iter()
        .filter(|side| side.width > 0.0 && !matches!(side.paint, native_theme::Paint::None));
    let widest = drawn
        .clone()
        .filter_map(|side| Some((side.width, side.paint.fallback_color()?)))
        .reduce(|widest, side| if side.0 > widest.0 { side } else { widest });
    match widest {
        Some((width, color)) => Ok(Some((width, to_color(color)))),
        None if drawn.count() > 0 => Err(Unmapped(home)),
        None => Ok(None),
    }
}

/// The ring [`focus_ring`] draws round a field of corner `radius`: the
/// ring's stroke (`focus_ring.stroke`), its offset (`focus_ring.offset`),
/// another at the left and right edges (`focus_ring.offset_sides`), whether
/// it shows for keyboard focus only (`focus_ring.trigger`), how long it
/// stays without a key (`focus_ring.timeout_ms`), a second ring inside it (`focus_ring.inner_stroke`) and the corners of the
/// line the offset places, between the two (`focus_ring.corners`, the
/// field's grown by the offset where the theme states none; spec §2,
/// `FocusIndicator`), how it comes (`focus_ring.transition`) and how it goes
/// (`focus_ring.exit_transition`), each at once where unstated and under less
/// motion, and how far outside its place it then begins and ends
/// (`focus_ring.travel`); `None` where the theme states no stroke. The ring is
/// painted over the field: one inset at the field's edge (offset minus its
/// width, libadwaita's) is the band over the field's outermost width, which
/// the field styles leave to it ([`styles::text_input`]).
///
/// # Errors
///
/// [`Unmapped`] where the indicator is not a ring (`focus_ring.kind`), a
/// stroke per side is painted with gradients alone (`ring_stroke`), or the
/// corners are concentric (`borders::corner_radii`).
#[cfg(feature = "widgets")]
pub fn ring_look(r: &ResolvedTheme, radius: f32) -> Mapped<Option<RingLook>> {
    indicator_look(r, &r.focus_ring, &RingHomes::GLOBAL, radius)
}

/// The homes of a focus indicator's fields, which [`Unmapped`] names where
/// the connector cannot draw one: the global ring's (`focus_ring`), or the
/// ring a part states of its own (`PartStyle.focus`), named at the part's
/// `FOCUSED` state whether the part is read at `FOCUSED` or at
/// `FOCUS_VISIBLE`, which includes it (spec §3: a query that sets
/// `FOCUS_VISIBLE` matches the rules on `FOCUSED`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RingHomes {
    /// The indicator's `kind`.
    pub kind: &'static str,
    /// Its `stroke`, stated per side in gradients alone.
    pub stroke: &'static str,
    /// Its `inner_stroke`, stated per side in gradients alone.
    pub inner_stroke: &'static str,
    /// Its `corners`, concentric.
    pub corners: &'static str,
    /// Its `transition`, whose curve draws none
    /// ([`crate::widgets::transitions_unmapped`]).
    pub transition: &'static str,
    /// Its `exit_transition`, named as its `transition`.
    pub exit_transition: &'static str,
}

impl RingHomes {
    /// The global ring's, `focus_ring`.
    pub const GLOBAL: Self = Self {
        kind: "focus_ring.kind",
        stroke: "focus_ring.stroke",
        inner_stroke: "focus_ring.inner_stroke",
        corners: "focus_ring.corners",
        transition: "focus_ring.transition",
        exit_transition: "focus_ring.exit_transition",
    };
    /// The text field's own, `input.field`.
    pub const INPUT: Self = Self {
        kind: "input.field(FOCUSED).focus.kind",
        stroke: "input.field(FOCUSED).focus.stroke",
        inner_stroke: "input.field(FOCUSED).focus.inner_stroke",
        corners: "input.field(FOCUSED).focus.corners",
        transition: "input.field(FOCUSED).focus.transition",
        exit_transition: "input.field(FOCUSED).focus.exit_transition",
    };
    /// The multi-line field's own, `text_area.field`.
    pub const TEXT_AREA: Self = Self {
        kind: "text_area.field(FOCUSED).focus.kind",
        stroke: "text_area.field(FOCUSED).focus.stroke",
        inner_stroke: "text_area.field(FOCUSED).focus.inner_stroke",
        corners: "text_area.field(FOCUSED).focus.corners",
        transition: "text_area.field(FOCUSED).focus.transition",
        exit_transition: "text_area.field(FOCUSED).focus.exit_transition",
    };
    /// The push button's own, `button.body`.
    pub const BUTTON: Self = Self {
        kind: "button.body(FOCUSED).focus.kind",
        stroke: "button.body(FOCUSED).focus.stroke",
        inner_stroke: "button.body(FOCUSED).focus.inner_stroke",
        corners: "button.body(FOCUSED).focus.corners",
        transition: "button.body(FOCUSED).focus.transition",
        exit_transition: "button.body(FOCUSED).focus.exit_transition",
    };
    /// The toolbar button's own, `toolbar.button`.
    pub const TOOLBAR_BUTTON: Self = Self {
        kind: "toolbar.button(FOCUSED).focus.kind",
        stroke: "toolbar.button(FOCUSED).focus.stroke",
        inner_stroke: "toolbar.button(FOCUSED).focus.inner_stroke",
        corners: "toolbar.button(FOCUSED).focus.corners",
        transition: "toolbar.button(FOCUSED).focus.transition",
        exit_transition: "toolbar.button(FOCUSED).focus.exit_transition",
    };
    /// The slider handle's own, `slider.thumb`.
    pub const SLIDER_THUMB: Self = Self {
        kind: "slider.thumb(FOCUSED).focus.kind",
        stroke: "slider.thumb(FOCUSED).focus.stroke",
        inner_stroke: "slider.thumb(FOCUSED).focus.inner_stroke",
        corners: "slider.thumb(FOCUSED).focus.corners",
        transition: "slider.thumb(FOCUSED).focus.transition",
        exit_transition: "slider.thumb(FOCUSED).focus.exit_transition",
    };
    /// The check box's own, `checkbox.indicator`.
    pub const CHECKBOX: Self = Self {
        kind: "checkbox.indicator(FOCUSED).focus.kind",
        stroke: "checkbox.indicator(FOCUSED).focus.stroke",
        inner_stroke: "checkbox.indicator(FOCUSED).focus.inner_stroke",
        corners: "checkbox.indicator(FOCUSED).focus.corners",
        transition: "checkbox.indicator(FOCUSED).focus.transition",
        exit_transition: "checkbox.indicator(FOCUSED).focus.exit_transition",
    };
    /// The radio button's own, `radio.indicator`.
    pub const RADIO: Self = Self {
        kind: "radio.indicator(FOCUSED).focus.kind",
        stroke: "radio.indicator(FOCUSED).focus.stroke",
        inner_stroke: "radio.indicator(FOCUSED).focus.inner_stroke",
        corners: "radio.indicator(FOCUSED).focus.corners",
        transition: "radio.indicator(FOCUSED).focus.transition",
        exit_transition: "radio.indicator(FOCUSED).focus.exit_transition",
    };
    /// The whole check box's, its label's line or the ring round it:
    /// `checkbox.container`.
    pub const CHECKBOX_CONTAINER: Self = Self {
        kind: "checkbox.container(FOCUSED).focus.kind",
        stroke: "checkbox.container(FOCUSED).focus.stroke",
        inner_stroke: "checkbox.container(FOCUSED).focus.inner_stroke",
        corners: "checkbox.container(FOCUSED).focus.corners",
        transition: "checkbox.container(FOCUSED).focus.transition",
        exit_transition: "checkbox.container(FOCUSED).focus.exit_transition",
    };
    /// The whole radio button's, its label's line or the ring round it:
    /// `radio.container`.
    pub const RADIO_CONTAINER: Self = Self {
        kind: "radio.container(FOCUSED).focus.kind",
        stroke: "radio.container(FOCUSED).focus.stroke",
        inner_stroke: "radio.container(FOCUSED).focus.inner_stroke",
        corners: "radio.container(FOCUSED).focus.corners",
        transition: "radio.container(FOCUSED).focus.transition",
        exit_transition: "radio.container(FOCUSED).focus.exit_transition",
    };
    /// The drop-down's own, `combo_box.field`.
    pub const COMBO_BOX: Self = Self {
        kind: "combo_box.field(FOCUSED).focus.kind",
        stroke: "combo_box.field(FOCUSED).focus.stroke",
        inner_stroke: "combo_box.field(FOCUSED).focus.inner_stroke",
        corners: "combo_box.field(FOCUSED).focus.corners",
        transition: "combo_box.field(FOCUSED).focus.transition",
        exit_transition: "combo_box.field(FOCUSED).focus.exit_transition",
    };
    /// The editable combo box's own, `combo_box.edit_focus`.
    pub const COMBO_EDIT: Self = Self {
        kind: "combo_box.edit_focus.kind",
        stroke: "combo_box.edit_focus.stroke",
        inner_stroke: "combo_box.edit_focus.inner_stroke",
        corners: "combo_box.edit_focus.corners",
        transition: "combo_box.edit_focus.transition",
        exit_transition: "combo_box.edit_focus.exit_transition",
    };
    /// Its arrow's own, `combo_box.edit_arrow_focus`.
    pub const COMBO_EDIT_ARROW: Self = Self {
        kind: "combo_box.edit_arrow_focus.kind",
        stroke: "combo_box.edit_arrow_focus.stroke",
        inner_stroke: "combo_box.edit_arrow_focus.inner_stroke",
        corners: "combo_box.edit_arrow_focus.corners",
        transition: "combo_box.edit_arrow_focus.transition",
        exit_transition: "combo_box.edit_arrow_focus.exit_transition",
    };
    /// A menu's row's own, `menu.item`.
    pub const MENU_ITEM: Self = Self {
        kind: "menu.item(FOCUSED).focus.kind",
        stroke: "menu.item(FOCUSED).focus.stroke",
        inner_stroke: "menu.item(FOCUSED).focus.inner_stroke",
        corners: "menu.item(FOCUSED).focus.corners",
        transition: "menu.item(FOCUSED).focus.transition",
        exit_transition: "menu.item(FOCUSED).focus.exit_transition",
    };
    /// A menu bar's title's own, `menu_bar.item`.
    pub const MENU_BAR_ITEM: Self = Self {
        kind: "menu_bar.item(FOCUSED).focus.kind",
        stroke: "menu_bar.item(FOCUSED).focus.stroke",
        inner_stroke: "menu_bar.item(FOCUSED).focus.inner_stroke",
        corners: "menu_bar.item(FOCUSED).focus.corners",
        transition: "menu_bar.item(FOCUSED).focus.transition",
        exit_transition: "menu_bar.item(FOCUSED).focus.exit_transition",
    };
    /// The switch's own, `switch.track`.
    pub const SWITCH: Self = Self {
        kind: "switch.track(FOCUSED).focus.kind",
        stroke: "switch.track(FOCUSED).focus.stroke",
        inner_stroke: "switch.track(FOCUSED).focus.inner_stroke",
        corners: "switch.track(FOCUSED).focus.corners",
        transition: "switch.track(FOCUSED).focus.transition",
        exit_transition: "switch.track(FOCUSED).focus.exit_transition",
    };
    /// The switch's with its label, `switch.container`.
    pub const SWITCH_CONTAINER: Self = Self {
        kind: "switch.container(FOCUSED).focus.kind",
        stroke: "switch.container(FOCUSED).focus.stroke",
        inner_stroke: "switch.container(FOCUSED).focus.inner_stroke",
        corners: "switch.container(FOCUSED).focus.corners",
        transition: "switch.container(FOCUSED).focus.transition",
        exit_transition: "switch.container(FOCUSED).focus.exit_transition",
    };
    /// The expander header's own, `expander.header`.
    pub const EXPANDER_HEADER: Self = Self {
        kind: "expander.header(FOCUSED).focus.kind",
        stroke: "expander.header(FOCUSED).focus.stroke",
        inner_stroke: "expander.header(FOCUSED).focus.inner_stroke",
        corners: "expander.header(FOCUSED).focus.corners",
        transition: "expander.header(FOCUSED).focus.transition",
        exit_transition: "expander.header(FOCUSED).focus.exit_transition",
    };
    /// The segmented control's segment's own, `segmented_control.segment`.
    pub const SEGMENT: Self = Self {
        kind: "segmented_control.segment(FOCUSED).focus.kind",
        stroke: "segmented_control.segment(FOCUSED).focus.stroke",
        inner_stroke: "segmented_control.segment(FOCUSED).focus.inner_stroke",
        corners: "segmented_control.segment(FOCUSED).focus.corners",
        transition: "segmented_control.segment(FOCUSED).focus.transition",
        exit_transition: "segmented_control.segment(FOCUSED).focus.exit_transition",
    };
    /// The tab's own, `tab.tab`.
    pub const TAB: Self = Self {
        kind: "tab.tab(FOCUSED).focus.kind",
        stroke: "tab.tab(FOCUSED).focus.stroke",
        inner_stroke: "tab.tab(FOCUSED).focus.inner_stroke",
        corners: "tab.tab(FOCUSED).focus.corners",
        transition: "tab.tab(FOCUSED).focus.transition",
        exit_transition: "tab.tab(FOCUSED).focus.exit_transition",
    };
    /// The side bar's own, `sidebar.container`.
    pub const SIDEBAR: Self = Self {
        kind: "sidebar.container(FOCUSED).focus.kind",
        stroke: "sidebar.container(FOCUSED).focus.stroke",
        inner_stroke: "sidebar.container(FOCUSED).focus.inner_stroke",
        corners: "sidebar.container(FOCUSED).focus.corners",
        transition: "sidebar.container(FOCUSED).focus.transition",
        exit_transition: "sidebar.container(FOCUSED).focus.exit_transition",
    };
    /// The whole slider's own, `slider.container`.
    pub const SLIDER_CONTAINER: Self = Self {
        kind: "slider.container(FOCUSED).focus.kind",
        stroke: "slider.container(FOCUSED).focus.stroke",
        inner_stroke: "slider.container(FOCUSED).focus.inner_stroke",
        corners: "slider.container(FOCUSED).focus.corners",
        transition: "slider.container(FOCUSED).focus.transition",
        exit_transition: "slider.container(FOCUSED).focus.exit_transition",
    };
    /// A list's and a table's row's own, `list.row`.
    pub const LIST_ROW: Self = Self {
        kind: "list.row(FOCUSED).focus.kind",
        stroke: "list.row(FOCUSED).focus.stroke",
        inner_stroke: "list.row(FOCUSED).focus.inner_stroke",
        corners: "list.row(FOCUSED).focus.corners",
        transition: "list.row(FOCUSED).focus.transition",
        exit_transition: "list.row(FOCUSED).focus.exit_transition",
    };
    /// A side bar's item's own, `sidebar.item`.
    pub const SIDEBAR_ITEM: Self = Self {
        kind: "sidebar.item(FOCUSED).focus.kind",
        stroke: "sidebar.item(FOCUSED).focus.stroke",
        inner_stroke: "sidebar.item(FOCUSED).focus.inner_stroke",
        corners: "sidebar.item(FOCUSED).focus.corners",
        transition: "sidebar.item(FOCUSED).focus.transition",
        exit_transition: "sidebar.item(FOCUSED).focus.exit_transition",
    };
    /// The list's and the table's own, `list.container`.
    pub const LIST: Self = Self {
        kind: "list.container(FOCUSED).focus.kind",
        stroke: "list.container(FOCUSED).focus.stroke",
        inner_stroke: "list.container(FOCUSED).focus.inner_stroke",
        corners: "list.container(FOCUSED).focus.corners",
        transition: "list.container(FOCUSED).focus.transition",
        exit_transition: "list.container(FOCUSED).focus.exit_transition",
    };
}

/// The focus indicator the connector draws round the part `part`, read at
/// a focused state, with the homes of its fields (spec §2,
/// `FocusIndicator`: a preset states `PartStyle.focus` on a focusable part
/// where its platform's indicator has a source; where it states none, the
/// toolkit's own stays): the part's own where the theme states one, at
/// `homes`; none where it states that the part has none; else the global
/// ring, `focus_ring`, at [`RingHomes::GLOBAL`].
#[must_use]
pub fn part_focus<'a>(
    r: &'a ResolvedTheme,
    part: &'a PartStyle,
    homes: RingHomes,
) -> Option<(&'a native_theme::FocusIndicator, RingHomes)> {
    if part.stated.contains(PartStated::FOCUS) {
        part.focus.as_deref().map(|f| (f, homes))
    } else {
        Some((&r.focus_ring, RingHomes::GLOBAL))
    }
}

/// The ring [`focus_ring`] draws round a field of corner `radius` whose
/// part, read at a focused state, is `part`: [`ring_look`] of the
/// indicator [`part_focus`] picks, the part's own at `homes` where the
/// theme states one; `None` where it states that the part has none.
///
/// # Errors
///
/// As [`ring_look`], at the picked indicator's homes.
#[cfg(feature = "widgets")]
pub fn part_ring_look(
    r: &ResolvedTheme,
    part: &PartStyle,
    homes: RingHomes,
    radius: f32,
) -> Mapped<Option<RingLook>> {
    match part_focus(r, part, homes) {
        Some((f, homes)) => indicator_look(r, f, &homes, radius),
        None => Ok(None),
    }
}

/// The rings round an editable combo box's field, the whole widget, of
/// corner `radius`, as `combo_box.edit_focus` states them, at
/// [`RingHomes::COMBO_EDIT`]: for any focus, and for one that followed a key
/// (the same ring, which its trigger may keep to the second); `None` where
/// the theme leaves the datum unstated, the box then taking the plain box's,
/// `combo_box.field`'s.
///
/// # Errors
///
/// As [`ring_look`], at [`RingHomes::COMBO_EDIT`].
#[cfg(feature = "widgets")]
pub(crate) fn edit_focus_rings(
    r: &ResolvedTheme,
    radius: f32,
) -> Mapped<Option<(Option<RingLook>, Option<RingLook>)>> {
    match &r.combo_box.edit_focus {
        Some(f) => {
            let look = indicator_look(r, f, &RingHomes::COMBO_EDIT, radius)?;
            Ok(Some((look, look)))
        }
        None => Ok(None),
    }
}

/// The ring round the arrow alone of an editable combo box of corner
/// `radius`, as `combo_box.edit_arrow_focus` states it, at
/// [`RingHomes::COMBO_EDIT_ARROW`]; `None` where the theme leaves the datum
/// unstated, one ring then going round the whole box.
///
/// # Errors
///
/// As [`ring_look`], at [`RingHomes::COMBO_EDIT_ARROW`].
#[cfg(feature = "widgets")]
pub(crate) fn edit_arrow_ring(r: &ResolvedTheme, radius: f32) -> Mapped<Option<Option<RingLook>>> {
    (r.combo_box.edit_arrow_focus.as_ref())
        .map(|f| indicator_look(r, f, &RingHomes::COMBO_EDIT_ARROW, radius))
        .transpose()
}

/// The line of the indicator `f` of kind `Underline`, the homes of its
/// fields `homes`: its stroke's colour and width, its offset, its trigger,
/// its time without a key and how it comes and goes; `None` where its stroke
/// draws no line or its width or offset is not finite.
///
/// # Errors
///
/// [`Unmapped`] at the kind's home where `f` is no `Underline`, at the
/// stroke's where it is stated per side in gradients alone.
#[cfg(feature = "widgets")]
pub(crate) fn underline_look(
    r: &ResolvedTheme,
    f: &native_theme::FocusIndicator,
    homes: &RingHomes,
) -> Mapped<Option<crate::focus_ring::UnderlineLook>> {
    use native_theme::{FocusKind, FocusTrigger};

    if f.kind != FocusKind::Underline {
        return Err(Unmapped(homes.kind));
    }
    Ok(ring_stroke(&f.stroke, homes.stroke)?
        .filter(|(width, _)| width.is_finite() && *width > 0.0 && f.offset.is_finite())
        .map(|(width, color)| crate::focus_ring::UnderlineLook {
            color,
            width,
            offset: f.offset,
            keyboard_only: f.trigger == Some(FocusTrigger::KeyboardOnly),
            timeout_ms: f.timeout_ms,
            motion: crate::fade::Motion::of(r, f.transition, homes.transition),
            exit: crate::fade::Motion::of(r, f.exit_transition, homes.exit_transition),
        }))
}

/// [`ring_look`] of the indicator `f`, the homes of its fields `homes`.
#[cfg(feature = "widgets")]
fn indicator_look(
    r: &ResolvedTheme,
    f: &native_theme::FocusIndicator,
    homes: &RingHomes,
    radius: f32,
) -> Mapped<Option<RingLook>> {
    use native_theme::{FocusKind, FocusTrigger};

    if f.kind != FocusKind::Ring {
        return Err(Unmapped(homes.kind));
    }
    let Some((width, color)) = ring_stroke(&f.stroke, homes.stroke)? else {
        return Ok(None);
    };
    let inner =
        ring_stroke(&f.inner_stroke, homes.inner_stroke)?.map(|(width, color)| (color, width));
    let corners = match &f.corners {
        Some(corners) => Some(borders::corner_radii(corners, homes.corners)?),
        None => None,
    };
    Ok(crate::focus_ring::ring_look_from(
        color,
        width,
        f.offset,
        radius,
        f.trigger == Some(FocusTrigger::KeyboardOnly),
    )
    .filter(|_| f.offset_sides.is_none_or(f32::is_finite))
    .filter(|_| (f.travel).is_none_or(|way| way.outer.is_finite() && way.inner.is_finite()))
    .map(|look| RingLook {
        offset_sides: f.offset_sides,
        timeout_ms: f.timeout_ms,
        motion: crate::fade::Motion::of(r, f.transition, homes.transition),
        exit: crate::fade::Motion::of(r, f.exit_transition, homes.exit_transition),
        travel: f.travel,
        ..look.with(inner, corners)
    }))
}

/// `field`, and round it while it holds the keyboard focus, the theme's
/// focus ring ([`ring_look`]): its stroke's width and colour, its offset
/// out from the field's edge (in where negative), another at its left and
/// right edges where the theme states one, its curves the field's
/// `corner_radius` grown by the ring's offset, or the ring's own corners
/// where the theme states them, and the second ring inside it where the
/// theme states one; painted over the field, a ring inset at its edge
/// included, as the egui connector draws it.
///
/// A `text_input::Style` or `text_editor::Style` has one border and no
/// outline, and iced draws nothing outside a widget's bounds but in a widget
/// of its own, so the ring is drawn here, after the field, over whatever
/// lies round it. Where the theme states no ring the wrapper draws nothing;
/// it wraps `field` all the same, so the tree keeps its shape and a focused
/// field keeps its focus where the application switches between such a
/// theme and one that rings it.
///
/// The wrapper learns whether the field is focused from iced's own
/// `Focusable` operation over it, each time it is operated on (iced's focus
/// operations go through it) and after an event that can move the focus (a
/// mouse button, a key, a touch, the window gaining or losing the OS's
/// focus), so wrap the focusable widget itself, or a widget that hands it
/// the operation (`iced_aw`'s `NumberInput`): any focused widget inside
/// rings the whole. A `ComboBox` cannot be ringed: iced_widget 0.14.2's
/// implements no `operate` (`src/combo_box.rs`), so no operation reaches its
/// field. While the window has lost the OS's keyboard focus no ring is
/// drawn, though iced's field keeps its own focus
/// (`src/text_input.rs:1313-1317`), as the platforms and the egui connector
/// show none. Where the theme says the platform shows its ring for keyboard
/// focus only (the indicator's trigger `KeyboardOnly`), the wrapper rings
/// the field only for a focus that followed a key press. iced moves the
/// focus by Tab only where the application does: its text input has no Tab
/// handling, and `focus_next` and `focus_previous` are operations an
/// application sends (iced_runtime 0.14.0 `src/widget/operation.rs:50-56`).
/// Where the theme says how long the ring stays without a key (the
/// indicator's `timeout_ms`), it goes then and comes back with the next
/// key; a ring a click showed has had no key and stays.
///
/// Requires the `widgets` feature (on by default).
///
/// # Errors
///
/// [`Unmapped`] where the indicator is not a ring, a stroke per side is
/// painted with gradients alone, or the corners are concentric.
#[cfg(feature = "widgets")]
pub fn focus_ring<'a, Message, Renderer>(
    r: &ResolvedTheme,
    corner_radius: f32,
    field: impl Into<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>,
) -> Mapped<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Ok(focus_ring_with(ring_look(r, corner_radius)?, field))
}

/// [`focus_ring`] of a ring [`ring_look`] mapped: `field`, and round it
/// while it holds the keyboard focus, `look`; the field with no ring where
/// `look` is `None`. A caller that draws the field alone where the ring is
/// [`Unmapped`] asks [`ring_look`] once and hands the field here, which
/// [`focus_ring`] cannot do, as it keeps the field it is given.
#[cfg(feature = "widgets")]
pub fn focus_ring_with<'a, Message, Renderer>(
    look: Option<RingLook>,
    field: impl Into<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>,
) -> iced_core::Element<'a, Message, iced_core::Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    crate::focus_ring::FocusRing::new(field.into(), look).into()
}

/// [`focus_ring_with`] of a field whose part's rings differ by the focus:
/// `field`, and round it while it holds the keyboard focus, `key` for a
/// focus that followed a key (the part read at `FOCUS_VISIBLE`) and `look`
/// for another (the part read at `FOCUSED`), none where `look` shows for
/// keyboard focus only ([`part_ring_look`] of each; spec §2,
/// `FocusIndicator`'s trigger contract).
#[cfg(feature = "widgets")]
pub fn focus_rings_with<'a, Message, Renderer>(
    look: Option<RingLook>,
    key: Option<RingLook>,
    field: impl Into<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>,
) -> iced_core::Element<'a, Message, iced_core::Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    crate::focus_ring::FocusRing::keyed(field.into(), look, key).into()
}

/// What [`spinner`] reads: its kind, diameter, room, sizes, stroke width,
/// colour, ring, arc, wheel, period, fade and whether it goes on under less
/// motion (`spinner`), and the window's text colour
/// (`colors.window.foreground`) for a freedesktop indicator's
/// `currentColor`.
#[cfg(feature = "spinner")]
pub(crate) fn spinner_look(r: &ResolvedTheme) -> Mapped<crate::spinner::Look> {
    use crate::spinner::Wanted;
    use native_theme::SpinnerKind;
    let s = &r.spinner;
    let text = stated(r.colors.window.foreground, "colors.window.foreground")?;
    let wanted = match s.kind {
        None => Wanted::Indicator,
        Some(SpinnerKind::Icon) => Wanted::Icon,
        Some(SpinnerKind::Arc) => Wanted::Arc,
        Some(SpinnerKind::Spokes) => {
            Wanted::Spokes(crate::spinner::Wheel::of(s).ok_or(Unmapped("spinner.spokes"))?)
        }
        Some(_) => return Err(Unmapped("spinner.kind")),
    };
    let period = match s.period_ms {
        Some(ms) => Some(
            std::time::Duration::try_from_secs_f64(f64::from(ms) / 1000.0)
                .ok()
                .filter(|period| !period.is_zero())
                .ok_or(Unmapped("spinner.period_ms"))?,
        ),
        None => None,
    };
    Ok(crate::spinner::Look {
        wanted,
        diameter: s.diameter,
        room: s.room,
        sizes: crate::spinner::Sizes::of(s),
        stroke_width: s.stroke_width,
        color: to_color(s.color),
        current_color: to_color(text),
        arc: crate::spinner::ArcLook::of(s),
        period,
        fade: crate::fade::Motion::of(r, s.fade, "spinner.fade"),
        ignores_motion: s.ignores_motion == Some(true),
    })
}

/// The spinner of the theme's kind (`spinner.kind`) from `icon_set` (for
/// `IconSet::Freedesktop` from `icon_theme`, the system's icon theme where
/// `None`, never another theme's): the icon of the role
/// `IconRole::StatusBusy`, turned; or an arc at the theme's stroke; or the
/// theme's wheel of spokes; where
/// the theme states no kind, the set's animated indicator. A set with no
/// such icon or indicator gets the arc. What turns, turns once per
/// `spinner.period_ms` where the theme states it, else once a second or, an
/// indicator, as its set turns it.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no window text colour, a period of
/// 0, the kind `Spokes` without `spinner.spokes` or with a wheel that cannot
/// be drawn, or a kind this crate does not know.
#[cfg(feature = "spinner")]
pub fn spinner(
    r: &ResolvedTheme,
    icon_set: crate::IconSet,
    icon_theme: Option<&str>,
) -> Mapped<crate::Spinner> {
    Ok(crate::Spinner::of_look(
        spinner_look(r)?,
        icon_set,
        icon_theme,
        |size| {
            crate::icons::role_icon_in(
                r,
                icon_set,
                icon_theme,
                native_theme::icons::IconRole::StatusBusy,
                size,
            )
        },
    ))
}

/// A text style's slant, which the font database selects a face by, where
/// the style states its family, weight and slant.
#[cfg(feature = "system-fonts")]
fn face_style(text: &TextStyle) -> Mapped<native_theme::FontStyle> {
    for (bit, home) in [
        (TextStated::FAMILY, "TextStyle.family"),
        (TextStated::WEIGHT, "TextStyle.weight"),
        (TextStated::STYLE, "TextStyle.style"),
    ] {
        if !text.stated.contains(bit) {
            return Err(Unmapped(home));
        }
    }
    Ok(text.style)
}

/// iced's slant of a text style's slant.
#[cfg(feature = "system-fonts")]
fn slant(style: native_theme::FontStyle) -> Mapped<iced_core::font::Style> {
    use iced_core::font::Style;
    use native_theme::FontStyle;

    match style {
        FontStyle::Normal => Ok(Style::Normal),
        FontStyle::Italic => Ok(Style::Italic),
        FontStyle::Oblique => Ok(Style::Oblique),
        _ => Err(Unmapped("TextStyle.style")),
    }
}

/// The family iced's font database holds for a text style
/// (`typography.body`, `button.label(NONE)`, ...): the family fontdb
/// records for the face `native_theme::fonts::system_face` chooses for the
/// stated family, weight and slant; where the system has no such face, the
/// family of the face it chooses for the family the platform draws in the
/// stated one's place (`native_theme::fonts::substitute_family_cached`:
/// fontconfig's match on Linux and the other non-Apple, non-Android unix
/// systems, the font every native application of the system gets), as the
/// gpui and egui connectors draw it; and the stated family where neither
/// has a face — which iced then draws as it draws any family its database
/// lacks, in cosmic-text's own fallback. A width class the style states
/// does not choose the family: iced picks the face of that width within the
/// family by the `Font`'s stretch (iced_graphics 0.14.0 `src/text.rs`,
/// `to_stretch`), which [`font`] sets.
///
/// iced draws through cosmic-text over fontdb 0.23, the version
/// native-theme selects the face with, and cosmic-text takes a face when any
/// of its recorded family names equals the name asked for (fontdb 0.23.0
/// `src/lib.rs` line 667); the returned name is the face's first, so it
/// matches. On macOS the system UI font, stated "SF Pro", is filed under
/// `.SF NS`, and that is what this returns for it.
///
/// The first call in a process loads the system font database, which
/// native-theme keeps for the process; every call selects a face among it
/// and copies its bytes, so call it when the theme changes, not per frame.
/// The platform is asked for a missing family's substitute once per family
/// and the answer kept for the process: the first ask runs on the calling
/// thread, on Linux and the other non-Apple, non-Android unix systems one
/// `fc-match` process, about 12.5 ms measured on one Linux machine, with a
/// 2 s timeout. A thread asking for another family, or for one already
/// answered, does not wait for it.
///
/// # Errors
///
/// [`Unmapped`] where the style states no family, weight or slant, or a
/// slant iced has no face for.
#[cfg(feature = "system-fonts")]
pub fn system_font_family(text: &TextStyle) -> Mapped<std::sync::Arc<str>> {
    let style = face_style(text)?;
    Ok(crate::family_drawn(
        &text.family,
        text.weight,
        style,
        native_theme::fonts::substitute_family_cached,
    ))
}

/// The iced `Font` a text style (`typography.body`, `button.label(NONE)`,
/// ...) is drawn in: the family [`system_font_family`] gives for it, the
/// weight [`crate::to_iced_weight`] makes of its CSS weight, and its slant,
/// at its width class (`stretch`) where the style states one, iced's normal
/// stretch where it states none. iced's styles carry no font, so this is
/// how a widget's stated text style reaches the widget, through its `font`
/// (`Text::font`, `text_input`'s `font`, …), as the gpui connector's
/// `geometry` builders carry each stated font's.
///
/// iced's `Family::Name` takes a `&'static str` (`iced_core` 0.14
/// `font.rs:46`), so the family's name is leaked the first time the process
/// asks for it and kept for the process, and every later call for that
/// family is given the same one: the names leaked are the distinct family
/// names [`system_font_family`] returns for the fonts drawn. Each call
/// selects a face as [`system_font_family`] does, so build a theme's fonts
/// when the theme changes, not per frame.
///
/// The font is one iced can draw. iced 0.14 (cosmic-text 0.15) takes a face
/// only where the family has one at exactly the weight, the style and the
/// width asked for, and else draws the text in the next family of the
/// platform's fallback list that has one: on macOS the monospace Menlo
/// stands second, so a bold title asked of the system font would be drawn
/// in Menlo Bold. So where the family has no face at the weight but a
/// variable face of it covers that weight, `font` files a copy of that
/// face at the weight in the font database iced draws text from
/// (`iced_graphics::text::font_system`), which then draws the variable font
/// at the true weight; where none covers it, the font asks for the family's
/// nearest weight iced can ask for, in the style of the family nearest the
/// one stated. A family the database holds only at weights iced cannot ask
/// for is drawn in iced's generic family, as cosmic-text draws it: the
/// monospace one for a monospaced family, at the weight stated; else the
/// sans-serif one, at the nearest weight of the family that resolves to,
/// filed where a variable face of it covers the weight stated. A family
/// the database does not hold is asked for as it is,
/// and iced draws it as it draws any family it lacks, in cosmic-text's own
/// fallback; "SF Mono", the macOS themes' monospaced font, is asked for as
/// the first monospaced family of that fallback, Menlo on macOS, where the
/// platform's has one.
///
/// # Errors
///
/// [`Unmapped`] where the style states no family, weight or slant, or a
/// slant iced has no face for.
#[cfg(feature = "system-fonts")]
pub fn font(text: &TextStyle) -> Mapped<iced_core::Font> {
    let style = face_style(text)?;
    let font = crate::font_of(&text.family, text.weight, style, slant(style)?);
    let font = if text.stated.contains(TextStated::WIDTH) {
        iced_core::Font {
            stretch: stretch(text.width)?,
            ..font
        }
    } else {
        font
    };
    Ok(crate::font_database::drawable(font))
}

/// The settings an iced application starts with, for
/// `iced::application(..).settings(..)`: the theme's body text,
/// `typography.body`, as the default font ([`font`]) and its size as the
/// default text size, iced's own settings otherwise
/// (`iced_core::Settings::default()`).
///
/// iced fixes both defaults when it makes its renderer, at the start: a
/// text that sets no font or size of its own keeps the start's after the
/// theme changes, so set them on each text where the theme can change.
///
/// # Errors
///
/// [`Unmapped`] where the body states no family, weight or slant, or a
/// slant iced has no face for.
#[cfg(feature = "system-fonts")]
pub fn settings(r: &ResolvedTheme) -> Mapped<iced_core::Settings> {
    let body = &r.typography.body;
    Ok(iced_core::Settings {
        default_font: font(body)?,
        default_text_size: iced_core::Pixels(body.size_px),
        ..iced_core::Settings::default()
    })
}

/// iced's stretch of a width class: OpenType's `usWidthClass` 1 to 9,
/// ultra-condensed to ultra-expanded (the OpenType `OS/2` table's
/// `usWidthClass`, as `FontWidth` states), each the variant of
/// `iced_core::font::Stretch` (0.14.0 `src/font.rs`) of that name.
#[cfg(feature = "system-fonts")]
fn stretch(width: native_theme::FontWidth) -> Mapped<iced_core::font::Stretch> {
    use iced_core::font::Stretch;

    Ok(match width.value() {
        1 => Stretch::UltraCondensed,
        2 => Stretch::ExtraCondensed,
        3 => Stretch::Condensed,
        4 => Stretch::SemiCondensed,
        5 => Stretch::Normal,
        6 => Stretch::SemiExpanded,
        7 => Stretch::Expanded,
        8 => Stretch::ExtraExpanded,
        9 => Stretch::UltraExpanded,
        _ => return Err(Unmapped("TextStyle.width")),
    })
}
