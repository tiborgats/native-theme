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
//! blur covers each pixel by its area, in closed form.

use std::cell::RefCell;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};
use std::rc::Rc;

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

/// The longest stretch of a corner's arc one piece of the quadrature spans,
/// in standard deviations of the blur: the integrand changes over about one.
const PIECE: f64 = 0.5;

/// The most pieces one corner's arc is cut into.
const MAX_PIECES: usize = 512;

/// The meshes kept for drawing again, the latest last.
const CACHED: usize = 32;

/// The most one mesh may take, in bytes as [`mesh_bytes`] counts them: the
/// budget decided for iced's shadow painter, its cache's 8 MiB of cells
/// (the G1 review's fixes, item 1, after iced's I1 review, item 2). A mesh
/// past it is not built ([`TooLarge`]).
pub(crate) const BOUND: usize = 8 * 1024 * 1024;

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
/// top left, top right, bottom right, bottom left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DeviceBox {
    pub(crate) left: f64,
    pub(crate) top: f64,
    pub(crate) right: f64,
    pub(crate) bottom: f64,
    pub(crate) radii: [f64; 4],
}

impl DeviceBox {
    /// The left edge at the height `y`, inside the box.
    fn left_at(&self, y: f64) -> f64 {
        let [tl, _, _, bl] = self.radii;
        self.left + inset_at(tl, self.top + tl - y).max(inset_at(bl, y - (self.bottom - bl)))
    }

    /// The right edge at the height `y`, inside the box.
    fn right_at(&self, y: f64) -> f64 {
        let [_, tr, br, _] = self.radii;
        self.right - inset_at(tr, self.top + tr - y).max(inset_at(br, y - (self.bottom - br)))
    }

