//! [`ViewFrame`]: the view inside its round corners, its focus under every
//! preset, its disabled state and its presses. Its fades are tested in
//! `fades.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{Modifiers, MouseButton};
use gpui_component::table::{Column, DataTable, TableDelegate, TableState};

use super::*;
use crate::widgets::ViewFrame;

/// Where the frame lies in a window drawn to pixels, and its size.
const AT: u32 = 10;
const SIZE: [u32; 2] = [120, 80];

/// What a frame drawn to pixels holds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Held {
    Nothing,
    Red,
    Table,
}

/// A table of two columns and more rows than the frame shows.
struct Rows;

impl TableDelegate for Rows {
    fn columns_count(&self, _: &App) -> usize {
        2
    }

    fn rows_count(&self, _: &App) -> usize {
        20
    }

    fn column(&self, ix: usize, _: &App) -> Column {
        Column::new(format!("c{ix}"), "").width(px(60.))
    }

    fn render_td(
        &mut self,
        _: usize,
        _: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        div()
    }
}

/// The pixels of a frame round `held` under Adwaita at scale 1, from `rtl`
/// right to left.
fn drawn(held: Held, rtl: bool) -> impl Fn(u32, u32) -> [u8; 3] {
    drawn_on(held, rtl, false)
}

/// [`drawn`], the frame told its ground, the window's blue, where `ground`
/// ([`ViewFrame::ground`]).
fn drawn_on(held: Held, rtl: bool, ground: bool) -> impl Fn(u32, u32) -> [u8; 3] {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let build: Build = Box::new(move |window, cx| {
        use gpui_component::FocusableExt as _;
        let content = match held {
            Held::Nothing => div().into_any_element(),
            Held::Red => div().size_full().bg(gpui::red()).into_any_element(),
            Held::Table => {
                let state = window
                    .use_keyed_state("rows", cx, |window, cx| TableState::new(Rows, window, cx));
                DataTable::new(&state)
                    .bordered(false)
                    .focus_ring(false)
                    .into_any_element()
            }
        };
        div()
            .size_full()
            .bg(gpui::blue())
            .p(px(AT as f32))
            .child(
                ViewFrame::new("v")
                    .when(ground, |frame| frame.ground(gpui::blue()))
                    .w(px(SIZE[0] as f32))
                    .h(px(SIZE[1] as f32))
                    .child(div().flex_1().min_h_0().child(content)),
            )
            .into_any_element()
    });
    let at = disabled::pixels(&r, rtl, None, build);
    move |x, y| at(AT + x, AT + y)
}

/// Under Adwaita, whose list frame has a radius of 9 and a line of 1 with no
/// padding, what fills the frame and a `DataTable`'s own ground leave the
/// frame's four corners as they are drawn round nothing, from left to right
/// and from right to left.
#[test]
fn a_view_stays_inside_its_frames_round_corners() {
    if disabled::no_gpu() {
        return;
    }
    let part = preset_resolved(Preset::Adwaita, &ThemeContext::light())
        .list
        .container(native_theme::WidgetState::NONE);
    assert_eq!(
        crate::widgets::ring_corners(&part.corners, "corners"),
        Ok([9.0; 4])
    );
    for rtl in [false, true] {
        let empty = drawn(Held::Nothing, rtl);
        for held in [Held::Red, Held::Table] {
            let filled = drawn(held, rtl);
            for (right, bottom) in [(false, false), (true, false), (false, true), (true, true)] {
                let at = |x: u32, y: u32| {
                    (
                        if right { SIZE[0] - 1 - x } else { x },
                        if bottom { SIZE[1] - 1 - y } else { y },
                    )
                };
                for (x, y) in (0..3).flat_map(|x| (0..3).map(move |y| (x, y))) {
                    let (x, y) = at(x, y);
                    assert_eq!(filled(x, y), empty(x, y), "{held:?}, rtl {rtl}: ({x}, {y})");
                }
                if held == Held::Red {
                    let (x, y) = at(5, 5);
                    assert_eq!(filled(x, y), [255, 0, 0], "inside, rtl {rtl}: ({x}, {y})");
                }
            }
        }
    }
}

