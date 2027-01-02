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
//! where the value no longer changes, the vertices thin out to the side's two ends; along an arc
//! the layer that needs the most places gives them to all. A side's share of a pixel is read from
//! the layer's edge profile, [`PROFILE_STEP`] standard deviations apart, linearly. What a
//! rounded corner cuts off is read from a table of the corner, [`TABLE_STEP`] standard deviations
//! apart, bilinearly, and only near the corner; a corner whose table would not fit the cache, or
//! would take longer than it saves ([`TABLE_WORK`]), is summed on the rows within the blur's reach
//! of each place, the Gaussian read from the same profile. A layer with a smaller standard
//! deviation, one without a blur among them, is drawn in cells: flat quads on whole physical
//! pixels next to the part, as far as it reaches, each the formula's mean over its pixel, equal
//! neighbours of a row joined; the rings begin beyond them. Where the layers reach past the clip
//! and the rings would have more vertices than the clip shows pixels of them, all of them are
//! drawn in cells.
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
use native_theme::{CornerCurve, CornerRadius, PartStated, PartStyle, ShadowLayer};

use crate::convert::{clamp_length, part_line_widths};
use curve::CurvedCorner;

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

/// How far apart a layer's edge profile holds its values, in standard deviations: a quarter of the
/// corners' tables' step, as its error falls with the step's square.
const PROFILE_STEP: f64 = TABLE_STEP / 4.0;

/// The most products one corner's table is summed from: above it the four corners' places are
/// summed faster each near itself than the table is built. Measured 2026-12-16 on radii of 2 to
/// 128 pixels under standard deviations of 2 to 16, a release build
/// (`a_corners_table_is_timed_against_the_sum_near_each_place`): the table took 93 ms against 115
/// at 1.4e8 products, 191 against 156 at 2.9e8. Above it every new size of the box is summed
/// anew, so one that is resized costs that in each pass; no preset's corner comes to a sixth of
/// it at up to 4 pixels per point (`every_presets_corner_has_its_table`; macOS 15's slider knob,
/// 10 under a blur of 1.72, to 0.145), which takes a corner some 28 times as large as its blur's
/// standard deviation.
const TABLE_WORK: f64 = 2.0e8;

/// The standard deviation, in physical pixels, below which a layer is drawn in cells, not rings:
/// two, the least T2 measured the rings at (blur 4; the 0.8.3 spec's E10, Settled, Q1).
const RINGS_FROM: f64 = 2.0;

/// The standard deviation below which a corner is summed between the pixel's own edges, as the
/// reference sums it, and not on rows shared by all pixels (the iced connector's `shadow::FINE`,
/// measured there within 1.44e-5 of the reference either side of it).
const FINE: f64 = 0.025;

/// The most the cache holds, in bytes, besides what each live viewport used in its this pass and
/// its last one, and the most
/// one mesh may take: every kde-breeze part's mesh under the boxes of the tests' `kde_parts` at
/// 2 pixels per point took 16.4 MB together (measured 2026-12-16; K6's window frame 4.0 MB, the
/// largest), kept twice, as computed and on its whole pixels.
const CACHE_BOUND: usize = 32 * 1024 * 1024;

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
    /// The alpha of what the part draws over its own edge's pixels ([`edge_cover`]), 0 where it
    /// draws nothing there.
    pub cover: f32,
    /// Where, in points, the shadows can be seen: the painter's clip rectangle in a widget
    /// (`Ui::clip_rect`), the shape's own (`ClippedShape::clip_rect`) in the plugin, taken back
    /// by the shape's transform into the part's space; `Rect::EVERYTHING` for all of them. The
    /// pixels a layer drawn in cells has outside it are left out, so that a box larger than the
    /// clip costs no more than the clip holds.
    pub clip: egui::Rect,
}

/// The shadows `layers` of a part whose box is `rect`, its corners' radii `corners` (top left, top
/// right, bottom right, bottom left, as `CornerRadius::PerCorner` lists them; an infinite radius
/// is half the shorter side): with `inset` false the outer layers, which are painted under the
/// part, with `inset` true the inner ones, which are painted over its fill, `rect` then the box
/// inside the part's line ([`inside_line`]). One `Shape::Mesh`,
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
    let corners = (corners, CornerCurve::Circular);
    shadow_shape_on(rect, corners, layers, inset, under)
}

/// [`shadow_shape`] of a box whose corners, `corners`' radii, lie on the curve beside them: on the
/// continuous one the layers' own boxes, grown by their spreads, have it too, and the layers begin
/// where the part's fill ends ([`crate::part_box()`]). [`crate::shadow_corners`] gives both of a
/// part's box.
pub fn shadow_shape_on(
    rect: egui::Rect,
    corners: ([f32; 4], CornerCurve),
    layers: &[ShadowLayer],
    inset: bool,
    under: Under,
) -> egui::Shape {
    match placed(rect, corners, layers, inset, under, Cuts::Tabulated) {
        Some(mesh) if !mesh.is_empty() => egui::Shape::Mesh(mesh),
        _ => egui::Shape::Noop,
    }
}

/// The box `part`'s inner layers lie in, and its corners, as [`shadow_shape_on`] takes them, where
/// the part's box is `rect` with `corners`: inside the part's line, from whose inner edge the
/// layers' offsets count (macos-rows.md MAC-57.31, MAC-58.52; CSS' padding box), each corner's
/// radius less by the wider of the two sides it joins, not below 0. The box itself where the part
/// states no line.
#[must_use]
pub fn inside_line(
    rect: egui::Rect,
    corners: ([f32; 4], CornerCurve),
    part: &PartStyle,
) -> (egui::Rect, ([f32; 4], CornerCurve)) {
    within_line(rect, corners, part_line_widths(part).map(clamp_length))
}

/// [`inside_line`] of a line `widths` wide, top, right, bottom and left.
fn within_line(
    rect: egui::Rect,
    (radii, curve): ([f32; 4], CornerCurve),
    widths: [f32; 4],
) -> (egui::Rect, ([f32; 4], CornerCurve)) {
    let [top, right, bottom, left] = widths;
    let inside = egui::Rect::from_min_max(
        egui::pos2(rect.min.x + left, rect.min.y + top),
        egui::pos2(rect.max.x - right, rect.max.y - bottom),
    );
    let [nw, ne, se, sw] = radii;
    let less = |radius: f32, a: f32, b: f32| (radius - a.max(b)).max(0.0);
    let radii = [
        less(nw, top, left),
        less(ne, top, right),
        less(se, bottom, right),
        less(sw, bottom, left),
    ];
    (inside, (radii, curve))
}

