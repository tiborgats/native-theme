//! The editable drop-down under GTK's, AppKit's and WinUI's models: whose its keys are while its
//! list is open (GN-86.4), and the text typed that is no row's (F2I-5.2, windows.md E58, E61,
//! E104, E123).

use super::models::{APP_KIT, GTK, WIN_UI, combo, rest};
use super::*;

use egui::{Key, Modifiers};

/// The wheel turned down by a line over `field`.
fn wheel(field: &mut Combo) {
    field.frame(moved(field.rect.left_center() + egui::vec2(20.0, 0.0)));
    field.frame(egui::RawInput {
        events: vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -1.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        }],
        ..idle()
    });
}

/// Puts `text` in place of the whole text of the focused `field`, as typed at once.
fn type_over(field: &mut Combo, text: &str) {
    field.press_with(Key::A, Modifiers::COMMAND);
    field.letter(text);
}

/// While the list is open no key goes past the drop-down but a shortcut, and what is typed is the
/// field's. Were the keyboard not the list's, the application would hear F5, Ctrl+Page Down,
/// Ctrl+Enter and Alt+S; were the field's keys taken too, the text would stay "Banana".
#[test]
fn the_open_list_of_a_field_has_the_keyboard_alone() -> TestResult {
    for model in [GTK, APP_KIT, WIN_UI] {
        let mut field = combo(model, true).focused();
        let arrow = opener(&field)?;
        field.click(arrow);
        rest(&mut field);
        assert!(field.is_open() && field.has_focus(), "{model}");
        for (key, held) in [
            (Key::F5, Modifiers::NONE),
            (Key::PageDown, Modifiers::CTRL),
            (Key::Enter, Modifiers::CTRL),
            (Key::S, Modifiers::ALT),
        ] {
            field.press_with(key, held);
            assert!(field.passed.is_empty(), "{model}: {key:?}, {held:?}");
        }
        field.press_with(Key::S, Modifiers::CTRL);
        assert_eq!(field.passed, [Key::S], "{model}: Ctrl+S");
        assert_eq!(field.text, "Banana", "{model}");
        field.letter("s");
        assert!(field.is_open(), "{model}: a letter");
        assert!(field.text != "Banana", "{model}: a letter");
    }
    Ok(())
}

/// Enter in AppKit's open list keeps a text typed or cut short that is no row's, and Down goes on
/// from the first row. Were the row chosen last still the current one, Enter would bring "Banana"
/// back.
#[test]
fn enter_keeps_the_text_typed_over_an_open_app_kit_list() {
    for key in [None, Some(Key::Backspace)] {
        let mut field = combo(APP_KIT, true).focused();
        field.press(Key::ArrowDown);
        rest(&mut field);
        match key {
            Some(key) => field.press(key),
            None => field.letter("xyz"),
        }
        let typed = field.text.clone();
        assert!(field.is_open() && typed != "Banana", "{key:?}");
        field.press(Key::Enter);
        assert_eq!((&field.text, field.is_open()), (&typed, false), "{key:?}");
        assert!(field.has_focus(), "{key:?}");
        field.press(Key::ArrowDown);
        rest(&mut field);
        field.press(Key::ArrowDown);
        field.press(Key::Enter);
        assert_eq!(field.text, "Apple", "{key:?}");
    }
}

/// A row the wheel chose on WinUI's closed field, and a text the application gave it, are the
/// value Escape brings back. Were the text kept as the focus came alone, Escape would bring
/// "Banana" back.
#[test]
fn escape_brings_back_the_value_of_a_win_ui_field() {
    let mut field = combo(WIN_UI, true).focused();
    wheel(&mut field);
    assert_eq!(field.text, "Blueberry", "the wheel");
    field.press(Key::Escape);
    assert_eq!(field.text, "Blueberry", "the wheel, Escape");

    field.text = "Cherry".to_owned();
    field.frame(idle());
    field.press(Key::Escape);
    assert_eq!(field.text, "Cherry", "the application's");
    type_over(&mut field, "x");
    assert_eq!(field.text, "x");
    field.press(Key::Escape);
    assert_eq!(field.text, "Cherry", "typed");
}

/// Only what is typed is completed: an undo brings back the text before it and a paste stays as
/// it is, in the pass of a typed letter too. Were any change of the text completed, "Bl" would
/// become "Blueberry".
#[test]
fn an_undo_and_a_paste_complete_nothing() {
    let mut field = combo(WIN_UI, true).focused();
    field.press_with(Key::A, Modifiers::COMMAND);
    // egui keeps a state to go back to where it has stood for a second
    for _ in 0..6 {
        field.frame(idle());
    }
    field.letter("c");
    assert_eq!(field.text, "Cherry");
    field.press_with(Key::Z, Modifiers::COMMAND);
    assert_eq!(field.text, "Banana", "an undo");
    field.frame(idle());
    assert_eq!(field.text, "Banana", "after it");

    for events in [
        vec![egui::Event::Paste("Bl".to_owned())],
        vec![
            egui::Event::Text("B".to_owned()),
            egui::Event::Paste("l".to_owned()),
        ],
    ] {
        let mut field = combo(WIN_UI, true).focused();
        field.press_with(Key::A, Modifiers::COMMAND);
        let case = format!("{events:?}");
        field.frame(egui::RawInput { events, ..idle() });
        assert_eq!(field.text, "Bl", "{case}");
    }
}

/// A text taken that is no row's leaves no row chosen: a notch then chooses the first one, and the
/// row chosen before, taken again, is told as a change. Were the last row still chosen, a notch
/// would find no row after it and leave "foo".
#[test]
fn a_text_taken_that_is_no_rows_leaves_none_chosen() -> TestResult {
    let foo = || {
        let mut field = combo(WIN_UI, true);
        field.text = "Banana split".to_owned();
        let mut field = field.focused();
        type_over(&mut field, "foo");
        field.press(Key::Enter);
        assert!(field.activated && field.text == "foo");
        field.frame(idle());
        field
    };
    let mut field = foo();
    wheel(&mut field);
    assert_eq!(field.text, "Apple");

    let mut field = foo();
    field.press(Key::F4);
    rest(&mut field);
    let at = field.row("Banana split")?;
    field.frame(moved(at));
    field.frame(pointer(at, true));
    field.frame(pointer(at, false));
    assert_eq!(field.text, "Banana split");
    assert!(field.changed);
    Ok(())
}
