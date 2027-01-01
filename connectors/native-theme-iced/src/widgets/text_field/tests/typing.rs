//! `input.caret_typing` `Unaffected`: a field's caret that blinks on through
//! the keys.

use super::*;
use crate::widgets::drop_down::tests::key_event;

/// A focused empty field under `typing`, 600 ms into KDE's blink of 500 ms
/// shown and hidden, and that blink's start.
fn hidden_caret(
    typing: Option<CaretTyping>,
) -> Result<(Window<'static>, Instant), Box<dyn std::error::Error>> {
    let mut r = kde();
    r.input.caret_typing = typing;
    let mut window = Window::new(ours(&r, "", |f| f)?, SIZE)?;
    window.focus(ID);
    // iced's focus leaves the caret past the text's end; Home, at its start.
    for pressed in [true, false] {
        let _ = window.event(home_key(pressed), mouse::Cursor::Unavailable);
    }
    let _ = window.redraw_at(Instant::now());
    let start = Instant::now()
        .checked_sub(Duration::from_millis(600))
        .ok_or("no clock")?;
    state_mut::<State<Paragraph>>(&mut window.tree)
        .ok_or("no state")?
        .changed = start;
    Ok((window, start))
}

/// Where the blink of the field in `window` starts.
fn started(window: &Window<'_>) -> Result<Instant, &'static str> {
    let state = state_of::<State<Paragraph>>(&window.tree).ok_or("no state")?;
    Ok(state.changed)
}

/// A key that types, and its release, leave the blink where it was, hidden;
/// without the code the change it makes starts it again, as it does, pinned
/// here, where the theme states no `caret_typing`.
#[test]
fn a_key_leaves_the_fields_blink_alone() -> TestResult {
    for typing in [Some(CaretTyping::Unaffected), None] {
        let (mut window, start) = hidden_caret(typing)?;
        let d = keyboard::Key::Character("d".into());
        for event in [key_event(d, Some("d"), false), home_key(false)] {
            let _ = window.event(event, mouse::Cursor::Unavailable);
        }
        assert_eq!(started(&window)? == start, typing.is_some(), "{typing:?}");
    }
    Ok(())
}

/// A press of the pointer that places the caret starts the blink again,
/// shown, also where the caret stood already; the right button does not. Under no `caret_typing` a press that moves nothing starts nothing, as
/// before.
#[test]
fn a_press_starts_the_fields_blink_again() -> TestResult {
    for typing in [Some(CaretTyping::Unaffected), None] {
        let (mut window, start) = hidden_caret(typing)?;
        let over = Layout::new(&window.node).bounds().center();
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let _ = window.event(press, mouse::Cursor::Available(over));
        assert_eq!(started(&window)? > start, typing.is_some(), "{typing:?}");
    }
    let (mut window, start) = hidden_caret(Some(CaretTyping::Unaffected))?;
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
    let over = Layout::new(&window.node).bounds().center();
    let _ = window.event(press, mouse::Cursor::Available(over));
    assert_eq!(started(&window)?, start, "the right button places no caret");
    Ok(())
}
