//! A part's outer shadows as a mesh of quads, each colour computed on the
//! CPU (0.8.3 spec, the gpui part, *Open* 10: "several layers are fitted, and
//! only then a mesh").
//!
//! gpui's shadow shader approximates a blurred rounded box (Raph Levien's
//! method, gpui_renderer_wgpu and gpui-fast-wgpu `shaders.wgsl`,
//! `blurred_rounded_rect`) and misses the Gaussian at the corners by up to
//! 4.58 steps of 255 (KDE's K6); a corner radius fitted to the shader still
//! leaves 1.75 (the shadow trial, `frame/tests.rs`). Here each device pixel
//! outside the part gets the mean of the exact blurred shape over its square,
//! as CSS Backgrounds and Borders Level 3 §6.1.2 blurs it, and the layers are
//! laid over each other in sRGB with straight alpha, back to front, as CSS
//! composites them. Neighbouring pixels whose colours lie within
//! [`MERGE`] of a run's become one quad, first along a row, then the same
//! runs down the rows.
//!
//! The blurred box is the blurred rectangle, whose share of a pixel is the
//! product of two closed forms, less what each round corner cuts away,
//! integrated along the corner's arc by Gauss–Legendre quadrature, each node
//! again a product of a column's and a row's closed form. A layer with no
//! blur covers each pixel by its area, in closed form. A continuous corner
//! ([`corner`]) is integrated along its own curve, and so are its layers'
//! corners: a layer grown by the part's line follows the line.
//!
//! The mesh is computed once per corner radii, layers and the box's place
//! between two device pixels, the alpha of the fill over the part's edge
//! applied where it is laid out ([`kept`]), as a
//! nine-slice, as iced's painter computes its cells
//! (`connectors/native-theme-iced/src/shadow.rs`; the G1 review's fixes,
//! item 2): four corner patches and, between them, four straight strips,
//! each the profile of one row or column that any size of the box
//! stretches. A box too small for strips, or whose least nine-slice passes
//! [`BOUND`], is computed whole for its own size and place, within the
//! window. The cache holds no more than [`BOUND`] bytes; past it, the
//! meshes drawn before the previous frame go first, then the previous
//! frame's ([`frame_watch`]), never the frame's own. A pixel's colour is
//! computed where a patch needs it, so a mesh takes its corners' tables and
//! its patches, and no cell per pixel.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};
use std::rc::Rc;

use super::curve;
use corner::Curve;

mod corner;

/// How far beyond its shape a layer is computed, in standard deviations of
/// its blur: the Gaussian's share beyond is 3.2e-5 of the colour, under 0.01
/// of a step of 255.
const REACH: f64 = 4.0;

/// The largest difference, per premultiplied channel, between a pixel and
/// the run of its row it joins, and between a run and the quad of the rows
/// above it lengthens: a tenth of a step of 255. A pixel so lies within two
/// tenths of its quad's colour, which with the framebuffer's rounding (half
/// a step) stays within the one step the shadow test allows.
const MERGE: f64 = 0.1 / 255.0;

/// The largest difference between the shares two pixels taken as one are
/// covered by: under a fill of alpha `f`, no more than 254/255 below an
/// opaque one ([`on_steps`]), what [`kept`] leaves changes by `1 / (1 − f)`
/// times as much at the most, so by [`MERGE`].
const SAME_COVER: f64 = MERGE / 255.0;

/// The longest stretch of a corner's arc one piece of the quadrature spans,
/// in standard deviations of the blur: the integrand changes over about one.
const PIECE: f64 = 0.5;

/// The most pieces one corner's arc is cut into.
const MAX_PIECES: usize = 512;

/// The steps per device pixel of the grid a part's edges are put on before
/// they are floored and keyed, as iced's painter puts them (`shadow.rs`,
/// `GRID`): a place an `f32` carries with noise keeps one key, and an edge
/// moves by half a step at the most, 1/2048 of a pixel.
const GRID: f64 = 1024.0;

/// The budget decided for iced's shadow painter, its cache's 8 MiB (the G1
/// review's fixes, item 1, after iced's I1 review, item 2; the G5 G6
/// review's fixes, item 1): the most the cache keeps, and the most one
/// mesh's tables ([`table_bytes`]) and patches take while it is computed,
/// the patches given half of what the tables leave, as the patches laid
/// out for a paint copy them. A mesh past it is not built ([`TooLarge`]).
pub(crate) const BOUND: usize = 8 * 1024 * 1024;

/// The most pixels one mesh's region may span: as many as [`BOUND`] holds
/// at a byte per colour channel, as iced's painter counts its canvas and as
/// this mesh counted its pixels before it computed a pixel where a patch
/// needs it. It bounds the time a mesh takes (a spread of 1e4 px round a
/// box of any size), not its memory.
const WORK: f64 = BOUND as f64 / size_of::<[u8; 4]>() as f64;

/// Every device pixel, for a clip that cuts nothing.
const EVERYWHERE: [f64; 4] = [
    f64::NEG_INFINITY,
    f64::NEG_INFINITY,
    f64::INFINITY,
    f64::INFINITY,
];

/// A mesh that would take more than [`BOUND`] bytes, counted before
/// anything is allocated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TooLarge;

/// Abramowitz and Stegun, *Handbook of Mathematical Functions* (1964),
/// formula 7.1.26: `erf x ≈ 1 - (a1 t + … + a5 t⁵) e^(-x²)`, `t = 1 / (1 +
/// p x)`, for `x ≥ 0`, its error under 1.5e-7.
const AS_P: f64 = 0.327_591_1;
/// Formula 7.1.26's `a1` to `a5`.
const AS_A: [f64; 5] = [
    0.254_829_592,
    -0.284_496_736,
    1.421_413_741,
    -1.453_152_027,
    1.061_405_429,
];

/// The 8-point Gauss–Legendre rule on `[-1, 1]` (Abramowitz and Stegun,
/// table 25.4): the nodes `±x` and their weights.
const GL8: [(f64, f64); 4] = [
    (0.183_434_642_495_650, 0.362_683_783_378_362),
    (0.525_532_409_916_329, 0.313_706_645_877_887),
    (0.796_666_477_413_627, 0.222_381_034_453_374),
    (0.960_289_856_497_536, 0.101_228_536_290_376),
];

/// The sides of the middle each node of [`GL8`] stands on, `−x` and `+x`.
const GL8_SIGNS: [f64; 2] = [-1.0, 1.0];

/// A box with rounded corners in device pixels, its radii fitted to it:
/// top left, top right, bottom right, bottom left, each across and down
/// (a quarter ellipse where the two differ), or continuous ones
/// ([`corner::Curve`]), the same both ways.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct DeviceBox {
    pub(crate) left: f64,
    pub(crate) top: f64,
    pub(crate) right: f64,
    pub(crate) bottom: f64,
    pub(crate) radii: [[f64; 2]; 4],
    pub(crate) continuous: bool,
}

impl DeviceBox {
    fn width(&self) -> f64 {
        self.right - self.left
    }

    fn height(&self) -> f64 {
        self.bottom - self.top
    }

    /// The radii scaled down together where two of them pass their side
    /// (CSS §4.5): the radii across against the width, those down against
    /// the height.
    fn fitted(mut self) -> Self {
        let [tl, tr, br, bl] = self.radii;
        let mut factor: f64 = 1.0;
        for (side, sum) in [
            (self.width(), tl[0] + tr[0]),
            (self.height(), tr[1] + br[1]),
            (self.width(), br[0] + bl[0]),
            (self.height(), bl[1] + tl[1]),
        ] {
            if sum > 0.0 {
                factor = factor.min(side.max(0.0) / sum);
            }
        }
        if factor < 1.0 {
            self.radii = self.radii.map(|radius| radius.map(|r| r * factor));
        }
        self
    }

