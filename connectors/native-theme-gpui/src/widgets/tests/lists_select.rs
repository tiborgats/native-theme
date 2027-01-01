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

/// A list of `count` rows, `disabled` disabled, telling each change of the
/// selection in `told`, each Menu key in `menus` and how often a row was
/// confirmed.
struct Rows {
    rows: RowSelection,
    count: usize,
    /// How many of them each section holds, each then under a header
    /// [`HEADER`] high; none, one section of them all without one.
    sections: &'static [usize],
    disabled: Option<usize>,
    /// Whether it shows alternate rows.
    striped: bool,
    told: Rc<RefCell<Vec<Vec<usize>>>>,
    menus: Vec<KeyMenuPlace>,
    confirmed: usize,
}

impl ListDelegate for Rows {
    type Item = SelectRow;

    fn sections_count(&self, _: &App) -> usize {
        self.sections.len().max(1)
    }

    fn items_count(&self, section: usize, _: &App) -> usize {
        match self.sections.get(section) {
            Some(count) => *count,
            None => self.count,
        }
    }

    fn render_section_header(
        &mut self,
        _: usize,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<impl IntoElement> {
        (!self.sections.is_empty()).then(|| div().h(px(HEADER)).child("Header"))
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<SelectRow> {
        let at = self.row_of(ix, cx);
        let name = ROW_NAMES.get(at).copied()?;
        let row = ListRow::new(("select-row", at)).child(
            div()
                .debug_selector(move || name.into())
                .child(format!("Row {at}")),
        );
        Some(SelectRow::new(self, ix, row, cx))
    }

    fn is_item_disabled(&self, ix: IndexPath, cx: &App) -> bool {
        self.disabled == Some(self.row_of(ix, cx))
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }

    fn confirm(&mut self, _: bool, _: &mut Window, _: &mut Context<ListState<Self>>) {
        self.confirmed += 1;
    }
}

impl SelectingListDelegate for Rows {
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

    fn striped(&self, _: &App) -> bool {
        self.striped
    }

    fn menu_key(
        &mut self,
        menu: KeyMenuPlace,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> bool {
        self.menus.push(menu);
        true
    }
}

/// The list of a [`rows_window`].
type RowsState = Entity<ListState<Rows>>;

/// The debug selector of the box a view is drawn in, and how high it is.
const VIEW: &str = "select-view";
const HIGH: f32 = 200.;

/// How high a section's header is.
const HEADER: f32 = 30.;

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
    rows_window_with(cx, disabled, false)
}

/// A window under kde-breeze light drawing `build` inside gpui-component's
/// `Root`, which tells the focused text field.
fn rooted(cx: &mut TestAppContext, build: Build) -> &mut VisualTestContext {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(&r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let handle = cx.add_window(|window, cx| {
        let view = cx.new(|_| Harness { build });
        gpui_component::Root::new(view, window, cx)
    });
    let cx = VisualTestContext::from_window(handle.into(), cx).into_mut();
    redraw(cx);
    cx
}

/// [`rows_window`], the List with its query field, in a window with a
/// `Root`, where `searchable`.
fn rows_window_with(
    cx: &mut TestAppContext,
    disabled: Option<usize>,
    searchable: bool,
) -> (
    &mut VisualTestContext,
    RowsState,
    Rc<RefCell<Vec<Vec<usize>>>>,
) {
    rows_window_in(cx, disabled, searchable, &[])
}

/// [`rows_window_with`], the rows in `sections` ([`Rows::sections`]).
fn rows_window_in<'a>(
    cx: &'a mut TestAppContext,
    disabled: Option<usize>,
    searchable: bool,
    sections: &'static [usize],
) -> (
    &'a mut VisualTestContext,
    RowsState,
    Rc<RefCell<Vec<Vec<usize>>>>,
) {
    let (build, held, told) = rows_build(disabled, searchable, sections);
    let cx = if searchable {
        rooted(cx, build)
    } else {
        window_with(cx, Some((Preset::KdeBreeze, ThemeContext::light())), build)
    };
    let state = held.borrow().clone().expect("the list was drawn");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    (cx, state, told)
}

/// The state of a list, held for the test once it is drawn.
type HeldRows = Rc<RefCell<Option<RowsState>>>;

/// What a [`rows_window_in`] draws: the list's state, held once it is drawn,
/// and the selections its delegate heard.
fn rows_build(
    disabled: Option<usize>,
    searchable: bool,
    sections: &'static [usize],
) -> (Build, HeldRows, Rc<RefCell<Vec<Vec<usize>>>>) {
    let held = HeldRows::default();
    let told: Rc<RefCell<Vec<Vec<usize>>>> = Rc::default();
    let (kept, heard) = (held.clone(), told.clone());
    let build: Build = Box::new(move |window, cx| {
        let heard = heard.clone();
        let state = window.use_keyed_state("select-rows", cx, |window, cx| {
            let rows = Rows {
                rows: RowSelection::new(SelectionMode::Extended),
                count: ROWS,
                sections,
                disabled,
                striped: false,
                told: heard,
                menus: Vec::new(),
                confirmed: 0,
            };
            ListState::new(rows, window, cx).searchable(searchable)
        });
        *kept.borrow_mut() = Some(state.clone());
        div()
            .debug_selector(|| VIEW.into())
            .w(px(300.))
            .h(px(HIGH))
            .child(SelectingList::new(&state, List::new(&state)))
            .into_any_element()
    });
    (build, held, told)
}

/// A focus ring that comes over 200 ms, round the row a key made current
/// under adwaita, is drawn whole at once where its row scrolls out of the
/// view and in again, and not anew from nothing: the row is another element
/// then, its ring the one that came long ago.
#[gpui::test]
fn a_rows_ring_does_not_come_again_as_it_scrolls_back(cx: &mut TestAppContext) {
    use super::part_rings::{ring_out, rings, wheel};
    use native_theme::{ListRule, PartPatch, ThemePatch, Timing, Transition};
    const LASTS: u32 = 200;
    let mut ring = ring_out(0.0, None).as_ref().clone();
    ring.transition = Some(Transition {
        duration_ms: LASTS,
        delay_ms: 0,
        timing: Timing::Linear,
    });
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new()
            .list(ListRule::new().row(PartPatch::new().focus(Some(std::sync::Arc::new(ring))))),
    );
    let (build, held, _) = rows_build(None, false, &[]);
    let cx = window_with_preset_resolved(cx, &r, build);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    let state = held.borrow().clone().expect("the list was drawn");
    click_row(cx, 0, Modifiers::none());
    cx.simulate_keystrokes("down");
    redraw(cx);
    assert_eq!(current(cx, &state), Some(1), "precondition");
    assert!(rings(cx).is_empty(), "as it comes");
    super::fades::pass(cx, u64::from(LASTS));
    assert_eq!(rings(cx).len(), 1, "come");
    let at = bounds(cx, VIEW).center();
    wheel(cx, at, 2000.);
    assert!(
        !shown(cx, ROW_NAMES[1]),
        "precondition: the row is out of view"
    );
    wheel(cx, at, -2000.);
    assert!(shown(cx, ROW_NAMES[1]), "the row in view again");
    assert_eq!(rings(cx).len(), 1, "its ring whole at once");
}

/// The chosen first row, no alternate one, of a macOS list whose delegate says
/// it shows alternate rows is highlighted over its whole box with square
/// corners, as the alternate ones are, and round inside its margin where it
/// says none (macos-rows.md MAC-60.58). Without the mend both are round.
#[gpui::test]
fn a_striped_lists_chosen_row_is_square(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::MacosMonterey, &ThemeContext::light());
    let fill = crate::fill_of(&r.list.highlight(WidgetState::SELECTED), "list.highlight")
        .ok()
        .flatten()
        .expect("macos-monterey states the chosen row's fill");
    let (build, held, _) = rows_build(None, false, &[]);
    let cx = window_with_preset_resolved(cx, &r, build);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    let state = held.borrow().clone().expect("the list was drawn");
    click_row(cx, 0, Modifiers::none());
    assert_eq!(selected(cx, &state), vec![0], "precondition");
    let chosen = |cx: &mut VisualTestContext| {
        redraw(cx);
        let quads = cx.update(|window, _| part_quads(window));
        let quad = quads
            .into_iter()
            .find(|q| q.background.as_solid() == Some(fill))
            .expect("the highlight");
        (quad.corner_radii.top_left.0, quad.bounds.size.width.0)
    };
    let (round, narrow) = chosen(cx);
    assert!(round > 0.0, "a plain list's");
    cx.update(|_, cx| {
        state.update(cx, |list, cx| {
            list.delegate_mut().striped = true;
            cx.notify();
        });
    });
    let (square, wide) = chosen(cx);
    assert_eq!(square, 0.0);
    assert!(wide > narrow, "{wide} over {narrow}");
}

