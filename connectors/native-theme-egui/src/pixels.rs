//! Device pixels as KDE's Qt lays and draws them, for the parts the connector and the widgets
//! crate paint themselves (the ruling on scales below 1, part 2, rules CHILD and PEN; kde-more.md
//! K394 to K417). egui rounds a rectangle's edges and a clip to device pixels itself, halves up,
//! but from its `f32` product of a place and the scale, which at a scale such as 0.7 puts a tie
//! on the other side; here every rule is worked in doubles from the scale as the platform states
//! it ([`device_scale`]), and egui is handed a place already on a whole device pixel, which its
//! own rounding then leaves.

use egui::Rect;

mod whole;

pub(crate) use whole::whole_line;
pub use whole::{whole_length, whole_rect};

/// `pixels_per_point`, egui's device scale, as the double the platform states it: the shortest
/// decimal that gives back egui's `f32` (0.9, not 0.89999997615814209), which Qt holds as a
/// double. A rule of whole device pixels taken from KDE needs it: at a product such as 0.9 × 60
/// the two lie on either side of a whole device pixel.
#[must_use]
pub fn device_scale(pixels_per_point: f32) -> f64 {
    match pixels_per_point.to_string().parse::<f64>() {
        Ok(stated) => stated,
        Err(_) => f64::from(pixels_per_point),
    }
}

/// The device pixels a child widget at `start`, `length` long, covers along one axis, in logical
/// pixels from the window's origin, at `pixels_per_point` (rule CHILD, kde-more.md K409: 768 of
/// 768 readings below 1): the first `r(s × start)`, the one past the last `r(fma(s, length, s ×
/// start))`, `r(v)` being `floor(v + 0.5)`, one rounding of the fused sum. As device pixels, the
/// end not included; `None` where a value is not finite or the scale not positive.
#[must_use]
pub fn device_span(start: f32, length: f32, pixels_per_point: f32) -> Option<(f64, f64)> {
    device_span_at(
        f64::from(start),
        f64::from(length),
        device_scale(pixels_per_point),
    )
}

/// [`device_span`] at `scale`, the scale as stated ([`device_scale`]), of a child widget at
/// `start`, `length` long, in logical pixels from an origin on a whole device pixel.
#[must_use]
pub fn device_span_at(start: f64, length: f64, scale: f64) -> Option<(f64, f64)> {
    let (s, x, w) = (scale, start, length);
    if !(s.is_finite() && s > 0.0 && x.is_finite() && w.is_finite()) {
        return None;
    }
    let first = (s * x + 0.5).floor();
    let end = (s.mul_add(w, s * x) + 0.5).floor();
    Some((first, end.max(first)))
}

/// A box of whole device pixels from the window's origin, each axis from its first pixel to the
/// one past its last, at a scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeviceBox {
    /// The first column and the one past the last.
    pub x: (f64, f64),
    /// The first row and the one past the last.
    pub y: (f64, f64),
    /// The scale as stated ([`device_scale`]).
    scale: f64,
}

impl DeviceBox {
    /// The box `x` by `y` of device pixels at `pixels_per_point`.
    #[must_use]
    pub fn new(x: (f64, f64), y: (f64, f64), pixels_per_point: f32) -> Self {
        Self {
            x,
            y,
            scale: device_scale(pixels_per_point),
        }
    }

    /// The device pixels KDE's widget of `rect`'s place and size paints in and is clipped to:
    /// [`device_span`] on both axes. `None` where a value is not finite or the scale not
    /// positive.
    #[must_use]
    pub fn of_widget(rect: Rect, pixels_per_point: f32) -> Option<Self> {
        let x = device_span(rect.min.x, rect.width(), pixels_per_point)?;
        let y = device_span(rect.min.y, rect.height(), pixels_per_point)?;
        Some(Self::new(x, y, pixels_per_point))
    }

    /// The pixels both boxes hold.
    #[must_use]
    pub fn intersect(self, other: Self) -> Self {
        let cut = |a: (f64, f64), b: (f64, f64)| (a.0.max(b.0), a.1.min(b.1));
        Self {
            x: cut(self.x, other.x),
            y: cut(self.y, other.y),
            scale: self.scale,
        }
    }

    /// The box in logical pixels, each edge on its whole device pixel; `None` where it holds no
    /// pixel.
    #[must_use]
    pub fn to_rect(self) -> Option<Rect> {
        let logical = |device: f64| (device / self.scale) as f32;
        let rect = Rect::from_min_max(
            egui::pos2(logical(self.x.0), logical(self.y.0)),
            egui::pos2(logical(self.x.1), logical(self.y.1)),
        );
        (self.x.0 < self.x.1 && self.y.0 < self.y.1 && rect.is_finite()).then_some(rect)
    }
}

/// The coverage, of 255, at which Qt's thin line drawer lays a pixel its pen wholly covers, for
/// a pen `width` logical pixels wide at `scale` (as stated, [`device_scale`]): 255 scaled by
/// ⌊256 × width × scale⌋ / 256 (the clean room's composite description, section 4), as core
/// lays a `drawLine` of no length ([`native_theme::qt_thin_pen_line`]); `None` where the drawer
/// does not take the pen (`width × scale` above 1, a value not finite, a scale not above 0).
fn whole_pass(width: f64, scale: f64) -> Option<u8> {
    let pixel = native_theme::DevicePixels::new(0, 0, 0, 0);
    let flat = native_theme::QtPenCap::Flat;
    let pen = native_theme::qt_thin_pen_line(
        [0.0; 2], [0.0; 2], scale, [0.0; 2], width, flat, pixel, pixel,
    )?;
    pen.passes().first().map(|pass| pass.coverage)
}

/// A straight line a pen narrower than a device pixel draws (rule PEN, kde-more.md K252, K164,
/// K201, K239, K130, K152; the ruling on scales below 1): one device pixel thick, on the device
/// row or column `floor(s × c)` in doubles, `c` the coordinate the line is drawn at in logical
/// pixels from the window's origin (a line's row at scale 1 for Breeze's lines; the middle of
/// the logical pixel for a table's grid, K152), its colour at the coverage Qt's thin drawer
/// lays a pixel the pen wholly covers at ([`ThinPen::share`]); drawn also where no device
/// pixel's middle lies under the pen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThinPen {
    /// The line's device row or column, from the window's origin.
    pub device: f64,
    /// The share of the pen's colour drawn on it: 255 scaled by ⌊256 × width × scale⌋ / 256,
    /// of 255, as Qt's thin drawer scales a whole pass (K416: #62bcea at 0.8, where the width
    /// times the scale gives #61bbea).
    pub share: f32,
    /// The scale as stated ([`device_scale`]).
    scale: f64,
}

impl ThinPen {
    /// The pen `width` wide drawing at `c` at `pixels_per_point`, where `width × scale` is less
    /// than one device pixel; `None` where it is one or more, or not positive, or a value is not
    /// finite: a site then draws its line as it does.
    #[must_use]
    pub fn at(c: f32, width: f32, pixels_per_point: f32) -> Option<Self> {
        let product = width * pixels_per_point;
        let scale = device_scale(pixels_per_point);
        let device = (scale * f64::from(c)).floor();
        if !(product > 0.0 && product < 1.0 && device.is_finite()) {
            return None;
        }
        let coverage = whole_pass(f64::from(width), scale)?;
        Some(Self {
            device,
            share: f32::from(coverage) / f32::from(u8::MAX),
            scale,
        })
    }

    /// The device pixel the line lies on and the one past it.
    #[must_use]
    pub fn across(&self) -> (f64, f64) {
        (self.device, self.device + 1.0)
    }

    /// The device pixels from the one that holds `from` to the one that holds `to`, the first
    /// and the one past the last (an underline's ends: kde-more.md K394, first `floor(s × L)`,
    /// last `floor(s × R)`).
    #[must_use]
    pub fn along(&self, from: f32, to: f32) -> (f64, f64) {
        let first = (self.scale * f64::from(from)).floor();
        let last = (self.scale * f64::from(to)).floor().max(first);
        (first, last + 1.0)
    }

    /// `color` at the pen's share of its alpha.
    #[must_use]
    pub fn color(&self, color: egui::Color32) -> egui::Color32 {
        color.gamma_multiply(self.share)
    }
}

/// The colours of a current tab Breeze's Qt paints below scale 1 ([`qt_current_tab`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QtTabColours {
    /// The bar's fill, the ground under the tab; opaque.
    pub bar: egui::Color32,
    /// The tab's brush, under kde-breeze the window's colour.
    pub fill: egui::Color32,
    /// The tab's line.
    pub line: egui::Color32,
}

