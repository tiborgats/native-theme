//! A right-to-left table's own resize handles (kde-more.md K246): a resizable column's handle
//! stands at its left edge, its logical end, and dragging it resizes that column with its right
//! edge fixed. egui_extras widens only the column left of a line, from its left edge, so from
//! right to left the table keeps each resizable column's width itself, hands egui_extras that
//! width, and senses and draws the handles as egui_extras does its own
//! (egui_extras-0.38.0 `src/table.rs`, `Table::body`). From left to right it does the same where
//! the theme states Qt's header sections (kde-more.md K1085, K1087), whose widths egui_extras
//! cannot lay; else it reads the widths egui_extras laid, so that they go on in the other
//! direction.

use native_theme_egui::egui;

use super::column::{Column, Initial};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// How much narrower than its cells used in the last pass a column without `clip` may be dragged
/// in a pass: egui_extras' own allowance (egui_extras-0.38.0 `src/table.rs`, `Table::body`,
/// `max_shrinkage_per_frame`), so that contents that shrink with their column can follow it.
const MAX_SHRINKAGE_PER_FRAME: f32 = 8.0;

/// What the table keeps of one resizable column from pass to pass.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
enum Own {
    /// Not laid yet: handed to egui_extras as the application gave it, its width read back.
    Unknown,
    /// Laid this inner width, handed as egui_extras' `Column::initial` of it.
    Laid(f32),
    /// Laid this inner width and double-clicked, or given `auto_size_this_frame`, its cells laid
    /// by `Look::each_col`: handed so with `auto_size_this_frame`, so that egui_extras lays its
    /// cells as wide as their contents, and laid as wide as they were in the next pass, the
    /// columns' shift following it from right to left.
    Fit(f32),
    /// Double-clicked, or given `auto_size_this_frame`, but its cells not laid by
    /// `Look::each_col` or its width not known: handed as egui_extras' `Column::auto` sized by
    /// its contents in this pass.
    Fitting,
    /// Sized by egui_extras by its contents the pass before: handed as egui_extras'
    /// `Column::auto`, which lays it that wide, its width read back.
    Fitted,
}

/// How a column is sized by its contents from `own`, whether its cells were measured
/// (`measured`): by the table where they were and its width is known, else by egui_extras.
fn fit(own: Own, measured: bool) -> Own {
    match own {
        Own::Laid(width) | Own::Fit(width) if measured => Own::Fit(width),
        _ => Own::Fitting,
    }
}

/// A drag of a handle: the column it resizes, and its width and the pointer's x where the drag
/// began.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drag {
    column: usize,
    width: f32,
    from: f32,
}

/// The width the drag `drag` gives its column with the pointer at `x`: as wide as at the drag's
/// start and as much wider as the pointer went toward the column's far side since the press,
/// from right to left (`rtl`) left of where it was pressed, from left to right right of it;
/// where the theme states Qt's sections (`qt`, [`Sizes::qt`]) by the whole logical pixels the
/// pointer's place went over, as Qt's `QHeaderView` takes it: from left to right the size at the
/// press plus `r(x) − r(x₀)`, from right to left plus `r(x₀) − r(x)`, `x` and `x₀` the pointer's
/// logical x, not mirrored, `r(v)` being `floor(v + 0.5)` (`HeaderLinePlacement::AliasedClipped`;
/// kde-more.md K1087, 36 of 36 moves at every scale and start, K1118, 108 of 108 right to left:
/// below scale 1 a device pixel moves the edge by 1 or 2).
fn dragged(drag: Drag, x: f32, rtl: bool, qt: bool) -> f32 {
    let whole = |v: f32| (v + 0.5).floor();
    let moved = match (rtl, qt) {
        (true, true) => whole(drag.from) - whole(x),
        (true, false) => drag.from - x,
        (false, true) => whole(x) - whole(drag.from),
        (false, false) => x - drag.from,
    };
    drag.width + moved
}

