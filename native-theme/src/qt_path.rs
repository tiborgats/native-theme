//! The coverage Qt's raster engine lays for an antialiased path of lines and cubics: its fill
//! ([`qt_fill_path`]) and a pen wider than a device pixel, whose outline Qt fills
//! ([`qt_wide_pen_path`]).
//!
//! Implemented from a behavioural description (clean room, D10) of Qt 6.12.1's raster paint
//! engine (qtbase, LGPL-3.0): how `drawRoundedRect`, `addRoundedRect` and `drawEllipse` build
//! their paths, how a path's cubics are flattened and its points mapped to 26.6 fixed point, the
//! antialiasing rasteriser's integer cell arithmetic, and the stroker's outline of a pen with
//! SquareCap and BevelJoin; and from that description's vector table
//! (`tests/vectors/qt_path_fill.txt`) alone. The mitre join ([`QtPenJoin`]) and the clips
//! ([`qt_clip_rect`], [`qt_clip_coverage`]) follow its second part (sections 4 and 5.1) and that
//! part's vectors (`tests/vectors/qt_path_fill_2.txt`). No code taken from Qt.
//!
//! Qt's antialiasing rasteriser is, by its header, derived from FreeType's `ftgrays.c` and
//! licensed "FTL OR GPL-2.0-only". The description states its behaviour as arithmetic; neither
//! its source nor FreeType's was read here, and no code is taken from either.

use std::collections::BTreeMap;

use crate::qt_rect::DevicePixels;

/// A point in logical or device pixels.
type Point = [f64; 2];

/// The quarter circle's control constant of `drawRoundedRect`, `addRoundedRect` and
/// `drawEllipse`, as the description gives it: the literal 0.5522847498 (part 2, 9.3), not
/// 4(√2 − 1)/3.
const QUARTER: f64 = 0.5522847498;

/// The magnitude of a coordinate from which `QPainterPath` ignores a point (part 2, 9.2).
const IGNORED_FROM: f64 = 1e128;

/// How far the radii along one side of [`QtPath::rounded_box`] may reach past it, of the
/// distance of the side's far edge from 0 (at least of one pixel): a billionth, far above the
/// rounding of a side computed from its edges.
const SIDE_TOLERANCE: f64 = 1e-9;

/// How many times the flattening may halve a cubic.
const FLATTEN_LEVELS: u32 = 9;

/// A sub-pixel unit of the rasteriser: 1/256 of a device pixel.
const ONE: i64 = 256;

/// How far, in device pixels, a path may reach beyond the clip before Qt cuts it to the clip
/// as a polygon (not described here).
const CLIP_MARGIN: f64 = 1024.0;

/// The largest magnitude of a 26.6 coordinate this module converts: 2^40, its own bound (Qt
/// sees values within about 2^29, the second part's 9.2).
const FIXED_LIMIT: f64 = 1_099_511_627_776.0;

/// The most pixels a coverage holds: 2^28, this module's own bound on its memory.
const MAX_PIXELS: usize = 1 << 28;

/// How a path's crossings decide which pixels are inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum QtFillRule {
    /// Inside where a ray crosses the path an odd number of times: `Qt::OddEvenFill`, the
    /// default of `QPainterPath` and the rule of `drawRoundedRect` and `drawEllipse`.
    OddEven,
    /// Inside where the path winds round the point a number of times other than 0:
    /// `Qt::WindingFill`, the rule Qt fills a wide pen's outline with.
    Winding,
}

/// One element of a [`QtPath`], in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum QtPathElement {
    /// Starts a subpath at the point.
    MoveTo([f64; 2]),
    /// A straight line from the current point to the point.
    LineTo([f64; 2]),
    /// A cubic from the current point with the two control points, to the end point.
    CubicTo([f64; 2], [f64; 2], [f64; 2]),
}

/// Where a rounded box's path ([`QtPath::rounded_box`]) starts and which way it runs. The two
/// clockwise orders fill alike, the anticlockwise one does not (the rasteriser's crossings are
/// rounded down along the other direction); wide pens are the same in every order. The thin
/// pen lays a pass for every pixel each segment touches, so a pixel two segments touch gets two
/// passes in the path's order, and the order changes its colour (part 2, 3.1: 25 pixels of G7
/// and G9).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum QtBoxPath {
    /// `drawRoundedRect`'s order (the description's 3.1): from the top side's left end,
    /// clockwise on the screen: the top side, the top-right corner, the right side, the
    /// bottom-right corner, the bottom side, the bottom-left corner, the left side and the
    /// top-left corner, a side of no length kept (the thin drawer draws nothing for it). The
    /// order of Breeze's frames, its list hover box among them (G7, G9: their pixels show it;
    /// vector EO, G9 k310 at scale 0.6, pixel (4, 45)).
    #[default]
    TopClockwise,
    /// `addRoundedRect`'s order (the description's 3.2): from the left side's top end,
    /// clockwise on the screen: the top-left corner, the top side, the top-right corner, the
    /// right side, the bottom-right corner, the bottom side, the bottom-left corner and the
    /// left side, a side of no length left out. The order the probes' recorder logged
    /// `drawRoundedRect`'s frames in (part 2, 3.1), not the order Qt draws them in.
    LeftClockwise,
    /// From the top side's left end, anticlockwise on the screen: the top-left corner, the
    /// left side, the bottom-left corner, the bottom side, the bottom-right corner, the right
    /// side, the top-right corner and the top side. The path probe G1 recorded for Breeze's
    /// current tab.
    TopAnticlockwise,
}

/// A path of lines and cubics in logical pixels, as a `QPainterPath` holds it: the shapes
/// Qt builds for `drawRoundedRect` ([`QtPath::rounded_rect`]), `addRoundedRect`
/// ([`QtPath::added_rounded_rect`]) and `drawEllipse` ([`QtPath::ellipse`]), a box with a
/// radius per corner ([`QtPath::rounded_box`]), or elements of the caller's.
///
/// The caller's elements are taken as `QPainterPath` takes them (part 2, 9.2; the path fill
/// description's third part, section 7): a call with a coordinate that is not finite or of
/// 10^128 or more in magnitude does nothing; the first call that adds anything to an empty
/// path starts it with a move to (0, 0); and each call drops or rewrites elements as its Qt
/// namesake does (two points fuzzily equal when each coordinate is within 10^-12 of the other
/// relative, or absolute where one of the two is 0). Nothing after the path drops elements: the
/// fill, the wide pen and the thin pen draw what it holds. The shapes built for
/// `drawRoundedRect`, `addRoundedRect` and `drawEllipse` hold every side and corner, one of no
/// length included.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QtPath {
    elements: Vec<QtPathElement>,
    /// Whether the last subpath was closed ([`QtPath::close_subpath`], [`QtPath::add_rect`]):
    /// the next line or kept cubic then starts a subpath at the current point.
    closed: bool,
}

