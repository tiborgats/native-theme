//! The connector on the 0.8.0 model ([`native_theme`]): what the
//! connector hands to gpui, computed from a
//! [`native_theme::ResolvedTheme`].
//!
//! [`to_theme`] builds the whole gpui-component theme; [`geometry`] holds
//! the per-widget builders; [`variants`] and [`base_layer`] hold one function
//! for each variant and base-layer look gpui-component takes from the native
//! theme. Each
//! takes the 0.8.0 resolved theme, which carries its name, its scheme and
//! the context it was resolved for (text scale, reduced transparency), so no
//! name, mode or accessibility preferences are passed; and each returns
//! [`Mapped`]: the value, or the [`Unmapped`] source it needs that the theme
//! leaves unstated. Where the theme states nothing for a value the toolkit
//! has one of its own for, the toolkit's stays (0.8.0 spec §10, rule 0).
//!
//! Each function reads the model at the homes of the values it needs, by
//! the query each home names, and hands the values to the crate's
//! toolkit-side function that makes gpui's types of them (`theme_color_of`
//! in `crate::colors`, the `crate::toolkit::geometry` functions, `geometry_of` in
//! `crate::toolkit::base_layer`, ...).
//!
//! A value of a state the theme may give no rule (a button's pressed or
//! checked fill, the pressed scrollbar thumb, ...) is read only where the
//! property's `from_state` bit is set at the state (0.8.0 spec §2): a query at a
//! state the theme gives no rule returns the part without that state
//! instead, so the read is `None` there, and the function it is handed to
//! takes its own fallback for it (`geometry_of` gives the pressed thumb
//! the hovered one's fill where no rule states it for `PRESSED`, as
//! gpui-component's own projection does).

pub mod base_layer;
pub(crate) mod builders;
#[cfg(test)]
mod every_theme;
pub mod geometry;
#[cfg(test)]
mod observer_tests;
pub mod variants;

use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Hsla, SharedString, StyleRefinement, TextRenderingMode, px};
use gpui_base::ResizableTheme;
use gpui_base::input::CursorBlink;
use gpui_component::theme::{Theme as GpuiTheme, ThemeColor, ThemeConfig, ThemeMode};
use native_theme::{
    Antialiasing, ButtonQuery, Color, Contrast, CornerRadius, DialogButtonOrder, FocusTrigger,
    FontStyle, IconSizes, ListQuery, MotionPreference, Orientation, Paint, PartStated, PartStyle,
    ResolvedTheme, Stroke, StyleQuery, SubpixelOrder, TextRendering, TextStated, TextStyle,
    WidgetState, WindowState,
};

use crate::colors::{
    CappedNatives, SliceColors, WidgetColors, capped_natives_of, channels_to_hsla, focus_band,
    theme_color_of,
};
use crate::config::{apply_config_scalars, highlight_style_of, theme_color_to_config_colors};
use crate::toolkit::base_layer::{
    ScrollbarGeometry, ScrollbarSource, geometry_of, resizable_theme_of,
};
use crate::toolkit::geometry::Font;
use crate::{AccessibilityPreferences, ThemeScalars, apply_scalars, caret_blink_of, font_family};

/// A value the connector needs that the [`ResolvedTheme`] leaves unstated, or
/// states in a form gpui cannot take (an all-gradient fill, a per-side stroke
/// that does not reduce to one, a concentric corner radius).
/// [`home`](Self::home) names its place in the theme model, a query and a
/// property (`button.body(NONE).stroke.width`); the connector reports it
/// rather than inventing the value.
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
        write!(f, "the theme states no value gpui can take at {}", self.0)
    }
}

impl std::error::Error for Unmapped {}

/// A mapped GPUI value, or the [`Unmapped`] theme property it required.
pub type Mapped<T> = Result<T, Unmapped>;

/// A colour of the model as gpui's: the connector's conversion
/// ([`channels_to_hsla`]).
pub(crate) fn hsla(c: Color) -> Hsla {
    channels_to_hsla([c.r, c.g, c.b, c.a])
}

/// `v`, or `Unmapped(home)` where it is `None`.
pub(crate) fn stated<T>(v: Option<T>, home: &'static str) -> Mapped<T> {
    v.ok_or(Unmapped(home))
}

/// A part's fill, where stated as one colour.
pub(crate) fn fill(part: &PartStyle, home: &'static str) -> Mapped<Hsla> {
    stated(fill_color(part), home)
}

/// A part's fill as [`fill`] reads it, `None` where it is not stated or
/// has no single colour.
pub(crate) fn fill_color(part: &PartStyle) -> Option<Hsla> {
    fill_color_of(part).map(hsla)
}

/// A part's fill as the builders draw it, `None` where it is not stated:
/// gpui-component's own there (0.8.0 spec §10, rule 0). A fill stated as none is
/// transparent, and a layered paint gives its fallback colour (0.8.0 spec §10,
/// rule 2: each solid layer its colour, each material its fallback, the
/// topmost opaque one).
///
/// # Errors
///
/// [`Unmapped`] at `home` where the fill is stated as layers that are all
/// gradients, which have no single colour for gpui to paint (0.8.0 spec §10,
/// rule 4), never gpui-component's own in their place.
pub fn fill_of(part: &PartStyle, home: &'static str) -> Mapped<Option<Hsla>> {
    if part.stated.contains(PartStated::FILL) {
        fill(part, home).map(Some)
    } else {
        Ok(None)
    }
}

/// A part's stated fill as one colour of the model, as [`fill`] reads it.
fn fill_color_of(part: &PartStyle) -> Option<Color> {
    if !part.stated.contains(PartStated::FILL) {
        return None;
    }
    match &part.fill {
        Paint::None => Some(Color::TRANSPARENT),
        Paint::Solid(c) => Some(*c),
        paint @ Paint::Complex(_) => paint.fallback_color(),
    }
}

/// A part's stroke colour, where stated as one stroke of one colour, in any
/// alignment; stated as none, transparent, no line (0.8.0 spec §10, rule 2), as
/// [`fill_color_of`] reads a fill stated as none: a builder draws it at the
/// width [`stroke_width_of`] gives none, 0, and a colour token, which has no
/// width to say "none" by, is transparent.
///
/// gpui paints a quad's border over its background, inside its bounds, so
/// the fill runs under the whole border: `StrokeAlign::Inside` (0.8.0 spec §2,
/// below `PartStyle`), which it draws from the stated colours. Under an
/// opaque stroke the three alignments paint the same picture on every pixel
/// it covers whole; on those it covers partly, a round corner's rim, gpui
/// shows the fill, `Center` and `Outside` what lies behind the part, and a
/// translucent `Center` or `Outside` stroke shows the fill under the whole
/// band where the theme has it end at the band's centre line or inner edge;
/// no border colour can take the fill away there, and each builder gives a
/// part as one style refinement, which gpui paints as one quad, so gpui's
/// extent stays, a limit the README records (0.8.0 spec §10, rule 4).
///
/// A per-side stroke [`Stroke::prevailing`] does not reduce whose sides draw
/// one colour gives that colour, as [`control_line`] reads it.
pub(crate) fn stroke_color(part: &PartStyle, home: &'static str) -> Mapped<Hsla> {
    control_line(part, home).map(|(color, _)| color)
}

/// A part's line as a theme-drawn control draws it, gpui's border of one
/// colour: the colour, and the width on each side, top, right, bottom, left.
/// One stroke is its colour and width on every side; a stroke stated as
/// none, transparent, no width; a per-side stroke [`Stroke::prevailing`]
/// does not reduce, the one colour its sides draw (a layered paint's
/// fallback, 0.8.0 spec §10, rule 2) and each side's width, none on a side
/// that draws no line (0.8.3 spec, the gpui part, G1's first step: a line on
/// one edge does not stop the control).
///
/// # Errors
///
/// [`Unmapped`] at `home` where the theme states no stroke, a side in
/// gradients alone, or sides of different colours, which gpui's border of
/// one colour cannot draw.
pub(crate) fn control_line(part: &PartStyle, home: &'static str) -> Mapped<(Hsla, [f32; 4])> {
    if let Some((width, color)) = drawn_line(part) {
        return Ok((color, [width; 4]));
    }
    let (sides, widths) = shown_sides(part, home)?;
    let mut colours = sides.iter().flatten().map(|(color, _)| *color);
    let first = colours.next();
    if colours.any(|other| Some(other) != first) {
        return Err(Unmapped(home));
    }
    Ok((first.unwrap_or(hsla(Color::TRANSPARENT)), widths))
}

/// The sides of a part's stated stroke that show, and the width of each of
/// the four, none on a side that draws no line. A transparent side draws
/// none either, so it asks for no colour of its own (macos-golden-gate's
/// chosen tab in dark, lined at its sides alone).
///
/// # Errors
///
/// [`Unmapped`] at `home` where the theme states no stroke, or a side in
/// gradients alone.
fn shown_sides(part: &PartStyle, home: &'static str) -> Mapped<(StrokeSides, [f32; 4])> {
    let sides = stated(stroke_sides(part, home)?, home)?
        .map(|side| side.filter(|(color, _)| !color.is_transparent()));
    let width = |side: Option<(Hsla, f32)>| match side {
        Some((_, width)) => width,
        None => 0.0,
    };
    Ok((sides, sides.map(width)))
}

/// A part's line as the look of a control holds it whose frame
/// (`widgets::PartFrame`) draws each side in its own colour
/// ([`frame_line`]).
#[cfg(feature = "widgets")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FrameLine {
    /// The line's colour; where the sides differ and [`Stroke::prevailing`]
    /// gives none, the one of the left and the right or of the top and the
    /// bottom side, which the round corners have too.
    pub(crate) color: Hsla,
    /// Its width on each side, top, right, bottom, left, none on a side that
    /// draws no line.
    pub(crate) widths: [f32; 4],
    /// Each side's colour, in the same order, where the four differ in it.
    pub(crate) colors: Option<[Hsla; 4]>,
}

#[cfg(feature = "widgets")]
impl FrameLine {
    /// The line in what `tone` makes of each of its colours.
    pub(crate) fn toned(self, tone: impl Fn(Hsla) -> Hsla) -> Self {
        Self {
            color: tone(self.color),
            widths: self.widths,
            colors: self.colors.map(|sides| sides.map(&tone)),
        }
    }
}

/// [`control_line`] for a control whose frame draws each side in its own
/// colour: sides of different colours are no error where the left and the
/// right or the top and the bottom one are one line, the one the frame draws
/// its round corners in (`macos-monterey`'s progress bar with more contrast,
/// measured/macos-rows.md MAC-CTC-4.3; the knob of its switch, MAC-60.28;
/// `macos-golden-gate`'s chosen tab, MAC-60.24).
///
/// # Errors
///
/// [`Unmapped`] at `home` where the theme states no stroke, a side in
/// gradients alone, or sides of different colours one of which draws no line
/// or no two opposite ones of which are one line.
#[cfg(feature = "widgets")]
pub(crate) fn frame_line(part: &PartStyle, home: &'static str) -> Mapped<FrameLine> {
    let one = control_line(part, home);
    let of_one = |(color, widths)| FrameLine {
        color,
        widths,
        colors: None,
    };
    let Ok(([Some(top), Some(right), Some(bottom), Some(left)], widths)) = shown_sides(part, home)
    else {
        return one.map(of_one);
    };
    let colors = [top, right, bottom, left].map(|(color, _)| color);
    if colors.iter().all(|color| *color == top.0) {
        return one.map(of_one);
    }
    let (color, widths) = match one {
        Ok(line) => line,
        Err(_) if left == right => (left.0, widths),
        Err(_) if top == bottom => (top.0, widths),
        Err(unmapped) => return Err(unmapped),
    };
    Ok(FrameLine {
        color,
        widths,
        colors: Some(colors),
    })
}

/// A part's stroke colour as `stroke_color` reads one stroke, `None` where
/// it is not stated, stated as none (no line: [`stroke_width_of`] gives 0),
/// or stated in a form gpui cannot draw (not one stroke of one colour). A
/// per-side stroke is read as [`Stroke::prevailing`] gives it (0.8.0 spec §10,
/// rule 2): a fourth side's other colour is not drawn.
pub fn stroke_color_of(part: &PartStyle) -> Option<Hsla> {
    match &part.stroke.prevailing() {
        Stroke::Uniform { color, .. } if part.stated.contains(PartStated::STROKE) => {
            Some(hsla(*color))
        }
        _ => None,
    }
}

/// A part's stroke width, where stated as one stroke, in any alignment (the
/// band lies inside the part's box in each, 0.8.0 spec §2), or as none, which is
/// no width. The tests' read: the builders and the controls read
/// [`stroke_width_of`] and [`control_line`].
#[cfg(test)]
pub(crate) fn stroke_width(part: &PartStyle, home: &'static str) -> Mapped<f32> {
    stated(stroke_width_of(part), home)
}

/// A part's stroke width as `stroke_width` reads it, `None` where it is
/// not stated, or stated in a form gpui cannot draw (not one stroke, nor
/// none, a per-side stroke [`Stroke::prevailing`] does not reduce).
pub fn stroke_width_of(part: &PartStyle) -> Option<f32> {
    if !part.stated.contains(PartStated::STROKE) {
        return None;
    }
    match &part.stroke.prevailing() {
        Stroke::None => Some(0.0),
        Stroke::Uniform { width, .. } => Some(*width),
        _ => None,
    }
}

/// A part's line as gpui's border of one colour draws it, its width and
/// colour, a stroke stated as none no width and transparent; `None` where
/// the theme states no stroke, or a per-side stroke [`Stroke::prevailing`]
/// does not reduce.
fn drawn_line(part: &PartStyle) -> Option<(f32, Hsla)> {
    let width = stroke_width_of(part)?;
    if matches!(part.stroke.prevailing(), Stroke::None) {
        return Some((width, hsla(Color::TRANSPARENT)));
    }
    stroke_color_of(part).map(|color| (width, color))
}

/// gpui-component's `input` token: the line of a text field
/// ([`drawn_line`]), else the window's border. `None` where the theme states
/// neither.
pub(crate) fn input_color(r: &ResolvedTheme) -> Option<Hsla> {
    drawn_line(&r.input.field(WidgetState::NONE))
        .map(|(_, color)| color)
        .or(r.colors.window.border.map(hsla))
}

/// A part's line as a builder sets it on gpui's border of one colour, its
/// width and its colour, the colour read at `home` ([`stroke_color`]);
/// `None` where the theme states no stroke, or a per-side stroke
/// [`Stroke::prevailing`] does not reduce: the builder then leaves the
/// widget's own line in place (0.8.3 spec, the gpui part, G1's first step),
/// until a part frame draws the part.
pub(crate) fn line_of(part: &PartStyle, home: &'static str) -> Option<(f32, Hsla)> {
    stroke_width_of(part).zip(stroke_color(part, home).ok())
}

/// The colour of a part's line on the side `side` (0 top, 1 right, 2 bottom,
/// 3 left), for a token gpui-component draws on that side alone: one
/// stroke's colour as [`drawn_line`] reads it, else that side's of a per-side
/// stroke: its solid colour, a layered paint's fallback colour (0.8.0 spec
/// §10, rule 2), transparent where the side draws no line. `None` where the
/// theme states no stroke, or the side is painted in gradients alone.
pub(crate) fn side_color(part: &PartStyle, side: usize) -> Option<Hsla> {
    if let Some((_, color)) = drawn_line(part) {
        return Some(color);
    }
    let Stroke::Complex(sides) = &part.stroke else {
        return None;
    };
    if !part.stated.contains(PartStated::STROKE) {
        return None;
    }
    let side = [&sides.top, &sides.right, &sides.bottom, &sides.left]
        .get(side)
        .copied()?;
    match &side.paint {
        _ if side.width <= 0.0 => Some(hsla(Color::TRANSPARENT)),
        Paint::None => Some(hsla(Color::TRANSPARENT)),
        Paint::Solid(c) => Some(hsla(*c)),
        paint @ Paint::Complex(_) => paint.fallback_color().map(hsla),
    }
}

/// A stroke's four sides, top, right, bottom, left: each side's colour and
/// width where it draws a line, `None` on a side that draws none.
pub(crate) type StrokeSides = [Option<(Hsla, f32)>; 4];

/// A part's stroke side by side ([`StrokeSides`]). A side painted in layers
/// draws its fallback colour (0.8.0 spec §10, rule 2). `None` in place of
/// the four where the theme states no stroke.
///
/// # Errors
///
/// [`Unmapped`] at `home` where a side is painted in gradients alone, which
/// have no single colour for gpui to paint.
pub(crate) fn stroke_sides(part: &PartStyle, home: &'static str) -> Mapped<Option<StrokeSides>> {
    if !part.stated.contains(PartStated::STROKE) {
        return Ok(None);
    }
    let side = |width: f32, paint: &Paint| -> Mapped<Option<(Hsla, f32)>> {
        if width <= 0.0 {
            return Ok(None);
        }
        match paint {
            Paint::None => Ok(None),
            Paint::Solid(c) => Ok(Some((hsla(*c), width))),
            paint @ Paint::Complex(_) => paint
                .fallback_color()
                .map(|c| Some((hsla(c), width)))
                .ok_or(Unmapped(home)),
        }
    };
    Ok(Some(match &part.stroke {
        Stroke::None => [None; 4],
        Stroke::Uniform { width, color, .. } => [side(*width, &Paint::Solid(*color))?; 4],
        Stroke::Complex(s) => [
            side(s.top.width, &s.top.paint)?,
            side(s.right.width, &s.right.paint)?,
            side(s.bottom.width, &s.bottom.paint)?,
            side(s.left.width, &s.left.paint)?,
        ],
    }))
}

/// `part`'s shadow layers as gpui takes them, the back one first. `None`:
/// the theme says nothing (`SHADOWS` unset), the toolkit's own stays. Empty:
/// the theme states that there is none (the bit set, no list).
///
/// The model's list starts at the front (CSS `box-shadow`) and gpui paints a
/// later entry over an earlier one, so the list is turned round. gpui's blur
/// radius is the Gaussian's sigma (`Window::paint_drop_shadows`), and the
/// model's `blur` twice it, as CSS's, so half of it goes in. gpui grows the
/// box by the spread but not its corners: a layer with a spread and round
/// corners is rounded by the spread too much (0.8.3 spec, the gpui part,
/// G1).
#[must_use]
pub(crate) fn shadows_of(part: &PartStyle) -> Option<Vec<gpui::BoxShadow>> {
    if !part.stated.contains(PartStated::SHADOWS) {
        return None;
    }
    let layers = part.shadows.as_deref().unwrap_or_default();
    Some(
        layers
            .iter()
            .rev()
            .map(|layer| {
                let shadow =
                    gpui::BoxShadow::new(px(layer.offset_x), px(layer.offset_y), hsla(layer.color))
                        .blur_radius(px(layer.blur / 2.0))
                        .spread_radius(px(layer.spread));
                if layer.inset { shadow.inset() } else { shadow }
            })
            .collect(),
    )
}

/// A part's corner radius as [`radius_of`] reads it, where it is one radius.
pub(crate) fn radius(part: &PartStyle, home: &'static str) -> Mapped<f32> {
    stated(radius_of(part), home)
}

