//! The continuous corner (`CornerCurve::Continuous`), which gpui's quad does
//! not draw: a path of our own.

/// How far along an edge the corner's curve reaches, in radii, where the
/// box has the room: the coefficients here and in [`corner`] are those
/// published for Apple's `UIBezierPath` rounded rectangle, which macOS 26's
/// controls are drawn by (fits.md C1).
pub(super) const REACH: f32 = 1.528_66;

/// How far along the edge the two control points of an end's cubic lie, in
/// radii, the one by the end first.
const CONTROLS: [f32; 2] = [1.088_49, 0.868_41];

/// Where an end's cubic meets the middle one, in radii: along its edge, and
/// away from it.
const JOIN: [f32; 2] = [0.631_49, 0.074_91];

/// The curve of a corner of `radius`, above 0, in a box whose half sides are
/// `across` and `down`, neither shorter than the radius: three cubics, the
/// ends and the control points in order, from its end on the top or bottom
/// edge to its end on the left or right one, each as its distances from the
/// box's corner along the two edges, across and down. In a box too small for
/// its reach the curve ends at the middle of the side and the radius stays
/// (fits.md C1; [`end`]).
pub(super) fn corner(radius: f32, across: f32, down: f32) -> [[f32; 2]; 10] {
    let [a, b, c] = end(across / radius);
    let [j, i, h] = end(down / radius).map(|[along, away]| [away, along]);
    let [along, away] = JOIN;
    [
        a,
        b,
        c,
        [along, away],
        [0.372_82, 0.169_06],
        [0.169_06, 0.372_82],
        [away, along],
        h,
        i,
        j,
    ]
    .map(|at| at.map(|radii| radii * radius))
}

/// The cubic at a curve's end on a side whose half is `half`, in radii: its
/// end and its two control points, each along the edge and away from it. In a
/// pill, whose half side lies between the radius and the first control
/// point, the cubic that starts at the middle runs past it and back: what
/// lies beyond is cut off, so the curve ends where it first reaches the
/// middle, a little inside the edge.
fn end(half: f32) -> [[f32; 2]; 3] {
    let [near, far] = CONTROLS;
    let [join, away] = JOIN;
    if half >= near {
        return [[REACH.min(half), 0.0], [near, 0.0], [far, 0.0]];
    }
    // The cubic from `half` over `near` and `far` to `join` is `half` again
    // where `3 (near − half) u² − 3 (half − far) u − (half − join)` is 0,
    // `u` being `(1 − t) / t`.
    let (a, b, c) = (3.0 * (near - half), 3.0 * (half - far), half - join);
    let t = 2.0 * a / (2.0 * a + b + (b * b + 4.0 * a * c).sqrt());
    // The cubic's part from there on (de Casteljau).
    let between = |from: f32, to: f32| from + (to - from) * t;
    let (one, two) = (between(near, far), between(far, join));
    [
        [half, away * t * t * t],
        [between(one, two), away * t * t],
        [two, away * t],
    ]
}

/// How many parts [`parts`] cuts a cubic in. gpui fills a cubic as quadratics
/// that may lie a quarter of a logical pixel off it (gpui `path_builder.rs`,
/// `Outline::cubic_to`, the same in GPUI Fast), and at a radius of 16 this
/// curve's lie 0.19 off it: in 4 parts they lie 0.003 off.
const PARTS: u8 = 4;

/// The cubic of the four points `cubic` cut in [`PARTS`] cubics, each as its
/// two control points and its end, one after the other.
pub(super) fn parts(cubic: [[f32; 2]; 4]) -> impl Iterator<Item = [[f32; 2]; 3]> {
    let [[ax, ay], [bx, by], [cx, cy], [dx, dy]] = cubic;
    let axes = [[ax, bx, cx, dx], [ay, by, cy, dy]];
    let length = 1.0 / f32::from(PARTS);
    (0..PARTS).map(move |part| {
        let from = f32::from(part) * length;
        let to = from + length;
        [
            axes.map(|axis| at(axis, from) + slope(axis, from) * length / 3.0),
            axes.map(|axis| at(axis, to) - slope(axis, to) * length / 3.0),
            axes.map(|axis| at(axis, to)),
        ]
    })
}

/// The cubic of the four values `c` at `t`.
fn at([a, b, c, d]: [f32; 4], t: f32) -> f32 {
    let s = 1.0 - t;
    s * s * s * a + 3.0 * s * s * t * b + 3.0 * s * t * t * c + t * t * t * d
}

