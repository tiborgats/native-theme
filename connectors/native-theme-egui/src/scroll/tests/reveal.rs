//! What shows a bar laid over the content: `scrollbar.reveal` with
//! `timings.scrollbar_auto_hide_ms`.

use super::*;

/// A view of kde-breeze whose bars lie over the content and hide 2000 ms after what shows them,
/// `patch` in its scroll bar.
fn overlaid(patch: &str) -> View {
    let patch = format!("[widgets.scrollbar]\noverlay_mode = true\n{patch}");
    let patch = native_theme::ThemePatch::from_toml(&patch).unwrap();
    let theme = Theme::preset(Preset::KdeBreeze).with_patch(patch);
    let mut theme = theme.resolve(&ThemeContext::light());
    theme.timings.scrollbar_auto_hide_ms = Some(2000);
    View {
        ctx: installed(&theme),
        focused: true,
        content: vec2(100.0, 600.0),
        id: egui::Id::NULL,
        offset: egui::Vec2::ZERO,
        pressed: false,
    }
}

/// Whether the vertical bar's handle and its groove show `ms` milliseconds in, `events` given
/// 400 ms before, so that no fade is under way.
fn shows(view: &mut View, ms: f64, events: Vec<Event>) -> (bool, bool) {
    view.pass(ms - 400.0, events);
    for before in [300.0, 200.0, 100.0] {
        view.pass(ms - before, vec![]);
    }
    let (handle, track) = alphas(&view.pass(ms, vec![]));
    (handle > 0, track > 0)
}

/// The alphas the vertical bar's handle and its groove are drawn at in `shapes`.
fn alphas(shapes: &[egui::epaint::ClippedShape]) -> (u8, u8) {
    shapes
        .windows(2)
        .find_map(|pair| match (&pair[0].shape, &pair[1].shape) {
            (Shape::Rect(track), Shape::Vec(handle)) => {
                let alpha = match handle.first() {
                    Some(Shape::Rect(rect)) => rect.fill.a(),
                    Some(Shape::Path(path)) => path_box(path).fill.a(),
                    _ => return None,
                };
                Some((alpha, track.fill.a()))
            }
            _ => None,
        })
        .expect("a bar over the content")
}

/// The bar goes by `scrollbar.hide_transition`, 400 ms here, half of it there half way, and a
/// move while it goes turns it round from there by `scrollbar.reveal_transition`, 200 ms: half way
/// back three quarters of it. A theme that states neither has it whole and then gone at once.
/// Without the code it takes egui's own time in every case.
#[test]
fn the_bar_comes_and_goes_as_the_theme_says() {
    let way = |home: &str, ms: u32| {
        format!("{home} = {{ duration_ms = {ms}, delay_ms = 0, timing = \"linear\" }}\n")
    };
    let moving = way("hide_transition", 400) + &way("reveal_transition", 200);
    for (ways, half, back) in [(moving.as_str(), 0.5, 0.75), ("", 0.0, 1.0)] {
        let mut view = overlaid(&format!("reveal = \"scroll_or_pointer\"\n{ways}"));
        for ms in [0.0, 500.0] {
            view.pass(ms, vec![]);
        }
        view.pass(1000.0, to(VIEW.center()));
        for ms in [1500.0, 2000.0, 2500.0] {
            view.pass(ms, vec![]);
        }
        let whole = f32::from(alphas(&view.pass(2900.0, vec![])).0);
        assert!(whole > 0.0, "{ways}");
        // 2000 ms after the move it sets off
        view.pass(3000.0, vec![]);
        let share = |shapes: &[egui::epaint::ClippedShape]| f32::from(alphas(shapes).0) / whole;
        let going = share(&view.pass(3200.0, vec![]));
        assert!((going - half).abs() < 0.03, "{ways}: {going}, not {half}");
        view.pass(3200.0, to(VIEW.center() + vec2(5.0, 5.0)));
        let coming = share(&view.pass(3300.0, vec![]));
        assert!((coming - back).abs() < 0.03, "{ways}: {coming}, not {back}");
        let there = share(&view.pass(3400.0, vec![]));
        assert!((there - 1.0).abs() < 0.03, "{ways}: {there}");
    }
}

