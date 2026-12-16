//! The keys of the button-like widgets (kde-more.md K177, K178): Space presses, the action runs
//! on its release, Escape or the focus leaving cancels, Enter and Return pass on.

use super::*;

use crate::button::{Button, ButtonKind, Look};
use crate::check_box::CheckBox;
use crate::radio_button::RadioButton;
use crate::reads;
use crate::segmented_control::SegmentedControl;
use crate::switch::Switch;
use native_theme_egui::native_theme::WidgetState as S;

/// A pass in which `key` goes down (`down`) or up, the pointer nowhere.
fn key(key: egui::Key, down: bool) -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: down,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        focused: true,
        ..Default::default()
    }
}

/// What one pass of a widget answered: its response, and whether Enter was still pressed in
/// the input after it was added.
struct Answer {
    out: egui::FullOutput,
    response: egui::Response,
    enter: bool,
}

fn run(
    ctx: &egui::Context,
    input: egui::RawInput,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> Answer {
    let mut got = None;
    let mut enter = false;
    let out = pass(ctx, input, |ui| {
        got = Some(add(ui));
        enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
    });
    Answer {
        out,
        response: got.unwrap(),
        enter,
    }
}

/// Lays `add` out and gives its widget the focus, as the program does.
fn focused(ctx: &egui::Context, mut add: impl FnMut(&mut egui::Ui) -> egui::Response) {
    let laid = run(ctx, idle(), &mut add);
    ctx.memory_mut(|m| m.request_focus(laid.response.id));
    let _ = run(ctx, idle(), &mut add);
}

/// The fill of the rectangle drawn round `rect`'s centre whose rectangle holds `rect`.
fn fill_round(out: &egui::FullOutput, rect: egui::Rect) -> Option<egui::Color32> {
    rects(out)
        .into_iter()
        .rfind(|r| r.rect.expand(1.0).contains_rect(rect) && r.rect.center() == rect.center())
        .map(|r| r.fill)
}

/// Under kde-breeze, Space down on a focused button draws it pressed and clicks nothing; Space
/// up clicks it once; Enter clicks nothing and is still pressed for the widgets after it. (A
/// focused button stays in egui's pressed entry, the theme stating no focused fill.)
#[test]
fn space_presses_a_button_and_its_release_clicks_it() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(Button::new("OK"));
    focused(&ctx, &mut add);
    let held = Look::of(
        &r,
        ButtonKind::Push,
        S::FOCUSED | S::PRESSED,
        &mut Vec::new(),
    )
    .fill;
    assert!(
        held.is_some(),
        "kde-breeze states the pressed button's fill"
    );
    let enter = run(&ctx, key(egui::Key::Enter, true), &mut add);
    assert!(!enter.response.clicked(), "Enter clicks nothing");
    assert!(enter.enter, "Enter passes on");
    let down = run(&ctx, key(egui::Key::Space, true), &mut add);
    assert!(!down.response.clicked(), "Space down clicks nothing");
    let pressed = run(&ctx, idle(), &mut add);
    assert_eq!(
        fill_round(&pressed.out, pressed.response.rect),
        held,
        "held"
    );
    let up = run(&ctx, key(egui::Key::Space, false), &mut add);
    assert!(up.response.clicked(), "Space up clicks it");
    let after = run(&ctx, idle(), &mut add);
    assert!(!after.response.clicked(), "one click");
    Ok(())
}

