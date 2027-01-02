//! E16 and the fades a part states (the 0.8.3 spec; the shared specification's §2.5, R1 and
//! R13), on a clock set by hand (`RawInput::time`).

use super::button::painted;
use super::*;

use native_theme_egui::Blend as _;
use native_theme_egui::native_theme::{
    CheckboxRule, PartPatch, SegmentedControlRule, SwitchRule, ThemePatch, Timing, Transition,
    WidgetState as S,
};

/// What a button or a drop-down shows: its frame's fill and line.
type Frame = (egui::Color32, egui::Stroke);

/// A part that shows neither.
const NOTHING: Frame = (egui::Color32::TRANSPARENT, egui::Stroke::NONE);

/// A part whose 90 ms transition draws no curve, which a theme file may not state.
pub(super) fn undrawable() -> PartPatch {
    PartPatch::new().transition(Some(Transition {
        duration_ms: 90,
        delay_ms: 0,
        timing: Timing::CubicBezier(1.5, 0.0, 0.5, 1.0),
    }))
}

/// A widget drawn at stated moments.
pub(super) struct Scene<A> {
    pub(super) ctx: egui::Context,
    add: A,
}

impl<A: FnMut(&mut egui::Ui) -> egui::Response> Scene<A> {
    /// `add`'s widget under `theme`, first drawn 1 s before 0 ms.
    pub(super) fn new(theme: &NtTheme, add: A) -> Self {
        let mut scene = Self {
            ctx: installed(theme),
            add,
        };
        let _ = scene.at(-1000.0, vec![]);
        scene
    }

    /// The frame `ms` milliseconds in that shows what `events` did: a widget styles itself from
    /// the pass before, so a pass takes the events and a second one at the same moment draws
    /// them.
    pub(super) fn at(
        &mut self,
        ms: f64,
        events: Vec<egui::Event>,
    ) -> (egui::FullOutput, egui::Response) {
        let input = |events| egui::RawInput {
            time: Some(2.0 + ms / 1000.0),
            events,
            focused: true,
            ..Default::default()
        };
        let _ = response(&self.ctx, input(events), &mut self.add);
        response(&self.ctx, input(vec![]), &mut self.add)
    }

    /// The frame of the button at `ms`, `events` done.
    fn frame(&mut self, ms: f64, events: Vec<egui::Event>) -> Frame {
        let (out, r) = self.at(ms, events);
        painted(&out, r.rect, "Bold").0.unwrap_or(NOTHING)
    }

    /// The line of the one knob at `ms`, `events` done.
    fn knob_line(&mut self, ms: f64, events: Vec<egui::Event>) -> egui::Color32 {
        let (out, _) = self.at(ms, events);
        circles(&out)
            .first()
            .map_or(egui::Color32::TRANSPARENT, |knob| knob.stroke.color)
    }

    /// Where the widget stands.
    fn centre(&mut self) -> egui::Pos2 {
        let (_, r) = self.at(-900.0, vec![]);
        r.rect.center()
    }
}

/// Beside every widget of these tests.
const AWAY: egui::Pos2 = egui::pos2(900.0, 900.0);

pub(super) fn enter(pos: egui::Pos2) -> Vec<egui::Event> {
    vec![egui::Event::PointerMoved(pos)]
}

pub(super) fn leave() -> Vec<egui::Event> {
    enter(AWAY)
}

pub(super) fn press(pos: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }]
}

fn button(selected: bool) -> impl FnMut(&mut egui::Ui) -> egui::Response {
    move |ui| ui.add(Button::new("Bold").selected(selected))
}

/// The colour the theme's push button has of a line at `state`.
fn line_of(r: &Resolved, state: S) -> egui::Color32 {
    crate::reads::stroke_color_of(&r.button.body(state)).unwrap_or(egui::Color32::TRANSPARENT)
}

fn fill_of(r: &Resolved, state: S) -> egui::Color32 {
    crate::reads::fill(&r.button.body(state), "button.body", &mut Vec::new())
        .unwrap_or(egui::Color32::TRANSPARENT)
}

/// K193 (docs/todo_v0.8.3_correct-values-facts/kde-more.md): a push button's hovered line stands
/// in the first frame, and leaves over 100 ms.
#[test]
fn button_line_comes_at_once_and_leaves_in_100_ms() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let (rest, hovered) = (line_of(&r, S::NONE), line_of(&r, S::HOVER));
    assert_ne!(rest, hovered);
    let mut scene = Scene::new(&theme, button(false));
    let centre = scene.centre();
    let mut line = |ms, events| scene.frame(ms, events).1.color;
    assert_eq!(line(0.0, vec![]), rest);
    assert_eq!(line(0.0, enter(centre)), hovered, "the first frame");
    assert_eq!(line(300.0, leave()), hovered, "nothing has left yet");
    assert_eq!(line(350.0, vec![]), rest.part_way(&hovered, 0.5));
    assert_eq!(line(400.0, vec![]), rest);
}

