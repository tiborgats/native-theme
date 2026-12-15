//! A part's shadows as one mesh of our own (the 0.8.3 spec, E10).
//!
//! A `ShadowLayer` of the model is CSS's box shadow (CSS Backgrounds and Borders Module Level 3,
//! W3C Candidate Recommendation Draft, 11 March 2024): its section 6.1.1 for its shape (the part's
//! box grown by the spread, the corner radii grown by it, a growth larger than a radius first
//! multiplied by `1 + (r - 1)³` where `r` is the radius over the growth, a shrunk radius floored at
//! zero), 6.1.2 for its blur (a Gaussian whose standard deviation is half the blur) and 4.5 for
//! radii that do not fit their box. A pixel's value is the layer's mean over the pixel's square, the formula
//! `tools/test-fixtures/src/shadow.rs` states and the tests compare with: along one axis in closed
//! form (the Gaussian's integrals through `erfc`), across a rounded corner the rows of the
//! corner's square summed by Gauss–Legendre quadrature.
//!
//! All of a part's layers of one kind are one mesh, each vertex and cell holding them laid over
//! each other and rounded to bytes once, as one image of the shadows is. A layer whose standard
//! deviation is two physical pixels or more is drawn in rings round the part, [`RING_STEP`]
//! standard deviations apart: the first ring the part's outline grown by half of epaint's soft
//! edge, the last three standard deviations beyond the shadow's own box. Along a straight side,
//! where the value no longer changes, the vertices thin out to the side's two ends. What a
//! rounded corner cuts off is read from a table of the corner, [`TABLE_STEP`] standard deviations
//! apart, bilinearly. A layer with a smaller standard deviation, one without a blur among them, is
//! drawn in cells: flat quads on whole physical pixels next to the part, as far as it reaches,
//! each the formula's mean over its pixel, equal neighbours of a row joined; the rings begin
//! beyond them.
//!
//! A pixel whose centre lies less than half of epaint's soft edge from the part's outline is one
//! cell holding the outer layers laid over each other, its alpha times `(1 − c) / (1 − c·O)`,
//! where `c` is the share epaint's soft edge gives the part at that centre and `O` is what the part
//! draws over its own edge ([`Under::cover`]): once the part is drawn over it, the pixel holds the
//! part and the shadow mixed by `c`. An inner layer leaves these pixels clear.
//!
//! The meshes are kept in a cache of the thread's ([`CACHE_BOUND`]), by the box's size and its
//! place between two physical pixels, the corners, the layers and [`Under`], so a part that does not
//! change computes none.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};
use std::sync::Arc;

use egui::epaint::{Color32, Mesh, Pos2};
use native_theme::{CornerRadius, PartStated, PartStyle, ShadowLayer};

/// How far from a pixel, in standard deviations of the blur, the formula still looks: the
/// Gaussian's share beyond is `Φ(−5)`, 2.9e-7, far below one step of 255 (the iced connector's
/// `shadow::REACH`). Also how far from a corner its table reaches, and where a straight side's
/// value no longer changes.
const REACH: f64 = 5.0;

/// How far beyond the shadow's own box the rings reach, in standard deviations: three (the 0.8.3
/// spec, E10; T2 measured the mesh within one step of 255 with it, `tests/shadow_trials.rs`).
const RING_REACH: f64 = 3.0;

/// How far apart the rings, and the vertices along a ring, stand, in standard deviations: T2
/// measured 0.09 within one step of 255 (at most 0.97/255) and 0.18 past it (the 0.8.3 spec, E10,
/// O2).
const RING_STEP: f64 = 0.09;

/// How far apart a corner's table holds its cut, in standard deviations: half the rings' step
/// (the 0.8.3 spec's E10, Settled, "Measure first").
const TABLE_STEP: f64 = 0.045;

/// The standard deviation, in physical pixels, below which a layer is drawn in cells, not rings:
/// two, the least T2 measured the rings at (blur 4; the 0.8.3 spec's E10, Settled, Q1).
const RINGS_FROM: f64 = 2.0;

/// The standard deviation below which a corner is summed between the pixel's own edges, as the
/// reference sums it, and not on rows shared by all pixels (the iced connector's `shadow::FINE`,
/// measured there within 1.44e-5 of the reference either side of it).
const FINE: f64 = 0.025;

/// The most the cache holds, in bytes (the iced connector's `shadow::CACHE_BOUND`, one bound in
/// both connectors).
const CACHE_BOUND: usize = 8 * 1024 * 1024;

/// The steps per pixel of the grid a box's edges are put on before they are keyed (the iced
/// connector's `shadow::GRID`): an `f32` place times an `f32` scale carries noise of some 1e-4 of a
/// pixel, which would split one place into many keys.
const GRID: f64 = 1024.0;

/// How far beyond half the soft edge the edge's pixels reach, in physical pixels: a 64th, far
/// above the rounding of an `f32` vertex (a 2048th of a pixel at 4096 px) and far below a pixel,
/// so that a pixel's centre on half the soft edge is the edge's and on no ring.
const EDGE_SLACK: f64 = 1.0 / 64.0;

/// Two rings' distances, or two places' coordinates, closer than this, in physical pixels, are one:
/// a millionth, far below what a vertex's `f32` place holds.
const SAME: f64 = 1.0e-6;

/// What a part's shadows are drawn with besides their layers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Under {
    /// Physical pixels per point: `FullOutput::pixels_per_point` in the plugin,
    /// `Ui::pixels_per_point` in a widget.
    pub pixels_per_point: f32,
    /// The width of epaint's soft edge in physical pixels
    /// (`TessellationOptions::feathering_size_in_pixels`); 0 where it is off.
    pub feather: f32,
    /// The alpha of what the part draws over its own edge: the fill's, under a stroke
    /// `1 − (1 − f)(1 − s)`, 0 with neither.
    pub cover: f32,
    /// Where, in points, the shadows can be seen: the painter's clip rectangle in a widget
    /// (`Ui::clip_rect`), the shape's own (`ClippedShape::clip_rect`) in the plugin;
    /// `Rect::EVERYTHING` for all of them. The pixels a layer drawn in cells has outside it are
    /// left out, so that a box larger than the clip costs no more than the clip holds.
    pub clip: egui::Rect,
}

