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

/// Under GTK's model Alt+Down opens the closed list from the text and the arrow, the focus on its
/// first row, Space and Enter from the arrow alone; Down and Up take the word after and before,
/// nothing selected, the cursor at the start, the focus where it was; F4 does nothing (GN-92.26).
/// egui's own way would open nothing from the text and move its focus on by Down from the arrow.
#[test]
fn the_keys_of_a_gtk_field_take_a_word_or_open_its_list() -> TestResult {
    let (none, alt) = (Modifiers::NONE, Modifiers::ALT);
    for (on_arrow, key, modifiers, want, opens) in [
        (false, Key::ArrowDown, alt, "Banana", true),
        (true, Key::ArrowDown, alt, "Banana", true),
        (true, Key::Space, none, "Banana", true),
        (true, Key::Enter, none, "Banana", true),
        (false, Key::ArrowDown, none, "Blueberry", false),
        (true, Key::ArrowDown, none, "Blueberry", false),
        (false, Key::ArrowUp, none, "Apple", false),
        (true, Key::ArrowUp, none, "Apple", false),
        (false, Key::F4, none, "Banana", false),
        (true, Key::F4, none, "Banana", false),
    ] {
        let case = format!("{key:?} with {modifiers:?}, on the arrow: {on_arrow}");
        let mut field = caret_at_two(combo(GTK, true), true);
        if on_arrow {
            field.press(Key::Tab);
            rest(&mut field);
        }
        let at = if on_arrow {
            field.id.with("arrow")
        } else {
            field.id
        };
        assert_eq!(held(&field), Some(at), "{case}: the Tab stop");
        field.press_with(key, modifiers);
        rest(&mut field);
        let after = (field.text.as_str(), field.is_open());
        assert_eq!(after, (want, opens), "{case}");
        if opens {
            let row = held(&field).and_then(|row| field.ctx.read_response(row));
            let row = row.ok_or(format!("{case}: no row has the focus"))?.rect;
            assert!(row.contains(field.row("Apple")?), "{case}: {row:?}");
            field.press(Key::Escape);
            rest(&mut field);
            assert!(field.has_focus() && !field.is_open(), "{case}: Escape");
            assert_eq!(selected(&field), Some((0, 6)), "{case}: Escape");
        } else {
            assert_eq!(held(&field), Some(at), "{case}: the focus");
            if key != Key::F4 {
                assert_eq!(selected(&field), Some((0, 0)), "{case}: the cursor");
            }
        }
    }
    Ok(())
}

/// A press let go beside GTK's arrow opens nothing and leaves the focus on the arrow, whose keys
/// work then (GN-92.23).
#[test]
fn a_press_let_go_beside_a_gtk_arrow_leaves_it_the_focus() -> TestResult {
    for (key, want, opens) in [
        (Key::Space, "Banana", true),
        (Key::Enter, "Banana", true),
        (Key::ArrowDown, "Blueberry", false),
    ] {
        let mut field = caret_at_two(combo(GTK, true), true);
        let (arrow, beside) = (opener(&field)?, egui::pos2(400.0, 300.0));
        field.frame(moved(arrow));
        field.frame(pointer(arrow, true));
        field.frame(moved(beside));
        field.frame(pointer(beside, false));
        rest(&mut field);
        assert!(!field.is_open(), "{key:?}: let go beside it");
        assert_eq!(held(&field), Some(field.id.with("arrow")), "{key:?}");
        assert_eq!(selected(&field), Some((2, 2)), "{key:?}: the cursor");
        field.press(key);
        rest(&mut field);
        let after = (field.text.as_str(), field.is_open());
        assert_eq!(after, (want, opens), "{key:?}");
    }
    Ok(())
}

