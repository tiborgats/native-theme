//! A scrolled area's content fading at the edges it can be scrolled past
//! (`layout.scroll_edge_fade`).

use gpui::ScrollHandle;

use super::*;

const AREA: &str = "faded-area";

/// The area's side; its content is four times as high.
const SIDE: f32 = 200.0;

/// A [`crate::widgets::scroll_area`] under kde-breeze whose theme states
/// `fade`; its handle.
fn area(cx: &mut TestAppContext, fade: Option<bool>) -> (&mut VisualTestContext, ScrollHandle) {
    let handle = ScrollHandle::new();
    let tracked = handle.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.layout.scroll_edge_fade = fade,
        Box::new(move |_, _| {
            let content = div().w_full().h(px(4.0 * SIDE));
            div()
                .debug_selector(|| AREA.into())
                .w(px(SIDE))
                .h(px(SIDE))
                .child(crate::widgets::scroll_area("area", &tracked, content))
                .into_any_element()
        }),
    );
    for _ in 0..2 {
        cx.run_until_parked();
        redraw(cx);
    }
    (cx, handle)
}

/// The tops and the bottoms of the gradients painted in the area, from the
/// area's top.
fn fades(cx: &mut VisualTestContext) -> Vec<(f32, f32)> {
    let area = bounds(cx, AREA);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let mut found: Vec<(f32, f32)> = scene_quads(window)
            .into_iter()
            .filter(|q| q.background.as_solid().is_none() && !q.background.is_transparent())
            .map(|q| {
                let top = q.bounds.origin.y.0 / scale - area.top().as_f32();
                (top, top + q.bounds.size.height.0 / scale)
            })
            .filter(|(top, foot)| *top >= -0.5 && *foot <= SIDE + 0.5)
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found
    })
}

/// At its start the content fades at the foot alone, in its middle at both
/// edges, at its end at the top alone, each 1.5 rem high. Without the reader
/// no edge has a fade.
#[gpui::test]
fn the_content_fades_at_the_edges_it_goes_on_past(cx: &mut TestAppContext) {
    let (cx, handle) = area(cx, Some(true));
    let reach = cx.update(|window, _| window.rem_size().as_f32()) * 1.5;
    let (top, foot) = ((0.0, reach), (SIDE - reach, SIDE));
    for (offset, expected) in [
        (0.0, vec![foot]),
        (-SIDE, vec![top, foot]),
        (-3.0 * SIDE, vec![top]),
    ] {
        handle.set_offset(point(px(0.0), px(offset)));
        cx.update(|window, _| window.refresh());
        redraw(cx);
        let found = fades(cx);
        let near =
            |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 1.0 && (a.1 - b.1).abs() < 1.0;
        assert!(
            found.len() == expected.len() && found.iter().zip(&expected).all(|(a, b)| near(*a, *b)),
            "at {offset}: {found:?}, not {expected:?}"
        );
    }
}

/// How many fades into `ground` at the foot of an area the last frame
/// painted.
pub(super) fn foot_fades_into(cx: &mut VisualTestContext, ground: gpui::Hsla) -> usize {
    let fade = gpui::linear_gradient(
        180.,
        gpui::linear_color_stop(ground.opacity(0.), 0.),
        gpui::linear_color_stop(ground, 1.),
    );
    cx.update(|window, _| {
        scene_quads(window)
            .iter()
            .filter(|q| q.background == fade)
            .count()
    })
}

/// kde-breeze with fading edges, and its window's fill.
pub(super) fn faded_kde() -> (native_theme::ResolvedTheme, gpui::Hsla) {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.layout.scroll_edge_fade = Some(true);
    let window = r.colors.window.background.expect("kde-breeze states it");
    (r, crate::hsla(window))
}

/// The items of a sidebar and the rows of a menu fade into the panel they
/// lie in, whose fill is not the window's. Without the panel handed on they
/// fade into the window's.
#[gpui::test]
fn a_panels_content_fades_into_the_panel(cx: &mut TestAppContext) {
    use crate::widgets::{Menu, MenuItem, Sidebar, SidebarItem};
    let (mut r, window) = faded_kde();
    // Where the theme states `QMenu` a long menu has scrollers instead.
    r.menu.interaction = None;
    let sidebar = crate::fill_color(&r.sidebar.container(WidgetState::NONE));
    let menu = crate::fill_color(&r.menu.panel(WidgetState::NONE));
    let held: Rc<std::cell::RefCell<Option<Entity<Menu>>>> = Rc::default();
    let side: Build = Box::new(|_, _| {
        let side = (0..40).fold(Sidebar::new("side"), |side, ix| {
            side.item(SidebarItem::new(format!("Item {ix}")))
        });
        div().size(px(200.)).flex().child(side).into_any_element()
    });
    let rows: Build = Box::new(move |_, cx| {
        let menu = held
            .borrow_mut()
            .get_or_insert_with(|| {
                Menu::inline(cx, |b| {
                    (0..40).fold(b, |b, ix| b.item(MenuItem::new(format!("Row {ix}"))))
                })
            })
            .clone();
        div().flex().items_start().child(menu).into_any_element()
    });
    for (what, fill, build) in [("sidebar", sidebar, side), ("menu", menu, rows)] {
        let fill = fill.expect("kde-breeze fills its panels");
        assert_ne!(fill, window, "{what}: precondition");
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(&mut app, &r, build);
        cx.simulate_resize(gpui::size(px(400.), px(300.)));
        // Laid out, and the menu's own way in over.
        super::overlay::settle(cx);
        cx.update(|window, _| window.refresh());
        redraw(cx);
        assert_eq!(foot_fades_into(cx, fill), 1, "{what}: into its panel");
        assert_eq!(foot_fades_into(cx, window), 0, "{what}: into the window");
    }
}

/// A theme that states no fade, or that there is none, paints none.
#[gpui::test]
fn no_fade_where_the_theme_states_none(cx: &mut TestAppContext) {
    for fade in [None, Some(false)] {
        let (cx, handle) = area(cx, fade);
        handle.set_offset(point(px(0.0), px(-SIDE)));
        cx.update(|window, _| window.refresh());
        redraw(cx);
        assert!(fades(cx).is_empty(), "{fade:?}");
    }
}
