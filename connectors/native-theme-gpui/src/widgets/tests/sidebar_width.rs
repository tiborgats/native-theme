//! The width of a sidebar a theme states as a part of the window's.

use native_theme::SidebarWidth;

use super::*;
use crate::widgets::{Sidebar, SidebarItem};

/// The sidebar's width under `width`, in a window `window` wide.
fn drawn(cx: &mut TestAppContext, width: Option<SidebarWidth>, window: f32) -> Pixels {
    drawn_in(cx, width, window, false)
}

/// [`drawn`] in a window that draws its own frame and shadow where `framed`,
/// `window` wide without the shadow.
fn drawn_in(
    cx: &mut TestAppContext,
    width: Option<SidebarWidth>,
    window: f32,
    framed: bool,
) -> Pixels {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.sidebar.width = width;
    let mut app = cx.clone();
    let cx = window_with_preset_resolved(
        &mut app,
        &r,
        Box::new(|_, _| {
            div()
                .flex()
                .size_full()
                .child(Sidebar::new("side").item(SidebarItem::new("Item")))
                .into_any_element()
        }),
    );
    let mut shadow = px(0.);
    if framed {
        let handle = cx.update(|window, _| window.window_handle());
        let tiling = gpui::Tiling::default();
        cx.simulate_window_decorations_change(handle, gpui::Decorations::Client { tiling });
        let edge = cx.update(|window, _| gpui_component::window_paddings(window));
        shadow = edge.left + edge.right;
        assert!(shadow > px(0.), "precondition: a shadow at the sides");
    }
    cx.simulate_resize(gpui::size(px(window) + shadow, px(400.)));
    cx.update(|window, _| window.refresh());
    redraw(cx);
    bounds(cx, "side").size.width
}

const QUARTER: SidebarWidth = SidebarWidth::Fraction {
    of_window: 0.25,
    least: 180.0,
    greatest: Some(280.0),
};

/// The part is of the window without the shadow it draws round itself,
/// where the system leaves its frame to it. Taken of the whole surface the
/// sidebar would be a quarter of the shadow too wide.
#[cfg(target_os = "linux")]
#[gpui::test]
fn a_sidebars_part_leaves_the_windows_shadow_out(cx: &mut TestAppContext) {
    assert_eq!(drawn_in(cx, Some(QUARTER), 1000., true), px(250.));
    assert_eq!(drawn_in(cx, Some(QUARTER), 600., true), px(180.));
}

/// `sidebar.width` as a quarter of the window's, 180 at least and 280 at
/// most: between the bounds it follows the window, outside them it is the
/// bound. Read as a fixed width alone, the sidebar would keep the
/// connector's own at each window; a fixed width is the same at each.
#[gpui::test]
fn a_sidebar_is_the_stated_part_of_the_window(cx: &mut TestAppContext) {
    let part = Some(QUARTER);
    for (window, want) in [(1000., 250.), (600., 180.), (1400., 280.)] {
        assert_eq!(drawn(cx, part, window), px(want), "window {window}");
        let fixed = drawn(cx, Some(SidebarWidth::Fixed(220.0)), window);
        assert_eq!(fixed, px(220.), "fixed, window {window}");
        let silent = drawn(cx, None, window);
        assert_eq!(silent, crate::widgets::SIDEBAR_WIDTH, "unstated");
    }
}
