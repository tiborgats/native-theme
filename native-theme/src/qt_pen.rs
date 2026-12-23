//! The passes Qt's raster engine lays for an antialiased pen no wider than a device pixel along
//! a path ([`qt_thin_pen_path`], [`qt_thin_pen_box`]), and the compositing of a solid colour in
//! such passes ([`qt_raster_source8`], [`qt_raster_composite`]).
//!
//! Implemented from behavioural descriptions (clean room, D10) of Qt 6.12.1's raster paint
//! engine (qtbase, LGPL-3.0): when its thin line drawer takes a pen and how it scales each
//! pass, and that drawer's passes for straight lines and for cubic curves cut into straight
//! pieces (the composite description's Appendix A); the drawer's rough clip of a line to the
//! device, its ends on open lines and a `drawLine` of no length, and its arithmetic at
//! negative and very large coordinates (the path fill description's second part, 2.1, 2.3, 9.1
//! and 9.2); and from the probes' recordings of Breeze
//! under Qt 6.12.1 (H4 (a), G1, P21c) and the descriptions' vectors alone. No code taken from
//! Qt.
//!
//! # A frame in Qt's order
//!
//! A Breeze frame is one `drawRoundedRect` (its path [`QtPath::rounded_box`] in
//! [`QtBoxPath::TopClockwise`], or [`QtPath::rounded_rect`]) with a brush and a pen, and Qt lays
//! it so, as section G of the path fill description's second part checks on every listed pixel
//! of G9's and G7's grabs:
//!
//! 1. the clip: the system's rectangles met with a painter clip path, which is whole pixels where
//!    it is a rectangle ([`crate::qt_clip_rect`]) or where the clip before it leaves one run
//!    over the same columns on every row ([`crate::QtClip`]); the rasterisers take the clip's
//!    bounding box;
//! 2. the brush, one pass of [`crate::qt_fill_path`]'s coverage (a rectangle's by
//!    [`crate::qt_fill_rect`]);
//! 3. the pen, its passes in the path's order ([`qt_pen_path`], either drawer by the scale);
//! 4. each pass under a clip that is not a rectangle scaled by its coverage
//!    ([`crate::QtClip::at`], [`crate::qt_clip_coverage`]); a colour of alpha 0 ([`qt_raster_source8`] all zeros) lays
//!    nothing. A clip path's antialiasing follows the `Antialiasing` hint of the drawing, not
//!    the hint at `setClipPath`: these coverages hold for a frame drawn with the hint on; an
//!    aliased drawing through a clip that is not a rectangle is not covered;
//! 5. over an opaque ground, each pass in turn in its own colour ([`qt_raster_composite`]).
//!
//! The crate gives these steps and no call that does all five: a connector that hands its
//! toolkit translucent layers needs the brush's and the pen's coverages apart, and one that knows
//! its ground lays the passes itself.

use std::collections::BTreeMap;

use crate::Color;
use crate::qt_path::{QtBoxPath, QtPath, QtPathCoverage, QtPathElement, QtPenJoin};
use crate::qt_rect::DevicePixels;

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

/// The thin pen's passes along a path ([`qt_thin_pen_path`], [`qt_thin_pen_box`]).
///
/// A connector that lays the pen over a ground it knows as an opaque colour lays each pixel's
/// passes in turn ([`QtThinPen::at`] or [`QtThinPen::pixels`], then [`qt_raster_composite`]),
/// which is Qt's colour; one that hands its toolkit a translucent layer, over a ground it does
/// not know, lays the pen's colour once per pixel at [`QtThinPen::coverage`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct QtThinPen {
    /// Every pass inside the clip, in the order Qt lays them.
    passes: Vec<QtPenPass>,
    /// `(row, column)` to the coverages of its passes other than 0, in order.
    by_pixel: BTreeMap<(i64, i64), Vec<u8>>,
}

