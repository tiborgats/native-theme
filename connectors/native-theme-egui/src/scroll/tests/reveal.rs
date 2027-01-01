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
    let shapes = view.pass(ms, vec![]);
    shapes
        .windows(2)
        .find_map(|pair| match (&pair[0].shape, &pair[1].shape) {
            (Shape::Rect(track), Shape::Vec(handle)) => {
                let alpha = match handle.first() {
                    Some(Shape::Rect(rect)) => rect.fill.a(),
                    Some(Shape::Path(path)) => path_box(path).fill.a(),
                    _ => return None,
                };
                Some((alpha > 0, track.fill.a() > 0))
            }
            _ => None,
        })
        .expect("a bar over the content")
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