impl QtPath {
    /// An empty path.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            elements: Vec::new(),
            closed: false,
        }
    }

    /// Starts a subpath at `point`, as `QPainterPath::moveTo`: where the last element is a
    /// move, its point becomes `point` and nothing is added.
    pub fn move_to(&mut self, point: [f64; 2]) {
        if !usable(&[point]) {
            return;
        }
        self.closed = false;
        match self.elements.last_mut() {
            Some(QtPathElement::MoveTo(at)) => *at = point,
            _ => self.elements.push(QtPathElement::MoveTo(point)),
        }
    }

    /// A straight line from the current point to `point`, as `QPainterPath::lineTo`: after a
    /// closed subpath a move to the current point comes first; then nothing more where `point`
    /// is fuzzily the current point.
    pub fn line_to(&mut self, point: [f64; 2]) {
        if !usable(&[point]) {
            return;
        }
        self.reopen();
        if self.current().is_some_and(|at| point_eq(at, point)) {
            return;
        }
        self.elements.push(QtPathElement::LineTo(point));
    }

    /// A cubic from the current point with the control points `c1` and `c2`, to `end`, as
    /// `QPainterPath::cubicTo`: nothing at all where the current point, `c1`, `c2` and `end` are
    /// each fuzzily the one before (a chain, so `end` may lie further from the start than one
    /// tolerance); else after a closed subpath a move to the current point comes first.
    pub fn cubic_to(&mut self, c1: [f64; 2], c2: [f64; 2], end: [f64; 2]) {
        if !usable(&[c1, c2, end]) {
            return;
        }
        self.start_if_empty();
        let chain = |at: Point| point_eq(at, c1) && point_eq(c1, c2) && point_eq(c2, end);
        if self.current().is_some_and(chain) {
            return;
        }
        self.reopen();
        self.elements.push(QtPathElement::CubicTo(c1, c2, end));
    }

    /// A quadratic from the current point `P` with the control point `control`, to `end`, as
    /// `QPainterPath::quadTo`: nothing where `P`, `control` and `end` are each fuzzily the one
    /// before; else [`QtPath::cubic_to`] with the controls ((P + 2·control) / 3,
    /// (end + 2·control) / 3), per coordinate.
    pub fn quad_to(&mut self, control: [f64; 2], end: [f64; 2]) {
        if !usable(&[control, end]) {
            return;
        }
        self.start_if_empty();
        let Some(at) = self.current() else {
            return;
        };
        if point_eq(at, control) && point_eq(control, end) {
            return;
        }
        let third = |a: Point| {
            [
                2.0f64.mul_add(control[0], a[0]) / 3.0,
                2.0f64.mul_add(control[1], a[1]) / 3.0,
            ]
        };
        self.cubic_to(third(at), third(end), end);
    }

    /// Closes the current subpath, as `QPainterPath::closeSubpath`: nothing on a path with no
    /// element or only a move; else the subpath is marked closed and its end, where it is not
    /// its start, becomes its start where the two are fuzzily equal, or gets a line back to it.
    pub fn close_subpath(&mut self) {
        let Some(start) = self
            .elements
            .iter()
            .rev()
            .find_map(|element| match *element {
                QtPathElement::MoveTo(p) => Some(p),
                _ => None,
            })
        else {
            return;
        };
        if self.elements.len() < 2 {
            return;
        }
        self.closed = true;
        let Some(end) = self.current() else {
            return;
        };
        if end == start {
            return;
        }
        if !point_eq(end, start) {
            self.elements.push(QtPathElement::LineTo(start));
        } else if let Some(
            QtPathElement::MoveTo(p) | QtPathElement::LineTo(p) | QtPathElement::CubicTo(_, _, p),
        ) = self.elements.last_mut()
        {
            *p = start;
        }
    }

    /// The rectangle `rect` (`[x, y, w, h]`) as `QPainterPath::addRect` adds it: nothing where
    /// the width and the height are both 0, or a value is one `QPainterPath` ignores; else a
    /// move to (x, y) ([`QtPath::move_to`]'s rule) and four lines, to (x + w, y),
    /// (x + w, y + h), (x, y + h) and (x, y), kept whatever their length, and kept where a far
    /// edge reaches 10^128 (Qt tests x, y, w and h alone: `addRect` of (9.9e127, 0, 9.9e127, 1)
    /// holds all four lines), the subpath closed.
    pub fn add_rect(&mut self, rect: [f64; 4]) {
        let [x, y, w, h] = rect;
        if !usable(&[[x, y], [w, h]]) || (w == 0.0 && h == 0.0) {
            return;
        }
        self.move_to([x, y]);
        for point in [[x + w, y], [x + w, y + h], [x, y + h], [x, y]] {
            self.elements.push(QtPathElement::LineTo(point));
        }
        self.closed = true;
    }

    /// A line to `point` kept whatever its length, as `addRect`, `addPolygon`, `drawLine` and
    /// `drawRoundedRect`'s path hold their sides; ignored where `point` is ([`QtPath`]).
    pub(crate) fn push_line(&mut self, point: Point) {
        if usable(&[point]) {
            self.start_if_empty();
            self.elements.push(QtPathElement::LineTo(point));
        }
    }

    /// A cubic kept whatever its size, as `drawRoundedRect`'s and `drawEllipse`'s paths hold
    /// their corners; ignored where one of its points is ([`QtPath`]).
    fn push_cubic(&mut self, c1: Point, c2: Point, end: Point) {
        if usable(&[c1, c2, end]) {
            self.start_if_empty();
            self.elements.push(QtPathElement::CubicTo(c1, c2, end));
        }
    }

    /// A move to (0, 0) where the path is empty, and a move to the current point after a
    /// closed subpath.
    fn reopen(&mut self) {
        self.start_if_empty();
        if self.closed {
            self.closed = false;
            if let Some(at) = self.current() {
                self.elements.push(QtPathElement::MoveTo(at));
            }
        }
    }

    /// A move to (0, 0) where the path is empty.
    fn start_if_empty(&mut self) {
        if self.elements.is_empty() {
            self.elements.push(QtPathElement::MoveTo([0.0, 0.0]));
        }
    }
    /// The elements, in order.
    #[must_use]
    pub fn elements(&self) -> &[QtPathElement] {
        &self.elements
    }

    /// The path of `QPainter::drawRoundedRect(QRectF(x, y, w, h), rx, ry)` with the radii in
    /// absolute size, `rect` `[x, y, w, h]` and `radius` `[rx, ry]`: each radius cut to half
    /// its side, one subpath clockwise on the screen from the top side's left end, a cubic per
    /// corner, its last point its first, filled odd-even. A part's corners are cut the same way
    /// ([`crate::CornerRadius`]).
    ///
    /// `None` where a value is not finite, the width or height is not above 0, a radius is not
    /// above 0 (Qt then draws a rectangle by another route, not described), or an edge is one
    /// `QPainterPath` ignores ([`QtPath`]).
    #[must_use]
    pub fn rounded_rect(rect: [f64; 4], radius: [f64; 2]) -> Option<Self> {
        let [x, y, w, h] = rect;
        let [rx, ry] = radius;
        if !finite(&rect) || !finite(&radius) || w <= 0.0 || h <= 0.0 || rx <= 0.0 || ry <= 0.0 {
            return None;
        }
        if !usable(&[[x, y], [x + w, y + h]]) {
            return None;
        }
        let corner = [rx.min(w / 2.0), ry.min(h / 2.0)];
        Some(corner_path(rect, [corner; 4], QtBoxPath::TopClockwise))
    }

    /// The box `rect` (`[x, y, w, h]`) with an elliptical radius `[across, down]` per corner
    /// (`radii`: top-left, top-right, bottom-right, bottom-left; a corner with a radius of 0
    /// square), its corners built as [`QtPath::rounded_rect`] builds them (`drawRoundedRect`'s
    /// quarter ellipses, the description's 3.1), one subpath run as `order`, its last point its
    /// first. Qt has no radius per corner; a box Breeze draws with `drawRoundedRect` is this
    /// box with each radius cut to half its side, as `drawRoundedRect` cuts it (probe H4 (a)'s
    /// scroll bar thumb: 6.999 wide, its corners 3.4995 across and 4 down), in
    /// [`QtBoxPath::TopClockwise`]. One path serves the fill ([`qt_fill_path`]), the wide pen
    /// ([`qt_wide_pen_path`]) and the thin pen ([`crate::qt_thin_pen_path`]).
    ///
    /// A corner with a radius of 0 on either axis is square on both. `None` where a value is
    /// not finite or negative, an edge of the box is one `QPainterPath` ignores ([`QtPath`]),
    /// or the two radii along one side (a square corner's 0) are longer together than that side
    /// by more than a billionth of the distance of its far edge from 0 (and of a pixel). Two
    /// radii longer than their side within that are cut as `drawRoundedRect` cuts its radius:
    /// both to half the side where both are longer than half of it, else the longer to what
    /// the shorter leaves; so a box whose radii meet, built from its edges' coordinates (a pill
    /// from 0.5005 to 9.4995 with radii of 4.4995), is [`QtPath::rounded_rect`]'s.
    #[must_use]
    pub fn rounded_box(rect: [f64; 4], radii: [[f64; 2]; 4], order: QtBoxPath) -> Option<Self> {
        let [x, y, w, h] = rect;
        if !finite(&rect) || !radii.iter().all(|r| finite(r)) || w < 0.0 || h < 0.0 {
            return None;
        }
        if !usable(&[[x, y], [x + w, y + h]]) || radii.iter().flatten().any(|r| *r < 0.0) {
            return None;
        }
        let square = |r: [f64; 2]| {
            if r[0] > 0.0 && r[1] > 0.0 {
                r
            } else {
                [0.0; 2]
            }
        };
        let [
            mut top_left,
            mut top_right,
            mut bottom_right,
            mut bottom_left,
        ] = radii.map(square);
        let fit = |a: &mut f64, b: &mut f64, near: f64, side: f64| {
            let over = *a + *b - side;
            if over > SIDE_TOLERANCE * (near + side).abs().max(1.0) {
                return false;
            }
            if over > 0.0 {
                let half = side / 2.0;
                if *a > half && *b > half {
                    (*a, *b) = (half, half);
                } else if *a > *b {
                    *a = side - *b;
                } else {
                    *b = side - *a;
                }
            }
            true
        };
        let fits_top = fit(&mut top_left[0], &mut top_right[0], x, w);
        let fits_bottom = fit(&mut bottom_left[0], &mut bottom_right[0], x, w);
        let fits_left = fit(&mut top_left[1], &mut bottom_left[1], y, h);
        let fits_right = fit(&mut top_right[1], &mut bottom_right[1], y, h);
        if !(fits_top && fits_bottom && fits_left && fits_right) {
            return None;
        }
        // A radius the fitting cut to 0 on one axis makes its corner square on both.
        let corners = [top_left, top_right, bottom_right, bottom_left].map(square);
        Some(corner_path(rect, corners, order))
    }

    /// The path `QPainterPath::addRoundedRect(QRectF(x, y, w, h), rx, ry)` adds with the radii
    /// in absolute size, `rect` `[x, y, w, h]` and `radius` `[rx, ry]`: the rectangle
    /// normalised, the radii taken through percentages of the half sides, one subpath
    /// clockwise on the screen from the left side's top end, a cubic per corner, closed
    /// ([`QtPath::close_subpath`]); empty for a rectangle of no width and no height. Each
    /// corner's start and end are its ellipse box's centre plus or minus half the box (the
    /// description's 3.2), and each control point's coordinate inside the box is the centre
    /// plus half the box times the arc constant in one rounding, the other the box's edge: the
    /// elements Qt holds, to the bit (`qt_added_rounded_rect.txt`). Breeze's frames
    /// are `drawRoundedRect` calls ([`QtPath::rounded_rect`], [`QtPath::rounded_box`] in
    /// [`QtBoxPath::TopClockwise`]); this path is for a shape a toolkit adds with
    /// `addRoundedRect` and draws with `drawPath`. [`QtPath::rounded_box`] in
    /// [`QtBoxPath::LeftClockwise`] runs the same order through `drawRoundedRect`'s arithmetic,
    /// so their points can differ in the last bits.
    ///
    /// `None` where a value is not finite, where a radius comes to 0 or less (Qt then adds a
    /// plain rectangle, whose elements are not described), or where an edge is one
    /// `QPainterPath` ignores ([`QtPath`]; Qt's `addRoundedRect` itself was not described for
    /// it).
    #[must_use]
    pub fn added_rounded_rect(rect: [f64; 4], radius: [f64; 2]) -> Option<Self> {
        if !finite(&rect) || !finite(&radius) {
            return None;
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
        if !usable(&[[x, y], [x + w, y + h]]) {
            return None;
        }
        let mut path = Self::new();
        if w == 0.0 && h == 0.0 {
            return Some(path);
        }
        let percent = |r: f64, half: f64| {
            if half == 0.0 {
                0.0
            } else {
                100.0 * r.min(half) / half
            }
        };
        let (px, py) = (percent(radius[0], w / 2.0), percent(radius[1], h / 2.0));
        if px <= 0.0 || py <= 0.0 {
            return None;
        }
        let (rw, rh) = (w * px / 100.0, h * py / 100.0);
        let (w2, h2) = (rw / 2.0, rh / 2.0);
        let (far_x, far_y) = (x + w - rw, y + h - rh);
        // A corner's box of rw by rh from (bx, by): its centre, and a control coordinate
        // `centre + half·K` rounded once.
        let centre = |bx: f64, by: f64| (bx + w2, by + h2);
        let control = |half: f64, centre: f64| half.mul_add(QUARTER, centre);
        let (cx, cy) = centre(x, y);
        path.move_to([cx - w2, cy]);
        path.push_cubic([x, control(-h2, cy)], [control(-w2, cx), y], [cx, cy - h2]);
        let (cx, cy) = centre(far_x, y);
        path.line_unless_there([cx, cy - h2]);
        path.push_cubic(
            [control(w2, cx), y],
            [far_x + rw, control(-h2, cy)],
            [cx + w2, cy],
        );
        let (cx, cy) = centre(far_x, far_y);
        path.line_unless_there([cx + w2, cy]);
        path.push_cubic(
            [far_x + rw, control(h2, cy)],
            [control(w2, cx), far_y + rh],
            [cx, cy + h2],
        );
        let (cx, cy) = centre(x, far_y);
        path.line_unless_there([cx, cy + h2]);
        path.push_cubic(
            [control(-w2, cx), far_y + rh],
            [x, control(h2, cy)],
            [cx - w2, cy],
        );
        path.close_subpath();
        Some(path)
    }

    /// The path of `QPainter::drawEllipse(QRectF(x, y, w, h))`, `rect` `[x, y, w, h]`: one
    /// subpath of four cubics clockwise on the screen from the right side's middle, filled
    /// odd-even.
    ///
    /// `None` where a value is not finite, the width or height is not above 0, or an edge is one
    /// `QPainterPath` ignores ([`QtPath`]).
    #[must_use]
    pub fn ellipse(rect: [f64; 4]) -> Option<Self> {
        let [x, y, w, h] = rect;
        if !finite(&rect) || w <= 0.0 || h <= 0.0 || !usable(&[[x, y], [x + w, y + h]]) {
            return None;
        }
        let (w2, h2) = (w / 2.0, h / 2.0);
        let (w2k, h2k) = (w2 * QUARTER, h2 * QUARTER);
        let mut path = Self::new();
        path.move_to([x + w, y + h2]);
        path.push_cubic(
            [x + w, y + h2 + h2k],
            [x + w2 + w2k, y + h],
            [x + w2, y + h],
        );
        path.push_cubic([x + w2 - w2k, y + h], [x, y + h2 + h2k], [x, y + h2]);
        path.push_cubic([x, y + h2 - h2k], [x + w2 - w2k, y], [x + w2, y]);
        path.push_cubic([x + w2 + w2k, y], [x + w, y + h2 - h2k], [x + w, y + h2]);
        Some(path)
    }

    /// A line to `point`, left out where it is the current point.
    fn line_unless_there(&mut self, point: Point) {
        if self.current().is_some_and(|at| !point_eq(at, point)) {
            self.push_line(point);
        }
    }

    /// The last element's end point.
    fn current(&self) -> Option<Point> {
        self.elements.last().map(|element| match *element {
            QtPathElement::MoveTo(p)
            | QtPathElement::LineTo(p)
            | QtPathElement::CubicTo(_, _, p) => p,
        })
    }
}