/// K193: the pressed fill stands in the first frame and leaves over 100 ms, from where its
/// hidden run stands: half-way where the press lasted 50 ms.
#[test]
fn button_pressed_fill_comes_at_once() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let (hovered, pressed) = (fill_of(&r, S::HOVER), fill_of(&r, S::HOVER | S::PRESSED));
    assert_ne!(hovered, pressed);
    let half = hovered.part_way(&pressed, 0.5);
    for (held, at_release) in [(200.0, pressed), (50.0, half)] {
        let mut scene = Scene::new(&theme, button(false));
        let centre = scene.centre();
        let mut fill = |ms, events| scene.frame(ms, events).0;
        assert_eq!(fill(0.0, enter(centre)), hovered);
        assert_eq!(fill(500.0, press(centre, true)), pressed, "the first frame");
        let released = 500.0 + held;
        assert_eq!(fill(released, press(centre, false)), at_release, "{held}");
        let half_way = hovered.part_way(&at_release, 0.5);
        let (later, end) = if held < 100.0 {
            (released + 50.0, hovered)
        } else {
            (released + 50.0, half_way)
        };
        assert_eq!(fill(later, vec![]), end, "{held}");
        assert_eq!(fill(released + 100.0, vec![]), hovered, "{held}");
    }
}

/// K193: the fill's fade and the line's run on their own clocks.
#[test]
fn release_then_leave_fade_on_their_own_clocks() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let (rest, hovered) = (line_of(&r, S::NONE), line_of(&r, S::HOVER));
    let mut scene = Scene::new(&theme, button(false));
    let centre = scene.centre();
    let _ = scene.frame(0.0, enter(centre));
    let _ = scene.frame(100.0, press(centre, true));
    let _ = scene.frame(400.0, press(centre, false));
    let _ = scene.frame(450.0, leave());
    let (fill, line) = scene.frame(500.0, vec![]);
    assert_eq!(fill, fill_of(&r, S::NONE));
    assert_eq!(line.color, rest.part_way(&hovered, 0.5));
    let (fill, line) = scene.frame(550.0, vec![]);
    assert_eq!((fill, line.color), (fill_of(&r, S::NONE), rest));
}

/// K202: a button turned off in code is at rest in the first frame: no fade names `CHECKED`.
#[test]
fn unchecking_a_toggle_is_at_once() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let on = std::cell::Cell::new(true);
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
        ui.add(Button::new("Bold").selected(on.get()))
    });
    assert_eq!(scene.frame(0.0, vec![]).0, fill_of(&r, S::CHECKED));
    on.set(false);
    assert_eq!(scene.frame(10.0, vec![]).0, fill_of(&r, S::NONE));
}

/// K193: a flat tool button's line leaves to nothing: its own colour, ever more transparent.
#[test]
fn a_tool_button_line_leaves_to_transparent() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
        ui.add(Button::new("Bold").kind(ButtonKind::Tool))
    });
    let centre = scene.centre();
    assert_eq!(scene.frame(0.0, vec![]), NOTHING);
    let (_, hovered) = scene.frame(0.0, enter(centre));
    assert!(hovered.width > 0.0 && hovered.color.is_opaque());
    let _ = scene.frame(300.0, leave());
    let (fill, line) = scene.frame(350.0, vec![]);
    let half = egui::Color32::TRANSPARENT.part_way(&hovered.color, 0.5);
    assert_eq!((line.width, line.color), (hovered.width, half));
    assert_eq!(fill.a(), 0);
    assert_eq!(scene.frame(400.0, vec![]), NOTHING);
}

/// The slider's knob with its hovered line #00ff00 and its focused one #ff0000, the two colours
/// K172's test scheme tells apart (`kde-more.md`).
fn apart() -> NtTheme {
    patched_theme(
        Preset::KdeBreeze,
        "[[widgets.slider.rules]]\nstates = [\"focused\"]\n\
         thumb.stroke = { width = 1.0, color = \"#ff0000\" }\n\
         [[widgets.slider.rules]]\nstates = [\"hover\"]\n\
         thumb.stroke = { width = 1.0, color = \"#00ff00\" }\n",
    )
}

