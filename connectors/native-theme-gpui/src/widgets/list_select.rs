//! [`RowSelection`]: the current row and the selected rows of a list or a
//! tree, kept as a Qt item view keeps them under its selection mode
//! (kde-more.md K1172, K1173, K1258 to K1279, the rules of
//! [`ItemSelection`] and [`CurrentItem`]); [`SelectingList`], a
//! gpui-component `List` whose delegate keeps one
//! ([`SelectingListDelegate`]), its rows [`SelectRow`]s; and
//! [`SelectingTree`], a gpui-component `Tree` whose rows a [`TreeSelection`]
//! keeps, by item as its folders open and close.

use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    Action, AnyElement, App, Bounds, Context, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, MouseButton,
    MouseDownEvent, MouseUpEvent, ParentElement as _, Pixels, Point, RenderOnce, ScrollStrategy,
    SharedString, StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::actions::{Confirm, SelectLeft, SelectRight};
use gpui_base::{LayoutDirection, ScrollbarHandle};
use gpui_component::input::{AnyInputState, InputState};
use gpui_component::list::{ListDelegate, ListItem, ListState};
use gpui_component::menu::ShowContextMenu;
use gpui_component::tree::{Tree, TreeEntry, TreeState};
use gpui_component::{IndexPath, Selectable, WindowExt as _};

mod gtk;
mod tree_slide;

pub(super) use gtk::{losses, watched};
use tree_slide::{SlideFrame, TreeSlide};

use super::frame::Motion;
use super::interaction::Toolkit;
use super::item_selection::RowPick;
use super::lengths::{minus, plus, times};
use super::list_keys::{GoHow, RowAsk, TypedLetters, hear_keys, letter_in, letter_of, tab_in};
use super::list_row::tree_cell_start;
use super::menu::PassedPress;
use super::part_rings::{RowFocus, regained};
use super::reveal_wait::{RevealWait, ended_by_keys, reveal_wait};
use super::tree_place::{TreeLook, TreePlace};
use super::{
    CurrentAct, CurrentItem, CurrentKey, CurrentView, ItemSelection, KeyMenuPlace, ListRow,
    PressSeen, SelectMove, SelectPress, SelectionMode, SelectionUnit, ThemeSource,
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
/// kept beside a Shift range as [`ItemSelection`] keeps them, by the rows'
/// indexes. They move with their items where the application tells it how
/// the rows changed ([`RowSelection::inserted`], [`RowSelection::removed`],
/// [`RowSelection::reordered`]) and, in a [`SelectingTree`], where entries
/// show and hide. Rows replaced under the same count it cannot see: the
/// application tells it ([`RowSelection::replaced`]). A [`SelectingList`]
/// does so itself where its query's text changed since it was last drawn or
/// its count of rows did, untold.
///
/// Its view tells it the keys ([`RowSelection::key`], Ctrl+A
/// [`RowSelection::all`]), the presses ([`RowSelection::pressed`],
/// [`RowSelection::released`]) and how the rows changed; [`SelectingList`]
/// and [`SelectingTree`] do so for gpui-component's `List` and `Tree`.
#[derive(Clone, Debug, PartialEq)]
pub struct RowSelection {
    current: CurrentItem,
    selection: ItemSelection,
    /// Whether the view had the focus in the active window when it was last
    /// drawn ([`RowSelection::seen`]).
    focused: bool,
    /// Whether the view had the focus then, in whatever window
    /// ([`RowSelection::seen_under`]), and whether it shows as a key's.
    focus: RowFocus,
    /// The view's own selected row as it was last set to the current one, as
    /// the view keeps it, by its section, which rows of another section
    /// inserted or removed do not move ([`tree_index`] in a tree); another
    /// is the application's or the view's own key's.
    own: Option<IndexPath>,
    /// Where a list's rows were last drawn.
    laid: Option<LaidRow>,
    /// The last press in the view, on the row that took it, by which the
    /// next one makes a double click or not ([`RowSelection::press_on`]).
    press: Option<PressSeen>,
    /// How many rows a List held when it was last drawn, as the rows
    /// inserted and removed since leave it ([`list_drawn`]).
    count: Option<usize>,
    /// A searchable List's query field, once it was seen with the focus
    /// ([`query_field`]), and its text when the List was last drawn.
    field: Option<WeakEntity<InputState>>,
    query: Option<SharedString>,
    /// The press whose release chooses its row ([`Toolkit::chooses_at_release`]),
    /// while the button is held.
    held: Option<HeldPress>,
    /// The letters typed in the view ([`Toolkit::letters_choose`]).
    letters: TypedLetters,
    /// The wait a press on a row started, at whose end the current row is
    /// scrolled whole ([`list_reveals`]).
    wait: RevealWait,
    /// Whether Tab was pressed in the view's window since it was last drawn,
    /// and with Shift where `true`: the focus then comes by it, not by code
    /// (windows.md E125).
    tabbed: Option<bool>,
    /// Whether the rows are a tree's ([`RowSelection::boxed`]).
    tree: bool,
    /// Whether the last press was dragged off its row, whose click then
    /// confirms nothing ([`RowSelection::strays`]).
    strayed: bool,
}

/// A row of a List as it was drawn, which tells where the others lie
/// ([`list_places`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct LaidRow {
    /// Its box from the view's top left corner with the view scrolled to its
    /// top, less the heights of the rows before it: the first row's where
    /// nothing stands between the sections.
    first: Bounds<Pixels>,
    /// How many sections with rows lie before its own.
    section: usize,
    /// What stands between the rows of two sections, once rows of two were
    /// drawn.
    between: Option<f32>,
}

/// Whether a view about to be drawn has the focus in the active window, and in
/// whatever window, and whether the window's last input was a key.
type Focused = (bool, bool, bool);

