//! Data (spec §10.4's palette table): an egui_extras table and egui's `Grid` in `Role::List`,
//! and `StripBuilder` in the base style.

use egui_extras::{Column, Size, StripBuilder, TableBuilder};
use native_theme::{ListVariant, ResolvedTheme, TextStated, WidgetState};
use native_theme_egui::{Role, RoleVariant};

use super::basic::{inner_corners, list_frame};
use super::{DemoState, caption};
use crate::app::OldAtlas;
use crate::demo::{self, Registry};

/// The table's header: a datum.
pub(crate) const TITLES: [&str; 2] = ["Theme", "Platform"];

/// The rows the table and the grids show: a datum.
pub(crate) const ROWS: [(&str, &str); 4] = [
    ("kde-breeze", "KDE"),
    ("adwaita", "GNOME"),
    ("macos-monterey", "macOS"),
    ("windows-11", "Windows"),
];

/// What the table's Widget Info says egui_extras' table cannot draw from the theme, and where it
/// differs from the Basic page's painted table.
const TABLE_NOTES: [(&str, &str); 8] = [
    (
        "the header's titles",
        "egui's table style has no text colour: each title is drawn per call in \
         list.header_label(NONE).color (egui-0.38.0 src/style/table_style.rs, TableStyle; \
         pages::data::TableHeader)",
    ),
    (
        "the header's sections",
        "a hovered or pressed section keeps the header's fill: egui_extras' header row has no such \
         state (egui_extras-0.38.0 src/table.rs, TableBuilder::header, hovered: false), so \
         list.header(HOVER).fill and list.header(PRESSED).fill are not drawn here; the column line \
         over the header is the body's, not list.header_separator(NONE).fill, since egui_extras \
         paints one column_stroke through both (src/layout.rs, StripLayout::add)",
    ),
    (
        "the rows",
        "egui_extras fills a row in its stripe and then in its selected or its hovered colour, the \
         selected one first, across the whole row (egui_extras-0.38.0 src/layout.rs, \
         StripLayout::add): it draws no pressed row's fill, no hovered row's outline, no fill of \
         a hovered selected row, no list.highlight(NONE) margin or corners, and no unfocused \
         view's selection",
    ),
    (
        "the frame",
        "list.container(NONE)'s fill, outline and corners, drawn per call (pages::basic::list_frame), \
         and the table's corner radius set per call from it: egui_extras' own outline leaves the \
         table's scroll bar outside it (egui_extras-0.38.0 src/table.rs, Table::body, \
         paint_table_outline)",
    ),
    (
        "the line under the header",
        "it lies in a gap the row fills do not cover (egui-0.38.0 src/style/table_style.rs:71-73), \
         so a translucent list.header_separator(NONE).fill is laid over what is behind the table",
    ),
    (
        "the resize line",
        "at rest the column line's stroke (visuals.table.resize_stroke); under the pointer it fades \
         to the hovered widget's fg_stroke, the base style's, in button.label(HOVER).color where \
         stated; dragged it is the active widget's fg_stroke, which the list scope colours in \
         list.header_label(NONE).color where stated (egui-0.38.0 src/ui.rs:1052-1062, \
         Ui::resize_line_stroke)",
    ),
    (
        "the lines' places",
        "the lines lie between the cells and take their width as space (egui-0.38.0 \
         src/style/table_style.rs, TableStyle), where the Basic table draws them inside the cell \
         they close",
    ),
    (
        "the header's height",
        "a header sized to its content, its top and bottom padding the row's, is the line's width \
         taller than the Basic table's, the line lying below its content (egui_extras-0.38.0 \
         src/layout.rs, StripLayout::add_row_line; pages::data::TableRows)",
    ),
];

/// Where the theme states a header side smaller than the row's, the Data and the Theme Map
/// table's Widget Info alike.
pub(crate) const HEADER_SIDE_NOTE: (&str, &str) = (
    "the header's padding",
    "a left or right side list.header(NONE).padding states smaller than the row's shows the row's: \
     egui_extras lays one cell_margin round the header's and the body's cells (egui_extras-0.38.0 \
     src/table.rs, new_table_ui)",
);

