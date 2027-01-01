//! [`CurrentItem`]: the current item of a list or a table view, which the
//! keys act on, kept as a Qt item view keeps its current index
//! (kde-more.md K271, K273 to K276).

/// The current item of a list or a table view: the one the keys act on,
/// apart from the selection, which [`super::ListRow::current`] and a table's
/// [`super::TableParts::cell`] ring while the view has the focus and the
/// item is unselected (kde-more.md K267). It behaves as a Qt item view's
/// current index in a view that selects one item (kde-more.md K271, K273 to
/// K276, measured on `QListWidget` and `QTableWidget` under Breeze, the same
/// on `QListView` and `QTableView` over a model (K279), and at scale 2, in
/// light and right to left (K302); not measured at scale 1.25, nor in light
/// and right to left beyond the cases K302 names):
///
/// - the view taking the focus with no current item, by Tab, Shift+Tab, a
///   program or the window's activation, makes the first enabled row's
///   first item current, unselected ([`CurrentItem::seen_skipping`]), none
///   where every row is disabled; a press on the view that lands on no
///   enabled item (the room below the rows, a scroll bar, a column's
///   header, a disabled row), with any button, changes neither the current
///   item nor the selection, and with none current makes none current
///   ([`CurrentItem::pressed`]), and no item is current after the rows were
///   replaced ([`CurrentItem::replaced`]), until a key or the focus coming
///   back;
/// - a chosen item, by a press of any button on it or a click on its row's
///   header, is current
///   ([`CurrentItem::chosen`]), and stays current when its selection is
///   cleared, across the focus leaving and coming back, and when its row is
///   disabled later;
/// - the keys ([`CurrentItem::key_skipping`]) move it and select the item
///   they move to, or do nothing where the item would not change; with no
///   current item every key that moves, a table's Tab and Shift+Tab with
///   or without Control, and a list's Left and Right with or without
///   Control, make the first enabled row's first item current and
///   selected (K293, K349), and
///   Space does nothing; Up and Down step
///   over disabled rows, and Home, End and the page keys go to the nearest
///   enabled row short of their target; a table's Tab and Shift+Tab step
///   over disabled rows and wrap to the far end's own cell, and leave the
///   table where that cell's row is disabled, or where the table has no
///   rows ([`CurrentAct::Leave`]), or none enabled (not measured, the
///   crate's own, by those two rules); from
///   a disabled current row a table's Left, Right, Home and End, Space and
///   Control and Space do nothing;
/// - rows inserted or removed before it move it with its item
///   ([`CurrentItem::inserted`], [`CurrentItem::removed_skipping`]); its
///   own row removed, the first enabled row after it is current and
///   selected, where none follows the new last row;
/// - a sort or a move of the rows moves it with its item, its selection
///   state kept, and scrolls nothing ([`CurrentItem::reordered`],
///   kde-more.md K289).
///
/// Two of KDE's measured results are taken for defects and not copied
/// (README Limits): a list's Home, End and page keys do nothing where the
/// row they would reach is disabled (K275 (2), (3)), where KDE's table goes
/// to the nearest enabled row short of it, as both views do here; and a
/// table taking the focus while its first row is disabled makes no cell
/// current, so its keys reach no row (K275 (2)), where KDE's list makes its
/// first enabled row current, as both views do here.
///
/// In a table that selects whole rows the current item is still a cell
/// (kde-more.md K274). Control with a key in a list or in such a table
/// makes the cell it reaches current and turns that cell's row over: the
/// row is unselected where it was selected, else selected (K274 (1), (2),
/// K275 (2), (6), K277); in a table that selects one cell Control with a
/// key selects the cell it reaches alone, as the key without Control does,
/// Control and Home the first enabled row's first cell, Control and End
/// the last enabled row's last cell (K294, from a selected and an
/// unselected cell).
///
/// Measured too, and following the rules above: Control with Page Up and
/// Page Down, and a list's Control with Home and End (kde-more.md K290);
/// Tab past two or more disabled rows side by side, and Shift+Tab with the
/// last row disabled (K291); the row taken where every row after a removed
/// current row is disabled (K287); several rows removed at once (K285,
/// K354); with no current item a list's plain Left and Right and its
/// Control with Page Up and Page Down (K349).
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

/// A key a view takes, for [`CurrentItem::key_skipping`]. Control with a
/// key turns the row it reaches over in a list and in a table that selects
/// rows, and selects the cell it reaches in a table that selects cells
/// ([`CurrentItem`]).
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
    /// Control and Up.
    ControlUp,
    /// Control and Down.
    ControlDown,
    /// Control and Left in a table.
    ControlLeft,
    /// Control and Right in a table.
    ControlRight,
    /// A list's first row, a table's first column.
    Home,
    /// A list's last row, a table's last column.
    End,
    /// Control and Home: the first row, in a table its first column.
    ControlHome,
    /// Control and End: the last row, in a table its last column.
    ControlEnd,
    /// A page of rows up.
    PageUp,
    /// A page of rows down.
    PageDown,
    /// Control and Page Up.
    ControlPageUp,
    /// Control and Page Down.
    ControlPageDown,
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
        /// Without Control.
        select: bool,
    },
}

/// The view a key acts in, for [`CurrentItem::key_skipping`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrentView {
    /// How many rows it has.
    pub rows: usize,
    /// How many columns: 1 for a list.
    pub columns: usize,
    /// Whether it is a table, whose Home and End stay in the row and whose
    /// Left, Right and Tab move along it.
    pub table: bool,
    /// How many rows its viewport shows whole, at least 1: a table's Page
    /// Up and Page Down move that many rows (kde-more.md K274 (1), 5 rows
    /// at 5.72 in view), a list's one fewer (K275 (3), at 3 to 9 rows).
    pub page: usize,
    /// Whether its columns are laid right to left, so that Left goes to
    /// the next column and Right to the one before (kde-more.md K273).
    pub right_to_left: bool,
    /// Whether the current item is selected: in a table that selects whole
    /// rows, its row. The view selects one item at most, and makes the item
    /// it selects current, so no other row is selected.
    pub selected: bool,
    /// Whether it is a table that selects whole rows, where Control with a
    /// key turns the row reached over (kde-more.md K274, K275 (6)).
    pub whole_rows: bool,
}

/// What a key asks of the view's selection and focus, for
/// [`CurrentItem::key_skipping`]; the current item has already moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurrentAct {
    /// Nothing changes.
    Nothing,
    /// The item at the row and the column is current and is to be selected
    /// alone.
    Select(usize, usize),
    /// The current item moved to the row and the column, and its row, which
    /// was selected, is to be unselected (Control in a list or a table that
    /// selects rows, kde-more.md K275 (6)).
    MovedUnselect(usize, usize),
    /// The current item, which stays, is to be unselected.
    Unselect,
    /// The view does not take the key, Tab onto a disabled row or in a
    /// table of no rows: the focus goes on to the next widget, or the one
    /// before where `back`, the current item and the selection as they were
    /// (kde-more.md K275 (2), K295).
    Leave {
        /// Shift+Tab.
        back: bool,
    },
}

