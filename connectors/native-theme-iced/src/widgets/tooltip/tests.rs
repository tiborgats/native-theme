use iced_core::Color;
use iced_core::keyboard::key;
use iced_widget::{Space, button, row};
use native_theme::{MotionPreference, Preset, Theme as Model, ThemeContext, Timing, Transition};

use super::*;
use crate::widgets::drop_down::tests::{drawn, key_event};
use crate::widgets::text_field::tests::{El, TestResult, Window, assert_between};

const SIZE: Size = Size::new(500.0, 200.0);
/// The controls' size, the first one's corner and the room between two.
const CONTROL: Size = Size::new(80.0, 30.0);
const CORNER: Point = Point::new(150.0, 60.0);
const BETWEEN: f32 = 40.0;
const AWAY: mouse::Cursor = mouse::Cursor::Available(Point::new(5.0, 5.0));

/// kde-breeze dark, whose tooltip is seen against the window's white.
fn dark() -> ResolvedTheme {
    Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark())
}

/// Buttons in a row, each with one of `tips` below it.
fn controls<'a>(r: &ResolvedTheme, tips: &[&str]) -> Mapped<El<'a>> {
    let mut line = row![].spacing(BETWEEN);
    for tip in tips {
        let control = button(Space::new().width(CONTROL.width).height(CONTROL.height))
            .padding(0)
            .style(|_, _| button::Style {
                background: None,
                ..button::Style::default()
            })
            .on_press(());
        line = line.push(Tooltip::new(r, control, *tip, Position::Bottom)?.id("tip"));
    }
    Ok(container(line)
        .padding(iced_core::Padding {
            top: CORNER.y,
            left: CORNER.x,
            ..iced_core::Padding::ZERO
        })
        .into())
}

/// The pointer on the `n`th control.
fn on(n: u8) -> mouse::Cursor {
    let step = CONTROL.width + BETWEEN;
    mouse::Cursor::Available(Point::new(
        CORNER.x + step * f32::from(n) + CONTROL.width / 2.0,
        CORNER.y + CONTROL.height / 2.0,
    ))
}

/// The window's frames, `ms` after its start.
struct Clock<'a> {
    window: Window<'a>,
    start: Instant,
}

impl<'a> Clock<'a> {
    fn new(element: El<'a>) -> Result<Self, String> {
        Showings::forget();
        Ok(Self {
            window: Window::new(element, SIZE)?,
            start: Instant::now(),
        })
    }

    /// The frame `ms` in with the pointer at `cursor`.
    fn at(&mut self, ms: u64, cursor: mouse::Cursor) {
        let now = self.start + Duration::from_millis(ms);
        if self.window.frame(now, cursor).layout_invalid {
            self.window.relayout();
        }
    }

    /// The frame `ms` in, drawn.
    fn shot(&mut self, ms: u64, cursor: mouse::Cursor) -> Vec<u8> {
        self.at(ms, cursor);
        drawn(&mut self.window, cursor)
    }

    /// The tooltips' panels, each of an overlay laid out over the whole
    /// window, as the layer iced draws an overlay in cuts it at its layout.
    fn panels(&mut self) -> Vec<Rectangle> {
        struct Find(Vec<Rectangle>);
        impl Operation for Find {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }

            fn container(&mut self, id: Option<&widget::Id>, bounds: Rectangle) {
                if id == Some(&widget::Id::new("tip")) {
                    self.0.push(bounds);
                }
            }
        }
        let viewport = Rectangle::with_size(SIZE);
        let mut found = Find(Vec::new());
        if let Some(mut overlay) = self.window.element.as_widget_mut().overlay(
            &mut self.window.tree,
            Layout::new(&self.window.node),
            &self.window.renderer,
            &viewport,
            Vector::ZERO,
        ) {
            let overlay = overlay.as_overlay_mut();
            let node = overlay.layout(&self.window.renderer, SIZE);
            let layout = Layout::new(&node);
            assert_eq!(layout.bounds(), viewport);
            assert_eq!(
                overlay.mouse_interaction(layout, on(0), &self.window.renderer),
                mouse::Interaction::None
            );
            overlay.operate(layout, &self.window.renderer, &mut found);
        }
        found.0
    }

    fn pixel(&self, shot: &[u8], at: Point) -> [u8; 3] {
        self.window
            .pixel(shot, 1.0, at.x as u32, at.y as u32)
            .unwrap_or_default()
    }
}

fn bytes(c: Color) -> [u8; 3] {
    [c.r, c.g, c.b].map(|c| (c * 255.0).round() as u8)
}

/// The fill of `r`'s tooltip.
fn fill(r: &ResolvedTheme) -> Result<[u8; 3], Box<dyn std::error::Error>> {
    let fill = crate::fill_of(&r.tooltip.panel, "tooltip.panel")?.ok_or("no fill")?;
    Ok(bytes(fill))
}

