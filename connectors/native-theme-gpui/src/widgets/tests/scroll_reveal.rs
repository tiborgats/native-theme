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

/// A window under adwaita stating `reveal` and a wait of `wait`
/// milliseconds, drawing an area 200 square over a content 1000 high; its
/// handle. With less motion: the bar shows and hides at once.
fn area(
    cx: &mut TestAppContext,
    reveal: Option<ScrollbarReveal>,
    wait: u32,
) -> (&mut VisualTestContext, ScrollHandle) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.scrollbar.overlay_mode = true;
    r.scrollbar.reveal = reveal;
    r.timings.scrollbar_auto_hide_ms = Some(wait);
    let handle = ScrollHandle::new();
    let tracked = handle.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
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

/// With a wait of 1 ms, a bar the pointer rests on stays past it, and hides
/// once the pointer is off it that long. With gpui-base's own wait, 2 s, in
/// the stated one's place it would still show.
#[gpui::test]
fn a_bar_under_the_pointer_stays_and_then_waits_as_stated(cx: &mut TestAppContext) {
    let past = || std::thread::sleep(Duration::from_millis(5));
    for reveal in [
        ScrollbarReveal::Scroll,
        ScrollbarReveal::ScrollOrBar,
        ScrollbarReveal::ScrollOrPointer,
    ] {
        let (cx, _) = area(cx, Some(reveal), 1);
        move_to(cx, ON_BAR);
        past();
        cx.update(|window, _| window.refresh());
        redraw(cx);
        let stays = reveal != ScrollbarReveal::Scroll;
        assert_eq!(shown(cx, TRACK), stays, "{reveal:?}: under the pointer");
        cx.simulate_mouse_move(point(px(400.), px(400.)), None, Modifiers::default());
        past();
        cx.update(|window, _| window.refresh());
        redraw(cx);
        assert!(!shown(cx, TRACK), "{reveal:?}: the pointer gone");
    }
}
