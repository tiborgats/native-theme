//! The number field (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K46, K161, K203).

use super::*;

use native_theme_egui::native_theme::{Direction, WidgetState};

use crate::reads;

mod row;

/// A spin box of 0 to 100 driven pass by pass.
struct Number {
    ctx: egui::Context,
    value: f64,
    out: egui::FullOutput,
    id: egui::Id,
    field: egui::Rect,
    changed: bool,
}

impl Number {
    fn of(ctx: egui::Context, value: f64) -> Self {
        let mut number = Self {
            ctx,
            value,
            out: egui::FullOutput::default(),
            id: egui::Id::NULL,
            field: egui::Rect::NOTHING,
            changed: false,
        };
        number.frame(idle());
        number.frame(idle());
        number
    }

    fn frame(&mut self, input: egui::RawInput) {
        let Self { ctx, value, .. } = self;
        let (out, response) = response(ctx, input, |ui| {
            ui.add(SpinBox::new(value, 0.0..=100.0).width(84.0))
        });
        self.out = out;
        self.id = response.id;
        self.field = response.rect;
        self.changed = response.changed();
    }

    /// A pass in which the application does not show it.
    fn hidden(&mut self, input: egui::RawInput) {
        self.out = pass(&self.ctx, input, |_| ());
    }

    fn arrow(&self, name: &str) -> Result<egui::Rect, String> {
        let response = self.ctx.read_response(self.id.with(name));
        response.map(|r| r.rect).ok_or(format!("no arrow {name}"))
    }

    /// The colour of the arrow drawn in `rect`: its mesh's one opaque colour.
    fn ink(&self, rect: egui::Rect) -> Result<egui::Color32, String> {
        self.mesh(rect)?
            .vertices
            .iter()
            .map(|v| v.color)
            .max_by_key(|c| c.a())
            .ok_or("an empty arrow".to_owned())
    }

    fn mesh(&self, rect: egui::Rect) -> Result<std::sync::Arc<egui::Mesh>, String> {
        flat(&self.out.shapes)
            .into_iter()
            .find_map(|shape| match shape {
                egui::Shape::Mesh(mesh) if rect.contains(mesh.calc_bounds().center()) => Some(mesh),
                _ => None,
            })
            .ok_or(format!("no arrow in {rect:?}"))
    }

    fn focus(&mut self) {
        self.ctx.memory_mut(|m| m.request_focus(self.id));
        self.frame(idle());
    }

    fn type_over(&mut self, text: &str) {
        crate::field::select_all(&self.ctx, self.id, "1000000");
        self.frame(egui::RawInput {
            events: vec![egui::Event::Text(text.to_owned())],
            ..idle()
        });
    }

    fn text(&self) -> Vec<String> {
        flat(&self.out.shapes)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }
}

fn moved(at: egui::Pos2) -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::PointerMoved(at)],
        ..idle()
    }
}

#[test]
fn the_arrows_stand_in_the_column_the_one_up_above_the_one_down() -> TestResult {
    let number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 5.0);
    let field = number.field;
    assert_eq!((field.width(), field.height()), (84.0, 32.0));
    let (up, down) = (number.arrow("up")?, number.arrow("down")?);
    assert_eq!(
        (up.size(), down.size()),
        (egui::vec2(20.0, 10.0), up.size())
    );
    assert_eq!(field.right() - up.right(), 2.0);
    assert_eq!((up.bottom(), up.left()), (down.top(), down.left()));
    assert_eq!(up.top() - field.top(), 6.0);
    // mirror images about the boundary, 10 wide
    let (up, down) = (
        number.mesh(up)?.calc_bounds(),
        number.mesh(down)?.calc_bounds(),
    );
    let middle = field.center().y;
    assert!((middle - up.center().y - (down.center().y - middle)).abs() < 0.05);
    assert!((up.width() - down.width()).abs() < 0.05 && up.width() >= 10.0);
    Ok(())
}

#[test]
fn from_right_to_left_the_column_is_at_the_left() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let atlas = atlas_of(&theme, |c| c.with_direction(Direction::Rtl));
    let number = Number::of(installed_atlas(&atlas), 5.0);
    assert_eq!(number.arrow("up")?.left() - number.field.left(), 2.0);
    Ok(())
}

#[test]
fn each_arrow_is_in_its_own_state() -> TestResult {
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        let theme = NtTheme::preset(Preset::KdeBreeze);
        let r = match scheme {
            egui::Theme::Light => light(&theme),
            egui::Theme::Dark => theme.resolve(&ThemeContext::dark()),
        };
        let stated = |q| reads::icon(&r.input.step_arrow(q)).ok_or("no colour");
        let (rest, hover) = (stated(WidgetState::NONE)?, stated(WidgetState::HOVER)?);
        let off = stated(WidgetState::DISABLED)?;
        assert!(rest != hover && rest != off);
        let ctx = installed_still(&theme);
        ctx.set_theme(scheme);
        let mut number = Number::of(ctx, 100.0);
        let (up, down) = (number.arrow("up")?, number.arrow("down")?);
        assert_eq!((number.ink(up)?, number.ink(down)?), (off, rest));
        for _ in 0..2 {
            number.frame(moved(up.center()));
        }
        assert_eq!(number.ink(up)?, off, "at the bound, under the pointer");
        for _ in 0..2 {
            number.frame(moved(down.center()));
        }
        assert_eq!((number.ink(up)?, number.ink(down)?), (off, hover));
        // the pointer on the field and not on an arrow
        for _ in 0..2 {
            number.frame(moved(egui::pos2(up.left() - 10.0, up.center().y)));
        }
        assert_eq!(number.ink(down)?, rest);
    }
    Ok(())
}

/// The pointer on an arrow is on the field too, which keeps its hover line (kde-more.md K194).
/// Were the arrow to sense drags, egui would take the field for not hovered under it.
#[test]
fn the_field_stays_hovered_under_an_arrow() -> TestResult {
    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 5.0);
    let down = number.arrow("down")?;
    number.frame(moved(down.center()));
    number.frame(idle());
    let field = number.ctx.read_response(number.id).ok_or("no field")?;
    assert!(field.hovered());
    Ok(())
}

#[test]
fn an_arrow_steps_at_the_press_and_stops_at_the_bound() -> TestResult {
    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 99.0);
    let (up, down) = (number.arrow("up")?.center(), number.arrow("down")?.center());
    number.frame(moved(up));
    number.frame(pointer(up, true));
    assert_eq!((number.value, number.changed), (100.0, true));
    number.frame(idle());
    assert_eq!((number.value, number.changed), (100.0, false), "held");
    number.frame(pointer(up, false));
    number.frame(pointer(up, true));
    number.frame(pointer(up, false));
    assert_eq!(number.value, 100.0, "at the bound");
    assert_eq!(number.text(), ["100"]);
    assert!(number.ctx.memory(|m| m.has_focus(number.id)));
    number.frame(moved(down));
    number.frame(pointer(down, true));
    assert_eq!(number.value, 99.0);
    Ok(())
}

/// The passes at `ms` milliseconds after 10 s, in which `events` come.
fn after(ms: f64, events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        events,
        ..at(10.0 + ms / 1000.0)
    }
}

/// The primary button at `pos`, going down or up.
fn button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// A spin box at 50 under `theme`, the pointer over its arrow `name`.
fn over(theme: &NtTheme, name: &str) -> Result<(Number, egui::Pos2), String> {
    let mut number = Number::of(installed_still(theme), 50.0);
    let at = number.arrow(name)?.center();
    number.frame(after(-100.0, vec![egui::Event::PointerMoved(at)]));
    number.frame(after(-50.0, vec![]));
    Ok((number, at))
}

/// What the cursor of the field has selected.
fn selected(number: &Number) -> Option<std::ops::Range<usize>> {
    let state = egui::text_edit::TextEditState::load(&number.ctx, number.id)?;
    let range = state.cursor.char_range()?;
    Some(range.as_sorted_char_range()).map(|r| r.start.0..r.end.0)
}