/// One corner of a box as `drawRoundedRect` builds it, run clockwise on the screen: its
/// start, its two control points and its end; `round` where it has a cubic.
#[derive(Clone, Copy)]
struct Corner {
    start: Point,
    c1: Point,
    c2: Point,
    end: Point,
    round: bool,
}

impl Corner {
    /// The same corner run anticlockwise.
    fn reversed(self) -> Self {
        Self {
            start: self.end,
            c1: self.c2,
            c2: self.c1,
            end: self.start,
            round: self.round,
        }
    }

    /// Its cubic added to `path`, where it is round.
    fn add_to(self, path: &mut QtPath) {
        if self.round {
            path.push_cubic(self.c1, self.c2, self.end);
        }
    }
}

/// The path of `drawRoundedRect`'s construction with an elliptical radius `[rx, ry]` per
/// corner (top-left, top-right, bottom-right, bottom-left), a corner with a radius of 0 left
/// without a cubic, run as `order`.
fn corner_path(rect: [f64; 4], corners: [[f64; 2]; 4], order: QtBoxPath) -> QtPath {
    let [x1, y1, w, h] = rect;
    let (x2, y2) = (x1 + w, y1 + h);
    let [top_left, top_right, bottom_right, bottom_left] = corners;
    let offset = |r: f64| (1.0 - QUARTER) * r;
    let round = |[rx, ry]: [f64; 2]| rx > 0.0 && ry > 0.0;
    let [rx, ry] = top_right;
    let tr = Corner {
        start: [x2 - rx, y1],
        c1: [x2 - offset(rx), y1],
        c2: [x2, y1 + offset(ry)],
        end: [x2, y1 + ry],
        round: round(top_right),
    };
    let [rx, ry] = bottom_right;
    let br = Corner {
        start: [x2, y2 - ry],
        c1: [x2, y2 - offset(ry)],
        c2: [x2 - offset(rx), y2],
        end: [x2 - rx, y2],
        round: round(bottom_right),
    };
    let [rx, ry] = bottom_left;
    let bl = Corner {
        start: [x1 + rx, y2],
        c1: [x1 + offset(rx), y2],
        c2: [x1, y2 - offset(ry)],
        end: [x1, y2 - ry],
        round: round(bottom_left),
    };
    let [rx, ry] = top_left;
    let tl = Corner {
        start: [x1, y1 + ry],
        c1: [x1, y1 + offset(ry)],
        c2: [x1 + offset(rx), y1],
        end: [x1 + rx, y1],
        round: round(top_left),
    };
    let mut path = QtPath::new();
    match order {
        QtBoxPath::TopClockwise => {
            path.move_to(tl.end);
            for corner in [tr, br, bl, tl] {
                path.push_line(corner.start);
                corner.add_to(&mut path);
            }
        }
        QtBoxPath::LeftClockwise => {
            path.move_to(tl.start);
            for corner in [tl, tr, br, bl] {
                path.line_unless_there(corner.start);
                corner.add_to(&mut path);
            }
            path.close_subpath();
        }
        QtBoxPath::TopAnticlockwise => {
            path.move_to(tl.end);
            tl.reversed().add_to(&mut path);
            for corner in [bl, br, tr] {
                let corner = corner.reversed();
                path.push_line(corner.start);
                corner.add_to(&mut path);
            }
            path.push_line(tl.end);
        }
    }
    path
}

/// Whether `QPainterPath` takes the points: every coordinate finite and below 10^128 in
/// magnitude (part 2, 9.2).
fn usable(points: &[Point]) -> bool {
    points.iter().flatten().all(|v| v.abs() < IGNORED_FROM)
}

/// The coverage of a fill, a wide pen, a rectangle's brush or a wide line ([`qt_fill_path`],
/// [`qt_wide_pen_path`], [`crate::qt_fill_rect`], [`crate::qt_wide_line`]), of 255, per device
/// pixel.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct QtPathCoverage {
    /// The device pixels the coverage is held for, inside the clip; nothing is laid outside
    /// them. Empty where nothing is laid.
    pub pixels: DevicePixels,
    /// Row by row, each row left to right.
    values: Vec<u8>,
}

impl QtPathCoverage {
    /// The coverage, of 255, at the pixel at column `x`, row `y`; `None` outside
    /// [`QtPathCoverage::pixels`], where nothing is laid.
    #[must_use]
    pub fn at(&self, x: i64, y: i64) -> Option<u8> {
        self.value(x, y).copied()
    }

    /// The pass at the pixel at column `x`, row `y`, as a list of one; empty where nothing is
    /// laid.
    pub(crate) fn passes_at(&self, x: i64, y: i64) -> &[u8] {
        self.value(x, y).map_or(&[], std::slice::from_ref)
    }

    fn value(&self, x: i64, y: i64) -> Option<&u8> {
        let p = self.pixels;
        if !p.contains(x, y) {
            return None;
        }
        let width = p.right.checked_sub(p.left)?.checked_add(1)?;
        let index = y
            .checked_sub(p.top)?
            .checked_mul(width)?
            .checked_add(x.checked_sub(p.left)?)?;
        self.values.get(usize::try_from(index).ok()?)
    }

    /// The box of the pixels laid above 0, `pixels` cut to them: the bounding box Qt takes for
    /// a clip of this coverage (the second part's 4.3) where it stays spans; empty where none
    /// is. A clip path the narrower clip before it leaves a rectangle is that rectangle
    /// ([`crate::QtClip`]).
    #[must_use]
    pub fn covered(&self) -> DevicePixels {
        let p = self.pixels;
        let mut found: Option<DevicePixels> = None;
        for y in p.top..=p.bottom {
            for x in p.left..=p.right {
                if self.at(x, y).is_some_and(|v| v > 0) {
                    found = Some(found.map_or(DevicePixels::new(x, y, x, y), |b| {
                        DevicePixels::new(b.left.min(x), b.top, b.right.max(x), y)
                    }));
                }
            }
        }
        found.unwrap_or(DevicePixels::new(0, 0, -1, -1))
    }

    /// No pixel laid.
    pub(crate) fn empty() -> Self {
        Self {
            pixels: DevicePixels::new(0, 0, -1, -1),
            values: Vec::new(),
        }
    }

    /// Every pixel of `pixels` laid at 0; `None` past [`MAX_PIXELS`] or the memory.
    pub(crate) fn zeroed(pixels: DevicePixels) -> Option<Self> {
        if pixels.is_empty() {
            return Some(Self::empty());
        }
        let width = pixels.right.checked_sub(pixels.left)?.checked_add(1)?;
        let height = pixels.bottom.checked_sub(pixels.top)?.checked_add(1)?;
        let size = usize::try_from(width.checked_mul(height)?).ok()?;
        if size > MAX_PIXELS {
            return None;
        }
        let mut values = Vec::new();
        values.try_reserve_exact(size).ok()?;
        values.resize(size, 0);
        Some(Self { pixels, values })
    }