    /// The box grown by `growth` on every side (shrunk where negative), its
    /// corners grown as CSS §6.1.1 grows a shadow's, each radius apart, then
    /// moved by `(dx, dy)`.
    fn shadow(&self, growth: f64, dx: f64, dy: f64) -> Self {
        Self {
            left: self.left - growth + dx,
            top: self.top - growth + dy,
            right: self.right + growth + dx,
            bottom: self.bottom + growth + dy,
            radii: self
                .radii
                .map(|radius| radius.map(|r| grown_radius(r, growth))),
            continuous: self.continuous,
        }
        .fitted()
    }

    /// The curve of a continuous corner of radii `[across, down]`.
    fn curve(&self, [across, down]: [f64; 2]) -> Curve {
        Curve::of(across.min(down), [self.width() / 2.0, self.height() / 2.0])
    }

    /// How far a corner of radii `radius` reaches from the box's corner,
    /// across and down: its radii, or a continuous one's curve.
    fn extent(&self, radius: [f64; 2]) -> [f64; 2] {
        if self.continuous && round(radius) {
            self.curve(radius).extent()
        } else {
            radius
        }
    }

    /// [`inset_at`] of a corner of radii `radius`, a continuous one's curve
    /// included.
    fn inset(&self, radius: [f64; 2], depth: f64) -> f64 {
        if self.continuous && round(radius) {
            self.curve(radius).across_at(radius[1] - depth)
        } else {
            inset_at(radius, depth)
        }
    }

    /// [`elliptic_cut_area`] of a corner of radii `radius`, a continuous
    /// one's curve included.
    fn cut(&self, radius: [f64; 2], u: (f64, f64), v: (f64, f64)) -> f64 {
        if self.continuous {
            let [across, down] = radius;
            self.curve(radius)
                .cut_area((across - u.1, across - u.0), (down - v.1, down - v.0))
        } else {
            elliptic_cut_area(radius, u, v)
        }
    }

    /// The left edge at the height `y`, inside the box.
    fn left_at(&self, y: f64) -> f64 {
        let [tl, _, _, bl] = self.radii;
        let top = self.inset(tl, self.top + tl[1] - y);
        self.left + top.max(self.inset(bl, y - (self.bottom - bl[1])))
    }

    /// The right edge at the height `y`, inside the box.
    fn right_at(&self, y: f64) -> f64 {
        let [_, tr, br, _] = self.radii;
        let top = self.inset(tr, self.top + tr[1] - y);
        self.right - top.max(self.inset(br, y - (self.bottom - br[1])))
    }

    /// Between the heights `a` and `b`: the outermost left and right edges,
    /// and the innermost. Each edge runs in from a corner, straight, and out
    /// to the other corner, so the outermost lies at `a`, at `b` or where a
    /// corner meets the straight part, the innermost at `a` or `b`.
    fn spans(&self, a: f64, b: f64) -> Spans {
        let [tl, tr, br, bl] = self.radii.map(|radius| self.extent(radius));
        let heights = |top: [f64; 2], bottom: [f64; 2]| {
            [
                a,
                b,
                (self.top + top[1]).clamp(a, b),
                (self.bottom - bottom[1]).clamp(a, b),
            ]
        };
        let outer_left = heights(tl, bl)
            .into_iter()
            .map(|y| self.left_at(y))
            .fold(f64::INFINITY, f64::min);
        let outer_right = heights(tr, br)
            .into_iter()
            .map(|y| self.right_at(y))
            .fold(f64::NEG_INFINITY, f64::max);
        let inner_left = self.left_at(a).max(self.left_at(b));
        let inner_right = self.right_at(a).min(self.right_at(b));
        ((outer_left, outer_right), (inner_left, inner_right))
    }

    /// The share of the pixel `(x, y)` the box covers: the rectangle's
    /// overlap less what each round corner cuts from it ([`DeviceBox::cut`]).
    fn share(&self, x: i32, y: i32) -> f64 {
        let (l, t) = (f64::from(x), f64::from(y));
        let (r, b) = (l + 1.0, t + 1.0);
        let across = (r.min(self.right) - l.max(self.left)).max(0.0);
        let down = (b.min(self.bottom) - t.max(self.top)).max(0.0);
        let cut: f64 = self
            .corners()
            .into_iter()
            .filter(|(radius, ..)| round(*radius))
            .map(|(radius, cx, cy, sx, sy)| {
                self.cut(
                    radius,
                    ordered(sx * (l - cx), sx * (r - cx)),
                    ordered(sy * (t - cy), sy * (b - cy)),
                )
            })
            .sum();
        (across * down - cut).clamp(0.0, 1.0)
    }

    /// The four corners: each with its radii across and down, its
    /// ellipse's centre and the directions out of the box,
    /// `(radii, cx, cy, sx, sy)`.
    fn corners(&self) -> [([f64; 2], f64, f64, f64, f64); 4] {
        let [tl, tr, br, bl] = self.radii;
        [
            (tl, self.left + tl[0], self.top + tl[1], -1.0, -1.0),
            (tr, self.right - tr[0], self.top + tr[1], 1.0, -1.0),
            (br, self.right - br[0], self.bottom - br[1], 1.0, 1.0),
            (bl, self.left + bl[0], self.bottom - bl[1], -1.0, 1.0),
        ]
    }
}

/// A row's outermost left and right edges, and its innermost
/// ([`DeviceBox::spans`]).
type Spans = ((f64, f64), (f64, f64));

/// The spans of a row the box does not cross.
const CLEAR: Spans = (
    (f64::INFINITY, f64::NEG_INFINITY),
    (f64::INFINITY, f64::NEG_INFINITY),
);

/// Whether a corner of radii `[across, down]` is round: both above 0.
fn round([across, down]: [f64; 2]) -> bool {
    across > 0.0 && down > 0.0
}

/// A corner's radius when its box grows by `growth` (shrinks where
/// negative): CSS §6.1.1.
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

/// How far a corner of radii `[across, down]` lies inside the left or
/// right edge at `depth` down from its centre towards the corner; 0
/// outside the corner.
fn inset_at([across, down]: [f64; 2], depth: f64) -> f64 {
    if across <= 0.0 || down <= 0.0 || depth <= 0.0 {
        return 0.0;
    }
    let depth = depth.min(down);
    across - across / down * (down * down - depth * depth).max(0.0).sqrt()
}

/// One layer, in device pixels: how far it grows the part's box (shrinks it
/// where negative), how far it moves it, the standard deviation of its blur
/// and its colour (sRGB, straight alpha).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MeshLayer {
    pub(crate) growth: f64,
    pub(crate) dx: f64,
    pub(crate) dy: f64,
    pub(crate) sigma: f64,
    pub(crate) color: [f32; 4],
}

impl MeshLayer {
    /// The layer's shape round `part`: grown by its spread, its corners as
    /// CSS §6.1.1 grows them, moved by its offset.
    fn shape(&self, part: &DeviceBox) -> DeviceBox {
        part.shadow(self.growth, self.dx, self.dy)
    }

    /// How far beyond its shape it is computed.
    fn reach(&self) -> f64 {
        REACH * self.sigma + 1.0
    }
}

