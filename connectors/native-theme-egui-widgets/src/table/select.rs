//! [`Selection`]: what a [`Table`](super::Table) or a [`List`](crate::list::List) selects where
//! it keeps its selection itself, and the rules its keys and presses change that selection by
//! (kde-more.md K274, K277, K1172, K1173, K1182 to K1184; probe Q77, K1258 to K1270).

use std::collections::BTreeSet;

/// What a [`Table`](super::Table) or a [`List`](crate::list::List) selects where it keeps its
/// selection itself ([`Table::selection`](super::Table::selection)), as a `QTableWidget`'s or a
/// `QListWidget`'s selection behaviour and mode: rows or columns, one at a time
/// (`SingleSelection`) or several (`ExtendedSelection`), or nothing (`NoSelection`). A list
/// selects rows or nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Selection {
    /// One row at a time (`SelectRows`, `SingleSelection`).
    Row,
    /// Several rows (`SelectRows`, `ExtendedSelection`; kde-more.md K1172, K1173; K1260 to
    /// K1270).
    Rows,
    /// One column at a time (`SelectColumns`, `SingleSelection`; K1182, K1183).
    Column,
    /// Several columns (`SelectColumns`, `ExtendedSelection`; K1182, K1183, K1258, K1264).
    Columns,
    /// Nothing (`NoSelection`; K1184): no cell is ever selected, the current cell ringed
    /// whenever the view has the focus.
    Nothing,
}

impl Selection {
    /// Whether it selects columns.
    pub(crate) fn columns(self) -> bool {
        matches!(self, Self::Column | Self::Columns)
    }

    /// Whether it selects rows.
    pub(crate) fn rows(self) -> bool {
        matches!(self, Self::Row | Self::Rows)
    }

    /// Whether several lines may be selected at once.
    pub(crate) fn several(self) -> bool {
        matches!(self, Self::Rows | Self::Columns)
    }

    /// The line a cell `(row, column)` lies in: its row, or its column where it selects columns.
    pub(crate) fn line(self, (row, column): (usize, usize)) -> usize {
        if self.columns() { column } else { row }
    }
}

/// The key a move was made by ([`Act::Moved`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum By {
    /// An arrow, a page key, Home or End.
    Key,
    /// Ctrl+Home or Ctrl+End.
    Corner,
    /// Tab, or Shift+Tab where `back`.
    Tab { back: bool },
}

/// What changes the selection ([`Kept::apply`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    /// A key moved the current item from `from` (none where none was current) to `to`, with
    /// Ctrl or Shift held. A Tab passes `shift` false: Shift+Tab goes back, it extends nothing.
    Moved {
        from: Option<(usize, usize)>,
        to: (usize, usize),
        ctrl: bool,
        shift: bool,
        by: By,
    },
    /// Space on the current item `at`, with Ctrl or not.
    Space { at: (usize, usize), ctrl: bool },
    /// Ctrl+A: every line that is not disabled.
    All,
    /// Under GTK's view Ctrl+Shift+A: no line any more, the anchor kept (GN-89.6).
    Clear,
    /// A press or its release on a cell chose the cell `at`, with Ctrl or Shift held; `from`
    /// the line a range starts at where no anchor is kept: the current item's before the press,
    /// else the one at the view's top left corner, none where no item lies there (K1266).
    Chose {
        at: (usize, usize),
        ctrl: bool,
        shift: bool,
        from: Option<usize>,
    },
    /// A left press on a column's title made `(0, column)` current, with Ctrl or Shift held
    /// (K1264); `from` as [`Act::Chose`]'s.
    Title {
        column: usize,
        ctrl: bool,
        shift: bool,
        from: Option<usize>,
    },
    /// A right press without Ctrl or Shift on the selected line of the cell `at`, which keeps
    /// the selection: the line is the anchor a range then runs from, replacing what an earlier
    /// Ctrl+click left (K1267).
    Anchor { at: (usize, usize) },
    /// Under WinUI's model and GTK's view a click or a key with Shift goes to the cell `at`: the
    /// range from the anchor to its line, or `from` where none is kept, the rest cleared, or kept
    /// where `keep`, with Ctrl held too (E43; at a click alone under GTK's, GN-89.3, GN-89.8).
    Range {
        at: (usize, usize),
        from: Option<usize>,
        keep: bool,
    },
    /// Under WinUI's model Ctrl+A: every line that is not disabled, or none where every one is
    /// selected already (E43).
    AllOrNone,
}

/// The selection a [`Table`](super::Table) keeps ([`Selection`]): the lines selected, the
/// anchor a range runs from, and the lines a range adds to (those a Ctrl+click left selected).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Kept {
    pub(crate) set: BTreeSet<usize>,
    anchor: Option<usize>,
    held: BTreeSet<usize>,
}

impl Kept {
    /// The application's `lines` selected under `mode`, the anchor at the lowest of them; one
    /// line at a time, the first given alone; none where it selects nothing.
    pub(crate) fn of(mode: Selection, lines: impl Iterator<Item = usize>) -> Self {
        let set: BTreeSet<usize> = match mode {
            Selection::Nothing => BTreeSet::new(),
            Selection::Row | Selection::Column => lines.take(1).collect(),
            _ => lines.collect(),
        };
        let anchor = set.first().copied();
        Self {
            set,
            anchor,
            held: BTreeSet::new(),
        }
    }