/// Whether an element tagged `selector` was laid out.
fn shown(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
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

/// How often the list's delegate confirmed a row.
fn confirmed(cx: &mut VisualTestContext, state: &RowsState) -> usize {
    cx.update(|_, cx| state.read(cx).delegate().confirmed)
}

/// The last Menu key the list's delegate was told of.
fn last_menu(cx: &mut VisualTestContext, state: &RowsState) -> KeyMenuPlace {
    cx.update(|_, cx| state.read(cx).delegate().menus.last().copied())
        .expect("the delegate was told of the Menu key")
}

/// Home and End, with Shift and with Control and Shift (K1173, K1275), in a
/// `List`. Without the keys taken from the List's own bindings its Home and
/// End would move its selected row alone, and the selection would stay [5].
#[gpui::test]
fn a_lists_home_and_end_select(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window(base, None);
    click_row(cx, 5, Modifiers::none());
    press(cx, "end");
    assert_eq!(selected(cx, &state), [11], "End");
    press(cx, "home");
    assert_eq!(selected(cx, &state), [0], "Home");
    press(cx, "shift-end");
    assert_eq!(
        selected(cx, &state),
        (0..ROWS).collect::<Vec<_>>(),
        "Shift+End"
    );
    press(cx, "home");
    press(cx, "ctrl-shift-end");
    assert_eq!(current(cx, &state), Some(11), "Ctrl+Shift+End");
    assert_eq!(selected(cx, &state), [0], "as Control alone");
}

/// A single click in a list of several selected rows confirms none, a
/// double click one. Without `SelectRow`'s own click the List, which the
/// connector leaves at one selected row, would confirm at each click of a
/// selection being made.
#[gpui::test]
fn a_single_click_confirms_no_row_of_several(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window(base, None);
    click_row(cx, 2, Modifiers::none());
    click_row(cx, 4, Modifiers::control());
    assert_eq!(selected(cx, &state), [2, 4]);
    assert_eq!(confirmed(cx, &state), 0, "single clicks");
    let at = centre(bounds(cx, ROW_NAMES[4]));
    cx.simulate_event(gpui::MouseDownEvent {
        position: at,
        modifiers: Modifiers::none(),
        button: MouseButton::Left,
        click_count: 2,
        first_mouse: false,
    });
    cx.simulate_event(gpui::MouseUpEvent {
        position: at,
        modifiers: Modifiers::none(),
        button: MouseButton::Left,
        click_count: 2,
    });
    redraw(cx);
    assert_eq!(confirmed(cx, &state), 1, "a double click");
}

/// While a searchable List's query has the focus, Down moves the current
/// row, and Space, Home and Ctrl+A are the text's. Without the rule for a
/// text field Space would select the current row and never be typed. A
/// letter is typed first: the List searches at its first change of text,
/// a lone space's empty query too, and selects its first row then.
#[gpui::test]
fn a_querys_text_keys_stay_its_own(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window_with(base, None, true);
    cx.update(|window, cx| state.update(cx, |list, cx| list.focus(window, cx)));
    redraw(cx);
    redraw(cx);
    press(cx, "x");
    redraw(cx);
    assert_eq!(current(cx, &state), Some(0), "the search's first row");
    press(cx, "down");
    press(cx, "down");
    let at = current(cx, &state).expect("Down makes a row current");
    assert!(at > 0, "Down moves");
    assert_eq!(selected(cx, &state), [at]);
    for stroke in ["space", "ctrl-a", "home", "shift-down"] {
        press(cx, stroke);
        assert_eq!(current(cx, &state), Some(at), "{stroke}");
        assert_eq!(selected(cx, &state), [at], "{stroke}");
    }
}

/// K446, K554 in a `List`: a double click with Control on a selected row of
/// two unselects it at its first press alone; under `MultiSelection` a plain
/// one selects its row. Without the double click told apart its second
/// press would turn the row over again: [2, 4], then none.
#[gpui::test]
fn a_lists_double_click_turns_a_row_over_once(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window(base, None);
    click_row(cx, 4, Modifiers::none());
    click_row(cx, 2, Modifiers::control());
    assert_eq!(selected(cx, &state), [2, 4]);
    click_row(cx, 4, Modifiers::control());
    assert_eq!(selected(cx, &state), [2], "the first press");
    click_row(cx, 4, Modifiers::control());
    assert_eq!(selected(cx, &state), [2], "the second");
    assert_eq!(current(cx, &state), Some(4));
    // The press after a double click is a first one again.
    click_row(cx, 4, Modifiers::control());
    assert_eq!(selected(cx, &state), [2, 4], "the third");

    cx.update(|_, cx| {
        state.update(cx, |list, cx| {
            *list.delegate_mut().row_selection_mut() = RowSelection::new(SelectionMode::Multi);
            cx.notify();
        });
    });
    redraw(cx);
    assert!(selected(cx, &state).is_empty(), "nothing selected in Multi");
    click_row(cx, 1, Modifiers::none());
    click_row(cx, 1, Modifiers::none());
    assert_eq!(selected(cx, &state), [1], "a plain double click");
}

/// Whether the list was drawn with the focus.
fn drawn_focused(cx: &mut VisualTestContext, state: &RowsState) -> bool {
    cx.update(|_, cx| state.read(cx).delegate().row_selection().view_focused())
}

/// A press on a row of a searchable List leaves the focus in the query, so
/// Down moves the row; one beside the query, which the List takes the focus
/// at, leaves the keys the rows', Shift+Down too. Without the press's
/// default prevented, and the List's own focus counted, the press on the row
/// would move the focus to the List itself and Down do nothing, the rows
/// drawn as in a list without the focus.
#[gpui::test]
fn a_searchable_lists_rows_take_the_keys_after_a_press(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window_with(base, None, true);
    click_row(cx, 2, Modifiers::none());
    redraw(cx);
    let in_query = cx
        .update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window));
    assert!(in_query, "the query keeps the focus");
    assert!(drawn_focused(cx, &state), "after the press on a row");
    press(cx, "down");
    assert_eq!(selected(cx, &state), [3], "Down");
    // The room left of the query field, 8 px wide, is the List's own.
    let view = bounds(cx, VIEW);
    let at = gpui::point(view.left() + px(3.), view.top() + px(10.));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    redraw(cx);
    redraw(cx);
    let in_query = cx
        .update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window));
    assert!(!in_query, "the List's own focus");
    assert!(
        drawn_focused(cx, &state),
        "after the press beside the query"
    );
    press(cx, "shift-down");
    assert_eq!(selected(cx, &state), [3, 4], "Shift+Down");
}

