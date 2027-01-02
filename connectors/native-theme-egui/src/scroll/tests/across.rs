//! How wide a bar laid over the content, its groove and its handle are, and where the handle
//! lies, at rest and under the pointer.

use super::*;

/// A view of `preset` whose content goes on below it, or beside it where `horizontal`, its bar
/// shown by egui's own rule.
pub(super) fn view_of(preset: Preset, horizontal: bool) -> (ResolvedTheme, View) {
    let mut r = Theme::preset(preset).resolve(&ThemeContext::light());
    r.scrollbar.reveal = None;
    let view = View {
        ctx: installed(&r),
        focused: true,
        content: if horizontal {
            vec2(600.0, 100.0)
        } else {
            vec2(100.0, 600.0)
        },
        id: egui::Id::NULL,
        offset: egui::Vec2::ZERO,
        pressed: false,
    };
    (r, view)
}

/// The groove and every box the handle is drawn with, `across` the bar: from and to, both from
/// the view's edge.
type Shown = ((f32, f32), Vec<(f32, f32)>);

/// The bar `ms` milliseconds in, after `events`.
fn shown(view: &mut View, horizontal: bool, ms: f64, events: Vec<Event>) -> Shown {
    let across = |rect: Rect| {
        if horizontal {
            (VIEW.bottom() - rect.bottom(), VIEW.bottom() - rect.top())
        } else {
            (VIEW.right() - rect.right(), VIEW.right() - rect.left())
        }
    };
    view.pass(ms, events);
    let shapes = view.pass(ms, vec![]);
    shapes
        .windows(2)
        .find_map(|pair| match (&pair[0].shape, &pair[1].shape) {
            (Shape::Rect(groove), Shape::Vec(handle)) => {
                let boxes = handle.iter().filter_map(|shape| match shape {
                    Shape::Rect(rect) => Some(across(rect.rect)),
                    Shape::Path(path) => Some(across(path_box(path).rect)),
                    _ => None,
                });
                Some((across(groove.rect), boxes.collect()))
            }
            _ => None,
        })
        .expect("a bar over the content")
}

/// The bar a second after the pointer went to `pos`.
pub(super) fn settled(view: &mut View, horizontal: bool, ms: f64, pos: Pos2) -> Shown {
    view.pass(ms, to(pos));
    for n in 1..10 {
        view.pass(ms + 100.0 * f64::from(n), vec![]);
    }
    shown(view, horizontal, ms + 1000.0, vec![])
}

/// A point on the bar near the start of its handle, `from_edge` from the view's edge.
fn on_bar(horizontal: bool, from_edge: f32) -> Pos2 {
    if horizontal {
        pos2(VIEW.left() + 24.0, VIEW.bottom() - from_edge)
    } else {
        pos2(VIEW.right() - from_edge, VIEW.top() + 24.0)
    }
}

fn close(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01
}

/// A box moved to whole pixels, as `box_shape` lays the handle: its width stays, its place is
/// within half a pixel.
fn laid(boxes: &[(f32, f32)], want: (f32, f32)) -> bool {
    boxes.iter().any(|drawn| {
        ((drawn.1 - drawn.0) - (want.1 - want.0)).abs() < 0.01 && (drawn.0 - want.0).abs() <= 0.51
    })
}