/// K243: an arrow held steps at the press, `timings.spin_repeat_delay_ms` later, and then each
/// `spin_repeat_interval_ms`, at which a pass is asked for; it stops at the release.
#[test]
fn a_held_arrow_repeats() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let timings = light(&theme).timings;
    assert_eq!(timings.spin_repeat_delay_ms, Some(500));
    assert_eq!(timings.spin_repeat_interval_ms, Some(150));
    for (name, by) in [("up", 1.0), ("down", -1.0)] {
        let (mut number, at) = over(&theme, name)?;
        number.frame(after(0.0, vec![button(at, true)]));
        assert_eq!(number.value, 50.0 + by, "at the press");
        for (ms, steps) in [
            (499.0, 1.0),
            (501.0, 2.0),
            (649.0, 2.0),
            (651.0, 3.0),
            (801.0, 4.0),
            (951.0, 5.0),
        ] {
            number.frame(after(ms, vec![]));
            assert_eq!(number.value, 50.0 + by * steps, "{name} at {ms}");
        }
        // the passes a change asks for at once
        number.frame(after(980.0, vec![]));
        number.frame(after(990.0, vec![]));
        number.frame(after(1000.0, vec![]));
        let wait = number.out.viewport_output.values().map(|v| v.repaint_delay);
        let wait = wait.min().ok_or("no viewport")?.as_secs_f64();
        // egui asks a predicted frame earlier
        assert!(wait > 0.08 && wait < 0.101, "the next step in {wait}");
        number.frame(after(1050.0, vec![button(at, false)]));
        number.frame(after(2000.0, vec![]));
        assert_eq!(number.value, 50.0 + by * 5.0, "released");
    }
    Ok(())
}

/// A pass that comes late steps once, not for all it missed.
#[test]
fn a_late_pass_steps_once() -> TestResult {
    let (mut number, at) = over(&NtTheme::preset(Preset::KdeBreeze), "up")?;
    number.frame(after(0.0, vec![button(at, true)]));
    number.frame(after(5000.0, vec![]));
    assert_eq!(number.value, 52.0);
    number.frame(after(5149.0, vec![]));
    assert_eq!(number.value, 52.0);
    number.frame(after(5151.0, vec![]));
    assert_eq!(number.value, 53.0);
    Ok(())
}

/// Off the arrow the repeat stops for good; over to the other arrow the steps go its way, after
/// the whole delay again; at the range's end there is none.
#[test]
fn a_held_arrow_follows_the_pointer() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let go = egui::Event::PointerMoved;
    let (mut number, up) = over(&theme, "up")?;
    let down = number.arrow("down")?.center();
    number.frame(after(0.0, vec![button(up, true)]));
    number.frame(after(501.0, vec![]));
    assert_eq!(number.value, 52.0);
    number.frame(after(510.0, vec![go(down)]));
    assert_eq!(number.value, 51.0, "over to the other arrow");
    number.frame(after(1009.0, vec![]));
    assert_eq!(number.value, 51.0);
    number.frame(after(1011.0, vec![]));
    number.frame(after(1162.0, vec![]));
    assert_eq!(number.value, 49.0);
    let beside = egui::pos2(number.field.left() + 10.0, down.y);
    number.frame(after(1170.0, vec![go(beside)]));
    number.frame(after(1180.0, vec![go(down)]));
    for ms in [1400.0, 1900.0, 2500.0] {
        number.frame(after(ms, vec![]));
        assert_eq!(number.value, 49.0, "it left the arrow");
    }
    let mut number = Number::of(installed_still(&theme), 99.0);
    number.frame(after(-50.0, vec![go(up)]));
    number.frame(after(0.0, vec![button(up, true)]));
    for ms in [501.0, 652.0, 803.0] {
        number.frame(after(ms, vec![]));
        assert_eq!(number.value, 100.0);
    }
    Ok(())
}

/// With Ctrl a press and each repeat are ten steps; without the times a held arrow steps once.
#[test]
fn a_held_arrow_with_ctrl_and_one_without_times() -> TestResult {
    let (mut number, at) = over(&NtTheme::preset(Preset::KdeBreeze), "up")?;
    let ctrl = egui::Event::ModifiersChanged(egui::Modifiers::CTRL);
    number.frame(after(0.0, vec![ctrl, button(at, true)]));
    assert_eq!(number.value, 60.0);
    number.frame(after(501.0, vec![]));
    assert_eq!(number.value, 70.0);

    let theme = NtTheme::preset(Preset::Ios13);
    assert_eq!(
        light(&theme).timings.spin_repeat_delay_ms,
        None,
        "the premise"
    );
    let (mut number, at) = over(&theme, "up")?;
    number.frame(after(0.0, vec![button(at, true)]));
    for ms in [501.0, 2000.0, 9000.0] {
        number.frame(after(ms, vec![]));
        assert_eq!(number.value, 51.0);
    }
    Ok(())
}

/// A step, by an arrow, a key or the wheel, selects the whole number; a press on the arrow at the
/// range's end gives the focus and selects nothing.
#[test]
fn a_step_selects_the_number() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let (mut number, at) = over(&theme, "up")?;
    number.frame(after(0.0, vec![button(at, true)]));
    number.frame(after(10.0, vec![button(at, false)]));
    number.frame(after(20.0, vec![]));
    assert_eq!(selected(&number), Some(0..2), "an arrow");
    crate::field::cursor_at_end(&number.ctx, number.id, "51");
    number.frame(after(30.0, pressed(egui::Key::ArrowDown).events));
    assert_eq!(
        (number.value, selected(&number)),
        (50.0, Some(0..2)),
        "Down"
    );
    crate::field::cursor_at_end(&number.ctx, number.id, "50");
    number.frame(after(40.0, vec![wheel(1.0)]));
    number.frame(after(50.0, vec![]));
    assert_eq!(
        (number.value, selected(&number)),
        (51.0, Some(0..2)),
        "the wheel"
    );

    let mut number = Number::of(installed_still(&theme), 100.0);
    number.frame(after(-50.0, vec![egui::Event::PointerMoved(at)]));
    number.frame(after(0.0, vec![button(at, true)]));
    number.frame(after(10.0, vec![button(at, false)]));
    assert!(number.ctx.memory(|m| m.has_focus(number.id)));
    let nothing = selected(&number).is_none_or(|range| range.is_empty());
    assert!(nothing, "{:?}", selected(&number));
    Ok(())
}

/// A press and its release in one pass are a step, as in two, and leave the number selected in
/// the focused field; at the range's end they are the focus alone.
#[test]
fn a_press_and_its_release_in_one_pass_step_once() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for (name, to) in [("up", 51.0), ("down", 49.0)] {
        let (mut number, at) = over(&theme, name)?;
        number.frame(after(0.0, vec![button(at, true), button(at, false)]));
        assert_eq!((number.value, number.changed), (to, true), "{name}");
        for ms in [10.0, 600.0, 1200.0] {
            number.frame(after(ms, vec![]));
            assert_eq!(number.value, to, "{name} at {ms}");
        }
        assert!(number.ctx.memory(|m| m.has_focus(number.id)), "{name}");
        assert_eq!(selected(&number), Some(0..2), "{name}");
        // a press that follows is one more, let go in the same pass or in the next
        number.frame(after(1300.0, vec![button(at, true), button(at, false)]));
        let one = to - 50.0;
        assert_eq!(number.value, to + one, "{name}");
        number.frame(after(1400.0, vec![button(at, true)]));
        number.frame(after(1410.0, vec![button(at, false)]));
        assert_eq!(number.value, to + one + one, "{name}");
    }
    let (mut number, at) = over(&theme, "up")?;
    let ctrl = egui::Event::ModifiersChanged(egui::Modifiers::CTRL);
    number.frame(after(0.0, vec![ctrl, button(at, true), button(at, false)]));
    assert_eq!(number.value, 60.0, "with Ctrl");

    let mut number = Number::of(installed_still(&theme), 100.0);
    number.frame(after(-50.0, vec![egui::Event::PointerMoved(at)]));
    number.frame(after(0.0, vec![button(at, true), button(at, false)]));
    number.frame(after(10.0, vec![]));
    assert_eq!(number.value, 100.0);
    assert!(number.ctx.memory(|m| m.has_focus(number.id)));
    Ok(())
}

