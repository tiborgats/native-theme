//! [`Table`]: the platform's table view, a framed grid of cells under a row
//! of column headers, of which one row may be chosen.

use std::borrow::Cow;
use std::cell::Cell;
use std::hash::Hash;
use std::rc::Rc;
use std::sync::Arc;

use iced_core::layout::{self, Layout};
use iced_core::time::Duration;
use iced_core::widget::operation::Focusable as _;
use iced_core::widget::operation::scrollable::Scrollable as Scrolled;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Font, Length, Padding, Point, Rectangle, Shell, Size, Theme,
    Vector, keyboard, mouse, renderer, svg, text, touch, window,
};
use native_theme::{
    Direction, IconStated, ListKind, ListQuery, ListVariant, ListWidget, MarkShape, PartStated,
    PartStyle, ResolvedTheme, RowEdge, TitleAlign, WidgetState,
};

use super::drop_down::{Reveal, moved, text_size};
use super::list::{focus_states, frame_room, row_states as cell_row_states, row_under};
use super::mark::{Chevron, MarkPaint, Turn, Unwritten, Written};
use super::part_rings::{Rings, RowRing, view_rings, view_stays};
use super::row::{
    Dim, Fitted, RowLook, RowMoves, at_a_frames_corner, edge_rows, fill_inside, inside,
    line_opacity, off_the_line, on_device_rows, over_the_parts, paint_cell, paint_row,
    part_opacity, pointed, selection_bar,
};
use super::rows::layers::{
    LayerFades, LayerMoves, RowWay, ShownRow, focus_place_of, frame_state, frame_states, place_of,
    row_state, view_states,
};
use super::rows::rule::{self, Act, Laid, Led, Rule};
use super::rows::{
    Candidate, Current, FOCUS_STATES, FrameLook, Keys, Move, POINTER, RowPaint, RowSet, STATES,
    VIEW, Waited, chooses, distinct, double_ends_the_wait, ends_a_wait, focus_frame, focus_homes,
    focus_index, index_of, is_control_space, is_disabled, is_press, is_release, is_right_press,
    is_space, keeps_press, keeps_release, key_at, key_move, key_of, moved_to, paint_ring,
    pairing_button, pressed_among, reveal_wait, same_rows, scrolls, span_of, toggled,
    unfocused_flag, view_key,
};
use super::scroll::{
    DISABLED_VIEW, Scroll, ScrollLook, asked, offset_of, operate_disabled, reaches_disabled,
    scroll_look, scroll_looks, scroll_with, take_operated, unfocus_disabled,
};
use super::selection::{
    Anchor, Change, Mode, Selection, is_select_all, key_change, key_modifiers, leaves_to_release,
    press_change,
};
use super::text_field::{state_mut, state_of};
use super::text_line::TextLine;
use crate::fade::{
    FadedPart, Fades, MIXED, PartFade, PartFades, PartMoves, ShownPart, frame_parts,
};
use crate::focus_ring::Focus;
use crate::opacity::ink;
use crate::paint::{Look, PenAt, paint_part, pen_drawn, thin_pen};
use crate::scale::{device_scale, span};
use crate::{Mapped, RingHomes, Unmapped, fill_of, text_color_of};

/// The padding of a cell and of a header on a side the theme leaves
/// unstated: iced's own table's (`Table::new`, iced_widget 0.14.2
/// `src/table.rs`, `padding_x` and `padding_y`), which it keeps in no
/// constant. Up and down it is [`super::list::AW_ROW_PADDING`]'s 5, so a
/// table's rows are as high as a list's.
const ICED_CELL_PADDING: Padding = Padding {
    top: 5.0,
    right: 10.0,
    bottom: 5.0,
    left: 10.0,
};

/// The width of each line of a table's grid, none where that line is not
/// drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Grid {
    /// The line between two columns.
    side: Option<f32>,
    /// The line at each row's foot.
    foot: Option<f32>,
}

impl Grid {
    /// A grid `width` wide with every line.
    fn whole(width: f32) -> Self {
        Self {
            side: Some(width),
            foot: Some(width),
        }
    }
}

/// The homes of `list.container` in the states of
/// [`super::rows::FRAME`], queried as a table.
const FRAME_HOMES: [&str; 4] = [
    "list.container(NONE; table)",
    "list.container(HOVER; table)",
    "list.container(FOCUSED; table)",
    "list.container(FOCUSED|HOVER; table)",
];

/// [`FRAME_HOMES`] of a disabled table, which never holds the focus.
const DISABLED_FRAME_HOMES: [&str; 4] = [
    "list.container(DISABLED; table)",
    "list.container(HOVER|DISABLED; table)",
    "list.container(FOCUSED|DISABLED; table)",
    "list.container(FOCUSED|HOVER|DISABLED; table)",
];

/// The pointer's states a column header is read in: at rest, hovered, and
/// pressed while hovered.
const HEADER_POINTER: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::PRESSED.union(WidgetState::HOVER),
];

/// The flags a column header's fades draw it from.
const HEADER_FLAGS: [WidgetState; 3] = [
    WidgetState::SELECTED,
    WidgetState::HOVER,
    WidgetState::PRESSED,
];

/// How far right of its mirrored place `QHeaderView` draws a section from
/// right to left, its rect at W − position − size + 1 (probe G10, K454:
/// 14 of 14 readings).
const MIRRORED_ONE_RIGHT: f32 = 1.0;

/// The device pixels along one axis, the first and the end (not in it), that
/// a header's line covering the logical pixels [`from`, `to`) at scale 1
/// covers at `scale` above 1, by rule R (probe Q29, K721: F5's and G10's
/// header at 1.25, 1.5, 1.75, 2, 3 and 4, both directions; the separators
/// 12 of 12 a direction, the bottom line 24 of 24): Qt's aliased line
/// covers the device pixels whose centre lies in (s (from − 1/2), s (to −
/// 1/2)], s the stated decimal ([`device_scale`]), half a logical pixel up
/// and left of its place; at 2 the line on column x covers device [2x − 1,
/// 2x + 1) (K163 left to right, K454 right to left). Read with lines a
/// logical pixel wide.
pub(super) fn rule_r(from: f32, to: f32, scale: f32) -> (f64, f64) {
    let s = device_scale(scale);
    let first = |at: f32| (s * (f64::from(at) - 0.5) - 0.5).floor() + 1.0;
    (first(from), first(to))
}

/// `pixels`, device pixels from the first to the end, cut to the device
/// span of a rect `length` long from `at` at `scale`, as `QHeaderView` clips
/// a section's painting to its rect: from r(s × `at`) to r(s × (`at` +
/// `length`)) (K721: right to left the inner line begins at r(s × its
/// drawn left), each section's bottom line at r(s × its left)).
fn cut_to(pixels: (f64, f64), at: f32, length: f32, scale: f32) -> (f64, f64) {
    let (first, end) = span(at, length, scale);
    (pixels.0.max(first), pixels.1.min(end))
}

/// `pixels`, device pixels from the first to the end, as a logical place
/// and length at `scale`; `None` where they hold no pixel.
pub(super) fn on_device(pixels: (f64, f64), scale: f32) -> Option<(f32, f32)> {
    let s = device_scale(scale);
    let (first, end) = pixels;
    (end > first).then_some(((first / s) as f32, ((end - first) / s) as f32))
}

/// Where the line `width` wide of the header's section `section` stands,
/// how wide it is drawn, and which coordinate of it the pen places
/// ([`PenAt`]), `inner` where a section follows it. Left to right on the
/// section's last column, cut to the section's rect, so below scale 1 only
/// where the column the pen takes lies in the section's device span
/// (`span`: none where the fraction of s × place and s add up to less than
/// one half, which happens only below 0.5), and after the last section the
/// header's empty rest's own line on the rest's first column, uncut (probe
/// F5, K429; probe H2, K458: section 0's line cut to its rect, the
/// rest's at x 199, 209 and 212 at scale 1). Right to left as
/// `QHeaderView` draws it (probe G10, K454): a section with one after it
/// on the left column of its rect, one column right of its mirrored place,
/// cut to that rect, below scale 1 only where the column the pen takes lies
/// in the rect's device span (the fraction of s × place below one half);
/// the last section's on the column left of its rect, the header's empty
/// rest's last, uncut. Above scale 1 on the device pixels rule R gives for
/// that column ([`rule_r`]), cut to the rect as above: the inner line right
/// to left begins at r(s × its drawn left), wholly cut away at 1.5 from 10
/// (K721: sections 102 and 97 from 10 and 13 at 1.25 to 4; at 2 K163,
/// left to right, sections from 0 of 100, the lines on device 197 to 198
/// and 397 to 398, the rest's on 599 to 600; K454, right to left, the outer
/// line on 141 to 142, the inner cut to 338). `None` where the line is cut
/// away. All of this where `qt` (`list.header_line_placement`
/// `AliasedClipped`); elsewhere the line stands at the section's trailing
/// edge, inside it where a section follows, at every scale, uncut and not
/// moved.
fn section_line_at(
    section: Rectangle,
    width: f32,
    rtl: bool,
    inner: bool,
    qt: bool,
) -> Option<(f32, f32, PenAt)> {
    let scale = crate::scale::current();
    let right = section.x + section.width;
    if !qt {
        let x = match (rtl, inner) {
            (false, true) => right - width,
            (false, false) => right,
            (true, _) => section.x,
        };
        return Some((x, width, PenAt::Drawn));
    }
    if scale > 1.0 {
        let (from, rect) = match (rtl, inner) {
            (false, true) => (right - width, Some((section.x, section.width))),
            (false, false) => (right, None),
            (true, false) => (section.x, None),
            (true, true) => {
                let x = section.x + MIRRORED_ONE_RIGHT;
                (x, Some((x, section.width)))
            }
        };
        let pixels = rule_r(from, from + width, scale);
        let pixels = rect.map_or(pixels, |(at, length)| cut_to(pixels, at, length, scale));
        return on_device(pixels, scale).map(|(x, wide)| (x, wide, PenAt::Drawn));
    }
    let shown = |x: f32, from: f32, to: f32| match thin_pen(width, x, scale) {
        Some((pixel, _)) if scale < 1.0 => {
            let (first, end) = span(from, to - from, scale);
            (pixel >= first && pixel < end).then_some((x, width, PenAt::Drawn))
        }
        _ => Some((x, width, PenAt::Drawn)),
    };
    match (rtl, inner) {
        (false, true) => shown(right - width, section.x, right),
        (false, false) => Some((right, width, PenAt::Drawn)),
        (true, false) => Some((section.x, width, PenAt::Drawn)),
        (true, true) => {
            let x = section.x + MIRRORED_ONE_RIGHT;
            shown(x, x, right + MIRRORED_ONE_RIGHT)
        }
    }
}

/// `part` as a header's section or its empty rest on `drawn` (on the
/// window's device grid) paints it, and above scale 1 its bottom line apart:
/// the part without that line, and the line on the device pixels
/// [`bottom_line_at`] gives, cut to `drawn` where `cut`, where `qt`
/// (`list.header_line_placement` `AliasedClipped`). At 1 and below, and
/// where not `qt`, `part` itself and no line.
fn halved_bottom(
    part: &Fitted,
    drawn: Rectangle,
    cut: bool,
    qt: bool,
) -> (Cow<'_, Fitted>, Option<(Rectangle, Color)>) {
    if !qt || crate::scale::current() <= 1.0 || part.look.bottom_line_width().is_none() {
        return (Cow::Borrowed(part), None);
    }
    let (look, line) = part.look.clone().without_bottom_line();
    let line = line.and_then(|(width, color)| {
        let color = color.scale_alpha(look.opacity());
        Some((bottom_line_at(drawn, width, cut)?, color))
    });
    let part = Fitted {
        look,
        corners: part.corners,
    };
    (Cow::Owned(part), line)
}

/// Where the bottom line `width` wide of a header's section or its empty
/// rest on `drawn` (on the window's device grid) lies at the scale drawn at
/// now above 1, as `QHeaderView` draws it, by rule R ([`rule_r`]): its rows
/// those of the part's last logical row, its columns those of a line from
/// the part's first column to its last, cut to `drawn`'s device span where
/// `cut` (K721, 24 of 24 readings: a header 30 high at y 20 on rows 61
/// at 1.25, 73 at 1.5, 85 and 86 at 1.75, 97 and 98 at 2, 146 to 148 at 3,
/// 194 to 197 at 4; each section's segment from r(s × its left), which
/// leaves a device column bare after a section; left to right the empty
/// rest's from the first column of the line after the last section; at 2
/// K163 and K454). A section cuts it, the rest left to right does not; the
/// rest right to left begins with the header, whose device span cuts it.
/// `None` where the line holds no device pixel.
fn bottom_line_at(drawn: Rectangle, width: f32, cut: bool) -> Option<Rectangle> {
    let scale = crate::scale::current();
    let bottom = drawn.y + drawn.height;
    let columns = rule_r(drawn.x, drawn.x + drawn.width, scale);
    let columns = if cut {
        cut_to(columns, drawn.x, drawn.width, scale)
    } else {
        columns
    };
    let (x, wide) = on_device(columns, scale)?;
    let (y, high) = on_device(rule_r(bottom - width, bottom, scale), scale)?;
    Some(Rectangle {
        x,
        y,
        width: wide,
        height: high,
    })
}

/// How far above `bottom`, the bottom of `part`, a header's section or its
/// empty rest, its bottom line starts at the scale drawn at now
/// ([`bottom_line_at`]), which is where a header's line over it ends: at 1
/// and above, where the two cross, `QHeaderView`'s pixel is the line's
/// colour once, and on the rest's line the rest's own paler bottom line
/// alone (K163 left to right: at 1 column 99 rows 0 to 29 #d1d2d2, column
/// 300 row 29 #e6e6e6; at 2 column 198 rows 0 to 58 #d1d2d2, row 59 bare,
/// column 599 rows 57 and 58 #e6e6e6; K454 the same right to left at 1 and
/// 2; K721 at 1.25 to 4: each separator down to the row above the
/// bottom line, which covers its columns). 0 without a bottom line, and
/// below 1, where KDE's antialiased lines add where they cross (K454 at
/// 0.75: column 53 on row 36 #cecfcf, the rest's line #ececec beside it and
/// the separator #dbdcdc above it). Where not `qt`
/// (`list.header_line_placement` unstated) the line's width at every
/// scale: the separator ends where the bottom line begins.
fn above_bottom_line(part: &Fitted, bottom: f32, qt: bool) -> f32 {
    let scale = crate::scale::current();
    match part.look.bottom_line_width() {
        Some(width) if !qt => width,
        Some(width) if scale > 1.0 => {
            let (first, _) = rule_r(bottom - width, bottom, scale);
            bottom - (first / device_scale(scale)) as f32
        }
        Some(width) if scale >= 1.0 => width,
        _ => 0.0,
    }
}

/// Whether the header of column `column` stands over a selected cell in a
/// table of `count` rows, those `disabled` never selected (K275 (1)),
/// selecting as `mode`, the one chosen row being `one`: over any selected
/// row's, over its own column's where columns are selected (K1182).
fn header_selected<Message>(
    mode: &Mode<'_, Message>,
    one: Option<usize>,
    column: usize,
    (count, disabled): (usize, &[bool]),
) -> bool {
    let enabled = |row: &usize| *row < count && !is_disabled(disabled, *row);
    match mode {
        Mode::One => one.is_some_and(|row| enabled(&row)),
        Mode::Rows(selection) => selection.items.iter().any(enabled),
        Mode::Columns(selection, _) => {
            selection.items.contains(&column) && (0..count).any(|row| enabled(&row))
        }
        Mode::Nothing => false,
    }
}

/// The state of a header over a selected cell or not, in the pointer's
/// state `pointer`.
fn header_state(selected: bool, pointer: usize) -> WidgetState {
    let pointer = HEADER_POINTER.get(pointer).copied().unwrap_or_default();
    if selected {
        WidgetState::SELECTED | pointer
    } else {
        pointer
    }
}

/// A column's sort.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    /// Smallest first.
    Ascending,
    /// Largest first.
    Descending,
}

/// The query of a table's part in `flags`, of an alternate row or not.
pub(crate) fn table_query(flags: WidgetState, alternate: bool) -> ListQuery {
    ListQuery::new(flags).variant(ListKind {
        variant: ListVariant::Table,
        alternate,
    })
}

/// The states a cell is read in, in the order of [`TableLook::cells`]:
/// a row's states ([`super::list::row_states`]), first of a plain row,
/// then of an alternate one; each with its flags, whether it is alternate
/// and a name for the contract's rows.
pub(crate) fn cell_states() -> Vec<(WidgetState, bool, String)> {
    let mut states = Vec::with_capacity(STATES * 2);
    for (alternate, kind) in [(false, ""), (true, ", alternate")] {
        for (flags, name) in cell_row_states() {
            states.push((flags, alternate, format!("{name}{kind}")));
        }
    }
    states
}

/// The homes of `list.header` in the states of [`header_states`], in
/// their order.
const HEADER_HOMES: [&str; 6] = [
    "list.header(NONE; table)",
    "list.header(HOVER; table)",
    "list.header(PRESSED|HOVER; table)",
    "list.header(SELECTED; table)",
    "list.header(SELECTED|HOVER; table)",
    "list.header(SELECTED|PRESSED|HOVER; table)",
];

/// [`HEADER_HOMES`] in a disabled table.
const DISABLED_HEADER_HOMES: [&str; 6] = [
    "list.header(DISABLED; table)",
    "list.header(HOVER|DISABLED; table)",
    "list.header(PRESSED|HOVER|DISABLED; table)",
    "list.header(SELECTED|DISABLED; table)",
    "list.header(SELECTED|HOVER|DISABLED; table)",
    "list.header(SELECTED|PRESSED|HOVER|DISABLED; table)",
];

/// The homes of `list.header_separator`'s fill in the states of
/// [`header_states`], in their order.
const SEPARATOR_HOMES: [&str; 6] = [
    "list.header_separator(NONE; table).fill",
    "list.header_separator(HOVER; table).fill",
    "list.header_separator(PRESSED|HOVER; table).fill",
    "list.header_separator(SELECTED; table).fill",
    "list.header_separator(SELECTED|HOVER; table).fill",
    "list.header_separator(SELECTED|PRESSED|HOVER; table).fill",
];

/// [`SEPARATOR_HOMES`] in a disabled table.
const DISABLED_SEPARATOR_HOMES: [&str; 6] = [
    "list.header_separator(DISABLED; table).fill",
    "list.header_separator(HOVER|DISABLED; table).fill",
    "list.header_separator(PRESSED|HOVER|DISABLED; table).fill",
    "list.header_separator(SELECTED|DISABLED; table).fill",
    "list.header_separator(SELECTED|HOVER|DISABLED; table).fill",
    "list.header_separator(SELECTED|PRESSED|HOVER|DISABLED; table).fill",
];

/// The states a column header is read in, in the order of
/// [`TableLook::headers`], each with its flags and a name for the
/// contract's rows.
pub(crate) fn header_states() -> Vec<(WidgetState, String)> {
    let mut states = Vec::with_capacity(HEADER_POINTER.len().saturating_mul(2));
    for (selected, chosen) in [
        (WidgetState::NONE, "plain"),
        (WidgetState::SELECTED, "over a selected cell"),
    ] {
        for (pointer, at) in HEADER_POINTER.iter().zip(["rest", "hovered", "pressed"]) {
            states.push((selected | *pointer, format!("{chosen}, {at}")));
        }
    }
    states
}

/// The index in [`TableLook::cells`] of a cell of an alternate row or not,
/// selected or not, in the pointer's state `pointer` and the view's `view`.
fn cell_index(alternate: bool, selected: bool, pointer: usize, view: usize) -> Option<usize> {
    alternate_place(alternate, STATES, index_of(selected, pointer, view)?)
}

/// The place of an alternate row's look or not in a table of `states` looks
/// of a plain row and then as many of an alternate one, `place` its place
/// among its own.
fn alternate_place(alternate: bool, states: usize, place: usize) -> Option<usize> {
    usize::from(alternate)
        .checked_mul(states)?
        .checked_add(place)
}

/// The index in [`TableLook::focus`] of the frame of a current cell of an
/// alternate row or not, selected or not, in the pointer's state `pointer`,
/// in a table a key gave the focus to where `key`.
fn cell_focus_index(alternate: bool, selected: bool, pointer: usize, key: bool) -> Option<usize> {
    alternate_place(
        alternate,
        FOCUS_STATES,
        focus_index(selected, pointer, key)?,
    )
}

/// The index in [`TableLook::headers`] of a header over a selected cell or
/// not, in the pointer's state `pointer`.
fn header_index(selected: bool, pointer: usize) -> Option<usize> {
    usize::from(selected)
        .checked_mul(HEADER_POINTER.len())?
        .checked_add(pointer)
}

/// What a column header draws in one state: its part, its title's colour,
/// its sort arrow's paint and the line on its last column,
/// `list.header_separator`'s fill in that state where stated (K152: over a
/// hovered section's own fill), else [`header_grid`]'s.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HeaderPaint {
    pub(crate) part: Fitted,
    pub(crate) text: Option<Color>,
    pub(crate) arrow: MarkPaint,
    pub(crate) line: Option<Color>,
    /// What dims a disabled table's title and sort arrow.
    dim: Dim,
}

/// A sorted column's arrows, written once, for an ascending and a
/// descending sort.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SortArrows {
    pub(crate) ascending: Written,
    pub(crate) descending: Written,
}

impl TableLook {
    /// A header in `state` ([`header_state`]).
    fn header_at(&self, state: WidgetState) -> Option<&HeaderPaint> {
        let pointer = HEADER_POINTER.iter().rposition(|at| state.contains(*at))?;
        let selected = state.contains(WidgetState::SELECTED);
        self.headers.get(header_index(selected, pointer)?)
    }
}

