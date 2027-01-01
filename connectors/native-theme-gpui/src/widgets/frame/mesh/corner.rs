//! What a continuous corner ([`curve`]) cuts from its box, for the mesh: the
//! same three cubics the part's own path is drawn by, integrated along them.

use super::super::curve;
use super::{GL8, GL8_SIGNS, MAX_PIECES, PIECE};

/// The halvings that find a cubic's place: each place is then within 2⁻⁴⁸ of
/// the cubic's length.
const HALVINGS: usize = 48;

/// One cubic of the curve: the distances of its four points from the box's
/// corner, across and down.
#[derive(Clone, Copy, Debug)]
struct Cubic {
    across: [f64; 4],
    down: [f64; 4],
}

impl Cubic {
    /// The cubic's distances where it ends, across and down.
    fn end(&self) -> [f64; 2] {
        let ([.., across], [.., down]) = (self.across, self.down);
        [across, down]
    }
}

/// A continuous corner's curve in device pixels, from its end on the top or
/// bottom edge to its end on the left or right one: along it the distance
/// across falls and the one down rises.
#[derive(Clone, Copy, Debug)]
pub(super) struct Curve {
    cubics: [Cubic; 3],
}

impl Curve {
    /// The curve of a corner of `radius` in a box whose half sides are
    /// `across` and `down`.
    pub(super) fn of(radius: f64, [across, down]: [f64; 2]) -> Self {
        let [a, b, c, d, e, f, g, h, i, j] =
            curve::corner(radius as f32, across as f32, down as f32).map(|at| at.map(f64::from));
        let cubic = |points: [[f64; 2]; 4]| Cubic {
            across: points.map(|[across, _]| across),
            down: points.map(|[_, down]| down),
        };
        Self {
            cubics: [
                cubic([a, b, c, d]),
                cubic([d, e, f, g]),
                cubic([g, h, i, j]),
            ],
        }
    }

    /// How far the curve reaches from the box's corner, across and down.
    pub(super) fn extent(&self) -> [f64; 2] {
        let [first, _, last] = &self.cubics;
        let ([across, ..], [_, down]) = (first.across, last.end());
        [across, down]
    }

    /// How far the curve lies inside the left or right edge at `depth` from
    /// the top or bottom one; 0 past its end.
    pub(super) fn across_at(&self, depth: f64) -> f64 {
        let [first, middle, last] = &self.cubics;
        let ([_, one], [_, two]) = (first.end(), middle.end());
        let [reach, end] = self.extent();
        let cubic = if depth > end {
            return 0.0;
        } else if depth <= one {
            first
        } else if depth <= two {
            middle
        } else {
            last
        };
        at(cubic.across, meets(cubic.down, depth)).min(reach)
    }

    /// How far the curve lies inside the top or bottom edge at `inset` from
    /// the left or right one, no further than its end.
    fn down_at(&self, inset: f64) -> f64 {
        let [first, middle, last] = &self.cubics;
        let ([one, _], [two, _]) = (first.end(), middle.end());
        let [_, reach] = self.extent();
        let cubic = if inset >= one {
            first
        } else if inset >= two {
            middle
        } else {
            last
        };
        let [a, b, c, d] = cubic.across;
        at(cubic.down, 1.0 - meets([d, c, b, a], inset)).min(reach)
    }

    /// The area of the corner's cut (what lies between the curve and the
    /// box's two edges) inside the rectangle `a0..a1` from the left or right
    /// edge by `d0..d1` from the top or bottom one.
    pub(super) fn cut_area(&self, (a0, a1): (f64, f64), (d0, d1): (f64, f64)) -> f64 {
        let [end_across, end_down] = self.extent();
        let (a0, a1) = (a0.max(0.0), a1.min(end_across));
        let (d0, d1) = (d0.max(0.0), d1.min(end_down));
        if a1 <= a0 || d1 <= d0 {
            return 0.0;
        }
        // Down to `whole` the cut takes the rectangle's whole width, from
        // `none` on nothing; between them the curve bounds it.
        let whole = self.down_at(a1).max(d0).min(d1);
        let none = self.down_at(a0).max(whole).min(d1);
        let between: f64 = self
            .cubics
            .iter()
            .filter(|cubic| {
                let ([from, ..], [_, to]) = (cubic.down, cubic.end());
                from < none && whole < to
            })
            .map(|cubic| {
                over(meets(cubic.down, whole), meets(cubic.down, none))
                    .map(|(t, weight)| (at(cubic.across, t) - a0) * slope(cubic.down, t) * weight)
                    .sum::<f64>()
            })
            .sum();
        let all = (a1 - a0) * (d1 - d0);
        ((a1 - a0) * (whole - d0) + between).max(0.0).min(all)
    }