    /// `act` under `mode`, of `lines` lines, `enabled` telling the lines that may be selected:
    /// a plain move, Tab, Shift+Tab or click selects its line alone and sets the anchor there
    /// (Tab as Right, Shift+Tab as Left, K1259); one line at a time a Ctrl+click, Ctrl+Space
    /// or a move with Ctrl inside the current line turns the line over, deselecting it where
    /// selected (others the application selected kept) and else selecting it alone, a move
    /// with Ctrl to another line selects that alone, and Space selects the current line alone
    /// (kde-more.md K274 (1), K277, K1273, K1274); several with Ctrl moves without
    /// selecting, Ctrl+Tab, Ctrl+Shift+Tab, Ctrl+Shift+Home and Ctrl+Shift+End too, the anchor
    /// moved (K1173, K1258, K1268, K1274, K1275), a Ctrl+click or Ctrl+Space turns its
    /// line over, the others kept, the range then running from it, Space adds the current
    /// line, the others and the anchor kept, a selected one changing nothing (K1258,
    /// K1260, K1273);
    /// Shift with a move or a click selects the range from the anchor to its line besides what
    /// a Ctrl+click left (K1172, K1173, K1258, K1268), the anchor where none is kept the
    /// current item's line, else the line at the view's top left corner, nothing selected where
    /// no item lies there (K1266); Shift is not read where one row is selected at a time
    /// (K282), and one column at a time a click with Shift or Ctrl selects its column alone
    /// (K1276's set-up), a Ctrl+click on the selected column turning it over (not
    /// measured; off at the press, where a row's waits for its release, K447); Ctrl+A selects every line that is not disabled, the anchor
    /// kept (K1258, K1269). A title's press as a click on the column, Shift's range and Ctrl's turn
    /// over in a table selecting several columns (K1264). Nothing where it selects nothing,
    /// and nothing for what [`Kept::waits`] lists. Whether the selection changed.
    pub(crate) fn apply(
        &mut self,
        mode: Selection,
        act: Act,
        lines: usize,
        enabled: impl Fn(usize) -> bool,
    ) -> bool {
        if mode == Selection::Nothing || Self::waits(mode, act) {
            return false;
        }
        let before = self.set.clone();
        let several = mode.several();
        match act {
            Act::Moved {
                from,
                to,
                ctrl,
                shift,
                ..
            } => {
                let line = mode.line(to);
                let from = from.map(|from| mode.line(from));
                if ctrl && several {
                    self.anchor = Some(line);
                } else if ctrl && from == Some(line) {
                    self.turn_alone(line);
                } else if ctrl {
                    self.alone(line);
                } else if shift && several {
                    self.range_from(from, line, &enabled);
                } else {
                    self.alone(line);
                }
            }
            Act::Chose {
                at,
                shift: true,
                from,
                ..
            } if several => self.range_from(from, mode.line(at), &enabled),
            Act::Title {
                column,
                shift: true,
                from,
                ..
            } if several => self.range_from(from, column, &enabled),
            Act::Chose {
                at, ctrl, shift, ..
            } if mode == Selection::Column && (shift || !ctrl) => self.alone(mode.line(at)),
            Act::Space { at, ctrl: true } | Act::Chose { at, ctrl: true, .. } => {
                self.turn(several, mode.line(at), &enabled);
            }
            Act::Title {
                column, ctrl: true, ..
            } => self.turn(several, column, &enabled),
            Act::Space { at, .. } if several => {
                let line = mode.line(at);
                if enabled(line) {
                    self.set.insert(line);
                }
            }
            Act::Space { at, .. } | Act::Chose { at, .. } => self.alone(mode.line(at)),
            Act::Title { column, .. } => self.alone(column),
            Act::Anchor { at } => {
                if several {
                    self.anchor = Some(mode.line(at));
                    self.held.clear();
                }
            }
            Act::All => {
                if several {
                    self.set = (0..lines).filter(|&line| enabled(line)).collect();
                }
            }
            Act::Clear => {
                self.set.clear();
                self.held.clear();
            }
            Act::Range { at, from, keep } if several => {
                self.held = if keep {
                    self.set.clone()
                } else {
                    BTreeSet::new()
                };
                self.range_from(from, mode.line(at), &enabled);
            }
            Act::Range { at, .. } => self.alone(mode.line(at)),
            Act::AllOrNone => {
                if several {
                    let all: BTreeSet<usize> = (0..lines).filter(|&line| enabled(line)).collect();
                    self.set = if self.set == all {
                        BTreeSet::new()
                    } else {
                        all
                    };
                }
            }
        }
        self.set.retain(|&line| enabled(line));
        self.set != before
    }

