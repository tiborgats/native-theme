//! WinUI's buttons (`button.interaction` `WinUiButton`, windows.md E144).

use super::*;

const WIN_UI_KEYS: &str = "[widgets.button]\ninteraction = \"win_ui_button\"\n";

fn windows() -> egui::Context {
    installed(&patched_theme(Preset::Windows11, WIN_UI_KEYS))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Which {
    Push,
    Check,
    Radio,
    Switch,
    Segments,
    Header,
}

const ALL: [Which; 6] = [
    Which::Push,
    Which::Check,
    Which::Radio,
    Which::Switch,
    Which::Segments,
    Which::Header,
];

impl Which {
    fn add(self, ui: &mut egui::Ui, on: &mut bool, chosen: &mut usize) -> egui::Response {
        match self {
            Self::Push => ui.add(Button::new("OK")),
            Self::Check => ui.add(CheckBox::new(on, "Wrap")),
            Self::Radio => ui.add(RadioButton::new(*on, "Left")),
            Self::Switch => ui.add(Switch::new(on)),
            Self::Segments => ui.add(SegmentedControl::new(chosen, ["Day", "Week"])),
            Self::Header => {
                Expander::new("Details")
                    .show(ui, |ui| ui.label("Body"))
                    .header_response
            }
        }
    }

    /// Whether Enter presses it as Space does.
    fn takes_enter(self) -> bool {
        matches!(self, Self::Push | Self::Segments | Self::Header)
    }
}

/// Whether `which`, given the focus by Tab, acted in the pass of each of `inputs`.
fn acted(which: Which, inputs: &[egui::RawInput]) -> Result<Vec<bool>, &'static str> {
    let ctx = windows();
    let (mut on, mut chosen) = (false, 1);
    let mut add = |ui: &mut egui::Ui| which.add(ui, &mut on, &mut chosen);
    let _ = run(&ctx, idle(), &mut add)?;
    let _ = run(&ctx, key(egui::Key::Tab, true), &mut add)?;
    let _ = run(&ctx, key(egui::Key::Tab, false), &mut add)?;
    inputs
        .iter()
        .map(|input| {
            let response = run(&ctx, input.clone(), &mut add)?.response;
            Ok(response.clicked() || response.changed())
        })
        .collect()
}

/// Space acts at its release, a repeat of it nothing, and Enter the same on a push button, a
/// segment and an expander's header and nothing on the others. Were the keys egui's, each would
/// act at the press.
#[test]
fn a_key_acts_at_its_release() -> TestResult {
    use egui::Key::{Enter, Space};
    for which in ALL {
        for (pressed, want) in [(Space, true), (Enter, which.takes_enter())] {
            let inputs = [key(pressed, true), key(pressed, true), key(pressed, false)];
            let got = acted(which, &inputs)?;
            assert_eq!(got, [false, false, want], "{which:?}, {pressed:?}");
        }
    }
    Ok(())
}

/// Another key pressed while Space is down drops the press. Were it kept, the release would act.
#[test]
fn another_key_drops_the_press() -> TestResult {
    use egui::Key::{A, Space};
    for which in ALL {
        let inputs = [
            key(Space, true),
            key(A, true),
            key(A, false),
            key(Space, false),
        ];
        assert_eq!(acted(which, &inputs)?, [false; 4], "{which:?}");
    }
    Ok(())
}

/// A press of the primary button gives each of them the focus, with no ring, and acts at its
/// release over the control. Were the focus egui's, nothing would have it; were it a key's, the
/// ring would show.
#[test]
fn a_press_gives_the_focus_without_its_ring() -> TestResult {
    for which in ALL {
        let ctx = windows();
        let (mut on, mut chosen) = (false, 1);
        let mut add = |ui: &mut egui::Ui| which.add(ui, &mut on, &mut chosen);
        let rect = run(&ctx, idle(), &mut add)?.response.rect;
        let pos = rect.left_center() + egui::vec2(8.0, 0.0);
        let _ = run(&ctx, moved(pos), &mut add)?;
        let pressed = run(&ctx, pointer(pos, true), &mut add)?.response;
        let focused = ctx.memory(|m| m.focused()).ok_or("no focus")?;
        assert!(!pressed.clicked(), "{which:?}: at the press");
        assert!(
            !native_theme_egui::focus_by_key(&ctx, focused),
            "{which:?}: its ring"
        );
        let released = run(&ctx, pointer(pos, false), &mut add)?.response;
        assert!(released.clicked() || released.changed(), "{which:?}");
    }
    Ok(())
}

/// Space held draws a push button pressed and a switch not. Were the switch's press the button's,
/// its track would have the pressed fill.
#[test]
fn space_draws_a_switch_not_pressed() -> TestResult {
    let ctx = windows();
    let mut on = false;
    let mut add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut on));
    let rest = focused(&ctx, &mut add)?;
    let held = run(&ctx, key(egui::Key::Space, true), &mut add)?;
    let track = |answer: &Answer| {
        let parts = Parts::of(&answer.response)?;
        fill_round(&answer.out, parts.get("track")?)
    };
    let rest = track(&rest).ok_or("no track")?;
    assert_eq!(track(&held), Some(rest));
    Ok(())
}

