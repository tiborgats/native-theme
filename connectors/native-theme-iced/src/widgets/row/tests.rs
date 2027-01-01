use super::*;

/// A highlight on its way to a row that draws none goes in its own box and
/// its own corners, fainter; one on its way to a row that draws one takes
/// that one's box at once. Without the code the going one is square and as
/// wide as the row.
#[test]
fn a_highlight_goes_in_its_own_shape() -> Mapped<()> {
    use iced_core::time::{Duration, Instant};
    use native_theme::{Corners, Edges, Paint, Preset, Theme, ThemeContext, Timing, Transition};

    use crate::fade::ShownPart;

    let hover = WidgetState::HOVER;
    let selected = WidgetState::SELECTED;
    let part = |state: WidgetState| {
        let mut part = PartStyle::default();
        part.transition = Some(Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing: Timing::Linear,
        });
        part.stated = PartStated::TRANSITION;
        if state == WidgetState::NONE {
            return part;
        }
        let side = if state == hover { 4.0 } else { 2.0 };
        part.fill = Paint::Solid(native_theme::Color::rgb(1.0, 0.0, 0.0));
        part.corners = Corners::uniform(6.0);
        part.margin = Edges::all(side);
        part.stated |= PartStated::FILL
            | PartStated::CORNERS
            | PartStated::MARGIN_TOP
            | PartStated::MARGIN_RIGHT
            | PartStated::MARGIN_BOTTOM
            | PartStated::MARGIN_LEFT;
        part
    };
    let states = [WidgetState::NONE, hover, selected];
    let [rest, lit, chosen] = states.map(|state| RowLook::of(&part(state), "test", None));
    let rows = [rest?, lit?, chosen?];
    let row = |state: WidgetState| {
        let [rest, lit, chosen] = &rows;
        Some(if state == hover {
            lit
        } else if state == selected {
            chosen
        } else {
            rest
        })
    };
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let homes = ("test.transition", "test.fades");
    let Some(moves) = RowMoves::of(&r, homes, &states, part, row) else {
        panic!("no motion");
    };
    let start = Instant::now();
    let whole = Rectangle::new(iced_core::Point::ORIGIN, iced_core::Size::new(100.0, 30.0));
    for (to, side, alpha) in [(WidgetState::NONE, 4.0, 0.5), (selected, 2.0, 1.0)] {
        let mut fades = PartFades::default();
        for (ms, state) in [(0, hover), (100, to), (150, to)] {
            let shown = ShownPart {
                index: 0,
                state,
                moves: Some(moves.moves()),
            };
            let now = start + Duration::from_millis(ms);
            let _ = fades.frame(WidgetState::NONE, [shown], now);
        }
        let own = row(to).unwrap_or(&rows[0]);
        let Some(way) = moves.between(&fades, (0, to), own, row) else {
            panic!("{to:?}: not on its way");
        };
        assert_eq!(way.highlight().radius(), 6.0, "{to:?}");
        assert!(way.corners, "{to:?}");
        assert_eq!(way.highlight_box(whole).x, side, "{to:?}");
        let fill = way.highlight().fill().map(|fill| fill.a);
        assert!(fill.is_some_and(|a| (a - alpha).abs() < 1e-3), "{fill:?}");
    }
    Ok(())
}

