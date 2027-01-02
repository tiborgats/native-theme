//! A part's box as the theme states it, where egui's one rectangle (`epaint::RectShape`: one fill
//! colour, one stroke, circular corners in whole points) cannot hold it: a fill that is a linear
//! gradient, a side with a line of its own, and a continuous corner.
//!
//! [`part_box`] takes the rectangle egui would paint and gives the shapes to paint in its place.
//! The install plugin calls it for the frames egui's own widgets and containers paint
//! (`style::frame_looks`, `shadow::carrier`); `native-theme-egui-widgets` for the boxes it paints
//! itself. A part that states none of the three keeps egui's rectangle, untouched.

use egui::epaint::{PathShape, PathStroke, RectShape, TessellationOptions, Tessellator};
use egui::{Color32, CornerRadius, Mesh, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, pos2, vec2};
use native_theme::{
    BlendMode, Color, CornerCurve, GradientStop, Paint, PaintLayer, PartStated, PartStyle,
};

use crate::mapping::{edge_strokes_of, fill_insets_of, fill_insets_on, to_color32};
use crate::pixels::{EPAINT_CORNER_TWEAK, EPAINT_MIN_INSIDE_CORNER, whole_line};
use crate::shadow::curve::{FAR, MIDDLE, NEAR, OUTER, REACH};
use crate::vectors::{between, less, moved, scaled, sum, weighted};

#[cfg(test)]
mod tests;

/// The pixel grid a box is painted on: the scale and the context's tessellation options, whose soft
/// edge and pixel rounding egui's own rectangles take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelGrid {
    /// Physical pixels per point.
    pub pixels_per_point: f32,
    /// The context's options (`Context::tessellation_options`).
    pub options: TessellationOptions,
}

impl PixelGrid {
    /// `ctx`'s in the pass it runs.
    #[must_use]
    pub fn of(ctx: &egui::Context) -> Self {
        Self {
            pixels_per_point: ctx.pixels_per_point(),
            options: ctx.tessellation_options(|options| *options),
        }
    }

    /// The width of epaint's soft edge, in points.
    fn feather(self) -> f32 {
        if self.options.feathering {
            self.options.feathering_size_in_pixels / self.pixels_per_point
        } else {
            0.0
        }
    }
}

/// How far a chord may lie off its curve, in physical pixels: a hundredth, which covers at most
/// 3 of 255 more or less of a pixel (fits.md C1 is within 1 of the curve itself).
const FLAT: f32 = 0.01;

/// The most chords one curve is cut in, so that a hostile radius allocates no more.
const MOST_CHORDS: f32 = 64.0;

/// Two places nearer than this, in points, are one.
const SAME_PLACE: f32 = 1.0e-4;

/// How near the middle of a box, in points, a place moved in from its corner gives way to the one
/// in the middle of the side: the curve there leans by 6 degrees at most, so the edge moves by
/// less than [`FLAT`].
const AT_THE_MIDDLE: f32 = 0.05;

// ---------------------------------------------------------------------------
// What a part states
// ---------------------------------------------------------------------------

/// Whether `part` states of its box what egui's one rectangle cannot hold and [`part_box`]
/// draws: a continuous corner, a fill with a linear gradient, or sides whose lines differ.
#[must_use]
pub fn needs_part_box(part: &PartStyle) -> bool {
    continuous(part) || gradient_of(part).is_some() || uneven(part)
}

/// Whether `part`'s corners are round on the continuous curve.
fn continuous(part: &PartStyle) -> bool {
    part.corners.curve == CornerCurve::Continuous
        && crate::corners_of(part).is_some_and(|radii| radii.iter().any(|r| *r > 0.0))
}

/// Whether the lines of `part`'s four sides differ, in an alignment the connector knows.
pub(crate) fn uneven(part: &PartStyle) -> bool {
    let [top, right, bottom, left] = edge_strokes_of(part);
    !(top == right && right == bottom && bottom == left)
}

/// Whether `part` states a linear gradient or a continuous corner.
pub(crate) fn curved_or_graded(part: &PartStyle) -> bool {
    continuous(part) || gradient_of(part).is_some()
}

/// `part` with its fill and its stroke read as unstated where `fill` and `stroke` say: where the
/// box takes those of another's.
pub(crate) fn without(part: &PartStyle, (fill, stroke): (bool, bool)) -> PartStyle {
    let mut part = part.clone();
    for (taken, bit) in [(fill, PartStated::FILL), (stroke, PartStated::STROKE)] {
        if taken {
            part.stated = part.stated.difference(bit);
        }
    }
    part
}

