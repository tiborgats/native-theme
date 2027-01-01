//! The scroll bars' own tests, on a clock set by hand (`RawInput::time`): the 0.8.3 spec's E13
//! and kde-more.md K199, K206, K212.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use egui::epaint::RectShape;
use egui::{Color32, Context, Event, Pos2, Rect, ScrollArea, Shape, Stroke, pos2, vec2};
use native_theme::{
    Direction, MotionPreference, Orientation, PartStated, Preset, ResolvedTheme, StyleQuery, Theme,
    ThemeContext, WidgetState as S,
};

use super::{ScrollBars, bar_pressed, scroll_bar_focuses_view};
use crate::{NativeThemeUiExt as _, Role, RoleVariant};

mod across;
mod along;
mod painted;
mod reveal;

/// Where the view is shown, and how large.
const VIEW: Rect = Rect::from_min_max(pos2(20.0, 20.0), pos2(220.0, 220.0));

/// Beside the view.
const AWAY: Pos2 = pos2(300.0, 300.0);

fn kde(context: &ThemeContext) -> ResolvedTheme {
    Theme::preset(Preset::KdeBreeze).resolve(context)
}

fn installed(r: &ResolvedTheme) -> Context {
    let ctx = Context::default();
    crate::to_theme(r, r, r, r)
        .expect("the theme")
        .install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    ctx
}

/// A bar as a pass drew it.
#[derive(Clone, Debug)]
struct Drawn {
    groove: Rect,
    track: Color32,
    /// The lines over the track's fill.
    lines: Vec<(Rect, Color32)>,
    /// The handle's box, which its line lies inside.
    handle: Rect,
    fill: Color32,
    line: Stroke,
}

/// A handle's path as the box it is drawn in: a line's path grown by half its width (the
/// handle's line lies on a path half its width in, kde-breeze stating no inset), a fill's as it
/// is, its edges on 1/1024 of a point.
fn path_box(path: &egui::epaint::PathShape) -> RectShape {
    let grid = |v: f32| (v * 1024.0).round() / 1024.0;
    let bounds = Rect::from_points(&path.points);
    let (stroke, grown) = match &path.stroke.color {
        egui::epaint::ColorMode::Solid(color) if path.stroke.width > 0.0 => (
            Stroke::new(path.stroke.width, *color),
            0.5 * path.stroke.width,
        ),
        _ => (Stroke::NONE, 0.0),
    };
    let outer = bounds.expand(grown);
    let rect = Rect::from_min_max(
        egui::pos2(grid(outer.min.x), grid(outer.min.y)),
        egui::pos2(grid(outer.max.x), grid(outer.max.y)),
    );
    RectShape::new(rect, 0, path.fill, stroke, egui::StrokeKind::Inside)
}

/// The bars `shapes` hold, in the order egui drew them: the horizontal one first.
fn bars(shapes: &[egui::epaint::ClippedShape]) -> Vec<Drawn> {
    let rect = |shape: &Shape| match shape {
        Shape::Rect(rect) => Some(rect.clone()),
        Shape::Path(path) => Some(path_box(path)),
        _ => None,
    };
    shapes
        .windows(2)
        .filter_map(|pair| {
            let (Shape::Vec(track), Shape::Vec(handle)) = (&pair[0].shape, &pair[1].shape) else {
                return None;
            };
            let (groove, fill) = (rect(track.first()?)?, rect(handle.first()?)?);
            // a theme without a line has the fill alone
            let line = handle.get(1).and_then(rect).unwrap_or(fill.clone());
            groove.rect.contains_rect(line.rect).then(|| Drawn {
                groove: groove.rect,
                track: groove.fill,
                lines: track[1..]
                    .iter()
                    .filter_map(rect)
                    .map(|band| (band.rect, band.fill))
                    .collect(),
                handle: line.rect,
                fill: fill.fill,
                line: line.stroke,
            })
        })
        .collect()
}

/// A view of 200 by 200 points, its content 600 by 600, in the theme's scroll bars.
struct View {
    ctx: Context,
    focused: bool,
    content: egui::Vec2,
    /// The view's id, its offset and whether a bar was pressed, in the last pass.
    id: egui::Id,
    offset: egui::Vec2,
    pressed: bool,
}

