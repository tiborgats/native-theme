use std::cell::RefCell;
use std::rc::Rc;

use iced_core::{Event, Point, Size, Vector, mouse};
use iced_widget::pane_grid::{self, Axis, DragEvent};

use crate::widgets::drop_down::tests::send;
use crate::widgets::text_field::tests::{TestResult, Window, kde};

/// What a press on the first pane's title of two side by side, a move by
/// `by` onto the second and a release there do to the pane, on kde-breeze
/// with the drag
/// threshold `threshold`: the drag events the grid published, by name.
fn drag(threshold: Option<f32>, by: Vector) -> Result<Vec<&'static str>, String> {
    let mut r = kde();
    r.timings.drag_threshold_px = threshold;
    let (mut state, first) = pane_grid::State::new(0);
    state.split(Axis::Vertical, first, 1).ok_or("no split")?;
    let log = Rc::new(RefCell::new(Vec::new()));
    let told = Rc::clone(&log);
    let grid = iced_widget::PaneGrid::new(&state, |_, _, _| {
        pane_grid::Content::new(iced_widget::Space::new()).title_bar(pane_grid::TitleBar::new(
            iced_widget::Space::new().height(20),
        ))
    })
    .width(400)
    .height(200)
    .on_drag(move |event| {
        told.borrow_mut().push(match event {
            DragEvent::Picked { .. } => "picked",
            DragEvent::Dropped { .. } => "dropped",
            DragEvent::Canceled { .. } => "canceled",
        });
    });
    let element = crate::widgets::pane_grid_lines(&r, grid).map_err(|e| format!("{e:?}"))?;
    let mut window = Window::new(element, Size::new(400.0, 200.0))?;
    // 5 left of the first pane's right edge, so that every move here ends
    // over the second pane: a pane dropped on itself is cancelled.
    let press = Point::new(195.0, 10.0);
    let to = press + by;
    for (event, at) in [
        (mouse::Event::ButtonPressed(mouse::Button::Left), press),
        (mouse::Event::CursorMoved { position: to }, to),
        (mouse::Event::ButtonReleased(mouse::Button::Left), to),
    ] {
        let _ = send(
            &mut window,
            Event::Mouse(event),
            mouse::Cursor::Available(at),
        );
    }
    let events = log.borrow().clone();
    Ok(events)
}

/// K565, K566: KDE drags once |dx| + |dy| from the press passes the
/// theme's threshold. At 20, a move by (8, 8), 16 by KDE's count and 11.3
/// in a straight line, past iced's own 10, drops nothing; by (11, 10), 21,
/// the pane is dropped. Where the theme states none, iced's own 10 holds:
/// (8, 8) drops. At kde-breeze's 10, (6, 6), which KDE drags, is still
/// within iced's 10 (8.49): the limit the README names.
#[test]
fn a_pane_drags_past_the_themes_threshold() -> TestResult {
    let cases: [(Option<f32>, [f32; 2], [&str; 2]); 4] = [
        (Some(20.0), [8.0, 8.0], ["picked", "canceled"]),
        (Some(20.0), [11.0, 10.0], ["picked", "dropped"]),
        (None, [8.0, 8.0], ["picked", "dropped"]),
        (Some(10.0), [6.0, 6.0], ["picked", "canceled"]),
    ];
    for (threshold, [x, y], want) in cases {
        let events = drag(threshold, Vector::new(x, y))?;
        assert_eq!(events, want, "{threshold:?}: by ({x}, {y})");
    }
    Ok(())
}

/// Review 38, minor 3: a press on the first pane's title whose release
/// never comes leaves no drag waiting at its place: the next press, on the
/// second pane's title, picks the second pane where it goes down, and a
/// move past the threshold onto the first drops the second there.
#[test]
fn a_press_after_a_lost_release_starts_anew() -> TestResult {
    let r = kde();
    let (mut state, first) = pane_grid::State::new(0);
    state.split(Axis::Vertical, first, 1).ok_or("no split")?;
    let log = Rc::new(RefCell::new(Vec::new()));
    let told = Rc::clone(&log);
    let grid = iced_widget::PaneGrid::new(&state, |_, _, _| {
        pane_grid::Content::new(iced_widget::Space::new()).title_bar(pane_grid::TitleBar::new(
            iced_widget::Space::new().height(20),
        ))
    })
    .width(400)
    .height(200)
    .on_drag(move |event| {
        let which = |pane| if pane == first { "first" } else { "second" };
        told.borrow_mut().push(match event {
            DragEvent::Picked { pane } => format!("picked {}", which(pane)),
            DragEvent::Dropped { pane, .. } => format!("dropped {}", which(pane)),
            DragEvent::Canceled { pane } => format!("canceled {}", which(pane)),
        });
    });
    let element = crate::widgets::pane_grid_lines(&r, grid).map_err(|e| format!("{e:?}"))?;
    let mut window = Window::new(element, Size::new(400.0, 200.0))?;
    let (lost, press, to) = (
        Point::new(100.0, 10.0),
        Point::new(300.0, 10.0),
        Point::new(100.0, 100.0),
    );
    for (event, at) in [
        (mouse::Event::ButtonPressed(mouse::Button::Left), lost),
        (mouse::Event::ButtonPressed(mouse::Button::Left), press),
        (mouse::Event::CursorMoved { position: to }, to),
        (mouse::Event::ButtonReleased(mouse::Button::Left), to),
    ] {
        let _ = send(
            &mut window,
            Event::Mouse(event),
            mouse::Cursor::Available(at),
        );
    }
    let events = log.borrow().clone();
    assert_eq!(
        events.last().map(String::as_str),
        Some("dropped second"),
        "{events:?}"
    );
    Ok(())
}