/// The shadows `layers` of a part whose box is `rect`, its corners' radii `corners` (top left, top
/// right, bottom right, bottom left, as `CornerRadius::PerCorner` lists them; an infinite radius
/// is half the shorter side): with `inset` false the outer layers, which are painted under the
/// part, with `inset` true the inner ones, which are painted over its fill. One `Shape::Mesh`,
/// the layers from the back to the front (the model lists them from the front);
/// `Shape::Noop` where there is no such layer, or `rect` or the scale is not a finite size. A
/// layer with a number that is not finite is left out.
pub fn shadow_shape(
    rect: egui::Rect,
    corners: [f32; 4],
    layers: &[ShadowLayer],
    inset: bool,
    under: Under,
) -> egui::Shape {
    match placed(rect, corners, layers, inset, under, Cuts::Tabulated) {
        Some((mesh, delta)) => {
            let mut shape = egui::Shape::Mesh(mesh);
            shape.translate(delta);
            shape
        }
        None => egui::Shape::Noop,
    }
}

/// A part's corners' radii as [`shadow_shape`] takes them, where stated: square corners 0, a pill
/// infinite; `None` where they are unstated or concentric, which needs the container's.
#[must_use]
pub fn corners_of(part: &PartStyle) -> Option<[f32; 4]> {
    if !part.stated.contains(PartStated::CORNERS) {
        return None;
    }
    match part.corners.radius {
        CornerRadius::None => Some([0.0; 4]),
        CornerRadius::Uniform(r) => Some([r; 4]),
        CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        } => Some([top_left, top_right, bottom_right, bottom_left]),
        CornerRadius::Pill => Some([f32::INFINITY; 4]),
        _ => None,
    }
}

/// How the rings read what a rounded corner cuts off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cuts {
    /// Summed on the corner's rows at each vertex.
    Direct,
    /// Read from the corner's table.
    Tabulated,
}

/// The mesh of [`shadow_shape`] at its place between two physical pixels, from the cache, and
/// the move that puts it on `rect`.
fn placed(
    rect: egui::Rect,
    corners: [f32; 4],
    layers: &[ShadowLayer],
    inset: bool,
    under: Under,
    cuts: Cuts,
) -> Option<(Arc<Mesh>, egui::Vec2)> {
    let ppp = f64::from(under.pixels_per_point);
    if !(ppp.is_finite() && ppp > 0.0) {
        return None;
    }
    let layers: Vec<Layer> = layers
        .iter()
        .filter(|layer| layer.inset == inset)
        .filter_map(|layer| Layer::of(layer, ppp))
        .collect();
    if layers.is_empty() {
        return None;
    }
    let edges = [rect.min.x, rect.min.y, rect.max.x, rect.max.y]
        .map(|v| (f64::from(v) * ppp * GRID).round() / GRID);
    if edges.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let [left, top, right, bottom] = edges;
    let origin = (left.floor(), top.floor());
    let (width, height) = (right - left, bottom - top);
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let half = 0.5 * width.min(height);
    let radii = corners.map(|r| {
        let r = f64::from(r) * ppp;
        if r.is_nan() { 0.0 } else { r.clamp(0.0, half) }
    });
    let part = Shape {
        left: left - origin.0,
        top: top - origin.1,
        right: right - origin.0,
        bottom: bottom - origin.1,
        radii,
    }
    .fitted();
    let feather = f64::from(under.feather);
    let feather = if feather.is_finite() && feather > 0.0 {
        feather
    } else {
        0.0
    };
    let cover = f64::from(under.cover);
    let cover = if cover.is_finite() {
        cover.clamp(0.0, 1.0)
    } else {
        0.0
    };
    // How far past the part a layer reaches, as its cells do, and the soft edge: the clip, a
    // pixel wider on each side for the soft edge of its own pixels, holds every pixel that can
    // be seen; where it holds the whole reach the mesh is the whole one, else only the cells
    // within it are drawn.
    let reach = layers
        .iter()
        .map(|layer| (0.5 + REACH * layer.sigma() + layer.extent() + 1.0).ceil())
        .fold(0.0_f64, f64::max)
        + feather;
    let reached = part.grown_box(reach);
    let clip = [
        under.clip.min.x,
        under.clip.min.y,
        under.clip.max.x,
        under.clip.max.y,
    ]
    .map(|v| f64::from(v) * ppp);
    let [cl, ct, cr, cb] = clip;
    if [cl, ct, cr, cb].iter().any(|v| v.is_nan()) {
        return None;
    }
    // the first and the last pixel of each axis, inclusive
    let window = [
        (cl - origin.0).floor() - 1.0,
        (ct - origin.1).floor() - 1.0,
        (cr - origin.0).ceil(),
        (cb - origin.1).ceil(),
    ];
    let [wl, wt, wr, wb] = window;
    let (wr, wb) = (wr + 1.0, wb + 1.0);
    if reached[0] >= wr || reached[2] <= wl || reached[1] >= wb || reached[3] <= wt {
        return None;
    }
    let window = (reached[0] < wl || reached[1] < wt || reached[2] > wr || reached[3] > wb)
        .then_some(window);
    let mut key = vec![
        0,
        u64::from(inset),
        u64::from(cuts == Cuts::Tabulated),
        feather.to_bits(),
        cover.to_bits(),
        ppp.to_bits(),
    ];
    key.extend([part.left, part.top, part.right, part.bottom].map(f64::to_bits));
    key.extend(part.radii.map(f64::to_bits));
    if let Some(window) = window {
        key.extend(window.map(f64::to_bits));
    }
    for layer in &layers {
        key.extend(
            [layer.offset_x, layer.offset_y, layer.blur, layer.spread]
                .into_iter()
                .chain(layer.color)
                .map(f64::to_bits),
        );
    }
    let built = Built {
        part,
        layers: &layers,
        inset,
        feather,
        cover,
        ppp,
        cuts,
        window,
    };
    let mesh = cached_mesh(key, || built.mesh())?;
    let delta = egui::vec2((origin.0 / ppp) as f32, (origin.1 / ppp) as f32);
    Some((mesh, delta))
}

/// One shadow, in physical pixels, as the model's `ShadowLayer` states it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layer {
    offset_x: f64,
    offset_y: f64,
    /// Twice the Gaussian's standard deviation.
    blur: f64,
    spread: f64,
    /// Red, green, blue (gamma-encoded) and straight alpha, each from 0 to 1.
    color: [f64; 4],
}

impl Layer {
    /// `layer` at `ppp` physical pixels per point; `None` where a number is not finite. A
    /// negative blur is none, a colour channel is held within 0 to 1.
    fn of(layer: &ShadowLayer, ppp: f64) -> Option<Self> {
        let finite = |v: f32| Some(f64::from(v)).filter(|v| v.is_finite());
        let channel = |v: f32| finite(v).map(|v| v.clamp(0.0, 1.0));
        let c = layer.color;
        Some(Self {
            offset_x: finite(layer.offset_x)? * ppp,
            offset_y: finite(layer.offset_y)? * ppp,
            blur: finite(layer.blur)?.max(0.0) * ppp,
            spread: finite(layer.spread)? * ppp,
            color: [channel(c.r)?, channel(c.g)?, channel(c.b)?, channel(c.a)?],
        })
    }