/// The groove and the handle of every preset whose bars lie over the content, in both
/// directions: as wide as the theme states at rest and under the pointer, and where its
/// platform has them: adwaita's handle 3 in the middle of 11 and 8 in the middle of 24 on a
/// trough of 8 (gnome-rows.md GN-84.19), windows-11's 2 and 6, both 3 from the edge. Without the
/// code the handle under the pointer is as wide as the whole bar, and at the edge in both.
#[test]
fn a_floating_bar_is_as_wide_as_the_theme_states_at_rest_and_under_the_pointer() {
    let mut seen = Vec::new();
    for &preset in Preset::ALL {
        for horizontal in [false, true] {
            let (r, mut view) = view_of(preset, horizontal);
            if !r.scrollbar.overlay_mode {
                continue;
            }
            let (orientation, axis) = if horizontal {
                (Orientation::Horizontal, 1)
            } else {
                (Orientation::Vertical, 0)
            };
            let widths = |state: S| {
                let query = StyleQuery::new(state).orientation(orientation);
                let bar = r.scrollbar.track(query).min_size[axis].expect("a bar's width");
                let handle = r.scrollbar.thumb(query).min_size[axis].expect("a handle's");
                (bar, handle)
            };
            let (rest, wide) = (widths(S::NONE), widths(S::HOVER | S::HOVER_WITHIN));
            let from = |state: S, (bar, handle): (f32, f32)| {
                let thumb = r
                    .scrollbar
                    .thumb(StyleQuery::new(state).orientation(orientation));
                let (side, margin) = if horizontal {
                    (PartStated::MARGIN_BOTTOM, thumb.margin.bottom)
                } else {
                    (PartStated::MARGIN_RIGHT, thumb.margin.right)
                };
                if thumb.stated.contains(side) {
                    margin
                } else {
                    0.5 * (bar - handle)
                }
            };
            let rest_from = from(S::NONE, rest);
            let wide_from = from(S::HOVER | S::HOVER_WITHIN, wide);
            let groove = |bar: f32| {
                let painted = r
                    .scrollbar
                    .track_painted_width
                    .map_or(bar, |width| width.min(bar));
                (0.5 * (bar - painted), 0.5 * (bar + painted))
            };
            let at = format!("{preset:?}, horizontal {horizontal}");

            let (track, handle) = settled(&mut view, horizontal, 0.0, VIEW.center());
            let want = (rest_from, rest_from + rest.1);
            assert!(close(track, groove(rest.0)), "{at}, at rest: {track:?}");
            assert!(laid(&handle, want), "{at}, at rest: {handle:?}, {want:?}");

            // onto the bar, then along with its handle
            settled(&mut view, horizontal, 2000.0, on_bar(horizontal, 5.0));
            let on = on_bar(horizontal, wide_from + 0.5 * wide.1);
            let (track, handle) = settled(&mut view, horizontal, 4000.0, on);
            let want = (wide_from, wide_from + wide.1);
            assert!(close(track, groove(wide.0)), "{at}, pointed: {track:?}");
            assert!(laid(&handle, want), "{at}, pointed: {handle:?}, {want:?}");

            // and back
            let (_, handle) = settled(&mut view, horizontal, 6000.0, VIEW.center());
            let want = (rest_from, rest_from + rest.1);
            assert!(laid(&handle, want), "{at}, left: {handle:?}, {want:?}");

            if !horizontal {
                match preset {
                    Preset::Adwaita => {
                        assert_eq!((rest_from, rest.1), (4.0, 3.0));
                        assert_eq!((wide_from, wide.1), (8.0, 8.0));
                        assert_eq!(groove(wide.0), (8.0, 16.0));
                    }
                    Preset::Windows11 => {
                        assert_eq!((rest_from, rest.1), (3.0, 2.0));
                        assert_eq!((wide_from, wide.1), (3.0, 6.0));
                    }
                    _ => {}
                }
                seen.push(preset);
            }
        }
    }
    assert!(seen.contains(&Preset::Adwaita) && seen.contains(&Preset::Windows11));
}

/// `preset` resolved in `direction` with the patch `patch`.
pub(super) fn patched(preset: Preset, patch: &str, direction: Direction) -> ResolvedTheme {
    let patch = native_theme::ThemePatch::from_toml(patch).unwrap();
    let theme = Theme::preset(preset).with_patch(patch);
    theme.resolve(&ThemeContext::light().with_direction(direction))
}

/// The margins a rule states for every state, each side another.
const MARGINS: &str = "[[widgets.scrollbar.rules]]\n\
    thumb.margin = { top = 9.0, right = 1.0, bottom = 2.0, left = 4.0 }\n";