/// A press beside GTK's open list, on the window, the field's own text or its arrow, closes it at
/// the press, the focus in the field, all of its text selected, and reaches nothing: the release
/// on the arrow does not open it again (GN-92.24, GN-92.25). Under egui's own rule the list would
/// be open until the release, and the cursor at the press in the text.
#[test]
fn a_press_beside_a_gtk_list_closes_it_and_does_nothing_else() -> TestResult {
    for place in ["the window", "the text", "the arrow"] {
        let mut field = caret_at_two(combo(GTK, true), true);
        let arrow = opener(&field)?;
        let at = match place {
            "the window" => egui::pos2(400.0, 300.0),
            "the text" => field.rect.left_center() + egui::vec2(20.0, 0.0),
            _ => arrow,
        };
        field.click(arrow);
        rest(&mut field);
        assert!(field.is_open(), "{place}: open");
        field.frame(moved(at));
        field.frame(pointer(at, true));
        field.frame(idle());
        for when in ["the press", "the release"] {
            assert!(!field.is_open() && field.has_focus(), "{place}: {when}");
            assert_eq!(selected(&field), Some((0, 6)), "{place}: {when}");
            field.frame(pointer(at, false));
            rest(&mut field);
        }
        field.click(arrow);
        rest(&mut field);
        assert!(field.is_open(), "{place}: a later click works as any");
    }
    Ok(())
}

/// The press of another button than the left one beside GTK's open list closes it and goes on,
/// release and all, where the left one's is used up. Were every button's taken, the window would
/// not hear the right one's.
#[test]
fn another_button_s_press_beside_a_gtk_list_goes_on() -> TestResult {
    use egui::PointerButton::{Middle, Primary, Secondary};
    for (button, goes_on) in [(Primary, false), (Secondary, true), (Middle, true)] {
        let mut field = caret_at_two(combo(GTK, true), true);
        let arrow = opener(&field)?;
        field.click(arrow);
        rest(&mut field);
        assert!(field.is_open(), "{button:?}: open");
        let at = egui::pos2(400.0, 300.0);
        for pressed in [true, false] {
            let event = egui::Event::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            };
            field.frame(egui::RawInput {
                events: vec![egui::Event::PointerMoved(at), event],
                ..idle()
            });
            let heard = field.ctx.input(|i| {
                i.events.iter().any(|event| {
                    matches!(event, egui::Event::PointerButton { button: b, .. } if *b == button)
                })
            });
            assert_eq!(heard, goes_on, "{button:?}, pressed: {pressed}");
            assert!(!field.is_open(), "{button:?}, pressed: {pressed}");
            assert_eq!(field.text, "Banana", "{button:?}, pressed: {pressed}");
            if pressed {
                assert!(field.has_focus(), "{button:?}: the focus");
                assert_eq!(selected(&field), Some((0, 6)), "{button:?}: the text");
            }
        }
    }
    Ok(())
}

/// A field under GTK's model with the focus on its arrow (`on_arrow`) or in its text, the cursor
/// after the second letter, `text` in it as the application's and the rows of `off` disabled.
fn word_at(text: &str, off: &[usize], on_arrow: bool) -> Combo {
    let mut field = combo(GTK, true);
    for row in off {
        field.rows[*row] = Item::from(FRUITS[*row]).enabled(false);
    }
    field.text = text.to_owned();
    field.frame(idle());
    let mut field = caret_at_two(field, true);
    if on_arrow {
        field.press(Key::Tab);
        rest(&mut field);
    }
    let at = if on_arrow {
        field.id.with("arrow")
    } else {
        field.id
    };
    assert_eq!(held(&field), Some(at), "{text}, on the arrow: {on_arrow}");
    field
}

