//! A scroll bar's groove painted narrower than it is
//! (`scrollbar.track_painted_width`, gnome-rows.md GN-84.19).

use gpui::{MouseButton, ScrollHandle};

use super::*;

const TRACK: &str = "native-scroll-bar-vertical-track";
const THUMB: &str = "native-scroll-bar-vertical-thumb";

/// The area's side; its content is four times as high.
const SIDE: f32 = 200.0;

/// A [`crate::widgets::scroll_area`] under kde-breeze whose theme states the
/// groove painted `painted` wide; its handle.
fn area(cx: &mut TestAppContext, painted: Option<f32>) -> (&mut VisualTestContext, ScrollHandle) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let handle = ScrollHandle::new();
    let tracked = handle.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.scrollbar.track_painted_width = painted,
        Box::new(move |_, _| {
            let content = div().w_full().h(px(4.0 * SIDE));
            div()
                .w(px(SIDE))
                .h(px(SIDE))
                .child(
                    crate::widgets::scroll_area("area", &tracked, content)
                        .mode(gpui_base::ScrollbarMode::Always),
                )
                .into_any_element()
        }),
    );
    for _ in 0..2 {
        cx.run_until_parked();
        redraw(cx);
    }
    (cx, handle)
}

/// A narrower groove is painted in the middle of the bar, its whole length
/// long; the handle and the pointer keep the whole width: a press beside the
/// painted groove still moves the handle. One stated wider than the bar, or
/// none, is painted as wide as the bar. Without the reader all three are.
#[gpui::test]
fn a_groove_is_painted_as_wide_as_the_theme_says(cx: &mut TestAppContext) {
    let (silent, _) = area(cx, None);
    let (whole, thumb) = (bounds(silent, TRACK), bounds(silent, THUMB));
    let (wide, _) = area(cx, Some(500.0));
    assert_eq!(bounds(wide, TRACK), whole, "cut to the bar");
    let (cx, handle) = area(cx, Some(4.0));
    let track = bounds(cx, TRACK);
    assert_eq!(track.size, gpui::size(px(4.0), whole.size.height));
    assert_eq!(track.center(), whole.center());
    assert_eq!(bounds(cx, THUMB), thumb, "the handle keeps its place");
    let beside = point(whole.left() + px(1.0), whole.bottom() - px(20.0));
    assert!(!track.contains(&beside), "{track:?} in {whole:?}");
    cx.simulate_mouse_down(beside, MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert!(handle.offset().y < px(0.0), "{:?}", handle.offset());
}
