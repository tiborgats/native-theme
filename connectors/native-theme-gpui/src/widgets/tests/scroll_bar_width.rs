//! The width of a scroll bar and its handle for what the pointer does
//! (0.8.4, GNOME's floating bar: GN-84.19, E38), read from the boxes laid
//! out.

use gpui::{MouseButton, ScrollHandle};
use gpui_base::{ScrollbarAxis, ScrollbarMode};
use native_theme::{
    Edges, Orientation, PartPatch, ResolvedTheme, ScrollbarRule, StyleQuery, ThemePatch,
};

use super::*;

const TRACK: &str = "native-scroll-bar-vertical-track";
const THUMB: &str = "native-scroll-bar-vertical-thumb";

/// The area's side; its content is four times as high.
const SIDE: f32 = 200.;

/// [`area_along`] of an area that scrolls down, its bar always shown.
fn area(cx: &mut TestAppContext, edit: impl FnOnce(&mut ResolvedTheme)) -> &mut VisualTestContext {
    let handle = ScrollHandle::new();
    area_along(
        cx,
        edit,
        &handle,
        ScrollbarAxis::Vertical,
        ScrollbarMode::Always,
    )
}

/// A window under kde-breeze, `edit` applied, drawing a scroll area `SIDE`
/// square over a content four times as high, and as wide where it scrolls
/// across, which scrolls by `handle` along `axis` and shows its bars by
/// `mode`. With less motion, so a width is there at once.
fn area_along<'a>(
    cx: &'a mut TestAppContext,
    edit: impl FnOnce(&mut ResolvedTheme),
    handle: &ScrollHandle,
    axis: ScrollbarAxis,
    mode: ScrollbarMode,
) -> &'a mut VisualTestContext {
    cx.update(|cx| cx.set_reduce_motion(true));
    let handle = handle.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |_, _| {
            let content = div().h(px(SIDE * 4.));
            let content = match axis {
                ScrollbarAxis::Vertical => content.w_full(),
                ScrollbarAxis::Horizontal | ScrollbarAxis::Both => content.w(px(SIDE * 4.)),
            };
            div()
                .w(px(SIDE))
                .h(px(SIDE))
                .child(
                    crate::widgets::scroll_area("area", &handle, content)
                        .axis(axis)
                        .mode(mode),
                )
                .into_any_element()
        }),
    );
    settle(cx);
    cx
}

/// The frames a change asks for drawn, as a running app draws them.
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.run_until_parked();
        redraw(cx);
    }
}

/// The widths of the track and the handle as they are laid out, and that
/// the handle stands in the middle of a bar at the area's right edge.
fn widths(cx: &mut VisualTestContext, what: &str) -> [f32; 2] {
    let (track, thumb) = (bounds(cx, TRACK), bounds(cx, THUMB));
    assert_eq!(track.right(), px(SIDE), "{what}: at the right edge");
    let off = f32::from(track.center().x - thumb.center().x).abs();
    assert!(off <= 0.5, "{what}: centred, to the pixel: {off} off");
    [track, thumb].map(|b| f32::from(b.size.width))
}

/// A floating bar 11 wide with a handle 3 wide, and 24 and 8 with the
/// pointer on it: the groove's wide state is `HOVER`, the handle's
/// `HOVER_WITHIN` and `HOVER`, both also `PRESSED`.
fn widening(r: &mut ResolvedTheme) {
    let wide = |w: f32| PartPatch::new().min_size([Some(w), None]);
    let rule = |states| ScrollbarRule::new().states(states);
    r.scrollbar.overlay_mode = true;
    r.apply_patch(
        &ThemePatch::new()
            .scrollbar(ScrollbarRule::new().track(wide(11.)).thumb(wide(3.)))
            .scrollbar(rule(WidgetState::HOVER_WITHIN).thumb(wide(8.)))
            .scrollbar(rule(WidgetState::HOVER).track(wide(24.)).thumb(wide(8.)))
            .scrollbar(rule(WidgetState::PRESSED).track(wide(24.)).thumb(wide(8.))),
    );
}