/// K195: the knob's line by its hover first, then by its focus, each on its own clock.
#[test]
fn slider_knob_hover_first_then_focus() -> TestResult {
    let theme = apart();
    let r = light(&theme);
    let rest = crate::reads::stroke_color_of(&r.slider.thumb(S::NONE)).ok_or("no line")?;
    let (hovered, focused) = (egui::Color32::GREEN, egui::Color32::RED);
    let mut value = 50.0;
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0))
    });
    let (out, resp) = scene.at(-900.0, vec![]);
    let knob = circles(&out).first().ok_or("no knob")?.center;
    assert_eq!(scene.knob_line(0.0, vec![]), rest);
    let _ = scene.knob_line(0.0, tab().events);
    assert_eq!(scene.knob_line(200.0, vec![]), focused);
    let _ = scene.knob_line(200.0, enter(knob));
    assert_eq!(scene.knob_line(400.0, vec![]), hovered);
    let _ = scene.knob_line(500.0, leave());
    let focus_lost = 550.0;
    scene.ctx.memory_mut(|m| m.surrender_focus(resp.id));
    assert_eq!(
        scene.knob_line(focus_lost, vec![]),
        rest.part_way(&hovered, 0.5),
        "the hover's fade, over the look without the focus"
    );
    assert_eq!(
        scene.knob_line(600.0, vec![]),
        rest.part_way(&focused, 0.5),
        "the focus's"
    );
    assert_eq!(scene.knob_line(650.0, vec![]), rest);
    Ok(())
}

/// Q53 (kde-more.md K1113 to K1116, `SliderInteraction::QSlider`'s "The hover"): kde-breeze's
/// knob takes its hovered line with the pointer anywhere in its square box, a corner outside the
/// drawn circle included, and not a point past the square on the rail; the hovered line is the
/// focused one (K1115); it comes and leaves over 100 ms (K1116).
#[test]
fn under_qslider_the_knob_s_square_hovers_it_and_fades_in_100_ms() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let line = |state| crate::reads::stroke_color_of(&r.slider.thumb(state)).ok_or("no line");
    let (rest, hovered, focused) = (line(S::NONE)?, line(S::HOVER)?, line(S::FOCUSED)?);
    assert_ne!(rest, hovered);
    assert_eq!(
        hovered, focused,
        "K1115: the hover look is the focused look"
    );
    let mut value = 50.0;
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0))
    });
    let (_, resp) = scene.at(-900.0, vec![]);
    let square = Parts::of(&resp)
        .and_then(|parts| parts.get("thumb"))
        .ok_or("no knob")?;
    let corner = square.right_bottom() - egui::vec2(0.25, 0.25);
    assert!(
        corner.distance(square.center()) > 0.5 * square.width(),
        "the corner lies outside the drawn knob"
    );
    let past = egui::pos2(square.right() + 1.0, square.center().y);
    assert!(resp.rect.contains(past), "past the square, on the slider");
    assert_eq!(scene.knob_line(0.0, enter(past)), rest, "past the square");
    let _ = scene.knob_line(100.0, enter(corner));
    assert_eq!(
        scene.knob_line(150.0, vec![]),
        rest.part_way(&hovered, 0.5),
        "the corner hovers the knob, half way at 50 ms"
    );
    assert_eq!(scene.knob_line(200.0, vec![]), hovered);
    let _ = scene.knob_line(300.0, enter(past));
    assert_eq!(scene.knob_line(350.0, vec![]), rest.part_way(&hovered, 0.5));
    assert_eq!(scene.knob_line(400.0, vec![]), rest);
    Ok(())
}

/// Q53's gate (the review of writer 13, S2): under a kde-breeze that states no
/// `slider.interaction`, the knob's square is not QSlider's: the pointer at the square's corner,
/// outside the drawn circle, leaves the knob at rest, egui's circle alone hovering it.
#[test]
fn without_qslider_the_knob_s_corner_leaves_it_at_rest() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze).with_transform(|r| r.slider.interaction = None);
    let r = light(&theme);
    assert_eq!(r.slider.interaction, None, "the patch");
    let line = |state| crate::reads::stroke_color_of(&r.slider.thumb(state)).ok_or("no line");
    let (rest, hovered) = (line(S::NONE)?, line(S::HOVER)?);
    assert_ne!(rest, hovered);
    let mut value = 50.0;
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0))
    });
    let (_, resp) = scene.at(-900.0, vec![]);
    let square = Parts::of(&resp)
        .and_then(|parts| parts.get("thumb"))
        .ok_or("no knob")?;
    let corner = square.right_bottom() - egui::vec2(0.25, 0.25);
    assert!(corner.distance(square.center()) > 0.5 * square.width());
    let _ = scene.knob_line(0.0, enter(corner));
    for ms in [100.0, 200.0, 400.0] {
        assert_eq!(scene.knob_line(ms, vec![]), rest, "the corner at {ms} ms");
    }
    let _ = scene.knob_line(500.0, enter(square.center()));
    assert_ne!(scene.knob_line(900.0, vec![]), rest, "the centre hovers it");
    Ok(())
}