/// One quad of the mesh: device pixels `x0..x1` by `y0..y1`, its colour
/// (sRGB, straight alpha).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Patch {
    pub(crate) x0: i32,
    pub(crate) y0: i32,
    pub(crate) x1: i32,
    pub(crate) y1: i32,
    pub(crate) color: [f32; 4],
    /// The share of each of its pixels the part covers, which the colour is
    /// yet to be cut by ([`kept`]); 0 once it is.
    cover: f32,
}

/// How much of a shadow a pixel the part covers by the share `cover` keeps,
/// where the part lays the alpha `under` over its edge ([`mesh`]).
fn kept(cover: f32, under: Option<f64>) -> f32 {
    let c = f64::from(cover);
    let kept = match under {
        None => 1.0 - c,
        Some(f) if f < 1.0 => (1.0 - c) / (1.0 - c * f),
        Some(_) => 1.0,
    };
    kept as f32
}

/// `erf x`, by [`AS_A`] and [`AS_P`].
fn erf(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + AS_P * z);
    let poly = AS_A.iter().rev().fold(0.0, |sum, a| (sum + a) * t);
    let e = 1.0 - poly * (-z * z).exp();
    if x < 0.0 { -e } else { e }
}

/// The standard normal distribution's `Φ(t)`.
fn phi_cdf(t: f64) -> f64 {
    0.5 * (1.0 + erf(t * FRAC_1_SQRT_2))
}

/// `∫ Φ`: `t Φ(t) + φ(t)`.
fn phi_integral(t: f64) -> f64 {
    t * phi_cdf(t) + (-0.5 * t * t).exp() / (2.0 * PI).sqrt()
}

/// The mean over the pixel `[p, p + 1]` of the share of a Gaussian of
/// `sigma` centred at a point of the pixel that lies below `a`: 1 well
/// below, 0 well above. With no blur, the share of the pixel below `a`.
fn below(a: f64, p: f64, sigma: f64) -> f64 {
    if sigma <= 0.0 {
        return (a - p).clamp(0.0, 1.0);
    }
    sigma * (phi_integral((a - p) / sigma) - phi_integral((a - p - 1.0) / sigma))
}

/// The share of the pixel `[p, p + 1]` the span `lo..hi` covers, blurred by
/// `sigma`.
fn span_share(lo: f64, hi: f64, p: f64, sigma: f64) -> f64 {
    below(hi, p, sigma) - below(lo, p, sigma)
}

/// `∫ √(r² - u²) du` from 0 to `u`, `u` in `0..=r`.
fn arc_area(r: f64, u: f64) -> f64 {
    let u = u.clamp(0.0, r);
    0.5 * (u * (r * r - u * u).max(0.0).sqrt() + r * r * (u / r).clamp(-1.0, 1.0).asin())
}

/// The area of a corner's cut (the square of `r` outside its quarter
/// circle) inside the rectangle `ua..ub` by `va..vb` of the corner's own
/// coordinates, both measured out of the box from the circle's centre.
fn cut_area(r: f64, (ua, ub): (f64, f64), (va, vb): (f64, f64)) -> f64 {
    let (ua, ub) = (ua.clamp(0.0, r), ub.clamp(0.0, r));
    let (va, vb) = (va.clamp(0.0, r), vb.clamp(0.0, r));
    if ub <= ua || vb <= va {
        return 0.0;
    }
    // Below the circle's height vb (u < u_b) nothing is cut; between u_b and
    // u_a the cut runs from the circle up to vb; beyond u_a the whole height.
    let u_b = (r * r - vb * vb).max(0.0).sqrt().clamp(ua, ub);
    let u_a = (r * r - va * va).max(0.0).sqrt().clamp(ua, ub);
    let middle = vb * (u_a - u_b) - (arc_area(r, u_a) - arc_area(r, u_b));
    middle.max(0.0) + (vb - va) * (ub - u_a)
}

/// [`cut_area`] of a corner of radii `[across, down]`, a quarter ellipse:
/// the quarter circle of `down` stretched across by `across / down`.
fn elliptic_cut_area([across, down]: [f64; 2], (ua, ub): (f64, f64), v: (f64, f64)) -> f64 {
    let k = down / across;
    cut_area(down, (ua * k, ub * k), v) / k
}

/// A layer's share of each pixel of the region, row by row: the
/// rectangle's product of a column's and a row's share, less the four
/// corners' cuts.
struct Coverage {
    columns: Vec<f64>,
    rows: Vec<f64>,
    corners: Vec<CornerCut>,
}

/// What one round corner cuts from the blurred rectangle, for the pixels of
/// its rectangle, `width` columns from `x0`, rows from `y0`.
struct CornerCut {
    x0: i32,
    y0: i32,
    width: usize,
    kind: CutKind,
}

enum CutKind {
    /// Blurred: the quadrature's nodes.
    Nodes(Vec<Node>),
    /// Not blurred: each pixel's cut area, row by row.
    Areas(Vec<f64>),
}

impl CornerCut {
    /// The cut at the pixel `(x, y)`; `None` outside the corner's rectangle,
    /// which its blur does not reach.
    fn at(&self, x: i32, y: i32) -> Option<f64> {
        let c = usize::try_from(x.checked_sub(self.x0)?).ok()?;
        let r = usize::try_from(y.checked_sub(self.y0)?).ok()?;
        if c >= self.width {
            return None;
        }
        match &self.kind {
            CutKind::Nodes(nodes) => nodes
                .iter()
                .map(|(w, cols, rows)| Some(w * cols.get(c)? * rows.get(r)?))
                .sum(),
            CutKind::Areas(areas) => areas
                .get(r.checked_mul(self.width)?.checked_add(c)?)
                .copied(),
        }
    }
}

impl Coverage {
    fn new(shape: &DeviceBox, sigma: f64, (x0, x1): (i32, i32), (y0, y1): (i32, i32)) -> Self {
        let s = shape;
        let columns = (x0..x1)
            .map(|x| span_share(s.left, s.right, f64::from(x), sigma))
            .collect();
        let rows = (y0..y1)
            .map(|y| span_share(s.top, s.bottom, f64::from(y), sigma))
            .collect();
        let reach = REACH * sigma + 1.0;
        let corners = s
            .corners()
            .into_iter()
            .filter(|(r, ..)| round(*r))
            .map(|(r, cx, cy, sx, sy)| {
                // The corner's rectangle, from the box's corner in by what
                // its curve reaches (a quarter ellipse's to its centre), and
                // the pixels its blur reaches.
                let [ex, ey] = s.extent(r);
                let (sq_x0, sq_x1) = ordered(cx + sx * (r[0] - ex), cx + sx * r[0]);
                let (sq_y0, sq_y1) = ordered(cy + sy * (r[1] - ey), cy + sy * r[1]);
                let cx0 = ((sq_x0 - reach).floor() as i32).max(x0);
                let cx1 = ((sq_x1 + reach).ceil() as i32).min(x1).max(cx0);
                let cy0 = ((sq_y0 - reach).floor() as i32).max(y0);
                let cy1 = ((sq_y1 + reach).ceil() as i32).min(y1).max(cy0);
                let width = cx1.abs_diff(cx0) as usize;
                let kind = if sigma > 0.0 {
                    let (xs, ys) = ((cx0, cx1), (cy0, cy1));
                    CutKind::Nodes(if s.continuous {
                        let edges = (cx + sx * r[0], cy + sy * r[1]);
                        curved_nodes(&s.curve(r), edges, (sx, sy), sigma, xs, ys)
                    } else {
                        nodes(r, (cx, cy), (sx, sy), sigma, xs, ys)
                    })
                } else {
                    let local =
                        |p: f64, c: f64, dir: f64| ordered(dir * (p - c), dir * (p + 1.0 - c));
                    CutKind::Areas(
                        (cy0..cy1)
                            .flat_map(|y| {
                                (cx0..cx1).map(move |x| {
                                    s.cut(
                                        r,
                                        local(f64::from(x), cx, sx),
                                        local(f64::from(y), cy, sy),
                                    )
                                })
                            })
                            .collect(),
                    )
                };
                CornerCut {
                    x0: cx0,
                    y0: cy0,
                    width,
                    kind,
                }
            })
            .collect();
        Self {
            columns,
            rows,
            corners,
        }
    }
}