/// Escape while Space holds a button lets it go, unclicked: egui takes the focus away on
/// Escape (egui-0.38.0 `src/memory/mod.rs`, `Focus::begin_pass`) and the Escape passes on; the
/// focus leaving otherwise does the same.
#[test]
fn escape_or_the_focus_leaving_cancels_a_held_button() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(Button::new("OK"));
    focused(&ctx, &mut add);
    let _ = run(&ctx, key(egui::Key::Space, true), &mut add);
    let _ = run(&ctx, key(egui::Key::Escape, true), &mut add);
    let up = run(&ctx, key(egui::Key::Space, false), &mut add);
    assert!(!up.response.clicked(), "cancelled by Escape");

    focused(&ctx, &mut add);
    let _ = run(&ctx, key(egui::Key::Space, true), &mut add);
    let id = run(&ctx, idle(), &mut add).response.id;
    ctx.memory_mut(|m| m.surrender_focus(id));
    let _ = run(&ctx, idle(), &mut add);
    ctx.memory_mut(|m| m.request_focus(id));
    let _ = run(&ctx, idle(), &mut add);
    let up = run(&ctx, key(egui::Key::Space, false), &mut add);
    assert!(!up.response.clicked(), "cancelled by the focus leaving");
    let after = run(&ctx, idle(), &mut add);
    assert!(!after.response.clicked(), "and no click later");
    Ok(())
}

/// A focused check box toggles once on Space's release, not on its press nor on Enter; held
/// with the pointer away it takes `checkbox.indicator(PRESSED)`'s fill and line, the theme's
/// answer without `HOVER` (Breeze draws the hover line under the pointer only).
#[test]
fn a_check_box_toggles_on_spaces_release_and_held_has_no_hover_line() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let mut on = false;
    let mut add = |ui: &mut egui::Ui| ui.add(CheckBox::new(&mut on, "Check"));
    focused(&ctx, &mut add);
    let enter = run(&ctx, key(egui::Key::Enter, true), &mut add);
    assert!(enter.enter, "Enter passes on");
    // focused, not pressed: the resting box, where egui would draw its pressed entry
    let rest = run(&ctx, idle(), &mut add);
    let place = crate::parts::Parts::of_id(&ctx, rest.response.id)
        .and_then(|p| p.get("indicator"))
        .ok_or("the box's place")?;
    let at_rest = rects(&rest.out)
        .into_iter()
        .rfind(|s| s.rect.center() == place.center())
        .ok_or("the box")?;
    assert_eq!(
        Some(at_rest.fill),
        reads::fill_of(
            &r.checkbox.indicator(S::NONE),
            "checkbox.indicator(NONE).fill"
        )?,
        "focused at rest"
    );
    let _ = run(&ctx, key(egui::Key::Space, true), &mut add);
    let held = run(&ctx, idle(), &mut add);
    let indicator = crate::parts::Parts::of_id(&ctx, held.response.id)
        .and_then(|p| p.get("indicator"))
        .ok_or("the box's place")?;
    // `PRESSED` alone: the core's kde-breeze states the hover pen for `HOVER | PRESSED` only
    // from v0.8.3-core's C9 on (c7-open Q10)
    let part = r.checkbox.indicator(S::PRESSED);
    let line = reads::stroke_color_of(&part).ok_or("kde-breeze states the box's line")?;
    let drawn = rects(&held.out)
        .into_iter()
        .rfind(|s| s.rect.center() == indicator.center())
        .ok_or("the box")?;
    assert_eq!(
        drawn.stroke.color, line,
        "the box's edge, held by Space alone"
    );
    assert_eq!(
        Some(drawn.fill),
        reads::fill_of(&part, "checkbox.indicator(PRESSED).fill")?,
        "the pressed fill"
    );
    let up = run(&ctx, key(egui::Key::Space, false), &mut add);
    assert!(up.response.changed(), "toggled on the release");
    drop(add);
    assert!(on, "checked once");
    Ok(())
}

