//! `tooltip.dismissal`: `QToolTip` (kde-more.md K98, K930, K931, K974,
//! K1063), which kde-breeze states, `GtkTooltip` (gnome-rows.md GN-92.19 to
//! GN-92.21), adwaita's, and `WinUiToolTip` (windows-rows.md W-125, W-126),
//! windows-11's.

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

/// [`dark`] under `rule`, with GNOME's times of the next tooltip and no
/// fade.
fn ruled(rule: Option<TooltipDismissal>) -> ResolvedTheme {
    let mut r = dark();
    r.tooltip.dismissal = rule;
    r.tooltip.exit_transition = None;
    r.timings.tooltip_reshow_ms = Some(500);
    r.timings.tooltip_reshow_delay_ms = Some(61);
    r.timings.tooltip_reshow_from = Some(TooltipReshowFrom::Closed);
    r
}

/// The pointer on the first control, beside [`on`]'s place.
fn aside() -> mouse::Cursor {
    mouse::Cursor::Available(on(0).position().unwrap_or_default() + Vector::new(3.0, 0.0))
}

fn pressed(button: mouse::Button) -> Event {
    Event::Mouse(mouse::Event::ButtonPressed(button))
}

fn wheel() -> Event {
    Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
    })
}

fn named(key: key::Named) -> Event {
    key_event(keyboard::Key::Named(key), None, false)
}

/// The release of Ctrl.
fn ctrl_released() -> Event {
    let key = keyboard::Key::Named(key::Named::Control);
    Event::Keyboard(keyboard::Event::KeyReleased {
        key: key.clone(),
        modified_key: key,
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
    })
}

/// A control with a tooltip under `rule`, shown at 700 ms, that `events`
/// reach at 1000 ms.
fn shown_then(rule: TooltipDismissal, events: &[Event]) -> Result<Clock<'static>, String> {
    let r = ruled(Some(rule));
    let view = controls(&r, &["One", "Two"]).map_err(|e| e.to_string())?;
    let mut clock = Clock::new(view)?;
    moved_to(&mut clock, on(0));
    clock.at(0, on(0));
    clock.at(700, on(0));
    assert_eq!(clock.panels().len(), 1, "before");
    for event in events {
        let _ = clock.window.event(event.clone(), on(0));
    }
    clock.at(1_000, on(0));
    Ok(clock)
}

/// Under `GtkTooltip` a press, a key and the wheel hide the tooltip; at rest
/// it stays away, and a move on the same control brings it back, after the
/// short delay within 500 ms of the closing and the whole one later
/// (GN-92.19, GN-92.20).
#[test]
fn gtk_s_tooltip_comes_back_at_the_next_move() -> TestResult {
    for event in [
        pressed(mouse::Button::Left),
        pressed(mouse::Button::Right),
        wheel(),
        shift(),
        named(key::Named::Escape),
    ] {
        for (moved_at, delay) in [(1_200, 61), (1_600, 700)] {
            let mut clock = shown_then(TooltipDismissal::GtkTooltip, std::slice::from_ref(&event))?;
            assert_eq!(clock.panels(), [], "{event:?}: it stands");
            clock.at(moved_at - 1, on(0));
            assert_eq!(clock.panels(), [], "{event:?}: back at rest");
            moved_to(&mut clock, aside());
            clock.at(moved_at, aside());
            clock.at(moved_at + delay - 1, aside());
            assert_eq!(clock.panels(), [], "{event:?}: before {delay} ms");
            clock.at(moved_at + delay, aside());
            assert_eq!(clock.panels().len(), 1, "{event:?}: not after {delay} ms");
        }
    }
    Ok(())
}

/// Under `GtkTooltip` the window's loss of the focus leaves the tooltip
/// (GN-92.21).
#[test]
fn gtk_s_tooltip_stays_as_the_window_loses_the_focus() -> TestResult {
    let unfocused = Event::Window(window::Event::Unfocused);
    let mut clock = shown_then(TooltipDismissal::GtkTooltip, &[unfocused])?;
    clock.at(3_000, on(0));
    assert_eq!(clock.panels().len(), 1);
    Ok(())
}

