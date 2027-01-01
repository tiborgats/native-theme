//! The theme's marks drawn in egui: the check mark, the half-checked mark and the arrow
//! (`ResolvedTheme::marks`, a [`MarkShape`] each), which [`check_box::CheckBox`],
//! [`combo_box::ComboBox`]'s chevron and [`expander::Expander`]'s arrow paint with
//! [`shape`].
//!
//! A stock egui widget that takes a painter of its icon takes them too: `egui::ComboBox::icon`
//! and `egui::CollapsingHeader::icon` are given the rect and the visuals to paint in, and
//! [`shape`] gives the mark for them.
//!
//! [`check_box::CheckBox`]: crate::check_box::CheckBox
//! [`combo_box::ComboBox`]: crate::combo_box::ComboBox
//! [`expander::Expander`]: crate::expander::Expander

use native_theme_egui::egui;
use native_theme_egui::egui::epaint::tessellator::Path;
use native_theme_egui::egui::epaint::{Mesh, PathStroke, RectShape};
use native_theme_egui::native_theme::{
    IconStated, IconStyle, MarkShape, RasterRule, ResolvedTheme, WidgetState,
};
use native_theme_egui::{FlagFades, Motion, Note, ThemeAtlas, convert};

use crate::{reads, scope};

mod round;

/// egui's default combo-box arrow is a downward triangle `0.7` of its box wide and `0.45` of it
/// tall, centred in it (`egui/src/containers/combo_box.rs:472-486`, `paint_default_icon`); the
/// crate's chevron, drawn where the theme states no arrow, spans the same rectangle.
pub(crate) const CHEVRON_WIDTH: f32 = 0.7;
pub(crate) const CHEVRON_HEIGHT: f32 = 0.45;

/// The crate's own chevron in `rect`: an open angle pointing down across
/// [`CHEVRON_WIDTH`] × [`CHEVRON_HEIGHT`] of the box, centred in it, turned by `turn` radians
/// clockwise about its centre, in `stroke`: what the drop-down and the expander draw where the
/// theme states no arrow (`marks.arrow`).
pub(crate) fn chevron(rect: egui::Rect, turn: f32, stroke: egui::Stroke) -> egui::Shape {
    let span = egui::Rect::from_center_size(
        rect.center(),
        egui::vec2(rect.width() * CHEVRON_WIDTH, rect.height() * CHEVRON_HEIGHT),
    );
    let centre = rect.center();
    egui::Shape::line(
        [span.left_top(), span.center_bottom(), span.right_top()]
            .into_iter()
            .map(|p| turned(p, centre, turn))
            .collect(),
        stroke,
    )
}

/// `p` turned by `turn` radians clockwise on the screen (y down) about `centre`, as
/// `emath::Rot2::from_angle` turns: `x' = x·cos − y·sin`, `y' = x·sin + y·cos`.
fn turned(p: egui::Pos2, centre: egui::Pos2, turn: f32) -> egui::Pos2 {
    let (sin, cos) = turn.sin_cos();
    let (x, y) = (p.x - centre.x, p.y - centre.y);
    egui::pos2(centre.x + x * cos - y * sin, centre.y + x * sin + y * cos)
}

/// `a` scaled by `k`, componentwise in `f32`: emath's `Vec2 * f32` is an operator the strict
/// panic lints (`scripts/check_strict_panic.sh`, `clippy::arithmetic_side_effects`) refuse.
fn scaled(a: egui::Vec2, k: f32) -> egui::Vec2 {
    egui::vec2(a.x * k, a.y * k)
}

/// The vector from `a` to `b`, componentwise as [`scaled`].
fn between(a: egui::Pos2, b: egui::Pos2) -> egui::Vec2 {
    egui::vec2(b.x - a.x, b.y - a.y)
}

/// `p` moved by `by`, componentwise as [`scaled`].
fn moved(p: egui::Pos2, by: egui::Vec2) -> egui::Pos2 {
    egui::pos2(p.x + by.x, p.y + by.y)
}

/// An arrow of a part (`combo_box.chevron`, `expander.arrow`): the theme's `marks.arrow` where it
/// states one this version draws, else the crate's [`chevron`], in a square of the part's size,
/// with its pen.
#[derive(Clone, Debug)]
pub(crate) struct Arrow {
    /// `marks.arrow`, where stated and known.
    mark: Option<MarkShape>,
    /// The part's `IconStyle::size`, where stated and finite: the square the mark's points
    /// count in.
    size: Option<f32>,
    /// The part's `IconStyle::stroke_width`, where stated and finite: the pen.
    width: Option<f32>,
}

