//! [`ItemSelection`]: the selected items of a list or a table view that
//! may select several, kept as a Qt item view keeps them under its
//! selection mode (kde-more.md K1172, K1173, K1182 to K1184, K1258 to
//! K1279); and [`KeyMenuPlace`], where such a view's Menu key opens its
//! context menu (K1185, K1218 to K1223).

use std::collections::BTreeSet;

use gpui::{MouseButton, Pixels, Point, px};

use super::lengths::{minus, plus};

/// How many items a view selects, as a Qt item view's selection mode
/// (`QAbstractItemView::SelectionMode`) under KDE (Qt 6.12.1, Breeze 6.8.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SelectionMode {
    /// One item at most: `SingleSelection`, the view's own selection.
    Single,
    /// Several, ranges by Shift and single items by Control:
    /// `ExtendedSelection`.
    Extended,
    /// Several, each press and Space turning one item over:
    /// `MultiSelection`.
    Multi,
    /// One range: `ContiguousSelection`.
    Contiguous,
    /// None: `NoSelection`; the current item still moves.
    NoSelection,
}

/// What a view selects: a table's whole rows, a list's rows, its cells or
/// its whole columns, as a Qt item view's selection behaviour
/// (`QAbstractItemView::SelectionBehavior`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SelectionUnit {
    /// Whole rows (`SelectRows`), a list's rows.
    Rows,
    /// Single cells (`SelectItems`).
    Items,
    /// Whole columns (`SelectColumns`).
    Columns,
}

/// How the current item moved by a key, for [`ItemSelection::moved`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMove {
    /// A key without Shift or Control: an arrow, Home, End, a page key, Tab
    /// and Shift+Tab inside a table.
    Plain,
    /// The same keys with Shift (Shift+Tab is [`SelectMove::Plain`]).
    Shift,
    /// The same keys with Control, Ctrl+Tab and Ctrl+Shift+Tab, Ctrl+Shift+Home
    /// and Ctrl+Shift+End too (kde-more.md K1274, K1275).
    Control,
}

/// What GNOME's view of several rows (`GtkListView`, `GtkColumnView`) does
/// with an item a key reached or a click was on ([`ItemSelection::picked`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowPick {
    /// It is selected alone.
    Alone,
    /// It is turned over.
    TurnOver,
    /// It is selected beside the others, and stays so where it is already.
    Add,
    /// The range from the anchor to it is selected, beside what was selected
    /// where `keep`.
    Range { keep: bool },
}

/// A press's button and modifiers, for [`ItemSelection::pressed`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectPress {
    /// The button pressed.
    pub button: MouseButton,
    /// Whether Shift is held.
    pub shift: bool,
    /// Whether Control (the platform's secondary modifier) is held.
    pub control: bool,
}

/// A press on a header's section, for [`ItemSelection::header_pressed`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderSection {
    /// The horizontal header's section of a column.
    Column(usize),
    /// The vertical header's section of a row.
    Row(usize),
}

/// What a release ends: the press on a selected item of several, whose
/// release over that item drops the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pending {
    unit: (usize, usize),
    button: MouseButton,
}

/// The selected items of a view that may select several, its selection
/// anchor and the items a Shift range adds to, as a Qt item view keeps
/// them (kde-more.md K1172, K1173, K1258 to K1279, probes Q63, Q77 and Q78,
/// a `QTableWidget`, a `QListWidget` and a `QTreeWidget`, both directions,
/// scale 1). The view's current item is its [`super::CurrentItem`]; the
/// methods here are told where it was and where it went.
///
/// An item is selected by its unit ([`SelectionUnit`]): a row's, a cell's
/// or a column's. The anchor, where a Shift range starts, is an item; the
/// items kept beside a Shift range are those selected before the last
/// Control press that set the anchor. All three are kept by item: rows
/// inserted, removed or reordered move them with their items
/// ([`ItemSelection::inserted`], [`ItemSelection::removed`],
/// [`ItemSelection::reordered`]); a removed item leaves them, and the
/// anchor removed leaves none, a Shift range then starting at the current
/// item; replaced rows clear them ([`ItemSelection::replaced`]). A
/// selection set by the application ([`ItemSelection::select_alone`],
/// [`ItemSelection::clear`]) clears the anchor and the kept items too, so
/// none of an earlier gesture comes back.
///
/// A disabled row ([`ItemSelection::moved`]'s `disabled`) is never
/// selected: a range, Ctrl+A and a header's press leave it out (K1265), and
/// a single item on it is not selected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemSelection {
    mode: SelectionMode,
    unit: SelectionUnit,
    set: BTreeSet<(usize, usize)>,
    anchor: Option<(usize, usize)>,
    kept: BTreeSet<(usize, usize)>,
    pending: Option<Pending>,
}

impl Default for ItemSelection {
    /// [`SelectionMode::Single`] by rows, nothing selected: a Qt item
    /// view's defaults.
    fn default() -> Self {
        Self::new(SelectionMode::Single, SelectionUnit::Rows)
    }
}

impl ItemSelection {
    /// Nothing selected, in `mode` by `unit`.
    #[must_use]
    pub fn new(mode: SelectionMode, unit: SelectionUnit) -> Self {
        Self {
            mode,
            unit,
            set: BTreeSet::new(),
            anchor: None,
            kept: BTreeSet::new(),
            pending: None,
        }
    }

    /// The selection mode.
    #[must_use]
    pub fn mode(&self) -> SelectionMode {
        self.mode
    }

    /// What is selected.
    #[must_use]
    pub fn unit(&self) -> SelectionUnit {
        self.unit
    }

    /// In `mode` by `unit`: where either changes, nothing is selected and no
    /// anchor is kept.
    pub fn set_mode(&mut self, mode: SelectionMode, unit: SelectionUnit) {
        if (mode, unit) != (self.mode, self.unit) {
            *self = Self::new(mode, unit);
        }
    }

    /// The unit the item at `(row, col)` is selected by: `(row, 0)` for a
    /// row, `(0, col)` for a column, `(row, col)` for a cell.
    #[must_use]
    pub fn unit_of(&self, (row, col): (usize, usize)) -> (usize, usize) {
        match self.unit {
            SelectionUnit::Rows => (row, 0),
            SelectionUnit::Columns => (0, col),
            SelectionUnit::Items => (row, col),
        }
    }

    /// Whether the item at `row` and `col` is selected, by its unit.
    #[must_use]
    pub fn is_selected(&self, row: usize, col: usize) -> bool {
        self.set.contains(&self.unit_of((row, col)))
    }

    /// Whether any item of `row` is selected: a selected row, a cell in it,
    /// or any column.
    #[must_use]
    pub fn touches_row(&self, row: usize) -> bool {
        match self.unit {
            SelectionUnit::Rows => self.set.contains(&(row, 0)),
            SelectionUnit::Columns => !self.set.is_empty(),
            SelectionUnit::Items => self.set.iter().any(|&(at, _)| at == row),
        }
    }

    /// Whether any item of column `col` is selected: a selected column, a
    /// cell in it, or any row.
    #[must_use]
    pub fn touches_column(&self, col: usize) -> bool {
        match self.unit {
            SelectionUnit::Rows => !self.set.is_empty(),
            SelectionUnit::Columns => self.set.contains(&(0, col)),
            SelectionUnit::Items => self.set.iter().any(|&(_, at)| at == col),
        }
    }

    /// The selected units in order: `(row, 0)` for rows, `(0, col)` for
    /// columns, `(row, col)` for cells.
    pub fn units(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.set.iter().copied()
    }

    /// The selected rows in order, where it selects rows.
    #[must_use]
    pub fn rows(&self) -> Vec<usize> {
        match self.unit {
            SelectionUnit::Rows => self.set.iter().map(|&(row, _)| row).collect(),
            SelectionUnit::Items | SelectionUnit::Columns => Vec::new(),
        }
    }

