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
/// field's, but under GTK's model, where the focus is on a row (GN-92.22). Were the keyboard not the
/// list's, the application would hear F5, Ctrl+Page Down, Ctrl+Enter and Alt+S; were the field's
/// keys taken too, the text would stay "Banana".
#[test]
fn the_open_list_of_a_field_has_the_keyboard_alone() -> TestResult {
    for model in [GTK, APP_KIT, WIN_UI] {
        let mut field = combo(model, true).focused();
        let arrow = opener(&field)?;
        field.click(arrow);
        rest(&mut field);
        assert!(field.is_open(), "{model}");
        assert_eq!(field.has_focus(), model != GTK, "{model}");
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
        assert_eq!(field.text == "Banana", model == GTK, "{model}: a letter");
    }
    Ok(())
}

/// The id of the widget with the focus.
fn held(field: &Combo) -> Option<egui::Id> {
    field.ctx.memory(|m| m.focused())
}

/// What is selected of the field's text, as the places of its first and its last letter.
fn selected(field: &Combo) -> Option<(usize, usize)> {
    let state = egui::text_edit::TextEditState::load(&field.ctx, field.id)?;
    let range = state.cursor.char_range()?.as_sorted_char_range();
    Some((range.start.0, range.end.0))
}

/// Puts the cursor of `field` after its second letter, and the focus in it where `focused`.
fn caret_at_two(mut field: Combo, focused: bool) -> Combo {
    let mut state = egui::text_edit::TextEditState::load(&field.ctx, field.id).unwrap_or_default();
    let at = egui::text::CCursor::new(2);
    let range = egui::text::CCursorRange::one(at);
    state.cursor.set_char_range(Some(range));
    state.store(&field.ctx, field.id);
    if focused {
        field = field.focused();
    }
    assert_eq!(selected(&field), Some((2, 2)));
    field
}

/// Under GTK's model the press on the arrow takes the focus to it, from the field too, and opens
/// nothing; the release opens the list, the focus on its first row, though "Banana" is chosen, and
/// the cursor of the field stays. As the list closes, by Escape, by a row clicked or taken by the
/// keys, or by the arrow, the focus is in the field, all of its text selected (GN-92.22). Were the
/// press the field's under the arrow, the focus would be there and the cursor at the press.
#[test]
fn a_gtk_arrow_takes_the_focus_and_gives_it_to_the_field() -> TestResult {
    for focused in [false, true] {
        for (how, want) in [
            ("Escape", "Banana"),
            ("the arrow", "Banana"),
            ("a row", "Cherry"),
            ("Down and Enter", "Banana"),
            ("Enter", "Apple"),
            ("Down twice and Enter", "Blueberry"),
        ] {
            let case = format!("{how}, the field focused before: {focused}");
            let mut field = caret_at_two(combo(GTK, true), focused);
            let arrow = opener(&field)?;
            field.frame(moved(arrow));
            field.frame(pointer(arrow, true));
            field.frame(idle());
            assert!(!field.is_open(), "{case}: at the press");
            assert_eq!(held(&field), Some(field.id.with("arrow")), "{case}");
            field.frame(pointer(arrow, false));
            rest(&mut field);
            assert!(field.is_open() && !field.has_focus(), "{case}: open");
            let row = held(&field).and_then(|row| field.ctx.read_response(row));
            let row = row.ok_or("no row has the focus")?.rect;
            assert!(row.contains(field.row("Apple")?), "{case}: {row:?}");
            assert_eq!(selected(&field), Some((2, 2)), "{case}: the cursor");

            let downs = match how {
                "Down and Enter" => 1,
                "Down twice and Enter" => 2,
                _ => 0,
            };
            for _ in 0..downs {
                field.press(Key::ArrowDown);
                field.frame(idle());
            }
            match how {
                "Escape" => field.press(Key::Escape),
                "the arrow" => field.click(arrow),
                "a row" => {
                    let row = field.row("Cherry")?;
                    field.click(row);
                }
                _ => field.press(Key::Enter),
            }
            rest(&mut field);
            assert_eq!(
                (field.text.as_str(), field.is_open()),
                (want, false),
                "{case}"
            );
            assert!(field.has_focus(), "{case}: the focus after it");
            assert_eq!(selected(&field), Some((0, want.len())), "{case}");
        }
    }
    Ok(())
}

