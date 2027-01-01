//! The rows of a list and a side bar ([`ListRow`]), and the view that
//! shows them: a framed panel that holds the focus and answers the keys,
//! round a scroll area of the rows, each drawn by the row painter in its
//! state.

use std::cell::Cell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::sync::Arc;

use iced_core::layout::{self, Layout};
use iced_core::time::{Duration, Instant};
use iced_core::widget::operation::Focusable as _;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Length, Padding, Point, Rectangle, Shell, Size, Theme,
    Vector, image, keyboard, mouse, renderer, svg, text, touch, window,
};
use native_theme::{ResolvedTheme, SidebarWidth, WidgetState};

use super::button::Icon;
use super::drop_down::{Reveal, moved};
use super::mark::MarkPaint;
use super::part_rings::{Rings, RowRing, view_stays};
use super::row::{
    Dim, Fitted, RowLook, at_a_frames_corner, inside, off_the_line, over_the_parts, paint_list_row,
    part_opacity,
};
use super::scroll::{
    Scroll, ScrollLook, asked, offset_of, operate_disabled, reaches_disabled, scroll_with,
    take_operated, unfocus_disabled,
};
use super::selection::{
    Anchor, Change, Selection, is_select_all, key_change, key_modifiers, leaves_to_release,
    press_change,
};
use super::text_field::{state_mut, state_of};
use crate::fade::{PartFade, PartMoves};
use crate::focus_ring::Focus;
use crate::opacity::ink;
use crate::paint::{Look, paint_part};
use layers::{LayerFades, LayerMoves, ShownRow, focus_place_of, frame_state, place_of, row_state};
use rule::{Act, Laid, Led, Rule};

pub(crate) mod layers;
pub(crate) mod rule;

/// The homes of the row part `$part` in the states a row is read in, in
/// their order (selected or not, then the pointer's, then the view's
/// state: [`super::list::row_states`]), each `$part(<flags>$query)`.
macro_rules! row_homes {
    ($part:literal, $query:literal) => {
        [
            concat!($part, "(NONE", $query, ")"),
            concat!($part, "(UNFOCUSED_VIEW", $query, ")"),
            concat!($part, "(HOVER", $query, ")"),
            concat!($part, "(HOVER|UNFOCUSED_VIEW", $query, ")"),
            concat!($part, "(PRESSED", $query, ")"),
            concat!($part, "(PRESSED|UNFOCUSED_VIEW", $query, ")"),
            concat!($part, "(SELECTED", $query, ")"),
            concat!($part, "(SELECTED|UNFOCUSED_VIEW", $query, ")"),
            concat!($part, "(SELECTED|HOVER", $query, ")"),
            concat!($part, "(SELECTED|HOVER|UNFOCUSED_VIEW", $query, ")"),
            concat!($part, "(SELECTED|PRESSED", $query, ")"),
            concat!($part, "(SELECTED|PRESSED|UNFOCUSED_VIEW", $query, ")"),
        ]
    };
}
pub(crate) use row_homes;

/// The homes of the current item's frame `$part` in the states it is read
/// in, in their order (selected or not, then the pointer's state, then the
/// focus a pointer gave and one a key gave: [`focus_index`]), each
/// `$part(<flags>$query)`.
macro_rules! focus_homes {
    ($part:literal, $query:literal) => {
        [
            concat!($part, "(FOCUSED", $query, ")"),
            concat!($part, "(FOCUSED|FOCUS_VISIBLE", $query, ")"),
            concat!($part, "(HOVER|FOCUSED", $query, ")"),
            concat!($part, "(HOVER|FOCUSED|FOCUS_VISIBLE", $query, ")"),
            concat!($part, "(PRESSED|FOCUSED", $query, ")"),
            concat!($part, "(PRESSED|FOCUSED|FOCUS_VISIBLE", $query, ")"),
            concat!($part, "(SELECTED|FOCUSED", $query, ")"),
            concat!($part, "(SELECTED|FOCUSED|FOCUS_VISIBLE", $query, ")"),
            concat!($part, "(SELECTED|HOVER|FOCUSED", $query, ")"),
            concat!($part, "(SELECTED|HOVER|FOCUSED|FOCUS_VISIBLE", $query, ")"),
            concat!($part, "(SELECTED|PRESSED|FOCUSED", $query, ")"),
            concat!(
                $part,
                "(SELECTED|PRESSED|FOCUSED|FOCUS_VISIBLE",
                $query,
                ")"
            ),
        ]
    };
}
pub(crate) use focus_homes;

/// The focus the current item's frame is read in: one a pointer gave, and
/// one a key gave.
pub(crate) const FOCUS: [WidgetState; 2] = [
    WidgetState::FOCUSED,
    WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE),
];

/// How many states the current item's frame is read in: unselected and
/// selected, each in every pointer's state and focus.
pub(crate) const FOCUS_STATES: usize = 2 * POINTER.len() * FOCUS.len();

/// The index in [`RowsLook::focus`] of the frame of a current item
/// selected or not, in the pointer's state `pointer` (an index into its
/// table), in a view a key gave the focus to where `key`.
pub(crate) fn focus_index(selected: bool, pointer: usize, key: bool) -> Option<usize> {
    usize::from(selected)
        .checked_mul(POINTER.len())?
        .checked_add(pointer)?
        .checked_mul(FOCUS.len())?
        .checked_add(usize::from(key))
}

/// The frame of the current item `part` at `home`, where it states a fill
/// or a line; none where it states neither.
///
/// # Errors
///
/// [`crate::Unmapped`] at `home` where the part is one iced cannot draw.
pub(crate) fn focus_frame(
    part: &native_theme::PartStyle,
    home: &'static str,
) -> crate::Mapped<Option<RowLook>> {
    if part
        .stated
        .intersects(native_theme::PartStated::FILL | native_theme::PartStated::STROKE)
    {
        RowLook::of(part, home, None).map(Some)
    } else {
        Ok(None)
    }
}

/// What a view tells its [`Current`] of its rows: their count, which are
/// disabled, a flag a row, the rows' keys where every row has one and no
/// two are equal ([`distinct`]), and whether the view selects several rows,
/// whose current row removed makes the row above it current (`above`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct RowSet<'r> {
    pub(crate) count: usize,
    pub(crate) disabled: &'r [bool],
    pub(crate) keys: Option<&'r [u64]>,
    pub(crate) above: bool,
}

impl RowSet<'_> {
    /// The first row not disabled.
    pub(crate) fn first(&self) -> Option<usize> {
        first_enabled(self.count, self.disabled)
    }

    /// The last row not disabled.
    fn last(&self) -> Option<usize> {
        (0..self.count)
            .rev()
            .find(|row| !is_disabled(self.disabled, *row))
    }

    /// Whether `row` is one of the rows and not disabled.
    pub(crate) fn enabled(&self, row: usize) -> bool {
        row < self.count && !is_disabled(self.disabled, row)
    }
}

/// The key a row is found by: `key`'s hash.
pub(crate) fn key_of(key: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    hasher.finish()
}

/// `keys` where no two are equal; none where two are.
pub(crate) fn distinct(keys: Vec<u64>) -> Option<Vec<u64>> {
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    sorted.dedup();
    (sorted.len() == keys.len()).then_some(keys)
}

/// Where the row pressed as row `row`, its key `key`, stands among `count`
/// rows of `keys` built since: at its key, nowhere where that is gone;
/// where the rows have no keys at its number.
pub(crate) fn pressed_among(
    (row, key): (usize, Option<u64>),
    keys: Option<&[u64]>,
    count: usize,
) -> Option<usize> {
    match (key, keys) {
        (Some(key), Some(keys)) => keys.iter().position(|k| *k == key),
        _ => Some(row).filter(|row| *row < count),
    }
}

/// The key of row `row` among rows of `keys`.
pub(crate) fn key_at(keys: Option<&[u64]>, row: usize) -> Option<u64> {
    keys?.get(row).copied()
}

/// Where the row last current stands among the rows a view now has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Found {
    /// At that row; none where none was current, or where its number lies
    /// past the last row.
    Kept(Option<usize>),
    /// Its row removed while other rows were kept: the first kept row not
    /// disabled of those that followed it, else the nearest of those that
    /// came before it (the other way round where [`RowSet::above`]), at its
    /// new number and its number before; none where there is none.
    Removed(Option<(usize, usize)>),
    /// None of the rows was kept.
    Replaced,
}

/// The current row a list or a table keeps, as Qt's item views keep their
/// current index (kde-more.md K267, K271): the chosen row while one is
/// chosen, and the row last current while none is, kept while the
/// selection is cleared, while the focus is away and while its row is
/// disabled (K275 (5)); a disabled row named as chosen is not made current
/// (K275 (1)). A view given the focus with none current makes its first
/// row not disabled current, unselected (K275 (2): KDE's list; KDE's table
/// makes none current there, a defect not copied), whatever gave the focus
/// (a key, Shift+Tab too, the application, the window's activation), but a
/// press that falls on no row (under the rows, on the scroll bar, K273 (2);
/// on a disabled row, K274 (6)), which leaves none current until a key or
/// the window's activation; with a row current such a press keeps it
/// (K276 (3) to (5)).
///
/// Where every row has a key and no two are equal, the current row is
/// found again by its key when the rows change, as Qt's current index
/// moves with its item where rows are inserted or removed before it and
/// stays where they are inserted or removed after it (K275 (7)), and
/// follows its item through a sort or a move, nothing scrolled (K289);
/// where its own row is removed, the first row not
/// disabled after it is made current and chosen, and where no row follows
/// it the new last row (K275 (7), K277; where every row after it is
/// disabled, the nearest enabled row before it, K777; several rows removed or
/// inserted at once as one, K285); in a view selecting several rows the
/// row above it, unselected, the view sending the rows selected after the
/// removal, the removed row dropped and the others found again by their
/// keys, where they differ from the rows the application names
/// ([`super::selection::Anchor::held`]; K1262: Extended and Multi
/// selection, the last row's removal too, the other rows' selection kept,
/// `currentChanged` and `selectionChanged` firing;
/// K1278: Contiguous selection alike, and the first row's removal there
/// taking the row after it, as here; a disabled row above not measured);
/// and where none of the rows is kept
/// none is current, and none is made current while the view keeps the
/// focus, until a key (K273 (5)). Without keys the current row keeps its
/// number, and where that lies past the last row none is current, as
/// after replaced rows.
#[derive(Clone, Debug, Default)]
pub(crate) struct Current {
    /// The row last current.
    row: Option<usize>,
    /// Whether a press on no row, or a change of the rows, left the view
    /// that holds the focus with no row current.
    bare: bool,
    /// The rows' keys the last [`Self::follow`] saw, where it saw keys.
    keys: Option<Vec<u64>>,
    /// The row made current where the current row was removed, which the
    /// view is still to choose, and its number before the removal where
    /// [`Self::spans`] were laid for the rows before the removal.
    chosen: Option<(usize, Option<usize>)>,
    /// Whether the current row was removed, which the view is still to be
    /// told ([`Self::take_removed`]).
    removed: bool,
    /// Each row's span from the rows' top, as the view last laid out rows
    /// with keys ([`Self::lay`]).
    spans: Vec<(f32, f32)>,
    /// The rows' keys [`Self::spans`] were laid for.
    laid: Option<Vec<u64>>,
    /// Whether the wait the last press on a row started runs
    /// ([`Self::press`]).
    wait: bool,
    /// The last press on a row that started the wait ([`Self::press`]).
    pressed: Option<Press>,
    /// The last press of any button anywhere, which the next may pair
    /// with as a double-click press ([`Self::double_candidate`]).
    last: Option<LastPress>,
    /// When the last frame was drawn ([`Self::waited`]).
    frame: Option<Instant>,
    /// Whether a Tab the view left to what is round it came while the wait
    /// ran: the wait ends at the next frame where the view still holds the
    /// focus then ([`Ending::AtTheFrame`]).
    tabbed: bool,
    /// Set by the context menu round the view when the menu the Menu key
    /// opened with no row current closes ([`Self::menu_key_none`]).
    menu_closed: Option<Rc<Cell<bool>>>,
}

/// How far from the first press iced's own click counts a second one as a
/// double click where the theme states no distance: less than 6 logical
/// pixels away (iced_core 0.14.0 `mouse::click`, `Click::is_consecutive`).
const ICED_CLICK_DISTANCE: f32 = 6.0;

/// A press on a row that started the wait ([`Current::press`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Press {
    /// The first frame after it, which the connector counts from (iced's
    /// mouse events carry no time); none until that frame.
    at: Option<Instant>,
}

/// Any press the view hears ([`Current::pressed_any`]): the first level of
/// the double click, Qt's pairing of presses, which knows no rows and no
/// disabled state (probe Q11, amendment 7, A).
#[derive(Clone, Copy, Debug, PartialEq)]
struct LastPress {
    /// The enabled row and column it fell on, where it fell on one.
    place: Option<(usize, usize)>,
    /// Its button; none for a finger.
    button: Option<mouse::Button>,
    /// Where the pointer was, where known.
    point: Option<Point>,
    /// The first frame after it; none until that frame.
    at: Option<Instant>,
    /// Whether it was itself a double-click press: the next press is then
    /// a plain one (K549, K550).
    paired: bool,
}

/// A press a second one pairs with as a double-click press
/// ([`Current::double_candidate`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Candidate {
    pub(crate) place: Option<(usize, usize)>,
    button: Option<mouse::Button>,
    point: Option<Point>,
    /// `timings.double_click_distance_px`, where stated.
    distance: Option<f32>,
    /// Whether the view pairs presses as Qt does ([`RowsLook::qt`]), else
    /// as iced's own click ([`pairing_button`]).
    qt: bool,
}

impl Candidate {
    /// Whether a press with the pointer at `point`, in the window, lies
    /// near enough to this one for a double click, where both places are
    /// known: at most the theme's double-click distance away along each
    /// axis, in logical pixels, as Qt counts its `mouseDoubleClickDistance`
    /// (kde-breeze's 5: probe Q6, K505, 4 and 5 px to the right a double
    /// click, 6 none; probe Q10, K541, K542: 4 right and 4 down a double
    /// click, 6 down none, per axis at scale 2); where the theme states
    /// none, less than iced's own click distance from it
    /// ([`ICED_CLICK_DISTANCE`]).
    fn near(&self, point: Option<Point>) -> bool {
        match (self.point, point) {
            (Some(first), Some(second)) => match self.distance {
                Some(distance) => {
                    (second.x - first.x).abs() <= distance && (second.y - first.y).abs() <= distance
                }
                None => first.distance(second) < ICED_CLICK_DISTANCE,
            },
            _ => true,
        }
    }

