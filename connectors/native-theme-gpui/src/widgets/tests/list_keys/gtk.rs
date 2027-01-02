//! What GNOME's lists and trees do alone (gnome-rows.md GN-89.1 to
//! GN-89.12): the presses and Tab of a list of one selectable row
//! (`GtkListBox`), a list of several (`GtkListView`), and a tree's folders.

use super::super::button::{key_down, key_up};
use super::*;

/// A list under GNOME's rules, with `off` disabled.
fn gnome<'a>(
    cx: &'a mut TestAppContext,
    mode: SelectionMode,
    off: &'static [usize],
) -> (&'a mut VisualTestContext, Drawn) {
    cx.update(|cx| bind_tabs(cx, &ToList, OTHER_KEYS));
    list_window_in(cx, mode, Some(With::Disabled(off)), |r| {
        r.list.interaction = Some(GTK);
    })
}

fn other_focused(cx: &mut VisualTestContext, list: &Drawn) -> bool {
    cx.update(|window, _| list.other.is_focused(window))
}

fn focus_other(cx: &mut VisualTestContext, list: &Drawn) {
    cx.update(|window, cx| list.other.focus(window, cx));
    redraw(cx);
}

/// The pointer moved to `row` with the left button held.
fn drag(cx: &mut VisualTestContext, row: usize) {
    let at = centre(bounds(cx, NAMES[row]));
    cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
}

fn let_go(cx: &mut VisualTestContext, row: usize) {
    let at = centre(bounds(cx, NAMES[row]));
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    redraw(cx);
}

/// GN-89.4, GN-89.5: Space and Enter activate the focused row of a list of
/// one, Control with Space where it is then selected, and neither with
/// Control or Shift beside Enter. Without the activation Space would only
/// select; without the keys taken from the List, Control with Enter would
/// confirm.
#[gpui::test]
fn gnomes_keys_activate(base: &mut TestAppContext) {
    for (keys, confirmed) in [
        ("secondary-down space", vec![Some(2)]),
        ("space", vec![Some(1)]),
        ("secondary-space", vec![]),
        ("secondary-space secondary-space", vec![Some(1)]),
        ("secondary-down enter", vec![Some(2)]),
        ("secondary-down secondary-enter", vec![]),
        ("secondary-down shift-enter", vec![]),
    ] {
        let mut base = base.new_app();
        let (cx, list) = gnome(&mut base, SelectionMode::Single, &[]);
        click(cx, 1, Modifiers::none(), true);
        list.confirmed.borrow_mut().clear();
        press(cx, keys);
        assert_eq!(*list.confirmed.borrow(), confirmed, "{keys}");
    }
}

/// An application that calls `gpui_component::init` once, as its docs say,
/// has the lists' keys in every window it opens: the List's own binding
/// confirms at Control with Enter, and at a repeat of Enter.
#[gpui::test]
fn one_init_serves_every_window(base: &mut TestAppContext) {
    base.update(|cx| {
        gpui_component::init(cx);
        cx.set_global(Started);
    });
    for window in ["first", "second", "third"] {
        let mut base = base.clone();
        let (cx, list) = gnome(&mut base, SelectionMode::Single, &[]);
        click(cx, 1, Modifiers::none(), true);
        list.confirmed.borrow_mut().clear();
        press(cx, "secondary-enter");
        key_down(cx, "enter", true);
        cx.run_until_parked();
        assert!(list.confirmed.borrow().is_empty(), "the {window} window");
        press(cx, "enter");
        assert_eq!(*list.confirmed.borrow(), [Some(1)], "the {window} window");
    }
}