/// `(a, b)` in rising order.
fn ordered(a: f64, b: f64) -> (f64, f64) {
    if a <= b { (a, b) } else { (b, a) }
}

/// The quadrature of one blurred corner's cut, of radii `[a, b]` across
/// and down: along the arc `u = a sin θ`, `θ` in `0..π/2`, the cut runs out
/// from the ellipse at `v = b cos θ` to `b`; each node's weight is the
/// rule's times `a cos θ`, with the node's share of each column (the
/// Gaussian's mass over the column at `u`) and of each row (the mean share
/// of the cut's span `v`). The corner's ellipse has its centre at
/// `centre`, `out` the directions out of the box.
fn nodes(
    [a, b]: [f64; 2],
    (cx, cy): (f64, f64),
    (sx, sy): (f64, f64),
    sigma: f64,
    xs: (i32, i32),
    ys: (i32, i32),
) -> Vec<Node> {
    let arc = FRAC_PI_2 * a.max(b);
    let pieces = ((arc / (PIECE * sigma)).ceil().max(1.0) as usize).min(MAX_PIECES);
    let step = FRAC_PI_2 / pieces as f64;
    let mut out = Vec::new();
    for piece in 0..pieces {
        let mid = (piece as f64 + 0.5) * step;
        for &(x, w) in &GL8 {
            for sign in GL8_SIGNS {
                let theta = mid + sign * x * step / 2.0;
                let weight = w * step / 2.0 * a * theta.cos();
                let column_at = cx + sx * a * theta.sin();
                let span = ordered(cy + sy * b * theta.cos(), cy + sy * b);
                out.push(node(weight, column_at, span, sigma, xs, ys));
            }
        }
    }
    out
}

/// One node of a blurred corner's quadrature: its weight, its share of each
/// column and of each row of the corner's rectangle.
type Node = (f64, Vec<f64>, Vec<f64>);

/// The node of weight `weight` at `column_at`, where the cut spans `lo..hi`
/// down: its share of each column `x0..x1` (the Gaussian's mass over the
/// column) and of each row `y0..y1` (the mean share of the span).
fn node(
    weight: f64,
    column_at: f64,
    (lo, hi): (f64, f64),
    sigma: f64,
    (x0, x1): (i32, i32),
    (y0, y1): (i32, i32),
) -> Node {
    let cols = (x0..x1)
        .map(|x| {
            let p = f64::from(x);
            phi_cdf((p + 1.0 - column_at) / sigma) - phi_cdf((p - column_at) / sigma)
        })
        .collect();
    let rows = (y0..y1)
        .map(|y| span_share(lo, hi, f64::from(y), sigma))
        .collect();
    (weight, cols, rows)
}

/// [`nodes`] of a continuous corner, `curve` its curve and `edge` the box's
/// corner it rounds: the cut runs from the curve to the box's edge.
fn curved_nodes(
    curve: &Curve,
    (ex, ey): (f64, f64),
    (sx, sy): (f64, f64),
    sigma: f64,
    xs: (i32, i32),
    ys: (i32, i32),
) -> Vec<Node> {
    curve
        .nodes(sigma)
        .into_iter()
        .map(|[weight, across, down]| {
            node(
                weight,
                ex - sx * across,
                ordered(ey - sy * down, ey),
                sigma,
                xs,
                ys,
            )
        })
        .collect()
}

/// The patches of the mesh as the cache keeps them.
#[derive(Debug, PartialEq)]
enum Slices {
    /// A box computed whole: every patch, in the device pixels the box was
    /// given in.
    Whole(Vec<Patch>),
    /// The four corners and the four strips between them.
    Nine(Nine),
}

/// A nine-slice: the strips' cut lines and what lies round them.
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
    corners: [Vec<Patch>; 4],
    /// The top strip's rows, from the floored top.
    top: Vec<Run>,
    /// The bottom strip's rows, from the floored bottom.
    bottom: Vec<Run>,
    /// The left strip's columns, from the floored left.
    left: Vec<Run>,
    /// The right strip's columns, from the floored right.
    right: Vec<Run>,
}

/// Rows or columns `from..to` of one colour across a strip (sRGB, straight
/// alpha), which the part covers by one share, as a [`Patch`]'s.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Run {
    from: i32,
    to: i32,
    color: [f32; 4],
    cover: f32,
}

impl Slices {
    /// The patches for a box whose floored left, top, right and bottom are
    /// `anchors`, each cut to `clip` (left, top, right, bottom) and, where
    /// the part covers some of it, by what the part lays over its edge
    /// ([`kept`]); those nothing is left of are left out.
    fn lay_out(
        &self,
        [fl, ft, fr, fb]: [i32; 4],
        clip: [i32; 4],
        under: Option<f64>,
    ) -> Vec<Patch> {
        let mut out = Vec::new();
        let mut emit = |patch: Patch| {
            let [r, g, b, a] = patch.color;
            let a = a * kept(patch.cover, under);
            if let Some(patch) = within(patch, clip).filter(|_| a > 0.0) {
                out.push(Patch {
                    color: [r, g, b, a],
                    cover: 0.0,
                    ..patch
                });
            }
        };
        match self {
            Self::Whole(patches) => patches.iter().copied().for_each(&mut emit),
            Self::Nine(nine) => {
                let [cl, ct, cr, cb] = nine.cuts;
                let shifts = [(fl, ft), (fr, ft), (fr, fb), (fl, fb)];
                for (corner, (dx, dy)) in nine.corners.iter().zip(shifts) {
                    for patch in corner {
                        emit(Patch {
                            x0: patch.x0.saturating_add(dx),
                            y0: patch.y0.saturating_add(dy),
                            x1: patch.x1.saturating_add(dx),
                            y1: patch.y1.saturating_add(dy),
                            ..*patch
                        });
                    }
                }
                let (x0, x1) = (fl.saturating_add(cl), fr.saturating_add(cr));
                let (y0, y1) = (ft.saturating_add(ct), fb.saturating_add(cb));
                for (runs, at) in [(&nine.top, ft), (&nine.bottom, fb)] {
                    for run in runs {
                        emit(Patch {
                            x0,
                            y0: at.saturating_add(run.from),
                            x1,
                            y1: at.saturating_add(run.to),
                            color: run.color,
                            cover: run.cover,
                        });
                    }
                }
                for (runs, at) in [(&nine.left, fl), (&nine.right, fr)] {
                    for run in runs {
                        emit(Patch {
                            x0: at.saturating_add(run.from),
                            y0,
                            x1: at.saturating_add(run.to),
                            y1,
                            color: run.color,
                            cover: run.cover,
                        });
                    }
                }
            }
        }
        out
    }

