//! A menu's rows and a bar's titles go along `menu.item`'s and
//! `menu_bar.item`'s transitions.

use native_theme::{MenuBarRule, MenuRule, PartPatch};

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

/// `part` with a transition of 100 hours: where the pointer moves in an open
/// menu `iced_aw` hands the rows and the titles a frame at the time it reads
/// itself, beside which the test's own frames lie hours ahead.
fn slowly(part: PartPatch) -> PartPatch {
    part.transition(Some(native_theme::Transition {
        duration_ms: 100 * 3_600_000,
        delay_ms: 0,
        timing: native_theme::Timing::Linear,
    }))
}

/// `hours` after `start`.
fn hours_after(start: Instant, hours: u64) -> Instant {
    start + Duration::from_secs(3600 * hours)
}

/// A row the pointer comes onto goes from white to red over its transition.
/// At once, it is red at the first frame.
#[test]
fn a_row_goes_along_its_transition() -> TestResult {
    let r = reddened(
        Preset::Adwaita,
        WidgetState::HOVER,
        |patch, states, part| patch.menu(MenuRule::new().states(states).item(slowly(part))),
    );
    let (mut window, _, menu) = opened(&r)?;
    let row = *menu.rows.first().ok_or("no row")?;
    // Above the row's text.
    let point = Point::new(row.center_x(), row.y + 4.0);
    let start = Instant::now();
    let over = at(row.center());
    for (hours, cursor, share) in [
        (0, mouse::Cursor::Unavailable, 0.0),
        (0, over, 0.0),
        (50, over, 0.5),
        (200, over, 1.0),
    ] {
        let shown = pixel_at(&mut window, hours_after(start, hours), cursor, point)?;
        assert_between(shown, WHITE, RED, share, &format!("{hours} hours"));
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
        |patch, states, part| patch.menu(MenuRule::new().states(states).item(slowly(part))),
    );
    // A context menu, which has no title on its way.
    let mut window = context_window(&r)?;
    right_click(&mut window, Point::new(100.0, 80.0));
    let (_, rows) = context_open(&mut window).ok_or("not open")?;
    // On the separator GTK's first row stays the current one, lit.
    let between = rows.get(2).ok_or("no separator")?.center();
    let row = rows.get(1).ok_or("no second row")?.center();
    let start = Instant::now();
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
    let gone = 200 * 3_600_000;
    assert_eq!(frame(gone, row), window::RedrawRequest::Wait);
    Ok(())
}

/// A title whose menu opened asks for the frames of its way with the pointer
/// in the menu, where `iced_aw` drops what a title asks for. Dropped, it
/// stands at the first frame of its way until something else is drawn.
#[test]
fn a_title_moves_on_under_its_open_menu() -> TestResult {
    let r = reddened(Preset::Adwaita, WidgetState::OPEN, |patch, states, part| {
        patch.menu_bar(MenuBarRule::new().states(states).item(slowly(part)))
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
/// red, and one whose menu opens from white to red, each over its transition.
/// At once, each is red at the first frame.
#[test]
fn a_title_goes_along_its_transition() -> TestResult {
    let r = reddened(
        Preset::Adwaita,
        WidgetState::HOVER,
        |patch, states, part| patch.menu_bar(MenuBarRule::new().states(states).item(slowly(part))),
    );
    let mut window = bar_of(&r, file_rows(&r))?;
    let file = *titles(&window).first().ok_or("no title")?;
    // Beside the title's text.
    let point = Point::new(file.x + 3.0, file.center_y());
    let start = Instant::now();
    let over = at(file.center());
    let rest = pixel_at(&mut window, start, mouse::Cursor::Unavailable, point)?;
    for (hours, share) in [(0, 0.0), (50, 0.5), (200, 1.0)] {
        let shown = pixel_at(&mut window, hours_after(start, hours), over, point)?;
        assert_between(shown, rest, RED, share, &format!("hovered, {hours} hours"));
    }

    // Under an open menu a title has `iced_aw`'s own frames alone, at the
    // time it reads: at once after the click next to nothing of 100 hours is
    // gone, and all of 1 ms once the clock has gone on by more.
    for (slow, end) in [(true, WHITE), (false, RED)] {
        let r = reddened(Preset::Adwaita, WidgetState::OPEN, |patch, states, part| {
            let part = if slow {
                slowly(part)
            } else {
                part.transition(Some(native_theme::Transition {
                    duration_ms: 1,
                    delay_ms: 0,
                    timing: native_theme::Timing::Linear,
                }))
            };
            patch.menu_bar(MenuBarRule::new().states(states).item(part))
        });
        let (mut window, _, _) = opened(&r)?;
        let _ = pixel_at(&mut window, Instant::now(), over, point)?;
        std::thread::sleep(Duration::from_millis(5));
        let shown = pixel_at(&mut window, Instant::now(), over, point)?;
        assert_between(shown, WHITE, end, 1.0, &format!("open, slow: {slow}"));
    }
    Ok(())
}