    /// Whether `event`, a press with the pointer at `point`, pairs with
    /// this one as a double-click press: by the same button
    /// ([`pairing_button`]), [`Self::near`] it (probe Q10, K537: a press of
    /// another button between breaks the pair).
    pub(crate) fn pairs(&self, event: &Event, point: Option<Point>) -> bool {
        chooses(event, self.qt) && pairing_button(event, self.qt) == self.button && self.near(point)
    }

    /// Whether a double-click press at `place` is a double click: on the
    /// row (a table's: cell) this one fell on (K500); on another it is a
    /// plain press there (K502, K549), and on a disabled row nothing.
    pub(crate) fn takes(&self, place: (usize, usize)) -> bool {
        self.place == Some(place)
    }
}

/// Whether a double click by `event`'s button ends the wait the first
/// press started: the left button's and a finger's do; the right's and
/// the middle's leave it running, the row shown a wait after the first
/// press (probe Q11, K552).
pub(crate) fn double_ends_the_wait(event: &Event) -> bool {
    matches!(press_button(event), Some(mouse::Button::Left) | None)
}

/// How a key ends the wait a press started ([`ends_a_wait`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    /// At once.
    Now,
    /// At the next frame, where the view still holds the focus then: a Tab
    /// the view left to what is round it, which may or may not move the
    /// focus away before it.
    AtTheFrame,
}

/// Where the wait a press on a row started stands at a frame
/// ([`Current::waited`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Waited {
    /// It runs until then.
    Until(Instant),
    /// It ended at this frame: the row current now is shown whole.
    Ended,
}

impl Current {
    /// Where the row last current stands among `rows`.
    fn found(&self, rows: RowSet<'_>) -> Found {
        let Some(row) = self.row else {
            return Found::Kept(None);
        };
        let kept = Found::Kept(Some(row).filter(|row| *row < rows.count));
        let (Some(old), Some(new)) = (self.keys.as_deref(), rows.keys) else {
            return kept;
        };
        let Some(key) = old.get(row).filter(|_| old != new) else {
            return kept;
        };
        let places: HashMap<u64, usize> = new.iter().enumerate().map(|(i, k)| (*k, i)).collect();
        if let Some(at) = places.get(key) {
            return Found::Kept(Some(*at));
        }
        if !old.iter().any(|key| places.contains_key(key)) {
            return Found::Replaced;
        }
        let kept = |(was, key): (usize, &u64)| {
            (places.get(key).copied())
                .filter(|at| rows.enabled(*at))
                .map(|at| (at, was))
        };
        let mut after = old.iter().enumerate().skip(row.saturating_add(1));
        let mut before = old.iter().enumerate().take(row).rev();
        if rows.above {
            return Found::Removed(before.find_map(kept).or_else(|| after.find_map(kept)));
        }
        Found::Removed(after.find_map(kept).or_else(|| before.find_map(kept)))
    }

    /// The current row of a view of `rows`, the one at `selected` chosen,
    /// with the focus `focus`: the chosen row where it is not disabled,
    /// else the row last current where it is still there, else the first
    /// row not disabled where the view holds the focus (also before
    /// [`Self::follow`] has seen the focus an operation gave); none in a
    /// view of no rows or of disabled rows alone, in one a press on no row
    /// gave the focus with none current, and, but the chosen row, where the
    /// rows were replaced or the row last current is no longer there.
    pub(crate) fn row(
        &self,
        selected: Option<usize>,
        rows: RowSet<'_>,
        focus: &Focus,
    ) -> Option<usize> {
        let chosen = selected.filter(|row| rows.enabled(*row));
        let kept = match self.found(rows) {
            Found::Kept(row) => row,
            Found::Removed(row) => row.map(|(at, _)| at),
            Found::Replaced => None,
        };
        let lost = self.row.is_some() && kept.is_none();
        let held = focus.field && focus.window && !self.bare && !lost;
        chosen.or(kept).or_else(|| rows.first().filter(|_| held))
    }

    /// `row` made current.
    pub(crate) fn set(&mut self, row: usize) {
        self.row = Some(row);
        self.bare = false;
    }

    /// No row made current, as before the view first held the focus.
    fn forget(&mut self) {
        self.row = None;
        self.bare = false;
    }

    /// Whether the last [`Self::follow`] left no row current.
    pub(crate) fn is_none(&self) -> bool {
        self.row.is_none()
    }

    /// The Menu key taken with no row current: asks the context menu round
    /// the view to tell it when the menu it opens closes
    /// ([`crate::scale::menu_key_closing`]); the next [`Self::follow`]
    /// after that takes the close as the focus given back, as Qt's view
    /// makes its first item current then, nothing selected (probe Q72,
    /// K1220; K1185).
    pub(crate) fn menu_key_none(&mut self) {
        let closed = Rc::new(Cell::new(false));
        crate::scale::menu_key_closing(Rc::clone(&closed));
        self.menu_closed = Some(closed);
    }

    /// The last press the view heard while the next may still pair with
    /// it as a double-click press, the theme's double-click interval being
    /// `interval`: one less than the interval after it (probe Q6, K500:
    /// counted from press to press, exactly the interval none), a wait
    /// running or not (K504: after a key ended it too), and not itself a
    /// double-click press (probe Q11, K549, K550). The connector
    /// tells by its frames, a frame drawn at the interval's end
    /// ([`Self::waited`]): before the first frame after the press, and
    /// while no frame has been drawn from the interval's end on. None where
    /// the theme states no interval. Where the view pairs presses as iced's
    /// own click does (not `qt`), the interval is iced's
    /// ([`ICED_CLICK_INTERVAL`]), and a press that
    /// was itself a double click pairs with none: the click after a
    /// `Kind::Double` is a `Kind::Triple`, which no widget of iced's that
    /// reads a row's clicks takes as a double click (iced_widget 0.14.2
    /// `mouse_area.rs`: `on_press` at every press, `on_double_click` at a
    /// `Kind::Double` alone), and the one after that a `Kind::Double`
    /// again (`Kind::next`).
    pub(crate) fn double_candidate(
        &self,
        interval: Option<Duration>,
        distance: Option<f32>,
        qt: bool,
    ) -> Option<Candidate> {
        let last = self.last.filter(|last| !last.paired)?;
        let within = match (last.at, self.frame) {
            (Some(at), Some(frame)) => frame < at.checked_add(interval?)?,
            _ => interval.is_some(),
        };
        within.then_some(Candidate {
            place: last.place,
            button: last.button,
            point: last.point,
            distance,
            qt,
        })
    }

    /// Any press the view hears, in it or out of it, on a row, a disabled
    /// row or none, by `button` (none for a finger) with the pointer at
    /// `point`: the press the next pairs with, unless it was itself a
    /// double-click press (`paired`, [`Candidate::pairs`]); `place` the
    /// enabled row and column it fell on (Qt pairs presses whatever they
    /// fall on: probe Q11, amendment 7, A).
    pub(crate) fn pressed_any(
        &mut self,
        place: Option<(usize, usize)>,
        button: Option<mouse::Button>,
        point: Option<Point>,
        paired: bool,
    ) {
        self.last = Some(LastPress {
            place,
            button,
            point,
            at: None,
            paired,
        });
    }

    /// A press on an enabled row that makes no double click, the theme
    /// stating a double-click interval where `timed`: the press scrolls
    /// nothing and starts a wait, anew where one runs, at whose end the row
    /// current then is shown whole, as KDE's list and table views and its
    /// page list do (kde-more.md K303, K348; the ruling on the probes, R1,
    /// as K362 amends it; probe Q1, K464, K466; probe Q6, K501,
    /// K502: a second press that is no double click starts it anew).
    /// Counted from the first frame after the press.
    pub(crate) fn press(&mut self, timed: bool) {
        self.wait = timed;
        self.pressed = Some(Press { at: None });
        self.tabbed = false;
    }

    /// A double click of the left button or a finger on the row the first
    /// press fell on: it ends the wait with nothing shown and starts none
    /// (probe Q6, K501: the row stays part-shown; K465; probe Q11,
    /// K553).
    pub(crate) fn double_clicked(&mut self) {
        self.pressed = None;
        self.unwait();
    }

    /// Ends the wait [`Self::press`] started, where one runs, with no row
    /// shown: at a key ([`ends_a_wait`]) and at any change of its scroll
    /// (K362, K363), and where the theme states no interval.
    pub(crate) fn unwait(&mut self) {
        self.wait = false;
        self.tabbed = false;
    }

    /// Ends the wait a key ends ([`ends_a_wait`]) as `ending` says.
    pub(crate) fn end_by(&mut self, ending: Ending) {
        match ending {
            Ending::Now => self.unwait(),
            Ending::AtTheFrame => self.tabbed = self.wait,
        }
    }

    /// The wait [`Self::press`] started, at a frame drawn at `now`, the
    /// theme's double-click interval `interval` and its wait `wait`
    /// ([`reveal_wait`]), the view holding the focus where `focused`:
    /// [`Waited::Until`] the next frame it needs, at the interval's end
    /// ([`Self::double_candidate`]) or at the wait's, `wait` after the
    /// press;
    /// [`Waited::Ended`] once at the frame where the wait has ended; none
    /// where neither runs, or where a Tab the view left to what is round it
    /// came since the last frame and the view still holds the focus, which
    /// ends the wait with no row shown (K363: any key the focused view
    /// receives).
    pub(crate) fn waited(
        &mut self,
        now: Instant,
        (interval, wait): (Duration, Duration),
        focused: bool,
    ) -> Option<Waited> {
        self.frame = Some(now);
        if std::mem::take(&mut self.tabbed) && focused {
            self.wait = false;
        }
        let double_end = self.last.as_mut().and_then(|last| {
            let at = *last.at.get_or_insert(now);
            at.checked_add(interval)
                .filter(|end| !last.paired && now < *end)
        });
        let end = match self.pressed.as_mut() {
            Some(press) => press.at.get_or_insert(now).checked_add(wait),
            None => None,
        };
        let end = end.filter(|_| self.wait);
        if let Some(end) = end
            && now >= end
        {
            self.wait = false;
            return Some(Waited::Ended);
        }
        match (double_end, end) {
            (Some(double_end), Some(end)) => Some(Waited::Until(double_end.min(end))),
            (double_end, end) => double_end.or(end).map(Waited::Until),
        }
    }

    /// The row made current where the current row was removed, which the
    /// view is to choose, taken: once; with its span from the rows' top at
    /// the place it held before the removal, which the view scrolls into
    /// view (kde-more.md K277 (M5), the ruling's Addendum 2), where the view
    /// laid it out there, for the rows just before the removal (not where
    /// they changed again with no frame drawn between).
    pub(crate) fn take_chosen(&mut self) -> Option<(usize, Option<(f32, f32)>)> {
        let (row, was) = self.chosen.take()?;
        Some((row, was.and_then(|was| self.spans.get(was).copied())))
    }

    /// Whether the current row was removed since the last call: once.
    pub(crate) fn take_removed(&mut self) -> bool {
        std::mem::take(&mut self.removed)
    }

    /// The rows' spans from their top as the view lays them out now, kept
    /// where the rows have keys, with those keys, for [`Self::take_chosen`]
    /// after a change of the rows.
    pub(crate) fn lay(&mut self, spans: impl Iterator<Item = (f32, f32)>) {
        if self.keys.is_some() {
            self.spans.clear();
            self.spans.extend(spans);
            self.laid.clone_from(&self.keys);
        }
    }

    /// The current row after an event, the one at `selected` chosen among
    /// `rows`, with the view's focus `focus` after it: `empty_press` where
    /// the event was a press on no row, `activated` where it was the
    /// window's activation.
    pub(crate) fn follow(
        &mut self,
        selected: Option<usize>,
        rows: RowSet<'_>,
        focus: &Focus,
        (empty_press, activated): (bool, bool),
    ) {
        match self.found(rows) {
            Found::Kept(row) => {
                if self.row.is_some() && row.is_none() {
                    self.bare = true;
                }
                self.row = row;
            }
            Found::Removed(found) => {
                self.row = found.map(|(at, _)| at);
                self.bare = found.is_none();
                self.removed = true;
                let laid = self.laid == self.keys;
                self.chosen = found
                    .filter(|(at, _)| rows.enabled(*at))
                    .map(|(at, was)| (at, laid.then_some(was)));
            }
            Found::Replaced => {
                self.row = None;
                self.bare = true;
            }
        }
        if self.keys.as_deref() != rows.keys {
            self.keys = rows.keys.map(<[u64]>::to_vec);
        }
        if let Some(row) = selected.filter(|row| rows.enabled(*row)) {
            self.set(row);
        }
        let menu_closed = self.menu_closed.as_ref().is_some_and(|closed| closed.get());
        if menu_closed {
            self.menu_closed = None;
        }
        if !focus.field || activated || menu_closed {
            self.bare = false;
        }
        if empty_press && self.row.is_none() {
            self.bare = true;
        }
        self.row = self.row(selected, rows, focus);
    }
}

/// The message a key that makes row `next` current sends in a view of one
/// chosen row, the one at `selected` chosen, with Control held where
/// `control`: `next` chosen where it is not the chosen row; with Control
/// on the chosen row, its choice cleared (none where the view has no
/// `on_deselect`), as Control turns the target's row over in KDE's views
/// selecting one row (kde-more.md K274 (1), K275 (6): Ctrl+Left from a cell
/// of the chosen row deselects it); none where `next` is the chosen row and
/// Control is not held.
pub(crate) fn moved_to<Message>(
    next: usize,
    selected: Option<usize>,
    control: bool,
    on_select: &dyn Fn(usize) -> Message,
    on_deselect: Option<&dyn Fn() -> Message>,
) -> Option<Message> {
    if selected != Some(next) {
        Some(on_select(next))
    } else if control {
        on_deselect.map(|deselect| deselect())
    } else {
        None
    }
}

/// What a key does to the current row of a list or a table: the row to make
/// current and choose, where it chooses one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Move {
    /// The key is not the view's, or the view has no rows.
    Pass,
    /// The key is the view's but moves to where the current row already is,
    /// which it leaves as it is (K271: Up and Home on the first row after
    /// Tab leave it current and unselected).
    Stay,
    /// The row made current and chosen.
    To(usize),
}

