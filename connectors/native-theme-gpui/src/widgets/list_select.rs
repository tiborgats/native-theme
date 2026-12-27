//! [`RowSelection`]: the current row and the selected rows of a list or a
//! tree, kept as a Qt item view keeps them under its selection mode
//! (kde-more.md K1172, K1173, K1258 to K1279, the rules of
//! [`ItemSelection`] and [`CurrentItem`]); [`SelectingList`], a
//! gpui-component `List` whose delegate keeps one ([`ListSelection`]), its
//! rows [`SelectRow`]s; and [`SelectingTree`], a gpui-component `Tree` whose
//! rows a [`TreeSelection`] keeps, by item as its folders open and close.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement as _, RenderOnce,
    ScrollStrategy, SharedString, Styled as _, WeakEntity, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_base::ScrollbarHandle;
use gpui_component::list::{ListDelegate, ListItem, ListState};
use gpui_component::tree::{Tree, TreeEntry, TreeState};
use gpui_component::{IndexPath, Selectable};
use native_theme::ListInteraction;

use super::{
    CurrentAct, CurrentItem, CurrentKey, CurrentView, ItemSelection, ListRow, SelectMove,
    SelectPress, SelectionMode, SelectionUnit, ThemeSource,
};

/// What a key did to a [`RowSelection`] ([`RowSelection::key`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKeyAct {
    /// The view took the key; the current row stayed where it was.
    Stayed,
    /// The current row moved to this row, which the view shows.
    Moved(usize),
}

/// The current row and the selected rows of a list or a tree that may
/// select several, as a Qt list or tree view keeps them under its selection
/// mode, selecting rows (`SelectRows`), under KDE (Qt 6.12.1, Breeze 6.8.4;
/// kde-more.md K1172, K1173, K1258 to K1279, probes Q63, Q77 and Q78, a
/// `QListWidget` and a `QTreeWidget` beside the table, scale 1): the current
/// row as [`CurrentItem`] keeps it, the selection, its anchor and the rows
/// kept beside a Shift range as [`ItemSelection`] keeps them, all by item,
/// so rows inserted, removed, reordered or, in a tree, shown and hidden move
/// them with their items.
///
/// Its view tells it the keys ([`RowSelection::key`], Ctrl+A
/// [`RowSelection::all`]), the presses ([`RowSelection::pressed`],
/// [`RowSelection::released`]) and how the rows changed; [`SelectingList`]
/// and [`SelectingTree`] do so for gpui-component's `List` and `Tree`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowSelection {
    current: CurrentItem,
    selection: ItemSelection,
    /// Whether the view had the focus in the active window when it was last
    /// drawn ([`RowSelection::seen`]).
    focused: bool,
}

impl Default for RowSelection {
    /// [`SelectionMode::Single`], nothing current nor selected: a Qt item
    /// view's defaults.
    fn default() -> Self {
        Self::new(SelectionMode::Single)
    }
}

impl RowSelection {
    /// Nothing current nor selected, selecting rows in `mode`.
    #[must_use]
    pub fn new(mode: SelectionMode) -> Self {
        Self {
            current: CurrentItem::default(),
            selection: ItemSelection::new(mode, SelectionUnit::Rows),
            focused: false,
        }
    }

    /// The selection mode.
    #[must_use]
    pub fn mode(&self) -> SelectionMode {
        self.selection.mode()
    }

    /// The current row, where one is.
    #[must_use]
    pub fn current(&self) -> Option<usize> {
        self.current.get().map(|(row, _)| row)
    }

    /// Whether `row` is the current row.
    #[must_use]
    pub fn is_current(&self, row: usize) -> bool {
        self.current.is(row, 0)
    }

    /// The selection, by rows (`(row, 0)` units).
    #[must_use]
    pub fn selection(&self) -> &ItemSelection {
        &self.selection
    }

    /// The selected rows in order.
    #[must_use]
    pub fn rows(&self) -> Vec<usize> {
        self.selection.rows()
    }

    /// Whether `row` is selected.
    #[must_use]
    pub fn is_selected(&self, row: usize) -> bool {
        self.selection.is_selected(row, 0)
    }

    /// Whether the view had the focus in the active window when it was last
    /// drawn, which rings its current row (kde-more.md K267).
    #[must_use]
    pub fn view_focused(&self) -> bool {
        self.focused
    }

    /// The selection changed by the application, `change` given it
    /// ([`ItemSelection::select_alone`], [`ItemSelection::clear`]); the
    /// current row stays.
    pub fn set_selection(&mut self, change: impl FnOnce(&mut ItemSelection)) {
        change(&mut self.selection);
    }

    /// The view drawn, `focused` whether it has the focus in the active
    /// window, with `rows` rows of which `disabled` says which are disabled:
    /// with the focus and no current row the first enabled one is current,
    /// unselected ([`CurrentItem::seen_skipping`]).
    pub fn seen(&mut self, focused: bool, rows: usize, disabled: &dyn Fn(usize) -> bool) {
        self.focused = focused;
        self.current.seen_skipping(focused, rows, disabled);
    }

