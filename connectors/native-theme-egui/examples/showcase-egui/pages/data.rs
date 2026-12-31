//! Data (spec §10.4's palette table): the widget crate's `table::Table` and egui's `Grid` in
//! `Role::List`, and `StripBuilder` in the base style.

use egui_extras::{Size, StripBuilder};
use native_theme::{ListVariant, PartStated, ResolvedTheme, WidgetState};
use native_theme_egui::{Role, RoleVariant};
use native_theme_egui_widgets::list::CheckRow;
use native_theme_egui_widgets::table::{Column, Selection, Table};

use super::basic::list_query;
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

/// What a table's Widget Info says `table::Table` cannot draw from the theme, the Basic, Data
/// and Theme Map tables' alike.
pub(crate) const TABLE_NOTES: [(&str, &str); 1] = [(
    "the rows' accessibility",
    "a row reports itself to AccessKit as a row with its selection on its first cell's node, \
     the only one egui_extras lets it reach: egui_extras makes each cell's Ui itself \
     (egui_extras-0.38.0 src/table.rs, TableRow::col), so the other cells stand beside the row's \
     node, not in it (native_theme_egui_widgets::table::Rows::row)",
)];

/// What a table's Widget Info says where its header is drawn taller than the theme states
/// (`table::Look::header_overrun`), the Basic, Data and Theme Map tables' alike.
pub(crate) const HEADER_SHORT_NOTE: (&str, &str) = (
    "the header's height",
    "list.header(NONE)'s stated height, else its line box with its padding, is less than the \
     cell margin above and below (list.row(NONE).padding) and the header's line: egui_extras \
     gives every cell one margin (egui_extras-0.38.0 src/table.rs, new_table_ui), so the header \
     is taller by the difference (native_theme_egui_widgets::table::Look::header_overrun)",
);

/// The enabled table's disabled row, the third as the Basic page's list's: a datum.
pub(crate) const TABLE_DISABLED: usize = 2;

/// What the Widget Info of that row's cells says of a row that cannot be chosen among rows that
/// can.
pub(crate) const DISABLED_ROW_NOTE: (&str, &str) = (
    "the disabled row",
    "a disabled row is drawn in list.row, list.highlight and list.item_label asked with DISABLED \
     and never selected; HOVER too under the pointer only where the theme states \
     list.interaction, else as at rest, as egui hovers no disabled widget \
     (native_theme_egui_widgets::table::Rows::disabled_row)",
);

/// The items of the table's context menu, the gpui showcase's context menu's (its `SAMPLE_MENU`):
/// a group, then, after a separator, one more, and after a second separator a last one.
pub(crate) const TABLE_MENU: ([&str; 3], &str, &str) =
    (["Cut", "Copy", "Paste"], "Select All", "Delete");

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

