//! [`CurrentItem`]: the current item of a list or a table view, which the
//! keys act on, kept as a Qt item view keeps its current index
//! (kde-more.md K271, K273, K274).

/// The current item of a list or a table view: the one the keys act on,
/// apart from the selection, which [`super::ListRow::current`] and a table's
/// [`super::TableParts::cell`] ring while the view has the focus and the
/// item is unselected (kde-more.md K267). It behaves as a Qt item view's
/// current index (kde-more.md K271, K273, measured on `QListWidget` and
/// `QTableWidget` under Breeze):
///
/// - the view taking the focus with no current item, by Tab, Shift+Tab, a
///   program or the window's activation, makes the first item current,
///   unselected ([`CurrentItem::seen`]); a press on the view that takes
///   the focus with no item under it (the empty area below the rows, a
///   scroll bar) makes none current ([`CurrentItem::pressed`]), and no
///   item is current after the rows were replaced
///   ([`CurrentItem::replaced`]), until a key or the focus coming back;
/// - a chosen item, by a click on it or on its column's or row's header,
///   is current ([`CurrentItem::chosen`]), and stays current when its
///   selection is cleared and across the focus leaving and coming back;
/// - the keys ([`CurrentItem::key`]) move it and select the item they move
///   to, or do nothing where the item would not change; with no current
///   item every key that moves makes the first item current and selected,
///   and Space does nothing; Up and Down step over a disabled row
///   ([`CurrentItem::key_skipping`]), and a press on a disabled row leaves
///   no item current ([`CurrentItem::pressed_on_disabled`], K274).
///
/// In a table that selects whole rows the current item is still a cell,
/// and Control with Tab selects its row as Tab does (kde-more.md K274); in
/// one that selects cells Control and Tab move it alone (K271 (5)). In
/// both, Control with Left or Right moves it as Left or Right do and leaves
/// the selection (K256, measured in a table that selects several items or
/// rows; not measured in one that selects one).
///
/// Not measured, and so the connector's own: with no current item a key
/// goes to the first enabled row, and with every row disabled does
/// nothing; Up and Down stop where every row beyond is disabled; the focus
/// makes the first item current even where its row is disabled; Home, End,
/// Page Up, Page Down and Tab do not step over disabled rows.
///
/// Its place is a row and a column, the column the application's own; a
/// list's is always column 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CurrentItem {
    at: Option<(usize, usize)>,
    /// The view took the focus by a press on no item, or its rows were
    /// replaced: no item is made current until the focus leaves.
    held_off: bool,
}

/// A key a view takes, for [`CurrentItem::key`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurrentKey {
    /// One row up.
    Up,
    /// One row down.
    Down,
    /// Left on the screen.
    Left,
    /// Right on the screen.
    Right,
    /// Control and Left in a table: as Left, the selection kept
    /// (kde-more.md K256).
    ControlLeft,
    /// Control and Right in a table: as Right, the selection kept
    /// (kde-more.md K256).
    ControlRight,
    /// A list's first row, a table's first column.
    Home,
    /// A list's last row, a table's last column.
    End,
    /// A page of rows up.
    PageUp,
    /// A page of rows down.
    PageDown,
    /// Space: the current item selected.
    Space,
    /// Control and Space: the current item's selection toggled.
    ControlSpace,
    /// Tab in a table, which keeps it: the next cell along the row, from
    /// a row's last cell the next row's first, from the last cell the first
    /// (kde-more.md K271 (5)).
    Tab {
        /// Shift+Tab: the cell before.
        back: bool,
        /// Without Control: the cell moved to selected.
        select: bool,
    },
}

