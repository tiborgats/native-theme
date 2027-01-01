//! An open menu stays `timings.menu_linger_ms` after a click ran a row.

use std::time::Duration;

use iced_core::keyboard::key::Named;
use iced_core::time::Instant;

use super::*;
use crate::widgets::drop_down::tests::named;

/// Whether a menu is open in `window`, a bar's or a context menu.
fn is_open(window: &mut Window<'_>, bar: bool) -> bool {
    if bar {
        !open(window).is_empty()
    } else {
        context_open(window).is_some()
    }
}

/// A click runs its row once, at its release; the menu is still open 117 ms
/// later and gone at 119, in a bar and in a context menu, under each rule a
/// row is clicked by. A second click and Escape in between do nothing and
/// reach nothing else. Without the field's reader the menu is gone with the
/// release.
#[test]
fn a_menu_stays_after_a_click() -> TestResult {
    use native_theme::MenuInteraction::{GtkPopoverMenu, QMenu, WinUiMenuFlyout};
    let rules = [QMenu, WinUiMenuFlyout, GtkPopoverMenu].map(Some);
    for (bar, rule) in [true, false]
        .into_iter()
        .flat_map(|bar| rules.into_iter().chain([None]).map(move |rule| (bar, rule)))
    {
        let says = format!("bar {bar}, {rule:?}");
        let mut r = kde();
        r.menu.interaction = rule;
        r.timings.menu_linger_ms = Some(118);
        let rows = |r: &ResolvedTheme| {
            ["First", "Second"].map(|label| Entry::new(r, label).on_press_maybe(Some(())))
        };
        let (mut window, row) = if bar {
            let mut window = bar_of(&r, rows(&r).into())?;
            let file = *titles(&window).first().ok_or("no title")?;
            let _ = click(&mut window, file.center());
            let menu = open(&mut window).into_iter().next().ok_or("not open")?;
            (window, *menu.rows.first().ok_or("no row")?)
        } else {
            let mut window = context_window_of(&r, rows(&r).into())?;
            right_click(&mut window, Point::new(100.0, 80.0));
            let (_, rows) = context_open(&mut window).ok_or("not open")?;
            (window, *rows.first().ok_or("no row")?)
        };
        let on = row.center();
        let _ = shot(&mut window, at(on));
        assert_eq!(click(&mut window, on), 1, "{says}: run at the release");
        assert!(is_open(&mut window, bar), "{says}: open after the release");
        let start = Instant::now();
        let frame = |window: &mut Window<'_>, ms| {
            let now = start + Duration::from_millis(ms);
            let redraw = Event::Window(window::Event::RedrawRequested(now));
            let _ = send(window, redraw, at(on));
        };
        frame(&mut window, 0);
        for button in [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ] {
            let (_, told) = send_told(&mut window, Event::Mouse(button), at(on));
            assert_eq!(told, 0, "{says}: a second click");
        }
        assert!(named(&mut window, Named::Escape), "{says}: used up");
        frame(&mut window, 117);
        assert!(is_open(&mut window, bar), "{says}: open at 117 ms");
        frame(&mut window, 119);
        assert!(!is_open(&mut window, bar), "{says}: gone at 119 ms");
    }
    Ok(())
}

/// A key that runs a row closes the menu at once: the wait is a click's.
/// Were every row run to wait, it would stay.
#[test]
fn a_menu_goes_at_once_by_a_key() -> TestResult {
    let mut r = kde();
    r.timings.menu_linger_ms = Some(118);
    let mut window = context_window_of(&r, vec![Entry::new(&r, "First").on_press_maybe(Some(()))])?;
    right_click(&mut window, Point::new(100.0, 80.0));
    assert!(named(&mut window, Named::ArrowDown));
    assert!(named(&mut window, Named::Enter));
    assert!(!is_open(&mut window, false));
    Ok(())
}
