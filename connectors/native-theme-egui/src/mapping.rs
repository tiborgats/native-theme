//! The connector on the 0.8.0 model ([`native_theme`]): what the
//! connector hands to egui, computed from a
//! [`native_theme::ResolvedTheme`].
//!
//! Each function takes the 0.8.0 resolved theme, which is already scaled by
//! the text scale the theme was resolved for, so no preferences are passed;
//! and a value whose home the theme may leave unstated is returned as
//! [`Mapped`]: the value, or the [`Unmapped`] source it needs. Where the
//! theme states nothing for a value egui has one of its own for, egui's
//! stays (0.8.0 spec §10, rule 0). Each function's doc names the homes it reads.
//!
//! The part reads ([`fill_of`], [`stroke_color_of`], ...) give a part's
//! stated values as egui takes them, `None` where the theme states none,
//! for a reader that shows egui's own there; the fill reads ([`fill_of`],
//! [`state_fill_of`]) report a fill stated as layers without one colour,
//! a radial gradient's, as [`Unmapped`] at the home the reader names, and
//! give a linear gradient's halfway, which [`crate::part_box()`] draws.

pub(crate) mod build;
#[cfg(test)]
mod tests;

use std::fmt;
use std::time::Duration;

use egui::{Color32, FontId};
use native_theme::{
    ButtonInteraction, Contrast, CornerRadius, DialogButtonOrder, ExpanderWidget, FontStyle,
    ListKind, ListQuery, ListVariant, MotionPreference, Orientation, PartStated, PartStyle,
    RasterRule, ResolvedTheme, Scheme, Stroke, StyleQuery, TextStated, TextStyle, WidgetState,
    WindowState,
};

use crate::accessors::text_size_or_stock;
use crate::{Role, TextRole};

/// A theme property required by the connector that is either unstated in the
/// [`ResolvedTheme`] or stated in a form egui cannot represent (such as a
/// gradient-only fill or an irreducible per-side stroke).
///
/// [`home`](Self::home) names the query and property in the theme model (for
/// example `"typography.body.weight"`). Connectors report this error rather
/// than inventing a fallback value.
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
        write!(f, "the theme states no value egui can take at {}", self.0)
    }
}

impl std::error::Error for Unmapped {}

/// A mapped egui value, or the [`Unmapped`] theme property it required.
pub type Mapped<T> = Result<T, Unmapped>;

/// `v`, or `Unmapped(home)` where it is `None`.
pub(crate) fn stated<T>(v: Option<T>, home: &'static str) -> Mapped<T> {
    v.ok_or(Unmapped(home))
}

/// Convert a [`native_theme::Color`] to an [`egui::Color32`] (8-bit sRGB
/// channels with straight alpha premultiplied by egui).
#[must_use]
pub fn to_color32(c: native_theme::Color) -> Color32 {
    let [r, g, b, a] = c.to_srgb8();
    Color32::from_rgba_unmultiplied_const(r, g, b, a)
}

/// The colour reads every reader of this module and of [`build`] is built
/// on, in the model's own colour, each `None` where the theme states none;
/// a `state_*` read where a rule states the value for the queried state
/// (its `from_state` bit; the rule is for some flag of the query, not a
/// given one: 0.8.0 spec §2, `from_state`).
pub(crate) mod reads {
    use native_theme::{
        Color, IconStated, IconStyle, Paint, PartStated, PartStyle, Stroke, TextStated, TextStyle,
    };

    /// A part's fill, where stated: its one colour, transparent for a fill
    /// stated as none, and a layered paint's fallback colour (0.8.0 spec §10,
    /// rule 2), for linear gradients alone the colour halfway along them, which
    /// [`crate::part_box()`] lays the gradients over ([`crate::part_box::halfway`]);
    /// `None` for a layered paint with neither.
    pub(crate) fn fill(part: &PartStyle) -> Option<Color> {
        if !part.stated.contains(PartStated::FILL) {
            return None;
        }
        match &part.fill {
            Paint::None => Some(Color::TRANSPARENT),
            Paint::Solid(c) => Some(*c),
            paint @ Paint::Complex(_) => paint
                .fallback_color()
                .or_else(|| crate::part_box::halfway(paint)),
        }
    }

    /// A part's stroke colour, where stated as one stroke of one colour, in
    /// any alignment, a per-side stroke as [`Stroke::prevailing`] gives it
    /// (0.8.0 spec §10, rule 2); `None` for a per-side stroke it does not reduce.
    pub(crate) fn stroke(part: &PartStyle) -> Option<Color> {
        match &part.stroke.prevailing() {
            Stroke::Uniform { color, .. } if part.stated.contains(PartStated::STROKE) => {
                Some(*color)
            }
            _ => None,
        }
    }

    /// [`stroke`] where a rule states it for the queried state.
    pub(crate) fn state_stroke(part: &PartStyle) -> Option<Color> {
        part.from_state
            .contains(PartStated::STROKE)
            .then(|| stroke(part))
            .flatten()
    }

    /// A text style's colour, where stated.
    pub(crate) fn text(text: &TextStyle) -> Option<Color> {
        text.stated
            .contains(TextStated::COLOR)
            .then_some(text.color)
    }

    /// [`text`] where a rule states it for the queried state.
    pub(crate) fn state_text(t: &TextStyle) -> Option<Color> {
        t.from_state
            .contains(TextStated::COLOR)
            .then(|| text(t))
            .flatten()
    }

    /// An icon's colour, where stated.
    pub(crate) fn icon(icon: &IconStyle) -> Option<Color> {
        icon.stated
            .contains(IconStated::COLOR)
            .then_some(icon.color)
    }

    /// [`icon`] where a rule states it for the queried state.
    pub(crate) fn state_icon(i: &IconStyle) -> Option<Color> {
        i.from_state
            .contains(IconStated::COLOR)
            .then(|| icon(i))
            .flatten()
    }
}

// ---------------------------------------------------------------------------
// A part's and a text style's stated values
// ---------------------------------------------------------------------------

/// A part's fill, where stated: its one colour, or, for a layered paint,
/// the colour a toolkit that paints one colour renders in its place
/// (0.8.0 spec §10, rule 2).
pub(crate) fn fill(part: &PartStyle, home: &'static str) -> Mapped<Color32> {
    stated(fill_color(part), home)
}

/// A part's fill as [`fill`] reads it, `None` where it is not stated or
/// has no single colour.
pub(crate) fn fill_color(part: &PartStyle) -> Option<Color32> {
    reads::fill(part).map(to_color32)
}

/// A part's fill as egui takes it, `None` where it is not stated: egui's
/// own there (0.8.0 spec §10, rule 0). A fill stated as none is transparent, and
/// a layered paint gives its fallback colour (0.8.0 spec §10, rule 2), or,
/// where its layers are linear gradients alone, the colour halfway along
/// them, over which [`crate::part_box()`] draws them.
///
/// # Errors
///
/// [`Unmapped`] at `home` where the fill is stated as layers with neither, a
/// radial gradient's, which have no single colour for egui to paint (0.8.0
/// spec §10, rule 4), never egui's own in their place.
pub fn fill_of(part: &PartStyle, home: &'static str) -> Mapped<Option<Color32>> {
    if part.stated.contains(PartStated::FILL) {
        fill(part, home).map(Some)
    } else {
        Ok(None)
    }
}

/// A part's fill as [`fill_of`] reads it, where a rule states it for the
/// queried state (its `from_state` bit); `None` where none does, a soft
/// option's unset value. The rule is for some flag of the query, not a
/// given one (0.8.0 spec §2, `from_state`).
///
/// # Errors
///
/// [`Unmapped`] at `home` where [`fill_of`] gives it (0.8.0 spec §10, rule 4).
pub fn state_fill_of(part: &PartStyle, home: &'static str) -> Mapped<Option<Color32>> {
    if part.from_state.contains(PartStated::FILL) {
        fill(part, home).map(Some)
    } else {
        Ok(None)
    }
}

/// A part's stroke colour as stated, where stated as one stroke of one
/// colour, in any alignment; `None` where it is not stated, or stated in a
/// form egui cannot draw (a per-side stroke [`Stroke::prevailing`] does not
/// reduce; one it reduces gives its prevailing colour). This is the theme's colour;
/// where the box's fill runs under a translucent stroke, whole or to its
/// centre line, the connector hands egui it composited over that fill.
#[must_use]
pub fn stroke_color_of(part: &PartStyle) -> Option<Color32> {
    reads::stroke(part).map(to_color32)
}

/// A part's stroke colour as [`stroke_color_of`] reads it, `None` where no
/// rule states it for the queried state. The rule is for some flag of the
/// query, not a given one (0.8.0 spec §2, `from_state`).
#[must_use]
pub fn state_stroke_color_of(part: &PartStyle) -> Option<Color32> {
    reads::state_stroke(part).map(to_color32)
}

/// `color`, a part's stroke colour as [`stroke_color_of`] or
/// [`state_stroke_color_of`] reads it, as the connector hands it to egui on
/// a box egui paints `fill` under: egui ends the fill at the stroke's inner
/// edge, so a translucent stroke the theme lays inside the fill is
/// composited over the fill, and one centred on the fill's edge over the
/// fill at half its alpha; one that is opaque, lies outside the fill, or
/// lies over no fill (`None`) is as stated.
#[must_use]
pub fn stroke_color_over(part: &PartStyle, color: Color32, fill: Option<Color32>) -> Color32 {
    let (_, align) = build::edge(part);
    crate::style::line::Line { color, align }.over(fill)
}

/// A part's stroke width, where stated as one stroke, in any alignment, or
/// as none, which is no width; `None` where it is not stated, or stated in
/// a form egui cannot draw (a per-side stroke [`Stroke::prevailing`] does
/// not reduce).
#[must_use]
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

/// A part's stroke side by side, top, right, bottom and left: each side's width and colour
/// where the theme states a line there, `None` on a side it states none on (width 0, or no
/// paint). One stroke on every side gives it on all four. A side painted as layers gives its
/// fallback colour (0.8.0 spec §10, rule 2), and `None` where those are all gradients. All four
/// are `None` where the stroke is not stated, or lies in an alignment the connector does not
/// know. These are the sides [`paint_edges`] draws, which egui's one `egui::Stroke` per box
/// cannot hold where they differ ([`stroke_width_of`] gives `None` then).
#[must_use]
pub fn edge_strokes_of(part: &PartStyle) -> [Option<egui::Stroke>; 4] {
    if !part.stated.contains(PartStated::STROKE) {
        return [None; 4];
    }
    let side = |width: f32, color: Option<native_theme::Color>| {
        color
            .filter(|_| width.is_finite() && width > 0.0)
            .map(|c| egui::Stroke::new(crate::convert::clamp_length(width), to_color32(c)))
    };
    match &part.stroke {
        Stroke::Uniform {
            width,
            color,
            align,
        } if crate::style::line::LineAlign::of(*align).is_some() => [side(*width, Some(*color)); 4],
        Stroke::Complex(sides) if crate::style::line::LineAlign::of(sides.align).is_some() => {
            [&sides.top, &sides.right, &sides.bottom, &sides.left]
                .map(|s| side(s.width, s.paint.fallback_color()))
        }
        _ => [None; 4],
    }
}

/// Paints `part`'s stroke on `rect` side by side ([`edge_strokes_of`]): one filled rectangle
/// per side the theme states a line on, as wide as that side's stroke, along the inside of the
/// box's edge whatever the stroke's alignment, which says how far the box's fill runs under it
/// ([`fill_insets_of`]); the sides the theme states none on get nothing. The top and bottom
/// lines run the whole length of the box, the left and right ones between them, so no two
/// overlap. Each rectangle's edges are rounded to the painter's physical pixels
/// (`GuiRounding::round_to_pixels`), so a line ends on a pixel's edge, not a fraction of one
/// into its neighbour's, and two that meet share their edge; where the installed theme states no
/// `QtRaster` the box's edges and the line's width are rounded, so a line is as wide on every side
/// and wherever the box stands ([`crate::pixels::whole_length`]); a line narrower than a pixel is
/// one physical pixel wide at that share of its alpha, by Qt's thin pen where the installed
/// theme states `layout.raster_rule` `QtRaster` (K252, [`crate::pixels::ThinPen`]). Where the
/// lines of the sides differ and the part states a round corner, they follow the corners instead,
/// each running out into the next ([`crate::part_box()`]). For a box whose stroke egui cannot draw
/// as one, so that egui's frame or widget is given none: a line on one side of a field, a panel
/// or a frame the application paints itself.
pub fn paint_edges(painter: &egui::Painter, rect: egui::Rect, part: &PartStyle) {
    let on = crate::PixelGrid {
        pixels_per_point: painter.pixels_per_point(),
        ..crate::PixelGrid::of(painter.ctx())
    };
    if let Some(lines) = crate::part_box::round_sides(rect, part, on) {
        painter.add(lines);
        return;
    }
    let at = (painter.pixels_per_point(), installed_raster(painter.ctx()));
    painter.extend(edge_shapes(rect, part, at));
}

