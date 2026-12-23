//! The passes Qt's raster engine lays for an antialiased pen no wider than a device pixel round
//! a rounded box, and the compositing of a solid colour in such passes ([`raster_source8`],
//! [`raster_composite`]).
//!
//! Implemented from a behavioural description (clean room, D10) of Qt 6.12.1's raster paint
//! engine (qtbase, LGPL-3.0): when its thin line drawer takes a pen and how it scales each
//! pass, and that drawer's passes for straight lines and for cubic curves cut into straight
//! pieces; and from the probes' recordings of Breeze under Qt 6.12.1 (H4 (a), G1, P21c) alone.
//! No code taken from Qt.

use std::f64::consts::SQRT_2;

use crate::Color;
use crate::qt_rect::DevicePixels;

/// Where a rounded box's path starts and which way it runs. The thin pen lays a pass for every
/// pixel each segment touches, so a pixel two segments touch gets two passes in the path's
/// order, and the order changes its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum QtBoxPath {
    /// From the left side's top end, clockwise on the screen: the top-left corner, the top
    /// side, the top-right corner, the right side, the bottom-right corner, the bottom side, the
    /// bottom-left corner and the left side. The path probe H4 (a) recorded for Breeze's list
    /// hover box.
    LeftClockwise,
    /// From the top side's left end, anticlockwise on the screen: the top-left corner, the left
    /// side, the bottom-left corner, the bottom side, the bottom-right corner, the right side,
    /// the top-right corner and the top side. The path probe G1 recorded for Breeze's current
    /// tab.
    TopAnticlockwise,
}

/// One pass of the thin pen: the pixel and the coverage, of 255, it is laid at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct QtPenPass {
    /// The pixel's column.
    pub x: i64,
    /// The pixel's row.
    pub y: i64,
    /// The pass's coverage, of 255, the pen's width already applied; a pass of 0 changes
    /// nothing.
    pub coverage: u8,
}

/// The thin pen's passes round a rounded box ([`qt_thin_pen_box`]).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct QtThinPen {
    /// Every pass inside the clip, in the order Qt lays them: segment by segment along the
    /// path, each segment's pixels in its own order.
    pub passes: Vec<QtPenPass>,
}

impl QtThinPen {
    /// The coverages of the passes at the pixel at column `x`, row `y`, in the order they are
    /// laid ([`raster_composite`] takes them so); empty where the pen lays none there.
    #[must_use]
    pub fn at(&self, x: i64, y: i64) -> Vec<u8> {
        self.passes
            .iter()
            .filter(|pass| pass.x == x && pass.y == y)
            .map(|pass| pass.coverage)
            .collect()
    }
}

/// The distance of a quarter circle's control points from its ends, of the radius: 4(√2 − 1)/3,
/// as the recorded paths show it (H4 (a), G1: a corner of radius 4.5 from 78.0005 with its
/// first control point at 75.5152).
const ARC_HANDLE: f64 = 4.0 * (SQRT_2 - 1.0) / 3.0;

/// How many times a cubic may be cut in two, each half once more.
const CUT_LEVELS: u32 = 6;

/// The largest magnitude of a mapped coordinate, in 1/64 device pixel, whose drawer arithmetic
/// (a 16.16 position, its steps across the clip) this function keeps within 64 bits: 2^40.
const FIXED_LIMIT: f64 = 1_099_511_627_776.0;

/// A point in device pixels.
type Point = [f64; 2];