/// The radius gpui-component rounds a pill or a circle by, past half any
/// shape's shorter side, which gpui clamps to that half (gpui-component
/// 0.10.0 `src/theme/mod.rs`, `RADIUS_FULL`, `px(9999.)`; gpui-pre 0.3.12
/// `src/style.rs`, `Style::paint`, `clamp_radii_for_quad_size`).
pub(crate) const PILL_RADIUS: f32 = 9999.0;

/// A part's corner radius as one radius: one radius stated for every
/// corner, square corners, which are no radius, or a pill, gpui-component's
/// full radius (9999), which gpui clamps to half the shorter side
/// (gpui-component 0.10.0 `src/theme/mod.rs`, `RADIUS_FULL`); `None` where
/// it is not stated, or stated as per-corner radii that differ, or as a
/// concentric radius, which needs the container's. gpui's corner is
/// circular, so a continuous curve is drawn as the circular corner of its
/// radius (0.8.0 spec §10, rule 2).
pub fn radius_of(part: &PartStyle) -> Option<f32> {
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
        CornerRadius::Pill => Some(PILL_RADIUS),
        _ => None,
    }
}

/// A part's padding, top, right, bottom, left, each side where stated, as
/// 0.7.2's per-side padding.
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

/// A text style's colour, where stated.
pub(crate) fn text_color(text: &TextStyle, home: &'static str) -> Mapped<Hsla> {
    stated(text_color_of(text), home)
}

/// A text style's colour as `text_color` reads it, `None` where it is not
/// stated.
pub fn text_color_of(text: &TextStyle) -> Option<Hsla> {
    text.stated
        .contains(TextStated::COLOR)
        .then(|| hsla(text.color))
}

/// A state's soft option as a `Mapped` form reads it through its `_of`
/// read: the value where it gives one; where it gives none, unset if no
/// rule states the property for the queried state (`ruled` false), and
/// the home lacked if one does, in a form gpui cannot take.
fn state_option(value: Option<Hsla>, ruled: bool, home: &'static str) -> Mapped<Option<Hsla>> {
    match value {
        Some(value) => Ok(Some(value)),
        None if ruled => Err(Unmapped(home)),
        None => Ok(None),
    }
}

/// A part's fill as [`fill_of`] reads it, where a rule states it for the
/// queried state (its `from_state` bit); `None` where none does, a soft
/// option's unset value. The rule is for some flag of the query, not a
/// given one (0.8.0 spec §2, `from_state`): a reader that keeps the toolkit's own
/// treatment of one flag over a value stated for another asks 0.8.0 spec §2's two
/// queries, that flag alone and its own query asking it ([`StyleQuery::asking`]).
///
/// # Errors
///
/// [`Unmapped`] at `home` where the fill is stated as layers that are all
/// gradients (0.8.0 spec §10, rule 4).
pub fn state_fill_of(part: &PartStyle, home: &'static str) -> Mapped<Option<Hsla>> {
    if part.from_state.contains(PartStated::FILL) {
        fill(part, home).map(Some)
    } else {
        Ok(None)
    }
}

/// A part's stroke colour as `state_stroke_color` reads it, a stroke stated
/// as none transparent, no line (0.8.0 spec §10, rule 2); `None` where no rule
/// states it for the queried state, or it is stated in a form gpui cannot
/// draw (not one stroke of one colour, nor none). The rule is for some flag
/// of the query, not a given one (0.8.0 spec §2, `from_state`): a reader that
/// keeps the toolkit's own treatment of one flag over a value stated for
/// another asks 0.8.0 spec §2's two queries: that flag alone, its own query asking it.
pub fn state_stroke_color_of(part: &PartStyle) -> Option<Hsla> {
    if !part.from_state.contains(PartStated::STROKE) {
        return None;
    }
    match part.stroke.prevailing() {
        Stroke::None if part.stated.contains(PartStated::STROKE) => Some(hsla(Color::TRANSPARENT)),
        _ => stroke_color_of(part),
    }
}

/// A text style's colour as `state_text_color` reads it, `None` where no
/// rule states it for the queried state or it is not stated. The rule is
/// for some flag of the query, not a given one (0.8.0 spec §2, `from_state`): a
/// reader that keeps the toolkit's own treatment of one flag over a value
/// stated for another asks 0.8.0 spec §2's two queries: that flag alone, its own query asking it.
pub fn state_text_color_of(text: &TextStyle) -> Option<Hsla> {
    text.from_state
        .contains(TextStated::COLOR)
        .then(|| text_color_of(text))
        .flatten()
}

/// A part's stroke colour where a rule states it for the queried state, as
/// [`line_of`] reads it at `home`, a stroke stated as none transparent;
/// `None` where none does, or it states a per-side stroke that does not
/// reduce to one, and the widget's own colour for the state stays.
pub(crate) fn state_stroke_color(part: &PartStyle, home: &'static str) -> Option<Hsla> {
    if part.from_state.contains(PartStated::STROKE) {
        line_of(part, home).map(|(_, color)| color)
    } else {
        None
    }
}

/// A text style's colour where a rule states it for the queried state, as
/// [`text_color`] reads it; `None` where none does.
pub(crate) fn state_text_color(text: &TextStyle, home: &'static str) -> Mapped<Option<Hsla>> {
    state_option(
        state_text_color_of(text),
        text.from_state.contains(TextStated::COLOR),
        home,
    )
}

/// A text style's size, where stated.
fn text_size(text: &TextStyle, home: &'static str) -> Mapped<f32> {
    if text.stated.contains(TextStated::SIZE_PX) {
        Ok(text.size_px)
    } else {
        Err(Unmapped(home))
    }
}

/// A slant of the model as gpui's.
pub(crate) fn font_style(style: FontStyle) -> Option<gpui::FontStyle> {
    match style {
        FontStyle::Normal => Some(gpui::FontStyle::Normal),
        FontStyle::Italic => Some(gpui::FontStyle::Italic),
        FontStyle::Oblique => Some(gpui::FontStyle::Oblique),
        _ => None,
    }
}

/// A text style as the builders' [`Font`], where its family, size, weight,
/// slant and colour are stated: for the builders that set the colour. The
/// size is the model's, which the theme's text scale has already scaled.
pub(crate) fn font<'a>(text: &'a TextStyle, home: &'static str) -> Mapped<Font<'a>> {
    font_of(text, home, TextStated::COLOR)
}

/// A text style as the builders' [`Font`], where its family, size, weight
/// and slant are stated: for the builders that hand it to
/// `geometry::text`, which sets no colour and does not read the font's. The
/// colour carried is the style's, stated or not.
pub(crate) fn uncoloured_font<'a>(text: &'a TextStyle, home: &'static str) -> Mapped<Font<'a>> {
    font_of(text, home, TextStated::default())
}

/// Where `text`, read at its home `home`, gives no font gpui can letter a
/// label in, that home: its family, size, weight or slant unstated, or a
/// slant gpui has no form for; `None` where it gives one. The check a
/// theme-drawn widget's label font passes (`widgets`, `LabelFont::of`), for
/// a reader that shows gpui-component's own control in its place.
#[must_use]
pub fn label_font_unmapped(text: &TextStyle, home: &'static str) -> Option<Unmapped> {
    uncoloured_font(text, home).err()
}

/// [`font`] and [`uncoloured_font`]: the four properties every builder reads
/// and `also`.
fn font_of<'a>(text: &'a TextStyle, home: &'static str, also: TextStated) -> Mapped<Font<'a>> {
    let needed =
        TextStated::FAMILY | TextStated::SIZE_PX | TextStated::WEIGHT | TextStated::STYLE | also;
    if !text.stated.contains(needed) {
        return Err(Unmapped(home));
    }
    Ok(Font {
        family: &text.family,
        size: text.size_px,
        weight: text.weight,
        style: stated(font_style(text.style), home)?,
        color: hsla(text.color),
        line: stated_line(text),
    })
}

/// The line height `text` states, in logical pixels, which its text scale
/// has already scaled; `None` where it states none.
pub(crate) fn stated_line(text: &TextStyle) -> Option<f32> {
    text.stated
        .contains(TextStated::LINE_HEIGHT)
        .then_some(text.line_height)
}

/// Whether gpui-component's focus band is on, from the focus indicator's
/// stroke width (no stroke is no width) and its trigger (0.7.2's
/// `focus_ring_width` and `focus_ring_keyboard_only`): on, gpui-component draws
/// it on any focus round a text field, a `Select` and a `Combobox`, and since
/// 0.13.0 round a `Button`, `Checkbox`, `Radio`, `Switch` and `Toggle` only
/// while the last input was the keyboard.
fn focus_band_of(r: &ResolvedTheme) -> Mapped<bool> {
    let ring = &r.focus_ring;
    let width = match &ring.stroke {
        Stroke::None => 0.0,
        Stroke::Uniform { width, .. } => *width,
        _ => return Err(Unmapped("focus_ring.stroke.width")),
    };
    Ok(focus_band(
        width,
        ring.trigger == Some(FocusTrigger::KeyboardOnly),
    ))
}

/// The scroll bar's thumb at rest: the handle of a view without the focus,
/// where 0.7.2's `scrollbar.thumb_color` lives on kde-breeze (0.8.0 spec §5, S3);
/// a theme with no rule for that state returns the plain thumb, the field's
/// home elsewhere.
///
/// That makes `thumb(UNFOCUSED_VIEW)` the one query that returns 0.7.2's
/// `thumb_color`, the plain handle, on every preset, whichever of the two
/// the preset states it at: kde-breeze's rest state is the handle of the
/// view that has the focus, and the plain handle is its `UNFOCUSED_VIEW`
/// rule; a preset without an `UNFOCUSED_VIEW` rule returns its base there.
/// When the widgets are ported, the connector sets the bit from the view's
/// real focus instead. Where the theme leaves the fill unstated, it is
/// gpui-component's own ([`rest_thumb_fill`]).
pub(crate) fn thumb_at_rest(r: &ResolvedTheme) -> Mapped<Hsla> {
    rest_thumb_fill(
        &r.scrollbar.thumb(WidgetState::UNFOCUSED_VIEW),
        &upstream_colors(r),
    )
}

/// The rest thumb `thumb`'s fill, where stated; where the theme leaves it
/// unstated, gpui-component's own `scrollbar_thumb` in `upstream`, which
/// gpui-base's own thumb also takes (0.8.0 spec §10, rule 0).
fn rest_thumb_fill(thumb: &PartStyle, upstream: &ThemeColor) -> Mapped<Hsla> {
    Ok(fill_of(thumb, "scrollbar.thumb(UNFOCUSED_VIEW).fill")?.unwrap_or(upstream.scrollbar_thumb))
}

/// The opacity of `accent` gpui-component gives `list_hover` where a
/// `ThemeConfig` states none, its own hovered row; `table_hover` falls back
/// to `list_hover` (gpui-component 0.10.0 `src/theme/schema.rs`,
/// `ThemeColor::apply_config`: `list_hover`'s fallback
/// `self.accent.opacity(0.6)`).
pub(crate) const UPSTREAM_LIST_HOVER_ACCENT_OPACITY: f32 = 0.6;

/// A hovered list row's fill, `list.highlight(HOVER).fill`, which the theme
/// colours `list_hover` and `table_hover` with; where the theme states none,
/// gpui-component's own hovered row, `accent` at
/// [`UPSTREAM_LIST_HOVER_ACCENT_OPACITY`], so the toolkit's own stays (spec
/// §10, rule 0). `accent` is the menu's hovered item, which the old mapping
/// writes there (`colors::assign_core`).
fn list_row_hover(r: &ResolvedTheme) -> Mapped<Hsla> {
    let home = "list.highlight(HOVER).fill";
    match fill_of(&r.list.highlight(WidgetState::HOVER), home)? {
        Some(hover) => Ok(hover),
        None => Ok(menu_hover_fill(r)?.opacity(UPSTREAM_LIST_HOVER_ACCENT_OPACITY)),
    }
}

/// gpui-component's own colours of the theme's scheme, its default theme's
/// (`ThemeColor::light()` and `dark()`, gpui-component 0.10.0
/// `theme/theme_color.rs:552-561`, `theme/default-theme.json`): what a
/// widget shows in a state the theme states nothing for (0.8.0 spec §10, rule 0).
fn upstream_colors(r: &ResolvedTheme) -> std::sync::Arc<ThemeColor> {
    if r.is_dark() {
        ThemeColor::dark()
    } else {
        ThemeColor::light()
    }
}

/// The fill of gpui-component's quiet surfaces on `window`, whose text is
/// `text`: `window` moved toward `text` by gpui-component's own step, the
/// share of the way from its `background` to its `foreground` at which its
/// `muted` lies ([`quiet_step`]). Its `muted` itself is made for its own
/// window, and shows on no other.
fn quiet_fill(upstream: &ThemeColor, window: Hsla, text: Hsla) -> Hsla {
    match quiet_step(upstream) {
        Some(step) => crate::colors::over(window, text.opacity(step)),
        None => upstream.muted,
    }
}

/// The share of the way from `theme`'s `background` to its `foreground` at
/// which its `muted` lies, by the channels of sRGB; `None` where the two are
/// one colour.
fn quiet_step(theme: &ThemeColor) -> Option<f32> {
    let channels = |colour: Hsla| {
        let gpui::Rgba { r, g, b, .. } = colour.into();
        [r, g, b]
    };
    let from = channels(theme.background);
    let ends = from
        .into_iter()
        .zip(channels(theme.foreground))
        .zip(channels(theme.muted));
    let (mut along, mut whole) = (0.0, 0.0);
    for ((from, to), own) in ends {
        along += (own - from) * (to - from);
        whole += (to - from) * (to - from);
    }
    (whole > 0.0).then_some(along / whole)
}

/// A hovered menu item's fill, `accent`, which gpui-component paints a
/// hovered item in over its unfilled rest (gpui-component 0.10.0
/// `menu/menu_item.rs:134-137`): `menu.item(HOVER).fill` where a rule states
/// it for `HOVER` (0.8.0 spec §2, `from_state`), else gpui-component's own `accent`
/// (0.8.0 spec §10, rule 0).
fn menu_hover_fill(r: &ResolvedTheme) -> Mapped<Hsla> {
    state_fill_or(
        &r.menu.item(WidgetState::HOVER),
        "menu.item(HOVER).fill",
        upstream_colors(r).accent,
    )
}

/// A hovered menu item's label, `accent_foreground`, which gpui-component
/// letters a hovered item in (gpui-component 0.10.0
/// `menu/menu_item.rs:122, 134-137`): `menu.item_label(HOVER).color` where a
/// rule states it for `HOVER` (0.8.0 spec §2, `from_state`); where a rule states
/// the item's fill (`item`) for `HOVER` and none its label, the label at
/// rest, `rest` (0.8.0 spec §10, rule 0a: a label is chosen for the fill it lies
/// on); else gpui-component's own `accent_foreground`, `upstream`, which goes
/// with its own `accent` fill (0.8.0 spec §10, rule 0).
fn menu_hover_label(
    item: &PartStyle,
    label: &TextStyle,
    rest: &TextStyle,
    upstream: Hsla,
) -> Mapped<Hsla> {
    if let Some(stated) = state_text_color(label, "menu.item_label(HOVER).color")? {
        return Ok(stated);
    }
    if state_fill_of(item, "menu.item(HOVER).fill")?.is_some() {
        return text_color(rest, "menu.item_label(NONE).color");
    }
    Ok(upstream)
}

/// A hovered push button's fill, `button_hover` and `button_secondary_hover`
/// ([`button_states`]), which gpui-component paints a hovered button in
/// (gpui-component 0.10.0 `button/button.rs:1194`,
/// `theme/schema.rs:854`): `button.body(HOVER).fill` where a rule states it
/// for `HOVER` (0.8.0 spec §2, `from_state`), else gpui-component's own treatment
/// (0.8.0 spec §10, rule 0): its theme's `secondary_hover` where that theme turns a
/// button on hover (its `secondary_hover` is not its `secondary`), else the
/// button at rest, `rest`, as that theme leaves it.
fn button_hover_fill(part: &PartStyle, rest: Hsla, upstream: &ThemeColor) -> Mapped<Hsla> {
    let own = if upstream.secondary_hover == upstream.secondary {
        rest
    } else {
        upstream.secondary_hover
    };
    state_fill_or(part, "button.body(HOVER).fill", own)
}

/// A pressed push button's fill, `button_active` and
/// `button_secondary_active` ([`button_states`]), which gpui-component paints
/// a pressed button in (gpui-component 0.10.0 `button/button.rs:1278`,
/// `theme/schema.rs:855`): `button.body(PRESSED).fill` where a rule states it
/// for `PRESSED` (0.8.0 spec §2, `from_state`), else gpui-component's own treatment
/// (0.8.0 spec §10, rule 0): its theme's `secondary_active` where that theme turns
/// a button pressed (its `secondary_active` is not its `secondary`), else the
/// button at rest, `rest`, as that theme leaves it. Always `Some`: the 0.7.2
/// model's `None`, the connector's darkening of the rest fill
/// (`colors::assign_secondary`), is not the 0.8.0 model's.
fn button_pressed_fill(
    part: &PartStyle,
    rest: Hsla,
    upstream: &ThemeColor,
) -> Mapped<Option<Hsla>> {
    let own = if upstream.secondary_active == upstream.secondary {
        rest
    } else {
        upstream.secondary_active
    };
    state_fill_or(part, "button.body(PRESSED).fill", own).map(Some)
}

/// A part's fill where a rule states it for the queried state
/// ([`state_fill_of`]), else `upstream`, gpui-component's own (0.8.0 spec §10,
/// rule 0).
fn state_fill_or(part: &PartStyle, home: &'static str, upstream: Hsla) -> Mapped<Hsla> {
    Ok(state_fill_of(part, home)?.unwrap_or(upstream))
}

/// The slice's colours of a 0.8.0 resolved theme; the accent is read where a
/// field takes it, not here (`colors::SliceColors`).
pub(crate) fn slice_colors(r: &ResolvedTheme) -> Mapped<SliceColors> {
    let c = &r.colors;
    let b = &r.button;
    let l = &r.list;
    let s = &r.scrollbar;
    let secondary = fill(&b.body(WidgetState::NONE), "button.body(NONE).fill")?;
    Ok(SliceColors {
        fg: hsla(stated(c.window.foreground, "colors.window.foreground")?),
        border: hsla(stated(c.window.border, "colors.window.border")?),
        muted_fg: hsla(stated(
            c.window.foreground_muted,
            "colors.window.foreground_muted",
        )?),
        primary: fill(
            &b.body(ButtonQuery::primary()),
            "button.body(NONE; variant=Primary).fill",
        )?,
        primary_fg: text_color(
            &b.label(ButtonQuery::primary()),
            "button.label(NONE; variant=Primary).color",
        )?,
        secondary,
        secondary_fg: text_color(&b.label(WidgetState::NONE), "button.label(NONE).color")?,
        danger: hsla(c.error.fill),
        danger_fg: hsla(c.error.foreground),
        success: hsla(c.success.fill),
        success_fg: hsla(c.success.foreground),
        warning: hsla(c.warning.fill),
        warning_fg: hsla(c.warning.foreground),
        info: hsla(c.info.fill),
        info_fg: hsla(c.info.foreground),
        focus_ring: hsla(c.focus_ring),
        focus_band: focus_band_of(r)?,
        list_bg: fill(&l.container(WidgetState::NONE), "list.container(NONE).fill")?,
        list_grid: hsla(l.grid_color),
        list_header_bg: fill(&l.header(WidgetState::NONE), "list.header(NONE).fill")?,
        list_header_fg: text_color(
            &l.header_label(WidgetState::NONE),
            "list.header_label(NONE).color",
        )?,
        alternate_row: fill_of(
            &l.row(ListQuery::new(WidgetState::NONE).alternate(true)),
            "list.row(NONE; alternate=true).fill",
        )?
        .unwrap_or_else(|| upstream_colors(r).list_even),
        scrollbar_track: fill(&s.track(WidgetState::NONE), "scrollbar.track(NONE).fill")?,
        scrollbar_thumb: thumb_at_rest(r)?,
        scrollbar_thumb_hover: fill(&s.thumb(WidgetState::HOVER), "scrollbar.thumb(HOVER).fill")?,
        button_hover_bg: button_hover_fill(
            &b.body(WidgetState::HOVER),
            secondary,
            &upstream_colors(r),
        )?,
        button_active_bg: button_pressed_fill(
            &b.body(WidgetState::PRESSED),
            secondary,
            &upstream_colors(r),
        )?,
        list_hover_bg: list_row_hover(r)?,
        list_selection_bg: fill(
            &l.highlight(WidgetState::SELECTED),
            "list.highlight(SELECTED).fill",
        )?,
        primary_hover: state_fill_of(
            &b.body(ButtonQuery::primary().state(WidgetState::HOVER)),
            "button.body(HOVER; variant=Primary).fill",
        )?,
        primary_pressed: state_fill_of(
            &b.body(ButtonQuery::primary().state(WidgetState::PRESSED)),
            "button.body(PRESSED; variant=Primary).fill",
        )?,
        magenta: upstream_colors(r).magenta,
        cyan: upstream_colors(r).cyan,
        overlay: match c.scrim {
            Some(scrim) => hsla(scrim),
            None => upstream_colors(r).overlay,
        },
    })
}

