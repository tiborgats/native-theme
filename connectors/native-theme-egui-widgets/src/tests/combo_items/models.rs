//! A drop-down's keys and press under GTK's and AppKit's models (`combo_box.interaction`
//! `GtkDropDown`, GN-28 and GN-83.6, and `NsPopUpButton`, F2I-5, F2I-11 and MENUS-5.1).

use super::*;

pub(super) const GTK: &str = "[widgets.combo_box]\ninteraction = \"gtk_drop_down\"\n";
pub(super) const APP_KIT: &str = "[widgets.combo_box]\ninteraction = \"ns_pop_up_button\"\n";
pub(super) const WIN_UI: &str = "[widgets.combo_box]\ninteraction = \"win_ui_combo_box\"\n";

/// A drop-down under kde-breeze's look with the model `patch` states, "Banana" chosen.
pub(super) fn combo(patch: &str, editable: bool) -> Combo {
    Combo::of(
        installed(&patched_theme(Preset::KdeBreeze, patch)),
        editable,
    )
}

/// The passes an opened list takes to stand drawn at rest.
pub(super) fn rest(combo: &mut Combo) {
    for _ in 0..3 {
        combo.frame(idle());
    }
}

/// Each key on the focused, closed drop-down with whether it opens the list, the choice left as
/// it was. Were the model not read, `QComboBox`'s Down would choose "Blueberry" and F4 open the
/// list; were AppKit's Down GTK's, it would open nothing.
#[test]
fn each_key_opens_as_its_model_measured() {
    use egui::{Key, Modifiers};
    let (none, alt) = (Modifiers::NONE, Modifiers::ALT);
    for (model, key, held, opens) in [
        (GTK, Key::Space, none, true),
        (GTK, Key::Enter, none, true),
        (GTK, Key::ArrowDown, none, false),
        (GTK, Key::ArrowUp, none, false),
        (GTK, Key::Home, none, false),
        (GTK, Key::End, none, false),
        (GTK, Key::PageDown, none, false),
        (GTK, Key::ArrowDown, alt, false),
        (GTK, Key::F4, none, false),
        (APP_KIT, Key::Space, none, true),
        (APP_KIT, Key::ArrowDown, none, true),
        (APP_KIT, Key::ArrowDown, alt, true),
    ] {
        let mut combo = combo(model, false).focused();
        combo.press_with(key, held);
        assert_eq!(combo.is_open(), opens, "{model}: {key:?}, {held:?}");
        assert_eq!(combo.selected, 1, "{model}: {key:?}, {held:?}");
        assert!(combo.has_focus(), "{model}: {key:?}, {held:?}");
    }
    let mut combo = combo(APP_KIT, false).focused();
    combo.letter("c");
    assert_eq!((combo.is_open(), combo.selected), (false, 1), "a letter");
}

/// An open AppKit list starts at the chosen row; Down stops at the last one, and a letter goes to
/// the first row that begins with it, where `QComboBox`'s goes to the next. Enter and Space
/// choose the row, Escape leaves the choice.
#[test]
fn an_open_app_kit_list_has_a_menus_keys() -> TestResult {
    use egui::Key;
    let opened = || {
        let mut combo = combo(APP_KIT, false).focused();
        combo.press(Key::ArrowDown);
        rest(&mut combo);
        combo
    };
    let mut list = opened();
    assert_eq!(list.current()?, ["Banana"], "as it opens");
    for to in ["Blueberry", "Cherry", "Banana split", "Banana split"] {
        list.press(Key::ArrowDown);
        assert_eq!(list.current()?, [to], "Down");
    }
    list.letter("b");
    assert_eq!(list.current()?, ["Banana"], "b");
    list.letter("x");
    assert_eq!(list.current()?, ["Banana"], "x, no row's");
    assert_eq!((list.selected, list.is_open()), (1, true));
    for (key, want) in [(Key::Enter, 3), (Key::Space, 3), (Key::Escape, 1)] {
        let mut list = opened();
        list.letter("c");
        list.press(key);
        assert_eq!((list.selected, list.is_open()), (want, false), "{key:?}");
    }
    Ok(())
}

/// AppKit's list opens at the press and stays open at its release, a click or one long after; at
/// GTK's and WinUI's (E60), and where the theme states no model, it opens at the release.
#[test]
fn a_press_opens_by_the_model() -> TestResult {
    let silent = || Combo::of(installed(&NtTheme::preset(Preset::Ios13)), false);
    for held in [0, 8] {
        for (name, mut combo, at_press) in [
            ("AppKit", combo(APP_KIT, false), true),
            ("GTK", combo(GTK, false), false),
            ("WinUI", combo(WIN_UI, false), false),
            ("silent", silent(), false),
        ] {
            let at = combo.rect.center();
            combo.frame(moved(at));
            combo.frame(pointer(at, true));
            assert_eq!(combo.is_open(), at_press, "{name}: the press");
            for _ in 0..held {
                combo.frame(idle());
            }
            combo.frame(pointer(at, false));
            if held == 0 || at_press {
                assert!(combo.is_open(), "{name}, held {held}: the release");
                rest(&mut combo);
                assert!(combo.is_open(), "{name}, held {held}: after it");
                combo.click(combo.row("Cherry")?);
                let left = (combo.selected, combo.is_open());
                assert_eq!(left, (3, false), "{name}, held {held}: a row");
            }
        }
    }
    Ok(())
}

/// Enter in GTK's open list chooses the row the pointer was on last, though it has left the list;
/// where the theme states no model Enter chooses nothing there, no row having the focus.
#[test]
fn enter_chooses_the_row_last_under_the_pointer_under_gtk() -> TestResult {
    for (name, mut combo, want) in [
        ("GTK", combo(GTK, false), (3, false)),
        (
            "silent",
            Combo::of(installed(&NtTheme::preset(Preset::Ios13)), false),
            (1, true),
        ),
    ] {
        combo.click(combo.rect.center());
        rest(&mut combo);
        combo.frame(moved(combo.row("Cherry")?));
        combo.frame(idle());
        combo.frame(moved(combo.rect.right_bottom() + egui::vec2(200.0, 200.0)));
        combo.press(egui::Key::Enter);
        assert_eq!((combo.selected, combo.is_open()), want, "{name}");
    }
    Ok(())
}

/// AppKit's editable drop-down opens its list by Down alone: with Option it does nothing, and
/// what is typed is the field's, with the list open too. Enter takes the list's row into the
/// field.
#[test]
fn an_editable_app_kit_drop_down_opens_by_down_alone() -> TestResult {
    use egui::{Key, Modifiers};
    let mut field = combo(APP_KIT, true).focused();
    field.press_with(Key::ArrowDown, Modifiers::ALT);
    assert!(!field.is_open(), "Option+Down");
    field.letter("c");
    assert!(!field.is_open() && field.text != "Banana", "a letter");

    let mut field = combo(APP_KIT, true).focused();
    field.press(Key::ArrowDown);
    rest(&mut field);
    assert!(field.is_open() && field.text == "Banana", "Down");
    assert_eq!(field.current()?, ["Banana"]);
    field.press(Key::ArrowDown);
    assert_eq!(field.current()?, ["Blueberry"]);
    field.press(Key::Enter);
    assert!(!field.is_open() && field.has_focus(), "Enter");
    assert_eq!(field.text, "Blueberry");

    field.press(Key::ArrowDown);
    rest(&mut field);
    field.letter("c");
    assert!(field.is_open() && field.text != "Blueberry", "typed");
    Ok(())
}
