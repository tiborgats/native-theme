//! gpui-component's `List` and `Tree` selecting several rows through
//! [`SelectingList`] and [`SelectingTree`], under kde-breeze light, as a Qt
//! list or tree view under `ExtendedSelection` (kde-more.md K1172, K1173,
//! K1258 to K1279).

use gpui::{Entity, Modifiers, MouseButton};
use gpui_component::IndexPath;
use gpui_component::list::{List, ListDelegate, ListState};
use gpui_component::tree::{TreeItem, TreeState};

use super::*;

/// How many rows the list holds.
const ROWS: usize = 12;

/// The debug selectors of the list's rows.
const ROW_NAMES: [&str; ROWS] = [
    "select-row-0",
    "select-row-1",
    "select-row-2",
    "select-row-3",
    "select-row-4",
    "select-row-5",
    "select-row-6",
    "select-row-7",
    "select-row-8",
    "select-row-9",
    "select-row-10",
    "select-row-11",
];

/// A list of [`ROWS`] rows, `disabled` disabled, telling each change of the
/// selection in `told`.
struct Rows {
    rows: RowSelection,
    disabled: Option<usize>,
    told: Rc<RefCell<Vec<Vec<usize>>>>,
}

impl ListDelegate for Rows {
    type Item = SelectRow;

    fn items_count(&self, _: usize, _: &App) -> usize {
        ROWS
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<SelectRow> {
        let name = ROW_NAMES.get(ix.row).copied()?;
        let row = ListRow::new(("select-row", ix.row)).child(
            div()
                .debug_selector(move || name.into())
                .child(format!("Row {}", ix.row)),
        );
        Some(SelectRow::new(self, ix, row, cx))
    }

    fn is_item_disabled(&self, ix: IndexPath, _: &App) -> bool {
        self.disabled == Some(ix.row)
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }
}

impl ListSelection for Rows {
    fn row_selection(&self) -> &RowSelection {
        &self.rows
    }

    fn row_selection_mut(&mut self) -> &mut RowSelection {
        &mut self.rows
    }

    fn selection_changed(
        &mut self,
        selection: &ItemSelection,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.told.borrow_mut().push(selection.rows());
    }
}

/// The list of a [`rows_window`].
type RowsState = Entity<ListState<Rows>>;

/// A window under kde-breeze light drawing [`Rows`] (`disabled`
/// disabled) through [`SelectingList`] in a box 300 wide and 200 high,
/// active, after its first frames; the selections the delegate heard.
fn rows_window(
    cx: &mut TestAppContext,
    disabled: Option<usize>,
) -> (
    &mut VisualTestContext,
    RowsState,
    Rc<RefCell<Vec<Vec<usize>>>>,
) {
    let held: Rc<RefCell<Option<RowsState>>> = Rc::default();
    let told: Rc<RefCell<Vec<Vec<usize>>>> = Rc::default();
    let (kept, heard) = (held.clone(), told.clone());
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let heard = heard.clone();
            let state = window.use_keyed_state("select-rows", cx, |window, cx| {
                let rows = Rows {
                    rows: RowSelection::new(SelectionMode::Extended),
                    disabled,
                    told: heard,
                };
                ListState::new(rows, window, cx)
            });
            *kept.borrow_mut() = Some(state.clone());
            div()
                .w(px(300.))
                .h(px(200.))
                .child(SelectingList::new(&state, List::new(&state)))
                .into_any_element()
        }),
    );
    let state = held.borrow().clone().expect("the list was drawn");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    (cx, state, told)
}

/// The list's selected rows.
fn selected(cx: &mut VisualTestContext, state: &RowsState) -> Vec<usize> {
    redraw(cx);
    cx.update(|_, cx| state.read(cx).delegate().row_selection().rows())
}

/// The list's current row.
fn current(cx: &mut VisualTestContext, state: &RowsState) -> Option<usize> {
    cx.update(|_, cx| state.read(cx).delegate().row_selection().current())
}

/// A left click with `modifiers` on row `row`.
fn click_row(cx: &mut VisualTestContext, row: usize, modifiers: Modifiers) {
    let at = centre(bounds(cx, ROW_NAMES[row]));
    cx.simulate_mouse_down(at, MouseButton::Left, modifiers);
    cx.simulate_mouse_up(at, MouseButton::Left, modifiers);
    redraw(cx);
}

/// `stroke` pressed, the list drawn again.
fn press(cx: &mut VisualTestContext, stroke: &str) {
    cx.simulate_keystrokes(stroke);
    redraw(cx);
}

/// KQ-63.3 (K1173) in a `List`: a click selects a row alone; Shift+Down
/// extends the range from it; a Ctrl+click adds a row and anchors there;
/// Ctrl+A selects every row; a plain Down the next row alone. The List's
/// own selected row follows the current row, and the delegate hears each
/// change.
#[gpui::test]
fn a_list_selects_several_rows_as_qt(base: &mut TestAppContext) {
    let (cx, state, told) = rows_window(base, None);
    click_row(cx, 2, Modifiers::none());
    assert_eq!(selected(cx, &state), [2]);
    press(cx, "shift-down");
    press(cx, "shift-down");
    assert_eq!(selected(cx, &state), [2, 3, 4], "Shift+Down twice");
    click_row(cx, 6, Modifiers::control());
    assert_eq!(selected(cx, &state), [2, 3, 4, 6], "Ctrl+click 6");
    assert_eq!(current(cx, &state), Some(6));
    press(cx, "ctrl-a");
    assert_eq!(
        selected(cx, &state),
        (0..ROWS).collect::<Vec<_>>(),
        "Ctrl+A"
    );
    press(cx, "down");
    assert_eq!(selected(cx, &state), [7], "Down");
    let kit = cx.update(|_, cx| state.read(cx).selected_index().map(|ix| ix.row));
    assert_eq!(kit, Some(7), "the List's own row follows");
    assert_eq!(told.borrow().last().cloned(), Some(vec![7]), "told");
}