/// Enter held confirms the row once, in a list of one and of several, and
/// nothing where its repeats come to the list from a menu that an earlier
/// press closed; a tree's folder it opens stays open. By the List's own
/// binding each repeat would confirm, and the Tree's turn the folder over.
#[gpui::test]
fn gnomes_held_enter_confirms_once(base: &mut TestAppContext) {
    for mode in [SelectionMode::Single, SelectionMode::Extended] {
        let mut base = base.new_app();
        let (cx, list) = gnome(&mut base, mode, &[]);
        click(cx, 2, Modifiers::none(), true);
        list.confirmed.borrow_mut().clear();
        key_down(cx, "enter", true);
        cx.run_until_parked();
        assert!(
            list.confirmed.borrow().is_empty(),
            "{mode:?}: repeats alone"
        );
        for is_held in [false, true, true] {
            key_down(cx, "enter", is_held);
            cx.run_until_parked();
        }
        assert_eq!(*list.confirmed.borrow(), [Some(2)], "{mode:?}");
        key_up(cx, "enter");
        press(cx, "enter");
        assert_eq!(list.confirmed.borrow().len(), 2, "{mode:?}: again");
    }
    let (cx, outline) = outline_window(base, GTK);
    for is_held in [false, true] {
        key_down(cx, "enter", is_held);
        cx.run_until_parked();
        assert_eq!(tree_state(cx, &outline).0, 4, "a repeat: {is_held}");
    }
}

/// GN-89.7: Tab off the last row and Shift+Tab off the first leave a list,
/// Control with Tab from any; a Tab that moved did not. Left to the window,
/// every Tab would leave.
#[gpui::test]
fn gnomes_tab_leaves_at_an_end(base: &mut TestAppContext) {
    for mode in [SelectionMode::Single, SelectionMode::Extended] {
        for (to, key, leaves) in [
            ("end", "tab", true),
            ("home", "shift-tab", true),
            ("home", "tab", false),
            ("home", "secondary-tab", true),
            ("end", "secondary-shift-tab", true),
        ] {
            let mut base = base.new_app();
            let (cx, list) = gnome(&mut base, mode, &[]);
            click(cx, 1, Modifiers::none(), true);
            press(cx, to);
            let chosen = rows_of(cx, &list).1;
            press(cx, key);
            assert_eq!(other_focused(cx, &list), leaves, "{mode:?}: {to}, {key}");
            if leaves {
                assert_eq!(rows_of(cx, &list).1, chosen, "{mode:?}: {to}, {key}");
            }
        }
    }
}

/// GN-89.7: Tab into a list of one goes to the selected row, else selects the
/// first, Shift+Tab the last; into one of several to the first, whatever is
/// selected, and Shift+Tab to the last where the focus was in it before, and
/// nothing is selected by either. Control with Tab, which leaves another
/// list, comes as Tab does; taken for no Tab it would change neither. Given by
/// code the focus changes neither.
#[gpui::test]
fn gnomes_tab_into_a_list(base: &mut TestAppContext) {
    use SelectionMode::{Extended, Single};
    type Case = (SelectionMode, bool, &'static str, usize, &'static [usize]);
    let cases: [Case; 12] = [
        (Single, false, "secondary-tab", 0, &[0]),
        (Single, false, "secondary-shift-tab", 11, &[11]),
        (Extended, true, "secondary-tab", 0, &[2]),
        (Extended, true, "secondary-shift-tab", 11, &[2]),
        (Single, false, "tab", 0, &[0]),
        (Single, false, "shift-tab", 11, &[11]),
        (Single, true, "tab", 2, &[2]),
        (Single, true, "shift-tab", 2, &[2]),
        (Extended, false, "tab", 0, &[]),
        (Extended, false, "shift-tab", 0, &[]),
        (Extended, true, "tab", 0, &[2]),
        (Extended, true, "shift-tab", 11, &[2]),
    ];
    for (mode, clicked, key, current, selected) in cases {
        let mut base = base.new_app();
        let (cx, list) = gnome(&mut base, mode, &[]);
        if clicked {
            click(cx, 2, Modifiers::none(), true);
            press(cx, "secondary-down");
        }
        focus_other(cx, &list);
        press(cx, key);
        redraw(cx);
        assert!(!other_focused(cx, &list), "precondition: the list's");
        assert_eq!(
            rows_of(cx, &list),
            (Some(current), selected.to_vec()),
            "{mode:?}, {key}, clicked before: {clicked}"
        );
    }
    let (cx, list) = gnome(base, Single, &[]);
    cx.update(|window, cx| list.state.update(cx, |list, cx| list.focus(window, cx)));
    redraw(cx);
    assert_eq!(rows_of(cx, &list), (None, Vec::new()), "by code");
}

