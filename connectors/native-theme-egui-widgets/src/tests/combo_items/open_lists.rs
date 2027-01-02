//! The open list of a drop-down under GTK's, AppKit's and WinUI's models, which has the keyboard
//! alone (GN-86.2, GN-86.4; windows.md E59, E103 to E106), and WinUI's closed one (E56 to E58,
//! E61).

use super::models::{APP_KIT, GTK, WIN_UI, combo, rest};
use super::*;

use egui::{Key, Modifiers};

/// The drop-down under `model`, its list opened by Space and at rest.
fn opened(model: &str) -> Combo {
    let mut combo = combo(model, false).focused();
    combo.press(Key::Space);
    rest(&mut combo);
    assert!(combo.is_open(), "{model}: Space");
    combo
}

/// The text of the row with the focus.
fn focused(combo: &Combo) -> Option<&'static str> {
    let held = combo.ctx.memory(|m| m.focused())?;
    let rect = combo.ctx.read_response(held)?.rect;
    let holds = |text: &&str| combo.row(text).is_ok_and(|at| rect.contains(at));
    FRUITS.into_iter().find(holds)
}

/// The passes in which a typed word ends (E57).
fn pause(combo: &mut Combo) {
    for _ in 0..6 {
        combo.frame(idle());
    }
}

/// Keys pressed one after the other.
type Keys<'a> = &'a [(Key, Modifiers)];