/// What a [`Table`] reads of the theme, once ([`table_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TableLook {
    /// `list.container` by the pointer and the focus
    /// ([`super::rows::FRAME`]).
    pub(crate) frame: FrameLook,
    /// The cells' room inside the frame, top, right, bottom, left: its line
    /// on each side plus its padding where stated.
    pub(crate) inset: [f32; 4],
    /// The corner radius of the frame's inside.
    pub(crate) inner_radius: f32,
    /// Each cell state of [`cell_states`]: `list.row` where it states a
    /// fill or a line, `list.highlight` and `list.item_label`.
    pub(crate) cells: Vec<RowPaint>,
    /// The current cell's frame while the table holds the focus, of a
    /// plain row and then of an alternate one, by [`cell_focus_index`]:
    /// `list.item_focus` where it states a fill or a line; in a disabled
    /// table's look, which draws a disabled row of an enabled table, asked
    /// with `DISABLED` too.
    pub(crate) focus: Vec<Option<RowLook>>,
    /// How a cell goes from one state's look to the next's.
    moves: LayerMoves,
    /// `list.row(NONE)`'s padding, [`ICED_CELL_PADDING`] on a side it leaves
    /// unstated.
    pub(crate) content: Padding,
    /// `list.row(NONE).min_size[1]`, where stated: a row's least height,
    /// its grid line included.
    pub(crate) min_height: Option<f32>,
    /// The grid's lines the theme has drawn: every one where
    /// `list.grid_shown` says so, or is unstated beside a stated
    /// `list.grid_width`; none where it says it is not shown; where the
    /// theme states neither (windows-11, the macOS presets, material-3),
    /// the line between two columns alone.
    pub(crate) grid: Grid,
    /// The grid's width: `list.grid_width` (kde-breeze 1, K818), else
    /// `separator.thickness`.
    pub(crate) grid_width: f32,
    /// `list.grid_color`.
    pub(crate) grid_color: Color,
    /// Whether the grid has its line at the last column's far edge too:
    /// `list.grid_line_after_last_column`, else as iced's own table, which
    /// draws its lines between two columns alone.
    pub(crate) line_after_last: bool,
    /// Whether each row runs on beside the last column to the view's far
    /// edge, its stripe, its highlight and the grid's line at its foot;
    /// where `list.rows_end_at_last_column` is `true` each row ends at the
    /// last column, as Breeze's (K256).
    pub(crate) rows_across: bool,
    /// Whether rows alternate: `list.alternate_rows`, else none.
    pub(crate) stripes: bool,
    /// Whether a highlight among alternate rows or grid lines is the whole
    /// row's box with square corners: `list.striped_highlight_fills_row`,
    /// else as in any other table.
    fills_rows: bool,
    /// The list, where it states the colours of a selected row's edge
    /// device rows (`list.selected_edge_fills`), which [`edge_tint`] asks.
    pub(crate) edge_fills: Option<Box<ListWidget>>,
    /// Each header state of [`header_states`].
    pub(crate) headers: Vec<HeaderPaint>,
    /// The headers' fades, where the theme states them.
    header_fades: Option<FadedPart>,
    /// How a header that states none goes from one look to the next.
    header_moves: Option<PartMoves>,
    /// The room between a header's edge and its title: `list.header(NONE)`'s
    /// padding, on a side it leaves unstated `list.row(NONE)`'s, else
    /// [`ICED_CELL_PADDING`], plus its line on each side.
    pub(crate) header_padding: Padding,
    /// The width of the header's bottom line, `separator.thickness` for
    /// [`Self::header_foot`].
    pub(crate) header_line: f32,
    /// `list.header(NONE).min_size[1]`, where stated; `list.row(NONE)`'s
    /// where the header states neither it nor a side of its padding.
    pub(crate) min_header: Option<f32>,
    /// `list.header_min_section_size`, where stated: the least width of a
    /// header section sized to its contents (K1117, K1146).
    pub(crate) min_section: Option<f32>,
    /// The width of the line between two titles, each section's in its own
    /// state's colour ([`HeaderPaint::line`]):
    /// `list.header_separator(NONE).min_size[0]` (kde-breeze 1, K818), else
    /// `separator.thickness`.
    pub(crate) section_line: f32,
    /// The colour of the line after the last section:
    /// `list.header_separator`'s fill at rest, no line where unstated, as
    /// the grid of such a theme has none after the last column.
    rest_line: Option<Color>,
    /// The colour of the line along the headers' foot, the empty rest's
    /// too, where `list.header(NONE)` states no line: the
    /// [`Self::rest_line`]'s, else the grid's ([`header_grid`]).
    header_foot: Option<Color>,
    /// The headers' row beyond the last section: `list.header_rest`, the
    /// header's fill and stroke at rest where it states none.
    pub(crate) rest: Fitted,
    /// The sort arrows, where `list.ascending_arrow_up` states their way and
    /// `marks.arrow` their shape; else the renderer's chevron.
    pub(crate) arrows: Option<SortArrows>,
    /// That chevron's size, `list.sort_arrow(NONE)`'s, else the title's
    /// text's, `list.header_label(NONE)`'s; none where neither is stated,
    /// the renderer's default text size.
    pub(crate) own_arrow: Option<f32>,
    /// Whether that chevron points up for an ascending sort:
    /// `list.ascending_arrow_up`, up where unstated.
    pub(crate) own_arrow_up: bool,
    /// `list.sort_arrow_gap`, else `layout.widget_gap`, none where neither
    /// is stated.
    pub(crate) arrow_gap: f32,
    /// `list.header_align`, where stated; else the title stands at the
    /// leading padding.
    pub(crate) align: Option<TitleAlign>,
    /// The ring round the frame for a focus a pointer gave and one a key
    /// gave.
    pub(crate) ring: Rings,
    /// The ring round the current cell's row, where the theme states the
    /// focus of a row.
    pub(crate) row_ring: Option<RowRing>,
    /// The context's direction is right to left: the columns are mirrored.
    pub(crate) rtl: bool,
    /// Whether the header lays its lines and its sections as
    /// `QHeaderView` does (`list.header_line_placement` `AliasedClipped`:
    /// K721's rule R and cuts, K454's one column right).
    pub(crate) qt_lines: bool,
    /// The theme states Qt's item view model (`list.interaction`
    /// `QtItemView`): the current cell's keys, Space, Tab along the cells,
    /// the wait after a press and Qt's pairing of presses; else the table
    /// has the keys of [`Self::rule`], and without one binds no key, a
    /// press on a cell chooses its row, and a double click is iced's own
    /// click's ([`super::rows::pairing`]).
    pub(crate) qt: bool,
    /// The keys and presses of a `list.interaction` that is not Qt's.
    pub(crate) rule: Option<Rule>,
    /// Whether a press on a cell gives the table the focus:
    /// `list.takes_focus_at_press`, as iced's own views where unstated.
    pub(crate) press_focuses: bool,
    /// `list.selects_at_press`: whether a press on a cell chooses, or its
    /// release ([`rule::chooses_at_release`]), what is held then drawn as at
    /// rest.
    selects_at_press: Option<bool>,
    /// The pointer lights the cell it is on alone, as Qt's view does (K217):
    /// where the theme states Qt's item view model; else all a press there
    /// selects, nothing in a table that selects nothing.
    pub(crate) lights_cell: bool,
    /// The double-click interval of a press on a cell
    /// ([`super::rows::pairing`]).
    pub(crate) double_click: Option<Duration>,
    /// How far a second press may lie from the first along each axis for a
    /// double click: `timings.double_click_distance_px`
    /// ([`Candidate::near`]).
    pub(crate) double_distance: Option<f32>,
    /// How long after a press on a cell the row current then is shown
    /// whole ([`reveal_wait`], [`Current::press`]); none where the theme
    /// states none.
    pub(crate) reveal_wait: Option<Duration>,
}

/// The [`TableLook`] of `r`, every part drawn asked with `DISABLED` too
/// where not `enabled` ([`pointed`] by `list.interaction`), the current
/// cell's frame too, which a disabled row
/// of an enabled table draws, its grid then in `list.grid_color_disabled`
/// where stated; the room its cells and headers are laid in is the enabled
/// table's.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states the frame, a cell, a header
/// or the frame's focus in a form iced cannot draw; at
/// `combo_box.chevron(NONE).size` where the theme states the sort arrow's
/// shape and way and leaves its size unstated; at
/// `list.grid_width` or `list.header_separator(NONE).min_size` where the
/// width is not a length of 0 or more.
pub(crate) fn table_look(r: &ResolvedTheme, enabled: bool) -> Mapped<TableLook> {
    let l = &r.list;
    let qt = matches!(
        l.interaction,
        Some(native_theme::ListInteraction::QtItemView)
    );
    let (double_click, double_distance) = super::rows::pairing(r, qt);
    let always = asked(enabled);
    let rule = Rule::of_list(l.interaction).map(Rule::of_view);
    let at = |flags: WidgetState| pointed(flags | always, qt);
    let q = |flags: WidgetState| table_query(flags, false);
    let off = WidgetState::DISABLED;
    let (frame_homes, header_homes, separator_homes) = if enabled {
        (FRAME_HOMES, HEADER_HOMES, SEPARATOR_HOMES)
    } else {
        (
            DISABLED_FRAME_HOMES,
            DISABLED_HEADER_HOMES,
            DISABLED_SEPARATOR_HOMES,
        )
    };
    let frame = FrameLook::of(
        r,
        always,
        frame_homes,
        (
            "list.container(NONE; table).transition",
            "list.container(NONE; table).fades",
        ),
        |flags| l.container(q(pointed(flags, qt))),
    )?;
    let (inset, inner_radius) = frame_room(
        &l.container(q(WidgetState::NONE)),
        "list.container(NONE; table)",
    )?;
    let [radius, _, _, _] = frame.rest().radii();
    let (row_homes, highlight_homes) = if enabled {
        (
            [
                super::rows::row_homes!("list.row", "; table"),
                super::rows::row_homes!("list.row", "; table, alternate"),
            ],
            [
                super::rows::row_homes!("list.highlight", "; table"),
                super::rows::row_homes!("list.highlight", "; table, alternate"),
            ],
        )
    } else {
        (
            [
                super::rows::row_homes!("list.row", "|DISABLED; table"),
                super::rows::row_homes!("list.row", "|DISABLED; table, alternate"),
            ],
            [
                super::rows::row_homes!("list.highlight", "|DISABLED; table"),
                super::rows::row_homes!("list.highlight", "|DISABLED; table, alternate"),
            ],
        )
    };
    let cells = cell_states()
        .into_iter()
        .zip(row_homes.into_iter().flatten())
        .zip(highlight_homes.into_iter().flatten())
        .map(|(((flags, alternate, _), row_home), highlight_home)| {
            let row = |state| l.row(table_query(state, alternate));
            let under_dim = part_opacity(r, always, flags, row, row_home)?;
            let highlight = |state| l.highlight(table_query(state, alternate));
            let highlight_dim = part_opacity(r, always, flags, highlight, highlight_home)?;
            let bar = |state| {
                let state = pointed(state, l.interaction.is_some());
                l.selection_indicator(table_query(state, alternate))
            };
            let bar = selection_bar(r, always, flags, bar, "list.selection_indicator(..; table)")?;
            let query = table_query(at(flags), alternate);
            let label = |state| l.item_label(table_query(state, alternate));
            let dim = Dim::of(r, always, label, |state| {
                l.item_icon(table_query(state, alternate))
            });
            let parts = |state| [l.container(q(state & off)), row(state), highlight(state)];
            Ok(RowPaint {
                under: row_under(&l.row(query), row_home)?.map(|under| under.at_opacity(under_dim)),
                look: RowLook::of(
                    &l.highlight(query),
                    highlight_home,
                    Some(&l.item_label(query)),
                )?
                .at_opacity(highlight_dim)
                .with_bar(bar),
                dim: dim.on(r, at(flags), parts),
                dim_in_enabled: dim.on_enabled(r, at(flags), parts),
                icon: MarkPaint::default(),
            })
        })
        .collect::<Mapped<Vec<_>>>()?;
    let focus_homes = if enabled {
        [
            focus_homes!("list.item_focus", "; table"),
            focus_homes!("list.item_focus", "; table, alternate"),
        ]
    } else {
        [
            focus_homes!("list.item_focus", "|DISABLED; table"),
            focus_homes!("list.item_focus", "|DISABLED; table, alternate"),
        ]
    };
    let focus = [false, true]
        .into_iter()
        .zip(focus_homes)
        .flat_map(|(alternate, homes)| {
            focus_states()
                .into_iter()
                .zip(homes)
                .map(move |(flags, home)| {
                    let query = table_query(at(flags), alternate);
                    focus_frame(&l.item_focus(query), home)
                })
        })
        .collect::<Mapped<Vec<_>>>()?;
    // Each part by its plain rows' transition and fades; an alternate row's
    // alone may be the one that draws something.
    let either = |state, looks: &dyn Fn(bool, WidgetState) -> Option<RowLook>| {
        let drawn = |row: &RowLook| row.draws();
        let [plain, alternate] = [false, true].map(|alternate| looks(alternate, state));
        plain.filter(drawn).or(alternate)
    };
    let painted = |alternate, state| -> Option<&RowPaint> {
        cells.get(alternate_place(alternate, STATES, place_of(state)?)?)
    };
    let states = view_states(always, qt);
    let moves = LayerMoves {
        under: RowMoves::of(
            r,
            (
                "list.row(NONE; table).transition",
                "list.row(NONE; table).fades",
            ),
            &states,
            |state| l.row(q(state)),
            |state| {
                either(state, &|alternate, state| {
                    painted(alternate, state)?
                        .under
                        .as_ref()
                        .map(Fitted::as_row)
                })
            },
        ),
        highlight: RowMoves::of(
            r,
            (
                "list.highlight(NONE; table).transition",
                "list.highlight(NONE; table).fades",
            ),
            &states,
            |state| l.highlight(q(state)),
            |state| {
                either(state, &|alternate, state| {
                    Some(painted(alternate, state)?.look.clone())
                })
            },
        ),
        focus: RowMoves::of(
            r,
            (
                "list.item_focus(NONE; table).transition",
                "list.item_focus(NONE; table).fades",
            ),
            &frame_states(always, qt),
            |state| l.item_focus(q(state)),
            |state| {
                either(state, &|alternate, state| {
                    let place = focus_place_of(state)?;
                    let place = alternate_place(alternate, FOCUS_STATES, place)?;
                    focus.get(place)?.clone()
                })
            },
        ),
    };
    let separator = |state, home| fill_of(&l.header_separator(q(state)), home);
    let grid_at = |state| header_grid(l, q(state)).map(crate::to_color);
    let line_at = |state, home| Ok(separator(state, home)?.or_else(|| grid_at(state)));
    let separators = "list.header_separator(..; table).fill";
    let line_dim = line_opacity(r, always, |state| line_at(state, separators))?;
    let rest_dim = line_opacity(r, always, |state| separator(state, separators))?;
    let grid_dim = line_opacity(r, always, |state| Ok(grid_at(state)))?;
    let header_part = |state| l.header(q(state));
    let header_label = |state| l.header_label(q(state));
    let header_dim = Dim::of(r, always, header_label, |state| l.sort_arrow(q(state)));
    // Over an opaque container that is dimmed itself a header is dimmed as
    // one with it, over what lies under both.
    let covers = |part: &PartStyle| -> Mapped<bool> {
        Ok(fill_of(part, "a table's disabled part")?.is_some_and(|fill| fill.a >= 1.0))
    };
    let dimmed_under = frame.rest().opacity() < 1.0 && covers(&l.container(q(always)))?;
    let backdrop = (r.colors.window.background)
        .map(crate::to_color)
        .filter(|_| dimmed_under);
    let header_at = |look: Look, dim: f32| match backdrop {
        Some(backdrop) => look.faded_in_group(backdrop, dim),
        None => look.at_opacity(dim),
    };
    let header_fitted = |part: &PartStyle, home: &'static str, dim: f32| -> Mapped<Fitted> {
        let Fitted { look, corners } = Fitted::of(part, home)?;
        let look = header_at(look, dim);
        Ok(Fitted { look, corners })
    };
    let headers = header_states()
        .into_iter()
        .zip(header_homes.into_iter().zip(separator_homes))
        .map(|((flags, _), (home, separator_home))| {
            let dim = part_opacity(r, always, flags, header_part, home)?;
            let flags = at(flags);
            let part = header_part(flags);
            // What lies on a header that hides the container is faded over
            // what the header is.
            let hides = backdrop.is_some() && dim < 1.0 && covers(&part)?;
            let under = |state: WidgetState| {
                if hides {
                    PartStyle::default()
                } else {
                    l.container(q(state & off))
                }
            };
            Ok(HeaderPaint {
                part: header_fitted(&part, home, dim)?,
                dim: header_dim.on(r, flags, |state| [under(state), header_part(state)]),
                text: text_color_of(&l.header_label(q(flags))),
                arrow: MarkPaint::of(&l.sort_arrow(q(flags))),
                line: line_at(flags, separator_home)?.map(|line| line.scale_alpha(line_dim)),
            })
        })
        .collect::<Mapped<Vec<_>>>()?;
    let rest_line = separator(always, separators)?.map(|line| line.scale_alpha(rest_dim));
    let row = l.row(q(WidgetState::NONE));
    let header = header_room(l);
    let header_look = Look::of(&header, "list.header(NONE)", None)?;
    let [line_top, line_right, line_bottom, line_left] = header_look.line_sides();
    let header_foot = (!header.stated.contains(PartStated::STROKE))
        .then(|| grid_at(always).map(|grid| grid.scale_alpha(grid_dim)))
        .flatten()
        .map(|grid| rest_line.unwrap_or(grid));
    let line_bottom = match header_foot {
        Some(_) => r.separator.thickness,
        None => line_bottom,
    };
    let stated = crate::padding_with(&header, 0.0, ICED_CELL_PADDING);
    let own = l.sort_arrow(q(WidgetState::NONE));
    let own_size = own.stated.contains(IconStated::SIZE).then_some(own.size);
    // A size with no pen (the macOS presets, MAC-CTL-11.4) draws no lines.
    let drawn = |shape: &&MarkShape| {
        own_size.is_none()
            || own.stated.contains(IconStated::STROKE_WIDTH)
            || !matches!(shape, MarkShape::Lines { .. })
    };
    let arrows = match l
        .ascending_arrow_up
        .zip(r.marks.arrow.as_ref().filter(drawn))
    {
        None => None,
        Some((up, shape)) => {
            // The sort arrow's own size and pen where stated (kde-breeze:
            // 10 and 1.0, K817), else the drop-down arrow's.
            let (style, home) = if own_size.is_some() {
                (own, "list.sort_arrow(NONE).size")
            } else {
                (
                    r.combo_box.chevron(WidgetState::NONE),
                    "combo_box.chevron(NONE).size",
                )
            };
            let write = |turn: Turn| {
                Written::of(shape, &style, turn).map_err(|unwritten| match unwritten {
                    Unwritten::Values => Unmapped(home),
                    Unwritten::Shape => Unmapped("marks"),
                })
            };
            let (ascending, descending) = if up {
                (Turn::Up, Turn::Down)
            } else {
                (Turn::Down, Turn::Up)
            };
            Some(SortArrows {
                ascending: write(ascending)?,
                descending: write(descending)?,
            })
        }
    };
    let rest_home = if enabled {
        "list.header_rest(NONE; table)"
    } else {
        "list.header_rest(DISABLED; table)"
    };
    let beside_the_header = |state| header_rest(l, q(state));
    let beside_dim = part_opacity(r, always, WidgetState::NONE, beside_the_header, rest_home)?;
    let grid_color = |state: WidgetState| {
        let off = state.contains(WidgetState::DISABLED);
        let own = l.grid_color_disabled.filter(|_| off);
        crate::to_color(own.unwrap_or(l.grid_color))
    };
    let cell_dim = line_opacity(r, always, |state| Ok(Some(grid_color(state))))?;
    let grid_width = match l.grid_width {
        Some(width) if width.is_finite() && width >= 0.0 => width,
        Some(_) => return Err(Unmapped("list.grid_width")),
        None => r.separator.thickness,
    };
    // The rows have a current one where the theme states the table's keys.
    let row_ring = if qt || rule.is_some() {
        let homes = (RingHomes::LIST_ROW, "list.row");
        RowRing::of(r, |flags| l.row(q(flags)), homes, Padding::ZERO)?
    } else {
        None
    };
    Ok(TableLook {
        frame,
        inset,
        inner_radius,
        cells,
        focus,
        moves,
        content: crate::padding_with(&row, 0.0, ICED_CELL_PADDING),
        min_height: row.min_size[1],
        grid: match (l.grid_shown, l.grid_width) {
            (Some(false), _) => Grid::default(),
            (Some(true), _) | (None, Some(_)) => Grid::whole(grid_width),
            (None, None) => Grid {
                side: Some(grid_width),
                foot: None,
            },
        },
        grid_width,
        grid_color: grid_color(always).scale_alpha(cell_dim),
        line_after_last: l.grid_line_after_last_column.unwrap_or(false),
        rows_across: l.rows_end_at_last_column != Some(true),
        stripes: l.alternate_rows.unwrap_or(false),
        fills_rows: l.striped_highlight_fills_row == Some(true),
        edge_fills: (enabled && l.selected_edge_fills.is_some()).then(|| Box::new(l.clone())),
        headers,
        header_fades: FadedPart::of(
            r,
            &header,
            ("list.header(NONE; table).fades", MIXED),
            &HEADER_FLAGS,
            |flags| {
                let home = "list.header(..; table)";
                let dim = part_opacity(r, always, flags, header_part, home)?;
                let look = Look::of(&header_part(at(flags)), home, None)?;
                Ok(header_at(look, dim))
            },
        )?,
        header_moves: PartMoves::by_transition(
            r,
            "list.header(NONE; table).transition",
            header_states().into_iter().map(|(flags, _)| flags),
            |flags| header_part(at(flags)),
        ),
        header_padding: Padding {
            top: stated.top + line_top,
            right: stated.right + line_right,
            bottom: stated.bottom + line_bottom,
            left: stated.left + line_left,
        },
        header_line: line_bottom,
        min_header: header.min_size[1],
        min_section: match l.header_min_section_size {
            Some(size) if size.is_finite() && size >= 0.0 => Some(size),
            Some(_) => return Err(Unmapped("list.header_min_section_size")),
            None => None,
        },
        section_line: match l.header_separator(q(WidgetState::NONE)).min_size[0] {
            Some(width) if width.is_finite() && width >= 0.0 => width,
            Some(_) => return Err(Unmapped("list.header_separator(NONE).min_size")),
            None => r.separator.thickness,
        },
        rest_line,
        header_foot,
        rest: header_fitted(&beside_the_header(always), rest_home, beside_dim)?,
        arrows,
        own_arrow: own_size
            .filter(|size| size.is_finite() && *size > 0.0)
            .or_else(|| text_size(&l.header_label(q(WidgetState::NONE)))),
        own_arrow_up: l.ascending_arrow_up.unwrap_or(true),
        arrow_gap: l.sort_arrow_gap.or(r.layout.widget_gap).unwrap_or_default(),
        align: l.header_align,
        ring: view_rings(
            r,
            |flags| l.container(q(flags)),
            (RingHomes::LIST, radius),
            row_ring.as_ref(),
        )?,
        row_ring,
        rtl: r.context.direction == Direction::Rtl,
        qt_lines: matches!(
            l.header_line_placement,
            Some(native_theme::HeaderLinePlacement::AliasedClipped)
        ),
        qt,
        rule,
        press_focuses: l.takes_focus_at_press != Some(false),
        selects_at_press: l.selects_at_press,
        lights_cell: qt,
        double_click,
        double_distance,
        reveal_wait: reveal_wait(r, qt || rule.is_some_and(Rule::waits)),
    })
}

