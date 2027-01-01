//! The number field under `input.interaction` `WinUiTextBox`, WinUI's
//! number box (windows.md E62 to E66).

use iced_core::keyboard::key;
use native_theme::InputInteraction;

use super::*;

/// kde-breeze, whose step column has a place for each button, with WinUI's
/// interaction, its button's times (E65) and no wheel stated (E66).
fn windows() -> ResolvedTheme {
    let mut r = kde();
    r.input.interaction = Some(InputInteraction::WinUiTextBox);
    r.input.wheel_steps = None;
    r.timings.spin_repeat_delay_ms = Some(500);
    r.timings.spin_repeat_interval_ms = Some(33);
    r
}

/// `named` let go of.
fn let_go(named: Named) -> Event {
    Event::Keyboard(keyboard::Event::KeyReleased {
        key: Key::Named(named),
        modified_key: Key::Named(named),
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: Modifiers::default(),
    })
}

/// A field of 50 from 0 to 100 whose step is 2, focused.
fn by_two(r: &ResolvedTheme) -> Result<App<i32>, Box<dyn std::error::Error>> {
    let mut app = App::new(r, 50, 0..=100, |field| field.step(2))?;
    app.window.focus(ID);
    let _ = app.at(0, NONE)?;
    Ok(app)
}

/// E62, E63: Up and Down step by the field's step, the page keys by the
/// number ten, Control changing nothing and Shift, which is not read,
/// stepping nothing; after a step the caret stands at the end, so that a
/// digit typed goes there. Under KDE's rule the page keys would step by 20
/// and the digit would replace the selected number.
#[test]
fn keys_step_by_the_small_and_the_large_change() -> TestResult {
    let r = windows();
    let none = Modifiers::empty();
    for (named, modifiers, want) in [
        (Named::ArrowUp, none, 52),
        (Named::ArrowDown, none, 48),
        (Named::PageUp, none, 60),
        (Named::PageDown, none, 40),
        (Named::ArrowUp, Modifiers::CTRL, 52),
        (Named::PageUp, Modifiers::CTRL, 60),
        (Named::ArrowUp, Modifiers::SHIFT, 50),
    ] {
        let what = format!("{named:?} with {modifiers:?}");
        let mut app = by_two(&r)?;
        let _ = app.event(held_key(Key::Named(named), None, false, modifiers), NONE)?;
        assert_eq!(app.value, want, "{what}");
        if want != 50 {
            app.typed("7")?;
            assert_eq!(app.shown(), (format!("{want}7"), false), "{what}");
        }
    }
    let mut app = by_two(&r)?;
    for _ in 0..6 {
        let _ = app.event(key_event(Key::Named(Named::PageUp), None, true), NONE)?;
    }
    assert_eq!(app.value, 100, "no further than the end");
    Ok(())
}

/// The page keys move the number by `large_step` where the application sets
/// one (WinUI's `LargeChange`), whatever the step: a quarter of a range that
/// the ten of a field without it would cross in one press; 0 moves nothing.
/// KDE's page stays ten steps.
#[test]
fn the_page_keys_move_by_the_large_step() -> TestResult {
    fn focused(
        r: &ResolvedTheme,
        change: Change<f64>,
    ) -> Result<App<f64>, Box<dyn std::error::Error>> {
        let mut app = App::new(r, 0.5, 0.0..=1.0, change)?;
        app.window.focus(ID);
        let _ = app.at(0, NONE)?;
        Ok(app)
    }
    let quarter: Change<f64> = |field| field.step(0.0625).large_step(0.25);
    let mut app = focused(&windows(), quarter)?;
    for (named, want) in [
        (Named::PageUp, 0.75),
        (Named::PageDown, 0.5),
        (Named::PageDown, 0.25),
        (Named::ArrowUp, 0.3125),
    ] {
        let _ = app.key(named)?;
        assert_eq!(app.value, want, "{named:?}");
    }

    let mut app = focused(&windows(), |field| field.large_step(0.0))?;
    let _ = app.key(Named::PageUp)?;
    assert!(app.sent().is_empty(), "no amount");

    let mut app = focused(&kde(), quarter)?;
    let _ = app.key(Named::PageUp)?;
    assert_eq!(app.value, 1.0, "ten of KDE's steps");
    Ok(())
}

