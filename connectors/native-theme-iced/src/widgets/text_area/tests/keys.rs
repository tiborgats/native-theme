//! The keys of a text area by the platform `text_area.interaction` names.

use iced_core::keyboard::Modifiers;
use native_theme::{InputInteraction, Preset, Theme as Stated, ThemeContext};

use super::*;
use crate::widgets::drop_down::tests::held_key;
use crate::widgets::text_field::tests::Clip;

/// macos-tahoe with its areas' interaction `rule`.
fn theme(rule: InputInteraction) -> ResolvedTheme {
    let mut r = Stated::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
    r.text_area.interaction = Some(rule);
    r
}

/// What `named` does to a focused area of `text` under `rule`, the cursor at
/// `cursor`, the clipboard "CLIP": the actions sent, whether the key was the
/// area's, whether it keeps the focus, and the clipboard.
fn pressed(
    rule: InputInteraction,
    text: &str,
    cursor: text_editor::Cursor,
    (named, modifiers): (Named, Modifiers),
) -> Result<(Vec<Action>, bool, bool, Option<String>), String> {
    let r = theme(rule);
    let mut content = Content::with_text(text);
    content.move_to(cursor);
    let sent = Sent::default();
    let mut window = Window::new(logged(&r, &content, &sent)?, SIZE)?;
    window.focus(ID);
    let _ = window.redraw_at(Instant::now());
    let mut clip = Clip(Some("CLIP".to_owned()));
    let key = held_key(keyboard::Key::Named(named), None, false, modifiers);
    let handled = window.event_with(key, mouse::Cursor::Unavailable, &mut clip);
    let keeps = focused(&window.tree);
    drop(window);
    Ok((sent.take(), handled.captured, keeps, clip.0))
}

fn caret(line: usize, column: usize) -> text_editor::Cursor {
    text_editor::Cursor {
        position: Position { line, column },
        selection: None,
    }
}

/// Escape goes on and the area keeps the focus under every platform's rule
/// (F2I-2.5; in GTK's and WinUI's the connector's choice). iced's own area
/// gives the focus up.
#[test]
fn escape_is_left_to_the_areas_parent() -> TestResult {
    for rule in [
        InputInteraction::QLineEdit,
        InputInteraction::GtkEntry,
        InputInteraction::NsTextField,
        InputInteraction::WinUiTextBox,
    ] {
        let escape = (Named::Escape, Modifiers::empty());
        let (sent, captured, keeps, _) = pressed(rule, "one\ntwo", caret(0, 1), escape)?;
        assert_eq!((sent, captured, keeps), (vec![], false, true), "{rule:?}");
    }
    Ok(())
}

/// WinUI's Ctrl+Insert, Shift+Insert and Shift+Delete copy, paste and cut in
/// an area as in a field (E67); iced's own Insert does nothing.
#[test]
fn winuis_insert_and_delete_copy_paste_and_cut() -> TestResult {
    let beta = text_editor::Cursor {
        position: Position {
            line: 0,
            column: 10,
        },
        selection: Some(Position { line: 0, column: 6 }),
    };
    let press = |key| {
        pressed(
            InputInteraction::WinUiTextBox,
            "alpha beta gamma",
            beta,
            key,
        )
    };
    let (sent, _, _, clip) = press((Named::Insert, Modifiers::CTRL))?;
    assert_eq!((sent, clip.as_deref()), (vec![], Some("beta")));
    let (sent, _, _, _) = press((Named::Insert, Modifiers::SHIFT))?;
    assert!(
        matches!(sent.as_slice(), [Action::Edit(text_editor::Edit::Paste(text))] if text.as_str() == "CLIP"),
        "{sent:?}"
    );
    let (sent, _, _, clip) = press((Named::Delete, Modifiers::SHIFT))?;
    assert_eq!(sent, [Action::Edit(text_editor::Edit::Delete)]);
    assert_eq!(clip.as_deref(), Some("beta"));
    Ok(())
}

/// AppKit's text view: Home and End move nothing (F2I-2.1) and with Shift
/// select to the text's start and end (F2I-2.3); Up on the first line goes
/// to its start (F2I-2.4), on a later line, a wrapped one's second too, a
/// line up. iced's own Home and End move the caret in its line, and its Up
/// on the first line stays.
#[test]
fn appkits_home_end_and_up_in_an_area() -> TestResult {
    let (plain, shift) = (Modifiers::empty(), Modifiers::SHIFT);
    let wrapped = "words ".repeat(40);
    for (text, cursor, key, want) in [
        ("one\ntwo", caret(0, 2), (Named::Home, plain), vec![]),
        ("one\ntwo", caret(0, 2), (Named::End, plain), vec![]),
        (
            "one\ntwo",
            caret(1, 2),
            (Named::Home, shift),
            vec![Action::Select(Motion::DocumentStart)],
        ),
        (
            "one\ntwo",
            caret(0, 2),
            (Named::End, shift),
            vec![Action::Select(Motion::DocumentEnd)],
        ),
        (
            "one\ntwo",
            caret(0, 2),
            (Named::ArrowUp, plain),
            vec![Action::Move(Motion::DocumentStart)],
        ),
        (
            "one\ntwo",
            caret(1, 2),
            (Named::ArrowUp, plain),
            vec![Action::Move(Motion::Up)],
        ),
        (
            wrapped.as_str(),
            caret(0, 3),
            (Named::ArrowUp, plain),
            vec![Action::Move(Motion::DocumentStart)],
        ),
        (
            wrapped.as_str(),
            caret(0, 200),
            (Named::ArrowUp, plain),
            vec![Action::Move(Motion::Up)],
        ),
    ] {
        let (sent, captured, _, _) = pressed(InputInteraction::NsTextField, text, cursor, key)?;
        assert_eq!(sent, want, "{key:?} at {cursor:?}");
        assert!(captured, "{key:?} at {cursor:?}");
    }
    Ok(())
}
