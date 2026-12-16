//! E7: egui_extras' table in the theme's frame, header and rows.

use super::*;

use crate::reads;
use crate::table::{Rows, Sort, Table};
use egui_extras::Column;
use native_theme_egui::native_theme::{ListKind, ListQuery, ListVariant, WidgetState as S};

/// A part of a table in `state`, of an `alternate` row or not.
fn q(state: S, alternate: bool) -> ListQuery {
    ListQuery::new(state).variant(ListKind {
        variant: ListVariant::Table,
        alternate,
    })
}

/// What one table pass answered: the titles' and the rows' responses, and the look's heights.
#[derive(Default)]
struct Drawn {
    titles: Vec<egui::Response>,
    rows: Vec<egui::Response>,
    heights: (f32, f32),
    /// A cell's and a title cell's hovered and active strokes.
    cell_strokes: Vec<[egui::Stroke; 2]>,
}

/// A table of two titles, "Name" sorted `sort`, and four rows of two cells, row `selected`
/// selected, sensing clicks, in `table`'s look.
fn table(t: Table<'_>, sort: Option<Sort>, selected: Option<usize>, drawn: &mut Drawn) {
    let Drawn {
        titles,
        rows,
        heights,
        cell_strokes,
    } = drawn;
    t.show(|builder, look| {
        *heights = (look.row_height(), look.header_height());
        builder
            .sense(egui::Sense::click())
            .column(Column::exact(80.0))
            .column(Column::exact(80.0))
            .header(look.header_height(), |mut row| {
                titles.push(look.title(&mut row, "Name", sort));
                titles.push(look.title(&mut row, "Size", None));
            })
            .body(|mut body| {
                let r: Rows<'_> = look.body(&mut body);
                for i in 0..4 {
                    body.row(look.row_height(), |row| {
                        rows.push(r.row(row, selected == Some(i), |row| {
                            row.col(|ui| {
                                let w = &ui.visuals().widgets;
                                cell_strokes.push([w.hovered.fg_stroke, w.active.fg_stroke]);
                                ui.label(format!("row {i}"));
                            });
                            row.col(|ui| {
                                ui.label("cell");
                            });
                        }));
                    });
                }
            });
    });
}

/// `pass`es of a kde-breeze table until its layout settles, the last at `input`.
fn drawn_at(
    ctx: &egui::Context,
    input: egui::RawInput,
    focused: bool,
    selected: Option<usize>,
) -> (egui::FullOutput, Drawn) {
    for _ in 0..2 {
        let mut d = Drawn::default();
        let _ = pass(ctx, idle(), |ui| {
            table(
                Table::new(ui).focused(focused),
                Some(Sort::Ascending),
                selected,
                &mut d,
            )
        });
    }
    let mut d = Drawn::default();
    let out = pass(ctx, input, |ui| {
        table(
            Table::new(ui).focused(focused),
            Some(Sort::Ascending),
            selected,
            &mut d,
        )
    });
    (out, d)
}

/// The filled rectangles a pass painted exactly on `rect` (or inside it by a margin), in order.
fn fills_on(out: &egui::FullOutput, rect: egui::Rect) -> Vec<egui::Color32> {
    rects(out)
        .into_iter()
        .filter(|r| rect.contains_rect(r.rect) && r.rect.height() >= rect.height() - 1.0)
        .filter(|r| r.fill.a() > 0)
        .map(|r| r.fill)
        .collect()
}

/// kde-breeze's rows and header are its stated heights: a body row's inner height, the cell
/// margin above and below and the row line make K152's 30; the header's, the margin and the
/// line under it make 6 + 18 + 5 + 1 (kde.md B22); the row line is the column line's width.
#[test]
fn the_rows_and_the_header_are_the_stated_heights() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let (_, d) = drawn_at(&ctx, idle(), true, None);
    let mut list = None;
    let _ = pass(&ctx, idle(), |ui| {
        ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
            list = Some(ui.visuals().table);
        });
    });
    let t = list.ok_or("the list scope")?;
    let margin = f32::from(t.cell_margin.top) + f32::from(t.cell_margin.bottom);
    assert_eq!(t.row_stroke.width, t.column_stroke.width, "one grid width");
    assert_eq!(d.heights.0 + margin + t.row_stroke.width, 30.0, "a row");
    assert_eq!(
        d.heights.1 + margin + t.header_stroke.width,
        30.0,
        "the header"
    );
    let rows: Vec<f32> = d.rows.iter().map(|r| r.rect.top()).collect();
    let steps: Vec<f32> = rows.windows(2).map(|w| w[1] - w[0]).collect();
    assert_eq!(steps, vec![30.0; 3], "rows 30 apart: {rows:?}");
    Ok(())
}