    /// The Gaussian's standard deviation: half the blur.
    fn sigma(&self) -> f64 {
        self.blur / 2.0
    }

    /// How far from the part's outline the layer reaches before its blur: the spread, where it
    /// grows the shadow's box away from the outline (out of an outer layer's part, into an inner
    /// one's), and the offset.
    fn extent(&self) -> f64 {
        self.spread.max(0.0) + self.offset_x.hypot(self.offset_y)
    }

    /// The layer's own box over the part `part`: the part grown by the spread (an inner layer's
    /// shrunk by it), then moved by the offset.
    fn cast(&self, part: &Shape, inset: bool) -> Shape {
        let growth = if inset { -self.spread } else { self.spread };
        part.grown(growth).moved(self.offset_x, self.offset_y)
    }
}

/// Everything one mesh is computed from.
struct Built<'a> {
    part: Shape,
    layers: &'a [Layer],
    inset: bool,
    feather: f64,
    cover: f64,
    ppp: f64,
    cuts: Cuts,
    /// The pixels that can be seen, as the first and the last column and row `[left, top,
    /// right, bottom]` in the part's pixels, where they do not hold all the layers reach: cells
    /// outside them are left out.
    window: Option<[f64; 4]>,
}

impl Built<'_> {
    /// The mesh, every vertex and cell all layers laid over each other and rounded to bytes once,
    /// as one image of the shadows is: the whole pixels next to the part that a layer drawn in
    /// cells reaches, as cells; beyond them rings at the places each layer drawn in rings needs
    /// (inside the part for inner layers); then the pixels the outline crosses.
    fn mesh(&self) -> Mesh {
        let mut mesh = Mesh::default();
        let fields: Vec<(Layer, Field)> = self
            .layers
            .iter()
            .rev()
            .map(|layer| {
                let cast = layer.cast(&self.part, self.inset);
                let rings = layer.sigma() >= RINGS_FROM;
                let cuts = if rings { self.cuts } else { Cuts::Direct };
                (*layer, Field::new(cast, layer.sigma(), cuts))
            })
            .collect();
        let width = fields
            .iter()
            .filter(|(layer, _)| layer.sigma() < RINGS_FROM)
            .map(|(layer, _)| (0.5 + REACH * layer.sigma() + layer.extent() + 1.0).ceil())
            .fold(0.0_f64, f64::max);
        let bound = self.bound();
        let deepest = 0.5 * self.part.width().min(self.part.height());
        let ring_start = if self.inset {
            bound - width
        } else {
            bound + width
        };
        let ringed = fields.iter().any(|(layer, _)| layer.sigma() >= RINGS_FROM)
            && !(self.inset && -ring_start >= deepest);
        if width > 0.0 || !ringed {
            let (lo, hi) = match (self.inset, ringed) {
                (true, true) => (ring_start, bound),
                (true, false) => (f64::NEG_INFINITY, bound),
                (false, _) => (bound, ring_start),
            };
            self.cells(&mut mesh, &fields, lo, hi);
        }
        if ringed {
            self.rings(&mut mesh, &fields, ring_start);
        }
        if !self.inset && self.feather > 0.0 {
            self.edge(&mut mesh, &fields);
        }
        mesh
    }

    /// The layers laid over each other from the back, premultiplied, each layer's coverage
    /// `coverage(i, field)` of the `i`th field: its colour's alpha times its coverage, an inner
    /// layer's times what its box leaves uncovered.
    fn laid(
        &self,
        fields: &[(Layer, Field)],
        mut coverage: impl FnMut(usize, &Field) -> f64,
    ) -> [f64; 4] {
        let mut laid = [0.0_f64; 4];
        for (i, (layer, field)) in fields.iter().enumerate() {
            let covered = coverage(i, field);
            let shown = if self.inset { 1.0 - covered } else { covered };
            let a = layer.color[3] * shown;
            let [r, g, b, alpha] = laid;
            let [cr, cg, cb, _] = layer.color;
            laid = [
                cr * a + r * (1.0 - a),
                cg * a + g * (1.0 - a),
                cb * a + b * (1.0 - a),
                a + alpha * (1.0 - a),
            ];
        }
        laid
    }

    /// A point in physical pixels as a vertex's place, in points.
    fn pos(&self, x: f64, y: f64) -> Pos2 {
        Pos2::new((x / self.ppp) as f32, (y / self.ppp) as f32)
    }

    /// The signed distance from which a pixel's centre counts as the part's own, inside it:
    /// within half the soft edge of the outline the pixel is the edge's.
    fn edge_half(&self) -> f64 {
        0.5 * self.feather
    }

    /// The signed distance from the outline where the layers' own pixels begin: half the soft
    /// edge outside it (inside it for an inner layer), moved by [`EDGE_SLACK`] towards the
    /// edge's pixels, so that a centre on that line, as a box on the pixel grid has a row of, is
    /// the edge's (an inner layer's own) and lies on no ring, whose edge a rasteriser gives to one
    /// side only.
    fn bound(&self) -> f64 {
        if self.feather <= 0.0 {
            return 0.0;
        }
        if self.inset {
            EDGE_SLACK - self.edge_half()
        } else {
            self.edge_half() + EDGE_SLACK
        }
    }

    /// Rings round the part from `from` outwards (inwards for inner layers), at the rings and the
    /// places of every layer drawn in rings, each vertex the layers' values at its place laid
    /// over each other; the inner layers' innermost ring closed by a fan to the part's centre.
    fn rings(&self, mesh: &mut Mesh, fields: &[(Layer, Field)], from: f64) {
        let part = &self.part;
        let deepest = 0.5 * part.width().min(part.height());
        let ringed: Vec<(f64, f64, &Field)> = fields
            .iter()
            .filter(|(layer, _)| layer.sigma() >= RINGS_FROM)
            .map(|(layer, field)| {
                let step = RING_STEP * layer.sigma();
                let reach = RING_REACH * layer.sigma() + layer.extent();
                let to = if self.inset {
                    -(reach.min(deepest)).max(-from)
                } else {
                    reach.max(from + step)
                };
                (step, to, field)
            })
            .collect();
        let farthest = ringed
            .iter()
            .fold(from.abs(), |m, (_, to, _)| m.max(to.abs()));
        let mut distances = Vec::new();
        let mut each = Vec::new();
        for (step, to, field) in &ringed {
            let count = pieces((to - from).abs(), *step);
            distances
                .extend((0..=count).map(|k| from + (to - from) * f64::from(k) / f64::from(count)));
            each.push(Stations::new(
                part,
                &field.cast,
                field.sigma,
                *step,
                farthest,
            ));
        }
        distances.sort_by(f64::total_cmp);
        if self.inset {
            distances.reverse();
        }
        distances.dedup_by(|a, b| (*a - *b).abs() < SAME);
        let stations = Stations::merged(&each);
        // A mesh past `u32`'s indices is not drawn.
        let (Ok(first), Ok(per_ring), Ok(count)) = (
            u32::try_from(mesh.vertices.len()),
            u32::try_from(stations.len()),
            u32::try_from(distances.len().saturating_sub(1)),
        ) else {
            return;
        };
        // The next station round the ring, the last one's the first.
        let next = |i: u32| {
            let j = i.saturating_add(1);
            if j < per_ring { j } else { 0 }
        };
        for &d in &distances {
            // Each side of the ring lies on one row or one column: each field's share once.
            let shares: Vec<[f64; 4]> = fields
                .iter()
                .map(|(_, field)| {
                    [
                        field.share_y(part.top - d),
                        field.share_x(part.right + d),
                        field.share_y(part.bottom + d),
                        field.share_x(part.left - d),
                    ]
                })
                .collect();
            for station in stations.iter() {
                let (x, y) = part.station(*station, d);
                let laid = self.laid(fields, |i, field| {
                    let Some([top, right, bottom, left]) = shares.get(i).copied() else {
                        return field.coverage(x, y);
                    };
                    let (share_x, share_y) = match station {
                        Station::Side(0, _) => (None, Some(top)),
                        Station::Side(1, _) => (Some(right), None),
                        Station::Side(2, _) => (None, Some(bottom)),
                        Station::Side(_, _) => (Some(left), None),
                        Station::Arc(..) => (None, None),
                    };
                    field.coverage_given(x, y, share_x, share_y)
                });
                mesh.colored_vertex(self.pos(x, y), laid_premultiplied(laid));
            }
        }
        let at = |ring: u32, i: u32| {
            first
                .saturating_add(ring.saturating_mul(per_ring))
                .saturating_add(i)
        };
        for ring in 0..count {
            for i in 0..per_ring {
                let j = next(i);
                let (a, b) = (at(ring, i), at(ring, j));
                let (c, d) = (at(ring.saturating_add(1), j), at(ring.saturating_add(1), i));
                mesh.add_triangle(a, b, c);
                mesh.add_triangle(a, c, d);
            }
        }
        if self.inset {
            let (x, y) = (
                0.5 * (part.left + part.right),
                0.5 * (part.top + part.bottom),
            );
            let laid = self.laid(fields, |_, field| field.coverage(x, y));
            let Ok(centre) = u32::try_from(mesh.vertices.len()) else {
                return;
            };
            mesh.colored_vertex(self.pos(x, y), laid_premultiplied(laid));
            for i in 0..per_ring {
                mesh.add_triangle(centre, at(count, i), at(count, next(i)));
            }
        }
    }

    /// Cells: each pixel whose centre's signed distance from the outline lies from `lo` up to
    /// `hi`, holding the layers' means over it laid over each other.
    fn cells(&self, mesh: &mut Mesh, fields: &[(Layer, Field)], lo: f64, hi: f64) {
        let mut runs = Runs::default();
        self.part.band(lo, hi, self.window, |px, py, _| {
            let (x, y) = (f64::from(px) + 0.5, f64::from(py) + 0.5);
            let laid = self.laid(fields, |_, field| field.coverage(x, y));
            runs.push(px, py, laid_premultiplied(laid));
        });
        runs.flush();
        runs.into_mesh(mesh, self.ppp);
    }

    /// The pixels whose centre lies within half the soft edge of the outline: one cell each,
    /// holding the outer layers laid over each other from the back, its alpha times `(1 − c) / (1
    /// − c·O)`.
    fn edge(&self, mesh: &mut Mesh, fields: &[(Layer, Field)]) {
        let half = self.edge_half();
        let mut runs = Runs::default();
        self.part
            .band(-half, self.bound(), self.window, |px, py, d| {
                let (x, y) = (f64::from(px) + 0.5, f64::from(py) + 0.5);
                let c = (0.5 - d / self.feather).clamp(0.0, 1.0);
                let kept = (1.0 - c) / (1.0 - c * self.cover);
                let laid = self.laid(fields, |_, field| field.coverage(x, y));
                let color = if kept.is_finite() {
                    laid_premultiplied(laid.map(|v| v * kept))
                } else {
                    Color32::TRANSPARENT
                };
                runs.push(px, py, color);
            });
        runs.flush();
        runs.into_mesh(mesh, self.ppp);
    }
}

