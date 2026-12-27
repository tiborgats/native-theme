//! [`Selection`]: what a [`Table`](super::Table) selects where it keeps its selection itself,
//! and the rules its keys and presses change that selection by (kde-more.md K274, K277, K1172,
//! K1173, K1182 to K1184).

use std::collections::BTreeSet;

/// What a [`Table`](super::Table) selects where it keeps its selection itself
/// ([`Table::selection`](super::Table::selection)), as a `QTableWidget`'s selection behaviour
/// and mode: rows or columns, one at a time (`SingleSelection`) or several
/// (`ExtendedSelection`), or nothing (`NoSelection`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Selection {
    /// One row at a time (`SelectRows`, `SingleSelection`).
    Row,
    /// Several rows (`SelectRows`, `ExtendedSelection`; kde-more.md K1172, K1173).
    Rows,
    /// One column at a time (`SelectColumns`, `SingleSelection`; K1182, K1183).
    Column,
    /// Several columns (`SelectColumns`, `ExtendedSelection`; K1182, K1183).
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
    fn several(self) -> bool {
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
    /// A press or its release chose the cell `at`, with Ctrl or Shift held.
    Chose {
        at: (usize, usize),
        ctrl: bool,
        shift: bool,
    },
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
    /// The application's `lines` selected under `mode`, the anchor at the first; one line at a
    /// time, the first alone; none where it selects nothing.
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
    /// a plain move, Space or click selects its line alone and sets the anchor there; one table
    /// at a time with Ctrl turns its line over, deselecting the selected one and selecting
    /// another alone, a move with Ctrl inside the current line deselecting it (kde-more.md K274
    /// (1), K277); several with Ctrl moves without selecting, the anchor moved, and a Ctrl+click
    /// or Ctrl+Space turns its line over, the others kept, the range then running from it;
    /// Shift with a move or a click selects the range from the anchor to its line besides what
    /// a Ctrl+click left, a move along the current line keeping the selection (K1172, K1173);
    /// Shift is not read where one line is selected at a time (K282); Ctrl+A selects every line
    /// that is not disabled, the anchor kept. Nothing where it selects nothing. Whether the
    /// selection changed.
    pub(crate) fn apply(
        &mut self,
        mode: Selection,
        act: Act,
        lines: usize,
        enabled: impl Fn(usize) -> bool,
    ) -> bool {
        if mode == Selection::Nothing || self.waits(mode, act) {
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
                    self.held.clear();
                } else if ctrl {
                    self.turn_alone(line);
                } else if shift && several {
                    if from != Some(line) {
                        let anchor = *self.anchor.get_or_insert(from.unwrap_or(line));
                        self.range(anchor, line, &enabled);
                    }
                } else {
                    self.alone(line);
                }
            }
            Act::Chose {
                at, shift: true, ..
            } if several => {
                let line = mode.line(at);
                let anchor = *self.anchor.get_or_insert(line);
                self.range(anchor, line, &enabled);
            }
            Act::Space { at, ctrl } | Act::Chose { at, ctrl, .. } if ctrl => {
                let line = mode.line(at);
                if several {
                    if !self.set.remove(&line) && enabled(line) {
                        self.set.insert(line);
                    }
                    self.anchor = Some(line);
                    self.held = self.set.clone();
                } else {
                    self.turn_alone(line);
                }
            }
            Act::Space { at, .. } | Act::Chose { at, .. } => self.alone(mode.line(at)),
            Act::All => {
                if several {
                    self.set = (0..lines).filter(|&line| enabled(line)).collect();
                }
            }
        }
        self.set.retain(|&line| enabled(line));
        self.set != before
    }

    /// Whether `act` under `mode` is one no measurement states yet (probe Q77 runs them), left
    /// as egui's own model leaves it, the selection unchanged: in a column-selecting table Shift
    /// with a key or a click, Ctrl with a click, Space and Ctrl+A, and Ctrl with a move other
    /// than Ctrl+Home and Ctrl+End (K1182 ran those alone); Shift+Tab; Tab where a row is
    /// selected (K274 ran it with none); Space on a current line that is not selected; Shift
    /// and Ctrl together with a click.
    fn waits(&self, mode: Selection, act: Act) -> bool {
        let columns = mode.columns();
        match act {
            Act::Moved { ctrl: true, by, .. } => columns && by != By::Corner,
            Act::Moved {
                by: By::Tab { back },
                ..
            } => back || !columns && !self.set.is_empty(),
            Act::Moved { shift, .. } => columns && shift,
            Act::Space { at, ctrl } => columns || !ctrl && !self.set.contains(&mode.line(at)),
            Act::All => columns,
            Act::Chose { ctrl, shift, .. } => ctrl && shift || columns && (ctrl || shift),
        }
    }

    /// The line alone selected, the anchor there.
    fn alone(&mut self, line: usize) {
        self.set = BTreeSet::from([line]);
        self.anchor = Some(line);
        self.held.clear();
    }

    /// One line at a time: the selected line deselected, another selected alone.
    fn turn_alone(&mut self, line: usize) {
        if self.set.contains(&line) {
            self.set.clear();
        } else {
            self.set = BTreeSet::from([line]);
        }
        self.anchor = Some(line);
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

    /// K1172, K1173: Shift extends and shrinks from the anchor; a Ctrl+click keeps the earlier
    /// rows and the range runs from it; Ctrl+arrows move without selecting, and Shift then drops
    /// the earlier selection; Ctrl+A selects every enabled row, a plain move then its row alone.
    #[test]
    fn several_rows_extend_from_the_anchor() {
        let mode = Selection::Rows;
        let all = |_| true;
        let mut kept = Kept::default();
        kept.apply(
            mode,
            Act::Chose {
                at: (2, 0),
                ctrl: false,
                shift: false,
            },
            12,
            all,
        );
        kept.apply(mode, moved((2, 0), (3, 0), false, true), 12, all);
        kept.apply(mode, moved((3, 0), (4, 0), false, true), 12, all);
        assert_eq!(kept.set, set(&[2, 3, 4]), "Shift+Down twice");
        kept.apply(mode, moved((4, 0), (3, 0), false, true), 12, all);
        assert_eq!(kept.set, set(&[2, 3]), "Shift+Up shrinks");
        kept.apply(mode, moved((3, 0), (3, 2), false, true), 12, all);
        assert_eq!(kept.set, set(&[2, 3]), "Shift+End along the row keeps it");
        kept.apply(
            mode,
            Act::Chose {
                at: (7, 1),
                ctrl: true,
                shift: false,
            },
            12,
            all,
        );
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
        assert_eq!(kept.set, set(&[10, 11]), "Shift drops the earlier rows");
        kept.apply(mode, Act::All, 12, |row| row != 5);
        assert_eq!(kept.set, (0..12).filter(|&r| r != 5).collect(), "Ctrl+A");
        kept.apply(mode, moved((11, 1), (10, 1), false, false), 12, all);
        assert_eq!(kept.set, set(&[10]), "a plain move then its row alone");
        kept.apply(
            mode,
            Act::Chose {
                at: (6, 0),
                ctrl: false,
                shift: true,
            },
            12,
            all,
        );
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
    /// another selects that alone; Shift is not read (K282); Ctrl+A selects nothing.
    #[test]
    fn one_row_turns_over_at_ctrl() {
        let mode = Selection::Row;
        let all = |_| true;
        let mut kept = Kept::default();
        kept.apply(
            mode,
            Act::Chose {
                at: (5, 0),
                ctrl: false,
                shift: false,
            },
            12,
            all,
        );
        kept.apply(mode, moved((5, 0), (5, 1), true, false), 12, all);
        assert_eq!(kept.set, set(&[]), "Ctrl+Right inside the row deselects it");
        kept.apply(mode, moved((5, 1), (6, 1), true, false), 12, all);
        assert_eq!(kept.set, set(&[6]), "Ctrl+Down selects the next alone");
        kept.apply(mode, moved((6, 1), (7, 1), false, true), 12, all);
        assert_eq!(kept.set, set(&[7]), "Shift+Down as Down");
        kept.apply(mode, Act::All, 12, all);
        assert_eq!(kept.set, set(&[7]), "Ctrl+A");
    }

    /// KQ-65.1 (K1182): a column-selecting table is a row-selecting one with rows and columns
    /// traded: Down keeps the column, Right selects the next alone; one at a time Ctrl+Home inside
    /// the column deselects it, several keep it.
    #[test]
    fn columns_trade_rows_and_columns() {
        let all = |_| true;
        let mut kept = Kept::default();
        let mode = Selection::Column;
        kept.apply(
            mode,
            Act::Chose {
                at: (5, 1),
                ctrl: false,
                shift: false,
            },
            3,
            all,
        );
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
        kept.apply(
            mode,
            Act::Chose {
                at: (5, 1),
                ctrl: false,
                shift: false,
            },
            3,
            all,
        );
        kept.apply(mode, corner((5, 1), (0, 0)), 3, all);
        assert_eq!(kept.set, set(&[1]), "extended: Ctrl+Home keeps column 1");
    }

    /// The cases probe Q77 measures, left as egui's own model leaves them: the selection
    /// unchanged.
    #[test]
    fn what_no_measurement_states_changes_nothing() {
        let all = |_| true;
        let chose = |at, ctrl, shift| Act::Chose { at, ctrl, shift };
        let tab = |from, to, back| Act::Moved {
            from: Some(from),
            to,
            ctrl: false,
            shift: false,
            by: By::Tab { back },
        };
        let mut kept = Kept::default();
        let columns = Selection::Columns;
        kept.apply(columns, chose((5, 1), false, false), 3, all);
        let cases = [
            moved((5, 1), (5, 2), false, true),
            moved((5, 1), (6, 2), true, false),
            chose((5, 2), true, false),
            chose((5, 2), false, true),
            Act::Space {
                at: (5, 2),
                ctrl: true,
            },
            Act::All,
            tab((5, 1), (5, 0), true),
        ];
        for act in cases {
            assert!(!kept.apply(columns, act, 3, all), "{act:?}");
        }
        assert!(kept.apply(columns, tab((5, 1), (5, 2), false), 3, all));
        assert_eq!(kept.set, set(&[2]), "K1182: Tab, column 2 alone");
        let rows = Selection::Rows;
        let mut kept = Kept::default();
        assert!(kept.apply(rows, tab((0, 0), (0, 1), false), 12, all));
        assert_eq!(kept.set, set(&[0]), "K274: Tab with nothing selected");
        let cases = [
            tab((0, 1), (0, 2), false),
            tab((0, 2), (0, 1), true),
            Act::Space {
                at: (3, 0),
                ctrl: false,
            },
            chose((6, 0), true, true),
        ];
        for act in cases {
            assert!(!kept.apply(rows, act, 12, all), "{act:?}");
        }
        assert_eq!(kept.set, set(&[0]));
    }

    /// K1184: a table that selects nothing selects nothing.
    #[test]
    fn nothing_selects_nothing() {
        let all = |_| true;
        let mut kept = Kept::default();
        let mode = Selection::Nothing;
        assert!(!kept.apply(
            mode,
            Act::Chose {
                at: (1, 1),
                ctrl: false,
                shift: false
            },
            3,
            all
        ));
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