/// A window's frame, normal: not maximized, full screen or tiled.
fn normal_window() -> WindowState {
    WindowState::default()
}

/// The colours outside the slice of a 0.8.0 resolved theme.
///
/// The four line colours gpui-component draws as tokens are the theme's
/// where it states one line ([`line_of`]); the status bar's and the
/// sidebar's, which gpui-component draws on one side only, are that side's
/// of a per-side stroke ([`side_color`]): the status bar's top
/// (`status_bar.rs`, `border_t_1`), the sidebar's right, or its left where
/// the right draws no line (`sidebar/mod.rs`: `border_r_1` for
/// `Side::Left`, `border_l_1` for `Side::Right`). Where the theme states none
/// of a field's, the sidebar's or the status bar's, or a per-side stroke of
/// a field, the line is the theme's `colors.window.border`, as gpui-component
/// takes `border` for an unstated `input` and `sidebar.border`, and for a
/// `status_bar.border` whose `title_bar.border` is too (`theme/schema.rs`,
/// `ThemeColor::apply_config`; 0.8.0 spec §10, rule 0), never the grey of
/// gpui-component's default theme. The window's line where the theme states
/// none gpui can draw, and the title bar's fill where it states none
/// ([`title_bar_fill`]), stay gpui-component's own: a scheme colour the
/// reader could not read (`OsColors::kde_title_bar_unread`), for which no
/// colour stands in (core round 87).
pub(crate) fn widget_colors(r: &ResolvedTheme) -> Mapped<WidgetColors> {
    let frame = r.window.frame(normal_window());
    let sidebar = r.sidebar.container(WidgetState::NONE);
    let tab = &r.tab;
    let link = &r.link;
    let upstream = upstream_colors(r);
    let line = |part: &PartStyle, own: Hsla| drawn_line(part).map_or(own, |(_, color)| color);
    let border = hsla(stated(r.colors.window.border, "colors.window.border")?);
    let transparent = hsla(Color::TRANSPARENT);
    let sidebar_border = match (side_color(&sidebar, 1), side_color(&sidebar, 3)) {
        (Some(right), Some(left)) if right == transparent => left,
        (Some(right), _) => right,
        (None, Some(left)) => left,
        (None, None) => border,
    };
    Ok(WidgetColors {
        bg: fill(&frame, "window.frame(normal).fill")?,
        muted: quiet_fill(
            &upstream,
            fill(&frame, "window.frame(normal).fill")?,
            hsla(stated(
                r.colors.window.foreground,
                "colors.window.foreground",
            )?),
        ),
        menu_hover_bg: menu_hover_fill(r)?,
        menu_hover_fg: menu_hover_label(
            &r.menu.item(WidgetState::HOVER),
            &r.menu.item_label(WidgetState::HOVER),
            &r.menu.item_label(WidgetState::NONE),
            upstream_colors(r).accent_foreground,
        )?,
        sidebar_selection_bg: fill(
            &r.sidebar.item(WidgetState::SELECTED),
            "sidebar.item(SELECTED).fill",
        )?,
        sidebar_selection_fg: text_color(
            &r.sidebar.item_label(WidgetState::SELECTED),
            "sidebar.item_label(SELECTED).color",
        )?,
        selection: hsla(r.colors.text_selection.background),
        link: text_color(&link.label(WidgetState::NONE), "link.label(NONE).color")?,
        input: stated(input_color(r), "colors.window.border")?,
        sidebar: fill(&sidebar, "sidebar.container(NONE).fill")?,
        sidebar_fg: text_color(
            &r.sidebar.item_label(WidgetState::NONE),
            "sidebar.item_label(NONE).color",
        )?,
        sidebar_border,
        popover: fill(&r.popover.panel, "popover.panel.fill")?,
        popover_fg: text_color(&r.popover.text, "popover.text.color")?,
        tab_bg: fill(&tab.tab(WidgetState::NONE), "tab.tab(NONE).fill")?,
        tab_active_bg: fill(&tab.tab(WidgetState::SELECTED), "tab.tab(SELECTED).fill")?,
        tab_active_fg: text_color(
            &tab.label(WidgetState::SELECTED),
            "tab.label(SELECTED).color",
        )?,
        tab_bar_bg: fill(&tab.bar(WidgetState::NONE), "tab.bar(NONE).fill")?,
        segmented_bg: fill(
            &r.segmented_control.track(WidgetState::NONE),
            "segmented_control.track(NONE).fill",
        )?,
        tab_fg: text_color(&tab.label(WidgetState::NONE), "tab.label(NONE).color")?,
        title_bar_bg: title_bar_fill(r)?.unwrap_or(upstream.title_bar),
        window_border: line(&frame, upstream.window_border),
        slider_fill: fill(
            &r.slider.active_track(WidgetState::NONE),
            "slider.active_track(NONE).fill",
        )?,
        slider_thumb: fill(
            &r.slider.thumb(WidgetState::NONE),
            "slider.thumb(NONE).fill",
        )?,
        switch_unchecked: fill(
            &r.switch.track(WidgetState::NONE),
            "switch.track(NONE).fill",
        )?,
        switch_thumb: fill(
            &r.switch.thumb(WidgetState::CHECKED),
            "switch.thumb(CHECKED).fill",
        )?,
        progress_fill: fill(
            &r.progress_bar.fill(WidgetState::NONE),
            "progress_bar.fill(NONE).fill",
        )?,
        input_caret: hsla(r.colors.caret),
        // A link button's text turns from `link` to `link_hover` and
        // `link_active` (gpui-component 0.10.0 `button/button.rs:1240, 1316`),
        // which gpui-component's own theme leaves at `link`
        // (`theme/schema.rs:977-978`): unstated for the state, the label's
        // rest colour is gpui-component's own treatment (0.8.0 spec §10, rule 0).
        link_hover_fg: text_color(&link.label(WidgetState::HOVER), "link.label(HOVER).color")?,
        link_active_fg: text_color(
            &link.label(WidgetState::PRESSED),
            "link.label(PRESSED).color",
        )?,
        separator: hsla(r.separator.color),
        status_bar: fill(&r.status_bar.bar, "status_bar.bar.fill")?,
        status_bar_border: side_color(&r.status_bar.bar, 0).unwrap_or(border),
    })
}

/// The `ThemeColor` fields, written by [`theme_color_of`], but for the push
/// button's hovered and pressed slots ([`button_states`]), the flat button's
/// ([`flat_button_states`]) and the title bar's foot ([`with_title_bar_foot`]).
pub(crate) fn theme_color(r: &ResolvedTheme) -> Mapped<ThemeColor> {
    let mut tc = theme_color_of(
        &slice_colors(r)?,
        &widget_colors(r)?,
        r.is_dark(),
        r.context.reduced_transparency,
    );
    button_states(&mut tc);
    let (hover, pressed) = flat_button_states(r)?;
    tc.secondary_hover = hover;
    tc.secondary_active = pressed;
    Ok(with_title_bar_foot(tc, r))
}

/// The flat button's hovered and pressed fills, `secondary_hover` and
/// `secondary_active`, which gpui-component paints the controls unfilled at
/// rest in: the ghost button (`toolkit::variants::ghost_button`; gpui-component
/// 0.10.0 `button/button.rs:984, 987, 1346`), the title bar's buttons
/// (`title_bar.rs:248, 257`), the Outline tab (`tab/tab.rs:252`), the
/// calendar's days (`time/calendar.rs:189`), the stepper's trigger
/// (`stepper/trigger.rs:157-158`), the dock's tab panel
/// (`dock/tab_panel.rs:764-765`) and a pressed table cell
/// (`table/state.rs:3491`). Each is `button.body(<state>; variant=Flat).fill`
/// where a rule states it for that state alone (0.8.0 spec §2, `from_state`),
/// else gpui-component's own (0.8.0 spec §10, rule 0). A rule that names no variant
/// is the flat button's too (0.8.0 spec §2), so a theme that states no flat rule
/// gives it the push button's stated fills.
pub(crate) fn flat_button_states(r: &ResolvedTheme) -> Mapped<(Hsla, Hsla)> {
    let b = &r.button;
    let upstream = upstream_colors(r);
    let flat = ButtonQuery::flat();
    Ok((
        state_fill_or(
            &b.body(flat.state(WidgetState::HOVER)),
            "button.body(HOVER; variant=Flat).fill",
            upstream.secondary_hover,
        )?,
        state_fill_or(
            &b.body(flat.state(WidgetState::PRESSED)),
            "button.body(PRESSED; variant=Flat).fill",
            upstream.secondary_active,
        )?,
    ))
}

/// The filled buttons' hovered and pressed slots, `button_hover`,
/// `button_active` and their `button_secondary_*` pair: the push button's
/// own fill of the state, which the read gives `secondary_hover` and
/// `secondary_active` before [`flat_button_states`] replaces them. The 0.8.0
/// model states each state's whole fill, any state layer pre-baked into it
/// (0.8.0 spec §6, step 2), and gpui-component paints it in place of the rest fill,
/// over what lies under the button as the rest fill is; the 0.7.2 mapping
/// composited the 0.7.2 model's state layer over the rest fill instead
/// (theme-contracts spec §3.2, C17), which drew a hovered button whose hover is its
/// translucent rest fill darker than at rest.
fn button_states(tc: &mut ThemeColor) {
    tc.button_hover = tc.secondary_hover;
    tc.button_active = tc.secondary_active;
    tc.button_secondary_hover = tc.secondary_hover;
    tc.button_secondary_active = tc.secondary_active;
}

/// The fill gpui-component gives a selected button where no rule of the
/// theme states one for `CHECKED`, as the theme's paint (gpui-component
/// 1.1.0 `button/button.rs`, `ButtonVariant::selected`): the ghost's, a
/// `flat` button's, is `secondary_active` ([`flat_button_states`]), the
/// default's `button_active` ([`button_pressed_fill`]); `None` where that
/// one leaves the button as it is at rest, or is transparent.
#[cfg(feature = "widgets")]
pub(crate) fn selected_fill(r: &ResolvedTheme, flat: bool) -> Option<Paint> {
    let query = if flat {
        ButtonQuery::flat()
    } else {
        ButtonQuery::default()
    };
    let pressed = r.button.body(query.state(WidgetState::PRESSED));
    if pressed.from_state.contains(PartStated::FILL) {
        let clear = fill_color_of(&pressed) == Some(Color::TRANSPARENT);
        return (!clear).then_some(pressed.fill);
    }
    let own = upstream_colors(r);
    let as_rest = !flat && own.secondary_active == own.secondary;
    if as_rest || own.secondary_active.is_transparent() {
        return None;
    }
    let gpui::Rgba { r, g, b, a } = own.secondary_active.into();
    Some(Paint::solid(Color::new(r, g, b, a)))
}

/// The title bar's fill, `window.title_bar(normal).fill`; `None` where the
/// theme states none ([`widget_colors`]).
///
/// # Errors
///
/// [`Unmapped`] where it is stated as layers that are all gradients.
fn title_bar_fill(r: &ResolvedTheme) -> Mapped<Option<Hsla>> {
    fill_of(
        &r.window.title_bar(normal_window()),
        "window.title_bar(normal).fill",
    )
}

/// The colour of the line along the foot of a window's title bar `bar`: the
/// bar's own bottom line, transparent where the theme states it draws none
/// (kde-breeze, kde-more.md K914), else, where the bar states no stroke,
/// the line of the window's `frame`. `None` where neither is stated in one
/// colour.
///
/// # Errors
///
/// [`Unmapped`] where the bar's bottom line is painted in gradients alone.
pub(crate) fn title_bar_foot(bar: &PartStyle, frame: &PartStyle) -> Mapped<Option<Hsla>> {
    Ok(
        match stroke_sides(bar, "window.title_bar(normal).stroke.color")? {
            Some([_, _, foot, _]) => {
                Some(foot.map_or_else(|| hsla(Color::TRANSPARENT), |(color, _)| color))
            }
            None => drawn_line(frame).map(|(_, color)| color),
        },
    )
}

/// `tc` with the line gpui-component draws along the foot of its `TitleBar`,
/// `title_bar_border`, as [`title_bar_foot`] gives it, gpui-component's own
/// `window_border` where the theme states none it can draw.
fn with_title_bar_foot(mut tc: ThemeColor, r: &ResolvedTheme) -> ThemeColor {
    let normal = normal_window();
    tc.title_bar_border = title_bar_foot(&r.window.title_bar(normal), &r.window.frame(normal))
        .ok()
        .flatten()
        .unwrap_or_else(|| upstream_colors(r).window_border);
    tc
}

/// When gpui-base's own scroll bars show under `r`: always where
/// `scrollbar.overlay_mode` is false; else while the view scrolls, and, where
/// `scrollbar.reveal` is `ScrollOrBar`, under the pointer on their own strip
/// too (`Hover`). gpui-base has no mode of a bar a pointer anywhere in the
/// view shows (gpui-base 1.2.0 `src/scrollbar.rs`, `ScrollbarMode`), which
/// `ScrollOrPointer` states: the connector's own `widgets::ScrollBar` shows
/// it so.
pub(crate) fn scrollbar_mode(r: &ResolvedTheme) -> gpui_component::scroll::ScrollbarMode {
    use gpui_component::scroll::ScrollbarMode;
    use native_theme::ScrollbarReveal;
    match (r.scrollbar.overlay_mode, r.scrollbar.reveal) {
        (false, _) => ScrollbarMode::Always,
        (true, Some(ScrollbarReveal::ScrollOrBar)) => ScrollbarMode::Hover,
        (true, _) => ScrollbarMode::Scrolling,
    }
}

/// The global theme's values beside its colours. The sizes are the model's,
/// which its text scale has already scaled. The window's corner radius is
/// its frame's; the caret's blink, `None` where the theme states none, the
/// caret's; the highlighter style fills the code editor from the text
/// field's fill, over the window's. A monospace family the theme does not
/// state leaves gpui-component's own (0.8.0 spec §10, rule 0).
pub(crate) fn theme_scalars(r: &ResolvedTheme) -> Mapped<ThemeScalars> {
    let frame = r.window.frame(normal_window());
    let t = &r.typography;
    let body = &t.body;
    let mono = &t.monospace;
    if !body.stated.contains(TextStated::FAMILY) {
        return Err(Unmapped("typography.body.family"));
    }
    Ok(ThemeScalars {
        is_dark: r.is_dark(),
        font_family: font_family(&body.family),
        font_size: text_size(body, "typography.body.size_px")?,
        mono_font_family: mono
            .stated
            .contains(TextStated::FAMILY)
            .then(|| font_family(&mono.family)),
        mono_font_size: text_size(mono, "typography.monospace.size_px")?,
        radius: r.layout.corner_radius,
        radius_lg: r.layout.corner_radius_lg,
        shadow: r.layout.shadow_enabled,
        focus_band: focus_band_of(r)?,
        scrollbar_mode: scrollbar_mode(r),
        window_radius: radius(&frame, "window.frame(normal).corners")?,
        cursor_blink: caret_blink_of(
            r.caret.blink_on_ms,
            r.caret.blink_off_ms,
            r.caret.blink_timeout_ms,
        ),
        highlight: highlight_style_of(
            fill(&r.input.field(WidgetState::NONE), "input.field(NONE).fill")?,
            fill(&frame, "window.frame(normal).fill")?,
            theme_mode(r),
            crate::config::status_colors_of(r)?,
        ),
    })
}

/// gpui-component's mode of the theme's scheme.
fn theme_mode(r: &ResolvedTheme) -> ThemeMode {
    if r.is_dark() {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    }
}

/// The gpui-component theme of `r`.
///
/// It sets all 140 `ThemeColor` fields (and the `tokens` gpui-component
/// derives from them), `mode` (the theme's scheme), `font_family`,
/// `font_size`, `mono_font_family`, `mono_font_size`, `radius`, `radius_lg`,
/// `window_radius` (the window frame's corners), `shadow`, `focus_ring`,
/// `scrollbar_mode`, `highlight_theme` and, where the theme states a caret
/// blink, `cursor_blink`, and stores a `ThemeConfig` of the theme's name and
/// the same values in the slot of its mode, for gpui-component's own mode
/// switches; the other mode's slot stays `ThemeConfig::default()`. The sizes
/// are the model's, which the theme's text scale has already scaled, and the
/// colours follow the context's reduced transparency. `transparent`,
/// `notification`, `list`, `sheet` and `motion` stay gpui-component's
/// defaults, which native-theme does not model, and so does `cursor_blink`
/// where the theme states no blink. The fields are written directly, not
/// through gpui-component's `apply_config`, which would cap `list_active` and
/// `table_active` at an alpha of 0.2, a colour the config states included
/// (gpui-component 0.13.0 `src/theme/schema.rs:1057-1067`); since 0.13.0 it
/// keeps a `selection` the config states as given (`:1069-1079`).
///
/// `scrollbar_mode` is `Scrolling` where the scroll bar is an overlay,
/// `Hover` where `scrollbar.reveal` states that the pointer on the bar's own
/// strip shows it too (`ScrollOrBar`), and `Always` where it is no overlay,
/// on every platform. Upstream's
/// `Theme::sync_scrollbar_appearance` maps the platform's auto-hide setting by
/// a rule of its own: on Windows auto-hide gives `Hover` and its absence
/// `Always`, elsewhere auto-hide gives `Scrolling` and its absence `Hover`
/// (gpui-component 0.10.0 `src/theme/mod.rs:145-154`, `:386-392`).
///
/// The families are [`font_family`]'s: on macOS the stated family of the
/// system UI font, "SF Pro", is passed to gpui as its own alias
/// `.SystemUIFont`, and that of the system monospaced font, "SF Mono", as the
/// font's family name, `.AppleSystemUIFontMonospaced`, so Core Text supplies the
/// system fonts itself; a family
/// the system lacks is the one the platform substitutes for it (feature
/// `system-fonts`); every other family is passed as stated. The platform is
/// asked on the calling thread, once per family per process: on Linux and
/// the other non-Apple, non-Android unix systems the first theme to bring a
/// family runs one `fc-match` (about 12.5 ms measured on one Linux machine,
/// with a 2 s timeout), so a theme with a new UI and a new mono family costs
/// about 25 ms once, and every later theme with those families nothing.
///
/// # Errors
///
/// [`Unmapped`] where the theme leaves a value the theme needs unstated, or
/// states it in a form gpui cannot take.
pub fn to_theme(r: &ResolvedTheme) -> Mapped<GpuiTheme> {
    let tc = theme_color(r)?;
    let scalars = theme_scalars(r)?;
    let mut theme = GpuiTheme::from(&tc);
    apply_scalars(&mut theme, &scalars);
    let mut config = ThemeConfig::default();
    config.name = SharedString::from(r.name.to_string());
    config.mode = theme.mode;
    apply_config_scalars(&mut config, &scalars);
    config.colors = theme_color_to_config_colors(&tc);
    if r.is_dark() {
        theme.dark_theme = Rc::new(config);
    } else {
        theme.light_theme = Rc::new(config);
    }
    Ok(theme)
}