    /// Whether `act` under `mode` is one no measurement states, left as egui's own model leaves
    /// it, the selection and the anchor unchanged: a click with Shift and Ctrl together; in a
    /// column-selecting table Ctrl+Shift+Home and Ctrl+Shift+End (K1275 ran rows and cells);
    /// in one selecting several columns a click on a cell with Shift (Q77 ran the keys and the
    /// titles there; K1276's set-up a Ctrl+click, which turns the column over as a row's);
    /// in one selecting one column at a time (`SingleSelection`, which
    /// Q77 did not run) Shift with a key or a title, Ctrl with a title, and
    /// Ctrl with a key to another row (Ctrl+Up, Ctrl+Down and the page keys; K1274 ran
    /// Ctrl+Left, Ctrl+Right and Ctrl+Tab, K1182 Ctrl+Home and Ctrl+End). One column at a time
    /// a click with Shift or Ctrl is no such case: it selects its column alone (K1276's
    /// set-up, K1276: "Single: the same clicks give column 1 alone"); on the selected column
    /// itself a Ctrl+click turns it over and a Shift+click keeps it selected alone (not measured;
    /// the Ctrl+click off at the press, where a row's waits for its release, K447).
    fn waits(mode: Selection, act: Act) -> bool {
        let column = mode == Selection::Column;
        match act {
            Act::Moved {
                ctrl: true,
                by: By::Tab { .. },
                ..
            } => false,
            Act::Moved {
                ctrl: true,
                shift: true,
                by: By::Corner,
                ..
            } => mode.columns(),
            Act::Moved {
                from,
                to,
                ctrl: true,
                by: By::Key,
                ..
            } => column && from.is_none_or(|(row, _)| row != to.0),
            Act::Moved { ctrl: true, .. } => false,
            Act::Moved { shift, .. } => column && shift,
            Act::Space { .. } => false,
            Act::Chose { ctrl, shift, .. } => ctrl && shift || mode == Selection::Columns && shift,
            Act::Title { ctrl, shift, .. } => ctrl && shift || column && (ctrl || shift),
            Act::All | Act::Clear | Act::Anchor { .. } | Act::Range { .. } | Act::AllOrNone => {
                false
            }
        }
    }

    /// The line alone selected, the anchor there.
    fn alone(&mut self, line: usize) {
        self.set = BTreeSet::from([line]);
        self.anchor = Some(line);
        self.held.clear();
    }

    /// One line at a time: the selected line deselected, any other the application selected
    /// kept, an unselected one selected alone (K1273).
    fn turn_alone(&mut self, line: usize) {
        if !self.set.remove(&line) {
            self.set = BTreeSet::from([line]);
        }
        self.anchor = Some(line);
    }

    /// Ctrl's turn of `line`: where `several` may be selected, the line turned over, the
    /// others kept and the range then running from it, in place of the line (K1275: after
    /// click 3, Ctrl+click 5, Ctrl+Home and Shift+click 2, rows 0 to 3); else
    /// [`Kept::turn_alone`].
    fn turn(&mut self, several: bool, line: usize, enabled: &impl Fn(usize) -> bool) {
        if several {
            if !self.set.remove(&line) && enabled(line) {
                self.set.insert(line);
            }
            self.anchor = Some(line);
            self.held = self.set.clone();
            self.held.remove(&line);
        } else {
            self.turn_alone(line);
        }
    }

    /// The range from the anchor to `line` ([`Kept::range`]), the anchor where none is kept
    /// `from` (K1266); where that is none too, nothing selected.
    fn range_from(&mut self, from: Option<usize>, line: usize, enabled: &impl Fn(usize) -> bool) {
        if self.anchor.is_none() {
            self.anchor = from;
        }
        match self.anchor {
            Some(anchor) => self.range(anchor, line, enabled),
            None => {
                self.set.clear();
                self.held.clear();
            }
        }
    }

    /// The lines from `anchor` to `line` selected, besides those [`Kept::held`] holds.
    fn range(&mut self, anchor: usize, line: usize, enabled: &impl Fn(usize) -> bool) {
        let (low, high) = (anchor.min(line), anchor.max(line));
        self.set = self.held.clone();
        self.set.extend((low..=high).filter(|&line| enabled(line)));
    }

