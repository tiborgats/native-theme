//! The device pixels Qt's raster engine paints for an aliased rectangle under a scale: the
//! brush's block, the pen's one-pixel outline and the pen's coverage.
//!
//! Implemented from a behavioural description (clean room, D10) of Qt 6.12.1's raster paint
//! engine, its scanline rasterizer and its one-pixel stroker, and from that description's
//! vector table (`tests/vectors/qt_aliased_rect.txt`) alone; no code taken from Qt. The
//! description names the build it describes: KDE's Qt, compiled with fused multiply-add, which
//! takes a single-rounding `fma` at three points (F1, the point mapping; F2, the fill's top and
//! bottom; F3, the fill's left and right edges) and plain rounded operations everywhere else.
//! The antialiased rectangle and the wide `drawLine` ([`qt_fill_rect`], [`qt_wide_line`]) follow
//! the path fill description's second part (its section 1) and its vectors RR, RC, C-R and C-W
//! (`tests/vectors/qt_path_fill_2.txt`), the same rasteriser at the same three points.

use crate::qt_path::QtPathCoverage;
use crate::qt_pen::QtPenCap;

/// A box of whole device pixels, both ends included on each axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DevicePixels {
    /// The first column.
    pub left: i64,
    /// The first row.
    pub top: i64,
    /// The last column.
    pub right: i64,
    /// The last row.
    pub bottom: i64,
}

impl DevicePixels {
    /// The columns `left` to `right` and the rows `top` to `bottom`, both ends included.
    #[must_use]
    pub const fn new(left: i64, top: i64, right: i64, bottom: i64) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// Whether the box holds the pixel at column `x`, row `y`.
    #[must_use]
    pub const fn contains(&self, x: i64, y: i64) -> bool {
        self.left <= x && x <= self.right && self.top <= y && y <= self.bottom
    }

    /// Whether the box holds no pixel.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.right < self.left || self.bottom < self.top
    }
}

/// The fill's edges as Qt recomputes them, in device pixels, after they are clamped to the
/// clip's bounding box: the fill's columns and rows are those whose middles lie between them,
/// a middle on the left or top edge left out and one on the right or bottom edge included.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct QtFillEdges {
    /// The left edge.
    pub left: f64,
    /// The right edge.
    pub right: f64,
    /// The top edge.
    pub top: f64,
    /// The bottom edge.
    pub bottom: f64,
}

/// The pen of one device pixel round an aliased rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct QtPen {
    /// The box whose one-pixel outline the pen covers: its first and last columns on every
    /// row of it, its first and last rows on every column, each pixel once.
    pub outline: DevicePixels,
    /// The pen's coverage, of 255, at which each of its pixels is blended over what is under
    /// it.
    pub coverage: u8,
}

impl QtPen {
    /// Whether the pen covers the pixel at column `x`, row `y`, before the clip.
    #[must_use]
    pub const fn covers(&self, x: i64, y: i64) -> bool {
        let o = self.outline;
        o.contains(x, y) && (x == o.left || x == o.right || y == o.top || y == o.bottom)
    }
}

/// What Qt paints for an aliased rectangle ([`qt_aliased_rect`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct QtAliasedRect {
    /// The brush's pixels, each at full coverage, painted first; `None` where it paints none.
    /// They lie within the clip's bounding box; of a clip of several rectangles, the pixels
    /// outside them are left alone, which is the caller's to apply.
    pub fill: Option<DevicePixels>,
    /// The fill's recomputed edges, where the fill got as far as computing them: `None` where
    /// the line Qt draws the fill as is dropped before (it lies outside the clip, or the clip
    /// is empty).
    pub fill_edges: Option<QtFillEdges>,
    /// The pen, painted after the brush; `None` where none was asked for or where the pen is
    /// outside what [`qt_aliased_rect`]'s description covers. Its pixels outside the clip's
    /// rectangles are dropped, which is the caller's to apply.
    pub pen: Option<QtPen>,
}

