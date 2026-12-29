//! The line along a tab that is not the selected one: native-theme
//! `TabWidget`'s indicator contract, every tab whose `tab.indicator` states
//! a fill for its own state gets the line (adwaita's hovered and pressed
//! tabs, gnome-black-box.md GN-78).

use gpui::Modifiers;
use native_theme::{Preset, TabIndicatorSide, ThemeContext};

use super::*;

/// kde-more.md K249 (measured): Breeze's accent line lies on the selected
/// tab's outer edge, over the tab's own line, from its first column to its
/// last and 3 high from its first row, its upper corners the tab's 5: the
/// last opaque quad over the tab's first row is the line's, rounded so and
/// shown on its rows alone, and the tab's own line is drawn before it.
#[gpui::test]
fn the_selected_tabs_line_lies_over_the_tabs_own_from_its_first_row(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let look = match TabLook::of(&preset_resolved(Preset::KdeBreeze, &ctx)) {
            Ok(look) => look,
            Err(e) => panic!("kde-breeze's tab bar maps: {e:?}"),
        };
        let Some(line) = look.indicator else {
            panic!("precondition: kde-breeze states the selected tab's line");
        };
        assert_eq!(line.side, TabIndicatorSide::Top, "precondition");
        assert_eq!(line.width, px(3.), "K249");
        assert_eq!(f32::from(look.radius).round(), 5., "K249");
        let mut app = cx.clone();
        let cx = window_with_next(
            &mut app,
            Preset::KdeBreeze,
            &ctx,
            Box::new(|_, _| {
                let one = Tab::new("One").debug_selector(|| "one".into());
                let bar = TabBar::new("t").child(one).child(Tab::new("Two"));
                div().p(px(20.)).child(bar).into_any_element()
            }),
        );
        redraw(cx);
        let tab = bounds(cx, "one");
        let (shown, radii, over) = cx.update(|window, _| {
            let scale = window.scale_factor();
            let first_row = point(tab.center().x, tab.top() + px(0.5)).scale(scale);
            let quads = super::scene_read::scene_quads(window);
            let ink = quads
                .iter()
                .rposition(|q| q.background.as_solid() == Some(line.color))
                .unwrap_or_else(|| panic!("no line drawn"));
            let q = &quads[ink];
            let over = quads[ink + 1..].iter().any(|q| {
                let painted = |c: gpui::Hsla| c.a > 0.0;
                let edged = q.border_widths.top.0 > 0.0 && painted(q.border_color);
                q.bounds.contains(&first_row)
                    && (edged || q.background.as_solid().is_some_and(painted))
            });
            let shown = q.bounds.intersect(&q.content_mask.bounds);
            let logical = |v: gpui::ScaledPixels| v.0 / scale;
            (
                [
                    logical(shown.left()),
                    logical(shown.right()),
                    logical(shown.top()),
                    logical(shown.bottom()),
                ],
                [
                    logical(q.corner_radii.top_left),
                    logical(q.corner_radii.top_right),
                ],
                over,
            )
        });
        let top = f32::from(tab.top());
        let want = [f32::from(tab.left()), f32::from(tab.right()), top, top + 3.];
        assert_eq!(shown, want, "{ctx:?}: where the line is shown");
        assert!(
            radii
                .iter()
                .all(|r| (r - f32::from(look.radius)).abs() < 0.01),
            "{ctx:?}: the line's upper corners {radii:?}, the tab's {:?}",
            look.radius
        );
        assert!(
            !over,
            "{ctx:?}: something is drawn over the line's first row"
        );
    }
}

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