/// Where the theme states no header height and a header padding smaller, above and below
/// together, than the row's, the Data and the Theme Map table's Widget Info alike.
pub(crate) const HEADER_LOW_NOTE: (&str, &str) = (
    "the header's top and bottom padding",
    "list.header(NONE).padding's top and bottom, together smaller than the row's, show the row's: \
     egui_extras lays one cell_margin round the header's and the body's cells (egui_extras-0.38.0 \
     src/table.rs, new_table_ui), so the header, sized to its content, is the difference and the \
     line's width taller than the Basic table's (pages::data::TableRows)",
);

/// What the grids' Widget Info says of egui's own `Grid` in the list scope.
const GRID_NOTES: [(&str, &str); 2] = [
    (
        "the stripes",
        "visuals.grid.stripe_fill, which the connector leaves unwritten, so \
         visuals.faint_bg_color (egui-0.38.0 src/style/visuals.rs:218-220): \
         list.row(NONE; alternate=true).fill where the theme states it",
    ),
    (
        "the cells' padding",
        "half of item_spacing on each side (egui-0.38.0 src/grid.rs:23, :514-515, \
         cell_margin_from_spacing)",
    ),
];

pub(crate) fn show(reg: &mut Registry, state: &mut DemoState, atlas: &OldAtlas, ui: &mut egui::Ui) {
    let r = atlas.shown(ui.ctx());
    let head = TableHeader::of(ui, r);
    let normal = RoleVariant::Normal;

    caption(
        reg,
        ui,
        "TableBuilder: striped, resizable columns, a selected row (Role::List)",
    );
    let mut header_notes = [None; 2];
    demo::scoped_container(reg, ui, Role::List, normal, "Table", |ui, list, reg| {
        // A table's row and header heights are call arguments no `Style` field reaches (§5.4
        // `list.row(NONE).min_size[1]`); a header the theme gives no height is a row.
        let heights = TableRows::of(ui, r, &head.font);
        header_notes = heights.header_notes();
        // The first column is clipped, so its cells do not grow their rows ([`one_line_cells`]),
        // and never narrower than its widest text, so none of it is cut short.
        let theme_column =
            heights.widest(ui, &head, TITLES[0], ROWS.iter().map(|(theme, _)| *theme));
        let (frame, inner_radius) = list_frame(r, ListVariant::Table);
        // the table's body a scroll area nested in the page's (`demo::nested_scroll_in`)
        let table = |ui: &mut egui::Ui| {
            ui.scope(|ui| {
                one_line_cells(ui);
                ui.visuals_mut().table.corner_radius = inner_corners(inner_radius, [true; 4]);
                TableBuilder::new(ui)
                    .id_salt("data/table")
                    .striped(true)
                    .resizable(true)
                    .vscroll(false)
                    .sense(egui::Sense::click())
                    .cell_layout(centred_cells())
                    .column(
                        Column::auto()
                            .resizable(true)
                            .clip(true)
                            .at_least(theme_column),
                    )
                    .column(Column::remainder().clip(true))
                    .header(heights.header, |mut header| {
                        for title in TITLES {
                            header.col(|ui| {
                                heights.header_cell(ui, |ui| {
                                    list.add(reg, ui, "table header", |ui| {
                                        ui.label(heights.title(&head, title))
                                    })
                                });
                            });
                        }
                    })
                    .body(|body| {
                        body.rows(heights.body, ROWS.len(), |mut row| {
                            let i = row.index();
                            let Some(&(theme, platform)) = ROWS.get(i) else {
                                return;
                            };
                            row.set_selected(state.table_selected == Some(i));
                            for text in [theme, platform] {
                                row.col(|ui| {
                                    heights.body_cell(ui, |ui| {
                                        list.add(reg, ui, "table cell", |ui| {
                                            ui.label(heights.cell(text))
                                        })
                                    });
                                });
                            }
                            if row.response().clicked() {
                                state.table_selected = Some(i);
                            }
                        });
                    });
            })
        };
        // the list's frame round the table, whose fills are rounded inside it
        frame
            .show(ui, |ui| {
                demo::nested_scroll_in(ui, table, |inner| inner.response.rect)
            })
            .response
    });
    for (what, note) in TABLE_NOTES {
        reg.note_last(what, note);
    }
    for (what, note) in header_notes.into_iter().flatten() {
        reg.note_last(what, note);
    }

    caption(
        reg,
        ui,
        "Grid: striped (Role::List), and disabled (RoleVariant::Disabled)",
    );
    ui.horizontal_top(|ui| {
        demo::scoped_container(
            reg,
            ui,
            Role::List,
            normal,
            "Grid (striped)",
            |ui, list, reg| {
                egui::Grid::new("data/grid")
                    .striped(true)
                    .show(ui, |ui| grid_rows(ui, list, reg))
                    .response
            },
        );
        for (what, note) in GRID_NOTES {
            reg.note_last(what, note);
        }
        demo::scoped_container(
            reg,
            ui,
            Role::List,
            RoleVariant::Disabled,
            "Grid (disabled)",
            |ui, list, reg| {
                ui.disable();
                egui::Grid::new("data/grid-disabled")
                    .striped(true)
                    .show(ui, |ui| grid_rows(ui, list, reg))
                    .response
            },
        );
        for (what, note) in GRID_NOTES {
            reg.note_last(what, note);
        }
    });

    caption(reg, ui, "StripBuilder (the base style)");
    demo::contained(reg, ui, "StripBuilder", |ui, reg| {
        egui::Resize::default()
            .id_salt("data/strip-area")
            .show(ui, |ui| {
                StripBuilder::new(ui)
                    .size(Size::remainder())
                    .size(Size::remainder())
                    .horizontal(|mut strip| {
                        for text in ["First strip cell", "Second strip cell"] {
                            strip.cell(|ui| {
                                demo::base(reg, ui, "strip cell", |ui| ui.label(text));
                            });
                        }
                    })
            })
    });
}