/// Down on the last enabled word of a closed field under GTK's model and Up on the first change
/// nothing; Page Up takes the first and Page Down the last, from the text and the arrow, Home and
/// End so on the arrow alone; Up and Down pass disabled rows, also from one the application chose
/// (GN-92.31, GN-92.35). The word taken has nothing selected and the cursor at its start, and the
/// focus stays.
#[test]
fn the_keys_at_the_ends_of_a_gtk_field_s_list() {
    let off: &[usize] = &[0, 2, 4];
    for on_arrow in [false, true] {
        let all: &[(&str, &[usize], Key, Option<&str>)] = &[
            ("Banana split", &[], Key::ArrowDown, None),
            ("Apple", &[], Key::ArrowUp, None),
            ("Cherry", off, Key::ArrowDown, None),
            ("Banana", off, Key::ArrowUp, None),
            ("Banana", off, Key::ArrowDown, Some("Cherry")),
            ("Cherry", off, Key::ArrowUp, Some("Banana")),
            ("Blueberry", off, Key::ArrowDown, Some("Cherry")),
            ("Blueberry", &[], Key::PageUp, Some("Apple")),
            ("Blueberry", &[], Key::PageDown, Some("Banana split")),
            ("Blueberry", off, Key::PageUp, Some("Banana")),
            ("Blueberry", off, Key::PageDown, Some("Cherry")),
        ];
        let ends: &[(&str, &[usize], Key, Option<&str>)] = &[
            ("Blueberry", &[], Key::Home, Some("Apple")),
            ("Blueberry", off, Key::End, Some("Cherry")),
        ];
        for (text, off, key, want) in all.iter().chain(ends.iter().filter(|_| on_arrow)) {
            let case = format!("{key:?} on {text}, off {off:?}, on the arrow: {on_arrow}");
            let mut field = word_at(text, off, on_arrow);
            let at = held(&field);
            field.press(*key);
            assert_eq!(field.changed, want.is_some(), "{case}");
            rest(&mut field);
            assert_eq!(field.text, want.unwrap_or(text), "{case}");
            assert!(!field.is_open(), "{case}");
            assert_eq!(held(&field), at, "{case}: the focus");
            let caret = if want.is_some() { 0 } else { 2 };
            assert_eq!(selected(&field), Some((caret, caret)), "{case}");
        }
    }
    for (key, caret) in [(Key::Home, 0), (Key::End, 9)] {
        let mut field = word_at("Blueberry", &[], false);
        field.press(key);
        rest(&mut field);
        assert_eq!(field.text, "Blueberry", "{key:?} in the text");
        assert_eq!(selected(&field), Some((caret, caret)), "{key:?}");
    }
}

/// A text typed in a field under GTK's model, one that equals a row's and an empty one too, is no
/// row's: Down takes the first word, then the second, Up the last, then the last but one, from the
/// text and the arrow (GN-92.32). One the application set is the row's it equals. Were the typed
/// one looked for, Down would go from "Blueberry" to "Cherry".
#[test]
fn a_text_typed_in_a_gtk_field_is_no_row_s() {
    for typed in ["Xyz", "App", "Blueberry", ""] {
        for on_arrow in [false, true] {
            for (key, want) in [
                (Key::ArrowDown, ["Apple", "Banana"]),
                (Key::ArrowUp, ["Banana split", "Cherry"]),
            ] {
                let case = format!("{key:?} on {typed:?}, on the arrow: {on_arrow}");
                let mut field = word_at("Banana", &[], false);
                if typed.is_empty() {
                    field.press_with(Key::A, Modifiers::COMMAND);
                    field.press(Key::Backspace);
                } else {
                    type_over(&mut field, typed);
                }
                assert_eq!(field.text, typed, "{case}");
                if on_arrow {
                    field.press(Key::Tab);
                }
                rest(&mut field);
                let at = held(&field);
                for want in want {
                    field.press(key);
                    rest(&mut field);
                    assert_eq!(field.text, want, "{case}");
                    assert_eq!(selected(&field), Some((0, 0)), "{case}");
                    assert_eq!(held(&field), at, "{case}: the focus");
                }
            }
        }
    }
    let mut field = word_at("Blueberry", &[], false);
    field.press(Key::ArrowDown);
    assert_eq!(field.text, "Cherry", "the application's text");
}

