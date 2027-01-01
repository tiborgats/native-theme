//! The indicator of a check box or a radio button whose theme states how it is painted or how
//! it changes: its fill and line pass by pass (`native_theme::indicator_passes`), and how far
//! its check has come (the 0.8.3 shared specification, "How a stated indicator transition is
//! drawn"; `docs/todo_v0.8.3_correct-values-facts/kde-more.md` K178, K179, K211).

use native_theme_egui::native_theme::{
    IndicatorFill, IndicatorPass, PartStated, PartStyle, RasterRule, ResolvedTheme, Stroke,
    StrokeAlign, WidgetState,
};
use native_theme_egui::{FlagFades, ThemeAtlas, egui};

use crate::fade::{self, OwnParts};
use crate::motion::way;
use crate::{layers, reads};

/// What an indicator's widget states beside its part: `checked_fill_alpha`, `hover_line_over`.
pub(crate) type Stated = (Option<f32>, Option<bool>);

/// An indicator in one pass.
pub(crate) struct Indicator {
    passes: Vec<IndicatorPass>,
    /// How far on the check is, 0 to 1, while it is on its way; `None` at its end.
    pub(crate) check: Option<f32>,
    /// How far from the line's outer edge a fill ends, as a share of the line's width.
    under_line: f32,
    /// How far inside the outline the line's centre lies ([`line_inset`]).
    inset: Option<f32>,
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

/// How far inside its outline `part` lays its line's centre, where it states it
/// (`PartStyle::stroke_inset`, Breeze's frame pen: kde-more.md K215, probe FP); `None`: half the
/// line's width, as egui lays a line inside its box.
pub(crate) fn line_inset(part: &PartStyle) -> Option<f32> {
    part.stroke_inset.filter(|inset| inset.is_finite())
}

/// How far inside its edge `part` lays the centre of its line `width` wide: [`line_inset`] where
/// stated, else half the width (`PartStyle::stroke_inset`).
pub(crate) fn line_centre(part: &PartStyle, width: f32) -> f32 {
    let half = 0.5 * width;
    line_inset(part).unwrap_or(half)
}

/// Where the fill and the line of `part` laid in its box `rect` are cut, where it states a clip
/// (`PartStyle::clip`): for `PartClip::DevicePixelBox`, the box on whole device pixels at
/// `pixels_per_point`, each edge's device place rounded to the nearest pixel, halves away from
/// zero, the pixels from the smaller rounded edge up to the larger drawn, each at the coverage
/// the shapes give it, those outside not at all (Qt's `qt_clip_rect`, kde-more.md K217, K449);
/// `None` where the part states no clip.
#[cfg(any(feature = "tables", test))]
pub(crate) fn clip_box(
    part: &PartStyle,
    rect: egui::Rect,
    pixels_per_point: f32,
) -> Option<egui::Rect> {
    match part.clip? {
        native_theme_egui::native_theme::PartClip::DevicePixelBox => {
            let on_pixels = |v: f32| (v * pixels_per_point).round() / pixels_per_point;
            Some(egui::Rect::from_min_max(
                egui::pos2(on_pixels(rect.min.x), on_pixels(rect.min.y)),
                egui::pos2(on_pixels(rect.max.x), on_pixels(rect.max.y)),
            ))
        }
        _ => None,
    }
}

/// The parts of a logical pixel a length is taken to before it is compared or rounded: the
/// frame-pen design sums a round layout to 1/1024 px before it rounds (its section 5).
pub(crate) const GRID: f32 = 1024.0;

/// Whether a line `width` wide whose centre lies `at` inside its edge lies on Qt's path at a
/// stated inset rather than where egui lays a line inside its box, half its width in: `at` off
/// the half by half a step of the [`GRID`] or more, so an inset a rounding away from the half
/// keeps egui's box: Breeze's pen 1.001 at its stated 0.5005 lies on its own half, egui's box; a
/// 1.0 pen at 0.5005 lies 0.0005 off its half, 0.512 of a step, Qt's path, 0.012 of a step past
/// the threshold.
pub(crate) fn off_half(at: f32, width: f32) -> bool {
    (at - 0.5 * width).abs() * GRID >= 0.5
}

/// How far inside the edge a fill ends under a line `width` wide whose centre lies `at` inside
/// it: `under_line`'s share of the width, moved by as much as `at` lies from half the width; at
/// the edge under a line inside the fill, and where there is no line.
pub(crate) fn fill_end(width: f32, under_line: f32, at: f32) -> f32 {
    if under_line > 0.0 && width > 0.0 {
        under_line * width + at - 0.5 * width
    } else {
        0.0
    }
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

/// `part`, whose box is a circle, with its corners circular: a circle has no continuous corner.
fn round(part: &PartStyle) -> PartStyle {
    let mut part = part.clone();
    part.corners.curve = native_theme_egui::native_theme::CornerCurve::Circular;
    part
}

/// Whether `part`, whose box is a circle, states of it what egui's circle cannot hold
/// ([`native_theme_egui::needs_part_box`]).
pub(crate) fn circle_needs_part_box(part: &PartStyle) -> bool {
    native_theme_egui::needs_part_box(&round(part))
}

/// Whether `part` states rounder corners than `own`, the ones egui would draw: egui cuts a check
/// box's radius to three tenths of its side (egui 0.38.0 `src/theme/default_style.rs`,
/// `StyleProvider<CheckboxStyle>`).
pub(crate) fn past_eguis_corner(part: &PartStyle, own: egui::CornerRadius) -> bool {
    reads::radius_of(part)
        .is_some_and(|radius| native_theme_egui::convert::to_corner_radius(own, radius).nw > own.nw)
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
            inset: line_inset(now),
        }
    }

