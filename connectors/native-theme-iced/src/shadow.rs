//! A part's shadows as plain quads on the screen's pixels (spec I1).
//!
//! A `ShadowLayer` of the model is CSS's box shadow (CSS Backgrounds and
//! Borders Module Level 3, W3C Candidate Recommendation Draft, 11 March
//! 2024): §6.1.1 for its shape (the part's box grown by the spread, the
//! corner radii grown by it, a growth larger than a radius first multiplied
//! by `1 + (r - 1)³` where `r` is the radius over the growth, a shrunk
//! radius floored at zero), §6.1.2 for its blur (a Gaussian whose standard
//! deviation is half the blur) and §4.5 for radii that do not fit their box.
//! Each pixel's value is the layer's mean over the pixel's square, the
//! formula `tools/test-fixtures/src/shadow.rs` states and the tests compare
//! with: along one axis in closed form (the Gaussian's integrals through
//! `erfc`), across a rounded corner the rows of the corner's square summed
//! by Gauss–Legendre quadrature. The layers are laid over each other into
//! one colour and one alpha per pixel (front to back as the model lists
//! them, composited from the back), rounded to steps of 1/255, and the
//! part's box is cut out of an outer layer, an inner one clipped to it.
//!
//! The cells are computed once per corner radii, layers, scale and the
//! box's place between two physical pixels, as a nine-slice: four corner
//! patches and, between them, four straight strips, each a profile of one
//! row or column that any size of the box stretches. A cell of a strip
//! depends only on its distance from its edge, so the strips are exact for
//! every size whose strips are at least one pixel long. A box too small for
//! that is computed whole for its own size. Equal neighbours are joined into
//! rectangles, each drawn as one quad.
//!
//! A pixel the box's edge crosses is drawn under the fill so that, once
//! the fill's own anti-aliasing lays it over the pixel, the pixel holds the
//! fill and the outer layers mixed by the areas they cover in it, as S §4
//! has no shadow under the box ([`Grid::of`]). An inner layer leaves it
//! clear.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::sync::Arc;

use native_theme::{
    DevicePixels, QtBoxPath, QtFillRule, QtPath, QtPathCoverage, QtPenJoin, QtPenLaid, QtRectCall,
    qt_fill_path, qt_fill_rect, qt_pen_path, qt_raster_composite, qt_raster_source8,
};

/// How far from a pixel, in standard deviations of the blur, the formula
/// still looks: the Gaussian's share beyond is `Φ(−5)`, 2.9e-7, far below
/// one step of 255.
pub(crate) const REACH: f64 = 5.0;

/// The standard deviation below which a corner is summed between the
/// pixel's own edges, as the reference sums it, and not on rows shared by
/// all pixels: there the integrand has the pixel's hard edges. Shared rows
/// were measured within 1.44e-5 (0.0037 of a step) of the reference's
/// coverage at blurs from 0.03 to 4.2 at scales 1, 1.25 and 2, either side
/// of a blur of 0.05 (a standard deviation of 0.025) included
/// (`blurs_on_each_side_of_fine_meet_the_reference`).
const FINE: f64 = 0.025;

/// The most the cache holds, in bytes, and the most one shadow's cells may
/// take ([`TooLarge`]).
const CACHE_BOUND: usize = 8 * 1024 * 1024;

/// Whether cells taking `bytes` fit [`CACHE_BOUND`], the most one shadow's
/// cells may take: the bound a part's cells composited as one picture are
/// held to too.
pub(crate) fn fits_cells(bytes: usize) -> bool {
    bytes <= CACHE_BOUND
}

mod curve;
mod formed;

pub(crate) use formed::{Formed, Shade, draw_formed};

/// The steps per pixel of the grid a box's edges are put on before they
/// are floored and keyed ([`draw`]): an `f32` place times an `f32` scale
/// carries noise of up to some 1e-4 of a pixel at 2000 logical px (0.1 of
/// a step), which split one place between two pixels into a key for each
/// place and floored 199 of 2000 whole places at 1.3 one pixel short. Up
/// to 2000 px a place then keeps one key at 1.2 and 1.3; past it, a place
/// that lies within the noise of a half step takes two. Rounding moves an
/// edge by half a step at the most, 1/2048 of a pixel, which moves no hard
/// edge of alpha 0.8 by more than 0.1 of a colour step.
const GRID: f64 = 1024.0;

/// A cell's colour: red, green, blue (sRGB) and straight alpha, in bytes.
pub(crate) type Rgba = [u8; 4];

/// A cell nothing is drawn in.
pub(crate) const CLEAR: Rgba = [0; 4];

/// A shape's two runs along one axis, each from where to where
/// ([`Shape::runs`]).
type Runs = [(f64, f64); 2];

/// One shadow, in physical pixels, as the model's `ShadowLayer` states it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Layer {
    pub offset_x: f64,
    pub offset_y: f64,
    /// Twice the Gaussian's standard deviation.
    pub blur: f64,
    pub spread: f64,
    /// Red, green, blue (sRGB) and straight alpha, each from 0 to 1.
    pub color: [f64; 4],
    pub inset: bool,
}

/// A box with rounded corners by its edges, in physical pixels; its radii
/// top left, top right, bottom right, bottom left, each corner a circle's
/// or, where `continuous`, the continuous curve's ([`curve`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shape {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub radii: [f64; 4],
    pub continuous: bool,
}

/// A rectangle of cells of one colour, in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cells {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub rgba: Rgba,
}

/// Where a pixel lies against the part's box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// Wholly outside the box (it may touch its edge).
    Outside,
    /// The box's edge crosses it.
    Edge,
    /// Wholly inside the box.
    Inside,
}

/// What [`draw`] did not draw: the shadow's canvas or its corners' tables
/// would take more than [`CACHE_BOUND`] bytes, counted before anything is
/// allocated, or a slanting gradient's would ([`draw_formed`]), at any size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TooLarge;

/// What a part lays over its outer shadows at its box's edge.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Over {
    /// The fill's alpha, and how far in from the edge it ends, in physical
    /// pixels; `None` where there is none.
    pub fill: Option<(f64, f64)>,
    /// The alpha of the line along the inside of the edge, at least one
    /// physical pixel wide; `None` where there is none.
    pub line: Option<f64>,
}

impl Over {
    /// The share of what lies under the part that still shows in a pixel
    /// the box covers by `c`, at a straight edge: the renderer lays the
    /// fill over it by the share of the pixel the fill covers, then the
    /// line by the box's.
    fn open(&self, c: f64) -> f64 {
        let mut open = 1.0;
        if let Some((alpha, inset)) = self.fill {
            open *= 1.0 - alpha * (c - inset).max(0.0);
        }
        if let Some(alpha) = self.line {
            open *= 1.0 - alpha * c;
        }
        open
    }

    /// Its numbers as bits, onto `key`, after what it has of them.
    fn push(&self, key: &mut Vec<u64>) {
        let has = u64::from(self.fill.is_some()) | u64::from(self.line.is_some()) << 1;
        key.push(has);
        let fill = self
            .fill
            .into_iter()
            .flat_map(|(alpha, inset)| [alpha, inset]);
        key.extend(fill.chain(self.line).map(f64::to_bits));
    }
}

/// The cells of the shadows `layers` (front to back) of the box `part`,
/// each rectangle handed to `emit`, under what the part lays `over` them.
/// `part`, `layers` and `over` are finite, the blurs, radii and lengths not
/// negative and the colours and alphas within 0 to 1.
///
/// The box's edges are first put on a grid of [`GRID`] per pixel, so that
/// boxes whose edges lie at the same place between two pixels, but for
/// the noise of the numbers that place them, share their cells.
///
/// # Errors
///
/// [`TooLarge`] where the cells would take more than [`CACHE_BOUND`]
/// bytes: nothing is drawn.
pub(crate) fn draw(
    part: &Shape,
    layers: &[Layer],
    over: Over,
    mut emit: impl FnMut(&Cells),
) -> Result<(), TooLarge> {
    if layers.is_empty() {
        return Ok(());
    }
    let edges = [part.left, part.top, part.right, part.bottom].map(on_grid);
    let floors = edges.map(f64::floor);
    let [left, top, right, bottom] = edges;
    let phases = [
        left - floors[0],
        top - floors[1],
        right - floors[2],
        bottom - floors[3],
    ];
    // `as` saturates a box that far out, which is not drawn anyway.
    let anchors = floors.map(|floor| floor as i32);
    let [fl, ft, fr, fb] = anchors;
    let nine = cut_lines(phases, part.radii, part.continuous, layers).filter(|[cl, ct, cr, cb]| {
        fl.saturating_add(*cl) < fr.saturating_add(*cr)
            && ft.saturating_add(*ct) < fb.saturating_add(*cb)
    });
    let mut key = Vec::with_capacity(layers.len().saturating_add(2).saturating_mul(9));
    let slices = match nine {
        Some(cuts) => {
            key.push(0);
            key.extend(phases.map(f64::to_bits));
            key.extend(part.radii.map(f64::to_bits));
            key.push(u64::from(part.continuous));
            let needs = curve_needs(phases, part, layers);
            let real = (fr.saturating_sub(fl), fb.saturating_sub(ft));
            let far = far_edges(cuts, real, needs);
            key.extend([far.0, far.1].map(|v| u64::from(v.unsigned_abs())));
            over.push(&mut key);
            push_layers(&mut key, layers);
            cached(key, || nine_slice(phases, part, layers, over, (cuts, far)))
        }
        None => {
            let own = Shape {
                left: phases[0],
                top: phases[1],
                right: right - floors[0],
                bottom: bottom - floors[1],
                ..*part
            };
            key.push(1);
            key.extend([own.left, own.top, own.right, own.bottom].map(f64::to_bits));
            key.extend(part.radii.map(f64::to_bits));
            key.push(u64::from(part.continuous));
            over.push(&mut key);
            push_layers(&mut key, layers);
            cached(key, || whole(&own, layers, over))
        }
    };
    slices.ok_or(TooLarge)?.lay_out(anchors, &mut emit);
    Ok(())
}