/// A focused radio button and switch act on Space's release alone; Enter passes on.
#[test]
fn a_radio_button_and_a_switch_act_on_spaces_release() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(RadioButton::new(false, "Radio"));
    focused(&ctx, &mut add);
    let enter = run(&ctx, key(egui::Key::Enter, true), &mut add);
    assert!(!enter.response.clicked() && enter.enter, "Enter");
    let down = run(&ctx, key(egui::Key::Space, true), &mut add);
    assert!(!down.response.clicked(), "Space down");
    let up = run(&ctx, key(egui::Key::Space, false), &mut add);
    assert!(up.response.clicked(), "Space up");

    let ctx = installed(&theme);
    let mut on = false;
    let mut add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut on));
    focused(&ctx, &mut add);
    let enter = run(&ctx, key(egui::Key::Enter, true), &mut add);
    assert!(!enter.response.changed() && enter.enter, "Enter");
    let down = run(&ctx, key(egui::Key::Space, true), &mut add);
    assert!(!down.response.changed(), "Space down");
    let up = run(&ctx, key(egui::Key::Space, false), &mut add);
    assert!(up.response.changed(), "Space up");
    drop(add);
    assert!(on, "switched once");
    Ok(())
}

/// A focused segment is chosen on Space's release, not on its press nor on Enter (kirigami-addons'
/// `SegmentedButton`, K177).
#[test]
fn a_segment_is_chosen_on_spaces_release_and_not_by_enter() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let mut selected = 0usize;
    let mut segment = None;
    let mut add = |ui: &mut egui::Ui| {
        let r = ui.add(SegmentedControl::new(&mut selected, ["One", "Two"]));
        segment = Some(ui.ctx().memory(|m| m.focused()));
        r
    };
    let _ = run(&ctx, idle(), &mut add);
    // the second segment: the second focus stop
    let _ = run(&ctx, pressed(egui::Key::Tab), &mut add);
    let _ = run(&ctx, pressed(egui::Key::Tab), &mut add);
    let _ = run(&ctx, idle(), &mut add);
    let enter = run(&ctx, key(egui::Key::Enter, true), &mut add);
    assert!(enter.enter, "Enter passes on");
    let down = run(&ctx, key(egui::Key::Space, true), &mut add);
    assert!(!down.response.changed(), "Space down");
    let up = run(&ctx, key(egui::Key::Space, false), &mut add);
    assert!(up.response.changed(), "Space up");
    drop(add);
    assert!(segment.flatten().is_some(), "a segment has the focus");
    assert_eq!(selected, 1, "the second segment");
    Ok(())
}

/// A pass in which `key` is pressed with `modifiers`.
fn chord(key: egui::Key, modifiers: egui::Modifiers) -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }],
        focused: true,
        ..Default::default()
    }
}

/// A focused, closed drop-down opens on Space, Alt+Down and F4, and not on Enter, which passes
/// on (QComboBox, kde-more.md K185); Alt+F4 is left to the window.
#[test]
fn a_drop_down_opens_on_space_alt_down_and_f4_not_on_enter() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut add = |ui: &mut egui::Ui| {
        crate::combo_box::ComboBox::from_id_salt("fruit")
            .selected_text("Apple")
            .show_ui(ui, |ui| ui.label("Banana"))
            .response
    };
    let open = |ctx: &egui::Context, id: egui::Id| egui::ComboBox::is_open(ctx, id);
    for (opener, modifiers) in [
        (egui::Key::Space, egui::Modifiers::NONE),
        (egui::Key::ArrowDown, egui::Modifiers::ALT),
        (egui::Key::F4, egui::Modifiers::NONE),
    ] {
        let ctx = installed(&theme);
        focused(&ctx, &mut add);
        let enter = run(&ctx, key(egui::Key::Enter, true), &mut add);
        let id = enter.response.id;
        assert!(enter.enter, "Enter passes on");
        let _ = run(&ctx, idle(), &mut add);
        assert!(!open(&ctx, id), "Enter opens nothing");
        let alt_f4 = run(&ctx, chord(egui::Key::F4, egui::Modifiers::ALT), &mut add);
        let _ = run(&ctx, idle(), &mut add);
        assert!(!open(&ctx, alt_f4.response.id), "Alt+F4 opens nothing");
        let _ = run(&ctx, chord(opener, modifiers), &mut add);
        let _ = run(&ctx, idle(), &mut add);
        assert!(open(&ctx, id), "{opener:?} with {modifiers:?} opens it");
    }
    Ok(())
}