    /// Whether nothing is selected.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.set.is_empty()
    }

    /// The anchor a Shift range starts at, where one is kept.
    #[must_use]
    pub fn anchor(&self) -> Option<(usize, usize)> {
        self.anchor
    }

    /// Nothing selected, by the application: no anchor and no kept items
    /// either.
    pub fn clear(&mut self) {
        self.set.clear();
        self.anchor = None;
        self.kept.clear();
        self.pending = None;
    }

    /// The item at `at` selected alone by the application, the anchor
    /// there and nothing kept; nothing where the view selects nothing.
    pub fn select_alone(&mut self, at: (usize, usize)) {
        self.clear();
        if self.mode != SelectionMode::NoSelection {
            self.set.insert(self.unit_of(at));
            self.anchor = Some(at);
        }
    }

    /// The unit of `at` alone, none where its row is disabled and the view
    /// selects rows or cells.
    fn alone(&mut self, at: (usize, usize), disabled: &dyn Fn(usize) -> bool) {
        self.set.clear();
        if self.unit == SelectionUnit::Columns || !disabled(at.0) {
            self.set.insert(self.unit_of(at));
        }
    }

    /// The units from `from` to `to`, both included: the rows between them,
    /// the columns between them, or the cells of the rectangle they span;
    /// the disabled rows left out where the view selects rows or cells.
    fn range(
        &self,
        from: (usize, usize),
        to: (usize, usize),
        disabled: &dyn Fn(usize) -> bool,
    ) -> BTreeSet<(usize, usize)> {
        let rows = from.0.min(to.0)..=from.0.max(to.0);
        let cols = from.1.min(to.1)..=from.1.max(to.1);
        match self.unit {
            SelectionUnit::Rows => rows.filter(|&r| !disabled(r)).map(|r| (r, 0)).collect(),
            SelectionUnit::Columns => cols.map(|c| (0, c)).collect(),
            SelectionUnit::Items => rows
                .filter(|&r| !disabled(r))
                .flat_map(|r| cols.clone().map(move |c| (r, c)))
                .collect(),
        }
    }

    /// The kept items and the range from the anchor to `to`; where no
    /// anchor is kept, from `from`, the item current before, which becomes
    /// the anchor (kde-more.md K1266: the range starts at the current item,
    /// never selected nor clicked).
    fn extend(
        &mut self,
        from: Option<(usize, usize)>,
        to: (usize, usize),
        disabled: &dyn Fn(usize) -> bool,
    ) {
        let anchor = self.anchor.or(from).unwrap_or(to);
        self.anchor = Some(anchor);
        let mut set = self.kept.clone();
        set.extend(self.range(anchor, to, disabled));
        self.set = set;
    }

    /// The unit of `at` turned over, the anchor there and the others kept
    /// beside a later Shift range, as a Control press or Ctrl+Space sets
    /// them (kde-more.md K1173: after a Ctrl+click on row 8 with row 5
    /// selected, Shift+Down gives 5 and 8-9; K1275: Ctrl+Shift+Home, then
    /// Shift+click 2 after a click on 3 and a Ctrl+click on 5 gives 0-3).
    pub(super) fn toggle_anchored(&mut self, at: (usize, usize), disabled: &dyn Fn(usize) -> bool) {
        let unit = self.unit_of(at);
        if !self.set.remove(&unit) && (self.unit == SelectionUnit::Columns || !disabled(at.0)) {
            self.set.insert(unit);
        }
        self.anchor = Some(at);
        let mut kept = self.set.clone();
        kept.remove(&unit);
        self.kept = kept;
    }

    /// The unit of `at` alone, the anchor there and nothing kept: a plain
    /// press or a plain key's selection.
    fn anchored_alone(&mut self, at: (usize, usize), disabled: &dyn Fn(usize) -> bool) {
        self.alone(at, disabled);
        self.anchor = Some(at);
        self.kept.clear();
    }

    /// The range from the anchor to `to` as WinUI 3's `ListView` selects it
    /// by Shift (windows.md E43, E117): alone, beside what was selected where
    /// `keep`; where no anchor is kept from the first selected item, which
    /// becomes the anchor, else from the view's first. Under
    /// [`SelectionMode::Multi`] the range is selected where the item it
    /// starts at is, else unselected, and the others stay. Under
    /// [`SelectionMode::Single`] `to` alone, under
    /// [`SelectionMode::NoSelection`] nothing.
    pub(super) fn ranged(
        &mut self,
        to: (usize, usize),
        keep: bool,
        disabled: &dyn Fn(usize) -> bool,
    ) {
        self.pending = None;
        self.anchor = self.anchor.or_else(|| self.set.first().copied());
        let from = self.anchor.unwrap_or_default();
        match self.mode {
            SelectionMode::NoSelection => {}
            SelectionMode::Single => self.anchored_alone(to, disabled),
            SelectionMode::Multi => {
                let range = self.range(from, to, disabled);
                if self.set.contains(&self.unit_of(from)) {
                    self.set.extend(range);
                } else {
                    self.set.retain(|unit| !range.contains(unit));
                }
            }
            SelectionMode::Extended | SelectionMode::Contiguous => {
                let range = self.range(from, to, disabled);
                if !keep {
                    self.set.clear();
                }
                self.set.extend(range);
                self.kept.clear();
            }
        }
    }

    /// The item at `at` selected as `how` says by GNOME's view of several
    /// rows, `from` the item current before, where a range starts with no
    /// anchor kept (gnome-rows.md GN-89.3, GN-89.4, GN-89.8). GTK has one mode
    /// that selects several, which [`SelectionMode::Extended`] and
    /// [`SelectionMode::Multi`] both are; [`SelectionMode::Contiguous`], which
    /// it has not, holds one range, so an item turned over or added is
    /// selected alone.
    /// Under [`SelectionMode::Single`] the item is selected alone whatever
    /// `how` (GN-89.4: never unselected), under
    /// [`SelectionMode::NoSelection`] nothing is.
    pub(super) fn picked(
        &mut self,
        from: Option<(usize, usize)>,
        at: (usize, usize),
        how: RowPick,
        disabled: &dyn Fn(usize) -> bool,
    ) {
        self.pending = None;
        match (self.mode, how) {
            (SelectionMode::NoSelection, _) => {}
            (_, RowPick::Add) if self.set.contains(&self.unit_of(at)) => {}
            (SelectionMode::Single, _)
            | (_, RowPick::Alone)
            | (SelectionMode::Contiguous, RowPick::TurnOver | RowPick::Add) => {
                self.anchored_alone(at, disabled);
            }
            (SelectionMode::Extended | SelectionMode::Multi, RowPick::TurnOver | RowPick::Add) => {
                self.toggle_anchored(at, disabled);
            }
            (mode, RowPick::Range { keep }) => {
                let anchor = self.anchor.or(from).unwrap_or(at);
                self.anchor = Some(anchor);
                let range = self.range(anchor, at, disabled);
                if !keep || mode == SelectionMode::Contiguous {
                    self.set.clear();
                }
                self.set.extend(range);
                self.kept.clear();
            }
        }
    }

    /// Control with Shift and A in GNOME's view: nothing selected any more,
    /// but under [`SelectionMode::Single`], where it changes nothing
    /// (gnome-rows.md GN-89.6).
    pub(super) fn emptied(&mut self) {
        if self.mode != SelectionMode::Single {
            self.clear();
        }
    }

    /// The current item moved to `at` under WinUI 3's mode Multiple, by
    /// whatever key: the anchor goes with it (windows.md E117).
    pub(super) fn anchored(&mut self, at: (usize, usize)) {
        self.anchor = Some(at);
    }

    /// A key moved the current item from `from` (none where none was
    /// current) to `to` by `how`; `disabled` says which rows are disabled.
    ///
    /// * [`SelectionMode::Single`]: a plain key and Shift select `to`'s unit
    ///   alone (Shift with a key not measured there; as without); Control
    ///   in a view selecting rows or columns turns the unit over where it
    ///   stays in it and selects the new one alone where it leaves it
    ///   (kde-more.md K277, K1182, K1274), in one selecting cells selects
    ///   the cell alone (K294).
    /// * [`SelectionMode::Extended`]: a plain key selects `to`'s unit alone
    ///   and sets the anchor there; Shift selects the range from the anchor
    ///   to `to` beside the kept items, the anchor where it was (K1173,
    ///   K1258, K1268); Control keeps the selection and moves the anchor to
    ///   `to` (K1173, K1258, K1268, K1274, K1275).
    /// * [`SelectionMode::Multi`]: no key changes the selection (K1258,
    ///   K1259, K1262, K1269, K1274).
    /// * [`SelectionMode::Contiguous`]: a plain key and Control select `to`'s
    ///   unit alone, the anchor there; Shift as under `Extended`, nothing
    ///   kept beside the range (K1258, K1259, K1274, K1275).
    /// * [`SelectionMode::NoSelection`]: nothing (K1184).
    pub fn moved(
        &mut self,
        from: Option<(usize, usize)>,
        to: (usize, usize),
        how: SelectMove,
        disabled: &dyn Fn(usize) -> bool,
    ) {
        self.pending = None;
        match (self.mode, how) {
            (SelectionMode::NoSelection | SelectionMode::Multi, _) => {}
            (SelectionMode::Single, SelectMove::Plain | SelectMove::Shift) => {
                self.anchored_alone(to, disabled);
            }
            (SelectionMode::Single, SelectMove::Control) => {
                let unit = self.unit_of(to);
                let stays = from.is_some_and(|from| self.unit_of(from) == unit);
                if stays && self.unit != SelectionUnit::Items {
                    let had = self.set.remove(&unit);
                    self.set.clear();
                    if !had {
                        self.alone(to, disabled);
                    }
                    self.anchor = Some(to);
                } else {
                    self.anchored_alone(to, disabled);
                }
            }
            (SelectionMode::Extended | SelectionMode::Contiguous, SelectMove::Plain) => {
                self.anchored_alone(to, disabled);
            }
            (SelectionMode::Extended | SelectionMode::Contiguous, SelectMove::Shift) => {
                self.extend(from, to, disabled);
            }
            (SelectionMode::Extended, SelectMove::Control) => self.anchor = Some(to),
            (SelectionMode::Contiguous, SelectMove::Control) => self.anchored_alone(to, disabled),
        }
    }

    /// Space, with Control where `control`, on the current item `at`, whose
    /// row the caller has found enabled (a disabled current row takes
    /// neither, K275 (5)); the current item never moves (kde-more.md K1260,
    /// K1273):
    ///
    /// * [`SelectionMode::Single`]: Space selects it alone, Ctrl+Space turns
    ///   it over, selecting it alone where it was not selected (K271 (2),
    ///   K1273).
    /// * [`SelectionMode::Extended`]: Space adds it, a selected one kept;
    ///   Ctrl+Space turns it alone over, the anchor there, the others kept
    ///   beside a later Shift range (K1173: Ctrl+Space, then Shift+Up from
    ///   the item below the anchor's row selects both). Where Space alone
    ///   leaves the anchor is not measured: it is left where it was.
    /// * [`SelectionMode::Multi`]: both turn it alone over.
    /// * [`SelectionMode::Contiguous`]: both select it alone, the anchor
    ///   there.
    /// * [`SelectionMode::NoSelection`][]: nothing.
    pub fn space(&mut self, at: (usize, usize), control: bool, disabled: &dyn Fn(usize) -> bool) {
        self.pending = None;
        let unit = self.unit_of(at);
        match self.mode {
            SelectionMode::NoSelection => {}
            SelectionMode::Single => {
                if control && self.set.contains(&unit) {
                    self.set.remove(&unit);
                } else {
                    self.anchored_alone(at, disabled);
                }
            }
            SelectionMode::Extended if control => self.toggle_anchored(at, disabled),
            SelectionMode::Extended => {
                if self.unit == SelectionUnit::Columns || !disabled(at.0) {
                    self.set.insert(unit);
                }
            }
            SelectionMode::Multi => {
                if !self.set.remove(&unit)
                    && (self.unit == SelectionUnit::Columns || !disabled(at.0))
                {
                    self.set.insert(unit);
                }
            }
            SelectionMode::Contiguous => self.anchored_alone(at, disabled),
        }
    }

    /// Ctrl+A in a view of `rows` rows and `columns` columns: every unit
    /// selected, the disabled rows left out, the current item, the anchor
    /// and the kept items as they were, under `Extended`, `Multi` and
    /// `Contiguous` (kde-more.md K1173, K1258, K1269; with no current item
    /// too, none made current); nothing under `Single` and `NoSelection`,
    /// where it is not measured. Whether the key is taken: `false` under
    /// `Single`, whose view's own Ctrl+A stands.
    pub fn all(&mut self, rows: usize, columns: usize, disabled: &dyn Fn(usize) -> bool) -> bool {
        self.pending = None;
        match self.mode {
            SelectionMode::Single => false,
            SelectionMode::NoSelection => true,
            SelectionMode::Extended | SelectionMode::Multi | SelectionMode::Contiguous => {
                let last = (rows.saturating_sub(1), columns.saturating_sub(1));
                if rows > 0 && columns > 0 {
                    self.set = self.range((0, 0), last, disabled);
                }
                true
            }
        }
    }

    /// A press `press` on the item at `at`, whose row is enabled, the
    /// current item before it `current`, which the press has made `at`;
    /// `corner` gives the item at the viewport's top leading corner, none
    /// where no column reaches it, asked only for a Shift press with
    /// neither an anchor nor a current item (kde-more.md K1266).
    ///
    /// The left button:
    /// * [`SelectionMode::Single`]: the item selected alone, with Shift as
    ///   without (K282); Control on a selected item unselects it at the
    ///   release over it (K554), on another selects it alone.
    /// * [`SelectionMode::Extended`]: a plain press selects it alone, the
    ///   anchor there and nothing kept; on a selected item with others
    ///   selected it keeps the selection and its release over that item
    ///   drops the others (K1261, the middle button acting as the left);
    ///   Shift selects the range from the anchor beside the kept items
    ///   (K1173, K1267, K1275), from the current item where no anchor is
    ///   kept, from `corner` where none is current, nothing where `corner`
    ///   is none (K1266); Control turns it over at the press, the anchor
    ///   there (K446, K554, K1173). Control with Shift is not measured: as
    ///   Shift.
    /// * [`SelectionMode::Multi`]: a press, with Control too, turns the item
    ///   over (an unselected one measured, K1273's setups; a selected one
    ///   not measured, turned over as a header's press turns its column over
    ///   under `Multi`, K1264); with Shift it adds the item (K1267).
    /// * [`SelectionMode::Contiguous`]: a plain press as `Extended`'s;
    ///   Shift, and Control (as a header's press under `Contiguous`, K1264;
    ///   on an item not measured), select the range from the anchor alone.
    /// * [`SelectionMode::NoSelection`][]: nothing.
    ///
    /// The middle button acts as the left under `Single`, `Extended` and
    /// `Contiguous`, and under `Multi` changes nothing (K1261); with Shift or
    /// Control not measured, as the left with them.
    ///
    /// The right button: with Shift or Control nothing changes under
    /// `Extended`, `Multi` and `Contiguous`, the anchor too (K1263), and
    /// under `Single` the item is selected alone in a view selecting columns
    /// (K1276; in one selecting rows or cells as the left button, K293,
    /// K300); a plain press keeps a selection the item lies in and else
    /// selects it alone, the anchor there and nothing kept, under `Extended`
    /// and `Contiguous` (K1224, K1263, K1267, K1270, K1276), selects it alone
    /// under `Single`, and changes nothing under `Multi` (K1263, K1276).
    pub fn pressed(
        &mut self,
        at: (usize, usize),
        press: SelectPress,
        current: Option<(usize, usize)>,
        corner: &dyn Fn() -> Option<(usize, usize)>,
        disabled: &dyn Fn(usize) -> bool,
    ) {
        self.pending = None;
        let unit = self.unit_of(at);
        let selected = self.set.contains(&unit);
        let SelectPress {
            button,
            shift,
            control,
        } = press;
        let modified = shift || control;
        if button == MouseButton::Right {
            match self.mode {
                SelectionMode::NoSelection | SelectionMode::Multi => {}
                SelectionMode::Single if self.unit == SelectionUnit::Columns => {
                    self.anchored_alone(at, disabled);
                }
                SelectionMode::Single => self.left(at, press, current, corner, disabled),
                SelectionMode::Extended | SelectionMode::Contiguous if modified => {}
                SelectionMode::Extended | SelectionMode::Contiguous => {
                    if !selected {
                        self.alone(at, disabled);
                    }
                    self.anchor = Some(at);
                    self.kept.clear();
                }
            }
            return;
        }
        if button == MouseButton::Middle && self.mode == SelectionMode::Multi {
            return;
        }
        self.left(at, press, current, corner, disabled);
        if !modified
            && selected
            && self.set.len() > 1
            && matches!(
                self.mode,
                SelectionMode::Extended | SelectionMode::Contiguous
            )
        {
            self.pending = Some(Pending { unit, button });
        }
    }

    /// A press on `at` by the left button, or by one that acts as it
    /// ([`ItemSelection::pressed`]).
    fn left(
        &mut self,
        at: (usize, usize),
        press: SelectPress,
        current: Option<(usize, usize)>,
        corner: &dyn Fn() -> Option<(usize, usize)>,
        disabled: &dyn Fn(usize) -> bool,
    ) {
        let SelectPress {
            button,
            shift,
            control,
        } = press;
        let unit = self.unit_of(at);
        let selected = self.set.contains(&unit);
        match self.mode {
            SelectionMode::NoSelection => {}
            SelectionMode::Single => {
                if control && selected {
                    self.pending = Some(Pending { unit, button });
                } else {
                    self.anchored_alone(at, disabled);
                }
            }
            SelectionMode::Multi if shift => {
                if self.unit == SelectionUnit::Columns || !disabled(at.0) {
                    self.set.insert(unit);
                }
                self.anchor = Some(at);
            }
            SelectionMode::Multi => {
                if !self.set.remove(&unit)
                    && (self.unit == SelectionUnit::Columns || !disabled(at.0))
                {
                    self.set.insert(unit);
                }
                self.anchor = Some(at);
            }
            SelectionMode::Extended | SelectionMode::Contiguous
                if shift || (control && self.mode == SelectionMode::Contiguous) =>
            {
                match self.anchor.or(current).or_else(corner) {
                    Some(anchor) => {
                        self.anchor = Some(anchor);
                        if self.mode == SelectionMode::Contiguous {
                            self.kept.clear();
                        }
                        self.extend(Some(anchor), at, disabled);
                    }
                    None => self.set.clear(),
                }
            }
            SelectionMode::Extended if control => self.toggle_anchored(at, disabled),
            SelectionMode::Extended | SelectionMode::Contiguous => {
                if !(selected && self.set.len() > 1) {
                    self.alone(at, disabled);
                }
                self.anchor = Some(at);
                self.kept.clear();
            }
        }
    }

    /// A new press anywhere in the view, before an item takes it: a press
    /// whose release lay over no item, which [`ItemSelection::released`]
    /// did not hear, is over.
    pub(super) fn press_starts(&mut self) {
        self.pending = None;
    }

    /// A release of `button` over the item at `at`: it ends the press on a
    /// selected item ([`ItemSelection::pressed`]), dropping the others where
    /// it lies on that item, and under `Single` unselecting the item a
    /// Control press left to unselect (K554); a release elsewhere changes
    /// nothing (a drag from a selected item is not measured).
    pub fn released(&mut self, at: (usize, usize), button: MouseButton) {
        let Some(pending) = self.pending.take() else {
            return;
        };
        if pending.button != button || self.unit_of(at) != pending.unit {
            return;
        }
        if self.mode == SelectionMode::Single {
            self.set.remove(&pending.unit);
        } else {
            self.set.clear();
            self.set.insert(pending.unit);
        }
    }

    /// A press on a header's `section`, with `shift` and `control`, in a view
    /// of `rows` rows and `columns` columns; the press makes the section's
    /// first item current, (0, column) or (row, 0), a disabled one too, which
    /// the caller does (kde-more.md K1183, K1184, K1264, K1265). Whether the
    /// view takes the press: a view selecting rows takes no column's
    /// section, one selecting columns no row's (K1264, K1265).
    ///
    /// In a view selecting columns a column's section, under `Single` selects
    /// the column alone (K1183; with a modifier not measured, as without),
    /// under `Extended` alone, with Shift the range from the anchor column,
    /// with Control turns it over (K1264), under `Multi` turns it over with
    /// any modifier, under `Contiguous` alone, with Shift or Control the
    /// range. In a view selecting cells a section selects the enabled cells
    /// of its column or row alone, the anchor at its first item (K1265; with
    /// a modifier not measured, as without). A view selecting nothing takes
    /// both headers' sections and selects nothing (K1184, K1264).
    pub fn header_pressed(
        &mut self,
        section: HeaderSection,
        shift: bool,
        control: bool,
        (rows, columns): (usize, usize),
        disabled: &dyn Fn(usize) -> bool,
    ) -> bool {
        self.pending = None;
        let first = match section {
            HeaderSection::Column(col) => (0, col),
            HeaderSection::Row(row) => (row, 0),
        };
        match (self.mode, self.unit, section) {
            (SelectionMode::NoSelection, ..) => true,
            (_, SelectionUnit::Rows, HeaderSection::Column(_))
            | (_, SelectionUnit::Columns, HeaderSection::Row(_)) => false,
            (_, SelectionUnit::Rows, HeaderSection::Row(_)) => {
                self.anchored_alone(first, disabled);
                true
            }
            (_, SelectionUnit::Items, section) => {
                let last = match section {
                    HeaderSection::Column(col) => (rows.saturating_sub(1), col),
                    HeaderSection::Row(row) => (row, columns.saturating_sub(1)),
                };
                self.set = if rows > 0 && columns > 0 {
                    self.range(first, last, disabled)
                } else {
                    BTreeSet::new()
                };
                self.anchor = Some(first);
                self.kept.clear();
                true
            }
            (mode, SelectionUnit::Columns, HeaderSection::Column(_)) => {
                match mode {
                    SelectionMode::Multi => {
                        let unit = self.unit_of(first);
                        if !self.set.remove(&unit) {
                            self.set.insert(unit);
                        }
                        self.anchor = Some(first);
                    }
                    SelectionMode::Extended if shift => {
                        let anchor = self.anchor;
                        self.extend(anchor, first, disabled);
                    }
                    SelectionMode::Extended if control => self.toggle_anchored(first, disabled),
                    SelectionMode::Contiguous if shift || control => {
                        self.kept.clear();
                        let anchor = self.anchor;
                        self.extend(anchor, first, disabled);
                    }
                    _ => self.anchored_alone(first, disabled),
                }
                true
            }
        }
    }

    /// The rows `moved` maps, each unit's and item's row through it, a unit
    /// whose row it gives none for dropped, the anchor too.
    fn remap(&mut self, moved: impl Fn(usize) -> Option<usize>) {
        if self.unit == SelectionUnit::Columns {
            self.anchor = self
                .anchor
                .and_then(|(row, col)| moved(row).map(|row| (row, col)));
            return;
        }
        let map = |set: &BTreeSet<(usize, usize)>| {
            set.iter()
                .filter_map(|&(row, col)| moved(row).map(|row| (row, col)))
                .collect::<BTreeSet<_>>()
        };
        self.set = map(&self.set);
        self.kept = map(&self.kept);
        self.anchor = self
            .anchor
            .and_then(|(row, col)| moved(row).map(|row| (row, col)));
        self.pending = None;
    }

    /// The rows moved as `moved` maps them, by item, as a tree's rows move
    /// when a folder opens or closes: each selected unit, each kept item and
    /// the anchor follow their row, and those whose row it gives none for
    /// leave them.
    pub fn remapped(&mut self, moved: impl Fn(usize) -> Option<usize>) {
        self.remap(moved);
    }

    /// `count` rows were inserted at `row`: the items at or after it move
    /// down with them.
    pub fn inserted(&mut self, row: usize, count: usize) {
        self.remap(|at| {
            Some(if at >= row {
                at.saturating_add(count)
            } else {
                at
            })
        });
    }

    /// `count` rows were removed from `row` on: the items in them leave the
    /// selection, the kept items and the anchor, and those after them move
    /// up.
    pub fn removed(&mut self, row: usize, count: usize) {
        let end = row.saturating_add(count);
        self.remap(|at| {
            if at < row {
                Some(at)
            } else {
                at.checked_sub(count).filter(|_| at >= end)
            }
        });
    }

    /// The rows were reordered: `to` holds each row's new place at its old
    /// one, a row past its end keeping its place.
    pub fn reordered(&mut self, to: &[usize]) {
        self.remap(|at| Some(to.get(at).copied().unwrap_or(at)));
    }

    /// The rows were replaced: nothing is selected, no anchor nor kept item.
    pub fn replaced(&mut self) {
        self.clear();
    }

    /// The current item's row was removed (after [`ItemSelection::removed`])
    /// and `now` became current, under `Extended`, `Multi` and `Contiguous`:
    /// the anchor moves to it and every item still selected is kept beside a
    /// later Shift range (kde-more.md K1278: rows 3-6 with 3 current, 3
    /// removed, then Shift+Down from the new current row 2 gives 2-5).
    pub fn current_removed(&mut self, now: Option<(usize, usize)>) {
        self.kept = self.set.clone();
        self.anchor = now;
        self.pending = None;
    }
}