/// Review 36's S2, ruled: a frame told what lies round it
/// ([`ViewFrame::ground`]) lays any view, a `DataTable` with its square
/// ground too, at the full inner width, on either engine, and its four
/// corners stay as they are drawn round nothing (the pixels past the line's
/// inner edge), from left to right and from right to left; the view fills
/// up to the line at a side's middle and inside the inner arc near a corner.
#[test]
fn a_view_on_a_stated_ground_runs_the_full_inner_width_inside_the_round_corners() {
    if disabled::no_gpu() {
        return;
    }
    for rtl in [false, true] {
        let empty = drawn_on(Held::Nothing, rtl, true);
        let unframed = drawn(Held::Nothing, rtl);
        for held in [Held::Red, Held::Table] {
            let filled = drawn_on(held, rtl, true);
            for (right, bottom) in [(false, false), (true, false), (false, true), (true, true)] {
                let at = |x: u32, y: u32| {
                    (
                        if right { SIZE[0] - 1 - x } else { x },
                        if bottom { SIZE[1] - 1 - y } else { y },
                    )
                };
                // Wholly outside the line's inner arc, 8 round about (9, 9):
                // the pixel's nearest corner more than 8 from its centre.
                for (x, y) in (0..5).flat_map(|x| (0..5).map(move |y| (x, y))) {
                    let near = f32::hypot(8.0 - x as f32, 8.0 - y as f32);
                    if near <= 8.0 {
                        continue;
                    }
                    let (x, y) = at(x, y);
                    assert_eq!(filled(x, y), empty(x, y), "{held:?}, rtl {rtl}: ({x}, {y})");
                    assert_eq!(
                        empty(x, y),
                        unframed(x, y),
                        "the ground changes the empty frame, rtl {rtl}: ({x}, {y})"
                    );
                }
                if held == Held::Red {
                    for (x, y) in [(1, SIZE[1] / 2), (SIZE[0] / 2, 1), (4, 4)] {
                        let (x, y) = at(x, y);
                        assert_eq!(filled(x, y), [255, 0, 0], "rtl {rtl}: ({x}, {y})");
                    }
                }
            }
        }
    }
}

/// A view keeps Breeze's two pixels from the frame's edge, its corner 0.24
/// over the line's inner arc as Breeze's viewport is, uncut; one whose
/// corners would lie over the line (Adwaita's) is cut by the line's inner
/// edge, 8 round, at that edge, where it is cut (GPUI Fast, or rows of
/// parts alone: ruling R-5), else moved in until its corners touch it.
#[test]
fn a_view_is_moved_in_only_from_corners_it_would_lie_over() {
    use crate::widgets::view_frame::Room;
    let part = |preset| {
        preset_resolved(preset, &ThemeContext::light())
            .list
            .container(native_theme::WidgetState::NONE)
    };
    for cuts in [false, true] {
        let room = Room::of(&part(Preset::KdeBreeze), cuts);
        assert_eq!(room.cut, None);
        let full: Vec<f32> = (0..4).map(|ix| room.line[ix] + room.inside[ix]).collect();
        assert!(
            full.iter().all(|side| (side - 2.0).abs() < 0.01),
            "{full:?}"
        );
    }
    let cut = Room::of(&part(Preset::Adwaita), true);
    assert_eq!((cut.inside, cut.cut), ([0.0; 4], Some([8.0; 4])));
    let moved = Room::of(&part(Preset::Adwaita), false);
    assert_eq!(moved.cut, None);
    for side in 0..4 {
        // Where the line's inner arc, 8 round (9, 9), crosses the diagonal.
        let reach = 9.0 - f32::sqrt(32.0);
        let at = moved.line[side] + moved.inside[side];
        assert!((at - reach).abs() < 0.001, "{at} of {reach}");
    }
}

/// A frame round rows that take the focus by a handle, and the handle.
fn framed<'a>(
    cx: &'a mut TestAppContext,
    r: Option<&native_theme::ResolvedTheme>,
    build: impl Fn(ViewFrame) -> ViewFrame + 'static,
) -> (&'a mut VisualTestContext, gpui::FocusHandle) {
    let focus = cx.update(|cx| cx.focus_handle());
    let view = focus.clone();
    cx.update(|cx| {
        gpui_component::init(cx);
        if let Some(r) = r {
            assert_eq!(crate::apply(r, cx), Ok(()), "the theme maps");
        }
    });
    let harness = Harness {
        build: Box::new(move |_, _| {
            let rows = div()
                .flex_1()
                .track_focus(&view)
                .debug_selector(|| "rows".into());
            let frame = ViewFrame::new("v").of_view(&view).size(px(100.));
            div()
                .p(px(20.))
                .child(build(frame).child(rows))
                .into_any_element()
        }),
    };
    let (_, cx) = cx.add_window_view(|_, _| harness);
    redraw(cx);
    (cx, focus)
}

/// What the window's last frame drew.
fn scene(cx: &mut VisualTestContext) -> Vec<gpui::Quad> {
    cx.update(|window, _| scene_read::scene_quads(window))
}

/// Keyboard focus on a view shows under every preset, in both modes, and
/// with no theme a frame draws nothing of its own.
#[gpui::test]
fn a_focused_view_shows_it_under_every_preset(cx: &mut TestAppContext) {
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(*preset, &context);
            let (cx, focus) = framed(cx, Some(&r), |frame| frame);
            fades::pass(cx, 1000);
            let rest = scene(cx);
            cx.simulate_keystrokes("a");
            cx.update(|window, cx| window.focus(&focus, cx));
            redraw(cx);
            fades::pass(cx, 1000);
            let (focused, rest) = (format!("{:?}", scene(cx)), format!("{rest:?}"));
            assert!(focused != rest, "{preset:?}, {:?}", context.scheme);
        }
    }
}

#[gpui::test]
fn without_a_theme_a_frame_draws_nothing(cx: &mut TestAppContext) {
    let (cx, focus) = framed(cx, None, |frame| frame);
    assert!(scene(cx).is_empty(), "{:?}", scene(cx));
    assert_eq!(bounds(cx, "rows").size.height, px(100.), "the rows fill it");
    cx.update(|window, cx| window.focus(&focus, cx));
    redraw(cx);
    assert!(scene(cx).is_empty(), "{:?}", scene(cx));
}