/// A key's move, Control taken off.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Motion {
    Up,
    Down,
    Left,
    Right,
    RowStart,
    RowEnd,
    First,
    Last,
    PageUp,
    PageDown,
    Tab { back: bool },
}

impl CurrentKey {
    /// The key's move in `view`, and whether Control is held; `None` for
    /// Space and for a key the view does not take (a list's Left, Right
    /// and Tab).
    fn motion(self, view: CurrentView) -> Option<(Motion, bool)> {
        let table = view.table;
        Some(match self {
            Self::Up => (Motion::Up, false),
            Self::Down => (Motion::Down, false),
            Self::ControlUp => (Motion::Up, true),
            Self::ControlDown => (Motion::Down, true),
            Self::Left if table => (Motion::Left, false),
            Self::Right if table => (Motion::Right, false),
            Self::ControlLeft if table => (Motion::Left, true),
            Self::ControlRight if table => (Motion::Right, true),
            Self::Home if table => (Motion::RowStart, false),
            Self::End if table => (Motion::RowEnd, false),
            Self::Home => (Motion::First, false),
            Self::End => (Motion::Last, false),
            Self::ControlHome => (Motion::First, true),
            Self::ControlEnd => (Motion::Last, true),
            Self::PageUp => (Motion::PageUp, false),
            Self::PageDown => (Motion::PageDown, false),
            Self::ControlPageUp => (Motion::PageUp, true),
            Self::ControlPageDown => (Motion::PageDown, true),
            Self::Tab { back, select } if table => (Motion::Tab { back }, !select),
            Self::Left
            | Self::Right
            | Self::ControlLeft
            | Self::ControlRight
            | Self::Tab { .. }
            | Self::Space
            | Self::ControlSpace => return None,
        })
    }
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

    /// [`CurrentItem::seen_skipping`] with every row enabled.
    pub fn seen(&mut self, focused: bool, rows: usize) {
        self.seen_skipping(focused, rows, |_| false);
    }

    /// Called as the view is drawn: `focused`, whether it has the focus in
    /// the active window, `rows`, how many rows it has, and `disabled`,
    /// which of them are disabled. A view with the focus and no current
    /// item makes its first enabled row's first item current, unselected,
    /// none where every row is disabled (kde-more.md K271 (1), K275 (2),
    /// (4)), unless the focus came by a press on no item or the rows were
    /// replaced since; a current item past the last row is current no more.
    /// A current row disabled later stays current (K275 (5)).
    pub fn seen_skipping(&mut self, focused: bool, rows: usize, disabled: impl Fn(usize) -> bool) {
        if self.at.is_some_and(|(row, _)| row >= rows) {
            self.at = None;
        }
        if !focused {
            self.held_off = false;
        } else if self.at.is_none() && !self.held_off {
            self.at = (0..rows).find(|&row| !disabled(row)).map(|row| (row, 0));
        }
    }

    /// A press of the pointer on the view, of any button (a right press as a
    /// left one, K293, K300), called before the press gives it the
    /// focus, on no enabled item or before the item it chooses is told
    /// ([`CurrentItem::chosen`]): the current item stays, and with none
    /// current none is made current until the focus leaves (kde-more.md
    /// K271 (1), K273 (2), K274 (3), (6), K276).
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
    /// current until a key or the focus coming back (kde-more.md K273 (5)).
    pub fn replaced(&mut self) {
        self.at = None;
        self.held_off = true;
    }

    /// `count` rows were inserted at `row`: where that is not below the
    /// current row, the current row moves down with its item (kde-more.md
    /// K275 (7)); the selection is the application's, which moves it with
    /// its data.
    pub fn inserted(&mut self, row: usize, count: usize) {
        if let Some((at, col)) = self.at
            && row <= at
        {
            self.at = Some((at.saturating_add(count), col));
        }
    }

    /// The view's rows were reordered, by a sort or a move: `to` holds each
    /// row's new place at its old one, a row past its end keeping its
    /// place. The current item moves with its item, the column kept, and
    /// its selection with it, which the application moves with its data
    /// ([`super::TableMirror::rows_reordered`] moves its table's); the view
    /// does not scroll (kde-more.md K289).
    pub fn reordered(&mut self, to: &[usize]) {
        if let Some((at, col)) = self.at {
            self.at = Some((to.get(at).copied().unwrap_or(at), col));
        }
    }

    /// [`CurrentItem::removed_skipping`] with every row enabled.
    pub fn removed(&mut self, row: usize, count: usize, rows: usize) -> CurrentAct {
        self.removed_skipping(row, count, rows, |_| false)
    }

    /// `count` rows were removed from `row` on, leaving `rows`, of which
    /// `disabled` says which are disabled: rows removed before the current
    /// row move it up with its item; the current row removed, the first
    /// enabled row after the removed ones is current in the same column
    /// and is to be selected ([`CurrentAct::Select`]), and where no row
    /// follows the new last row, as KDE's view does (kde-more.md K275 (7),
    /// K277), and the place that row itself held before the removal is
    /// shown whole by the least whole rows, which KDE's views scroll to
    /// (K277 (M5), K297, K298, K354; [`super::TableMirror::rows_removed`]
    /// does it for its table). Several rows removed at once follow the same
    /// rules (K285, K354). Where every row after them is disabled, the
    /// nearest enabled row before them is current and selected, whether the
    /// removed current row was selected or not (K287, K777); with none enabled
    /// the row before them is current, unselected, and nothing scrolls
    /// (K287), with none before them the row after them (not measured, the
    /// crate's own).
    pub fn removed_skipping(
        &mut self,
        row: usize,
        count: usize,
        rows: usize,
        disabled: impl Fn(usize) -> bool,
    ) -> CurrentAct {
        let Some((at, col)) = self.at else {
            return CurrentAct::Nothing;
        };
        let end = row.saturating_add(count);
        if at < row || count == 0 {
            return CurrentAct::Nothing;
        }
        if at >= end {
            self.at = Some((at.saturating_sub(count), col));
            return CurrentAct::Nothing;
        }
        let enabled = |row: &usize| !disabled(*row);
        let next = (row..rows)
            .find(enabled)
            .or_else(|| (0..row.min(rows)).rev().find(enabled));
        if let Some(next) = next {
            self.at = Some((next, col));
            return CurrentAct::Select(next, col);
        }
        // No enabled row left: the row before them, disabled, current and
        // unselected (K287); with none before, the row after them (not
        // measured, the crate's own).
        let before = row.min(rows).checked_sub(1);
        self.at = before
            .or_else(|| (row < rows).then_some(row))
            .map(|at| (at, col));
        CurrentAct::Nothing
    }

    /// [`CurrentItem::key_skipping`] with every row enabled.
    pub fn key(&mut self, key: CurrentKey, view: CurrentView) -> CurrentAct {
        self.key_skipping(key, view, |_| false)
    }