/// A selected cell's state, as [`edge_tint`] asks it: whether its row is an
/// alternate one, the pointer's state and the view's (indices into
/// [`POINTER`] and [`VIEW`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Chosen {
    pub(crate) alternate: bool,
    pub(crate) pointer: usize,
    pub(crate) view: usize,
}

/// The colour of the device row holding `edge` of a selected cell in the
/// state `chosen` where its row covers `cover` of it, at `scale`:
/// `list.selected_edge_fill` (probe Q32, K747 to K751), none where `look`
/// states no edge fills (a disabled table's look states none: the list
/// gives none for a disabled row) or the list gives none, the highlight's
/// fill then kept.
pub(crate) fn edge_tint(
    look: &TableLook,
    chosen: Chosen,
    scale: f32,
    edge: RowEdge,
    cover: f32,
) -> Option<native_theme::Color> {
    let list = look.edge_fills.as_deref()?;
    let flags = WidgetState::SELECTED
        | POINTER.get(chosen.pointer).copied()?
        | VIEW.get(chosen.view).copied()?;
    list.selected_edge_fill(table_query(flags, chosen.alternate), scale, edge, cover)
}

/// The colour of a header's lines the theme does not state: the grid's, but
/// where the theme says its tables show no grid.
fn header_grid(l: &ListWidget, query: ListQuery) -> Option<native_theme::Color> {
    let disabled = query.state.contains(WidgetState::DISABLED);
    let color = l.grid_color_disabled.filter(|_| disabled);
    (l.grid_shown != Some(false)).then_some(color.unwrap_or(l.grid_color))
}

/// The table's header at rest as it is laid out: `list.header(NONE)`, what
/// it does not state of its room taken from the rows, over whose columns it
/// stands: a side of its padding from `list.row(NONE)`, its least height
/// too where it states no side of a padding of its own.
fn header_room(l: &ListWidget) -> PartStyle {
    let mut header = l.header(table_query(WidgetState::NONE, false));
    let row = l.row(table_query(WidgetState::NONE, false));
    if header.min_size[1].is_none() && crate::padding_of(&header) == [None; 4] {
        header.min_size[1] = row.min_size[1];
    }
    crate::mapping::padded_as(header, &row)
}

/// `list.header_rest` at `query`, with the header's fill and stroke at
/// `query` where it states none, as the model reads it.
fn header_rest(l: &ListWidget, query: ListQuery) -> PartStyle {
    let mut rest = l.header_rest(query);
    let header = l.header(query);
    if !rest.stated.contains(PartStated::FILL) && header.stated.contains(PartStated::FILL) {
        rest.fill = header.fill;
        rest.stated |= PartStated::FILL;
    }
    if !rest.stated.contains(PartStated::STROKE) && header.stated.contains(PartStated::STROKE) {
        rest.stroke = header.stroke;
        rest.stated |= PartStated::STROKE;
    }
    rest
}

/// A column of a [`Table`]: its header, its width and its sort.
pub struct Column<'a, Message, Renderer> {
    header: Element<'a, Message, Theme, Renderer>,
    /// The header over a selected cell, where it is another.
    selected: Option<Element<'a, Message, Theme, Renderer>>,
    width: Length,
    sort: Option<Sort>,
}

impl<'a, Message, Renderer> Column<'a, Message, Renderer> {
    /// A column titled `header`, as wide as its widest cell, not sorted.
    pub fn new(header: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            header: header.into(),
            selected: None,
            width: Length::Shrink,
            sort: None,
        }
    }

    /// A column titled `title` in `list.header_label`'s size, line height
    /// and font of the theme `r`, those of `SELECTED` while the column holds
    /// a selected cell (kde-breeze: bold), else as [`Self::new`]'s. The
    /// title takes the wider one's room in both, so that no column moves
    /// when a cell is chosen.
    pub fn titled(r: &ResolvedTheme, title: impl text::IntoFragment<'a>) -> Self
    where
        Message: 'a,
        Renderer: text::Renderer<Font = Font> + 'a,
    {
        let style = |flags| r.list.header_label(table_query(flags, false));
        let rest = TextLine::new(r, &style(WidgetState::NONE), title);
        let chosen = rest.styled(r, &style(WidgetState::SELECTED));
        let qt_hint = matches!(
            r.list.header_line_placement,
            Some(native_theme::HeaderLinePlacement::AliasedClipped)
        );
        let title = |line: &TextLine<'a>, other: &TextLine<'a>| Title {
            line: line.clone(),
            other: other.clone(),
            align: r.list.header_align,
            rtl: r.context.direction == Direction::Rtl,
            qt_hint,
        };
        Self {
            selected: Some(Element::new(title(&chosen, &rest))),
            ..Self::new(Element::new(title(&rest, &chosen)))
        }
    }

    /// The column's width: `Fixed` sets it, `Fill` and `FillPortion` share
    /// the width the columns leave free, `Shrink` (the default) is the
    /// widest cell's or the header's: its padding, its title and, on every
    /// column of a table that sorts ([`Table::on_sort`]), sorted or not, and
    /// on a sorted one, the sort arrow's room with its gap. Where the theme
    /// lays the header as
    /// `QHeaderView` (`list.header_line_placement` `AliasedClipped`), the
    /// header's is a section sized to its contents (kde-more.md K1117): its
    /// padding, a [`Self::titled`] title's text as wide as in the bold copy
    /// of its font (the ceiling of its advance), and the sort arrow's room
    /// on every column where one is sorted, too. The header's is never narrower than
    /// `list.header_min_section_size`, where the theme states it (K1117,
    /// K1146: 49 under Breeze at Noto Sans 10 pt).
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// The column's sort, which its header shows as the theme's arrow, or
    /// where the theme states none as the widget's own, up for ascending.
    #[must_use]
    pub fn sort(mut self, sort: Option<Sort>) -> Self {
        self.sort = sort;
        self
    }
}

/// A column's title of the crate's own ([`Column::titled`]), as wide as the
/// wider of its two looks where there is room.
struct Title<'a> {
    line: TextLine<'a>,
    /// The title in the look it has not now.
    other: TextLine<'a>,
    align: Option<TitleAlign>,
    rtl: bool,
    /// The header lays its sections as `QHeaderView` does
    /// (`list.header_line_placement` `AliasedClipped`): the title asks for
    /// the width of its text in the bold copy of its font, the ceiling of
    /// its advance (K1117), the wider of its two looks' where both are
    /// read (kde-breeze's two, regular and bold at one size, give one
    /// width; a look of a larger size keeps its room, so no column moves
    /// when a cell is chosen).
    qt_hint: bool,
}

impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer> for Title<'_>
where
    Renderer: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        as_widget::<Message, Renderer>(&self.line).tag()
    }

    fn state(&self) -> tree::State {
        as_widget::<Message, Renderer>(&self.line).state()
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let line: &mut dyn iced_core::Widget<Message, Theme, Renderer> = &mut self.line;
        let line = line.layout(tree, renderer, limits);
        let own = line.size();
        let other = self.other.whole_size(renderer);
        let hint = if self.qt_hint {
            let bold = |line: &TextLine<'_>| line.bold_advance_width(renderer);
            bold(&self.line)
                .zip(bold(&self.other))
                .map(|(own, other)| own.max(other))
        } else {
            None
        };
        let width = hint.unwrap_or(own.width.max(other.width));
        let size = limits.resolve(
            Length::Shrink,
            Length::Shrink,
            Size::new(width, own.height.max(other.height)),
        );
        let free = size.width - own.width;
        let start = match self.align {
            Some(TitleAlign::Center) => free / 2.0,
            Some(TitleAlign::End) => free,
            _ => 0.0,
        };
        let x = if self.rtl { free - start } else { start };
        let y = (size.height - own.height) / 2.0;
        layout::Node::with_children(size, vec![line.move_to(Point::new(x, y))])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(line) = layout.children().next() {
            let title: &mut dyn iced_core::Widget<Message, Theme, Renderer> = &mut self.line;
            title.operate(tree, line, renderer, operation);
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(line) = layout.children().next() {
            as_widget::<Message, Renderer>(&self.line)
                .draw(tree, renderer, theme, style, line, cursor, viewport);
        }
    }
}

/// `line` as the widget of one message and one renderer.
fn as_widget<'b, Message, Renderer>(
    line: &'b TextLine<'_>,
) -> &'b dyn iced_core::Widget<Message, Theme, Renderer>
where
    Renderer: text::Renderer<Font = Font>,
{
    line
}

/// The platform's table view: a frame round a row of column headers over a
/// grid of cells, the row at `selected` chosen (none where it is `None` or
/// past the last).
///
/// The frame is `list.container`, read as a table, `FOCUSED` while the
/// table holds the focus in an active window and `HOVER` while the pointer
/// is over it, as a [`super::List`]'s; its ring likewise. The headers and
/// the cells lie inside the frame's line and padding; the headers stay
/// above the cells, which scroll both ways in the crate's scroll area
/// ([`super::scroll()`]), and follow the cells' horizontal scroll.
///
/// A header is `list.header` in its state, hovered, pressed while hovered
/// and `SELECTED` where its column holds a selected cell (with a row
/// chosen, every column), with its line; its title the caller's element, or
/// the caller's text in `list.header_label`'s font of those states
/// ([`Column::titled`]), in `list.header_label`'s colour, aligned by `list.header_align` (else at
/// the leading padding) in the room inside its padding that ends
/// `list.sort_arrow_gap`, else `layout.widget_gap`, before a sorted
/// column's arrow. That arrow is
/// `marks.arrow` in `list.sort_arrow(NONE)`'s size and stroke where it
/// states a size (kde-breeze 10 and 1.0, K817), else in
/// `combo_box.chevron(NONE)`'s, in
/// `list.sort_arrow`'s colour where stated, else the title's, flush with
/// the header's trailing padding and centred down it above its bottom line;
/// up for an ascending sort where `list.ascending_arrow_up` is `Some(true)`,
/// down where `Some(false)`; where that or the arrow's shape is unstated it
/// is this widget's own, the renderer's chevron as a [`super::DropDown`]
/// without a stated arrow draws it, in `list.sort_arrow`'s size and colour
/// where stated, else as large as the title's text
/// (`list.header_label(NONE)`'s size, else the renderer's default) and in
/// its colour, up for an ascending sort unless the theme says otherwise. A
/// line in
/// `list.header_separator`'s fill in the header's own state, over its fill,
/// `list.header_separator(NONE).min_size[0]` wide where stated, else
/// `separator.thickness`, stands on each header's last column but the
/// last one's. Of what the theme does not state of a header, its padding is
/// `list.row(NONE)`'s, and where that states none iced's own table's, 10 at
/// the sides and 5 above and below, and, unless it states a padding, its
/// least height the row's too; its foot's line, `separator.thickness` wide, and the lines between two
/// titles are in the grid's colour where the theme does not hide the grid.
/// A header is at least
/// `list.header(NONE).min_size[1]` high where stated, else its title and
/// padding. A click on a header, pressed and released on the same section,
/// sends [`Table::on_sort`]'s message (KDE's header flips its sort only
/// there, as read and not measured: the `(KDE K243)`
/// entry, item 7).
///
/// A cell is drawn as a list's row is, by the crate's row painter, queried
/// as a table: `list.row` where it states a fill or a line (an alternate
/// row's stripe), then `list.highlight` in the cell's state, cell by cell
/// (a selected row's cells each; a hovered or pressed cell alone where the
/// theme states `list.interaction` `QtItemView` (K217), else every cell a
/// press there selects, its row's or its column's); its
/// content the caller's element in `list.item_label`'s colour, inside
/// `list.row(NONE)`'s padding (iced's own table's on a side it leaves
/// unstated), centred down the cell. A row is at least
/// `list.row(NONE).min_size[1]` high where stated, its grid line included.
/// The grid, where `list.grid_shown` ([`Table::grid`] sets it), is each
/// cell's last column and last row in `list.grid_color`, `list.grid_width`
/// wide where stated, else `separator.thickness`; where the theme states
/// neither whether it is shown nor its width, a line stands between two
/// columns alone, and one under the headers; the last column's cells have
/// their far line where `list.grid_line_after_last_column` (kde-breeze,
/// K256), else, as iced's own table, the lines stand between two columns
/// alone. Every second row is striped where
/// `list.alternate_rows` (else none; [`Table::stripes`] sets it). Among
/// stripes or grid lines a highlight fills its cell, with square corners,
/// where `list.striped_highlight_fills_row` is `true`. The width
/// the columns leave free goes to the `Fill` columns; where there are none
/// it is left free, as a `QTableView` leaves it (K256: a table's columns
/// narrower than the view leave an empty part, where a tree's last column
/// stretches to the viewport's edge as made) and iced's own table does;
/// [`Table::stretch_last`] gives it to the last column. Each row then ends at the last column, the
/// view beside it the frame's fill, as Breeze's (K256), where
/// `list.rows_end_at_last_column` is `true`; where it is `false` or unstated
/// each row runs on to the view's far edge, its stripe, its highlight and
/// the grid's line at its foot drawn there as its cells' at rest, or lit
/// where the pointer lights the row whole, nothing
/// below the last row, and where a press selects rows the pointer there
/// does what it does on the row's last cell. The headers' row beyond the last
/// section is `list.header_rest`, the resting header's fill and stroke
/// where it states none, the last section keeping its trailing line
/// (K256, K227). From right to left the columns are mirrored, the first
/// at the view's right edge.
///
/// The table chooses rows, as a KDE table selecting rows does (K274). A
/// press on a cell chooses its row, makes the cell current and gives the
/// table the focus, at the press, before its release (kde-more.md K300).
/// The press scrolls nothing; one double-click interval later
/// (`timings.double_click_ms`), counted from the first frame iced draws
/// after it, the table scrolls the least that shows the current cell's row
/// whole, as KDE's views do (kde-more.md K303, K348), so a change of the
/// rows made before that moment is followed to its new place, also one
/// wholly out of view; a press while the wait runs starts it anew, but a
/// second press of the same button on the same cell, a double click, ends
/// it with nothing shown (probe Q1, K465), and any
/// key the focused table receives, Tab, which it keeps, and one that
/// changes nothing too, or any change of its scroll ends it with nothing
/// shown (kde-more.md K362, K363); the focus leaving the table (the
/// application's, the window's) and a press on a bar's handle that moves
/// nothing do not, and where the theme states no
/// interval a press scrolls nothing and a wait ends (what is not measured:
/// the README's *Limits*).
/// With Control, on a cell of the chosen row, the current
/// one or another, it sends [`Table::on_deselect`]'s message at its release
/// on that row, the cell pressed made current (K271, K274 (2); at the
/// release, as KDE's views of one chosen row have it, K447). A press of any mouse button on
/// the headers gives it the focus and nothing else: the current cell and
/// the choice stay as they were, and with none current none is made
/// current (K274 (3), K276 (1)). While the table holds the focus the keys
/// move the selection as a [`super::List`]'s, Control with Space too, and
/// Left and Right move the current cell along its row, choosing the row,
/// as the table stands from right to left too (Left to the next column
/// there, K273, K274 (4)), with Shift as without (not measured); Home and
/// End move it to the row's first and last cell (K271). A key with Control
/// makes the cell it reaches current and turns its row's choice over: it
/// clears the choice where that row is the chosen one and chooses it where
/// not (K274 (1), K275 (6), K277: Ctrl+Left, Ctrl+Right, Ctrl+Tab and
/// Ctrl+Shift+Tab within the chosen row clear it, Ctrl+Up, Ctrl+Down and
/// Ctrl+End to another row choose it, Ctrl+Home from (0, 2) of the chosen
/// row 0 clears it; Control with the page keys as without, K290). The table
/// keeps Tab: Tab and Shift+Tab, with Control too, move the current cell
/// to the next and the previous cell along the rows, from a row's last
/// cell to the next row's first, from the last cell to the first and back,
/// choosing its row (K271, K274 (1)), so the focus leaves the table by the
/// pointer or the application alone, as KDE's, but where the wrap lands on
/// a disabled row ([`Table::disabled_rows`]).
///
/// The current cell, the one the keys act on, stands in the current row,
/// kept as a [`super::List`] keeps it (the first not disabled, unselected,
/// where the table gains the focus with none current; none after a press
/// under the rows, on the scroll bar or on a disabled row that gave it the
/// focus, and kept by such a press where one is current; found again by
/// its key where the rows change ([`Table::row_keys`]), else kept by its
/// number; K267, K271, K273, K275, K276), and in the column last pressed
/// or moved to by a key, the first where none was; from no current cell
/// every moving key makes the first row not disabled current in column 0
/// and chooses it, and Space and Control with Space choose nothing and are
/// left to what is round the table (K274 (5)). A press of the right or
/// the middle button on a cell or under the rows acts as one of the left
/// (kde-more.md K293, K300), and then goes on to what is round the table,
/// as KDE's view sends its context menu event after the right one (the
/// middle one's going on: not measured; a press of another button outside
/// the table takes no focus away from it: not measured).
/// While the table
/// holds the focus it is asked `list.item_focus` as a
/// table, with its highlight's flags and `FOCUSED`, `FOCUS_VISIBLE` too
/// where a key gave the focus, and the fill and line it states are drawn
/// over the cell's highlight and content in the cell's box without its grid
/// lines, inset by the part's margin and rounded by its corners where
/// stated.
///
/// Those are the keys and presses of `list.interaction` `QtItemView`. Under
/// `GtkListBox`, `NsTableView` and `WinUiListView` a table choosing rows has a
/// [`super::List`]'s, the letters finding a row by its first text and the
/// current cell's column kept; under `GtkListBox` it is a `GtkColumnView`'s
/// (gnome-rows.md GN-89.2 to GN-89.9), which has the keys and presses of a
/// list of several rows ([`super::List::selection`]), where one row can be
/// chosen Space and Ctrl+Space choosing it; one selecting columns or nothing
/// binds no key, which no source reads.
pub struct Table<'a, Message, Renderer> {
    columns: Vec<Column<'a, Message, Renderer>>,
    rows: Vec<Vec<Element<'a, Message, Theme, Renderer>>>,
    selected: Option<usize>,
    on_select: Box<dyn Fn(usize) -> Message + 'a>,
    on_deselect: Option<Box<dyn Fn() -> Message + 'a>>,
    on_sort: Option<Box<dyn Fn(usize) -> Message + 'a>>,
    mode: Mode<'a, Message>,
    grid: Option<bool>,
    stripes: Option<bool>,
    stretch_last: bool,
    height: Length,
    id: Option<widget::Id>,
    look: Arc<TableLook>,
    scroll: [ScrollLook; 2],
    disabled: (Arc<TableLook>, ScrollLook),
    enabled: bool,
    disabled_rows: Vec<usize>,
    row_keys: Option<Vec<u64>>,
}