/// A shape a part draws itself, in physical pixels: `shape` less `hole`,
/// in `rgba` (straight, each 0 to 1); where `qt` says so, laid as Qt's
/// raster engine lays that drawing, `shape` then only the reach of what it
/// lays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pass {
    pub shape: Shape,
    pub hole: Option<Shape>,
    pub rgba: [f64; 4],
    pub qt: Option<Qt>,
}

/// A drawing Qt 6.12.1's raster engine lays along the path of a box with
/// rounded corners ([`native_theme::QtPath::rounded_box`] in
/// `drawRoundedRect`'s order) at `scale` physical pixels per logical one,
/// its box in physical pixels: the coverages core gives for it in place of
/// a shape's area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Qt {
    /// The brush on the path ([`native_theme::qt_fill_path`], odd-even).
    Fill { path: Shape, scale: f64 },
    /// A pen `width` logical pixels wide along the path
    /// ([`native_theme::qt_pen_path`]): its joins mitred at `QPen`'s limit
    /// 2 where `mitre`, so that a square corner is whole, else bevelled, as
    /// `QPen`'s default join.
    Pen {
        path: Shape,
        scale: f64,
        width: f64,
        mitre: bool,
    },
}

impl Qt {
    /// The path's box.
    fn path(&self) -> &Shape {
        match self {
            Self::Fill { path, .. } | Self::Pen { path, .. } => path,
        }
    }

    /// The same drawing along `path`.
    fn along(self, path: Shape) -> Self {
        match self {
            Self::Fill { scale, .. } => Self::Fill { path, scale },
            Self::Pen {
                scale,
                width,
                mitre,
                ..
            } => Self::Pen {
                path,
                scale,
                width,
                mitre,
            },
        }
    }

    /// Each number as its bits, onto `key`, the path's right and bottom
    /// edges less `width` and `height`.
    fn push(&self, key: &mut Vec<u64>, width: f64, height: f64) {
        let path = self.path();
        let (kind, scale, pen, mitre) = match self {
            Self::Fill { scale, .. } => (1, *scale, 0.0, false),
            Self::Pen {
                scale,
                width,
                mitre,
                ..
            } => (2, *scale, *width, *mitre),
        };
        key.push(kind);
        key.extend(
            [
                path.left,
                path.top,
                path.right - width,
                path.bottom - height,
                scale,
                pen,
            ]
            .map(f64::to_bits),
        );
        key.extend(path.radii.map(f64::to_bits));
        key.push(u64::from(mitre));
    }

    /// What core lays for it over the pixels `clip`; `None` where core
    /// gives nothing (a path it does not take). Core is handed the path in
    /// logical pixels and the scale, as Qt flattens a curve on its logical
    /// points (probe P22: the button's corners at 1.5 to 2 drawn from the
    /// physical path 5 and 6 steps off Qt's, from the logical one none),
    /// each edge the logical place whose product with the scale is the
    /// physical one where there is such a place. A brush on a box with no
    /// rounded corner takes Qt's rectangle route ([`qt_fill_rect`]), as
    /// `drawRect`, `fillRect` and `drawRoundedRect` with a radius of 0 lay
    /// it under Breeze's antialiased painter, not a path's.
    fn laid(&self, clip: DevicePixels) -> Option<QtCover> {
        let path = self.path();
        let scale = match self {
            Self::Fill { scale, .. } | Self::Pen { scale, .. } => *scale,
        };
        let [left, top, right, bottom] =
            [path.left, path.top, path.right, path.bottom].map(|v| logical(v, scale));
        let rect = [left, top, span(left, right), span(top, bottom)];
        if matches!(self, Self::Fill { .. }) && path.radii == [0.0; 4] {
            return qt_fill_rect(rect, QtRectCall::DrawRect, scale, [0.0, 0.0], true, clip)
                .map(QtCover::Fill);
        }
        // Each radius cut to half the side it rounds on its own axis, as
        // `drawRoundedRect` cuts it (`native_theme::CornerRadius`: Breeze's
        // scroll bar thumb 3.4995 across and 4.0 along the bar).
        let [_, _, wide, high] = rect;
        let line = QtPath::rounded_box(
            rect,
            path.radii.map(|radius| {
                [
                    (radius / scale).min(wide / 2.0),
                    (radius / scale).min(high / 2.0),
                ]
            }),
            QtBoxPath::TopClockwise,
        )?;
        match self {
            Self::Fill { .. } => {
                qt_fill_path(&line, QtFillRule::OddEven, scale, [0.0, 0.0], clip).map(QtCover::Fill)
            }
            Self::Pen { width, mitre, .. } => {
                let join = if *mitre {
                    QtPenJoin::Miter(2.0)
                } else {
                    QtPenJoin::Bevel
                };
                // A device wider than the clip, so that no line of the pen
                // is cut where the window's edge would not cut it.
                let device = DevicePixels::new(
                    clip.left.saturating_sub(4),
                    clip.top.saturating_sub(4),
                    clip.right.saturating_add(4),
                    clip.bottom.saturating_add(4),
                );
                qt_pen_path(&line, scale, [0.0, 0.0], *width, join, device, clip).map(QtCover::Pen)
            }
        }
    }
}

/// The logical place of the physical `device` at `scale`: of the quotient
/// and its two neighbours the one whose product with `scale` is `device`,
/// so that a physical edge on one of Qt's 1/64 steps stays on it; the
/// quotient where none is.
fn logical(device: f64, scale: f64) -> f64 {
    let quotient = device / scale;
    [quotient, quotient.next_down(), quotient.next_up()]
        .into_iter()
        .find(|place| place * scale == device)
        .unwrap_or(quotient)
}

/// The length from `from` to `to` that `from` plus it gives `to`, as
/// `QRectF` takes its far edge as its edge plus its length; the difference
/// where none of it and its two neighbours does.
fn span(from: f64, to: f64) -> f64 {
    let difference = to - from;
    [difference, difference.next_down(), difference.next_up()]
        .into_iter()
        .find(|length| from + length == to)
        .unwrap_or(difference)
}

/// What core lays for a [`Qt`] drawing.
enum QtCover {
    Fill(QtPathCoverage),
    Pen(QtPenLaid),
}

impl QtCover {
    /// The share of the pixel `(x, y)` its passes there cover, folded into
    /// one coverage; nothing where it lays nothing.
    fn share(&self, x: i32, y: i32) -> f64 {
        let (x, y) = (i64::from(x), i64::from(y));
        match self {
            Self::Fill(cover) => cover.at(x, y).iter().map(|c| f64::from(*c) / 255.0).sum(),
            Self::Pen(pen) => f64::from(pen.coverage(x, y)) / 255.0,
        }
    }

    /// Whether one of its passes at the pixel `(x, y)` covers all of it, so
    /// that an opaque colour laid in them leaves nothing of what was there.
    fn whole(&self, x: i32, y: i32) -> bool {
        let (x, y) = (i64::from(x), i64::from(y));
        match self {
            Self::Fill(cover) => cover.at(x, y) == Some(u8::MAX),
            Self::Pen(pen) => pen.at(x, y).contains(&u8::MAX),
        }
    }

    /// The opaque `ground` at the pixel `(x, y)` after `source` is laid in
    /// its passes there, in Qt's 8-bit arithmetic.
    fn composite(&self, ground: [u8; 3], source: [u8; 4], x: i32, y: i32) -> Option<[u8; 3]> {
        let (x, y) = (i64::from(x), i64::from(y));
        match self {
            Self::Fill(cover) => qt_raster_composite(ground, source, cover.at(x, y).as_slice()),
            Self::Pen(pen) => pen.composite(ground, source, x, y),
        }
    }
}

impl Pass {
    /// Its shapes, the hole where it holds an area.
    fn shapes(&self) -> impl Iterator<Item = &Shape> {
        std::iter::once(&self.shape).chain(self.hole.iter().filter(|hole| !hole.is_empty()))
    }

    /// Its shapes moved by `(x, y)`.
    fn moved(&self, (x, y): (f64, f64)) -> Self {
        let moved = |shape: &Shape| shape.moved(x, y);
        Self {
            shape: moved(&self.shape),
            hole: self.hole.as_ref().map(moved),
            qt: self.qt.map(|qt| qt.along(moved(qt.path()))),
            ..*self
        }
    }

    /// Its shapes within a canvas `width` by `height` with each edge that
    /// belongs to the far side ([`Shape::runs`]) moved by `dx` and `dy`.
    fn stretched(&self, (width, height): (f64, f64), (dx, dy): (f64, f64)) -> Self {
        let stretched = |shape: &Shape| {
            let ([left, right], [top, bottom]) = shape.runs();
            let by = |run: (f64, f64), far: f64, d: f64| if run.0 + run.1 > far { d } else { 0.0 };
            Shape {
                left: shape.left + by(left, width, dx),
                top: shape.top + by(top, height, dy),
                right: shape.right + by(right, width, dx),
                bottom: shape.bottom + by(bottom, height, dy),
                ..*shape
            }
        };
        Self {
            shape: stretched(&self.shape),
            hole: self.hole.as_ref().map(stretched),
            qt: self.qt.map(|qt| qt.along(stretched(qt.path()))),
            ..*self
        }
    }

    /// The share of the pixel square from `(x, y)` to `(x + 1, y + 1)` the
    /// shape covers and the hole leaves.
    fn covered(&self, x: f64, y: f64) -> f64 {
        let covered = self.shape.covered(x, y);
        match &self.hole {
            Some(hole) if !hole.is_empty() => (covered - hole.covered(x, y)).max(0.0),
            _ => covered,
        }
    }

    /// What it lays on the pixel square from `(x, y)`: its colour at the
    /// share of the square it covers, premultiplied.
    fn laid(&self, x: f64, y: f64) -> [f64; 4] {
        let [r, g, b, alpha] = self.rgba;
        let a = alpha * self.covered(x, y);
        [r * a, g * a, b * a, a]
    }