/// A press on a row that its release chooses.
#[derive(Clone, Copy, Debug, PartialEq)]
struct HeldPress {
    row: usize,
    press: SelectPress,
    at: Instant,
    /// The current row before it.
    from: Option<(usize, usize)>,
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
            focus: RowFocus::default(),
            own: None,
            laid: None,
            press: None,
            count: None,
            field: None,
            query: None,
            held: None,
            letters: TypedLetters::default(),
            wait: RevealWait::default(),
            tabbed: None,
            tree: false,
            strayed: false,
        }
    }

    /// The rows of a table that answers by a list's rules, whose mirror
    /// keeps the current cell `current`, the selection and the letters typed
    /// itself, for one change ([`RowSelection::asked`],
    /// [`RowSelection::letter`], [`RowSelection::pressed`]); the cell's
    /// column is left out.
    pub(super) fn of_table(
        mut current: CurrentItem,
        selection: ItemSelection,
        letters: TypedLetters,
    ) -> Self {
        if let Some((row, _)) = current.get() {
            current.chosen(row, 0);
        }
        Self {
            current,
            selection,
            letters,
            ..Self::default()
        }
    }

    /// What [`RowSelection::of_table`] was given, as it is now.
    pub(super) fn into_table(self) -> (CurrentItem, ItemSelection, TypedLetters) {
        (self.current, self.selection, self.letters)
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

    /// [`RowSelection::seen`] under `toolkit`'s rules: Qt's focus makes a row
    /// current, another's, which is not measured, makes none until a key
    /// does, as in gpui-component's `List`. The focus coming to WinUI 3's by
    /// Tab, with Shift too, goes to the selected row where one row is selected
    /// alone, else to the one that had it last, else to the first enabled one,
    /// and selects nothing (windows.md E41, E107); given by code, as where a
    /// menu closes, it stays on the row that had it last, where one had
    /// (E125). Coming to GNOME's by Tab it goes where
    /// [`RowSelection::tabbed_into`] says. `holds` is whether the view has the
    /// focus, in a window in the background too, which brings none back, and
    /// `keyboard` whether the window's last input was a key
    /// ([`RowFocus::seen`]). The letters typed are over where the focus leaves.
    fn seen_under(
        &mut self,
        toolkit: Toolkit,
        (focused, holds, keyboard): Focused,
        rows: usize,
        disabled: &dyn Fn(usize) -> bool,
    ) {
        let tabbed = self.tabbed.take();
        let comes = holds && !self.focus.holds();
        let came = comes && (tabbed.is_some() || self.current().is_none());
        if let Some(back) = tabbed.filter(|_| toolkit == Toolkit::Gtk && comes) {
            self.tabbed_into(back, rows, disabled);
        }
        self.focus.seen(holds, keyboard);
        if toolkit == Toolkit::WinUi && came && self.mode() == SelectionMode::Single {
            let picked = self.rows().into_iter().find(|&row| row < rows);
            let stands = self.current().is_some_and(|row| self.is_selected(row));
            if let Some(row) = picked.filter(|_| !stands) {
                self.current.chosen(row, 0);
            }
        }
        if matches!(toolkit, Toolkit::Qt | Toolkit::WinUi) {
            self.seen(focused, rows, disabled);
            return;
        }
        if !focused {
            self.letters.clear();
        }
        self.focused = focused;
    }

    /// The view is about to draw its rows at `now`, its current row showing
    /// its focus where it has it ([`RowFocus::stands`]).
    fn focus_stands(&mut self, now: Instant) {
        let row = self.current().filter(|_| self.focused);
        self.focus.stands(row, now);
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
        self.key_moved(before);
        RowKeyAct::Moved(row)
    }

    /// A key has been answered, the current row `before` it: where it moved
    /// that, the focus shows as a key's ([`RowFocus`]).
    fn key_moved(&mut self, before: Option<(usize, usize)>) {
        if self.current.get() != before {
            self.focus.moved(true);
        }
    }

    /// `ask`, what a key asks of the rows ([`Toolkit::row_ask`]), in a view
    /// as [`RowSelection::key`]'s: the letters typed before it are over, and
    /// so is a wait to scroll a row whole. A scroll to the end is the view's.
    /// `page_row` is where a page key of [`RowAsk::Go`] goes.
    pub(super) fn asked(
        &mut self,
        ask: RowAsk,
        view: (usize, usize),
        page_row: Option<usize>,
        disabled: &dyn Fn(usize) -> bool,
    ) -> RowKeyAct {
        self.letters.clear();
        self.wait.end();
        match ask {
            RowAsk::Move(key, shift) => self.key(key, shift, view, disabled),
            RowAsk::MoveAlone(key) => {
                let selection = self.selection.clone();
                let act = self.key(key, false, view, disabled);
                self.selection = selection;
                act
            }
            RowAsk::Select => {
                self.select_current(view.0, disabled);
                RowKeyAct::Stayed
            }
            RowAsk::ScrollToEnd => RowKeyAct::Stayed,
            RowAsk::Go(key, how) => self.go(key, how, view, page_row, disabled),
            RowAsk::Step(key, pick) => {
                let (before, selection) = (self.current.get(), self.selection.clone());
                let act = self.key(key, false, view, disabled);
                self.selection = selection;
                if let RowKeyAct::Moved(row) = act {
                    self.selection.picked(before, (row, 0), pick, disabled);
                }
                act
            }
            RowAsk::Take(pick) => {
                let at = self
                    .current
                    .get()
                    .filter(|&(row, _)| row < view.0 && !disabled(row));
                if let Some(at) = at {
                    self.selection.picked(Some(at), at, pick, disabled);
                }
                RowKeyAct::Stayed
            }
            RowAsk::Choose | RowAsk::ChooseShifted { .. } | RowAsk::TurnOver => {
                let at = self
                    .current()
                    .filter(|&row| row < view.0 && !disabled(row))
                    .map(|row| (row, 0));
                if let Some(at) = at {
                    use SelectionMode::{Contiguous, Extended, Multi};
                    match (ask, self.mode()) {
                        (RowAsk::ChooseShifted { keep }, Extended | Contiguous | Multi) => {
                            self.selection.ranged(at, keep, disabled);
                        }
                        (_, Multi) => self.selection.toggle_anchored(at, disabled),
                        (RowAsk::TurnOver | RowAsk::ChooseShifted { keep: true }, _) => {
                            self.selection.space(at, true, disabled);
                        }
                        _ => self
                            .selection
                            .moved(Some(at), at, SelectMove::Plain, disabled),
                    }
                }
                RowKeyAct::Stayed
            }
        }
    }

    /// [`RowAsk::Go`]: `key` without Control moves the current row, a page
    /// key to `page_row` ([`RowPlaces::page_row`]) or the nearest enabled row past it,
    /// else before it, and the selection does as `how` says (windows.md E36,
    /// E37, E43).
    fn go(
        &mut self,
        key: CurrentKey,
        how: GoHow,
        view: (usize, usize),
        page_row: Option<usize>,
        disabled: &dyn Fn(usize) -> bool,
    ) -> RowKeyAct {
        let before = self.current.get();
        let on = |row: &usize| !disabled(*row);
        let to = match (key, before, page_row) {
            (CurrentKey::PageDown, Some((from, _)), Some(row)) => (row..view.0)
                .find(on)
                .or_else(|| (from.saturating_add(1)..row).rev().find(on)),
            (CurrentKey::PageUp, Some((from, _)), Some(row)) => (0..=row)
                .rev()
                .find(on)
                .or_else(|| (row.saturating_add(1)..from).find(on)),
            _ => {
                let mut moved = self.clone();
                moved.key(key, false, view, disabled);
                moved.current()
            }
        };
        let Some(to) = to.filter(|&to| before != Some((to, 0))) else {
            return RowKeyAct::Stayed;
        };
        self.current.chosen(to, 0);
        self.key_moved(before);
        let how = match how {
            GoHow::Range { keep: false } if self.mode() == SelectionMode::Single => GoHow::Select,
            GoHow::Range { keep: true } if self.mode() == SelectionMode::Single => GoHow::Alone,
            how => how,
        };
        match how {
            GoHow::Select => self
                .selection
                .moved(before, (to, 0), SelectMove::Plain, disabled),
            GoHow::Alone => {}
            GoHow::Range { keep } => self.selection.ranged((to, 0), keep, disabled),
        }
        if self.mode() == SelectionMode::Multi {
            self.selection.anchored((to, 0));
        }
        RowKeyAct::Moved(to)
    }

    /// The current row of `rows` rows selected as Space selects it, where it
    /// is enabled and not selected yet.
    fn select_current(&mut self, rows: usize, disabled: &dyn Fn(usize) -> bool) {
        let at = self
            .current()
            .filter(|&row| row < rows && !disabled(row) && !self.is_selected(row));
        if let Some(row) = at {
            self.selection.space((row, 0), false, disabled);
        }
    }

    /// `letter` typed in a view of the rows `texts`, `None` for a disabled
    /// one: the row it chooses ([`TypedLetters::typed`]), now current and
    /// selected as by a key.
    pub(super) fn letter(&mut self, letter: &str, texts: &[Option<SharedString>]) -> Option<usize> {
        self.wait.end();
        let row = self.letters.typed(letter, texts)?;
        let disabled = |row: usize| texts.get(row).is_some_and(Option::is_none);
        let before = self.current.get();
        self.chosen(row, &disabled);
        self.key_moved(before);
        Some(row)
    }

    /// `stroke` pressed in the view's window, before anything acts on it
    /// ([`hear_keys`]): one that types no letter ends the letters typed, and
    /// `toolkit`'s Tab may bring the focus ([`tab_in`]). Whether the view is to
    /// be drawn for it.
    fn key_heard(&mut self, stroke: &Keystroke, toolkit: Toolkit, cx: &App) -> bool {
        if letter_in(stroke).is_none() {
            self.letters.clear();
        }
        self.tabbed = tab_in(stroke, toolkit, cx);
        self.tabbed.is_some()
    }

    /// A press of the right button on `row` under WinUI 3's rules: an enabled
    /// one is current and nothing is selected by it (windows.md E40). Whether
    /// it is.
    fn right_pressed(&mut self, row: usize, disabled: &dyn Fn(usize) -> bool) -> bool {
        let on = !disabled(row);
        if on {
            self.current.chosen(row, 0);
        }
        on
    }

    /// A release of `button` in the window, after the rows have heard it: a
    /// press whose release lay over none is over.
    fn release_seen(&mut self, button: MouseButton) {
        self.held = self.held.filter(|held| held.press.button != button);
    }

    /// The press `event` on `row`.
    fn press_held(&self, row: usize, event: &MouseDownEvent, cx: &App) -> HeldPress {
        HeldPress {
            row,
            press: press_of(event, cx),
            at: cx.background_executor().now(),
            from: self.current.get(),
        }
    }

    /// The press `event` on `row`, whose release over the row chooses it
    /// ([`RowSelection::let_go`]).
    fn held_on(&mut self, row: usize, event: &MouseDownEvent, cx: &App) {
        self.held = Some(self.press_held(row, event, cx));
    }

    /// A release of `button` over `row`: the row is chosen where the press
    /// lay on it too and did not leave it ([`RowSelection::strays`]), as
    /// [`RowSelection::chosen_by`] says. How long the button was held then.
    fn let_go(
        &mut self,
        toolkit: Toolkit,
        (row, button): (usize, MouseButton),
        first: Option<usize>,
        now: Instant,
        disabled: &dyn Fn(usize) -> bool,
    ) -> Option<Duration> {
        let held = self.held.take();
        let strayed = self.strayed;
        let chosen = held.filter(|held| {
            held.row == row && held.press.button == button && !strayed && !disabled(row)
        });
        if let Some(held) = chosen {
            self.chosen_by(toolkit, held, first, disabled);
        }
        self.released(row, button);
        chosen.map(|held| now.saturating_duration_since(held.at))
    }

    /// The row of `held` chosen by that press: as [`RowSelection::pressed`]
    /// says, but where WinUI 3's list of several rows selects the range by
    /// Shift ([`ItemSelection::ranged`]; windows.md E40, E43), where GNOME's
    /// view selects ([`RowSelection::view_pressed`]) and where its list of
    /// one row takes no modifier (gnome-rows.md GN-89.8).
    fn chosen_by(
        &mut self,
        toolkit: Toolkit,
        held: HeldPress,
        first: Option<usize>,
        disabled: &dyn Fn(usize) -> bool,
    ) {
        let HeldPress { row, press, .. } = held;
        if toolkit == Toolkit::WinUi && press.shift && self.mode() != SelectionMode::Single {
            self.current.chosen(row, 0);
            self.selection.ranged((row, 0), press.control, disabled);
        } else if toolkit == Toolkit::Gtk && !self.boxed(toolkit) {
            self.view_pressed(held, disabled);
        } else {
            let press = match toolkit {
                Toolkit::Gtk => SelectPress {
                    shift: false,
                    control: false,
                    ..press
                },
                _ => press,
            };
            self.pressed(row, press, first, disabled);
        }
    }

    /// The time of the wait `wait` is over: the current row, to be scrolled
    /// whole, `None` where another wait began or something ended this one
    /// ([`RevealWait::over`]).
    fn revealed(&mut self, wait: u64) -> Option<usize> {
        self.wait.over(wait).then(|| self.current()).flatten()
    }

    /// The rows are others, or stand elsewhere: a press held on one and the
    /// letters typed are over, and the wait a press started goes on in Qt's
    /// view alone (kde-more.md K362; [`RevealWait::rows_changed`]).
    fn rows_moved(&mut self) {
        self.held = None;
        self.wait.rows_changed();
        self.letters.clear();
    }

    /// Ctrl+A in a view of `rows` rows ([`ItemSelection::all`]): whether the
    /// view took the key.
    pub fn all(&mut self, rows: usize, disabled: &dyn Fn(usize) -> bool) -> bool {
        self.selection.all(rows, 1, disabled)
    }

    /// [`RowSelection::all`] under `toolkit`'s rules: where every row is
    /// selected already, WinUI 3's selects none (windows.md E43).
    fn all_under(
        &mut self,
        toolkit: Toolkit,
        rows: usize,
        disabled: &dyn Fn(usize) -> bool,
    ) -> bool {
        let before = self.rows();
        let taken = self.all(rows, disabled);
        if toolkit == Toolkit::WinUi && taken && !before.is_empty() && self.rows() == before {
            self.selection.clear();
        }
        taken
    }

    /// The view's own selected row is now `row`, by the application or by a
    /// key the view keeps for itself (a tree's Left and Right): it is
    /// current, and selected as a plain key's move there selects it.
    pub fn chosen(&mut self, row: usize, disabled: &dyn Fn(usize) -> bool) {
        let before = self.current.get();
        self.current.chosen(row, 0);
        self.selection
            .moved(before, (row, 0), SelectMove::Plain, disabled);
    }

    /// A press anywhere in the view, of any button, before a row takes it
    /// ([`CurrentItem::pressed`]): with no current row, none is made current
    /// until the focus leaves, unless the press lands on an enabled row. A
    /// press before it whose release lay over no row is over.
    pub fn pressed_anywhere(&mut self) {
        self.held = None;
        self.strayed = false;
        self.letters.clear();
        self.current.pressed();
        self.selection.press_starts();
    }

    /// The press `event` anywhere in the view, before a row takes it
    /// ([`RowSelection::pressed_anywhere`]), kept to pair with the next. The
    /// wait a press before it started ends under `toolkit`'s rules but Qt's,
    /// where a press on no row or a disabled one leaves it (kde-more.md K362).
    fn press_seen(&mut self, event: &MouseDownEvent, toolkit: Toolkit, cx: &App) {
        self.pressed_anywhere();
        if toolkit != Toolkit::Qt {
            self.wait.end();
        }
        self.press = Some(PressSeen::new(
            cx.background_executor().now(),
            event.position,
            event.button,
            self.press,
            &timings(cx),
        ));
    }

    /// Whether the press `event`, now on `row`, makes a double click
    /// ([`PressSeen::doubled`]; where the theme states no rule, by gpui's own
    /// count), which changes neither the current row nor the selection
    /// (kde-more.md K446, K501, K554); one of the left button ends the wait
    /// the first press started (K504), another leaves it (K552).
    fn press_on(&mut self, row: usize, event: &MouseDownEvent, cx: &App) -> bool {
        self.press = self.press.map(|seen| seen.on((row, 0)));
        let double = if PressSeen::stated(&timings(cx)) {
            self.press.is_some_and(PressSeen::doubled)
        } else {
            event.click_count == 2
        };
        if double && event.button == MouseButton::Left {
            self.wait.end();
        }
        double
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
        self.rows_moved();
        self.count = self.count.map(|rows| rows.saturating_add(count));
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
        self.rows_moved();
        self.count = self.count.map(|_| rows);
        self.selection.removed(row, count);
        self.current_removed(row, count, rows, disabled)
    }

    /// [`RowSelection::removed`]'s current row, the rows having left the
    /// selection.
    fn current_removed(
        &mut self,
        row: usize,
        count: usize,
        rows: usize,
        disabled: &dyn Fn(usize) -> bool,
    ) -> Option<usize> {
        let act = self.current.removed_skipping(row, count, rows, disabled);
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
        self.rows_moved();
        self.current.reordered(to);
        self.selection.reordered(to);
    }

    /// The rows were replaced: nothing is current nor selected, and no row
    /// is made current until a key or the focus coming back (kde-more.md
    /// K273 (5)). The application calls it where it replaces a
    /// [`SelectingList`]'s rows by as many others while the query's text
    /// stays, as by a search's results that come after it was asked: the
    /// List does not see that.
    pub fn replaced(&mut self) {
        self.rows_moved();
        self.count = None;
        self.current.replaced();
        self.selection.replaced();
    }

    /// Whether the text of the List's query, whose field is `field` where it
    /// was found with the focus ([`query_field`]), changed since the List
    /// was last drawn, as the List compares it, trimmed; the text then is
    /// the one the next is compared with. A field seen for the first time
    /// changed nothing.
    fn searched(&mut self, field: Option<WeakEntity<InputState>>, cx: &App) -> bool {
        if field.is_some() && field != self.field {
            self.field = field;
            self.query = None;
        }
        let Some(field) = self.field.as_ref().and_then(|field| field.upgrade()) else {
            return false;
        };
        let text = SharedString::from(field.read(cx).value().trim().to_string());
        let before = self.query.replace(text.clone());
        before.is_some_and(|before| before != text)
    }

    /// The rows moved as `moved` maps them, by item: the current row and
    /// the selection follow their items ([`ItemSelection::remapped`]); a
    /// current row `moved` gives none for leaves none current, and none is
    /// made current until a key or the focus coming back, as gpui-base's
    /// tree leaves none selected where a closed folder hides its selected
    /// entry (what Qt makes current there is not measured).
    pub fn remapped(&mut self, moved: impl Fn(usize) -> Option<usize>) {
        self.rows_moved();
        if let Some(row) = self.current() {
            match moved(row) {
                Some(now) => self.current.chosen(now, 0),
                None => self.current.replaced(),
            }
        }
        self.selection.remapped(&moved);
    }
}

/// Whose item view the installed theme states (`list.interaction`), under
/// which a [`SelectingList`] and a [`SelectingTree`] keep their selection
/// themselves; `None` where it states none, and they are gpui-component's.
fn view_of(cx: &App) -> Option<Toolkit> {
    Toolkit::installed(cx, Toolkit::list)
}

/// Whether a press on a row gives the view the focus: unless the theme says
/// it does not (`list.takes_focus_at_press`).
pub(super) fn press_focuses(cx: &App) -> bool {
    ThemeSource::of(cx)
        .is_none_or(|ThemeSource::Next(r)| r.list.takes_focus_at_press != Some(false))
}

/// Whether the theme states that a row is chosen at its press
/// (`list.selects_at_press`).
pub(super) fn selects_at_press(cx: &App) -> Option<bool> {
    ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| r.list.selects_at_press)
}

/// Whether a folder's arrow turns it at the press
/// (`tree.toggles_at_press`); `None` where the theme states nothing of it.
fn turns_at_press(cx: &App) -> Option<bool> {
    ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| r.tree.toggles_at_press)
}

/// Whether a click turns a folder on its arrow alone, in a tree whose rows
/// draw one: under GNOME's item views (gnome-rows.md GN-89.12), and where
/// the theme states when the arrow does.
fn arrow_alone(toolkit: Toolkit, cx: &App) -> bool {
    toolkit == Toolkit::Gtk || turns_at_press(cx).is_some()
}

/// The theme's timings, none stated where no theme is set.
fn timings(cx: &App) -> native_theme::UiTimings {
    ThemeSource::of(cx)
        .map(|ThemeSource::Next(r)| r.timings)
        .unwrap_or_default()
}

/// Where a view's rows lie in what it scrolls, one under the other and each
/// as high, those of a List's sections with the same height between one
/// section's and the next's, its header and footer.
#[derive(Clone, Debug, PartialEq)]
struct RowPlaces {
    rows: usize,
    high: f64,
    /// Where the first row begins.
    first: f64,
    /// The row after the last one of each section that has rows.
    ends: Vec<usize>,
    /// What stands between the rows of two sections.
    between: f64,
}

impl RowPlaces {
    /// Of a view of `rows` rows of one section that scrolls by `handle`: the
    /// rows' height read from the content's, which is at least the view's and
    /// which the view's own padding adds to (not handled). `None` without
    /// rows and where the view is not laid out.
    fn even(handle: &impl ScrollbarHandle, rows: usize) -> Option<Self> {
        let content = f64::from(f32::from(handle.content_size().height));
        (content > 0. && rows > 0).then(|| Self {
            rows,
            high: content / rows as f64,
            first: 0.,
            ends: vec![rows],
            between: 0.,
        })
    }

    /// How many sections with rows lie before the one of `row`.
    fn section(&self, row: usize) -> usize {
        self.ends.partition_point(|&end| end <= row)
    }

    /// Where `row` begins.
    fn top(&self, row: usize) -> f64 {
        self.first + row as f64 * self.high + self.section(row) as f64 * self.between
    }

    /// A thousandth of a row: the sizes are `f32` pixels, so a view as high
    /// as its rows may come out a rounding short of them.
    fn slack(&self) -> f64 {
        self.high * 1e-3
    }

    /// How many rows a view that scrolls by `handle` shows whole, at least
    /// one: from the row at its top edge, or from the one above it whose page
    /// ends at the last row; and which row that at its top edge is.
    fn in_view(&self, handle: &impl ScrollbarHandle) -> (usize, Option<usize>) {
        let view = f64::from(f32::from(handle.viewport_bounds().size.height));
        let Some(last) = self.rows.checked_sub(1) else {
            return (1, None);
        };
        if !view.is_finite() {
            return (1, Some(0));
        }
        let down = -f64::from(f32::from(handle.offset().y));
        let first = (0..last)
            .find(|&row| self.top(row) + self.high > down + self.slack())
            .unwrap_or(last);
        let fits = |from: usize, to: usize| {
            self.top(to) + self.high - self.top(from) <= view + self.slack()
        };
        let from = (0..first).find(|&row| fits(row, last)).unwrap_or(first);
        let whole = (from..self.rows).take_while(|&to| fits(from, to)).count();
        (whole.max(1), Some(first))
    }

