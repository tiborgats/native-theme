//! The 0.8.3 spec's E3 tests of the tooltip: its frame and its times, on a clock set by hand.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use native_theme::{Preset, ResolvedTheme, Theme as NtTheme, ThemeContext, TooltipReshowFrom};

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

/// The text stands in `tooltip.panel`'s padding and inside its line: kde-breeze's 3 and 4 and a
/// line of 1, so 4 above and below it and 5 beside it.
#[test]
fn the_text_stands_in_the_padding_and_the_line() -> TestResult {
    let (ctx, r) = kde()?;
    let show = s(r.timings.tooltip_show_ms);
    let mut on = egui::Pos2::ZERO;
    let mut places = None;
    for (time, moves) in [(0.0, false), (0.1, true), (0.2, false)]
        .into_iter()
        .chain((1..=4).map(|n| (0.2 + show + f64::from(n), false)))
    {
        let events = if moves {
            vec![egui::Event::PointerMoved(on)]
        } else {
            vec![]
        };
        let input = egui::RawInput {
            time: Some(time),
            events,
            focused: true,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let button = ui.button("First");
            on = button.rect.center();
            places = native_tooltip(&button)
                .show(|ui| ui.label("A tip").rect)
                .map(|tip| (tip.response.rect, tip.inner));
        });
        out.textures_delta.clear();
    }
    let (tip, text) = places.ok_or("never shown")?;
    let sides = [
        text.top() - tip.top(),
        tip.bottom() - text.bottom(),
        text.left() - tip.left(),
        tip.right() - text.right(),
    ];
    for (side, want) in sides.into_iter().zip([4.0, 4.0, 5.0, 5.0]) {
        assert!((side - want).abs() < 0.01, "{sides:?}");
    }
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

/// A context whose theme shows a tooltip after 700 ms and the next one after `delay_ms` within
/// 500 ms counted `from` the last one's showing or its closing, each gone with the pointer.
fn counting(
    from: TooltipReshowFrom,
    delay_ms: u32,
) -> Result<egui::Context, Box<dyn std::error::Error>> {
    let theme = NtTheme::preset(Preset::KdeBreeze).with_transform(move |r| {
        r.timings.tooltip_show_ms = Some(700);
        r.timings.tooltip_reshow_ms = Some(500);
        r.timings.tooltip_reshow_delay_ms = Some(delay_ms);
        r.timings.tooltip_linger_ms = Some(0);
        r.timings.tooltip_hide_ms = Some(10_000);
        r.timings.tooltip_reshow_from = Some(from);
    });
    let ctx = egui::Context::default();
    crate::install_tests::theme_atlas(&theme)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    Ok(ctx)
}

/// Where `timings.tooltip_reshow_from` is `Closed` (GNOME's, gnome-rows.md GN-92.12) the window
/// counts from the last tooltip's closing, however long it stood: one the pointer comes to
/// within it waits the short delay, also where that ends after the window, and one later the
/// whole `tooltip_show_ms`; counted from the showing the first would wait that too.
#[test]
fn the_short_delay_counts_from_the_closing() -> TestResult {
    for (from, delay_ms, late) in [
        (TooltipReshowFrom::Closed, 61, false),
        (TooltipReshowFrom::Closed, 61, true),
        (TooltipReshowFrom::Closed, 600, false),
        (TooltipReshowFrom::Shown, 61, false),
    ] {
        let ctx = counting(from, delay_ms)?;
        let first = first_shown(&ctx, |w| w.a.center(), 0, (0.0, 2.0), None)
            .ok_or("the first never showed")?;
        // it stands four times the window, then the pointer leaves
        let left = first + 2.0;
        let w = pass(&ctx, left - 0.01, None, false, None);
        assert!(w.shown[0], "{from:?}: it stands");
        let _ = pass(&ctx, left, Some(egui::pos2(700.0, 500.0)), false, None);
        let _ = pass(&ctx, left + 0.01, None, false, None);
        let moved = left + if late { 0.6 } else { 0.3 };
        let _ = pass(&ctx, moved, Some(w.b.center()), false, None);
        let second = shows_at(&ctx, 1, (moved, moved + 2.0)).ok_or("never shown")?;
        let want = if from == TooltipReshowFrom::Closed && !late {
            f64::from(delay_ms) / 1000.0
        } else {
            0.7
        };
        assert!(
            (second - moved - want).abs() <= 0.0025,
            "{from:?}, {delay_ms}, late {late}: the second after {}, not {want}",
            second - moved
        );
    }
    Ok(())
}