/// K195: each knob of a range fades by its own state.
#[test]
fn the_knobs_of_a_range_fade_apart() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let line = |state| crate::reads::stroke_color_of(&r.slider.thumb(state)).ok_or("no line");
    let (rest, hovered) = (line(S::NONE)?, line(S::HOVER)?);
    let (mut low, mut high) = (20.0, 80.0);
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
        ui.add(crate::slider::RangeSlider::new(
            &mut low,
            &mut high,
            0.0..=100.0,
        ))
    });
    let mut knobs = |ms, events| {
        let (out, _) = scene.at(ms, events);
        let mut knobs = circles(&out);
        knobs.sort_by(|a, b| a.center.x.total_cmp(&b.center.x));
        knobs
    };
    let first = knobs(0.0, vec![]).first().ok_or("no knob")?.center;
    let colours = |knobs: Vec<egui::epaint::CircleShape>| -> Vec<_> {
        knobs.iter().map(|knob| knob.stroke.color).collect()
    };
    let _ = knobs(0.0, enter(first));
    let half = rest.part_way(&hovered, 0.5);
    assert_eq!(colours(knobs(50.0, vec![])), [half, rest]);
    assert_eq!(colours(knobs(100.0, vec![])), [hovered, rest]);
    Ok(())
}

/// K50: KDE's drop-down states that its line has no fade: there in the first frame, and gone in
/// the first frame.
#[test]
fn drop_down_line_is_at_once_both_ways() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let line = |state| {
        crate::reads::stroke_color_of(&r.combo_box.field(state))
            .unwrap_or(egui::Color32::TRANSPARENT)
    };
    let (rest, hovered) = (line(S::NONE), line(S::HOVER));
    assert_ne!(rest, hovered);
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| one_widget(ui, 6));
    let centre = scene.centre();
    let mut drawn = |ms, events| scene.frame(ms, events).1.color;
    assert_eq!(drawn(0.0, vec![]), rest);
    assert_eq!(drawn(10.0, enter(centre)), hovered);
    assert_eq!(drawn(300.0, leave()), rest);
}

/// Whether two colours are one step apart at most on every channel: the curve's value is a
/// single-precision number, which a mix may round the other way.
pub(super) fn near(a: egui::Color32, b: egui::Color32) -> bool {
    a.to_array()
        .iter()
        .zip(b.to_array())
        .all(|(a, b)| a.abs_diff(b) <= 1)
}

/// R1 on a part that states a `transition` and no fades, a segment's (K34): chosen, its fill
/// goes from the look shown to the new one over 100 ms; left, where the resting segment states
/// 0 ms, it is back at once.
#[test]
fn a_segment_fades_over_its_transition() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let chosen = std::cell::Cell::new(0);
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
        let mut selected = chosen.get();
        ui.add(SegmentedControl::new(&mut selected, ["Day", "Week"]))
    });
    let (_, resp) = scene.at(-900.0, vec![]);
    let parts = Parts::of(&resp).ok_or("no parts")?;
    let week = parts
        .iter()
        .map(|(_, rect)| rect)
        .filter(|rect| rect.width() < resp.rect.width())
        .max_by(|a, b| a.center().x.total_cmp(&b.center().x))
        .ok_or("no segment")?;
    let mut fill = |ms| {
        let (out, _) = scene.at(ms, vec![]);
        rects(&out)
            .iter()
            .filter(|s| {
                week.expand(2.0).contains_rect(s.rect) && s.rect.width() > 0.5 * week.width()
            })
            .map(|s| s.fill)
            // the line is a shape of its own over the fill
            .rfind(|fill| *fill != egui::Color32::TRANSPARENT)
            .unwrap_or(egui::Color32::TRANSPARENT)
    };
    let rest = fill(0.0);
    chosen.set(1);
    assert_eq!(fill(10.0), rest, "the first frame");
    let half = fill(60.0);
    let whole = fill(110.0);
    assert_ne!(rest, whole);
    // the curve of its transition at half the time: `1 - (1 - 0.5)^3`
    assert!(near(half, rest.part_way(&whole, 0.875)), "{half:?}");
    chosen.set(0);
    assert_eq!(fill(120.0), rest, "the way back has no transition");
    Ok(())
}