/// How fast the cubic of the four values `c` changes at `t`.
fn slope([a, b, c, d]: [f32; 4], t: f32) -> f32 {
    let s = 1.0 - t;
    3.0 * (s * s * (b - a) + 2.0 * s * t * (c - b) + t * t * (d - c))
}

#[cfg(test)]
mod tests {
    use super::corner;

    /// The point of the corner's middle cubic at its middle.
    fn middle(points: [[f32; 2]; 10]) -> [f32; 2] {
        let [_, _, _, from, a, b, to, ..] = points;
        [0, 1].map(|axis: usize| {
            let of = |point: [f32; 2]| point.get(axis).copied().unwrap_or(f32::NAN);
            (of(from) + 3.0 * of(a) + 3.0 * of(b) + of(to)) / 8.0
        })
    }

    /// C1's formula at C4's radius, 16, in a box with room: the curve
    /// reaches 1.52866 radii along both edges, runs the same both ways, and
    /// passes the diagonal at 0.29151 of the radius (a circle at 0.29289).
    #[test]
    fn a_corner_with_room_is_the_published_curve() {
        let points = corner(16.0, 100.0, 100.0);
        assert_eq!(points[0], [1.528_66 * 16.0, 0.0]);
        assert_eq!(points[9], [0.0, 1.528_66 * 16.0]);
        for (one, other) in points.iter().zip(points.iter().rev()) {
            assert_eq!([one[0], one[1]], [other[1], other[0]]);
        }
        let [x, y] = middle(points);
        assert!((x - y).abs() < 1e-5, "{x} {y}");
        assert!((x / 16.0 - 0.291_505).abs() < 1e-5, "{x}");
    }

    /// C2's large push button: a radius of 14 in a height of 28 keeps its
    /// radius, and its curve ends at the middle of the side.
    #[test]
    fn in_a_small_box_the_curve_ends_at_the_middle_of_the_side() {
        let points = corner(14.0, 40.0, 14.0);
        assert_eq!(points[0], [1.528_66 * 14.0, 0.0]);
        assert_eq!(points[3], [0.631_49 * 14.0, 0.074_91 * 14.0]);
        assert_eq!(points[9][1], 14.0);
    }

    /// The curve in the pills of 80 by 28, 18 by 18 and 80 by 24 stays on its
    /// side of the middle and never turns back, and is the published curve
    /// up to there: what it was cut from ran to 1.01 radii and back, so the
    /// two corners of a side crossed.
    #[test]
    #[allow(clippy::indexing_slicing)]
    fn a_pills_corner_ends_where_it_first_reaches_the_middle() {
        let cubic = |[a, b, c, d]: [f64; 4], t: f64| {
            let s = 1.0 - t;
            s * s * s * a + 3.0 * s * s * t * b + 3.0 * s * t * t * c + t * t * t * d
        };
        for (radius, across) in [(14.0_f32, 40.0), (9.0, 9.0), (12.0, 40.0)] {
            let points = corner(radius, across, radius).map(|at| at.map(f64::from));
            let [_, _, _, _, _, _, g, h, i, j] = points;
            let r = f64::from(radius);
            let uncut = [
                [0.074_91 * r, 0.631_49 * r],
                [0.0, 0.868_41 * r],
                [0.0, 1.088_49 * r],
                [0.0, r],
            ];
            let on_uncut = |t: f64| [0, 1].map(|axis: usize| cubic(uncut.map(|p| p[axis]), t));
            let mut before = [g[0], g[1]];
            for step in 1..=64 {
                let t = f64::from(step) / 64.0;
                let at = [0, 1].map(|axis: usize| cubic([g[axis], h[axis], i[axis], j[axis]], t));
                assert!(at[1] > before[1] && at[0] < before[0], "{radius}: {t}");
                assert!(at[1] <= r + 1e-5, "{radius}: {t} past the middle");
                let off = (0..=4096)
                    .map(|k| {
                        let [x, y] = on_uncut(f64::from(k) / 4096.0);
                        (x - at[0]).hypot(y - at[1])
                    })
                    .fold(f64::INFINITY, f64::min);
                assert!(off < 5e-3, "{radius}: {t} lies {off} off the curve");
                before = at;
            }
            assert!(j[0] > 0.0 && j[0] < 0.003 * r, "{radius}: ends at {}", j[0]);
        }
    }
}