    /// Each number as its bits, onto `key`, the right and bottom edges less
    /// `width` and `height`.
    fn push(&self, key: &mut Vec<u64>, width: f64, height: f64) {
        for shape in std::iter::once(&self.shape).chain(&self.hole) {
            key.extend(
                [
                    shape.left,
                    shape.top,
                    shape.right - width,
                    shape.bottom - height,
                ]
                .map(f64::to_bits),
            );
            key.extend(shape.radii.map(f64::to_bits));
            key.push(u64::from(shape.continuous));
        }
        key.push(u64::from(self.hole.is_some()));
        key.extend(self.rgba.map(f64::to_bits));
        match &self.qt {
            Some(qt) => qt.push(key, width, height),
            None => key.push(0),
        }
    }
}

/// The cells of `passes`, the shapes a part draws itself (its fill, its
/// line), each laid over those before it, each rectangle handed to `emit`:
/// each pixel one colour, each pass's colour at the share of the pixel its
/// shape covers, its exact area ([`Shape::covered`]), as Qt's antialiased
/// fill covers a straight side (the trial of the ruling on a box's edge
/// pixels on iced's renderers: within 1 step of Qt's at 1.1, where iced's
/// quad on tiny-skia misses it by 17), laid source over on the ones before
/// it. A pass Qt's raster engine lays ([`Pass::qt`]) covers each pixel by
/// the coverage core gives for its drawing, and where the pixel is already
/// opaque under it (an opaque brush over the whole pixel before it) it is
/// laid on that colour in Qt's 8-bit arithmetic
/// ([`native_theme::qt_raster_composite`]), which is Qt's colour there. The
/// radii are first fitted to the shapes, and their edges put on the grid
/// [`draw`] puts a box's on; a drawing's path is handed to core as it is,
/// as Qt converts it to its own 1/64 grid: on [`GRID`] Breeze's frame pen
/// 0.5005 inside a box's edge (K266's bottom at 0.75, 27.374625) would
/// move onto that grid's next step and lose a row's coverage (26 of 255
/// to 23). A nine-slice as the
/// shadows' cells: the corners and one row or column of each strip
/// computed, the centre one cell stretched over what lies between the
/// strips; a shape too small for strips computed whole.
///
/// # Errors
///
/// [`TooLarge`] where the cells would take more than [`CACHE_BOUND`]
/// bytes, or where core lays nothing for a drawing's path: nothing is
/// drawn.
pub(crate) fn draw_own(passes: &[Pass], mut emit: impl FnMut(&Cells)) -> Result<(), TooLarge> {
    let passes: Vec<Pass> = passes
        .iter()
        .filter(|pass| !pass.shape.is_empty() && pass.rgba[3] > 0.0)
        .map(|pass| Pass {
            shape: shape_on_grid(&pass.shape),
            hole: pass.hole.as_ref().map(shape_on_grid),
            rgba: pass.rgba,
            qt: pass.qt,
        })
        .collect();
    let Some(first) = passes.first() else {
        return Ok(());
    };
    let mut edges = [
        first.shape.left,
        first.shape.top,
        first.shape.right,
        first.shape.bottom,
    ];
    for shape in passes.iter().flat_map(Pass::shapes) {
        edges = [
            edges[0].min(shape.left),
            edges[1].min(shape.top),
            edges[2].max(shape.right),
            edges[3].max(shape.bottom),
        ];
    }
    let floors = edges.map(f64::floor);
    // `as` saturates a shape that far out, which is not drawn anyway.
    let anchors = floors.map(|floor| floor as i32);
    let (width, height) = (floors[2] - floors[0], floors[3] - floors[1]);
    let own: Vec<Pass> = passes
        .iter()
        .map(|pass| pass.moved((-floors[0], -floors[1])))
        .collect();
    let cuts = own_cuts(&own, width, height).filter(|[cl, ct, cr, cb]| {
        f64::from(*cl) < width + f64::from(*cr) && f64::from(*ct) < height + f64::from(*cb)
    });
    let mut key = Vec::with_capacity(own.len().saturating_mul(18).saturating_add(2));
    let slices = match cuts {
        Some(cuts) => {
            key.push(2);
            for pass in &own {
                pass.push(&mut key, width, height);
            }
            cached(key, || own_nine(&own, (width, height), cuts))
        }
        None => {
            key.push(3);
            for pass in &own {
                pass.push(&mut key, 0.0, 0.0);
            }
            cached(key, || {
                let grid = Grid::own(&own)?;
                Some(Slices::Whole(grid.joined(
                    (grid.left, grid.right),
                    (grid.top, grid.bottom),
                    (0, 0),
                )))
            })
        }
    };
    slices.ok_or(TooLarge)?.lay_out(anchors, &mut emit);
    Ok(())
}

/// The strips' cut lines of `passes`, whose shapes' floored left and top
/// lie at 0 and floored right and bottom at `width` and `height`, as
/// [`Nine::cuts`] states them: the strips begin where no edge across them
/// and no rounded corner of a shape reaches, each run of a shape
/// ([`Shape::runs`]) on the side of the canvas's middle it lies on. `None`
/// where a number is not finite.
fn own_cuts(passes: &[Pass], width: f64, height: f64) -> Option<[i32; 4]> {
    let (mut left, mut top, mut right, mut bottom) = (0.0_f64, 0.0_f64, width, height);
    for shape in passes.iter().flat_map(Pass::shapes) {
        let (across, down) = shape.runs();
        for (from, to) in across {
            if from + to > width {
                right = right.min(from);
            } else {
                left = left.max(to);
            }
        }
        for (from, to) in down {
            if from + to > height {
                bottom = bottom.min(from);
            } else {
                top = top.max(to);
            }
        }
    }
    let cuts = [
        left.ceil(),
        top.ceil(),
        right.floor() - width,
        bottom.floor() - height,
    ];
    cuts.iter()
        .all(|v| v.is_finite())
        .then(|| cuts.map(|v| v as i32))
}

/// The nine-slice of `passes`, whose shapes' floored left and top lie at 0
/// and floored right and bottom at `size`, computed on the smallest such
/// shapes whose strips are one pixel long, with the strips' cut lines
/// `cuts`; `None` where its canvas is too large ([`Grid::own`]).
fn own_nine(passes: &[Pass], (width, height): (f64, f64), cuts: [i32; 4]) -> Option<Slices> {
    let [cl, ct, ..] = cuts;
    let (fr, fb) = least_edges(cuts);
    let grow = (f64::from(fr) - width, f64::from(fb) - height);
    let least: Vec<Pass> = passes
        .iter()
        .map(|pass| pass.stretched((width, height), grow))
        .collect();
    let grid = Grid::own(&least)?;
    let centre = grid.at(cl, ct);
    Some(Slices::Nine(sliced(&grid, cuts, (fr, fb), centre)))
}

/// Whether the shadows `layers` of a box with corners of `radii` fit
/// [`CACHE_BOUND`] at any size of the box: the canvas of the least box
/// whose strips are one pixel long, with its corners' tables, which a
/// larger box lays out and a smaller one does not outgrow. An infinite
/// radius, a pill's, is half the least square box's shorter side, as a
/// box holds it; a larger pill takes larger tables, and one past the bound
/// is not drawn ([`draw`]).
pub(crate) fn fits(layers: &[Layer], radii: [f64; 4]) -> bool {
    let pill = radii.iter().any(|r| r.is_infinite());
    let cut = if pill { [0.0; 4] } else { radii };
    let Some([cl, ct, cr, cb]) = cut_edges([0.0; 4], cut, false, layers) else {
        return false;
    };
    let (right, bottom) = (cl.ceil() + 1.0 - cr.floor(), ct.ceil() + 1.0 - cb.floor());
    let least = Shape {
        left: 0.0,
        top: 0.0,
        right,
        bottom,
        radii: if pill {
            [right.min(bottom) / 2.0; 4]
        } else {
            radii
        },
        continuous: false,
    };
    grid_bytes(&least, layers) <= CACHE_BOUND as f64
}

/// `v` on the grid of [`GRID`] steps per pixel.
fn on_grid(v: f64) -> f64 {
    (v * GRID).round() / GRID
}

/// `shape` with its edges on the grid of [`GRID`] steps per pixel and its
/// radii fitted to them.
fn shape_on_grid(shape: &Shape) -> Shape {
    Shape {
        left: on_grid(shape.left),
        top: on_grid(shape.top),
        right: on_grid(shape.right),
        bottom: on_grid(shape.bottom),
        ..*shape
    }
    .fitted()
}

/// Each number of `layers` as its bits, onto `key`.
fn push_layers(key: &mut Vec<u64>, layers: &[Layer]) {
    for layer in layers {
        let [r, g, b, a] = layer.color;
        key.extend(
            [
                layer.offset_x,
                layer.offset_y,
                layer.blur,
                layer.spread,
                r,
                g,
                b,
                a,
            ]
            .map(f64::to_bits),
        );
        key.push(u64::from(layer.inset));
    }
}

/// What a key's cells are, as the cache keeps them.
#[derive(Debug, PartialEq)]
enum Slices {
    /// A box too small for strips: every cell, from the box's floored left
    /// and top.
    Whole(Vec<Cells>),
    /// The four corners and the four strips between them.
    Nine(Nine),
}

/// A nine-slice: the strips' cut lines and what lies around them.
#[derive(Debug, PartialEq)]
struct Nine {
    /// The first column of the top and bottom strips, from the box's
    /// floored left; the first row of the left and right strips, from its
    /// floored top; the column after those strips, from its floored right;
    /// the row after them, from its floored bottom.
    cuts: [i32; 4],
    /// Top left from the floored left and top, top right from the floored
    /// right and top, bottom right from the floored right and bottom,
    /// bottom left from the floored left and bottom.
    corners: [Vec<Cells>; 4],
    /// The top strip's rows, from the floored top.
    top: Vec<Run>,
    /// The bottom strip's rows, from the floored bottom.
    bottom: Vec<Run>,
    /// The left strip's columns, from the floored left.
    left: Vec<Run>,
    /// The right strip's columns, from the floored right.
    right: Vec<Run>,
    /// What lies between the strips; clear for a shadow.
    centre: Rgba,
}

/// Rows or columns `from..to` of one colour across a strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    from: i32,
    to: i32,
    rgba: Rgba,
}