// ---------------------------------------------------------------------------
// Installation
// ---------------------------------------------------------------------------

/// What a theme states of gpui-base's `TooltipDefaults`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct TooltipTiming {
    /// [`tooltip_show_delay`].
    pub(crate) show: Option<Duration>,
    /// `timings.tooltip_linger_ms`, the grace period.
    pub(crate) linger: Option<Duration>,
    /// `tooltip.glides`, whether a tooltip moves from the last one's place.
    pub(crate) glides: Option<bool>,
}

/// What [`apply`] installs from a 0.8.0 resolved theme beside the styled
/// theme, computed when it stores the theme in [`crate::NativeTheme`], for
/// the connector's observer to restore after an upstream rebuild.
pub(crate) struct Installed {
    pub(crate) resolved: ResolvedTheme,
    /// The `ThemeConfig` [`to_theme`] stores in the slot of the theme's mode.
    pub(crate) config: Rc<ThemeConfig>,
    pub(crate) scrollbar: ScrollbarGeometry,
    pub(crate) resizable: ResizableTheme,
    /// The styled theme's colours, whose 12 base-palette fields the observer
    /// restores.
    pub(crate) palette: ThemeColor,
    pub(crate) capped: CappedNatives,
    pub(crate) caret_blink: Option<CursorBlink>,
    pub(crate) tooltip: TooltipTiming,
    /// `motion_tokens.fast`'s and `standard`'s durations, for
    /// gpui-component's `duration_fast` and `duration_normal`.
    pub(crate) durations: [Option<Duration>; 2],
    /// gpui's mode for the theme's text rendering; `None` where it states
    /// none ([`text_rendering_mode_of`]).
    pub(crate) text_rendering: Option<TextRenderingMode>,
    /// Whether the platform shows its focus ring for keyboard focus only,
    /// and the ring has a width.
    pub(crate) keyboard_focus_band: bool,
    /// [`root_text`], which the root plugin sets on every `Root`; `None`
    /// where the body's slant is one gpui has none for, which `root_text`
    /// reports.
    pub(crate) root_text: Option<StyleRefinement>,
}

impl fmt::Debug for Installed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Installed")
            .field("resolved", &self.resolved)
            .finish_non_exhaustive()
    }
}

impl Installed {
    /// What [`apply`] installs from `r`, whose styled theme is `theme`
    /// ([`to_theme`] of `r`).
    fn of(r: &ResolvedTheme, theme: &GpuiTheme) -> Mapped<Self> {
        let config = if r.is_dark() {
            theme.dark_theme.clone()
        } else {
            theme.light_theme.clone()
        };
        Ok(Self {
            resolved: r.clone(),
            config,
            scrollbar: scrollbar_geometry(r)?,
            resizable: resizable_theme(r)?,
            palette: theme.colors,
            capped: capped_natives_of(slice_colors(r)?.list_selection_bg),
            caret_blink: caret_blink_of(
                r.caret.blink_on_ms,
                r.caret.blink_off_ms,
                r.caret.blink_timeout_ms,
            ),
            tooltip: TooltipTiming {
                show: tooltip_show_delay(r),
                linger: r.timings.tooltip_linger_ms.map(millis),
                glides: r.tooltip.glides,
            },
            durations: [r.motion_tokens.fast, r.motion_tokens.standard]
                .map(|token| token.map(|transition| millis(transition.duration_ms))),
            text_rendering: text_rendering_mode_of(&r.typography.rendering),
            keyboard_focus_band: r.focus_ring.trigger == Some(FocusTrigger::KeyboardOnly)
                && focus_ring_width(r)? > 0.0,
            root_text: root_text(r).ok(),
        })
    }
}

/// gpui's text rendering mode for the theme's `rendering`: an LCD subpixel
/// order, or subpixel antialiasing, is `Subpixel`; greyscale antialiasing,
/// or no LCD order with antialiasing on, is `Grayscale`; antialiasing off is
/// `Grayscale` too, whatever the order, as a glyph without antialiasing has
/// no coverage to split into colours and gpui has no mode without
/// antialiasing. `None` where the theme states neither. Hinting and
/// smoothing have no mode in gpui and are not read; the subpixel order
/// itself is the platform's, the mode only switches LCD on or off.
pub(crate) fn text_rendering_mode_of(rendering: &TextRendering) -> Option<TextRenderingMode> {
    let lcd_order = matches!(
        rendering.subpixel_order,
        Some(SubpixelOrder::Rgb | SubpixelOrder::Bgr | SubpixelOrder::Vrgb | SubpixelOrder::Vbgr)
    );
    match rendering.antialiasing {
        Some(Antialiasing::None) => Some(TextRenderingMode::Grayscale),
        Some(Antialiasing::Subpixel) => Some(TextRenderingMode::Subpixel),
        _ if lcd_order => Some(TextRenderingMode::Subpixel),
        Some(Antialiasing::Grayscale) => Some(TextRenderingMode::Grayscale),
        _ => None,
    }
}

/// The accessibility preferences a 0.8.0 theme was resolved for, as 0.7.2's
/// (docs/archive/v0.8.0-spec.md §5, the table of homes: `reduce_motion` is a motion
/// other than `Full`, `high_contrast` a contrast other than `Normal`).
fn accessibility_of(r: &ResolvedTheme) -> AccessibilityPreferences {
    let ctx = &r.context;
    let mut prefs = AccessibilityPreferences::DEFAULT.clone();
    prefs.text_scaling_factor = ctx.text_scale;
    prefs.reduce_motion = ctx.motion != MotionPreference::Full;
    prefs.high_contrast = ctx.contrast != Contrast::Normal;
    prefs.reduce_transparency = ctx.reduced_transparency;
    prefs
}

/// Installs [`to_theme`] of `r` as gpui-component's global theme with the
/// native base-layer overrides, and keeps them installed across upstream
/// rebuilds.
///
/// 1. stores `r` under its scheme and the preferences of its context in
///    [`crate::NativeTheme`], dropping the other mode's stored variant when
///    another theme (one of a different display name) stored it;
/// 2. initialises gpui-component if its theme global is absent (upstream
///    requires `gpui_component::init` before any component use; calling it
///    here only when the global is missing means it runs at most once);
/// 3. writes the styled theme, keeping the application's own `notification`,
///    `list`, `sheet` and `motion` settings of the installed one, as
///    upstream's `Theme::change` does, and with the theme's caret blink as
///    `cursor_blink`, or the application's where the theme states none
///    (*The caret's blink* below); then installs a `ThemeConfig` for the *other*
///    stored variant (if any) under the same display name, so upstream's
///    `Theme::change` / `sync_system_appearance` reproduces native colours in
///    either mode, all but the ones step 8 restores;
/// 4. projects into gpui-base (`sync_base`);
/// 5. writes the native scrollbar geometry/colours and resize-handle colours
///    onto gpui-base ([`crate::toolkit::base_layer::apply_overrides`]);
/// 6. forwards a reduced-motion *request*: a motion other than `Full`
///    switches `App::reduce_motion` on if it is off; a later `Full` undoes
///    only that switch, never clears a flag the connector did not set, and
///    asks gpui-base (which reads the OS preference itself) to re-read the
///    system;
/// 7. installs the theme's [`tooltip_show_delay`] as gpui-base's
///    application-wide `TooltipDefaults` show delay, `timings.tooltip_linger_ms`
///    as their grace period and `tooltip.glides` as their move transition, and
///    the durations of `motion_tokens.fast` and `standard` as the styled
///    theme's `motion.duration_fast` and `duration_normal`, its curves,
///    springs and other durations as they are; of these, each value the theme
///    does not state is the application's again: the one installed before the
///    connector's first write, or set by the application since (the toolkits'
///    own where it set none); and installs the theme's text rendering as the `App`'s text rendering mode, or the
///    application's where the theme states none (*The text rendering*
///    below);
/// 8. installs, once per `App`, the observer that, whenever upstream rebuilds
///    the theme (a `Theme::change` or `sync_system_appearance` mode switch among
///    them), restores the 12 base-palette colours a `ThemeConfig` cannot carry
///    (`red` … `cyan_light`, private in `ThemeConfigColors`); restores
///    `list_active` and `table_active`, with their tokens, where each holds
///    what gpui-component's alpha cap made of the stored variant's colour (0.2,
///    a colour the config states included, gpui-component 0.13.0
///    src/theme/schema.rs:1057-1067; since 0.13.0 a `selection` the config
///    states is kept as given, `:1069-1079`), through `Theme::update`, which
///    keeps the tokens in step and ends in `sync_base`; restores step 5; and installs step 7's timings for the mode then current;
///    together with one deferred repeat for the update that installs it (the
///    subscription activates only at the end of that update's effect flush);
/// 9. registers the plugin of gpui-base's `Root` that, in every window whose
///    `Root` is made after it, turns gpui-component's focus band on for a focus
///    that followed a key press and off after a click, where the theme says the
///    platform shows its ring for keyboard focus only
///    (`focus_ring.trigger`); on any other theme it writes
///    nothing. Registering it again replaces its factory, so a window mounts
///    it once (gpui-base 0.10.0 `src/root.rs`, `Root::register_plugin`);
/// 10. refreshes every window so the change paints at once.
///
/// Call `gpui_component::init` (or `gpui_kit::init`) *before* `apply`: an
/// `init` afterwards switches the theme to light mode (the stored light
/// variant, or upstream's light constants when none is stored) and sets
/// gpui-component's scroll bar mode from the platform (`Hover` on Linux), in
/// place of the one `apply` chose. An `apply` of a theme whose other scheme
/// is not stored (none was, or another theme's was, which step 1 drops)
/// leaves the other mode's config at `ThemeConfig::default()`, a light config
/// with no colours and an empty name. Upstream's `apply_config` takes the mode
/// from the config and stores it in that mode's slot (gpui-component
/// src/theme/schema.rs:1088-1092, :1135), so a `Theme::change` to the
/// unstored mode shows upstream's built-in `ThemeColor::light()` constants,
/// in light mode. Where the stored variant is the light one, a change to dark
/// therefore leaves the window light and replaces the theme's light config
/// with the empty one: a later change back to light shows upstream's
/// constants too, while the base palette, scrollbars, resize handles and
/// step 7's timings still follow the stored light variant (`selection`,
/// `list_active` and `table_active` keep upstream's constants: they hold no
/// cap of the light variant's colours), until the next `apply`. Call `apply`
/// once per scheme, the theme resolved for each, to store both and avoid
/// this.
///
/// Reduced motion: a flag that is already on is left to whoever switched it on
/// — gpui-base following the OS, or the application. While the connector's own
/// request stands, gpui-base discards OS readings, including the Linux
/// portal's first answer if `apply` ran before it arrived; once the request is
/// withdrawn, macOS and Windows are re-read at once and Linux follows again
/// from the portal's next change signal. gpui-base decides by value, not by
/// provenance, so an application flag that happens to equal gpui-base's own
/// last reading is replaced when the OS reading changes. An application with a
/// setting of its own calls [`crate::set_motion_preference`], whose choice
/// this keeps; gpui-base's `set_reduce_motion_preference` protects a choice
/// from gpui-base's own readings, not from the connector's request, which
/// switches the flag on over an `Allow` made there.
///
/// The caret's blink: where the theme states one (`caret.blink_on_ms`,
/// `blink_off_ms`, `blink_timeout_ms`), `cursor_blink` is
/// `CursorBlink::steady()` for a `blink_off_ms` of 0, else
/// `CursorBlink::blinking` with each phase half of the two durations together
/// (gpui-base blinks in equal phases, so the rate stays the platform's and the
/// share of the cycle the caret is shown does not), with the time-out, where
/// stated, as its idle time-out. Where the theme states none, the
/// application's blink comes back: the one installed before the connector's
/// first write, or set by the application since (gpui-component's 500 ms,
/// without a time-out, where it set none). It is told apart by value, as the
/// tooltip delay is: an application blink equal to the one the connector last
/// wrote is taken for the connector's, and a later theme without a blink then
/// brings back the application's earlier one. Nothing else writes it: a mode
/// switch through `Theme::change` or `sync_system_appearance` keeps the blink
/// of the variant `apply` installed, and [`crate::apply_accessibility`]
/// leaves it.
///
/// The text rendering: where the theme states one (`typography.rendering`,
/// the preset's own or a reader's: KDE's from `kdeglobals`), an LCD
/// subpixel order or subpixel antialiasing is gpui's `Subpixel` mode, and
/// greyscale antialiasing, or antialiasing off, is `Grayscale`
/// (`App::set_text_rendering_mode`, one mode for every window of the `App`).
/// gpui has no mode without antialiasing, so antialiasing off keeps smoothed
/// edges, without LCD colour; it obeys no hinting, and the subpixel order is
/// the platform's, the mode only switches LCD on or off. Where the theme
/// states none, the application's mode comes back: the one set before the
/// connector's first write, or by the application since (gpui's
/// `PlatformDefault` where it set none), told apart by value as the blink
/// is. A mode switch through `Theme::change` keeps it.
///
/// The theme carries the context it was resolved for, so no accessibility
/// preferences are passed: reduced motion is requested where its motion is
/// other than `Full`, and [`crate::NativeTheme::accessibility`] holds the
/// context as 0.7.2's preferences. Text scaling and reduced transparency are
/// in the resolved values already; to follow a change of the context,
/// resolve the theme again and call `apply` with it.
/// [`crate::apply_accessibility`] stores the preferences it is given and
/// forwards their reduced motion, but rebuilds no 0.8.0 theme.
/// [`crate::NativeTheme::resolved`] returns the stored theme. `r` is
/// cloned once.
///
/// Where the application installed a `icons::WidgetIcons` handle (feature
/// `svg-rasterize`), it tells the handle the theme's icon set and the icon
/// theme of its scheme, so gpui-component's widgets draw the theme's icons;
/// told one scheme, the handle keeps the other scheme's icon theme while the
/// set stays the same.
///
/// On Linux and FreeBSD, with feature `system-fonts` and official GPUI,
/// which draws a variable font file at its default weight alone: where the
/// system has the interface's family as such a file, its bold weight and the
/// theme's own are made from it and handed to gpui (`TextSystem::add_fonts`),
/// once for each in the application's life.
///
/// # Errors
///
/// [`Unmapped`] where the theme leaves a value the connector installs
/// unstated, or states it in a form gpui cannot take; nothing is installed
/// then.
pub fn apply(r: &ResolvedTheme, cx: &mut App) -> Mapped<()> {
    let theme = to_theme(r)?;
    let installed = Box::new(Installed::of(r, &theme)?);
    let (light, dark) = if r.is_dark() {
        (None, Some(installed))
    } else {
        (Some(installed), None)
    };
    #[cfg(all(
        any(target_os = "linux", target_os = "freebsd"),
        feature = "system-fonts",
        not(feature = "gpui-fast")
    ))]
    crate::bold_faces::provide(r, cx);
    crate::apply_inner(theme, light, dark, &accessibility_of(r), cx);
    #[cfg(feature = "svg-rasterize")]
    crate::icons::tell_installed(r, cx);
    Ok(())
}

// ---------------------------------------------------------------------------
// The crate root's accessors, each read at its home in the table of homes
// ---------------------------------------------------------------------------

/// Whether the window's background lightness is
/// below 0.5 (`colors.window.background`). [`ResolvedTheme::is_dark`] gives
/// the scheme the theme was resolved for.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no window background.
pub fn is_dark_resolved(r: &ResolvedTheme) -> Mapped<bool> {
    let background = stated(r.colors.window.background, "colors.window.background")?;
    Ok(hsla(background).l < 0.5)
}

/// The border width (`layout.border_width`).
#[must_use]
pub fn border_line_width(r: &ResolvedTheme) -> f32 {
    r.layout.border_width
}

/// The whole widget's fade on top of its
/// disabled colours (`colors.disabled_opacity`); 1.0 where the platform dims
/// by colour alone.
#[must_use]
pub fn disabled_opacity(r: &ResolvedTheme) -> f32 {
    r.colors.disabled_opacity
}

/// The share of the text colour already folded
/// into every stated border colour (`layout.border_opacity`).
#[must_use]
pub fn border_opacity(r: &ResolvedTheme) -> f32 {
    r.layout.border_opacity
}

/// Whether drop shadows are enabled
/// (`layout.shadow_enabled`).
#[must_use]
pub fn border_shadow_enabled(r: &ResolvedTheme) -> bool {
    r.layout.shadow_enabled
}

/// The per-context icon sizes (`icons.sizes`), each
/// `None` where the theme states none.
#[must_use]
pub fn icon_sizes(r: &ResolvedTheme) -> &IconSizes {
    &r.icons.sizes
}

/// The stated colour of `icon` as an icon of one colour is painted: in its
/// grey where the icon states `Grayscale`, as stated where it states
/// `Lightened` (the lightened colour already), at the icon's opacity.
pub(crate) fn icon_color(icon: &native_theme::IconStyle) -> Hsla {
    painted_in(icon, icon.color, true)
}

/// What an icon of one colour is painted in where `icon` states no colour
/// and it takes `colour`, its label's: in the grey of it where the icon
/// states `Grayscale`, lightened where it states `Lightened`, at the icon's
/// opacity.
#[cfg(feature = "widgets")]
pub(crate) fn at_icon_opacity(icon: &native_theme::IconStyle, colour: Hsla) -> Hsla {
    let gpui::Rgba { r, g, b, a } = colour.to_rgb();
    painted_in(icon, Color::new(r, g, b, a), false)
}