/// Whether [`part_box`] draws `a` and `b` alike over one painted rectangle.
pub(crate) fn same_box(a: &PartStyle, b: &PartStyle) -> bool {
    let fills = |part: &PartStyle| gradient_of(part).is_some().then(|| part.fill.clone());
    let corners = |part: &PartStyle| continuous(part).then(|| crate::corners_of(part));
    let lines = |part: &PartStyle| (edge_strokes_of(part), fill_insets_of(part));
    fills(a) == fills(b)
        && corners(a) == corners(b)
        && uneven(a) == uneven(b)
        && (!needs_part_box(a) || lines(a) == lines(b))
}

/// Whether two colours are one but for the last step of a fade's rounding.
pub(crate) fn near(a: Color32, b: Color32) -> bool {
    a.to_array()
        .iter()
        .zip(b.to_array())
        .all(|(a, b)| a.abs_diff(b) <= 1)
}

/// One layer of a fill [`part_box`] draws.
#[derive(Clone, Debug)]
enum Layer {
    Flat(Color),
    Linear {
        angle_deg: f32,
        stops: std::sync::Arc<[GradientStop]>,
    },
}

/// `part`'s fill where it is stated as layers this crate draws with a linear gradient among them.
fn gradient_of(part: &PartStyle) -> Option<Vec<Layer>> {
    part.stated
        .contains(PartStated::FILL)
        .then(|| gradient(&part.fill))
        .flatten()
}

/// `paint`'s layers, bottom to top, where a linear gradient is among them and every one is laid
/// plainly over the last; `None` for a radial gradient or another blend, which are not drawn, and
/// for stops that are none or not finite. A material is its fallback colour.
fn gradient(paint: &Paint) -> Option<Vec<Layer>> {
    let Paint::Complex(complex) = paint else {
        return None;
    };
    let mut linear = false;
    let mut layers = Vec::with_capacity(complex.layers.len());
    for layer in complex.layers.iter() {
        layers.push(match layer {
            PaintLayer::Solid {
                color,
                blend: BlendMode::Normal,
            } => Layer::Flat(*color),
            PaintLayer::Material(material) => Layer::Flat(material.fallback),
            PaintLayer::LinearGradient {
                angle_deg,
                stops,
                blend: BlendMode::Normal,
            } if angle_deg.is_finite()
                && !stops.is_empty()
                && stops.iter().all(|stop| stop.offset.is_finite()) =>
            {
                linear = true;
                Layer::Linear {
                    angle_deg: *angle_deg,
                    stops: std::sync::Arc::clone(stops),
                }
            }
            _ => return None,
        });
    }
    linear.then_some(layers)
}

/// The colour of a fill with a linear gradient halfway along it, its layers composited: what egui
/// is handed as the box's one colour where the fill states no colour of its own
/// (`Paint::fallback_color`), and what shows where nothing lays the gradient over it.
pub(crate) fn halfway(paint: &Paint) -> Option<Color> {
    let layers = gradient(paint)?;
    Some(stack(&layers, |_| (0.5, 0.5)))
}

/// The colour of `layers` composited, each gradient read at the place `at` gives for its angle:
/// how far along it, and a place on the same side of its stops.
fn stack(layers: &[Layer], at: impl Fn(f32) -> (f32, f32)) -> Color {
    layers.iter().fold(Color::TRANSPARENT, |under, layer| {
        let over = match layer {
            Layer::Flat(color) => *color,
            Layer::Linear { angle_deg, stops } => {
                let (t, near) = at(*angle_deg);
                between_stops(stops, t, near)
            }
        };
        over.composite_over(under)
    })
}

/// The colour `t` along `stops`, in the stretch between the two stops `near` lies between: before
/// the first stop its colour, past the last the last one's (CSS's rule). Mixed premultiplied, as
/// epaint mixes two vertices.
fn between_stops(stops: &[GradientStop], t: f32, near: f32) -> Color {
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return Color::TRANSPARENT;
    };
    if near < first.offset {
        return first.color;
    }
    for pair in stops.windows(2) {
        let [a, b] = pair else { continue };
        if near >= a.offset && near < b.offset {
            let k = ((t - a.offset) / (b.offset - a.offset)).clamp(0.0, 1.0);
            return mixed(a.color, b.color, k);
        }
    }
    last.color
}

/// `k` of the way from `a` to `b`, premultiplied.
fn mixed(a: Color, b: Color, k: f32) -> Color {
    let (of_a, of_b) = (a.a * (1.0 - k), b.a * k);
    let alpha = of_a + of_b;
    if alpha <= 0.0 {
        return Color::TRANSPARENT;
    }
    let channel = |a: f32, b: f32| (a * of_a + b * of_b) / alpha;
    Color::new(
        channel(a.r, b.r),
        channel(a.g, b.g),
        channel(a.b, b.b),
        alpha,
    )
}