impl QtThinPen {
    fn new(passes: Vec<QtPenPass>) -> Self {
        let mut by_pixel: BTreeMap<(i64, i64), Vec<u8>> = BTreeMap::new();
        for pass in passes.iter().filter(|pass| pass.coverage != 0) {
            by_pixel
                .entry((pass.y, pass.x))
                .or_default()
                .push(pass.coverage);
        }
        Self { passes, by_pixel }
    }

    /// Every pass inside the clip, in the order Qt lays them: segment by segment along the
    /// path, each segment's pixels in its own order, passes of 0 included.
    #[must_use]
    pub fn passes(&self) -> &[QtPenPass] {
        &self.passes
    }

    /// The coverages of the passes at the pixel at column `x`, row `y`, in the order they are
    /// laid ([`qt_raster_composite`] takes them so), passes of 0 left out; empty where the pen
    /// lays nothing there.
    #[must_use]
    pub fn at(&self, x: i64, y: i64) -> &[u8] {
        self.by_pixel.get(&(y, x)).map_or(&[], Vec::as_slice)
    }

    /// Each pixel the pen lays something on, row by row and each row left to right: its
    /// column, its row and its passes as [`QtThinPen::at`] gives them.
    pub fn pixels(&self) -> impl Iterator<Item = (i64, i64, &[u8])> {
        self.by_pixel
            .iter()
            .map(|(&(y, x), coverages)| (x, y, coverages.as_slice()))
    }

    /// The passes at the pixel at column `x`, row `y` folded into one coverage, of 255: each
    /// pass `c` over the coverage `m` laid so far gives `c + m × (255 − c) / 255`, rounded as
    /// Qt's 8-bit multiply rounds it; 0 where the pen lays nothing. It is the alpha the passes
    /// of a white pen leave on a transparent pixel (probe H4 (a)'s pen coverage), the coverage
    /// to lay the pen's colour at once where the ground is not known; over a known opaque
    /// ground it can differ from the passes laid in turn by the rounding of each pass.
    #[must_use]
    pub fn coverage(&self, x: i64, y: i64) -> u8 {
        fold(self.at(x, y))
    }
}

/// Passes folded into one coverage as a white pen's passes fold on a transparent pixel
/// ([`QtThinPen::coverage`]).
fn fold(passes: &[u8]) -> u8 {
    let folded = passes.iter().fold(0_u32, |mask, &c| {
        let t = mask.saturating_mul(u32::from(u8::MAX.saturating_sub(c)));
        u32::from(c).saturating_add(t.saturating_add(t >> 8).saturating_add(128) >> 8)
    });
    folded.min(255) as u8
}

/// The ends of a pen's open subpaths, `Qt::PenCapStyle` (the second part's 2.3 for the thin
/// drawer); a closed subpath (its last point its first) has none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum QtPenCap {
    /// `Qt::FlatCap`: the pen ends at the subpath's ends.
    Flat,
    /// `Qt::SquareCap`, `QPen`'s default and the wide pen's ([`crate::qt_wide_pen_path`]): the
    /// thin drawer lengthens the first and the last piece by half a pixel along its major axis.
    #[default]
    Square,
}

/// A pen as Qt 6.12.1's raster engine lays it at one scale ([`qt_pen_path`]): the thin
/// drawer's passes where `width × scale` is at most 1, the wide pen's outline coverage above.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum QtPenLaid {
    /// The thin drawer's passes ([`qt_thin_pen_path`]).
    Thin(QtThinPen),
    /// The wide pen's outline coverage, one pass per pixel ([`crate::qt_wide_pen_path`]).
    Wide(QtPathCoverage),
}

impl QtPenLaid {
    /// The coverages of the passes at the pixel at column `x`, row `y`, in the order they are
    /// laid, passes of 0 left out for the thin pen; empty where the pen lays nothing there.
    #[must_use]
    pub fn at(&self, x: i64, y: i64) -> &[u8] {
        match self {
            Self::Thin(pen) => pen.at(x, y),
            Self::Wide(coverage) => coverage.passes_at(x, y),
        }
    }

