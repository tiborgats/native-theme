//! GTK's buttons (`button.interaction` `GtkButton`, GN-89.25, GN-89.26), each beside KDE's.

use super::*;

const GTK_KEYS: &str = "[widgets.button]\ninteraction = \"gtk_button\"\n";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Which {
    Push,
    Check,
    Radio,
    Switch,
    Segments,
}

impl Which {
    fn add(self, ui: &mut egui::Ui, on: &mut bool, chosen: &mut usize) -> egui::Response {
        match self {
            Self::Push => ui.add(Button::new("OK")),
            Self::Check => ui.add(CheckBox::new(on, "Wrap")),
            Self::Radio => ui.add(RadioButton::new(*on, "Left")),
            Self::Switch => ui.add(Switch::new(on)),
            Self::Segments => ui.add(SegmentedControl::new(chosen, ["Day", "Week"])),
        }
    }
}

/// Each `repeat`s as egui marks it: pressed again with no release between.
fn acts(theme: &NtTheme, which: Which, key_of: egui::Key) -> Result<[bool; 3], &'static str> {
    let ctx = installed(theme);
    let (mut on, mut chosen) = (false, 1);
    let mut add = |ui: &mut egui::Ui| which.add(ui, &mut on, &mut chosen);
    let _ = run(&ctx, idle(), &mut add)?;
    let _ = run(&ctx, key(egui::Key::Tab, true), &mut add)?;
    let _ = run(&ctx, key(egui::Key::Tab, false), &mut add)?;
    let mut acted = |input| {
        let response = run(&ctx, input, &mut add)?.response;
        Ok::<bool, &'static str>(response.clicked() || response.changed())
    };
    Ok([
        acted(key(key_of, true))?,
        acted(key(key_of, true))?,
        acted(key(key_of, false))?,
    ])
}

/// Space and Return act at the key's press, a repeat of the held key and the release do nothing
/// (GN-89.26); KDE's Space acts at the release and its Return not at all. Were the repeat left to
/// egui, each but the chosen segment would act twice.
#[test]
fn a_held_key_acts_once_at_its_press() -> TestResult {
    use Which::{Check, Push, Radio, Segments, Switch};
    use egui::Key::{Enter, Space};
    let gnome = patched_theme(Preset::Adwaita, GTK_KEYS);
    let kde = NtTheme::preset(Preset::KdeBreeze);
    for which in [Push, Check, Radio, Switch, Segments] {
        for (name, theme, pressed, want) in [
            ("GNOME", &gnome, Space, [true, false, false]),
            ("GNOME", &gnome, Enter, [true, false, false]),
            ("KDE", &kde, Space, [false, false, true]),
            ("KDE", &kde, Enter, [false, false, false]),
        ] {
            let got = acts(theme, which, pressed)?;
            assert_eq!(got, want, "{name}: {which:?}, {pressed:?}");
        }
    }
    Ok(())
}

/// A press of the primary button gives the focus to all but the switch under GTK's model
/// (GN-89.25), and of the secondary to none; under a theme that states none no press does, as
/// egui has it.
#[test]
fn a_press_gives_the_focus_to_all_but_the_switch() -> TestResult {
    use Which::{Check, Push, Radio, Segments, Switch};
    use egui::PointerButton::{Primary, Secondary};
    let gnome = patched_theme(Preset::Adwaita, GTK_KEYS);
    let silent = NtTheme::preset(Preset::Ios13);
    for which in [Push, Check, Radio, Switch, Segments] {
        for (name, theme, button, focus) in [
            ("GNOME", &gnome, Primary, which != Switch),
            ("GNOME", &gnome, Secondary, false),
            ("none", &silent, Primary, false),
        ] {
            let ctx = installed(theme);
            let (mut on, mut chosen) = (false, 1);
            let mut add = |ui: &mut egui::Ui| which.add(ui, &mut on, &mut chosen);
            let rect = run(&ctx, idle(), &mut add)?.response.rect;
            let pos = rect.left_center() + egui::vec2(8.0, 0.0);
            let _ = run(&ctx, moved(pos), &mut add)?;
            let press = |pressed| egui::RawInput {
                events: vec![egui::Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }],
                ..idle()
            };
            let _ = run(&ctx, press(true), &mut add)?;
            let at_press = ctx.memory(|m| m.focused()).is_some();
            let _ = run(&ctx, press(false), &mut add)?;
            let _ = run(&ctx, idle(), &mut add)?;
            let after = ctx.memory(|m| m.focused()).is_some();
            let case = format!("{name}: {which:?}, {button:?}");
            assert_eq!([at_press, after], [focus; 2], "{case}");
        }
    }
    Ok(())
}

