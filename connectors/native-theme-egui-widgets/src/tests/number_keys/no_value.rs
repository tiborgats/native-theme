//! A number field that may have no value ([`SpinBox::optional`]).

use super::*;

/// The spin box under `theme` with `value`.
fn optional(theme: &NtTheme, value: Option<f64>) -> Number {
    let mut number = Number::of(theme);
    number.optional = Some(value);
    number.pass(Vec::new());
    number.pass(Vec::new());
    number
}

/// The texts drawn with a digit in them.
fn digits(number: &Number) -> Vec<String> {
    let text = |shape| match shape {
        egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
        _ => None,
    };
    let texts = flat(&number.out.shapes).into_iter().filter_map(text);
    texts
        .filter(|text| text.contains(|c: char| c.is_ascii_digit()))
        .collect()
}

/// WinUI's box whose text was emptied has no value once it is read, at Enter's release, a step or
/// as the focus leaves; then neither a key nor an arrow steps it, and a number typed is the value
/// again (E64). Were the last number kept, 50 would stay; were a step to go from the range's
/// start, Up would give 1.
#[test]
fn an_emptied_win_ui_box_has_no_value() -> TestResult {
    let theme = patched_theme(Preset::Windows11, WINUI);
    for by in [By::Release(Key::Enter), By::Key(Key::ArrowUp), By::Leaving] {
        let case = format!("{by:?}");
        let mut number = optional(&theme, Some(50.0));
        number.focus();
        number.pass(vec![key(Key::Backspace, Modifiers::NONE)]);
        assert_eq!(number.optional, Some(Some(50.0)), "{case}: typed");
        match by {
            By::Key(pressed) => number.pass(vec![key(pressed, Modifiers::NONE)]),
            By::Release(pressed) => {
                number.pass(vec![key(pressed, Modifiers::NONE)]);
                number.pass(vec![released(pressed)]);
            }
            By::Leaving => {
                number.ctx.memory_mut(|m| m.surrender_focus(number.id));
                number.pass(Vec::new());
            }
        }
        assert_eq!(number.optional, Some(None), "{case}");
        number.pass(Vec::new());
        assert!(digits(&number).is_empty(), "{case}: no text");

        number.focus();
        number.pass(vec![key(Key::ArrowUp, Modifiers::NONE)]);
        number.pass(vec![key(Key::PageDown, Modifiers::NONE)]);
        let up = number.up()?;
        number.pass(vec![Event::PointerMoved(up)]);
        number.pass(vec![button(up, true)]);
        number.pass(vec![button(up, false)]);
        assert_eq!(number.optional, Some(None), "{case}: a step");

        number.focus();
        number.pass(vec![Event::Text("7".to_owned())]);
        number.pass(vec![released(Key::Enter)]);
        assert_eq!(number.optional, Some(Some(7.0)), "{case}: a number");
    }
    Ok(())
}

/// Under the other models a field without a value shows none, a step goes from the range's start,
/// and an emptied one has its number back as the focus leaves, GNOME's 0 (GN-89.30). Were none a
/// number, the field would show one; were an emptied field's none, it would stay empty.
#[test]
fn a_step_gives_an_empty_field_a_value_under_the_other_models() {
    for (name, theme, model) in themes() {
        if model == Some(InputInteraction::WinUiTextBox) {
            continue;
        }
        let mut number = optional(&theme, None);
        assert!(digits(&number).is_empty(), "{name}");
        number.focus();
        assert_eq!(number.optional, Some(None), "{name}: the focus");
        number.pass(vec![key(Key::ArrowUp, Modifiers::NONE)]);
        assert_eq!(number.optional, Some(Some(1.0)), "{name}: a step");

        number.pass(vec![key(Key::A, Modifiers::COMMAND)]);
        number.pass(vec![key(Key::Backspace, Modifiers::NONE)]);
        number.pass(Vec::new());
        assert!(digits(&number).is_empty(), "{name}: emptied");
        number.ctx.memory_mut(|m| m.surrender_focus(number.id));
        number.pass(Vec::new());
        number.pass(Vec::new());
        let (value, shown) = if model == Some(InputInteraction::GtkEntry) {
            (0.0, "0")
        } else {
            (1.0, "1")
        };
        assert_eq!(number.optional, Some(Some(value)), "{name}: left");
        assert_eq!(digits(&number), [shown], "{name}: left");
    }
}

/// Without an atlas egui's `DragValue` shows no number for none, keeps it none until one is given,
/// and the range's start typed is one. Were it given the value itself, which is not a number, it
/// would take the range's end at once; were the start taken for no change, 0 would be lost.
#[test]
fn without_an_atlas_an_empty_field_takes_a_number() {
    let mut number = Number::of(&NtTheme::preset(Preset::Ios13));
    number.ctx = egui::Context::default();
    number.optional = Some(None);
    number.pass(Vec::new());
    number.focus();
    number.pass(Vec::new());
    assert_eq!(number.optional, Some(None));
    assert!(digits(&number).is_empty());
    number.pass(vec![Event::Text("0".to_owned())]);
    assert_eq!(number.optional, Some(Some(0.0)));
    number.pass(Vec::new());
    assert_eq!(digits(&number), ["0"]);
}