    /// The row a page key goes to, `down` or up, from the row `from` in a
    /// view that scrolls by `handle`, by WinUI 3's rule (windows.md E37): the
    /// last, or the first, row in view whole; where `from` is it or past it,
    /// the one that is so once the view has scrolled one page, and one row on
    /// at least. `None` where the view is not laid out.
    fn page_row(&self, handle: &impl ScrollbarHandle, from: usize, down: bool) -> Option<usize> {
        let content = f64::from(f32::from(handle.content_size().height));
        let view = f64::from(f32::from(handle.viewport_bounds().size.height));
        let last_row = self.rows.checked_sub(1)?;
        if !(view > 0. && view.is_finite()) {
            return None;
        }
        let top = -f64::from(f32::from(handle.offset().y));
        let last = |top: f64| {
            (0..self.rows)
                .rev()
                .find(|&row| self.top(row) + self.high <= top + view + self.slack())
        };
        let first = |top: f64| {
            (0..last_row)
                .find(|&row| self.top(row) >= top - self.slack())
                .unwrap_or(last_row)
        };
        Some(if down {
            match last(top) {
                Some(shown) if from < shown => shown,
                _ => {
                    let next = from.saturating_add(1);
                    let paged = last((top + view).min((content - view).max(0.)));
                    paged.map_or(next, |paged| paged.max(next)).min(last_row)
                }
            }
        } else {
            let shown = first(top);
            if from > shown {
                shown
            } else {
                let paged = first((top - view).max(0.));
                paged.min(from.saturating_sub(1))
            }
        })
    }
}

/// [`RowPlaces::page_row`] of `ask` from the row `current`; `None` for
/// another key.
fn page_row_of(
    ask: RowAsk,
    handle: &impl ScrollbarHandle,
    places: Option<RowPlaces>,
    current: Option<usize>,
) -> Option<usize> {
    let down = match ask {
        RowAsk::Go(CurrentKey::PageDown, _) => true,
        RowAsk::Go(CurrentKey::PageUp, _) => false,
        _ => return None,
    };
    places?.page_row(handle, current?, down)
}

/// [`RowPlaces::in_view`] of a view of `rows` rows at `places`, one row where
/// it is not laid out.
fn rows_in_view(
    handle: &impl ScrollbarHandle,
    places: Option<RowPlaces>,
    rows: usize,
) -> (usize, Option<usize>) {
    places.map_or((1, (rows > 0).then_some(0)), |places| {
        places.in_view(handle)
    })
}

/// [`RowPlaces::in_view`] of a view of `rows` rows of one section that
/// scrolls by `handle`, the drop-down's list; one row where it is not laid
/// out.
pub(super) fn in_view(handle: &impl ScrollbarHandle, rows: usize) -> (usize, Option<usize>) {
    rows_in_view(handle, RowPlaces::even(handle, rows), rows)
}

/// [`RowPlaces::page_row`] from the row `from`, `down` or up, of such a view.
pub(super) fn page_row(
    handle: &impl ScrollbarHandle,
    rows: usize,
    from: usize,
    down: bool,
) -> Option<usize> {
    RowPlaces::even(handle, rows)?.page_row(handle, from, down)
}

/// The row shown after the key `ask` did `act` in a view of `rows` rows:
/// the one the current row moved to, or where the view alone scrolls the
/// last one that way. Whether the view took the key.
pub(super) fn shown_after(ask: RowAsk, act: RowKeyAct, rows: usize) -> (Option<usize>, bool) {
    let last = rows.checked_sub(1);
    match (act, ask) {
        (RowKeyAct::Moved(row), _) => (Some(row), true),
        (RowKeyAct::Stayed, RowAsk::ScrollToEnd) => (last, true),
        (RowKeyAct::Stayed, RowAsk::Go(key, _)) => {
            let up = matches!(key, CurrentKey::Up | CurrentKey::Home | CurrentKey::PageUp);
            (if up { last.map(|_| 0) } else { last }, false)
        }
        (RowKeyAct::Stayed, _) => (None, true),
    }
}

/// Where the Menu key opens the context menu of a view that scrolls by
/// `handle`, in the window (kde-more.md K1218 to K1220, K1223): at the
/// centre of its current row `current`'s box by [`super::qt_centre`],
/// `start` past the row's leading edge (a tree's cell after its
/// indentation), wherever the row lies, in view or not, the view not
/// scrolled; with no current row at the view's middle
/// ([`super::view_middle`]); right to left the menu ends at that point where
/// the pointer was last seen near it ([`super::pointer_near`]). `first` is
/// the first row's box from the view's top left corner with the view at its
/// top, the rows under it as high.
fn key_menu(
    handle: &impl ScrollbarHandle,
    first: Option<Bounds<Pixels>>,
    current: Option<usize>,
    start: Pixels,
    window: &Window,
    cx: &App,
) -> KeyMenuPlace {
    let rtl = LayoutDirection::global(cx).is_rtl();
    let view = handle.viewport_bounds();
    let at = match current.zip(first) {
        Some((row, first)) => {
            let (left, top) = (f32::from(view.left()), f32::from(view.top()));
            let start = f32::from(start);
            let lead = if rtl { 0. } else { start };
            let high = f32::from(first.size.height);
            let down = f32::from(first.top()) + f32::from(handle.offset().y);
            gpui::point(
                px(super::qt_centre(
                    left,
                    left + f32::from(first.left()) + lead,
                    f32::from(first.size.width) - start,
                )),
                px(super::qt_centre(top, top + down + row as f32 * high, high)),
            )
        }
        None => super::view_middle(view.origin, view.size),
    };
    KeyMenuPlace {
        at,
        item: current.map(|row| (row, 0)),
        ends_at: rtl && super::pointer_near(window.mouse_position(), at),
    }
}

/// What a key pressed in a list or a tree asks of its [`RowSelection`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum RowStroke {
    /// What a key asks of the rows ([`RowSelection::asked`]).
    Ask(RowAsk),
    /// A letter typed ([`RowSelection::letter`]).
    Letter(String),
    /// Ctrl+A ([`RowSelection::all`]).
    All,
    /// The Menu key.
    Menu,
}

/// Whether the List whose `Focusable` handle is `focus` has the focus
/// itself, not a control in one of its rows: that handle, a searchable List's
/// query's and another List's own, or the searchable List's own, which a
/// press beside its rows focuses and which the List does not tell. That one
/// is the focused element the query lies in, with the List's context the
/// innermost round it (gpui-component `list/list.rs`, `render`).
fn list_has_focus(focus: &FocusHandle, window: &Window, cx: &App) -> bool {
    focus.is_focused(window)
        || (window
            .focused(cx)
            .is_some_and(|own| own.contains(focus, window))
            && window
                .context_stack()
                .last()
                .is_some_and(|own| own.contains("List")))
}

/// What `event` asks under `toolkit`'s rules of a view that has the focus
/// itself where `focused`: in a `list` Left and Right too. While the focus is
/// a text field's, as a searchable List's is its query's, only Up, Down and
/// the page keys alone are the rows', the others the text's. `None` for a
/// key the view does not take, the Menu key under every toolkit but Qt's
/// among them (not measured).
pub(super) fn row_stroke(
    event: &KeyDownEvent,
    focused: bool,
    list: bool,
    toolkit: Toolkit,
    window: &Window,
    cx: &App,
) -> Option<RowStroke> {
    if !focused {
        return None;
    }
    let typed = super::keys::within("Input", window);
    if is_select_all(event, cx) {
        return (!typed).then_some(RowStroke::All);
    }
    if super::table::is_menu_key(event) {
        return (!typed && toolkit == Toolkit::Qt).then_some(RowStroke::Menu);
    }
    if let Some(key) = keeping_key(event, cx).filter(|_| toolkit == Toolkit::WinUi && !typed) {
        let how = GoHow::Range { keep: true };
        return Some(RowStroke::Ask(RowAsk::Go(key, how)));
    }
    if let Some(keep) = shifted(event, "space", cx).filter(|_| toolkit == Toolkit::WinUi && !typed)
    {
        return Some(RowStroke::Ask(RowAsk::ChooseShifted { keep }));
    }
    let Some((key, shift)) = stroke_key(event, list, cx) else {
        return letter_of(event)
            .filter(|_| !typed && toolkit.letters_choose())
            .map(RowStroke::Letter);
    };
    let moves = !shift
        && matches!(
            key,
            CurrentKey::Up | CurrentKey::Down | CurrentKey::PageUp | CurrentKey::PageDown
        );
    if typed && !moves {
        return None;
    }
    toolkit.row_ask(key, shift).map(RowStroke::Ask)
}