/// E62, E64: what is typed stands unread and unsent until a step, Enter's
/// release or the loss of the focus takes it; Escape's release brings the
/// value back; neither key's press goes on, which would accept or close a
/// form round the field before the number is read. Checked as it is typed,
/// the letter would be refused and 70 sent at once.
#[test]
fn typed_text_is_read_as_it_is_taken() -> TestResult {
    let r = windows();
    for (text, taken, stepped) in [
        ("70", 70, 72),
        ("250", 100, 100),
        ("x", 50, 52),
        ("", 50, 52),
    ] {
        let typed = || -> Result<App<i32>, Box<dyn std::error::Error>> {
            let mut app = by_two(&r)?;
            app.cleared()?;
            app.typed(text)?;
            assert_eq!(app.shown().0, text, "typed");
            assert!(app.sent().is_empty(), "{text:?}: sent as typed");
            Ok(app)
        };

        let mut app = typed()?;
        assert!(app.key(Named::Enter)?.captured, "{text:?}: Enter's press");
        assert_eq!(app.shown().0, text, "{text:?}: Enter's press");
        assert!(app.event(let_go(Named::Enter), NONE)?.captured);
        assert_eq!(app.shown().0, taken.to_string(), "{text:?}: Enter");
        assert_eq!((app.value, app.focused()), (taken, true), "{text:?}: Enter");

        let mut app = typed()?;
        assert!(app.key(Named::Escape)?.captured, "{text:?}: Escape's press");
        assert_eq!(app.shown().0, text, "{text:?}: Escape's press");
        assert!(app.event(let_go(Named::Escape), NONE)?.captured);
        assert_eq!(app.shown().0, "50", "{text:?}: Escape");
        assert!(app.sent().is_empty() && app.focused(), "{text:?}: Escape");

        let mut app = typed()?;
        app.window.operate(&mut focusable::unfocus());
        let _ = app.at(10, NONE)?;
        assert_eq!(app.shown().0, taken.to_string(), "{text:?}: left");
        assert_eq!(app.value, taken, "{text:?}: left");

        let mut app = typed()?;
        let _ = app.key(Named::ArrowUp)?;
        assert_eq!(app.value, stepped, "{text:?}: a step");
    }
    Ok(())
}

/// E64: an emptied field has no value, which `on_clear` tells once, at
/// Enter's release or as the field is left; it stays empty in the view made
/// anew and steps nowhere, neither a text that is no number nor Escape
/// brings the old value back, and that value typed again is sent. Without
/// the message 50 would come back at once, as
/// `typed_text_is_read_as_it_is_taken` reads it. That an empty field does
/// not step is the connector's choice.
#[test]
fn an_emptied_field_tells_it_has_no_value() -> TestResult {
    let r = windows();
    let emptied = || -> Result<App<i32>, Box<dyn std::error::Error>> {
        let mut app = App::new(&r, 50, 0..=100, |field| field.on_clear(()))?;
        app.cleared()?;
        Ok(app)
    };

    let mut app = emptied()?;
    let told = app.event(let_go(Named::Enter), NONE)?;
    assert_eq!(told.published, 1, "Enter");
    for event in [
        let_go(Named::Enter),
        key_event(Key::Named(Named::ArrowUp), None, false),
        let_go(Named::Escape),
    ] {
        let what = format!("{event:?}");
        assert_eq!(app.event(event, NONE)?.published, 0, "{what}");
        assert_eq!(app.shown().0, "", "{what}");
    }
    for (text, key) in [("x", Named::Enter), ("7", Named::Escape)] {
        app.typed(text)?;
        assert_eq!(app.event(let_go(key), NONE)?.published, 0, "{text}");
        assert_eq!(app.shown().0, "", "{text}");
    }
    assert!(app.sent().is_empty(), "no number yet");
    app.typed("50")?;
    let _ = app.event(let_go(Named::Enter), NONE)?;
    assert_eq!(app.sent(), [50], "the value there was");

    let mut app = emptied()?;
    let _ = app.at(0, NONE)?;
    app.window.operate(&mut focusable::unfocus());
    assert_eq!(app.at(10, NONE)?.published, 1, "left");
    assert_eq!(app.shown().0, "", "left");
    app.value = 60;
    app.rebuild()?;
    assert_eq!(app.shown().0, "60", "the application's own");
    Ok(())
}

