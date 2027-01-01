//! The focus ring a theme states for `list.row`, round the row of a table
//! its keys are at.

use native_theme::{ListInteraction, ListRule, PartPatch, ThemePatch};

use super::*;
use crate::widgets::tests::part_rings::{is_round, ring_out, rings, with_global_ring};

/// One ring, 3 in and 2 wide, round the whole row, its lower line too: of
/// Windows' table, which is component's, the first row once Tab gave it the
/// focus, then the one a key selected; of KDE's and GNOME's the row of the
/// current cell. None after a press. Without the row's own ring read no
/// table shows one, the view stating none.
#[gpui::test]
fn the_row_a_tables_keys_are_at_has_its_ring(base: &mut TestAppContext) {
    for toolkit in [
        ListInteraction::WinUiListView,
        ListInteraction::QtItemView,
        ListInteraction::GtkListBox,
    ] {
        let mut app = base.clone();
        let one = Some((SelectionMode::Single, SelectionUnit::Rows));
        let (cx, _) = gtk::rows_window_with(&mut app, one, &[], |r| {
            r.list.interaction = Some(toolkit);
            with_global_ring(r);
            let rule = ListRule::new()
                .row(PartPatch::new().focus(Some(ring_out(-3.0, None))))
                .container(PartPatch::new().focus(None));
            r.apply_patch(&ThemePatch::new().list(rule));
        });
        let rung = |cx: &mut VisualTestContext, row: usize, what: &str| {
            let (drawn, row) = (rings(cx), bounds(cx, ROW_NAMES[row]));
            assert_eq!(drawn.len(), 1, "{toolkit:?}, {what}: {drawn:?}");
            assert!(
                is_round(drawn[0], row, [-1.0; 2]),
                "{toolkit:?}, {what}: {drawn:?} round {row:?}"
            );
        };
        assert_eq!(rings(cx).len(), 0, "{toolkit:?}: before the focus");
        if toolkit == ListInteraction::WinUiListView {
            // What stands before the table, then the table by Tab.
            focus_next(cx);
            cx.simulate_keystrokes("tab");
            repaint(cx);
            repaint(cx);
            rung(cx, 0, "the focus by a key");
        }
        let at = centre(bounds(cx, CELL_NAMES[2][0]));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        redraw(cx);
        redraw(cx);
        assert_eq!(rings(cx).len(), 0, "{toolkit:?}: after a press");
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        redraw(cx);
        redraw(cx);
        rung(cx, 3, "a key");
    }
}