/// A premultiplied colour and alpha, each from 0 to 1, in bytes.
fn laid_premultiplied(v: [f64; 4]) -> Color32 {
    let byte = |v: f64| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    let [r, g, b, a] = v.map(byte);
    Color32::from_rgba_premultiplied(r.min(a), g.min(a), b.min(a), a)
}

/// Runs of equal cells along a row, gathered in the order the pixels come.
#[derive(Default)]
struct Runs {
    done: Vec<(i32, i32, i32, Color32)>,
    open: Option<(i32, i32, i32, Color32)>,
}

impl Runs {
    /// The pixel `(px, py)` of `color`: joined to the open run where it follows it in the same
    /// colour; a clear pixel ends the run.
    fn push(&mut self, px: i32, py: i32, color: Color32) {
        if let Some((y, from, to, c)) = self.open.as_mut()
            && *y == py
            && *to == px
            && *c == color
        {
            *to = px.saturating_add(1);
            *from = (*from).min(px);
            return;
        }
        self.flush();
        if color.a() > 0 {
            self.open = Some((py, px, px.saturating_add(1), color));
        }
    }

    /// The open run, closed.
    fn flush(&mut self) {
        if let Some(run) = self.open.take() {
            self.done.push(run);
        }
    }

    /// Each run as one quad of its colour, in points.
    fn into_mesh(self, mesh: &mut Mesh, ppp: f64) {
        for (y, from, to, color) in self.done {
            let point = |x: i32, y: i32| {
                Pos2::new((f64::from(x) / ppp) as f32, (f64::from(y) / ppp) as f32)
            };
            mesh.add_colored_rect(
                egui::Rect::from_min_max(point(from, y), point(to, y.saturating_add(1))),
                color,
            );
        }
    }
}