    /// Between the heights `a` and `b`: the outermost left and right edges,
    /// and the innermost. Each edge runs in from a corner, straight, and out
    /// to the other corner, so the outermost lies at `a`, at `b` or where a
    /// corner meets the straight part, the innermost at `a` or `b`.
    fn spans(&self, a: f64, b: f64) -> ((f64, f64), (f64, f64)) {
        let [tl, tr, br, bl] = self.radii;
        let heights = |top: f64, bottom: f64| {
            [
                a,
                b,
                (self.top + top).clamp(a, b),
                (self.bottom - bottom).clamp(a, b),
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
    /// overlap less what each round corner cuts from it ([`cut_area`]).
    fn share(&self, x: i32, y: i32) -> f64 {
        let (l, t) = (f64::from(x), f64::from(y));
        let (r, b) = (l + 1.0, t + 1.0);
        let across = (r.min(self.right) - l.max(self.left)).max(0.0);
        let down = (b.min(self.bottom) - t.max(self.top)).max(0.0);
        let cut: f64 = self
            .corners()
            .into_iter()
            .filter(|(radius, ..)| *radius > 0.0)
            .map(|(radius, cx, cy, sx, sy)| {
                cut_area(
                    radius,
                    ordered(sx * (l - cx), sx * (r - cx)),
                    ordered(sy * (t - cy), sy * (b - cy)),
                )
            })
            .sum();
        (across * down - cut).clamp(0.0, 1.0)
    }

    /// The four corners: each with its radius, its circle's centre and the
    /// directions out of the box, `(radius, cx, cy, sx, sy)`.
    fn corners(&self) -> [(f64, f64, f64, f64, f64); 4] {
        let [tl, tr, br, bl] = self.radii;
        [
            (tl, self.left + tl, self.top + tl, -1.0, -1.0),
            (tr, self.right - tr, self.top + tr, 1.0, -1.0),
            (br, self.right - br, self.bottom - br, 1.0, 1.0),
            (bl, self.left + bl, self.bottom - bl, -1.0, 1.0),
        ]
    }
}

/// How far a corner of `radius` lies inside the straight edge at `depth`
/// from its centre towards the corner; 0 outside the corner.
fn inset_at(radius: f64, depth: f64) -> f64 {
    if radius <= 0.0 || depth <= 0.0 {
        return 0.0;
    }
    let depth = depth.min(radius);
    radius - (radius * radius - depth * depth).max(0.0).sqrt()
}

/// One layer: its shape (the part grown by the spread and moved by the
/// offset), the standard deviation of its blur and its colour (sRGB, straight
/// alpha), all in device pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MeshLayer {
    pub(crate) shape: DeviceBox,
    pub(crate) sigma: f64,
    pub(crate) color: [f32; 4],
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
    /// Blurred: per quadrature node, its weight, its share of each column
    /// and of each row of the corner's rectangle.
    Nodes(Vec<(f64, Vec<f64>, Vec<f64>)>),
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
    fn new(layer: &MeshLayer, (x0, x1): (i32, i32), (y0, y1): (i32, i32)) -> Self {
        let s = layer.shape;
        let sigma = layer.sigma;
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
            .filter(|(r, ..)| *r > 0.0)
            .map(|(r, cx, cy, sx, sy)| {
                // The corner's square, from the circle's centre out by r,
                // and the pixels its blur reaches.
                let (sq_x0, sq_x1) = ordered(cx, cx + sx * r);
                let (sq_y0, sq_y1) = ordered(cy, cy + sy * r);
                let cx0 = ((sq_x0 - reach).floor() as i32).max(x0);
                let cx1 = ((sq_x1 + reach).ceil() as i32).min(x1).max(cx0);
                let cy0 = ((sq_y0 - reach).floor() as i32).max(y0);
                let cy1 = ((sq_y1 + reach).ceil() as i32).min(y1).max(cy0);
                let width = cx1.abs_diff(cx0) as usize;
                let kind = if sigma > 0.0 {
                    CutKind::Nodes(nodes(r, (cx, cy), (sx, sy), sigma, (cx0, cx1), (cy0, cy1)))
                } else {
                    let local =
                        |p: f64, c: f64, dir: f64| ordered(dir * (p - c), dir * (p + 1.0 - c));
                    CutKind::Areas(
                        (cy0..cy1)
                            .flat_map(|y| {
                                (cx0..cx1).map(move |x| {
                                    cut_area(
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

/// The quadrature of one blurred corner's cut: along the arc `u = r sin θ`,
/// `θ` in `0..π/2`, the cut runs out from the circle at `v = r cos θ` to
/// `r`; each node's weight is the rule's times `r cos θ`, with the node's
/// share of each column (the Gaussian's mass over the column at `u`) and of
/// each row (the mean share of the cut's span `v`). The corner's circle has
/// its centre at `centre`, `out` the directions out of the box.
fn nodes(
    r: f64,
    (cx, cy): (f64, f64),
    (sx, sy): (f64, f64),
    sigma: f64,
    (x0, x1): (i32, i32),
    (y0, y1): (i32, i32),
) -> Vec<(f64, Vec<f64>, Vec<f64>)> {
    let arc = FRAC_PI_2 * r;
    let pieces = ((arc / (PIECE * sigma)).ceil().max(1.0) as usize).min(MAX_PIECES);
    let step = FRAC_PI_2 / pieces as f64;
    let mut out = Vec::new();
    for piece in 0..pieces {
        let mid = (piece as f64 + 0.5) * step;
        for &(x, w) in &GL8 {
            for sign in GL8_SIGNS {
                let theta = mid + sign * x * step / 2.0;
                let weight = w * step / 2.0 * r * theta.cos();
                let column_at = cx + sx * r * theta.sin();
                let (lo, hi) = ordered(cy + sy * r * theta.cos(), cy + sy * r);
                let cols = (x0..x1)
                    .map(|x| {
                        let p = f64::from(x);
                        phi_cdf((p + 1.0 - column_at) / sigma) - phi_cdf((p - column_at) / sigma)
                    })
                    .collect();
                let rows = (y0..y1)
                    .map(|y| span_share(lo, hi, f64::from(y), sigma))
                    .collect();
                out.push((weight, cols, rows));
            }
        }
    }
    out
}

/// The key a mesh is cached under: every number it is made from, as bits.
#[derive(Clone, PartialEq, Eq)]
struct Key(Vec<u64>);

impl Key {
    fn of(part: &DeviceBox, layers: &[MeshLayer], under: Option<f64>, region: [i32; 4]) -> Self {
        let push_box = |b: &DeviceBox, bits: &mut Vec<u64>| {
            bits.extend([b.left, b.top, b.right, b.bottom].map(f64::to_bits));
            bits.extend(b.radii.map(f64::to_bits));
        };
        let mut bits = Vec::new();
        push_box(part, &mut bits);
        for layer in layers {
            push_box(&layer.shape, &mut bits);
            bits.push(layer.sigma.to_bits());
            bits.extend(layer.color.map(|c| u64::from(c.to_bits())));
        }
        bits.push(u64::from(under.is_some()));
        bits.extend(under.map(f64::to_bits));
        bits.extend(region.map(|edge| u64::from(edge.cast_unsigned())));
        Self(bits)
    }
}

thread_local! {
    static MESHES: RefCell<Vec<(Key, Rc<[Patch]>)>> = const { RefCell::new(Vec::new()) };
}

/// The mesh of `layers` (the back one first) outside `part`, within `clip`
/// (left, top, right, bottom: the device pixels that can be seen), cached:
/// the last [`CACHED`] are kept. A pixel wholly inside the part gets
/// nothing. One its edge crosses, which the box covers by a share `c`, gets
/// the layers' colour times `1 − c` with no fill over the part's edge, and
/// times `(1 − c) / (1 − c·f)` under a fill of alpha `under` `f` below 1:
/// once the fill's own anti-aliasing lays it over the pixel, the pixel
/// holds the fill by `c` and the shadow by `1 − c`, as the shadow is cut
/// out of the box (iced's painter, `shadow.rs` `Grid::of`, as the G1
/// review's fixes, item 3, decided); under an opaque fill the whole colour,
/// which the fill covers.
///
/// # Errors
///
/// [`TooLarge`] where the mesh would take more than [`BOUND`] bytes
/// ([`mesh_bytes`]), or a number it is made from is not finite; nothing is
/// built or cached then.
pub(crate) fn mesh(
    part: &DeviceBox,
    layers: &[MeshLayer],
    under: Option<f64>,
    clip: [f64; 4],
) -> Result<Rc<[Patch]>, TooLarge> {
    let Some([x0, y0, x1, y1]) = region(layers, clip) else {
        return Ok(Rc::from(Vec::new()));
    };
    let finite = [x0, y0, x1, y1]
        .into_iter()
        .chain(under)
        .all(f64::is_finite);
    let bytes = mesh_bytes(layers, [x0, y0, x1, y1]);
    // Not a number where a number is not finite, which fits no bound.
    if !finite || bytes.is_nan() || bytes > BOUND as f64 {
        return Err(TooLarge);
    }
    // Within the clip, which lies on the window's device pixels.
    let region = [x0, y0, x1, y1].map(|edge| edge as i32);
    let key = Key::of(part, layers, under, region);
    let cached = MESHES.with(|meshes| {
        let mut meshes = meshes.borrow_mut();
        let at = meshes.iter().position(|(k, _)| *k == key)?;
        let entry = meshes.remove(at);
        let patches = entry.1.clone();
        meshes.push(entry);
        Some(patches)
    });
    if let Some(patches) = cached {
        return Ok(patches);
    }
    let patches: Rc<[Patch]> = build(part, layers, under, region).into();
    MESHES.with(|meshes| {
        let mut meshes = meshes.borrow_mut();
        if meshes.len() >= CACHED {
            meshes.remove(0);
        }
        meshes.push((key, patches.clone()));
    });
    Ok(patches)
}

/// How many meshes the cache holds.
#[cfg(test)]
pub(super) fn cached() -> usize {
    MESHES.with(|meshes| meshes.borrow().len())
}

/// Whether the mesh of `layers` over every pixel they reach takes no more
/// than [`BOUND`] bytes, its numbers finite ([`mesh_bytes`]).
pub(crate) fn fits(layers: &[MeshLayer]) -> bool {
    let everywhere = [
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::INFINITY,
    ];
    match region(layers, everywhere) {
        None => true,
        Some(region) => {
            let bytes = mesh_bytes(layers, region);
            region.iter().all(|edge| edge.is_finite()) && bytes <= BOUND as f64
        }
    }
}

/// The bytes of the mesh of `layers` over `region`, counted before anything
/// is allocated: the region's pixels as iced's painter counts its canvas, a
/// byte cell of each colour channel per pixel; each layer's share of every
/// column and row; and each round corner's tables, a number per node of its
/// quadrature for each column and row its blur reaches and its weight, or
/// one per pixel with no blur. The patches [`build`] keeps are not counted:
/// at most one per pixel, merged where their colours meet. Infinite or not a
/// number where a number is not finite.
fn mesh_bytes(layers: &[MeshLayer], [x0, y0, x1, y1]: [f64; 4]) -> f64 {
    let number = size_of::<f64>() as f64;
    let (width, height) = ((x1 - x0).max(0.0), (y1 - y0).max(0.0));
    let cells = width * height * size_of::<[u8; 4]>() as f64;
    let tables: f64 = layers
        .iter()
        .map(|layer| {
            let sigma = layer.sigma;
            let reach = REACH * sigma + 1.0;
            let corners: f64 = layer
                .shape
                .radii
                .iter()
                .filter(|r| **r > 0.0)
                .map(|&r| {
                    let (w, h) = (
                        (r + 2.0 * reach + 2.0).min(width),
                        (r + 2.0 * reach + 2.0).min(height),
                    );
                    if sigma > 0.0 {
                        let pieces = (FRAC_PI_2 * r / (PIECE * sigma))
                            .ceil()
                            .clamp(1.0, MAX_PIECES as f64);
                        let nodes = pieces * GL8.len() as f64 * GL8_SIGNS.len() as f64;
                        nodes * (w + h + 1.0) * number
                    } else {
                        w * h * number
                    }
                })
                .sum();
            (width + height) * number + corners
        })
        .sum();
    cells + tables
}

/// [`mesh`], computed over `region`.
fn build(
    part: &DeviceBox,
    layers: &[MeshLayer],
    under: Option<f64>,
    [x0, y0, x1, y1]: [i32; 4],
) -> Vec<Patch> {
    let coverages: Vec<Coverage> = layers
        .iter()
        .map(|layer| Coverage::new(layer, (x0, x1), (y0, y1)))
        .collect();
    let mut done: Vec<Patch> = Vec::new();
    let mut open: Vec<Patch> = Vec::new();
    for (row, y) in (y0..y1).enumerate() {
        let (a, b) = (f64::from(y), f64::from(y) + 1.0);
        let crossed = a < part.bottom && b > part.top;
        let ((outer_l, outer_r), (inner_l, inner_r)) = if crossed {
            part.spans(a.max(part.top), b.min(part.bottom))
        } else {
            (
                (f64::INFINITY, f64::NEG_INFINITY),
                (f64::INFINITY, f64::NEG_INFINITY),
            )
        };
        let row_inside = a >= part.top && b <= part.bottom;
        let mut runs: Vec<Patch> = Vec::new();
        for (column, x) in (x0..x1).enumerate() {
            let (l, r) = (f64::from(x), f64::from(x) + 1.0);
            let touches = l < outer_r && r > outer_l;
            let inside = row_inside && l >= inner_l && r <= inner_r;
            if inside {
                continue;
            }
            let mut colour = composite(layers, &coverages, (column, row), (x, y));
            let kept = match under {
                _ if !touches => None,
                None => Some(1.0 - part.share(x, y)),
                Some(f) if f < 1.0 => {
                    let c = part.share(x, y);
                    Some((1.0 - c) / (1.0 - c * f))
                }
                Some(_) => None,
            };
            if let Some(kept) = kept {
                colour = colour.map(|channel| channel * kept as f32);
            }
            if colour[3] <= 0.0 {
                continue;
            }
            match runs.last_mut() {
                Some(run) if run.x1 == x && close(&run.color, &colour) => {
                    run.x1 = x.saturating_add(1);
                }
                _ => runs.push(Patch {
                    x0: x,
                    y0: y,
                    x1: x.saturating_add(1),
                    y1: y.saturating_add(1),
                    color: colour,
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
            match above.next_if(|q| q.x0 == run.x0 && q.x1 == run.x1 && close(&q.color, &run.color))
            {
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
    done.into_iter().map(unpremultiplied).collect()
}

/// The whole device pixels every layer reaches within `clip`, `[x0, y0,
/// x1, y1]`; `None` with no layer or none within the clip. Not a number
/// where a number is not finite.
fn region(layers: &[MeshLayer], [cl, ct, cr, cb]: [f64; 4]) -> Option<[f64; 4]> {
    let mut bounds: Option<[f64; 4]> = None;
    for layer in layers {
        let reach = REACH * layer.sigma + 1.0;
        let s = layer.shape;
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

/// Whether two premultiplied colours lie within [`MERGE`] of each other.
fn close(a: &[f32; 4], b: &[f32; 4]) -> bool {
    a.iter()
        .zip(b)
        .all(|(a, b)| (f64::from(*a) - f64::from(*b)).abs() <= MERGE)
}

/// A patch's premultiplied colour as straight alpha.
fn unpremultiplied(mut patch: Patch) -> Patch {
    let [r, g, b, a] = patch.color;
    patch.color = if a > 0.0 {
        [
            (r / a).clamp(0.0, 1.0),
            (g / a).clamp(0.0, 1.0),
            (b / a).clamp(0.0, 1.0),
            a.min(1.0),
        ]
    } else {
        [0.0; 4]
    };
    patch
}
