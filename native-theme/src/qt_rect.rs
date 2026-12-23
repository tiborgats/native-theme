//! The device pixels Qt's raster engine paints for an aliased rectangle under a scale: the
//! brush's block, the pen's one-pixel outline and the pen's coverage.
//!
//! Implemented from a behavioural description (clean room, D10) of Qt 6.12.1's raster paint
//! engine, its scanline rasterizer and its one-pixel stroker, and from that description's
//! vector table (`tests/vectors/qt_aliased_rect.txt`) alone; no code taken from Qt. The
//! description names the build it describes: KDE's Qt, compiled with fused multiply-add, which
//! takes a single-rounding `fma` at three points (F1, the point mapping; F2, the fill's top and
//! bottom; F3, the fill's left and right edges) and plain rounded operations everywhere else.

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
/// cut by the clip: its squared length overflows).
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

/// The fill's edges: the rectangle turned into a horizontal line through its middle, the line
/// cut to the clip's box widened by half the line's thickness, turned upright and its edges
/// recomputed from its middle and half-width (F2, F3), then clamped to the box; `Some(None)`
/// where the line is dropped before, `None` where a value on the way is not finite.
fn fill_edges(
    scale: f64,
    dx: f64,
    dy: f64,
    width: f64,
    height: f64,
    bounds: Option<DevicePixels>,
) -> Option<Option<QtFillEdges>> {
    let finite = |values: &[f64]| values.iter().all(|v| v.is_finite());
    let middle = 0.5 * height;
    let (ax, bx, m) = (
        map(scale, 0.0, dx),
        map(scale, width, dx),
        map(scale, middle, dy),
    );
    let mut k = height / width;
    if !finite(&[ax, bx, m, k]) {
        return None;
    }
    let Some(c) = bounds else {
        return Some(None);
    };
    if ax == bx || k <= 0.0 {
        return Some(None);
    }
    let (left_bound, right_bound) = (c.left as f64, c.right as f64 + 1.0);
    let (top_bound, bottom_bound) = (c.top as f64, c.bottom as f64 + 1.0);
    let spread = ((bx - ax).abs() * k) * 0.5;
    let ymin = top_bound - spread;
    let ymax = ymin + ((bottom_bound + spread) - ymin);
    if !finite(&[spread, ymin, ymax]) {
        return None;
    }
    let (mut a, mut b) = (ax, bx);
    if a < left_bound {
        if b <= left_bound {
            return Some(None);
        }
        a = left_bound;
    }
    if a > right_bound {
        if b >= right_bound {
            return Some(None);
        }
        a = right_bound;
    }
    if b < left_bound {
        b = left_bound;
    } else if b > right_bound {
        b = right_bound;
    }
    if m < ymin || m > ymax || a == b {
        return Some(None);
    }
    k *= (((ax - bx) * (ax - bx)) / ((a - b) * (a - b))).sqrt();
    let centre = (a + b) * 0.5;
    let half = (b - a).abs() * 0.5;
    let top = (-k).mul_add(half, m);
    let bottom = k.mul_add(half, m);
    let q = 0.5 * (1.0 / k);
    let tall = bottom - top;
    let left = (-q).mul_add(tall, centre);
    let right = q.mul_add(tall, centre);
    if !finite(&[k, top, bottom, left, right]) {
        return None;
    }
    let within = |v: f64, low: f64, high: f64| v.max(low).min(high);
    Some(Some(QtFillEdges {
        left: within(left, left_bound, right_bound),
        right: within(right, left_bound, right_bound),
        top: within(top, top_bound, bottom_bound),
        bottom: within(bottom, top_bound, bottom_bound),
    }))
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
