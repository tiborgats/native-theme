//! Tab past the controls (`button.takes_tab`, macos-rows.md F2F-1.1, F2F-1.2) and a press under
//! AppKit's buttons (`button.interaction` `NsButton`, F2F-2.1).

use super::*;
use crate::slider::RangeSlider;

/// macos-tahoe whose controls take the Tab or not.
fn mac(takes: bool) -> egui::Context {
    installed(&patched_theme(
        Preset::MacosTahoe,
        &format!("[widgets.button]\ninteraction = \"ns_button\"\ntakes_tab = {takes}\n"),
    ))
}

/// The controls of a window, in their order, by the name each is laid under.
const CONTROLS: [&str; 9] = [
    "push", "check", "radio", "switch", "segments", "header", "slider", "range", "drop",
];

/// What the controls of a window hold.
struct Window {
    ctx: egui::Context,
    /// With a text field before the controls and one after them.
    fields: bool,
    text: String,
    on: bool,
    chosen: usize,
    value: f64,
    ends: (f64, f64),
}

impl Window {
    fn new(takes: bool, fields: bool) -> Self {
        let mut window = Self {
            ctx: mac(takes),
            fields,
            text: String::new(),
            on: false,
            chosen: 0,
            value: 50.0,
            ends: (25.0, 75.0),
        };
        for _ in 0..3 {
            window.run(idle());
        }
        window
    }

    /// Lays the window out with `input`; the two fields' responses.
    fn run(&mut self, input: egui::RawInput) -> Vec<egui::Response> {
        let Self {
            ctx,
            fields,
            text,
            on,
            chosen,
            value,
            ends,
        } = self;
        let mut responses = Vec::new();
        let _ = pass(ctx, input, |ui| {
            responses.clear();
            if *fields {
                responses.push(ui.text_edit_singleline(text));
            }
            for control in CONTROLS {
                match control {
                    "push" => ui.add(Button::new("OK")),
                    "check" => ui.add(CheckBox::new(on, "Wrap")),
                    "radio" => ui.add(RadioButton::new(*on, "Left")),
                    "switch" => ui.add(Switch::new(on)),
                    "segments" => ui.add(SegmentedControl::new(chosen, ["Day", "Week"])),
                    "header" => {
                        Expander::new("Details")
                            .show(ui, |ui| ui.label("Body"))
                            .header_response
                    }
                    "slider" => ui.add(Slider::new(value, 0.0..=100.0)),
                    "range" => ui.add(RangeSlider::new(&mut ends.0, &mut ends.1, 0.0..=100.0)),
                    _ => {
                        ComboBox::from_id_salt("fruit")
                            .selected_text("Apple")
                            .show_ui(ui, |ui| ui.label("Banana"))
                            .response
                    }
                };
            }
            if *fields {
                responses.push(ui.text_edit_singleline(text));
            }
        });
        responses
    }

    /// The widget that has the focus after `key` and the passes it asks for.
    fn after(&mut self, key: egui::Key, modifiers: egui::Modifiers) -> Option<egui::Id> {
        self.run(chord(key, modifiers));
        for _ in 0..40 {
            self.run(idle());
        }
        self.ctx.memory(|m| m.focused())
    }
}

/// Where the theme says that Tab does not reach the controls, Tab goes from the text field before
/// them to the one after, and Shift+Tab back; where it does, to the first of them. Were one left
/// in egui's order, the focus would stand on it.
#[test]
fn tab_goes_past_the_controls() -> TestResult {
    for takes in [false, true] {
        let mut window = Window::new(takes, true);
        let fields: Vec<egui::Id> = window.run(idle()).iter().map(|field| field.id).collect();
        let [before, after] = fields.try_into().map_err(|_| "two fields")?;
        window.ctx.memory_mut(|m| m.request_focus(before));
        window.run(idle());
        let (none, shift) = (egui::Modifiers::NONE, egui::Modifiers::SHIFT);
        let next = window.after(egui::Key::Tab, none);
        assert_eq!(next == Some(after), !takes, "Tab, taken {takes}");
        if !takes {
            let back = window.after(egui::Key::Tab, shift);
            assert_eq!(back, Some(before), "Shift+Tab");
        }
    }
    Ok(())
}