/// In the text of a field under GTK's model Space is a letter and Enter leaves the text, the
/// cursor and the focus and is told as [`Edited::activated`](crate::combo_box::Edited); neither
/// opens the list (GN-92.33). Under egui's own rule Enter would take the focus away.
#[test]
fn space_and_enter_in_a_gtk_field_s_text() {
    let mut field = word_at("Banana", &[], false);
    field.press(Key::Enter);
    assert!(field.activated, "Enter");
    rest(&mut field);
    assert!(!field.is_open() && field.has_focus(), "Enter");
    assert_eq!(field.text, "Banana", "Enter");
    assert_eq!(selected(&field), Some((2, 2)), "Enter");
    let mut events = pressed(Key::Space).events;
    events.push(egui::Event::Text(" ".to_owned()));
    field.frame(egui::RawInput { events, ..idle() });
    rest(&mut field);
    assert!(!field.is_open() && field.has_focus(), "Space");
    assert_eq!(field.text, "Ba nana");
    field.press(Key::ArrowDown);
    assert_eq!(field.text, "Apple", "no row chosen after it");
}

/// In the open list of a field under GTK's model the focus starts on the first enabled row, goes
/// past disabled ones and stops at the last and the first (GN-92.35). By egui's own rule Up on the
/// first row would take it to the field above the list.
#[test]
fn the_focus_in_a_gtk_field_s_list_stays_in_it() {
    let mut field = word_at("Cherry", &[0, 2, 4], true);
    field.press_with(Key::ArrowDown, Modifiers::ALT);
    rest(&mut field);
    let mut at = None;
    for (key, want) in [
        (None, "Banana"),
        (Some(Key::ArrowUp), "Banana"),
        (Some(Key::ArrowDown), "Cherry"),
        (Some(Key::ArrowDown), "Cherry"),
        (Some(Key::ArrowUp), "Banana"),
    ] {
        if let Some(key) = key {
            field.press(key);
            rest(&mut field);
        }
        assert!(field.is_open(), "{key:?} after {at:?}");
        let row = held(&field).and_then(|row| field.ctx.read_response(row));
        let row = row.map(|row| row.rect);
        let place = field.row(want);
        let on = place.is_ok_and(|place| row.is_some_and(|row| row.contains(place)));
        assert!(on, "{key:?} after {at:?}: {want}, {row:?}");
        at = Some(want);
    }
}

/// Enter or Space held on the arrow under GTK's model opens the list and takes nothing of it; let
/// go and pressed again it takes the first row. Were the repeats egui's clicks, the first one
/// would take "Apple".
#[test]
fn a_key_held_on_a_gtk_arrow_takes_no_row() {
    for key in [Key::Enter, Key::Space] {
        let mut field = word_at("Banana", &[], true);
        field.press(key);
        for _ in 0..4 {
            // a press with no release before it is a repeat
            field.press(key);
            assert!(field.is_open(), "{key:?} held");
        }
        rest(&mut field);
        assert_eq!((field.text.as_str(), field.is_open()), ("Banana", true));
        let _ = field.release(key);
        field.press(key);
        rest(&mut field);
        assert_eq!(
            (field.text.as_str(), field.is_open()),
            ("Apple", false),
            "{key:?} pressed again"
        );
    }
}

/// A press on GTK's arrow drawn to where a row stands in the open list opens nothing while it is
/// held, nor where it is let go there; drawn back onto the arrow its release opens the list
/// (GN-92.34).
#[test]
fn a_press_drawn_from_a_gtk_arrow_opens_at_its_release_on_it() -> TestResult {
    for back in [false, true] {
        let mut field = word_at("Banana", &[], false);
        let arrow = opener(&field)?;
        let row = field.rect.left_bottom() + egui::vec2(20.0, 30.0);
        field.frame(moved(arrow));
        field.frame(pointer(arrow, true));
        field.frame(moved(row));
        rest(&mut field);
        assert!(!field.is_open(), "held");
        let at = if back { arrow } else { row };
        field.frame(moved(at));
        field.frame(pointer(at, false));
        rest(&mut field);
        assert_eq!(field.is_open(), back, "back: {back}");
        assert_eq!(field.text, "Banana", "back: {back}");
        if !back {
            assert_eq!(held(&field), Some(field.id.with("arrow")));
            assert_eq!(selected(&field), Some((2, 2)));
        }
    }
    Ok(())
}

