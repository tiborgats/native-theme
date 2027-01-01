//! A slider under `slider.interaction` `WinUiSlider` (windows.md E145) and `NsSlider` (macos-rows.md
//! F2I-9.1, MAC-48.2).

use super::*;
use native_theme_egui::native_theme::Direction;

/// A slider of 0 to 200 at 100.
struct Rig {
    ctx: egui::Context,
    value: f64,
    build: fn(Slider<'_>) -> Slider<'_>,
}

impl Rig {
    fn new(preset: Preset, rule: &str, direction: Direction) -> Self {
        let patch = format!(
            "[widgets.button]\ntakes_tab = true\n[widgets.slider]\ninteraction = \"{rule}\"\n"
        );
        let atlas = atlas_of(&patched_theme(preset, &patch), |c| {
            c.with_direction(direction)
        });
        Self {
            ctx: installed_atlas(&atlas),
            value: 100.0,
            build: |slider| slider,
        }
    }

    fn run(&mut self, input: egui::RawInput) -> egui::Response {
        let build = self.build;
        let value = &mut self.value;
        response(&self.ctx, input, |ui| {
            ui.add(build(Slider::new(value, 0.0..=200.0)))
        })
        .1
    }

    fn focused(mut self) -> Self {
        let id = self.run(idle()).id;
        self.ctx.memory_mut(|m| m.request_focus(id));
        self.run(idle());
        self
    }

    fn key(&mut self, key: egui::Key) -> f64 {
        self.run(pressed(key));
        self.value
    }
}

/// Left and Down one step down, Right and Up one up, Left and Right turned from right to left,
/// Home the least and End the greatest, the page keys nothing; a step WinUI's 1 or the
/// application's. Were the keys egui's, Right would move the knob by a point and Home by nothing.
#[test]
fn win_uis_keys_move_by_its_small_change() {
    use egui::Key;
    let (ltr, rtl) = (Direction::Ltr, Direction::Rtl);
    let mut rig = Rig::new(Preset::Windows11, "win_ui_slider", ltr).focused();
    for (key, want) in [
        (Key::ArrowRight, 101.0),
        (Key::ArrowUp, 102.0),
        (Key::ArrowLeft, 101.0),
        (Key::ArrowDown, 100.0),
        (Key::PageUp, 100.0),
        (Key::PageDown, 100.0),
        (Key::Home, 0.0),
        (Key::End, 200.0),
    ] {
        assert_eq!(rig.key(key), want, "{key:?}");
    }
    let mut mirrored = Rig::new(Preset::Windows11, "win_ui_slider", rtl).focused();
    assert_eq!(mirrored.key(Key::ArrowLeft), 101.0);
    assert_eq!(mirrored.key(Key::ArrowRight), 100.0);
    assert_eq!(mirrored.key(Key::ArrowUp), 101.0);
    let mut own = Rig::new(Preset::Windows11, "win_ui_slider", ltr);
    own.build = |slider| slider.single_step(5.0);
    assert_eq!(own.focused().key(Key::ArrowRight), 105.0);
}

/// A left press on WinUI's slider gives it the focus, with no ring, and moves the knob to the
/// pointer, which drags it on; a right press and the wheel do nothing. Were the press egui's, the
/// slider would have no focus, and a right press would move it.
#[test]
fn win_uis_press_takes_the_knob_and_the_focus() {
    let mut rig = Rig::new(Preset::Windows11, "win_ui_slider", Direction::Ltr);
    let laid = rig.run(idle());
    let at = |share: f32| {
        let along = egui::lerp(laid.rect.x_range(), share);
        egui::pos2(along, laid.rect.center().y)
    };
    let press = |pos, button, pressed| egui::RawInput {
        events: vec![egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }],
        ..idle()
    };
    let right = egui::PointerButton::Secondary;
    rig.run(moved(at(0.75)));
    for down in [true, false] {
        rig.run(press(at(0.75), right, down));
        assert_eq!(rig.value, 100.0, "the right button, down {down}");
    }
    rig.run(egui::RawInput {
        events: vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, 1.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        }],
        ..idle()
    });
    assert_eq!(rig.value, 100.0, "the wheel");
    assert_eq!(rig.ctx.memory(|m| m.focused()), None);
    rig.run(press(at(0.75), egui::PointerButton::Primary, true));
    assert!(rig.value > 140.0, "{}", rig.value);
    assert!(rig.ctx.memory(|m| m.has_focus(laid.id)));
    assert!(!native_theme_egui::focus_by_key(&rig.ctx, laid.id));
    rig.run(moved(at(0.25)));
    assert!(rig.value < 60.0, "{}", rig.value);
    rig.run(press(at(0.25), egui::PointerButton::Primary, false));
    assert!(!native_theme_egui::focus_by_key(&rig.ctx, laid.id));
}

