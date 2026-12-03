//! Theme Map (spec §10.4): every `mapping.toml` row in a table, filtered by verdict, in
//! `Role::List` — the siblings' Theme Map pages list their toolkit's slots; this one lists the
//! manifest that maps egui's.

use native_theme::ListVariant;
use native_theme_egui::convert::to_margin;
use native_theme_egui::{Role, RoleVariant};

use super::basic::{inner_corners, list_frame};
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
    // The header as the Data page's table has it (`TableHeader`).
    let head = super::data::TableHeader::of(ui, r);
    let mut header_notes = [None; 2];
    demo::scoped_container(
        reg,
        ui,
        Role::List,
        RoleVariant::Normal,
        "theme map",
        |ui, list, reg| {
            let heights = super::data::TableRows::of(ui, r, &head.font);
            header_notes = heights.header_notes();
            const TITLES: [&str; 4] = ["Leaf", "Value", "Verdict", "Sinks / upstream"];
            let title_width = |ui: &egui::Ui, title: &str| heights.title_width(ui, &head, title);
            let (value_floor, sinks_floor) =
                (title_width(ui, TITLES[1]), title_width(ui, TITLES[3]));
            let homes = rows.iter().map(|r| r.home.as_str());
            let leaf_text = heights.widest(ui, &head, TITLES[0], homes);
            let verdicts = rows.iter().map(|r| r.verdict.name());
            let verdict = heights.widest(ui, &head, TITLES[2], verdicts);
            // All widths here are inner ones, a cell's less its margin (egui_extras-0.38.0
            // `src/table.rs`, `TableBuilder`, "Sizes and coordinates").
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
            // The room is what the four columns' inner widths share: the view's width less the
            // scroll bar's (egui_extras-0.38.0 `src/table.rs`, `available_width`), the four
            // cells' margins and the three lines between them, each taking its width as space
            // (`column_spacing`). Where the headers alone are wider than the page,
            // the rest is reached by scrolling across: the page itself scrolls only down, and
            // the content of a horizontal `ScrollArea` is first given its width
            // (`egui/src/containers/scroll_area.rs:784-798`).
            // Nested in the page's scroll area (`demo::nested_scroll`), the table's own body in it.
            // The list's frame round the table with its scroll bars; the table's fills rounded
            // inside it, on the left alone where the vertical bar takes room between the cells and
            // the frame. The columns are always laid out less the bar's width
            // (`available_width`), but the body's area takes that width only while its bar is
            // shown, else its cells' alone, which the frame then hugs; and whether it is shown
            // while a frame is laid out is what the frame before found (egui-0.38.0
            // `src/containers/scroll_area.rs`, `ScrollArea::begin`, `current_bar_use` from
            // `State::show_scroll`). So the corners follow the frame before too: whether the
            // rows overran their view (`Prepared::end`, `content_is_too_large`), which egui
            // repaints for where it changes.
            let (frame, inner_radius) = list_frame(r, ListVariant::Table);
            // Where the rows or the columns overran their view in the frame before, a band is left
            // below the table, the inside's radius rounded up: the view then ends where the
            // frame's bottom arcs begin, so neither the row it cuts, which is square, nor a scroll
            // bar covers them. A table that fits has none, and its last row is rounded.
            let cut_id = ui.scope_id().with("theme map/cut");
            let cut = ui.data(|d| d.get_temp::<bool>(cut_id)) == Some(true);
            let frame = if cut {
                let bottom = [None, None, Some(inner_radius.ceil()), None];
                frame.inner_margin(to_margin(frame.inner_margin, bottom))
            } else {
                frame
            };
            let band = f32::from(frame.inner_margin.bottom);
            let out = frame.show(ui, |ui| {
                // No fade over the rows at the table's edges, as on the Basic page's list: it
                // repaints the rows' text, and the theme states no such effect (egui-0.38.0
                // `src/containers/scroll_area.rs`, `paint_fade_areas_impl`).
                ui.spacing_mut().scroll.fade.strength = 0.0;
                demo::nested_scroll(ui, |ui| {
                    egui::ScrollArea::horizontal()
                        .id_salt("theme map/across")
                        .show(ui, |ui| {
                            super::data::one_line_cells(ui);
                            let bar = ui.spacing().scroll.allocated_width();
                            let overran_id = ui.scope_id().with("theme map/overran");
                            let overran = ui.data(|d| d.get_temp::<bool>(overran_id)) == Some(true);
                            let right = bar <= 0.0 || !overran;
                            ui.visuals_mut().table.corner_radius =
                                inner_corners(inner_radius, [true, right, !cut, right && !cut]);
                            let table = ui.visuals().table;
                            let room = ui.available_rect_before_wrap().width()
                                - bar
                                - 4.0 * table.cell_margin.sum().x
                                - 3.0 * table.column_stroke.width;
                            let leaf = leaf_text
                                .min(room - verdict - value_floor - sinks_floor)
                                .max(title_width(ui, TITLES[0]));
                            let body = egui_extras::TableBuilder::new(ui)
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
                            let overran = body.inner_rect.height().ceil() < body.content_size.y;
                            ui.data_mut(|d| d.insert_temp(overran_id, overran));
                            // The view without the band, so that rows which fit in it lose the
                            // band they overran their view with.
                            body.content_size.y > (body.inner_rect.height() + band).ceil()
                        })
                })
            });
            let across = out.inner;
            let wide = across.content_size.x > across.inner_rect.width().ceil();
            let overrun = across.inner || wide;
            if overrun != cut {
                ui.data_mut(|d| d.insert_temp(cut_id, overrun));
                ui.ctx().request_repaint();
            }
            out.response
        },
    );
    reg.note_last(
        "the band below a scrolled table",
        "a table that scrolls ends its view where the frame's bottom arcs begin: egui clips a \
         scroll area to a rectangle, rounds the header's and the last row's fills alone \
         (egui-0.38.0 src/style/table_style.rs:62-66), and egui_extras' TableBuilder has no \
         scroll_bar_rect, so in the arcs' height a cut row and the scroll bars would cover the \
         frame's corners",
    );
    for (what, note) in header_notes.into_iter().flatten() {
        reg.note_last(what, note);
    }
}