impl<'a, Message, Renderer> Table<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + text::Renderer + 'a,
{
    /// The table of the theme `r` of `columns` over `rows` of cells, each
    /// row's cells past the last column left out; the row at `selected`
    /// chosen; `on_select` makes the message that chooses a row.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the frame, a header, a row
    /// or the scroll bar in a form iced cannot draw, or which way the sort
    /// arrow points and not its shape or its size.
    pub fn new(
        r: &ResolvedTheme,
        columns: Vec<Column<'a, Message, Renderer>>,
        rows: Vec<Vec<Element<'a, Message, Theme, Renderer>>>,
        selected: Option<usize>,
        on_select: impl Fn(usize) -> Message + 'a,
    ) -> Mapped<Self> {
        let count = columns.len();
        let rows = rows
            .into_iter()
            .map(|row| row.into_iter().take(count).collect())
            .collect();
        Ok(Self {
            columns,
            rows,
            selected,
            on_select: Box::new(on_select),
            on_deselect: None,
            on_sort: None,
            mode: Mode::One,
            grid: None,
            stripes: None,
            stretch_last: false,
            height: Length::Shrink,
            id: None,
            look: Arc::new(table_look(r, true)?),
            scroll: scroll_looks(r)?,
            disabled: (
                Arc::new(table_look(r, false)?),
                scroll_look(r, DISABLED_VIEW)?,
            ),
            enabled: true,
            disabled_rows: Vec::new(),
            row_keys: None,
        })
    }

    /// The rows at `rows` disabled, as rows whose items lack Qt's
    /// `ItemIsEnabled` flag. Each cell of one has its row's part, highlight
    /// and label asked with `DISABLED` too, never with `SELECTED`, with
    /// `HOVER` on the cell under the pointer alone where the theme states
    /// `list.interaction` `QtItemView`, else with none; the grid round it is
    /// the table's, the frame and the headers asked as the table is
    /// (kde-more.md K275 (1): KDE's disabled row keeps the view's ground,
    /// with no line, its text in the disabled colour, grey on the hovered
    /// cell, never drawn selected). A press on one chooses nothing and makes
    /// no cell current: it gives the table the focus, and the current cell
    /// stays as it was (K274 (6), K276 (3)). Up and Down pass over its row;
    /// Page Up, Page Down and Control with Home or End, where their row is
    /// disabled, go to the nearest row not disabled from there back toward
    /// the current row (K275 (2)); Tab and Shift+Tab pass over its cells
    /// (K277), and where they wrap from the last cell to (0, 0), or back,
    /// and that cell's row is disabled they are left to what is round the
    /// table, the current cell and the choice kept (K275 (2), K277; K291:
    /// past several disabled rows together, and Shift+Tab from (0, 0) with
    /// row 11 alone or rows 10 and 11 disabled). The focus with no cell current makes the first row not
    /// disabled current in its column 0, unselected (K275 (2): KDE's table
    /// makes none current there, which leaves its keys no row, a defect not
    /// copied; KDE's list makes its first enabled row current). A current
    /// row disabled later stays current, its cell ringed while the table
    /// holds the focus by `list.item_focus` asked with `DISABLED` too, and
    /// Space and Control with Space on it choose nothing (K275 (5)); Up,
    /// Down and Tab go on from it, and Left, Right, Home and End do nothing
    /// (K275 (5), K277; K292: Up to the nearest enabled row above). A
    /// control in it takes no press,
    /// no key and no focus, and
    /// one that held the focus loses it. An index past the last row is left
    /// out.
    #[must_use]
    pub fn disabled_rows(mut self, rows: impl IntoIterator<Item = usize>) -> Self {
        self.disabled_rows.extend(rows);
        self
    }

    /// The rows' keys, one a row in the rows' order, which tell the table
    /// that rows were added, removed or reordered: where there is one for
    /// every row and no two are equal, the table finds its current row again
    /// by its key when its rows change, as a KDE table's current cell moves
    /// with its row where rows are added or removed before it and stays
    /// where they are added or removed after it (kde-more.md K275 (7)), and
    /// follows its row through a sort or a move, its choice kept and nothing
    /// scrolled (K289). Where the
    /// current cell's own row is gone and other rows are kept, the first row
    /// not disabled after it, else, where no row follows, the new last row,
    /// is made current, in the same column, and, where the application
    /// names no chosen row, chosen, and the view scrolls the least that
    /// shows wholly the place that row itself held before the removal (the
    /// first row after the removed rows, or the row before them where none
    /// follows), none where that place is wholly in view, then as far as the
    /// rows left allow, as KDE's views do (K275 (7), K285, K297, K298,
    /// K354). The new current row then stands as many rows above that place
    /// as were removed before it: it can lie out of view above, by one row
    /// for one removed above the view, by n for n, and also where the
    /// current row lay below the view and at least as many rows were
    /// removed before it as the view shows whole (where every row after it
    /// is disabled, the nearest enabled row before it, K777); in a disabled
    /// table too (K288); where
    /// none
    /// of the rows is kept, none is current until a key (K273 (5)), and the
    /// column of the cell next made current is the first. Without a key for
    /// every row, or where two rows have one key, the current row keeps its
    /// number.
    #[must_use]
    pub fn row_keys<K: Hash>(mut self, keys: impl IntoIterator<Item = K>) -> Self {
        self.row_keys = Some(keys.into_iter().map(|key| key_of(&key)).collect());
        self
    }

    /// Whether the table takes the pointer and the keys. A disabled one asks
    /// each part it draws, the frame, the headers with their titles, lines
    /// and sort arrows, the rows, their highlights and labels and the scroll
    /// bars, with `DISABLED` too, its chosen row with `SELECTED` as ever and
    /// what is under the pointer with `HOVER` only where the theme says it
    /// behaves as Qt's (`list.interaction` `QtItemView`, the handles by
    /// `scrollbar.interaction`: kde-breeze), and draws its
    /// grid in `list.grid_color_disabled` where stated; it chooses nothing,
    /// sorts nothing, does not scroll and is no Tab stop, nor is a control
    /// in it, also where its current row is removed ([`Table::row_keys`];
    /// not measured).
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The message a click on column `i`'s header sends, pressed and
    /// released on it.
    #[must_use]
    pub fn on_sort(mut self, on_sort: impl Fn(usize) -> Message + 'a) -> Self {
        self.on_sort = Some(Box::new(on_sort));
        self
    }

    /// Whether the grid is shown, every line of it or none, in place of the
    /// theme's.
    #[must_use]
    pub fn grid(mut self, shown: bool) -> Self {
        self.grid = Some(shown);
        self
    }

    /// Whether rows alternate, in place of the theme's.
    #[must_use]
    pub fn stripes(mut self, striped: bool) -> Self {
        self.stripes = Some(striped);
        self
    }

    /// Whether the last column takes the width the columns leave free of
    /// the view where none is `Fill` or `FillPortion`, as a `QTreeView`'s
    /// header stretches its last section. By default it does not, as a
    /// `QTableView`'s header and iced's own table do not: the columns then
    /// end before a view wider than they are, and the header's row beyond
    /// them is `list.header_rest`.
    #[must_use]
    pub fn stretch_last(mut self, stretched: bool) -> Self {
        self.stretch_last = stretched;
        self
    }

    /// The table's height: its rows' and header's by default.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// The table's id, by which iced's focus operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The message that clears the choice, which Ctrl+Space on a cell of
    /// the chosen row and Ctrl+click on one send, the cell staying current
    /// (K271, K273). Without it they leave the choice as it is.
    #[must_use]
    pub fn on_deselect(mut self, message: Message) -> Self
    where
        Message: Clone,
    {
        self.on_deselect = Some(Box::new(move || message.clone()));
        self
    }

    /// Several rows selected, those at `rows`, in place of the one chosen
    /// row of [`Table::new`]; `on_change` makes the message that hands over
    /// the rows selected after a press or a key, in order. The table keeps
    /// them as a [`super::List::selection`] does, as a KDE table under
    /// `ExtendedSelection` and `SelectRows` (kde-more.md K281, K1173; probes
    /// Q63 and Q77), the anchor and the rows a range keeps
    /// found again by their rows' keys ([`Table::row_keys`]): Shift with
    /// Left, Right, Home or End moves the current cell along its row, the
    /// selection kept, the range from the anchor to the current row;
    /// Ctrl+Shift+Home and Ctrl+Shift+End move it to the first and the last
    /// cell without extending; Tab and Shift+Tab move it as Right and Left
    /// do, in the logical order right to left too, selecting its row alone,
    /// at a row's end on to the next row's first cell and at its start back
    /// to the last cell of the row above (K1259), with Control as Control
    /// with a moving key, the selection kept, wrapping round inside the
    /// table at its ends (K1274). A plain press of the left or the middle
    /// button on a selected row keeps the selection, the row made current
    /// and the anchor, and its release on that row selects it alone (K446,
    /// K474, K1261). A press of the right button on a selected
    /// row keeps the selection, the row made current and the anchor
    /// (K1270, K1267), on another selects it alone, and with Shift or
    /// Control held moves the current row alone (K1263); the middle
    /// button acts as the left (K1261), with Shift or Control too (not
    /// measured). Where the current row is removed, the row above it is made
    /// current, unselected, and `on_change` hands over the rows then
    /// selected, the removed row dropped and the others found again by
    /// their keys, where they differ from `rows` (K1262). Each
    /// selected row's cells are drawn whole, the grid line between two
    /// selected rows kept, and every header over a selected cell (K1172).
    /// Not measured: Shift+Space and Ctrl+Shift+Space, which do nothing;
    /// Space, which keeps the anchor and the rows a Control press left; the
    /// anchor after the application changes the selection, kept; after a
    /// Shift press that selects nothing for want of a cell at the view's
    /// top left corner (K1266), no anchor set, a later range running from
    /// the pressed cell's row.
    /// Under `list.interaction` other than `QtItemView` a press and a key
    /// select as [`super::List::selection`] has them.
    #[must_use]
    pub fn selection(
        mut self,
        rows: impl IntoIterator<Item = usize>,
        on_change: impl Fn(Vec<usize>) -> Message + 'a,
    ) -> Self {
        self.mode = Mode::Rows(Selection::new(rows, on_change));
        self
    }

    /// Columns selected in place of rows, those at `columns`, at most one
    /// where not `several`; `on_change` makes the message that hands over
    /// the columns selected after a press or a key, in order. Under Qt's
    /// item view model (`list.interaction` `QtItemView`) the table is a
    /// row-selecting one with rows and columns traded, as a KDE table under
    /// `SelectColumns` (kde-more.md K1182, K1183, probe Q65; K1258,
    /// K1259, K1264, K1265, probe Q77): a press, and
    /// a key that moves the current cell, Tab and Shift+Tab as Right and
    /// Left, select its column alone, Up, Down and the page keys keeping
    /// it; a press on a header makes row 0's cell in that column current,
    /// from another current cell too and where row 0 is disabled, whose
    /// cell is then not drawn selected. Selecting several columns, as
    /// `ExtendedSelection`: Shift with a key, a press or a header press
    /// selects the columns from the anchor's to the current one (K1258
    /// measured Shift with the arrows; with Home, End and the page keys not
    /// measured); a plain press on a selected column keeps the selection
    /// until its release on that column selects it alone, as on rows (not
    /// measured for columns); Control
    /// with a key moves the current cell alone; Control with a press or a
    /// header press, and Control with Space, turn the column over; Space
    /// adds the current column; Ctrl+A selects every column, the current
    /// cell kept. Selecting one at most (K1182), a press or a key moving
    /// with Control onto the selected column turns it off, onto another
    /// selects that alone, a header press selects its column alone, a right
    /// press, with Shift or Control too, selects its column alone
    /// (K1276), Space selects the current column alone and Control with
    /// Space turns it over, keeping other columns the application names
    /// (K1273); there Shift with a key or a left press is not counted and
    /// Ctrl+A does nothing (not measured). Selecting several, a right press
    /// keeps a selection it lands in, else selects its column alone, and
    /// with Shift or Control moves the current cell alone (K1276). The
    /// headers have no resize handle, so KDE's press on one, which changes
    /// nothing (K1277, K1279), does not arise. A selected
    /// column's cells are drawn selected, but a disabled row's, and its
    /// header over a selected cell, the others not (K1182). Where the
    /// current row is removed, the next row is made current, as with one
    /// chosen row, the columns' selection kept and no message sent (not
    /// measured).
    #[must_use]
    pub fn column_selection(
        mut self,
        columns: impl IntoIterator<Item = usize>,
        several: bool,
        on_change: impl Fn(Vec<usize>) -> Message + 'a,
    ) -> Self {
        self.mode = Mode::Columns(Selection::new(columns, on_change), !several);
        self
    }

    /// Nothing selected, ever, in place of the one chosen row of
    /// [`Table::new`], as a KDE table under `NoSelection` (kde-more.md
    /// K1184; probe Q65): no cell and no header is drawn selected;
    /// the current cell moves as in a table choosing rows, by presses and
    /// keys, and under Qt's item view model a press on a header makes row
    /// 0's cell in that column current, with Shift or Control held too
    /// (K1264); while the table holds
    /// the focus, the current cell is ringed by `list.item_focus`, as an
    /// unselected one always is (K267). Where the current row is removed,
    /// the next row is made current, as with one chosen row (not measured).
    #[must_use]
    pub fn no_selection(mut self) -> Self {
        self.mode = Mode::Nothing;
        self
    }
}

/// What the table's panel and its body share.
#[derive(Default)]
struct Shared {
    /// Whether the table takes the pointer and the keys.
    enabled: bool,
    /// Whether the table holds the focus, which the cells' view state and
    /// the bars follow.
    focused: Rc<Cell<bool>>,
    /// Whether the last press fell on a cell or on a bar.
    hit: Rc<Cell<bool>>,
    /// Each column's width as its cells want it, the body's last layout's.
    natural: Cell<Vec<f32>>,
    /// Each column's width as laid out; empty while the panel measures.
    widths: Cell<Vec<f32>>,
    /// From right to left, the view's width the columns leave free, by
    /// which they stand from its left edge; else none.
    lead: Cell<f32>,
    /// The frame's inside in the window at the last draw, where the cells'
    /// corners round.
    frame: Rc<Cell<Rectangle>>,
    /// The cells' scroll translation at the last draw.
    scrolled: Cell<Vector>,
    /// The row and the column of the cell the last press fell on, which the
    /// panel takes as the current cell.
    pressed_cell: Cell<Option<(usize, usize)>>,
    /// The enabled cell the last release of a press on a cell fell on, where
    /// it is of the row or the column that press selects ([`Mode::joins`]).
    released_cell: Cell<Option<(usize, usize)>>,
    /// The cell a press now gives the focus, choosing nothing: a right press
    /// ([`Rule::right_press_focuses`]), or one whose release chooses its row
    /// ([`Rule::press_makes_current`]).
    focused_cell: Cell<Option<(usize, usize)>>,
    /// The press a second one makes a double click with now
    /// ([`Current::double_candidate`]).
    double: Cell<Option<Candidate>>,
    /// Whether the last press made a double click, on no cell then.
    doubled: Cell<bool>,
    /// The current cell's row and column while the table holds the focus at
    /// the last draw, with whether a key gave it.
    current: Cell<Option<(usize, usize, bool)>>,
    /// The keyboard's modifiers, as the panel's [`State`] keeps them.
    modifiers: Cell<keyboard::Modifiers>,
    /// Which rows are disabled, a flag a row.
    disabled: Vec<bool>,
    /// The rows' keys, where there is one for every row and no two are
    /// equal.
    keys: Option<Vec<u64>>,
}

/// A copy of the list `cell` holds.
fn read(cell: &Cell<Vec<f32>>) -> Vec<f32> {
    let held = cell.take();
    let copy = held.clone();
    cell.set(held);
    copy
}

/// The columns' widths: a `Fixed` column's own, every other's `natural`
/// rounded up to a whole logical pixel, as Qt's sections are whole; then
/// the width they leave free of `view` shared by the `Fill` and
/// `FillPortion` columns by their portions, else given to the last where
/// `stretch_last`, else left free; each column's edges rounded to whole
/// logical pixels, so that the grid's lines stay sharp, but the last edge
/// of columns that were given the free width, which ends at the view.
fn widths(lengths: &[Length], natural: &[f32], view: f32, stretch_last: bool) -> Vec<f32> {
    let mut widths: Vec<f32> = lengths
        .iter()
        .zip(natural)
        .map(|(length, natural)| match length {
            Length::Fixed(width) => *width,
            _ => natural.ceil(),
        })
        .collect();
    let free = view - widths.iter().sum::<f32>();
    let portions: Vec<f32> = lengths
        .iter()
        .map(|length| f32::from(length.fill_factor()))
        .collect();
    let total: f32 = portions.iter().sum();
    let filled = total > 0.0 || stretch_last;
    if free > 0.0 {
        if total > 0.0 {
            for (width, portion) in widths.iter_mut().zip(portions) {
                *width += free * portion / total;
            }
        } else if stretch_last && let Some(last) = widths.last_mut() {
            *last += free;
        }
    }
    let mut edge = 0.0_f32;
    let mut sum = 0.0_f32;
    for width in &mut widths {
        sum += *width;
        let next = sum.round();
        *width = next - edge;
        edge = next;
    }
    // Columns that fit and were given the free width end at the view's
    // edge, which may lie inside a pixel, as do others rounded past it:
    // past it they would overflow it and call for a bar.
    if free >= 0.0
        && (filled || edge > view)
        && let Some(last) = widths.last_mut()
    {
        *last += view - edge;
    }
    widths
}

/// Reads the translation of the first scrollable it meets.
struct Seen {
    translation: Option<Vector>,
}

impl Operation for Seen {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if self.translation.is_none() {
            operate(self);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&widget::Id>,
        _bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrolled,
    ) {
        if self.translation.is_none() {
            self.translation = Some(translation);
        }
    }
}

impl<'a, Message, Renderer> From<Table<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + text::Renderer + 'a,
{
    fn from(table: Table<'a, Message, Renderer>) -> Self {
        let Table {
            columns,
            rows,
            selected,
            on_select,
            on_deselect,
            on_sort,
            mode,
            grid,
            stripes,
            stretch_last,
            height,
            id,
            look,
            scroll: [focused, unfocused],
            disabled,
            enabled,
            disabled_rows,
            row_keys,
        } = table;
        let off = Arc::clone(&disabled.0);
        let (look, scroll, unfocused) = if enabled {
            (look, focused, Some(unfocused))
        } else {
            let (look, scroll) = disabled;
            (look, scroll, None)
        };
        let mut flags = vec![false; rows.len()];
        for row in disabled_rows {
            if let Some(flag) = flags.get_mut(row) {
                *flag = true;
            }
        }
        let count = rows.len();
        let keys = row_keys
            .filter(|keys| keys.len() == count)
            .and_then(distinct);
        // A disabled row named as chosen is not drawn chosen (K275 (1)).
        let chosen: Vec<bool> = (0..columns.len())
            .map(|i| header_selected(&mode, selected, i, (count, &flags)))
            .collect();
        let shared = Rc::new(Shared {
            enabled,
            disabled: flags,
            keys,
            ..Shared::default()
        });
        let on_select: Rc<dyn Fn(usize) -> Message + 'a> = Rc::from(on_select);
        let on_deselect: Option<Rc<dyn Fn() -> Message + 'a>> = on_deselect.map(Rc::from);
        let mut headers = Vec::with_capacity(columns.len());
        let mut lengths = Vec::with_capacity(columns.len());
        let mut sorts = Vec::with_capacity(columns.len());
        for (i, column) in columns.into_iter().enumerate() {
            headers.push(
                match column.selected.filter(|_| chosen.get(i) == Some(&true)) {
                    Some(header) => header,
                    None => column.header,
                },
            );
            lengths.push(column.width);
            sorts.push(column.sort);
        }
        let grid = match grid {
            Some(true) => Grid::whole(look.grid_width),
            Some(false) => Grid::default(),
            None => look.grid,
        };
        let body = Body {
            rows,
            columns: headers.len(),
            selected,
            on_select: Rc::clone(&on_select),
            on_deselect: on_deselect.clone(),
            mode: mode.clone(),
            grid,
            stripes: stripes.unwrap_or(look.stripes),
            look: Arc::clone(&look),
            off,
            shared: Rc::clone(&shared),
        };
        let tall = if height == Length::Shrink {
            Length::Shrink
        } else {
            Length::Fill
        };
        let area = scroll_with(scroll, Scroll::Both, Element::new(body))
            .width(Length::Fill)
            .height(tall);
        // A press on the bars gives the view the focus as Qt's (K212) under
        // Qt's item view model alone; else iced's `Scrollable`'s, none.
        let area = if look.qt {
            area.telling_presses(Rc::clone(&shared.hit))
        } else {
            area
        };
        let mut area = area.framed(Rc::clone(&shared.frame), look.inner_radius);
        if let Some(unfocused) = unfocused {
            area = area.following(unfocused, Rc::clone(&shared.focused));
        }
        // From right to left the first column stands at the right end.
        let area = if look.rtl {
            area.anchored_right()
        } else {
            area
        };
        Element::new(Panel {
            headers,
            lengths,
            sorts,
            area: area.into(),
            count,
            selected,
            on_select,
            on_deselect,
            on_sort: on_sort.map(Rc::from),
            mode,
            stretch_last,
            height,
            id,
            look,
            shared,
            grid,
        })
    }
}

/// The table as drawn: the frame, the headers, their focus and keys, round
/// the scroll area of its [`Body`].
struct Panel<'a, Message, Renderer> {
    headers: Vec<Element<'a, Message, Theme, Renderer>>,
    lengths: Vec<Length>,
    sorts: Vec<Option<Sort>>,
    area: Element<'a, Message, Theme, Renderer>,
    count: usize,
    selected: Option<usize>,
    on_select: Rc<dyn Fn(usize) -> Message + 'a>,
    on_deselect: Option<Rc<dyn Fn() -> Message + 'a>>,
    on_sort: Option<Rc<dyn Fn(usize) -> Message + 'a>>,
    /// What the table selects.
    mode: Mode<'a, Message>,
    /// Whether the last column takes the width the others leave.
    stretch_last: bool,
    height: Length,
    id: Option<widget::Id>,
    look: Arc<TableLook>,
    shared: Rc<Shared>,
    /// The grid's lines drawn.
    grid: Grid,
}

