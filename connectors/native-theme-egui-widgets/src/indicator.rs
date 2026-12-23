//! The indicator of a check box or a radio button whose theme states how it is painted or how
//! it changes: its fill and line pass by pass (`native_theme::indicator_passes`), and how far
//! its check has come (the 0.8.3 shared specification, "How a stated indicator transition is
//! drawn"; `docs/todo_v0.8.3_correct-values-facts/kde-more.md` K178, K179, K211).

use native_theme_egui::native_theme::{
    IndicatorFill, IndicatorPass, PartStated, PartStyle, ResolvedTheme, Stroke, StrokeAlign,
    WidgetState,
};
use native_theme_egui::{FlagFades, egui};

use crate::motion::way;
use crate::{fade, reads};

/// What an indicator's widget states beside its part: `checked_fill_alpha`, `hover_line_over`.
pub(crate) type Stated = (Option<f32>, Option<bool>);

/// An indicator in one pass.
pub(crate) struct Indicator {
    passes: Vec<IndicatorPass>,
    /// How far on the check is, 0 to 1, while it is on its way; `None` at its end.
    pub(crate) check: Option<f32>,
    /// How far from the line's outer edge a fill ends, as a share of the line's width.
    under_line: f32,
}

/// Where the fill of `part` ends under its line, as a share of the line's width from its outer
/// edge, the part's, which the line lies inside at every alignment: 0 under a line inside the
/// fill, half under one centred on the fill's edge, 1 under one outside it, and where the part
/// states no line of this version's, as egui ends it.
pub(crate) fn under_line(part: &PartStyle) -> f32 {
    let align = match part.stroke.prevailing() {
        Stroke::Uniform { align, .. } => align,
        _ => StrokeAlign::Outside,
    };
    share_under(align)
}

/// [`under_line`] for a line `part` states on some of its sides alone, which its own `align`
/// places; a line of every side as [`under_line`] reads it.
#[cfg(feature = "tables")]
pub(crate) fn under_side_line(part: &PartStyle) -> f32 {
    match &part.stroke {
        Stroke::Complex(sides) => share_under(sides.align),
        _ => under_line(part),
    }
}

/// The share of a line's width from its outer edge at which a fill ends under a line of `align`.
fn share_under(align: StrokeAlign) -> f32 {
    match align {
        StrokeAlign::Inside => 0.0,
        StrokeAlign::Center => 0.5,
        _ => 1.0,
    }
}

/// Whether the theme states of an indicator, `rest` at its base, more than a fill and a line to
/// change at once: then this module paints it, else egui does.
pub(crate) fn stated(rest: &PartStyle, (alpha, over): Stated) -> bool {
    rest.stated_fades().is_some()
        || rest.transition.is_some()
        || alpha.is_some()
        || over == Some(true)
}

/// The radius the theme states for `part`'s corners where that is no whole number of points,
/// which egui's own boxes round.
pub(crate) fn fractional_radius(part: &PartStyle) -> Option<f32> {
    reads::radius_of(part).filter(|r| *r > 0.0 && r.is_finite() && r.fract() > 0.0)
}

impl Indicator {
    /// The indicator of the widget `id` at `state` in this pass, `rest` its part at its base and
    /// `now` the part at `state`, whose transition the check goes by. Call it once per pass, in
    /// every pass the widget is drawn in.
    pub(crate) fn of(
        ctx: &egui::Context,
        id: egui::Id,
        r: &ResolvedTheme,
        (rest, now): (&PartStyle, &PartStyle),
        state: WidgetState,
        (alpha, over): Stated,
    ) -> Self {
        let fades = FlagFades::of(
            ctx,
            (id, None),
            r,
            rest.stated_fades().unwrap_or_default(),
            state,
        );
        let check = FlagFades::check(ctx, id, r, way(rest, now), state);
        Self {
            passes: fades.indicator_passes(check, alpha, over),
            check: check.map(|(_, come)| come),
            under_line: under_line(now),
        }
    }

