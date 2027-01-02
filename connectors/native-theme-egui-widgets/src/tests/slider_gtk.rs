//! A slider under `slider.interaction` `GtkScale` (adwaita; gnome-rows.md GN-93.1 to GN-93.3).

use super::*;
use egui::{Key, Modifiers, PointerButton};
use native_theme_egui::native_theme::Direction;

/// A slider of 0 to 100 at 50, in adwaita's own steps of 1 and 10, each pass 50 ms after the last.
struct Rig {
    ctx: egui::Context,
    value: f64,
    time: f64,
    build: fn(Slider<'_>) -> Slider<'_>,
}

impl Rig {
    fn new(direction: Direction) -> Self {
        let atlas = atlas_of(&NtTheme::preset(Preset::Adwaita), |c| {
            c.with_direction(direction)
        });
        let mut rig = Self {
            ctx: installed_atlas(&atlas),
            value: 50.0,
            time: 0.0,
            build: |slider| slider,
        };
        rig.pass(Vec::new());
        rig
    }

    /// A pass with `events`, the modifiers held those of the last of them that has any.
    fn with(&mut self, mut events: Vec<egui::Event>, modifiers: Modifiers) -> egui::Response {
        self.time += 0.05;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let input = egui::RawInput {
            events,
            time: Some(self.time),
            focused: true,
            ..Default::default()
        };
        let build = self.build;
        let value = &mut self.value;
        response(&self.ctx, input, |ui| {
            ui.add(build(Slider::new(value, 0.0..=100.0)))
        })
        .1
    }

    fn pass(&mut self, events: Vec<egui::Event>) -> egui::Response {
        self.with(events, Modifiers::NONE)
    }

    fn focused(mut self) -> Self {
        let id = self.pass(Vec::new()).id;
        self.ctx.memory_mut(|m| m.request_focus(id));
        self.pass(Vec::new());
        self
    }

    /// The value `key` leaves of 50.
    fn key(&mut self, key: Key, modifiers: Modifiers) -> f64 {
        self.value = 50.0;
        self.again(key, modifiers)
    }

    /// The value `key` leaves of the value there is.
    fn again(&mut self, key: Key, modifiers: Modifiers) -> f64 {
        let event = egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        self.with(vec![event], modifiers);
        self.value
    }

    /// The value a turn of the wheel over it leaves of 50.
    fn wheel(&mut self, delta: egui::Vec2, modifiers: Modifiers) -> f64 {
        self.value = 50.0;
        let at = self.at(0.5);
        let events = vec![egui::Event::PointerMoved(at), notch(delta, modifiers)];
        self.with(events, modifiers);
        self.value
    }

    /// The place `share` along the slider's box, in the middle of its height.
    fn at(&mut self, share: f32) -> egui::Pos2 {
        let rect = self.pass(Vec::new()).rect;
        egui::pos2(egui::lerp(rect.x_range(), share), rect.center().y)
    }

    fn press(
        &mut self,
        pos: egui::Pos2,
        (button, pressed): (PointerButton, bool),
        modifiers: Modifiers,
    ) {
        self.pass(vec![egui::Event::PointerMoved(pos)]);
        let event = egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers,
        };
        self.with(vec![event], modifiers);
    }
}

fn notch(delta: egui::Vec2, modifiers: Modifiers) -> egui::Event {
    egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers,
    }
}

