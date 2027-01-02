//! What shows a scroll bar that hides (`scrollbar.reveal`).

use std::time::Duration;

use gpui::{ScrollHandle, point};
use native_theme::ScrollbarReveal;

use super::overlay::shown;
use super::*;

const TRACK: &str = "native-scroll-bar-vertical-track";
/// In the content, far from the bar.
const IN_VIEW: (f32, f32) = (40.0, 40.0);
/// On the bar's strip at the right edge.
const ON_BAR: (f32, f32) = (198.0, 40.0);
/// Outside the view.
const AWAY: (f32, f32) = (400.0, 400.0);

/// adwaita stating `reveal` and a wait of `wait` milliseconds.
fn stating(reveal: Option<ScrollbarReveal>, wait: u32) -> native_theme::ResolvedTheme {
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.scrollbar.overlay_mode = true;
    r.scrollbar.reveal = reveal;
    r.timings.scrollbar_auto_hide_ms = Some(wait);
    r
}

/// A window under [`stating`]'s theme, drawing an area 200 square over a
/// content 1000 high; its handle. With less motion: the bar shows and hides
/// at once.
fn area(
    cx: &mut TestAppContext,
    reveal: Option<ScrollbarReveal>,
    wait: u32,
) -> (&mut VisualTestContext, ScrollHandle) {
    cx.update(|cx| cx.set_reduce_motion(true));
    area_under(cx, &stating(reveal, wait))
}

/// [`area`]'s window under `r`, with the motion it was resolved for.
fn area_under<'a>(
    cx: &'a mut TestAppContext,
    r: &native_theme::ResolvedTheme,
) -> (&'a mut VisualTestContext, ScrollHandle) {
    let handle = ScrollHandle::new();
    let tracked = handle.clone();
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, _| {
            let content = div().w_full().h(px(1000.));
            div()
                .size(px(200.))
                .child(crate::widgets::scroll_area("area", &tracked, content))
                .into_any_element()
        }),
    );
    for _ in 0..3 {
        cx.run_until_parked();
        redraw(cx);
    }
    (cx, handle)
}

fn move_to(cx: &mut VisualTestContext, (x, y): (f32, f32)) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default());
    redraw(cx);
}

/// A hidden bar shows as the pointer moves in the view under
/// `ScrollOrPointer` alone, as it moves over the bar's strip under
/// `ScrollOrBar` too, and stays for the wait, ten minutes here, once the
/// pointer has left the strip; a scroll shows it under every one. Without
/// the reader, or where the theme states none, only the scroll does.
#[gpui::test]
fn the_pointer_shows_a_hidden_bar_where_the_theme_says(cx: &mut TestAppContext) {
    for (reveal, in_view, on_bar) in [
        (None, false, false),
        (Some(ScrollbarReveal::Scroll), false, false),
        (Some(ScrollbarReveal::ScrollOrBar), false, true),
        (Some(ScrollbarReveal::ScrollOrPointer), true, true),
    ] {
        let (cx, handle) = area(cx, reveal, 600_000);
        assert!(!shown(cx, TRACK), "{reveal:?}: at rest");
        move_to(cx, IN_VIEW);
        assert_eq!(shown(cx, TRACK), in_view, "{reveal:?}: in the view");
        move_to(cx, ON_BAR);
        assert_eq!(shown(cx, TRACK), on_bar, "{reveal:?}: on the strip");
        move_to(cx, IN_VIEW);
        assert_eq!(shown(cx, TRACK), on_bar, "{reveal:?}: off the strip");
        handle.set_offset(point(px(0.), px(-100.)));
        cx.update(|window, _| window.refresh());
        redraw(cx);
        assert!(shown(cx, TRACK), "{reveal:?}: scrolled");
    }
}

/// Past the millisecond the theme states.
fn past() {
    std::thread::sleep(Duration::from_millis(5));
}

/// A bar the pointer rests on stays past its wait of 500 ms, and is gone in
/// the first frame after the pointer has left it. With the wait begun anew as
/// the pointer leaves, or gpui-base's own, 2 s, in the stated one's place,
/// it would still show.
#[gpui::test]
fn a_bar_under_the_pointer_stays_and_hides_as_it_leaves(cx: &mut TestAppContext) {
    for reveal in [
        ScrollbarReveal::Scroll,
        ScrollbarReveal::ScrollOrBar,
        ScrollbarReveal::ScrollOrPointer,
    ] {
        let (cx, _) = area(cx, Some(reveal), 500);
        move_to(cx, ON_BAR);
        std::thread::sleep(Duration::from_millis(510));
        cx.update(|window, _| window.refresh());
        redraw(cx);
        let stays = reveal != ScrollbarReveal::Scroll;
        assert_eq!(shown(cx, TRACK), stays, "{reveal:?}: under the pointer");
        move_to(cx, AWAY);
        assert!(!shown(cx, TRACK), "{reveal:?}: the pointer gone");
    }
}