    /// Paints the fill and the line, pass by pass, in `outline`: `look` the fill and the line of
    /// the indicator at a state ([`Outline::paint`]).
    pub(crate) fn paint(
        &self,
        painter: &egui::Painter,
        outline: Outline,
        look: impl Fn(WidgetState) -> (egui::Color32, egui::Stroke),
    ) {
        let line_at = |states: &[(WidgetState, f32)]| {
            let line = FlagFades::<PartStated>::mix_lines(states, |state| Some(look(state).1));
            line.unwrap_or(egui::Stroke::NONE)
        };
        for pass in &self.passes {
            let line = line_at(&pass.line);
            let fill = match &pass.fill {
                Some(IndicatorFill::Looks(states)) => {
                    FlagFades::<PartStated>::mix_fills(states, |state| Some(look(state).0))
                }
                Some(IndicatorFill::LineColor { states, alpha }) => {
                    Some(line_at(states).color.gamma_multiply(*alpha))
                }
                _ => None,
            };
            let fill = fill.map(|fill| fill.gamma_multiply(pass.opacity));
            let line = egui::Stroke::new(line.width, line.color.gamma_multiply(pass.opacity));
            outline.paint(painter, fill, line, self.under_line);
        }
    }
}

/// The edge of a part this crate paints itself: an indicator, a switch's track or thumb, a
/// slider's handle, a busy bar, a table's frame or the highlight of its row.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Outline {
    Box(egui::Rect, egui::CornerRadius),
    /// A box whose corners' radius is no whole number of points, which egui's `CornerRadius`
    /// cannot hold.
    Rounded(egui::Rect, f32),
    /// Its centre and its radius.
    Circle(egui::Pos2, f32),
}

impl Outline {
    /// The box `rect` of `part`, at the radius its theme states, the style's `corners` where
    /// that is a whole number of points, or none is stated.
    pub(crate) fn stated_box(
        rect: egui::Rect,
        part: &PartStyle,
        corners: egui::CornerRadius,
    ) -> Self {
        match fractional_radius(part) {
            Some(radius) => Self::Rounded(rect, radius),
            None => Self::Box(rect, corners),
        }
    }

    /// A box on the pixels egui's own would lie on
    /// (`TessellationOptions::round_rects_to_pixels`).
    pub(crate) fn snapped(self, painter: &egui::Painter) -> Self {
        use egui::emath::GuiRounding as _;
        if !painter
            .ctx()
            .tessellation_options(|o| o.round_rects_to_pixels)
        {
            return self;
        }
        let on_pixels = |rect: egui::Rect| rect.round_to_pixels(painter.pixels_per_point());
        match self {
            Self::Box(rect, corners) => Self::Box(on_pixels(rect), corners),
            Self::Rounded(rect, radius) => Self::Rounded(on_pixels(rect), radius),
            circle => circle,
        }
    }

    /// Paints `fill` and over it `line` ([`Self::shapes`]).
    pub(crate) fn paint(
        self,
        painter: &egui::Painter,
        fill: Option<egui::Color32>,
        line: egui::Stroke,
        under_line: f32,
    ) {
        painter.extend(self.shapes(painter, fill, line, under_line));
    }