/// A row of GTK's editable list is taken, and the list closed, at the press (GN-92.29), where
/// egui's click takes it at the release; the release does nothing more.
#[test]
fn a_row_of_a_gtk_field_is_taken_at_the_press() -> TestResult {
    for want in ["Cherry", "Banana"] {
        let mut field = caret_at_two(combo(GTK, true), false);
        let arrow = opener(&field)?;
        field.click(arrow);
        rest(&mut field);
        let row = field.row(want)?;
        field.frame(moved(row));
        field.frame(idle());
        field.frame(pointer(row, true));
        field.frame(idle());
        for when in ["the press", "the release"] {
            let now = (field.text.as_str(), field.is_open(), field.has_focus());
            assert_eq!(now, (want, false, true), "{when}");
            assert_eq!(selected(&field), Some((0, want.len())), "{when}");
            field.frame(pointer(row, false));
            rest(&mut field);
        }
    }
    Ok(())
}

/// GTK's editable list marks the row with the focus alone, in the pointer's fill: the first as it
/// opens, whatever is chosen, a typed text that is no row's too, which stays (GN-92.27). The
/// chosen row would be lit beside it else.
#[test]
fn a_gtk_field_s_list_marks_the_row_with_the_focus() -> TestResult {
    for typed in [None, Some("Xyz")] {
        let mut field = caret_at_two(combo(GTK, true), true);
        if let Some(typed) = typed {
            type_over(&mut field, typed);
        }
        field.press_with(Key::ArrowDown, Modifiers::ALT);
        rest(&mut field);
        let now = (field.is_open(), field.has_focus());
        assert_eq!(now, (true, false), "{typed:?}: open");
        assert_eq!(field.current()?, ["Apple"], "{typed:?}: open");
        field.press(Key::ArrowDown);
        rest(&mut field);
        assert_eq!(field.current()?, ["Banana"], "{typed:?}: Down");
        field.press(Key::Escape);
        rest(&mut field);
        let want = typed.unwrap_or("Banana");
        assert_eq!(field.text, want);
        assert_eq!(selected(&field), Some((0, want.len())), "{typed:?}");
    }
    Ok(())
}

/// The focus rings drawn inside the box of `field`: the lines 2 wide with nothing in them.
fn rings_in(field: &Combo) -> Vec<(egui::Rect, egui::CornerRadius)> {
    rects(&field.out)
        .into_iter()
        .filter(|s| {
            s.stroke.width == 2.0
                && s.fill == egui::Color32::TRANSPARENT
                && field.rect.expand(1.0).contains_rect(s.rect)
        })
        .map(|s| (s.rect, s.corner_radius))
        .collect()
}

/// adwaita's ring stands inside the part with the focus, the text's or the arrow's, 36 wide, with
/// square corners where the two meet, never round both, and there is none while the list is open
/// (GN-92.28). A ring of the field's whole box would end at its trailing edge.
#[test]
fn adwaita_rings_the_field_s_part_with_the_focus() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    let mut field = Combo::of(installed_still(&theme), true).focused();
    rest(&mut field);
    let meets = field.rect.right() - 36.0;
    let near = |a: egui::Rect, b: egui::Rect| {
        (a.min - b.min).abs().max_elem() <= 1.0 && (a.max - b.max).abs().max_elem() <= 1.0
    };
    let text = rings_in(&field);
    let [(at, corners)] = text.as_slice() else {
        return Err(format!("the text's rings: {text:?}").into());
    };
    let part = field.rect.with_max_x(meets);
    assert!(near(*at, part.expand(-2.0)), "{at:?} in {part:?}");
    assert_eq!((corners.ne, corners.se), (0, 0), "{corners:?}");
    assert!(corners.nw > 0 && corners.sw > 0, "{corners:?}");

    field.press(Key::Tab);
    rest(&mut field);
    let arrow = rings_in(&field);
    let [(at, corners)] = arrow.as_slice() else {
        return Err(format!("the arrow's rings: {arrow:?}").into());
    };
    let part = field.rect.with_min_x(meets);
    assert!(near(*at, part.expand(-2.0)), "{at:?} in {part:?}");
    assert_eq!((corners.nw, corners.sw), (0, 0), "{corners:?}");
    assert!(corners.ne > 0 && corners.se > 0, "{corners:?}");

    field.press_with(Key::ArrowDown, Modifiers::ALT);
    rest(&mut field);
    assert!(field.is_open());
    assert_eq!(rings_in(&field), [], "the list open");
    Ok(())
}

