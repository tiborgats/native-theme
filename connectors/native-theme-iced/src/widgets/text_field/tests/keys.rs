//! The text field's keys by the platform `input.interaction` names.

use iced_core::keyboard::key::Named;
use native_theme::InputInteraction;

use super::*;
use crate::widgets::drop_down::tests::key_event;

/// kde-breeze with `interaction` in place of its own.
fn theme(interaction: Option<InputInteraction>) -> ResolvedTheme {
    let mut r = kde();
    r.input.interaction = interaction;
    r
}

/// The caret of a focused field of "hello world", put before character 3,
/// after `named`: where it stands, `None` where the field lost the focus,
/// and whether the key was the field's.
fn pressed(
    r: &ResolvedTheme,
    named: Named,
) -> Result<(Option<usize>, bool), Box<dyn std::error::Error>> {
    let mut window = Window::new(ours(r, "hello world", |f| f)?, SIZE)?;
    window.focus(ID);
    let mut place = text_operation::move_cursor_to::<()>(widget::Id::new(ID), 3);
    window.operate(&mut place);
    let handled = window.event(
        key_event(keyboard::Key::Named(named), None, false),
        mouse::Cursor::Unavailable,
    );
    assert_eq!(handled.published, 0, "{named:?}: no input");
    let (focused, caret) = input_of::<Paragraph>(&window.tree).ok_or("no field")?;
    let at = match caret.state(&Value::new("hello world")) {
        cursor::State::Index(at) => at,
        cursor::State::Selection { .. } => return Err("a selection".into()),
    };
    Ok((focused.then_some(at), handled.captured))
}

/// Escape leaves the focus and the caret under GTK's and AppKit's models
/// (GN-23, F2I-1.7), as under Qt's, and is the parent's; with no model
/// stated iced's field gives the focus up. Under WinUI's, whose Escape is
/// not read, keeping the focus is the connector's choice. Under AppKit's Home and End move
/// no caret (F2I-1.1), Up and Down move it to the text's start and end
/// (F2I-1.5); elsewhere the four are iced's. Without the rule each case
/// would be iced's.
#[test]
fn a_fields_keys_are_the_platforms() -> TestResult {
    use Named::{ArrowDown, ArrowUp, End, Escape, Home};
    let iced = [
        (Home, (Some(0), true)),
        (End, (Some(11), true)),
        (ArrowUp, (Some(3), false)),
        (ArrowDown, (Some(3), false)),
    ];
    let appkit = [
        (Home, (Some(3), true)),
        (End, (Some(3), true)),
        (ArrowUp, (Some(0), true)),
        (ArrowDown, (Some(11), true)),
    ];
    for (interaction, escape, keys) in [
        (Some(InputInteraction::GtkEntry), (Some(3), false), iced),
        (
            Some(InputInteraction::NsTextField),
            (Some(3), false),
            appkit,
        ),
        (Some(InputInteraction::WinUiTextBox), (Some(3), false), iced),
        (None, (None, true), iced),
    ] {
        let r = theme(interaction);
        for (named, want) in [(Escape, escape)].into_iter().chain(keys) {
            assert_eq!(pressed(&r, named)?, want, "{interaction:?}, {named:?}");
        }
    }
    Ok(())
}