    /// Paints the fill and the line, pass by pass, in `outline`: `look` the fill and the line of
    /// the indicator at a state, `now` the part at the state it is in, as which a pass in that
    /// state's own colours is drawn ([`Outline::paint_part`]).
    pub(crate) fn paint(
        &self,
        painter: &egui::Painter,
        outline: Outline,
        now: &PartStyle,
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
            outline.paint_part(painter, now, fill, line, (self.under_line, self.inset));
        }
    }
}

/// How an [`Outline`] is laid on Qt's path ([`Outline::path`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct OnPath {
    /// epaint's tolerance for flattening the path's curves.
    tolerance: f32,
    /// Whether an over-long corner is cut per axis, as Qt's `drawRoundedRect` cuts it, where the
    /// theme states `layout.raster_rule` `QtRaster`; else to half the shorter side, as epaint
    /// cuts it ([`native_theme_egui::pixels::epaint_cut`]).
    per_axis: bool,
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
    /// none is stated.
    pub(crate) fn stated_box(
        rect: egui::Rect,
        part: &PartStyle,
        corners: egui::CornerRadius,
    ) -> Self {
        match fractional_radius(part) {
            Some(radius) => Self::Rounded(rect, radius),
            None => {
                let stated = reads::radius_of(part)
                    .map(|radius| native_theme_egui::convert::to_corner_radius(corners, radius));
                Self::Box(rect, stated.unwrap_or(corners))
            }
        }
    }

    /// A box on the pixels egui's own would lie on
    /// (`TessellationOptions::round_rects_to_pixels`); left at its logical place where Qt's
    /// raster lays it there ([`Self::at_logical_place`]).
    pub(crate) fn snapped(self, painter: &egui::Painter) -> Self {
        use egui::emath::GuiRounding as _;
        if Self::at_logical_place(painter)
            || !painter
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

    /// Paints `fill` and over it `line` ([`Self::shapes_at`]).
    pub(crate) fn paint(
        self,
        painter: &egui::Painter,
        fill: Option<egui::Color32>,
        line: egui::Stroke,
        under_line: f32,
    ) {
        self.paint_at(painter, fill, line, (under_line, None));
    }

    /// [`Self::paint`] with the line's centre `inset` inside the edge where that is stated
    /// ([`Self::shapes_at`]). Where a box is laid at its logical place
    /// ([`Self::at_logical_place`]), cut to its device pixels as Qt's painter clips a widget
    /// ([`Self::device_clip`]).
    pub(crate) fn paint_at(
        self,
        painter: &egui::Painter,
        fill: Option<egui::Color32>,
        line: egui::Stroke,
        bed: (f32, Option<f32>),
    ) {
        let shapes = self.shapes_at(painter, fill, line, bed);
        let clip = Self::at_logical_place(painter)
            .then(|| self.device_clip(painter.pixels_per_point()))
            .flatten();
        match clip {
            Some(clip) => painter.with_clip_rect(clip).extend(shapes),
            None => painter.extend(shapes),
        }
    }

    /// [`Self::paint_at`] of `part`'s own box: where the theme states of it what egui's rectangle
    /// cannot hold, a linear gradient, sides of their own or a continuous corner, drawn so
    /// ([`crate::part_boxes::shape`]). A circle has no continuous corner.
    pub(crate) fn paint_part(
        self,
        painter: &egui::Painter,
        part: &PartStyle,
        fill: Option<egui::Color32>,
        line: egui::Stroke,
        bed: (f32, Option<f32>),
    ) {
        match self.part_shape(painter, part, fill, line) {
            Some(shape) => {
                painter.add(shape);
            }
            None => self.paint_at(painter, fill, line, bed),
        }
    }

    /// The shape [`Self::paint_part`] paints of `part`'s own box; `None` where the theme states
    /// of it no more than egui's rectangle or circle holds.
    pub(crate) fn part_shape(
        self,
        painter: &egui::Painter,
        part: &PartStyle,
        fill: Option<egui::Color32>,
        line: egui::Stroke,
    ) -> Option<egui::Shape> {
        let whole = |radius: f32| radius.round().clamp(0.0, f32::from(u8::MAX)) as u8;
        let (rect, corners, circle) = match self.snapped(painter) {
            Self::Box(rect, corners) => (rect, corners, false),
            Self::Rounded(rect, radius) => (rect, whole(radius).into(), false),
            Self::Circle(centre, radius) => (
                egui::Rect::from_center_size(centre, egui::Vec2::splat(radius + radius)),
                u8::MAX.into(),
                true,
            ),
        };
        let filled = fill.unwrap_or_default();
        let painted =
            egui::epaint::RectShape::new(rect, corners, filled, line, egui::StrokeKind::Inside)
                .with_round_to_pixels(false);
        let on = native_theme_egui::PixelGrid::of(painter.ctx());
        // whole: a painter fades what it is given
        let shape = |part| crate::part_boxes::shape(&painted, part, on, 1.0);
        if circle {
            shape(&round(part))
        } else {
            shape(part)
        }
    }

    /// Whether the theme installed in `painter`'s context lays a box at its logical place, not
    /// on the device pixels egui would round it to: below scale 1 where it states
    /// `layout.raster_rule` `QtRaster`, as Qt's antialiased pen and fill lay a frame on one
    /// logical place at every scale (kde-more.md K390: D42's list frame, K162's focus frame,
    /// K266's, K328's and K172's at 0.9 to 0.5), its clip on whole device pixels (K449, probe
    /// G8: a table cell's pen and fill at the cell's exact edges, cut by its clip; K450, K451,
    /// probe G9: the focus rectangle's and the hover box's paths at their logical places, the
    /// clips snapped).
    pub(crate) fn at_logical_place(painter: &egui::Painter) -> bool {
        let ctx = painter.ctx();
        painter.pixels_per_point() < 1.0
            && ThemeAtlas::from_ctx(ctx)
                .as_ref()
                .and_then(|atlas| atlas.resolved(ctx))
                .is_some_and(|r| r.layout.raster_rule == Some(RasterRule::QtRaster))
    }

    /// A box's device pixels at `pixels_per_point`, as Qt's painter clips a widget there (rule
    /// CHILD, `native_theme_egui::pixels::DeviceBox::of_widget`), in logical pixels; `None` for
    /// a circle, or where it holds no pixel.
    fn device_clip(self, pixels_per_point: f32) -> Option<egui::Rect> {
        let rect = match self {
            Self::Box(rect, _) | Self::Rounded(rect, _) => rect,
            Self::Circle(..) => return None,
        };
        native_theme_egui::pixels::DeviceBox::of_widget(rect, pixels_per_point)?.to_rect()
    }

    /// `fill` and over it `line`, as `painter` draws them: the line inside the edge, the fill a
    /// shape of its own, which ends `under_line` of the line's width in from the edge
    /// ([`under_line`]), its corners' radii less by as much. A line narrower than a device pixel
    /// keeps its width: the connector's install plugin lays it as Qt's thin line drawer does
    /// (`native_theme_egui::pixels`, `thin_strokes`), the one place thin lines are laid. An opaque
    /// line in the fill's colour is one shape with it.
    ///
    /// The line's centre lies `inset` inside the edge where that is stated ([`line_inset`]; half
    /// the line's width where it is `None`), the fill ending as far from the line's centre as
    /// `under_line` ends it at that width ([`fill_end`]): a box's path then built as Qt's
    /// `drawRoundedRect` builds it (`native_theme_egui::pixels::rounded_box`), its corners less
    /// the inset cut to half the path's side on each axis alone where the theme states
    /// `layout.raster_rule` `QtRaster`, as they are too where that cut is not epaint's circular
    /// one (a corner longer than half the shorter side of a box that is no square,
    /// `native_theme::CornerRadius`); else cut as epaint cuts them.
    pub(crate) fn shapes_at(
        self,
        painter: &egui::Painter,
        fill: Option<egui::Color32>,
        line: egui::Stroke,
        (under_line, inset): (f32, Option<f32>),
    ) -> Vec<egui::Shape> {
        let outline = self.snapped(painter);
        let fill = fill.filter(|fill| *fill != egui::Color32::TRANSPARENT);
        let half = 0.5 * line.width;
        // with no line the inset places nothing (`PartStyle::stroke_inset`)
        let inset = inset.filter(|_| line.width > 0.0);
        let at = inset.unwrap_or(half);
        let path = outline.path(painter, at, off_half(at, line.width));
        // an opaque line in the fill's own colour: one shape, as the pixels of a round corner
        // that the fill and the line each cover partly show the ground between them
        if fill == Some(line.color) && line.color.is_opaque() && !line.is_empty() {
            return vec![outline.filled_at(0.0, line.color, path)];
        }
        let end = fill_end(line.width, under_line, at);
        let fill = fill.map(|fill| outline.filled_at(end, fill, path));
        let line = (!line.is_empty()).then(|| outline.lined_at(painter, line, at, path));
        fill.into_iter().chain(line).collect()
    }

    /// How this box is laid on Qt's path ([`Self::shapes_at`]), where its line's centre `at`
    /// inside its edge is `moved` from half the line's width, where egui lays it, or, where the
    /// theme states `layout.raster_rule` `QtRaster`, its corners are cut per axis
    /// ([`Self::cut_per_axis`]); `None`: as egui lays a box.
    pub(crate) fn path(self, painter: &egui::Painter, at: f32, moved: bool) -> Option<OnPath> {
        let ctx = painter.ctx();
        let per_axis = ThemeAtlas::from_ctx(ctx)
            .as_ref()
            .and_then(|atlas| atlas.resolved(ctx))
            .is_some_and(|r| r.layout.raster_rule == Some(RasterRule::QtRaster));
        (moved || (per_axis && self.cut_per_axis(at))).then(|| OnPath {
            tolerance: ctx.tessellation_options(|o| o.bezier_tolerance),
            per_axis,
        })
    }

    /// A box and its corners' radii.
    pub(crate) fn radii(self) -> Option<(egui::Rect, egui::epaint::CornerRadiusF32)> {
        match self {
            Self::Box(rect, corners) => Some((rect, corners.into())),
            Self::Rounded(rect, radius) => {
                Some((rect, egui::epaint::CornerRadiusF32::same(radius)))
            }
            Self::Circle(..) => None,
        }
    }

    /// Whether a path `at` inside this box that is no square has a corner, less `at`, longer
    /// than half its shorter side and not a pill (`u8::MAX`): Qt cuts it to half each side
    /// alone, a quarter ellipse, where epaint cuts it to half the shorter on both.
    fn cut_per_axis(self, at: f32) -> bool {
        let Some((rect, radii)) = self.radii() else {
            return false;
        };
        let path = rect.shrink(at);
        let (w, h) = (path.width(), path.height());
        w != h
            && [radii.nw, radii.ne, radii.se, radii.sw]
                .iter()
                .any(|r| *r < f32::from(u8::MAX) && r - at > 0.5 * w.min(h))
    }

    /// [`Self::filled`], on Qt's path where `path` (epaint's tolerance) is given and the box's
    /// corners `inset` in are cut per axis ([`Self::cut_per_axis`]); else egui's own box, its
    /// edges where the path's would be.
    pub(crate) fn filled_at(
        self,
        inset: f32,
        fill: egui::Color32,
        path: Option<OnPath>,
    ) -> egui::Shape {
        let laid = path
            .filter(|path| path.per_axis && self.cut_per_axis(inset))
            .zip(self.radii())
            .and_then(|(path, (rect, radii))| {
                native_theme_egui::pixels::rounded_box(rect, radii, inset, path.tolerance)
            });
        match laid {
            Some(points) => egui::Shape::convex_polygon(points, fill, egui::Stroke::NONE),
            None => self.filled(inset, fill),
        }
    }

    /// [`Self::lined`], the line's centre `at` inside the edge where `path` (epaint's tolerance)
    /// is given: a box's on Qt's path, a circle's at that radius. A thin line on a box's path
    /// laid on `painter` along the path's own cubics where the theme states Qt's raster
    /// (`native_theme_egui::pixels::qt_box_line`).
    fn lined_at(
        self,
        painter: &egui::Painter,
        line: egui::Stroke,
        at: f32,
        path: Option<OnPath>,
    ) -> egui::Shape {
        let Some(OnPath {
            tolerance,
            per_axis,
        }) = path
        else {
            return self.lined(line);
        };
        match self {
            // epaint strokes a circle outside its radius
            Self::Circle(centre, radius) if radius - at - 0.5 * line.width > 0.0 => {
                egui::Shape::circle_stroke(centre, radius - at - 0.5 * line.width, line)
            }
            Self::Circle(centre, radius) => egui::Shape::circle_filled(centre, radius, line.color),
            _ => {
                let laid = self.radii().map(|(rect, radii)| {
                    let radii = if per_axis {
                        radii
                    } else {
                        native_theme_egui::pixels::epaint_cut(rect, radii)
                    };
                    (rect, radii)
                });
                if let Some(mesh) = laid.and_then(|laid| {
                    native_theme_egui::pixels::qt_box_line(painter, laid, at, line)
                }) {
                    return mesh;
                }
                match laid.and_then(|(rect, radii)| {
                    native_theme_egui::pixels::rounded_box(rect, radii, at, tolerance)
                }) {
                    Some(points) => egui::Shape::closed_line(points, line),
                    None => self.lined(line),
                }
            }
        }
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
    let bed = (under_line(part), line_inset(part));
    Outline::Box(inset(rect, part), corners).shapes_at(painter, fill, line, bed)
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
/// ([`fade::fade_others`]), but for the fill and the line `kept` names.
pub(crate) fn look_of(
    ui: &egui::Ui,
    part: &PartStyle,
    own: &egui::style::WidgetVisuals,
    (ground, kept): (Option<egui::Color32>, OwnParts),
) -> (egui::Color32, egui::Stroke) {
    let stated = reads::fill_of(part, "indicator.fill").ok().flatten();
    let width = reads::stroke_width_of(part).unwrap_or(own.bg_stroke.width);
    let color = reads::stroke_color_of(part);
    let alpha = ui.visuals().disabled_alpha();
    let ground = ground.filter(|_| !ui.is_enabled() && alpha < 1.0);
    let under = ground.map(|ground| ground.blend(stated.unwrap_or(own.bg_fill)));
    // `own` is faded already
    let fill = stated.map_or(own.bg_fill, |fill| {
        // a box of no fill shows what lies under it, whatever the caller says that is
        ground
            .filter(|_| !kept.fill && fill != egui::Color32::TRANSPARENT)
            .map_or(fill, |ground| {
                fade::faded(ground, ground.blend(fill), alpha)
            })
    });
    let line = color.map_or(own.bg_stroke.color, |line| match ground.zip(under) {
        Some((ground, under)) if !kept.line => fade::over(ground, (under, kept.fill), line, alpha),
        _ => line,
    });
    (fill, egui::Stroke::new(width, line))
}

/// An indicator's box or circle `drawn` in the look [`look_of`] gives `part` over `ground`, as its
/// own layers ([`layers`]) need it: its fill ending under its line as it is painted, and the fade
/// of a disabled widget where the look is faded by its colours.
pub(crate) fn casting(
    ui: &egui::Ui,
    part: &PartStyle,
    drawn: layers::Drawn,
    ground: Option<egui::Color32>,
) -> layers::Drawn {
    let alpha = ui.visuals().disabled_alpha();
    let faded = ground.is_some() && !ui.is_enabled() && alpha < 1.0;
    drawn
        .filled_to(under_line(part), line_inset(part))
        .faded(faded.then_some(alpha))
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