/// adwaita rings the arrow a press gave the focus where a key was pressed last before it, though the
/// pointer moved between, and not after another press (GN-92.28). By the connector's own rule a
/// press would never ring it.
#[test]
fn a_press_after_a_key_rings_adwaita_s_arrow() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    for (key, pressed_before, rings) in [(true, false, 1), (true, true, 0), (false, false, 0)] {
        let case = format!("a key {key}, then a press {pressed_before}");
        let mut field = Combo::of(installed_still(&theme), true).focused();
        if key {
            field.press(Key::Home);
        }
        if pressed_before {
            field.click(field.rect.left_center() + egui::vec2(20.0, 0.0));
        }
        let arrow = opener(&field)?;
        field.frame(moved(arrow - egui::vec2(0.0, 2.0)));
        field.frame(moved(arrow));
        field.frame(pointer(arrow, true));
        field.frame(idle());
        assert_eq!(held(&field), Some(field.id.with("arrow")), "{case}");
        let drawn = rings_in(&field);
        assert_eq!(drawn.len(), rings, "{case}: {drawn:?}");
        let meets = field.rect.right() - 36.0;
        assert!(
            drawn.iter().all(|(ring, _)| ring.left() >= meets),
            "{case}: {drawn:?}"
        );
    }
    Ok(())
}

/// adwaita fills the arrow's part of the field, 36 wide, at its end and as high as it, in one colour
/// under the pointer and in another pressed, which stays while the list is open, and not at all at
/// rest (GN-92.28). Asked without `WidgetState::OPEN` it would be bare while the list is open.
#[test]
fn adwaita_fills_the_arrow_s_part() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    let r = light(&theme);
    let fill = |state| -> Result<egui::Color32, String> {
        let area = r.combo_box.edit_arrow_button(state);
        native_theme_egui::fill_of(&area, "combo_box.edit_arrow_button.fill")
            .map_err(|e| format!("{e:?}"))?
            .ok_or(format!("no fill at {state:?}"))
    };
    let hover = fill(WidgetState::HOVER)?;
    let pressed = fill(WidgetState::HOVER | WidgetState::PRESSED)?;
    let open = fill(WidgetState::OPEN)?;
    assert!(hover != pressed && pressed == open, "the case");
    let mut field = Combo::of(installed_still(&theme), true);
    let arrow = opener(&field)?;
    let away = egui::pos2(400.0, 300.0);
    let boxes = |field: &Combo| -> Vec<(egui::Rect, egui::Color32)> {
        rects(&field.out)
            .into_iter()
            .filter(|s| [hover, open].contains(&s.fill) && (s.rect.width() - 36.0).abs() <= 1.0)
            .map(|s| (s.rect, s.fill))
            .collect()
    };
    field.frame(moved(away));
    rest(&mut field);
    assert_eq!(boxes(&field), [], "at rest");
    for (input, fill, case) in [
        (moved(arrow), hover, "under the pointer"),
        (pointer(arrow, true), pressed, "pressed"),
        (pointer(arrow, false), open, "open"),
        (moved(away), open, "open, the pointer away"),
    ] {
        field.frame(input);
        rest(&mut field);
        let found = boxes(&field);
        let [(at, drawn)] = found.as_slice() else {
            return Err(format!("{case}: {found:?}").into());
        };
        assert_eq!(*drawn, fill, "{case}");
        let whole = field.rect;
        for (at, edge) in [
            (at.right(), whole.right()),
            (at.top(), whole.top()),
            (at.bottom(), whole.bottom()),
        ] {
            assert!((at - edge).abs() <= 1.0, "{case}: {found:?} in {whole:?}");
        }
    }
    assert!(field.is_open());
    Ok(())
}