    /// `key` pressed in a view of `rows` rows, `page` of them in view
    /// whole, of which `disabled` says which are disabled, with Shift where
    /// `shift`: the current row moves as [`CurrentItem::key_skipping`]
    /// moves it, and the selection follows the move as
    /// [`ItemSelection::moved`] says, a key with Control (the arrows, Home,
    /// End and the page keys, Ctrl+Shift+Home and Ctrl+Shift+End too,
    /// kde-more.md K1274, K1275) as a Control move; Space and Control with
    /// Space change the selection on an enabled current row as
    /// [`ItemSelection::space`] says, and nothing with no current row or a
    /// disabled one (K275 (5), K1260, K1273). Control with the page keys
    /// under the modes selecting several is not measured: as a Control move.
    pub fn key(
        &mut self,
        key: CurrentKey,
        shift: bool,
        (rows, page): (usize, usize),
        disabled: &dyn Fn(usize) -> bool,
    ) -> RowKeyAct {
        let space = match key {
            CurrentKey::Space => Some(false),
            CurrentKey::ControlSpace => Some(true),
            _ => None,
        };
        if let Some(control) = space {
            let at = self
                .current
                .get()
                .filter(|&(row, _)| row < rows && !disabled(row));
            if let Some(at) = at {
                self.selection.space(at, control, disabled);
            }
            return RowKeyAct::Stayed;
        }
        let view = CurrentView {
            rows,
            columns: 1,
            table: false,
            page: page.max(1),
            right_to_left: false,
            selected: false,
            whole_rows: false,
        };
        let before = self.current.get();
        let act = self.current.key_skipping(key, view, disabled);
        let (CurrentAct::Select(row, col) | CurrentAct::MovedUnselect(row, col)) = act else {
            return RowKeyAct::Stayed;
        };
        let how = match key {
            CurrentKey::ControlUp
            | CurrentKey::ControlDown
            | CurrentKey::ControlLeft
            | CurrentKey::ControlRight
            | CurrentKey::ControlHome
            | CurrentKey::ControlEnd
            | CurrentKey::ControlPageUp
            | CurrentKey::ControlPageDown => SelectMove::Control,
            _ if shift => SelectMove::Shift,
            _ => SelectMove::Plain,
        };
        self.selection.moved(before, (row, col), how, disabled);
        RowKeyAct::Moved(row)
    }

    /// Ctrl+A in a view of `rows` rows ([`ItemSelection::all`]): whether the
    /// view took the key.
    pub fn all(&mut self, rows: usize, disabled: &dyn Fn(usize) -> bool) -> bool {
        self.selection.all(rows, 1, disabled)
    }

    /// A press anywhere in the view, of any button, before a row takes it
    /// ([`CurrentItem::pressed`]): with no current row, none is made current
    /// until the focus leaves, unless the press lands on an enabled row.
    pub fn pressed_anywhere(&mut self) {
        self.current.pressed();
    }

    /// A press `press` on the enabled row `row`: it is current, and the
    /// selection follows the press as [`ItemSelection::pressed`] says, a
    /// Shift press with neither an anchor nor a current row ranging from
    /// `first`, the first row in view (kde-more.md K1266). A press on a
    /// disabled row changes neither (K274 (6), K276 (3)).
    pub fn pressed(
        &mut self,
        row: usize,
        press: SelectPress,
        first: Option<usize>,
        disabled: &dyn Fn(usize) -> bool,
    ) {
        if disabled(row) {
            return;
        }
        let before = self.current.get();
        self.current.chosen(row, 0);
        let corner = move || first.map(|first| (first, 0));
        self.selection
            .pressed((row, 0), press, before, &corner, disabled);
    }

    /// A release of `button` over `row` ([`ItemSelection::released`]).
    pub fn released(&mut self, row: usize, button: MouseButton) {
        self.selection.released((row, 0), button);
    }

    /// `count` rows were inserted at `row`: the current row and the
    /// selection move down with their items.
    pub fn inserted(&mut self, row: usize, count: usize) {
        self.current.inserted(row, count);
        self.selection.inserted(row, count);
    }

    /// `count` rows were removed from `row` on, leaving `rows`, of which
    /// `disabled` says which are disabled: the removed rows leave the
    /// selection, the anchor and the rows kept beside a Shift range, the
    /// others move up with their items. The current row removed, under
    /// `Extended`, `Multi` and `Contiguous` the row above the removed ones
    /// is current, the selection kept and the anchor there (kde-more.md
    /// K1278), where it is disabled or none is above the row
    /// [`CurrentItem::removed_skipping`] chooses; under `Single` that row is
    /// current and selected alone (K275 (7)); under `NoSelection` it is
    /// current alone. The row made current, which the view shows; `None`
    /// where the current row stayed.
    pub fn removed(
        &mut self,
        row: usize,
        count: usize,
        rows: usize,
        disabled: &dyn Fn(usize) -> bool,
    ) -> Option<usize> {
        let act = self.current.removed_skipping(row, count, rows, disabled);
        self.selection.removed(row, count);
        let CurrentAct::Select(next, _) = act else {
            return None;
        };
        let mode = self.selection.mode();
        let now = match mode {
            SelectionMode::Extended | SelectionMode::Multi | SelectionMode::Contiguous => row
                .checked_sub(1)
                .filter(|&above| !disabled(above))
                .unwrap_or(next),
            _ => next,
        };
        self.current.chosen(now, 0);
        match mode {
            SelectionMode::NoSelection => {}
            SelectionMode::Single => self.selection.select_alone((now, 0)),
            _ => self.selection.current_removed(Some((now, 0))),
        }
        Some(now)
    }

    /// The rows were reordered: `to` holds each row's new place at its old
    /// one; the current row and the selection move with their items
    /// (kde-more.md K289).
    pub fn reordered(&mut self, to: &[usize]) {
        self.current.reordered(to);
        self.selection.reordered(to);
    }

    /// The rows were replaced: nothing is current nor selected, and no row
    /// is made current until a key or the focus coming back (kde-more.md
    /// K273 (5)).
    pub fn replaced(&mut self) {
        self.current.replaced();
        self.selection.replaced();
    }

    /// The rows moved as `moved` maps them, by item: the current row and
    /// the selection follow their items ([`ItemSelection::remapped`]); a
    /// current row `moved` gives none for leaves none current, and none is
    /// made current until a key or the focus coming back, as gpui-base's
    /// tree leaves none selected where a closed folder hides its selected
    /// entry (what Qt makes current there is not measured).
    pub fn remapped(&mut self, moved: impl Fn(usize) -> Option<usize>) {
        if let Some(row) = self.current() {
            match moved(row) {
                Some(now) => self.current.chosen(now, 0),
                None => self.current.replaced(),
            }
        }
        self.selection.remapped(&moved);
    }
}

