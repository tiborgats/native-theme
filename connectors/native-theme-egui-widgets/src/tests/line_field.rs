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
/// replaced it (" "); Shift+Tab into one selects all of it too (kde-more.md K1157). kde-breeze
/// states `input.interaction` `QLineEdit`: the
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

/// kde-more.md K1157 (offscreen Qt 6.12.1, Breeze): the wrap round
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

/// kde-more.md K1163 (offscreen Qt 6.12.1, Breeze): in a window whose only focus stop is a `QLineEdit` "hello" (beside a
/// label), Tab and Shift+Tab keep the caret at 2 and keep a selection "ll" (2..4): a move that
/// lands on the widget already focused selects nothing. kde-breeze states `input.interaction`
/// `QLineEdit`: the crate's line field, the only focus stop, keeps both.
#[test]
fn under_kde_tab_in_a_line_field_that_is_the_only_stop_changes_nothing() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut text = "hello".to_owned();
    let mut lay = |input: egui::RawInput, focus: bool| {
        let mut shown = None;
        let _ = pass(&ctx, input, |ui| {
            let _ = ui.label("Name");
            let field = ui.add(LineField::new(&mut text).id_salt("field"));
            if focus {
                field.request_focus();
            }
            shown = Some(field);
        });
        shown
    };
    let field = lay(idle(), true).ok_or("no field")?;
    for _ in 0..2 {
        let _ = lay(idle(), false);
    }
    let ends = |ctx: &egui::Context| {
        egui::TextEdit::load_state(ctx, field.id)
            .and_then(|state| state.cursor.char_range())
            .map(|range| (range.secondary.index.0, range.primary.index.0))
    };
    for (from, to) in [(2, 2), (2, 4)] {
        for shift in [false, true] {
            let mut state = egui::TextEdit::load_state(&ctx, field.id).unwrap_or_default();
            state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(from),
                    egui::text::CCursor::new(to),
                )));
            state.store(&ctx, field.id);
            let _ = lay(idle(), false);
            let modifiers = egui::Modifiers {
                shift,
                ..egui::Modifiers::NONE
            };
            let _ = lay(key(egui::Key::Tab, modifiers), false);
            for _ in 0..3 {
                let _ = lay(idle(), false);
            }
            let now = lay(idle(), false).ok_or("no field")?;
            assert!(
                now.has_focus(),
                "{from}..{to}, shift {shift}: the focus left"
            );
            assert_eq!(
                ends(&ctx),
                Some((from, to)),
                "{from}..{to}, shift {shift}: Tab changed the field"
            );
        }
    }
    Ok(())
}

/// K957, K1163: the line field, the only focus stop, that let the focus go to a click on the
/// empty window takes it back by a Tab in the next pass as any Tab into it does, its whole text
/// selected: the selection it held is given back only where a Tab let the focus go.
#[test]
fn under_kde_a_field_left_by_a_click_and_tabbed_into_selects_all() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut text = "hello".to_owned();
    let mut lay = |input: egui::RawInput, focus: bool| {
        let mut shown = None;
        let _ = pass(&ctx, input, |ui| {
            let _ = ui.label("Name");
            let field = ui.add(LineField::new(&mut text).id_salt("field"));
            if focus {
                field.request_focus();
            }
            let _ = ui.allocate_space(egui::vec2(200.0, 200.0));
            shown = Some(field);
        });
        shown
    };
    let field = lay(idle(), true).ok_or("no field")?;
    for _ in 0..2 {
        let _ = lay(idle(), false);
    }
    let mut state = egui::TextEdit::load_state(&ctx, field.id).unwrap_or_default();
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(2),
            egui::text::CCursor::new(4),
        )));
    state.store(&ctx, field.id);
    let _ = lay(idle(), false);
    let empty = egui::pos2(100.0, 150.0);
    let _ = lay(pointer(empty, true), false);
    let left = lay(pointer(empty, false), false).ok_or("no field")?;
    assert!(
        !left.has_focus(),
        "the click on the empty window kept the focus"
    );
    let _ = lay(key(egui::Key::Tab, egui::Modifiers::NONE), false);
    for _ in 0..3 {
        let _ = lay(idle(), false);
    }
    let now = lay(idle(), false).ok_or("no field")?;
    assert!(now.has_focus(), "Tab gave the field no focus");
    let ends = egui::TextEdit::load_state(&ctx, field.id)
        .and_then(|state| state.cursor.char_range())
        .map(|range| (range.secondary.index.0, range.primary.index.0));
    assert_eq!(ends, Some((0, 5)), "Tab into the field selects all");
    Ok(())
}