/// What Qt 6.12.1's raster engine paints for an aliased `drawRect(QRectF(0, 0, width,
/// height))` under `QTransform(scale, 0, 0, scale, offset[0], offset[1])` on a 32-bit image, with
/// a solid brush and, where `pen` is true, a solid pen one logical pixel wide, not cosmetic.
///
/// `clip` is the clip's bounding box in device pixels, `None` for no clip; `image` the image's
/// width and height in device pixels, `None` where the caller states that the image holds the
/// clip and the rectangle's mapped corners, a pixel's width round them included.
///
/// `None` for what the description this follows does not cover, or no data checked: a scale,
/// offset or size that is not finite, a scale or size that is not positive, neither a clip nor
/// an image, a clip or an image with a negative corner, an image `i64::MIN` wide or high, and a
/// fill whose arithmetic leaves the finite doubles (a rectangle some 1e154 device pixels wide
/// cut by the clip: its squared length overflows). A rectangle under about 1e-162 device pixels
/// wide, whose squared length underflows to 0, has no fill (`fill` and `fill_edges` `None`), as
/// the path fill description's second part, 1.3 step 4, draws nothing for a cut of no length.
///
/// The fill is still given where the pen is outside what the description covers; the pen is
/// then `None`: a pen at a scale above 1 (wider than a device pixel), round a rectangle whose
/// mapped corners lie left of or above the image's corner or more than a pixel beyond its far
/// edges, or beyond what Qt's 26.6 fixed point holds in an `i64`, and round a rectangle under 2
/// device pixels wide or high as Qt's stroker rounds them.
#[must_use]
pub fn qt_aliased_rect(
    scale: f64,
    offset: [f64; 2],
    size: [f64; 2],
    pen: bool,
    clip: Option<DevicePixels>,
    image: Option<[i64; 2]>,
) -> Option<QtAliasedRect> {
    let [dx, dy] = offset;
    let [width, height] = size;
    let finite = [scale, dx, dy, width, height].iter().all(|v| v.is_finite());
    if !finite || scale <= 0.0 || width <= 0.0 || height <= 0.0 {
        return None;
    }
    let bounds = bounds(clip, image)?;
    let fill_edges = fill_edges(scale, dx, dy, width, height, bounds)?;
    let fill = fill_edges.and_then(fill_pixels);
    let pen = if pen && scale <= 1.0 {
        pen_outline(scale, dx, dy, width, height, image)
    } else {
        None
    };
    Some(QtAliasedRect {
        fill,
        fill_edges,
        pen,
    })
}

/// The `QPainter` call that lays a rectangle's brush ([`qt_fill_rect`]): antialiased, they all
/// lay the same coverage; aliased, they do not (the path fill description's third part,
/// section 5). Aliased, each lays whole pixels at 255.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum QtRectCall {
    /// `drawRect` and `drawRects` of a `QRectF`, and `drawRoundedRect` with a radius of 0 or
    /// less: aliased, the rectangle route's aliased branch (the second part's 1.4), the pixels
    /// whose middles lie between its recomputed edges, as [`qt_aliased_rect`]'s fill (5.3).
    DrawRect,
    /// `drawRect` and `drawRects` of an integer `QRect` (`rect` whole numbers): aliased, at
    /// scale 1 the rectangle moved by the offset truncated toward zero, its size as given; at
    /// another scale [`QtRectCall::FillRect`]'s rule (5.2).
    DrawIntegerRect,
    /// `fillRect` of a `QRectF` or a `QRect`, with a brush or a colour: aliased, at scale 1 the
    /// edges `x + dx` and `(x + dx) + w` each rounded half away from zero; at another scale the
    /// near corner mapped and the far edge recomputed from the mapped width, `tl + (br − tl)`,
    /// both rounded so (5.1). Where an edge falls on a pixel's middle this differs from
    /// [`QtRectCall::DrawRect`].
    FillRect,
}

/// The coverage Qt 6.12.1's raster engine lays for the brush of the rectangle `rect` (`[x, y,
/// w, h]`, logical pixels) drawn by `call` under `QTransform(scale, 0, 0, scale, offset[0],
/// offset[1])` on a 32-bit image, antialiased or not, cut to the clip's box `clip` (device
/// pixels): Qt's route for `drawRect` and `drawRects` (real or integer), `fillRect` with a
/// brush or a colour, and `drawRoundedRect` with a radius of 0 or less (the path fill
/// description's second part, 1.1 to 1.4), not for a rectangle held in a `QPainterPath`
/// ([`crate::qt_fill_path`]). Antialiased, the rectangle is drawn as one line through its
/// middle, as wide as the rectangle is high, turned upright; each column's covered width and
/// each row's covered height in 1/65536 of a pixel give a pixel's coverage ⌊⌊height × width ×
/// 255 / 65536⌋ / 65536⌋ (a pixel half covered each way is 63, where a path's fill gives 64).
/// Aliased, whole pixels at 255, as `call` says ([`QtRectCall`]). The colour is the caller's,
/// one pass at this coverage: for `fillRect` with a colour too its 16 bits a channel at the
/// painter's opacity ([`crate::qt_raster_source8`]).
///
/// `clip` is the device's pixels cut to the bounding box of Qt's clip; pixels outside a clip
/// of several rectangles or of a path are the caller's to leave out or to scale
/// ([`crate::qt_clip_coverage`]). A rectangle less than 1/64 of a device pixel wide or high
/// lays nothing, except aliased by [`QtRectCall::FillRect`] and
/// [`QtRectCall::DrawIntegerRect`], whose rounded edges decide; a negative size runs the other
/// way, the edges taken from the smaller to the larger.
///
/// The aliased calls are checked on the third part's section V (190 calls, every one exact) and
/// on Qt's drawings with half-pixel edges, clips and negative sizes (section F of
/// `tests/vectors/qt_lines_rects.txt`).
///
/// `None` for what the description does not cover: a value that is not finite, a scale not
/// above 0, a clip with a negative corner, an edge beyond 2^47 / 65536 pixels, a coverage of
/// more pixels than a path's fill may hold; aliased by [`QtRectCall::FillRect`] or
/// [`QtRectCall::DrawIntegerRect`], an edge whose rounding leaves Qt's 32-bit int (Qt's drawings
/// then differ), and by [`QtRectCall::DrawIntegerRect`] values that are not whole numbers in an
/// `i32`, or a negative size at scale 1 (how Qt makes it positive was not measured).
#[must_use]
pub fn qt_fill_rect(
    rect: [f64; 4],
    call: QtRectCall,
    scale: f64,
    offset: [f64; 2],
    antialiased: bool,
    clip: DevicePixels,
) -> Option<QtPathCoverage> {
    if !finite(&rect) || !finite(&[scale, offset[0], offset[1]]) || scale <= 0.0 {
        return None;
    }
    if clip.left < 0 || clip.top < 0 {
        return None;
    }
    if !antialiased && call != QtRectCall::DrawRect {
        return rounded_corners(rect, call, scale, offset, clip);
    }
    let [mut x, mut y, mut w, mut h] = rect;
    if w < 0.0 {
        x += w;
        w = -w;
    }
    if h < 0.0 {
        y += h;
        h = -h;
    }
    if w <= 0.0 || h <= 0.0 {
        return Some(QtPathCoverage::empty());
    }
    let bounds = (!clip.is_empty()).then_some(clip);
    let Some(edges) = rect_edges([x, y, w, h], scale, offset, bounds)? else {
        return Some(QtPathCoverage::empty());
    };
    laid(edges, clip, antialiased)
}