/// What `key` does in a view whose current row is `from` (none where a
/// press under the rows gave it the focus), among the rows at `rows`, those
/// `disabled` passed over ([`enabled_target`]), as [`key_target`] says:
/// from no current row every moving key makes the first row not disabled
/// current and chosen (K271: Down, Up, Home, End and Page Down alike; K277
/// (M4): KDE's list makes row 1 current where row 0 is disabled, KDE's
/// table none, a defect not copied); from one, the row it moves to, or
/// nothing where that is the current row itself or no row not disabled is
/// left on its way. `moved` says whether the key moves the current cell
/// along its row, as a table's Home and End do, which in a disabled row
/// does nothing (K277 (M3)).
pub(crate) fn key_move(
    key: (keyboard::key::Named, bool),
    keys: Keys,
    from: Option<usize>,
    (rows, page, grid): (&[Rectangle], Option<f32>, f32),
    disabled: &[bool],
    moved: bool,
) -> Move {
    let count = rows.len();
    let Some(at) = from else {
        return first_enabled(count, disabled).map_or(Move::Pass, Move::To);
    };
    let Some(next) = key_target(key, keys, Some(at), rows, page, grid) else {
        return Move::Pass;
    };
    match enabled_target(key.0, next, Some(at), count, disabled) {
        Some(next) if next != at || moved => Move::To(next),
        _ => Move::Stay,
    }
}

/// Whether `event` presses a row or a view: the left button or a finger,
/// and the right and the middle button too, which a KDE list or table takes
/// as the left one, on a row and on no row (K293, K300), KDE's page list
/// too, also for a double click after a key (K562 to K564).
pub(crate) fn is_press(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left | mouse::Button::Right | mouse::Button::Middle
        )) | Event::Touch(touch::Event::FingerPressed { .. })
    )
}

/// Whether `event` presses a row or a view of the model `qt` names: every
/// press [`is_press`] takes where `qt`; else the left button's and a
/// finger's alone, as iced's own widgets take a press (iced_widget 0.14.2
/// `src/button.rs`, `src/pick_list.rs`: `mouse::Button::Left` and
/// `touch::Event::FingerPressed`).
pub(crate) fn chooses(event: &Event, qt: bool) -> bool {
    if qt {
        is_press(event)
    } else {
        matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        )
    }
}

/// Whether `event` is a press of the right button.
pub(crate) fn is_right_press(event: &Event) -> bool {
    press_button(event) == Some(mouse::Button::Right)
}

/// The button `event` presses, where it presses one: none for a finger.
pub(crate) fn press_button(event: &Event) -> Option<mouse::Button> {
    match event {
        Event::Mouse(mouse::Event::ButtonPressed(button)) => Some(*button),
        _ => None,
    }
}

/// The button a press [`chooses`] by pairs by: under Qt's pairing (`qt`)
/// its own, none for a finger (K537); under iced's own click the left
/// button's for a finger too, as iced_widget 0.14.2 `mouse_area.rs` makes
/// its click of either (`mouse::Click::new(position, mouse::Button::Left,
/// ..)`).
pub(crate) fn pairing_button(event: &Event, qt: bool) -> Option<mouse::Button> {
    if qt {
        press_button(event)
    } else {
        Some(mouse::Button::Left)
    }
}

/// How `event` ends the wait a press started ([`Current::press`]), where it
/// does: any key pressed while the view holds the focus (`focused`), also
/// one that changes nothing, as KDE's list and table (kde-more.md K363),
/// at once; a Tab the view does not take (`taken`) at the next frame, where
/// the view still holds the focus then, as the focus leaving ends none.
pub(crate) fn ends_a_wait(event: &Event, focused: bool, taken: bool) -> Option<Ending> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if focused => {
            let tab = *key == keyboard::Key::Named(keyboard::key::Named::Tab);
            Some(if tab && !taken {
                Ending::AtTheFrame
            } else {
                Ending::Now
            })
        }
        _ => None,
    }
}

/// Whether `event` is one through which the user may scroll a view: the
/// pointer's, a finger's or a key's, not a frame's or the window's, where
/// a view's scroll changes only as its rows change.
pub(crate) fn scrolls(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(_) | Event::Touch(_) | Event::Keyboard(_)
    )
}

/// Whether `event` is a press [`is_press`] takes that the view also keeps
/// from what is round it: the left button's or a finger's. A press of the
/// right or the middle button goes on after the view acted on it, as KDE's
/// view sends its context menu event after the right one (K300; the middle
/// one's going on: not measured), so that a `mouse_area` round the view
/// still has it; and outside the view it takes no focus away (another
/// button's not measured).
pub(crate) fn keeps_press(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
    )
}

/// Whether `event` ends a press the view kept ([`keeps_press`]): the left
/// button's release, or a finger lifted or lost.
pub(crate) fn keeps_release(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
    )
}

/// Whether `event` may take the pointer off the row it pressed: the pointer
/// or a finger moved, or the pointer gone from the window.
pub(crate) fn leaves_a_press(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft)
            | Event::Touch(touch::Event::FingerMoved { .. })
    )
}

/// Whether `event` ends what [`is_press`] began: a release of one of its
/// buttons, or a finger lifted or lost.
pub(crate) fn is_release(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left | mouse::Button::Right | mouse::Button::Middle
        )) | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
    )
}

/// Whether `event` is a press of Space with no modifier.
pub(crate) fn is_space(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Space),
            modifiers,
            ..
        }) if modifiers.is_empty()
    )
}

/// Whether `event` is a press of Space with Control alone.
pub(crate) fn is_control_space(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Space),
            modifiers,
            ..
        }) if *modifiers == keyboard::Modifiers::CTRL
    )
}

/// The message Control with Space sends in a view whose current row is
/// `current`, the one at `selected` chosen: the current row's choice
/// cleared where it is the chosen one (none where the view has no
/// `on_deselect`), else the current row chosen, as Ctrl+Space toggles the
/// current item's selection in a Qt item view, leaving it current
/// (kde-more.md K271 (2), K273 (4)).
pub(crate) fn toggled<Message>(
    current: usize,
    selected: Option<usize>,
    on_select: &dyn Fn(usize) -> Message,
    on_deselect: Option<&dyn Fn() -> Message>,
) -> Option<Message> {
    if selected == Some(current) {
        on_deselect.map(|deselect| deselect())
    } else {
        Some(on_select(current))
    }
}

/// The pointer's states a row is read in: at rest, hovered, pressed.
pub(crate) const POINTER: [WidgetState; 3] =
    [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED];

/// The view's states a row is read in: the view holding the focus, and
/// lacking it.
pub(crate) const VIEW: [WidgetState; 2] = [WidgetState::NONE, WidgetState::UNFOCUSED_VIEW];

/// The states the frame is read in, in the order of [`FrameLook::looks`].
pub(crate) const FRAME: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::FOCUSED,
    WidgetState::FOCUSED.union(WidgetState::HOVER),
];

/// The frame round a view's rows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FrameLook {
    /// By [`FRAME`]: at rest, under the pointer, with the focus, and both.
    pub(crate) looks: [Look; 4],
    /// How the frame goes from one of them to the next.
    moves: Option<PartMoves>,
}

impl FrameLook {
    /// The frame of `r` in the states of [`FRAME`], each asked with `always`
    /// beside it, the part `part` gives for each, at `homes`, with its
    /// transition and its fades at `motion`; dimmed in a disabled view as
    /// [`part_opacity`] says.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] at a state's home where its part is one iced
    /// cannot draw ([`Look::of`]).
    pub(crate) fn of(
        r: &ResolvedTheme,
        always: WidgetState,
        homes: [&'static str; 4],
        motion: (&'static str, &'static str),
        part: impl Fn(WidgetState) -> native_theme::PartStyle,
    ) -> crate::Mapped<Self> {
        let [rest, hovered, focused, both] = homes;
        let [s0, s1, s2, s3] = FRAME;
        let dim = part_opacity(r, always, s0, &part, rest)?;
        let look = |state: WidgetState, home: &'static str| {
            Look::of(&part(state | always), home, None).map(|look| look.at_opacity(dim))
        };
        Ok(Self {
            looks: [
                look(s0, rest)?,
                look(s1, hovered)?,
                look(s2, focused)?,
                look(s3, both)?,
            ],
            moves: PartMoves::of(r, motion, FRAME, |state| part(state | always)),
        })
    }

    /// The frame at rest.
    pub(crate) fn rest(&self) -> &Look {
        let [rest, ..] = &self.looks;
        rest
    }

    /// The frame at `now` of a view with the focus or not, the pointer over
    /// it or not: `way` taken on, the next frame asked for while it runs.
    pub(crate) fn frame<Message>(
        &self,
        way: &mut PartFade,
        (focused, over): (bool, bool),
        now: Instant,
        shell: &mut Shell<'_, Message>,
    ) {
        if way.frame(self.moves.as_ref(), view_frame_state(focused, over), now) {
            shell.request_redraw();
        }
    }

    /// The frame of a view with the focus or not, the pointer over it or
    /// not, as `way` shows it.
    pub(crate) fn look(&self, way: &PartFade, focused: bool, over: bool) -> Look {
        let look = |state| {
            FRAME
                .iter()
                .zip(&self.looks)
                .find_map(|(at, look)| (*at == state).then_some(look))
                .unwrap_or_else(|| self.rest())
                .clone()
        };
        let state = view_frame_state(focused, over);
        way.look(self.moves.as_ref(), state, &look)
            .unwrap_or_else(|| look(state))
    }
}

/// The state of [`FRAME`] of a view with the focus or not, the pointer over
/// it or not.
fn view_frame_state(focused: bool, over: bool) -> WidgetState {
    let [rest, hovered, held, both] = FRAME;
    match (focused, over) {
        (false, false) => rest,
        (false, true) => hovered,
        (true, false) => held,
        (true, true) => both,
    }
}

/// How many states a row is read in: unselected and selected, each in
/// every pointer's and view's state.
pub(crate) const STATES: usize = 2 * POINTER.len() * VIEW.len();

/// The index in [`RowsLook::rows`] of a row selected or not, in the
/// pointer's state `pointer` and the view's `view`, each an index into its
/// table.
pub(crate) fn index_of(selected: bool, pointer: usize, view: usize) -> Option<usize> {
    usize::from(selected)
        .checked_mul(POINTER.len())?
        .checked_add(pointer)?
        .checked_mul(VIEW.len())?
        .checked_add(view)
}

/// One row of a list or a side bar: a label, the caller's element, and an
/// optional icon before it.
pub struct ListRow<'a, Message, Renderer> {
    pub(crate) label: Element<'a, Message, Theme, Renderer>,
    pub(crate) icon: Option<Icon>,
    pub(crate) enabled: bool,
    pub(crate) key: Option<u64>,
}

impl<'a, Message, Renderer> ListRow<'a, Message, Renderer> {
    /// A row of `label`, with no icon, enabled, with no key.
    pub fn new(label: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            enabled: true,
            key: None,
        }
    }

    /// The row's key, which tells a [`super::List`] that rows were added,
    /// removed or reordered: where every row of the list has one and no two
    /// are equal, the list finds its current row again by its key when its
    /// rows change, as a KDE list's current row moves with its item where
    /// rows are added or removed before it and stays where they are added or
    /// removed after it (kde-more.md K275 (7)), and follows its item through
    /// a sort or a move, its choice kept and nothing scrolled (K289). Where the current row's own
    /// row is gone and other rows are kept, the first row not disabled
    /// after it, else, where no row follows, the new last row, is made
    /// current and, where the application names no chosen row, chosen, and
    /// the view scrolls the least that shows wholly the place that row
    /// itself held before the removal (the first row after the removed
    /// rows, or the row before them where none follows), none where that
    /// place is wholly in view, then as far as the rows left allow, as KDE's
    /// views do (K275 (7), K285, K297, K298, K354). The new current row then
    /// stands as many rows above that place as were removed before it: it
    /// can lie out of view above, by one row for one removed above the view,
    /// by n for n, and also where the current row lay below the view and at
    /// least as many rows were removed before it as the view shows whole
    /// (where every row after it is disabled, the nearest enabled row before
    /// it, K777); in a disabled list too (K288);
    /// where none of the rows is kept, none is current until a key (K273
    /// (5)). Where a row has no key or two rows have one, the current row
    /// keeps its number. A side bar's
    /// current row is its chosen one, and its rows' keys tell it nothing.
    #[must_use]
    pub fn key(mut self, key: impl Hash) -> Self {
        self.key = Some(key_of(&key));
        self
    }

    /// The row with `icon` before its label: in the row's icon colour, the
    /// label's where the theme states none, for [`Icon::in_text_color`];
    /// in its own colours for [`Icon::in_own_colors`].
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Whether the row can be chosen, as a Qt item's `ItemIsEnabled` flag
    /// says. A disabled row of an enabled view has its part, highlight,
    /// label and icon asked with `DISABLED` too, never with `SELECTED`,
    /// with `HOVER` under the pointer where the theme states how the view
    /// behaves (`list.interaction`, `sidebar.interaction`: kde-breeze),
    /// elsewhere as away from it; the view's frame is asked as the
    /// view is (kde-more.md K275 (1): KDE's disabled row keeps the view's
    /// ground, with no line, its text in the disabled colour, grey under
    /// the pointer, never drawn selected; its icon Qt's `Disabled` mode,
    /// K304, the grey of K224 with its alpha halved). A press
    /// on it chooses nothing and makes no row current: it gives the view
    /// the focus, and the current row stays as it was (K274 (6), (7), K276
    /// (3)). Up and Down pass over it to the row beyond; Home, End, Page Up
    /// and Page Down, where their row is disabled, go to the nearest row
    /// not disabled from there back toward the current row (K275 (2), KDE's
    /// table; KDE's list does nothing there, a defect not copied). The
    /// focus with no row current makes the first row not disabled current
    /// (K275 (2)). A current row disabled later stays current, ringed
    /// while the view holds the focus by `list.item_focus` asked with
    /// `DISABLED` too, and Space and Control with Space on it choose
    /// nothing (K275 (5)); the other keys go on from it (K275 (5), K277: a
    /// list's Down, Home, End and page keys; K292: Up to the nearest
    /// enabled row above). A side bar's
    /// disabled
    /// row is drawn and passed over alike (K311: KDE's page list draws and
    /// passes over its disabled item as the list does). A control in it
    /// takes no press, no key and no focus, and one that held the focus
    /// loses it.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Whether `disabled`, which holds a flag for each row, marks row `row`