/// K190: the switch's thumb travels over `switch.thumb`'s transition, 90 ms, and the checked
/// fill reaches from the track's leading end to the thumb's far edge meanwhile.
#[test]
fn the_checked_fill_follows_the_thumb() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let g = crate::switch::Geometry::of(&r).ok_or("no geometry")?;
    let look = crate::switch::Look::of(&r).ok_or("no look")?;
    let on = std::cell::Cell::new(false);
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
        let mut shown = on.get();
        ui.add(Switch::new(&mut shown))
    });
    let mut drawn = |ms: f64| -> Result<_, &'static str> {
        let (out, resp) = scene.at(ms, vec![]);
        let track = egui::Rect::from_min_size(resp.rect.min, resp.rect.size());
        let thumb = circles(&out).first().copied().ok_or("no thumb")?;
        let far = thumb.center.x + thumb.radius + thumb.stroke.width;
        let fills = |colour| {
            rects(&out)
                .iter()
                .filter(|s| s.fill == colour)
                .map(|s| (s.rect.left(), s.rect.right()))
                .next_back()
        };
        Ok((
            track,
            far,
            fills(look.checked_background),
            fills(look.unchecked_background),
        ))
    };
    let (track, far, checked, unchecked) = drawn(0.0)?;
    let (left, right) = (far - g.unchecked_thumb, track.left() + g.track.x);
    assert!(checked.is_none() && unchecked.is_some());
    on.set(true);
    let (_, first, checked, unchecked) = drawn(100.0)?;
    let reached = checked.ok_or("no checked fill in the first frame")?;
    assert_eq!(first, far, "the first frame is where it sets off");
    assert!((reached.1 - far).abs() < 0.01, "{reached:?}, not to {far}");
    let whole = unchecked.ok_or("no unchecked fill in the first frame")?;
    assert!(whole.1 >= right - 1.0, "{whole:?}, not to {right}");
    let (_, half, checked, unchecked) = drawn(145.0)?;
    let reached = checked.ok_or("no checked fill on the way")?;
    assert!(unchecked.is_some(), "the unchecked fill under it");
    assert!((reached.1 - half).abs() < 0.01, "to the thumb's far edge");
    // the fill ends at the line's inner edge (`Outside`, K216)
    let line = native_theme_egui::stroke_width_of(&r.switch.track(S::CHECKED));
    let line = line.ok_or("the track's line")?;
    assert!(reached.0 <= left + line && half > far && half < right);
    let (_, end, checked, unchecked) = drawn(190.0)?;
    assert!(checked.is_some() && unchecked.is_none(), "at the end");
    // half-way in time is half-way along: the curve is its own mirror
    assert!(
        (half - 0.5 * (far + end)).abs() < 0.01,
        "{far} {half} {end}"
    );
    // the way back sets off with the checked fill over the whole track
    on.set(false);
    let (_, first, checked, unchecked) = drawn(300.0)?;
    assert_eq!(first, end, "the first frame back");
    let reached = checked.ok_or("no checked fill in the first frame back")?;
    let over = end.min(right - line);
    assert!(
        (reached.1 - over).abs() < 0.01,
        "{reached:?}, not to {over}"
    );
    assert!(unchecked.is_some());
    let (_, last, checked, unchecked) = drawn(390.0)?;
    assert_eq!((last, checked), (far, None), "back");
    assert!(unchecked.is_some());
    Ok(())
}

/// A press while the thumb slides leaves it on its way, and so does one held as the switch turns
/// on: macOS states 0 ms for a held thumb's colour (MAC-60.54), which is not its way. Without the
/// code the press puts the thumb at its end.
#[test]
fn a_press_leaves_a_sliding_thumb_on_its_way() -> TestResult {
    let theme = NtTheme::preset(Preset::MacosTahoe);
    let held = light(&theme).switch.thumb(S::PRESSED).transition;
    assert_eq!(held.map(|held| held.duration_ms), Some(0), "the premise");
    let places = |pressed_at: Option<f64>| -> Result<Vec<f32>, &'static str> {
        let on = std::cell::Cell::new(false);
        let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
            let mut shown = on.get();
            ui.add(Switch::new(&mut shown))
        });
        let centre = scene.centre();
        let mut places = Vec::new();
        for ms in [-50.0, 0.0, 50.0, 100.0, 150.0, 200.0, 250.0, 300.0, 400.0] {
            on.set(ms >= 0.0);
            let events = match pressed_at {
                Some(at) if at == ms => [enter(centre), press(centre, true)].concat(),
                _ => vec![],
            };
            let (out, response) = scene.at(ms, events);
            let held = pressed_at.is_some_and(|at| at <= ms);
            assert_eq!(response.is_pointer_button_down_on(), held, "{ms}");
            places.push(circles(&out).last().ok_or("no thumb")?.center.x);
        }
        Ok(places)
    };
    let free = places(None)?;
    assert!(
        free[1] < free[2] && free[2] < free[3] && free[3] < free[8],
        "{free:?}"
    );
    for at in [-50.0, 50.0, 100.0] {
        assert_eq!(places(Some(at))?, free, "pressed at {at}");
    }
    Ok(())
}