/// What a table keeps of its columns from pass to pass, in the application's order: with the
/// `serde` feature saved as egui_extras' `serde` saves its widths (`TableState`), but for what
/// it keeps of one pass for the next only ([`Saved`]).
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(into = "Saved", from = "Saved")
)]
pub(super) struct Sizes {
    own: Vec<Own>,
    /// Whether the last pass read from right to left.
    rtl: Option<bool>,
    /// Whether this pass reads in the other direction than the last.
    turned: bool,
    /// Whether a column that does not say is resizable ([`super::Table::resizable`]).
    resizable: bool,
    /// The columns the application gave in the last pass, each resizable or not.
    given: Vec<Column>,
    /// How wide each column's cells laid by `Look::each_col` were in the last pass, their contents
    /// without the cell margins, as egui_extras keeps its `max_used_widths`; none where no cell
    /// was laid so.
    used: Vec<Option<f32>>,
    /// The same of this pass, while its cells are laid.
    using: Vec<Option<f32>>,
    /// The inner widths egui_extras laid the columns at in the last pass that did not measure
    /// them, in the application's order.
    laid: Vec<f32>,
    /// What egui_extras sets aside beside the columns' inner widths but the scroll bar's
    /// allowance, as the last pass that did not measure them laid them: the cell margins and the
    /// lines between the columns, less what the edge cells' margins stick out of the table's
    /// room (egui_extras-0.38.0 `src/table.rs`, `TableBuilder::into_table`, `available_width`
    /// and `column_spacing`); with the allowance, [`Sizes::besides`].
    spacing: Option<f32>,
    /// The vertical scroll bar's allowance, as the last pass that did not measure the columns
    /// laid them (`ScrollStyle::allocated_width`).
    allocated: f32,
    /// Whether egui_extras sets the vertical scroll bar's allowance aside
    /// (`TableBuilder::vscroll`, which the table cannot read): yes where the bar took room, or
    /// where a pass in which egui_extras shared out the room the others leave itself left it;
    /// no where such a pass left none; unknown, egui_extras' own `true`, else. As the application
    /// says from the pass it says it in on ([`Sizes::told`]).
    scrolls: Option<bool>,
    /// Whether egui_extras sets the vertical scroll bar's allowance aside, as the application
    /// gave `TableBuilder::vscroll` to the table ([`super::Table::vscroll`]) in this pass.
    told: Option<bool>,
    /// Whether these were read back from egui's persisted data and egui_extras has laid no
    /// pass since: in that pass it lays the widths it saved as they are, as it shares out the
    /// room the others leave only with the widths its cells used, which it does not save
    /// (egui_extras-0.38.0 `src/table.rs`, `TableState::load`), so whether it sets the scroll
    /// bar's allowance aside is not read from that pass but kept as saved ([`Saved`]).
    restored: bool,
    /// The view's width this pass, which the columns that take the room the others leave share
    /// ([`Sizes::follow`]).
    room: f32,
    /// How much wider the columns are handed in the next pass than laid in this one, where
    /// that was settled after they were laid: a fit, a reset.
    pending: f32,
    /// Whether the application reset the widths in this pass ([`super::Look::reset`]).
    reset: bool,
    drag: Option<Drag>,
    /// Whether the theme lays the columns as Qt's `QHeaderView` lays its sections
    /// (`list.header_line_placement` `AliasedClipped`, kde-more.md K1085), as this pass takes
    /// it ([`Sizes::qt_sections`]): the table then keeps the widths from left to right too
    /// ([`Sizes::owns`]), the room the others leave is shared out in whole logical pixels
    /// ([`stretched`]), and a handle's drag follows the pointer's whole logical pixels in both
    /// directions ([`dragged`], K1087, K1118).
    qt: bool,
}

/// What a table's [`Sizes`] saves with the `serde` feature: the direction it was laid in, each
/// column's width as egui_extras saves its own, but a column that takes the room the others
/// leave ([`fills`]) not laid yet, so that it is shared out of the view it is laid in again, and
/// whether egui_extras sets the scroll bar's allowance aside ([`Sizes::scrolls`]), which the
/// pass after a restart cannot tell.
#[cfg(feature = "serde")]
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Saved {
    own: Vec<Own>,
    rtl: Option<bool>,
    #[serde(default)]
    scrolls: Option<bool>,
}

#[cfg(feature = "serde")]
impl From<Sizes> for Saved {
    fn from(sizes: Sizes) -> Self {
        let count = sizes.given.len();
        let own = sizes
            .own
            .iter()
            .enumerate()
            .map(|(j, own)| match sizes.given.get(j) {
                Some(given) if fills(given, j, count) => Own::Unknown,
                _ => *own,
            })
            .collect();
        Self {
            own,
            rtl: sizes.rtl,
            scrolls: sizes.scrolls,
        }
    }
}

#[cfg(feature = "serde")]
impl From<Saved> for Sizes {
    fn from(saved: Saved) -> Self {
        Self {
            own: saved.own,
            rtl: saved.rtl,
            scrolls: saved.scrolls,
            restored: true,
            ..Self::default()
        }
    }
}

/// How egui_extras laid a right-to-left table's body, read in `Look::body`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Laid {
    /// The columns' inner widths, in the laid order (`TableBody::widths`).
    pub(super) widths: Vec<f32>,
    /// Where the first laid column's cell begins: the body's left edge.
    pub(super) left: f32,
    /// Where the body's rows begin.
    pub(super) top: f32,
    /// What of the body is in view: its scroll area's clip.
    pub(super) clip: egui::Rect,
    /// A cell's left and right margin together.
    pub(super) margin: f32,
    /// How far the edge cells' margins stick out of the table's room together, with
    /// `TableBuilder::edge_margin` off (egui_extras' `outside`).
    pub(super) out: f32,
    /// How far the last laid cell's margin sticks out of the table's room at the right, with
    /// `TableBuilder::edge_margin` off: `out`'s right part.
    pub(super) end_out: f32,
    /// The room the vertical bar takes beside the body.
    pub(super) bar: f32,
    /// The vertical scroll bar's allowance, which egui_extras sets aside where the table
    /// scrolls (`ScrollStyle::allocated_width`).
    pub(super) allocated: f32,
    /// Whether egui_extras measured its columns in this pass, whose widths are not yet theirs.
    pub(super) sizing: bool,
}

impl Laid {
    /// How wide the columns are with their cell margins and the `gap` between two of them, as
    /// egui_extras sums a table's width (`Table::body`, `table_width`).
    pub(super) fn span(&self, gap: f32) -> f32 {
        let mut span = self
            .widths
            .iter()
            .map(|width| width + self.margin)
            .sum::<f32>();
        for _ in self.widths.iter().skip(1) {
            span += gap;
        }
        span
    }
}

/// The id of the handle of the application's column `column` in the table `id`.
fn handle_id(id: egui::Id, column: usize) -> egui::Id {
    id.with("native_theme_resize").with(column)
}

/// The laid place of the application's column `column` of `count`, the same as the application's
/// column of a laid place: from right to left the last is laid first.
fn mirrored(count: usize, column: usize) -> Option<usize> {
    count.checked_sub(column)?.checked_sub(1)
}