/// Whether the installed theme states Qt's item views (`list.interaction`
/// `QtItemView`), under which a [`SelectingList`] and a [`SelectingTree`]
/// keep their selection themselves.
fn qt_view(cx: &App) -> bool {
    ThemeSource::of(cx)
        .is_some_and(|ThemeSource::Next(r)| r.list.interaction == Some(ListInteraction::QtItemView))
}

/// How many of a view's `rows` rows, as high as each other, its scroll
/// `handle` shows whole, at least one, and which row lies at its top edge:
/// the rows' height read from the content's, which the view's own padding
/// adds to (not handled).
fn in_view(handle: &impl ScrollbarHandle, rows: usize) -> (usize, Option<usize>) {
    let content = f64::from(f32::from(handle.content_size().height));
    let view = f64::from(f32::from(handle.viewport_bounds().size.height));
    let count = rows as f64;
    if !(content > 0. && count > 0. && view.is_finite()) {
        return (1, (rows > 0).then_some(0));
    }
    let high = content / count;
    // A thousandth of a row: the sizes are `f32` pixels, so a view as high
    // as its rows may come out a rounding short of them.
    let whole = (view / high + 1e-3).floor().clamp(1., count);
    let down = -f64::from(f32::from(handle.offset().y));
    let first = (down / high + 1e-3).floor().clamp(0., count - 1.);
    (whole as usize, Some(first as usize))
}

/// The key of a list's or a tree's that `event` is, and whether Shift is
/// held: the moving keys, Space, and in a `list` Left and Right, each with
/// Control too; Home and End with Control and Shift as with Control alone
/// (kde-more.md K1275). `None` for another key, and for Alt with any.
fn stroke_key(event: &KeyDownEvent, list: bool, cx: &App) -> Option<(CurrentKey, bool)> {
    let stroke = &event.keystroke;
    let m = stroke.modifiers;
    if m.alt {
        return None;
    }
    let control = m.secondary(cx);
    let shift = m.shift;
    let key = match (stroke.key.as_str(), control) {
        ("up", false) => CurrentKey::Up,
        ("down", false) => CurrentKey::Down,
        ("home", false) => CurrentKey::Home,
        ("end", false) => CurrentKey::End,
        ("pageup", false) => CurrentKey::PageUp,
        ("pagedown", false) => CurrentKey::PageDown,
        ("home", true) => CurrentKey::ControlHome,
        ("end", true) => CurrentKey::ControlEnd,
        ("space", false) if !shift => CurrentKey::Space,
        ("space", true) if !shift => CurrentKey::ControlSpace,
        ("up", true) if !shift => CurrentKey::ControlUp,
        ("down", true) if !shift => CurrentKey::ControlDown,
        ("pageup", true) if !shift => CurrentKey::ControlPageUp,
        ("pagedown", true) if !shift => CurrentKey::ControlPageDown,
        ("left", false) if list && !shift => CurrentKey::Left,
        ("right", false) if list && !shift => CurrentKey::Right,
        ("left", true) if list && !shift => CurrentKey::ControlLeft,
        ("right", true) if list && !shift => CurrentKey::ControlRight,
        _ => return None,
    };
    Some((key, shift))
}

/// Whether `event` is Ctrl+A (the platform's secondary modifier and A).
fn is_select_all(event: &KeyDownEvent, cx: &App) -> bool {
    let m = event.keystroke.modifiers;
    event.keystroke.key == "a" && m.secondary(cx) && !m.shift && !m.alt
}

/// The press `event` as [`RowSelection::pressed`] takes it.
fn press_of(event: &MouseDownEvent, cx: &App) -> SelectPress {
    SelectPress {
        button: event.button,
        shift: event.modifiers.shift,
        control: event.modifiers.secondary(cx),
    }
}

/// Each row's being disabled, by index, for [`RowSelection`]'s methods.
fn off(disabled: &[bool]) -> impl Fn(usize) -> bool + '_ {
    move |row| disabled.get(row).copied().unwrap_or(false)
}

// ---------------------------------------------------------------------------
// gpui-component's List
// ---------------------------------------------------------------------------

/// A gpui-component `ListDelegate` that keeps a [`RowSelection`], whose
/// list a [`SelectingList`] holds and whose rows are [`SelectRow`]s. Its
/// first section's rows are the rows; a list of several sections is not
/// handled.
#[allow(unused_variables)]
pub trait ListSelection: ListDelegate {
    /// The list's current row and selection.
    fn row_selection(&self) -> &RowSelection;

    /// The same, to change.
    fn row_selection_mut(&mut self) -> &mut RowSelection;

    /// The selection changed to `selection`, by a key, a press or Ctrl+A.
    fn selection_changed(
        &mut self,
        selection: &ItemSelection,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
    }
}

/// What a press on a [`SelectRow`] tells its list.
type RowPress = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

/// What a release over a [`SelectRow`] tells its list.
type RowRelease = Rc<dyn Fn(&MouseUpEvent, &mut Window, &mut App)>;

/// Each of `list`'s rows' being disabled (`ListDelegate::is_item_disabled`),
/// its first section's.
fn list_disabled<D: ListSelection>(list: &ListState<D>, cx: &App) -> Vec<bool> {
    let delegate = list.delegate();
    (0..delegate.items_count(0, cx))
        .map(|row| delegate.is_item_disabled(IndexPath::default().row(row), cx))
        .collect()
}

