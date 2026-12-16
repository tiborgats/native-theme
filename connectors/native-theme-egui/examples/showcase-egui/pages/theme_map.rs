//! Theme Map (spec §10.4): every `mapping.toml` row in a table, filtered by verdict, in
//! `Role::List` — the siblings' Theme Map pages list their toolkit's slots; this one lists the
//! manifest that maps egui's.

use native_theme_egui::{Role, RoleVariant};
use native_theme_egui_widgets::table::Table;

use super::{DemoState, caption};
use crate::app::OldAtlas;
use crate::demo::{self, Registry};
use crate::info::{Manifest, Row, Verdict};

pub(crate) fn show(
    reg: &mut Registry,
    state: &mut DemoState,
    atlas: &OldAtlas,
    manifest: &Result<Manifest, String>,
    (json, preset): (&crate::info::JsonCache, &str),
    ui: &mut egui::Ui,
) {
    let json = json.get(atlas, ui.ctx());
    // The page's heading, as the gpui Theme Map's "All ThemeColor Fields"
    // (`showcase-gpui/pages/theme_map.rs:271-276`).
    caption(reg, ui, "All mapping.toml Rows");
    // The filter row is one instance in the base style: selectables, frameless at rest (§10.4).
    // It wraps at the page's width: a row wider than the page would widen the central panel past
    // the window, and the table's view across with it, so its last column could not be
    // scrolled into view.
    demo::contained(reg, ui, "verdict filter", |ui, reg| {
        ui.horizontal_wrapped(|ui| {
            for (label, filter) in [
                ("All", None),
                ("Direct", Some(Verdict::Direct)),
                ("Scoped", Some(Verdict::Scoped)),
                ("Derived", Some(Verdict::Derived)),
                ("Unmappable", Some(Verdict::Unmappable)),
            ] {
                demo::base(reg, ui, "verdict", |ui| {
                    ui.selectable_value(&mut state.theme_map_filter, filter, label)
                });
            }
        })
        .response
    });
    let (Ok(manifest), Ok(json)) = (manifest, json) else {
        let error = manifest
            .as_ref()
            .err()
            .or(json.as_ref().err())
            .map_or(String::new(), Clone::clone);
        demo::base(reg, ui, "theme map error", |ui| ui.label(error));
        return;
    };
    let rows: Vec<&Row> = manifest
        .rows
        .iter()
        .filter(|r| state.theme_map_filter.is_none_or(|v| r.verdict == v))
        .collect();
    let r = atlas.shown(ui.ctx());
    let overrun = std::cell::Cell::new(0.0_f32);
    demo::scoped_container(
        reg,
        ui,
        Role::List,
        RoleVariant::Normal,
        "theme map",
        |ui, list, reg| {
            const TITLES: [&str; 4] = ["Leaf", "Value", "Verdict", "Sinks / upstream"];
            let homes = rows.iter().map(|r| r.home.as_str());
            let leaf_text = super::data::widest_text(ui, homes);
            let verdicts = rows.iter().map(|r| r.verdict.name());
            let verdict_text = super::data::widest_text(ui, verdicts);
            // All widths here are inner ones, a cell's less its margin (egui_extras-0.38.0
            // `src/table.rs`, `TableBuilder`, "Sizes and coordinates").
            // The leaf and the verdict as wide as their widest text among the rows the filter
            // shows, its title's included (`table::Look::title_width`), from those texts each
            // frame, not from what the cells in view drew, so a scroll never moves them; the leaf
            // at most the room the other three columns leave at their titles' widths, and
            // clipped, as an exact column is (egui_extras `table.rs:72-76`), so a home too long
            // for it is cut short and shown whole on hover (`super::data::one_line_cells`), as a
            // value or a sink is: at a large text scale the longest homes are wider than the
            // view. The value and the sinks share what is left equally (`sizing.rs:141-166`),
            // each at least its title (`Column::at_least`, a remainder's `range.min`,
            // `:146-153`) and clipped, so a text too long for it is cut short and shown whole on
            // hover. A clipped remainder is sized from the room each frame, never from what its
            // cells drew (`table.rs:617-646`), so a filter or a scroll never leaves it narrower
            // than the room, as a clipped auto column would be (`:844-846`, its cells' widths).
            // The room is what the four columns' inner widths share: the width inside the
            // table's frame (`table::Look::width`) less the scroll bar's (egui_extras-0.38.0
            // `src/table.rs`, `available_width`), the four cells' margins and the three lines
            // between them, each taking its width as space (`column_spacing`). Where the titles
            // alone are wider than the page, the whole table, its frame with it, is reached by
            // scrolling across: the page itself scrolls only down, and the content of a
            // horizontal `ScrollArea` is first given its width
            // (`egui/src/containers/scroll_area.rs:784-798`).
            let bar = ui.spacing().scroll.allocated_width();
            let lines = ui.visuals().table;
            let spacing = 4.0 * lines.cell_margin.sum().x + 3.0 * lines.column_stroke.width;
            // Nested in the page's scroll area (`demo::nested_scroll`), the table's own body in
            // it. No fade over the rows at the table's edges, nor over the table across, as on
            // the Basic page's list: it repaints the rows' text, and the theme states no such
            // effect (egui-0.38.0 `src/containers/scroll_area.rs`, `paint_fade_areas_impl`).
            ui.spacing_mut().scroll.fade.strength = 0.0;
            ui.scope(|ui| {
                demo::nested_scroll(ui, |ui| {
                    egui::ScrollArea::horizontal()
                        .id_salt("theme map/across")
                        .show(ui, |ui| {
                            super::data::one_line_cells(ui);
                            Table::new(ui).striped(true).show(|builder, look| {
                                overrun.set(look.header_overrun());
                                let title = |text: &str| look.title_width(text, None);
                                let (value_floor, sinks_floor) =
                                    (title(TITLES[1]), title(TITLES[3]));
                                let verdict = verdict_text.max(title(TITLES[2]));
                                let room = look.width() - bar - spacing;
                                let leaf = leaf_text
                                    .max(title(TITLES[0]))
                                    .min(room - verdict - value_floor - sinks_floor)
                                    .max(title(TITLES[0]));
                                let mut table = builder
                                    .cell_layout(super::data::centred_cells())
                                    .column(egui_extras::Column::exact(leaf))
                                    .column(
                                        egui_extras::Column::remainder()
                                            .clip(true)
                                            .at_least(value_floor),
                                    )
                                    .column(egui_extras::Column::exact(verdict))
                                    .column(
                                        egui_extras::Column::remainder()
                                            .clip(true)
                                            .at_least(sinks_floor),
                                    )
                                    .header(look.header_height(), |mut header| {
                                        for text in TITLES {
                                            let response = look.title(&mut header, text, None);
                                            list.record(reg, &response, "theme map header");
                                        }
                                    });
                                // the body's scroll area in the table's `Ui`, which takes the
                                // list scope's spacing (`table::Table`)
                                table.ui_mut().spacing_mut().scroll.fade.strength = 0.0;
                                table.body(|mut body| {
                                    let drawn = look.body(&mut body);
                                    body.rows(look.row_height(), rows.len(), |row| {
                                        let Some(entry) = rows.get(row.index()) else {
                                            return;
                                        };
                                        // A colour value beside its swatch, as the gpui Theme
                                        // Map shows every colour
                                        // (`showcase-gpui/demo.rs:8987-9011`).
                                        let (cells, colour) =
                                            crate::info::row_cells(entry, (json, preset));
                                        let _ = drawn.row(row, false, |row| {
                                            for (ix, text) in cells.into_iter().enumerate() {
                                                let swatch = colour.filter(|_| ix == 1);
                                                row.col(|ui| {
                                                    list.add(reg, ui, "theme map cell", |ui| {
                                                        let text = egui::RichText::new(text);
                                                        match swatch {
                                                            Some(colour) => {
                                                                crate::info::swatch_cell(
                                                                    ui, r, colour, text,
                                                                )
                                                            }
                                                            None => ui.label(text),
                                                        }
                                                    });
                                                });
                                            }
                                        });
                                    });
                                });
                            })
                        })
                })
            })
            .response
        },
    );
    for (what, note) in super::data::TABLE_NOTES {
        reg.note_last(what, note);
    }
    if overrun.get() > 0.0 {
        let (what, note) = super::data::HEADER_SHORT_NOTE;
        reg.note_last(what, note);
    }
}
