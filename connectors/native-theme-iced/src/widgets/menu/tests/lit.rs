//! A submenu's row under the pointer in GTK's menus, whose theme states how
//! long it waits or not.

use iced_core::keyboard::key::Named;
use iced_core::time::{Duration, Instant};
use native_theme::{MenuInteraction, MnemonicUnderline};

use super::*;

/// kde-breeze with GTK's menus, whose submenu opens `wait` ms after the
/// pointer came and closes at once.
fn ruled(wait: Option<u32>) -> ResolvedTheme {
    let mut r = in_mode(kde(), Some(MnemonicUnderline::NoMnemonics));
    r.menu.interaction = Some(MenuInteraction::GtkPopoverMenu);
    r.timings.menu_hover_open_ms = wait;
    r.timings.menu_hover_close_ms = None;
    r
}

/// The bar's File menu or a context menu open, of New, Recent with One, and
/// Old with Two: the window and the rows' middles.
fn opened(
    r: &ResolvedTheme,
    in_bar: bool,
) -> Result<(Window<'static>, [Point; 3]), Box<dyn std::error::Error>> {
    let row = |label: &str| Entry::new(r, label).on_press_maybe(Some(()));
    let rows = vec![
        row("New"),
        Entry::new(r, "Recent").submenu(vec![row("One")]),
        Entry::new(r, "Old").submenu(vec![row("Two")]),
    ];
    let mut window = if in_bar {
        let mut window = bar_of(r, rows)?;
        let file = titles(&window).first().ok_or("no File")?.center();
        let _ = click(&mut window, file);
        window
    } else {
        let mut window = context_window_of(r, rows)?;
        right_click(&mut window, Point::new(100.0, 80.0));
        window
    };
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    let rows = if in_bar {
        open(&mut window).into_iter().next().map(|menu| menu.rows)
    } else {
        context_open(&mut window).map(|(_, rows)| rows)
    };
    match rows.as_deref() {
        Some([new, recent, old]) => Ok((window, [new, recent, old].map(Rectangle::center))),
        _ => Err("not three rows".into()),
    }
}

/// How many menus are open `after` ms after `start`, the pointer at `point`.
pub(super) fn menus(
    window: &mut Window<'_>,
    in_bar: bool,
    (start, after): (Instant, u64),
    point: Point,
) -> usize {
    let now = start + Duration::from_millis(after);
    let _ = send(
        window,
        Event::Window(window::Event::RedrawRequested(now)),
        at(point),
    );
    let _ = shot(window, at(point));
    if in_bar {
        open(window).len()
    } else {
        context_menus(window).len()
    }
}

/// The pointer on a submenu's row opens the submenu after the wait the theme
/// states and, where it states none, never (GN-27: none was seen to open); a
/// click opens it in both. `iced_aw` opens it at the pointer's first move.
#[test]
fn the_pointer_opens_a_submenu_only_after_a_stated_wait() -> TestResult {
    for in_bar in [true, false] {
        for (wait, late) in [(None, 1), (Some(150), 2)] {
            let what = format!("in a bar {in_bar}, {wait:?}");
            let (mut window, [_, recent, _]) = opened(&ruled(wait), in_bar)?;
            let moved = Event::Mouse(mouse::Event::CursorMoved { position: recent });
            let _ = send(&mut window, moved, at(recent));
            let start = Instant::now();
            for (after, want) in [(0, 1), (100, 1), (150, late), (2000, late)] {
                let now = menus(&mut window, in_bar, (start, after), recent);
                assert_eq!(now, want, "{what}: {after} ms");
            }
            if wait.is_none() {
                let _ = click(&mut window, recent);
                let now = menus(&mut window, in_bar, (start, 2100), recent);
                assert_eq!(now, 2, "{what}: clicked");
            }
        }
    }
    Ok(())
}

/// With no wait stated a submenu a press opened and Left closed again stays
/// closed while the pointer moves on its row, until the next press (GN-27).
/// Did the press count on, the pointer alone would open it in a bar.
#[test]
fn a_submenu_closed_again_waits_for_another_press() -> TestResult {
    for in_bar in [true, false] {
        let (mut window, [_, recent, _]) = opened(&ruled(None), in_bar)?;
        let start = Instant::now();
        hover(&mut window, recent);
        let _ = click(&mut window, recent);
        let now = menus(&mut window, in_bar, (start, 10), recent);
        assert_eq!(now, 2, "in a bar {in_bar}: clicked");
        let _ = key_at(&mut window, Named::ArrowLeft, recent);
        let now = menus(&mut window, in_bar, (start, 20), recent);
        assert_eq!(now, 1, "in a bar {in_bar}: closed by Left");
        let beside = Point::new(recent.x + 3.0, recent.y);
        hover(&mut window, beside);
        let now = menus(&mut window, in_bar, (start, 30), beside);
        assert_eq!(now, 1, "in a bar {in_bar}: the pointer moved on its row");
        let _ = click(&mut window, beside);
        let now = menus(&mut window, in_bar, (start, 40), beside);
        assert_eq!(now, 2, "in a bar {in_bar}: clicked again");
    }
    Ok(())
}

/// With no wait stated a submenu a key opened stays open while the pointer
/// moves on its row, and one opened by a click closes as the pointer comes
/// to another submenu's row, which it only lights.
#[test]
fn a_lit_row_closes_another_rows_submenu() -> TestResult {
    for in_bar in [true, false] {
        let (mut window, [_, recent, old]) = opened(&ruled(None), in_bar)?;
        let _ = key_at(&mut window, Named::ArrowDown, Point::new(480.0, 390.0));
        let _ = key_at(&mut window, Named::ArrowRight, Point::new(480.0, 390.0));
        let start = Instant::now();
        hover(&mut window, recent);
        let now = menus(&mut window, in_bar, (start, 10), recent);
        assert_eq!(now, 2, "in a bar {in_bar}: on the open submenu's row");
        hover(&mut window, old);
        let now = menus(&mut window, in_bar, (start, 20), old);
        assert_eq!(now, 1, "in a bar {in_bar}: on another submenu's row");
    }
    Ok(())
}