/// Whether the application's column `column` of `count`, `given`, has a handle: it is resizable,
/// and not the last column taking the remainder, which egui_extras does not resize either.
fn resizes(given: &Column, column: usize, count: usize) -> bool {
    let last = mirrored(count, column) == Some(0);
    given.resizable == Some(true) && !(last && given.initial == Initial::Remainder)
}

/// Whether the application's column `column` of `count`, `given`, takes the room the others
/// leave in every pass: given so, and with no handle (egui_extras keeps a resizable one's width
/// once laid, `TableState::load`).
fn fills(given: &Column, column: usize, count: usize) -> bool {
    given.initial == Initial::Remainder && !resizes(given, column, count)
}

/// The widths `count` columns get of `left`, the room the others leave them, as Qt's
/// `QHeaderView` shares that room among its stretching sections (kde-more.md K1085): each the
/// same whole number of logical pixels, the remainder `r` one more pixel each to the first `r` in
/// the application's order, from right to left alike (three in 301: 101, 100, 100); of `left`'s
/// whole pixels, none below 0.
fn stretched(left: f32, count: usize) -> Vec<f32> {
    if count == 0 {
        return Vec::new();
    }
    let whole = left.max(0.0).floor();
    let sharers = count as f32;
    let each = (whole / sharers).floor();
    let over = whole - each * sharers;
    (0..count)
        .map(|i| if (i as f32) < over { each + 1.0 } else { each })
        .collect()
}

impl Sizes {
    fn key(id: egui::Id) -> egui::Id {
        id.with("native_theme_sizes")
    }

    /// What the table `id` kept in its last pass; nothing where it kept nothing.
    pub(super) fn load(ctx: &egui::Context, id: egui::Id) -> Self {
        #[cfg(feature = "serde")]
        let kept = ctx.data_mut(|d| d.get_persisted(Self::key(id)));
        #[cfg(not(feature = "serde"))]
        let kept = ctx.data(|d| d.get_temp(Self::key(id)));
        kept.unwrap_or_default()
    }

    pub(super) fn store(mut self, ctx: &egui::Context, id: egui::Id) {
        self.settle_reset();
        #[cfg(feature = "serde")]
        ctx.data_mut(|d| d.insert_persisted(Self::key(id), self));
        #[cfg(not(feature = "serde"))]
        ctx.data_mut(|d| d.insert_temp(Self::key(id), self));
    }

    /// The table's place of the application's column `column`: from right to left the last is
    /// laid first.
    fn place(&self, column: usize) -> Option<usize> {
        if self.rtl == Some(true) {
            mirrored(self.given.len(), column)
        } else {
            Some(column)
        }
    }

    /// Takes whether the theme lays the columns as Qt's sections ([`Sizes::qt`]), before the
    /// table is laid.
    pub(super) fn qt_sections(&mut self, qt: bool) {
        self.qt = qt;
    }

    /// Whether the table keeps the widths of the resizable columns and of those that take the
    /// room the others leave itself, hands egui_extras each one's width, and senses their
    /// handles itself ([`handles`]): from right to left, and from left to right where the theme
    /// states Qt's sections ([`Sizes::qt`]).
    pub(super) fn owns(&self) -> bool {
        self.rtl == Some(true) || self.qt
    }

    /// Whether the application's column `column` is fitted to its contents this pass: double
    /// clicked or given `auto_size_this_frame` ([`Own::Fit`], [`Own::Fitting`]), or sized by
    /// them the pass before ([`Own::Fitted`]).
    pub(super) fn fits(&self, column: usize) -> bool {
        matches!(
            self.own.get(column),
            Some(Own::Fit(_) | Own::Fitting | Own::Fitted)
        )
    }

    /// Asks for the widths to be reset after this pass, as `TableBuilder::reset` resets
    /// egui_extras' own.
    pub(super) fn reset(&mut self) {
        self.reset = true;
    }

    /// After a pass the application reset the widths in: each resizable column is as the
    /// application gives it again, one of a given width that wide in the next pass, within its
    /// range, the columns' shift following it from right to left; one sized by its contents as
    /// egui_extras sizes it anew.
    fn settle_reset(&mut self) {
        if !std::mem::take(&mut self.reset) {
            return;
        }
        let count = self.given.len();
        let rtl = self.rtl == Some(true);
        for (j, (given, own)) in self.given.iter().zip(self.own.iter_mut()).enumerate() {
            if !resizes(given, j, count) {
                continue;
            }
            let laid = self.laid.get(j).copied();
            *own = match (given.initial, laid) {
                (Initial::Width(width), Some(laid)) => {
                    let width = given.within(width);
                    if rtl {
                        self.pending += width - laid;
                    }
                    Own::Laid(width)
                }
                _ => Own::Unknown,
            };
        }
        self.drag = None;
    }