/// GN-89.8: a list of one takes the focus at the release, one of several at
/// the press, whose row is then current; either selects at the release alone.
#[gpui::test]
fn gnomes_focus_at_a_press(base: &mut TestAppContext) {
    for (mode, held) in [
        (SelectionMode::Single, true),
        (SelectionMode::Extended, false),
    ] {
        let mut base = base.new_app();
        let (cx, list) = gnome(&mut base, mode, &[]);
        click(cx, 1, Modifiers::none(), true);
        focus_other(cx, &list);
        click(cx, 3, Modifiers::none(), false);
        assert_eq!(other_focused(cx, &list), held, "{mode:?}: held");
        let current = if held { 1 } else { 3 };
        assert_eq!(rows_of(cx, &list), (Some(current), vec![1]), "{mode:?}");
        let_go(cx, 3);
        assert!(!other_focused(cx, &list), "{mode:?}: released");
        assert_eq!(rows_of(cx, &list), (Some(3), vec![3]), "{mode:?}");
    }
}

/// GN-89.9: a press dragged off its row and back selects and activates
/// nothing in a list of one; in one of several the row pressed is selected
/// wherever the button is let go. Without hearing the pointer leave, the
/// release over the row would select it.
#[gpui::test]
fn gnomes_dragged_press(base: &mut TestAppContext) {
    for (mode, back, selected) in [
        (SelectionMode::Single, true, 1),
        (SelectionMode::Single, false, 1),
        (SelectionMode::Extended, true, 3),
        (SelectionMode::Extended, false, 3),
    ] {
        let mut base = base.new_app();
        let (cx, list) = gnome(&mut base, mode, &[]);
        click(cx, 1, Modifiers::none(), true);
        list.confirmed.borrow_mut().clear();
        click(cx, 3, Modifiers::none(), false);
        drag(cx, 5);
        if back {
            drag(cx, 3);
        }
        let_go(cx, if back { 3 } else { 5 });
        assert_eq!(rows_of(cx, &list).1, [selected], "{mode:?}, back: {back}");
        assert!(list.confirmed.borrow().is_empty(), "{mode:?}, back: {back}");
    }
    // A press that stayed on its row is a click.
    let (cx, list) = gnome(base, SelectionMode::Single, &[]);
    click(cx, 3, Modifiers::none(), false);
    drag(cx, 3);
    let_go(cx, 3);
    assert_eq!(rows_of(cx, &list).1, [3]);
    assert_eq!(*list.confirmed.borrow(), [Some(3)]);
}