/// What an arrow held and the wheel left behind ends with the field: shown again after a pass
/// without it, it takes no step, no focus and no turn of the wheel.
#[test]
fn a_field_shown_again_begins_anew() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for let_go in [true, false] {
        let (mut number, at) = over(&theme, "up")?;
        number.frame(after(0.0, vec![button(at, true)]));
        assert_eq!(number.value, 51.0);
        number.hidden(after(10.0, vec![]));
        let release = if let_go {
            vec![button(at, false)]
        } else {
            vec![]
        };
        number.hidden(after(20.0, release));
        crate::field::cursor_at_end(&number.ctx, number.id, "51");
        for ms in [700.0, 1400.0] {
            number.frame(after(ms, vec![]));
            assert_eq!(number.value, 51.0, "{let_go}, at {ms}");
            if let_go {
                let focused = number.ctx.memory(|m| m.has_focus(number.id));
                assert!(!focused, "at {ms}");
                assert_eq!(selected(&number), Some(2..2), "at {ms}");
            }
            // still down, the press is a drag in egui's own field, which takes the focus by it
        }
    }

    let (mut number, at) = over(&theme, "up")?;
    number.frame(after(0.0, vec![wheel(0.5)]));
    number.hidden(after(10.0, vec![]));
    let aside = at + egui::vec2(0.0, 300.0);
    let turn = vec![egui::Event::PointerMoved(aside), wheel(1.0)];
    number.hidden(after(1000.0, turn));
    number.frame(after(1010.0, vec![]));
    let left = number.ctx.input(|i| i.smooth_scroll_delta.y);
    assert!(left > 0.0, "the page's own turn: {left}");
    number.frame(after(3000.0, vec![egui::Event::PointerMoved(at)]));
    number.frame(after(3010.0, vec![wheel(0.5)]));
    assert_eq!(number.value, 50.0, "half a notch before it was hidden");
    Ok(())
}

/// `notches` of the wheel, up where positive.
fn wheel(notches: f32) -> egui::Event {
    egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, notches),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    }
}

/// K243: a notch of the wheel over the field is a step, without the focus too, which it then
/// has; several notches are several steps, and the parts of one add up.
#[test]
fn the_wheel_steps_by_whole_notches() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(light(&theme).input.wheel_steps, Some(true));
    let mut time = 0.0;
    let mut turn = |number: &mut Number, events: Vec<egui::Event>| {
        time += 1600.0;
        number.frame(after(time, events));
        number.value
    };
    let fresh = || -> Result<Number, String> {
        let mut number = Number::of(installed_still(&theme), 50.0);
        // over the text, not the arrows
        let at = number.field.left_center() + egui::vec2(20.0, 0.0);
        number.frame(after(-50.0, vec![egui::Event::PointerMoved(at)]));
        Ok(number)
    };
    let mut number = fresh()?;
    assert!(!number.ctx.memory(|m| m.has_focus(number.id)));
    assert_eq!(turn(&mut number, vec![wheel(1.0)]), 51.0);
    assert!(number.changed && number.ctx.memory(|m| m.has_focus(number.id)));
    assert_eq!(turn(&mut number, vec![wheel(-3.0)]), 48.0);
    assert_eq!(turn(&mut number, vec![wheel(1.0), wheel(1.0)]), 50.0);
    // 15 of a notch's 120
    for part in 1..=16 {
        let value = turn(&mut number, vec![wheel(0.125)]);
        let want = 50.0 + f64::from(part / 8);
        assert_eq!(value, want, "part {part}");
    }
    let mut number = fresh()?;
    for (part, want) in [(0.5, 50.0), (-0.5, 50.0), (0.5, 50.0), (0.5, 51.0)] {
        assert_eq!(turn(&mut number, vec![wheel(part)]), want);
    }
    // a touch pad's points are parts of a notch too
    let points = |y: f32| egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, y),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Trackpad,
        modifiers: egui::Modifiers::NONE,
    };
    let notch = number.ctx.options(|o| o.input_options.line_scroll_speed);
    assert_eq!(turn(&mut number, vec![points(0.5 * notch)]), 51.0);
    assert_eq!(turn(&mut number, vec![points(0.5 * notch)]), 52.0);
    let sideways = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(2.0, 0.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    };
    assert_eq!(turn(&mut number, vec![sideways]), 52.0);
    let ten = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, 1.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::CTRL,
    };
    assert_eq!(turn(&mut number, vec![ten]), 62.0, "with Ctrl");
    Ok(())
}

/// The wheel over the field stays its own, at the range's end too, and scrolls nothing round it;
/// a disabled field, one whose theme does not state `input.wheel_steps`, and the page beside it
/// leave it to the page.
#[test]
fn the_wheel_is_taken_from_the_page() {
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let ios = NtTheme::preset(Preset::Ios13);
    assert_eq!(light(&ios).input.wheel_steps, None, "the premise");
    for (theme, enabled, on_it, start, takes) in [
        (&kde, true, true, 5.0, true),
        (&kde, true, true, 0.0, true),
        (&kde, false, true, 5.0, false),
        (&kde, true, false, 5.0, false),
        (&ios, true, true, 5.0, false),
    ] {
        let ctx = installed_still(theme);
        let mut value = start;
        let mut place = egui::Rect::NOTHING;
        let mut show = |input: egui::RawInput| {
            let mut offset = 0.0;
            let _ = pass(&ctx, input, |ui| {
                let area = egui::ScrollArea::vertical().max_height(100.0);
                let out = area.show(ui, |ui| {
                    ui.add_space(20.0);
                    let field = SpinBox::new(&mut value, 0.0..=9.0).enabled(enabled);
                    place = ui.add(field).rect;
                    ui.add_space(900.0);
                });
                offset = out.state.clamped_offset().y;
            });
            (offset, place)
        };
        let (_, field) = show(after(0.0, vec![]));
        let pointer = if on_it {
            field.center()
        } else {
            egui::pos2(field.center().x, 10.0)
        };
        let _ = show(after(10.0, vec![egui::Event::PointerMoved(pointer)]));
        let _ = show(after(20.0, vec![wheel(-1.0)]));
        let mut offset = 0.0;
        for step in 1..20 {
            (offset, _) = show(after(20.0 + 16.0 * f64::from(step), vec![]));
        }
        assert_eq!(
            offset == 0.0,
            takes,
            "{enabled}, {on_it}, {start}: {offset}"
        );
        let stepped = if takes { 1.0_f64.min(start) } else { 0.0 };
        assert_eq!(value, start - stepped, "{enabled}, {on_it}");
    }
}

#[test]
fn the_keys_step_it() {
    use egui::Key;
    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 50.0);
    number.frame(pressed(Key::ArrowUp));
    assert_eq!(number.value, 50.0, "without the focus");
    number.focus();
    for (key, to) in [
        (Key::ArrowUp, 51.0),
        (Key::ArrowDown, 50.0),
        (Key::PageUp, 60.0),
        (Key::PageDown, 50.0),
    ] {
        number.frame(pressed(key));
        assert_eq!((number.value, number.changed), (to, true), "{key:?}");
    }
    let mut ten = pressed(Key::ArrowUp);
    if let Some(egui::Event::Key { modifiers, .. }) = ten.events.first_mut() {
        *modifiers = egui::Modifiers::CTRL;
    }
    number.frame(ten);
    assert_eq!(number.value, 60.0);
}