// ---------------------------------------------------------------------------
// The outline
// ---------------------------------------------------------------------------

/// A place on a box's edge, with the way in from it.
#[derive(Clone, Copy, Debug)]
struct Sample {
    at: Pos2,
    way: Way,
    /// The quarter of the box its corner lies in, without end outwards.
    quarter: Rect,
}

/// The way in from a place on the edge, of length 1.
#[derive(Clone, Copy, Debug)]
enum Way {
    /// Square to the edge.
    Round(Vec2),
    /// A square corner's: away from its vertical side and from its horizontal one.
    Square(Vec2, Vec2),
}

/// A width per side: top, right, bottom, left.
type Sides = [f32; 4];

/// What the vertical and the horizontal side give that a place whose way in is `way` is nearest
/// to.
fn met<T: Copy>([top, right, bottom, left]: [T; 4], way: Vec2) -> (T, T) {
    (
        if way.x >= 0.0 { left } else { right },
        if way.y >= 0.0 { top } else { bottom },
    )
}

/// What the sides' `widths` are at a round place whose way in is `way`: that side's on a straight
/// edge, and in a corner from the one side's to the other's.
fn width_at(widths: Sides, way: Vec2) -> f32 {
    let (vertical, horizontal) = met(widths, way);
    vertical * way.x * way.x + horizontal * way.y * way.y
}

impl Sample {
    /// This place moved in by what `widths` are here; `None` where the way in leans and leads to
    /// the middle of the box or past it, into the next corner's places.
    fn inside(&self, widths: Sides) -> Option<Pos2> {
        match self.way {
            Way::Round(way) => {
                let at = moved(self.at, scaled(way, width_at(widths, way)));
                let leans = way.x != 0.0 && way.y != 0.0;
                (!leans || self.quarter.shrink(AT_THE_MIDDLE).contains(at)).then_some(at)
            }
            Way::Square(x, y) => {
                let (vertical, horizontal) = met(widths, sum(x, y));
                Some(crossed(self.at, (x, vertical), (y, horizontal)))
            }
        }
    }
}

/// The place `at` moved along `x` and along `y`, each by its own length.
fn crossed(at: Pos2, (x, across): (Vec2, f32), (y, down): (Vec2, f32)) -> Pos2 {
    moved(moved(at, scaled(x, across)), scaled(y, down))
}

/// A rounded box: its rectangle, its corners' radii (top left, top right, bottom right, bottom
/// left) and whether they lie on the continuous curve.
#[derive(Clone, Copy, Debug)]
struct Outline {
    rect: Rect,
    radii: [f32; 4],
    continuous: bool,
}

impl Outline {
    /// Its edge, clockwise from the left side's upper end.
    fn samples(&self, pixels_per_point: f32) -> Vec<Sample> {
        let Rect { min, max } = self.rect;
        let half = scaled(self.rect.size(), 0.5);
        let corners = [
            (min, vec2(1.0, 1.0), false),
            (pos2(max.x, min.y), vec2(-1.0, 1.0), true),
            (max, vec2(-1.0, -1.0), false),
            (pos2(min.x, max.y), vec2(1.0, -1.0), true),
        ];
        let mut samples: Vec<Sample> = Vec::new();
        for ((corner, inward, reversed), radius) in corners.into_iter().zip(self.radii) {
            let radius = radius.min(half.min_elem()).max(0.0);
            let turned = |v: Vec2| vec2(v.x * inward.x, v.y * inward.y);
            let outwards = moved(corner, turned(Vec2::splat(f32::NEG_INFINITY)));
            let quarter = Rect::from_two_pos(moved(corner, turned(half)), outwards);
            if radius == 0.0 {
                samples.push(Sample {
                    at: corner,
                    way: Way::Square(vec2(inward.x, 0.0), vec2(0.0, inward.y)),
                    quarter,
                });
                continue;
            }
            let mut curve = if self.continuous {
                continuous_corner(radius, half, pixels_per_point)
            } else {
                circular_corner(radius, pixels_per_point)
            };
            if reversed {
                curve.reverse();
            }
            for (from_sides, way) in curve {
                let at = moved(corner, turned(from_sides));
                // where a side is all rounding, its two corners meet in one place
                let met = samples
                    .last()
                    .is_some_and(|last| last.at.distance(at) < SAME_PLACE);
                if !met {
                    samples.push(Sample {
                        at,
                        way: Way::Round(turned(way)),
                        quarter,
                    });
                }
            }
        }
        let closed = match (samples.first(), samples.last()) {
            (Some(first), Some(last)) => first.at.distance(last.at) < SAME_PLACE,
            _ => false,
        };
        if closed && samples.len() > 1 {
            samples.pop();
        }
        samples
    }
}