/// The panel's own state: its focus, whether the pointer was over it at the
/// last event, the header pressed, the cells' horizontal scroll, the
/// header hovered and the one pressed at the last redraw, the frame's
/// fades and each header's, the current row, the current cell's column,
/// the keyboard's modifiers as the last change of them left them, and the
/// anchor of several selected rows or columns, kept here, as the
/// [`Shared`] is new at each `view`.
struct State {
    focus: Focus,
    over: bool,
    pressed: Option<usize>,
    scrolled: f32,
    shown: Option<(Option<usize>, Option<usize>)>,
    frame: PartFade,
    headers: Vec<Fades>,
    /// The headers' ways by their transition.
    header_ways: PartFades,
    current: Current,
    led: Led,
    column: usize,
    modifiers: keyboard::Modifiers,
    anchor: Anchor,
    /// Whether the last press was a plain one on one of several selected
    /// rows or columns, which its release on that one selects alone
    /// ([`leaves_to_release`]).
    deferred: bool,
    /// The row the rows' ring lay round at the last frame, with its key
    /// where the rows have keys ([`RowRing::row`]).
    ringed: Option<(usize, Option<u64>)>,
}

impl State {
    /// The pointer's index into [`HEADER_POINTER`] on header `i`, the
    /// pointer over header `hovered`.
    fn header_pointer(&self, i: usize, hovered: Option<usize>) -> usize {
        if self.pressed == Some(i) && hovered == Some(i) {
            2
        } else if hovered == Some(i) && self.pressed.is_none() {
            1
        } else {
            0
        }
    }
}

/// The body's layout inside the panel's `layout`: the scroll area's
/// content, after the header sections.
pub(crate) fn body(layout: Layout<'_>) -> Option<Layout<'_>> {
    layout
        .children()
        .last()?
        .children()
        .next()?
        .children()
        .next()
}

/// The row of the cell at the view's top left corner in the panel's
/// `layout`, scrolled by `scrolled`: the first row whose bottom lies below
/// the view's top, where a cell of it reaches the view's left edge; none
/// where none does, as right to left with columns narrower than the view
/// (K1266).
fn top_row(layout: Layout<'_>, scrolled: Vector) -> Option<usize> {
    let view = view_of(layout)?;
    let (at, row) = body(layout)?
        .children()
        .enumerate()
        .find(|(_, row)| row.bounds().y + row.bounds().height - scrolled.y > view.y)?;
    let reaches = row
        .children()
        .any(|cell| cell.bounds().x - scrolled.x <= view.x);
    reaches.then_some(at)
}

/// The view of the scroll area inside the panel's `layout`.
fn view_of(layout: Layout<'_>) -> Option<Rectangle> {
    layout
        .children()
        .last()?
        .children()
        .next()
        .map(|view| view.bounds())
}

/// What a key does to a table's current cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// The key is not the table's.
    Pass,
    /// The key is the table's but leaves the current cell as it is.
    Stay,
    /// The cell, row and column, made current, its row chosen.
    To(usize, usize),
    /// The current row's choice toggled, the cell staying current.
    Toggle,
}

/// Whether `event` is a press of Tab, repeats too, with Control or without,
/// with Shift (`true`) or without; none with Alt or the logo key.
fn tab_key(event: &Event) -> Option<bool> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Tab),
            modifiers,
            ..
        }) if !modifiers.alt() && !modifiers.logo() => Some(modifiers.shift()),
        _ => None,
    }
}

/// The cell after `(row, column)` along the rows of a table of `count` rows
/// whose last column is `last`, or before it where `back`: the next column,
/// else the next row's first, else the first cell (`QTableView`'s Tab,
/// K271 (5): (1, 2) to (2, 0), the last cell to (0, 0)); back, the column
/// before, else the row above's last, else the last cell.
fn tab_cell(
    (row, column): (usize, usize),
    last: usize,
    count: usize,
    back: bool,
) -> (usize, usize) {
    let last_row = count.saturating_sub(1);
    if back {
        match (column.checked_sub(1), row.checked_sub(1)) {
            (Some(before), _) => (row, before.min(last)),
            (None, Some(above)) => (above, last),
            (None, None) => (last_row, last),
        }
    } else if column < last {
        (row, column.saturating_add(1))
    } else if row < last_row {
        (row.saturating_add(1), 0)
    } else {
        (0, 0)
    }
}

/// Whether `event` is a key's press with Control held.
fn held_control(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed { modifiers, .. }) if modifiers.control()
    )
}

/// Whether `event` is a press of Right (`true`) or Left (`false`), repeats
/// too.
fn side_key(event: &Event) -> Option<bool> {
    use iced_core::keyboard::{self, key::Named};
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(Named::ArrowRight),
            ..
        }) => Some(true),
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(Named::ArrowLeft),
            ..
        }) => Some(false),
        _ => None,
    }
}

impl<Message, Renderer> Panel<'_, Message, Renderer> {
    /// The room of the headers in `layout`: the view's width, the headers'
    /// height, at the frame's inside.
    fn strip(&self, layout: Layout<'_>) -> Option<Rectangle> {
        let first = layout.children().next()?.bounds();
        let view = view_of(layout)?;
        Some(Rectangle::new(
            Point::new(view.x, first.y),
            Size::new(view.width, first.height),
        ))
    }

    /// The headers' row beyond the last section in `layout`, in the
    /// headers' own coordinates, where the sections end before `view`, the
    /// strip moved by the cells' scroll, does: at the right of the last
    /// section, from right to left at its left.
    fn rest(&self, layout: Layout<'_>, view: Rectangle) -> Option<Rectangle> {
        let sections: Vec<Rectangle> = layout
            .children()
            .take(self.headers.len())
            .map(|section| section.bounds())
            .collect();
        let first = sections.first()?;
        let start = sections.iter().map(|s| s.x).fold(f32::INFINITY, f32::min);
        let end = sections
            .iter()
            .map(|s| s.x + s.width)
            .fold(f32::NEG_INFINITY, f32::max);
        let (x, right) = if self.look.rtl {
            (view.x, start)
        } else {
            (end, view.x + view.width)
        };
        (right > x)
            .then(|| Rectangle::new(Point::new(x, first.y), Size::new(right - x, first.height)))
    }

    /// The header under `cursor` in `layout`, the cells scrolled by
    /// `scrolled`.
    fn header_at(&self, layout: Layout<'_>, cursor: mouse::Cursor, scrolled: f32) -> Option<usize> {
        let strip = self.strip(layout)?;
        let point = cursor.position_over(strip)?;
        let point = Point::new(point.x + scrolled, point.y);
        layout
            .children()
            .take(self.headers.len())
            .position(|section| section.bounds().contains(point))
    }

    /// Whether column `i`'s header stands over a selected cell
    /// ([`header_selected`]).
    fn has_selection(&self, i: usize) -> bool {
        header_selected(
            &self.mode,
            self.selected,
            i,
            (self.count, &self.shared.disabled),
        )
    }

    /// The one chosen row the [`Current`] follows: none where the table
    /// selects otherwise, whose current row moves by itself.
    fn chosen(&self) -> Option<usize> {
        self.selected.filter(|_| self.mode.is_one())
    }

    /// The keys a table selecting rows has where they are not Qt's; none in
    /// one selecting columns or nothing, which no source reads.
    fn rule(&self) -> Option<Rule> {
        (self.look.rule).filter(|_| matches!(self.mode, Mode::One | Mode::Rows(_)))
    }

    /// Takes in an event's outcome: [`Current::follow`], and that of a table
    /// under a [`Rule`].
    fn follow(&self, state: &mut State, event: (bool, bool)) {
        let State {
            led,
            current,
            focus,
            ..
        } = state;
        match self.rule() {
            Some(rule) => {
                let rows = self.rows();
                let chosen = match &self.mode {
                    Mode::Rows(selection) => selection.first(rows),
                    Mode::One | Mode::Columns(..) | Mode::Nothing => self.chosen(),
                };
                let rows = (self.chosen(), chosen, rows);
                led.follow(rule, current, rows, focus, event);
            }
            None => current.follow(self.chosen(), self.rows(), focus, event),
        }
    }

    /// Takes `event`, a key's, in a table under `rule` that holds the focus,
    /// its rows lying as `laid` says ([`Led::act`]), the current cell's
    /// column kept: the row to scroll into view, with the span to show where
    /// that is not the row's own.
    fn key_by(
        &self,
        rule: Rule,
        state: &mut State,
        event: &Event,
        laid: &Laid<'_>,
        shell: &mut Shell<'_, Message>,
    ) -> Option<(usize, Option<(f32, f32)>)> {
        let from = self.current(state);
        let row = from.map(|(row, _)| row);
        let disabled = self.shared.disabled.as_slice();
        let (row, change) = match state.led.act(rule, event, row, laid, disabled) {
            Act::PassOn => return None,
            Act::Stay => {
                shell.capture_event();
                return None;
            }
            Act::Show(row) => {
                shell.capture_event();
                return Some((row, None));
            }
            Act::Rest(foot) => return Some((0, Some(laid.end(foot)))),
            Act::Every(change) => {
                let at = (from, from.unwrap_or_default());
                if let Some(message) = self.select(&mut state.anchor, |_| change, at) {
                    shell.publish(message);
                }
                shell.capture_event();
                return None;
            }
            Act::Leave(next) => {
                crate::scale::leave_focus(next);
                return None;
            }
            Act::Focus(row) => (row, None),
            Act::To(row) => (row, Some(Change::Alone)),
            Act::Select(row) => (row, Some(Change::Add)),
            Act::Toggle(row) => (row, Some(Change::Toggle)),
            Act::Range(row, keep) => (row, Some(Change::Range(keep))),
        };
        if let Some(change) = change {
            let message = if self.mode.is_one() && change == Change::Toggle {
                let on_deselect = self.on_deselect.as_deref();
                toggled(row, self.selected, &*self.on_select, on_deselect)
            } else if self.mode.is_one() {
                (self.selected != Some(row)).then(|| (self.on_select)(row))
            } else {
                let to = (row, state.column);
                self.select(&mut state.anchor, |_| change, (from, to))
            };
            if let Some(message) = message {
                shell.publish(message);
            }
        }
        state.current.set(row);
        shell.capture_event();
        Some((row, laid.span(rule, event, row)))
    }

    /// The selection of several rows or of columns changed as `change`
    /// says, the current cell moving from `from` to `to` (a press's cell, a
    /// key's target): the message handing over the items then selected,
    /// where they changed; none where the table selects its one chosen row
    /// or nothing. A change after a removal acts on the rows it hands over
    /// ([`Anchor::removed`]).
    fn select(
        &self,
        anchor: &mut Anchor,
        change: impl Fn(bool) -> Change,
        (from, to): (Option<(usize, usize)>, (usize, usize)),
    ) -> Option<Message> {
        let (selection, items, from, to, disabled) = match &self.mode {
            Mode::Rows(selection) => (
                selection,
                self.count,
                from.map(|(row, _)| row),
                to.0,
                self.shared.disabled.as_slice(),
            ),
            Mode::Columns(selection, _) => (
                selection,
                self.headers.len(),
                from.map(|(_, column)| column),
                to.1,
                [].as_slice(),
            ),
            Mode::One | Mode::Nothing => return None,
        };
        let handed = anchor.take_handed();
        let held = handed.as_ref().unwrap_or(&selection.items);
        let change = change(held.contains(&to));
        let now = anchor.apply(change, (from, to), held, items, disabled);
        selection.changed(&now)
    }

    /// Whether the item the cell `(row, column)` stands in, its row or its
    /// column as the table selects, is selected, among the rows a removal
    /// hands over where `anchor` holds them ([`Anchor::items`]); never where
    /// the table selects its one chosen row or nothing.
    fn item_selected(&self, anchor: &Anchor, (row, column): (usize, usize)) -> bool {
        match &self.mode {
            Mode::Rows(selection) => anchor.items(&selection.items).contains(&row),
            Mode::Columns(selection, _) => anchor.items(&selection.items).contains(&column),
            Mode::One | Mode::Nothing => false,
        }
    }

    /// The message handing over no row selected, where the table selects
    /// several rows and holds some selected.
    fn unselected(&self) -> Option<Message> {
        match &self.mode {
            Mode::Rows(selection) => selection.changed(&std::collections::BTreeSet::new()),
            Mode::One | Mode::Columns(..) | Mode::Nothing => None,
        }
    }

    /// The keys the anchor of several selected rows follows its rows by
    /// ([`Anchor::follow`]): the rows' keys where the table selects rows;
    /// none for columns, which the rows' changes do not move.
    fn anchor_keys(&self) -> Option<&[u64]> {
        match self.mode {
            Mode::Rows(_) => self.shared.keys.as_deref(),
            Mode::One | Mode::Columns(..) | Mode::Nothing => None,
        }
    }

    /// Whether the table selects one column at most.
    fn single(&self) -> bool {
        matches!(self.mode, Mode::Columns(_, true))
    }

    /// The current cell of the table in `state`: its row the [`Current`]
    /// one, its column the one last pressed or moved to by a key, the first
    /// where none was; none in a table of no columns.
    fn current(&self, state: &State) -> Option<(usize, usize)> {
        let last = self.headers.len().checked_sub(1)?;
        let row = if let Some(rule) = self.rule() {
            let rows = (self.chosen(), self.rows());
            (state.led).row(rule, &state.current, rows, &state.focus)?
        } else if self.look.qt || !self.mode.is_one() {
            state
                .current
                .row(self.chosen(), self.rows(), &state.focus)?
        } else {
            self.selected.filter(|row| *row < self.count)?
        };
        Some((row, state.column.min(last)))
    }

    /// [`Self::current`] of a table that holds the focus in `state`, its row
    /// and its column, and whether a key gave it: the cell whose frame is
    /// drawn.
    fn current_shown(&self, state: &State) -> Option<(usize, usize, bool)> {
        if !(state.focus.field && state.focus.window) {
            return None;
        }
        let (row, column) = self.current(state)?;
        Some((row, column, state.focus.by_key))
    }

    /// The row the rows' ring lies round in `state` ([`RowRing::row`]), with
    /// its key where the rows have keys.
    fn ringed(&self, state: &State) -> Option<(usize, Option<u64>)> {
        let ring = self.look.row_ring.as_ref()?;
        let keys = self.shared.keys.as_deref();
        let last = (state.ringed).and_then(|last| pressed_among(last, keys, self.count));
        let current = self.current(state).map(|(row, _)| row);
        let row = ring.row(&state.focus, current, last)?;
        Some((row, key_at(keys, row)))
    }

    /// What the table's [`Current`] is told of its rows.
    fn rows(&self) -> RowSet<'_> {
        RowSet {
            count: self.count,
            disabled: &self.shared.disabled,
            keys: self.shared.keys.as_deref(),
            above: matches!(self.mode, Mode::Rows(_)),
        }
    }

    /// What `event` does to the current cell, at `from` (none where a press
    /// on no cell gave the focus, or the rows were replaced): with none,
    /// every moving key makes the first row not disabled current in column
    /// 0 and chooses it, and Space and Control with Space are not the
    /// table's (K271, K274 (5)); from one, Space chooses its row (K271) and
    /// Control with Space toggles its row's choice (K271 (2), K273 (4),
    /// K274), each doing nothing in a disabled row (K275 (5)); Tab and
    /// Shift+Tab move to the next and the previous cell along the rows,
    /// wrapping round, and choose its row, with Control too (K271 (5), K274
    /// (1): Shift+Tab from (0, 0) to the last cell, Ctrl+Tab choosing),
    /// passing over a disabled row's cells (K277: Tab from (4, 2) to (6, 0)
    /// past a disabled row 5; K291: past several together), and
    /// where they wrap onto a disabled row are not the table's (K275 (2),
    /// K277: the focus leaves the table, the current cell and the choice
    /// kept);
    /// Left and Right move to the cell beside it in its row as the table
    /// stands (from right to left the table mirrored, so Left moves to the
    /// next column, K246, K273 (3), K274 (4)), staying at the row's ends
    /// (K271: Left on the first cell changes nothing) and in a disabled row
    /// (K277 (M3)), with Shift as without (not measured); the other keys
    /// as [`key_move`] says, Home and End to the row's first and last cell
    /// (K271: End stays in the row). With Control
    /// the cell reached turns its row's choice over ([`moved_to`]).
    fn key_cell(&self, event: &Event, from: Option<(usize, usize)>, layout: Layout<'_>) -> Step {
        use iced_core::keyboard::key::Named;
        let Some(last_column) = self.headers.len().checked_sub(1) else {
            return Step::Pass;
        };
        if !self.look.qt {
            return Step::Pass;
        }
        let tab = tab_key(event);
        let moving = side_key(event).is_some() || view_key(event).is_some() || tab.is_some();
        let disabled = &self.shared.disabled;
        let Some((row, column)) = from else {
            return match self.rows().first() {
                Some(first) if moving => Step::To(first, 0),
                _ => Step::Pass,
            };
        };
        let off = is_disabled(disabled, row);
        if is_space(event) {
            return if off {
                Step::Stay
            } else {
                Step::To(row, column)
            };
        }
        if is_control_space(event) {
            return if off { Step::Stay } else { Step::Toggle };
        }
        if let Some(back) = tab {
            // Past a disabled row's cells; a wrap that lands on a disabled
            // row leaves the key to what is round the table (K277).
            let mut cell = (row, column);
            for _ in 0..=self.count {
                let next = tab_cell(cell, last_column, self.count, back);
                if !is_disabled(disabled, next.0) {
                    return Step::To(next.0, next.1);
                }
                let wrapped = if back {
                    next.0 > cell.0
                } else {
                    next.0 < cell.0
                };
                if wrapped {
                    return Step::Pass;
                }
                cell = (next.0, if back { 0 } else { last_column });
            }
            return Step::Pass;
        }
        if let Some(right) = side_key(event) {
            let next = if right == self.look.rtl {
                column.checked_sub(1)
            } else {
                column.checked_add(1).filter(|next| *next <= last_column)
            };
            return match next {
                Some(next) if !off => Step::To(row, next),
                _ => Step::Stay,
            };
        }
        let Some(named) = view_key(event) else {
            return Step::Pass;
        };
        let to_column = match named.0 {
            Named::Home => 0,
            Named::End => last_column,
            _ => column,
        };
        let page = view_of(layout).map(|view| view.height);
        let rows: Vec<Rectangle> = body(layout)
            .map(|rows| rows.children().map(|row| row.bounds()).collect())
            .unwrap_or_default();
        let grid = self.grid.foot.unwrap_or_default();
        let moved = to_column != column;
        match key_move(
            named,
            Keys::Table,
            Some(row),
            (&rows, page, grid),
            disabled,
            moved,
        ) {
            Move::To(next) => Step::To(next, to_column),
            Move::Stay => Step::Stay,
            Move::Pass => Step::Pass,
        }
    }
}

impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer> for Panel<'_, Message, Renderer>
where
    Renderer: svg::Renderer + text::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focus: Focus::default(),
            over: false,
            pressed: None,
            scrolled: 0.0,
            shown: None,
            frame: PartFade::default(),
            headers: Vec::new(),
            header_ways: PartFades::default(),
            current: Current::default(),
            led: Led::default(),
            column: 0,
            modifiers: keyboard::Modifiers::default(),
            anchor: Anchor::default(),
            deferred: false,
            ringed: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.headers
            .iter()
            .chain(std::iter::once(&self.area))
            .map(Tree::new)
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let children: Vec<&Element<'_, Message, Theme, Renderer>> = self
            .headers
            .iter()
            .chain(std::iter::once(&self.area))
            .collect();
        tree.diff_children(&children);
        let count = self.headers.len();
        if let Some(state) = state_mut::<State>(tree) {
            state.pressed = state.pressed.filter(|i| *i < count);
            state.shown = None;
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, self.height)
    }

    /// One node per header section, the title's node inside it, then the
    /// scroll area of the cells below them; the columns' widths measured
    /// once with the cells' own and then laid out.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let look = Arc::clone(&self.look);
        let [top, right, bottom, left] = off_the_line(look.inset, look.frame.rest().line_sides());
        let limits = limits.width(Length::Fill).height(self.height);
        let count = self.headers.len();
        let split = count.min(tree.children.len());
        let (header_trees, rest) = tree.children.split_at_mut(split);
        let Some(area_tree) = rest.first_mut() else {
            return layout::Node::new(limits.resolve(Length::Fill, self.height, Size::ZERO));
        };
        let hp = look.header_padding;
        let free = layout::Limits::new(Size::ZERO, Size::INFINITE);
        let arrow_size = match &look.arrows {
            Some(arrows) => arrows.ascending.size,
            None => look.own_arrow.unwrap_or(renderer.default_size().0),
        };
        let arrow_room = |sort: Option<Sort>| match sort {
            Some(_) => arrow_size + look.arrow_gap,
            None => 0.0,
        };
        let titles: Vec<layout::Node> = self
            .headers
            .iter_mut()
            .zip(header_trees.iter_mut())
            .map(|(header, child)| header.as_widget_mut().layout(child, renderer, &free))
            .collect();
        // `QHeaderView` keeps the sort indicator's room in every section's
        // hint while it shows the indicator (`AliasedClipped`, K1117), and a
        // sortable view shows it before any sort (measured for the Q56 rows:
        // `setSortingEnabled(true)` shows it, on section 0): here where the
        // table sorts (`on_sort`) or a column is sorted; the room is the
        // same for either direction. A section sized to its contents is
        // never narrower than the header's least section size, where the
        // theme states it (K1117, K1146). Elsewhere a table that sorts keeps
        // it on every column too, so that no column moves at a sort.
        let indicator = (self.sorts.iter())
            .find_map(|sort| *sort)
            .filter(|_| look.qt_lines)
            .or_else(|| self.on_sort.as_ref().map(|_| Sort::Ascending));
        let wanted: Vec<f32> = titles
            .iter()
            .zip(&self.sorts)
            .map(|(title, sort)| {
                let hint = hp.x() + title.size().width + arrow_room(sort.or(indicator));
                look.min_section.map_or(hint, |least| least.max(hint))
            })
            .collect();
        let title_height = titles
            .iter()
            .map(|title| title.size().height)
            .fold(0.0, f32::max);
        let content = title_height + hp.y();
        let header_height = if count == 0 {
            0.0
        } else {
            look.min_header.map_or(content, |least| least.max(content))
        };
        let inner = limits.shrink(Size::new(left + right, top + bottom + header_height));
        self.shared.widths.set(Vec::new());
        self.shared.lead.set(0.0);
        let measured = self
            .area
            .as_widget_mut()
            .layout(area_tree, renderer, &inner);
        let view = measured
            .children()
            .first()
            .map_or(measured.size().width, |view| view.size().width);
        let cells = self.shared.natural.take();
        let natural: Vec<f32> = wanted
            .iter()
            .enumerate()
            .map(|(i, header)| header.max(cells.get(i).copied().unwrap_or_default()))
            .collect();
        let widths = widths(&self.lengths, &natural, view, self.stretch_last);
        let total: f32 = widths.iter().sum();
        // From right to left the first column stands at the view's right
        // edge, the width left free at its left (K256).
        let lead = if look.rtl {
            (view - total).max(0.0)
        } else {
            0.0
        };
        self.shared.widths.set(widths.clone());
        self.shared.lead.set(lead);
        let area = self
            .area
            .as_widget_mut()
            .layout(area_tree, renderer, &inner);
        // The headers stand over the cells, which a bar at the left moves.
        let Some(view) = area.children().first().map(layout::Node::bounds) else {
            return layout::Node::new(limits.resolve(Length::Fill, self.height, Size::ZERO));
        };
        let mut nodes = Vec::with_capacity(count.saturating_add(1));
        let mut x = 0.0;
        for (((header, child), width), sort) in self
            .headers
            .iter_mut()
            .zip(header_trees.iter_mut())
            .zip(&widths)
            .zip(&self.sorts)
        {
            let room = (width - hp.x() - arrow_room(*sort)).max(0.0);
            let title = header.as_widget_mut().layout(
                child,
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(room, f32::INFINITY)),
            );
            let size = title.size();
            let start = match look.align {
                Some(TitleAlign::Center) => hp.left + (room - size.width) / 2.0,
                Some(TitleAlign::End) => hp.left + room - size.width,
                _ => hp.left,
            };
            let start = if look.rtl {
                width - start - size.width
            } else {
                start
            };
            let y = hp.top + (header_height - hp.y() - size.height) / 2.0;
            let at = if look.rtl {
                lead + total - x - width
            } else {
                x
            };
            nodes.push(
                layout::Node::with_children(
                    Size::new(*width, header_height),
                    vec![title.move_to(Point::new(start, y))],
                )
                .move_to(Point::new(left + view.x + at, top)),
            );
            x += width;
        }
        let size = limits.resolve(
            Length::Fill,
            self.height,
            Size::new(
                total + left + right,
                area.size().height + header_height + top + bottom,
            ),
        );
        nodes.push(area.move_to(Point::new(left, top + header_height)));
        layout::Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.shared.enabled
            && let Some(state) = state_mut::<State>(tree)
        {
            operation.focusable(self.id.as_ref(), layout.bounds(), &mut state.focus);
            self.follow(state, (false, false));
            state.anchor.follow(self.anchor_keys());
            if state.current.is_none() {
                state.column = 0;
            }
        }
        operation.container(self.id.as_ref(), layout.bounds());
        let count = self.headers.len();
        if let Some(child) = tree.children.get_mut(count) {
            let _ = take_operated(child);
        }
        operation.traverse(&mut |operation| {
            let mut operate = |operation: &mut dyn Operation| {
                let split = count.min(tree.children.len());
                let (titles, rest) = tree.children.split_at_mut(split);
                for ((header, child), node) in self
                    .headers
                    .iter_mut()
                    .zip(titles.iter_mut())
                    .zip(layout.children())
                {
                    if let Some(title) = node.children().next() {
                        header
                            .as_widget_mut()
                            .operate(child, title, renderer, operation);
                    }
                }
                if let (Some(child), Some(area)) = (rest.first_mut(), layout.children().last()) {
                    self.area
                        .as_widget_mut()
                        .operate(child, area, renderer, operation);
                }
            };
            if self.shared.enabled {
                operate(operation);
            } else {
                operate_disabled(operation, operate);
            }
        });
        // The application's scroll ends a wait (K362); a change of the
        // rows, which holds the view to them, does not.
        if tree.children.get_mut(count).is_some_and(take_operated)
            && let Some(state) = state_mut::<State>(tree)
        {
            state.current.unwait();
        }
        self.read_scroll(tree, layout, renderer);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        crate::scale::menu_key_settle(event);
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        let before = state.focus;
        let stays = view_stays(self.look.ring, self.look.row_ring.as_ref());
        state.focus.see(event, &stays, shell);
        state.led.see(event);
        match event {
            Event::Window(window::Event::Focused) => state.focus.window = true,
            Event::Window(window::Event::Unfocused) => state.focus.window = false,
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            _ => {}
        }
        if !self.shared.enabled {
            state.focus.unfocus();
            state.pressed = None;
            if !reaches_disabled(event) {
                return;
            }
            if let Event::Window(window::Event::RedrawRequested(_)) = event {
                unfocus_disabled(|operation| {
                    crate::scale::operate_on(self, tree, layout, renderer, operation);
                });
            }
        }
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        let scrolled = state.scrolled;
        self.shared
            .focused
            .set(state.focus.field && state.focus.window);
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            self.shared.current.set(self.current_shown(state));
        }
        self.shared.hit.set(false);
        self.shared.released_cell.set(None);
        self.shared.focused_cell.set(None);
        self.shared.doubled.set(false);
        let candidate = state.current.double_candidate(
            self.look.double_click,
            self.look.double_distance,
            self.look.qt,
        );
        (self.shared.double).set(candidate.filter(|first| first.pairs(event, cursor.position())));
        self.shared.modifiers.set(state.modifiers);
        let hovered = self.header_at(layout, cursor, scrolled);
        let on_header = self
            .strip(layout)
            .is_some_and(|strip| cursor.is_over(strip));
        let header_press = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) && hovered.is_some();
        let count = self.headers.len();
        let moved = match hovered {
            Some(_) => cursor.position().map_or(cursor, |p| {
                mouse::Cursor::Available(Point::new(p.x + scrolled, p.y))
            }),
            None => mouse::Cursor::Unavailable,
        };
        for ((header, child), node) in self
            .headers
            .iter_mut()
            .zip(tree.children.iter_mut())
            .zip(layout.children())
        {
            if let Some(title) = node.children().next() {
                header.as_widget_mut().update(
                    child, event, title, moved, renderer, clipboard, shell, viewport,
                );
            }
        }
        let was_captured = shell.is_event_captured();
        let offset = tree.children.get(count).and_then(offset_of);
        if !header_press
            && let (Some(child), Some(area)) =
                (tree.children.get_mut(count), layout.children().last())
        {
            self.area.as_widget_mut().update(
                child, event, area, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let moved_by_user =
            scrolls(event) && tree.children.get(count).and_then(offset_of) != offset;
        // Where the table has a rule, its rows, read at a key alone.
        let key = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        let ruled: Vec<Rectangle> = (body(layout).filter(|_| key && self.look.rule.is_some()))
            .map(|rows| {
                (rows.children().take(self.count))
                    .map(|row| row.bounds())
                    .collect()
            })
            .unwrap_or_default();
        let labels = rule::labels(self.rule(), event, &ruled, |texts| {
            if let (Some(child), Some(area)) =
                (tree.children.get_mut(count), layout.children().last())
            {
                self.area
                    .as_widget_mut()
                    .operate(child, area, renderer, texts);
            }
        });
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        // The user's scroll ends a wait (K362).
        if moved_by_user {
            state.current.unwait();
        }
        let over = cursor.is_over(layout.bounds());
        let mut reveal = None;
        let mut ended = None;
        let pressed_cell = self.shared.pressed_cell.take();
        let doubled = self.shared.doubled.get();
        // A press that gives the focus on no cell: on the header, which in a
        // table choosing rows makes no cell current (K274 (3)), under the
        // rows or on a scroll bar (K273 (2)).
        let mut empty_press = false;
        // The column whose header a press made current, where the table
        // selects columns or nothing (K1183, K1184).
        let mut header_cell = None;
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if let Some(i) = hovered.filter(|_| !shell.is_event_captured()) {
                    state.pressed = Some(i);
                    state.focus.focus();
                    let moves = matches!(self.mode, Mode::Columns(..) | Mode::Nothing);
                    if self.look.qt && moves {
                        header_cell = Some(i);
                    } else {
                        empty_press = true;
                    }
                    shell.capture_event();
                } else if !over {
                    state.focus.unfocus();
                } else if self.shared.hit.get() || !shell.is_event_captured() {
                    empty_press = pressed_cell.is_none() && !doubled;
                    let at_release = self.look.rule.is_some_and(Rule::focuses_at_release);
                    if self.look.press_focuses && !(at_release && self.shared.hit.get()) {
                        state.focus.focus();
                    }
                    state.led.pressed();
                    shell.capture_event();
                }
            }
            // The right and the middle button give the focus as the left one
            // off the header (K293, K300, K1261, K1263) and go on to the
            // application, as KDE's
            // view sends its context menu event; outside the table they
            // leave its focus (not measured).
            _ if self.look.qt && !on_header && is_press(event) => {
                if over && (self.shared.hit.get() || !shell.is_event_captured()) {
                    empty_press = pressed_cell.is_none() && !doubled;
                    state.focus.focus();
                }
            }
            // A press on the header with any button gives the view the
            // focus, where the view runs Qt's model; one of another button
            // goes on to the application.
            Event::Mouse(mouse::Event::ButtonPressed(_))
                if self.look.qt && on_header && !shell.is_event_captured() =>
            {
                state.focus.focus();
                empty_press = true;
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
                if state.pressed.is_some() =>
            {
                // The sort flips only where the release falls on the
                // section pressed (the `(KDE K243)` entry,
                // item 7).
                let released = !matches!(event, Event::Touch(touch::Event::FingerLost { .. }));
                if released
                    && let Some(i) = state.pressed.filter(|i| hovered == Some(*i))
                    && let Some(on_sort) = &self.on_sort
                {
                    shell.publish(on_sort(i));
                }
                state.pressed = None;
                shell.capture_event();
            }
            _ => {}
        }
        let activated = matches!(event, Event::Window(window::Event::Focused));
        let none_current = state.current.is_none();
        // The rows' keys are followed before a pressed cell is taken, whose
        // row's number is the new rows'.
        let rows = self.rows();
        self.follow(state, (empty_press, activated));
        state.anchor.follow(self.anchor_keys());
        if state.current.is_none() {
            // The first column where a cell is next made current (T1).
            state.column = 0;
        }
        let removed = state.current.take_removed();
        if let Some((row, was)) = state.current.take_chosen() {
            // The row made current in place of a removed one is chosen and
            // shown at the place it held before the removal (K275 (7), K277
            // (M5), the ruling's Addendum 2), where the application names
            // no chosen row and no cell is pressed, in a disabled table too
            // (K288), under Qt's item view model alone; not where the table
            // selects several rows, whose row above is made current
            // unselected (K1262), nor where it selects columns or nothing
            // (not measured).
            if self.look.qt
                && self.mode.is_one()
                && pressed_cell.is_none()
                && !doubled
                && !self.selected.is_some_and(|chosen| rows.enabled(chosen))
            {
                shell.publish((self.on_select)(row));
                reveal = Some((row, was));
            }
        }
        if let Mode::Rows(selection) = &self.mode {
            // Several rows selected: the rows selected after the current
            // row's removal, followed by their keys, where the application
            // left its own as they were (K1262: `selectionChanged`
            // fires).
            if removed && self.look.qt {
                state.anchor.removed(&selection.items);
            }
            state.anchor.hold(&selection.items);
        }
        // A cancelled touch is no release: it selects nothing (not
        // measured).
        if is_press(event)
            || matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed { .. })
                    | Event::Touch(touch::Event::FingerLost { .. })
            )
        {
            state.deferred = false;
        } else if is_release(event)
            && std::mem::take(&mut state.deferred)
            && let Some(cell) = self.shared.released_cell.take()
            && let Some(message) =
                self.select(&mut state.anchor, |_| Change::Alone, (Some(cell), cell))
        {
            // The release on the selected row or column a plain press fell
            // on selects it alone (K446, K474, K1261).
            shell.publish(message);
        }
        if let Some(column) = header_cell
            && self.count > 0
        {
            // A press on a header makes row 0's cell in its column current,
            // from another current cell too, a disabled row 0 too, whose
            // cell is not selected (K1183, K1184, K1264, K1265);
            // selecting several columns, it selects that column alone, with
            // Shift the columns from the anchor's, with Control turns it
            // over (K1264: Extended selection); selecting one, that
            // column (Shift or Control there not measured).
            let row = 0;
            let modifiers = state.modifiers;
            let change = |_| match (self.single(), modifiers.shift(), modifiers.control()) {
                (false, true, _) => Change::Extend,
                (false, false, true) => Change::Toggle,
                _ => Change::Alone,
            };
            let from = self.current(state);
            let message = self.select(&mut state.anchor, change, (from, (row, column)));
            if let Some(message) = message {
                shell.publish(message);
            }
            state.current.set(row);
            state.column = column;
            shell.request_redraw();
        }
        if doubled {
            if double_ends_the_wait(event) {
                state.current.double_clicked();
            }
            shell.request_redraw();
        } else if let Some((row, column)) = pressed_cell {
            // Shift and Control count under Qt's item view model, and as a
            // rule reads them.
            let rule = self.rule();
            let modifiers = match rule {
                Some(rule) => rule.press_modifiers(state.modifiers),
                None if self.look.qt => state.modifiers,
                None => keyboard::Modifiers::default(),
            };
            let single = self.single();
            // With no row current a range of rows runs from the row of the
            // cell at the view's top left corner, and where no cell lies
            // there, right to left with the columns narrower than the view,
            // nothing is selected (K1266), no anchor set (not
            // measured); of columns, from the current one (not measured).
            let rows_from_corner = matches!(self.mode, Mode::Rows(_)) && none_current;
            let from = if rows_from_corner {
                top_row(layout, offset.unwrap_or(Vector::ZERO)).map(|top| (top, column))
            } else {
                self.current(state)
            };
            // A plain press on a selected row or column keeps the selection
            // until its release (K446, K474, K1261), one that chooses at its
            // release has none to keep.
            let qt = self.look.qt && !is_release(event);
            let defers = |selected| qt && leaves_to_release(event, modifiers, selected, single);
            let change = |selected| match rule {
                _ if defers(selected) => Change::Move,
                Some(rule) => rule.press_change(event, modifiers, selected),
                None => press_change(event, modifiers, selected, single),
            };
            let selected = self.item_selected(&state.anchor, (row, column));
            state.deferred = defers(selected);
            let message = if rows_from_corner && from.is_none() && change(false) == Change::Extend {
                let _ = state.anchor.take_handed();
                self.unselected()
            } else {
                self.select(&mut state.anchor, change, (from, (row, column)))
            };
            if let Some(message) = message {
                shell.publish(message);
            }
            state.current.set(row);
            state.column = column;
            let timed = self.look.double_click.is_some() && self.look.reveal_wait.is_some();
            state.current.press(timed);
            if self.look.rule.is_some_and(Rule::reveals_at_once) {
                reveal = Some((row, None));
            }
            if self.look.press_focuses && self.look.rule.is_some_and(Rule::focuses_at_release) {
                state.focus.focus();
            }
            shell.request_redraw();
        } else if let Some((row, column)) = self.shared.focused_cell.get() {
            state.current.set(row);
            state.column = column;
            if self.look.press_focuses {
                state.focus.focus();
            }
            // A row chosen at its release is shown whole then.
            reveal = is_right_press(event).then_some((row, None));
            shell.request_redraw();
        }
        // Qt pairs every press the view hears, in it or out of it; iced's
        // click is made of presses over the widget alone (iced_core 0.14.0
        // `mouse::click`).
        if chooses(event, self.look.qt) && (self.look.qt || over) {
            let first = self.shared.double.get();
            let place = match first {
                Some(first) if doubled => first.place,
                _ => pressed_cell,
            };
            let button = pairing_button(event, self.look.qt);
            (state.current).pressed_any(place, button, cursor.position(), first.is_some());
            if self.look.double_click.is_some() {
                shell.request_redraw();
            }
        }
        let held = state.focus.field && state.focus.window && !shell.is_event_captured();
        // The Menu key opens the context menu round the table at the
        // current cell's centre, as it lies in the view, also out of view,
        // whatever the pointer's place; with none current at the view's
        // middle (kde-more.md K1185; probe Q72, K1218 to K1220); WinUI's Menu
        // key's release and Shift+F10 at the current cell too (windows.md
        // E44).
        let qt = self.look.qt;
        let asked = self.rule().is_some_and(|rule| rule.asks_for_menu(event));
        if held && (asked || (qt && crate::scale::is_menu_key(event))) {
            let centre = match self.current(state) {
                Some((row, column)) => body(layout)
                    .and_then(|body| body.children().nth(row))
                    .and_then(|row| row.children().nth(column))
                    .zip(view_of(layout))
                    .map(|(cell, view)| {
                        crate::scale::menu_key_item_point(
                            cell.bounds(),
                            offset.unwrap_or(Vector::ZERO),
                            view.position(),
                        )
                    }),
                None => {
                    if qt {
                        state.current.menu_key_none();
                    }
                    Some(crate::scale::menu_key_view_point(layout.bounds()))
                }
            };
            if let Some(centre) = centre {
                crate::scale::menu_key_at(centre);
            }
        }
        let step = if held {
            self.key_cell(event, self.current(state), layout)
        } else {
            Step::Pass
        };
        if held && self.look.qt && self.mode.extended() && is_select_all(event) {
            // Ctrl+A selects every row not disabled, or every column, the
            // current cell and the anchor kept (K1173, K1258), with no
            // cell current none made current (K1269).
            let cell = self.current(state).unwrap_or_default();
            if let Some(message) =
                self.select(&mut state.anchor, |_| Change::All, (Some(cell), cell))
            {
                shell.publish(message);
            }
            shell.capture_event();
        }
        let single = self.single();
        match step {
            Step::To(row, column) => {
                // Control turns the target's row over (K274 (1), K275 (6)).
                let control = held_control(event);
                let message = if self.mode.is_one() {
                    let on_deselect = self.on_deselect.as_deref();
                    moved_to(row, self.selected, control, &*self.on_select, on_deselect)
                } else {
                    // Several rows or columns by Shift and Control
                    // (K1173, K1258, K1268), one column at most as
                    // one row (K1182); Space adds the current one
                    // (K1258, K1260); Tab and Shift+Tab move as plain
                    // Right and Left (K1259), with Control as Control
                    // with a moving key (K277).
                    let modifiers = if tab_key(event).is_some() && !control {
                        keyboard::Modifiers::default()
                    } else {
                        key_modifiers(event)
                    };
                    let change = |_| match (is_space(event), single) {
                        (true, true) => Change::One(false),
                        (true, false) => Change::Add,
                        (false, _) => key_change(modifiers, single),
                    };
                    let from = self.current(state);
                    self.select(&mut state.anchor, change, (from, (row, column)))
                };
                if let Some(message) = message {
                    shell.publish(message);
                }
                state.current.set(row);
                state.column = column;
                reveal = Some((row, None));
            }
            Step::Toggle => {
                let current = self.current(state);
                let message = if self.mode.is_one() {
                    let on_deselect = self.on_deselect.as_deref();
                    current.and_then(|(row, _)| {
                        toggled(row, self.selected, &*self.on_select, on_deselect)
                    })
                } else {
                    let change = |_| {
                        if single {
                            Change::One(true)
                        } else {
                            Change::Toggle
                        }
                    };
                    current
                        .and_then(|cell| self.select(&mut state.anchor, change, (Some(cell), cell)))
                };
                if let Some(message) = message {
                    shell.publish(message);
                }
            }
            Step::Pass | Step::Stay => {}
        }
        if step != Step::Pass {
            shell.capture_event();
        }
        if let Some(rule) = self.rule().filter(|_| held && key)
            && let Some(rows) = body(layout)
        {
            let laid = Laid {
                rows: &ruled,
                content: rows.bounds(),
                view: view_of(layout)
                    .map(|view| super::drop_down::moved(view, offset.unwrap_or(Vector::ZERO))),
                labels: &labels,
                several: !self.mode.is_one(),
            };
            reveal = self.key_by(rule, state, event, &laid, shell);
        }
        // The rows a removal hands over that no press or key acted on.
        if let Mode::Rows(selection) = &self.mode
            && let Some(rows) = state.anchor.take_handed()
            && let Some(message) = selection.changed(&rows)
        {
            shell.publish(message);
        }
        if self.look.row_ring.is_some() {
            let by_press = doubled
                || header_cell.is_some()
                || pressed_cell.or(self.shared.focused_cell.get()).is_some();
            RowRing::reached(&mut state.focus, event, by_press, reveal.is_some());
        }
        let focus = state.focus;
        self.shared.focused.set(focus.field && focus.window);
        let shown = (hovered, state.pressed);
        if focus != before || over != state.over {
            shell.request_redraw();
        }
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.shown = Some(shown);
            state.ringed = self.ringed(state);
            let held = (focus.field && focus.window, over);
            self.look.frame.frame(&mut state.frame, held, *now, shell);
            match (self.look.double_click, self.look.reveal_wait) {
                (Some(interval), wait) => {
                    // Where no wait follows a press, the frames still tell
                    // the double click's interval, and a wait another theme
                    // started ends.
                    if wait.is_none() {
                        state.current.unwait();
                    }
                    let times = (interval, wait.unwrap_or_default());
                    match state.current.waited(*now, times, held.0) {
                        Some(Waited::Until(end)) => shell.request_redraw_at(end),
                        Some(Waited::Ended) => {
                            ended = self.current(state).map(|(row, _)| (row, None));
                        }
                        None => {}
                    }
                }
                // A theme that states no interval ends a wait another started.
                (None, _) => state.current.unwait(),
            }
            let (fades, moves) = (&self.look.header_fades, self.look.header_moves.as_ref());
            if fades.is_some() || moves.is_some() {
                let states: Vec<WidgetState> = (0..count)
                    .map(|i| header_state(self.has_selection(i), state.header_pointer(i, hovered)))
                    .collect();
                if let Some(part) = fades {
                    state.headers.resize_with(count, Fades::default);
                    if frame_parts(&mut state.headers, &part.runs, &states, *now) {
                        shell.request_redraw();
                    }
                }
                let parts = (states.iter().enumerate()).map(|(index, state)| ShownPart {
                    index,
                    state: *state,
                    moves,
                });
                if state.header_ways.frame(WidgetState::NONE, parts, *now) {
                    shell.request_redraw();
                }
            }
        } else if state.shown.is_some_and(|last| last != shown) {
            shell.request_redraw();
        }
        state.over = over;
        (state.focus).come_and_go(event, &stays, shell);
        let taken = !was_captured && shell.is_event_captured();
        if let Some(ending) = ends_a_wait(event, state.focus.field && state.focus.window, taken) {
            state.current.end_by(ending);
        }
        // Where a row's place before a change of the rows is not known, its
        // place now; the row current at the end of a wait after what this
        // event shows.
        let spans: Vec<(f32, f32)> = [reveal, ended]
            .into_iter()
            .flatten()
            .filter_map(|(next, was)| {
                let rows = body(layout)?;
                let row = rows.children().nth(next)?.bounds();
                Some(was.unwrap_or_else(|| span_of(rows.bounds(), row)))
            })
            .collect();
        // The spans of the frame drawn last, laid out anew before a redraw.
        if let Event::Window(window::Event::RedrawRequested(_)) = event
            && let Some(rows) = body(layout)
        {
            let spans = rows.children().take(self.count);
            (state.current).lay(spans.map(|row| span_of(rows.bounds(), row.bounds())));
        }
        if let (false, Some(child), Some(area)) = (
            spans.is_empty(),
            tree.children.get_mut(count),
            layout.children().last(),
        ) {
            for (top, bottom) in spans {
                let mut reveal = Reveal {
                    top,
                    bottom,
                    done: false,
                };
                self.area
                    .as_widget_mut()
                    .operate(child, area, renderer, &mut reveal);
            }
            shell.request_redraw();
        }
        let was = state_of::<State>(tree).map(|state| state.scrolled);
        self.read_scroll(tree, layout, renderer);
        if was != state_of::<State>(tree).map(|state| state.scrolled) {
            shell.request_redraw();
        }
    }

    /// The frame; the scroll area of the cells; the headers, moved with the
    /// cells' horizontal scroll; the ring round the frame.
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(state) = state_of::<State>(tree) else {
            return;
        };
        let look = &*self.look;
        let bounds = layout.bounds();
        let focused = state.focus.field && state.focus.window;
        self.shared.focused.set(focused);
        self.shared.current.set(self.current_shown(state));
        crate::scale::with_widget(bounds, || {
            paint_part(
                renderer,
                bounds,
                &look.frame.look(&state.frame, focused, state.over),
            );
        });
        let count = self.headers.len();
        let lines = look.frame.rest().line_sides();
        let frame = inside(bounds, off_the_line(lines, lines));
        if let (Some(child), Some(area)) = (tree.children.get(count), layout.children().last()) {
            self.shared.frame.set(frame);
            self.shared
                .scrolled
                .set(offset_of(child).unwrap_or(Vector::ZERO));
            self.area
                .as_widget()
                .draw(child, renderer, theme, style, area, cursor, viewport);
        }
        let whole = self.strip(layout);
        if let Some((whole, strip)) =
            whole.and_then(|whole| Some((whole, whole.intersection(viewport)?)))
        {
            // As the last frame's update saw the pointer, whose state the
            // fades are at.
            let hovered = match state.shown {
                Some((hovered, _)) => hovered,
                None => self.header_at(layout, cursor, state.scrolled),
            };
            let scrolled = state.scrolled;
            let clip = moved(strip, Vector::new(scrolled, 0.0));
            let frame = moved(frame, Vector::new(scrolled, 0.0));
            let whole = moved(whole, Vector::new(scrolled, 0.0));
            let moved = cursor.position().map_or(cursor, |p| {
                mouse::Cursor::Available(Point::new(p.x + scrolled, p.y))
            });
            // `QHeaderView` draws a section right to left one column right
            // of its mirrored place (K454), where the theme lays a header's
            // lines as it does.
            let one_right = if look.rtl && look.qt_lines {
                MIRRORED_ONE_RIGHT
            } else {
                0.0
            };
            // The rest of the whole strip, not of the part shown; right to
            // left one column wider, to where the sections are drawn
            // (K454: the empty area (0, 0, 62, 30) before a section
            // mirrored to 61).
            let rest = self.rest(layout, whole).map(|rest| Rectangle {
                width: rest.width + one_right,
                ..rest
            });
            renderer.with_layer(strip, |renderer| {
                renderer.with_translation(Vector::new(-scrolled, 0.0), |renderer| {
                    // Right to left with no rest, the column left of the
                    // sections drawn one column right in the fill alone:
                    // `QHeaderView` fills the whole strip before its
                    // sections, no line (K454: `fillRect (0, 0, W, 30)`).
                    let rest_line = match rest {
                        Some(rest) => {
                            let shown = Rectangle {
                                x: rest.x - scrolled,
                                ..rest
                            };
                            let (part, line) =
                                halved_bottom(&look.rest, shown, look.rtl, look.qt_lines);
                            part.paint(renderer, rest, clip, frame, look.inner_radius);
                            line.map(|(line, color)| {
                                let line = Rectangle {
                                    x: line.x + scrolled,
                                    ..line
                                };
                                (line, color)
                            })
                        }
                        None if one_right > 0.0 => {
                            let first_column = Rectangle {
                                width: one_right,
                                ..whole
                            };
                            let (fill, _) = look.rest.look.clone().without_bottom_line();
                            let fill = Fitted {
                                look: fill,
                                corners: look.rest.corners,
                            };
                            fill.paint(renderer, first_column, clip, frame, look.inner_radius);
                            None
                        }
                        None => None,
                    };
                    for (i, ((header, child), node)) in self
                        .headers
                        .iter()
                        .zip(&tree.children)
                        .zip(layout.children())
                        .enumerate()
                    {
                        let pointer = state.header_pointer(i, hovered);
                        let selected = self.has_selection(i);
                        let Some(paint) =
                            header_index(selected, pointer).and_then(|at| look.headers.get(at))
                        else {
                            continue;
                        };
                        let section = node.bounds();
                        let flags = header_state(selected, pointer);
                        let way = match (&look.header_fades, state.headers.get(i)) {
                            (Some(part), Some(fades)) => {
                                Some(part.look(fades, flags, &paint.part.look))
                            }
                            _ => {
                                let moves = look.header_moves.as_ref();
                                (state.header_ways).look(i, moves, flags, |flags| {
                                    look.header_at(flags).unwrap_or(paint).part.look.clone()
                                })
                            }
                        };
                        let way = way.map(|look| Fitted {
                            look,
                            corners: paint.part.corners,
                        });
                        let part = way.as_ref().unwrap_or(&paint.part);
                        let shift = one_right;
                        let drawn = Rectangle {
                            x: section.x + shift,
                            ..section
                        };
                        let inner = i.saturating_add(1) < count;
                        // The line between two sections stands over the
                        // first's bottom line, the one after the last over
                        // the rest's.
                        let foot = match look.header_foot {
                            Some(_) => look.header_line,
                            None => above_bottom_line(
                                if inner { part } else { &look.rest },
                                section.y + section.height,
                                look.qt_lines,
                            ),
                        };
                        // The lines are placed where the window shows them,
                        // the header scrolled with the cells: their pixels
                        // are the window's.
                        let shown = Rectangle {
                            x: section.x - scrolled,
                            ..section
                        };
                        let (part, bottom) = halved_bottom(
                            part,
                            Rectangle {
                                x: drawn.x - scrolled,
                                ..drawn
                            },
                            true,
                            look.qt_lines,
                        );
                        part.paint(renderer, drawn, clip, frame, look.inner_radius);
                        // The line after the last section is the empty
                        // rest's own, in the rest's state (F5, K429).
                        let color = if inner { paint.line } else { look.rest_line };
                        let undimmed = paint.text.map_or(style.text_color, ink);
                        let text = paint.dim.ink(undimmed);
                        let arrow_paint = paint.dim.icon(paint.arrow, Some(undimmed));
                        let sort = self.sorts.get(i).copied().flatten();
                        let arrow = sort.map(|sort| match (sort, &look.arrows) {
                            (Sort::Ascending, Some(arrows)) => Ok(&arrows.ascending),
                            (Sort::Descending, Some(arrows)) => Ok(&arrows.descending),
                            (sort, None) => {
                                Err(if (sort == Sort::Ascending) == look.own_arrow_up {
                                    Turn::Up
                                } else {
                                    Turn::Down
                                })
                            }
                        });
                        // What stands over the section's fill in a layer of
                        // its own: a section lower than its rounded corner
                        // needs is filled in a layer of its own
                        // (`row::paint_square`), which iced draws after all
                        // of this one, over it.
                        renderer.with_layer(clip, |renderer| {
                            if let Some((line, color)) = bottom {
                                let line = Rectangle {
                                    x: line.x + scrolled,
                                    ..line
                                };
                                fill_inside(renderer, line, clip, frame, look.inner_radius, color);
                            }
                            if let Some(color) = color
                                && (inner || rest.is_some())
                                && let Some((x, wide, at)) = section_line_at(
                                    shown,
                                    look.section_line,
                                    look.rtl,
                                    inner,
                                    look.qt_lines,
                                )
                            {
                                let line = Rectangle::new(
                                    Point::new(x, section.y),
                                    Size::new(wide, (section.height - foot).max(0.0)),
                                );
                                let (line, color) = pen_drawn(line, true, at, color);
                                let line = Rectangle {
                                    x: line.x + scrolled,
                                    ..line
                                };
                                fill_inside(renderer, line, clip, frame, look.inner_radius, color);
                            }
                            if let Some(title) = node.children().next() {
                                renderer.with_translation(Vector::new(shift, 0.0), |renderer| {
                                    header.as_widget().draw(
                                        child,
                                        renderer,
                                        theme,
                                        &renderer::Style { text_color: text },
                                        title,
                                        moved,
                                        &clip,
                                    );
                                });
                            }
                            if let Some(arrow) = arrow {
                                let hp = look.header_padding;
                                let size = arrow.map_or_else(
                                    |_| look.own_arrow.unwrap_or(renderer.default_size().0),
                                    |arrow| arrow.size,
                                );
                                let half = size / 2.0;
                                let x = if look.rtl {
                                    drawn.x + hp.right + half
                                } else {
                                    section.x + section.width - hp.right - half
                                };
                                let y = section.y + (section.height - look.header_line) / 2.0;
                                match arrow {
                                    Ok(arrow) => arrow.draw(
                                        renderer,
                                        Point::new(x, y),
                                        arrow_paint.over(undimmed),
                                        arrow_paint.opacity,
                                        clip,
                                    ),
                                    Err(turn) => Chevron {
                                        turn,
                                        size: Some(size),
                                        color: None,
                                    }
                                    .paint(
                                        renderer,
                                        Rectangle::new(
                                            Point::new(x - half, y - half),
                                            Size::new(size, size),
                                        ),
                                        arrow_paint.color.map_or(text, |_| {
                                            let color = arrow_paint.over(undimmed);
                                            (arrow_paint.opacity)
                                                .map_or(color, |own| color.scale_alpha(own))
                                        }),
                                        clip,
                                    ),
                                }
                            }
                        });
                    }
                    // Over the line after the last section, as KDE draws the
                    // rest's bottom line (K163: device 599 and 600 on rows
                    // 57 and 58 at 2), over the rest's fill as a section's
                    // lines stand over its own.
                    let header_foot = look.header_foot.map(|color| {
                        let line = Rectangle {
                            y: whole.y + (whole.height - look.header_line).max(0.0),
                            height: look.header_line,
                            ..whole
                        };
                        pen_drawn(line, false, PenAt::Drawn, color)
                    });
                    for (line, color) in rest_line.into_iter().chain(header_foot) {
                        renderer.with_layer(clip, |renderer| {
                            fill_inside(renderer, line, clip, frame, look.inner_radius, color);
                        });
                    }
                });
            });
        }
        paint_ring(renderer, &state.focus, look.ring, bounds, *viewport);
        if let Some(ring) = &look.row_ring
            && let Some(whole) = view_of(layout)
            && let Some(view) = whole.intersection(viewport)
            && let Some((row, _)) = self.ringed(state)
            && let Some(node) = body(layout).and_then(|rows| rows.children().nth(row))
        {
            let Vector { x, y } = self.shared.scrolled.get();
            let cells = moved(node.bounds(), Vector::new(-x, -y));
            // The row goes on past its last column to the view's side.
            let row = if look.rows_across {
                cells.union(&Rectangle {
                    y: cells.y,
                    height: cells.height,
                    ..whole
                })
            } else {
                cells
            };
            ring.paint(renderer, &state.focus, (row, view));
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let count = self.headers.len();
        match (tree.children.get(count), layout.children().last()) {
            (Some(child), Some(area)) => self
                .area
                .as_widget()
                .mouse_interaction(child, area, cursor, viewport, renderer),
            _ => mouse::Interaction::default(),
        }
    }
}