    /// `fill` and over it `line`, as `painter` draws them: the line inside the edge, the fill a
    /// shape of its own, which ends `under_line` of the line's width in from the edge
    /// ([`under_line`]), its corners' radii less by as much. A line narrower than a physical
    /// pixel is one pixel wide at that share of its alpha. An opaque line in the fill's colour is
    /// one shape with it.
    pub(crate) fn shapes(
        self,
        painter: &egui::Painter,
        fill: Option<egui::Color32>,
        line: egui::Stroke,
        under_line: f32,
    ) -> Vec<egui::Shape> {
        let outline = self.snapped(painter);
        let fill = fill.filter(|fill| *fill != egui::Color32::TRANSPARENT);
        // an opaque line in the fill's own colour: one shape, as the pixels of a round corner
        // that the fill and the line each cover partly show the ground between them
        if fill == Some(line.color) && line.color.is_opaque() && !line.is_empty() {
            return vec![outline.filled(0.0, line.color)];
        }
        let pixels = line.width * painter.pixels_per_point();
        let drawn = if pixels < 1.0 {
            let width = 1.0 / painter.pixels_per_point();
            egui::Stroke::new(width, line.color.gamma_multiply(pixels))
        } else {
            line
        };
        let fill = fill.map(|fill| outline.filled(under_line * line.width, fill));
        let line = (!line.is_empty()).then(|| outline.lined(drawn));
        fill.into_iter().chain(line).collect()
    }

    /// This shape `inset` from its edge, filled.
    pub(crate) fn filled(self, inset: f32, fill: egui::Color32) -> egui::Shape {
        match self {
            Self::Box(rect, corners) => {
                let (rect, corners) = inset_box(rect, corners, inset);
                egui::epaint::RectShape::filled(rect, corners, fill)
                    .with_round_to_pixels(false)
                    .into()
            }
            Self::Rounded(rect, radius) => {
                let path = rounded(rect, radius, inset);
                egui::Shape::convex_polygon(path, fill, egui::Stroke::NONE)
            }
            Self::Circle(centre, radius) => {
                egui::Shape::circle_filled(centre, (radius - inset).max(0.0), fill)
            }
        }
    }

    /// `line` inside the edge.
    pub(crate) fn lined(self, line: egui::Stroke) -> egui::Shape {
        match self {
            Self::Box(rect, corners) => {
                egui::Shape::rect_stroke(rect, corners, line, egui::StrokeKind::Inside)
            }
            Self::Rounded(rect, radius) => {
                egui::Shape::closed_line(rounded(rect, radius, 0.5 * line.width), line)
            }
            // epaint strokes a circle outside its radius, and draws none whose radius is not above
            // 0 (`tessellator.rs`, `tessellate_circle`): a line as wide as the radius fills it
            Self::Circle(centre, radius) if radius > line.width => {
                egui::Shape::circle_stroke(centre, radius - line.width, line)
            }
            Self::Circle(centre, radius) => egui::Shape::circle_filled(centre, radius, line.color),
        }
    }
}

/// The outline of `rect` rounded by `radius`, `inset` from its edge, as epaint itself lays a
/// rectangle's.
fn rounded(rect: egui::Rect, radius: f32, inset: f32) -> Vec<egui::Pos2> {
    let corners = egui::epaint::CornerRadiusF32::same((radius - inset).max(0.0));
    let shape = egui::epaint::RoundedRect::new(rect.shrink(inset), corners);
    let mut path = Vec::new();
    egui::epaint::tessellator::path::rounded_rectangle(&mut path, shape);
    path
}

/// `rect` inset by `part`'s margin where stated, a side that is not a length not inset.
pub(crate) fn inset(rect: egui::Rect, part: &PartStyle) -> egui::Rect {
    let m = part.margin;
    let side = |bit: PartStated, v: f32| {
        part.stated
            .contains(bit)
            .then_some(v)
            .and_then(crate::scope::length)
    };
    let mut lit = rect;
    if let Some(v) = side(PartStated::MARGIN_LEFT, m.left) {
        lit.min.x += v;
    }
    if let Some(v) = side(PartStated::MARGIN_TOP, m.top) {
        lit.min.y += v;
    }
    if let Some(v) = side(PartStated::MARGIN_RIGHT, m.right) {
        lit.max.x -= v;
    }
    if let Some(v) = side(PartStated::MARGIN_BOTTOM, m.bottom) {
        lit.max.y -= v;
    }
    lit
}

