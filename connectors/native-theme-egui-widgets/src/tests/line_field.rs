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
/// replaced it (" "); Shift+Tab into one selects all of it too (K957's addendum,
/// `kde-measure/batch/q59-rows.md`). kde-breeze states `input.interaction` `QLineEdit`: the
/// crate's line field does the same both ways; adwaita, which states no interaction, keeps
/// egui's caret at the end, where the Space goes after the text.
#[test]
fn under_kde_tab_into_a_line_field_selects_all_its_text() -> TestResult {
    let (ends, text) = after_tab(Preset::KdeBreeze, false)?;
    assert_eq!(ends, Some((0, 3)), "kde-breeze: all of abc selected");
    assert_eq!(text, " ", "kde-breeze: the Space replaced the text");
    let (ends, text) = after_tab(Preset::KdeBreeze, true)?;
    assert_eq!(
        ends,
        Some((0, 3)),
        "kde-breeze, Shift+Tab: all of abc selected"
    );
    assert_eq!(
        text, " ",
        "kde-breeze, Shift+Tab: the Space replaced the text"
    );
    let (ends, text) = after_tab(Preset::Adwaita, false)?;
    assert_eq!(ends, Some((3, 3)), "adwaita: egui's caret");
    assert_eq!(text, "abc ");
    Ok(())
}

/// How the focus comes into the field in [`focused_by`].
#[derive(Clone, Copy, Debug)]
enum Entry {
    /// Tab from the button after the field, round past the chain's end.
    WrapForward,
    /// Shift+Tab from the button before the field, round past the chain's start.
    WrapBack,
    /// A click on the field.
    Click,
    /// `Response::request_focus` from the application.
    Code,
}

/// The field's selection as its two ends in characters, its text "abc" under kde-breeze, after the
/// focus came into it `how`, with a button the only other widget: after the field for
/// [`Entry::WrapForward`], before it otherwise.
fn focused_by(how: Entry) -> Result<Option<(usize, usize)>, String> {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut text = "abc".to_owned();
    let field_first = matches!(how, Entry::WrapForward);
    let mut lay = |input: egui::RawInput, focus: Option<bool>| {
        let mut shown = None;
        let _ = pass(&ctx, input, |ui| {
            let mut button = None;
            if !field_first {
                button = Some(ui.button("Other"));
            }
            let field = ui.add(LineField::new(&mut text).id_salt("field"));
            if field_first {
                button = Some(ui.button("Other"));
            }
            match (focus, button) {
                (Some(true), Some(button)) => button.request_focus(),
                (Some(false), _) => field.request_focus(),
                _ => {}
            }
            shown = Some(field);
        });
        shown
    };
    for _ in 0..2 {
        let _ = lay(idle(), None);
    }
    let field = lay(idle(), None).ok_or("no field")?;
    match how {
        Entry::WrapForward | Entry::WrapBack => {
            let _ = lay(idle(), Some(true));
            let _ = lay(idle(), None);
            let shift = egui::Modifiers {
                shift: matches!(how, Entry::WrapBack),
                ..egui::Modifiers::NONE
            };
            let _ = lay(key(egui::Key::Tab, shift), None);
        }
        Entry::Click => {
            let at = field.rect.center();
            let _ = lay(pointer(at, true), None);
            let _ = lay(pointer(at, false), None);
        }
        Entry::Code => {
            let _ = lay(idle(), Some(false));
        }
    }
    let _ = lay(idle(), None);
    let field = lay(idle(), None).ok_or("no field")?;
    if !field.has_focus() {
        return Err(format!("{how:?}: the focus not in the field"));
    }
    Ok(egui::TextEdit::load_state(&ctx, field.id)
        .and_then(|state| state.cursor.char_range())
        .map(|range| (range.secondary.index.0, range.primary.index.0)))
}

/// K957's addendum (`kde-measure/batch/q59-rows.md`, offscreen Qt 6.12.1, Breeze): the wrap round
/// past either end of the focus chain into a `QLineEdit` selects all its text, as Tab and
/// Shift+Tab do. kde-breeze states `input.interaction` `QLineEdit`: the crate's line field does
/// the same; a click or the application's focus selects nothing.
#[test]
fn under_kde_the_wrap_round_into_a_line_field_selects_all_and_a_click_selects_nothing() -> TestResult
{
    assert_eq!(focused_by(Entry::WrapForward)?, Some((0, 3)), "Tab round");
    assert_eq!(
        focused_by(Entry::WrapBack)?,
        Some((0, 3)),
        "Shift+Tab round"
    );
    for how in [Entry::Click, Entry::Code] {
        let ends = focused_by(how)?.ok_or("no caret")?;
        assert_eq!(ends.0, ends.1, "{how:?}: nothing selected");
    }
    Ok(())
}
