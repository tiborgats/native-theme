//! A control's letter under the mode `NoMnemonics` and with
//! `typography.mnemonic_delay_ms`.

use std::time::Duration;

use iced_core::time::Instant;

use super::*;

fn held(modifiers: Modifiers) -> Event {
    Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers))
}

fn frame(now: Instant) -> Event {
    Event::Window(iced_core::window::Event::RedrawRequested(now))
}

/// Under `NoMnemonics` a push button's letter has no line with Alt held and
/// Alt with it clicks nothing, the key going on. Were it read as `Never`,
/// the key would click it.
#[test]
fn no_mnemonics_shows_no_line_and_takes_no_key() -> TestResult {
    let mut r = kde();
    r.typography.mnemonic_underline = Some(MnemonicUnderline::NoMnemonics);
    let none = mouse::Cursor::Unavailable;
    let mut window = window(vec![button(&r, "&Save", "save", true)?])?;
    let bare = window.shot(1.0);
    let _ = window.event(held(Modifiers::ALT), none);
    assert!(window.shot(1.0) == bare, "no line");
    let handled = window.event(alt("s"), none);
    assert_eq!((handled.published, handled.captured), (0, false));
    Ok(())
}

/// GN-84.14: with a delay of 300 ms the line shows 300 ms after Alt went
/// down and not in the frame before, the letter clicking before it shows.
/// Were the delay not read, the line would show at the press; were the
/// letter to wait for it, nothing would be clicked.
#[test]
fn the_line_waits_the_delay_and_the_letter_does_not() -> TestResult {
    let mut r = kde();
    r.typography.mnemonic_underline = Some(MnemonicUnderline::WhileAltHeld);
    r.typography.mnemonic_delay_ms = Some(300);
    let none = mouse::Cursor::Unavailable;
    let mut window = window(vec![button(&r, "&Save", "save", true)?])?;
    let _ = window.event(frame(Instant::now()), none);
    let bare = window.shot(1.0);
    let before = Instant::now();
    let _ = window.event(held(Modifiers::ALT), none);
    let after = Instant::now();
    let _ = window.event(frame(before + Duration::from_millis(299)), none);
    assert!(window.shot(1.0) == bare, "before its time");
    assert_eq!(window.event(alt("s"), none).published, 1, "the letter");
    let _ = window.event(frame(after + Duration::from_millis(300)), none);
    assert!(window.shot(1.0) != bare, "at its time");
    let _ = window.event(held(Modifiers::empty()), none);
    assert!(window.shot(1.0) == bare, "gone with Alt");
    Ok(())
}