impl Slices {
    /// Hands each rectangle of these cells, for a box whose floored left,
    /// top, right and bottom are `anchors`, to `emit`.
    fn lay_out(&self, anchors: [i32; 4], emit: &mut impl FnMut(&Cells)) {
        let [fl, ft, fr, fb] = anchors;
        let moved = |cells: &Cells, dx: i32, dy: i32| Cells {
            x: cells.x.saturating_add(dx),
            y: cells.y.saturating_add(dy),
            ..*cells
        };
        match self {
            Self::Whole(cells) => {
                for c in cells {
                    emit(&moved(c, fl, ft));
                }
            }
            Self::Nine(nine) => {
                let [cl, ct, cr, cb] = nine.cuts;
                let shifts = [(fl, ft), (fr, ft), (fr, fb), (fl, fb)];
                for (corner, (dx, dy)) in nine.corners.iter().zip(shifts) {
                    for c in corner {
                        emit(&moved(c, dx, dy));
                    }
                }
                let (x0, x1) = (fl.saturating_add(cl), fr.saturating_add(cr));
                let (y0, y1) = (ft.saturating_add(ct), fb.saturating_add(cb));
                for (runs, at) in [(&nine.top, ft), (&nine.bottom, fb)] {
                    for run in runs {
                        emit(&Cells {
                            x: x0,
                            y: at.saturating_add(run.from),
                            width: x1.saturating_sub(x0),
                            height: run.to.saturating_sub(run.from),
                            rgba: run.rgba,
                        });
                    }
                }
                for (runs, at) in [(&nine.left, fl), (&nine.right, fr)] {
                    for run in runs {
                        emit(&Cells {
                            x: at.saturating_add(run.from),
                            y: y0,
                            width: run.to.saturating_sub(run.from),
                            height: y1.saturating_sub(y0),
                            rgba: run.rgba,
                        });
                    }
                }
                if nine.centre != CLEAR {
                    emit(&Cells {
                        x: x0,
                        y: y0,
                        width: x1.saturating_sub(x0),
                        height: y1.saturating_sub(y0),
                        rgba: nine.centre,
                    });
                }
            }
        }
    }

    /// The bytes these cells take.
    fn bytes(&self) -> usize {
        let cells = |v: &[Cells]| v.len().saturating_mul(size_of::<Cells>());
        let runs = |v: &[Run]| v.len().saturating_mul(size_of::<Run>());
        let held = match self {
            Self::Whole(all) => cells(all),
            Self::Nine(nine) => nine
                .corners
                .iter()
                .map(|corner| cells(corner))
                .chain([&nine.top, &nine.bottom, &nine.left, &nine.right].map(|r| runs(r)))
                .fold(0, usize::saturating_add),
        };
        held.saturating_add(size_of::<Self>())
    }
}

/// The strips' cut lines of a box whose left, top, right and bottom lie
/// `phases` past their floors, as [`Nine::cuts`] states them: the strips
/// begin where neither a rounded corner of the box nor any layer's corner
/// or perpendicular edge reaches, within the blur's reach. `None` where a
/// number is not finite.
fn cut_lines(
    phases: [f64; 4],
    radii: [f64; 4],
    continuous: bool,
    layers: &[Layer],
) -> Option<[i32; 4]> {
    cut_edges(phases, radii, continuous, layers).map(|[left, top, right, bottom]| {
        [left.ceil(), top.ceil(), right.floor(), bottom.floor()].map(|v| v as i32)
    })
}

/// [`cut_lines`] before they are put on whole pixels: where the strips may
/// begin at the earliest, from the box's floored edges. A `continuous`
/// corner reaches along the edges as far as a box with room for it lets it
/// ([`curve::REACH`]); a box with less is computed whole.
fn cut_edges(
    phases: [f64; 4],
    radii: [f64; 4],
    continuous: bool,
    layers: &[Layer],
) -> Option<[f64; 4]> {
    let along = |radius: f64| {
        if continuous {
            radius * curve::REACH
        } else {
            radius
        }
    };
    let [pl, pt, pr, pb] = phases;
    let [tl, tr, br, bl] = radii.map(along);
    let mut left = pl + tl.max(bl);
    let mut top = pt + tl.max(tr);
    let mut right = pr - tr.max(br);
    let mut bottom = pb - br.max(bl);
    for layer in layers {
        let growth = growth(layer);
        let [gtl, gtr, gbr, gbl] = radii.map(|r| along(grown_radius(r, growth)));
        let reach = REACH * layer.blur / 2.0;
        left = left.max(pl - growth + layer.offset_x + gtl.max(gbl) + reach);
        top = top.max(pt - growth + layer.offset_y + gtl.max(gtr) + reach);
        right = right.min(pr + growth + layer.offset_x - gtr.max(gbr) - reach);
        bottom = bottom.min(pb + growth + layer.offset_y - gbr.max(gbl) - reach);
    }
    [left, top, right, bottom]
        .iter()
        .all(|v| v.is_finite())
        .then_some([left, top, right, bottom])
}

/// How far a layer grows the box: an outer shadow by its spread, an inner
/// one shrinks it by its spread.
fn growth(layer: &Layer) -> f64 {
    if layer.inset {
        -layer.spread
    } else {
        layer.spread
    }
}

/// The floored right and bottom of the smallest box with the strips' cut
/// lines `cuts`, its floored left and top at 0: one strip column and one
/// strip row.
fn least_edges([cl, ct, cr, cb]: [i32; 4]) -> (i32, i32) {
    (
        cl.saturating_add(1).saturating_sub(cr),
        ct.saturating_add(1).saturating_sub(cb),
    )
}

/// The floored right and bottom of the smallest box whose corners are
/// those of the box whose floored ones are `real`: [`least_edges`], further
/// out where a continuous corner would find less room there than in the box
/// itself, whose middle it may reach ([`curve::reach`]): as far as its full
/// reach `needs`, or the box itself.
fn far_edges(cuts: [i32; 4], real: (i32, i32), needs: [f64; 2]) -> (i32, i32) {
    let least = least_edges(cuts);
    // `as` saturates a reach that long, which no box has.
    let [right, bottom] = needs.map(|need| need.ceil() as i32);
    (
        least.0.max(real.0.min(right)),
        least.1.max(real.1.min(bottom)),
    )
}

/// How far out the floored right and bottom of a box of `part`'s corners
/// lie, its edges `phases` past their floors, where every corner of it and
/// of its `layers` has its full reach on both sides of the middle; 0 for
/// circular ones.
fn curve_needs([pl, pt, pr, pb]: [f64; 4], part: &Shape, layers: &[Layer]) -> [f64; 2] {
    if !part.continuous {
        return [0.0; 2];
    }
    let growths = std::iter::once(0.0).chain(layers.iter().map(growth));
    let side = growths
        .map(|growth| {
            let radii = part.radii.map(|radius| grown_radius(radius, growth));
            2.0 * (curve::REACH * radii.into_iter().fold(0.0, f64::max) - growth)
        })
        .fold(0.0, f64::max);
    [side + pl - pr, side + pt - pb]
}

/// The nine-slice of a box with `of`'s corners whose edges lie `phases`
/// past their floors, under what the box lays `over` them, computed on the
/// smallest such box ([`far_edges`]), its floored right and bottom `far`,
/// with the strips' cut lines `cuts`; `None` where its canvas is too large
/// ([`Grid::of`]).
fn nine_slice(
    phases: [f64; 4],
    of: &Shape,
    layers: &[Layer],
    over: Over,
    (cuts, far): ([i32; 4], (i32, i32)),
) -> Option<Slices> {
    let (fr, fb) = far;
    let part = Shape {
        left: phases[0],
        top: phases[1],
        right: f64::from(fr) + phases[2],
        bottom: f64::from(fb) + phases[3],
        ..*of
    };
    let grid = Grid::of(&part, layers, over)?;
    Some(Slices::Nine(sliced(&grid, cuts, (fr, fb), CLEAR)))
}

/// The nine-slice of `grid`, the canvas of a box whose strips are at least
/// one pixel long, its floored right and bottom `fr` and `fb`, with the
/// strips' cut lines `cuts`, and `centre` over what lies between the
/// strips.
fn sliced(grid: &Grid, cuts: [i32; 4], (fr, fb): (i32, i32), centre: Rgba) -> Nine {
    let [cl, ct, cr, cb] = cuts;
    let (x_after, y_after) = (fr.saturating_add(cr), fb.saturating_add(cb));
    let corners = [
        grid.joined((grid.left, cl), (grid.top, ct), (0, 0)),
        grid.joined((x_after, grid.right), (grid.top, ct), (fr, 0)),
        grid.joined((x_after, grid.right), (y_after, grid.bottom), (fr, fb)),
        grid.joined((grid.left, cl), (y_after, grid.bottom), (0, fb)),
    ];
    let column = |from: i32, to: i32, shift: i32| {
        runs((from..to).map(|y| (y.saturating_sub(shift), grid.at(cl, y))))
    };
    let row = |from: i32, to: i32, shift: i32| {
        runs((from..to).map(|x| (x.saturating_sub(shift), grid.at(x, ct))))
    };
    Nine {
        cuts,
        corners,
        top: column(grid.top, ct, 0),
        bottom: column(y_after, grid.bottom, fb),
        left: row(grid.left, cl, 0),
        right: row(x_after, grid.right, fr),
        centre,
    }
}

/// Every cell of `part`'s shadows under what it lays `over` them, from its
/// floored left and top (`part` lies within one pixel of the origin);
/// `None` where its canvas is too large ([`Grid::of`]).
fn whole(part: &Shape, layers: &[Layer], over: Over) -> Option<Slices> {
    let grid = Grid::of(part, layers, over)?;
    Some(Slices::Whole(grid.joined(
        (grid.left, grid.right),
        (grid.top, grid.bottom),
        (0, 0),
    )))
}

/// Runs of equal colour, not clear, along a strip: each `(at, rgba)` in
/// order, `at` rising by one.
fn runs(cells: impl Iterator<Item = (i32, Rgba)>) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for (at, rgba) in cells {
        match out.last_mut() {
            Some(run) if run.to == at && run.rgba == rgba => run.to = at.saturating_add(1),
            _ if rgba == CLEAR => {}
            _ => out.push(Run {
                from: at,
                to: at.saturating_add(1),
                rgba,
            }),
        }
    }
    out
}