/// A box with rounded corners by its edges, in physical pixels; its radii top left, top right,
/// bottom right, bottom left.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    radii: [f64; 4],
}

/// A corner's radius when its box grows by `growth` (shrinks where negative): CSS Backgrounds 3, section 6.1.1.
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

/// A place on every ring: on a corner's arc at an angle, or on a side at a coordinate along it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Station {
    /// Corner 0 to 3 (top left clockwise), the angle from the arc's centre.
    Arc(usize, f64),
    /// Side 0 to 3 (top, right, bottom, left), the coordinate along it.
    Side(usize, f64),
}

/// The places each ring has a vertex at, the same on every ring, so that two rings join in quads.
struct Stations(Vec<Station>);

impl Stations {
    /// The places for a layer of `sigma` whose box is `cast` round `part`, `step` apart on the
    /// farthest ring, `farthest` from the outline: along each arc at even angles, along each side
    /// where its value changes, up to [`REACH`] standard deviations past the cast's corner, and at
    /// the two ends of the stretch between, where it does not.
    fn new(part: &Shape, cast: &Shape, sigma: f64, step: f64, farthest: f64) -> Self {
        let longest = part.radii.iter().fold(0.0_f64, |m, r| m.max(*r)) + farthest;
        let arc_steps = pieces(longest * FRAC_PI_2, step);
        let flat = 0.5 + REACH * sigma;
        let [p0, p1, p2, p3] = part.radii;
        let [c0, c1, c2, c3] = cast.radii;
        let sides = [
            (
                (part.left + p0, part.right - p1),
                (cast.left + c0 + flat, cast.right - c1 - flat),
            ),
            (
                (part.top + p1, part.bottom - p2),
                (cast.top + c1 + flat, cast.bottom - c2 - flat),
            ),
            (
                (part.right - p2, part.left + p3),
                (cast.left + c3 + flat, cast.right - c2 - flat),
            ),
            (
                (part.bottom - p3, part.top + p0),
                (cast.top + c0 + flat, cast.bottom - c3 - flat),
            ),
        ];
        let mut stations = Vec::new();
        for (n, ((a, b), still)) in sides.into_iter().enumerate() {
            let start = match n {
                0 => PI,
                1 => 1.5 * PI,
                2 => 0.0,
                _ => FRAC_PI_2,
            };
            for k in 0..=arc_steps {
                let angle = start + FRAC_PI_2 * f64::from(k) / f64::from(arc_steps);
                stations.push(Station::Arc(n, angle));
            }
            stations.extend(
                along(a, b, still, step)
                    .into_iter()
                    .map(|s| Station::Side(n, s)),
            );
        }
        Self(stations)
    }

    /// The places of all of `each`, in the order round the ring, each once.
    fn merged(each: &[Stations]) -> Self {
        let mut stations = Vec::new();
        for n in 0..4 {
            let mut arcs = Vec::new();
            let mut sides = Vec::new();
            for station in each.iter().flat_map(Stations::iter) {
                match *station {
                    Station::Arc(m, angle) if m == n => arcs.push(angle),
                    Station::Side(m, s) if m == n => sides.push(s),
                    _ => {}
                }
            }
            arcs.sort_by(f64::total_cmp);
            arcs.dedup_by(|a, b| (*a - *b).abs() < SAME);
            sides.sort_by(f64::total_cmp);
            sides.dedup_by(|a, b| (*a - *b).abs() < SAME);
            // The bottom side runs from the right, the left one from the bottom.
            if n >= 2 {
                sides.reverse();
            }
            stations.extend(arcs.into_iter().map(|angle| Station::Arc(n, angle)));
            stations.extend(sides.into_iter().map(|s| Station::Side(n, s)));
        }
        Self(stations)
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn iter(&self) -> std::slice::Iter<'_, Station> {
        self.0.iter()
    }
}