impl View {
    fn new(r: &ResolvedTheme, focused: bool) -> Self {
        let mut view = Self {
            ctx: installed(r),
            focused,
            content: vec2(100.0, 600.0),
            id: egui::Id::NULL,
            offset: egui::Vec2::ZERO,
            pressed: false,
        };
        for n in 0..4 {
            view.at(f64::from(n) * 10.0 - 1000.0, vec![]);
        }
        view
    }

    fn pass(&mut self, ms: f64, events: Vec<Event>) -> Vec<egui::epaint::ClippedShape> {
        let input = egui::RawInput {
            time: Some(2.0 + ms / 1000.0),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
            events,
            focused: true,
            ..Default::default()
        };
        let mut out = self.ctx.clone().run_ui(input, |ui| {
            ui.scope_builder(egui::UiBuilder::new().max_rect(VIEW), |ui| {
                let area = ScrollArea::both().auto_shrink(false);
                let shown = ui.native_scroll(area, self.focused, |ui| {
                    ui.allocate_space(self.content);
                });
                self.pressed = bar_pressed(ui, shown.id);
                self.offset = shown.state.unclamped_offset();
                self.id = shown.id;
            });
        });
        out.textures_delta.clear();
        out.shapes
    }

    /// The vertical bar `ms` milliseconds in, after `events`: one pass takes them, a second at
    /// the same moment draws what they did.
    fn at(&mut self, ms: f64, events: Vec<Event>) -> Drawn {
        self.pass(ms, events);
        self.drawn(ms)
    }

    fn drawn(&mut self, ms: f64) -> Drawn {
        let pressed = self.pressed;
        let shapes = self.pass(ms, vec![]);
        self.pressed = pressed;
        let mut bars = bars(&shapes);
        assert_eq!(bars.len(), 1, "{bars:?}");
        bars.remove(0)
    }
}

fn to(pos: Pos2) -> Vec<Event> {
    vec![Event::PointerMoved(pos)]
}

fn button(pos: Pos2, pressed: bool) -> Vec<Event> {
    vec![Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }]
}

/// The theme's handle at `state`: its fill and its line.
fn look(r: &ResolvedTheme, state: S) -> (Color32, Stroke) {
    let part = r
        .scrollbar
        .thumb(StyleQuery::new(state).orientation(Orientation::Vertical));
    let fill = crate::fill_color(&part).expect("a fill");
    let color = crate::stroke_color_of(&part).expect("a line");
    let width = crate::stroke_width_of(&part).expect("a width");
    (fill, Stroke::new(width, color))
}

/// T18 (i), backlog 1999's S2 and S4, kde-more.md K199 and K206: the handle of a view with the focus and
/// of one without it, at rest, with the pointer on the bar beside it, on it and held, also where
/// the pointer left it meanwhile; fill and line half-way there and back.
#[test]
fn the_handle_is_the_focused_view_s_or_not() {
    let r = kde(&ThemeContext::light());
    for (focused, of) in [(true, S::NONE), (false, S::UNFOCUSED_VIEW)] {
        let mut view = View::new(&r, focused);
        let rest = view.at(0.0, to(AWAY));
        let at = |state: S| look(&r, of | state);
        let same = |drawn: &Drawn, state: S, what: &str| {
            assert_eq!((drawn.fill, drawn.line), at(state), "{focused} {what}");
        };
        same(&rest, S::NONE, "at rest");
        let on = rest.handle.center();
        let beside = pos2(rest.groove.center().x, rest.groove.bottom() - 2.0);
        let (over, bar) = (S::HOVER | S::HOVER_WITHIN, S::HOVER_WITHIN);

        view.at(100.0, to(beside));
        same(&view.at(300.0, vec![]), bar, "beside the handle");
        view.at(400.0, to(on));
        let half = view.at(450.0, vec![]);
        // Breeze's focused handle with the pointer on the bar is its hovered one
        if !focused {
            assert_ne!((half.fill, half.line), at(bar));
            assert_ne!((half.fill, half.line), at(over));
        }
        same(&view.at(600.0, vec![]), over, "on the handle");

        // back: half of the way at half of the time, and gone at its end
        view.at(700.0, to(AWAY));
        let back = view.at(750.0, vec![]);
        assert_ne!((back.fill, back.line), at(over));
        assert_ne!((back.fill, back.line), at(S::NONE));
        same(&view.at(900.0, vec![]), S::NONE, "left");

        // held, it keeps the hovered look wherever the pointer is
        view.at(1000.0, to(on));
        view.at(1200.0, button(on, true));
        assert!(view.pressed, "a press on the bar is told");
        let held = S::PRESSED | over;
        same(&view.at(1400.0, vec![]), held, "held");
        let far = pos2(AWAY.x, on.y);
        same(&view.at(1600.0, to(far)), held, "held, the pointer away");
        assert!(!view.pressed);
        // and released there it fades at once to the look without the pointer
        view.at(1700.0, button(far, false));
        let leaving = view.at(1750.0, vec![]);
        assert_ne!((leaving.fill, leaving.line), at(over));
        same(&view.at(1900.0, vec![]), S::NONE, "released outside");
    }
}