/// `change` made to `list`'s [`RowSelection`], given the rows' being
/// disabled, how many are in view whole and which is at the view's top;
/// then the List's own selected item set to the current row, which Enter
/// confirms (`ListDelegate::confirm`), the delegate told where the
/// selection changed ([`ListSelection::selection_changed`]), and the list
/// redrawn.
fn change_list<D: ListSelection, T>(
    list: &mut ListState<D>,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
    change: impl FnOnce(&mut RowSelection, &[bool], (usize, Option<usize>)) -> T,
) -> T {
    let disabled = list_disabled(list, cx);
    let view = in_view(list.scroll_handle(), disabled.len());
    let before = list.delegate().row_selection().clone();
    let out = change(list.delegate_mut().row_selection_mut(), &disabled, view);
    let now = list.delegate().row_selection().clone();
    if now.current() != before.current() {
        let ix = now.current().map(|row| IndexPath::default().row(row));
        list.set_selected_index(ix, window, cx);
    }
    if !now.selection().units().eq(before.selection().units()) {
        list.delegate_mut()
            .selection_changed(now.selection(), window, cx);
    }
    cx.notify();
    out
}

/// `key` in `list`, with Shift where `shift` ([`RowSelection::key`]): a
/// row the current row moved to is scrolled into view, the least that
/// shows it.
fn list_key<D: ListSelection>(
    list: &mut ListState<D>,
    key: CurrentKey,
    shift: bool,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) {
    let act = change_list(list, window, cx, |rows, disabled, (page, _)| {
        rows.key(key, shift, (disabled.len(), page), &off(disabled))
    });
    if let RowKeyAct::Moved(row) = act {
        let ix = IndexPath::default().row(row);
        list.scroll_to_item(ix, ScrollStrategy::Nearest, window, cx);
    }
}

/// Ctrl+A in `list` ([`RowSelection::all`]): whether it took the key.
fn list_all<D: ListSelection>(
    list: &mut ListState<D>,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) -> bool {
    change_list(list, window, cx, |rows, disabled, _| {
        rows.all(disabled.len(), &off(disabled))
    })
}

/// A press `event` on `list`'s row `row`: the list takes the focus, and
/// an enabled row the press ([`RowSelection::pressed`]).
fn list_pressed<D: ListSelection>(
    list: &mut ListState<D>,
    row: usize,
    event: &MouseDownEvent,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) {
    let press = press_of(event, cx);
    list.focus(window, cx);
    change_list(list, window, cx, |rows, disabled, (_, first)| {
        rows.pressed(row, press, first, &off(disabled));
    });
}

/// A release of `button` over `list`'s row `row`.
fn list_released<D: ListSelection>(
    list: &mut ListState<D>,
    row: usize,
    button: MouseButton,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) {
    change_list(list, window, cx, |rows, _, _| rows.released(row, button));
}

/// A row of a [`ListSelection`]'s list: a [`ListRow`] drawn selected,
/// current and disabled as its delegate's [`RowSelection`] says, whatever
/// the List marks it (`Selectable`), under a theme stating Qt's item views
/// (`list.interaction` `QtItemView`); a press on it and a release over it
/// go to that selection. Under another theme it is the [`ListRow`] the List
/// marks, its presses the List's.
#[derive(IntoElement)]
pub struct SelectRow {
    row: ListRow,
    /// Whether the delegate's selection draws it, the List's marks left
    /// out.
    owned: bool,
    press: Option<RowPress>,
    release: Option<RowRelease>,
}

impl SelectRow {
    /// `row`, the delegate's row `ix`, for `ListDelegate::render_item`:
    /// selected where `delegate`'s [`RowSelection`] selects it (never a
    /// disabled one, `ListDelegate::is_item_disabled`), ringed as current
    /// while the list has the focus, drawn as its view has the focus or not,
    /// and disabled where the delegate says.
    pub fn new<D: ListSelection>(
        delegate: &D,
        ix: IndexPath,
        row: ListRow,
        cx: &mut Context<ListState<D>>,
    ) -> Self {
        if !qt_view(cx) {
            return Self {
                row,
                owned: false,
                press: None,
                release: None,
            };
        }
        let at = ix.row;
        let rows = delegate.row_selection();
        let disabled = delegate.is_item_disabled(ix, cx);
        let focused = rows.view_focused();
        let picked = |row: Option<usize>| row.is_some_and(|row| rows.is_selected(row));
        let row = row
            .selected(!disabled && rows.is_selected(at))
            .selected_neighbors(picked(at.checked_sub(1)), picked(at.checked_add(1)))
            .current(focused && rows.is_current(at))
            .view_focused(focused)
            .disabled(disabled);
        let (pressed, released) = (cx.entity().downgrade(), cx.entity().downgrade());
        let press: RowPress = Rc::new(
            move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                let _ = pressed.update(cx, |list, cx| list_pressed(list, at, event, window, cx));
            },
        );
        let release: RowRelease = Rc::new(
            move |event: &MouseUpEvent, window: &mut Window, cx: &mut App| {
                let _ = released.update(cx, |list, cx| {
                    list_released(list, at, event.button, window, cx);
                });
            },
        );
        Self {
            row,
            owned: true,
            press: Some(press),
            release: Some(release),
        }
    }
}

impl Selectable for SelectRow {
    fn selected(mut self, selected: bool) -> Self {
        if !self.owned {
            self.row = self.row.selected(selected);
        }
        self
    }

    fn is_selected(&self) -> bool {
        self.row.is_selected()
    }

    fn secondary_selected(mut self, selected: bool) -> Self {
        if !self.owned {
            self.row = self.row.secondary_selected(selected);
        }
        self
    }

    fn selected_neighbors(mut self, previous: bool, next: bool) -> Self {
        if !self.owned {
            self.row = self.row.selected_neighbors(previous, next);
        }
        self
    }
}

impl RenderOnce for SelectRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            row,
            press,
            release,
            ..
        } = self;
        div()
            .w_full()
            .when_some(press, |this, press| {
                this.on_any_mouse_down(move |event, window, cx| press(event, window, cx))
            })
            .when_some(release, |this, release| {
                this.capture_any_mouse_up(move |event, window, cx| release(event, window, cx))
            })
            .child(row)
    }
}

