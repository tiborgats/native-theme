//! The keys a text area has otherwise than iced's own, by the platform
//! `text_area.interaction` names.

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::text::editor::Motion;
use iced_widget::text_editor::{Binding, KeyPress, Status};
use native_theme::InputInteraction;

/// What `press` does in a focused area under `rule`, the caret on the text's
/// first visual line where `on_first_line`. `None` where iced's area has the
/// key as it is.
///
/// Under `QLineEdit` and `WinUiTextBox` Ctrl+Insert, Shift+Insert and
/// Shift+Delete copy, paste and cut as Ctrl+C, Ctrl+V and Ctrl+X
/// (kde-more.md K1171; windows.md E67); Shift+Delete with nothing selected
/// deletes nothing, as iced's cut of no selection. Under `NsTextField` Home
/// and End move no caret (macos-rows.md F2I-2.1), with Shift they select to
/// the text's start and end (F2I-2.3, which reads the start from the first
/// line alone), and Up on the first line goes to its start (F2I-2.4).
pub(super) fn bound<Message>(
    rule: Option<InputInteraction>,
    press: &KeyPress,
    on_first_line: bool,
) -> Option<Binding<Message>> {
    if !matches!(press.status, Status::Focused { .. }) {
        return None;
    }
    match rule? {
        InputInteraction::QLineEdit | InputInteraction::WinUiTextBox => {
            match (press.key.as_ref(), press.modifiers) {
                (Key::Named(Named::Insert), Modifiers::CTRL) => Some(Binding::Copy),
                (Key::Named(Named::Insert), Modifiers::SHIFT) => Some(Binding::Paste),
                (Key::Named(Named::Delete), Modifiers::SHIFT) => Some(Binding::Cut),
                _ => None,
            }
        }
        InputInteraction::NsTextField => {
            let shift = press.modifiers == Modifiers::SHIFT;
            if !press.modifiers.is_empty() && !shift {
                return None;
            }
            match press.modified_key.as_ref() {
                Key::Named(Named::Home) if shift => Some(Binding::Select(Motion::DocumentStart)),
                Key::Named(Named::End) if shift => Some(Binding::Select(Motion::DocumentEnd)),
                Key::Named(Named::Home | Named::End) => Some(Binding::Sequence(Vec::new())),
                Key::Named(Named::ArrowUp) if on_first_line && !shift => {
                    Some(Binding::Move(Motion::DocumentStart))
                }
                _ => None,
            }
        }
        _ => None,
    }
}