    /// Sizes the table `id`'s resizable columns for this pass, before it is laid, as egui_extras
    /// sizes its own (egui_extras-0.38.0 `src/table.rs`, `Table::body`): the column a held
    /// handle resizes as the drag gives it ([`dragged`]), without `clip` at least as wide as its
    /// cells used in the last pass less [`MAX_SHRINKAGE_PER_FRAME`]; every other one without
    /// `clip` at least as wide as its cells used; each within its range. The columns that take
    /// the room the others leave share `room`, the view's width ([`Sizes::fill`]). How much wider
    /// the columns are than in the last pass.
    pub(super) fn follow(&mut self, ctx: &egui::Context, id: egui::Id, room: f32) -> f32 {
        let held = ctx
            .dragged_id()
            .and_then(|dragged| (0..self.given.len()).find(|&j| handle_id(id, j) == dragged));
        if held.is_none() {
            self.drag = None;
        }
        let rtl = self.rtl == Some(true);
        let pointer = ctx.pointer_latest_pos();
        let count = self.given.len();
        let mut grown = std::mem::take(&mut self.pending);
        for (j, (given, own)) in self.given.iter().zip(self.own.iter_mut()).enumerate() {
            let Own::Laid(width) = *own else {
                continue;
            };
            if !resizes(given, j, count) {
                continue;
            }
            let used = self.used.get(j).copied().flatten().filter(|_| !given.clip);
            let wider = match (held == Some(j), pointer) {
                (true, Some(pointer)) => {
                    let drag = match self.drag {
                        Some(drag) if drag.column == j => drag,
                        _ => Drag {
                            column: j,
                            width,
                            from: ctx
                                .input(|i| i.pointer.press_origin())
                                .map_or(pointer.x, |at| at.x),
                        },
                    };
                    self.drag = Some(drag);
                    let wider = dragged(drag, pointer.x, rtl, self.qt);
                    used.map_or(wider, |used| wider.max(used - MAX_SHRINKAGE_PER_FRAME))
                }
                (true, None) => width,
                (false, _) => used.map_or(width, |used| width.max(used)),
            };
            let wider = given.within(wider);
            *own = Own::Laid(wider);
            grown += wider - width;
        }
        self.room = room;
        grown + self.fill(room)
    }

    /// Sizes the columns that take the room the others leave ([`fills`]) in `room`, the view's
    /// width, as egui_extras shares that room out in the table's (egui_extras-0.38.0
    /// `src/table.rs`, `TableState::load`, and `src/sizing.rs`, `Sizing::to_lengths`): an equal
    /// share each of what the other columns, their margins, the lines between them and the
    /// scroll bar leave, never below 0; a column whose least width (its range's, and without
    /// `clip` what its cells used) is more than that share rounded down takes its least, and the
    /// rest share what is left, where the theme states Qt's sections ([`Sizes::qt`]) in whole
    /// logical pixels as Qt shares it ([`stretched`]); each within its range. A column of a given
    /// width that does not resize counts that width, as egui_extras counts it, the others as kept
    /// or laid. From right to left the table is laid in a room as much wider as it overflows the
    /// view at the left, which egui_extras would share out too, so it gets these widths as they
    /// are. How much wider they are than in the last pass.
    fn fill(&mut self, room: f32) -> f32 {
        let count = self.given.len();
        let Some(besides) = self.besides().filter(|_| self.laid.len() == count) else {
            return 0.0;
        };
        let mut left = room - besides;
        let mut sharing = Vec::new();
        for (j, (given, own)) in self.given.iter().zip(&self.own).enumerate() {
            let laid = self.laid.get(j).copied();
            if fills(given, j, count) {
                let used = self.used.get(j).copied().flatten().filter(|_| !given.clip);
                let least = given.within(f32::NEG_INFINITY);
                let least = used.map_or(least, |used| least.max(used));
                sharing.push((j, least, used));
                continue;
            }
            let resizes = resizes(given, j, count);
            left -= match (*own, given.initial, laid) {
                (Own::Laid(width), _, _) if resizes => width,
                // `TableState::load`: `Size::exact` of the width given
                (_, Initial::Width(width), _) if !resizes => width,
                (_, _, Some(laid)) => laid,
                (_, _, None) => return 0.0,
            };
        }
        if sharing.is_empty() {
            return 0.0;
        }
        let first = (left / sharing.len() as f32).max(0.0).floor();
        let mut sharers = sharing.len();
        for (_, least, _) in &sharing {
            if first < *least {
                left -= least;
                sharers = sharers.saturating_sub(1);
            }
        }
        let share = if sharers == 0 {
            0.0
        } else {
            (left / sharers as f32).max(0.0)
        };
        let mut shares = if self.qt {
            stretched(left, sharers)
        } else {
            Vec::new()
        }
        .into_iter();
        let mut grown = 0.0;
        for (j, least, used) in sharing {
            let share = if first < least {
                share
            } else {
                shares.next().unwrap_or(share)
            };
            let (Some(given), Some(laid), Some(own)) = (
                self.given.get(j),
                self.laid.get(j).copied(),
                self.own.get_mut(j),
            ) else {
                continue;
            };
            let width = given.within(used.map_or(share, |used| share.max(used)));
            *own = Own::Laid(width);
            grown += width - laid;
        }
        grown
    }

    /// Keeps that the application's column `column`'s cell laid this pass used `width`.
    pub(super) fn measured(&mut self, column: usize, width: f32) {
        if let Some(using) = self.using.get_mut(column) {
            *using = Some(using.map_or(width, |used| used.max(width)));
        }
    }

    /// Takes whether this pass reads from right to left (`rtl`), before the table is laid;
    /// whether that turned since the last pass, after which egui_extras' own widths, kept in the
    /// other order, are to be reset (`TableBuilder::reset`). What one direction laid is not
    /// the other's but for the resizable columns' widths, which go on.
    pub(super) fn turn(&mut self, rtl: bool) -> bool {
        self.turned = self.rtl.is_some_and(|was| was != rtl);
        self.rtl = Some(rtl);
        if self.turned {
            let count = self.given.len();
            for (j, (given, own)) in self.given.iter().zip(self.own.iter_mut()).enumerate() {
                *own = match *own {
                    Own::Laid(width) | Own::Fit(width) if resizes(given, j, count) => {
                        Own::Laid(width)
                    }
                    _ => Own::Unknown,
                };
            }
            self.used.clear();
            self.laid.clear();
            self.spacing = None;
            self.pending = 0.0;
            self.drag = None;
        }
        self.turned
    }

