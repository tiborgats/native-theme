//! The flares of a selected tab the strip scrolled into view
//! (docs/platform-facts.md §2.11, `active_outward_corner_radius`).

use super::*;
use crate::widgets::tab_bar::TAB_STRIP_SELECTOR;

/// A windows-11 bar too narrow for its eight tabs, whose selected tab
/// changes: each tab it scrolls to, from either side and at both ends, shows
/// both its flares whole. Without the room the bar keeps beside it, the tab
/// stands at the strip's edge, where the strip cuts its outer flare off
/// (backlog 5075).
#[gpui::test]
fn a_tab_scrolled_into_view_shows_both_its_flares(cx: &mut TestAppContext) {
    let r = windows_11(Some(4.), |_| {});
    let look = TabLook::of(&r);
    assert!(look.is_ok(), "windows-11 draws the connector's bar");
    let Ok(look) = look else { return };
    let handle = gpui::ScrollHandle::new();
    let selected = Rc::new(Cell::new(0));
    let (tracked, chosen) = (handle.clone(), selected.clone());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let bar = TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(chosen.get())
                .track_scroll(&tracked);
            div().flex_none().w(px(330.)).child(bar).into_any_element()
        }),
    );
    repaint(cx);
    assert!(
        handle.max_offset().x > px(0.),
        "precondition: the tabs overflow"
    );
    for ix in [3, 7, 4, 0] {
        selected.set(ix);
        // The frame that scrolls to the tab and the one the bar asks for.
        repaint(cx);
        repaint(cx);
        let (tab, strip) = (bounds(cx, TAB_NAMES[ix]), bounds(cx, TAB_STRIP_SELECTOR));
        assert!(
            tab.left() - strip.left() >= px(3.5) && strip.right() - tab.right() >= px(3.5),
            "{}: {tab:?} leaves no room for its flares in {strip:?}",
            TAB_NAMES[ix]
        );
        let settled = handle.offset();
        assert_flares_painted(cx, &tab_bar::flare_quads(tab, &look), TAB_NAMES[ix]);
        repaint(cx);
        assert_eq!(handle.offset(), settled, "the strip stands still");
    }
}

/// A tab that does not curve out is revealed as gpui reveals it, at the
/// strip's edge: the bar moves no strip under a theme that states no outward
/// radius.
#[gpui::test]
fn a_tab_without_flares_is_revealed_at_the_strips_edge(cx: &mut TestAppContext) {
    let r = windows_11(None, |_| {});
    let selected = Rc::new(Cell::new(0));
    let chosen = selected.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let bar = TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(chosen.get());
            div().flex_none().w(px(330.)).child(bar).into_any_element()
        }),
    );
    repaint(cx);
    selected.set(4);
    repaint(cx);
    repaint(cx);
    let (tab, strip) = (bounds(cx, TAB_NAMES[4]), bounds(cx, TAB_STRIP_SELECTOR));
    assert!(
        (f32::from(tab.right()) - f32::from(strip.right())).abs() <= 0.5,
        "{tab:?} in {strip:?}"
    );
}