    /// The passes at the pixel folded into one coverage, of 255, as [`QtThinPen::coverage`]
    /// folds them (the wide pen's one pass as it is): the coverage to lay the pen's colour at
    /// once over a ground that is not known.
    #[must_use]
    pub fn coverage(&self, x: i64, y: i64) -> u8 {
        fold(self.at(x, y))
    }

    /// The opaque pixel `ground` at column `x`, row `y` after the pen's colour `source`
    /// ([`qt_raster_source8`]) is laid in the pen's passes there ([`qt_raster_composite`]).
    #[must_use]
    pub fn composite(&self, ground: [u8; 3], source: [u8; 4], x: i64, y: i64) -> Option<[u8; 3]> {
        qt_raster_composite(ground, source, self.at(x, y))
    }
}

/// The pen `width` logical pixels wide along `path` as Qt 6.12.1's raster engine lays it at
/// `scale`, the one call for every scale: [`qt_thin_pen_path`] where `width × scale` is at
/// most 1, [`crate::qt_wide_pen_path`] above, with the same arguments (`device` the thin
/// drawer's alone, `join` the wide pen's: the thin drawer has none) and `QPen`'s default ends
/// on both sides of that switch ([`QtPenCap::Square`], the wide pen's). Above 1, a path whose
/// every subpath is one line is Qt's `drawLine` of each ([`crate::qt_wide_line`]), as
/// [`crate::qt_wide_pen_path`] says. The brush under it is [`crate::qt_fill_path`] of the same
/// path; a box's path is [`QtPath::rounded_box`].
///
/// `None` where the function it takes is.
#[must_use]
pub fn qt_pen_path(
    path: &QtPath,
    scale: f64,
    offset: [f64; 2],
    width: f64,
    join: QtPenJoin,
    device: DevicePixels,
    clip: DevicePixels,
) -> Option<QtPenLaid> {
    if !(width * scale).is_finite() {
        return None;
    }
    if width * scale > 1.0 {
        crate::qt_wide_pen_path(path, scale, offset, width, join, clip).map(QtPenLaid::Wide)
    } else {
        qt_thin_pen_path(path, scale, offset, width, QtPenCap::Square, device, clip)
            .map(QtPenLaid::Thin)
    }
}