/// A gpui-component `List` over a [`ListSelection`] delegate that selects
/// as a Qt list view under its selection mode, where the theme states Qt's
/// item views (`list.interaction` `QtItemView`; kde-more.md K1172, K1173,
/// K1258 to K1279): the delegate's [`RowSelection`] keeps the current row
/// and the selection, and the List's own selected item follows the current
/// row, which Enter confirms. Up, Down, Home, End, Page Up and Page Down
/// move the current row, with Shift the range from the anchor, with Control
/// the current row alone; Left and Right make the first enabled row current
/// where none is; Space and Control with Space select or turn over the
/// current row; Ctrl+A selects every enabled row; a press on an enabled row
/// makes it current and selects as [`RowSelection::pressed`] says, a press
/// anywhere else keeps the current row ([`RowSelection::pressed_anywhere`]);
/// the view taking the focus with none current makes the first enabled row
/// current, unselected. A key the current row moves by scrolls the least
/// that shows it; a press scrolls nothing, and KDE's wait after a press
/// before the current row is shown (kde-more.md K348) is not kept. The
/// Menu key is not handled here. Under another theme, `list` as it is, the
/// List selecting as it does.
pub struct SelectingList<D: ListSelection> {
    state: Entity<ListState<D>>,
    list: AnyElement,
}

impl<D: ListSelection> SelectingList<D> {
    /// `list`, the element drawing the List over `state` (`List::new`,
    /// with whatever round it).
    pub fn new(state: &Entity<ListState<D>>, list: impl IntoElement) -> Self {
        Self {
            state: state.clone(),
            list: list.into_any_element(),
        }
    }
}

impl<D: ListSelection> RenderOnce for SelectingList<D> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui_base::actions::{ExtendSelectionDown, ExtendSelectionUp, SelectDown, SelectUp};
        use gpui_component::input::SelectAll;
        let Self { state, list } = self;
        if !qt_view(cx) {
            return div().size_full().child(list);
        }
        let focus = state.read(cx).focus_handle(cx);
        let focused = window.is_window_active() && focus.contains_focused(window, cx);
        state.update(cx, |list, cx| {
            let disabled = list_disabled(list, cx);
            let before = list.delegate().row_selection().current();
            list.delegate_mut()
                .row_selection_mut()
                .seen(focused, disabled.len(), &off(&disabled));
            let now = list.delegate().row_selection().current();
            if now != before {
                let ix = now.map(|row| IndexPath::default().row(row));
                list.set_selected_index(ix, window, cx);
            }
        });
        let keyed = |key: CurrentKey, shift: bool| {
            let (list, focus) = (state.downgrade(), focus.clone());
            move |window: &mut Window, cx: &mut App| {
                if !focus.contains_focused(window, cx) {
                    return;
                }
                let _ = list.update(cx, |list, cx| list_key(list, key, shift, window, cx));
                cx.stop_propagation();
            }
        };
        let (up, down) = (keyed(CurrentKey::Up, false), keyed(CurrentKey::Down, false));
        let (shift_up, shift_down) = (keyed(CurrentKey::Up, true), keyed(CurrentKey::Down, true));
        let (all_list, all_focus) = (state.downgrade(), focus.clone());
        let all = move |window: &mut Window, cx: &mut App| {
            if !all_focus.contains_focused(window, cx) {
                return;
            }
            let taken = all_list
                .update(cx, |list, cx| list_all(list, window, cx))
                .unwrap_or(false);
            if taken {
                cx.stop_propagation();
            }
        };
        let all_key = all.clone();
        let (typed, typed_focus) = (state.downgrade(), focus.clone());
        let pressed = state.downgrade();
        div()
            .size_full()
            .capture_any_mouse_down(move |_: &MouseDownEvent, _, cx| {
                let _ = pressed.update(cx, |list, _| {
                    list.delegate_mut().row_selection_mut().pressed_anywhere();
                });
            })
            .capture_action(move |_: &SelectUp, window, cx| up(window, cx))
            .capture_action(move |_: &SelectDown, window, cx| down(window, cx))
            .capture_action(move |_: &ExtendSelectionUp, window, cx| shift_up(window, cx))
            .capture_action(move |_: &ExtendSelectionDown, window, cx| shift_down(window, cx))
            .capture_action(move |_: &SelectAll, window, cx| all(window, cx))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if !typed_focus.contains_focused(window, cx) {
                    return;
                }
                if is_select_all(event, cx) {
                    all_key(window, cx);
                    return;
                }
                let Some((key, shift)) = stroke_key(event, true, cx) else {
                    return;
                };
                let _ = typed.update(cx, |list, cx| list_key(list, key, shift, window, cx));
                cx.stop_propagation();
            })
            .child(list)
    }
}

// As the crate's `into_element!` writes it, for a generic widget.
impl<D: ListSelection> IntoElement for SelectingList<D> {
    type Element = gpui::ViewElement<Self>;

    #[track_caller]
    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

// ---------------------------------------------------------------------------
// gpui-component's Tree
// ---------------------------------------------------------------------------

/// The current row and the selection of a gpui-component `Tree` that a
/// [`SelectingTree`] draws, kept by the entries' ids: a folder opened or
/// closed moves them with their items, and an entry a closed folder hides
/// leaves them ([`RowSelection::remapped`]). It is notified at each change
/// of either.
pub struct TreeSelection {
    rows: RowSelection,
    /// The tree's entries' ids, in their order, when it was last drawn.
    ids: Vec<SharedString>,
}

impl TreeSelection {
    /// Nothing current nor selected, selecting rows in `mode`.
    #[must_use]
    pub fn new(mode: SelectionMode) -> Self {
        Self {
            rows: RowSelection::new(mode),
            ids: Vec::new(),
        }
    }

    /// The current row and the selection, by the tree's visible rows.
    #[must_use]
    pub fn rows(&self) -> &RowSelection {
        &self.rows
    }