/// The bar of a disabled view is asked with `DISABLED`, its track and its handle, which still
/// lightens under the pointer and takes no press.
#[test]
fn a_disabled_views_bar_is_the_disabled_one() -> Result<(), Box<dyn std::error::Error>> {
    let mut patch = String::from("[widgets.scrollbar]\noverlay_mode = false\n");
    for (states, track, thumb) in [
        ("", "#101010", "#202020"),
        ("\"hover\"", "#101010", "#303030"),
        ("\"disabled\"", "#404040", "#505050"),
        ("\"disabled\", \"hover\"", "#404040", "#606060"),
    ] {
        patch.push_str(&format!(
            "[[widgets.scrollbar.rules]]\nstates = [{states}]\n\
             track.fill = \"{track}\"\nthumb.fill = \"{thumb}\"\n"
        ));
    }
    let patch = native_theme::ThemePatch::from_toml(&patch)?;
    let theme = Theme::preset(Preset::KdeBreeze).with_patch(patch);
    let r = theme.resolve(&ThemeContext::light());
    let ctx = installed(&r);
    let pass = |ms: f64, events: Vec<Event>| {
        let input = egui::RawInput {
            time: Some(2.0 + ms / 1000.0),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
            events,
            focused: true,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            ui.disable();
            ui.scope_builder(egui::UiBuilder::new().max_rect(VIEW), |ui| {
                let area = ScrollArea::vertical().auto_shrink(false);
                ui.native_scroll(area, true, |ui| ui.allocate_space(vec2(100.0, 600.0)));
            });
        });
        out.textures_delta.clear();
        bars(&out.shapes).pop()
    };
    let grey = |drawn: &Drawn| (drawn.track.r(), drawn.fill.r());
    for n in 0..4 {
        let _ = pass(f64::from(n), to(AWAY));
    }
    let rest = pass(1000.0, vec![]).ok_or("no bar")?;
    let stated = |state| {
        let query = StyleQuery::new(state).orientation(Orientation::Vertical);
        crate::fill_color(&r.scrollbar.thumb(query)).map(|fill| fill.r())
    };
    let off = stated(S::DISABLED).ok_or("no fill")?;
    let over = stated(S::DISABLED | S::HOVER | S::HOVER_WITHIN).ok_or("no fill")?;
    assert!(off != over, "the premise");
    let faded = |of: u8, drawn: u8| of.abs_diff(drawn) <= 1;
    assert!(
        faded(0x40, grey(&rest).0) && faded(off, grey(&rest).1),
        "{rest:?}"
    );
    let on = rest.handle.center();
    let _ = pass(1100.0, to(on));
    let _ = pass(1500.0, vec![]);
    let hovered = pass(1600.0, vec![]).ok_or("no bar")?;
    assert!(faded(over, grey(&hovered).1), "{hovered:?}");
    let _ = pass(1700.0, button(on, true));
    let _ = pass(1800.0, to(on + vec2(0.0, 40.0)));
    let held = pass(2000.0, vec![]).ok_or("no bar")?;
    assert_eq!(held.handle, rest.handle, "it does not scroll");
    Ok(())
}

