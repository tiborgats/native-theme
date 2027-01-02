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

mod gtk;
mod passed_by;
mod win_ui;

/// The `button.interaction` that states Qt's button keys (K177), which kde-breeze states.
const QT_KEYS: &str = "[widgets.button]\ninteraction = \"q_abstract_button\"\n";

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
) -> Result<Answer, &'static str> {
    let mut got = None;
    let mut enter = false;
    let out = pass(ctx, input, |ui| {
        got = Some(add(ui));
        enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
    });
    Ok(Answer {
        out,
        response: got.ok_or("the pass added nothing")?,
        enter,
    })
}

/// Lays `add` out and gives its widget the focus, as the program does.
fn focused(
    ctx: &egui::Context,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> Result<Answer, &'static str> {
    let laid = run(ctx, idle(), &mut add)?;
    ctx.memory_mut(|m| m.request_focus(laid.response.id));
    run(ctx, idle(), &mut add)
}

/// The fill of the rectangle drawn round `rect`'s centre whose rectangle holds `rect`.
fn fill_round(out: &egui::FullOutput, rect: egui::Rect) -> Option<egui::Color32> {
    rects(out)
        .into_iter()
        .rfind(|r| r.rect.expand(1.0).contains_rect(rect) && r.rect.center() == rect.center())
        .map(|r| r.fill)
}

/// Under kde-breeze, a focused button at rest keeps its resting fill (a focus is no press:
/// Breeze keeps `palette.button()`, where egui draws a focus in its pressed entry); Space down
/// on it draws it pressed and clicks nothing; Space up clicks it once; Enter clicks nothing and
/// is still pressed for the widgets after it.
#[test]
fn space_presses_a_button_and_its_release_clicks_it() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(Button::new("OK"));
    focused(&ctx, &mut add)?;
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
    let rest = Look::of(&r, ButtonKind::Push, S::NONE, &mut Vec::new()).fill;
    assert_ne!(rest, held, "the test proves nothing");
    let at_rest = run(&ctx, idle(), &mut add)?;
    assert_eq!(
        fill_round(&at_rest.out, at_rest.response.rect),
        rest,
        "focused at rest: the resting fill"
    );
    let enter = run(&ctx, key(egui::Key::Enter, true), &mut add)?;
    assert!(!enter.response.clicked(), "Enter clicks nothing");
    assert!(enter.enter, "Enter passes on");
    let down = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    assert!(!down.response.clicked(), "Space down clicks nothing");
    let pressed = run(&ctx, idle(), &mut add)?;
    assert_eq!(
        fill_round(&pressed.out, pressed.response.rect),
        held,
        "held"
    );
    let up = run(&ctx, key(egui::Key::Space, false), &mut add)?;
    assert!(up.response.clicked(), "Space up clicks it");
    let after = run(&ctx, idle(), &mut add)?;
    assert!(!after.response.clicked(), "one click");
    Ok(())
}