/// The installed theme's `layout.raster_rule`; none where no atlas is installed.
pub(crate) fn installed_raster(ctx: &egui::Context) -> Option<RasterRule> {
    let atlas = crate::ThemeAtlas::from_ctx(ctx)?;
    atlas.resolved(ctx)?.layout.raster_rule
}

/// How far in from the edge of `part`'s box its fill ends under its stroke, top, right, bottom,
/// left: nothing on a side with no line and under a line `Inside` the fill, half the line's
/// width where it is centred on the fill's edge, its whole width where it lies `Outside` the
/// fill (`StrokeAlign`). The line itself lies inside the box at every alignment
/// ([`paint_edges`]); a fill is painted first, its corners' radii less by as much.
#[must_use]
pub fn fill_insets_of(part: &PartStyle) -> [f32; 4] {
    use crate::style::line::LineAlign;
    let align = match &part.stroke {
        Stroke::Uniform { align, .. } => LineAlign::of(*align),
        Stroke::Complex(sides) => LineAlign::of(sides.align),
        _ => None,
    };
    edge_strokes_of(part).map(|stroke| {
        align
            .zip(stroke)
            .map(|(align, line)| align.share_beside() * line.width)
            .unwrap_or_default()
    })
}

/// [`fill_insets_of`] under `part`'s lines as they are drawn at `pixels_per_point`, each as wide
/// as [`crate::pixels::whole_line`] makes it.
pub(crate) fn fill_insets_on(part: &PartStyle, pixels_per_point: f32) -> [f32; 4] {
    let mut insets = fill_insets_of(part);
    for (inset, line) in insets.iter_mut().zip(edge_strokes_of(part)) {
        if let Some(line) = line.filter(|line| line.width > 0.0) {
            *inset *= crate::pixels::whole_line(line.width, pixels_per_point) / line.width;
        }
    }
    insets
}

/// The rectangles [`paint_edges`] paints, rounded to the physical pixels of `pixels_per_point`:
/// for a place with no `Painter`, the install plugin's output hook (the 0.8.3 spec, E10). A
/// line narrower than a pixel is one pixel at Qt's thin pen's share of its alpha where `raster`
/// is `QtRaster`, else at its width times the scale.
pub(crate) fn edge_shapes(
    rect: egui::Rect,
    part: &PartStyle,
    (pixels_per_point, raster): (f32, Option<RasterRule>),
) -> Vec<egui::Shape> {
    use egui::emath::GuiRounding as _;
    let pixel = 1.0 / pixels_per_point;
    let qt = raster == Some(RasterRule::QtRaster);
    let strokes = edge_strokes_of(part).map(|stroke| {
        stroke.map(
            |line| match crate::pixels::ThinPen::at(0.0, line.width, pixels_per_point) {
                Some(pen) if qt => egui::Stroke::new(pixel, line.color.gamma_multiply(pen.share)),
                Some(_) => egui::Stroke::new(
                    pixel,
                    line.color.gamma_multiply(line.width * pixels_per_point),
                ),
                None if qt => line,
                None => egui::Stroke::new(
                    crate::pixels::whole_line(line.width, pixels_per_point),
                    line.color,
                ),
            },
        )
    });
    // where Qt's raster rule does not hold, as wide on the one side as on the other
    let rect = if qt {
        rect
    } else {
        rect.round_to_pixels(pixels_per_point)
    };
    // a side with no line has no band
    let [in_t, in_r, in_b, in_l] =
        strokes.map(|stroke| stroke.map(|line| line.width).unwrap_or_default());
    let [top, right, bottom, left] = strokes;
    let (x, y0, y1) = (rect.x_range(), rect.min.y + in_t, rect.max.y - in_b);
    let sides = [
        (top, egui::Rect::from_x_y_ranges(x, rect.min.y..=y0)),
        (bottom, egui::Rect::from_x_y_ranges(x, y1..=rect.max.y)),
        (
            left,
            egui::Rect::from_x_y_ranges(rect.min.x..=rect.min.x + in_l, y0..=y1),
        ),
        (
            right,
            egui::Rect::from_x_y_ranges(rect.max.x - in_r..=rect.max.x, y0..=y1),
        ),
    ];
    let mut shapes = Vec::new();
    for (across_x, (stroke, band)) in [false, false, true, true].into_iter().zip(sides) {
        let mut drawn = band.round_to_pixels(pixels_per_point);
        // a line of one pixel that the rounding of its two edges has emptied keeps it, on
        // the side of the pixel edge where most of it lay
        if band.is_positive() {
            let (lo, hi, centre) = if across_x {
                (&mut drawn.min.x, &mut drawn.max.x, band.center().x)
            } else {
                (&mut drawn.min.y, &mut drawn.max.y, band.center().y)
            };
            if *hi <= *lo {
                if centre >= *lo {
                    *hi = *lo + pixel;
                } else {
                    *lo = *hi - pixel;
                }
            }
        }
        if let Some(stroke) = stroke
            && drawn.is_positive()
        {
            shapes.push(egui::Shape::rect_filled(drawn, 0.0, stroke.color));
        }
    }
    shapes
}

/// A part's corner radius as one radius: one radius stated for every
/// corner, square corners, which are no radius, or a pill, the largest
/// radius egui's `CornerRadius` holds (`u8::MAX`), which epaint clamps to
/// half the shorter side ([`crate::convert::to_corner_radius`]); `None`
/// where it is not stated, or stated as per-corner radii that differ, or as
/// a concentric radius, which needs the container's. egui's corner is
/// circular, so a continuous curve is drawn as the circular corner of its
/// radius (0.8.0 spec §10, rule 2).
#[must_use]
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
        CornerRadius::Pill => Some(f32::from(u8::MAX)),
        _ => None,
    }
}

/// A part's padding, top, right, bottom, left, each side where stated.
#[must_use]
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
pub(crate) fn text_color(text: &TextStyle, home: &'static str) -> Mapped<Color32> {
    stated(text_color_of(text), home)
}

/// A text style's colour as `text_color` reads it, `None` where it is not
/// stated.
#[must_use]
pub fn text_color_of(text: &TextStyle) -> Option<Color32> {
    reads::text(text).map(to_color32)
}

/// A text style's colour as `text_color` reads it, `None` where no rule
/// states it for the queried state or it is not stated. The rule is for
/// some flag of the query, not a given one (0.8.0 spec §2, `from_state`).
#[must_use]
pub fn state_text_color_of(text: &TextStyle) -> Option<Color32> {
    reads::state_text(text).map(to_color32)
}

/// A text style's weight, where stated.
fn text_weight(text: &TextStyle, home: &'static str) -> Mapped<u16> {
    stated(
        text.stated
            .contains(TextStated::WEIGHT)
            .then_some(text.weight),
        home,
    )
}

/// A text style's size in logical pixels, where stated.
fn text_size(text: &TextStyle, home: &'static str) -> Mapped<f32> {
    stated(
        text.stated
            .contains(TextStated::SIZE_PX)
            .then_some(text.size_px),
        home,
    )
}

// ---------------------------------------------------------------------------
// The atlas
// ---------------------------------------------------------------------------

/// Compile an atlas: the atlas of `light` in egui's light scheme and of
/// `dark` in its dark one. egui keeps a separate `Style` per `egui::Theme`;
/// with one theme in both, the same values are installed into both, so an OS
/// light/dark flip changes nothing. `light_inactive` and `dark_inactive` are the same
/// themes resolved for a window that is not active
/// (`ThemeContext::window_active` false), which each scheme's
/// `WindowTitleBar` frame fills from.
///
/// Each style, cell, frame and the focus ring is read from the theme at the
/// homes the table of homes names and built by the crate root's builders, a
/// value the theme states nothing for keeping egui's own (0.8.0 spec §10, rule 0).
/// Each scheme is compiled with its theme's context as 0.7.2's preferences
/// (reduced motion where the motion is other than `Full`; the text sizes are
/// already scaled). The atlas holds `light`'s name, preferences
/// ([`crate::ThemeAtlas::accessibility`]), layout gaps and icon set, each
/// scheme's icon theme and no OS colour mode;
/// [`crate::ThemeAtlas::resolved_for`] returns each scheme's theme. With
/// feature `system-fonts` the atlas installs the OS's faces for `light`'s
/// body and monospace text ([`font_definitions`] of
/// `font_plan_from_system_for`'s plan of all four themes), and draws each
/// other text style of the four in its own face where it asks for another
/// family, weight or slant ([`crate::ThemeAtlas::font_family`]); without it, it leaves the
/// `Context`'s fonts alone, egui's default faces until the application sets
/// others. It is [`crate::ThemeAtlas::builder`] with that plan: the
/// builder takes the application's own plan, an OS colour mode and a style
/// patch.
///
/// # Errors
///
/// As [`crate::Builder::build`].
pub fn to_theme(
    light: &ResolvedTheme,
    light_inactive: &ResolvedTheme,
    dark: &ResolvedTheme,
    dark_inactive: &ResolvedTheme,
) -> Mapped<crate::ThemeAtlas> {
    let builder = crate::ThemeAtlas::builder(light, light_inactive, dark, dark_inactive);
    #[cfg(feature = "system-fonts")]
    let builder = builder.fonts(font_plan_from_system_for(&[
        light,
        light_inactive,
        dark,
        dark_inactive,
    ]));
    builder.build()
}

/// The accessibility preferences a 0.8.0 theme was resolved for, as 0.7.2's
/// (the table of homes, `accessibility.*`: `reduce_motion` is a motion other
/// than `Full`, `high_contrast` a contrast other than `Normal`).
pub(crate) fn accessibility_of(r: &ResolvedTheme) -> crate::AccessibilityPreferences {
    let ctx = &r.context;
    let mut prefs = crate::AccessibilityPreferences::DEFAULT.clone();
    prefs.text_scaling_factor = ctx.text_scale;
    prefs.reduce_motion = ctx.motion != MotionPreference::Full;
    prefs.high_contrast = ctx.contrast != Contrast::Normal;
    prefs.reduce_transparency = ctx.reduced_transparency;
    prefs
}

// ---------------------------------------------------------------------------
// Colours egui has no slot for
// ---------------------------------------------------------------------------
// `Visuals` has `warn_fg_color` (egui/src/style.rs:1056) and `error_fg_color` (:1059) and
// nothing else in that family. Each is `to_color32` of its home.

/// `colors.info.fill` as an `egui::Color32`: the info colour.
#[must_use]
pub fn info_color(r: &ResolvedTheme) -> Color32 {
    to_color32(r.colors.info.fill)
}

/// `colors.info.foreground` as an `egui::Color32`: the text colour on an
/// info fill.
#[must_use]
pub fn info_text_color(r: &ResolvedTheme) -> Color32 {
    to_color32(r.colors.info.foreground)
}

/// `colors.warning.foreground` as an `egui::Color32`: the text colour on a
/// warning fill.
#[must_use]
pub fn warning_text_color(r: &ResolvedTheme) -> Color32 {
    to_color32(r.colors.warning.foreground)
}

/// `colors.disabled_text` as an `egui::Color32`: the text colour of
/// disabled elements.
#[must_use]
pub fn disabled_text_color(r: &ResolvedTheme) -> Color32 {
    to_color32(r.colors.disabled_text)
}

/// The style of a disabled part's label, `label` at `state`, one with
/// `DISABLED`, in a `Ui` that fades what is disabled in it by `alpha`
/// (`Visuals::disabled_alpha`). A platform dims a disabled part by a
/// colour or by an opacity (`docs/platform-facts.md` §2.1.6); where the
/// theme states neither for the part, no rule for `DISABLED` its label's
/// colour and an `alpha` of 1, the label takes `colors.disabled_text`, its
/// colour of disabled text, where it would look as an enabled one's. A chosen
/// part (`SELECTED`, `CHECKED`) keeps its selected label where the disabled
/// text could hardly be read on its fill (as on the macOS presets' accent fills):
/// where its contrast ratio there is under 2 and under nine tenths of the one
/// it has on the part not chosen, each colour composited over what lies under
/// it, the fills of `part`, the part the label lies on, over `ground`, and
/// that over the window's background. In any other case the label is the
/// theme's own answer.
#[must_use]
pub fn disabled_label(
    r: &ResolvedTheme,
    state: WidgetState,
    alpha: f32,
    ground: Color32,
    part: impl Fn(StyleQuery) -> PartStyle,
    label: impl Fn(StyleQuery) -> TextStyle,
) -> TextStyle {
    let query = StyleQuery::new(state);
    let mut style = label(query);
    let ruled = label(query.asking(WidgetState::DISABLED)).from_state;
    let [chosen, rest] = disabled_contrast(r, state, ground, part);
    let lost = chosen < READS_FROM && chosen < KEPT_CONTRAST * rest;
    if state.contains(WidgetState::DISABLED)
        && alpha >= 1.0
        && !lost
        && !ruled.contains(TextStated::COLOR)
    {
        style.color = r.colors.disabled_text;
        style.stated |= TextStated::COLOR;
    }
    style
}

