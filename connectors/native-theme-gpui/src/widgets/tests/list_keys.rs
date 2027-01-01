//! The keys and presses of a `List` and a `Tree` under each toolkit's
//! `list.interaction`: one table of a [`SelectingList`]'s keys, from
//! gnome-rows.md, macos-rows.md and windows.md (its rows E), and its presses.
//! Qt's own are in `lists_select`.

use gpui::{Entity, FocusHandle, Modifiers, MouseButton};
use gpui_base::ScrollbarHandle as _;
use gpui_component::IndexPath;
use gpui_component::list::{List, ListDelegate, ListState};
use gpui_component::tree::{TreeItem, TreeState};
use native_theme::{ListInteraction, ResolvedTheme};

use super::*;

mod at_press;
mod gtk;
mod row_ring;

gpui::actions!(native_list_keys_test, [Bound, ToList]);

/// The rows' texts, by which letters choose them.
const TEXTS: [&str; 12] = [
    "alpha", "bravo", "beta", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india",
    "juliet", "kilo",
];

/// Their debug selectors.
const NAMES: [&str; 12] = [
    "list-key-0",
    "list-key-1",
    "list-key-2",
    "list-key-3",
    "list-key-4",
    "list-key-5",
    "list-key-6",
    "list-key-7",
    "list-key-8",
    "list-key-9",
    "list-key-10",
    "list-key-11",
];

/// The box the list is drawn in, and how high it is.
const VIEW: &str = "list-key-view";
const HIGH: f32 = 200.;

/// What has the focus beside the list, and its key context.
const OTHER: &str = "list-key-other";
const OTHER_KEYS: &str = "ListKeysOther";

/// A list of [`TEXTS`] that counts the rows confirmed.
struct Rows {
    rows: RowSelection,
    /// The rows disabled.
    off: &'static [usize],
    confirmed: Rc<RefCell<Vec<Option<usize>>>>,
    menus: Rc<Cell<usize>>,
}

impl ListDelegate for Rows {
    type Item = SelectRow;

    fn is_item_disabled(&self, ix: IndexPath, _: &App) -> bool {
        self.off.contains(&ix.row)
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        TEXTS.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<SelectRow> {
        let name = NAMES.get(ix.row).copied()?;
        let text = TEXTS.get(ix.row).copied()?;
        let row = ListRow::new(("list-key", ix.row))
            .child(div().debug_selector(move || name.into()).child(text));
        Some(SelectRow::new(self, ix, row, cx))
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }

    fn confirm(&mut self, _: bool, _: &mut Window, _: &mut Context<ListState<Self>>) {
        self.confirmed.borrow_mut().push(self.rows.current());
    }
}

impl SelectingListDelegate for Rows {
    fn row_selection(&self) -> &RowSelection {
        &self.rows
    }

    fn row_selection_mut(&mut self) -> &mut RowSelection {
        &mut self.rows
    }

    fn row_text(&self, row: usize, _: &App) -> Option<SharedString> {
        TEXTS.get(row).map(|text| SharedString::from(*text))
    }