/// An `item_focus` part's fill and line, `part` asked for a view's current item, in the item's
/// box `rect` inset by its margin and rounded by its corners; none where it states neither.
/// `home`: where a fill egui cannot paint is noted.
pub(crate) fn item_focus_shapes(
    painter: &egui::Painter,
    part: &PartStyle,
    rect: egui::Rect,
    home: &'static str,
) -> Vec<egui::Shape> {
    let fill = reads::fill_of(part, home).ok().flatten();
    let line = match (reads::stroke_width_of(part), reads::stroke_color_of(part)) {
        (Some(width), Some(colour)) if width > 0.0 => egui::Stroke::new(width, colour),
        _ => egui::Stroke::NONE,
    };
    if fill.is_none() && line.is_empty() {
        return Vec::new();
    }
    let square = egui::CornerRadius::ZERO;
    let corners = reads::radius_of(part).map_or(square, |radius| {
        native_theme_egui::convert::to_corner_radius(square, radius)
    });
    Outline::Box(inset(rect, part), corners).shapes(painter, fill, line, under_line(part))
}

/// `rect` and its `corners` `inset` from the edge, egui's radii whole points.
pub(crate) fn inset_box(
    rect: egui::Rect,
    corners: egui::CornerRadius,
    inset: f32,
) -> (egui::Rect, egui::CornerRadius) {
    let corner = |radius: u8| (f32::from(radius) - inset).max(0.0).round() as u8;
    let corners = egui::CornerRadius {
        nw: corner(corners.nw),
        ne: corner(corners.ne),
        sw: corner(corners.sw),
        se: corner(corners.se),
    };
    (rect.shrink(inset), corners)
}

/// The fill and the line the theme states of `part`, `own`'s where it states none; those of a
/// disabled widget faded over `ground`, the colour under it, where its cells are
/// ([`fade::fade_as_one`]).
pub(crate) fn look_of(
    ui: &egui::Ui,
    part: &PartStyle,
    own: &egui::style::WidgetVisuals,
    ground: Option<egui::Color32>,
) -> (egui::Color32, egui::Stroke) {
    let stated = reads::fill_of(part, "indicator.fill").ok().flatten();
    let width = reads::stroke_width_of(part).unwrap_or(own.bg_stroke.width);
    let color = reads::stroke_color_of(part);
    let alpha = ui.visuals().disabled_alpha();
    let ground = ground.filter(|_| !ui.is_enabled() && alpha < 1.0);
    let under = ground.map(|ground| ground.blend(stated.unwrap_or(own.bg_fill)));
    let faded = |color: egui::Color32| match ground.zip(under) {
        Some((ground, under)) => fade::faded(ground, under.blend(color), alpha),
        None => color,
    };
    // `own` is faded already
    (
        stated.map_or(own.bg_fill, faded),
        egui::Stroke::new(width, color.map_or(own.bg_stroke.color, faded)),
    )
}

/// Takes the box or the circle and the mark egui would draw out of `ui`'s entries, the label's
/// colour kept: what this crate paints in their place stands alone.
pub(crate) fn hide(ui: &mut egui::Ui, label: egui::Color32) {
    hide_mark(ui, label);
    each_entry(ui.visuals_mut(), |entry| {
        entry.bg_fill = egui::Color32::TRANSPARENT;
        entry.weak_bg_fill = egui::Color32::TRANSPARENT;
        entry.bg_stroke.color = egui::Color32::TRANSPARENT;
    });
}

/// Takes the mark alone out of them, as [`hide`].
pub(crate) fn hide_mark(ui: &mut egui::Ui, label: egui::Color32) {
    let visuals = ui.visuals_mut();
    visuals.override_text_color.get_or_insert(label);
    each_entry(visuals, |entry| {
        entry.fg_stroke.color = egui::Color32::TRANSPARENT;
    });
}

/// `change` made to every entry egui draws a widget's states from.
fn each_entry(visuals: &mut egui::Visuals, change: impl Fn(&mut egui::style::WidgetVisuals)) {
    let w = &mut visuals.widgets;
    for entry in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        change(entry);
    }
}
