//! A menu's rows and a bar's titles go along `menu.item`'s and
//! `menu_bar.item`'s transitions.

use native_theme::{MenuBarRule, MenuRule};

use super::*;
use crate::widgets::text_field::tests::{assert_between, reddened};

const WHITE: [u8; 3] = [255; 3];
const RED: [u8; 3] = [255, 0, 0];

/// The colour at `point` in the frame at `now`, the pointer at `cursor`.
fn pixel_at(
    window: &mut Window<'_>,
    now: Instant,
    cursor: mouse::Cursor,
    point: Point,
) -> Result<[u8; 3], &'static str> {
    if let Some(position) = cursor.position() {
        let moved = Event::Mouse(mouse::Event::CursorMoved { position });
        let _ = send(window, moved, cursor);
    }
    let redraw = Event::Window(window::Event::RedrawRequested(now));
    let _ = send(window, redraw, cursor);
    let shot = shot(window, cursor);
    (window.pixel(&shot, 1.0, point.x as u32, point.y as u32)).ok_or("no pixel")
}

/// A row the pointer comes onto goes from white to red over 100 ms. At once,
/// it is red at the first frame.
#[test]
fn a_row_goes_along_its_transition() -> TestResult {
    let r = reddened(
        Preset::Adwaita,
        WidgetState::HOVER,
        |patch, states, part| patch.menu(MenuRule::new().states(states).item(part)),
    );
    let (mut window, _, menu) = opened(&r)?;
    let row = *menu.rows.first().ok_or("no row")?;
    // Above the row's text.
    let point = Point::new(row.center_x(), row.y + 4.0);
    let start = Instant::now() + Duration::from_secs(1);
    let over = at(row.center());
    for (ms, cursor, share) in [
        (0, mouse::Cursor::Unavailable, 0.0),
        (1000, over, 0.0),
        (1050, over, 0.5),
        (1200, over, 1.0),
    ] {
        let now = start + Duration::from_millis(ms);
        let shown = pixel_at(&mut window, now, cursor, point)?;
        assert_between(shown, WHITE, RED, share, &format!("{ms}"));
    }
    Ok(())
}

/// A redraw of an open menu whose rows stay as they are, as an application's
/// tick brings it, asks for no frame, and the next one, before which the
/// pointer came onto a row, asks for another: the row is on its way. Where a
/// row learns its state only as it is drawn, the tick asks for a frame, or
/// the row under the pointer stands unlit with none to come.
#[test]
fn a_row_lit_after_a_tick_asks_for_its_frames() -> TestResult {
    let r = reddened(
        Preset::Adwaita,
        WidgetState::HOVER,
        |patch, states, part| patch.menu(MenuRule::new().states(states).item(part)),
    );
    // A context menu, which has no title on its way.
    let mut window = context_window(&r)?;
    right_click(&mut window, Point::new(100.0, 80.0));
    let (_, rows) = context_open(&mut window).ok_or("not open")?;
    // The separator, under which no row is lit.
    let between = rows.get(2).ok_or("no separator")?.center();
    let row = rows.first().ok_or("no row")?.center();
    let start = Instant::now() + Duration::from_secs(1);
    let mut frame = |ms, point| {
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: point });
        let _ = send(&mut window, moved, at(point));
        let redraw = Event::Window(window::Event::RedrawRequested(
            start + Duration::from_millis(ms),
        ));
        let asked = wakes(&mut window, &redraw, at(point));
        let _ = shot(&mut window, at(point));
        asked
    };
    let _ = frame(0, between);
    for tick in [16, 1000] {
        assert_eq!(frame(tick, between), window::RedrawRequest::Wait, "{tick}");
    }
    assert_eq!(frame(1016, row), window::RedrawRequest::NextFrame);
    assert_eq!(frame(1200, row), window::RedrawRequest::Wait);
    Ok(())
}

/// A title whose menu opened asks for the frames of its way with the pointer
/// in the menu, where `iced_aw` drops what a title asks for. Dropped, it
/// stands at the first frame of its way until something else is drawn.
#[test]
fn a_title_moves_on_under_its_open_menu() -> TestResult {
    // So long that the test ends on the way, `iced_aw` taking the time itself.
    let r = reddened(Preset::Adwaita, WidgetState::OPEN, |patch, states, part| {
        let hour = native_theme::Transition {
            duration_ms: 3_600_000,
            delay_ms: 0,
            timing: native_theme::Timing::Linear,
        };
        let part = part.transition(Some(hour));
        patch.menu_bar(MenuBarRule::new().states(states).item(part))
    });
    let mut window = bar_of(&r, file_rows(&r))?;
    let redraw = || Event::Window(window::Event::RedrawRequested(Instant::now()));
    let _ = send(&mut window, redraw(), mouse::Cursor::Unavailable);
    let file = *titles(&window).first().ok_or("no title")?;
    let _ = click(&mut window, file.center());
    let menu = open(&mut window);
    let rows = &menu.first().ok_or("no menu")?.rows;
    let between = rows.get(2).ok_or("no separator")?.center();
    let asked = wakes(&mut window, &redraw(), at(between));
    assert_eq!(asked, window::RedrawRequest::NextFrame);
    Ok(())
}

/// A bar's title the pointer comes onto goes from the bar's own colour to
/// red, and one whose menu opens from white to red, each over 100 ms. At
/// once, each is red at the first frame.
#[test]
fn a_title_goes_along_its_transition() -> TestResult {
    let of = |state| {
        reddened(Preset::Adwaita, state, |patch, states, part| {
            patch.menu_bar(MenuBarRule::new().states(states).item(part))
        })
    };
    let r = of(WidgetState::HOVER);
    let mut window = bar_of(&r, file_rows(&r))?;
    let file = *titles(&window).first().ok_or("no title")?;
    // Beside the title's text.
    let point = Point::new(file.x + 3.0, file.center_y());
    let start = Instant::now() + Duration::from_secs(1);
    let after = |ms| start + Duration::from_millis(ms);
    let over = at(file.center());
    let rest = pixel_at(&mut window, after(0), mouse::Cursor::Unavailable, point)?;
    for (ms, share) in [(1000, 0.0), (1050, 0.5), (1200, 1.0)] {
        let shown = pixel_at(&mut window, after(ms), over, point)?;
        assert_between(shown, rest, RED, share, &format!("hovered, {ms}"));
    }

    let r = of(WidgetState::OPEN);
    let (mut window, _, _) = opened(&r)?;
    let start = Instant::now() + Duration::from_secs(1);
    for (ms, share) in [(0, 0.0), (50, 0.5), (200, 1.0)] {
        let now = start + Duration::from_millis(ms);
        let shown = pixel_at(&mut window, now, over, point)?;
        assert_between(shown, WHITE, RED, share, &format!("open, {ms}"));
    }
    Ok(())
}
