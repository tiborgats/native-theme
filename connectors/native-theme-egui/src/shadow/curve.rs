//! The continuous corner (`CornerCurve::Continuous`): three cubics from the one side of the box to
//! the other, in radii from the box's corner, those published for Apple's `UIBezierPath` rounded
//! rectangle, which draw macOS 26's controls within 1 step of 255
//! (docs/todo_v0.8.3_correct-values-facts/fits.md C1). The curve is the same seen from either
//! side. Its shape for the shadows; [`crate::part_box()`] draws the box itself by the same numbers.

/// How far along a side the curve reaches, in radii, where the box has the room.
pub(crate) const REACH: f64 = 1.52866;

/// The outer cubics' two controls, along their side: the farther one from the corner first.
pub(crate) const OUTER: [f64; 2] = [1.08849, 0.86841];

/// The middle cubic's two controls: the distances of each from the two sides.
pub(crate) const MIDDLE: [f64; 2] = [0.37282, 0.16906];

/// Where the outer cubics meet the middle one: this far from the side the outer one runs along.
pub(crate) const NEAR: f64 = 0.07491;

/// As [`NEAR`], from the other side.
pub(crate) const FAR: f64 = 0.63149;

/// How far the curve and the circle of its radius lie apart at most, in radii, a little above it:
/// the curve lies up to 0.01380 inside the circle near its ends and 0.00196 outside it in the
/// middle (both cubics read at 2000 places).
pub(super) const GAP: f64 = 0.014;

/// How many chords stand for one cubic where a distance from the curve is measured
/// ([`CurvedCorner`]): at a radius of 60 pixels they lie within a hundredth of a pixel of it.
const CHORDS: u32 = 64;

/// How often [`meets`] halves: a place on the curve within 1e-7 of a radius.
const HALVINGS: u32 = 24;

/// How far from the box's corner the curve of `radius` starts along a side whose half is `half`
/// long: [`REACH`] radii, or the middle of the side where the box has less room, the radius kept
/// (fits.md C2); at least the radius.
pub(crate) fn reach(radius: f64, half: f64) -> f64 {
    if radius > 0.0 {
        half.max(radius).min(REACH * radius)
    } else {
        0.0
    }
}

/// How far from the vertical side the curve of `radius` lies at `depth` from the horizontal one,
/// where it starts `across` from the box's corner along the horizontal side and `down` along the
/// vertical one ([`reach`]); 0 at its end on the vertical side and past it.
pub(crate) fn across_at(radius: f64, [across, down]: [f64; 2], depth: f64) -> f64 {
    if !(radius > 0.0 && depth < down) {
        return 0.0;
    }
    let depth = depth.max(0.0) / radius;
    let [across, down] = [across / radius, down / radius];
    let [outer, inner] = OUTER;
    let [far, near] = MIDDLE;
    let at = if depth <= NEAR {
        // the depth of this cubic is NEAR·t³
        let t = (depth / NEAR).cbrt();
        cubic([across, outer, inner, FAR], t).min(across)
    } else if depth <= FAR {
        cubic([FAR, far, near, NEAR], meets([NEAR, near, far, FAR], depth))
    } else {
        let left = 1.0 - meets([FAR, inner, outer, down], depth);
        NEAR * left * left * left
    };
    at * radius
}

/// The cubic of one coordinate through `points`, its ends and its controls, at `t`.
fn cubic([from, a, b, to]: [f64; 4], t: f64) -> f64 {
    let u = 1.0 - t;
    u * u * u * from + 3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t * to
}

/// Where the cubic through `points`, whose first point lies before `at` and whose last does not,
/// comes to `at`, by halving.
fn meets(points: [f64; 4], at: f64) -> f64 {
    let (mut before, mut after) = (0.0, 1.0);
    for _ in 0..HALVINGS {
        let middle = 0.5 * (before + after);
        if cubic(points, middle) < at {
            before = middle;
        } else {
            after = middle;
        }
    }
    0.5 * (before + after)
}

/// One continuous corner of a box, to measure distances from: its places by their distances from
/// the vertical and the horizontal side.
pub(super) struct CurvedCorner {
    radius: f64,
    reaches: [f64; 2],
    points: Vec<(f64, f64)>,
}