/// A search puts other items under the rows: the selection starts over at
/// its first row. Without it the query typed with row 0 current, the row the
/// List's own search selects, would leave rows 3 and 5 selected, and under
/// `MultiSelection`, where no move changes the selection, every search would
/// leave them.
#[gpui::test]
fn a_search_starts_the_selection_over(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window_with(base, None, true);
    let pick = |cx: &mut VisualTestContext| {
        click_row(cx, 3, Modifiers::none());
        click_row(cx, 4, Modifiers::control());
        click_row(cx, 0, Modifiers::control());
    };
    pick(cx);
    assert_eq!(selected(cx, &state), [0, 3, 4]);
    press(cx, "x");
    redraw(cx);
    assert_eq!(selected(cx, &state), [0], "the search's first row alone");
    assert_eq!(current(cx, &state), Some(0));

    cx.update(|_, cx| {
        state.update(cx, |list, cx| {
            *list.delegate_mut().row_selection_mut() = RowSelection::new(SelectionMode::Multi);
            cx.notify();
        });
    });
    redraw(cx);
    redraw(cx);
    pick(cx);
    assert_eq!(selected(cx, &state), [0, 3, 4], "MultiSelection");
    press(cx, "y");
    redraw(cx);
    assert!(selected(cx, &state).is_empty(), "MultiSelection's search");
    assert_eq!(current(cx, &state), Some(0));
}

/// A List whose count of rows changed without its [`RowSelection`] being told
/// holds other rows: nothing is current nor selected; told, the rows move
/// with their items. Without it row 4 would stay selected, another item.
#[gpui::test]
fn rows_changed_untold_start_the_selection_over(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window(base, None);
    click_row(cx, 2, Modifiers::none());
    click_row(cx, 4, Modifiers::control());
    let change = |cx: &mut VisualTestContext, count: usize, told: bool| {
        cx.update(|_, cx| {
            state.update(cx, |list, cx| {
                let rows = list.delegate_mut();
                rows.count = count;
                if told {
                    rows.rows.removed(0, 1, count, &|_| false);
                }
                cx.notify();
            });
        });
        redraw(cx);
    };
    change(cx, ROWS - 1, true);
    assert_eq!(selected(cx, &state), [1, 3], "told");
    assert_eq!(current(cx, &state), Some(3), "told");
    change(cx, ROWS - 2, false);
    assert!(selected(cx, &state).is_empty(), "untold");
    assert_eq!(current(cx, &state), None, "untold");
}