    /// The pixel at column `x`, row `y` laid at `coverage`; `None` outside
    /// [`QtPathCoverage::pixels`].
    pub(crate) fn set(&mut self, x: i64, y: i64, coverage: u8) -> Option<()> {
        let p = self.pixels;
        if !p.contains(x, y) {
            return None;
        }
        let width = p.right.checked_sub(p.left)?.checked_add(1)?;
        let index = y
            .checked_sub(p.top)?
            .checked_mul(width)?
            .checked_add(x.checked_sub(p.left)?)?;
        *self.values.get_mut(usize::try_from(index).ok()?)? = coverage;
        Some(())
    }
}

/// The coverage Qt 6.12.1's raster engine lays for the antialiased fill of `path` under
/// `QTransform(scale, 0, 0, scale, offset[0], offset[1])`, by `rule`, cut to the device pixels
/// `clip`: each cubic flattened at 0.25 / `scale`, each point mapped and rounded to 26.6 fixed
/// point, each subpath closed, and the polygon's coverage per pixel from the rasteriser's
/// integer cells, its crossings floored to 1/256 of a pixel. The colour is the caller's: one
/// pass at this coverage, before a pen's.
///
/// This is Qt's route for `drawPath`, `drawRoundedRect` (radii above 0) and `drawEllipse`;
/// not for `drawRect` and `fillRect`, whose brush takes another route ([`crate::qt_fill_rect`]). A
/// [`QtPath::rounded_box`] with every radius 0 is a rectangle `drawPath` fills this way, which
/// `drawRect` does not.
///
/// `clip` is Qt's clip on the device (the device's pixels, or a painter clip rectangle cut to
/// them), not a region of interest: Qt cuts a path reaching more than 1024 pixels beyond it, and
/// the coverage is held for every pixel the path covers inside it.
///
/// `None` where the description this follows stops: a value that is not finite, a scale not
/// above 0, a path whose first element is not a move, a path reaching more than 1024 device
/// pixels beyond the clip (Qt then cuts it to the clip first, not described); and where this
/// module's own bounds stop: a 26.6 coordinate beyond 2^40, arithmetic past 64 bits, and a
/// coverage of more than 2^28 pixels or too large to hold in memory.
#[must_use]
pub fn qt_fill_path(
    path: &QtPath,
    rule: QtFillRule,
    scale: f64,
    offset: [f64; 2],
    clip: DevicePixels,
) -> Option<QtPathCoverage> {
    fill(path.elements(), rule, scale, offset, clip)
}

/// The join of a wide pen's segments, `Qt::PenJoinStyle` ([`qt_wide_pen_path`]); the thin
/// drawer has none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum QtPenJoin {
    /// `Qt::BevelJoin`, `QPen`'s default.
    #[default]
    Bevel,
    /// `Qt::MiterJoin` with the pen's mitre limit (`QPen`'s default 2): the offset sides drawn
    /// on to where they meet, cut square where that lies more than the pen's width times the
    /// limit from the side's end (the path fill description's second part, 5.1).
    Miter(f64),
}

/// The coverage Qt 6.12.1's raster engine lays for an antialiased solid pen `width` logical
/// pixels wide, not cosmetic, with its default SquareCap and the join `join`, along `path`
/// under `QTransform(scale, 0, 0, scale, offset[0], offset[1])`, cut to the device pixels
/// `clip`, where `width × scale` is above 1: the stroker's outline of the path (each side
/// offset by half the width, cubics offset as cubics, the joins between segments and at a
/// closed subpath's start, square caps at an open subpath's ends), filled as [`qt_fill_path`]
/// fills a path, by [`QtFillRule::Winding`]. The colour is the caller's: one pass at this
/// coverage, after the brush's. `drawPolyline` of three points or more is an open subpath of
/// lines; `drawPolygon` the same closed by a line back to its first point.
///
/// A subpath is closed where its last point is its first; Qt's "explicitly open" and
/// "implicitly closed" hints, which `drawPath`, `drawRoundedRect` and `drawEllipse` do not set,
/// are not taken.
///
/// A path Qt marks lines only (the description's third part, 4.1: its elements a move and a
/// line in turn, at most one move after the last line) Qt draws as `drawLine` and `drawLines`
/// draw them, not by the outline: each line is [`crate::qt_wide_line`]'s with square ends (a
/// line of mapped ends fuzzily one point a square as wide as the pen), so a line neither flat
/// nor upright is `None`. Lines that lay coverage on a common pixel are `None` too: Qt lays each
/// line's pass apart, one coverage per pixel does not hold two. Two lines in one subpath, a
/// closed subpath, a curve or `addRect`'s rectangle fail the test and take the outline. Qt's
/// drawings of 60 such paths (one or two lines and a trailing move, pens of 1 to 3 at scales 1
/// to 3) and of section U of the third part's vectors are each pixel exact. Qt's `drawPolyline`
/// of two points is the outline's (it is never marked), which this function does not give for
/// that path.
///
/// The offsetting of a curve (the description's third part, section 1, in place of the first
/// part's 6.5): its splitting where an offset piece strays, its restarts at a looser tolerance
/// where the pieces grow too many, a small piece that turns back on itself replaced by two
/// cubics round a half circle, and its tolerance below 0.25 (pens wider than 4). Checked on Qt's
/// drawings of section S (ellipses 16 by 4 and 16 by 2 with a pen of 2, circles with pens of 6
/// to 12, a rounded rectangle with pens of 6 and 10) and the third part's section T (68 pens
/// along corners of radius 10^-14 to 0.5, capsules whose ends are half circles, open cubics
/// under pens of 16 to 40 and corners outside the image, CP case 170 among them): every pixel
/// exact. The mitre join is checked on Qt's drawings of section MJ of the second part's vectors
/// (chevrons, open polylines and closed polygons, pens of 1.001 to 3 at scales 1 to 3, mitres
/// within and beyond the limit: every pixel near a vertex exact).
///
/// `None` where `width × scale` is 1 or less (Qt's thin line drawer lays such a pen,
/// [`crate::qt_thin_pen_path`]; [`crate::qt_pen_path`] takes either), a width not above 0, an
/// offset that is not finite (on every route), a mitre limit that is not finite, a lines-only
/// path one of whose lines [`crate::qt_wide_line`] does not cover, and every case where
/// [`qt_fill_path`] is `None`.
#[must_use]
pub fn qt_wide_pen_path(
    path: &QtPath,
    scale: f64,
    offset: [f64; 2],
    width: f64,
    join: QtPenJoin,
    clip: DevicePixels,
) -> Option<QtPathCoverage> {
    if !width.is_finite() || !scale.is_finite() || width <= 0.0 || width * scale <= 1.0 {
        return None;
    }
    if !finite(&offset) {
        return None;
    }
    if let QtPenJoin::Miter(limit) = join
        && !(width * limit).is_finite()
    {
        return None;
    }
    if let Some(lines) = lines_only(path.elements()) {
        return wide_lines(&lines, scale, offset, width, clip);
    }
    let outline = outline(path.elements(), width, join)?;
    fill(&outline, QtFillRule::Winding, scale, offset, clip)
}

/// The lines of a path Qt marks lines only (the path fill description's third part, 4.1): every
/// element at an even place a move and every one at an odd place a line, so subpaths of one
/// line each and at most one move after them; `None` for any other path.
fn lines_only(elements: &[QtPathElement]) -> Option<Vec<(Point, Point)>> {
    let mut lines = Vec::new();
    for pair in elements.chunks(2) {
        match *pair {
            [QtPathElement::MoveTo(from), QtPathElement::LineTo(to)] => lines.push((from, to)),
            [QtPathElement::MoveTo(_)] => {}
            _ => return None,
        }
    }
    Some(lines)
}

/// The wide pen along lines each a subpath of its own: [`crate::qt_wide_line`] of each, with
/// `QPen`'s square ends, laid together; `None` where one is, or where two lay coverage on one
/// pixel (Qt lays each line's pass apart there).
fn wide_lines(
    lines: &[(Point, Point)],
    scale: f64,
    offset: [f64; 2],
    width: f64,
    clip: DevicePixels,
) -> Option<QtPathCoverage> {
    let square = crate::QtPenCap::Square;
    let mut laid = Vec::new();
    for &(from, to) in lines {
        laid.push(crate::qt_wide_line(
            from, to, scale, offset, width, square, clip,
        )?);
    }
    if let [one] = laid.as_slice() {
        return Some(one.clone());
    }
    let mut boxed: Option<DevicePixels> = None;
    for coverage in laid.iter().filter(|c| !c.pixels.is_empty()) {
        let p = coverage.pixels;
        boxed = Some(boxed.map_or(p, |b| {
            DevicePixels::new(
                b.left.min(p.left),
                b.top.min(p.top),
                b.right.max(p.right),
                b.bottom.max(p.bottom),
            )
        }));
    }
    let Some(boxed) = boxed else {
        return Some(QtPathCoverage::empty());
    };
    let mut all = QtPathCoverage::zeroed(boxed)?;
    for coverage in &laid {
        let p = coverage.pixels;
        for y in p.top..=p.bottom {
            for x in p.left..=p.right {
                let Some(v) = coverage.at(x, y).filter(|&v| v > 0) else {
                    continue;
                };
                if all.at(x, y).is_some_and(|w| w > 0) {
                    return None;
                }
                all.set(x, y, v)?;
            }
        }
    }
    Some(all)
}

