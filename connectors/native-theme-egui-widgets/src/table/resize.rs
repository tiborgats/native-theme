//! A right-to-left table's own resize handles (kde-more.md K246): a resizable column's handle
//! stands at its left edge, its logical end, and dragging it resizes that column with its right
//! edge fixed. egui_extras widens only the column left of a line, from its left edge, so from
//! right to left the table keeps each resizable column's width itself, hands egui_extras that
//! width, and senses and draws the handles as egui_extras does its own
//! (egui_extras-0.38.0 `src/table.rs`, `Table::body`).

use native_theme_egui::egui;

use super::column::{Column, Initial};

/// How much narrower than its cells used in the last pass a column without `clip` may be dragged
/// in a pass: egui_extras' own allowance (egui_extras-0.38.0 `src/table.rs`, `Table::body`,
/// `max_shrinkage_per_frame`), so that contents that shrink with their column can follow it.
const MAX_SHRINKAGE_PER_FRAME: f32 = 8.0;

/// What the table keeps of one resizable column from pass to pass.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Own {
    /// Not laid yet: handed to egui_extras as the application gave it, its width read back.
    Unknown,
    /// Laid this inner width, handed as egui_extras' `Column::initial` of it.
    Laid(f32),
    /// Double-clicked, or given `auto_size_this_frame`: handed as egui_extras' `Column::auto`
    /// sized by its contents in this pass.
    Fit,
    /// Sized by its contents the pass before: handed as egui_extras' `Column::auto`, which lays
    /// it that wide, its width read back.
    Fitted,
}

/// A drag of a handle: the column it resizes, and its width and the pointer's x where the drag
/// began.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drag {
    column: usize,
    width: f32,
    from: f32,
}

/// What a right-to-left table keeps of its columns from pass to pass, in the application's
/// order.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Sizes {
    own: Vec<Own>,
    /// The columns the application gave in the last pass.
    given: Vec<Column>,
    /// How wide each column's cells laid by `Look::each_col` were in the last pass, their contents
    /// without the cell margins, as egui_extras keeps its `max_used_widths`.
    used: Vec<f32>,
    /// The same of this pass, while its cells are laid.
    using: Vec<f32>,
    /// The inner widths egui_extras laid the columns at in the last pass that did not measure
    /// them, in the application's order.
    laid: Vec<f32>,
    /// What egui_extras set aside beside the columns' inner widths in the last pass it shared out
    /// the room the others leave itself: the cell margins, the lines between the columns and
    /// the vertical scroll bar's allowance.
    besides: Option<f32>,
    drag: Option<Drag>,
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
    /// A cell's left and right margin together.
    pub(super) margin: f32,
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

impl Sizes {
    fn key(id: egui::Id) -> egui::Id {
        id.with("native_theme_sizes")
    }

    /// What the table `id` kept in its last pass; nothing where it kept nothing.
    pub(super) fn load(ctx: &egui::Context, id: egui::Id) -> Self {
        ctx.data(|d| d.get_temp(Self::key(id))).unwrap_or_default()
    }

    pub(super) fn store(self, ctx: &egui::Context, id: egui::Id) {
        ctx.data_mut(|d| d.insert_temp(Self::key(id), self));
    }