/// A handle over the content stands as far from the view's edge as the margin it states on that
/// side, at rest and under the pointer: 1 on the right of an upright bar, 4 on the left from right
/// to left, where egui keeps the bar at the right, 2 at the bottom of a flat one. Without the code
/// it is 3 from it in every one of them, in the middle of the widened bar.
#[test]
fn a_floating_handle_stands_at_its_stated_margin() {
    for (horizontal, direction, want) in [
        (false, Direction::Ltr, 1.0),
        (false, Direction::Rtl, 4.0),
        (true, Direction::Ltr, 2.0),
        (true, Direction::Rtl, 2.0),
    ] {
        let mut r = patched(Preset::Windows11, MARGINS, direction);
        assert!(r.scrollbar.overlay_mode, "the premise");
        r.scrollbar.reveal = None;
        let (_, mut view) = view_of(Preset::Windows11, horizontal);
        view.ctx = installed(&r);
        let at = format!("{direction:?}, horizontal {horizontal}");
        let (_, handle) = settled(&mut view, horizontal, 0.0, VIEW.center());
        assert!(
            handle.iter().any(|drawn| close(*drawn, (want, want + 2.0))),
            "{at}, at rest: {handle:?}"
        );
        settled(&mut view, horizontal, 2000.0, on_bar(horizontal, 5.0));
        let on = on_bar(horizontal, want + 3.0);
        let (_, handle) = settled(&mut view, horizontal, 4000.0, on);
        assert!(
            handle.iter().any(|drawn| close(*drawn, (want, want + 6.0))),
            "{at}, pointed: {handle:?}"
        );
    }
}

/// What `r` states at the two ends of a bar: the groove's margin, its padding and the handle's
/// margin.
pub(super) fn ends_of(r: &ResolvedTheme, horizontal: bool) -> [(f32, f32); 3] {
    type Ends = fn(&native_theme::Edges) -> (f32, f32);
    let (orientation, ends): (_, Ends) = if horizontal {
        (Orientation::Horizontal, |edges| (edges.left, edges.right))
    } else {
        (Orientation::Vertical, |edges| (edges.top, edges.bottom))
    };
    let query = StyleQuery::new(S::NONE).orientation(orientation);
    let (track, thumb) = (r.scrollbar.track(query), r.scrollbar.thumb(query));
    [
        ends(&track.margin),
        ends(&track.padding),
        ends(&thumb.margin),
    ]
}

/// What the handle of a bar runs in, in a view 200 long: from and to, both from its start.
pub(super) fn run_of(r: &ResolvedTheme, horizontal: bool) -> (f32, f32) {
    let [groove, run, _] = ends_of(r, horizontal);
    (groove.0 + run.0, 200.0 - groove.1 - run.1)
}

/// How far from the view's edge a press is on the handle: egui senses a bar beside the content in
/// the handle's strip alone, which the middle of kde-breeze's groove of 21 lies in, and one over
/// the content in all of it.
pub(super) fn on_handle(r: &ResolvedTheme) -> f32 {
    if r.scrollbar.overlay_mode { 2.0 } else { 10.5 }
}

/// The groove and the handle of the one bar of `shapes`, along it: from and to, both from the start
/// of the view.
pub(super) fn along(shapes: &[egui::epaint::ClippedShape], horizontal: bool) -> [(f32, f32); 2] {
    let ends = |shape: &Shape| {
        let boxes = match shape {
            Shape::Vec(shapes) => shapes.clone(),
            shape => vec![shape.clone()],
        };
        let all = boxes.iter().filter_map(|shape| match shape {
            Shape::Rect(rect) => Some(rect.rect),
            Shape::Path(path) => Some(path_box(path).rect),
            _ => None,
        });
        let whole = all.reduce(|a, b| a.union(b))?;
        Some(if horizontal {
            (whole.left() - VIEW.left(), whole.right() - VIEW.left())
        } else {
            (whole.top() - VIEW.top(), whole.bottom() - VIEW.top())
        })
    };
    // the last pair: the content's own rectangle stands before a groove of several shapes
    let bar = shapes.windows(2).rev().find_map(|pair| {
        let is_handle = matches!(pair[1].shape, Shape::Vec(_));
        let bar = [ends(&pair[0].shape)?, ends(&pair[1].shape)?];
        is_handle.then_some(bar)
    });
    bar.expect("a bar")
}