/// Under `WinUiToolTip` the left button's press and Ctrl alone, at its
/// release, hide the tooltip, and it stays away from a pointer that moves on
/// the control until that has left; the right button, the wheel where
/// nothing scrolls, another key, Ctrl with one and the window's loss of the
/// focus leave it (W-125, W-126).
#[test]
fn winui_s_tooltip_goes_with_a_press_and_ctrl() -> TestResult {
    let ctrl = || named(key::Named::Control);
    let letter = || key_event(keyboard::Key::Character("c".into()), None, false);
    for (what, events, stays) in [
        ("the left button", vec![pressed(mouse::Button::Left)], false),
        ("Ctrl alone", vec![ctrl(), ctrl_released()], false),
        ("Ctrl held", vec![ctrl()], true),
        ("Ctrl+C", vec![ctrl(), letter(), ctrl_released()], true),
        (
            "the right button",
            vec![pressed(mouse::Button::Right)],
            true,
        ),
        ("the wheel", vec![wheel()], true),
        ("Shift", vec![shift()], true),
        ("Escape", vec![named(key::Named::Escape)], true),
        (
            "the window",
            vec![Event::Window(window::Event::Unfocused)],
            true,
        ),
    ] {
        let mut clock = shown_then(TooltipDismissal::WinUiToolTip, &events)?;
        assert_eq!(clock.panels().len(), usize::from(stays), "{what}");
        if stays {
            continue;
        }
        moved_to(&mut clock, aside());
        for ms in [1_100, 1_200, 3_000] {
            clock.at(ms, aside());
            assert_eq!(clock.panels(), [], "{what}: back at {ms} ms");
        }
        moved_to(&mut clock, AWAY);
        clock.at(3_100, AWAY);
        moved_to(&mut clock, on(0));
        clock.at(3_200, on(0));
        clock.at(3_900, on(0));
        assert_eq!(clock.panels().len(), 1, "{what}: come back");
    }
    Ok(())
}

/// Under `WinUiToolTip` the wheel hides the tooltip where it scrolls the
/// control away under the pointer, by more than half a pixel (W-125).
#[test]
fn winui_s_tooltip_goes_as_its_control_moves() -> TestResult {
    for (by, stays) in [(0.25, true), (5.0, false)] {
        let r = ruled(Some(TooltipDismissal::WinUiToolTip));
        let tall = iced_widget::column![
            controls(&r, &["Tip"])?,
            Space::new().width(10.0).height(600.0)
        ];
        let view: El<'_> = iced_widget::scrollable(tall)
            .id("view")
            .width(iced_core::Length::Fill)
            .height(iced_core::Length::Fill)
            .into();
        let mut clock = Clock::new(view)?;
        clock.at(0, on(0));
        clock.at(700, on(0));
        assert_eq!(clock.panels().len(), 1, "before");
        let offset = widget::operation::scrollable::AbsoluteOffset {
            x: None,
            y: Some(by),
        };
        let mut scroll = widget::operation::scrollable::scroll_to::<()>("view".into(), offset);
        clock.window.operate(&mut scroll);
        // iced asks for the overlays before each event.
        let _ = clock.panels();
        clock.at(1_000, on(0));
        assert_eq!(clock.panels().len(), usize::from(stays), "by {by}");
    }
    Ok(())
}

/// Under `WinUiToolTip` a control whose tooltip a press hid leaves the
/// pointer to one round it with a tooltip of its own from its next move on,
/// until it has left the control; after Ctrl it keeps it (W-126). Were the
/// control the pointer's still, the outer tooltip would never come.
#[test]
fn winui_s_outer_control_s_tooltip_follows_a_press_on_the_inner() -> TestResult {
    const WIDE: Size = Size::new(200.0, 60.0);
    let press = vec![pressed(mouse::Button::Left)];
    let ctrl = vec![named(key::Named::Control), ctrl_released()];
    for (what, events, comes) in [("a press", press, true), ("Ctrl", ctrl, false)] {
        let r = ruled(Some(TooltipDismissal::WinUiToolTip));
        let inner = iced_widget::button(Space::new().width(CONTROL.width).height(CONTROL.height))
            .padding(0)
            .on_press(());
        let inner = Tooltip::new(&r, inner, "In", Position::Bottom)?.id("tip");
        let outer = container(inner).width(WIDE.width).height(WIDE.height);
        let outer = Tooltip::new(&r, outer, "The outer one's", Position::Bottom)?.id("tip");
        let view = container(outer).padding(iced_core::Padding {
            top: CORNER.y,
            left: CORNER.x,
            ..iced_core::Padding::ZERO
        });
        let mut clock = Clock::new(view.into())?;
        let (of_inner, of_outer) = (CORNER.y + CONTROL.height, CORNER.y + WIDE.height);
        let tops = |clock: &mut Clock<'_>| -> Vec<f32> {
            clock.panels().iter().map(|panel| panel.y).collect()
        };
        moved_to(&mut clock, on(0));
        clock.at(0, on(0));
        clock.at(700, on(0));
        assert_eq!(tops(&mut clock), [of_inner], "{what}: before");
        for event in events {
            let _ = clock.window.event(event, on(0));
        }
        for ms in [1_000, 1_100, 2_000] {
            clock.at(ms, on(0));
            assert!(tops(&mut clock).is_empty(), "{what}: at rest, {ms} ms");
        }
        moved_to(&mut clock, aside());
        clock.at(2_100, aside());
        clock.at(2_800, aside());
        let outer_s = Vec::from_iter(comes.then_some(of_outer));
        assert_eq!(tops(&mut clock), outer_s, "{what}: after the move");

        moved_to(&mut clock, AWAY);
        for ms in [3_000, 4_000, 5_000] {
            clock.at(ms, AWAY);
        }
        moved_to(&mut clock, on(0));
        clock.at(6_000, on(0));
        clock.at(6_700, on(0));
        assert_eq!(tops(&mut clock), [of_inner], "{what}: come back");
    }
    Ok(())
}