/// A page's control has no tooltip while a popup is open from the page, one egui does not keep
/// open itself too (`Popup::open`, the date picker's calendar), though a tooltip in the popup
/// closed just now; once the popup is gone it has one after the short delay. With the popups of
/// egui's memory asked about alone, its tooltip showed beside the open popup.
#[test]
fn an_open_popup_keeps_the_page_s_tooltips_away() -> TestResult {
    for stays in [true, false] {
        let ctx = counting(TooltipReshowFrom::Closed, 61)?;
        let pass = |time: f64, events: Vec<egui::Event>, open: bool| {
            let mut shown = [false; 2];
            let mut at = [egui::Pos2::ZERO; 2];
            scene(&ctx, (time, true), events, |ui| {
                let tip =
                    |r: &egui::Response| native_tooltip(r).show(|ui| ui.label("tip")).is_some();
                let page = ui.button("Page");
                at[0] = page.rect.center();
                shown[0] = tip(&page);
                let place = egui::pos2(300.0, 300.0);
                let id = egui::Id::unique("calendar");
                let _ = egui::Popup::new(id, ui.ctx().clone(), place, ui.layer_id())
                    .open(open)
                    .show(|ui| {
                        let month = ui.button("Month");
                        at[1] = month.rect.center();
                        shown[1] = tip(&month);
                    });
            });
            (shown, at)
        };
        let _ = pass(0.0, vec![], true);
        let (_, at) = pass(0.01, vec![], true);
        let _ = pass(0.1, vec![egui::Event::PointerMoved(at[1])], true);
        let _ = pass(0.9, vec![], true);
        let (shown, at) = pass(1.0, vec![], true);
        assert_eq!(shown, [false, true], "the month's");
        assert!(!egui::Popup::is_any_open(&ctx), "not in egui's memory");
        let _ = pass(1.1, vec![egui::Event::PointerMoved(at[0])], stays);
        let mut opened = None;
        for ms in 1..2000_u32 {
            let time = 1.1 + f64::from(ms) / 1000.0;
            if pass(time, vec![], stays).0[0] {
                opened = Some(ms);
                break;
            }
        }
        if stays {
            assert_eq!(opened, None, "beside the open popup");
        } else {
            let opened = opened.ok_or("never shown")?;
            assert!((61..=63).contains(&opened), "after {opened} ms");
        }
    }
    Ok(())
}

/// Between two controls of a popup egui's memory keeps open the next tooltip comes after its short
/// delay, under windows-11, whose window of 200 ms ends before that delay of 400: refused for the
/// popup they stand in, it came after the whole 800.
#[test]
fn the_short_delay_holds_within_a_popup() -> TestResult {
    let ctx = egui::Context::default();
    crate::install_tests::preset_atlas(Preset::Windows11)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    let r = NtTheme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let (show, delay) = (
        s(r.timings.tooltip_show_ms),
        s(r.timings.tooltip_reshow_delay_ms),
    );
    let pass = |time: f64, events: Vec<egui::Event>, opens: bool| {
        let mut shown = [false; 2];
        let mut at = [egui::Pos2::ZERO; 2];
        scene(&ctx, (time, true), events, |ui| {
            let id = egui::Id::unique("menu");
            let place = egui::pos2(300.0, 300.0);
            let _ = egui::Popup::new(id, ui.ctx().clone(), place, ui.layer_id())
                .open_memory(opens.then_some(egui::SetOpenCommand::Bool(true)))
                .show(|ui| {
                    ui.horizontal(|ui| {
                        for (i, (at, shown)) in at.iter_mut().zip(&mut shown).enumerate() {
                            let button = ui.button(format!("Control {i}"));
                            *at = button.rect.center();
                            *shown = native_tooltip(&button).show(|ui| ui.label("tip")).is_some();
                        }
                    });
                });
        });
        (shown, at)
    };
    let _ = pass(0.0, vec![], true);
    let (_, at) = pass(0.01, vec![], false);
    let _ = pass(0.1, vec![egui::Event::PointerMoved(at[0])], false);
    let _ = pass(0.1 + show + 0.01, vec![], false);
    let moved = 0.1 + show + 0.1;
    let (shown, at) = pass(moved - 0.01, vec![], false);
    assert_eq!(shown, [true, false], "the first's");
    assert!(egui::Popup::is_any_open(&ctx), "in egui's memory");
    let _ = pass(moved, vec![egui::Event::PointerMoved(at[1])], false);
    let mut second = None;
    for ms in 1..2000_u32 {
        let time = moved + f64::from(ms) / 1000.0;
        if pass(time, vec![], false).0[1] {
            second = Some(time - moved);
            break;
        }
    }
    let second = second.ok_or("never shown")?;
    assert!(
        (second - delay).abs() <= 0.0025,
        "the second after {second}, not {delay}"
    );
    Ok(())
}

