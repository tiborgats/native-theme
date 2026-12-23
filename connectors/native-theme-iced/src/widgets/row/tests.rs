use super::*;

/// A side the view cuts moves out by the cut, at most by the line's width,
/// and a side the view shows whole stays, each of the four alone.
#[test]
fn a_cut_side_moves_out_by_the_cut_up_to_the_line() {
    let edges = |r: Rectangle| [r.x, r.y, r.x + r.width, r.y + r.height];
    let row = Rectangle {
        x: 10.0,
        y: 20.0,
        width: 100.0,
        height: 20.0,
    };
    let [left, top, right, bottom] = edges(row);
    let line = 1.0;
    for (cut, out) in [
        (0.0, 0.0),
        (0.0005, 0.0),
        (0.4, 0.4),
        (1.0, 1.0),
        (5.0, 1.0),
    ] {
        for side in 0..4 {
            let at = |of: usize, edge: f32, inwards: f32| {
                if side == of { edge + inwards } else { edge }
            };
            let (x, y) = (at(0, left, cut), at(1, top, cut));
            let shown = Rectangle {
                x,
                y,
                width: at(2, right, -cut) - x,
                height: at(3, bottom, -cut) - y,
            };
            let want = [
                at(0, left, cut - out),
                at(1, top, cut - out),
                at(2, right, out - cut),
                at(3, bottom, out - cut),
            ];
            let got = edges(past_the_cut(shown, row, line));
            assert!(
                got.iter()
                    .zip(want)
                    .all(|(got, want)| (got - want).abs() < 1e-3),
                "side {side} cut by {cut}: {got:?}, expected {want:?}"
            );
        }
    }
}

/// Below scale 1 two rows' parts (a stripe) never share a pixel: each is
/// cut to its own device span, as an item view clips each item's painting
/// to its rect (rule CHILD; review 29, S2). Rows 15 high at 0.75 meet on
/// device 11.25: pixel 11 lies in the second row's span alone, so it holds
/// the second's fill over 3/4 of it and the ground over the rest, nothing
/// of the first's.
#[test]
fn two_rows_parts_below_a_pixel_share_no_pixel() -> Mapped<()> {
    use iced::advanced::renderer::Headless as _;
    use iced_core::{Point, Size};
    use native_theme::{Color as ModelColor, Paint};
    let fitted = |color: ModelColor| -> Mapped<Fitted> {
        let mut part = PartStyle::default();
        part.fill = Paint::Solid(color);
        part.stated = PartStated::FILL;
        Fitted::of(&part, "test")
    };
    let first = fitted(ModelColor::new(1.0, 0.0, 0.0, 1.0))?;
    let second = fitted(ModelColor::new(0.0, 0.0, 1.0, 1.0))?;
    let scale = 0.75;
    let view = Rectangle::new(Point::ORIGIN, Size::new(400.0, 400.0));
    let mut renderer = crate::paint::tests::renderer();
    iced_core::Renderer::reset(&mut renderer, view);
    crate::scale::with_scale(Some(scale), || {
        let row = |y: f32| Rectangle::new(Point::new(0.0, y), Size::new(40.0, 15.0));
        first.paint(&mut renderer, row(0.0), view, view, 0.0);
        second.paint(&mut renderer, row(15.0), view, view, 0.0);
    });
    let physical = iced_core::Size::new(300, 300);
    let rgba = renderer.screenshot(physical, scale, Color::WHITE);
    let at = (11 * 300 + 10) * 4;
    let pixel = rgba.get(at..at + 3).map(<[u8]>::to_vec);
    let near = |got: u8, want: u8| got.abs_diff(want) <= 2;
    assert!(
        pixel.as_deref().is_some_and(
            |p| matches!(p, [r, g, b] if near(*r, 64) && near(*g, 64) && near(*b, 255))
        ),
        "{pixel:?}"
    );
    Ok(())
}