/// A row the application selects through the List itself
/// (`ListState::set_selected_index`) is current and selected. Without it the
/// next frame would set the List back to the selection's current row.
#[gpui::test]
fn the_lists_own_selected_row_is_taken_over(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window(base, None);
    click_row(cx, 1, Modifiers::none());
    cx.update(|window, cx| {
        state.update(cx, |list, cx| {
            list.set_selected_index(Some(IndexPath::default().row(6)), window, cx);
            cx.notify();
        });
    });
    redraw(cx);
    redraw(cx);
    assert_eq!(current(cx, &state), Some(6));
    assert_eq!(selected(cx, &state), [6]);
}

/// K1218 to K1220 and K1223 in a `List`: the Menu key opens at the centre of
/// the current row's box, in view or scrolled out of it, the list not
/// scrolled; with no current row at the view's middle; right to left the
/// menu ends there with the pointer on it. Without the code the List hears
/// no Menu key and the delegate is told nothing.
#[gpui::test]
fn the_menu_key_opens_at_a_lists_current_row(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window(base, None);
    let view = bounds(cx, VIEW);
    let (first, second) = (bounds(cx, ROW_NAMES[0]), bounds(cx, ROW_NAMES[1]));
    let pitch = f32::from(second.top() - first.top());
    click_row(cx, 0, Modifiers::none());
    press(cx, "menu");
    let top = last_menu(cx, &state);
    assert_eq!(top.item, Some((0, 0)));
    assert_eq!(top.at.x, view.left() + px(149.), "(300 - 1) / 2");
    let shift = f32::from(top.at.y - centre(first).y).abs();
    assert!(shift <= 1.5, "{top:?} not at row 0's centre");
    click_row(cx, 3, Modifiers::none());
    press(cx, "menu");
    let fourth = last_menu(cx, &state);
    assert_eq!(fourth.item, Some((3, 0)));
    let down = f32::from(fourth.at.y - top.at.y);
    assert!((down - 3. * pitch).abs() <= 1., "three rows down: {down}");
    assert_eq!(selected(cx, &state), [3], "kept selected");

    let offset = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| gpui_base::ScrollbarHandle::offset(state.read(cx).scroll_handle()))
    };
    click_row(cx, 0, Modifiers::none());
    cx.update(|window, cx| {
        state.update(cx, |list, cx| {
            let last = IndexPath::default().row(ROWS - 1);
            list.scroll_to_item(last, gpui::ScrollStrategy::Nearest, window, cx);
        });
    });
    redraw(cx);
    redraw(cx);
    let scrolled = offset(cx);
    assert!(scrolled.y < px(0.), "scrolled to the end");
    press(cx, "menu");
    let above = last_menu(cx, &state);
    let moved = f32::from(above.at.y - top.at.y - scrolled.y).abs();
    assert!(moved <= 1., "{above:?} not at row 0, out of view");
    assert_eq!(offset(cx), scrolled, "not scrolled");

    cx.update(|_, cx| {
        state.update(cx, |list, cx| {
            list.delegate_mut().row_selection_mut().replaced();
            cx.notify();
        });
    });
    redraw(cx);
    assert_eq!(current(cx, &state), None, "the rows replaced");
    press(cx, "menu");
    let none = last_menu(cx, &state);
    assert_eq!(none.item, None);
    let middle = gpui::point(view.left() + px(150.), view.top() + px(99.));
    assert_eq!(none.at, middle, "the view's middle");
}

/// K1223 in a `List`, right to left: the menu ends at the Menu key's point
/// with the pointer on it and starts there with the pointer away.
#[gpui::test]
fn right_to_left_a_lists_menu_ends_near_the_pointer(base: &mut TestAppContext) {
    base.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let (cx, state, _) = rows_window(base, None);
    click_row(cx, 2, Modifiers::none());
    cx.simulate_mouse_move(gpui::point(px(500.), px(400.)), None, Modifiers::none());
    press(cx, "menu");
    let away = last_menu(cx, &state);
    assert!(!away.ends_at, "the pointer away");
    cx.simulate_mouse_move(away.at, None, Modifiers::none());
    press(cx, "menu");
    let on = last_menu(cx, &state);
    assert_eq!(on.at, away.at);
    assert!(on.ends_at, "the pointer on the point");
}

/// A list of three sections, the second without rows, selects in all of
/// them: Down goes on into the next one, a Shift click ranges over its
/// header, Ctrl+A takes every row, End goes to the last one's last row and
/// shows it, and Page Down goes as far as the view shows whole rows, the
/// headers between them counted. Under the first section's rows alone a
/// press on row 4 would choose row 1.
#[gpui::test]
fn a_list_of_several_sections_selects_in_all(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window_in(base, None, false, &[3, 0, 9]);
    click_row(cx, 2, Modifiers::none());
    press(cx, "down");
    assert_eq!(selected(cx, &state), [3], "Down into the third section");
    let own = cx.update(|_, cx| state.read(cx).selected_index());
    assert_eq!(own, Some(IndexPath::default().section(2).row(0)));
    click_row(cx, 1, Modifiers::none());
    click_row(cx, 4, Modifiers::shift());
    assert_eq!(selected(cx, &state), [1, 2, 3, 4], "over the header");

    click_row(cx, 0, Modifiers::none());
    let (first, second) = (bounds(cx, ROW_NAMES[0]), bounds(cx, ROW_NAMES[1]));
    let high = f32::from(second.top() - first.top());
    let whole = (0..ROWS)
        .filter(|&row| {
            let header = if row >= 3 { HEADER } else { 0. };
            (row + 1) as f32 * high + header <= HIGH
        })
        .count();
    press(cx, "pagedown");
    assert_eq!(current(cx, &state), Some(whole - 1), "Page Down");

    press(cx, "ctrl-a");
    assert_eq!(selected(cx, &state), (0..ROWS).collect::<Vec<_>>());
    press(cx, "end");
    redraw(cx);
    assert_eq!(selected(cx, &state), [ROWS - 1], "End");
    let (last, view) = (bounds(cx, ROW_NAMES[ROWS - 1]), bounds(cx, VIEW));
    assert!(last.bottom() <= view.bottom(), "shown");
}