/// The coordinates strictly between `a` and `b`, in the order from `a`: at most `step` apart,
/// but for the stretch `still` (from its lower to its higher end), where only its two ends are.
fn along(a: f64, b: f64, still: (f64, f64), step: f64) -> Vec<f64> {
    let (lo, hi) = ordered(a, b);
    if hi <= lo {
        return Vec::new();
    }
    let (s0, s1) = (still.0.max(lo), still.1.min(hi));
    let marks: Vec<f64> = if s0 < s1 {
        vec![lo, s0, s1, hi]
    } else {
        vec![lo, hi]
    };
    let mut points = Vec::new();
    for (i, pair) in marks.windows(2).enumerate() {
        let [p, q] = pair else { continue };
        let n = if s0 < s1 && i == 1 {
            1
        } else {
            pieces(q - p, step)
        };
        points.extend((1..=n).map(|k| p + (q - p) * f64::from(k) / f64::from(n)));
    }
    points.pop();
    if a > b {
        points.reverse();
    }
    points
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

    /// The shape with its radii scaled to fit it: CSS Backgrounds 3, section 4.5.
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
            radii: self.radii,
        }
    }

    /// The four corners, from the top left clockwise.
    fn corners(&self) -> [Corner; 4] {
        let [tl, tr, br, bl] = self.radii;
        [
            Corner::new(tl, self.left + tl, self.top + tl, -1.0, -1.0),
            Corner::new(tr, self.right - tr, self.top + tr, 1.0, -1.0),
            Corner::new(br, self.right - br, self.bottom - br, 1.0, 1.0),
            Corner::new(bl, self.left + bl, self.bottom - bl, -1.0, 1.0),
        ]
    }

    /// The signed distance of `(x, y)` from the outline: positive outside, negative inside.
    fn distance(&self, x: f64, y: f64) -> f64 {
        for corner in self.corners() {
            let (u, v) = (
                corner.side_x * (x - corner.cx),
                corner.side_y * (y - corner.cy),
            );
            if u > 0.0 && v > 0.0 {
                return u.hypot(v) - corner.radius;
            }
        }
        let dx = (self.left - x).max(x - self.right);
        let dy = (self.top - y).max(y - self.bottom);
        dx.max(dy)
    }

    /// Where `station` lies on the ring `d` from the outline (inside where negative): an arc's
    /// radius grows by `d`, and where it would fall below 0 the arc's centre moves inwards
    /// instead, so the ring is the outline moved by `d` along its normal.
    fn station(&self, station: Station, d: f64) -> (f64, f64) {
        let corners = self.corners();
        let moved = |n: usize| {
            corners.get(n).map(|c| {
                let shift = (-d - c.radius).max(0.0);
                (
                    c.cx - c.side_x * shift,
                    c.cy - c.side_y * shift,
                    (c.radius + d).max(0.0),
                )
            })
        };
        match station {
            Station::Arc(n, angle) => moved(n).map_or((self.left, self.top), |(cx, cy, r)| {
                (cx + r * angle.cos(), cy + r * angle.sin())
            }),
            Station::Side(n, s) => {
                let (from, to) = match n {
                    0 => (0, 1),
                    1 => (1, 2),
                    2 => (2, 3),
                    _ => (3, 0),
                };
                let (Some(a), Some(b)) = (moved(from), moved(to)) else {
                    return (self.left, self.top);
                };
                let held = |s: f64, p: f64, q: f64| {
                    let (lo, hi) = ordered(p, q);
                    s.max(lo).min(hi)
                };
                match n {
                    0 => (held(s, a.0, b.0), self.top - d),
                    1 => (self.right + d, held(s, a.1, b.1)),
                    2 => (held(s, a.0, b.0), self.bottom + d),
                    _ => (self.left - d, held(s, a.1, b.1)),
                }
            }
        }
    }

    /// The box `[left, top, right, bottom]` of the shape grown by `growth` on every side.
    fn grown_box(&self, growth: f64) -> [f64; 4] {
        [
            self.left - growth,
            self.top - growth,
            self.right + growth,
            self.bottom + growth,
        ]
    }

    /// The stretch `(from, to)` of the row at `y` whose points lie less than `t` from the
    /// outline ([`Self::distance`]): the shape grown by `t` (shrunk where `t` is negative), each
    /// corner's radius grown by `t` about its centre, square where that is not above 0, as the
    /// points within a distance of a convex shape lie; `None` where the row misses it.
    fn span(&self, t: f64, y: f64) -> Option<(f64, f64)> {
        let [tl, tr, br, bl] = self.radii;
        if !(y > self.top - t && y < self.bottom + t) {
            return None;
        }
        // how far in from the grown side the row's end lies, at a corner of radius `r` whose
        // centre is `dy` past the row, on the row's side
        let cut = |r: f64, dy: f64| {
            let grown = r + t;
            if grown <= 0.0 || dy <= 0.0 {
                return 0.0;
            }
            grown - (grown * grown - dy * dy).max(0.0).sqrt()
        };
        let left = self.left - t + cut(tl, self.top + tl - y).max(cut(bl, y - (self.bottom - bl)));
        let right =
            self.right + t - cut(tr, self.top + tr - y).max(cut(br, y - (self.bottom - br)));
        (left < right).then_some((left, right))
    }

    /// Each pixel whose centre's signed distance from the outline `d` lies from `lo` up to
    /// `hi`, and within `window` (its first and last column and row, `[left, top, right,
    /// bottom]`) where given, handed to `visit`
    /// with `d`, row by row from the top, each row from the left. Each row looks only at the
    /// pixels a pixel or less from its stretch closer than `hi` ([`Self::span`]) that lie not
    /// more than a pixel inside its stretch closer than `lo`.
    fn band(
        &self,
        lo: f64,
        hi: f64,
        window: Option<[f64; 4]>,
        mut visit: impl FnMut(i32, i32, f64),
    ) {
        let pixel = |v: f64| v.floor() as i32;
        let [wl, wt, wr, wb] = window.unwrap_or([
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::INFINITY,
        ]);
        let rows = (
            pixel((self.top - hi - 1.0).max(wt)),
            pixel((self.bottom + hi + 1.0).min(wb)),
        );
        for py in rows.0..=rows.1 {
            let y = f64::from(py) + 0.5;
            let Some((from, to)) = self.span(hi, y) else {
                continue;
            };
            let (x0, x1) = (pixel((from - 1.0).max(wl)), pixel((to + 1.0).min(wr)));
            let inner = if lo.is_finite() {
                self.span(lo, y)
                    .map(|(a, b)| (pixel(a + 1.0), pixel(b - 1.0)))
                    .filter(|(a, b)| a < b)
            } else {
                None
            };
            let mut look = |px: i32| {
                let d = self.distance(f64::from(px) + 0.5, y);
                if d >= lo && d < hi {
                    visit(px, py, d);
                }
            };
            match inner {
                Some((a, b)) => {
                    (x0..=a.min(x1)).for_each(&mut look);
                    (b.max(x0)..=x1).for_each(&mut look);
                }
                None => (x0..=x1).for_each(look),
            }
        }
    }
}

/// A layer's box and how its corners' cuts are read: what [`Field::coverage`] computes from.
struct Field {
    cast: Shape,
    sigma: f64,
    corners: Vec<(Corner, Cut)>,
}

/// What a rounded corner cuts off a layer's blurred box.
enum Cut {
    /// Summed between the pixel's own edges ([`Corner::fine_cut`]).
    Fine,
    /// Summed on the corner's rows shared by all places.
    Rows(Vec<Node>),
    /// Read from the corner's table.
    Table(Arc<Table>),
}

impl Field {
    /// The field of a layer of `sigma` whose box is `cast`.
    fn new(cast: Shape, sigma: f64, cuts: Cuts) -> Self {
        let corners = cast
            .corners()
            .into_iter()
            .filter(|corner| corner.radius > 0.0)
            .map(|corner| {
                let cut = if sigma < FINE {
                    Cut::Fine
                } else if cuts == Cuts::Tabulated {
                    Cut::Table(table(corner.radius, sigma))
                } else {
                    Cut::Rows(corner.nodes(sigma))
                };
                (corner, cut)
            })
            .collect();
        Self {
            cast,
            sigma,
            corners,
        }
    }

    /// The blurred box's mean over the pixel centred on `(x, y)`: its share of the pixel's
    /// column times its share of the pixel's row, less what the rounded corners cut off.
    fn coverage(&self, x: f64, y: f64) -> f64 {
        self.coverage_given(x, y, None, None)
    }

    /// The box's share of the pixel's column centred on `x`.
    fn share_x(&self, x: f64) -> f64 {
        pixel_share(self.sigma, x, self.cast.left, self.cast.right)
    }

    /// The box's share of the pixel's row centred on `y`.
    fn share_y(&self, y: f64) -> f64 {
        pixel_share(self.sigma, y, self.cast.top, self.cast.bottom)
    }