/// The cells of a canvas, row by row: columns `left..right`, rows
/// `top..bottom`.
struct Grid {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    width: usize,
    cells: Vec<Rgba>,
}

/// The canvas `part`'s shadows `casts` reach, by its edges on whole
/// pixels: the box and each outer layer's shape grown by its blur's reach.
fn canvas(part: &Shape, casts: &[Cast]) -> [f64; 4] {
    let (mut x0, mut y0, mut x1, mut y1) = (part.left, part.top, part.right, part.bottom);
    for cast in casts
        .iter()
        .filter(|cast| !cast.inset && !cast.shape.is_empty())
    {
        let reach = REACH * cast.sigma + 1.0;
        x0 = x0.min(cast.shape.left - reach);
        y0 = y0.min(cast.shape.top - reach);
        x1 = x1.max(cast.shape.right + reach);
        y1 = y1.max(cast.shape.bottom + reach);
    }
    [x0.floor(), y0.floor(), x1.ceil(), y1.ceil()]
}

/// The bytes [`Grid::of`] holds at once for `part`'s shadows `layers`,
/// counted before anything is allocated. Per pixel of the canvas: the cell
/// it keeps ([`Rgba`]). Per column: the row being laid (`[f64; 4]`) and
/// its places against the box ([`Place`]). Per row and column: its number
/// (`i32`) and each layer's share along it (`f64`). Per layer: what it
/// is drawn from ([`Cast`], [`Coverage`]) and each corner's tables of
/// [`Cut::Shared`], a number per node for each row and column of the
/// canvas, each row and column a vector. Infinite or not a number where a
/// number is not finite.
fn grid_bytes(part: &Shape, layers: &[Layer]) -> f64 {
    let part = part.fitted();
    let casts: Vec<Cast> = layers.iter().map(|layer| Cast::of(&part, layer)).collect();
    let [left, top, right, bottom] = canvas(&part, &casts);
    let (width, height) = (right - left, bottom - top);
    let lines = width.max(0.0) + height.max(0.0);
    let cells = width.max(0.0) * height.max(0.0) * size_of::<Rgba>() as f64;
    let bytes_of = |size: usize| size as f64;
    let row = width.max(0.0) * (bytes_of(size_of::<[f64; 4]>()) + bytes_of(size_of::<Place>()));
    let count = casts.len() as f64;
    let per_line = bytes_of(size_of::<i32>()) + count * bytes_of(size_of::<f64>());
    let per_cast = bytes_of(size_of::<Cast>())
        + bytes_of(size_of::<(&Cast, Coverage)>())
        + 4.0 * bytes_of(size_of::<Cut>());
    let tables: f64 = casts
        .iter()
        .filter(|cast| !cast.shape.is_empty() && cast.sigma >= FINE)
        .flat_map(|cast| cast.shape.corners().map(|corner| (cast.sigma, corner)))
        .filter(|(_, corner)| corner.radius > 0.0)
        .map(|(sigma, corner)| {
            let step = (sigma / 2.0).max(1.0 / 16.0);
            let nodes = 5.0 * (corner.down / step).ceil().max(1.0);
            lines * (nodes * size_of::<f64>() as f64 + size_of::<Vec<f64>>() as f64)
        })
        .sum();
    cells + row + lines * per_line + count * per_cast + tables
}

#[cfg(test)]
thread_local! {
    /// The most bytes [`Grid::of`]'s vectors held at once on this thread,
    /// by their capacities.
    pub(crate) static PEAK_BYTES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The bytes of the vectors in `cut`, by their capacities.
#[cfg(test)]
fn cut_bytes(cut: &Cut) -> usize {
    let table = |lines: &Vec<Vec<f64>>| {
        lines.capacity() * size_of::<Vec<f64>>()
            + lines
                .iter()
                .map(|line| line.capacity() * size_of::<f64>())
                .sum::<usize>()
    };
    match cut {
        Cut::Shared { rows, columns } => table(rows) + table(columns),
        Cut::Fine(_) => 0,
    }
}

impl Grid {
    /// The cells of `part`'s shadows `layers` over the canvas they reach,
    /// under what the part lays `over` them; `None` where they would take
    /// more than [`CACHE_BOUND`] bytes ([`grid_bytes`]).
    ///
    /// A pixel the box's edge crosses, which the box covers by a share
    /// `c`, holds the outer layers' alpha `a` times `(1 − c) / o`, `o` the
    /// share of it that shows through the part ([`Over::open`]): once the
    /// fill and the line are laid over the pixel by their own
    /// anti-aliasing, `a·(1 − c)` of the shadow shows, as much as lies
    /// outside the box. Under an opaque fill alone that is `a`, with
    /// nothing over it `a·(1 − c)`. An inner layer leaves it clear.
    fn of(part: &Shape, layers: &[Layer], over: Over) -> Option<Self> {
        let bytes = grid_bytes(part, layers);
        // Not a number where a number is not finite, which fits no bound.
        if bytes.is_nan() || bytes > CACHE_BOUND as f64 {
            return None;
        }
        let part = part.fitted();
        let casts: Vec<Cast> = layers.iter().map(|layer| Cast::of(&part, layer)).collect();
        let [x0, y0, x1, y1] = canvas(&part, &casts);
        let (left, top) = (x0 as i32, y0 as i32);
        let (right, bottom) = (x1 as i32, y1 as i32);
        let columns: Vec<i32> = (left..right).collect();
        let rows: Vec<i32> = (top..bottom).collect();
        // Each layer's shares along the columns and the rows and its
        // corners' cuts, back to front; then the canvas row by row, so that
        // only one row is laid in full precision at a time.
        let coverages: Vec<(&Cast, Coverage)> = casts
            .iter()
            .rev()
            .map(|cast| (cast, cast.coverage_of(&columns, &rows)))
            .collect();
        let mut cells: Vec<Rgba> = Vec::with_capacity(columns.len().saturating_mul(rows.len()));
        let mut places: Vec<Place> = Vec::with_capacity(columns.len());
        // Premultiplied red, green, blue and the alpha, laid from the back.
        let mut laid = vec![[0.0_f64; 4]; columns.len()];
        for (ri, &py) in rows.iter().enumerate() {
            places.clear();
            places.extend(
                columns
                    .iter()
                    .map(|&px| part.place(f64::from(px), f64::from(py))),
            );
            laid.fill([0.0; 4]);
            for (cast, coverage) in &coverages {
                let pixels = laid.iter_mut().zip(&places).zip(&columns).enumerate();
                for (ci, ((pixel, place), &px)) in pixels {
                    let a = match (cast.inset, place) {
                        (false, Place::Outside | Place::Edge) => {
                            cast.color[3] * coverage.at(cast.sigma, (ci, ri), (px, py))
                        }
                        (true, Place::Inside) => {
                            cast.color[3] * (1.0 - coverage.at(cast.sigma, (ci, ri), (px, py)))
                        }
                        _ => continue,
                    };
                    let [r, g, b, alpha] = *pixel;
                    let [cr, cg, cb, _] = cast.color;
                    *pixel = [
                        cr * a + r * (1.0 - a),
                        cg * a + g * (1.0 - a),
                        cb * a + b * (1.0 - a),
                        a + alpha * (1.0 - a),
                    ];
                }
            }
            for ((pixel, place), &px) in laid.iter_mut().zip(&places).zip(&columns) {
                if *place == Place::Edge {
                    let c = part.covered(f64::from(px), f64::from(py));
                    let open = over.open(c);
                    let [.., alpha] = *pixel;
                    // Nothing of the cell shows where nothing is left open,
                    // and no cell is more than opaque.
                    if open > 0.0 && alpha > 0.0 {
                        let kept = ((1.0 - c) / open).min(1.0 / alpha);
                        *pixel = pixel.map(|v| v * kept);
                    }
                }
            }
            cells.extend(laid.iter().copied().map(rounded));
        }
        #[cfg(test)]
        {
            let held = cells.capacity() * size_of::<Rgba>()
                + places.capacity() * size_of::<Place>()
                + laid.capacity() * size_of::<[f64; 4]>()
                + (columns.capacity() + rows.capacity()) * size_of::<i32>()
                + casts.capacity() * size_of::<Cast>()
                + coverages.capacity() * size_of::<(&Cast, Coverage)>()
                + coverages
                    .iter()
                    .map(|(_, coverage)| coverage.bytes())
                    .sum::<usize>();
            PEAK_BYTES.set(PEAK_BYTES.get().max(held));
        }
        Some(Self {
            left,
            top,
            right,
            bottom,
            width: columns.len(),
            cells,
        })
    }

    /// The cells of `passes`, whose shapes' floored left and top lie at 0,
    /// each laid source over on those before it, over the canvas their
    /// shapes reach; `None` where they would take more than [`CACHE_BOUND`]
    /// bytes.
    fn own(passes: &[Pass]) -> Option<Self> {
        let reach = |edge: fn(&Shape) -> f64| {
            passes
                .iter()
                .map(|pass| edge(&pass.shape).ceil())
                .fold(0.0, f64::max)
        };
        let (x1, y1) = (reach(|shape| shape.right), reach(|shape| shape.bottom));
        let bytes = x1.max(0.0) * y1.max(0.0) * size_of::<Rgba>() as f64;
        // Not a number where a number is not finite, which fits no bound.
        if bytes.is_nan() || bytes > CACHE_BOUND as f64 {
            return None;
        }
        let (right, bottom) = (x1 as i32, y1 as i32);
        let width = usize::try_from(right).ok()?;
        let clip = DevicePixels::new(
            0,
            0,
            i64::from(right).saturating_sub(1),
            i64::from(bottom).saturating_sub(1),
        );
        let mut covers = Vec::with_capacity(passes.len());
        for pass in passes {
            covers.push(match &pass.qt {
                Some(qt) => Some(qt.laid(clip)?),
                None => None,
            });
        }
        let model = |[r, g, b, a]: [f64; 4]| {
            let color = native_theme::Color::new(r as f32, g as f32, b as f32, a as f32);
            qt_raster_source8(color, 1.0)
        };
        let mut cells = Vec::with_capacity(width.saturating_mul(usize::try_from(bottom).ok()?));
        for y in 0..bottom {
            for x in 0..right {
                let (fx, fy) = (f64::from(x), f64::from(y));
                let mut under = [0.0; 4];
                // The pixel's colour in Qt's 8 bits, where a drawing of Qt's
                // has made it opaque.
                let mut known: Option<[u8; 3]> = None;
                for (pass, cover) in passes.iter().zip(&covers) {
                    let laid = match cover {
                        Some(cover) => {
                            let [r, g, b, alpha] = pass.rgba;
                            let a = alpha * cover.share(x, y);
                            known = match known {
                                Some(ground) => model(pass.rgba)
                                    .and_then(|source| cover.composite(ground, source, x, y)),
                                None if alpha >= 1.0 && cover.whole(x, y) => model(pass.rgba)
                                    .and_then(|source| cover.composite([0; 3], source, x, y)),
                                None => None,
                            };
                            [r * a, g * a, b * a, a]
                        }
                        None => {
                            let laid = pass.laid(fx, fy);
                            if laid[3] > 0.0 {
                                known = None;
                            }
                            laid
                        }
                    };
                    let open = 1.0 - laid[3];
                    for (under, laid) in under.iter_mut().zip(laid) {
                        *under = laid + *under * open;
                    }
                    if let Some(rgb) = known {
                        let [r, g, b] = rgb.map(|v| f64::from(v) / 255.0);
                        under = [r, g, b, 1.0];
                    }
                }
                cells.push(match known {
                    Some([r, g, b]) => [r, g, b, 255],
                    None => rounded(under),
                });
            }
        }
        Some(Self {
            left: 0,
            top: 0,
            right,
            bottom,
            width,
            cells,
        })
    }

    /// The cell at `(x, y)`, clear outside the canvas.
    fn at(&self, x: i32, y: i32) -> Rgba {
        let column = usize::try_from(x.saturating_sub(self.left)).ok();
        let row = usize::try_from(y.saturating_sub(self.top)).ok();
        column
            .filter(|c| *c < self.width)
            .zip(row)
            .and_then(|(c, r)| r.checked_mul(self.width)?.checked_add(c))
            .and_then(|i| self.cells.get(i).copied())
            .unwrap_or(CLEAR)
    }

    /// The cells of columns `xs.0..xs.1` and rows `ys.0..ys.1`, equal
    /// neighbours joined: runs along each row, then equal runs of rows that
    /// follow each other; each moved back by `shift`.
    fn joined(&self, xs: (i32, i32), ys: (i32, i32), shift: (i32, i32)) -> Vec<Cells> {
        let mut done: Vec<Cells> = Vec::new();
        let mut open: Vec<Cells> = Vec::new();
        for y in ys.0..ys.1 {
            let row = runs((xs.0..xs.1).map(|x| (x, self.at(x, y))));
            let mut next = Vec::with_capacity(row.len());
            // Both rows from left to right.
            let mut above = open.into_iter().peekable();
            for run in row {
                let width = run.to.saturating_sub(run.from);
                while let Some(cells) = above.next_if(|c| c.x < run.from) {
                    done.push(cells);
                }
                let same = |c: &Cells| c.x == run.from && c.width == width && c.rgba == run.rgba;
                match above.next_if(same) {
                    Some(mut cells) => {
                        cells.height = cells.height.saturating_add(1);
                        next.push(cells);
                    }
                    None => next.push(Cells {
                        x: run.from,
                        y,
                        width,
                        height: 1,
                        rgba: run.rgba,
                    }),
                }
            }
            done.extend(above);
            open = next;
        }
        done.append(&mut open);
        for cells in &mut done {
            cells.x = cells.x.saturating_sub(shift.0);
            cells.y = cells.y.saturating_sub(shift.1);
        }
        done.shrink_to_fit();
        done
    }
}

/// A pixel's premultiplied colour and alpha as one straight colour rounded
/// to bytes; clear where its alpha rounds to 0.
fn rounded([r, g, b, alpha]: [f64; 4]) -> Rgba {
    if alpha <= 0.0 {
        return CLEAR;
    }
    let byte = |v: f64| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    let a = byte(alpha);
    if a == 0 {
        CLEAR
    } else {
        [byte(r / alpha), byte(g / alpha), byte(b / alpha), a]
    }
}

/// A layer's shape, blur and colour.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cast {
    shape: Shape,
    sigma: f64,
    color: [f64; 4],
    inset: bool,
}