/// A tooltip whose control is no longer drawn closed when it was last asked for, not when the next
/// control asks: half a minute later the next one waits the whole time, where the old control
/// stands again beside it too, and its own tooltip does not come back; 300 ms later the short one.
#[test]
fn a_tooltip_closed_with_its_page_closed_then() -> TestResult {
    for (gap, again, want) in [
        (30.0, false, 0.7),
        (30.0, true, 0.7),
        (0.3, false, 0.061),
        (0.3, true, 0.061),
    ] {
        let ctx = counting(TooltipReshowFrom::Closed, 61)?;
        let first = first_shown(&ctx, |w| w.a.center(), 0, (0.0, 2.0), None)
            .ok_or("the first never showed")?;
        let away = egui::Event::PointerMoved(egui::pos2(700.0, 500.0));
        scene(&ctx, (first + 0.01, true), vec![away], |_| {});
        scene(&ctx, (first + 0.02, true), vec![], |_| {});
        let moved = first + gap;
        // egui's velocity counts the last 0.1 s: a pass within it would hold the wait back
        let (w, _) = pass_drawn(&ctx, moved - 0.2, None, false, None, again);
        assert_eq!(w.shown, [false; 2], "{gap}, {again}: none comes back");
        let _ = pass_drawn(&ctx, moved, Some(w.b.center()), false, None, again);
        let mut second = None;
        for ms in 1..2000_u32 {
            let time = moved + f64::from(ms) / 1000.0;
            if pass_drawn(&ctx, time, None, false, None, again).0.shown[1] {
                second = Some(time - moved);
                break;
            }
        }
        let second = second.ok_or("never shown")?;
        assert!(
            (second - want).abs() <= 0.0025,
            "{gap}, {again}: the second after {second}, not {want}"
        );
    }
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
        t = (t + 0.001).min(until);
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

/// A key while the tooltip still waits cancels it: none comes at its time nor later, until the
/// pointer moves, and then after the whole show time; an open one stays at a key (K1284, K930).
/// Where a key only ended the reshow window the tooltip would come at its time.
#[test]
fn a_key_cancels_a_waiting_tooltip_until_the_pointer_moves() -> TestResult {
    let (_, r) = kde()?;
    let show = s(r.timings.tooltip_show_ms);
    for (case, event) in [
        ("a letter", key(egui::Key::A)),
        ("Escape, consumed", key(egui::Key::Escape)),
        (
            "Shift alone",
            egui::Event::ModifiersChanged(egui::Modifiers::SHIFT),
        ),
        (
            "a letter egui has no key for",
            egui::Event::Text("ő".to_owned()),
        ),
        ("Ctrl+C", egui::Event::Copy),
    ] {
        let (ctx, _) = kde()?;
        ctx.on_begin_pass(
            "a shortcut of the application",
            std::sync::Arc::new(|ui: &mut egui::Ui| {
                let _ = ui
                    .ctx()
                    .input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            }),
        );
        let w = pass(&ctx, 0.0, None, false, None);
        let at = w.a.center();
        let _ = pass(&ctx, 0.0, Some(at), false, None);
        let _ = run(&ctx, 0.2, vec![event.clone()], None, true);
        let waited = 0.2 + 2.0 * show;
        assert_eq!(shows_at(&ctx, 0, (0.2, waited)), None, "{case}: cancelled");
        // egui's velocity counts the last 0.1 s: a pass within it would hold the wait back
        let moved = waited + 0.2;
        let to = at + egui::vec2(3.0, 0.0);
        let _ = pass(&ctx, moved, Some(to), false, None);
        let shown = shows_at(&ctx, 0, (moved, moved + 2.0 * show)).ok_or(case)?;
        assert!(
            (shown - moved - show).abs() <= 0.0025,
            "{case}: {} after the move, not {show}",
            shown - moved
        );
        let (w, _) = run(&ctx, shown + 0.01, vec![event], None, true);
        assert!(w.shown[0], "{case}: an open one stays");
    }
    Ok(())
}

/// Of a key and a move of the pointer in one pass the later one counts: a key before the move
/// leaves the wait the move starts, where the move is the pointer's first in the window too,
/// whose delta egui gives as zero: taken for none, no tooltip would come.
#[test]
fn a_move_after_the_key_in_one_pass_starts_the_wait() -> TestResult {
    let (_, r) = kde()?;
    let show = s(r.timings.tooltip_show_ms);
    for key_first in [true, false] {
        let (ctx, _) = kde()?;
        let w = pass(&ctx, 0.0, None, false, None);
        let mut events = vec![egui::Event::PointerMoved(w.a.center()), key(egui::Key::A)];
        if key_first {
            events.reverse();
        }
        let _ = run(&ctx, 0.0, events, None, true);
        let shown = shows_at(&ctx, 0, (0.0, 2.0 * show));
        assert_eq!(shown.is_some(), key_first);
    }
    Ok(())
}

/// Where the theme states no `tooltip.dismissal` (macos-tahoe) a key has no effect on a waiting
/// tooltip: it comes at its time.
#[test]
fn under_none_a_key_leaves_a_waiting_tooltip() -> TestResult {
    let ctx = egui::Context::default();
    crate::install_tests::preset_atlas(Preset::MacosTahoe)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    let r = NtTheme::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
    assert_eq!(r.tooltip.dismissal, None);
    let show = f64::from(
        r.timings
            .tooltip_show_ms
            .ok_or("macos-tahoe states no show time")?,
    ) / 1000.0;
    let w = pass(&ctx, 0.0, None, false, None);
    let _ = pass(&ctx, 0.0, Some(w.a.center()), false, None);
    let _ = run(&ctx, show / 2.0, vec![key(egui::Key::A)], None, true);
    let shown = shows_at(&ctx, 0, (show / 2.0, 2.0 * show)).ok_or("never shown")?;
    assert!((shown - show).abs() <= 0.0025, "at {shown}, not {show}");
    Ok(())
}

/// A step of the wheel by `y` points.
fn wheel(y: f32) -> egui::Event {
    egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, y),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    }
}

/// A click of `button` at `pos`.
fn click(pos: egui::Pos2, button: egui::PointerButton) -> Vec<egui::Event> {
    [true, false]
        .map(|pressed| egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        })
        .to_vec()
}

/// A context whose theme states `rule`, or no `tooltip.dismissal`, and GNOME's times: a tooltip
/// after 700 ms, the next one after 61 within 500 ms of the last one's closing, each gone with
/// the pointer.
fn ruled(rule: Option<&str>) -> Result<egui::Context, Box<dyn std::error::Error>> {
    let stated = rule.map_or(String::new(), |rule| {
        format!("[widgets.tooltip]\ndismissal = \"{rule}\"\n")
    });
    let patch = native_theme::ThemePatch::from_toml(&stated)?;
    let theme = NtTheme::preset(Preset::Material3)
        .with_patch(patch)
        .with_transform(|r| {
            r.timings.tooltip_show_ms = Some(700);
            r.timings.tooltip_reshow_ms = Some(500);
            r.timings.tooltip_reshow_delay_ms = Some(61);
            r.timings.tooltip_linger_ms = Some(0);
            r.timings.tooltip_reshow_from = Some(TooltipReshowFrom::Closed);
        });
    let ctx = egui::Context::default();
    crate::install_tests::theme_atlas(&theme)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    Ok(ctx)
}