/// The contrast ratio from which `colors.disabled_text` is taken to read on a
/// chosen part's fill ([`disabled_label`]): no look but a tolerance, near
/// which no preset has a ratio that [`KEPT_CONTRAST`] leaves to it.
const READS_FROM: f32 = 2.0;

/// The share of the disabled text's contrast ratio on the part not chosen
/// under which it is taken to be lost on the chosen one's fill
/// ([`disabled_label`]): a tolerance as [`READS_FROM`].
const KEPT_CONTRAST: f32 = 0.9;

/// The contrast ratio of `colors.disabled_text` on the fill of `part` at
/// `state` and on the one it has there not chosen, over `ground`
/// ([`disabled_label`]).
pub(crate) fn disabled_contrast(
    r: &ResolvedTheme,
    state: WidgetState,
    ground: Color32,
    part: impl Fn(StyleQuery) -> PartStyle,
) -> [f32; 2] {
    let [red, green, blue, alpha] = ground.to_srgba_unmultiplied();
    let ground = native_theme::Color::from_srgb8(red, green, blue, alpha);
    let ground = match r.colors.window.background {
        Some(window) => ground.composite_over(window),
        None => ground,
    };
    let chosen = WidgetState::SELECTED | WidgetState::CHECKED;
    [state, state.difference(chosen)].map(|state| {
        let fill = part(StyleQuery::new(state)).fill.flatten_over(ground);
        let text = r.colors.disabled_text.composite_over(fill);
        text.contrast_ratio(fill)
    })
}

/// `colors.selection.unfocused_background` as an `egui::Color32`: the
/// selection's fill in a view without the focus.
///
/// # Errors
///
/// [`Unmapped`] where the theme states none.
pub fn selection_inactive_background(r: &ResolvedTheme) -> Mapped<Color32> {
    stated(
        r.colors.selection.unfocused_background,
        "colors.selection.unfocused_background",
    )
    .map(to_color32)
}

/// `colors.selection.unfocused_foreground` as an `egui::Color32`: the text
/// colour over the selection of a view without the focus.
///
/// # Errors
///
/// [`Unmapped`] where the theme states none.
pub fn selection_inactive_text_color(r: &ResolvedTheme) -> Mapped<Color32> {
    stated(
        r.colors.selection.unfocused_foreground,
        "colors.selection.unfocused_foreground",
    )
    .map(to_color32)
}

/// `toolbar.button(CHECKED).fill` as an `egui::Color32`: the fill of a
/// checked toolbar button, where a rule states one, for `Button::fill` on
/// the one button. egui has no checked state: a selected button takes
/// `visuals.selection`, which also fills selected text in the same scope.
/// Where it is `Some`, letter the button in [`toolbar_button_checked`]'s
/// label colour. `None` where no rule states a checked fill: the button is
/// drawn as a selected flat button.
///
/// # Errors
///
/// [`Unmapped`] where the fill is stated as a layered paint with no
/// fallback colour.
pub fn toolbar_button_checked_background(r: &ResolvedTheme) -> Mapped<Option<Color32>> {
    state_fill_of(
        &r.toolbar.button(WidgetState::CHECKED),
        "toolbar.button(CHECKED).fill",
    )
}

/// `toolbar.button(CHECKED).stroke.color` as an `egui::Color32`: the line
/// of a checked toolbar button as stated, where a rule states one. `None`
/// where none does: the checked button keeps its rest stroke.
///
/// # Errors
///
/// [`Unmapped`] where the stroke is stated in a form egui cannot draw (a
/// per-side stroke, not reduced).
pub fn toolbar_button_checked_border_color(r: &ResolvedTheme) -> Mapped<Option<Color32>> {
    let part = r.toolbar.button(WidgetState::CHECKED);
    if !part.from_state.contains(PartStated::STROKE) {
        return Ok(None);
    }
    match part.stroke.prevailing() {
        Stroke::None => Ok(None),
        _ => stated(
            stroke_color_of(&part),
            "toolbar.button(CHECKED).stroke.color",
        )
        .map(Some),
    }
}

/// A checked toolbar button's look per call, for the `Button::selected` the
/// application draws it as in a `Role::Toolbar` scope: egui fills and
/// letters a selected button from `visuals.selection` in every state (egui
/// 0.37.0 `src/theme/default_style.rs`, `StyleProvider<ButtonStyle>`), so
/// no scope gives it a hovered or a pressed look, and `Button::fill` and
/// `RichText::color` override every on-hover effect
/// (`src/widgets/button.rs`, `Button::fill`). Each array holds the value at
/// rest, under the pointer and pressed, picked by [`CheckedToolButton::at`]
/// from the button's previous response. Each value is read on its own: one
/// egui cannot take is [`Unmapped`] at its home and leaves the others
/// (0.8.0 spec §10, rule 0, per property). In a state whose value is [`Unmapped`], hand
/// egui the resting checked value, because egui's selected look does not
/// change with the state (rule 0; the home is reported, rule 4).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct CheckedToolButton {
    /// `toolbar.button(CHECKED)`, `(CHECKED | HOVER)` and `(CHECKED |
    /// PRESSED)`'s fill, each where the theme states it for `CHECKED`;
    /// `None` where it does not, and egui's own selected fill stays in that
    /// state; [`Unmapped`] where it is stated as layers without one colour
    /// ([`fill_of`]).
    pub fill: [Mapped<Option<Color32>>; 3],
    /// `toolbar.button_label(CHECKED)`, `(CHECKED | HOVER)` and `(CHECKED |
    /// PRESSED)`'s colour, each where the theme states it for `CHECKED`;
    /// `None` where it does not, and egui's own selected text stays in that
    /// state.
    pub text: [Mapped<Option<Color32>>; 3],
}

impl CheckedToolButton {
    /// The fill and the label colour in the state of the button's previous
    /// response: pressed, the pressed one's; else hovered, the hovered one's;
    /// else the resting one's.
    pub fn at(
        &self,
        hovered: bool,
        pressed: bool,
    ) -> (Mapped<Option<Color32>>, Mapped<Option<Color32>>) {
        let pick = |values: [Mapped<Option<Color32>>; 3]| {
            let [rest, hover, press] = values;
            if pressed {
                press
            } else if hovered {
                hover
            } else {
                rest
            }
        };
        (pick(self.fill), pick(self.text))
    }
}

/// A checked toolbar button's fills and label colours at rest, under the
/// pointer and pressed ([`CheckedToolButton`]). At rest, the fill where a
/// rule states `toolbar.button(CHECKED)`'s; under the pointer and pressed,
/// the theme's answers for `(CHECKED | HOVER)` and `(CHECKED | PRESSED)`
/// where it states the fill for `CHECKED` by 0.8.0 spec §2's two queries
/// (`from_state`): the checked flag alone, or the state's own query asking
/// `CHECKED`; where it does not, none, and egui's own selected look stays
/// in that state (0.8.0 spec §10, rules 0 and 0a). The label colours likewise,
/// from `toolbar.button_label`.
///
/// Each value is read on its own (0.8.0 spec §10, rule 0, per property): one
/// egui cannot take is [`Unmapped`] at its home, which the caller reports
/// (rule 4), and every other value stays. Where the resting fill is
/// [`Unmapped`], the hovered and pressed fills are still read: the theme
/// states the fill for `CHECKED`.
pub fn toolbar_button_checked(r: &ResolvedTheme) -> CheckedToolButton {
    let t = &r.toolbar;
    let rest_part = t.button(WidgetState::CHECKED);
    let rest_fill = state_fill_of(&rest_part, "toolbar.button(CHECKED).fill");
    let fill_stated = rest_part.from_state.contains(PartStated::FILL);
    let rest_text = state_text_color_of(&t.button_label(WidgetState::CHECKED));
    // the button at `state | CHECKED`, asking `CHECKED`
    let at = |state: WidgetState| {
        StyleQuery::new(state | WidgetState::CHECKED).asking(WidgetState::CHECKED)
    };
    let state_fill = |state, home| {
        let part = t.button(at(state));
        if fill_stated || part.from_state.contains(PartStated::FILL) {
            stated(fill_of(&part, home)?, home).map(Some)
        } else {
            Ok(None)
        }
    };
    let state_text = |state, home| {
        let label = t.button_label(at(state));
        if rest_text.is_some() || label.from_state.contains(TextStated::COLOR) {
            stated(text_color_of(&label), home).map(Some)
        } else {
            Ok(None)
        }
    };
    CheckedToolButton {
        fill: [
            rest_fill,
            state_fill(WidgetState::HOVER, "toolbar.button(HOVER|CHECKED).fill"),
            state_fill(WidgetState::PRESSED, "toolbar.button(PRESSED|CHECKED).fill"),
        ],
        text: [
            Ok(rest_text),
            state_text(
                WidgetState::HOVER,
                "toolbar.button_label(HOVER|CHECKED).color",
            ),
            state_text(
                WidgetState::PRESSED,
                "toolbar.button_label(PRESSED|CHECKED).color",
            ),
        ],
    }
}

// ---------------------------------------------------------------------------
// The focus ring
// ---------------------------------------------------------------------------

// egui promotes a keyboard-focused widget to `widgets.active`
// (`egui/src/widget_style.rs:107-109`; `Widgets::style`, `egui/src/style.rs:1273-1282`) and
// paints no ring. The install plugin paints it from the theme's focus ring; writing it into
// `widgets.active.bg_stroke` instead would show it on every mouse press too. These accessors
// are for a ring the application draws on a surface of its own.

/// `colors.focus_ring` as an `egui::Color32`: the focus indicator's colour.
#[must_use]
pub fn focus_ring_color(r: &ResolvedTheme) -> Color32 {
    to_color32(r.colors.focus_ring)
}

/// `focus_ring.stroke.width`, the focus ring's outline width in logical
/// pixels; 0 where the ring has no stroke.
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

/// `focus_ring.offset`, the gap between an element's edge and its focus
/// ring, in logical pixels. **May legitimately be negative** (an inset
/// ring: adwaita −2.0). Never clamp it to zero.
#[must_use]
pub fn focus_ring_offset(r: &ResolvedTheme) -> f32 {
    r.focus_ring.offset
}

/// A part's focus line under its label (`FocusKind::Underline`), as [`focus_underline_of`]
/// reads it: the line's colour, its thickness and how far its centre line lies below the
/// label's box, in logical pixels, whether it is shown only for a focus that followed a key, and
/// how long it stays after the last one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusUnderline {
    /// The line's colour, `focus.stroke`'s.
    pub color: Color32,
    /// The line's thickness, `focus.stroke`'s width.
    pub width: f32,
    /// How far the line's centre lies below the label's box, `focus.offset`.
    pub offset: f32,
    /// `focus.trigger == Some(KeyboardOnly)`: shown only for a focus that followed a key
    /// ([`crate::focus_by_key`]); else, `Always`, for any focus.
    pub keyboard_only: bool,
    /// How long the line stays after the last key press, `focus.timeout_ms`, where the theme
    /// states it: [`crate::focus_in_time`] says whether that time is over.
    pub timeout_ms: Option<u32>,
}

/// The focus line `part` states (`part.focus`), where it is a `FocusKind::Underline` with one
/// stroke and a stated trigger; `None` otherwise: no indicator, another kind, a stroke per side or
/// none, or no trigger (egui's own rule then, and egui draws no line under a label). Query
/// `part` in the focused state the widget is in.
#[must_use]
pub fn focus_underline_of(part: &PartStyle) -> Option<FocusUnderline> {
    let focus = part.focus.as_deref()?;
    if focus.kind != native_theme::FocusKind::Underline {
        return None;
    }
    let Stroke::Uniform { color, width, .. } = focus.stroke else {
        return None;
    };
    let keyboard_only = match focus.trigger? {
        native_theme::FocusTrigger::KeyboardOnly => true,
        native_theme::FocusTrigger::Always => false,
        _ => return None,
    };
    Some(FocusUnderline {
        color: to_color32(color),
        width,
        offset: focus.offset,
        keyboard_only,
        timeout_ms: focus.timeout_ms,
    })
}