impl Cast {
    /// `layer` of the box `part`: the box grown by the layer's growth, its
    /// radii by CSS's rule, fitted, and moved by the offset.
    fn of(part: &Shape, layer: &Layer) -> Self {
        Self {
            shape: part
                .grown(growth(layer))
                .moved(layer.offset_x, layer.offset_y),
            sigma: layer.blur / 2.0,
            color: layer.color,
            inset: layer.inset,
        }
    }

    /// What the blurred shape's mean over each pixel of the canvas of
    /// `columns` and `rows` is made of ([`Coverage::at`]).
    fn coverage_of(&self, columns: &[i32], rows: &[i32]) -> Coverage {
        let shape = &self.shape;
        let sigma = self.sigma;
        if shape.is_empty() {
            return Coverage::Empty;
        }
        let centre = |p: &i32| f64::from(*p) + 0.5;
        Coverage::Shape {
            along_x: columns
                .iter()
                .map(|p| pixel_share(sigma, centre(p), shape.left, shape.right))
                .collect(),
            along_y: rows
                .iter()
                .map(|p| pixel_share(sigma, centre(p), shape.top, shape.bottom))
                .collect(),
            cuts: shape
                .corners()
                .into_iter()
                .filter(|corner| corner.radius > 0.0)
                .map(|corner| corner.cut(sigma, columns, rows))
                .collect(),
        }
    }

    /// The blurred shape's mean over each pixel of the canvas of `columns`
    /// and `rows`, row by row ([`Coverage::at`]).
    #[cfg(test)]
    fn coverage(&self, columns: &[i32], rows: &[i32]) -> Vec<f64> {
        let coverage = self.coverage_of(columns, rows);
        rows.iter()
            .enumerate()
            .flat_map(|(ri, &py)| {
                let coverage = &coverage;
                columns
                    .iter()
                    .enumerate()
                    .map(move |(ci, &px)| coverage.at(self.sigma, (ci, ri), (px, py)))
            })
            .collect()
    }
}

/// A layer's shares of the canvas's columns and rows and its rounded
/// corners' cuts, from which [`Coverage::at`] gives its mean over a pixel.
enum Coverage {
    /// The layer's shape holds no area: it covers nothing.
    Empty,
    Shape {
        along_x: Vec<f64>,
        along_y: Vec<f64>,
        cuts: Vec<Cut>,
    },
}

impl Coverage {
    /// The blurred shape's mean over the pixel of column `ci` and row `ri`,
    /// `(px, py)`: its share of the pixel's column times its share of the
    /// pixel's row, less what the rounded corners cut off.
    fn at(&self, sigma: f64, (ci, ri): (usize, usize), (px, py): (i32, i32)) -> f64 {
        let Self::Shape {
            along_x,
            along_y,
            cuts,
        } = self
        else {
            return 0.0;
        };
        let (Some(share_x), Some(share_y)) = (along_x.get(ci), along_y.get(ri)) else {
            return 0.0;
        };
        let centre = |p: i32| f64::from(p) + 0.5;
        let cut: f64 = cuts
            .iter()
            .map(|cut| cut.at(sigma, (ci, ri), (centre(px), centre(py))))
            .sum();
        (share_x * share_y - cut).clamp(0.0, 1.0)
    }

    /// The bytes of its vectors, by their capacities.
    #[cfg(test)]
    fn bytes(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Shape {
                along_x,
                along_y,
                cuts,
            } => {
                (along_x.capacity() + along_y.capacity()) * size_of::<f64>()
                    + cuts.capacity() * size_of::<Cut>()
                    + cuts.iter().map(cut_bytes).sum::<usize>()
            }
        }
    }
}

/// What a rounded corner cuts off a layer's blurred shape over a canvas.
enum Cut {
    /// Summed on rows of the corner shared by all pixels: per row of the
    /// canvas each node's weight times the Gaussian's share of the pixel
    /// around it, per column the pixel's share of each node's strip; empty
    /// for a row or column beyond the blur's reach of the corner.
    Shared {
        rows: Vec<Vec<f64>>,
        columns: Vec<Vec<f64>>,
    },
    /// Summed between each pixel's own edges.
    Fine(Corner),
}

impl Cut {
    /// What is cut off the pixel of column `ci` and row `ri`, centred on
    /// `(x, y)`.
    fn at(&self, sigma: f64, (ci, ri): (usize, usize), (x, y): (f64, f64)) -> f64 {
        match self {
            Self::Shared { rows, columns } => rows
                .get(ri)
                .zip(columns.get(ci))
                .iter()
                .map(|(v, u)| v.iter().zip(u.iter()).map(|(v, u)| v * u).sum::<f64>())
                .sum(),
            Self::Fine(corner) => corner.fine_cut(sigma, x, y),
        }
    }
}

/// A corner's radius when its box grows by `growth` (shrinks where
/// negative): CSS's §6.1.1.
fn grown_radius(radius: f64, growth: f64) -> f64 {
    if growth <= 0.0 {
        return (radius + growth).max(0.0);
    }
    let growth = if radius < growth {
        let ratio = radius / growth;
        growth * (1.0 + (ratio - 1.0).powi(3))
    } else {
        growth
    };
    radius + growth
}

impl Shape {
    fn width(&self) -> f64 {
        self.right - self.left
    }

    fn height(&self) -> f64 {
        self.bottom - self.top
    }

    /// Whether the shape holds no area.
    fn is_empty(&self) -> bool {
        self.width() <= 0.0 || self.height() <= 0.0
    }