    /// The bytes these patches take.
    fn bytes(&self) -> usize {
        let patches = |v: &[Patch]| v.len().saturating_mul(size_of::<Patch>());
        let runs = |v: &[Run]| v.len().saturating_mul(size_of::<Run>());
        let held = match self {
            Self::Whole(all) => patches(all),
            Self::Nine(nine) => nine
                .corners
                .iter()
                .map(|corner| patches(corner))
                .chain([&nine.top, &nine.bottom, &nine.left, &nine.right].map(|r| runs(r)))
                .fold(0, usize::saturating_add),
        };
        held.saturating_add(size_of::<Self>())
    }
}

/// `patch` cut to `clip` (left, top, right, bottom); `None` where nothing
/// of it is left.
fn within(patch: Patch, [left, top, right, bottom]: [i32; 4]) -> Option<Patch> {
    let cut = Patch {
        x0: patch.x0.max(left),
        y0: patch.y0.max(top),
        x1: patch.x1.min(right),
        y1: patch.y1.min(bottom),
        ..patch
    };
    (cut.x0 < cut.x1 && cut.y0 < cut.y1).then_some(cut)
}

/// `v` on the grid of [`GRID`] steps per device pixel.
fn on_grid(v: f64) -> f64 {
    (v * GRID).round() / GRID
}

/// The strips' cut lines of a box with `part`'s corners whose left, top,
/// right and bottom lie `phases` past their floors, as [`Nine::cuts`] states
/// them: the strips begin where neither a round corner of the box nor any
/// layer's corner or edge across the strip reaches, within the layer's
/// reach. `None` where a number is not finite.
fn cut_lines(phases: [f64; 4], part: &DeviceBox, layers: &[MeshLayer]) -> Option<[i32; 4]> {
    let [pl, pt, pr, pb] = phases;
    // A continuous corner reaches as far as a box with the room gives it,
    // and is cut at the middle of the side, so the least box gives every
    // side room for two of the largest.
    let (radii, reaches) = if part.continuous {
        let largest = part.radii.as_flattened().iter().copied();
        let largest = largest.fold(0.0, f64::max);
        ([[largest; 2]; 4], f64::from(curve::REACH))
    } else {
        (part.radii, 1.0)
    };
    let [tl, tr, br, bl] = radii.map(|r| r.map(|r| r * reaches));
    let mut left = pl + tl[0].max(bl[0]);
    let mut top = pt + tl[1].max(tr[1]);
    let mut right = pr - tr[0].max(br[0]);
    let mut bottom = pb - br[1].max(bl[1]);
    for layer in layers {
        let growth = layer.growth;
        let [gtl, gtr, gbr, gbl] = radii.map(|r| r.map(|r| grown_radius(r, growth) * reaches));
        let reach = layer.reach();
        left = left.max(pl - growth + layer.dx + gtl[0].max(gbl[0]) + reach);
        top = top.max(pt - growth + layer.dy + gtl[1].max(gtr[1]) + reach);
        right = right.min(pr + growth + layer.dx - gtr[0].max(gbr[0]) - reach);
        bottom = bottom.min(pb + growth + layer.dy - gbr[1].max(gbl[1]) - reach);
    }
    [left, top, right, bottom]
        .iter()
        .all(|v| v.is_finite())
        .then_some([left.ceil(), top.ceil(), right.floor(), bottom.floor()].map(|v| v as i32))
}

/// The nine-slice of a box with `part`'s corners whose edges lie `phases`
/// past their floors, computed on the least such box whose strips are one
/// pixel long, with the strips' cut lines `cuts`; `None` where that box's
/// mesh is too large ([`Field::of`], [`Field::merged`]).
fn nine_slice(
    phases: [f64; 4],
    part: &DeviceBox,
    layers: &[MeshLayer],
    cuts: [i32; 4],
) -> Option<Slices> {
    let [cl, ct, _, _] = cuts;
    let part = least_box(phases, part, cuts);
    let (fr, fb) = (part.right.floor() as i32, part.bottom.floor() as i32);
    let region = region(&part, layers, EVERYWHERE)?;
    let field = Field::of(&part, layers, region)?;
    let mut budget = field.budget;
    let [gx0, gy0, gx1, gy1] = [field.x0, field.y0, field.x1, field.y1];
    let (x_after, y_after) = (cl.saturating_add(1), ct.saturating_add(1));
    let corners = [
        field.merged((gx0, cl), (gy0, ct), (0, 0), &mut budget)?,
        field.merged((x_after, gx1), (gy0, ct), (fr, 0), &mut budget)?,
        field.merged((x_after, gx1), (y_after, gy1), (fr, fb), &mut budget)?,
        field.merged((gx0, cl), (y_after, gy1), (0, fb), &mut budget)?,
    ];
    let column = |from: i32, to: i32, shift: i32| {
        runs((from..to).map(|y| (y.saturating_sub(shift), field.at(cl, y))))
    };
    let row = |from: i32, to: i32, shift: i32| {
        runs((from..to).map(|x| (x.saturating_sub(shift), field.at(x, ct))))
    };
    let strips = [
        column(gy0, ct, 0),
        column(y_after, gy1, fb),
        row(gx0, cl, 0),
        row(x_after, gx1, fr),
    ];
    if !strips_fit(&strips, budget) {
        return None;
    }
    let [top, bottom, left, right] = strips;
    Some(Slices::Nine(Nine {
        cuts,
        corners,
        top,
        bottom,
        left,
        right,
    }))
}

/// Whether the strips' runs, `strips`, fit in the `budget` bytes the
/// corners left ([`Field::merged`]).
fn strips_fit(strips: &[Vec<Run>], budget: f64) -> bool {
    let spent = strips
        .iter()
        .map(|strip| strip.len() as f64 * size_of::<Run>() as f64)
        .sum::<f64>();
    spent <= budget
}

/// The least box with `part`'s corners whose edges lie `phases` past their
/// floors and whose strips, by the cut lines `cuts`, are one pixel long: its
/// left and top floored at 0, its right and bottom at `cl + 1 − cr` and
/// `ct + 1 − cb`.
fn least_box(phases: [f64; 4], part: &DeviceBox, [cl, ct, cr, cb]: [i32; 4]) -> DeviceBox {
    let [pl, pt, pr, pb] = phases;
    let fr = cl.saturating_add(1).saturating_sub(cr);
    let fb = ct.saturating_add(1).saturating_sub(cb);
    DeviceBox {
        left: pl,
        top: pt,
        right: f64::from(fr) + pr,
        bottom: f64::from(fb) + pb,
        ..*part
    }
}

/// Runs along a strip of pixels like the run's first ([`close`]), not
/// clear: each `(at, pixel)` in order, `at` rising by one, the pixel as
/// [`Field::at`] gives it; the runs' colours with straight alpha.
fn runs(cells: impl Iterator<Item = (i32, Tone)>) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for (at, tone) in cells {
        let (color, cover) = tone;
        if color[3] <= 0.0 {
            continue;
        }
        match out.last_mut() {
            Some(run) if run.to == at && close((run.color, run.cover), tone) => {
                run.to = at.saturating_add(1);
            }
            _ => out.push(Run {
                from: at,
                to: at.saturating_add(1),
                color,
                cover,
            }),
        }
    }
    for run in &mut out {
        run.color = straight(run.color);
    }
    out
}

thread_local! {
    /// The meshes drawn on this thread, as [`Cache`] keeps them.
    static MESHES: RefCell<Cache> = RefCell::new(Cache::default());
    /// The frames that ended on this thread since it began, as
    /// [`FrameEnd`] counts them.
    static FRAME: Cell<u64> = const { Cell::new(0) };
    /// The windows, by their ids, whose [`FrameEnd`] is out, waiting for
    /// their frame to end.
    static WATCHED: RefCell<HashSet<u64>> = RefCell::new(HashSet::new());
}