impl FocusUnderline {
    /// `color`, the line's colour as it stands (a fade's), as drawn at `pixels_per_point` by the
    /// theme's `raster` rule (`layout.raster_rule`): under `QtRaster` at the line's width times
    /// the scale of its alpha where that is less than one device pixel (rule PEN,
    /// [`crate::pixels::ThinPen`]; kde-more.md K164, K201, K205: one device row at alpha s), else
    /// as it is; as it is where the theme states no rule.
    #[must_use]
    pub fn drawn_color(
        &self,
        color: Color32,
        pixels_per_point: f32,
        raster: Option<RasterRule>,
    ) -> Color32 {
        if raster != Some(RasterRule::QtRaster) {
            return color;
        }
        match crate::pixels::ThinPen::at(0.0, self.width, pixels_per_point) {
            Some(pen) => pen.color(color),
            None => color,
        }
    }
}

/// The rectangle a focus line fills, in logical pixels, under the label's box `text_box`
/// (`FocusKind::Underline`; the 0.8.3 design run 9, ruling 5, from Breeze's `renderFocusLine`):
/// `line.width` thick, its centre line `line.offset` below the box's lower edge, reaching
/// `line.width / 2` beyond the box's left and right edges. Where the theme states no `raster`
/// rule (`layout.raster_rule`) that rectangle cut to `widget`, egui rounding it to pixels as it
/// paints; under `QtRaster` each of its four edges at
/// `pixels_per_point` rounded to a whole physical pixel, halves up. Where the line is narrower
/// than a device pixel it is one device row, `floor(s × c)` with `c` the row it is drawn on at
/// scale 1 (its upper edge rounded, halves up), from the column that holds the box's left edge to the one that holds its
/// right (rule PEN and the underline's ends, kde-more.md K394, K396, K416, K417; its colour by
/// [`FocusUnderline::drawn_color`]). Then it is cut to the device pixels `widget`'s box spans as
/// KDE's widget of that place and size does ([`crate::pixels::DeviceBox::of_widget`]), so below
/// 1 a line drawn on the row under the widget shows where that row is the widget's last. `None`
/// where nothing of it is left, or a value is not finite or the scale not positive.
#[must_use]
pub fn focus_underline_rect(
    text_box: egui::Rect,
    line: &FocusUnderline,
    widget: egui::Rect,
    pixels_per_point: f32,
    raster: Option<RasterRule>,
) -> Option<egui::Rect> {
    use crate::pixels::{DeviceBox, ThinPen, device_scale};
    let ppp = pixels_per_point;
    if !(ppp.is_finite() && ppp > 0.0 && line.width.is_finite() && line.offset.is_finite()) {
        return None;
    }
    let half = 0.5 * line.width;
    let centre = text_box.bottom() + line.offset;
    if raster != Some(RasterRule::QtRaster) {
        let own = egui::Rect::from_min_max(
            egui::pos2(text_box.left() - half, centre - half),
            egui::pos2(text_box.right() + half, centre + half),
        )
        .intersect(widget);
        return own.is_positive().then_some(own);
    }
    // the row the line's upper edge rounds to at scale 1, halves up, as it is drawn there
    let row = (centre - half + 0.5).floor();
    let drawn = match ThinPen::at(row, line.width, ppp) {
        Some(pen) => DeviceBox::new(
            pen.along(text_box.left(), text_box.right()),
            pen.across(),
            ppp,
        ),
        None => {
            let s = device_scale(ppp);
            let device = |v: f32| s.mul_add(f64::from(v), 0.5).floor();
            DeviceBox::new(
                (
                    device(text_box.left() - half),
                    device(text_box.right() + half),
                ),
                (device(centre - half), device(centre + half)),
                ppp,
            )
        }
    };
    drawn
        .intersect(DeviceBox::of_widget(widget, ppp)?)
        .to_rect()
}

// ---------------------------------------------------------------------------
// Typography
// ---------------------------------------------------------------------------

/// The typography's style of `role` laid over the body
/// (`Typography::over_body`), or the body's where the theme defines no such
/// style (the table of homes, rows `text_scale.*`, `home_fallback`).
pub(crate) fn text_role_style(r: &ResolvedTheme, role: TextRole) -> TextStyle {
    let t = &r.typography;
    let style = match role {
        TextRole::Caption => &t.caption,
        TextRole::SectionHeading => &t.headline,
        TextRole::DialogTitle => &t.title1,
        TextRole::Display => &t.display,
    };
    t.over_body(style.as_ref())
}

/// The egui text style whose stock size stands in for a degenerate size of
/// `role`.
fn text_role_slot(role: TextRole) -> egui::TextStyle {
    match role {
        TextRole::Caption => egui::TextStyle::Small,
        TextRole::SectionHeading | TextRole::DialogTitle | TextRole::Display => {
            egui::TextStyle::Heading
        }
    }
}

/// The `egui::FontId` for a text-scale role: the proportional font of `role`
/// ([`crate::ThemeAtlas::text_role_font`] gives the face the atlas draws the
/// role in) at its size (`typography.caption`, `.headline`, `.title1`, `.display`,
/// each the body's where the theme defines no such style) — the size the
/// atlas installs — or, where that is not a positive normal number, egui's
/// own size for `TextStyle::Small` (`Caption`) or `TextStyle::Heading` (the
/// other three, the style `Ui::heading` sets, `egui/src/widget_text.rs:233-235`)
/// (spec §8.5). `Caption` and `SectionHeading` are also installed into
/// `TextStyle::Small` and `TextStyle::Heading`; `DialogTitle` and `Display`
/// have no **stock** `TextStyle` slot and are reachable only here, through
/// `RichText::font(..)` (`egui/src/widget_text.rs:190-198`).
///
/// A slot could have been minted — `TextStyle::Name(Arc<str>)` exists
/// (`egui/src/style.rs:94`, stored in `Style::text_styles`, `:289`) — so
/// this is a **declined** candidate, not an egui limitation. It is declined
/// because `TextStyle::resolve` panics on a key absent from `text_styles`
/// (`:112-120`) with no `cfg(debug_assertions)` guard, which would make a
/// `Name` key a live panic in release for any `Style` this crate did not
/// build. See spec §5.8.
///
/// Not bounded above: clamp the size to
/// [`ThemeAtlas::text_size_cap`](crate::ThemeAtlas::text_size_cap) before
/// handing it to egui, which draws no glyph larger than 1024 px
/// (`egui::epaint::text::MAX_GLYPH_SIZE`) and panics on one wider than its
/// font atlas (`epaint-0.38.0/src/texture_atlas.rs:226-231`).
#[must_use]
pub fn text_role_font(r: &ResolvedTheme, role: TextRole) -> FontId {
    FontId::proportional(text_size_or_stock(
        text_role_style(r, role).size_px,
        &text_role_slot(role),
    ))
}

/// The absolute line height in logical pixels for a text-scale role, from
/// the style [`text_role_font`] reads its size from. Feed to `RichText::line_height(Some(..))`
/// (`egui/src/widget_text.rs:174`) — the only exact per-role mechanism egui
/// has.
#[must_use]
pub fn text_role_line_height(r: &ResolvedTheme, role: TextRole) -> f32 {
    text_role_style(r, role).line_height
}

/// The CSS weight the theme asks for in a given text-scale role — what to
/// pass to `RichText::variation(egui::epaint::text::Tag::new(b"wght"), w as f32)`
/// at a call site.
#[must_use]
pub fn text_role_weight(r: &ResolvedTheme, role: TextRole) -> u16 {
    text_role_style(r, role).weight
}

/// `typography.line_height_multiplier`, the dimensionless **multiplier**.
/// Not the same unit as [`text_role_line_height`].
#[must_use]
pub fn line_height(r: &ResolvedTheme) -> f32 {
    r.typography.line_height_multiplier
}

/// `typography.body.weight`, the body text's CSS weight.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no body weight.
pub fn font_weight(r: &ResolvedTheme) -> Mapped<u16> {
    text_weight(&r.typography.body, "typography.body.weight")
}

/// `typography.monospace.weight`, the monospace text's CSS weight.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no monospace weight.
pub fn mono_font_weight(r: &ResolvedTheme) -> Mapped<u16> {
    text_weight(&r.typography.monospace, "typography.monospace.weight")
}

/// The text style `role`'s widget draws its text in, and its home: the
/// label, text or body at rest, the body text for a role with no text of
/// its own.
pub(crate) fn role_text(r: &ResolvedTheme, role: Role) -> (TextStyle, &'static str) {
    let none = WidgetState::NONE;
    match role {
        Role::Button => (r.button.label(none), "button.label(NONE)"),
        Role::Input => (r.input.text(none), "input.text(NONE)"),
        Role::Checkbox => (r.checkbox.label(none), "checkbox.label(NONE)"),
        Role::Radio => (r.radio.label(none), "radio.label(NONE)"),
        Role::Menu => (r.menu.item_label(none), "menu.item_label(NONE)"),
        Role::Tooltip => (r.tooltip.text.clone(), "tooltip.text"),
        Role::Tab => (r.tab.label(none), "tab.label(NONE)"),
        Role::Sidebar => (r.sidebar.item_label(none), "sidebar.item_label(NONE)"),
        Role::Toolbar => (r.toolbar.button_label(none), "toolbar.button_label(NONE)"),
        Role::StatusBar => (r.status_bar.label.clone(), "status_bar.label"),
        Role::Popover => (r.popover.text.clone(), "popover.text"),
        Role::ComboBox | Role::ComboBoxList => (r.combo_box.label(none), "combo_box.label(NONE)"),
        Role::SegmentedControl => (
            r.segmented_control.label(none),
            "segmented_control.label(NONE)",
        ),
        Role::Expander => (r.expander.header_label(none), "expander.header_label(NONE)"),
        Role::Link => (r.link.label(none), "link.label(NONE)"),
        Role::List => (r.list.item_label(none), "list.item_label(NONE)"),
        Role::Dialog => (r.dialog.body.clone(), "dialog.body"),
        Role::Window => (
            r.window.title(WindowState::default()),
            "window.title(normal)",
        ),
        Role::Scrollbar
        | Role::Slider
        | Role::ProgressBar
        | Role::Splitter
        | Role::Separator
        | Role::Switch
        | Role::Spinner
        | Role::Card => (r.typography.body.clone(), "typography.body"),
    }
}

/// The CSS weight of the text `role`'s widget draws — for
/// `RichText::variation(egui::epaint::text::Tag::new(b"wght"), w as f32)`
/// (`egui/src/widget_text.rs:202`) at a call site, because a `FontId`
/// carries no weight (`epaint/src/text/fonts.rs:21-28`). Where the atlas
/// draws the role's text in a face of its own (the 0.8.3 spec, E2,
/// [`crate::ThemeAtlas::font_family`]), that face was chosen for this weight,
/// and the `wght` variation changes nothing on it. The text is the widget's own
/// label, text or body at rest, and the body text (`typography.body`) for
/// the eight roles whose widget has none (`Scrollbar`, `Slider`,
/// `ProgressBar`, `Splitter`, `Separator`, `Switch`, `Spinner`, `Card`).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no weight for it.
pub fn role_font_weight(r: &ResolvedTheme, role: Role) -> Mapped<u16> {
    let (text, home) = role_text(r, role);
    text.stated
        .contains(TextStated::WEIGHT)
        .then_some(text.weight)
        .ok_or(Unmapped(home))
}

/// Whether text in `role` needs egui's synthetic slant, `RichText::italics`
/// (`egui/src/widget_text.rs:284`), to show the slant the theme asks for:
/// `true` when the text `role`'s widget draws (as [`role_font_weight`]
/// chooses it) is stated slanted (italic or oblique) where the body text —
/// whose face the atlas installs as `FontFamily::Proportional` (spec §4.9,
/// spec §8.2) — is not. When the body text is itself slanted, the installed face
/// already is, and a second, synthetic slant would double it, so this
/// returns `false`; egui's own upright text where the theme states no slant
/// for either. egui's skew cannot tell `Italic` from `Oblique`, so both map
/// to the same call (spec §8.4). This answers for the body's face: where an
/// atlas draws the role's text in a face of its own (the 0.8.3 spec, E2), ask
/// [`crate::ThemeAtlas::role_font_is_italic`], which knows that face's slant.
#[must_use]
pub fn role_font_is_italic(r: &ResolvedTheme, role: Role) -> bool {
    is_slanted(&role_text(r, role).0) && !is_slanted(&r.typography.body)
}

/// Whether `text` is stated slanted, italic or oblique.
pub(crate) fn is_slanted(text: &TextStyle) -> bool {
    text.stated.contains(TextStated::STYLE) && text.style != FontStyle::Normal
}

