//! The shadow formula the connectors' tests compare their drawn shadows
//! with (`docs/archive/todo_v0.8.3_kde-spec.md`, "Shadows"): a `ShadowLayer` of the
//! model is CSS's box shadow, given here in plain numbers.
//!
//! The sources are CSS Backgrounds and Borders Module Level 3 (W3C Candidate
//! Recommendation Draft, 11 March 2024): §6.1.1 for the shadow's shape (the
//! part's box grown by the spread, its corner radii grown by the spread, a
//! growth larger than a radius first multiplied by `1 + (r - 1)³` where `r`
//! is the radius over the growth, a shrunk radius floored at zero; an outer
//! shadow cut out of the part's box, an inner one clipped to it), §6.1.2 for
//! the blur (a Gaussian whose standard deviation is half the blur), and §4.5
//! for radii that do not fit their box (all of them multiplied by
//! `min(side / sum of its two radii)`).
//!
//! A pixel `(px, py)` is the square from `(px, py)` to `(px + 1, py + 1)`,
//! in the units of the box, and its value is the shadow's mean over that
//! square: what an exact anti-aliased drawing gives it. The layers are
//! listed from the front to the back, as the model lists them, and laid
//! over the background from the back to the front, each colour's channels
//! (sRGB, straight alpha) mixed by its alpha times the layer's coverage, as
//! CSS composites. A pixel the part's edge crosses has no value here: there
//! the cut-out takes a share of the pixel that this formula does not
//! compute ([`Place::Edge`]).
//!
//! The integral along the rows is exact (the Gaussian's integrals through
//! `erfc`), cut off where the Gaussian's share is below 1.3e-12; the rows of
//! a rounded corner are summed by Gauss–Legendre quadrature, in pieces of
//! half a standard deviation held between 1/16 and 1/2 of a pixel. Against
//! the midpoint rule's reference, as measured: about 5e-8 at a blur of 0.3
//! and more and at no blur, under about 1.5e-6 from a blur of 0.04 to 0.3,
//! far below one step of 255. Below a blur of about 0.04 (a standard
//! deviation of 0.02) the pieces no longer resolve the Gaussian: 5.9e-4 at a
//! blur of 0.002.
//!
//! ```
//! use native_theme_test_fixtures::shadow::{Layer, Place, RoundedBox, Shadow};
//!
//! let part = RoundedBox { x: 10.0, y: 10.0, width: 40.0, height: 20.0, radii: [5.0; 4] };
//! let layer = Layer {
//!     offset_x: 0.0,
//!     offset_y: 2.0,
//!     blur: 10.0,
//!     spread: -2.0,
//!     color: [0.0, 0.0, 0.0, 0.12],
//!     inset: false,
//! };
//! let shadow = Shadow::new(part, &[layer]).map_err(|e| e.to_string())?;
//! assert_eq!(shadow.place(30, 33), Place::Outside);
//! let below = shadow.over([1.0; 3], 30, 33).ok_or("an outside pixel")?;
//! assert!(below[0] < 1.0 && below[0] > 0.9);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::fmt;

/// How far from a pixel, in standard deviations of the blur, the formula
/// still looks: the Gaussian's share beyond is below 1.3e-12.
const REACH: f64 = 7.0;

/// A box with rounded corners, in the pixels' units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundedBox {
    /// The left edge.
    pub x: f64,
    /// The top edge.
    pub y: f64,
    /// The width.
    pub width: f64,
    /// The height.
    pub height: f64,
    /// The corners' radii: top left, top right, bottom right, bottom left.
    pub radii: [f64; 4],
}

/// One shadow of a part, as the model's `ShadowLayer` states it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    /// The horizontal offset.
    pub offset_x: f64,
    /// The vertical offset.
    pub offset_y: f64,
    /// The blur: twice the Gaussian's standard deviation.
    pub blur: f64,
    /// The spread.
    pub spread: f64,
    /// The colour: red, green, blue (sRGB) and alpha (straight), each from
    /// 0 to 1.
    pub color: [f64; 4],
    /// Whether the shadow lies inside the part.
    pub inset: bool,
}