/// The fade of a part that states a transition and no fades: there and back over it.
#[test]
fn a_handle_with_a_transition_fades_both_ways() {
    let patch = native_theme::ThemePatch::from_toml(
        "[widgets.scrollbar]\noverlay_mode = false\n\
         [[widgets.scrollbar.rules]]\nstates = []\nthumb.fill = \"#000000\"\n\
         thumb.transition = { duration_ms = 100, delay_ms = 0, timing = \"linear\" }\n\
         [[widgets.scrollbar.rules]]\nstates = [\"hover\"]\nthumb.fill = \"#c80000\"\n\
         [[widgets.scrollbar.rules]]\nstates = [\"pressed\"]\nthumb.fill = \"#0000c8\"\n",
    )
    .expect("the patch");
    let theme = Theme::preset(Preset::Windows11).with_patch(patch);
    let r = theme.resolve(&ThemeContext::light());
    let part = r.scrollbar.thumb(StyleQuery::new(S::NONE));
    assert_eq!(
        part.stated_fades(),
        None,
        "the part states a transition alone"
    );
    let mut view = View::new(&r, true);
    let rest = view.at(0.0, to(AWAY));
    assert_eq!(rest.fill, Color32::BLACK);
    let on = rest.handle.center();
    let half_way = |fill: Color32| {
        assert!((90..=110).contains(&fill.r()), "half-way: {fill:?}");
        assert_eq!((fill.g(), fill.b()), (0, 0));
    };
    view.at(100.0, to(on));
    half_way(view.at(150.0, vec![]).fill);
    assert_eq!(view.at(250.0, vec![]).fill, Color32::from_rgb(200, 0, 0));
    view.at(300.0, to(AWAY));
    half_way(view.at(350.0, vec![]).fill);
    assert_eq!(view.at(450.0, vec![]).fill, Color32::BLACK);
    view.at(500.0, to(on));
    let held = view.at(700.0, button(on, true));
    assert_eq!(held.fill, Color32::from_rgb(0, 0, 200), "pressed at once");
}

/// K212: a press on the bar gives the view the focus, and it keeps it through the release, on the
/// bar and beside it; a click beside the view takes it away.
#[test]
fn a_press_on_the_bar_focuses_the_view() {
    let r = kde(&ThemeContext::light());
    let ctx = installed(&r);
    let view = egui::Id::unique("view");
    let mut text = "line\n".repeat(40);
    let mut pass = |n: u32, events: Vec<Event>| {
        let input = egui::RawInput {
            time: Some(f64::from(n) * 0.1),
            focused: true,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
            events,
            ..Default::default()
        };
        let mut groove = Rect::NOTHING;
        let mut out = ctx.run_ui(input, |ui| {
            let area = ScrollArea::vertical().max_height(100.0).auto_shrink(false);
            let shown = ui.native_scroll(area, false, |ui| {
                ui.add(egui::TextEdit::multiline(&mut text).id(view));
            });
            let view_rect = shown.inner_rect;
            groove = view_rect.translate(vec2(view_rect.width(), 0.0));
            scroll_bar_focuses_view(ui, shown.id, view);
        });
        out.textures_delta.clear();
        groove
    };
    let mut groove = Rect::NOTHING;
    for n in 0..10 {
        groove = pass(n, vec![]);
    }
    let on = pos2(groove.left() + 10.0, groove.top() + 10.0);
    let focused = || ctx.memory(egui::Memory::focused) == Some(view);
    assert!(!focused());
    for (n, up) in [(20, on), (30, pos2(390.0, 390.0))] {
        pass(n - 1, to(on));
        pass(n, button(on, true));
        let held = ctx.memory(egui::Memory::focused);
        assert_eq!(held, Some(view), "pressed at {on:?}, pass {n}");
        pass(n + 1, to(up));
        pass(n + 2, button(up, false));
        pass(n + 3, vec![]);
        assert!(focused(), "released at {up:?}");
        let beside = pos2(390.0, 390.0);
        pass(n + 4, button(beside, true));
        pass(n + 5, button(beside, false));
        pass(n + 6, vec![]);
        assert!(!focused(), "clicked beside it");
    }
}

/// In a view shorter than the theme's least handle egui's first one is longer than the bar, and
/// still drawn as the theme's.
#[test]
fn a_handle_longer_than_its_bar_is_the_themes() {
    let r = kde(&ThemeContext::light());
    let ctx = installed(&r);
    let mut shown = Vec::new();
    for n in 0..4 {
        let input = egui::RawInput {
            time: Some(f64::from(n)),
            focused: true,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let least = ui.spacing().scroll.handle_min_length;
            let area = ScrollArea::vertical()
                .max_height(0.5 * least)
                .min_scrolled_height(0.0)
                .auto_shrink(false);
            ui.native_scroll(area, true, |ui| ui.allocate_space(vec2(100.0, 600.0)));
        });
        out.textures_delta.clear();
        shown = out.shapes;
    }
    let (fill, line) = look(&r, S::NONE);
    let themed = shown.iter().any(|s| match &s.shape {
        Shape::Vec(handle) => handle.iter().any(|shape| {
            let box_ = match shape {
                Shape::Rect(box_) => box_.clone(),
                Shape::Path(path) => path_box(path),
                _ => return false,
            };
            box_.fill == fill || box_.stroke == line
        }),
        _ => false,
    });
    assert!(themed, "{shown:?}");
}