/// The selected tab whose outer bounds are `tab`, in a bar `bar` (logical pixels from the
/// window's origin, the window's own `window`), as Breeze's Qt paints its current tab below
/// scale 1 (probe G1, kde-more.md K440; the ruling on G1's pen): one antialiased rounded path,
/// its top corners `radius` less half the line round, its bottom ones square, half the line
/// `width` inside the tab's sides and top, its foot at the tab's height + s² + 1 less half the
/// line, below the tab; the brush `colours.fill` by its area to the line's centre
/// (`native_theme::qt_fill_path`), then the line `colours.line` by Qt's thin line drawer (its
/// passes, the path run anticlockwise from its top side's left end; `native_theme::qt_pen_path`),
/// each composited in Qt's 8 bits over `colours.bar`, all cut to the bar's device pixels (rule
/// CHILD, [`DeviceBox::of_widget`]), so the foot's line shows on the bar's last row where it
/// lies in it. Opaque runs of device pixels, row by row, as one mesh. `None` where the theme's
/// `raster` rule (`layout.raster_rule`) is not `QtRaster` (K249), the line is no thin pen at
/// `pixels_per_point` (1 and above), the bar's fill is not opaque, or a value cannot be laid.
#[must_use]
pub fn qt_current_tab(
    (tab, bar, window): (Rect, Rect, Rect),
    (width, radius): (f32, f32),
    colours: QtTabColours,
    (pixels_per_point, raster): (f32, Option<native_theme::RasterRule>),
) -> Option<egui::Shape> {
    use native_theme::{QtFillRule, QtPenJoin, QtPenLaid};
    if raster != Some(native_theme::RasterRule::QtRaster) || colours.bar.a() != u8::MAX {
        return None;
    }
    let s = device_scale(pixels_per_point);
    let line = f64::from(width);
    let path = current_tab_path(tab, (width, radius), s)?;
    let clip = device_pixels(DeviceBox::of_widget(bar, pixels_per_point)?);
    let device = device_pixels(DeviceBox::of_widget(window, pixels_per_point)?);
    let laid =
        native_theme::qt_pen_path(&path, s, [0.0; 2], line, QtPenJoin::default(), device, clip)?;
    let QtPenLaid::Thin(pen) = laid else {
        return None;
    };
    let brush = native_theme::qt_fill_path(&path, QtFillRule::OddEven, s, [0.0; 2], clip)?;
    let source = |c: egui::Color32| {
        let [r, g, b, a] = c.to_srgba_unmultiplied().map(|v| f32::from(v) / 255.0);
        native_theme::qt_raster_source8(native_theme::Color::new(r, g, b, a), 1.0)
    };
    let (fill, ink) = (source(colours.fill)?, source(colours.line)?);
    let ground = [colours.bar.r(), colours.bar.g(), colours.bar.b()];
    let pixel = |x: i64, y: i64| -> Option<Option<[u8; 3]>> {
        let passes = pen.at(x, y);
        let filled = match brush.at(x, y) {
            Some(cover) if cover > 0 => native_theme::qt_raster_composite(ground, fill, &[cover])?,
            _ if passes.is_empty() => return Some(None),
            _ => ground,
        };
        native_theme::qt_raster_composite(filled, ink, passes).map(Some)
    };
    let tab_box = DeviceBox::of_widget(tab, pixels_per_point)?;
    let before = |first: f64| (first as i64).saturating_sub(1);
    let columns = before(tab_box.x.0).max(clip.left)..=(tab_box.x.1 as i64).min(clip.right);
    let rows = before(tab_box.y.0).max(clip.top)..=clip.bottom;
    let mut mesh = egui::Mesh::default();
    let mut lay = |y: i64, (from, to): (i64, i64), [r, g, b]: [u8; 3]| {
        let at = |v: i64| (v as f64 / s) as f32;
        let rect = Rect::from_min_max(
            egui::pos2(at(from), at(y)),
            egui::pos2(at(to), at(y.saturating_add(1))),
        );
        mesh.add_colored_rect(rect, egui::Color32::from_rgb(r, g, b));
    };
    for y in rows {
        let mut run: Option<(i64, [u8; 3])> = None;
        for x in columns.clone() {
            let laid = pixel(x, y)?;
            match (run, laid) {
                (Some((_, colour)), Some(now)) if colour == now => {}
                (Some((from, colour)), _) => {
                    lay(y, (from, x), colour);
                    run = laid.map(|now| (x, now));
                }
                (None, _) => run = laid.map(|now| (x, now)),
            }
        }
        if let Some((from, colour)) = run {
            lay(y, (from, columns.end().saturating_add(1)), colour);
        }
    }
    Some(egui::Shape::mesh(mesh))
}

/// The path of [`qt_current_tab`] for the tab `tab` at the device scale `s`, its line `width`
/// and its outline's corner `radius`: a rounded box half the line inside the tab's sides and
/// top, its top corners `radius` less half the line round, its foot at the tab's height + s² + 1
/// less half the line, run anticlockwise from its top side's left end (probe G1: under Breeze's
/// outline radius 5.0005 and pen 1.001, `M(5.0005,0.5005) C(2.51522,0.5005) c(0.5005,2.51522)
/// c(0.5005,5.0005)`, corners 4.5 round; the ruling on the frame pen, `design-frame-pen.md` §1.2).
fn current_tab_path(
    tab: Rect,
    (width, radius): (f32, f32),
    s: f64,
) -> Option<native_theme::QtPath> {
    use native_theme::{QtBoxPath, QtPath};
    let line = f64::from(width);
    let round = (f64::from(radius) - line / 2.0).max(0.0);
    let foot = f64::from(tab.height()) + s * s + 1.0 - line / 2.0;
    QtPath::rounded_box(
        [
            f64::from(tab.left()) + line / 2.0,
            f64::from(tab.top()) + line / 2.0,
            f64::from(tab.width()) - line,
            foot - line / 2.0,
        ],
        [[round; 2], [round; 2], [0.0; 2], [0.0; 2]],
        QtBoxPath::TopAnticlockwise,
    )
}

/// The radius egui's `CornerRadius` holds for a pill (`u8::MAX`), which [`rounded_box`] takes
/// as half the box's shorter side, circular, not cut per axis.
const PILL: f32 = 255.0;

/// Where a part's line lies on the box its frame is drawn on (audit 152, K215, probe FP): `inset`
/// inside the box, the part's `stroke_inset`, half its pen where it states none (core's own
/// default, `PartStyle::stroke_inset`), and the outline's corners `radii` as stated, before egui
/// rounds them to its `u8` `CornerRadius`; a pill [`PILL`], as [`box_path`] takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FramePath {
    pub(crate) inset: f32,
    pub(crate) radii: egui::epaint::CornerRadiusF32,
}

impl FramePath {
    /// The path of `part`'s frame drawn with a pen `width` wide: its stated inset, else half the
    /// pen, and its stated corners ([`crate::corners_of`]: top left, top right, bottom right,
    /// bottom left, egui's `nw`, `ne`, `se`, `sw`). `None` where it states no corners or
    /// concentric ones, or a value is not finite.
    pub(crate) fn of(part: &native_theme::PartStyle, width: f32) -> Option<Self> {
        let half = 0.5 * width;
        let inset = part.stroke_inset.unwrap_or(half);
        let pill = |radius: f32| {
            if radius == f32::INFINITY {
                PILL
            } else {
                radius
            }
        };
        let [nw, ne, se, sw] = crate::corners_of(part)?.map(pill);
        let finite = [inset, nw, ne, se, sw].iter().all(|v| v.is_finite());
        finite.then_some(Self {
            inset,
            radii: egui::epaint::CornerRadiusF32 { nw, ne, sw, se },
        })
    }

    /// The path egui lays its own frame's line on, `StrokeKind::Inside`: half the pen `width`
    /// inside the box, its corners egui's whole `radius`.
    pub(crate) fn egui(width: f32, radius: egui::CornerRadius) -> Self {
        Self {
            inset: 0.5 * width,
            radii: radius.into(),
        }
    }
}

/// What names the part of a frame egui's own widget draws: the exact pen width (its bits), the
/// corners and the colour the atlas wrote into the compiled style for that part's frame; where
/// two parts of different paths share it, the fill under the line decides ([`FramePaths::of`]).
pub(crate) type Signature = (u32, egui::CornerRadius, egui::Color32);

/// The [`Signature`] of a line `stroke` round a box of `radius` corners.
pub(crate) fn signature(stroke: egui::Stroke, radius: egui::CornerRadius) -> Signature {
    (stroke.width.to_bits(), radius, stroke.color)
}

/// One compiled theme's frames of egui's own widgets, each by its [`Signature`] with the fill
/// egui paints under that frame as the atlas wrote it and its part's [`FramePath`]
/// (`style::frame_paths`): empty where the theme states no `layout.raster_rule` `QtRaster`.
#[derive(Clone, Debug, Default)]
pub(crate) struct FramePaths(pub(crate) Vec<(Signature, egui::Color32, FramePath)>);

impl FramePaths {
    /// The path of the part whose frame `rect` is, by its line's width, its corners and its
    /// line's colour; where entries of that line lie on different paths, by the rectangle's fill
    /// among them (audit 152b: a text field's and a list row's frame share a line under
    /// kde-breeze, not a fill). `None` where no entry is the rectangle's, or those its line and
    /// its fill keep still differ.
    pub(crate) fn of(&self, rect: &egui::epaint::RectShape) -> Option<FramePath> {
        let key = signature(rect.stroke, rect.corner_radius);
        let one_path = |mut paths: std::vec::IntoIter<FramePath>| {
            let first = paths.next()?;
            paths.all(|path| path == first).then_some(first)
        };
        let lined: Vec<(egui::Color32, FramePath)> = self
            .0
            .iter()
            .filter(|(signature, _, _)| *signature == key)
            .map(|&(_, fill, path)| (fill, path))
            .collect();
        if lined.is_empty() {
            return None;
        }
        let paths: Vec<FramePath> = lined.iter().map(|&(_, path)| path).collect();
        if let Some(path) = one_path(paths.into_iter()) {
            return Some(path);
        }
        let filled: Vec<FramePath> = lined
            .into_iter()
            .filter(|&(fill, _)| fill == rect.fill)
            .map(|(_, path)| path)
            .collect();
        one_path(filled.into_iter())
    }
}

/// `radii` cut as epaint cuts a box's corners, each to half the shorter side of `rect` on both
/// axes (epaint-0.38.0 `src/rounded_rect.rs`, `RoundedRect::new`): the corners
/// [`rounded_box`] lays where the theme states no `layout.raster_rule` `QtRaster`, which alone
/// cuts an over-long radius per axis (`native_theme::CornerRadius`).
#[must_use]
pub fn epaint_cut(
    rect: Rect,
    radii: egui::epaint::CornerRadiusF32,
) -> egui::epaint::CornerRadiusF32 {
    radii.at_most(0.5 * rect.size().min_elem())
}

/// The path a frame is drawn on, as points for egui's closed path (`PathShape`): `inset` inside
/// `rect`, each corner (`radii`, the outline's, in logical pixels) less `inset`, cut to half the
/// path's side on each axis alone, a quarter
/// ellipse where it is longer than half of one side only (`native_theme::CornerRadius`: the
/// scroll bar thumb's path 6.999 across, its corners 3.4995 across and 4.0 along), built as
/// Qt's `drawRoundedRect` builds it (`native_theme::QtPath::rounded_box`, clockwise from the top
/// side's left end) and each cubic flattened within `tolerance` points, as epaint flattens its
/// own (`TessellationOptions::bezier_tolerance`). A radius of `u8::MAX` or more is half the
/// outline's shorter side, as epaint draws a pill. `None` where a value is not finite, the
/// inset or a radius is below 0, or the path has no width or height.
#[must_use]
pub fn rounded_box(
    rect: Rect,
    radii: egui::epaint::CornerRadiusF32,
    inset: f32,
    tolerance: f32,
) -> Option<Vec<egui::Pos2>> {
    use native_theme::QtPathElement;
    if !(inset >= 0.0 && tolerance.is_finite() && tolerance > 0.0) {
        return None;
    }
    let path = box_path(rect, radii, inset)?;
    let point = |[x, y]: [f64; 2]| egui::pos2(x as f32, y as f32);
    let mut points: Vec<egui::Pos2> = Vec::new();
    for element in path.elements() {
        match *element {
            QtPathElement::MoveTo(at) | QtPathElement::LineTo(at) => points.push(point(at)),
            QtPathElement::CubicTo(c1, c2, end) => {
                let start = points.last().copied()?;
                let curve = egui::epaint::CubicBezierShape::from_points_stroke(
                    [start, point(c1), point(c2), point(end)],
                    false,
                    egui::Color32::TRANSPARENT,
                    egui::Stroke::NONE,
                );
                points.extend(curve.flatten(Some(tolerance)).into_iter().skip(1));
            }
            _ => return None,
        }
    }
    // the path's last point is its first: a closed egui path joins them itself
    if points.len() > 1 && points.first() == points.last() {
        points.pop();
    }
    points.dedup();
    (points.len() > 2).then_some(points)
}

