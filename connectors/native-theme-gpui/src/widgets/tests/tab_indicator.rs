//! The line along a tab that is not the selected one: native-theme
//! `TabWidget`'s indicator contract, every tab whose `tab.indicator` states
//! a fill for its own state gets the line (adwaita's hovered and pressed
//! tabs, gnome-black-box.md GN-78).

use gpui::Modifiers;
use native_theme::{Preset, TabIndicatorSide, ThemeContext};

use super::*;

/// adwaita states a line on a hovered or pressed unselected tab and none at
/// rest: at rest the tab paints no line; hovered it paints
/// `indicator(HOVER)`'s fill as thick as stated along its bottom, the
/// selected tab's line kept.
#[gpui::test]
fn a_hovered_tab_carries_the_line_its_indicator_states(cx: &mut TestAppContext) {
    let ctx = ThemeContext::light();
    let cx = window_with_next(
        cx,
        Preset::Adwaita,
        &ctx,
        Box::new(|_, _| {
            div()
                .child(
                    TabBar::new("t")
                        .child(Tab::new("One").debug_selector(|| "one".into()))
                        .child(Tab::new("Two").debug_selector(|| "two".into()))
                        .selected_index(1),
                )
                .into_any_element()
        }),
    );
    let look = match TabLook::of(&preset_resolved(Preset::Adwaita, &ctx)) {
        Ok(look) => look,
        Err(e) => panic!("adwaita's tab bar maps: {e:?}"),
    };
    assert_eq!(look.idle_indicator, None, "precondition: no line at rest");
    let Some(hover) = look.hover_indicator else {
        panic!("precondition: adwaita states a hovered tab's line (GN-78)");
    };
    assert_eq!(
        hover.side,
        TabIndicatorSide::Bottom,
        "precondition: along the bottom"
    );
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    redraw(cx);
    let one = bounds(cx, "one");
    let lines = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let b = one.scale(window.scale_factor());
            super::scene_read::scene_quads(window)
                .into_iter()
                .filter(|q| {
                    q.background.as_solid() == Some(hover.color) && b.contains(&q.bounds.center())
                })
                .map(|q| q.bounds)
                .collect::<Vec<_>>()
        })
    };
    let rest = lines(cx);
    assert!(rest.is_empty(), "a line at rest: {rest:?}");
    cx.simulate_mouse_move(one.center(), None, Modifiers::default());
    redraw(cx);
    let drawn = lines(cx);
    let scale = cx.update(|window, _| window.scale_factor());
    assert!(
        drawn.iter().any(|b| {
            (b.size.height.0 - f32::from(hover.width) * scale).abs() < 0.01
                && (b.origin.y.0 + b.size.height.0 - f32::from(one.bottom()) * scale).abs() < 0.01
        }),
        "no line {:?} high along the hovered tab's bottom {one:?}: {drawn:?}",
        hover.width
    );
    assert!(
        cx.debug_bounds("native-tab-indicator").is_some(),
        "the selected tab's line kept"
    );
}