/// Under WinUI's model the press on the arrow moves no focus and no cursor; the release opens the
/// list with the focus in the field, all of its text selected, with a finger the cursor at its end,
/// and a second one closes it so (W-127).
#[test]
fn a_win_ui_arrow_s_release_selects_the_field_s_text() -> TestResult {
    for focused in [false, true] {
        let mut field = caret_at_two(combo(WIN_UI, true), focused);
        let arrow = opener(&field)?;
        field.frame(moved(arrow));
        field.frame(pointer(arrow, true));
        field.frame(idle());
        assert_eq!((field.is_open(), field.has_focus()), (false, focused));
        assert_eq!(selected(&field), Some((2, 2)), "{focused}: at the press");
        field.frame(pointer(arrow, false));
        rest(&mut field);
        assert!(field.is_open() && field.has_focus(), "{focused}: open");
        assert_eq!(selected(&field), Some((0, 6)), "{focused}: open");
        field.click(arrow);
        rest(&mut field);
        assert!(!field.is_open() && field.has_focus(), "{focused}: closed");
        assert_eq!(selected(&field), Some((0, 6)), "{focused}: closed");
    }

    let mut field = caret_at_two(combo(WIN_UI, true), false);
    let arrow = opener(&field)?;
    field.frame(moved(arrow));
    field.frame(pointer(arrow, true));
    let mut finger = pointer(arrow, false);
    finger.events.push(egui::Event::Touch {
        device_id: egui::TouchDeviceId(0),
        id: egui::TouchId(0),
        phase: egui::TouchPhase::End,
        pos: arrow,
        force: None,
    });
    field.frame(finger);
    rest(&mut field);
    assert!(field.is_open() && field.has_focus(), "a finger");
    assert_eq!(selected(&field), Some((6, 6)), "a finger");
    Ok(())
}

/// A press on the arrow that moves over the text selects nothing of it, and the focus is in the
/// field at the press under Qt's and AppKit's models, as it was. Were the drag the field's under
/// the arrow, it would select the text it goes over.
#[test]
fn a_press_on_the_arrow_is_not_the_field_s() -> TestResult {
    for field in [Combo::breeze(true), combo(APP_KIT, true)] {
        let mut field = caret_at_two(field, false);
        let arrow = opener(&field)?;
        field.frame(moved(arrow));
        field.frame(pointer(arrow, true));
        assert!(field.has_focus(), "at the press");
        field.frame(moved(field.rect.left_center() + egui::vec2(8.0, 0.0)));
        field.frame(idle());
        assert_eq!(selected(&field), Some((2, 2)), "a drag");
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
        // an Enter still held chooses nothing
        let _ = field.release(Key::Enter);
        field.press(Key::ArrowDown);
        rest(&mut field);
        field.press(Key::ArrowDown);
        field.press(Key::Enter);
        assert_eq!(field.text, "Apple", "{key:?}");
    }
}