/// The coverage Qt 6.12.1's raster engine lays for `drawLine` from `from` to `to` (logical
/// pixels) with a solid pen `width` logical pixels wide, not cosmetic, ended by `cap`, under
/// `QTransform(scale, 0, 0, scale, offset[0], offset[1])`, antialiased, cut to the clip's box
/// `clip`, where `width × scale` is above 1: the line rasteriser of [`qt_fill_rect`], the line
/// `width × scale` device pixels wide, lengthened by half that at each end for
/// [`QtPenCap::Square`] (the path fill description's second part, 1.6). Mapped ends fuzzily
/// one point (each coordinate within 10^-12 of the other relative, or absolute where one of the
/// two is 0: the third part's 4.2) lay a square as wide as the pen, centred on the first, for
/// [`QtPenCap::Square`] and nothing for [`QtPenCap::Flat`]. Checked on 40 of Qt's drawings (section L of
/// `tests/vectors/qt_lines_rects.txt`: both ends, lines of no length, past the image and under a
/// clip rectangle), every pixel exact.
///
/// `None` where `width × scale` is 1 or less (Qt's thin drawer lays the pen,
/// [`crate::qt_thin_pen_path`]); for a line neither flat nor upright to 1/64 of a device pixel,
/// which the description does not cover; and where [`qt_fill_rect`] is `None`.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn qt_wide_line(
    from: [f64; 2],
    to: [f64; 2],
    scale: f64,
    offset: [f64; 2],
    width: f64,
    cap: QtPenCap,
    clip: DevicePixels,
) -> Option<QtPathCoverage> {
    let values = [
        from[0], from[1], to[0], to[1], scale, offset[0], offset[1], width,
    ];
    if !finite(&values) || scale <= 0.0 || width * scale <= 1.0 {
        return None;
    }
    if clip.left < 0 || clip.top < 0 {
        return None;
    }
    let wide = width * scale;
    let a = [
        map(scale, from[0], offset[0]),
        map(scale, from[1], offset[1]),
    ];
    let b = [map(scale, to[0], offset[0]), map(scale, to[1], offset[1])];
    let square = cap == QtPenCap::Square;
    let (a, b, rho, square) = if !crate::qt_path::point_eq(a, b) {
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        (a, b, wide / length, square)
    } else if square {
        let half = wide / 2.0;
        ([a[0] - half, a[1]], [a[0] + half, a[1]], 1.0, false)
    } else {
        return Some(QtPathCoverage::empty());
    };
    let bounds = (!clip.is_empty()).then_some(clip);
    let Some(edges) = line_edges(a, b, rho, square, bounds)? else {
        return Some(QtPathCoverage::empty());
    };
    laid(edges, clip, true)
}

/// The coverage between the fill's edges: [`antialiased`], or every pixel [`fill_pixels`] gives
/// at 255.
fn laid(edges: QtFillEdges, clip: DevicePixels, antialiased: bool) -> Option<QtPathCoverage> {
    if antialiased {
        return self::antialiased(edges, clip);
    }
    let Some(pixels) = fill_pixels(edges) else {
        return Some(QtPathCoverage::empty());
    };
    solid(pixels)
}

/// Every pixel of `pixels` at 255.
fn solid(pixels: DevicePixels) -> Option<QtPathCoverage> {
    let mut coverage = QtPathCoverage::zeroed(pixels)?;
    for y in pixels.top..=pixels.bottom {
        for x in pixels.left..=pixels.right {
            coverage.set(x, y, 255)?;
        }
    }
    Some(coverage)
}