/// Under `GtkTooltip` a control the wheel brings under a resting pointer
/// shows its tooltip after the pointer's next move, as the one it hid: its
/// wait does not begin at the scroll's frame.
#[test]
fn gtk_s_tooltip_waits_for_a_move_on_a_control_the_wheel_brings() -> TestResult {
    let r = ruled(Some(TooltipDismissal::GtkTooltip));
    let tall = iced_widget::column![
        Space::new().width(10.0).height(300.0),
        controls(&r, &["Tip"])?,
        Space::new().width(10.0).height(600.0)
    ];
    let view: El<'_> = iced_widget::scrollable(tall)
        .id("view")
        .width(iced_core::Length::Fill)
        .height(iced_core::Length::Fill)
        .into();
    let mut clock = Clock::new(view)?;
    moved_to(&mut clock, on(0));
    clock.at(0, on(0));
    let _ = clock.window.event(wheel(), on(0));
    let offset = widget::operation::scrollable::AbsoluteOffset {
        x: None,
        y: Some(300.0),
    };
    let mut scroll = widget::operation::scrollable::scroll_to::<()>("view".into(), offset);
    clock.window.operate(&mut scroll);
    for ms in [100, 800, 3_000] {
        clock.at(ms, on(0));
        assert_eq!(clock.panels(), [], "at rest, {ms} ms");
    }
    moved_to(&mut clock, aside());
    clock.at(3_100, aside());
    clock.at(3_799, aside());
    assert_eq!(clock.panels(), [], "before its delay");
    clock.at(3_800, aside());
    assert_eq!(clock.panels().len(), 1, "after the move");
    Ok(())
}

/// A theme with another rule that comes while the window is not the active
/// one finds nothing of `QToolTip`'s: the tooltip comes after its delay. Were
/// that rule's inactive window kept, none would come again.
#[test]
fn a_change_of_the_rule_leaves_nothing_of_the_last() -> TestResult {
    for rule in [
        None,
        Some(TooltipDismissal::GtkTooltip),
        Some(TooltipDismissal::WinUiToolTip),
    ] {
        let before = ruled(Some(TooltipDismissal::QToolTip));
        let mut clock = Clock::new(controls(&before, &["Tip"])?)?;
        moved_to(&mut clock, AWAY);
        clock.at(0, AWAY);
        let unfocused = Event::Window(window::Event::Unfocused);
        let _ = clock.window.event(unfocused, AWAY);
        let after = ruled(rule);
        clock.window.rebuild(controls(&after, &["Tip"])?);
        let _ = clock
            .window
            .event(Event::Window(window::Event::Focused), AWAY);
        moved_to(&mut clock, on(0));
        clock.at(1_000, on(0));
        clock.at(1_700, on(0));
        assert_eq!(clock.panels().len(), 1, "{rule:?}");
    }
    Ok(())
}

