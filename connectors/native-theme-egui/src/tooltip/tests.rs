//! The 0.8.3 spec's E3 tests of the tooltip: its frame and its times, on a clock set by hand.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use native_theme::{Preset, ResolvedTheme, Theme as NtTheme, ThemeContext};

use super::native_tooltip;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// kde-breeze light, installed; and its resolved theme.
fn kde() -> Result<(egui::Context, ResolvedTheme), Box<dyn std::error::Error>> {
    let ctx = egui::Context::default();
    crate::install_tests::preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    let r = NtTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    Ok((ctx, r))
}

/// `ms` in seconds.
fn s(ms: Option<u32>) -> f64 {
    f64::from(ms.expect("kde-breeze states the time")) / 1000.0
}

/// Where the test's widgets stand.
struct Widgets {
    a: egui::Rect,
    /// The first widget's id, where it was drawn.
    a_id: Option<egui::Id>,
    b: egui::Rect,
    /// Whether each one's tooltip showed in the pass.
    shown: [bool; 2],
    /// The fills of the rectangles the pass painted.
    fills: Vec<egui::Color32>,
}

/// The fills of the rectangles among `shapes`, each `Shape::Vec` opened.
fn fills(shapes: &[egui::epaint::ClippedShape]) -> Vec<egui::Color32> {
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::Color32>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
            egui::Shape::Rect(rect) => out.push(rect.fill),
            _ => {}
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|s| walk(&s.shape, &mut out));
    out
}

/// The text of the second widget's tooltip, where it is drawn with `on_native_hover_text`.
type Text<'a> = Option<&'a str>;

/// One pass at `time`, the pointer moved to `pos` and pressed there where `press`: two buttons
/// side by side, each with a tooltip, the second's `text` where given, else both
/// `native_tooltip`'s.
fn pass(
    ctx: &egui::Context,
    time: f64,
    pos: Option<egui::Pos2>,
    press: bool,
    text: Text<'_>,
) -> Widgets {
    pass_drawn(ctx, time, pos, press, text, true).0
}

/// [`pass`], the first widget drawn only where `first`; and the pass's repaint delay.
fn pass_drawn(
    ctx: &egui::Context,
    time: f64,
    pos: Option<egui::Pos2>,
    press: bool,
    text: Text<'_>,
    first: bool,
) -> (Widgets, std::time::Duration) {
    let mut events = Vec::new();
    if let Some(pos) = pos {
        events.push(egui::Event::PointerMoved(pos));
        if press {
            for pressed in [true, false] {
                events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            }
        }
    }
    run(ctx, time, events, text, first)
}

/// [`pass_drawn`] with `events` as they are.
fn run(
    ctx: &egui::Context,
    time: f64,
    events: Vec<egui::Event>,
    text: Text<'_>,
    first: bool,
) -> (Widgets, std::time::Duration) {
    let input = egui::RawInput {
        time: Some(time),
        events,
        focused: true,
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(800.0, 600.0),
        )),
        ..Default::default()
    };
    let mut got = Widgets {
        a: egui::Rect::NOTHING,
        a_id: None,
        b: egui::Rect::NOTHING,
        shown: [false; 2],
        fills: Vec::new(),
    };
    let mut out = ctx.run_ui(input, |ui| {
        ui.horizontal(|ui| {
            if first {
                let a = ui.button("First");
                got.a = a.rect;
                got.a_id = Some(a.id);
                got.shown[0] = native_tooltip(&a)
                    .show(|ui| ui.label("First tip"))
                    .is_some();
            }
            ui.add_space(40.0);
            let b = ui.button("Second");
            got.b = b.rect;
            got.shown[1] = match text {
                Some(text) => super::hover_text(&b, text.into()).is_some(),
                None => native_tooltip(&b)
                    .show(|ui| ui.label("Second tip"))
                    .is_some(),
            };
        });
    });
    out.textures_delta.clear();
    got.fills = fills(&out.shapes);
    let repaint = out
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .map_or(std::time::Duration::MAX, |v| v.repaint_delay);
    (got, repaint)
}