    /// `key` pressed in `view`, whose rows `disabled` says are disabled:
    /// the current item moved, and what the view's selection is to do
    /// ([`CurrentItem`]).
    ///
    /// Up and Down go to the next enabled row that way (kde-more.md K274
    /// (6), (7), K275 (2)). Home, End, Control with Home and End, and the
    /// page keys go to their target, and where its row is disabled to the
    /// nearest enabled row from the target back toward the current one,
    /// nothing where there is none (K275 (2), the table's; the list's taken
    /// for a defect), from a disabled current row too (K277); Control with
    /// the page keys and a list's Control with Home and End select the row
    /// they reach alone, as without Control (K290). A table's
    /// Left, Right, Home and End stay in the row, and do nothing from a
    /// disabled row (K277). Tab and Shift+Tab go to the next or the
    /// previous cell in reading order (K271 (5), K274 (1)), stepping over
    /// disabled rows, two or more side by side too (K291); past the last
    /// enabled one they wrap to the far end's own cell, (0, 0) or the last,
    /// and leave the view where that cell's row is disabled (K275 (2), K277,
    /// K291), and a table of no rows does not
    /// take them (K295). Space selects the current item,
    /// Control and Space toggles it, each nothing on a disabled one (K275
    /// (5)).
    pub fn key_skipping(
        &mut self,
        key: CurrentKey,
        view: CurrentView,
        disabled: impl Fn(usize) -> bool,
    ) -> CurrentAct {
        if view.rows == 0 || view.columns == 0 {
            return match key {
                CurrentKey::Tab { back, .. } if view.table => CurrentAct::Leave { back },
                _ => CurrentAct::Nothing,
            };
        }
        let at = self
            .at
            .filter(|&(row, col)| row < view.rows && col < view.columns);
        let space = match key {
            CurrentKey::Space => Some(false),
            CurrentKey::ControlSpace => Some(true),
            _ => None,
        };
        if let Some(control) = space {
            return match at {
                Some((row, _)) if disabled(row) => CurrentAct::Nothing,
                Some(_) if view.selected && control => CurrentAct::Unselect,
                Some(_) if view.selected => CurrentAct::Nothing,
                Some((row, col)) => CurrentAct::Select(row, col),
                None => CurrentAct::Nothing,
            };
        }
        let motion = key.motion(view);
        let Some((row, col)) = at else {
            // A list's Left and Right, with Control or without, move
            // nothing, but with no current item start at the first, as the
            // moving keys (K293, K349).
            let starts = motion.is_some()
                || matches!(
                    key,
                    CurrentKey::Left
                        | CurrentKey::Right
                        | CurrentKey::ControlLeft
                        | CurrentKey::ControlRight
                );
            if !starts {
                return CurrentAct::Nothing;
            }
            let Some(first) = (0..view.rows).find(|&row| !disabled(row)) else {
                // Every row disabled: a table's Tab leaves, as onto a
                // disabled row (K275 (2)) and from a table of no rows
                // (K295); not measured, the crate's own.
                return match key {
                    CurrentKey::Tab { back, .. } if view.table => CurrentAct::Leave { back },
                    _ => CurrentAct::Nothing,
                };
            };
            self.at = Some((first, 0));
            self.held_off = false;
            return CurrentAct::Select(first, 0);
        };
        let Some((motion, control)) = motion else {
            return CurrentAct::Nothing;
        };
        let target = match Self::target(motion, (row, col), view, &disabled) {
            Ok(Some(target)) => target,
            Ok(None) => return CurrentAct::Nothing,
            Err(act) => return act,
        };
        if target == (row, col) {
            return CurrentAct::Nothing;
        }
        self.at = Some(target);
        let (to_row, to_col) = target;
        let cells = view.table && !view.whole_rows;
        if control && !cells && to_row == row && view.selected {
            CurrentAct::MovedUnselect(to_row, to_col)
        } else {
            CurrentAct::Select(to_row, to_col)
        }
    }

    /// Where `motion` goes from `(row, col)` in `view`: `None` where it
    /// reaches no item, `Err` where the view does not take it.
    fn target(
        motion: Motion,
        (row, col): (usize, usize),
        view: CurrentView,
        disabled: &impl Fn(usize) -> bool,
    ) -> Result<Option<(usize, usize)>, CurrentAct> {
        let last_row = view.rows.saturating_sub(1);
        let last_col = view.columns.saturating_sub(1);
        let enabled = |row: &usize| !disabled(*row);
        // Right to left the screen's left is the next column.
        let forward = |right: bool| right != view.right_to_left;
        let step = |forward: bool| {
            if forward {
                (col < last_col).then(|| col.saturating_add(1))
            } else {
                col.checked_sub(1)
            }
        };
        let in_row = |to: Option<usize>| to.filter(|_| !disabled(row)).map(|to| (row, to));
        let page = if view.table {
            view.page.max(1)
        } else {
            view.page.saturating_sub(1).max(1)
        };
        let end_col = if view.table { last_col } else { col };
        Ok(match motion {
            Motion::Up => (0..row).rev().find(enabled).map(|to| (to, col)),
            Motion::Down => (row.saturating_add(1)..view.rows)
                .find(enabled)
                .map(|to| (to, col)),
            Motion::Left => in_row(step(forward(false))),
            Motion::Right => in_row(step(forward(true))),
            Motion::RowStart => in_row(Some(0)),
            Motion::RowEnd => in_row(Some(last_col)),
            Motion::First => (0..=row).find(enabled).map(|to| (to, 0)),
            Motion::Last => (row..view.rows).rev().find(enabled).map(|to| (to, end_col)),
            Motion::PageUp => (row.saturating_sub(page)..=row)
                .find(enabled)
                .map(|to| (to, col)),
            Motion::PageDown => (row..=row.saturating_add(page).min(last_row))
                .rev()
                .find(enabled)
                .map(|to| (to, col)),
            Motion::Tab { back } => {
                let along = if disabled(row) {
                    None
                } else if back {
                    col.checked_sub(1).map(|to| (row, to))
                } else {
                    (col < last_col).then(|| (row, col.saturating_add(1)))
                };
                let on = if back {
                    (0..row).rev().find(enabled).map(|to| (to, last_col))
                } else {
                    (row.saturating_add(1)..view.rows)
                        .find(enabled)
                        .map(|to| (to, 0))
                };
                // The wrap lands on the far end's own cell alone.
                let wrap = if back { (last_row, last_col) } else { (0, 0) };
                match along.or(on) {
                    Some(to) => Some(to),
                    None if disabled(wrap.0) => return Err(CurrentAct::Leave { back }),
                    None => Some(wrap),
                }
            }
        })
    }
}

/// The scroll a view's reveal wait saw drawn last: the wait a press on an
/// item starts, at whose end the current item is scrolled into view, ends
/// with nothing scrolled at a scroll during it, by the wheel, a scroll bar
/// or the application (kde-more.md K362), which the view tells it frame by
/// frame ([`ScrollSeen::drawn`]); a scroll put back before the next frame
/// is not seen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollSeen {
    seen: Option<gpui::Point<gpui::Pixels>>,
}