/// Where the theme states no `button.interaction` (iOS 13) a button's keys are egui's own: Space
/// clicks the focused button at its press, and so does Enter, which it uses (egui-0.38.0
/// `src/context.rs`, `Context::get_response`).
#[test]
fn under_none_space_and_enter_click_a_button_at_their_press() -> TestResult {
    let theme = NtTheme::preset(Preset::Ios13);
    assert_eq!(light(&theme).button.interaction, None);
    let ctx = installed(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(Button::new("OK"));
    focused(&ctx, &mut add)?;
    let down = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    assert!(down.response.clicked(), "Space down clicks it");
    let up = run(&ctx, key(egui::Key::Space, false), &mut add)?;
    assert!(!up.response.clicked(), "Space up clicks nothing more");
    let enter = run(&ctx, key(egui::Key::Enter, true), &mut add)?;
    assert!(enter.response.clicked(), "Enter clicks it");
    Ok(())
}

/// Escape while Space holds a button lets it go, unclicked, and the button keeps the focus and
/// uses the Escape (kde-more.md K1059), where egui takes the focus away on it
/// (egui-0.38.0 `src/memory/mod.rs`, `Focus::begin_pass`); the focus leaving does the same, but
/// the focus is gone.
#[test]
fn escape_or_the_focus_leaving_cancels_a_held_button() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let escape_after = std::cell::Cell::new(false);
    let mut add = |ui: &mut egui::Ui| {
        let r = ui.add(Button::new("OK"));
        escape_after.set(ui.input(|i| i.key_pressed(egui::Key::Escape)));
        r
    };
    focused(&ctx, &mut add)?;
    let _ = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    let escaped = run(&ctx, key(egui::Key::Escape, true), &mut add)?;
    assert!(!escape_after.get(), "the held button used the Escape");
    let _ = run(&ctx, idle(), &mut add)?;
    assert!(
        ctx.memory(|m| m.has_focus(escaped.response.id)),
        "the button keeps the focus"
    );
    let up = run(&ctx, key(egui::Key::Space, false), &mut add)?;
    assert!(!up.response.clicked(), "cancelled by Escape");

    focused(&ctx, &mut add)?;
    let _ = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    let id = run(&ctx, idle(), &mut add)?.response.id;
    ctx.memory_mut(|m| m.surrender_focus(id));
    let _ = run(&ctx, idle(), &mut add)?;
    ctx.memory_mut(|m| m.request_focus(id));
    let _ = run(&ctx, idle(), &mut add)?;
    let up = run(&ctx, key(egui::Key::Space, false), &mut add)?;
    assert!(!up.response.clicked(), "cancelled by the focus leaving");
    let after = run(&ctx, idle(), &mut add)?;
    assert!(!after.response.clicked(), "and no click later");
    Ok(())
}

/// The window losing the focus while Space holds a button cancels the press
/// (kde-more.md K1060): a later release clicks nothing; so does a release that
/// went to another window, Space no longer down when the window has the focus again.
#[test]
fn the_window_losing_the_focus_cancels_a_held_button() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(Button::new("OK"));
    let rest = Look::of(&r, ButtonKind::Push, S::NONE, &mut Vec::new()).fill;
    for lost in [
        egui::RawInput {
            focused: false,
            ..Default::default()
        },
        egui::RawInput {
            events: vec![egui::Event::WindowFocused(false)],
            focused: true,
            ..Default::default()
        },
    ] {
        focused(&ctx, &mut add)?;
        let _ = run(&ctx, key(egui::Key::Space, true), &mut add)?;
        let _ = run(&ctx, lost, &mut add)?;
        let shown = run(&ctx, idle(), &mut add)?;
        assert_eq!(
            fill_round(&shown.out, shown.response.rect),
            rest,
            "no longer drawn pressed"
        );
        let up = run(&ctx, key(egui::Key::Space, false), &mut add)?;
        assert!(!up.response.clicked(), "cancelled");
    }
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
    focused(&ctx, &mut add)?;
    let enter = run(&ctx, key(egui::Key::Enter, true), &mut add)?;
    assert!(enter.enter, "Enter passes on");
    // focused, not pressed: the resting box, where egui would draw its pressed entry
    let rest = run(&ctx, idle(), &mut add)?;
    let place = crate::parts::Parts::of_id(&ctx, rest.response.id)
        .and_then(|p| p.get("indicator"))
        .ok_or("the box's place")?;
    let at_rest = indicator::drawn(&rest.out, place.center());
    assert_eq!(
        at_rest.fill,
        reads::fill_of(
            &r.checkbox.indicator(S::NONE),
            "checkbox.indicator(NONE).fill"
        )?,
        "focused at rest"
    );
    let _ = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    let held = run(&ctx, idle(), &mut add)?;
    let part = r.checkbox.indicator(S::PRESSED);
    let line = reads::stroke_color_of(&part).ok_or("kde-breeze states the box's line")?;
    assert_ne!(
        Some(line),
        reads::stroke_color_of(&r.checkbox.indicator(S::HOVER | S::PRESSED)),
        "kde-breeze's hover line is another, else this proves nothing"
    );
    let drawn = indicator::drawn(&held.out, place.center());
    assert_eq!(
        drawn.line.map(|drawn| drawn.color),
        Some(line),
        "the box's edge, held by Space alone"
    );
    assert_eq!(drawn.line, at_rest.line, "the edge it has at rest");
    assert_eq!(
        drawn.fill,
        reads::fill_of(&part, "checkbox.indicator(PRESSED).fill")?,
        "the pressed fill"
    );
    let up = run(&ctx, key(egui::Key::Space, false), &mut add)?;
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
    focused(&ctx, &mut add)?;
    let enter = run(&ctx, key(egui::Key::Enter, true), &mut add)?;
    assert!(!enter.response.clicked() && enter.enter, "Enter");
    let down = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    assert!(!down.response.clicked(), "Space down");
    let up = run(&ctx, key(egui::Key::Space, false), &mut add)?;
    assert!(up.response.clicked(), "Space up");

    let ctx = installed(&theme);
    let mut on = false;
    let mut add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut on));
    focused(&ctx, &mut add)?;
    let enter = run(&ctx, key(egui::Key::Enter, true), &mut add)?;
    assert!(!enter.response.changed() && enter.enter, "Enter");
    let down = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    assert!(!down.response.changed(), "Space down");
    let up = run(&ctx, key(egui::Key::Space, false), &mut add)?;
    assert!(up.response.changed(), "Space up");
    drop(add);
    assert!(on, "switched once");
    Ok(())
}