/// The font and colour of an egui_extras table's header, the Data and Theme Map tables' alike:
/// `list.header_label(NONE)` of the installed 0.8.0 theme, its size (`native_theme_egui::list_header_font`)
/// in the family the atlas draws it in (`ThemeAtlas::font_family`, `demo::atlas_family`), or where
/// it named none at its weight (`demo::weighted_family` over the body's, `native_theme_egui::font_weight`), as the Basic
/// table's header is, in its colour (§10.4's Data row), not `RichText::strong`, which is the
/// scope's active-state text colour (`egui/src/style.rs:1147-1149`). Each property the theme
/// leaves unstated, and all of them without an installed 0.8.0 theme, egui's own: the scope's
/// `Body` size, the body's face and the scope's text colour (`Visuals::text_color`).
pub(crate) struct TableHeader {
    pub(crate) font: egui::FontId,
    pub(crate) color: egui::Color32,
}

impl TableHeader {
    pub(crate) fn of(ui: &egui::Ui, r: Option<&ResolvedTheme>) -> Self {
        let size = egui::TextStyle::Body.resolve(ui.style()).size;
        let color = ui.visuals().text_color();
        let Some(r) = r else {
            return Self {
                font: egui::FontId::proportional(size),
                color,
            };
        };
        let label = r.list.header_label(WidgetState::NONE);
        let weight = label
            .stated
            .contains(TextStated::WEIGHT)
            .then_some(label.weight);
        let family = demo::atlas_family(ui, &label).unwrap_or_else(|| {
            match (weight, native_theme_egui::font_weight(r)) {
                (Some(weight), Ok(body)) => demo::weighted_family(ui, weight, body),
                _ => egui::FontFamily::Proportional,
            }
        });
        Self {
            font: egui::FontId::new(
                native_theme_egui::list_header_font(r).map_or(size, |font| font.size),
                family,
            ),
            color: native_theme_egui::text_color_of(&label).unwrap_or(color),
        }
    }
}

