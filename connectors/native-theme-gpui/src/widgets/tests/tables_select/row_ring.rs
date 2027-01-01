//! The focus ring a theme states for `list.row`, round the row of a table
//! its keys are at.

use native_theme::{ListInteraction, ListRule, PartPatch, ThemePatch};

use super::*;
use crate::widgets::tests::part_rings::{
    is_round, ring_out, rings, switch_window, wheel, with_global_ring,
};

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

/// Outside a `TableLayer` component's cells are drawn after the ring: in a
/// table that selects rows none of them fills anything, so nothing with a
/// fill lies over the ring of the row a key selected, the pointer on it, in
/// Windows' own look. Were the ring drawn before its row's own fills, or a
/// cell given one, that fill would lie over the ring.
#[gpui::test]
fn no_fill_lies_over_a_rows_ring_outside_a_table_layer(base: &mut TestAppContext) {
    let windows = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let one = Some((SelectionMode::Single, SelectionUnit::Rows));
    // High enough that no scroll bar stands over the rows.
    let (cx, _) = gtk::rows_window_high(base, one, &[], 800., move |r| {
        *r = windows;
        with_global_ring(r);
        let rule = ListRule::new()
            .row(PartPatch::new().focus(Some(ring_out(-3.0, None))))
            .container(PartPatch::new().focus(None));
        r.apply_patch(&ThemePatch::new().list(rule));
    });
    let at = centre(bounds(cx, CELL_NAMES[2][0]));
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    redraw(cx);
    let at = centre(bounds(cx, CELL_NAMES[3][0]));
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.run_until_parked();
    repaint(cx);
    assert_eq!(rings(cx).len(), 1, "precondition");
    let over = cx.update(|window, _| {
        let quads = scene_quads(window);
        let colour = crate::hsla(OUTER);
        let ring = quads
            .iter()
            .find(|q| q.border_widths.top.0 > 0.0 && q.border_color == colour)
            .expect("the ring");
        let (outer, line) = (ring.bounds, ring.border_widths.top.0);
        let hole = [
            outer.left().0 + line,
            outer.top().0 + line,
            outer.right().0 - line,
            outer.bottom().0 - line,
        ];
        quads
            .iter()
            .filter(|q| q.order > ring.order && !q.background.is_transparent())
            .map(|q| q.bounds)
            .filter(|b| {
                let within = b.left().0 >= hole[0]
                    && b.top().0 >= hole[1]
                    && b.right().0 <= hole[2]
                    && b.bottom().0 <= hole[3];
                b.intersects(&outer) && !within
            })
            .collect::<Vec<_>>()
    });
    assert!(over.is_empty(), "{over:?} over the ring");
}

/// The ring is the table's: its row scrolled out by the wheel, the pointer
/// moved meanwhile, and back in has it again; a press on the ringed row
/// takes it, and so does the window left and made active again. With the
/// answer kept with the row the first would find none and the others one.
#[gpui::test]
fn a_rows_ring_is_kept_with_its_table(base: &mut TestAppContext) {
    for toolkit in [
        ListInteraction::WinUiListView,
        ListInteraction::QtItemView,
        ListInteraction::GtkListBox,
    ] {
        let mut app = base.clone();
        let one = Some((SelectionMode::Single, SelectionUnit::Rows));
        let (cx, _) = gtk::rows_window_high(&mut app, one, &[], 200., |r| {
            r.list.interaction = Some(toolkit);
            with_global_ring(r);
            let rule = ListRule::new()
                .row(PartPatch::new().focus(Some(ring_out(-3.0, None))))
                .container(PartPatch::new().focus(None));
            r.apply_patch(&ThemePatch::new().list(rule));
        });
        let pressed = |cx: &mut VisualTestContext, row: usize| {
            let at = centre(bounds(cx, CELL_NAMES[row][0]));
            cx.simulate_mouse_move(at, None, Modifiers::none());
            cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            cx.run_until_parked();
            redraw(cx);
            redraw(cx);
            at
        };
        let down = |cx: &mut VisualTestContext| {
            cx.simulate_keystrokes("down");
            cx.run_until_parked();
            redraw(cx);
            redraw(cx);
        };
        let at = pressed(cx, 0);
        down(cx);
        let drawn = rings(cx);
        assert_eq!(drawn.len(), 1, "{toolkit:?}: after a key");
        wheel(cx, at, 400.);
        assert!(
            cx.debug_bounds(ROW_NAMES[1]).is_none(),
            "{toolkit:?}: precondition"
        );
        wheel(cx, at, -400.);
        assert_eq!(rings(cx), drawn, "{toolkit:?}: scrolled back");
        pressed(cx, 1);
        assert_eq!(rings(cx).len(), 0, "{toolkit:?}: a press on it");
        down(cx);
        assert_eq!(rings(cx).len(), 1, "{toolkit:?}: after a key again");
        switch_window(cx);
        assert_eq!(rings(cx).len(), 0, "{toolkit:?}: the window again");
    }
}