/// The view a key acts in, for [`CurrentItem::key`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrentView {
    /// How many rows it has.
    pub rows: usize,
    /// How many columns: 1 for a list.
    pub columns: usize,
    /// Whether it is a table, whose Home and End stay in the row and whose
    /// Left, Right and Tab move along it.
    pub table: bool,
    /// How many rows Page Up and Page Down move: those in view, at least 1.
    pub page: usize,
    /// Whether its columns are laid right to left, so that Left goes to
    /// the next column and Right to the one before (kde-more.md K273).
    pub right_to_left: bool,
    /// Whether the current item is selected: in a table that selects whole
    /// rows, its row.
    pub selected: bool,
    /// Whether it is a table that selects whole rows, where Control with
    /// Tab selects as Tab does (kde-more.md K274).
    pub whole_rows: bool,
}

/// What a key asks of the view's selection, for [`CurrentItem::key`]; the
/// current item has already moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurrentAct {
    /// Nothing changes.
    Nothing,
    /// The item at the row and the column is current and is to be selected
    /// alone.
    Select(usize, usize),
    /// The current item moved to the row and the column, the selection as
    /// it was (Control and Tab).
    Moved(usize, usize),
    /// The current item, which stays, is to be unselected.
    Unselect,
}

impl CurrentItem {
    /// The current item's row and column, if one is current.
    pub fn get(&self) -> Option<(usize, usize)> {
        self.at
    }

    /// Whether the item at `row` and `col` is current.
    pub fn is(&self, row: usize, col: usize) -> bool {
        self.at == Some((row, col))
    }

    /// Called as the view is drawn: `focused`, whether it has the focus in
    /// the active window, and `rows`, how many rows it has. A view with the
    /// focus and no current item makes its first item current, unless the
    /// focus came by a press on no item or the rows were replaced since; a
    /// current item past the last row is current no more.
    pub fn seen(&mut self, focused: bool, rows: usize) {
        if self.at.is_some_and(|(row, _)| row >= rows) {
            self.at = None;
        }
        if !focused {
            self.held_off = false;
        } else if self.at.is_none() && !self.held_off && rows > 0 {
            self.at = Some((0, 0));
        }
    }

    /// A press of the pointer on the view, called before the press gives it
    /// the focus: with no current item none is made current until the
    /// focus leaves, or the press chooses an item ([`CurrentItem::chosen`]).
    pub fn pressed(&mut self) {
        if self.at.is_none() {
            self.held_off = true;
        }
    }

    /// The item at `row` and `col` was chosen, by a click or by a header's
    /// section: it is current.
    pub fn chosen(&mut self, row: usize, col: usize) {
        self.at = Some((row, col));
    }

    /// The view's rows were replaced: no item is current, and none is made
    /// current until a key or the focus coming back.
    pub fn replaced(&mut self) {
        self.at = None;
        self.held_off = true;
    }

    /// A press of the pointer on a disabled row: the view takes the focus
    /// with no item current and nothing selected, and none is made current
    /// until a key or the focus coming back (kde-more.md K274 (6)).
    pub fn pressed_on_disabled(&mut self) {
        self.replaced();
    }

    /// `key` pressed in `view`, every row enabled: the current item moved,
    /// and what the view's selection is to do.
    pub fn key(&mut self, key: CurrentKey, view: CurrentView) -> CurrentAct {
        self.key_skipping(key, view, |_| false)
    }