/// An egui_extras table's body row and header heights, the Data and Theme Map tables' alike,
/// with the line box each row's text is drawn in, of the installed 0.8.0 theme, as the Basic
/// table's (`super::basic::row_metrics`, of a table, `ListVariant::Table`):
/// `list.row(NONE).min_size[1]` and `list.header(NONE).min_size[1]` (else the row's, as a header
/// the theme gives no height is a row), each grown above a text scale of 1 to hold its line and
/// its padding, as gpui's table rows grow (`demo::grown`); where the theme states neither,
/// one line box of the font as drawn, in `list.item_label(NONE)` and `list.header_label(NONE)`
/// (`demo::line_box`), and the part's padding above and below it, a side the theme leaves
/// unstated the cell margin's (`super::basic::cell_margin`). A `TableBuilder` takes inner heights,
/// a row's less the margin above and below it (egui_extras-0.38.0 `src/table.rs`, `TableBuilder`,
/// "Sizes and coordinates"), and draws the line under the header below the header's cells, in a
/// gap as tall as the line (`src/layout.rs`, `StripLayout::add_row_line`): the two fields are a
/// row's height less the margin, and the header's less the margin and the line, so a stated
/// header height with room for its line holds the line, as the Basic table's does; each at least
/// the part's line box, so a header sized to its content, or stated too small for it, is its
/// content's height with the line below it. A header sized to its content whose top and bottom
/// padding the theme states smaller, together, than the margin's cannot be drawn so: it is as tall
/// as with the margin's, which a note on the table says ([`Self::header_notes`]). Each cell is one
/// line in its line box, of its font's drawn size ([`one_line_cells`]); in a row taller than its
/// line the text is centred ([`centred_cells`]); across, each cell's content between its sides
/// (`super::basic::CellSides`, each cell through [`Self::header_cell`] or [`Self::body_cell`]).
/// Without an installed 0.8.0 theme, egui's own rows, the text's own line and egui_extras' own
/// cells.
pub(crate) struct TableRows {
    pub(crate) body: f32,
    pub(crate) header: f32,
    pub(crate) body_line: Option<f32>,
    pub(crate) header_line: Option<f32>,
    pub(crate) sides: super::basic::CellSides,
    /// Whether the header, sized to its content, states less above and below it than the margin.
    header_low: bool,
}

impl TableRows {
    /// The inner heights in `ui`, the table's `Role::List` scope, whose `TextStyle::Body` is the
    /// cells' font, whose `visuals.table` holds the cells' margin and the line under the header,
    /// and whose `interact_size.y` is egui's own row without an installed 0.8.0 theme; the header
    /// drawn in `header_font`.
    pub(crate) fn of(ui: &egui::Ui, r: Option<&ResolvedTheme>, header_font: &egui::FontId) -> Self {
        let sides = super::basic::CellSides::of(ui, r);
        let Some(r) = r else {
            let own = ui.spacing().interact_size.y;
            return Self {
                body: own,
                header: own,
                body_line: None,
                header_line: None,
                sides,
                header_low: false,
            };
        };
        let own = super::basic::cell_margin(ui);
        let [margin_top, _, margin_bottom, _] = own;
        let body_font = egui::TextStyle::Body.resolve(ui.style());
        let metrics = |header: bool, font: &egui::FontId, rule: f32| {
            let (height, _, line) = super::basic::row_metrics(
                ui,
                Some(r),
                (ListVariant::Table, header),
                font,
                own,
                rule,
            );
            ((height - margin_top - margin_bottom - rule).max(line), line)
        };
        // a body row's stated height holds its grid line, the row line egui_extras lays below
        // it (kde-more.md K152: 30, of which the line is 1)
        let row_line = ui.visuals().table.row_stroke.width;
        let (body, body_line) = metrics(false, &body_font, row_line);
        let (header, header_line) =
            metrics(true, header_font, ui.visuals().table.header_stroke.width);
        let q = super::basic::list_query(ListVariant::Table, WidgetState::NONE);
        let part = r.list.header(q);
        let sized = part.min_size[1].or(r.list.row(q).min_size[1]).is_none();
        let [top, _, bottom, _] = native_theme_egui::padding_of(&part);
        let padding = top.unwrap_or(margin_top) + bottom.unwrap_or(margin_bottom);
        Self {
            body,
            header,
            body_line: Some(body_line),
            header_line: Some(header_line),
            sides,
            header_low: sized && padding < margin_top + margin_bottom,
        }
    }

    /// What the table's Widget Info says of a header padding the theme states that an egui_extras
    /// table cannot draw: a left or right side smaller than the row's, and a top and bottom
    /// together smaller than the row's round a header sized to its content.
    pub(crate) fn header_notes(&self) -> [Option<(&'static str, &'static str)>; 2] {
        [
            self.sides.header_cut().then_some(HEADER_SIDE_NOTE),
            self.header_low.then_some(HEADER_LOW_NOTE),
        ]
    }

    /// A header cell's content, `add`, between the header's sides.
    pub(crate) fn header_cell<R>(
        &self,
        ui: &mut egui::Ui,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        self.sides.cell(ui, true, add)
    }

    /// A body cell's content, `add`, between a body row's sides.
    pub(crate) fn body_cell<R>(
        &self,
        ui: &mut egui::Ui,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        self.sides.cell(ui, false, add)
    }