/// windows-11 fills a box of its own behind the arrow, 30 wide, 4 from the field's edges, under
/// the pointer on the arrow and pressed, and none elsewhere (W-129). Without
/// `combo_box.edit_arrow_button` read there would be none at all.
#[test]
fn a_windows_field_s_arrow_has_its_box_under_the_pointer() -> TestResult {
    let theme = NtTheme::preset(Preset::Windows11);
    let r = light(&theme);
    let fill = |state| -> Result<egui::Color32, String> {
        let area = r.combo_box.edit_arrow_button(state);
        native_theme_egui::fill_of(&area, "combo_box.edit_arrow_button.fill")
            .map_err(|e| format!("{e:?}"))?
            .ok_or(format!("no fill at {state:?}"))
    };
    let mut field = Combo::of(installed_still(&theme), true);
    let arrow = opener(&field)?;
    let text = field.rect.left_center() + egui::vec2(20.0, 0.0);
    let boxes = |field: &Combo, fill: egui::Color32| -> Vec<egui::Rect> {
        rects(&field.out)
            .into_iter()
            .filter(|s| s.fill == fill && (s.rect.width() - 30.0).abs() <= 1.0)
            .map(|s| s.rect)
            .collect()
    };
    let hover = fill(WidgetState::HOVER)?;
    let pressed = fill(WidgetState::HOVER | WidgetState::PRESSED)?;
    field.frame(moved(text));
    rest(&mut field);
    assert_eq!(boxes(&field, hover), [], "the pointer on the text");
    for (input, fill, case) in [
        (moved(arrow), hover, "the pointer on it"),
        (pointer(arrow, true), pressed, "pressed"),
    ] {
        field.frame(input);
        rest(&mut field);
        let found = boxes(&field, fill);
        let [at] = found.as_slice() else {
            return Err(format!("{case}: {found:?}").into());
        };
        let inside = field.rect.shrink(4.0);
        assert!((at.right() - inside.right()).abs() <= 1.0, "{case}: {at:?}");
        assert!((at.top() - inside.top()).abs() <= 1.0, "{case}: {at:?}");
        assert!(
            (at.bottom() - inside.bottom()).abs() <= 1.0,
            "{case}: {at:?}"
        );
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
        field.frame(pointer(arrow, true));
        rest(&mut field);
        assert!(field.is_open(), "{focused}: the second press");
        field.frame(pointer(arrow, false));
        rest(&mut field);
        let now = (field.is_open(), field.has_focus());
        assert_eq!(now, (false, true), "{focused}: closed");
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

/// The part added to a letter with an accent, typed with it, without it, or one after the other,
/// is selected from the row's next letter on, the row's own accent written with its letter or
/// behind it. Were the cursor left where it was typed, an accent typed by itself would leave the
/// "v" out, and the one behind a row's letter would stand in the selection.
#[test]
fn an_accented_letter_completes_from_the_next_one() {
    for row in ["Évora", "E\u{301}vora"] {
        let end = row.chars().count();
        for typed in [&["e"][..], &["é"], &["e", "\u{301}"]] {
            let case = format!("{typed:?} on {row:?}");
            let mut field = combo(WIN_UI, true).focused();
            field.rows[3] = Item::from(row);
            field.press_with(Key::A, Modifiers::COMMAND);
            for letter in typed {
                field.letter(letter);
            }
            assert_eq!(field.text, row, "{case}");
            assert_eq!(selected(&field), Some((end - 4, end)), "{case}: \"vora\"");
        }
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