impl Arrow {
    /// The arrow `r` states for the part `icon` (its style at rest).
    pub(crate) fn of(r: &ResolvedTheme, icon: &IconStyle) -> Self {
        Self {
            mark: r.marks.arrow.clone().filter(known),
            size: icon
                .stated
                .contains(IconStated::SIZE)
                .then_some(icon.size)
                .and_then(scope::length),
            width: icon
                .stated
                .contains(IconStated::STROKE_WIDTH)
                .then_some(icon.stroke_width)
                .flatten()
                .and_then(scope::length),
        }
    }

    /// This arrow in `own`, the widget's own shape of it, where the theme states one this version
    /// knows, in place of `marks.arrow`.
    pub(crate) fn shaped(self, own: Option<&MarkShape>) -> Self {
        match own.filter(|own| known(own)) {
            Some(own) => Self {
                mark: Some(own.clone()),
                ..self
            },
            None => self,
        }
    }

    /// The part's size, where stated.
    pub(crate) fn size(&self) -> Option<f32> {
        self.size
    }

    /// This arrow in the size and the pen of `other` where its own part states none.
    pub(crate) fn or(self, other: Self) -> Self {
        Self {
            mark: self.mark,
            size: self.size.or(other.size),
            width: self.width.or(other.width),
        }
    }

    /// The arrow in the part's box `rect`, pointing down turned by `turn` radians clockwise:
    /// the theme's mark ([`shape`]), else the crate's [`chevron`], in a square of the part's
    /// size (the box's shorter side where unstated) centred on the box; in `stroke`'s colour, at
    /// the part's pen where stated, else `stroke`'s.
    pub(crate) fn shape(
        &self,
        ctx: &egui::Context,
        rect: egui::Rect,
        turn: f32,
        stroke: egui::Stroke,
    ) -> egui::Shape {
        let stroke = egui::Stroke::new(self.width.unwrap_or(stroke.width), stroke.color);
        let side = self.size.unwrap_or(rect.width().min(rect.height()));
        let square = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(side));
        self.mark
            .as_ref()
            .and_then(|mark| shape(ctx, square, mark, turn, stroke))
            .unwrap_or_else(|| chevron(square, turn, stroke))
    }
}

/// The colour of the arrow `id` at `state` in this pass: `look`'s at that state, its stated
/// opacity in it, `own` where the theme states no colour; on its way there by the fades the arrow
/// states at rest.
///
/// Call it once per pass for an `id`, in every pass the arrow is drawn in.
pub(crate) fn color(
    ctx: &egui::Context,
    id: egui::Id,
    r: &ResolvedTheme,
    state: WidgetState,
    look: impl Fn(WidgetState) -> IconStyle,
    own: egui::Color32,
) -> egui::Color32 {
    let of = |state: WidgetState| reads::icon(&look(state));
    let rest = look(WidgetState::NONE);
    match rest.stated_fades() {
        Some(fades) => FlagFades::of(ctx, (id, None), r, fades, state).color(IconStated::COLOR, of),
        None => of(state),
    }
    .unwrap_or(own)
}

/// A [`Note::Unmapped`] at `home`, the fades of the arrow `icon`, where one names a property
/// other than its colour, which [`color`] changes at once, or a timing that draws no curve.
pub(crate) fn noted_fades(
    r: &ResolvedTheme,
    icon: &IconStyle,
    home: &'static str,
    unmapped: &mut Vec<Note>,
) {
    let undrawn = icon.stated_fades().unwrap_or_default().iter().any(|fade| {
        !IconStated::COLOR.contains(fade.properties)
            || Motion::of(r, Some(fade.transition), home).is_err()
    });
    let note = Note::unmapped(home);
    if undrawn && !unmapped.contains(&note) {
        unmapped.push(note);
    }
}

