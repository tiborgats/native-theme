//! `tooltip.dismissal` `QToolTip` (kde-more.md K98, K930, K931, K974,
//! K1063), which kde-breeze states.

use iced_core::widget::operation::focusable;

use super::*;
use crate::widgets::{Button, ButtonKind};

fn shift() -> Event {
    key_event(keyboard::Key::Named(key::Named::Shift), None, false)
}

/// A move of the pointer to `cursor`'s place.
fn moved_to(clock: &mut Clock<'_>, cursor: mouse::Cursor) {
    let position = cursor.position().unwrap_or_default();
    let event = Event::Mouse(mouse::Event::CursorMoved { position });
    let _ = clock.window.event(event, cursor);
}

/// A key before the tooltip's time keeps it from showing, at its time and
/// later, until the pointer moves on the control: it then shows after the
/// whole delay (K1284). One that comes before the first frame on the control
/// does too. Without it the tooltip comes at 700 ms; where the theme states
/// no dismissal the move brings none.
#[test]
fn a_key_cancels_a_waiting_tooltip() -> TestResult {
    let aside =
        mouse::Cursor::Available(on(0).position().unwrap_or_default() + Vector::new(3.0, 0.0));
    let letter = || key_event(keyboard::Key::Character("a".into()), Some("a"), false);
    let escape = || key_event(keyboard::Key::Named(key::Named::Escape), None, false);
    for (stated, pressed_at, key) in [
        (true, 200, letter()),
        (true, 200, shift()),
        (true, 200, escape()),
        (true, 0, shift()),
        (false, 200, shift()),
    ] {
        let mut r = dark();
        if !stated {
            r.tooltip.dismissal = None;
        }
        let mut clock = Clock::new(controls(&r, &["Tip"])?)?;
        moved_to(&mut clock, on(0));
        if pressed_at > 0 {
            clock.at(0, on(0));
            clock.at(pressed_at, on(0));
        }
        let _ = clock.window.event(key, on(0));
        for ms in [690, 700, 900, 3_000] {
            clock.at(ms, on(0));
            assert_eq!(clock.panels(), [], "{ms} ms");
        }
        moved_to(&mut clock, aside);
        clock.at(3_010, aside);
        clock.at(3_709, aside);
        assert_eq!(clock.panels(), [], "before its whole delay");
        clock.at(3_710, aside);
        assert_eq!(clock.panels().len(), usize::from(stated), "after the move");
    }
    Ok(())
}

/// A key hides no tooltip that is shown (K930), where a press, the
/// wheel and the window's loss of the focus do; without the reader a key
/// hides it, as where the theme states no dismissal.
#[test]
fn a_key_leaves_a_shown_tooltip() -> TestResult {
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let wheel = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
    });
    let unfocused = Event::Window(window::Event::Unfocused);
    for stated in [true, false] {
        let mut r = dark();
        assert_eq!(r.tooltip.dismissal, Some(TooltipDismissal::QToolTip));
        if !stated {
            r.tooltip.dismissal = None;
        }
        for (what, event, stays) in [
            ("a key", shift(), stated),
            ("a press", press.clone(), false),
            ("the wheel", wheel.clone(), false),
            ("the window's loss of the focus", unfocused.clone(), false),
        ] {
            let mut clock = Clock::new(controls(&r, &["Tip"])?)?;
            clock.at(0, on(0));
            clock.at(700, on(0));
            assert_eq!(clock.panels().len(), 1, "{what}");
            let _ = clock.window.event(event, on(0));
            clock.at(1_000, on(0));
            clock.at(3_000, on(0));
            assert_eq!(clock.panels().len(), usize::from(stays), "{what}");
        }
    }
    Ok(())
}