/// The chords a curve whose second derivative is at most `bend` is cut in to lie within [`FLAT`].
fn chords(bend: f32, pixels_per_point: f32) -> u8 {
    let count = (bend * pixels_per_point / (8.0 * FLAT)).sqrt().ceil();
    if count.is_finite() {
        // in 1..=64
        count.clamp(1.0, MOST_CHORDS) as u8
    } else {
        1
    }
}

/// A circular corner of `radius`, from the vertical side to the horizontal one: each place by its
/// distances from the two sides, with the way in.
fn circular_corner(radius: f32, pixels_per_point: f32) -> Vec<(Vec2, Vec2)> {
    let quarter = std::f32::consts::FRAC_PI_2;
    let count = chords(radius * quarter * quarter, pixels_per_point);
    (0..=count)
        .map(|i| {
            let (sin, cos) = (quarter * f32::from(i) / f32::from(count)).sin_cos();
            let way = vec2(cos, sin);
            (less(Vec2::splat(radius), scaled(way, radius)), way)
        })
        .collect()
}

/// The three cubics of macOS 26's corner of radius 1 ([`crate::shadow::curve`]), by the distances
/// from the vertical and the horizontal side, the first's start and the last's end held to the
/// middle of a side shorter than they reach.
fn continuous_cubics(radius: f32, half: Vec2) -> [[Vec2; 4]; 3] {
    let held = |side: f32| (REACH as f32).min(side / radius);
    let [outer, inner] = OUTER.map(|at| at as f32);
    let [far, near] = MIDDLE.map(|at| at as f32);
    let (joint, beyond) = (NEAR as f32, FAR as f32);
    [
        [
            vec2(0.0, held(half.y)),
            vec2(0.0, outer),
            vec2(0.0, inner),
            vec2(joint, beyond),
        ],
        [
            vec2(joint, beyond),
            vec2(near, far),
            vec2(far, near),
            vec2(beyond, joint),
        ],
        [
            vec2(beyond, joint),
            vec2(inner, 0.0),
            vec2(outer, 0.0),
            vec2(held(half.x), 0.0),
        ],
    ]
}

/// How far into its cubic the corner of radius 1 first lies at the middle of a side whose half is
/// `half` long, 1 at least: 0 where the side has room for the cubic's first control, past which
/// the curve turns; else the cubic runs over the middle and back, and is cut there.
fn cut_at(half: f32) -> f32 {
    let [outer, inner] = OUTER.map(|at| at as f32);
    let over = outer - half;
    if over <= 0.0 {
        return 0.0;
    }
    // the cubic lies at the middle where `a·k² + b·k = c`, `k = t / (1 - t)`
    let (a, b, c) = (half - FAR as f32, 3.0 * (half - inner), 3.0 * over);
    let k = 2.0 * c / (b + (b * b + 4.0 * a * c).sqrt());
    k / (1.0 + k)
}

/// A continuous corner of `radius` in a box whose half sides are `half`, as [`circular_corner`].
/// On a side with too little room for the curve it ends in the side's middle ([`cut_at`]), its way
/// in there square to the side, where it meets the next corner's.
fn continuous_corner(radius: f32, half: Vec2, pixels_per_point: f32) -> Vec<(Vec2, Vec2)> {
    let mut curve = Vec::new();
    let (upright, level) = (cut_at(half.y / radius), cut_at(half.x / radius));
    let ends = [(upright, 1.0), (0.0, 1.0), (0.0, 1.0 - level)];
    for ([a, b, c, d], (from, to)) in continuous_cubics(radius, half).into_iter().zip(ends) {
        let [first, last] =
            [[a, b, c], [b, c, d]].map(|of| weighted(of, [1.0, -2.0, 1.0]).length());
        let bend = first.max(last);
        let count = chords(6.0 * radius * bend, pixels_per_point);
        for i in 0..=count {
            let t = from + (to - from) * f32::from(i) / f32::from(count);
            let u = 1.0 - t;
            let shares = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            let at = weighted([a, b, c, d], shares);
            let legs = [less(b, a), less(c, b), less(d, c)];
            let along = weighted(legs, [u * u, 2.0 * u * t, t * t]);
            let way = vec2((-along.y).max(0.0), along.x.max(0.0)).normalized();
            let way = if way != Vec2::ZERO {
                way
            } else if at.x <= at.y {
                vec2(1.0, 0.0)
            } else {
                vec2(0.0, 1.0)
            };
            curve.push((scaled(at, radius).min(half), way));
        }
    }
    if upright > 0.0
        && let Some((at, way)) = curve.first_mut()
    {
        (at.y, *way) = (half.y, vec2(1.0, 0.0));
    }
    if level > 0.0
        && let Some((at, way)) = curve.last_mut()
    {
        (at.x, *way) = (half.x, vec2(0.0, 1.0));
    }
    curve
}