pub(crate) fn show(
    reg: &mut Registry,
    state: &mut DemoState,
    _atlas: &OldAtlas,
    ui: &mut egui::Ui,
) {
    let normal = RoleVariant::Normal;

    caption(
        reg,
        ui,
        "table::Table: stripes asked for, resizable columns, a selected row, its third row \
         disabled (Role::List)",
    );
    table(reg, state, ui, true);
    caption(
        reg,
        ui,
        "table::Table disabled: every part asked with DISABLED (RoleVariant::Disabled)",
    );
    table(reg, state, ui, false);

    caption(
        reg,
        ui,
        "table::Table: asked to select columns (Selection::Columns), and to select nothing \
         (Selection::Nothing) (Role::List)",
    );
    let selects = ui.horizontal_top(|ui| {
        let selects = lined_table(reg, ui, Selection::Columns);
        lined_table(reg, ui, Selection::Nothing);
        selects
    });
    if !selects.inner {
        // a sentence on the tables above, not the heading of a section
        demo::base(reg, ui, "Label · no column selected", |ui| {
            ui.label(
                "Under this theme no click selects a column: only one whose lists are Qt's item \
                 views (list.interaction) has a table keep its selection.",
            )
        });
    }

    caption(
        reg,
        ui,
        "list::List: one row at a time (Selection::Row), and several (Selection::Rows) \
         (Role::List)",
    );
    ui.horizontal_top(|ui| {
        rows_list(reg, state, ui, Selection::Row);
        rows_list(reg, state, ui, Selection::Rows);
    });

    caption(
        reg,
        ui,
        "Grid: stripes asked for (Role::List), and disabled (RoleVariant::Disabled)",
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

    caption(
        reg,
        ui,
        "list::CheckRow: a checkable list, its third row disabled (Role::List)",
    );
    check_list(reg, state, ui);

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

/// The checkable list's rows: data of the page.
pub(crate) const CHECK_ROWS: [&str; 3] = ["Show hidden files", "Sort folders first", "Preview"];

/// The checkable list's width, and the lists': the showcase's layout choice, room for its
/// longest row.
const CHECK_LIST_WIDTH: f32 = 240.0;

/// Whether `r` states the box's place in a checkable list's row (`list.item_check`'s size and its
/// margins beside it), by which `CheckRow` lays a row; elsewhere it is a check box, whatever
/// `list.row` states.
pub(crate) fn states_check_row(r: &ResolvedTheme) -> bool {
    let sides = PartStated::MARGIN_LEFT | PartStated::MARGIN_RIGHT;
    let place = r
        .list
        .item_check(list_query(ListVariant::Plain, WidgetState::NONE));
    place.min_size.iter().all(Option::is_some) && place.stated.contains(sides)
}

/// The page's checkable list: a row of [`CHECK_ROWS`] each, `list::CheckRow`s in the list's
/// scope, the row `DemoState::check_rows.1` selected; a click on a row's text selects it, on its
/// box toggles its check alone (kde-more.md K1007); the third row disabled.
fn check_list(reg: &mut Registry, state: &mut DemoState, ui: &mut egui::Ui) {
    let (checks, selected) = &mut state.check_rows;
    demo::scoped_container(
        reg,
        ui,
        Role::List,
        RoleVariant::Normal,
        "checkable list",
        |ui, list, reg| {
            ui.vertical(|ui| {
                ui.set_width(CHECK_LIST_WIDTH);
                // a list's rows touch, as the page's other lists' and the Basic page's, where the
                // theme states a row; elsewhere `CheckRow` is a check box, and they stand apart as
                // stacked check boxes
                if demo::value(ui, states_check_row).unwrap_or(false) {
                    ui.spacing_mut().item_spacing.y = 0.0;
                }
                // the list holds the focus while one of its rows does, as the last pass laid
                // them: its rows unfocused otherwise (kde-more.md K1007; `demo::rows_focused`)
                let focus_id = egui::Id::unique("data/check_list/focused");
                let was = ui.data(|d| d.get_temp::<bool>(focus_id).unwrap_or(false));
                let lit = demo::rows_focused(ui, was);
                let mut holds = false;
                for (at, (words, checked)) in CHECK_ROWS.iter().zip(checks.iter_mut()).enumerate() {
                    let row = list.add(reg, ui, "checkable list row", |ui| {
                        let row = CheckRow::new(checked, *words)
                            .selected(*selected == Some(at))
                            .view_focused(lit);
                        ui.add_enabled(at != 2, row)
                    });
                    holds |= row.has_focus();
                    if row.clicked() {
                        *selected = Some(at);
                    }
                }
                if holds != was {
                    ui.data_mut(|d| d.insert_temp(focus_id, holds));
                    ui.ctx().request_repaint();
                }
            })
            .response
        },
    );
}

/// The page's table of [`ROWS`], the row `DemoState::table_selected` selected (where the theme
/// states Qt's item view, several, kept by the table: `table::Table::selection`), the row
/// [`TABLE_DISABLED`] disabled among them (`table::Rows::disabled_row`), its context menu
/// of [`TABLE_MENU`] opened by a secondary click on a row and by the Menu key at the point the
/// table gives for it (`table::Look::menu_key_point`: the current cell's centre, as KDE's view,
/// kde-more.md K1185, K1186); not `enabled`, the same table in a disabled `Ui`, with no menu.
fn table(reg: &mut Registry, state: &mut DemoState, ui: &mut egui::Ui, enabled: bool) {
    let (variant, kind, id, parts) = if enabled {
        let parts = ("table header", "table cell");
        (RoleVariant::Normal, "Table", "data/table", parts)
    } else {
        (
            RoleVariant::Disabled,
            "Table (disabled)",
            "data/table-disabled",
            ("table header (disabled)", "table cell (disabled)"),
        )
    };
    let overrun = std::cell::Cell::new(0.0_f32);
    // the rows' responses as one, which the context menu opens from, and the Menu key's point
    let rows_target = std::cell::RefCell::new(None::<egui::Response>);
    let menu_key = std::cell::Cell::new(None);
    demo::scoped_container(reg, ui, Role::List, variant, kind, |ui, list, reg| {
        if !enabled {
            ui.disable();
        }
        // The first column is clipped, so its cells do not grow their rows ([`one_line_cells`]),
        // and never narrower than its widest text, the title's included, so none of it is cut
        // short.
        let texts = widest_text(ui, ROWS.iter().map(|(theme, _)| *theme));
        // the table's body a scroll area nested in the page's (`demo::nested_scroll_in`)
        let table = |ui: &mut egui::Ui| {
            ui.scope(|ui| {
                one_line_cells(ui);
                // the table's own salt, which keys what it keeps and egui_extras' state alike, so
                // the two tables in this page keep theirs apart
                // the enabled table selects several rows, kept by the table, as a
                // `QTableWidget` in `ExtendedSelection` (kde-more.md K1172, K1173): its first
                // selected row is `DemoState::table_selected`, which the table is told where the
                // application changed it since the last pass
                let ctx = ui.ctx().clone();
                let seen_id = egui::Id::unique(id).with("seen");
                let told = ctx.data(|d| d.get_temp::<Option<usize>>(seen_id));
                let mut table = Table::new(ui)
                    .id_salt(id)
                    .striped(true)
                    .row_count(ROWS.len());
                if enabled {
                    table = table.selection(Selection::Rows);
                    if told != Some(state.table_selected) {
                        table = table.select(state.table_selected.as_slice());
                    }
                }
                table.show(|builder, look| {
                    overrun.set(look.header_overrun());
                    let theme_column = texts.max(look.title_width(TITLES[0], None));
                    let builder = builder
                        .resizable(true)
                        .vscroll(false)
                        .sense(egui::Sense::click())
                        .cell_layout(cells_of(look));
                    let columns = [
                        Column::auto()
                            .resizable(true)
                            .clip(true)
                            .at_least(theme_column),
                        Column::remainder().clip(true),
                    ];
                    look.columns(builder, columns)
                        .header(look.header_height(), |mut header| {
                            look.each_col(&mut header, TITLES.len(), |header, i| {
                                if let Some(title) = TITLES.get(i) {
                                    let response = look.title(header, title, None);
                                    list.record(reg, &response, parts.0);
                                }
                            });
                        })
                        .body(|mut body| {
                            let rows = look.body(&mut body);
                            body.rows(look.row_height(), ROWS.len(), |row| {
                                let i = row.index();
                                let Some(&(theme, platform)) = ROWS.get(i) else {
                                    return;
                                };
                                let texts = [theme, platform];
                                if enabled && i == TABLE_DISABLED {
                                    let _ = rows.disabled_row(row, |row| {
                                        row.each_col(texts.len(), |row, i| {
                                            let text = texts.get(i).copied().unwrap_or_default();
                                            row.col(|ui| {
                                                list.add(reg, ui, parts.1, |ui| {
                                                    ui.add(egui::Label::new(text).selectable(false))
                                                });
                                                let (what, note) = DISABLED_ROW_NOTE;
                                                reg.note_last(what, note);
                                            });
                                        });
                                    });
                                    return;
                                }
                                let selected = state.table_selected == Some(i);
                                let response = rows.row(row, selected, |row| {
                                    look.each_col(row, texts.len(), |row, i| {
                                        let text = texts.get(i).copied().unwrap_or_default();
                                        // not selectable text: egui's selectable label senses
                                        // clicks itself (`Label::layout_in_ui`), which would
                                        // take the press from the row under it
                                        row.col(|ui| {
                                            list.add(reg, ui, parts.1, |ui| {
                                                ui.add(egui::Label::new(text).selectable(false))
                                            });
                                        });
                                    });
                                });
                                // a click selects the row, a Ctrl+click or a key with Ctrl
                                // turns its selection over (kde-more.md K274 (2), K277), at
                                // the click as a view that selects one row; a double click's
                                // second click nothing (K447; K554)
                                if response.clicked()
                                    && !rows.clicked_by_double(&response)
                                    && !look.keeps_selection()
                                {
                                    let toggled = selected && rows.clicked_with_ctrl(&response);
                                    state.table_selected = (!toggled).then_some(i);
                                }
                                let mut target = rows_target.borrow_mut();
                                *target = Some(match target.take() {
                                    Some(rows) => rows.union(response),
                                    None => response,
                                });
                            });
                        });
                    menu_key.set(look.menu_key_point());
                    if look.keeps_selection() {
                        state.table_selected = look.selected_rows().first().copied();
                        ctx.data_mut(|d| d.insert_temp(seen_id, Some(state.table_selected)));
                    }
                })
            })
        };
        let shown = demo::nested_scroll_in(ui, table, |inner| inner.response.rect).response;
        if let Some(target) = rows_target.take().filter(|_| enabled) {
            let menu = (Role::Menu, RoleVariant::Normal);
            let at = (&target, menu_key.get());
            demo::context_menu_by_key(reg, ui, at, menu, "table context menu (open)", |ui, reg| {
                let (first, last, end) = TABLE_MENU;
                let item = |ui: &mut egui::Ui, reg: &mut Registry, words: &str| {
                    demo::scoped(
                        reg,
                        ui,
                        Role::Menu,
                        menu.1,
                        "table context menu item",
                        |ui| ui.add(native_theme_egui_widgets::menu::Item::new(words)),
                    );
                };
                let line = |ui: &mut egui::Ui, reg: &mut Registry| {
                    let kind = "table context menu separator";
                    let separator = native_theme_egui_widgets::menu::separator;
                    demo::scoped(reg, ui, Role::Menu, menu.1, kind, separator);
                };
                for words in first {
                    item(ui, reg, words);
                }
                line(ui, reg);
                item(ui, reg, last);
                line(ui, reg);
                item(ui, reg, end);
            });
        }
        shown
    });
    for (what, note) in TABLE_NOTES {
        reg.note_last(what, note);
    }
    if overrun.get() > 0.0 {
        reg.note_last(HEADER_SHORT_NOTE.0, HEADER_SHORT_NOTE.1);
    }
}

/// The page's table of [`ROWS`] selecting by `mode`: `Selection::Columns` its columns, kept by
/// the table where the theme states Qt's item view (its titles `SELECTED`), else none;
/// `Selection::Nothing` none, its current cell ringed while it holds the focus (kde-more.md
/// K1182 to K1184). Returns whether the table keeps its selection (`Look::keeps_selection`).
fn lined_table(reg: &mut Registry, ui: &mut egui::Ui, mode: Selection) -> bool {
    let (kind, id, parts) = if mode == Selection::Columns {
        let parts = ("table header (columns)", "table cell (columns)");
        ("Table (columns)", "data/table-columns", parts)
    } else {
        let parts = ("table header (no selection)", "table cell (no selection)");
        ("Table (no selection)", "data/table-nothing", parts)
    };
    let overrun = std::cell::Cell::new(0.0_f32);
    let keeps = std::cell::Cell::new(false);
    demo::scoped_container(
        reg,
        ui,
        Role::List,
        RoleVariant::Normal,
        kind,
        |ui, list, reg| {
            let texts = widest_text(ui, ROWS.iter().map(|(theme, _)| *theme));
            // the table's body a scroll area nested in the page's (`demo::nested_scroll_in`)
            let table = |ui: &mut egui::Ui| {
                ui.scope(|ui| {
                    one_line_cells(ui);
                    Table::new(ui)
                        .id_salt(id)
                        .row_count(ROWS.len())
                        .selection(mode)
                        .show(|builder, look| {
                            overrun.set(look.header_overrun());
                            keeps.set(look.keeps_selection());
                            let theme_column = texts.max(look.title_width(TITLES[0], None));
                            let platform_column = look.title_width(TITLES[1], None);
                            let builder = builder
                                .vscroll(false)
                                .sense(egui::Sense::click())
                                .cell_layout(cells_of(look));
                            let columns = [
                                Column::exact(theme_column),
                                Column::auto().at_least(platform_column),
                            ];
                            look.columns(builder, columns)
                                .header(look.header_height(), |mut header| {
                                    look.each_col(&mut header, TITLES.len(), |header, i| {
                                        if let Some(title) = TITLES.get(i) {
                                            let response = look.title(header, title, None);
                                            list.record(reg, &response, parts.0);
                                        }
                                    });
                                })
                                .body(|mut body| {
                                    let rows = look.body(&mut body);
                                    body.rows(look.row_height(), ROWS.len(), |row| {
                                        let i = row.index();
                                        let Some(&(theme, platform)) = ROWS.get(i) else {
                                            return;
                                        };
                                        let _ = rows.row(row, false, |row| {
                                            let texts = [theme, platform];
                                            look.each_col(row, texts.len(), |row, i| {
                                                let text =
                                                    texts.get(i).copied().unwrap_or_default();
                                                row.col(|ui| {
                                                    list.add(reg, ui, parts.1, |ui| {
                                                        ui.add(
                                                            egui::Label::new(text)
                                                                .selectable(false),
                                                        )
                                                    });
                                                });
                                            });
                                        });
                                    });
                                });
                        })
                })
            };
            demo::nested_scroll_in(ui, table, |inner| inner.response.rect).response
        },
    );
    for (what, note) in TABLE_NOTES {
        reg.note_last(what, note);
    }
    if overrun.get() > 0.0 {
        reg.note_last(HEADER_SHORT_NOTE.0, HEADER_SHORT_NOTE.1);
    }
    keeps.get()
}

/// The page's list of [`ROWS`]' themes selecting by `mode`, `Selection::Row` one row at a time
/// and `Selection::Rows` several: kept by the list where the theme states Qt's item view (the
/// rows `DemoState::lists_selected` holds told it in each pass after one where the list kept
/// none, the first and one after a theme without that view, and read back), else
/// chosen by the application at a row's click, a Ctrl+click turning a row over where several
/// are selected.
fn rows_list(reg: &mut Registry, state: &mut DemoState, ui: &mut egui::Ui, mode: Selection) {
    use native_theme_egui_widgets::list::List;
    let several = mode == Selection::Rows;
    let (kind, id, part) = if several {
        (
            "List (several rows)",
            "data/list-several",
            "list row (several)",
        )
    } else {
        ("List (one row)", "data/list-one", "list row (one)")
    };
    demo::scoped_container(
        reg,
        ui,
        Role::List,
        RoleVariant::Normal,
        kind,
        |ui, list, reg| {
            let kept_id = egui::Id::unique(id).with("kept");
            let kept = ui.data(|d| d.get_temp::<bool>(kept_id).unwrap_or(false));
            let selected = if several {
                state.lists_selected.1.clone()
            } else {
                state.lists_selected.0.clone()
            };
            // the list's body a scroll area nested in the page's (`demo::nested_scroll_in`)
            let rows = |ui: &mut egui::Ui| {
                ui.vertical(|ui| {
                    ui.set_width(CHECK_LIST_WIDTH);
                    let mut shown = List::new(ui)
                        .id_salt(id)
                        .selection(mode)
                        .selected(&selected);
                    if !kept {
                        shown = shown.select(&selected);
                    }
                    let out = shown.show(ROWS.len(), |ui, row| {
                        let text = ROWS.get(row).map(|(theme, _)| *theme).unwrap_or_default();
                        list.add(reg, ui, part, |ui| {
                            ui.add(egui::Label::new(text).selectable(false))
                        });
                    });
                    let chosen = if out.keeps_selection {
                        out.selected.clone()
                    } else {
                        match out.clicked {
                            Some((row, true)) if several => {
                                let mut rows = selected.clone();
                                if let Some(at) = rows.iter().position(|&r| r == row) {
                                    rows.remove(at);
                                } else {
                                    rows.push(row);
                                    rows.sort_unstable();
                                }
                                rows
                            }
                            Some((row, _)) => vec![row],
                            None => selected.clone(),
                        }
                    };
                    if several {
                        state.lists_selected.1 = chosen;
                    } else {
                        state.lists_selected.0 = chosen;
                    }
                    ui.data_mut(|d| d.insert_temp(kept_id, out.keeps_selection));
                })
            };
            demo::nested_scroll_in(ui, rows, |inner| inner.response.rect).response
        },
    );
}

/// The inner width of a column that cuts none of its body cells' `texts` short, in `ui`, the
/// table's `Role::List` scope: the widest of them as drawn in the font a label takes there
/// (`FontSelection::Default`), its width rounded up to a whole point. A body cell's content
/// lies inside the cell margin, which is no part of a column's inner width (egui_extras-0.38.0
/// `src/table.rs`, `TableBuilder`, "Sizes and coordinates"); the title's width is
/// `table::Look::title_width`.
pub(crate) fn widest_text<'t>(ui: &egui::Ui, texts: impl Iterator<Item = &'t str>) -> f32 {
    let font = egui::FontSelection::Default.resolve(ui.style());
    texts
        .map(|text| {
            ui.fonts_mut(|f| {
                f.layout_no_wrap(text.to_string(), font.clone(), egui::Color32::PLACEHOLDER)
            })
            .size()
            .x
            .ceil()
        })
        .fold(0.0, f32::max)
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

/// The layout of a table's body cells: left to right, each cell's content centred down the
/// cell's inner rect, the row less the margin above and below it (the row's own centre where
/// the two are equal, every bundled preset's), as the gpui showcase's table centres each cell's
/// text in its row (`showcase-gpui/demo.rs`, `files_table`'s cells,
/// `.h_full().flex().items_center()`) and `table::Look::title` centres a title. A horizontal
/// layout centred on its cross axis gives each widget the inner rect's whole height and centres
/// it there (egui `src/layout.rs:604-623`), where the table's default, the enclosing top-down
/// layout (egui_extras-0.38.0 `src/table.rs`, `TableBuilder::new`), puts the text at its top
/// and leaves a stated `list.row(NONE).min_size[1]` taller than the line blank below it.
pub(crate) fn centred_cells() -> egui::Layout {
    egui::Layout::left_to_right(egui::Align::Center)
}

/// [`centred_cells`] in a table of `look`: from right to left each cell's contents from its right
/// edge (kde-more.md K246).
pub(crate) fn cells_of(look: &native_theme_egui_widgets::table::Look) -> egui::Layout {
    look.cell_layout(centred_cells())
}

/// The grids' cells, each recorded with the grid's seam.
fn grid_rows(ui: &mut egui::Ui, list: demo::Applied, reg: &mut Registry) {
    for (theme, platform) in ROWS {
        list.add(reg, ui, "grid cell", |ui| ui.label(theme));
        list.add(reg, ui, "grid cell", |ui| ui.label(platform));
        ui.end_row();
    }
}
