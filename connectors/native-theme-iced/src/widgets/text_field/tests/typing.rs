//! `input.caret_typing` `Unaffected`: a field's caret that blinks on through
//! the letters and the presses of the pointer.

use super::*;
use crate::widgets::drop_down::tests::key_event;

/// A focused field of `text` under `typing`, its caret at the text's start,
/// `ms` into KDE's blink of 500 ms shown and hidden, which ends after 10 s,
/// and that blink's start.
fn caret_at(
    typing: Option<CaretTyping>,
    text: &'static str,
    ms: u64,
) -> Result<(Window<'static>, Instant), Box<dyn std::error::Error>> {
    let mut r = kde();
    r.input.caret_typing = typing;
    r.caret.blink_timeout_ms = Some(10_000);
    let mut window = Window::new(ours(&r, text, |f| f)?, SIZE)?;
    window.focus(ID);
    // iced's focus leaves the caret past the text's end; Home, at its start.
    for pressed in [true, false] {
        let _ = window.event(home_key(pressed), mouse::Cursor::Unavailable);
    }
    let _ = window.redraw_at(Instant::now());
    let start = Instant::now()
        .checked_sub(Duration::from_millis(ms))
        .ok_or("no clock")?;
    let state = state_mut::<State<Paragraph>>(&mut window.tree).ok_or("no state")?;
    state.changed = start;
    state.typed.clear();
    Ok((window, start))
}

/// Where the blink of the field in `window` starts.
fn started(window: &Window<'_>) -> Result<Instant, &'static str> {
    let state = state_of::<State<Paragraph>>(&window.tree).ok_or("no state")?;
    Ok(state.changed)
}

/// Presses `button` in the field of `window`, `x` from its left edge.
fn press_at(window: &mut Window<'_>, button: mouse::Button, x: f32) {
    let bounds = Layout::new(&window.node).bounds();
    let at = Point::new(bounds.x + x, bounds.center_y());
    let press = Event::Mouse(mouse::Event::ButtonPressed(button));
    let _ = window.event(press, mouse::Cursor::Available(at));
}

/// A key that types, and its release, leave the blink where it was, hidden;
/// without the code the change it makes starts it again, as it does, pinned
/// here, where the theme states no `caret_typing`.
#[test]
fn a_key_leaves_the_fields_blink_alone() -> TestResult {
    for typing in [Some(CaretTyping::Unaffected), None] {
        let (mut window, start) = caret_at(typing, "", 600)?;
        let d = keyboard::Key::Character("d".into());
        for event in [key_event(d, Some("d"), false), home_key(false)] {
            let _ = window.event(event, mouse::Cursor::Unavailable);
        }
        assert_eq!(started(&window)? == start, typing.is_some(), "{typing:?}");
    }
    Ok(())
}

/// An arrow starts the field's blink again, the caret shown past KDE's 500
/// ms, until the hidden part after it is over too (GN-86.7).
#[test]
fn an_arrow_starts_the_fields_blink_again() -> TestResult {
    let (mut window, start) = caret_at(Some(CaretTyping::Unaffected), "abc", 600)?;
    let right = keyboard::Key::Named(keyboard::key::Named::ArrowRight);
    let _ = window.event(key_event(right, None, false), mouse::Cursor::Unavailable);
    let again = started(&window)?;
    assert!(again > start);
    let state = state_of::<State<Paragraph>>(&window.tree).ok_or("no state")?;
    let mut r = kde();
    r.caret.blink_timeout_ms = Some(10_000);
    let blink = Blink::of(&r.caret);
    for (ms, shown) in [(900, true), (1_050, false), (1_550, true)] {
        let at = again + Duration::from_millis(ms);
        assert_eq!(blink.shown_at(again, state.typed, at), shown, "at {ms}");
    }
    Ok(())
}

/// A press of the pointer leaves the blink in its phase where it moves the
/// caret and where it does not; after the blink's end one that moves the
/// caret starts it again and one at the caret's own place does not
/// (GN-86.5). Under no `caret_typing` the one that moves it does, before the
/// end too.
#[test]
fn a_press_starts_the_fields_blink_again_only_after_its_end() -> TestResult {
    let unaffected = Some(CaretTyping::Unaffected);
    for (typing, ms, x, again) in [
        (unaffected, 600, 90.0, false),
        (unaffected, 600, 1.0, false),
        (unaffected, 11_000, 90.0, true),
        (unaffected, 11_000, 1.0, false),
        (None, 600, 90.0, true),
        (None, 600, 1.0, false),
    ] {
        let (mut window, start) = caret_at(typing, "abc", ms)?;
        press_at(&mut window, mouse::Button::Left, x);
        assert_eq!(started(&window)? > start, again, "{typing:?} {ms} {x}");
    }
    let (mut window, start) = caret_at(unaffected, "abc", 11_000)?;
    press_at(&mut window, mouse::Button::Right, 90.0);
    assert_eq!(started(&window)?, start, "the right button places no caret");
    Ok(())
}