#[cfg(test)]
thread_local! {
    /// How many meshes were computed on this thread.
    static BUILT: Cell<usize> = const { Cell::new(0) };
}

/// The end of the frame the window `window` (its id) is drawing, where no
/// other waits for it: the caller hands it to the window, which drops it
/// when its next frame begins (gpui's `Window::on_next_frame` drops its
/// callback when it runs or when the window goes), and the frame's meshes
/// then are the previous frame's. Each window has its own, so a window
/// that draws no more frames keeps no other window's meshes current.
pub(crate) fn frame_watch(window: u64) -> Option<FrameEnd> {
    WATCHED
        .with(|watched| {
            watched
                .try_borrow_mut()
                .is_ok_and(|mut watched| watched.insert(window))
        })
        .then_some(FrameEnd(window))
}

/// Whether a [`FrameEnd`] of the window `window` is out.
#[cfg(test)]
pub(crate) fn watched(window: u64) -> bool {
    WATCHED.with(|watched| watched.borrow().contains(&window))
}

/// A window's frame's end, which [`frame_watch`] gives out. When it ends,
/// the cache is trimmed to [`BOUND`], so a frame that drew more than that
/// keeps no more after it.
pub(crate) struct FrameEnd(u64);

impl Drop for FrameEnd {
    fn drop(&mut self) {
        let _ = FRAME.try_with(|frame| frame.set(frame.get().wrapping_add(1)));
        let _ = WATCHED.try_with(|watched| {
            if let Ok(mut watched) = watched.try_borrow_mut() {
                watched.remove(&self.0);
            }
        });
        let _ = MESHES.try_with(|meshes| {
            if let Ok(mut meshes) = meshes.try_borrow_mut() {
                meshes.trim(FRAME.with(Cell::get));
            }
        });
    }
}

/// The patches of `key`, from this thread's cache, computed by `make` and
/// kept where it holds none; computed and not kept where the cache is in
/// use already. `None`, and nothing kept, where `make` gives none.
fn cached(key: Vec<u64>, make: impl FnOnce() -> Option<Slices>) -> Option<Rc<Slices>> {
    let make = || {
        let made = make();
        #[cfg(test)]
        if made.is_some() {
            BUILT.with(|built| built.set(built.get().saturating_add(1)));
        }
        made
    };
    MESHES.with(|meshes| match meshes.try_borrow_mut() {
        Ok(mut meshes) => meshes.get(key, make),
        Err(_) => make().map(Rc::new),
    })
}

/// The meshes computed so far, no more than [`BOUND`] bytes of them, as
/// iced's whole cache (the G5 G6 review's fixes, item 1): past it, those
/// drawn before the previous frame are dropped first, the least recently
/// drawn first, then the previous frame's (the G1 review's fixes, item 2,
/// keeps them where the bound allows); never one of the frame being drawn,
/// which its patches, in the frame's scene too, hold anyway.
#[derive(Default)]
struct Cache {
    entries: HashMap<Vec<u64>, Entry>,
    clock: u64,
}

/// One key's patches, the bytes they take, when they were last drawn, and
/// in which frame ([`FRAME`]).
struct Entry {
    slices: Rc<Slices>,
    bytes: usize,
    used: u64,
    frame: u64,
}

impl Cache {
    /// The patches of `key`, computed by `make` where none are kept; `None`,
    /// and nothing kept, where `make` gives none.
    fn get(&mut self, key: Vec<u64>, make: impl FnOnce() -> Option<Slices>) -> Option<Rc<Slices>> {
        self.clock = self.clock.wrapping_add(1);
        let now = self.clock;
        let frame = FRAME.with(Cell::get);
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.used = now;
            entry.frame = frame;
            return Some(Rc::clone(&entry.slices));
        }
        let slices = Rc::new(make()?);
        let bytes = slices
            .bytes()
            .saturating_add(key.len().saturating_mul(size_of::<u64>()))
            .saturating_add(size_of::<Entry>());
        self.entries.insert(
            key,
            Entry {
                slices: Rc::clone(&slices),
                bytes,
                used: now,
                frame,
            },
        );
        self.trim(frame);
        Some(slices)
    }

    /// Drops meshes till the kept take no more than [`BOUND`] bytes: older
    /// than the previous frame first, then the previous frame's, the least
    /// recently drawn first; never one of `frame`, the frame being drawn.
    fn trim(&mut self, frame: u64) {
        while self.bytes() > BOUND {
            let oldest = self
                .entries
                .iter()
                .filter(|(_, entry)| entry.frame != frame)
                .min_by_key(|(_, entry)| (entry.frame.saturating_add(1) >= frame, entry.used))
                .map(|(key, _)| key.clone());
            match oldest {
                Some(key) => {
                    self.entries.remove(&key);
                }
                None => break,
            }
        }
    }

    /// The bytes the kept patches take.
    fn bytes(&self) -> usize {
        self.entries
            .values()
            .map(|entry| entry.bytes)
            .fold(0, usize::saturating_add)
    }
}

/// The key of a mesh: its kind, the numbers of its box (its phases for a
/// nine-slice, its edges for a whole one), `part`'s corners, its layers
/// and, for a whole one, the region computed. What the part draws over its
/// edge is none of it, so a part that fades keeps its mesh
/// ([`Slices::lay_out`]).
fn key(
    kind: u64,
    edges: [f64; 4],
    part: &DeviceBox,
    layers: &[MeshLayer],
    region: Option<[i32; 4]>,
) -> Vec<u64> {
    let mut key = Vec::with_capacity(layers.len().saturating_add(3).saturating_mul(8));
    key.push(kind);
    key.extend(edges.map(f64::to_bits));
    key.extend(part.radii.as_flattened().iter().map(|r| r.to_bits()));
    key.push(u64::from(part.continuous));
    for layer in layers {
        key.extend([layer.growth, layer.dx, layer.dy, layer.sigma].map(f64::to_bits));
        key.extend(layer.color.map(|c| u64::from(c.to_bits())));
    }
    key.extend(
        region
            .into_iter()
            .flatten()
            .map(|edge| u64::from(edge.cast_unsigned())),
    );
    key
}