/// The path of [`rounded_box`] in logical pixels, unflattened: `inset` inside `rect` (outside
/// it where below 0), each corner of `radii` less `inset` and cut to half the path's side on
/// each axis alone. `None` where a value is not finite, a radius is below 0, or the path has no
/// width or height.
fn box_path(
    rect: Rect,
    radii: egui::epaint::CornerRadiusF32,
    inset: f32,
) -> Option<native_theme::QtPath> {
    use native_theme::{QtBoxPath, QtPath};
    let i = f64::from(inset);
    let (w, h) = (
        f64::from(rect.width()) - 2.0 * i,
        f64::from(rect.height()) - 2.0 * i,
    );
    if !(i.is_finite() && w > 0.0 && h > 0.0) {
        return None;
    }
    let pill = 0.5 * f64::from(rect.width().min(rect.height()));
    let mut cut = [[0.0; 2]; 4];
    // Qt's order: top-left, top-right, bottom-right, bottom-left
    let order = [radii.nw, radii.ne, radii.se, radii.sw];
    for (corner, radius) in cut.iter_mut().zip(order) {
        if !(radius.is_finite() && radius >= 0.0) {
            return None;
        }
        let outline = if radius >= PILL {
            pill
        } else {
            f64::from(radius)
        };
        let r = (outline - i).max(0.0);
        *corner = [r.min(w / 2.0), r.min(h / 2.0)];
    }
    let corner = [f64::from(rect.left()) + i, f64::from(rect.top()) + i, w, h];
    QtPath::rounded_box(corner, cut, QtBoxPath::TopClockwise)
}

/// Every stroke of `shapes` thinner than a device pixel at `pixels_per_point` made one device
/// pixel wide at Qt's whole pass of its alpha ([`ThinPen::share`]; rule PEN: Qt draws a pen of at most a
/// device pixel as a thin line, a pen 1.001 wide below scale 1 too, kde-more.md K394 to K417).
/// epaint draws such a stroke, up to 0.9 device pixels, as a ridge two device pixels wide
/// (epaint 0.38.0 `src/tessellator.rs`, `stroke_path`: `thin_line`), and a line inside a
/// rectangle's edge, a point wide at 0.75, across two device rows; a stroke one device pixel
/// wide is its thick line, one row where its middle lies on a row's middle, as epaint puts a
/// line segment's and a rectangle's line inside, in the middle or outside its edge. Not as a
/// stroke width of egui's `Style`: a `Frame` lays its stroke's width around its content
/// (`Frame::total_margin`), so a widget would grow by it. The place stays egui's. A stroke whose
/// colour is a function keeps the function, its colour at the share; a stroke that draws nothing
/// (`Stroke::is_empty`) keeps its width, the one its widget is laid out by. A galley's own underlines
/// and strike-throughs, inside its shared `Galley`, are drawn as they are.
///
/// A rectangle's line, a circle's, an unrotated ellipse's and a solid line along a path or a
/// Bézier curve, which Qt draws antialiased,
/// are laid instead as Qt's thin line drawer lays them ([`qt_line`]): its passes on the line's
/// logical path in `window` (in points from its origin), each device pixel the line's colour at
/// the passes' coverage folded, over a ground the plugin does not know
/// (`native_theme::QtThinPen::coverage`), cut to the shape's clip. A line segment, which Qt
/// draws aliased (K416), stays one device pixel at the whole pass.
///
/// A rectangle's line inside its box (`StrokeKind::Inside`, a `Frame`'s) lies on its part's
/// stated path where the part is named (audit 152; K215, probe FP): at its stated stroke inset
/// with its stated corners ([`FramePath`]), where egui's own lies half the pen inside with its
/// whole radius. `carried` names the part of the top-level shapes at those indices, the pairs
/// `shadow::carrier::draw_carried` matched to a carrier (the surface and popup frames); else
/// `frames`, the tables of the pass's theme in turn, name it by its line's width, corners and
/// colour, and where those are shared by its fill ([`FramePaths::of`], a widget's frame). A
/// frame named by neither keeps egui's path.
pub(crate) fn thin_strokes(
    shapes: &mut Vec<egui::epaint::ClippedShape>,
    pixels_per_point: f32,
    (window, round_rects): (Rect, bool),
    (frames, carried): (&[&FramePaths], &[(usize, FramePath)]),
) {
    let mut laid = Vec::with_capacity(shapes.len());
    for (index, mut clipped) in shapes.drain(..).enumerate() {
        let named = carried
            .iter()
            .find(|(at, _)| *at == index)
            .map(|(_, path)| *path);
        let on = Surface {
            pixels_per_point,
            window,
            clip: clipped.clip_rect,
            round_rects,
            named,
            frames,
        };
        // a line laid on its own goes right after its shape, the shape kept where it was
        let line = qt_line(&clipped.shape, &on);
        if line.is_some() {
            hide_line(&mut clipped.shape, &on);
        } else {
            thin_shape(&mut clipped.shape, &on);
        }
        let after = line.map(|shape| egui::epaint::ClippedShape { shape, ..clipped });
        laid.push(clipped);
        laid.extend(after);
    }
    *shapes = laid;
}

/// Where [`thin_strokes`] lays a shape: the pass's scale, the window and the shape's clip, in
/// points, whether epaint rounds a rectangle to the device grid
/// (`TessellationOptions::round_rects_to_pixels`), the path of the part a carrier named for the
/// shape and the tables that name a widget's frame by its line.
struct Surface<'a> {
    pixels_per_point: f32,
    window: Rect,
    clip: Rect,
    round_rects: bool,
    named: Option<FramePath>,
    frames: &'a [&'a FramePaths],
}

/// [`thin_strokes`] of one shape, the shapes it holds included.
fn thin_shape(shape: &mut egui::Shape, on: &Surface<'_>) {
    if let Some(line) = qt_line(shape, on) {
        let mut kept = std::mem::replace(shape, egui::Shape::Noop);
        hide_line(&mut kept, on);
        *shape = egui::Shape::Vec(vec![kept, line]);
        return;
    }
    let ppp = on.pixels_per_point;
    match shape {
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                thin_shape(shape, on);
            }
        }
        egui::Shape::Circle(circle) => thin_stroke(&mut circle.stroke, ppp),
        egui::Shape::Ellipse(ellipse) => thin_stroke(&mut ellipse.stroke, ppp),
        egui::Shape::LineSegment { stroke, .. } => thin_stroke(stroke, ppp),
        egui::Shape::Path(path) => thin_path_stroke(&mut path.stroke, ppp),
        egui::Shape::Band(band) => thin_stroke(&mut band.stroke, ppp),
        egui::Shape::Rect(rect) => thin_stroke(&mut rect.stroke, ppp),
        egui::Shape::Text(text) => thin_stroke(&mut text.underline, ppp),
        egui::Shape::QuadraticBezier(curve) => thin_path_stroke(&mut curve.stroke, ppp),
        egui::Shape::CubicBezier(curve) => thin_path_stroke(&mut curve.stroke, ppp),
        egui::Shape::Noop
        | egui::Shape::Mesh(_)
        | egui::Shape::Callback(_)
        | egui::Shape::Clear(_) => {}
    }
}

/// A thin line of `shape` as Qt's thin line drawer lays it, one mesh of device pixels
/// ([`thin_strokes`]): a rectangle's line on its centre line (half the width inside the
/// rectangle, on its edge or half the width outside it, by its stroke kind), its corners per
/// axis as Qt cuts them ([`box_path`]); a line inside the rectangle whose part `on` names on
/// that part's stated path instead ([`FramePath`]: the carrier's part, else the part the
/// tables name by the line's width, corners and colour, and its fill where those are shared); a
/// circle's and an unrotated
/// ellipse's half the width outside its radius, where epaint lays it, on Qt's ellipse (`QtPath::ellipse`); a solid line
/// in the middle of a path's points, closed where the path is; a solid line in the middle of a
/// Bézier curve, on the curve itself as Qt cuts a cubic (`QtPath::cubic_to`, `quad_to`), not on
/// epaint's flattening of it. `None` for every other shape, a rotated ellipse, a line not thinner than a device pixel at the scale or empty,
/// a rotated or blurred rectangle, a path's line whose colour is a function or which lies off
/// its middle, a clip outside the window, and where the core lays nothing.
fn qt_line(shape: &egui::Shape, on: &Surface<'_>) -> Option<egui::Shape> {
    use native_theme::QtPath;
    let (path, stroke) = match shape {
        egui::Shape::Rect(rect) => {
            if rect.blur_width != 0.0
                || rect.angle != 0.0
                || rect.brush.is_some()
                || rect.stroke.is_empty()
                || !thin(rect.stroke.width, on)
            {
                return None;
            }
            // a frame whose part is named lies on the part's stated path (audit 152)
            let named = match rect.stroke_kind {
                egui::StrokeKind::Inside => on
                    .named
                    .or_else(|| on.frames.iter().find_map(|table| table.of(rect))),
                egui::StrokeKind::Middle | egui::StrokeKind::Outside => None,
            };
            let half = 0.5 * rect.stroke.width;
            let path = match named {
                Some(stated) => box_path(rect.rect, stated.radii, stated.inset)?,
                None => {
                    let inset = match rect.stroke_kind {
                        egui::StrokeKind::Inside => half,
                        egui::StrokeKind::Middle => 0.0,
                        egui::StrokeKind::Outside => -half,
                    };
                    box_path(rect.rect, rect.corner_radius.into(), inset)?
                }
            };
            (path, rect.stroke)
        }
        egui::Shape::Circle(circle) => {
            if circle.stroke.is_empty() || !thin(circle.stroke.width, on) {
                return None;
            }
            let r = f64::from(circle.radius) + 0.5 * f64::from(circle.stroke.width);
            let [x, y] = [f64::from(circle.center.x), f64::from(circle.center.y)];
            (
                QtPath::ellipse([x - r, y - r, 2.0 * r, 2.0 * r])?,
                circle.stroke,
            )
        }
        egui::Shape::Ellipse(ellipse) => {
            if ellipse.angle != 0.0 || ellipse.stroke.is_empty() || !thin(ellipse.stroke.width, on)
            {
                return None;
            }
            // epaint strokes an ellipse outside its radii (`tessellate_ellipse`)
            let half = 0.5 * f64::from(ellipse.stroke.width);
            let (a, b) = (
                f64::from(ellipse.radius.x) + half,
                f64::from(ellipse.radius.y) + half,
            );
            let [x, y] = xy(ellipse.center);
            (
                QtPath::ellipse([x - a, y - b, 2.0 * a, 2.0 * b])?,
                ellipse.stroke,
            )
        }
        egui::Shape::Path(laid) => {
            let stroke = solid_middle(&laid.stroke, on)?;
            let (first, rest) = laid.points.split_first()?;
            let mut path = QtPath::new();
            path.move_to(xy(*first));
            for at in rest {
                path.line_to(xy(*at));
            }
            if laid.closed {
                path.line_to(xy(*first));
            }
            (path, stroke)
        }
        egui::Shape::CubicBezier(curve) => {
            let stroke = solid_middle(&curve.stroke, on)?;
            let [start, c1, c2, end] = curve.points;
            let mut path = QtPath::new();
            path.move_to(xy(start));
            path.cubic_to(xy(c1), xy(c2), xy(end));
            if curve.closed {
                path.line_to(xy(start));
            }
            (path, stroke)
        }
        egui::Shape::QuadraticBezier(curve) => {
            let stroke = solid_middle(&curve.stroke, on)?;
            let [start, control, end] = curve.points;
            let mut path = QtPath::new();
            path.move_to(xy(start));
            path.quad_to(xy(control), xy(end));
            if curve.closed {
                path.line_to(xy(start));
            }
            (path, stroke)
        }
        _ => return None,
    };
    qt_thin_mesh(&path, stroke, on)
}