/// Rows inserted in and removed from an earlier section move the range and
/// the current row with their items, no row chosen by it; rows replaced by as
/// many in other sections leave none current and none selected (K273 (5)).
/// Were the List's own row kept by its place among all the rows, each would
/// look like a row the application chose.
#[gpui::test]
fn another_sections_rows_move_the_selection(base: &mut TestAppContext) {
    let (cx, state, told) = rows_window_in(base, None, false, &[3, 8]);
    let sections =
        |cx: &mut VisualTestContext, sections: &'static [usize], change: fn(&mut RowSelection)| {
            cx.update(|_, cx| {
                state.update(cx, |list, cx| {
                    list.delegate_mut().sections = sections;
                    change(list.delegate_mut().row_selection_mut());
                    cx.notify();
                });
            });
            redraw(cx);
            redraw(cx);
        };
    click_row(cx, 4, Modifiers::none());
    press(cx, "shift-down shift-down");
    assert_eq!(selected(cx, &state), [4, 5, 6], "precondition");
    let heard = told.borrow().len();

    sections(cx, &[4, 8], |rows| rows.inserted(0, 1));
    assert_eq!(selected(cx, &state), [5, 6, 7], "inserted");
    assert_eq!(current(cx, &state), Some(7), "inserted");

    sections(cx, &[3, 8], |rows| {
        rows.removed(0, 1, 11, &|_| false);
    });
    assert_eq!(selected(cx, &state), [4, 5, 6], "removed");
    assert_eq!(current(cx, &state), Some(6), "removed");
    assert_eq!(told.borrow().len(), heard, "no row was chosen");

    sections(cx, &[5, 6], RowSelection::replaced);
    assert_eq!(selected(cx, &state), [0; 0], "replaced");
    assert_eq!(current(cx, &state), None, "replaced");
}

/// K1218 in a `List` of several sections: the Menu key's point is the centre
/// of the current row's box past its section's header, in view and scrolled
/// out of it.
#[gpui::test]
fn the_menu_key_opens_past_a_sections_header(base: &mut TestAppContext) {
    let (cx, state, _) = rows_window_in(base, None, false, &[3, 9]);
    click_row(cx, 4, Modifiers::none());
    press(cx, "menu");
    let fifth = last_menu(cx, &state);
    assert_eq!(fifth.item, Some((4, 0)));
    let row = centre(bounds(cx, ROW_NAMES[4])).y;
    let off = f32::from(fifth.at.y - row).abs();
    assert!(off <= 1.5, "{fifth:?} not at row 4's centre, {row:?}");

    click_row(cx, 0, Modifiers::none());
    let row = f32::from(centre(bounds(cx, ROW_NAMES[0])).y);
    cx.update(|window, cx| {
        state.update(cx, |list, cx| {
            let last = IndexPath::default().section(1).row(8);
            list.scroll_to_item(last, gpui::ScrollStrategy::Nearest, window, cx);
        });
    });
    redraw(cx);
    redraw(cx);
    let down = list_down(cx, &state);
    assert!(down > 0., "precondition: scrolled to the end");
    press(cx, "menu");
    let above = last_menu(cx, &state);
    let off = (f32::from(above.at.y) - (row - down)).abs();
    assert!(off <= 1.5, "{above:?} not at row 0, {down} above");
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
    tree_window_with(cx, Rc::default(), false)
}