/// Where a pixel lies against the part's box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Wholly outside the box (it may touch its edge).
    Outside,
    /// The box's edge crosses it.
    Edge,
    /// Wholly inside the box.
    Inside,
}

/// Why [`Shadow::new`] refuses its numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShadowError {
    /// A number is not finite: the field's name.
    NotFinite(&'static str),
    /// A size, a radius or the blur is negative: the field's name.
    Negative(&'static str),
    /// A colour channel lies outside 0 to 1: the field's name.
    OutOfRange(&'static str),
}

impl fmt::Display for ShadowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFinite(field) => write!(f, "{field} is not finite"),
            Self::Negative(field) => write!(f, "{field} is negative"),
            Self::OutOfRange(field) => write!(f, "{field} lies outside 0 to 1"),
        }
    }
}

impl std::error::Error for ShadowError {}

/// A part's box and its shadows, checked: the formula for each pixel.
#[derive(Clone, Debug, PartialEq)]
pub struct Shadow {
    part: Shape,
    layers: Vec<Cast>,
}

/// A box with rounded corners by its edges, its radii fitting it; empty
/// where `right <= left` or `bottom <= top`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    /// Top left, top right, bottom right, bottom left.
    radii: [f64; 4],
}

/// A layer's shape, blur and colour.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cast {
    shape: Shape,
    sigma: f64,
    color: [f64; 4],
    inset: bool,
}

