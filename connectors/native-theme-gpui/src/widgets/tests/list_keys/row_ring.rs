//! The focus ring a theme states for `list.row`, round the current row of a
//! list and of a tree.

use native_theme::{ListRule, PartPatch, ThemePatch};

use super::*;
use crate::widgets::tests::part_rings::{WIDE, is_round, ring_out, rings, with_global_ring};

/// `toolkit`'s lists, each row ringed `offset` out, the view stating none,
/// the theme's own ring in the same colour.
fn ringed(offset: f32, toolkit: ListInteraction) -> impl FnOnce(&mut ResolvedTheme) {
    move |r| {
        r.list.interaction = Some(toolkit);
        with_global_ring(r);
        let rule = ListRule::new()
            .row(PartPatch::new().focus(Some(ring_out(offset, None))))
            .container(PartPatch::new().focus(None));
        r.apply_patch(&ThemePatch::new().list(rule));
    }
}

/// The ring lies round the row a key made current, as high as the row less
/// its offset inside it on each side, and goes on with the keys; after a
/// press there is none, nor once the focus is elsewhere. Without the row's
/// own ring read the list, whose view states none, shows its focus nowhere.
#[gpui::test]
fn a_lists_current_row_has_its_ring(base: &mut TestAppContext) {
    let mut wide = Vec::new();
    for (offset, toolkit) in [(-3.0, WINUI), (-1.0, WINUI), (-2.0, GTK)] {
        let mut app = base.clone();
        let (cx, list) = list_window(&mut app, SelectionMode::Single, ringed(offset, toolkit));
        let high = f32::from(bounds(cx, NAMES[1]).top() - bounds(cx, NAMES[0]).top());
        click(cx, 2, Modifiers::none(), true);
        assert_eq!(rows_of(cx, &list).0, Some(2), "precondition");
        assert_eq!(rings(cx).len(), 0, "after a press");
        for row in [3, 4] {
            press(cx, "down");
            assert_eq!(rows_of(cx, &list).0, Some(row), "precondition");
            let drawn = rings(cx);
            assert_eq!(drawn.len(), 1, "row {row}: {drawn:?}");
            let text = bounds(cx, NAMES[row]);
            let ring = drawn[0];
            assert!(ring.contains(&centre(text)), "{ring:?} round {text:?}");
            let want = high + 2.0 * (offset + WIDE);
            assert!(
                (f32::from(ring.size.height) - want).abs() < 0.6,
                "{ring:?}, {want} high"
            );
            wide.push(f32::from(ring.size.width));
        }
        click(cx, 1, Modifiers::none(), true);
        assert_eq!(rings(cx).len(), 0, "after a press again");
        press(cx, "down");
        assert_eq!(rings(cx).len(), 1, "after a key again");
        cx.update(|window, cx| list.other.focus(window, cx));
        redraw(cx);
        assert_eq!(rings(cx).len(), 0, "the focus elsewhere");
    }
    // Two pixels further out at each side.
    assert!((wide[2] - wide[0] - 4.0).abs() < 0.6, "{wide:?}");
}

/// A theme that says nothing of `list.row`'s focus, as kde-breeze, has none
/// round it, its own ring neither, which a row reading the theme's ring for
/// its own would draw.
#[gpui::test]
fn a_row_without_a_ring_of_its_own_draws_none(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(WINUI);
        with_global_ring(r);
    });
    click(cx, 2, Modifiers::none(), true);
    press(cx, "down");
    assert_eq!(rows_of(cx, &list).0, Some(3), "precondition");
    assert_eq!(rings(cx).len(), 0);
}

/// A tree's current row has the same ring, round the row its text lies in;
/// without it, as in the list, none.
#[gpui::test]
fn a_trees_current_row_has_its_ring(base: &mut TestAppContext) {
    let (cx, _) = outline_window_with(base, ringed(-3.0, WINUI));
    press(cx, "down");
    let drawn = rings(cx);
    assert_eq!(drawn.len(), 1, "{drawn:?}");
    let text = bounds(cx, "outline-row-1");
    assert!(drawn[0].contains(&centre(text)), "{drawn:?} round {text:?}");
    assert!(!is_round(drawn[0], text, [0.0; 2]), "the row, not its text");
}
