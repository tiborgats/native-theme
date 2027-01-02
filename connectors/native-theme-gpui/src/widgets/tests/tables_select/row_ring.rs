//! The focus ring a theme states for `list.row`, round the row of a table
//! its keys are at.

use native_theme::{ListInteraction, ListRule, PartPatch, ThemePatch};

use super::*;
use crate::widgets::tests::part_rings::{
    is_round, ring_out, rings, switch_window, wheel, with_global_ring,
};

/// One ring, 3 in and 2 wide, round the whole row, its lower line too: of
/// Windows' table, which is component's, the first row once Tab gave it the
/// focus, then the one a key selected; of macOS' the same; of KDE's and
/// GNOME's the row of the current cell. None after a press. Without the
/// row's own ring read no table shows one, the view stating none.
#[gpui::test]
fn the_row_a_tables_keys_are_at_has_its_ring(base: &mut TestAppContext) {
    for toolkit in [
        ListInteraction::WinUiListView,
        ListInteraction::NsTableView,
        ListInteraction::QtItemView,
        ListInteraction::GtkListBox,
    ] {
        let mut app = base.new_app();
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
        let first = [ListInteraction::WinUiListView, ListInteraction::NsTableView];
        if first.contains(&toolkit) {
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

/// A window of [`Picks`] under kde-breeze light with `edit` made to it, the
/// table in no [`TablePlace`], 400 wide and 480 high, and its state.
fn unplaced_window(
    cx: &mut TestAppContext,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> (&mut VisualTestContext, PicksState) {
    let held: Rc<RefCell<Option<PicksState>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |window, cx| {
            let parts = TableParts::of(cx, gpui_component::Size::default());
            let state = window.use_keyed_state("unplaced", cx, |window, cx| {
                let source = Picks {
                    parts,
                    mode: None,
                    rows: ROWS,
                    off: Vec::new(),
                    told: Rc::default(),
                    menus: Rc::default(),
                    heads: Rc::default(),
                    row_menus: false,
                    slot: None,
                };
                TableMirror::state(source, window, cx)
            });
            *kept.borrow_mut() = Some(state.clone());
            div()
                .w(px(400.))
                .h(px(480.))
                .child(TableMirror::data_table(&state, cx))
                .into_any_element()
        }),
    );
    let state = held.borrow().clone().expect("the table was drawn");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    (cx, state)
}

/// A table in no [`TablePlace`], whose keys and presses are component's
/// under every toolkit's rules, has its ring round the row component
/// selected, by a key and from code. Without the mirror told of component's
/// selection the ring stays round the first row.
#[gpui::test]
fn a_table_in_no_place_rings_the_row_it_selected(base: &mut TestAppContext) {
    for toolkit in [
        ListInteraction::WinUiListView,
        ListInteraction::QtItemView,
        ListInteraction::GtkListBox,
    ] {
        let mut app = base.new_app();
        let (cx, state) = unplaced_window(&mut app, |r| {
            r.list.interaction = Some(toolkit);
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
        cx.run_until_parked();
        redraw(cx);
        assert_eq!(rings(cx).len(), 0, "{toolkit:?}: after a press");
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        for row in [3, 5] {
            if row == 5 {
                cx.update(|_, cx| state.update(cx, |table, cx| table.set_selected_row(5, cx)));
                cx.run_until_parked();
            }
            redraw(cx);
            redraw(cx);
            assert_eq!(
                cx.update(|_, cx| state.read(cx).selection()),
                TableSelection::Row(row),
                "{toolkit:?}: precondition"
            );
            let (drawn, place) = (rings(cx), bounds(cx, ROW_NAMES[row]));
            assert_eq!(drawn.len(), 1, "{toolkit:?}, row {row}: {drawn:?}");
            assert!(
                is_round(drawn[0], place, [-1.0; 2]),
                "{toolkit:?}: {drawn:?} round row {row}, {place:?}"
            );
        }
    }
}

/// Under kde-breeze the cell under the pointer in the row such a table
/// selected is filled as a selected one's, `Highlight.lighter(110)`
/// (issue 4's rationale, L3), and another row's is not. Without the mirror told of
/// the selection the selected row's cell is filled as any other's.
#[gpui::test]
fn a_table_in_no_place_hovers_its_selected_row_as_one(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let chosen = WidgetState::SELECTED | WidgetState::HOVER;
    let fill = crate::fill_of(
        &r.list.highlight(crate::widgets::table_parts::table(chosen)),
        "list.highlight",
    )
    .ok()
    .flatten()
    .expect("a selected row's fill under the pointer");
    let (cx, state) = unplaced_window(cx, |_| {});
    cx.update(|_, cx| state.update(cx, |table, cx| table.set_selected_row(3, cx)));
    cx.run_until_parked();
    redraw(cx);
    for row in [3, 2] {
        let at = centre(bounds(cx, CELL_NAMES[row][0]));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.run_until_parked();
        repaint(cx);
        let filled = cx.update(|window, _| {
            let at = at.scale(window.scale_factor());
            scene_quads(window)
                .iter()
                .any(|q| q.background.as_solid() == Some(fill) && q.bounds.contains(&at))
        });
        assert_eq!(filled, row == 3, "the pointer on row {row}");
    }
}

/// The ring is the table's: its row scrolled out by the wheel, the pointer
/// moved meanwhile, and back in has it again; a press on the ringed row
/// takes it, and so does the window left and made active again. With the
/// answer kept with the row the first would find none and the others one.
#[gpui::test]
fn a_rows_ring_is_kept_with_its_table(base: &mut TestAppContext) {
    for toolkit in [
        ListInteraction::WinUiListView,
        ListInteraction::NsTableView,
        ListInteraction::QtItemView,
        ListInteraction::GtkListBox,
    ] {
        let mut app = base.new_app();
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