/// GN-93.1, every key from left to right, the step 1 and the page 10 that GTK itself sets; the
/// value stops at the range's ends. Without the code an arrow moves the knob by a point and the
/// others do nothing.
#[test]
fn every_key_of_a_gtk_scale() {
    let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
    let mut rig = Rig::new(Direction::Ltr).focused();
    for (key, modifiers, want) in [
        (Key::ArrowRight, none, 51.0),
        (Key::ArrowUp, none, 51.0),
        (Key::Plus, none, 51.0),
        (Key::ArrowLeft, none, 49.0),
        (Key::ArrowDown, none, 49.0),
        (Key::Minus, none, 49.0),
        (Key::PageUp, none, 60.0),
        (Key::PageDown, none, 40.0),
        (Key::Home, none, 0.0),
        (Key::End, none, 100.0),
        (Key::ArrowRight, ctrl, 60.0),
        (Key::ArrowUp, ctrl, 60.0),
        (Key::Plus, ctrl, 60.0),
        (Key::ArrowLeft, ctrl, 40.0),
        (Key::ArrowDown, ctrl, 40.0),
        (Key::Minus, ctrl, 40.0),
        // by the side, not by the value
        (Key::PageUp, ctrl, 40.0),
        (Key::PageDown, ctrl, 60.0),
        (Key::Home, ctrl, 50.0),
        (Key::End, ctrl, 50.0),
        (Key::Plus, shift, 51.0),
        (Key::ArrowRight, shift, 50.0),
        (Key::PageUp, shift, 50.0),
        (Key::Home, shift, 50.0),
    ] {
        assert_eq!(rig.key(key, modifiers), want, "{key:?} {modifiers:?}");
    }
    rig.key(Key::End, none);
    assert_eq!(rig.again(Key::PageUp, none), 100.0, "the end holds");

    let mut own = Rig::new(Direction::Ltr);
    own.build = |slider| slider.single_step(5.0).page_step(20.0);
    let mut own = own.focused();
    assert_eq!(own.key(Key::ArrowRight, none), 55.0);
    assert_eq!(own.key(Key::PageUp, none), 70.0);
}

/// GN-93.1 from right to left: Left raises and Right lowers, with Ctrl too, Page Up with Ctrl goes
/// to the left, and the rest is as from left to right.
#[test]
fn a_gtk_scales_keys_from_right_to_left() {
    let (none, ctrl) = (Modifiers::NONE, Modifiers::CTRL);
    let mut rig = Rig::new(Direction::Rtl).focused();
    for (key, modifiers, want) in [
        (Key::ArrowLeft, none, 51.0),
        (Key::ArrowRight, none, 49.0),
        (Key::ArrowLeft, ctrl, 60.0),
        (Key::ArrowRight, ctrl, 40.0),
        (Key::ArrowUp, none, 51.0),
        (Key::PageUp, none, 60.0),
        (Key::Home, none, 0.0),
        (Key::End, none, 100.0),
        (Key::PageUp, ctrl, 60.0),
        (Key::PageDown, ctrl, 40.0),
    ] {
        assert_eq!(rig.key(key, modifiers), want, "{key:?} {modifiers:?}");
    }
}

/// GN-93.1: a key that acts is used at the range's end too, the focus staying, and Ctrl with Home,
/// which does nothing, goes on to the window. Were the used key left, the window would act on it
/// beside the slider.
#[test]
fn a_gtk_scale_uses_the_keys_that_act() {
    let mut rig = Rig::new(Direction::Ltr).focused();
    rig.value = 100.0;
    let id = rig.pass(Vec::new()).id;
    let mut left = |key, modifiers| {
        let event = egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let input = egui::RawInput {
            events: vec![egui::Event::ModifiersChanged(modifiers), event],
            focused: true,
            ..Default::default()
        };
        let value = &mut rig.value;
        let mut left = false;
        let _ = pass(&rig.ctx, input, |ui| {
            ui.add(Slider::new(value, 0.0..=100.0));
            left = ui.input(|i| i.key_pressed(key));
        });
        left
    };
    assert!(!left(Key::ArrowRight, Modifiers::NONE));
    assert!(!left(Key::End, Modifiers::NONE));
    assert!(left(Key::Home, Modifiers::CTRL));
    assert!(rig.ctx.memory(|m| m.has_focus(id)));
    assert_eq!(rig.value, 100.0);
}

/// GN-93.2: a notch moves the value by the page, up raising it, in both directions of writing and
/// with Ctrl or Shift, three notches three pages, sideways nothing; the slider gets no focus.
#[test]
fn the_wheel_moves_a_gtk_scale_by_its_page() {
    let none = Modifiers::NONE;
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut rig = Rig::new(direction);
        assert_eq!(rig.wheel(egui::vec2(0.0, 1.0), none), 60.0);
        assert_eq!(rig.wheel(egui::vec2(0.0, -1.0), none), 40.0);
        assert_eq!(rig.wheel(egui::vec2(0.0, 1.0), Modifiers::CTRL), 60.0);
        assert_eq!(rig.wheel(egui::vec2(0.0, 1.0), Modifiers::SHIFT), 60.0);
        assert_eq!(rig.wheel(egui::vec2(0.0, 3.0), none), 80.0);
        assert_eq!(rig.wheel(egui::vec2(0.0, 9.0), none), 100.0);
        assert_eq!(rig.wheel(egui::vec2(1.0, 0.0), none), 50.0);
        assert_eq!(rig.ctx.memory(|m| m.focused()), None);
    }
}