/// The keypad's `+` checks a check box and its `-` unchecks it, each at its press; the `+` above
/// the letters, which egui tells by its place, does nothing, nor either on a box of three states.
#[test]
fn the_keypads_signs_check_and_uncheck() -> TestResult {
    use egui::Key::{Equals, Minus, Plus};
    let sign = |key: egui::Key, physical: egui::Key| egui::RawInput {
        events: vec![egui::Event::Key {
            key,
            physical_key: Some(physical),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        ..idle()
    };
    for mixed in [false, true] {
        let ctx = windows();
        let mut on = false;
        let mut shown = |input: egui::RawInput| {
            let mut add = |ui: &mut egui::Ui| {
                let response = ui.add(CheckBox::new(&mut on, "Wrap").indeterminate(mixed));
                response.request_focus();
                response
            };
            let changed = run(&ctx, input, &mut add)?.response.changed();
            Ok::<_, &'static str>((on, changed))
        };
        let _ = shown(idle())?;
        let _ = shown(idle())?;
        for (key, physical, want) in [
            (Plus, Equals, (false, false)),
            (Plus, Plus, (!mixed, !mixed)),
            (Plus, Plus, (!mixed, false)),
            (Minus, Minus, (false, !mixed)),
        ] {
            let case = format!("{key:?} at {physical:?}, mixed {mixed}");
            assert_eq!(shown(sign(key, physical))?, want, "{case}");
        }
    }
    Ok(())
}

/// A group of radio buttons between two push buttons, the `chosen` one on; what has the focus and
/// which is chosen after each of `keys`, the buttons numbered from the first push button.
fn walked(
    mut chosen: usize,
    keys: &[(egui::Key, egui::Modifiers)],
) -> Result<Vec<(Option<usize>, usize)>, &'static str> {
    let ctx = windows();
    let mut ids = Vec::new();
    let mut shown = |input: egui::RawInput| {
        let _ = pass(&ctx, input, |ui| {
            ids.clear();
            ids.push(ui.add(Button::new("Back")).id);
            for (index, label) in ["Left", "Centre", "Right"].into_iter().enumerate() {
                let radio =
                    RadioButton::new(chosen == index, label).group(egui::Id::unique("justify"));
                let response = ui.add(radio);
                if response.clicked() {
                    chosen = index;
                }
                ids.push(response.id);
            }
            ids.push(ui.add(Button::new("On")).id);
        });
        let focused = ctx.memory(|m| m.focused());
        (ids.iter().position(|id| Some(*id) == focused), chosen)
    };
    for _ in 0..2 {
        let _ = shown(idle());
    }
    Ok(keys
        .iter()
        .map(|(key, modifiers)| {
            let _ = shown(chord(*key, *modifiers));
            for _ in 0..3 {
                let _ = shown(idle());
            }
            shown(idle())
        })
        .collect())
}

/// Tab stops once in a group, at the chosen button, and Shift+Tab too. Were each button a stop of
/// its own, as egui has it, the third Tab would be in the group still.
#[test]
fn a_radio_group_is_one_tab_stop() -> TestResult {
    use egui::Key::Tab;
    let (none, shift) = (egui::Modifiers::NONE, egui::Modifiers::SHIFT);
    let keys = [
        (Tab, none),
        (Tab, none),
        (Tab, none),
        (Tab, shift),
        (Tab, shift),
    ];
    let got = walked(1, &keys)?;
    let want = [Some(0), Some(2), Some(4), Some(2), Some(0)];
    assert_eq!(got, want.map(|focus| (focus, 1)));
    Ok(())
}

/// The arrows move the focus and choose, with Ctrl they move it alone, and they do not go round at
/// an end. Were Ctrl's read as the plain one's, the button would be chosen.
#[test]
fn the_arrows_of_a_radio_group_choose_but_with_ctrl() -> TestResult {
    use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Tab};
    let (none, ctrl) = (egui::Modifiers::NONE, egui::Modifiers::CTRL);
    let keys = [
        (Tab, none),
        (Tab, none),
        (ArrowDown, none),
        (ArrowRight, none),
        (ArrowDown, none),
        (ArrowLeft, ctrl),
        (ArrowUp, none),
        (ArrowUp, none),
    ];
    let want = [
        (Some(0), 0),
        (Some(1), 0),
        (Some(2), 1),
        (Some(3), 2),
        (Some(3), 2),
        (Some(2), 2),
        (Some(1), 0),
        (Some(1), 0),
    ];
    assert_eq!(walked(0, &keys)?, want);
    Ok(())
}