/// The font of a window's title as an `egui::FontId`:
/// `FontFamily::Proportional` (this function sees no atlas, so it names no
/// family; [`crate::ThemeAtlas::window_title_bar_font`] gives the face the
/// atlas draws the title in) at
/// `window.title(normal).size_px`, or egui's own `TextStyle::Heading` size
/// where that is not a positive normal number — the style a `Window` title
/// falls back to (`egui/src/containers/window.rs:1350`, spec §8.5). For the
/// title atoms of a `Window`, via `RichText::font`
/// (`egui/src/widget_text.rs:190-198`): the title is laid out outside the
/// application's closure (spec §5.2), so no scope reaches it.
///
/// Not bounded above: clamp the size to
/// [`ThemeAtlas::text_size_cap`](crate::ThemeAtlas::text_size_cap) before
/// handing it to egui, which draws no glyph larger than 1024 px
/// (`egui::epaint::text::MAX_GLYPH_SIZE`) and panics on one wider than its
/// font atlas (`epaint-0.38.0/src/texture_atlas.rs:226-231`).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no title size.
pub fn window_title_bar_font(r: &ResolvedTheme) -> Mapped<FontId> {
    let size = text_size(
        &r.window.title(WindowState::default()),
        "window.title(normal).size_px",
    )?;
    Ok(FontId::proportional(text_size_or_stock(
        size,
        &egui::TextStyle::Heading,
    )))
}

/// The colour of a window's title (`window.title(normal).color`) in the
/// window state the theme was resolved for: an inactive window's title is
/// read from the theme resolved with `ThemeContext::window_active` false.
/// Feed to `RichText::color` (`egui/src/widget_text.rs:320`). egui does not
/// tell the title which of the two a window is in (spec §5.2), so the
/// application passes the theme of the state it knows.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no title colour.
pub fn window_title_bar_text_color(r: &ResolvedTheme) -> Mapped<Color32> {
    text_color(
        &r.window.title(WindowState::default()),
        "window.title(normal).color",
    )
}

/// The font of a column header as an `egui::FontId`:
/// `FontFamily::Proportional` (this function sees no atlas, so it names no
/// family; [`crate::ThemeAtlas::list_header_font`] gives the face the atlas
/// draws the header in) at
/// `list.header_label(NONE).size_px`, or egui's own `TextStyle::Body` size
/// where that is not a positive normal number (spec §8.5). Feed to
/// `RichText::font(..)` (`egui/src/widget_text.rs:190-198`).
///
/// Not bounded above: clamp the size to
/// [`ThemeAtlas::text_size_cap`](crate::ThemeAtlas::text_size_cap) before
/// handing it to egui, which draws no glyph larger than 1024 px
/// (`egui::epaint::text::MAX_GLYPH_SIZE`) and panics on one wider than its
/// font atlas (`epaint-0.38.0/src/texture_atlas.rs:226-231`).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no header size.
pub fn list_header_font(r: &ResolvedTheme) -> Mapped<FontId> {
    let size = text_size(&header_label(r), "list.header_label(NONE).size_px")?;
    Ok(FontId::proportional(text_size_or_stock(
        size,
        &egui::TextStyle::Body,
    )))
}

/// `list.header_label(NONE)` of a table, the one list that has a header.
pub(crate) fn header_label(r: &ResolvedTheme) -> TextStyle {
    let table = ListKind {
        variant: ListVariant::Table,
        alternate: false,
    };
    r.list
        .header_label(ListQuery::new(WidgetState::NONE).variant(table))
}

/// `typography.body.family`, the family name the theme states for the body
/// text.
#[must_use]
pub fn font_family(r: &ResolvedTheme) -> &str {
    &r.typography.body.family
}

/// `typography.body.size_px`, the body text's size in logical pixels — the
/// `TextStyle::Body` size the atlas installs — or egui's own
/// `TextStyle::Body` size where that is not a positive normal number
/// (spec §8.5).
#[must_use]
pub fn font_size(r: &ResolvedTheme) -> f32 {
    text_size_or_stock(r.typography.body.size_px, &egui::TextStyle::Body)
}

/// `typography.monospace.family`, the family name the theme states for the
/// monospace text.
#[must_use]
pub fn mono_font_family(r: &ResolvedTheme) -> &str {
    &r.typography.monospace.family
}

/// `typography.monospace.size_px`, the monospace text's size in logical
/// pixels — the `TextStyle::Monospace` size the atlas installs — or egui's
/// own `TextStyle::Monospace` size where that is not a positive normal
/// number (spec §8.5).
#[must_use]
pub fn mono_font_size(r: &ResolvedTheme) -> f32 {
    text_size_or_stock(r.typography.monospace.size_px, &egui::TextStyle::Monospace)
}

/// The face `text` asks its chain for, where it states its family, weight
/// and style; `None` where it leaves one of them unstated, so the chain
/// keeps egui's own face (0.8.0 spec §10, rule 0).
pub(crate) fn face_request(text: &TextStyle) -> Option<crate::fonts::FaceRequest<'_>> {
    let asked = TextStated::FAMILY | TextStated::WEIGHT | TextStated::STYLE;
    if !text.stated.contains(asked) {
        return None;
    }
    Some(crate::fonts::FaceRequest {
        family: &text.family,
        weight: text.weight,
        style: text.style,
    })
}

/// The faces the body text (`typography.body`) and the monospace text
/// (`typography.monospace`) ask the `Proportional` and the `Monospace`
/// chain for, as 0.7.2's `defaults.font` and `defaults.mono_font`.
fn face_requests(r: &ResolvedTheme) -> crate::fonts::FaceRequests<'_> {
    [
        face_request(&r.typography.body),
        face_request(&r.typography.monospace),
    ]
}

/// The texts of `r` a family may be named for ([`crate::mapping::build::font_texts`]), each
/// with its face request, `None` where it leaves its family, weight or style unstated.
pub(crate) fn font_keys(
    r: &ResolvedTheme,
) -> Vec<(
    &'static str,
    Option<crate::fonts::FaceKey>,
    crate::fonts::Chain,
)> {
    crate::mapping::build::font_texts(r)
        .into_iter()
        .map(|(home, text, chain)| (home, face_request(&text).map(|f| f.key()), chain))
        .collect()
}

/// Build a `FontDefinitions` that puts the theme's faces at the head of
/// egui's `Proportional` and `Monospace` chains: the plan's faces for the
/// body text's family, weight and style at the head of the `Proportional`
/// chain, and for the monospace text's at the head of the `Monospace` chain.
/// Pure: needs no `Context`, so it is fully testable and the application may
/// install the result itself. The starting point is the plan's base
/// ([`crate::fonts::FontPlan::with_base`]; without one,
/// `FontDefinitions::default()` under the application's egui features, which
/// holds egui's emoji faces only under `monochrome_emoji_fonts`,
/// `epaint-0.37.0/src/text/font_definitions.rs:111-171`, spec §8.1). A
/// family the plan has no usable face for keeps the base's chain, and so
/// does a chain whose text leaves its family, weight or style unstated.
///
/// **How a chain is reached is part of the contract**, because
/// `FontDefinitions`'s two fields are both `pub`
/// (`epaint/src/text/fonts.rs:435`, `:443`) and a plan may carry a base
/// that binds neither family. Both chains are reached with
/// `families.entry(family).or_default()` — **never** `get_mut` — before any
/// face is looked at, so the result binds both `FontFamily::Proportional`
/// and `FontFamily::Monospace` even when the base did not and no face of the
/// plan is used, which is what keeps the unbound-family panic
/// (`epaint/src/text/fonts.rs:1025`) unreachable. And every name prepended
/// to a chain is inserted into `font_data` in the same call, which is what
/// keeps the missing-font-data panic (`:1033`) unreachable. Both epaint
/// constructors already bind both families — `default()` at `:534-550` and
/// `empty()` at `:563-564`, the latter to empty chains, which lay text out
/// without a panic — so the `or_default` only matters for a hand-built
/// base.
///
/// Every face of the plan is validated before one is chosen (spec §8.2): a
/// face whose bytes fail epaint's parse, or whose `head` states a zero
/// `unitsPerEm`, is never a candidate, and the returned `Vec` carries a
/// [`crate::Note::FontDataInvalid`] for its family, whether or not the theme
/// asks for it; the choice is made among the faces that remain, and a family
/// none of whose faces remains is left as the base had it. The `Vec` also
/// carries the notes the plan holds from `font_plan_from_system`. Faces
/// already in the base are the caller's and are not checked.
#[must_use]
pub fn font_definitions(
    r: &ResolvedTheme,
    plan: &crate::fonts::FontPlan,
) -> (egui::FontDefinitions, Vec<crate::Note>) {
    crate::fonts::definitions_for(&face_requests(r), plan)
}

/// The OS's own faces for the body text's and the monospace text's family,
/// each asked for at its `weight` and `style`, from
/// `native_theme::fonts::system_face` (spec §8.2), whose `SystemFace`
/// carries the chosen face's bytes, its index in a collection file, and its
/// own `family`, `weight` and `style` as fontdb records them; this crate
/// reads the bytes, the weight and the style. None for a text that leaves
/// its family, weight or style unstated. Each face is registered at that
/// weight and style — the face's own, not the ones asked for. A face with a
/// `wght` axis gets the theme's weight as a coordinate (spec §8.3); a face
/// whose weight differs from the theme's and has no `wght` axis renders at
/// its own weight and is a [`crate::Note::FontWeightAxisUnsupported`]; a
/// family the OS has no face of is a [`crate::Note::FontFamilyUnavailable`]:
/// it is drawn in the face `system_face` gives for the family the platform
/// draws in its place, `native_theme::fonts::substitute_family_cached`
/// (fontconfig's best match on Linux, what every native application there
/// gets), which the note names, and keeps egui's own face where there is no
/// such family or face. The platform is asked once per missing family and
/// the answer kept for the process: the first ask runs on the calling
/// thread, on Linux and the other fontconfig platforms one `fc-match`
/// process with a 2 s timeout, and every later plan for that family starts
/// none. The substitute's face is registered as a direct one is: under the
/// family the theme asked for, at the face's own weight and style. The plan
/// carries these lookup notes, and [`font_definitions`] returns them with
/// its own, so they reach [`crate::ThemeAtlas::notes`] through
/// [`crate::Builder::build`]. Feature `system-fonts`, which enables
/// native-theme's own `system-fonts` feature. That the names the macOS and
/// Windows readers report resolve is verified on those platforms' CI
/// runners (spec §8.2, §13).
#[cfg(feature = "system-fonts")]
pub fn font_plan_from_system(r: &ResolvedTheme) -> crate::fonts::FontPlan {
    let requests: Vec<_> = face_requests(r).into_iter().flatten().collect();
    crate::fonts::FontPlan::from_system_for(&requests)
}

/// [`font_plan_from_system`] for every text style of `themes` this crate and the widgets crate
/// draw text in (the 0.8.3 spec, E2): the body's and the monospace text's faces, and the face
/// of each widget's own text, a menu's heading, a window's title and the switch's label among
/// them, each family, weight and style asked for once. A text that leaves its family, weight
/// or style unstated asks for nothing. Give it all four themes of an atlas
/// ([`crate::ThemeAtlas::builder`]'s), so that the theme of a window in the background has its
/// faces too; [`to_theme`] does. Feature `system-fonts`.
#[cfg(feature = "system-fonts")]
pub fn font_plan_from_system_for(themes: &[&ResolvedTheme]) -> crate::fonts::FontPlan {
    let texts: Vec<TextStyle> = themes
        .iter()
        .flat_map(|r| crate::mapping::build::font_texts(r))
        .map(|(_, text, _)| text)
        .collect();
    let requests: Vec<_> = texts.iter().filter_map(face_request).collect();
    crate::fonts::FontPlan::from_system_for(&requests)
}

// ---------------------------------------------------------------------------
// Widgets' values no `Style` field carries
// ---------------------------------------------------------------------------

/// `dialog.button_order`: which end of a dialog's button row its
/// affirmative button sits at, the order in which to add a dialog's buttons
/// (spec §5.2).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no order.
pub fn dialog_button_order(r: &ResolvedTheme) -> Mapped<DialogButtonOrder> {
    stated(r.dialog.button_order, "dialog.button_order")
}

/// `list.header(NONE).min_size[1]`, the height of a table's header row in
/// logical pixels, which no `Style` field reaches; `None` where the theme
/// states none.
///
/// `TableBuilder::header(height, ..)` takes an inner height, without the
/// cell's margins and the lines (`egui_extras-0.38.0/src/table.rs:252-254`),
/// so pass it this height less the top and bottom of the list scope's
/// `visuals.table.cell_margin` and less its
/// `visuals.table.header_stroke.width`, never below the title's line.
#[must_use]
pub fn list_header_height(r: &ResolvedTheme) -> Option<f32> {
    r.list.header(WidgetState::NONE).min_size[1]
}

/// `list.header(HOVER).fill` as an `egui::Color32`: the fill of a hovered
/// column-header section, where a rule states one; `None` where none does.
/// egui_extras' header row has no hover (`egui_extras/src/table.rs:490-506`);
/// for a header the application paints.
///
/// # Errors
///
/// [`Unmapped`] where the fill is stated as a layered paint with no
/// fallback colour.
pub fn list_header_hover_background(r: &ResolvedTheme) -> Mapped<Option<Color32>> {
    state_fill_of(
        &r.list.header(WidgetState::HOVER),
        "list.header(HOVER).fill",
    )
}