/// From right to left the switch is mirrored: the thumb at rest, on its way and at its end, and
/// the checked fill, which reaches from the right.
#[test]
fn the_switch_is_mirrored_from_right_to_left() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let ltr = NtTheme::preset(Preset::KdeBreeze);
    let rtl = ltr
        .clone()
        .with_transform(|r| r.context.direction = Direction::Rtl);
    let look = crate::switch::Look::of(&light(&ltr)).ok_or("no look")?;
    let shown = |theme: &NtTheme, left_to_right: bool| -> Result<Vec<_>, &'static str> {
        let on = std::cell::Cell::new(false);
        let mut scene = Scene::new(theme, |ui: &mut egui::Ui| {
            let mut shown = on.get();
            ui.add(Switch::new(&mut shown))
        });
        let mut seen = Vec::new();
        for (ms, checked) in [(0.0, false), (100.0, true), (145.0, true), (190.0, true)] {
            on.set(checked);
            let (out, response) = scene.at(ms, vec![]);
            let track = Parts::of(&response).and_then(|parts| parts.get("track"));
            let track = track.ok_or("no track")?;
            // how far from the end the thumb rests at while off
            let along = |x: f32| match left_to_right {
                true => x - track.left(),
                false => track.right() - x,
            };
            let thumb = circles(&out).first().copied().ok_or("no thumb")?;
            let mut fills = rects(&out).into_iter();
            let fill = fills.rfind(|s| s.fill == look.checked_background);
            let fill = fill.map(|s| {
                let ends = [along(s.rect.left()), along(s.rect.right())];
                [ends[0].min(ends[1]), ends[0].max(ends[1])]
            });
            seen.push((along(thumb.center.x), fill));
        }
        Ok(seen)
    };
    let (want, got) = (shown(&ltr, true)?, shown(&rtl, false)?);
    for ((centre, fill), (own, own_fill)) in want.iter().zip(&got) {
        assert!((centre - own).abs() < 0.01, "{want:?} {got:?}");
        let ends = |fill: &Option<[f32; 2]>| fill.unwrap_or([f32::MIN; 2]);
        let pairs = ends(fill).into_iter().zip(ends(own_fill));
        assert!(
            pairs.clone().all(|(a, b)| (a - b).abs() < 0.01),
            "{want:?} {got:?}"
        );
    }
    assert!(got[0].0 < got[2].0 && got[2].0 < got[3].0, "{got:?}");
    Ok(())
}