/// The bar widens with the pointer on it, beside the handle and on it, and
/// stays wide while the handle is held off the bar; the pointer gone, it is
/// narrow again. It stayed 11 and 3 for good.
#[gpui::test]
fn a_bar_is_as_wide_as_stated_for_the_pointer(cx: &mut TestAppContext) {
    let cx = area(cx, widening);
    let away = point(px(20.), px(100.));
    assert_eq!(widths(cx, "at rest"), [11., 3.]);

    let beside = point(px(SIDE - 3.), px(SIDE - 10.));
    cx.simulate_mouse_move(beside, None, Modifiers::default());
    settle(cx);
    assert_eq!(widths(cx, "on the groove"), [24., 8.]);

    let on = bounds(cx, THUMB).center();
    cx.simulate_mouse_move(on, None, Modifiers::default());
    settle(cx);
    assert_eq!(widths(cx, "on the handle"), [24., 8.]);

    cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(away, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(widths(cx, "held off the bar"), [24., 8.]);

    cx.simulate_mouse_up(away, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(away, None, Modifiers::default());
    settle(cx);
    assert_eq!(widths(cx, "let go"), [11., 3.]);
}

/// A groove that is wide with the pointer on its bar alone, or pressed
/// alone, is wide while its handle is held off the bar: both are asked, as
/// of the handle. Asked `PRESSED` alone, a theme that widens its groove
/// under the pointer had it narrow during a drag.
#[gpui::test]
fn a_held_bar_s_groove_is_asked_within_and_pressed(base: &mut TestAppContext) {
    for state in [WidgetState::HOVER_WITHIN, WidgetState::PRESSED] {
        let cx = area(base, |r| {
            let wide = |w: f32| PartPatch::new().min_size([Some(w), None]);
            let rest = ScrollbarRule::new().track(wide(11.)).thumb(wide(3.));
            let held = ScrollbarRule::new().states(state).track(wide(24.));
            r.scrollbar.overlay_mode = true;
            r.apply_patch(&ThemePatch::new().scrollbar(rest).scrollbar(held));
        });
        let on = bounds(cx, THUMB).center();
        let away = point(px(20.), px(100.));
        cx.simulate_mouse_move(on, None, Modifiers::default());
        cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(away, MouseButton::Left, Modifiers::default());
        settle(cx);
        assert_eq!(widths(cx, "held off the bar"), [24., 3.], "{state:?}");
        cx.simulate_mouse_up(away, MouseButton::Left, Modifiers::default());
    }
}

/// Two floating bars never overlap: the horizontal one ends where the
/// vertical one reaches at its widest, and a press on the vertical one's
/// lower end scrolls down. Ended at the vertical one's width at rest, the
/// horizontal one lay over the widened one's lower end and took the press.
#[gpui::test]
fn a_widened_bar_keeps_its_lower_end_to_itself(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let both = ScrollbarAxis::Both;
    let cx = area_along(cx, widening, &handle, both, ScrollbarMode::Always);
    let end = bounds(cx, "native-scroll-bar-horizontal-track").right();
    assert_eq!(end, px(SIDE - 24.), "at rest");

    cx.simulate_mouse_move(
        point(px(SIDE - 3.), px(SIDE - 5.)),
        None,
        Modifiers::default(),
    );
    settle(cx);
    let low = point(px(SIDE - 20.), px(SIDE - 5.));
    assert!(bounds(cx, TRACK).contains(&low), "precondition: widened");
    cx.simulate_mouse_move(low, None, Modifiers::default());
    cx.simulate_mouse_down(low, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(low, MouseButton::Left, Modifiers::default());
    let scrolled = handle.offset();
    assert_eq!(scrolled.x, px(0.), "not across");
    assert!(scrolled.y < px(0.), "down: {scrolled:?}");
}

/// A bar that shows while it scrolls keeps its width at rest until then:
/// the pointer, gone from its edge to where only a wide one reaches, is off
/// the bar when it shows. Widened unseen, the bar kept the pointer and
/// showed wide.
#[gpui::test]
fn a_bar_that_does_not_show_does_not_widen(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let (down, scrolling) = (ScrollbarAxis::Vertical, ScrollbarMode::Scrolling);
    let cx = area_along(cx, widening, &handle, down, scrolling);
    for x in [SIDE - 3., SIDE - 20.] {
        cx.simulate_mouse_move(point(px(x), px(100.)), None, Modifiers::default());
        settle(cx);
        assert!(cx.debug_bounds(TRACK).is_none(), "precondition: hidden");
    }
    handle.set_offset(point(px(0.), px(-20.)));
    redraw(cx);
    assert_eq!(widths(cx, "scrolled"), [11., 3.]);
}

/// windows-11's bar is 12 wide at rest and under the pointer, its handle 2
/// and 6, both stated 3 from the view's edge (windows-rows.md W-55), along
/// either axis. Centred in both, it was 5 from it at rest.
#[gpui::test]
fn a_handle_keeps_its_distance_from_the_edge_in_a_bar_as_wide(base: &mut TestAppContext) {
    for (axis, thumb) in [
        (ScrollbarAxis::Vertical, THUMB),
        (
            ScrollbarAxis::Horizontal,
            "native-scroll-bar-horizontal-thumb",
        ),
    ] {
        let handle = ScrollHandle::new();
        let windows = |r: &mut ResolvedTheme| {
            *r = preset_resolved(Preset::Windows11, &ThemeContext::light());
        };
        let cx = area_along(base, windows, &handle, axis, ScrollbarMode::Always);
        let across = |cx: &mut VisualTestContext| {
            let b = bounds(cx, thumb);
            match axis {
                ScrollbarAxis::Horizontal => (px(SIDE) - b.bottom(), b.size.height),
                _ => (px(SIDE) - b.right(), b.size.width),
            }
        };
        assert_eq!(across(cx), (px(3.), px(2.)), "at rest");
        let on = bounds(cx, thumb).center();
        cx.simulate_mouse_move(on, None, Modifiers::default());
        settle(cx);
        assert_eq!(across(cx), (px(3.), px(6.)), "under the pointer");
    }
}

/// A bar 12 wide at rest and under the pointer, its handle 2 and 6 wide,
/// with `margins`, from rest to the pointer, where they are `Some`.
fn as_wide(r: &mut ResolvedTheme, margins: Option<[Edges; 2]>) {
    let wide = |w: f32, margin: Option<Edges>| {
        let part = PartPatch::new().min_size([Some(w), None]);
        match margin {
            Some(margin) => part.margin(margin),
            None => part,
        }
    };
    let [rest, on] = match margins {
        Some(margins) => margins.map(Some),
        None => [None; 2],
    };
    let hovered = ScrollbarRule::new().states(WidgetState::HOVER);
    r.scrollbar.overlay_mode = true;
    r.apply_patch(
        &ThemePatch::new()
            .scrollbar(
                ScrollbarRule::new()
                    .track(wide(12., None))
                    .thumb(wide(2., rest)),
            )
            .scrollbar(hovered.thumb(wide(6., on))),
    );
}

/// How far the handle is from the track's right side and from its left one.
fn beside(cx: &mut VisualTestContext) -> [f32; 2] {
    let (track, thumb) = (bounds(cx, TRACK), bounds(cx, THUMB));
    [
        f32::from(track.right() - thumb.right()),
        f32::from(thumb.left() - track.left()),
    ]
}

/// The handle stands where its stated margin puts it, from the track's side
/// at the view's edge: the right one left to right, the left one right to
/// left, in each state its own, and never past the track's other side. In
/// the middle of the track it was 5 and 3 from it.
#[gpui::test]
fn a_handle_stands_as_far_from_the_edge_as_its_margin(base: &mut TestAppContext) {
    let margin = |right: f32, left: f32| Edges::new(0., right, 0., left);
    for rtl in [false, true] {
        let mut app = base.clone();
        let cx = area(&mut app, |r| {
            as_wide(r, Some([margin(4., 8.), margin(1., 20.)]));
        });
        if rtl {
            cx.update(|window, cx| {
                gpui_base::LayoutDirection::Rtl.set_global(cx);
                window.refresh();
            });
            settle(cx);
        }
        let want = if rtl { [2., 8.] } else { [4., 6.] };
        assert_eq!(beside(cx), want, "at rest, right to left: {rtl}");
        let on = bounds(cx, THUMB).center();
        cx.simulate_mouse_move(on, None, Modifiers::default());
        settle(cx);
        // 20 from the left is past the track's 12.
        let want = if rtl { [0., 6.] } else { [1., 5.] };
        assert_eq!(beside(cx), want, "under the pointer, right to left: {rtl}");
    }
}

/// A handle without a stated margin is in the middle of its track, in a
/// floating bar as wide at rest as under the pointer too, where it was 3
/// from the edge at rest, its distance there under the pointer.
#[gpui::test]
fn a_handle_without_a_margin_is_in_the_middle(cx: &mut TestAppContext) {
    let cx = area(cx, |r| as_wide(r, None));
    assert_eq!(beside(cx), [5., 5.], "at rest");
    let on = bounds(cx, THUMB).center();
    cx.simulate_mouse_move(on, None, Modifiers::default());
    settle(cx);
    assert_eq!(beside(cx), [3., 3.], "under the pointer");
}

/// The macOS handles keep the distance their presets state, along either
/// axis: centred, macOS 12's were further from the edge.
#[gpui::test]
fn a_macos_handle_keeps_its_stated_distance(base: &mut TestAppContext) {
    for preset in [
        Preset::MacosMonterey,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
    ] {
        for (axis, along, thumb) in [
            (ScrollbarAxis::Vertical, Orientation::Vertical, THUMB),
            (
                ScrollbarAxis::Horizontal,
                Orientation::Horizontal,
                "native-scroll-bar-horizontal-thumb",
            ),
        ] {
            let r = preset_resolved(preset, &ThemeContext::light());
            let at_rest = StyleQuery::<()>::new(WidgetState::UNFOCUSED_VIEW);
            let part = r.scrollbar.thumb(at_rest.orientation(along));
            let want = match along {
                Orientation::Vertical => part.margin.right,
                Orientation::Horizontal => part.margin.bottom,
            };
            assert!(want > 0., "precondition: {preset:?} states a margin");
            let handle = ScrollHandle::new();
            let own = |theme: &mut ResolvedTheme| *theme = r;
            let mut app = base.clone();
            let cx = area_along(&mut app, own, &handle, axis, ScrollbarMode::Always);
            let b = bounds(cx, thumb);
            let drawn = match axis {
                ScrollbarAxis::Horizontal => px(SIDE) - b.bottom(),
                _ => px(SIDE) - b.right(),
            };
            assert_eq!(drawn, px(want), "{preset:?} {along:?}");
        }
    }
}

/// A groove whose margin is stated at the ends of its bar begins and ends
/// that far inside the view, and the handle runs between them: at its start
/// with the content at its start, at its end with it at its end, its share of
/// the groove long, and as far as the pointer that drags it. The pointer
/// keeps the bar to the view's end: a press past the groove's end scrolls
/// there. Without the margin read both reached the view's ends.
#[gpui::test]
fn a_groove_ends_as_far_inside_its_view_as_its_margin(base: &mut TestAppContext) {
    for axis in [ScrollbarAxis::Vertical, ScrollbarAxis::Horizontal] {
        let flat = axis == ScrollbarAxis::Horizontal;
        let (tags, margin) = if flat {
            (
                [
                    "native-scroll-bar-horizontal-track",
                    "native-scroll-bar-horizontal-thumb",
                ],
                Edges::new(0., 5., 0., 3.),
            )
        } else {
            ([TRACK, THUMB], Edges::new(3., 0., 5., 0.))
        };
        let along = |b: Bounds<Pixels>| {
            let ends = if flat {
                [b.left(), b.right()]
            } else {
                [b.top(), b.bottom()]
            };
            ends.map(f32::from)
        };
        let at = |place: f32| {
            let across = SIDE - 3.;
            if flat {
                point(px(place), px(across))
            } else {
                point(px(across), px(place))
            }
        };
        let handle = ScrollHandle::new();
        let scrolled = |handle: &ScrollHandle| {
            let offset = handle.offset();
            f32::from(if flat { offset.x } else { offset.y })
        };
        let mut app = base.clone();
        let stated = |r: &mut ResolvedTheme| {
            r.scrollbar.min_thumb_length = 10.;
            // kde-breeze's groove keeps 3 free for its arrows (K300).
            let track = PartPatch::new().margin(margin).padding(Edges::ZERO);
            r.apply_patch(&ThemePatch::new().scrollbar(ScrollbarRule::new().track(track)));
        };
        let cx = area_along(&mut app, stated, &handle, axis, ScrollbarMode::Always);
        let [track, thumb] = tags;
        assert_eq!(along(bounds(cx, track)), [3., SIDE - 5.], "{axis:?}");
        let long = (SIDE - 8.) / 4.;
        assert_eq!(along(bounds(cx, thumb)), [3., 3. + long], "{axis:?}: start");

        let held = 3. + long / 2.;
        cx.simulate_mouse_move(at(held), None, Modifiers::default());
        settle(cx);
        cx.simulate_mouse_down(at(held), MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(at(held + 24.), MouseButton::Left, Modifiers::default());
        settle(cx);
        let [start, _] = along(bounds(cx, thumb));
        assert!((start - 27.).abs() < 0.1, "{axis:?}: dragged to {start}");
        cx.simulate_mouse_up(at(held + 24.), MouseButton::Left, Modifiers::default());

        let past = at(SIDE - 2.);
        cx.simulate_mouse_move(past, None, Modifiers::default());
        settle(cx);
        cx.simulate_mouse_down(past, MouseButton::Left, Modifiers::default());
        settle(cx);
        assert_eq!(scrolled(&handle), -3. * SIDE, "{axis:?}: past the groove");
        let [_, end] = along(bounds(cx, thumb));
        assert!((end - (SIDE - 5.)).abs() < 0.1, "{axis:?}: its end, {end}");
        cx.simulate_mouse_up(past, MouseButton::Left, Modifiers::default());
    }
}

/// Presses at `y` on the bar of `handle`'s area, then drags to `to`: where
/// the content is scrolled after each.
fn pressed_and_dragged(
    cx: &mut VisualTestContext,
    handle: &ScrollHandle,
    y: f32,
    to: f32,
) -> [f32; 2] {
    let at = |y: f32| point(px(SIDE - 3.), px(y));
    cx.simulate_mouse_move(at(y), None, Modifiers::default());
    settle(cx);
    cx.simulate_mouse_down(at(y), MouseButton::Left, Modifiers::default());
    settle(cx);
    let pressed = f32::from(handle.offset().y);
    cx.simulate_mouse_move(at(to), MouseButton::Left, Modifiers::default());
    settle(cx);
    let dragged = f32::from(handle.offset().y);
    cx.simulate_mouse_up(at(to), MouseButton::Left, Modifiers::default());
    [pressed, dragged]
}

/// The room at the ends of a bar along `flat`: 4 and 6 outside the groove, 12
/// and 10 inside it, and 3 and 2 of the handle that are not drawn. In a bar
/// [`SIDE`] long the handle runs from 16 to 184.
fn roomy(r: &mut ResolvedTheme, flat: bool) {
    let ends = |start: f32, end: f32| {
        if flat {
            Edges::new(0., end, 0., start)
        } else {
            Edges::new(start, 0., end, 0.)
        }
    };
    let track = PartPatch::new()
        .margin(ends(4., 6.))
        .padding(ends(12., 10.));
    let thumb = PartPatch::new().margin(ends(3., 2.));
    let rule = ScrollbarRule::new().track(track).thumb(thumb);
    r.apply_patch(&ThemePatch::new().scrollbar(rule));
}

/// The handle does not enter the groove's padding at the bar's ends, and its
/// own margin there is a part of its length that is not drawn: its share of
/// the run, and its least length, hold the margin, and a press in it holds
/// the handle where it is. The groove is drawn to its own ends. Without the
/// two read the handle ran to the groove's ends at its whole length.
#[gpui::test]
fn a_handle_runs_inside_the_padding_of_its_groove(base: &mut TestAppContext) {
    for axis in [ScrollbarAxis::Vertical, ScrollbarAxis::Horizontal] {
        let flat = axis == ScrollbarAxis::Horizontal;
        let [track, thumb] = if flat {
            [
                "native-scroll-bar-horizontal-track",
                "native-scroll-bar-horizontal-thumb",
            ]
        } else {
            [TRACK, THUMB]
        };
        let along = |b: Bounds<Pixels>| {
            let ends = if flat {
                [b.left(), b.right()]
            } else {
                [b.top(), b.bottom()]
            };
            ends.map(f32::from)
        };
        // The handle's length, its margin in it: its share of the run of 168,
        // then its least length.
        for (least, long) in [(10., 42.), (60., 60.)] {
            let handle = ScrollHandle::new();
            let mut app = base.clone();
            let stated = |r: &mut ResolvedTheme| {
                r.scrollbar.min_thumb_length = least;
                roomy(r, flat);
            };
            let cx = area_along(&mut app, stated, &handle, axis, ScrollbarMode::Always);
            let what = format!("{axis:?}, at least {least}");
            assert_eq!(along(bounds(cx, track)), [4., SIDE - 6.], "{what}");
            let drawn = bounds(cx, thumb);
            assert_eq!(along(drawn), [19., 16. + long - 2.], "{what}: start");

            let middle = drawn.center();
            let at = |place: f32| {
                if flat {
                    point(px(place), middle.y)
                } else {
                    point(middle.x, px(place))
                }
            };
            let scrolled = || {
                let offset = handle.offset();
                f32::from(if flat { offset.x } else { offset.y })
            };
            for pressed in [17., 16. + long - 1.] {
                cx.simulate_mouse_move(at(pressed), None, Modifiers::default());
                settle(cx);
                cx.simulate_mouse_down(at(pressed), MouseButton::Left, Modifiers::default());
                settle(cx);
                assert_eq!(scrolled(), 0., "{what}: pressed at {pressed}");
                let to = at(pressed + 24.);
                cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
                settle(cx);
                let [start, _] = along(bounds(cx, thumb));
                assert!((start - 43.).abs() < 0.1, "{what}: dragged to {start}");
                let back = at(pressed);
                cx.simulate_mouse_move(back, MouseButton::Left, Modifiers::default());
                settle(cx);
                cx.simulate_mouse_up(back, MouseButton::Left, Modifiers::default());
            }

            let past = at(SIDE - 2.);
            cx.simulate_mouse_move(past, None, Modifiers::default());
            settle(cx);
            cx.simulate_mouse_down(past, MouseButton::Left, Modifiers::default());
            settle(cx);
            assert_eq!(scrolled(), -3. * SIDE, "{what}: past the run");
            let [_, end] = along(bounds(cx, thumb));
            assert!((end - 182.).abs() < 0.1, "{what}: its end, {end}");
            cx.simulate_mouse_up(past, MouseButton::Left, Modifiers::default());
        }
    }
}

/// A floating bar's handle is not held by a press in the room its groove
/// keeps free at the end: the press brings the handle's middle as near to the
/// pointer as the run lets it, which a drag by 24 does not yet take from
/// there, so nothing scrolls. Held, the content went with the pointer.
#[gpui::test]
fn a_press_in_the_padding_of_a_groove_is_not_on_the_handle(base: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let stated = |r: &mut ResolvedTheme| {
        r.scrollbar.overlay_mode = true;
        r.scrollbar.min_thumb_length = 10.;
        roomy(r, false);
    };
    let (down, always) = (ScrollbarAxis::Vertical, ScrollbarMode::Always);
    let cx = area_along(base, stated, &handle, down, always);
    assert_eq!(pressed_and_dragged(cx, &handle, 10., 34.), [0., 0.]);
}

/// A handle as long as its groove has nowhere to go: a press in the groove's
/// margin and a drag leave the content where it is scrolled, in a bar beside
/// its content and in a floating one. Each scrolled it to its start.
#[gpui::test]
fn a_handle_as_long_as_its_groove_scrolls_nothing(base: &mut TestAppContext) {
    for floats in [false, true] {
        let handle = ScrollHandle::new();
        let stated = |r: &mut ResolvedTheme| {
            r.scrollbar.overlay_mode = floats;
            r.scrollbar.min_thumb_length = SIDE;
            let track = PartPatch::new()
                .margin(Edges::new(3., 0., 3., 0.))
                .padding(Edges::ZERO);
            r.apply_patch(&ThemePatch::new().scrollbar(ScrollbarRule::new().track(track)));
        };
        let mut app = base.clone();
        let (down, always) = (ScrollbarAxis::Vertical, ScrollbarMode::Always);
        let cx = area_along(&mut app, stated, &handle, down, always);
        let (track, thumb) = (bounds(cx, TRACK), bounds(cx, THUMB));
        assert_eq!(track.size.height, thumb.size.height, "precondition");
        handle.set_offset(point(px(0.), px(-300.)));
        settle(cx);
        let scrolled = pressed_and_dragged(cx, &handle, 1., 40.);
        assert_eq!(scrolled, [-300.; 2], "floating: {floats}");
    }
}

/// A floating bar's handle at an end of its groove is held by a press in the
/// groove's margin there too, as by one beside it: the content stays and
/// then goes with the pointer. Past the groove the press held nothing.
#[gpui::test]
fn a_press_past_the_groove_holds_the_handle_at_its_end(base: &mut TestAppContext) {
    for (from, y, by) in [(0., 1., 24.), (-3. * SIDE, SIDE - 1., -24.)] {
        let handle = ScrollHandle::new();
        let stated = |r: &mut ResolvedTheme| {
            r.scrollbar.overlay_mode = true;
            r.scrollbar.interaction = None;
            r.scrollbar.min_thumb_length = 10.;
            let track = PartPatch::new()
                .margin(Edges::new(3., 0., 3., 0.))
                .padding(Edges::ZERO);
            r.apply_patch(&ThemePatch::new().scrollbar(ScrollbarRule::new().track(track)));
        };
        let mut app = base.clone();
        let (down, always) = (ScrollbarAxis::Vertical, ScrollbarMode::Always);
        let cx = area_along(&mut app, stated, &handle, down, always);
        handle.set_offset(point(px(0.), px(from)));
        settle(cx);
        let [pressed, dragged] = pressed_and_dragged(cx, &handle, y, y + by);
        assert_eq!(pressed, from, "pressed at {y}");
        // The handle is a quarter of the groove long and goes the rest.
        let want = from - by / ((SIDE - 6.) * 0.75) * 3. * SIDE;
        assert!((dragged - want).abs() < 0.5, "{dragged}, not {want}");
    }
}

/// windows-11 with [`as_wide`]'s handle at `margins` from the edge, going
/// from one to the other in an hour, of which no run of a test sees more
/// than the start.
fn slowly(margins: [f32; 2]) -> ResolvedTheme {
    let mut r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    as_wide(
        &mut r,
        Some(margins.map(|right| Edges::new(0., right, 0., 0.))),
    );
    let hour = native_theme::Transition {
        duration_ms: 3_600_000,
        delay_ms: 0,
        timing: native_theme::Timing::Linear,
    };
    let thumb = PartPatch::new().transition(Some(hour));
    r.apply_patch(&ThemePatch::new().scrollbar(ScrollbarRule::new().thumb(thumb)));
    r
}

/// The handle goes to its distance from the edge over its transition, asking
/// for frames, and is there at once with less motion. Without the way it was
/// there in the first frame.
#[gpui::test]
fn a_handle_goes_to_its_distance_over_its_transition(cx: &mut TestAppContext) {
    let cx = area(cx, |r| *r = slowly([4., 1.]));
    cx.update(|_, cx| cx.set_reduce_motion(false));
    settle(cx);
    assert_eq!(beside(cx), [4., 6.], "at rest");
    let on = bounds(cx, THUMB).center();
    cx.simulate_mouse_move(on, None, Modifiers::default());
    settle(cx);
    let [right, _] = beside(cx);
    assert!((right - 4.).abs() < 0.5, "on its way: {right}");
    assert!(next_frame(cx) > 0, "it goes on");
    cx.update(|_, cx| cx.set_reduce_motion(true));
    settle(cx);
    assert_eq!(beside(cx), [1., 5.], "with less motion");
}

/// A new theme's bar is drawn at once at the width and the distance it
/// states, as its colours are. It went there from the last theme's.
#[gpui::test]
fn a_bar_does_not_go_from_theme_to_theme(cx: &mut TestAppContext) {
    let cx = area(cx, |r| *r = slowly([4., 4.]));
    cx.update(|_, cx| cx.set_reduce_motion(false));
    settle(cx);
    assert_eq!(beside(cx), [4., 6.], "the first theme's");
    let next = slowly([1., 1.]);
    let applied = cx.update(|_, cx| {
        let applied = crate::apply(&next, cx);
        cx.set_reduce_motion(false);
        applied
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    settle(cx);
    assert_eq!(beside(cx), [1., 9.], "the next one's");
}

/// macOS 26's and 27's groove and handle begin as far inside their view as
/// the presets state (macos-rows.md MAC-60.52), macOS 12's groove at its end
/// (MAC-60.51) and its handle, drawn 1 short, 1 in (MAC-CTL-10.3).
#[gpui::test]
fn a_macos_groove_keeps_its_stated_ends(base: &mut TestAppContext) {
    for (preset, want, short) in [
        (Preset::MacosMonterey, 0., 1.),
        (Preset::MacosTahoe, 3., 0.),
        (Preset::MacosGoldenGate, 3., 0.),
    ] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let mut app = base.clone();
        let cx = area(&mut app, |theme| *theme = r);
        let (track, thumb) = (bounds(cx, TRACK), bounds(cx, THUMB));
        let ends = [track.top(), px(SIDE) - track.bottom(), thumb.top()];
        assert_eq!(ends, [want, want, want + short].map(px), "{preset:?}");
    }
}

/// macOS 12's floating handle has its line outside it with the pointer on
/// it, a layer of its shadow of spread 1 without blur: the pixel beside the
/// handle is in its colour, the one beyond it bare; at rest, where the
/// preset states none, both are. Were the handle painted without its
/// shadows, no pixel beside it had ink.
#[gpui::test]
fn a_macos_handle_has_its_line_outside_it(base: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::MacosMonterey, &ctx);
        assert!(r.scrollbar.overlay_mode, "precondition: the floating bar");
        let mut app = base.clone();
        let cx = area(&mut app, |theme| *theme = r.clone());
        for on_it in [false, true] {
            let what = format!("{:?}, the pointer on it {on_it}", ctx.scheme);
            let mut state = WidgetState::UNFOCUSED_VIEW;
            if on_it {
                state |= WidgetState::HOVER;
                let handle = bounds(cx, THUMB).center();
                cx.simulate_mouse_move(handle, None, Modifiers::default());
                settle(cx);
            }
            repaint(cx);
            let query = StyleQuery::<()>::new(state).orientation(Orientation::Vertical);
            let part = r.scrollbar.thumb(query);
            let line = part.shadows.as_deref().and_then(|layers| layers.first());
            assert_eq!(line.is_some(), on_it, "precondition, {what}");
            if let Some(line) = line {
                assert_eq!([line.spread, line.blur], [1., 0.], "precondition, {what}");
            }
            let b = bounds(cx, THUMB);
            let ink = |cx: &mut VisualTestContext, off: f32| {
                let at = point(b.left() - px(off), b.center().y);
                cx.update(|window, _| {
                    let scale = window.scale_factor();
                    let (at, middle) = (at.scale(scale), b.scale(scale).center());
                    scene_quads(window)
                        .into_iter()
                        .filter(|quad| quad.bounds.contains(&at) && !quad.bounds.contains(&middle))
                        .filter_map(|quad| Some(quad.background.as_solid()?.a))
                        .find(|alpha| *alpha > 0.)
                })
            };
            let (drawn, want) = (ink(cx, 0.5), line.map(|line| line.color.a));
            let alike = match (drawn, want) {
                (Some(drawn), Some(want)) => (drawn - want).abs() < 0.01,
                (drawn, want) => drawn == want,
            };
            assert!(alike, "{what}: {drawn:?} beside it, {want:?} stated");
            assert_eq!(ink(cx, 1.5), None, "{what}: beyond it");
        }
    }
}

/// A floating bar's handle is taken at the very edge of the view, 1 from it
/// and beside the handle as drawn: it stays where it is and goes with the
/// pointer. Without the code the press moved the handle's middle there and
/// held nothing.
#[gpui::test]
fn a_press_at_the_very_edge_holds_a_floating_handle(base: &mut TestAppContext) {
    for preset in [Preset::Adwaita, Preset::Windows11] {
        let handle = ScrollHandle::new();
        let (down, always) = (ScrollbarAxis::Vertical, ScrollbarMode::Always);
        let own = |r: &mut ResolvedTheme| *r = preset_resolved(preset, &ThemeContext::light());
        let cx = area_along(base, own, &handle, down, always);
        let drawn = bounds(cx, THUMB);
        let edge = point(px(SIDE - 1.), drawn.center().y);
        cx.simulate_mouse_move(edge, None, Modifiers::default());
        settle(cx);
        cx.simulate_mouse_down(edge, MouseButton::Left, Modifiers::default());
        settle(cx);
        assert_eq!(handle.offset().y, px(0.), "{preset:?}: no jump");
        let to = point(edge.x, edge.y + px(30.));
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        settle(cx);
        let gone = f32::from(bounds(cx, THUMB).top() - drawn.top());
        assert!((gone - 30.).abs() < 0.5, "{preset:?}: dragged {gone}");
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    }
}

/// kde-breeze states one width for every state: its bar keeps both with the
/// pointer on it, as before the widths were asked by state.
#[gpui::test]
fn kde_s_bar_keeps_its_width_under_the_pointer(cx: &mut TestAppContext) {
    let cx = area(cx, |_| {});
    let rest = widths(cx, "at rest");
    let on = bounds(cx, THUMB).center();
    cx.simulate_mouse_move(on, None, Modifiers::default());
    settle(cx);
    assert_eq!(widths(cx, "on the handle"), rest);
    cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(widths(cx, "pressed"), rest);
    cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::default());
}