/// The groove ends as far inside the view's ends as its margin there states, 3 above and 5 below
/// of an upright bar, 7 at the left and 11 at the right of a flat one, beside the content and over
/// it, and the handle runs from the one to the other, as much shorter as the groove is. Where none
/// is stated the groove is as long as the view. Without the code it is so with the margins too.
#[test]
fn a_groove_ends_at_its_stated_margins_and_the_handle_runs_within_it() {
    const ENDS: &str = "[[widgets.scrollbar.rules]]\norientation = \"vertical\"\n\
        track.margin = { top = 3.0, right = 0.0, bottom = 5.0, left = 0.0 }\n\
        [[widgets.scrollbar.rules]]\norientation = \"horizontal\"\n\
        track.margin = { top = 0.0, right = 11.0, bottom = 0.0, left = 7.0 }\n";
    for preset in [Preset::KdeBreeze, Preset::Windows11] {
        for (horizontal, patch, start, end) in [
            (false, ENDS, 3.0, 5.0),
            (true, ENDS, 7.0, 11.0),
            (false, "", 0.0, 0.0),
            (true, "", 0.0, 0.0),
        ] {
            let mut r = patched(preset, patch, Direction::Ltr);
            r.scrollbar.reveal = None;
            let (_, mut view) = view_of(preset, horizontal);
            view.ctx = installed(&r);
            let at = format!("{preset:?}, horizontal {horizontal}, {start}");
            let near = |a: f32, b: f32| (a - b).abs() <= 0.51;
            let [_, _, own] = ends_of(&r, horizontal);
            let (first, last) = run_of(&r, horizontal);
            // the view's 200 of 600, or the theme's least length
            let long = ((last - first) / 3.0).max(r.scrollbar.min_thumb_length);

            for n in 0..10 {
                view.pass(100.0 * f64::from(n), to(VIEW.center()));
            }
            let [groove, handle] = along(&view.pass(1500.0, vec![]), horizontal);
            assert!(close(groove, (start, 200.0 - end)), "{at}: {groove:?}");
            assert!(near(handle.0, first + own.0), "{at}: {handle:?}");
            assert!(near(handle.1, first + long - own.1), "{at}: {handle:?}");

            let on = if horizontal {
                pos2(VIEW.left() + last - 1.0, VIEW.bottom() - on_handle(&r))
            } else {
                pos2(VIEW.right() - on_handle(&r), VIEW.top() + last - 1.0)
            };
            view.pass(2000.0, to(on));
            view.pass(2010.0, button(on, true));
            view.pass(2020.0, button(on, false));
            view.pass(2030.0, vec![]);
            let most = if horizontal {
                view.offset.x
            } else {
                view.offset.y
            };
            assert!((most - 400.0).abs() < 0.01, "{at}: {:?}", view.offset);
            let [_, handle] = along(&view.pass(2040.0, vec![]), horizontal);
            assert!(near(handle.1, last - own.1), "{at}, at the end: {handle:?}");
            assert!(near(handle.0, last - long + own.0), "{at}: {handle:?}");
        }
    }
}