    /// The same, to change; the caller notifies.
    pub fn rows_mut(&mut self) -> &mut RowSelection {
        &mut self.rows
    }

    /// The ids of the entries the selection holds, in the rows' order.
    #[must_use]
    pub fn selected_ids(&self) -> Vec<SharedString> {
        self.rows
            .rows()
            .into_iter()
            .filter_map(|row| self.ids.get(row).cloned())
            .collect()
    }

    /// The tree's entries are now `ids`: the current row and the selection
    /// follow their items by id.
    fn follow(&mut self, ids: Vec<SharedString>) {
        if ids == self.ids {
            return;
        }
        let map: Vec<Option<usize>> = {
            let at: HashMap<&SharedString, usize> =
                ids.iter().enumerate().map(|(row, id)| (id, row)).collect();
            self.ids.iter().map(|id| at.get(id).copied()).collect()
        };
        self.rows.remapped(|row| map.get(row).copied().flatten());
        self.ids = ids;
    }
}

/// `tree`'s entries' ids and each one's being disabled, in their order.
fn tree_rows(tree: &TreeState) -> (Vec<SharedString>, Vec<bool>) {
    (0..)
        .map_while(|row| tree.entry(row))
        .map(|entry| (entry.item().id.clone(), entry.is_disabled()))
        .unzip()
}

/// `change` made to `selection`'s rows, given `tree`'s rows' being
/// disabled, how many are in view whole and which is at the view's top;
/// then the tree's own selected entry set to the current row, which its
/// Enter, Left and Right act on, and `selection` notified where it changed.
fn change_tree<T>(
    selection: &Entity<TreeSelection>,
    tree: &Entity<TreeState>,
    cx: &mut App,
    change: impl FnOnce(&mut RowSelection, &[bool], (usize, Option<usize>)) -> T,
) -> T {
    let (ids, disabled) = tree_rows(tree.read(cx));
    let view = in_view(tree.read(cx).scroll_handle(), disabled.len());
    let (out, current) = selection.update(cx, |selection, cx| {
        let before = selection.rows.clone();
        selection.follow(ids);
        let out = change(&mut selection.rows, &disabled, view);
        if selection.rows != before {
            cx.notify();
        }
        (out, selection.rows.current())
    });
    tree.update(cx, |tree, cx| {
        if tree.selected_index() != current {
            tree.set_selected_index(current, cx);
        }
    });
    out
}

/// A gpui-component `Tree` over `state` that selects as a Qt tree view
/// under its selection mode, where the theme states Qt's item views
/// (`list.interaction` `QtItemView`; kde-more.md K1172, K1173, K1258 to
/// K1279): its [`TreeSelection`] keeps the current row and the selection by
/// the visible rows, following their items by id as folders open and
/// close; the tree's own selected entry follows the current row, which its
/// Enter, Left and Right open and close (gpui-base's, kept). Up, Down,
/// Home, End, Page Up and Page Down, Space, Ctrl+A and the presses as a
/// [`SelectingList`]'s; a plain click on a folder still opens or closes it,
/// as gpui-base's tree does (KDE's not measured). Each row is the
/// [`ListRow`] `row` gives, drawn selected, current and disabled as the
/// selection and the entry say. The Menu key is not handled here. Under
/// another theme the tree as gpui-component's, each row marked as it marks
/// it.
#[derive(IntoElement)]
pub struct SelectingTree {
    state: Entity<TreeState>,
    selection: Entity<TreeSelection>,
    row: Rc<dyn Fn(usize, &TreeEntry, &mut Window, &mut App) -> ListRow>,
}

impl SelectingTree {
    /// The tree over `state`, its selection kept in `selection`, its row
    /// `ix` for the entry `entry` the [`ListRow`] `row` gives.
    pub fn new(
        state: &Entity<TreeState>,
        selection: &Entity<TreeSelection>,
        row: impl Fn(usize, &TreeEntry, &mut Window, &mut App) -> ListRow + 'static,
    ) -> Self {
        Self {
            state: state.clone(),
            selection: selection.clone(),
            row: Rc::new(row),
        }
    }
}

/// A key `key` with Shift where `shift`, in the tree over `tree` whose
/// selection `selection` keeps: a row the current row moved to is scrolled
/// into view, the least that shows it.
fn tree_key(
    selection: &WeakEntity<TreeSelection>,
    tree: &WeakEntity<TreeState>,
    key: CurrentKey,
    shift: bool,
    cx: &mut App,
) {
    let (Some(selection), Some(tree)) = (selection.upgrade(), tree.upgrade()) else {
        return;
    };
    let act = change_tree(&selection, &tree, cx, |rows, disabled, (page, _)| {
        rows.key(key, shift, (disabled.len(), page), &off(disabled))
    });
    if let RowKeyAct::Moved(row) = act {
        tree.update(cx, |tree, cx| {
            tree.scroll_to_item(row, ScrollStrategy::Nearest);
            cx.notify();
        });
    }
}

/// Ctrl+A in the tree: whether it took the key.
fn tree_all(
    selection: &WeakEntity<TreeSelection>,
    tree: &WeakEntity<TreeState>,
    cx: &mut App,
) -> bool {
    let (Some(selection), Some(tree)) = (selection.upgrade(), tree.upgrade()) else {
        return false;
    };
    change_tree(&selection, &tree, cx, |rows, disabled, _| {
        rows.all(disabled.len(), &off(disabled))
    })
}

impl RenderOnce for SelectingTree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui_base::actions::{ExtendSelectionDown, ExtendSelectionUp, SelectDown, SelectUp};
        use gpui_component::input::SelectAll;
        let Self {
            state,
            selection,
            row,
        } = self;
        if !qt_view(cx) {
            let tree = Tree::new(&state, move |ix, entry, selected, window, cx| {
                ListItem::from(row(ix, entry, window, cx).selected(selected))
            });
            return div().size_full().child(tree);
        }
        let focus = state.read(cx).focus_handle(cx);
        let focused = window.is_window_active() && focus.contains_focused(window, cx);
        let (ids, disabled) = tree_rows(state.read(cx));
        let current = selection.update(cx, |selection, cx| {
            let before = selection.rows.clone();
            selection.follow(ids);
            selection
                .rows
                .seen(focused, disabled.len(), &off(&disabled));
            if selection.rows != before {
                cx.notify();
            }
            selection.rows.current()
        });
        state.update(cx, |tree, cx| {
            if tree.selected_index() != current {
                tree.set_selected_index(current, cx);
            }
        });
        let (rows_selection, rows_tree) = (selection.downgrade(), state.downgrade());
        let tree = Tree::new(&state, move |ix, entry, _, window, cx| {
            let disabled = entry.is_disabled();
            let marks = rows_selection.upgrade().map(|selection| {
                let rows = &selection.read(cx).rows;
                let picked = |row: Option<usize>| row.is_some_and(|row| rows.is_selected(row));
                (
                    !disabled && rows.is_selected(ix),
                    (picked(ix.checked_sub(1)), picked(ix.checked_add(1))),
                    rows.view_focused(),
                    rows.is_current(ix),
                )
            });
            let (selected, neighbours, focused, current) =
                marks.unwrap_or((false, (false, false), false, false));
            let drawn = row(ix, entry, window, cx)
                .selected(selected)
                .selected_neighbors(neighbours.0, neighbours.1)
                .current(focused && current)
                .view_focused(focused)
                .disabled(disabled);
            let (pressed_selection, pressed_tree) = (rows_selection.clone(), rows_tree.clone());
            let (released_selection, released_tree) = (rows_selection.clone(), rows_tree.clone());
            ListItem::from(drawn)
                .on_any_mouse_down(move |event: &MouseDownEvent, window, cx| {
                    let (Some(selection), Some(tree)) =
                        (pressed_selection.upgrade(), pressed_tree.upgrade())
                    else {
                        return;
                    };
                    let press = press_of(event, cx);
                    tree.update(cx, |tree, cx| tree.focus(window, cx));
                    change_tree(&selection, &tree, cx, |rows, disabled, (_, first)| {
                        rows.pressed(ix, press, first, &off(disabled));
                    });
                })
                .capture_any_mouse_up(move |event: &MouseUpEvent, _, cx| {
                    let (Some(selection), Some(tree)) =
                        (released_selection.upgrade(), released_tree.upgrade())
                    else {
                        return;
                    };
                    change_tree(&selection, &tree, cx, |rows, _, _| {
                        rows.released(ix, event.button);
                    });
                })
        });
        let keyed = |key: CurrentKey, shift: bool| {
            let (selection, tree, focus) =
                (selection.downgrade(), state.downgrade(), focus.clone());
            move |window: &mut Window, cx: &mut App| {
                if !focus.contains_focused(window, cx) {
                    return;
                }
                tree_key(&selection, &tree, key, shift, cx);
                cx.stop_propagation();
            }
        };
        let (up, down) = (keyed(CurrentKey::Up, false), keyed(CurrentKey::Down, false));
        let (shift_up, shift_down) = (keyed(CurrentKey::Up, true), keyed(CurrentKey::Down, true));
        let (all_selection, all_tree, all_focus) =
            (selection.downgrade(), state.downgrade(), focus.clone());
        let all = move |window: &mut Window, cx: &mut App| {
            if all_focus.contains_focused(window, cx) && tree_all(&all_selection, &all_tree, cx) {
                cx.stop_propagation();
            }
        };
        let all_key = all.clone();
        let (typed_selection, typed_tree, typed_focus) =
            (selection.downgrade(), state.downgrade(), focus.clone());
        let pressed = selection.downgrade();
        div()
            .size_full()
            .capture_any_mouse_down(move |_: &MouseDownEvent, _, cx| {
                let _ = pressed.update(cx, |selection, _| selection.rows.pressed_anywhere());
            })
            .capture_action(move |_: &SelectUp, window, cx| up(window, cx))
            .capture_action(move |_: &SelectDown, window, cx| down(window, cx))
            .capture_action(move |_: &ExtendSelectionUp, window, cx| shift_up(window, cx))
            .capture_action(move |_: &ExtendSelectionDown, window, cx| shift_down(window, cx))
            .capture_action(move |_: &SelectAll, window, cx| all(window, cx))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if !typed_focus.contains_focused(window, cx) {
                    return;
                }
                if is_select_all(event, cx) {
                    all_key(window, cx);
                    return;
                }
                let Some((key, shift)) = stroke_key(event, false, cx) else {
                    return;
                };
                tree_key(&typed_selection, &typed_tree, key, shift, cx);
                cx.stop_propagation();
            })
            .child(tree)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No row disabled.
    fn none(_: usize) -> bool {
        false
    }

    fn press(button: MouseButton, shift: bool, control: bool) -> SelectPress {
        SelectPress {
            button,
            shift,
            control,
        }
    }

    fn left() -> SelectPress {
        press(MouseButton::Left, false, false)
    }

    /// A list of `rows` rows in `mode` after a click on `row`.
    fn clicked(mode: SelectionMode, row: usize) -> RowSelection {
        let mut s = RowSelection::new(mode);
        s.pressed(row, left(), Some(0), &none);
        s.released(row, MouseButton::Left);
        s
    }

    /// KQ-63.3 (K1173) in a list: from a click on row 5, Shift+Down and
    /// Shift+Up extend and shrink the range from it, the current row moving.
    #[test]
    fn shift_keys_range_from_the_clicked_row() {
        let mut s = clicked(SelectionMode::Extended, 5);
        assert_eq!(s.current(), Some(5));
        for (key, want) in [
            (CurrentKey::Down, vec![5, 6]),
            (CurrentKey::Down, vec![5, 6, 7]),
            (CurrentKey::Up, vec![5, 6]),
            (CurrentKey::Up, vec![5]),
            (CurrentKey::Up, vec![4, 5]),
        ] {
            assert!(matches!(
                s.key(key, true, (12, 5), &none),
                RowKeyAct::Moved(_)
            ));
            assert_eq!(s.rows(), want);
        }
        assert_eq!(s.current(), Some(4));
    }

    /// KQ-63.3 (K1173): Control with the arrows moves the current row and
    /// keeps the selection; Control and Space turns the current row over and
    /// anchors there, a Shift range then keeping the rows selected before.
    #[test]
    fn control_keys_keep_and_control_space_turns_over() {
        let mut s = clicked(SelectionMode::Extended, 2);
        s.key(CurrentKey::ControlDown, false, (12, 5), &none);
        s.key(CurrentKey::ControlDown, false, (12, 5), &none);
        assert_eq!(s.current(), Some(4));
        assert_eq!(s.rows(), [2]);
        s.key(CurrentKey::ControlSpace, false, (12, 5), &none);
        assert_eq!(s.rows(), [2, 4]);
        s.key(CurrentKey::Down, true, (12, 5), &none);
        assert_eq!(s.rows(), [2, 4, 5]);
    }

    /// K1173 and K1260: Space adds the current row under `Extended`; Ctrl+A
    /// selects every enabled row, the disabled one left out (K1265), the
    /// current row kept.
    #[test]
    fn space_adds_and_control_a_selects_the_enabled_rows() {
        let mut s = clicked(SelectionMode::Extended, 1);
        s.key(CurrentKey::ControlDown, false, (6, 5), &none);
        s.key(CurrentKey::Space, false, (6, 5), &none);
        assert_eq!(s.rows(), [1, 2]);
        let third = |row: usize| row == 3;
        assert!(s.all(6, &third));
        assert_eq!(s.rows(), [0, 1, 2, 4, 5]);
        assert_eq!(s.current(), Some(2));
    }

    /// K1173: a Ctrl+click turns a row over and keeps the others; a plain
    /// press on a selected row of several keeps them until its release over
    /// it, which drops the others (K1261).
    #[test]
    fn presses_turn_over_and_a_release_drops_the_rest() {
        let mut s = clicked(SelectionMode::Extended, 1);
        s.pressed(3, press(MouseButton::Left, false, true), Some(0), &none);
        assert_eq!(s.rows(), [1, 3]);
        s.pressed(1, left(), Some(0), &none);
        assert_eq!(s.rows(), [1, 3], "kept until the release");
        s.released(1, MouseButton::Left);
        assert_eq!(s.rows(), [1]);
        assert_eq!(s.current(), Some(1));
    }

    /// K274 (6): a press on a disabled row changes neither the current row
    /// nor the selection.
    #[test]
    fn a_press_on_a_disabled_row_changes_nothing() {
        let mut s = clicked(SelectionMode::Extended, 1);
        let fourth = |row: usize| row == 4;
        s.pressed(4, left(), Some(0), &fourth);
        assert_eq!(s.current(), Some(1));
        assert_eq!(s.rows(), [1]);
    }

    /// K271 (1): the focus with no current row makes the first enabled one
    /// current, unselected; a press on no row first holds that off until the
    /// focus leaves.
    #[test]
    fn the_focus_makes_the_first_enabled_row_current() {
        let mut s = RowSelection::new(SelectionMode::Extended);
        let first = |row: usize| row == 0;
        s.seen(true, 4, &first);
        assert_eq!(s.current(), Some(1));
        assert!(s.rows().is_empty());
        let mut held = RowSelection::new(SelectionMode::Extended);
        held.pressed_anywhere();
        held.seen(true, 4, &none);
        assert_eq!(held.current(), None);
        held.seen(false, 4, &none);
        held.seen(true, 4, &none);
        assert_eq!(held.current(), Some(0));
    }

    /// K1278: rows 3 to 6 selected with 3 current, row 3 removed: row 2 is
    /// current, rows 3 to 5 (were 4 to 6) still selected, and Shift+Down
    /// from it gives 2 to 5, the anchor moved to row 2.
    #[test]
    fn removing_the_current_row_makes_the_row_above_current() {
        let mut s = clicked(SelectionMode::Extended, 6);
        s.pressed(3, press(MouseButton::Left, true, false), Some(0), &none);
        assert_eq!(s.rows(), [3, 4, 5, 6]);
        assert_eq!(s.current(), Some(3));
        assert_eq!(s.removed(3, 1, 11, &none), Some(2));
        assert_eq!(s.current(), Some(2));
        assert_eq!(s.rows(), [3, 4, 5]);
        s.key(CurrentKey::Down, true, (11, 5), &none);
        assert_eq!(s.rows(), [2, 3, 4, 5]);
    }

    /// Rows moved by item: a folder's three children hidden before the
    /// selected row 5 move it to row 2; the current row hidden leaves none.
    #[test]
    fn rows_follow_their_items_when_rows_hide() {
        let mut s = clicked(SelectionMode::Extended, 5);
        s.pressed(2, press(MouseButton::Left, false, true), Some(0), &none);
        assert_eq!(s.rows(), [2, 5]);
        assert_eq!(s.current(), Some(2));
        // Rows 1 to 3 hidden: 0 stays, 4 and on move up by three.
        s.remapped(|row| match row {
            0 => Some(0),
            1..=3 => None,
            row => Some(row - 3),
        });
        assert_eq!(s.rows(), [2]);
        assert_eq!(s.current(), None);
    }

    /// Ctrl+Shift+Home is a Control move (K1275): the current row goes to
    /// the first and the selection stays.
    #[test]
    fn control_shift_home_moves_as_control() {
        let mut s = clicked(SelectionMode::Extended, 4);
        s.key(CurrentKey::ControlHome, true, (8, 5), &none);
        assert_eq!(s.current(), Some(0));
        assert_eq!(s.rows(), [4]);
    }
}