    fn menu_key(
        &mut self,
        _: KeyMenuPlace,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> bool {
        self.menus.set(self.menus.get() + 1);
        true
    }
}

/// A list drawn beside an element that can hold the focus, `passed` the keys
/// that went on past it and `menus` the context menus its keys asked for.
struct Drawn {
    state: Entity<ListState<Rows>>,
    other: FocusHandle,
    confirmed: Rc<RefCell<Vec<Option<usize>>>>,
    passed: Rc<Cell<usize>>,
    menus: Rc<Cell<usize>>,
}

/// A list that selects in `mode` under kde-breeze light with `edit` made to
/// it, in a box 300 wide and [`HIGH`] high.
fn list_window(
    cx: &mut TestAppContext,
    mode: SelectionMode,
    edit: impl FnOnce(&mut ResolvedTheme),
) -> (&mut VisualTestContext, Drawn) {
    list_window_in(cx, mode, None, edit)
}

/// What has a menu at the list.
#[derive(Clone, Copy, PartialEq)]
enum With {
    /// A context menu on the list's box.
    ContextMenu,
    /// A menu bar above it.
    MenuBar,
    /// No menu, and these rows disabled.
    Disabled(&'static [usize]),
}

/// A list and the focus of what stands beside it.
type ListAndOther = (Entity<ListState<Rows>>, FocusHandle);

/// [`list_window`], the list with a menu or with disabled rows.
fn list_window_in(
    cx: &mut TestAppContext,
    mode: SelectionMode,
    with: Option<With>,
    edit: impl FnOnce(&mut ResolvedTheme),
) -> (&mut VisualTestContext, Drawn) {
    let held: Rc<RefCell<Option<ListAndOther>>> = Rc::default();
    let confirmed: Rc<RefCell<Vec<Option<usize>>>> = Rc::default();
    let (kept, told) = (held.clone(), confirmed.clone());
    let (passed, menus): (Rc<Cell<usize>>, Rc<Cell<usize>>) = Default::default();
    let (went, asked) = (passed.clone(), menus.clone());
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |window, cx| {
            let (told, asked, went) = (told.clone(), asked.clone(), went.clone());
            let state = window.use_keyed_state("list-keys", cx, |window, cx| {
                let off: &[usize] = match with {
                    Some(With::Disabled(off)) => off,
                    _ => &[],
                };
                let rows = Rows {
                    rows: RowSelection::new(mode),
                    off,
                    confirmed: told,
                    menus: asked,
                };
                ListState::new(rows, window, cx)
            });
            let other = window
                .use_keyed_state("list-keys-other", cx, |_, cx| {
                    cx.focus_handle().tab_stop(true)
                })
                .read(cx)
                .clone();
            *kept.borrow_mut() = Some((state.clone(), other.clone()));
            let bar = (with == Some(With::MenuBar)).then(|| {
                window.use_keyed_state("list-keys-bar", cx, |_, cx| {
                    MenuBar::of(Vec::new(), cx).menu("File", |b| b.item(MenuItem::new("Quit")))
                })
            });
            let tabbed = state.clone();
            div()
                .w(px(300.))
                .on_key_down(move |_, _, _| went.set(went.get() + 1))
                .on_action(|_: &Bound, _, _| {})
                .on_action(move |_: &ToList, window, cx| {
                    tabbed.update(cx, |list, cx| list.focus(window, cx));
                })
                .children(bar)
                .child(
                    div()
                        .debug_selector(|| OTHER.into())
                        .key_context(OTHER_KEYS)
                        .h(px(20.))
                        .track_focus(&other),
                )
                .child({
                    let view = div()
                        .debug_selector(|| VIEW.into())
                        .w(px(300.))
                        .h(px(HIGH))
                        .child(SelectingList::new(&state, List::new(&state)));
                    if with == Some(With::ContextMenu) {
                        view.native_context_menu(|b| b.item(MenuItem::new("Cut")))
                            .into_any_element()
                    } else {
                        view.into_any_element()
                    }
                })
                .into_any_element()
        }),
    );
    let (state, other) = held.borrow().clone().expect("the list was drawn");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    (
        cx,
        Drawn {
            state,
            other,
            confirmed,
            passed,
            menus,
        },
    )
}

/// The current row and the selected ones.
fn rows_of(cx: &mut VisualTestContext, list: &Drawn) -> (Option<usize>, Vec<usize>) {
    redraw(cx);
    cx.update(|_, cx| {
        let rows = list.state.read(cx).delegate().row_selection();
        (rows.current(), rows.rows())
    })
}

/// A press of `button` with `modifiers` on `row`, and its release there where
/// `up`.
fn click(cx: &mut VisualTestContext, row: usize, modifiers: Modifiers, up: bool) {
    let at = centre(bounds(cx, NAMES[row]));
    cx.simulate_mouse_move(at, None, modifiers);
    cx.simulate_mouse_down(at, MouseButton::Left, modifiers);
    if up {
        cx.simulate_mouse_up(at, MouseButton::Left, modifiers);
    }
    cx.run_until_parked();
    redraw(cx);
}

fn press(cx: &mut VisualTestContext, stroke: &str) {
    cx.simulate_keystrokes(stroke);
    cx.run_until_parked();
    redraw(cx);
}

/// How far the list is scrolled down.
fn scrolled(cx: &mut VisualTestContext, list: &Drawn) -> f32 {
    redraw(cx);
    cx.update(|_, cx| -f32::from(list.state.read(cx).scroll_handle().offset().y))
}

/// The whole rows the view shows.
fn page(cx: &mut VisualTestContext) -> usize {
    let (first, second) = (bounds(cx, NAMES[0]), bounds(cx, NAMES[1]));
    let high = f32::from(second.top()) - f32::from(first.top());
    assert!(high > 0., "the rows lie under each other");
    (HIGH / high).floor() as usize
}

const GTK: ListInteraction = ListInteraction::GtkListBox;
const APPKIT: ListInteraction = ListInteraction::NsTableView;
const WINUI: ListInteraction = ListInteraction::WinUiListView;
const CTRL_DOWN_SPACE: &str = "secondary-down secondary-space";
const CTRL_DOWN_ENTER: &str = "secondary-down secondary-enter";
const CTRL_SPACE_TWICE: &str = "secondary-space secondary-space";

/// A key's case: whose list, the row chosen first, the keys, then the
/// current row, the selected ones and the fact row.
type Case = (
    ListInteraction,
    usize,
    &'static str,
    usize,
    &'static [usize],
    &'static str,
);

/// Every key a row measured, in a list that selects one row. Without the arm
/// of its toolkit each list would be gpui-component's own, whose rows these
/// selections do not hold at all: the first click would select none.
const KEYS: &[Case] = &[
    (GTK, 2, "down", 3, &[3], "GN-29"),
    (GTK, 2, "up", 1, &[1], "GN-29"),
    (GTK, 2, "shift-down", 3, &[3], "GN-89.3"),
    (GTK, 2, "end", 11, &[11], "GN-29"),
    (GTK, 2, "home", 0, &[0], "GN-29"),
    (GTK, 2, "left", 2, &[2], "GN-29"),
    (GTK, 2, "right", 2, &[2], "GN-29"),
    (GTK, 2, "secondary-down", 3, &[2], "GN-89.2"),
    (GTK, 2, "secondary-up", 1, &[2], "GN-89.2"),
    (GTK, 2, "secondary-home", 0, &[2], "GN-89.2"),
    (GTK, 2, "secondary-end", 11, &[2], "GN-89.2"),
    (GTK, 2, "secondary-shift-down", 3, &[2], "GN-89.3"),
    (GTK, 2, "secondary-shift-end", 11, &[2], "GN-89.3"),
    (GTK, 2, "space", 2, &[2], "GN-89.4: never undone"),
    (GTK, 2, "secondary-down space", 3, &[3], "GN-89.4"),
    (GTK, 2, CTRL_DOWN_SPACE, 3, &[3], "GN-89.4"),
    (GTK, 2, "secondary-space", 2, &[], "GN-89.4: turned over"),
    (GTK, 2, CTRL_SPACE_TWICE, 2, &[2], "GN-89.4: and back"),
    (GTK, 2, "secondary-down enter", 3, &[3], "GN-89.5"),
    (GTK, 2, "secondary-down shift-enter", 3, &[2], "GN-89.5"),
    (GTK, 2, CTRL_DOWN_ENTER, 3, &[2], "GN-89.5"),
    (GTK, 2, "secondary-a", 2, &[2], "GN-89.6: one row"),
    (GTK, 2, "secondary-shift-a", 2, &[], "GN-89.6: unselected"),
    (GTK, 2, "b", 2, &[2], "GN-89.6"),
    (GTK, 2, "tab", 3, &[3], "GN-89.7"),
    (GTK, 2, "shift-tab", 1, &[1], "GN-89.7"),
    (GTK, 11, "down", 11, &[11], "GN-89.1"),
    (APPKIT, 2, "down", 3, &[3], "F2I-3.1"),
    (APPKIT, 2, "up", 1, &[1], "F2I-3.1"),
    (APPKIT, 2, "end", 2, &[2], "F2I-3.2"),
    (APPKIT, 2, "b", 1, &[1], "F2I-3.3"),
    (APPKIT, 0, "b e", 2, &[2], "F2I-3.3"),
    (APPKIT, 0, "b down e", 5, &[5], "a key ends the letters"),
    (APPKIT, 2, "space", 2, &[2], "Space not measured"),
    (WINUI, 2, "down", 3, &[3], "E36"),
    (WINUI, 2, "up", 1, &[1], "E36"),
    (WINUI, 2, "home", 0, &[0], "E36"),
    (WINUI, 2, "end", 11, &[11], "E36"),
    (WINUI, 11, "down", 11, &[11], "E36: no wrap"),
    (WINUI, 2, "secondary-down", 3, &[2], "E36"),
    (WINUI, 2, "secondary-up", 1, &[2], "E36"),
    (WINUI, 2, "secondary-home", 0, &[2], "E36"),
    (WINUI, 2, "secondary-end", 11, &[2], "E36"),
    (WINUI, 2, "left", 2, &[2], "E36"),
    (WINUI, 2, "right", 2, &[2], "E36"),
    (WINUI, 2, "space", 2, &[2], "E38: nothing changes"),
    (WINUI, 2, "secondary-down space", 3, &[3], "E38"),
    (WINUI, 2, "secondary-down enter", 3, &[3], "E38"),
    (WINUI, 2, "secondary-space", 2, &[], "E38: turned over"),
    (WINUI, 2, CTRL_DOWN_SPACE, 3, &[3], "E38: turned over"),
    (WINUI, 2, "b", 2, &[2], "E39"),
    (WINUI, 2, "secondary-a", 2, &[2], "E43: one row, nothing"),
    (WINUI, 2, "shift-down", 3, &[3], "E109"),
    (WINUI, 2, "shift-end", 11, &[11], "E109"),
    (WINUI, 2, "secondary-shift-down", 3, &[2], "E109"),
    (WINUI, 2, "secondary-down shift-space", 3, &[3], "E109"),
    (WINUI, 2, "secondary-down shift-enter", 3, &[3], "E109"),
];

#[gpui::test]
fn a_lists_keys_are_its_toolkits(base: &mut TestAppContext) {
    for &(toolkit, from, keys, current, selected, row) in KEYS {
        // Each its own application, as in `windowss_right_button_under_a_menu`.
        let mut base = base.new_app();
        let (cx, list) = list_window(&mut base, SelectionMode::Single, |r| {
            r.list.interaction = Some(toolkit);
        });
        if from > 2 {
            // Out of the view at first. The List's setter tells gpui of no
            // change, as gpui-component leaves that to who calls it: GPUI
            // Fast, which draws changed views alone, keeps the list as it was.
            click(cx, 0, Modifiers::none(), true);
            cx.update(|window, cx| {
                list.state.update(cx, |list, cx| {
                    list.set_selected_index(Some(IndexPath::default().row(from)), window, cx);
                    cx.notify();
                });
            });
        } else {
            click(cx, from, Modifiers::none(), true);
        }
        assert_eq!(
            rows_of(cx, &list),
            (Some(from), vec![from]),
            "{toolkit:?}: row {from} chosen first"
        );
        press(cx, keys);
        assert_eq!(
            rows_of(cx, &list),
            (Some(current), selected.to_vec()),
            "{toolkit:?}: {keys} from row {from} ({row})"
        );
    }
}

/// GN-29: Page Down and Page Up move the whole rows in view less one (8 rows
/// in a page of 200 px with rows of 22). A page of every whole row would be
/// one further.
#[gpui::test]
fn gnomes_page_is_the_whole_rows_less_one(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(ListInteraction::GtkListBox);
    });
    let page = page(cx);
    assert!((2..TEXTS.len()).contains(&page), "{page} rows in view");
    click(cx, 0, Modifiers::none(), true);
    press(cx, "pagedown");
    assert_eq!(rows_of(cx, &list).0, Some(page - 1), "Page Down");
    press(cx, "pageup");
    assert_eq!(rows_of(cx, &list).0, Some(0), "Page Up");
}