/// [`shadow_shape_on`] for a box that lies in `rect`, its corners `corners`, in a shape of `ctx`
/// seen through `clip`, which draws `cover` over its own edge, at `opacity` as the box is; `None`
/// where nothing is drawn.
pub(crate) fn shadow_round(
    ctx: &egui::Context,
    (rect, corners): (egui::Rect, ([f32; 4], CornerCurve)),
    (cover, clip): (f32, egui::Rect),
    (layers, inset): (&[ShadowLayer], bool),
    opacity: f32,
) -> Option<egui::Shape> {
    if opacity <= 0.0 {
        return None;
    }
    let feather = ctx.tessellation_options(|options| {
        if options.feathering {
            options.feathering_size_in_pixels
        } else {
            0.0
        }
    });
    let under = Under {
        pixels_per_point: ctx.pixels_per_point(),
        feather,
        cover,
        clip,
    };
    let mut shape = shadow_shape_on(rect, corners, layers, inset, under);
    if matches!(shape, egui::Shape::Noop) {
        return None;
    }
    if opacity < 1.0 {
        egui::epaint::shape_transform::adjust_colors(&mut shape, move |color| {
            *color = color.gamma_multiply(opacity);
        });
    }
    Some(shape)
}

/// The alpha of what a box draws over the pixels of its own edge ([`Under::cover`]): its `fill`
/// by the share of such a pixel it reaches, ending `fill_end` points in from the edge, under its
/// `line`, which lies inside the box along the edge, `1 − (1 − f)(1 − s)`. A line narrower than
/// a pixel counts by its alpha times its share of the pixel.
#[must_use]
pub fn edge_cover(
    fill: egui::Color32,
    fill_end: f32,
    line: egui::Stroke,
    pixels_per_point: f32,
) -> f32 {
    let alpha = |color: egui::Color32| f32::from(color.a()) / f32::from(u8::MAX);
    let pixels = |points: f32| (points * pixels_per_point).clamp(0.0, 1.0);
    let fill = alpha(fill) * (1.0 - pixels(fill_end));
    let line = alpha(line.color) * pixels(line.width);
    1.0 - (1.0 - fill) * (1.0 - line)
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
    /// Summed on the corner's rows near each vertex, the sides' shares in closed form.
    Direct,
    /// Read from the corner's table where it fits the cache, the sides' shares from the layer's
    /// profile.
    Tabulated,
}

/// The mesh of [`shadow_shape`] on `rect`, from the cache: computed once for its place between
/// two physical pixels, and moved to its whole pixels.
fn placed(
    rect: egui::Rect,
    (corners, curve): ([f32; 4], CornerCurve),
    layers: &[ShadowLayer],
    inset: bool,
    under: Under,
    cuts: Cuts,
) -> Option<Arc<Mesh>> {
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
        continuous: curve == CornerCurve::Continuous,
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
    let plan = Plan::of(&part, &layers, (inset, feather, ppp), window);
    // A mesh the cache cannot hold is not drawn: a hostile theme's layers far from their part
    // or its corner as large as a box past any screen would otherwise allocate without bound.
    if plan.bytes.is_nan() || plan.bytes > CACHE_BOUND as f64 {
        return None;
    }
    // The clip enters the key only where the cells drawn, or the soft edge's pixels, reach past
    // it: rings are drawn whole.
    let drawn = part.grown_box(plan.width + 1.0 + feather);
    let window =
        (drawn[0] < wl || drawn[1] < wt || drawn[2] > wr || drawn[3] > wb).then_some(window);
    let mut key = vec![
        0,
        u64::from(inset),
        u64::from(cuts == Cuts::Tabulated),
        u64::from(part.continuous),
        u64::from(plan.ringed),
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
    // The mesh on its whole pixels: kept too, so that a part that does not move is drawn from
    // the cache without a copy; one that moves copies the mesh computed once.
    let mut at = key.clone();
    if let Some(kind) = at.first_mut() {
        *kind = 2;
    }
    at.extend([origin.0, origin.1].map(f64::to_bits));
    if let Kept::Mesh(mesh) = cached(at, || {
        let built = Built {
            part,
            layers: &layers,
            inset,
            feather,
            cover,
            ppp,
            cuts,
            window,
            plan,
        };
        let mesh = match cached(key, || Kept::Mesh(Arc::new(built.mesh()))) {
            Kept::Mesh(mesh) => mesh,
            Kept::Table(_) => Arc::new(built.mesh()),
        };
        let mut moved = Mesh::clone(&mesh);
        moved.translate(egui::vec2((origin.0 / ppp) as f32, (origin.1 / ppp) as f32));
        Kept::Mesh(Arc::new(moved))
    }) {
        Some(mesh)
    } else {
        None
    }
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
    plan: Plan,
}

/// How a mesh is drawn: how far its cells reach, whether rings follow them, and the bytes it
/// takes at most.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Plan {
    /// How far past [`bound_of`] the cells reach, in physical pixels (inwards for inner layers).
    width: f64,
    /// Whether rings follow the cells.
    ringed: bool,
    /// The signed distance from the outline where the rings begin, where they follow the cells.
    start: f64,
    /// The bytes the mesh takes at most.
    bytes: f64,
}

impl Plan {
    /// The plan for `layers` round `part`, seen through `window` (the first and the last column
    /// and row in the part's pixels): the layers drawn in rings as the rings, unless cells for all
    /// of them within the window take fewer bytes, or a ring's vertex would be no finite point.
    /// The rings begin where no pixel's centre beside a side lies ([`ring_start`]), the cells
    /// reaching to them.
    fn of(
        part: &Shape,
        layers: &[Layer],
        (inset, feather, ppp): (bool, f64, f64),
        window: [f64; 4],
    ) -> Self {
        let [wl, wt, wr, wb] = window;
        let area = |[l, t, r, b]: [f64; 4]| {
            (r.min(wr + 1.0) - l.max(wl)).max(0.0) * (b.min(wb + 1.0) - t.max(wt)).max(0.0)
        };
        // The pixels of `outer` not in `inner`, within the window, as four strips: a difference
        // of two areas would lose them where the box is far larger than its border.
        let border = |outer: [f64; 4], inner: [f64; 4]| {
            let [ol, ot, or, ob] = outer;
            let [il, it, ir, ib] = [
                inner[0].max(ol),
                inner[1].max(ot),
                inner[2].min(or),
                inner[3].min(ob),
            ];
            if il >= ir || it >= ib {
                return area(outer);
            }
            area([ol, ot, or, it])
                + area([ol, ib, or, ob])
                + area([ol, it, il, ib])
                + area([ir, it, or, ib])
        };
        let bound = bound_of(feather, inset);
        // the pixels of the cells out to `width` past the bound, at most
        let cells = |width: f64| {
            if inset {
                area(part.grown_box(0.0))
            } else {
                border(part.grown_box(bound + width + 1.0), part.grown_box(0.0))
            }
        };
        let edge = if !inset && feather > 0.0 {
            border(
                part.grown_box(1.0 + feather),
                part.grown_box(-1.0 - feather),
            )
        } else {
            0.0
        };
        let celled = |all: bool| {
            layers
                .iter()
                .filter(|layer| all || layer.sigma() < RINGS_FROM)
                .map(|layer| (0.5 + REACH * layer.sigma() + layer.extent() + 1.0).ceil())
                .fold(0.0_f64, f64::max)
        };
        let deepest = 0.5 * part.width().min(part.height());
        let near = celled(false);
        // the rings are the circular corners' ([`Shape::ring`]): they begin past the curve
        let past = near + part.gap();
        let start = ring_start(part, if inset { bound - past } else { bound + past }, inset);
        let ringed =
            layers.iter().any(|layer| layer.sigma() >= RINGS_FROM) && !(inset && -start >= deepest);
        let cell_bytes = |pixels: f64| (pixels + edge) * CELL_BYTES as f64;
        if !ringed {
            return Self {
                width: near,
                ringed,
                start,
                bytes: cell_bytes(cells(near)),
            };
        }
        let width = (start - bound).abs();
        let rings = cell_bytes(cells(width))
            + ring_vertices(part, layers, inset, start, ppp) * RING_BYTES as f64;
        let all = celled(true);
        let celled_all = cell_bytes(cells(all));
        if rings <= celled_all {
            Self {
                width,
                ringed,
                start,
                bytes: rings,
            }
        } else {
            Self {
                width: all,
                ringed: false,
                start,
                bytes: celled_all,
            }
        }
    }
}