impl<Message, Renderer> Panel<'_, Message, Renderer>
where
    Renderer: svg::Renderer + text::Renderer,
{
    /// Records the cells' horizontal scroll, which the headers follow.
    fn read_scroll(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer) {
        let count = self.headers.len();
        let (Some(child), Some(area)) = (tree.children.get_mut(count), layout.children().last())
        else {
            return;
        };
        let mut seen = Seen { translation: None };
        self.area
            .as_widget_mut()
            .operate(child, area, renderer, &mut seen);
        if let (Some(translation), Some(state)) = (seen.translation, state_mut::<State>(tree)) {
            state.scrolled = translation.x;
        }
    }
}

/// The table's cells, the content of its scroll area.
struct Body<'a, Message, Renderer> {
    rows: Vec<Vec<Element<'a, Message, Theme, Renderer>>>,
    columns: usize,
    selected: Option<usize>,
    on_select: Rc<dyn Fn(usize) -> Message + 'a>,
    on_deselect: Option<Rc<dyn Fn() -> Message + 'a>>,
    /// What the table selects; but for its one chosen row, the
    /// [`Panel`] selects at a press on a cell.
    mode: Mode<'a, Message>,
    /// The grid's lines drawn.
    grid: Grid,
    stripes: bool,
    look: Arc<TableLook>,
    /// The look of a disabled row's cells: a disabled table's.
    off: Arc<TableLook>,
    shared: Rc<Shared>,
}

/// A cell's row and column.
type CellAt = (usize, usize);

/// The body's own state: the cell the pointer holds pressed, with its row's
/// key where the rows have keys, the chosen row a Control press fell on,
/// whose choice its release on that row clears, what was shown at the last
/// redraw, and the cells' changes of look under way.
struct BodyState {
    pressed: Option<(usize, usize)>,
    pressed_key: Option<u64>,
    toggles: Option<usize>,
    shown: Option<(Option<CellAt>, Option<CellAt>)>,
    fades: LayerFades,
    /// The cells [`Self::fades`] are of ([`same_rows`]).
    of: Option<(usize, u64)>,
}