/// Review AH, M3: under iOS 13, which states no `input.interaction`, K243's keys are not bound:
/// Up and Down step it by one as egui's `DragValue`, and select nothing; Page Up, Page Down and
/// Ctrl with Up change nothing; text is read by `f64::from_str`, nothing refused or tidied, and
/// Enter lets go of the focus.
#[test]
fn without_an_interaction_the_field_binds_no_qt_key() {
    use egui::Key;
    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::Ios13)), 50.0);
    number.focus();
    number.frame(pressed(Key::ArrowUp));
    assert_eq!((number.value, number.changed), (51.0, true), "Up");
    number.frame(idle());
    let mut fails = Vec::new();
    if !selected(&number).is_none_or(|range| range.is_empty()) {
        fails.push(format!("Up selects {:?}", selected(&number)));
    }
    let mut ctrl_up = pressed(Key::ArrowUp);
    if let Some(egui::Event::Key { modifiers, .. }) = ctrl_up.events.first_mut() {
        *modifiers = egui::Modifiers::CTRL;
    }
    for (what, input) in [
        ("Page Up", pressed(Key::PageUp)),
        ("Page Down", pressed(Key::PageDown)),
        ("Ctrl+Up", ctrl_up),
    ] {
        number.frame(input);
        if number.value != 51.0 {
            fails.push(format!("{what}: {}", number.value));
        }
    }
    number.type_over(" 7");
    number.frame(idle());
    if number.value != 51.0 || number.text() != [" 7"] {
        fails.push(format!("' 7': {} {:?}", number.value, number.text()));
    }
    number.type_over("x");
    number.frame(idle());
    if number.text() != ["x"] {
        fails.push(format!("'x' refused: {:?}", number.text()));
    }
    number.type_over("7");
    if number.value != 7.0 {
        fails.push(format!("'7': {}", number.value));
    }
    number.frame(pressed(Key::Enter));
    number.frame(idle());
    if number.ctx.memory(|m| m.has_focus(number.id)) {
        fails.push("Enter keeps the focus".to_owned());
    }
    assert!(fails.is_empty(), "{fails:?}");
}

/// Audit row 8: under iOS 13, which states no `input.interaction`, patched to step by the wheel,
/// a press on an arrow steps the number and gives the field no focus, as egui gives none at a
/// click outside a text field, a notch with Ctrl is one step, not K243's ten, and no step selects
/// the number or takes the focus.
#[test]
fn without_an_interaction_an_arrow_and_the_wheel_bind_no_qt_rule() -> TestResult {
    let theme = patched_theme(Preset::Ios13, "[widgets.input]\nwheel_steps = true\n");
    assert_eq!(light(&theme).input.interaction, None);
    let (mut number, at) = over(&theme, "up")?;
    number.frame(after(0.0, vec![button(at, true)]));
    number.frame(after(10.0, vec![button(at, false)]));
    number.frame(after(20.0, vec![]));
    let focused = number.ctx.memory(|m| m.has_focus(number.id));
    assert_eq!(
        (
            number.value,
            focused,
            selected(&number).is_some_and(|r| !r.is_empty())
        ),
        (51.0, false, false),
        "an arrow"
    );
    let mut notch = wheel(1.0);
    if let egui::Event::MouseWheel { modifiers, .. } = &mut notch {
        *modifiers = egui::Modifiers::CTRL;
    }
    let text = number.field.left_center() + egui::vec2(20.0, 0.0);
    number.frame(after(1700.0, vec![egui::Event::PointerMoved(text)]));
    number.frame(after(3400.0, vec![notch]));
    number.frame(after(3410.0, vec![]));
    let focused = number.ctx.memory(|m| m.has_focus(number.id));
    assert_eq!(
        (
            number.value,
            focused,
            selected(&number).is_some_and(|r| !r.is_empty())
        ),
        (52.0, false, false),
        "Ctrl and a notch"
    );
    Ok(())
}

/// Review AI, M1: under iOS 13, which states no `input.interaction`, the application's decimal
/// separator is read as well as shown: "2,5" typed with `decimal_separator(',')` is 2.5, which
/// Rust's `f64::from_str` alone leaves unfinished; a group separator is no part of a number.
#[test]
fn without_an_interaction_the_applications_decimal_separator_is_read() {
    let silent = installed_still(&NtTheme::preset(Preset::Ios13));
    let mut typing = Typing::in_ctx(silent, (0.0..=10_000.0, 1, 1.5), Some((',', ' ')));
    assert_eq!(typing.text(), "1,5", "shown with the separator");
    typing.type_over("2,5");
    assert_eq!((typing.value, typing.text()), (2.5, "2,5".to_owned()));
    typing.type_over("1 000,5");
    assert_eq!(
        typing.value, 2.5,
        "a group separator is no part of a number under None"
    );
    let silent = installed_still(&NtTheme::preset(Preset::Ios13));
    let mut typing = Typing::in_ctx(silent, (0.0..=10_000.0, 1, 1.5), Some((',', '.')));
    typing.type_over("2,5");
    assert_eq!(typing.value, 2.5, "the application's separator");
    typing.type_over("1.000");
    assert_eq!(
        typing.value, 2.5,
        "a group of `.` is no decimal point under None"
    );
    typing.type_over("1.5");
    assert_eq!(typing.value, 2.5, "nor is a `.` alone");
}

#[test]
fn a_typed_number_counts_where_it_reads_and_lies_in_the_range() {
    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 50.0);
    number.focus();
    number.type_over("7");
    assert_eq!((number.value, number.changed), (7.0, true));
    for wrong in ["700", "x", "NaN", "-1"] {
        number.type_over(wrong);
        assert_eq!((number.value, number.changed), (7.0, false), "{wrong}");
        number.frame(idle());
        assert_eq!(number.text(), ["7"], "{wrong} refused");
    }
    number.type_over("+");
    number.frame(idle());
    assert_eq!(number.text(), ["+"], "unfinished");
    number.frame(pressed(egui::Key::Enter));
    number.frame(idle());
    assert_eq!(number.text(), ["7"], "dropped");
    assert!(number.ctx.memory(|m| m.has_focus(number.id)), "Enter");
    // and the number is selected: typing replaces it
    number.frame(egui::RawInput {
        events: vec![egui::Event::Text("8".into())],
        ..idle()
    });
    assert_eq!(number.value, 8.0);
}

#[test]
fn a_step_rounds_to_the_decimals() {
    let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
    let mut value = 0.1;
    let mut id = egui::Id::NULL;
    for input in [idle(), idle(), pressed(egui::Key::ArrowUp)] {
        ctx.memory_mut(|m| m.request_focus(id));
        let (_, response) = response(&ctx, input, |ui| {
            ui.add(SpinBox::new(&mut value, 0.0..=1.0).step(0.2).decimals(1))
        });
        id = response.id;
    }
    assert_eq!(value, 0.3);
}

/// A typed number of more decimals than shown is refused, and a set one keeps the decimals shown
/// and no more, in the range.
#[test]
fn a_typed_and_a_set_number_keep_to_the_decimals() {
    use egui::accesskit::{Action, ActionData, ActionRequest, TreeId};
    let typed = |text: &str, range: std::ops::RangeInclusive<f64>, decimals: usize| {
        let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
        let mut value = 2.0;
        let mut show = |input| {
            response(&ctx, input, |ui| {
                ui.add(SpinBox::new(&mut value, range.clone()).decimals(decimals))
            })
        };
        let (_, field) = show(idle());
        crate::field::select_all(&ctx, field.id, "2.00");
        let _ = show(idle());
        let _ = show(egui::RawInput {
            events: vec![egui::Event::Text(text.to_owned())],
            ..idle()
        });
        value
    };
    assert_eq!(typed("3.6", 0.0..=9.0, 0), 2.0);
    assert_eq!(typed("1.23456", 0.0..=9.0, 2), 2.0);
    assert_eq!(typed("1.23", 0.0..=9.0, 2), 1.23);
    assert_eq!(typed("9", 0.0..=9.4, 0), 9.0);

    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 5.0);
    number.frame(egui::RawInput {
        events: vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action: Action::SetValue,
            target_tree: TreeId::ROOT,
            target_node: number.id.accesskit_id(),
            data: Some(ActionData::NumericValue(40.4)),
        })],
        ..idle()
    });
    assert_eq!(number.value, 40.0);
}