/// The handle has the layers its theme states in its state round it, under its fill: macOS 15's
/// line of 1 under the pointer alone (MAC-60.45), adwaita's always, macOS 26's none. Without the
/// code there is none.
#[test]
fn a_handle_has_its_stated_layers_round_it() {
    for (preset, want) in [
        (Preset::MacosMonterey, [false, true]),
        (Preset::Adwaita, [true, true]),
        (Preset::MacosTahoe, [false, false]),
    ] {
        let (r, mut view) = view_of(preset, false);
        let states = [S::NONE, S::HOVER | S::HOVER_WITHIN];
        for (((state, pos), stated), start) in states
            .into_iter()
            // on macOS 15's handle, 2 to 9 from the edge, and on adwaita's, 8 to 16
            .zip([VIEW.center(), on_bar(false, 8.5)])
            .zip(want)
            .zip([0.0, 2000.0])
        {
            let at = format!("{preset:?}, {state:?}");
            let part = r
                .scrollbar
                .thumb(StyleQuery::new(state).orientation(Orientation::Vertical));
            let layers = part.shadows.as_deref().unwrap_or_default();
            assert_eq!(layers.len(), usize::from(stated), "{at}: the theme's");
            for n in 0..10 {
                view.pass(start + 100.0 * f64::from(n), to(pos));
            }
            let shapes = view.pass(start + 1000.0, vec![]);
            // a groove beside the content is a `Vec` too, before the handle
            let handle = shapes.iter().rev().find_map(|drawn| match &drawn.shape {
                Shape::Vec(handle) => Some(handle.clone()),
                _ => None,
            });
            let handle = handle.expect("a handle");
            let meshes = handle
                .iter()
                .filter(|shape| matches!(shape, Shape::Mesh(_)));
            assert_eq!(meshes.count(), usize::from(stated), "{at}: {handle:?}");
            let Some(Shape::Mesh(mesh)) = handle.first() else {
                continue;
            };
            let fill = match &handle[1] {
                Shape::Rect(rect) => rect.rect,
                Shape::Path(path) => path_box(path).rect,
                shape => panic!("{at}: {shape:?}"),
            };
            let bounds = mesh.calc_bounds();
            for (edge, own) in [
                (fill.left() - bounds.left(), "left"),
                (bounds.right() - fill.right(), "right"),
                (fill.top() - bounds.top(), "top"),
                (bounds.bottom() - fill.bottom(), "bottom"),
            ] {
                assert!((edge - 1.0).abs() <= 0.51, "{at}: {edge} at the {own}");
            }
        }
    }
}

/// One whose theme states no margin is in the middle of its bar, in one as wide at rest as under
/// the pointer too. Without the code it is as far from the edge as the widened one: 6.5.
#[test]
fn a_floating_handle_without_a_margin_is_in_the_middle() {
    let widths = "[widgets.scrollbar]\noverlay_mode = true\n\
        [[widgets.scrollbar.rules]]\n\
        thumb.stroke = \"none\"\nthumb.min_size = [4.0, \"none\"]\n\
        [[widgets.scrollbar.rules]]\nstates = [\"hover\"]\n\
        thumb.min_size = [8.0, \"none\"]\n";
    let mut r = patched(Preset::KdeBreeze, widths, Direction::Ltr);
    r.scrollbar.reveal = None;
    let (_, mut view) = view_of(Preset::Windows11, false);
    view.ctx = installed(&r);
    let (track, handle) = settled(&mut view, false, 0.0, VIEW.center());
    assert!(close(track, (0.0, 21.0)), "{track:?}");
    assert!(laid(&handle, (8.5, 12.5)), "{handle:?}");
}

/// A handle beside the content too, in the room egui takes the press of it in: 1 from the view's
/// edge, 4 from right to left, in kde-breeze's groove of 21. Without the code it is beside the
/// middle, 6 from the edge, and a press on it there moves nothing.
#[test]
fn a_handle_beside_the_content_stands_at_its_stated_margin() {
    for (direction, want) in [(Direction::Ltr, 1.0), (Direction::Rtl, 4.0)] {
        let mut view = View::new(&patched(Preset::KdeBreeze, MARGINS, direction), true);
        let bar = view.at(0.0, to(AWAY));
        assert_eq!(bar.groove.width(), 21.0, "{direction:?}");
        let from = VIEW.right() - bar.handle.right();
        assert!((from - want).abs() < 0.01, "{direction:?}: {from}");
        assert_eq!(bar.handle.width(), 8.0, "{direction:?}");
        let on = pos2(bar.handle.right() - 1.0, bar.handle.center().y);
        view.at(100.0, to(on));
        view.at(110.0, button(on, true));
        view.at(120.0, to(on + vec2(0.0, 40.0)));
        assert!(view.offset.y > 0.0, "{direction:?}: {:?}", view.offset);
    }
}