/// A press whose release never came is over at the next press in the window
/// and as the window is deactivated: the release of another press, begun
/// beside the view, selects nothing. Kept, it would select the row pressed
/// before, wherever the button is let go.
#[gpui::test]
fn gnomes_lost_release_selects_nothing(base: &mut TestAppContext) {
    let up = |cx: &mut VisualTestContext, at: gpui::Point<Pixels>| {
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
    };
    let away = |cx: &mut VisualTestContext| {
        cx.deactivate_window();
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        redraw(cx);
    };
    for pressed in [true, false] {
        let mut base = base.new_app();
        let (cx, list) = gnome(&mut base, SelectionMode::Extended, &[]);
        let beside = centre(bounds(cx, OTHER));
        click(cx, 1, Modifiers::none(), true);
        click(cx, 3, Modifiers::none(), false);
        if pressed {
            cx.simulate_mouse_down(beside, MouseButton::Left, Modifiers::none());
        } else {
            away(cx);
        }
        up(cx, beside);
        assert_eq!(rows_of(cx, &list).1, [1], "a list, a press: {pressed}");
    }
    let (cx, outline) = outline_window(base, GTK);
    let other = centre(bounds(cx, "outline-row-1"));
    // No press makes a double click with the one before.
    let down = |cx: &mut VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(10));
        cx.simulate_mouse_move(other, None, Modifiers::none());
        cx.simulate_mouse_down(other, MouseButton::Left, Modifiers::none());
    };
    for pressed in [true, false] {
        down(cx);
        let beside = point(px(900.), px(700.));
        if pressed {
            cx.simulate_mouse_down(beside, MouseButton::Left, Modifiers::none());
        } else {
            away(cx);
        }
        up(cx, beside);
        assert_eq!(tree_state(cx, &outline).2, [0], "a tree, {pressed}");
    }
    down(cx);
    up(cx, other);
    assert_eq!(tree_state(cx, &outline).2, [1], "a whole press");
}

/// GN-89.9: the other buttons select nothing and move no focus. Under the
/// List's own rules a press of any button would take it.
#[gpui::test]
fn gnomes_other_buttons(base: &mut TestAppContext) {
    for mode in [SelectionMode::Single, SelectionMode::Extended] {
        for button in [MouseButton::Right, MouseButton::Middle] {
            let mut base = base.new_app();
            let (cx, list) = gnome(&mut base, mode, &[]);
            click(cx, 1, Modifiers::none(), true);
            focus_other(cx, &list);
            let at = centre(bounds(cx, NAMES[3]));
            cx.simulate_mouse_move(at, None, Modifiers::none());
            cx.simulate_mouse_down(at, button, Modifiers::none());
            cx.simulate_mouse_up(at, button, Modifiers::none());
            let what = format!("{mode:?}, {button:?}");
            assert_eq!(rows_of(cx, &list), (Some(1), vec![1]), "{what}");
            assert!(other_focused(cx, &list), "{what}");
        }
    }
}

/// GN-89.10 as the connector has it: a disabled row is passed over at once
/// by the keys and Tab, its click does nothing, the focus staying, and
/// neither a range nor Ctrl+A takes it.
#[gpui::test]
fn gnomes_disabled_rows(base: &mut TestAppContext) {
    for mode in [SelectionMode::Single, SelectionMode::Extended] {
        let mut base = base.new_app();
        let (cx, list) = gnome(&mut base, mode, &[0, 3, 11]);
        click(cx, 2, Modifiers::none(), true);
        press(cx, "down");
        assert_eq!(rows_of(cx, &list), (Some(4), vec![4]), "{mode:?}: Down");
        press(cx, "shift-tab");
        assert_eq!(rows_of(cx, &list).0, Some(2), "{mode:?}: Shift+Tab");
        press(cx, "home");
        assert_eq!(rows_of(cx, &list), (Some(1), vec![1]), "{mode:?}: Home");
        press(cx, "up");
        assert_eq!(rows_of(cx, &list), (Some(1), vec![1]), "{mode:?}: Up");
        focus_other(cx, &list);
        click(cx, 3, Modifiers::none(), true);
        assert_eq!(rows_of(cx, &list), (Some(1), vec![1]), "{mode:?}: a click");
        assert!(other_focused(cx, &list), "{mode:?}: its focus");
    }
    let (cx, list) = gnome(base, SelectionMode::Extended, &[0, 3, 11]);
    click(cx, 2, Modifiers::none(), true);
    press(cx, "shift-down");
    assert_eq!(rows_of(cx, &list).1, [2, 4], "the range");
    press(cx, "secondary-a");
    assert_eq!(rows_of(cx, &list).1.len(), TEXTS.len() - 3, "Ctrl+A");
}