/// A radio button held by Space with the pointer away has `radio.indicator(PRESSED)`'s line and
/// fill, the theme's answer without `HOVER`, on the circle it has at rest.
#[test]
fn a_held_radio_button_has_no_hover_line() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(RadioButton::new(false, "Radio"));
    let rest = focused(&ctx, &mut add)?;
    let _ = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    let held = run(&ctx, idle(), &mut add)?;
    let place = crate::parts::Parts::of_id(&ctx, held.response.id)
        .and_then(|p| p.get("indicator"))
        .ok_or("the circle's place")?
        .center();
    let [at_rest, drawn] = [&rest, &held].map(|answer| indicator::drawn(&answer.out, place));
    let line = drawn.line.ok_or("the line")?;
    let part = r.radio.indicator(S::PRESSED);
    assert_eq!(Some(line.color), reads::stroke_color_of(&part), "the line");
    assert_eq!(drawn.line, at_rest.line, "the line it has at rest");
    assert_ne!(
        reads::stroke_color_of(&part),
        reads::stroke_color_of(&r.radio.indicator(S::HOVER | S::PRESSED)),
        "kde-breeze's hover line is another, else this proves nothing"
    );
    assert_eq!(Some(line.width), reads::stroke_width_of(&part), "its width");
    assert_eq!(
        drawn.fill,
        reads::fill_of(&part, "radio.indicator(PRESSED).fill")?,
        "the fill"
    );
    assert_eq!(drawn.across, at_rest.across, "the circle's size");
    Ok(())
}