/// F2I-3.2: End scrolls macOS's list to its end, the selection where it was.
/// Taken as GNOME's it would choose the last row; left alone it would not
/// scroll.
#[gpui::test]
fn macoss_end_scrolls_alone(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(ListInteraction::NsTableView);
    });
    click(cx, 1, Modifiers::none(), true);
    assert!(scrolled(cx, &list) < 0.5);
    press(cx, "end");
    redraw(cx);
    assert!(scrolled(cx, &list) > 0.5, "the list scrolled");
    let (view, last) = (bounds(cx, VIEW), bounds(cx, NAMES[11]));
    assert!(last.bottom() <= view.bottom() + px(0.5), "to its last row");
    assert_eq!(rows_of(cx, &list), (Some(1), vec![1]), "nothing chosen");
}

/// E37: Page Down goes to the last row in view whole, wherever the current
/// one is, and from there on by a page; Page Up the same way back. GNOME's
/// page from row 2 would end two rows further.
#[gpui::test]
fn windowss_page_goes_to_the_last_whole_row(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(WINUI);
    });
    let last = page(cx) - 1;
    click(cx, 2, Modifiers::none(), true);
    press(cx, "pagedown");
    assert_eq!(rows_of(cx, &list), (Some(last), vec![last]), "Page Down");
    press(cx, "pagedown");
    let further = rows_of(cx, &list).0;
    assert!(further > Some(last), "a page on: {further:?}");
    assert!(scrolled(cx, &list) > 0.5, "the list scrolled");
    press(cx, "home");
    press(cx, "down");
    press(cx, "pageup");
    assert_eq!(rows_of(cx, &list).0, Some(0), "Page Up");
    press(cx, "down");
    press(cx, "secondary-pagedown");
    assert_eq!(rows_of(cx, &list), (Some(last), vec![1]), "with Control");
}

