//! The box of a ring from its two offsets, `offset` and `offset_sides`.

use iced_core::border::Radius;
use iced_core::{Color, Point, Rectangle, Size};
use native_theme::{FocusIndicator, FocusKind, Preset, Stroke, ThemeContext};

use crate::ring_look;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The control of W-51, 120 by 32 at (124, 143).
fn control() -> Rectangle {
    Rectangle::new(Point::new(124.0, 143.0), Size::new(120.0, 32.0))
}

/// A ring 2 wide at `offset`, a second one 1 wide inside it, `offset_sides`
/// at the left and right edges.
fn ring(offset: f32, offset_sides: Option<f32>) -> FocusIndicator {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, native_theme::Color::rgb(1.0, 0.0, 0.0)),
        Stroke::uniform(1.0, native_theme::Color::rgb(0.0, 1.0, 0.0)),
        offset,
        None,
        None,
    );
    ring.offset_sides = offset_sides;
    ring
}

/// The boxes of the ring `f` and of the second one inside it round a control
/// of corner radius 4, and the two's radii.
fn boxes(f: FocusIndicator) -> Result<[(Rectangle, Radius); 2], Box<dyn std::error::Error>> {
    let mut r = native_theme::Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    r.focus_ring = f;
    let look = ring_look(&r, 4.0)?.ok_or("no ring")?;
    let (outer, fill) = look.quad(control()).ok_or("no outer ring")?;
    let (inner, _) = look.inner_quad(control()).ok_or("no inner ring")?;
    assert_eq!(fill, iced_core::Background::Color(Color::TRANSPARENT));
    Ok([outer, inner].map(|quad| (quad.bounds, quad.border.radius)))
}

/// WinUI's ring round a whole check box (W-51): 134 by 38 at (117, 140), 7
/// out at the sides and 3 above and below, its inner edge 5 and 1 out, where
/// the second ring begins; its corners concentric by `offset`. Without
/// `offset_sides` read the ring would be 126 wide, 3 out at the sides.
#[test]
fn a_ring_lies_at_its_two_offsets() -> TestResult {
    let [(outer, outer_radius), (inner, inner_radius)] = boxes(ring(1.0, Some(5.0)))?;
    assert_eq!(
        outer,
        Rectangle::new(Point::new(117.0, 140.0), Size::new(134.0, 38.0))
    );
    assert_eq!(
        inner,
        Rectangle::new(Point::new(119.0, 142.0), Size::new(130.0, 34.0))
    );
    assert_eq!(outer_radius, Radius::from(7.0));
    assert_eq!(inner_radius, Radius::from(5.0));
    Ok(())
}

/// A ring with no `offset_sides` lies `offset` out at all four edges, as one
/// that states the same there.
#[test]
fn a_ring_of_one_offset_lies_there_all_round() -> TestResult {
    let one = boxes(ring(1.0, None))?;
    assert_eq!(one, boxes(ring(1.0, Some(1.0)))?);
    let [(outer, _), _] = one;
    assert_eq!(
        outer,
        Rectangle::new(Point::new(121.0, 140.0), Size::new(126.0, 38.0))
    );
    Ok(())
}

/// An offset at the sides that is no number draws no ring, as `offset` so:
/// without the check its box would have no size.
#[test]
fn a_side_offset_that_is_no_number_draws_no_ring() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    for sides in [f32::NAN, f32::INFINITY] {
        r.focus_ring = ring(1.0, Some(sides));
        assert_eq!(ring_look(&r, 4.0)?, None, "{sides}");
    }
    Ok(())
}
