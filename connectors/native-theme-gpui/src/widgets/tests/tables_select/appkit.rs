//! A table of rows under macOS' lists (`list.interaction` `NsTableView`),
//! which answers as the list of its rows (macos-rows.md F2I-3, MAC-48.1).

use native_theme::ListInteraction;

use super::gtk::{
    ALL, Drawn, ONE, SEVERAL, focus_other, other_focused, rows_of, rows_window, rows_window_high,
};
use super::*;

/// [`rows_window`] under macOS' rules.
fn mac_window<'a>(
    cx: &'a mut TestAppContext,
    mode: Option<(SelectionMode, SelectionUnit)>,
    off: &'static [usize],
) -> (&'a mut VisualTestContext, Drawn) {
    rows_window(cx, mode, off, ListInteraction::NsTableView)
}

/// The keys after a click on row 2, the current row, the selected ones and
/// the fact row, whatever the table's mode. Under component's keys Home and
/// End select a column, and no letter does anything.
type Case = (&'static str, usize, &'static [usize], &'static str);
const KEYS: &[Case] = &[
    ("down", 3, &[3], "F2I-3.1"),
    ("up", 1, &[1], "F2I-3.1"),
    ("end", 2, &[2], "F2I-3.2"),
    ("home", 0, &[0], "Home as gpui-component's list"),
    ("b", 1, &[1], "F2I-3.3"),
    ("b e", 2, &[2], "F2I-3.3"),
    ("b down e", 5, &[5], "a key ends the letters"),
    ("b right e", 5, &[5], "component's key ends them too"),
    ("pagedown", 11, &[11], "the page keys as component's"),
    ("right down", 3, &[3], "a column's choice moves no row"),
];

/// Those of a table that selects several.
const SEVERAL_KEYS: &[Case] = &[
    ("shift-down shift-down", 4, &[2, 3, 4], "F2I-3.1"),
    ("shift-down shift-down shift-up", 3, &[2, 3], "F2I-3.1"),
    ("secondary-a", 2, ALL, "every row"),
];

/// F2I-3.1 to F2I-3.3: the list's keys in a table with columns, its mode
/// named or component's own.
#[gpui::test]
fn macoss_keys_in_a_table(base: &mut TestAppContext) {
    for (mode, cases) in [
        (SEVERAL, KEYS),
        (SEVERAL, SEVERAL_KEYS),
        (ONE, KEYS),
        (None, KEYS),
    ] {
        for &(keys, current, selected, row) in cases {
            let mut base = base.new_app();
            let (cx, table) = mac_window(&mut base, mode, &[]);
            click(cx, (2, 1), Modifiers::none());
            key(cx, keys);
            assert_eq!(
                rows_of(cx, &table),
                (Some(current), selected.to_vec()),
                "{mode:?}: {keys} ({row})"
            );
        }
    }
}

/// No row reads Left and Right: they are component's, which selects a column
/// where the application lets it, and nothing where the mirror keeps the
/// selection. The focus alone makes no row current, as in a list, and Down
/// then selects the first, not the second.
#[gpui::test]
fn macoss_table_leaves_left_and_right(base: &mut TestAppContext) {
    for mode in [None, ONE] {
        let mut base = base.new_app();
        let (cx, table) = mac_window(&mut base, mode, &[]);
        cx.update(|window, cx| {
            gpui::Focusable::focus_handle(table.state.read(cx), cx).focus(window, cx);
        });
        assert_eq!(rows_of(cx, &table), (None, vec![]), "{mode:?}: the focus");
        key(cx, "down");
        assert_eq!(rows_of(cx, &table), (Some(0), vec![0]), "{mode:?}: Down");
        key(cx, "right");
        let own = own_selection(cx, &table.state);
        let column = matches!(own, TableSelection::Column(_));
        assert_eq!(column, mode.is_none(), "{mode:?}: Right, {own:?}");
    }
}

/// F2I-3.2: End scrolls the table to its last row, out of view before it.
#[gpui::test]
fn macoss_end_scrolls_a_table_alone(base: &mut TestAppContext) {
    let (cx, table) = rows_window_high(base, ONE, &[], 200., |r| {
        r.list.interaction = Some(ListInteraction::NsTableView);
    });
    click(cx, (2, 1), Modifiers::none());
    assert!(cx.debug_bounds(ROW_NAMES[11]).is_none(), "precondition");
    key(cx, "end");
    redraw(cx);
    assert!(cx.debug_bounds(ROW_NAMES[11]).is_some(), "the last row");
    assert_eq!(rows_of(cx, &table), (Some(2), vec![2]), "the selection");
}

/// F2I-3.4: Shift+click selects the range from the row clicked before,
/// Command+click adds its row.
#[gpui::test]
fn macoss_clicks_select_several_in_a_table(base: &mut TestAppContext) {
    let (cx, table) = mac_window(base, SEVERAL, &[]);
    click(cx, (1, 0), Modifiers::none());
    click(cx, (4, 0), Modifiers::shift());
    assert_eq!(rows_of(cx, &table).1, [1, 2, 3, 4], "Shift+click");
    click(cx, (1, 0), Modifiers::none());
    let add = cx.update(|_, cx| Modifiers::secondary_key(cx));
    click(cx, (3, 0), add);
    assert_eq!(rows_of(cx, &table).1, [1, 3], "Command+click");
}

/// A disabled row: Down and the letters go past it, a press on it gives the
/// focus alone.
#[gpui::test]
fn macoss_table_passes_a_disabled_row(base: &mut TestAppContext) {
    for mode in [None, ONE, SEVERAL] {
        let mut base = base.new_app();
        let (cx, table) = mac_window(&mut base, mode, &[1, 3]);
        click(cx, (2, 0), Modifiers::none());
        key(cx, "down");
        assert_eq!(rows_of(cx, &table), (Some(4), vec![4]), "{mode:?}: Down");
        key(cx, "b");
        assert_eq!(rows_of(cx, &table), (Some(2), vec![2]), "{mode:?}: b");
        focus_other(cx, &table);
        click(cx, (3, 0), Modifiers::none());
        assert!(!other_focused(cx, &table), "{mode:?}: the focus");
        assert_eq!(rows_of(cx, &table), (Some(2), vec![2]), "{mode:?}: press");
    }
}

/// MAC-48.1: a row pressed while half of it is in view is scrolled whole
/// after the theme's wait, its double-click interval and its 100 ms more,
/// and not where a key came in between. At once, as component's press does
/// it, the first look would already find it whole.
#[gpui::test]
fn macoss_half_row_of_a_table_is_shown_after_the_wait(base: &mut TestAppContext) {
    for mode in [None, ONE, SEVERAL] {
        for typed in [None, Some("escape"), Some("left"), Some("right")] {
            let mut base = base.new_app();
            let (cx, table) = rows_window_high(&mut base, mode, &[], 200., |r| {
                r.list.interaction = Some(ListInteraction::NsTableView);
                r.timings.double_click_ms = Some(400);
                r.timings.row_reveal_extra_ms = Some(100);
            });
            let down = |cx: &mut VisualTestContext| {
                cx.update(|_, cx| {
                    let scroll = table.state.read(cx).vertical_scroll_handle.0.borrow();
                    -f32::from(scroll.base_handle.offset().y)
                })
            };
            let pass = |cx: &mut VisualTestContext, ms: u64| {
                cx.executor()
                    .advance_clock(std::time::Duration::from_millis(ms));
                cx.run_until_parked();
                redraw(cx);
            };
            let (first, second) = (bounds(cx, ROW_NAMES[0]), bounds(cx, ROW_NAMES[1]));
            let half = f32::from(second.top() - first.top()) / 2.;
            cx.update(|window, cx| {
                let scroll = table.state.read(cx).vertical_scroll_handle.0.borrow();
                scroll
                    .base_handle
                    .set_offset(gpui::point(px(0.), px(-half)));
                window.refresh();
            });
            redraw(cx);
            assert!((down(cx) - half).abs() < 0.5, "precondition");
            let second = bounds(cx, ROW_NAMES[1]);
            let at = gpui::point(
                centre(bounds(cx, CELL_NAMES[1][0])).x,
                second.top() - px(half / 2.),
            );
            cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            let what = format!("{mode:?}, {typed:?}");
            assert_eq!(rows_of(cx, &table), (Some(0), vec![0]), "{what}");
            if let Some(typed) = typed {
                key(cx, typed);
            }
            pass(cx, 499);
            assert!((down(cx) - half).abs() < 0.5, "{what}: before the wait");
            pass(cx, 1);
            let whole = down(cx) < 0.5;
            assert_eq!(whole, typed.is_none(), "{what}: after it");
        }
    }
}
