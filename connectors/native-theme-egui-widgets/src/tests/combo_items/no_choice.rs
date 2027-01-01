//! A drop-down that may have no row chosen ([`ComboBox::show_index_optional`]).

use super::models::{APP_KIT, GTK, WIN_UI, combo, rest};
use super::*;

use egui::{Key, Modifiers};

const QT: &str = "[widgets.combo_box]\ninteraction = \"q_combo_box\"\n";

/// The focused drop-down under `model` with `choice` chosen.
fn optional(model: &str, choice: Option<usize>) -> Combo {
    let mut combo = combo(model, false);
    combo.choice = Some(choice);
    combo.focused()
}

/// Whether `text` is drawn where the drop-down is.
fn shows(combo: &Combo, text: &str) -> bool {
    flat(&combo.out.shapes).into_iter().any(|shape| {
        matches!(shape, egui::Shape::Text(t) if t.galley.text() == text
            && combo.rect.contains(t.visual_bounding_rect().center()))
    })
}

/// Ctrl with Enter or Space on the chosen row of WinUI's open list takes the choice away and
/// leaves the list open, and on another row chooses it and closes (E59); Escape brings back the
/// row of the opening (E105). Where the number is always a row's, Ctrl+Enter leaves it. Were
/// Ctrl not read, the list would close with "Banana".
#[test]
fn ctrl_enter_takes_win_uis_choice_away() {
    for key in [Key::Enter, Key::Space] {
        let opened = || {
            let mut list = optional(WIN_UI, Some(1));
            list.press(Key::F4);
            rest(&mut list);
            list
        };
        let mut list = opened();
        list.press_with(key, Modifiers::CTRL);
        rest(&mut list);
        assert_eq!((list.choice, list.is_open()), (Some(None), true), "{key:?}");
        assert!(shows(&list, "none"), "{key:?}");
        list.press(Key::Escape);
        assert_eq!((list.choice, list.is_open()), (Some(Some(1)), false));

        let mut list = opened();
        list.press(Key::ArrowDown);
        list.press_with(key, Modifiers::CTRL);
        let left = (list.choice, list.is_open());
        assert_eq!(left, (Some(Some(2)), false), "{key:?}, another row");

        let mut list = combo(WIN_UI, false).focused();
        list.press(Key::F4);
        rest(&mut list);
        list.press_with(key, Modifiers::CTRL);
        assert_eq!((list.selected, list.is_open()), (1, true), "{key:?}");
    }
}

/// Ctrl+Enter held on after it opened WinUI's list takes no choice away; released and pressed
/// again it does. Were its repeats read, or not told from a press, the first would.
#[test]
fn a_held_ctrl_enter_takes_no_choice_away() {
    let mut list = optional(WIN_UI, Some(1));
    for _ in 0..5 {
        list.press_with(Key::Enter, Modifiers::CTRL);
        assert_eq!((list.choice, list.is_open()), (Some(Some(1)), true));
    }
    let _ = list.release(Key::Enter);
    list.press_with(Key::Enter, Modifiers::CTRL);
    assert_eq!((list.choice, list.is_open()), (Some(None), true));
    // held on, it chooses nothing either
    list.press_with(Key::Enter, Modifiers::CTRL);
    assert_eq!((list.choice, list.is_open()), (Some(None), true));
}

/// Escape in WinUI's open list leaves the row a letter chose where none was chosen as it opened,
/// and where that one is no longer among the rows (E105). Were the choice taken away there, each
/// would end with none.
#[test]
fn escape_keeps_the_letters_row_where_none_is_to_come_back() {
    for (before, letter, removed, want) in [
        (None, "b", None, 1),
        (None, "b", Some(0), 0),
        (Some(0), "c", Some(0), 2),
    ] {
        let case = format!("{before:?}, {letter:?}, {removed:?}");
        let mut list = optional(WIN_UI, before);
        list.press(Key::F4);
        rest(&mut list);
        list.letter(letter);
        if let Some(row) = removed {
            let _ = list.rows.remove(row);
            list.choice = Some(Some(want));
        }
        rest(&mut list);
        assert!(list.is_open(), "{case}");
        list.press(Key::Escape);
        let left = (list.choice, list.is_open());
        assert_eq!(left, (Some(Some(want)), false), "{case}");
    }
}

/// With no row chosen the drop-down shows the application's text, and under each model its keys
/// choose a row from there and it shows the row's. Were none a row's number, Down would choose
/// nothing.
#[test]
fn the_keys_choose_from_no_row() {
    for (model, keys, want) in [
        (QT, &[Key::ArrowDown][..], 0),
        (WIN_UI, &[Key::ArrowDown][..], 0),
        (GTK, &[Key::Space, Key::ArrowDown, Key::Enter][..], 0),
        (APP_KIT, &[Key::Space, Key::ArrowDown, Key::Enter][..], 0),
    ] {
        let mut combo = optional(model, None);
        rest(&mut combo);
        assert!(shows(&combo, "none"), "{model}");
        for key in keys {
            combo.press(*key);
            rest(&mut combo);
        }
        assert_eq!(combo.choice, Some(Some(want)), "{model}");
        assert!(shows(&combo, FRUITS[want]), "{model}");
    }
}