    /// Each line moved by `moved`, a line it gives none for dropped: rows inserted, removed or
    /// reordered.
    pub(crate) fn moved(&mut self, moved: impl Fn(usize) -> Option<usize>) {
        self.set = self.set.iter().filter_map(|&line| moved(line)).collect();
        self.held = self.held.iter().filter_map(|&line| moved(line)).collect();
        self.anchor = self.anchor.and_then(moved);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(lines: &[usize]) -> BTreeSet<usize> {
        lines.iter().copied().collect()
    }

    fn moved(from: (usize, usize), to: (usize, usize), ctrl: bool, shift: bool) -> Act {
        Act::Moved {
            from: Some(from),
            to,
            ctrl,
            shift,
            by: By::Key,
        }
    }

    /// Ctrl+Home or Ctrl+End from `from` to `to`.
    fn corner(from: (usize, usize), to: (usize, usize)) -> Act {
        Act::Moved {
            from: Some(from),
            to,
            ctrl: true,
            shift: false,
            by: By::Corner,
        }
    }

    /// A click on `at` with Ctrl or Shift, no anchor's stand-in.
    fn chose(at: (usize, usize), ctrl: bool, shift: bool) -> Act {
        Act::Chose {
            at,
            ctrl,
            shift,
            from: None,
        }
    }

    /// Tab, or Shift+Tab where `back`, from `from` to `to`.
    fn tab(from: (usize, usize), to: (usize, usize), back: bool) -> Act {
        Act::Moved {
            from: Some(from),
            to,
            ctrl: false,
            shift: false,
            by: By::Tab { back },
        }
    }

    /// K1172, K1173: Shift extends and shrinks from the anchor; a Ctrl+click keeps the earlier
    /// rows and the range runs from it; Ctrl+arrows move without selecting, and Shift then drops
    /// the earlier selection; Ctrl+A selects every enabled row, a plain move then its row alone.
    #[test]
    fn several_rows_extend_from_the_anchor() {
        let mode = Selection::Rows;
        let all = |_| true;
        let mut kept = Kept::default();
        kept.apply(mode, chose((2, 0), false, false), 12, all);
        kept.apply(mode, moved((2, 0), (3, 0), false, true), 12, all);
        kept.apply(mode, moved((3, 0), (4, 0), false, true), 12, all);
        assert_eq!(kept.set, set(&[2, 3, 4]), "Shift+Down twice");
        kept.apply(mode, moved((4, 0), (3, 0), false, true), 12, all);
        assert_eq!(kept.set, set(&[2, 3]), "Shift+Up shrinks");
        kept.apply(mode, moved((3, 0), (3, 2), false, true), 12, all);
        assert_eq!(kept.set, set(&[2, 3]), "Shift+End along the row keeps it");
        kept.apply(mode, chose((7, 1), true, false), 12, all);
        assert_eq!(kept.set, set(&[2, 3, 7]), "Ctrl+click adds");
        kept.apply(mode, moved((7, 1), (8, 1), false, true), 12, all);
        assert_eq!(
            kept.set,
            set(&[2, 3, 7, 8]),
            "the range from the Ctrl+click's row"
        );
        kept.apply(mode, moved((8, 1), (10, 1), true, false), 12, all);
        assert_eq!(kept.set, set(&[2, 3, 7, 8]), "Ctrl+Down moves alone");
        kept.apply(mode, moved((10, 1), (11, 1), false, true), 12, all);
        assert_eq!(
            kept.set,
            set(&[2, 3, 10, 11]),
            "Shift drops the range, keeps what the Ctrl+click left (K1275)"
        );
        let mut kept = Kept::default();
        kept.apply(mode, chose((5, 0), false, false), 12, all);
        kept.apply(mode, moved((5, 0), (6, 0), false, true), 12, all);
        kept.apply(mode, moved((6, 0), (7, 0), true, false), 12, all);
        kept.apply(mode, moved((7, 0), (8, 0), true, false), 12, all);
        kept.apply(mode, moved((8, 0), (9, 0), false, true), 12, all);
        assert_eq!(
            kept.set,
            set(&[8, 9]),
            "K1173: after Ctrl+Down twice, 8-9 alone"
        );
        kept.apply(mode, Act::All, 12, |row| row != 5);
        assert_eq!(kept.set, (0..12).filter(|&r| r != 5).collect(), "Ctrl+A");
        kept.apply(mode, moved((11, 1), (10, 1), false, false), 12, all);
        assert_eq!(kept.set, set(&[10]), "a plain move then its row alone");
        kept.apply(mode, chose((6, 0), false, true), 12, all);
        assert_eq!(
            kept.set,
            set(&[6, 7, 8, 9, 10]),
            "Shift+click from the anchor"
        );
        kept.apply(
            mode,
            Act::Space {
                at: (6, 0),
                ctrl: true,
            },
            12,
            all,
        );
        assert_eq!(
            kept.set,
            set(&[7, 8, 9, 10]),
            "Ctrl+Space turns the row over"
        );
    }

    /// K274 (1), K277: one row at a time, a Ctrl move inside the selected row deselects it, to
    /// another selects that alone; Shift is not read (K282); Ctrl+A selects nothing; Space
    /// selects the current row (K274 (1)).
    #[test]
    fn one_row_turns_over_at_ctrl() {
        let mode = Selection::Row;
        let all = |_| true;
        let mut kept = Kept::default();
        kept.apply(mode, chose((5, 0), false, false), 12, all);
        kept.apply(mode, moved((5, 0), (5, 1), true, false), 12, all);
        assert_eq!(kept.set, set(&[]), "Ctrl+Right inside the row deselects it");
        kept.apply(mode, moved((5, 1), (6, 1), true, false), 12, all);
        assert_eq!(kept.set, set(&[6]), "Ctrl+Down selects the next alone");
        kept.apply(mode, moved((6, 1), (7, 1), false, true), 12, all);
        assert_eq!(kept.set, set(&[7]), "Shift+Down as Down");
        kept.apply(mode, Act::All, 12, all);
        assert_eq!(kept.set, set(&[7]), "Ctrl+A");
        let mut kept = Kept::default();
        kept.apply(
            mode,
            Act::Space {
                at: (0, 0),
                ctrl: false,
            },
            12,
            all,
        );
        assert_eq!(kept.set, set(&[0]), "K274 (1): Tab in, then Space");
    }

    /// K1182: a column-selecting table is a row-selecting one with rows and columns
    /// traded: Down keeps the column, Right selects the next alone; one at a time Ctrl+Home inside
    /// the column deselects it, several keep it.
    #[test]
    fn columns_trade_rows_and_columns() {
        let all = |_| true;
        let mut kept = Kept::default();
        let mode = Selection::Column;
        kept.apply(mode, chose((5, 1), false, false), 3, all);
        kept.apply(mode, moved((5, 1), (6, 1), false, false), 3, all);
        assert_eq!(kept.set, set(&[1]), "Down keeps column 1");
        kept.apply(mode, moved((6, 1), (6, 2), false, false), 3, all);
        assert_eq!(kept.set, set(&[2]), "Right: column 2 alone");
        kept.apply(mode, corner((6, 2), (11, 2)), 3, all);
        assert_eq!(
            kept.set,
            set(&[]),
            "single: Ctrl+End inside the column deselects it"
        );
        let mode = Selection::Columns;
        let mut kept = Kept::default();
        kept.apply(mode, chose((5, 1), false, false), 3, all);
        kept.apply(mode, corner((5, 1), (0, 0)), 3, all);
        assert_eq!(kept.set, set(&[1]), "extended: Ctrl+Home keeps column 1");
    }

    /// K1258: a table selecting several columns, from a click on (5, 1): Shift+Right columns
    /// 1-2, Shift+Left 0-1, Shift+Down keeps column 1; the Ctrl arrows move alone; Ctrl+Space
    /// turns the column over; Space changes nothing on a selected column and adds the current
    /// one after Ctrl+Right; Ctrl+A every column, then Ctrl+Space the current one off, then
    /// Down the current one alone. From the Tab in, nothing selected at (0, 0): Space selects
    /// column 0, Shift+Down too, Shift+Right columns 0-1.
    #[test]
    fn several_columns_take_kqs_keys() {
        let all = |_| true;
        let mode = Selection::Columns;
        let clicked = || {
            let mut kept = Kept::default();
            kept.apply(mode, chose((5, 1), false, false), 3, all);
            kept
        };
        let space = |at, ctrl| Act::Space { at, ctrl };
        for (act, want, case) in [
            (
                moved((5, 1), (5, 2), false, true),
                &[1, 2][..],
                "Shift+Right",
            ),
            (moved((5, 1), (5, 0), false, true), &[0, 1], "Shift+Left"),
            (moved((5, 1), (6, 1), false, true), &[1], "Shift+Down"),
            (moved((5, 1), (5, 2), true, false), &[1], "Ctrl+Right"),
            (moved((5, 1), (4, 1), true, false), &[1], "Ctrl+Up"),
            (space((5, 1), true), &[], "Ctrl+Space"),
            (space((5, 1), false), &[1], "Space"),
        ] {
            let mut kept = clicked();
            kept.apply(mode, act, 3, all);
            assert_eq!(kept.set, set(want), "{case}");
        }
        let mut kept = clicked();
        kept.apply(mode, moved((5, 1), (5, 2), true, false), 3, all);
        kept.apply(mode, space((5, 2), false), 3, all);
        assert_eq!(kept.set, set(&[1, 2]), "Ctrl+Right, Space");
        let mut kept = clicked();
        kept.apply(mode, Act::All, 3, all);
        assert_eq!(kept.set, set(&[0, 1, 2]), "Ctrl+A");
        kept.apply(mode, space((5, 1), false), 3, all);
        assert_eq!(kept.set, set(&[0, 1, 2]), "Ctrl+A, Space");
        kept.apply(mode, space((5, 1), true), 3, all);
        assert_eq!(kept.set, set(&[0, 2]), "Ctrl+A, Ctrl+Space");
        kept.apply(mode, moved((5, 1), (6, 1), false, false), 3, all);
        assert_eq!(kept.set, set(&[1]), "then Down");
        for (act, want, case) in [
            (space((0, 0), false), &[0][..], "Space"),
            (moved((0, 0), (1, 0), false, true), &[0], "Shift+Down"),
            (moved((0, 0), (0, 1), false, true), &[0, 1], "Shift+Right"),
            (moved((0, 0), (0, 1), true, false), &[], "Ctrl+Right"),
        ] {
            let mut kept = Kept::default();
            kept.apply(mode, act, 3, all);
            assert_eq!(kept.set, set(want), "from the Tab in: {case}");
        }
    }

    /// K1259: Tab acts as Right and Shift+Tab as Left, its target's line selected alone, the
    /// wrap to the next row's first cell too.
    #[test]
    fn tab_selects_as_right_and_shift_tab_as_left() {
        let all = |_| true;
        let mut kept = Kept::default();
        let rows = Selection::Rows;
        kept.apply(rows, chose((5, 1), false, false), 12, all);
        kept.apply(rows, chose((8, 0), true, false), 12, all);
        kept.apply(rows, tab((8, 0), (8, 1), false), 12, all);
        assert_eq!(kept.set, set(&[8]), "rows 5 and 8, Tab: row 8 alone");
        kept.apply(rows, tab((8, 2), (9, 0), false), 12, all);
        assert_eq!(kept.set, set(&[9]), "the wrap: row 9 alone");
        kept.apply(rows, tab((9, 0), (8, 2), true), 12, all);
        assert_eq!(kept.set, set(&[8]), "Shift+Tab back: row 8 alone");
        let columns = Selection::Columns;
        let mut kept = Kept::default();
        kept.apply(columns, chose((5, 1), false, false), 3, all);
        kept.apply(columns, tab((5, 1), (5, 2), false), 3, all);
        assert_eq!(kept.set, set(&[2]), "columns: Tab, column 2 alone");
        kept.apply(columns, tab((5, 2), (6, 0), false), 3, all);
        assert_eq!(kept.set, set(&[0]), "columns: the wrap, column 0 alone");
    }

    /// K1260: Space adds the current row where several are selected, a second keeping it;
    /// Ctrl+Space turns it over.
    #[test]
    fn space_adds_and_ctrl_space_turns_over() {
        let all = |_| true;
        let mode = Selection::Rows;
        let mut kept = Kept::default();
        kept.apply(mode, chose((3, 0), false, false), 12, all);
        let space = |ctrl| Act::Space { at: (6, 0), ctrl };
        kept.apply(mode, space(false), 12, all);
        assert_eq!(kept.set, set(&[3, 6]), "Space adds");
        kept.apply(mode, space(false), 12, all);
        assert_eq!(kept.set, set(&[3, 6]), "a second keeps");
        kept.apply(mode, space(true), 12, all);
        assert_eq!(kept.set, set(&[3]), "Ctrl+Space turns it off");
        kept.apply(mode, space(true), 12, all);
        assert_eq!(kept.set, set(&[3, 6]), "and on again");
    }

    /// K1266: with no anchor a range starts at the current item, else at the line at the
    /// view's top left corner, and selects nothing where no item lies there; K1267: a right
    /// press on a selected row is the anchor, the range then replacing the selection.
    #[test]
    fn a_range_with_no_anchor_and_after_a_right_press() {
        let all = |_| true;
        let mode = Selection::Rows;
        let shift_click = |at, from| Act::Chose {
            at,
            ctrl: false,
            shift: true,
            from,
        };
        let mut kept = Kept::default();
        kept.apply(mode, moved((3, 0), (4, 0), false, true), 12, all);
        assert_eq!(kept.set, set(&[3, 4]), "Shift+Down from current 3");
        let mut kept = Kept::default();
        kept.apply(mode, shift_click((6, 1), Some(0)), 12, all);
        assert_eq!(kept.set, (0..=6).collect(), "from the corner's row 0");
        let mut kept = Kept::default();
        kept.apply(mode, shift_click((6, 1), None), 12, all);
        assert_eq!(kept.set, set(&[]), "no item at the corner");
        let mut kept = Kept::default();
        kept.apply(mode, chose((3, 0), false, false), 12, all);
        kept.apply(mode, chose((5, 0), true, false), 12, all);
        kept.apply(mode, Act::Anchor { at: (3, 1) }, 12, all);
        assert_eq!(kept.set, set(&[3, 5]), "the right press keeps them");
        kept.apply(mode, shift_click((1, 1), None), 12, all);
        assert_eq!(kept.set, set(&[1, 2, 3]), "Shift+click 1: rows 1-3");
    }

    /// K1264: a title's press in a table selecting several columns: plain the column alone,
    /// Shift the range from the anchor column, Ctrl the column turned over.
    #[test]
    fn a_titles_press_takes_its_modifiers() {
        let all = |_| true;
        let mode = Selection::Columns;
        let title = |column, ctrl, shift| Act::Title {
            column,
            ctrl,
            shift,
            from: None,
        };
        for (act, want, case) in [
            (title(2, false, false), &[2][..], "plain"),
            (title(2, false, true), &[1, 2], "Shift"),
            (title(2, true, false), &[1, 2], "Ctrl"),
            (title(1, true, false), &[], "Ctrl on the selected"),
            (title(1, false, true), &[1], "Shift on the selected"),
            (title(0, false, true), &[0, 1], "Shift on 0"),
        ] {
            let mut kept = Kept::default();
            kept.apply(mode, chose((5, 1), false, false), 3, all);
            kept.apply(mode, act, 3, all);
            assert_eq!(kept.set, set(want), "{case}");
        }
    }

    /// Ctrl+Shift+Home from (5, 1).
    fn ctrl_shift_home() -> Act {
        Act::Moved {
            from: Some((5, 1)),
            to: (0, 0),
            ctrl: true,
            shift: true,
            by: By::Corner,
        }
    }

    /// Ctrl+Tab, or Ctrl+Shift+Tab where `back`, from `from` to `to`.
    fn ctrl_tab(from: (usize, usize), to: (usize, usize), back: bool) -> Act {
        Act::Moved {
            from: Some(from),
            to,
            ctrl: true,
            shift: false,
            by: By::Tab { back },
        }
    }

    /// The cases no measurement states, the selection and the anchor unchanged: a click with
    /// Shift and Ctrl together; in a column-selecting table Ctrl+Shift+Home (K1275 ran rows
    /// and cells); a click with Shift or Ctrl on a cell of a table selecting several columns;
    /// one column at a time, Shift with a key, Ctrl with a key to another row.
    #[test]
    fn what_no_measurement_states_changes_nothing() {
        let all = |_| true;
        for (mode, acts) in [
            (Selection::Rows, vec![chose((6, 2), true, true)]),
            (
                Selection::Columns,
                vec![
                    ctrl_shift_home(),
                    chose((6, 2), true, true),
                    chose((5, 2), false, true),
                ],
            ),
            (
                Selection::Column,
                vec![
                    ctrl_shift_home(),
                    moved((5, 1), (5, 2), false, true),
                    moved((5, 1), (6, 1), true, false),
                    moved((5, 1), (9, 1), true, false),
                ],
            ),
        ] {
            let mut kept = Kept::default();
            kept.apply(mode, chose((5, 1), false, false), 12, all);
            let before = kept.clone();
            for act in acts {
                assert!(!kept.apply(mode, act, 12, all), "{mode:?} {act:?}");
                assert_eq!(kept, before, "{mode:?} {act:?}: the anchor kept too");
            }
        }
    }

    /// K1276's set-up: one column at a time, after a click on (5, 0), a Ctrl+click or
    /// a Shift+click on (5, 1) selects column 1 alone; on the selected column itself a
    /// Ctrl+click turns it over, off and on again, and a Shift+click keeps it selected alone
    /// (both not measured; the Ctrl+click off at the press, where a row's waits for its release,
    /// K447).
    #[test]
    fn one_column_a_modified_click_selects_its_column_alone() {
        let all = |_| true;
        let mode = Selection::Column;
        for (ctrl, shift) in [(true, false), (false, true)] {
            let mut kept = Kept::default();
            kept.apply(mode, chose((5, 0), false, false), 3, all);
            assert!(kept.apply(mode, chose((5, 1), ctrl, shift), 3, all));
            assert_eq!(kept.set, set(&[1]), "ctrl {ctrl}, shift {shift}");
            kept.apply(mode, chose((7, 1), ctrl, shift), 3, all);
            let want = if ctrl { set(&[]) } else { set(&[1]) };
            assert_eq!(kept.set, want, "ctrl {ctrl}, shift {shift}: on column 1");
            kept.apply(mode, chose((7, 1), ctrl, shift), 3, all);
            assert_eq!(kept.set, set(&[1]), "ctrl {ctrl}, shift {shift}: again");
        }
    }

    /// K1273: Space and Ctrl+Space on a selected current row while others are selected:
    /// several, Space changes nothing and Ctrl+Space turns the current row alone over; one at a
    /// time, Space keeps the clicked row, Ctrl+Space turns it off and on; the column table
    /// alike, Space selecting the current column alone.
    #[test]
    fn space_on_a_selected_row_among_others() {
        let all = |_| true;
        let space = |at, ctrl| Act::Space { at, ctrl };
        let mode = Selection::Rows;
        let mut kept = Kept::default();
        kept.apply(mode, chose((3, 1), false, false), 12, all);
        kept.apply(mode, chose((7, 1), true, false), 12, all);
        kept.apply(mode, chose((5, 1), true, false), 12, all);
        assert_eq!(kept.set, set(&[3, 5, 7]));
        for _ in 0..2 {
            assert!(!kept.apply(mode, space((5, 1), false), 12, all), "Space");
        }
        assert_eq!(kept.set, set(&[3, 5, 7]), "Space, Space");
        kept.apply(mode, space((5, 1), true), 12, all);
        assert_eq!(kept.set, set(&[3, 7]), "Ctrl+Space");
        kept.apply(mode, space((5, 1), false), 12, all);
        assert_eq!(kept.set, set(&[3, 5, 7]), "then Space adds it back");
        let mut kept = Kept::default();
        kept.apply(mode, chose((3, 1), false, false), 12, all);
        kept.apply(mode, chose((5, 1), false, true), 12, all);
        kept.apply(mode, space((5, 1), true), 12, all);
        assert_eq!(kept.set, set(&[3, 4]), "rows 3-5, Ctrl+Space");
        for mode in [Selection::Row, Selection::Column] {
            let mut kept = Kept::default();
            kept.apply(mode, chose((5, 2), false, false), 12, all);
            let line = mode.line((5, 2));
            kept.apply(mode, space((5, 2), false), 12, all);
            assert_eq!(kept.set, set(&[line]), "{mode:?}: Space keeps it");
            kept.apply(mode, space((5, 2), true), 12, all);
            assert_eq!(kept.set, set(&[]), "{mode:?}: Ctrl+Space off");
            kept.apply(mode, space((5, 2), true), 12, all);
            assert_eq!(kept.set, set(&[line]), "{mode:?}: and on");
        }
        let mode = Selection::Column;
        let mut kept = Kept::default();
        kept.apply(mode, chose((5, 0), false, false), 3, all);
        kept.apply(mode, ctrl_tab((5, 0), (5, 1), false), 3, all);
        kept.apply(mode, space((5, 1), false), 3, all);
        assert_eq!(kept.set, set(&[1]), "Column: Space selects column 1 alone");
        let mode = Selection::Columns;
        let mut kept = Kept::default();
        kept.apply(mode, chose((5, 0), false, false), 3, all);
        kept.apply(mode, chose((5, 2), true, false), 3, all);
        kept.apply(mode, space((5, 2), false), 3, all);
        assert_eq!(kept.set, set(&[0, 2]), "Columns: Space nothing");
        kept.apply(mode, space((5, 2), true), 3, all);
        assert_eq!(kept.set, set(&[0]), "Columns: Ctrl+Space");
    }

    /// K1274: Ctrl+Tab and Ctrl+Shift+Tab as a Control move: several keep the selection; one
    /// row at a time a move inside the current row turns it over, to another row selects that
    /// alone; one column at a time the target column alone.
    #[test]
    fn ctrl_tab_is_a_control_move() {
        let all = |_| true;
        for mode in [Selection::Rows, Selection::Columns] {
            let mut kept = Kept::default();
            kept.apply(mode, chose((5, 1), false, false), 12, all);
            let line = mode.line((5, 1));
            kept.apply(mode, ctrl_tab((5, 1), (5, 2), false), 12, all);
            kept.apply(mode, ctrl_tab((5, 2), (6, 0), false), 12, all);
            kept.apply(mode, ctrl_tab((6, 0), (5, 2), true), 12, all);
            assert_eq!(kept.set, set(&[line]), "{mode:?}: kept");
        }
        let mode = Selection::Row;
        let mut kept = Kept::default();
        kept.apply(mode, chose((5, 1), false, false), 12, all);
        kept.apply(mode, ctrl_tab((5, 1), (5, 2), false), 12, all);
        assert_eq!(kept.set, set(&[]), "Row: inside the row deselects it");
        kept.apply(mode, ctrl_tab((5, 2), (5, 1), true), 12, all);
        assert_eq!(kept.set, set(&[5]), "Row: and selects it again");
        kept.apply(mode, ctrl_tab((5, 1), (5, 2), false), 12, all);
        kept.apply(mode, ctrl_tab((5, 2), (6, 0), false), 12, all);
        assert_eq!(kept.set, set(&[6]), "Row: to row 6 alone");
        let mode = Selection::Column;
        let mut kept = Kept::default();
        kept.apply(mode, ctrl_tab((0, 0), (0, 1), false), 3, all);
        assert_eq!(kept.set, set(&[1]), "Column: a Tab in, Ctrl+Tab: column 1");
        kept.apply(mode, moved((0, 1), (0, 2), true, false), 3, all);
        assert_eq!(kept.set, set(&[2]), "Column: Ctrl+Right as Ctrl+Tab");
    }

    /// K1275: Ctrl+Shift+Home and Ctrl+Shift+End act as Ctrl+Home and Ctrl+End: several keep
    /// the selection and move the anchor, a Shift+click's range then running from it besides
    /// the rows an earlier Ctrl+click left, the Ctrl+clicked row dropped; one at a time the
    /// target row alone.
    #[test]
    fn ctrl_shift_home_moves_the_anchor() {
        let all = |_| true;
        let mode = Selection::Rows;
        let shift_click = |row| chose((row, 1), false, true);
        let ctrl_shift_end = Act::Moved {
            from: Some((5, 1)),
            to: (11, 2),
            ctrl: true,
            shift: true,
            by: By::Corner,
        };
        for (end, row, want) in [
            (ctrl_shift_home(), 8, &(0..=8).collect::<Vec<_>>()[..]),
            (ctrl_shift_end, 8, &[8, 9, 10, 11][..]),
            (ctrl_shift_home(), 2, &[0, 1, 2][..]),
            (ctrl_shift_end, 2, &(2..=11).collect::<Vec<_>>()[..]),
        ] {
            let mut kept = Kept::default();
            kept.apply(mode, chose((5, 1), false, false), 12, all);
            kept.apply(mode, end, 12, all);
            assert_eq!(kept.set, set(&[5]), "no range");
            kept.apply(mode, shift_click(row), 12, all);
            assert_eq!(kept.set, set(want), "{end:?}, Shift+click {row}");
        }
        for (end, row, want) in [
            (ctrl_shift_home(), 2, &[0, 1, 2, 3][..]),
            (ctrl_shift_end, 8, &[3, 8, 9, 10, 11][..]),
        ] {
            let mut kept = Kept::default();
            kept.apply(mode, chose((3, 1), false, false), 12, all);
            kept.apply(mode, chose((5, 1), true, false), 12, all);
            kept.apply(mode, end, 12, all);
            assert_eq!(kept.set, set(&[3, 5]), "no range");
            kept.apply(mode, shift_click(row), 12, all);
            assert_eq!(kept.set, set(want), "rows 3, 5, {end:?}, Shift+click {row}");
        }
        let mut kept = Kept::default();
        kept.apply(Selection::Row, chose((5, 1), false, false), 12, all);
        kept.apply(Selection::Row, ctrl_shift_home(), 12, all);
        assert_eq!(kept.set, set(&[0]), "Row: row 0 alone");
    }

    /// K1184: a table that selects nothing selects nothing.
    #[test]
    fn nothing_selects_nothing() {
        let all = |_| true;
        let mut kept = Kept::default();
        let mode = Selection::Nothing;
        assert!(!kept.apply(mode, chose((1, 1), false, false), 3, all));
        assert!(!kept.apply(
            mode,
            Act::Space {
                at: (1, 1),
                ctrl: true
            },
            3,
            all
        ));
        assert!(!kept.apply(mode, Act::All, 3, all));
        assert_eq!(kept.set, set(&[]));
    }
}