impl ScrollSeen {
    /// The view's scroll offsets `at` the press, where they are known.
    #[must_use]
    pub fn at(at: Option<gpui::Point<gpui::Pixels>>) -> Self {
        Self { seen: at }
    }

    /// The view's scroll offsets `now`, none where they cannot be read, as
    /// the view is drawn at `scale`: whether it stands elsewhere than at the
    /// press ([`ScrollSeen::at`]), or than at the first frame after the last
    /// [`ScrollSeen::forget`], which ends the wait. A scroll is a move of half a device pixel
    /// or more: a press on a scroll bar's handle that does not move it sets
    /// the offset again from the handle's place, a few bits off, and ends
    /// nothing (K363). Where nothing was seen yet ([`ScrollSeen::forget`]),
    /// `now` is taken as where the view stands.
    pub fn drawn(&mut self, now: Option<gpui::Point<gpui::Pixels>>, scale: f32) -> bool {
        let Some(seen) = self.seen else {
            self.seen = now;
            return false;
        };
        now.is_none_or(|now| {
            let off = |a: gpui::Pixels, b: gpui::Pixels| {
                (f32::from(a) - f32::from(b)).abs() * scale >= 0.5
            };
            off(now.x, seen.x) || off(now.y, seen.y)
        })
    }

    /// A change of the view's items: the scroll the change makes is taken
    /// as where the next frame stands (K362: items inserted or removed
    /// during the wait do not end it).
    pub fn forget(&mut self) {
        self.seen = None;
    }
}

/// A press in a view, kept to tell whether the next press makes a double
/// click with it, by the rule the crate's table and side bar tell one by,
/// for an application's own view that does as KDE's. The rule has two
/// levels, as Qt's (probe Q6, probe Q10 and probe Q11 together): a press
/// pairs with the press just before it, anywhere in the view, on an item
/// or not, an enabled one or not, and a press that pairs makes a double
/// click where both lie on one item ([`PressSeen::doubled`]).
///
/// Where the theme states no double-click interval or no double-click
/// distance ([`PressSeen::stated`]), no press pairs: a view then tells a
/// double click by gpui's own count instead (`MouseDownEvent::click_count`
/// 2), as the crate's table, side bar and the showcase's List do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PressSeen {
    at: std::time::Instant,
    position: gpui::Point<gpui::Pixels>,
    button: gpui::MouseButton,
    item: Option<(usize, usize)>,
    paired: bool,
    /// The item of the press before it, where it pairs with that one.
    paired_item: Option<(usize, usize)>,
}

impl PressSeen {
    /// Whether `timings` state the rule presses pair by: the double-click
    /// interval (`double_click_ms`) and distance
    /// (`double_click_distance_px`). Where they do not, a view tells a
    /// double click by gpui's own count (`MouseDownEvent::click_count` 2).
    #[must_use]
    pub fn stated(timings: &native_theme::UiTimings) -> bool {
        timings.double_click_ms.is_some() && timings.double_click_distance_px.is_some()
    }

    /// A press of `button` at `position` at `at`, the time of the executor
    /// that times the view's other waits (`BackgroundExecutor::now`),
    /// after `before`, the press just before it in the view (none for the
    /// first), put on its item by then ([`PressSeen::on`]): it pairs with
    /// `before` where it is the same button, pressed less than the
    /// double-click interval (`timings.double_click_ms`) after it, the
    /// releases playing no part, at most the double-click distance
    /// (`timings.double_click_distance_px`, logical pixels) from it on
    /// each axis, not along a straight line, and `before` did not pair
    /// itself, so the press after a pair is a first press again, on its
    /// item or on the next, an enabled one or not (probe Q11, K549, K550);
    /// a press of another button between breaks a pair (probe Q10, K537:
    /// left, right, left and left, middle, left within the interval no
    /// double click in 120 of 120). kde-breeze's distance is Qt's 5 (probe
    /// Q6, K505: a second press 4 or 5 px to the right a double click, 6 to
    /// 20 px none; probe Q10, K541: (4, 4), (0, 5) and (5, 0) a double
    /// click, (0, 6) and (6, 0) none; K542: at scale 2, 10 device pixels a
    /// double click, 11 none). None pairs where the timings do not state
    /// both ([`PressSeen::stated`]). It lies on no item until
    /// [`PressSeen::on`] puts it on one.
    #[must_use]
    pub fn new(
        at: std::time::Instant,
        position: gpui::Point<gpui::Pixels>,
        button: gpui::MouseButton,
        before: Option<Self>,
        timings: &native_theme::UiTimings,
    ) -> Self {
        let rule = timings
            .double_click_ms
            .zip(timings.double_click_distance_px);
        let paired = match (before, rule) {
            (Some(before), Some((ms, distance))) => {
                let near = |a: gpui::Pixels, b: gpui::Pixels| {
                    (f32::from(a) - f32::from(b)).abs() <= distance
                };
                !before.paired
                    && button == before.button
                    && at.saturating_duration_since(before.at)
                        < std::time::Duration::from_millis(u64::from(ms))
                    && near(position.x, before.position.x)
                    && near(position.y, before.position.y)
            }
            _ => false,
        };
        Self {
            at,
            position,
            button,
            item: None,
            paired,
            paired_item: before.and_then(|before| before.item).filter(|_| paired),
        }
    }

    /// The press, on `item`, its row and column (a list's column 0).
    #[must_use]
    pub fn on(self, item: (usize, usize)) -> Self {
        Self {
            item: Some(item),
            ..self
        }
    }

    /// How long ago it was pressed at `now`, of the clock
    /// [`PressSeen::new`] was given.
    pub(super) fn ago(self, now: std::time::Instant) -> std::time::Duration {
        now.saturating_duration_since(self.at)
    }

    /// Whether it pairs with the press before it ([`PressSeen::new`]): Qt's
    /// double-click press, which is a double click on the first press's
    /// item ([`PressSeen::doubled`]) and a first press on another.
    #[cfg(test)]
    fn paired(self) -> bool {
        self.paired
    }