/// `p` as the core's point.
fn xy(p: egui::Pos2) -> [f64; 2] {
    [f64::from(p.x), f64::from(p.y)]
}

/// A path's line as a plain stroke where [`qt_line`] lays it: of one colour, in the middle of
/// the path's points, thinner than a device pixel on `on` and drawing something.
fn solid_middle(stroke: &egui::epaint::PathStroke, on: &Surface<'_>) -> Option<egui::Stroke> {
    let egui::epaint::ColorMode::Solid(color) = stroke.color else {
        return None;
    };
    (!stroke.is_empty() && stroke.kind == egui::StrokeKind::Middle && thin(stroke.width, on))
        .then(|| egui::Stroke::new(stroke.width, color))
}

/// The line of a frame on Qt's path ([`rounded_box`]'s, `inset` inside `rect`, its corners
/// `radii`), `line`, laid on `painter` as Qt's thin line drawer lays it along the path's own
/// cubics, where the theme states `layout.raster_rule` `QtRaster` and the line is thinner than
/// a device pixel (`thin_strokes`); `None` otherwise, where the producer strokes
/// [`rounded_box`]'s points, whose curves egui has flattened.
#[must_use]
pub fn qt_box_line(
    painter: &egui::Painter,
    (rect, radii): (Rect, egui::epaint::CornerRadiusF32),
    inset: f32,
    line: egui::Stroke,
) -> Option<egui::Shape> {
    let ctx = painter.ctx();
    if crate::mapping::installed_raster(ctx) != Some(native_theme::RasterRule::QtRaster) {
        return None;
    }
    // the caller passes the inset itself: no part is named here
    let on = Surface {
        pixels_per_point: ctx.pixels_per_point(),
        window: ctx.viewport_rect(),
        clip: painter.clip_rect(),
        round_rects: ctx.tessellation_options(|o| o.round_rects_to_pixels),
        named: None,
        frames: &[],
    };
    if line.is_empty() || !thin(line.width, &on) {
        return None;
    }
    qt_thin_mesh(&box_path(rect, radii, inset)?, line, &on)
}

/// The thin pen `stroke` along `path` (logical pixels from the window's origin) laid as one mesh
/// of device pixels, each the stroke's colour at the coverage the drawer's passes fold to there
/// (`native_theme::QtThinPen::coverage`); `None` where the stroke is not thinner than a device
/// pixel at the scale, the clip lies outside the window or the core lays nothing.
fn qt_thin_mesh(
    path: &native_theme::QtPath,
    stroke: egui::Stroke,
    on: &Surface<'_>,
) -> Option<egui::Shape> {
    let ppp = on.pixels_per_point;
    if !thin(stroke.width, on) {
        return None;
    }
    let s = device_scale(ppp);
    let device = device_pixels(DeviceBox::of_widget(on.window, ppp)?);
    let visible = on.clip.intersect(on.window);
    if !visible.is_positive() {
        return None;
    }
    let clip = device_pixels(DeviceBox::of_widget(visible, ppp)?);
    let pen = native_theme::qt_thin_pen_path(
        path,
        s,
        [0.0; 2],
        f64::from(stroke.width),
        native_theme::QtPenCap::Square,
        device,
        clip,
    )?;
    let at = |v: i64| (v as f64 / s) as f32;
    let mut mesh = egui::Mesh::default();
    for (x, y, _) in pen.pixels() {
        let coverage = pen.coverage(x, y);
        if coverage == 0 {
            continue;
        }
        let rect = Rect::from_min_max(
            egui::pos2(at(x), at(y)),
            egui::pos2(at(x.saturating_add(1)), at(y.saturating_add(1))),
        );
        let share = f32::from(coverage) / f32::from(u8::MAX);
        mesh.add_colored_rect(rect, stroke.color.gamma_multiply(share));
    }
    Some(egui::Shape::mesh(mesh))
}

/// Whether a line `width` wide is thinner than a device pixel on `on` and draws something.
fn thin(width: f32, on: &Surface<'_>) -> bool {
    let product = width * on.pixels_per_point;
    product > 0.0 && product < 1.0
}

/// A box of device pixels as the core's inclusive pixels: its first column and row and its
/// last.
fn device_pixels(b: DeviceBox) -> native_theme::DevicePixels {
    let last = |past: f64| (past as i64).saturating_sub(1);
    native_theme::DevicePixels::new(b.x.0 as i64, b.y.0 as i64, last(b.x.1), last(b.y.1))
}

/// The line of a shape [`qt_line`] lays taken out, the fill left where epaint lays it under the
/// line. A circle's, an ellipse's, a path's and a curve's line is made transparent, its width
/// kept, which epaint takes
/// out of the fill as the line takes it (epaint 0.38.0 `stroke_and_fill_path`: a transparent
/// line's width subtracted from the path; a circle's line lies outside its radius). A rectangle
/// becomes [`rect_fill`]: epaint turns a rectangle's transparent line into none and fills it to
/// the line's outer edge.
fn hide_line(shape: &mut egui::Shape, on: &Surface<'_>) {
    match shape {
        egui::Shape::Rect(rect) => *shape = rect_fill(rect, on),
        egui::Shape::Circle(circle) => circle.stroke.color = egui::Color32::TRANSPARENT,
        egui::Shape::Ellipse(ellipse) => ellipse.stroke.color = egui::Color32::TRANSPARENT,
        egui::Shape::Path(path) => {
            path.stroke.color = egui::epaint::ColorMode::Solid(egui::Color32::TRANSPARENT);
        }
        egui::Shape::CubicBezier(curve) => {
            curve.stroke.color = egui::epaint::ColorMode::Solid(egui::Color32::TRANSPARENT);
        }
        egui::Shape::QuadraticBezier(curve) => {
            curve.stroke.color = egui::epaint::ColorMode::Solid(egui::Color32::TRANSPARENT);
        }
        _ => {}
    }
}

/// The fill epaint lays under `rect`'s line, without the line: the path along the line's outer
/// edge as epaint's `tessellate_rect` builds it (epaint 0.38.0 `src/tessellator.rs`: the
/// rectangle rounded to the device grid by its stroke kind, a line thinner than a device pixel
/// in the middle on the pixels' centres; grown to the line's outer edge; each rounded corner
/// grown as much, by its `extra_cr_tweak` 0.4 and to at least the line's width and its
/// `min_inside_cr` 0.1), closed, with the line transparent at its width laid inside it, which
/// `stroke_and_fill_path` takes out of the fill. `on`'s `round_rects` is the context's
/// `TessellationOptions::round_rects_to_pixels`, which the shape's own setting overrides.
fn rect_fill(rect: &egui::epaint::RectShape, on: &Surface<'_>) -> egui::Shape {
    use egui::emath::GuiRounding as _;
    use egui::epaint::{CornerRadiusF32, PathShape, PathStroke, RoundedRect, StrokeKind};
    let width = rect.stroke.width;
    let ppp = on.pixels_per_point;
    let mut outer = rect.rect;
    if rect.round_to_pixels.unwrap_or(on.round_rects) {
        outer = match rect.stroke_kind {
            StrokeKind::Middle => outer.round_to_pixel_center(ppp),
            StrokeKind::Inside | StrokeKind::Outside => outer.round_to_pixels(ppp),
        };
    }
    let grown = match rect.stroke_kind {
        StrokeKind::Inside => 0.0,
        StrokeKind::Middle => 0.5 * width,
        StrokeKind::Outside => width,
    };
    outer = outer.expand(grown);
    let own = CornerRadiusF32::from(rect.corner_radius);
    let corner = |radius: f32| {
        if radius == 0.0 {
            0.0
        } else {
            (radius + grown + EPAINT_CORNER_TWEAK).max(width + EPAINT_MIN_INSIDE_CORNER)
        }
    };
    let corners = CornerRadiusF32 {
        nw: corner(own.nw),
        ne: corner(own.ne),
        sw: corner(own.sw),
        se: corner(own.se),
    };
    let mut points = Vec::new();
    egui::epaint::tessellator::path::rounded_rectangle(
        &mut points,
        RoundedRect::new(outer, corners),
    );
    egui::Shape::Path(PathShape {
        points,
        closed: true,
        fill: rect.fill,
        stroke: PathStroke {
            width,
            color: egui::epaint::ColorMode::Solid(egui::Color32::TRANSPARENT),
            kind: StrokeKind::Inside,
        },
    })
}

/// epaint's `extra_cr_tweak` in `tessellate_rect` (epaint 0.38.0 `src/tessellator.rs`): what a
/// rounded corner of a rectangle's outer edge grows by.
pub(crate) const EPAINT_CORNER_TWEAK: f32 = 0.4;

/// epaint's `min_inside_cr` in `tessellate_rect` (epaint 0.38.0 `src/tessellator.rs`): the least
/// inner radius of a rounded corner under a line.
pub(crate) const EPAINT_MIN_INSIDE_CORNER: f32 = 0.1;

/// The width one device pixel is at `pixels_per_point`, and the share of the colour a stroke
/// `width` wide keeps on it, Qt's whole pass ([`ThinPen::share`]), where `width` is thinner
/// than a device pixel and not empty.
fn one_device_pixel(width: f32, pixels_per_point: f32) -> Option<(f32, f32)> {
    let pen = ThinPen::at(0.0, width, pixels_per_point)?;
    Some((1.0 / pixels_per_point, pen.share))
}