/// The key of a list's or a tree's that `event` is, and whether Shift is
/// held: the moving keys, Space, and in a `list` Left and Right, each with
/// Control too; Home and End with Control and Shift as with Control alone
/// (kde-more.md K1275). `None` for another key, and for Alt with any.
pub(super) fn stroke_key(event: &KeyDownEvent, list: bool, cx: &App) -> Option<(CurrentKey, bool)> {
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

/// The moving key that `event` is with both Shift and Control, by which
/// WinUI 3's `ListView` adds a range (windows.md E43).
pub(super) fn keeping_key(event: &KeyDownEvent, cx: &App) -> Option<CurrentKey> {
    let m = event.keystroke.modifiers;
    if m.alt || !m.shift || !m.secondary(cx) {
        return None;
    }
    match event.keystroke.key.as_str() {
        "up" => Some(CurrentKey::Up),
        "down" => Some(CurrentKey::Down),
        "home" => Some(CurrentKey::Home),
        "end" => Some(CurrentKey::End),
        "pageup" => Some(CurrentKey::PageUp),
        "pagedown" => Some(CurrentKey::PageDown),
        _ => None,
    }
}

/// Whether `event` is Space with Shift, with Control too, by which GNOME's
/// view of several rows selects the current one beside the others
/// (gnome-rows.md GN-89.4).
pub(super) fn adds_row(event: &KeyDownEvent) -> bool {
    let m = event.keystroke.modifiers;
    event.keystroke.key == "space" && m.shift && !m.alt
}

/// Whether the platform's secondary modifier is held beside Shift where
/// `event` is `key` with Shift; `None` for another key and with Alt.
fn shifted(event: &KeyDownEvent, key: &str, cx: &App) -> Option<bool> {
    let m = event.keystroke.modifiers;
    (m.shift && !m.alt && event.keystroke.key == key).then(|| m.secondary(cx))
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
/// list a [`SelectingList`] holds and whose rows are [`SelectRow`]s. The
/// rows of all its sections are the [`RowSelection`]'s, counted through them
/// in their order, their headers and footers left out
/// ([`SelectingListDelegate::row_of`], [`SelectingListDelegate::row_at`]), as
/// gpui-component's own `List` of several selectable rows counts them; the
/// keys, a range and Ctrl+A go through all.
#[allow(unused_variables)]
pub trait SelectingListDelegate: ListDelegate {
    /// The list's current row and selection.
    fn row_selection(&self) -> &RowSelection;

    /// The same, to change.
    fn row_selection_mut(&mut self) -> &mut RowSelection;

    /// The row of the [`RowSelection`] that the item at `ix` is: the items of
    /// the sections before its own counted, then its place in that one.
    fn row_of(&self, ix: IndexPath, cx: &App) -> usize {
        let before: usize = (0..ix.section)
            .map(|section| self.items_count(section, cx))
            .sum();
        before.saturating_add(ix.row)
    }

    /// The item that the [`RowSelection`]'s row `row` is; `None` past the
    /// last one.
    fn row_at(&self, row: usize, cx: &App) -> Option<IndexPath> {
        let mut left = row;
        for section in 0..self.sections_count(cx).max(1) {
            let count = self.items_count(section, cx);
            if left < count {
                return Some(IndexPath::default().section(section).row(left));
            }
            left = left.saturating_sub(count);
        }
        None
    }

    /// The selection changed to `selection`, by a key, a press or Ctrl+A.
    fn selection_changed(
        &mut self,
        selection: &ItemSelection,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
    }

    /// The text of row `row`, by which letters typed in the list choose it
    /// where the theme states macOS's list (`list.interaction`
    /// `NsTableView`, macos-rows.md F2I-3.3). The default gives none, and the
    /// letters go on to what holds the list.
    fn row_text(&self, row: usize, cx: &App) -> Option<SharedString> {
        None
    }

    /// Whether the list shows alternate rows or grid lines, which each of its
    /// rows is then told ([`ListRow::striped`]); none by default.
    fn striped(&self, cx: &App) -> bool {
        false
    }

    /// The Menu key pressed while the list has the focus, under a theme
    /// stating Qt's item views, or under one stating WinUI 3's the Menu key
    /// released or Shift+F10 pressed (windows.md E44): where and for which row the application
    /// opens its context menu ([`KeyMenuPlace`]; kde-more.md K1218 to K1220,
    /// K1223), the row's own in both directions. Whether it opened one;
    /// else the key goes on to what holds the list. The default opens none.
    fn menu_key(
        &mut self,
        menu: KeyMenuPlace,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> bool {
        false
    }
}

/// What a press on a [`SelectRow`] tells its list.
type RowPress = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

/// Hears that a row was pressed.
type AnyPress = Rc<dyn Fn(&mut App)>;

/// What a release over a [`SelectRow`] tells its list.
type RowRelease = Rc<dyn Fn(&MouseUpEvent, &mut Window, &mut App)>;

/// What a [`SelectRow`] drawn at a place in the window tells its list.
type RowDrawn = Box<dyn FnOnce(Bounds<Pixels>, &mut App)>;

/// Each of `list`'s rows' being disabled (`ListDelegate::is_item_disabled`),
/// through its sections.
fn list_disabled<D: SelectingListDelegate>(list: &ListState<D>, cx: &App) -> Vec<bool> {
    let delegate = list.delegate();
    (0..delegate.sections_count(cx).max(1))
        .flat_map(|section| {
            let ix = IndexPath::default().section(section);
            (0..delegate.items_count(section, cx)).map(move |row| ix.row(row))
        })
        .map(|ix| delegate.is_item_disabled(ix, cx))
        .collect()
}

/// The row after the last one of each of `delegate`'s sections that has rows.
fn section_ends<D: SelectingListDelegate>(delegate: &D, cx: &App) -> Vec<usize> {
    let mut end: usize = 0;
    (0..delegate.sections_count(cx).max(1))
        .map(|section| delegate.items_count(section, cx))
        .filter(|&count| count > 0)
        .map(|count| {
            end = end.saturating_add(count);
            end
        })
        .collect()
}

/// Where `list`'s rows lie, told by a row as it was drawn ([`LaidRow`]), each
/// as high as that one. What stands between two sections is as it was drawn
/// where rows of two were in view since, else what the content's height
/// leaves beside the rows, a part for each section. Before a row was drawn as
/// [`RowPlaces::even`] has it.
fn list_places<D: SelectingListDelegate>(list: &ListState<D>, cx: &App) -> Option<RowPlaces> {
    let (delegate, handle) = (list.delegate(), list.scroll_handle());
    let ends = section_ends(delegate, cx);
    let rows = ends.last().copied()?;
    let laid = delegate
        .row_selection()
        .laid
        .filter(|laid| laid.first.size.height > px(0.));
    let Some(laid) = laid else {
        return RowPlaces::even(handle, rows);
    };
    let high = f64::from(f32::from(laid.first.size.height));
    let content = f64::from(f32::from(handle.content_size().height));
    let between = match laid.between {
        _ if ends.len() < 2 => 0.,
        Some(between) => f64::from(between),
        None => ((content - rows as f64 * high) / ends.len() as f64).max(0.),
    };
    Some(RowPlaces {
        rows,
        high,
        first: f64::from(f32::from(laid.first.top())) - laid.section as f64 * between,
        ends,
        between,
    })
}

/// `change` made to `list`'s [`RowSelection`], given the rows' being
/// disabled, how many are in view whole and which is at the view's top;
/// then the List's own selected item set to the current row, which Enter
/// confirms (`ListDelegate::confirm`), the delegate told where the
/// selection changed ([`SelectingListDelegate::selection_changed`]), and the list
/// redrawn.
fn change_list<D: SelectingListDelegate, T>(
    list: &mut ListState<D>,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
    change: impl FnOnce(&mut RowSelection, &[bool], (usize, Option<usize>)) -> T,
) -> T {
    let disabled = list_disabled(list, cx);
    let places = list_places(list, cx);
    let view = rows_in_view(list.scroll_handle(), places, disabled.len());
    let before = list.delegate().row_selection().clone();
    let out = change(list.delegate_mut().row_selection_mut(), &disabled, view);
    follow_current(list, window, cx);
    let now = list.delegate().row_selection().clone();
    if !now.selection().units().eq(before.selection().units()) {
        list.delegate_mut()
            .selection_changed(now.selection(), window, cx);
    }
    cx.notify();
    out
}

/// The List's own selected item set to the current row.
fn follow_current<D: SelectingListDelegate>(
    list: &mut ListState<D>,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) {
    let current = list.delegate().row_selection().current();
    let ix = current.and_then(|row| list.delegate().row_at(row, cx));
    list.delegate_mut().row_selection_mut().own = ix;
    if list.selected_index() != ix {
        list.set_selected_index(ix, window, cx);
    }
}

/// The field of the query of a searchable List whose `Focusable` handle is
/// `focus`, while it has the focus: the List does not tell it, the window's
/// `Root` does (`WindowExt::focused_input`, which panics without one).
/// `None` for another List, without the focus and in a window without a
/// `Root`.
fn query_field(
    focus: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> Option<WeakEntity<InputState>> {
    window.root::<gpui_base::Root>().flatten()?;
    match window.focused_input(cx)? {
        AnyInputState::Input(field) if field.focus_handle(cx) == *focus => Some(field.downgrade()),
        _ => None,
    }
}

/// `list` about to be drawn, `focused` how it has the focus, `field` its
/// query's field where it was found ([`query_field`]). Where the query's text changed since the List was last
/// drawn, or its count of rows did without its [`RowSelection`] being told,
/// the rows are others: none is current nor selected
/// ([`RowSelection::replaced`]), and in a List whose query is known the
/// first enabled one is chosen ([`RowSelection::chosen`]), as the List's own
/// search selects it. A row the List selected since without its
/// [`RowSelection`], by the application (`ListState::set_selected_index`) or
/// by a search, is chosen there; with the focus and no current row the first
/// enabled one is current ([`RowSelection::seen`]).
fn list_drawn<D: SelectingListDelegate>(
    list: &mut ListState<D>,
    focused: Focused,
    field: Option<WeakEntity<InputState>>,
    toolkit: Toolkit,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) {
    let disabled = list_disabled(list, cx);
    let count = disabled.len();
    let delegate = list.delegate();
    let moved = list.selected_index() != delegate.row_selection().own;
    let own = list
        .selected_index()
        .filter(|ix| moved && ix.section < delegate.sections_count(cx).max(1))
        .filter(|ix| ix.row < delegate.items_count(ix.section, cx))
        .map(|ix| delegate.row_of(ix, cx));
    let rows = list.delegate_mut().row_selection_mut();
    let searched = rows.searched(field, cx);
    let changed = searched || rows.count.is_some_and(|before| before != count);
    let first = if changed && rows.query.is_some() {
        disabled.iter().position(|disabled| !disabled)
    } else {
        None
    };
    let chosen = first.or(own.filter(|&row| row < count));
    if changed || chosen.is_some() {
        change_list(list, window, cx, |rows, disabled, _| {
            if changed {
                rows.replaced();
            }
            if let Some(row) = chosen {
                rows.chosen(row, &off(disabled));
                let (_, _, keyboard) = focused;
                rows.focus.moved(keyboard);
            }
        });
    }
    let drawn_at = cx.background_executor().now();
    let rows = list.delegate_mut().row_selection_mut();
    rows.count = Some(count);
    let before = (rows.current(), rows.rows());
    rows.seen_under(toolkit, focused, count, &off(&disabled));
    rows.focus_stands(drawn_at);
    let now = (rows.current(), rows.rows());
    follow_current(list, window, cx);
    // The focus coming to GNOME's list by Tab, which may select its row.
    if toolkit == Toolkit::Gtk && now != before {
        if now.1 != before.1 {
            let selection = list.delegate().row_selection().selection().clone();
            list.delegate_mut()
                .selection_changed(&selection, window, cx);
        }
        if let Some(row) = now.0 {
            list_shows(list, row, window, cx);
        }
    }
}

/// `ask`, a key's, in `list` ([`RowSelection::asked`]): a row the current
/// row moved to is scrolled into view, the least that shows it. Whether the
/// list took the key.
fn list_key<D: SelectingListDelegate>(
    list: &mut ListState<D>,
    ask: RowAsk,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) -> bool {
    let current = list.delegate().row_selection().current();
    let places = list_places(list, cx);
    let page_row = page_row_of(ask, list.scroll_handle(), places, current);
    let (act, rows) = change_list(list, window, cx, |rows, disabled, (page, _)| {
        let act = rows.asked(ask, (disabled.len(), page), page_row, &off(disabled));
        (act, disabled.len())
    });
    let (shown, taken) = shown_after(ask, act, rows);
    if let Some(row) = shown {
        list_shows(list, row, window, cx);
    }
    taken
}

/// `list`'s row `row` scrolled into view, the least that shows it.
fn list_shows<D: SelectingListDelegate>(
    list: &mut ListState<D>,
    row: usize,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) {
    if let Some(ix) = list.delegate().row_at(row, cx) {
        list.scroll_to_item(ix, ScrollStrategy::Nearest, window, cx);
    }
}

/// `letter` typed in `list` ([`RowSelection::letter`]): the row it chose is
/// scrolled into view. Whether the list knows its rows' texts
/// ([`SelectingListDelegate::row_text`]), and so took it.
fn list_letter<D: SelectingListDelegate>(
    list: &mut ListState<D>,
    letter: &str,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) -> bool {
    let disabled = list_disabled(list, cx);
    let texts: Vec<Option<SharedString>> = disabled
        .iter()
        .enumerate()
        .map(|(row, off)| (!off).then(|| list.delegate().row_text(row, cx)).flatten())
        .collect();
    if texts.iter().all(Option::is_none) {
        return false;
    }
    let chosen = change_list(list, window, cx, |rows, _, _| rows.letter(letter, &texts));
    if let Some(row) = chosen {
        list_shows(list, row, window, cx);
    }
    true
}

/// `list`'s row `row`, made current by a press `held` ago, shown whole: under
/// `GtkListBox` and WinUI 3's `ListView` at once (gnome-rows.md GN-83.22,
/// windows.md E42), under Qt's view and `NSTableView` the theme's wait after
/// the press ([`RevealWait`]; kde-more.md K348, macos-rows.md MAC-48.1), the
/// row current then, and not where it states none.
fn list_reveals<D: SelectingListDelegate>(
    list: &mut ListState<D>,
    row: usize,
    held: Duration,
    toolkit: Toolkit,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) {
    let Some(left) = reveal_left(toolkit, held, cx) else {
        return;
    };
    if left.is_zero() {
        list_shows(list, row, window, cx);
        return;
    }
    let at = Some(list.scroll_handle().offset());
    let rows = list.delegate_mut().row_selection_mut();
    let wait = rows.wait.begin(toolkit, at);
    cx.spawn_in(window, async move |list, cx| {
        cx.background_executor().timer(left).await;
        // An error is a list or a window gone, and the wait with it.
        let _ = list.update_in(cx, |list, window, cx| {
            let row = list.delegate_mut().row_selection_mut().revealed(wait);
            if let Some(row) = row {
                list_shows(list, row, window, cx);
                cx.notify();
            }
        });
    })
    .detach();
}

/// What a view whose press starts a wait ([`list_reveals`]) lays after its
/// rows: `drawn` told of each frame painted, its scroll settled, and of the
/// scale ([`RevealWait::drawn`]).
fn wait_sees(drawn: impl Fn(f32, &mut App) + 'static) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, (), window, cx| drawn(window.scale_factor(), cx),
    )
    .absolute()
    .size_0()
}

/// What is left of the wait before a row pressed `held` ago is scrolled
/// whole ([`list_reveals`]); `None` where none is.
pub(super) fn reveal_left(toolkit: Toolkit, held: Duration, cx: &App) -> Option<Duration> {
    match toolkit {
        Toolkit::Gtk | Toolkit::WinUi => Some(Duration::ZERO),
        Toolkit::Qt | Toolkit::AppKit => Some(reveal_wait(cx)?.saturating_sub(held)),
    }
}

/// Ctrl+A in `list` ([`RowSelection::all`]): whether it took the key.
fn list_all<D: SelectingListDelegate>(
    list: &mut ListState<D>,
    toolkit: Toolkit,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) -> bool {
    change_list(list, window, cx, |rows, disabled, _| {
        rows.all_under(toolkit, disabled.len(), &off(disabled))
    })
}

/// The Menu key in `list` ([`SelectingListDelegate::menu_key`]): whether a menu
/// opened.
fn list_menu<D: SelectingListDelegate>(
    list: &mut ListState<D>,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) -> bool {
    let rows = list.delegate().row_selection();
    let (laid, current) = (rows.laid, rows.current());
    // The first row's box as if the current row's section followed it.
    let first = laid
        .zip(list_places(list, cx))
        .zip(current)
        .map(|((laid, places), current)| {
            let on = places.section(current) as f64 - laid.section as f64;
            let mut first = laid.first;
            first.origin.y = plus(first.origin.y, px((on * places.between) as f32));
            first
        });
    let menu = key_menu(list.scroll_handle(), first, current, px(0.), window, cx);
    list.delegate_mut().menu_key(menu, window, cx)
}

/// `list`'s row `row` drawn at `at` in the window ([`LaidRow`]).
fn list_row_drawn<D: SelectingListDelegate>(
    list: &mut ListState<D>,
    row: usize,
    at: Bounds<Pixels>,
    cx: &App,
) {
    let handle = list.scroll_handle();
    let view = handle.viewport_bounds().origin;
    let before = plus(handle.offset().y, times(at.size.height, row as f32));
    let first = Bounds::new(
        Point::new(
            minus(at.origin.x, view.x),
            minus(minus(at.origin.y, view.y), before),
        ),
        at.size,
    );
    let section = section_ends(list.delegate(), cx).partition_point(|&end| end <= row);
    let rows = list.delegate_mut().row_selection_mut();
    let before = rows
        .laid
        .filter(|laid| laid.first.size.height == first.size.height);
    let between = before.and_then(|laid| {
        if laid.section == section {
            return laid.between;
        }
        let sections = section as f32 - laid.section as f32;
        Some(f32::from(minus(first.top(), laid.first.top())) / sections)
    });
    rows.laid = Some(LaidRow {
        first,
        section,
        between,
    });
}

/// The focus of `list` shows as no key's from now on ([`RowFocus::cleared`]).
fn list_focus_cleared<D: SelectingListDelegate>(
    list: &mut ListState<D>,
    cx: &mut Context<ListState<D>>,
) {
    if list.delegate_mut().row_selection_mut().focus.cleared() {
        cx.notify();
    }
}

/// A press `event` on `list`'s row `row`: the list takes the focus, a
/// searchable one its query, unless the theme says a press gives it none
/// ([`press_focuses`]), and an enabled row the press
/// ([`RowSelection::pressed`]), which a double click's second is not
/// ([`RowSelection::press_on`]). Where the release chooses
/// ([`Toolkit::waits`]) the press waits for it. Under every
/// toolkit but Qt the left button alone is the row's, under WinUI 3's the
/// right one's too, and there a second click is one more click (windows.md
/// E40), the focus coming at the release, the right button's at its press, as
/// a context menu that opens at it takes the keys and the release. Under
/// GNOME's another button's press and one on a disabled row change nothing,
/// the focus too (gnome-rows.md GN-89.9, GN-89.10); the focus comes to a list
/// of one selectable row at the release, to one of several at the press, the
/// row pressed current then (GN-89.8).
fn list_pressed<D: SelectingListDelegate>(
    list: &mut ListState<D>,
    row: usize,
    event: &MouseDownEvent,
    toolkit: Toolkit,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) {
    // Else the List's own element, round its query and its rows, would take
    // the focus from the query as the press goes on to it.
    window.prevent_default();
    let gnome = toolkit == Toolkit::Gtk;
    let delegate = list.delegate();
    let disabled = delegate
        .row_at(row, cx)
        .is_none_or(|ix| delegate.is_item_disabled(ix, cx));
    if gnome && (!toolkit.answers(event.button) || disabled) {
        return;
    }
    let boxed = list.delegate().row_selection().boxed(toolkit);
    let waits = toolkit.waits(selects_at_press(cx), event.button);
    if press_focuses(cx) && !(waits && (toolkit.focuses_at_release() || boxed)) {
        list.focus(window, cx);
    }
    let rows = list.delegate_mut().row_selection_mut();
    if rows.press_on(row, event, cx) && toolkit != Toolkit::WinUi {
        return;
    }
    if !toolkit.answers(event.button) {
        return;
    }
    if toolkit.focuses_at_release() && event.button == MouseButton::Right {
        let focused = change_list(list, window, cx, |rows, disabled, _| {
            rows.right_pressed(row, &off(disabled))
        });
        if focused {
            if press_focuses(cx) {
                list.focus(window, cx);
            }
            list_reveals(list, row, Duration::ZERO, toolkit, window, cx);
        }
        return;
    }
    if waits {
        rows.held_on(row, event, cx);
        if gnome && !boxed {
            change_list(list, window, cx, |rows, _, _| rows.current.chosen(row, 0));
        }
        return;
    }
    let press = rows.press_held(row, event, cx);
    change_list(list, window, cx, |rows, disabled, (_, first)| {
        rows.chosen_by(toolkit, press, first, &off(disabled));
    });
    if !disabled && list.delegate().row_selection().is_current(row) {
        list_reveals(list, row, Duration::ZERO, toolkit, window, cx);
    }
}

/// A release of `button` over `list`'s row `row`, which chooses the row
/// where the press waited for it ([`RowSelection::let_go`]), and gives the
/// list the focus where the toolkit's list takes it then.
fn list_released<D: SelectingListDelegate>(
    list: &mut ListState<D>,
    row: usize,
    button: MouseButton,
    toolkit: Toolkit,
    window: &mut Window,
    cx: &mut Context<ListState<D>>,
) {
    let now = cx.background_executor().now();
    let held = change_list(list, window, cx, |rows, disabled, (_, first)| {
        rows.let_go(toolkit, (row, button), first, now, &off(disabled))
    });
    if let Some(held) = held {
        let boxed = list.delegate().row_selection().boxed(toolkit);
        if (toolkit.focuses_at_release() || boxed) && press_focuses(cx) {
            list.focus(window, cx);
        }
        list_reveals(list, row, held, toolkit, window, cx);
    }
}

/// `seen` told of each button's release in the window, over the view or not.
/// Painted after the rows, it hears one after them.
pub(super) fn releases(
    seen: impl Fn(MouseButton, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase.capture() {
                    seen(event.button, window, cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// A row of a [`SelectingListDelegate`]'s list: a [`ListRow`] drawn selected,
/// current and disabled as its delegate's [`RowSelection`] says, whatever
/// the List marks it (`Selectable`), under a theme stating whose item view it
/// is (`list.interaction`); a press on it and a release over it
/// go to that selection, and where it may hold several rows or none a single
/// click confirms no row (`ListDelegate::confirm`), a double click does, as
/// the List's own rule for several (`ListState::multiple`). Under another
/// theme it is the [`ListRow`] the List marks, its presses the List's. A
/// press gives the List no focus where the theme says so
/// (`list.takes_focus_at_press`).
#[derive(IntoElement)]
pub struct SelectRow {
    /// The row's index among its List's rows
    /// ([`SelectingListDelegate::row_of`]).
    at: usize,
    row: ListRow,
    /// Whose rules the delegate's selection draws it by, the List's marks
    /// left out; `None` where the List's draw it.
    owned: Option<Toolkit>,
    /// Whether a single click confirms it.
    confirms: bool,
    press: Option<RowPress>,
    /// What hears each press on it before anything acts on it: no key moved
    /// the focus last.
    any_press: Option<AnyPress>,
    release: Option<RowRelease>,
    drawn: Option<RowDrawn>,
    /// A press on it dragged off it, in GNOME's list of one selectable row.
    stray: Option<gtk::Stray>,
}

impl SelectRow {
    /// `row`, the delegate's row `ix`, for `ListDelegate::render_item`:
    /// selected where `delegate`'s [`RowSelection`] selects it (never a
    /// disabled one, `ListDelegate::is_item_disabled`), ringed as current
    /// while the list has the focus, drawn as its view has the focus or not,
    /// and disabled where the delegate says; under every theme among stripes
    /// where the delegate says so ([`SelectingListDelegate::striped`]).
    pub fn new<D: SelectingListDelegate>(
        delegate: &D,
        ix: IndexPath,
        row: ListRow,
        cx: &mut Context<ListState<D>>,
    ) -> Self {
        let at = delegate.row_of(ix, cx);
        let row = if delegate.striped(cx) {
            row.striped(true)
        } else {
            row
        };
        let Some(toolkit) = view_of(cx) else {
            let keeps_focus: RowPress =
                Rc::new(|_: &MouseDownEvent, window: &mut Window, _: &mut App| {
                    window.prevent_default();
                });
            return Self {
                at,
                row,
                owned: None,
                confirms: true,
                press: (!press_focuses(cx)).then_some(keeps_focus),
                any_press: None,
                release: None,
                drawn: None,
                stray: None,
            };
        };
        let rows = delegate.row_selection();
        let disabled = delegate.is_item_disabled(ix, cx);
        let focused = rows.view_focused();
        let picked = |row: Option<usize>| row.is_some_and(|row| rows.is_selected(row));
        // A header or a footer stands between two sections' rows.
        let follows = ix.row > 0;
        let leads = ix.row.saturating_add(1) < delegate.items_count(ix.section, cx);
        let row = row
            .selected(!disabled && rows.is_selected(at))
            .selected_neighbors(
                follows && picked(at.checked_sub(1)),
                leads && picked(at.checked_add(1)),
            )
            .current(focused && rows.is_current(at))
            .view_focus(rows.focus)
            .view_focused(focused)
            .disabled(disabled);
        let (pressed, released) = (cx.entity().downgrade(), cx.entity().downgrade());
        let press: RowPress = Rc::new(
            move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                let _ = pressed.update(cx, |list, cx| {
                    list_pressed(list, at, event, toolkit, window, cx);
                });
            },
        );
        let release: RowRelease = Rc::new(
            move |event: &MouseUpEvent, window: &mut Window, cx: &mut App| {
                let _ = released.update(cx, |list, cx| {
                    let rows = list.delegate().row_selection();
                    if rows.held_anywhere(toolkit, event.button).is_none() {
                        list_released(list, at, event.button, toolkit, window, cx);
                    }
                });
            },
        );
        let boxed = rows.boxed(toolkit).then(|| gtk::Stray::of(at, cx));
        let list = cx.entity().downgrade();
        let any_press: Rc<dyn Fn(&mut App)> = Rc::new(move |cx: &mut App| {
            let _ = list.update(cx, list_focus_cleared);
        });
        let list = cx.entity().downgrade();
        let drawn: RowDrawn = Box::new(move |place: Bounds<Pixels>, cx: &mut App| {
            let _ = list.update(cx, |list, cx| list_row_drawn(list, at, place, cx));
        });
        Self {
            at,
            row,
            owned: Some(toolkit),
            confirms: rows.mode() == SelectionMode::Single,
            press: Some(press),
            any_press: Some(any_press),
            release: Some(release),
            drawn: Some(drawn),
            stray: boxed,
        }
    }
}

impl Selectable for SelectRow {
    fn selected(mut self, selected: bool) -> Self {
        if self.owned.is_none() {
            self.row = self.row.selected(selected);
        }
        self
    }

    fn is_selected(&self) -> bool {
        self.row.is_selected()
    }

    fn secondary_selected(mut self, selected: bool) -> Self {
        // A right press chooses its row under Qt's rules, and is the List's
        // own under every other.
        if self.owned != Some(Toolkit::Qt) {
            self.row = self.row.secondary_selected(selected);
        }
        self
    }

    fn selected_neighbors(mut self, previous: bool, next: bool) -> Self {
        if self.owned.is_none() {
            self.row = self.row.selected_neighbors(previous, next);
        }
        self
    }
}

impl RenderOnce for SelectRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            at,
            row,
            confirms,
            press,
            any_press,
            release,
            drawn,
            stray,
            ..
        } = self;
        div()
            .id(("native-select-row", at))
            .relative()
            .w_full()
            .when(!confirms, |this| {
                this.on_click(|event, _, cx| {
                    if event.click_count() < 2 {
                        cx.stop_propagation();
                    }
                })
            })
            .when_some(any_press, |this, any_press| {
                this.capture_any_mouse_down(move |_, _, cx| any_press(cx))
            })
            .when_some(press, |this, press| {
                this.on_any_mouse_down(move |event, window, cx| press(event, window, cx))
            })
            .when_some(release, |this, release| {
                this.capture_any_mouse_up(move |event, window, cx| release(event, window, cx))
            })
            .when_some(stray, |this, stray| {
                let clicked = stray.clone();
                this.on_click(move |_, _, cx| {
                    if clicked.over(cx) {
                        cx.stop_propagation();
                    }
                })
                .child(stray.watched())
            })
            .child(row)
            .when_some(drawn, |this, drawn| {
                this.child(
                    canvas(move |place, _, cx| drawn(place, cx), |_, (), _, _| {})
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                )
            })
    }
}

/// A gpui-component `List` over a [`SelectingListDelegate`] that selects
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
/// that shows it; a press scrolls nothing at once, and the theme's wait
/// after it (`timings.row_reveal_wait_ms()`) the row then current is scrolled
/// as little, unless a key the view receives or a scroll ends the wait first
/// (kde-more.md K348, K362, K363). The Menu key opens the delegate's menu ([`SelectingListDelegate::menu_key`]),
/// Shift+F10 none (K1221). While a searchable List's query has the focus,
/// which a press on a row gives it, only Up, Down, Page Up and Page Down are
/// the rows'; after a press beside the rows, which gives the List itself the
/// focus, every key is. A changed text of the query, or count of rows, starts
/// the selection over; as many other rows under the same text, a search's
/// late results, the application tells ([`RowSelection::replaced`]).
///
/// Where the theme states another toolkit's list, the same selection under
/// its rules. `GtkListBox` (gnome-rows.md GN-89.1 to GN-89.10), a list of one
/// selectable row: the keys move and select, with Control move the current row
/// alone; Space and Enter select it and confirm it, Control with Space turns
/// it over, confirming it where it is then selected, Control or Shift with
/// Enter does nothing; Tab and Shift+Tab go a row on and back, selecting it,
/// and off the last and the first one leave, as Control with Tab does at once;
/// the focus coming by Tab goes to the selected row, else selects the first,
/// by Shift+Tab the last; a click of the left button chooses at its release
/// over the row pressed, a press dragged off it choosing none, gives the focus
/// then, and shows a row in view in part whole at once (GN-83.22). One of
/// several rows, whatever the mode, as GNOME's `GtkListView`: the keys select
/// alone, with Shift the range from the anchor in place of the rest, Space,
/// with Control too, turns the row over, with Shift adds it, Enter confirms
/// it and leaves the selection, Ctrl+A selects all and Ctrl+Shift+A none, Tab moves the current
/// row alone and, coming in, to the first row; the press gives the focus and
/// its release, wherever, selects the row alone, with Control turned over,
/// with Shift the range, with both beside the rest. In both a disabled row is
/// passed over, where GTK's keys select it (limits, 'a disabled row of GNOME's
/// lists'), and a press held longer than the double-click time still selects
/// ('a long press in GNOME's lists'). `NsTableView`
/// (macos-rows.md F2I-3.1 to F2I-3.4): Up, Down and Home move and select,
/// End scrolls to the end, the letters typed choose the first row that begins
/// with them ([`SelectingListDelegate::row_text`]); the press chooses, as on macOS 15
/// and 26, or the release over the same row where the theme says so, as on 27
/// (`list.selects_at_press`, MAC-57.22, which goes before every toolkit's own
/// moment), and a row in view in part is scrolled whole after the
/// theme's wait (MAC-48.1), and no focus makes a row current. In either the
/// right button, the Menu key and what no row measured stay the List's.
/// `WinUiListView` (windows.md E36 to E44): Up, Down, Home, End and the page
/// keys move and select, with Control move alone, with Shift where several
/// rows are selected range from the anchor, with both beside what was
/// selected, where one is as without Shift (E109); at an end the view alone
/// scrolls and the key goes on; Space and Enter select the current row,
/// Control with Space turns it over; Ctrl+A selects every row, and none where
/// all are; a click chooses at its release and gives the focus then, the
/// right button's the focus alone; the focus coming by Tab goes to the
/// selected row, where none is to the row that had it last, else the first
/// (E107), and given by code it stays on the row that had it last (E125).
///
/// Under another theme, `list` as it is, the List selecting as it does.
pub struct SelectingList<D: SelectingListDelegate> {
    state: Entity<ListState<D>>,
    list: AnyElement,
}

impl<D: SelectingListDelegate> SelectingList<D> {
    /// `list`, the element drawing the List over `state` (`List::new`,
    /// with whatever round it).
    pub fn new(state: &Entity<ListState<D>>, list: impl IntoElement) -> Self {
        Self {
            state: state.clone(),
            list: list.into_any_element(),
        }
    }
}

impl<D: SelectingListDelegate> RenderOnce for SelectingList<D> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { state, list } = self;
        let Some(toolkit) = view_of(cx) else {
            return div().size_full().child(list);
        };
        super::keys::claim(cx);
        let focus = state.read(cx).focus_handle(cx);
        let holds = focus.contains_focused(window, cx) || list_has_focus(&focus, window, cx);
        let keyboard = window.last_input_was_keyboard();
        let focused = (window.is_window_active() && holds, holds, keyboard);
        let field = query_field(&focus, window, cx);
        state.update(cx, |list, cx| {
            list_drawn(list, focused, field, toolkit, window, cx);
        });
        let (id, rows) = (state.entity_id(), state.downgrade());
        regained(("native-list-regained", id), window, cx, move |cx| {
            let _ = rows.update(cx, list_focus_cleared);
        });
        if toolkit != Toolkit::Qt {
            let (id, rows) = (state.entity_id(), state.downgrade());
            hear_keys(("native-list-heard", id), window, cx, move |stroke, cx| {
                let _ = rows.update(cx, |list, cx| {
                    let rows = list.delegate_mut().row_selection_mut();
                    if rows.key_heard(stroke, toolkit, cx) {
                        cx.notify();
                    }
                });
            });
        }
        let lost = (toolkit == Toolkit::Gtk).then(|| {
            let (id, rows) = (state.entity_id(), state.downgrade());
            losses(("native-list-lost", id), window, cx, move |cx| {
                let _ = rows.update(cx, |list, _| {
                    list.delegate_mut().row_selection_mut().held = None;
                });
            })
        });
        let (typed, pressed) = (state.downgrade(), state.downgrade());
        let (released, drawn) = (state.downgrade(), state.downgrade());
        // macOS' keys end its wait where the list takes them
        // ([`RowSelection::asked`]).
        let waiting = (toolkit == Toolkit::Qt).then(|| (state.downgrade(), focus.clone()));
        // GN-89.5: of several rows GNOME's Enter leaves the selection.
        let boxed = state.read(cx).delegate().row_selection().boxed(toolkit);
        let entered = toolkit
            .enter_asks()
            .filter(|_| toolkit != Toolkit::Gtk || boxed)
            .map(|ask| (ask, state.downgrade(), focus.clone()));
        let menus = (toolkit == Toolkit::WinUi)
            .then(|| (state.downgrade(), state.downgrade(), focus.clone()));
        div()
            .key_context(super::keys::item_rows(toolkit))
            .size_full()
            .when_some(menus, |rows, (shifted, menu, focus)| {
                // windows.md E44: Shift+F10 at its press, the Menu key at
                // its release.
                let menu_focus = focus.clone();
                rows.capture_action(move |_: &ShowContextMenu, window, cx| {
                    if list_has_focus(&focus, window, cx)
                        && shifted
                            .update(cx, |list, cx| list_menu(list, window, cx))
                            .unwrap_or(false)
                    {
                        cx.stop_propagation();
                    }
                })
                .on_key_up(move |event: &KeyUpEvent, window, cx| {
                    if super::table::is_menu_stroke(&event.keystroke)
                        && list_has_focus(&menu_focus, window, cx)
                        && !super::keys::within("Input", window)
                        && menu
                            .update(cx, |list, cx| list_menu(list, window, cx))
                            .unwrap_or(false)
                    {
                        cx.stop_propagation();
                    }
                })
            })
            .when_some(entered, |rows, (ask, entered, focus)| {
                // Before the List's own, which then confirms the row.
                rows.capture_action(move |_: &Confirm, window, cx| {
                    if !list_has_focus(&focus, window, cx) {
                        return;
                    }
                    let _ = entered.update(cx, |list, cx| {
                        list_key(list, ask, window, cx);
                    });
                })
            })
            .capture_any_mouse_down(move |event: &MouseDownEvent, _, cx| {
                let _ = pressed.update(cx, |list, cx| {
                    list.delegate_mut()
                        .row_selection_mut()
                        .press_seen(event, toolkit, cx);
                });
            })
            .when_some(waiting, |rows, (wait, focus)| {
                let focused = move |window: &Window, cx: &App| list_has_focus(&focus, window, cx);
                ended_by_keys(rows, window.modifiers(), focused, move |cx| {
                    let _ = wait.update(cx, |list, _| {
                        list.delegate_mut().row_selection_mut().wait.end();
                    });
                })
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let focused = list_has_focus(&focus, window, cx);
                if toolkit == Toolkit::Gtk {
                    if focused && gtk::list_typed(&typed, event, window, cx) {
                        cx.stop_propagation();
                    }
                    return;
                }
                let enter = shifted(event, "enter", cx).filter(|_| {
                    toolkit == Toolkit::WinUi && focused && !super::keys::within("Input", window)
                });
                if let Some(keep) = enter {
                    let single = typed.update(cx, |list, cx| {
                        let rows = list.delegate().row_selection();
                        let single = rows.mode() == SelectionMode::Single;
                        // windows.md E118: of several rows the range.
                        if !single {
                            let ask = RowAsk::ChooseShifted { keep };
                            list_key(list, ask, window, cx);
                        }
                        single
                    });
                    // windows.md E109: with one row selected as Enter alone.
                    if single.unwrap_or(false) {
                        window.dispatch_action(Box::new(Confirm { secondary: false }), cx);
                    }
                    cx.stop_propagation();
                    return;
                }
                let Some(stroke) = row_stroke(event, focused, true, toolkit, window, cx) else {
                    return;
                };
                let taken = typed.update(cx, |list, cx| match stroke {
                    RowStroke::Ask(ask) => list_key(list, ask, window, cx),
                    RowStroke::Letter(letter) => list_letter(list, &letter, window, cx),
                    RowStroke::All => list_all(list, toolkit, window, cx),
                    RowStroke::Menu => list_menu(list, window, cx),
                });
                if taken.unwrap_or(false) {
                    cx.stop_propagation();
                }
            })
            .child(list)
            .child(wait_sees(move |scale, cx| {
                let _ = drawn.update(cx, |list, _| {
                    let now = Some(list.scroll_handle().offset());
                    let rows = list.delegate_mut().row_selection_mut();
                    rows.wait.drawn(now, scale);
                });
            }))
            .children(lost)
            .child(releases(move |button, window, cx| {
                let _ = released.update(cx, |list, cx| {
                    let held = list.delegate().row_selection();
                    if let Some(row) = held.held_anywhere(toolkit, button) {
                        list_released(list, row, button, toolkit, window, cx);
                    }
                    list.delegate_mut().row_selection_mut().release_seen(button);
                });
            }))
    }
}

// As the crate's `into_element!` writes it, for a generic widget.
impl<D: SelectingListDelegate> IntoElement for SelectingList<D> {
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
/// leaves them ([`RowSelection::remapped`]); the current one's item removed
/// from the tree, another is current as [`RowSelection::removed`] says. It
/// is notified at each change of either.
pub struct TreeSelection {
    rows: RowSelection,
    /// The tree's entries' ids, in their order, when it was last drawn.
    ids: Vec<SharedString>,
    /// The tree these are of, once it was drawn.
    tree: Option<WeakEntity<TreeState>>,
    /// Whether a row has drawn its [`TreeArrow`].
    arrows: bool,
    /// Whether the rows draw the theme's arrow.
    leads: bool,
    /// The row whose arrow the last press was on, and whether that press was
    /// let go there.
    arrow: Option<(usize, bool)>,
    slide: TreeSlide,
}

impl TreeSelection {
    /// Nothing current nor selected, selecting rows in `mode`.
    #[must_use]
    pub fn new(mode: SelectionMode) -> Self {
        let mut rows = RowSelection::new(mode);
        rows.tree = true;
        Self {
            rows,
            ids: Vec::new(),
            tree: None,
            arrows: false,
            leads: false,
            arrow: None,
            slide: TreeSlide::default(),
        }
    }

    /// Whether the rows' folders have an arrow to press.
    fn has_arrows(&self) -> bool {
        self.leads || self.arrows
    }

    /// Whether the press held now is on the arrow of row `row`.
    fn on_arrow(&self, row: usize) -> bool {
        self.arrow == Some((row, false))
    }

    /// Whether a click that ends on row `row` turns its folder, where only
    /// the arrow does ([`arrow_alone`]), at its release: in a tree whose rows
    /// draw none each click does, as the pointer would reach no folder else.
    fn turned_by_click(&mut self, row: usize) -> bool {
        !self.has_arrows() || self.arrow.take() == Some((row, true))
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

    /// Whether the current row's item is no more in `tree`, whose entries
    /// are now `ids`: neither among them nor in a closed folder.
    fn current_gone(&self, ids: &[SharedString], tree: &TreeState) -> bool {
        let Some(id) = self.rows.current().and_then(|row| self.ids.get(row)) else {
            return false;
        };
        !ids.contains(id)
            && !(0..)
                .map_while(|row| tree.entry(row))
                .filter(|entry| entry.is_root())
                .any(|root| root.item().ancestors(id).is_some())
    }

    /// The tree about to be drawn with the entries `ids`, its own selected
    /// entry `own`, `focused` how it has the focus
    /// ([`RowSelection::seen_under`]): the current row and the selection follow their items
    /// ([`TreeSelection::follow`], `gone`); an entry the
    /// tree selected since without them, by its own Left and Right among the
    /// same entries or by the application before the first frame, is chosen
    /// ([`RowSelection::chosen`]); with the focus and no current row the
    /// first enabled one is current ([`RowSelection::seen`]).
    fn drawn(
        &mut self,
        ids: Vec<SharedString>,
        gone: bool,
        own: Option<usize>,
        (toolkit, focused): (Toolkit, Focused),
        disabled: &dyn Fn(usize) -> bool,
    ) {
        let stands = self.ids.is_empty() || ids == self.ids;
        let rows = ids.len();
        // The application may have put another selection in
        // ([`TreeSelection::rows_mut`]).
        self.rows.tree = true;
        self.follow(ids, gone, disabled);
        let moved = stands && own.map(tree_index) != self.rows.own;
        if let Some(row) = own.filter(|_| moved) {
            self.rows.chosen(row, disabled);
            let (_, _, keyboard) = focused;
            self.rows.focus.moved(keyboard);
        }
        self.rows.seen_under(toolkit, focused, rows, disabled);
        self.rows.own = self.rows.current().map(tree_index);
    }

    /// The tree's entries are now `ids`: the current row and the selection
    /// follow their items by id. Where the current one's is `gone` from the
    /// tree ([`TreeSelection::current_gone`]) and others still stand, the
    /// current row is the one [`RowSelection::removed`] chooses among the
    /// visible rows (measured in a table and a list, kde-more.md K1262,
    /// K1278, under `Single` in a tree of one level, K280); where none
    /// stands, the tree's items are others, and none is.
    fn follow(&mut self, ids: Vec<SharedString>, gone: bool, disabled: &dyn Fn(usize) -> bool) {
        if ids == self.ids {
            return;
        }
        let map: Vec<Option<usize>> = {
            let at: HashMap<&SharedString, usize> =
                ids.iter().enumerate().map(|(row, id)| (id, row)).collect();
            self.ids.iter().map(|id| at.get(id).copied()).collect()
        };
        let current = self.rows.current();
        let rows = ids.len();
        self.rows.remapped(|row| map.get(row).copied().flatten());
        self.ids = ids;
        let stand = map.iter().any(Option::is_some);
        if let Some(row) = current.filter(|_| gone && stand) {
            // After the nearest row above that stands, else the first.
            let above = map.iter().take(row).rev().flatten().next();
            let place = above
                .map(|above| above.saturating_add(1))
                .unwrap_or_default();
            self.rows.current.chosen(place, 0);
            self.rows.current_removed(place, 1, rows, disabled);
        }
    }
}

/// A tree's visible row `row` as [`RowSelection::own`] keeps it: a tree has
/// one section.
fn tree_index(row: usize) -> IndexPath {
    IndexPath::default().row(row)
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
    let handle = tree.read(cx).scroll_handle();
    let places = RowPlaces::even(handle, disabled.len());
    let view = rows_in_view(handle, places, disabled.len());
    let gone = selection.read(cx).current_gone(&ids, tree.read(cx));
    let (out, current) = selection.update(cx, |selection, cx| {
        let before = selection.rows.clone();
        selection.follow(ids, gone, &off(&disabled));
        let out = change(&mut selection.rows, &disabled, view);
        selection.rows.own = selection.rows.current().map(tree_index);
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
/// Enter, Left and Right open, close and leave (gpui-base's, kept, the row
/// Left or Right goes to chosen as by a plain key), and the one of Left and
/// Right that opens a folder goes from an open one to its first child
/// (kde-more.md K256; to a disabled one not measured: nowhere), each with
/// Control as without it (K256). Up, Down,
/// Home, End, Page Up and Page Down, Space, Ctrl+A and the presses as a
/// [`SelectingList`]'s. Each row is the [`ListRow`] `row` gives, drawn
/// selected, current and disabled as the selection and the entry say, and as
/// a tree's ([`ListRow::tree`]): its indentation, its arrow and its branch
/// lines are the theme's (`tree`), and the application lays none, unless it
/// says it does ([`SelectingTree::own_lead`]) or the theme states none. The
/// Menu key opens the menu [`SelectingTree::menu_key`] gives, Shift+F10 none
/// (kde-more.md K1221).
///
/// Where the theme states when a tree's arrow turns its folder
/// (`tree.toggles_at_press`), a press on the arrow's box does, or its
/// release, whatever key is held, and the selection and the current row
/// stay (kde-more.md K1304, K1308; gnome-rows.md GN-95; windows.md E153); a
/// click on the rest of the row only selects, and under Qt's rules a double
/// click there turns the folder (K1304). Under a theme that leaves it
/// unstated, and in a tree whose rows draw no arrow, a plain click anywhere
/// on a folder opens or closes it, as gpui-base's tree does, and one with
/// Shift or Control edits the selection alone. A disabled entry's folder
/// stays as it is, as gpui-base has it, where Qt's arrow turns it too
/// (K1306). The folder's rows come and go as `tree.rows_transition` says,
/// at once where the application asks for less motion.
///
/// Where the theme states another toolkit's view, its keys and presses are a
/// [`SelectingList`]'s there, its entries' labels what letters choose by; its
/// Left and Right open, close and leave as gpui-base's, which are macOS's
/// (macos-rows.md F2I-4.1) but that neither goes from an open folder to its
/// first child, as WinUI 3's does here (windows.md E153). GNOME's tree is its
/// list of several rows, whatever the mode,
/// whose plain Left and Right do nothing (gnome-rows.md GN-89.11): plus,
/// asterisk and Shift with the key towards the row's end open the current
/// folder, minus and Shift with the other close it, Control with Space turns
/// it over; a click turns it on its arrow alone, the focus coming to the row
/// at the press (GN-89.12). Under another theme the tree as gpui-component's,
/// each row marked as it marks it.
#[derive(IntoElement)]
pub struct SelectingTree {
    state: Entity<TreeState>,
    selection: Entity<TreeSelection>,
    row: TreeRow,
    /// Where a row's cell starts where the application lays what stands
    /// before it ([`SelectingTree::own_lead`]).
    lead: Option<TreeLead>,
    menu: Option<TreeMenu>,
}

/// The row a [`SelectingTree`] is given for an entry.
type TreeRow = Rc<dyn Fn(usize, &TreeEntry, &mut Window, &mut App) -> ListRow>;

/// Where an entry's cell starts, from its row's leading edge.
type TreeLead = Rc<dyn Fn(&TreeEntry) -> Pixels>;

/// Opens a tree's menu at the place given; whether one opened.
type OpenMenu = Rc<dyn Fn(KeyMenuPlace, &mut Window, &mut App) -> bool>;

/// What the Menu key opens in a [`SelectingTree`]
/// ([`SelectingTree::menu_key`]).
#[derive(Clone)]
struct TreeMenu {
    lead: Option<TreeLead>,
    open: OpenMenu,
}

impl SelectingTree {
    /// The tree over `state`, its selection kept in `selection`, its row
    /// `ix` for the entry `entry` the [`ListRow`] `row` gives.
    ///
    /// `row` takes what it draws from `entry`, not from rows of its own at
    /// `ix`: while a folder's rows slide away (`tree.rows_transition`) it is
    /// asked for them too, with the `ix` each had, which is another row's by
    /// then or past the last one. It is also asked twice in a frame for a row
    /// on its way, and what it lays in such a row hears no pointer.
    pub fn new(
        state: &Entity<TreeState>,
        selection: &Entity<TreeSelection>,
        row: impl Fn(usize, &TreeEntry, &mut Window, &mut App) -> ListRow + 'static,
    ) -> Self {
        Self {
            state: state.clone(),
            selection: selection.clone(),
            row: Rc::new(row),
            lead: None,
            menu: None,
        }
    }

    /// The rows lay their indentation and draw their folders' arrows
    /// themselves, as [`TreeArrow`]s, under every theme: the tree adds none
    /// of the theme's. An entry's cell starts `start` past its row's leading
    /// edge.
    #[must_use]
    pub fn own_lead(mut self, start: impl Fn(&TreeEntry) -> Pixels + 'static) -> Self {
        self.lead = Some(Rc::new(start));
        self
    }

    /// The Menu key pressed while the tree has the focus, under a theme
    /// stating Qt's item views, or under one stating WinUI 3's the Menu key
    /// released or Shift+F10 pressed (windows.md E44): `open` is given where and for which row the
    /// application opens its context menu ([`KeyMenuPlace`]; kde-more.md K1218
    /// to K1220, K1223), the centre of the current entry's cell: past its
    /// arrow's box where the theme has the row's highlight begin there, else
    /// the row, or where [`SelectingTree::own_lead`] says. Whether `open`
    /// opened one; else the key goes on to what holds the tree.
    #[must_use]
    pub fn menu_key(
        mut self,
        open: impl Fn(KeyMenuPlace, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.menu = Some(TreeMenu {
            lead: None,
            open: Rc::new(open),
        });
        self
    }
}

/// The arrow of a folder's row in a [`SelectingTree`] whose rows lay their
/// indentation and their arrows themselves ([`SelectingTree::own_lead`]),
/// which the application draws and lays in the row it gives: a press on it
/// does what one on the arrow the tree draws else does. Under a theme that
/// states neither GNOME's item views nor when a tree's arrow turns its
/// folder it is a part of its row like the rest. In a tree that draws the
/// theme's arrows it is a second one.
#[derive(IntoElement)]
pub struct TreeArrow {
    selection: WeakEntity<TreeSelection>,
    row: usize,
    arrow: AnyElement,
}

impl TreeArrow {
    /// `arrow`, that of row `row` of the tree `selection` is of.
    pub fn new(selection: &Entity<TreeSelection>, row: usize, arrow: impl IntoElement) -> Self {
        Self {
            selection: selection.downgrade(),
            row,
            arrow: arrow.into_any_element(),
        }
    }
}

impl RenderOnce for TreeArrow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            selection,
            row,
            arrow,
        } = self;
        // An error is a selection gone, and the tree with it.
        let _ = selection.update(cx, |selection, _| selection.arrows = true);
        let area = div().id(("native-tree-arrow", row)).flex_none();
        arrow_presses(area, selection, row).child(arrow)
    }
}

/// `area`, where the arrow of row `row` of the tree `selection` is of takes
/// presses, taking them: the folder turns at the press where the theme
/// states that it does (`tree.toggles_at_press`), else at a click
/// ([`TreeSelection::turned_by_click`]), and the row's own press knows that
/// it was on the arrow. A press let go elsewhere does nothing then. Under
/// Qt's rules a double click turns it once, at its first press (kde-more.md
/// K1311); WinUI counts each press (windows.md E153), and GNOME each click
/// (gnome-rows.md GN-95.6).
pub(super) fn arrow_presses(
    area: gpui::Stateful<gpui::Div>,
    selection: WeakEntity<TreeSelection>,
    row: usize,
) -> gpui::Stateful<gpui::Div> {
    let clicked = selection.clone();
    area.on_any_mouse_down(move |event: &MouseDownEvent, window, cx| {
        let toolkit = view_of(cx);
        let turns = turns_at_press(cx) == Some(true)
            && toolkit.is_some_and(|toolkit| toolkit.turns_by(event.button));
        if !turns && event.button != MouseButton::Left {
            return;
        }
        let second = selection.update(cx, |selection, cx| {
            selection.arrow = Some((row, false));
            toolkit == Some(Toolkit::Qt) && selection.rows.press_on(row, event, cx)
        });
        if turns && !second.unwrap_or_default() {
            turn_folder(&selection, row, window, cx);
        }
    })
    .on_click(move |_, _, cx| {
        if turns_at_press(cx) != Some(true) {
            let _ = clicked.update(cx, |selection, _| {
                selection.arrow = Some((row, true));
            });
        }
    })
}

/// Opens or closes the folder at row `row` of the tree `selection` is of,
/// the current row and the selection following their items: gpui-base's
/// Enter on that row, which is the one way in from outside it. A disabled
/// entry stays as it is.
fn turn_folder(
    selection: &WeakEntity<TreeSelection>,
    row: usize,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(selection) = selection.upgrade() else {
        return;
    };
    let tree = selection.read(cx).tree.as_ref();
    let Some(tree) = tree.and_then(WeakEntity::upgrade) else {
        return;
    };
    let folder = tree
        .read(cx)
        .entry(row)
        .is_some_and(|entry| entry.is_folder() && !entry.is_disabled());
    if !folder {
        return;
    }
    tree.update(cx, |tree, cx| tree.set_selected_index(Some(row), cx));
    let focus = tree.read(cx).focus_handle(cx);
    focus.dispatch_action(&Confirm { secondary: false }, window, cx);
    // An action taken ends the event it was sent from.
    cx.propagate();
    change_tree(&selection, &tree, cx, |_, _, _| {});
}

/// The Menu key in the tree over `tree` whose selection `selection` keeps:
/// whether a menu opened.
fn tree_menu(
    menu: &TreeMenu,
    selection: &WeakEntity<TreeSelection>,
    tree: &WeakEntity<TreeState>,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let (Some(selection), Some(tree)) = (selection.upgrade(), tree.upgrade()) else {
        return false;
    };
    let current = selection.read(cx).rows.current();
    let state = tree.read(cx);
    let places = TreePlace::all(state);
    let rows = places.len();
    let start = current
        .and_then(|row| match &menu.lead {
            Some(lead) => state.entry(row).map(|entry| lead(entry)),
            None => tree_cell_start(*places.get(row)?, window, cx),
        })
        .unwrap_or_default();
    let handle = state.scroll_handle();
    // The entries lie one under the other from the view's top, each as high.
    let laid = handle.0.borrow().last_item_size;
    let first = laid.filter(|_| rows > 0).map(|laid| {
        let high = times(laid.contents.height, 1. / rows as f32);
        Bounds::new(Point::default(), gpui::size(laid.item.width, high))
    });
    let at = key_menu(handle, first, current, start, window, cx);
    (menu.open)(at, window, cx)
}

/// `ask`, a key's, in the tree over `tree` whose selection `selection`
/// keeps ([`RowSelection::asked`]): a row the current row moved to is
/// scrolled into view, the least that shows it. Whether the tree took the
/// key.
fn tree_key(
    selection: &WeakEntity<TreeSelection>,
    tree: &WeakEntity<TreeState>,
    ask: RowAsk,
    cx: &mut App,
) -> bool {
    let (Some(selection), Some(tree)) = (selection.upgrade(), tree.upgrade()) else {
        return false;
    };
    let (current, state) = (selection.read(cx).rows.current(), tree.read(cx));
    let count = (0..).map_while(|row| state.entry(row)).count();
    let places = RowPlaces::even(state.scroll_handle(), count);
    let page_row = page_row_of(ask, state.scroll_handle(), places, current);
    let (act, rows) = change_tree(&selection, &tree, cx, |rows, disabled, (page, _)| {
        let act = rows.asked(ask, (disabled.len(), page), page_row, &off(disabled));
        (act, disabled.len())
    });
    let (shown, taken) = shown_after(ask, act, rows);
    if let Some(row) = shown {
        tree_shows(&tree, row, cx);
    }
    taken
}

/// `tree`'s row `row` scrolled into view, the least that shows it.
fn tree_shows(tree: &Entity<TreeState>, row: usize, cx: &mut App) {
    tree.update(cx, |tree, cx| {
        tree.scroll_to_item(row, ScrollStrategy::Nearest);
        cx.notify();
    });
}

/// `letter` typed in the tree ([`RowSelection::letter`]), by its entries'
/// labels: the row it chose is scrolled into view. Whether there is a tree.
fn tree_letter(
    selection: &WeakEntity<TreeSelection>,
    tree: &WeakEntity<TreeState>,
    letter: &str,
    cx: &mut App,
) -> bool {
    let (Some(selection), Some(tree)) = (selection.upgrade(), tree.upgrade()) else {
        return false;
    };
    let state = tree.read(cx);
    let texts: Vec<Option<SharedString>> = (0..)
        .map_while(|row| state.entry(row))
        .map(|entry| (!entry.is_disabled()).then(|| entry.item().label.clone()))
        .collect();
    let chosen = change_tree(&selection, &tree, cx, |rows, _, _| {
        rows.letter(letter, &texts)
    });
    if let Some(row) = chosen {
        tree_shows(&tree, row, cx);
    }
    true
}

/// The focus of the tree of `selection` shows as no key's from now on
/// ([`RowFocus::cleared`]).
fn tree_focus_cleared(selection: &mut TreeSelection, cx: &mut Context<TreeSelection>) {
    if selection.rows.focus.cleared() {
        cx.notify();
    }
}

/// A release of `button` over the tree's row `row` ([`RowSelection::let_go`]):
/// a row it chose is shown whole as a list's ([`list_reveals`]).
fn tree_released(
    selection: &WeakEntity<TreeSelection>,
    tree: &WeakEntity<TreeState>,
    (row, button): (usize, MouseButton),
    toolkit: Toolkit,
    window: &mut Window,
    cx: &mut App,
) {
    let (Some(rows), Some(state)) = (selection.upgrade(), tree.upgrade()) else {
        return;
    };
    let now = cx.background_executor().now();
    let held = change_tree(&rows, &state, cx, |rows, disabled, (_, first)| {
        rows.let_go(toolkit, (row, button), first, now, &off(disabled))
    });
    let Some(held) = held else {
        return;
    };
    if toolkit.focuses_at_release() && press_focuses(cx) {
        state.update(cx, |tree, cx| tree.focus(window, cx));
    }
    tree_reveals(&rows, &state, row, held, toolkit, window, cx);
}

/// The row of a tree whose press its release chooses wherever that is
/// ([`RowSelection::held_anywhere`]).
fn tree_held(
    selection: &WeakEntity<TreeSelection>,
    toolkit: Toolkit,
    button: MouseButton,
    cx: &App,
) -> Option<usize> {
    selection
        .upgrade()?
        .read(cx)
        .rows
        .held_anywhere(toolkit, button)
}

/// The tree's row `row`, chosen by a press `held` ago, shown whole as a
/// list's ([`list_reveals`]).
fn tree_reveals(
    rows: &Entity<TreeSelection>,
    state: &Entity<TreeState>,
    row: usize,
    held: Duration,
    toolkit: Toolkit,
    window: &Window,
    cx: &mut App,
) {
    let Some(left) = reveal_left(toolkit, held, cx) else {
        return;
    };
    if left.is_zero() {
        tree_shows(state, row, cx);
        return;
    }
    let at = Some(state.read(cx).scroll_handle().offset());
    let wait = rows.update(cx, |selection, _| selection.rows.wait.begin(toolkit, at));
    let (selection, tree) = (rows.downgrade(), state.downgrade());
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(left).await;
            // An error is a window or a selection gone, and the wait with it.
            let _ = cx.update(|_, cx| {
                let row = selection.update(cx, |selection, _| selection.rows.revealed(wait));
                if let (Ok(Some(row)), Some(tree)) = (row, tree.upgrade()) {
                    tree_shows(&tree, row, cx);
                }
            });
        })
        .detach();
}

/// Ctrl+A in the tree: whether it took the key.
fn tree_all(
    selection: &WeakEntity<TreeSelection>,
    tree: &WeakEntity<TreeState>,
    toolkit: Toolkit,
    cx: &mut App,
) -> bool {
    let (Some(selection), Some(tree)) = (selection.upgrade(), tree.upgrade()) else {
        return false;
    };
    change_tree(&selection, &tree, cx, |rows, disabled, _| {
        rows.all_under(toolkit, disabled.len(), &off(disabled))
    })
}

/// The action of Left or of Right where `event` is that key with Control,
/// which changes nothing in a tree: the current row and the selection move
/// as without it (kde-more.md K256, which names no selection mode of its
/// tree). `None` for another key, and with Alt or Shift.
fn tree_side(event: &KeyDownEvent, cx: &App) -> Option<Box<dyn Action>> {
    let stroke = &event.keystroke;
    let m = stroke.modifiers;
    if m.alt || m.shift || !m.secondary(cx) {
        return None;
    }
    match stroke.key.as_str() {
        "left" => Some(Box::new(SelectLeft)),
        "right" => Some(Box::new(SelectRight)),
        _ => None,
    }
}

/// The key that opens a folder, pressed on an open one: its first child is
/// current, chosen as by a plain key, and scrolled into view (kde-more.md
/// K256, windows.md E153). Whether there was one to go to.
fn tree_enter(
    selection: &WeakEntity<TreeSelection>,
    tree: &WeakEntity<TreeState>,
    cx: &mut App,
) -> bool {
    let (Some(selection), Some(tree)) = (selection.upgrade(), tree.upgrade()) else {
        return false;
    };
    let state = tree.read(cx);
    let child = state.selected_index().and_then(|row| {
        let folder = state
            .entry(row)
            .filter(|entry| entry.is_expanded() && !entry.is_disabled())?;
        let child = row.checked_add(1)?;
        let entry = state.entry(child)?;
        (entry.depth() > folder.depth() && !entry.is_disabled()).then_some(child)
    });
    let Some(child) = child else {
        return false;
    };
    change_tree(&selection, &tree, cx, |rows, disabled, _| {
        rows.chosen(child, &off(disabled));
        rows.focus.moved(true);
    });
    tree.update(cx, |tree, cx| {
        tree.scroll_to_item(child, ScrollStrategy::Nearest);
        cx.notify();
    });
    true
}

/// The tree's row `row` opening, by a right press, the menu of the
/// [`super::NativeContextMenu`] round the tree, once the press has done what
/// it does to the rows: component's tree stops the press on each row, with
/// no menu to open too (`tree.rs`, its rows' `context_menu`).
fn menu_passed(row: ListItem) -> ListItem {
    row.on_any_mouse_down(|event: &MouseDownEvent, window, cx| {
        if event.button != MouseButton::Right {
            return;
        }
        if let Some(press) = PassedPress::take(cx) {
            window.defer(cx, move |window, cx| press.open(window, cx));
        }
    })
}

/// How a [`SelectingTree`] draws its rows.
#[derive(Clone, Copy)]
struct TreeRowOf<'a> {
    row: &'a TreeRow,
    selection: &'a WeakEntity<TreeSelection>,
    /// Whether the rows are the tree's: one of a folder that closes is no
    /// more selected nor current.
    stands: bool,
}

impl TreeRowOf<'_> {
    /// Row `ix`, for `entry`, marked as the selection says and standing at
    /// `place` in the tree where the theme's lead is drawn.
    fn drawn(
        self,
        ix: usize,
        entry: &TreeEntry,
        place: Option<TreePlace>,
        window: &mut Window,
        cx: &mut App,
    ) -> ListRow {
        let disabled = entry.is_disabled();
        let marks = self.selection.upgrade().map(|selection| {
            let rows = &selection.read(cx).rows;
            let is_selected = |row: usize| self.stands && rows.is_selected(row);
            let picked = |row: Option<usize>| row.is_some_and(is_selected);
            (
                !disabled && is_selected(ix),
                (picked(ix.checked_sub(1)), picked(ix.checked_add(1))),
                (rows.view_focused(), rows.focus),
                self.stands && rows.is_current(ix),
            )
        });
        let (selected, neighbours, (focused, focus), current) =
            marks.unwrap_or((false, (false, false), (false, RowFocus::default()), false));
        let drawn = (self.row)(ix, entry, window, cx)
            .selected(selected)
            .selected_neighbors(neighbours.0, neighbours.1)
            .current(focused && current)
            .view_focus(focus)
            .view_focused(focused)
            .disabled(disabled);
        match place {
            Some(place) => drawn.tree(place),
            None => drawn,
        }
    }
}