/// The aliased brush of `fillRect` and of `drawRect` of a `QRect` (`call`), `rect` as the caller
/// gives it (the path fill description's third part, 5.1 and 5.2): at scale 1, `fillRect`'s
/// corner `x + dx` rounded half away from zero to Qt's int and its far edge `(x + dx) + w`
/// likewise, `drawRect` of a `QRect` moved by the offset truncated toward zero; at another
/// scale, the near corner mapped (F1) and the far edge recomputed from the mapped width,
/// `tl + (br − tl)`, both rounded. The pixels run from the smaller edge up to, not including,
/// the larger, cut to `clip`. `None` where a rounded edge leaves Qt's int, and for `drawRect` of
/// a `QRect` whose values are not whole numbers in an `i32` or, at scale 1, whose size is
/// negative (how Qt makes it positive was not measured).
fn rounded_corners(
    rect: [f64; 4],
    call: QtRectCall,
    scale: f64,
    offset: [f64; 2],
    clip: DevicePixels,
) -> Option<QtPathCoverage> {
    let [x, y, w, h] = rect;
    let int = |v: f64| crate::qt_path::qround_int(v);
    let integer = call == QtRectCall::DrawIntegerRect;
    if integer && !rect.iter().all(|v| v.fract() == 0.0 && int(*v).is_some()) {
        return None;
    }
    let edges = |u: f64, size: f64, d: f64| -> Option<(i64, i64)> {
        if scale != 1.0 {
            let near = map(scale, u, d);
            let far = map(scale, u + size, d);
            Some((int(near)?, int(near + (far - near))?))
        } else if integer {
            let moved = int(u)?.checked_add(int(d.trunc())?)?;
            Some((moved, moved.checked_add(int(size)?)?))
        } else {
            let moved = u + d;
            Some((int(moved)?, int(moved + size)?))
        }
    };
    if integer && scale == 1.0 && (w < 0.0 || h < 0.0) {
        return None;
    }
    let (left, right) = edges(x, w, offset[0])?;
    let (top, bottom) = edges(y, h, offset[1])?;
    if clip.is_empty() {
        return Some(QtPathCoverage::empty());
    }
    let (far_x, far_y) = (clip.right.checked_add(1)?, clip.bottom.checked_add(1)?);
    let within = |v: i64, low: i64, high: i64| v.max(low).min(high);
    let pixels = DevicePixels::new(
        within(left.min(right), clip.left, far_x),
        within(top.min(bottom), clip.top, far_y),
        within(left.max(right), clip.left, far_x).checked_sub(1)?,
        within(top.max(bottom), clip.top, far_y).checked_sub(1)?,
    );
    if pixels.is_empty() {
        return Some(QtPathCoverage::empty());
    }
    solid(pixels)
}

/// A logical coordinate `u` mapped to the device by `scale` and `offset` (F1).
fn map(scale: f64, u: f64, offset: f64) -> f64 {
    scale.mul_add(u, offset)
}

/// The box the fill is cut to, C: the image intersected with the clip's bounding box, the
/// whole image where there is no clip; `Some(None)` where it is empty, `None` where neither is
/// given or one has a negative corner.
fn bounds(clip: Option<DevicePixels>, image: Option<[i64; 2]>) -> Option<Option<DevicePixels>> {
    let whole = match image {
        Some([w, h]) => Some(DevicePixels::new(
            0,
            0,
            w.checked_sub(1)?,
            h.checked_sub(1)?,
        )),
        None => None,
    };
    let cut = match (clip, whole) {
        (Some(clip), Some(whole)) => DevicePixels::new(
            clip.left.max(whole.left),
            clip.top.max(whole.top),
            clip.right.min(whole.right),
            clip.bottom.min(whole.bottom),
        ),
        (Some(only), None) | (None, Some(only)) => only,
        (None, None) => return None,
    };
    let corners = [clip, whole].into_iter().flatten();
    if corners.clone().any(|b| b.left < 0 || b.top < 0) {
        return None;
    }
    Some((!cut.is_empty()).then_some(cut))
}

/// The fill's edges of the rectangle `[0, 0, width, height]` ([`rect_edges`]).
fn fill_edges(
    scale: f64,
    dx: f64,
    dy: f64,
    width: f64,
    height: f64,
    bounds: Option<DevicePixels>,
) -> Option<Option<QtFillEdges>> {
    rect_edges([0.0, 0.0, width, height], scale, [dx, dy], bounds)
}

/// The fill's edges of the rectangle `rect` (`[x, y, w, h]`, `w` and `h` above 0): the
/// rectangle turned into a horizontal line through its middle, `h / w` times as thick as it is
/// long, its ends mapped (F1), then drawn as [`line_edges`] draws a line without caps.
fn rect_edges(
    rect: [f64; 4],
    scale: f64,
    offset: [f64; 2],
    bounds: Option<DevicePixels>,
) -> Option<Option<QtFillEdges>> {
    let [x, y, w, h] = rect;
    let middle = (y + (y + h)) * 0.5;
    let m = map(scale, middle, offset[1]);
    let a = [map(scale, x, offset[0]), m];
    let b = [map(scale, x + w, offset[0]), m];
    line_edges(a, b, h / w, false, bounds)
}

/// A point in device pixels.
type Point = [f64; 2];

/// Whether every value is finite.
fn finite(values: &[f64]) -> bool {
    values.iter().all(|v| v.is_finite())
}