/// Review AS S3: a focused line field under kde-breeze in a window without the system's focus
/// asks for no pass for its caret, as egui's own caret blinks only in a focused window; in a
/// focused window it asks for one.
#[test]
fn under_kde_a_caret_in_a_window_in_the_background_asks_for_no_pass() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut text = "words".to_owned();
    let mut kept = false;
    let mut lay = |time: f64, focused: bool, focus: bool| {
        let out = pass(
            &ctx,
            egui::RawInput {
                time: Some(time),
                focused,
                ..Default::default()
            },
            |ui| {
                let response = ui.add(LineField::new(&mut text).id_salt("field"));
                if focus {
                    response.request_focus();
                }
                kept = response.has_focus();
            },
        );
        out.viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|v| v.repaint_delay)
    };
    let _ = lay(10.0, true, true);
    let _ = lay(10.1, true, false);
    let shown = lay(10.2, true, false).ok_or("no viewport output")?;
    assert!(shown < std::time::Duration::MAX, "focused: the blink asks");
    let mut time = 10.3;
    for _ in 0..3 {
        let _ = lay(time, false, false);
        time += 0.1;
    }
    let away = lay(time, false, false).ok_or("no viewport output")?;
    assert!(!kept, "egui's response has no focus in the background");
    assert_eq!(
        away,
        std::time::Duration::MAX,
        "in the background: no pass asked"
    );
    Ok(())
}

/// A key's press (`Some(true)`, `Some(false)` for its repeat) or release (`None`).
fn stroke(key: egui::Key, press: Option<bool>) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: press.is_some(),
        repeat: press == Some(false),
        modifiers: egui::Modifiers::NONE,
    }
}

/// K806, K954, K955: kde-breeze states `input.caret_typing` `SolidUntilRelease`. The line field's
/// caret blinks again, shown, from a key's release: half a shown phase after a release that came
/// 0.8 of one after the press it still shows, where egui's blink, which starts again at the
/// change alone, has hidden it, and it hides at its next hidden half; a key held at the text's
/// end, which changes nothing, keeps it shown while it repeats (K954: the repeat after 660 ms,
/// 25 a second), at a time egui's blink has it hidden; Shift's press leaves the phase, its
/// release starts it again. Fails on egui's own blink at the first check after the release.
#[test]
fn under_kde_the_caret_shows_while_keys_come_and_blinks_again_from_a_release() -> TestResult {
    use egui::Key::{A, ArrowRight, ShiftLeft};
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let cursor = ctx.global_style().visuals.text_cursor;
    assert!(cursor.blink, "the premise: kde-breeze's caret blinks");
    let (on, off) = (
        f64::from(cursor.on_duration),
        f64::from(cursor.off_duration),
    );
    assert!(off > 0.5 * on, "the premise: {on} on, {off} off");
    let cycle = on + off;
    let mut text = String::new();
    let mut lay = |time: f64, mut events: Vec<egui::Event>, shift: bool, focus: bool| {
        let mut field = egui::Rect::NOTHING;
        // egui holds the modifiers from one pass to the next, changed by this event
        let modifiers = egui::Modifiers {
            shift,
            ..egui::Modifiers::NONE
        };
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let out = pass(
            &ctx,
            egui::RawInput {
                time: Some(time),
                events,
                focused: true,
                ..Default::default()
            },
            |ui| {
                let response = ui.add(LineField::new(&mut text).id_salt("field"));
                if focus {
                    response.request_focus();
                }
                field = response.rect;
            },
        );
        // egui's caret: a vertical line in the field
        flat(&out.shapes).iter().any(|shape| {
            matches!(shape, egui::Shape::LineSegment { points: [top, bottom], stroke }
                if top.x == bottom.x && stroke.width > 0.0 && field.expand(2.0).contains(*top))
        })
    };
    let _ = lay(10.0, vec![], false, true);
    let _ = lay(10.0, vec![], false, false);
    let typed = 10.1;
    let a = vec![stroke(A, Some(true)), egui::Event::Text("a".to_owned())];
    assert!(lay(typed, a, false, false), "shown at the press");
    let released = typed + 0.8 * on;
    assert!(lay(released, vec![stroke(A, None)], false, false));
    assert!(
        lay(released + 0.5 * on, vec![], false, false),
        "half a shown phase after the release"
    );
    assert!(
        !lay(released + on + 0.5 * off, vec![], false, false),
        "the hidden half after the release"
    );
    // held from `held`, egui's blink hidden at `seen`
    let seen = typed + 4.0 * cycle + on + 0.5 * off;
    let held = seen - 1.0;
    let _ = lay(held, vec![stroke(ArrowRight, Some(true))], false, false);
    let mut repeat = held + 0.66;
    while repeat < seen - 0.01 {
        let _ = lay(repeat, vec![stroke(ArrowRight, Some(false))], false, false);
        repeat += 0.04;
    }
    assert!(
        lay(seen, vec![], false, false),
        "shown while the key repeats"
    );
    let up = seen + 0.01;
    assert!(lay(up, vec![stroke(ArrowRight, None)], false, false));
    // egui-winit sends a modifier's press and release as keys too
    let shift = |press| vec![stroke(ShiftLeft, press)];
    let _ = lay(up + 0.5 * on, shift(Some(true)), true, false);
    assert!(
        !lay(up + on + 0.5 * off, vec![], true, false),
        "Shift's press keeps the phase"
    );
    let shift_up = up + on + 0.6 * off;
    let _ = lay(shift_up, shift(None), false, false);
    assert!(
        lay(shift_up + 0.5 * on, vec![], false, false),
        "Shift's release starts the blink again"
    );
    assert_eq!(text, "a");
    Ok(())
}
