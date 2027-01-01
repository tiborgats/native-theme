//! The focus ring a theme states for `sidebar.item`, round the current item.

use native_theme::{PartPatch, SidebarRule, ThemePatch};

use super::*;
use crate::widgets::tests::part_rings::{
    is_round, ring_out, rings, switch_window, with_global_ring,
};

/// `toolkit`'s side bar, `item`'s focus for the item and `container`'s for
/// the panel, the theme's own ring in the same colour.
fn ringed(
    toolkit: SidebarInteraction,
    item: PartPatch,
    container: PartPatch,
) -> impl FnOnce(&mut ResolvedTheme) {
    move |r| {
        r.sidebar.interaction = Some(toolkit);
        with_global_ring(r);
        let rule = SidebarRule::new().item(item).container(container);
        r.apply_patch(&ThemePatch::new().sidebar(rule));
    }
}

/// The one ring lies round the item a key is at, by its own offset from the
/// item's fill, with a panel that states none and with one that states a
/// ring itself; a press takes it away. Without the item's own ring read the
/// first draws none and the second the panel's, 4 further out.
#[gpui::test]
fn a_side_bars_item_has_its_ring(base: &mut TestAppContext) {
    let own = PartPatch::new().focus(Some(ring_out(0.0, None)));
    for (toolkit, panel) in [
        (WINUI, None),
        (WINUI, Some(ring_out(4.0, None))),
        (GTK, None),
    ] {
        let what = format!("{toolkit:?}, the panel's: {}", panel.is_some());
        let mut app = base.clone();
        let edit = ringed(toolkit, own.clone(), PartPatch::new().focus(panel));
        let (cx, _) = side_window(&mut app, 2, edit);
        press(cx, "down");
        let drawn = rings(cx);
        assert_eq!(drawn.len(), 1, "{what}: {drawn:?}");
        // The item's box is its rectangle inset by its margin.
        let margin = cx.update(|_, cx| {
            let ThemeSource::Next(r) = ThemeSource::of(cx).expect("a theme");
            r.sidebar.item(native_theme::WidgetState::NONE).margin
        });
        let whole = bounds(cx, ITEMS[3]);
        let fill = Bounds::from_corners(
            point(whole.left() + px(margin.left), whole.top() + px(margin.top)),
            point(
                whole.right() - px(margin.right),
                whole.bottom() - px(margin.bottom),
            ),
        );
        assert!(
            is_round(drawn[0], fill, [2.0; 2]),
            "{what}: {drawn:?} round {fill:?}"
        );
        let at = centre(bounds(cx, ITEMS[1]));
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        redraw(cx);
        assert_eq!(rings(cx).len(), 0, "{what}: after a press");
    }
}

/// The ring is gone once the window was left for another and made active
/// again, until a key moves the item again, as the theme shows the ring for
/// a key's focus alone. Kept as the key said, it would come back with the
/// window.
#[gpui::test]
fn a_side_bars_ring_does_not_come_back_with_the_window(base: &mut TestAppContext) {
    for toolkit in [WINUI, GTK] {
        let mut app = base.clone();
        let own = PartPatch::new().focus(Some(ring_out(0.0, None)));
        let edit = ringed(toolkit, own, PartPatch::new().focus(None));
        let (cx, _) = side_window(&mut app, 2, edit);
        press(cx, "down");
        assert_eq!(rings(cx).len(), 1, "{toolkit:?}: after a key");
        switch_window(cx);
        assert_eq!(rings(cx).len(), 0, "{toolkit:?}: the window again");
        press(cx, "down");
        assert_eq!(rings(cx).len(), 1, "{toolkit:?}: after a key again");
    }
}

/// An item that states it has no focus look has none, though the panel
/// states a ring, which would be drawn round it without the item read.
#[gpui::test]
fn an_item_without_a_ring_draws_none(base: &mut TestAppContext) {
    let panel = PartPatch::new().focus(Some(ring_out(0.0, None)));
    let none = PartPatch::new().focus(None);
    let (cx, _) = side_window(base, 2, ringed(WINUI, none, panel));
    press(cx, "down");
    assert_eq!(rings(cx).len(), 0);
}