    /// The inner width a column's header cell takes in `ui`, the table's scope: `title` as drawn
    /// in `header`'s font, its width rounded up to a whole point, and the sides a header cell
    /// takes inside its column (`CellSides::inside`).
    pub(crate) fn title_width(&self, ui: &egui::Ui, header: &TableHeader, title: &str) -> f32 {
        drawn_width(ui, &header.font, header.color, title) + self.sides.inside(true)
    }

    /// The inner width of a column that cuts none of its texts short, in `ui`, the table's scope:
    /// the widest of [`Self::title_width`] and the body cells' `texts`, each as drawn in the font
    /// a label takes in the scope (`FontSelection::Default`), its width rounded up to a whole
    /// point, with the sides a body cell takes inside its column.
    pub(crate) fn widest<'t>(
        &self,
        ui: &egui::Ui,
        header: &TableHeader,
        title: &str,
        texts: impl Iterator<Item = &'t str>,
    ) -> f32 {
        let font = egui::FontSelection::Default.resolve(ui.style());
        texts
            .map(|text| drawn_width(ui, &font, header.color, text) + self.sides.inside(false))
            .fold(self.title_width(ui, header, title), f32::max)
    }

    /// A body cell's text, in its line box.
    pub(crate) fn cell(&self, text: impl Into<String>) -> egui::RichText {
        egui::RichText::new(text).line_height(self.body_line)
    }

    /// A header's `title`, in `header`'s font and colour and its line box.
    pub(crate) fn title(&self, header: &TableHeader, title: &str) -> egui::RichText {
        egui::RichText::new(title)
            .font(header.font.clone())
            .color(header.color)
            .line_height(self.header_line)
    }
}

/// `text` as drawn on one line in `font`, its width rounded up to a whole point; `color` takes
/// no room.
fn drawn_width(ui: &egui::Ui, font: &egui::FontId, color: egui::Color32, text: &str) -> f32 {
    ui.fonts_mut(|f| f.layout_no_wrap(text.to_string(), font.clone(), color))
        .size()
        .x
        .ceil()
}

/// The cells of the table `ui` is about to lay out, each one line: text is not wrapped, so a
/// cell's widest text is its own width, and a clipped column (`Column::clip`, or an exact one:
/// all of both tables') cuts a text too long for it short with egui's ellipsis
/// (egui_extras-0.38.0 `src/layout.rs`, `StripLayout::cell`), the whole text on hover as egui's
/// truncated `Label` shows it (`egui/src/widgets/label.rs:285-294`). A clipped cell is no taller
/// than its row (`StripLayout::add`), where one that is not clipped grows the row to the text's
/// galley, a whole number of pixels tall, so a row of a fractional line box would be taller
/// than its height. Between two rows lies the row line alone, none in the «list» cell
/// (`TableBody::rows`), so the rows are their height apart.
pub(crate) fn one_line_cells(ui: &mut egui::Ui) {
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
}

/// The layout of a table's cells, the header's and the body's: left to right, each cell's
/// content centred down the cell's inner rect, the row less the margin above and below it (the
/// row's own centre where the two are equal, every bundled preset's), as the gpui showcase's table
/// centres each cell's text in its row (`showcase-gpui/demo.rs`, `files_table`'s cells,
/// `.h_full().flex().items_center()`) and the Basic table's painted cells are (`pages/basic.rs`,
/// `paint_cell_text`). A horizontal layout centred on its cross axis gives each widget the inner
/// rect's whole height and centres it there (egui `src/layout.rs:604-623`), where the table's
/// default, the enclosing top-down layout (egui_extras-0.38.0 `src/table.rs`,
/// `TableBuilder::new`), puts the text at its top and leaves a stated
/// `list.header(NONE).min_size[1]` or `list.row(NONE).min_size[1]` taller than the line blank
/// below it.
pub(crate) fn centred_cells() -> egui::Layout {
    egui::Layout::left_to_right(egui::Align::Center)
}

/// The grids' cells, each recorded with the grid's seam.
fn grid_rows(ui: &mut egui::Ui, list: demo::Applied, reg: &mut Registry) {
    for (theme, platform) in ROWS {
        list.add(reg, ui, "grid cell", |ui| ui.label(theme));
        list.add(reg, ui, "grid cell", |ui| ui.label(platform));
        ui.end_row();
    }
}