/// The passes Qt 6.12.1's raster engine lays for an antialiased solid pen `width` logical
/// pixels wide, not cosmetic, round the rounded box `rect` (`[x, y, width, height]`, the pen's
/// centre line, in logical pixels) with the corner radii `radii` (top-left, top-right,
/// bottom-right, bottom-left; 0 a square corner, as G1's tab has at its foot), its path run as
/// `path`, under `QTransform(scale, 0, 0, scale, offset[0], offset[1])`, the passes outside the
/// device pixels `clip` dropped.
///
/// Qt draws such a pen with its thin line drawer where `width × scale` is at most 1 (Breeze's
/// 1.001 below scale 1, a pen of 1 at scale 1): each corner's quarter circle is cut into
/// straight pieces, each piece and side is drawn as a line two pixels thick across its minor
/// axis, and each pass is scaled by ⌊256 × width × scale⌋ / 256. The fill under the pen and the
/// compositing are the caller's: the passes are laid after the brush's, in order
/// ([`raster_source8`], [`raster_composite`]).
///
/// `None` where the drawer does not draw the pen or where this function's data stops:
/// `width × scale` above 1 (Qt then fills the pen's outline as a path, which is not described
/// here); a value that is not finite; a scale not above 0, a negative width, size or radius;
/// two radii on one side longer together than that side (what Qt then draws was not read); and
/// a mapped point whose 1/64 device pixel lies beyond 2^40, or arithmetic past 64 bits.
#[must_use]
pub fn qt_thin_pen_box(
    rect: [f64; 4],
    radii: [f64; 4],
    path: QtBoxPath,
    scale: f64,
    offset: [f64; 2],
    width: f64,
    clip: DevicePixels,
) -> Option<QtThinPen> {
    let [x, y, w, h] = rect;
    let [top_left, top_right, bottom_right, bottom_left] = radii;
    let values = [x, y, w, h, scale, offset[0], offset[1], width];
    if !values.iter().chain(radii.iter()).all(|v| v.is_finite()) {
        return None;
    }
    if scale <= 0.0 || width < 0.0 || w < 0.0 || h < 0.0 || radii.iter().any(|r| *r < 0.0) {
        return None;
    }
    if top_left + top_right > w
        || bottom_left + bottom_right > w
        || top_left + bottom_left > h
        || top_right + bottom_right > h
    {
        return None;
    }
    if width * scale > 1.0 {
        return None;
    }
    // A pen of width 0 is a hairline, laid at the drawer's coverage whole.
    let factor = if width == 0.0 {
        256
    } else {
        (256.0 * width * scale).floor().clamp(0.0, 256.0) as u64
    };
    let map =
        |[px, py]: Point| -> Point { [scale.mul_add(px, offset[0]), scale.mul_add(py, offset[1])] };
    let mut passes = Vec::new();
    let mut from = None;
    for segment in box_segments(rect, radii, path) {
        match segment {
            Segment::Start(at) => from = Some(map(at)),
            Segment::Line(to) => {
                let to = map(to);
                line(from?, to, factor, clip, &mut passes)?;
                from = Some(to);
            }
            Segment::Cubic(c1, c2, to) => {
                let (c1, c2, to) = (map(c1), map(c2), map(to));
                let mut ends = Vec::new();
                cut(from?, c1, c2, to, CUT_LEVELS, &mut ends);
                let mut start = from?;
                for end in ends {
                    line(start, end, factor, clip, &mut passes)?;
                    start = end;
                }
                from = Some(to);
            }
        }
    }
    Some(QtThinPen { passes })
}

/// A piece of a box's path, in logical pixels.
#[derive(Clone, Copy, Debug)]
enum Segment {
    /// The path's first point.
    Start(Point),
    /// A straight side to the point.
    Line(Point),
    /// A cubic with its two control points to its end.
    Cubic(Point, Point, Point),
}