/// [`tree_window`], each Menu key told in `menus`, the box inside a
/// [`NativeContextMenu`] of one row where `round`.
fn tree_window_with(
    cx: &mut TestAppContext,
    menus: Rc<RefCell<Vec<KeyMenuPlace>>>,
    round: bool,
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
            let menus = menus.clone();
            let tree = tree.menu_key(move |menu, _, _| {
                menus.borrow_mut().push(menu);
                true
            });
            let view = div()
                .debug_selector(|| VIEW.into())
                .w(px(300.))
                .h(px(200.))
                .child(tree);
            if round {
                view.native_context_menu(|b| b.item(MenuItem::new("Cut")))
                    .into_any_element()
            } else {
                view.into_any_element()
            }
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

/// A left click with `modifiers` on the tree's row `row`.
fn click_entry(cx: &mut VisualTestContext, row: usize, modifiers: Modifiers) {
    let at = centre(bounds(cx, TREE_NAMES[row]));
    cx.simulate_mouse_down(at, MouseButton::Left, modifiers);
    cx.simulate_mouse_up(at, MouseButton::Left, modifiers);
    redraw(cx);
}

/// How many entries the tree shows.
fn entries(cx: &mut VisualTestContext, state: &Entity<TreeState>) -> usize {
    cx.update(|_, cx| (0..).map_while(|ix| state.read(cx).entry(ix)).count())
}

/// K1304: a click on a folder's text, with a key held or none, selects and
/// leaves it as it is. Without the row's own click gpui-base's tree would
/// close the folder at each of them.
#[gpui::test]
fn a_click_on_its_text_keeps_a_folder_open(base: &mut TestAppContext) {
    let (cx, state, selection) = tree_window(base);
    click_entry(cx, 2, Modifiers::none());
    click_entry(cx, 0, Modifiers::control());
    assert_eq!(tree_ids(cx, &selection), ["a", "a2"], "Ctrl+click");
    assert_eq!(entries(cx, &state), 6, "Ctrl+click");
    // No click makes a double click with the one before.
    wait_ms(cx, 10_000);
    click_entry(cx, 0, Modifiers::shift());
    assert_eq!(entries(cx, &state), 6, "Shift+click");
    wait_ms(cx, 10_000);
    click_entry(cx, 0, Modifiers::none());
    assert_eq!(entries(cx, &state), 6, "a plain click");
    assert_eq!(tree_ids(cx, &selection), ["a"], "a plain click");
}

/// K446, K554 in a `Tree`: as
/// [`a_lists_double_click_turns_a_row_over_once`].
#[gpui::test]
fn a_trees_double_click_turns_a_row_over_once(base: &mut TestAppContext) {
    let (cx, _, selection) = tree_window(base);
    click_entry(cx, 3, Modifiers::none());
    click_entry(cx, 1, Modifiers::control());
    assert_eq!(tree_ids(cx, &selection), ["a1", "a3"]);
    click_entry(cx, 3, Modifiers::control());
    assert_eq!(tree_ids(cx, &selection), ["a1"], "the first press");
    click_entry(cx, 3, Modifiers::control());
    assert_eq!(tree_ids(cx, &selection), ["a1"], "the second");

    cx.update(|_, cx| {
        selection.update(cx, |selection, cx| {
            *selection.rows_mut() = RowSelection::new(SelectionMode::Multi);
            cx.notify();
        });
    });
    redraw(cx);
    assert!(tree_ids(cx, &selection).is_empty(), "nothing in Multi");
    click_entry(cx, 5, Modifiers::none());
    click_entry(cx, 5, Modifiers::none());
    assert_eq!(tree_ids(cx, &selection), ["c"], "a plain double click");
}

/// Left on an entry of a folder goes to the folder (gpui-base's own key,
/// kept), which is then current and selected. Without it taken over the next
/// frame would set the tree back to the entry, and Left would do nothing.
#[gpui::test]
fn a_trees_left_goes_to_the_folder(base: &mut TestAppContext) {
    let (cx, state, selection) = tree_window(base);
    click_entry(cx, 2, Modifiers::none());
    press(cx, "left");
    redraw(cx);
    assert_eq!(tree_ids(cx, &selection), ["a"]);
    let current = cx.update(|_, cx| selection.read(cx).rows().current());
    assert_eq!(current, Some(0));
    assert_eq!(entries(cx, &state), 6, "the folder still open");
}

/// K256 in a `Tree`, both directions: the key that opens a folder (Right,
/// right to left Left) goes from the open one to its first child, which is
/// then current and selected alone, and does nothing on the child; the other
/// goes back and then closes the folder, which the first opens again without
/// moving. Without the code the key on the open folder would do nothing.
#[gpui::test]
fn the_opening_key_goes_to_an_open_folders_first_child(base: &mut TestAppContext) {
    for (direction, [open, close]) in [
        (gpui_base::LayoutDirection::Ltr, ["right", "left"]),
        (gpui_base::LayoutDirection::Rtl, ["left", "right"]),
    ] {
        let mut app = base.clone();
        app.update(|cx| direction.set_global(cx));
        let (cx, state, selection) = tree_window(&mut app);
        click_entry(cx, 2, Modifiers::none());
        press(cx, close);
        assert_eq!(tree_ids(cx, &selection), ["a"], "{close} to the folder");
        for what in ["to the child", "nothing on the child"] {
            press(cx, open);
            assert_eq!(tree_ids(cx, &selection), ["a1"], "{open} {what}");
            assert_eq!(tree_current(cx, &selection), Some(1), "{open} {what}");
        }
        press(cx, close);
        press(cx, close);
        assert_eq!(entries(cx, &state), 3, "{close} closes the folder");
        press(cx, open);
        assert_eq!(entries(cx, &state), 6, "{open} opens it");
        assert_eq!(tree_current(cx, &selection), Some(0), "{open} opens it");
    }
}

/// K256 in a `Tree`, both directions: Control changes nothing of Left and
/// Right: they go to the folder, close it, open it and go to its first
/// child, each row reached selected alone. Without the code they would do
/// nothing, gpui-base binding the keys alone.
#[gpui::test]
fn control_changes_nothing_of_a_trees_left_and_right(base: &mut TestAppContext) {
    for (direction, [open, close]) in [
        (gpui_base::LayoutDirection::Ltr, ["ctrl-right", "ctrl-left"]),
        (gpui_base::LayoutDirection::Rtl, ["ctrl-left", "ctrl-right"]),
    ] {
        let mut app = base.clone();
        app.update(|cx| direction.set_global(cx));
        let (cx, state, selection) = tree_window(&mut app);
        click_entry(cx, 2, Modifiers::none());
        for (stroke, id, count) in [
            (close, "a", 6),
            (close, "a", 3),
            (open, "a", 6),
            (open, "a1", 6),
        ] {
            press(cx, stroke);
            assert_eq!(tree_ids(cx, &selection), [id], "{stroke}");
            assert_eq!(entries(cx, &state), count, "{stroke}");
        }
        assert_eq!(tree_current(cx, &selection), Some(1), "{open}");
    }
}

/// The tree's current row.
fn tree_current(cx: &mut VisualTestContext, selection: &Entity<TreeSelection>) -> Option<usize> {
    redraw(cx);
    cx.update(|_, cx| selection.read(cx).rows().current())
}

/// The tree's items replaced by roots "b" and "c" under a folder "a" of
/// `children`, open where `open`.
fn tree_items(
    cx: &mut VisualTestContext,
    state: &Entity<TreeState>,
    children: &[&'static str],
    open: bool,
) {
    let children = children.iter().map(|&id| TreeItem::new(id, id));
    let items = vec![
        TreeItem::new("a", "a").expanded(open).children(children),
        TreeItem::new("b", "b"),
        TreeItem::new("c", "c"),
    ];
    cx.update(|_, cx| state.update(cx, |tree, cx| tree.set_items(items, cx)));
    redraw(cx);
}

/// K1262, K1278 in a `Tree`: the current entry a2 removed from it, the one
/// above it is current, unselected, c still selected, and Shift+Down ranges
/// from there; the first row below its folder removed, the folder is; an
/// entry hidden by its folder closing leaves none current, and so do other
/// items altogether. Without the code a removed entry would leave none
/// either.
#[gpui::test]
fn a_trees_removed_entry_makes_the_one_above_current(base: &mut TestAppContext) {
    let (cx, state, selection) = tree_window(base);
    click_entry(cx, 5, Modifiers::none());
    click_entry(cx, 2, Modifiers::control());
    assert_eq!(tree_ids(cx, &selection), ["a2", "c"]);
    tree_items(cx, &state, &["a1", "a3"], true);
    assert_eq!(tree_current(cx, &selection), Some(1), "a1 current");
    assert_eq!(tree_ids(cx, &selection), ["c"], "c kept");
    tree_items(cx, &state, &["a3"], true);
    assert_eq!(tree_current(cx, &selection), Some(0), "the folder current");
    press(cx, "shift-down");
    assert_eq!(
        tree_ids(cx, &selection),
        ["a", "a3", "c"],
        "ranged from the folder, c beside it"
    );
    tree_items(cx, &state, &["a3"], false);
    assert_eq!(tree_current(cx, &selection), None, "a3 hidden");

    click_entry(cx, 1, Modifiers::none());
    assert_eq!(tree_current(cx, &selection), Some(1), "b");
    let others = vec![TreeItem::new("x", "x"), TreeItem::new("y", "y")];
    cx.update(|_, cx| state.update(cx, |tree, cx| tree.set_items(others, cx)));
    assert_eq!(tree_current(cx, &selection), None, "other items");
    assert!(tree_ids(cx, &selection).is_empty(), "nothing selected");
}

/// `ms` milliseconds on the test clock, and the frame after them.
fn wait_ms(cx: &mut VisualTestContext, ms: u64) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(ms));
    cx.run_until_parked();
    redraw(cx);
}