    /// [`CurrentItem::key`] in a view whose rows `disabled` says are
    /// disabled: Up and Down step over them (kde-more.md K274 (6), which
    /// measured one disabled row between two enabled ones); not measured:
    /// where every row beyond is disabled they do nothing, and with no
    /// current item a moving key goes to the first enabled row, with none
    /// enabled nothing.
    pub fn key_skipping(
        &mut self,
        key: CurrentKey,
        view: CurrentView,
        disabled: impl Fn(usize) -> bool,
    ) -> CurrentAct {
        if view.rows == 0 || view.columns == 0 {
            return CurrentAct::Nothing;
        }
        let key = match key {
            CurrentKey::ControlLeft | CurrentKey::ControlRight if !view.table => {
                return CurrentAct::Nothing;
            }
            CurrentKey::Tab { back, .. } if view.whole_rows => {
                CurrentKey::Tab { back, select: true }
            }
            key => key,
        };
        let at = self
            .at
            .filter(|&(row, col)| row < view.rows && col < view.columns);
        let Some((row, col)) = at else {
            return self.first(key, view, disabled);
        };
        let last_row = view.rows.saturating_sub(1);
        let last_col = view.columns.saturating_sub(1);
        // Right to left the screen's left is the next column.
        let forward = |right: bool| right != view.right_to_left;
        let step = |forward: bool| {
            if forward {
                (col < last_col).then(|| col.saturating_add(1))
            } else {
                col.checked_sub(1)
            }
        };
        let enabled = |row: &usize| !disabled(*row);
        let target = match key {
            CurrentKey::Up => ((0..row).rev().find(enabled).unwrap_or(row), col),
            CurrentKey::Down => (
                (row.saturating_add(1)..view.rows)
                    .find(enabled)
                    .unwrap_or(row),
                col,
            ),
            CurrentKey::PageUp => (row.saturating_sub(view.page.max(1)), col),
            CurrentKey::PageDown => (row.saturating_add(view.page.max(1)).min(last_row), col),
            CurrentKey::Home if view.table => (row, 0),
            CurrentKey::Home => (0, col),
            CurrentKey::End if view.table => (row, last_col),
            CurrentKey::End => (last_row, col),
            CurrentKey::Left | CurrentKey::Right if !view.table => (row, col),
            CurrentKey::Left => (row, step(forward(false)).unwrap_or(col)),
            CurrentKey::Right => (row, step(forward(true)).unwrap_or(col)),
            CurrentKey::ControlLeft | CurrentKey::ControlRight => {
                let right = key == CurrentKey::ControlRight;
                let Some(to) = step(forward(right)) else {
                    return CurrentAct::Nothing;
                };
                self.at = Some((row, to));
                return CurrentAct::Moved(row, to);
            }
            CurrentKey::Space if view.selected => return CurrentAct::Nothing,
            CurrentKey::Space => return CurrentAct::Select(row, col),
            CurrentKey::ControlSpace if view.selected => return CurrentAct::Unselect,
            CurrentKey::ControlSpace => return CurrentAct::Select(row, col),
            CurrentKey::Tab { .. } if !view.table => return CurrentAct::Nothing,
            CurrentKey::Tab { back, select } => {
                let target = if back {
                    match (col.checked_sub(1), row.checked_sub(1)) {
                        (Some(col), _) => (row, col),
                        (None, Some(row)) => (row, last_col),
                        (None, None) => (last_row, last_col),
                    }
                } else if col < last_col {
                    (row, col.saturating_add(1))
                } else if row < last_row {
                    (row.saturating_add(1), 0)
                } else {
                    (0, 0)
                };
                self.at = Some(target);
                return if select {
                    CurrentAct::Select(target.0, target.1)
                } else {
                    CurrentAct::Moved(target.0, target.1)
                };
            }
        };
        if target == (row, col) {
            return CurrentAct::Nothing;
        }
        self.at = Some(target);
        CurrentAct::Select(target.0, target.1)
    }