    /// Whether the last of the `count` columns laid from left to right is resizable, so that
    /// egui_extras draws its resize line at the table's far edge (`Table::body`, `line_x`): as
    /// the application gave it, the last one taking the remainder not ([`resizes`]); where the
    /// columns were not given through `Look::columns`, as the table says
    /// ([`super::Table::resizable`]); none where the table keeps the widths itself
    /// ([`Sizes::owns`]), which hands egui_extras no column resizable.
    pub(super) fn last_resizes(&self, count: usize) -> bool {
        if self.given.len() != count {
            return self.resizable;
        }
        if self.owns() {
            return false;
        }
        let last = count.checked_sub(1);
        last.and_then(|j| self.given.get(j).map(|given| resizes(given, j, count)))
            .unwrap_or(false)
    }

    /// Sets whether a column that does not say is resizable ([`super::Table::resizable`]).
    pub(super) fn resizable(&mut self, resizable: bool) {
        self.resizable = resizable;
    }

    /// Sets whether egui_extras sets the vertical scroll bar's allowance aside, where the
    /// application says ([`super::Table::vscroll`]): from this pass on, before the columns are
    /// laid.
    pub(super) fn vscroll(&mut self, told: Option<bool>) {
        self.told = told;
        if told.is_some() {
            self.scrolls = told;
        }
    }

    /// What egui_extras sets aside beside the columns' inner widths ([`Sizes::spacing`]), with
    /// the scroll bar's allowance where it sets that aside ([`Sizes::scrolls`]); none while no
    /// pass that did not measure the columns was read.
    fn besides(&self) -> Option<f32> {
        let bar = if self.scrolls == Some(false) {
            0.0
        } else {
            self.allocated
        };
        self.spacing.map(|spacing| spacing + bar)
    }

    /// The columns egui_extras takes for `columns`, the application's, in its order, a column
    /// that does not say resizable as [`Sizes::resizable`] says. Where the table keeps the
    /// widths itself ([`Sizes::owns`]) each as given and not resizable to egui_extras, a
    /// resizable one and one that takes the room the others leave, once laid, at the width kept;
    /// else each as given, but in the pass the direction turned in ([`Sizes::turn`]) a resizable
    /// one at the width kept.
    pub(super) fn hand(&mut self, columns: Vec<Column>) -> Vec<egui_extras::Column> {
        let owns = self.owns();
        let turned = self.turned;
        if columns.len() != self.own.len() {
            self.own = vec![Own::Unknown; columns.len()];
            self.used.clear();
            self.laid.clear();
            self.drag = None;
        }
        let resizable = self.resizable;
        self.given = columns
            .iter()
            .map(|given| match given.resizable {
                Some(_) => *given,
                None => given.resizable(resizable),
            })
            .collect();
        let count = self.given.len();
        self.using = vec![None; count];
        // shared out again beside the columns given this pass, as egui_extras lays them: `follow`
        // knew the last pass's only; the shift it settled holds, where the shares take up what a
        // column given another width changed
        if owns {
            let _ = self.fill(self.room);
        }
        let mut handed = Vec::with_capacity(count);
        for (j, ((given, own), asked)) in self
            .given
            .iter()
            .zip(self.own.iter_mut())
            .zip(&columns)
            .enumerate()
        {
            let resizes = resizes(given, j, count);
            if !owns {
                let column = match *own {
                    Own::Laid(width) if turned && resizes => Column {
                        initial: Initial::Width(width),
                        auto_size_this_frame: false,
                        ..*asked
                    },
                    _ => *asked,
                };
                handed.push(column.extras());
                continue;
            }
            if resizes && given.auto_size_this_frame {
                let measured = self.used.get(j).copied().flatten().is_some();
                *own = fit(*own, measured);
            }
            let column = match *own {
                _ if !resizes && !fills(given, j, count) => *given,
                Own::Unknown => *given,
                Own::Laid(width) => Column {
                    initial: Initial::Width(width),
                    auto_size_this_frame: false,
                    ..*given
                },
                Own::Fit(width) => Column {
                    initial: Initial::Width(width),
                    auto_size_this_frame: true,
                    ..*given
                },
                Own::Fitting => Column {
                    initial: Initial::Auto(None),
                    auto_size_this_frame: true,
                    ..*given
                },
                Own::Fitted => Column {
                    initial: Initial::Auto(None),
                    auto_size_this_frame: false,
                    ..*given
                },
            };
            handed.push(column.resizable(false).extras());
        }
        handed
    }