/// Where rings drawn from `near` outwards (inwards for inner layers) begin: within a pixel of it,
/// in the middle of the widest gap between the distances of the pixels' centres beside the four
/// sides, which repeat by whole pixels. A centre on the first ring would be given to the ring or
/// to the cells within it by the rasteriser's rule for an edge, drawn twice or not at all; here the
/// nearest lies an eighth of a pixel from it at least.
fn ring_start(part: &Shape, near: f64, inset: bool) -> f64 {
    let mut phases = [
        part.left - 0.5,
        part.top - 0.5,
        0.5 - part.right,
        0.5 - part.bottom,
    ]
    .map(|phase| phase.rem_euclid(1.0));
    phases.sort_by(f64::total_cmp);
    let [first, .., last] = phases;
    let mut widest = (1.0 + first - last, last);
    for pair in phases.windows(2) {
        if let [a, b] = *pair
            && b - a > widest.0
        {
            widest = (b - a, a);
        }
    }
    let middle = (widest.1 + 0.5 * widest.0).rem_euclid(1.0);
    let start = near.floor() + middle;
    if !start.is_finite() {
        near
    } else if inset {
        if start > near { start - 1.0 } else { start }
    } else if start < near {
        start + 1.0
    } else {
        start
    }
}

/// The bytes a ring's vertex takes at most: the vertex and the indices of its two triangles.
const RING_BYTES: usize = size_of::<egui::epaint::Vertex>() + 6 * size_of::<u32>();

/// The bytes a cell takes at most: a quad of its own.
const CELL_BYTES: usize = 4 * size_of::<egui::epaint::Vertex>() + 6 * size_of::<u32>();

/// The vertices of the rings from `from` round `part`, as [`Built::rings`] places them, at
/// most; infinite where the farthest ring's box is no finite rectangle in points.
fn ring_vertices(part: &Shape, layers: &[Layer], inset: bool, from: f64, ppp: f64) -> f64 {
    let count = |length: f64, step: f64| (length / step).ceil().max(1.0);
    let deepest = 0.5 * part.width().min(part.height());
    let (mut rings, mut arcs, mut sides, mut farthest) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
    let longest = part.radii.iter().fold(0.0_f64, |m, r| m.max(*r));
    for layer in layers.iter().filter(|layer| layer.sigma() >= RINGS_FROM) {
        let sigma = layer.sigma();
        let step = RING_STEP * sigma;
        let to = ring_end(layer, from, inset, deepest);
        rings += count((to - from).abs(), step) + 1.0;
        arcs = arcs.max(count((longest + to.abs()) * FRAC_PI_2, step) + 1.0);
        let cast = layer.cast(part, inset);
        sides += side_spans(part, &cast, sigma)
            .into_iter()
            .map(|(a, b, still)| along_count(a, b, still, step))
            .sum::<f64>();
        farthest = farthest.max(to.abs());
    }
    let finite = part
        .grown_box(farthest)
        .iter()
        .all(|v| ((v / ppp) as f32).is_finite());
    if finite {
        rings * (4.0 * arcs + sides) + 1.0
    } else {
        f64::INFINITY
    }
}

/// Where a layer's rings end, from the outline: three standard deviations beyond its own box,
/// a step past `from` at least; for an inner layer inwards, as deep as the part's middle.
fn ring_end(layer: &Layer, from: f64, inset: bool, deepest: f64) -> f64 {
    let step = RING_STEP * layer.sigma();
    let reach = RING_REACH * layer.sigma() + layer.extent();
    if inset {
        -(reach.min(deepest)).max(-from)
    } else {
        reach.max(from + step)
    }
}

/// Each side of `part` (top, right, bottom, left) as its straight stretch from one arc to the
/// next, in the order round the ring, and the stretch along it where a layer of `sigma` whose
/// box is `cast` no longer changes: [`REACH`] standard deviations and half a pixel past the
/// cast's corners.
fn side_spans(part: &Shape, cast: &Shape, sigma: f64) -> [(f64, f64, (f64, f64)); 4] {
    let flat = 0.5 + REACH * sigma;
    let [p0, p1, p2, p3] = part.radii;
    // how far each of the cast's corners reaches along the horizontal and the vertical side
    let [[x0, y0], [x1, y1], [x2, y2], [x3, y3]] = cast.corners().map(|corner| corner.reaches);
    [
        (
            part.left + p0,
            part.right - p1,
            (cast.left + x0 + flat, cast.right - x1 - flat),
        ),
        (
            part.top + p1,
            part.bottom - p2,
            (cast.top + y1 + flat, cast.bottom - y2 - flat),
        ),
        (
            part.right - p2,
            part.left + p3,
            (cast.left + x3 + flat, cast.right - x2 - flat),
        ),
        (
            part.bottom - p3,
            part.top + p0,
            (cast.top + y0 + flat, cast.bottom - y3 - flat),
        ),
    ]
}

/// How many coordinates [`along`] gives.
fn along_count(a: f64, b: f64, still: (f64, f64), step: f64) -> f64 {
    let count = |length: f64| (length / step).ceil().max(1.0);
    let (lo, hi) = ordered(a, b);
    if hi <= lo {
        return 0.0;
    }
    let (s0, s1) = (still.0.max(lo), still.1.min(hi));
    if s0 < s1 {
        count(s0 - lo) + count(hi - s1)
    } else {
        count(hi - lo) - 1.0
    }
}