    /// Whether it makes a double click: it pairs with the press before it
    /// ([`PressSeen::new`]) and lies on that press's item, as KDE's views
    /// tell one under real input (probe Q6: K500, every second press under
    /// the interval a double click and none at it or above, at 250, 400 and
    /// 900 ms; K505; K502 and probe Q11, K549, a second press on the
    /// neighbouring row 3 px away a press on that row; K504, the same row
    /// after a key moved the current item a double click; probe Q11,
    /// K552, of the right and of the middle button too; K553, a right
    /// press, then two left presses on another row, the second a double
    /// click).
    #[must_use]
    pub fn doubled(self) -> bool {
        self.paired && self.item.is_some() && self.paired_item == self.item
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
    /// K275's list: 12 rows, 6 of them whole in view.
    const LIST12: CurrentView = CurrentView {
        rows: 12,
        page: 6,
        ..LIST
    };

    /// K274 (1), (2): in a table that selects rows, one key right after the
    /// focus: Control with Tab and with Right select the row reached as the
    /// keys without Control do, Shift and Tab wraps to the last cell; in a
    /// table that selects one cell Control with Right selects the cell it
    /// reaches alone (K294).
    #[test]
    fn a_row_tables_keys_from_the_first_cell() {
        let tab = |back, select| CurrentKey::Tab { back, select };
        let cases = [
            (CurrentKey::Down, CurrentAct::Select(1, 0)),
            (CurrentKey::Right, CurrentAct::Select(0, 1)),
            (CurrentKey::ControlRight, CurrentAct::Select(0, 1)),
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
            CurrentAct::Select(0, 1)
        );
        assert_eq!(item.get(), Some((0, 1)));
        let mut item = tabbed_into();
        assert_eq!(
            item.key(CurrentKey::ControlRight, LIST),
            CurrentAct::Nothing
        );
    }

    /// The ruling's T6 (K275 (6), K274 (1)): in a table that selects rows,
    /// Control with a key turns the row it reaches over: from the selected
    /// row's (5, 2) Control and Left unselects it, a second selects it
    /// again; plain Left keeps it; Control and Tab inside the selected row
    /// unselects it, onto the next row selects that row; Control and Home
    /// to another row selects it. In a table that selects one cell Control
    /// with Up, Down and End selects the cell it reaches alone, from a
    /// selected and an unselected cell, and Control with Left inside the
    /// row never unselects (K294).
    #[test]
    fn control_turns_the_reached_row_over() {
        let selected = CurrentView {
            selected: true,
            ..ROWS
        };
        let mut item = CurrentItem::default();
        item.chosen(5, 2);
        assert_eq!(
            item.key(CurrentKey::ControlLeft, selected),
            CurrentAct::MovedUnselect(5, 1)
        );
        assert_eq!(
            item.key(CurrentKey::ControlLeft, ROWS),
            CurrentAct::Select(5, 0)
        );
        assert_eq!(
            item.key(CurrentKey::Right, selected),
            CurrentAct::Select(5, 1)
        );
        let tab = CurrentKey::Tab {
            back: false,
            select: false,
        };
        assert_eq!(item.key(tab, selected), CurrentAct::MovedUnselect(5, 2));
        assert_eq!(item.key(tab, ROWS), CurrentAct::Select(6, 0));
        assert_eq!(
            item.key(CurrentKey::ControlHome, selected),
            CurrentAct::Select(0, 0)
        );
        let cell = CurrentView {
            selected: true,
            ..TABLE
        };
        for view in [TABLE, cell] {
            for (key, act) in [
                (CurrentKey::ControlDown, CurrentAct::Select(3, 1)),
                (CurrentKey::ControlUp, CurrentAct::Select(1, 1)),
                (CurrentKey::ControlLeft, CurrentAct::Select(2, 0)),
                (CurrentKey::ControlRight, CurrentAct::Select(2, 2)),
                (CurrentKey::ControlHome, CurrentAct::Select(0, 0)),
                (CurrentKey::ControlEnd, CurrentAct::Select(4, 2)),
            ] {
                let mut item = CurrentItem::default();
                item.chosen(2, 1);
                assert_eq!(
                    item.key(key, view),
                    act,
                    "{key:?} in a table that selects one cell, the current cell selected: {}",
                    view.selected
                );
            }
        }
        let mut item = CurrentItem::default();
        item.chosen(2, 0);
        assert_eq!(
            item.key(CurrentKey::ControlDown, LIST),
            CurrentAct::Select(3, 0),
            "the list"
        );
    }

    /// K274 (6), (7), K275 (2): Up and Down step over disabled rows and
    /// stop where none is left.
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
    }

    /// K275 (2): rows 0 to 3 and 11 disabled, from row 8: the page keys,
    /// Control with Home and End and the list's Home and End go to the
    /// nearest enabled row short of their target (the list's taken for a
    /// defect, the ruling's L2, D1); the table's Home and End stay in the
    /// row; Tab past the last enabled row and Shift+Tab before the first
    /// leave the table; with row 3 alone disabled PageUp at 6 rows in view
    /// gives row 4.
    #[test]
    fn keys_past_disabled_rows_go_short_of_their_target() {
        let off = |row: usize| row <= 3 || row == 11;
        let table = CurrentView {
            selected: true,
            ..ROWS
        };
        let cases = [
            ((8, 0), CurrentKey::PageUp, CurrentAct::Select(4, 0)),
            ((8, 0), CurrentKey::PageDown, CurrentAct::Select(10, 0)),
            ((8, 1), CurrentKey::ControlHome, CurrentAct::Select(4, 0)),
            ((8, 1), CurrentKey::ControlEnd, CurrentAct::Select(10, 2)),
            ((8, 1), CurrentKey::Home, CurrentAct::Select(8, 0)),
            ((8, 1), CurrentKey::End, CurrentAct::Select(8, 2)),
            (
                (8, 0),
                CurrentKey::Tab {
                    back: false,
                    select: true,
                },
                CurrentAct::Select(8, 1),
            ),
            (
                (8, 0),
                CurrentKey::Tab {
                    back: true,
                    select: true,
                },
                CurrentAct::Select(7, 2),
            ),
            (
                (10, 2),
                CurrentKey::Tab {
                    back: false,
                    select: true,
                },
                CurrentAct::Leave { back: false },
            ),
            (
                (4, 0),
                CurrentKey::Tab {
                    back: true,
                    select: true,
                },
                CurrentAct::Leave { back: true },
            ),
            ((10, 0), CurrentKey::Down, CurrentAct::Nothing),
        ];
        for (from, key, act) in cases {
            let mut item = CurrentItem::default();
            item.chosen(from.0, from.1);
            assert_eq!(
                item.key_skipping(key, table, off),
                act,
                "{key:?} from {from:?}"
            );
            if let CurrentAct::Leave { .. } = act {
                assert_eq!(item.get(), Some(from), "{key:?}: the current cell kept");
            }
        }
        for (key, row) in [
            (CurrentKey::Home, 4),
            (CurrentKey::End, 10),
            (CurrentKey::PageUp, 4),
            (CurrentKey::PageDown, 10),
        ] {
            let mut item = CurrentItem::default();
            item.chosen(8, 0);
            assert_eq!(
                item.key_skipping(key, LIST12, off),
                CurrentAct::Select(row, 0),
                "the list's {key:?}"
            );
        }
        let mut item = CurrentItem::default();
        item.chosen(8, 0);
        let three = |row: usize| row == 3;
        assert_eq!(
            item.key_skipping(CurrentKey::PageUp, ROWS, three),
            CurrentAct::Select(4, 0),
            "the table's PageUp"
        );
        let mut item = CurrentItem::default();
        item.chosen(5, 0);
        let first = |row: usize| row == 0;
        assert_eq!(
            item.key_skipping(CurrentKey::ControlHome, ROWS, first),
            CurrentAct::Select(1, 0)
        );
    }