/// The pointer on a widget and still from `from` on: passes every millisecond up to `until`,
/// returning the first instant its tooltip showed.
fn first_shown(
    ctx: &egui::Context,
    on: impl Fn(&Widgets) -> egui::Pos2,
    which: usize,
    (from, until): (f64, f64),
    text: Text<'_>,
) -> Option<f64> {
    let w = pass(ctx, from, None, false, text);
    let _ = pass(ctx, from, Some(on(&w)), false, text);
    let mut t = from;
    while t < until {
        t += 0.001;
        if pass(ctx, t, None, false, text).shown[which] {
            return Some(t);
        }
    }
    None
}

/// The tooltip is drawn in `tooltip.panel`'s fill.
#[test]
fn the_tooltip_is_framed_as_stated() -> TestResult {
    let (ctx, r) = kde()?;
    let fill = crate::fill_of(&r.tooltip.panel, "tooltip.panel.fill")?.ok_or("no fill")?;
    let at = first_shown(&ctx, |w| w.a.center(), 0, (0.0, 2.0), None).ok_or("never shown")?;
    // its fade in over
    let w = pass(&ctx, at + 1.0, None, false, None);
    assert!(w.shown[0], "open");
    assert!(
        w.fills.contains(&fill),
        "no shape in {fill:?}: {:?}",
        w.fills
    );
    Ok(())
}

/// The first tooltip waits `tooltip_show_ms`; the next, within `tooltip_reshow_ms` of the moment
/// the first showed, `tooltip_reshow_delay_ms` after the pointer's last movement, opening in the
/// pass after the one that closes the first; after that window, `tooltip_show_ms` again
/// (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K82, K98).
#[test]
fn the_next_tooltip_waits_the_reshow_delay_within_the_window() -> TestResult {
    let (ctx, r) = kde()?;
    let t = &r.timings;
    let (show, reshow, delay) = (
        s(t.tooltip_show_ms),
        s(t.tooltip_reshow_ms),
        s(t.tooltip_reshow_delay_ms),
    );
    let first = first_shown(&ctx, |w| w.a.center(), 0, (0.0, 2.0 * show), None)
        .ok_or("the first never showed")?;
    assert!(
        (first - show).abs() < 0.0015,
        "the first at {first}, not {show}"
    );
    // to the second: at its delay less a millisecond still closed, then asking, open after
    let moved = first + 0.1;
    let w = pass(&ctx, moved, None, false, None);
    let _ = pass(&ctx, moved, Some(w.b.center()), false, None);
    assert!(
        !pass(&ctx, moved + delay - 0.001, None, false, None).shown[1],
        "before the delay"
    );
    assert_eq!(
        pass(&ctx, moved + delay, None, false, None).shown,
        [true, false],
        "at the delay the first still lingers, the second asking"
    );
    assert_eq!(
        pass(&ctx, moved + delay + 0.001, None, false, None).shown,
        [false, true],
        "in the pass after"
    );
    // after the window: the whole show time
    let second = moved + delay + 0.001;
    let away = second + reshow + 0.5;
    let w = pass(&ctx, away, Some(egui::pos2(700.0, 500.0)), false, None);
    let back = away + 1.0;
    let _ = pass(&ctx, back, Some(w.a.center()), false, None);
    assert!(
        !pass(&ctx, back + show - 0.001, None, false, None).shown[0],
        "before the show time"
    );
    assert!(
        pass(&ctx, back + show, None, false, None).shown[0],
        "at the show time"
    );
    Ok(())
}

/// The tooltip of a widget that is drawn no more closes: the next widget's opens after its own
/// wait, and no pass asks for another at once once it is open.
#[test]
fn a_widget_drawn_no_more_leaves_the_next_tooltip_free() -> TestResult {
    let (ctx, r) = kde()?;
    let t = &r.timings;
    let (show, reshow, delay) = (
        s(t.tooltip_show_ms),
        s(t.tooltip_reshow_ms),
        s(t.tooltip_reshow_delay_ms),
    );
    let first = first_shown(&ctx, |w| w.a.center(), 0, (0.0, 2.0 * show), None)
        .ok_or("the first never showed")?;
    // the first widget goes; the pointer comes to rest on the second, within the reshow window
    let gone = first + 0.1;
    let (w, _) = pass_drawn(&ctx, gone, None, false, None, false);
    let _ = pass_drawn(&ctx, gone, Some(w.b.center()), false, None, false);
    let mut t = gone;
    let mut opened = None;
    while t < gone + 2.0 * show {
        t += 0.001;
        let (w, _) = pass_drawn(&ctx, t, None, false, None, false);
        if w.shown[1] {
            opened = Some(t);
            break;
        }
    }
    let opened = opened.ok_or("the second never showed")?;
    assert!(delay < reshow);
    assert!(
        opened - gone <= delay + 0.0025,
        "the second at {} after the move, not its {delay}",
        opened - gone
    );
    // egui's own animations end in the first pass after the jump of the clock
    let _ = pass_drawn(&ctx, opened + 0.5, None, false, None, false);
    let (w, repaint) = pass_drawn(&ctx, opened + 0.6, None, false, None, false);
    assert!(w.shown[1], "still open");
    assert_ne!(repaint, std::time::Duration::ZERO, "no pass asked at once");
    Ok(())
}

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