/// A value that is no number is not changed by being shown, and a step from it starts at the
/// range's start.
#[test]
fn no_number_rests_and_steps_from_the_start() {
    let mut number = Number::of(
        installed_still(&NtTheme::preset(Preset::KdeBreeze)),
        f64::NAN,
    );
    number.frame(idle());
    assert!(!number.changed && number.value.is_nan());
    for _ in 0..5 {
        number.frame(idle());
    }
    let wait = number.out.viewport_output.values().map(|v| v.repaint_delay);
    assert!(wait.min() > Some(std::time::Duration::ZERO), "it rests");
    number.focus();
    number.frame(pressed(egui::Key::ArrowUp));
    assert_eq!((number.value, number.changed), (1.0, true));
}

/// A field narrower than its column of arrows: drawn, finite and still stepped.
#[test]
fn a_very_narrow_spin_box_still_steps() -> TestResult {
    let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
    let mut value = 5.0;
    for width in [0.0, 1.0, 12.0, 24.0] {
        let mut show = |input| {
            response(&ctx, input, |ui| {
                ui.add(SpinBox::new(&mut value, 0.0..=9.0).width(width))
            })
        };
        let _ = show(idle());
        let (out, field) = show(idle());
        assert!(field.rect.is_finite(), "{width}: {:?}", field.rect);
        for shape in flat(&out.shapes) {
            let bounds = shape.visual_bounding_rect();
            assert!(
                bounds.is_finite() || bounds == egui::Rect::NOTHING,
                "{width}"
            );
        }
        let _ = show(egui::RawInput {
            events: vec![egui::Event::PointerMoved(field.rect.center())],
            ..idle()
        });
        ctx.memory_mut(|m| m.request_focus(field.id));
        let _ = show(pressed(egui::Key::ArrowUp));
        let _ = show(pressed(egui::Key::ArrowDown));
        let _ = show(pressed(egui::Key::ArrowUp));
        let _ = show(pressed(egui::Key::ArrowDown));
        assert_eq!(value, 5.0, "{width}");
    }
    Ok(())
}

/// Under a theme that states no column and no arrow (ios-13) the arrows still stand in the
/// field, one above the other, and step.
#[test]
fn without_a_stated_column_the_arrows_stand_in_the_field() -> TestResult {
    let theme = NtTheme::preset(Preset::Ios13);
    assert_eq!(light(&theme).input.step_buttons, None, "the case");
    let mut number = Number::of(installed_still(&theme), 5.0);
    let (up, down) = (number.arrow("up")?, number.arrow("down")?);
    assert!(number.field.contains_rect(up) && number.field.contains_rect(down));
    assert_eq!((up.bottom(), up.left()), (down.top(), down.left()));
    for half in [up, down] {
        let drawn = flat(&number.out.shapes).into_iter().any(|shape| {
            let bounds = shape.visual_bounding_rect();
            bounds.is_positive() && half.expand(1.0).contains_rect(bounds)
        });
        assert!(drawn, "no arrow in {half:?}");
    }
    number.frame(moved(up.center()));
    number.frame(pointer(up.center(), true));
    assert_eq!(number.value, 6.0);
    Ok(())
}

/// Over every preset that states no `step_buttons`, from left to right and from right to left, the
/// arrows' column ends at the field's own padding with its line, the drop-down's arrow wide, not
/// at the button's padding a check box wide; an editable drop-down's arrow stands as far from its
/// field's edge as the plain one's from its own, or where that states no padding at the field's.
/// The room the text keeps free holds the column and egui's spacing before it.
#[test]
fn the_arrows_stand_at_the_fields_own_padding() -> TestResult {
    use crate::combo_box::Sides;
    let (mut unstated, mut wrong) = (0, Vec::new());
    for &preset in Preset::ALL {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let theme = NtTheme::preset(preset);
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
            let r = atlas.resolved(&ctx).ok_or("no theme")?;
            if r.input.step_buttons.is_some() {
                continue;
            }
            unstated += 1;
            let rtl = direction == Direction::Rtl;
            let from_edge = |field: egui::Rect, column: egui::Rect| match rtl {
                true => column.left() - field.left(),
                false => field.right() - column.right(),
            };
            let mut spacing = None;
            let _ = pass(&ctx, idle(), |ui| {
                ui.native_scope(Role::ComboBox, RoleVariant::Normal, |ui| {
                    spacing = Some(ui.spacing().clone());
                });
            });
            let spacing = spacing.ok_or("no scope")?;
            let margin = native_theme_egui::input_margin(r)?;
            let padding = f32::from(if rtl { margin.left } else { margin.right });
            let number = Number::of(ctx.clone(), 5.0);
            let up = number.arrow("up")?;
            let case = format!("{preset:?} {direction:?}");
            let got = [from_edge(number.field, up), up.width()];
            if (got[0] - padding).abs() > 0.01 || (got[1] - spacing.icon_width).abs() > 0.01 {
                let want = [padding, spacing.icon_width];
                wrong.push(format!("{case}: the number field's {got:?}, not {want:?}"));
            }

            let sides = Sides::of(r).ok_or("no sides")?;
            let padding = match (sides.right, sides.border) {
                (Some(right), border) => right + border.unwrap_or_default(),
                _ => padding,
            };
            let mut text = "Apple".to_owned();
            let mut show = |ui: &mut egui::Ui| {
                let combo = ComboBox::from_id_salt("fruits").width(150.0);
                combo.show_editable(ui, &mut text, 1, |_| "Apple").response
            };
            let _ = response(&ctx, idle(), &mut show);
            let (_, field) = response(&ctx, idle(), &mut show);
            let arrow = ctx
                .read_response(field.id.with("arrow"))
                .ok_or("no arrow")?;
            let got = from_edge(field.rect, arrow.rect);
            if (got - padding).abs() > 0.01 {
                wrong.push(format!("{case}: the drop-down's {got}, not {padding}"));
            }
        }
    }
    assert!(unstated > 0, "every preset states the column");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Where the theme states no `marks.arrow` each arrow is the crate's chevron in a square of its
/// half's shorter side, not one drawn over the whole half.
#[test]
fn without_a_stated_arrow_each_arrow_keeps_the_chevrons_shape() -> TestResult {
    use crate::marks::{CHEVRON_HEIGHT, CHEVRON_WIDTH};
    for preset in [Preset::Material3, Preset::Ios13] {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        let stated = r.marks.arrow.is_some() || r.input.step_arrow(WidgetState::NONE).size > 0.0;
        assert!(!stated, "{preset:?}: the case");
        let number = Number::of(installed_still(&theme), 5.0);
        for name in ["up", "down"] {
            let half = number.arrow(name)?;
            let drawn = flat(&number.out.shapes)
                .into_iter()
                .find_map(|shape| match shape {
                    egui::Shape::Path(path)
                        if path.points.len() == 3
                            && path.points.iter().all(|p| half.contains(*p)) =>
                    {
                        Some(egui::Rect::from_points(&path.points).size())
                    }
                    _ => None,
                })
                .ok_or(format!("{preset:?}: no arrow {name}"))?;
            let side = half.width().min(half.height());
            let want = egui::vec2(CHEVRON_WIDTH, CHEVRON_HEIGHT) * side;
            assert!(
                (drawn - want).length() < 1e-3,
                "{preset:?}, {name}: {drawn:?} in {half:?}, not {want:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn a_screen_reader_hears_and_sets_a_spin_button() -> TestResult {
    use egui::accesskit::{Action, ActionData, ActionRequest, Role as AkRole, TreeId};
    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 100.0);
    let spoken = node(&number.out, number.id);
    assert_eq!(spoken.role(), AkRole::SpinButton);
    assert_eq!(spoken.numeric_value(), Some(100.0));
    assert_eq!(spoken.max_numeric_value(), Some(100.0));
    assert!(spoken.supports_action(Action::Decrement));
    assert!(!spoken.supports_action(Action::Increment));
    let id = number.id.accesskit_id();
    let ask = |action, data| egui::RawInput {
        events: vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action,
            target_tree: TreeId::ROOT,
            target_node: id,
            data,
        })],
        ..idle()
    };
    number.frame(ask(Action::Decrement, None));
    assert_eq!(number.value, 99.0);
    number.frame(ask(Action::SetValue, Some(ActionData::NumericValue(40.0))));
    assert_eq!(number.value, 40.0);
    Ok(())
}