// ---------------------------------------------------------------------------
// The shapes
// ---------------------------------------------------------------------------

/// The shapes that draw `part`'s box in place of `painted`, the rectangle egui would paint for
/// it with its stroke inside; `None` where the part states nothing egui's rectangle cannot hold
/// ([`needs_part_box`]), or `painted` is turned, blurred, textured or stroked elsewhere, and egui's
/// rectangle stays.
///
/// - The corners are on the continuous curve where the part states it, at the radius it states, a
///   corner `painted` has square staying square; else `painted`'s own.
/// - A linear gradient is laid over the whole box: 0 degrees runs to the top, 90 to the right, 180
///   to the bottom, from corner to corner, as CSS's `linear-gradient`. It changes at once with the
///   state. Any other fill is `painted`'s.
/// - Where the lines of the sides differ, each side has its own, round the corners from the one's
///   width to the other's, the colour changing halfway, and the fill ends under it where the
///   stroke's alignment says ([`crate::fill_insets_of`]). Else the line is `painted`'s, over a
///   gradient the stated one.
///
/// `opacity` is the fade `painted`'s colours have taken, which the stated ones then take.
#[must_use]
pub fn part_box(
    painted: &RectShape,
    part: &PartStyle,
    on: PixelGrid,
    opacity: f32,
) -> Option<Shape> {
    use egui::emath::GuiRounding as _;
    if painted.angle != 0.0
        || painted.blur_width != 0.0
        || painted.brush.is_some()
        || (painted.stroke_kind != StrokeKind::Inside && !painted.stroke.is_empty())
        || !needs_part_box(part)
        || !painted.rect.is_positive()
        || !(painted.rect.is_finite() && on.pixels_per_point.is_finite())
    {
        return None;
    }
    // one that is not to be rounded is handed on rounded already
    let rects_on_pixels = on.options.round_rects_to_pixels;
    let rect = if painted.round_to_pixels.unwrap_or(rects_on_pixels) {
        painted.rect.round_to_pixels(on.pixels_per_point)
    } else {
        painted.rect
    };
    let samples = outline_of(painted, part, rect).samples(on.pixels_per_point);
    let inside =
        |insets: Sides| -> Vec<Pos2> { samples.iter().filter_map(|s| s.inside(insets)).collect() };
    let layers = gradient_of(part).filter(|_| painted.fill != Color32::TRANSPARENT);
    // the lines round a continuous corner, and those of sides that differ, in whole pixels, where
    // the box is on them; else as egui's own
    let whole = rects_on_pixels && (continuous(part) || uneven(part));
    let wide = |width: f32| {
        if whole {
            whole_line(width, on.pixels_per_point)
        } else {
            width
        }
    };
    if layers.is_none() && !uneven(part) {
        // one colour and one line on the continuous curve: epaint ends the fill at the line
        return Some(Shape::Path(PathShape {
            points: inside([0.0; 4]),
            closed: true,
            fill: painted.fill,
            stroke: PathStroke::new(wide(painted.stroke.width), painted.stroke.color).inside(),
        }));
    }
    let sides = edge_strokes_of(part).map(|side| {
        side.map(|line| Stroke::new(wide(line.width), line.color.gamma_multiply(opacity)))
    });
    let [top, ..] = sides;
    let line = match top {
        Some(stated) if !uneven(part) && !painted.stroke.is_empty() => stated,
        _ => Stroke::new(wide(painted.stroke.width), painted.stroke.color),
    };
    let mut insets = if uneven(part) || Some(line) == top {
        if whole {
            fill_insets_on(part, on.pixels_per_point)
        } else {
            fill_insets_of(part)
        }
    } else {
        [line.width; 4]
    };
    let lines = || sides.iter().flatten().filter(|line| line.width > 0.0);
    if uneven(part) && lines().all(|line| line.color.is_opaque()) {
        // two soft edges on one curve let up to a quarter of the ground through: the fill runs on
        // to the middle of the lines, which hide it
        for (inset, line) in insets.iter_mut().zip(sides) {
            *inset = line.map_or(*inset, |line| inset.min(0.5 * line.width));
        }
    }
    let mut shapes = Vec::new();
    match layers {
        Some(layers) => shapes.push(gradient_mesh(inside(insets), rect, &layers, on, opacity)),
        None if painted.fill != Color32::TRANSPARENT => shapes
            .push(PathShape::convex_polygon(inside(insets), painted.fill, Stroke::NONE).into()),
        None => {}
    }
    if uneven(part) {
        shapes.push(sides_mesh(&samples, sides, on));
    } else if !line.is_empty() {
        let stroke = PathStroke::new(line.width, line.color).inside();
        shapes.push(PathShape::closed_line(inside([0.0; 4]), stroke).into());
    }
    Some(Shape::Vec(shapes))
}

