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

/// The number field of [`number_in_a_dialog`].
#[derive(Clone, Copy, Debug)]
enum Number {
    /// A `DragValue`, its value set as it is typed where `tracking` (egui's own,
    /// `update_while_editing(true)`, a `QSpinBox` with keyboard tracking), else only as the
    /// focus leaves.
    Drag { tracking: bool },
    /// The crate's [`crate::spin_box::SpinBox`], which sets a number of its range as it is typed.
    Spin,
}

/// A number field of 5, 0 to 100 in steps of 5, in the `Role::Input` scope of an open
/// kde-breeze dialog of `ctx`, focused and 42 typed over its text, then one Escape and passes
/// for two seconds: the value after them, how often the dialog was closed, and whether it is
/// still shown.
fn number_in_a_dialog(
    ctx: &egui::Context,
    kind: Number,
) -> Result<(f64, u32, bool), Box<dyn std::error::Error>> {
    let mut value = 5.0_f64;
    let closed = Cell::new(0);
    let id = Cell::new(None);
    let show = |time: f64, events: Vec<egui::Event>, value: &mut f64| {
        let mut shown = false;
        let input = egui::RawInput {
            time: Some(time),
            events,
            focused: true,
            ..Default::default()
        };
        let _ = pass(ctx, input, |ui| {
            let dialog = Dialog::new(egui::Id::unique("number dialog"))
                .title("Form")
                .open(closed.get() == 0)
                .on_close(|| closed.set(closed.get() + 1));
            shown = dialog
                .show(
                    ui.ctx(),
                    |ui| {
                        let number =
                            ui.native_scope(Role::Input, RoleVariant::Normal, |ui| match kind {
                                Number::Drag { tracking } => ui.add(
                                    egui::DragValue::new(value)
                                        .range(0.0..=100.0)
                                        .speed(5.0)
                                        .update_while_editing(tracking),
                                ),
                                Number::Spin => ui.add(
                                    crate::spin_box::SpinBox::new(value, 0.0..=100.0).step(5.0),
                                ),
                            });
                        id.set(Some(number.inner.id));
                    },
                    |_| {},
                )
                .is_some();
        });
        shown
    };
    let mut time = 10.0;
    let mut step = |events: Vec<egui::Event>, value: &mut f64| {
        time += 0.02;
        show(time, events, value)
    };
    for _ in 0..3 {
        let _ = step(Vec::new(), &mut value);
    }
    let field = id.get().ok_or("the number's id")?;
    ctx.memory_mut(|m| m.request_focus(field));
    let _ = step(Vec::new(), &mut value);
    if let Number::Spin = kind {
        crate::field::select_all(ctx, field, "1000");
    }
    let backspace = egui::Event::Key {
        key: egui::Key::Backspace,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let _ = step(
        vec![backspace, egui::Event::Text("42".to_owned())],
        &mut value,
    );
    let _ = step(Vec::new(), &mut value);
    let typed = (value, ctx.memory(|m| m.has_focus(field)));
    let set = match kind {
        Number::Drag { tracking: false } => 5.0,
        Number::Drag { tracking: true } | Number::Spin => 42.0,
    };
    assert_eq!(typed, (set, true), "typed, set where tracking, and focused");
    let _ = step(pressed(egui::Key::Escape).events, &mut value);
    let mut shown = true;
    for _ in 0..100 {
        shown = step(Vec::new(), &mut value);
    }
    Ok((value, closed.get(), shown))
}

/// K270: in KDE's dialog one Escape with the focus in a spin box closes it, and the typed value
/// is set as the focus leaves (with keyboard tracking off, 42 where 5 was). A `DragValue` being
/// typed in, in a `Role::Input` scope of the dialog, and the crate's `SpinBox` (K336: a dialog
/// with buttons as one without), so: one Escape closes the dialog, and the typed 42 is the value
/// once it is gone, set as typed or as the focus leaves, with the dialog's motion and without.
#[test]
fn escape_in_a_dialogs_number_closes_it_and_sets_the_typed_value() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for kind in [
        Number::Drag { tracking: true },
        Number::Drag { tracking: false },
        Number::Spin,
    ] {
        for (ctx, motion) in [(installed(&theme), true), (installed_still(&theme), false)] {
            let seen = number_in_a_dialog(&ctx, kind)?;
            let case = format!("with motion {motion}, {kind:?}");
            assert_eq!(seen, (42.0, 1, false), "{case}");
        }
    }
    Ok(())
}

/// One Escape with the focus in a dialog's single-line or multi-line field closes the dialog,
/// the field keeping its focus, text and selection in that pass, as KDE's dialog closes at the
/// key its field ignores (K264; probe Q16, K581 and K582, with real keys on X11).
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
