//! The width of a scroll bar and its handle for what the pointer does
//! (0.8.4, GNOME's floating bar: GN-84.19, E38), read from the boxes laid
//! out.

use gpui::{MouseButton, ScrollHandle};
use native_theme::{PartPatch, ResolvedTheme, ScrollbarRule, ThemePatch};

use super::*;

const TRACK: &str = "native-scroll-bar-vertical-track";
const THUMB: &str = "native-scroll-bar-vertical-thumb";

/// The area's side; its content is four times as high.
const SIDE: f32 = 200.;

/// A window under kde-breeze, `edit` applied, drawing a scroll area `SIDE`
/// square that scrolls down, its bar always shown. With less motion, so a
/// width is there at once.
fn area(cx: &mut TestAppContext, edit: impl FnOnce(&mut ResolvedTheme)) -> &mut VisualTestContext {
    cx.update(|cx| cx.set_reduce_motion(true));
    let handle = ScrollHandle::new();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |_, _| {
            div()
                .w(px(SIDE))
                .h(px(SIDE))
                .child(
                    crate::widgets::scroll_area("area", &handle, div().w_full().h(px(SIDE * 4.)))
                        .mode(gpui_base::ScrollbarMode::Always),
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