/// A pixel of `panel`'s fill, between its line and its text.
fn blank(panel: Rectangle) -> Point {
    Point::new(panel.x + 2.0, panel.center_y())
}

/// kde-breeze's tooltip shows 700 ms after the pointer came to rest (K82)
/// and fades in over 150 ms, evenly (K59), its text with it.
#[test]
fn tooltip_after_its_delay() -> TestResult {
    let r = dark();
    let mut clock = Clock::new(controls(&r, &["Tip"])?)?;
    clock.at(0, on(0));
    clock.at(699, on(0));
    assert_eq!(clock.panels(), [], "shown before its delay");
    let mut shots = Vec::new();
    for (ms, share) in [(700, 0.0), (775, 0.5), (850, 1.0)] {
        let shot = clock.shot(ms, on(0));
        let panel = clock.panels().first().copied().ok_or("no tooltip")?;
        let got = clock.pixel(&shot, blank(panel));
        assert_between(got, [255; 3], fill(&r)?, share, &format!("{ms} ms"));
        shots.push((shot, panel));
    }
    let [(first, panel), (half, _), (whole, _)] = shots.as_slice() else {
        return Err("three shots".into());
    };
    assert!(first.iter().all(|c| *c == u8::MAX), "drawn at once");
    // The pixel with the most of the text's light ink.
    let brightest = (panel.x as u32 + 5..(panel.x + panel.width) as u32 - 5)
        .flat_map(|x| (panel.y as u32 + 5..panel.y as u32 + 21).map(move |y| (x, y)))
        .map(|(x, y)| Point::new(x as f32, y as f32))
        .max_by_key(|at| clock.pixel(whole, *at)[0])
        .ok_or("no pixel")?;
    let ink = clock.pixel(whole, brightest);
    assert!(ink[0] > 200, "no text: {ink:?}");
    let under = clock.pixel(half, blank(*panel));
    let got = clock.pixel(half, brightest);
    assert_between(got, under, ink, 0.5, "the text half-way");
    Ok(())
}

/// Within 2000 ms of one tooltip's showing the next waits 20 ms, later 700
/// again; and after a key press too (K82, K98).
#[test]
fn second_tooltip_inside_the_window_after_the_short_delay() -> TestResult {
    let r = dark();
    for (hovered, key, shows) in [
        (1_000, false, 1_020),
        (2_500, false, 3_200),
        (1_000, true, 1_700),
    ] {
        let mut clock = Clock::new(controls(&r, &["One", "Two"])?)?;
        let t0 = 700;
        clock.at(0, on(0));
        clock.at(t0, on(0));
        assert_eq!(clock.panels().len(), 1);
        clock.at(t0 + 400, AWAY);
        if key {
            let event = key_event(keyboard::Key::Named(key::Named::Shift), None, false);
            assert!(!clock.window.event(event, AWAY).captured);
        }
        clock.at(t0 + hovered, on(1));
        let over_second = |panels: Vec<Rectangle>| {
            let second = CORNER.x + CONTROL.width + BETWEEN / 2.0;
            panels.iter().any(|panel| panel.x > second)
        };
        clock.at(t0 + shows - 1, on(1));
        assert!(!over_second(clock.panels()), "before {shows} ms");
        clock.at(t0 + shows, on(1));
        assert!(over_second(clock.panels()), "not at {shows} ms");
    }
    Ok(())
}

/// The tooltip stands for 300 ms after the pointer has left (K98), then
/// fades out over 600 ms by `QuartOut` (K59); back on the control in time,
/// it stays.
#[test]
fn the_tooltip_lingers_then_fades_out() -> TestResult {
    let r = dark();
    let mut clock = Clock::new(controls(&r, &["Tip"])?)?;
    clock.at(0, on(0));
    clock.at(700, on(0));
    clock.at(1_000, AWAY);
    clock.at(1_200, on(0));
    clock.at(1_400, on(0));
    let panel = clock.panels().first().copied().ok_or("no tooltip")?;
    clock.at(2_000, AWAY);
    for (ms, share) in [(2_299, 1.0), (2_300, 1.0), (2_600, 0.0625)] {
        let shot = clock.shot(ms, AWAY);
        let got = clock.pixel(&shot, blank(panel));
        assert_between(got, [255; 3], fill(&r)?, share, &format!("{ms} ms"));
    }
    clock.at(2_900, AWAY);
    assert_eq!(clock.panels(), [], "still there");
    Ok(())
}