fn thin_stroke(stroke: &mut egui::Stroke, pixels_per_point: f32) {
    if stroke.is_empty() {
        return;
    }
    if let Some((width, share)) = one_device_pixel(stroke.width, pixels_per_point) {
        *stroke = egui::Stroke::new(width, stroke.color.gamma_multiply(share));
    }
}

fn thin_path_stroke(stroke: &mut egui::epaint::PathStroke, pixels_per_point: f32) {
    let Some((width, share)) =
        one_device_pixel(stroke.width, pixels_per_point).filter(|_| !stroke.is_empty())
    else {
        return;
    };
    stroke.width = width;
    stroke.color = match &stroke.color {
        egui::epaint::ColorMode::Solid(color) => {
            egui::epaint::ColorMode::Solid(color.gamma_multiply(share))
        }
        egui::epaint::ColorMode::UV(color) => {
            let color = std::sync::Arc::clone(color);
            egui::epaint::ColorMode::UV(std::sync::Arc::new(move |rect, at| {
                color(rect, at).gamma_multiply(share)
            }))
        }
    };
}

/// The thin line `stroke` of a frame `rect` laid on `path`, as [`thin_strokes`] lays a named
/// frame's line, at `ppp` in `window`, cut to `clip`: the mesh a test expects.
#[cfg(test)]
pub(crate) fn line_on(
    rect: Rect,
    path: FramePath,
    stroke: egui::Stroke,
    (ppp, window, clip): (f32, Rect, Rect),
) -> Option<egui::Shape> {
    let on = Surface {
        pixels_per_point: ppp,
        window,
        clip,
        round_rects: true,
        named: None,
        frames: &[],
    };
    qt_thin_mesh(&box_path(rect, path.radii, path.inset)?, stroke, &on)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;

    /// The device pixel a logical place `v` falls on at `ppp`, as egui's own rounding of a
    /// rectangle's edge has it: its `f32` product, halves up.
    fn egui_rounds(v: f32, ppp: f32) -> f32 {
        use egui::emath::GuiRounding as _;
        (v.round_to_pixels(ppp) * ppp).round()
    }

    /// CHILD's first pixel in doubles from the stated 0.7 against egui's `f32` product: they
    /// part on 36 of the whole places below 2,000 (45, 85, 165, ...), where the `f32` product
    /// lies under the tie; and the box hands egui edges its own rounding leaves where they are.
    #[test]
    fn a_span_is_worked_in_doubles_from_the_stated_scale() {
        let ppp = 0.7_f32;
        let mut parted = Vec::new();
        for c in 0_u16..2000 {
            let c = f32::from(c);
            let (first, _) = device_span(c, 1.0, ppp).unwrap();
            assert_eq!(first, (0.7 * f64::from(c) + 0.5).floor(), "{c}");
            if f64::from(egui_rounds(c, ppp)) != first {
                parted.push(c);
            }
            let widget = Rect::from_min_size(egui::pos2(c, c), egui::vec2(1.0, 1.0));
            let laid = DeviceBox::of_widget(widget, ppp).unwrap().to_rect();
            if let Some(laid) = laid {
                assert_eq!(f64::from(egui_rounds(laid.min.x, ppp)), first, "{c}");
                assert_eq!(f64::from(egui_rounds(laid.min.y, ppp)), first, "{c}");
            }
        }
        assert_eq!(parted.len(), 36, "{parted:?}");
        assert_eq!(parted[..3], [45.0, 85.0, 165.0]);
    }

    /// CHILD's far edge is one rounding of the fused sum: 0.7 × 12 + 0.7 × 13 is 17.5 summed in
    /// doubles and 17.499999999999996 fused, so a widget 13 wide at 12 ends before device 17
    /// (kde-more.md K409, the 0.7 tie); one 22 high at 50 ends at 65 at 0.9 and 54 at 0.75.
    #[test]
    fn a_spans_far_edge_rounds_the_fused_sum_once() {
        assert_eq!(device_span(12.0, 13.0, 0.7), Some((8.0, 17.0)));
        assert_eq!(device_span(50.0, 22.0, 0.9), Some((45.0, 65.0)));
        assert_eq!(device_span(50.0, 22.0, 0.75), Some((38.0, 54.0)));
        assert_eq!(device_span(0.0, 22.0, 0.75), Some((0.0, 17.0)));
        assert_eq!(device_span(0.0, 22.0, f32::NAN), None);
    }

    /// PEN's row from the stated scale: c 10 is 9 at 0.9 and 7 at 0.7, c 60 is 54 at 0.9, where
    /// the `f32` scale widened to a double gives 8, 6 and 53; K164's c 26 is 19 at 0.75 and 13
    /// at 0.5, at a share of the scale; a pen of a device pixel or more is none.
    #[test]
    fn a_thin_pen_lies_on_the_floor_of_the_stated_product() {
        let row = |c: f32, ppp: f32| ThinPen::at(c, 1.0, ppp).map(|pen| pen.device);
        assert_eq!(row(10.0, 0.9), Some(9.0));
        assert_eq!(row(10.0, 0.7), Some(7.0));
        assert_eq!(row(60.0, 0.9), Some(54.0));
        assert_eq!((f64::from(0.9_f32) * 10.0).floor(), 8.0);
        assert_eq!((f64::from(0.7_f32) * 10.0).floor(), 6.0);
        assert_eq!((f64::from(0.9_f32) * 60.0).floor(), 53.0);
        assert_eq!(row(26.0, 0.75), Some(19.0));
        assert_eq!(row(26.0, 0.5), Some(13.0));
        assert_eq!(
            ThinPen::at(26.0, 1.0, 0.75).map(|pen| pen.share),
            Some(191.0 / 255.0)
        );
        assert_eq!(row(26.0, 1.0), None);
        assert_eq!(ThinPen::at(26.0, 2.0, 0.5), None);
        // K164-cont's ends, L 26 and R 54: 19..40 at 0.75, 13..27 at 0.5
        let ends = |ppp: f32| ThinPen::at(26.0, 1.0, ppp).unwrap().along(26.0, 54.0);
        assert_eq!(ends(0.75), (19.0, 41.0));
        assert_eq!(ends(0.5), (13.0, 28.0));
    }

    /// Probe G1's recorded path (K440, `out_g1_rec_light_x0.4.txt`, the current tab 255 by 32 at
    /// 0.4): under Breeze's outline radius 5.0005 and pen 1.001 its corners are 4.5 round,
    /// `M(5.0005,0.5005) C(2.51522,0.5005) c(0.5005,2.51522) c(0.5005,5.0005) L(0.5005,32.6595)
    /// L(254.5,32.6595) L(254.5,5.0005) C(254.5,2.51522) c(252.485,0.5005) c(250,0.5005)`
    /// (the recording's six figures).
    #[test]
    fn the_current_tabs_path_is_g1s_recorded_one() {
        use native_theme::QtPathElement::{CubicTo, LineTo, MoveTo};
        let tab = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(255.0, 32.0));
        let path = current_tab_path(tab, (1.001, 5.0005), 0.4).unwrap();
        let recorded = [
            MoveTo([5.0005, 0.5005]),
            CubicTo([2.51522, 0.5005], [0.5005, 2.51522], [0.5005, 5.0005]),
            LineTo([0.5005, 32.6595]),
            LineTo([254.5, 32.6595]),
            LineTo([254.5, 5.0005]),
            CubicTo([254.5, 2.51522], [252.485, 0.5005], [250.0, 0.5005]),
            LineTo([5.0005, 0.5005]),
        ];
        let points = |e: &native_theme::QtPathElement| match *e {
            MoveTo(p) | LineTo(p) => vec![p],
            CubicTo(a, b, c) => vec![a, b, c],
            _ => Vec::new(),
        };
        let laid = path.elements();
        assert_eq!(laid.len(), recorded.len(), "{laid:?}");
        for (laid, recorded) in laid.iter().zip(&recorded) {
            assert_eq!(
                std::mem::discriminant(laid),
                std::mem::discriminant(recorded)
            );
            for (a, b) in points(laid).iter().zip(points(recorded)) {
                // the recording prints six significant figures: half a unit of the sixth, and
                // the `f32` the widths come in as
                let near = |a: f64, b: f64| {
                    let unit = 10f64.powi(b.abs().log10().floor() as i32 - 5);
                    (a - b).abs() <= 0.5 * unit + 1e-6
                };
                assert!(
                    near(a[0], b[0]) && near(a[1], b[1]),
                    "{laid:?} against {recorded:?}"
                );
            }
        }
    }

    /// Probe G1 (K440; the ruling on G1's pen, 2.2): the current tab's foot on the bar's last
    /// device row below 1, Breeze's line #c6c8c9 (dark #4c4e51) 1.001 wide over its brush, the
    /// window's #eff0f1 (dark #202326), the tab at y 50: at 0.4 with a tab and a bar 32 high
    /// (13.5 pt) row 32 is #e8eaea (dark #272a2d); at 0.3 with a tab 34 high in a bar 33 high
    /// (14 pt) row 24 is #eeefef, which the bar's height in place of the tab's gets wrong; at 0.6
    /// (13.5 pt, the bar's end at 49.2) row 49 is not laid.
    #[test]
    fn the_current_tabs_foot_below_one_is_qts_thin_pen() {
        let rgb = |v: u32| {
            let [r, g, b] = [16, 8, 0].map(|shift| (v >> shift & 0xff) as u8);
            egui::Color32::from_rgb(r, g, b)
        };
        let window = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(480.0, 240.0));
        let laid = |at: f32, (tab_h, bar_h): (f32, f32), (line, fill): (u32, u32)| {
            let ppp = (at, Some(native_theme::RasterRule::QtRaster));
            let tab = Rect::from_min_size(egui::pos2(10.0, 50.0), egui::vec2(100.0, tab_h));
            let bar = Rect::from_min_size(egui::pos2(0.0, 50.0), egui::vec2(480.0, bar_h));
            let colours = QtTabColours {
                bar: rgb(fill),
                fill: rgb(fill),
                line: rgb(line),
            };
            let shape = qt_current_tab((tab, bar, window), (1.001, 5.0), colours, ppp).unwrap();
            let egui::Shape::Mesh(mesh) = shape else {
                panic!("a mesh");
            };
            mesh
        };
        // the colour the mesh lays on device pixel (x, y), none where it lays nothing
        let at = |mesh: &egui::Mesh, ppp: f32, (x, y): (f32, f32)| {
            let middle = egui::pos2((x + 0.5) / ppp, (y + 0.5) / ppp);
            mesh.vertices.chunks(4).find_map(|quad| {
                let rect = Rect::from_two_pos(quad[0].pos, quad[3].pos);
                rect.contains(middle).then_some(quad[0].color)
            })
        };
        let middle = 60.0 * 0.4;
        let light = laid(0.4, (32.0, 32.0), (0xc6c8c9, 0xeff0f1));
        assert_eq!(
            at(&light, 0.4, (middle, 32.0)),
            Some(rgb(0xe8eaea)),
            "0.4 light"
        );
        let dark = laid(0.4, (32.0, 32.0), (0x4c4e51, 0x202326));
        assert_eq!(
            at(&dark, 0.4, (middle, 32.0)),
            Some(rgb(0x272a2d)),
            "0.4 dark"
        );
        let tall = laid(0.3, (34.0, 33.0), (0xc6c8c9, 0xeff0f1));
        assert_eq!(
            at(&tall, 0.3, (60.0 * 0.3, 24.0)),
            Some(rgb(0xeeefef)),
            "0.3"
        );
        assert_eq!(
            at(&tall, 0.3, (60.0 * 0.3, 25.0)),
            None,
            "0.3: past the bar"
        );
        let cut = laid(0.6, (32.0, 32.0), (0xc6c8c9, 0xeff0f1));
        assert_eq!(at(&cut, 0.6, (60.0 * 0.6, 49.0)), None, "0.6: row 49");
        assert!(at(&cut, 0.6, (60.0 * 0.6, 48.0)).is_some(), "0.6: row 48");
        // K249's path is the theme's `layout.raster_rule`: none where it states no rule
        let tab = Rect::from_min_size(egui::pos2(10.0, 50.0), egui::vec2(100.0, 32.0));
        let bar = Rect::from_min_size(egui::pos2(0.0, 50.0), egui::vec2(480.0, 32.0));
        let colours = QtTabColours {
            bar: rgb(0xeff0f1),
            fill: rgb(0xeff0f1),
            line: rgb(0xc6c8c9),
        };
        let unstated = qt_current_tab((tab, bar, window), (1.001, 5.0), colours, (0.4, None));
        assert!(unstated.is_none(), "{unstated:?}");
    }

    /// K416: the expander's focus line, #3daee9 by a pen 1 wide over #eff0f1, is #62bcea at 0.8
    /// and #4fb4ea at 0.9, Qt's whole passes of 203 and 229 laid at once (egui's blend: the
    /// source's premultiplied channels plus the ground's times what the source leaves).
    #[test]
    fn a_thin_pens_line_is_k416s_colour() {
        let (line, ground) = (
            egui::Color32::from_rgb(0x3d, 0xae, 0xe9),
            egui::Color32::from_rgb(0xef, 0xf0, 0xf1),
        );
        let over = |source: egui::Color32| {
            let leave = 1.0 - f32::from(source.a()) / 255.0;
            let mix = |s: u8, g: u8| (f32::from(s) + f32::from(g) * leave).round() as u8;
            egui::Color32::from_rgb(
                mix(source.r(), ground.r()),
                mix(source.g(), ground.g()),
                mix(source.b(), ground.b()),
            )
        };
        for (ppp, coverage, want) in [(0.8, 203_u8, 0x62bcea_u32), (0.9, 229, 0x4fb4ea)] {
            let pen = ThinPen::at(57.0, 1.0, ppp).unwrap();
            assert_eq!(pen.share, f32::from(coverage) / 255.0, "{ppp}");
            let [r, g, b] = [16, 8, 0].map(|shift| (want >> shift & 0xff) as u8);
            assert_eq!(
                over(pen.color(line)),
                egui::Color32::from_rgb(r, g, b),
                "{ppp}"
            );
        }
    }

    /// A stroke thinner than a device pixel, in a nested shape too, is one device pixel at its
    /// share of the alpha; one a device pixel wide or more, and one that draws nothing, stay as
    /// they are; a path's colour function gives its colour at the share.
    #[test]
    fn a_stroke_thinner_than_a_device_pixel_is_one_device_pixel_at_its_share() -> Result<(), String>
    {
        let black = egui::Color32::BLACK;
        let rect = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(10.0, 10.0));
        let line =
            |width: f32, color| egui::Shape::line_segment([rect.min, rect.max], (width, color));
        let uv = egui::Shape::Path(egui::epaint::PathShape {
            points: vec![rect.min, rect.max],
            closed: false,
            fill: egui::Color32::TRANSPARENT,
            stroke: egui::epaint::PathStroke::new_uv(1.0, move |_, _| black),
        });
        let mut shapes: Vec<egui::epaint::ClippedShape> = [
            egui::Shape::Vec(vec![line(1.0, black)]),
            line(2.0, black),
            line(1.0, egui::Color32::TRANSPARENT),
            egui::Shape::rect_stroke(rect, 0.0, (0.5, black), egui::StrokeKind::Inside),
            uv,
        ]
        .into_iter()
        .map(|shape| egui::epaint::ClippedShape {
            clip_rect: rect,
            shape,
            transform_after_tessellation: Default::default(),
        })
        .collect();
        thin_strokes(&mut shapes, 0.75, (rect, true), (&[], &[]));
        // Qt's whole pass at 0.75: ⌊255 × 192 / 256⌋ = 191 for a pen of 1
        let quarter = black.gamma_multiply(191.0 / 255.0);
        let segment = |shape: &egui::Shape| match shape {
            egui::Shape::LineSegment { stroke, .. } => Some(*stroke),
            _ => None,
        };
        let [nested, wide, empty, boxed, boxed_line, path] = &shapes[..] else {
            return Err("six shapes: the rectangle's line after it".into());
        };
        let egui::Shape::Vec(nested) = &nested.shape else {
            panic!("a nested shape");
        };
        assert_eq!(
            nested.iter().map(segment).collect::<Vec<_>>(),
            [Some(egui::Stroke::new(1.0 / 0.75, quarter))]
        );
        assert_eq!(segment(&wide.shape), Some(egui::Stroke::new(2.0, black)));
        assert_eq!(
            segment(&empty.shape),
            Some(egui::Stroke::new(1.0, egui::Color32::TRANSPARENT))
        );
        let (egui::Shape::Path(boxed), egui::Shape::Mesh(_)) = (&boxed.shape, &boxed_line.shape)
        else {
            return Err("a rectangle's fill and its line's mesh".into());
        };
        assert_eq!(boxed_line.clip_rect, rect);
        assert_eq!(boxed.stroke.width, 0.5);
        assert_eq!(
            boxed.stroke.color,
            egui::epaint::ColorMode::Solid(egui::Color32::TRANSPARENT)
        );
        let egui::Shape::Path(path) = &path.shape else {
            panic!("a path");
        };
        assert_eq!(path.stroke.width, 1.0 / 0.75);
        let egui::epaint::ColorMode::UV(color) = &path.stroke.color else {
            panic!("a colour function");
        };
        assert_eq!(color(rect, rect.min), quarter);
        Ok(())
    }

    /// A filled rectangle whose thin line the plugin lays keeps its fill where epaint lays it
    /// under the line: the fill's opaque vertices span the same box as before the line was
    /// taken out, for each stroke kind, square and rounded, at 0.75 (kde-breeze's 1.001 pen)
    /// and 0.85 (review AD M2: a rectangle's transparent line was filled to its outer edge).
    #[test]
    fn a_rectangle_s_fill_stays_where_epaint_lays_it_under_its_thin_line() -> Result<(), String> {
        let fill = egui::Color32::from_rgb(0xef, 0xf0, 0xf1);
        let line = egui::Color32::from_rgb(0x3d, 0xae, 0xe9);
        let window = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        let frame = Rect::from_min_size(egui::pos2(10.3, 12.6), egui::vec2(40.0, 21.0));
        // the box the opaque fill's vertices span
        let filled = |shape: egui::Shape, ppp: f32| -> Result<Rect, String> {
            let mut tessellator = egui::epaint::Tessellator::new(
                ppp,
                egui::epaint::TessellationOptions::default(),
                [1, 1],
                Vec::new(),
            );
            let mut mesh = egui::Mesh::default();
            tessellator.tessellate_shape(shape, &mut mesh);
            let points: Vec<egui::Pos2> = mesh
                .vertices
                .iter()
                .filter(|v| v.color == fill)
                .map(|v| v.pos)
                .collect();
            (!points.is_empty())
                .then(|| Rect::from_points(&points))
                .ok_or_else(|| "no opaque fill".to_owned())
        };
        for ppp in [0.75, 0.85] {
            for kind in [
                egui::StrokeKind::Inside,
                egui::StrokeKind::Middle,
                egui::StrokeKind::Outside,
            ] {
                for radius in [0.0, 4.0] {
                    let at = format!("{ppp} {kind:?} {radius}");
                    let shape = egui::Shape::Rect(egui::epaint::RectShape::new(
                        frame,
                        radius,
                        fill,
                        (1.001, line),
                        kind,
                    ));
                    let before = filled(shape.clone(), ppp).map_err(|e| format!("{at}: {e}"))?;
                    let mut shapes = vec![egui::epaint::ClippedShape {
                        clip_rect: window,
                        shape,
                        transform_after_tessellation: Default::default(),
                    }];
                    thin_strokes(&mut shapes, ppp, (window, true), (&[], &[]));
                    let [kept, _] = &shapes[..] else {
                        return Err(format!("{at}: the fill and the line"));
                    };
                    let after =
                        filled(kept.shape.clone(), ppp).map_err(|e| format!("{at}: {e}"))?;
                    let off = (before.min - after.min)
                        .abs()
                        .max_elem()
                        .max((before.max - after.max).abs().max_elem());
                    assert!(off < 1e-3, "{at}: {after:?}, before {before:?}");
                }
            }
        }
        Ok(())
    }

    /// An ellipse's and a Bézier curve's thin line, below 1, are the thin line drawer's passes
    /// on Qt's own path, the ellipse's half the width outside its radii as epaint lays it, the
    /// curve's on its cubic, not one device pixel at the whole pass nor egui's flattening; the
    /// shape's own line is made transparent (limits, 2026-12-23: a thin line along a path).
    #[test]
    fn an_ellipse_s_and_a_curve_s_thin_lines_are_qt_s_passes() -> Result<(), String> {
        use native_theme::QtPath;
        let white = egui::Color32::WHITE;
        let window = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(60.0, 40.0));
        let stroke = egui::Stroke::new(1.0, white);
        let ellipse = egui::Shape::Ellipse(egui::epaint::EllipseShape::stroke(
            egui::pos2(20.0, 15.0),
            egui::vec2(10.0, 6.0),
            stroke,
        ));
        let ellipse_path = QtPath::ellipse([9.5, 8.5, 21.0, 13.0]).ok_or("ellipse")?;
        let points = [
            egui::pos2(5.0, 30.0),
            egui::pos2(15.0, 5.0),
            egui::pos2(35.0, 5.0),
            egui::pos2(45.0, 30.0),
        ];
        let curve = egui::Shape::CubicBezier(egui::epaint::CubicBezierShape::from_points_stroke(
            points,
            false,
            egui::Color32::TRANSPARENT,
            stroke,
        ));
        let mut curve_path = QtPath::new();
        curve_path.move_to([5.0, 30.0]);
        curve_path.cubic_to([15.0, 5.0], [35.0, 5.0], [45.0, 30.0]);
        let device = device_pixels(DeviceBox::of_widget(window, 0.8).ok_or("window")?);
        for (name, shape, path) in [
            ("ellipse", ellipse, &ellipse_path),
            ("curve", curve, &curve_path),
        ] {
            let mut shapes = vec![egui::epaint::ClippedShape {
                clip_rect: window,
                shape,
                transform_after_tessellation: Default::default(),
            }];
            thin_strokes(&mut shapes, 0.8, (window, true), (&[], &[]));
            let [kept, line] = &shapes[..] else {
                return Err(format!("{name}: the shape and its line"));
            };
            let hidden = match &kept.shape {
                egui::Shape::Ellipse(e) => e.stroke.color == egui::Color32::TRANSPARENT,
                egui::Shape::CubicBezier(c) => {
                    c.stroke.color == egui::epaint::ColorMode::Solid(egui::Color32::TRANSPARENT)
                }
                _ => false,
            };
            assert!(hidden, "{name}: its own line made transparent");
            let egui::Shape::Mesh(mesh) = &line.shape else {
                return Err(format!("{name}: the line's mesh"));
            };
            let pen = native_theme::qt_thin_pen_path(
                path,
                device_scale(0.8),
                [0.0; 2],
                1.0,
                native_theme::QtPenCap::Square,
                device,
                device,
            )
            .ok_or("the core's passes")?;
            let want = pen
                .pixels()
                .filter(|&(x, y, _)| pen.coverage(x, y) > 0)
                .count();
            assert!(want > 0, "{name}: the core lays pixels");
            assert_eq!(
                mesh.vertices.len(),
                4 * want,
                "{name}: one rectangle a pixel"
            );
        }
        Ok(())
    }

    /// A rounded box's thin line ([`qt_box_line`], the scroll bar's thumb) is the thin line
    /// drawer's passes on Qt's own path of the box, its cubics, at 0.75 under kde-breeze (which
    /// states `QtRaster`): each device pixel the core covers is one rectangle of the mesh, none
    /// else; at 1, where the line is a whole device pixel, and under adwaita (no `QtRaster`),
    /// none.
    #[test]
    fn a_rounded_box_s_thin_line_is_qt_s_passes_on_its_path() -> Result<(), String> {
        use native_theme::Preset;
        let white = egui::Color32::WHITE;
        let rect = Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(40.0, 20.0));
        let radii = egui::epaint::CornerRadiusF32::same(5.0);
        let (inset, line) = (0.5, egui::Stroke::new(1.0, white));
        let laid = |preset: Preset, ppp: f32| -> Result<(Option<egui::Shape>, Rect), String> {
            let ctx = egui::Context::default();
            crate::install_tests::preset_atlas(preset)
                .map_err(|e| format!("{e:?}"))?
                .install(&ctx);
            ctx.set_pixels_per_point(ppp);
            let mut got = (None, Rect::NOTHING);
            for _ in 0..2 {
                let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                    let painter = ui.painter().clone();
                    got = (
                        qt_box_line(&painter, (rect, radii), inset, line),
                        painter.clip_rect(),
                    );
                });
                out.textures_delta.clear();
            }
            Ok(got)
        };
        let ppp = 0.75;
        let (shape, clip) = laid(Preset::KdeBreeze, ppp)?;
        let Some(egui::Shape::Mesh(mesh)) = shape else {
            return Err(format!("no mesh: {shape:?}"));
        };
        let window = clip;
        let device = device_pixels(DeviceBox::of_widget(window, ppp).ok_or("window")?);
        let path = box_path(rect, radii, inset).ok_or("the box's path")?;
        let pen = native_theme::qt_thin_pen_path(
            &path,
            device_scale(ppp),
            [0.0; 2],
            1.0,
            native_theme::QtPenCap::Square,
            device,
            device,
        )
        .ok_or("the core's passes")?;
        let mut want: Vec<(i64, i64)> = pen
            .pixels()
            .filter(|&(x, y, _)| pen.coverage(x, y) > 0)
            .map(|(x, y, _)| (x, y))
            .collect();
        let mut got: Vec<(i64, i64)> = mesh
            .vertices
            .chunks(4)
            .filter_map(|quad| {
                let min = quad.iter().map(|v| v.pos).reduce(|a, b| a.min(b))?;
                let at = |v: f32| (v * ppp).round() as i64;
                Some((at(min.x), at(min.y)))
            })
            .collect();
        want.sort_unstable();
        got.sort_unstable();
        assert!(!want.is_empty(), "the core lays pixels");
        assert_eq!(got, want, "the mesh's pixels are the core's");
        assert!(
            laid(Preset::KdeBreeze, 1.0)?.0.is_none(),
            "at 1 the line is whole"
        );
        assert!(
            laid(Preset::Adwaita, ppp)?.0.is_none(),
            "adwaita states no QtRaster"
        );
        Ok(())
    }

    /// A rectangle's thin line, an antialiased frame's in Qt, is the thin line drawer's passes
    /// on its centre line (the ruling on G1's pen, 2.3): at 0.8 a frame 1 wide inside the
    /// window's left edge lays its left side over two device columns, column 0 at
    /// ⌊204 × 228 / 256⌋ = 181 of the pass as at K162's left edge, and every pixel is the line's
    /// colour at the coverage the core folds there, cut to the clip.
    #[test]
    fn a_frame_s_thin_line_is_qt_s_passes_over_two_pixels() -> Result<(), String> {
        let white = egui::Color32::WHITE;
        let window = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(40.0, 30.0));
        let frame = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(20.0, 10.0));
        let clip = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(30.0, 5.0));
        let mut shapes = vec![egui::epaint::ClippedShape {
            clip_rect: clip,
            shape: egui::Shape::rect_stroke(frame, 0.0, (1.0, white), egui::StrokeKind::Inside),
            transform_after_tessellation: Default::default(),
        }];
        thin_strokes(&mut shapes, 0.8, (window, true), (&[], &[]));
        let [_, line] = &shapes[..] else {
            return Err("a rectangle and its line".into());
        };
        let egui::Shape::Mesh(mesh) = &line.shape else {
            return Err("the line's mesh".into());
        };
        let device = device_pixels(DeviceBox::of_widget(window, 0.8).ok_or("window")?);
        let cut = device_pixels(DeviceBox::of_widget(clip, 0.8).ok_or("clip")?);
        let pen = native_theme::qt_thin_pen_box(
            [0.5, 0.5, 19.0, 9.0],
            [[0.0; 2]; 4],
            native_theme::QtBoxPath::TopClockwise,
            device_scale(0.8),
            [0.0; 2],
            1.0,
            device,
            cut,
        )
        .ok_or("the core's passes")?;
        let want: Vec<(i64, i64, u8)> = pen
            .pixels()
            .map(|(x, y, _)| (x, y, pen.coverage(x, y)))
            .filter(|&(_, _, c)| c > 0)
            .collect();
        let alpha = |x: i64, y: i64| want.iter().find(|p| (p.0, p.1) == (x, y)).map(|p| p.2);
        assert_eq!(alpha(0, 2), Some(181), "column 0 at K162's pass");
        // the right side, 19.5 in, over columns 15 and 16: f and 255 − f of the whole pass,
        // ⌊255 × 204 / 256⌋ = 203
        let right = (alpha(15, 2), alpha(16, 2));
        assert!(
            matches!(right, (Some(a), Some(b)) if u16::from(a) + u16::from(b) == 203),
            "the right side over two columns: {right:?}"
        );
        assert!(want.iter().all(|p| p.1 <= cut.bottom), "cut to the clip");
        // each pixel one quad of four vertices, the line's colour at its coverage
        let got: Vec<(i64, i64, u8)> = mesh
            .vertices
            .chunks(4)
            .filter_map(|quad| {
                let min = quad.first()?.pos;
                let x = (f64::from(min.x) * device_scale(0.8)).round() as i64;
                let y = (f64::from(min.y) * device_scale(0.8)).round() as i64;
                Some((x, y, quad.first()?.color.a()))
            })
            .collect();
        let shares: Vec<(i64, i64, u8)> = want
            .iter()
            .map(|&(x, y, c)| (x, y, white.gamma_multiply(f32::from(c) / 255.0).a()))
            .collect();
        assert_eq!(got, shares);
        Ok(())
    }

    /// The scroll bar thumb's path (probe FP2, H4 (a)): 0.5005 inside the 8 px handle, 6.999
    /// across, its corners 4.5005 less the inset cut across the bar to 3.4995 and kept at 4.0
    /// along it; a pill's radius is half the shorter side, circular; a path that has no room or
    /// a radius below 0 is none.
    #[test]
    fn a_frame_s_corners_are_cut_per_axis() -> Result<(), String> {
        use egui::epaint::CornerRadiusF32 as Radii;
        let near = |a: egui::Pos2, b: egui::Pos2| (a - b).length() < 1e-4;
        let handle = Rect::from_min_size(egui::pos2(206.0, 10.0), egui::vec2(8.0, 40.0));
        let points = rounded_box(handle, Radii::same(4.5005), 0.5005, 0.1).ok_or("no path")?;
        let bounds = Rect::from_points(&points);
        assert!(
            near(bounds.min, egui::pos2(206.5005, 10.5005)),
            "{bounds:?}"
        );
        assert!(
            near(bounds.max, egui::pos2(213.4995, 49.4995)),
            "{bounds:?}"
        );
        // the top's middle, the left side's ends: 3.4995 across, 4.0 along
        for at in [(210.0, 10.5005), (206.5005, 14.5005), (206.5005, 45.4995)] {
            let at = egui::pos2(at.0, at.1);
            assert!(points.iter().any(|p| near(*p, at)), "{at:?} in {points:?}");
        }
        // no point of the left side above 4.0 along the bar: the corner is an ellipse
        let left: Vec<_> = points
            .iter()
            .filter(|p| (p.x - 206.5005).abs() < 1e-4)
            .collect();
        assert!(
            left.iter()
                .all(|p| p.y >= 14.5005 - 1e-4 && p.y <= 45.4995 + 1e-4),
            "{left:?}"
        );
        let pill = rounded_box(handle, Radii::same(255.0), 0.0, 0.1).ok_or("no pill")?;
        let top = pill
            .iter()
            .filter(|p| (p.y - 14.0).abs() < 1e-4 && p.x < 210.0);
        assert!(top.count() > 0, "the left side starts 4 down: {pill:?}");
        assert_eq!(rounded_box(handle, Radii::same(4.0), 4.0, 0.1), None);
        let negative = Radii {
            ne: -1.0,
            ..Radii::same(4.0)
        };
        assert_eq!(rounded_box(handle, negative, 0.5, 0.1), None);
        assert_eq!(rounded_box(handle, Radii::same(4.0), f32::NAN, 0.1), None);
        Ok(())
    }

    /// The window the frame tests lay their boxes in, from the origin, 64 points square.
    fn frame_window() -> Rect {
        Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(64.0, 64.0))
    }

    /// A box 20 by 16 points whose corner stands `i` and `j` 32nds of a point (egui's
    /// `GUI_ROUNDING`) right of and below (8, 8).
    fn frame_box(i: u8, j: u8) -> Rect {
        let corner = egui::pos2(8.0 + f32::from(i) / 32.0, 8.0 + f32::from(j) / 32.0);
        Rect::from_min_size(corner, egui::vec2(20.0, 16.0))
    }

    /// The thin line [`thin_strokes`] lays at `ppp` for the frame egui draws on `rect` with the
    /// signature's width, corners and colour and with `fill` (`Frame::paint`: a `RectShape`,
    /// `Inside`), with `frames` naming its part.
    fn laid_through(
        rect: Rect,
        ((bits, radius, color), fill): (Signature, egui::Color32),
        ppp: f32,
        frames: &[&FramePaths],
    ) -> Option<egui::Shape> {
        let stroke = egui::Stroke::new(f32::from_bits(bits), color);
        let shape =
            egui::epaint::RectShape::new(rect, radius, fill, stroke, egui::StrokeKind::Inside);
        let mut shapes = vec![egui::epaint::ClippedShape {
            clip_rect: frame_window(),
            shape: egui::Shape::Rect(shape),
            transform_after_tessellation: Default::default(),
        }];
        thin_strokes(&mut shapes, ppp, (frame_window(), true), (frames, &[]));
        match &shapes[..] {
            [_, line] => Some(line.shape.clone()),
            _ => None,
        }
    }

    /// Audit 152b (`reviews/design-audit-152b.md`, section 5): [`FramePaths::of`] names a frame
    /// by its line, and by its fill only where entries of that line lie on different paths. A
    /// line one entry holds is named whatever the fill; a line two entries hold on one path is
    /// named whatever the fill; a line on two paths is named by the fill; a line and a fill on
    /// two paths, or a line no entry holds, are not named. egui's named colours are plain keys.
    #[test]
    fn a_shared_line_is_told_apart_by_its_fill() {
        use egui::Color32 as C;
        let one = FramePath::egui(1.0, egui::CornerRadius::same(5));
        let two = FramePath { inset: 0.25, ..one };
        let line = |color: C| signature(egui::Stroke::new(1.0, color), egui::CornerRadius::same(5));
        let table = FramePaths(vec![
            (line(C::RED), C::WHITE, one),
            (line(C::GREEN), C::WHITE, one),
            (line(C::GREEN), C::BLACK, one),
            (line(C::BLUE), C::WHITE, one),
            (line(C::BLUE), C::BLACK, two),
            (line(C::YELLOW), C::WHITE, one),
            (line(C::YELLOW), C::WHITE, two),
        ]);
        let frame = |color: C, fill: C| {
            egui::epaint::RectShape::new(
                Rect::from_min_size(egui::pos2(8.0, 8.0), egui::vec2(40.0, 20.0)),
                egui::CornerRadius::same(5),
                fill,
                egui::Stroke::new(1.0, color),
                egui::StrokeKind::Inside,
            )
        };
        assert_eq!(table.of(&frame(C::RED, C::GRAY)), Some(one), "one entry");
        assert_eq!(table.of(&frame(C::GREEN, C::GRAY)), Some(one), "one path");
        assert_eq!(
            table.of(&frame(C::BLUE, C::WHITE)),
            Some(one),
            "by the fill"
        );
        assert_eq!(
            table.of(&frame(C::BLUE, C::BLACK)),
            Some(two),
            "by the fill"
        );
        assert_eq!(
            table.of(&frame(C::BLUE, C::GRAY)),
            None,
            "no fill of the line"
        );
        assert_eq!(
            table.of(&frame(C::YELLOW, C::WHITE)),
            None,
            "line and fill shared"
        );
        assert_eq!(table.of(&frame(C::BROWN, C::WHITE)), None, "no entry");
    }

    /// The kinds of frame egui's own widgets draw under kde-breeze, from the compiled tables of
    /// both schemes and window states: each signature and fill once, with its part's path and
    /// the table that holds it.
    #[allow(clippy::type_complexity, reason = "a test's list of tuples")]
    fn kde_kinds(
        atlas: &crate::ThemeAtlas,
    ) -> Vec<(Signature, egui::Color32, FramePath, FramePaths)> {
        let mut kinds: Vec<(Signature, egui::Color32, FramePath, FramePaths)> = Vec::new();
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            for active in [true, false] {
                let table = &atlas.scheme_in(theme, active).frame_paths;
                for &(signature, fill, path) in &table.0 {
                    if !kinds
                        .iter()
                        .any(|(s, f, _, _)| *s == signature && *f == fill)
                    {
                        kinds.push((signature, fill, path, table.clone()));
                    }
                }
            }
        }
        kinds
    }

    /// Audit 152 (kde-more.md K215, probe FP), per kind: below scale 1 under kde-breeze, the
    /// thin line of a frame egui's own widget draws, named by the table of the scheme's
    /// compiled styles, lies on its part's stated path, its stated stroke inset and its stated
    /// corners, not on egui's half the pen inside with egui's whole radius. For each kind and at
    /// 0.75 and 0.5, the first box corner, at a 32nd of a point through one period of the device
    /// grid, where the two paths lay different pixels: there the line is the stated path's and
    /// differs from egui's, which a frame no table names keeps. A kind whose path is egui's own,
    /// or whose paths lay the same pixels throughout, is checked at (8, 8). Break check: without
    /// the lookup in [`qt_line`] the named line is egui's and the test fails.
    #[test]
    fn below_one_a_named_frame_lies_on_its_part_s_stated_path() -> Result<(), String> {
        let atlas = crate::install_tests::preset_atlas(native_theme::Preset::KdeBreeze)
            .map_err(|e| format!("{e:?}"))?;
        let kinds = kde_kinds(&atlas);
        assert!(!kinds.is_empty(), "kde-breeze names its frames");
        let window = frame_window();
        let mut differed = 0_u32;
        for (signature, fill, path, table) in &kinds {
            let (bits, radius, color) = *signature;
            let stroke = egui::Stroke::new(f32::from_bits(bits), color);
            let own = FramePath::egui(stroke.width, radius);
            for (ppp, steps) in [(0.75_f32, 128_u8), (0.5, 64)] {
                let on = (ppp, window, window);
                let found = if *path == own {
                    None
                } else {
                    (0..steps)
                        .flat_map(|i| (0..steps).map(move |j| frame_box(i, j)))
                        .find(|&rect| {
                            line_on(rect, *path, stroke, on) != line_on(rect, own, stroke, on)
                        })
                };
                let rect = match found {
                    Some(rect) => rect,
                    None => frame_box(0, 0),
                };
                let at = format!("{signature:?} on {path:?} at {ppp}, {rect:?}");
                let stated = line_on(rect, *path, stroke, on);
                assert!(stated.is_some(), "{at}: a thin line");
                let named = laid_through(rect, (*signature, *fill), ppp, &[table]);
                assert_eq!(named, stated, "{at}: named, on the stated path");
                let bare = laid_through(rect, (*signature, *fill), ppp, &[]);
                assert_eq!(
                    bare,
                    line_on(rect, own, stroke, on),
                    "{at}: unnamed, egui's"
                );
                if found.is_some() {
                    assert_ne!(named, bare, "{at}");
                    differed += 1;
                }
            }
        }
        assert!(
            differed > 0,
            "no kind's stated path lays other pixels than egui's at 0.75 or 0.5: {kinds:?}"
        );
        Ok(())
    }

    /// Audit 152's closing evidence (`reviews/design-audit-152.md`, section 5, test 1): for each
    /// kind of frame egui's own widgets draw under kde-breeze ([`kde_kinds`]), at 0.75 and 0.5,
    /// the box's corner at every 32nd of a point through a whole period of the device grid on
    /// both axes (4 points at 0.75, 2 at 0.5): the line [`thin_strokes`] lays for the frame egui
    /// draws, its `u8` radius and its stroke as written, `Inside`, named by the table, is Qt's
    /// thin pen on the part's stated path, pixel for pixel and coverage for coverage. A box that
    /// differs is listed. Run by hand (`--run-ignored only`) at the close-out.
    #[test]
    #[ignore = "audit 152's sweep, run by hand at the close-out"]
    fn below_one_every_named_frame_lies_on_its_stated_path_through_a_period() -> Result<(), String>
    {
        let atlas = crate::install_tests::preset_atlas(native_theme::Preset::KdeBreeze)
            .map_err(|e| format!("{e:?}"))?;
        let kinds = kde_kinds(&atlas);
        assert!(!kinds.is_empty(), "kde-breeze names its frames");
        let window = frame_window();
        let mut differ = Vec::new();
        let mut compared = 0_u32;
        for (signature, fill, path, table) in &kinds {
            let (bits, _, color) = *signature;
            let stroke = egui::Stroke::new(f32::from_bits(bits), color);
            for (ppp, steps) in [(0.75_f32, 128_u8), (0.5, 64)] {
                for i in 0..steps {
                    for j in 0..steps {
                        let rect = frame_box(i, j);
                        compared += 1;
                        let stated = line_on(rect, *path, stroke, (ppp, window, window));
                        if stated.is_none()
                            || laid_through(rect, (*signature, *fill), ppp, &[table]) != stated
                        {
                            differ.push((*signature, ppp, rect.min));
                        }
                    }
                }
            }
        }
        println!(
            "audit 152: {} kinds, {compared} boxes, {} differ",
            kinds.len(),
            differ.len()
        );
        assert!(
            differ.is_empty(),
            "{} of {compared} boxes differ (signature, scale, corner); the first 20: {:?}",
            differ.len(),
            differ.iter().take(20).collect::<Vec<_>>()
        );
        Ok(())
    }
}