/// A theme that keeps the wheel in a view at its end: egui hands it on, which is noted.
#[test]
fn a_view_that_keeps_the_wheel_is_noted() {
    let patch = native_theme::ThemePatch::from_toml("[layout]\nscroll_chaining = false\n")
        .expect("the patch");
    let theme = Theme::preset(Preset::KdeBreeze).with_patch(patch);
    let r = theme.resolve(&ThemeContext::light());
    let atlas = crate::to_theme(&r, &r, &r, &r).expect("the theme");
    let path = "layout.scroll_chaining";
    assert!(atlas.notes().contains(&crate::Note::Unmapped { path }));
}

/// T18 (i): the track is the whole groove, 21 px, in the theme's fill with one line at its content's
/// side, inside it: the left also from right to left, where egui's bar stays at the right; a
/// horizontal bar's at its top. The bar of content that no longer scrolls has none.
#[test]
fn the_track_line_is_on_the_inner_side() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = kde(&ThemeContext::light().with_direction(direction));
        let mut view = View::new(&r, true);
        let bar = view.at(0.0, to(AWAY));
        let groove = Rect::from_min_max(pos2(199.0, 20.0), VIEW.max);
        assert_eq!(bar.groove, groove, "{direction:?}");
        let part = r
            .scrollbar
            .track(StyleQuery::new(S::NONE).orientation(Orientation::Vertical));
        assert_eq!(Some(bar.track), crate::fill_color(&part));
        let color = crate::edge_strokes_of(&part)
            .into_iter()
            .flatten()
            .next()
            .expect("the theme's line")
            .color;
        let inner = Rect::from_x_y_ranges(199.0..=200.0, groove.y_range());
        assert_eq!(bar.lines, vec![(inner, color)], "{direction:?}");
        // K172: the groove's columns 7 to 14, whole pixels at scale 2 too
        assert_eq!(bar.handle.x_range(), egui::Rangef::new(206.0, 214.0));
    }
    let r = kde(&ThemeContext::light());
    let mut view = View::new(&r, true);
    view.content = vec2(600.0, 600.0);
    // egui shows a bar that comes over its own animation
    for n in 0..60 {
        view.pass(10.0 * f64::from(n), vec![]);
    }
    let both = bars(&view.pass(700.0, vec![]));
    assert_eq!(both.len(), 2, "{both:?}");
    let across = &both[0];
    assert_eq!(across.groove.height(), 21.0);
    let top = across.groove.top();
    assert_eq!(across.lines.len(), 1);
    assert_eq!(
        across.lines[0].0.y_range(),
        egui::Rangef::new(top, top + 1.0)
    );
    view.content = vec2(100.0, 100.0);
    for n in 0..60 {
        view.pass(800.0 + 10.0 * f64::from(n), vec![]);
    }
    assert!(bars(&view.pass(1500.0, vec![])).is_empty());
}

/// The bar's input stays egui's where the handle is redrawn, in both directions: the handle goes
/// with the pointer that holds it, off the bar too, stays after a release there, and the wheel
/// over the bar scrolls the view.
#[test]
fn the_handle_drags_and_the_wheel_scrolls_over_the_bar() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = kde(&ThemeContext::light().with_direction(direction));
        let mut view = View::new(&r, true);
        let rest = view.at(0.0, to(AWAY)).handle;
        let on = rest.center();
        view.at(100.0, to(on));
        view.at(200.0, button(on, true));
        let down = pos2(AWAY.x, on.y + 30.0);
        let dragged = view.at(300.0, to(down)).handle;
        assert_eq!(dragged, rest.translate(vec2(0.0, 30.0)), "{direction:?}");
        let offset = view.offset;
        assert!(offset.y > 0.0 && offset.x == 0.0, "{direction:?}");
        view.at(400.0, button(down, false));
        view.at(500.0, to(AWAY));
        let moved = (view.offset - offset).length();
        assert!(moved < 0.01, "{direction:?}: released beside the bar");
        view.at(600.0, to(on));
        let up = Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, 20.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        };
        view.at(700.0, vec![up]);
        for n in 0..20 {
            view.pass(800.0 + 16.0 * f64::from(n), vec![]);
        }
        let left = view.offset.y;
        assert!(
            (offset.y - 20.0 - left).abs() < 0.5,
            "{direction:?}: {left}"
        );
    }
}

