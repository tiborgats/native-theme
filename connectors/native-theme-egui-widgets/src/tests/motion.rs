//! E16 and the fades a part states (the 0.8.3 spec; the shared specification's §2.5, R1 and
//! R13), on a clock set by hand (`RawInput::time`).

use super::button::painted;
use super::*;

use native_theme_egui::Blend as _;
use native_theme_egui::native_theme::WidgetState as S;

/// What a button or a drop-down shows: its frame's fill and line.
type Frame = (egui::Color32, egui::Stroke);

/// A part that shows neither.
const NOTHING: Frame = (egui::Color32::TRANSPARENT, egui::Stroke::NONE);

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
            .next_back()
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
    let _ = drawn(100.0)?;
    let (_, half, checked, unchecked) = drawn(145.0)?;
    let reached = checked.ok_or("no checked fill on the way")?;
    assert!(unchecked.is_some(), "the unchecked fill under it");
    assert!((reached.1 - half).abs() < 0.01, "to the thumb's far edge");
    assert!(reached.0 <= left && half > far && half < right);
    let (_, end, checked, unchecked) = drawn(190.0)?;
    assert!(checked.is_some() && unchecked.is_none(), "at the end");
    // half-way in time is half-way along: the curve is its own mirror
    assert!(
        (half - 0.5 * (far + end)).abs() < 0.01,
        "{far} {half} {end}"
    );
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
    let broken = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.switch.rules]]\nstates = []\n\
         thumb.transition = { duration_ms = 90, delay_ms = 0, timing ={ cubic_bezier = [1.5, 0.0, 0.5, 1.0] } }\n",
    );
    assert_eq!(noted(&of(&broken)), 1, "{:?}", of(&broken));
}