/// The convex polygon `points` in the fill of `part`, whose box is `rect`, where that has a linear
/// gradient ([`part_box`]): each place in the colour it has over that box, and outside it in the
/// colour of its nearest end, as a popover's arrow, which stands out of its panel, goes on in the
/// panel's. `None` where no gradient is drawn, or `rect` has no size: the fill is one colour.
#[must_use]
pub fn part_fill(points: Vec<Pos2>, rect: Rect, part: &PartStyle, on: PixelGrid) -> Option<Shape> {
    let layers = gradient_of(part)?;
    let sized = rect.is_positive() && rect.is_finite() && on.pixels_per_point.is_finite();
    sized.then(|| gradient_mesh(points, rect, &layers, on, 1.0))
}

/// The lines of `part`'s sides on `rect`, where they differ and a corner is round, which straight
/// rectangles would overrun: round the corners as [`part_box`] draws them; `None` where the sides
/// are alike or every corner is square.
pub(crate) fn round_sides(rect: Rect, part: &PartStyle, on: PixelGrid) -> Option<Shape> {
    use egui::emath::GuiRounding as _;
    let radii = crate::corners_of(part)?;
    if !uneven(part) || radii.iter().all(|r| *r <= 0.0) || !rect.is_positive() {
        return None;
    }
    let outline = Outline {
        rect: rect.round_to_pixels(on.pixels_per_point),
        radii,
        continuous: continuous(part),
    };
    let samples = outline.samples(on.pixels_per_point);
    let sides = edge_strokes_of(part).map(|side| {
        side.map(|line| Stroke::new(whole_line(line.width, on.pixels_per_point), line.color))
    });
    Some(sides_mesh(&samples, sides, on))
}

/// The `stated` radius where `own`, a corner egui paints, is that one in whole points.
fn stated_as(own: u8, stated: Option<f32>) -> Option<f32> {
    let whole = f32::from(own);
    stated.filter(|stated| (stated - whole).abs() <= 0.5 || (own == u8::MAX && *stated >= whole))
}

/// The corners the shadows of `part`'s box are laid on, as [`crate::shadow_shape_on`] takes them,
/// where egui paints the box with the corners `own`: those, or, where [`part_box`] draws the box,
/// the radii it draws, on the curve it draws them on.
#[must_use]
pub fn shadow_corners(own: CornerRadius, part: &PartStyle) -> ([f32; 4], CornerCurve) {
    let own = [own.nw, own.ne, own.se, own.sw];
    let mut corners = own.map(f32::from);
    if !needs_part_box(part) {
        return (corners, CornerCurve::Circular);
    }
    if let Some(stated) = crate::corners_of(part) {
        for ((corner, own), stated) in corners.iter_mut().zip(own).zip(stated) {
            *corner = stated_as(own, Some(stated)).unwrap_or(*corner);
        }
    }
    let curve = if continuous(part) {
        CornerCurve::Continuous
    } else {
        CornerCurve::Circular
    };
    (corners, curve)
}

/// The outline of `painted` on `rect`: each corner at the radius `part` states where `painted`'s
/// is that one in whole points, on the continuous curve where the part states it; a corner of
/// `painted`'s own, square or round, as epaint draws it.
fn outline_of(painted: &RectShape, part: &PartStyle, rect: Rect) -> Outline {
    let continuous = continuous(part);
    let corner = |own: u8, stated: Option<f32>| {
        let whole = f32::from(own);
        match stated_as(own, stated) {
            Some(stated) => stated,
            None if own == 0 || continuous => whole,
            None => {
                let least = painted.stroke.width + EPAINT_MIN_INSIDE_CORNER;
                (whole + EPAINT_CORNER_TWEAK).max(least)
            }
        }
    };
    let own = painted.corner_radius;
    let [nw, ne, se, sw] = match crate::corners_of(part) {
        Some(stated) => stated.map(Some),
        None => [None; 4],
    };
    Outline {
        rect,
        radii: [
            corner(own.nw, nw),
            corner(own.ne, ne),
            corner(own.se, se),
            corner(own.sw, sw),
        ],
        continuous,
    }
}