/// Under `Scroll` a bar a scroll has shown stays past its wait while the
/// pointer is on it, and hides as it leaves: shown with a wait of ten
/// minutes, which the theme applied next makes 1 ms. Without the pointer
/// read it hides under it.
#[gpui::test]
fn under_scroll_a_shown_bar_stays_under_the_pointer(cx: &mut TestAppContext) {
    let scroll = Some(ScrollbarReveal::Scroll);
    let (cx, handle) = area(cx, scroll, 600_000);
    handle.set_offset(point(px(0.), px(-100.)));
    cx.update(|window, _| window.refresh());
    redraw(cx);
    move_to(cx, ON_BAR);
    cx.update(|window, cx| {
        assert_eq!(crate::apply(&stating(scroll, 1), cx), Ok(()));
        window.refresh();
    });
    past();
    redraw(cx);
    assert!(shown(cx, TRACK), "under the pointer");
    move_to(cx, AWAY);
    assert!(!shown(cx, TRACK), "the pointer gone");
}

/// A bar the pointer leaves for the outside of the window hides, its wait
/// over, as one it leaves for the page. With the moves alone read it shows
/// until the pointer is back.
#[gpui::test]
fn a_bar_hides_as_the_pointer_leaves_the_window(cx: &mut TestAppContext) {
    let (cx, _) = area(cx, Some(ScrollbarReveal::ScrollOrBar), 1);
    move_to(cx, ON_BAR);
    past();
    cx.update(|window, _| window.refresh());
    redraw(cx);
    assert!(shown(cx, TRACK), "under the pointer");
    cx.simulate_event(gpui::MouseExitEvent::default());
    redraw(cx);
    assert!(!shown(cx, TRACK), "the pointer out of the window");
}

/// windows-rows.md W-99: under `Reduced` windows-11 still states its bar's
/// way out, which then runs though gpui is asked for less motion; under
/// `None`, where the application chose less motion itself, and where a theme
/// for full motion meets the flag, the bar is gone at once. With the flag
/// alone read it is gone at once in every case.
#[gpui::test]
fn a_stated_way_out_runs_under_reduced_motion(cx: &mut TestAppContext) {
    use gpui_base::ReduceMotionPreference::{Reduce, System};
    use native_theme::MotionPreference;
    for (motion, chosen, states, fades) in [
        (MotionPreference::Reduced, System, 123, true),
        (MotionPreference::Reduced, Reduce, 123, false),
        (MotionPreference::None, System, 0, false),
        (MotionPreference::Full, System, 123, false),
    ] {
        let what = format!("{motion:?}, {chosen:?}");
        cx.update(|cx| crate::set_motion_preference(chosen, cx));
        let ctx = ThemeContext::light().with_motion(motion);
        let mut r = preset_resolved(Preset::Windows11, &ctx);
        let out = r.scrollbar.hide_transition.as_mut();
        let out = out.expect("windows-11 states the way out");
        assert_eq!(out.duration_ms, states, "{what}: precondition");
        // Long enough to be met on its way.
        out.duration_ms = 600_000;
        r.timings.scrollbar_auto_hide_ms = Some(1);
        let (cx, _) = area_under(cx, &r);
        cx.update(|_, cx| cx.set_reduce_motion(true));
        move_to(cx, ON_BAR);
        past();
        cx.update(|window, _| window.refresh());
        redraw(cx);
        assert!(shown(cx, TRACK), "{what}: under the pointer");
        move_to(cx, AWAY);
        assert_eq!(shown(cx, TRACK), fades, "{what}: the pointer gone");
    }
}

/// A bar on its way in or out asks for the next frame; one that shows under
/// a resting pointer, its wait over and its width reached (200 ms,
/// gnome-rows.md GN-84.19), and a hidden one, though its width was still on
/// its way back, ask for none. Without the fade's end read each would be
/// drawn again as long as its page is, and with the hidden bar's width left
/// on its way that one for 150 ms more.
#[gpui::test]
fn a_bar_at_rest_asks_for_no_frame(cx: &mut TestAppContext) {
    use super::fades::pass;
    let widens = stating(None, 1).scrollbar.track(WidgetState::NONE);
    let widens = widens.transition.map(|way| way.duration_ms);
    assert_eq!(widens, Some(200), "precondition: GN-84.19");
    let mut r = stating(Some(ScrollbarReveal::ScrollOrBar), 1);
    let fade = Some(native_theme::Transition {
        duration_ms: 50,
        delay_ms: 0,
        timing: native_theme::Timing::Linear,
    });
    r.scrollbar.reveal_transition = fade;
    r.scrollbar.hide_transition = fade;
    let (cx, _) = area_under(cx, &r);
    cx.update(|_, cx| cx.set_reduce_motion(false));
    for (at, shows, way) in [(ON_BAR, true, 200), (AWAY, false, 50)] {
        move_to(cx, at);
        assert!(pass(cx, 1) > 0, "{at:?}: on its way");
        std::thread::sleep(Duration::from_millis(way + 5));
        pass(cx, way);
        pass(cx, 1);
        assert_eq!(pass(cx, 1), 0, "{at:?}: at rest");
        assert_eq!(shown(cx, TRACK), shows, "{at:?}");
    }
}
