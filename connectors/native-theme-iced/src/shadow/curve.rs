//! The continuous corner (`CornerCurve::Continuous`): three cubics from one
//! edge of the box to the other, in radii from the box's corner, the
//! coefficients those published for Apple's `UIBezierPath` rounded
//! rectangle, which draw macOS 26's controls within 1 step of 255
//! (`docs/todo_v0.8.3_correct-values-facts/fits.md` C1). The curve is the
//! same seen from either edge.

/// How far along an edge the curve reaches, in radii, where the box has the
/// room.
pub(super) const REACH: f64 = 1.528_66;

/// Where the outer cubics meet the middle one, in radii: this far from the
/// edge the outer one runs along, and the other from the other.
const NEAR: f64 = 0.074_91;
const FAR: f64 = 0.631_49;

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

/// How far from the vertical edge the curve of `radius` lies at `depth` from
/// the horizontal one, where it starts `reaches` from the box's corner along
/// the horizontal and the vertical edge ([`reach`]); 0 at its end on the
/// vertical edge and past it.
pub(super) fn across_at(radius: f64, [across, down]: [f64; 2], depth: f64) -> f64 {
    if !(radius > 0.0 && depth < down) {
        return 0.0;
    }
    let depth = depth.max(0.0) / radius;
    let [across, down] = [across / radius, down / radius];
    let at = if depth <= NEAR {
        // The depth is the cubic (0, 0, 0, NEAR) from the edge.
        let t = (depth / NEAR).cbrt();
        cubic([across, 1.088_49, 0.868_41, FAR], t)
    } else if depth <= FAR {
        let t = meets([NEAR, 0.169_06, 0.372_82, FAR], depth);
        cubic([FAR, 0.372_82, 0.169_06, NEAR], t)
    } else {
        // From the joint to the end on the vertical edge.
        let t = meets([FAR, 0.868_41, 1.088_49, down], depth);
        let left = 1.0 - t;
        NEAR * left * left * left
    };
    at * radius
}

/// The cubic of one coordinate through `points`, its ends and its controls,
/// at `t`.
fn cubic([from, a, b, to]: [f64; 4], t: f64) -> f64 {
    let u = 1.0 - t;
    u * u * u * from + 3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t * to
}

/// Where the cubic through `points`, whose first point lies before `at` and
/// whose last does not, comes to `at`, by halving.
fn meets(points: [f64; 4], at: f64) -> f64 {
    let (mut before, mut after) = (0.0, 1.0);
    for _ in 0..40 {
        let middle = (before + after) / 2.0;
        if cubic(points, middle) < at {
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
}