/// The mesh of `layers` (the back one first) outside `part`, within `clip`
/// (left, top, right, bottom: the device pixels that can be seen), from
/// the cache where it is kept. A pixel wholly inside the part gets
/// nothing. One its edge crosses, which the box covers by a share `c`,
/// gets the layers' colour times `1 − c` with no fill over the part's edge,
/// and times `(1 − c) / (1 − c·f)` under a fill of alpha `under` `f` below
/// 1: once the fill's own anti-aliasing lays it over the pixel, the pixel
/// holds the fill by `c` and the shadow by `1 − c`, as the shadow is cut
/// out of the box (iced's painter, `shadow.rs` `Grid::of`, as the G1
/// review's fixes, item 3, decided); under an opaque fill the whole colour,
/// which the fill covers.
///
/// # Errors
///
/// [`TooLarge`] where the mesh would pass [`BOUND`] or [`WORK`] (its
/// tables counted before anything is computed, its patches as they are
/// made), or a number it is made from is not finite; nothing is cached
/// then.
pub(crate) fn mesh(
    part: &DeviceBox,
    layers: &[MeshLayer],
    under: Option<f64>,
    clip: [f64; 4],
) -> Result<Vec<Patch>, TooLarge> {
    if layers.is_empty() {
        return Ok(Vec::new());
    }
    let under = under.map(on_steps);
    let edges = [part.left, part.top, part.right, part.bottom].map(on_grid);
    let finite = edges
        .iter()
        .chain(part.radii.as_flattened())
        .chain(&under)
        .copied()
        .chain(layers.iter().flat_map(|l| [l.growth, l.dx, l.dy, l.sigma]))
        .all(f64::is_finite);
    if !finite {
        return Err(TooLarge);
    }
    let floors = edges.map(f64::floor);
    let [el, et, er, eb] = edges;
    let [fl, ft, fr, fb] = floors;
    let phases = [el - fl, et - ft, er - fr, eb - fb];
    // `as` saturates a box that far out, which no window shows.
    let anchors = floors.map(|floor| floor as i32);
    let [al, at, ar, ab] = anchors;
    let [cl, ct, cr, cb] = clip;
    let seen = [cl.floor(), ct.floor(), cr.ceil(), cb.ceil()].map(|edge| edge as i32);
    let nine = cut_lines(phases, part, layers).filter(|[l, t, r, b]| {
        al.saturating_add(*l) < ar.saturating_add(*r)
            && at.saturating_add(*t) < ab.saturating_add(*b)
    });
    if let Some(cuts) = nine {
        let key = key(0, phases, part, layers, None);
        if let Some(slices) = cached(key, || nine_slice(phases, part, layers, cuts)) {
            return Ok(slices.lay_out(anchors, seen, under));
        }
    }
    // Too small for strips, or its least nine-slice is too large: computed
    // whole, within the clip.
    let snapped = DeviceBox {
        left: el,
        top: et,
        right: er,
        bottom: eb,
        ..*part
    };
    let Some(region) = region(&snapped, layers, clip) else {
        return Ok(Vec::new());
    };
    if !region.iter().all(|edge| edge.is_finite()) {
        return Err(TooLarge);
    }
    // Within the clip, which lies on the window's device pixels.
    let key = key(1, edges, part, layers, Some(region.map(|edge| edge as i32)));
    cached(key, || {
        let field = Field::of(&snapped, layers, region)?;
        let mut budget = field.budget;
        let (xs, ys) = ((field.x0, field.x1), (field.y0, field.y1));
        Some(Slices::Whole(field.merged(xs, ys, (0, 0), &mut budget)?))
    })
    .map(|slices| slices.lay_out(anchors, seen, under))
    .ok_or(TooLarge)
}

/// A fill's `alpha` on steps of 1/255, the steps a colour is drawn in:
/// below 1 it stays a step below, which [`SAME_COVER`] counts on.
fn on_steps(alpha: f64) -> f64 {
    (alpha.clamp(0.0, 1.0) * 255.0).round() / 255.0
}

/// How many meshes the cache holds.
#[cfg(test)]
pub(super) fn cached_count() -> usize {
    MESHES.with(|meshes| meshes.borrow().entries.len())
}

/// How many meshes were computed on this thread.
#[cfg(test)]
pub(super) fn built() -> usize {
    BUILT.with(Cell::get)
}

/// Whether the shadows `layers` of a box with `part`'s corners can be
/// computed at every size of the box: the least box whose strips are one
/// pixel long, which a larger box lays out and a smaller one does not
/// outgrow, spans no more than [`WORK`] pixels and its tables take no more
/// than [`BOUND`] bytes ([`table_bytes`]), its numbers finite. Its patches
/// are counted as they are made.
pub(crate) fn fits(part: &DeviceBox, layers: &[MeshLayer]) -> bool {
    let Some(cuts) = cut_lines([0.0; 4], part, layers) else {
        return false;
    };
    let least = least_box([0.0; 4], part, cuts);
    match region(&least, layers, EVERYWHERE) {
        None => true,
        Some(region) => {
            region.iter().all(|edge| edge.is_finite())
                && pixels(region) <= WORK
                && table_bytes(&least, layers, region) <= BOUND as f64
        }
    }
}

/// The pixels of `[x0, y0, x1, y1]`.
fn pixels([x0, y0, x1, y1]: [f64; 4]) -> f64 {
    (x1 - x0).max(0.0) * (y1 - y0).max(0.0)
}

/// The bytes of the tables of the mesh of `layers` round `part` over
/// `region`, counted before anything is allocated: each row's spans of the
/// part; each layer's share of every column and row; and each round corner's
/// tables, a number per node
/// of its quadrature for each column and row its blur reaches and its
/// weight, or one per pixel with no blur. Infinite or not a number where a
/// number is not finite.
fn table_bytes(part: &DeviceBox, layers: &[MeshLayer], [x0, y0, x1, y1]: [f64; 4]) -> f64 {
    let number = size_of::<f64>() as f64;
    let (width, height) = ((x1 - x0).max(0.0), (y1 - y0).max(0.0));
    let tables: f64 = layers
        .iter()
        .map(|layer| {
            let sigma = layer.sigma;
            let reach = layer.reach();
            let shape = layer.shape(part);
            let corners: f64 = shape
                .radii
                .into_iter()
                .filter(|r| round(*r))
                .map(|radius| {
                    let [a, b] = shape.extent(radius);
                    let (w, h) = (
                        (a + 2.0 * reach + 2.0).min(width),
                        (b + 2.0 * reach + 2.0).min(height),
                    );
                    if sigma > 0.0 {
                        let nodes = if shape.continuous {
                            shape.curve(radius).node_count(sigma)
                        } else {
                            let pieces = (FRAC_PI_2 * a.max(b) / (PIECE * sigma))
                                .ceil()
                                .clamp(1.0, MAX_PIECES as f64);
                            pieces * GL8.len() as f64 * GL8_SIGNS.len() as f64
                        };
                        nodes * (w + h + 1.0) * number
                    } else {
                        w * h * number
                    }
                })
                .sum();
            (width + height) * number + corners
        })
        .sum();
    tables + height * size_of::<Spans>() as f64
}

/// The shadows of a part over a region of whole device pixels, columns
/// `x0..x1` and rows `y0..y1`, each pixel's colour computed where it is
/// asked for, from the layers' tables.
struct Field<'a> {
    part: &'a DeviceBox,
    layers: &'a [MeshLayer],
    coverages: Vec<Coverage>,
    /// Each row's spans of the part ([`DeviceBox::spans`]).
    spans: Vec<Spans>,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    /// The bytes the patches may take: half of what the tables leave of
    /// [`BOUND`].
    budget: f64,
}

impl<'a> Field<'a> {
    /// The shadows `layers` of `part` over `region`, as [`mesh`] states
    /// them; `None` where the region spans more than [`WORK`] pixels or
    /// its tables take more than [`BOUND`] bytes, before anything is
    /// computed.
    fn of(part: &'a DeviceBox, layers: &'a [MeshLayer], region: [f64; 4]) -> Option<Self> {
        let tables = table_bytes(part, layers, region);
        let fits = pixels(region) <= WORK && tables <= BOUND as f64;
        if !fits {
            return None;
        }
        let [x0, y0, x1, y1] = region.map(|edge| edge as i32);
        let coverages = layers
            .iter()
            .map(|layer| Coverage::new(&layer.shape(part), layer.sigma, (x0, x1), (y0, y1)))
            .collect();
        let spans = (y0..y1)
            .map(|y| {
                let (a, b) = (f64::from(y), f64::from(y) + 1.0);
                if a < part.bottom && b > part.top {
                    part.spans(a.max(part.top), b.min(part.bottom))
                } else {
                    CLEAR
                }
            })
            .collect();
        Some(Self {
            part,
            layers,
            coverages,
            spans,
            x0,
            y0,
            x1,
            y1,
            budget: (BOUND as f64 - tables) / 2.0,
        })
    }

