//! The continuous corner (`CornerCurve::Continuous`): three cubics from one
//! edge of the box to the other, in radii from the box's corner, the
//! coefficients those published for Apple's `UIBezierPath` rounded
//! rectangle, which draw macOS 26's controls within 1 step of 255
//! (`docs/todo_v0.8.3_correct-values-facts/fits.md` C1). The curve is the
//! same seen from either edge.

/// How far along an edge the curve reaches, in radii, where the box has the
/// room.
pub(super) const REACH: f64 = 1.528_66;

/// How far along an edge its first two controls lie, in radii.
const FIRST: f64 = 1.088_49;
const SECOND: f64 = 0.868_41;

/// Where the outer cubics meet the middle one, in radii: this far from the
/// edge the outer one runs along, and the other from the other.
const NEAR: f64 = 0.074_91;
const FAR: f64 = 0.631_49;

/// A cubic by its ends and, between them, its controls, each point as far
/// from the vertical edge and from the horizontal one.
type Cubic = [[f64; 2]; 4];

/// How far from the box's corner the curve of `radius` starts along an edge
/// whose half is `half` long: [`REACH`] radii, or the middle of the side
/// where the box has less room, the radius kept (C1); at least the radius.
pub(super) fn reach(radius: f64, half: f64) -> f64 {
    if radius > 0.0 {
        half.clamp(radius, REACH * radius)
    } else {
        0.0
    }
}

/// The corner of `radius` that starts `across` from the box's corner along
/// the horizontal edge and `down` along the vertical one ([`reach`]), from
/// the vertical edge to the horizontal one.
///
/// Where the curve starts nearer than its first control, as in a pill, it
/// runs on past its start and comes back over it: the part past it is cut
/// off, so it starts a little inside the edge, where its mirror image in
/// the box's other half does.
fn corner(radius: f64, [across, down]: [f64; 2]) -> [Cubic; 3] {
    let [a, b, c, d] = end(across / radius).map(|[inside, along]| [along, inside]);
    let middle = [
        [NEAR, FAR],
        [0.169_06, 0.372_82],
        [0.372_82, 0.169_06],
        [FAR, NEAR],
    ];
    [end(down / radius), middle, [d, c, b, a]]
        .map(|curve| curve.map(|point| point.map(|v| v * radius)))
}

/// The cubic along one edge, in radii, from `start` along it to the middle
/// one, each point as far from that edge and along it.
fn end(start: f64) -> Cubic {
    let curve = [[0.0, start], [0.0, FIRST], [0.0, SECOND], [NEAR, FAR]];
    if start >= FIRST {
        return curve;
    }
    // Along the edge it is at `start` again at the smaller root of
    // `linear + square * t + cube * t * t`, whose discriminant is positive
    // for a start from 1 to `FIRST`: there it is cut (de Casteljau).
    let linear = 3.0 * (FIRST - start);
    let square = 3.0 * (start - 2.0 * FIRST + SECOND);
    let cube = FAR - start + 3.0 * (FIRST - SECOND);
    let root = (square * square - 4.0 * linear * cube).max(0.0).sqrt();
    let t = 2.0 * linear / (root - square);
    let between = |[x0, y0]: [f64; 2], [x1, y1]: [f64; 2]| [x0 + (x1 - x0) * t, y0 + (y1 - y0) * t];
    let [p0, p1, p2, p3] = curve;
    let (q0, q1, q2) = (between(p0, p1), between(p1, p2), between(p2, p3));
    let (r0, r1) = (between(q0, q1), between(q1, q2));
    let [inside, _] = between(r0, r1);
    [[inside, start], r1, q2, p3]
}

/// How far from the vertical edge the curve of `radius` lies at `depth` from
/// the horizontal one, where it starts `reaches` from the box's corner along
/// the horizontal and the vertical edge ([`reach`]); its start on the
/// horizontal edge above it, 0 past its end on the vertical one.
pub(super) fn across_at(radius: f64, reaches: [f64; 2], depth: f64) -> f64 {
    let [_, down] = reaches;
    if !(radius > 0.0 && depth < down) {
        return 0.0;
    }
    let depth = depth.max(0.0);
    let curves = corner(radius, reaches);
    for [a, b, c, d] in curves {
        if d[1] <= depth {
            let t = meets([a[1], b[1], c[1], d[1]], depth);
            return cubic([a[0], b[0], c[0], d[0]], t);
        }
    }
    let [.., [.., [start, _]]] = curves;
    start
}

