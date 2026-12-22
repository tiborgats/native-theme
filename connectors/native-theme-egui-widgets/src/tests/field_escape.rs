//! Escape with the focus in a text field of a [`Dialog`] (kde-more.md K264): the field ignores
//! the key, which closes the dialog at the first press, the field's text, cursor and selection
//! as they were and its focus kept until then.

use std::cell::Cell;

use egui::text::{CCursor, CCursorRange};
use native_theme_egui::{Role, RoleVariant};

use super::*;

use crate::dialog::Dialog;

/// What the field was in a pass: whether it had the focus, its text and its cursor's two ends.
#[derive(Debug, PartialEq, Eq)]
struct Seen {
    focused: bool,
    text: String,
    ends: Option<(usize, usize)>,
}

/// A single-line or multi-line field in the `Role::Input` scope of an open kde-breeze dialog,
/// focused with characters 2 to 7 selected, the cursor at 7; what it is in the pass that presses
/// Escape, and how often the dialog was closed after that pass.
fn escaped(multiline: bool) -> Result<(Seen, u32), Box<dyn std::error::Error>> {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let id = egui::Id::unique("dialog field");
    let mut text = if multiline {
        "hello world\nsecond line"
    } else {
        "hello world"
    }
    .to_owned();
    let closed = Cell::new(0);
    let show = |input: egui::RawInput, text: &mut String| {
        let mut focused = false;
        let _ = pass(&ctx, input, |ui| {
            let dialog = Dialog::new(egui::Id::unique("escape dialog"))
                .title("Form")
                .open(closed.get() == 0)
                .on_close(|| closed.set(closed.get() + 1));
            let _ = dialog.show(
                ui.ctx(),
                |ui| {
                    let shown = ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                        let edit = if multiline {
                            egui::TextEdit::multiline(text)
                        } else {
                            egui::TextEdit::singleline(text)
                        };
                        ui.add(edit.id(id))
                    });
                    focused = shown.inner.has_focus();
                },
                |_| {},
            );
        });
        focused
    };
    (0..3).for_each(|_| {
        let _ = show(idle(), &mut text);
    });
    ctx.memory_mut(|m| m.request_focus(id));
    let _ = show(idle(), &mut text);
    let mut state = egui::TextEdit::load_state(&ctx, id).ok_or("the field keeps a state")?;
    state
        .cursor
        .set_char_range(Some(CCursorRange::two(CCursor::new(2), CCursor::new(7))));
    state.store(&ctx, id);
    let _ = show(idle(), &mut text);
    let focused = show(pressed(egui::Key::Escape), &mut text);
    let ends = egui::TextEdit::load_state(&ctx, id)
        .and_then(|state| state.cursor.char_range())
        .map(|range| (range.secondary.index.0, range.primary.index.0));
    let seen = Seen {
        focused,
        text: text.clone(),
        ends,
    };
    Ok((seen, closed.get()))
}

/// One Escape with the focus in a dialog's single-line or multi-line field closes the dialog,
/// the field keeping its focus, text and selection in that pass, as KDE's dialog closes at the
/// key its field ignores (K264).
#[test]
fn escape_in_a_dialogs_field_closes_the_dialog_at_once() -> TestResult {
    for multiline in [false, true] {
        let text = if multiline {
            "hello world\nsecond line"
        } else {
            "hello world"
        };
        let (seen, closed) = escaped(multiline)?;
        let kept = Seen {
            focused: true,
            text: text.to_owned(),
            ends: Some((2, 7)),
        };
        assert_eq!(
            (seen, closed),
            (kept, 1),
            "multi-line {multiline}: the field as it was, the dialog closed once"
        );
    }
    Ok(())
}