/// The bar widens over the time the theme states for its handle, adwaita's 200 ms: between its
/// two widths on the way, and there at its end. Without the code the widths change at once.
#[test]
fn a_floating_bar_widens_over_the_stated_time() {
    let (r, mut view) = view_of(Preset::Adwaita, false);
    let query = StyleQuery::new(S::HOVER_WITHIN).orientation(Orientation::Vertical);
    let transition = r.scrollbar.thumb(query).transition.expect("a transition");
    assert_eq!((transition.duration_ms, transition.delay_ms), (200, 0));
    settled(&mut view, false, 0.0, VIEW.center());
    let bar_at = |((from, to), _): Shown| from + to;
    // the trough is as wide at rest as under the pointer, in the middle of the bar
    let start = bar_at(shown(&mut view, false, 2000.0, to(on_bar(false, 5.0))));
    assert_eq!(start, 11.0);
    let mut last = start;
    for ms in [2060.0, 2120.0, 2180.0] {
        let now = bar_at(shown(&mut view, false, ms, vec![]));
        assert!(now > last && now < 24.0, "{now} after {last} at {ms}");
        last = now;
    }
    let end = bar_at(shown(&mut view, false, 2220.0, vec![]));
    assert!((end - 24.0).abs() < 0.01, "{end}");
}

/// A press 1 from the view's edge, which the pointer came straight to, takes the handle where it
/// is, and it goes with the pointer: 40 down from there moves the content by as much of its way.
/// So under every preset whose bars lie over the content, in both directions. Without
/// `ScrollBars::begin`'s widths the press moves nothing under adwaita, and where egui gives it to
/// the handle 3 away (windows-11) the handle's middle jumps to it.
#[test]
fn a_press_at_the_very_edge_drags_a_floating_handle_from_where_it_was_taken() {
    let mut seen = Vec::new();
    for &preset in Preset::ALL {
        for horizontal in [false, true] {
            let (r, mut view) = view_of(preset, horizontal);
            if !r.scrollbar.overlay_mode {
                continue;
            }
            let at = format!("{preset:?}, horizontal {horizontal}");
            let along = |offset: egui::Vec2| if horizontal { offset.x } else { offset.y };
            settled(&mut view, horizontal, 0.0, VIEW.center());
            let edge = on_bar(horizontal, 1.0);
            view.pass(2000.0, to(edge));
            view.pass(2010.0, button(edge, true));
            assert!(view.pressed, "{at}: a press on the bar is told");
            view.pass(2020.0, vec![]);
            assert!(along(view.offset).abs() < 0.01, "{at}: {:?}", view.offset);
            let step = if horizontal {
                vec2(40.0, 0.0)
            } else {
                vec2(0.0, 40.0)
            };
            view.pass(2030.0, to(edge + step));
            view.pass(2040.0, vec![]);
            // the view's 200 of 600, or the theme's least length
            let (first, last) = run_of(&r, horizontal);
            let handle = ((last - first) / 3.0).max(r.scrollbar.min_thumb_length);
            let want = 40.0 * 400.0 / (last - first - handle);
            assert!(
                (along(view.offset) - want).abs() < 0.5,
                "{at}: {:?}, {want}",
                view.offset
            );
            seen.push(preset);
        }
    }
    assert!(seen.contains(&Preset::Adwaita) && seen.contains(&Preset::Windows11));
}

/// A press on the groove 1 from the view's edge moves the handle's middle there, egui's own
/// answer to such a press. Without the code it moves nothing under adwaita.
#[test]
fn a_press_on_the_groove_at_the_very_edge_moves_a_floating_handle() {
    let (r, mut view) = view_of(Preset::Adwaita, false);
    settled(&mut view, false, 0.0, VIEW.center());
    let groove = pos2(VIEW.right() - 1.0, VIEW.top() + 120.0);
    view.pass(2000.0, to(groove));
    view.pass(2010.0, button(groove, true));
    view.pass(2020.0, vec![]);
    let (first, last) = run_of(&r, false);
    let handle = (last - first) / 3.0;
    let want = (120.0 - first - 0.5 * handle) * 400.0 / (last - first - handle);
    assert!((view.offset.y - want).abs() < 0.5, "{:?}", view.offset);
}

