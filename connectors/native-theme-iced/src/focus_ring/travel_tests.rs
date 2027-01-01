//! The edges of a ring on its way, `FocusIndicator::travel`.

use iced_core::{Color, Rectangle};
use native_theme::{FocusTravel, Preset, ThemeContext};

use super::turn::Indicator;
use super::{RingLook, ring_look_from};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// A field 100 wide and 30 high at 50, 50.
const FIELD: Rectangle = Rectangle {
    x: 50.0,
    y: 50.0,
    width: 100.0,
    height: 30.0,
};

/// How far outside [`FIELD`] the outer and the inner edge of `ring` lie at
/// the left and at the top, `None` where it draws no quad.
fn edges(ring: RingLook) -> Option<[f32; 4]> {
    let (quad, _) = ring.quad(FIELD)?;
    let width = quad.border.width;
    let (left, top) = (FIELD.x - quad.bounds.x, FIELD.y - quad.bounds.y);
    Some([left, left - width, top, top - width])
}

/// A ring 2 wide at the offset 1, 4 at the sides, whose edges begin 4 and 6
/// outside: at the share 0 a line of no width 6 further out, at a half 1 wide
/// with its inner edge 3 out of its place, and at 1 in its place; from 10 and
/// 0 outside, a wash that narrows onto it; from 0 and 6, where the inner edge
/// would pass the outer, a line of no width at the outer edge. Without the
/// travel read all lie in their place.
#[test]
fn a_rings_edges_come_in_by_its_share() -> TestResult {
    let ring = ring_look_from(Color::BLACK, 2.0, 1.0, 4.0, false).ok_or("no ring")?;
    for (travel, share, want) in [
        (Some((4.0, 6.0)), 0.0, [10.0, 10.0, 7.0, 7.0]),
        (Some((4.0, 6.0)), 0.5, [8.0, 7.0, 5.0, 4.0]),
        (Some((4.0, 6.0)), 1.0, [6.0, 4.0, 3.0, 1.0]),
        (Some((10.0, 0.0)), 0.5, [11.0, 4.0, 8.0, 1.0]),
        (Some((0.0, 6.0)), 0.0, [6.0, 6.0, 3.0, 3.0]),
        (None, 0.5, [6.0, 4.0, 3.0, 1.0]),
    ] {
        let ring = RingLook {
            offset_sides: Some(4.0),
            travel: travel.map(|(outer, inner)| FocusTravel::new(outer, inner)),
            ..ring
        };
        let got = edges(ring.at(share)).ok_or("no quad")?;
        assert!(
            got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-3),
            "{travel:?} at {share}: {got:?}, expected {want:?}"
        );
    }
    Ok(())
}

/// The theme's ring carries `focus_ring.travel`, and one that is no number
/// draws no ring, as an offset that is none. Unread the ring would come at its
/// place.
#[test]
fn the_themes_travel_is_the_rings() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let travel = Some(FocusTravel::new(4.0, 6.0));
    r.focus_ring.travel = travel;
    let ring = crate::ring_look(&r, 4.0)?.ok_or("no ring")?;
    assert_eq!(ring.travel, travel);
    r.focus_ring.travel = Some(FocusTravel::new(f32::NAN, 6.0));
    assert!(crate::ring_look(&r, 4.0)?.is_none());
    Ok(())
}
