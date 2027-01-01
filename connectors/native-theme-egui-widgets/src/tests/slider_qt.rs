//! A slider under `slider.interaction` `QSlider` (datums-decision §15, kde-more.md K918 to K920)
//! and under none (egui's own).

use super::*;
use native_theme_egui::native_theme::Direction;

/// A slider of 0 to 100 at `value` on `ctx`, each pass adding it with `build` applied; the
/// response of the last pass.
struct Rig {
    ctx: egui::Context,
    value: f64,
    build: fn(Slider<'_>) -> Slider<'_>,
}

impl Rig {
    fn new(ctx: egui::Context, build: fn(Slider<'_>) -> Slider<'_>) -> Self {
        let mut rig = Self {
            ctx,
            value: 50.0,
            build,
        };
        rig.run(idle());
        rig
    }

    fn run(&mut self, input: egui::RawInput) -> egui::Response {
        let build = self.build;
        let value = &mut self.value;
        response(&self.ctx, input, |ui| {
            ui.add(build(Slider::new(value, 0.0..=100.0)))
        })
        .1
    }

    /// The slider given the focus, as an application gives it.
    fn focused(mut self) -> Self {
        let id = self.run(idle()).id;
        self.ctx.memory_mut(|m| m.request_focus(id));
        self.run(idle());
        self
    }

    /// What a pass with `input` paints.
    fn shapes(&mut self, input: egui::RawInput) -> Vec<egui::epaint::ClippedShape> {
        let build = self.build;
        let value = &mut self.value;
        response(&self.ctx, input, |ui| {
            ui.add(build(Slider::new(value, 0.0..=100.0)))
        })
        .0
        .shapes
    }

    fn key(&mut self, key: egui::Key) -> f64 {
        self.run(pressed(key));
        self.value
    }

    fn wheel(&mut self, delta: egui::Vec2, modifiers: egui::Modifiers) -> f64 {
        let rect = self.run(idle()).rect;
        self.run(egui::RawInput {
            events: vec![
                egui::Event::PointerMoved(rect.center()),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers,
                },
            ],
            focused: true,
            ..Default::default()
        });
        self.value
    }
}

fn breeze() -> egui::Context {
    installed(&NtTheme::preset(Preset::KdeBreeze))
}

fn plain(slider: Slider<'_>) -> Slider<'_> {
    slider
}

/// `preset` with no `slider.interaction` of its own.
fn unruled(preset: Preset) -> NtTheme {
    NtTheme::preset(preset).with_transform(|r| r.slider.interaction = None)
}

/// K918: with the focus, Right and Up one single step up, Left and Down one down, Page Up and
/// Page Down one page step, Home the least value and End the greatest; Qt's documented steps,
/// 1 and 10, where the application sets none, else its own; from right to left Left raises
/// the value.
#[test]
fn under_qslider_the_keys_move_by_the_single_and_page_steps() {
    use egui::Key;
    let mut rig = Rig::new(breeze(), plain).focused();
    assert_eq!(rig.key(Key::ArrowRight), 51.0);
    assert_eq!(rig.key(Key::ArrowUp), 52.0);
    assert_eq!(rig.key(Key::ArrowLeft), 51.0);
    assert_eq!(rig.key(Key::ArrowDown), 50.0);
    assert_eq!(rig.key(Key::PageUp), 60.0);
    assert_eq!(rig.key(Key::PageDown), 50.0);
    assert_eq!(rig.key(Key::Space), 50.0, "Space does nothing");
    assert_eq!(rig.key(Key::Home), 0.0);
    assert_eq!(rig.key(Key::ArrowDown), 0.0, "kept in the range");
    assert_eq!(rig.key(Key::End), 100.0);
    let mut own = Rig::new(breeze(), |s| s.single_step(5.0).page_step(25.0)).focused();
    assert_eq!(own.key(Key::ArrowRight), 55.0);
    assert_eq!(own.key(Key::PageDown), 30.0);
    let rtl = installed_atlas(&atlas_of(&NtTheme::preset(Preset::KdeBreeze), |c| {
        c.with_direction(Direction::Rtl)
    }));
    let mut mirrored = Rig::new(rtl, plain).focused();
    assert_eq!(mirrored.key(Key::ArrowLeft), 51.0);
    assert_eq!(mirrored.key(Key::ArrowRight), 50.0);
    assert_eq!(mirrored.key(Key::ArrowUp), 51.0);
}

/// K919: a notch over the slider, focused or not, three single steps, giving no focus; with
/// Ctrl one page step; half notches add up; a notch sideways lowers the value.
#[test]
fn under_qslider_a_wheel_notch_is_three_single_steps() {
    let none = egui::Modifiers::NONE;
    let mut rig = Rig::new(breeze(), plain);
    assert_eq!(rig.wheel(egui::vec2(0.0, 1.0), none), 53.0);
    let id = rig.run(idle()).id;
    assert!(
        !rig.ctx.memory(|m| m.has_focus(id)),
        "the wheel gives no focus"
    );
    assert_eq!(rig.wheel(egui::vec2(0.0, 0.5), none), 54.0);
    assert_eq!(rig.wheel(egui::vec2(0.0, 0.5), none), 56.0);
    assert_eq!(
        rig.wheel(egui::vec2(0.0, -1.0), egui::Modifiers::CTRL),
        46.0
    );
    assert_eq!(rig.wheel(egui::vec2(1.0, 0.0), none), 43.0);
}

/// K919: with Ctrl or Shift the parts of a notch add up in single steps, as without: half a
/// notch 5 of a page step's 10, an eighth 1, the eighths adding up; Shift as Ctrl.
#[test]
fn under_qslider_a_part_of_a_paged_notch_moves_its_single_steps() {
    let ctrl = egui::Modifiers::CTRL;
    let mut rig = Rig::new(breeze(), plain);
    assert_eq!(rig.wheel(egui::vec2(0.0, 0.5), ctrl), 55.0);
    assert_eq!(rig.wheel(egui::vec2(0.0, 0.125), ctrl), 56.0);
    assert_eq!(rig.wheel(egui::vec2(0.0, 0.125), ctrl), 57.0, "1.25 + 1.25");
    assert_eq!(
        rig.wheel(egui::vec2(0.0, 0.5), egui::Modifiers::SHIFT),
        62.0
    );
}

/// A wheel delta that is not finite is not taken: half a notch, a NaN one and half a notch move
/// three single steps, the first half's left-over part kept past the NaN one (egui's own input
/// panics on a NaN wheel delta before a widget sees it, so the steps are asked directly); and a
/// paged notch whose sum is no longer finite (a page step of 1e300 single steps of 1e-300)
/// starts the sum again and moves nothing, a notch after it three single steps.
#[test]
fn under_qslider_a_wheel_that_is_not_finite_moves_nothing() {
    let none = egui::Modifiers::NONE;
    let notches = [(0.5, false), (f64::NAN, false), (0.5, false)];
    let (value, sum) =
        crate::slider::wheel_notches((50.0, 0.0), &notches, (1.0, 10.0), &(0.0..=100.0));
    assert_eq!((value, sum), (53.0, 0.0));
    let mut huge = Rig::new(breeze(), |s| s.single_step(1e-300).page_step(1e300));
    assert_eq!(
        huge.wheel(egui::vec2(0.0, 1.0), egui::Modifiers::CTRL),
        50.0
    );
    let after = huge.wheel(egui::vec2(0.0, 1.0), none);
    assert!(
        (after - 50.0).abs() < 1e-9,
        "the sum started again: {after}"
    );
}

/// A wheel turned with the pointer off the slider, after a notch over it, scrolls the area round
/// it as egui's own wheel does, though the notch's scroll still lasts.
#[test]
fn under_qslider_a_wheel_off_the_slider_scrolls_again() {
    let ctx = breeze();
    let mut value = 50.0;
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
    let notch = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, -1.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    };
    let slider = frame(Vec::new(), 0.0).1;
    frame(
        vec![egui::Event::PointerMoved(slider.center()), notch.clone()],
        0.016,
    );
    let off = egui::pos2(slider.center().x, slider.bottom() + 20.0);
    frame(vec![egui::Event::PointerMoved(off), notch], 0.032);
    let mut most = 0.0_f32;
    for n in 3..60 {
        most = most.max(frame(Vec::new(), 0.016 * f64::from(n)).0);
    }
    assert!(most > 0.0, "the area scrolled {most}");
    assert_eq!(value, 47.0, "the notch over the slider moved it");
}

/// The notch that moves the slider scrolls nothing under it: egui spreads a notch's scroll over
/// the passes after its event (`egui/src/input_state/wheel_state.rs`), and an enclosing
/// `ScrollArea` stays where it was in each of them; under none (adwaita without its own) the area
/// scrolls.
#[test]
fn under_qslider_the_wheel_scrolls_no_area_around_the_slider() {
    for (preset, moved) in [(Preset::KdeBreeze, false), (Preset::Adwaita, true)] {
        let ctx = installed(&if moved {
            unruled(preset)
        } else {
            NtTheme::preset(preset)
        });
        let mut value = 50.0;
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
        frame(
            vec![
                egui::Event::PointerMoved(at),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: egui::vec2(0.0, -1.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            0.016,
        );
        let mut most = 0.0_f32;
        for n in 2..60 {
            most = most.max(frame(Vec::new(), 0.016 * f64::from(n)).0);
        }
        assert_eq!(most > 0.0, moved, "{preset:?}: the area scrolled {most}");
        if !moved {
            assert_eq!(value, 47.0, "the notch down took three single steps");
        }
    }
}

/// K920: a right press moves nothing; a left press on the rail below the value moves one page
/// step down; a knob dragged and released stays where it was let go, and the pointer moving on
/// after the release moves it no more.
#[test]
fn under_qslider_a_right_press_moves_nothing_and_a_release_ends_the_drag() {
    use egui::PointerButton as B;
    let press = |at: egui::Pos2, button: B, down: bool| egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button,
                pressed: down,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        focused: true,
        ..Default::default()
    };
    let moved = |at: egui::Pos2| egui::RawInput {
        events: vec![egui::Event::PointerMoved(at)],
        focused: true,
        ..Default::default()
    };
    let mut rig = Rig::new(breeze(), plain);
    let rect = rig.run(idle()).rect;
    let near_start = egui::pos2(rect.left() + 2.0, rect.center().y);
    rig.run(press(near_start, B::Secondary, true));
    rig.run(moved(near_start + egui::vec2(20.0, 0.0)));
    rig.run(press(near_start, B::Secondary, false));
    assert_eq!(rig.value, 50.0, "a right press moves nothing");
    rig.run(press(near_start, B::Primary, true));
    assert_eq!(rig.value, 40.0, "one page step down, towards the pointer");
    rig.run(press(near_start, B::Primary, false));
    let centre = Parts::of(&rig.run(idle()))
        .and_then(|parts| parts.get("thumb"))
        .expect("the slider's knob")
        .center();
    rig.run(press(centre, B::Primary, true));
    rig.run(moved(centre + egui::vec2(15.0, 0.0)));
    rig.run(press(centre + egui::vec2(15.0, 0.0), B::Primary, false));
    let let_go = rig.value;
    assert!(let_go > 40.0, "the drag moved the knob: {let_go}");
    rig.run(moved(centre + egui::vec2(40.0, 0.0)));
    rig.run(idle());
    assert_eq!(rig.value, let_go, "the release ended the drag");
}

/// K920, K921: under `QSlider` the knob looks pressed only while a press holds it; a left press
/// held on the rail draws the knob as it is drawn once released, one held on the knob as
/// pressed.
#[test]
fn under_qslider_a_held_rail_leaves_the_knob_unpressed() {
    use egui::PointerButton as B;
    let button = |at: egui::Pos2, down: bool| egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: B::Primary,
                pressed: down,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        focused: true,
        ..Default::default()
    };
    let mut rig = Rig::new(installed_still(&NtTheme::preset(Preset::KdeBreeze)), plain);
    let rect = rig.run(idle()).rect;
    let near_end = egui::pos2(rect.right() - 2.0, rect.center().y);
    rig.run(button(near_end, true));
    let held = rig.shapes(idle());
    rig.run(button(near_end, false));
    let released = rig.shapes(idle());
    assert!(held == released, "a held rail presses no knob");
    let centre = Parts::of(&rig.run(idle()))
        .and_then(|parts| parts.get("thumb"))
        .expect("the slider's knob")
        .center();
    rig.run(button(centre, true));
    let held = rig.shapes(idle());
    rig.run(button(centre, false));
    let released = rig.shapes(idle());
    assert!(held != released, "a held knob is drawn pressed");
}

/// K920, K1014, K1033: a left press held on the rail moves one page step at the press, the next
/// 500 ms after it and then one every 50 ms, one a pass, to the end of the range, not stopping
/// at the pointer, the pointer moved off the slider too; the release stops it.
#[test]
fn under_qslider_a_held_rail_repeats_its_page_step_to_the_end() {
    use egui::PointerButton as B;
    let at_time = |time: f64, events: Vec<egui::Event>| egui::RawInput {
        events,
        time: Some(time),
        focused: true,
        ..Default::default()
    };
    let button = |at: egui::Pos2, down: bool| {
        vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: B::Primary,
                pressed: down,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    };
    let mut rig = Rig::new(breeze(), plain);
    let rect = rig.run(at_time(1.0, vec![])).rect;
    // a quarter of the way: the pointer stands at 25, below the value 50
    let quarter = egui::pos2(rect.left() + 0.25 * rect.width(), rect.center().y);
    rig.run(at_time(2.0, button(quarter, true)));
    assert_eq!(rig.value, 40.0, "one page step at the press");
    rig.run(at_time(2.49, vec![]));
    assert_eq!(rig.value, 40.0, "nothing before 500 ms");
    rig.run(at_time(2.501, vec![]));
    assert_eq!(rig.value, 30.0, "the first repeat at 500 ms");
    rig.run(at_time(2.54, vec![]));
    assert_eq!(rig.value, 30.0, "nothing before 50 ms more");
    rig.run(at_time(2.552, vec![]));
    assert_eq!(rig.value, 20.0, "past the pointer");
    let away = egui::pos2(rect.right() + 40.0, rect.bottom() + 40.0);
    rig.run(at_time(2.603, vec![egui::Event::PointerMoved(away)]));
    assert_eq!(rig.value, 10.0, "the pointer off the slider");
    rig.run(at_time(3.0, vec![]));
    assert_eq!(rig.value, 0.0, "one a pass, however late");
    rig.run(at_time(3.1, vec![]));
    assert_eq!(rig.value, 0.0, "kept at the range's end");
    rig.run(at_time(3.2, button(away, false)));
    rig.run(at_time(3.2, button(quarter, true)));
    assert_eq!(rig.value, 10.0, "a press at 25 from 0 steps up");
    rig.run(at_time(3.3, button(quarter, false)));
    rig.run(at_time(4.0, vec![]));
    assert_eq!(rig.value, 10.0, "the release stopped the repeat");
}

/// A slider disabled under a held rail repeats no page step, and none once it is enabled again.
/// Were the press kept, the value would go on to the range's end.
#[test]
fn under_qslider_a_slider_disabled_meanwhile_lets_the_rail_go() {
    let at_time = |time: f64, input: egui::RawInput| egui::RawInput {
        time: Some(time),
        ..input
    };
    let mut rig = Rig::new(breeze(), plain);
    let rect = rig.run(at_time(1.0, idle())).rect;
    let quarter = egui::pos2(rect.left() + 0.25 * rect.width(), rect.center().y);
    rig.run(at_time(2.0, pointer(quarter, true)));
    assert_eq!(rig.value, 40.0, "one page step at the press");
    rig.build = |slider| slider.enabled(false);
    rig.run(at_time(2.6, idle()));
    rig.run(at_time(2.7, idle()));
    assert_eq!(rig.value, 40.0, "disabled");
    rig.build = plain;
    rig.run(at_time(3.4, idle()));
    rig.run(at_time(4.0, idle()));
    assert_eq!(rig.value, 40.0, "enabled again");
}

/// K920: a left press on the rail moves one page step towards the pointer and gives the focus;
/// a left press on the knob moves nothing and drags it from where it was taken; a middle press
/// puts the knob under the pointer.
#[test]
fn under_qslider_a_press_on_the_rail_moves_one_page_step() {
    use egui::PointerButton as B;
    let press = |at: egui::Pos2, button: B, down: bool| egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button,
                pressed: down,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        focused: true,
        ..Default::default()
    };
    let mut rig = Rig::new(breeze(), plain);
    let r = rig.run(idle());
    let (rect, id) = (r.rect, r.id);
    let near_end = egui::pos2(rect.right() - 2.0, rect.center().y);
    rig.run(press(near_end, B::Primary, true));
    assert_eq!(rig.value, 60.0, "one page step towards the pointer");
    assert!(
        rig.ctx.memory(|m| m.has_focus(id)),
        "the press gives the focus"
    );
    rig.run(idle());
    assert_eq!(rig.value, 60.0, "no repeat a pass later");
    rig.run(press(near_end, B::Primary, false));
    // the knob at 60: a press 2 points right of its centre moves nothing, and a drag 10 points
    // on moves its centre 10 points, not under the pointer
    let thumb = |r: &egui::Response| {
        Parts::of(r)
            .and_then(|parts| parts.get("thumb"))
            .expect("the slider's knob")
            .center()
    };
    let centre = thumb(&rig.run(idle()));
    let taken = centre + egui::vec2(2.0, 0.0);
    rig.run(press(taken, B::Primary, true));
    assert_eq!(rig.value, 60.0, "a press on the knob moves nothing");
    rig.run(egui::RawInput {
        events: vec![egui::Event::PointerMoved(taken + egui::vec2(10.0, 0.0))],
        focused: true,
        ..Default::default()
    });
    let moved = thumb(&rig.run(idle())).x - centre.x;
    assert!(
        (moved - 10.0).abs() < 0.01,
        "the knob kept where it was taken: {moved}"
    );
    rig.run(press(taken, B::Primary, false));
    let middle = egui::pos2(rect.left() + 0.25 * rect.width(), rect.center().y);
    rig.run(press(middle, B::Middle, true));
    assert!(
        rig.value < 50.0,
        "the middle press puts the knob under the pointer"
    );
}

