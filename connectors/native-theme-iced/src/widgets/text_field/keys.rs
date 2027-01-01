//! The keys a text field has otherwise than iced's own, by the platform
//! `input.interaction` names.

use iced_core::Event;
use iced_core::keyboard::{self, Key, key::Named};
use native_theme::InputInteraction;

use super::clipboard_keys;

/// Whether Escape leaves the field as it is, the focus with it, and goes on
/// to what is round it, where iced's field gives the focus up and keeps the
/// key: as Qt's line edit and text edits (kde-more.md K264), GTK's entry
/// (gnome-rows.md GN-23) and AppKit's text field and text view
/// (macos-rows.md F2I-1.7, F2I-2.5) keep the focus. WinUI's leaves the key
/// to the system's edit control, which is not read (windows.md E67), and no
/// row reads it in GTK's text view: there it is the connector's choice.
pub(crate) fn escape_goes_on(rule: Option<InputInteraction>) -> bool {
    matches!(
        rule,
        Some(
            InputInteraction::QLineEdit
                | InputInteraction::GtkEntry
                | InputInteraction::NsTextField
                | InputInteraction::WinUiTextBox
        )
    )
}

/// What iced's field is handed in place of `event`, a key pressed in the
/// focused field, `selected` whether it has a selection; nothing where the
/// platform's does nothing at the key. `None` where iced's field has the key
/// as it is.
pub(super) fn handed(rule: InputInteraction, event: &Event, selected: bool) -> Option<Vec<Event>> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key,
        modifiers,
        ..
    }) = event
    else {
        return None;
    };
    match rule {
        // WinUI's by E67.
        InputInteraction::QLineEdit | InputInteraction::WinUiTextBox => {
            clipboard_keys(key, *modifiers, selected)
        }
        // Home and End move no caret (F2I-1.1), Up and Down move it to the
        // text's start and end (F2I-1.5), as iced's Home and End do.
        InputInteraction::NsTextField if modifiers.is_empty() => match modified_key {
            Key::Named(Named::Home | Named::End) => Some(Vec::new()),
            Key::Named(Named::ArrowUp) => Some(vec![pressed(Named::Home, event)]),
            Key::Named(Named::ArrowDown) => Some(vec![pressed(Named::End, event)]),
            _ => None,
        },
        _ => None,
    }
}

/// `event`, a key pressed, as the press of `named`.
fn pressed(named: Named, event: &Event) -> Event {
    let mut event = event.clone();
    if let Event::Keyboard(keyboard::Event::KeyPressed {
        key, modified_key, ..
    }) = &mut event
    {
        *key = Key::Named(named);
        *modified_key = Key::Named(named);
    }
    event
}