/// A gradient's line across a box: where it is halfway, its way and its length.
#[derive(Clone, Copy, Debug)]
struct Along {
    middle: Pos2,
    way: Vec2,
    length: f32,
}

impl Along {
    /// The line at `angle_deg` across `rect`, as long as its ends' perpendiculars meet the box's
    /// corners (CSS): above 0 for a box with a width and a height.
    fn of(angle_deg: f32, rect: Rect) -> Self {
        let (sin, cos) = angle_deg.to_radians().sin_cos();
        Self {
            middle: rect.center(),
            way: vec2(sin, -cos),
            length: (rect.width() * sin).abs() + (rect.height() * cos).abs(),
        }
    }

    /// How far along the line `at` is, 0 to 1 in the box.
    fn at(&self, at: Pos2) -> f32 {
        0.5 + between(self.middle, at).dot(self.way) / self.length
    }
}

/// A corner of a triangle: its place and how much of it is covered, 0 to 1.
type Covered = (Pos2, f32);

/// The box `points` bound, filled with `layers` over `rect`, soft at its edge as epaint's fills
/// are: epaint's own triangles, cut at every stop, each corner in the colour there, so that
/// between two stops the colour runs evenly.
fn gradient_mesh(
    points: Vec<Pos2>,
    rect: Rect,
    layers: &[Layer],
    on: PixelGrid,
    opacity: f32,
) -> Shape {
    let mut cover = Mesh::default();
    Tessellator::new(on.pixels_per_point, on.options, [1, 1], Vec::new()).tessellate_path(
        &PathShape::convex_polygon(points, Color32::WHITE, Stroke::NONE),
        &mut cover,
    );
    let corner = |index: &u32| -> Option<Covered> {
        let vertex = cover.vertices.get(usize::try_from(*index).ok()?)?;
        let share = f32::from(vertex.color.a()) / f32::from(u8::MAX);
        Some((vertex.pos, share))
    };
    let mut triangles: Vec<[Covered; 3]> = cover
        .indices
        .as_chunks()
        .0
        .iter()
        .filter_map(|[a, b, c]| Some([corner(a)?, corner(b)?, corner(c)?]))
        .collect();
    for layer in layers {
        if let Layer::Linear { angle_deg, stops } = layer {
            let line = Along::of(*angle_deg, rect);
            for stop in stops.iter() {
                triangles = cut(&triangles, &line, stop.offset);
            }
        }
    }
    let mut mesh = Mesh::default();
    for [a, b, c] in triangles {
        let middle = |a: f32, b: f32, c: f32| a + ((b - a) + (c - a)) / 3.0;
        let centre = pos2(middle(a.0.x, b.0.x, c.0.x), middle(a.0.y, b.0.y, c.0.y));
        let corner = after(&mesh);
        for (at, share) in [a, b, c] {
            let color = stack(layers, |angle_deg| {
                let line = Along::of(angle_deg, rect);
                (line.at(at), line.at(centre))
            });
            mesh.colored_vertex(at, to_color32(color).gamma_multiply(share * opacity));
        }
        mesh.add_triangle(corner(0), corner(1), corner(2));
    }
    Shape::mesh(mesh)
}

/// The index of the n-th vertex `mesh` takes after those it has.
fn after(mesh: &Mesh) -> impl Fn(u32) -> u32 + use<> {
    let first = mesh.vertices.len() as u32;
    move |n| first.saturating_add(n)
}

/// How near a cut a triangle's corner lies on it, along the gradient's line.
const ON_THE_CUT: f32 = 1.0e-5;

/// `triangles` cut in two where they cross the place `offset` along `line`.
fn cut(triangles: &[[Covered; 3]], line: &Along, offset: f32) -> Vec<[Covered; 3]> {
    let mut out = Vec::with_capacity(triangles.len());
    for triangle in triangles {
        let [a, b, c] = *triangle;
        let past = |(at, _): Covered| {
            let past = line.at(at) - offset;
            if past.abs() < ON_THE_CUT { 0.0 } else { past }
        };
        let (of_a, of_b, of_c) = (past(a), past(b), past(c));
        let lies = [of_a, of_b, of_c];
        if lies.iter().all(|d| *d >= 0.0) || lies.iter().all(|d| *d <= 0.0) {
            out.push(*triangle);
            continue;
        }
        let edges = [
            ((a, of_a), (b, of_b)),
            ((b, of_b), (c, of_c)),
            ((c, of_c), (a, of_a)),
        ];
        for side in [1.0_f32, -1.0] {
            let mut piece: Vec<Covered> = Vec::with_capacity(4);
            for ((from, of_from), (to, of_to)) in edges {
                if of_from * side >= 0.0 {
                    piece.push(from);
                }
                if of_from * of_to < 0.0 {
                    let k = of_from / (of_from - of_to);
                    piece.push((from.0.lerp(to.0, k), from.1 + (to.1 - from.1) * k));
                }
            }
            if let Some((first, rest)) = piece.split_first() {
                for pair in rest.windows(2) {
                    if let [second, third] = pair {
                        out.push([*first, *second, *third]);
                    }
                }
            }
        }
    }
    out
}