/// The shape of `mark` drawn in `rect`, the square its points count in (a part's
/// `IconStyle::size` on each side), turned by `turn` radians clockwise on the screen about the
/// rect's centre, in `stroke`: its width the pen of a line (the part's
/// `IconStyle::stroke_width`), its colour the lines' and the boxes' fill. `None` for a
/// [`MarkShape`] this version does not know: the toolkit's own mark is drawn there, as where
/// the theme states none.
///
/// A line (`MarkShape::Lines`) is stroked through its points. Where the mark states it `round`,
/// its ends and its corners are round, each a circle of the pen's width about its point
/// (`round::paint`). Else every corner is mitred, a sharp one cut short past a mitre limit of
/// twice the pen (`MITRE_LIMIT`, not measured) where the installed theme states
/// `layout.raster_rule` `QtRaster`, Qt's pen join, elsewhere mitred as epaint mitres (`strokes`):
/// each point's offset is the mitre of its two segments, handed to epaint's own stroker
/// (`epaint::tessellator::Path`), since `Shape::line` cuts a right angle at some turns (the 0.8.3
/// spec's O7); its square ends reach half the pen beyond the last point, and a corner where the
/// line turns back on itself ends one stroke and starts the next. A line of fewer than two
/// points, or with a point that is not finite, is left out, and so is a box
/// (`MarkShape::Boxes`) that is not finite; `noted` reports each such mark. The edge is
/// feathered as egui feathers its own shapes (`TessellationOptions::feathering`), read from
/// `ctx`.
#[must_use]
pub fn shape(
    ctx: &egui::Context,
    rect: egui::Rect,
    mark: &MarkShape,
    turn: f32,
    stroke: egui::Stroke,
) -> Option<egui::Shape> {
    let mut shapes = Vec::new();
    match mark {
        MarkShape::Lines { lines, round } => {
            let pixels_per_point = ctx.pixels_per_point();
            let feathering = ctx.tessellation_options(|o| {
                if o.feathering {
                    o.feathering_size_in_pixels / pixels_per_point
                } else {
                    0.0
                }
            });
            let mut mesh = Mesh::default();
            let pen = PathStroke::from(stroke);
            let qt_join = ThemeAtlas::from_ctx(ctx).is_some_and(|atlas| {
                atlas
                    .resolved(ctx)
                    .is_some_and(|r| r.layout.raster_rule == Some(RasterRule::QtRaster))
            });
            for line in lines.iter() {
                let unit = line.iter().map(|&[x, y]| egui::pos2(x, y));
                let Some(points) = placed(rect, unit, turn) else {
                    continue;
                };
                if *round {
                    round::paint(&points, stroke, feathering, pixels_per_point, &mut mesh);
                    continue;
                }
                for strip in strokes(&points, stroke.width, qt_join) {
                    let mut path = Path::default();
                    for (pos, normal) in strip {
                        path.add_point(pos, normal);
                    }
                    path.stroke_open(feathering, &pen, &mut mesh);
                }
            }
            if !mesh.is_empty() {
                shapes.push(egui::Shape::mesh(mesh));
            }
        }
        MarkShape::Boxes {
            boxes,
            corner_radius,
        } => {
            let side = rect.width().min(rect.height());
            let corners = convert::to_corner_radius(egui::CornerRadius::ZERO, corner_radius * side);
            for &[left, top, width, height] in boxes.iter() {
                if ![left, top, width, height].iter().all(|v| v.is_finite()) {
                    continue;
                }
                let place = egui::Rect::from_min_size(
                    egui::pos2(
                        rect.min.x + left * rect.width(),
                        rect.min.y + top * rect.height(),
                    ),
                    egui::vec2(width * rect.width(), height * rect.height()),
                );
                shapes.push(egui::Shape::Rect(
                    RectShape::filled(place, corners, stroke.color)
                        .with_round_to_pixels(false)
                        .with_angle_and_pivot(turn, rect.center()),
                ));
            }
        }
        _ => return None,
    }
    Some(if shapes.is_empty() {
        egui::Shape::Noop
    } else {
        egui::Shape::Vec(shapes)
    })
}