    /// The premultiplied colour of the pixel `(x, y)` and the share of it
    /// the part covers; clear inside the part and outside the region.
    fn at(&self, x: i32, y: i32) -> Tone {
        let place = || {
            let column = usize::try_from(x.checked_sub(self.x0)?).ok()?;
            let row = usize::try_from(y.checked_sub(self.y0)?).ok()?;
            let spans = self.spans.get(row)?;
            (x < self.x1 && y < self.y1).then_some(((column, row), *spans))
        };
        let Some((at, ((outer_l, outer_r), (inner_l, inner_r)))) = place() else {
            return ([0.0; 4], 0.0);
        };
        let part = self.part;
        let (a, b) = (f64::from(y), f64::from(y) + 1.0);
        let (l, r) = (f64::from(x), f64::from(x) + 1.0);
        let row_inside = a >= part.top && b <= part.bottom;
        if row_inside && l >= inner_l && r <= inner_r {
            return ([0.0; 4], 0.0);
        }
        let colour = composite(self.layers, &self.coverages, at, (x, y));
        let cover = if l < outer_r && r > outer_l {
            part.share(x, y)
        } else {
            0.0
        };
        (colour, cover as f32)
    }

    /// The pixels `xs` by `ys` as quads with straight alpha, each moved by
    /// `-shift`: runs of a row within [`MERGE`], then the same runs down the
    /// rows. `None` once the quads made take more than `budget` bytes, which
    /// they take from it.
    fn merged(
        &self,
        (xa, xb): (i32, i32),
        (ya, yb): (i32, i32),
        (sx, sy): (i32, i32),
        budget: &mut f64,
    ) -> Option<Vec<Patch>> {
        let size = size_of::<Patch>() as f64;
        let mut done: Vec<Patch> = Vec::new();
        let mut open: Vec<Patch> = Vec::new();
        for y in ya..yb {
            if (done.len() as f64 + open.len() as f64) * size > *budget {
                return None;
            }
            let mut runs: Vec<Patch> = Vec::new();
            for x in xa..xb {
                let tone = self.at(x, y);
                let (color, cover) = tone;
                if color[3] <= 0.0 {
                    continue;
                }
                match runs.last_mut() {
                    Some(run) if run.x1 == x && close((run.color, run.cover), tone) => {
                        run.x1 = x.saturating_add(1);
                    }
                    _ => runs.push(Patch {
                        x0: x,
                        y0: y,
                        x1: x.saturating_add(1),
                        y1: y.saturating_add(1),
                        color,
                        cover,
                    }),
                }
            }
            // The runs of this row that continue a quad of the row above
            // lengthen it; the quads not continued are done.
            let mut next_open = Vec::with_capacity(runs.len());
            let mut above = open.into_iter().peekable();
            for run in runs {
                while let Some(quad) = above.next_if(|q| q.x0 < run.x0) {
                    done.push(quad);
                }
                let tone = (run.color, run.cover);
                let continues =
                    |q: &Patch| q.x0 == run.x0 && q.x1 == run.x1 && close((q.color, q.cover), tone);
                match above.next_if(continues) {
                    Some(mut quad) => {
                        quad.y1 = y.saturating_add(1);
                        next_open.push(quad);
                    }
                    None => next_open.push(run),
                }
            }
            done.extend(above);
            open = next_open;
        }
        done.extend(open);
        let spent = done.len() as f64 * size;
        if spent > *budget {
            return None;
        }
        *budget -= spent;
        Some(
            done.into_iter()
                .map(|patch| Patch {
                    x0: patch.x0.saturating_sub(sx),
                    y0: patch.y0.saturating_sub(sy),
                    x1: patch.x1.saturating_sub(sx),
                    y1: patch.y1.saturating_sub(sy),
                    color: straight(patch.color),
                    cover: patch.cover,
                })
                .collect(),
        )
    }
}

/// The whole device pixels every layer round `part` reaches within `clip`,
/// `[x0, y0, x1, y1]`; `None` with no layer or none within the clip. Not a
/// number where a number is not finite.
fn region(part: &DeviceBox, layers: &[MeshLayer], [cl, ct, cr, cb]: [f64; 4]) -> Option<[f64; 4]> {
    let mut bounds: Option<[f64; 4]> = None;
    for layer in layers {
        let reach = layer.reach();
        let s = layer.shape(part);
        let b = [
            s.left - reach,
            s.top - reach,
            s.right + reach,
            s.bottom + reach,
        ];
        if !b.iter().all(|edge| edge.is_finite()) {
            return Some([f64::NAN; 4]);
        }
        bounds = Some(match bounds {
            None => b,
            Some(o) => [
                o[0].min(b[0]),
                o[1].min(b[1]),
                o[2].max(b[2]),
                o[3].max(b[3]),
            ],
        });
    }
    let [l, t, r, b] = bounds?;
    let clipped = [
        l.max(cl.floor()).floor(),
        t.max(ct.floor()).floor(),
        r.min(cr.ceil()).ceil(),
        b.min(cb.ceil()).ceil(),
    ];
    (clipped[0] < clipped[2] && clipped[1] < clipped[3]).then_some(clipped)
}

/// The layers laid over each other at a pixel (`at` in the region's
/// columns and rows, `pixel` in device pixels), back to front: the colour
/// premultiplied by its alpha.
fn composite(
    layers: &[MeshLayer],
    coverages: &[Coverage],
    (column, row): (usize, usize),
    (x, y): (i32, i32),
) -> [f32; 4] {
    let mut out = [0.0f64; 4];
    for (layer, coverage) in layers.iter().zip(coverages) {
        let (Some(gx), Some(hy)) = (coverage.columns.get(column), coverage.rows.get(row)) else {
            continue;
        };
        let cut: f64 = coverage.corners.iter().filter_map(|c| c.at(x, y)).sum();
        let share = (gx * hy - cut).clamp(0.0, 1.0);
        let [red, green, blue, alpha] = layer.color.map(f64::from);
        let a = alpha * share;
        let [r0, g0, b0, a0] = out;
        out = [
            red * a + r0 * (1.0 - a),
            green * a + g0 * (1.0 - a),
            blue * a + b0 * (1.0 - a),
            a + a0 * (1.0 - a),
        ];
    }
    out.map(|c| c as f32)
}

/// A pixel's premultiplied colour and the share of it the part covers.
type Tone = ([f32; 4], f32);

/// Whether two pixels are taken as one: their colours within [`MERGE`] of
/// each other, and the part covers as much of each ([`SAME_COVER`]).
fn close((a, one): Tone, (b, other): Tone) -> bool {
    let within = |a: f32, b: f32, most: f64| (f64::from(a) - f64::from(b)).abs() <= most;
    within(one, other, SAME_COVER) && a.into_iter().zip(b).all(|(a, b)| within(a, b, MERGE))
}

/// A premultiplied colour with straight alpha.
fn straight([r, g, b, a]: [f32; 4]) -> [f32; 4] {
    if a > 0.0 {
        [
            (r / a).clamp(0.0, 1.0),
            (g / a).clamp(0.0, 1.0),
            (b / a).clamp(0.0, 1.0),
            a.min(1.0),
        ]
    } else {
        [0.0; 4]
    }
}

#[cfg(test)]
mod tests;