/// K80 and K91: no view of kde-breeze scrolls past its end or fades its content out at an edge,
/// an application's own `ScrollArea` too; under reduced motion none coasts or springs back.
#[test]
fn no_overshoot_and_no_fade_under_kde() {
    let r = kde(&ThemeContext::light());
    let ctx = installed(&r);
    let styles = |ctx: &Context| {
        let atlas = crate::ThemeAtlas::from_ctx(ctx).expect("the atlas");
        let styles = atlas.styles(ctx);
        let cell = styles.cell(Role::Scrollbar, RoleVariant::Normal);
        [ctx.style_of(egui::Theme::Light), cell.clone()]
    };
    for style in styles(&ctx) {
        let scroll = style.spacing.scroll;
        assert!(!scroll.kinetic.rubber_band);
        assert_eq!(scroll.fade.strength, 0.0);
        assert!(scroll.kinetic.decay_time > 0.0, "egui's own coasting");
    }
    for style in styles(&installed(&kde(
        &ThemeContext::light().with_motion(MotionPreference::Reduced)
    ))) {
        assert!(!style.spacing.scroll.kinetic.rubber_band);
        assert_eq!(style.spacing.scroll.kinetic.decay_time, 0.0);
    }

    let mut view = View::new(&r, true);
    let wheel = |phase: egui::TouchPhase| {
        let mut events = to(VIEW.center());
        events.push(Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -200.0),
            phase,
            source: egui::MouseWheelSource::Trackpad,
            modifiers: egui::Modifiers::NONE,
        });
        events
    };
    view.pass(0.0, wheel(egui::TouchPhase::Start));
    let mut farthest = 0.0_f32;
    for n in 1..60 {
        let events = if n < 20 {
            wheel(egui::TouchPhase::Move)
        } else {
            vec![]
        };
        let shapes = view.pass(16.0 * f64::from(n), events);
        farthest = farthest.max(view.offset.y);
        assert!(
            !shapes.iter().any(|s| matches!(s.shape, Shape::Mesh(_))),
            "no fade at an edge"
        );
    }
    assert_eq!(farthest, 400.0, "the end and no further");
}

/// T18 (i): the wheel over an inner view, over its content and over its bar, scrolls it alone
/// until it is at its end, and then the outer one; a notch that still moves the inner one a
/// little is used up there, though egui spreads it over several passes (K127).
#[test]
fn the_wheel_at_the_inner_end_scrolls_the_outer_area() {
    let r = kde(&ThemeContext::light());
    let ctx = installed(&r);
    let mut offsets = [0.0_f32; 2];
    let mut pass = |ms: f64, events: Vec<Event>| {
        let input = egui::RawInput {
            time: Some(2.0 + ms / 1000.0),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
            events,
            ..Default::default()
        };
        let mut groove = Rect::NOTHING;
        let mut out = ctx.run_ui(input, |ui| {
            // as wide as there is room for, so each bar stands at its view's right end
            let area = |height: f32| {
                ScrollArea::vertical()
                    .max_height(height)
                    .auto_shrink([false, true])
            };
            let outer = ui.native_scroll(area(200.0).id_salt("outer"), false, |ui| {
                let inner = ui.native_scroll(area(100.0).id_salt("inner"), true, |ui| {
                    ui.allocate_space(vec2(100.0, 130.0));
                });
                groove = inner.inner_rect;
                ui.allocate_space(vec2(100.0, 600.0));
                inner.state.unclamped_offset().y
            });
            offsets = [outer.inner, outer.state.unclamped_offset().y];
        });
        out.textures_delta.clear();
        (offsets, groove)
    };
    for n in 0..4 {
        pass(f64::from(n), vec![]);
    }
    let (_, inner) = pass(10.0, vec![]);
    for (start, at) in [
        (100.0, inner.center()),
        (10_000.0, pos2(inner.right() + 10.0, inner.center().y)),
    ] {
        let notch = |by: f32| {
            let mut events = to(at);
            events.push(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, by),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            });
            events
        };
        let mut ms = start;
        let mut wheel = |by: f32| {
            let mut got = pass(ms, notch(by)).0;
            for _ in 0..40 {
                ms += 16.0;
                got = pass(ms, vec![]).0;
            }
            ms += 16.0;
            got.map(f32::round)
        };
        let [inner, outer] = wheel(-20.0);
        assert_eq!((inner, outer), (20.0, 0.0), "only the inner one at {at:?}");
        let [inner, outer] = wheel(-20.0);
        assert_eq!((inner, outer), (30.0, 0.0), "to its end alone at {at:?}");
        let [inner, outer] = wheel(-20.0);
        assert_eq!((inner, outer), (30.0, 20.0), "then the outer at {at:?}");
        // and back to the start, for the second place
        wheel(20.0);
        wheel(20.0);
        assert_eq!(wheel(20.0), [0.0, 0.0]);
    }
}

