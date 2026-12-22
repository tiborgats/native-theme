//! Escape with the focus in a text field (kde-more.md K264): KDE's `QLineEdit`, `QPlainTextEdit`
//! and `QTextEdit` ignore the key, so the focus stays on the field and its text, cursor and
//! selection do not change, after one press or two.

use egui::text::{CCursor, CCursorRange};

use super::{bare_context, key_event, pass, preset_atlas};
use crate::{NativeThemeUiExt, Role, RoleVariant};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// The text the fields hold, as K264's: "hello world" and a second line in a text area.
const SINGLE: &str = "hello world";
const MULTI: &str = "hello world\nsecond line";

/// What a field is after a pass: whether it has the focus, its text, and its cursor's two ends.
#[derive(Debug, PartialEq, Eq)]
struct Seen {
    focused: bool,
    text: String,
    ends: Option<(usize, usize)>,
}

/// A field in the `Role::Input` scope of an installed kde-breeze atlas, `multiline` or not,
/// focused with characters 2 to 7 selected, the cursor at 7, or with the cursor at 3 alone; then
/// what it is after each of two passes that press Escape and a pass at rest.
fn escaped(multiline: bool, selected: bool) -> Res<Vec<Seen>> {
    let ctx = bare_context();
    preset_atlas(native_theme::Preset::KdeBreeze)?.install(&ctx);
    let id = egui::Id::unique("field");
    let mut text = (if multiline { MULTI } else { SINGLE }).to_owned();
    let mut focused = false;
    let mut show = |ctx: &egui::Context, input: egui::RawInput, text: &mut String| {
        let _ = pass(ctx, input, |ui| {
            let shown = ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                let edit = if multiline {
                    egui::TextEdit::multiline(text)
                } else {
                    egui::TextEdit::singleline(text)
                };
                ui.add(edit.id(id))
            });
            focused = shown.inner.has_focus();
        });
        focused
    };
    let _ = show(&ctx, egui::RawInput::default(), &mut text);
    ctx.memory_mut(|m| m.request_focus(id));
    let _ = show(&ctx, egui::RawInput::default(), &mut text);
    let mut state = egui::TextEdit::load_state(&ctx, id).ok_or("the field keeps a state")?;
    let range = if selected {
        CCursorRange::two(CCursor::new(2), CCursor::new(7))
    } else {
        CCursorRange::one(CCursor::new(3))
    };
    state.cursor.set_char_range(Some(range));
    state.store(&ctx, id);
    let _ = show(&ctx, egui::RawInput::default(), &mut text);
    let escape = || egui::RawInput {
        events: vec![key_event(egui::Key::Escape, egui::Modifiers::NONE)],
        ..Default::default()
    };
    let mut seen = Vec::new();
    for input in [escape(), escape(), egui::RawInput::default()] {
        let focused = show(&ctx, input, &mut text);
        let ends = egui::TextEdit::load_state(&ctx, id)
            .and_then(|state| state.cursor.char_range())
            .map(|range| (range.secondary.index.0, range.primary.index.0));
        seen.push(Seen {
            focused,
            text: text.clone(),
            ends,
        });
    }
    Ok(seen)
}

/// A single-line and a multi-line field keep the focus, their text, their cursor and their
/// selection at Escape, pressed once and again, as KDE's fields do (K264); egui's `TextEdit`
/// alone lets the focus go.
#[test]
fn escape_leaves_a_focused_field_as_it_is() -> Res<()> {
    for multiline in [false, true] {
        for selected in [true, false] {
            let text = if multiline { MULTI } else { SINGLE };
            let ends = if selected { (2, 7) } else { (3, 3) };
            let kept = Seen {
                focused: true,
                text: text.to_owned(),
                ends: Some(ends),
            };
            let seen = escaped(multiline, selected)?;
            assert!(
                seen.iter().all(|seen| *seen == kept),
                "multi-line {multiline}, selected {selected}: {seen:?}"
            );
        }
    }
    Ok(())
}