/// The clip `QPainter::setClipPath(path)` takes, in device pixels, for a `path` that is a plain
/// rectangle, under `QTransform(scale, 0, 0, scale, offset[0], offset[1])` on the device's
/// pixels `device` (the path fill description's second part, 4.1): a move and three lines (a
/// fourth back to the start allowed) round a rectangle clockwise on the screen from its top
/// left corner. Its corners mapped (as every route maps a point, F1, one rounding: the third
/// part's section 3) and each rounded half away from zero as Qt rounds, its sum rounded in
/// double first (0.49999999999999994 is 1), the clip holds the pixels from the smaller up to,
/// not including, the larger, cut to `device`; no pixel is partly inside, so a drawing under it
/// keeps its passes there and drops those outside. Empty where the rounded corners share a
/// column or a row. Qt takes it so where it replaces the clip, or intersects one of rectangles
/// (the caller's: it meets the system's clip rectangles); any other clip path is antialiased,
/// its coverage [`qt_fill_path`]'s by the path's own rule met with the clip before it, and a
/// rectangle where that leaves one run over the same columns on every row ([`crate::QtClip`]
/// holds the clip a chain of calls makes), a drawing's coverage under it [`qt_clip_coverage`].
///
/// `None` where `path` is not such a rectangle, a value is not finite, or a rounded corner
/// leaves Qt's 32-bit int (Qt's clips then differ from the rounding).
#[must_use]
pub fn qt_clip_rect(
    path: &QtPath,
    scale: f64,
    offset: [f64; 2],
    device: DevicePixels,
) -> Option<DevicePixels> {
    let [p0, p2] = rectangle_path(path)?;
    if !finite(&[scale, offset[0], offset[1]]) {
        return None;
    }
    let [x, y] = p0;
    let (w, h) = (p2[0] - x, p2[1] - y);
    let round = |v: f64, d: f64| qround_int(scale.mul_add(v, d));
    let (a, b) = (round(x, offset[0])?, round(x + w, offset[0])?);
    let (c, d) = (round(y, offset[1])?, round(y + h, offset[1])?);
    let within = |v: i64, low: i64, high: i64| v.max(low).min(high);
    let (far_x, far_y) = (device.right.checked_add(1)?, device.bottom.checked_add(1)?);
    let (left, right) = (
        within(a.min(b), device.left, far_x),
        within(a.max(b), device.left, far_x),
    );
    let (top, bottom) = (
        within(c.min(d), device.top, far_y),
        within(c.max(d), device.top, far_y),
    );
    if left == right || top == bottom {
        return Some(DevicePixels::new(0, 0, -1, -1));
    }
    Some(DevicePixels::new(
        left,
        top,
        right.checked_sub(1)?,
        bottom.checked_sub(1)?,
    ))
}

/// The top-left and bottom-right corners of `path` where it is the rectangle [`qt_clip_rect`]
/// takes: a move and three lines (a fourth back to the start allowed) round a rectangle
/// clockwise on the screen from its top left corner.
pub(crate) fn rectangle_path(path: &QtPath) -> Option<[Point; 2]> {
    use QtPathElement::{LineTo, MoveTo};
    let corners = match *path.elements() {
        [MoveTo(p0), LineTo(p1), LineTo(p2), LineTo(p3)] => [p0, p1, p2, p3],
        [MoveTo(p0), LineTo(p1), LineTo(p2), LineTo(p3), LineTo(p4)] if p4 == p0 => {
            [p0, p1, p2, p3]
        }
        _ => return None,
    };
    let [p0, p1, p2, p3] = corners;
    let square = p0[0] == p3[0] && p1[0] == p2[0] && p0[1] == p1[1] && p2[1] == p3[1];
    (square && p0[0] < p2[0] && p0[1] < p2[1]).then_some([p0, p2])
}

/// A coverage `coverage` under a clip's coverage `clip`, both of 255, as Qt's raster takes it
/// (the path fill description's second part, 4.2 and 4.3): ⌊(x + ⌊x / 256⌋ + 128) / 256⌋ of
/// x = `coverage` × `clip`. Under a clip of 255 (inside a rectangle) a coverage is itself. A
/// drawing's coverage is a fill's, a rectangle's ([`crate::qt_fill_rect`]) or a thin pen's
/// pass, its width already applied; two clips meet the same way. The clip's coverage at a
/// pixel is [`crate::QtClip::at`]'s: 255 inside a clip that is a rectangle, a clip path's
/// own coverage only where it stays spans. A clip path's antialiasing follows the
/// `Antialiasing` hint of the drawing made through it, so what is given here holds for
/// drawings with the hint on; a drawing with it off through a clip of spans is not covered
/// ([`crate::QtClip`]).
#[must_use]
pub fn qt_clip_coverage(coverage: u8, clip: u8) -> u8 {
    let x = u32::from(coverage).saturating_mul(u32::from(clip));
    (x.saturating_add(x >> 8).saturating_add(128) >> 8).min(255) as u8
}

/// Whether every value is finite.
fn finite(values: &[f64]) -> bool {
    values.iter().all(|v| v.is_finite())
}

/// Fuzzy equality of two numbers: never for 0 against anything but 0.
fn feq(a: f64, b: f64) -> bool {
    (a - b).abs() * 1e12 <= a.abs().min(b.abs())
}

/// Fuzzy equality of points, a coordinate that is exactly 0 compared within 1e-12.
pub(crate) fn point_eq(p: Point, q: Point) -> bool {
    let coordinate = |a: f64, b: f64| {
        if a == 0.0 || b == 0.0 {
            (a - b).abs() <= 1e-12
        } else {
            feq(a, b)
        }
    };
    coordinate(p[0], q[0]) && coordinate(p[1], q[1])
}

/// Both coordinates fuzzily equal.
fn point_feq(p: Point, q: Point) -> bool {
    feq(p[0], q[0]) && feq(p[1], q[1])
}

fn add(p: Point, q: Point) -> Point {
    [p[0] + q[0], p[1] + q[1]]
}

fn sub(p: Point, q: Point) -> Point {
    [p[0] - q[0], p[1] - q[1]]
}

fn mid(p: Point, q: Point) -> Point {
    [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5]
}

/// A cubic's two halves at ½.
fn split(c: [Point; 4]) -> ([Point; 4], [Point; 4]) {
    let [p1, p2, p3, p4] = c;
    let (m12, m23, m34) = (mid(p1, p2), mid(p2, p3), mid(p3, p4));
    let (m123, m234) = (mid(m12, m23), mid(m23, m34));
    let m = mid(m123, m234);
    ([p1, m12, m123, m], [m, m234, m34, p4])
}

/// The points a cubic is flattened to at tolerance `t`, its start left out.
fn flatten(c: [Point; 4], t: f64, out: &mut Vec<Point>) {
    let mut stack = vec![(c, FLATTEN_LEVELS)];
    while let Some((piece, level)) = stack.pop() {
        let [p1, p2, p3, p4] = piece;
        let (dx, dy) = (p4[0] - p1[0], p4[1] - p1[1]);
        let mut length = dx.abs() + dy.abs();
        let flatness = if length > 1.0 {
            (dx * (p1[1] - p2[1]) - dy * (p1[0] - p2[0])).abs()
                + (dx * (p1[1] - p3[1]) - dy * (p1[0] - p3[0])).abs()
        } else {
            length = 1.0;
            (p1[0] - p2[0]).abs()
                + (p1[1] - p2[1]).abs()
                + (p1[0] - p3[0]).abs()
                + (p1[1] - p3[1]).abs()
        };
        if flatness < t * length || level == 0 {
            out.push(p4);
        } else {
            let (first, second) = split(piece);
            let level = level.saturating_sub(1);
            stack.push((second, level));
            stack.push((first, level));
        }
    }
}

/// The clip in device coordinates: its left, top, right and bottom edges.
type Bounds = [f64; 4];

/// Whether the point lies outside the bounds.
fn outside(p: Point, b: Bounds) -> bool {
    p[0] < b[0] || p[0] > b[2] || p[1] < b[1] || p[1] > b[3]
}

/// The subpaths of `elements` as polygons of logical points, each closed, cubics flattened
/// at tolerance `t` (or a line where Qt drops one outside the clip); `None` where the first
/// element is not a move.
fn polygons(
    elements: &[QtPathElement],
    t: f64,
    map: impl Fn(Point) -> Point,
    clip: Bounds,
) -> Option<Vec<Vec<Point>>> {
    let close = |polygon: &mut Vec<Point>| {
        if let (Some(&first), Some(&last)) = (polygon.first(), polygon.last())
            && !point_eq(first, last)
        {
            polygon.push(first);
        }
    };
    let mut out: Vec<Vec<Point>> = Vec::new();
    for element in elements {
        match *element {
            QtPathElement::MoveTo(p) => {
                if let Some(polygon) = out.last_mut() {
                    close(polygon);
                }
                out.push(vec![p]);
            }
            QtPathElement::LineTo(p) => out.last_mut()?.push(p),
            QtPathElement::CubicTo(c1, c2, end) => {
                let polygon = out.last_mut()?;
                let start = *polygon.last()?;
                let mapped = [start, c1, c2, end].map(&map);
                let (mut low, mut high) = (mapped[0], mapped[0]);
                for p in mapped {
                    low = [low[0].min(p[0]), low[1].min(p[1])];
                    high = [high[0].max(p[0]), high[1].max(p[1])];
                }
                let meets = high[0] >= clip[0]
                    && low[0] <= clip[2]
                    && high[1] >= clip[1]
                    && low[1] <= clip[3];
                if outside(mapped[3], clip) && !meets {
                    polygon.push(end);
                } else {
                    flatten([start, c1, c2, end], t, polygon);
                }
            }
        }
    }
    if let Some(polygon) = out.last_mut() {
        close(polygon);
    }
    Some(out)
}

/// Qt's rounding of a 26.6 coordinate: halves away from 0.
fn qround(v: f64) -> Option<i64> {
    if !v.is_finite() || v.abs() > FIXED_LIMIT {
        return None;
    }
    let rounded = if v >= 0.0 {
        (v + 0.5).trunc()
    } else {
        (v - 0.5).trunc()
    };
    Some(rounded as i64)
}

/// A device coordinate rounded to Qt's 32-bit int as [`qround`] rounds it, as a clip rectangle's
/// corners and aliased `fillRect`'s are; `None` outside the int, where Qt's drawings of such
/// corners do not follow the rounding.
pub(crate) fn qround_int(v: f64) -> Option<i64> {
    i32::try_from(qround(v)?).ok().map(i64::from)
}