    /// [`Field::coverage`], with the share of the pixel's column or row given where the caller
    /// computed it already (a ring's side, all of whose vertices lie on one row or column).
    fn coverage_given(&self, x: f64, y: f64, share_x: Option<f64>, share_y: Option<f64>) -> f64 {
        let (cast, sigma) = (&self.cast, self.sigma);
        if cast.is_empty() {
            return 0.0;
        }
        let whole =
            share_x.unwrap_or_else(|| self.share_x(x)) * share_y.unwrap_or_else(|| self.share_y(y));
        let cut: f64 = self
            .corners
            .iter()
            .map(|(corner, cut)| {
                let (u, v) = corner.local(x, y);
                match cut {
                    Cut::Fine => corner.fine_cut(sigma, u, v),
                    Cut::Rows(nodes) => corner.rows_cut(sigma, nodes, u, v),
                    Cut::Table(table) => table.at(u, v),
                }
            })
            .sum();
        (whole - cut).clamp(0.0, 1.0)
    }
}

/// One row of a corner's square the cut is summed on: its weight, its place `v` and where the
/// arc leaves it, `u`, both from the arc's centre towards the corner.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Node {
    weight: f64,
    v: f64,
    u: f64,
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
}

impl Corner {
    fn new(radius: f64, cx: f64, cy: f64, side_x: f64, side_y: f64) -> Self {
        Self {
            radius,
            cx,
            cy,
            side_x,
            side_y,
        }
    }

    /// `(x, y)` from the arc's centre towards the corner: the corner's square is `0..r` on both.
    fn local(&self, x: f64, y: f64) -> (f64, f64) {
        (self.side_x * (x - self.cx), self.side_y * (y - self.cy))
    }

    /// The rows the cut of a box blurred by `sigma` is summed on: Gauss–Legendre on equal pieces
    /// of `w` from 0 to √r, as many as the radius holds of half a standard deviation, each at least
    /// 1/16 of a pixel (the iced connector's `Corner::cut`). A row lies at the depth `q = w²` from
    /// the box's edge, so that the strip's width `r − w·√(2r − q)` is smooth in `w`; `dq = 2w dw`.
    fn nodes(&self, sigma: f64) -> Vec<Node> {
        let r = self.radius;
        let step = (sigma / 2.0).max(1.0 / 16.0);
        gauss_legendre_nodes(0.0, r.sqrt(), pieces(r, step))
            .into_iter()
            .map(|(w, weight)| {
                let q = w * w;
                Node {
                    weight: 2.0 * w * weight,
                    v: r - q,
                    u: w * (2.0 * r - q).max(0.0).sqrt(),
                }
            })
            .collect()
    }

    /// Whether the pixel centred on `(u, v)` lies within the blur's reach of the corner's square.
    fn reaches(&self, sigma: f64, u: f64, v: f64) -> bool {
        let reach = 0.5 + REACH * sigma;
        let r = self.radius;
        u + reach > 0.0 && u - reach < r && v + reach > 0.0 && v - reach < r
    }

    /// What the corner cuts off the pixel centred on `(u, v)` of a box blurred by `sigma`, summed
    /// on `nodes`.
    fn rows_cut(&self, sigma: f64, nodes: &[Node], u: f64, v: f64) -> f64 {
        if !self.reaches(sigma, u, v) {
            return 0.0;
        }
        nodes
            .iter()
            .map(|n| {
                n.weight
                    * vertical_density(sigma, v - n.v)
                    * pixel_share(sigma, u, n.u, self.radius)
            })
            .sum()
    }

    /// What the corner cuts off the pixel centred on `(u, v)` of a box blurred by `sigma`, summed
    /// between the integrand's bends: the pixel's own rows and the depths where the arc crosses
    /// its columns (the iced connector's `Corner::fine_cut`).
    fn fine_cut(&self, sigma: f64, u: f64, v: f64) -> f64 {
        let r = self.radius;
        if r <= 0.0 || !self.reaches(sigma, u, v) {
            return 0.0;
        }
        let reach = 0.5 + REACH * sigma;
        let depth = |row: f64| r - row;
        let (near, far) = ordered(depth(v - reach), depth(v + reach));
        let (from, to) = (near.max(0.0), far.min(r));
        if from >= to {
            return 0.0;
        }
        let mut breaks = vec![from, to, depth(v - 0.5), depth(v + 0.5)];
        for column in [u - 0.5, u + 0.5] {
            if column > 0.0 && column < r {
                breaks.push(r - (r * r - column * column).sqrt());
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
                let q = w * w;
                let arc = w * (2.0 * r - q).max(0.0).sqrt();
                2.0 * w
                    * weight
                    * vertical_density(sigma, v - (r - q))
                    * pixel_share(sigma, u, arc, r)
            })
            .sum()
    }
}

/// What a corner of radius `r` cuts off a box blurred by `sigma`, on a square grid
/// [`TABLE_STEP`] standard deviations apart over the corner's square and the blur's reach round
/// it, in the corner's own coordinates ([`Corner::local`]), so the four corners of one radius
/// share it.
struct Table {
    from: f64,
    step: f64,
    count: usize,
    values: Vec<f64>,
}

impl Table {
    /// The table of a corner of radius `r` under `sigma`: each node's vertical share once per
    /// row, its horizontal share once per column, the cut at each place their products summed.
    fn new(r: f64, sigma: f64) -> Self {
        let corner = Corner::new(r, 0.0, 0.0, 1.0, 1.0);
        let nodes = corner.nodes(sigma);
        let reach = 0.5 + REACH * sigma;
        let step = TABLE_STEP * sigma;
        let from = -reach;
        let count = (pieces(r + 2.0 * reach, step) as usize).saturating_add(1);
        let place = |i: usize| from + step * i as f64;
        let rows: Vec<Vec<f64>> = (0..count)
            .map(|j| {
                nodes
                    .iter()
                    .map(|n| n.weight * vertical_density(sigma, place(j) - n.v))
                    .collect()
            })
            .collect();
        let columns: Vec<Vec<f64>> = (0..count)
            .map(|i| {
                nodes
                    .iter()
                    .map(|n| pixel_share(sigma, place(i), n.u, r))
                    .collect()
            })
            .collect();
        let values = rows
            .iter()
            .flat_map(|row| {
                columns
                    .iter()
                    .map(move |column| row.iter().zip(column).map(|(a, b)| a * b).sum::<f64>())
            })
            .collect();
        Self {
            from,
            step,
            count,
            values,
        }
    }