/// GN-93.2: a view round the scale does not scroll by the wheel over it, at the range's end
/// either, in none of the passes egui spreads the notch's scroll over.
#[test]
fn the_wheel_over_a_gtk_scale_scrolls_no_view() {
    for start in [50.0, 0.0] {
        let ctx = installed(&NtTheme::preset(Preset::Adwaita));
        let mut value: f64 = start;
        let mut frame = |events: Vec<egui::Event>, time: f64| {
            let input = egui::RawInput {
                events,
                time: Some(time),
                focused: true,
                ..Default::default()
            };
            let mut seen = (0.0_f32, egui::Rect::NOTHING);
            let _ = pass(&ctx, input, |ui| {
                let out = egui::ScrollArea::vertical()
                    .max_height(60.0)
                    .show(ui, |ui| {
                        let r = ui.add(Slider::new(&mut value, 0.0..=100.0));
                        ui.add_space(400.0);
                        r
                    });
                seen = (out.state.clamped_offset().y, out.inner.rect);
            });
            seen
        };
        let at = frame(Vec::new(), 0.0).1.center();
        let down = notch(egui::vec2(0.0, -1.0), Modifiers::NONE);
        frame(vec![egui::Event::PointerMoved(at), down], 0.016);
        let mut most = 0.0_f32;
        for n in 2..60 {
            most = most.max(frame(Vec::new(), 0.016 * f64::from(n)).0);
        }
        assert_eq!(most, 0.0, "the view scrolled");
        assert_eq!(value, (start - 10.0).max(0.0));
    }
}

/// GN-93.3: a press beside the knob puts it under the pointer, not rounded to a step, and it goes
/// with the pointer; one on the knob moves nothing and keeps the pointer's place on it; the release
/// does nothing; beyond the groove's end the end's value.
#[test]
fn a_press_takes_a_gtk_scales_knob() {
    let left = PointerButton::Primary;
    for (direction, turned) in [(Direction::Ltr, false), (Direction::Rtl, true)] {
        let mut rig = Rig::new(direction);
        let place = rig.at(0.8);
        rig.press(place, (left, true), Modifiers::NONE);
        let jumped = rig.value;
        assert!(
            if turned { jumped < 35.0 } else { jumped > 65.0 },
            "{direction:?}: {jumped}"
        );
        assert!(jumped.fract() != 0.0, "not rounded: {jumped}");
        let place = rig.at(0.5);
        rig.pass(vec![egui::Event::PointerMoved(place)]);
        assert!((rig.value - 50.0).abs() < 1.0, "dragged: {}", rig.value);
        let held = rig.value;
        rig.press(place, (left, false), Modifiers::NONE);
        assert_eq!(rig.value, held, "released");

        // on the knob, 5 beside its middle
        rig.value = 50.0;
        let place = rig.at(0.5) + egui::vec2(5.0, 0.0);
        rig.press(place, (left, true), Modifiers::NONE);
        assert_eq!(rig.value, 50.0, "{direction:?}: a press on the knob");
        rig.pass(vec![egui::Event::PointerMoved(
            place + egui::vec2(20.0, 0.0),
        )]);
        let dragged = rig.value;
        rig.pass(vec![egui::Event::PointerMoved(place)]);
        assert!((rig.value - 50.0).abs() < 1e-3, "{}", rig.value);
        assert!(if turned {
            dragged < 45.0
        } else {
            dragged > 55.0
        });
        rig.press(place, (left, false), Modifiers::NONE);
        let end = rig.at(1.0) - egui::vec2(1.0, 0.0);
        rig.press(end, (left, true), Modifiers::NONE);
        assert_eq!(rig.value, if turned { 0.0 } else { 100.0 });
    }
}

