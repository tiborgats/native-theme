//! The changes of look of the parts a view draws its rows, or a table its
//! cells, of: the row's own part, its highlight and the current one's frame,
//! each by its own fades or transition.

use iced_core::time::Instant;
use native_theme::WidgetState;

use super::{RowPaint, focus_flags, focus_index, index_of, unfocused_flag};
use crate::fade::{PartFades, ShownPart};
use crate::widgets::row::{Fitted, RowLook, RowMoves, pointed};

/// How each part of a view's rows changes its look; `None` at once.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct LayerMoves {
    /// `list.row`.
    pub(crate) under: Option<RowMoves>,
    /// `list.highlight` or `sidebar.item`.
    pub(crate) highlight: Option<RowMoves>,
    /// `list.item_focus` or `sidebar.item_focus`.
    pub(crate) focus: Option<RowMoves>,
}

impl LayerMoves {
    /// Whether a part changes its look by more than a step.
    pub(crate) fn any(&self) -> bool {
        self.under.is_some() || self.highlight.is_some() || self.focus.is_some()
    }
}

/// One row in a frame: its index, the state of its own part and its
/// highlight, that of its frame (`FOCUSED` in the current row's alone) and
/// the changes of the three.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShownRow<'l> {
    pub(crate) index: usize,
    pub(crate) state: WidgetState,
    pub(crate) focus: WidgetState,
    pub(crate) moves: &'l LayerMoves,
}

/// The pointer's flags of a row by the pointer's state, an index into
/// [`super::POINTER`]: a row pressed has the pointer on it.
const POINTED: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::PRESSED.union(WidgetState::HOVER),
];

/// The state of a row selected or not, in the pointer's state `pointer`,
/// with the flags `always` of its view or of a row that is disabled, as a
/// theme with Qt's item views or not (`qt`) is asked with it ([`pointed`]);
/// the view's focus is not in it ([`unfocused_flag`], [`focus_flags`]).
pub(crate) fn row_state(
    selected: bool,
    pointer: usize,
    always: WidgetState,
    qt: bool,
) -> WidgetState {
    let pointer = POINTED.get(pointer).copied().unwrap_or(WidgetState::NONE);
    let chosen = if selected {
        WidgetState::SELECTED
    } else {
        WidgetState::NONE
    };
    pointed(chosen | pointer | always, qt)
}

/// Every [`row_state`] of a view's rows.
fn row_states(always: WidgetState, qt: bool) -> impl Iterator<Item = WidgetState> {
    [false, true].into_iter().flat_map(move |selected| {
        (0..POINTED.len()).map(move |pointer| row_state(selected, pointer, always, qt))
    })
}

/// The states a row's own part and its highlight go between.
pub(crate) fn view_states(always: WidgetState, qt: bool) -> Vec<WidgetState> {
    row_states(always, qt)
        .flat_map(|row| [true, false].map(|focused| row | unfocused_flag(focused)))
        .collect()
}

/// The states a row's frame goes between: that of every row that is not
/// current, and those of one the pointer or a key gave the focus.
pub(crate) fn frame_states(always: WidgetState, qt: bool) -> Vec<WidgetState> {
    let current = row_states(always, qt)
        .flat_map(|row| [false, true].map(|key| frame_state(row, always, Some(key))));
    std::iter::once(frame_state(always, always, None))
        .chain(current)
        .collect()
}

/// The state of the frame of a row in the state `row`, `current` where it is
/// the current one of a view that holds the focus, and then whether a key
/// gave it.
pub(crate) fn frame_state(
    row: WidgetState,
    always: WidgetState,
    current: Option<bool>,
) -> WidgetState {
    match current {
        Some(key) => row | focus_flags(key),
        None => always,
    }
}

/// The place of a row's `state` among those a row is read in
/// ([`index_of`]).
pub(crate) fn place_of(state: WidgetState) -> Option<usize> {
    index_of(
        state.contains(WidgetState::SELECTED),
        pointer_of(state),
        usize::from(state.contains(WidgetState::UNFOCUSED_VIEW)),
    )
}

