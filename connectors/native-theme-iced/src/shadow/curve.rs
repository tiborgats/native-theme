//! The continuous corner (`CornerCurve::Continuous`) read at a depth: the
//! core's three cubics from one edge of the box to the other
//! ([`native_theme::continuous_corner`]), the same seen from either edge.

/// How far along an edge the curve reaches, in radii, where the box has the
/// room: where [`native_theme::continuous_corner`] starts.
pub(super) const REACH: f64 = 1.528_66;

/// A cubic by its ends and, between them, its controls, each point as far
/// from the vertical edge and from the horizontal one.
type Cubic = [[f64; 2]; 4];

/// How far from the box's corner the curve of `radius` starts along an edge
/// whose half is `half` long: [`REACH`] radii, or the middle of the side
/// where the box has less room, the radius kept; at least the radius.
pub(super) fn reach(radius: f64, half: f64) -> f64 {
    if radius > 0.0 {
        half.clamp(radius, REACH * radius)
    } else {
        0.0
    }
}

/// The corner of `radius` that starts `across` from the box's corner along
/// the horizontal edge and `down` along the vertical one ([`reach`]), from
/// the vertical edge to the horizontal one: the core's, in the box whose
/// half sides those are. `None` where it draws none.
fn corner(radius: f64, reaches: [f64; 2]) -> Option<[Cubic; 3]> {
    let size = reaches.map(|half| (2.0 * half) as f32);
    let curves = native_theme::continuous_corner(radius as f32, size)?;
    Some(curves.map(|curve| curve.map(|point| point.map(f64::from))))
}

/// How far from the vertical edge the curve of `radius` lies at `depth` from
/// the horizontal one, where it starts `reaches` from the box's corner along
/// the horizontal and the vertical edge ([`reach`]); its start on the
/// horizontal edge above it, 0 past its end on the vertical one and where
/// there is no curve.
pub(super) fn across_at(radius: f64, reaches: [f64; 2], depth: f64) -> f64 {
    let [_, down] = reaches;
    if !(radius > 0.0 && depth < down) {
        return 0.0;
    }
    let Some(curves) = corner(radius, reaches) else {
        return 0.0;
    };
    let depth = depth.max(0.0);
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

    /// [`reach`] is where the core's curve starts, in a small, a middle and
    /// a pill's corner; without it the cells a corner is laid in would end
    /// before the curve does, or past it.
    #[test]
    fn the_reach_is_where_the_cores_curve_starts() {
        for (radius, [width, height]) in [
            (5.5, [16.0, 16.0]),
            (16.0, [200.0, 100.0]),
            (14.0, [69.0, 28.0]),
        ] {
            let corner = native_theme::continuous_corner(radius, [width, height]);
            let starts = corner.map(|[side, _, top]| [top[3][0], side[0][1]]);
            let want = [width, height].map(|side| reach(radius.into(), (side / 2.0).into()) as f32);
            let near =
                |starts: [f32; 2]| starts.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4);
            assert!(starts.is_some_and(near), "{radius}: {starts:?}, {want:?}");
        }
    }

    /// The published points (fits.md C1) with room on both sides: from
    /// 1.52866 radii along one edge to as far along the other, through the
    /// two joints, over the diagonal at 0.291505 of the radius (a circle at 0.292893).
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
        assert!((across_at(14.0, reaches, 0.631_49 * 14.0) - 0.074_91 * 14.0).abs() < 1e-5);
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