    /// The nodes of the quadrature of the cut blurred by `sigma`: each with
    /// its weight across, and where the curve lies there, across and down.
    /// The first ones are the strip along the side that a pill's curve,
    /// which ends a little inside it, leaves ([`curve::corner`]).
    pub(super) fn nodes(&self, sigma: f64) -> Vec<[f64; 3]> {
        let [_, _, last] = &self.cubics;
        let [side, down] = last.end();
        let mut out: Vec<[f64; 3]> = over(0.0, side)
            .map(|(across, weight)| [weight, across, down])
            .collect();
        for cubic in &self.cubics {
            let pieces = pieces(cubic, sigma) as usize;
            let step = 1.0 / pieces as f64;
            for piece in 0..pieces {
                let from = piece as f64 * step;
                out.extend(over(from, from + step).map(|(t, weight)| {
                    [
                        -slope(cubic.across, t) * weight,
                        at(cubic.across, t),
                        at(cubic.down, t),
                    ]
                }));
            }
        }
        out
    }

    /// How many [`Curve::nodes`] there are.
    pub(super) fn node_count(&self, sigma: f64) -> f64 {
        let pieces: f64 = self.cubics.iter().map(|cubic| pieces(cubic, sigma)).sum();
        (1.0 + pieces) * GL8.len() as f64 * GL8_SIGNS.len() as f64
    }
}

/// The pieces of `cubic`'s quadrature under a blur of `sigma`, each no longer
/// than [`PIECE`] asks, by the length of the lines between its points, which
/// the cubic's own does not pass.
fn pieces(cubic: &Cubic, sigma: f64) -> f64 {
    let [xa, xb, xc, xd] = cubic.across;
    let [ya, yb, yc, yd] = cubic.down;
    let length = (xb - xa).hypot(yb - ya) + (xc - xb).hypot(yc - yb) + (xd - xc).hypot(yd - yc);
    (length / (PIECE * sigma))
        .ceil()
        .clamp(1.0, MAX_PIECES as f64)
}

/// [`GL8`]'s nodes between `from` and `to`, each with its weight.
fn over(from: f64, to: f64) -> impl Iterator<Item = (f64, f64)> {
    let (mid, half) = ((from + to) / 2.0, (to - from) / 2.0);
    GL8.into_iter()
        .flat_map(move |(x, weight)| GL8_SIGNS.map(|sign| (mid + sign * x * half, weight * half)))
}

/// The cubic of the four values `c` at `t`.
fn at([a, b, c, d]: [f64; 4], t: f64) -> f64 {
    let s = 1.0 - t;
    s * s * s * a + 3.0 * s * s * t * b + 3.0 * s * t * t * c + t * t * t * d
}

/// How fast the cubic of the four values `c` changes at `t`.
fn slope([a, b, c, d]: [f64; 4], t: f64) -> f64 {
    let s = 1.0 - t;
    3.0 * (s * s * (b - a) + 2.0 * s * t * (c - b) + t * t * (d - c))
}

/// Where the rising cubic of the four values `c` first meets `value`: 0
/// where it begins past it, 1 where it ends before it.
fn meets(c: [f64; 4], value: f64) -> f64 {
    let [from, ..] = c;
    if value <= from {
        return 0.0;
    }
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..HALVINGS {
        let mid = (low + high) / 2.0;
        if at(c, mid) < value {
            low = mid;
        } else {
            high = mid;
        }
    }
    (low + high) / 2.0
}