    /// The cut at `(u, v)`, bilinear between the four nearest places; 0 beyond the table.
    fn at(&self, u: f64, v: f64) -> f64 {
        let (fu, fv) = ((u - self.from) / self.step, (v - self.from) / self.step);
        let last = self.count.saturating_sub(1) as f64;
        if !(fu >= 0.0 && fv >= 0.0 && fu < last && fv < last) {
            return 0.0;
        }
        let (i, j) = (fu.floor() as usize, fv.floor() as usize);
        let (tu, tv) = (fu - i as f64, fv - j as f64);
        let value = |i: usize, j: usize| {
            j.checked_mul(self.count)
                .and_then(|k| k.checked_add(i))
                .and_then(|k| self.values.get(k))
                .copied()
        };
        let next = |k: usize| k.saturating_add(1);
        match (
            value(i, j),
            value(next(i), j),
            value(i, next(j)),
            value(next(i), next(j)),
        ) {
            (Some(a), Some(b), Some(c), Some(d)) => {
                let top = a + (b - a) * tu;
                let bottom = c + (d - c) * tu;
                top + (bottom - top) * tv
            }
            _ => 0.0,
        }
    }

    /// The bytes its values take.
    fn bytes(&self) -> usize {
        self.values.capacity().saturating_mul(size_of::<f64>())
    }
}

/// `(a, b)` from the smaller to the larger.
fn ordered(a: f64, b: f64) -> (f64, f64) {
    if a <= b { (a, b) } else { (b, a) }
}

/// How many pieces a span of `length` is cut into, each at most `step` long; at least one.
fn pieces(length: f64, step: f64) -> u32 {
    // `as` saturates a count too large for a `u32`, and a NaN gives 0.
    ((length / step).ceil() as u32).max(1)
}

/// The standard normal distribution: `Φ(z)`.
fn normal_cdf(z: f64) -> f64 {
    0.5 * libm::erfc(-z * FRAC_1_SQRT_2)
}

/// The standard normal density: `φ(z)`.
fn normal_pdf(z: f64) -> f64 {
    (-0.5 * z * z).exp() / (2.0 * PI).sqrt()
}

/// `∫ Φ(t / σ) dt` from minus infinity to `z`: `σ·(zΦ(z) + φ(z))` with `z` over `σ`; without a
/// blur, or with one so small that `z / σ` is not finite, the ramp `max(z, 0)`, its limit.
fn ramp(sigma: f64, z: f64) -> f64 {
    let scaled = z / sigma;
    if sigma <= 0.0 || !scaled.is_finite() {
        return z.max(0.0);
    }
    sigma * (scaled * normal_cdf(scaled) + normal_pdf(scaled))
}

/// The mean over the pixel centred on `c` of the Gaussian's share of the span from `a` to `b`;
/// without a blur, the length of the span inside the pixel. The span is first cut to the blur's
/// reach of the pixel.
fn pixel_share(sigma: f64, c: f64, a: f64, b: f64) -> f64 {
    let reach = 0.5 + REACH * sigma;
    let (a, b) = (a.max(c - reach), b.min(c + reach));
    if b <= a {
        return 0.0;
    }
    let (high, low) = (c + 0.5, c - 0.5);
    (ramp(sigma, high - a) - ramp(sigma, high - b)) - (ramp(sigma, low - a) - ramp(sigma, low - b))
}

/// The density of the pixel's mean Gaussian at `d` from its centre; without a blur, 1 inside
/// the pixel and 0 outside.
fn vertical_density(sigma: f64, d: f64) -> f64 {
    if sigma <= 0.0 {
        return if d.abs() < 0.5 { 1.0 } else { 0.0 };
    }
    normal_cdf((d + 0.5) / sigma) - normal_cdf((d - 0.5) / sigma)
}

/// The nodes and weights of the five-point Gauss–Legendre rule on `n` equal pieces from `a` to
/// `b`. The rule's closed forms: `±⅓·√(5 ∓ 2√(10/7))` with `(322 ± 13√70) / 900`, and 0 with
/// `128 / 225`.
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

/// One kept result: a mesh, or a corner's table.
#[derive(Clone)]
enum Kept {
    Mesh(Arc<Mesh>),
    Table(Arc<Table>),
}

impl Kept {
    /// The bytes it takes.
    fn bytes(&self) -> usize {
        match self {
            Self::Mesh(mesh) => mesh
                .vertices
                .capacity()
                .saturating_mul(size_of::<egui::epaint::Vertex>())
                .saturating_add(mesh.indices.capacity().saturating_mul(size_of::<u32>())),
            Self::Table(table) => table.bytes(),
        }
    }
}

thread_local! {
    /// The meshes and tables computed on this thread, as [`Cache`] bounds them.
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

/// The mesh of `key`, from this thread's cache, computed by `make` and kept where it holds none;
/// computed and not kept where the cache is in use already.
fn cached_mesh(key: Vec<u64>, make: impl FnOnce() -> Mesh) -> Option<Arc<Mesh>> {
    let make = || Kept::Mesh(Arc::new(make()));
    match CACHE.with(|cache| match cache.try_borrow_mut() {
        Ok(mut cache) => cache.get(key, make),
        Err(_) => make(),
    }) {
        Kept::Mesh(mesh) => Some(mesh),
        Kept::Table(_) => None,
    }
}

/// The table of a corner of radius `r` under `sigma`, from this thread's cache.
fn table(r: f64, sigma: f64) -> Arc<Table> {
    let make = || Kept::Table(Arc::new(Table::new(r, sigma)));
    let key = vec![1, r.to_bits(), sigma.to_bits()];
    match CACHE.with(|cache| match cache.try_borrow_mut() {
        Ok(mut cache) => cache.get(key, make),
        Err(_) => make(),
    }) {
        Kept::Table(table) => table,
        Kept::Mesh(_) => Arc::new(Table::new(r, sigma)),
    }
}

/// The meshes and tables computed so far, at most [`CACHE_BOUND`] bytes of them: the least
/// recently used dropped first, never the one used last.
#[derive(Default)]
struct Cache {
    entries: HashMap<Vec<u64>, Entry>,
    clock: u64,
}

/// One key's result, the bytes it takes and when it was last used.
struct Entry {
    kept: Kept,
    bytes: usize,
    used: u64,
}

impl Cache {
    /// The result of `key`, computed by `make` where none is kept.
    fn get(&mut self, key: Vec<u64>, make: impl FnOnce() -> Kept) -> Kept {
        self.clock = self.clock.wrapping_add(1);
        let now = self.clock;
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.used = now;
            return entry.kept.clone();
        }
        let kept = make();
        let bytes = kept
            .bytes()
            .saturating_add(key.len().saturating_mul(size_of::<u64>()))
            .saturating_add(size_of::<Entry>());
        self.entries.insert(
            key,
            Entry {
                kept: kept.clone(),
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
        kept
    }

    /// The bytes the kept results take.
    fn bytes(&self) -> usize {
        self.entries
            .values()
            .map(|entry| entry.bytes)
            .fold(0, usize::saturating_add)
    }
}

pub(crate) mod carrier;

#[cfg(test)]
mod tests;