/// A switch held by Space letters its label as one held by the pointer, `switch.label(PRESSED)`'s
/// colour: in a kde-breeze that states one.
#[test]
fn a_held_switch_has_its_pressed_look() -> TestResult {
    use native_theme_egui::native_theme::{Color, SwitchRule, TextPatch, ThemePatch};
    let red = TextPatch::new().color(Color::new(1.0, 0.0, 0.0, 1.0));
    let theme = NtTheme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().switch(SwitchRule::new().states(S::PRESSED).label(red)));
    let ctx = installed(&theme);
    let mut on = false;
    let mut add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut on).label("Wi-Fi"));
    let letters = |answer: &Answer| {
        flat(&answer.out.shapes).into_iter().find_map(|s| match s {
            egui::Shape::Text(text) => {
                Some(text.override_text_color.unwrap_or(text.fallback_color))
            }
            _ => None,
        })
    };
    let rest = focused(&ctx, &mut add)?;
    assert_ne!(letters(&rest), Some(egui::Color32::RED), "focused at rest");
    let _ = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    let held = run(&ctx, idle(), &mut add)?;
    assert_eq!(letters(&held), Some(egui::Color32::RED), "held by Space");
    let _ = run(&ctx, key(egui::Key::Space, false), &mut add)?;
    let after = run(&ctx, idle(), &mut add)?;
    assert_ne!(letters(&after), Some(egui::Color32::RED), "released");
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
    let _ = run(&ctx, idle(), &mut add)?;
    // the second segment: the second focus stop
    let _ = run(&ctx, pressed(egui::Key::Tab), &mut add)?;
    let _ = run(&ctx, pressed(egui::Key::Tab), &mut add)?;
    let _ = run(&ctx, idle(), &mut add)?;
    let enter = run(&ctx, key(egui::Key::Enter, true), &mut add)?;
    assert!(enter.enter, "Enter passes on");
    let down = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    assert!(!down.response.changed(), "Space down");
    let up = run(&ctx, key(egui::Key::Space, false), &mut add)?;
    assert!(up.response.changed(), "Space up");
    drop(add);
    assert!(segment.flatten().is_some(), "a segment has the focus");
    assert_eq!(selected, 1, "the second segment");
    Ok(())
}

/// A focused segment at rest is drawn in its resting look, not in the fill the theme states for
/// a hovered or pressed one (a focus is no press, where egui draws a focus in its pressed
/// entry); while Space holds it, in the pressed one: under material-3, whose control is one frame
/// and states the two apart (kde-breeze's boxes: `tests/segments.rs`).
#[test]
fn a_focused_segment_is_drawn_pressed_only_while_held() -> TestResult {
    use native_theme_egui::native_theme::WidgetState;
    let theme = patched_theme(Preset::Material3, QT_KEYS);
    let r = light(&theme);
    assert!(!crate::segmented_control::boxes::stated(&r), "one frame");
    let fill = |state: WidgetState| {
        native_theme_egui::fill_of(&r.segmented_control.segment(state), "segment")
    };
    let hover = fill(WidgetState::HOVER)?.ok_or("no hover fill")?;
    let press = fill(WidgetState::PRESSED)?.ok_or("no pressed fill")?;
    assert_ne!(hover, press, "the case");
    let ctx = installed(&theme);
    let mut selected = 0usize;
    let mut add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut selected, ["One", "Two"]));
    let _ = run(&ctx, idle(), &mut add)?;
    let _ = run(&ctx, pressed(egui::Key::Tab), &mut add)?;
    let _ = run(&ctx, pressed(egui::Key::Tab), &mut add)?;
    let rest = run(&ctx, idle(), &mut add)?;
    let segment = Parts::of(&rest.response)
        .and_then(|parts| parts.get("segment_1"))
        .ok_or("no second segment")?;
    let filled = |out: &egui::FullOutput, fill: egui::Color32| {
        rects(out)
            .iter()
            .any(|r| r.rect == segment && r.fill == fill)
    };
    for fill in [hover, press] {
        assert!(!filled(&rest.out, fill), "focused at rest");
    }
    let _ = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    let held = run(&ctx, idle(), &mut add)?;
    assert!(filled(&held.out, press), "held by Space");
    Ok(())
}