/// The keys of a list of several rows, from a click on row 2: the keys, the
/// current row, the selected ones and the fact row. Under Qt's rules Shift
/// after a Control move would range from the focused row, Space would never
/// turn a row over and Tab would leave.
const SEVERAL: &[(&str, usize, &[usize], &str)] = &[
    ("down", 3, &[3], "GN-89.1"),
    ("shift-down shift-down", 4, &[2, 3, 4], "GN-89.3"),
    ("shift-down shift-down shift-up", 3, &[2, 3], "GN-89.3"),
    ("shift-down down", 4, &[4], "GN-89.3"),
    ("secondary-down secondary-down", 4, &[2], "GN-89.2"),
    ("secondary-end", 11, &[2], "GN-89.2"),
    (
        "secondary-down shift-down",
        4,
        &[2, 3, 4],
        "the anchor stays",
    ),
    ("secondary-shift-down", 3, &[2, 3], "GN-89.3"),
    ("secondary-down space", 3, &[2, 3], "GN-89.4"),
    ("secondary-down secondary-space", 3, &[2, 3], "GN-89.4"),
    ("space", 2, &[], "GN-89.4"),
    ("secondary-space", 2, &[], "GN-89.4"),
    ("secondary-down shift-space", 3, &[2, 3], "GN-89.4"),
    (
        "secondary-down secondary-shift-space",
        3,
        &[2, 3],
        "GN-89.4",
    ),
    ("shift-space shift-space", 2, &[2], "GN-89.4: never undone"),
    ("secondary-down enter", 3, &[2], "GN-89.5"),
    ("secondary-down secondary-enter", 3, &[2], "GN-89.5"),
    (
        "secondary-a",
        2,
        &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        "GN-89.6",
    ),
    (
        "secondary-a secondary-a",
        2,
        &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        "GN-89.6",
    ),
    ("secondary-a secondary-shift-a", 2, &[], "GN-89.6"),
    ("tab", 3, &[2], "GN-89.7"),
    ("shift-tab", 1, &[2], "GN-89.7"),
    ("left", 2, &[2], "GN-89.6"),
    ("b", 2, &[2], "GN-89.6"),
];

#[gpui::test]
fn gnomes_several_rows(base: &mut TestAppContext) {
    // GTK has one mode that selects several, which both are.
    for mode in [SelectionMode::Extended, SelectionMode::Multi] {
        for &(keys, current, selected, row) in SEVERAL {
            let mut base = base.new_app();
            let (cx, list) = gnome(&mut base, mode, &[]);
            click(cx, 2, Modifiers::none(), true);
            press(cx, keys);
            assert_eq!(
                rows_of(cx, &list),
                (Some(current), selected.to_vec()),
                "{mode:?}: {keys} ({row})"
            );
        }
    }
}

/// GN-89.5: Enter in a list of several rows activates the focused row.
#[gpui::test]
fn gnomes_enter_of_several_rows(base: &mut TestAppContext) {
    let (cx, list) = gnome(base, SelectionMode::Extended, &[]);
    click(cx, 2, Modifiers::none(), true);
    press(cx, "secondary-down");
    press(cx, "enter");
    assert_eq!(*list.confirmed.borrow(), [Some(3)]);
    assert_eq!(rows_of(cx, &list).1, [2], "the selection stays");
}

