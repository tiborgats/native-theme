//! A right-to-left table's own resize handles (kde-more.md K246): a resizable column's handle
//! stands at its left edge, its logical end, and dragging it resizes that column with its right
//! edge fixed. egui_extras widens only the column left of a line, from its left edge, so from
//! right to left the table keeps each resizable column's width itself, hands egui_extras that
//! width, and senses and draws the handles as egui_extras does its own
//! (egui_extras-0.38.0 `src/table.rs`, `Table::body`).

use native_theme_egui::egui;

use super::column::{Column, Initial};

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

    /// Follows a drag of one of the table `id`'s handles, before the table is laid: the column
    /// the handle resizes is as wide as at the drag's start, and as much wider as the pointer
    /// went left of where it was pressed, within the column's range. How much wider the columns
    /// are than in the last pass.
    pub(super) fn follow(&mut self, ctx: &egui::Context, id: egui::Id) -> f32 {
        let held = ctx
            .dragged_id()
            .and_then(|dragged| (0..self.given.len()).find(|&j| handle_id(id, j) == dragged));
        let Some(column) = held else {
            self.drag = None;
            return 0.0;
        };
        let (Some(given), Some(Own::Laid(width)), Some(pointer)) = (
            self.given.get(column).copied(),
            self.own.get(column).copied(),
            ctx.pointer_latest_pos(),
        ) else {
            return 0.0;
        };
        let drag = match self.drag {
            Some(drag) if drag.column == column => drag,
            _ => Drag {
                column,
                width,
                from: ctx
                    .input(|i| i.pointer.press_origin())
                    .map_or(pointer.x, |at| at.x),
            },
        };
        self.drag = Some(drag);
        let wider = given.within(drag.width + drag.from - pointer.x);
        if let Some(own) = self.own.get_mut(column) {
            *own = Own::Laid(wider);
        }
        wider - width
    }

    /// The columns egui_extras takes for `columns`, the application's, in its order: each as
    /// given and not resizable to egui_extras; a resizable one, once laid, at the width kept.
    pub(super) fn hand(&mut self, columns: Vec<Column>) -> Vec<egui_extras::Column> {
        if columns.len() != self.own.len() {
            self.own = vec![Own::Unknown; columns.len()];
            self.drag = None;
        }
        self.given = columns;
        let count = self.given.len();
        let mut handed = Vec::with_capacity(count);
        for (j, (given, own)) in self.given.iter().zip(self.own.iter_mut()).enumerate() {
            let resizes = resizes(given, j, count);
            if resizes && given.auto_size_this_frame {
                *own = Own::Fit;
            }
            let column = match *own {
                _ if !resizes => *given,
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

    /// Takes the widths egui_extras laid the resizable columns at in `laid`, but in a pass that
    /// measured them; a column sized by its contents in this pass is laid so in the next.
    /// Whether a column waits for the next pass.
    pub(super) fn read(&mut self, laid: &Laid) -> bool {
        let count = self.given.len();
        if laid.widths.len() != count {
            return false;
        }
        let mut waits = false;
        for (j, (given, own)) in self.given.iter().zip(self.own.iter_mut()).enumerate() {
            let width = mirrored(count, j).and_then(|k| laid.widths.get(k)).copied();
            let (true, Some(width)) = (resizes(given, j, count), width) else {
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
/// middle of the `gap` between them, the first laid column's at the table's `left` edge, each
/// across `rows` (the header's top to the body's bottom, or the view's), grown by egui's
/// `resize_grab_radius_side`; a hovered or held one in egui_extras' cursor
/// (`CursorIcon::ResizeColumn`) and drawn by egui's `Ui::resize_line_stroke` from the table's
/// resize stroke, as egui_extras draws its own; a double-clicked one sizes its column by its
/// contents. Whether a column waits for the next pass.
pub(super) fn handles(
    ui: &egui::Ui,
    id: egui::Id,
    sizes: &mut Sizes,
    laid: &Laid,
    (left, gap): (f32, f32),
    rows: egui::Rangef,
) -> bool {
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
        let column = mirrored(count, k);
        let given = column.and_then(|j| sizes.given.get(j).map(|given| (j, given)));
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
            if !stroke.is_empty() {
                let ends = [egui::pos2(line, rows.min), egui::pos2(line, rows.max)];
                ui.painter().line_segment(ends, stroke);
            }
        }
        start += width + laid.margin;
    }
    waits
}