    /// Takes the widths egui_extras laid the columns at in `laid`, in a table `Ui` `width` wide
    /// whose columns are `gap` apart, but in a pass that measured them, and how wide their cells
    /// were; a column sized by its contents in this pass is laid so in the next. What egui_extras
    /// set aside beside the columns ([`Sizes::spacing`]): their margins and the lines between
    /// them (from right to left each column is fixed to egui_extras, its line `gap` wide), less
    /// what the edge cells' margins stick out, and whether it sets the scroll bar's allowance
    /// aside ([`Sizes::scrolls`]), but not from the pass egui_extras lays its saved widths in as
    /// they are ([`Sizes::restored`]). Where the table does not keep the widths itself
    /// ([`Sizes::owns`]) only the resizable columns' widths, which go on where the direction
    /// turns. Whether a column waits for the next pass.
    pub(super) fn read(&mut self, laid: &Laid, (width, gap): (f32, f32)) -> bool {
        let count = self.given.len();
        if laid.widths.len() != count {
            return false;
        }
        let owns = self.owns();
        self.used = std::mem::take(&mut self.using);
        // the pass egui_extras laid its saved widths in, as they are
        let held = !laid.sizing && std::mem::take(&mut self.restored);
        if !laid.sizing {
            self.laid = (0..count)
                .filter_map(|j| self.place(j).and_then(|k| laid.widths.get(k)).copied())
                .collect();
            let lines = count.saturating_sub(1) as f32 * gap;
            let spacing = laid.margin * count as f32 + lines - laid.out;
            if self.told.is_none() && laid.bar > 0.5 {
                self.scrolls = Some(true);
            }
            // where egui_extras shared out the room the others leave itself, what it set aside
            // beyond the columns' spacing is the bar's allowance or nothing
            let fill = |j: usize| self.given.get(j).is_some_and(|g| fills(g, j, count));
            let shared = (0..count).any(fill);
            let kept = (0..count).any(|j| fill(j) && self.own.get(j) != Some(&Own::Unknown));
            let told = self.told.is_some();
            if owns && shared && !kept && !told && !held && laid.allocated > 0.5 {
                let aside = width - laid.widths.iter().sum::<f32>() - spacing;
                if (aside - laid.allocated).abs() < 0.5 {
                    self.scrolls = Some(true);
                } else if aside.abs() < 0.5 {
                    self.scrolls = Some(false);
                }
            }
            self.allocated = laid.allocated;
            self.spacing = Some(spacing);
        }
        let mut waits = false;
        for j in 0..count {
            let width = self.place(j).and_then(|k| laid.widths.get(k)).copied();
            let (Some(given), Some(own)) = (self.given.get(j), self.own.get(j).copied()) else {
                continue;
            };
            let resizes = resizes(given, j, count);
            let sized = resizes || owns && fills(given, j, count);
            let (true, Some(width)) = (sized, width) else {
                continue;
            };
            let used = self.used.get(j).copied().flatten();
            let next = match (own, used) {
                (Own::Fit(was), Some(used)) => {
                    let fitted = given.within(used);
                    self.pending += fitted - was;
                    waits = true;
                    Own::Laid(fitted)
                }
                (Own::Fit(_), None) => Own::Fitting,
                (Own::Fitting, _) => Own::Fitted,
                (own, _) if laid.sizing => own,
                (Own::Unknown | Own::Laid(_) | Own::Fitted, _) => Own::Laid(width),
            };
            waits |= matches!(next, Own::Fitting | Own::Fitted);
            if let Some(own) = self.own.get_mut(j) {
                *own = next;
            }
        }
        waits
    }
}

/// Senses and draws the handles of the table `id` in its `ui` (the splitter's strokes in it), at
/// each resizable column's far edge as egui_extras `laid` the body, from right to left its left
/// edge, from left to right its right one: between two columns in the middle of the gap between
/// them, which the `column` line is as wide as, the outermost column's at `edge`, the table's
/// far edge (from right to left its left one), where the grid has a line of its own there or not
/// (`far`), each across `rows` (the header's top to the body's bottom, or the view's), grown by
/// egui's `resize_grab_radius_side`; a hovered or held one in egui_extras' cursor
/// (`CursorIcon::ResizeColumn`) and drawn by egui's `Ui::resize_line_stroke` as egui_extras
/// draws its own, at rest the column line, under every theme (egui has no right-to-left table
/// whose resize line at rest it could keep; from left to right the table keeps the widths
/// itself only where the theme states Qt's sections, whose resize line at rest is the column
/// line), drawn there already but at the table's far edge where the grid has no line of its
/// own; a double-clicked one sizes its column by its contents. Whether a column waits for the
/// next pass.
pub(super) fn handles(
    ui: &egui::Ui,
    id: egui::Id,
    sizes: &mut Sizes,
    laid: &Laid,
    (edge, far, column): (f32, bool, egui::Stroke),
    rows: egui::Rangef,
) -> bool {
    let gap = column.width;
    let count = sizes.given.len();
    if laid.widths.len() != count {
        return false;
    }
    let rtl = sizes.rtl == Some(true);
    let grab = ui.style().interaction.resize_grab_radius_side;
    let busy = ui.input(|i| i.pointer.any_down() || i.pointer.any_pressed());
    let idle = column;
    let mut waits = false;
    let mut start = laid.left;
    for (k, width) in laid.widths.iter().enumerate() {
        if k > 0 {
            start += gap;
        }
        let end = start + width + laid.margin;
        let j = if rtl { mirrored(count, k) } else { Some(k) };
        let given = j.and_then(|j| sizes.given.get(j).map(|given| (j, given)));
        // the column at the table's far edge: from right to left the first laid, else the last
        let outer = if rtl {
            k == 0
        } else {
            count.checked_sub(1) == Some(k)
        };
        if let Some((j, given)) = given
            && resizes(given, j, count)
        {
            let line = match (outer, rtl) {
                (true, _) => edge,
                (false, true) => start - 0.5 * gap,
                (false, false) => end + 0.5 * gap,
            };
            let rect = egui::Rect::from_x_y_ranges(line..=line, rows).expand(grab);
            let response = ui.interact(rect, handle_id(id, j), egui::Sense::click_and_drag());
            let measured = sizes.used.get(j).copied().flatten().is_some();
            if response.double_clicked()
                && let Some(own) = sizes.own.get_mut(j)
            {
                *own = fit(*own, measured);
                waits = true;
            }
            let hover = response.hovered() && !busy;
            let held = response.is_pointer_button_down_on();
            if hover || held {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeColumn);
            }
            let state = egui::HighlightState::new(hover, held);
            let stroke = ui.resize_line_stroke(response.id, state, idle);
            // egui_extras draws a column line in every gap between two columns that are not
            // resizable to it (`StripLayout::add`), where the resize line takes its place from
            // left to right, and the table one at the far edge where the grid has one there: at
            // rest that line is the handle's where they are alike
            let drawn = (!outer || far) && stroke == idle;
            if !stroke.is_empty() && !drawn {
                let ends = [egui::pos2(line, rows.min), egui::pos2(line, rows.max)];
                ui.painter().line_segment(ends, stroke);
            }
        }
        start = end;
    }
    waits
}