/// GN-93.3: Shift with the primary button goes a page towards the pointer, the next after 0.75 s
/// and then one each 0.25 s; the middle button one page; the secondary one lets the value creep, 6
/// in 2 s. On the knob none of them moves it.
#[test]
fn the_other_presses_of_a_gtk_scale() {
    let shift = Modifiers::SHIFT;
    let mut rig = Rig::new(Direction::Ltr);
    let place = rig.at(0.95);
    rig.press(place, (PointerButton::Primary, true), shift);
    assert_eq!(rig.value, 60.0);
    // passes 50 ms apart: 0.7 s, then 0.8 s, then 1.05 s after the press
    for (passes, want) in [(14, 60.0), (2, 70.0), (5, 80.0)] {
        for _ in 0..passes {
            rig.with(Vec::new(), shift);
        }
        assert_eq!(rig.value, want, "{passes} passes on");
    }
    rig.press(place, (PointerButton::Primary, false), shift);

    for (share, want) in [(0.95, 60.0), (0.05, 40.0)] {
        rig.value = 50.0;
        let place = rig.at(share);
        rig.press(place, (PointerButton::Middle, true), Modifiers::NONE);
        rig.pass(Vec::new());
        assert_eq!(rig.value, want);
        rig.press(place, (PointerButton::Middle, false), Modifiers::NONE);
    }

    rig.value = 50.0;
    let place = rig.at(0.95);
    rig.press(place, (PointerButton::Secondary, true), Modifiers::NONE);
    for _ in 0..40 {
        rig.pass(Vec::new());
    }
    assert!((rig.value - 56.0).abs() < 0.2, "crept to {}", rig.value);
    rig.press(place, (PointerButton::Secondary, false), Modifiers::NONE);

    for button in [PointerButton::Middle, PointerButton::Secondary] {
        rig.value = 50.0;
        let knob = rig.at(0.5) + egui::vec2(3.0, 0.0);
        rig.press(knob, (button, true), Modifiers::NONE);
        rig.pass(Vec::new());
        assert_eq!(rig.value, 50.0, "{button:?} on the knob");
        rig.press(knob, (button, false), Modifiers::NONE);
    }
}

/// A scale disabled while a press pages it, or lets it creep, keeps its value, and enabled again
/// under the held button too. Were the press kept, the value would go on until the release.
#[test]
fn a_gtk_scale_disabled_meanwhile_lets_the_press_go() {
    for (button, modifiers) in [
        (PointerButton::Primary, Modifiers::SHIFT),
        (PointerButton::Secondary, Modifiers::NONE),
    ] {
        let mut rig = Rig::new(Direction::Ltr);
        let place = rig.at(0.95);
        rig.press(place, (button, true), modifiers);
        for _ in 0..16 {
            rig.with(Vec::new(), modifiers);
        }
        let held = rig.value;
        assert!(held > 50.0, "{button:?}: {held}");
        for enabled in [false, true] {
            rig.build = if enabled {
                |slider| slider
            } else {
                |slider| slider.enabled(false)
            };
            for _ in 0..20 {
                rig.with(Vec::new(), modifiers);
            }
            assert_eq!(rig.value, held, "{button:?}, enabled {enabled}");
        }
    }
}

/// GN-93.3: every press gives the scale the focus, as by a key only where a key was the last thing
/// pressed before it, which its ring goes by; a second press with no key between ends the ring the
/// first one left.
#[test]
fn a_press_gives_a_gtk_scale_the_focus() {
    for button in [
        PointerButton::Primary,
        PointerButton::Middle,
        PointerButton::Secondary,
    ] {
        for after_a_key in [false, true] {
            let mut rig = Rig::new(Direction::Ltr);
            let id = rig.pass(Vec::new()).id;
            let place = rig.at(0.8);
            if after_a_key {
                rig.again(Key::A, Modifiers::NONE);
            }
            rig.press(place, (button, true), Modifiers::NONE);
            rig.pass(Vec::new());
            assert!(rig.ctx.memory(|m| m.has_focus(id)), "{button:?}");
            assert_eq!(
                native_theme_egui::focus_by_key(&rig.ctx, id),
                after_a_key,
                "{button:?}"
            );
            rig.press(place, (button, false), Modifiers::NONE);
            rig.press(place, (button, true), Modifiers::NONE);
            rig.pass(Vec::new());
            assert!(rig.ctx.memory(|m| m.has_focus(id)), "{button:?} again");
            let by_key = native_theme_egui::focus_by_key(&rig.ctx, id);
            assert!(!by_key, "{button:?} again");
        }
    }
}