/// What hides a tooltip ends the time in which the next comes sooner only
/// under `QToolTip` (K931): under any other rule, and where the theme states
/// none, a press, a key and the wheel leave it running (GN-92.19, W-126).
/// There the window's loss of the focus alone ends it.
#[test]
fn a_press_ends_the_short_delay_under_q_tool_tip_alone() -> TestResult {
    let unfocused = || Event::Window(window::Event::Unfocused);
    let press = || pressed(mouse::Button::Left);
    for (rule, event, delay) in [
        (None, press(), 61),
        (None, shift(), 61),
        (None, wheel(), 61),
        (None, unfocused(), 700),
        (Some(TooltipDismissal::QToolTip), press(), 700),
        (Some(TooltipDismissal::QToolTip), wheel(), 700),
        (Some(TooltipDismissal::GtkTooltip), press(), 61),
        (Some(TooltipDismissal::GtkTooltip), shift(), 61),
        (Some(TooltipDismissal::GtkTooltip), wheel(), 61),
        (Some(TooltipDismissal::WinUiToolTip), press(), 61),
    ] {
        let what = format!("{rule:?}, {event:?}");
        let r = ruled(rule);
        let mut clock = Clock::new(controls(&r, &["One", "Two"])?)?;
        clock.at(0, on(0));
        clock.at(700, on(0));
        let _ = clock.window.event(event, on(0));
        clock.at(1_000, on(0));
        assert_eq!(clock.panels(), [], "{what}: it stands");
        moved_to(&mut clock, on(1));
        clock.at(1_100, on(1));
        clock.at(1_100 + delay - 1, on(1));
        assert_eq!(clock.panels(), [], "{what}: before {delay} ms");
        clock.at(1_100 + delay, on(1));
        assert_eq!(clock.panels().len(), 1, "{what}: not after {delay} ms");
    }
    Ok(())
}

/// The control's losing the keyboard focus hides its tooltip, the pointer
/// still on it (K930), under `WinUiToolTip` too (W-125); where the theme
/// states no dismissal it stays, and under `GtkTooltip`, whose rows tell
/// nothing of it.
#[test]
fn a_change_of_the_control_s_focus_hides_it() -> TestResult {
    for (rule, stays) in [
        (Some(TooltipDismissal::QToolTip), false),
        (Some(TooltipDismissal::WinUiToolTip), false),
        (Some(TooltipDismissal::GtkTooltip), true),
        (None, true),
    ] {
        let mut clock = focused_control(rule)?;
        clock.at(0, on(0));
        clock.at(700, on(0));
        clock.at(1_000, on(0));
        assert_eq!(clock.panels().len(), 1);
        clock.window.operate(&mut focusable::unfocus());
        clock.at(1_100, on(0));
        clock.at(3_000, on(0));
        assert_eq!(clock.panels().len(), usize::from(stays), "{rule:?}");
    }
    Ok(())
}

/// Under `WinUiToolTip` a press on a control that does not take it, a plain
/// text, leaves the tooltip (W-125); under `GtkTooltip` it hides it.
#[test]
fn winui_s_tooltip_stays_at_a_press_nothing_takes() -> TestResult {
    for (rule, stays) in [
        (TooltipDismissal::WinUiToolTip, true),
        (TooltipDismissal::GtkTooltip, false),
    ] {
        let r = ruled(Some(rule));
        let room = Space::new().width(CONTROL.width).height(CONTROL.height);
        let tip = Tooltip::new(&r, room, "Tip", Position::Bottom)?.id("tip");
        let view = container(tip).padding(iced_core::Padding {
            top: CORNER.y,
            left: CORNER.x,
            ..iced_core::Padding::ZERO
        });
        let mut clock = Clock::new(view.into())?;
        clock.at(0, on(0));
        clock.at(700, on(0));
        let press = pressed(mouse::Button::Left);
        assert!(!clock.window.event(press, on(0)).captured, "{rule:?}");
        clock.at(1_000, on(0));
        assert_eq!(clock.panels().len(), usize::from(stays), "{rule:?}");
    }
    Ok(())
}

/// Under `WinUiToolTip` the window's loss of the focus hides the tooltip of
/// the control that holds it (W-125).
#[test]
fn winui_s_tooltip_goes_with_its_window_s_focus() -> TestResult {
    let mut clock = focused_control(Some(TooltipDismissal::WinUiToolTip))?;
    clock.at(0, on(0));
    clock.at(700, on(0));
    assert_eq!(clock.panels().len(), 1);
    let unfocused = Event::Window(window::Event::Unfocused);
    let _ = clock.window.event(unfocused, on(0));
    clock.at(1_000, on(0));
    assert_eq!(clock.panels(), []);
    Ok(())
}

/// A button with a tooltip under `rule` that holds the focus.
fn focused_control(
    rule: Option<TooltipDismissal>,
) -> Result<Clock<'static>, Box<dyn std::error::Error>> {
    let mut r = dark();
    r.tooltip.dismissal = rule;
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
    Ok(clock)
}