/// E36: at the end Down chooses nothing, scrolls the rest of the view and
/// goes on to what holds the list; a key that moved went nowhere.
#[gpui::test]
fn windowss_key_at_an_end_scrolls_and_goes_on(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(WINUI);
    });
    click(cx, 1, Modifiers::none(), true);
    press(cx, "end");
    assert_eq!(list.passed.get(), 0, "End was taken");
    cx.update(|window, cx| {
        let list = list.state.read(cx);
        list.scroll_handle().set_offset(point(px(0.), px(0.)));
        window.refresh();
    });
    assert!(scrolled(cx, &list) < 0.5, "precondition: at the top");
    press(cx, "down");
    assert_eq!(rows_of(cx, &list), (Some(11), vec![11]));
    assert!(scrolled(cx, &list) > 0.5, "the view scrolled");
    assert_eq!(list.passed.get(), 1, "the key went on");
}

/// E40, E43: in a list of several rows Control turns a row over, Shift
/// selects the range and clears the rest, and keeps it with Control held too;
/// Ctrl+A selects all, then none. Under Qt's rules the first range would keep
/// row 1.
#[gpui::test]
fn windowss_several_rows(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Extended, |r| {
        r.list.interaction = Some(WINUI);
    });
    let control = cx.update(|_, cx| Modifiers::secondary_key(cx));
    let both = Modifiers {
        shift: true,
        ..control
    };
    click(cx, 1, Modifiers::none(), true);
    press(cx, "shift-down shift-down");
    assert_eq!(rows_of(cx, &list).1, [1, 2, 3], "Shift+Down");
    click(cx, 1, Modifiers::none(), true);
    click(cx, 3, control, true);
    assert_eq!(rows_of(cx, &list).1, [1, 3], "Control and a click");
    click(cx, 4, Modifiers::shift(), true);
    assert_eq!(rows_of(cx, &list).1, [3, 4], "Shift clears the rest");
    click(cx, 1, control, true);
    click(cx, 2, both, true);
    assert_eq!(rows_of(cx, &list).1, [1, 2, 3, 4], "with Control kept");
    press(cx, "up");
    assert_eq!(rows_of(cx, &list), (Some(1), vec![1]), "a plain key");
    press(cx, "secondary-down secondary-down secondary-space");
    assert_eq!(rows_of(cx, &list).1, [1, 3], "Control and Space");
    press(cx, "secondary-shift-down");
    assert_eq!(rows_of(cx, &list).1, [1, 3, 4], "Control, Shift and Down");
    press(cx, "secondary-a");
    assert_eq!(rows_of(cx, &list).1.len(), TEXTS.len(), "Ctrl+A");
    press(cx, "secondary-a");
    assert_eq!(rows_of(cx, &list).1, [0usize; 0], "again: none");
}

/// E43, E117, E118, the mode Multiple: Shift with a moving key, a click and
/// Space selects the range from the anchor and clears nothing beside it, and
/// takes it away where the anchor's row is not selected; every move, and
/// Space, takes the anchor along.
#[gpui::test]
fn windowss_multiple_ranges(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Multi, |r| {
        r.list.interaction = Some(WINUI);
    });
    for row in [0, 5, 3] {
        click(cx, row, Modifiers::none(), true);
    }
    press(cx, "shift-down");
    assert_eq!(rows_of(cx, &list), (Some(4), vec![0, 3, 4, 5]), "kept");
    press(cx, "up up up");
    press(cx, "shift-down");
    assert_eq!(
        rows_of(cx, &list),
        (Some(2), vec![0, 3, 4, 5]),
        "from row 1, which is not selected"
    );
    press(cx, "shift-down");
    assert_eq!(rows_of(cx, &list).1, [0, 4, 5], "from row 2: 3 taken away");
    press(cx, "down down down down space");
    click(cx, 5, Modifiers::shift(), true);
    assert_eq!(rows_of(cx, &list).1, [0, 4, 5, 6, 7], "Space's row");
}

/// E118: Shift with Space or Enter in a list of several rows selects the
/// range as Shift and a click does, and with Control held too keeps what is
/// selected beside it.
#[gpui::test]
fn windowss_shifted_choice_is_the_range(base: &mut TestAppContext) {
    for (keys, rows) in [
        ("shift-space", vec![1, 2, 3]),
        ("shift-enter", vec![1, 2, 3]),
        ("secondary-shift-space", vec![1, 2, 3, 5]),
        ("secondary-shift-enter", vec![1, 2, 3, 5]),
    ] {
        let mut base = base.clone();
        let (cx, list) = list_window(&mut base, SelectionMode::Extended, |r| {
            r.list.interaction = Some(WINUI);
        });
        let control = cx.update(|_, cx| Modifiers::secondary_key(cx));
        click(cx, 5, Modifiers::none(), true);
        click(cx, 1, control, true);
        press(cx, "secondary-down secondary-down");
        press(cx, keys);
        assert_eq!(rows_of(cx, &list), (Some(3), rows), "{keys}");
    }
}

