//! The crate's [`LineField`]: Tab into it selects all its text where the theme states
//! `input.interaction` `QLineEdit` (kde-more.md K957).

use crate::line_field::LineField;

use super::*;

/// A button and then a line field of "abc", the field's salt `"field"`, in a pass of `ctx`;
/// the field's response.
fn button_then_field(
    ctx: &egui::Context,
    input: egui::RawInput,
    text: &mut String,
) -> Option<egui::Response> {
    let mut field = None;
    let _ = pass(ctx, input, |ui| {
        let _ = ui.button("Before");
        field = Some(ui.add(LineField::new(text).id_salt("field")));
    });
    field
}

/// `key` pressed with `modifiers`.
fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::RawInput {
    let mut input = pressed(key);
    if let Some(egui::Event::Key { modifiers: m, .. }) = input.events.first_mut() {
        *m = modifiers;
    }
    input
}

/// The field's selection as its two ends in characters, after Tab (or Shift+Tab from past it,
/// `back`) brought the focus in under `preset`, and the text after a Space typed then.
fn after_tab(preset: Preset, back: bool) -> Result<(Option<(usize, usize)>, String), String> {
    let ctx = installed(&NtTheme::preset(preset));
    let mut text = "abc".to_owned();
    for _ in 0..2 {
        let _ = button_then_field(&ctx, idle(), &mut text);
    }
    if back {
        // nothing focused: Shift+Tab gives the focus to the last widget, the field
        let shift = egui::Modifiers {
            shift: true,
            ..egui::Modifiers::NONE
        };
        let _ = button_then_field(&ctx, key(egui::Key::Tab, shift), &mut text);
    } else {
        // nothing focused: Tab to the button, then Tab from it into the field
        for _ in 0..2 {
            let _ = button_then_field(&ctx, key(egui::Key::Tab, egui::Modifiers::NONE), &mut text);
            let _ = button_then_field(&ctx, idle(), &mut text);
        }
    }
    let _ = button_then_field(&ctx, idle(), &mut text);
    let field = button_then_field(&ctx, idle(), &mut text).ok_or("no field")?;
    assert!(field.has_focus(), "{preset:?}: the focus not in the field");
    let ends = egui::TextEdit::load_state(&ctx, field.id)
        .and_then(|state| state.cursor.char_range())
        .map(|range| (range.secondary.index.0, range.primary.index.0));
    let _ = button_then_field(
        &ctx,
        egui::RawInput {
            events: vec![egui::Event::Text(" ".to_owned())],
            focused: true,
            ..Default::default()
        },
        &mut text,
    );
    Ok((ends, text))
}

/// K957: in KDE's dialog Tab into a `QLineEdit` "abc" selected all of it, and the Space then
/// replaced it (" "). kde-breeze states `input.interaction` `QLineEdit`: the crate's line field
/// does the same; Shift+Tab, which K957 does not measure, and adwaita, which states no
/// interaction, keep egui's caret at the end, where the Space goes after the text.
#[test]
fn under_kde_tab_into_a_line_field_selects_all_its_text() -> TestResult {
    let (ends, text) = after_tab(Preset::KdeBreeze, false)?;
    assert_eq!(ends, Some((0, 3)), "kde-breeze: all of abc selected");
    assert_eq!(text, " ", "kde-breeze: the Space replaced the text");
    let (ends, text) = after_tab(Preset::KdeBreeze, true)?;
    assert_eq!(ends, Some((3, 3)), "kde-breeze, Shift+Tab: egui's caret");
    assert_eq!(text, "abc ");
    let (ends, text) = after_tab(Preset::Adwaita, false)?;
    assert_eq!(ends, Some((3, 3)), "adwaita: egui's caret");
    assert_eq!(text, "abc ");
    Ok(())
}