/// The cubic of one coordinate through `points`, its ends and its controls,
/// at `t`.
fn cubic([from, a, b, to]: [f64; 4], t: f64) -> f64 {
    let u = 1.0 - t;
    u * u * u * from + 3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t * to
}

/// Where the cubic through `points`, which falls from its first to its last,
/// comes down to `at`, by halving.
fn meets(points: [f64; 4], at: f64) -> f64 {
    let (mut before, mut after) = (0.0, 1.0);
    for _ in 0..40 {
        let middle = (before + after) / 2.0;
        if cubic(points, middle) > at {
            before = middle;
        } else {
            after = middle;
        }
    }
    (before + after) / 2.0
}

#[cfg(test)]
mod tests {
    use super::{REACH, across_at, reach};

    /// C1's formula with room on both sides: from 1.52866 radii along one
    /// edge to as far along the other, through the two joints, over the
    /// diagonal at 0.291505 of the radius (a circle at 0.292893).
    #[test]
    fn a_corner_with_room_runs_through_the_published_points() {
        let r = 16.0;
        let all = [reach(r, 100.0), reach(r, 100.0)];
        assert_eq!(all, [REACH * r, REACH * r]);
        for (depth, across) in [
            (0.0, REACH * r),
            (0.074_91 * r, 0.631_49 * r),
            (0.291_505 * r, 0.291_505 * r),
            (0.631_49 * r, 0.074_91 * r),
            (REACH * r, 0.0),
        ] {
            let found = across_at(r, all, depth);
            assert!((found - across).abs() < 1e-3, "{depth}: {found}, {across}");
        }
    }

    /// The curve read at a depth and read back from the other edge is the
    /// same point.
    #[test]
    fn the_curve_is_the_same_from_either_edge() {
        let (r, wide, high) = (10.0, reach(10.0, 40.0), reach(10.0, 11.0));
        for step in 1..100 {
            let depth = f64::from(step) * 0.1;
            let across = across_at(r, [wide, high], depth);
            let back = across_at(r, [high, wide], across);
            assert!((back - depth).abs() < 1e-6, "{depth}: {across}, {back}");
        }
    }

    /// C1, C2: a push button's corner of 14 in a height of 28 keeps its
    /// radius and starts at the middle of the side.
    #[test]
    fn a_small_box_starts_the_curve_at_the_middle_of_its_side() {
        assert_eq!(reach(14.0, 14.0), 14.0);
        assert_eq!(reach(14.0, 40.0), REACH * 14.0);
        let reaches = [reach(14.0, 40.0), reach(14.0, 14.0)];
        assert!((across_at(14.0, reaches, 0.631_49 * 14.0) - 0.074_91 * 14.0).abs() < 1e-6);
        assert_eq!(across_at(14.0, reaches, 14.0), 0.0);
        assert_eq!(reach(0.0, 14.0), 0.0);
    }

    /// A box 18 by 18 of radius 9: the curve never passes the middle of a
    /// side and never turns back. Uncut, it ran 0.18 past the middle near
    /// the edge, over the corner beside it.
    #[test]
    fn a_pills_curve_ends_at_the_middle_of_its_side() {
        let reaches = [reach(9.0, 9.0); 2];
        let mut before = 9.0;
        for step in 0..=900 {
            let across = across_at(9.0, reaches, f64::from(step) * 0.01);
            assert!(across <= before + 1e-9, "{step}: {across} after {before}");
            before = across;
        }
        assert_eq!(before, 0.0);
        // It starts 0.0024 radii inside the edge.
        assert_eq!(across_at(9.0, reaches, 0.02), 9.0);
        assert!(across_at(9.0, reaches, 0.03) < 9.0);
    }
}