/// adwaita's bar covers the 11 it is drawn in at rest: a press 19 from the view's edge, which the
/// widened bar has, stays the content's, and is the bar's once it has widened under the pointer.
/// Without [`super::Bar::sensed_in`] egui takes the first one too and scrolls.
#[test]
fn a_floating_bar_covers_what_it_is_drawn_in_alone() {
    let (_, mut view) = view_of(Preset::Adwaita, false);
    settled(&mut view, false, 0.0, VIEW.center());
    let inside = pos2(VIEW.right() - 19.0, VIEW.bottom() - 20.0);
    view.pass(2000.0, to(inside));
    view.pass(2010.0, button(inside, true));
    assert!(!view.pressed, "the content's");
    view.pass(2020.0, button(inside, false));
    assert_eq!(view.offset, egui::Vec2::ZERO);

    settled(&mut view, false, 3000.0, on_bar(false, 5.0));
    view.pass(5000.0, to(inside));
    view.pass(5010.0, button(inside, true));
    assert!(view.pressed, "the widened bar's");
    view.pass(5020.0, vec![]);
    assert!(view.offset.y > 300.0, "{:?}", view.offset);
}

/// The fill of the groove `ms` milliseconds in, after `events`.
fn groove_fill(view: &mut View, ms: f64, events: Vec<Event>) -> Color32 {
    view.pass(ms, events);
    view.pass(ms, vec![])
        .windows(2)
        .find_map(|pair| match (&pair[0].shape, &pair[1].shape) {
            (Shape::Rect(groove), Shape::Vec(_)) => Some(groove.fill),
            _ => None,
        })
        .expect("a bar over the content")
}

/// The groove under the pointer is filled as the theme states it there, adwaita's trough and
/// windows-11's bar, and not at rest, where both state none; adwaita's comes and goes over the
/// 200 ms its groove states. Without the code it is never drawn.
#[test]
fn a_floating_bars_groove_is_filled_as_the_theme_states_under_the_pointer() {
    for preset in [Preset::Adwaita, Preset::Windows11] {
        let (r, mut view) = view_of(preset, false);
        let fill = |state: S| {
            let query = StyleQuery::new(state).orientation(Orientation::Vertical);
            crate::fill_color(&r.scrollbar.track(query)).expect("a groove's fill")
        };
        let pointed = fill(S::HOVER_WITHIN);
        assert!(fill(S::NONE).a() == 0 && pointed.a() > 0, "the premise");
        settled(&mut view, false, 0.0, VIEW.center());
        let rest = groove_fill(&mut view, 2000.0, vec![]);
        assert_eq!(rest.a(), 0, "{preset:?}, at rest");
        // beside the handle, near the bar's far end
        let on = pos2(VIEW.right() - 5.0, VIEW.bottom() - 20.0);
        groove_fill(&mut view, 2010.0, to(on));
        if preset == Preset::Adwaita {
            let half = groove_fill(&mut view, 2110.0, vec![]);
            assert!(half.a() > 0 && half.a() < pointed.a(), "{half:?}");
        }
        for n in 0..10 {
            view.pass(2200.0 + 100.0 * f64::from(n), vec![]);
        }
        let over = groove_fill(&mut view, 4000.0, vec![]);
        assert_eq!(over, pointed, "{preset:?}, under the pointer");
        settled(&mut view, false, 5000.0, VIEW.center());
        let left = groove_fill(&mut view, 7000.0, vec![]);
        assert_eq!(left.a(), 0, "{preset:?}, left");
    }
}

/// After the view its `Ui` has the scroll style it had before: a `ScrollArea` shown next without
/// the theme's bars keeps the handle's width in it. Without the code its handle is as wide as
/// the whole bar.
#[test]
fn the_ui_has_its_own_scroll_style_again_after_the_bars() {
    let (_, view) = view_of(Preset::Adwaita, false);
    let input = egui::RawInput {
        screen_rect: Some(VIEW),
        ..Default::default()
    };
    let mut out = view.ctx.run_ui(input, |ui| {
        let before = ui.spacing().scroll;
        let own = ScrollBars::begin(ui);
        let held = ui.spacing().scroll;
        assert_eq!((held.bar_width, held.floating_width), (24.0, 24.0));
        assert_eq!((held.bar_inner_margin, held.bar_outer_margin), (0.0, 0.0));
        let out = ScrollArea::vertical().show(ui, |ui| ui.allocate_space(vec2(50.0, 900.0)));
        let _ = own.paint(ui, out.inner_rect, true);
        assert_eq!(ui.spacing().scroll, before);
    });
    out.textures_delta.clear();
}
