//! WinUI's and AppKit's segments, `button.interaction` `WinUiButton` and
//! `NsButton`, and `button.takes_tab`.

use native_theme::ButtonInteraction;

use super::*;
use crate::widgets::drop_down::tests::held_key;

/// kde-breeze with the buttons of `interaction`.
fn with(interaction: ButtonInteraction) -> ResolvedTheme {
    let mut r = kde();
    r.button.interaction = Some(interaction);
    r
}

fn pressed(window: &mut Window<'_>, named: key::Named) -> bool {
    let none = keyboard::Modifiers::empty();
    let event = held_key(keyboard::Key::Named(named), None, false, none);
    send(window, event, mouse::Cursor::Unavailable)
}

/// Under `WinUiButton` Space chooses the focused segment at the key's
/// release, a toggle button's key, but not where another key came between;
/// the arrows go on. As GTK's it would choose at the press and the arrow
/// move the focus.
#[test]
fn winuis_space_chooses_at_its_release() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let (mut window, chosen) = window_of(&with(ButtonInteraction::WinUiButton), 1, true)?;
    window.operate_chained(focusable::focus_next());
    assert!(pressed(&mut window, key::Named::Space));
    assert!(chosen.borrow().is_empty(), "at the press");
    let _ = send(&mut window, space_released(), none);
    assert_eq!(*chosen.borrow(), vec![0], "at the release");

    assert!(pressed(&mut window, key::Named::Space));
    assert!(!pressed(&mut window, key::Named::ArrowRight), "it goes on");
    let _ = send(&mut window, space_released(), none);
    assert_eq!(*chosen.borrow(), vec![0], "let go by the arrow");
    Ok(())
}

/// A left press on a segment focuses it under `WinUiButton`, which chooses at
/// the release, and not under `NsButton`, which chooses at the press; Tab
/// reaches either, but where `button.takes_tab` is `false`. Unread, Tab would
/// reach them there too.
#[test]
fn the_press_and_tab_focus_as_the_theme_says() -> TestResult {
    for (interaction, focuses) in [
        (ButtonInteraction::WinUiButton, true),
        (ButtonInteraction::NsButton, false),
    ] {
        let mut r = with(interaction);
        let (mut window, chosen) = window_of(&r, 0, true)?;
        let second = *segments(&window).get(1).ok_or("no second segment")?;
        let on = mouse::Cursor::Available(second.center());
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        let _ = send(&mut window, press, on);
        let at_press = chosen.borrow().len();
        assert_eq!(at_press, usize::from(!focuses), "{interaction:?}");
        let _ = send(&mut window, release, on);
        assert_eq!(*chosen.borrow(), vec![1], "{interaction:?}: once");
        assert_eq!(window.holds_focus(), focuses, "{interaction:?}: the focus");
        for (takes, reached) in [(None, true), (Some(false), false)] {
            r.button.takes_tab = takes;
            let (mut window, _) = window_of(&r, 0, true)?;
            window.operate_chained(focusable::focus_next());
            assert_eq!(window.holds_focus(), reached, "{interaction:?}, {takes:?}");
        }
    }
    Ok(())
}