/// A bar 6 across and 100 long whose own corners are 2, in a frame of
/// corners of 10: the part drawn on the roomier rectangle, the strip of 2 on
/// the bar's other side, and what the strip is drawn on, shortened by 2 at
/// each end in a corner, where the arc is `10 - sqrt(10² - 6²)` deep.
#[test]
fn a_bars_far_strip_goes_on_from_the_frames_arc() {
    let rect = |[x, y, width, height]: [f32; 4]| Rectangle {
        x,
        y,
        width,
        height,
    };
    let right = [94.0, 0.0, 6.0, 100.0];
    let left = [0.0, 0.0, 6.0, 100.0];
    let bottom = [0.0, 94.0, 100.0, 6.0];
    for (what, bounds, needed, radii, want) in [
        (
            "right, both ends",
            right,
            [0.0, 10.0, 10.0, 0.0],
            [2.0, 10.0, 10.0, 2.0],
            Some([
                [96.0, 0.0, 4.0, 100.0],
                [94.0, 0.0, 2.0, 100.0],
                [94.0, 2.0, 6.0, 96.0],
            ]),
        ),
        (
            "left, its top",
            left,
            [10.0, 0.0, 0.0, 0.0],
            [10.0, 2.0, 2.0, 2.0],
            Some([
                [0.0, 0.0, 4.0, 100.0],
                [4.0, 0.0, 2.0, 100.0],
                [0.0, 2.0, 6.0, 98.0],
            ]),
        ),
        (
            "bottom, both ends",
            bottom,
            [0.0, 0.0, 10.0, 10.0],
            [2.0, 2.0, 10.0, 10.0],
            Some([
                [0.0, 96.0, 100.0, 4.0],
                [0.0, 94.0, 100.0, 2.0],
                [2.0, 94.0, 96.0, 6.0],
            ]),
        ),
        (
            "bottom, its left end",
            bottom,
            [0.0, 0.0, 0.0, 10.0],
            [2.0, 2.0, 2.0, 10.0],
            Some([
                [0.0, 96.0, 100.0, 4.0],
                [0.0, 94.0, 100.0, 2.0],
                [2.0, 94.0, 98.0, 6.0],
            ]),
        ),
        (
            "right, square of its own",
            right,
            [0.0, 10.0, 10.0, 0.0],
            [0.0, 10.0, 10.0, 0.0],
            None,
        ),
        (
            "right, shorter than the corner is wide",
            [94.0, 0.0, 6.0, 12.0],
            [0.0, 10.0, 0.0, 0.0],
            [2.0, 10.0, 2.0, 2.0],
            None,
        ),
    ] {
        let bounds = rect(bounds);
        let got =
            roomier(bounds, needed).and_then(|roomier| far_strip(bounds, roomier, needed, radii));
        assert_eq!(got, want.map(|parts| parts.map(rect)), "{what}");
    }
}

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
/// to its rect (rule CHILD; review 29, S2), and each device row is wholly
/// the row's that holds its centre, a centre on the edge the upper row's
/// (probe Q6, K508). Rows 15 high at 0.75 meet on device 11.25: pixel 11
/// is wholly the second's fill; rows 30 high at 0.75 meet on 22.5: pixel
/// 22 is wholly the first's; rows 32 high at 0.6 meet on 19.2: pixel 19 is
/// wholly the second's. The same where the second row is a table's
/// selected cell, its highlight drawn as a cell's ([`paint_cell`]).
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
    // A table's selected cell: its highlight, drawn as a cell's.
    let selected = {
        let mut part = PartStyle::default();
        part.fill = Paint::Solid(ModelColor::new(0.0, 0.0, 1.0, 1.0));
        part.stated = PartStated::FILL;
        RowLook::of(&part, "test", None)?
    };
    let view = Rectangle::new(Point::ORIGIN, Size::new(400.0, 400.0));
    let red = [255, 0, 0];
    let blue = [0, 0, 255];
    for highlight in [false, true] {
        for (scale, high, pixels) in [
            (0.75, 15.0, vec![(10, red), (11, blue)]),
            (0.75, 30.0, vec![(22, red), (23, blue)]),
            (0.6, 32.0, vec![(18, red), (19, blue)]),
        ] {
            let mut renderer = crate::paint::tests::renderer();
            iced_core::Renderer::reset(&mut renderer, view);
            crate::scale::with_qt_scale(Some(scale), || {
                let row = |y: f32| Rectangle::new(Point::new(0.0, y), Size::new(40.0, high));
                first.paint(&mut renderer, row(0.0), view, view, 0.0);
                if highlight {
                    paint_cell(&mut renderer, row(high), view, view, 0.0, &selected);
                } else {
                    second.paint(&mut renderer, row(high), view, view, 0.0);
                }
            });
            let physical = iced_core::Size::new(300, 300);
            let rgba = renderer.screenshot(physical, scale, Color::WHITE);
            for (y, want) in pixels {
                let at = (y * 300 + 10) * 4;
                let pixel = rgba.get(at..at + 3).map(<[u8]>::to_vec);
                assert_eq!(
                    pixel.as_deref(),
                    Some(&want[..]),
                    "{scale}, {high}, highlight {highlight}: row {y}"
                );
            }
        }
    }
    Ok(())
}