/// The path of the rounded box `rect` with `radii`, run as `path`, closed where it started; a
/// corner of radius 0 is the sides' meeting, with no curve (G1's tab).
fn box_segments(rect: [f64; 4], radii: [f64; 4], path: QtBoxPath) -> Vec<Segment> {
    let [x, y, w, h] = rect;
    let (right, bottom) = (x + w, y + h);
    let [tl, tr, br, bl] = radii;
    let k = ARC_HANDLE;
    let corner = |radius: f64, c1: Point, c2: Point, end: Point| {
        (radius > 0.0).then_some(Segment::Cubic(c1, c2, end))
    };
    match path {
        QtBoxPath::LeftClockwise => [
            Some(Segment::Start([x, y + tl])),
            corner(tl, [x, y + tl - k * tl], [x + tl - k * tl, y], [x + tl, y]),
            Some(Segment::Line([right - tr, y])),
            corner(
                tr,
                [right - tr + k * tr, y],
                [right, y + tr - k * tr],
                [right, y + tr],
            ),
            Some(Segment::Line([right, bottom - br])),
            corner(
                br,
                [right, bottom - br + k * br],
                [right - br + k * br, bottom],
                [right - br, bottom],
            ),
            Some(Segment::Line([x + bl, bottom])),
            corner(
                bl,
                [x + bl - k * bl, bottom],
                [x, bottom - bl + k * bl],
                [x, bottom - bl],
            ),
            Some(Segment::Line([x, y + tl])),
        ]
        .into_iter()
        .flatten()
        .collect(),
        QtBoxPath::TopAnticlockwise => [
            Some(Segment::Start([x + tl, y])),
            corner(tl, [x + tl - k * tl, y], [x, y + tl - k * tl], [x, y + tl]),
            Some(Segment::Line([x, bottom - bl])),
            corner(
                bl,
                [x, bottom - bl + k * bl],
                [x + bl - k * bl, bottom],
                [x + bl, bottom],
            ),
            Some(Segment::Line([right - br, bottom])),
            corner(
                br,
                [right - br + k * br, bottom],
                [right, bottom - br + k * br],
                [right, bottom - br],
            ),
            Some(Segment::Line([right, y + tr])),
            corner(
                tr,
                [right, y + tr - k * tr],
                [right - tr + k * tr, y],
                [right - tr, y],
            ),
            Some(Segment::Line([x + tl, y])),
        ]
        .into_iter()
        .flatten()
        .collect(),
    }
}