#[test]
fn disabled_it_takes_no_step() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let off = light(&theme).input.step_arrow(WidgetState::DISABLED);
    let ctx = installed_still(&theme);
    let mut value = 5.0;
    let (_, shown) = response(&ctx, idle(), |ui| {
        ui.add(SpinBox::new(&mut value, 0.0..=9.0).enabled(false))
    });
    let up = ctx.read_response(shown.id.with("up")).ok_or("no arrow")?;
    let (out, _) = response(&ctx, pointer(up.rect.center(), true), |ui| {
        ui.add(SpinBox::new(&mut value, 0.0..=9.0).enabled(false))
    });
    assert_eq!(value, 5.0);
    let colour = flat(&out.shapes).into_iter().find_map(|shape| match shape {
        egui::Shape::Mesh(mesh) => mesh.vertices.iter().map(|v| v.color).max_by_key(|c| c.a()),
        _ => None,
    });
    assert_eq!(colour, reads::icon(&off));
    Ok(())
}

/// An opacity the theme states for a disabled arrow is the arrow's own: it is drawn at it at its
/// end of the range, and in a disabled field at the field's opacity over it (GN-89.31); were it
/// final, the last would be 0.3 alone. A disabled colour of the arrow's own is final.
#[test]
fn a_disabled_arrows_opacity_is_its_own_under_the_fields() -> TestResult {
    let own = egui::Color32::from_rgb(0x40, 0x50, 0x60);
    let rest = egui::Color32::from_rgb(0x10, 0x20, 0x30);
    let faint = rest.gamma_multiply(0.3);
    for (stated, at_the_bound, in_a_disabled_field) in [
        (
            "step_arrow.color = \"#102030\"\nstep_arrow.opacity = 0.3\n",
            faint,
            faint.gamma_multiply(0.5),
        ),
        ("step_arrow.color = \"#405060\"\n", own, own),
    ] {
        let theme = patched_theme(
            Preset::KdeBreeze,
            &format!(
                "[widgets.input]\ndisabled_opacity = 0.5\n\n\
                 [[widgets.input.rules]]\nstates = []\nstep_arrow.color = \"#102030\"\n\n\
                 [[widgets.input.rules]]\nstates = [\"disabled\"]\n{stated}"
            ),
        );
        let mut number = Number::of(installed_still(&theme), 100.0);
        let up = number.arrow("up")?;
        assert_eq!(number.ink(up)?, at_the_bound, "{stated}: at the bound");
        for _ in 0..2 {
            let Number { ctx, value, .. } = &mut number;
            let (out, _) = response(ctx, idle(), |ui| {
                ui.add(SpinBox::new(value, 0.0..=100.0).width(84.0).enabled(false))
            });
            number.out = out;
        }
        assert_eq!(number.ink(up)?, in_a_disabled_field, "{stated}: disabled");
    }
    Ok(())
}

/// The colour of an arrow the pointer comes on fades in and out (K203).
#[test]
fn the_hover_colour_fades() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut value = 5.0;
    let mut draw = |time: f64, events: Vec<egui::Event>| {
        let input = egui::RawInput {
            time: Some(time),
            events,
            ..idle()
        };
        response(&ctx, input, |ui| {
            ui.add(SpinBox::new(&mut value, 0.0..=9.0))
        })
    };
    let (_, shown) = draw(0.0, vec![]);
    let up = ctx.read_response(shown.id.with("up")).ok_or("no arrow")?;
    let on = vec![egui::Event::PointerMoved(up.rect.center())];
    let ink = |out: &egui::FullOutput| {
        flat(&out.shapes).into_iter().find_map(|shape| match shape {
            egui::Shape::Mesh(mesh) if up.rect.contains(mesh.calc_bounds().center()) => {
                mesh.vertices.iter().map(|v| v.color).max_by_key(|c| c.a())
            }
            _ => None,
        })
    };
    let rest = ink(&draw(0.01, vec![]).0);
    let _ = draw(1.0, on);
    let _ = draw(1.01, vec![]);
    let half = ink(&draw(1.05, vec![]).0);
    let full = ink(&draw(2.0, vec![]).0);
    assert!(
        rest != full && half != rest && half != full,
        "{rest:?} {half:?} {full:?}"
    );
    Ok(())
}

/// A focused kde-breeze field of `range` and `decimals` showing `value`, its separators the ones
/// `separators` gives (`.` and `,` where `None`), driven pass by pass.
struct Typing {
    ctx: egui::Context,
    value: f64,
    range: std::ops::RangeInclusive<f64>,
    decimals: usize,
    separators: Option<(char, char)>,
    id: egui::Id,
    field: egui::Rect,
    /// Whether an Escape was still in the input after the field.
    escape_after: bool,
    /// How many passes the field reported changed in.
    changes: usize,
    out: egui::FullOutput,
}

impl Typing {
    fn of(range: std::ops::RangeInclusive<f64>, decimals: usize, value: f64) -> Self {
        Self::with(range, decimals, value, None)
    }

    fn with(
        range: std::ops::RangeInclusive<f64>,
        decimals: usize,
        value: f64,
        separators: Option<(char, char)>,
    ) -> Self {
        let kde = installed_still(&NtTheme::preset(Preset::KdeBreeze));
        Self::in_ctx(kde, (range, decimals, value), separators)
    }

    /// [`Self::with`] under the theme `ctx` has installed.
    fn in_ctx(
        ctx: egui::Context,
        (range, decimals, value): (std::ops::RangeInclusive<f64>, usize, f64),
        separators: Option<(char, char)>,
    ) -> Self {
        let mut typing = Self {
            ctx,
            value,
            range,
            decimals,
            separators,
            id: egui::Id::NULL,
            field: egui::Rect::NOTHING,
            escape_after: false,
            changes: 0,
            out: egui::FullOutput::default(),
        };
        typing.frame(idle());
        typing.ctx.memory_mut(|m| m.request_focus(typing.id));
        typing.frame(idle());
        typing.frame(idle());
        typing
    }

    fn frame(&mut self, input: egui::RawInput) {
        let Self {
            ctx,
            value,
            range,
            decimals,
            separators,
            ..
        } = self;
        let mut escape_after = false;
        let (out, response) = response(ctx, input, |ui| {
            let mut field = SpinBox::new(value, range.clone())
                .decimals(*decimals)
                .width(120.0);
            if let Some((decimal, group)) = *separators {
                field = field.decimal_separator(decimal).group_separator(group);
            }
            let response = ui.add(field);
            escape_after = ui.input(|i| i.key_pressed(egui::Key::Escape));
            response
        });
        self.out = out;
        self.id = response.id;
        self.field = response.rect;
        self.escape_after = escape_after;
        self.changes += usize::from(response.changed());
    }

    /// The caret at `at` characters, nothing selected.
    fn caret_at(&mut self, at: usize) {
        let mut state =
            egui::text_edit::TextEditState::load(&self.ctx, self.id).unwrap_or_default();
        let one = egui::text::CCursorRange::one(egui::text::CCursor::new(at));
        state.cursor.set_char_range(Some(one));
        state.store(&self.ctx, self.id);
    }

    /// `text` typed in place of all of the field's.
    fn type_over(&mut self, text: &str) {
        crate::field::select_all(&self.ctx, self.id, "1000000000000");
        self.type_in(text);
    }