impl RenderOnce for SelectingTree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            selection,
            row,
            lead,
            menu,
        } = self;
        let menu = menu.map(|menu| TreeMenu {
            lead: lead.clone(),
            ..menu
        });
        let places = TreePlace::all(state.read(cx));
        let Some(toolkit) = view_of(cx) else {
            let focuses = press_focuses(cx);
            let tree = Tree::new(&state, move |ix, entry, selected, window, cx| {
                let drawn = row(ix, entry, window, cx).selected(selected);
                let place = places.get(ix).filter(|_| lead.is_none());
                let drawn = match place {
                    Some(place) => drawn.tree(*place),
                    None => drawn,
                };
                menu_passed(ListItem::from(drawn)).when(!focuses, |item| {
                    item.on_any_mouse_down(|_, window, _| window.prevent_default())
                })
            });
            return div().size_full().child(tree);
        };
        let (leads, motion) = match ThemeSource::of(cx) {
            Some(ThemeSource::Next(r)) => (
                lead.is_none() && TreeLook::stated(r),
                Motion::drawn(r.tree.rows_transition),
            ),
            None => (false, None),
        };
        let motion = motion.filter(|_| !cx.reduce_motion());
        super::keys::claim(cx);
        let focus = state.read(cx).focus_handle(cx);
        let holds = focus.contains_focused(window, cx);
        let keyboard = window.last_input_was_keyboard();
        let focused = (window.is_window_active() && holds, holds, keyboard);
        let (ids, disabled) = tree_rows(state.read(cx));
        let own = state.read(cx).selected_index();
        let gone = selection.read(cx).current_gone(&ids, state.read(cx));
        let of_tree = state.downgrade();
        let current = selection.update(cx, |selection, cx| {
            let before = selection.rows.clone();
            (selection.tree, selection.leads) = (Some(of_tree), leads);
            selection.drawn(ids, gone, own, (toolkit, focused), &off(&disabled));
            selection.rows.focus_stands(cx.background_executor().now());
            if selection.rows != before {
                cx.notify();
            }
            selection.rows.current()
        });
        state.update(cx, |tree, cx| {
            if tree.selected_index() != current {
                tree.set_selected_index(current, cx);
            }
            if let Some(row) = current.filter(|_| gone) {
                tree.scroll_to_item(row, ScrollStrategy::Nearest);
            }
        });
        let (id, rows) = (selection.entity_id(), selection.downgrade());
        regained(("native-tree-regained", id), window, cx, move |cx| {
            let _ = rows.update(cx, tree_focus_cleared);
        });
        let now = cx.background_executor().now();
        // Read beside the selection that keeps it: neither is the other's.
        let mut slide = selection.update(cx, |selection, _| std::mem::take(&mut selection.slide));
        let sliding = slide.frame(state.read(cx), &places, motion, now);
        selection.update(cx, |selection, _| selection.slide = slide);
        if sliding.is_some() {
            window.request_animation_frame();
        }
        let (rows_selection, rows_tree) = (selection.downgrade(), state.downgrade());
        let tree = Tree::new(&state, move |ix, entry, _, window, cx| {
            let disabled = entry.is_disabled();
            let place = places.get(ix).copied().filter(|_| lead.is_none());
            let of = TreeRowOf {
                row: &row,
                selection: &rows_selection,
                stands: true,
            };
            let drawn = of.drawn(ix, entry, place, window, cx);
            let drawn = match place {
                Some(_) => drawn.arrow_of(rows_selection.clone(), ix),
                None => drawn,
            };
            let sheet = sliding.as_ref().filter(|sliding| sliding.folder == ix);
            let sheet = sheet.map(|sliding: &SlideFrame| {
                sliding.sheet(|slid| {
                    let of = TreeRowOf {
                        stands: slid.stands,
                        ..of
                    };
                    let place = lead.is_none().then_some(slid.place);
                    let drawn = of.drawn(slid.ix, &slid.entry, place, window, cx);
                    ListItem::from(drawn).into_any_element()
                })
            });
            let under_sheet = sliding.as_ref().is_some_and(|sliding| ix > sliding.folder);
            let any_press = rows_selection.clone();
            let (pressed_selection, pressed_tree) = (rows_selection.clone(), rows_tree.clone());
            let (released_selection, released_tree) = (rows_selection.clone(), rows_tree.clone());
            let clicked = rows_selection.clone();
            menu_passed(ListItem::from(drawn).children(sheet))
                .when(under_sheet, |item| item.opacity(0.))
                .on_click(move |event, _, cx| {
                    let modifiers = event.modifiers();
                    let turns = !arrow_alone(toolkit, cx)
                        || clicked
                            .update(cx, |selection, _| selection.turned_by_click(ix))
                            .is_ok_and(|turns| turns);
                    if !turns || modifiers.shift || modifiers.secondary(cx) {
                        cx.stop_propagation();
                    }
                })
                .capture_any_mouse_down(move |_, _, cx| {
                    let _ = any_press.update(cx, tree_focus_cleared);
                })
                .on_any_mouse_down(move |event: &MouseDownEvent, window, cx| {
                    let (Some(selection), Some(tree)) =
                        (pressed_selection.upgrade(), pressed_tree.upgrade())
                    else {
                        return;
                    };
                    let waits = toolkit.waits(selects_at_press(cx), event.button);
                    let gnome = toolkit == Toolkit::Gtk;
                    // GN-89.9, GN-89.10: nobody's press.
                    if gnome && (!toolkit.answers(event.button) || disabled) {
                        window.prevent_default();
                        return;
                    }
                    if press_focuses(cx) && !(waits && toolkit.focuses_at_release()) {
                        tree.update(cx, |tree, cx| tree.focus(window, cx));
                    } else {
                        window.prevent_default();
                    }
                    // On its arrow: the selection stays, and but under
                    // GNOME's rules, where the focus comes to the row
                    // (GN-89.12), the current row does.
                    let alone = arrow_alone(toolkit, cx);
                    if alone && selection.read(cx).on_arrow(ix) {
                        if gnome {
                            change_tree(&selection, &tree, cx, |rows, _, _| {
                                rows.current.chosen(ix, 0);
                            });
                        }
                        return;
                    }
                    let double = selection
                        .update(cx, |selection, cx| selection.rows.press_on(ix, event, cx));
                    // kde-more.md K1304: with any key held.
                    if double
                        && toolkit == Toolkit::Qt
                        && event.button == MouseButton::Left
                        && alone
                        && selection.read(cx).has_arrows()
                    {
                        turn_folder(&selection.downgrade(), ix, window, cx);
                        return;
                    }
                    if (double && toolkit != Toolkit::WinUi) || !toolkit.answers(event.button) {
                        return;
                    }
                    if toolkit.focuses_at_release() && event.button == MouseButton::Right {
                        let focused = change_tree(&selection, &tree, cx, |rows, disabled, _| {
                            rows.right_pressed(ix, &off(disabled))
                        });
                        if focused {
                            if press_focuses(cx) {
                                tree.update(cx, |tree, cx| tree.focus(window, cx));
                            }
                            let held = Duration::ZERO;
                            tree_reveals(&selection, &tree, ix, held, toolkit, window, cx);
                        }
                        return;
                    }
                    if waits {
                        selection.update(cx, |selection, cx| {
                            selection.rows.held_on(ix, event, cx);
                        });
                        if gnome {
                            change_tree(&selection, &tree, cx, |rows, _, _| {
                                rows.current.chosen(ix, 0);
                            });
                        }
                        return;
                    }
                    let press = selection.read(cx).rows.press_held(ix, event, cx);
                    change_tree(&selection, &tree, cx, |rows, disabled, (_, first)| {
                        rows.chosen_by(toolkit, press, first, &off(disabled));
                    });
                    if !disabled && selection.read(cx).rows.is_current(ix) {
                        let held = Duration::ZERO;
                        tree_reveals(&selection, &tree, ix, held, toolkit, window, cx);
                    }
                })
                .capture_any_mouse_up(move |event: &MouseUpEvent, window, cx| {
                    let (selection, tree) = (&released_selection, &released_tree);
                    if tree_held(selection, toolkit, event.button, cx).is_none() {
                        tree_released(selection, tree, (ix, event.button), toolkit, window, cx);
                    }
                })
        });
        let (typed_selection, typed_tree) = (selection.downgrade(), state.downgrade());
        let pressed = selection.downgrade();
        let (released, released_over) = (selection.downgrade(), state.downgrade());
        let (drawn, drawn_over) = (selection.downgrade(), state.downgrade());
        let waiting = (toolkit == Toolkit::Qt).then(|| (selection.downgrade(), focus.clone()));
        if toolkit != Toolkit::Qt {
            let (id, rows) = (selection.entity_id(), selection.downgrade());
            hear_keys(("native-tree-heard", id), window, cx, move |stroke, cx| {
                let _ = rows.update(cx, |selection, cx| {
                    if selection.rows.key_heard(stroke, toolkit, cx) {
                        cx.notify();
                    }
                });
            });
        }
        let lost = (toolkit == Toolkit::Gtk).then(|| {
            let (id, rows) = (selection.entity_id(), selection.downgrade());
            losses(("native-tree-lost", id), window, cx, move |cx| {
                let _ = rows.update(cx, |selection, _| selection.rows.held = None);
            })
        });
        // Before gpui-base's own Left and Right, which do nothing there.
        let enter = {
            let (selection, tree) = (selection.downgrade(), state.downgrade());
            let focus = focus.clone();
            move |right: bool, window: &mut Window, cx: &mut App| {
                if matches!(toolkit, Toolkit::Qt | Toolkit::WinUi)
                    && focus.is_focused(window)
                    && right != LayoutDirection::global(cx).is_rtl()
                    && tree_enter(&selection, &tree, cx)
                {
                    cx.stop_propagation();
                }
            }
        };
        let enter_left = enter.clone();
        // windows.md E44: Shift+F10 at its press, the Menu key at its release.
        let menus = menu.as_ref().filter(|_| toolkit == Toolkit::WinUi);
        let menus = menus.map(|menu| {
            let (menu, selection, tree) = (menu.clone(), selection.downgrade(), state.downgrade());
            let focus = focus.clone();
            move |window: &mut Window, cx: &mut App| {
                if focus.is_focused(window) && tree_menu(&menu, &selection, &tree, window, cx) {
                    cx.stop_propagation();
                }
            }
        });
        div()
            .key_context(super::keys::item_rows(toolkit))
            .size_full()
            .when_some(menus, |rows, opens| {
                let released = opens.clone();
                rows.capture_action(move |_: &ShowContextMenu, window, cx| opens(window, cx))
                    .on_key_up(move |event: &KeyUpEvent, window, cx| {
                        if super::table::is_menu_stroke(&event.keystroke) {
                            released(window, cx);
                        }
                    })
            })
            .capture_action(move |_: &SelectRight, window, cx| enter(true, window, cx))
            .capture_action(move |_: &SelectLeft, window, cx| enter_left(false, window, cx))
            .capture_any_mouse_down(move |event: &MouseDownEvent, _, cx| {
                let _ = pressed.update(cx, |selection, cx| {
                    selection.arrow = None;
                    selection.rows.press_seen(event, toolkit, cx);
                });
            })
            .when_some(waiting, |rows, (wait, focus)| {
                let focused = move |window: &Window, _: &App| focus.is_focused(window);
                ended_by_keys(rows, window.modifiers(), focused, move |cx| {
                    let _ = wait.update(cx, |selection, _| selection.rows.wait.end());
                })
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let focused = focus.is_focused(window);
                if toolkit == Toolkit::Gtk {
                    let of = (&typed_selection, &typed_tree);
                    if focused && gtk::tree_typed(of, event, window, cx) {
                        cx.stop_propagation();
                    }
                    return;
                }
                let sides = focused && toolkit == Toolkit::Qt;
                if let Some(action) = tree_side(event, cx).filter(|_| sides) {
                    window.dispatch_action(action, cx);
                    cx.stop_propagation();
                    return;
                }
                let taken = match row_stroke(event, focused, false, toolkit, window, cx) {
                    Some(RowStroke::Ask(ask)) => tree_key(&typed_selection, &typed_tree, ask, cx),
                    Some(RowStroke::Letter(letter)) => {
                        tree_letter(&typed_selection, &typed_tree, &letter, cx)
                    }
                    Some(RowStroke::All) => tree_all(&typed_selection, &typed_tree, toolkit, cx),
                    Some(RowStroke::Menu) => menu.as_ref().is_some_and(|menu| {
                        tree_menu(menu, &typed_selection, &typed_tree, window, cx)
                    }),
                    None => false,
                };
                if taken {
                    cx.stop_propagation();
                }
            })
            .child(tree)
            .child(wait_sees(move |scale, cx| {
                let Some(tree) = drawn_over.upgrade() else {
                    return;
                };
                let now = Some(tree.read(cx).scroll_handle().offset());
                let _ = drawn.update(cx, |selection, _| selection.rows.wait.drawn(now, scale));
            }))
            .children(lost)
            .child(releases(move |button, window, cx| {
                if let Some(row) = tree_held(&released, toolkit, button, cx) {
                    let tree = &released_over;
                    tree_released(&released, tree, (row, button), toolkit, window, cx);
                }
                let _ = released.update(cx, |selection, _| selection.rows.release_seen(button));
            }))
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

    /// A press on a selected row whose release lay over no row is over at
    /// the next press, here on no row: the release over the selected row
    /// then drops nothing.
    #[test]
    fn a_release_off_the_rows_ends_the_press_before_it() {
        let mut s = clicked(SelectionMode::Extended, 1);
        s.pressed(3, press(MouseButton::Left, false, true), Some(0), &none);
        s.pressed(1, left(), Some(0), &none);
        s.pressed_anywhere();
        s.released(1, MouseButton::Left);
        assert_eq!(s.rows(), [1, 3]);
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

    /// K362: rows inserted during the wait a press started leave it running,
    /// and the row current at its end, moved with its item, is the one shown;
    /// a press on no row leaves it too. macOS' wait, where that is not
    /// measured, they end.
    #[test]
    fn rows_inserted_leave_the_wait_running() {
        let mut s = clicked(SelectionMode::Extended, 5);
        let wait = s.wait.begin(Toolkit::Qt, Some(Point::default()));
        s.inserted(0, 2);
        s.pressed_anywhere();
        assert_eq!(s.revealed(wait), Some(7));
        assert_eq!(s.revealed(wait), None, "over");

        let wait = s.wait.begin(Toolkit::AppKit, Some(Point::default()));
        s.inserted(0, 2);
        assert_eq!(s.revealed(wait), None, "macOS'");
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