/// The edges the line rasteriser fills for the line from `a` to `b` (device pixels), `rho`
/// times as wide as it is long, inside the clip's box `bounds` (the path fill description's
/// second part, 1.3 and 1.4): lengthened by half its width at each end where `square`; cut
/// to the box widened by half the line's width across each axis; its relative width kept for
/// the cut length; a flat line turned upright through its middle (F2) and its relative width
/// inverted; its left and right edges recomputed from its middle and half-width (F3); all
/// four clamped to the box. `Some(None)` where nothing is drawn (no box, the ends one point, a
/// relative width not above 0, or the line cut away); `None` where a value on the way is not
/// finite, or for a slanted line (neither flat nor upright to 1/64 of a pixel), which the
/// description does not cover.
fn line_edges(
    a: Point,
    b: Point,
    rho: f64,
    square: bool,
    bounds: Option<DevicePixels>,
) -> Option<Option<QtFillEdges>> {
    if !finite(&[a[0], a[1], b[0], b[1], rho]) {
        return None;
    }
    let Some(c) = bounds else {
        return Some(None);
    };
    if a == b || rho <= 0.0 {
        return Some(None);
    }
    let (mut p, mut q) = (a, b);
    if square {
        // One rounding each (the third part's section 3: 53 caps of Qt's).
        let half = rho / 2.0;
        let d = [b[0] - a[0], b[1] - a[1]];
        p = [(-half).mul_add(d[0], a[0]), (-half).mul_add(d[1], a[1])];
        q = [half.mul_add(d[0], b[0]), half.mul_add(d[1], b[1])];
    }
    let (left_bound, right_bound) = (c.left as f64, c.right as f64 + 1.0);
    let (top_bound, bottom_bound) = (c.top as f64, c.bottom as f64 + 1.0);
    let spread = [
        ((b[1] - a[1]).abs() * rho) * 0.5,
        ((b[0] - a[0]).abs() * rho) * 0.5,
    ];
    let widened = |low: f64, high: f64, by: f64| {
        let min = low - by;
        (min, min + ((high + by) - min))
    };
    let (x_min, x_max) = widened(left_bound, right_bound, spread[0]);
    let (y_min, y_max) = widened(top_bound, bottom_bound, spread[1]);
    if !finite(&[p[0], p[1], q[0], q[1], x_min, x_max, y_min, y_max]) {
        return None;
    }
    let Some((p, q)) = crate::qt_pen::rough_clip(p, q, [x_min, y_min, x_max, y_max]) else {
        return Some(None);
    };
    let length = |u: Point, v: Point| (u[0] - v[0]) * (u[0] - v[0]) + (u[1] - v[1]) * (u[1] - v[1]);
    let cut = length(p, q);
    if cut == 0.0 {
        return Some(None);
    }
    let mut rho = rho * (length(a, b) / cut).sqrt();
    let (mut p, mut q) = (p, q);
    if (64.0 * (q[1] - p[1])).trunc() == 0.0 {
        let centre = (p[0] + q[0]) * 0.5;
        let half = (q[0] - p[0]).abs() * 0.5;
        let middle = p[1];
        p = [centre, (-rho).mul_add(half, middle)];
        q = [centre, rho.mul_add(half, middle)];
        rho = 1.0 / rho;
    } else if (64.0 * (q[0] - p[0])).trunc() != 0.0 {
        return None;
    }
    if q[1] < p[1] {
        (p, q) = (q, p);
    }
    let tall = q[1] - p[1];
    let half = 0.5 * rho;
    let left = (-half).mul_add(tall, p[0]);
    let right = half.mul_add(tall, p[0]);
    if !finite(&[rho, p[1], q[1], left, right]) {
        return None;
    }
    let within = |v: f64, low: f64, high: f64| v.max(low).min(high);
    Some(Some(QtFillEdges {
        left: within(left, left_bound, right_bound),
        right: within(right, left_bound, right_bound),
        top: within(p[1], top_bound, bottom_bound),
        bottom: within(q[1], top_bound, bottom_bound),
    }))
}