    /// K275 (3): a list's page is the rows wholly in view less one: PageUp
    /// from row 8 gives row 6, 5, 4, 3 at 3, 4, 5, 6 rows in view, and
    /// PageDown at 6 rows row 11.
    #[test]
    fn a_lists_page_is_the_whole_rows_less_one() {
        for (whole, row) in [(3, 6), (4, 5), (5, 4), (6, 3)] {
            let mut item = CurrentItem::default();
            item.chosen(8, 0);
            let view = CurrentView {
                page: whole,
                ..LIST12
            };
            assert_eq!(
                item.key(CurrentKey::PageUp, view),
                CurrentAct::Select(row, 0),
                "{whole} rows"
            );
        }
        let mut item = CurrentItem::default();
        item.chosen(8, 0);
        assert_eq!(
            item.key(CurrentKey::PageDown, LIST12),
            CurrentAct::Select(11, 0)
        );
    }

    /// K275 (2), (4): the focus makes the first enabled row current, none
    /// where every row is disabled, and every key then does nothing; a
    /// moving key with none current makes the first enabled row current
    /// and selected (the ruling's D2 in the table).
    #[test]
    fn the_focus_and_the_first_key_skip_disabled_rows() {
        let off = |row: usize| row <= 3;
        let mut item = CurrentItem::default();
        item.seen_skipping(true, 12, off);
        assert_eq!(item.get(), Some((4, 0)));
        let mut item = CurrentItem::default();
        item.seen_skipping(true, 12, |_| true);
        assert_eq!(item.get(), None, "every row disabled");
        for key in [
            CurrentKey::Down,
            CurrentKey::Space,
            CurrentKey::ControlSpace,
        ] {
            assert_eq!(item.key_skipping(key, ROWS, |_| true), CurrentAct::Nothing);
        }
        let mut item = CurrentItem::default();
        item.pressed();
        item.seen_skipping(true, 12, off);
        assert_eq!(
            item.key_skipping(CurrentKey::Down, ROWS, off),
            CurrentAct::Select(4, 0)
        );
    }

    /// K277 (M2): Tab and Shift+Tab step over a disabled row between
    /// enabled ones; with row 11 disabled Tab from (10, 2) wraps to (0, 0),
    /// with row 0 disabled it leaves the table from (11, 2), and Shift+Tab
    /// from (1, 0) wraps to (11, 2).
    #[test]
    fn tab_steps_over_a_disabled_row_and_wraps_to_the_far_end() {
        let tab = |back| CurrentKey::Tab { back, select: true };
        let cases: [(usize, (usize, usize), bool, CurrentAct); 5] = [
            (5, (4, 2), false, CurrentAct::Select(6, 0)),
            (5, (6, 0), true, CurrentAct::Select(4, 2)),
            (11, (10, 2), false, CurrentAct::Select(0, 0)),
            (0, (11, 2), false, CurrentAct::Leave { back: false }),
            (0, (1, 0), true, CurrentAct::Select(11, 2)),
        ];
        for (off, from, back, act) in cases {
            let mut item = CurrentItem::default();
            item.chosen(from.0, from.1);
            assert_eq!(
                item.key_skipping(tab(back), ROWS, |row| row == off),
                act,
                "row {off} disabled, from {from:?}, back {back}"
            );
        }
    }

    /// K275 (5), K277 (M3): a current row disabled later stays current;
    /// Space and Control and Space do nothing on it; the table's Right and
    /// End do nothing, its Tab goes on to the next enabled row's first
    /// cell; Down and Up move on from its place; the list's Home, End and
    /// page keys go to their usual targets.
    #[test]
    fn a_disabled_current_row_stays_and_keys_go_on_from_it() {
        let five = |row: usize| row == 5;
        let mut item = CurrentItem::default();
        item.chosen(5, 0);
        item.seen_skipping(true, 12, five);
        assert_eq!(item.get(), Some((5, 0)));
        for key in [
            CurrentKey::Space,
            CurrentKey::ControlSpace,
            CurrentKey::Right,
            CurrentKey::End,
        ] {
            assert_eq!(
                item.key_skipping(key, ROWS, five),
                CurrentAct::Nothing,
                "{key:?}"
            );
        }
        let tab = CurrentKey::Tab {
            back: false,
            select: true,
        };
        let mut tabbed = item;
        assert_eq!(
            tabbed.key_skipping(tab, ROWS, five),
            CurrentAct::Select(6, 0)
        );
        assert_eq!(
            item.key_skipping(CurrentKey::Down, ROWS, five),
            CurrentAct::Select(6, 0)
        );
        assert_eq!(
            item.key_skipping(CurrentKey::Up, ROWS, five),
            CurrentAct::Select(4, 0)
        );
        for (key, row) in [
            (CurrentKey::Home, 0),
            (CurrentKey::End, 11),
            (CurrentKey::PageDown, 10),
            (CurrentKey::PageUp, 0),
        ] {
            let mut item = CurrentItem::default();
            item.chosen(5, 0);
            assert_eq!(
                item.key_skipping(key, LIST12, five),
                CurrentAct::Select(row, 0),
                "the list's {key:?}"
            );
        }
    }

    /// K275 (7), K277 (M5), the ruling's E1 to E5: rows inserted or removed
    /// above the current row move it with its item, below change nothing;
    /// its own row removed, the next enabled row is current and to be
    /// selected, with none after it the new last row.
    #[test]
    fn rows_inserted_and_removed_move_the_current_row() {
        let mut item = CurrentItem::default();
        item.chosen(5, 1);
        item.inserted(2, 1);
        assert_eq!(item.get(), Some((6, 1)), "inserted above");
        item.inserted(6, 2);
        assert_eq!(item.get(), Some((8, 1)), "inserted at its row");
        item.inserted(9, 1);
        assert_eq!(item.get(), Some((8, 1)), "inserted below");
        assert_eq!(item.removed(2, 3, 12), CurrentAct::Nothing);
        assert_eq!(item.get(), Some((5, 1)), "removed above");
        assert_eq!(item.removed(8, 1, 11), CurrentAct::Nothing);
        assert_eq!(item.get(), Some((5, 1)), "removed below");
        assert_eq!(item.removed(5, 1, 10), CurrentAct::Select(5, 1));
        assert_eq!(item.get(), Some((5, 1)), "its own row removed");
        let six = |row: usize| row == 5;
        assert_eq!(
            item.removed_skipping(5, 1, 9, six),
            CurrentAct::Select(6, 1),
            "the row after it disabled"
        );
        assert_eq!(item.removed(6, 2, 6), CurrentAct::Select(5, 1));
        assert_eq!(item.get(), Some((5, 1)), "no row after it");
        assert_eq!(item.removed(0, 6, 0), CurrentAct::Nothing);
        assert_eq!(item.get(), None, "no row left");
        // K287: rows 0 to 4 and 6 to 11 disabled, row 5 removed: row 4,
        // disabled, current and unselected; rows 6 to 11 disabled, row 4.
        let mut item = CurrentItem::default();
        item.chosen(5, 1);
        assert_eq!(
            item.removed_skipping(5, 1, 11, |_| true),
            CurrentAct::Nothing
        );
        assert_eq!(item.get(), Some((4, 1)), "every row left disabled");
        let mut item = CurrentItem::default();
        item.chosen(5, 1);
        assert_eq!(
            item.removed_skipping(5, 1, 11, |row| row >= 5),
            CurrentAct::Select(4, 1),
            "every row after it disabled"
        );
    }