/// `mark` drawn along to `share` of each of its lines' lengths, from its first point, 0 to 1; a
/// point that is not finite stays, for [`shape`] to leave its line out. `None` for a mark of
/// boxes, which has no such way.
pub(crate) fn along(mark: &MarkShape, share: f32) -> Option<MarkShape> {
    let MarkShape::Lines { lines, round } = mark else {
        return None;
    };
    if share >= 1.0 {
        return Some(mark.clone());
    }
    let cut = |line: Vec<egui::Pos2>| {
        let pairs = || line.iter().zip(line.iter().skip(1));
        let whole: f32 = pairs().map(|(from, to)| between(*from, *to).length()).sum();
        let mut left = whole * share;
        let mut drawn: Vec<egui::Pos2> = line.first().copied().into_iter().collect();
        for (from, to) in pairs() {
            let way = between(*from, *to);
            let length = way.length();
            if length <= left || !length.is_finite() {
                left -= length;
                drawn.push(*to);
            } else {
                drawn.push(moved(*from, scaled(way, left / length)));
                break;
            }
        }
        drawn
    };
    Some(MarkShape::Lines {
        lines: lines
            .iter()
            .map(|line| cut(line.iter().map(|&at| at.into()).collect()))
            .map(|line| line.into_iter().map(Into::into).collect())
            .collect(),
        round: *round,
    })
}

/// Whether [`shape`] draws `mark`: a [`MarkShape`] this version knows.
pub(crate) fn known(mark: &MarkShape) -> bool {
    matches!(mark, MarkShape::Lines { .. } | MarkShape::Boxes { .. })
}

/// A [`Note::Unmapped`] in `unmapped` at `marks.check`, `marks.mixed`, `marks.arrow`,
/// `menu.check_shape`, `menu.submenu_arrow_shape`, `combo_box.chevron_shape` or
/// `expander.arrow_shape` where the theme `r` states a mark [`shape`] does not draw as stated: a
/// [`MarkShape`] this version does not know (the toolkit's own is drawn), a line of fewer than
/// two points or with a point that is not finite, a box or a corner radius that is not finite
/// (left out).
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    for (home, mark) in [
        ("marks.check", &r.marks.check),
        ("marks.mixed", &r.marks.mixed),
        ("marks.arrow", &r.marks.arrow),
        ("menu.check_shape", &r.menu.check_shape),
        ("menu.submenu_arrow_shape", &r.menu.submenu_arrow_shape),
        ("combo_box.chevron_shape", &r.combo_box.chevron_shape),
        ("expander.arrow_shape", &r.expander.arrow_shape),
    ] {
        let Some(mark) = mark else { continue };
        let whole = match mark {
            MarkShape::Lines { lines, .. } => lines.iter().all(|line| {
                let unit = line.iter().map(|&[x, y]| egui::pos2(x, y));
                placed(
                    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::splat(1.0)),
                    unit,
                    0.0,
                )
                .is_some()
            }),
            MarkShape::Boxes {
                boxes,
                corner_radius,
            } => corner_radius.is_finite() && boxes.iter().flatten().all(|v| v.is_finite()),
            _ => false,
        };
        let note = Note::unmapped(home);
        if !whole && !unmapped.contains(&note) {
            unmapped.push(note);
        }
    }
}

/// A line's points `unit`, in its square of one by one, placed in `rect` (a point `(x, y)` at
/// `rect.min + (x·width, y·height)`) and turned by `turn` about the rect's centre, each point
/// equal to the one before dropped; `None` where a point is not finite or fewer than two are
/// left.
pub(crate) fn placed(
    rect: egui::Rect,
    unit: impl Iterator<Item = egui::Pos2>,
    turn: f32,
) -> Option<Vec<egui::Pos2>> {
    let centre = rect.center();
    let mut points: Vec<egui::Pos2> = Vec::new();
    for p in unit {
        let at = egui::pos2(
            rect.min.x + p.x * rect.width(),
            rect.min.y + p.y * rect.height(),
        );
        let at = turned(at, centre, turn);
        if !at.is_finite() {
            return None;
        }
        if points.last() != Some(&at) {
            points.push(at);
        }
    }
    let (_, rest) = points.split_first()?;
    (!rest.is_empty()).then_some(points)
}