/// Where a view's Menu key opens its context menu, as KDE's Qt item views
/// place it (kde-more.md K1185, probe Q65, a table; K1218 to K1223, probe
/// Q72, a list and a tree; X11, scale 1): the menu's anchor in the window,
/// and on which side of it the menu opens right to left. Shift+F10 opens no
/// menu in such a view (K1185, K1221).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyMenuPlace {
    /// The point the menu opens at, in the window: the current item's
    /// centre, wherever it lies, in view or scrolled out of it, the view not
    /// scrolled; with no current item the view's middle.
    pub at: Point<Pixels>,
    /// The current item, its row and its column (a list's 0), where one is.
    pub item: Option<(usize, usize)>,
    /// Right to left, whether the menu's top right corner lies at `at`, as a
    /// menu the pointer opens (K701), because the pointer was last seen
    /// near `at`; else its top left corner lies there, as always left to
    /// right.
    pub ends_at: bool,
}

/// The centre of a span `start` long `length`, along one axis, in the
/// window, of an item in a viewport whose top left corner lies at `origin`
/// on that axis, as `QRect::center` gives it in the viewport's own
/// coordinates: `x + (w − 1) / 2` in whole pixels, the division truncating
/// toward zero, then taken back to the window (kde-more.md K1218, K1219:
/// a list's row at viewport y −72 to −49, the viewport at y 2 of the view,
/// gives −58, where flooring would give −59). Fractions of a logical pixel
/// are truncated as Qt's integer rectangle has none (scale 1 alone
/// measured).
#[must_use]
pub(super) fn qt_centre(origin: f32, start: f32, length: f32) -> f32 {
    let own = (start - origin).trunc();
    let last = own + length.trunc() - 1.0;
    origin + ((own + last) / 2.0).trunc()
}