/// GN-89.8: a click selects the row alone, Control turns it over, Shift
/// selects the range from the anchor in place of the rest, both add it. Under
/// Qt's rules Shift would keep the row turned over before.
#[gpui::test]
fn gnomes_clicks_of_several_rows(base: &mut TestAppContext) {
    let (cx, list) = gnome(base, SelectionMode::Extended, &[]);
    let control = cx.update(|_, cx| Modifiers::secondary_key(cx));
    let both = Modifiers {
        shift: true,
        ..control
    };
    click(cx, 1, Modifiers::none(), true);
    click(cx, 3, control, true);
    assert_eq!(rows_of(cx, &list).1, [1, 3], "Control");
    click(cx, 5, Modifiers::shift(), true);
    assert_eq!(rows_of(cx, &list).1, [3, 4, 5], "Shift");
    click(cx, 7, control, true);
    click(cx, 6, both, true);
    assert_eq!(rows_of(cx, &list).1, [3, 4, 5, 6, 7], "both");
    click(cx, 4, control, true);
    assert_eq!(rows_of(cx, &list).1, [3, 5, 6, 7], "taken out");
    click(cx, 6, Modifiers::none(), true);
    assert_eq!(rows_of(cx, &list).1, [6], "a click alone");
}

/// GN-89.8: in a list of one a click with Control, Shift or both selects the
/// row as one without does, and leaves the selected row selected. With the
/// modifiers passed on, Control would take the selected row out at the
/// release, as in KDE's list.
#[gpui::test]
fn gnomes_modified_click_in_a_list_of_one(base: &mut TestAppContext) {
    let control = base.update(|cx| Modifiers::secondary_key(cx));
    let both = Modifiers {
        shift: true,
        ..control
    };
    for modifiers in [control, Modifiers::shift(), both] {
        for at_press in [false, true] {
            for row in [3, 5] {
                let mut base = base.new_app();
                let (cx, list) = list_window(&mut base, SelectionMode::Single, |r| {
                    r.list.interaction = Some(GTK);
                    r.list.selects_at_press = Some(at_press);
                });
                click(cx, 2, Modifiers::none(), true);
                press(cx, "down");
                assert_eq!(rows_of(cx, &list).1, [3], "precondition: a key chose it");
                click(cx, row, modifiers, true);
                assert_eq!(
                    rows_of(cx, &list),
                    (Some(row), vec![row]),
                    "{modifiers:?} on {row}, at the press: {at_press}"
                );
            }
        }
    }
}

/// A press held past the double-click time still selects at its release, not
/// as GTK's `GtkListBox` (GN-89.9).
#[gpui::test]
fn gnomes_long_press(base: &mut TestAppContext) {
    let (cx, list) = gnome(base, SelectionMode::Single, &[]);
    click(cx, 3, Modifiers::none(), false);
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    let_go(cx, 3);
    assert_eq!(rows_of(cx, &list), (Some(3), vec![3]));
}

/// The rows the tree shows, its current one and its selected ones.
fn tree_state(
    cx: &mut VisualTestContext,
    (state, selection): &Outline,
) -> (usize, Option<usize>, Vec<usize>) {
    redraw(cx);
    cx.update(|_, cx| {
        let count = (0..).map_while(|ix| state.read(cx).entry(ix)).count();
        let rows = selection.read(cx).rows();
        (count, rows.current(), rows.rows())
    })
}

/// GN-89.11: the signs, Shift with Left and Right and Control with Space open
/// and close a folder (4 rows open, 2 closed), plain Left and Right never; a
/// key for the state it is in leaves it, where gpui-base's own would go to
/// another entry. Right to left Shift with Left opens.
#[gpui::test]
fn gnomes_tree_opens_and_closes(base: &mut TestAppContext) {
    use gpui_base::LayoutDirection::{Ltr, Rtl};
    for (direction, keys, rows) in [
        (Ltr, "right", 2),
        (Ltr, "+", 4),
        (Ltr, "+ left", 4),
        (Ltr, "+ -", 2),
        (Ltr, "add subtract", 2),
        (Ltr, "* *", 4),
        (Ltr, "multiply", 4),
        (Ltr, "-", 2),
        (Ltr, "shift-right", 4),
        (Ltr, "shift-right shift-right", 4),
        (Ltr, "shift-right shift-left", 2),
        (Ltr, "shift-left", 2),
        (Ltr, "secondary-space", 4),
        (Ltr, "secondary-space secondary-space", 2),
        (Rtl, "left", 2),
        (Rtl, "+", 4),
        (Rtl, "shift-right", 2),
        (Rtl, "shift-left", 4),
        (Rtl, "shift-left shift-right", 2),
        (Rtl, "secondary-space", 4),
    ] {
        let mut base = base.new_app();
        base.update(|cx| direction.set_global(cx));
        let (cx, outline) = outline_window(&mut base, GTK);
        press(cx, keys);
        assert_eq!(
            tree_state(cx, &outline),
            (rows, Some(0), vec![0]),
            "{direction:?}: {keys}"
        );
    }
}