/// The passes Qt 6.12.1's raster engine lays for an antialiased solid pen `width` logical
/// pixels wide, not cosmetic, along `path` under `QTransform(scale, 0, 0, scale, offset[0],
/// offset[1])` on a device of the pixels `device`, the passes outside the device pixels `clip`
/// dropped.
///
/// Qt draws such a pen with its thin line drawer where `width × scale` is at most 1 (Breeze's
/// 1.001 below scale 1, a pen of 1 at scale 1). Each point is mapped as `scale × v + offset`
/// in one rounding (a fused multiply-add, `qt_rect`'s F1: no recording tells it from two
/// roundings); each subpath is drawn apart, each cubic cut into straight pieces, and each
/// piece and line cut to the device widened by a pixel before and two after
/// (`[left − 1, right + 2]`, likewise for rows; a line with a coordinate that is not finite is
/// dropped) and drawn as a line two pixels thick across its minor axis, its 1/64 positions
/// truncated toward 0 and every later division rounded down. Each pass is scaled by
/// ⌊256 × width × scale⌋ / 256, or laid whole for a width of 0 (Qt's hairline). Passes of 0
/// are kept in [`QtThinPen::passes`]. The fill under the pen and the compositing are the
/// caller's: the passes are laid after the brush's, in order ([`qt_raster_source8`],
/// [`qt_raster_composite`]).
///
/// An open subpath's ends are `cap`'s (the second part's 2.3): with [`QtPenCap::Square`] the
/// first piece of the subpath (a line, or a cubic's first straight piece) starts half a pixel
/// earlier along its major axis, its minor position moved back by half a step, and the last
/// piece ends half a pixel later, the ends taken in the direction each piece is drawn. A closed
/// subpath (its last point its first, as the path holds them, before they are mapped) has no
/// ends; one whose last point lies a rounding from its first is open, even where the two map to
/// one device point.
///
/// The work grows with the path's elements (a cubic cut into at most 64 pieces) and, for each
/// piece, with the columns or rows of `clip` it crosses: the clip bounds it.
///
/// `None` where the drawer does not draw the pen or where the descriptions stop:
/// `width × scale` above 1 (Qt then fills the pen's outline, [`crate::qt_wide_pen_path`]); a
/// width, scale or offset that is not finite; a scale not above 0; a negative width; and a
/// device so large that a 1/64 position leaves 32 bits (about 33.5 million pixels), or
/// arithmetic past 64 bits. A piece whose ends truncate to one 1/64 position draws nothing,
/// whatever its ends (the third part's section 8: 72 of Qt's drawings).
#[must_use]
pub fn qt_thin_pen_path(
    path: &QtPath,
    scale: f64,
    offset: [f64; 2],
    width: f64,
    cap: QtPenCap,
    device: DevicePixels,
    clip: DevicePixels,
) -> Option<QtThinPen> {
    if ![scale, offset[0], offset[1], width]
        .iter()
        .all(|v| v.is_finite())
    {
        return None;
    }
    if scale <= 0.0 || width < 0.0 || width * scale > 1.0 {
        return None;
    }
    let factor = if width == 0.0 {
        256
    } else {
        (256.0 * (width * scale)).floor().clamp(0.0, 256.0) as u64
    };
    let bounds = [
        device.left as f64 - 1.0,
        device.top as f64 - 1.0,
        device.right as f64 + 2.0,
        device.bottom as f64 + 2.0,
    ];
    let map =
        |[x, y]: Point| -> Point { [scale.mul_add(x, offset[0]), scale.mul_add(y, offset[1])] };
    let mut passes = Vec::new();
    // Each subpath's straight pieces in device pixels, drawn when the subpath ends, so that its
    // first and last pieces are known; and its first and last points as the path holds them,
    // which decide whether it is open.
    let mut pieces: Vec<(Point, Point)> = Vec::new();
    let mut own: Option<(Point, Point)> = None;
    let mut draw = |pieces: &mut Vec<(Point, Point)>, own: Option<(Point, Point)>| -> Option<()> {
        let open = !pieces.is_empty() && own.is_some_and(|(first, last)| first != last);
        let capped = open && cap == QtPenCap::Square;
        let last = pieces.len().saturating_sub(1);
        for (i, &(from, to)) in pieces.iter().enumerate() {
            let ends = Ends {
                begin: capped && i == 0,
                end: capped && i == last,
            };
            if let Some((from, to)) = rough_clip(from, to, bounds) {
                line(from, to, factor, ends, clip, &mut passes)?;
            }
        }
        pieces.clear();
        Some(())
    };
    let mut current = None;
    for element in path.elements() {
        match *element {
            QtPathElement::MoveTo(at) => {
                draw(&mut pieces, own)?;
                current = Some(map(at));
                own = Some((at, at));
            }
            QtPathElement::LineTo(to) => {
                own = own.map(|(first, _)| (first, to));
                let to = map(to);
                pieces.push((current?, to));
                current = Some(to);
            }
            QtPathElement::CubicTo(c1, c2, to) => {
                own = own.map(|(first, _)| (first, to));
                let (c1, c2, to) = (map(c1), map(c2), map(to));
                let mut ends = Vec::new();
                cut(current?, c1, c2, to, CUT_LEVELS, &mut ends);
                let mut start = current?;
                for end in ends {
                    pieces.push((start, end));
                    start = end;
                }
                current = Some(to);
            }
        }
    }
    draw(&mut pieces, own)?;
    Some(QtThinPen::new(passes))
}

/// Which ends of a piece the pen lengthens ([`QtPenCap::Square`]), in the direction the path
/// runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Ends {
    /// The piece's start.
    begin: bool,
    /// The piece's end.
    end: bool,
}