/// The first instant at or after `from`, by milliseconds up to `until`, the widget `which`'s
/// tooltip showed with the pointer still.
fn shows_at(ctx: &egui::Context, which: usize, (from, until): (f64, f64)) -> Option<f64> {
    let mut t = from;
    while t < until {
        t += 0.001;
        if pass(ctx, t, None, false, None).shown[which] {
            return Some(t);
        }
    }
    None
}

/// A key ends the window the next tooltip comes sooner in (K98): after one, the next waits the
/// whole `tooltip_show_ms`.
#[test]
fn a_key_ends_the_reshow_window() -> TestResult {
    let (ctx, r) = kde()?;
    let t = &r.timings;
    let (show, delay) = (s(t.tooltip_show_ms), s(t.tooltip_reshow_delay_ms));
    let first = first_shown(&ctx, |w| w.a.center(), 0, (0.0, 2.0 * show), None)
        .ok_or("the first never showed")?;
    let _ = run(&ctx, first + 0.05, vec![key(egui::Key::A)], None, true);
    let moved = first + 0.1;
    let w = pass(&ctx, moved, None, false, None);
    let _ = pass(&ctx, moved, Some(w.b.center()), false, None);
    let second = shows_at(&ctx, 1, (moved, moved + 2.0 * show)).ok_or("never shown")?;
    assert!(
        second - moved > delay + 0.01,
        "the second at {}, the reshow delay {delay}",
        second - moved
    );
    assert!(
        (second - moved - show).abs() <= 0.0025,
        "the second at {}, not the show time {show}",
        second - moved
    );
    Ok(())
}

/// The wheel and a change of focus close an open tooltip at once (K98).
#[test]
fn the_wheel_and_a_focus_change_close_the_tooltip() -> TestResult {
    let (_, r) = kde()?;
    let show = s(r.timings.tooltip_show_ms);
    let wheel = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -10.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    };
    for (case, event) in [("wheel", wheel), ("focus", key(egui::Key::Tab))] {
        let (ctx, _) = kde()?;
        let first =
            first_shown(&ctx, |w| w.a.center(), 0, (0.0, 2.0 * show), None).ok_or("never shown")?;
        assert!(
            pass(&ctx, first + 0.01, None, false, None).shown[0],
            "{case}"
        );
        let (w, _) = run(&ctx, first + 0.02, vec![event], None, true);
        let focused = ctx.memory(|m| m.focused());
        if case == "focus" {
            assert!(
                focused.is_some() && focused == w.a_id,
                "Tab focuses the first"
            );
        }
        assert!(!w.shown[0], "{case}: closed");
        assert!(
            !pass(&ctx, first + 0.5, None, false, None).shown[0],
            "{case}"
        );
    }
    Ok(())
}

/// A tooltip closed by its time stays closed while the pointer rests on its widget, and opens
/// again after the pointer has left and come back.
#[test]
fn a_tooltip_closed_by_time_stays_closed_until_the_pointer_leaves() -> TestResult {
    let (ctx, r) = kde()?;
    let (show, hide) = (s(r.timings.tooltip_show_ms), s(r.timings.tooltip_hide_ms));
    let first =
        first_shown(&ctx, |w| w.a.center(), 0, (0.0, 2.0 * show), None).ok_or("never shown")?;
    assert!(
        !pass(&ctx, first + hide + 0.01, None, false, None).shown[0],
        "closed"
    );
    assert!(
        !pass(&ctx, first + hide + 5.0, None, false, None).shown[0],
        "still closed"
    );
    let away = first + hide + 6.0;
    let _ = pass(&ctx, away, Some(egui::pos2(700.0, 500.0)), false, None);
    let back = away + 1.0;
    let again = first_shown(&ctx, |w| w.a.center(), 0, (back, back + 2.0 * show), None);
    assert!(again.is_some(), "open again after leaving");
    Ok(())
}