/// How far the list is scrolled.
fn list_down(cx: &mut VisualTestContext, state: &RowsState) -> f32 {
    use gpui_base::ScrollbarHandle as _;
    cx.update(|_, cx| -f32::from(state.read(cx).scroll_handle().offset().y))
}

/// The list scrolled by half a row, so that its first row is in view in
/// part, and a point on that row.
fn half_a_row(cx: &mut VisualTestContext, state: &RowsState) -> (f32, gpui::Point<Pixels>) {
    use gpui_base::ScrollbarHandle as _;
    let (first, second) = (bounds(cx, ROW_NAMES[0]), bounds(cx, ROW_NAMES[1]));
    let high = f32::from(second.top()) - f32::from(first.top());
    cx.update(|window, cx| {
        let handle = state.read(cx).scroll_handle();
        handle.set_offset(point(px(0.), px(-high / 2.)));
        window.refresh();
    });
    redraw(cx);
    let down = list_down(cx, state);
    assert!((down - high / 2.).abs() < 1., "precondition: row 0 is cut");
    let view = bounds(cx, VIEW);
    (down, point(view.center().x, view.top() + px(high / 4.)))
}

/// A press of `button` with `modifiers` at `at` and its release there.
fn pressed_at(
    cx: &mut VisualTestContext,
    at: gpui::Point<Pixels>,
    button: MouseButton,
    modifiers: Modifiers,
) {
    cx.simulate_mouse_down(at, button, modifiers);
    cx.simulate_mouse_up(at, button, modifiers);
    redraw(cx);
}

/// K348, K362 in a `List`: a press of any button, with Shift too, on the
/// part-shown first row makes it current and scrolls nothing; kde-breeze's
/// interval and 100 ms later, 500 ms, the row is scrolled whole, and not a
/// millisecond before.
#[gpui::test]
fn a_lists_pressed_row_is_shown_whole_after_the_wait(base: &mut TestAppContext) {
    for (button, modifiers) in [
        (MouseButton::Left, Modifiers::none()),
        (MouseButton::Right, Modifiers::none()),
        (MouseButton::Middle, Modifiers::none()),
        (MouseButton::Left, Modifiers::shift()),
    ] {
        let what = format!("{button:?}, {modifiers:?}");
        let mut app = base.clone();
        let (cx, state, _) = rows_window(&mut app, None);
        let (down, at) = half_a_row(cx, &state);
        pressed_at(cx, at, button, modifiers);
        assert_eq!(current(cx, &state), Some(0), "{what}");
        wait_ms(cx, 499);
        assert!((list_down(cx, &state) - down).abs() < 0.5, "{what}: 499 ms");
        wait_ms(cx, 1);
        assert!(list_down(cx, &state).abs() < 0.5, "{what}: 500 ms");
    }
}

/// K362, K363, K444, K504 in a `List`: a key the list does nothing with, a
/// modifier pressed alone, a scroll and a double click each end the wait;
/// Control let go of after a press with it and a press on a disabled row do
/// not.
#[gpui::test]
fn a_lists_wait_ends_as_kdes(base: &mut TestAppContext) {
    type Act = fn(&mut VisualTestContext, gpui::Point<Pixels>, f32);
    let acts: [(&str, Modifiers, Act, bool); 6] = [
        (
            "F5",
            Modifiers::none(),
            |cx, _, _| cx.simulate_keystrokes("f5"),
            true,
        ),
        (
            "Shift alone",
            Modifiers::none(),
            |cx, _, _| cx.simulate_modifiers_change(Modifiers::shift()),
            true,
        ),
        (
            "a scroll",
            Modifiers::none(),
            |cx, at, _| {
                cx.simulate_event(gpui::ScrollEvent {
                    position: at,
                    delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-20.))),
                    ..Default::default()
                });
            },
            true,
        ),
        (
            "a double click",
            Modifiers::none(),
            |cx, at, _| pressed_at(cx, at, MouseButton::Left, Modifiers::none()),
            true,
        ),
        (
            "Control let go of",
            Modifiers::control(),
            |cx, _, _| cx.simulate_modifiers_change(Modifiers::none()),
            false,
        ),
        (
            "a press on the disabled row 1",
            Modifiers::none(),
            |cx, at, high| {
                let under = point(at.x, at.y + px(high * 0.75));
                pressed_at(cx, under, MouseButton::Left, Modifiers::none());
            },
            false,
        ),
    ];
    for (what, modifiers, act, ends) in acts {
        let mut app = base.clone();
        let (cx, state, _) = rows_window(&mut app, Some(1));
        let (down, at) = half_a_row(cx, &state);
        pressed_at(cx, at, MouseButton::Left, modifiers);
        assert_eq!(current(cx, &state), Some(0), "{what}: precondition");
        act(cx, at, down * 2.);
        redraw(cx);
        wait_ms(cx, 600);
        let whole = list_down(cx, &state).abs() < 0.5;
        assert_eq!(whole, !ends, "{what}");
    }
}