/// For a user who asked for less motion a bar that hides goes as the theme still states it then, as
/// Windows' does with its animations off (W-99), half of it there half way; where the application
/// asked for no motion it is gone at once. Were it gone at once for both, half way nothing of it
/// would be left.
#[test]
fn a_bar_goes_slowly_under_less_motion_where_the_theme_says_so() {
    for (motion, half) in [
        (MotionPreference::Full, 0.5),
        (MotionPreference::Reduced, 0.5),
        (MotionPreference::None, 0.0),
    ] {
        let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        r.context.motion = motion;
        r.scrollbar.hide_transition = Some(native_theme::Transition {
            duration_ms: 400,
            delay_ms: 0,
            timing: native_theme::Timing::Linear,
        });
        let way = super::super::reveal::goes(&r).unwrap();
        let left = way.map_or(0.0, |way| 1.0 - way.gone(200.0));
        assert!((left - half).abs() < 1e-6, "{motion:?}: {left}");
    }
}

/// A way no curve can be drawn of is noted at its home; the bar is then there and gone at once.
#[test]
fn a_bars_way_without_a_curve_is_noted() {
    let bent = native_theme::Timing::CubicBezier(2.0, 0.0, 0.5, 1.0);
    let way = native_theme::Transition {
        duration_ms: 400,
        delay_ms: 0,
        timing: bent,
    };
    let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let notes = |r: &ResolvedTheme| {
        let mut notes = Vec::new();
        crate::scroll::note_transitions(r, &mut notes);
        notes
    };
    assert_eq!(notes(&r), vec![]);
    r.scrollbar.reveal_transition = Some(way);
    r.scrollbar.hide_transition = Some(way);
    let homes = ["scrollbar.reveal_transition", "scrollbar.hide_transition"];
    assert_eq!(notes(&r), homes.map(crate::Note::unmapped).to_vec());
}

fn notch() -> Vec<Event> {
    vec![Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -40.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    }]
}

const NEVER: (bool, bool) = (false, false);

/// Under `scroll` a move of the pointer in the view shows nothing and a notch shows the bar, for
/// the 2000 ms of the theme. Without the code egui shows it while the pointer is over the view.
#[test]
fn a_scroll_alone_shows_the_bar() {
    let mut view = overlaid("reveal = \"scroll\"\n");
    assert_eq!(shows(&mut view, 400.0, to(VIEW.center())), NEVER);
    let other = VIEW.center() + vec2(5.0, 5.0);
    assert_eq!(shows(&mut view, 1000.0, to(other)), NEVER);
    assert!(shows(&mut view, 2000.0, notch()).0, "after the notch");
    assert!(shows(&mut view, 3000.0, vec![]).0, "within the wait");
    assert_eq!(shows(&mut view, 5000.0, vec![]), NEVER, "past the wait");
}

/// Under `scroll_or_pointer` a move in the view shows it too and starts the wait again; one
/// beside the view does not; the pointer at rest on a shown bar keeps it (gnome-rows.md
/// GN-84.19). Without the code the bar stays while the pointer rests in the view.
#[test]
fn a_move_in_the_view_shows_the_bar_too() {
    let mut view = overlaid("reveal = \"scroll_or_pointer\"\n");
    assert_eq!(shows(&mut view, 400.0, to(AWAY)), NEVER);
    assert!(shows(&mut view, 1000.0, to(VIEW.center())).0);
    let other = VIEW.center() + vec2(5.0, 5.0);
    assert!(shows(&mut view, 2500.0, to(other)).0);
    // 1900 after the second move, 3400 after the first
    assert!(shows(&mut view, 4000.0, vec![]).0, "the wait started again");
    assert_eq!(shows(&mut view, 6000.0, vec![]), NEVER);
    let on_the_bar = pos2(VIEW.right() - 3.0, VIEW.bottom() - 5.0);
    assert!(shows(&mut view, 7000.0, to(on_the_bar)).0);
    assert!(shows(&mut view, 20000.0, vec![]).0, "under the pointer");
    assert_eq!(shows(&mut view, 21000.0, to(AWAY)), NEVER, "left");
}