/// A tooltip shown for another control inside the window takes the first
/// one's place without a fade (K97); one that no other replaces fades.
#[test]
fn the_tooltip_fades_out_and_a_moved_one_does_not() -> TestResult {
    let r = dark();
    let mut clock = Clock::new(controls(&r, &["One", "Two"])?)?;
    clock.at(0, on(0));
    clock.at(700, on(0));
    clock.at(1_000, on(0));
    clock.at(1_100, on(1));
    let before = clock.panels();
    assert_eq!(before.len(), 1);
    clock.at(1_120, on(1));
    let after = clock.panels();
    assert_eq!(after.len(), 1, "the first is still drawn: {after:?}");
    assert_ne!(after, before);
    clock.at(1_130, on(1));
    clock.at(1_270, on(1));
    assert_eq!(clock.panels(), after);
    Ok(())
}

/// A press, a key and the wheel hide the tooltip, which fades, and reach
/// the window; it stays away while the pointer rests on the control, and
/// comes again once the pointer has left and come back.
#[test]
fn a_press_hides_it_at_once() -> TestResult {
    let r = dark();
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let wheel = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
    });
    let key = key_event(keyboard::Key::Named(key::Named::Shift), None, false);
    for (what, event) in [("a press", press), ("the wheel", wheel), ("a key", key)] {
        let mut clock = Clock::new(controls(&r, &["Tip"])?)?;
        clock.at(0, on(0));
        clock.at(700, on(0));
        clock.at(1_000, on(0));
        let panel = clock.panels().first().copied().ok_or("no tooltip")?;
        let handled = clock.window.event(event.clone(), on(0));
        assert!(handled.redraw, "{what}: no frame follows");
        // The button below it takes the press, and nothing else is taken.
        assert_eq!(handled.captured, what == "a press", "{what}");
        clock.at(1_100, on(0));
        let shot = clock.shot(1_400, on(0));
        let got = clock.pixel(&shot, blank(panel));
        assert_between(got, [255; 3], fill(&r)?, 0.0625, what);
        for ms in [1_700, 3_000, 5_000] {
            clock.at(ms, on(0));
            assert_eq!(clock.panels(), [], "{what}: shown at {ms}");
        }
        clock.at(6_000, AWAY);
        clock.at(6_100, on(0));
        clock.at(6_800, on(0));
        assert_eq!(clock.panels().len(), 1, "{what}: not shown again");

        // While it waits, the same keeps it from showing.
        let mut clock = Clock::new(controls(&r, &["Tip"])?)?;
        clock.at(0, on(0));
        let _ = clock.window.event(event, on(0));
        clock.at(700, on(0));
        clock.at(2_000, on(0));
        assert_eq!(clock.panels(), [], "{what}: shown after it");
    }
    Ok(())
}

/// A tooltip stays 10,000 ms, one of 150 UTF-16 units 40 ms longer for
/// each of the 50 past 100 (K82), under a pointer that rests.
#[test]
fn a_long_tip_stays_longer() -> TestResult {
    let r = dark();
    for (tip, stays) in [
        ("a".repeat(100), 10_000),
        // Two units each.
        ("\u{1d49c}".repeat(75), 12_000),
    ] {
        let mut clock = Clock::new(controls(&r, &[&tip])?)?;
        clock.at(0, on(0));
        clock.at(700, on(0));
        clock.at(1_000, on(0));
        clock.at(700 + stays - 1, on(0));
        let stands = |clock: &Clock<'_>| {
            let state = state_of::<State>(
                clock
                    .window
                    .tree
                    .children
                    .first()
                    .unwrap_or(&clock.window.tree),
            );
            state.is_some_and(State::is_open)
        };
        assert!(stands(&clock), "gone before {stays} ms");
        clock.at(700 + stays, on(0));
        assert!(!stands(&clock), "still there after {stays} ms");
        clock.at(700 + stays + 600, on(0));
        assert_eq!(clock.panels(), []);
    }
    Ok(())
}

