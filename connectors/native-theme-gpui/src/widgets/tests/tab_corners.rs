//! The corners of a tab bar's unselected tabs, by their place in the bar
//! (docs/platform-facts.md §2.11, `border.corner_radius`, KDE: on the row's
//! outer ends only).

use native_theme::{CornerRadius, Corners, GroupPosition, PartPatch, TabRule, ThemePatch};

use super::*;
use crate::fill_of;

const TABS: [&str; 4] = ["one", "two", "three", "four"];

/// A patch that rounds the unselected tabs at `position`, `radius` at the
/// top left and `right` at the top right.
fn rounded(position: GroupPosition, radius: f32, right: f32) -> ThemePatch {
    let corners = Corners {
        radius: CornerRadius::PerCorner {
            top_left: radius,
            top_right: right,
            bottom_right: 0.0,
            bottom_left: 0.0,
        },
        ..Corners::NONE
    };
    ThemePatch::new().tab(
        TabRule::new()
            .position(position)
            .tab(PartPatch::new().corners(corners)),
    )
}

/// The corner radii, top left and top right in logical pixels, of the
/// quads of `fill` painted on the box of `tab`.
fn radii_of(cx: &mut VisualTestContext, tab: &'static str, fill: Hsla) -> Vec<[f32; 2]> {
    let b = bounds(cx, tab);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let b = b.scale(scale);
        scene_quads(window)
            .iter()
            .filter(|q| q.bounds == b)
            .filter(|q| {
                let painted = q.background.as_solid();
                painted.is_some_and(|painted| super::button::same(painted, fill))
            })
            .map(|q| {
                [q.corner_radii.top_left, q.corner_radii.top_right].map(|radius| radius.0 / scale)
            })
            .collect()
    })
}

/// A theme that rounds the unselected tabs at the bar's two ends, each at
/// its outer corner, has them drawn so, and the tab between square. Without
/// the tab's place in the query, and without the corners in its part, each
/// is square.
#[gpui::test]
fn an_end_tabs_fill_takes_the_corners_of_its_place(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let stated = r.tab.tab(WidgetState::SELECTED).corners;
    let CornerRadius::PerCorner {
        top_left: radius, ..
    } = stated.radius
    else {
        panic!("kde-breeze rounds the selected tab's top corners (K249): {stated:?}");
    };
    r.apply_patch(&rounded(GroupPosition::First, radius, 0.0));
    r.apply_patch(&rounded(GroupPosition::Last, 0.0, radius));
    let fill = fill_of(&r.tab.tab(WidgetState::NONE), "tab.tab")
        .ok()
        .flatten()
        .expect("kde-breeze fills an unselected tab");
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            // Wide enough for the four: gpui paints no quad of a tab the
            // strip's edge hides.
            div()
                .w(px(600.))
                .child(
                    TabBar::new("t")
                        .children(TABS.map(|name| Tab::new(name).debug_selector(|| name.into())))
                        .selected_index(1),
                )
                .into_any_element()
        }),
    );
    // Away from the first tab, which the window opens under, and past the
    // fade of its hovered fill.
    cx.simulate_mouse_move(point(px(500.), px(400.)), None, Modifiers::default());
    redraw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(200));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    for (tab, want) in [
        ("one", [radius, 0.0]),
        ("three", [0.0, 0.0]),
        ("four", [0.0, radius]),
    ] {
        assert_eq!(radii_of(cx, tab, fill), [want], "the tab {tab}");
    }
}