    /// K289: a reorder moves the current item with its item, the
    /// column kept: `moveRow` 2 to 8 lands at 7, 0 to 5 gives 1, 7 to 1
    /// gives 3, row 2 current each time; a row past the map keeps its
    /// place, and with none current none is made current.
    #[test]
    fn a_reorder_moves_the_current_item_with_its_item() {
        // Row `from` moved to land at `to` (`moveRow` 2 to 8 lands at 7,
        // 0 to 5 at 4), the rows between closing up.
        let moved = |from: usize, to: usize, rows: usize| -> Vec<usize> {
            (0..rows)
                .map(|row| match row {
                    row if row == from => to,
                    row if from < to && row > from && row <= to => row - 1,
                    row if to < from && row >= to && row < from => row + 1,
                    row => row,
                })
                .collect()
        };
        for (from, to, now) in [(2, 7, 7), (0, 4, 1), (7, 1, 3)] {
            let mut item = CurrentItem::default();
            item.chosen(2, 1);
            item.reordered(&moved(from, to, 12));
            assert_eq!(item.get(), Some((now, 1)), "row {from} to {to}");
        }
        let mut item = CurrentItem::default();
        item.chosen(5, 0);
        item.reordered(&[1, 0]);
        assert_eq!(item.get(), Some((5, 0)), "past the map");
        let mut item = CurrentItem::default();
        item.reordered(&[1, 0]);
        assert_eq!(item.get(), None, "none current");
    }

    /// A view focused by Tab with no current item.
    fn tabbed_into() -> CurrentItem {
        let mut item = CurrentItem::default();
        item.seen(true, 5);
        item
    }

    /// K271 (1), K276: the focus with no current item makes the first
    /// current, whatever gave it; a press on no item gives none until the
    /// focus leaves and comes back, and keeps one that is current.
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
        item.pressed();
        assert_eq!(item.get(), Some((2, 1)), "a press on no item keeps it");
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
                CurrentAct::Select(row, col) => (row, col),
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
    /// with Control too in a table that selects one cell, as its other
    /// Control keys do (K294; Control and Tab not measured there).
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
        assert_eq!(item.key(tab(false, false), TABLE), CurrentAct::Select(1, 2));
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

    /// K293, K349: with no current item a list's Left and Right, with
    /// Control or without, make its first enabled row current and select
    /// it, and a table's Tab, Shift+Tab and Control with either selects the
    /// first enabled row's cell in column 0; a list's Left and Right from a
    /// current row do nothing.
    #[test]
    fn with_no_current_item_control_and_tab_select_the_first() {
        let off = |row| row == 0;
        for key in [
            CurrentKey::ControlLeft,
            CurrentKey::ControlRight,
            CurrentKey::Left,
            CurrentKey::Right,
        ] {
            let mut item = CurrentItem::default();
            assert_eq!(
                item.key_skipping(key, LIST, off),
                CurrentAct::Select(1, 0),
                "{key:?}"
            );
            assert_eq!(item.key_skipping(key, LIST, off), CurrentAct::Nothing);
            assert_eq!(item.get(), Some((1, 0)), "{key:?}: the current row");
        }
        for (back, select) in [(false, true), (true, true), (false, false), (true, false)] {
            for view in [
                TABLE,
                CurrentView {
                    whole_rows: true,
                    ..TABLE
                },
            ] {
                let mut item = CurrentItem::default();
                assert_eq!(
                    item.key_skipping(CurrentKey::Tab { back, select }, view, off),
                    CurrentAct::Select(1, 0),
                    "back {back}, select {select}, whole rows {}",
                    view.whole_rows
                );
            }
        }
    }