/// The fill of `elements`: [`qt_fill_path`].
fn fill(
    elements: &[QtPathElement],
    rule: QtFillRule,
    scale: f64,
    offset: [f64; 2],
    clip: DevicePixels,
) -> Option<QtPathCoverage> {
    if !scale.is_finite() || scale <= 0.0 || !finite(&offset) {
        return None;
    }
    let all_finite = elements.iter().all(|element| match *element {
        QtPathElement::MoveTo(p) | QtPathElement::LineTo(p) => finite(&p),
        QtPathElement::CubicTo(c1, c2, p) => finite(&c1) && finite(&c2) && finite(&p),
    });
    if !all_finite {
        return None;
    }
    if clip.is_empty() {
        return Some(QtPathCoverage::empty());
    }
    let bounds = [
        clip.left as f64,
        clip.top as f64,
        clip.right.checked_add(1)? as f64,
        clip.bottom.checked_add(1)? as f64,
    ];
    let map = |[x, y]: Point| [scale.mul_add(x, offset[0]), scale.mul_add(y, offset[1])];
    let polygons = polygons(elements, 0.25 / scale, map, bounds)?;
    let reach = [
        bounds[0] - CLIP_MARGIN,
        bounds[1] - CLIP_MARGIN,
        bounds[2] + CLIP_MARGIN,
        bounds[3] + CLIP_MARGIN,
    ];
    let mut cells = Cells {
        cells: BTreeMap::new(),
        top: clip.top,
        bottom: clip.bottom,
    };
    for polygon in polygons {
        let mut fixed = Vec::with_capacity(polygon.len());
        for p in polygon {
            let device = map(p);
            if outside(device, reach) {
                return None;
            }
            let sub_pixel = |v: f64| qround(64.0 * v)?.checked_mul(4);
            fixed.push([sub_pixel(device[0])?, sub_pixel(device[1])?]);
        }
        let ends = fixed.iter().skip(1).chain(fixed.first());
        for (from, to) in fixed.iter().zip(ends) {
            cells.edge(*from, *to)?;
        }
    }
    cells.sweep(rule, clip)
}

/// The rasteriser's cells: per pixel an edge touches, an area and a cover, in 1/256 of a
/// pixel.
struct Cells {
    /// `(row, column)` to `(area, cover)`.
    cells: BTreeMap<(i64, i64), (i64, i64)>,
    /// The clip's first row; cells above it are not kept.
    top: i64,
    /// The clip's last row; cells below it are not kept.
    bottom: i64,
}

impl Cells {
    /// Adds to the cell at column `x`, row `y`.
    fn add(&mut self, x: i64, y: i64, area: i64, cover: i64) -> Option<()> {
        if y < self.top || y > self.bottom {
            return Some(());
        }
        let cell = self.cells.entry((y, x)).or_insert((0, 0));
        cell.0 = cell.0.checked_add(area)?;
        cell.1 = cell.1.checked_add(cover)?;
        Some(())
    }

    /// One edge, in 1/256 of a pixel, cut at each row boundary it crosses, each crossing
    /// floored.
    fn edge(&mut self, from: [i64; 2], to: [i64; 2]) -> Option<()> {
        let ([x0, y0], [x1, y1]) = (from, to);
        if y0 == y1 {
            return Some(());
        }
        let (ey0, fy0) = (y0.checked_div_euclid(ONE)?, y0.checked_rem_euclid(ONE)?);
        let (ey1, fy1) = (y1.checked_div_euclid(ONE)?, y1.checked_rem_euclid(ONE)?);
        if ey0 == ey1 {
            return self.row_piece(ey0, x0, fy0, x1, fy1);
        }
        let dx = x1.checked_sub(x0)?;
        let mut dy = y1.checked_sub(y0)?;
        let (p, first, step) = if dy > 0 {
            (ONE.checked_sub(fy0)?.checked_mul(dx)?, ONE, 1)
        } else {
            dy = dy.checked_neg()?;
            (fy0.checked_mul(dx)?, 0, -1)
        };
        let delta = p.checked_div_euclid(dy)?;
        let mut rest = p.checked_rem_euclid(dy)?;
        let mut x = x0.checked_add(delta)?;
        self.row_piece(ey0, x0, fy0, x, first)?;
        let mut ey = ey0.checked_add(step)?;
        let back = ONE.checked_sub(first)?;
        let span = ONE.checked_mul(dx)?;
        let (lift, rem) = (span.checked_div_euclid(dy)?, span.checked_rem_euclid(dy)?);
        while ey != ey1 {
            let mut delta = lift;
            rest = rest.checked_add(rem)?;
            if rest >= dy {
                rest = rest.checked_sub(dy)?;
                delta = delta.checked_add(1)?;
            }
            let next = x.checked_add(delta)?;
            self.row_piece(ey, x, back, next, first)?;
            x = next;
            ey = ey.checked_add(step)?;
        }
        self.row_piece(ey1, x, back, x1, fy1)
    }

    /// The piece of an edge inside row `ey`, from `(xa, fa)` to `(xb, fb)`: `xa`, `xb` in
    /// 1/256 of a pixel, `fa`, `fb` 0 to 256 within the row; cut at each column boundary it
    /// crosses, each crossing floored.
    fn row_piece(&mut self, ey: i64, xa: i64, fa: i64, xb: i64, fb: i64) -> Option<()> {
        if fa == fb {
            return Some(());
        }
        let (exa, fxa) = (xa.checked_div_euclid(ONE)?, xa.checked_rem_euclid(ONE)?);
        let (exb, fxb) = (xb.checked_div_euclid(ONE)?, xb.checked_rem_euclid(ONE)?);
        let dy = fb.checked_sub(fa)?;
        if exa == exb {
            let area = fxa.checked_add(fxb)?.checked_mul(dy)?;
            return self.add(exa, ey, area, dy);
        }
        let mut dx = xb.checked_sub(xa)?;
        let (p, first, step) = if dx > 0 {
            (ONE.checked_sub(fxa)?.checked_mul(dy)?, ONE, 1)
        } else {
            dx = dx.checked_neg()?;
            (fxa.checked_mul(dy)?, 0, -1)
        };
        let delta = p.checked_div_euclid(dx)?;
        let mut rest = p.checked_rem_euclid(dx)?;
        let area = fxa.checked_add(first)?.checked_mul(delta)?;
        self.add(exa, ey, area, delta)?;
        let mut y = fa.checked_add(delta)?;
        let mut ex = exa.checked_add(step)?;
        let span = ONE.checked_mul(dy)?;
        let (lift, rem) = (span.checked_div_euclid(dx)?, span.checked_rem_euclid(dx)?);
        while ex != exb {
            let mut delta = lift;
            rest = rest.checked_add(rem)?;
            if rest >= dx {
                rest = rest.checked_sub(dx)?;
                delta = delta.checked_add(1)?;
            }
            self.add(ex, ey, ONE.checked_mul(delta)?, delta)?;
            y = y.checked_add(delta)?;
            ex = ex.checked_add(step)?;
        }
        let last_dy = fb.checked_sub(y)?;
        let area = ONE
            .checked_sub(first)?
            .checked_add(fxb)?
            .checked_mul(last_dy)?;
        self.add(exb, ey, area, last_dy)
    }

    /// Each row swept left to right over its cells, a running cover carried across the
    /// pixels between them; cells left of the clip enter the cover only, cells right of it
    /// are not drawn.
    fn sweep(&self, rule: QtFillRule, clip: DevicePixels) -> Option<QtPathCoverage> {
        let (Some(&(top, _)), Some(&(bottom, _))) =
            (self.cells.keys().next(), self.cells.keys().next_back())
        else {
            return Some(QtPathCoverage::empty());
        };
        let columns = self.cells.keys().map(|&(_, x)| x);
        let (low, high) = columns.fold((i64::MAX, i64::MIN), |(l, h), x| (l.min(x), h.max(x)));
        let (left, right) = (low.max(clip.left), high.min(clip.right));
        if left > right {
            return Some(QtPathCoverage::empty());
        }
        let width = right.checked_sub(left)?.checked_add(1)?;
        let height = bottom.checked_sub(top)?.checked_add(1)?;
        let size = usize::try_from(width.checked_mul(height)?).ok()?;
        let mut values = Vec::new();
        if size > MAX_PIXELS {
            return None;
        }
        values.try_reserve_exact(size).ok()?;
        values.resize(size, 0);
        let mut set = |x: i64, y: i64, v: i64| -> Option<()> {
            let i = y
                .checked_sub(top)?
                .checked_mul(width)?
                .checked_add(x.checked_sub(left)?)?;
            *values.get_mut(usize::try_from(i).ok()?)? = coverage(v, rule)?;
            Some(())
        };
        let two = ONE.checked_mul(2)?;
        for y in top..=bottom {
            let mut cover = 0_i64;
            let mut next = left;
            for (&(_, x), &(area, c)) in self.cells.range((y, i64::MIN)..=(y, i64::MAX)) {
                if x < left {
                    cover = cover.checked_add(c)?;
                    continue;
                }
                if x > right {
                    break;
                }
                let between = cover.checked_mul(two)?;
                for column in next..x {
                    set(column, y, between)?;
                }
                cover = cover.checked_add(c)?;
                set(x, y, cover.checked_mul(two)?.checked_sub(area)?)?;
                next = x.checked_add(1)?;
            }
            let between = cover.checked_mul(two)?;
            for column in next..=right {
                set(column, y, between)?;
            }
        }
        Some(QtPathCoverage {
            pixels: DevicePixels::new(left, top, right, bottom),
            values,
        })
    }
}

/// A pixel's coverage from its value `v` (512 per unit of cover, less the area), by `rule`.
fn coverage(v: i64, rule: QtFillRule) -> Option<u8> {
    let two = ONE.checked_mul(2)?;
    let c = v.checked_div_euclid(two)?.checked_abs()?;
    let c = match rule {
        QtFillRule::Winding => c.min(255),
        QtFillRule::OddEven => {
            let c = c.checked_rem_euclid(two)?;
            if c > ONE {
                two.checked_sub(c)?
            } else if c == ONE {
                255
            } else {
                c
            }
        }
    };
    u8::try_from(c).ok()
}