/// Each row state draws `list.highlight` of that state under the row, square and whole across
/// both cells (K152: the table's highlight covers the cell): a hovered row, a pressed one, a
/// selected one in a focused view and in a view without the focus.
#[test]
fn every_row_state_has_its_highlight() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let fill = |state: S| {
        reads::fill_of(&r.list.highlight(q(state, false)), "test")
            .ok()
            .flatten()
    };
    let ctx = installed(&theme);
    let (_, d) = drawn_at(&ctx, idle(), true, None);
    let row = d.rows.get(1).ok_or("row 1")?.rect;
    // hovered
    let hover = egui::RawInput {
        events: vec![egui::Event::PointerMoved(row.center())],
        focused: true,
        ..Default::default()
    };
    let (out, _) = drawn_at(&ctx, hover, true, None);
    let want = fill(S::HOVER).ok_or("a hovered row's fill")?;
    assert!(
        fills_on(&out, row).contains(&want),
        "hovered: {:?}",
        fills_on(&out, row)
    );
    // pressed
    let (out, _) = drawn_at(&ctx, pointer(row.center(), true), true, None);
    let pressed = fill(S::HOVER.union(S::PRESSED)).ok_or("a pressed row's fill")?;
    assert!(fills_on(&out, row).contains(&pressed), "pressed");
    // selected, focused and not
    let ctx = installed(&theme);
    let (out, d) = drawn_at(&ctx, idle(), true, Some(2));
    let row = d.rows.get(2).ok_or("row 2")?.rect;
    let want = fill(S::SELECTED).ok_or("a selected row's fill")?;
    assert_eq!(fills_on(&out, row), vec![want], "selected");
    let ctx = installed(&theme);
    let (out, _) = drawn_at(&ctx, idle(), false, Some(2));
    let want = fill(S::SELECTED.union(S::UNFOCUSED_VIEW)).ok_or("an unfocused selection")?;
    assert_eq!(fills_on(&out, row), vec![want], "selected, view unfocused");
    Ok(())
}

/// A selected row of a view without the focus is lettered in
/// `list.item_label(SELECTED | UNFOCUSED_VIEW)`'s colour.
#[test]
fn a_selected_row_of_an_unfocused_view_has_its_text_colour() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let want = reads::text_color_of(
        &r.list
            .item_label(q(S::SELECTED.union(S::UNFOCUSED_VIEW), false)),
    )
    .ok_or("a stated colour")?;
    let ctx = installed(&theme);
    let (out, _) = drawn_at(&ctx, idle(), false, Some(1));
    let colour = flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == "row 1" => {
            Some(t.override_text_color.unwrap_or(t.fallback_color))
        }
        _ => None,
    });
    assert_eq!(colour, Some(want));
    Ok(())
}

/// In a striped table the body's second and fourth rows take the alternate row's fill, the
/// first and third none; a selected odd row shows its highlight over the stripe.
#[test]
fn a_striped_table_stripes_its_odd_rows_under_the_highlight() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let stripe = reads::fill_of(&r.list.row(q(S::NONE, true)), "test")
        .ok()
        .flatten()
        .ok_or("an alternate row's fill")?;
    let selected = reads::fill_of(&r.list.highlight(q(S::SELECTED, true)), "test")
        .ok()
        .flatten()
        .ok_or("a selected row's fill")?;
    let ctx = installed(&theme);
    let mut d = Drawn::default();
    let mut out = None;
    for _ in 0..3 {
        d = Drawn::default();
        out = Some(pass(&ctx, idle(), |ui| {
            table(
                Table::new(ui).focused(true).striped(true),
                None,
                Some(3),
                &mut d,
            )
        }));
    }
    let out = out.ok_or("a pass")?;
    let fills: Vec<Vec<egui::Color32>> = d.rows.iter().map(|r| fills_on(&out, r.rect)).collect();
    assert_eq!(
        fills,
        vec![vec![], vec![stripe], vec![], vec![stripe, selected]],
        "rows 0 to 3"
    );
    Ok(())
}

/// A sorted title of kde-breeze draws `marks.arrow` pointing up for an ascending sort (K47), in
/// `list.sort_arrow`'s colour, right of its label; its AccessKit node is a column header sorted
/// ascending, the unsorted one's sorted no way; a row's node is a row, selected or not.
#[test]
fn a_sorted_title_has_its_arrow_and_both_speak() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let arrow = reads::icon(&r.list.sort_arrow(q(S::NONE, false))).ok_or("a stated colour")?;
    let ctx = installed(&theme);
    let (out, d) = drawn_at(&ctx, idle(), true, Some(0));
    let name = d.titles.first().ok_or("a title")?;
    let lines = flat(&out.shapes)
        .into_iter()
        .filter(|s| match s {
            egui::Shape::Mesh(m) => {
                name.rect.contains_rect(m.calc_bounds())
                    && m.vertices.iter().any(|v| v.color == arrow)
            }
            egui::Shape::Path(p) => name.rect.contains_rect(p.visual_bounding_rect()),
            _ => false,
        })
        .count();
    assert!(lines > 0, "the arrow in the title's cell");
    let n = node(&out, name.id);
    assert_eq!(n.role(), egui::accesskit::Role::ColumnHeader);
    assert_eq!(
        n.sort_direction(),
        Some(egui::accesskit::SortDirection::Ascending)
    );
    let size = node(&out, d.titles.get(1).ok_or("a title")?.id);
    assert_eq!(size.sort_direction(), None);
    let first = node(&out, d.rows.first().ok_or("a row")?.id);
    assert_eq!(first.role(), egui::accesskit::Role::Row);
    assert_eq!(first.is_selected(), Some(true));
    let second = node(&out, d.rows.get(1).ok_or("a row")?.id);
    assert_eq!(second.is_selected(), Some(false));
    Ok(())
}