/// The signed distance from the outline where the layers' own pixels begin ([`Built::bound`]).
fn bound_of(feather: f64, inset: bool) -> f64 {
    if feather <= 0.0 {
        return 0.0;
    }
    if inset {
        EDGE_SLACK - 0.5 * feather
    } else {
        0.5 * feather + EDGE_SLACK
    }
}

impl Built<'_> {
    /// The mesh, every vertex and cell all layers laid over each other and rounded to bytes once,
    /// as one image of the shadows is: the pixels next to the part that a layer drawn in cells
    /// reaches and those before the rings' start, as cells, every layer where the plan has no
    /// rings; beyond them rings at the
    /// places each layer drawn in rings needs (inside the part for inner layers); then the pixels
    /// the outline crosses. Its vectors hold no more than it has, so the cache counts its bytes.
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
        let bound = self.bound();
        let Plan {
            width,
            ringed,
            start: ring_start,
            ..
        } = self.plan;
        if width > 0.0 || !ringed {
            let (lo, hi) = match (self.inset, ringed) {
                (true, true) => (ring_start, bound),
                (true, false) => (f64::NEG_INFINITY, bound),
                (false, true) => (bound, ring_start),
                (false, false) => (bound, bound + width),
            };
            let rings = ringed.then_some(ring_start);
            self.cells(&mut mesh, &fields, (lo, hi), rings);
        }
        if ringed {
            self.rings(&mut mesh, &fields, ring_start);
        }
        if !self.inset && self.feather > 0.0 {
            self.edge(&mut mesh, &fields);
        }
        mesh.vertices.shrink_to_fit();
        mesh.indices.shrink_to_fit();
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
        bound_of(self.feather, self.inset)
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
                let to = ring_end(layer, from, self.inset, deepest);
                (RING_STEP * layer.sigma(), to, field)
            })
            .collect();
        let mut distances = Vec::new();
        for (step, to, _) in &ringed {
            let count = pieces((to - from).abs(), *step);
            distances
                .extend((0..=count).map(|k| from + (to - from) * f64::from(k) / f64::from(count)));
        }
        distances.sort_by(f64::total_cmp);
        if self.inset {
            distances.reverse();
        }
        distances.dedup_by(|a, b| (*a - *b).abs() < SAME);
        let each: Vec<Stations> = ringed
            .iter()
            .map(|(step, to, field)| Stations::new(part, &field.cast, field.sigma, *step, to.abs()))
            .collect();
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
        let turns: Vec<(f64, f64)> = stations
            .iter()
            .map(|station| match station {
                Station::Arc(_, angle) => (angle.cos(), angle.sin()),
                Station::Side(..) => (0.0, 0.0),
            })
            .collect();
        // Outside the part a side station keeps its coordinate along the side on every ring
        // (the arcs' centres stay): each field's share along it once.
        let along: Vec<Vec<Option<f64>>> = fields
            .iter()
            .map(|(_, field)| {
                stations
                    .iter()
                    .map(|station| match *station {
                        Station::Side(0 | 2, s) if !self.inset => Some(field.share_x(s)),
                        Station::Side(_, s) if !self.inset => Some(field.share_y(s)),
                        _ => None,
                    })
                    .collect()
            })
            .collect();
        for &d in &distances {
            let ring = part.ring(d);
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
            for (k, (station, turn)) in stations.iter().zip(&turns).enumerate() {
                let (x, y) = part.station(*station, *turn, d, &ring);
                let laid = self.laid(fields, |i, field| {
                    let Some([top, right, bottom, left]) = shares.get(i).copied() else {
                        return field.coverage(x, y);
                    };
                    let kept = along.get(i).and_then(|a| a.get(k)).copied().flatten();
                    let (share_x, share_y) = match station {
                        Station::Side(0, _) => (kept, Some(top)),
                        Station::Side(1, _) => (Some(right), kept),
                        Station::Side(2, _) => (kept, Some(bottom)),
                        Station::Side(_, _) => (Some(left), kept),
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

    /// Cells: each pixel whose centre's signed distance from the outline lies from the first up to
    /// the second of `ends`, the one that is `rings`, where the rings begin, measured from the
    /// circular corners as they are, holding the layers' means over it laid over each other.
    fn cells(
        &self,
        mesh: &mut Mesh,
        fields: &[(Layer, Field)],
        ends: (f64, f64),
        rings: Option<f64>,
    ) {
        let mut runs = Runs::default();
        self.part.band(ends, rings, self.window, |px, py, _| {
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
            .band((-half, self.bound()), None, self.window, |px, py, d| {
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
/// bottom right, bottom left, each corner a circle's or, where `continuous`, the continuous
/// curve's ([`curve`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    radii: [f64; 4],
    continuous: bool,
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
        let mut stations = Vec::new();
        for (n, (a, b, still)) in side_spans(part, cast, sigma).into_iter().enumerate() {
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

    /// The places of all of `each`, in the order round the ring, each once: along each arc the
    /// even angles of the one that has the most there, which stand at least as close as every
    /// other's, along each side all of theirs.
    fn merged(each: &[Stations]) -> Self {
        let mut stations = Vec::new();
        for n in 0..4 {
            let mut arcs = Vec::new();
            let mut sides = Vec::new();
            for one in each {
                let mut own = Vec::new();
                for station in one.iter() {
                    match *station {
                        Station::Arc(m, angle) if m == n => own.push(angle),
                        Station::Side(m, s) if m == n => sides.push(s),
                        _ => {}
                    }
                }
                if own.len() > arcs.len() {
                    arcs = own;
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
            ..*self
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

    /// The four corners, from the top left clockwise.
    fn corners(&self) -> [Corner; 4] {
        let [tl, tr, br, bl] = self.radii;
        let corners = [
            Corner::new(tl, self.left + tl, self.top + tl, -1.0, -1.0),
            Corner::new(tr, self.right - tr, self.top + tr, 1.0, -1.0),
            Corner::new(br, self.right - br, self.bottom - br, 1.0, 1.0),
            Corner::new(bl, self.left + bl, self.bottom - bl, -1.0, 1.0),
        ];
        if !self.continuous {
            return corners;
        }
        let halves = [0.5 * self.width(), 0.5 * self.height()];
        corners.map(|corner| corner.curved(halves))
    }

    /// How far its outline and the one of the same radii's circles lie apart at most.
    fn gap(&self) -> f64 {
        if self.continuous {
            curve::GAP * self.radii.iter().fold(0.0_f64, |m, r| m.max(*r))
        } else {
            0.0
        }
    }

    /// Its corners to measure distances from the outline by, where it is continuous.
    fn curves(&self) -> Option<[Option<(Corner, CurvedCorner)>; 4]> {
        self.continuous.then(|| {
            self.corners().map(|corner| {
                (corner.radius > 0.0)
                    .then(|| (corner, CurvedCorner::new(corner.radius, corner.reaches)))
            })
        })
    }

    /// The signed distance of `(x, y)` from the outline whose corners are `curves`
    /// ([`Self::curves`]): [`Self::distance`] but at a continuous corner.
    fn distance_by(
        &self,
        curves: Option<&[Option<(Corner, CurvedCorner)>; 4]>,
        x: f64,
        y: f64,
    ) -> f64 {
        let Some(curves) = curves else {
            return self.distance(x, y);
        };
        for (corner, curve) in curves.iter().flatten() {
            let (u, v) = corner.local(x, y);
            if let Some(distance) = curve.distance(corner.radius - u, corner.radius - v) {
                return distance;
            }
        }
        let dx = (self.left - x).max(x - self.right);
        let dy = (self.top - y).max(y - self.bottom);
        dx.max(dy)
    }

    /// The signed distance of `(x, y)` from the outline with circular corners: positive outside,
    /// negative inside.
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

    /// The four arcs' centres and radii on the ring `d` from the outline (inside where
    /// negative): an arc's radius grows by `d`, and where it would fall below 0 the arc's centre
    /// moves inwards instead, so the ring is the outline moved by `d` along its normal.
    fn ring(&self, d: f64) -> [(f64, f64, f64); 4] {
        self.corners().map(|c| {
            let shift = (-d - c.radius).max(0.0);
            (
                c.cx - c.side_x * shift,
                c.cy - c.side_y * shift,
                (c.radius + d).max(0.0),
            )
        })
    }

    /// Where `station` lies on the ring `d` from the outline whose arcs are `ring`
    /// ([`Self::ring`]); `turn` is an arc station's angle's cosine and sine.
    fn station(
        &self,
        station: Station,
        turn: (f64, f64),
        d: f64,
        ring: &[(f64, f64, f64); 4],
    ) -> (f64, f64) {
        let moved = |n: usize| ring.get(n).copied();
        match station {
            Station::Arc(n, _) => moved(n).map_or((self.left, self.top), |(cx, cy, r)| {
                (cx + r * turn.0, cy + r * turn.1)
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
    /// more than a pixel inside its stretch closer than `lo`, either widened by how far a
    /// continuous corner lies from the circle ([`Self::gap`]). Of an end that is `rings` the
    /// distance is the one from the circular corners' outline, on which the rings lie.
    fn band(
        &self,
        (lo, hi): (f64, f64),
        rings: Option<f64>,
        window: Option<[f64; 4]>,
        mut visit: impl FnMut(i32, i32, f64),
    ) {
        let pixel = |v: f64| v.floor() as i32;
        let (curves, gap) = (self.curves(), self.gap());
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
            let Some((from, to)) = self.span(hi + gap, y) else {
                continue;
            };
            let (x0, x1) = (pixel((from - 1.0).max(wl)), pixel((to + 1.0).min(wr)));
            let inner = if lo.is_finite() {
                self.span(lo - gap, y)
                    .map(|(a, b)| (pixel(a + 1.0), pixel(b - 1.0)))
                    .filter(|(a, b)| a < b)
            } else {
                None
            };
            let mut look = |px: i32| {
                let x = f64::from(px) + 0.5;
                let d = self.distance_by(curves.as_ref(), x, y);
                let of = |end: f64| {
                    if rings == Some(end) {
                        self.distance(x, y)
                    } else {
                        d
                    }
                };
                if of(lo) >= lo && of(hi) < hi {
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
    /// Each rounded corner, how its cut is read, and the box `[left, top, right, bottom]` beyond
    /// which it cuts nothing: its square grown by the blur's reach.
    corners: Vec<(Corner, Cut, [f64; 4])>,
    /// The blurred edge's profile across a pixel, where the cuts are read from tables: a side's
    /// share is then read from it too.
    profile: Option<Profile>,
    /// Whether a corner is summed near each place: a place beyond the blur's reach of the
    /// outline is then known without it.
    summed_near: bool,
}

/// The mean over a pixel centred `z` inside an edge of the Gaussian's share of the half-plane
/// beyond the edge, `pixel_share(σ, z, 0, ∞)`, on places [`TABLE_STEP`] standard deviations
/// apart from `−reach` to `reach`, read linearly between them: the same along every straight
/// side of a layer, so a side's share of a pixel, `F(c − a) − F(c − b)` for the span from `a` to
/// `b`, needs no Gaussian at a vertex.
struct Profile {
    from: f64,
    /// The places per pixel: one over their step.
    per: f64,
    values: Vec<f64>,
}

impl Profile {
    /// The profile of a blur of `sigma`.
    fn new(sigma: f64) -> Self {
        let reach = 0.5 + REACH * sigma;
        let step = PROFILE_STEP * sigma;
        let count = pieces(2.0 * reach, step);
        let from = -reach;
        let values = (0..=count)
            .map(|i| pixel_share(sigma, from + step * f64::from(i), 0.0, f64::INFINITY))
            .collect();
        Self {
            from,
            per: step.recip(),
            values,
        }
    }

    /// The profile at `z`: 0 before its first place, 1 past its last.
    fn at(&self, z: f64) -> f64 {
        let f = (z - self.from) * self.per;
        if f.is_nan() || f < 0.0 {
            return 0.0;
        }
        let i = f.floor();
        let t = f - i;
        // `as` saturates a place far past the table.
        let i = i as usize;
        match (self.values.get(i), self.values.get(i.saturating_add(1))) {
            (Some(a), Some(b)) => a + (b - a) * t,
            (Some(a), None) => *a,
            _ => 1.0,
        }
    }

    /// The share of the pixel centred on `c` of the span from `a` to `b`.
    fn share(&self, c: f64, a: f64, b: f64) -> f64 {
        self.at(c - a) - self.at(c - b)
    }

    /// The density of the pixel's mean Gaussian at `d` from its centre ([`vertical_density`]):
    /// the profile's slope there, over a step to either side.
    fn density(&self, d: f64) -> f64 {
        let step = self.per.recip();
        0.5 * self.per * (self.at(d + step) - self.at(d - step))
    }
}

/// What a rounded corner cuts off a layer's blurred box.
enum Cut {
    /// Summed between the pixel's own edges ([`Corner::fine_cut`]).
    Fine,
    /// Summed on the rows within the blur's reach of the place ([`Corner::near_cut`]).
    Near,
    /// As [`Self::Near`], of a continuous corner, on rows laid once for every place
    /// ([`Corner::nodes`]), as a row's end on the curve is found by halving.
    Rows(Vec<Node>),
    /// Read from the corner's table.
    Table(Arc<Table>),
}

impl Field {
    /// The field of a layer of `sigma` whose box is `cast`: a corner's cut read from its table
    /// where the cuts are tabulated and the table fits the cache, else summed near each place.
    fn new(cast: Shape, sigma: f64, cuts: Cuts) -> Self {
        let corners: Vec<(Corner, Cut, [f64; 4])> = cast
            .corners()
            .into_iter()
            .filter(|corner| corner.radius > 0.0)
            .map(|corner| {
                let cut = if sigma < FINE {
                    Cut::Fine
                } else if cuts == Cuts::Tabulated && Table::fits(corner.reach(), sigma) {
                    Cut::Table(table(&corner, sigma))
                } else if corner.continuous {
                    Cut::Rows(corner.nodes(sigma))
                } else {
                    Cut::Near
                };
                let reach = 0.5 + REACH * sigma;
                let region = corner.region(reach);
                (corner, cut, region)
            })
            .collect();
        let profile = (cuts == Cuts::Tabulated && sigma >= FINE).then(|| Profile::new(sigma));
        let summed_near = corners
            .iter()
            .any(|(_, cut, _)| matches!(cut, Cut::Near | Cut::Rows(_)));
        Self {
            cast,
            sigma,
            corners,
            profile,
            summed_near,
        }
    }

    /// The blurred box's mean over the pixel centred on `(x, y)`: its share of the pixel's
    /// column times its share of the pixel's row, less what the rounded corners cut off.
    fn coverage(&self, x: f64, y: f64) -> f64 {
        self.coverage_given(x, y, None, None)
    }

    /// The box's share of the pixel's column centred on `x`.
    fn share_x(&self, x: f64) -> f64 {
        self.share(x, self.cast.left, self.cast.right)
    }

    /// The box's share of the pixel's row centred on `y`.
    fn share_y(&self, y: f64) -> f64 {
        self.share(y, self.cast.top, self.cast.bottom)
    }

    /// The share of the pixel centred on `c` of the span from `a` to `b`: from the profile where
    /// there is one.
    fn share(&self, c: f64, a: f64, b: f64) -> f64 {
        match &self.profile {
            Some(profile) => profile.share(c, a, b),
            None => pixel_share(self.sigma, c, a, b),
        }
    }

    /// [`Field::coverage`], with the share of the pixel's column or row given where the caller
    /// computed it already (a ring's side, all of whose vertices lie on one row or column).
    fn coverage_given(&self, x: f64, y: f64, share_x: Option<f64>, share_y: Option<f64>) -> f64 {
        let (cast, sigma) = (&self.cast, self.sigma);
        if cast.is_empty() {
            return 0.0;
        }
        if self.summed_near {
            // Every point of the pixel lies farther than the blur's reach from the box's outline:
            // the box, which is convex, holds at most Φ(−5) of the blur there, or leaves at most
            // e^(−12.5) of it, whatever its corners. The distance is the circular corners'.
            let far = FRAC_1_SQRT_2 + REACH * sigma + cast.gap();
            let d = cast.distance(x, y);
            if d > far {
                return 0.0;
            }
            if d < -far {
                return 1.0;
            }
        }
        let whole =
            share_x.unwrap_or_else(|| self.share_x(x)) * share_y.unwrap_or_else(|| self.share_y(y));
        let cut: f64 = self
            .corners
            .iter()
            .filter(|(_, _, [l, t, r, b])| x > *l && x < *r && y > *t && y < *b)
            .map(|(corner, cut, _)| {
                let (u, v) = corner.local(x, y);
                match cut {
                    Cut::Fine => corner.fine_cut(sigma, u, v),
                    Cut::Near => corner.near_cut(sigma, u, v, self.profile.as_ref()),
                    Cut::Rows(rows) => corner.rows_cut(rows, sigma, (u, v), self.profile.as_ref()),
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
    /// How far from the box's corner it reaches along the horizontal and the vertical side: the
    /// radius, a continuous one's further ([`curve::reach`]).
    reaches: [f64; 2],
    /// Whether it lies on the continuous curve, not on the arc.
    continuous: bool,
}

impl Corner {
    /// The circular corner of `radius`.
    fn new(radius: f64, cx: f64, cy: f64, side_x: f64, side_y: f64) -> Self {
        Self {
            radius,
            cx,
            cy,
            side_x,
            side_y,
            reaches: [radius; 2],
            continuous: false,
        }
    }

    /// This corner on the continuous curve, in a box whose half width and half height are
    /// `halves`.
    fn curved(self, halves: [f64; 2]) -> Self {
        Self {
            reaches: halves.map(|half| curve::reach(self.radius, half)),
            continuous: true,
            ..self
        }
    }

    /// The farther of its two reaches.
    fn reach(&self) -> f64 {
        let [across, down] = self.reaches;
        across.max(down)
    }

    /// `(x, y)` from the arc's centre towards the corner: the corner's square is `0..r` on both.
    fn local(&self, x: f64, y: f64) -> (f64, f64) {
        (self.side_x * (x - self.cx), self.side_y * (y - self.cy))
    }

    /// The rows the cut of a box blurred by `sigma` is summed on: Gauss–Legendre on equal pieces
    /// of `w` from 0 to √r, as many as the radius holds of half a standard deviation, each at least
    /// 1/16 of a pixel (the iced connector's `Corner::cut`). A row lies at the depth `q = w²` from
    /// the box's edge, so that the strip's width `r − w·√(2r − q)` is smooth in `w`; `dq = 2w dw`.
    /// A continuous corner's run from 0 to the end of its curve at the depth `q = w³`, as its
    /// strip's width goes by the cube root of the depth at its start ([`curve::across_at`]).
    fn nodes(&self, sigma: f64) -> Vec<Node> {
        let r = self.radius;
        if self.continuous {
            let [_, down] = self.reaches;
            return gauss_legendre_nodes(0.0, down.cbrt(), Self::node_pieces(down, sigma))
                .into_iter()
                .map(|(w, weight)| {
                    let q = w * w * w;
                    Node {
                        weight: 3.0 * w * w * weight,
                        v: r - q,
                        u: r - curve::across_at(r, self.reaches, q),
                    }
                })
                .collect();
        }
        gauss_legendre_nodes(0.0, r.sqrt(), Self::node_pieces(r, sigma))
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

    /// How many pieces [`Self::nodes`] cuts the rows of a corner of radius `r` into.
    fn node_pieces(r: f64, sigma: f64) -> u32 {
        pieces(r, (sigma / 2.0).max(1.0 / 16.0))
    }

    /// Whether the pixel centred on `(u, v)` lies within the blur's reach of the corner's square.
    fn reaches(&self, sigma: f64, u: f64, v: f64) -> bool {
        let reach = 0.5 + REACH * sigma;
        let r = self.radius;
        let [across, down] = self.reaches;
        u + reach > r - across && u - reach < r && v + reach > r - down && v - reach < r
    }

    /// The box `[left, top, right, bottom]` of the corner's square grown by `reach`: a place
    /// outside it is no nearer than `reach` to the square.
    fn region(&self, reach: f64) -> [f64; 4] {
        let ends = |c: f64, side: f64, long: f64| {
            let from = long - self.radius + reach;
            let (a, b) = (c - side * from, c + side * (self.radius + reach));
            ordered(a, b)
        };
        let [across, down] = self.reaches;
        let (left, right) = ends(self.cx, self.side_x, across);
        let (top, bottom) = ends(self.cy, self.side_y, down);
        [left, top, right, bottom]
    }

    /// What a continuous corner cuts off the pixel centred on `(u, v)` of a box blurred by
    /// `sigma`, summed on those of its `rows` ([`Self::nodes`]) within the blur's reach of it.
    fn rows_cut(
        &self,
        rows: &[Node],
        sigma: f64,
        (u, v): (f64, f64),
        profile: Option<&Profile>,
    ) -> f64 {
        if !self.reaches(sigma, u, v) {
            return 0.0;
        }
        let reach = 0.5 + REACH * sigma;
        rows.iter()
            .filter(|row| (v - row.v).abs() <= reach)
            .map(|row| {
                let d = v - row.v;
                let (down, across) = match profile {
                    Some(profile) => (profile.density(d), profile.share(u, row.u, self.radius)),
                    None => (
                        vertical_density(sigma, d),
                        pixel_share(sigma, u, row.u, self.radius),
                    ),
                };
                row.weight * down * across
            })
            .sum()
    }

    /// What the corner cuts off the pixel centred on `(u, v)` of a box blurred by `sigma`, summed
    /// on the rows within the blur's reach of the pixel, in pieces of half a standard deviation and
    /// at least 1/16 of a pixel, as [`Self::nodes`] lays them: as many as that reach holds, however
    /// large the radius. The Gaussian is read from the layer's `profile` where there is one.
    fn near_cut(&self, sigma: f64, u: f64, v: f64, profile: Option<&Profile>) -> f64 {
        self.summed_cut(sigma, u, v, false, profile)
    }

    /// What the corner cuts off the pixel centred on `(u, v)` of a box blurred by `sigma`, summed
    /// between the integrand's bends: the pixel's own rows and the depths where the arc crosses
    /// its columns (the iced connector's `Corner::fine_cut`).
    fn fine_cut(&self, sigma: f64, u: f64, v: f64) -> f64 {
        self.summed_cut(sigma, u, v, true, None)
    }

    /// The cut of [`Self::near_cut`], or with `fine` that of [`Self::fine_cut`].
    fn summed_cut(&self, sigma: f64, u: f64, v: f64, fine: bool, profile: Option<&Profile>) -> f64 {
        let r = self.radius;
        if r <= 0.0 || !self.reaches(sigma, u, v) {
            return 0.0;
        }
        let reach = 0.5 + REACH * sigma;
        let depth = |row: f64| r - row;
        let (near, far) = ordered(depth(v - reach), depth(v + reach));
        let [across, down] = self.reaches;
        let (from, to) = (near.max(0.0), far.min(down));
        if from >= to {
            return 0.0;
        }
        let mut breaks = vec![from, to];
        if fine {
            breaks.extend([depth(v - 0.5), depth(v + 0.5)]);
            for column in [u - 0.5, u + 0.5] {
                if self.continuous {
                    // the curve is the same from either side
                    breaks.push(curve::across_at(r, [down, across], r - column));
                } else if column > 0.0 && column < r {
                    breaks.push(r - (r * r - column * column).sqrt());
                }
            }
        }
        breaks.retain(|q| *q >= from && *q <= to);
        breaks.sort_by(f64::total_cmp);
        breaks.dedup();
        let step = if fine {
            (sigma / 2.0).clamp(1.0 / 16.0, 0.5)
        } else {
            (sigma / 2.0).max(1.0 / 16.0)
        };
        // the depth by a root of it, as [`Self::nodes`] lays the rows
        let root = |q: f64| {
            if self.continuous { q.cbrt() } else { q.sqrt() }
        };
        breaks
            .windows(2)
            .flat_map(|pair| match pair {
                [a, b] => gauss_legendre_nodes(root(*a), root(*b), pieces(b - a, step)),
                _ => Vec::new(),
            })
            .map(|(w, weight)| {
                let (q, by, arc) = if self.continuous {
                    let q = w * w * w;
                    let arc = r - curve::across_at(r, self.reaches, q);
                    (q, 3.0 * w * w, arc)
                } else {
                    let q = w * w;
                    (q, 2.0 * w, w * (2.0 * r - q).max(0.0).sqrt())
                };
                let d = v - (r - q);
                let (row, column) = match profile {
                    Some(profile) => (profile.density(d), profile.share(u, arc, r)),
                    None => (vertical_density(sigma, d), pixel_share(sigma, u, arc, r)),
                };
                by * weight * row * column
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
    /// The places per pixel: one over their step.
    per: f64,
    count: usize,
    values: Vec<f64>,
}

impl Table {
    /// Whether the table of a corner of radius `r` under `sigma` takes no more than the cache
    /// holds ([`CACHE_BOUND`]) and no more products than it saves ([`TABLE_WORK`]): its places
    /// grow with the square of the radius over the blur, its products with the cube.
    fn fits(r: f64, sigma: f64) -> bool {
        let bytes = Self::places(r, sigma) * (size_of::<f64>() as f64);
        bytes <= CACHE_BOUND as f64 && Self::work(r, sigma) <= TABLE_WORK
    }

    /// How many places it holds.
    fn places(r: f64, sigma: f64) -> f64 {
        let reach = 0.5 + REACH * sigma;
        let count = ((r + 2.0 * reach) / (TABLE_STEP * sigma)).ceil() + 1.0;
        count * count
    }

    /// How many products it is summed from.
    fn work(r: f64, sigma: f64) -> f64 {
        let nodes = f64::from(Corner::node_pieces(r, sigma)) * NODES_PER_PIECE;
        Self::places(r, sigma) * nodes
    }

    /// The table of a corner of radius `r` under `sigma`: each node's vertical share once per
    /// row, its horizontal share once per column, the cut at each place their products summed.
    #[cfg(test)]
    fn new(r: f64, sigma: f64) -> Self {
        Self::of(&Corner::new(r, 0.0, 0.0, 1.0, 1.0), sigma)
    }

    /// The table of `corner` under `sigma`, a continuous one's over as much as its curve reaches
    /// along the longer of its two sides.
    fn of(corner: &Corner, sigma: f64) -> Self {
        let (r, long) = (corner.radius, corner.reach());
        let nodes = corner.nodes(sigma);
        let reach = 0.5 + REACH * sigma;
        let step = TABLE_STEP * sigma;
        let from = r - long - reach;
        let count = (pieces(long + 2.0 * reach, step) as usize).saturating_add(1);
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
            per: step.recip(),
            count,
            values,
        }
    }

    /// The cut at `(u, v)`, bilinear between the four nearest places; 0 beyond the table.
    fn at(&self, u: f64, v: f64) -> f64 {
        let (fu, fv) = ((u - self.from) * self.per, (v - self.from) * self.per);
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

/// The nodes [`gauss_legendre_nodes`] gives each piece.
const NODES_PER_PIECE: f64 = 5.0;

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

/// The result of `key`, from this thread's cache, computed by `make` and kept where it holds
/// none. The cache is not held while `make` runs, so what `make` reads from it (a corner's
/// table) is kept too.
fn cached(key: Vec<u64>, make: impl FnOnce() -> Kept) -> Kept {
    let kept = CACHE.with(|cache| {
        cache
            .try_borrow_mut()
            .ok()
            .and_then(|mut cache| cache.get(&key))
    });
    if let Some(kept) = kept {
        return kept;
    }
    let kept = make();
    CACHE.with(|cache| {
        if let Ok(mut cache) = cache.try_borrow_mut() {
            cache.put(key, kept.clone());
        }
    });
    kept
}

/// The table of `corner` under `sigma`, from this thread's cache: the same for every corner of
/// its radius, of its reaches too where it is continuous.
fn table(corner: &Corner, sigma: f64) -> Arc<Table> {
    let mut key = vec![1, corner.radius.to_bits(), sigma.to_bits()];
    if corner.continuous {
        key.extend(corner.reaches.map(f64::to_bits));
    }
    match cached(key, || Kept::Table(Arc::new(Table::of(corner, sigma)))) {
        Kept::Table(table) => table,
        Kept::Mesh(_) => Arc::new(Table::of(corner, sigma)),
    }
}

/// A pass of `viewport` begins: what was used in that viewport's pass before it stays kept
/// through this one, and so does what every other viewport of `live` used in its last two
/// passes. A viewport neither `viewport` nor in `live` is closed, and what it used is no longer
/// kept for it. The install plugin calls it as each pass begins: egui runs the passes of all
/// viewports on one thread, each at its own pace, so one that repaints often must not drop the
/// shadows of one that waits.
pub(crate) fn next_pass(viewport: egui::ViewportId, live: &[egui::ViewportId]) {
    CACHE.with(|cache| {
        if let Ok(mut cache) = cache.try_borrow_mut() {
            cache.pass = cache.pass.wrapping_add(1);
            let pass = cache.pass;
            let before = cache
                .viewports
                .get(&viewport)
                .map_or(pass, |&(this, _)| this);
            cache.viewports.insert(viewport, (pass, before));
            cache
                .viewports
                .retain(|id, _| *id == viewport || live.contains(id));
            cache.current = Some(viewport);
        }
    });
}

/// The meshes and tables computed so far, at most [`CACHE_BOUND`] bytes of them: the least
/// recently used dropped first, but never the one used last nor, once the plugin counts passes,
/// one a live viewport used in its this pass or the one before, so that every shadow of a pass is
/// kept for that viewport's next. An entry is kept so only for the viewports that used it: one
/// viewport that waits keeps what it drew, not what the others drew since.
#[derive(Default)]
struct Cache {
    entries: HashMap<Vec<u64>, Entry>,
    clock: u64,
    /// The passes [`next_pass`] counted, of all viewports.
    pass: u64,
    /// Each live viewport's last pass and the one before it, as [`Cache::pass`] counted them.
    viewports: HashMap<egui::ViewportId, (u64, u64)>,
    /// The viewport whose pass [`next_pass`] began last.
    current: Option<egui::ViewportId>,
}

/// One key's result, the bytes it takes and when it was last used: at which use, and in which
/// pass of each live viewport that used it.
struct Entry {
    kept: Kept,
    bytes: usize,
    used: u64,
    passes: Vec<(egui::ViewportId, u64)>,
}

impl Entry {
    /// Marks the entry used in `pass` of `viewport`, where a viewport's pass is counted, and
    /// forgets the viewports no longer live.
    fn mark(
        &mut self,
        viewport: Option<egui::ViewportId>,
        pass: u64,
        live: &HashMap<egui::ViewportId, (u64, u64)>,
    ) {
        self.passes.retain(|(id, _)| live.contains_key(id));
        let Some(viewport) = viewport else {
            return;
        };
        match self.passes.iter_mut().find(|(id, _)| *id == viewport) {
            Some((_, last)) => *last = pass,
            None => self.passes.push((viewport, pass)),
        }
    }

    /// Whether a live viewport used the entry in its this pass or the one before.
    fn recent(&self, live: &HashMap<egui::ViewportId, (u64, u64)>) -> bool {
        self.passes
            .iter()
            .any(|(id, used)| live.get(id).is_some_and(|&(_, before)| *used >= before))
    }
}

impl Cache {
    /// The result kept for `key`, marked as used now.
    fn get(&mut self, key: &[u64]) -> Option<Kept> {
        self.clock = self.clock.wrapping_add(1);
        let (now, pass, viewport) = (self.clock, self.pass, self.current);
        let live = &self.viewports;
        self.entries.get_mut(key).map(|entry| {
            entry.used = now;
            entry.mark(viewport, pass, live);
            entry.kept.clone()
        })
    }

    /// `kept` kept for `key`; the least recently used dropped while the cache holds more than
    /// its bound, of those it may drop.
    fn put(&mut self, key: Vec<u64>, kept: Kept) {
        self.clock = self.clock.wrapping_add(1);
        let (now, pass) = (self.clock, self.pass);
        let bytes = kept
            .bytes()
            .saturating_add(key.len().saturating_mul(size_of::<u64>()))
            .saturating_add(size_of::<Entry>());
        let mut entry = Entry {
            kept,
            bytes,
            used: now,
            passes: Vec::new(),
        };
        entry.mark(self.current, pass, &self.viewports);
        self.entries.insert(key, entry);
        while self.bytes() > CACHE_BOUND {
            let live = &self.viewports;
            let oldest = self
                .entries
                .iter()
                .filter(|(_, entry)| entry.used != now && !entry.recent(live))
                .min_by_key(|(_, entry)| entry.used)
                .map(|(key, _)| key.clone());
            match oldest {
                Some(key) => {
                    self.entries.remove(&key);
                }
                None => break,
            }
        }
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
pub(crate) mod curve;

#[cfg(test)]
mod tests;