/// What the table `id` of `from` keeps of its columns, saved and read back into `to`, as egui
/// saves its persisted data when an application ends and reads it when it starts again; an
/// error where `from` keeps nothing under `id`, which would leave `to` a fresh start.
#[cfg(all(test, feature = "serde"))]
pub(crate) fn carried(
    from: &egui::Context,
    to: &egui::Context,
    id: egui::Id,
) -> Result<(), serde_json::Error> {
    use serde::de::Error as _;
    let kept = from
        .data_mut(|d| d.get_persisted::<Sizes>(Sizes::key(id)))
        .ok_or_else(|| serde_json::Error::custom("the table keeps nothing under the id"))?;
    let read: Sizes = serde_json::from_str(&serde_json::to_string(&kept)?)?;
    to.data_mut(|d| d.insert_persisted(Sizes::key(id), read));
    Ok(())
}

#[cfg(test)]
#[cfg(feature = "serde")]
mod tests {
    use super::{Column, Laid, Own, Sizes};
    use native_theme_egui::egui;

    /// With the `serde` feature the widths a table keeps are egui's persisted data, as egui_extras
    /// saves its own (egui_extras-0.38.0 `src/table.rs`, `TableState::store`): saved and read
    /// back, the widths and the direction they were laid in stay, what one pass keeps for the
    /// next does not.
    #[test]
    fn the_kept_widths_are_saved_with_egui_s_persisted_data() -> Result<(), serde_json::Error> {
        let sizes = Sizes {
            own: vec![Own::Laid(70.0), Own::Unknown],
            rtl: Some(true),
            used: vec![Some(12.0), None],
            pending: 3.0,
            ..Sizes::default()
        };
        let read: Sizes = serde_json::from_str(&serde_json::to_string(&sizes)?)?;
        assert_eq!(read.own, sizes.own);
        assert_eq!(read.rtl, sizes.rtl);
        assert_eq!(read.used, Vec::new());
        assert_eq!(read.pending, 0.0);
        let ctx = egui::Context::default();
        let id = egui::Id::unique("table");
        sizes.clone().store(&ctx, id);
        let kept = ctx.data_mut(|d| d.get_persisted::<Sizes>(Sizes::key(id)));
        assert_eq!(kept.map(|kept| kept.own), Some(sizes.own));
        Ok(())
    }

    /// A column that takes the room the others leave is saved not laid, so that it is shared out
    /// of the view it is laid in after the application starts again; a resizable one keeps its
    /// width (review E must-fix 1).
    #[test]
    fn a_column_taking_the_rest_is_saved_unlaid() -> Result<(), serde_json::Error> {
        // the last remainder is not resizable whatever it says (egui_extras' own)
        let given = [
            Column::initial(60.0).resizable(true),
            Column::remainder().resizable(true),
            Column::remainder(),
            Column::remainder().resizable(true),
        ];
        let sizes = Sizes {
            own: vec![
                Own::Laid(70.0),
                Own::Laid(90.0),
                Own::Laid(150.0),
                Own::Laid(150.0),
            ],
            rtl: Some(true),
            given: given.to_vec(),
            ..Sizes::default()
        };
        let read: Sizes = serde_json::from_str(&serde_json::to_string(&sizes)?)?;
        let own = [Own::Laid(70.0), Own::Laid(90.0), Own::Unknown, Own::Unknown];
        assert_eq!(read.own, own);
        Ok(())
    }

    /// Read back after a restart, the table keeps whether egui_extras sets the scroll bar's
    /// allowance aside as it saved it, and does not tell it from the pass egui_extras lays its
    /// saved widths in as they are, which leave by chance just the allowance aside here; the
    /// column that takes the rest is shared out without it (review F minor 3).
    #[test]
    fn a_restarted_table_keeps_whether_the_allowance_is_set_aside() -> Result<(), serde_json::Error>
    {
        let given = [Column::initial(60.0).resizable(true), Column::remainder()];
        let saved = Sizes {
            own: vec![Own::Laid(60.0), Own::Laid(200.0)],
            rtl: Some(true),
            scrolls: Some(false),
            given: given.to_vec(),
            ..Sizes::default()
        };
        let mut sizes: Sizes = serde_json::from_str(&serde_json::to_string(&saved)?)?;
        assert_eq!(sizes.scrolls, Some(false), "saved");
        let _ = sizes.turn(true);
        // a room 300 wide; the cells' margins 2 x 8 and one line 1 wide; an allowance of 10
        let laid = |rest: f32| Laid {
            widths: vec![rest, 60.0],
            left: 0.0,
            top: 0.0,
            clip: egui::Rect::EVERYTHING,
            margin: 8.0,
            out: 0.0,
            end_out: 0.0,
            bar: 0.0,
            allocated: 10.0,
            sizing: false,
        };
        let _ = sizes.hand(given.to_vec());
        let _ = sizes.read(&laid(300.0 - 60.0 - 17.0 - 10.0), (300.0, 1.0));
        assert_eq!(
            sizes.scrolls,
            Some(false),
            "egui_extras' saved widths, as they are"
        );
        let _ = sizes.fill(300.0);
        assert_eq!(sizes.own.get(1), Some(&Own::Laid(300.0 - 60.0 - 17.0)));
        Ok(())
    }
}