    /// The shape with its radii scaled to fit it: CSS's §4.5.
    fn fitted(mut self) -> Self {
        let [tl, tr, br, bl] = self.radii;
        let mut factor: f64 = 1.0;
        for (side, sum) in [
            (self.width(), tl + tr),
            (self.height(), tr + br),
            (self.width(), br + bl),
            (self.height(), bl + tl),
        ] {
            if sum > 0.0 {
                factor = factor.min(side.max(0.0) / sum);
            }
        }
        if factor < 1.0 {
            self.radii = self.radii.map(|radius| radius * factor);
        }
        self
    }

    /// The shape grown by `growth` on every side, its radii so grown.
    fn grown(&self, growth: f64) -> Self {
        Self {
            left: self.left - growth,
            top: self.top - growth,
            right: self.right + growth,
            bottom: self.bottom + growth,
            radii: self.radii.map(|radius| grown_radius(radius, growth)),
            continuous: self.continuous,
        }
        .fitted()
    }

    /// The shape moved by `(dx, dy)`.
    fn moved(&self, dx: f64, dy: f64) -> Self {
        Self {
            left: self.left + dx,
            top: self.top + dy,
            right: self.right + dx,
            bottom: self.bottom + dy,
            ..*self
        }
    }

    /// The runs across which the shape changes along x, then along y: from
    /// its left edge to where its left corners end and from where its right
    /// corners begin to its right edge; from its top edge to where its top
    /// corners end and from where its bottom corners begin to its bottom
    /// edge.
    fn runs(&self) -> (Runs, Runs) {
        let [[tl, tl_down], [tr, tr_down], [br, br_down], [bl, bl_down]] =
            self.corners().map(|corner| [corner.across, corner.down]);
        (
            [
                (self.left, self.left + tl.max(bl)),
                (self.right - tr.max(br), self.right),
            ],
            [
                (self.top, self.top + tl_down.max(tr_down)),
                (self.bottom - br_down.max(bl_down), self.bottom),
            ],
        )
    }

    /// The four corners, from the top left clockwise.
    fn corners(&self) -> [Corner; 4] {
        let [tl, tr, br, bl] = self.radii;
        let corners = [
            Corner::new(tl, self.left + tl, self.top + tl, -1.0, -1.0),
            Corner::new(tr, self.right - tr, self.top + tr, 1.0, -1.0),
            Corner::new(br, self.right - br, self.bottom - br, 1.0, 1.0),
            Corner::new(bl, self.left + bl, self.bottom - bl, -1.0, 1.0),
        ];
        if self.continuous {
            let half = [self.width() / 2.0, self.height() / 2.0];
            corners.map(|corner| corner.continuous(half))
        } else {
            corners
        }
    }

    /// The share of the pixel square from `(x, y)` to `(x + 1, y + 1)` the
    /// shape covers: its share of the square's column times its share of
    /// the square's row, less what the rounded corners cut off, each summed
    /// with no blur.
    pub(crate) fn covered(&self, x: f64, y: f64) -> f64 {
        let (cx, cy) = (x + 0.5, y + 0.5);
        let along = pixel_share(0.0, cx, self.left, self.right)
            * pixel_share(0.0, cy, self.top, self.bottom);
        let cut: f64 = self
            .corners()
            .iter()
            .filter(|corner| corner.radius > 0.0)
            .map(|corner| corner.fine_cut(0.0, cx, cy))
            .sum();
        (along - cut).clamp(0.0, 1.0)
    }

    /// Where the pixel square from `(x, y)` to `(x + 1, y + 1)` lies against
    /// the shape.
    fn place(&self, x: f64, y: f64) -> Place {
        let square = Rect {
            left: x,
            top: y,
            right: x + 1.0,
            bottom: y + 1.0,
        };
        let Some(common) = square.meet(&Rect::bounds(self)) else {
            return Place::Outside;
        };
        let corners = self.corners();
        if corners.iter().any(|corner| corner.cuts_off(&common)) {
            return Place::Outside;
        }
        if common == square && corners.iter().all(|corner| !corner.cuts_into(&square)) {
            Place::Inside
        } else {
            Place::Edge
        }
    }
}

/// A rectangle by its edges.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Rect {
    fn bounds(shape: &Shape) -> Self {
        Self {
            left: shape.left,
            top: shape.top,
            right: shape.right,
            bottom: shape.bottom,
        }
    }

    /// The rectangle both cover, where it holds an area.
    fn meet(&self, other: &Self) -> Option<Self> {
        let meet = Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        };
        (meet.left < meet.right && meet.top < meet.bottom).then_some(meet)
    }
}

/// A rounded corner of a shape.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Corner {
    radius: f64,
    /// The arc's centre.
    cx: f64,
    cy: f64,
    /// -1 for a left corner, 1 for a right one.
    side_x: f64,
    /// -1 for a top corner, 1 for a bottom one.
    side_y: f64,
    /// How far from the shape's corner the curve reaches along the
    /// horizontal edge and along the vertical one: the radius, but for a
    /// continuous curve.
    across: f64,
    down: f64,
    /// Whether the curve is the continuous one ([`curve`]), a circle's arc
    /// otherwise.
    continuous: bool,
}

impl Corner {
    fn new(radius: f64, cx: f64, cy: f64, side_x: f64, side_y: f64) -> Self {
        Self {
            radius,
            cx,
            cy,
            side_x,
            side_y,
            across: radius,
            down: radius,
            continuous: false,
        }
    }

    /// This corner on the continuous curve, in a box whose half sides,
    /// across and down, are `half`.
    fn continuous(self, half: [f64; 2]) -> Self {
        let [across, down] = half.map(|half| curve::reach(self.radius, half));
        Self {
            across,
            down,
            continuous: true,
            ..self
        }
    }

    /// The shape's corner the curve rounds.
    fn tip(&self) -> (f64, f64) {
        (
            self.cx + self.side_x * self.radius,
            self.cy + self.side_y * self.radius,
        )
    }

    /// How far from the vertical edge the continuous curve lies at `depth`
    /// from the horizontal one, both from the shape's corner inward; 0 past
    /// its end.
    fn across_at(&self, depth: f64) -> f64 {
        curve::across_at(self.radius, [self.across, self.down], depth)
    }

    /// Whether the continuous curve cuts off the point `depths` from the
    /// vertical and the horizontal edge.
    fn cuts_point(&self, [across, down]: [f64; 2]) -> bool {
        across < self.across_at(down)
    }

    /// The square between the arc's centre and the shape's corner; for the
    /// continuous curve the rectangle from that corner as far as it reaches.
    fn square(&self) -> Rect {
        let (tip_x, tip_y) = self.tip();
        let (in_x, in_y) = if self.continuous {
            (
                tip_x - self.side_x * self.across,
                tip_y - self.side_y * self.down,
            )
        } else {
            (self.cx, self.cy)
        };
        let (x0, x1) = ordered(in_x, tip_x);
        let (y0, y1) = ordered(in_y, tip_y);
        Rect {
            left: x0,
            top: y0,
            right: x1,
            bottom: y1,
        }
    }

    /// Whether `rect` lies wholly in the part of the corner's square that the
    /// arc cuts off.
    fn cuts_off(&self, rect: &Rect) -> bool {
        let square = self.square();
        if self.radius <= 0.0
            || rect.left < square.left
            || rect.right > square.right
            || rect.top < square.top
            || rect.bottom > square.bottom
        {
            return false;
        }
        if self.continuous {
            let (tip_x, tip_y) = self.tip();
            return self.cuts_point([
                (tip_x - rect.left).abs().max((tip_x - rect.right).abs()),
                (tip_y - rect.top).abs().max((tip_y - rect.bottom).abs()),
            ]);
        }
        let nearest_x = self.cx.clamp(rect.left, rect.right);
        let nearest_y = self.cy.clamp(rect.top, rect.bottom);
        (nearest_x - self.cx).hypot(nearest_y - self.cy) >= self.radius
    }

    /// Whether part of `rect` lies in the part of the corner's square that
    /// the arc cuts off.
    fn cuts_into(&self, rect: &Rect) -> bool {
        if self.radius <= 0.0 {
            return false;
        }
        let Some(common) = rect.meet(&self.square()) else {
            return false;
        };
        if self.continuous {
            let (tip_x, tip_y) = self.tip();
            let nearer = |tip: f64, a: f64, b: f64| (tip - a).abs().min((tip - b).abs());
            return self.cuts_point([
                nearer(tip_x, common.left, common.right),
                nearer(tip_y, common.top, common.bottom),
            ]);
        }
        let far_x = farther(self.cx, common.left, common.right);
        let far_y = farther(self.cy, common.top, common.bottom);
        (far_x - self.cx).hypot(far_y - self.cy) > self.radius
    }

    /// The row at the depth `w²` into the corner's square from its
    /// horizontal edge, and that row's strip between the vertical edge and
    /// the arc, by its edges. The depth is `w²` so that the strip's width
    /// `r − w·√(2r − w²)` is smooth in `w`.
    fn strip(&self, w: f64) -> (f64, f64, f64) {
        let r = self.radius;
        let q = w * w;
        let (edge_x, edge_y) = self.tip();
        let width = if self.continuous {
            self.across_at(q)
        } else {
            r - w * (2.0 * r - q).max(0.0).sqrt()
        };
        let (x0, x1) = ordered(edge_x, edge_x - self.side_x * width);
        (edge_y - self.side_y * q, x0, x1)
    }

    /// Whether the pixel centred on `x`, and the one centred on `y`, lie
    /// within the blur's reach of the corner's square along that axis.
    fn reaches(&self, sigma: f64, x: Option<f64>, y: Option<f64>) -> bool {
        let reach = 0.5 + REACH * sigma;
        let square = self.square();
        x.is_none_or(|x| x + reach > square.left && x - reach < square.right)
            && y.is_none_or(|y| y + reach > square.top && y - reach < square.bottom)
    }