/// `list.header(PRESSED).fill` as an `egui::Color32`: the fill of a pressed
/// column-header section, where a rule states one; `None` where none does.
/// As [`list_header_hover_background`].
///
/// # Errors
///
/// [`Unmapped`] where the fill is stated as a layered paint with no
/// fallback colour.
pub fn list_header_active_background(r: &ResolvedTheme) -> Mapped<Option<Color32>> {
    state_fill_of(
        &r.list.header(WidgetState::PRESSED),
        "list.header(PRESSED).fill",
    )
}

/// `timings.tooltip_show_ms` as a `Duration`: the delay between the pointer
/// coming to rest on an element and its tooltip showing; `None` where the
/// theme states none, egui's own then staying. The atlas already writes it,
/// in seconds, into `Style::interaction.tooltip_delay`
/// (`egui/src/style.rs:928`), which egui's own tooltips wait for
/// (`egui/src/containers/tooltip.rs:238`); this is for a delay the
/// application times itself.
#[must_use]
pub fn tooltip_show_delay(r: &ResolvedTheme) -> Option<Duration> {
    r.timings
        .tooltip_show_ms
        .map(|ms| Duration::from_millis(u64::from(ms)))
}

/// The vertical scroll bar's groove
/// width, in logical pixels (`scrollbar.track(NONE; orientation=Vertical)
/// .min_size[0]`).
///
/// # Errors
///
/// [`Unmapped`] where the theme states no groove width.
pub fn scrollbar_groove_width(r: &ResolvedTheme) -> Mapped<f32> {
    let vertical = StyleQuery::<()>::new(WidgetState::NONE).orientation(Orientation::Vertical);
    stated(
        r.scrollbar.track(vertical).min_size[0],
        "scrollbar.track(NONE; orientation=Vertical).min_size[0]",
    )
}

/// `layout.corner_radius`, the default corner radius, in logical pixels.
#[must_use]
pub fn border_corner_radius(r: &ResolvedTheme) -> f32 {
    r.layout.corner_radius
}

/// `layout.corner_radius_lg`, the default large corner radius, in logical
/// pixels.
#[must_use]
pub fn border_corner_radius_lg(r: &ResolvedTheme) -> f32 {
    r.layout.corner_radius_lg
}

/// `colors.window.border` as an `egui::Color32`: the border and divider
/// colour.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no window border colour.
pub fn border_color(r: &ResolvedTheme) -> Mapped<Color32> {
    stated(r.colors.window.border, "colors.window.border").map(to_color32)
}

/// `colors.disabled_opacity`, the opacity for disabled controls: the whole
/// widget's fade on top of its disabled colours.
#[must_use]
pub fn disabled_opacity(r: &ResolvedTheme) -> f32 {
    r.colors.disabled_opacity
}

// ---------------------------------------------------------------------------
// The widgets' parts the application draws
// ---------------------------------------------------------------------------

/// A part's stroke colour as egui draws it: the stated colour, or
/// transparent where the stroke is stated as none.
pub(crate) fn line_color(part: &PartStyle, home: &'static str) -> Mapped<Color32> {
    match part.stroke.prevailing() {
        Stroke::None if part.stated.contains(PartStated::STROKE) => Ok(Color32::TRANSPARENT),
        _ => stated(stroke_color_of(part), home),
    }
}

/// A part's stroke colour as [`line_color`] reads it, where a rule states
/// the stroke for the queried state; `None` where none does.
pub(crate) fn state_line_color(part: &PartStyle, home: &'static str) -> Mapped<Option<Color32>> {
    if part.from_state.contains(PartStated::STROKE) {
        line_color(part, home).map(Some)
    } else {
        Ok(None)
    }
}

/// A part's stroke width where the theme states a stroke, 0 for a stroke
/// stated as none; `None` where it states no stroke.
pub(crate) fn line_width(part: &PartStyle, home: &'static str) -> Mapped<Option<f32>> {
    if part.stated.contains(PartStated::STROKE) {
        stated(stroke_width_of(part), home).map(Some)
    } else {
        Ok(None)
    }
}

/// A part's stroke width as [`line_width`] reads it, where a rule states the
/// stroke for the queried state; `None` where none does.
fn state_line_width(part: &PartStyle, home: &'static str) -> Mapped<Option<f32>> {
    if part.from_state.contains(PartStated::STROKE) {
        line_width(part, home)
    } else {
        Ok(None)
    }
}

/// A part's padding and stroke width, as the field margins read them.
fn padded(part: &PartStyle, width_home: &'static str) -> Mapped<crate::accessors::Padded> {
    Ok(crate::accessors::Padded {
        sides: padding_of(part),
        line_width: line_width(part, width_home)?,
        edges: None,
    })
}

/// [`padded`], or for a stroke on some sides only, which no one `egui::Stroke` holds, the
/// padding with that stroke's lines side by side ([`edge_lines`]).
fn padded_by_side(part: &PartStyle, width_home: &'static str) -> Mapped<crate::accessors::Padded> {
    match edge_lines(part) {
        Some(edges) => Ok(crate::accessors::Padded {
            sides: padding_of(part),
            line_width: None,
            edges: Some(edges),
        }),
        None => padded(part, width_home),
    }
}

/// A part's stroke side by side, top, right, bottom, left, each side's width where it has a
/// line, where the theme states a line on some sides that egui's one stroke cannot hold
/// ([`stroke_width_of`] gives none) and [`edge_strokes_of`] reads one; `None` otherwise.
pub(crate) fn edge_lines(part: &PartStyle) -> Option<[Option<f32>; 4]> {
    if stroke_width_of(part).is_some() {
        return None;
    }
    let sides = edge_strokes_of(part);
    sides
        .iter()
        .any(Option::is_some)
        .then(|| sides.map(|side| side.map(|s| s.width)))
}

/// A dialog's default button where the theme gives it a look of its own:
/// the fill, label colour and frame to hand `Button::fill`,
/// `RichText::color` and `Button::stroke` at the call site, where a rule
/// states its fill (`button.body(DEFAULT).fill`); its label colour
/// `button.label(DEFAULT).color`, its frame `button.body(DEFAULT)`'s stroke
/// colour and width, and under the pointer and focused the frame colours
/// and widths a rule states for `button.body(HOVER)` and
/// `button.body(FOCUS_VISIBLE)`. A stroke stated as none is transparent, at
/// no width. A label colour, frame colour or frame width the theme states
/// none of is egui's own resting button's in the theme's scheme (its
/// `inactive` entry), a hovered or focused frame colour or width egui's own
/// hovered or `active` entry's where it differs from the resting one (the
/// width does: egui's stock entries go from no frame at rest to 1.0
/// hovered and active), else the frame's (0.8.0 spec §10, rule 0). `None` where
/// no rule states the fill.
///
/// egui's `Button::fill` and `Button::stroke` override every on-hover effect
/// ("Note that this will override any on-hover effects",
/// `egui/src/widgets/button.rs:153-167` at egui 0.37.0), so one call draws
/// one look in every state, and the states are the application's, from the
/// button's previous response: at rest `fill`, `text` and `stroke`; while it
/// was hovered, the same with `hover_stroke`; while it had the keyboard
/// focus and was not pressed, the same with `focus_stroke`, since egui gives
/// a focused button its `active` look (`egui/src/widget_style/mod.rs:212-222`
/// at egui 0.37.0), which `Button::stroke` overrides as well; while it was
/// pressed, `hover_stroke` with `pressed_fill` and `pressed_text`, what a rule
/// states for `button.body(DEFAULT | PRESSED)` and `button.label(DEFAULT |
/// PRESSED)` (kde-breeze's pressed rule comes after its default one, so the
/// plain button's pressed fill, as Breeze draws a pressed default button,
/// docs/platform-facts.md §2.3), each where `None` handed nothing, so that
/// egui draws the pressed button the `Role::Button` scope gives it. A width
/// that is not finite gives a frame 0 wide.
///
/// # Errors
///
/// [`Unmapped`] where the theme states the fill or a stroke in a form egui
/// cannot draw (a layered fill with no fallback colour, a per-side stroke
/// not reduced).
pub fn default_button(r: &ResolvedTheme) -> Mapped<Option<crate::DefaultButton>> {
    let b = &r.button;
    let body = b.body(WidgetState::DEFAULT);
    let Some(fill) = state_fill_of(&body, "button.body(DEFAULT).fill")? else {
        return Ok(None);
    };
    let frame = if body.stated.contains(PartStated::STROKE) {
        Some(line_color(&body, "button.body(DEFAULT).stroke.color")?)
    } else {
        None
    };
    let (hover, focus) = (
        b.body(WidgetState::HOVER),
        b.body(WidgetState::FOCUS_VISIBLE),
    );
    let reads = DefaultButtonReads {
        fill,
        text: text_color_of(&b.label(WidgetState::DEFAULT)),
        width: line_width(&body, "button.body(DEFAULT).stroke.width")?,
        frame,
        hover: state_line_color(&hover, "button.body(HOVER).stroke.color")?,
        focus: state_line_color(&focus, "button.body(FOCUS_VISIBLE).stroke.color")?,
        hover_width: state_line_width(&hover, "button.body(HOVER).stroke.width")?,
        focus_width: state_line_width(&focus, "button.body(FOCUS_VISIBLE).stroke.width")?,
        pressed_fill: state_fill_of(
            &b.body(WidgetState::DEFAULT | WidgetState::PRESSED),
            "button.body(DEFAULT|PRESSED).fill",
        )?,
        pressed_text: state_text_color_of(&b.label(WidgetState::DEFAULT | WidgetState::PRESSED)),
    };
    Ok(Some(default_button_of(
        &reads,
        &egui_scheme(r).default_style().visuals.widgets,
    )))
}

/// What [`default_button`] reads: the fill, and each other value `None` where the theme
/// states none.
pub(crate) struct DefaultButtonReads {
    pub fill: Color32,
    pub text: Option<Color32>,
    pub width: Option<f32>,
    pub frame: Option<Color32>,
    pub hover: Option<Color32>,
    pub focus: Option<Color32>,
    pub hover_width: Option<f32>,
    pub focus_width: Option<f32>,
    pub pressed_fill: Option<Color32>,
    pub pressed_text: Option<Color32>,
}

/// [`default_button`] from its reads over egui's own entries `stock`: an unstated label colour,
/// frame colour or frame width the resting (`inactive`) entry's, and the hovered and focused
/// frame by rule 0 ([`crate::accessors::default_button_from`]).
pub(crate) fn default_button_of(
    reads: &DefaultButtonReads,
    stock: &egui::style::Widgets,
) -> crate::DefaultButton {
    crate::accessors::default_button_from(
        &crate::accessors::DefaultButtonSource {
            fill: reads.fill,
            text: reads.text.unwrap_or(stock.inactive.fg_stroke.color),
            width: reads.width.unwrap_or(stock.inactive.bg_stroke.width),
            frame: reads.frame.unwrap_or(stock.inactive.bg_stroke.color),
            hover: reads.hover,
            focus: reads.focus,
            hover_width: reads.hover_width,
            focus_width: reads.focus_width,
            pressed_fill: reads.pressed_fill,
            pressed_text: reads.pressed_text,
        },
        crate::style::states::Unstated::Egui(stock),
    )
}

/// egui's scheme of the one a theme was resolved for.
pub(crate) fn egui_scheme(r: &ResolvedTheme) -> egui::Theme {
    match r.scheme() {
        Scheme::Light => egui::Theme::Light,
        Scheme::Dark => egui::Theme::Dark,
    }
}

/// The margin of a single-line `TextEdit`, from `input.field(NONE)`'s
/// padding and stroke width over the «input» cell's `button_padding`, which
/// `button.body(NONE)`'s and the field's give, for `TextEdit::margin`
/// (`egui-0.37.0/src/widgets/text_edit/builder.rs`, `TextEdit::margin`) or
/// inside [`input_frame`]; no `Style` field holds it per side. Each side the
/// theme states is that side plus the field's stroke width, exactly per
/// side, because egui paints the field's stroke inside this margin where the
/// platform's padding lies inside the border (spec §7.2): a margin handed to
/// `TextEdit::margin` becomes the frame's inner margin less the stroke's
/// width (`egui-0.37.0/src/widgets/text_edit/builder.rs:693-704`), and
/// [`input_frame`] takes the stroke out of it the same way; where the field's
/// line lies on some sides only ([`edge_strokes_of`]), each stated side plus
/// that side's own line, which [`paint_edges`] paints inside the margin of
/// [`input_frame`]'s strokeless frame. A side the theme
/// leaves unstated is the «input» cell's `spacing.button_padding`
/// component, the padding egui's own `TextEdit` frame takes in that scope
/// (`egui-0.37.0/src/theme/default_style.rs`,
/// `StyleProvider<TextEditStyle>`): on an axis whose two sides are
/// unstated, the base style's — the button's padding, else egui's own
/// (`egui-0.37.0/src/style.rs:1568`) — so a field drawn with this margin and
/// one drawn plain in the scope agree there, while the application's
/// [`Builder::style_patch`](crate::Builder::style_patch) leaves
/// `button_padding` alone: the accessors read only the theme. Built with
/// [`convert::to_margin`](crate::convert::to_margin), so a side saturates at
/// the `i8` bound of `epaint::Margin`.
///
/// # Errors
///
/// [`Unmapped`] where the button's stroke is per side and not reduced.
pub fn input_margin(r: &ResolvedTheme) -> Mapped<egui::Margin> {
    Ok(crate::accessors::input_margin_from(
        &padded(
            &r.button.body(WidgetState::NONE),
            "button.body(NONE).stroke.width",
        )?,
        &padded_by_side(
            &r.input.field(WidgetState::NONE),
            "input.field(NONE).stroke.width",
        )?,
    ))
}