impl<Message, Renderer> Body<'_, Message, Renderer> {
    /// The cell under `cursor`: its row and column; beside the last column,
    /// where the rows run across the view and a press selects rows, the
    /// row's last cell.
    fn cell_at(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<(usize, usize)> {
        let position = cursor.position()?;
        let across = self.look.rows_across && matches!(self.mode, Mode::One | Mode::Rows(_));
        layout.children().enumerate().find_map(|(r, row)| {
            let at = row.bounds();
            if !(at.y..at.y + at.height).contains(&position.y) {
                return None;
            }
            let beside = || {
                let (c, last) = row.children().enumerate().next_back()?;
                let last = last.bounds();
                let beside = if self.look.rtl {
                    position.x < last.x
                } else {
                    position.x >= last.x + last.width
                };
                (across && beside).then_some(c)
            };
            row.children()
                .position(|cell| cell.bounds().contains(position))
                .or_else(beside)
                .map(|c| (r, c))
        })
    }

    /// Chooses `cell`, which a press or the release that ends one fell on:
    /// in a table of one chosen row its row; where that is the chosen one
    /// already, Control with the click clears WinUI's choice (windows.md
    /// E40).
    fn choose(&self, cell: CellAt, shell: &mut Shell<'_, Message>) {
        if self.mode.is_one() {
            if Some(cell.0) != self.selected {
                shell.publish((self.on_select)(cell.0));
            } else if self.look.rule.is_some_and(Rule::turns_over)
                && self.shared.modifiers.get().control()
                && let Some(deselect) = &self.on_deselect
            {
                shell.publish(deselect());
            }
        }
        self.shared.pressed_cell.set(Some(cell));
    }

    /// The cell under `cursor` where its row is enabled.
    fn enabled_cell_at(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<(usize, usize)> {
        self.cell_at(layout, cursor)
            .filter(|(row, _)| !is_disabled(&self.shared.disabled, *row))
    }

    /// The pointer's state on `cell` in `state`, an index into [`POINTER`],
    /// with the pointer over the cell `hovered`.
    fn pointer_on(&self, state: &BodyState, hovered: Option<CellAt>, cell: CellAt) -> usize {
        let look = &*self.look;
        let lit = |from: Option<CellAt>| {
            from.is_some_and(|from| {
                if look.lights_cell {
                    from == cell
                } else {
                    !is_disabled(&self.shared.disabled, from.0) && self.mode.joins(from, cell)
                }
            })
        };
        match (lit(hovered), state.pressed) {
            (true, None) => 1,
            // What is held and chosen at its release is at rest.
            _ if look.selects_at_press == Some(false) => 0,
            (true, pressed) if lit(pressed) => 2,
            _ => 0,
        }
    }

    /// The pointer's state on the part of row `row` beside its last column,
    /// which is lit with the row alone.
    fn pointer_beside(&self, state: &BodyState, hovered: Option<CellAt>, row: usize) -> usize {
        if !self.look.lights_cell && matches!(self.mode, Mode::One | Mode::Rows(_)) {
            self.pointer_on(state, hovered, (row, 0))
        } else {
            0
        }
    }

    /// Whether the part of row `row` beside its last column is drawn chosen:
    /// with the row alone.
    fn chosen_beside(&self, row: usize) -> bool {
        !matches!(self.mode, Mode::Columns(..)) && self.selects((row, 0))
    }

    /// Whether `cell` is drawn chosen, by its row, or by its column (K1182),
    /// a disabled row's never (K275 (1)).
    fn selects(&self, cell: CellAt) -> bool {
        !is_disabled(&self.shared.disabled, cell.0) && self.mode.selects(self.selected, cell)
    }

    /// The state `cell` is drawn in and its changes of look, or that of the
    /// part of its row beside its last column, whose column is
    /// [`Self::columns`].
    fn shown_cell(&self, state: &BodyState, hovered: Option<CellAt>, cell: CellAt) -> ShownRow<'_> {
        let (row, column) = cell;
        let beside = column >= self.columns;
        let (chosen, pointer) = if beside {
            let pointer = self.pointer_beside(state, hovered, row);
            (self.chosen_beside(row), pointer)
        } else {
            (self.selects(cell), self.pointer_on(state, hovered, cell))
        };
        let off = is_disabled(&self.shared.disabled, row);
        let look = if off { &*self.off } else { &*self.look };
        let always = asked(self.shared.enabled && !off);
        let flags = row_state(chosen, pointer, always, look.qt);
        let current =
            (self.shared.current.get()).filter(|(row, column, _)| (*row, *column) == cell);
        ShownRow {
            index: row
                .saturating_mul(self.columns.saturating_add(1))
                .saturating_add(column),
            state: flags | unfocused_flag(self.shared.focused.get()),
            focus: frame_state(flags, always, current.map(|(_, _, key)| key)),
            moves: &look.moves,
        }
    }

    /// The parts of `cell`, or of the part of its row beside its last
    /// column, on their way ([`Self::shown_cell`]).
    fn way(&self, state: &BodyState, hovered: Option<CellAt>, cell: CellAt) -> RowWay {
        let alternate = self.stripes && cell.0 % 2 == 1;
        let look = |state: WidgetState| {
            if state.contains(WidgetState::DISABLED) {
                &*self.off
            } else {
                &*self.look
            }
        };
        state.fades.way(
            self.shown_cell(state, hovered, cell),
            |state| {
                let place = alternate_place(alternate, STATES, place_of(state)?)?;
                look(state).cells.get(place)
            },
            |state| {
                let place = alternate_place(alternate, FOCUS_STATES, focus_place_of(state)?)?;
                look(state).focus.get(place)?.as_ref()
            },
        )
    }

    /// What tells these cells from others, where they change their looks by
    /// more than a step.
    fn same(&self) -> Option<(usize, u64)> {
        let (cells, keys) = (self.rows.len(), self.shared.keys.as_deref());
        (self.look.moves.any() || self.off.moves.any())
            .then(|| same_rows(cells.saturating_mul(self.columns), keys))
    }

    /// The box of the cell laid out at `cell`: inside its grid lines, the
    /// line at its foot and, where `far` (the line at its far edge is
    /// drawn), that line.
    fn cell_box(&self, cell: Rectangle, far: bool) -> Rectangle {
        let line = self.grid.foot.unwrap_or_default();
        let side = self.grid.side.filter(|_| far).unwrap_or_default();
        Rectangle {
            x: if self.look.rtl { cell.x + side } else { cell.x },
            y: cell.y,
            width: (cell.width - side).max(0.0),
            height: (cell.height - line).max(0.0),
        }
    }

    /// The part of a row beside its last column, laid out at `last`, up to
    /// the far edge of the frame's inside `frame`, its right edge, its left
    /// from right to left; none where the columns reach it.
    fn rest_of_row(&self, last: Rectangle, frame: Rectangle) -> Option<Rectangle> {
        let (from, to) = if self.look.rtl {
            (frame.x, last.x)
        } else {
            (last.x + last.width, frame.x + frame.width)
        };
        (to > from)
            .then(|| Rectangle::new(Point::new(from, last.y), Size::new(to - from, last.height)))
    }

    /// A cell's row's own part (a stripe), `under`, and its `highlight` on
    /// `inside`, inside the view `clip` and the frame's inside `frame`, the
    /// highlight square and over the whole of `inside` among stripes or grid
    /// lines where the theme says so ([`TableLook::fills_rows`]). With
    /// no grid drawn, under Qt's raster rule (`layout.raster_rule`,
    /// [`crate::scale::qt_raster`]) above scale 1 on the device rows
    /// `inside` holds the centres of ([`on_device_rows`]; probe Q32, K751:
    /// at 1.25 and 1.5 no blend by coverage, read with the grid off), and,
    /// where the theme states a selected row's edge rows
    /// (`list.selected_edge_fills`), a selected cell's, in the state
    /// `chosen`, then with its two edge device rows in their tints
    /// ([`edge_tint`], K747). Whether the parts lie at a corner of the
    /// frame ([`at_a_frames_corner`]), where a fill may be drawn in a layer
    /// of its own: what stands over the cell is then drawn in a layer made
    /// after them, as its edge rows are.
    fn paint_cell_parts(
        &self,
        renderer: &mut Renderer,
        inside: Rectangle,
        (clip, frame): (Rectangle, Rectangle),
        (under, highlight): (Option<&Fitted>, &RowLook),
        chosen: Option<Chosen>,
    ) -> bool
    where
        Renderer: iced_core::Renderer,
    {
        let look = &*self.look;
        let scale = crate::scale::current();
        let edges = look.edge_fills.is_some() && self.grid.foot.is_none();
        let laid = if self.grid.foot.is_none() && crate::scale::qt_raster() && scale > 1.0 {
            on_device_rows(inside, scale)
        } else {
            inside
        };
        if let Some(under) = under {
            under.paint(renderer, laid, clip, frame, look.inner_radius);
        }
        let whole;
        let highlight = if look.fills_rows && (self.stripes || self.grid != Grid::default()) {
            whole = highlight.filling_row();
            &whole
        } else {
            highlight
        };
        paint_cell(renderer, laid, clip, frame, look.inner_radius, highlight);
        let cornered = at_a_frames_corner(laid, clip, frame, look.inner_radius);
        if let (Some(chosen), true, Some(view)) = (chosen, edges, clip.intersection(&frame)) {
            let rows = edge_rows(inside, view, scale, |edge, cover| {
                edge_tint(look, chosen, scale, edge, cover)
            });
            over_the_parts(renderer, cornered && !rows.is_empty(), clip, |renderer| {
                for (quad, color) in rows {
                    renderer.fill_quad(quad, color);
                }
            });
        }
        cornered
    }

    /// The part of a row beside its last column, `rest`, drawn in `parts`,
    /// its cells' at rest or, in a row the pointer lights whole, its lit
    /// cells' ([`Self::paint_cell_parts`], a selected row's in the state
    /// `chosen`), then the grid's line at its foot, inside the view `clip`
    /// and the frame's inside `frame`.
    fn draw_rest(
        &self,
        renderer: &mut Renderer,
        rest: Rectangle,
        (clip, frame): (Rectangle, Rectangle),
        parts: (Option<&Fitted>, &RowLook),
        chosen: Option<Chosen>,
    ) where
        Renderer: iced_core::Renderer,
    {
        let look = &*self.look;
        let line = self.grid.foot.unwrap_or_default();
        let inside = Rectangle {
            height: (rest.height - line).max(0.0),
            ..rest
        };
        let cornered = self.paint_cell_parts(renderer, inside, (clip, frame), parts, chosen);
        if let Some(line) = self.grid.foot {
            let foot = Rectangle::new(
                Point::new(rest.x, rest.y + rest.height - line),
                Size::new(rest.width, line),
            );
            let (foot, color) = pen_drawn(foot, false, PenAt::Middle, look.grid_color);
            over_the_parts(renderer, cornered && color.a > 0.0, clip, |renderer| {
                fill_inside(renderer, foot, clip, frame, look.inner_radius, color);
            });
        }
    }
}

impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer> for Body<'_, Message, Renderer>
where
    Renderer: svg::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<BodyState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(BodyState {
            pressed: None,
            pressed_key: None,
            toggles: None,
            shown: None,
            fades: LayerFades::default(),
            of: self.same(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.rows.iter().flatten().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let children: Vec<&Element<'_, Message, Theme, Renderer>> =
            self.rows.iter().flatten().collect();
        tree.diff_children(&children);
        let count = self.rows.len();
        if let Some(state) = state_mut::<BodyState>(tree) {
            let keys = self.shared.keys.as_deref();
            let key = state.pressed_key;
            state.pressed = (state.pressed)
                .and_then(|(r, c)| pressed_among((r, key), keys, count).map(|r| (r, c)));
            state.toggles = state.toggles.and(state.pressed.map(|(r, _)| r));
            state.shown = None;
            let of = self.same();
            if of != state.of {
                state.fades.clear();
                state.of = of;
            }
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    /// One node per row, as wide as the columns, holding one node per
    /// column, each its cell's node inside it where the row has one; the
    /// columns' widths the panel's, else the cells' own, which the panel
    /// reads. From right to left a row also holds the panel's lead before
    /// its last column, so that its first ends at the view's right edge.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        let look = Arc::clone(&self.look);
        let c = look.content;
        let side = self.grid.side.unwrap_or_default();
        let line = self.grid.foot.unwrap_or_default();
        let free = layout::Limits::new(Size::ZERO, Size::INFINITE);
        let mut natural = vec![0.0_f32; self.columns];
        let mut children = tree.children.iter_mut();
        for row in &mut self.rows {
            for (cell, want) in row.iter_mut().zip(natural.iter_mut()) {
                let Some(child) = children.next() else {
                    break;
                };
                let size = cell.as_widget_mut().layout(child, renderer, &free).size();
                *want = want.max(size.width + c.x() + side);
            }
        }
        self.shared.natural.set(natural.clone());
        let laid = read(&self.shared.widths);
        let widths = if laid.len() == self.columns {
            laid
        } else {
            natural
        };
        let lead = if look.rtl {
            self.shared.lead.get()
        } else {
            0.0
        };
        let columns: f32 = widths.iter().sum();
        let total = lead + columns;
        let mut starts = Vec::with_capacity(widths.len());
        let mut x = 0.0;
        for width in &widths {
            starts.push(if look.rtl { total - x - width } else { x });
            x += width;
        }
        let mut children = tree.children.iter_mut();
        let mut rows = Vec::with_capacity(self.rows.len());
        let mut y = 0.0;
        for row in &mut self.rows {
            let mut nodes: Vec<Option<layout::Node>> = Vec::with_capacity(widths.len());
            for (cell, width) in row.iter_mut().zip(&widths) {
                let Some(child) = children.next() else {
                    break;
                };
                let room = (width - side - c.x()).max(0.0);
                nodes.push(Some(cell.as_widget_mut().layout(
                    child,
                    renderer,
                    &layout::Limits::new(Size::ZERO, Size::new(room, f32::INFINITY)),
                )));
            }
            let content = nodes
                .iter()
                .flatten()
                .map(|node| node.size().height)
                .fold(0.0, f32::max);
            let wanted = content + c.y() + line;
            let height = look.min_height.map_or(wanted, |least| least.max(wanted));
            let inner = height - line - c.y();
            let mut cells = Vec::with_capacity(widths.len());
            for (i, (width, start)) in widths.iter().zip(&starts).enumerate() {
                let child = nodes.get_mut(i).and_then(Option::take).map(|node| {
                    let size = node.size();
                    let left = if look.rtl {
                        width - c.left - size.width
                    } else {
                        c.left
                    };
                    let top = c.top + (inner - size.height) / 2.0;
                    node.move_to(Point::new(left, top))
                });
                cells.push(
                    layout::Node::with_children(
                        Size::new(*width, height),
                        child.into_iter().collect(),
                    )
                    .move_to(Point::new(*start, 0.0)),
                );
            }
            rows.push(
                layout::Node::with_children(Size::new(total, height), cells)
                    .move_to(Point::new(0.0, y)),
            );
            y += height;
        }
        layout::Node::with_children(Size::new(total, y), rows)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let mut children = tree.children.iter_mut();
        for (r, (row, node)) in self.rows.iter_mut().zip(layout.children()).enumerate() {
            let off = is_disabled(&self.shared.disabled, r);
            for (cell, column) in row.iter_mut().zip(node.children()) {
                let (Some(child), Some(content)) = (children.next(), column.children().next())
                else {
                    break;
                };
                let mut operate = |operation: &mut dyn Operation| {
                    cell.as_widget_mut()
                        .operate(child, content, renderer, operation);
                };
                if off {
                    operate_disabled(operation, operate);
                } else {
                    operate(operation);
                }
            }
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let redraw = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        let mut children = tree.children.iter_mut();
        for (r, (row, node)) in self.rows.iter_mut().zip(layout.children()).enumerate() {
            let disabled = is_disabled(&self.shared.disabled, r);
            let off = disabled && !reaches_disabled(event);
            for (cell, column) in row.iter_mut().zip(node.children()) {
                let (Some(child), Some(content)) = (children.next(), column.children().next())
                else {
                    break;
                };
                if disabled && redraw {
                    // A control in a row disabled since the last frame
                    // loses the focus it held.
                    unfocus_disabled(|operation| {
                        crate::scale::operate_on(
                            cell.as_widget_mut(),
                            child,
                            content,
                            renderer,
                            operation,
                        );
                    });
                }
                if !off {
                    cell.as_widget_mut().update(
                        child, event, content, cursor, renderer, clipboard, shell, viewport,
                    );
                }
            }
        }
        let hovered = self.cell_at(layout, cursor);
        // A press on a disabled row falls on no cell (K274 (6)).
        let hit = self.enabled_cell_at(layout, cursor);
        let at_release = rule::chooses_at_release(self.look.selects_at_press, self.look.rule);
        // Read of a view that selects rows alone.
        let press_makes_current = at_release
            && matches!(self.mode, Mode::One | Mode::Rows(_))
            && self.look.rule.is_some_and(Rule::press_makes_current);
        let Some(state) = state_mut::<BodyState>(tree) else {
            return;
        };
        let presses = chooses(event, self.look.qt);
        if !self.shared.enabled || presses {
            // A press anywhere ends the one before, whose release a menu
            // opened meanwhile may have had.
            state.pressed = None;
            state.toggles = None;
        }
        if self.shared.enabled && !shell.is_event_captured() {
            if presses {
                state.pressed_key = hit.and_then(|(r, _)| key_at(self.shared.keys.as_deref(), r));
                let double = (hit.zip(self.shared.double.get()))
                    .is_some_and(|(cell, first)| first.takes(cell));
                if let Some(cell) = hit.filter(|_| double) {
                    // A double click: the current cell and the choice stay
                    // where they are (probe Q6, K501, K504).
                    state.pressed = Some(cell);
                    self.shared.hit.set(true);
                    self.shared.doubled.set(true);
                    if keeps_press(event) {
                        shell.capture_event();
                    }
                } else if let Some((r, c)) = hit {
                    state.pressed = Some((r, c));
                    let control = self.shared.modifiers.get().control();
                    let one = self.mode.is_one();
                    if !(at_release && keeps_press(event)) {
                        self.choose((r, c), shell);
                    } else if press_makes_current {
                        self.shared.focused_cell.set(Some((r, c)));
                    }
                    // Ctrl+click clears the chosen row's choice and leaves
                    // the cell current (K271 (3)), at the release on the
                    // row, as KDE's views of one chosen row do
                    // (SingleSelection: probe G6, K447; probe Q11, K554),
                    // as iced's do not: where the view runs Qt's model.
                    state.toggles =
                        (self.look.qt && one && control && Some(r) == self.selected).then_some(r);
                    self.shared.hit.set(true);
                    if keeps_press(event) {
                        shell.capture_event();
                    }
                }
            } else if is_right_press(event) && self.look.rule.is_some_and(Rule::right_press_focuses)
            {
                self.shared.focused_cell.set(hit);
            } else if is_release(event) && state.pressed.is_some() {
                let pressed = state.pressed.take();
                let joined = (hit.zip(pressed))
                    .filter(|(cell, pressed)| self.mode.joins(*pressed, *cell))
                    .map(|(cell, _)| cell);
                self.shared.released_cell.set(joined);
                let released = hit.map(|(r, _)| r);
                // A cancelled touch is no release: it clears no choice (not
                // measured).
                let lost = matches!(event, Event::Touch(touch::Event::FingerLost { .. }));
                // GTK's column view chooses the row pressed wherever it is let
                // go of (gnome-rows.md GN-89.9).
                let over = if press_makes_current { pressed } else { hit };
                let chosen = (over.zip(pressed))
                    .filter(|(cell, pressed)| cell.0 == pressed.0)
                    .filter(|_| at_release && !lost && keeps_release(event));
                if let Some((cell, _)) = chosen {
                    // GTK's row and WinUI's are chosen at the release (GN-29,
                    // windows.md E40), and macOS 27's (macos-rows.md
                    // MAC-57.22).
                    self.choose(cell, shell);
                }
                if state.toggles.take().is_some_and(|r| released == Some(r))
                    && !lost
                    && let Some(deselect) = &self.on_deselect
                {
                    shell.publish(deselect());
                }
                if keeps_release(event) {
                    shell.capture_event();
                }
            }
        }
        let shown = (hovered, state.pressed);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.shown = Some(shown);
            if self.look.moves.any() || self.off.moves.any() {
                let cells: Vec<ShownRow<'_>> = (layout.children().enumerate())
                    .filter(|(_, row)| row.bounds().intersection(viewport).is_some())
                    .flat_map(|(r, _)| (0..=self.columns).map(move |c| (r, c)))
                    .map(|cell| self.shown_cell(state, hovered, cell))
                    .collect();
                let rest = unfocused_flag(self.shared.focused.get());
                if state.fades.frame(rest, &cells, *now) {
                    shell.request_redraw();
                }
            } else {
                state.fades.clear();
            }
        } else if state.shown.is_some_and(|last| last != shown) {
            shell.request_redraw();
        }
    }

    /// Each cell in the view: its row's own part (a stripe), its highlight,
    /// its content, then its grid line; at a corner of the frame the content
    /// and the line in a layer made after the parts ([`over_the_parts`]).
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(state) = state_of::<BodyState>(tree) else {
            return;
        };
        let look = &*self.look;
        let clip = *viewport;
        // The cells draw in the scroll area's content coordinates, the
        // window's moved by its translation.
        let frame = moved(self.shared.frame.get(), self.shared.scrolled.get());
        let hovered = self.cell_at(layout, cursor);
        let view = usize::from(!self.shared.focused.get());
        let current = self.shared.current.get();
        let mut children = tree.children.iter();
        for (r, (row, node)) in self.rows.iter().zip(layout.children()).enumerate() {
            let shown = node.bounds().intersection(&clip).is_some();
            let alternate = self.stripes && r % 2 == 1;
            // A disabled row: a disabled table's look, never drawn chosen
            // (K275 (1)).
            let off = is_disabled(&self.shared.disabled, r);
            let row_look = if off { &*self.off } else { look };
            // The part of the row beside its last column.
            let chosen = self.chosen_beside(r);
            let cells_look = &row_look.cells;
            let mut cells = row.iter();
            let last = node.children().count().saturating_sub(1);
            // A line between two columns narrower than a pixel may stand on
            // one the next cell's fill reaches (right to left always, where
            // it has none of its own), so the lines are drawn when every
            // fill of the row is; Qt's each with its cell.
            let lines_last = !crate::scale::qt_raster();
            let mut lines = Vec::new();
            let mut lines_cornered = false;
            for (c, column) in node.children().enumerate() {
                let chosen = self.selects((r, c));
                let content = cells.next().and_then(|cell| Some((cell, children.next()?)));
                if !shown {
                    continue;
                }
                let pointer = self.pointer_on(state, hovered, (r, c));
                let Some(paint) =
                    cell_index(alternate, chosen, pointer, view).and_then(|i| cells_look.get(i))
                else {
                    continue;
                };
                let cell = column.bounds();
                let lined = c != last || look.line_after_last;
                let inside = self.cell_box(cell, lined);
                let way = self.way(state, hovered, (r, c));
                let parts = way.parts(paint);
                // The edge rows are the selected look's as it stands.
                let selected = (chosen && way.highlight.is_none()).then_some(Chosen {
                    alternate,
                    pointer,
                    view,
                });
                let cornered =
                    self.paint_cell_parts(renderer, inside, (clip, frame), parts, selected);
                let content = content.zip(column.children().next());
                let focus = current
                    .filter(|(row, at, _)| (*row, *at) == (r, c))
                    .and_then(|(_, _, key)| cell_focus_index(alternate, chosen, pointer, key))
                    .and_then(|i| row_look.focus.get(i)?.as_ref());
                let focus = way.focus.as_ref().or(focus);
                let far = self.grid.side.filter(|_| lined).map(|line| {
                    let side = if look.rtl {
                        cell.x
                    } else {
                        cell.x + cell.width - line
                    };
                    // Placed where it is seen, as the header's is; Qt's by
                    // its place among the cells.
                    let moved = if lines_last {
                        self.shared.scrolled.get().x
                    } else {
                        0.0
                    };
                    let far = Rectangle::new(
                        Point::new(side - moved, cell.y),
                        Size::new(line, cell.height),
                    );
                    let (far, color) = pen_drawn(far, true, PenAt::Middle, look.grid_color);
                    let far = Rectangle {
                        x: far.x + moved,
                        ..far
                    };
                    (far, color)
                });
                let foot = self.grid.foot.map(|line| {
                    let foot = Rectangle::new(
                        Point::new(cell.x, cell.y + cell.height - line),
                        Size::new(cell.width, line),
                    );
                    pen_drawn(foot, false, PenAt::Middle, look.grid_color)
                });
                let [far, foot] = [far, foot].map(|line| line.filter(|(_, color)| color.a > 0.0));
                let far = if lines_last {
                    lines.extend(far);
                    lines_cornered |= cornered;
                    None
                } else {
                    far
                };
                // A selected row's bar stands in its first cell.
                let barred =
                    c == 0 && paint.look.has_bar() && !matches!(self.mode, Mode::Columns(..));
                let any = content.is_some()
                    || focus.is_some()
                    || far.is_some()
                    || foot.is_some()
                    || barred;
                over_the_parts(renderer, cornered && any, clip, |renderer| {
                    if barred {
                        paint.look.paint_bar(renderer, inside, look.rtl);
                    }
                    if let Some(((element, child), content)) = content {
                        element.as_widget().draw(
                            child,
                            renderer,
                            theme,
                            &renderer::Style {
                                text_color: paint.label(style.text_color, self.shared.enabled),
                            },
                            content,
                            cursor,
                            &clip,
                        );
                    }
                    if let Some(focus) = focus {
                        paint_row(renderer, inside, clip, frame, look.inner_radius, focus);
                    }
                    for (bounds, color) in far.into_iter().chain(foot) {
                        fill_inside(renderer, bounds, clip, frame, look.inner_radius, color);
                    }
                });
            }
            let rest = node
                .children()
                .last()
                .filter(|_| shown && look.rows_across)
                .and_then(|cell| self.rest_of_row(cell.bounds(), frame));
            // It is lit with the row alone too.
            let pointer = self.pointer_beside(state, hovered, r);
            let paint =
                cell_index(alternate, chosen, pointer, view).and_then(|i| cells_look.get(i));
            if let (Some(rest), Some(paint)) = (rest, paint) {
                let way = self.way(state, hovered, (r, self.columns));
                let selected = (chosen && way.highlight.is_none()).then_some(Chosen {
                    alternate,
                    pointer,
                    view,
                });
                self.draw_rest(renderer, rest, (clip, frame), way.parts(paint), selected);
            }
            if !lines.is_empty() {
                over_the_parts(renderer, lines_cornered, clip, |renderer| {
                    for (bounds, color) in lines {
                        fill_inside(renderer, bounds, clip, frame, look.inner_radius, color);
                    }
                });
            }
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.shared.enabled && self.enabled_cell_at(layout, cursor).is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

#[cfg(test)]
mod tests;