#[cfg(test)]
mod sections {
    use super::{Column, Drag, Own, Sizes, dragged, stretched};

    /// kde-more.md K1087: a section 100 wide, its edge dragged from left to right by k device
    /// pixels from x₀ = the edge − 0.5, the edge and the edge + 0.5, is 100 + r(x) − r(x₀): at
    /// 0.75 one device pixel moves it by 1 or 2 logical pixels, at 1 by one. Where the theme does
    /// not state Qt's sections, egui_extras' own, by the pointer's move as it is, from right to
    /// left mirrored.
    #[test]
    fn a_dragged_edge_follows_the_pointers_whole_pixels() {
        let at = |from: f32| Drag {
            column: 0,
            width: 100.0,
            from,
        };
        let s = 0.75_f32;
        let sizes = |from: f32| -> Vec<f32> {
            (1..=4_u8)
                .map(|k| dragged(at(from), from + f32::from(k) / s, false, true))
                .collect()
        };
        assert_eq!(sizes(100.0), vec![101.0, 103.0, 104.0, 105.0]);
        assert_eq!(sizes(99.5), vec![101.0, 102.0, 104.0, 105.0]);
        assert_eq!(sizes(100.5), vec![101.0, 102.0, 104.0, 105.0]);
        for k in 1..=12_u8 {
            let x = 100.0 + f32::from(k);
            assert_eq!(dragged(at(100.0), x, false, true), x, "at 1, {k}");
        }
        let x = 100.0 + 1.0 / s;
        assert_eq!(dragged(at(100.0), x, false, false), 100.0 + (x - 100.0));
        let x = 100.0 - 1.0 / s;
        assert_eq!(dragged(at(100.0), x, true, false), 100.0 + (100.0 - x));
    }

    /// kde-more.md K1118: right to left, the section 100 wide whose moving edge stands at x 200
    /// dragged outward (to the left) by k device pixels from x₀ = 199.5, 200 and 200.5 is
    /// 100 + r(x₀) − r(x), x not mirrored: at 0.75 one device pixel moves it by 1 or 2 logical
    /// pixels, at 1 by one; never between whole pixels.
    #[test]
    fn right_to_left_a_dragged_edge_follows_the_pointers_whole_pixels() {
        let at = |from: f32| Drag {
            column: 0,
            width: 100.0,
            from,
        };
        let s = 0.75_f32;
        let sizes = |from: f32| -> Vec<f32> {
            (1..=4_u8)
                .map(|k| dragged(at(from), from - f32::from(k) / s, true, true))
                .collect()
        };
        assert_eq!(sizes(200.0), vec![101.0, 103.0, 104.0, 105.0]);
        assert_eq!(sizes(199.5), vec![102.0, 103.0, 104.0, 106.0]);
        assert_eq!(sizes(200.5), vec![102.0, 103.0, 104.0, 106.0]);
        for k in 1..=12_u8 {
            let x = 200.0 - f32::from(k);
            assert_eq!(
                dragged(at(200.0), x, true, true),
                100.0 + f32::from(k),
                "at 1, {k}"
            );
        }
    }

    /// Qt's `QHeaderView` shares the room the other sections leave among its stretching ones in
    /// whole logical pixels, the remainder one more pixel each to the first in logical order
    /// (kde-more.md K1085: three at 301, 101, 100, 100).
    #[test]
    fn qt_shares_the_rest_in_whole_pixels_the_remainder_to_the_first() {
        assert_eq!(stretched(301.0, 3), vec![101.0, 100.0, 100.0]);
        assert_eq!(stretched(300.0, 3), vec![100.0, 100.0, 100.0]);
        assert_eq!(stretched(302.0, 3), vec![101.0, 101.0, 100.0]);
        // the room's whole pixels, none below 0, nothing for no column
        assert_eq!(stretched(301.6, 3), vec![101.0, 100.0, 100.0]);
        assert_eq!(stretched(-4.0, 2), vec![0.0, 0.0]);
        assert_eq!(stretched(301.0, 0), Vec::<f32>::new());
    }

    /// Three columns that take the room the others leave, in a room 301 wide with nothing
    /// beside them, where the theme states Qt's sections (`qt`) or not.
    fn shared(qt: bool) -> Vec<Own> {
        let mut sizes = Sizes {
            own: vec![Own::Unknown; 3],
            rtl: Some(false),
            given: vec![Column::remainder(); 3],
            laid: vec![100.0; 3],
            spacing: Some(0.0),
            scrolls: Some(false),
            qt,
            ..Sizes::default()
        };
        let _ = sizes.fill(301.0);
        sizes.own
    }

    /// Where the theme states Qt's sections the table shares the rest as Qt does (K1085); where
    /// it does not, as egui_extras does, an equal share each.
    #[test]
    fn the_rest_is_qts_only_where_the_theme_states_its_sections() {
        let qt = vec![Own::Laid(101.0), Own::Laid(100.0), Own::Laid(100.0)];
        assert_eq!(shared(true), qt);
        assert_eq!(shared(false), vec![Own::Laid(301.0 / 3.0); 3]);
    }
}