/// The margin of a multi-line `TextEdit`, `text_area.field(NONE)`'s padding
/// and stroke width over [`input_margin`], as [`input_margin`] is the
/// single-line field's: each side the theme states plus the field's stroke
/// width, exactly per side, and [`input_margin`]'s side on a side it leaves
/// unstated. A platform pads its multi-line field apart from its single-line
/// one (`docs/platform-facts.md` §2.29: Breeze's QTextEdit 5 where its line
/// edit is 7 / 6, GTK's text view 0 where its entry is 9 / 0). Where the
/// field's line lies on some sides only ([`edge_strokes_of`]), each stated
/// side plus that side's own line, which [`paint_edges`] paints inside the
/// margin of [`text_area_frame`]'s strokeless frame, as [`input_margin`]'s.
///
/// # Errors
///
/// [`Unmapped`] where [`input_margin`] is.
pub fn text_area_margin(r: &ResolvedTheme) -> Mapped<egui::Margin> {
    Ok(crate::accessors::text_area_margin_from(
        input_margin(r)?,
        &padded_by_side(
            &r.text_area.field(WidgetState::NONE),
            "text_area.field(NONE).stroke.width",
        )?,
    ))
}

/// The frame of a single-line `TextEdit`, for `TextEdit::frame`
/// (`egui-0.37.0/src/widgets/text_edit/builder.rs`, `TextEdit::frame`),
/// which takes a frame it is handed in place of the theme's (`:693-694`,
/// 0.37.0): egui's own frame for a mutable text,
/// `StyleProvider<TextEditStyle>`'s (`egui-0.37.0/src/theme/default_style.rs`),
/// but for its inner margin, [`input_margin`] where egui's is the scope's
/// `button_padding` (its top and bottom raised together as the scope raises
/// its own, where the text would lie above the middle of the least height),
/// and its focus stroke. egui outlines a field in the
/// `Active` state of the previous pass's response — pressed, focused or
/// clicked (`egui-0.37.0/src/widget_style/mod.rs`, `Response::widget_state`)
/// — in `visuals.selection.stroke`, the selected text's colour, which the
/// `Role::Input` cell holds (spec §5.4); this frame outlines a focused field
/// in the stroke colour a rule states for `input.field(FOCUSED)` at the
/// width of the state's own `bg_stroke`. Called inside the `Role::Input`
/// scope with the id handed to `TextEdit::id`:
/// `TextEdit::singleline(&mut s).id(id).frame(input_frame(ui, id, &r)?)`.
/// Beside a frame, `TextEdit::margin` is unused
/// (`egui-0.37.0/src/widgets/text_edit/builder.rs:693-704`).
///
/// Computed from `ui`'s style. The state is `ui.style().interact(&r)`
/// (`egui/src/style.rs:355-357`) of `r = ui.ctx().read_response(id)`
/// (`egui/src/context.rs:1350-1355`) — this pass's interaction, before the
/// field is added, the entry `Response::widget_state` picks too
/// (`egui-0.37.0/src/widget_style/mod.rs`) — or, where there is none yet,
/// `widgets.active` when focused (below) and `widgets.inactive` otherwise —
/// the entries `Widgets::style` gives a focused response and one neither
/// hovered, pressed nor focused (`egui/src/style.rs:1273-1282`), where egui
/// takes `Inactive` for a field with no response yet
/// (`egui-0.37.0/src/theme/mod.rs`, `Ui::widget_style`); focused is
/// `Response::has_focus`'s own body (`egui/src/response.rs:349-351`),
/// `ui.ctx().input(|i| i.focused)` and `ui.ctx().memory(|m| m.has_focus(id))`,
/// whether or not `read_response` returned a response (a field focused
/// before its first pass). Focus moved while the field is added — by Tab
/// (`egui/src/context.rs:1269-1270`, `egui/src/memory/mod.rs:659-668`) or by
/// `Memory::request_focus` after this call — shows in the next pass: a key
/// press or a click is an input event, after which egui runs that pass
/// itself (`egui/src/input_state/mod.rs:655-663`, `egui/src/context.rs:469`,
/// `:537-538`); a focus moved with no input event shows in the next pass
/// that runs, which the application can request at once with
/// `Context::request_repaint` (`egui/src/context.rs:1821`). Fill
/// `input.field`'s in the field's state, hovered, pressed and focused
/// included; `ui.visuals().text_edit_bg_color()`, which egui's own frame has
/// in every state, where it holds a fill the application gave the scope or
/// [`fill_of`] gives none; corner radius the state's; stroke
/// the state's `bg_stroke`, or, focused, the focused field's stroke colour
/// at the state's own `bg_stroke.width` (not egui's `selection.stroke.width`:
/// a width that changed with the state could change the frame's
/// whole-point margin, and the field's size, on focus) — or the resting
/// `widgets.inactive.bg_stroke` where no rule states the focused stroke,
/// the border not changing on focus (spec §5.4). The stroke and the state's
/// `expansion` go on through egui's own
/// `Frame::apply_stroke_and_expansion_without_layout_shift`
/// (`egui-0.37.0/src/containers/frame.rs:313-323`), as egui's frame does:
/// inner margin [`input_margin`] plus `round(expansion − stroke.width)`,
/// outer margin `−round(expansion)`, each side saturating at the `i8` bound
/// (`epaint-0.37.0/src/margin.rs`, `Margin`'s `Add` and `Sub`).
///
/// egui lays the field out by its frame's total margin,
/// `Frame::total_margin` (`egui-0.37.0/src/containers/frame.rs:362-366`),
/// whether the frame is its own or this one
/// (`egui-0.37.0/src/widgets/text_edit/builder.rs:809`), and no shorter than
/// the scope's `interact_size.y`, `TextEditStyle`'s least size
/// (`StyleProvider<TextEditStyle>`, `builder.rs:546`, 0.37.0). The total
/// margin is [`input_margin`] wherever `expansion − stroke.width` is whole;
/// with a half-point stroke (spec §5.4) it is half a point less on every
/// side, in egui's own frame and this one alike.
///
/// The stroke and the fill change from state to state, from the colours
/// above, in one of
/// three ways ([`PartStyle::stated_fades`]): by the fades `input.field(NONE)`
/// states ([`crate::FlagFades`], kept under `id`), a fade being of one of the
/// two or of both; where it says nothing of
/// fades, by the `transition` `input.field` states in the state it goes to,
/// at once where that states none; and at once where its fades are `"none"`
/// or `[]`, its transition not read. The next frame is asked for while a
/// change runs.
///
/// Where `input.field(NONE)` states a line on some sides only, which no one
/// `egui::Stroke` holds ([`edge_strokes_of`]), the frame strokes no side, as
/// egui's would draw its one stroke on all four: its margin is
/// [`input_margin`], each stated side's padding plus that side's own line,
/// and the caller paints the lines of the field's state inside it with
/// [`paint_edges`] on the field's rect. Where `input.field(FOCUSED)` alone
/// states such lines (WinUI's accent line under the text), the frame strokes
/// no side while the field has the focus, its margin unchanged, and the
/// caller paints them then.
///
/// # Errors
///
/// [`Unmapped`] where [`input_margin`] is, or, where the resting stroke is
/// one egui draws, the focused stroke is one neither egui nor
/// [`paint_edges`] draws.
pub fn input_frame(ui: &egui::Ui, id: egui::Id, r: &ResolvedTheme) -> Mapped<egui::Frame> {
    let field = r.input.field(WidgetState::NONE);
    let focused = r.input.field(WidgetState::FOCUSED);
    let strokeless = [&field, &focused].map(|part| edge_lines(part).is_some());
    let focus = if strokeless.contains(&true) {
        None
    } else {
        state_line_color(&focused, "input.field(FOCUSED).stroke.color")?
    };
    Ok(crate::accessors::field_frame(
        ui,
        id,
        &crate::accessors::FieldFrameSource {
            margin: crate::accessors::in_field_height(
                input_margin(r)?,
                ui.spacing().button_padding.y,
            ),
            focus,
            own: None,
            fill: &|state| field_fills(r, state, |state| r.input.field(state)),
            strokeless,
            theme: r,
            fades: field.stated_fades(),
            transition: &|state| r.input.field(state).transition,
        },
    ))
}

/// [`input_frame`] for a multi-line `TextEdit`, called in the same
/// `Role::Input` scope with the id handed to `TextEdit::id`:
/// `TextEdit::multiline(&mut s).id(id).frame(text_area_frame(ui, id, &r)?.0)`.
/// The frame is the single-line field's, state for state, but for `text_area.field`'s
/// margin ([`text_area_margin`]), its fill in the field's state
/// (`text_area.field(DISABLED)`'s in the
/// scope's disabled variant; a fill the application gave the scope stays), its
/// stroke width in every state, its
/// resting stroke colour, its corner radius, its focused stroke colour
/// (`text_area.field(FOCUSED)`), each the scope's where the theme states none,
/// and the way its stroke and fill change, as [`input_frame`]'s three, from
/// `text_area.field`: its fades (`NONE`'s), else the transition of the state
/// it goes to, and at once where its fades are `"none"` or `[]` or neither is
/// stated. Returns with the frame the notes on values it draws otherwise
/// than stated, as the atlas's: a [`crate::Note::Unmapped`] at
/// `text_area.field(NONE).corners` where the field's radii differ corner
/// by corner or are concentric, which keep the scope's radius
/// ([`radius_of`]), and at a fill [`fill_of`] gives no colour for, the
/// scope's then staying.
///
/// The field `id` is then a text area for the pass: at Escape in its `Role::Input` scope it keeps
/// the focus where the theme states `text_area.interaction` `QLineEdit`, not `input`'s
/// (`NativeThemeUiExt::native_scope`, kde-more.md K264).
///
/// The `Role::Input` scope lays text at the single-line field's line
/// (`input.text(NONE).line_height`, where the theme states one); call
/// [`text_area_line`] in the text area's scope so that its lines are the text
/// area's own.
///
/// Where `text_area.field(NONE)` states a line on some sides only, which no
/// one `egui::Stroke` holds ([`edge_strokes_of`]), the frame strokes no side,
/// as [`input_frame`]'s: its margin is [`text_area_margin`], each stated
/// side's padding plus that side's own line, and the caller paints the lines
/// of the field's state inside it with [`paint_edges`] on the field's rect;
/// and so, while the field has the focus, where `text_area.field(FOCUSED)`
/// alone states such lines.
///
/// # Errors
///
/// [`Unmapped`] where [`text_area_margin`] is, or, where the resting stroke
/// is one egui draws, the focused stroke is one neither egui nor
/// [`paint_edges`] draws.
pub fn text_area_frame(
    ui: &egui::Ui,
    id: egui::Id,
    r: &ResolvedTheme,
) -> Mapped<(egui::Frame, Vec<crate::Note>)> {
    // the field is a text area: Escape follows `text_area.interaction` (K264)
    crate::plugin::mark_text_area(ui.ctx(), id);
    let field = r.text_area.field(WidgetState::NONE);
    let focused = r.text_area.field(WidgetState::FOCUSED);
    let strokeless = [&field, &focused].map(|part| edge_lines(part).is_some());
    let [rest_strokeless, _] = strokeless;
    let lined = field.stated.contains(PartStated::STROKE) && !rest_strokeless;
    let color = if lined {
        Some(line_color(&field, "text_area.field(NONE).stroke.color")?)
    } else {
        None
    };
    let width = if rest_strokeless {
        None
    } else {
        line_width(&field, "text_area.field(NONE).stroke.width")?
    };
    let focus = if strokeless.contains(&true) {
        None
    } else {
        state_line_color(&focused, "text_area.field(FOCUSED).stroke.color")?
    };
    let mut notes = Vec::new();
    build::meet_corners(&field, "text_area.field(NONE).corners", &mut notes);
    for (state, home) in [
        (WidgetState::NONE, "text_area.field(NONE).fill"),
        (WidgetState::HOVER, "text_area.field(HOVER).fill"),
        (WidgetState::PRESSED, "text_area.field(PRESSED).fill"),
        (WidgetState::FOCUSED, "text_area.field(FOCUSED).fill"),
        (WidgetState::DISABLED, "text_area.field(DISABLED).fill"),
    ] {
        let part = r.text_area.field(state);
        // the resting fill is noted once, at rest
        if state != WidgetState::NONE && part.fill == field.fill {
            continue;
        }
        if let Err(e) = fill_of(&part, home) {
            notes.push(crate::Note::unmapped(e.home()));
        }
    }
    let frame = crate::accessors::field_frame(
        ui,
        id,
        &crate::accessors::FieldFrameSource {
            margin: text_area_margin(r)?,
            focus,
            own: Some(crate::accessors::OwnBorder {
                width,
                color,
                radius: radius_of(&field),
            }),
            fill: &|state| field_fills(r, state, |state| r.text_area.field(state)),
            strokeless,
            theme: r,
            fades: field.stated_fades(),
            transition: &|state| r.text_area.field(state).transition,
        },
    );
    Ok((frame, notes))
}