/// Breeze's tooltip of one line is 26 high, its text 5 in from its sides
/// and 4 from its top: its padding and its line (U42, B7); one wider than
/// 264 wraps (U43).
#[test]
fn the_panel_is_its_text_padding_and_line() -> TestResult {
    let r = dark();
    let mut clock = Clock::new(controls(&r, &["Tip"])?)?;
    clock.at(0, on(0));
    clock.at(700, on(0));
    let shot = clock.shot(1_000, on(0));
    let panel = clock.panels().first().copied().ok_or("no tooltip")?;
    assert_eq!(panel.height, 26.0);
    assert_eq!(panel.y, CORNER.y + CONTROL.height);
    let line = crate::stroke_color_of(&r.tooltip.panel).ok_or("no line")?;
    let edge = clock.pixel(&shot, Point::new(panel.x, panel.center_y()));
    assert_between(edge, bytes(line), bytes(line), 1.0, "the line");
    // The text's first inked column: its T starts within a pixel of 5.
    let fill = fill(&r)?;
    let inked = (1..20)
        .find(|x| {
            (5..21).any(|y| {
                let at = Point::new(panel.x + *x as f32, panel.y + y as f32);
                clock.pixel(&shot, at)[0].abs_diff(fill[0]) > 60
            })
        })
        .ok_or("no text")?;
    assert!((5..=6).contains(&inked), "the text starts {inked} in");

    let long = "A tooltip of so many words that they need more than one line";
    let mut clock = Clock::new(controls(&r, &[long])?)?;
    clock.at(0, on(0));
    clock.at(700, on(0));
    let panel = clock.panels().first().copied().ok_or("no tooltip")?;
    assert!(panel.width <= 264.0, "{panel:?}");
    assert_eq!(panel.height, 26.0 + 18.0);
    Ok(())
}

/// At the window's edges the panel stays inside it, unless it is told not
/// to; at each position it stands `gap` away.
#[test]
fn it_stands_beside_its_control_inside_the_window() {
    let control = Rectangle::new(Point::new(100.0, 50.0), Size::new(40.0, 20.0));
    let panel = Size::new(60.0, 26.0);
    let pointer = Point::new(110.0, 60.0);
    let at = |position| place(control, pointer, panel, position, 4.0, None);
    assert_eq!(at(Position::Top), Point::new(90.0, 20.0));
    assert_eq!(at(Position::Bottom), Point::new(90.0, 74.0));
    assert_eq!(at(Position::Left), Point::new(36.0, 47.0));
    assert_eq!(at(Position::Right), Point::new(144.0, 47.0));
    assert_eq!(at(Position::FollowCursor), Point::new(110.0, 34.0));
    let window = Some(Size::new(130.0, 80.0));
    let inside = |position| place(control, pointer, panel, position, 4.0, window);
    assert_eq!(inside(Position::Bottom), Point::new(70.0, 54.0));
    assert_eq!(inside(Position::Right), Point::new(70.0, 47.0));
    let narrow = Some(Size::new(50.0, 10.0));
    assert_eq!(
        place(control, pointer, panel, Position::Top, 4.0, narrow),
        Point::ORIGIN
    );
}

/// With fades of 0 ms, under less motion and where no curve draws them, the
/// tooltip is whole in its first frame and gone in the one that hides it;
/// with no times stated it shows under the pointer at once and goes with
/// it.
#[test]
fn fades_of_zero_show_it_at_once() -> TestResult {
    let still = |motion| {
        Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark().with_motion(motion))
    };
    let edit = |change: &dyn Fn(&mut Transition)| {
        let mut r = dark();
        for transition in [
            &mut r.tooltip.panel.transition,
            &mut r.tooltip.exit_transition,
        ] {
            transition.as_mut().into_iter().for_each(change);
        }
        r
    };
    let mut untimed = still(MotionPreference::None);
    untimed.timings = native_theme::UiTimings::default();
    for (i, (r, delay, linger)) in [
        (still(MotionPreference::None), 700, 300),
        (still(MotionPreference::Reduced), 700, 300),
        (edit(&|t| t.duration_ms = 0), 700, 300),
        (
            edit(&|t| t.timing = Timing::CubicBezier(-1.0, 0.0, 0.5, 1.0)),
            700,
            300,
        ),
        (untimed, 0, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let mut clock = Clock::new(controls(&r, &["Tip"])?)?;
        clock.at(0, AWAY);
        clock.at(1, on(0));
        let shot = clock.shot(1 + delay, on(0));
        let panel = clock.panels().first().copied().ok_or("no tooltip")?;
        let got = clock.pixel(&shot, blank(panel));
        assert_between(got, [255; 3], fill(&r)?, 1.0, &format!("theme {i}"));
        clock.at(50_000, AWAY);
        clock.at(50_000 + linger, AWAY);
        assert_eq!(clock.panels(), [], "theme {i}: still there");
    }
    Ok(())
}

/// A tooltip without a text does not show, and one whose text goes is gone
/// at once.
#[test]
fn an_empty_text_shows_none() -> TestResult {
    let r = dark();
    let mut clock = Clock::new(controls(&r, &[""])?)?;
    clock.at(0, on(0));
    clock.at(5_000, on(0));
    assert_eq!(clock.panels(), []);
    clock.window.rebuild(controls(&r, &["Tip"])?);
    clock.at(6_000, on(0));
    clock.at(6_700, on(0));
    assert_eq!(clock.panels().len(), 1);
    clock.window.rebuild(controls(&r, &[""])?);
    clock.at(6_710, on(0));
    assert_eq!(clock.panels(), []);
    Ok(())
}