    /// `text` typed at the caret, and a pass after it.
    fn type_in(&mut self, text: &str) {
        self.frame(egui::RawInput {
            events: vec![egui::Event::Text(text.to_owned())],
            ..idle()
        });
        self.frame(idle());
    }

    /// The text the field shows.
    fn text(&self) -> String {
        flat(&self.out.shapes)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    /// Where the caret stands, in characters, and how much is selected.
    fn caret(&self) -> Option<(usize, usize)> {
        let state = egui::text_edit::TextEditState::load(&self.ctx, self.id)?;
        let range = state.cursor.char_range()?.as_sorted_char_range();
        Some((range.end.0, range.end.0 - range.start.0))
    }

    fn focused(&self) -> bool {
        self.ctx.memory(|m| m.has_focus(self.id))
    }
}

/// What typed text is, as Qt's spin box judges it
/// (`scratch-keep/…/prep/number-field-qt-validator.md`): a number of the range, which the field
/// takes; unfinished, which it shows and does not take; or refused, which it does not show.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Verdict {
    Number(f64),
    Unfinished,
    Refused,
}

/// The verdict on `typed` in place of the whole text of a field of `range` and `decimals` at
/// `value`, with the text it then shows.
fn judged(
    range: std::ops::RangeInclusive<f64>,
    decimals: usize,
    value: f64,
    typed: &str,
) -> (Verdict, String) {
    let mut field = Typing::of(range, decimals, value);
    let before = field.text();
    field.type_over(typed);
    let after = field.text();
    let verdict = if field.value != value {
        Verdict::Number(field.value)
    } else if after == before && typed != before {
        Verdict::Refused
    } else {
        Verdict::Unfinished
    };
    (verdict, after)
}

/// The validator's rules, each at least once: the signs alone, white space at either end, the
/// group separator where the range reaches 1000 from zero and not twice in a row or first, a
/// character past the decimals, a decimal's exponent (pasted whole; typed key by key it is
/// refused at `1e`), and a number short of or beyond the range.
#[test]
fn typed_text_is_judged_as_kde_judges_it() {
    use Verdict::{Number, Refused, Unfinished};
    for (range, decimals, value, typed, want) in [
        (0.0..=10.0, 0, 3.0, "+", Unfinished),
        (-10.0..=-1.0, 0, -3.0, "+", Refused),
        (0.0..=10.0, 1, 3.0, "+", Unfinished),
        (-10.0..=-1.0, 1, -3.0, "+", Refused),
        (0.0..=10.0, 0, 3.0, "-", Refused),
        (0.0..=10.0, 1, 3.0, "-", Unfinished),
        (1.0..=10.0, 1, 3.0, "-", Refused),
        (-10.0..=10.0, 0, 3.0, "-", Unfinished),
        (0.0..=10.0, 0, 3.0, "-0", Refused),
        (0.0..=10.0, 0, 3.0, " 5", Number(5.0)),
        (0.0..=10.0, 0, 3.0, "5 ", Number(5.0)),
        (0.0..=10.0, 2, 3.0, " 5", Number(5.0)),
        (0.0..=5000.0, 0, 3.0, "1,000", Number(1000.0)),
        (0.0..=999.0, 0, 3.0, "1,000", Refused),
        (-5000.0..=0.0, 0, -3.0, "-1,000", Number(-1000.0)),
        (0.0..=5000.0, 0, 3.0, "1,,000", Refused),
        (0.0..=5000.0, 1, 3.0, "1,000", Number(1000.0)),
        (0.0..=5000.0, 1, 3.0, "1,000.5", Number(1000.5)),
        (0.0..=999.0, 1, 3.0, "1,000", Refused),
        (0.0..=5000.0, 1, 3.0, "1,,000", Refused),
        (0.0..=5000.0, 1, 3.0, ",5", Refused),
        (0.0..=5000.0, 1, 3.0, "1.5,0", Refused),
        (0.0..=5000.0, 1, 3.0, "12,,", Refused),
        (0.0..=10.0, 1, 3.0, "0.25", Refused),
        (0.0..=10.0, 1, 3.0, "0.2", Number(0.2)),
        (0.0..=10.0, 1, 3.0, ".", Unfinished),
        (0.0..=10.0, 1, 3.0, "+.", Unfinished),
        (0.0..=10.0, 1, 3.0, "5.", Number(5.0)),
        (0.0..=10.0, 0, 3.0, "5.", Refused),
        (10.0..=100.0, 0, 30.0, "5", Unfinished),
        (10.0..=100.0, 0, 30.0, "500", Refused),
        (-100.0..=-10.0, 0, -30.0, "-5", Unfinished),
        (-100.0..=-10.0, 0, -30.0, "-500", Refused),
        (10.0..=100.0, 1, 30.0, "5", Unfinished),
        (10.0..=100.0, 1, 30.0, "500", Refused),
        (4.0..=4.0, 0, 4.0, "3", Refused),
        (0.0..=10.0, 0, 3.0, "x", Refused),
        (0.0..=10.0, 1, 3.0, "1e5", Refused),
        (0.0..=10.0, 1, 3.0, "NaN", Refused),
        (0.0..=1000.0, 2, 3.0, "1e2", Number(100.0)),
        (0.0..=1000.0, 2, 3.0, "1e", Refused),
        (0.0..=1000.0, 2, 3.0, "1E+2", Number(100.0)),
        (0.0..=10.0, 1, 3.0, "5e-1", Number(0.5)),
        (0.0..=100.0, 2, 3.0, "1.5e1", Refused),
        (0.0..=100.0, 3, 3.0, "1.5e1", Number(15.0)),
        (0.0..=1000.0, 0, 3.0, "1e2", Refused),
    ] {
        let (verdict, shown) = judged(range.clone(), decimals, value, typed);
        assert_eq!(
            verdict, want,
            "{typed:?} in {range:?} with {decimals} decimals: shows {shown:?}"
        );
        if want == Unfinished {
            assert_eq!(shown, typed.trim(), "{typed:?} in {range:?}");
        }
    }
}

/// White space typed at either end is dropped from the text itself, the caret moved back by
/// what was dropped before it; the decimal separator typed just before the separator steps over
/// it.
#[test]
fn white_space_is_dropped_and_the_separator_steps_over_itself() {
    let mut field = Typing::of(0.0..=100.0, 0, 50.0);
    field.caret_at(0);
    field.type_in(" ");
    assert_eq!((field.text(), field.caret()), ("50".into(), Some((0, 0))));
    field.caret_at(2);
    field.type_in(" ");
    assert_eq!((field.text(), field.caret()), ("50".into(), Some((2, 0))));

    let mut field = Typing::of(0.0..=10.0, 2, 1.5);
    assert_eq!(field.text(), "1.50");
    field.caret_at(1);
    field.type_in(".");
    assert_eq!((field.text(), field.caret()), ("1.50".into(), Some((2, 0))));
    assert_eq!(field.value, 1.5);
}

/// Refused text leaves the text and the caret as they were.
#[test]
fn refused_text_leaves_the_text_and_the_caret() {
    let mut field = Typing::of(0.0..=100.0, 0, 50.0);
    field.caret_at(1);
    field.type_in("x");
    assert_eq!((field.text(), field.caret()), ("50".into(), Some((1, 0))));
    field.type_in("9");
    assert_eq!(field.text(), "50", "refused: 590 is beyond 100");
    assert_eq!((field.value, field.caret()), (50.0, Some((1, 0))));
}

/// A refused character is never drawn, not even in the frame it is typed in; nor is white space
/// the field drops at either end.
#[test]
fn refused_text_is_not_drawn_for_a_frame() {
    let mut field = Typing::of(0.0..=100.0, 0, 50.0);
    for (at, typed) in [(1, "x"), (1, "9"), (1, " "), (0, " "), (2, " ")] {
        // a pass between, as egui warns on the screen where three frames in a row are discarded
        field.frame(idle());
        field.caret_at(at);
        field.frame(egui::RawInput {
            events: vec![egui::Event::Text(typed.to_owned())],
            ..idle()
        });
        assert_eq!(field.text(), "50", "{typed:?} at {at}, in its own frame");
        assert_eq!(field.value, 50.0, "{typed:?} at {at}");
    }
}