/// The thin pen ([`qt_thin_pen_path`]) along the rounded box `rect` (`[x, y, width, height]`,
/// the pen's centre line, in logical pixels) with the corner radii `radii` (`[across, down]`
/// per corner: top-left, top-right, bottom-right, bottom-left; 0 a square corner, as G1's tab
/// has at its foot), its path built by [`QtPath::rounded_box`] and run as `order`.
///
/// `None` where [`QtPath::rounded_box`] or [`qt_thin_pen_path`] is.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn qt_thin_pen_box(
    rect: [f64; 4],
    radii: [[f64; 2]; 4],
    order: QtBoxPath,
    scale: f64,
    offset: [f64; 2],
    width: f64,
    device: DevicePixels,
    clip: DevicePixels,
) -> Option<QtThinPen> {
    let path = QtPath::rounded_box(rect, radii, order)?;
    qt_thin_pen_path(&path, scale, offset, width, QtPenCap::Square, device, clip)
}

/// The thin pen's passes for `drawLine` from `from` to `to` (logical pixels): the open path of
/// that one line ([`qt_thin_pen_path`], its ends `cap`'s, kept whatever its length), but where
/// the two ends map to points fuzzily one (each coordinate within 10^-12 of the other relative,
/// or absolute where one of the two is 0), one pass of 255 (the width then applied) at the
/// pixel holding the first, without ends (the path fill description's second part, 2.3; its
/// third part, section 8).
///
/// `None` where [`qt_thin_pen_path`] is.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn qt_thin_pen_line(
    from: [f64; 2],
    to: [f64; 2],
    scale: f64,
    offset: [f64; 2],
    width: f64,
    cap: QtPenCap,
    device: DevicePixels,
    clip: DevicePixels,
) -> Option<QtThinPen> {
    let mut path = QtPath::new();
    path.move_to(from);
    path.push_line(to);
    let pen = qt_thin_pen_path(&path, scale, offset, width, cap, device, clip)?;
    let map = |v: f64, d: f64| scale.mul_add(v, d);
    let (a, b) = (
        [map(from[0], offset[0]), map(from[1], offset[1])],
        [map(to[0], offset[0]), map(to[1], offset[1])],
    );
    if !crate::qt_path::point_eq(a, b) {
        return Some(pen);
    }
    let factor = if width == 0.0 {
        256
    } else {
        (256.0 * (width * scale)).floor().clamp(0.0, 256.0) as u64
    };
    let (x, y) = (a[0].floor(), a[1].floor());
    let mut passes = Vec::new();
    if x.abs() < FIXED_LIMIT && y.abs() < FIXED_LIMIT && clip.contains(x as i64, y as i64) {
        let coverage = u8::try_from(255_u64.checked_mul(factor)? >> 8).ok()?;
        passes.push(QtPenPass {
            x: x as i64,
            y: y as i64,
            coverage,
        });
    }
    Some(QtThinPen::new(passes))
}

/// How many times a cubic may be cut in two, each half once more.
const CUT_LEVELS: u32 = 6;

/// The largest magnitude of a 1/64 device position, which Qt holds in 32 bits.
const FIXED_LIMIT: f64 = 2_147_483_647.0;

/// A point in device pixels.
type Point = [f64; 2];