/// The bar of an area a widget shows itself comes at a move in the area, not at one beside it in
/// the same `Ui`. With the `Ui`'s own rectangle for the view the move beside it shows the bar.
#[test]
fn a_move_beside_the_view_shows_nothing() {
    let ctx = overlaid("reveal = \"scroll_or_pointer\"\n").ctx;
    let frame = |ms: f64, events: Vec<Event>| {
        let input = egui::RawInput {
            time: Some(2.0 + ms / 1000.0),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
            events,
            focused: true,
            ..Default::default()
        };
        let mut view = Rect::NOTHING;
        let mut out = ctx.run_ui(input, |ui| {
            ui.horizontal(|ui| {
                let own = ScrollBars::begin(ui);
                let area = ScrollArea::vertical().auto_shrink(false);
                let out = area.max_width(100.0).max_height(100.0).show(ui, |ui| {
                    ui.allocate_space(vec2(50.0, 600.0));
                });
                ui.allocate_space(vec2(200.0, 100.0));
                let _ = own.paint(ui, out.inner_rect, true);
                view = out.inner_rect;
            });
        });
        out.textures_delta.clear();
        let handle = out.shapes.windows(2).find_map(|pair| {
            let (Shape::Rect(_), Shape::Vec(handle)) = (&pair[0].shape, &pair[1].shape) else {
                return None;
            };
            match handle.first() {
                Some(Shape::Rect(rect)) => Some(rect.fill.a()),
                Some(Shape::Path(path)) => Some(path_box(path).fill.a()),
                _ => None,
            }
        });
        (view, handle.expect("a bar over the content") > 0)
    };
    // the pointer's move, and the bar 400 ms later, past its fade
    let after = |ms: f64, at: Pos2| {
        frame(ms - 400.0, to(at));
        for before in [300.0, 200.0, 100.0] {
            frame(ms - before, vec![]);
        }
        frame(ms, vec![])
    };
    let (view, shown) = after(400.0, AWAY);
    assert!(!shown, "no move yet");
    let beside = view.right_center() + vec2(60.0, 0.0);
    assert!(!after(1000.0, beside).1, "beside the view");
    assert!(after(2000.0, view.center()).1, "in the view");
}

/// Under `scroll_or_bar` a move in the view shows nothing, one on the bar's own strip shows the
/// bar, which stays while the pointer rests there, and a notch shows it. Without the arm the strip
/// shows nothing.
#[test]
fn the_pointer_on_the_hidden_bar_shows_it() {
    let mut view = overlaid("reveal = \"scroll_or_bar\"\n");
    assert_eq!(shows(&mut view, 1000.0, to(VIEW.center())), NEVER);
    let on_the_bar = pos2(VIEW.right() - 3.0, VIEW.bottom() - 5.0);
    assert!(shows(&mut view, 2000.0, to(on_the_bar)).0);
    assert!(shows(&mut view, 20000.0, vec![]).0, "under the pointer");
    assert_eq!(shows(&mut view, 21000.0, to(VIEW.center())), NEVER, "left");
    assert!(shows(&mut view, 22000.0, notch()).0, "after the notch");
}

/// A bar a scroll alone shows stays under the pointer too, past its time. Without the code it
/// hides 2000 ms after the notch.
#[test]
fn a_shown_bar_stays_under_the_pointer() {
    let mut view = overlaid("reveal = \"scroll\"\n");
    assert_eq!(shows(&mut view, 400.0, to(VIEW.center())), NEVER);
    assert!(shows(&mut view, 1000.0, notch()).0, "after the notch");
    let on_the_bar = pos2(VIEW.right() - 3.0, VIEW.bottom() - 5.0);
    assert!(shows(&mut view, 2000.0, to(on_the_bar)).0);
    assert!(shows(&mut view, 20000.0, vec![]).0, "under the pointer");
}

/// A theme that states no rule, or no time, keeps egui's: the bar shows while the pointer rests in
/// the view.
#[test]
fn a_silent_theme_keeps_egui_s_rule() {
    let mut view = overlaid("");
    assert!(shows(&mut view, 1000.0, to(VIEW.center())).0);
    assert!(shows(&mut view, 20000.0, vec![]).0);
    assert!(!shows(&mut view, 21000.0, to(AWAY)).0);
}