/// E43, the mode Multiple: a key moves the focus alone, a click and Space
/// turn the row over, Shift adds the range.
#[gpui::test]
fn windowss_multiple_rows(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Multi, |r| {
        r.list.interaction = Some(WINUI);
    });
    click(cx, 1, Modifiers::none(), true);
    press(cx, "down");
    assert_eq!(rows_of(cx, &list), (Some(2), vec![1]), "Down");
    press(cx, "space");
    assert_eq!(rows_of(cx, &list).1, [1, 2], "Space");
    press(cx, "shift-down");
    assert_eq!(rows_of(cx, &list).1, [1, 2, 3], "Shift+Down");
    click(cx, 1, Modifiers::none(), true);
    assert_eq!(rows_of(cx, &list).1, [2, 3], "a click turns over");
}

/// E40: the right button's row has the focus with a context menu open over
/// it, which keeps the keys, left to right and right to left, and the focus
/// comes back to that row, not to the selected one (E125).
#[gpui::test]
fn windowss_right_button_under_a_menu(base: &mut TestAppContext) {
    for direction in [
        gpui_base::LayoutDirection::Ltr,
        gpui_base::LayoutDirection::Rtl,
    ] {
        // `gpui_component::init` binds its keys again at each window, in one
        // application over those the connector takes out once.
        let mut base = base.new_app();
        base.update(|cx| direction.set_global(cx));
        let with = Some(With::ContextMenu);
        let (cx, list) = list_window_in(&mut base, SelectionMode::Single, with, |r| {
            r.list.interaction = Some(WINUI);
        });
        click(cx, 1, Modifiers::none(), true);
        cx.update(|window, cx| list.other.focus(window, cx));
        redraw(cx);
        let at = centre(bounds(cx, NAMES[4]));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        redraw(cx);
        let pressed = cx.debug_bounds("native-menu-row-0-0");
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(
            rows_of(cx, &list),
            (Some(4), vec![1]),
            "{direction:?}: the row"
        );
        assert!(
            cx.debug_bounds("native-menu-row-0-0").is_some(),
            "{direction:?}: the menu, before the release at {pressed:?}"
        );
        press(cx, "down");
        assert_eq!(
            rows_of(cx, &list),
            (Some(4), vec![1]),
            "{direction:?}: Down is the menu's"
        );
        press(cx, "escape");
        redraw(cx);
        assert_eq!(rows_of(cx, &list).0, Some(4), "{direction:?}: back");
        press(cx, "down");
        assert_eq!(
            rows_of(cx, &list),
            (Some(5), vec![5]),
            "{direction:?}: Down is the list's"
        );
    }
}

/// A press let go off its list is over: a release over the row of a press
/// begun elsewhere chooses nothing, and moves no focus.
#[gpui::test]
fn a_release_off_the_list_ends_the_press(base: &mut TestAppContext) {
    for toolkit in [GTK, WINUI] {
        let mut base = base.clone();
        let (cx, list) = list_window(&mut base, SelectionMode::Single, |r| {
            r.list.interaction = Some(toolkit);
        });
        click(cx, 1, Modifiers::none(), true);
        click(cx, 3, Modifiers::none(), false);
        let other = centre(bounds(cx, OTHER));
        cx.simulate_mouse_up(other, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_down(other, MouseButton::Left, Modifiers::none());
        cx.update(|window, cx| list.other.focus(window, cx));
        redraw(cx);
        let at = centre(bounds(cx, NAMES[3]));
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        assert_eq!(rows_of(cx, &list).1, [1], "{toolkit:?}");
        assert!(
            cx.update(|window, _| list.other.is_focused(window)),
            "{toolkit:?}: the focus"
        );
    }
}

/// E40: the focus comes at the release, the right button's at its press, to
/// its row, which it does not select. E125: given back by code it stays on
/// that row; E41: coming by Tab it goes to the selected one.
#[gpui::test]
fn windowss_focus_comes_at_the_release(base: &mut TestAppContext) {
    base.update(|cx| {
        let binding = gpui::KeyBinding::load("tab", Box::new(ToList), None, false, None, cx);
        cx.bind_keys(binding.ok());
    });
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(WINUI);
    });
    cx.update(|window, cx| list.other.focus(window, cx));
    redraw(cx);
    click(cx, 2, Modifiers::none(), false);
    assert!(cx.update(|window, _| list.other.is_focused(window)), "held");
    let at = centre(bounds(cx, NAMES[2]));
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    assert!(!cx.update(|window, _| list.other.is_focused(window)), "up");
    assert_eq!(rows_of(cx, &list), (Some(2), vec![2]));
    let at = centre(bounds(cx, NAMES[4]));
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    assert_eq!(rows_of(cx, &list), (Some(4), vec![2]), "the right button");
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    assert_eq!(rows_of(cx, &list), (Some(4), vec![2]), "and its release");
    cx.update(|window, cx| list.other.focus(window, cx));
    redraw(cx);
    cx.update(|window, cx| list.state.update(cx, |list, cx| list.focus(window, cx)));
    redraw(cx);
    assert_eq!(rows_of(cx, &list), (Some(4), vec![2]), "back by code");
    cx.update(|window, cx| list.other.focus(window, cx));
    redraw(cx);
    press(cx, "tab");
    assert_eq!(rows_of(cx, &list), (Some(2), vec![2]), "back by Tab");
}

/// E125: the focus a menu of the menu bar gives back stays on the row that
/// had it, which Control moved it to, not the selected one; the bar is
/// KDE's, whose rules are its own.
#[gpui::test]
fn windowss_focus_from_the_menu_bar_stays(base: &mut TestAppContext) {
    let with = Some(With::MenuBar);
    let (cx, list) = list_window_in(base, SelectionMode::Single, with, |r| {
        r.list.interaction = Some(WINUI);
    });
    click(cx, 1, Modifiers::none(), true);
    press(cx, "secondary-down secondary-down");
    assert_eq!(rows_of(cx, &list), (Some(3), vec![1]), "precondition");
    let held = |cx: &mut VisualTestContext| {
        redraw(cx);
        cx.update(|window, cx| {
            let focus = gpui::Focusable::focus_handle(list.state.read(cx), cx);
            focus.contains_focused(window, cx)
        })
    };
    let title = centre(bounds(cx, "native-menu-title-0"));
    cx.simulate_click(title, Modifiers::none());
    assert!(!held(cx), "the menu's");
    press(cx, "escape");
    assert!(held(cx), "the list's again");
    assert_eq!(rows_of(cx, &list), (Some(3), vec![1]), "where it was");
}