/// GN-89.12: a click on a folder's arrow opens and closes it at the release,
/// the focus at its row from the press and the selection where it was; a
/// press on it let go beside it, one on the row's text and one of another
/// button open nothing, and the text's selects its row. Where no row has an
/// arrow the whole row opens it, and so it does under KDE's and macOS's
/// rules where the theme does not say when the arrow turns its folder.
#[gpui::test]
fn gnomes_arrow_alone_turns_its_folder(base: &mut TestAppContext) {
    const ARROW: &str = "outline-arrow-0";
    const TEXT: &str = "outline-row-0";
    let up = |cx: &mut VisualTestContext, at: gpui::Point<Pixels>| {
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
    };
    let down = |cx: &mut VisualTestContext, at: gpui::Point<Pixels>, button: MouseButton| {
        // No press makes a double click with the one before.
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(10));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_mouse_down(at, button, Modifiers::none());
    };
    let mut app = base.new_app();
    let of = (SelectionMode::Single, Arrows::Own);
    let (cx, outline) = outline_window_drawn(&mut app, of, |r| {
        r.list.interaction = Some(GTK);
        r.tree.toggles_at_press = Some(false);
    });
    let other = centre(bounds(cx, "outline-row-1"));
    down(cx, other, MouseButton::Left);
    up(cx, other);
    assert_eq!(tree_state(cx, &outline), (2, Some(1), vec![1]));
    let (arrow, text) = (centre(bounds(cx, ARROW)), centre(bounds(cx, TEXT)));
    down(cx, arrow, MouseButton::Left);
    assert_eq!(tree_state(cx, &outline), (2, Some(0), vec![1]), "held");
    up(cx, arrow);
    assert_eq!(tree_state(cx, &outline), (4, Some(0), vec![3]), "opened");
    down(cx, arrow, MouseButton::Left);
    up(cx, text);
    assert_eq!(tree_state(cx, &outline).0, 4, "let go beside it");
    down(cx, arrow, MouseButton::Right);
    cx.simulate_mouse_up(arrow, MouseButton::Right, Modifiers::none());
    assert_eq!(
        tree_state(cx, &outline),
        (4, Some(0), vec![3]),
        "the other button"
    );
    down(cx, arrow, MouseButton::Left);
    up(cx, arrow);
    assert_eq!(tree_state(cx, &outline), (2, Some(0), vec![1]), "closed");
    down(cx, text, MouseButton::Left);
    up(cx, text);
    assert_eq!(tree_state(cx, &outline), (2, Some(0), vec![0]), "its text");
    for (toolkit, arrows, states) in [
        (ListInteraction::QtItemView, Arrows::None, Some(true)),
        (ListInteraction::QtItemView, Arrows::Own, None),
        (APPKIT, Arrows::Theme, None),
        (GTK, Arrows::None, Some(false)),
    ] {
        let mut app = base.new_app();
        let (cx, outline) = outline_window_drawn(&mut app, (SelectionMode::Single, arrows), |r| {
            r.list.interaction = Some(toolkit);
            r.tree.toggles_at_press = states;
        });
        let text = centre(bounds(cx, TEXT));
        down(cx, text, MouseButton::Left);
        up(cx, text);
        assert_eq!(
            tree_state(cx, &outline).0,
            4,
            "{toolkit:?}, {arrows:?}, {states:?}"
        );
    }
}