/// The antialiased coverage between the fill's edges (the second part's 1.4), in 1/65536 of
/// a pixel: each column's covered width, each row's covered height, a pixel's coverage
/// ⌊⌊height × width × 255 / 65536⌋ / 65536⌋; rows past the box's last left out. Empty where the
/// fill is under 1/64 of a device pixel wide or high; `None` where an edge leaves 47 bits or
/// the coverage holds more than the pixels a coverage may.
fn antialiased(edges: QtFillEdges, bounds: DevicePixels) -> Option<QtPathCoverage> {
    const UNIT: i64 = 65536;
    let thin = |from: f64, to: f64| (64.0 * (to - from)).trunc() == 0.0;
    if thin(edges.left, edges.right) || thin(edges.top, edges.bottom) {
        return Some(QtPathCoverage::empty());
    }
    let fx = |v: f64| {
        let t = (v * 65536.0).trunc();
        (t.abs() < 1.4e14).then_some(t as i64)
    };
    let whole = |v: f64| fx(v)?.checked_div(UNIT);
    let (il, ir) = (whole(edges.left)?, whole(edges.right)?);
    let lw = il
        .checked_add(1)?
        .checked_mul(UNIT)?
        .checked_sub(fx(edges.left)?)?;
    let rw = fx(edges.right)?.checked_sub(ir.checked_mul(UNIT)?)?;
    let full = UNIT.checked_mul(255)?;
    let mut columns: Vec<(i64, i64, i64)> = Vec::new();
    if il == ir {
        let weight = if lw == UNIT {
            rw
        } else {
            rw.checked_add(lw)?.checked_sub(UNIT)?
        };
        columns.push((il, 1, weight.checked_mul(255)?));
    } else {
        let across = ir.checked_sub(il)?;
        if lw == UNIT {
            columns.push((il, across, full));
        } else {
            columns.push((il, 1, lw.checked_mul(255)?));
            if across > 1 {
                columns.push((il.checked_add(1)?, across.checked_sub(1)?, full));
            }
        }
        if rw != 0 {
            columns.push((ir, 1, rw.checked_mul(255)?));
        }
    }
    let (top, bottom) = (fx(edges.top)?, fx(edges.bottom)?);
    let (first, last) = (
        top.checked_div(UNIT)?,
        bottom.checked_div(UNIT)?.min(bounds.bottom),
    );
    let right = ir.min(bounds.right);
    let mut coverage = QtPathCoverage::zeroed(DevicePixels::new(il, first, right, last))?;
    for row in first..=last {
        let from = row.checked_mul(UNIT)?;
        let tall = from
            .checked_add(UNIT)?
            .min(bottom)
            .checked_sub(from.max(top))?;
        for &(column, count, weight) in &columns {
            let value = tall.checked_mul(weight)?.div_euclid(UNIT).div_euclid(UNIT);
            let value = u8::try_from(value).ok()?;
            for x in column..column.checked_add(count)? {
                coverage.set(x, row, value)?;
            }
        }
    }
    Some(coverage)
}

/// The device pixels between the fill's edges; `None` where the fill is under 1/64 of a
/// device pixel wide or high, or holds no pixel.
fn fill_pixels(edges: QtFillEdges) -> Option<DevicePixels> {
    let thin = |from: f64, to: f64| (64.0 * (to - from)).trunc() == 0.0;
    if thin(edges.left, edges.right) || thin(edges.top, edges.bottom) {
        return None;
    }
    let first = |from: f64| (from + 0.5).trunc() as i64;
    let last = |to: f64| {
        if to < 0.5 {
            -1
        } else {
            (to - 0.5).trunc() as i64
        }
    };
    let pixels = DevicePixels::new(
        first(edges.left),
        first(edges.top),
        last(edges.right),
        last(edges.bottom),
    );
    (!pixels.is_empty()).then_some(pixels)
}