/// K1173, K1260: Control with Down moves the current row alone; Space adds
/// it; Control and Space turns it over.
#[gpui::test]
fn a_lists_control_keys_keep_and_space_adds(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window(base, None);
    click_row(cx, 1, Modifiers::none());
    press(cx, "ctrl-down");
    press(cx, "ctrl-down");
    assert_eq!(current(cx, &state), Some(3));
    assert_eq!(selected(cx, &state), [1], "Control moves alone");
    press(cx, "space");
    assert_eq!(selected(cx, &state), [1, 3], "Space adds");
    press(cx, "ctrl-space");
    assert_eq!(selected(cx, &state), [1], "Control and Space turn over");
}

/// K271 (1), K275 (2): the focus with no current row makes the first
/// enabled one current, unselected; a press on the disabled row changes
/// nothing (K274 (6)).
#[gpui::test]
fn a_lists_focus_makes_the_first_enabled_row_current(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window(base, Some(0));
    assert_eq!(current(cx, &state), None);
    cx.update(|window, cx| state.update(cx, |list, cx| list.focus(window, cx)));
    redraw(cx);
    redraw(cx);
    assert_eq!(current(cx, &state), Some(1), "the first enabled row");
    assert!(selected(cx, &state).is_empty(), "unselected");
    click_row(cx, 0, Modifiers::none());
    assert_eq!(current(cx, &state), Some(1), "the disabled row not taken");
    assert!(selected(cx, &state).is_empty());
}

/// The debug selectors of the tree's rows: a folder of three, then two
/// rows.
const TREE_NAMES: [&str; 6] = [
    "tree-row-0",
    "tree-row-1",
    "tree-row-2",
    "tree-row-3",
    "tree-row-4",
    "tree-row-5",
];

/// A window under kde-breeze light drawing a tree (a folder "a" holding
/// a1 to a3, open, then b and c) through [`SelectingTree`] in a box 300
/// wide and 200 high, active, after its first frames.
fn tree_window(
    cx: &mut TestAppContext,
) -> (
    &mut VisualTestContext,
    Entity<TreeState>,
    Entity<TreeSelection>,
) {
    let held: Rc<RefCell<Option<(Entity<TreeState>, Entity<TreeSelection>)>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("select-tree", cx, |_, cx| {
                TreeState::new(cx).items(vec![
                    TreeItem::new("a", "a").expanded(true).children([
                        TreeItem::new("a1", "a1"),
                        TreeItem::new("a2", "a2"),
                        TreeItem::new("a3", "a3"),
                    ]),
                    TreeItem::new("b", "b"),
                    TreeItem::new("c", "c"),
                ])
            });
            let selection = window.use_keyed_state("select-tree-rows", cx, |_, _| {
                TreeSelection::new(SelectionMode::Extended)
            });
            *kept.borrow_mut() = Some((state.clone(), selection.clone()));
            let tree = SelectingTree::new(&state, &selection, |ix, entry, _, _| {
                let name = TREE_NAMES.get(ix).copied().unwrap_or("tree-row-past");
                ListRow::new(("tree-row", ix)).child(
                    div()
                        .debug_selector(move || name.into())
                        .child(entry.item().label.clone()),
                )
            });
            div().w(px(300.)).h(px(200.)).child(tree).into_any_element()
        }),
    );
    let (state, selection) = held.borrow().clone().expect("the tree was drawn");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    (cx, state, selection)
}

/// The tree's selected entries' ids.
fn tree_ids(cx: &mut VisualTestContext, selection: &Entity<TreeSelection>) -> Vec<String> {
    redraw(cx);
    cx.update(|_, cx| {
        selection
            .read(cx)
            .selected_ids()
            .iter()
            .map(ToString::to_string)
            .collect()
    })
}

/// K1173 in a `Tree`: a click and Shift+Down select a range; a Ctrl+click
/// adds a row; Control with Up moves the current row to the folder, the
/// selection kept; the folder closed by gpui-base's Left (its own key,
/// kept), the rows it hides leave the selection and the row after it keeps
/// its item, the folder current.
#[gpui::test]
fn a_tree_selects_several_rows_by_item(base: &mut TestAppContext) {
    let (cx, state, selection) = tree_window(base);
    let at = centre(bounds(cx, TREE_NAMES[1]));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    redraw(cx);
    press(cx, "shift-down");
    assert_eq!(tree_ids(cx, &selection), ["a1", "a2"], "Shift+Down");
    let at = centre(bounds(cx, TREE_NAMES[4]));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::control());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::control());
    redraw(cx);
    assert_eq!(tree_ids(cx, &selection), ["a1", "a2", "b"], "Ctrl+click b");
    let kit = cx.update(|_, cx| state.read(cx).selected_index());
    assert_eq!(kit, Some(4), "the tree's own entry follows");
    for _ in 0..4 {
        press(cx, "ctrl-up");
    }
    let current = cx.update(|_, cx| selection.read(cx).rows().current());
    assert_eq!(current, Some(0), "the folder current");
    assert_eq!(tree_ids(cx, &selection), ["a1", "a2", "b"], "kept");
    press(cx, "left");
    redraw(cx);
    let rows = cx.update(|_, cx| (0..).map_while(|ix| state.read(cx).entry(ix)).count());
    assert_eq!(rows, 3, "the folder closed");
    assert_eq!(tree_ids(cx, &selection), ["b"], "the hidden rows left");
    let current = cx.update(|_, cx| selection.read(cx).rows().current());
    assert_eq!(current, Some(0), "the folder still current");
}