/// The contents are in the caller's style, and a button in them is ringed at its own role's
/// corners, not at the handle's.
#[test]
fn content_keeps_the_caller_s_style_and_ring() {
    let r = kde(&ThemeContext::light());
    let ctx = installed(&r);
    let pass = |inside: bool| {
        let mut got = None;
        for _ in 0..4 {
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(VIEW),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                ui.native_scope(Role::Button, RoleVariant::Normal, |ui| {
                    let caller = std::sync::Arc::clone(ui.style());
                    let add = |ui: &mut egui::Ui| {
                        assert_eq!(**ui.style(), *caller, "the caller's style");
                        ui.button("Press").request_focus();
                    };
                    if inside {
                        ui.native_scroll(ScrollArea::vertical(), true, add);
                    } else {
                        add(ui);
                    }
                });
            });
            out.textures_delta.clear();
            let corners: Vec<egui::CornerRadius> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    Shape::Rect(rect) if rect.stroke.width > 0.0 => Some(rect.corner_radius),
                    _ => None,
                })
                .collect();
            got = Some(corners);
        }
        got.expect("a pass")
    };
    assert_eq!(pass(true), pass(false));
}

/// The contents fade out at an edge with more beyond it as the caller's `Ui` says: not at all
/// where it turned egui's fade off, under a theme that states nothing of it.
#[test]
fn content_fades_at_an_edge_as_the_caller_says() {
    let mut r = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.layout.scroll_edge_fade = None;
    let ctx = installed(&r);
    let fades = |strength: Option<f32>| {
        let mut meshes = 0;
        for _ in 0..4 {
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(VIEW),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                if let Some(strength) = strength {
                    ui.spacing_mut().scroll.fade.strength = strength;
                }
                ui.native_scroll(ScrollArea::vertical(), true, |ui| {
                    ui.allocate_space(vec2(50.0, 900.0));
                });
            });
            out.textures_delta.clear();
            meshes = out
                .shapes
                .iter()
                .filter(|s| matches!(s.shape, Shape::Mesh(_)))
                .count();
        }
        meshes
    };
    assert_eq!(fades(None), 1, "egui's own fade");
    assert_eq!(fades(Some(0.0)), 0, "the caller's");
}

/// What a widget's own `ScrollArea` shows between [`ScrollBars::begin`] and
/// [`ScrollBars::paint`] is drawn alike, and is told from what else it holds.
#[test]
fn a_widget_s_own_bars_are_found() {
    let r = kde(&ThemeContext::light());
    let ctx = installed(&r);
    let mut shapes = Vec::new();
    // egui shows a bar that comes over its own animation
    for _ in 0..40 {
        let input = egui::RawInput {
            focused: true,
            screen_rect: Some(VIEW),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let own = ScrollBars::begin(ui);
            let out = ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.add(egui::Slider::new(&mut 0.5, 0.0..=1.0));
                ui.add(egui::ProgressBar::new(0.5));
                ui.allocate_space(vec2(50.0, 900.0));
            });
            assert!(!own.paint(ui, out.inner_rect, false));
        });
        out.textures_delta.clear();
        shapes = out.shapes;
    }
    let bars = bars(&shapes);
    assert_eq!(bars.len(), 1, "{bars:?}");
    assert_eq!(bars[0].groove.width(), 21.0);
    assert_eq!((bars[0].fill, bars[0].line), look(&r, S::UNFOCUSED_VIEW));
}