/// A press on the frame's line or its padding gives the view the focus, as
/// in Qt, where the frame is the view's; a disabled view takes none.
#[gpui::test]
fn a_press_on_the_line_focuses_the_view(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let disabled = Rc::new(Cell::new(true));
    let told = disabled.clone();
    let (cx, focus) = framed(cx, Some(&r), move |frame| frame.disabled(told.get()));
    let b = bounds(cx, "v-frame");
    let edge = b.origin + point(px(1.0), b.size.height / 2.0);
    assert!(!bounds(cx, "rows").contains(&edge), "outside the rows");
    for (off, takes) in [(true, false), (false, true)] {
        disabled.set(off);
        cx.update(|window, _| window.refresh());
        redraw(cx);
        cx.simulate_mouse_down(edge, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_up(edge, MouseButton::Left, Modifiers::default());
        redraw(cx);
        let taken = cx.update(|window, _| focus.is_focused(window));
        assert_eq!(taken, takes, "disabled {off}");
    }
}

/// The gate of the frame's press (the gpui audit's row 13, K470): where
/// the theme states no Qt item view (`list.interaction` `None`), a press
/// on an enabled view's line gives the view no focus.
#[gpui::test]
fn without_qt_views_a_press_on_the_line_gives_no_focus(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.list.interaction = None;
    let (cx, focus) = framed(cx, Some(&r), |frame| frame);
    let b = bounds(cx, "v-frame");
    let edge = b.origin + point(px(1.0), b.size.height / 2.0);
    assert!(!bounds(cx, "rows").contains(&edge), "outside the rows");
    cx.simulate_mouse_down(edge, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(edge, MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert!(
        !cx.update(|window, _| focus.is_focused(window)),
        "the press focused the view"
    );
}

/// [`ViewFrame::focused`] draws the frame focused for a focus the view's
/// handle does not hold.
#[gpui::test]
fn a_frame_told_of_the_focus_shows_it(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let told = Rc::new(Cell::new(false));
    let focused = told.clone();
    let (cx, focus) = framed(cx, Some(&r), move |frame| frame.focused(focused.get()));
    let b = bounds(cx, "v-frame");
    let line = |state| {
        crate::line_of(&r.list.container(state), "line")
            .expect("a line")
            .1
    };
    let (rest, lit) = (
        line(native_theme::WidgetState::NONE),
        line(native_theme::WidgetState::FOCUSED),
    );
    assert!(fades::lined(cx, b, rest) && !fades::lined(cx, b, lit));
    told.set(true);
    cx.update(|window, _| window.refresh());
    redraw(cx);
    fades::pass(cx, 200);
    assert!(!cx.update(|window, _| focus.is_focused(window)));
    assert!(fades::lined(cx, b, lit), "told of the focus");
}

/// What a view keeps in the frame's elements survives the switch to
/// disabled and back.
#[gpui::test]
fn a_disabled_frame_keeps_its_views_state(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let disabled = Rc::new(Cell::new(false));
    let made = Rc::new(RefCell::new(0));
    let (told, count) = (disabled.clone(), made.clone());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let count = count.clone();
            ViewFrame::new("v")
                .disabled(told.get())
                .size(px(100.))
                .child(Keeps(count))
                .into_any_element()
        }),
    );
    for off in [false, true, false] {
        disabled.set(off);
        cx.update(|window, _| window.refresh());
        redraw(cx);
        redraw(cx);
        assert_eq!(*made.borrow(), 1, "disabled {off}");
    }
}

/// An element that counts how often its keyed state is made.
#[derive(gpui::IntoElement)]
struct Keeps(Rc<RefCell<usize>>);

impl gpui::RenderOnce for Keeps {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.use_keyed_state("kept", cx, |_, _| *self.0.borrow_mut() += 1);
        div()
    }
}

/// Of two views on one page the one with the focus alone is drawn so.
#[gpui::test]
fn one_of_two_views_is_focused(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let handles = cx.update(|cx| [cx.focus_handle(), cx.focus_handle()]);
    let views = handles.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let view = |ix: usize| {
                ViewFrame::new(["one", "two"][ix])
                    .of_view(&views[ix])
                    .size(px(60.))
                    .child(div().flex_1().track_focus(&views[ix]))
            };
            div()
                .flex()
                .gap(px(20.))
                .child(view(0))
                .child(view(1))
                .into_any_element()
        }),
    );
    let lit = crate::line_of(
        &r.list.container(native_theme::WidgetState::FOCUSED),
        "line",
    )
    .expect("a line")
    .1;
    fades::off(cx);
    let frames = ["one-frame", "two-frame"].map(|name| bounds(cx, name));
    for with in [0, 1] {
        cx.update(|window, cx| window.focus(&handles[with], cx));
        redraw(cx);
        fades::pass(cx, 200);
        let shown = frames.map(|b| fades::lined(cx, b, lit));
        assert_eq!(shown, [with == 0, with == 1]);
    }
}