/// A text an input method put into AppKit's field, or the application, while a row of the open list
/// was current leaves none: Enter keeps the text. A key that comes after a letter in one pass still
/// moves. Were the row chosen alone asked, which is none before and after, "Apple" would take the
/// text's place.
#[test]
fn a_text_put_in_leaves_no_row_of_an_app_kit_list_current() {
    let typed = || {
        let mut field = combo(APP_KIT, true).focused();
        field.press(Key::ArrowDown);
        rest(&mut field);
        field.letter("xyz");
        field.frame(idle());
        field
    };
    for by_application in [false, true] {
        let mut field = typed();
        field.press(Key::ArrowDown);
        field.frame(idle());
        if by_application {
            field.text = "foo".to_owned();
            field.frame(idle());
        } else {
            let composed = egui::ImeEvent::Commit("\u{e9}".to_owned());
            field.frame(egui::RawInput {
                events: vec![egui::Event::Ime(composed)],
                ..idle()
            });
        }
        let want = field.text.clone();
        assert!(by_application || want.contains('\u{e9}'), "{want}");
        field.press(Key::Enter);
        assert_eq!((field.text.as_str(), field.is_open()), (&*want, false));
    }
    let mut field = typed();
    let mut events = vec![egui::Event::Text("w".to_owned())];
    events.extend(pressed(Key::ArrowDown).events);
    field.frame(egui::RawInput { events, ..idle() });
    field.press(Key::Enter);
    assert_eq!(field.text, "Apple", "Down after a letter");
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

/// Escape in the open list of WinUI's field brings back the value, not what was typed and not
/// taken before the list opened (E121): the one it took the focus with, and a text Enter took. The
/// text is selected, so that the next letter takes its place. Were the text of the opening brought
/// back, "xyz" would be; were the cursor put behind the value, the letter would stand there.
#[test]
fn escape_in_the_open_list_brings_back_the_value() {
    for taken in [None, Some("foo")] {
        let mut field = combo(WIN_UI, true).focused();
        if let Some(taken) = taken {
            type_over(&mut field, taken);
            field.press(Key::Enter);
        }
        let want = taken.unwrap_or("Banana");
        type_over(&mut field, "xyz");
        field.press(Key::F4);
        rest(&mut field);
        assert!(field.is_open() && field.text == "xyz", "{want}");
        field.press(Key::Escape);
        assert_eq!((field.text.as_str(), field.is_open()), (want, false));
        field.letter("x");
        assert_eq!(field.text, "x", "{want}: a letter");
    }
}

/// An empty text and one of spaces are not taken, by Enter or as the focus leaves: the value
/// comes back (E121); an empty one the application gave is the value. Were they taken, the field
/// would stay empty.
#[test]
fn an_empty_text_is_not_taken() {
    for typed in ["", "  "] {
        for by_enter in [true, false] {
            let mut field = combo(WIN_UI, true).focused();
            type_over(&mut field, "x");
            field.press(Key::Backspace);
            if !typed.is_empty() {
                field.letter(typed);
            }
            assert_eq!(field.text, typed);
            if by_enter {
                field.press(Key::Enter);
            } else {
                field.ctx.memory_mut(|m| m.surrender_focus(field.id));
                field.frame(idle());
            }
            assert_eq!(field.text, "Banana", "{typed:?}, Enter: {by_enter}");
        }
    }
    for focused in [true, false] {
        let mut field = combo(WIN_UI, true);
        if focused {
            field = field.focused();
        }
        field.text.clear();
        rest(&mut field);
        assert_eq!(field.text, "", "the application's, focused: {focused}");
    }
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

/// A letter and a key that takes text out in one pass complete nothing (E123). Were the deletions
/// not counted, "B" would become "Banana".
#[test]
fn a_deletion_completes_nothing() {
    let press = |key, modifiers| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    let (none, shift) = (Modifiers::NONE, Modifiers::SHIFT);
    for deletion in [
        vec![press(Key::Backspace, none)],
        vec![press(Key::ArrowLeft, none), press(Key::Delete, none)],
        vec![press(Key::ArrowLeft, shift), egui::Event::Cut],
    ] {
        let mut field = combo(WIN_UI, true).focused();
        field.press_with(Key::A, Modifiers::COMMAND);
        let case = format!("{deletion:?}");
        let mut events = vec![egui::Event::Text("Bl".to_owned())];
        events.extend(deletion);
        field.frame(egui::RawInput { events, ..idle() });
        assert_eq!(field.text, "B", "{case}");
    }
}

/// A letter typed anywhere in the text completes all of it, from the cursor on selected, with a
/// disabled row's text too; in the open list one that begins no row leaves none chosen, and Down
/// then goes to the first (E123). Were the end alone asked, "Blue" would stay; were the chosen row
/// kept, Down would write "Blueberry".
#[test]
fn a_letter_completes_from_the_cursor() {
    let mut field = combo(WIN_UI, true).focused();
    field.press_with(Key::A, Modifiers::COMMAND);
    field.frame(egui::RawInput {
        events: vec![egui::Event::Paste("lue".to_owned())],
        ..idle()
    });
    field.press(Key::Home);
    field.letter("B");
    assert_eq!(field.text, "Blueberry");
    field.letter("x");
    assert_eq!(field.text, "Bx", "from the cursor on");

    let mut field = combo(WIN_UI, true).focused();
    field.rows[3] = Item::from("Cherry").enabled(false);
    type_over(&mut field, "c");
    assert_eq!(field.text, "Cherry", "a disabled row");

    let mut field = combo(WIN_UI, true).focused();
    field.press(Key::F4);
    rest(&mut field);
    type_over(&mut field, "xyz");
    field.press(Key::ArrowDown);
    assert_eq!(field.text, "Apple", "from no row");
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
