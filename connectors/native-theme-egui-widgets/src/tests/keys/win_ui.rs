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
fn walked(chosen: usize, keys: &[(egui::Key, egui::Modifiers)]) -> Vec<(Option<usize>, usize)> {
    walked_in(&windows(), column, chosen, keys)
}

/// Lays the buttons of a group out, each by the closure with its number.
type Lay = fn(&mut egui::Ui, &mut dyn FnMut(&mut egui::Ui, usize));

/// Three in one column.
fn column(ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui, usize)) {
    for index in 0..3 {
        add(ui, index);
    }
}

/// [`walked`] under the theme of `ctx`, the group laid out by `lay`.
fn walked_in(
    ctx: &egui::Context,
    lay: Lay,
    mut chosen: usize,
    keys: &[(egui::Key, egui::Modifiers)],
) -> Vec<(Option<usize>, usize)> {
    let mut ids = Vec::new();
    let mut shown = |input: egui::RawInput| {
        let _ = pass(ctx, input, |ui| {
            ids.clear();
            ids.push(ui.add(Button::new("Back")).id);
            lay(ui, &mut |ui: &mut egui::Ui, index: usize| {
                let radio =
                    RadioButton::new(chosen == index, "Left").group(egui::Id::unique("justify"));
                let response = ui.add(radio);
                if response.clicked() {
                    chosen = index;
                }
                ids.push(response.id);
            });
            ids.push(ui.add(Button::new("On")).id);
        });
        let focused = ctx.memory(|m| m.focused());
        (ids.iter().position(|id| Some(*id) == focused), chosen)
    };
    for _ in 0..2 {
        let _ = shown(idle());
    }
    keys.iter()
        .map(|(key, modifiers)| {
            let _ = shown(chord(*key, *modifiers));
            for _ in 0..3 {
                let _ = shown(idle());
            }
            shown(idle())
        })
        .collect()
}

/// Tab stops once in a group, at the chosen button, and Shift+Tab too, both where the theme states
/// the buttons' room and where egui lays them. Were each button a stop of its own, as egui has it,
/// the third Tab would be in the group still, and the Shift+Tabs at the last and the first button.
#[test]
fn a_radio_group_is_one_tab_stop() {
    use egui::Key::Tab;
    let (none, shift) = (egui::Modifiers::NONE, egui::Modifiers::SHIFT);
    let keys = [
        (Tab, none),
        (Tab, none),
        (Tab, none),
        (Tab, shift),
        (Tab, shift),
    ];
    let want = [Some(0), Some(2), Some(4), Some(2), Some(0)];
    // Material states no room round a radio button, which is then egui's own
    let unsized_rows = patched_theme(Preset::Material3, WIN_UI_KEYS);
    let r = light(&unsized_rows);
    let (row, words) = (r.radio.container(S::NONE), r.radio.label(S::NONE));
    assert!(crate::contained::Room::of(&r, &row, &words).is_none());
    for ctx in [windows(), installed(&unsized_rows)] {
        let got = walked_in(&ctx, column, 1, &keys);
        assert_eq!(got, want.map(|focus| (focus, 1)));
    }
}

/// Down and Up move the focus and choose, with Ctrl they move it alone, and they do not go round at
/// an end; Right and Left do nothing in a column. Were Ctrl's read as the plain one's, the button
/// would be chosen.
#[test]
fn the_arrows_of_a_radio_group_choose_but_with_ctrl() {
    use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Tab};
    let (none, ctrl) = (egui::Modifiers::NONE, egui::Modifiers::CTRL);
    let keys = [
        (Tab, none),
        (Tab, none),
        (ArrowDown, none),
        (ArrowRight, none),
        (ArrowLeft, none),
        (ArrowDown, none),
        (ArrowDown, none),
        (ArrowUp, ctrl),
        (ArrowUp, none),
        (ArrowUp, none),
    ];
    let want = [
        (Some(0), 0),
        (Some(1), 0),
        (Some(2), 1),
        (Some(2), 1),
        (Some(2), 1),
        (Some(3), 2),
        (Some(3), 2),
        (Some(2), 2),
        (Some(1), 0),
        (Some(1), 0),
    ];
    assert_eq!(walked(0, &keys), want);
}

/// Right and Left go to the button that lies there, in a row laid from either side and between two
/// columns, and nowhere where none does; Down goes on in the buttons' order. Were they Down and Up,
/// Right would go down a column, and Left along a row laid from the right the wrong way.
#[test]
fn right_and_left_go_to_the_radio_button_that_lies_there() {
    use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, Tab};
    let row: Lay = |ui, add| {
        ui.horizontal(|ui| column(ui, add));
    };
    let from_the_right: Lay = |ui, add| {
        let size = egui::vec2(ui.available_width(), 40.0);
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.allocate_ui_with_layout(size, layout, |ui| column(ui, add));
    };
    // the first two in one column, the other two in the next
    let columns: Lay = |ui, add| {
        ui.horizontal(|ui| {
            for first in [0, 2] {
                ui.vertical(|ui| {
                    add(ui, first);
                    add(ui, first + 1);
                });
            }
        });
    };
    // the buttons numbered from the group's first, the focus on the first
    for (name, lay, steps) in [
        (
            "a row",
            row,
            vec![
                (ArrowLeft, 0),
                (ArrowRight, 1),
                (ArrowRight, 2),
                (ArrowRight, 2),
                (ArrowLeft, 1),
            ],
        ),
        (
            "a row from the right",
            from_the_right,
            vec![
                (ArrowRight, 0),
                (ArrowLeft, 1),
                (ArrowLeft, 2),
                (ArrowRight, 1),
            ],
        ),
        (
            "two columns",
            columns,
            vec![
                (ArrowRight, 2),
                (ArrowRight, 2),
                (ArrowLeft, 0),
                (ArrowDown, 1),
                (ArrowLeft, 1),
                (ArrowRight, 3),
                (ArrowLeft, 1),
                (ArrowDown, 2),
            ],
        ),
    ] {
        let keys: Vec<_> = [Tab, Tab]
            .into_iter()
            .chain(steps.iter().map(|(key, _)| *key))
            .map(|key| (key, egui::Modifiers::NONE))
            .collect();
        let got = walked_in(&windows(), lay, 0, &keys);
        let want: Vec<_> = [(Some(0), 0), (Some(1), 0)]
            .into_iter()
            .chain(steps.iter().map(|(_, to)| (Some(to + 1), *to)))
            .collect();
        assert_eq!(got, want, "{name}");
    }
}
