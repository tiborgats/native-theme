use iced_core::Color;
use iced_core::keyboard::key;
use iced_widget::{Space, button, row};
use native_theme::{MotionPreference, Preset, Theme as Model, ThemeContext, Timing, Transition};

use super::*;
use crate::widgets::baseline::tests::{Metrics, SCALES, baseline_row, theme};
use crate::widgets::drop_down::tests::{drawn, drawn_at, key_event};
use crate::widgets::text_field::tests::{El, TestResult, Window, assert_between};
use crate::widgets::window_scale;

mod dismissal;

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

/// A tip's one line, and each of two, stands on the row Qt puts it on in its
/// own box (K188), 4 below the panel's top; skipped where the tip is not
/// drawn in Fira Sans.
#[test]
fn a_tip_s_lines_stand_on_qt_s_rows() -> TestResult {
    // The rows are [`FIRA`]'s. With `system-fonts` the tip is drawn in the
    // system's face of the family it states, and where the system has no
    // Fira Sans, in the platform's substitute (DejaVu Sans on CI's runner),
    // whose rows are its own. The system's Fira Sans stands on iced's rows:
    // both state `hhea` 935 and -265.
    #[cfg(feature = "system-fonts")]
    {
        let mut r = theme(12.0);
        r.tooltip.text.family = "Fira Sans".to_owned().into();
        let drawn = crate::mapping::system_font_family(&r.tooltip.text)?;
        if &*drawn != "Fira Sans" {
            println!("skipped: the tip is drawn in {drawn:?}, not Fira Sans");
            return Ok(());
        }
    }
    for size in [12.0_f32, 13.0, 18.0] {
        let mut r = theme(size);
        r.tooltip.text.family = "Fira Sans".to_owned().into();
        let face = Metrics::of(size);
        for (scale, tip) in SCALES
            .into_iter()
            .flat_map(|scale| ["H", "H\nH"].map(|tip| (scale, tip)))
        {
            let mut clock = Clock::new(window_scale(Some(scale), controls(&r, &[tip])?))?;
            clock.at(0, on(0));
            clock.at(700, on(0));
            clock.at(2_000, on(0));
            let shot = drawn_at(&mut clock.window, on(0), scale);
            let panel = clock.panels().first().copied().ok_or("no tooltip")?;
            for i in 0..tip.lines().count() {
                let line = Rectangle {
                    x: panel.x + 3.0,
                    y: panel.y + 4.0 + face.line * i as f32,
                    width: panel.width - 6.0,
                    height: face.line,
                };
                assert_eq!(
                    baseline_row(&clock.window, &shot, scale, line),
                    Some((scale * (line.center_y() + face.centre) + 0.5).floor() as u32),
                    "line {i} of {tip:?}, {size} px at {scale}"
                );
            }
        }
    }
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

/// Where `timings.tooltip_reshow_from` is `Closed` (gnome-rows.md GN-92.12)
/// the window counts from the first tooltip's hiding, however long it stood:
/// the next comes after the short delay within 500 ms of it, and while the
/// first still stands, and after the whole delay later. Counted from the
/// showing, each would wait the whole.
#[test]
fn the_short_delay_counts_from_the_hiding() -> TestResult {
    use TooltipReshowFrom::{Closed, Shown};
    // Left at 3 s, the first is hidden 300 ms on.
    for (from, hovered, delay) in [
        (Closed, 3_100, 61),
        (Closed, 3_700, 61),
        (Closed, 3_900, 700),
        (Shown, 3_100, 700),
        (Shown, 3_700, 700),
    ] {
        let mut r = dark();
        r.timings.tooltip_reshow_ms = Some(500);
        r.timings.tooltip_reshow_delay_ms = Some(61);
        r.timings.tooltip_linger_ms = Some(300);
        r.timings.tooltip_reshow_from = Some(from);
        let mut clock = Clock::new(controls(&r, &["One", "Two"])?)?;
        clock.at(0, on(0));
        clock.at(700, on(0));
        assert_eq!(clock.panels().len(), 1);
        clock.at(3_000, AWAY);
        if hovered > 3_300 {
            clock.at(3_300, AWAY);
        }
        clock.at(hovered, on(1));
        let over_second = |panels: Vec<Rectangle>| {
            let second = CORNER.x + CONTROL.width + BETWEEN / 2.0;
            panels.iter().any(|panel| panel.x > second)
        };
        let what = format!("{from:?}, on the second at {hovered}");
        clock.at(hovered + delay - 1, on(1));
        assert!(!over_second(clock.panels()), "{what}: early");
        clock.at(hovered + delay, on(1));
        assert!(over_second(clock.panels()), "{what}: not after {delay} ms");
    }
    Ok(())
}

/// A control taken out of the view closes its tooltip then: one the pointer
/// reaches long after waits the whole delay. Left standing, it gave every
/// later one the short delay.
#[test]
fn a_control_taken_away_closes_its_tooltip() -> TestResult {
    let mut r = dark();
    r.timings.tooltip_reshow_ms = Some(500);
    r.timings.tooltip_reshow_delay_ms = Some(61);
    r.timings.tooltip_reshow_from = Some(TooltipReshowFrom::Closed);
    let mut clock = Clock::new(controls(&r, &["One"])?)?;
    clock.at(0, on(0));
    clock.at(700, on(0));
    assert_eq!(clock.panels().len(), 1);
    // The closing has the time of the machine's clock, an hour before the
    // next frame's.
    clock.window.rebuild(Space::new().into());
    assert_eq!(SHOWINGS.get().standing, None, "it stands still");
    clock.window.rebuild(controls(&r, &["Two"])?);
    let hour = 3_600_000;
    clock.at(hour, on(0));
    clock.at(hour + 699, on(0));
    assert_eq!(clock.panels(), [], "after the short delay");
    clock.at(hour + 700, on(0));
    assert_eq!(clock.panels().len(), 1, "not after the whole");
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

/// The pointer that comes to a second control just inside the window of the
/// first tooltip takes that one's place, though the second shows after the
/// window's end.
#[test]
fn one_tip_stands_at_the_window_s_end() -> TestResult {
    let mut clock = Clock::new(controls(&dark(), &["One", "Two"])?)?;
    let t0 = 700;
    clock.at(0, on(0));
    clock.at(t0, on(0));
    let first = clock.panels();
    assert_eq!(first.len(), 1);
    clock.at(t0 + 1_900, on(0));
    clock.at(t0 + 1_990, on(1));
    clock.at(t0 + 2_010, on(1));
    let second = clock.panels();
    assert_eq!(second.len(), 1, "two stand together: {second:?}");
    assert_ne!(second, first);
    Ok(())
}

/// Under Adwaita, and where the theme states nothing of a tooltip, it keeps
/// the times stated: shown after its delay, hidden at once by a press and
/// after its lingering, gone with the end of its exit.
#[test]
fn it_shows_and_hides_under_each_theme() -> TestResult {
    let mut unstated = dark();
    unstated.timings = native_theme::UiTimings::default();
    unstated.tooltip.panel = native_theme::PartStyle::default();
    unstated.tooltip.text = native_theme::TextStyle::default();
    unstated.tooltip.exit_transition = None;
    let adwaita = Model::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    for (name, r) in [
        ("kde-breeze", dark()),
        ("adwaita", adwaita),
        ("unstated", unstated),
    ] {
        let times = Times::of(&r, "Tip");
        let wait = |time: Duration| u64::try_from(time.as_millis());
        let (show, linger) = (wait(times.show)?, wait(times.linger)?);
        let exit = r.tooltip.exit_transition.map_or(Duration::ZERO, |exit| {
            Duration::from_millis(u64::from(exit.duration_ms))
        });
        let exit = wait(exit)?;

        let mut clock = Clock::new(controls(&r, &["Tip"])?)?;
        clock.at(0, on(0));
        if show > 0 {
            clock.at(show - 1, on(0));
            assert_eq!(clock.panels(), [], "{name}: before {show} ms");
        }
        clock.at(show, on(0));
        assert_eq!(clock.panels().len(), 1, "{name}: not at {show} ms");
        clock.at(show + 1_000, on(0));
        clock.at(show + 2_000, AWAY);
        clock.at(show + 2_000 + linger, AWAY);
        clock.at(show + 2_000 + linger + exit, AWAY);
        assert_eq!(clock.panels(), [], "{name}: still there");

        let again = show + 10_000;
        clock.at(again, on(0));
        clock.at(again + show, on(0));
        clock.at(again + show + 1_000, on(0));
        assert_eq!(clock.panels().len(), 1, "{name}: not again");
        let _ = clock.window.event(press.clone(), on(0));
        clock.at(again + show + 1_100, on(0));
        clock.at(again + show + 1_100 + exit, on(0));
        assert_eq!(clock.panels(), [], "{name}: there after a press");
    }
    Ok(())
}

/// In a view that is scrolled the tooltip stands below where its control is
/// seen.
#[test]
fn it_stands_below_a_scrolled_control() -> TestResult {
    let r = dark();
    let tall = iced_widget::column![
        controls(&r, &["Tip"])?,
        Space::new().width(10.0).height(600.0)
    ];
    let view: El<'_> = iced_widget::scrollable(tall)
        .id("view")
        .width(iced_core::Length::Fill)
        .height(iced_core::Length::Fill)
        .into();
    let mut clock = Clock::new(view)?;
    let offset = widget::operation::scrollable::AbsoluteOffset {
        x: None,
        y: Some(40.0),
    };
    let mut scroll = widget::operation::scrollable::scroll_to::<()>("view".into(), offset);
    clock.window.operate(&mut scroll);
    let seen = Point::new(
        CORNER.x + CONTROL.width / 2.0,
        CORNER.y - 40.0 + CONTROL.height / 2.0,
    );
    let on_it = mouse::Cursor::Available(seen);
    clock.at(0, on_it);
    clock.at(700, on_it);
    clock.at(1_000, on_it);
    let panels = clock.panels();
    let [panel] = panels.as_slice() else {
        return Err(format!("one tooltip, not {panels:?}").into());
    };
    assert_eq!(panel.y, CORNER.y - 40.0 + CONTROL.height);
    assert!((panel.center_x() - seen.x).abs() <= 1.0, "{panel:?}");
    Ok(())
}

/// At `FollowCursor` the tooltip goes with the pointer, above it, at each
/// move and not only at the next frame.
#[test]
fn it_follows_the_pointer() -> TestResult {
    let r = dark();
    let control = Space::new().width(200.0).height(100.0);
    let tip = Tooltip::new(&r, control, "Tip", Position::FollowCursor)?.id("tip");
    let mut clock = Clock::new(container(tip).padding(50.0).into())?;
    let at = |x, y| mouse::Cursor::Available(Point::new(x, y));
    clock.at(0, at(100.0, 100.0));
    clock.at(700, at(100.0, 100.0));
    clock.at(1_000, at(100.0, 100.0));
    for (x, y) in [(100.0, 100.0), (130.0, 90.0), (180.0, 140.0)] {
        let position = Point::new(x, y);
        let moved = Event::Mouse(mouse::Event::CursorMoved { position });
        if clock.window.event(moved, at(x, y)).layout_invalid {
            clock.window.relayout();
        }
        let panels = clock.panels();
        let [panel] = panels.as_slice() else {
            return Err(format!("one tooltip, not {panels:?}").into());
        };
        assert_eq!(panel.position(), Point::new(x, y - panel.height));
    }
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

/// Of two controls with a tooltip, one inside the other, the one under the
/// pointer shows its own: the inner one's on the inner one, the outer one's
/// on the rest of it. Never two at once, whether the next comes while the
/// last lingers, while it fades or after the window's end.
#[test]
fn the_inner_of_two_tooltips_shows_alone() -> TestResult {
    const WIDE: Size = Size::new(200.0, 60.0);
    let r = dark();
    let inner = Space::new().width(CONTROL.width).height(CONTROL.height);
    let inner = Tooltip::new(&r, inner, "In", Position::Bottom)?.id("tip");
    let outer = container(inner).width(WIDE.width).height(WIDE.height);
    let outer = Tooltip::new(&r, outer, "The outer one's", Position::Bottom)?.id("tip");
    let view = container(outer).padding(iced_core::Padding {
        top: CORNER.y,
        left: CORNER.x,
        ..iced_core::Padding::ZERO
    });
    let mut clock = Clock::new(view.into())?;
    let beside = mouse::Cursor::Available(Point::new(
        CORNER.x + WIDE.width - 10.0,
        CORNER.y + WIDE.height - 10.0,
    ));
    // Below the one's lower edge or the other's.
    let of_inner = CORNER.y + CONTROL.height;
    let of_outer = CORNER.y + WIDE.height;
    for (from, until, cursor, shown) in [
        // After the whole delay.
        (0, 700, on(0), None),
        (700, 1_500, on(0), Some(of_inner)),
        // Within the window, while the inner one's lingers.
        (1_500, 1_520, beside, Some(of_inner)),
        (1_520, 4_000, beside, Some(of_outer)),
        // After it: the outer one's lingers, fades and is gone as the inner
        // one's comes.
        (4_000, 4_700, on(0), Some(of_outer)),
        (4_700, 5_500, on(0), Some(of_inner)),
        // Away from both and back on the outer one.
        (5_500, 6_400, AWAY, Some(of_inner)),
        (6_400, 8_000, AWAY, None),
        (8_000, 8_700, beside, None),
        (8_700, 9_000, beside, Some(of_outer)),
    ] {
        for ms in (from..until).step_by(10) {
            clock.at(ms, cursor);
            let tops: Vec<_> = clock.panels().iter().map(|panel| panel.y).collect();
            assert_eq!(tops, Vec::from_iter(shown), "{ms} ms");
        }
    }
    Ok(())
}

/// Where the theme states no dismissal a press, a key, the wheel and the
/// window's loss of the focus hide the tooltip, which fades, and reach the
/// window; it stays away while the pointer rests on the control, and comes
/// again once the pointer has left and come back.
#[test]
fn a_press_hides_it_at_once() -> TestResult {
    let mut r = dark();
    r.tooltip.dismissal = None;
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let wheel = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
    });
    let key = key_event(keyboard::Key::Named(key::Named::Shift), None, false);
    let unfocused = Event::Window(window::Event::Unfocused);
    for (what, event) in [
        ("a press", press),
        ("the wheel", wheel),
        ("a key", key),
        ("the window's loss of the focus", unfocused),
    ] {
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