/// A line from `a` to `b`.
#[derive(Clone, Copy, Debug)]
struct Line {
    a: Point,
    b: Point,
}

impl Line {
    /// The line from the same start, `length` long in the same direction; unchanged where it
    /// has no length.
    fn with_length(self, length: f64) -> Self {
        let d = sub(self.b, self.a);
        let norm = d[0].hypot(d[1]);
        if norm == 0.0 {
            return self;
        }
        Self {
            a: self.a,
            b: [
                self.a[0] + length * (d[0] / norm),
                self.a[1] + length * (d[1] / norm),
            ],
        }
    }

    /// The line's angle in degrees, 0 to 360, anticlockwise on the screen from the x axis.
    fn angle(self) -> f64 {
        let d = sub(self.b, self.a);
        let mut theta = (-d[1]).atan2(d[0]).to_degrees();
        if theta < 0.0 {
            theta += 360.0;
        }
        if feq(theta, 360.0) { 0.0 } else { theta }
    }

    /// The angle from this line to `other`, 0 to 360; 0 where either has no length.
    fn angle_to(self, other: Self) -> f64 {
        if point_eq(self.a, self.b) || point_eq(other.a, other.b) {
            return 0.0;
        }
        let delta = other.angle() - self.angle();
        if feq(delta, 360.0) {
            0.0
        } else if delta < 0.0 {
            delta + 360.0
        } else {
            delta
        }
    }

    /// Whether the two lines cross within both.
    fn crosses_within(self, other: Self) -> bool {
        self.intersect(other).is_some_and(|(_, within)| within)
    }

    /// Where the two lines, drawn on without end, cross, and whether within both; `None` where
    /// they are parallel or the arithmetic leaves the finite doubles.
    fn intersect(self, other: Self) -> Option<(Point, bool)> {
        let a = sub(self.b, self.a);
        let b = sub(other.a, other.b);
        let c = sub(self.a, other.a);
        let denominator = a[1] * b[0] - a[0] * b[1];
        if denominator == 0.0 || !denominator.is_finite() {
            return None;
        }
        let q = 1.0 / denominator;
        let na = (b[1] * c[0] - b[0] * c[1]) * q;
        let nb = (a[0] * c[1] - a[1] * c[0]) * q;
        let at = [self.a[0] + a[0] * na, self.a[1] + a[1] * na];
        let within = (0.0..=1.0).contains(&na) && (0.0..=1.0).contains(&nb);
        Some((at, within))
    }
}

/// One element of a subpath after its move.
#[derive(Clone, Copy, Debug)]
enum Segment {
    Line(Point),
    Cubic(Point, Point, Point),
}

impl Segment {
    fn end(self) -> Point {
        match self {
            Self::Line(p) | Self::Cubic(_, _, p) => p,
        }
    }
}

/// How a join closes the gap between two offset lines.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Join {
    /// BevelJoin.
    Bevel,
    /// MiterJoin, the mitre at most this long from the offset line's end (the pen's width
    /// times its mitre limit).
    Miter(f64),
    /// SquareCap.
    Square,
}

/// What a cubic's piece comes to when it is offset.
enum Shifted {
    /// Nothing to offset.
    Discard,
    /// The offset piece, close enough.
    Ok([Point; 4]),
    /// The offset piece, not close enough: the piece is split.
    Split([Point; 4]),
    /// A small piece that turns back on itself: two cubics round a half circle take its place.
    HalfCircle,
}

/// The stroker's state: the outline emitted so far and its last two points.
struct Stroker {
    /// Half the pen's width.
    half: f64,
    /// The join between segments and at a closed subpath's start.
    joint: Join,
    /// The curve tolerance, in single precision.
    tolerance: f32,
    /// The outline.
    out: Vec<QtPathElement>,
    /// The last emitted point.
    last: Point,
    /// The point emitted before it.
    before: Point,
}

/// The result of walking one side of a subpath.
struct Side {
    closed: bool,
    start_tangent: Option<Line>,
}

/// The outline of a pen `width` wide along `elements`, in logical pixels; `None` where the
/// first element is not a move or an offset piece is outside the description.
fn outline(elements: &[QtPathElement], width: f64, join: QtPenJoin) -> Option<Vec<QtPathElement>> {
    let tolerance = (1.0 / width).clamp(0.00025, 0.25) as f32;
    let joint = match join {
        QtPenJoin::Bevel => Join::Bevel,
        QtPenJoin::Miter(limit) => Join::Miter(width * limit),
    };
    let mut stroker = Stroker {
        half: width / 2.0,
        joint,
        tolerance,
        out: Vec::new(),
        last: [0.0; 2],
        before: [0.0; 2],
    };
    let mut start: Option<Point> = None;
    let mut segments = Vec::new();
    for element in elements {
        match *element {
            QtPathElement::MoveTo(p) => {
                if let Some(at) = start {
                    stroker.subpath(at, &segments)?;
                }
                start = Some(p);
                segments.clear();
            }
            QtPathElement::LineTo(p) => {
                start?;
                segments.push(Segment::Line(p));
            }
            QtPathElement::CubicTo(c1, c2, p) => {
                start?;
                segments.push(Segment::Cubic(c1, c2, p));
            }
        }
    }
    if let Some(at) = start {
        stroker.subpath(at, &segments)?;
    }
    Some(stroker.out)
}

impl Stroker {
    fn emit_move(&mut self, p: Point) {
        self.before = self.last;
        self.last = p;
        self.out.push(QtPathElement::MoveTo(p));
    }

    fn emit_line(&mut self, p: Point) {
        self.before = self.last;
        self.last = p;
        self.out.push(QtPathElement::LineTo(p));
    }

    fn emit_cubic(&mut self, c1: Point, c2: Point, end: Point) {
        self.before = if c2 != end {
            c2
        } else if c1 != end {
            c1
        } else {
            self.last
        };
        self.last = end;
        self.out.push(QtPathElement::CubicTo(c1, c2, end));
    }

    /// One subpath: its forward side, its backward side, and the start's cap where it is open.
    fn subpath(&mut self, start: Point, segments: &[Segment]) -> Option<()> {
        let Some(last) = segments.last() else {
            return Some(());
        };
        let forward = self.side(start, segments.iter().copied(), false)?;
        let froms: Vec<Point> = std::iter::once(start)
            .chain(segments.iter().map(|s| s.end()))
            .collect();
        let reversed: Vec<Segment> = segments
            .iter()
            .zip(froms)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|(segment, from)| match *segment {
                Segment::Line(_) => Segment::Line(from),
                Segment::Cubic(c1, c2, _) => Segment::Cubic(c2, c1, from),
            })
            .collect();
        let backward = self.side(last.end(), reversed.into_iter(), !forward.closed)?;
        if !backward.closed
            && let Some(tangent) = forward.start_tangent
        {
            self.join(start, tangent, Join::Square);
        }
        Some(())
    }

    /// One side: each line and cubic offset by half the width to the left of the travel,
    /// joined to the last; capped at its start where `cap_first`, closed where it ends at its
    /// start.
    fn side(
        &mut self,
        first_point: Point,
        segments: impl Iterator<Item = Segment>,
        cap_first: bool,
    ) -> Option<Side> {
        let mut p = first_point;
        let mut start_tangent: Option<Line> = None;
        for segment in segments {
            let (tangent, cubics, q) = match segment {
                Segment::Line(q) => {
                    if point_eq(p, q) {
                        continue;
                    }
                    let normal = Line {
                        a: [0.0; 2],
                        b: [q[1] - p[1], -(q[0] - p[0])],
                    }
                    .with_length(self.half)
                    .b;
                    let offset = Line {
                        a: add(p, normal),
                        b: add(q, normal),
                    };
                    (offset, Vec::new(), q)
                }
                Segment::Cubic(c1, c2, q) => {
                    let cubics = offset_cubic([p, c1, c2, q], self.half, self.tolerance)?;
                    let Some(first) = cubics.first() else {
                        p = q;
                        continue;
                    };
                    let towards = if !point_eq(c1, p) {
                        c1
                    } else if !point_eq(c2, p) {
                        c2
                    } else {
                        q
                    };
                    let shift = sub(first[0], p);
                    let tangent = Line {
                        a: add(p, shift),
                        b: add(towards, shift),
                    };
                    (tangent, cubics, q)
                }
            };
            if start_tangent.is_none() {
                if cap_first {
                    self.join(p, tangent, Join::Square);
                } else {
                    let at = cubics.first().map_or(tangent.a, |c| c[0]);
                    self.emit_move(at);
                }
                start_tangent = Some(tangent);
            } else {
                self.join(p, tangent, self.joint);
            }
            if cubics.is_empty() {
                self.emit_line(tangent.b);
            }
            for c in cubics {
                self.emit_cubic(c[1], c[2], c[3]);
            }
            p = q;
        }
        let closed = point_feq(p, first_point);
        if closed && let Some(tangent) = start_tangent {
            self.join(p, tangent, self.joint);
        }
        Some(Side {
            closed,
            start_tangent,
        })
    }

    /// Joins the outline's last point to the start of `next`, round the path's point `focal`.
    fn join(&mut self, focal: Point, next: Line, mode: Join) {
        let (b1, b2) = (self.last, self.before);
        if point_feq(b1, next.a) {
            return;
        }
        let previous = Line { a: b2, b: b1 };
        match mode {
            Join::Bevel => {
                let phi = Line { a: b1, b: next.a }.angle_to(previous);
                if previous.crosses_within(next) || (phi > 90.0 && !feq(phi, 90.0)) {
                    self.emit_line(focal);
                }
                self.emit_line(next.a);
            }
            Join::Miter(limit) => {
                let phi = Line { a: b1, b: next.a }.angle_to(previous);
                let crossing = previous.intersect(next);
                if crossing.is_some_and(|(_, within)| within) || (phi > 90.0 && !feq(phi, 90.0)) {
                    self.emit_line(focal);
                    self.emit_line(next.a);
                } else if let Some((at, _)) = crossing
                    && (at[0] - b1[0]).hypot(at[1] - b1[1]) <= limit
                {
                    self.emit_line(at);
                    self.emit_line(next.a);
                } else {
                    let first = add(previous.with_length(limit).b, sub(b1, b2));
                    let ahead = next.with_length(limit).b;
                    self.emit_line(first);
                    self.emit_line(sub(next.a, sub(ahead, next.a)));
                    self.emit_line(next.a);
                }
            }
            Join::Square => {
                let g = sub(b1, b2);
                let k = sub(next.b, next.a);
                let first = if g[0] * k[0] + g[1] * k[1] > 0.0 {
                    Line { a: b1, b: b2 }
                } else {
                    Line {
                        a: b1,
                        b: add(b1, g),
                    }
                }
                .with_length(self.half);
                let second = Line {
                    a: next.a,
                    b: add(next.a, sub(next.a, next.b)),
                }
                .with_length(self.half);
                self.emit_line(first.b);
                self.emit_line(second.b);
                self.emit_line(next.a);
            }
        }
    }
}