/// Curves that go below their start or past their end take no size and no alpha out of its range:
/// a check box's mark and a radio button's dot stay within what they are at rest, every colour
/// within its alpha. A switch's thumb passes its ends by such a curve, as macOS's does (MAC-60.40),
/// and stands at them once it is over; without the code it stops at them.
#[test]
fn an_overshooting_curve_takes_a_thumb_past_its_ends_and_no_size_or_alpha() -> TestResult {
    let on = std::cell::Cell::new(false);
    for bezier in ["[0.5, 2.0, 0.5, 1.0]", "[0.5, -1.0, 0.5, 1.0]"] {
        let way = format!(
            "{{ duration_ms = 100, delay_ms = 0, timing = {{ cubic_bezier = {bezier} }} }}"
        );
        let theme = patched_theme(
            Preset::KdeBreeze,
            &format!(
                "[[widgets.switch.rules]]\nstates = []\nthumb.transition = {way}\n\
                 [[widgets.checkbox.rules]]\nstates = []\nindicator.transition = {way}\n\
                 [[widgets.radio.rules]]\nstates = []\nindicator.transition = {way}\n\
                 [[widgets.button.rules]]\nstates = []\nbody.fades = [{{ flags = [\"hover\"], \
                 unless = [], properties = [\"fill\", \"stroke\"], drawn = \"both\", \
                 transition = {way} }}]\n"
            ),
        );
        on.set(false);
        let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
            let mut shown = on.get();
            ui.vertical(|ui| {
                ui.add(Switch::new(&mut shown));
                ui.add(crate::check_box::CheckBox::new(&mut shown, "Check"));
                ui.add(RadioButton::new(shown, "Radio"));
                ui.add(Button::new("Bold"))
            })
            .inner
        });
        let centre = scene.centre();
        let (mut thumbs, mut dots) = (Vec::new(), Vec::new());
        for turn in [true, false] {
            on.set(turn);
            for step in 0..=12 {
                let start = if turn { 0.0 } else { 500.0 };
                let events = if turn { enter(centre) } else { leave() };
                let (out, _) = scene.at(start + 10.0 * f64::from(step), events);
                for shape in flat(&out.shapes) {
                    let colours = match shape {
                        egui::Shape::Rect(r) => [r.fill, r.stroke.color],
                        egui::Shape::Circle(c) => [c.fill, c.stroke.color],
                        _ => continue,
                    };
                    for [r, g, b, a] in colours.map(|c| c.to_array()) {
                        assert!(r.max(g).max(b) <= a, "{bezier} {turn} {step}: {colours:?}");
                    }
                }
                thumbs.push(circles(&out).first().ok_or("no thumb")?.center.x);
                dots.push(super::indicator::dot(&out));
            }
        }
        let (off, full) = (thumbs[25], thumbs[12]);
        assert!(off < full, "{off} {full}");
        assert!(
            thumbs.iter().any(|x| *x < off - 0.5) && thumbs.iter().any(|x| *x > full + 0.5),
            "{bezier}: {thumbs:?}"
        );
        let whole = dots[12].ok_or("no dot")?;
        let own = dots
            .iter()
            .flatten()
            .filter(|dot| dot.center == whole.center);
        let radii: Vec<f32> = own.map(|dot| dot.radius).collect();
        assert!(radii.len() > 12, "{bezier}: {radii:?}");
        assert!(
            radii.iter().all(|r| (0.0..=whole.radius).contains(r)),
            "{bezier}: {radii:?}"
        );
    }
    Ok(())
}

/// R13: a part that states it has no fades, as `"none"` or `[]`, is drawn at once and its
/// `transition` is not read: each widget under the pointer, and each that turns on and off, shows
/// in its first frame what it shows once the transition stated would be over.
#[test]
fn a_part_that_states_no_fades_is_drawn_at_once() {
    let way = "{ duration_ms = 200, delay_ms = 0, timing = \"linear\" }";
    let parts = [
        ("combo_box", "field"),
        ("button", "body"),
        ("slider", "thumb"),
        ("segmented_control", "segment"),
        ("switch", "thumb"),
        ("checkbox", "indicator"),
        ("radio", "indicator"),
    ];
    for fades in ["fades = \"none\"", "fades = []"] {
        let patch: String = parts
            .iter()
            .map(|(widget, part)| {
                format!(
                    "[[widgets.{widget}.rules]]\nstates = []\n\
                     {part}.transition = {way}\n{part}.{fades}\n"
                )
            })
            .collect();
        let theme = patched_theme(Preset::KdeBreeze, &patch);
        for (i, (widget, _)) in parts.iter().enumerate() {
            let on = std::cell::Cell::new(false);
            let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
                let mut shown = on.get();
                match i {
                    0 => one_widget(ui, 6),
                    1 => ui.add(Button::new("Bold")),
                    2 => one_widget(ui, 1),
                    3 => ui.add(SegmentedControl::new(
                        &mut usize::from(shown),
                        ["Day", "Week"],
                    )),
                    4 => ui.add(Switch::new(&mut shown)),
                    5 => ui.add(crate::check_box::CheckBox::new(&mut shown, "Check")),
                    _ => ui.add(RadioButton::new(shown, "Radio")),
                }
            });
            let centre = scene.centre();
            let mut drawn = |ms, events| flat(&scene.at(ms, events).0.shapes);
            let mut start = 0.0;
            for (turn, events) in [
                (false, enter(centre)),
                (true, vec![]),
                (false, vec![]),
                (false, leave()),
            ] {
                on.set(turn);
                let first = drawn(start, events);
                assert_eq!(
                    first,
                    drawn(start + 900.0, vec![]),
                    "{widget}: {fades} {turn}"
                );
                start += 1000.0;
            }
        }
    }
}