/// E44: Shift+F10 asks for the context menu at its press, the Menu key at
/// its release alone.
#[gpui::test]
fn windowss_menu_keys(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(WINUI);
    });
    click(cx, 1, Modifiers::none(), true);
    press(cx, "shift-f10");
    assert_eq!(list.menus.get(), 1, "Shift+F10");
    press(cx, "menu");
    assert_eq!(list.menus.get(), 1, "the Menu key pressed");
    activate_key(cx, "menu");
    assert_eq!(list.menus.get(), 2, "and released");
}

/// windows.md E107: with no row selected the focus goes to the row that had
/// it last, where none had to the first, and selects nothing.
#[gpui::test]
fn windowss_focus_with_nothing_selected(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(WINUI);
    });
    let come = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| list.other.focus(window, cx));
        redraw(cx);
        cx.update(|window, cx| list.state.update(cx, |list, cx| list.focus(window, cx)));
        redraw(cx);
    };
    come(cx);
    assert_eq!(rows_of(cx, &list), (Some(0), vec![]), "the first");
    press(cx, "secondary-down secondary-down");
    come(cx);
    assert_eq!(rows_of(cx, &list), (Some(2), vec![]), "the last focused");
}

/// MAC-57.22: macOS's row is chosen at the press.
#[gpui::test]
fn macoss_press_chooses(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(APPKIT);
    });
    click(cx, 1, Modifiers::none(), true);
    click(cx, 3, Modifiers::none(), false);
    assert_eq!(rows_of(cx, &list), (Some(3), vec![3]));
}

/// GN-29, E40: a click chooses its row at the release, the row chosen before
/// staying so while the button is held, and a release on another row chooses
/// none. Under Qt's rules the press would have chosen row 3.
#[gpui::test]
fn a_click_chooses_at_the_release(base: &mut TestAppContext) {
    for toolkit in [GTK, WINUI] {
        let mut base = base.clone();
        let (cx, list) = list_window(&mut base, SelectionMode::Single, |r| {
            r.list.interaction = Some(toolkit);
        });
        click(cx, 1, Modifiers::none(), true);
        click(cx, 3, Modifiers::none(), false);
        assert_eq!(rows_of(cx, &list).1, [1], "{toolkit:?}: held");
        let at = centre(bounds(cx, NAMES[3]));
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        assert_eq!(rows_of(cx, &list).1, [3], "{toolkit:?}: released");
        click(cx, 2, Modifiers::none(), false);
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        assert_eq!(
            rows_of(cx, &list).1,
            [3],
            "{toolkit:?}: pressed on 2, released on 3"
        );
    }
}

/// F2I-3.4: in macOS's list of several rows Shift+click selects the range
/// from the row clicked before, Command+click adds its row.
#[gpui::test]
fn macoss_clicks_select_several(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Extended, |r| {
        r.list.interaction = Some(ListInteraction::NsTableView);
    });
    click(cx, 1, Modifiers::none(), true);
    click(cx, 4, Modifiers::shift(), true);
    assert_eq!(rows_of(cx, &list).1, [1, 2, 3, 4], "Shift+click");
    click(cx, 1, Modifiers::none(), true);
    let add = cx.update(|_, cx| Modifiers::secondary_key(cx));
    click(cx, 3, add, true);
    assert_eq!(rows_of(cx, &list).1, [1, 3], "Command+click");
}

/// Enter in GNOME's list selects the focused row (GN-83.19) and confirms it,
/// as gpui-component's `List` does. Without the selecting, the row confirmed
/// would stand unselected.
#[gpui::test]
fn gnomes_enter_selects_and_confirms(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(ListInteraction::GtkListBox);
    });
    click(cx, 1, Modifiers::none(), true);
    press(cx, "secondary-down");
    list.confirmed.borrow_mut().clear();
    press(cx, "enter");
    assert_eq!(rows_of(cx, &list), (Some(2), vec![2]));
    assert_eq!(*list.confirmed.borrow(), [Some(2)]);
}

/// Whether the view's top cuts nothing of row 0's text.
fn first_row_whole(cx: &mut VisualTestContext) -> bool {
    redraw(cx);
    bounds(cx, NAMES[0]).top() >= bounds(cx, VIEW).top()
}

/// The list scrolled by half a row, so that row 0 is in view in part, and
/// row 0 clicked; how far it was scrolled.
fn click_half_row(cx: &mut VisualTestContext, list: &Drawn) -> f32 {
    let (first, second) = (bounds(cx, NAMES[0]), bounds(cx, NAMES[1]));
    let high = f32::from(second.top()) - f32::from(first.top());
    cx.update(|window, cx| {
        list.state
            .read(cx)
            .scroll_handle()
            .set_offset(point(px(0.), px(-high / 2.)));
        window.refresh();
    });
    let down = scrolled(cx, list);
    assert!((down - high / 2.).abs() < 1., "scrolled by half a row");
    assert!(!first_row_whole(cx), "precondition: row 0 is cut");
    let view = bounds(cx, VIEW);
    let at = point(view.center().x, view.top() + px(high / 4.));
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(rows_of(cx, list), (Some(0), vec![0]), "row 0 clicked");
    down
}