/// The keys on GTK's open list with the row they leave the focus on and the one Return then
/// takes, "Banana" chosen before: the focus starts on the first row, an arrow marks it before it
/// moves, Tab leaves the mark (GN-86.2). Were the chosen row the one focused, the first Down would
/// take "Blueberry"; were Tab a Down, it would take the row it went to.
#[test]
fn the_keys_of_a_gtk_list_move_its_mark() {
    let (none, shift) = (Modifiers::NONE, Modifiers::SHIFT);
    let cases: [(Keys<'_>, &str, usize); 14] = [
        (&[], "Apple", 1),
        (&[(Key::ArrowDown, none)], "Apple", 0),
        (
            &[(Key::ArrowDown, none), (Key::ArrowDown, none)],
            "Banana",
            1,
        ),
        (&[(Key::ArrowUp, none)], "Apple", 0),
        (&[(Key::ArrowLeft, none)], "Apple", 0),
        (&[(Key::ArrowRight, none)], "Apple", 0),
        (&[(Key::Home, none)], "Apple", 0),
        (&[(Key::End, none)], "Banana split", 4),
        (
            &[(Key::End, none), (Key::ArrowDown, none)],
            "Banana split",
            4,
        ),
        (
            &[(Key::PageDown, none), (Key::PageDown, none)],
            "Banana split",
            4,
        ),
        (&[(Key::Space, none)], "Apple", 0),
        (&[(Key::Tab, none), (Key::Tab, none)], "Blueberry", 1),
        (&[(Key::Tab, shift)], "Banana split", 1),
        (&[(Key::Tab, shift), (Key::Tab, none)], "Apple", 1),
    ];
    for (keys, at, want) in cases {
        let mut list = opened(GTK);
        for &(key, held) in keys {
            list.press_with(key, held);
            rest(&mut list);
            assert_eq!((list.selected, list.is_open()), (1, true), "{keys:?}");
        }
        assert_eq!(focused(&list), Some(at), "{keys:?}");
        list.press(Key::Enter);
        rest(&mut list);
        assert_eq!((list.selected, list.is_open()), (want, false), "{keys:?}");
        assert!(list.has_focus(), "{keys:?}");
    }
    let mut list = opened(GTK);
    list.letter("c");
    list.press(Key::Enter);
    assert_eq!(list.selected, 1, "a letter");
}

/// Escape closes GTK's list and leaves the choice and the list's mark, which Return takes as the
/// list is opened again (GN-86.2). Were the mark put back, Return would take "Banana".
#[test]
fn a_gtk_list_keeps_its_mark_where_escape_closed_it() {
    let mut list = opened(GTK);
    for _ in 0..3 {
        list.press(Key::ArrowDown);
    }
    list.press(Key::Escape);
    rest(&mut list);
    assert_eq!((list.selected, list.is_open()), (1, false));
    assert!(list.has_focus());
    list.press(Key::Space);
    rest(&mut list);
    list.press(Key::Enter);
    assert_eq!((list.selected, list.is_open()), (2, false));
}

/// Each key on the closed WinUI drop-down, "Banana" chosen, with the row it chooses at once and
/// whether it opens the list (E56, E57). Were the keys egui's, Down would choose none; were they
/// Qt's, Page Down would choose the next row.
#[test]
fn the_keys_of_a_closed_win_ui_drop_down() {
    let (none, alt) = (Modifiers::NONE, Modifiers::ALT);
    for (key, held, want, opens) in [
        (Key::ArrowDown, none, 2, false),
        (Key::ArrowUp, none, 0, false),
        (Key::Home, none, 0, false),
        (Key::End, none, 4, false),
        (Key::PageDown, none, 1, false),
        (Key::PageUp, none, 1, false),
        (Key::Enter, none, 1, true),
        (Key::Space, none, 1, true),
        (Key::F4, none, 1, true),
        (Key::ArrowDown, alt, 1, true),
        (Key::ArrowUp, alt, 1, true),
    ] {
        let mut combo = combo(WIN_UI, false).focused();
        combo.press_with(key, held);
        assert_eq!(
            (combo.selected, combo.is_open()),
            (want, opens),
            "{key:?}, {held:?}"
        );
    }
    let mut combo = combo(WIN_UI, false).focused();
    for (letter, want) in [("b", 2), ("l", 2), ("x", 2)] {
        combo.letter(letter);
        assert_eq!(combo.selected, want, "{letter}");
    }
    // the word is open: Enter does nothing and Space is a letter of it
    combo.press(Key::Enter);
    combo.press(Key::Space);
    assert!(!combo.is_open());
    pause(&mut combo);
    combo.letter("b");
    assert_eq!(combo.selected, 4, "a new word");
    pause(&mut combo);
    combo.letter("B");
    assert_eq!(combo.selected, 1, "round the end");
}

/// The keys on WinUI's open list with the row they leave the focus on, the chosen one and whether
/// the list is open (E59, E103, E105). Were F4 or Tab to take the focused row, they would choose
/// "Blueberry"; were a letter to wait, "c" and F4 would leave "Banana" chosen.
#[test]
fn the_keys_of_an_open_win_ui_list() {
    let (none, alt) = (Modifiers::NONE, Modifiers::ALT);
    let down = (Key::ArrowDown, none);
    let cases: [(&str, Keys<'_>, Option<&str>, usize); 17] = [
        ("", &[], Some("Banana"), 1),
        ("", &[down], Some("Blueberry"), 1),
        ("", &[(Key::ArrowUp, none)], Some("Apple"), 1),
        ("", &[(Key::Home, none)], Some("Apple"), 1),
        ("", &[(Key::End, none), down], Some("Banana split"), 1),
        ("", &[(Key::PageDown, none)], Some("Banana split"), 1),
        ("", &[(Key::ArrowRight, none)], Some("Banana"), 1),
        ("", &[down, (Key::F4, alt)], Some("Blueberry"), 1),
        ("", &[down, (Key::Enter, none)], None, 2),
        ("", &[down, (Key::F4, none)], None, 1),
        ("", &[down, (Key::ArrowDown, alt)], None, 1),
        ("", &[down, (Key::ArrowUp, alt)], None, 1),
        ("", &[down, (Key::Escape, none)], None, 1),
        ("c", &[], Some("Cherry"), 3),
        ("c", &[(Key::F4, none)], None, 3),
        ("c", &[(Key::Escape, none)], None, 1),
        ("c", &[down, (Key::Enter, none)], None, 4),
    ];
    for (typed, keys, at, want) in cases {
        let mut list = opened(WIN_UI);
        if !typed.is_empty() {
            list.letter(typed);
        }
        for &(key, held) in keys {
            list.press_with(key, held);
        }
        rest(&mut list);
        let name = format!("{typed:?}, {keys:?}");
        assert_eq!(
            (list.selected, list.is_open()),
            (want, at.is_some()),
            "{name}"
        );
        match at {
            Some(_) => assert_eq!(focused(&list), at, "{name}"),
            None => assert!(list.has_focus(), "{name}"),
        }
    }
}

/// The pointer lights a row of WinUI's list and leaves the focus where it is, and a click chooses
/// (E60); a notch of the wheel over the closed drop-down chooses the next row where it has the
/// focus alone (E61).
#[test]
fn the_pointer_and_the_wheel_on_a_win_ui_drop_down() -> TestResult {
    let mut list = opened(WIN_UI);
    let cherry = list.row("Cherry")?;
    list.frame(moved(cherry));
    rest(&mut list);
    assert_eq!(focused(&list), Some("Banana"));
    list.click(cherry);
    rest(&mut list);
    assert_eq!((list.selected, list.is_open()), (3, false));
    assert!(list.has_focus());

    for (focused, want) in [(true, 2), (false, 1)] {
        let mut combo = combo(WIN_UI, false);
        if focused {
            combo = combo.focused();
        }
        combo.frame(moved(combo.rect.center()));
        combo.frame(egui::RawInput {
            events: vec![egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, -1.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            }],
            ..idle()
        });
        assert_eq!(combo.selected, want, "focused: {focused}");
    }
    Ok(())
}

/// No key goes past an open list, those its model does not read included, but a shortcut; the
/// Escape that closes it is used and the next one goes on (GN-86.4). Under a theme that states
/// none F5 and the first Escape go on, as before.
#[test]
fn an_open_list_has_the_keyboard_alone() {
    for model in [GTK, APP_KIT, WIN_UI, ""] {
        let own = !model.is_empty();
        let mut list = if own {
            opened(model)
        } else {
            let mut combo = Combo::of(installed(&NtTheme::preset(Preset::Ios13)), false).focused();
            combo.press(Key::Space);
            rest(&mut combo);
            combo
        };
        list.press(Key::F5);
        assert_eq!(list.passed.is_empty(), own, "{model}: F5");
        list.press_with(Key::S, Modifiers::CTRL);
        assert_eq!(list.passed, [Key::S], "{model}: Ctrl+S");
        assert!(list.is_open(), "{model}");
        list.press(Key::Escape);
        assert!(!list.is_open(), "{model}: Escape");
        assert_eq!(list.passed.is_empty(), own, "{model}: Escape");
        rest(&mut list);
        let _ = list.release(Key::Escape);
        list.press(Key::Escape);
        assert_eq!(list.passed, [Key::Escape], "{model}: the next Escape");
        // it does nothing on GTK's and WinUI's (GN-86.1, E56); AppKit's was not measured
        if [GTK, WIN_UI].contains(&model) {
            assert!(list.has_focus(), "{model}: the next Escape");
        }
    }
}

/// The Escape that closed WinUI's list does nothing more while it is held, nor at its release, of
/// the plain and of the editable drop-down (E120); pressed anew it goes on, and so it does held
/// where another widget has the focus. Were the closing press used alone, the next repeat would
/// close a dialog round the drop-down. Under GTK's model it goes on.
#[test]
fn a_held_escape_goes_no_further_than_win_uis_list() {
    for editable in [false, true] {
        let closed = |model: &str| {
            let mut list = combo(model, editable).focused();
            list.press(if model == WIN_UI { Key::F4 } else { Key::Space });
            rest(&mut list);
            list.press(Key::Escape);
            assert!(!list.is_open() && list.passed.is_empty(), "{model}");
            list
        };
        let mut list = closed(WIN_UI);
        for _ in 0..3 {
            list.press(Key::Escape);
            assert!(list.passed.is_empty(), "editable: {editable}, held");
            assert!(list.has_focus(), "editable: {editable}, held");
        }
        assert!(!list.release(Key::Escape), "editable: {editable}");
        list.press(Key::Escape);
        assert_eq!(list.passed, [Key::Escape], "editable: {editable}, anew");

        let mut list = closed(WIN_UI);
        list.ctx.memory_mut(|m| m.surrender_focus(list.id));
        list.frame(idle());
        list.press(Key::Escape);
        assert_eq!(list.passed, [Key::Escape], "editable: {editable}, left");

        if !editable {
            let mut list = closed(GTK);
            list.press(Key::Escape);
            assert_eq!(list.passed, [Key::Escape], "GTK");
        }
    }
}

/// The keys of one pass act on GTK's list in the order they came: Space marks the first row and
/// Down the next one, which Return takes. Were the keys taken out of the input before the others
/// the first, Down would mark the first row and Space leave it.
#[test]
fn the_keys_of_one_pass_keep_their_order() {
    let mut list = combo(GTK, false).focused();
    list.selected = 3;
    list.press(Key::Space);
    rest(&mut list);
    let mut keys = pressed(Key::Space);
    keys.events.extend(pressed(Key::ArrowDown).events);
    list.frame(keys);
    rest(&mut list);
    list.press(Key::Enter);
    assert_eq!((list.selected, list.is_open()), (1, false));
}

/// So do those on AppKit's list: Down and then "c" go to "Cherry". Were the letters heard before
/// the arrows, Down would go on from there to "Banana split".
#[test]
fn a_letter_after_an_arrow_comes_after_it_in_an_app_kit_list() {
    let mut list = opened(APP_KIT);
    let mut keys = pressed(Key::ArrowDown);
    keys.events.push(egui::Event::Text("c".to_owned()));
    list.frame(keys);
    rest(&mut list);
    list.press(Key::Enter);
    assert_eq!((list.selected, list.is_open()), (3, false));
}

/// On WinUI's closed drop-down whose number is no row's Down chooses the first row, as where none
/// is chosen. Were the number taken for a row past the last one, Down would choose none.
#[test]
fn a_number_that_is_no_rows_is_none_chosen() {
    let mut combo = combo(WIN_UI, false).focused();
    combo.selected = FRUITS.len();
    combo.press(Key::ArrowDown);
    assert_eq!(combo.selected, 0);
}

/// Up and Down move the focus from GTK's closed drop-down to its neighbours (GN-86.1), and Tab
/// from WinUI's open list goes on to the next control, choosing nothing (E103). Were GTK's Down
/// used, the focus would stay; were WinUI's Tab the list's, too.
#[test]
fn the_focus_goes_on_to_the_neighbour() {
    for (model, keys, held, to) in [
        (GTK, &[Key::ArrowUp][..], Modifiers::NONE, 0),
        (GTK, &[Key::ArrowDown][..], Modifiers::NONE, 2),
        (WIN_UI, &[Key::F4, Key::Tab][..], Modifiers::NONE, 2),
        (WIN_UI, &[Key::F4, Key::Tab][..], Modifiers::SHIFT, 0),
    ] {
        let ctx = installed(&patched_theme(Preset::KdeBreeze, model));
        let mut selected = 1;
        let mut ids = [egui::Id::NULL; 3];
        let mut step = |input: egui::RawInput| {
            let _ = pass(&ctx, input, |ui| {
                let before = ui.button("before").id;
                let combo = ComboBox::from_id_salt("fruits").show_index(
                    ui,
                    &mut selected,
                    FRUITS.len(),
                    |row| FRUITS[row],
                );
                ids = [before, combo.id, ui.button("after").id];
            });
            ids
        };
        let [_, combo, _] = step(idle());
        ctx.memory_mut(|m| m.request_focus(combo));
        for _ in 0..2 {
            step(idle());
        }
        for &key in keys {
            let mut input = pressed(key);
            for event in &mut input.events {
                if let (egui::Event::Key { modifiers, .. }, Key::Tab) = (event, key) {
                    *modifiers = held;
                }
            }
            step(input);
            for _ in 0..3 {
                step(idle());
            }
        }
        let ids = step(idle());
        let focused = ctx.memory(|m| m.focused());
        assert_eq!(focused, Some(ids[to]), "{model}: {keys:?}, {held:?}");
        assert_eq!(selected, 1, "{model}: {keys:?}");
    }
}

/// WinUI's editable drop-down: a letter completes the text with the first row that begins so, the
/// added part selected, so that the next one takes its place, and Escape brings back the text
/// the field took the focus with (E58). Were nothing selected, "x" would stand after "Cherry".
#[test]
fn a_win_ui_field_completes_what_is_typed() {
    let mut field = combo(WIN_UI, true).focused();
    field.press_with(Key::A, Modifiers::COMMAND);
    field.letter("c");
    assert_eq!(field.text, "Cherry");
    field.letter("x");
    assert_eq!(field.text, "Cx");
    field.press(Key::Escape);
    assert_eq!(field.text, "Banana");
    assert!(field.has_focus() && field.passed.is_empty(), "Escape");
}

/// The keys of the open list of WinUI's editable drop-down with the text they leave (E104): a key
/// that moves writes its row into the text, F4 and Enter close with it, Escape brings back the
/// opening's. Were they the plain drop-down's, F4 would leave "Banana".
#[test]
fn the_open_list_of_a_win_ui_field() {
    let (none, alt) = (Modifiers::NONE, Modifiers::ALT);
    for (keys, want, open) in [
        (&[(Key::ArrowDown, none)][..], "Blueberry", true),
        (&[(Key::ArrowUp, alt)][..], "Apple", true),
        (
            &[(Key::ArrowDown, none), (Key::F4, none)][..],
            "Blueberry",
            false,
        ),
        (
            &[(Key::ArrowDown, none), (Key::Enter, none)][..],
            "Blueberry",
            false,
        ),
        (
            &[(Key::ArrowDown, none), (Key::Escape, none)][..],
            "Banana",
            false,
        ),
    ] {
        let mut field = combo(WIN_UI, true).focused();
        field.press(Key::ArrowDown);
        rest(&mut field);
        assert!(field.is_open() && field.text == "Banana", "Down opens");
        for &(key, held) in keys {
            field.press_with(key, held);
            assert!(!field.activated, "{keys:?}");
        }
        assert_eq!(
            (field.text.as_str(), field.is_open()),
            (want, open),
            "{keys:?}"
        );
        rest(&mut field);
        assert!(field.has_focus(), "{keys:?}");
    }
    let mut field = combo(WIN_UI, true).focused();
    field.press(Key::F4);
    rest(&mut field);
    field.letter("z");
    field.press(Key::Enter);
    assert!(field.activated && !field.is_open(), "a text of no row's");
}