    /// What the corner cuts off a shape blurred by `sigma`, over the canvas
    /// of `columns` and `rows`.
    fn cut(self, sigma: f64, columns: &[i32], rows: &[i32]) -> Cut {
        if sigma < FINE {
            return Cut::Fine(self);
        }
        // Gauss–Legendre on equal pieces of `w` from 0 to √r, as many as
        // the depth `r` holds of half a standard deviation, each at least
        // 1/16 of a pixel; dq = 2w dw. A continuous curve goes as deep as it
        // reaches.
        let step = (sigma / 2.0).max(1.0 / 16.0);
        let nodes: Vec<(f64, f64, f64, f64)> =
            gauss_legendre_nodes(0.0, self.down.sqrt(), pieces(self.down, step))
                .into_iter()
                .map(|(w, weight)| {
                    let (row, x0, x1) = self.strip(w);
                    (2.0 * w * weight, row, x0, x1)
                })
                .collect();
        let centre = |p: &i32| f64::from(*p) + 0.5;
        let rows = rows
            .iter()
            .map(|p| {
                let y = centre(p);
                if !self.reaches(sigma, None, Some(y)) {
                    return Vec::new();
                }
                nodes
                    .iter()
                    .map(|(weight, row, _, _)| weight * vertical_density(sigma, y - row))
                    .collect()
            })
            .collect();
        let columns = columns
            .iter()
            .map(|p| {
                let x = centre(p);
                if !self.reaches(sigma, Some(x), None) {
                    return Vec::new();
                }
                nodes
                    .iter()
                    .map(|(_, _, x0, x1)| pixel_share(sigma, x, *x0, *x1))
                    .collect()
            })
            .collect();
        Cut::Shared { rows, columns }
    }

    /// What the corner cuts off the pixel centred on `(x, y)` of a shape
    /// blurred by `sigma`, summed between the integrand's bends: the pixel's
    /// own rows and the depths where the arc crosses its columns.
    fn fine_cut(&self, sigma: f64, x: f64, y: f64) -> f64 {
        let r = self.radius;
        if r <= 0.0 || !self.reaches(sigma, Some(x), None) {
            return 0.0;
        }
        let reach = 0.5 + REACH * sigma;
        let edge_y = self.cy + self.side_y * r;
        let edge_x = self.cx + self.side_x * r;
        let depth = |row: f64| (row - edge_y) * -self.side_y;
        let (near, far) = ordered(depth(y - reach), depth(y + reach));
        let (from, to) = (near.max(0.0), far.min(self.down));
        if from >= to {
            return 0.0;
        }
        let mut breaks = vec![from, to, depth(y - 0.5), depth(y + 0.5)];
        for column in [x - 0.5, x + 0.5] {
            let inset = (column - edge_x) * -self.side_x;
            if self.continuous {
                if inset > 0.0 && inset < self.across {
                    // The curve is the same from either edge.
                    breaks.push(curve::across_at(r, [self.down, self.across], inset));
                }
            } else if inset > 0.0 && inset < r {
                breaks.push(r - (r * r - (r - inset) * (r - inset)).sqrt());
            }
        }
        breaks.retain(|q| *q >= from && *q <= to);
        breaks.sort_by(f64::total_cmp);
        breaks.dedup();
        let step = (sigma / 2.0).clamp(1.0 / 16.0, 0.5);
        breaks
            .windows(2)
            .flat_map(|pair| match pair {
                [a, b] => gauss_legendre_nodes(a.sqrt(), b.sqrt(), pieces(b - a, step)),
                _ => Vec::new(),
            })
            .map(|(w, weight)| {
                let (row, x0, x1) = self.strip(w);
                2.0 * w * weight * vertical_density(sigma, y - row) * pixel_share(sigma, x, x0, x1)
            })
            .sum()
    }
}

/// `(a, b)` from the smaller to the larger.
fn ordered(a: f64, b: f64) -> (f64, f64) {
    if a <= b { (a, b) } else { (b, a) }
}

/// Of `a` and `b`, the one farther from `from`.
fn farther(from: f64, a: f64, b: f64) -> f64 {
    if (a - from).abs() >= (b - from).abs() {
        a
    } else {
        b
    }
}

/// How many pieces a span of `length` is cut into, each at most `step` long.
fn pieces(length: f64, step: f64) -> u32 {
    // At least one; `as` saturates a count too large for a `u32`.
    (length / step).ceil().max(1.0) as u32
}

/// The standard normal distribution: `Φ(z)`.
fn normal_cdf(z: f64) -> f64 {
    0.5 * libm::erfc(-z * FRAC_1_SQRT_2)
}

/// The standard normal density: `φ(z)`.
fn normal_pdf(z: f64) -> f64 {
    (-0.5 * z * z).exp() / (2.0 * PI).sqrt()
}

/// `∫ Φ(t / σ) dt` from minus infinity to `z`: `σ·(zΦ(z) + φ(z))` with
/// `z` over `σ`; without a blur, or with one so small that `z / σ` is not
/// finite, the ramp `max(z, 0)`, its limit.
fn ramp(sigma: f64, z: f64) -> f64 {
    let scaled = z / sigma;
    if sigma <= 0.0 || !scaled.is_finite() {
        return z.max(0.0);
    }
    sigma * (scaled * normal_cdf(scaled) + normal_pdf(scaled))
}

/// The mean over the pixel centred on `c` of the Gaussian's share of the
/// span from `a` to `b`; without a blur, the length of the span inside the
/// pixel. The span is first cut to the blur's reach of the pixel, so the
/// share no longer depends on an edge beyond it.
fn pixel_share(sigma: f64, c: f64, a: f64, b: f64) -> f64 {
    let reach = 0.5 + REACH * sigma;
    let (a, b) = (a.max(c - reach), b.min(c + reach));
    if b <= a {
        return 0.0;
    }
    let (high, low) = (c + 0.5, c - 0.5);
    (ramp(sigma, high - a) - ramp(sigma, high - b)) - (ramp(sigma, low - a) - ramp(sigma, low - b))
}

/// The density of the pixel's mean Gaussian at `d` from its centre; without
/// a blur, 1 inside the pixel and 0 outside.
fn vertical_density(sigma: f64, d: f64) -> f64 {
    if sigma <= 0.0 {
        return if d.abs() < 0.5 { 1.0 } else { 0.0 };
    }
    normal_cdf((d + 0.5) / sigma) - normal_cdf((d - 0.5) / sigma)
}

/// The nodes and weights of the five-point Gauss–Legendre rule on `n` equal
/// pieces from `a` to `b`. The rule's closed forms: `±⅓·√(5 ∓ 2√(10/7))`
/// with `(322 ± 13√70) / 900`, and 0 with `128 / 225`.
fn gauss_legendre_nodes(a: f64, b: f64, n: u32) -> Vec<(f64, f64)> {
    let inner = (5.0 - 2.0 * (10.0_f64 / 7.0).sqrt()).sqrt() / 3.0;
    let outer = (5.0 + 2.0 * (10.0_f64 / 7.0).sqrt()).sqrt() / 3.0;
    let inner_weight = (322.0 + 13.0 * 70.0_f64.sqrt()) / 900.0;
    let outer_weight = (322.0 - 13.0 * 70.0_f64.sqrt()) / 900.0;
    let rule = [
        (0.0, 128.0 / 225.0),
        (inner, inner_weight),
        (-inner, inner_weight),
        (outer, outer_weight),
        (-outer, outer_weight),
    ];
    let width = (b - a) / f64::from(n);
    (0..n)
        .flat_map(|k| {
            let mid = a + (f64::from(k) + 0.5) * width;
            rule.map(|(node, weight)| (mid + node * width / 2.0, weight * width / 2.0))
        })
        .collect()
}

thread_local! {
    /// The cells drawn on this thread, as [`Cache`] bounds them.
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

/// The cells of `key`, from this thread's cache, computed by `make` and
/// kept where it holds none; computed and not kept where the cache is in
/// use already. `None`, and nothing kept, where `make` gives none.
fn cached(key: Vec<u64>, make: impl FnOnce() -> Option<Slices>) -> Option<Arc<Slices>> {
    CACHE.with(|cache| match cache.try_borrow_mut() {
        Ok(mut cache) => cache.get(key, make),
        Err(_) => make().map(Arc::new),
    })
}

/// How many shadows' cells this thread's cache keeps.
#[cfg(test)]
pub(crate) fn kept() -> usize {
    CACHE.with(|cache| cache.borrow().len())
}

/// The cells computed so far, at most [`CACHE_BOUND`] bytes of them: the
/// least recently used dropped first, never the one used last.
#[derive(Default)]
struct Cache {
    entries: HashMap<Vec<u64>, Entry>,
    clock: u64,
}

/// One key's cells, the bytes they take and when they were last used.
struct Entry {
    slices: Arc<Slices>,
    bytes: usize,
    used: u64,
}

impl Cache {
    /// The cells of `key`, computed by `make` where none are kept; `None`,
    /// and nothing kept, where `make` gives none.
    fn get(&mut self, key: Vec<u64>, make: impl FnOnce() -> Option<Slices>) -> Option<Arc<Slices>> {
        self.clock = self.clock.wrapping_add(1);
        let now = self.clock;
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.used = now;
            return Some(Arc::clone(&entry.slices));
        }
        let slices = Arc::new(make()?);
        let bytes = slices
            .bytes()
            .saturating_add(key.len().saturating_mul(size_of::<u64>()))
            .saturating_add(size_of::<Entry>());
        self.entries.insert(
            key,
            Entry {
                slices: Arc::clone(&slices),
                bytes,
                used: now,
            },
        );
        while self.bytes() > CACHE_BOUND {
            let oldest = self
                .entries
                .iter()
                .filter(|(_, entry)| entry.used != now)
                .min_by_key(|(_, entry)| entry.used)
                .map(|(key, _)| key.clone());
            match oldest {
                Some(key) => {
                    self.entries.remove(&key);
                }
                None => break,
            }
        }
        Some(slices)
    }

    /// The keys kept.
    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries.len()
    }

    /// The bytes the kept cells take.
    fn bytes(&self) -> usize {
        self.entries
            .values()
            .map(|entry| entry.bytes)
            .fold(0, usize::saturating_add)
    }
}

#[cfg(test)]
pub(crate) mod tests;
