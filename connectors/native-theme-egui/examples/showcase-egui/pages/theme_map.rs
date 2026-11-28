//! Theme Map (spec §10.4): every `mapping.toml` row in a table, filtered by verdict, in
//! `Role::List` — the siblings' Theme Map pages list their toolkit's slots; this one lists the
//! manifest that maps egui's.

use native_theme_egui::{Role, RoleVariant};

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
    let r = atlas.next_shown(ui.ctx());
    // The header as the Data page's table has it (`TableHeader`).
    let head = super::data::TableHeader::of(ui, r);
    let (header_font, header_color) = (head.font.clone(), head.color);
    demo::scoped_container(
        reg,
        ui,
        Role::List,
        RoleVariant::Normal,
        "theme map",
        |ui, list, reg| {
            let heights = super::data::TableRows::of(ui, r, &header_font);
            const TITLES: [&str; 4] = ["Leaf", "Value", "Verdict", "Sinks / upstream"];
            // A header's text as drawn, its width rounded up to a whole point, and the sides a
            // header cell takes inside its column (`CellSides::inside`).
            let title_width = |ui: &egui::Ui, title: &str| {
                ui.fonts_mut(|f| {
                    f.layout_no_wrap(title.to_string(), header_font.clone(), header_color)
                })
                .size()
                .x
                .ceil()
                    + heights.sides.inside(true)
            };
            let (value_floor, sinks_floor) =
                (title_width(ui, TITLES[1]), title_width(ui, TITLES[3]));
            // A body cell's text as drawn, in the font a label takes in the scope
            // (`FontSelection::Default`), its width rounded up to a whole point, and the sides a
            // body cell takes inside its column; the widest of `texts` and the header's `title`.
            let font = egui::FontSelection::Default.resolve(ui.style());
            let widest = |ui: &egui::Ui, title: &str, texts: &mut dyn Iterator<Item = &str>| {
                texts
                    .map(|text| {
                        ui.fonts_mut(|f| {
                            f.layout_no_wrap(text.to_string(), font.clone(), header_color)
                        })
                        .size()
                        .x
                        .ceil()
                            + heights.sides.inside(false)
                    })
                    .fold(title_width(ui, title), f32::max)
            };
            let leaf_text = widest(ui, TITLES[0], &mut rows.iter().map(|r| r.home.as_str()));
            let verdict = widest(ui, TITLES[2], &mut rows.iter().map(|r| r.verdict.name()));
            // The leaf and the verdict as wide as their widest text among the rows the filter
            // shows, its header's included, from those texts each frame, not from what the cells
            // in view drew, so a scroll never moves them; the leaf at most the room the other
            // three columns leave at their headers' widths, and clipped, as an exact column is
            // (egui_extras `table.rs:72-76`), so a home too long for
            // it is cut short and shown whole on hover (`super::data::one_line_cells`), as a
            // value or a sink is: at a large text scale the longest homes are wider than the
            // view. The value and the sinks share what is left equally (`sizing.rs:141-166`),
            // each at least its header's text (`Column::at_least`, a remainder's `range.min`,
            // `:146-153`) and clipped, so a text too long for it is cut short and shown whole on
            // hover. A clipped remainder is sized from the room each frame, never from what its
            // cells drew (`table.rs:617-646`), so a filter or a scroll never leaves it narrower
            // than the room, as a clipped auto column would be (`:844-846`, its cells' widths).
            // The room is the table's, its view's width less its scroll bar's
            // (`table.rs:439-443`, `Table::available_width`), less the spacing between its four
            // columns (`sizing.rs:139`). Where the headers alone are wider than the page,
            // the rest is reached by scrolling across: the page itself scrolls only down, and
            // the content of a horizontal `ScrollArea` is first given its width
            // (`egui/src/containers/scroll_area.rs:784-798`).
            // nested in the page's scroll area (`demo::nested_scroll`), the table's own body in it
            let out = ui.scope(|ui| {
                demo::nested_scroll(ui, |ui| {
                    egui::ScrollArea::horizontal()
                        .id_salt("theme map/across")
                        .show(ui, |ui| {
                            heights.lay_out(ui);
                            let room = ui.available_rect_before_wrap().width()
                                - ui.spacing().scroll.allocated_width()
                                - 3.0 * ui.spacing().item_spacing.x;
                            let leaf = leaf_text
                                .min(room - verdict - value_floor - sinks_floor)
                                .max(title_width(ui, TITLES[0]));
                            egui_extras::TableBuilder::new(ui)
                                .striped(true)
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
                                .header(heights.header, |mut header| {
                                    for title in TITLES {
                                        header.col(|ui| {
                                            heights.header_cell(ui, |ui| {
                                                list.add(reg, ui, "theme map header", |ui| {
                                                    ui.label(heights.title(&head, title))
                                                })
                                            });
                                        });
                                    }
                                })
                                .body(|body| {
                                    body.rows(heights.body, rows.len(), |mut row| {
                                        if let Some(entry) = rows.get(row.index()) {
                                            // A colour value beside its swatch, as the gpui Theme
                                            // Map shows every colour
                                            // (`showcase-gpui/demo.rs:8987-9011`).
                                            let (cells, colour) =
                                                crate::info::row_cells(entry, (json, preset));
                                            for (ix, text) in cells.into_iter().enumerate() {
                                                let swatch = colour.filter(|_| ix == 1);
                                                row.col(|ui| {
                                                    heights.body_cell(ui, |ui| {
                                                        list.add(reg, ui, "theme map cell", |ui| {
                                                            match swatch {
                                                                Some(colour) => {
                                                                    crate::info::swatch_cell(
                                                                        ui,
                                                                        r,
                                                                        colour,
                                                                        heights.cell(text),
                                                                    )
                                                                }
                                                                None => {
                                                                    ui.label(heights.cell(text))
                                                                }
                                                            }
                                                        })
                                                    });
                                                });
                                            }
                                        }
                                    });
                                });
                        })
                })
            });
            out.response
        },
    );
}