/// With no atlas the segments are egui's own buttons and keep egui's keys: Space clicks the
/// focused one on its press.
#[test]
fn without_an_atlas_a_segment_keeps_eguis_keys() -> TestResult {
    let ctx = egui::Context::default();
    let mut selected = 0usize;
    let mut add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut selected, ["One", "Two"]));
    let _ = run(&ctx, idle(), &mut add)?;
    let _ = run(&ctx, pressed(egui::Key::Tab), &mut add)?;
    let _ = run(&ctx, pressed(egui::Key::Tab), &mut add)?;
    let _ = run(&ctx, idle(), &mut add)?;
    let down = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    drop(add);
    assert!(down.response.changed(), "Space down chose it");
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
        focused(&ctx, &mut add)?;
        let enter = run(&ctx, key(egui::Key::Enter, true), &mut add)?;
        let id = enter.response.id;
        assert!(enter.enter, "Enter passes on");
        let _ = run(&ctx, idle(), &mut add)?;
        assert!(!open(&ctx, id), "Enter opens nothing");
        let alt_f4 = run(&ctx, chord(egui::Key::F4, egui::Modifiers::ALT), &mut add)?;
        let _ = run(&ctx, idle(), &mut add)?;
        assert!(!open(&ctx, alt_f4.response.id), "Alt+F4 opens nothing");
        let _ = run(&ctx, chord(opener, modifiers), &mut add)?;
        let _ = run(&ctx, idle(), &mut add)?;
        assert!(open(&ctx, id), "{opener:?} with {modifiers:?} opens it");
    }
    Ok(())
}

/// The expander's header is a Tab stop, and Space and Enter (Return too, one key to egui) open
/// and close it, as KCollapsibleGroupBox's does (kde-more.md K201: the focus by Tab only, Space
/// and Return toggle).
#[test]
fn the_expander_takes_tab_and_toggles_on_space_and_enter() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut add = |ui: &mut egui::Ui| {
        Expander::new("Details")
            .show(ui, |ui| ui.label("Body"))
            .header_response
    };
    let laid = run(&ctx, idle(), &mut add)?;
    let tab = run(&ctx, key(egui::Key::Tab, true), &mut add)?;
    let _ = run(&ctx, idle(), &mut add)?;
    let held = ctx.memory(egui::Memory::focused);
    assert_eq!(held, Some(tab.response.id), "Tab reaches the header");
    let open = |ctx: &egui::Context| {
        egui::collapsing_header::CollapsingState::load(ctx, laid.response.id)
            .is_some_and(|state| state.is_open())
    };
    let mut want = false;
    assert_eq!(open(&ctx), want);
    for toggler in [
        egui::Key::Space,
        egui::Key::Enter,
        egui::Key::Enter,
        egui::Key::Space,
    ] {
        let _ = run(&ctx, key(toggler, true), &mut add)?;
        let _ = run(&ctx, key(toggler, false), &mut add)?;
        want = !want;
        assert_eq!(open(&ctx), want, "{toggler:?}");
    }
    Ok(())
}

/// In an open list Enter reaches the focused row, which it chooses (QComboBox, K185): Enter
/// passes on from the closed drop-down alone.
#[test]
fn an_open_lists_focused_row_takes_enter() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let chosen = std::cell::Cell::new(0_u8);
    let row = std::cell::Cell::new(None);
    let mut add = |ui: &mut egui::Ui| {
        crate::combo_box::ComboBox::from_id_salt("fruit")
            .selected_text("Apple")
            .show_ui(ui, |ui| {
                let mut value = chosen.get();
                row.set(Some(ui.selectable_value(&mut value, 1, "Banana").id));
                chosen.set(value);
            })
            .response
    };
    focused(&ctx, &mut add)?;
    let opened = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    let _ = run(&ctx, idle(), &mut add)?;
    assert!(
        egui::ComboBox::is_open(&ctx, opened.response.id),
        "Space opens it"
    );
    let row = row.get().ok_or("no row in the open list")?;
    ctx.memory_mut(|m| m.request_focus(row));
    let _ = run(&ctx, idle(), &mut add)?;
    let _ = run(&ctx, key(egui::Key::Enter, true), &mut add)?;
    assert_eq!(chosen.get(), 1, "Enter chose the focused row");
    Ok(())
}