/// The ends of the straight pieces the cubic from `p0` through `p1` and `p2` to `p3` is cut
/// into, in order, `p0` left out: a piece is cut in two at its middle while `level` is above 0
/// and a control point lies off the chord by the cross product's measure, |Δ × (P3 − P)| at
/// least (|Δx| + |Δy|) / 4 with Δ = P0 − P3; the first half wholly before the second.
fn cut(p0: Point, p1: Point, p2: Point, p3: Point, level: u32, ends: &mut Vec<Point>) {
    let [dx, dy] = [p0[0] - p3[0], p0[1] - p3[1]];
    let limit = (dx.abs() + dy.abs()) / 4.0;
    let off = |p: Point| (dx * (p3[1] - p[1]) - dy * (p3[0] - p[0])).abs();
    match level.checked_sub(1) {
        Some(next) if off(p1) >= limit || off(p2) >= limit => {
            let half = |a: Point, b: Point| [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            let (m01, m12, m23) = (half(p0, p1), half(p1, p2), half(p2, p3));
            let (m012, m123) = (half(m01, m12), half(m12, m23));
            let m = half(m012, m123);
            cut(p0, m01, m012, m, next, ends);
            cut(m, m123, m23, p3, next, ends);
        }
        _ => ends.push(p3),
    }
}

/// A device coordinate in 1/64 pixel, truncated towards zero; `None` beyond [`FIXED_LIMIT`].
fn fixed(v: f64) -> Option<i64> {
    let sixty_fourths = (64.0 * v).trunc();
    (sixty_fourths.abs() <= FIXED_LIMIT).then_some(sixty_fourths as i64)
}

/// The thin drawer's passes for the line from `from` to `to` (device pixels), each coverage
/// scaled by `factor` / 256, those inside `clip` appended to `passes` in the drawer's order:
/// along the major axis, two pixels a step across it. `None` where the arithmetic leaves 64
/// bits or a point lies beyond [`FIXED_LIMIT`].
fn line(
    from: Point,
    to: Point,
    factor: u64,
    clip: DevicePixels,
    passes: &mut Vec<QtPenPass>,
) -> Option<()> {
    let (x1, y1, x2, y2) = (
        fixed(from[0])?,
        fixed(from[1])?,
        fixed(to[0])?,
        fixed(to[1])?,
    );
    let steep = x2.checked_sub(x1)?.abs() < y2.checked_sub(y1)?.abs();
    // On a steep line the rows are the major axis: the same walk with x and y exchanged.
    let (mut a1, mut b1, mut a2, mut b2) = if steep {
        (y1, x1, y2, x2)
    } else {
        (x1, y1, x2, y2)
    };
    if a2 < a1 {
        (a1, b1, a2, b2) = (a2, b2, a1, b1);
    }
    let da = a2.checked_sub(a1)?;
    if da == 0 {
        return Some(());
    }
    let step = b2.checked_sub(b1)?.checked_mul(65536)?.checked_div(da)?;
    let lead = a1.rem_euclid(64).checked_sub(32)?.checked_mul(step)?;
    let start = b1
        .checked_sub(32)?
        .checked_mul(1024)?
        .checked_sub(lead.div_euclid(64))?;
    let (first, last) = (a1.div_euclid(64), a2.div_euclid(64));
    let (first_weight, last_weight) = if first == last {
        (da, 0)
    } else {
        (64_i64.checked_sub(a1.rem_euclid(64))?, a2.rem_euclid(64))
    };
    let (low, high) = if steep {
        (clip.top, clip.bottom)
    } else {
        (clip.left, clip.right)
    };
    // The first column is drawn whatever its weight; the last only where its weight is not 0.
    let end = if first == last || last_weight != 0 {
        last
    } else {
        last.checked_sub(1)?
    };
    let mut major = first.max(low);
    while major <= end.min(high) {
        let weight = if major == first {
            first_weight
        } else if major == last {
            last_weight
        } else {
            64
        };
        let position = start.checked_add(major.checked_sub(first)?.checked_mul(step)?)?;
        let fraction = position.div_euclid(256).rem_euclid(256);
        let minor = position.div_euclid(65536);
        let pair = [
            (minor, 255_i64.checked_sub(fraction)?),
            (minor.checked_add(1)?, fraction),
        ];
        for (across, cover) in pair {
            let (px, py) = if steep {
                (across, major)
            } else {
                (major, across)
            };
            if clip.contains(px, py) {
                let drawn = u64::try_from(cover.checked_mul(weight)?.div_euclid(64)).ok()?;
                let coverage = u8::try_from(drawn.checked_mul(factor)?.checked_div(256)?).ok()?;
                passes.push(QtPenPass {
                    x: px,
                    y: py,
                    coverage,
                });
            }
        }
        major = major.checked_add(1)?;
    }
    Some(())
}

/// The 8-bit premultiplied source `[r, g, b, a]` Qt 6.12.1's raster lays for `color`, held as
/// Qt holds a colour (16 bits a channel), at the painter opacity `opacity`: the opacity as
/// ⌊256 × o⌋ folded into the alpha, the premultiplication in 16 bits, one rounding to 8 bits;
/// all zeros where nothing is drawn (an opacity or an alpha of 0). `None` for an opacity that is
/// not a number.
#[must_use]
pub fn raster_source8(color: Color, opacity: f32) -> Option<[u8; 4]> {
    crate::platform::kcu_overlay::raster_source8([color.r, color.g, color.b, color.a], opacity)
}

/// The opaque 8-bit pixel `ground` after Qt 6.12.1's raster lays the 8-bit premultiplied
/// `source` ([`raster_source8`]) source-over in the passes `coverages`, in their order, each
/// over that many 255ths of the pixel and landing in 8 bits before the next. `None` for a
/// source whose colour exceeds its alpha, which no premultiplied colour has.
#[must_use]
pub fn raster_composite(ground: [u8; 3], source: [u8; 4], coverages: &[u8]) -> Option<[u8; 3]> {
    crate::platform::kcu_overlay::raster_composite(ground, source, coverages)
}

#[cfg(test)]
mod tests;