/// The line from `from` to `to` cut to `bounds` (`[x min, y min, x max, y max]`) as the
/// drawer's line clip cuts it: in x, then in y, the first end moved first and the second
/// moved along the line through the first's new place; `None` where it drops the line (a
/// coordinate not finite, or both ends beyond one bound).
pub(crate) fn rough_clip(from: Point, to: Point, bounds: [f64; 4]) -> Option<(Point, Point)> {
    let [mut x1, mut y1] = from;
    let [mut x2, mut y2] = to;
    if ![x1, y1, x2, y2].iter().all(|v| v.is_finite()) {
        return None;
    }
    let [x_min, y_min, x_max, y_max] = bounds;
    if x1 < x_min {
        if x2 <= x_min {
            return None;
        }
        y1 += (y2 - y1) / (x2 - x1) * (x_min - x1);
        x1 = x_min;
    } else if x1 > x_max {
        if x2 >= x_max {
            return None;
        }
        y1 += (y2 - y1) / (x2 - x1) * (x_max - x1);
        x1 = x_max;
    }
    if x2 < x_min {
        y2 += (y2 - y1) / (x2 - x1) * (x_min - x2);
        x2 = x_min;
    } else if x2 > x_max {
        y2 += (y2 - y1) / (x2 - x1) * (x_max - x2);
        x2 = x_max;
    }
    if y1 < y_min {
        if y2 <= y_min {
            return None;
        }
        x1 += (x2 - x1) / (y2 - y1) * (y_min - y1);
        y1 = y_min;
    } else if y1 > y_max {
        if y2 >= y_max {
            return None;
        }
        x1 += (x2 - x1) / (y2 - y1) * (y_max - y1);
        y1 = y_max;
    }
    if y2 < y_min {
        x2 += (x2 - x1) / (y2 - y1) * (y_min - y2);
        y2 = y_min;
    } else if y2 > y_max {
        x2 += (x2 - x1) / (y2 - y1) * (y_max - y2);
        y2 = y_max;
    }
    Some(([x1, y1], [x2, y2]))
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

/// A device coordinate in 1/64 pixel, truncated towards zero; `None` beyond 32 bits.
fn fixed(v: f64) -> Option<i64> {
    let sixty_fourths = (64.0 * v).trunc();
    (sixty_fourths.abs() <= FIXED_LIMIT).then_some(sixty_fourths as i64)
}

/// The thin drawer's passes for the line from `from` to `to` (device pixels), its `ends`
/// lengthened by half a pixel along the major axis, each coverage scaled by `factor` / 256,
/// those inside `clip` appended to `passes` in the drawer's order: along the major axis, two
/// pixels a step across it; nothing where its ends share their 1/64 position. `None` where the
/// arithmetic leaves 64 bits or a position leaves 32.
fn line(
    from: Point,
    to: Point,
    factor: u64,
    ends: Ends,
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
    // The ends swap with the points.
    let Ends { mut begin, mut end } = ends;
    if a2 < a1 {
        (a1, b1, a2, b2) = (a2, b2, a1, b1);
        (begin, end) = (end, begin);
    }
    let da = a2.checked_sub(a1)?;
    // Both ends at one 1/64 position (the major axis's distance at least the minor's): nothing,
    // whatever the ends (the third part's section 8).
    if da == 0 {
        return Some(());
    }
    let step = b2.checked_sub(b1)?.checked_mul(65536)?.checked_div(da)?;
    let lead = a1.rem_euclid(64).checked_sub(32)?.checked_mul(step)?;
    let mut start = b1
        .checked_sub(32)?
        .checked_mul(1024)?
        .checked_sub(lead.div_euclid(64))?;
    // The second part's 2.3: the start moved back by half a pixel and the minor position by
    // half a step after the minor position is taken; the end moved on by half a pixel.
    if begin {
        a1 = a1.checked_sub(32)?;
        start = start.checked_sub(step.div_euclid(2))?;
    }
    if end {
        a2 = a2.checked_add(32)?;
    }
    let da = a2.checked_sub(a1)?;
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
pub fn qt_raster_source8(color: Color, opacity: f32) -> Option<[u8; 4]> {
    crate::platform::kcu_overlay::raster_source8([color.r, color.g, color.b, color.a], opacity)
}

/// The opaque 8-bit pixel `ground` after Qt 6.12.1's raster lays the 8-bit premultiplied
/// `source` ([`qt_raster_source8`]) source-over in the passes `coverages`, in their order, each
/// over that many 255ths of the pixel and landing in 8 bits before the next. `None` for a
/// source whose colour exceeds its alpha, which no premultiplied colour has.
#[must_use]
pub fn qt_raster_composite(ground: [u8; 3], source: [u8; 4], coverages: &[u8]) -> Option<[u8; 3]> {
    crate::platform::kcu_overlay::raster_composite(ground, source, coverages)
}

#[cfg(test)]
mod tests;