/// The cubic `c` offset by `half` to the left of its travel, as up to 15 cubics (the path fill
/// description's third part, section 1); empty where its points are all one. `None` only where
/// an index leaves its bounds or a half circle's middle direction has no length.
fn offset_cubic(c: [Point; 4], half: f64, tolerance: f32) -> Option<Vec<[Point; 4]>> {
    if c.iter().all(|p| point_feq(*p, c[0])) {
        return Some(Vec::new());
    }
    let mut tolerance = tolerance;
    'restart: loop {
        let mut stack = vec![c];
        let mut out = Vec::new();
        while let Some(&piece) = stack.last() {
            if stack.len() == 10 || out.len() == 15_usize.saturating_sub(stack.len()) {
                tolerance = (f64::from(tolerance) * 1.5) as f32;
                if f64::from(tolerance) > 2.0 {
                    while let Some(piece) = stack.pop() {
                        match shift(piece, half, tolerance)? {
                            Shifted::Ok(o) | Shifted::Split(o) => out.push(o),
                            Shifted::Discard | Shifted::HalfCircle => {}
                        }
                    }
                    return Some(out);
                }
                continue 'restart;
            }
            let shifted = shift(piece, half, tolerance)?;
            stack.pop();
            match shifted {
                Shifted::Discard => {}
                Shifted::Ok(o) => out.push(o),
                Shifted::HalfCircle if 15_usize.saturating_sub(out.len()) >= 2 => {
                    out.extend(half_circle(piece, half)?);
                }
                Shifted::Split(_) | Shifted::HalfCircle => {
                    let (first, second) = split(piece);
                    stack.push(second);
                    stack.push(first);
                }
            }
        }
        return Some(out);
    }
}

/// The two cubics round the half circle that take a small piece's place where it turns back
/// on itself (the third part, 1.3): on the offset circle from its start's normal through its
/// middle's to its end's; none where an end's direction is 10^-12 long or less; `None` where
/// the middle's direction has no length, which the description rules out (its legs point apart).
fn half_circle(piece: [Point; 4], half: f64) -> Option<Vec<[Point; 4]>> {
    let [[x1, y1], [x2, y2], [x3, y3], [x4, y4]] = piece;
    let length = |n: Point| (n[0] * n[0] + n[1] * n[1]).sqrt();
    let end = |n: Point| {
        let l = length(n);
        (l > 1e-12).then(|| [n[0] / l, n[1] / l])
    };
    let (Some(n0), Some(n2)) = (end([y2 - y1, x1 - x2]), end([y4 - y3, x3 - x4])) else {
        return Some(Vec::new());
    };
    let middle = [x1 - x2 - x3 + x4, y1 - y2 - y3 + y4];
    let l = -length(middle);
    if l == 0.0 {
        return None;
    }
    let mut n1 = [middle[0] / l, middle[1] / l];
    let angle = |a: Point, b: Point| {
        (a[0] * b[0] + a[1] * b[1]).clamp(-1.0, 1.0).acos() * std::f64::consts::FRAC_1_PI
    };
    let (mut a0, mut a1) = (angle(n0, n1), angle(n1, n2));
    let mut sign = 1.0;
    if a0 + a1 > 1.0 {
        n1 = [-n1[0], -n1[1]];
        (a0, a1) = (1.0 - a0, 1.0 - a1);
        sign = -1.0;
    }
    let c0 = [x1 + n0[0] * half, y1 + n0[1] * half];
    let c1 = [
        0.5 * (x1 + x4) + n1[0] * half,
        0.5 * (y1 + y4) + n1[1] * half,
    ];
    let c2 = [x4 + n2[0] * half, y4 + n2[1] * half];
    let cubics = [(c0, n0, c1, n1, a0), (c1, n1, c2, n2, a1)]
        .into_iter()
        .map(|(from, n_from, to, n_to, a)| {
            let k = 2.0 * QUARTER * sign * half * a;
            [
                from,
                [from[0] - n_from[1] * k, from[1] + n_from[0] * k],
                [to[0] + n_to[1] * k, to[1] - n_to[0] * k],
                to,
            ]
        })
        .collect();
    Some(cubics)
}

/// The unit normal of the direction `v`: to the left of the travel on the screen.
fn unit_normal(v: Point) -> Point {
    let norm = v[0].hypot(v[1]);
    [v[1] / norm, -v[0] / norm]
}

/// One piece of a cubic offset by `half`, classified (the third part, 1.2); `None` only where
/// an index leaves its bounds. A middle point is the kept point plus the two summed normals
/// times `half / r` in one rounding, as this Qt rounds it (`qt_wide_pen_small_radii.txt`).
fn shift(piece: [Point; 4], half: f64, tolerance: f32) -> Option<Shifted> {
    let [p1, p2, p3, p4] = piece;
    let mut kept = vec![p1];
    let mut slot = [0_usize; 4];
    for (i, (point, neighbour)) in [(p2, p1), (p3, p2), (p4, p3)].into_iter().enumerate() {
        if !point_feq(point, neighbour) {
            kept.push(point);
        }
        *slot.get_mut(i.saturating_add(1))? = kept.len().saturating_sub(1);
    }
    let (Some(&k0), Some(&k1)) = (kept.first(), kept.get(1)) else {
        return Some(Shifted::Discard);
    };
    if kept.len() == 4 {
        let (mut low, mut high) = (p1, p1);
        for p in piece {
            low = [low[0].min(p[0]), low[1].min(p[1])];
            high = [high[0].max(p[0]), high[1].max(p[1])];
        }
        if high[0] - low[0] < 0.1 * half && high[1] - low[1] < 0.1 * half {
            let ([x1, y1], [x2, y2], [x3, y3], [x4, y4]) = (p1, p2, p3, p4);
            let a = (x1 - x2) * (x1 - x2);
            let b = (y1 - y2) * (y1 - y2) * (x3 - x4) * (x3 - x4);
            let c = (y3 - y4) * (y3 - y4);
            let l = a + b + c;
            let dot = (x1 - x2) * (x3 - x4) + (y1 - y2) * (y3 - y4);
            if dot < 0.0 && dot * dot < 0.8 * l {
                return Some(Shifted::HalfCircle);
            }
        }
    }
    if k0 == k1 {
        return Some(Shifted::Discard);
    }
    let mut normal = unit_normal(sub(k1, k0));
    let mut shifted = vec![[k0[0] + half * normal[0], k0[1] + half * normal[1]]];
    for window in kept.windows(3) {
        let [_, k, after] = window else { continue };
        let next = unit_normal(sub(*after, *k));
        let r = 1.0 + (normal[0] * next[0] + normal[1] * next[1]);
        let s = if r.abs() <= 1e-12 {
            [k[0] + half * normal[0], k[1] + half * normal[1]]
        } else {
            let f = half / r;
            [
                f.mul_add(normal[0] + next[0], k[0]),
                f.mul_add(normal[1] + next[1], k[1]),
            ]
        };
        shifted.push(s);
        normal = next;
    }
    let km = *kept.last()?;
    shifted.push([km[0] + half * normal[0], km[1] + half * normal[1]]);
    let point = |i: usize| -> Option<Point> { shifted.get(*slot.get(i)?).copied() };
    let offset = [point(0)?, point(1)?, point(2)?, point(3)?];
    if kept.len() == 2 || close_enough(piece, offset, half, f64::from(tolerance)) {
        Some(Shifted::Ok(offset))
    } else {
        Some(Shifted::Split(offset))
    }
}

/// Whether the offset cubic keeps `half` from the original at ¼, ½ and ¾, within the
/// tolerance, in distance and across the original's normal.
fn close_enough(original: [Point; 4], offset: [Point; 4], half: f64, tolerance: f64) -> bool {
    let [o1, o2, o3, o4] = original;
    for t in [0.25, 0.5, 0.75] {
        let m = 1.0 - t;
        let at = |c: [Point; 4]| {
            let blend = |a: Point, b: Point| [a[0] * m + b[0] * t, a[1] * m + b[1] * t];
            let [p1, p2, p3, p4] = c;
            let (a, b, c) = (blend(p1, p2), blend(p2, p3), blend(p3, p4));
            let (d, e) = (blend(a, b), blend(b, c));
            blend(d, e)
        };
        let (p1, p2) = (at(original), at(offset));
        let d = sub(p1, p2);
        if ((d[0] * d[0] + d[1] * d[1]) - half * half).abs() > tolerance * half * half {
            return false;
        }
        let weighted =
            |a: f64, b: f64, c: f64, d: f64| (b - a) * m * m + (c - b) * t * m + (d - c) * t * t;
        let (nx, ny) = (
            weighted(o1[1], o2[1], o3[1], o4[1]),
            -weighted(o1[0], o2[0], o3[0], o4[0]),
        );
        let l = nx.abs() + ny.abs();
        if l != 0.0 && (nx * (p1[1] - p2[1]) - ny * (p1[0] - p2[0])).abs() / l > tolerance * half {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod part_two_tests;

#[cfg(test)]
mod part_three_tests;