/// The strokes of one line that is not `round`, through `points` (at least two, each unlike the
/// one before) at pen `width`: each a list of points with the offset epaint's stroker moves a
/// point by, for a pen of one, to each side (`epaint::tessellator::Path::add_point`'s `normal`).
/// An end takes its segment's unit normal; a corner the mitre of its two, the mean of their
/// normals over its squared length, as epaint's own "miter join" (`Path::add_open_points`); where
/// `qt_join` (the theme states `layout.raster_rule` `QtRaster`, Qt's pen join), one whose mitre
/// reaches past the limit is cut short ([`clipped`], [`MITRE_LIMIT`]). An end is square, moved
/// half the pen beyond its point along its segment. Where the line turns back on itself the
/// mitre has no finite length: the stroke ends at that point and the next starts there.
pub(crate) fn strokes(
    points: &[egui::Pos2],
    width: f32,
    qt_join: bool,
) -> Vec<Vec<(egui::Pos2, egui::Vec2)>> {
    let Some((&first, after_first)) = points.split_first() else {
        return Vec::new();
    };
    // each segment's unit normal, from a point to the next
    let normals: Vec<egui::Vec2> = points
        .iter()
        .zip(after_first)
        .map(|(a, b)| between(*a, *b).normalized().rot90())
        .collect();
    let (Some(&last), Some((&n_first, normals_after_first)), Some(&n_last)) =
        (points.last(), normals.split_first(), normals.last())
    else {
        return Vec::new();
    };
    let reach = 0.5 * width;
    // a segment's normal turned a quarter more (`Vec2::rot90`) points back along the segment
    let start = moved(first, scaled(n_first.rot90(), reach));
    let end = moved(last, scaled(n_last.rot90(), -reach));
    let mut strips = Vec::new();
    let mut strip = vec![(start, n_first)];
    // each corner, a point between two segments, with the normals of the one before and after
    let corners = after_first
        .iter()
        .zip(normals.iter().zip(normals_after_first));
    for (point, (&n0, &n1)) in corners {
        let mean = egui::vec2(0.5 * (n0.x + n1.x), 0.5 * (n0.y + n1.y));
        let mitre = scaled(mean, mean.length_sq().recip());
        if mitre.is_finite()
            && qt_join
            && let Some(clipped) = clipped(*point, n0, n1, mitre, width)
        {
            strip.extend(clipped);
        } else if mitre.is_finite() {
            strip.push((*point, mitre));
        } else {
            strip.push((*point, n0));
            strips.push(std::mem::take(&mut strip));
            strip.push((*point, n1));
        }
    }
    strip.push((end, n_last));
    strips.push(strip);
    strips
}

/// How far a mitre may reach, in pens: Breeze's marks are mitred (kde-more.md K36, K42), and a
/// limit of twice the pen is Qt's documented default (`QPen::miterLimit`), a pen's as made
/// (K1054); that Breeze's own pens keep it no probe has read (K1054 leaves it open). The marks
/// KDE measured turn no sharper than a right angle, which keeps its whole mitre.
const MITRE_LIMIT: f32 = 2.0;

/// The corner `point` between a segment of unit normal `n0` and the next of `n1`, its mitre
/// `mitre`, at pen `width`, where the mitre reaches past [`MITRE_LIMIT`]: cut as Qt cuts a
/// `MiterJoin` past its limit (kde-more.md K1054): the outer side is cut short, each
/// outer edge carried on past the corner by the limit times the pen, and the two ends joined;
/// the inner side runs through the corner. Four points of the stroke: the corner ended square
/// on the first segment, the two cut ends each with the corner on the inner side, and the
/// corner started square on the next segment. `None` where the mitre stays within the limit
/// (measured from the outer edge's end at the corner to the mitre's tip), or for a pen
/// that is not positive.
fn clipped(
    point: egui::Pos2,
    n0: egui::Vec2,
    n1: egui::Vec2,
    mitre: egui::Vec2,
    width: f32,
) -> Option<Vec<(egui::Pos2, egui::Vec2)>> {
    let half = 0.5 * width;
    let reach = MITRE_LIMIT * width;
    let beyond = between(egui::pos2(n0.x, n0.y), egui::pos2(mitre.x, mitre.y)).length() * half;
    if !(width > 0.0 && beyond > reach) {
        return None;
    }
    // each segment's direction: its normal turned a quarter more points back along it
    let (d0, d1) = (scaled(n0.rot90(), -1.0), scaled(n1.rot90(), -1.0));
    // the outer side is the one whose mitre tip lies ahead along the first segment
    let side = if mitre.dot(d0) > 0.0 { 1.0 } else { -1.0 };
    let first = moved(moved(point, scaled(n0, side * half)), scaled(d0, reach));
    let second = moved(moved(point, scaled(n1, side * half)), scaled(d1, -reach));
    // a point of the stroke whose `side` edge is `outer` and other edge the corner
    let cut = |outer: egui::Pos2| {
        let to = between(point, outer);
        (moved(point, scaled(to, 0.5)), scaled(to, side / width))
    };
    Some(vec![(point, n0), cut(first), cut(second), (point, n1)])
}