impl CurvedCorner {
    /// The corner of `radius` that starts at `reaches` along the horizontal and the vertical side.
    pub(super) fn new(radius: f64, reaches: [f64; 2]) -> Self {
        let [across, down] = reaches.map(|reach| reach / radius);
        let [outer, inner] = OUTER;
        let [far, near] = MIDDLE;
        let cubics = [
            ([across, outer, inner, FAR], [0.0, 0.0, 0.0, NEAR]),
            ([FAR, far, near, NEAR], [NEAR, near, far, FAR]),
            ([NEAR, 0.0, 0.0, 0.0], [FAR, inner, outer, down]),
        ];
        let points = cubics
            .into_iter()
            .flat_map(|(x, y)| {
                (0..=CHORDS).map(move |i| {
                    let t = f64::from(i) / f64::from(CHORDS);
                    // in a small box the first control lies past the held start: not back over it
                    let (x, y) = (cubic(x, t).min(across), cubic(y, t).min(down));
                    (x * radius, y * radius)
                })
            })
            .collect();
        Self {
            radius,
            reaches,
            points,
        }
    }

    /// The signed distance from the curve, positive outside the box, of the place `x` from the
    /// vertical side and `y` from the horizontal one, both inwards; `None` past the curve's ends,
    /// where the box's own sides are nearest.
    pub(super) fn distance(&self, x: f64, y: f64) -> Option<f64> {
        let [across, down] = self.reaches;
        if x >= across || y >= down {
            return None;
        }
        let mut nearest = f64::INFINITY;
        for pair in self.points.windows(2) {
            let [(ax, ay), (bx, by)] = *pair else {
                continue;
            };
            let (along_x, along_y) = (bx - ax, by - ay);
            let length = along_x * along_x + along_y * along_y;
            let t = if length > 0.0 {
                (((x - ax) * along_x + (y - ay) * along_y) / length).clamp(0.0, 1.0)
            } else {
                0.0
            };
            nearest = nearest.min((x - ax - t * along_x).hypot(y - ay - t * along_y));
        }
        let inside = y >= 0.0 && x >= across_at(self.radius, self.reaches, y);
        Some(if inside { -nearest } else { nearest })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C1's formula with room on both sides: from 1.52866 radii along the one side to as far along
    /// the other, through the two joints, over the diagonal at 0.291505 of the radius (a circle:
    /// 0.292893).
    #[test]
    fn a_corner_with_room_runs_through_the_published_points() {
        let r = 16.0;
        let all = [reach(r, 100.0), reach(r, 100.0)];
        assert_eq!(all, [REACH * r, REACH * r]);
        for (depth, across) in [
            (0.0, REACH * r),
            (NEAR * r, FAR * r),
            (0.291505 * r, 0.291505 * r),
            (FAR * r, NEAR * r),
            (REACH * r, 0.0),
        ] {
            let found = across_at(r, all, depth);
            assert!((found - across).abs() < 1e-3, "{depth}: {found}, {across}");
        }
    }

    /// C2: a push button's corner of 14 in a height of 28 keeps its radius and starts at the middle
    /// of the side.
    #[test]
    fn a_small_box_starts_the_curve_at_the_middle_of_its_side() {
        assert_eq!(reach(14.0, 14.0), 14.0);
        assert_eq!(reach(14.0, 40.0), REACH * 14.0);
        let reaches = [reach(14.0, 40.0), reach(14.0, 14.0)];
        assert!((across_at(14.0, reaches, FAR * 14.0) - NEAR * 14.0).abs() < 1e-4);
        assert_eq!(across_at(14.0, reaches, 14.0), 0.0);
    }

    /// A place's distance from the curve has the sign of its side of it and is that from the
    /// circle within [`GAP`]: a shadow's pixels are told from its part's by it.
    #[test]
    fn a_distance_from_the_curve_is_the_circles_within_the_gap() {
        let r = 20.0;
        let corner = CurvedCorner::new(r, [REACH * r, REACH * r]);
        let mut widest = 0.0_f64;
        for i in -4..20 {
            for j in -4..20 {
                let (x, y) = (f64::from(i) + 0.5, f64::from(j) + 0.5);
                let circle = (r - x).hypot(r - y) - r;
                let Some(found) = corner.distance(x, y) else {
                    continue;
                };
                // a place past the circle's corner square is nearest to a side, not to the circle
                if x < r && y < r && circle.abs() < 3.0 {
                    widest = widest.max((found - circle).abs());
                    assert!((found - circle).abs() <= GAP * r + 0.01, "{x}, {y}");
                }
            }
        }
        assert!(widest > 0.005 * r, "the curve is not the circle: {widest}");
    }
}