    /// `key` with no current item: a key that moves makes the first item
    /// current and selected (kde-more.md K271 (6)), the first enabled row's
    /// where `disabled` says row 0 is not (not measured); Control with Tab
    /// in a table that selects cells, and Control with Left or Right, make
    /// it current alone (not measured); Space, Control and Space, and a
    /// list's Left, Right and Tab do nothing.
    fn first(
        &mut self,
        key: CurrentKey,
        view: CurrentView,
        disabled: impl Fn(usize) -> bool,
    ) -> CurrentAct {
        let moves = match key {
            CurrentKey::Space | CurrentKey::ControlSpace => false,
            CurrentKey::Left
            | CurrentKey::Right
            | CurrentKey::ControlLeft
            | CurrentKey::ControlRight
            | CurrentKey::Tab { .. } => view.table,
            _ => true,
        };
        let Some(row) = (0..view.rows).find(|&row| !disabled(row)) else {
            return CurrentAct::Nothing;
        };
        if !moves {
            return CurrentAct::Nothing;
        }
        self.at = Some((row, 0));
        self.held_off = false;
        match key {
            CurrentKey::Tab { select: false, .. }
            | CurrentKey::ControlLeft
            | CurrentKey::ControlRight => CurrentAct::Moved(row, 0),
            _ => CurrentAct::Select(row, 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// K271's views: a list of 5 rows, a table of 5 x 3, every row in view.
    const LIST: CurrentView = CurrentView {
        rows: 5,
        columns: 1,
        table: false,
        page: 5,
        right_to_left: false,
        selected: false,
        whole_rows: false,
    };
    const TABLE: CurrentView = CurrentView {
        columns: 3,
        table: true,
        ..LIST
    };
    /// K274's table: 12 rows of 3, selecting whole rows, a page of 5.
    const ROWS: CurrentView = CurrentView {
        rows: 12,
        page: 5,
        whole_rows: true,
        ..TABLE
    };

    /// K274 (1), (2): in a table that selects rows, one key right after the
    /// focus: Control with Tab selects the row as Tab does, Shift and Tab
    /// wraps to the last cell; Control with Right moves alone there and in
    /// a table that selects cells (K256).
    #[test]
    fn a_row_tables_keys_from_the_first_cell() {
        let tab = |back, select| CurrentKey::Tab { back, select };
        let cases = [
            (CurrentKey::Down, CurrentAct::Select(1, 0)),
            (CurrentKey::Right, CurrentAct::Select(0, 1)),
            (CurrentKey::ControlRight, CurrentAct::Moved(0, 1)),
            (CurrentKey::End, CurrentAct::Select(0, 2)),
            (CurrentKey::Left, CurrentAct::Nothing),
            (CurrentKey::Home, CurrentAct::Nothing),
            (CurrentKey::PageUp, CurrentAct::Nothing),
            (tab(false, true), CurrentAct::Select(0, 1)),
            (tab(true, true), CurrentAct::Select(11, 2)),
            (tab(false, false), CurrentAct::Select(0, 1)),
            (CurrentKey::Space, CurrentAct::Select(0, 0)),
            (CurrentKey::ControlSpace, CurrentAct::Select(0, 0)),
            (CurrentKey::PageDown, CurrentAct::Select(5, 0)),
        ];
        for (key, act) in cases {
            let mut item = CurrentItem::default();
            item.seen(true, 12);
            assert_eq!(item.key(key, ROWS), act, "{key:?}");
        }
        let mut item = tabbed_into();
        assert_eq!(
            item.key(CurrentKey::ControlRight, TABLE),
            CurrentAct::Moved(0, 1)
        );
        assert_eq!(item.get(), Some((0, 1)));
        assert_eq!(
            item.key(CurrentKey::ControlRight, LIST),
            CurrentAct::Nothing
        );
    }

    /// K274 (6): Up and Down step over a disabled row; a press on a
    /// disabled row leaves no item current. Not measured: they stop where
    /// every row beyond is disabled, and a key then goes to the first
    /// enabled row.
    #[test]
    fn up_and_down_step_over_disabled_rows() {
        let one = |row: usize| row == 1;
        let mut item = tabbed_into();
        assert_eq!(
            item.key_skipping(CurrentKey::Down, LIST, one),
            CurrentAct::Select(2, 0)
        );
        assert_eq!(
            item.key_skipping(CurrentKey::Up, LIST, one),
            CurrentAct::Select(0, 0)
        );
        assert_eq!(
            item.key_skipping(CurrentKey::Up, LIST, one),
            CurrentAct::Nothing
        );
        item.chosen(3, 0);
        let past = |row: usize| row == 4;
        assert_eq!(
            item.key_skipping(CurrentKey::Down, LIST, past),
            CurrentAct::Nothing
        );
        item.pressed_on_disabled();
        item.seen(true, 5);
        assert_eq!(item.get(), None, "a press on a disabled row");
        let first = |row: usize| row == 0;
        assert_eq!(
            item.key_skipping(CurrentKey::Down, LIST, first),
            CurrentAct::Select(1, 0)
        );
    }

    /// A view focused by Tab with no current item.
    fn tabbed_into() -> CurrentItem {
        let mut item = CurrentItem::default();
        item.seen(true, 5);
        item
    }

    /// K271 (1): the focus with no current item makes the first current,
    /// whatever gave it; a press on no item gives none until the focus
    /// leaves and comes back.
    #[test]
    fn the_focus_makes_the_first_item_current_but_a_press_on_no_item() {
        assert_eq!(tabbed_into().get(), Some((0, 0)));
        let mut item = CurrentItem::default();
        item.seen(false, 5);
        assert_eq!(item.get(), None, "without the focus");
        item.pressed();
        item.seen(true, 5);
        assert_eq!(item.get(), None, "a press on no item");
        item.seen(true, 5);
        assert_eq!(item.get(), None, "while the focus stays");
        item.seen(false, 5);
        item.seen(true, 5);
        assert_eq!(item.get(), Some((0, 0)), "the focus back");
        let mut item = CurrentItem::default();
        item.pressed();
        item.chosen(2, 1);
        item.seen(true, 5);
        assert_eq!(item.get(), Some((2, 1)), "a press on an item chooses it");
        let mut empty = CurrentItem::default();
        empty.seen(true, 0);
        assert_eq!(empty.get(), None, "no rows");
    }

    /// K271 (2), (4): one key right after the Tab.
    #[test]
    fn one_key_from_the_first_item() {
        let cases = [
            (CurrentKey::Down, LIST, CurrentAct::Select(1, 0)),
            (CurrentKey::Up, LIST, CurrentAct::Nothing),
            (CurrentKey::Home, LIST, CurrentAct::Nothing),
            (CurrentKey::End, LIST, CurrentAct::Select(4, 0)),
            (CurrentKey::PageDown, LIST, CurrentAct::Select(4, 0)),
            (CurrentKey::Space, LIST, CurrentAct::Select(0, 0)),
            (CurrentKey::ControlSpace, LIST, CurrentAct::Select(0, 0)),
            (CurrentKey::Down, TABLE, CurrentAct::Select(1, 0)),
            (CurrentKey::End, TABLE, CurrentAct::Select(0, 2)),
            (CurrentKey::PageDown, TABLE, CurrentAct::Select(4, 0)),
            (CurrentKey::Right, TABLE, CurrentAct::Select(0, 1)),
            (CurrentKey::Left, TABLE, CurrentAct::Nothing),
            (CurrentKey::Home, TABLE, CurrentAct::Nothing),
            (CurrentKey::Up, TABLE, CurrentAct::Nothing),
        ];
        for (key, view, act) in cases {
            let mut item = tabbed_into();
            assert_eq!(item.key(key, view), act, "{key:?} in {view:?}");
            let at = match act {
                CurrentAct::Select(row, col) | CurrentAct::Moved(row, col) => (row, col),
                _ => (0, 0),
            };
            assert_eq!(item.get(), Some(at), "{key:?}: the current item");
        }
    }

    /// K271 (2), K273 (4): Control and Space toggle the current item's
    /// selection, which stays current; Space selects it and keeps it.
    #[test]
    fn control_space_toggles_and_space_selects() {
        let mut item = tabbed_into();
        let selected = CurrentView {
            selected: true,
            ..LIST
        };
        assert_eq!(
            item.key(CurrentKey::ControlSpace, LIST),
            CurrentAct::Select(0, 0)
        );
        assert_eq!(
            item.key(CurrentKey::ControlSpace, selected),
            CurrentAct::Unselect
        );
        assert_eq!(item.get(), Some((0, 0)));
        assert_eq!(item.key(CurrentKey::Space, selected), CurrentAct::Nothing);
    }

    /// K271 (3): a chosen item stays current with its selection cleared and
    /// across the focus; Down moves from it.
    #[test]
    fn a_chosen_item_stays_current() {
        let mut item = CurrentItem::default();
        item.chosen(2, 1);
        item.seen(false, 5);
        item.seen(true, 5);
        assert_eq!(item.get(), Some((2, 1)));
        assert_eq!(item.key(CurrentKey::Down, TABLE), CurrentAct::Select(3, 1));
    }

    /// K271 (5): Tab and Shift+Tab move along the row and wrap, selecting;
    /// with Control they move alone.
    #[test]
    fn tab_moves_along_the_row_and_wraps() {
        let tab = |back, select| CurrentKey::Tab { back, select };
        let mut item = CurrentItem::default();
        item.chosen(2, 0);
        assert_eq!(item.key(tab(false, true), TABLE), CurrentAct::Select(2, 1));
        assert_eq!(item.key(tab(false, true), TABLE), CurrentAct::Select(2, 2));
        assert_eq!(item.key(tab(true, true), TABLE), CurrentAct::Select(2, 1));
        item.chosen(1, 2);
        assert_eq!(item.key(tab(false, true), TABLE), CurrentAct::Select(2, 0));
        item.chosen(4, 2);
        assert_eq!(item.key(tab(false, true), TABLE), CurrentAct::Select(0, 0));
        item.chosen(1, 1);
        assert_eq!(item.key(tab(false, false), TABLE), CurrentAct::Moved(1, 2));
        assert_eq!(item.get(), Some((1, 2)));
        assert_eq!(item.key(tab(false, true), LIST), CurrentAct::Nothing);
    }

    /// K271 (6), K273 (5): with no current item every moving key selects
    /// the first item; Space does nothing; replaced rows leave none current.
    #[test]
    fn with_no_current_item_a_moving_key_selects_the_first() {
        let keys = [
            CurrentKey::Down,
            CurrentKey::Up,
            CurrentKey::Home,
            CurrentKey::End,
            CurrentKey::PageDown,
            CurrentKey::Right,
            CurrentKey::Left,
        ];
        for key in keys {
            let mut item = CurrentItem::default();
            assert_eq!(item.key(key, TABLE), CurrentAct::Select(0, 0), "{key:?}");
        }
        let mut item = CurrentItem::default();
        assert_eq!(item.key(CurrentKey::Space, TABLE), CurrentAct::Nothing);
        assert_eq!(item.get(), None);
        let mut item = tabbed_into();
        item.replaced();
        item.seen(true, 5);
        assert_eq!(item.get(), None, "replaced rows");
        assert_eq!(item.key(CurrentKey::Down, LIST), CurrentAct::Select(0, 0));
    }

    /// K273 (3): right to left Left goes to the next column, Right to the
    /// one before; Home is column 0 and End the last.
    #[test]
    fn right_to_left_the_keys_follow_the_screen() {
        let view = CurrentView {
            right_to_left: true,
            ..TABLE
        };
        let mut item = CurrentItem::default();
        item.chosen(1, 1);
        assert_eq!(item.key(CurrentKey::Left, view), CurrentAct::Select(1, 2));
        assert_eq!(item.key(CurrentKey::Left, view), CurrentAct::Nothing);
        assert_eq!(item.key(CurrentKey::Right, view), CurrentAct::Select(1, 1));
        assert_eq!(item.key(CurrentKey::Home, view), CurrentAct::Select(1, 0));
        assert_eq!(item.key(CurrentKey::End, view), CurrentAct::Select(1, 2));
    }
}