/// GN-89.11, GN-89.4, GN-89.7 in a tree of one selectable row: Control with
/// Down moves the focus alone, Space selects the focused row and never
/// unselects it, Tab moves the focus alone and Down selects.
#[gpui::test]
fn gnomes_trees_rows(base: &mut TestAppContext) {
    for (keys, current, selected) in [
        ("down", 1, 1),
        ("secondary-down", 1, 0),
        ("secondary-down space", 1, 1),
        ("secondary-down secondary-space", 1, 1),
        ("secondary-down shift-space", 1, 1),
        ("secondary-down secondary-shift-space", 1, 1),
        ("shift-space", 0, 0),
        ("space", 0, 0),
        ("secondary-shift-a", 0, 0),
        ("tab", 1, 0),
    ] {
        let mut base = base.new_app();
        let (cx, outline) = outline_window(&mut base, GTK);
        press(cx, keys);
        assert_eq!(
            tree_state(cx, &outline),
            (2, Some(current), vec![selected]),
            "{keys}"
        );
    }
}

/// GN-89.4 in a tree of several rows: Space with Shift, with Control too,
/// selects the focused row beside the others and never takes it out; Control
/// with Space, on no folder there, turns it over. Without its arm Shift with
/// Space would leave the folder selected alone.
#[gpui::test]
fn gnomes_tree_of_several_adds_a_row(base: &mut TestAppContext) {
    for (keys, selected) in [
        ("secondary-down shift-space", vec![0, 1]),
        ("secondary-down secondary-shift-space", vec![0, 1]),
        ("secondary-down shift-space shift-space", vec![0, 1]),
        ("secondary-down shift-space secondary-space", vec![0]),
    ] {
        let mut base = base.new_app();
        let (cx, outline) = outline_window_of(&mut base, SelectionMode::Extended, |r| {
            r.list.interaction = Some(GTK);
        });
        press(cx, keys);
        assert_eq!(tree_state(cx, &outline), (2, Some(1), selected), "{keys}");
    }
}

/// GN-89.4: a list of one leaves Space with Shift, with Control too, which
/// goes on to what holds it. Taken as a view's it would select the row.
#[gpui::test]
fn gnomes_list_of_one_leaves_shift_and_space(base: &mut TestAppContext) {
    for keys in ["shift-space", "secondary-shift-space"] {
        let mut base = base.new_app();
        let (cx, list) = gnome(&mut base, SelectionMode::Single, &[]);
        click(cx, 1, Modifiers::none(), true);
        list.confirmed.borrow_mut().clear();
        press(cx, "secondary-down");
        press(cx, keys);
        assert_eq!(rows_of(cx, &list), (Some(2), vec![1]), "{keys}");
        assert!(list.confirmed.borrow().is_empty(), "{keys}");
    }
}

/// KDE's list and tree keep their own rules: Control with Space on the
/// selected row of one, Shift after a Control move, and Right in a tree.
#[gpui::test]
fn kdes_list_and_tree_keep_their_own(base: &mut TestAppContext) {
    for (keys, current, selected) in [
        ("tab", 2, vec![2]),
        ("secondary-down shift-down", 4, vec![3, 4]),
        ("space", 2, vec![2]),
    ] {
        let mut base = base.new_app();
        let (cx, list) = list_window(&mut base, SelectionMode::Extended, |_| {});
        click(cx, 2, Modifiers::none(), false);
        assert_eq!(rows_of(cx, &list).1, [2], "at the press");
        let_go(cx, 2);
        press(cx, keys);
        assert_eq!(rows_of(cx, &list), (Some(current), selected), "{keys}");
    }
    let (cx, outline) = outline_window(base, ListInteraction::QtItemView);
    press(cx, "right");
    assert_eq!(tree_state(cx, &outline), (4, Some(0), vec![0]));
}