/// GN-83.22, E42: GNOME's and Windows' lists show a row clicked in part whole
/// at once.
#[gpui::test]
fn gnomes_half_row_is_shown_at_once(base: &mut TestAppContext) {
    for toolkit in [GTK, WINUI] {
        let mut base = base.clone();
        let (cx, list) = list_window(&mut base, SelectionMode::Single, |r| {
            r.list.interaction = Some(toolkit);
        });
        click_half_row(cx, &list);
        assert!(first_row_whole(cx), "{toolkit:?}");
    }
}

/// MAC-48.1: macOS's shows it after the theme's wait, and not where a key
/// came in between or the theme states no wait. At once, as GNOME's, the
/// first look would already find it whole.
#[gpui::test]
fn macoss_half_row_is_shown_after_the_wait(base: &mut TestAppContext) {
    let appkit = |extra: Option<u32>| {
        move |r: &mut ResolvedTheme| {
            r.list.interaction = Some(ListInteraction::NsTableView);
            r.timings.double_click_ms = Some(400);
            r.timings.row_reveal_extra_ms = extra;
        }
    };
    let pass = |cx: &mut VisualTestContext, ms: u64| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(ms));
        cx.run_until_parked();
    };
    {
        let mut base = base.clone();
        let (cx, list) = list_window(&mut base, SelectionMode::Single, appkit(Some(100)));
        let down = click_half_row(cx, &list);
        pass(cx, 499);
        assert!((scrolled(cx, &list) - down).abs() < 0.5, "before the wait");
        pass(cx, 1);
        assert!(first_row_whole(cx), "after it");
    }
    let mut base = base.clone();
    let (cx, list) = list_window(&mut base, SelectionMode::Single, appkit(None));
    let down = click_half_row(cx, &list);
    pass(cx, 5000);
    assert!((scrolled(cx, &list) - down).abs() < 0.5, "no wait stated");
}

/// A view scrolled while macOS's row waits stays where it was scrolled to.
#[gpui::test]
fn macoss_wait_ends_at_a_scroll(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(APPKIT);
        r.timings.double_click_ms = Some(400);
        r.timings.row_reveal_extra_ms = Some(100);
    });
    let down = click_half_row(cx, &list);
    let at = centre(bounds(cx, VIEW));
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-20.))),
        ..Default::default()
    });
    cx.run_until_parked();
    let now = scrolled(cx, &list);
    assert!(now > down + 1., "precondition: scrolled on");
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(600));
    cx.run_until_parked();
    assert!((scrolled(cx, &list) - now).abs() < 0.5, "it stays");
}

/// Every key but a letter ends macOS's word, those the list leaves to others,
/// the one that selects all and the application's own, which no key listener
/// hears, too: "b" goes to "bravo", and "e" after it to "echo", not to
/// "beta".
#[gpui::test]
fn macoss_word_ends_at_another_key(base: &mut TestAppContext) {
    for key in [
        "space",
        "enter",
        "escape",
        "pagedown",
        "left",
        "secondary-a",
        "secondary-j",
    ] {
        let mut base = base.clone();
        base.update(|cx| {
            let bound = Box::new(Bound);
            let binding = gpui::KeyBinding::load("secondary-j", bound, None, false, None, cx);
            cx.bind_keys([binding.unwrap()]);
        });
        let (cx, list) = list_window(&mut base, SelectionMode::Single, |r| {
            r.list.interaction = Some(APPKIT);
        });
        click(cx, 0, Modifiers::none(), true);
        press(cx, "b e");
        assert_eq!(rows_of(cx, &list).0, Some(2), "{key}: the word, beta");
        press(cx, key);
        press(cx, "b");
        press(cx, key);
        press(cx, "e");
        assert_eq!(rows_of(cx, &list).0, Some(5), "{key}: echo");
    }
}

/// `list.takes_focus_at_press` `Some(false)`: a press chooses its row and the
/// focus stays where it was, under each toolkit and under a theme that states
/// none; unstated, the list takes it. Without the reading every press would
/// move it.
#[gpui::test]
fn a_press_leaves_the_focus_where_the_theme_says(base: &mut TestAppContext) {
    for toolkit in [
        None,
        Some(ListInteraction::QtItemView),
        Some(ListInteraction::GtkListBox),
        Some(ListInteraction::NsTableView),
        Some(ListInteraction::WinUiListView),
    ] {
        for takes in [None, Some(true), Some(false)] {
            let mut base = base.clone();
            let (cx, list) = list_window(&mut base, SelectionMode::Single, |r| {
                r.list.interaction = toolkit;
                r.list.takes_focus_at_press = takes;
            });
            cx.update(|window, cx| list.other.focus(window, cx));
            redraw(cx);
            click(cx, 2, Modifiers::none(), true);
            let stays = cx.update(|window, _| list.other.is_focused(window));
            assert_eq!(stays, takes == Some(false), "{toolkit:?}, {takes:?}");
            let chosen = cx.update(|_, cx| list.state.read(cx).selected_index());
            assert_eq!(chosen.map(|ix| ix.row), Some(2), "{toolkit:?}, {takes:?}");
        }
    }
}

/// Under a theme that states no `list.interaction` the list is
/// gpui-component's: its own selected row moves, by its own keys, and the
/// connector keeps no selection.
#[gpui::test]
fn a_silent_themes_list_is_gpui_components(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| r.list.interaction = None);
    click(cx, 2, Modifiers::none(), true);
    let own = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| list.state.read(cx).selected_index().map(|ix| ix.row))
    };
    assert_eq!(own(cx), Some(2));
    for (key, row) in [
        ("down", 3),
        ("end", 11),
        ("home", 0),
        ("pagedown", 0),
        ("b", 0),
    ] {
        press(cx, key);
        assert_eq!(own(cx), Some(row), "{key}");
    }
    assert_eq!(rows_of(cx, &list), (None, Vec::new()), "nothing kept");
}