/// K1015: under `QSlider` a left press anywhere in the square round the knob takes it, its
/// corners outside the drawn circle included, and drags it from there; a press a point outside
/// the square along the rail is a press on the rail, one page step.
#[test]
fn under_qslider_the_knob_s_corner_takes_the_knob() {
    use egui::PointerButton as B;
    let press = |at: egui::Pos2, down: bool| egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: B::Primary,
                pressed: down,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        focused: true,
        ..Default::default()
    };
    let thumb = |r: &egui::Response| {
        Parts::of(r)
            .and_then(|parts| parts.get("thumb"))
            .expect("the slider's knob")
    };
    let mut rig = Rig::new(breeze(), plain);
    let square = thumb(&rig.run(idle()));
    let corner = square.left_top() + egui::vec2(0.25, 0.25);
    assert!(
        corner.distance(square.center()) > 0.5 * square.width(),
        "the corner lies outside the drawn knob"
    );
    rig.run(press(corner, true));
    assert_eq!(
        rig.value, 50.0,
        "a press on the knob's corner moves nothing"
    );
    rig.run(egui::RawInput {
        events: vec![egui::Event::PointerMoved(corner + egui::vec2(10.0, 0.0))],
        focused: true,
        ..Default::default()
    });
    let moved = thumb(&rig.run(idle())).center().x - square.center().x;
    assert!(
        (moved - 10.0).abs() < 0.01,
        "the corner drags the knob: {moved}"
    );
    rig.run(press(corner + egui::vec2(10.0, 0.0), false));
    let square = thumb(&rig.run(idle()));
    let value = rig.value;
    rig.run(press(
        egui::pos2(square.left() - 1.0, square.center().y),
        true,
    ));
    assert_eq!(
        rig.value,
        value - 10.0,
        "a point outside the square is the rail"
    );
}

/// Under no `slider.interaction` (adwaita without its own) the slider is egui's own: Page Up, Home
/// and the wheel move nothing, an arrow one point along the rail.
#[test]
fn under_none_the_slider_keeps_egui_s_own_steps() {
    use egui::Key;
    let ctx = installed(&unruled(Preset::Adwaita));
    let mut rig = Rig::new(ctx, plain).focused();
    assert_eq!(rig.key(Key::PageUp), 50.0);
    assert_eq!(rig.key(Key::Home), 50.0);
    assert_eq!(rig.wheel(egui::vec2(0.0, 1.0), egui::Modifiers::NONE), 50.0);
    let moved = rig.key(Key::ArrowRight);
    // one point along a rail shorter than 100 points: more than one unit, not Qt's single step
    assert!(
        moved > 51.0 && moved < 60.0,
        "one point along the rail: {moved}"
    );
}