/// Unfinished text gives way to the last number on Enter, on leaving the field and on a step,
/// which then does not step.
#[test]
fn unfinished_text_gives_way_to_the_last_number() {
    let unfinished = || {
        let mut field = Typing::of(10.0..=100.0, 0, 30.0);
        field.type_over("5");
        assert_eq!((field.text(), field.value), ("5".into(), 30.0));
        field
    };
    let mut field = unfinished();
    field.frame(pressed(egui::Key::Enter));
    field.frame(idle());
    assert_eq!((field.text(), field.value), ("30".into(), 30.0), "Enter");
    assert!(field.focused(), "Enter");

    let mut field = unfinished();
    field.ctx.memory_mut(|m| m.surrender_focus(field.id));
    field.frame(idle());
    field.frame(idle());
    assert_eq!((field.text(), field.value), ("30".into(), 30.0), "left");

    let mut field = unfinished();
    field.frame(pressed(egui::Key::ArrowUp));
    field.frame(idle());
    assert_eq!((field.text(), field.value), ("30".into(), 30.0), "a step");
    assert_eq!(field.caret(), Some((2, 2)), "selected");
}

/// Escape is passed on: the field keeps the focus and its text (Qt's line edit ignores it).
#[test]
fn escape_is_passed_on_and_the_field_keeps_the_focus() {
    let mut field = Typing::of(10.0..=100.0, 0, 30.0);
    field.type_over("5");
    field.frame(pressed(egui::Key::Escape));
    assert!(field.escape_after, "passed on");
    field.frame(idle());
    assert!(field.focused());
    assert_eq!((field.text(), field.value), ("5".into(), 30.0));
}

/// K264, K270: the field keeps the focus at Escape only where the theme states
/// `input.interaction` `QLineEdit`; iOS 13 states none, and there the field lets go of the focus
/// at the first Escape, as egui's own field does.
#[test]
fn escape_keeps_the_focus_only_where_the_theme_states_a_line_edit() {
    for (preset, kept) in [(Preset::KdeBreeze, true), (Preset::Ios13, false)] {
        let ctx = installed_still(&NtTheme::preset(preset));
        let mut field = Typing::in_ctx(ctx, (10.0..=100.0, 0, 30.0), None);
        assert!(field.focused(), "{preset:?}: focused before the key");
        field.frame(pressed(egui::Key::Escape));
        field.frame(idle());
        assert_eq!(field.focused(), kept, "{preset:?}: focused after Escape");
    }
}

/// kde-more.md K336 (M58): 4 and x typed over the text show "4", the x refused; an emptied field
/// keeps its empty text at Escape, which it passes on, and the focus leaving gives back the
/// number, with no change reported, as `QSpinBox` (not Qt Quick's, which turns it 0).
#[test]
fn an_emptied_field_keeps_escape_and_gives_the_number_back_as_the_focus_leaves() {
    let mut field = Typing::of(0.0..=100.0, 0, 5.0);
    field.type_over("4");
    field.type_in("x");
    assert_eq!((field.text(), field.value), ("4".into(), 4.0), "4x");

    let mut field = Typing::of(0.0..=100.0, 0, 5.0);
    crate::field::select_all(&field.ctx, field.id, "1000");
    field.frame(pressed(egui::Key::Backspace));
    field.frame(idle());
    assert_eq!((field.text(), field.value), (String::new(), 5.0), "emptied");
    field.changes = 0;
    field.frame(pressed(egui::Key::Escape));
    assert!(field.escape_after, "passed on");
    field.frame(idle());
    assert!(field.focused());
    assert_eq!((field.text(), field.value), (String::new(), 5.0), "Escape");
    field.ctx.memory_mut(|m| m.surrender_focus(field.id));
    field.frame(idle());
    field.frame(idle());
    assert_eq!((field.text(), field.value), ("5".into(), 5.0), "left");
    assert_eq!(field.changes, 0, "no change reported");
}

/// A part of a notch of the wheel selects the number and takes what was typed, stepping by none
/// until the notch is whole.
#[test]
fn a_part_of_a_notch_selects_the_number_and_steps_by_none() {
    let mut field = Typing::of(10.0..=100.0, 0, 30.0);
    let on = field.field.left_center() + egui::vec2(20.0, 0.0);
    field.frame(egui::RawInput {
        events: vec![egui::Event::PointerMoved(on)],
        ..idle()
    });
    field.type_over("5");
    assert_eq!(field.text(), "5");
    field.frame(egui::RawInput {
        events: vec![wheel(0.5)],
        ..idle()
    });
    field.frame(idle());
    assert_eq!((field.text(), field.value), ("30".into(), 30.0));
    assert_eq!(field.caret(), Some((2, 2)), "selected");
    field.frame(egui::RawInput {
        events: vec![wheel(0.5)],
        ..idle()
    });
    assert_eq!(field.value, 31.0);
}

/// The separators are the application's: a number is written and read with its decimal one,
/// and its group one is read where the range reaches 1000 from zero; one the same as the decimal
/// separator is none.
#[test]
fn the_separators_are_the_ones_given() {
    let mut field = Typing::with(-5000.0..=5000.0, 2, 0.25, Some((',', '.')));
    assert_eq!(field.text(), "0,25");
    field.type_over("1.000,5");
    assert_eq!(field.value, 1000.5);
    field.type_over("0.25");
    assert_eq!(
        field.value, 25.0,
        "0.25 is 025 with a group separator in it"
    );
    let mut same = Typing::with(-5000.0..=5000.0, 2, 0.25, Some((',', ',')));
    same.type_over("1,5");
    assert_eq!(same.value, 1.5);
}

/// White space is a group separator the field takes: the no-break space groups typed digits as
/// any other group separator does, and reports nothing.
#[test]
fn a_no_break_space_is_a_group_separator() {
    let mut field = Typing::with(-5000.0..=5000.0, 2, 0.25, Some((',', '\u{a0}')));
    assert_eq!(SpinBox::fault(&field.ctx, field.id), None);
    field.type_over("1\u{a0}000,5");
    assert_eq!(field.value, 1000.5);
    field.type_over("2\u{a0}500");
    assert_eq!(field.value, 2500.0);
}

/// A separator that is a digit, a sign, `e` or `E`, or a decimal separator that is white space,
/// is refused: the field keeps the one it had and `SpinBox::fault` reports it; a field given good
/// ones reports nothing.
#[test]
fn a_separator_a_number_holds_is_refused_and_reported() {
    use crate::spin_box::Fault;
    for bad in ['5', '+', '-', 'e', 'E', ' ', '\u{a0}', '\u{202f}'] {
        let mut field = Typing::with(-5000.0..=5000.0, 2, 0.25, Some((bad, '.')));
        assert_eq!(field.text(), "0.25", "{bad:?}: the decimal separator kept");
        assert_eq!(
            SpinBox::fault(&field.ctx, field.id),
            Some(Fault::Separator(bad)),
            "{bad:?}"
        );
        field.separators = Some((',', '.'));
        field.frame(idle());
        assert_eq!(SpinBox::fault(&field.ctx, field.id), None, "{bad:?}: taken");
    }
    for bad in ['5', '+', '-', 'e', 'E'] {
        let grouped = Typing::with(-5000.0..=5000.0, 2, 0.25, Some((',', bad)));
        assert_eq!(
            SpinBox::fault(&grouped.ctx, grouped.id),
            Some(Fault::Separator(bad)),
            "{bad:?} as the group separator"
        );
    }
    let mut kept = Typing::with(-5000.0..=5000.0, 2, 0.25, Some(('.', '-')));
    kept.type_over("1,000.5");
    assert_eq!(kept.value, 1000.5, "the group separator stays ,");
}