/// A stated delay is waited in the look the switch leaves.
#[test]
fn a_delayed_switch_waits_in_its_old_look() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.switch.rules]]\nstates = []\n\
         thumb.transition = { duration_ms = 90, delay_ms = 50, timing = \"linear\" }\n",
    );
    let look = crate::switch::Look::of(&light(&theme)).ok_or("no look")?;
    let on = std::cell::Cell::new(false);
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
        let mut shown = on.get();
        ui.add(Switch::new(&mut shown))
    });
    let mut widths = |ms: f64| {
        let (out, _) = scene.at(ms, vec![]);
        [look.unchecked_background, look.checked_background].map(|colour| {
            let fills = rects(&out).into_iter().filter(|s| s.fill == colour);
            fills.map(|s| s.rect.width()).next_back()
        })
    };
    let [off, _] = widths(0.0);
    on.set(true);
    let waiting = [100.0, 120.0, 149.0].map(&mut widths);
    assert!(
        waiting.iter().all(|w| *w == waiting[0] && w[0] == off),
        "{waiting:?}"
    );
    let [_, reached] = widths(195.0);
    assert!(reached > waiting[0][1], "{reached:?} {waiting:?}");
    Ok(())
}

/// E16's Q3: a transition whose timing draws no curve changes the look at once and is noted at
/// its home, once; a theme that states none such is not noted.
#[test]
fn an_undrawable_transition_is_noted_and_at_once() {
    let home = "switch.thumb(NONE).transition";
    let of = |theme: &NtTheme| {
        let mut notes = Vec::new();
        crate::motion::noted(&light(theme), &mut notes);
        notes
    };
    let noted = |notes: &[native_theme_egui::Note]| {
        notes
            .iter()
            .filter(|note| **note == native_theme_egui::Note::unmapped(home))
            .count()
    };
    let stock = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(of(&stock), vec![], "kde-breeze's all draw");
    let broken = NtTheme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().switch(SwitchRule::new().thumb(undrawable())));
    assert_eq!(noted(&of(&broken)), 1, "{:?}", of(&broken));
}

/// A transition or a fade is noted at the state and the part whose widget goes by it and draws
/// it not: the check's transition beside an indicator's fades, a segment's chosen, a fade of a
/// property the widget changes at once, as a segment's line where the control is one frame; what
/// it draws is not.
#[test]
fn each_state_and_property_a_widget_does_not_draw_is_noted() {
    let of = |preset: Preset, widget: &str, rule: &str| {
        let rule = format!("[[widgets.{widget}.rules]]\n{rule}\n");
        let mut notes = Vec::new();
        let theme = patched_theme(preset, &rule);
        crate::motion::noted(&light(&theme), &mut notes);
        notes
    };
    for (patch, home) in [
        (
            ThemePatch::new().checkbox(
                CheckboxRule::new()
                    .states(S::CHECKED)
                    .indicator(undrawable()),
            ),
            "checkbox.indicator(CHECKED).transition",
        ),
        (
            ThemePatch::new().segmented_control(
                SegmentedControlRule::new()
                    .states(S::SELECTED)
                    .segment(undrawable()),
            ),
            "segmented_control.segment(SELECTED).transition",
        ),
    ] {
        let mut notes = Vec::new();
        let theme = NtTheme::preset(Preset::KdeBreeze).with_patch(patch);
        crate::motion::noted(&light(&theme), &mut notes);
        assert_eq!(notes, vec![native_theme_egui::Note::unmapped(home)]);
    }
    let fade = |property: &str| {
        format!(
            "[{{ flags = [\"hover\"], unless = [], properties = [\"{property}\"], \
             drawn = \"both\", transition = {{ duration_ms = 90, delay_ms = 0, timing = \"linear\" }} }}]"
        )
    };
    for (widget, rule, home) in [
        (
            "segmented_control",
            format!("states = []\nsegment.fades = {}", fade("stroke")),
            None,
        ),
        (
            "segmented_control",
            format!("states = []\nsegment.fades = {}", fade("fill")),
            None,
        ),
        (
            "slider",
            format!("states = []\nthumb.fades = {}", fade("fill")),
            Some("slider.thumb(NONE).fades"),
        ),
        (
            "slider",
            format!("states = []\nthumb.fades = {}", fade("stroke")),
            None,
        ),
        (
            "list",
            format!("states = []\nheader.fades = {}", fade("stroke")),
            Some("list.header(NONE).fades"),
        ),
    ] {
        let expected: Vec<_> = home
            .map(native_theme_egui::Note::unmapped)
            .into_iter()
            .collect();
        let got = of(Preset::KdeBreeze, widget, &rule);
        assert_eq!(got, expected, "{widget}: {rule}");
    }
    let framed = of(
        Preset::Material3,
        "segmented_control",
        &format!("states = []\nsegment.fades = {}", fade("stroke")),
    );
    let home = "segmented_control.segment(NONE).fades";
    assert_eq!(framed, vec![native_theme_egui::Note::unmapped(home)]);
}