/// E64: the focus selects the number, by a key and by a press, which keeps
/// it selected while the pointer moves with the button down. iced's field
/// would put the caret at the press and select from there.
#[test]
fn the_focus_selects_the_number() -> TestResult {
    let r = windows();
    assert_eq!(by_two(&r)?.shown(), ("50".into(), true), "a key");

    let mut app = App::new(&r, 50, 0..=100, |field| field)?;
    let at = |x: f32| mouse::Cursor::Available(Point::new(x, 12.0));
    let _ = app.event(press(), at(10.0))?;
    assert!(app.focused());
    assert_eq!(app.shown(), ("50".into(), true), "the press");
    let moved = Event::Mouse(mouse::Event::CursorMoved {
        position: Point::new(13.0, 12.0),
    });
    let _ = app.event(moved, at(13.0))?;
    let _ = app.event(release(), at(13.0))?;
    assert_eq!(app.shown(), ("50".into(), true), "let go of");
    Ok(())
}

/// E65: a held button steps after 500 ms and then every 33, not while the
/// pointer is off it, and again once it is back; the button at the range's
/// end does nothing. Under KDE's rule the pointer off the button would end
/// the hold.
#[test]
fn a_held_button_steps_while_the_pointer_is_on_it() -> TestResult {
    let r = windows();
    let mut app = App::new(&r, 5, 0..=100, |field| field)?;
    let up = over(app.arrows()[0]);
    let _ = app.event(press(), up)?;
    for (ms, cursor, want) in [
        (0, up, 6),
        (499, up, 6),
        (500, up, 7),
        (533, up, 8),
        (566, NONE, 8),
        (2000, NONE, 8),
        (2100, up, 8),
        (2599, up, 8),
        (2600, up, 9),
        (2633, up, 10),
    ] {
        let _ = app.at(ms, cursor)?;
        assert_eq!(app.value, want, "at {ms} ms");
    }
    let _ = app.event(release(), up)?;
    let _ = app.at(5000, up)?;
    assert_eq!(app.value, 10, "let go of");

    let mut app = App::new(&r, 100, 0..=100, |field| field)?;
    app.cleared()?;
    app.typed("5")?;
    assert!(app.event(press(), up)?.captured);
    assert!(app.sent().is_empty(), "a disabled button");
    assert_eq!(app.shown().0, "5", "a disabled button");
    Ok(())
}

/// E66: an event of the wheel steps once, whatever its size, and only while
/// the field has the focus; else the wheel goes on. A theme that states
/// `input.wheel_steps` `false` has it step nothing. Without the arm no wheel
/// would step, the theme stating none.
#[test]
fn the_wheel_steps_once_an_event_with_the_focus() -> TestResult {
    let r = windows();
    let mut app = App::new(&r, 50, 0..=100, |field| field)?;
    assert!(!app.parts(120.0)?.captured, "without the focus");
    assert!(app.sent().is_empty(), "without the focus");
    app.window.focus(ID);
    for (parts, want) in [(15.0, 51), (360.0, 52), (-15.0, 51)] {
        assert!(app.parts(parts)?.captured, "{parts}");
        assert_eq!(app.value, want, "{parts}");
    }

    let mut still = windows();
    still.input.wheel_steps = Some(false);
    let mut app = App::new(&still, 50, 0..=100, |field| field)?;
    app.window.focus(ID);
    assert!(!app.parts(120.0)?.captured, "stated false");
    assert!(app.sent().is_empty(), "stated false");
    Ok(())
}