/// A hovered title's section takes `list.header(HOVER)`'s fill, and the line between the two
/// titles stands on the last `separator.thickness` before the second one's cell, in
/// `list.header_separator`'s fill; none before the first.
#[test]
fn a_title_is_its_sections_state_and_its_line() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let (_, d) = drawn_at(&ctx, idle(), true, None);
    let [name, size] = [d.titles.first(), d.titles.get(1)];
    let (name, size) = (name.ok_or("a title")?.rect, size.ok_or("a title")?.rect);
    let hover = egui::RawInput {
        events: vec![egui::Event::PointerMoved(name.center())],
        focused: true,
        ..Default::default()
    };
    let (out, _) = drawn_at(&ctx, hover, true, None);
    let want = reads::fill_of(&r.list.header(q(S::HOVER, false)), "test")
        .ok()
        .flatten()
        .ok_or("a hovered section's fill")?;
    assert!(fills_on(&out, name).contains(&want), "hovered section");
    let line = reads::fill_of(&r.list.header_separator(q(S::NONE, false)), "test")
        .ok()
        .flatten()
        .ok_or("the separator's fill")?;
    let width = r.separator.thickness;
    let lines: Vec<egui::Rect> = rects(&out)
        .into_iter()
        .filter(|s| s.fill == line && s.rect.height() == size.height())
        .map(|s| s.rect)
        .collect();
    assert_eq!(
        lines,
        vec![egui::Rect::from_x_y_ranges(
            size.left() - width..=size.left(),
            size.y_range()
        )]
    );
    Ok(())
}

/// The cells keep the list scope's hovered and active strokes, a title's cell too, where the
/// table's `Ui` draws its resize lines in the splitter's.
#[test]
fn the_cells_keep_the_callers_strokes() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let mut own = None;
    let _ = pass(&ctx, idle(), |ui| {
        ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
            let w = &ui.visuals().widgets;
            own = Some([w.hovered.fg_stroke, w.active.fg_stroke]);
        });
    });
    let own = own.ok_or("the list scope")?;
    let (_, d) = drawn_at(&ctx, idle(), true, None);
    assert!(!d.cell_strokes.is_empty());
    assert!(
        d.cell_strokes.iter().all(|s| *s == own),
        "{:?}",
        d.cell_strokes
    );
    Ok(())
}

/// The frame's two lower corners are filled outside their arcs in the backdrop given, under
/// the frame's line stroked once more.
#[test]
fn the_lower_corners_are_the_backdrop_under_the_line() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let backdrop = egui::Color32::from_rgb(1, 2, 3);
    let mut out = None;
    for _ in 0..3 {
        let mut d = Drawn::default();
        out = Some(pass(&ctx, idle(), |ui| {
            table(Table::new(ui).backdrop(backdrop), None, None, &mut d)
        }));
    }
    let shapes = flat(&out.ok_or("a pass")?.shapes);
    let corners: Vec<usize> = shapes
        .iter()
        .enumerate()
        .filter(|(_, s)| match s {
            egui::Shape::Mesh(m) => {
                !m.vertices.is_empty() && m.vertices.iter().all(|v| v.color == backdrop)
            }
            _ => false,
        })
        .map(|(at, _)| at)
        .collect();
    assert_eq!(corners.len(), 2, "two corners");
    let last = corners.last().copied().ok_or("a corner")?;
    let stroked = shapes.iter().skip(last).any(|s| match s {
        egui::Shape::Rect(r) => r.stroke.width > 0.0 && r.fill.a() == 0,
        _ => false,
    });
    assert!(stroked, "the line over the corners");
    Ok(())
}

/// With no atlas the table is egui_extras' own: the same shapes as a plain `TableBuilder`.
#[test]
fn without_an_atlas_the_table_is_egui_extras_own() {
    let draw = |ours: bool| {
        let ctx = bare();
        let mut out = None;
        for _ in 0..3 {
            out = Some(pass(&ctx, idle(), |ui| {
                let add = |builder: egui_extras::TableBuilder<'_>, height: f32| {
                    builder.column(Column::exact(80.0)).body(|mut body| {
                        for i in 0..3 {
                            body.row(height, |mut row| {
                                row.col(|ui| {
                                    ui.label(format!("row {i}"));
                                });
                            });
                        }
                    });
                };
                if ours {
                    Table::new(ui).show(|builder, look| add(builder, look.row_height()));
                } else {
                    let height = ui.spacing().interact_size.y;
                    add(egui_extras::TableBuilder::new(ui), height);
                }
            }));
        }
        out.map(|o| flat(&o.shapes)).unwrap_or_default()
    };
    assert_eq!(draw(true), draw(false));
}