/// The pen's outline: the rectangle's mapped corners in Qt's 26.6 fixed point, the outline on
/// the device pixels they fall in, where both of its sides are at least 2 device pixels apart
/// as the stroker rounds them; and its coverage, trunc(255 × trunc(256 × scale) / 256).
fn pen_outline(
    scale: f64,
    dx: f64,
    dy: f64,
    width: f64,
    height: f64,
    image: Option<[i64; 2]>,
) -> Option<QtPen> {
    let ends = [
        map(scale, 0.0, dx),
        map(scale, width, dx),
        map(scale, 0.0, dy),
        map(scale, height, dy),
    ];
    if ends.iter().any(|v| *v < 0.0) {
        return None;
    }
    if let Some([w, h]) = image {
        let [left, right, top, bottom] = ends;
        let (far_x, far_y) = (w as f64 + 1.0, h as f64 + 1.0);
        if left > far_x || right > far_x || top > far_y || bottom > far_y {
            return None;
        }
    }
    let fixed = |v: f64| (64.0 * v).trunc() as i64;
    let floor = |v: f64| fixed(v).checked_div_euclid(64);
    let nearest = |v: f64| fixed(v).checked_add(32)?.checked_div_euclid(64);
    let [left, right, top, bottom] = ends;
    let across = nearest(right)?.checked_sub(nearest(left)?)?;
    let down = nearest(bottom)?.checked_sub(nearest(top)?)?;
    if across < 2 || down < 2 {
        return None;
    }
    let outline = DevicePixels::new(floor(left)?, floor(top)?, floor(right)?, floor(bottom)?);
    let alpha = ((256.0 * scale).trunc() as i64).clamp(0, 256);
    let coverage = alpha.checked_mul(255)?.checked_div(256)?;
    Some(QtPen {
        outline,
        coverage: u8::try_from(coverage).ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// The description's vector table: KDE's recorded paint commands, each the system build's
    /// replay matched pixel for pixel.
    const VECTORS: &str = include_str!("../tests/vectors/qt_aliased_rect.txt");

    /// One row of [`VECTORS`].
    struct Vector {
        line: &'static str,
        tag: &'static str,
        scale: f64,
        offset: [f64; 2],
        size: [f64; 2],
        clip: Option<DevicePixels>,
        pen: bool,
        fill: Option<DevicePixels>,
        outline: Option<DevicePixels>,
        edges: QtFillEdges,
        /// The fill and the pen's outline of the build without fused multiply-add, where they
        /// differ.
        unfused: Option<(Option<DevicePixels>, Option<DevicePixels>)>,
    }

    /// The value of `field` after `key=`.
    fn value<'a>(field: &'a str, key: &str) -> Result<&'a str, String> {
        field
            .strip_prefix(key)
            .and_then(|rest| rest.strip_prefix('='))
            .ok_or_else(|| format!("no `{key}=` in `{field}`"))
    }

    /// `a..b`.
    fn range(word: &str) -> Result<(i64, i64), Box<dyn std::error::Error>> {
        let (a, b) = word.split_once("..").ok_or(format!("no range: {word}"))?;
        Ok((a.parse()?, b.parse()?))
    }

    /// The box of `cols A..B rows C..D` or `cols A..B x rows C..D` at the start of `text`.
    fn cols_rows(text: &str) -> Result<DevicePixels, Box<dyn std::error::Error>> {
        let words: Vec<&str> = text.split([' ', ',', ';']).collect();
        let at = |name: &str| -> Result<&str, String> {
            let i = words
                .iter()
                .position(|w| *w == name)
                .ok_or(format!("no `{name}` in `{text}`"))?;
            words
                .get(i + 1)
                .copied()
                .ok_or(format!("nothing after `{name}`"))
        };
        let (left, right) = range(at("cols")?)?;
        let (top, bottom) = range(at("rows")?)?;
        Ok(DevicePixels::new(left, top, right, bottom))
    }

    fn vectors() -> Result<Vec<Vector>, Box<dyn std::error::Error>> {
        let mut out = Vec::new();
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let fields: Vec<&str> = line.split('\t').collect();
            let [tag, _, s, dx, dy, w, h, clip, pen, fill, outline, rest] = fields[..] else {
                return Err(format!("not 12 fields: {line}").into());
            };
            let clip = match value(clip, "clip")? {
                "none" => None,
                rect => {
                    let n: Vec<i64> = rect.split(',').map(str::parse).collect::<Result<_, _>>()?;
                    let [x, y, w, h] = n[..] else {
                        return Err(format!("no clip rectangle: {line}").into());
                    };
                    Some(DevicePixels::new(x, y, x + w - 1, y + h - 1))
                }
            };
            let fill = fill.strip_prefix("FILL ").ok_or("no FILL")?;
            let outline = outline.strip_prefix("PEN ").ok_or("no PEN")?;
            let (edges, notes) = rest.split_once(']').ok_or("no edges")?;
            let edge = |key: &str| -> Result<f64, Box<dyn std::error::Error>> {
                let word = edges
                    .trim_start_matches('[')
                    .split(' ')
                    .find(|w| w.starts_with(key))
                    .ok_or(format!("no {key}"))?;
                Ok(word.trim_start_matches(key).parse()?)
            };
            let unfused = match notes.split_once("unfused build: fill ") {
                Some((_, after)) => {
                    let (fill, pen) = after.split_once("; pen ").ok_or("no unfused pen")?;
                    Some((Some(cols_rows(fill)?), Some(cols_rows(pen)?)))
                }
                None => None,
            };
            out.push(Vector {
                line,
                tag: tag.split(' ').next().ok_or("no tag")?,
                scale: value(s, "s")?.parse()?,
                offset: [value(dx, "dx")?.parse()?, value(dy, "dy")?.parse()?],
                size: [value(w, "w")?.parse()?, value(h, "h")?.parse()?],
                clip,
                pen: value(pen, "pen")? == "solid",
                fill: Some(cols_rows(fill)?),
                outline: match outline {
                    "no pen" => None,
                    _ => Some(cols_rows(outline)?),
                },
                edges: QtFillEdges {
                    left: edge("L'=")?,
                    right: edge("R'=")?,
                    top: edge("T'=")?,
                    bottom: edge("B'=")?,
                },
                unfused,
            });
        }
        Ok(out)
    }

    /// Every vector of the description's table, exactly: the fill's pixels, its recomputed
    /// edges to the last bit, and the pen's outline; and of the 16 that list the build without
    /// fused multiply-add, its fill and pen are not what is returned.
    #[test]
    fn every_vector_is_qts() -> TestResult {
        let vectors = vectors()?;
        let mut wrong = Vec::new();
        let mut unfused = 0;
        for v in &vectors {
            let Some(got) = qt_aliased_rect(v.scale, v.offset, v.size, v.pen, v.clip, None) else {
                wrong.push(format!("None: {}", v.line));
                continue;
            };
            let outline = got.pen.map(|pen| pen.outline);
            if got.fill != v.fill || got.fill_edges != Some(v.edges) || outline != v.outline {
                wrong.push(format!("{got:?}: {}", v.line));
            }
            if let Some(other) = v.unfused {
                unfused += 1;
                if (got.fill, outline) == other {
                    wrong.push(format!("the unfused build's: {}", v.line));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!(vectors.len(), 93, "the vectors");
        let count = |tag: &str| vectors.iter().filter(|v| v.tag == tag).count();
        let tags = [count("M49"), count("CLIP"), count("BUILD"), count("ORD")];
        assert_eq!(tags, [37, 2, 6, 48], "M49, CLIP, BUILD, ORD");
        assert_eq!(unfused, 16, "the vectors listing the unfused build");
        Ok(())
    }

    /// The pen's coverage at the calendar's scales, as the description lists it.
    #[test]
    fn the_pen_covers_as_listed() -> TestResult {
        let clip = Some(DevicePixels::new(0, 0, 99, 99));
        for (scale, coverage) in [
            (0.5, 127),
            (0.6, 152),
            (0.7, 178),
            (0.75, 191),
            (0.8, 203),
            (0.9, 229),
        ] {
            let got = qt_aliased_rect(scale, [0.0; 2], [40.0, 23.0], true, clip, None)
                .and_then(|r| r.pen)
                .ok_or(format!("no pen at {scale}"))?;
            assert_eq!(got.coverage, coverage, "at {scale}");
        }
        Ok(())
    }

    /// The description's worked example: the first names cell at 0.5, its fill's top clamped
    /// to the clip.
    #[test]
    fn the_worked_example() -> TestResult {
        let clip = Some(DevicePixels::new(0, 19, 146, 102));
        let got = qt_aliased_rect(
            0.5,
            [0.0, 18.5],
            [41.0, 23.142857142857142],
            true,
            clip,
            None,
        )
        .ok_or("None")?;
        let edges = got.fill_edges.ok_or("no edges")?;
        assert_eq!(edges.left, 2.5278623012188307e-15);
        assert_eq!(edges.right, 20.499999999999996);
        assert_eq!((edges.top, edges.bottom), (19.0, 30.07142857142857));
        assert_eq!(got.fill, Some(DevicePixels::new(0, 19, 19, 29)));
        let pen = got.pen.ok_or("no pen")?;
        assert!(pen.covers(20, 20) && pen.covers(0, 18) && !pen.covers(10, 20));
        Ok(())
    }

    /// What the description does not cover, or no data checked, is `None`; a pen it does not
    /// cover is `None` beside the fill it does.
    #[test]
    fn what_is_not_covered_is_none() -> TestResult {
        let clip = Some(DevicePixels::new(0, 0, 99, 99));
        let rect = |scale: f64, offset: [f64; 2], size: [f64; 2], pen: bool| {
            qt_aliased_rect(scale, offset, size, pen, clip, None)
        };
        let fill_alone = |got: Option<QtAliasedRect>, case: &str| -> TestResult {
            let got = got.ok_or(format!("None: {case}"))?;
            assert!(got.fill.is_some() && got.pen.is_none(), "{case}: {got:?}");
            Ok(())
        };
        fill_alone(rect(1.5, [0.0; 2], [40.0, 23.0], true), "a wide pen")?;
        assert_eq!(
            rect(1.5, [0.0; 2], [40.0, 23.0], true),
            rect(1.5, [0.0; 2], [40.0, 23.0], false),
            "a wide pen's fill"
        );
        assert!(
            rect(0.5, [0.0; 2], [-40.0, 23.0], false).is_none(),
            "a negative size"
        );
        assert!(rect(0.5, [f64::NAN, 0.0], [40.0, 23.0], false).is_none());
        fill_alone(rect(0.5, [-0.5, 0.0], [40.0, 23.0], true), "off the image")?;
        fill_alone(rect(0.5, [0.0; 2], [2.0, 23.0], true), "a thin pen")?;
        let past = rect(0.5, [1e18, 0.0], [40.0, 23.0], true).ok_or("None past 26.6")?;
        assert_eq!((past.fill, past.pen), (None, None), "past 26.6");
        assert!(qt_aliased_rect(0.5, [0.0; 2], [40.0, 23.0], false, None, None).is_none());
        let far = Some([10, 10]);
        let off = qt_aliased_rect(0.5, [0.0; 2], [40.0, 23.0], true, clip, far);
        fill_alone(off, "beyond the image's far edges")?;
        let negative = Some(DevicePixels::new(-1, 0, 99, 99));
        assert!(qt_aliased_rect(0.5, [0.0; 2], [40.0, 23.0], false, negative, None).is_none());
        let least = Some([i64::MIN, 10]);
        assert!(qt_aliased_rect(0.5, [0.0; 2], [40.0, 23.0], false, None, least).is_none());
        for width in [1e155, 1e300] {
            assert!(
                rect(0.5, [0.0; 2], [width, 23.0], false).is_none(),
                "{width} wide, its squared length past the doubles"
            );
        }
        Ok(())
    }

    /// An image and a clip both given cut the fill to where they meet; the pen beyond the
    /// image's far edges is `None`, and an image round the clip changes nothing.
    #[test]
    fn an_image_and_a_clip_cut_the_fill_together() -> TestResult {
        let clip = Some(DevicePixels::new(0, 0, 99, 99));
        let got = qt_aliased_rect(0.5, [0.0; 2], [200.0, 200.0], true, clip, Some([50, 60]))
            .ok_or("None")?;
        assert_eq!(got.fill, Some(DevicePixels::new(0, 0, 49, 59)));
        let edges = got.fill_edges.ok_or("no edges")?;
        let edges = (edges.left, edges.right, edges.top, edges.bottom);
        assert_eq!(edges, (0.0, 50.0, 0.0, 60.0));
        assert_eq!(got.pen, None, "the pen past the image");
        let cell = |image| qt_aliased_rect(0.5, [0.0, 18.5], [41.0, 23.0], true, clip, image);
        let inside = cell(Some([200, 200])).ok_or("None in the image")?;
        assert_eq!(Some(inside), cell(None));
        assert!(inside.fill.is_some() && inside.pen.is_some(), "{inside:?}");
        Ok(())
    }
}