/// disabled; a row past its end is not.
pub(crate) fn is_disabled(disabled: &[bool], row: usize) -> bool {
    disabled.get(row).is_some_and(|off| *off)
}

/// The first of `count` rows not `disabled`.
pub(crate) fn first_enabled(count: usize, disabled: &[bool]) -> Option<usize> {
    (0..count).find(|row| !is_disabled(disabled, *row))
}

/// The row a key `named` whose target is `target` makes current from row
/// `from` among `count` rows, those `disabled` passed over: `target` where
/// it is not disabled; else for Down and Up the nearest row past it in the
/// key's way that is not (K274 (6), K275 (2): Down from row 0 to row 2 past
/// a disabled row 1, Up back to row 0); for the other keys, Home, End and
/// the page keys, the nearest row from the target back toward `from` that
/// is not (K275 (2), KDE's table: Page Up from row 8 to row 4 where rows 0
/// to 3 are disabled; KDE's list does nothing there, a defect not copied);
/// none where there is none. With no row current, Home and Page Up search
/// down from their target and End and Page Down up.
pub(crate) fn enabled_target(
    named: keyboard::key::Named,
    target: usize,
    from: Option<usize>,
    count: usize,
    disabled: &[bool],
) -> Option<usize> {
    use keyboard::key::Named;
    let last = count.checked_sub(1)?;
    let target = target.min(last);
    let enabled = |row: &usize| !is_disabled(disabled, *row);
    let from = from.map_or(
        if matches!(named, Named::End | Named::PageDown) {
            0
        } else {
            last
        },
        |from| from.min(last),
    );
    match named {
        Named::ArrowDown => (target..=last).find(enabled),
        Named::ArrowUp => (0..=target).rev().find(enabled),
        _ if target <= from => (target..=from).find(enabled),
        _ => (from..=target).rev().find(enabled),
    }
}

impl<'a, Message, Renderer> From<Element<'a, Message, Theme, Renderer>>
    for ListRow<'a, Message, Renderer>
{
    fn from(label: Element<'a, Message, Theme, Renderer>) -> Self {
        Self::new(label)
    }
}

/// What a row draws in one state: its own part under the highlight where
/// the theme states one, its highlight and label colour ([`RowLook`]), and
/// its icon's paint.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RowPaint {
    pub(crate) under: Option<Fitted>,
    pub(crate) look: RowLook,
    /// What dims the label and the icon in a disabled view, and in an enabled
    /// one, whose own part is not dimmed with them.
    pub(crate) dim: Dim,
    pub(crate) dim_in_enabled: Dim,
    pub(crate) icon: MarkPaint,
}

impl RowPaint {
    /// The label's colour at the opacity drawn at now, undimmed: the stated
    /// one, else `text`, which has that opacity already.
    pub(crate) fn ink(&self, text: Color) -> Color {
        self.look.text().map_or(text, ink)
    }

    /// What dims the label and the icon in a view `enabled` or not.
    pub(crate) fn dim_in(&self, enabled: bool) -> Dim {
        if enabled {
            self.dim_in_enabled
        } else {
            self.dim
        }
    }

    /// [`Self::ink`] dimmed: the colour the label is drawn in, in a view
    /// `enabled` or not.
    pub(crate) fn label(&self, text: Color, enabled: bool) -> Color {
        self.dim_in(enabled).ink(self.ink(text))
    }
}

/// How far a row's last pixel row stands above its foot, which Page Up
/// measures from: one logical pixel (not measured; the `(KDE K243)` entry,
/// item 4).
const QT_RECT_BOTTOM: f32 = 1.0;

/// The keys a view answers while it holds the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Keys {
    /// Up, Down, Home, End, Page Up and Page Down, a page the whole rows
    /// shown less one, one row where no more than one whole row is shown,
    /// Control changing nothing (K469, K506, K507); Up, Down and Home
    /// choose the first row and End the last where none is chosen; Space and
    /// Ctrl+Space select and unselect the chosen row ([`State::deselected`]).
    SideBar,
    /// Up, Down, Home, End, Page Up and Page Down; [`key_move`] makes the
    /// first row current where none is (K271 (6)).
    List,
    /// A table's that selects rows, as KDE's table was measured to move its
    /// current cell (kde-more.md K271, K296): Up, Down, Page Up and Page
    /// Down move the row; Control
    /// with Home or End chooses the first or the last row; Home and End
    /// alone move the column, which leaves the row as it is; [`key_move`]
    /// makes the first row current where none is.
    Table,
}

/// What a view of rows draws and how it lays them out, read once from the
/// theme.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RowsLook {
    /// The frame.
    pub(crate) frame: FrameLook,
    /// The rows' room inside the frame, top, right, bottom, left: its line
    /// on each side plus its padding where stated.
    pub(crate) inset: [f32; 4],
    /// The corner radius of the frame's inside, which a row's highlight
    /// meets.
    pub(crate) inner_radius: f32,
    /// Each row state, by [`index_of`].
    pub(crate) rows: Vec<RowPaint>,
    /// The current row's frame while the view holds the focus, by
    /// [`focus_index`], where the theme states a fill or a line; in a
    /// disabled view's look, which draws a disabled row of an enabled view,
    /// asked with `DISABLED` too; empty in a view that never holds the
    /// focus.
    pub(crate) focus: Vec<Option<RowLook>>,
    /// How a row goes from one state's look to the next's.
    pub(crate) moves: LayerMoves,
    /// The room between a row's edge and its content.
    pub(crate) content: Padding,
    /// A row's least height, where stated.
    pub(crate) min_height: Option<f32>,
    /// An icon's distance from the row's leading side, where stated; else
    /// it stands at the content's leading edge.
    pub(crate) icon_x: Option<f32>,
    /// An icon's size, where stated; else the svg's own.
    pub(crate) icon_size: Option<f32>,
    /// The space between an icon and its label.
    pub(crate) icon_gap: f32,
    /// What an icon adds to its row's height.
    pub(crate) icon_room: f32,
    /// The space between rows.
    pub(crate) gap: f32,
    /// A section header's colour, where stated.
    pub(crate) header: Option<Color>,
    /// What dims the section headers of a disabled view.
    pub(crate) header_dim: Dim,
    /// The ring round the frame for a focus a pointer gave and one a key
    /// gave.
    pub(crate) ring: Rings,
    /// The ring round the current row, where the theme states a row's focus.
    pub(crate) row_ring: Option<RowRing>,
    /// The context's direction is right to left: the rows are mirrored.
    pub(crate) rtl: bool,
    /// The kind of view, and the keys it answers where [`Self::qt`].
    pub(crate) keys: Keys,
    /// The theme states Qt's item view model (`list.interaction`
    /// `QtItemView`, `sidebar.interaction` `KPageView`): the current row,
    /// its keys, Space, the wait after a press and Qt's pairing of presses.
    /// Else the view has the keys of [`Self::rule`], and without one binds
    /// no key: a press on a row chooses it, the current row is the chosen
    /// one, and a double click is iced's own click's ([`pairing`]).
    pub(crate) qt: bool,
    /// The keys and presses of an interaction stated that is not Qt's.
    pub(crate) rule: Option<Rule>,
    /// Whether a press on the view gives it the focus:
    /// `list.takes_focus_at_press` of a list, as iced's own views where
    /// unstated.
    pub(crate) press_focuses: bool,
    /// `list.selects_at_press` or `sidebar.selects_at_press`: whether a press
    /// on a row chooses it, or its release ([`rule::chooses_at_release`]),
    /// the row held then drawn as at rest.
    pub(crate) selects_at_press: Option<bool>,
    /// The double-click interval of a press on a row ([`pairing`]).
    pub(crate) double_click: Option<Duration>,
    /// How far a second press may lie from the first along each axis for a
    /// double click: `timings.double_click_distance_px`
    /// ([`Candidate::near`]).
    pub(crate) double_distance: Option<f32>,
    /// How long after a press on a row the row current then is shown
    /// whole ([`reveal_wait`]); none where the theme states none.
    pub(crate) reveal_wait: Option<Duration>,
}

/// `timings.double_click_ms` of `r`, where stated: the double-click
/// interval of a press on a row.
pub(crate) fn double_click(r: &ResolvedTheme) -> Option<Duration> {
    (r.timings.double_click_ms).map(|ms| Duration::from_millis(u64::from(ms)))
}

/// The interval iced's own click counts a second press in as a double
/// click, which [`Current::double_candidate`] ends before its end: at most
/// 300 whole milliseconds after the first (iced_core 0.14.0
/// `mouse::click`, `Click::is_consecutive`: `duration.as_millis() <= 300`,
/// the milliseconds counted down), so less than 301 ms.
const ICED_CLICK_INTERVAL: Duration = Duration::from_millis(301);

/// The double-click interval and distance of a press on a row of a view
/// that runs Qt's item view model where `qt`: `timings.double_click_ms`
/// and `timings.double_click_distance_px` of `r`, where stated (no double
/// click without the interval); else, the view binding no pairing rule of
/// a platform, iced's own click's interval and distance
/// ([`ICED_CLICK_INTERVAL`], [`ICED_CLICK_DISTANCE`]).
pub(crate) fn pairing(r: &ResolvedTheme, qt: bool) -> (Option<Duration>, Option<f32>) {
    if qt {
        (double_click(r), r.timings.double_click_distance_px)
    } else {
        (Some(ICED_CLICK_INTERVAL), None)
    }
}

/// How long after a press on a row a list or a table shows the row current
/// then whole ([`Current::press`]): `UiTimings::row_reveal_wait_ms` of `r`
/// (KDE's interval + 100 ms, probe Q6, K503), where the view waits
/// (`waits`: Qt's item view model and AppKit's, [`Rule::waits`]); none
/// where it gives none or the view does not.
pub(crate) fn reveal_wait(r: &ResolvedTheme, waits: bool) -> Option<Duration> {
    r.timings
        .row_reveal_wait_ms()
        .filter(|_| waits)
        .map(|ms| Duration::from_millis(u64::from(ms)))
}

/// A view of `rows` and `headers` drawn in `look`: the frame round a
/// scroll area of the rows, `width` by `height`, its bars in `scroll`
/// while it holds the focus and in `unfocused` (where given) while it
/// lacks it; `on_select` makes the message that chooses a row, and
/// `on_deselect`, where given, the one that clears the choice; `many`,
/// where given, the several rows selected in place of the chosen one
/// ([`super::List::selection`]). Where not `enabled` it answers no press, no key and no turn of the wheel, nor do
/// its rows' elements, and is no Tab stop; its looks are then a disabled
/// view's. A row not enabled ([`ListRow::enabled`]) is drawn in `off`, a
/// disabled view's look. `share`, where given, is the width as a part of the
/// window's ([`share_of_the_window`]), in place of `width`.
pub(crate) struct RowsView<'a, Message, Renderer> {
    pub(crate) look: Arc<RowsLook>,
    pub(crate) off: Arc<RowsLook>,
    pub(crate) rows: Vec<ListRow<'a, Message, Renderer>>,
    pub(crate) headers: Vec<(usize, Element<'a, Message, Theme, Renderer>)>,
    pub(crate) selected: Option<usize>,
    pub(crate) on_select: Box<dyn Fn(usize) -> Message + 'a>,
    pub(crate) on_deselect: Option<Box<dyn Fn() -> Message + 'a>>,
    pub(crate) many: Option<Selection<'a, Message>>,
    pub(crate) width: Length,
    pub(crate) share: Option<SidebarWidth>,
    pub(crate) height: Length,
    pub(crate) id: Option<widget::Id>,
    pub(crate) scroll: ScrollLook,
    pub(crate) unfocused: Option<ScrollLook>,
    pub(crate) enabled: bool,
}

/// The width `share` gives in the window: of the window's width as the
/// innermost [`crate::window_scale`] states it, else of `room`, the width
/// the view is laid in; the share's least width where neither is finite.
fn share_of_the_window(share: SidebarWidth, room: f32) -> f32 {
    let window = crate::scale::window_size().map_or(room, |window| window.width);
    share.in_window(if window.is_finite() { window } else { 0.0 })
}

impl<'a, Message, Renderer> From<RowsView<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + text::Renderer + 'a,
{
    fn from(view: RowsView<'a, Message, Renderer>) -> Self {
        let RowsView {
            look,
            off,
            rows,
            headers,
            selected,
            on_select,
            on_deselect,
            many,
            width,
            share,
            height,
            id,
            scroll,
            unfocused,
            enabled,
        } = view;
        let shared = Rc::new(View {
            disabled: rows.iter().map(|row| !row.enabled).collect(),
            keys: rows
                .iter()
                .map(|row| row.key)
                .collect::<Option<Vec<u64>>>()
                .and_then(distinct),
            ..View::default()
        });
        let on_select: Rc<dyn Fn(usize) -> Message + 'a> = Rc::from(on_select);
        let on_deselect: Option<Rc<dyn Fn() -> Message + 'a>> = on_deselect.map(Rc::from);
        let inner = if width == Length::Shrink && share.is_none() {
            Length::Shrink
        } else {
            Length::Fill
        };
        // GTK's view of several rows is another kind than its list box.
        let mut look = look;
        if let Some(rule) = look
            .rule
            .filter(|rule| many.is_some() && rule.of_view() != *rule)
        {
            Arc::make_mut(&mut look).rule = Some(rule.of_view());
        }
        let count = rows.len();
        let content = Rows {
            rows,
            headers,
            selected,
            on_select: Rc::clone(&on_select),
            on_deselect: on_deselect.clone(),
            many: many.clone(),
            width: inner,
            look: Arc::clone(&look),
            off,
            view: Rc::clone(&shared),
            enabled,
        };
        let tall = if height == Length::Shrink {
            Length::Shrink
        } else {
            Length::Fill
        };
        let area = scroll_with(scroll, Scroll::Vertical, Element::new(content))
            .width(inner)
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
        Element::new(Panel {
            area: area.into(),
            count,
            selected,
            on_select,
            on_deselect,
            many,
            width,
            share,
            height,
            id,
            look,
            view: shared,
            enabled,
        })
    }
}