/// Each control Tab goes past keeps the focus the program gives it, and Tab takes it on to the
/// text field after them. Were the controls' sense without the focus always, egui would take it
/// from the button, the switch, the segments, the header and the sliders in the next pass.
#[test]
fn a_control_gone_past_keeps_the_programs_focus() -> TestResult {
    use egui::{Key::Tab, Modifiers};
    // the stops of the same window whose controls take the Tab, whose ids are the same
    let mut taken = Window::new(true, true);
    let fields: Vec<egui::Id> = taken.run(idle()).iter().map(|field| field.id).collect();
    let [before, after] = fields.try_into().map_err(|_| "two fields")?;
    taken.ctx.memory_mut(|m| m.request_focus(before));
    taken.run(idle());
    let mut stops = Vec::new();
    for _ in 0..30 {
        let next = taken.after(Tab, Modifiers::NONE).ok_or("no focus")?;
        if next == after {
            break;
        }
        stops.push(next);
    }
    assert!(stops.len() > CONTROLS.len(), "{stops:?}");

    let mut passed = Window::new(false, true);
    for (number, stop) in stops.into_iter().enumerate() {
        passed.ctx.memory_mut(|m| m.request_focus(stop));
        for _ in 0..3 {
            passed.run(idle());
        }
        assert!(passed.ctx.memory(|m| m.has_focus(stop)), "{number}: kept");
        let next = passed.after(Tab, Modifiers::NONE);
        assert_eq!(next, Some(after), "{number}: Tab");
    }
    Ok(())
}

/// In a window of nothing else Tab leaves the focus nowhere, and the window comes to rest. Were
/// each control to hand the focus on for ever, it would ask for passes without end.
#[test]
fn a_window_of_controls_alone_comes_to_rest() {
    let mut window = Window::new(false, false);
    assert_eq!(
        window.after(egui::Key::Tab, egui::Modifiers::NONE),
        None,
        "the focus"
    );
}

/// A press gives AppKit's button no focus, with Full Keyboard Access too, and clicks it at its
/// release, as egui does.
#[test]
fn a_press_gives_app_kits_button_no_focus() -> TestResult {
    for takes in [false, true] {
        let ctx = mac(takes);
        let mut add = |ui: &mut egui::Ui| ui.add(Button::new("OK"));
        let pos = run(&ctx, idle(), &mut add)?.response.rect.center();
        let _ = run(&ctx, moved(pos), &mut add)?;
        let _ = run(&ctx, pointer(pos, true), &mut add)?;
        assert_eq!(ctx.memory(|m| m.focused()), None, "taken {takes}");
        let released = run(&ctx, pointer(pos, false), &mut add)?.response;
        assert!(released.clicked(), "taken {takes}");
        assert_eq!(ctx.memory(|m| m.focused()), None, "taken {takes}");
    }
    Ok(())
}

/// A drop-down Tab goes past has its keys while its list is open and no focus once it is shut, but
/// the one the program gave it before. Were the focus left on it, its next Space would open it
/// again; were it always taken, the program's would be lost.
#[test]
fn a_shut_list_leaves_the_drop_down_no_focus() -> TestResult {
    for given in [false, true] {
        let ctx = mac(false);
        let mut add = |ui: &mut egui::Ui| {
            ComboBox::from_id_salt("fruit")
                .selected_text("Apple")
                .show_ui(ui, |ui| ui.label("Banana"))
                .response
        };
        let laid = run(&ctx, idle(), &mut add)?.response;
        if given {
            ctx.memory_mut(|m| m.request_focus(laid.id));
            let _ = run(&ctx, idle(), &mut add)?;
        }
        egui::Popup::open_id(&ctx, laid.id.with("popup"));
        for _ in 0..3 {
            let _ = run(&ctx, idle(), &mut add)?;
        }
        assert!(egui::ComboBox::is_open(&ctx, laid.id), "its list is open");
        let _ = run(&ctx, key(egui::Key::Escape, true), &mut add)?;
        for _ in 0..3 {
            let _ = run(&ctx, idle(), &mut add)?;
        }
        assert!(!egui::ComboBox::is_open(&ctx, laid.id), "its list is shut");
        let left = ctx.memory(|m| m.focused());
        assert_eq!(left, given.then_some(laid.id), "given {given}");
    }
    Ok(())
}