/// The place of a row's `state` among those a current row's frame is read in
/// ([`focus_index`]); none of a row that is not current.
pub(crate) fn focus_place_of(state: WidgetState) -> Option<usize> {
    if !state.contains(WidgetState::FOCUSED) {
        return None;
    }
    focus_index(
        state.contains(WidgetState::SELECTED),
        pointer_of(state),
        state.contains(WidgetState::FOCUS_VISIBLE),
    )
}

/// The pointer's state in `state`, an index into [`super::POINTER`].
fn pointer_of(state: WidgetState) -> usize {
    if state.contains(WidgetState::PRESSED) {
        2
    } else {
        usize::from(state.contains(WidgetState::HOVER))
    }
}

/// The changes under way in a view's rows, kept in its widget's tree.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct LayerFades {
    under: PartFades,
    highlight: PartFades,
    focus: PartFades,
}

/// The parts of a row that are on their way, as they are drawn; `None` the
/// part's own in the row's state.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct RowWay {
    pub(crate) under: Option<Fitted>,
    pub(crate) highlight: Option<RowLook>,
    pub(crate) focus: Option<RowLook>,
}

impl RowWay {
    /// The row's own part and its highlight as they are drawn in the state of
    /// `paint`.
    pub(crate) fn parts<'p>(&'p self, paint: &'p RowPaint) -> (Option<&'p Fitted>, &'p RowLook) {
        (
            self.under.as_ref().or(paint.under.as_ref()),
            self.highlight.as_ref().unwrap_or(&paint.look),
        )
    }
}

impl LayerFades {
    /// Nothing under way: the rows are others now, or none changes its look
    /// by more than a step.
    pub(crate) fn clear(&mut self) {
        self.under.clear();
        self.highlight.clear();
        self.focus.clear();
    }

    /// The frame at `now` of `rows`, those in view by rising index, in a view
    /// of whose rows one at rest holds the flags `rest`
    /// ([`PartFades::frame`]). Whether one still changes after it.
    pub(crate) fn frame(&mut self, rest: WidgetState, rows: &[ShownRow<'_>], now: Instant) -> bool {
        let under = rows.iter().map(|row| ShownPart {
            index: row.index,
            state: row.state,
            moves: row.moves.under.as_ref().map(RowMoves::moves),
        });
        let highlight = rows.iter().map(|row| ShownPart {
            index: row.index,
            state: row.state,
            moves: row.moves.highlight.as_ref().map(RowMoves::moves),
        });
        let focus = rows.iter().map(|row| ShownPart {
            index: row.index,
            state: row.focus,
            moves: row.moves.focus.as_ref().map(RowMoves::moves),
        });
        let under = self.under.frame(rest, under, now);
        let highlight = self.highlight.frame(rest, highlight, now);
        let focus = self.focus.frame(WidgetState::NONE, focus, now);
        under || highlight || focus
    }

    /// The parts of `row` on their way, `paint` a row's paint in a state and
    /// `frame` its frame.
    pub(crate) fn way<'l>(
        &self,
        row: ShownRow<'_>,
        paint: impl Fn(WidgetState) -> Option<&'l RowPaint>,
        frame: impl Fn(WidgetState) -> Option<&'l RowLook>,
    ) -> RowWay {
        let ShownRow {
            index,
            state,
            focus,
            moves,
        } = row;
        let under = moves.under.as_ref().and_then(|moves| {
            moves.between(&self.under, (index, state), |state| {
                paint(state)?.under.as_ref().map(Fitted::as_row)
            })
        });
        RowWay {
            under: under.map(RowLook::fitted),
            highlight: moves.highlight.as_ref().and_then(|moves| {
                moves.between(&self.highlight, (index, state), |state| {
                    Some(paint(state)?.look.clone())
                })
            }),
            focus: moves.focus.as_ref().and_then(|moves| {
                moves.between(&self.focus, (index, focus), |state| frame(state).cloned())
            }),
        }
    }
}