/// What the view's panel and its rows share: whether the view holds the
/// focus, which its rows' view state and its bars follow, whether the last
/// press fell on a row or on a bar, and, as the panel was last drawn, the
/// frame's inside in the window, where the rows' corners round, the rows'
/// scroll translation, and the current row while the view holds the focus,
/// with whether a key gave it, and whether a side bar's chosen row is drawn
/// unselected ([`State::deselected`]); the row the last press fell on; the
/// row whose selection the last release turned off; the row the last
/// release fell on where the press it ends fell on it too; the keyboard's
/// modifiers, as the panel's [`State`] keeps them; which rows
/// are disabled, a flag a row; the rows' keys, where every row has one and
/// no two are equal; the press a second one makes a double click with now
/// ([`Current::double_candidate`]), and whether the last press made one.
#[derive(Debug, Default)]
struct View {
    focused: Rc<Cell<bool>>,
    hit: Rc<Cell<bool>>,
    pressed_row: Cell<Option<usize>>,
    toggled: Cell<Option<usize>>,
    released: Cell<Option<usize>>,
    /// The row a press now gives the focus, choosing nothing: a right press
    /// ([`Rule::right_press_focuses`]), or one whose release chooses it
    /// ([`Rule::press_makes_current`]).
    focused_row: Cell<Option<usize>>,
    double: Cell<Option<Candidate>>,
    doubled: Cell<bool>,
    frame: Rc<Cell<Rectangle>>,
    /// The frame's fill as drawn, the ground under the rows; none while
    /// the list is drawn at an opacity below 1, the ground then not one
    /// colour.
    ground: Cell<Option<Color>>,
    scrolled: Cell<Vector>,
    current: Cell<Option<(usize, bool)>>,
    deselected: Cell<bool>,
    modifiers: Cell<keyboard::Modifiers>,
    disabled: Vec<bool>,
    keys: Option<Vec<u64>>,
}

impl View {
    /// The flag of every row: `UNFOCUSED_VIEW` in a view that does not hold
    /// the focus.
    fn flag(&self) -> WidgetState {
        unfocused_flag(self.focused.get())
    }
}

/// The flag of a row of a view that holds the focus where `focused`, an
/// entry of [`VIEW`].
pub(crate) fn unfocused_flag(focused: bool) -> WidgetState {
    if focused {
        WidgetState::NONE
    } else {
        WidgetState::UNFOCUSED_VIEW
    }
}

/// The flags of the current row of a view that holds the focus, which a key
/// gave it where `key`, an entry of [`FOCUS`].
pub(crate) fn focus_flags(key: bool) -> WidgetState {
    if key {
        WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE
    } else {
        WidgetState::FOCUSED
    }
}

/// The view as drawn: the frame, its focus and keys, round the scroll area
/// of its [`Rows`].
struct Panel<'a, Message, Renderer> {
    area: Element<'a, Message, Theme, Renderer>,
    count: usize,
    selected: Option<usize>,
    on_select: Rc<dyn Fn(usize) -> Message + 'a>,
    on_deselect: Option<Rc<dyn Fn() -> Message + 'a>>,
    many: Option<Selection<'a, Message>>,
    width: Length,
    share: Option<SidebarWidth>,
    height: Length,
    id: Option<widget::Id>,
    look: Arc<RowsLook>,
    view: Rc<View>,
    enabled: bool,
}

/// The panel's own state: its focus, whether the pointer was over it at the
/// last event, its frame's fades, a list's current row, a side bar's chosen
/// row left unselected, the keyboard's modifiers as the last change of
/// them left them, and the anchor of several selected rows, kept here, as
/// the [`View`] is new at each `view`.
struct State {
    focus: Focus,
    over: bool,
    frame: PartFade,
    current: Current,
    led: Led,
    /// A side bar's chosen row whose selection Ctrl+Space or a Ctrl+click
    /// cleared, leaving it chosen (kde-more.md K278): drawn unselected
    /// while it stays the chosen one.
    deselected: Option<usize>,
    modifiers: keyboard::Modifiers,
    anchor: Anchor,
    /// Whether the last press was a plain one on one of several selected
    /// rows, which its release on that row selects alone
    /// ([`leaves_to_release`]).
    deferred: bool,
    /// The row the rows' ring lay round at the last frame, with its key
    /// where the rows have keys ([`RowRing::row`]).
    ringed: Option<(usize, Option<u64>)>,
}

/// The rows' layout inside the panel's `layout`: the scroll area's
/// content.
pub(crate) fn content(layout: Layout<'_>) -> Option<Layout<'_>> {
    layout
        .children()
        .next()?
        .children()
        .next()?
        .children()
        .next()
}

/// The key of `event` a view answers: a press of Up, Down, Home, End, Page
/// Up or Page Down, repeats too; and whether Control is held with it.
pub(crate) fn view_key(event: &Event) -> Option<(keyboard::key::Named, bool)> {
    use keyboard::key::Named;
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key:
                keyboard::Key::Named(
                    named @ (Named::ArrowUp
                    | Named::ArrowDown
                    | Named::Home
                    | Named::End
                    | Named::PageUp
                    | Named::PageDown),
                ),
            modifiers,
            ..
        }) => Some((*named, modifiers.control())),
        _ => None,
    }
}

/// The press of Left or Right in `event`, repeats too, and whether Control
/// is held with it, as [`view_key`] gives a key, which a list follows only
/// while no row is current (K293, K349), and with one current passes on,
/// changing nothing (probe Q35, K790).
pub(crate) fn side_key(event: &Event) -> Option<(keyboard::key::Named, bool)> {
    use keyboard::key::Named;
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(named @ (Named::ArrowLeft | Named::ArrowRight)),
            modifiers,
            ..
        }) => Some((*named, modifiers.control())),
        _ => None,
    }
}

/// The row `key`, with Control held where `control`, chooses from
/// `selected` among the rows at `rows`, shown in a view `page` high whose
/// rows end in a grid line `grid` wide, for a view answering `keys`: the
/// one above, below, the first, the last, or a page up or down: in a list
/// and a side bar as many rows as the view holds whole, counted from the
/// selected row, less one (kde-more.md K275 (3); K469), in a side bar
/// holding no more than one whole row one row (K506, K507); in a
/// table the row that holds the point
/// one view's height above the selected row's last pixel row, its visual
/// rectangle less the grid line, or below its top, else the first or the
/// last (K296, K472; K274 (1), K275 (2); that the grid line is left out
/// of the rectangle was read in Qt's code, not measured: the
/// `(KDE K243)` entry of claims read in Qt's code); with no row chosen,
/// the first for the keys [`Keys`] says.
pub(crate) fn key_target(
    (key, control): (keyboard::key::Named, bool),
    keys: Keys,
    selected: Option<usize>,
    rows: &[Rectangle],
    page: Option<f32>,
    grid: f32,
) -> Option<usize> {
    use keyboard::key::Named;
    let last = rows.len().checked_sub(1)?;
    let chosen = selected.filter(|at| *at <= last);
    if keys == Keys::Table
        && !control
        && let (Named::Home | Named::End, Some(at)) = (key, chosen)
    {
        return Some(at);
    }
    let paged = matches!(key, Named::PageUp | Named::PageDown);
    let Some(at) = chosen else {
        return match key {
            Named::End if keys == Keys::SideBar => Some(last),
            _ => Some(0),
        };
    };
    let holding = |y: f32| {
        rows.iter()
            .position(|row| row.y <= y && y < row.y + row.height)
    };
    if keys != Keys::Table && paged {
        // A list's page is the whole rows a view holds less one, counted
        // from the current row (kde-more.md K275 (3)), and a side bar's as
        // KDE's page list's (probe Q1, K469: 5 rows of 26 in a view 161
        // high, 1 of 60).
        let (page, row) = (page?, rows.get(at)?);
        if keys == Keys::SideBar && page <= row.height {
            // A side bar showing no more than one whole row moves one row
            // a key (probe Q6, K506, K507: less than one whole row, or
            // exactly one); one whole row and a part gives a page of none,
            // and nothing moves.
            return Some(if key == Named::PageUp {
                at.saturating_sub(1)
            } else {
                at.saturating_add(1).min(last)
            });
        }
        let fits = |top: f32, bottom: f32| bottom - top <= page;
        return Some(if key == Named::PageUp {
            (rows.iter().take(at.saturating_add(1)))
                .position(|above| fits(above.y, row.y + row.height))
                .unwrap_or(at)
        } else {
            (rows.iter())
                .rposition(|below| fits(row.y, below.y + below.height))
                .map_or(at, |below| below.max(at))
        });
    }
    match key {
        Named::Home => Some(0),
        Named::End => Some(last),
        Named::ArrowUp => Some(at.saturating_sub(1)),
        Named::ArrowDown => Some(at.saturating_add(1).min(last)),
        Named::PageUp => page.and_then(|page| {
            rows.get(at)
                .and_then(|row| holding(row.y + row.height - grid - QT_RECT_BOTTOM - page))
                .or(Some(0))
        }),
        Named::PageDown => page.map(|page| {
            rows.get(at)
                .and_then(|row| holding(row.y + page))
                .unwrap_or(last)
        }),
        _ => None,
    }
}

/// The ring `focus` shows of `ring` round `bounds`, drawn in a layer over
/// `viewport`.
pub(crate) fn paint_ring<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    focus: &Focus,
    ring: Rings,
    bounds: Rectangle,
    viewport: Rectangle,
) {
    let (pointer, key) = ring;
    if let Some(ring) = focus.shown(pointer, key) {
        let quads: Vec<_> = [ring.quad(bounds), ring.inner_quad(bounds)]
            .into_iter()
            .flatten()
            .collect();
        if quads.is_empty() {
            return;
        }
        renderer.with_layer(viewport, |renderer| {
            for (quad, background) in quads {
                renderer.fill_quad(quad, background);
            }
        });
    }
}

/// The span `(top, bottom)` of row `row` of the content laid out at
/// `content`, from the content's top: what [`Reveal`] scrolls into view.
pub(crate) fn span_of(content: Rectangle, row: Rectangle) -> (f32, f32) {
    let top = row.y - content.y;
    (top, top + row.height)
}

impl<Message, Renderer> Panel<'_, Message, Renderer> {
    /// What the view's [`Current`] is told of its rows.
    fn rows(&self) -> RowSet<'_> {
        RowSet {
            count: self.count,
            disabled: &self.view.disabled,
            keys: self.view.keys.as_deref(),
            above: self.many.is_some(),
        }
    }

    /// The current row of the view in `state`: a list's [`Current`], and
    /// that of a view under a [`Rule`]; else the chosen row.
    fn current(&self, state: &State) -> Option<usize> {
        if let Some(rule) = self.look.rule {
            let rows = (self.chosen(), self.rows());
            state.led.row(rule, &state.current, rows, &state.focus)
        } else if self.look.qt && self.look.keys == Keys::List {
            state.current.row(self.chosen(), self.rows(), &state.focus)
        } else {
            self.selected.filter(|row| *row < self.count)
        }
    }

    /// [`Self::current`] of a view that holds the focus in `state`, and
    /// whether a key gave it: the row whose frame is drawn.
    fn current_shown(&self, state: &State) -> Option<(usize, bool)> {
        if !(state.focus.field && state.focus.window) {
            return None;
        }
        Some((self.current(state)?, state.focus.by_key))
    }

    /// The row the rows' ring lies round in `state` ([`RowRing::row`]), with
    /// its key where the rows have keys.
    fn ringed(&self, state: &State) -> Option<(usize, Option<u64>)> {
        let ring = self.look.row_ring.as_ref()?;
        let keys = self.view.keys.as_deref();
        let last = (state.ringed).and_then(|last| pressed_among(last, keys, self.count));
        let row = ring.row(&state.focus, self.current(state), last)?;
        Some((row, key_at(keys, row)))
    }

    /// The one chosen row the [`Current`] follows: none where several rows
    /// are selected, whose current row moves by itself.
    fn chosen(&self) -> Option<usize> {
        self.selected.filter(|_| self.many.is_none())
    }

    /// Several selected rows changed as `change` says, the current row
    /// moving from `from` to `to` (a press's row, a key's target): the
    /// message handing over the rows then selected, where they changed; a
    /// change after a removal acting on the rows it hands over
    /// ([`Anchor::removed`]).
    fn select(
        &self,
        anchor: &mut Anchor,
        change: Change,
        (from, to): (Option<usize>, usize),
    ) -> Option<Message> {
        let many = self.many.as_ref()?;
        let handed = anchor.take_handed();
        let now = anchor.apply(
            change,
            (from, to),
            handed.as_ref().unwrap_or(&many.items),
            self.count,
            &self.view.disabled,
        );
        many.changed(&now)
    }

    /// Takes in an event's outcome in a view under `rule`, as
    /// [`Led::follow`] does.
    fn follow_by(&self, rule: Rule, state: &mut State, event: (bool, bool)) {
        let State {
            led,
            current,
            focus,
            ..
        } = state;
        let rows = self.rows();
        let chosen = match &self.many {
            Some(many) => many.first(rows),
            None => self.selected,
        };
        let rows = (self.chosen(), chosen, rows);
        led.follow(rule, current, rows, focus, event);
    }

    /// Takes `event`, a key's, in a view under `rule` that holds the focus,
    /// its rows lying as `laid` says ([`Led::act`]): the row to scroll into
    /// view, with the span to show where that is not the row's own.
    fn key_by(
        &self,
        rule: Rule,
        state: &mut State,
        event: &Event,
        laid: &Laid<'_>,
        shell: &mut Shell<'_, Message>,
    ) -> Option<(usize, Option<(f32, f32)>)> {
        let from = self.current(state);
        let disabled = self.view.disabled.as_slice();
        let (row, change) = match state.led.act(rule, event, from, laid, disabled) {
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
                if let Some(message) = self.select(&mut state.anchor, change, at) {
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
            let message = if self.many.is_some() {
                self.select(&mut state.anchor, change, (from, row))
            } else if change == Change::Toggle {
                let on_deselect = self.on_deselect.as_deref();
                toggled(row, self.selected, &*self.on_select, on_deselect)
            } else {
                (self.selected != Some(row)).then(|| (self.on_select)(row))
            };
            if let Some(message) = message {
                shell.publish(message);
            }
        }
        state.current.set(row);
        shell.capture_event();
        Some((row, laid.span(rule, event, row)))
    }
}

impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer> for Panel<'_, Message, Renderer>
where
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + text::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focus: Focus::default(),
            over: false,
            frame: PartFade::default(),
            current: Current::default(),
            led: Led::default(),
            deselected: None,
            modifiers: keyboard::Modifiers::default(),
            anchor: Anchor::default(),
            deferred: false,
            ringed: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.area)]
    }

    /// The area's tree; a side bar's row left unselected is selected again
    /// where another row is chosen.
    fn diff(&self, tree: &mut Tree) {
        if let Some(state) = state_mut::<State>(tree)
            && state.deselected != self.selected
        {
            state.deselected = None;
        }
        tree.diff_children(std::slice::from_ref(&self.area));
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    /// One node: the scroll area inside the frame's line and padding.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let lines = self.look.frame.rest().line_sides();
        let [top, right, bottom, left] = off_the_line(self.look.inset, lines);
        let width = match self.share {
            Some(share) => Length::Fixed(share_of_the_window(share, limits.max().width)),
            None => self.width,
        };
        let limits = limits.width(width).height(self.height);
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(limits.resolve(width, self.height, Size::ZERO));
        };
        let area = self.area.as_widget_mut().layout(
            child,
            renderer,
            &limits.shrink(Size::new(left + right, top + bottom)),
        );
        let inner = area.size();
        let size = limits.resolve(
            width,
            self.height,
            Size::new(inner.width + left + right, inner.height + top + bottom),
        );
        layout::Node::with_children(size, vec![area.move_to(Point::new(left, top))])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.enabled
            && let Some(state) = state_mut::<State>(tree)
        {
            operation.focusable(self.id.as_ref(), layout.bounds(), &mut state.focus);
            let rows = self.rows();
            match self.look.rule {
                Some(rule) => self.follow_by(rule, state, (false, false)),
                None => {
                    (state.current).follow(self.chosen(), rows, &state.focus, (false, false));
                }
            }
            state.anchor.follow(rows.keys);
        }
        operation.container(self.id.as_ref(), layout.bounds());
        if let Some(child) = tree.children.first_mut() {
            let _ = take_operated(child);
        }
        operation.traverse(&mut |operation| {
            let mut operate = |operation: &mut dyn Operation| {
                if let (Some(child), Some(area)) =
                    (tree.children.first_mut(), layout.children().next())
                {
                    self.area
                        .as_widget_mut()
                        .operate(child, area, renderer, operation);
                }
            };
            if self.enabled {
                operate(operation);
            } else {
                operate_disabled(operation, operate);
            }
        });
        // The application's scroll ends a wait (K362); a change of the
        // rows, which holds the view to them, does not.
        if tree.children.first_mut().is_some_and(take_operated)
            && let Some(state) = state_mut::<State>(tree)
        {
            state.current.unwait();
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
        if !self.enabled {
            state.focus.unfocus();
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
        self.view
            .focused
            .set(state.focus.field && state.focus.window);
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            self.view.current.set(self.current_shown(state));
        }
        self.view.hit.set(false);
        self.view.pressed_row.set(None);
        self.view.toggled.set(None);
        self.view.released.set(None);
        self.view.focused_row.set(None);
        self.view.doubled.set(false);
        self.view
            .deselected
            .set(state.deselected.is_some() && state.deselected == self.selected);
        let candidate = state.current.double_candidate(
            self.look.double_click,
            self.look.double_distance,
            self.look.qt,
        );
        (self.view.double).set(candidate.filter(|first| first.pairs(event, cursor.position())));
        self.view.modifiers.set(state.modifiers);
        let was_captured = shell.is_event_captured();
        let scrolled = tree.children.first().and_then(offset_of);
        if let (Some(child), Some(area)) = (tree.children.first_mut(), layout.children().next()) {
            self.area.as_widget_mut().update(
                child, event, area, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let moved_by_user = scrolls(event) && tree.children.first().and_then(offset_of) != scrolled;
        // Where the view has a rule, its rows, read at a key alone.
        let key = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        let ruled: Vec<Rectangle> = (content(layout).filter(|_| key && self.look.rule.is_some()))
            .map(|rows| {
                (rows.children().take(self.count))
                    .map(|row| row.bounds())
                    .collect()
            })
            .unwrap_or_default();
        let labels = rule::labels(self.look.rule, event, &ruled, |texts| {
            if let (Some(child), Some(area)) = (tree.children.first_mut(), layout.children().next())
            {
                self.area
                    .as_widget_mut()
                    .operate(child, area, renderer, texts);
            }
        });
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        if moved_by_user {
            state.current.unwait();
        }
        let over = cursor.is_over(layout.bounds());
        let mut reveal = None;
        let mut ended = None;
        let mut empty_press = false;
        if chooses(event, self.look.qt) {
            let kept = keeps_press(event);
            if !over {
                if kept {
                    state.focus.unfocus();
                }
            } else if self.view.hit.get() || !shell.is_event_captured() {
                // On no row: under the rows or on the scroll bar (K273 (2)).
                empty_press = self.view.pressed_row.get().is_none() && !self.view.doubled.get();
                let at_release = self.look.rule.is_some_and(Rule::focuses_at_release);
                if self.look.press_focuses && !(at_release && self.view.hit.get()) {
                    state.focus.focus();
                }
                state.led.pressed();
                if kept {
                    shell.capture_event();
                }
            }
        }
        let pressed = self.view.pressed_row.get();
        let doubled = self.view.doubled.get();
        let activated = matches!(event, Event::Window(window::Event::Focused));
        let list = self.look.qt && self.look.keys == Keys::List;
        let none_current = state.current.is_none();
        // The anchor and the rows a range keeps follow their rows as the
        // current row does, before a pressed row is taken.
        state.anchor.follow(self.view.keys.as_deref());
        if let Some(rule) = self.look.rule {
            self.follow_by(rule, state, (empty_press, activated));
            if state.led.take_entered()
                && !self.selected.is_some_and(|row| row < self.count)
                && let Some(row) = self.current(state)
            {
                shell.publish((self.on_select)(row));
                reveal = Some((row, None));
            }
        } else if list {
            // The rows' keys are followed before a pressed row is taken,
            // whose number is the new rows'.
            let rows = self.rows();
            (state.current).follow(self.chosen(), rows, &state.focus, (empty_press, activated));
            let removed = state.current.take_removed();
            if let Some((row, was)) = state.current.take_chosen() {
                // The row made current in place of a removed one is chosen
                // and shown at the place it held before the removal (K275
                // (7), K277 (M5), the ruling's Addendum 2), where the
                // application names no chosen row and no row is pressed, in
                // a disabled list too (K288); not where several rows are
                // selected, whose row above is made current unselected
                // (K1262).
                if pressed.is_none()
                    && !doubled
                    && self.many.is_none()
                    && !self.selected.is_some_and(|chosen| rows.enabled(chosen))
                {
                    shell.publish((self.on_select)(row));
                    reveal = Some((row, was));
                }
            }
            if let Some(many) = &self.many {
                // Several selected: the rows selected after the current
                // row's removal, followed by their keys, where the
                // application left its own as they were (K1262:
                // `selectionChanged` fires).
                if removed {
                    state.anchor.removed(&many.items);
                }
                state.anchor.hold(&many.items);
            }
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
            && let Some(row) = self.view.released.get()
            && let Some(message) = self.select(&mut state.anchor, Change::Alone, (Some(row), row))
        {
            // The release on the selected row a plain press fell on selects
            // it alone (K446, K474, K1261).
            shell.publish(message);
        }
        if doubled {
            if double_ends_the_wait(event) {
                state.current.double_clicked();
            }
            shell.request_redraw();
        } else if let Some(row) = pressed {
            if let Some(many) = &self.many {
                // Shift and Control count under Qt's item view model, and as
                // a rule reads them.
                let rule = self.look.rule;
                let modifiers = match rule {
                    Some(rule) => rule.press_modifiers(state.modifiers),
                    None if self.look.qt => state.modifiers,
                    None => keyboard::Modifiers::default(),
                };
                let selected = state.anchor.items(&many.items).contains(&row);
                // A plain press on a selected row keeps the selection until
                // its release (K446, K474, K1261), one that chooses at its
                // release has none to keep.
                let defer = self.look.qt
                    && !is_release(event)
                    && leaves_to_release(event, modifiers, selected, false);
                state.deferred = defer;
                let change = match rule {
                    _ if defer => Change::Move,
                    Some(rule) => rule.press_change(event, modifiers, selected),
                    None => press_change(event, modifiers, selected, false),
                };
                // With no row current a range runs from the row at the
                // view's top (K1266: from row 0 unscrolled).
                let from = if none_current {
                    content(layout).and_then(|rows| {
                        let view = layout.children().next()?.children().next()?.bounds();
                        let scrolled = scrolled.unwrap_or(Vector::ZERO);
                        (rows.children()).position(|row| {
                            row.bounds().y + row.bounds().height - scrolled.y > view.y
                        })
                    })
                } else {
                    self.current(state)
                };
                if let Some(message) = self.select(&mut state.anchor, change, (from, row)) {
                    shell.publish(message);
                }
            }
            state.current.set(row);
            let timed = self.look.double_click.is_some() && self.look.reveal_wait.is_some();
            state.current.press(timed);
            if self.look.rule.is_some_and(Rule::reveals_at_once) {
                reveal = Some((row, None));
            }
            if self.look.press_focuses && self.look.rule.is_some_and(Rule::focuses_at_release) {
                state.focus.focus();
            }
            shell.request_redraw();
        } else if let Some(row) = self.view.focused_row.get() {
            state.current.set(row);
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
            let first = self.view.double.get();
            let place = match first {
                Some(first) if doubled => first.place,
                _ => pressed.map(|row| (row, 0)),
            };
            let button = pairing_button(event, self.look.qt);
            (state.current).pressed_any(place, button, cursor.position(), first.is_some());
            if self.look.double_click.is_some() {
                shell.request_redraw();
            }
        }
        let side_bar = self.look.qt && self.look.keys == Keys::SideBar;
        if side_bar && pressed.is_some() {
            // A press selects its row at once, an unselected chosen one with
            // Control too (K447) ...
            state.deselected = None;
        }
        if side_bar && let Some(row) = self.view.toggled.get() {
            // ... and a Ctrl+click on the selected chosen row turns its
            // selection off at its release on the row, leaving it chosen
            // and the page unchanged (kde-more.md K278; probe Q11, K554:
            // the page list's SingleSelection).
            state.deselected = Some(row);
        }
        let held = state.focus.field && state.focus.window && !shell.is_event_captured();
        let disabled = &self.view.disabled;
        if held && side_bar && (is_space(event) || is_control_space(event)) {
            // Ctrl+Space turns the chosen row's selection over, leaving it
            // chosen and the page unchanged (K278); Space selects an
            // unselected one again and sends its choice, the same page, and
            // on a selected one does nothing (K360); on a disabled row
            // neither does anything (K275 (5)).
            if let Some(row) = self.current(state) {
                if !is_disabled(disabled, row) {
                    let control = is_control_space(event);
                    if !control && state.deselected == Some(row) {
                        shell.publish((self.on_select)(row));
                    }
                    state.deselected = (control && state.deselected.is_none()).then_some(row);
                }
                shell.capture_event();
            }
        } else if held && list && (is_space(event) || is_control_space(event)) {
            // Space chooses the current row (K271), several selected rows
            // adding it, a second Space keeping it (K281, K1260);
            // Ctrl+Space toggles the current row's choice,
            // leaving it current; on a disabled row neither does anything
            // (K275 (5)); with none current they do nothing.
            if let Some(row) = self.current(state) {
                let control = is_control_space(event);
                let on_deselect = self.on_deselect.as_deref();
                let message = if is_disabled(disabled, row) {
                    None
                } else if self.many.is_some() {
                    let change = if control { Change::Toggle } else { Change::Add };
                    self.select(&mut state.anchor, change, (Some(row), row))
                } else if control {
                    toggled(row, self.selected, &*self.on_select, on_deselect)
                } else {
                    (Some(row) != self.selected).then(|| (self.on_select)(row))
                };
                if let Some(message) = message {
                    shell.publish(message);
                }
                shell.capture_event();
            }
        } else if held && list && self.many.is_some() && is_select_all(event) {
            // Ctrl+A selects every row not disabled, the current row and
            // the anchor kept (K1173, K281); with no row current too,
            // none made current (K1269).
            let row = self.current(state).unwrap_or_default();
            if let Some(message) = self.select(&mut state.anchor, Change::All, (Some(row), row)) {
                shell.publish(message);
            }
            shell.capture_event();
        }
        // The Menu key opens the context menu round the list at the current
        // row's centre, also out of view, whatever the pointer's place; with
        // none current at the list's middle (kde-more.md K1185; probe Q72,
        // K1218 to K1220); WinUI's Menu key's release and Shift+F10 at the
        // focused row too (windows.md E44), GTK's side bar's keys at the
        // chosen one, and nowhere with none (gnome-rows.md GN-89.14).
        let asked = self.look.rule.is_some_and(|rule| rule.asks_for_menu(event));
        let of_chosen = self.look.rule.is_some_and(Rule::menu_of_the_chosen);
        let at = if of_chosen {
            self.selected.filter(|row| *row < self.count)
        } else {
            self.current(state)
        };
        let asked = asked && !(of_chosen && at.is_none());
        if held && (asked || (list && crate::scale::is_menu_key(event))) {
            let view = layout
                .children()
                .next()
                .and_then(|area| area.children().next())
                .map(|view| view.position());
            let point = match at {
                Some(row) => content(layout)
                    .and_then(|rows| rows.children().nth(row))
                    .zip(view)
                    .map(|(row, view)| {
                        crate::scale::menu_key_item_point(
                            row.bounds(),
                            scrolled.unwrap_or(Vector::ZERO),
                            view,
                        )
                    }),
                None => {
                    if list {
                        state.current.menu_key_none();
                    }
                    Some(crate::scale::menu_key_view_point(layout.bounds()))
                }
            };
            if let Some(point) = point {
                crate::scale::menu_key_at(point);
            }
        }
        // Left and Right make the first row current in a list with none
        // current (K293, K349); a list with a current row passes them on,
        // changing nothing, with Control too (probe Q35, K790).
        let side = side_key(event).filter(|_| {
            list && held && self.current(state).is_none() && !shell.is_event_captured()
        });
        if let Some(named) = view_key(event).or(side).filter(|_| held && self.look.qt) {
            let page = layout
                .children()
                .next()
                .and_then(|area| area.children().next())
                .map(|view| view.bounds().height);
            let rows: Vec<Rectangle> = content(layout)
                .map(|rows| {
                    rows.children()
                        .take(self.count)
                        .map(|row| row.bounds())
                        .collect()
                })
                .unwrap_or_default();
            let from = self.current(state);
            let moved = if list {
                key_move(named, Keys::List, from, (&rows, page, 0.0), disabled, false)
            } else {
                key_target(named, self.look.keys, from, &rows, page, 0.0).map_or(
                    Move::Pass,
                    |next| {
                        enabled_target(named.0, next, from, rows.len(), disabled)
                            .map_or(Move::Stay, Move::To)
                    },
                )
            };
            if let Move::To(next) = moved {
                // Control with the key turns the target's choice over (the
                // ruling on K275 (6)); a list's key never reaches its chosen
                // row, so there it chooses as without (K277: Ctrl+Down and
                // Ctrl+Up; K290: Ctrl+Home, Ctrl+End and the page keys).
                let on_deselect = self.on_deselect.as_deref();
                let control = named.1 && list;
                let message = if self.many.is_some() {
                    // Several selected rows: by Shift and Control (K1173).
                    let change = key_change(key_modifiers(event), false);
                    self.select(&mut state.anchor, change, (from, next))
                } else {
                    moved_to(next, self.selected, control, &*self.on_select, on_deselect)
                };
                if let Some(message) = message {
                    shell.publish(message);
                }
                if Some(next) != from {
                    // A side bar's key chooses and selects the row it
                    // reaches (K278); one that cannot move leaves the row
                    // as it is (K301).
                    state.deselected = None;
                }
                state.current.set(next);
                reveal = Some((next, None));
            }
            if moved != Move::Pass {
                shell.capture_event();
            }
        }
        if let Some(rule) = self.look.rule.filter(|_| held && key)
            && let Some(rows) = content(layout)
        {
            let laid = Laid {
                rows: &ruled,
                content: rows.bounds(),
                view: (layout.children().next())
                    .and_then(|area| area.children().next())
                    .map(|view| moved(view.bounds(), scrolled.unwrap_or(Vector::ZERO))),
                labels: &labels,
                several: self.many.is_some(),
            };
            reveal = self.key_by(rule, state, event, &laid, shell);
        }
        // The rows a removal hands over that no press or key acted on.
        if let Some(many) = &self.many
            && let Some(rows) = state.anchor.take_handed()
            && let Some(message) = many.changed(&rows)
        {
            shell.publish(message);
        }
        if self.look.row_ring.is_some() {
            let by_press = doubled || pressed.or(self.view.focused_row.get()).is_some();
            RowRing::reached(&mut state.focus, event, by_press, reveal.is_some());
        }
        let focus = state.focus;
        self.view.focused.set(focus.field && focus.window);
        if focus != before || over != state.over {
            shell.request_redraw();
        }
        state.over = over;
        (state.focus).come_and_go(event, &stays, shell);
        let taken = !was_captured && shell.is_event_captured();
        if let Some(ending) = ends_a_wait(event, state.focus.field && state.focus.window, taken) {
            state.current.end_by(ending);
        }
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.ringed = self.ringed(state);
            let shown = (focus.field && focus.window, over);
            self.look.frame.frame(&mut state.frame, shown, *now, shell);
            match (self.look.double_click, self.look.reveal_wait) {
                (Some(interval), wait) => {
                    // Where no wait follows a press, the frames still tell
                    // the double click's interval, and a wait another theme
                    // started ends.
                    if wait.is_none() {
                        state.current.unwait();
                    }
                    let times = (interval, wait.unwrap_or_default());
                    match state.current.waited(*now, times, shown.0) {
                        Some(Waited::Until(end)) => shell.request_redraw_at(end),
                        Some(Waited::Ended) => ended = self.current(state).map(|row| (row, None)),
                        None => {}
                    }
                }
                // A theme that states no interval ends a wait another started.
                (None, _) => state.current.unwait(),
            }
        }
        // Where a row's place before a change of the rows is not known, its
        // place now; the row current at the end of a wait after what this
        // event shows.
        let spans: Vec<(f32, f32)> = [reveal, ended]
            .into_iter()
            .flatten()
            .filter_map(|(next, was)| {
                let rows = content(layout)?;
                let row = rows.children().nth(next)?.bounds();
                Some(was.unwrap_or_else(|| span_of(rows.bounds(), row)))
            })
            .collect();
        // The spans of the frame drawn last, laid out anew before a redraw.
        if let Event::Window(window::Event::RedrawRequested(_)) = event
            && let Some(rows) = content(layout)
        {
            let spans = rows.children().take(self.count);
            (state.current).lay(spans.map(|row| span_of(rows.bounds(), row.bounds())));
        }
        if let (false, Some(child), Some(area)) = (
            spans.is_empty(),
            tree.children.first_mut(),
            layout.children().next(),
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
    }

    /// The frame; the scroll area of its rows; the ring round the frame and
    /// the one round the current row.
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
        self.view.focused.set(focused);
        self.view.current.set(self.current_shown(state));
        self.view
            .deselected
            .set(state.deselected.is_some() && state.deselected == self.selected);
        let frame_look = look.frame.look(&state.frame, focused, state.over);
        self.view.ground.set(
            frame_look
                .fill()
                .filter(|_| crate::opacity::current() * frame_look.opacity() >= 1.0),
        );
        let frame = |renderer: &mut Renderer| {
            crate::scale::with_widget(bounds, || {
                paint_part(renderer, bounds, &frame_look);
            });
        };
        // A side bar is K167's page list: its frame a column of its own.
        if look.keys == Keys::SideBar {
            crate::scale::with_frame_column(|| frame(renderer));
        } else {
            frame(renderer);
        }
        if let (Some(child), Some(area)) = (tree.children.first(), layout.children().next()) {
            let lines = look.frame.rest().line_sides();
            self.view
                .frame
                .set(inside(bounds, off_the_line(lines, lines)));
            self.view
                .scrolled
                .set(offset_of(child).unwrap_or(Vector::ZERO));
            self.area
                .as_widget()
                .draw(child, renderer, theme, style, area, cursor, viewport);
        }
        paint_ring(renderer, &state.focus, look.ring, bounds, *viewport);
        let view = layout
            .children()
            .next()
            .and_then(|area| area.children().next())
            .and_then(|view| view.bounds().intersection(viewport));
        if let Some(ring) = &look.row_ring
            && let Some(view) = view
            && let Some((row, _)) = self.ringed(state)
            && let Some(node) = content(layout).and_then(|rows| rows.children().nth(row))
        {
            let Vector { x, y } = self.view.scrolled.get();
            let row = moved(node.bounds(), Vector::new(-x, -y));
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
        match (tree.children.first(), layout.children().next()) {
            (Some(child), Some(area)) => self
                .area
                .as_widget()
                .mouse_interaction(child, area, cursor, viewport, renderer),
            _ => mouse::Interaction::default(),
        }
    }
}

/// The view's rows and section headers, the content of its scroll area.
struct Rows<'a, Message, Renderer> {
    rows: Vec<ListRow<'a, Message, Renderer>>,
    headers: Vec<(usize, Element<'a, Message, Theme, Renderer>)>,
    selected: Option<usize>,
    on_select: Rc<dyn Fn(usize) -> Message + 'a>,
    on_deselect: Option<Rc<dyn Fn() -> Message + 'a>>,
    /// The several rows selected, where given: the [`Panel`] chooses at a
    /// press on a row.
    many: Option<Selection<'a, Message>>,
    width: Length,
    look: Arc<RowsLook>,
    /// The look of a row not enabled: a disabled view's.
    off: Arc<RowsLook>,
    view: Rc<View>,
    enabled: bool,
}

/// The rows' own state: the row the pointer holds pressed, with its key
/// where the rows have keys, what was shown at the last redraw, and the
/// rows' changes of look under way.
struct RowsState {
    pressed: Option<usize>,
    pressed_key: Option<u64>,
    /// The chosen row a Control press fell on while it was selected, whose
    /// selection its release on that row turns off.
    toggles: Option<usize>,
    shown: Option<Shown>,
    fades: LayerFades,
    /// The rows [`Self::fades`] are of ([`same_rows`]).
    of: Option<(usize, u64)>,
}

/// What tells `count` rows of `keys` from others: their count, and the keys
/// in their order where they have any.
pub(crate) fn same_rows(count: usize, keys: Option<&[u64]>) -> (usize, u64) {
    let mut hasher = DefaultHasher::new();
    keys.hash(&mut hasher);
    (count, hasher.finish())
}

/// What a redraw showed: the row hovered, the row pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shown {
    hovered: Option<usize>,
    pressed: Option<usize>,
}

impl<Message, Renderer> Rows<'_, Message, Renderer> {
    /// The row under `cursor`.
    fn row_at(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        layout
            .children()
            .take(self.rows.len())
            .position(|row| cursor.is_over(row.bounds()))
    }

    /// The pointer's state on row `i` in `state`, an index into
    /// [`POINTER`], with the pointer over row `hovered`; a row held that is
    /// stated to be chosen at its release is at rest
    /// ([`RowsLook::selects_at_press`]).
    fn pointer_on(&self, state: &RowsState, i: usize, hovered: Option<usize>) -> usize {
        if state.pressed == Some(i) && hovered == Some(i) {
            if self.look.selects_at_press == Some(false) {
                0
            } else {
                2
            }
        } else if hovered == Some(i) && state.pressed.is_none() {
            1
        } else {
            0
        }
    }

    /// The look of row `i` and whether it is drawn chosen: a disabled
    /// view's look where the row is disabled, never chosen (K275 (1)); a
    /// side bar's chosen row left unselected is drawn unchosen (K278);
    /// each of several selected rows as a lone chosen one (K1172).
    fn look_of(&self, i: usize) -> (&RowsLook, bool) {
        if is_disabled(&self.view.disabled, i) {
            (&self.off, false)
        } else {
            let chosen = match &self.many {
                Some(many) => many.items.contains(&i),
                None => self.selected == Some(i) && !self.view.deselected.get(),
            };
            (&self.look, chosen)
        }
    }

    /// The paint of row `i` in `state`, with the pointer over row `hovered`;
    /// a disabled view's where the row is not enabled.
    fn row_paint(&self, state: &RowsState, i: usize, hovered: Option<usize>) -> Option<&RowPaint> {
        let pointer = self.pointer_on(state, i, hovered);
        let view = usize::from(!self.view.focused.get());
        let (look, selected) = self.look_of(i);
        look.rows.get(index_of(selected, pointer, view)?)
    }

    /// The state row `i` is drawn in, as [`Self::row_paint`] and
    /// [`Self::focus_frame`] take it, and its changes of look.
    fn shown_row(&self, state: &RowsState, i: usize, hovered: Option<usize>) -> ShownRow<'_> {
        let pointer = self.pointer_on(state, i, hovered);
        let (look, selected) = self.look_of(i);
        let off = !self.enabled || is_disabled(&self.view.disabled, i);
        let always = asked(!off);
        let row = row_state(selected, pointer, always, look.qt);
        let current = self.view.current.get().filter(|(current, _)| *current == i);
        ShownRow {
            index: i,
            state: row | self.view.flag(),
            focus: frame_state(row, always, current.map(|(_, key)| key)),
            moves: &look.moves,
        }
    }

    /// The look of a row in `state`.
    fn look_in(&self, state: WidgetState) -> &RowsLook {
        if state.contains(WidgetState::DISABLED) {
            &self.off
        } else {
            &self.look
        }
    }

    /// What tells these rows from others, where they change their looks by
    /// more than a step.
    fn same(&self) -> Option<(usize, u64)> {
        (self.look.moves.any() || self.off.moves.any())
            .then(|| same_rows(self.rows.len(), self.view.keys.as_deref()))
    }

    /// Chooses row `i`, which a press or the release that ends one fell on:
    /// where it is the one chosen row already, Control with the click clears
    /// WinUI's choice (windows.md E40).
    fn choose(&self, i: usize, shell: &mut Shell<'_, Message>) {
        if self.many.is_none() {
            if Some(i) != self.selected {
                shell.publish((self.on_select)(i));
            } else if self.look.rule.is_some_and(Rule::turns_over)
                && self.view.modifiers.get().control()
                && let Some(deselect) = &self.on_deselect
            {
                shell.publish(deselect());
            }
        }
        self.view.pressed_row.set(Some(i));
    }

    /// The row under `cursor` where it is enabled.
    fn enabled_row_at(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        self.row_at(layout, cursor)
            .filter(|row| !is_disabled(&self.view.disabled, *row))
    }

    /// The frame of row `i` in `state`, with the pointer over row
    /// `hovered`, where it is the current row of a view that holds the
    /// focus and the theme states one: a disabled row's asked with
    /// `DISABLED` too (K275 (1), (5)).
    fn focus_frame(&self, state: &RowsState, i: usize, hovered: Option<usize>) -> Option<&RowLook> {
        let (current, key) = self.view.current.get()?;
        if current != i {
            return None;
        }
        let pointer = self.pointer_on(state, i, hovered);
        let (look, selected) = self.look_of(i);
        look.focus
            .get(focus_index(selected, pointer, key)?)?
            .as_ref()
    }
}