/// The bars of a theme that lays them over the content are egui's in place, width and opacity,
/// in the theme's colours.
#[test]
fn a_floating_bar_keeps_egui_s_opacity() {
    for &preset in Preset::ALL {
        let mut r = Theme::preset(preset).resolve(&ThemeContext::light());
        if !r.scrollbar.overlay_mode {
            continue;
        }
        // what shows the bar is egui's own rule too (`reveal.rs` has the theme's)
        r.scrollbar.reveal = None;
        let ctx = installed(&r);
        let mut alphas = Vec::new();
        for (own, start) in [(false, 0.0), (true, 100.0)] {
            let mut last = None;
            for n in 0..8 {
                let input = egui::RawInput {
                    time: Some(start + f64::from(n)),
                    focused: true,
                    screen_rect: Some(VIEW),
                    events: to(VIEW.center()),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let area = ScrollArea::vertical().id_salt(own).auto_shrink(false);
                    let add = |ui: &mut egui::Ui| ui.allocate_space(vec2(50.0, 900.0));
                    if own {
                        ui.native_scroll(area, true, add);
                    } else {
                        ui.native_scope(Role::Scrollbar, RoleVariant::Normal, |ui| {
                            area.show(ui, add);
                        });
                    }
                });
                out.textures_delta.clear();
                last = out
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        Shape::Rect(rect) => Some((rect.rect, rect.fill)),
                        // the handle's shadow lies under its fill
                        Shape::Vec(inner) => {
                            match inner.iter().find(|shape| !matches!(shape, Shape::Mesh(_))) {
                                Some(Shape::Rect(rect)) => Some((rect.rect, rect.fill)),
                                Some(Shape::Path(path)) => {
                                    let box_ = path_box(path);
                                    Some((box_.rect, box_.fill))
                                }
                                _ => None,
                            }
                        }
                        _ => None,
                    })
                    .next_back();
            }
            alphas.push(last.expect("a handle"));
        }
        let [(place, egui_s), (own, ours)] = alphas[..] else {
            panic!("two bars");
        };
        assert!((place.width() - own.width()).abs() <= 1.0, "{preset:?}");
        let (a, b) = (f32::from(egui_s.a()), f32::from(ours.a()));
        let rest = look_fill(&r, S::UNFOCUSED_VIEW);
        let focused = look_fill(&r, S::NONE);
        if rest == focused {
            assert!((a - b).abs() <= 2.0, "{preset:?}: {egui_s:?} {ours:?}");
        }
        assert!(b > 0.0, "{preset:?}");
    }
}

fn look_fill(r: &ResolvedTheme, state: S) -> Option<Color32> {
    crate::fill_color(
        &r.scrollbar
            .thumb(StyleQuery::new(state).orientation(Orientation::Vertical)),
    )
}

/// A handle's corners longer than half its shorter side are cut per axis where the theme states
/// `layout.raster_rule` `QtRaster` (kde-breeze, core round 63), its path's left side running
/// from the corner's 5 down in a box 8 by 40, and to half the shorter side, 4, on both axes as
/// epaint cuts them ([`crate::pixels::epaint_cut`]) where no theme states it.
#[test]
fn a_handles_long_corners_are_cut_per_axis_only_under_qts_raster() -> Result<(), String> {
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(8.0, 40.0));
    let corners = egui::CornerRadius::same(5);
    let line = Stroke::new(1.0, Color32::RED);
    let part = native_theme::PartStyle::default();
    let side = 0.5 * line.width;
    let left_top = |ctx: Context| -> Result<f32, String> {
        let painter = egui::Painter::new(ctx, egui::LayerId::background(), Rect::EVERYTHING);
        let shape = super::path_shape(&painter, (rect, corners), Color32::WHITE, line, &part)
            .ok_or("no path")?;
        let Shape::Vec(shapes) = shape else {
            return Err(format!("{shape:?}"));
        };
        let Some(Shape::Path(path)) = shapes.get(1) else {
            return Err(format!("{shapes:?}"));
        };
        Ok(path
            .points
            .iter()
            .filter(|p| (p.x - side).abs() < 1e-4)
            .map(|p| p.y)
            .fold(f32::INFINITY, f32::min))
    };
    let r = kde(&ThemeContext::light());
    assert_eq!(
        r.layout.raster_rule,
        Some(native_theme::RasterRule::QtRaster)
    );
    let qt = left_top(installed(&r))?;
    assert!((qt - 5.0).abs() < 1e-4, "kde-breeze: {qt}");
    let own = left_top(Context::default())?;
    assert!((own - 4.0).abs() < 1e-4, "no theme: {own}");
    Ok(())
}