/// The first widget's tooltip open under `rule`, and a second later `events`, which are given the
/// widget's centre: the context, the events' pass and its time.
fn open_then(
    rule: Option<&str>,
    events: impl Fn(egui::Pos2) -> Vec<egui::Event>,
) -> Result<(egui::Context, Widgets, f64), Box<dyn std::error::Error>> {
    let ctx = ruled(rule)?;
    let at = first_shown(&ctx, |w| w.a.center(), 0, (0.0, 2.0), None).ok_or("never shown")? + 1.0;
    let w = pass(&ctx, at - 0.01, None, false, None);
    assert!(w.shown[0], "the premise");
    let (w, _) = run(&ctx, at, events(w.a.center()), None, true);
    Ok((ctx, w, at))
}

/// Events at a place, and what they are.
type Act = (&'static str, fn(egui::Pos2) -> Vec<egui::Event>);

const PRIMARY: Act = ("a click", |at| click(at, egui::PointerButton::Primary));
const SECONDARY: Act = ("a right click", |at| {
    click(at, egui::PointerButton::Secondary)
});
const WHEEL: Act = ("the wheel", |_| vec![wheel(-10.0)]);
const LETTER: Act = ("a letter", |_| vec![key(egui::Key::A)]);
const SHIFT: Act = ("Shift alone", |_| {
    vec![egui::Event::ModifiersChanged(egui::Modifiers::SHIFT)]
});
const LEFT: Act = ("the window left", |_| {
    vec![egui::Event::WindowFocused(false)]
});

/// Under `GtkTooltip` a click of either button, a key and the wheel close the tooltip; at rest it
/// stays away, and a movement on the same widget brings it back, after the short delay within
/// 500 ms of the closing and the whole one later (GN-92.19, GN-92.20). The window's loss of the
/// focus closes nothing (GN-92.21).
#[test]
fn gtk_s_tooltip_comes_back_at_the_next_movement() -> TestResult {
    for (what, events) in [PRIMARY, SECONDARY, WHEEL, LETTER, SHIFT] {
        for (later, delay) in [(0.2, 0.061), (0.8, 0.7)] {
            let (ctx, w, at) = open_then(Some("gtk_tooltip"), events)?;
            assert!(!w.shown[0], "{what}: closed");
            let moved = at + later;
            // no pass in the last 0.1 s before the move, which egui's velocity counts
            let rest = (at, moved - 0.11);
            assert_eq!(shows_at(&ctx, 0, rest), None, "{what}: back at rest");
            let to = w.a.center() + egui::vec2(3.0, 0.0);
            let _ = pass(&ctx, moved, Some(to), false, None);
            let back = shows_at(&ctx, 0, (moved, moved + 2.0)).ok_or(what)?;
            assert!(
                (back - moved - delay).abs() <= 0.0025,
                "{what}: back after {}, not {delay}",
                back - moved
            );
        }
    }
    let (ctx, w, at) = open_then(Some("gtk_tooltip"), LEFT.1)?;
    assert!(w.shown[0], "the window left");
    assert!(pass(&ctx, at + 1.0, None, false, None).shown[0]);
    Ok(())
}

/// What closes a tooltip leaves the time of the short delay running but under `QToolTip`: the next
/// widget's comes after 61 ms, and the wheel does not hold it back (GN-92.19, W-126). Held by
/// egui for a whole delay after the wheel, it came 700 ms after that.
#[test]
fn the_next_tooltip_comes_soon_after_what_closed_the_last() -> TestResult {
    for (rule, acts, delay) in [
        (None, vec![PRIMARY, WHEEL], 0.061),
        (
            Some("gtk_tooltip"),
            vec![PRIMARY, SECONDARY, WHEEL, LETTER, SHIFT, LEFT],
            0.061,
        ),
        (Some("win_ui_tool_tip"), vec![PRIMARY, WHEEL], 0.061),
        (Some("q_tool_tip"), vec![PRIMARY, WHEEL], 0.7),
    ] {
        for (what, events) in acts {
            let (ctx, w, at) = open_then(rule, events)?;
            let moved = at + 0.2;
            let _ = pass(&ctx, moved, Some(w.b.center()), false, None);
            let second = shows_at(&ctx, 1, (moved, moved + 2.0)).ok_or(what)?;
            assert!(
                (second - moved - delay).abs() <= 0.0025,
                "{rule:?}, {what}: the second after {}, not {delay}",
                second - moved
            );
        }
    }
    Ok(())
}

/// Under `WinUiToolTip` the primary button's press and Ctrl alone, at its release, close the
/// tooltip until the pointer has left its widget; the other button, the wheel where nothing
/// scrolls, another key, Ctrl with one and the window's loss of the focus leave it (W-125, W-126).
#[test]
fn winui_s_tooltip_goes_with_a_press_and_ctrl() -> TestResult {
    const CTRL: egui::Event = egui::Event::ModifiersChanged(egui::Modifiers::CTRL);
    const FREE: egui::Event = egui::Event::ModifiersChanged(egui::Modifiers::NONE);
    let rule = Some("win_ui_tool_tip");
    let closing: [Act; 2] = [
        PRIMARY,
        ("Ctrl alone", |_| {
            vec![key(egui::Key::ControlLeft), CTRL, FREE]
        }),
    ];
    for (what, events) in closing {
        let (ctx, w, at) = open_then(rule, events)?;
        assert!(!w.shown[0], "{what}: closed");
        let moved = at + 0.2;
        let to = w.a.center() + egui::vec2(3.0, 0.0);
        let _ = pass(&ctx, moved, Some(to), false, None);
        let left = moved + 1.5;
        assert_eq!(shows_at(&ctx, 0, (moved, left)), None, "{what}: on it");
        let _ = pass(&ctx, left, Some(egui::pos2(700.0, 500.0)), false, None);
        let _ = pass(&ctx, left + 0.1, None, false, None);
        let again = first_shown(&ctx, |w| w.a.center(), 0, (left + 1.0, left + 3.0), None);
        assert!(again.is_some(), "{what}: come back");
    }
    let leaving: [Act; 8] = [
        SECONDARY,
        WHEEL,
        LETTER,
        SHIFT,
        LEFT,
        ("Ctrl held", |_| vec![CTRL]),
        ("Ctrl+C", |_| vec![CTRL, egui::Event::Copy, FREE]),
        ("Ctrl after Shift", |_| {
            let both = egui::Modifiers::CTRL | egui::Modifiers::SHIFT;
            vec![
                egui::Event::ModifiersChanged(egui::Modifiers::SHIFT),
                egui::Event::ModifiersChanged(both),
                CTRL,
                FREE,
            ]
        }),
    ];
    for (what, events) in leaving {
        let (ctx, w, at) = open_then(rule, events)?;
        assert!(w.shown[0], "{what}: open");
        assert!(
            pass(&ctx, at + 0.1, None, false, None).shown[0],
            "{what}: still open"
        );
    }
    // pressed in one pass, let go in another
    let (ctx, _, at) = open_then(rule, |_| vec![CTRL])?;
    let (w, _) = run(&ctx, at + 0.1, vec![FREE], None, true);
    assert!(!w.shown[0], "let go later");
    Ok(())
}

/// Under `WinUiToolTip` the tooltip goes as its widget loses the focus, to another widget or with
/// the window, and stays as the widget gains it (W-125).
#[test]
fn winui_s_tooltip_goes_with_its_widget_s_focus() -> TestResult {
    for (what, event) in [
        ("Tab", key(egui::Key::Tab)),
        ("the window left", egui::Event::WindowFocused(false)),
    ] {
        let (ctx, w, at) = open_then(Some("win_ui_tool_tip"), |_| vec![key(egui::Key::Tab)])?;
        assert!(w.shown[0], "{what}: as it gains the focus");
        assert!(pass(&ctx, at + 0.1, None, false, None).shown[0], "{what}");
        let focused = ctx.memory(|m| m.focused());
        assert!(focused.is_some() && focused == w.a_id, "the first's focus");
        let _ = run(&ctx, at + 0.2, vec![event], None, true);
        assert!(
            !pass(&ctx, at + 0.21, None, false, None).shown[0],
            "{what}: closed"
        );
    }
    Ok(())
}

/// Under `WinUiToolTip` the wheel closes the tooltip where it scrolls its widget, though the
/// pointer is on it still (W-125).
#[test]
fn winui_s_tooltip_goes_as_its_widget_moves() -> TestResult {
    let ctx = ruled(Some("win_ui_tool_tip"))?;
    let pass = |time: f64, events: Vec<egui::Event>| {
        let mut got = (false, egui::Rect::NOTHING);
        scene(&ctx, (time, true), events, |ui| {
            egui::ScrollArea::vertical()
                .max_height(60.0)
                .show(ui, |ui| {
                    let button = ui.add_sized(egui::vec2(200.0, 50.0), egui::Button::new("A"));
                    got.1 = button.rect;
                    got.0 = native_tooltip(&button).show(|ui| ui.label("tip")).is_some();
                    ui.add_space(400.0);
                });
        });
        got
    };
    let (_, rect) = pass(0.0, vec![]);
    let on = rect.center();
    let _ = pass(0.1, vec![egui::Event::PointerMoved(on)]);
    let _ = pass(0.9, vec![]);
    assert!(pass(1.0, vec![]).0, "the premise");
    let _ = pass(1.1, vec![wheel(-10.0)]);
    let mut last = (true, rect);
    for ms in (20..1000).step_by(20) {
        last = pass(1.1 + f64::from(ms) / 1000.0, vec![]);
    }
    assert!(last.1.contains(on) && last.1.min != rect.min, "{last:?}");
    assert!(!last.0, "closed");
    Ok(())
}

/// Under `WinUiToolTip` (W-126) the row round a pressed button gets its own tooltip from the
/// pointer's next movement on the button, and the button's does not come back; at rest, and after
/// Ctrl alone, neither comes. Without the button's entry kept beside the row's in
/// `Shown::hidden` the button's comes back; without `Hidden::passes` the row's never comes.
#[test]
fn winui_s_row_takes_over_from_its_pressed_button() -> TestResult {
    for pressed in [true, false] {
        let ctx = ruled(Some("win_ui_tool_tip"))?;
        let pass = |time: f64, events: Vec<egui::Event>| {
            let mut got = ([false; 2], egui::Pos2::ZERO);
            scene(&ctx, (time, true), events, |ui| {
                let tip =
                    |r: &egui::Response| native_tooltip(r).show(|ui| ui.label("tip")).is_some();
                let row = egui::UiBuilder::new().sense(egui::Sense::click());
                let row = ui.scope_builder(row, |ui| {
                    let button = ui.button("A button");
                    got.1 = button.rect.center();
                    got.0[0] = tip(&button);
                });
                got.0[1] = tip(&row.response);
            });
            got
        };
        let any = |from: f64, to: f64| {
            let mut seen = [false; 2];
            let mut time = from;
            while time < to {
                time += 0.01;
                let (shown, _) = pass(time, vec![]);
                seen = [seen[0] || shown[0], seen[1] || shown[1]];
            }
            seen
        };
        let (_, on) = pass(0.0, vec![]);
        let _ = pass(0.1, vec![egui::Event::PointerMoved(on)]);
        assert_eq!(any(0.1, 1.5), [true, false], "the premise");
        let events = if pressed {
            click(on, egui::PointerButton::Primary)
        } else {
            [egui::Modifiers::CTRL, egui::Modifiers::NONE]
                .map(egui::Event::ModifiersChanged)
                .to_vec()
        };
        let _ = pass(1.6, events);
        assert_eq!(any(1.6, 4.0), [false; 2], "pressed {pressed}: at rest");
        let by = on + egui::vec2(3.0, 0.0);
        let _ = pass(4.1, vec![egui::Event::PointerMoved(by)]);
        let seen = any(4.1, 6.0);
        assert_eq!(seen, [false, pressed], "pressed {pressed}: moved");
    }
    Ok(())
}

/// Under `WinUiToolTip` the wheel puts off no first tooltip still to come where it scrolls
/// nothing (W-125): egui's own refuses one for its whole delay after a step.
#[test]
fn winui_s_waiting_tooltip_takes_no_notice_of_the_wheel() -> TestResult {
    let ctx = ruled(Some("win_ui_tool_tip"))?;
    let w = pass(&ctx, 0.0, None, false, None);
    let _ = pass(&ctx, 0.1, Some(w.a.center()), false, None);
    let _ = run(&ctx, 0.6, vec![wheel(-10.0)], None, true);
    assert!(
        !pass(&ctx, 0.79, None, false, None).shown[0],
        "700 ms from the move"
    );
    let mut shown = false;
    for ms in (800..900).step_by(10) {
        shown |= pass(&ctx, f64::from(ms) / 1000.0, None, false, None).shown[0];
    }
    assert!(shown, "not 700 ms from the wheel");
    Ok(())
}

/// The wheel and a change of focus close an open tooltip at once (K98).
#[test]
fn the_wheel_and_a_focus_change_close_the_tooltip() -> TestResult {
    let (_, r) = kde()?;
    let show = s(r.timings.tooltip_show_ms);
    for (case, event) in [("wheel", wheel(-10.0)), ("focus", key(egui::Key::Tab))] {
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

/// Where the theme states no `tooltip.dismissal` (macos-tahoe, which states `tooltip_show_ms`) a
/// change of the focus does not close the tooltip: egui's own hides it after a click or a scroll
/// alone (`Tooltip::should_show_tooltip`), and the wheel closes it still.
#[test]
fn under_none_a_focus_change_keeps_the_tooltip() -> TestResult {
    let macos = || -> Result<egui::Context, Box<dyn std::error::Error>> {
        let ctx = egui::Context::default();
        crate::install_tests::preset_atlas(Preset::MacosTahoe)?.install(&ctx);
        ctx.set_theme(egui::Theme::Light);
        Ok(ctx)
    };
    let r = NtTheme::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
    assert_eq!(r.tooltip.dismissal, None);
    let show = f64::from(
        r.timings
            .tooltip_show_ms
            .ok_or("macos-tahoe states no show time")?,
    ) / 1000.0;
    let ctx = macos()?;
    let first =
        first_shown(&ctx, |w| w.a.center(), 0, (0.0, 2.0 * show), None).ok_or("never shown")?;
    assert!(pass(&ctx, first + 0.01, None, false, None).shown[0]);
    let (w, _) = run(&ctx, first + 0.02, vec![key(egui::Key::Tab)], None, true);
    let focused = ctx.memory(|m| m.focused());
    assert!(
        focused.is_some() && focused == w.a_id,
        "Tab focuses the first"
    );
    assert!(w.shown[0], "the focus moved: still shown");
    assert!(pass(&ctx, first + 0.03, None, false, None).shown[0]);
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

/// One pass at `time` of `add`'s widgets with `events`, the window the active one where
/// `focused`.
fn scene(
    ctx: &egui::Context,
    (time, focused): (f64, bool),
    events: Vec<egui::Event>,
    add: impl FnMut(&mut egui::Ui),
) {
    let input = egui::RawInput {
        time: Some(time),
        events,
        focused,
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(800.0, 600.0),
        )),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, add);
    out.textures_delta.clear();
}

/// The window no longer being the active one closes an open tooltip at once, ends a running delay
/// and the short delay of the next one (K98); while it is not active none opens. Active again,
/// with the pointer where it was, none opens before the pointer moves, which then waits the whole
/// `tooltip_show_ms`, as KDE's tooltip waits from a move (kde-more.md K1063).
#[test]
fn a_window_no_longer_active_has_no_tooltip() -> TestResult {
    let (_, r) = kde()?;
    let show = s(r.timings.tooltip_show_ms);
    for opened in [true, false] {
        let (ctx, _) = kde()?;
        let mut at = egui::Pos2::ZERO;
        let mut pass = |time: f64, focused: bool, events: Vec<egui::Event>| {
            let mut shown = [false; 2];
            scene(&ctx, (time, focused), events, |ui| {
                ui.horizontal(|ui| {
                    for (shown, name) in shown.iter_mut().zip(["First", "Second"]) {
                        let button = ui.button(name);
                        *shown = native_tooltip(&button).show(|ui| ui.label(name)).is_some();
                        if name == "Second" {
                            at = button.rect.center();
                        }
                    }
                });
            });
            (shown, at)
        };
        let (_, second) = pass(0.0, true, vec![]);
        let first = egui::pos2(12.0, second.y);
        let _ = pass(0.1, true, vec![egui::Event::PointerMoved(first)]);
        let mut now = 0.1 + if opened { show + 0.1 } else { 0.5 * show };
        for t in [0.5 * show, 0.9 * show] {
            let _ = pass(0.1 + t.min(now - 0.1), true, vec![]);
        }
        let _ = pass(now, true, vec![]);
        let (before, _) = pass(now + 0.01, true, vec![]);
        assert_eq!(before, [opened, false], "the premise");
        now += 0.02;
        let (left, _) = pass(now, false, vec![egui::Event::WindowFocused(false)]);
        assert_eq!(left, [false; 2], "{opened}: at once");
        for ms in [10.0, 500.0, 2000.0] {
            let (shown, _) = pass(now + ms / 1000.0, false, vec![]);
            assert_eq!(shown, [false; 2], "{opened}: {ms} ms inactive");
        }
        // over the other one while it is not active: none either
        now += 2.1;
        let _ = pass(now, false, vec![egui::Event::PointerMoved(second)]);
        for ms in [100.0, 1500.0] {
            let (shown, _) = pass(now + ms / 1000.0, false, vec![]);
            assert_eq!(shown, [false; 2], "{opened}: {ms} ms, the pointer moved");
        }
        now += 1.6;
        let _ = pass(now, true, vec![egui::Event::WindowFocused(true)]);
        for ms in [10.0, 800.0, 1600.0] {
            let (shown, _) = pass(now + ms / 1000.0, true, vec![]);
            assert_eq!(shown, [false; 2], "{opened}: {ms} ms active, no move");
        }
        now += 1.7;
        let to = second + egui::vec2(1.0, 0.0);
        let _ = pass(now, true, vec![egui::Event::PointerMoved(to)]);
        let (early, _) = pass(now + show - 0.002, true, vec![]);
        assert_eq!(early, [false; 2], "{opened}: before the show time");
        let _ = pass(now + show + 0.2, true, vec![]);
        let (late, _) = pass(now + show + 0.21, true, vec![]);
        assert_eq!(late, [false, true], "{opened}: after it");
    }
    Ok(())
}

/// The wheel over a scroll area, which scrolls the next widget under the pointer, closes the
/// tooltip and ends the short delay: the next one waits the whole `tooltip_show_ms` after it.
#[test]
fn the_wheel_over_a_scroll_area_ends_the_short_delay() -> TestResult {
    let (ctx, r) = kde()?;
    let show = s(r.timings.tooltip_show_ms);
    let pass = |time: f64, events: Vec<egui::Event>| {
        let mut shown = [false; 2];
        let mut rects = [egui::Rect::NOTHING; 2];
        scene(&ctx, (time, true), events, |ui| {
            egui::ScrollArea::vertical()
                .max_height(60.0)
                .show(ui, |ui| {
                    for (i, shown) in shown.iter_mut().enumerate() {
                        let size = egui::vec2(200.0, 50.0);
                        let button = ui.add_sized(size, egui::Button::new(format!("{i}")));
                        rects[i] = button.rect;
                        *shown = native_tooltip(&button).show(|ui| ui.label("tip")).is_some();
                    }
                    ui.add_space(400.0);
                });
        });
        (shown, rects)
    };
    let (_, rects) = pass(0.0, vec![]);
    let on = rects[0].center();
    let _ = pass(0.1, vec![egui::Event::PointerMoved(on)]);
    let _ = pass(0.1 + show + 0.1, vec![]);
    let (shown, _) = pass(0.1 + show + 0.2, vec![]);
    assert_eq!(shown, [true, false], "the premise");
    let wheel = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -50.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    };
    let start = 0.1 + show + 0.21;
    assert_eq!(pass(start, vec![wheel]).0, [false; 2], "closed at once");
    let mut opened = None;
    for ms in 1..3000 {
        let time = start + f64::from(ms) / 1000.0;
        let (shown, rects) = pass(time, vec![]);
        assert!(!shown[0], "{ms} ms: the first again");
        if shown[1] {
            assert!(rects[1].contains(on), "the second is under the pointer");
            opened = Some(time - start);
            break;
        }
    }
    let opened = opened.ok_or("the second never showed")?;
    assert!(opened >= show - 0.001, "the second at {opened}, not {show}");
    Ok(())
}

/// How the outer of two nested controls is made: with a sense of its own, asking for its tooltip
/// before or after the inner one, or as the response of a container.
#[derive(Clone, Copy, Debug)]
enum Outer {
    AsksFirst(egui::Sense),
    AsksLast(egui::Sense),
    Container,
}

/// Of two nested controls with tooltips the innermost under the pointer has its own, never both
/// at once; back on the outer one the outer's comes, and on the inner one again the inner's; and
/// where the inner one's has closed by its time, the outer one's does not come in its place.
#[test]
fn the_innermost_control_has_the_tooltip() -> TestResult {
    let (_, r) = kde()?;
    let (show, hide) = (s(r.timings.tooltip_show_ms), s(r.timings.tooltip_hide_ms));
    for outer in [
        Outer::AsksFirst(egui::Sense::click()),
        Outer::AsksLast(egui::Sense::click()),
        Outer::AsksFirst(egui::Sense::hover()),
        Outer::AsksLast(egui::Sense::hover()),
        Outer::Container,
    ] {
        let (ctx, _) = kde()?;
        let pass = |time: f64, events: Vec<egui::Event>| {
            let mut shown = [false; 2];
            let mut at = [egui::Pos2::ZERO; 2];
            scene(&ctx, (time, true), events, |ui| {
                let tip =
                    |r: &egui::Response| native_tooltip(r).show(|ui| ui.label("tip")).is_some();
                let sense = match outer {
                    Outer::AsksFirst(sense) | Outer::AsksLast(sense) => sense,
                    Outer::Container => {
                        let row = ui.horizontal(|ui| {
                            ui.set_min_size(egui::vec2(300.0, 60.0));
                            ui.button("Inner")
                        });
                        at[1] = row.inner.rect.center();
                        shown[1] = tip(&row.inner);
                        at[0] = row.response.rect.right_center() - egui::vec2(20.0, 0.0);
                        shown[0] = tip(&row.response);
                        return;
                    }
                };
                let size = egui::vec2(300.0, 60.0);
                let (rect, row) = ui.allocate_exact_size(size, sense);
                at[0] = rect.right_center() - egui::vec2(20.0, 0.0);
                if matches!(outer, Outer::AsksFirst(_)) {
                    shown[0] = tip(&row);
                }
                let inside = egui::Rect::from_min_size(rect.min, egui::vec2(60.0, 30.0));
                let inner = ui.put(inside, egui::Button::new("Inner"));
                at[1] = inner.rect.center();
                shown[1] = tip(&inner);
                if matches!(outer, Outer::AsksLast(_)) {
                    shown[0] = tip(&row);
                }
            });
            (shown, at)
        };
        let (_, at) = pass(0.0, vec![]);
        let mut now = 0.1;
        for (step, on) in [1, 0, 1].into_iter().enumerate() {
            let what = format!("{outer:?} step {step}");
            let _ = pass(now, vec![egui::Event::PointerMoved(at[on])]);
            let mut seen = None;
            let mut last = [false; 2];
            for ms in 1..1200 {
                let time = now + f64::from(ms) / 1000.0;
                let (shown, _) = pass(time, vec![]);
                assert!(shown != [true; 2], "{what}: both at {ms} ms");
                assert!(step > 0 || !shown[0], "{what}: the outer one's at {ms} ms");
                if shown[on] && seen.is_none() {
                    seen = Some(ms);
                }
                assert!(
                    seen.is_none() || shown[on],
                    "{what}: gone again at {ms} ms, shown at {seen:?}"
                );
                last = shown;
            }
            assert_eq!(last, [on == 0, on == 1], "{what}");
            let seen = f64::from(seen.ok_or(format!("{what}: never shown"))?) / 1000.0;
            assert!(seen <= show + 0.005, "{what}: at {seen}");
            now += 1.3;
        }
        // the inner one's time over: neither, for as long as the pointer rests there
        for later in [0.0, 0.5, 2.0] {
            let (shown, _) = pass(now + hide + later, vec![]);
            assert_eq!(shown, [false; 2], "{outer:?}: {later} s after its time");
        }
    }
    Ok(())
}

/// The tooltip of a container comes over a widget in it that has none, and stays its whole time
/// there.
#[test]
fn a_containers_tooltip_stays_over_a_plain_widget() -> TestResult {
    let (ctx, r) = kde()?;
    let (show, hide) = (s(r.timings.tooltip_show_ms), s(r.timings.tooltip_hide_ms));
    let pass = |time: f64, events: Vec<egui::Event>| {
        let mut shown = false;
        let mut at = egui::Pos2::ZERO;
        scene(&ctx, (time, true), events, |ui| {
            let row = ui.horizontal(|ui| ui.button("Plain"));
            at = row.inner.rect.center();
            shown = native_tooltip(&row.response)
                .show(|ui| ui.label("tip"))
                .is_some();
        });
        (shown, at)
    };
    let (_, at) = pass(0.0, vec![]);
    let _ = pass(0.1, vec![egui::Event::PointerMoved(at)]);
    assert!(!pass(0.1 + show - 0.001, vec![]).0, "before the show time");
    let opened = 0.1 + show;
    assert!(pass(opened, vec![]).0, "at the show time");
    for ms in (10..10_000_u32).step_by(10) {
        let after = f64::from(ms) / 1000.0;
        assert!(pass(opened + after, vec![]).0 == (after < hide), "{after}");
    }
    for after in [0.5, 3.0] {
        assert!(!pass(opened + hide + after, vec![]).0, "{after}: gone");
    }
    Ok(())
}

/// Which wait the next tooltip has is settled when the pointer comes to its widget: one it comes
/// to within `tooltip_reshow_ms` waits `tooltip_reshow_delay_ms`, also where the window ends in
/// between.
#[test]
fn the_short_wait_outlasts_the_window() -> TestResult {
    let (ctx, r) = kde()?;
    let t = &r.timings;
    let (show, reshow, delay) = (
        s(t.tooltip_show_ms),
        s(t.tooltip_reshow_ms),
        s(t.tooltip_reshow_delay_ms),
    );
    let first = first_shown(&ctx, |w| w.a.center(), 0, (0.0, 2.0 * show), None)
        .ok_or("the first never showed")?;
    let moved = first + reshow - 0.5 * delay;
    let w = pass(&ctx, moved - 0.001, None, false, None);
    let _ = pass(&ctx, moved, Some(w.b.center()), false, None);
    let second = shows_at(&ctx, 1, (moved, moved + 2.0 * show)).ok_or("never shown")?;
    assert!(
        (second - moved - delay).abs() <= 0.0025,
        "the second at {}, not {delay}",
        second - moved
    );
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