/// A tooltip the window's loss of the focus hid does not come back as the
/// window is the active one again: it waits for a move of the pointer on
/// the control, and its whole delay from there; a move before that stands
/// in for none, and the pointer that comes to the control meanwhile shows
/// none (K974, K1063).
#[test]
fn after_the_window_was_inactive_it_waits_for_a_move() -> TestResult {
    let r = dark();
    for came_meanwhile in [false, true] {
        let mut clock = Clock::new(controls(&r, &["Tip"])?)?;
        let before = if came_meanwhile { AWAY } else { on(0) };
        clock.at(0, before);
        clock.at(700, before);
        assert_eq!(clock.panels().len(), usize::from(!came_meanwhile));
        let unfocused = Event::Window(window::Event::Unfocused);
        let _ = clock.window.event(unfocused, before);
        moved_to(&mut clock, on(0));
        for ms in [800, 1_600, 3_000] {
            clock.at(ms, on(0));
        }
        assert_eq!(clock.panels(), [], "in an inactive window");
        let _ = clock
            .window
            .event(Event::Window(window::Event::Focused), on(0));
        for ms in [3_100, 4_500, 6_000] {
            clock.at(ms, on(0));
        }
        assert_eq!(clock.panels(), [], "at rest in the active window");
        moved_to(&mut clock, on(0));
        clock.at(6_100, on(0));
        clock.at(6_799, on(0));
        assert_eq!(clock.panels(), [], "before its delay");
        clock.at(6_800, on(0));
        assert_eq!(clock.panels().len(), 1, "after the move");
    }
    Ok(())
}

/// The click or the wheel on a control that comes as its window becomes the
/// active one keeps the tooltip away until the pointer has left the control,
/// as any does, whether the window hears of the click first or of its being
/// active: the next small move brings none, and the pointer that comes back
/// shows it after its whole delay. Without it the move brought the tooltip
/// up over the control just clicked.
#[test]
fn the_click_that_activates_the_window_brings_no_tooltip() -> TestResult {
    let r = dark();
    let focused = || Event::Window(window::Event::Focused);
    let press = || Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let wheel = || {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
        })
    };
    let aside =
        mouse::Cursor::Available(on(0).position().unwrap_or_default() + Vector::new(3.0, 0.0));
    for (what, events) in [
        ("active, then the click", [focused(), press()]),
        ("the click, then active", [press(), focused()]),
        ("active, then the wheel", [focused(), wheel()]),
    ] {
        let mut clock = Clock::new(controls(&r, &["Tip"])?)?;
        clock.at(0, on(0));
        clock.at(700, on(0));
        assert_eq!(clock.panels().len(), 1, "{what}: before");
        let unfocused = Event::Window(window::Event::Unfocused);
        let _ = clock.window.event(unfocused, on(0));
        clock.at(1_000, on(0));
        clock.at(3_000, on(0));
        for event in events {
            let _ = clock.window.event(event, on(0));
            clock.at(3_010, on(0));
        }
        let release = mouse::Event::ButtonReleased(mouse::Button::Left);
        let _ = clock.window.event(Event::Mouse(release), on(0));
        moved_to(&mut clock, aside);
        for ms in [3_100, 3_800, 6_000] {
            clock.at(ms, aside);
        }
        assert_eq!(clock.panels(), [], "{what}: after a move");
        moved_to(&mut clock, AWAY);
        clock.at(6_100, AWAY);
        moved_to(&mut clock, on(0));
        clock.at(6_200, on(0));
        clock.at(6_899, on(0));
        assert_eq!(clock.panels(), [], "{what}: before its delay");
        clock.at(6_900, on(0));
        assert_eq!(clock.panels().len(), 1, "{what}: come back");
    }
    Ok(())
}

/// The control's losing the keyboard focus hides its tooltip, the pointer
/// still on it (K930); where the theme states no dismissal it stays.
#[test]
fn a_change_of_the_control_s_focus_hides_it() -> TestResult {
    for stated in [true, false] {
        let mut r = dark();
        if !stated {
            r.tooltip.dismissal = None;
        }
        let control = Button::new(
            &r,
            ButtonKind::Plain,
            Space::new().width(CONTROL.width).height(CONTROL.height),
        )?
        .on_press_maybe(Some(()))
        .id("control");
        let tip = Tooltip::new(&r, control, "Tip", Position::Bottom)?.id("tip");
        let view = container(tip).padding(iced_core::Padding {
            top: CORNER.y,
            left: CORNER.x,
            ..iced_core::Padding::ZERO
        });
        let mut clock = Clock::new(view.into())?;
        clock.window.focus("control");
        assert!(clock.window.focused().is_some(), "the button has the focus");
        clock.at(0, on(0));
        clock.at(700, on(0));
        clock.at(1_000, on(0));
        assert_eq!(clock.panels().len(), 1);
        clock.window.operate(&mut focusable::unfocus());
        clock.at(1_100, on(0));
        clock.at(3_000, on(0));
        assert_eq!(clock.panels().len(), usize::from(!stated), "{stated}");
    }
    Ok(())
}