/// The item's box of a row laid out at `row`, its label at `label`, in a
/// view whose rows' content stands `content` inside them, mirrored where
/// `rtl`: the row, which with an icon begins the row's leading padding
/// before the label.
fn item_box(
    row: Rectangle,
    label: Rectangle,
    content: Padding,
    icon: bool,
    rtl: bool,
) -> Rectangle {
    if !icon {
        return row;
    }
    let lead = if rtl {
        row.x + row.width - (label.x + label.width) - content.left
    } else {
        label.x - row.x - content.left
    }
    .max(0.0)
    .min(row.width);
    Rectangle {
        x: if rtl { row.x } else { row.x + lead },
        width: row.width - lead,
        ..row
    }
}

impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer> for Rows<'_, Message, Renderer>
where
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<RowsState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(RowsState {
            pressed: None,
            pressed_key: None,
            toggles: None,
            shown: None,
            fades: LayerFades::default(),
            of: self.same(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.rows
            .iter()
            .map(|row| &row.label)
            .chain(self.headers.iter().map(|(_, header)| header))
            .map(Tree::new)
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let children: Vec<&Element<'_, Message, Theme, Renderer>> = self
            .rows
            .iter()
            .map(|row| &row.label)
            .chain(self.headers.iter().map(|(_, header)| header))
            .collect();
        tree.diff_children(&children);
        let count = self.rows.len();
        if let Some(state) = state_mut::<RowsState>(tree) {
            let keys = self.view.keys.as_deref();
            let key = state.pressed_key;
            state.pressed = (state.pressed).and_then(|i| pressed_among((i, key), keys, count));
            state.toggles = state.toggles.and(state.pressed);
            state.shown = None;
            let of = self.same();
            if of != state.of {
                state.fades.clear();
                state.of = of;
            }
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    /// One node per row, the label's node inside it and the icon's after
    /// it, then one per section header, the header's node inside it.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let look = Arc::clone(&self.look);
        let c = look.content;
        let limits = limits.width(self.width);
        let room = limits.max().width;
        let icon_x = look.icon_x.unwrap_or(c.left);
        let text_x = |icon: Option<Size>| match icon {
            Some(size) => icon_x + size.width + look.icon_gap,
            None => c.left,
        };
        let count = self.rows.len();
        let split = count.min(tree.children.len());
        let (row_trees, header_trees) = tree.children.split_at_mut(split);
        let mut rows: Vec<(layout::Node, Option<Size>)> = Vec::with_capacity(count);
        for (row, child) in self.rows.iter_mut().zip(row_trees.iter_mut()) {
            let icon = row.icon.as_ref().map(|icon| match look.icon_size {
                Some(size) => Size::new(size, size),
                None => {
                    let own = renderer.measure_svg(&icon.handle);
                    Size::new(own.width as f32, own.height as f32)
                }
            });
            let label_room = (room - text_x(icon) - c.right).max(0.0);
            let inner = layout::Limits::new(Size::ZERO, Size::new(label_room, f32::INFINITY));
            rows.push((
                row.label.as_widget_mut().layout(child, renderer, &inner),
                icon,
            ));
        }
        let header_room = (room - c.x()).max(0.0);
        let headers: Vec<layout::Node> = self
            .headers
            .iter_mut()
            .zip(header_trees.iter_mut())
            .map(|((_, header), child)| {
                header.as_widget_mut().layout(
                    child,
                    renderer,
                    &layout::Limits::new(Size::ZERO, Size::new(header_room, f32::INFINITY)),
                )
            })
            .collect();
        let natural_row = rows
            .iter()
            .map(|(label, icon)| text_x(*icon) + label.size().width + c.right)
            .chain(headers.iter().map(|h| h.size().width + c.x()))
            .fold(0.0, f32::max);
        let width = limits
            .resolve(self.width, Length::Shrink, Size::new(natural_row, 0.0))
            .width;
        let mirrored = |x: f32, w: f32| if look.rtl { width - x - w } else { x };
        let tall = |content: f32| {
            let height = content + c.y();
            look.min_height.map_or(height, |min| height.max(min))
        };
        let mut y = 0.0;
        // A section header, which a row's least height is not for.
        let place = |node: layout::Node, y: &mut f32| {
            let inner = node.size();
            let height = inner.height + c.y();
            let x = mirrored(c.left, inner.width);
            let placed = layout::Node::with_children(
                Size::new(width, height),
                vec![node.move_to(Point::new(x, c.top))],
            )
            .move_to(Point::new(0.0, *y));
            *y += height + look.gap;
            placed
        };
        let mut headers = headers
            .into_iter()
            .zip(self.headers.iter().map(|(before, _)| *before))
            .peekable();
        let mut row_nodes: Vec<layout::Node> = Vec::with_capacity(count);
        let mut header_nodes: Vec<layout::Node> = Vec::with_capacity(self.headers.len());
        for (i, (label, icon)) in rows.into_iter().enumerate() {
            while let Some((node, _)) = headers.next_if(|(_, before)| *before <= i) {
                header_nodes.push(place(node, &mut y));
            }
            let text = label.size();
            let content = icon.map_or(text.height, |icon| {
                text.height.max(icon.height) + look.icon_room
            });
            let height = tall(content);
            let middle = c.top + (height - c.y()) / 2.0;
            let mut children = vec![label.move_to(Point::new(
                mirrored(text_x(icon), text.width),
                middle - text.height / 2.0,
            ))];
            if let Some(size) = icon {
                children.push(layout::Node::new(size).move_to(Point::new(
                    mirrored(icon_x, size.width),
                    middle - size.height / 2.0,
                )));
            }
            row_nodes.push(
                layout::Node::with_children(Size::new(width, height), children)
                    .move_to(Point::new(0.0, y)),
            );
            y += height + look.gap;
        }
        for (node, _) in headers {
            header_nodes.push(place(node, &mut y));
        }
        row_nodes.extend(header_nodes);
        let end = row_nodes
            .iter()
            .map(|node| {
                let bounds = node.bounds();
                bounds.y + bounds.height
            })
            .fold(0.0, f32::max);
        layout::Node::with_children(Size::new(width, end), row_nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let elements = (self.rows.iter_mut())
            .map(|row| (&mut row.label, !row.enabled))
            .chain(self.headers.iter_mut().map(|(_, header)| (header, false)));
        for (((element, off), child), node) in elements
            .zip(tree.children.iter_mut())
            .zip(layout.children())
        {
            if let Some(content) = node.children().next() {
                let mut operate = |operation: &mut dyn Operation| {
                    element
                        .as_widget_mut()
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
        let elements = (self.rows.iter_mut())
            .map(|row| (&mut row.label, !row.enabled))
            .chain(self.headers.iter_mut().map(|(_, header)| (header, false)));
        for (((element, off), child), node) in elements
            .zip(tree.children.iter_mut())
            .zip(layout.children())
        {
            if off && !reaches_disabled(event) {
                continue;
            }
            if let Some(content) = node.children().next() {
                if off && redraw {
                    // A control in a row disabled since the last frame
                    // loses the focus it held.
                    unfocus_disabled(|operation| {
                        crate::scale::operate_on(
                            element.as_widget_mut(),
                            child,
                            content,
                            renderer,
                            operation,
                        );
                    });
                }
                element.as_widget_mut().update(
                    child, event, content, cursor, renderer, clipboard, shell, viewport,
                );
            }
        }
        // A press on a disabled row falls on no row (K274 (6)).
        let hit = self.enabled_row_at(layout, cursor);
        let at_release = rule::chooses_at_release(self.look.selects_at_press, self.look.rule);
        let of_rule = |kept: fn(Rule) -> bool| at_release && self.look.rule.is_some_and(kept);
        let Some(state) = state_mut::<RowsState>(tree) else {
            return;
        };
        let presses = chooses(event, self.look.qt);
        if !self.enabled || presses {
            // A press anywhere ends the one before, whose release a menu
            // opened meanwhile may have had.
            state.pressed = None;
            state.toggles = None;
        }
        if leaves_a_press(event) && of_rule(Rule::drops_a_left_press) {
            state.pressed = state.pressed.filter(|i| hit == Some(*i));
        }
        if self.enabled && !shell.is_event_captured() {
            if presses {
                state.pressed_key = hit.and_then(|i| key_at(self.view.keys.as_deref(), i));
                let double =
                    (hit.zip(self.view.double.get())).is_some_and(|(i, first)| first.takes((i, 0)));
                if let Some(i) = hit.filter(|_| double) {
                    // A double click: the current row and the choice stay
                    // where they are (probe Q6, K501, K504).
                    state.pressed = Some(i);
                    self.view.hit.set(true);
                    self.view.doubled.set(true);
                    if keeps_press(event) {
                        shell.capture_event();
                    }
                } else if let Some(i) = hit {
                    state.pressed = Some(i);
                    let control = self.view.modifiers.get().control();
                    let selected = self.selected == Some(i)
                        && !self.view.deselected.get()
                        && self.many.is_none();
                    if !(at_release && keeps_press(event)) {
                        self.choose(i, shell);
                    } else if of_rule(Rule::press_makes_current) {
                        self.view.focused_row.set(Some(i));
                    }
                    // Ctrl+click turns the chosen row's selection off and
                    // leaves it current (K271 (3)), at the release on the
                    // row, as KDE's views of one chosen row do
                    // (SingleSelection: probe G6, K447; probe Q11, K554),
                    // as iced's do not: where the view runs Qt's model.
                    state.toggles = (self.look.qt && control && selected).then_some(i);
                    self.view.hit.set(true);
                    if keeps_press(event) {
                        shell.capture_event();
                    }
                }
            } else if is_right_press(event) && self.look.rule.is_some_and(Rule::right_press_focuses)
            {
                self.view.focused_row.set(hit);
            } else if is_release(event) && state.pressed.is_some() {
                // GTK's list view chooses the row pressed wherever it is let
                // go of (gnome-rows.md GN-89.9).
                let anywhere = of_rule(Rule::press_makes_current);
                self.view
                    .released
                    .set((state.pressed.take()).filter(|i| anywhere || hit == Some(*i)));
                // A cancelled touch is no release: it clears no choice (not
                // measured).
                let lost = matches!(event, Event::Touch(touch::Event::FingerLost { .. }));
                let chosen = self.view.released.get().filter(|_| at_release && !lost);
                if let Some(i) = chosen.filter(|_| keeps_release(event)) {
                    // GTK's row and WinUI's are chosen at the release (GN-29,
                    // windows.md E40), and macOS 27's (macos-rows.md
                    // MAC-57.22).
                    self.choose(i, shell);
                }
                if let Some(i) = state.toggles.take().filter(|i| hit == Some(*i) && !lost) {
                    self.view.toggled.set(Some(i));
                    if let Some(deselect) = &self.on_deselect {
                        shell.publish(deselect());
                    }
                }
                if keeps_release(event) {
                    shell.capture_event();
                }
            }
        }
        let shown = Shown {
            hovered: self.row_at(layout, cursor),
            pressed: state.pressed,
        };
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.shown = Some(shown);
            if self.look.moves.any() || self.off.moves.any() {
                let rows: Vec<ShownRow<'_>> = (layout.children().take(self.rows.len()).enumerate())
                    .filter(|(_, row)| row.bounds().intersection(viewport).is_some())
                    .map(|(i, _)| self.shown_row(state, i, shown.hovered))
                    .collect();
                let rest = self.view.flag();
                if state.fades.frame(rest, &rows, *now) {
                    shell.request_redraw();
                }
            } else {
                state.fades.clear();
            }
        } else if state.shown.is_some_and(|last| last != shown) {
            shell.request_redraw();
        }
    }

    /// The rows, each its own part, highlight, icon and label, and the
    /// section headers, in the view the scroll area shows; a row's
    /// highlight meets the view's edge as the frame's inside. At a corner
    /// of the frame a row's label, icon and focus frame are drawn in a
    /// layer made after its parts ([`over_the_parts`]).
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
        let Some(state) = state_of::<RowsState>(tree) else {
            return;
        };
        let look = &*self.look;
        let clip = *viewport;
        // The rows draw in the scroll area's content coordinates, the
        // window's moved by its translation.
        let frame = moved(self.view.frame.get(), self.view.scrolled.get());
        let hovered = self.row_at(layout, cursor);
        let mut nodes = layout.children();
        let mut children = tree.children.iter();
        for (i, row) in self.rows.iter().enumerate() {
            let (Some(node), Some(child)) = (nodes.next(), children.next()) else {
                break;
            };
            let Some(paint) = self.row_paint(state, i, hovered) else {
                continue;
            };
            let bounds = node.bounds();
            if bounds.intersection(&clip).is_none() {
                continue;
            }
            let way = state.fades.way(
                self.shown_row(state, i, hovered),
                |state| self.look_in(state).rows.get(place_of(state)?),
                |state| (self.look_in(state).focus.get(focus_place_of(state)?)?).as_ref(),
            );
            let (under, highlight) = way.parts(paint);
            if let Some(under) = under {
                under.paint(renderer, bounds, clip, frame, look.inner_radius);
            }
            // Over the frame's fill where nothing lies under the row's
            // highlight, which Qt lays over it ([`crate::scale::with_ground`]),
            // a highlight with corners of its own: one fitted to the frame's
            // round corners may reach past its fill.
            let ground = (self.view.ground.get()).filter(|_| under.is_none() && highlight.corners);
            crate::scale::with_ground(ground, || {
                paint_list_row(
                    renderer,
                    bounds,
                    clip,
                    frame,
                    look.inner_radius,
                    (highlight, None),
                );
            });
            let color = paint.ink(style.text_color);
            let cornered = at_a_frames_corner(bounds, clip, frame, look.inner_radius);
            over_the_parts(renderer, cornered, clip, |renderer| {
                paint.look.paint_bar(renderer, bounds, look.rtl);
                let mut parts = node.children();
                let label = parts.next();
                if let Some(label) = label {
                    row.label.as_widget().draw(
                        child,
                        renderer,
                        theme,
                        &renderer::Style {
                            text_color: paint.label(style.text_color, self.enabled),
                        },
                        label,
                        cursor,
                        &clip,
                    );
                }
                if let (Some(icon), Some(at)) = (&row.icon, parts.next()) {
                    let text = (!icon.own_colors).then_some(color);
                    (paint.dim_in(self.enabled).icon(paint.icon, text)).draw_icon(
                        renderer,
                        &icon.handle,
                        text,
                        at.bounds(),
                        clip,
                    );
                }
                let focus = (way.focus.as_ref()).or_else(|| self.focus_frame(state, i, hovered));
                if let Some(focus) = focus {
                    let item = label.map_or(bounds, |label| {
                        item_box(
                            bounds,
                            label.bounds(),
                            look.content,
                            row.icon.is_some(),
                            look.rtl,
                        )
                    });
                    paint_list_row(
                        renderer,
                        item,
                        clip,
                        frame,
                        look.inner_radius,
                        (&paint.look, Some(focus)),
                    );
                }
            });
        }
        let header_style = renderer::Style {
            text_color: (look.header_dim).ink(look.header.map_or(style.text_color, ink)),
        };
        for ((_, header), (node, child)) in self.headers.iter().zip(nodes.zip(children)) {
            if let Some(content) = node.children().next() {
                header.as_widget().draw(
                    child,
                    renderer,
                    theme,
                    &header_style,
                    content,
                    cursor,
                    &clip,
                );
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
        if self.enabled && self.enabled_row_at(layout, cursor).is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}
