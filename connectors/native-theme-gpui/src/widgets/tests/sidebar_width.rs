//! The width of a sidebar a theme states as a part of the window's.

use native_theme::SidebarWidth;

use super::*;
use crate::widgets::{Sidebar, SidebarItem};

/// The sidebar's width under `width`, in a window `window` wide.
fn drawn(cx: &mut TestAppContext, width: Option<SidebarWidth>, window: f32) -> Pixels {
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
    cx.simulate_resize(gpui::size(px(window), px(400.)));
    redraw(cx);
    bounds(cx, "side").size.width
}

/// `sidebar.width` as a quarter of the window's, 180 at least and 280 at
/// most: between the bounds it follows the window, outside them it is the
/// bound. Read as a fixed width alone, the sidebar would keep the
/// connector's own at each window; a fixed width is the same at each.
#[gpui::test]
fn a_sidebar_is_the_stated_part_of_the_window(cx: &mut TestAppContext) {
    let part = Some(SidebarWidth::Fraction {
        of_window: 0.25,
        least: 180.0,
        greatest: Some(280.0),
    });
    for (window, want) in [(1000., 250.), (600., 180.), (1400., 280.)] {
        assert_eq!(drawn(cx, part, window), px(want), "window {window}");
        let fixed = drawn(cx, Some(SidebarWidth::Fixed(220.0)), window);
        assert_eq!(fixed, px(220.), "fixed, window {window}");
        let silent = drawn(cx, None, window);
        assert_eq!(silent, crate::widgets::SIDEBAR_WIDTH, "unstated");
    }
}