/// `colour` as `icon` paints it, `stated` where it is the icon's own: its
/// grey under `Grayscale`, lightened under `Lightened` where it is not
/// stated, its alpha times the icon's opacity where that is stated.
fn painted_in(icon: &native_theme::IconStyle, colour: Color, stated: bool) -> Hsla {
    use native_theme::{IconRenderingMode, IconStated, icons};
    let mode = icon
        .stated
        .contains(IconStated::RENDERING_MODE)
        .then_some(icon.rendering_mode);
    let painted = hsla(match mode {
        Some(IconRenderingMode::Grayscale) => icons::gray(colour),
        Some(IconRenderingMode::Lightened) if !stated => icons::lightened(colour),
        _ => colour,
    });
    if icon.stated.contains(IconStated::OPACITY) && icon.opacity.is_finite() {
        painted.opacity(icon.opacity)
    } else {
        painted
    }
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

/// The four text roles 0.7.2 names, in the body's
/// family, colour and slant where a role states none.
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

/// The line height multiplier
/// (`typography.line_height_multiplier`).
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

/// The body text's CSS weight
/// (`typography.body.weight`).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no body weight.
pub fn font_weight(r: &ResolvedTheme) -> Mapped<u16> {
    text_weight(&r.typography.body, "typography.body.weight")
}

/// The body text's weight and slant (`typography.body.weight`, `.style`)
/// for a window's root, which gpui-component's own `Root` sets neither of:
/// a text in the window that sets none of its own takes them. A property the
/// theme leaves unstated is not set, so it stays the toolkit's.
///
/// [`apply`] applies it at every render of gpui-base's `Root` through the
/// connector's root plugin, so it follows a theme change in every window,
/// and a `Root`'s own style, refined after the plugins', still wins
/// (gpui-base `src/root.rs`, `Root::render`). It is for an application that
/// installs through [`to_theme`] without `apply`, or styles a `Root` made
/// before the first `apply`.
///
/// # Errors
///
/// [`Unmapped`] where the body's slant is one gpui has none for.
pub fn root_text(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let body = &r.typography.body;
    let mut style = StyleRefinement::default();
    if body.stated.contains(TextStated::WEIGHT) {
        style.text.font_weight = Some(gpui::FontWeight(f32::from(body.weight)));
    }
    if body.stated.contains(TextStated::STYLE) {
        style.text.font_style =
            Some(font_style(body.style).ok_or(Unmapped("typography.body.style"))?);
    }
    Ok(style)
}

/// Where the theme gives no body text a label can take its size and weight
/// from, the home it leaves unstated, `typography.body.size_px` or
/// `typography.body.weight`; `None` where it states both.
#[must_use]
pub fn body_text_unmapped(r: &ResolvedTheme) -> Option<Unmapped> {
    if !r.typography.body.stated.contains(TextStated::SIZE_PX) {
        return Some(Unmapped("typography.body.size_px"));
    }
    font_weight(r).err()
}

/// The lines of `r` gpui-component's own controls do not draw: each part the
/// [`geometry`] and [`variants`] builders style one of them from whose stroke
/// has sides of their own that [`Stroke::prevailing`] does not reduce to one
/// line, by its home, at rest and in each state a rule states it for. Such a
/// control has a border of one colour and keeps its own line there
/// (`macos-monterey`'s push button and pop-up button with more contrast,
/// measured/macos-rows.md MAC-60.27); the `widgets`, which draw a line side
/// by side, draw it. Empty where every line is one.
#[must_use]
pub fn lines_unmapped(r: &ResolvedTheme) -> Vec<Unmapped> {
    const REST: WidgetState = WidgetState::NONE;
    let (button, flat) = (&r.button, |state| {
        r.button.body(ButtonQuery::flat().state(state))
    });
    let chosen_off = WidgetState::DISABLED | WidgetState::CHECKED;
    let segment_off = WidgetState::DISABLED | WidgetState::SELECTED;
    let rest = [
        (button.body(REST), "button.body(NONE).stroke.color"),
        (r.input.field(REST), "input.field(NONE).stroke.color"),
        (
            r.combo_box.field(REST),
            "combo_box.field(NONE).stroke.color",
        ),
        (r.list.container(REST), "list.container(NONE).stroke.color"),
        (r.card.container(REST), "card.container(NONE).stroke.color"),
        (
            r.group_box.container(REST),
            "group_box.container(NONE).stroke.color",
        ),
        (
            r.expander.container(REST),
            "expander.container(NONE).stroke.color",
        ),
        (r.tag.container(REST), "tag.container(NONE).stroke.color"),
        (r.popover.panel.clone(), "popover.panel.stroke.color"),
        (r.dialog.panel.clone(), "dialog.panel.stroke.color"),
        (r.tooltip.panel.clone(), "tooltip.panel.stroke.color"),
        (
            r.calendar.container.clone(),
            "calendar.container.stroke.color",
        ),
        (r.rich_text.code.clone(), "rich_text.code.stroke.color"),
        (r.rich_text.quote.clone(), "rich_text.quote.stroke.color"),
    ];
    let ruled = [
        (
            button.body(WidgetState::DEFAULT),
            "button.body(DEFAULT).stroke.color",
        ),
        (
            button.body(WidgetState::HOVER),
            "button.body(HOVER).stroke.color",
        ),
        (
            button.body(WidgetState::CHECKED),
            "button.body(CHECKED).stroke.color",
        ),
        (
            button.body(WidgetState::DISABLED),
            "button.body(DISABLED).stroke.color",
        ),
        (
            button.body(chosen_off),
            "button.body(DISABLED|CHECKED).stroke.color",
        ),
        (
            flat(WidgetState::HOVER),
            "button.body(HOVER; variant=Flat).stroke.color",
        ),
        (
            flat(WidgetState::CHECKED),
            "button.body(CHECKED; variant=Flat).stroke.color",
        ),
        (
            r.toolbar.button(WidgetState::HOVER),
            "toolbar.button(HOVER).stroke.color",
        ),
        (
            r.toolbar.button(WidgetState::CHECKED),
            "toolbar.button(CHECKED).stroke.color",
        ),
        (
            r.segmented_control.segment(WidgetState::SELECTED),
            "segmented_control.segment(SELECTED).stroke.color",
        ),
        (
            r.segmented_control.segment(segment_off),
            "segmented_control.segment(DISABLED|SELECTED).stroke.color",
        ),
        (
            r.input.field(WidgetState::DISABLED),
            "input.field(DISABLED).stroke.color",
        ),
    ];
    let ruled = ruled
        .into_iter()
        .filter(|(part, _)| part.from_state.contains(PartStated::STROKE));
    rest.into_iter()
        .chain(ruled)
        .filter(|(part, _)| part.stated.contains(PartStated::STROKE) && drawn_line(part).is_none())
        .map(|(_, home)| Unmapped(home))
        .collect()
}

/// The monospace text's CSS weight
/// (`typography.monospace.weight`).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no monospace weight.
pub fn mono_font_weight(r: &ResolvedTheme) -> Mapped<u16> {
    text_weight(&r.typography.monospace, "typography.monospace.weight")
}

/// Which end of a dialog's button row its
/// primary button sits at (`dialog.button_order`).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no order.
pub fn dialog_button_order(r: &ResolvedTheme) -> Mapped<DialogButtonOrder> {
    stated(r.dialog.button_order, "dialog.button_order")
}

/// The gap between a dialog's buttons, in
/// logical pixels (`dialog.button_gap`).
#[must_use]
pub fn dialog_button_gap(r: &ResolvedTheme) -> f32 {
    r.dialog.button_gap
}

/// The vertical scroll bar's groove width,
/// in logical pixels (`scrollbar.track(NONE; orientation=Vertical)
/// .min_size[0]`); where the theme states none, gpui-base's own (gpui-base
/// 1.0.0 `src/scrollbar.rs:22`, `WIDTH`, 16).
///
/// # Errors
///
/// None since 0.8.3: a theme that states no groove width gets gpui-base's.
pub fn scrollbar_groove_width(r: &ResolvedTheme) -> Mapped<f32> {
    let vertical = StyleQuery::<()>::new(WidgetState::NONE).orientation(Orientation::Vertical);
    Ok(r.scrollbar.track(vertical).min_size[0]
        .unwrap_or(crate::toolkit::base_layer::UPSTREAM_TRACK_WIDTH))
}

/// The text colour of selected content
/// (`colors.selection.foreground`).
#[must_use]
pub fn selection_text_color(r: &ResolvedTheme) -> Color {
    r.colors.selection.foreground
}

/// The selection's fill in a view
/// without the focus (`colors.selection.unfocused_background`).
///
/// # Errors
///
/// [`Unmapped`] where the theme states none.
pub fn selection_inactive_background(r: &ResolvedTheme) -> Mapped<Color> {
    stated(
        r.colors.selection.unfocused_background,
        "colors.selection.unfocused_background",
    )
}

/// The text colour over the
/// selection of a view without the focus
/// (`colors.selection.unfocused_foreground`).
///
/// # Errors
///
/// [`Unmapped`] where the theme states none.
pub fn selection_inactive_text_color(r: &ResolvedTheme) -> Mapped<Color> {
    stated(
        r.colors.selection.unfocused_foreground,
        "colors.selection.unfocused_foreground",
    )
}

/// A part's fill where a rule states it for the queried state, as a colour
/// of the model; `None` where none does. A fill stated as none is
/// transparent, and a layered paint gives its fallback colour (0.8.0 spec §10,
/// rule 2).
fn state_fill_color(part: &PartStyle, home: &'static str) -> Mapped<Option<Color>> {
    if !part.from_state.contains(PartStated::FILL) {
        return Ok(None);
    }
    fill_color_of(part).map(Some).ok_or(Unmapped(home))
}

/// The fill of a hovered
/// column-header section, where a rule states one (`list.header(HOVER)
/// .fill`); `None` where none does.
///
/// # Errors
///
/// [`Unmapped`] where the fill is stated as a layered paint with no
/// fallback colour.
pub fn list_header_hover_background(r: &ResolvedTheme) -> Mapped<Option<Color>> {
    state_fill_color(
        &r.list.header(WidgetState::HOVER),
        "list.header(HOVER).fill",
    )
}

/// The fill of a pressed
/// column-header section, where a rule states one (`list.header(PRESSED)
/// .fill`); `None` where none does.
///
/// # Errors
///
/// [`Unmapped`] where the fill is stated as a layered paint with no
/// fallback colour.
pub fn list_header_active_background(r: &ResolvedTheme) -> Mapped<Option<Color>> {
    state_fill_color(
        &r.list.header(WidgetState::PRESSED),
        "list.header(PRESSED).fill",
    )
}

/// The text colour of disabled elements
/// (`colors.disabled_text`).
#[must_use]
pub fn disabled_text_color(r: &ResolvedTheme) -> Color {
    r.colors.disabled_text
}

/// The focus ring's stroke width, in logical
/// pixels (`focus_ring.stroke.width`); 0 where the ring has no stroke.
///
/// # Errors
///
/// [`Unmapped`] where the ring's stroke is per side.
pub fn focus_ring_width(r: &ResolvedTheme) -> Mapped<f32> {
    match &r.focus_ring.stroke {
        Stroke::None => Ok(0.0),
        Stroke::Uniform { width, .. } => Ok(*width),
        _ => Err(Unmapped("focus_ring.stroke.width")),
    }
}

/// The gap between an element's edge and its
/// focus ring (`focus_ring.offset`).
#[must_use]
pub fn focus_ring_offset(r: &ResolvedTheme) -> f32 {
    r.focus_ring.offset
}

/// The delay between the pointer coming to
/// rest on an element and its tooltip showing (`timings.tooltip_show_ms`);
/// `None` where the theme states none.
#[must_use]
pub fn tooltip_show_delay(r: &ResolvedTheme) -> Option<Duration> {
    r.timings.tooltip_show_ms.map(millis)
}

pub(crate) fn millis(ms: u32) -> Duration {
    Duration::from_millis(u64::from(ms))
}

/// The scroll bar's values for gpui-base.
pub(crate) fn scrollbar_geometry(r: &ResolvedTheme) -> Mapped<ScrollbarGeometry> {
    let s = &r.scrollbar;
    let vertical = StyleQuery::<()>::new(WidgetState::NONE).orientation(Orientation::Vertical);
    // The theme states the side at the view's edge alone, the left one right
    // to left.
    let [_, right, _, left] =
        stated_margin_of(&s.thumb(vertical), ["scrollbar.thumb(NONE).margin"; 4])?;
    Ok(geometry_of(&ScrollbarSource {
        groove_width: s.track(vertical).min_size[0],
        thumb_width: s.thumb(vertical).min_size[0],
        thumb_margin: right.or(left),
        corner_radius: radius_of(&s.thumb(vertical)).unwrap_or(r.layout.corner_radius),
        min_thumb_length: s.min_thumb_length,
        track: fill(&s.track(WidgetState::NONE), "scrollbar.track(NONE).fill")?,
        border: hsla(stated(r.colors.window.border, "colors.window.border")?),
        thumb: thumb_at_rest(r)?,
        thumb_hover: fill(&s.thumb(WidgetState::HOVER), "scrollbar.thumb(HOVER).fill")?,
        thumb_active: state_fill_of(
            &s.thumb(WidgetState::PRESSED),
            "scrollbar.thumb(PRESSED).fill",
        )?,
    }))
}

/// The resize handles' colours for gpui-base: the splitter's handle at rest
/// and under the pointer, whose fill a theme without a rule for `HOVER`
/// keeps from rest.
pub(crate) fn resizable_theme(r: &ResolvedTheme) -> Mapped<ResizableTheme> {
    let s = &r.splitter;
    Ok(resizable_theme_of(
        fill(&s.handle(WidgetState::NONE), "splitter.handle(NONE).fill")?,
        fill(&s.handle(WidgetState::HOVER), "splitter.handle(HOVER).fill")?,
    ))
}

/// `part`'s margin, top, right, bottom, left, 0 on a side the theme leaves
/// unstated.
///
/// # Errors
///
/// [`Unmapped`], naming the side by `homes`, where the theme states a side
/// that is not a finite length of 0 or more.
#[cfg(feature = "widgets")]
pub(crate) fn margin_of(part: &PartStyle, homes: [&'static str; 4]) -> Mapped<[f32; 4]> {
    let [top, right, bottom, left] = homes;
    let m = &part.margin;
    let side = |bit: PartStated, v: f32, home: &'static str| {
        if !part.stated.contains(bit) {
            return Ok(0.0);
        }
        if v.is_finite() && v >= 0.0 {
            Ok(v)
        } else {
            Err(Unmapped(home))
        }
    };
    Ok([
        side(PartStated::MARGIN_TOP, m.top, top)?,
        side(PartStated::MARGIN_RIGHT, m.right, right)?,
        side(PartStated::MARGIN_BOTTOM, m.bottom, bottom)?,
        side(PartStated::MARGIN_LEFT, m.left, left)?,
    ])
}

/// `part`'s margin, top, right, bottom, left, `None` on a side the theme
/// leaves unstated: for a refinement, which sets the stated sides alone.
///
/// # Errors
///
/// [`Unmapped`], naming the side by `homes`, where the theme states a side
/// that is not a finite length of 0 or more.
pub(crate) fn stated_margin_of(
    part: &PartStyle,
    homes: [&'static str; 4],
) -> Mapped<[Option<f32>; 4]> {
    let [top, right, bottom, left] = homes;
    let m = &part.margin;
    let side = |bit: PartStated, v: f32, home: &'static str| {
        if !part.stated.contains(bit) {
            return Ok(None);
        }
        if v.is_finite() && v >= 0.0 {
            Ok(Some(v))
        } else {
            Err(Unmapped(home))
        }
    };
    Ok([
        side(PartStated::MARGIN_TOP, m.top, top)?,
        side(PartStated::MARGIN_RIGHT, m.right, right)?,
        side(PartStated::MARGIN_BOTTOM, m.bottom, bottom)?,
        side(PartStated::MARGIN_LEFT, m.left, left)?,
    ])
}

/// A toolbar's button's room round its frame, `toolbar.button(NONE).margin`,
/// top, right, bottom, left, `None` on a side the theme leaves unstated:
/// part of the button, as Qt counts a tool button's margin in its size
/// (kde-more.md K149).
///
/// # Errors
///
/// [`Unmapped`], naming the side, where the theme states a side that is
/// not a finite length of 0 or more.
pub(crate) fn tool_margin(r: &ResolvedTheme) -> Mapped<[Option<f32>; 4]> {
    stated_margin_of(
        &r.toolbar.button(WidgetState::NONE),
        [
            "toolbar.button(NONE).margin.top",
            "toolbar.button(NONE).margin.right",
            "toolbar.button(NONE).margin.bottom",
            "toolbar.button(NONE).margin.left",
        ],
    )
}

#[cfg(test)]
mod tests {
    use gpui::{StyleRefinement, Styled as _};
    use native_theme::StrokeAlign;

    use super::*;

    const RED: Color = Color::rgb(1.0, 0.0, 0.0);
    const GREEN: Color = Color::rgb(0.0, 1.0, 0.0);
    const BLUE: Color = Color::rgb(0.0, 0.0, 1.0);

    /// A part whose fill is `c`, stated, and from a state rule where
    /// `for_state`.
    fn filled(c: Color, for_state: bool) -> PartStyle {
        let mut part = PartStyle::default();
        part.fill = Paint::Solid(c);
        part.stated = PartStated::FILL;
        if for_state {
            part.from_state = PartStated::FILL;
        }
        part
    }

    /// 0.8.0 spec §10 rule 2, for every fill read: a fill stated as none is
    /// transparent, a layered paint its fallback colour -- the top opaque
    /// layer's -- and one with no colour to fall back on (gradients only) is
    /// the home lacked; an unstated fill is none of these.
    #[test]
    fn a_none_fill_is_transparent_and_a_layered_one_its_fallback() -> Mapped<()> {
        use native_theme::{BlendMode, PaintLayer};

        let painted = |paint: Paint, for_state: bool| {
            let mut part = filled(RED, for_state);
            part.fill = paint;
            part
        };
        let solid = |color| PaintLayer::Solid {
            color,
            blend: BlendMode::Normal,
        };
        let layered = Paint::layers(vec![solid(GREEN), solid(BLUE)]);
        let gradient = Paint::layers(vec![PaintLayer::LinearGradient {
            angle_deg: 90.0,
            stops: Vec::new().into(),
            blend: BlendMode::Normal,
        }]);
        let transparent = hsla(Color::TRANSPARENT);

        assert_eq!(fill(&painted(Paint::None, false), "none")?, transparent);
        assert_eq!(
            fill(&painted(layered.clone(), false), "layered")?,
            hsla(BLUE)
        );
        assert_eq!(
            fill(&painted(gradient.clone(), false), "gradient"),
            Err(Unmapped("gradient"))
        );
        assert_eq!(
            state_fill_of(&painted(Paint::None, true), "none")?,
            Some(transparent)
        );
        assert_eq!(
            state_fill_of(&painted(layered.clone(), true), "layered")?,
            Some(hsla(BLUE))
        );
        assert_eq!(
            state_fill_of(&painted(gradient, true), "gradient"),
            Err(Unmapped("gradient"))
        );
        assert_eq!(state_fill_of(&painted(Paint::None, false), "none")?, None);
        assert_eq!(
            fill_of(&painted(layered.clone(), false), "layered")?,
            Some(hsla(BLUE))
        );
        assert_eq!(
            state_fill_color(&painted(Paint::None, true), "none")?,
            Some(Color::TRANSPARENT)
        );
        assert_eq!(
            state_fill_color(&painted(layered, true), "layered")?,
            Some(BLUE)
        );
        let mut unstated = painted(Paint::None, false);
        unstated.stated = PartStated::default();
        assert_eq!(fill_of(&unstated, "unstated")?, None);
        assert_eq!(state_fill_of(&unstated, "unstated")?, None);
        Ok(())
    }

    /// A fill a theme states as layers that are all gradients has no single
    /// colour for gpui to paint: [`fill_of`] and [`state_fill_of`] report it
    /// `Unmapped` at the home they are given (0.8.0 spec §10, rule 4), not `None`,
    /// the unstated fill gpui-component's own takes, and so do the builders
    /// that read it.
    #[test]
    fn an_all_gradient_fill_is_unmapped() -> Result<(), serde_json::Error> {
        use native_theme::{
            BlendMode, ButtonRule, InputRule, PaintLayer, PartPatch, Preset, Theme, ThemeContext,
            ThemePatch, ToolbarRule,
        };

        let linear = PaintLayer::LinearGradient {
            angle_deg: 90.0,
            stops: Vec::new().into(),
            blend: BlendMode::Normal,
        };
        let radial = PaintLayer::RadialGradient {
            center: [0.5, 0.5],
            radius: 1.0,
            stops: Vec::new().into(),
            blend: BlendMode::Normal,
        };
        let solid = PaintLayer::Solid {
            color: RED,
            blend: BlendMode::Normal,
        };
        let gradient = Paint::layers(vec![linear.clone()]);
        let fill = PartPatch::new().fill(gradient);
        let patch = ThemePatch::new()
            .button(ButtonRule::new().body(fill.clone()))
            .button(ButtonRule::new().states(WidgetState::HOVER).body(fill))
            .toolbar(
                ToolbarRule::new()
                    .bar(PartPatch::new().fill(Paint::layers(vec![linear.clone(), radial]))),
            )
            .input(
                InputRule::new().field(PartPatch::new().fill(Paint::layers(vec![solid, linear]))),
            );
        let r = Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        assert_eq!(
            fill_of(&r.button.body(WidgetState::NONE), "at rest"),
            Err(Unmapped("at rest"))
        );
        assert_eq!(
            state_fill_of(&r.button.body(WidgetState::HOVER), "hovered"),
            Err(Unmapped("hovered"))
        );
        assert_eq!(
            fill_of(&r.toolbar.bar(WidgetState::NONE), "two gradients"),
            Err(Unmapped("two gradients"))
        );
        assert_eq!(
            fill_of(
                &r.input.field(WidgetState::NONE),
                "a solid under a gradient"
            ),
            Ok(Some(hsla(RED)))
        );
        assert!(to_theme(&r).is_err());
        let found = unpaintable_fills(&serde_json::to_value(&r)?);
        assert_eq!(
            found.len(),
            3,
            "the walk of no_bundled_preset_states_a_fill_gpui_cannot_paint does not find the \
             planted gradients, one layer and two, and only them: {found:#?}"
        );
        assert!(
            found.iter().any(|path| path.starts_with(".toolbar.")),
            "the walk misses the fill of two gradient layers: {found:#?}"
        );
        Ok(())
    }

    /// The paths of the fills in `v`, a resolved theme's serialised form,
    /// that are stated as layers with no solid or material layer, which
    /// have no single colour for gpui to paint (`Paint::fallback_color`):
    /// a fill's value is a colour or `"none"`, one layer's map (its `kind`)
    /// or an array of layers; a map without a `kind` is a part named
    /// `fill`, walked into.
    fn unpaintable_fills(v: &serde_json::Value) -> Vec<String> {
        fn walk(v: &serde_json::Value, path: &str, out: &mut Vec<String>) {
            let has_colour = |layers: &[serde_json::Value]| {
                layers.iter().any(|layer| {
                    matches!(
                        layer.get("kind").and_then(serde_json::Value::as_str),
                        Some("solid" | "material")
                    )
                })
            };
            match v {
                serde_json::Value::Object(map) => {
                    for (key, child) in map {
                        let at = format!("{path}.{key}");
                        if key == "fill" {
                            let layers = match child {
                                serde_json::Value::Array(layers) => Some(layers.as_slice()),
                                serde_json::Value::Object(layer) if layer.contains_key("kind") => {
                                    Some(std::slice::from_ref(child))
                                }
                                _ => None,
                            };
                            if layers.is_some_and(|layers| !has_colour(layers)) {
                                out.push(at.clone());
                            }
                        }
                        walk(child, &at, out);
                    }
                }
                serde_json::Value::Array(items) => {
                    for (ix, item) in items.iter().enumerate() {
                        walk(item, &format!("{path}[{ix}]"), out);
                    }
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        walk(v, "", &mut out);
        out
    }

    /// No bundled preset, light or dark, in an active or an inactive
    /// window, at normal or high contrast, with transparency reduced or not
    /// (the showcase's preferences), states a fill as layers that are all
    /// gradients, on any part but those whose frame paints them
    /// (`frame_filled`), at rest or by a state rule: where one did,
    /// [`fill_of`] and [`state_fill_of`], the readers the connector and the
    /// showcase take every other fill through, would be `Unmapped` there and
    /// the widget gpui-component's own. Every fill the resolved theme states
    /// is read off its serialised form (the golden snapshots'), each part's
    /// base and rules; [`an_all_gradient_fill_is_unmapped`] proves the walk
    /// finds a planted one.
    #[test]
    fn no_bundled_preset_states_a_fill_gpui_cannot_paint() -> Result<(), serde_json::Error> {
        use native_theme::{Preset, Theme, ThemeContext};
        // The controls macos-monterey fills in gradients, painted by a
        // `PartFrame`, which each of their fills is asked of.
        let frame_filled = [
            ".checkbox.indicator.",
            ".radio.indicator.",
            ".switch.track.",
        ];
        #[cfg(feature = "widgets")]
        let frames_refuse = |r: &ResolvedTheme| {
            let flags = [
                WidgetState::HOVER,
                WidgetState::PRESSED,
                WidgetState::CHECKED,
                WidgetState::INDETERMINATE,
                WidgetState::DISABLED,
                WidgetState::UNFOCUSED_VIEW,
            ];
            let mut refused = Vec::new();
            for bits in 0..1_usize << flags.len() {
                let state = flags
                    .iter()
                    .enumerate()
                    .filter(|(ix, _)| (bits >> ix) & 1 == 1)
                    .fold(WidgetState::NONE, |state, (_, flag)| state | *flag);
                for (home, part) in [
                    ("checkbox.indicator", r.checkbox.indicator(state)),
                    ("radio.indicator", r.radio.indicator(state)),
                    ("switch.track", r.switch.track(state)),
                ] {
                    if matches!(part.fill, Paint::Complex(_))
                        && crate::widgets::PartFrame::new(&part, home).is_err()
                    {
                        refused.push(format!("{home}({state:?}).fill, by its frame"));
                    }
                }
            }
            refused
        };
        #[cfg(not(feature = "widgets"))]
        let frames_refuse = |_: &ResolvedTheme| Vec::<String>::new();
        let mut unpaintable = Vec::new();
        for preset in Preset::ALL {
            for mut ctx in [ThemeContext::light(), ThemeContext::dark()] {
                for active in [true, false] {
                    for contrast in [Contrast::Normal, Contrast::High] {
                        for reduced in [false, true] {
                            ctx.window_active = active;
                            ctx.contrast = contrast;
                            ctx.reduced_transparency = reduced;
                            let r = Theme::preset(*preset).resolve(&ctx);
                            let at = format!(
                                "{preset:?} {:?}, active {active}, {contrast:?} contrast, \
                                 reduced transparency {reduced}",
                                ctx.scheme
                            );
                            unpaintable.extend(
                                unpaintable_fills(&serde_json::to_value(&r)?)
                                    .into_iter()
                                    .filter(|fill| {
                                        !frame_filled.iter().any(|part| fill.starts_with(part))
                                    })
                                    .chain(frames_refuse(&r))
                                    .map(|fill| format!("{at}: {fill}")),
                            );
                        }
                    }
                }
            }
        }
        assert!(unpaintable.is_empty(), "{unpaintable:#?}");
        Ok(())
    }

    /// `button.body(PRESSED).fill`: the pressed body's fill without a rule
    /// for the state is unset, so [`button_pressed_fill`] takes
    /// gpui-component's own treatment.
    #[test]
    fn a_pressed_button_fill_without_a_state_rule_is_unset() -> Mapped<()> {
        assert_eq!(state_fill_of(&filled(RED, false), "pressed")?, None);
        assert_eq!(
            state_fill_of(&filled(RED, true), "pressed")?,
            Some(hsla(RED))
        );
        Ok(())
    }

    /// `scrollbar.thumb(PRESSED).fill`: without a rule for the state the
    /// pressed thumb is the hovered one, 0.7.2's fallback.
    #[test]
    fn a_pressed_thumb_without_a_state_rule_falls_back_to_the_hover_colour() -> Mapped<()> {
        let source = |pressed: &PartStyle| -> Mapped<ScrollbarSource> {
            Ok(ScrollbarSource {
                groove_width: Some(10.0),
                thumb_width: Some(6.0),
                thumb_margin: None,
                corner_radius: 3.0,
                min_thumb_length: 20.0,
                track: hsla(BLUE),
                border: hsla(BLUE),
                thumb: hsla(BLUE),
                thumb_hover: hsla(GREEN),
                thumb_active: state_fill_of(pressed, "scrollbar.thumb(PRESSED).fill")?,
            })
        };
        let unset = geometry_of(&source(&filled(RED, false))?);
        assert_eq!(unset.thumb_active, hsla(GREEN));
        let stated = geometry_of(&source(&filled(RED, true))?);
        assert_eq!(stated.thumb_active, hsla(RED));
        Ok(())
    }

    /// 0.8.0 spec §10 rule 0 for the thumb at rest: its fill where stated, else
    /// gpui-component's own `scrollbar_thumb`, in each scheme; a fill
    /// stated in a form gpui cannot paint is the home lacked.
    #[test]
    fn an_unstated_rest_thumb_is_gpui_components_own() -> Mapped<()> {
        let mut unstated = filled(RED, false);
        unstated.stated = PartStated::default();
        for upstream in [ThemeColor::light(), ThemeColor::dark()] {
            assert_eq!(
                rest_thumb_fill(&unstated, &upstream)?,
                upstream.scrollbar_thumb
            );
            assert_eq!(rest_thumb_fill(&filled(RED, false), &upstream)?, hsla(RED));
        }
        let mut gradient = filled(RED, false);
        gradient.fill = Paint::layers(vec![native_theme::PaintLayer::LinearGradient {
            angle_deg: 90.0,
            stops: Vec::new().into(),
            blend: native_theme::BlendMode::Normal,
        }]);
        assert_eq!(
            rest_thumb_fill(&gradient, &ThemeColor::light()),
            Err(Unmapped("scrollbar.thumb(UNFOCUSED_VIEW).fill"))
        );
        Ok(())
    }

    /// The 0.7.2 helper, `geometry::button_checked_from`, stands in for an
    /// unset checked label or fill with the pressed one, and with neither
    /// pair sets nothing; `state_text_color` gives a colour only where its
    /// `from_state` bit says a rule for the state wrote it, not where the
    /// colour is stated at rest alone.
    #[test]
    fn the_checked_helper_falls_back_on_the_pressed_pair_and_a_state_colour_needs_its_rule()
    -> Mapped<()> {
        assert_eq!(
            crate::toolkit::geometry::button_checked_from(None, None, None, None),
            StyleRefinement::default()
        );
        let mut label = TextStyle::default();
        label.color = RED;
        label.stated = TextStated::COLOR;
        assert_eq!(state_text_color(&label, "checked label")?, None);
        let checked = crate::toolkit::geometry::button_checked_from(
            state_text_color(&label, "checked label")?,
            Some(hsla(GREEN)),
            state_fill_of(&filled(RED, false), "checked body")?,
            state_fill_of(&filled(BLUE, true), "pressed body")?,
        );
        assert_eq!(
            checked,
            StyleRefinement::default()
                .text_color(hsla(GREEN))
                .bg(hsla(BLUE))
        );
        label.from_state = TextStated::COLOR;
        assert_eq!(state_text_color(&label, "checked label")?, Some(hsla(RED)));
        Ok(())
    }

    /// A part stroked in `color`, `width` wide, aligned `align`, stated.
    fn stroked(width: f32, color: Color, align: StrokeAlign) -> PartStyle {
        let mut part = PartStyle::default();
        part.stroke = Stroke::uniform_aligned(width, color, align);
        part.stated = PartStated::STROKE;
        part
    }

    /// A stroke inside the fill's edge: gpui's own extent, the stated
    /// colour and width, opaque or translucent.
    #[test]
    fn an_inside_stroke_is_drawn_as_stated() -> Mapped<()> {
        for color in [RED, RED.with_alpha(0.25)] {
            let part = stroked(1.0, color, StrokeAlign::Inside);
            assert_eq!(stroke_color(&part, "inside")?, hsla(color));
            assert_eq!(stroke_width(&part, "inside")?, 1.0);
        }
        Ok(())
    }

    /// A stroke centred on the fill's edge: exact from the stated colour
    /// where opaque; translucent, the stated colour over gpui's whole fill,
    /// the limit the README records.
    #[test]
    fn a_centred_stroke_is_drawn_in_its_stated_colour() -> Mapped<()> {
        for color in [GREEN, GREEN.with_alpha(0.2)] {
            let part = stroked(1.001, color, StrokeAlign::Center);
            assert_eq!(stroke_color(&part, "center")?, hsla(color));
            assert_eq!(stroke_width(&part, "center")?, 1.001);
        }
        Ok(())
    }

    /// A stroke around the fill: as the centred one.
    #[test]
    fn an_outside_stroke_is_drawn_in_its_stated_colour() -> Mapped<()> {
        for color in [BLUE, BLUE.with_alpha(0.5)] {
            let part = stroked(2.0, color, StrokeAlign::Outside);
            assert_eq!(stroke_color(&part, "outside")?, hsla(color));
            assert_eq!(stroke_width(&part, "outside")?, 2.0);
        }
        Ok(())
    }

    /// An unstated stroke stays unmapped in every alignment, and a stated
    /// absent one is no width, its colour transparent.
    #[test]
    fn an_unstated_stroke_is_unmapped_in_every_alignment() {
        for align in [
            StrokeAlign::Inside,
            StrokeAlign::Center,
            StrokeAlign::Outside,
        ] {
            let mut part = stroked(1.0, RED, align);
            part.stated = PartStated::default();
            assert_eq!(stroke_color(&part, "home"), Err(Unmapped("home")));
            assert_eq!(stroke_width(&part, "home"), Err(Unmapped("home")));
        }
        let mut none = PartStyle::default();
        none.stated = PartStated::STROKE;
        assert_eq!(stroke_width(&none, "home"), Ok(0.0));
        assert_eq!(stroke_color(&none, "home"), Ok(hsla(Color::TRANSPARENT)));
    }

    /// `shadows_of`: unstated, none, the toolkit's own stays; stated as
    /// none, an empty list; two layers, turned round, the blur halved, the
    /// offsets, spread, colour and insetness kept. Test data, no platform's
    /// value.
    #[test]
    fn shadows_of_turns_the_list_round_and_halves_the_blur() {
        use native_theme::ShadowLayer;
        let mut part = PartStyle::default();
        assert_eq!(shadows_of(&part), None);
        part.stated = PartStated::SHADOWS;
        assert_eq!(shadows_of(&part), Some(Vec::new()));
        let layer = |offset_y, blur, spread, color, inset| ShadowLayer {
            offset_x: 0.5,
            offset_y,
            blur,
            spread,
            color,
            inset,
        };
        part.shadows = Some(std::sync::Arc::from([
            layer(2.0, 10.0, -2.0, RED, false),
            layer(5.0, 4.0, 1.0, GREEN, true),
        ]));
        let expected = |offset_y, sigma, spread, color, inset| {
            let shadow = gpui::BoxShadow::new(px(0.5), px(offset_y), hsla(color))
                .blur_radius(px(sigma))
                .spread_radius(px(spread));
            if inset { shadow.inset() } else { shadow }
        };
        assert_eq!(
            shadows_of(&part),
            Some(vec![
                expected(5.0, 2.0, 1.0, GREEN, true),
                expected(2.0, 5.0, -2.0, RED, false),
            ])
        );
    }

    /// 0.8.0 spec §10 rule 2, for every stroke colour a builder or a colour token
    /// reads: a stroke stated as none is transparent, no line; one stroke its
    /// colour; the home lacked an unstated stroke or one per side not reduced.
    #[test]
    fn a_none_stroke_is_transparent() -> Mapped<()> {
        let mut none = PartStyle::default();
        none.stated = PartStated::STROKE;
        assert_eq!(stroke_color(&none, "home")?, hsla(Color::TRANSPARENT));
        assert_eq!(stroke_color_of(&none), None);
        assert_eq!(state_stroke_color(&none, "home"), None);
        assert_eq!(state_stroke_color_of(&none), None);
        none.from_state = PartStated::STROKE;
        assert_eq!(
            state_stroke_color(&none, "home"),
            Some(hsla(Color::TRANSPARENT))
        );
        assert_eq!(state_stroke_color_of(&none), Some(hsla(Color::TRANSPARENT)));
        let part = stroked(1.0, RED, StrokeAlign::Inside);
        assert_eq!(stroke_color(&part, "home")?, hsla(RED));
        let mut unstated = part.clone();
        unstated.stated = PartStated::default();
        assert_eq!(stroke_color(&unstated, "home"), Err(Unmapped("home")));
        Ok(())
    }

    /// A theme that states the field's and the sidebar's strokes as none
    /// installs: gpui-component's `input` and `sidebar_border` tokens are
    /// transparent, where they took kde-breeze's stated lines before the
    /// patch.
    #[test]
    fn a_theme_stroking_its_field_as_none_maps_whole() -> Mapped<()> {
        use native_theme::{
            InputRule, PartPatch, Preset, Scheme, SidebarRule, Theme, ThemeContext, ThemePatch,
        };
        let mut r = Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::default().with_scheme(Scheme::Light));
        let before = widget_colors(&r)?;
        let clear = hsla(Color::TRANSPARENT);
        assert!(
            before.input != clear && before.sidebar_border != clear,
            "kde-breeze light's field or sidebar is edged in no colour, so the test could not tell the patch's effect"
        );
        r.apply_patch(
            &ThemePatch::new()
                .input(InputRule::new().field(PartPatch::new().stroke(Stroke::None)))
                .sidebar(SidebarRule::new().container(PartPatch::new().stroke(Stroke::None))),
        );
        let after = widget_colors(&r)?;
        assert_eq!(after.input, clear);
        assert_eq!(after.sidebar_border, clear);
        to_theme(&r).map(|_| ())
    }

    /// Where a theme states no line of its field or its status bar,
    /// gpui-component's tokens for them are the theme's
    /// `colors.window.border`, as gpui-component's own reading of a theme
    /// gives them its `border`, not its default theme's grey: under
    /// material-3, which states no line of its status bar (it installed
    /// #e5e5e5 light and #262626 dark), and whose field is given a line on
    /// one edge alone, which the token cannot hold.
    #[test]
    fn an_unstated_line_is_the_themes_border() -> Mapped<()> {
        use native_theme::{
            InputRule, PartPatch, Preset, Scheme, StrokeSide, Theme, ThemeContext, ThemePatch,
        };
        let edge = |width: f32, paint: Paint| StrokeSide { width, paint };
        let bottom = Stroke::sides(
            edge(0.0, Paint::None),
            edge(0.0, Paint::None),
            edge(1.0, Paint::Solid(RED)),
            edge(0.0, Paint::None),
            StrokeAlign::Inside,
        );
        for scheme in [Scheme::Light, Scheme::Dark] {
            let mut r = Theme::preset(Preset::Material3)
                .resolve(&ThemeContext::default().with_scheme(scheme));
            assert!(
                !r.status_bar.bar.stated.contains(PartStated::STROKE),
                "precondition: material-3 states no status bar stroke"
            );
            r.apply_patch(
                &ThemePatch::new()
                    .input(InputRule::new().field(PartPatch::new().stroke(bottom.clone()))),
            );
            let border = hsla(stated(r.colors.window.border, "colors.window.border")?);
            assert_ne!(
                border,
                upstream_colors(&r).border,
                "{scheme:?}: the default theme's grey could not be told"
            );
            let colors = widget_colors(&r)?;
            assert_eq!(
                [colors.input, colors.status_bar_border],
                [border; 2],
                "{scheme:?}: input, status_bar_border"
            );
        }
        Ok(())
    }

    /// `button.body(HOVER).stroke.color`: without a rule for `HOVER` it is unset,
    /// and no bordered button is built.
    #[test]
    fn a_hover_stroke_without_a_state_rule_is_unset() -> Mapped<()> {
        let mut hovered = PartStyle::default();
        hovered.stroke = Stroke::uniform(1.0, RED);
        hovered.stated = PartStated::STROKE;
        assert_eq!(state_stroke_color(&hovered, "hover"), None);
        hovered.from_state = PartStated::STROKE;
        assert_eq!(state_stroke_color(&hovered, "hover"), Some(hsla(RED)));
        Ok(())
    }

    /// A per-side stroke 1 wide, `edges` on the right and the left and
    /// `RED` on the top, `bottom` on the bottom.
    fn per_side(edges: Color, bottom: Color) -> Stroke {
        use native_theme::StrokeSide;
        let side = |color| StrokeSide {
            width: 1.0,
            paint: Paint::Solid(color),
        };
        Stroke::sides(
            side(RED),
            side(edges),
            side(bottom),
            side(edges),
            StrokeAlign::Inside,
        )
    }

    /// A button body's stroke stated 3 + 1 is drawn as the uniform stroke
    /// of the three sides' colour (0.8.0 spec §10, rule 2): on every preset and
    /// scheme the button builder and the theme's colours are what a uniform
    /// stroke of that colour, width and alignment gives, and the part reads
    /// give that colour and width; a 2 + 2 leaves gpui-component's own line
    /// (0.8.3 spec, the gpui part, G1's first step).
    #[test]
    fn a_three_and_one_stroke_draws_as_its_prevailing_colour() -> Mapped<()> {
        use native_theme::{ButtonRule, PartPatch, Preset, Theme, ThemeContext, ThemePatch};

        for preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let resolve = |stroke| {
                    Theme::preset(*preset)
                        .with_patch(
                            ThemePatch::new()
                                .button(ButtonRule::new().body(PartPatch::new().stroke(stroke))),
                        )
                        .resolve(&ctx)
                };
                let reduced = resolve(per_side(RED, GREEN));
                let uniform = resolve(Stroke::uniform_aligned(1.0, RED, StrokeAlign::Inside));
                let at = format!("{preset:?} {:?}", ctx.scheme);
                assert_eq!(
                    builders::button(&reduced),
                    builders::button(&uniform),
                    "{at}"
                );
                assert_eq!(
                    format!("{:?}", theme_color(&reduced)),
                    format!("{:?}", theme_color(&uniform)),
                    "{at}"
                );
                let part = reduced.button.body(WidgetState::NONE);
                assert_eq!(stroke_color_of(&part), Some(hsla(RED)), "{at}");
                assert_eq!(stroke_width_of(&part), Some(1.0), "{at}");
                let unreduced = resolve(per_side(GREEN, RED));
                let built = builders::button(&unreduced)?;
                assert_eq!(
                    (built.border_widths.top, built.border_color),
                    (None, None),
                    "{at}: gpui-component's own line stays"
                );
                assert_eq!(
                    stroke_width_of(&unreduced.button.body(WidgetState::NONE)),
                    None,
                    "{at}"
                );
            }
        }
        Ok(())
    }

    /// A control whose frame draws side by side takes sides in colours of
    /// their own where two opposite ones are one line, with their colour for
    /// the round corners; a line of one colour has none of them, and sides no
    /// frame draws are refused. Without the mend the first is refused, as by
    /// `control_line`.
    #[cfg(feature = "widgets")]
    #[test]
    fn a_frames_line_holds_each_sides_colour() -> Mapped<()> {
        let part = |stroke| {
            let mut part = PartStyle::default();
            part.stroke = stroke;
            part.stated = PartStated::STROKE;
            part
        };
        let three = part(per_side(GREEN, BLUE));
        assert_eq!(control_line(&three, "line"), Err(Unmapped("line")));
        let line = frame_line(&three, "line")?;
        assert_eq!((line.color, line.widths), (hsla(GREEN), [1.0; 4]));
        assert_eq!(line.colors, Some([RED, GREEN, BLUE, GREEN].map(hsla)));

        let one = frame_line(&part(per_side(RED, RED)), "line")?;
        assert_eq!((one.color, one.colors), (hsla(RED), None));

        // The fourth side of three of one colour keeps its own.
        let fourth = frame_line(&part(per_side(RED, GREEN)), "line")?;
        assert_eq!(fourth.color, hsla(RED));
        assert_eq!(fourth.colors, Some([RED, RED, GREEN, RED].map(hsla)));

        let side = |color| native_theme::StrokeSide {
            width: 1.0,
            paint: Paint::Solid(color),
        };
        let corner = Stroke::sides(
            side(RED),
            side(RED),
            side(GREEN),
            side(GREEN),
            StrokeAlign::Inside,
        );
        assert_eq!(frame_line(&part(corner), "line"), Err(Unmapped("line")));
        Ok(())
    }

    /// The lines gpui-component's one border colour cannot draw are named at
    /// their homes (`macos-monterey`'s push button and pop-up button with
    /// more contrast, measured/macos-rows.md MAC-60.27), and the builders map
    /// the preset nevertheless; a line of one colour is not named.
    #[test]
    fn lines_of_sides_of_their_own_are_named() {
        use native_theme::{ButtonRule, PartPatch, Preset, Theme, ThemeContext, ThemePatch};

        let ctx = ThemeContext::light().with_contrast(Contrast::Increased);
        let r = Theme::preset(Preset::MacosMonterey).resolve(&ctx);
        let named = lines_unmapped(&r);
        for home in [
            "button.body(NONE).stroke.color",
            "combo_box.field(NONE).stroke.color",
        ] {
            assert!(named.contains(&Unmapped(home)), "{home}: {named:?}");
        }
        assert!(builders::button(&r).is_ok());

        let body = Unmapped("button.body(NONE).stroke.color");
        for (stroke, lacks) in [
            (per_side(GREEN, RED), true),
            (per_side(RED, GREEN), false),
            (per_side(RED, RED), false),
        ] {
            let r = Theme::preset(Preset::KdeBreeze)
                .with_patch(
                    ThemePatch::new()
                        .button(ButtonRule::new().body(PartPatch::new().stroke(stroke))),
                )
                .resolve(&ThemeContext::light());
            assert_eq!(lines_unmapped(&r).contains(&body), lacks);
        }
    }

    /// 0.8.0 spec §6, step 2, on the macOS presets, whose push button draws
    /// nothing on hover (the hovered fill is the rest fill): in both schemes
    /// the filled buttons' hovered slots are the rest fill and their pressed
    /// slots the stated pressed fill, translucent ones included, never the
    /// state's fill composited over the rest fill.
    #[test]
    fn a_hovered_macos_button_is_filled_as_at_rest() -> Mapped<()> {
        use native_theme::{Preset, Scheme, Theme, ThemeContext};
        let mut layered_would_differ = 0;
        for preset in [
            Preset::MacosMonterey,
            Preset::MacosTahoe,
            Preset::MacosGoldenGate,
        ] {
            for scheme in [Scheme::Light, Scheme::Dark] {
                let r = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
                let b = &r.button;
                let rest = fill(&b.body(WidgetState::NONE), "button.body(NONE).fill")?;
                let pressed = state_fill_of(&b.body(WidgetState::PRESSED), "button.body(PRESSED)")?
                    .ok_or(Unmapped("button.body(PRESSED).fill, for the state"))?;
                if crate::colors::over(rest, rest) != rest {
                    layered_would_differ += 1;
                }
                let tc = theme_color(&r)?;
                assert_eq!(
                    [tc.button, tc.button_hover, tc.button_secondary_hover],
                    [rest; 3],
                    "{preset:?} {scheme:?}"
                );
                assert_eq!(
                    [tc.button_active, tc.button_secondary_active],
                    [pressed; 2],
                    "{preset:?} {scheme:?}"
                );
            }
        }
        assert!(
            layered_would_differ > 0,
            "no macOS scheme's rest fill is translucent, so the test cannot tell a whole fill from a layered one"
        );
        Ok(())
    }

    /// 0.8.0 spec §10 rule 0 for a hovered menu item: its fill and label where a
    /// rule states them for `HOVER`, else gpui-component's own `accent` and
    /// `accent_foreground`, not the item at rest; a patched theme's stated
    /// hover reaches `accent`.
    #[test]
    fn an_unstated_menu_hover_is_gpui_components_own() -> Mapped<()> {
        use native_theme::{MenuRule, PartPatch, Preset, Scheme, Theme, ThemeContext, ThemePatch};
        let upstream = hsla(BLUE);
        assert_eq!(
            state_fill_or(&filled(GREEN, false), "item", upstream)?,
            upstream
        );
        assert_eq!(
            state_fill_or(&filled(GREEN, true), "item", upstream)?,
            hsla(GREEN)
        );
        let mut label = TextStyle::default();
        label.color = GREEN;
        label.stated = TextStated::COLOR;
        let unfilled = filled(GREEN, false);
        assert_eq!(
            menu_hover_label(&unfilled, &label, &label, upstream)?,
            upstream
        );
        label.from_state = TextStated::COLOR;
        assert_eq!(
            menu_hover_label(&unfilled, &label, &label, upstream)?,
            hsla(GREEN)
        );

        for scheme in [Scheme::Light, Scheme::Dark] {
            let mut r = Theme::preset(Preset::KdeBreeze)
                .resolve(&ThemeContext::default().with_scheme(scheme));
            r.apply_patch(
                &ThemePatch::new().menu(
                    MenuRule::new()
                        .states(WidgetState::HOVER)
                        .item(PartPatch::new().fill(Paint::Solid(RED))),
                ),
            );
            assert_eq!(widget_colors(&r)?.menu_hover_bg, hsla(RED), "{scheme:?}");
            assert_eq!(theme_color(&r)?.accent, hsla(RED), "{scheme:?}");
        }
        Ok(())
    }

    /// 0.8.0 spec §10 rule 0a for a hovered menu item's label: a label is chosen
    /// for the fill it lies on, so where a rule states the item's fill for
    /// `HOVER` and none its label, the label is the one at rest, not
    /// gpui-component's `accent_foreground`, which goes with its own `accent`
    /// fill; a stated label is taken as stated, and with neither stated the
    /// label is gpui-component's own.
    #[test]
    fn a_stated_menu_hover_fill_keeps_the_label_at_rest() -> Mapped<()> {
        let upstream = hsla(BLUE);
        let mut rest = TextStyle::default();
        rest.color = GREEN;
        rest.stated = TextStated::COLOR;
        let unstated = rest.clone();
        let mut stated = rest.clone();
        stated.color = RED;
        stated.from_state = TextStated::COLOR;
        let fill = filled(RED, true);
        let own = filled(RED, false);
        assert_eq!(
            menu_hover_label(&fill, &unstated, &rest, upstream)?,
            hsla(GREEN)
        );
        assert_eq!(
            menu_hover_label(&fill, &stated, &rest, upstream)?,
            hsla(RED)
        );
        assert_eq!(
            menu_hover_label(&own, &unstated, &rest, upstream)?,
            upstream
        );
        Ok(())
    }

    /// 0.8.0 spec §10 rule 0 for a hovered push button: its fill where a rule
    /// states it for `HOVER`, else gpui-component's own `secondary_hover`
    /// where its theme turns a button on hover, else the button at rest; a
    /// patched theme's stated hover reaches `secondary_hover` and the
    /// button's hovered slots.
    #[test]
    fn an_unstated_button_hover_is_gpui_components_own() -> Mapped<()> {
        use native_theme::{
            ButtonRule, PartPatch, Preset, Scheme, Theme, ThemeContext, ThemePatch,
        };
        let rest = hsla(GREEN);
        let mut turning = *ThemeColor::light();
        turning.secondary = hsla(RED);
        turning.secondary_hover = hsla(BLUE);
        let mut keeping = turning;
        keeping.secondary_hover = keeping.secondary;
        let unstated = filled(GREEN, false);
        assert_eq!(button_hover_fill(&unstated, rest, &turning)?, hsla(BLUE));
        assert_eq!(button_hover_fill(&unstated, rest, &keeping)?, rest);
        let stated = filled(RED, true);
        for upstream in [&turning, &keeping] {
            assert_eq!(button_hover_fill(&stated, rest, upstream)?, hsla(RED));
        }

        for scheme in [Scheme::Light, Scheme::Dark] {
            let mut r = Theme::preset(Preset::KdeBreeze)
                .resolve(&ThemeContext::default().with_scheme(scheme));
            r.apply_patch(
                &ThemePatch::new().button(
                    ButtonRule::new()
                        .states(WidgetState::HOVER)
                        .body(PartPatch::new().fill(Paint::Solid(BLUE))),
                ),
            );
            assert_eq!(slice_colors(&r)?.button_hover_bg, hsla(BLUE), "{scheme:?}");
            let tc = theme_color(&r)?;
            assert_eq!(tc.secondary_hover, hsla(BLUE), "{scheme:?}");
            assert_eq!(tc.button_hover, hsla(BLUE), "{scheme:?}");
        }
        Ok(())
    }

    /// 0.8.0 spec §10 rule 0 for a pressed push button: its fill where a rule
    /// states it for `PRESSED`, else gpui-component's own `secondary_active`
    /// where its theme turns a button pressed, else the button at rest, not
    /// the connector's darkening of the rest fill. Every preset states its
    /// push button's pressed fill, so none reaches the unstated case; on any
    /// that would, the pressed slots are gpui-component's own, and a patched
    /// theme's stated pressed fill reaches them.
    #[test]
    fn an_unstated_button_press_is_gpui_components_own() -> Mapped<()> {
        use native_theme::{
            ButtonRule, PartPatch, Preset, Scheme, Theme, ThemeContext, ThemePatch,
        };
        let rest = hsla(GREEN);
        let mut turning = *ThemeColor::light();
        turning.secondary = hsla(RED);
        turning.secondary_active = hsla(BLUE);
        let mut keeping = turning;
        keeping.secondary_active = keeping.secondary;
        let unstated = filled(GREEN, false);
        assert_eq!(
            button_pressed_fill(&unstated, rest, &turning)?,
            Some(hsla(BLUE))
        );
        assert_eq!(button_pressed_fill(&unstated, rest, &keeping)?, Some(rest));
        let stated = filled(RED, true);
        for upstream in [&turning, &keeping] {
            assert_eq!(
                button_pressed_fill(&stated, rest, upstream)?,
                Some(hsla(RED))
            );
        }

        for preset in Preset::ALL {
            for scheme in [Scheme::Light, Scheme::Dark] {
                let mut r =
                    Theme::preset(*preset).resolve(&ThemeContext::default().with_scheme(scheme));
                let b = &r.button;
                if state_fill_of(&b.body(WidgetState::PRESSED), "button.body(PRESSED).fill")?
                    .is_some()
                {
                    continue;
                }
                let rest = fill(&b.body(WidgetState::NONE), "button.body(NONE).fill")?;
                let upstream = upstream_colors(&r);
                let own = if upstream.secondary_active == upstream.secondary {
                    rest
                } else {
                    upstream.secondary_active
                };
                let tc = theme_color(&r)?;
                assert_eq!(
                    [tc.button_active, tc.button_secondary_active],
                    [own; 2],
                    "{preset:?} {scheme:?}"
                );
                r.apply_patch(
                    &ThemePatch::new().button(
                        ButtonRule::new()
                            .states(WidgetState::PRESSED)
                            .body(PartPatch::new().fill(Paint::Solid(BLUE))),
                    ),
                );
                let tc = theme_color(&r)?;
                assert_eq!(
                    [tc.button_active, tc.button_secondary_active],
                    [hsla(BLUE); 2],
                    "{preset:?} {scheme:?}"
                );
            }
        }
        Ok(())
    }

    /// The controls unfilled at rest read the flat button's hovered and
    /// pressed fills, `secondary_hover` and `secondary_active`: a flat rule
    /// reaches them and not the push button's slots; where no rule states
    /// the flat button's state, gpui-component's own (0.8.0 spec §10, rule 0).
    #[test]
    fn the_unfilled_controls_take_the_flat_buttons_states() -> Mapped<()> {
        use native_theme::{
            ButtonRule, ButtonVariant, PartPatch, Preset, Scheme, Theme, ThemeContext, ThemePatch,
        };
        for preset in Preset::ALL {
            for scheme in [Scheme::Light, Scheme::Dark] {
                let mut r =
                    Theme::preset(*preset).resolve(&ThemeContext::default().with_scheme(scheme));
                let b = &r.button;
                let upstream = upstream_colors(&r);
                let flat = ButtonQuery::flat();
                let tc = theme_color(&r)?;
                for (state, own, slot) in [
                    (
                        WidgetState::HOVER,
                        upstream.secondary_hover,
                        tc.secondary_hover,
                    ),
                    (
                        WidgetState::PRESSED,
                        upstream.secondary_active,
                        tc.secondary_active,
                    ),
                ] {
                    let stated = state_fill_of(&b.body(flat.state(state)), "flat")?;
                    assert_eq!(
                        slot,
                        stated.unwrap_or(own),
                        "{preset:?} {scheme:?} {state:?}"
                    );
                }
                let push = [tc.button_hover, tc.button_active];
                r.apply_patch(
                    &ThemePatch::new()
                        .button(
                            ButtonRule::new()
                                .variant(ButtonVariant::Flat)
                                .states(WidgetState::HOVER)
                                .body(PartPatch::new().fill(Paint::Solid(BLUE))),
                        )
                        .button(
                            ButtonRule::new()
                                .variant(ButtonVariant::Flat)
                                .states(WidgetState::PRESSED)
                                .body(PartPatch::new().fill(Paint::Solid(RED))),
                        ),
                );
                let tc = theme_color(&r)?;
                assert_eq!(
                    [tc.secondary_hover, tc.secondary_active],
                    [hsla(BLUE), hsla(RED)],
                    "{preset:?} {scheme:?}"
                );
                assert_eq!(
                    [tc.button_hover, tc.button_active],
                    push,
                    "{preset:?} {scheme:?}"
                );
            }
        }
        Ok(())
    }

    /// A hovered fill a rule states, opaque or translucent, is the hovered
    /// button's whole fill, over macos-tahoe light's translucent rest fill.
    #[test]
    fn a_stated_hover_fill_is_the_hovered_buttons_whole_fill() -> Mapped<()> {
        use native_theme::{
            ButtonRule, PartPatch, Preset, Scheme, Theme, ThemeContext, ThemePatch,
        };
        let mut r = Theme::preset(Preset::MacosTahoe)
            .resolve(&ThemeContext::default().with_scheme(Scheme::Light));
        let rest = fill(&r.button.body(WidgetState::NONE), "button.body(NONE).fill")?;
        assert!(
            rest.a < 1.0,
            "macos-tahoe light's button is opaque: {rest:?}"
        );
        for hover in [RED, BLUE.with_alpha(0.5)] {
            r.apply_patch(
                &ThemePatch::new().button(
                    ButtonRule::new()
                        .states(WidgetState::HOVER)
                        .body(PartPatch::new().fill(Paint::Solid(hover))),
                ),
            );
            let tc = theme_color(&r)?;
            assert_eq!(tc.button, rest);
            assert_eq!(
                [tc.button_hover, tc.button_secondary_hover],
                [hsla(hover); 2],
                "{hover:?}"
            );
        }
        Ok(())
    }

    /// Each form of a stated radius as the one-radius read takes it: a
    /// continuous curve drawn as the circular corner of its radius (0.8.0 spec §10,
    /// rule 2), a pill as gpui-component's full radius, per-corner radii where
    /// the four are one; per-corner radii that differ and a concentric radius,
    /// which needs the container's, not. On a patched theme a continuous
    /// button's geometry is the circular button's of the same radius.
    #[test]
    fn every_radius_form_is_read_as_gpui_rounds_it() -> Mapped<()> {
        use native_theme::{
            ButtonRule, CornerCurve, Corners, PartPatch, Preset, Theme, ThemeContext, ThemePatch,
        };

        let part = |radius: CornerRadius, curve: CornerCurve| {
            let mut part = PartStyle::default();
            part.corners = Corners { radius, curve };
            part.stated |= PartStated::CORNERS;
            part
        };
        let per_corner = |top_left, top_right, bottom_right, bottom_left| CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        };
        for curve in [CornerCurve::Circular, CornerCurve::Continuous] {
            let read = |radius| radius_of(&part(radius, curve));
            assert_eq!(read(CornerRadius::Uniform(4.0)), Some(4.0));
            assert_eq!(read(CornerRadius::None), Some(0.0));
            assert_eq!(read(CornerRadius::Pill), Some(PILL_RADIUS));
            assert_eq!(read(per_corner(3.0, 3.0, 3.0, 3.0)), Some(3.0));
            assert_eq!(read(per_corner(1.0, 2.0, 3.0, 4.0)), None);
            assert_eq!(
                read(CornerRadius::Concentric {
                    inset: 2.0,
                    min_radius: 1.0,
                }),
                None
            );
        }
        assert_eq!(
            radius(
                &part(per_corner(1.0, 2.0, 3.0, 4.0), CornerCurve::Circular),
                "h"
            )
            .err(),
            Some(Unmapped("h"))
        );

        let patched = |corners: Corners| {
            let mut r = Theme::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
            r.apply_patch(
                &ThemePatch::new()
                    .button(ButtonRule::new().body(PartPatch::new().corners(corners))),
            );
            r
        };
        let continuous = patched(Corners::continuous(4.0));
        assert_eq!(
            radius_of(&continuous.button.body(WidgetState::NONE)),
            Some(4.0)
        );
        assert_eq!(
            builders::button(&continuous)?,
            builders::button(&patched(Corners::uniform(4.0)))?
        );
        Ok(())
    }

    /// The bundled preset `preset` resolved for the scheme `is_dark`.
    fn resolved_preset(preset: native_theme::Preset, is_dark: bool) -> ResolvedTheme {
        use native_theme::{Theme, ThemeContext};
        let ctx = if is_dark {
            ThemeContext::dark()
        } else {
            ThemeContext::light()
        };
        Theme::preset(preset).resolve(&ctx)
    }

    #[test]
    fn to_theme_applies_font_and_geometry() -> Mapped<()> {
        use native_theme::Preset;
        for &preset in Preset::ALL {
            for is_dark in [false, true] {
                let r = resolved_preset(preset, is_dark);
                let at = format!("{preset:?}/{is_dark}");
                let theme = to_theme(&r)?;
                let (body, mono) = (&r.typography.body, &r.typography.monospace);
                assert_eq!(theme.font_family, font_family(&body.family), "{at}");
                assert_eq!(theme.font_size, gpui::px(body.size_px), "{at}");
                assert_eq!(theme.mono_font_family, font_family(&mono.family), "{at}");
                assert_eq!(theme.mono_font_size, gpui::px(mono.size_px), "{at}");
                assert_eq!(
                    theme.radius,
                    gpui::px(r.layout.corner_radius.max(0.0)),
                    "{at}"
                );
                assert_eq!(
                    theme.radius_lg,
                    gpui::px(r.layout.corner_radius_lg.max(0.0)),
                    "{at}"
                );
                let window = radius_of(&r.window.frame(WindowState::default()));
                assert!(
                    window.is_some(),
                    "{at}: the window frame states its corners"
                );
                assert_eq!(Some(theme.window_radius), window.map(gpui::px), "{at}");
                assert_eq!(theme.shadow, r.layout.shadow_enabled, "{at}");
            }
        }
        Ok(())
    }

    /// gpui-base's own bars show under the pointer on their strip where
    /// `scrollbar.reveal` says the pointer there shows a hidden bar, while the
    /// view scrolls under any other, and always where the bar does not hide.
    /// Without the reader each overlay bar is `Scrolling`.
    #[test]
    fn scrollbar_mode_follows_what_reveals_the_bar() -> Mapped<()> {
        use gpui_component::scroll::ScrollbarMode;
        use native_theme::{Preset, ScrollbarReveal};
        let mut r = resolved_preset(Preset::Adwaita, false);
        for (overlay, reveal, want) in [
            (true, None, ScrollbarMode::Scrolling),
            (
                true,
                Some(ScrollbarReveal::Scroll),
                ScrollbarMode::Scrolling,
            ),
            (
                true,
                Some(ScrollbarReveal::ScrollOrPointer),
                ScrollbarMode::Scrolling,
            ),
            (
                true,
                Some(ScrollbarReveal::ScrollOrBar),
                ScrollbarMode::Hover,
            ),
            (
                false,
                Some(ScrollbarReveal::ScrollOrBar),
                ScrollbarMode::Always,
            ),
        ] {
            r.scrollbar.overlay_mode = overlay;
            r.scrollbar.reveal = reveal;
            assert_eq!(to_theme(&r)?.scrollbar_mode, want, "{overlay} {reveal:?}");
        }
        Ok(())
    }

    // §8.3: scrollbar_mode set from overlay_mode
    #[test]
    fn scrollbar_mode_from_overlay_mode() -> Mapped<()> {
        use gpui_component::scroll::ScrollbarMode;
        use native_theme::Preset;
        let (mut overlay, mut fixed) = (Vec::new(), Vec::new());
        for &preset in Preset::ALL {
            for is_dark in [false, true] {
                let r = resolved_preset(preset, is_dark);
                let expected = if r.scrollbar.overlay_mode {
                    overlay.push(preset);
                    match r.scrollbar.reveal {
                        Some(native_theme::ScrollbarReveal::ScrollOrBar) => ScrollbarMode::Hover,
                        _ => ScrollbarMode::Scrolling,
                    }
                } else {
                    fixed.push(preset);
                    ScrollbarMode::Always
                };
                assert_eq!(
                    to_theme(&r)?.scrollbar_mode,
                    expected,
                    "{preset:?}/{is_dark}"
                );
            }
        }
        assert!(
            !overlay.is_empty() && !fixed.is_empty(),
            "the presets no longer state both overlay and fixed scroll bars \
             (overlay: {overlay:?})"
        );
        Ok(())
    }

    /// Issue 43/44: the highlight theme follows the scheme the theme was
    /// resolved in, a palette's locked scheme over the one requested
    /// included.
    #[test]
    fn highlight_theme_matches_is_dark() -> Mapped<()> {
        use native_theme::{Palette, Preset, Theme, ThemeContext};
        let mocha = Theme::preset(Preset::KdeBreeze)
            .with_palette(Palette::catppuccin_mocha())
            .resolve(&ThemeContext::light());
        assert!(mocha.is_dark(), "precondition");
        assert_eq!(
            to_theme(&mocha)?.highlight_theme.appearance,
            ThemeMode::Dark,
            "dark theme should use dark highlight"
        );
        let latte = Theme::preset(Preset::KdeBreeze)
            .with_palette(Palette::catppuccin_latte())
            .resolve(&ThemeContext::dark());
        assert!(!latte.is_dark(), "precondition");
        assert_eq!(
            to_theme(&latte)?.highlight_theme.appearance,
            ThemeMode::Light,
            "light theme should use light highlight"
        );
        Ok(())
    }

    /// The code editor takes the platform's field fill,
    /// `input.field(NONE).fill`, in every preset and scheme. Where that fill
    /// is translucent its gutter is the fill over the window
    /// (`window.frame(normal).fill`), opaque wherever the window is, so text
    /// scrolling under the gutter cannot show through it; where it is opaque
    /// the gutter is left unset, so upstream paints it in the editor's fill
    /// and halves it with the fill in a disabled editor. Both branches occur.
    #[test]
    fn the_code_editor_takes_the_platforms_field_fill() -> Mapped<()> {
        use native_theme::Preset;
        let (mut translucent, mut opaque) = (Vec::new(), Vec::new());
        for &preset in Preset::ALL {
            for is_dark in [false, true] {
                let r = resolved_preset(preset, is_dark);
                let at = format!("{preset:?}/{is_dark}");
                let theme = to_theme(&r)?;
                let window = fill(
                    &r.window.frame(WindowState::default()),
                    "window.frame(normal).fill",
                )?;
                let field = fill(&r.input.field(WidgetState::NONE), "input.field(NONE).fill")?;
                let style = &theme.highlight_theme.style;
                assert_eq!(
                    style.editor_background,
                    Some(field),
                    "{at}: the editor's fill"
                );
                let gutter = style.editor_gutter_background;
                if field.a < 1.0 {
                    assert_eq!(
                        gutter,
                        Some(crate::colors::over(window, field)),
                        "{at}: the gutter"
                    );
                    if window.a >= 1.0 {
                        assert_eq!(gutter.map(|g| g.a), Some(1.0), "{at}: a translucent gutter");
                    }
                    translucent.push(at);
                } else {
                    assert_eq!(gutter, None, "{at}: an opaque fill's gutter is set");
                    opaque.push(at);
                }
            }
        }
        assert!(
            !translucent.is_empty() && !opaque.is_empty(),
            "the presets no longer state both a translucent and an opaque field \
             fill, so one of the gutter's branches goes untested (translucent: \
             {translucent:?})"
        );
        Ok(())
    }

    /// §8.3 and D4: the band's switch.
    #[test]
    fn focus_ring_is_the_band_rule() -> Mapped<()> {
        use native_theme::Preset;
        for (preset, expected) in [
            (Preset::KdeBreeze, false),
            (Preset::Windows11, false),
            (Preset::Material3, false),
            (Preset::Adwaita, false),
            (Preset::Ios13, true),
        ] {
            let r = resolved_preset(preset, false);
            assert_eq!(to_theme(&r)?.focus_ring, expected, "{preset:?}");
        }
        Ok(())
    }

    #[test]
    fn tooltip_show_delay_is_the_stated_delay_or_none() {
        use native_theme::Preset;
        let breeze = resolved_preset(Preset::KdeBreeze, false);
        assert_eq!(breeze.timings.tooltip_show_ms, Some(700), "precondition");
        assert_eq!(
            tooltip_show_delay(&breeze),
            Some(Duration::from_millis(700))
        );
        let material = resolved_preset(Preset::Material3, false);
        assert_eq!(material.timings.tooltip_show_ms, Some(0), "precondition");
        assert_eq!(tooltip_show_delay(&material), Some(Duration::ZERO));
        let mut unstated = breeze;
        unstated.timings.tooltip_show_ms = None;
        assert_eq!(tooltip_show_delay(&unstated), None);
    }

    #[test]
    fn to_theme_sets_a_stated_blink_and_leaves_upstreams() -> Mapped<()> {
        use native_theme::Preset;
        let adwaita = resolved_preset(Preset::Adwaita, false);
        assert_eq!(
            to_theme(&adwaita)?.cursor_blink,
            CursorBlink::blinking(Duration::from_millis(600))
                .with_idle_timeout(Duration::from_millis(10000))
        );
        let mut unstated = adwaita;
        unstated.caret.blink_on_ms = None;
        unstated.caret.blink_off_ms = None;
        assert_eq!(to_theme(&unstated)?.cursor_blink, CursorBlink::default());
        Ok(())
    }

    /// Every bundled preset in both schemes, and kde-breeze under the
    /// catppuccin-mocha palette resolved for the dark scheme, each with its
    /// label.
    fn every_resolved() -> Vec<(String, ResolvedTheme)> {
        use native_theme::{Palette, Preset, Theme, ThemeContext};
        let mut all: Vec<(String, ResolvedTheme)> = Preset::ALL
            .iter()
            .flat_map(|&preset| {
                [false, true].map(|is_dark| {
                    (
                        format!("{preset:?}/{is_dark}"),
                        resolved_preset(preset, is_dark),
                    )
                })
            })
            .collect();
        all.push((
            String::from("KdeBreeze+catppuccin-mocha/true"),
            Theme::preset(Preset::KdeBreeze)
                .with_palette(Palette::catppuccin_mocha())
                .resolve(&ThemeContext::dark()),
        ));
        all
    }

    /// The styled theme's mode is the scheme the theme was resolved in: the
    /// one requested for every bundled preset, and a palette's locked scheme
    /// over the one requested, whose colours are those of that scheme.
    #[test]
    fn to_theme_takes_the_scheme_the_theme_was_resolved_in() -> Mapped<()> {
        use native_theme::{Palette, Preset, Theme, ThemeContext};
        for &preset in Preset::ALL {
            for is_dark in [false, true] {
                let r = resolved_preset(preset, is_dark);
                assert_eq!(r.is_dark(), is_dark, "{preset:?}/{is_dark}: precondition");
                assert_eq!(to_theme(&r)?.is_dark(), is_dark, "{preset:?}/{is_dark}");
            }
        }
        let latte = |ctx: &ThemeContext| {
            Theme::preset(Preset::KdeBreeze)
                .with_palette(Palette::catppuccin_latte())
                .resolve(ctx)
        };
        let asked_dark = to_theme(&latte(&ThemeContext::dark()))?;
        let asked_light = to_theme(&latte(&ThemeContext::light()))?;
        assert!(!asked_dark.is_dark());
        assert_eq!(asked_dark.background, asked_light.background);
        Ok(())
    }

    /// The font sizes are the theme's, which its text scale has scaled, in
    /// the styled theme and in the config of its mode, so `Theme::change`
    /// reproduces them.
    #[test]
    fn to_theme_takes_the_text_scaled_font_sizes() -> Mapped<()> {
        use native_theme::{Preset, Theme, ThemeContext};
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let unscaled = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx.with_text_scale(1.5));
            let (body, mono) = (&r.typography.body, &r.typography.monospace);
            assert_ne!(
                body.size_px, unscaled.typography.body.size_px,
                "precondition"
            );
            assert_ne!(
                mono.size_px, unscaled.typography.monospace.size_px,
                "precondition"
            );
            let theme = to_theme(&r)?;
            assert_eq!(theme.font_size, gpui::px(body.size_px));
            assert_eq!(theme.mono_font_size, gpui::px(mono.size_px));
            let config = if r.is_dark() {
                &theme.dark_theme
            } else {
                &theme.light_theme
            };
            assert_eq!(config.font_size, Some(body.size_px));
            assert_eq!(config.mono_font_size, Some(mono.size_px));
        }
        Ok(())
    }

    #[test]
    fn is_dark_resolved_matches_background() -> Mapped<()> {
        for (at, r) in every_resolved() {
            let background = stated(r.colors.window.background, "colors.window.background")?;
            assert_eq!(is_dark_resolved(&r)?, hsla(background).l < 0.5, "{at}");
        }
        Ok(())
    }

    #[test]
    fn defaults_field_helpers() {
        for (at, r) in every_resolved() {
            assert!(border_line_width(&r) >= 0.0, "{at}");
            assert!(disabled_opacity(&r) >= 0.0, "{at}");
            assert!(disabled_opacity(&r) <= 1.0, "{at}");
            assert!(border_opacity(&r) >= 0.0, "{at}");
        }
    }

    #[test]
    fn icon_sizes_helper() {
        for (at, r) in every_resolved() {
            let toolbar = icon_sizes(&r).toolbar;
            assert!(toolbar.is_some(), "{at}: the toolbar icon size is stated");
            assert!(toolbar.is_some_and(|size| size > 0.0), "{at}");
        }
    }

    #[test]
    fn text_scale_helper() {
        for (at, r) in every_resolved() {
            assert!(text_scale(&r).caption.size_px > 0.0, "{at}");
        }
    }

    #[test]
    fn font_weight_helper() -> Mapped<()> {
        for (at, r) in every_resolved() {
            assert!((100..=900).contains(&font_weight(&r)?), "{at}");
        }
        Ok(())
    }

    #[test]
    fn mono_font_weight_helper() -> Mapped<()> {
        for (at, r) in every_resolved() {
            assert!((100..=900).contains(&mono_font_weight(&r)?), "{at}");
        }
        Ok(())
    }

    #[test]
    fn dialog_button_order_helper() -> Mapped<()> {
        for (_, r) in every_resolved() {
            dialog_button_order(&r)?;
        }
        Ok(())
    }

    #[test]
    fn line_height_helper() {
        for (at, r) in every_resolved() {
            assert!(line_height(&r) > 0.0, "{at}");
        }
    }

    #[test]
    fn geometry_helpers() -> Mapped<()> {
        for (at, r) in every_resolved() {
            assert!(dialog_button_gap(&r) >= 0.0, "{at}");
            assert!(scrollbar_groove_width(&r)? > 0.0, "{at}");
        }
        Ok(())
    }

    #[test]
    fn selection_and_disabled_helpers() -> Mapped<()> {
        for (_, r) in every_resolved() {
            let _ = selection_text_color(&r);
            selection_inactive_background(&r)?;
            selection_inactive_text_color(&r)?;
            list_header_hover_background(&r)?;
            list_header_active_background(&r)?;
            let _ = disabled_text_color(&r);
        }
        Ok(())
    }

    /// The ring's width is never negative; its offset may be (inside the
    /// part, `FocusRing::offset`: adwaita's is negative), and is finite.
    #[test]
    fn focus_ring_helpers() -> Mapped<()> {
        let mut inside = Vec::new();
        for (at, r) in every_resolved() {
            assert!(focus_ring_width(&r)? >= 0.0, "{at}");
            let offset = focus_ring_offset(&r);
            assert!(offset.is_finite(), "{at}");
            if offset < 0.0 {
                inside.push(at);
            }
        }
        assert!(!inside.is_empty(), "no preset draws its ring inside");
        Ok(())
    }
}

// The segmented control's look (0.8.3 spec, the gpui part, G13), the look of
// a Toggle that is on and the contrast of a disabled text, declared here at
// the end: Widget Info's claims cite the lines above by number.
pub(crate) mod readable;
mod segmented;
pub(crate) mod toggles;

pub use segmented::{
    SEGMENT_HEIGHT, SEGMENT_LABEL_SIZE, SEGMENT_PADDING, SEGMENTED_TRACK_PADDING, SegmentedLook,
    segment_position,
};