/// The centre of a table's cell whose place in the window, its grid lines
/// with it, is `cell`, in a viewport whose top left corner lies at `view`,
/// as KDE's table gives it ([`qt_centre`] on each axis): of the cell less
/// its lines, where it has any, each `line` wide, along its lower edge and
/// down its right, where `rtl` its left (kde-more.md K1185: a cell 100 wide
/// and 30 high has the box 99 x 29 in both directions).
#[must_use]
pub(super) fn cell_centre(
    view: Point<Pixels>,
    mut cell: gpui::Bounds<Pixels>,
    line: Option<f32>,
    rtl: bool,
) -> Point<Pixels> {
    if let Some(line) = line.map(px) {
        if rtl {
            cell.origin.x = plus(cell.origin.x, line);
        }
        cell.size.width = minus(cell.size.width, line);
        cell.size.height = minus(cell.size.height, line);
    }
    let along = |view: Pixels, start: Pixels, length: Pixels| {
        px(qt_centre(
            f32::from(view),
            f32::from(start),
            f32::from(length),
        ))
    };
    gpui::point(
        along(view.x, cell.origin.x, cell.size.width),
        along(view.y, cell.origin.y, cell.size.height),
    )
}

/// The middle of a view of `size`, from its top left corner `origin`, where
/// the Menu key opens a view's menu with no current item: `(w / 2,
/// (h − 1) / 2)` rounded down, in both directions (kde-more.md K1220: a view
/// of 340 x 202 gives (170, 100), 341 x 203 (170, 101), 342 x 204 (171,
/// 101); K1185's 400 x 342, (200, 170)).
#[must_use]
pub(super) fn view_middle(origin: Point<Pixels>, size: gpui::Size<Pixels>) -> Point<Pixels> {
    let w = f32::from(size.width).trunc();
    let h = f32::from(size.height).trunc();
    gpui::point(
        px(f32::from(origin.x) + (w / 2.0).floor()),
        px(f32::from(origin.y) + ((h - 1.0) / 2.0).floor()),
    )
}