/// `on_native_hover_text` describes its widget for a screen reader, as egui's `on_hover_text`
/// does: the text is the description, and the name of a widget that has none.
#[test]
fn the_hover_text_describes_the_widget() -> TestResult {
    let (ctx, _) = kde()?;
    ctx.enable_accesskit();
    let mut ids = (egui::Id::NULL, egui::Id::NULL);
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        let named = ui.button("Save");
        let _ = super::hover_text(&named, "Writes the file".into());
        let bare = ui.add(egui::Button::new(""));
        let _ = super::hover_text(&bare, "Open".into());
        ids = (named.id, bare.id);
    });
    out.textures_delta.clear();
    let update = out
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("no accesskit update")?;
    let node = |id: egui::Id| {
        update
            .nodes
            .iter()
            .find(|(n, _)| *n == id.accesskit_id())
            .map(|(_, node)| node.clone())
            .ok_or("no node")
    };
    let named = node(ids.0)?;
    assert_eq!(named.label(), Some("Save"));
    assert_eq!(named.description(), Some("Writes the file"));
    let bare = node(ids.1)?;
    assert_eq!(bare.label(), Some("Open"));
    assert_eq!(bare.description(), Some("Open"));
    Ok(())
}

/// A tooltip the pointer left stays `tooltip_linger_ms` (K98), and a click closes it at once.
#[test]
fn a_left_tooltip_lingers_and_a_click_closes_it() -> TestResult {
    let (ctx, r) = kde()?;
    let (show, linger) = (s(r.timings.tooltip_show_ms), s(r.timings.tooltip_linger_ms));
    let first =
        first_shown(&ctx, |w| w.a.center(), 0, (0.0, 2.0 * show), None).ok_or("never shown")?;
    let left = first + 0.1;
    let _ = pass(&ctx, left, Some(egui::pos2(700.0, 500.0)), false, None);
    assert!(
        pass(&ctx, left + linger - 0.001, None, false, None).shown[0],
        "lingering"
    );
    assert!(
        !pass(&ctx, left + linger, None, false, None).shown[0],
        "gone"
    );
    // again, closed by a click away from it
    let again = left + linger + 5.0;
    let first = first_shown(&ctx, |w| w.a.center(), 0, (again, again + 2.0 * show), None)
        .ok_or("never shown again")?;
    let _ = pass(
        &ctx,
        first + 0.1,
        Some(egui::pos2(700.0, 500.0)),
        false,
        None,
    );
    assert!(
        pass(&ctx, first + 0.11, None, false, None).shown[0],
        "lingering"
    );
    assert!(
        !pass(
            &ctx,
            first + 0.12,
            Some(egui::pos2(700.0, 500.0)),
            true,
            None
        )
        .shown[0],
        "a click closes it"
    );
    Ok(())
}

/// A tooltip stays `tooltip_hide_ms`, longer by `tooltip_hide_per_char` for each character of a
/// text beyond its first ones: 18 s for 300 characters, 10 s for 100 under kde-breeze (K82).
#[test]
fn a_long_text_stays_longer() -> TestResult {
    let (_, r) = kde()?;
    let (show, hide) = (s(r.timings.tooltip_show_ms), s(r.timings.tooltip_hide_ms));
    let per = r
        .timings
        .tooltip_hide_per_char
        .ok_or("no time a character")?;
    for n in [300_u32, 100] {
        let (ctx, _) = kde()?;
        let text = "x".repeat(n as usize);
        let stays = hide + f64::from(per.ms * n.saturating_sub(per.after_chars)) / 1000.0;
        let first = first_shown(&ctx, |w| w.b.center(), 1, (0.0, 2.0 * show), Some(&text))
            .ok_or("never shown")?;
        assert!(
            pass(&ctx, first + stays - 0.01, None, false, Some(&text)).shown[1],
            "{n}: before"
        );
        assert!(
            !pass(&ctx, first + stays + 0.01, None, false, Some(&text)).shown[1],
            "{n}: after"
        );
    }
    assert_eq!(
        [
            hide + f64::from(per.ms * (300 - per.after_chars)) / 1000.0,
            hide
        ],
        [18.0, 10.0],
        "kde-breeze's"
    );
    Ok(())
}