/// K348, K363 in a `Tree`: the part-shown row pressed is scrolled whole 500
/// ms after the press, and not where a key came in between.
#[gpui::test]
fn a_trees_pressed_row_is_shown_whole_after_the_wait(base: &mut TestAppContext) {
    use gpui_base::ScrollbarHandle as _;
    for key in [None, Some("f5")] {
        let mut app = base.clone();
        let (cx, state, selection) = tree_window(&mut app);
        let (first, second) = (bounds(cx, TREE_NAMES[1]), bounds(cx, TREE_NAMES[2]));
        let high = f32::from(second.top()) - f32::from(first.top());
        let items: Vec<TreeItem> = (0..20)
            .map(|ix| TreeItem::new(format!("row-{ix}"), format!("row {ix}")))
            .collect();
        cx.update(|window, cx| {
            state.update(cx, |tree, cx| tree.set_items(items, cx));
            window.refresh();
        });
        redraw(cx);
        cx.update(|window, cx| {
            let handle = state.read(cx).scroll_handle();
            handle.set_offset(point(px(0.), px(-high / 2.)));
            window.refresh();
        });
        redraw(cx);
        let down = |cx: &mut VisualTestContext| {
            cx.update(|_, cx| -f32::from(state.read(cx).scroll_handle().offset().y))
        };
        assert!((down(cx) - high / 2.).abs() < 1., "precondition");
        let view = bounds(cx, VIEW);
        let at = point(view.center().x, view.top() + px(high / 4.));
        pressed_at(cx, at, MouseButton::Left, Modifiers::none());
        assert_eq!(tree_current(cx, &selection), Some(0));
        wait_ms(cx, 499);
        assert!(down(cx) > 1., "{key:?}: 499 ms");
        if let Some(key) = key {
            cx.simulate_keystrokes(key);
        }
        wait_ms(cx, 1);
        assert_eq!(down(cx) < 0.5, key.is_none(), "{key:?}: 500 ms");
    }
}

/// A right press on a tree's row chooses it and opens the menu round the
/// tree, which takes the focus. Without the row handing the press on none
/// opens: component's tree stops it there.
#[gpui::test]
fn a_right_press_on_a_trees_row_opens_the_menu_round_it(base: &mut TestAppContext) {
    let (cx, state, selection) = tree_window_with(base, Rc::default(), true);
    let at = centre(bounds(cx, TREE_NAMES[1]));
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    super::menu::faded_in(cx);
    assert!(
        cx.debug_bounds("native-menu-panel-0").is_some(),
        "the right press opened no menu"
    );
    assert_eq!(tree_current(cx, &selection), Some(1), "the pressed row");
    let focused = cx
        .update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window));
    assert!(!focused, "the menu took the focus");
}

/// K1218 and K1220 in a `Tree`: the Menu key opens at the centre of the
/// current entry's cell, which starts after its arrow's column, 20 for each
/// level (K1305), the tree shorter than its view; with no current entry at
/// the view's middle. Without the code no menu is told, and with the theme's
/// columns left out it would open 10 and 20 before.
#[gpui::test]
fn the_menu_key_opens_at_a_trees_current_cell(base: &mut TestAppContext) {
    let menus: Rc<RefCell<Vec<KeyMenuPlace>>> = Rc::default();
    let (cx, _, selection) = tree_window_with(base, menus.clone(), false);
    let last = || menus.borrow().last().copied().expect("a menu");
    let view = bounds(cx, VIEW);
    let (first, second) = (bounds(cx, TREE_NAMES[0]), bounds(cx, TREE_NAMES[1]));
    let pitch = f32::from(second.top() - first.top());
    click_entry(cx, 5, Modifiers::none());
    press(cx, "menu");
    let top_level = last();
    assert_eq!(top_level.item, Some((5, 0)));
    // From 20 to 299: (20 + 299) / 2, truncated.
    assert_eq!(top_level.at.x, view.left() + px(159.), "past one column");
    click_entry(cx, 1, Modifiers::none());
    press(cx, "menu");
    let child = last();
    assert_eq!(child.item, Some((1, 0)));
    // From 40 to 299: (40 + 299) / 2, truncated.
    assert_eq!(child.at.x, view.left() + px(169.), "past two");
    let down = f32::from(top_level.at.y - child.at.y);
    assert!((down - 4. * pitch).abs() <= 1., "four rows apart: {down}");
    let shift = f32::from(child.at.y - centre(second).y).abs();
    assert!(shift <= 1.5, "{child:?} not at row 1's centre");

    cx.update(|_, cx| {
        selection.update(cx, |selection, cx| {
            selection.rows_mut().replaced();
            cx.notify();
        });
    });
    redraw(cx);
    press(cx, "menu");
    let none = last();
    assert_eq!(none.item, None);
    let middle = gpui::point(view.left() + px(150.), view.top() + px(99.));
    assert_eq!(none.at, middle, "the view's middle");
}