/// Whether the pointer, last seen by the window at `pointer`, lies near
/// enough to the Menu key's anchor `at` for a right-to-left menu to open
/// with its top right corner there: from 3 px left of and above it to 2 px
/// right of and below it, on each axis (kde-more.md K1186, K1223: +3 or
/// −4 on either axis opens it at its left corner; measured at scale 1, in
/// whole pixels).
#[must_use]
pub(super) fn pointer_near(pointer: Point<Pixels>, at: Point<Pixels>) -> bool {
    let near = |p: Pixels, a: Pixels| (-3.0..=2.0).contains(&(f32::from(p) - f32::from(a)));
    near(pointer.x, at.x) && near(pointer.y, at.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No row disabled.
    const NONE: &dyn Fn(usize) -> bool = &none;
    /// No item at the viewport's corner.
    const NO_CORNER: &dyn Fn() -> Option<(usize, usize)> = &no_corner;

    fn none(_: usize) -> bool {
        false
    }

    fn no_corner() -> Option<(usize, usize)> {
        None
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

    fn rows(s: &ItemSelection) -> Vec<usize> {
        s.rows()
    }

    fn columns(s: &ItemSelection) -> Vec<usize> {
        s.units().map(|(_, c)| c).collect()
    }

    /// A selection by rows in `mode` after a click on `row`.
    fn clicked(mode: SelectionMode, row: usize) -> ItemSelection {
        let mut s = ItemSelection::new(mode, SelectionUnit::Rows);
        s.pressed((row, 0), left(), None, NO_CORNER, NONE);
        s.released((row, 0), MouseButton::Left);
        s
    }

    /// KQ-63.3 (K1173): from a click on row 5, Shift+Down and Shift+Up
    /// extend and shrink from it: 5, 5-6, 5-7, 5-6, 5, 4-5, 3-5.
    #[test]
    fn shift_down_and_up_extend_and_shrink_from_the_clicked_row() {
        let mut s = clicked(SelectionMode::Extended, 5);
        let mut at = 5_usize;
        for (down, want) in [
            (true, vec![5, 6]),
            (true, vec![5, 6, 7]),
            (false, vec![5, 6]),
            (false, vec![5]),
            (false, vec![4, 5]),
            (false, vec![3, 4, 5]),
        ] {
            let to = if down { at + 1 } else { at - 1 };
            s.moved(Some((at, 0)), (to, 0), SelectMove::Shift, NONE);
            at = to;
            assert_eq!(rows(&s), want, "to {to}");
        }
    }

    /// KQ-63.3 (K1173): after a Ctrl+click on row 8 with row 5 selected,
    /// Shift+Down gives 5 and 8-9, then Shift+Up 5 and 8, 5 and 7-8, 5-8.
    #[test]
    fn a_control_click_keeps_the_earlier_rows_beside_the_range() {
        let mut s = clicked(SelectionMode::Extended, 5);
        s.pressed(
            (8, 0),
            press(MouseButton::Left, false, true),
            Some((5, 0)),
            NO_CORNER,
            NONE,
        );
        assert_eq!(rows(&s), [5, 8]);
        s.moved(Some((8, 0)), (9, 0), SelectMove::Shift, NONE);
        assert_eq!(rows(&s), [5, 8, 9]);
        for (from, to, want) in [
            (9, 8, vec![5, 8]),
            (8, 7, vec![5, 7, 8]),
            (7, 6, vec![5, 6, 7, 8]),
            (6, 5, vec![5, 6, 7, 8]),
        ] {
            s.moved(Some((from, 0)), (to, 0), SelectMove::Shift, NONE);
            assert_eq!(rows(&s), want, "to {to}");
        }
    }

    /// KQ-63.3 (K1173): after a click on 5, Shift+Down (5-6) and Ctrl+Down
    /// twice (current 8), Shift+Down gives 8-9 alone; Ctrl+Space then
    /// unselects 9; Shift+Up gives 8-9 (the anchor 9).
    #[test]
    fn after_control_moves_shift_drops_the_earlier_rows() {
        let mut s = clicked(SelectionMode::Extended, 5);
        s.moved(Some((5, 0)), (6, 0), SelectMove::Shift, NONE);
        s.moved(Some((6, 0)), (7, 0), SelectMove::Control, NONE);
        s.moved(Some((7, 0)), (8, 0), SelectMove::Control, NONE);
        assert_eq!(rows(&s), [5, 6], "Control moves keep the selection");
        s.moved(Some((8, 0)), (9, 0), SelectMove::Shift, NONE);
        assert_eq!(rows(&s), [8, 9]);
        s.space((9, 0), true, NONE);
        assert_eq!(rows(&s), [8]);
        s.moved(Some((9, 0)), (8, 0), SelectMove::Shift, NONE);
        assert_eq!(rows(&s), [8, 9]);
    }

    /// KQ-63.3 (K1173): Ctrl+A selects every row and keeps the anchor: a
    /// Shift+Down from row 6 after it gives 6-7; a plain Down selects the
    /// next row alone.
    #[test]
    fn control_a_selects_all_and_keeps_the_anchor() {
        let mut s = clicked(SelectionMode::Extended, 5);
        s.moved(Some((5, 0)), (6, 0), SelectMove::Plain, NONE);
        assert!(s.all(40, 1, NONE));
        assert_eq!(rows(&s).len(), 40);
        let mut shifted = s.clone();
        shifted.moved(Some((6, 0)), (7, 0), SelectMove::Shift, NONE);
        assert_eq!(rows(&shifted), [6, 7]);
        s.moved(Some((6, 0)), (7, 0), SelectMove::Plain, NONE);
        assert_eq!(rows(&s), [7]);
    }

    /// KQ-77.1 (K1258), a column-selecting table from a click on (5, 1):
    /// Extended Shift+Right gives columns 1-2, Shift+Down keeps column 1,
    /// Ctrl+Right keeps column 1 and Space then adds column 2; Ctrl+A then
    /// Ctrl+Space gives columns 0 and 2. Multi: Shift and Control move only,
    /// Space turns the column over. Contiguous: Ctrl+Right selects column 2
    /// alone, Ctrl+Down keeps column 1, Space keeps it.
    #[test]
    fn a_column_tables_keys_by_mode() {
        let click = |mode| {
            let mut s = ItemSelection::new(mode, SelectionUnit::Columns);
            s.pressed((5, 1), left(), None, NO_CORNER, NONE);
            s
        };
        let mut s = click(SelectionMode::Extended);
        assert_eq!(columns(&s), [1]);
        let mut right = s.clone();
        right.moved(Some((5, 1)), (5, 2), SelectMove::Shift, NONE);
        assert_eq!(columns(&right), [1, 2]);
        let mut down = s.clone();
        down.moved(Some((5, 1)), (6, 1), SelectMove::Shift, NONE);
        assert_eq!(columns(&down), [1]);
        let mut control = s.clone();
        control.moved(Some((5, 1)), (5, 2), SelectMove::Control, NONE);
        assert_eq!(columns(&control), [1]);
        control.space((5, 2), false, NONE);
        assert_eq!(columns(&control), [1, 2]);
        assert!(s.all(12, 3, NONE));
        s.space((5, 1), true, NONE);
        assert_eq!(columns(&s), [0, 2]);

        let mut s = click(SelectionMode::Multi);
        s.moved(Some((5, 1)), (5, 2), SelectMove::Shift, NONE);
        s.moved(Some((5, 2)), (5, 1), SelectMove::Control, NONE);
        assert_eq!(columns(&s), [1]);
        s.space((5, 1), false, NONE);
        assert!(s.is_empty());

        let mut s = click(SelectionMode::Contiguous);
        let mut down = s.clone();
        down.moved(Some((5, 1)), (6, 1), SelectMove::Control, NONE);
        assert_eq!(columns(&down), [1]);
        s.moved(Some((5, 1)), (5, 2), SelectMove::Control, NONE);
        assert_eq!(columns(&s), [2]);
        s.space((5, 2), false, NONE);
        s.space((5, 2), true, NONE);
        assert_eq!(columns(&s), [2], "Contiguous never turns it over");
    }

    /// KQ-77.1 (K1258) from the Tab in ((0, 0) current, nothing selected):
    /// Extended Shift+Right gives columns 0-1, Shift+Down column 0 (the
    /// range from the current item, K1266); Contiguous Ctrl+Right selects
    /// column 1.
    #[test]
    fn from_the_tab_in_the_range_starts_at_the_current_item() {
        let fresh = |mode| ItemSelection::new(mode, SelectionUnit::Columns);
        let mut s = fresh(SelectionMode::Extended);
        s.moved(Some((0, 0)), (0, 1), SelectMove::Shift, NONE);
        assert_eq!(columns(&s), [0, 1]);
        let mut s = fresh(SelectionMode::Extended);
        s.moved(Some((0, 0)), (1, 0), SelectMove::Shift, NONE);
        assert_eq!(columns(&s), [0]);
        let mut s = fresh(SelectionMode::Extended);
        s.moved(Some((0, 0)), (0, 1), SelectMove::Control, NONE);
        assert!(s.is_empty(), "Ctrl+Right selects nothing");
        let mut s = fresh(SelectionMode::Contiguous);
        s.moved(Some((0, 0)), (0, 1), SelectMove::Control, NONE);
        assert_eq!(columns(&s), [1]);
        let mut s = ItemSelection::new(SelectionMode::Extended, SelectionUnit::Rows);
        s.moved(Some((3, 0)), (4, 0), SelectMove::Shift, NONE);
        assert_eq!(rows(&s), [3, 4], "K1266: row 3 current by code");
    }

    /// KQ-77.3 and KQ-78.1 (K1260, K1273): Space and Ctrl+Space by mode,
    /// the current row 6 unselected with row 3 selected, then selected with
    /// rows 3 and 5 selected (5 current).
    #[test]
    fn space_and_control_space_by_mode() {
        let start = |mode| {
            let mut s = clicked(mode, 3);
            if mode == SelectionMode::Multi {
                s.pressed((5, 0), left(), Some((3, 0)), NO_CORNER, NONE);
            } else {
                s.pressed(
                    (5, 0),
                    press(MouseButton::Left, mode == SelectionMode::Contiguous, true),
                    Some((3, 0)),
                    NO_CORNER,
                    NONE,
                );
            }
            s
        };
        // Unselected current row 6.
        let mut s = clicked(SelectionMode::Extended, 3);
        s.space((6, 0), false, NONE);
        assert_eq!(rows(&s), [3, 6]);
        s.space((6, 0), false, NONE);
        assert_eq!(rows(&s), [3, 6], "a second Space keeps it");
        let mut s = clicked(SelectionMode::Extended, 3);
        s.space((6, 0), true, NONE);
        assert_eq!(rows(&s), [3, 6]);
        s.space((6, 0), true, NONE);
        assert_eq!(rows(&s), [3]);
        let mut s = clicked(SelectionMode::Contiguous, 3);
        s.space((6, 0), false, NONE);
        assert_eq!(rows(&s), [6]);
        // Selected current row 5 with 3.
        let mut s = start(SelectionMode::Extended);
        assert_eq!(rows(&s), [3, 5]);
        s.space((5, 0), false, NONE);
        assert_eq!(rows(&s), [3, 5], "Extended: Space changes nothing");
        s.space((5, 0), true, NONE);
        assert_eq!(rows(&s), [3]);
        let mut s = start(SelectionMode::Multi);
        assert_eq!(rows(&s), [3, 5]);
        s.space((5, 0), false, NONE);
        assert_eq!(rows(&s), [3]);
        s.space((5, 0), true, NONE);
        assert_eq!(rows(&s), [3, 5]);
        let mut s = start(SelectionMode::Contiguous);
        assert_eq!(rows(&s), [3, 4, 5]);
        s.space((5, 0), true, NONE);
        assert_eq!(rows(&s), [5]);
    }

    /// KQ-77.4 (K1261): Extended, rows 3 and 5 selected, a middle press on
    /// row 3 keeps both and its release drops row 5; Multi's middle press
    /// changes nothing.
    #[test]
    fn a_press_inside_a_selection_drops_the_others_at_its_release() {
        let mut s = clicked(SelectionMode::Extended, 3);
        s.pressed(
            (5, 0),
            press(MouseButton::Left, false, true),
            Some((3, 0)),
            NO_CORNER,
            NONE,
        );
        let middle = press(MouseButton::Middle, false, false);
        s.pressed((3, 0), middle, Some((5, 0)), NO_CORNER, NONE);
        assert_eq!(rows(&s), [3, 5], "at the press");
        s.released((3, 0), MouseButton::Middle);
        assert_eq!(rows(&s), [3], "at the release");
        let mut s = clicked(SelectionMode::Multi, 3);
        s.pressed((8, 0), middle, Some((3, 0)), NO_CORNER, NONE);
        assert_eq!(rows(&s), [3]);
    }

    /// KQ-77.6, KQ-77.10, KQ-77.13, KQ-72.7 (K1224, K1263, K1267, K1270):
    /// Extended, rows 3 and 5 selected, 5 current: a plain right press on
    /// row 3 keeps both and Shift+click 1 then gives 1-3; on row 8 selects
    /// it alone; with Control on row 8 changes nothing.
    #[test]
    fn a_right_press_keeps_a_selection_it_lands_in_and_anchors_there() {
        let start = || {
            let mut s = clicked(SelectionMode::Extended, 3);
            s.pressed(
                (5, 0),
                press(MouseButton::Left, false, true),
                Some((3, 0)),
                NO_CORNER,
                NONE,
            );
            s
        };
        let right = press(MouseButton::Right, false, false);
        let mut s = start();
        s.pressed((3, 0), right, Some((5, 0)), NO_CORNER, NONE);
        assert_eq!(rows(&s), [3, 5]);
        s.pressed(
            (1, 0),
            press(MouseButton::Left, true, false),
            Some((3, 0)),
            NO_CORNER,
            NONE,
        );
        assert_eq!(rows(&s), [1, 2, 3], "row 5 dropped");
        let mut s = start();
        s.pressed((8, 0), right, Some((5, 0)), NO_CORNER, NONE);
        assert_eq!(rows(&s), [8]);
        let mut s = start();
        s.pressed(
            (8, 0),
            press(MouseButton::Right, false, true),
            Some((5, 0)),
            NO_CORNER,
            NONE,
        );
        assert_eq!(rows(&s), [3, 5]);
    }

    /// KQ-77.9 (K1266): with nothing current a Shift+click selects from the
    /// viewport's top leading item; where no column reaches it, nothing.
    #[test]
    fn a_shift_click_with_nothing_current_starts_at_the_corner() {
        let shift = press(MouseButton::Left, true, false);
        let mut s = ItemSelection::new(SelectionMode::Extended, SelectionUnit::Rows);
        s.pressed((6, 0), shift, None, &|| Some((0, 0)), NONE);
        assert_eq!(rows(&s), [0, 1, 2, 3, 4, 5, 6]);
        let mut s = ItemSelection::new(SelectionMode::Extended, SelectionUnit::Items);
        s.pressed((6, 1), shift, None, &|| Some((0, 2)), NONE);
        assert_eq!(s.units().count(), 14, "rows 0-6 x columns 1-2");
        let mut s = ItemSelection::new(SelectionMode::Extended, SelectionUnit::Rows);
        s.pressed((6, 0), shift, None, NO_CORNER, NONE);
        assert!(s.is_empty());
    }

    /// KQ-78.3 (K1275): after a click on 3 and a Ctrl+click on 5,
    /// Ctrl+Shift+Home (a Control move to row 0) keeps rows 3 and 5, and a
    /// Shift+click on 2 then gives 0-3; Ctrl+Shift+End and a Shift+click on
    /// 8 give 3 and 8-11.
    #[test]
    fn control_shift_home_moves_the_anchor_and_keeps_the_rest() {
        let start = || {
            let mut s = clicked(SelectionMode::Extended, 3);
            s.pressed(
                (5, 0),
                press(MouseButton::Left, false, true),
                Some((3, 0)),
                NO_CORNER,
                NONE,
            );
            s
        };
        let shift = press(MouseButton::Left, true, false);
        let mut s = start();
        s.moved(Some((5, 0)), (0, 0), SelectMove::Control, NONE);
        assert_eq!(rows(&s), [3, 5]);
        s.pressed((2, 0), shift, Some((0, 0)), NO_CORNER, NONE);
        assert_eq!(rows(&s), [0, 1, 2, 3]);
        let mut s = start();
        s.moved(Some((5, 0)), (11, 0), SelectMove::Control, NONE);
        s.pressed((8, 0), shift, Some((11, 0)), NO_CORNER, NONE);
        assert_eq!(rows(&s), [3, 8, 9, 10, 11]);
    }

    /// KQ-78.6 (K1278): rows 3-6, 3 current (click 6, Shift+click 3), row 3
    /// removed: rows 3-5 (the old 4-6), and after row 2 became current
    /// Shift+Down gives 2-5.
    #[test]
    fn removing_the_current_row_keeps_the_rest_and_anchors_at_the_new_one() {
        let mut s = clicked(SelectionMode::Contiguous, 6);
        s.pressed(
            (3, 0),
            press(MouseButton::Left, true, false),
            Some((6, 0)),
            NO_CORNER,
            NONE,
        );
        assert_eq!(rows(&s), [3, 4, 5, 6]);
        s.removed(3, 1);
        assert_eq!(rows(&s), [3, 4, 5]);
        s.current_removed(Some((2, 0)));
        s.moved(Some((2, 0)), (3, 0), SelectMove::Shift, NONE);
        assert_eq!(rows(&s), [2, 3, 4, 5]);
    }

    /// The anchor and the kept rows follow their items (iced review 64, M1):
    /// a Ctrl+click keeps row 1 beside an anchor at 3; a reorder moving row
    /// 1 to 4 and row 3 to 0 keeps those items, and a Shift range from the
    /// anchor's new place keeps row 1's.
    #[test]
    fn the_anchor_and_the_kept_rows_go_with_their_items() {
        let mut s = clicked(SelectionMode::Extended, 1);
        s.pressed(
            (3, 0),
            press(MouseButton::Left, false, true),
            Some((1, 0)),
            NO_CORNER,
            NONE,
        );
        s.reordered(&[1, 4, 2, 0, 3]);
        assert_eq!(rows(&s), [0, 4]);
        assert_eq!(s.anchor(), Some((0, 0)));
        s.moved(Some((0, 0)), (1, 0), SelectMove::Shift, NONE);
        assert_eq!(rows(&s), [0, 1, 4]);
        s.clear();
        s.moved(Some((1, 0)), (2, 0), SelectMove::Shift, NONE);
        assert_eq!(rows(&s), [1, 2], "a clear by code keeps nothing back");
        let mut s = clicked(SelectionMode::Extended, 2);
        s.inserted(0, 3);
        assert_eq!(rows(&s), [5]);
        s.removed(5, 1);
        assert!(s.is_empty());
        assert_eq!(s.anchor(), None);
    }

    /// KQ-77.7 (K1264): a column-selecting table's header, Extended from
    /// column 1: plain 2 alone, Shift 1-2, Control adds 2 and on 1 removes
    /// it; Multi turns over; Contiguous Control gives the range; the vertical
    /// header is not taken.
    #[test]
    fn a_column_headers_press_by_mode() {
        let from = |mode| {
            let mut s = ItemSelection::new(mode, SelectionUnit::Columns);
            s.header_pressed(HeaderSection::Column(1), false, false, (12, 3), NONE);
            s
        };
        let mut s = from(SelectionMode::Extended);
        s.header_pressed(HeaderSection::Column(2), true, false, (12, 3), NONE);
        assert_eq!(columns(&s), [1, 2]);
        let mut s = from(SelectionMode::Extended);
        s.header_pressed(HeaderSection::Column(2), false, true, (12, 3), NONE);
        assert_eq!(columns(&s), [1, 2]);
        let mut s = from(SelectionMode::Extended);
        s.header_pressed(HeaderSection::Column(1), false, true, (12, 3), NONE);
        assert!(s.is_empty());
        let mut s = from(SelectionMode::Multi);
        s.header_pressed(HeaderSection::Column(1), false, false, (12, 3), NONE);
        assert!(s.is_empty());
        let mut s = from(SelectionMode::Contiguous);
        s.header_pressed(HeaderSection::Column(2), false, true, (12, 3), NONE);
        assert_eq!(columns(&s), [1, 2]);
        assert!(!s.header_pressed(HeaderSection::Row(8), false, false, (12, 3), NONE));
        assert_eq!(columns(&s), [1, 2]);
    }

    /// KQ-77.8 (K1265): with row 0 disabled a cell table's column header
    /// selects rows 1-11 of the column.
    #[test]
    fn a_header_press_selects_the_enabled_cells() {
        let mut s = ItemSelection::new(SelectionMode::Extended, SelectionUnit::Items);
        assert!(s.header_pressed(HeaderSection::Column(0), false, false, (12, 3), &|r| r == 0));
        assert_eq!(s.units().count(), 11);
        assert!(!s.is_selected(0, 0));
        assert!(s.is_selected(1, 0));
    }

    /// K1182, K1277: Single in a column table: Control inside the current
    /// column turns it over, to another column selects it alone.
    #[test]
    fn single_control_turns_the_column_over() {
        let mut s = ItemSelection::new(SelectionMode::Single, SelectionUnit::Columns);
        s.pressed((5, 0), left(), None, NO_CORNER, NONE);
        s.moved(Some((5, 0)), (0, 0), SelectMove::Control, NONE);
        assert!(s.is_empty());
        s.moved(Some((0, 0)), (0, 1), SelectMove::Control, NONE);
        assert_eq!(columns(&s), [1]);
    }

    /// KQ-72.2 (K1219): a list's row at viewport y −72 to −49 (24 high),
    /// the viewport at y 2 of the view, centres at −58 in the view; flooring
    /// would give −59. The tree's row 1 scrolled to 9 gives −148: its cell
    /// 24 high at viewport y −192 to −169 under a viewport at y 32 (rows 24
    /// apart, row 3 at 115 unscrolled, K1218), where flooring gives −149.
    #[test]
    fn the_menu_keys_point_truncates_toward_zero_in_the_viewport() {
        assert_eq!(qt_centre(2.0, -70.0, 24.0), -58.0);
        assert_eq!(qt_centre(32.0, -160.0, 24.0), -148.0);
        assert_eq!(qt_centre(32.0, 104.0, 24.0), 115.0);
        // KQ-72.1 (K1218): row 3 at viewport y 72, x 0..315, the viewport
        // at (2, 2): (159, 85).
        assert_eq!(qt_centre(2.0, 2.0, 315.0), 159.0);
        assert_eq!(qt_centre(2.0, 74.0, 24.0), 85.0);
    }

    /// KQ-65.4 (K1185): cells of 100 x 30 with a grid line of 1, the
    /// viewport at (30, 32) of the view, right to left at (23, 32): cell
    /// (5, 1), cell (17, 2) with the table scrolled to its end, and cell
    /// (5, 1) scrolled out above. With the line in the box cell (5, 1)'s
    /// centre would be (218, 196) right to left.
    #[test]
    fn the_menu_keys_point_in_a_table_leaves_the_grid_line_out() {
        let at = |view: (f32, f32), cell: (f32, f32), rtl: bool| {
            let view = gpui::point(px(view.0), px(view.1));
            let cell = gpui::Bounds::new(
                view + gpui::point(px(cell.0), px(cell.1)),
                gpui::size(px(100.), px(30.)),
            );
            let at = cell_centre(view, cell, Some(1.0), rtl);
            (f32::from(at.x), f32::from(at.y))
        };
        let (ltr, rtl) = ((30., 32.), (23., 32.));
        assert_eq!(at(ltr, (100., 150.), false), (179., 196.));
        assert_eq!(at(rtl, (146., 150.), true), (219., 196.));
        assert_eq!(at(ltr, (200., 218.), false), (279., 264.));
        assert_eq!(at(rtl, (46., 218.), true), (119., 264.));
        assert_eq!(at(ltr, (100., -142.), false), (179., -96.));
    }

    /// KQ-72.3 (K1220): the view's middle with no current item.
    #[test]
    fn the_menu_key_with_no_current_item_opens_at_the_views_middle() {
        for (w, h, x, y) in [
            (340.0, 202.0, 170.0, 100.0),
            (341.0, 203.0, 170.0, 101.0),
            (342.0, 204.0, 171.0, 101.0),
            (400.0, 342.0, 200.0, 170.0),
        ] {
            let at = view_middle(gpui::point(px(0.), px(0.)), gpui::size(px(w), px(h)));
            assert_eq!(at, gpui::point(px(x), px(y)), "{w} x {h}");
        }
    }

    /// KQ-65.5, KQ-72.6 (K1186, K1223): the window round the anchor where a
    /// right-to-left menu opens leftward: −3 to +2 on each axis.
    #[test]
    fn the_pointer_near_the_anchor_spans_three_before_and_two_after() {
        let at = gpui::point(px(429.), px(394.));
        let off = |dx: f32, dy: f32| gpui::point(px(429. + dx), px(394. + dy));
        for (dx, dy) in [
            (0., 0.),
            (1., 0.),
            (-1., 0.),
            (2., 0.),
            (-3., 0.),
            (0., -3.),
            (-3., -3.),
            (2., -2.),
        ] {
            assert!(pointer_near(off(dx, dy), at), "({dx}, {dy})");
        }
        for (dx, dy) in [(3., 0.), (-4., 0.), (0., 3.), (0., -4.), (3., 3.)] {
            assert!(!pointer_near(off(dx, dy), at), "({dx}, {dy})");
        }
    }
}