/// The fill of the field `at` gives, in `state` and disabled, beside `input.field`'s at rest and
/// disabled, which the `Role::Input` scope holds; `None` for a fill egui has no colour for.
pub(crate) fn field_fills(
    r: &ResolvedTheme,
    state: WidgetState,
    at: impl Fn(WidgetState) -> PartStyle,
) -> crate::accessors::OwnFill {
    let (rest, off) = (WidgetState::NONE, WidgetState::DISABLED);
    let color = |part: &PartStyle| fill_of(part, "field.fill").ok().flatten();
    crate::accessors::OwnFill {
        scope: [rest, off].map(|state| color(&r.input.field(state))),
        own: [state, off].map(|state| color(&at(state))),
    }
}

/// Lay the rest of `ui` at the text area's line, `text_area.text(NONE).line_height`
/// of `r` where the theme states one (kde-breeze's text line: Qt lays a
/// `QPlainTextEdit`'s blocks at it, kde-more.md K174), in place of the
/// single-line field's that a `Role::Input` scope lays text at
/// ([`text_area_frame`]): `Spacing::extra_text_line_spacing` is that line less
/// epaint's row of the font a `TextEdit` in `ui` is drawn in, floored at `0.0`
/// (spec §6.15). Call it in the text area's scope, before the
/// `TextEdit::multiline`. Where the theme states no such line, the line is
/// that font's size times `typography.line_height_multiplier`, the line the
/// model gives a text whose source states none (`Typography`'s documentation),
/// in place of the line the scope lays a single-line field's text at.
///
/// # Errors
///
/// [`Unmapped`] at `text_area.text(NONE).line_height` where the stated line
/// is not finite, and at `typography.line_height_multiplier` where no line is
/// stated and the multiplier gives no finite line above zero; `ui` then keeps
/// its scope's line.
pub fn text_area_line(ui: &mut egui::Ui, r: &ResolvedTheme) -> Mapped<()> {
    let text = r.text_area.text(WidgetState::NONE);
    let font = egui::FontSelection::default().resolve(ui.style());
    let line = if text.stated.contains(TextStated::LINE_HEIGHT) {
        if !text.line_height.is_finite() {
            return Err(Unmapped("text_area.text(NONE).line_height"));
        }
        text.line_height
    } else {
        let line = font.size * r.typography.line_height_multiplier;
        if !(line.is_finite() && line > 0.0) {
            return Err(Unmapped("typography.line_height_multiplier"));
        }
        line
    };
    let row = ui.ctx().fonts_mut(|f| f.row_height(&font));
    ui.spacing_mut().extra_text_line_spacing =
        crate::style::base::line_spacing(line, 1.0, Some(row));
    Ok(())
}

/// The arrow's colour [`expander_icon`] paints in at `state`,
/// `expander.arrow`'s; `None` where the theme states none.
pub(crate) fn expander_arrow(expander: &ExpanderWidget, state: WidgetState) -> Option<Color32> {
    reads::icon(&expander.arrow(state)).map(to_color32)
}

/// The expander's arrow, in `expander.arrow`'s colour in the state the header
/// is in (`HOVER`, `PRESSED`, `FOCUSED`, `DISABLED`), for
/// `CollapsingHeader::icon` (`egui/src/containers/collapsing_header.rs:480`),
/// egui's own arrow where the theme states no colour. A disabled header under
/// the pointer is asked at `HOVER` too where the theme runs its buttons as
/// Qt's (`button.interaction` `QAbstractButton`), whose disabled controls take
/// the pointer's look (kde-more.md K223). egui's own arrow,
/// `egui::collapsing_header::paint_default_icon` (`:336`), fills with the
/// `fg_stroke.color` of the state it is in (`:337`, `:351-355`), which is
/// the header text's colour too. The closure sets that colour to the
/// arrow's in all five `widgets` states of a copy of the `Ui`'s style,
/// calls `paint_default_icon` — egui's shape, egui's rotation — and
/// restores the `Ui`'s previous `Arc<Style>` with `Ui::set_style`
/// (`egui/src/ui.rs:387`), because it is handed the header's parent `Ui`
/// (`:592`), whose later widgets must not see the change. Owns the theme's
/// `expander`, so it is `'static` as `icon` requires.
#[must_use = "hand the closure to CollapsingHeader::icon"]
pub fn expander_icon(r: &ResolvedTheme) -> impl Fn(&mut egui::Ui, f32, &egui::Response) + 'static {
    let expander = r.expander.clone();
    let qt = r.button.interaction == Some(ButtonInteraction::QAbstractButton);
    crate::accessors::expander_icon_from(move |response| {
        let mut state = WidgetState::NONE;
        let hovered = if response.enabled() {
            response.hovered()
        } else {
            state |= WidgetState::DISABLED;
            qt && response.contains_pointer()
        };
        if hovered {
            state |= WidgetState::HOVER;
        }
        if response.is_pointer_button_down_on() {
            state |= WidgetState::PRESSED;
        }
        if response.has_focus() {
            state |= WidgetState::FOCUSED;
        }
        expander_arrow(&expander, state)
    })
}

/// The state a mixed check box's indicator and mark are asked in:
/// `INDETERMINATE` where a rule of `r` states anything of either for it,
/// alone or with `HOVER`, `PRESSED` or `DISABLED`, else `CHECKED`. A theme
/// that says nothing of a mixed box answers `INDETERMINATE` with the
/// unchecked one, on which the mixed mark, drawn in the checked box's
/// colour, cannot be seen.
#[must_use]
pub fn mixed_checkbox_state(r: &ResolvedTheme) -> WidgetState {
    use WidgetState as S;
    let mixed = S::INDETERMINATE;
    let stated = [S::NONE, S::HOVER, S::PRESSED, S::DISABLED]
        .into_iter()
        .any(|with| {
            let q = StyleQuery::new(mixed | with).asking(mixed);
            let (part, mark) = (r.checkbox.indicator(q), r.checkbox.checkmark(q));
            !part.from_state.is_empty() || !mark.from_state.is_empty()
        });
    if stated { mixed } else { S::CHECKED }
}

/// Lay the mixed check box of `r` over `visuals`, the visuals of a scope
/// that draws the unchecked box (the atlas's `Role::Checkbox` `Normal`
/// cell of `scheme`), for a `Checkbox::indeterminate` drawn in it. egui
/// draws a mixed box as its unchecked one with a dash in the mark's stroke
/// (egui 0.37.0 `src/widgets/checkbox.rs:135-141`), and the atlas has no
/// cell for it, so what the theme states for `INDETERMINATE` is laid over
/// the unchecked box per call: the indicator's fill and outline as the
/// atlas lays the checked box's over the unchecked one, a translucent
/// outline drawn over the fill under it, and the mark's colour and width;
/// a hovered or pressed value the theme states for `HOVER` or `PRESSED`
/// by 0.8.0 spec §2's two queries (`from_state`: the flag alone, or the combined
/// state asking it) is the combined state's, an unstated one egui's own
/// treatment of the hover or the press in `scheme` (0.8.0 spec §10, rule 0). Where no
/// rule states anything for `INDETERMINATE`, the checked box is laid so
/// ([`mixed_checkbox_state`]), its mark the dash. Returns
/// the notes on values written otherwise than stated, as the atlas's.
#[must_use = "the notes report values written otherwise than stated"]
pub fn mixed_checkbox(
    r: &ResolvedTheme,
    scheme: egui::Theme,
    visuals: &mut egui::Visuals,
) -> Vec<crate::Note> {
    let own = egui::Theme::default_style(scheme);
    let mut notes = Vec::new();
    crate::style::variants::mixed_cell(
        visuals,
        &build::mixed_box(r, &mut notes),
        crate::style::states::Unstated::Egui(&own.visuals.widgets),
        &mut notes,
    );
    notes
}

/// Lay the flat button of `r` over `visuals`, the visuals of the scope a
/// flat button is drawn in, for a `Button::frame_when_inactive(false)`
/// drawn in it, which egui draws unframed at rest and framed in its
/// hovered and `active` entries (egui 0.37.0
/// `src/theme/default_style.rs:77-87`). The atlas has no cell for the flat
/// button, so its states are laid over the scope per call: under the
/// pointer the fill, label colour and outline `button.body(HOVER;
/// variant=Flat)` and `button.label(HOVER; variant=Flat)` state; pressed or
/// focused, which egui draws alike (`active`, `Widgets::style`,
/// `src/style.rs:1383-1394`), `PRESSED`'s fill, label colour and outline, a
/// keyboard focus being the install plugin's ring. Each value is the one a
/// rule states for the state (0.8.0 spec §2, `from_state`; a rule that names no
/// variant is the flat button's too), an unstated one egui's own treatment
/// of the hover or the press in `scheme` (0.8.0 spec §10, rule 0). Returns the
/// notes on values written otherwise than stated, as the atlas's.
#[must_use = "the notes report values written otherwise than stated"]
pub fn flat_button(
    r: &ResolvedTheme,
    scheme: egui::Theme,
    visuals: &mut egui::Visuals,
) -> Vec<crate::Note> {
    let own = egui::Theme::default_style(scheme);
    let mut notes = Vec::new();
    crate::style::variants::flat_cell(
        &mut visuals.widgets,
        &build::flat_button(r, &mut notes),
        crate::style::states::Unstated::Egui(&own.visuals.widgets),
        &mut notes,
    );
    notes
}

/// Lay the drop zone of `r` over `visuals`, the visuals of the scope
/// `Ui::dnd_drop_zone` is called in with a frame of no fill and no line of its
/// own: egui then paints the zone in its `inactive` entry, whose `bg_fill` is
/// the scroll handle's in every scope of the atlas, and in `active` under what
/// may be dropped there. The zone is the theme's list surface,
/// `list.container(NONE)`, and under what may be dropped it takes the fill a
/// rule states for a row under it, `list.row(DROP_TARGET)`, and
/// `list.drop_indicator`'s line; what the theme states none of is egui's own
/// in `scheme`. Call it in a scope of the zone alone: a button, a check box or
/// a scroll bar in that scope would be painted from the same entries, so the
/// zone's contents take the style outside it back (`Ui::set_style`). Returns
/// the notes on values written otherwise than stated, as the atlas's.
#[must_use = "the notes report values written otherwise than stated"]
pub fn drop_zone(
    r: &ResolvedTheme,
    scheme: egui::Theme,
    visuals: &mut egui::Visuals,
) -> Vec<crate::Note> {
    let own = egui::Theme::default_style(scheme);
    let mut notes = Vec::new();
    crate::style::variants::drop_zone_cell(
        &mut visuals.widgets,
        &build::drop_zone(r, &mut notes),
        &own.visuals.widgets,
        &mut notes,
    );
    notes
}

/// The icon size for a context, in logical pixels (`icons.sizes.small`,
/// `.toolbar`, `.panel`, `.dialog`, `.large`), for
/// `Image::fit_to_exact_size(Vec2::splat(..))` (`egui/src/widgets/image.rs:177`).
/// Do **not** pre-multiply by `Context::pixels_per_point`.
///
/// # Errors
///
/// [`Unmapped`] where the theme states no size for the context.
pub fn icon_size(r: &ResolvedTheme, context: crate::icons::IconContext) -> Mapped<f32> {
    use crate::icons::IconContext as C;
    let s = &r.icons.sizes;
    match context {
        C::Small => stated(s.small, "icons.sizes.small"),
        C::Toolbar => stated(s.toolbar, "icons.sizes.toolbar"),
        C::Panel => stated(s.panel, "icons.sizes.panel"),
        C::Dialog => stated(s.dialog, "icons.sizes.dialog"),
        C::Large => stated(s.large, "icons.sizes.large"),
    }
}