impl Shadow {
    /// The shadows `layers` (front to back) of the box `part`.
    ///
    /// # Errors
    ///
    /// A number that is not finite, a negative size, radius or blur, or a
    /// colour channel outside 0 to 1, by its field.
    pub fn new(part: RoundedBox, layers: &[Layer]) -> Result<Self, ShadowError> {
        finite("x", part.x)?;
        finite("y", part.y)?;
        not_negative("width", part.width)?;
        not_negative("height", part.height)?;
        for radius in part.radii {
            not_negative("radii", radius)?;
        }
        let part = Shape {
            left: part.x,
            top: part.y,
            right: part.x + part.width,
            bottom: part.y + part.height,
            radii: part.radii,
        }
        .fitted()
        .checked("x + width, y + height or radii")?;
        let layers = layers
            .iter()
            .map(|layer| {
                finite("offset_x", layer.offset_x)?;
                finite("offset_y", layer.offset_y)?;
                not_negative("blur", layer.blur)?;
                finite("spread", layer.spread)?;
                for channel in layer.color {
                    finite("color", channel)?;
                    if !(0.0..=1.0).contains(&channel) {
                        return Err(ShadowError::OutOfRange("color"));
                    }
                }
                // An outer shadow grows the box by the spread, an inner one
                // shrinks it by the spread.
                let growth = if layer.inset {
                    -layer.spread
                } else {
                    layer.spread
                };
                Ok(Cast {
                    shape: part
                        .grown(growth)
                        .moved(layer.offset_x, layer.offset_y)
                        .checked("spread or offsets")?,
                    sigma: layer.blur / 2.0,
                    color: layer.color,
                    inset: layer.inset,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { part, layers })
    }

    /// Where the pixel `(px, py)` lies against the part's box.
    #[must_use]
    pub fn place(&self, px: i32, py: i32) -> Place {
        self.part.place(f64::from(px), f64::from(py))
    }

    /// Each layer's alpha at the pixel `(px, py)`, front to back: its
    /// colour's alpha times its coverage there. An outer layer is cut out of
    /// the part's box, an inner one clipped to it; `None` on the box's edge.
    #[must_use]
    pub fn alphas(&self, px: i32, py: i32) -> Option<Vec<f64>> {
        let place = self.place(px, py);
        if place == Place::Edge {
            return None;
        }
        let (x, y) = (f64::from(px) + 0.5, f64::from(py) + 0.5);
        Some(
            self.layers
                .iter()
                .map(|cast| {
                    let coverage = match (cast.inset, place) {
                        (false, Place::Outside) => cast.shape.coverage(cast.sigma, x, y),
                        (true, Place::Inside) => 1.0 - cast.shape.coverage(cast.sigma, x, y),
                        _ => 0.0,
                    };
                    cast.color[3] * coverage
                })
                .collect(),
        )
    }

    /// The pixel `(px, py)`: the layers over `background` (sRGB, opaque,
    /// each channel from 0 to 1), from the back to the front; the part
    /// itself is not drawn. `None` on the box's edge.
    #[must_use]
    pub fn over(&self, background: [f64; 3], px: i32, py: i32) -> Option<[f64; 3]> {
        let alphas = self.alphas(px, py)?;
        let mut out = background;
        for (cast, alpha) in self.layers.iter().zip(alphas).rev() {
            for (channel, colour) in out.iter_mut().zip(cast.color) {
                *channel = *channel * (1.0 - alpha) + colour * alpha;
            }
        }
        Some(out)
    }
}

/// `value`, where finite.
fn finite(field: &'static str, value: f64) -> Result<f64, ShadowError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(ShadowError::NotFinite(field))
    }
}

/// `value`, where finite and not negative.
fn not_negative(field: &'static str, value: f64) -> Result<f64, ShadowError> {
    if finite(field, value)? < 0.0 {
        Err(ShadowError::Negative(field))
    } else {
        Ok(value)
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
    /// The width.
    fn width(&self) -> f64 {
        self.right - self.left
    }

    /// The height.
    fn height(&self) -> f64 {
        self.bottom - self.top
    }

    /// Whether the shape holds no area.
    fn is_empty(&self) -> bool {
        self.width() <= 0.0 || self.height() <= 0.0
    }

    /// The shape, where its edges, its width, its height and its radii's
    /// squares are finite: the numbers the formula computes with.
    fn checked(self, field: &'static str) -> Result<Self, ShadowError> {
        let numbers = [
            self.left,
            self.top,
            self.right,
            self.bottom,
            self.width(),
            self.height(),
        ];
        let squares = self.radii.map(|radius| radius * radius);
        if numbers
            .iter()
            .chain(&squares)
            .all(|value| value.is_finite())
        {
            Ok(self)
        } else {
            Err(ShadowError::NotFinite(field))
        }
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

    /// The shape grown by `growth` on every side (shrunk where negative),
    /// with its radii so grown.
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
        let within_bounds = common == square;
        if within_bounds && corners.iter().all(|corner| !corner.cuts_into(&square)) {
            Place::Inside
        } else {
            Place::Edge
        }
    }

    /// The shape blurred by a Gaussian of standard deviation `sigma`, its mean
    /// over the pixel centred on `(x, y)`.
    fn coverage(&self, sigma: f64, x: f64, y: f64) -> f64 {
        if self.is_empty() {
            return 0.0;
        }
        let whole = pixel_share(sigma, x, self.left, self.right)
            * pixel_share(sigma, y, self.top, self.bottom);
        let cut: f64 = self
            .corners()
            .iter()
            .map(|corner| corner.cut_share(sigma, x, y))
            .sum();
        (whole - cut).clamp(0.0, 1.0)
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
    /// The bounds of `shape`.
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
}

impl Corner {
    /// The corner of `radius` centred on `(cx, cy)`.
    fn new(radius: f64, cx: f64, cy: f64, side_x: f64, side_y: f64) -> Self {
        Self {
            radius,
            cx,
            cy,
            side_x,
            side_y,
        }
    }

    /// The square between the arc's centre and the shape's corner.
    fn square(&self) -> Rect {
        let (x0, x1) = ordered(self.cx, self.cx + self.side_x * self.radius);
        let (y0, y1) = ordered(self.cy, self.cy + self.side_y * self.radius);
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
        let far_x = farther(self.cx, common.left, common.right);
        let far_y = farther(self.cy, common.top, common.bottom);
        (far_x - self.cx).hypot(far_y - self.cy) > self.radius
    }

    /// The share of the blurred pixel centred on `(x, y)` that the arc cuts
    /// off: over the rows of the corner's square, the Gaussian's share of
    /// the strip between the box's side and the arc, summed by Gauss–Legendre
    /// quadrature. A row lies at the depth `q = w²` from the box's edge, so
    /// that the strip's width `r − w·√(2r − w²)` is smooth in `w`.
    fn cut_share(&self, sigma: f64, x: f64, y: f64) -> f64 {
        let r = self.radius;
        if r <= 0.0 {
            return 0.0;
        }
        let reach = 0.5 + REACH * sigma;
        let square = self.square();
        if x + reach <= square.left || x - reach >= square.right {
            return 0.0;
        }
        // The box's edges at the corner: a row's depth is its distance from
        // the horizontal one, inwards.
        let edge_y = self.cy + self.side_y * r;
        let edge_x = self.cx + self.side_x * r;
        let depth = |row: f64| (row - edge_y) * -self.side_y;
        let (near, far) = ordered(depth(y - reach), depth(y + reach));
        let (from, to) = (near.max(0.0), far.min(r));
        if from >= to {
            return 0.0;
        }
        // Where the integrand bends: the pixel's own edges, as rows and as
        // the depths where the arc crosses its columns.
        let mut breaks = vec![from, to, depth(y - 0.5), depth(y + 0.5)];
        for column in [x - 0.5, x + 0.5] {
            let inset = (column - edge_x) * -self.side_x;
            if inset > 0.0 && inset < r {
                breaks.push(r - (r * r - (r - inset) * (r - inset)).sqrt());
            }
        }
        breaks.retain(|q| *q >= from && *q <= to);
        breaks.sort_by(f64::total_cmp);
        breaks.dedup();
        let step = (sigma / 2.0).clamp(1.0 / 16.0, 0.5);
        let row_share = |w: f64| {
            let q = w * w;
            // dq = 2w dw.
            let jacobian = 2.0 * w;
            let row = edge_y - self.side_y * q;
            let width = r - w * (2.0 * r - q).max(0.0).sqrt();
            let (x0, x1) = ordered(edge_x, edge_x - self.side_x * width);
            jacobian * vertical_density(sigma, y - row) * pixel_share(sigma, x, x0, x1)
        };
        breaks
            .windows(2)
            .map(|pair| match pair {
                [a, b] => gauss_legendre(a.sqrt(), b.sqrt(), pieces(b - a, step), &row_share),
                _ => 0.0,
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
    // At least one piece; a span is at most the blur's reach and `step` at
    // least 1/16, so the count fits a `u32`.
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

/// The mean over the pixel centred on `c` (from `c − ½` to `c + ½`) of the
/// Gaussian's share of the span from `a` to `b`; without a blur, the length
/// of the span inside the pixel. The span is first cut to the blur's reach
/// of the pixel, which changes the share by less than 1.3e-12 and keeps the
/// differences of the ramps small where the span is far larger than the
/// pixel.
fn pixel_share(sigma: f64, c: f64, a: f64, b: f64) -> f64 {
    let reach = 0.5 + REACH * sigma;
    let (a, b) = (a.max(c - reach), b.min(c + reach));
    if b <= a {
        return 0.0;
    }
    let (high, low) = (c + 0.5, c - 0.5);
    (ramp(sigma, high - a) - ramp(sigma, high - b)) - (ramp(sigma, low - a) - ramp(sigma, low - b))
}

/// The density of the pixel's mean Gaussian at `d` from its centre: the
/// Gaussian's share of the pixel's width around `d`; without a blur, 1 inside
/// the pixel and 0 outside.
fn vertical_density(sigma: f64, d: f64) -> f64 {
    if sigma <= 0.0 {
        return if d.abs() < 0.5 { 1.0 } else { 0.0 };
    }
    normal_cdf((d + 0.5) / sigma) - normal_cdf((d - 0.5) / sigma)
}

/// `∫ f` from `a` to `b` by the five-point Gauss–Legendre rule on `n` equal
/// pieces. The nodes and weights are the rule's closed forms:
/// `±⅓·√(5 ∓ 2√(10/7))` with `(322 ± 13√70) / 900`, and 0 with `128 / 225`.
fn gauss_legendre(a: f64, b: f64, n: u32, f: &impl Fn(f64) -> f64) -> f64 {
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
        .map(|k| {
            let mid = a + (f64::from(k) + 0.5) * width;
            rule.iter()
                .map(|(node, weight)| weight * f(mid + node * width / 2.0))
                .sum::<f64>()
                * width
                / 2.0
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// A shape from its box.
    fn shape(x: f64, y: f64, width: f64, height: f64, radii: [f64; 4]) -> Shape {
        Shape {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
            radii,
        }
        .fitted()
    }

    /// The row of `shape` at `v`: from where to where it covers.
    fn row_span(shape: &Shape, v: f64) -> (f64, f64) {
        let inset = |radius: f64, cy: f64| {
            let d = (v - cy).abs();
            if radius <= 0.0 || d > radius {
                0.0
            } else {
                radius - (radius * radius - d * d).sqrt()
            }
        };
        let [tl, tr, br, bl] = shape.radii;
        let left = if v < shape.top + tl {
            inset(tl, shape.top + tl)
        } else if v > shape.bottom - bl {
            inset(bl, shape.bottom - bl)
        } else {
            0.0
        };
        let right = if v < shape.top + tr {
            inset(tr, shape.top + tr)
        } else if v > shape.bottom - br {
            inset(br, shape.bottom - br)
        } else {
            0.0
        };
        (shape.left + left, shape.right - right)
    }

    /// The pixel's value by the plain midpoint rule over the shape's rows
    /// within the blur's reach of the pixel, in `steps` rows: the reference
    /// the quadrature is held to.
    fn reference(shape: &Shape, sigma: f64, x: f64, y: f64, steps: u32) -> f64 {
        let reach = 0.5 + REACH * sigma;
        let (top, bottom) = (shape.top.max(y - reach), shape.bottom.min(y + reach));
        if top >= bottom {
            return 0.0;
        }
        let row = (bottom - top) / f64::from(steps);
        (0..steps)
            .map(|k| {
                let v = top + (f64::from(k) + 0.5) * row;
                let (x0, x1) = row_span(shape, v);
                vertical_density(sigma, y - v) * pixel_share(sigma, x, x0, x1) * row
            })
            .sum()
    }

    /// The area of `shape`: its box less each corner's `r²(1 − π/4)`.
    fn area(shape: &Shape) -> f64 {
        shape.width() * shape.height()
            - shape
                .radii
                .iter()
                .map(|r| r * r * (1.0 - PI / 4.0))
                .sum::<f64>()
    }

    #[test]
    fn the_rule_integrates_degree_nine_exactly() {
        let integral = gauss_legendre(-1.0, 1.0, 1, &|t: f64| t.powi(8) + t.powi(9));
        assert!((integral - 2.0 / 9.0).abs() < 1e-14, "{integral}");
        let integral = gauss_legendre(0.0, 3.0, 7, &f64::exp);
        assert!(
            (integral - (3.0_f64.exp() - 1.0)).abs() < 1e-12,
            "{integral}"
        );
    }

    #[test]
    fn a_pixel_s_share_is_the_mean_of_the_blurred_span() {
        for sigma in [0.05, 0.5, 3.0] {
            for (c, a, b) in [(0.5, 0.0, 4.0), (-1.2, 0.3, 2.0), (3.0, 2.7, 3.1)] {
                let steps = 20_000;
                let mean: f64 = (0..steps)
                    .map(|k| {
                        let t = c - 0.5 + (f64::from(k) + 0.5) / f64::from(steps);
                        normal_cdf((b - t) / sigma) - normal_cdf((a - t) / sigma)
                    })
                    .sum::<f64>()
                    / f64::from(steps);
                let share = pixel_share(sigma, c, a, b);
                assert!(
                    (share - mean).abs() < 1e-8,
                    "{sigma} {c} {a} {b}: {share} {mean}"
                );
            }
        }
    }

    #[test]
    fn without_a_blur_a_pixel_s_share_is_the_span_inside_it() {
        assert_eq!(pixel_share(0.0, 0.5, 0.0, 4.0), 1.0);
        assert_eq!(pixel_share(0.0, 0.5, 0.25, 4.0), 0.75);
        assert_eq!(pixel_share(0.0, 0.5, 0.25, 0.5), 0.25);
        assert_eq!(pixel_share(0.0, -0.5, 0.0, 4.0), 0.0);
    }

    #[test]
    fn a_square_box_is_the_product_of_its_rows_and_columns() {
        let square = shape(0.5, 0.0, 10.0, 10.0, [0.0; 4]);
        assert_eq!(square.coverage(0.0, 0.5, 0.5), 0.5);
        assert_eq!(square.coverage(0.0, 5.5, 5.5), 1.0);
        assert_eq!(square.coverage(0.0, 5.5, -0.5), 0.0);
        let sigma = 2.0;
        let expected = pixel_share(sigma, 3.5, 0.5, 10.5) * pixel_share(sigma, -1.5, 0.0, 10.0);
        assert_eq!(square.coverage(sigma, 3.5, -1.5), expected);
    }

    /// The pixels round each corner of two shapes, against the plain midpoint
    /// rule: within 1e-6.
    #[test]
    fn the_corners_agree_with_the_reference() {
        let shapes = [
            shape(3.3, 2.6, 30.0, 20.0, [5.0, 8.0, 2.5, 10.0]),
            shape(0.0, 0.0, 12.0, 12.0, [6.0; 4]),
        ];
        for shape in &shapes {
            for sigma in [0.0, 0.2, 1.0, 5.0] {
                let mut worst: f64 = 0.0;
                for (cx, cy) in [
                    (shape.left, shape.top),
                    (shape.right, shape.top),
                    (shape.right, shape.bottom),
                    (shape.left, shape.bottom),
                ] {
                    for dy in -3..=3 {
                        for dx in -3..=3 {
                            let x = (cx + f64::from(dx) * 1.7).floor() + 0.5;
                            let y = (cy + f64::from(dy) * 1.7).floor() + 0.5;
                            let got = shape.coverage(sigma, x, y);
                            let want = reference(shape, sigma, x, y, 20_000);
                            worst = worst.max((got - want).abs());
                        }
                    }
                }
                assert!(worst < 1e-6, "{shape:?} sigma {sigma}: off by {worst}");
            }
        }
    }

    /// The blur and the pixels keep the shape's area: the pixels' values sum
    /// to it.
    #[test]
    fn the_pixels_sum_to_the_shape_s_area() {
        let shapes = [
            shape(3.3, 2.6, 30.0, 20.0, [5.0, 8.0, 2.5, 10.0]),
            shape(0.4, 0.7, 12.0, 12.0, [6.0; 4]),
            shape(0.0, 0.0, 40.0, 10.0, [5.0; 4]),
        ];
        for shape in &shapes {
            for sigma in [0.0, 0.3, 2.0, 5.0] {
                let margin = (REACH * sigma).ceil() + 2.0;
                let mut sum = 0.0;
                let mut y = (shape.top - margin).floor();
                while y < shape.bottom + margin {
                    let mut x = (shape.left - margin).floor();
                    while x < shape.right + margin {
                        sum += shape.coverage(sigma, x + 0.5, y + 0.5);
                        x += 1.0;
                    }
                    y += 1.0;
                }
                let area = area(shape);
                assert!(
                    (sum - area).abs() < 1e-5 * area,
                    "{shape:?} {sigma}: {sum} against {area}"
                );
            }
        }
    }

    #[test]
    fn spread_grows_the_radii_as_css_does() {
        // K4's casting box: radius 5, spread -2, so 3.
        assert_eq!(grown_radius(5.0, -2.0), 3.0);
        assert_eq!(grown_radius(1.0, -2.0), 0.0);
        assert_eq!(grown_radius(4.0, 2.0), 6.0);
        assert_eq!(grown_radius(0.0, 2.0), 0.0);
        // A radius of half the spread: the spread times 1 + (1/2 - 1)³.
        assert_eq!(grown_radius(1.0, 2.0), 1.0 + 2.0 * (1.0 - 0.125));
    }

    #[test]
    fn radii_that_do_not_fit_are_scaled_as_css_does() {
        let fitted = shape(0.0, 0.0, 10.0, 4.0, [4.0; 4]);
        assert_eq!(fitted.radii, [2.0; 4]);
    }

    #[test]
    fn a_pixel_s_place_against_the_part() -> TestResult {
        let part = RoundedBox {
            x: 10.0,
            y: 10.0,
            width: 20.0,
            height: 10.0,
            radii: [4.0, 0.0, 0.0, 0.0],
        };
        let shadow = Shadow::new(part, &[])?;
        assert_eq!(shadow.place(9, 15), Place::Outside);
        assert_eq!(shadow.place(10, 15), Place::Inside);
        assert_eq!(shadow.place(29, 19), Place::Inside);
        assert_eq!(shadow.place(30, 15), Place::Outside);
        assert_eq!(shadow.place(15, 20), Place::Outside);
        // The top left corner's arc.
        assert_eq!(shadow.place(10, 10), Place::Outside);
        assert_eq!(shadow.place(11, 11), Place::Edge);
        assert_eq!(shadow.place(13, 13), Place::Inside);
        // The square corner at the top right.
        assert_eq!(shadow.place(29, 10), Place::Inside);
        let between = Shadow::new(RoundedBox { x: 10.5, ..part }, &[])?;
        assert_eq!(between.place(10, 15), Place::Edge);
        Ok(())
    }

    /// Two layers over white, front to back, where each covers the pixel
    /// whole: the back one laid first.
    #[test]
    fn the_layers_are_laid_from_the_back() -> TestResult {
        let part = RoundedBox {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
            radii: [0.0; 4],
        };
        let front = Layer {
            offset_x: 0.0,
            offset_y: 1.0,
            blur: 0.0,
            spread: 0.0,
            color: [1.0, 0.0, 0.0, 0.5],
            inset: false,
        };
        let back = Layer {
            spread: 2.0,
            color: [0.0, 0.0, 1.0, 0.25],
            ..front
        };
        let shadow = Shadow::new(part, &[front, back])?;
        assert_eq!(shadow.alphas(5, 10), Some(vec![0.5, 0.25]));
        assert_eq!(shadow.over([1.0; 3], 5, 10), Some([0.875, 0.375, 0.5]));
        // Below the front layer, the back one alone.
        assert_eq!(shadow.over([1.0; 3], 5, 11), Some([0.75, 0.75, 1.0]));
        // Inside the part, nothing.
        assert_eq!(shadow.over([1.0; 3], 5, 9), Some([1.0; 3]));
        Ok(())
    }

    #[test]
    fn an_inner_shadow_lies_inside_the_part() -> TestResult {
        let part = RoundedBox {
            x: 0.0,
            y: 0.0,
            width: 20.0,
            height: 20.0,
            radii: [0.0; 4],
        };
        let inner = Layer {
            offset_x: 0.0,
            offset_y: 0.0,
            blur: 0.0,
            spread: 2.0,
            color: [0.0, 0.0, 0.0, 0.5],
            inset: true,
        };
        let shadow = Shadow::new(part, &[inner])?;
        assert_eq!(shadow.alphas(0, 10), Some(vec![0.5]));
        assert_eq!(shadow.alphas(1, 10), Some(vec![0.5]));
        assert_eq!(shadow.alphas(2, 10), Some(vec![0.0]));
        assert_eq!(shadow.alphas(-1, 10), Some(vec![0.0]));
        Ok(())
    }

    #[test]
    fn a_spread_that_swallows_the_box_leaves_no_shadow() -> TestResult {
        let part = RoundedBox {
            x: 0.0,
            y: 0.0,
            width: 4.0,
            height: 4.0,
            radii: [2.0; 4],
        };
        let layer = Layer {
            offset_x: 0.0,
            offset_y: 3.0,
            blur: 2.0,
            spread: -3.0,
            color: [0.0, 0.0, 0.0, 1.0],
            inset: false,
        };
        let shadow = Shadow::new(part, &[layer])?;
        assert_eq!(shadow.alphas(1, 5), Some(vec![0.0]));
        Ok(())
    }

    #[test]
    fn numbers_that_are_not_a_shadow_are_refused() {
        let part = RoundedBox {
            x: 0.0,
            y: 0.0,
            width: 4.0,
            height: 4.0,
            radii: [1.0; 4],
        };
        let layer = Layer {
            offset_x: 0.0,
            offset_y: 0.0,
            blur: 1.0,
            spread: 0.0,
            color: [0.0, 0.0, 0.0, 1.0],
            inset: false,
        };
        let refused = |part: RoundedBox, layer: Layer| Shadow::new(part, &[layer]).err();
        assert_eq!(
            refused(
                RoundedBox {
                    width: -1.0,
                    ..part
                },
                layer
            ),
            Some(ShadowError::Negative("width"))
        );
        assert_eq!(
            refused(
                RoundedBox {
                    radii: [1.0, -1.0, 1.0, 1.0],
                    ..part
                },
                layer
            ),
            Some(ShadowError::Negative("radii"))
        );
        assert_eq!(
            refused(
                part,
                Layer {
                    blur: -1.0,
                    ..layer
                }
            ),
            Some(ShadowError::Negative("blur"))
        );
        assert_eq!(
            refused(
                part,
                Layer {
                    offset_x: f64::NAN,
                    ..layer
                }
            ),
            Some(ShadowError::NotFinite("offset_x"))
        );
        assert_eq!(
            refused(
                part,
                Layer {
                    color: [0.0, 0.0, 0.0, 1.5],
                    ..layer
                }
            ),
            Some(ShadowError::OutOfRange("color"))
        );
    }

    /// The blur is twice the standard deviation: under a straight edge with
    /// a blur of 2 (sigma 1), the pixel just below holds
    /// `∫₀¹ Φ(−t) dt = φ(0) + Φ(−1) − φ(1)`, 0.3156268; with sigma equal to
    /// the blur it would hold 0.4022914.
    #[test]
    fn the_standard_deviation_is_half_the_blur() -> TestResult {
        let part = RoundedBox {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 100.0,
            radii: [0.0; 4],
        };
        let layer = Layer {
            offset_x: 0.0,
            offset_y: 0.0,
            blur: 2.0,
            spread: 0.0,
            color: [0.0, 0.0, 0.0, 1.0],
            inset: false,
        };
        let alphas = Shadow::new(part, &[layer])?
            .alphas(50, 100)
            .ok_or("the pixel below the box is on its edge")?;
        let [alpha] = alphas.as_slice() else {
            return Err("not one layer's alpha".into());
        };
        let expected = normal_pdf(0.0) + normal_cdf(-1.0) - normal_pdf(1.0);
        assert!((expected - 0.315_626_8).abs() < 1e-7, "{expected}");
        assert!(
            (alpha - expected).abs() < 1e-9,
            "{alpha} against {expected}"
        );
        Ok(())
    }

    /// Finite numbers whose sums are not, or a blur so small that dividing
    /// by it overflows, are refused or computed as their limit, never NaN;
    /// a spread far larger than the pixels covers them wholly.
    #[test]
    fn extreme_numbers_give_a_value_or_an_error() -> TestResult {
        let part = RoundedBox {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
            radii: [0.0; 4],
        };
        let layer = Layer {
            offset_x: 0.0,
            offset_y: 0.0,
            blur: 1e-310,
            spread: 0.0,
            color: [0.0, 0.0, 0.0, 1.0],
            inset: false,
        };
        // The pixel below the box: no blur's share reaches it.
        assert_eq!(Shadow::new(part, &[layer])?.alphas(5, 10), Some(vec![0.0]));
        assert_eq!(
            Shadow::new(
                RoundedBox {
                    x: 1e308,
                    width: 1e308,
                    ..part
                },
                &[layer]
            )
            .err(),
            Some(ShadowError::NotFinite("x + width, y + height or radii"))
        );
        assert_eq!(
            Shadow::new(
                RoundedBox {
                    width: 1e200,
                    height: 1e200,
                    radii: [1e200; 4],
                    ..part
                },
                &[layer]
            )
            .err(),
            Some(ShadowError::NotFinite("x + width, y + height or radii"))
        );
        let wide = Layer {
            blur: 1.0,
            spread: 1e300,
            ..layer
        };
        let alphas = Shadow::new(part, &[wide])?
            .alphas(5, 10)
            .ok_or("the pixel below the box is on its edge")?;
        assert_eq!(alphas.len(), 1);
        assert!(
            alphas.iter().all(|alpha| (alpha - 1.0).abs() < 1e-11),
            "{alphas:?}"
        );
        assert_eq!(
            Shadow::new(
                part,
                &[Layer {
                    spread: f64::MAX,
                    ..layer
                }]
            )
            .err(),
            Some(ShadowError::NotFinite("spread or offsets"))
        );
        Ok(())
    }
}