/// A tree and its selection.
type Outline = (Entity<TreeState>, Entity<TreeSelection>);

/// A focused tree that selects one row under `toolkit`'s rules, of a closed
/// folder, chosen, with two children and of one more row.
fn outline_window(
    base: &mut TestAppContext,
    toolkit: ListInteraction,
) -> (&mut VisualTestContext, Outline) {
    outline_window_with(base, |r| r.list.interaction = Some(toolkit))
}

/// [`outline_window`] under kde-breeze light with `edit` made to it.
fn outline_window_with(
    base: &mut TestAppContext,
    edit: impl FnOnce(&mut ResolvedTheme),
) -> (&mut VisualTestContext, Outline) {
    outline_window_of(base, SelectionMode::Single, edit)
}

/// [`outline_window_with`] of a tree that selects by `mode`.
fn outline_window_of(
    base: &mut TestAppContext,
    mode: SelectionMode,
    edit: impl FnOnce(&mut ResolvedTheme),
) -> (&mut VisualTestContext, Outline) {
    outline_window_drawn(base, (mode, Arrows::Theme), edit)
}

/// Whose arrow a tree's folder has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arrows {
    /// The theme's, as the tree draws it.
    Theme,
    /// A [`TreeArrow`] of 10 px in a row that lays it itself.
    Own,
    /// None, in a row that says it lays one.
    None,
}

/// [`outline_window_of`], its folder's row with the arrow `arrows` says.
fn outline_window_drawn(
    base: &mut TestAppContext,
    (mode, arrows): (SelectionMode, Arrows),
    edit: impl FnOnce(&mut ResolvedTheme),
) -> (&mut VisualTestContext, Outline) {
    let held: Rc<RefCell<Option<Outline>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with_resolved(
        base,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("outline", cx, |_, cx| {
                TreeState::new(cx).items(vec![
                    TreeItem::new("p", "Oak").children([
                        TreeItem::new("c1", "Child 1"),
                        TreeItem::new("c2", "Child 2"),
                    ]),
                    TreeItem::new("o", "Other"),
                ])
            });
            let selection =
                window.use_keyed_state("outline-rows", cx, |_, _| TreeSelection::new(mode));
            *kept.borrow_mut() = Some((state.clone(), selection.clone()));
            let arrow_of = selection.clone();
            let tree = SelectingTree::new(&state, &selection, move |ix, entry, _, _| {
                let arrow = (arrows == Arrows::Own && entry.is_folder()).then(|| {
                    let arrow = div()
                        .size(px(10.))
                        .debug_selector(move || format!("outline-arrow-{ix}"));
                    TreeArrow::new(&arrow_of, ix, arrow)
                });
                ListRow::new(("outline-row", ix)).child(
                    div().flex().children(arrow).child(
                        div()
                            .debug_selector(move || format!("outline-row-{ix}"))
                            .child(entry.item().label.clone()),
                    ),
                )
            });
            let tree = match arrows {
                Arrows::Theme => tree,
                Arrows::Own | Arrows::None => tree.own_lead(|_| px(0.)),
            };
            div().w(px(300.)).h(px(HIGH)).child(tree).into_any_element()
        }),
    );
    let (state, selection) = held.borrow().clone().expect("the tree was drawn");
    cx.update(|window, _| window.activate_window());
    cx.update(|window, cx| {
        state.update(cx, |tree, cx| {
            tree.focus(window, cx);
            tree.set_selected_index(Some(0), cx);
        });
    });
    cx.run_until_parked();
    redraw(cx);
    redraw(cx);
    (cx, (state, selection))
}

/// E125 in a tree: the focus given back by code stays on the row Control
/// moved it to, not the selected one.
#[gpui::test]
fn windowss_tree_keeps_the_row_the_focus_was_on(base: &mut TestAppContext) {
    let (cx, (state, selection)) = outline_window(base, WINUI);
    let rows = |cx: &mut VisualTestContext| {
        redraw(cx);
        cx.update(|_, cx| {
            let rows = selection.read(cx).rows();
            (rows.current(), rows.rows())
        })
    };
    press(cx, "secondary-down");
    assert_eq!(rows(cx), (Some(1), vec![0]), "precondition");
    cx.update(|window, cx| window.blur(cx));
    redraw(cx);
    cx.update(|window, cx| state.update(cx, |tree, cx| tree.focus(window, cx)));
    redraw(cx);
    assert_eq!(rows(cx), (Some(1), vec![0]));
}

/// F2I-4.1: in macOS's outline Right opens the selected folder, Down goes
/// into it, Left to the parent, and Left again closes it; Right on an open
/// folder, which goes to its first child under Qt's rules, stays. "ot" is
/// Other (F2I-3.3), and "t" alone, after the key that selects all, no row.
#[gpui::test]
fn macoss_outline_opens_and_closes(base: &mut TestAppContext) {
    let (cx, (state, selection)) = outline_window(base, APPKIT);
    let steps = [
        ("down", 1, 2),
        ("up", 0, 2),
        ("right", 0, 4),
        ("right", 0, 4),
        ("down", 1, 4),
        ("left", 0, 4),
        ("left", 0, 2),
        ("o", 0, 2),
        ("t", 1, 2),
        ("o", 0, 2),
        ("secondary-a", 0, 2),
        ("t", 0, 2),
    ];
    for (step, (key, row, rows)) in steps.into_iter().enumerate() {
        press(cx, key);
        redraw(cx);
        let (current, chosen) = cx.update(|_, cx| {
            let rows = selection.read(cx).rows();
            (rows.current(), rows.rows())
        });
        let count = cx.update(|_, cx| (0..).map_while(|ix| state.read(cx).entry(ix)).count());
        assert_eq!(
            (current, chosen, count),
            (Some(row), vec![row], rows),
            "step {step}: {key}"
        );
    }
}