    /// Sizes the table `id`'s resizable columns for this pass, before it is laid, as egui_extras
    /// sizes its own (egui_extras-0.38.0 `src/table.rs`, `Table::body`): the column a held
    /// handle resizes as wide as at the drag's start and as much wider as the pointer went left
    /// of where it was pressed, without `clip` at least as wide as its cells used in the last pass
    /// less [`MAX_SHRINKAGE_PER_FRAME`]; every other one without `clip` at least as wide as its
    /// cells used; each within its range. The columns that take the room the others leave share
    /// `room`, the view's width ([`Sizes::fill`]). How much wider the columns are than in the
    /// last pass.
    pub(super) fn follow(&mut self, ctx: &egui::Context, id: egui::Id, room: f32) -> f32 {
        let held = ctx
            .dragged_id()
            .and_then(|dragged| (0..self.given.len()).find(|&j| handle_id(id, j) == dragged));
        if held.is_none() {
            self.drag = None;
        }
        let pointer = ctx.pointer_latest_pos();
        let count = self.given.len();
        let mut grown = 0.0;
        for (j, (given, own)) in self.given.iter().zip(self.own.iter_mut()).enumerate() {
            let Own::Laid(width) = *own else {
                continue;
            };
            if !resizes(given, j, count) {
                continue;
            }
            let used = self.used.get(j).copied().filter(|_| !given.clip);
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
                    let wider = drag.width + drag.from - pointer.x;
                    used.map_or(wider, |used| wider.max(used - MAX_SHRINKAGE_PER_FRAME))
                }
                (true, None) => width,
                (false, _) => used.map_or(width, |used| width.max(used)),
            };
            let wider = given.within(wider);
            *own = Own::Laid(wider);
            grown += wider - width;
        }
        grown + self.fill(room)
    }

    /// Sizes the columns that take the room the others leave ([`fills`]) in `room`, the view's
    /// width, as egui_extras shares that room out in the table's (egui_extras-0.38.0
    /// `src/table.rs`, `TableState::load`, and `src/sizing.rs`, `Sizing::to_lengths`): an equal
    /// share each of what the other columns, their margins, the lines between them and the
    /// scroll bar leave, never below 0; a column whose least width (its range's, and without
    /// `clip` what its cells used) is more than that share rounded down takes its least, and the
    /// rest share what is left; each within its range. From right to left the table is laid in a
    /// room as much wider as it overflows the view at the left, which egui_extras would share out
    /// too, so it gets these widths as they are. How much wider they are than in the last pass.
    fn fill(&mut self, room: f32) -> f32 {
        let count = self.given.len();
        let Some(besides) = self.besides.filter(|_| self.laid.len() == count) else {
            return 0.0;
        };
        let mut left = room - besides;
        let mut sharing = Vec::new();
        for (j, (given, own)) in self.given.iter().zip(&self.own).enumerate() {
            let laid = self.laid.get(j).copied();
            if fills(given, j, count) {
                let used = self.used.get(j).copied().filter(|_| !given.clip);
                let least = given.within(f32::NEG_INFINITY);
                let least = used.map_or(least, |used| least.max(used));
                sharing.push((j, least, used));
                continue;
            }
            left -= match (*own, laid) {
                (Own::Laid(width), _) if resizes(given, j, count) => width,
                (_, Some(laid)) => laid,
                (_, None) => return 0.0,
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
        let mut grown = 0.0;
        for (j, _, used) in sharing {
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
            *using = using.max(width);
        }
    }

    /// The columns egui_extras takes for `columns`, the application's, in its order: each as
    /// given and not resizable to egui_extras; a resizable one and one that takes the room the
    /// others leave, once laid, at the width kept.
    pub(super) fn hand(&mut self, columns: Vec<Column>) -> Vec<egui_extras::Column> {
        if columns.len() != self.own.len() {
            self.own = vec![Own::Unknown; columns.len()];
            self.used.clear();
            self.laid.clear();
            self.drag = None;
        }
        self.given = columns;
        let count = self.given.len();
        self.using = vec![0.0; count];
        let mut handed = Vec::with_capacity(count);
        for (j, (given, own)) in self.given.iter().zip(self.own.iter_mut()).enumerate() {
            let resizes = resizes(given, j, count);
            if resizes && given.auto_size_this_frame {
                *own = Own::Fit;
            }
            let column = match *own {
                _ if !resizes && !fills(given, j, count) => *given,
                Own::Unknown => *given,
                Own::Laid(width) => Column {
                    initial: Initial::Width(width),
                    auto_size_this_frame: false,
                    ..*given
                },
                Own::Fit => Column {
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

    /// Takes the widths egui_extras laid the columns at in `laid`, in a table `Ui` `width` wide,
    /// but in a pass that measured them, and how wide their cells were; a column sized by its
    /// contents in this pass is laid so in the next. Where egui_extras shared out the room the
    /// others leave itself, what it set aside beside the columns: the table's width less theirs.
    /// Whether a column waits for the next pass.
    pub(super) fn read(&mut self, laid: &Laid, width: f32) -> bool {
        let count = self.given.len();
        if laid.widths.len() != count {
            return false;
        }
        self.used = std::mem::take(&mut self.using);
        if !laid.sizing {
            self.laid = (0..count)
                .filter_map(|j| mirrored(count, j).and_then(|k| laid.widths.get(k)).copied())
                .collect();
            let filling = (0..count).filter(|&j| {
                self.given
                    .get(j)
                    .is_some_and(|given| fills(given, j, count))
            });
            let mut shared = false;
            let mut kept = false;
            for j in filling {
                shared = true;
                kept |= self.own.get(j) != Some(&Own::Unknown);
            }
            if shared && !kept {
                self.besides = Some(width - laid.widths.iter().sum::<f32>());
            }
        }
        let mut waits = false;
        for (j, (given, own)) in self.given.iter().zip(self.own.iter_mut()).enumerate() {
            let width = mirrored(count, j).and_then(|k| laid.widths.get(k)).copied();
            let sized = resizes(given, j, count) || fills(given, j, count);
            let (true, Some(width)) = (sized, width) else {
                continue;
            };
            *own = match *own {
                Own::Fit => Own::Fitted,
                own if laid.sizing => own,
                Own::Unknown | Own::Laid(_) | Own::Fitted => Own::Laid(width),
            };
            waits |= matches!(*own, Own::Fit | Own::Fitted);
        }
        waits
    }
}

/// Senses and draws the handles of the table `id` in its `ui` (the splitter's strokes in it), at
/// each resizable column's left edge as egui_extras `laid` the body: between two columns in the
/// middle of the gap between them, which the `column` line is as wide as, the first laid
/// column's at the table's `left` edge, each across `rows` (the header's top to the body's
/// bottom, or the view's), grown by egui's `resize_grab_radius_side`; a hovered or held one in
/// egui_extras' cursor (`CursorIcon::ResizeColumn`) and drawn by egui's `Ui::resize_line_stroke`
/// from the table's resize stroke, as egui_extras draws its own, but at rest in a gap where that
/// stroke is the column line egui_extras draws there already; a double-clicked one sizes its
/// column by its contents. Whether a column waits for the next pass.
pub(super) fn handles(
    ui: &egui::Ui,
    id: egui::Id,
    sizes: &mut Sizes,
    laid: &Laid,
    (left, column): (f32, egui::Stroke),
    rows: egui::Rangef,
) -> bool {
    let gap = column.width;
    let count = sizes.given.len();
    if laid.widths.len() != count {
        return false;
    }
    let grab = ui.style().interaction.resize_grab_radius_side;
    let busy = ui.input(|i| i.pointer.any_down() || i.pointer.any_pressed());
    let idle = ui.visuals().table_resize_stroke();
    let mut waits = false;
    let mut start = laid.left;
    for (k, width) in laid.widths.iter().enumerate() {
        if k > 0 {
            start += gap;
        }
        let given = mirrored(count, k).and_then(|j| sizes.given.get(j).map(|given| (j, given)));
        if let Some((j, given)) = given
            && resizes(given, j, count)
        {
            let line = if k == 0 { left } else { start - 0.5 * gap };
            let rect = egui::Rect::from_x_y_ranges(line..=line, rows).expand(grab);
            let response = ui.interact(rect, handle_id(id, j), egui::Sense::click_and_drag());
            if response.double_clicked()
                && let Some(own) = sizes.own.get_mut(j)
            {
                *own = Own::Fit;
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
            // left to right: at rest that line is the handle's where they are alike
            let drawn = k > 0 && stroke == idle && idle == column;
            if !stroke.is_empty() && !drawn {
                let ends = [egui::pos2(line, rows.min), egui::pos2(line, rows.max)];
                ui.painter().line_segment(ends, stroke);
            }
        }
        start += width + laid.margin;
    }
    waits
}