    /// K295: a table of no rows does not take Tab or Shift+Tab, with or
    /// without Control: the focus goes on to the next widget or the one
    /// before, and so where every row is disabled (not measured, the
    /// crate's own); its other keys do nothing.
    #[test]
    fn a_table_of_no_rows_lets_tab_leave() {
        let empty = CurrentView { rows: 0, ..TABLE };
        for (back, select) in [(false, true), (true, true), (false, false), (true, false)] {
            let mut item = CurrentItem::default();
            item.seen(true, 0);
            assert_eq!(
                item.key(CurrentKey::Tab { back, select }, empty),
                CurrentAct::Leave { back },
                "back {back}, select {select}"
            );
        }
        for (back, select) in [(false, true), (true, true), (false, false), (true, false)] {
            let mut item = CurrentItem::default();
            item.seen_skipping(true, 5, |_| true);
            assert_eq!(
                item.key_skipping(CurrentKey::Tab { back, select }, TABLE, |_| true),
                CurrentAct::Leave { back },
                "every row disabled: back {back}, select {select}"
            );
            assert_eq!(item.get(), None);
        }
        let mut item = CurrentItem::default();
        assert_eq!(item.key(CurrentKey::Down, empty), CurrentAct::Nothing);
        assert_eq!(
            item.key(
                CurrentKey::Tab {
                    back: false,
                    select: true
                },
                LIST
            ),
            CurrentAct::Nothing,
            "a list does not take Tab"
        );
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

    /// A press: ms after the first, x, y, the button and the item.
    type Press = (u64, f32, f32, gpui::MouseButton, Option<(usize, usize)>);

    /// KDE's double-click interval in the probes, 400 ms, and Qt's
    /// distance, 5 (K505).
    fn kde_timings() -> native_theme::UiTimings {
        let mut timings = native_theme::UiTimings::default();
        timings.double_click_ms = Some(400);
        timings.double_click_distance_px = Some(5.0);
        timings
    }

    /// Presses one after the other at the interval of 400 ms and the
    /// distance of 5: whether each pairs and whether each makes a double
    /// click.
    fn presses(list: &[Press]) -> Vec<(bool, bool)> {
        presses_by(list, &kde_timings())
    }

    /// Presses one after the other by `timings`: whether each pairs and
    /// whether each makes a double click.
    fn presses_by(list: &[Press], timings: &native_theme::UiTimings) -> Vec<(bool, bool)> {
        let start = std::time::Instant::now();
        let mut before: Option<PressSeen> = None;
        let mut out = Vec::new();
        for &(ms, x, y, button, item) in list {
            let mut seen = PressSeen::new(
                start + std::time::Duration::from_millis(ms),
                gpui::point(gpui::px(x), gpui::px(y)),
                button,
                before,
                timings,
            );
            if let Some(item) = item {
                seen = seen.on(item);
            }
            out.push((seen.paired(), seen.doubled()));
            before = Some(seen);
        }
        out
    }

    /// Probe Q11's sequences, the interval 400 ms: K549, a near pair
    /// across two rows, then a third press on the second row, a first
    /// press; K550, a press on a disabled row between two on a row pairs
    /// with the first and leaves the third a first press; K552, two
    /// right and two middle presses on a row a double click; K553, a
    /// right press, then two left presses on another row, the second a
    /// double click; K554, a Control double click, two left presses on
    /// one row 200 ms apart; probe Q10, K537, left, right, left none;
    /// K541, (4, 4), (5, 0) and (0, 5) apart a double click, (0, 6) none;
    /// K542, 5.5 on either axis none (11 device pixels at scale 2), the
    /// limit per axis; probe Q29, K728, a fourth press pairing with the
    /// third and another cell of the row 100 px away no pair, K729, a
    /// left and a right press at one point none, two right or two middle
    /// presses on two rows a pair and no double click; K500, at the
    /// interval none; and a press on no item (a header, under the rows)
    /// pairs and spends the pair as one on an item.
    #[test]
    fn presses_pair_by_qts_two_levels() {
        use gpui::MouseButton::{Left, Middle, Right};
        let (three, four, five) = (Some((3, 0)), Some((4, 0)), Some((5, 0)));
        for gap in [100, 250] {
            assert_eq!(
                presses(&[
                    (0, 10., 94., Left, three),
                    (gap, 10., 97., Left, four),
                    (2 * gap, 10., 97., Left, four),
                ]),
                [(false, false), (true, false), (false, false)],
                "K549 at {gap}"
            );
        }
        for gap in [100, 180] {
            assert_eq!(
                presses(&[
                    (0, 10., 94., Left, three),
                    (gap, 10., 97., Left, four),
                    (2 * gap, 10., 94., Left, three),
                ]),
                [(false, false), (true, false), (false, false)],
                "K550 at {gap}"
            );
        }
        for button in [Right, Middle] {
            for gap in [100, 250] {
                assert_eq!(
                    presses(&[(0, 10., 102., button, four), (gap, 10., 102., button, four)]),
                    [(false, false), (true, true)],
                    "K552, {button:?} at {gap}"
                );
            }
        }
        for gap in [100, 250] {
            assert_eq!(
                presses(&[
                    (0, 10., 84., Right, three),
                    (gap, 10., 127., Left, five),
                    (2 * gap, 10., 127., Left, five),
                ]),
                [(false, false), (false, false), (true, true)],
                "K553 at {gap}"
            );
        }
        assert_eq!(
            presses(&[(0, 10., 84., Left, three), (200, 10., 84., Left, three)]),
            [(false, false), (true, true)],
            "K554"
        );
        assert_eq!(
            presses(&[
                (0, 10., 84., Left, three),
                (100, 10., 84., Right, three),
                (200, 10., 84., Left, three),
            ]),
            [(false, false), (false, false), (false, false)],
            "K537"
        );
        assert_eq!(
            presses(&[
                (0, 10., 94., Left, three),
                (100, 10., 97., Left, four),
                (200, 10., 97., Left, four),
                (300, 10., 97., Left, four),
            ]),
            [(false, false), (true, false), (false, false), (true, true)],
            "K728: the fourth press pairs with the third"
        );
        assert_eq!(
            presses(&[
                (0, 10., 102., Left, Some((4, 0))),
                (100, 110., 102., Left, Some((4, 2)))
            ]),
            [(false, false), (false, false)],
            "K728: another cell of the row, 100 px away"
        );
        for (first, second) in [(Left, Right), (Right, Left)] {
            assert_eq!(
                presses(&[(0, 10., 102., first, four), (100, 10., 102., second, four)]),
                [(false, false), (false, false)],
                "K729: {first:?} then {second:?} at one point"
            );
        }
        for button in [Right, Middle] {
            assert_eq!(
                presses(&[(0, 10., 94., button, three), (100, 10., 97., button, four)]),
                [(false, false), (true, false)],
                "K729: {button:?} on two rows 3 px apart"
            );
        }
        assert_eq!(
            presses(&[(0, 10., 84., Left, three), (200, 14., 88., Left, three)]),
            [(false, false), (true, true)],
            "K541, (4, 4)"
        );
        for (dx, dy, double) in [
            (5., 0., true),
            (0., 5., true),
            (5.5, 0., false),
            (0., 5.5, false),
        ] {
            assert_eq!(
                presses(&[
                    (0, 10., 84., Left, three),
                    (200, 10. + dx, 84. + dy, Left, three)
                ]),
                [(false, false), (double, double)],
                "K541, K542: ({dx}, {dy})"
            );
        }
        assert_eq!(
            presses(&[(0, 10., 84., Left, three), (200, 10., 90., Left, three)]),
            [(false, false), (false, false)],
            "K541, (0, 6)"
        );
        assert_eq!(
            presses(&[(0, 10., 84., Left, three), (400, 10., 84., Left, three)]),
            [(false, false), (false, false)],
            "K500, at the interval"
        );
        assert_eq!(
            presses(&[
                (0, 10., 84., Left, three),
                (100, 10., 84., Left, None),
                (200, 10., 84., Left, three),
            ]),
            [(false, false), (true, false), (false, false)],
            "a press on no item between"
        );
        let pair = [(0, 10., 84., Left, three), (100, 10., 84., Left, three)];
        let mut no_interval = kde_timings();
        no_interval.double_click_ms = None;
        let mut no_distance = kde_timings();
        no_distance.double_click_distance_px = None;
        for (timings, what) in [(no_interval, "interval"), (no_distance, "distance")] {
            assert!(!PressSeen::stated(&timings), "no {what} stated");
            assert_eq!(
                presses_by(&pair, &timings),
                [(false, false), (false, false)],
                "no {what} stated, no pair"
            );
        }
        assert!(PressSeen::stated(&kde_timings()));
    }

    /// The distance is the theme's (`timings.double_click_distance_px`),
    /// on each axis, a press at the distance pairing and one beyond it
    /// not: at 0 only a press on the same point (Qt's `QT_DBL_CLICK_DIST`,
    /// as the KDE reader reads it), at 12 one 12 px away on both axes.
    #[test]
    fn presses_pair_within_the_themes_distance() {
        use gpui::MouseButton::Left;
        let three = Some((3, 0));
        for (distance, near, far) in [(0., 0., 0.5), (12., 12., 12.5)] {
            let mut timings = kde_timings();
            timings.double_click_distance_px = Some(distance);
            for (d, pairs) in [(near, true), (far, false)] {
                for (dx, dy) in [(d, 0.), (0., d), (d, d)] {
                    assert_eq!(
                        presses_by(
                            &[
                                (0, 10., 84., Left, three),
                                (200, 10. + dx, 84. + dy, Left, three)
                            ],
                            &timings
                        ),
                        [(false, false), (pairs, pairs)],
                        "distance {distance}: ({dx}, {dy})"
                    );
                }
            }
        }
    }
}