/// Where the four edges of a line `width` wide with a soft edge `feather` wide lie, in from the
/// box's edge: nothing, the whole line, the whole line, nothing; of a line thinner than the soft
/// edge its share of it in the middle ([`share_of`]).
fn soft_edges(width: f32, feather: f32) -> [f32; 4] {
    let half = 0.5 * feather;
    [
        -half,
        half.min(width - half),
        half.max(width - half),
        width + half,
    ]
}

/// How much of its middle a line `width` wide with a soft edge `feather` wide covers.
fn share_of(width: f32, feather: f32) -> f32 {
    if width < feather {
        width / feather
    } else {
        1.0
    }
}

/// The lines of a box's four sides (top, right, bottom, left) along the edge `samples`: each as
/// wide as its side's and in its colour, in a round corner from the one side's width to the
/// other's. The colour changes in the middle of the corner, or, where one of the two sides has no
/// line, at its end, where the line has run out.
fn sides_mesh(samples: &[Sample], sides: [Option<Stroke>; 4], on: PixelGrid) -> Shape {
    let feather = on.feather();
    let widths = sides.map(|side| side.map(|line| line.width).unwrap_or_default());
    let mut mesh = Mesh::default();
    let ends = samples.iter().cycle().skip(1);
    for (from, to) in samples.iter().zip(ends) {
        let Some(line) = side_between(from, to, sides) else {
            continue;
        };
        let vertex = after(&mesh);
        for sample in [from, to] {
            let (places, share) = match sample.way {
                Way::Round(way) => {
                    let width = width_at(widths, way);
                    (
                        soft_edges(width, feather)
                            .map(|d| sample.quarter.clamp(moved(sample.at, scaled(way, d)))),
                        share_of(width, feather),
                    )
                }
                Way::Square(x, y) => {
                    let (vertical, horizontal) = met(widths, sum(x, y));
                    // a side with no line ends the other's at the box's edge
                    let edges = |width: f32| {
                        if width > 0.0 {
                            soft_edges(width, feather)
                        } else {
                            [0.0; 4]
                        }
                    };
                    let [xa, xb, xc, xd] = edges(vertical);
                    let [ya, yb, yc, yd] = edges(horizontal);
                    (
                        [(xa, ya), (xb, yb), (xc, yc), (xd, yd)]
                            .map(|(dx, dy)| crossed(sample.at, (x, dx), (y, dy))),
                        share_of(line.width, feather),
                    )
                }
            };
            let [outer, near, far, inner] = places;
            let full = line.color.gamma_multiply(share);
            mesh.colored_vertex(outer, Color32::TRANSPARENT);
            mesh.colored_vertex(near, full);
            mesh.colored_vertex(far, full);
            mesh.colored_vertex(inner, Color32::TRANSPARENT);
        }
        // the four places of `from` before the four of `to`
        for [a, b, c, d] in [[0, 1, 4, 5], [1, 2, 5, 6], [2, 3, 6, 7]].map(|of| of.map(&vertex)) {
            mesh.add_triangle(a, b, c);
            mesh.add_triangle(b, d, c);
        }
    }
    Shape::mesh(mesh)
}

/// Below this share the way in from an edge does not lean to a side.
const LEANS: f32 = 1.0e-3;

/// The line of the side the stretch of edge from `from` to `to` belongs to.
fn side_between(from: &Sample, to: &Sample, sides: [Option<Stroke>; 4]) -> Option<Stroke> {
    let along = between(from.at, to.at);
    if along == Vec2::ZERO {
        return None;
    }
    // the way in from the stretch's middle: across it, to the right of its clockwise way
    let way = vec2(-along.y, along.x).normalized();
    let (vertical, horizontal) = met(sides, way);
    let vertical = vertical.filter(|_| way.x.abs() > LEANS);
    let horizontal = horizontal.filter(|_| way.y.abs() > LEANS);
    match (vertical, horizontal) {
        (Some(vertical), Some(horizontal)) => Some(if way.x.abs() > way.y.abs() {
            vertical
        } else {
            horizontal
        }),
        (one, other) => one.or(other),
    }
}