/// A press and its release that come in one pass do what they do in two. Were the button read as
/// held alone, the click would give no focus and leave the knob where it was.
#[test]
fn a_press_and_its_release_in_one_pass_take_win_uis_knob() {
    let mut rig = Rig::new(Preset::Windows11, "win_ui_slider", Direction::Ltr);
    let laid = rig.run(idle());
    let at = egui::pos2(egui::lerp(laid.rect.x_range(), 0.75), laid.rect.center().y);
    rig.run(moved(at));
    let mut click = pointer(at, true);
    click.events.extend(pointer(at, false).events);
    rig.run(click);
    assert!(rig.value > 140.0, "{}", rig.value);
    assert!(rig.ctx.memory(|m| m.has_focus(laid.id)));
    assert!(!native_theme_egui::focus_by_key(&rig.ctx, laid.id));
}

/// The ring a press on WinUI's slider does not show shows from the key that then moves the knob;
/// one that moves nothing shows none. Without the code the ring stays away as long as the slider
/// keeps the focus.
#[test]
fn a_key_after_the_press_shows_win_uis_ring() {
    let mut rig = Rig::new(Preset::Windows11, "win_ui_slider", Direction::Ltr);
    let laid = rig.run(idle());
    let by_key = |rig: &Rig| native_theme_egui::focus_by_key(&rig.ctx, laid.id);
    rig.run(moved(laid.rect.center()));
    rig.run(pointer(laid.rect.center(), true));
    rig.run(pointer(laid.rect.center(), false));
    assert!(rig.ctx.memory(|m| m.has_focus(laid.id)));
    assert!(!by_key(&rig), "after the press");
    rig.key(egui::Key::PageUp);
    assert!(!by_key(&rig), "after a key WinUI's slider has no use for");
    rig.key(egui::Key::ArrowRight);
    assert!(by_key(&rig), "after Right");
}

/// Right moves an `NSSlider` up by 5 % of its range, with Option too, Page Up goes to the greatest
/// value and Page Down to the least, and a press gives no focus; what was not measured is egui's:
/// Left, Right with Shift, and either from right to left move the knob by one point, and there Page
/// Up does nothing. Were the keys egui's, Right would move it by a point too and the page keys do
/// nothing.
#[test]
fn app_kits_keys_move_by_a_twentieth() {
    use egui::Key;
    let mut rig = Rig::new(Preset::MacosTahoe, "ns_slider", Direction::Ltr).focused();
    for (key, want) in [
        (Key::ArrowRight, 110.0),
        (Key::PageUp, 200.0),
        (Key::ArrowRight, 200.0),
        (Key::PageDown, 0.0),
    ] {
        assert!((rig.key(key) - want).abs() < 1e-9, "{key:?}: {}", rig.value);
    }
    let mut option = pressed(Key::ArrowRight);
    for event in &mut option.events {
        if let egui::Event::Key { modifiers, .. } = event {
            *modifiers = egui::Modifiers::ALT;
        }
    }
    rig.run(option);
    assert!((rig.value - 10.0).abs() < 1e-9, "Option: {}", rig.value);
    let left = rig.key(Key::ArrowLeft);
    assert!(left < 10.0 && left > 5.0, "Left: {left}");
    rig.value = 100.0;
    let mut shifted = pressed(Key::ArrowRight);
    for event in &mut shifted.events {
        if let egui::Event::Key { modifiers, .. } = event {
            *modifiers = egui::Modifiers::SHIFT;
        }
    }
    rig.run(shifted);
    let by = rig.value - 100.0;
    assert!(by > 0.0 && by < 5.0, "Shift and Right: {by}");
    let mut mirrored = Rig::new(Preset::MacosTahoe, "ns_slider", Direction::Rtl).focused();
    for (key, up) in [(Key::ArrowLeft, true), (Key::ArrowRight, false)] {
        mirrored.value = 100.0;
        let by = mirrored.key(key) - 100.0;
        let by = if up { by } else { -by };
        assert!(by > 0.0 && by < 5.0, "from right to left {key:?}: {by}");
    }
    mirrored.value = 100.0;
    assert_eq!(mirrored.key(Key::PageUp), 100.0, "from right to left");
    let mut pressed = Rig::new(Preset::MacosTahoe, "ns_slider", Direction::Ltr);
    let laid = pressed.run(idle());
    pressed.run(moved(laid.rect.center()));
    pressed.run(pointer(laid.rect.center(), true));
    assert_eq!(pressed.ctx.memory(|m| m.focused()), None);
}

/// An `NSSlider` standing upright, of which no key was measured, has egui's: Up moves its knob by
/// one point, and Right and the page keys do nothing. Were the measured keys its too, Right would
/// move it by 5 % of its range and the page keys to its ends.
#[test]
fn an_upright_app_kit_slider_has_eguis_keys() {
    use egui::Key;
    let mut rig = Rig::new(Preset::MacosTahoe, "ns_slider", Direction::Ltr);
    rig.build = |slider| slider.vertical();
    let mut rig = rig.focused();
    for key in [Key::PageUp, Key::PageDown, Key::ArrowRight] {
        assert_eq!(rig.key(key), 100.0, "{key:?}");
    }
    let mut rig = rig.focused();
    let by = rig.key(Key::ArrowUp) - 100.0;
    assert!(by > 0.0 && by < 5.0, "Up: {by}");
}