/// The primary button acts at its release over the control its press began on, dragged off it and
/// back too, and neither let go beside it nor begun there nor by another button (GN-89.25); under
/// a theme that states none egui counts no click once the pointer has gone. A switch that was
/// dragged to its side stays as it was, which GTK's own slide decides. Were the release left to
/// egui, no control would act after the way off and back.
#[test]
fn a_release_over_the_pressed_control_acts_wherever_the_pointer_went() -> TestResult {
    use Which::{Check, Push, Radio, Segments, Switch};
    use egui::PointerButton::{Middle, Primary, Secondary};
    let gnome = patched_theme(Preset::Adwaita, GTK_KEYS);
    let silent = NtTheme::preset(Preset::Ios13);
    let (down, side) = (egui::vec2(0.0, 200.0), egui::vec2(200.0, 0.0));
    let here = egui::Vec2::ZERO;
    for which in [Push, Check, Radio, Switch, Segments] {
        for (name, theme, by, [from, between, to], want) in [
            ("GNOME", &gnome, Primary, [here, down, here], true),
            (
                "GNOME",
                &gnome,
                Primary,
                [here, side, here],
                which != Switch,
            ),
            ("GNOME", &gnome, Primary, [here, here, here], true),
            ("GNOME", &gnome, Primary, [here, down, down], false),
            ("GNOME", &gnome, Primary, [down, down, here], false),
            ("GNOME", &gnome, Secondary, [here, down, here], false),
            ("GNOME", &gnome, Middle, [here, down, here], false),
            ("none", &silent, Primary, [here, down, here], false),
            ("none", &silent, Primary, [here, here, here], true),
        ] {
            let ctx = installed(theme);
            let (mut on, mut chosen) = (false, 1);
            let mut add = |ui: &mut egui::Ui| which.add(ui, &mut on, &mut chosen);
            let rect = run(&ctx, idle(), &mut add)?.response.rect;
            let pos = rect.left_center() + egui::vec2(8.0, 0.0);
            let press = |at, pressed| egui::RawInput {
                events: vec![egui::Event::PointerButton {
                    pos: at,
                    button: by,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }],
                ..idle()
            };
            let mut acted = false;
            for input in [
                moved(pos + from),
                press(pos + from, true),
                moved(pos + between),
                idle(),
                moved(pos + to),
                press(pos + to, false),
                idle(),
            ] {
                let response = run(&ctx, input, &mut add)?.response;
                acted |= response.clicked() || response.changed();
            }
            let case = format!("{name}: {which:?}, {by:?}, {from:?} {between:?} {to:?}");
            assert_eq!(acted, want, "{case}");
            let held = matches!(which, Check | Switch) && want;
            assert_eq!(on, held, "{case}, its value");
            let segment = if which == Segments && want { 0 } else { 1 };
            assert_eq!(chosen, segment, "{case}, its segment");
        }
    }
    Ok(())
}

/// A press whose control is not laid while it is held acts on it no more, as a row of a menu that
/// closed meanwhile. Were the press kept until the release, the button would be clicked as it
/// comes back.
#[test]
fn a_press_ends_with_the_control_it_was_on() -> TestResult {
    let ctx = installed(&patched_theme(Preset::Adwaita, GTK_KEYS));
    let mut clicked = false;
    let mut shown = |input: egui::RawInput, shows: bool| {
        let mut rect = None;
        let _ = pass(&ctx, input, |ui| {
            if shows {
                let response = ui.add(Button::new("OK"));
                clicked |= response.clicked();
                rect = Some(response.rect);
            }
        });
        rect
    };
    let rect = shown(idle(), true).ok_or("no button")?;
    let (at, out) = (rect.center(), rect.center() + egui::vec2(0.0, 200.0));
    let _ = shown(moved(at), true);
    let _ = shown(pointer(at, true), true);
    let _ = shown(moved(out), true);
    let _ = shown(idle(), false);
    let _ = shown(idle(), false);
    let _ = shown(moved(at), true);
    let _ = shown(idle(), true);
    let _ = shown(pointer(at, false), true);
    assert!(!clicked);
    Ok(())
}

/// The arrows of a group of radio buttons move the focus and choose under GTK's model, a disabled
/// one passed over (GN-89.26); under KDE's they choose nothing, as egui moves the focus alone.
#[test]
fn the_arrows_of_a_radio_group_choose() -> TestResult {
    use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
    let gnome = patched_theme(Preset::Adwaita, GTK_KEYS);
    let kde = NtTheme::preset(Preset::KdeBreeze);
    for (name, theme, want) in [
        ("GNOME", &gnome, [2, 3, 3, 2, 0]),
        ("KDE", &kde, [0, 0, 0, 0, 0]),
    ] {
        let ctx = installed(theme);
        let mut chosen = 0;
        let mut ids = Vec::new();
        let mut shown = |input: egui::RawInput| {
            let _ = pass(&ctx, input, |ui| {
                ids.clear();
                for (index, label) in ["Left", "Centre", "Right", "Full"].into_iter().enumerate() {
                    let radio = RadioButton::new(chosen == index, label)
                        .group(egui::Id::unique("justify"))
                        .enabled(index != 1);
                    let response = ui.add(radio);
                    if response.clicked() {
                        chosen = index;
                    }
                    ids.push(response.id);
                }
            });
            (chosen, ids.clone())
        };
        let (_, ids) = shown(idle());
        let first = ids.first().copied().ok_or("no radio button")?;
        ctx.memory_mut(|m| m.request_focus(first));
        for _ in 0..3 {
            let _ = shown(idle());
        }
        let arrows = [ArrowRight, ArrowDown, ArrowDown, ArrowLeft, ArrowUp];
        for (arrow, want) in arrows.into_iter().zip(want) {
            let _ = shown(key(arrow, true));
            let _ = shown(key(arrow, false));
            let _ = shown(idle());
            let (now, _) = shown(idle());
            assert_eq!(now, want, "{name}: {arrow:?}");
            if name == "GNOME" {
                let focused = ctx.memory(|m| m.focused());
                assert_eq!(
                    focused,
                    ids.get(now).copied(),
                    "{name}: {arrow:?}, the focus"
                );
            }
        }
    }
    Ok(())
}
