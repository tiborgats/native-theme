//! The continuous corner (`CornerCurve::Continuous`), which gpui's quad does
//! not draw: a path of our own.

/// How far along an edge the corner's curve reaches, in radii, where the
/// box has the room: the coefficients here and in [`corner`] are those
/// published for Apple's `UIBezierPath` rounded rectangle, which macOS 26's
/// controls are drawn by (fits.md C1).
const REACH: f32 = 1.528_66;

/// The curve of a corner of `radius`, above 0, in a box whose half sides are
/// `across` and `down`: three cubics, the ends and the control points in
/// order, from its end on the top or bottom edge to its end on the left or
/// right one, each as its distances from the box's corner along the two
/// edges, across and down. In a box too small for its reach the curve starts
/// at the middle of the side and the radius stays (fits.md C1).
pub(super) fn corner(radius: f32, across: f32, down: f32) -> [[f32; 2]; 10] {
    let reach = |half: f32| REACH.min(half / radius);
    [
        [reach(across), 0.0],
        [1.088_49, 0.0],
        [0.868_41, 0.0],
        [0.631_49, 0.074_91],
        [0.372_82, 0.169_06],
        [0.169_06, 0.372_82],
        [0.074_91, 0.631_49],
        [0.0, 0.868_41],
        [0.0, 1.088_49],
        [0.0, reach(down)],
    ]
    .map(|at| at.map(|radii| radii * radius))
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
    /// radius, its curve starting at the middle of the side.
    #[test]
    fn in_a_small_box_the_curve_starts_at_the_middle_of_the_side() {
        let points = corner(14.0, 40.0, 14.0);
        assert_eq!(points[0], [1.528_66 * 14.0, 0.0]);
        assert_eq!(points[9], [0.0, 14.0]);
        assert_eq!(points[3], [0.631_49 * 14.0, 0.074_91 * 14.0]);
    }
}
