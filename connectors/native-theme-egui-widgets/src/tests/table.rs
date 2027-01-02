//! E7: egui_extras' table in the theme's frame, header and rows.

use super::*;

use crate::reads;
use crate::table::{self as tables, Rows, Sort, Table};
use egui_extras::Column;
use native_theme_egui::native_theme::{
    ListInteraction, ListKind, ListQuery, ListVariant, PartStyle, WidgetState as S,
};

mod filled;
mod header_layers;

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
    /// The body cells' hovered and active strokes, then the title cells'.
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
        cell_strokes.extend(look.title_strokes.borrow().iter().map(|&(h, a)| [h, a]));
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

/// In a `Ui` that lays its widgets in a row a table's rows lie under its titles, as in a column,
/// under a theme and without an atlas.
#[test]
fn in_a_row_a_tables_rows_lie_under_its_titles() -> TestResult {
    for ctx in [
        bare(),
        installed(&NtTheme::preset(Preset::KdeBreeze)),
        installed(&NtTheme::preset(Preset::Material3)),
    ] {
        let mut d = Drawn::default();
        for _ in 0..3 {
            d = Drawn::default();
            let _ = pass(&ctx, idle(), |ui| {
                ui.horizontal_top(|ui| {
                    ui.label("Beside");
                    table(Table::new(ui), None, Some(1), &mut d);
                });
            });
        }
        let title = d.titles.first().ok_or("no title")?.rect;
        let row = d.rows.first().ok_or("no row")?.rect;
        assert!(
            row.top() > title.center().y && row.left() < title.center().x,
            "the first row {row:?}, the first title {title:?}"
        );
    }
    Ok(())
}

/// A table asked nothing about its focus holds it while one of its rows has egui's focus, and not
/// while a widget beside it has, though the window is active: its frame's line follows.
#[test]
fn a_table_holds_the_focus_while_a_row_of_it_does() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed_still(&theme);
    let mut beside = None;
    let mut shown = || {
        let mut d = Drawn::default();
        let out = pass(&ctx, idle(), |ui| {
            beside = Some(ui.button("Beside").id);
            table(Table::new(ui), None, Some(1), &mut d);
        });
        (out, d, beside)
    };
    let line = |state: S| reads::stroke_color_of(&r.list.container(q(state, false)));
    let (held, left) = (line(S::FOCUSED), line(S::NONE));
    assert_ne!(held, left, "else this proves nothing");
    let _ = shown();
    let (out, d, beside) = shown();
    let third = d.rows.get(2).ok_or("the third row")?;
    let (row, place) = (third.id, third.rect);
    // the frame's line, round the row, and not the button's own
    let framed = |out: &egui::FullOutput, colour: Option<egui::Color32>| {
        rects(out).iter().any(|s| {
            s.rect.contains_rect(place) && s.stroke.width > 0.0 && Some(s.stroke.color) == colour
        })
    };
    assert!(!framed(&out, held), "no focus anywhere");
    ctx.memory_mut(|m| m.request_focus(row));
    let _ = shown();
    let (out, ..) = shown();
    assert!(framed(&out, held), "a row has the focus");
    ctx.memory_mut(|m| m.request_focus(beside.unwrap_or(egui::Id::NULL)));
    let _ = shown();
    let (out, ..) = shown();
    assert!(!framed(&out, held), "the button beside it has");
    Ok(())
}

/// A selected row's fill and text, over every preset and ios-13 with a fill of its own for an
/// unfocused view's (no preset without `list.interaction` states one), light and dark: where the theme states no
/// `list.interaction` a click gives the table no focus, so the row is a focused view's before and
/// after one, and `UNFOCUSED_VIEW`'s while another widget has the focus, in an inactive window
/// and where the application says the view has not the focus ([`Table::focused`]); where it
/// states one, a view no click focused yet is `UNFOCUSED_VIEW`'s and a click focuses it.
#[test]
fn a_selected_row_is_unfocused_only_where_egui_knows_the_focus_elsewhere() -> TestResult {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Case {
        Rest,
        Clicked,
        Beside,
        Inactive,
        Told,
    }
    let (mut wrong, mut told_apart) = (Vec::new(), 0);
    let apart = "[[widgets.list.rules]]\nstates = [\"selected\", \"unfocused_view\"]\n\
                 highlight.fill = \"#00c000\"\n";
    let themes = Preset::ALL
        .iter()
        .map(|&preset| (preset.as_str(), NtTheme::preset(preset)))
        .chain([("ios-13, apart", patched_theme(Preset::Ios13, apart))]);
    for (name, theme) in themes {
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            for case in [
                Case::Rest,
                Case::Clicked,
                Case::Beside,
                Case::Inactive,
                Case::Told,
            ] {
                let ctx = installed_still(&theme);
                ctx.set_theme(scheme);
                let shown = |mut input: egui::RawInput| {
                    input.focused = case != Case::Inactive;
                    let (mut d, mut beside) = (Drawn::default(), None);
                    let out = pass(&ctx, input, |ui| {
                        beside = Some(ui.button("Beside").id);
                        let mut t = Table::new(ui);
                        if case == Case::Told {
                            t = t.focused(false);
                        }
                        table(t, None, Some(2), &mut d);
                    });
                    (out, d, beside)
                };
                let _ = shown(idle());
                let (_, d, beside) = shown(idle());
                let row = d.rows.get(2).ok_or("the third row")?.rect;
                match case {
                    Case::Clicked => {
                        let at = row.right_center() - egui::vec2(10.0, 0.0);
                        let _ = shown(pointer(at, true));
                        let _ = shown(pointer(at, false));
                        let _ = shown(moved(egui::pos2(500.0, 500.0)));
                    }
                    Case::Beside => {
                        ctx.memory_mut(|m| m.request_focus(beside.unwrap_or(egui::Id::NULL)));
                    }
                    Case::Rest | Case::Inactive | Case::Told => {}
                }
                let _ = shown(idle());
                let (out, ..) = shown(idle());
                let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
                let r = atlas.resolved(&ctx).ok_or("no theme")?;
                let lit =
                    case == Case::Clicked || case == Case::Rest && r.list.interaction.is_none();
                let asked = |state: S| {
                    let fill = reads::fill_of(&r.list.highlight(q(state, false)), "a row's fill");
                    let ink = reads::text_color_of(&r.list.item_label(q(state, false)));
                    (fill.ok().flatten(), ink)
                };
                let (focused, left) = (asked(S::SELECTED), asked(S::SELECTED | S::UNFOCUSED_VIEW));
                told_apart += usize::from(focused != left && r.list.interaction.is_none());
                let (fill, ink) = if lit { focused } else { left };
                let at = format!("{name} {scheme:?} {case:?}");
                // the fills over the row's middle, a theme's inset or a rounding to device pixels
                // aside
                let fills: Vec<egui::Color32> = rects(&out)
                    .into_iter()
                    .filter(|r| row.expand(1.0).contains_rect(r.rect))
                    .filter(|r| r.rect.contains(row.center()))
                    .map(|r| r.fill)
                    .collect();
                if fill.is_some_and(|fill| fill.a() > 0 && !fills.contains(&fill)) {
                    wrong.push(format!("{at}: {fill:?} is not in {fills:?}"));
                }
                let drawn = lettered(&out, "row 2")?;
                if ink.is_some_and(|ink| ink != drawn) {
                    wrong.push(format!("{at}: lettered {drawn:?}, not {ink:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(told_apart > 0, "no preset states the two apart");
    Ok(())
}

/// K212 and the press on a header: the view takes the focus at the press on its header or its
/// scroll bar and keeps it after the release beside them, its handle the focused view's; an
/// arrow key goes on to its rows, and a row that has the focus keeps it through a press on the
/// bar.
#[test]
fn a_press_on_the_header_or_the_bar_focuses_the_view() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed_still(&theme);
    let (mut beside, mut header, mut rows) = (None, None, Vec::new());
    let mut shown = |input| {
        rows.clear();
        let out = pass(&ctx, input, |ui| {
            beside = Some(ui.button("Beside").id);
            Table::new(ui).show(|builder, look| {
                let builder = builder
                    .sense(egui::Sense::click())
                    .max_scroll_height(100.0)
                    .column(Column::exact(80.0));
                let titles = builder.header(look.header_height(), |mut row| {
                    header = Some(look.title(&mut row, "Name", None).rect);
                });
                titles.body(|mut body| {
                    let shown = look.body(&mut body);
                    for i in 0..40 {
                        body.row(look.row_height(), |row| {
                            let cell = |row: &mut egui_extras::TableRow<'_, '_>| {
                                row.col(|ui| {
                                    ui.label(format!("row {i}"));
                                });
                            };
                            rows.push(shown.row(row, false, cell).id);
                        });
                    }
                });
            });
        });
        (out, beside, header, rows.clone())
    };
    let handle = |state: S| reads::fill_of(&r.scrollbar.thumb(state), "a handle");
    let (focused, left) = (handle(S::NONE), handle(S::UNFOCUSED_VIEW));
    assert_ne!(focused, left, "else this proves nothing");
    let handle = |out: &egui::FullOutput| {
        rects(out)
            .into_iter()
            .find(|s| Ok(Some(s.fill)) == focused || Ok(Some(s.fill)) == left)
    };
    let focus = || ctx.memory(egui::Memory::focused);
    let away = egui::pos2(300.0, 300.0);
    for _ in 0..60 {
        let _ = shown(idle());
    }
    let (out, beside, header, rows) = shown(idle());
    let bar = handle(&out).ok_or("the handle")?;
    assert_eq!(Ok(Some(bar.fill)), left);
    let header = header.ok_or("the header")?.center();
    // the press on the header section leaves no item current, so Down goes to the first row; the
    // press on the bar keeps it, and Down goes on to the second (kde-more.md K274 (3), K273 (2))
    for (at, next) in [(header, 0), (bar.rect.center(), 1)] {
        ctx.memory_mut(|m| m.request_focus(beside.unwrap_or(egui::Id::NULL)));
        let _ = shown(idle());
        let _ = shown(pointer(at, true));
        let held = focus();
        assert!(held.is_some() && held != beside, "at the press on {at:?}");
        let _ = shown(pointer(at, false));
        assert_eq!(focus(), held, "at the release on {at:?}");
        let _ = shown(egui::RawInput {
            events: vec![egui::Event::PointerMoved(away)],
            ..idle()
        });
        let view = focus().ok_or("the view has the focus")?;
        assert!(!rows.contains(&view));
        let (out, ..) = shown(idle());
        let fill = handle(&out).ok_or("the handle")?.fill;
        assert_eq!(Ok(Some(fill)), focused, "after a press on {at:?}");
        let _ = shown(pressed(egui::Key::ArrowDown));
        let _ = shown(idle());
        assert_eq!(focus(), rows.get(next).copied(), "the arrow goes on");
    }
    // the second row has the focus now
    let _ = shown(pointer(bar.rect.center(), true));
    let _ = shown(pointer(bar.rect.center(), false));
    let _ = shown(idle());
    assert_eq!(focus(), rows.get(1).copied(), "the row keeps it");
    Ok(())
}

/// A row clicked on its second cell has the focus with another table beside its own, shown before
/// it or after.
#[test]
fn a_row_keeps_the_focus_beside_another_table() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let shown = |input: egui::RawInput| {
        let mut both = [Drawn::default(), Drawn::default()];
        let _ = pass(&ctx, input, |ui| {
            for (i, drawn) in both.iter_mut().enumerate() {
                ui.push_id(i, |ui| table(Table::new(ui), None, None, drawn));
            }
        });
        both.map(|drawn| drawn.rows)
    };
    for _ in 0..3 {
        let _ = shown(idle());
    }
    for which in 0..2 {
        let [first, second] = shown(idle());
        let row = [first, second][which].get(1).ok_or("a row")?.clone();
        let cell = row.rect.right_center() - egui::vec2(10.0, 0.0);
        let _ = shown(pointer(cell, true));
        let _ = shown(pointer(cell, false));
        let _ = shown(idle());
        assert_eq!(ctx.memory(|m| m.focused()), Some(row.id), "table {which}");
    }
    Ok(())
}

/// A row in a dialog with a default button, clicked on its second cell, keeps the focus.
#[test]
fn a_row_in_a_dialog_keeps_the_focus() -> TestResult {
    use crate::dialog::{Choice, Dialog, buttons};
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let shown = |secs: f64, events: Vec<egui::Event>| {
        let mut drawn = Drawn::default();
        let input = egui::RawInput {
            time: Some(secs),
            events,
            focused: true,
            ..at(secs)
        };
        let _ = pass(&ctx, input, |ui| {
            let dialog = Dialog::new(egui::Id::unique("rows")).default_button(Choice::Accept);
            let _ = dialog.show(
                ui.ctx(),
                |ui| table(Table::new(ui), None, None, &mut drawn),
                |ui| {
                    let _ = buttons(ui, "Yes", "No");
                },
            );
        });
        drawn.rows
    };
    for i in 0..6 {
        let _ = shown(f64::from(i), vec![]);
    }
    let row = shown(6.0, vec![]).get(1).ok_or("a row")?.clone();
    let cell = row.rect.right_center() - egui::vec2(10.0, 0.0);
    let _ = shown(6.1, pointer(cell, true).events);
    let _ = shown(6.2, pointer(cell, false).events);
    let _ = shown(6.3, vec![]);
    assert_eq!(ctx.memory(|m| m.focused()), Some(row.id));
    Ok(())
}

/// The fills of the frame and of a selected row's highlight, shapes of their own, end under
/// their lines where the alignment says, the lines inside the box at each.
#[test]
fn the_frame_and_a_row_are_filled_as_far_as_their_align_says() -> TestResult {
    for (align, end) in [("inside", 0.0), ("center", 0.5), ("outside", 1.0)] {
        let stroke =
            format!("stroke = {{ width = 2.0, color = \"#00ff0080\", align = \"{align}\" }}");
        let theme = patched_theme(
            Preset::KdeBreeze,
            &format!(
                "[[widgets.list.rules]]\nstates = []\ncontainer.fill = \"#ff00ff\"\n\
                 container.{stroke}\ncontainer.stroke_inset = 1.0\n\n\
                 [[widgets.list.rules]]\nstates = [\"selected\"]\n\
                 highlight.fill = \"#0000ff\"\nhighlight.{stroke}\nhighlight.stroke_inset = 1.0\n"
            ),
        );
        let ctx = installed_still(&theme);
        let (out, _) = drawn_at(&ctx, idle(), true, Some(1));
        let drawn = rects(&out);
        let inset = end + end;
        for fill in [
            egui::Color32::from_rgb(0xff, 0, 0xff),
            egui::Color32::from_rgb(0, 0, 0xff),
        ] {
            let filled = drawn
                .iter()
                .find(|s| s.fill == fill)
                .ok_or(format!("{align}: {fill:?}"))?;
            let own = filled.rect.expand(inset);
            let lined = drawn.iter().filter(|s| {
                s.stroke.width == 2.0
                    && s.stroke.color.a() > 0
                    && s.fill.a() == 0
                    && (s.rect.min - own.min).length() < 0.01
                    && (s.rect.max - own.max).length() < 0.01
            });
            assert_eq!(lined.count(), 1, "{align}: {fill:?} in {own:?}");
        }
    }
    Ok(())
}

/// K194: the frame's line takes the focused colour over 100 ms and leaves it the same.
#[test]
fn a_tables_line_fades_with_its_focus() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let mut row = egui::Id::NULL;
    let mut place = egui::Rect::NOTHING;
    let mut line = |ms: f64| {
        let mut out = egui::FullOutput::default();
        for _ in 0..2 {
            let mut d = Drawn::default();
            out = pass(&ctx, at(2.0 + ms / 1000.0), |ui| {
                table(Table::new(ui), None, None, &mut d);
            });
            if let Some(third) = d.rows.get(2) {
                (row, place) = (third.id, third.rect);
            }
        }
        let framed = |s: &egui::epaint::RectShape| {
            s.rect.contains_rect(place) && s.stroke.width > 0.0 && s.stroke.color.a() > 0
        };
        let line = rects(&out).into_iter().find(framed);
        (line.map(|s| s.stroke.color), row)
    };
    let stated = |state: S| reads::stroke_color_of(&r.list.container(q(state, false)));
    let (held, left) = (stated(S::FOCUSED), stated(S::NONE));
    let (_, row) = line(-500.0);
    assert_eq!(line(0.0).0, left);
    ctx.memory_mut(|m| m.request_focus(row));
    let _ = line(0.0);
    let (half, _) = line(50.0);
    assert!(half != left && half != held, "{half:?} on its way");
    assert_eq!(line(100.0).0, held);
    ctx.memory_mut(|m| m.surrender_focus(row));
    assert_eq!(line(200.0).0, held);
    assert_eq!(line(250.0).0, half);
    assert_eq!(line(300.0).0, left);
    Ok(())
}

/// K200: the section under the pointer fades in over 100 ms and the one it left fades out over
/// the next 100, both in one pass.
#[test]
fn a_titles_section_fades_both_ways() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let shown = |ms: f64, events: Vec<egui::Event>| {
        let mut d = Drawn::default();
        let mut out = egui::FullOutput::default();
        for events in [events, vec![]] {
            d = Drawn::default();
            let input = egui::RawInput {
                events,
                ..at(2.0 + ms / 1000.0)
            };
            out = pass(&ctx, input, |ui| {
                table(Table::new(ui), None, None, &mut d);
            });
        }
        let titles: Vec<egui::Rect> = d.titles.iter().map(|t| t.rect).collect();
        // the section's fill is the last laid on the title's own rectangle
        let sections: Vec<Option<egui::Color32>> = titles
            .iter()
            .map(|title| {
                let on = |s: &egui::epaint::RectShape| is_section(s.rect, *title) && s.fill.a() > 0;
                rects(&out).into_iter().rfind(on).map(|s| s.fill)
            })
            .collect();
        (titles, sections)
    };
    let hovered = reads::fill_of(&r.list.header(q(S::HOVER, false)), "test")
        .ok()
        .flatten();
    assert!(hovered.is_some(), "a hovered section's fill");
    let (titles, _) = shown(-500.0, vec![]);
    let centres: Vec<egui::Pos2> = titles.iter().map(egui::Rect::center).collect();
    let [first, second] = centres.as_slice() else {
        return Err("two titles".into());
    };
    let over = |pos: &egui::Pos2| vec![egui::Event::PointerMoved(*pos)];
    let (_, at_start) = shown(0.0, over(first));
    assert_ne!(at_start.first(), Some(&hovered), "it sets off");
    let (_, half) = shown(50.0, vec![]);
    assert_ne!(half.first(), Some(&hovered));
    assert_ne!(half.first(), at_start.first());
    let (_, whole) = shown(100.0, vec![]);
    assert_eq!(whole.first(), Some(&hovered));
    let _ = shown(200.0, over(second));
    let (_, both) = shown(250.0, vec![]);
    assert_eq!(both.first(), half.first(), "half gone");
    assert_eq!(both.get(1), half.first(), "half there");
    let (_, done) = shown(300.0, vec![]);
    assert_eq!(done.first(), at_start.first());
    assert_eq!(done.get(1), Some(&hovered));
    Ok(())
}

/// Whether `rect` is the section of the title whose cell is `title`: the cell, and below it as
/// far as the line under the header, which lies over the section's fill (kde-more.md K218).
fn is_section(rect: egui::Rect, title: egui::Rect) -> bool {
    rect.min == title.min && rect.max.x == title.max.x && rect.max.y >= title.max.y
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

/// Rows lettered in the theme's own line stand edge to edge at 1, 1.25 and 2, and a stated height
/// is kept (windows-11's 40). Were a row as high as adwaita's line box alone, 17.73, its galley,
/// 18 high, would run over it and the next row would start 0.27 below its edge.
#[test]
fn the_rows_stand_edge_to_edge_at_every_scale() -> TestResult {
    let mut lines = 0;
    for preset in [
        Preset::Adwaita,
        Preset::Windows11,
        Preset::KdeBreeze,
        Preset::Material3,
    ] {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        let label = r.list.item_label(q(S::NONE, false));
        let line = if label
            .stated
            .contains(native_theme_egui::native_theme::TextStated::LINE_HEIGHT)
        {
            label.line_height
        } else {
            label.size_px * r.typography.line_height_multiplier
        };
        lines += usize::from(line.fract() != 0.0);
        let stated = r.list.row(q(S::NONE, false)).min_size[1];
        for ppp in [1.0, 1.25, 2.0] {
            let ctx = installed(&theme);
            ctx.set_pixels_per_point(ppp);
            let mut rows: Vec<egui::Rect> = Vec::new();
            let mut rule = 0.0;
            for _ in 0..3 {
                rows.clear();
                let _ = pass(&ctx, idle(), |ui| {
                    Table::new(ui).show(|builder, look| {
                        builder.column(Column::exact(80.0)).body(|mut body| {
                            rule = body.ui_mut().visuals().table.row_stroke.width;
                            let drawn = look.body(&mut body);
                            body.rows(look.row_height(), 4, |row| {
                                let response = drawn.row(row, false, |row| {
                                    row.col(|ui| {
                                        let words = egui::RichText::new("row");
                                        ui.label(words.line_height(Some(line)));
                                    });
                                });
                                rows.push(response.rect);
                            });
                        });
                    });
                });
            }
            assert_eq!(rows.len(), 4, "{preset:?} at {ppp}");
            for pair in rows.windows(2) {
                let (bottom, top) = (pair[0].bottom(), pair[1].top());
                assert!(
                    (top - bottom - rule).abs() < 1e-3,
                    "{preset:?} at {ppp}: a row ends at {bottom}, the next begins at {top}, the line {rule}"
                );
                if let Some(stated) = stated {
                    let high = top - pair[0].top();
                    assert!(
                        (high - stated).abs() < 1e-3,
                        "{preset:?} at {ppp}: {high}, stated {stated}"
                    );
                }
            }
        }
    }
    assert!(lines > 0, "the case this covers: a line of no whole height");
    Ok(())
}

/// A header the theme states neither a height nor a padding for is a row, as in 0.8.2: windows-11
/// states a row's 40 alone, and the title's cell is as high as a row's.
#[test]
fn a_header_without_a_height_is_a_row() -> TestResult {
    let theme = NtTheme::preset(Preset::Windows11);
    let ctx = installed(&theme);
    let (_, d) = drawn_at(&ctx, idle(), true, None);
    let row = d.rows.first().ok_or("a row")?.rect.height();
    let title = d.titles.first().ok_or("a title")?.rect.height();
    assert_eq!(row, 40.0, "a row");
    // the header holds the line under it, a separator's where the theme states nothing of a grid
    let line = light(&theme).separator.thickness;
    assert_eq!(title + line, row, "the header");
    Ok(())
}

/// A header without a stated height is as high as its own font's line, smaller or larger than the
/// body's (ios-13 with the titles at 9 and at 40), with the cells' margin above and below it.
#[test]
fn a_header_without_a_height_is_its_own_fonts_line() -> TestResult {
    use egui::emath::GuiRounding as _;
    use native_theme_egui::native_theme::{ListRule, TextPatch, ThemePatch};
    for size in [9.0, 40.0] {
        let theme = NtTheme::preset(Preset::Ios13).with_patch(
            ThemePatch::new().list(
                ListRule::new()
                    .variant(ListVariant::Table)
                    .header_label(TextPatch::new().size_px(size)),
            ),
        );
        let r = light(&theme);
        let header = r.list.header(q(S::NONE, false));
        assert_eq!(header.min_size[1], None, "ios-13 states no header height");
        let [top, _, bottom, _] = native_theme_egui::padding_of(&header);
        assert_eq!((top, bottom), (None, None), "nor a padding");
        let ctx = installed(&theme);
        let (_, d) = drawn_at(&ctx, idle(), true, None);
        let mut margin = egui::Margin::ZERO;
        let _ = pass(&ctx, idle(), |ui| {
            ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
                margin = ui.visuals().table.cell_margin;
            });
        });
        let title = d.titles.first().ok_or("a title")?.rect.height();
        let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
        let font = atlas
            .list_header_font(egui::Theme::Light)
            .map_err(|e| e.to_string())?;
        assert_eq!(font.size, size);
        let row = ctx.fonts_mut(|f| f.row_height(&font));
        let line = (size * r.typography.line_height_multiplier)
            .max(row)
            .round_to_pixels(ctx.pixels_per_point())
            .round_ui();
        let want = margin.sum().y + line;
        assert!(
            (title - want).abs() < 0.01,
            "titles at {size}: {title} high, not {want}"
        );
    }
    Ok(())
}

/// The header starts at the frame's inside, its line and its padding below where the table is
/// added, and nothing lies between them.
#[test]
fn the_header_starts_at_the_frames_inside() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let part = r.list.container(q(S::NONE, false));
    let line = native_theme_egui::stroke_width_of(&part).ok_or("kde-breeze's frame line")?;
    let [top, ..] = native_theme_egui::padding_of(&part);
    let top = top.ok_or("kde-breeze's frame padding")?;
    let mut at = None;
    let mut d = Drawn::default();
    for _ in 0..2 {
        d = Drawn::default();
        let _ = pass(&ctx, idle(), |ui| {
            at = Some(ui.cursor().top());
            table(Table::new(ui), None, None, &mut d);
        });
    }
    let at = at.ok_or("a pass")?;
    let title = d.titles.first().ok_or("a title")?.rect;
    assert_eq!(title.top(), at + line + top);
    Ok(())
}

/// A header stated shorter than the cell margin above and below and its line is drawn that
/// much taller, its inner height 0, and `Look::header_overrun` says by how much; kde-breeze's
/// own header overruns nothing.
#[test]
fn a_header_shorter_than_the_margin_says_its_overrun() -> TestResult {
    let overrun = |theme: &NtTheme| -> Result<(f32, f32, f32, egui::Rect), String> {
        let ctx = installed(theme);
        let mut got = None;
        let mut d = Drawn::default();
        for _ in 0..3 {
            d = Drawn::default();
            let _ = pass(&ctx, idle(), |ui| {
                let mut look_of = None;
                Table::new(ui).show(|builder, look| {
                    look_of = Some((look.header_height(), look.header_overrun()));
                    builder
                        .column(Column::exact(80.0))
                        .header(look.header_height(), |mut header| {
                            d.titles.push(look.title(&mut header, "Name", None));
                        })
                        .body(|_| {});
                });
                got = look_of;
            });
        }
        let (height, over) = got.ok_or("no look")?;
        let mut rule = 0.0;
        let _ = pass(&ctx, idle(), |ui| {
            ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
                rule = ui.visuals().table.header_stroke.width;
            });
        });
        let title = d.titles.first().ok_or("a title")?.rect;
        Ok((height, over, rule, title))
    };
    let (_, none, _, _) = overrun(&NtTheme::preset(Preset::KdeBreeze))?;
    assert_eq!(none, 0.0, "kde-breeze's header");
    let stated = 1.0;
    let patch = native_theme_egui::native_theme::ThemePatch::new().list(
        native_theme_egui::native_theme::ListRule::new()
            .variant(native_theme_egui::native_theme::ListVariant::Table)
            .header(
                native_theme_egui::native_theme::PartPatch::new().min_size([None, Some(stated)]),
            ),
    );
    let theme = NtTheme::preset(Preset::KdeBreeze).with_patch(patch);
    let (height, over, rule, title) = overrun(&theme)?;
    assert_eq!(height, 0.0, "the inner height");
    assert!(over > 0.0, "an overrun");
    assert!(
        (title.height() + rule - stated - over).abs() < 1e-3,
        "a title {} tall with its line {rule}, not the stated {stated} and the overrun {over}",
        title.height()
    );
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

/// The fills under `at`, but the fully clear ones.
fn fills_under(out: &egui::FullOutput, at: egui::Pos2) -> Vec<egui::Color32> {
    rects(out)
        .into_iter()
        .filter(|r| r.rect.contains(at) && r.fill.a() > 0)
        .map(|r| r.fill)
        .collect()
}

/// Over every preset, light and dark, the pointer lights what a click selects, the whole row,
/// hovered and held; where `list.interaction` is Qt's item view (kde-breeze) the cell under it
/// alone, held too (kde-more.md K217, K275 (1), K478), the application selecting nothing here.
#[test]
fn the_pointer_lights_a_row_or_the_cell_as_the_theme_says() -> TestResult {
    let (mut wrong, mut by_row) = (Vec::new(), Vec::new());
    for &preset in Preset::ALL {
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let ctx = installed_still(&NtTheme::preset(preset));
            ctx.set_theme(scheme);
            let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
            let r = atlas.resolved(&ctx).ok_or("no theme")?;
            let cell_rule = r.list.interaction == Some(ListInteraction::QtItemView);
            let (rest, d) = drawn_at(&ctx, idle(), true, None);
            let row = d.rows.get(1).ok_or("row 1")?.rect;
            // inside the highlight, which macOS insets in the row
            let end = row.right() - r.list.highlight(q(S::NONE, false)).margin.right;
            let spots = [row.left() + 20.0, end - 6.0].map(|x| egui::pos2(x, row.bottom() - 3.0));
            let [first, _] = spots;
            let hover = egui::RawInput {
                events: vec![egui::Event::PointerMoved(first)],
                focused: true,
                ..Default::default()
            };
            for (case, input) in [("hovered", hover), ("held", pointer(first, true))] {
                let _ = drawn_at(&ctx, input, true, None);
                let (out, _) = drawn_at(&ctx, idle(), true, None);
                let [under, beside] =
                    spots.map(|at| fills_under(&out, at) != fills_under(&rest, at));
                if under && !cell_rule {
                    by_row.push(preset);
                }
                if beside != (under && !cell_rule) || (cell_rule && !under) {
                    wrong.push(format!(
                        "{preset:?} {scheme:?} {case}: the cell lit {under}, the one beside {beside}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(by_row.contains(&Preset::Adwaita), "the case: {by_row:?}");
    Ok(())
}

/// Over every preset a row of a table and of a list lights up only where a click reaches it:
/// 3 points outside its free edge, within egui's `interact_radius`, it does neither under
/// kde-breeze, whose presses are tested against the row's room, and inside it both.
#[test]
fn a_row_lights_up_only_where_a_click_reaches_it() -> TestResult {
    use crate::list::List;
    type Show = fn(&mut egui::Ui) -> Vec<egui::Response>;
    let of_table: Show = |ui| {
        let mut d = Drawn::default();
        table(Table::new(ui), None, None, &mut d);
        d.rows
    };
    let of_list: Show = |ui| {
        ui.set_max_width(300.0);
        let out = List::new(ui).show(4, |ui, row| {
            ui.label(format!("Row {row}"));
        });
        out.rows.into_iter().map(|(_, r)| r).collect()
    };
    let mut wrong = Vec::new();
    for &preset in Preset::ALL {
        for (name, show) in [("table", of_table), ("list", of_list)] {
            for outside in [true, false] {
                let ctx = installed_still(&NtTheme::preset(preset));
                let shown = |input: egui::RawInput| {
                    let mut rows = Vec::new();
                    let out = pass(&ctx, input, |ui| rows = show(ui));
                    (out, rows)
                };
                for _ in 0..3 {
                    let _ = shown(idle());
                }
                let (rest, rows) = shown(idle());
                let row = rows.first().ok_or("no row")?.rect;
                let at = if !outside {
                    egui::pos2(row.right() - 6.0, row.bottom() - 3.0)
                } else if name == "table" {
                    egui::pos2(row.left() - 3.0, row.center().y)
                } else {
                    egui::pos2(row.right() - 20.0, row.top() - 3.0)
                };
                let inside = row.clamp(at) + 6.0 * (row.center() - row.clamp(at)).normalized();
                let mut input = idle();
                input.events.push(egui::Event::PointerMoved(at));
                let _ = shown(input);
                let _ = shown(idle());
                let (on, _) = shown(idle());
                let lit = fills_under(&on, inside) != fills_under(&rest, inside);
                let mut clicked = false;
                for down in [true, false] {
                    let (_, rows) = shown(pointer(at, down));
                    clicked |= rows.iter().any(egui::Response::clicked);
                }
                let kde = preset == Preset::KdeBreeze;
                if lit && !clicked || kde && lit == outside || !outside && !clicked {
                    wrong.push(format!(
                        "{preset:?}, {name}, outside {outside}: lit {lit}, clicked {clicked}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// The ruling on scales below 1, PEN, under kde-breeze: below scale 1 the line between two titles
/// is one device column at the floor of the scale times the column it has at scale 1, one
/// device pixel wide, in the separator's colour at the scale's share (`QHeaderView`'s inner
/// separator, the measured amendments 3, F5: K163's separator at 99 on 89, 79, 74, 69, 59, 49
/// at 0.9 to 0.5).
#[test]
fn below_one_the_line_between_two_titles_is_one_device_column() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let between = reads::fill_of(&r.list.header_separator(q(S::NONE, false)), "test")?
        .ok_or("the separator's fill")?;
    let column = |s: f64, c: f64| (s * c).floor();
    assert_eq!(
        [0.9, 0.8, 0.75, 0.7, 0.6, 0.5].map(|s| column(s, 99.0)),
        [89.0, 79.0, 74.0, 69.0, 59.0, 49.0],
        "K163"
    );
    let at_one = {
        let ctx = installed_still(&theme);
        drawn_at(&ctx, idle(), true, None).0
    };
    // the upright lines: the line under the titles is laid in the same colour (K721)
    let separators: Vec<f32> = rects(&at_one)
        .iter()
        .filter(|s| s.fill == between && s.rect.height() > s.rect.width())
        .map(|s| s.rect.left())
        .collect();
    assert!(!separators.is_empty(), "a separator at 1");
    for s in [0.9_f32, 0.8, 0.75, 0.7, 0.6, 0.5] {
        let ctx = installed_still(&theme);
        ctx.set_pixels_per_point(s);
        let (out, _) = drawn_at(&ctx, idle(), true, None);
        let stated = s.to_string().parse::<f64>()?;
        let lines: Vec<(f64, f64)> = rects(&out)
            .iter()
            .filter(|d| {
                d.fill == between.gamma_multiply(whole_pass(1.0, s))
                    && d.rect.height() > d.rect.width()
            })
            .map(|d| {
                let left = (f64::from(d.rect.left()) * stated).round();
                let wide = (f64::from(d.rect.width()) * stated).round();
                (left, wide)
            })
            .collect();
        let want: Vec<(f64, f64)> = separators
            .iter()
            .map(|x| (column(stated, f64::from(*x)), 1.0))
            .collect();
        assert_eq!(lines, want, "{s}");
    }
    Ok(())
}

/// Amendments 4, G10 (K454; review U, should 2): from right to left Qt draws the line
/// between two titles at the left edge c of the title before, clipped to that title's device
/// columns (CHILD, K409), so below scale 1 on floor(s × c) only where the fraction of s × c is
/// under a half: with c 169 (the table at window x 10) absent at 0.5 and 0.75, with c 172 (at
/// 13) absent at 0.8 and 0.9, and present at the other scales 0.5 to 0.9 of the two.
#[test]
fn from_right_to_left_below_one_a_titles_line_is_cut_to_its_title() -> TestResult {
    for (c, absent) in [(169.0_f32, [0.5_f32, 0.75]), (172.0, [0.8, 0.9])] {
        for s in [0.9_f32, 0.8, 0.75, 0.6, 0.5] {
            let pen = native_theme_egui::pixels::ThinPen::at(c, 1.0, s).ok_or("a thin pen")?;
            let within = egui::Rangef::new(c, f32::INFINITY);
            let drawn = crate::table::in_title(pen.across(), within, s);
            assert_eq!(drawn, !absent.contains(&s), "c {c}, {s}");
        }
    }
    // from left to right the line ends at the title's right edge c, on floor(s × (c − 1)),
    // which never passes r(s × c) at these scales
    for c in [95.0_f32, 169.0, 172.0] {
        for s in [0.9_f32, 0.8, 0.75, 0.6, 0.5] {
            let pen = native_theme_egui::pixels::ThinPen::at(c - 1.0, 1.0, s).ok_or("a pen")?;
            let within = egui::Rangef::new(f32::NEG_INFINITY, c);
            assert!(
                crate::table::in_title(pen.across(), within, s),
                "c {c}, {s}"
            );
        }
    }
    Ok(())
}

/// Review V, minor 1: [`from_right_to_left_below_one_a_titles_line_is_cut_to_its_title`] drawn,
/// at both of K454's places and its every scale: a table laid from right to left with the
/// line between its titles at c (169, the table at window x 10; 172, at 13) draws it at 1 and,
/// below 1, one device column at floor(s × c) only where the fraction of s × c is under a half:
/// none at 0.5 and 0.75 at 169, at 0.8 and 0.9 at 172; at 0.7 and 0.6 at both.
#[test]
fn from_right_to_left_a_drawn_tables_titles_line_follows_k454() -> TestResult {
    use native_theme_egui::native_theme::{Direction, MotionPreference};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let between = reads::fill_of(&r.list.header_separator(q(S::NONE, false)), "test")?
        .ok_or("the separator's fill")?;
    let room = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let column = tables::Column::initial(80.0);
    let drawn = |ctx: &egui::Context, at: egui::Rect| {
        let mut out = None;
        for _ in 0..3 {
            let mut titles = [egui::Rect::NOTHING; 2];
            let o = pass(ctx, idle(), |ui| {
                ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                    Table::new(ui).show(|builder, look| {
                        look.columns(builder, [column, column])
                            .header(look.header_height(), |mut row| {
                                look.each_col(&mut row, 2, |row, i| {
                                    let text = ["Name", "Size"].get(i).copied().unwrap_or_default();
                                    if let Some(title) = titles.get_mut(i) {
                                        *title = look.title(row, text, None).rect;
                                    }
                                });
                            })
                            .body(|mut body| {
                                let lines = look.body(&mut body);
                                body.row(look.row_height(), |row| {
                                    lines.row(row, false, |row| {
                                        look.each_col(row, 2, |row, _| {
                                            row.col(|ui| {
                                                ui.label("cell");
                                            });
                                        });
                                    });
                                });
                            });
                    });
                });
            });
            out = Some((o, titles));
        }
        out.ok_or("a pass")
    };
    for (c, absent) in [(169.0_f32, [0.5_f32, 0.75]), (172.0, [0.8, 0.9])] {
        for s in [1.0_f32, 0.9, 0.8, 0.75, 0.7, 0.6, 0.5] {
            let ctx = installed_atlas(&atlas_of(&theme, |t| {
                t.with_direction(Direction::Rtl)
                    .with_motion(MotionPreference::Reduced)
            }));
            ctx.set_pixels_per_point(s);
            let (_, [first, second]) = drawn(&ctx, room)?;
            assert!(second.right() <= first.left(), "{s}: right to left");
            // the line stands in the column between the two titles, on the second's right edge
            let mut to = egui::vec2(c - second.right(), 0.0);
            let mut got = drawn(&ctx, room.translate(to))?;
            let mut seen = Vec::new();
            for _ in 0..4 {
                let right = got.1[1].right();
                seen.push(right);
                if right == c {
                    break;
                }
                to.x += c - right;
                got = drawn(&ctx, room.translate(to))?;
            }
            let (out, [_, second]) = got;
            assert_eq!(second.right(), c, "c {c}, {s}: the line's column {seen:?}");
            let colour = if s < 1.0 {
                between.gamma_multiply(whole_pass(1.0, s))
            } else {
                between
            };
            let lines: Vec<f32> = rects(&out)
                .iter()
                .filter(|d| d.fill == colour && (d.rect.left() - c).abs() < 2.0)
                .map(|d| (d.rect.left() * s).round())
                .collect();
            let want: Vec<f32> = if s < 1.0 && absent.contains(&s) {
                Vec::new()
            } else {
                vec![(s * c).floor()]
            };
            assert_eq!(lines, want, "c {c}, {s}");
        }
    }
    Ok(())
}

/// The ruling on the body against the header (3a): below scale 1, at a place egui's scroll area
/// moves the body's content off by part of a device pixel, the table draws its body in the
/// header's frame: a selected row's fill begins at the first title's left edge, its top below the
/// header and its line by the rows above it; the grid's upright lines lie on floor(s × (X +
/// 0.5)), X each title's right edge, the last's one less, the line at the far edge on its column's
/// last pixel (the measured amendments 2, item 1; K152, K256), not on the columns egui laid the cells at.
#[test]
fn below_one_the_body_is_drawn_in_the_headers_frame() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let unfocused = S::SELECTED.union(S::UNFOCUSED_VIEW);
    let selected = reads::fill_of(&r.list.highlight(q(unfocused, false)), "test")?
        .ok_or("a selected row's fill")?;
    let s = 0.8_f32;
    let scale = native_theme_egui::pixels::device_scale(s);
    let ctx = installed_still(&theme);
    ctx.set_pixels_per_point(s);
    let mut rules = None;
    let _ = pass(&ctx, idle(), |ui| {
        ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
            let table = ui.visuals().table;
            rules = Some((table.header_stroke.width, table.row_stroke.width));
        });
    });
    let (rule, row_line) = rules.ok_or("the list scope")?;
    let drawn = |by: f32| {
        let mut out = None;
        for _ in 0..3 {
            let mut d = Drawn::default();
            let o = pass(&ctx, idle(), |ui| {
                let room = ui
                    .available_rect_before_wrap()
                    .translate(egui::vec2(by, by));
                ui.scope_builder(egui::UiBuilder::new().max_rect(room), |ui| {
                    table(Table::new(ui).focused(false), None, Some(2), &mut d);
                });
            });
            out = Some((o, d));
        }
        out
    };
    // egui's rounding of a place to a device pixel, as the fills are snapped
    let device = |x: f32| f64::from((x * s).round());
    let column = |x: f32| (scale * (f64::from(x) + 0.5)).floor();
    // the places where the body's own would differ from the frame's
    let mut apart = 0;
    for tenths in 0..20_u8 {
        let (out, d) = drawn(f32::from(tenths) / 10.0).ok_or("a pass")?;
        let titles: Vec<egui::Rect> = d.titles.iter().map(|t| t.rect).collect();
        let rows: Vec<egui::Rect> = d.rows.iter().map(|t| t.rect).collect();
        let (first, last) = (
            titles.first().ok_or("a title")?,
            titles.last().ok_or("a title")?,
        );
        let top = first.bottom() + rule;
        let row = rows.first().ok_or("a row")?;
        let shift = egui::vec2(row.left() - first.left(), row.top() - top);
        let case = format!("{tenths} tenths, shift {shift:?}");
        let fill = rects(&out)
            .into_iter()
            .find(|drawn| drawn.fill == selected)
            .ok_or("the selected row's fill")?
            .rect;
        let two = rows.get(2).ok_or("row 2")?.translate(-shift);
        let edges =
            |rect: egui::Rect| [rect.left(), rect.right(), rect.top(), rect.bottom()].map(device);
        // across from the first title's left edge to the last one's right; down from the device
        // row after the grid's line above it, on floor(s × c), c its middle (kde-more.md K1089,
        // K720), either where s × c lies within the `f32` error of a whole one, to its bottom
        // in the frame rounded
        let line = |c: f32| {
            let at = scale * f64::from(c);
            [(at - 1e-4).floor(), (at + 1e-4).floor()]
        };
        let [fill_left, fill_right, fill_top, fill_bottom] = edges(fill);
        let want = [
            device(first.left()),
            device(last.right()),
            device(two.bottom()),
        ];
        assert_eq!(
            [fill_left, fill_right, fill_bottom],
            want,
            "{case}: the selected row's fill"
        );
        let above = line(two.top() - 0.5 * row_line).map(|row| row + 1.0);
        assert!(
            above.contains(&fill_top),
            "{case}: the selected row's fill from {fill_top}, not {above:?}"
        );
        // the last on its column's own last pixel, as the columns end where the view does
        let want = vec![column(first.right()), column(last.right() - 1.0)];
        let mut lines: Vec<f64> = rects(&out)
            .into_iter()
            .filter(|drawn| {
                let width = f64::from(drawn.rect.width()) * scale;
                (width - 1.0).abs() < 1e-3 && drawn.rect.bottom() > top + 1.0
            })
            .map(|drawn| (f64::from(drawn.rect.left()) * scale).round())
            .collect();
        lines.sort_by(f64::total_cmp);
        lines.dedup();
        assert_eq!(lines, want, "{case}: the grid's upright lines");
        let own = vec![
            column(first.right() + shift.x),
            column(last.right() - 1.0 + shift.x),
        ];
        let own_fill = edges(fill.translate(shift));
        if own != want || own_fill != edges(fill) {
            apart += 1;
        }
    }
    assert!(
        apart > 0,
        "no place where egui's body stands off the header's frame"
    );
    Ok(())
}

/// The ruling on the body against the header (3a), its scrolled case (review X, should 5), and
/// kde-more.md K720: at scales 0.8 and 0.75 (where a row is 22.5 device pixels, so that the
/// frame's row and egui's part where the body's top at rest is off a device pixel), the table
/// laid at ten places a tenth of a point apart (so that the body's top at rest, `rest`, stands off
/// a whole device pixel at some), with the body scrolled by v = 2, 3, 7.3, 13 and 20.6 points
/// (egui rounds the content's place to a device pixel), the grid's upright lines keep their
/// device columns, and every line between two rows lies at floor(s × (c − v)), c its middle at
/// rest in the frame (Y + 0.5 for a line one wide at Y), as Qt lays the lines of a scrolled view
/// on the window's device grid (K720): at 0.75 and v = 2 they do not all move by one whole
/// number of device pixels. A selected row's fill begins on the device row after the line above
/// it (K1089), at rest and scrolled, not moved by the whole pixels egui's rounding moved the
/// content by.
#[test]
fn below_one_a_scrolled_bodys_lines_lie_where_the_unrounded_offset_puts_them() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let unfocused = S::SELECTED.union(S::UNFOCUSED_VIEW);
    let selected = reads::fill_of(&r.list.highlight(q(unfocused, false)), "test")?
        .ok_or("a selected row's fill")?;
    for s in [0.8_f32, 0.75] {
        let scale = native_theme_egui::pixels::device_scale(s);
        let ctx = installed_still(&theme);
        ctx.set_pixels_per_point(s);
        let mut rules = None;
        let _ = pass(&ctx, idle(), |ui| {
            ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
                let table = ui.visuals().table;
                rules = Some((table.header_stroke.width, table.row_stroke.width));
            });
        });
        let (rule, row_line) = rules.ok_or("the list scope")?;
        // the device columns of the upright lines, the fill's device top, the device rows of the
        // lines across, each one device pixel thick, and the body's top, the header's bottom and
        // its line
        let drawn = |by: f32, offset: f32| {
            let mut out = None;
            let mut header = 0.0_f32;
            // the tops egui laid rows 0 and 3 at, in its content
            let mut tops = [f32::NAN; 2];
            for _ in 0..3 {
                out = Some(pass(&ctx, idle(), |ui| {
                    let room = ui
                        .available_rect_before_wrap()
                        .translate(egui::vec2(by, by));
                    let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(room));
                    Table::new(&mut ui).focused(false).show(|builder, look| {
                        builder
                            .column(Column::exact(80.0))
                            .column(Column::exact(80.0))
                            .max_scroll_height(150.0)
                            .vertical_scroll_offset(offset)
                            .header(look.header_height(), |mut row| {
                                header = look.title(&mut row, "Name", None).rect.bottom();
                                let _ = look.title(&mut row, "Size", None);
                            })
                            .body(|mut body| {
                                let rows: Rows<'_> = look.body(&mut body);
                                for i in 0..12 {
                                    body.row(look.row_height(), |row| {
                                        let _ = rows.row(row, i == 3, |row| {
                                            row.col(|ui| {
                                                let top = ui.max_rect().top();
                                                match i {
                                                    0 => tops[0] = top,
                                                    3 => tops[1] = top,
                                                    _ => {}
                                                }
                                                ui.label(format!("row {i}"));
                                            });
                                            row.col(|ui| {
                                                ui.label("cell");
                                            });
                                        });
                                    });
                                }
                            });
                    });
                }));
            }
            let out = out?;
            let device = |x: f32| (f64::from(x) * scale).round();
            let one = |w: f32| (f64::from(w) * scale - 1.0).abs() < 1e-3;
            let drawn = rects(&out);
            let mut upright: Vec<f64> = drawn
                .iter()
                .filter(|d| one(d.rect.width()) && d.rect.height() > 20.0)
                .map(|d| device(d.rect.left()))
                .collect();
            upright.sort_by(f64::total_cmp);
            upright.dedup();
            let fill = drawn.iter().find(|d| d.fill == selected)?.rect.top();
            // the body's, below the header and its line
            let mut across: Vec<f64> = drawn
                .iter()
                .filter(|d| one(d.rect.height()) && d.rect.width() > 20.0)
                .filter(|d| d.rect.top() > header + 2.0)
                .map(|d| device(d.rect.top()))
                .collect();
            across.sort_by(f64::total_cmp);
            across.dedup();
            let stride = tops[1] - tops[0];
            Some((upright, device(fill), across, (header + rule, stride)))
        };
        // the device rows K720 puts the lines above rows 1 to 11 at, scrolled by v: c, the
        // middle of the line above row i at rest in the frame, is the body's top at rest plus i
        // rows less half the line (`stride` is three rows); both rows where s × (c − v) lies
        // within the `f32` error of a whole one
        let lines_at = |rest: f32, stride: f32, v: f32| -> Vec<f64> {
            let row = f64::from(stride) / 3.0;
            let mut rows = Vec::new();
            for i in 1..12_u8 {
                let c = f64::from(rest) + f64::from(i) * row - 0.5 * f64::from(row_line);
                let x = scale * (c - f64::from(v));
                rows.push((x - 1e-4).floor());
                rows.push((x + 1e-4).floor());
            }
            rows
        };
        let mut off_pixel = 0;
        for tenths in 0..10_u8 {
            let by = f32::from(tenths) / 10.0;
            let (upright, fill, across, (rest, stride)) =
                drawn(by, 0.0).ok_or("the table at rest")?;
            assert!(!upright.is_empty() && !across.is_empty(), "lines drawn");
            if ((rest * s).fract()).abs() > 1e-3 {
                off_pixel += 1;
            }
            // the selected row 3's top in the header's frame, laid from the body's top at rest:
            // the device row after the grid's line above it, which lies on floor(s × (c − v)),
            // c its middle at rest (K1089), either where that lies within the `f32` error of a
            // whole one
            let after_line = |v: f32| {
                let c = f64::from(rest + stride) - 0.5 * f64::from(row_line) - f64::from(v);
                let at = scale * c;
                [(at - 1e-4).floor() + 1.0, (at + 1e-4).floor() + 1.0]
            };
            assert!(
                after_line(0.0).contains(&fill),
                "{s}: {tenths} tenths: the fill at rest in the frame at {fill}"
            );
            let at_rest = lines_at(rest, stride, 0.0);
            for row in &across {
                assert!(
                    at_rest.contains(row),
                    "{s}: {tenths} tenths: the line at device row {row} at rest: {at_rest:?}"
                );
            }
            for offset in [2.0_f32, 3.0, 7.3, 13.0, 20.6] {
                let case = format!("{s}: {tenths} tenths, {offset}");
                let (moved_upright, moved_fill, moved_across, _) =
                    drawn(by, offset).ok_or("the scrolled table")?;
                assert_eq!(moved_upright, upright, "{case}: the columns kept");
                // K1089: from the device row after the line above it, scrolled by v unrounded
                let want = after_line(offset);
                assert!(
                    want.contains(&moved_fill),
                    "{case}: the fill at device row {moved_fill}, not {want:?}"
                );
                // every line between the body's rows that the scrolled pass draws lies where
                // K720 puts it
                assert!(!moved_across.is_empty(), "{case}: lines across drawn");
                let want = lines_at(rest, stride, offset);
                for row in &moved_across {
                    assert!(
                        want.contains(row),
                        "{case}: the line at device row {row}: {want:?}"
                    );
                }
                // K720 at 0.75: at v = 2 the lines move by 1 and 2 device rows, not as one
                if s == 0.75 && offset == 2.0 {
                    let as_one = (0..=3_u8).any(|n| {
                        let n = f64::from(n);
                        moved_across.iter().all(|row| across.contains(&(row + n)))
                    });
                    assert!(
                        !as_one,
                        "{case}: the lines moved as one: {moved_across:?} from {across:?}"
                    );
                }
            }
        }
        assert!(
            off_pixel > 0,
            "{s}: no place where the body's top at rest is off a device pixel"
        );
    }
    Ok(())
}

/// The ruling on the body against the header (3a), its check by a test (design-egui-3a.md,
/// "To check by a test"): egui_extras' `TableBody::rows` lays the rows in view alone, from the
/// first the scroll offset reaches; a row whose bottom reaches less than a device pixel into the
/// view at its top, where the frame gives it a device row, is drawn there as by a body that lays
/// every row (`TableBody::row`): at scales 0.8, 0.75 and 0.6, the table laid at four places
/// a third of a point apart, the body scrolled to within a device pixel either way of the
/// bottoms of rows 0 to 2, in tenths of a point, the selected one of those, the device rows its
/// fill shows in the view are the same in both bodies. The ruling's 0.6 points either way
/// reach less than half a device pixel at these scales, where no row shows a device row.
#[test]
fn below_one_a_lazy_body_draws_a_row_at_its_top_as_a_full_body() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let unfocused = S::SELECTED.union(S::UNFOCUSED_VIEW);
    let selected = reads::fill_of(&r.list.highlight(q(unfocused, false)), "test")?
        .ok_or("a selected row's fill")?;
    /// The device rows the fill `fill` covers inside its clip, each shape's own.
    fn shown(shapes: &[egui::epaint::ClippedShape], fill: egui::Color32, s: f32) -> Vec<[i64; 2]> {
        fn walk(
            shape: &egui::Shape,
            clip: egui::Rect,
            fill: egui::Color32,
            out: &mut Vec<egui::Rect>,
        ) {
            match shape {
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        walk(shape, clip, fill, out);
                    }
                }
                egui::Shape::Rect(rect) if rect.fill == fill => out.push(rect.rect.intersect(clip)),
                _ => {}
            }
        }
        let mut rects = Vec::new();
        for clipped in shapes {
            walk(&clipped.shape, clipped.clip_rect, fill, &mut rects);
        }
        let device = |y: f32| (f64::from(y) * f64::from(s)).round() as i64;
        let mut rows: Vec<[i64; 2]> = rects
            .into_iter()
            .map(|rect| [device(rect.top()), device(rect.bottom())])
            .filter(|[top, bottom]| bottom > top)
            .collect();
        rows.sort_unstable();
        rows
    }
    for s in [0.8_f32, 0.75, 0.6] {
        let ctx = installed_still(&theme);
        ctx.set_pixels_per_point(s);
        // the row stride, from a full body at rest
        let mut tops = [f32::NAN; 2];
        let drawn = |by: f32, offset: f32, chosen: usize, lazy: bool, tops: &mut [f32; 2]| {
            let mut out = None;
            for _ in 0..3 {
                out = Some(pass(&ctx, idle(), |ui| {
                    let room = ui
                        .available_rect_before_wrap()
                        .translate(egui::vec2(by, by));
                    let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(room));
                    Table::new(&mut ui).focused(false).show(|builder, look| {
                        let height = look.row_height();
                        builder
                            .column(Column::exact(80.0))
                            .column(Column::exact(80.0))
                            .max_scroll_height(150.0)
                            .vertical_scroll_offset(offset)
                            .header(look.header_height(), |mut row| {
                                let _ = look.title(&mut row, "Name", None);
                            })
                            .body(|mut body| {
                                let rows: Rows<'_> = look.body(&mut body);
                                let mut one = |row: egui_extras::TableRow<'_, '_>| {
                                    let i = row.index();
                                    let _ = rows.row(row, i == chosen, |row| {
                                        row.col(|ui| {
                                            if i < 2 {
                                                tops[i] = ui.max_rect().top();
                                            }
                                            ui.label(format!("row {i}"));
                                        });
                                        row.col(|ui| {
                                            ui.label("cell");
                                        });
                                    });
                                };
                                if lazy {
                                    body.rows(height, 12, one);
                                } else {
                                    for _ in 0..12 {
                                        body.row(height, &mut one);
                                    }
                                }
                            });
                    });
                }));
            }
            out
        };
        let _ = drawn(0.0, 0.0, 0, false, &mut tops).ok_or("the table at rest")?;
        let stride = tops[1] - tops[0];
        assert!(stride > 10.0, "{s}: the stride {stride}");
        // a device pixel either way, in tenths of a point: a sliver of the row under half a
        // device pixel covers no pixel's centre and shows no device row
        let reach = (10.0 / s).ceil() as i8;
        let mut one_row = 0;
        for thirds in 0..4_u8 {
            let by = f32::from(thirds) / 3.0;
            for chosen in 0..3_usize {
                let bottom = stride * (chosen as f32 + 1.0);
                for tenths in -reach..=reach {
                    let offset = bottom + f32::from(tenths) / 10.0;
                    let case = format!("{s}: by {by}, row {chosen}, offset {offset}");
                    let mut ignored = [f32::NAN; 2];
                    let lazy = drawn(by, offset, chosen, true, &mut ignored).ok_or("lazy")?;
                    let full = drawn(by, offset, chosen, false, &mut ignored).ok_or("full")?;
                    let in_view = shown(&full.shapes, selected, s);
                    assert_eq!(shown(&lazy.shapes, selected, s), in_view, "{case}");
                    if in_view.iter().any(|[top, bottom]| bottom - top == 1) {
                        one_row += 1;
                    }
                }
            }
        }
        assert!(
            one_row > 0,
            "{s}: no case where the row shows one device row"
        );
    }
    Ok(())
}

/// kde-more.md K308 (M31): a selected row leaves the grid as it is: every pixel the grid's line
/// paints round row 2 and between its cells, #c4c8cc light and #1c1f21 dark, is that colour
/// with the row selected too, in a focused view and in one without the focus, while the
/// highlight fills the cells' pixels inside the lines (within 1 a channel: the line above the
/// row, where the highlight's antialiased edge ends, is sampled a hair off the pixel's centre).
#[test]
fn a_selected_row_leaves_the_grid_as_it_is() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for (scheme, context, want) in [
        (
            egui::Theme::Light,
            ThemeContext::light(),
            egui::Color32::from_rgb(0xc4, 0xc8, 0xcc),
        ),
        (
            egui::Theme::Dark,
            ThemeContext::dark(),
            egui::Color32::from_rgb(0x1c, 0x1f, 0x21),
        ),
    ] {
        let r = theme.resolve(&context);
        let grid = native_theme_egui::to_color32(r.list.grid_color);
        assert_eq!(grid, want, "{scheme:?}");
        for focused in [true, false] {
            let picture = |selected: Option<usize>| {
                let ctx = installed_still(&theme);
                ctx.set_theme(scheme);
                let (out, d) = drawn_at(&ctx, idle(), focused, selected);
                let row = d.rows.get(2).map(|row| row.rect);
                (super::pixels::Picture::of(&ctx, out.shapes), row)
            };
            let (plain, row) = picture(None);
            let (chosen, _) = picture(Some(2));
            let row = row.ok_or("row 2")?;
            let ground = egui::Color32::TRANSPARENT;
            let round = row.expand2(egui::vec2(0.0, 1.0));
            let lines: Vec<_> = plain
                .centres(round)
                .into_iter()
                .filter(|&p| plain.at(ground, p) == grid)
                .collect();
            let across = lines.iter().filter(|p| row.y_range().contains(p.y)).count();
            let under = lines.iter().filter(|p| p.y > row.bottom()).count();
            assert!(
                across as f32 >= row.height() - 1.0 && under as f32 >= row.width() - 2.0,
                "{scheme:?}, focused {focused}: {across} across, {under} under"
            );
            for p in lines {
                let got = chosen.at(ground, p);
                assert!(
                    super::pixels::apart(got, grid) <= 1,
                    "{scheme:?}, focused {focused}: {got:?} at {p:?}"
                );
            }
            let state = if focused {
                S::SELECTED
            } else {
                S::SELECTED | S::UNFOCUSED_VIEW
            };
            let lit = reads::fill_of(&r.list.highlight(q(state, false)), "test")?
                .ok_or("a selected row's fill")?;
            let inside = egui::pos2(row.left() + 4.0, row.center().y);
            assert_eq!(chosen.at(ground, inside), lit, "{scheme:?}, {focused}");
        }
    }
    Ok(())
}

/// kde-more.md K310 (M33), scale 2: in a table without the focus the hover is the hovered
/// cell's alone, its line 1 device pixel on the cell's edge, #1a3b4d dark and #cae4f6 light,
/// its fill #16232b and #ecf5fb inside it, each within 2 a channel; the row's other cell keeps
/// the view's ground, #141618 dark (K304) and #ffffff light.
#[test]
fn the_hover_at_scale_2_is_breezes() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for (scheme, line, fill) in [
        (egui::Theme::Dark, [0x1a, 0x3b, 0x4d], [0x16, 0x23, 0x2b]),
        (egui::Theme::Light, [0xca, 0xe4, 0xf6], [0xec, 0xf5, 0xfb]),
    ] {
        let [line, fill] = [line, fill].map(|[r, g, b]| egui::Color32::from_rgb(r, g, b));
        let ctx = installed_still(&theme);
        ctx.set_theme(scheme);
        ctx.set_pixels_per_point(2.0);
        let (_, d) = drawn_at(&ctx, idle(), false, None);
        let row = d.rows.get(1).ok_or("row 1")?.rect;
        let at = egui::pos2(row.left() + 20.0, row.center().y);
        let hover = egui::RawInput {
            events: vec![egui::Event::PointerMoved(at)],
            focused: true,
            ..Default::default()
        };
        let _ = drawn_at(&ctx, hover.clone(), false, None);
        let (out, _) = drawn_at(&ctx, hover, false, None);
        let cell = rects(&out)
            .into_iter()
            .find(|s| s.rect.contains(at) && s.rect.width() < 0.75 * row.width())
            .map(|s| s.rect)
            .ok_or("no hovered cell")?;
        let picture = super::pixels::Picture::of(&ctx, out.shapes);
        let ground = egui::Color32::TRANSPARENT;
        let y = row.center().y + 0.25;
        let px = |x: f32| picture.at(ground, egui::pos2(x, y));
        let near = |got: egui::Color32, want: egui::Color32| super::pixels::apart(got, want) <= 2;
        let edge = px(cell.left() + 0.25);
        assert!(near(edge, line), "{scheme:?}: the line {edge:?}");
        for x in [0.75, 1.25, 10.0] {
            let inside = px(cell.left() + x);
            assert!(near(inside, fill), "{scheme:?}: the fill {inside:?} at {x}");
        }
        let view = match scheme {
            egui::Theme::Dark => egui::Color32::from_rgb(0x14, 0x16, 0x18),
            egui::Theme::Light => egui::Color32::WHITE,
        };
        let other = px(cell.right() + 20.0);
        assert!(near(other, view), "{scheme:?}: the other cell {other:?}");
    }
    Ok(())
}

/// kde-more.md K217, K449: a hovered table cell's highlight, whose pen lies on the cell's edge,
/// is cut to the cell's box on whole device pixels (`PartStyle::clip`), so its outer half and
/// the share of a pixel outside a fractional edge are not drawn: one shape of the row holds it,
/// its clip narrower than the row, round the pointer, on whole device pixels.
#[test]
fn a_hovered_cells_highlight_is_cut_to_its_box_on_device_pixels() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for scale in [1.0, 0.75] {
        let ctx = installed_still(&theme);
        ctx.set_pixels_per_point(scale);
        let (_, d) = drawn_at(&ctx, idle(), true, None);
        let row = d.rows.get(1).ok_or("row 1")?.rect;
        let at = egui::pos2(row.left() + 20.0, row.center().y);
        let hover = egui::RawInput {
            events: vec![egui::Event::PointerMoved(at)],
            focused: true,
            ..Default::default()
        };
        let _ = drawn_at(&ctx, hover.clone(), true, None);
        let (out, _) = drawn_at(&ctx, hover, true, None);
        // the cell's highlight: one of the row's pieces, a shape of shapes round the pointer
        let narrow = |r: egui::Rect| r.contains(at) && r.width() < 0.75 * row.width();
        let cut: Vec<egui::Rect> = out
            .shapes
            .iter()
            .filter(|s| match &s.shape {
                egui::Shape::Vec(v) => !v.is_empty() && narrow(s.shape.visual_bounding_rect()),
                _ => false,
            })
            .map(|s| s.clip_rect)
            .collect();
        assert_eq!(
            cut.len(),
            1,
            "{scale}: the hovered cell's highlight, {cut:?}"
        );
        for clip in cut {
            assert!(
                narrow(clip),
                "{scale}: {clip:?}, the row's clip, not the cell's"
            );
            for v in [clip.min.x, clip.min.y, clip.max.x, clip.max.y] {
                let device = v * scale;
                assert!(
                    (device - device.round()).abs() < 1e-3,
                    "{scale}: {clip:?} off the device pixels"
                );
            }
            assert!(
                clip.height() <= row.height() + 1.0,
                "{scale}: {clip:?} in {row:?}"
            );
        }
    }
    Ok(())
}

/// The colour `text` is painted in.
fn lettered(out: &egui::FullOutput, text: &str) -> Result<egui::Color32, String> {
    let t = painted_text(out, text)?;
    Ok(t.override_text_color.unwrap_or(t.fallback_color))
}

/// Every part of a disabled table is drawn as the theme states it for `DISABLED` (kde-more.md
/// K222): the frame, the header's fill, label and lines, the sort arrow, the grid's lines, the
/// rows, the selected one's highlight and text, a row's under the pointer and the bar's handle.
#[test]
fn a_disabled_table_asks_every_part_disabled() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        let ctx = installed(&theme);
        ctx.set_theme(scheme);
        let r = match scheme {
            egui::Theme::Light => light(&theme),
            egui::Theme::Dark => theme.resolve(&ThemeContext::dark()),
        };
        let off = S::DISABLED;
        let fill = |part: &PartStyle| reads::fill_of(part, "test").ok().flatten();
        let mut drawn = Drawn::default();
        let mut pass_at = |events: Vec<egui::Event>| {
            drawn = Drawn::default();
            let input = egui::RawInput {
                events,
                focused: true,
                ..Default::default()
            };
            let out = pass(&ctx, input, |ui| {
                ui.disable();
                let t = Table::new(ui).striped(true);
                table(t, Some(Sort::Ascending), Some(2), &mut drawn);
            });
            (out, std::mem::take(&mut drawn))
        };
        for _ in 0..3 {
            let _ = pass_at(vec![]);
        }
        let (out, d) = pass_at(vec![]);
        let row = |n: usize| d.rows.get(n).map(|r| r.rect).ok_or("a row");
        let name = d.titles.first().ok_or("a title")?.rect;
        let all = rects(&out);
        let has = |color: egui::Color32| all.iter().any(|s| s.fill == color);

        let container = r.list.container(q(off, false));
        let ground = fill(&container).ok_or("the view's fill")?;
        assert!(has(ground), "{scheme:?}: the view {ground:?}");
        assert_ne!(fill(&r.list.container(q(S::NONE, false))), Some(ground));
        let header = fill(&r.list.header(q(off, false))).ok_or("the header's fill")?;
        let drawn_header = fills_on(&out, name);
        assert!(
            drawn_header.contains(&header),
            "{scheme:?}: {drawn_header:?}"
        );
        let label = reads::text_color_of(&r.list.header_label(q(off, false)));
        assert_eq!(Some(lettered(&out, "Size")?), label, "{scheme:?}");
        let between = fill(&r.list.header_separator(q(off, false))).ok_or("its line")?;
        assert!(has(between), "{scheme:?}: the line between the titles");
        let arrow = reads::icon(&r.list.sort_arrow(q(off, false))).ok_or("the arrow")?;
        let meshes = flat(&out.shapes).into_iter().filter_map(|s| match s {
            egui::Shape::Mesh(m) => Some(m),
            _ => None,
        });
        let colours: Vec<_> = meshes
            .flat_map(|m| m.vertices.iter().map(|v| v.color).collect::<Vec<_>>())
            .collect();
        assert!(colours.contains(&arrow), "{scheme:?}: {arrow:?}");

        let grid = r.list.grid_color_disabled.ok_or("the disabled grid")?;
        let grid = native_theme_egui::to_color32(grid);
        let lines: Vec<egui::Color32> = flat(&out.shapes)
            .into_iter()
            .filter_map(|s| match s {
                egui::Shape::LineSegment { stroke, .. } if stroke.color.a() > 0 => {
                    Some(stroke.color)
                }
                _ => None,
            })
            .collect();
        // the line under the header, the bottom side of the disabled header's stroke (kde.md B22),
        // laid on its device row as a rectangle under kde-breeze's raster rule (K721)
        let [_, _, under, _] = native_theme_egui::edge_strokes_of(&r.list.header(q(off, false)));
        let under = under.ok_or("the line under the header")?.color;
        assert!(has(under), "{scheme:?}: no line in {under:?}");
        assert!(lines.contains(&grid), "{scheme:?}: no line in {grid:?}");
        let other: Vec<_> = lines
            .iter()
            .filter(|c| **c != grid && **c != under)
            .collect();
        assert!(other.is_empty(), "{scheme:?}: {other:?}, want {grid:?}");

        let stripe = fill(&r.list.row(q(off, true))).ok_or("the stripe")?;
        assert_eq!(fills_on(&out, row(1)?), vec![stripe], "{scheme:?}");
        let chosen = off | S::SELECTED | S::UNFOCUSED_VIEW;
        let lit = fill(&r.list.highlight(q(chosen, false))).ok_or("the selected row")?;
        assert_eq!(fills_on(&out, row(2)?), vec![lit], "{scheme:?}");
        let text = reads::text_color_of(&r.list.item_label(q(chosen, false)));
        assert_eq!(Some(lettered(&out, "row 2")?), text, "{scheme:?}");
        let text = reads::text_color_of(&r.list.item_label(q(off, false)));
        assert_eq!(Some(lettered(&out, "row 0")?), text, "{scheme:?}");

        let over = row(0)?;
        let _ = pass_at(vec![egui::Event::PointerMoved(over.center())]);
        let (out, _) = pass_at(vec![]);
        let hovered = fill(&r.list.highlight(q(off | S::HOVER, false))).ok_or("hovered")?;
        assert_eq!(fills_on(&out, over), vec![hovered], "{scheme:?}");

        let long = || {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(300.0, 300.0),
                )),
                events: vec![egui::Event::PointerGone],
                ..idle()
            };
            pass(&ctx, input, |ui| {
                ui.disable();
                Table::new(ui).show(|builder, look| {
                    let table = builder.column(Column::exact(80.0)).header(20.0, |_| ());
                    table.body(|mut body| {
                        let rows = look.body(&mut body);
                        for _ in 0..40 {
                            body.row(look.row_height(), |row| {
                                let _ = rows.row(row, false, |row| {
                                    row.col(|_| ());
                                });
                            });
                        }
                    });
                });
            })
        };
        // until the bar has come in
        for _ in 0..60 {
            let _ = long();
        }
        let thumb = |state| fill(&r.scrollbar.thumb(state));
        let handle = thumb(off).ok_or("the handle")?;
        assert_ne!(thumb(S::NONE), Some(handle));
        let found = rects(&long()).iter().any(|s| s.fill == handle);
        assert!(found, "{scheme:?}: the bar's handle {handle:?}");
    }
    Ok(())
}

/// A single disabled row of an enabled view asks its `list.row`, its label and its highlight with
/// `DISABLED`, never `SELECTED` nor `PRESSED`; it reports no click and takes no focus, a press on
/// it giving the view the focus (kde-more.md K274 (6)), and the rows beside it are drawn as ever
/// (kde-more.md K219).
#[test]
fn a_disabled_row_of_an_enabled_table() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let fill = |part: &PartStyle| reads::fill_of(part, "test").ok().flatten();
    let pass_at = |input: egui::RawInput| {
        let mut rows = Vec::new();
        let out = pass(&ctx, input, |ui| {
            Table::new(ui).striped(true).show(|builder, look| {
                let builder = builder.sense(egui::Sense::click());
                let builder = builder.column(Column::exact(80.0));
                let table = builder.header(look.header_height(), |mut row| {
                    let _ = look.title(&mut row, "Name", None);
                });
                table.body(|mut body| {
                    let lay = look.body(&mut body);
                    for i in 0..3 {
                        body.row(look.row_height(), |row| {
                            rows.push(if i == 1 {
                                lay.disabled_row(row, |row| {
                                    row.col(|ui| {
                                        assert!(!ui.is_enabled());
                                        ui.label("row 1");
                                    });
                                })
                            } else {
                                lay.row(row, false, |row| {
                                    row.col(|ui| {
                                        ui.label(format!("row {i}"));
                                    });
                                })
                            });
                        });
                    }
                });
            });
        });
        (out, rows)
    };
    for _ in 0..3 {
        let _ = pass_at(idle());
    }
    let (out, rows) = pass_at(idle());
    let at = rows.get(1).ok_or("row 1")?.rect;
    let stripe = fill(&r.list.row(q(S::DISABLED, true))).ok_or("the stripe")?;
    assert_ne!(fill(&r.list.row(q(S::NONE, true))), Some(stripe));
    assert_eq!(fills_on(&out, at), vec![stripe]);
    let label = |state| reads::text_color_of(&r.list.item_label(q(state, false)));
    assert_eq!(Some(lettered(&out, "row 1")?), label(S::DISABLED));
    assert_eq!(Some(lettered(&out, "row 2")?), label(S::NONE));

    let hovered = fill(&r.list.highlight(q(S::DISABLED | S::HOVER, true))).ok_or("hovered")?;
    for (down, case) in [(None, "over"), (Some(true), "down"), (Some(false), "up")] {
        let input = match down {
            Some(down) => pointer(at.center(), down),
            None => egui::RawInput {
                events: vec![egui::Event::PointerMoved(at.center())],
                focused: true,
                ..Default::default()
            },
        };
        let (_, rows) = pass_at(input);
        let row = rows.get(1).ok_or("row 1")?;
        assert!(!row.enabled() && !row.clicked(), "{case}");
        let (out, _) = pass_at(idle());
        assert_eq!(fills_on(&out, at), vec![stripe, hovered], "{case}");
        let focus = ctx.memory(|m| m.focused());
        if down.is_none() {
            assert_eq!(focus, None, "{case}");
        } else {
            let focus = focus.ok_or("the view has the focus")?;
            assert!(
                rows.iter().all(|row| row.id != focus),
                "{case}: no row has it"
            );
        }
    }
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

/// The sort arrow is `list.sort_arrow`'s size (kde-more.md K817: 10 under kde-breeze), not the
/// combo box chevron's: patched to 16 the arrow's ink grows by more than 4 against the 10's.
#[test]
fn the_sort_arrow_takes_its_own_size() -> TestResult {
    let mut widths = Vec::new();
    for patch in [
        "",
        "[[widgets.list.rules]]\nstates = []\nsort_arrow.size = 16.0\n",
    ] {
        let theme = patched_theme(Preset::KdeBreeze, patch);
        let r = light(&theme);
        let arrow = reads::icon(&r.list.sort_arrow(q(S::NONE, false))).ok_or("a stated colour")?;
        let ctx = installed(&theme);
        let (out, d) = drawn_at(&ctx, idle(), true, Some(0));
        let name = d.titles.first().ok_or("a title")?;
        let ink = flat(&out.shapes)
            .into_iter()
            .filter_map(|s| match s {
                egui::Shape::Mesh(m)
                    if name.rect.contains_rect(m.calc_bounds())
                        && m.vertices.iter().any(|v| v.color == arrow) =>
                {
                    Some(m.calc_bounds())
                }
                _ => None,
            })
            .fold(egui::Rect::NOTHING, |a, b| a.union(b));
        widths.push(ink.width());
    }
    let [kde, patched] = widths[..] else {
        return Err("two widths".into());
    };
    // K42's mark spans nine tenths of its square, and the pen and its feathering add to both
    assert!(kde < 14.0, "K817's 10: {kde}");
    assert!(
        patched - kde > 4.0,
        "the patched 16: {patched} against {kde}"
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

/// Over every preset that states no arrow for a sorted title (`list.ascending_arrow_up`), light
/// and dark, the title has the crate's own, in the title's colour, up for an ascending sort and
/// down for a descending one, beside the label, its box as large as the label's text and
/// `layout.widget_gap` from it; an unsorted title has none.
#[test]
fn a_sorted_title_has_an_arrow_under_every_theme() -> TestResult {
    let (mut wrong, mut own) = (Vec::new(), 0);
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset);
        if light(&theme).list.ascending_arrow_up.is_some() {
            continue;
        }
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let ctx = installed_still(&theme);
            ctx.set_theme(scheme);
            own += 1;
            let mut widths = [0.0; 2];
            let _ = pass(&ctx, idle(), |ui| {
                widths = Table::new(ui).show(|_, look| {
                    [Some(Sort::Ascending), None].map(|sort| look.title_width("Name", sort))
                });
            });
            let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
            let r = atlas.resolved(&ctx).ok_or("no theme")?;
            let size = atlas.list_header_font(scheme).map_err(|e| e.to_string())?;
            let size = size.size;
            let gap = r.list.sort_arrow_gap.or(r.layout.widget_gap);
            let (room, want) = (widths[0] - widths[1], size + gap.ok_or("no gap")?);
            if (room - want).abs() > 0.01 {
                wrong.push(format!("{preset:?} {scheme:?}: room {room}, not {want}"));
            }
            for (sort, up) in [
                (Some(Sort::Ascending), Some(true)),
                (Some(Sort::Descending), Some(false)),
                (None, None),
            ] {
                let shown = || {
                    let mut d = Drawn::default();
                    let out = pass(&ctx, idle(), |ui| table(Table::new(ui), sort, None, &mut d));
                    (out, d)
                };
                let _ = (shown(), shown());
                let (out, d) = shown();
                let title = d.titles.first().ok_or("a title")?.rect;
                let label = painted_text(&out, "Name")?;
                let words = label.visual_bounding_rect();
                let ink = label.fallback_color;
                let arrows: Vec<(bool, bool, bool)> = flat(&out.shapes)
                    .iter()
                    .filter_map(|shape| match shape {
                        egui::Shape::Path(p) if !p.closed => match p.points.as_slice() {
                            [a, tip, b] if title.contains(*tip) => Some((
                                tip.y < a.y && tip.y < b.y,
                                p.stroke.color == egui::epaint::ColorMode::Solid(ink),
                                a.x.min(b.x) >= words.right() - 0.5
                                    && a.x.max(b.x) <= title.right() + 0.5
                                    && (a.x - b.x).abs() <= size,
                            )),
                            _ => None,
                        },
                        // the ground drawn over the frame's rounded corner, which the title is the
                        // frame's line away from
                        egui::Shape::Mesh(m)
                            if m.vertices
                                .iter()
                                .any(|v| v.pos.x <= title.left() && v.pos.y <= title.top()) =>
                        {
                            None
                        }
                        // `marks.arrow`, its tip above or below the middle of its box
                        egui::Shape::Mesh(m) if title.contains(m.calc_bounds().center()) => {
                            let place = m.calc_bounds();
                            let tip = m.vertices.iter().map(|v| v.pos);
                            let tip = tip.min_by(|a, b| {
                                let off = |p: &egui::Pos2| (p.x - place.center().x).abs();
                                off(a).total_cmp(&off(b))
                            })?;
                            Some((
                                tip.y < place.center().y,
                                m.vertices.iter().any(|v| v.color == ink),
                                place.left() >= words.right() - 0.5
                                    && place.right() <= title.right() + 0.5
                                    && place.width() <= size,
                            ))
                        }
                        _ => None,
                    })
                    .collect();
                let want: Vec<_> = up.map(|up| (up, true, true)).into_iter().collect();
                if arrows != want {
                    wrong.push(format!("{preset:?} {scheme:?} {sort:?}: {arrows:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(own > 0, "every preset states an arrow");
    Ok(())
}

/// A hovered title's section takes `list.header(HOVER)`'s fill, and the line between the two
/// titles stands on the last `list.header_separator(NONE).min_size[0]` before the second one's cell, in
/// `list.header_separator`'s fill; none before the first; egui_extras' column line in that gap
/// is the rows' alone, so no pixel of the header takes both.
#[test]
fn a_title_is_its_sections_state_and_its_line() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed_still(&theme);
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
    assert!(
        rects(&out)
            .iter()
            .any(|s| s.fill == want && is_section(s.rect, name)),
        "hovered section"
    );
    // K818: the line between two titles is 1 logical px; its colour, the hovered title before's
    // over that title's fill, is read by `the_line_between_two_titles_takes_the_title_befores_state`
    let width =
        r.list.header_separator(q(S::NONE, false)).min_size[0].ok_or("the separator's width")?;
    assert_eq!(width, 1.0, "K818");
    let lines: Vec<egui::Rect> = rects(&out)
        .into_iter()
        .filter(|s| s.fill.a() > 0 && s.rect.width() <= width && s.rect.height() == size.height())
        .map(|s| s.rect)
        .collect();
    assert_eq!(
        lines,
        vec![egui::Rect::from_x_y_ranges(
            size.left() - width..=size.left(),
            size.y_range()
        )]
    );
    // the column line egui_extras draws in that gap: the rows' share alone
    let column: Vec<f32> = flat(&out.shapes)
        .iter()
        .filter_map(|s| match s {
            egui::Shape::LineSegment {
                points: [a, b],
                stroke,
            } if a.x == b.x && a.x < size.left() && a.x > size.left() - width - 0.5 => {
                (stroke.color.a() > 0).then_some(a.y.min(b.y))
            }
            _ => None,
        })
        .collect();
    assert!(
        !column.is_empty() && column.iter().all(|top| *top >= size.bottom()),
        "the column line over the rows alone: its tops {column:?}, the header's bottom {}",
        size.bottom()
    );
    Ok(())
}

/// What a table as wide as its view of one column 80 wide and `rows` rows paints to the right of
/// its one title, whose place it gives with the table's right edge.
fn beside_the_header(
    ctx: &egui::Context,
    (enabled, rows): (bool, usize),
) -> (egui::FullOutput, egui::Rect, f32) {
    let (mut title, mut width) = (egui::Rect::NOTHING, 0.0);
    let mut draw = || {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(300.0, 300.0),
            )),
            ..idle()
        };
        pass(ctx, input, |ui| {
            if !enabled {
                ui.disable();
            }
            Table::new(ui).show(|builder, look| {
                width = look.width();
                builder
                    .auto_shrink(false)
                    .column(Column::exact(80.0))
                    .header(look.header_height(), |mut row| {
                        title = look.title(&mut row, "Name", None).rect;
                    })
                    .body(|mut body| {
                        let drawn = look.body(&mut body);
                        for _ in 0..rows {
                            body.row(look.row_height(), |row| {
                                let _ = drawn.row(row, false, |row| {
                                    row.col(|_| ());
                                });
                            });
                        }
                    });
            });
        })
    };
    // until a bar has come in
    for _ in 0..60 {
        let _ = draw();
    }
    let out = draw();
    (out, title, title.left() + width)
}

/// Where the columns end before the view, the header's row goes on to the view's edge in
/// `list.header_rest`: its fill, its paler line, after the last section's own separator, disabled
/// in a disabled view (kde-more.md K227).
#[test]
fn the_header_goes_on_beyond_its_last_section() -> TestResult {
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let fill = |part: &PartStyle| reads::fill_of(part, "test").ok().flatten();
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        let r = match scheme {
            egui::Theme::Light => light(&kde),
            egui::Theme::Dark => kde.resolve(&ThemeContext::dark()),
        };
        for enabled in [true, false] {
            let case = format!("{scheme:?}, enabled {enabled}");
            let ctx = installed(&kde);
            ctx.set_theme(scheme);
            let (out, title, right) = beside_the_header(&ctx, (enabled, 2));
            let state = if enabled { S::NONE } else { S::DISABLED };
            let rest = r.list.header_rest(q(state, false));
            let ground = fill(&rest).ok_or("the rest's fill")?;
            let [_, _, line, _] = native_theme_egui::edge_strokes_of(&rest);
            let line = line.ok_or("the rest's line")?;
            let between = fill(&r.list.header_separator(q(state, false))).ok_or("a separator")?;
            let width = r.list.header_separator(q(S::NONE, false)).min_size[0]
                .ok_or("the separator's width")?;

            let all = rects(&out);
            let last = all
                .iter()
                .find(|s| {
                    s.fill == between
                        && s.rect.left() == title.right()
                        && s.rect.height() == title.height()
                })
                .ok_or(format!("{case}: no separator after the last title"))?;
            assert_eq!(last.rect.width(), width, "{case}");
            let drawn = all
                .iter()
                .find(|s| {
                    s.fill == ground && s.rect.left() >= title.right() && s.rect.width() > 50.0
                })
                .ok_or(format!("{case}: nothing beyond the last title"))?;
            assert_eq!(drawn.rect.top(), title.top(), "{case}");
            assert_eq!(drawn.rect.right(), right, "{case}");
            let under = all
                .iter()
                .find(|s| s.fill == line.color && s.rect.left() >= title.right())
                .ok_or(format!("{case}: no line beyond the last title"))?;
            // on the one device row rule R gives the header's line row at 1 (K721), to the
            // device column the rest's end rounds to (CHILD, K409)
            assert_eq!(under.rect.height(), 1.0, "{case}");
            assert!((under.rect.right() - right).abs() <= 0.5, "{case}");
            assert_eq!(
                under.rect.top(),
                title.bottom().floor(),
                "{case}: on the header's line"
            );
        }
    }
    Ok(())
}

/// Probe H (K458; review U, probe H's question): the line after the last title is the empty
/// area's own, at its left edge, not clipped: below scale 1 one device column at the floor of
/// the scale times the column it has at 1, at the scale's share of the separator's colour, as
/// the lines between titles (K404: at 0.5 the empty area at 199 draws column 99 at alpha 0.5,
/// at 0.75 column 149 at 0.75).
#[test]
fn below_one_the_line_after_the_last_title_is_one_device_column() -> TestResult {
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&kde);
    let between = reads::fill_of(&r.list.header_separator(q(S::NONE, false)), "test")?
        .ok_or("a separator")?;
    assert_eq!([0.5_f64, 0.75].map(|s| (s * 199.0).floor()), [99.0, 149.0]);
    let at_one = {
        let ctx = installed_still(&kde);
        let (out, title, _) = beside_the_header(&ctx, (true, 2));
        let all = rects(&out);
        let line = all
            .iter()
            .find(|s| s.fill == between && s.rect.left() == title.right())
            .ok_or("the rest's line at 1")?;
        line.rect.left()
    };
    for s in [0.9_f32, 0.8, 0.75, 0.7, 0.6, 0.5] {
        let ctx = installed_still(&kde);
        ctx.set_pixels_per_point(s);
        let (out, _, _) = beside_the_header(&ctx, (true, 2));
        let stated = s.to_string().parse::<f64>()?;
        let lines: Vec<(f64, f64)> = rects(&out)
            .iter()
            .filter(|d| d.fill == between.gamma_multiply(whole_pass(1.0, s)))
            .map(|d| {
                let left = (f64::from(d.rect.left()) * stated).round();
                let wide = (f64::from(d.rect.width()) * stated).round();
                (left, wide)
            })
            .collect();
        let want = ((stated * f64::from(at_one)).floor(), 1.0);
        assert!(lines.contains(&want), "{s}: {lines:?}, {want:?}");
    }
    Ok(())
}

/// K458's thin line is the theme's `list.header_line_placement`: kde-breeze with the datum taken
/// away draws the line after the last title below scale 1 as laid, in the separator's own
/// colour, and no line at the scale's share of it.
#[test]
fn the_headers_lines_are_qts_where_the_theme_states_their_placement() -> TestResult {
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let unstated =
        NtTheme::preset(Preset::KdeBreeze).with_transform(|r| r.list.header_line_placement = None);
    let r = light(&kde);
    let between = reads::fill_of(&r.list.header_separator(q(S::NONE, false)), "test")?
        .ok_or("a separator")?;
    for s in [0.8_f32, 0.75, 0.5] {
        let drawn = |theme: &NtTheme| {
            let ctx = installed_still(theme);
            ctx.set_pixels_per_point(s);
            let (out, _, _) = beside_the_header(&ctx, (true, 2));
            let all = rects(&out);
            let thin = all
                .iter()
                .any(|d| d.fill == between.gamma_multiply(whole_pass(1.0, s)));
            let own = all.iter().any(|d| d.fill == between);
            (thin, own)
        };
        assert!(drawn(&kde).0, "{s}: kde-breeze's thin line");
        assert_eq!(drawn(&unstated), (false, true), "{s}: unstated");
    }
    Ok(())
}

/// Review AG, M1 (K252): the grid's thin pen below scale 1 is the theme's `layout.raster_rule`:
/// adwaita at 0.75, patched with `list.grid_width` 1 (adwaita states none, egui_extras' own
/// `Stroke::NONE`), its table's column line a point wide in the list scope, draws it as egui's
/// own line, and as one device column at the scale's share of its colour only where a patch
/// states `QtRaster`.
#[test]
fn the_grids_thin_pen_is_qts_where_the_theme_states_the_raster_rule() -> TestResult {
    use native_theme_egui::native_theme::RasterRule;
    // adwaita shows no grid (GN-49): the patch shows it
    let lined = "[widgets.list]\ngrid_width = 1.0\ngrid_shown = true\n";
    let own = patched_theme(Preset::Adwaita, lined);
    let qt = patched_theme(Preset::Adwaita, lined)
        .with_transform(|r| r.layout.raster_rule = Some(RasterRule::QtRaster));
    let s = 0.75_f32;
    let drawn = |theme: &NtTheme| {
        let ctx = installed_still(theme);
        ctx.set_pixels_per_point(s);
        let mut column = None;
        let _ = pass(&ctx, idle(), |ui| {
            ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
                column = Some(ui.visuals().table.column_stroke);
            });
        });
        let column = column.ok_or("the list scope")?;
        assert_eq!(column.width, 1.0, "adwaita's column line a point wide");
        let colour = column.color;
        let mut out = None;
        for _ in 0..3 {
            let mut d = Drawn::default();
            out = Some(pass(&ctx, idle(), |ui| {
                table(Table::new(ui).focused(false), None, None, &mut d);
            }));
        }
        let out = out.ok_or("a pass")?;
        let thin = rects(&out)
            .iter()
            .any(|d| d.fill == colour.gamma_multiply(whole_pass(1.0, s)));
        let line = flat(&out.shapes).iter().any(|shape| {
            matches!(shape, egui::Shape::LineSegment { stroke, .. } if stroke.color == colour)
        });
        Ok::<_, &str>((thin, line))
    };
    assert_eq!(drawn(&own)?, (false, true), "unstated: egui's line");
    assert_eq!(drawn(&qt)?, (true, false), "QtRaster: Qt's thin pen");
    Ok(())
}

/// The rest ends where the view does, at a vertical bar that takes room; a table no wider than
/// its columns has none.
#[test]
fn the_headers_rest_ends_with_the_view() -> TestResult {
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&kde);
    let fill = |part: &PartStyle| reads::fill_of(part, "test").ok().flatten();
    let ground = fill(&r.list.header_rest(q(S::NONE, false))).ok_or("the rest's fill")?;
    let beyond = |out: &egui::FullOutput, title: egui::Rect| -> Vec<egui::Rect> {
        rects(out)
            .into_iter()
            .filter(|s| {
                s.fill == ground
                    && s.rect.left() >= title.right()
                    && s.rect.top() == title.top()
                    && s.rect.width() > 1.0
            })
            .map(|s| s.rect)
            .collect()
    };
    let ctx = installed(&kde);
    let (out, title, right) = beside_the_header(&ctx, (true, 40));
    let room = ctx.global_style().spacing.scroll.allocated_width();
    let found = beyond(&out, title);
    let [rest] = found.as_slice() else {
        return Err(format!("{found:?}").into());
    };
    assert!(room > 0.0, "a bar that takes room");
    assert!(
        rest.right() <= right - room + 1.0,
        "{rest:?}, {right}, {room}"
    );
    assert!(
        rest.right() >= right - room - 1.0,
        "{rest:?}, {right}, {room}"
    );

    let (out, drawn) = drawn_at(&ctx, idle(), true, None);
    let title = drawn.titles.last().ok_or("a title")?.rect;
    assert_eq!(beyond(&out, title), [], "no wider than its columns");
    Ok(())
}

/// A theme that states no `list.header_rest` draws its header on in the header's own fill; a
/// table without a header has no rest.
#[test]
fn the_headers_rest_falls_back_to_the_header() -> TestResult {
    let adwaita = NtTheme::preset(Preset::Adwaita);
    let r = light(&adwaita);
    assert!(
        r.list.header_rest(q(S::NONE, false)).stated.is_empty(),
        "Adwaita states no rest"
    );
    let ctx = installed(&adwaita);
    let (out, title, right) = beside_the_header(&ctx, (true, 2));
    let all = rects(&out);
    let header = all
        .iter()
        .find(|s| s.rect.top() == title.top() && s.rect.x_range().contains(title.center().x))
        .ok_or("no header ground")?
        .fill;
    let drawn = all
        .iter()
        .find(|s| s.fill == header && s.rect.left() >= title.right() && s.rect.width() > 50.0)
        .ok_or("nothing beyond the last title")?;
    assert_eq!(drawn.rect.top(), title.top());
    assert_eq!(drawn.rect.right(), right);

    let kde = NtTheme::preset(Preset::KdeBreeze);
    let ground = reads::fill_of(&light(&kde).list.header_rest(q(S::NONE, false)), "test")?
        .ok_or("the rest's fill")?;
    let ctx = installed(&kde);
    let draw = || {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(300.0, 300.0),
            )),
            ..idle()
        };
        pass(&ctx, input, |ui| {
            Table::new(ui).show(|builder, look| {
                builder
                    .auto_shrink(false)
                    .column(Column::exact(80.0))
                    .body(|mut body| {
                        let drawn = look.body(&mut body);
                        body.row(look.row_height(), |row| {
                            let _ = drawn.row(row, false, |row| {
                                row.col(|_| ());
                            });
                        });
                    });
            });
        })
    };
    for _ in 0..10 {
        let _ = draw();
    }
    let out = draw();
    let rest: Vec<_> = rects(&out)
        .into_iter()
        .filter(|s| s.fill == ground)
        .collect();
    assert!(rest.is_empty(), "without a header: {rest:?}");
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
    assert_eq!(d.cell_strokes.len(), 6, "four body cells and two titles");
    assert!(
        d.cell_strokes.iter().all(|s| *s == own),
        "{:?}",
        d.cell_strokes
    );
    Ok(())
}

/// The colour the last filled shape of `out` over `p` paints there, in paint order, each cut to
/// its clip rectangle: a rectangle's fill (its rounded corners kept), the colour of a mesh's
/// opaque single-colour triangle (feathering triangles are skipped). Lines are not read.
fn top_at(out: &egui::FullOutput, p: egui::Pos2) -> Option<egui::Color32> {
    fn inside_rounded(r: &egui::epaint::RectShape, p: egui::Pos2) -> bool {
        if !r.rect.contains(p) {
            return false;
        }
        let c = r.corner_radius;
        for (radius, corner) in [
            (c.nw, r.rect.left_top()),
            (c.ne, r.rect.right_top()),
            (c.sw, r.rect.left_bottom()),
            (c.se, r.rect.right_bottom()),
        ] {
            let radius = f32::from(radius);
            let inward = r.rect.center() - corner;
            let inward = egui::vec2(inward.x.signum(), inward.y.signum());
            let centre = corner + inward * radius;
            let in_square = egui::Rect::from_two_pos(corner, centre).contains(p);
            if radius > 0.0 && in_square && p.distance(centre) > radius {
                return false;
            }
        }
        true
    }
    fn in_triangle(a: egui::Pos2, b: egui::Pos2, c: egui::Pos2, p: egui::Pos2) -> bool {
        let side = |u: egui::Pos2, v: egui::Pos2| (v - u).x * (p - u).y - (v - u).y * (p - u).x;
        let (d1, d2, d3) = (side(a, b), side(b, c), side(c, a));
        let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
        let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
        !(neg && pos)
    }
    let mut top = None;
    for clipped in &out.shapes {
        if !clipped.clip_rect.contains(p) {
            continue;
        }
        for shape in flat_shape(clipped.shape.clone()) {
            match shape {
                egui::Shape::Rect(r) if r.fill.a() > 0 && inside_rounded(&r, p) => {
                    top = Some(r.fill);
                }
                // a fill on Qt's path (`pixels::rounded_box`): a convex polygon
                egui::Shape::Path(path) if path.closed && path.fill.a() > 0 => {
                    let n = path.points.len();
                    let sides = (0..n).filter_map(|i| {
                        let (a, b) = (path.points.get(i)?, path.points.get((i + 1) % n)?);
                        Some((*b - *a).x * (p - *a).y - (*b - *a).y * (p - *a).x)
                    });
                    let (mut neg, mut pos) = (false, false);
                    for side in sides {
                        neg |= side < 0.0;
                        pos |= side > 0.0;
                    }
                    if n > 2 && !(neg && pos) {
                        top = Some(path.fill);
                    }
                }
                egui::Shape::Mesh(m) => {
                    for t in m.indices.chunks(3) {
                        let v = |i: Option<&u32>| {
                            i.and_then(|i| m.vertices.get(usize::try_from(*i).ok()?))
                        };
                        if let (Some(a), Some(b), Some(c)) =
                            (v(t.first()), v(t.get(1)), v(t.get(2)))
                            && a.color == b.color
                            && a.color == c.color
                            && a.color.a() > 0
                            && in_triangle(a.pos, b.pos, c.pos, p)
                        {
                            top = Some(a.color);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    top
}

/// 20 rows of `look.row_height()`, every one selected and across the whole frame, in a table
/// whose body shows five, scrolled
/// to `offset`, its frame's rectangle in `frame`.
fn scrolled(ui: &mut egui::Ui, backdrop: egui::Color32, offset: f32, frame: &mut egui::Rect) {
    *frame = ui
        .scope(|ui| {
            Table::new(ui)
                .focused(true)
                .backdrop(backdrop)
                .show(|builder, look| {
                    builder
                        .column(Column::exact(80.0))
                        .column(Column::remainder())
                        .max_scroll_height(5.0 * look.row_height())
                        .vertical_scroll_offset(offset)
                        .body(|mut body| {
                            let rows = look.body(&mut body);
                            body.rows(look.row_height(), 20, |row| {
                                let _ = rows.row(row, true, |row| {
                                    row.col(|ui| {
                                        ui.label("a");
                                    });
                                    row.col(|ui| {
                                        ui.label("b");
                                    });
                                });
                            });
                        });
                });
        })
        .response
        .rect;
}

/// The frame's four corners, at rest and half scrolled, are the backdrop given outside their
/// arcs, so no row fill shows past them, and the row's fill inside the lower left one (the
/// lower right one has the scroll bar's room inside it); the frame's line is drawn once.
#[test]
fn the_four_corners_at_rest_and_half_scrolled() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let radius = reads::radius_of(&r.list.container(q(S::NONE, false))).ok_or("a radius")?;
    assert!(radius >= 2.0, "kde-breeze's frame is rounded: {radius}");
    let lit = reads::fill_of(&r.list.highlight(q(S::SELECTED, false)), "test")
        .ok()
        .flatten()
        .ok_or("a selected row's fill")?;
    let backdrop = egui::Color32::from_rgb(1, 2, 3);
    for offset in [0.0, 225.0] {
        let ctx = installed(&theme);
        let mut frame = egui::Rect::NOTHING;
        let mut out = None;
        for _ in 0..3 {
            out = Some(pass(&ctx, idle(), |ui| {
                scrolled(ui, backdrop, offset, &mut frame);
            }));
        }
        let out = out.ok_or("a pass")?;
        let half = egui::vec2(0.5, 0.5);
        for (corner, inward) in [
            (frame.left_top(), egui::vec2(1.0, 1.0)),
            (frame.right_top(), egui::vec2(-1.0, 1.0)),
            (frame.left_bottom(), egui::vec2(1.0, -1.0)),
            (frame.right_bottom(), egui::vec2(-1.0, -1.0)),
        ] {
            let outside = corner + inward * half;
            assert_eq!(
                top_at(&out, outside),
                Some(backdrop),
                "offset {offset}: the corner {corner:?} outside its arc"
            );
            let within = corner + inward * egui::vec2(radius + 1.5, radius + 1.5);
            let bottom_left = corner.y > frame.center().y && corner.x < frame.center().x;
            if bottom_left {
                assert_eq!(
                    top_at(&out, within),
                    Some(lit),
                    "offset {offset}: a row's fill inside the arc at {corner:?}"
                );
            }
        }
        // the pen of 1 centred on the frame's stated 0.5005 in (probe FP)
        let reach = pen_reach(&r.list.container(q(S::NONE, false)));
        let lined = gridded(egui::emath::GuiRounding::round_to_pixels(frame, 1.0).expand(reach));
        let line = flat(&out.shapes)
            .into_iter()
            .filter_map(|s| as_rect(&s))
            .filter(|r| {
                r.stroke.width > 0.0
                    && r.stroke.color != egui::Color32::TRANSPARENT
                    && gridded(r.rect) == lined
            })
            .count();
        assert_eq!(line, 1, "offset {offset}: the frame's line once");
    }
    Ok(())
}

/// A translucent frame line is drawn once, over the table and its corners, not twice.
#[test]
fn a_translucent_frame_line_is_drawn_once() -> TestResult {
    let line = egui::Color32::from_rgba_unmultiplied(255, 0, 0, 128);
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.list.rules]]\nstates = []\n\
         container.stroke = { width = 1.0, color = \"#ff000080\" }\n",
    );
    let ctx = installed(&theme);
    let (out, _) = drawn_at(&ctx, idle(), true, None);
    let shapes = flat(&out.shapes);
    let lines: Vec<usize> = shapes
        .iter()
        .enumerate()
        .filter(|(_, s)| as_rect(s).is_some_and(|r| r.stroke.color == line && r.stroke.width > 0.0))
        .map(|(at, _)| at)
        .collect();
    assert_eq!(lines.len(), 1, "one line: {lines:?}");
    let corner = shapes
        .iter()
        .rposition(|s| matches!(s, egui::Shape::Mesh(m) if !m.vertices.is_empty()));
    assert!(
        corner.is_some_and(|c| lines.first().is_some_and(|l| *l > c)),
        "the line over the corners"
    );
    Ok(())
}

/// A title's hovered, pressed and selected section lies over the header's fill egui_extras
/// paints in its cell; at rest in a table with no selected row it has none.
#[test]
fn a_titles_section_lies_over_the_header_fill() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let section = |state: S| {
        reads::fill_of(&r.list.header(q(state, false)), "test")
            .ok()
            .flatten()
    };
    let ctx = installed_still(&theme);
    let (_, d) = drawn_at(&ctx, idle(), true, None);
    let name = d.titles.first().ok_or("a title")?.rect;
    let mut header = None;
    let _ = pass(&ctx, idle(), |ui| {
        ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
            header = Some(ui.visuals().table.header_fill);
        });
    });
    let header = header.ok_or("the list scope")?;
    let order = |out: &egui::FullOutput, fill: egui::Color32| -> Option<(usize, usize)> {
        let shapes = flat(&out.shapes);
        let at = |f: &dyn Fn(&egui::epaint::RectShape) -> bool| {
            shapes
                .iter()
                .position(|s| matches!(s, egui::Shape::Rect(r) if f(r)))
        };
        let under = at(&|r| r.fill == header && r.rect.contains(name.center()))?;
        let over = at(&|r| r.fill == fill && is_section(r.rect, name))?;
        Some((under, over))
    };
    let hovered = section(S::HOVER).ok_or("a hovered section's fill")?;
    let pressed = section(S::HOVER.union(S::PRESSED)).ok_or("a pressed section's fill")?;
    let selected = section(S::SELECTED).ok_or("a selected section's fill")?;
    let (out, _) = drawn_at(&ctx, idle(), true, None);
    assert!(
        rects(&out)
            .iter()
            .all(|s| s.rect != name || ![hovered, pressed, selected].contains(&s.fill)),
        "at rest with no row selected: no section"
    );
    let hover = egui::RawInput {
        events: vec![egui::Event::PointerMoved(name.center())],
        focused: true,
        ..Default::default()
    };
    let (out, _) = drawn_at(&ctx, hover, true, None);
    let (under, over) = order(&out, hovered).ok_or("hovered: both fills")?;
    assert!(over > under, "hovered: the section over the header");
    let (out, _) = drawn_at(&ctx, pointer(name.center(), true), true, None);
    let (under, over) = order(&out, pressed).ok_or("pressed: both fills")?;
    assert!(over > under, "pressed: the section over the header");
    let _ = pass(&ctx, pointer(name.center(), false), |_| {});
    let ctx = installed_still(&theme);
    let (out, _) = drawn_at(&ctx, idle(), true, Some(1));
    let (under, over) = order(&out, selected).ok_or("selected: both fills")?;
    assert!(over > under, "selected: the section over the header");
    Ok(())
}

/// The line under the header lies over a highlighted title's own fill, as kde-breeze states its
/// line inside the section's box (kde-more.md K218), and is laid as Breeze's Qt lays it: under
/// a hovered title opaque by Qt's 8-bit composite over `list.header(HOVER)`'s fill, #b2c5ce
/// light and #566a76 dark (K152), at rest in its stated colour, on one device row at 1 (rule R,
/// K721); and the fill ends with the line.
#[test]
fn the_line_under_a_highlighted_title_lies_over_its_fill() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    // K152: the header's line over a hovered section's fill, as Breeze's Qt composites it
    for (scheme, context, over) in [
        (
            egui::Theme::Light,
            ThemeContext::light(),
            egui::Color32::from_rgb(0xb2, 0xc5, 0xce),
        ),
        (
            egui::Theme::Dark,
            ThemeContext::dark(),
            egui::Color32::from_rgb(0x56, 0x6a, 0x76),
        ),
    ] {
        let r = theme.resolve(&context);
        let hovered = reads::fill_of(&r.list.header(q(S::HOVER, false)), "test")
            .ok()
            .flatten()
            .ok_or("a hovered section's fill")?;
        let ctx = installed_still(&theme);
        ctx.set_theme(scheme);
        let mut look = None;
        let _ = pass(&ctx, idle(), |ui| {
            ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
                look = Some(ui.visuals().table.header_stroke);
            });
        });
        let line = look.ok_or("the list scope")?;
        assert!(line.width > 0.0, "{scheme:?}: a line under the header");
        let (_, d) = drawn_at(&ctx, idle(), true, None);
        let name = d.titles.first().ok_or("a title")?.rect;
        // the line's one device row at 1 (rule R, K721)
        let on_line = egui::pos2(name.center().x, name.bottom().floor() + 0.5);
        let below = egui::pos2(name.center().x, name.bottom() + line.width + 0.5);
        let (out, _) = drawn_at(&ctx, idle(), true, None);
        assert_eq!(
            top_at(&out, on_line),
            Some(line.color),
            "{scheme:?}: at rest"
        );
        let hover = egui::RawInput {
            events: vec![egui::Event::PointerMoved(name.center())],
            focused: true,
            ..Default::default()
        };
        let (out, _) = drawn_at(&ctx, hover, true, None);
        assert_eq!(top_at(&out, on_line), Some(over), "{scheme:?}: hovered");
        assert_ne!(
            top_at(&out, below),
            Some(hovered),
            "{scheme:?}: below the line"
        );
    }
    Ok(())
}

/// The line between two titles lies in the title before it, so it takes that title's state and
/// lies over its fill (K152, K458; report-egui-AB's separator finding): with the first title
/// hovered, the line at its right edge is `list.header_separator(HOVER)` laid opaque by Qt's
/// 8-bit composite over the hovered section's fill over the header's; with the second hovered,
/// the separator at rest, in its stated colour.
#[test]
fn the_line_between_two_titles_takes_the_title_befores_state() -> TestResult {
    use native_theme_egui::native_theme::{Paint, qt_raster_composite, qt_raster_source8};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let part = |state| r.list.header_separator(q(state, false));
    let between = reads::fill_of(&part(S::NONE), "test")?.ok_or("the separator's fill")?;
    let Paint::Solid(stated) = part(S::HOVER).fill else {
        return Err("the hovered separator's one colour".into());
    };
    let hovered = reads::fill_of(&r.list.header(q(S::HOVER, false)), "test")?
        .ok_or("a hovered section's fill")?;
    let ctx = installed_still(&theme);
    let mut header = None;
    let _ = pass(&ctx, idle(), |ui| {
        ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
            header = Some(ui.visuals().table.header_fill);
        });
    });
    let ground = header.ok_or("the list scope")?.blend(hovered);
    let source = qt_raster_source8(stated, 1.0).ok_or("the separator's source")?;
    let [red, green, blue] =
        qt_raster_composite([ground.r(), ground.g(), ground.b()], source, &[255])
            .ok_or("the composited pixel")?;
    let over = egui::Color32::from_rgb(red, green, blue);
    let (_, d) = drawn_at(&ctx, idle(), true, None);
    let name = d.titles.first().ok_or("the first title")?.rect;
    let size = d.titles.get(1).ok_or("the second title")?.rect;
    let lines = |out: &egui::FullOutput| -> Vec<egui::Color32> {
        rects(out)
            .iter()
            .filter(|s| {
                (s.rect.right() - size.left()).abs() < 1.0
                    && s.rect.width() <= 1.0
                    && s.rect.height() > 2.0
            })
            .map(|s| s.fill)
            .collect()
    };
    let hover = |at: egui::Pos2| egui::RawInput {
        events: vec![egui::Event::PointerMoved(at)],
        focused: true,
        ..Default::default()
    };
    let (out, _) = drawn_at(&ctx, hover(name.center()), true, None);
    assert_eq!(lines(&out), vec![over], "the first title hovered");
    let (out, _) = drawn_at(&ctx, hover(size.center()), true, None);
    assert_eq!(lines(&out), vec![between], "the second title hovered");
    Ok(())
}

/// Rule R (kde-more.md K721): above scale 1 a header's line at the logical column or row c covers
/// the device pixels whose middle lies in (s (c − 1/2), s (c + 1/2)]: the line between the two
/// titles at the first's last column, and the line under the titles at the header's last row,
/// at 1.25, 1.5, 2 and 3 (at 2 half a pixel left of and above egui's place).
#[test]
fn above_one_the_headers_lines_are_on_rule_rs_device_pixels() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let between = reads::fill_of(&r.list.header_separator(q(S::NONE, false)), "test")?
        .ok_or("the separator's fill")?;
    let rule = |s: f64, c: f64| {
        (
            (s * (c - 0.5) - 0.5).floor() + 1.0,
            (s * (c + 0.5) - 0.5).floor() + 1.0,
        )
    };
    assert_eq!(rule(2.0, 10.0), (19.0, 21.0), "K721 at 2");
    assert_eq!(rule(4.0, 10.0), (38.0, 42.0), "K721 at 4: [4x - 2, 4x + 2)");
    for s in [1.25_f32, 1.5, 2.0, 3.0] {
        let ctx = installed_still(&theme);
        ctx.set_pixels_per_point(s);
        let mut line = None;
        let _ = pass(&ctx, idle(), |ui| {
            ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
                line = Some(ui.visuals().table.header_stroke.color);
            });
        });
        let line = line.ok_or("the list scope")?;
        let stated = s.to_string().parse::<f64>()?;
        let device = |v: f32| (f64::from(v) * stated).round();
        let (out, d) = drawn_at(&ctx, idle(), true, None);
        let name = d.titles.first().ok_or("the first title")?.rect;
        let size = d.titles.get(1).ok_or("the second title")?.rect;
        let all = rects(&out);
        let columns: Vec<(f64, f64)> = all
            .iter()
            .filter(|d| d.fill == between && d.rect.height() > 2.0)
            .map(|d| (device(d.rect.left()), device(d.rect.right())))
            .collect();
        let c = f64::from(size.left()) - 1.0;
        assert!(columns.contains(&rule(stated, c)), "{s}: {columns:?}");
        let rows: Vec<(f64, f64)> = all
            .iter()
            .filter(|d| d.fill == line && d.rect.width() > 10.0)
            .map(|d| (device(d.rect.top()), device(d.rect.bottom())))
            .collect();
        let b = f64::from(name.bottom());
        assert!(rows.contains(&rule(stated, b)), "{s}: {rows:?}");
    }
    Ok(())
}

/// The last title alone meets the frame's top right corner, its section rounded there: in a
/// table narrower than its panel the last title is rounded and the first not; in one cut by a
/// horizontal scroll area to less than its width, the first title, which reaches the cut, is
/// not rounded either.
#[test]
fn the_last_title_alone_is_rounded_at_the_top_right() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let hovered = reads::fill_of(&r.list.header(q(S::HOVER, false)), "test")
        .ok()
        .flatten()
        .ok_or("a hovered section's fill")?;
    let ne_of = |cut: bool, which: usize| -> Result<u8, String> {
        let ctx = installed_still(&theme);
        let draw = |ui: &mut egui::Ui, d: &mut Drawn| {
            if cut {
                let _ = egui::ScrollArea::horizontal()
                    .max_width(100.0)
                    .show(ui, |ui| table(Table::new(ui), None, None, d));
            } else {
                table(Table::new(ui), None, None, d);
            }
        };
        let mut d = Drawn::default();
        for _ in 0..3 {
            d = Drawn::default();
            let _ = pass(&ctx, idle(), |ui| draw(ui, &mut d));
        }
        let title = d.titles.get(which).ok_or("a title")?.rect;
        let at = title
            .center()
            .clamp(title.min, egui::pos2(title.min.x + 10.0, title.max.y));
        let hover = egui::RawInput {
            events: vec![egui::Event::PointerMoved(at)],
            focused: true,
            ..Default::default()
        };
        let mut out = None;
        for _ in 0..2 {
            d = Drawn::default();
            out = Some(pass(&ctx, hover.clone(), |ui| draw(ui, &mut d)));
        }
        let out = out.ok_or("a pass")?;
        rects(&out)
            .into_iter()
            .find(|s| s.fill == hovered && is_section(s.rect, title))
            .map(|s| s.corner_radius.ne)
            .ok_or_else(|| format!("no hovered section on title {which}"))
    };
    let ne = ne_of(false, 1)?;
    assert!(ne > 0, "the last title of a narrow table is rounded");
    assert_eq!(ne_of(false, 0)?, 0, "the first title of a narrow table");
    assert_eq!(
        ne_of(true, 0)?,
        0,
        "the first title, cut by the scroll area"
    );
    Ok(())
}

/// The last title's section is trimmed and rounded as this pass lays the columns: a hovered last
/// title of a table with `TableBuilder::edge_margin` off, its column narrowed and widened again,
/// has in the first pass at each width the section it keeps at that width (review H should-fix
/// 5: decided from the header the last pass drew, it was neither trimmed nor rounded in the pass
/// the column narrowed in, and square in the pass it widened back in).
#[test]
fn the_last_titles_section_follows_this_pass() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let hovered = reads::fill_of(&r.list.header(q(S::HOVER, false)), "test")
        .ok()
        .flatten()
        .ok_or("a hovered section's fill")?;
    let ctx = installed_still(&theme);
    let mut title = egui::Rect::NOTHING;
    let lay = |width: f32, input: egui::RawInput, title: &mut egui::Rect| {
        pass(&ctx, input, |ui| {
            Table::new(ui).show(|builder, look| {
                builder
                    .sense(egui::Sense::click())
                    .edge_margin(false)
                    .column(Column::exact(80.0))
                    .column(Column::exact(width))
                    .header(look.header_height(), |mut row| {
                        let _ = look.title(&mut row, "Name", None);
                        *title = look.title(&mut row, "Size", None).rect;
                    })
                    .body(|mut body| {
                        let rows = look.body(&mut body);
                        body.row(look.row_height(), |row| {
                            let _ = rows.row(row, false, |row| {
                                row.col(|ui| {
                                    ui.label("cell");
                                });
                                row.col(|ui| {
                                    ui.label("cell");
                                });
                            });
                        });
                    });
            });
        })
    };
    for _ in 0..3 {
        let _ = lay(80.0, idle(), &mut title);
    }
    let at = egui::pos2(title.left() + 10.0, title.center().y);
    let hover = egui::RawInput {
        events: vec![egui::Event::PointerMoved(at)],
        focused: true,
        ..Default::default()
    };
    let section = |out: &egui::FullOutput| -> Result<egui::epaint::RectShape, String> {
        rects(out)
            .into_iter()
            .find(|s| s.fill == hovered && (s.rect.left() - at.x).abs() < 20.0)
            .ok_or_else(|| "no hovered section".to_owned())
    };
    let mut seen = Vec::new();
    let mut kept = Vec::new();
    for width in [80.0, 60.0, 80.0] {
        seen.push(section(&lay(width, hover.clone(), &mut title))?);
        let mut out = lay(width, hover.clone(), &mut title);
        for _ in 0..2 {
            out = lay(width, hover.clone(), &mut title);
        }
        kept.push(section(&out)?);
    }
    for (first, at_rest) in seen.iter().zip(&kept) {
        assert!(at_rest.corner_radius.ne > 0, "rounded: {at_rest:?}");
        assert_eq!(
            (first.rect, first.corner_radius),
            (at_rest.rect, at_rest.corner_radius),
            "the first pass at its width"
        );
    }
    Ok(())
}

/// The last title's and the first title's label, and the sort arrow of the leftmost, stand as far
/// from their section's shown edge with `TableBuilder::edge_margin` off as with it on: laid from
/// the trimmed edge, not from their cell's, which sticks out of the table by its margin; the last
/// title's end-aligned from left to right, at the leading side from right to left, where the last
/// title laid is the first column's; the first title's at the leading side from left to right and
/// end-aligned from right to left; the arrow of the leftmost from right to left, where it stands
/// at its title's left (review H minor 2; review I should-fix 4).
#[test]
fn the_last_titles_label_keeps_its_padding_with_the_edge_margin_off() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let r = light(&NtTheme::preset(Preset::KdeBreeze));
    let arrow = reads::icon(&r.list.sort_arrow(q(S::NONE, false))).ok_or("a stated colour")?;
    // the direction, the titles' alignment, the title measured, whether its arrow is, and whether
    // at its left edge
    for (direction, align, text, sorted, left) in [
        (Direction::Ltr, "end", "Size", false, false),
        (Direction::Rtl, "start", "Name", false, false),
        (Direction::Ltr, "start", "Name", false, true),
        (Direction::Rtl, "end", "Size", false, true),
        (Direction::Rtl, "start", "Size", true, true),
    ] {
        let case = format!("{direction:?}, {align}, {text}, arrow {sorted}");
        let theme = patched_theme(
            Preset::KdeBreeze,
            &format!("[widgets.list]\nheader_align = \"{align}\"\n"),
        );
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let mut gaps = Vec::new();
        let mut seen = Vec::new();
        for edge in [true, false] {
            let mut out = None;
            for _ in 0..3 {
                out = Some(pass(&ctx, idle(), |ui| {
                    Table::new(ui).show(|builder, look| {
                        look.columns(
                            builder.edge_margin(edge),
                            [tables::Column::initial(80.0); 2],
                        )
                        .header(look.header_height(), |mut row| {
                            look.each_col(&mut row, 2, |row, i| {
                                let title = ["Name", "Size"].get(i).copied().unwrap_or_default();
                                let sort = (sorted && title == text).then_some(Sort::Ascending);
                                let _ = look.title(row, title, sort);
                            });
                        })
                        .body(|mut body| {
                            let _ = look.body(&mut body);
                        });
                    });
                }));
            }
            let out = out.ok_or("a pass")?;
            let (rect, clip) = if sorted {
                out.shapes
                    .iter()
                    .flat_map(|clipped| {
                        let clip = clipped.clip_rect;
                        flat_shape(clipped.shape.clone())
                            .into_iter()
                            .map(move |shape| (shape, clip))
                    })
                    .find_map(|(shape, clip)| match shape {
                        egui::Shape::Mesh(m) if m.vertices.iter().any(|v| v.color == arrow) => {
                            Some((m.calc_bounds(), clip))
                        }
                        _ => None,
                    })
                    .ok_or(format!("{case}: no arrow"))?
            } else {
                let drawn = texts_drawn(&out);
                let (_, rect, clip) = drawn
                    .into_iter()
                    .find(|(drawn, ..)| drawn == text)
                    .ok_or(format!("{case}: not drawn"))?;
                (rect, clip)
            };
            gaps.push(if left {
                rect.left() - clip.left()
            } else {
                clip.right() - rect.right()
            });
            seen.push((rect, clip));
        }
        assert!(
            (gaps[0] - gaps[1]).abs() < 1e-3,
            "{case}: edge margin on and off: {gaps:?} {seen:?}"
        );
    }
    Ok(())
}

/// A container stating shadow layers keeps them at its corners: after the backdrop laid over
/// each corner, the layers are drawn again cut to each corner's square, under the frame's line.
#[test]
fn a_frame_with_layers_keeps_them_at_the_corners() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.list.rules]]\nstates = []\n\
         container.shadows = [{ offset_y = 1.0, blur = 2.0, color = \"#000000\" }]\n",
    );
    let r = light(&theme);
    let radius = reads::radius_of(&r.list.container(q(S::NONE, false))).ok_or("a radius")?;
    let ctx = installed(&theme);
    let backdrop = egui::Color32::from_rgb(1, 2, 3);
    let mut frame = egui::Rect::NOTHING;
    let mut out = None;
    for _ in 0..3 {
        out = Some(pass(&ctx, idle(), |ui| {
            scrolled(ui, backdrop, 0.0, &mut frame);
        }));
    }
    let out = out.ok_or("a pass")?;
    let squares: Vec<egui::Rect> = [
        frame.left_top(),
        frame.right_top(),
        frame.left_bottom(),
        frame.right_bottom(),
    ]
    .into_iter()
    .map(|c| {
        let towards = frame.center() - c;
        let inward = egui::vec2(towards.x.signum(), towards.y.signum());
        egui::Rect::from_two_pos(c, c + inward * radius)
    })
    .collect();
    let last_backdrop = out
        .shapes
        .iter()
        .rposition(|s| {
            matches!(&s.shape, egui::Shape::Mesh(m)
                if m.vertices.iter().all(|v| v.color == backdrop) && !m.vertices.is_empty())
        })
        .ok_or("the backdrop's corners")?;
    for square in &squares {
        let again = out.shapes.iter().skip(last_backdrop).any(|s| {
            matches!(&s.shape, egui::Shape::Mesh(m) if !m.vertices.is_empty())
                && (s.clip_rect.min - square.min).length() < 0.01
                && (s.clip_rect.max - square.max).length() < 0.01
        });
        assert!(again, "the layers again in the corner {square:?}");
    }
    Ok(())
}

/// From right to left the hovered leftmost title's section takes the table's top left corner in
/// the first pass its columns fill the view in, after passes they stood right of room in, and
/// leaves it in the first pass they stand right of room again (review I minor 2: decided from
/// the header the last pass drew, it stayed square for one pass).
#[test]
fn from_right_to_left_the_leftmost_titles_corner_follows_this_pass() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let hovered = reads::fill_of(&r.list.header(q(S::HOVER, false)), "test")
        .ok()
        .flatten()
        .ok_or("a hovered section's fill")?;
    let container = r.list.container(q(S::NONE, false));
    let line = reads::stroke_width_of(&container).ok_or("the container's line")?;
    let [.., left] = native_theme_egui::padding_of(&container);
    let inset = line + left.ok_or("the left padding")?;
    let ctx = installed_atlas(&atlas_of(&theme, |c| {
        use native_theme_egui::native_theme::MotionPreference;
        c.with_direction(Direction::Rtl)
            .with_motion(MotionPreference::Reduced)
    }));
    let titles = std::cell::Cell::new([egui::Rect::NOTHING; 2]);
    let frame = std::cell::Cell::new(egui::Rect::NOTHING);
    let lay = |view: f32, input: egui::RawInput| {
        pass(&ctx, input, |ui| {
            let room = ui.available_rect_before_wrap();
            let at =
                egui::Rect::from_x_y_ranges(room.right() - view..=room.right(), room.y_range());
            ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                let shown = ui.scope(|ui| {
                    Table::new(ui).show(|builder, look| {
                        let mut laid = [egui::Rect::NOTHING; 2];
                        look.columns(
                            builder.auto_shrink(false),
                            [tables::Column::initial(80.0); 2],
                        )
                        .header(look.header_height(), |mut row| {
                            look.each_col(&mut row, 2, |row, i| {
                                let text = ["Name", "Size"].get(i).copied().unwrap_or_default();
                                let rect = look.title(row, text, None).rect;
                                if let Some(title) = laid.get_mut(i) {
                                    *title = rect;
                                }
                            });
                        })
                        .body(|mut body| {
                            let _ = look.body(&mut body);
                        });
                        titles.set(laid);
                    });
                });
                frame.set(shown.response.rect);
            });
        })
    };
    for _ in 0..3 {
        let _ = lay(400.0, idle());
    }
    // the view the columns fill: as wide as the frame less the room they leave before them inside
    // its line and padding, a hair less, so that they overflow it by that
    let [_, size] = titles.get();
    let fit = frame.get().width() - (size.left() - frame.get().left() - inset) - 0.25;
    let at = egui::pos2(size.left() + 10.0, size.center().y);
    let hover = egui::RawInput {
        events: vec![egui::Event::PointerMoved(at)],
        focused: true,
        ..Default::default()
    };
    let section = |out: &egui::FullOutput| -> Result<egui::epaint::RectShape, String> {
        rects(out)
            .into_iter()
            .find(|s| s.fill == hovered && s.rect.contains(at))
            .ok_or_else(|| "no hovered section".to_owned())
    };
    for _ in 0..3 {
        let _ = lay(400.0, hover.clone());
    }
    let mut corners = Vec::new();
    let mut drawn = Vec::new();
    for view in [fit, fit, 400.0, 400.0] {
        let out = lay(view, hover.clone());
        corners.push(section(&out)?.corner_radius.nw);
        drawn.push((frame.get(), super::pixels::Picture::of(&ctx, out.shapes)));
    }
    assert!(
        corners[0] > 0 && corners[1] == corners[0] && corners[2] == 0 && corners[3] == 0,
        "{corners:?}, the view {fit}"
    );
    // and its pixels in the frame's top left corner are those of the pass after, which decides
    // from a header that filled the view too: nothing of egui_extras' header fill, rounded from
    // the last pass's header, shows past the section's arc (review J minor 3)
    let [(first, one), (second, two), ..] = drawn.as_slice() else {
        return Err("four passes".into());
    };
    assert_eq!(first, second, "the frame stands still");
    let reach = f32::from(corners[0]) + line + 2.0;
    let apart = corner_pixels_apart([one, two], first.left_top(), egui::vec2(reach, reach));
    assert!(apart.is_empty(), "{apart:?}");
    Ok(())
}

/// The pixels of the square from `corner` across `reach` points each way (a negative way
/// leftwards or upwards) in which `pictures` differ, with both.
fn corner_pixels_apart(
    [one, two]: [&super::pixels::Picture; 2],
    corner: egui::Pos2,
    reach: egui::Vec2,
) -> Vec<(egui::Pos2, egui::Color32, egui::Color32)> {
    let ppp = one.pixels_per_point;
    let steps = |reach: f32| 0..(reach.abs() * ppp).ceil() as u16;
    let ground = egui::Color32::TRANSPARENT;
    let mut apart = Vec::new();
    for y in steps(reach.y) {
        for x in steps(reach.x) {
            let step = egui::vec2(f32::from(x) + 0.5, f32::from(y) + 0.5) / ppp;
            let at = corner + egui::vec2(step.x.copysign(reach.x), step.y.copysign(reach.y));
            let (a, b) = (one.at(ground, at), two.at(ground, at));
            if a != b {
                apart.push((at, a, b));
            }
        }
    }
    apart
}

/// From left to right the hovered last title's section takes the table's top right corner in the
/// first pass its columns fill the view in, after passes they ended short of it in, and its
/// pixels there are those of the pass after: nothing of egui_extras' header fill, rounded from
/// the header the last pass drew, shows past the section's arc (review J minor 3).
#[test]
fn the_last_titles_corner_follows_this_pass_in_its_pixels() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let hovered = reads::fill_of(&r.list.header(q(S::HOVER, false)), "test")
        .ok()
        .flatten()
        .ok_or("a hovered section's fill")?;
    let container = r.list.container(q(S::NONE, false));
    let line = reads::stroke_width_of(&container).ok_or("the container's line")?;
    let [_, right, ..] = native_theme_egui::padding_of(&container);
    let inset = line + right.ok_or("the right padding")?;
    let ctx = installed_atlas(&atlas_of(&theme, |c| {
        use native_theme_egui::native_theme::MotionPreference;
        c.with_motion(MotionPreference::Reduced)
    }));
    let titles = std::cell::Cell::new([egui::Rect::NOTHING; 2]);
    let frame = std::cell::Cell::new(egui::Rect::NOTHING);
    let lay = |view: f32, input: egui::RawInput| {
        pass(&ctx, input, |ui| {
            let room = ui.available_rect_before_wrap();
            let at = egui::Rect::from_x_y_ranges(room.left()..=room.left() + view, room.y_range());
            ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                let shown = ui.scope(|ui| {
                    Table::new(ui).show(|builder, look| {
                        let mut laid = [egui::Rect::NOTHING; 2];
                        look.columns(
                            builder.auto_shrink(false),
                            [tables::Column::initial(80.0); 2],
                        )
                        .header(look.header_height(), |mut row| {
                            look.each_col(&mut row, 2, |row, i| {
                                let text = ["Name", "Size"].get(i).copied().unwrap_or_default();
                                let rect = look.title(row, text, None).rect;
                                if let Some(title) = laid.get_mut(i) {
                                    *title = rect;
                                }
                            });
                        })
                        .body(|mut body| {
                            let _ = look.body(&mut body);
                        });
                        titles.set(laid);
                    });
                });
                frame.set(shown.response.rect);
            });
        })
    };
    for _ in 0..3 {
        let _ = lay(400.0, idle());
    }
    // the view the columns fill: as wide as the frame less the room they leave after them inside
    // its line and padding, a hair less, so that they overflow it by that
    let [_, size] = titles.get();
    let fit = frame.get().width() - (frame.get().right() - size.right() - inset) - 0.25;
    let at = egui::pos2(size.right() - 10.0, size.center().y);
    let hover = egui::RawInput {
        events: vec![egui::Event::PointerMoved(at)],
        focused: true,
        ..Default::default()
    };
    let section = |out: &egui::FullOutput| -> Result<egui::epaint::RectShape, String> {
        rects(out)
            .into_iter()
            .find(|s| s.fill == hovered && s.rect.contains(at))
            .ok_or_else(|| "no hovered section".to_owned())
    };
    for _ in 0..3 {
        let _ = lay(400.0, hover.clone());
    }
    let mut corners = Vec::new();
    let mut drawn = Vec::new();
    for view in [fit, fit] {
        let out = lay(view, hover.clone());
        corners.push(section(&out)?.corner_radius.ne);
        drawn.push((frame.get(), super::pixels::Picture::of(&ctx, out.shapes)));
    }
    assert!(
        corners[0] > 0 && corners[1] == corners[0],
        "{corners:?}, the view {fit}"
    );
    let [(first, one), (second, two)] = drawn.as_slice() else {
        return Err("two passes".into());
    };
    assert_eq!(first, second, "the frame stands still");
    let reach = f32::from(corners[0]) + line + 2.0;
    let apart = corner_pixels_apart([one, two], first.right_top(), egui::vec2(-reach, reach));
    assert!(apart.is_empty(), "{apart:?}");
    Ok(())
}

/// A title before a header's last cell that is no title, a plain `TableRow::col`, keeps its label
/// as far from its cell's edge with `TableBuilder::edge_margin` off as with it on: only the
/// rightmost cell sticks out of the table (review I minor 1).
#[test]
fn a_title_before_a_plain_last_cell_keeps_its_padding_with_the_edge_margin_off() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.list]\nheader_align = \"end\"\n",
    );
    let mut gaps = Vec::new();
    for edge in [true, false] {
        let ctx = installed(&theme);
        let mut out = None;
        let mut cell = egui::Rect::NOTHING;
        for _ in 0..3 {
            out = Some(pass(&ctx, idle(), |ui| {
                Table::new(ui).show(|builder, look| {
                    builder
                        .edge_margin(edge)
                        .column(Column::exact(80.0))
                        .column(Column::exact(80.0))
                        .header(look.header_height(), |mut row| {
                            cell = look.title(&mut row, "Name", None).rect;
                            row.col(|ui| {
                                ui.label("plain");
                            });
                        })
                        .body(|mut body| {
                            let _ = look.body(&mut body);
                        });
                });
            }));
        }
        let drawn = texts_drawn(&out.ok_or("a pass")?);
        let (_, label, _) = drawn
            .into_iter()
            .find(|(text, ..)| text == "Name")
            .ok_or("the title is not drawn")?;
        gaps.push(cell.right() - label.right());
    }
    assert!(
        gaps.windows(2).all(|two| (two[0] - two[1]).abs() < 1e-3),
        "edge margin on and off: {gaps:?}"
    );
    Ok(())
}

/// From right to left a table with `TableBuilder::edge_margin` off stands still from one pass to
/// the next, shrunk to its columns or not, and where it does not shrink, its own right edge is the
/// view's, its first column's cell sticking out beyond it by its margin, as the last column's at
/// the left from left to right (it walked left by its two edge margins in every pass, found with
/// review I should-fix 4).
#[test]
fn from_right_to_left_a_table_with_the_edge_margin_off_stands_still() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    use native_theme_egui::{NativeThemeUiExt as _, Role, RoleVariant};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let settled = |shrink: bool, edge: bool| {
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
        let mut passes = Vec::new();
        let mut margin = 0.0;
        for _ in 0..8 {
            let mut titles = [egui::Rect::NOTHING; 2];
            let _ = pass(&ctx, idle(), |ui| {
                margin = ui
                    .native_scope(Role::List, RoleVariant::Normal, |ui| {
                        f32::from(ui.visuals().table.cell_margin.right)
                    })
                    .inner;
                Table::new(ui).show(|builder, look| {
                    let builder = builder.edge_margin(edge).auto_shrink(shrink);
                    look.columns(builder, [tables::Column::initial(80.0); 2])
                        .header(look.header_height(), |mut row| {
                            look.each_col(&mut row, 2, |row, i| {
                                let text = ["Name", "Size"].get(i).copied().unwrap_or_default();
                                let rect = look.title(row, text, None).rect;
                                if let Some(title) = titles.get_mut(i) {
                                    *title = rect;
                                }
                            });
                        })
                        .body(|mut body| {
                            let rows = look.body(&mut body);
                            body.row(look.row_height(), |row| {
                                let _ = rows.row(row, false, |row| {
                                    look.each_col(row, 2, |row, _| {
                                        row.col(|ui| {
                                            ui.label("cell");
                                        });
                                    });
                                });
                            });
                        });
                });
            });
            passes.push(titles);
        }
        (passes, margin)
    };
    for shrink in [true, false] {
        let (on, _) = settled(shrink, true);
        let (off, margin) = settled(shrink, false);
        for (edge, passes) in [(true, &on), (false, &off)] {
            let rest = passes.get(3..).unwrap_or_default();
            assert!(
                rest.windows(2).all(|two| two[0] == two[1]),
                "shrunk {shrink}, edge margin {edge}: {passes:?}"
            );
        }
        if !shrink {
            let (on, off) = (on.last().ok_or("a pass")?, off.last().ok_or("a pass")?);
            assert!(
                (off[0].right() - margin - on[0].right()).abs() < 1e-3,
                "the right edge: {on:?} {off:?}, margin {margin}"
            );
        }
    }
    Ok(())
}

/// With `TableBuilder::edge_margin` off the edge cells' margins stick out of the table: no row
/// fill reaches past the frame's line, and the section of the hovered last title, a column that
/// takes the room the others leave, ends at the frame's padding, as egui_extras trims the last
/// column's fills (`StripLayout::add`; review G should-fix 3).
#[test]
fn with_the_edge_margin_off_no_fill_sticks_out() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let lit = reads::fill_of(&r.list.highlight(q(S::SELECTED, false)), "test")
        .ok()
        .flatten()
        .ok_or("a selected row's fill")?;
    let hovered = reads::fill_of(&r.list.header(q(S::HOVER, false)), "test")
        .ok()
        .flatten()
        .ok_or("a hovered section's fill")?;
    let container = r.list.container(q(S::NONE, false));
    let width = reads::stroke_width_of(&container).unwrap_or(0.0);
    let [_, padding, ..] = native_theme_egui::padding_of(&container);
    let padding = padding.ok_or("the container's right padding")?;
    let ctx = installed(&theme);
    let frame = std::cell::Cell::new(egui::Rect::NOTHING);
    let last = std::cell::Cell::new(egui::Rect::NOTHING);
    let lay = |input| {
        pass(&ctx, input, |ui| {
            let rect = ui
                .scope(|ui| {
                    Table::new(ui).focused(true).show(|builder, look| {
                        builder
                            .edge_margin(false)
                            .column(Column::exact(80.0))
                            .column(Column::remainder())
                            .header(look.header_height(), |mut row| {
                                let _ = look.title(&mut row, "a", None);
                                last.set(look.title(&mut row, "b", None).rect);
                            })
                            .body(|mut body| {
                                let rows = look.body(&mut body);
                                for _ in 0..3 {
                                    body.row(look.row_height(), |row| {
                                        let _ = rows.row(row, true, |row| {
                                            for text in ["a", "b"] {
                                                row.col(|ui| {
                                                    ui.label(text);
                                                });
                                            }
                                        });
                                    });
                                }
                            });
                    });
                })
                .response
                .rect;
            frame.set(rect);
        })
    };
    for _ in 0..3 {
        let _ = lay(idle());
    }
    let mut out = None;
    for _ in 0..2 {
        out = Some(lay(moved(last.get().center())));
    }
    let last = last.get();
    let shapes = rects(&out.ok_or("a pass")?);
    let inside = frame.get().shrink(width);
    let fills: Vec<egui::Rect> = shapes
        .iter()
        .filter(|s| s.fill == lit)
        .map(|s| s.rect)
        .collect();
    assert_eq!(fills.len(), 3, "three rows");
    for fill in fills {
        assert!(
            inside.expand(1e-3).contains_rect(fill),
            "{fill:?} sticks out of {inside:?}"
        );
    }
    let section = shapes
        .iter()
        .find(|s| s.fill == hovered && s.rect.min == last.min)
        .ok_or("the hovered last title's section")?;
    let room = inside.right() - padding;
    assert!(
        section.rect.right() <= room + 1e-3,
        "{:?} sticks out of the room ending at {room}",
        section.rect
    );
    Ok(())
}

/// Without an atlas `Table::striped` stripes egui_extras' own table.
#[test]
fn without_an_atlas_striped_is_egui_extras_own() {
    let draw = |ours: bool| {
        let ctx = bare();
        let mut out = None;
        for _ in 0..3 {
            out = Some(pass(&ctx, idle(), |ui| {
                let add = |builder: egui_extras::TableBuilder<'_>, height: f32| {
                    builder.column(Column::exact(80.0)).body(|mut body| {
                        for i in 0..4 {
                            body.row(height, |mut row| {
                                row.col(|ui| {
                                    ui.label(format!("row {i}"));
                                });
                            });
                        }
                    });
                };
                if ours {
                    Table::new(ui)
                        .striped(true)
                        .show(|builder, look| add(builder, look.row_height()));
                } else {
                    let height = ui.spacing().interact_size.y;
                    add(egui_extras::TableBuilder::new(ui).striped(true), height);
                }
            }));
        }
        out.map(|o| flat(&o.shapes)).unwrap_or_default()
    };
    let (ours, own) = (draw(true), draw(false));
    assert_eq!(ours, own);
    assert!(
        own.iter()
            .any(|s| matches!(s, egui::Shape::Rect(r) if r.fill != egui::Color32::TRANSPARENT)),
        "egui_extras' stripes"
    );
}

/// A selected row across two clipped columns is one highlight, whole across both cells.
#[test]
fn a_highlight_across_clipped_columns_is_whole() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let lit = reads::fill_of(&r.list.highlight(q(S::SELECTED, false)), "test")
        .ok()
        .flatten()
        .ok_or("a selected row's fill")?;
    let ctx = installed(&theme);
    let mut cells = Vec::new();
    let mut out = None;
    for _ in 0..3 {
        cells.clear();
        out = Some(pass(&ctx, idle(), |ui| {
            Table::new(ui).focused(true).show(|builder, look| {
                builder
                    .column(Column::exact(40.0).clip(true))
                    .column(Column::exact(40.0).clip(true))
                    .body(|mut body| {
                        let rows = look.body(&mut body);
                        body.row(look.row_height(), |row| {
                            let _ = rows.row(row, true, |row| {
                                for text in ["a long text cut short", "another long one"] {
                                    cells.push(
                                        row.col(|ui| {
                                            ui.label(text);
                                        })
                                        .1
                                        .rect,
                                    );
                                }
                            });
                        });
                    });
            });
        }));
    }
    let fills: Vec<egui::Rect> = rects(&out.ok_or("a pass")?)
        .into_iter()
        .filter(|s| s.fill == lit)
        .map(|s| s.rect)
        .collect();
    let (first, second) = (
        cells.first().ok_or("a cell")?,
        cells.get(1).ok_or("a cell")?,
    );
    assert_eq!(fills.len(), 1, "one highlight: {fills:?}");
    let fill = fills.first().ok_or("a fill")?;
    assert_eq!((fill.left(), fill.right()), (first.left(), second.right()));
    Ok(())
}

/// A hovered button in a cell has the list scope's hovered text colour, and a dragged resize
/// line the splitter's pressed colour (`splitter.handle(PRESSED)`).
#[test]
fn a_hovered_button_keeps_the_callers_colour_and_the_resize_line_the_splitters() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let mut own = None;
    let mut splitter = None;
    let _ = pass(&ctx, idle(), |ui| {
        ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
            own = Some(ui.visuals().widgets.hovered.fg_stroke.color);
        });
        ui.native_scope(Role::Splitter, RoleVariant::Normal, |ui| {
            splitter = Some(ui.visuals().widgets.active.fg_stroke);
        });
    });
    let (own, splitter) = (
        own.ok_or("the list scope")?,
        splitter.ok_or("the splitter")?,
    );
    let button = std::cell::Cell::new(egui::Rect::NOTHING);
    let edge = std::cell::Cell::new(0.0_f32);
    let draw = |ctx: &egui::Context, input: egui::RawInput| {
        pass(ctx, input, |ui| {
            Table::new(ui).show(|builder, look| {
                builder
                    .resizable(true)
                    .column(Column::initial(80.0))
                    .column(Column::initial(80.0))
                    .body(|mut body| {
                        let rows = look.body(&mut body);
                        body.row(look.row_height(), |row| {
                            let _ = rows.row(row, false, |row| {
                                let (_, cell) = row.col(|ui| {
                                    button.set(ui.button("Press").rect);
                                });
                                edge.set(cell.rect.right());
                                row.col(|ui| {
                                    ui.label("b");
                                });
                            });
                        });
                    });
            });
        })
    };
    for _ in 0..3 {
        let _ = draw(&ctx, idle());
    }
    let hover = egui::RawInput {
        events: vec![egui::Event::PointerMoved(button.get().center())],
        focused: true,
        ..Default::default()
    };
    let _ = draw(&ctx, hover.clone());
    let out = draw(&ctx, hover);
    let text = flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == "Press" => {
            Some(t.override_text_color.unwrap_or(t.fallback_color))
        }
        _ => None,
    });
    assert_eq!(text, Some(own), "the hovered button's text");
    let line = egui::pos2(edge.get() + 1.0, button.get().center().y);
    let _ = draw(&ctx, pointer(line, true));
    let mut out = draw(
        &ctx,
        egui::RawInput {
            events: vec![egui::Event::PointerMoved(line + egui::vec2(1.0, 0.0))],
            focused: true,
            ..Default::default()
        },
    );
    for _ in 0..2 {
        out = draw(&ctx, idle());
    }
    let dragged = flat(&out.shapes)
        .into_iter()
        .any(|s| matches!(s, egui::Shape::LineSegment { stroke, .. } if stroke == splitter));
    assert!(
        dragged,
        "the dragged resize line in the splitter's pressed colour"
    );
    Ok(())
}

/// The resize line of a table whose header draws its own line between two titles starts below
/// the header and the line under it, and ends at the table's bottom as egui_extras draws it;
/// without that header line, it crosses the header as egui_extras draws it.
#[test]
fn a_resize_line_starts_below_the_header() -> TestResult {
    let kde = NtTheme::preset(Preset::KdeBreeze);
    // adwaita states no line between two titles, its width or its fill: no line of the
    // header's own; its grid given kde-breeze's width
    let unlined = patched_theme(Preset::Adwaita, "[widgets.list]\ngrid_width = 1.0\n");
    let width = light(&unlined)
        .list
        .header_separator(q(S::NONE, false))
        .min_size[0];
    assert_eq!(width, None, "adwaita states no width");
    resize_line(&kde, false)?;
    resize_line(&unlined, true)
}

/// The dragged resize line of `theme`'s table of two columns and a header: whether it `crosses`
/// the header.
fn resize_line(theme: &NtTheme, crosses: bool) -> TestResult {
    let ctx = installed(theme);
    let edge = std::cell::Cell::new(egui::Pos2::ZERO);
    let header = std::cell::Cell::new(egui::Rect::NOTHING);
    let draw = |input: egui::RawInput| {
        pass(&ctx, input, |ui| {
            Table::new(ui).resizable(true).show(|builder, look| {
                builder
                    .column(Column::initial(80.0))
                    .column(Column::initial(80.0))
                    .header(look.header_height(), |mut row| {
                        header.set(look.title(&mut row, "Name", None).rect);
                        look.title(&mut row, "Size", None);
                    })
                    .body(|mut body| {
                        let rows = look.body(&mut body);
                        body.row(look.row_height(), |row| {
                            let _ = rows.row(row, false, |row| {
                                let (_, cell) = row.col(|ui| {
                                    ui.label("a");
                                });
                                edge.set(cell.rect.right_center());
                                row.col(|ui| {
                                    ui.label("b");
                                });
                            });
                        });
                    });
            });
        })
    };
    for _ in 0..3 {
        let _ = draw(idle());
    }
    let line = edge.get() + egui::vec2(1.0, 0.0);
    let _ = draw(pointer(line, true));
    let mut out = draw(idle());
    for _ in 0..2 {
        out = draw(idle());
    }
    let lines: Vec<[egui::Pos2; 2]> = flat(&out.shapes)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::LineSegment { points, .. } if points[0].x == points[1].x => Some(points),
            _ => None,
        })
        .filter(|[top, bottom]| bottom.y - top.y > 10.0 && bottom.y > edge.get().y)
        .collect();
    assert!(
        lines.iter().any(|[top, _]| (top.x - line.x).abs() < 2.0),
        "no resize line"
    );
    // the last column's own resize line at the far edge, and no grid line beside it
    let far = lines.iter().map(|[top, _]| top.x).fold(f32::MIN, f32::max);
    let at_far = lines.iter().filter(|[top, _]| far - top.x < 2.0).count();
    assert_eq!(at_far, 1, "{lines:?}");
    let header = header.get();
    for [top, _] in lines {
        if crosses {
            assert!(top.y <= header.top(), "from {} across {header:?}", top.y);
        } else {
            assert!(
                top.y >= header.bottom() && top.y <= header.bottom() + 1.5,
                "from {} below {header:?}",
                top.y
            );
        }
    }
    Ok(())
}

/// A table without columns answers each row with an empty place, adding no cell (egui_extras
/// would log or panic at a cell past its columns).
#[test]
fn a_table_without_columns_adds_no_cell() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let mut answered = Vec::new();
    let _ = pass(&ctx, idle(), |ui| {
        Table::new(ui).show(|builder, look| {
            builder.body(|mut body| {
                let rows = look.body(&mut body);
                body.row(look.row_height(), |row| {
                    answered.push(rows.row(row, false, |_| {}).rect);
                });
            });
        });
    });
    assert_eq!(answered.len(), 1);
    assert!(answered.iter().all(|r| r.area() == 0.0));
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

/// From right to left (kde-more.md K246) the application's first column stands at the right as
/// wide as it gave it, `each_col` hands it its own indices, a cell's text stands at its cell's
/// right, and a sorted title's arrow at its section's left.
#[test]
fn from_right_to_left_the_first_column_stands_at_the_right() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for direction in [Direction::Ltr, Direction::Rtl] {
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let mut laid = Vec::new();
        let mut out = None;
        for _ in 0..3 {
            laid.clear();
            out = Some(pass(&ctx, idle(), |ui| {
                Table::new(ui).show(|builder, look| {
                    let names = ["Name", "Size"];
                    let columns = [tables::Column::exact(60.0), tables::Column::exact(100.0)];
                    look.columns(builder, columns)
                        .header(look.header_height(), |mut row| {
                            look.each_col(&mut row, 2, |row, i| {
                                let text = names.get(i).copied().unwrap_or_default();
                                let sorted = (i == 0).then_some(Sort::Ascending);
                                let title = look.title(row, text, sorted);
                                laid.push((i, title.rect));
                            });
                        })
                        .body(|mut body| {
                            let rows = look.body(&mut body);
                            body.row(look.row_height(), |row| {
                                let _ = rows.row(row, false, |row| {
                                    look.each_col(row, 2, |row, i| {
                                        row.col(|ui| {
                                            ui.label(format!("cell {i}"));
                                        });
                                    });
                                });
                            });
                        });
                });
            }));
        }
        let out = out.ok_or("no pass")?;
        let rtl = direction == Direction::Rtl;
        let order: Vec<usize> = laid.iter().map(|(i, _)| *i).collect();
        assert_eq!(order, if rtl { [1, 0] } else { [0, 1] }, "{direction:?}");
        let place = |index: usize| {
            laid.iter()
                .find(|(i, _)| *i == index)
                .map(|(_, rect)| *rect)
                .ok_or(format!("no title {index}"))
        };
        let (first, second) = (place(0)?, place(1)?);
        assert_eq!(first.center().x > second.center().x, rtl, "{direction:?}");
        assert!(
            first.width() < second.width(),
            "{direction:?}: {first:?} {second:?}"
        );
        // the cell's text at its leading side
        let text = painted_text(&out, "cell 0")?;
        let at = text.galley.rect.translate(text.pos.to_vec2());
        let near_right = first.right() - at.right() < at.left() - first.left();
        assert_eq!(near_right, rtl, "{direction:?}: {at:?} in {first:?}");
        // the arrow at the section's trailing side, left of its middle from right to left
        let arrow = flat(&out.shapes)
            .into_iter()
            .filter(|s| !matches!(s, egui::Shape::Text(_) | egui::Shape::Rect(_)))
            .map(|s| s.visual_bounding_rect())
            .find(|rect| rect.is_positive() && first.contains_rect(*rect))
            .ok_or(format!("{direction:?}: no arrow"))?;
        assert_eq!(arrow.center().x < first.center().x, rtl, "{direction:?}");
    }
    Ok(())
}

/// A table of two `columns` titled "Name" and "Size", which does not shrink to them, in `ui`:
/// the titles' rectangles in the application's order.
fn titled(ui: &mut egui::Ui, columns: [tables::Column; 2]) -> [egui::Rect; 2] {
    laid(ui, columns).0
}

/// [`titled`], and the columns' inner widths egui_extras laid them at, in the application's
/// order.
fn laid(ui: &mut egui::Ui, columns: [tables::Column; 2]) -> ([egui::Rect; 2], Vec<f32>) {
    laid_as(ui, columns, Setup::default(), false)
}

/// What a test gives a [`Table`] beside its columns.
#[derive(Clone, Copy, Debug, Default)]
struct Setup {
    /// [`Table::resizable`].
    resizable: Option<bool>,
    /// [`Table::id_salt`].
    salt: Option<&'static str>,
    /// Whether a label stands before the table.
    label: bool,
    /// `TableBuilder::vscroll`.
    vscroll: Option<bool>,
    /// [`Table::vscroll`].
    told: Option<bool>,
    /// [`Table::in_horizontal_scroll_area`].
    across: bool,
    /// Whether the horizontal `ScrollArea` [`scrolled_in`] lays the table in is not `animated`.
    still: bool,
    /// Whether [`scrolled_in`] lays the table indented in its `ScrollArea` (`Ui::indent`).
    indent: bool,
    /// The `ScrollArea::content_margin` [`scrolled_in`] gives its area, where given; the style's
    /// where not.
    margin: Option<i8>,
    /// Whether the body row is selected.
    selected: bool,
}

/// [`laid`] with `setup`, its widths reset ([`Look::reset`]) where `reset` says so.
fn laid_as(
    ui: &mut egui::Ui,
    columns: [tables::Column; 2],
    setup: Setup,
    reset: bool,
) -> ([egui::Rect; 2], Vec<f32>) {
    let (titles, widths, _) = laid_with_cells(ui, columns, setup, reset);
    (titles, widths)
}

/// [`laid_as`], and the rectangles the body row's cells' contents were laid in this pass, in the
/// application's order: a title's and a cell's response hold the last pass's.
fn laid_with_cells(
    ui: &mut egui::Ui,
    columns: [tables::Column; 2],
    setup: Setup,
    reset: bool,
) -> ([egui::Rect; 2], Vec<f32>, [egui::Rect; 2]) {
    let mut titles = [egui::Rect::NOTHING; 2];
    let mut cells = [egui::Rect::NOTHING; 2];
    let mut widths = Vec::new();
    if setup.label {
        ui.label("before");
    }
    let mut table = Table::new(ui);
    if let Some(resizable) = setup.resizable {
        table = table.resizable(resizable);
    }
    if setup.across {
        table = table.in_horizontal_scroll_area(true);
    }
    if let Some(vscroll) = setup.told {
        table = table.vscroll(vscroll);
    }
    if let Some(salt) = setup.salt {
        table = table.id_salt(salt);
    }
    table.show(|builder, look| {
        if reset {
            look.reset(&builder);
        }
        let builder = match setup.vscroll {
            Some(vscroll) => builder.vscroll(vscroll),
            None => builder,
        };
        look.columns(builder.auto_shrink(false), columns)
            .header(look.header_height(), |mut row| {
                look.each_col(&mut row, 2, |row, i| {
                    let text = ["Name", "Size"].get(i).copied().unwrap_or_default();
                    let rect = look.title(row, text, None).rect;
                    if let Some(title) = titles.get_mut(i) {
                        *title = rect;
                    }
                });
            })
            .body(|mut body| {
                widths = body.widths().to_vec();
                if look.right_to_left() {
                    widths.reverse();
                }
                let rows = look.body(&mut body);
                body.row(look.row_height(), |row| {
                    let _ = rows.row(row, setup.selected, |row| {
                        look.each_col(row, 2, |row, i| {
                            let (used, _) = row.col(|ui| {
                                ui.label("cell");
                            });
                            if let Some(cell) = cells.get_mut(i) {
                                *cell = used;
                            }
                        });
                    });
                });
            });
    });
    (titles, widths, cells)
}

/// A table of `columns` in kde-breeze, laid pass by pass.
struct Mirrored {
    ctx: egui::Context,
    columns: [tables::Column; 2],
    /// The view's width, at the window's right edge; the window's where `None`.
    view: Option<f32>,
    setup: std::cell::Cell<Setup>,
    /// Whether the next pass resets the widths.
    reset: std::cell::Cell<bool>,
}

impl Mirrored {
    /// From right to left.
    fn of(columns: [tables::Column; 2]) -> Self {
        Self::read(native_theme_egui::native_theme::Direction::Rtl, columns)
    }

    /// Read in `direction`.
    fn read(
        direction: native_theme_egui::native_theme::Direction,
        columns: [tables::Column; 2],
    ) -> Self {
        Self::in_view(direction, columns, None)
    }

    /// Read in `direction`, in a view `view` wide where given.
    fn in_view(
        direction: native_theme_egui::native_theme::Direction,
        columns: [tables::Column; 2],
        view: Option<f32>,
    ) -> Self {
        Self::themed(
            &NtTheme::preset(Preset::KdeBreeze),
            direction,
            columns,
            view,
        )
    }

    /// [`Mirrored::in_view`] in `theme`.
    fn themed(
        theme: &NtTheme,
        direction: native_theme_egui::native_theme::Direction,
        columns: [tables::Column; 2],
        view: Option<f32>,
    ) -> Self {
        Self::set_up(theme, direction, columns, view, Setup::default())
    }

    /// [`Mirrored::themed`] with `setup`.
    fn set_up(
        theme: &NtTheme,
        direction: native_theme_egui::native_theme::Direction,
        columns: [tables::Column; 2],
        view: Option<f32>,
        setup: Setup,
    ) -> Self {
        let ctx = installed_atlas(&atlas_of(theme, |c| c.with_direction(direction)));
        let table = Self {
            ctx,
            columns,
            view,
            setup: std::cell::Cell::new(setup),
            reset: std::cell::Cell::new(false),
        };
        for _ in 0..3 {
            let _ = table.titles(idle());
        }
        table
    }

    /// Reads kde-breeze in `direction` from the next pass.
    fn turn(&self, direction: native_theme_egui::native_theme::Direction) {
        let theme = NtTheme::preset(Preset::KdeBreeze);
        atlas_of(&theme, |c| c.with_direction(direction)).install(&self.ctx);
    }

    /// The table in `ui`, in its view.
    fn lay(&self, ui: &mut egui::Ui) -> ([egui::Rect; 2], Vec<f32>) {
        let (setup, reset) = (self.setup.get(), self.reset.take());
        let Some(width) = self.view else {
            return laid_as(ui, self.columns, setup, reset);
        };
        let room = ui.available_rect_before_wrap();
        let view = egui::Rect::from_x_y_ranges(room.right() - width..=room.right(), room.y_range());
        ui.scope_builder(egui::UiBuilder::new().max_rect(view), |ui| {
            laid_as(ui, self.columns, setup, reset)
        })
        .inner
    }

    /// The titles one pass with `input` lays, and its output.
    fn pass(&self, input: egui::RawInput) -> ([egui::Rect; 2], egui::FullOutput) {
        let mut titles = [egui::Rect::NOTHING; 2];
        let out = pass(&self.ctx, input, |ui| titles = self.lay(ui).0);
        (titles, out)
    }

    fn titles(&self, input: egui::RawInput) -> [egui::Rect; 2] {
        self.pass(input).0
    }

    /// The titles one pass with `input` lays, and the columns' inner widths.
    fn laid(&self, input: egui::RawInput) -> ([egui::Rect; 2], Vec<f32>) {
        let mut out = ([egui::Rect::NOTHING; 2], Vec::new());
        let _ = pass(&self.ctx, input, |ui| out = self.lay(ui));
        out
    }

    /// Presses at `from`, moves `by` across in three steps, and holds there: the titles of five
    /// passes while held. The pointer is released after.
    fn drag(&self, from: egui::Pos2, by: f32) -> Vec<[egui::Rect; 2]> {
        self.drag_laid(from, by)
            .into_iter()
            .map(|(titles, _)| titles)
            .collect()
    }

    /// [`Mirrored::drag`], with the columns' inner widths of each pass held.
    fn drag_laid(&self, from: egui::Pos2, by: f32) -> Vec<([egui::Rect; 2], Vec<f32>)> {
        let _ = self.titles(moved(from));
        let _ = self.titles(pointer(from, true));
        for step in [1.0, 2.0, 3.0] {
            let _ = self.titles(moved(from + egui::vec2(by * step / 3.0, 0.0)));
        }
        let held = (0..5).map(|_| self.laid(idle())).collect();
        let to = from + egui::vec2(by, 0.0);
        let _ = self.titles(pointer(to, false));
        for _ in 0..2 {
            let _ = self.titles(idle());
        }
        held
    }
}

/// From right to left (kde-more.md K246) each resizable column's handle stands at its left
/// edge, its logical end, in egui_extras' cursor: dragging it resizes that column with its right
/// edge fixed, the other keeping its width, and holding it still holds the widths pass after
/// pass. The application's indices stay with their columns.
#[test]
fn from_right_to_left_each_handle_resizes_the_column_at_its_right() -> TestResult {
    let column = tables::Column::initial(60.0).resizable(true);
    let table = Mirrored::of([column, column]);
    let [first, second] = table.titles(idle());
    assert!(first.left() > second.right(), "{first:?} {second:?}");
    // the first column's handle: in the gap between the two, at the first's left
    let line = egui::pos2(0.5 * (first.left() + second.right()), first.center().y);
    let (_, out) = table.pass(moved(line));
    assert_eq!(
        out.platform_output.cursor_icon,
        egui::CursorIcon::ResizeColumn,
        "the hovered handle's cursor"
    );
    let held = table.drag(line, -10.0);
    for [one, two] in &held {
        assert_eq!(one.right(), first.right(), "the first's right edge");
        assert_eq!(one.width(), first.width() + 10.0, "the first, held");
        assert_eq!(two.width(), second.width(), "the second, held");
        assert_eq!(two.right(), second.right() - 10.0, "the second moved left");
    }
    // the second column's handle: the table's left edge, the second's left
    let [first, second] = table.titles(idle());
    let edge = egui::pos2(second.left(), second.center().y);
    let held = table.drag(edge, -10.0);
    for [one, two] in &held {
        assert_eq!(*one, first, "the first stays");
        assert_eq!(two.right(), second.right(), "the second's right edge");
        assert_eq!(two.width(), second.width() + 10.0, "the second, held");
    }
    Ok(())
}

/// From right to left a handle's drag keeps its column in the column's range, both ways.
#[test]
fn from_right_to_left_a_handle_keeps_its_column_in_its_range() {
    let column = tables::Column::initial(60.0)
        .range(50.0..=70.0)
        .resizable(true);
    let table = Mirrored::of([column, tables::Column::initial(60.0)]);
    let [first, second] = table.titles(idle());
    let line = egui::pos2(0.5 * (first.left() + second.right()), first.center().y);
    let held = table.drag(line, -30.0);
    let wide = held.last().map(|[one, _]| *one);
    assert_eq!(wide.map(|one| one.width()), Some(first.width() + 10.0));
    let [first, second] = table.titles(idle());
    let line = egui::pos2(0.5 * (first.left() + second.right()), first.center().y);
    let held = table.drag(line, 40.0);
    let narrow = held.last().map(|[one, _]| *one);
    assert_eq!(narrow.map(|one| one.width()), Some(first.width() - 20.0));
    assert_eq!(narrow.map(|one| one.right()), Some(first.right()));
}

/// From right to left a handle dragged far past its column's contents, a column without `clip`,
/// narrows it as egui_extras narrows such a column dragged from left to right: while held to its
/// allowance below what its cells use, let go back to them (egui_extras-0.38.0 `src/table.rs`,
/// `Table::body`, `max_shrinkage_per_frame`), the column's right edge where it was all along
/// (review D must-fix 1).
#[test]
fn from_right_to_left_a_column_narrowed_past_its_contents_keeps_its_right_edge() {
    use native_theme_egui::native_theme::Direction;
    let column = tables::Column::initial(60.0).resizable(true);
    let other = tables::Column::initial(60.0);
    let narrowed = |direction: Direction| {
        let table = Mirrored::read(direction, [column, other]);
        let [first, second] = table.titles(idle());
        let (line, by) = if direction == Direction::Rtl {
            let x = 0.5 * (first.left() + second.right());
            (egui::pos2(x, first.center().y), 55.0)
        } else {
            let x = 0.5 * (first.right() + second.left());
            (egui::pos2(x, first.center().y), -55.0)
        };
        let held = table.drag_laid(line, by);
        let rest = table.laid(idle());
        (first, held, rest)
    };
    let (first, held, rest) = narrowed(Direction::Rtl);
    for ([one, _], _) in &held {
        assert_eq!(one.right(), first.right(), "the right edge, held");
    }
    assert_eq!(rest.0[0].right(), first.right(), "the right edge, let go");
    let (_, ltr_held, ltr_rest) = narrowed(Direction::Ltr);
    let width = |held: &[([egui::Rect; 2], Vec<f32>)]| {
        held.last().and_then(|(_, widths)| widths.first().copied())
    };
    assert_eq!(width(&held), width(&ltr_held), "held");
    assert_eq!(rest.1.first(), ltr_rest.1.first(), "let go");
    assert!(
        width(&held).is_some_and(|held| rest.1.first().is_some_and(|rest| held < *rest)),
        "{held:?} {rest:?}"
    );
}

/// The first column's handle of a right-to-left table, between it and the second.
fn first_handle([first, second]: [egui::Rect; 2]) -> egui::Pos2 {
    egui::pos2(0.5 * (first.left() + second.right()), first.center().y)
}

/// From right to left a resting handle between two columns draws no line over the column line
/// egui_extras draws there in the same stroke, which a translucent grid colour would show
/// darker; held it draws the splitter's over it (review D should-fix 3).
#[test]
fn from_right_to_left_a_resting_handle_draws_no_second_line() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let grid = egui::Color32::from_rgba_unmultiplied(0, 128, 0, 128);
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.list]\ngrid_color = \"#00800080\"\n",
    );
    let column = tables::Column::initial(60.0).resizable(true);
    let table = Mirrored::themed(&theme, Direction::Rtl, [column, column], None);
    let (titles, _) = table.pass(idle());
    // between the two, and at the far edge, the second's left (kde-more.md K256)
    let edge = egui::pos2(titles[1].left(), titles[1].center().y);
    for line in [first_handle(titles), edge] {
        let lines = |out: &egui::FullOutput| {
            flat(&out.shapes)
                .into_iter()
                .filter_map(|shape| match shape {
                    egui::Shape::LineSegment { points, stroke }
                        if points[0].x == points[1].x && (points[0].x - line.x).abs() < 1.0 =>
                    {
                        Some(stroke.color)
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let (_, out) = table.pass(idle());
        assert_eq!(
            lines(&out),
            [grid],
            "{line:?} at rest, the column line alone"
        );
        let _ = table.pass(moved(line));
        let _ = table.pass(pointer(line, true));
        let (_, out) = table.pass(idle());
        let held = lines(&out);
        let _ = table.pass(pointer(line, false));
        for _ in 0..2 {
            let _ = table.pass(idle());
        }
        assert!(
            held.len() == 2 && held.contains(&grid),
            "{line:?}: {held:?}"
        );
    }
    Ok(())
}

/// From right to left a resting handle is the column line where the theme states no grid width
/// as well (decision §12): under adwaita, whose column line is egui_extras' own `Stroke::NONE`,
/// it draws no line of egui's resting resize stroke, between two columns or at the table's edge.
#[test]
fn from_right_to_left_under_none_a_resting_handle_is_the_column_line() {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::Adwaita);
    let column = tables::Column::initial(60.0).resizable(true);
    let table = Mirrored::themed(&theme, Direction::Rtl, [column, column], None);
    let (titles, _) = table.pass(idle());
    let (_, out) = table.pass(idle());
    for line in [first_handle(titles).x, titles[1].left()] {
        let drawn = flat(&out.shapes)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::LineSegment { points, stroke }
                    if points[0].x == points[1].x && (points[0].x - line).abs() < 1.0 =>
                {
                    Some(stroke)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(drawn, [], "{line} at rest");
    }
}

/// A table of `columns` in `ctx` with `setup`, in a horizontal `ScrollArea` 200 wide at the
/// window's right edge, scrolled to `offset` in this pass where given: its titles in the
/// application's order and the scroll area's view.
fn scrolled_across(
    ctx: &egui::Context,
    columns: [tables::Column; 2],
    setup: Setup,
    offset: Option<f32>,
) -> ([egui::Rect; 2], egui::Rect) {
    scrolled_with(ctx, columns, setup, offset, idle())
}

/// [`scrolled_across`] in a pass with `input`.
fn scrolled_with(
    ctx: &egui::Context,
    columns: [tables::Column; 2],
    setup: Setup,
    offset: Option<f32>,
    input: egui::RawInput,
) -> ([egui::Rect; 2], egui::Rect) {
    let in_view = scrolled_in(ctx, columns, setup, (offset, 200.0), input);
    (in_view.titles, in_view.view)
}

/// What one pass of [`scrolled_in`] laid.
struct InView {
    /// The titles, in the application's order, as their responses hold them: the last pass's.
    titles: [egui::Rect; 2],
    /// The body row's cells' contents, in the application's order, as this pass laid them.
    cells: [egui::Rect; 2],
    /// The scroll area's view.
    view: egui::Rect,
    /// The room the table was laid in, in the area's content.
    room: egui::Rect,
    out: egui::FullOutput,
}

/// [`scrolled_with`] in a view `width` wide, scrolled to `offset` where given.
fn scrolled_in(
    ctx: &egui::Context,
    columns: [tables::Column; 2],
    setup: Setup,
    (offset, width): (Option<f32>, f32),
    input: egui::RawInput,
) -> InView {
    let mut laid = ([egui::Rect::NOTHING; 2], [egui::Rect::NOTHING; 2]);
    let mut view = egui::Rect::NOTHING;
    let mut room = egui::Rect::NOTHING;
    let out = pass(ctx, input, |ui| {
        let window = ui.available_rect_before_wrap();
        let at =
            egui::Rect::from_x_y_ranges(window.right() - width..=window.right(), window.y_range());
        ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
            let mut area = egui::ScrollArea::horizontal()
                .id_salt("across")
                .animated(!setup.still);
            if let Some(offset) = offset {
                area = area.horizontal_scroll_offset(offset);
            }
            if let Some(margin) = setup.margin {
                area = area.content_margin(egui::Margin::same(margin));
            }
            let mut table = |ui: &mut egui::Ui| {
                room = ui.available_rect_before_wrap();
                let (titles, _, cells) = laid_with_cells(ui, columns, setup, false);
                (titles, cells)
            };
            let shown = area.show(ui, |ui| {
                if setup.indent {
                    ui.indent("indent", |ui| table(ui)).inner
                } else {
                    table(ui)
                }
            });
            laid = shown.inner;
            view = shown.inner_rect;
        });
    });
    InView {
        titles: laid.0,
        cells: laid.1,
        view,
        room,
        out,
    }
}

/// From right to left a table wider than the view of the horizontal `ScrollArea` it stands in
/// ([`Table::in_horizontal_scroll_area`]) shows its first column at the view's right edge, where a
/// table that fits stands, and scrolled to the area's start its last column at the view's left
/// edge, where a table that fits begins from left to right: every column is reached. Without it
/// the overflow at the left is reached at no offset (review E should-fix 4).
#[test]
fn from_right_to_left_a_table_in_a_horizontal_scroll_area_is_reached_whole() {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let started =
        |direction: Direction| installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
    let wide = [tables::Column::initial(150.0); 2];
    let narrow = [tables::Column::initial(50.0); 2];
    let across = Setup {
        across: true,
        ..Setup::default()
    };
    let settle = |ctx: &egui::Context, columns, setup| {
        let mut out = scrolled_across(ctx, columns, setup, None);
        for _ in 0..5 {
            out = scrolled_across(ctx, columns, setup, None);
        }
        out
    };
    let (fits, _) = settle(&started(Direction::Rtl), narrow, across);
    let (fits_ltr, _) = settle(&started(Direction::Ltr), narrow, across);
    let ctx = started(Direction::Rtl);
    let (titles, view) = settle(&ctx, wide, across);
    assert!(
        titles[1].left() < view.left(),
        "it overflows: {titles:?} {view:?}"
    );
    assert_eq!(
        titles[0].right(),
        fits[0].right(),
        "the first column in view"
    );
    // a column widened by its handle: the area follows, the first column stays in view
    let held = [tables::Column::initial(150.0).resizable(true); 2];
    let ctx = started(Direction::Rtl);
    let (titles, _) = settle(&ctx, held, across);
    let line = first_handle(titles);
    let drag = |input| scrolled_with(&ctx, held, across, None, input).0;
    let _ = drag(moved(line));
    let _ = drag(pointer(line, true));
    for step in [1.0, 2.0, 3.0] {
        let _ = drag(moved(line + egui::vec2(-10.0 * step / 3.0, 0.0)));
    }
    let _ = drag(pointer(line + egui::vec2(-10.0, 0.0), false));
    let (widened, _) = settle(&ctx, held, across);
    assert_eq!(widened[0].width(), titles[0].width() + 10.0, "widened");
    assert_eq!(
        widened[0].right(),
        fits[0].right(),
        "the first column in view"
    );
    // the offset given in one pass shows in the next
    let _ = scrolled_across(&ctx, held, across, Some(0.0));
    let (titles, _) = scrolled_across(&ctx, held, across, Some(0.0));
    assert_eq!(
        titles[1].left(),
        fits_ltr[0].left(),
        "the last column reached"
    );
    // overflowing at the left, out of the scroll area's reach
    let ctx = started(Direction::Rtl);
    let _ = settle(&ctx, wide, Setup::default());
    for offset in [0.0, 10_000.0] {
        let mut out = scrolled_across(&ctx, wide, Setup::default(), Some(offset));
        for _ in 0..2 {
            out = scrolled_across(&ctx, wide, Setup::default(), Some(offset));
        }
        let (titles, view) = out;
        assert!(
            titles[1].left() < view.left(),
            "{offset}: {titles:?} {view:?}"
        );
    }
}

/// The right edge of the first column's body cell, as this pass lays it, of a right-to-left
/// kde-breeze table of two narrow columns that fits the view of the horizontal `ScrollArea` at
/// the window's right edge it stands in, once settled.
fn fitting_edge(theme: &NtTheme) -> f32 {
    fitting_edge_in(theme, Setup::default())
}

/// [`fitting_edge`] with what `setup` stands before the table in the area (an indent, the area's
/// content margin).
fn fitting_edge_in(theme: &NtTheme, setup: Setup) -> f32 {
    use native_theme_egui::native_theme::Direction;
    let fits = installed_atlas(&atlas_of(theme, |c| c.with_direction(Direction::Rtl)));
    let across = Setup {
        across: true,
        ..setup
    };
    let narrow = [tables::Column::initial(50.0); 2];
    let mut edge = f32::NAN;
    for _ in 0..6 {
        edge = scrolled_in(&fits, narrow, across, (None, 200.0), idle()).cells[0].right();
    }
    edge
}

/// Audit row 11: K246's start at the right edge is Qt's item view's: from right to left under
/// adwaita, which states no `list.interaction`, a table wider than the view of its horizontal
/// `ScrollArea` stays at egui's own start, offset 0, its first column past the view's right edge,
/// where under kde-breeze it stands at that edge.
#[test]
fn from_right_to_left_only_qts_view_starts_at_its_right_edge() {
    use native_theme_egui::native_theme::Direction;
    let held = [tables::Column::initial(150.0).resizable(true); 2];
    let across = Setup {
        across: true,
        ..Setup::default()
    };
    for (preset, starts_there) in [(Preset::KdeBreeze, true), (Preset::Adwaita, false)] {
        let theme = NtTheme::preset(preset);
        let edge = fitting_edge_in(&theme, Setup::default());
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
        let mut right = f32::NAN;
        for _ in 0..5 {
            right = scrolled_in(&ctx, held, across, (None, 200.0), idle()).cells[0].right();
        }
        assert_eq!(
            (right - edge).abs() < 0.5,
            starts_there,
            "{preset:?}: the first column's right edge {right}, the view's {edge}"
        );
        if !starts_there {
            assert!(right > edge, "{preset:?}: {right} past {edge}");
        }
    }
}

/// From right to left a table wider than the view of the horizontal `ScrollArea` it stands in
/// is laid from the room's left in its first pass, the area scrolled to its right edge after it
/// (K246: a view from right to left starts at its right edge), and keeps its first column there
/// in every pass after, as the pass lays its cells, while a column of it is widened, held and
/// let go, and while the view narrows and widens again, in an `animated` area, egui's own, and
/// in one that is not, and where an indent stands before it in the area (the ruling on round F's
/// first pass; review F should-fix 2; review G should-fix 2 and minor 1; review I must-fix 1).
#[test]
fn from_right_to_left_a_scrolled_table_keeps_its_right_edge_in_every_pass() {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let held = [tables::Column::initial(150.0).resizable(true); 2];
    let indented = Setup {
        indent: true,
        ..Setup::default()
    };
    for (before, still) in [
        (Setup::default(), false),
        (Setup::default(), true),
        (indented, false),
        (indented, true),
    ] {
        let edge = fitting_edge_in(&theme, Setup { still, ..before });
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
        let across = Setup {
            across: true,
            still,
            ..before
        };
        let lay = |width: f32, input| scrolled_in(&ctx, held, across, (None, width), input);
        let at = |width: f32, input| lay(width, input).cells[0].right();
        // the first pass, laid from the room's left
        let _ = lay(200.0, idle());
        let mut rights = Vec::new();
        for _ in 0..4 {
            rights.push(at(200.0, idle()));
        }
        let titles = lay(200.0, idle()).titles;
        let line = first_handle(titles);
        rights.push(at(200.0, moved(line)));
        rights.push(at(200.0, pointer(line, true)));
        for step in [1.0, 2.0, 3.0] {
            rights.push(at(200.0, moved(line + egui::vec2(-5.0 * step, 0.0))));
        }
        rights.push(at(200.0, idle()));
        rights.push(at(200.0, pointer(line + egui::vec2(-15.0, 0.0), false)));
        for width in [190.0, 190.0, 170.0, 200.0, 200.0] {
            rights.push(at(width, idle()));
        }
        let case = format!("{across:?}");
        let [one, _] = lay(200.0, idle()).titles;
        assert_eq!(one.width(), titles[0].width() + 15.0, "{case}: widened");
        assert!(
            rights.iter().all(|right| *right == edge),
            "{case}: {rights:?}, {edge}"
        );
    }
}

/// From right to left a table in a horizontal `ScrollArea` whose columns egui_extras sizes by
/// their contents after its first pass, which measures them at their suggested widths, wider
/// there than the view already, is scrolled to its right edge after its second pass, the first
/// at their own widths, and keeps its first column at the view's right edge from its third pass
/// on, in an `animated` area and in one that is not: columns that grow and still overflow the
/// view, and columns that shrink to fit it (review G should-fix 2).
#[test]
fn from_right_to_left_columns_sized_after_the_first_pass_keep_the_right_edge() {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let edge = fitting_edge(&theme);
    // the suggested width and the view's, whether the columns overflow it at the suggested widths
    // and at their own: wider than the view at the suggested widths, the columns' own wider and
    // still overflowing, then narrower and fitting; fitting at the suggested widths and
    // overflowing at their own (review H should-fix 6); the columns' own widths are kde-breeze's
    // least section size (`list.header_min_section_size`, K1146), "Name" and "Size" short of it
    for (suggested, width, measured_over, overflows) in [
        (30.0, 70.0, true, true),
        (50.0, 120.0, true, false),
        (10.0, 70.0, false, true),
    ] {
        let sized = [tables::Column::auto_with_initial_suggestion(suggested); 2];
        for still in [false, true] {
            let case = format!("{suggested} in {width}, still {still}");
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
            let across = Setup {
                across: true,
                still,
                ..Setup::default()
            };
            let lay = |input| scrolled_in(&ctx, sized, across, (None, width), input);
            let _ = lay(idle());
            // the first pass's titles, as the second's responses hold them
            let measured = lay(idle()).titles;
            assert_eq!(
                measured[0].union(measured[1]).width() > width,
                measured_over,
                "{case}: wider than the view, measured: {measured:?}"
            );
            let mut rights = Vec::new();
            for _ in 0..4 {
                rights.push(lay(idle()).cells[0].right());
            }
            let InView { titles, view, .. } = lay(idle());
            assert_eq!(
                titles[0].width() > measured[0].width(),
                overflows,
                "{case}: {measured:?} then {titles:?}"
            );
            assert_eq!(titles[1].left() < view.left(), overflows, "{case}");
            // within a pixel: the columns' own widths are not whole pixels
            assert!(
                rights.iter().all(|right| (right - edge).abs() < 0.5),
                "{case}: {rights:?}, {edge}"
            );
        }
    }
}

/// From right to left a table wider than the view of the horizontal `ScrollArea` it stands in,
/// scrolled to the area's start, where its last column stands at the view's left edge, keeps
/// that column there in every pass while a column of it is dragged narrower and while the view
/// widens: the area can scroll no further left, so its right edge moves left in place of the
/// table, and no room opens before it (review G must-fix 1).
#[test]
fn from_right_to_left_a_table_scrolled_to_its_start_keeps_its_last_column_in_view() {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
    let across = Setup {
        across: true,
        ..Setup::default()
    };
    let held = [tables::Column::initial(150.0).resizable(true); 2];
    let lay = |offset: Option<f32>, width: f32, input| {
        scrolled_in(&ctx, held, across, (offset, width), input)
    };
    // the last column's cell from the view's left edge
    let left = |laid: &InView| laid.cells[1].left() - laid.view.left();
    for _ in 0..6 {
        let _ = lay(None, 200.0, idle());
    }
    let _ = lay(Some(0.0), 200.0, idle());
    let mut laid = lay(None, 200.0, idle());
    for _ in 0..3 {
        laid = lay(None, 200.0, idle());
    }
    let start = left(&laid);
    let mut lefts = Vec::new();
    let line = first_handle(laid.titles);
    lefts.push(left(&lay(None, 200.0, moved(line))));
    lefts.push(left(&lay(None, 200.0, pointer(line, true))));
    for step in [1.0, 2.0, 3.0] {
        let to = line + egui::vec2(5.0 * step, 0.0);
        lefts.push(left(&lay(None, 200.0, moved(to))));
    }
    lefts.push(left(&lay(None, 200.0, idle())));
    lefts.push(left(&lay(
        None,
        200.0,
        pointer(line + egui::vec2(15.0, 0.0), false),
    )));
    for width in [210.0, 210.0, 230.0, 230.0, 230.0] {
        lefts.push(left(&lay(None, width, idle())));
    }
    let [one, _] = lay(None, 230.0, idle()).titles;
    assert_eq!(one.width(), laid.titles[0].width() - 15.0, "narrowed");
    assert!(
        lefts.iter().all(|at| (at - start).abs() < 1e-3),
        "{lefts:?}, {start}"
    );
}

/// From right to left a table wider than the view of the horizontal `ScrollArea` it stands in,
/// where room stands before its frame in the area's content (an indent, the area's content
/// margin), comes to rest with its first column where a table that fits the same area stands,
/// the area's content margin between it and the view's right edge (K246: mirrored, each part
/// keeps its distance from the other edge), and from the pass after the one an `animated` area
/// lays at the offset before the scroll asked never starts left of its room: not where the area
/// is scrolled to its right edge, nor at the area's start, and once settled it asks for no scroll
/// and no pass, in an `animated` area and in one that is not (review H must-fix 1; review I
/// must-fix 1; review J must-fix 1).
#[test]
fn from_right_to_left_a_table_after_room_in_its_scroll_area_stays_in_it() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let wide = [tables::Column::initial(150.0); 2];
    let before = [
        Setup {
            indent: true,
            ..Setup::default()
        },
        Setup {
            margin: Some(8),
            ..Setup::default()
        },
    ];
    for setup in before {
        for still in [false, true] {
            let setup = Setup {
                across: true,
                still,
                ..setup
            };
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
            let lay = |offset: Option<f32>| scrolled_in(&ctx, wide, setup, (offset, 200.0), idle());
            // the last column's cell from the room's left edge
            let left = |laid: &InView| laid.cells[1].left() - laid.room.left();
            // the first pass, laid from the room's left; the second, which an `animated` area
            // lays at the offset before the scroll asked, laid as far further left
            let first = left(&lay(None));
            let mut laid = lay(None);
            let case = format!("{setup:?}");
            // the passes egui laid of a frame, more than one where a pass was discarded
            let passes = |laid: &InView| laid.out.platform_output.num_completed_passes;
            // the second, laid ahead of the area's scroll over the room before the table, which
            // is in view, is discarded and laid again at the new offset before it is drawn
            // (review J should-fix 2)
            if !still {
                assert_eq!(passes(&laid), 2, "{case}: the pass laid ahead discarded");
            }
            let mut lefts = Vec::new();
            for _ in 0..8 {
                laid = lay(None);
                lefts.push(left(&laid));
            }
            let delay = |laid: &InView| -> Result<std::time::Duration, &'static str> {
                let root = laid.out.viewport_output.get(&egui::ViewportId::ROOT);
                Ok(root.ok_or("no root viewport")?.repaint_delay)
            };
            assert_eq!(passes(&laid), 1, "{case}: settled, none discarded");
            assert!(
                laid.titles[1].left() < laid.view.left(),
                "{case}: overflows"
            );
            // its first column where a table that fits the same area stands: the area's content
            // margin between its frame and the view's right edge, as at the left at the start;
            // an indent, which stands before it only, does not move it
            let edge = fitting_edge_in(
                &theme,
                Setup {
                    margin: setup.margin,
                    still,
                    ..Setup::default()
                },
            );
            assert!(
                (laid.cells[0].right() - edge).abs() < 1e-3,
                "{case}: at the view's right edge: {:?}, {edge}",
                laid.cells
            );
            assert!(
                !delay(&laid)?.is_zero(),
                "{case}: settled at its right edge"
            );
            // at the area's start
            let _ = lay(Some(0.0));
            for _ in 0..8 {
                laid = lay(None);
                lefts.push(left(&laid));
            }
            assert!(!delay(&laid)?.is_zero(), "{case}: settled at the start");
            assert_eq!(
                passes(&laid),
                1,
                "{case}: settled at the start, none discarded"
            );
            assert!(
                lefts.iter().all(|at| *at >= first - 1e-3),
                "{case}: {lefts:?}, from {first}"
            );
            assert!((left(&laid) - first).abs() < 1e-3, "{case}: at the start");
        }
    }
    Ok(())
}

/// The texts drawn in `out`, each with its visual rectangle and the clip it is drawn in.
fn texts_drawn(out: &egui::FullOutput) -> Vec<(String, egui::Rect, egui::Rect)> {
    let mut texts = Vec::new();
    for clipped in &out.shapes {
        for shape in flat_shape(clipped.shape.clone()) {
            if let egui::Shape::Text(text) = shape {
                let rect = text.visual_bounding_rect();
                texts.push((text.galley.text().to_owned(), rect, clipped.clip_rect));
            }
        }
    }
    texts
}

/// A title that scrolling brings into the view of the horizontal `ScrollArea` the table overflows
/// is drawn whole, in a clip that holds it: from right to left the first column's, which the
/// area is scrolled to, left to right the last column's, scrolled to the area's end (review F
/// must-fix 1).
#[test]
fn a_title_scrolled_into_view_is_drawn() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let wide = [tables::Column::initial(150.0); 2];
    for direction in [Direction::Rtl, Direction::Ltr] {
        let rtl = direction == Direction::Rtl;
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let setup = Setup {
            across: rtl,
            ..Setup::default()
        };
        // left to right scrolled once as far as the area lets it, in the third pass
        let mut laid = scrolled_in(&ctx, wide, setup, (None, 200.0), idle());
        for n in 0..5 {
            let offset = (!rtl && n == 1).then_some(10_000.0);
            laid = scrolled_in(&ctx, wide, setup, (offset, 200.0), idle());
        }
        let InView {
            titles, view, out, ..
        } = laid;
        let (text, title) = if rtl {
            ("Name", titles[0])
        } else {
            ("Size", titles[1])
        };
        assert!(
            view.contains_rect(title.shrink2(egui::vec2(0.0, 1.0))),
            "{direction:?}: {title:?} in {view:?}"
        );
        let drawn = texts_drawn(&out);
        let (_, rect, clip) = drawn
            .iter()
            .find(|(drawn, ..)| drawn == text)
            .ok_or(format!("{direction:?}: {text} is not drawn"))?;
        assert!(
            clip.contains_rect(*rect),
            "{direction:?}: {text} at {rect:?} cut to {clip:?}"
        );
    }
    Ok(())
}

/// A title is drawn where this pass lays its cell, not where the last pass laid it: while a
/// column is dragged wider and while the horizontal `ScrollArea` the table stands in scrolls,
/// the second title's label keeps its place beside the body cell below it in every pass, both
/// ways (round G report: titles drawn from their responses lagged the body a pass).
#[test]
fn a_title_is_drawn_where_this_pass_lays_it() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let held = [tables::Column::initial(150.0).resizable(true); 2];
    for direction in [Direction::Ltr, Direction::Rtl] {
        let rtl = direction == Direction::Rtl;
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let setup = Setup {
            across: rtl,
            ..Setup::default()
        };
        let lay =
            |offset: Option<f32>, input| scrolled_in(&ctx, held, setup, (offset, 200.0), input);
        // the label "Size" from the leading edge of the second column's body cell
        let beside = |laid: &InView| -> Result<f32, String> {
            let (_, text, _) = texts_drawn(&laid.out)
                .into_iter()
                .find(|(drawn, ..)| drawn == "Size")
                .ok_or(format!("{direction:?}: Size is not drawn"))?;
            let cell = laid.cells[1];
            Ok(if rtl {
                text.right() - cell.right()
            } else {
                text.left() - cell.left()
            })
        };
        let mut laid = lay(None, idle());
        for _ in 0..5 {
            laid = lay(None, idle());
        }
        let at_rest = beside(&laid)?;
        let mut seen = Vec::new();
        // the first column dragged wider, which moves the second
        let [first, second] = laid.titles;
        let (line, by) = if rtl {
            (first_handle(laid.titles), -5.0)
        } else {
            let x = 0.5 * (first.right() + second.left());
            (egui::pos2(x, first.center().y), 5.0)
        };
        let _ = lay(None, moved(line));
        seen.push(beside(&lay(None, pointer(line, true)))?);
        for step in [1.0, 2.0, 3.0] {
            seen.push(beside(&lay(
                None,
                moved(line + egui::vec2(by * step, 0.0)),
            ))?);
        }
        seen.push(beside(&lay(
            None,
            pointer(line + egui::vec2(3.0 * by, 0.0), false),
        ))?);
        let [one, _] = lay(None, idle()).titles;
        assert_eq!(one.width(), first.width() + 15.0, "{direction:?}: widened");
        // the area scrolled a step further in each pass
        for step in 0..5 {
            seen.push(beside(&lay(Some(9.0 * step as f32), idle()))?);
        }
        assert!(
            seen.iter().all(|gap| (gap - at_rest).abs() < 1e-3),
            "{direction:?}: {seen:?}, at rest {at_rest}"
        );
    }
    Ok(())
}

/// A body row's fills are drawn where this pass lays its cells, not where the last pass laid
/// them: the selected row's highlight keeps its place beside the row's cells in every pass while
/// a column is dragged wider and while the horizontal `ScrollArea` the table stands in scrolls,
/// both ways, and while the body scrolls down (review H must-fix 2: a row's rectangle from its
/// cells' responses lagged a pass).
#[test]
fn a_row_is_filled_where_this_pass_lays_it() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let lit: Vec<egui::Color32> = [S::SELECTED, S::SELECTED.union(S::UNFOCUSED_VIEW)]
        .into_iter()
        .filter_map(|state| {
            reads::fill_of(&r.list.highlight(q(state, false)), "test")
                .ok()
                .flatten()
        })
        .collect();
    let highlight = |out: &egui::FullOutput| -> Result<egui::Rect, String> {
        let fills: Vec<egui::Rect> = rects(out)
            .into_iter()
            .filter(|s| lit.contains(&s.fill))
            .map(|s| s.rect)
            .collect();
        match fills.as_slice() {
            [fill] => Ok(*fill),
            _ => Err(format!("one highlight: {fills:?}")),
        }
    };
    let held = [tables::Column::initial(150.0).resizable(true); 2];
    for direction in [Direction::Ltr, Direction::Rtl] {
        let rtl = direction == Direction::Rtl;
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let setup = Setup {
            across: rtl,
            selected: true,
            ..Setup::default()
        };
        let lay =
            |offset: Option<f32>, input| scrolled_in(&ctx, held, setup, (offset, 200.0), input);
        // the highlight's leading edge from the first cell's contents, its trailing edge from
        // the second's
        let beside = |laid: &InView| -> Result<(f32, f32), String> {
            let fill = highlight(&laid.out)?;
            let [first, second] = laid.cells;
            Ok(if rtl {
                (fill.right() - first.right(), fill.left() - second.right())
            } else {
                (fill.left() - first.left(), fill.right() - second.left())
            })
        };
        let mut laid = lay(None, idle());
        for _ in 0..5 {
            laid = lay(None, idle());
        }
        let at_rest = beside(&laid)?;
        let mut seen = Vec::new();
        let [first, second] = laid.titles;
        let (line, by) = if rtl {
            (first_handle(laid.titles), -5.0)
        } else {
            let x = 0.5 * (first.right() + second.left());
            (egui::pos2(x, first.center().y), 5.0)
        };
        let _ = lay(None, moved(line));
        seen.push(beside(&lay(None, pointer(line, true)))?);
        for step in [1.0, 2.0, 3.0] {
            seen.push(beside(&lay(
                None,
                moved(line + egui::vec2(by * step, 0.0)),
            ))?);
        }
        seen.push(beside(&lay(
            None,
            pointer(line + egui::vec2(3.0 * by, 0.0), false),
        ))?);
        let [one, _] = lay(None, idle()).titles;
        assert_eq!(one.width(), first.width() + 15.0, "{direction:?}: widened");
        for step in 0..5 {
            seen.push(beside(&lay(Some(9.0 * step as f32), idle()))?);
        }
        let near =
            |(a, b): &(f32, f32)| (a - at_rest.0).abs() < 1e-3 && (b - at_rest.1).abs() < 1e-3;
        assert!(
            seen.iter().all(near),
            "{direction:?}: {seen:?}, at rest {at_rest:?}"
        );
    }
    // down: a body of twenty rows, the seventh selected, scrolled a step further in each pass
    let ctx = installed(&theme);
    let mut gaps = Vec::new();
    for step in [0, 0, 1, 2, 3, 4, 5] {
        let mut cell = egui::Rect::NOTHING;
        let out = pass(&ctx, idle(), |ui| {
            let room = ui.available_rect_before_wrap();
            let at = egui::Rect::from_min_size(room.min, egui::vec2(300.0, 150.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                Table::new(ui).show(|builder, look| {
                    builder
                        .column(Column::exact(80.0))
                        .vertical_scroll_offset(7.0 * step as f32)
                        .body(|mut body| {
                            let rows = look.body(&mut body);
                            body.rows(look.row_height(), 20, |row| {
                                let index = row.index();
                                let _ = rows.row(row, index == 6, |row| {
                                    let (used, _) = row.col(|ui| {
                                        ui.label("cell");
                                    });
                                    if index == 6 {
                                        cell = used;
                                    }
                                });
                            });
                        });
                });
            });
        });
        gaps.push(highlight(&out)?.top() - cell.top());
    }
    let settled = gaps.get(1).copied().ok_or("a second pass")?;
    assert!(
        gaps.iter().skip(1).all(|gap| (gap - settled).abs() < 1e-3),
        "down: {gaps:?}"
    );
    Ok(())
}

/// A table told it stands in a horizontal scroll area where it stands in none is laid as one not
/// told so, overflowing its view at the left, and scrolls no scroll area laid after it (review F
/// should-fix 3).
#[test]
fn a_table_told_of_a_scroll_area_it_is_not_in_scrolls_none() {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let wide = [tables::Column::initial(150.0); 2];
    let run = |across: bool| {
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
        let setup = Setup {
            across,
            ..Setup::default()
        };
        let mut seen = Vec::new();
        for _ in 0..5 {
            let mut titles = [egui::Rect::NOTHING; 2];
            let mut offset = f32::NAN;
            let _ = pass(&ctx, idle(), |ui| {
                let room = ui.available_rect_before_wrap();
                let at = egui::Rect::from_x_y_ranges(
                    room.right() - 200.0..=room.right(),
                    room.y_range(),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                    titles = laid_as(ui, wide, setup, false).0;
                    let after = egui::ScrollArea::horizontal()
                        .id_salt("after")
                        .show(ui, |ui| {
                            let _ = ui.allocate_exact_size(
                                egui::vec2(1_000.0, 10.0),
                                egui::Sense::hover(),
                            );
                        });
                    offset = after.state.unclamped_offset().x;
                });
            });
            seen.push((titles, offset));
        }
        seen
    };
    let told = run(true);
    assert_eq!(told, run(false), "laid as without it");
    for (titles, offset) in told {
        assert_eq!(offset, 0.0, "the area after it: {titles:?}");
    }
}

/// From right to left a table without a header stands at the view's right edge as one with a
/// header does, and keeps it in every pass while a column of it is widened and let go (review E
/// should-fix 5).
#[test]
fn from_right_to_left_a_table_without_a_header_keeps_its_right_edge() {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
    let column = tables::Column::initial(60.0).resizable(true);
    let cells = |input: egui::RawInput| {
        let mut cells = [egui::Rect::NOTHING; 2];
        let mut room = egui::Rect::NOTHING;
        let _ = pass(&ctx, input, |ui| {
            room = ui.available_rect_before_wrap();
            Table::new(ui).show(|builder, look| {
                look.columns(builder.auto_shrink(false), [column, column])
                    .body(|mut body| {
                        let rows = look.body(&mut body);
                        body.row(look.row_height(), |row| {
                            let _ = rows.row(row, false, |row| {
                                look.each_col(row, 2, |row, i| {
                                    let (_, cell) = row.col(|ui| {
                                        ui.label("cell");
                                    });
                                    if let Some(at) = cells.get_mut(i) {
                                        *at = cell.rect;
                                    }
                                });
                            });
                        });
                    });
            });
        });
        (cells, room)
    };
    for _ in 0..3 {
        let _ = cells(idle());
    }
    let ([first, second], room) = cells(idle());
    assert!(room.right() - first.right() < 10.0, "{first:?} in {room:?}");
    let line = first_handle([first, second]);
    let mut rights = vec![cells(moved(line)).0[0].right()];
    rights.push(cells(pointer(line, true)).0[0].right());
    for step in [1.0, 2.0, 3.0] {
        let at = line + egui::vec2(-5.0 * step, 0.0);
        rights.push(cells(moved(at)).0[0].right());
    }
    let ([wide, _], _) = cells(idle());
    rights.push(cells(pointer(line + egui::vec2(-15.0, 0.0), false)).0[0].right());
    for _ in 0..2 {
        rights.push(cells(idle()).0[0].right());
    }
    assert_eq!(wide.width(), first.width() + 15.0, "widened");
    assert!(
        rights.iter().all(|right| *right == first.right()),
        "{rights:?}, {}",
        first.right()
    );
}

/// From right to left a table wider than its view keeps its right edge where a column of it is
/// widened or narrowed, held and let go (kde-more.md K246): it overflows the view at the left, as
/// it overflows at the right from left to right (review D should-fix 2).
#[test]
fn from_right_to_left_a_table_filling_its_view_keeps_its_right_edge() {
    use native_theme_egui::native_theme::Direction;
    let column = tables::Column::initial(60.0).resizable(true);
    let table = Mirrored::in_view(Direction::Rtl, [column, column], Some(100.0));
    let titles = table.titles(idle());
    let edge = titles[0].right();
    assert!(titles[1].left() < edge - 100.0, "it overflows: {titles:?}");
    for by in [-10.0, 20.0] {
        let (titles, rest) = table.laid(idle());
        let held = table.drag_laid(first_handle(titles), by);
        for ([one, _], widths) in &held {
            assert_eq!(one.right(), edge, "{by}: the right edge, held");
            let wider = rest.first().map(|width| width - by);
            assert_eq!(widths.first().copied(), wider, "{by}: held");
        }
        let [one, _] = table.titles(idle());
        assert_eq!(one.right(), edge, "{by}: the right edge, let go");
    }
}

/// From right to left a column that takes the room the others leave gives up as much as
/// another is widened by, as egui_extras' own does from left to right, and the table keeps its
/// right edge at the view's (kde-more.md K246, review D should-fix 2).
#[test]
fn from_right_to_left_the_remainder_gives_up_what_a_column_takes() {
    use native_theme_egui::native_theme::Direction;
    let columns = [
        tables::Column::initial(60.0).resizable(true),
        tables::Column::remainder(),
    ];
    let widened = |direction: Direction| {
        let table = Mirrored::in_view(direction, columns, Some(300.0));
        let titles = table.titles(idle());
        let line = if direction == Direction::Rtl {
            first_handle(titles)
        } else {
            let [first, second] = titles;
            egui::pos2(0.5 * (first.right() + second.left()), first.center().y)
        };
        let by = if direction == Direction::Rtl {
            -10.0
        } else {
            10.0
        };
        let before = table.laid(idle());
        let held = table.drag_laid(line, by);
        (before, held)
    };
    let (before, held) = widened(Direction::Rtl);
    let (ltr_before, ltr_held) = widened(Direction::Ltr);
    assert_eq!(before.1, ltr_before.1, "at rest");
    for (titles, widths) in &held {
        assert_eq!(titles[0].right(), before.0[0].right(), "the right edge");
        assert_eq!(titles[1].left(), before.0[1].left(), "the left edge");
        assert_eq!(Some(widths), ltr_held.last().map(|(_, w)| w), "held");
    }
}

/// From right to left the room the columns share ([`tables::Look::width`]) is the view's, as
/// from left to right, and not wider by what the last pass overflowed it: columns sized from it
/// fit the view again once it widens (review E must-fix 2).
#[test]
fn from_right_to_left_the_columns_share_the_views_room() {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let run = |direction: Direction| {
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let lay = |view: f32| {
            let mut out = (0.0, Vec::new());
            for _ in 0..4 {
                let _ = pass(&ctx, idle(), |ui| {
                    let room = ui.available_rect_before_wrap();
                    let at = egui::Rect::from_x_y_ranges(
                        room.right() - view..=room.right(),
                        room.y_range(),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                        Table::new(ui).show(|builder, look| {
                            let first = (look.width() - 200.0).max(60.0);
                            let columns =
                                [tables::Column::exact(first), tables::Column::exact(150.0)];
                            out.0 = look.width();
                            look.columns(builder.auto_shrink(false), columns)
                                .header(look.header_height(), |mut row| {
                                    look.each_col(&mut row, 2, |row, _| {
                                        let _ = look.title(row, "Name", None);
                                    });
                                })
                                .body(|mut body| {
                                    out.1 = body.widths().to_vec();
                                    let rows = look.body(&mut body);
                                    body.row(look.row_height(), |row| {
                                        let _ = rows.row(row, false, |row| {
                                            look.each_col(row, 2, |row, _| {
                                                row.col(|ui| {
                                                    ui.label("cell");
                                                });
                                            });
                                        });
                                    });
                                });
                        });
                    });
                });
            }
            if direction == Direction::Rtl {
                out.1.reverse();
            }
            out
        };
        (lay(150.0), lay(400.0))
    };
    let (narrow, wide) = run(Direction::Rtl);
    let (ltr_narrow, ltr_wide) = run(Direction::Ltr);
    assert_eq!(narrow, ltr_narrow, "overflowing");
    assert_eq!(wide, ltr_wide, "widened");
}

/// From right to left a column that takes the room the others leave is shared out beside the
/// widths the other columns are given in the same pass, as egui_extras shares it: where a
/// column's exact width follows the view, the table fills the view and keeps its right edge in
/// every pass while the view widens (review E minor 1).
#[test]
fn from_right_to_left_the_rest_follows_a_width_given_this_pass() {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let run = |direction: Direction| {
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let mut passes = Vec::new();
        for view in [300.0, 300.0, 300.0, 300.0, 340.0, 340.0, 380.0, 380.0] {
            let mut out = (egui::Rect::NOTHING, Vec::new());
            let _ = pass(&ctx, idle(), |ui| {
                let room = ui.available_rect_before_wrap();
                let at =
                    egui::Rect::from_x_y_ranges(room.right() - view..=room.right(), room.y_range());
                ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                    Table::new(ui).show(|builder, look| {
                        let columns = [
                            tables::Column::exact((look.width() / 3.0).floor()),
                            tables::Column::remainder(),
                        ];
                        look.columns(builder.auto_shrink(false), columns)
                            .header(look.header_height(), |mut row| {
                                look.each_col(&mut row, 2, |row, i| {
                                    let title = look.title(row, "Name", None);
                                    if i == 0 {
                                        out.0 = title.rect;
                                    }
                                });
                            })
                            .body(|mut body| {
                                out.1 = body.widths().to_vec();
                                let _ = look.body(&mut body);
                            });
                    });
                });
            });
            if direction == Direction::Rtl {
                out.1.reverse();
            }
            passes.push(out);
        }
        passes
    };
    let rtl = run(Direction::Rtl);
    let ltr = run(Direction::Ltr);
    let widths = |passes: &[(egui::Rect, Vec<f32>)]| -> Vec<Vec<f32>> {
        passes.iter().map(|(_, w)| w.clone()).collect()
    };
    assert_eq!(widths(&rtl), widths(&ltr));
    let rights: Vec<f32> = rtl.iter().skip(3).map(|(first, _)| first.right()).collect();
    assert!(
        rights.iter().all(|r| Some(r) == rights.first()),
        "{rights:?}"
    );
}

/// From right to left a column that takes the room the others leave is shared out as
/// egui_extras shares it from left to right whether the table scrolls or not
/// (`TableBuilder::vscroll`): egui_extras sets the scroll bar's allowance aside where it does,
/// the bar hidden or not, and nothing where it does not (review E must-fix 1).
#[test]
fn from_right_to_left_the_rest_is_shared_whether_the_table_scrolls() {
    use native_theme_egui::native_theme::Direction;
    let columns = [
        tables::Column::initial(60.0).resizable(true),
        tables::Column::remainder(),
    ];
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut shared = Vec::new();
    for vscroll in [None, Some(false)] {
        let setup = Setup {
            vscroll,
            ..Setup::default()
        };
        let widths = |direction: Direction| {
            let table = Mirrored::set_up(&theme, direction, columns, Some(300.0), setup);
            (0..4).map(|_| table.laid(idle()).1).collect::<Vec<_>>()
        };
        let rtl = widths(Direction::Rtl);
        assert_eq!(rtl, widths(Direction::Ltr), "{vscroll:?}");
        shared.push(rtl.last().and_then(|w| w.get(1).copied()));
    }
    assert_ne!(shared.first(), shared.last(), "no allowance: {shared:?}");
}

/// From right to left a column that takes the room the others leave follows a table told it
/// scrolls no more (`Table::vscroll`) after its first passes, as egui_extras shares that room
/// from left to right: the scroll bar's allowance is given to it (review F minor 3).
#[test]
fn from_right_to_left_the_rest_follows_the_scrolling_turned_off() {
    use native_theme_egui::native_theme::Direction;
    let columns = [
        tables::Column::initial(60.0).resizable(true),
        tables::Column::remainder(),
    ];
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let widths = |direction: Direction| {
        let table = Mirrored::set_up(&theme, direction, columns, Some(300.0), Setup::default());
        let before = table.laid(idle()).1;
        table.setup.set(Setup {
            told: Some(false),
            ..Setup::default()
        });
        let after = (0..4).map(|_| table.laid(idle()).1).collect::<Vec<_>>();
        (before, after)
    };
    let (before, after) = widths(Direction::Rtl);
    let (ltr_before, ltr_after) = widths(Direction::Ltr);
    assert_eq!(before, ltr_before, "scrolling");
    assert_eq!(after, ltr_after, "scrolling no more");
    let wider = |widths: &[f32]| widths.get(1).copied();
    assert!(
        after.last().is_some_and(|w| wider(w) > wider(&before)),
        "{before:?} {after:?}"
    );
}

/// The columns' inner widths, in the application's order, of a table of `theme` read in
/// `direction` with `columns` in a view `view` wide at the window's right edge, after four
/// passes.
fn stretched_in(
    theme: &NtTheme,
    direction: native_theme_egui::native_theme::Direction,
    columns: &[tables::Column],
    view: f32,
) -> Vec<f32> {
    let ctx = installed_atlas(&atlas_of(theme, |c| c.with_direction(direction)));
    let count = columns.len();
    let mut widths = Vec::new();
    for _ in 0..4 {
        let _ = pass(&ctx, idle(), |ui| {
            let room = ui.available_rect_before_wrap();
            let at =
                egui::Rect::from_x_y_ranges(room.right() - view..=room.right(), room.y_range());
            ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                Table::new(ui).show(|builder, look| {
                    look.columns(builder.auto_shrink(false), columns.iter().copied())
                        .header(look.header_height(), |mut row| {
                            look.each_col(&mut row, count, |row, _| {
                                let _ = look.title(row, "Name", None);
                            });
                        })
                        .body(|mut body| {
                            widths = body.widths().to_vec();
                            if look.right_to_left() {
                                widths.reverse();
                            }
                            let rows = look.body(&mut body);
                            body.row(look.row_height(), |row| {
                                let _ = rows.row(row, false, |row| {
                                    look.each_col(row, count, |row, _| {
                                        row.col(|ui| {
                                            ui.label("cell");
                                        });
                                    });
                                });
                            });
                        });
                });
            });
        });
    }
    widths
}

/// kde-more.md K1085: where the theme states Qt's header sections (`list.header_line_placement`
/// `AliasedClipped`), the columns that take the room the others leave share it as Qt's
/// stretching sections: each a whole number of logical pixels, the remainder one more pixel each
/// to the first in the application's order, from right to left alike, beside columns sized to
/// their contents too (R S R S); the views 300 to 307 wide, as the row's, give every remainder.
/// Where the theme does not (adwaita), egui_extras' own equal share, not whole.
#[test]
fn where_the_theme_states_qts_sections_the_rest_is_shared_in_whole_pixels() {
    use native_theme_egui::native_theme::Direction;
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let stretch = tables::Column::remainder();
    let fitted = tables::Column::auto();
    let shapes: [&[tables::Column]; 2] = [&[stretch; 3], &[fitted, stretch, fitted, stretch]];
    for columns in shapes {
        let sharing: Vec<usize> = (0..columns.len())
            .filter(|&j| columns.get(j) == Some(&stretch))
            .collect();
        let mut remainders = Vec::new();
        let mut total = None;
        for view in 300..=307_u16 {
            let view = f32::from(view);
            let ltr = stretched_in(&kde, Direction::Ltr, columns, view);
            let shares: Vec<f32> = sharing
                .iter()
                .filter_map(|&j| ltr.get(j).copied())
                .collect();
            let case = format!("{} columns, view {view}: {ltr:?}", columns.len());
            assert_eq!(shares.len(), sharing.len(), "{case}");
            assert!(shares.iter().all(|w| w.fract() == 0.0), "{case}: whole");
            assert!(
                shares
                    .windows(2)
                    .all(|p| p[0] - p[1] == 0.0 || p[0] - p[1] == 1.0),
                "{case}: the remainder to the first"
            );
            let sum: f32 = shares.iter().sum();
            if let Some(before) = total {
                assert_eq!(sum, before + 1.0, "{case}: every whole pixel shared");
            }
            total = Some(sum);
            let least = shares.last().copied().unwrap_or_default();
            remainders.push(shares.iter().filter(|&&w| w > least).count());
            let rtl = stretched_in(&kde, Direction::Rtl, columns, view);
            assert_eq!(rtl, ltr, "{case}: right to left alike");
        }
        for r in 0..sharing.len() {
            assert!(remainders.contains(&r), "remainder {r}: {remainders:?}");
        }
    }
    let adwaita = NtTheme::preset(Preset::Adwaita);
    let own: Vec<f32> = (300..=307_u16)
        .flat_map(|view| stretched_in(&adwaita, Direction::Ltr, &[stretch; 3], f32::from(view)))
        .collect();
    assert!(
        own.iter().any(|w| w.fract() != 0.0),
        "egui_extras' own share: {own:?}"
    );
}

/// kde-more.md K1087: where the theme states Qt's header sections, a column 100 wide whose
/// handle is pressed at x₀, the line's middle − 0.5, the middle and + 0.5, and dragged from left
/// to right by k device pixels (1 to 12) at 0.75 is 100 + r(x) − r(x₀) wide, `r(v)` being
/// `floor(v + 0.5)` and x the pointer's logical x: never between whole pixels, and a device
/// pixel moves it by 1 or 2. The drag is first taken past egui's click distance and brought back,
/// which egui needs to tell it from a click.
#[test]
fn where_the_theme_states_qts_sections_a_dragged_edge_follows_whole_pixels() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let s = 0.75_f32;
    let column = tables::Column::initial(100.0).resizable(true);
    let other = tables::Column::initial(60.0);
    let r = |v: f32| (v + 0.5).floor();
    for start in [-0.5_f32, 0.0, 0.5] {
        let mut steps = Vec::new();
        for k in 1..=12_u8 {
            let table = Mirrored::read(Direction::Ltr, [column, other]);
            table.ctx.set_pixels_per_point(s);
            for _ in 0..3 {
                let _ = table.titles(idle());
            }
            let ([first, second], rest) = table.laid(idle());
            assert_eq!(rest.first().copied(), Some(100.0), "at rest");
            let from = egui::pos2(
                0.5 * (first.right() + second.left()) + start,
                first.center().y,
            );
            let to = from + egui::vec2(f32::from(k) / s, 0.0);
            let _ = table.titles(moved(from));
            let _ = table.titles(pointer(from, true));
            let _ = table.titles(moved(from + egui::vec2(20.0, 0.0)));
            let _ = table.titles(moved(to));
            let (_, held) = table.laid(idle());
            let _ = table.titles(pointer(to, false));
            let width = held.first().copied().ok_or("a width")?;
            let case = format!("from {from:?}, {k} device pixels");
            assert_eq!(width, 100.0 + r(to.x) - r(from.x), "{case}");
            steps.push(width);
        }
        let moves: Vec<f32> = std::iter::once(100.0)
            .chain(steps.iter().copied())
            .collect::<Vec<_>>()
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .collect();
        assert!(
            moves.iter().all(|m| *m == 1.0 || *m == 2.0),
            "{start}: {steps:?}"
        );
        assert!(moves.contains(&2.0), "{start}: {steps:?}");
    }
    Ok(())
}

/// A table of `columns` in `ctx`, in a view `view` wide at the window's right edge, after four
/// passes: its titles and the columns' inner widths, in the application's order.
fn settled(
    ctx: &egui::Context,
    columns: [tables::Column; 2],
    view: f32,
) -> ([egui::Rect; 2], Vec<f32>) {
    passed(ctx, columns, view, 4)
}

/// [`settled`] after `passes` passes.
fn passed(
    ctx: &egui::Context,
    columns: [tables::Column; 2],
    view: f32,
    passes: usize,
) -> ([egui::Rect; 2], Vec<f32>) {
    let mut out = ([egui::Rect::NOTHING; 2], Vec::new());
    for _ in 0..passes {
        let _ = pass(ctx, idle(), |ui| {
            let room = ui.available_rect_before_wrap();
            let at =
                egui::Rect::from_x_y_ranges(room.right() - view..=room.right(), room.y_range());
            out = ui
                .scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                    laid_as(ui, columns, Setup::default(), false)
                })
                .inner;
        });
    }
    out
}

/// The window's right edge in `ctx`, where [`settled`] lays the view.
fn window_right(ctx: &egui::Context) -> f32 {
    let mut right = 0.0;
    let _ = pass(ctx, idle(), |ui| {
        right = ui.available_rect_before_wrap().right();
    });
    right
}

/// From right to left a column that takes the room the others leave is shared out of the view
/// in every pass as egui_extras shares it from left to right, its right edge at the view's: after
/// the view widens from one its least width overflowed, and after another theme, with another
/// scroll bar, is installed (review E must-fix 1 (b), (c)). kde-breeze states the grid's width;
/// adwaita shows no grid (GN-49), its column line none, so the rest differs by the resize
/// line's width at rest from left to right (decision §12), the README's Limits.
#[test]
fn from_right_to_left_the_rest_follows_the_view_and_the_theme() {
    use native_theme_egui::native_theme::Direction;
    let columns = [
        tables::Column::initial(60.0).resizable(true),
        tables::Column::remainder().clip(true).at_least(120.0),
    ];
    let run = |direction: Direction| {
        let kde = NtTheme::preset(Preset::KdeBreeze);
        let ctx = installed_atlas(&atlas_of(&kde, |c| c.with_direction(direction)));
        let narrow = settled(&ctx, columns, 150.0);
        let wide = settled(&ctx, columns, 400.0);
        let adwaita = NtTheme::preset(Preset::Adwaita);
        atlas_of(&adwaita, |c| c.with_direction(direction)).install(&ctx);
        let other = settled(&ctx, columns, 400.0);
        let mut lines = [0.0; 2];
        let _ = pass(&ctx, idle(), |ui| {
            ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
                let v = ui.visuals();
                lines = [v.table.column_stroke.width, v.table_resize_stroke().width];
            });
        });
        (narrow, wide, other, window_right(&ctx), lines)
    };
    let (narrow, wide, other, right, _) = run(Direction::Rtl);
    let (ltr_narrow, ltr_wide, ltr_other, ltr_right, [column, resize]) = run(Direction::Ltr);
    assert_eq!(narrow.1, ltr_narrow.1, "overflowing");
    assert_eq!(wide.1, ltr_wide.1, "widened");
    assert_eq!(column, 0.0, "adwaita's column line: no grid shown (GN-49)");
    let rest = |shared: &[f32]| shared.get(1).copied();
    assert_eq!(
        rest(&other.1).zip(rest(&ltr_other.1)).map(|(r, l)| r - l),
        Some(resize - column),
        "in the other theme, the line set aside"
    );
    assert_eq!(other.1.first(), ltr_other.1.first(), "the first column");
    assert_ne!(wide.1.get(1), other.1.get(1), "the themes set aside alike");
    // the first column as far in from the view's right edge as from its left left to right
    for ((titles, _), (ltr, _)) in [(wide, ltr_wide), (other, ltr_other)] {
        let inset = ltr[0].left() - (ltr_right - 400.0);
        assert_eq!(right - titles[0].right(), inset, "the right edge");
    }
}

/// From right to left a column that takes the room the others leave, saved with the `serde`
/// feature and read back when the application starts again in a narrower view, is shared out
/// of that view as egui_extras shares it from left to right (review E must-fix 1 (a)).
#[cfg(feature = "serde")]
#[test]
fn from_right_to_left_the_rest_follows_the_view_after_a_restart() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let columns = [
        tables::Column::initial(60.0).resizable(true),
        tables::Column::remainder(),
    ];
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let started =
        |direction: Direction| installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
    let before = started(Direction::Rtl);
    let _ = settled(&before, columns, 400.0);
    // the scope [`settled`] lays the table in
    let mut keep = egui::Id::NULL;
    let _ = pass(&before, idle(), |ui| {
        let room = ui.available_rect_before_wrap();
        ui.scope_builder(egui::UiBuilder::new().max_rect(room), |ui| {
            keep = tables::keep_id(ui, None);
        });
    });
    let after = started(Direction::Rtl);
    tables::carried(&before, &after, keep).map_err(|e| e.to_string())?;
    let ltr = started(Direction::Ltr);
    // from the first pass on
    for n in 0..4 {
        let (_, rtl) = passed(&after, columns, 300.0, 1);
        let (_, ltr) = passed(&ltr, columns, 300.0, 1);
        assert_eq!(rtl, ltr, "pass {n}");
    }
    Ok(())
}

/// Left to right a column given as `table::Column` is egui_extras' own: the same shapes as the
/// same columns given to the builder itself, at rest and while a resize line is dragged. Where
/// the theme states Qt's header sections (`list.header_line_placement` `AliasedClipped`) the
/// table keeps the widths itself (kde-more.md K1085, K1087;
/// `where_the_theme_states_qts_sections_the_rest_is_shared_in_whole_pixels`), so kde-breeze here
/// states none.
#[test]
fn from_left_to_right_the_columns_are_egui_extras_own() {
    let theme =
        NtTheme::preset(Preset::KdeBreeze).with_transform(|r| r.list.header_line_placement = None);
    let draw = |ours: bool| {
        let ctx = installed(&theme);
        let frame = |input: egui::RawInput| {
            pass(&ctx, input, |ui| {
                Table::new(ui).show(|builder, look| {
                    let builder = builder.resizable(true);
                    let builder = if ours {
                        let columns = [
                            tables::Column::initial(60.0).at_least(40.0),
                            tables::Column::auto().clip(true).resizable(true),
                            tables::Column::remainder().at_most(400.0),
                        ];
                        look.columns(builder, columns)
                    } else {
                        builder
                            .column(Column::initial(60.0).at_least(40.0))
                            .column(Column::auto().clip(true).resizable(true))
                            .column(Column::remainder().at_most(400.0))
                    };
                    builder.body(|mut body| {
                        let rows = look.body(&mut body);
                        body.row(look.row_height(), |row| {
                            let _ = rows.row(row, false, |row| {
                                for text in ["a", "a longer text", "c"] {
                                    row.col(|ui| {
                                        ui.label(text);
                                    });
                                }
                            });
                        });
                    });
                });
            })
        };
        let mut shapes = Vec::new();
        for _ in 0..3 {
            shapes.push(flat(&frame(idle()).shapes));
        }
        // egui_extras' first line, at the first column's right edge
        let line = shapes
            .last()
            .and_then(|drawn| {
                drawn.iter().find_map(|s| match s {
                    egui::Shape::LineSegment { points, .. } if points[0].x == points[1].x => {
                        Some(egui::pos2(points[0].x, 0.5 * (points[0].y + points[1].y)))
                    }
                    _ => None,
                })
            })
            .unwrap_or(egui::Pos2::ZERO);
        let _ = frame(pointer(line, true));
        for by in [4.0, 8.0, 12.0] {
            shapes.push(flat(&frame(moved(line + egui::vec2(by, 0.0))).shapes));
        }
        shapes.push(flat(
            &frame(pointer(line + egui::vec2(12.0, 0.0), false)).shapes,
        ));
        shapes
    };
    let (ours, own) = (draw(true), draw(false));
    assert!(ours.iter().flatten().count() > 0);
    assert_eq!(ours, own);
}

/// A double-click at a timed point.
fn clicked_at(at: egui::Pos2, time: f64, pressed: bool) -> egui::RawInput {
    egui::RawInput {
        time: Some(time),
        ..pointer(at, pressed)
    }
}

/// From right to left a double-clicked handle sizes its column by its contents, as egui_extras
/// sizes a column whose line is double-clicked from left to right, and the table's right edge
/// stays where it stood in every pass (review D minor).
#[test]
fn from_right_to_left_a_double_clicked_handle_fits_its_column() {
    use native_theme_egui::native_theme::Direction;
    let column = tables::Column::initial(150.0).resizable(true);
    let other = tables::Column::initial(60.0);
    let fitted = |direction: Direction| {
        let table = Mirrored::read(direction, [column, other]);
        let [first, second] = table.titles(idle());
        let line = if direction == Direction::Rtl {
            egui::pos2(0.5 * (first.left() + second.right()), first.center().y)
        } else {
            egui::pos2(0.5 * (first.right() + second.left()), first.center().y)
        };
        let mut rights = Vec::new();
        for (time, pressed) in [(1.0, true), (1.05, false), (1.1, true), (1.15, false)] {
            rights.push(table.titles(clicked_at(line, time, pressed))[0].right());
        }
        for _ in 0..4 {
            rights.push(table.titles(idle())[0].right());
        }
        let [fitted, _] = table.titles(idle());
        (first, fitted.width(), rights)
    };
    let (before, ltr, _) = fitted(Direction::Ltr);
    let (before_rtl, rtl, rights) = fitted(Direction::Rtl);
    assert!(
        ltr < before.width(),
        "egui_extras fits it: {before:?} {ltr}"
    );
    assert_eq!(rtl, ltr);
    for right in rights {
        assert_eq!(right, before_rtl.right(), "the right edge, each pass");
    }
}

/// kde-more.md K1145, K1146: under kde-breeze a double-clicked handle fits its column to the
/// greater of its title's hint and its cells, and not below `list.header_min_section_size`
/// less the cell margins, which "Name" over "cell" are short of; with the size taken away the
/// column fits to them alone.
#[test]
fn a_double_clicked_handle_fits_its_column_not_below_the_least_section_size() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let column = tables::Column::initial(150.0).resizable(true);
    let other = tables::Column::initial(60.0);
    let fitted = |theme: &NtTheme| {
        let table = Mirrored::set_up(
            theme,
            Direction::Ltr,
            [column, other],
            None,
            Setup::default(),
        );
        let [first, second] = table.titles(idle());
        let line = egui::pos2(0.5 * (first.right() + second.left()), first.center().y);
        for (time, pressed) in [(1.0, true), (1.05, false), (1.1, true), (1.15, false)] {
            let _ = table.titles(clicked_at(line, time, pressed));
        }
        for _ in 0..4 {
            let _ = table.titles(idle());
        }
        let (_, widths) = table.laid(idle());
        let margins = table_margins(&table.ctx);
        (widths.first().copied(), margins)
    };
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let least = light(&kde)
        .list
        .header_min_section_size
        .ok_or("kde-breeze states the least section size at its default font")?;
    let unfloored = NtTheme::preset(Preset::KdeBreeze)
        .with_transform(|r| r.list.header_min_section_size = None);
    let (Some(floored), margins) = fitted(&kde) else {
        return Err("the floored table laid no columns".into());
    };
    let (Some(own), _) = fitted(&unfloored) else {
        return Err("the unfloored table laid no columns".into());
    };
    assert!(own < 150.0, "fitted to its contents: {own}");
    assert!(own + margins < least, "{own} + {margins} short of {least}");
    assert!(
        (floored - (least - margins)).abs() < 0.001,
        "the floor: {floored} against {least} less {margins} (the contents {own})"
    );
    Ok(())
}

/// From right to left a table made resizable as a whole ([`Table::resizable`], egui_extras'
/// `TableBuilder::resizable`) has a handle at each column that does not say, which resizes it
/// with its right edge fixed; one that says it is not resizable has none (review D minor).
#[test]
fn from_right_to_left_a_table_resizable_as_a_whole_resizes_its_columns() {
    use native_theme_egui::native_theme::Direction;
    let setup = Setup {
        resizable: Some(true),
        ..Setup::default()
    };
    let column = tables::Column::initial(60.0);
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let table = Mirrored::set_up(&theme, Direction::Rtl, [column, column], None, setup);
    let [first, second] = table.titles(idle());
    let held = table.drag(first_handle([first, second]), -10.0);
    for [one, _] in &held {
        assert_eq!(one.right(), first.right(), "the first's right edge");
        assert_eq!(one.width(), first.width() + 10.0, "the first, held");
    }
    let fixed = [column.resizable(false), column];
    let table = Mirrored::set_up(&theme, Direction::Rtl, fixed, None, setup);
    let [first, second] = table.titles(idle());
    let (_, out) = table.pass(moved(first_handle([first, second])));
    assert_ne!(
        out.platform_output.cursor_icon,
        egui::CursorIcon::ResizeColumn
    );
    let held = table.drag(first_handle([first, second]), -10.0);
    assert!(held.iter().all(|[one, _]| *one == first), "{held:?}");
}

/// A table keeps its widths as egui_extras keys its own, by its `Ui`'s scope and its salt: a
/// widget added before it leaves them, and [`Look::reset`] resets them with egui_extras' own,
/// each resizable column as the application gives it again, its right edge where it stood
/// (review D minor).
#[test]
fn a_table_keeps_its_widths_by_its_scope_and_salt() {
    use native_theme_egui::native_theme::Direction;
    let setup = Setup {
        salt: Some("files"),
        ..Setup::default()
    };
    let column = tables::Column::initial(60.0).resizable(true);
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let table = Mirrored::set_up(&theme, Direction::Rtl, [column, column], None, setup);
    let [first, second] = table.titles(idle());
    let _ = table.drag(first_handle([first, second]), -10.0);
    let [wide, _] = table.titles(idle());
    assert_eq!(wide.width(), first.width() + 10.0);
    table.setup.set(Setup {
        label: true,
        ..setup
    });
    for _ in 0..3 {
        let [kept, _] = table.titles(idle());
        assert_eq!(kept.width(), wide.width(), "kept after a widget before it");
    }
    table.reset.set(true);
    for _ in 0..4 {
        let _ = table.titles(idle());
    }
    let [reset, _] = table.titles(idle());
    assert_eq!(reset.width(), first.width(), "reset");
    assert_eq!(reset.right(), first.right(), "its right edge");
    // another salt keeps its own
    table.setup.set(Setup {
        salt: Some("other"),
        ..setup
    });
    let _ = table.titles(idle());
    let [other, _] = table.titles(idle());
    assert_eq!(other.width(), first.width());
}

/// Two tables in one `Ui` without salts share the key they keep their columns by, and egui
/// reports it as it reports egui_extras' own clash; with salts of their own neither is reported
/// (review E minor 2).
#[test]
fn two_unsalted_tables_in_one_ui_are_reported() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let column = tables::Column::initial(60.0);
    for (salts, reported) in [([None, None], true), ([Some("a"), Some("b")], false)] {
        let mut keep = egui::Id::NULL;
        let out = pass(&ctx, idle(), |ui| {
            keep = tables::keep_id(ui, None);
            for salt in salts {
                let setup = Setup {
                    salt,
                    ..Setup::default()
                };
                let _ = laid_as(ui, [column, column], setup, false);
            }
        });
        let id = format!("ID {}", keep.short_debug_format());
        let texts = flat(&out.shapes)
            .into_iter()
            .filter(|shape| match shape {
                egui::Shape::Text(text) => text.galley.text().contains(&id),
                _ => false,
            })
            .count();
        assert_eq!(texts > 0, reported, "{salts:?}: {texts}");
    }
}

/// A column's width goes on where the reading direction turns, both ways (review D minor).
#[test]
fn a_tables_widths_go_on_where_the_direction_turns() {
    use native_theme_egui::native_theme::Direction;
    let column = tables::Column::initial(60.0).resizable(true);
    let table = Mirrored::of([column, column]);
    let [first, second] = table.titles(idle());
    let _ = table.drag(first_handle([first, second]), -10.0);
    let [_, second] = table.titles(idle());
    let _ = table.drag(egui::pos2(second.left(), second.center().y), -20.0);
    let (_, rtl) = table.laid(idle());
    assert_eq!(
        rtl.first().map(|first| first + 10.0),
        rtl.get(1).copied(),
        "{rtl:?}"
    );
    table.turn(Direction::Ltr);
    for _ in 0..3 {
        let (_, ltr) = table.laid(idle());
        assert_eq!(ltr, rtl, "left to right");
    }
    table.turn(Direction::Rtl);
    for _ in 0..3 {
        let (_, back) = table.laid(idle());
        assert_eq!(back, rtl, "right to left again");
    }
}

/// A divider beside a right-to-left table, as a side panel's (egui-0.38.0
/// `src/containers/panel.rs`, `Panel::resize_panel`: on the table's layer, as high as the view),
/// dragged and held, leaves the table where it stands: at the view's right edge, its columns as
/// wide (review C should-fix 1). The view is narrowed from the left, so that the view's right
/// edge stays.
#[test]
fn a_divider_dragged_beside_a_right_to_left_table_leaves_it() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
    let column = tables::Column::initial(60.0).resizable(true);
    let divider = egui::Id::unique("divider");
    let start = 9700.0;
    let frame = |input: egui::RawInput| {
        let mut titles = [egui::Rect::NOTHING; 2];
        let _ = pass(&ctx, input, |ui| {
            let x = ui.data(|d| d.get_temp::<f32>(divider)).unwrap_or(start);
            let room = ui.available_rect_before_wrap();
            let line = egui::Rect::from_x_y_ranges(x..=x, room.y_range()).expand(4.0);
            let response = ui.interact(line, divider, egui::Sense::click_and_drag());
            if response.dragged()
                && let Some(at) = response.interact_pointer_pos()
            {
                ui.data_mut(|d| d.insert_temp(divider, at.x));
            }
            let view = egui::Rect::from_x_y_ranges(x + 4.0..=room.right(), room.y_range());
            ui.scope_builder(egui::UiBuilder::new().max_rect(view), |ui| {
                titles = titled(ui, [column, column]);
            });
        });
        titles
    };
    for _ in 0..3 {
        let _ = frame(idle());
    }
    let [first, second] = frame(idle());
    let at = egui::pos2(start, first.center().y);
    let _ = frame(moved(at));
    let _ = frame(pointer(at, true));
    for by in [10.0, 20.0, 30.0] {
        let _ = frame(moved(at + egui::vec2(by, 0.0)));
    }
    let held: Vec<_> = (0..4).map(|_| frame(idle())).collect();
    let moved_to = ctx.data(|d| d.get_temp::<f32>(divider));
    assert_eq!(moved_to, Some(start + 30.0), "the divider was dragged");
    let [one, two] = held.last().copied().ok_or("held")?;
    assert_eq!(one, first, "the first stays");
    assert_eq!(two, second, "the second stays");
    Ok(())
}

/// A cell layout the application gives through `Look::cell_layout` is mirrored from right to
/// left too: a cell's text laid from the left stands at its cell's right (kde-more.md K246), in
/// a justified layout aligned to its start as well.
#[test]
fn the_applications_own_cell_layout_is_mirrored() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let plain = egui::Layout::left_to_right(egui::Align::Center);
    let justified = plain
        .with_main_justify(true)
        .with_main_align(egui::Align::Min);
    for (direction, own) in [Direction::Ltr, Direction::Rtl]
        .into_iter()
        .flat_map(|direction| [(direction, plain), (direction, justified)])
    {
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let mut cell = egui::Rect::NOTHING;
        let mut out = None;
        for _ in 0..3 {
            out = Some(pass(&ctx, idle(), |ui| {
                Table::new(ui).show(|builder, look| {
                    let builder = builder.cell_layout(look.cell_layout(own));
                    look.columns(builder, [tables::Column::exact(100.0)])
                        .body(|mut body| {
                            let rows = look.body(&mut body);
                            body.row(look.row_height(), |row| {
                                let _ = rows.row(row, false, |row| {
                                    look.each_col(row, 1, |row, _| {
                                        cell = row
                                            .col(|ui| {
                                                ui.label("cell");
                                            })
                                            .1
                                            .rect;
                                    });
                                });
                            });
                        });
                });
            }));
        }
        let out = out.ok_or("no pass")?;
        let text = painted_text(&out, "cell")?;
        let at = text.galley.rect.translate(text.pos.to_vec2());
        let near_right = cell.right() - at.right() < at.left() - cell.left();
        let rtl = direction == Direction::Rtl;
        assert_eq!(near_right, rtl, "{direction:?} {own:?}: {at:?} in {cell:?}");
    }
    Ok(())
}

/// kde-more.md K248: the title of a section that holds a selected cell is in the face of
/// `list.header_label(SELECTED)` (kde-breeze: 700 over the header's 400), the others in the
/// header's own; a title's width ([`tables::Look::title_width`], kde-breeze stating Qt's sections)
/// is its section's size hint, 12 plus its text's width in the selected face as the section
/// measures it (K1117, [`label_width`]),
/// whether a row is selected or not (the least section size taken away, so that the empty
/// title's hint shows). With a font plan of a face for each weight the two are
/// `Name` families of their own.
#[test]
fn a_title_over_a_selected_cell_is_in_its_selected_face() -> TestResult {
    use native_theme_egui::fonts::{FontBytes, FontPlan};
    let theme = NtTheme::preset(Preset::KdeBreeze)
        .with_transform(|r| r.list.header_min_section_size = None);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let own = egui::FontDefinitions::default();
    let bytes = |name: &str| FontBytes::Shared(std::sync::Arc::from(own.font_data[name].bytes()));
    let (rest, bold) = (
        light.list.header_label(q(S::NONE, false)),
        light.list.header_label(q(S::SELECTED, false)),
    );
    assert_eq!((rest.weight, bold.weight), (400, 700));
    let plan = FontPlan::new()
        .face(&rest.family, rest.weight, rest.style, bytes("Ubuntu-Light"))
        .face(&bold.family, bold.weight, bold.style, bytes("Hack"));
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
        .fonts(plan)
        .build()
        .map_err(|e| format!("{e:?}"))?;
    let (rest_family, bold_family) = (atlas.font_family(&rest), atlas.font_family(&bold));
    assert!(
        matches!(bold_family, egui::FontFamily::Name(_)),
        "{bold_family:?}"
    );
    assert_ne!(rest_family, bold_family);
    let ctx = installed_atlas(&atlas);
    for selected in [None, Some(1)] {
        let mut widths = (0.0, 0.0);
        let mut shown = |input| {
            pass(&ctx, input, |ui| {
                Table::new(ui).show(|builder, look| {
                    widths = (
                        look.title_width("Modified date", None),
                        look.title_width("", None),
                    );
                    builder
                        .column(Column::exact(80.0))
                        .header(look.header_height(), |mut row| {
                            let _ = look.title(&mut row, "Name", None);
                        })
                        .body(|mut body| {
                            let r = look.body(&mut body);
                            for i in 0..2 {
                                body.row(look.row_height(), |row| {
                                    let _ = r.row(row, selected == Some(i), |row| {
                                        let _ = row.col(|ui| {
                                            ui.label("cell");
                                        });
                                    });
                                });
                            }
                        });
                });
            })
        };
        let _ = shown(at(0.0));
        let _ = shown(at(0.1));
        let out = shown(at(0.2));
        let title = painted_text(&out, "Name")?;
        let family = title.galley.job.sections[0].format.font_id.family.clone();
        let want = if selected.is_some() {
            &bold_family
        } else {
            &rest_family
        };
        assert_eq!(&family, want, "{selected:?}");
        let size = title.galley.job.sections[0].format.font_id.size;
        // kde-breeze states Qt's sections: a title is its section's hint, 12 more than its
        // label's width in the bold face, the empty one 12 (K1117)
        let in_bold = label_width(&ctx, &egui::FontId::new(size, bold_family.clone()))?;
        assert!(in_bold > 0.0, "{in_bold}");
        assert!(
            (widths.0 - widths.1 - in_bold).abs() < 0.01,
            "{selected:?}: {widths:?} {in_bold}"
        );
    }
    // a table that selects columns: the selected column's own title, a cell chosen in no other
    let ctx = installed_atlas(&atlas);
    let place = std::cell::Cell::new(egui::Pos2::ZERO);
    let shown = |input| {
        pass(&ctx, input, |ui| {
            Table::new(ui)
                .selection(tables::Selection::Columns)
                .show(|builder, look| {
                    builder
                        .columns(Column::exact(80.0), 2)
                        .header(look.header_height(), |mut row| {
                            place.set(look.title(&mut row, "Name", None).rect.center());
                            let _ = look.title(&mut row, "Size", None);
                        })
                        .body(|mut body| {
                            let r = look.body(&mut body);
                            body.row(look.row_height(), |row| {
                                let _ = r.row(row, false, |row| {
                                    for _ in 0..2 {
                                        let _ = row.col(|ui| {
                                            ui.label("cell");
                                        });
                                    }
                                });
                            });
                        });
                });
        })
    };
    for _ in 0..3 {
        let _ = shown(idle());
    }
    let _ = shown(pointer(place.get(), true));
    let _ = shown(pointer(place.get(), false));
    let _ = shown(idle());
    let out = shown(idle());
    for (text, want) in [("Name", &bold_family), ("Size", &rest_family)] {
        let title = painted_text(&out, text)?;
        let sections = &title.galley.job.sections;
        let family = sections.first().map(|s| &s.format.font_id.family);
        assert_eq!(family, Some(want), "{text}, the first column selected");
    }
    Ok(())
}

/// The width of "Modified date" in `font` as a title's section measures its label
/// ([`tables::Look::title_width`]): Qt's `QFontMetrics::size` at scale 1
/// (`native_theme_egui::fonts::natural_width`, K1117) in the faces of `font`'s family, one an
/// atlas named included (`native_theme_egui::fonts::family_definitions`), which reaches the
/// test's faces (egui's own Ubuntu-Light and Hack); an error where it does not.
fn label_width(ctx: &egui::Context, font: &egui::FontId) -> Result<f32, String> {
    native_theme_egui::fonts::family_definitions(ctx, &font.family)
        .and_then(|defs| native_theme_egui::fonts::natural_width(&defs, font, LONG_TITLE, 1.0))
        .ok_or_else(|| format!("Qt's size does not reach {font:?}"))
}

/// The title [`label_width`] measures.
const LONG_TITLE: &str = "Modified date";

/// Probe Q56's labels and each one's width in the bold copy of the header's font, Noto Sans
/// 10 pt, as Qt gave it (`QFontMetrics(bold).size(0, text).width()`, offscreen Qt 6.12.1, the
/// same at 1 and 0.75; `kde-measure/q56/out_q56_hint_h_light_x1_run1.txt`, K1117): 33 of its 34,
/// the Hebrew "שם הקובץ" aside, which has faces of its own ([`Q79_BOLD_SIZES`]).
const Q56_BOLD_SIZES: [(&str, f32); 33] = [
    ("", 0.0),
    ("A", 9.0),
    ("i", 4.0),
    ("W", 13.0),
    ("1", 8.0),
    ("12", 15.0),
    ("123", 23.0),
    ("Bb", 17.0),
    ("Ccc", 22.0),
    ("Kind", 30.0),
    ("Name", 39.0),
    ("Size", 26.0),
    ("Type", 31.0),
    ("Owner", 44.0),
    ("Abcde", 40.0),
    ("Abcdefg", 54.0),
    ("Abcdefgh", 62.0),
    ("Abcdefghi", 66.0),
    ("Abcdefghij", 70.0),
    ("Permissions", 79.0),
    ("Owner group", 86.0),
    ("Date created", 84.0),
    ("Size in bytes", 80.0),
    ("Modified date", 91.0),
    ("1234567890", 75.0),
    ("2026-12-25 22:56", 105.0),
    ("iiiiiiiiiiiiiiii", 62.0),
    ("WWWWWWWW", 101.0),
    ("Last accessed time", 122.0),
    ("Path to the file on disk", 148.0),
    ("A very long column header label here", 242.0),
    ("Módosítás dátuma", 121.0),
    ("Two\nlines", 31.0),
];

/// Probe Q79's labels with Hebrew letters and each one's width in the bold copy of the header's
/// font, Noto Sans 10 pt, as Qt gave it (kde-more.md K1280): the letters in DejaVu Sans Bold,
/// which Noto Sans fell back to there, the spaces, brackets and Latin words in Noto Sans Bold;
/// the empty one first, as the others are measured over it.
const Q79_BOLD_SIZES: [(&str, f32); 10] = [
    ("", 0.0),
    ("שם הקובץ", 62.0),
    ("שם", 19.0),
    ("גודל", 26.0),
    ("תאריך שינוי", 69.0),
    ("סוג", 20.0),
    ("בעלים", 38.0),
    ("הרשאות", 50.0),
    ("גודל (KB)", 56.0),
    ("File קובץ", 57.0),
];

/// kde-more.md K1117 (probe Q56): a section sized to its contents measures its label by
/// `QFontMetrics(bold).size(0, text).width()`, its widest line's, which is not the ceiling of the
/// bold advance for "Path to the file on disk" (146.09, `size` 148) or a two-line label. Under
/// kde-breeze at 10 pt, with the system's Noto Sans faces as the header's, every title of Q56's
/// labels ([`Q56_BOLD_SIZES`]) is Qt's width over the empty one's, at 1 and 0.75; skipped where
/// the system has no Noto Sans Regular or Bold.
#[cfg(feature = "system-fonts")]
#[test]
fn a_sections_label_is_qts_size_of_its_widest_line_in_the_bold_face() -> TestResult {
    match noto_sans("K1117") {
        Some(faces) => sections_are_qts(&Q56_BOLD_SIZES, faces, None),
        None => Ok(()),
    }
}

/// kde-more.md K1280 (probe Q79): a title with Hebrew letters is measured in the faces that draw
/// it: over Noto Sans with DejaVu Sans Bold to fall back to, each letter in the one and the rest
/// in the other, every title of Q79's ([`Q79_BOLD_SIZES`]) is Qt's width over the empty one's.
/// Measured in the header's own face, which has no such letter, "שם הקובץ" was 57 and its column
/// 5 px narrower than Qt's. Skipped where the system has no Noto Sans or no DejaVu Sans Bold;
/// `hebrew_title` holds the rule in faces of its own.
#[cfg(feature = "system-fonts")]
#[test]
fn a_hebrew_sections_label_is_measured_in_the_faces_that_draw_it() -> TestResult {
    use native_theme_egui::native_theme::{FontStyle, fonts::system_face};
    let fallback = system_face("DejaVu Sans", 700, FontStyle::Normal);
    let Some(fallback) = fallback.filter(|face| face.index == 0 && face.weight == 700) else {
        println!("K1280 replay skipped: no DejaVu Sans Bold");
        return Ok(());
    };
    let Some(faces) = noto_sans("K1280") else {
        return Ok(());
    };
    let mut base = egui::FontDefinitions::empty();
    let data = egui::FontData::from_owned(fallback.data.to_vec());
    base.font_data.insert("fallback".to_owned(), data.into());
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        base.families.insert(family, vec!["fallback".to_owned()]);
    }
    sections_are_qts(&Q79_BOLD_SIZES, faces, Some(base))
}

/// The system's Noto Sans Regular and Bold, for the replay of the fact row `row`; `None`, said in
/// the test's output, where it has not both, each in a file of its own.
#[cfg(feature = "system-fonts")]
fn noto_sans(row: &str) -> Option<[std::sync::Arc<[u8]>; 2]> {
    use native_theme_egui::native_theme::{FontStyle, fonts::system_face};
    let (Some(regular), Some(bold)) = (
        system_face("Noto Sans", 400, FontStyle::Normal),
        system_face("Noto Sans", 700, FontStyle::Normal),
    ) else {
        println!("{row} replay skipped: no Noto Sans Regular or Bold");
        return None;
    };
    if regular.index != 0 || bold.index != 0 || bold.weight != 700 {
        println!("{row} replay skipped: Noto Sans is not one face a file at weight 700");
        return None;
    }
    Some([regular.data, bold.data])
}

/// That every label of `sizes`, the empty one first, makes its title as much wider than the
/// empty one's as it says, under kde-breeze at 10 pt with the faces `regular` and `bold` as the
/// header's over the fonts `base` (egui's own where `None`), at 1 and 0.75.
pub(super) fn sections_are_qts(
    sizes: &[(&str, f32)],
    [regular, bold]: [std::sync::Arc<[u8]>; 2],
    base: Option<egui::FontDefinitions>,
) -> TestResult {
    use native_theme_egui::fonts::{FontBytes, FontPlan};
    let theme = rows::breeze(10.0).with_transform(|r| r.list.header_min_section_size = None);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let (rest, selected) = (
        light.list.header_label(q(S::NONE, false)),
        light.list.header_label(q(S::SELECTED, false)),
    );
    assert_eq!(
        selected.weight, 700,
        "the selected title's face is the bold one"
    );
    let plan = FontPlan::new()
        .face(
            &rest.family,
            rest.weight,
            rest.style,
            FontBytes::Shared(regular),
        )
        .face(
            &selected.family,
            selected.weight,
            selected.style,
            FontBytes::Shared(bold),
        );
    let plan = match base {
        Some(base) => plan.with_base(base),
        None => plan,
    };
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
        .fonts(plan)
        .build()
        .map_err(|e| format!("{e:?}"))?;
    let ctx = installed_atlas(&atlas);
    for ppp in [1.0, 0.75] {
        ctx.set_pixels_per_point(ppp);
        let mut widths = Vec::new();
        for time in [0.0, 0.1] {
            widths.clear();
            let _ = pass(&ctx, at(time), |ui| {
                Table::new(ui).show(|builder, look| {
                    for (label, _) in sizes {
                        widths.push(look.title_width(label, None));
                    }
                    builder
                        .column(Column::exact(80.0))
                        .header(look.header_height(), |_| {})
                        .body(|_| {});
                });
            });
        }
        let empty = widths.first().copied().ok_or("no width")?;
        for ((label, qt), width) in sizes.iter().zip(&widths) {
            assert!(
                (width - empty - qt).abs() < 0.001,
                "{label:?} at {ppp}: {} over the empty title, Qt's {qt}",
                width - empty
            );
        }
    }
    Ok(())
}

/// The widths [`tables::Look::title_width`] gives under `theme`, with a face for the header's
/// weight and another for the selected title's (K248's bold), in a table whose header shows the
/// sort indicator where `shown` and whose title is sorted where `sorted_title`: of
/// "Modified date", of "", of "ID", of "Modified date" sorted; the width of
/// "Modified date" in the bold title's face as a section measures it ([`label_width`]); and the
/// cell margins left and right together.
fn title_widths(
    theme: &NtTheme,
    (shown, sorted_title): (bool, bool),
) -> Result<([f32; 4], f32, f32), String> {
    use native_theme_egui::fonts::{FontBytes, FontPlan};
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let own = egui::FontDefinitions::default();
    let bytes = |name: &str| FontBytes::Shared(std::sync::Arc::from(own.font_data[name].bytes()));
    let (rest, bold) = (
        light.list.header_label(q(S::NONE, false)),
        light.list.header_label(q(S::SELECTED, false)),
    );
    let plan = FontPlan::new()
        .face(&rest.family, rest.weight, rest.style, bytes("Ubuntu-Light"))
        .face(&bold.family, bold.weight, bold.style, bytes("Hack"));
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
        .fonts(plan)
        .build()
        .map_err(|e| format!("{e:?}"))?;
    let header = atlas
        .list_header_font(egui::Theme::Light)
        .map_err(|e| format!("{e:?}"))?;
    let font = egui::FontId::new(header.size, atlas.font_family(&bold));
    let ctx = installed_atlas(&atlas);
    let mut widths = [0.0; 4];
    let sort = sorted_title.then_some(Sort::Ascending);
    for time in [0.0, 0.1] {
        let _ = pass(&ctx, at(time), |ui| {
            Table::new(ui).sort_indicator(shown).show(|builder, look| {
                widths = [
                    look.title_width("Modified date", None),
                    look.title_width("", None),
                    look.title_width("ID", None),
                    look.title_width("Modified date", Some(Sort::Ascending)),
                ];
                builder
                    .column(Column::exact(80.0))
                    .header(look.header_height(), |mut row| {
                        let _ = look.title(&mut row, "Name", sort);
                    })
                    .body(|_| {});
            });
        });
    }
    let qt = label_width(&ctx, &font)?;
    Ok((widths, qt, table_margins(&ctx)))
}

/// The cell margins left and right together of a table in `ctx`: its `Role::List` scope's,
/// which [`Table::show`] lays it in.
fn table_margins(ctx: &egui::Context) -> f32 {
    let mut margins = 0.0;
    let _ = pass(ctx, idle(), |ui| {
        margins = ui
            .native_scope(Role::List, RoleVariant::Normal, |ui| {
                ui.visuals().table.cell_margin.sum().x
            })
            .inner;
    });
    margins
}

/// kde-more.md K1117 (probe Q56): where the theme states Qt's header sections (kde-breeze,
/// `list.header_line_placement` `AliasedClipped`), a title's section is its size hint: 12 + Wb,
/// Wb the label's width in the bold face as the section measures it ([`label_width`]: Qt's
/// `QFontMetrics::size` in the test's face, egui's own Hack, in the family the atlas named
/// for it), 14 more on every title while the
/// header shows the sort indicator, as it does where the application says so and where a title
/// of the table is sorted (offscreen Qt 6.12.1: `setSortingEnabled(true)` shows it, its room per
/// header, not per section; the q56-rows addendum), here with the least section size taken away
/// (its floor: [`a_title_sized_to_its_contents_is_never_below_the_least_section_size`]). Where
/// the theme does not (adwaita), the indicator shown changes no title that is not sorted.
#[test]
fn where_the_theme_states_qts_sections_a_title_is_its_sections_hint() -> TestResult {
    let kde = NtTheme::preset(Preset::KdeBreeze)
        .with_transform(|r| r.list.header_min_section_size = None);
    assert_eq!(
        light(&kde).list.header_line_placement,
        Some(native_theme_egui::native_theme::HeaderLinePlacement::AliasedClipped)
    );
    let ([long, empty, short, sorted], wb, _) = title_widths(&kde, (false, false))?;
    let ([long_shown, empty_shown, short_shown, sorted_shown], _, _) =
        title_widths(&kde, (true, false))?;
    let ([long_by_sort, empty_by_sort, _, sorted_by_sort], _, _) =
        title_widths(&kde, (false, true))?;
    assert!(empty < short && short < long, "{empty} {short} {long}");
    assert!(
        (long - empty - wb).abs() < 0.001,
        "12 + Wb against 12: {long} {empty} {wb}"
    );
    assert!(
        (sorted - long - 14.0).abs() < 0.001,
        "a sorted title: {sorted} {long}"
    );
    for (name, width, plain) in [
        ("shown", long_shown, long),
        ("shown", empty_shown, empty),
        ("shown", short_shown, short),
        ("a title sorted", long_by_sort, long),
        ("a title sorted", empty_by_sort, empty),
    ] {
        assert!(
            (width - plain - 14.0).abs() < 0.001,
            "every title while the indicator is {name}: {width} {plain}"
        );
    }
    assert!(
        (sorted_shown - sorted).abs() < 0.001 && (sorted_by_sort - sorted).abs() < 0.001,
        "sorted, shown or not"
    );
    let ctx = installed(&NtTheme::preset(Preset::Adwaita));
    let mut own = [0.0; 2];
    for (time, shown) in [(0.0, false), (0.1, false), (0.2, true), (0.3, true)] {
        let _ = pass(&ctx, at(time), |ui| {
            Table::new(ui).sort_indicator(shown).show(|builder, look| {
                let at = usize::from(shown);
                if let Some(width) = own.get_mut(at) {
                    *width = look.title_width("Modified date", None);
                }
                builder
                    .column(Column::exact(80.0))
                    .header(look.header_height(), |mut row| {
                        let _ = look.title(&mut row, "Name", None);
                    })
                    .body(|_| {});
            });
        });
    }
    let [hidden, shown] = own;
    assert!(hidden > 0.0, "{own:?}");
    assert_eq!(hidden, shown, "adwaita: the indicator shown adds nothing");
    Ok(())
}

/// K1117's indicator room on every title while one is sorted: a sort set on the last title, or
/// taken away, reaches the titles laid before it in the next pass only, so the table asks for
/// that pass at once, and for none while the sort stays as it is; in it, every title has the
/// room (kde-breeze, its least section size taken away, which would floor the room away).
#[test]
fn a_sort_set_or_taken_away_asks_for_the_pass_in_which_the_titles_agree() -> TestResult {
    let ctx = installed(
        &NtTheme::preset(Preset::KdeBreeze)
            .with_transform(|r| r.list.header_min_section_size = None),
    );
    let lay = |time: f64, sorted: bool| -> Result<(std::time::Duration, f32), String> {
        let mut first = 0.0;
        let out = pass(&ctx, at(time), |ui| {
            Table::new(ui).show(|builder, look| {
                first = look.title_width("Name", None);
                builder
                    .column(Column::exact(80.0))
                    .column(Column::exact(80.0))
                    .header(look.header_height(), |mut row| {
                        let _ = look.title(&mut row, "Name", None);
                        let sort = sorted.then_some(Sort::Ascending);
                        let _ = look.title(&mut row, "Size", sort);
                    })
                    .body(|_| {});
            });
        });
        Ok((super::busy::repaint_delay(&out)?, first))
    };
    let mut time = 0.0;
    let mut step = |sorted: bool| {
        time += 1.0;
        lay(time, sorted)
    };
    for _ in 0..3 {
        let _ = step(false)?;
    }
    let (still, plain) = step(false)?;
    assert!(
        !still.is_zero(),
        "the premise: an unsorted table at rest asks for no pass"
    );
    let (set, _) = step(true)?;
    assert!(set.is_zero(), "a sort set asks for the next pass");
    let (_, roomy) = step(true)?;
    assert!(
        (roomy - plain - 14.0).abs() < 0.001,
        "the first title has the room in the next pass: {roomy} {plain}"
    );
    let mut kept = Vec::new();
    for _ in 0..3 {
        kept.push(step(true)?.0);
    }
    assert!(
        kept.last().is_some_and(|delay| !delay.is_zero()),
        "a sort kept asks for no pass once the table is still: {kept:?}"
    );
    let (gone, _) = step(false)?;
    assert!(gone.is_zero(), "a sort taken away asks for the next pass");
    let (_, back) = step(false)?;
    assert!(
        (back - plain).abs() < 0.001,
        "the room gone: {back} {plain}"
    );
    let mut rest = Vec::new();
    for _ in 0..3 {
        rest.push(step(false)?.0);
    }
    assert!(
        rest.last().is_some_and(|delay| !delay.is_zero()),
        "then no pass more once the table is still: {rest:?}"
    );
    Ok(())
}

/// kde-more.md K1117, K1146: `list.header_min_section_size` (kde-breeze: stated at its default
/// font) is the floor of a section sized to its contents, so a title's width is the greater of
/// its hint and that size less the cell margins, the sort indicator shown or not, and with the
/// size taken away the hint alone.
#[test]
fn a_title_sized_to_its_contents_is_never_below_the_least_section_size() -> TestResult {
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let least = light(&kde)
        .list
        .header_min_section_size
        .ok_or("kde-breeze states the least section size at its default font")?;
    let unfloored = NtTheme::preset(Preset::KdeBreeze)
        .with_transform(|r| r.list.header_min_section_size = None);
    for setup in [(false, false), (true, false), (false, true)] {
        let (floored, _, margins) = title_widths(&kde, setup)?;
        let (hints, _, _) = title_widths(&unfloored, setup)?;
        let [long, empty, ..] = hints;
        assert!(
            empty + margins < least && long + margins > least,
            "{setup:?}: the empty title below the floor, the long one above: {hints:?} {least}"
        );
        for (width, hint) in floored.iter().zip(hints) {
            assert!(
                (width - hint.max(least - margins)).abs() < 0.001,
                "{setup:?}: {floored:?} against the hints {hints:?}, {least} less {margins}"
            );
        }
    }
    Ok(())
}

/// K1117's hint is a section's sized to its contents ("A section sized to its contents"): under
/// kde-breeze a column given as `Column::auto` takes it, one given an exact width keeps its
/// label's width with its padding, so a narrow title "#" lays no wider than its label needs.
#[test]
fn the_sections_hint_is_a_column_sized_to_its_contents_alone() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut seen = None;
    for time in [0.0, 0.1] {
        let _ = pass(&ctx, at(time), |ui| {
            Table::new(ui).show(|builder, look| {
                let columns = [tables::Column::exact(30.0), tables::Column::auto()];
                let builder = look.columns(builder, columns);
                seen = Some((
                    look.fits_contents(0),
                    look.fits_contents(1),
                    look.title_room("#", None, false),
                    look.title_width("#", None),
                ));
                builder
                    .header(look.header_height(), |mut row| {
                        look.each_col(&mut row, 2, |row, index| {
                            let _ = look.title(row, if index == 0 { "#" } else { "Name" }, None);
                        });
                    })
                    .body(|_| {});
            });
        });
    }
    let (exact, auto, label, hint) = seen.ok_or("the table laid")?;
    assert!(!exact && auto, "exact {exact}, auto {auto}");
    assert!(label < hint, "the label's width {label}, the hint {hint}");
    Ok(())
}

/// A striped table of two columns 80 wide and three rows, the second selected, in a view
/// `view` wide at the window's right edge, in `preset` read in `direction`: its titles'
/// rectangles in the application's order, the rows' rectangles, and the pass's shapes.
fn rows_in_view(
    preset: Preset,
    direction: native_theme_egui::native_theme::Direction,
    view: f32,
) -> ([egui::Rect; 2], Vec<egui::Rect>, Vec<egui::Shape>) {
    let (titles, rows, shapes, _) = rows_in(&NtTheme::preset(preset), direction, view);
    (titles, rows, shapes)
}

/// [`rows_in_view`] in `theme`, and the view's rectangle.
fn rows_in(
    theme: &NtTheme,
    direction: native_theme_egui::native_theme::Direction,
    view: f32,
) -> (
    [egui::Rect; 2],
    Vec<egui::Rect>,
    Vec<egui::Shape>,
    egui::Rect,
) {
    let (titles, rows, shapes, seen) = rows_shrunk(theme, direction, view, false);
    let shapes = shapes.into_iter().map(|(shape, _)| shape).collect();
    (titles, rows, shapes, seen)
}

/// Shapes, each with the clip it is drawn in.
type Clipped = Vec<(egui::Shape, egui::Rect)>;

/// [`rows_in`], the table shrunk to its columns where `shrink` says so (`TableBuilder::auto_shrink`,
/// egui_extras' default), else as wide as the view; each shape with the clip it is drawn in.
fn rows_shrunk(
    theme: &NtTheme,
    direction: native_theme_egui::native_theme::Direction,
    view: f32,
    shrink: bool,
) -> ([egui::Rect; 2], Vec<egui::Rect>, Clipped, egui::Rect) {
    let ctx = installed_atlas(&atlas_of(theme, |c| c.with_direction(direction)));
    let mut titles = [egui::Rect::NOTHING; 2];
    let mut rows = Vec::new();
    let mut seen = egui::Rect::NOTHING;
    let column = tables::Column::initial(80.0);
    let mut out = None;
    for _ in 0..3 {
        rows.clear();
        out = Some(pass(&ctx, idle(), |ui| {
            let room = ui.available_rect_before_wrap();
            let at =
                egui::Rect::from_x_y_ranges(room.right() - view..=room.right(), room.y_range());
            seen = at;
            ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                Table::new(ui).striped(true).show(|builder, look| {
                    let builder = if shrink {
                        builder
                    } else {
                        builder.auto_shrink(false)
                    };
                    look.columns(builder, [column, column])
                        .header(look.header_height(), |mut row| {
                            look.each_col(&mut row, 2, |row, i| {
                                let text = ["Name", "Size"].get(i).copied().unwrap_or_default();
                                let rect = look.title(row, text, None).rect;
                                if let Some(title) = titles.get_mut(i) {
                                    *title = rect;
                                }
                            });
                        })
                        .body(|mut body| {
                            let lines = look.body(&mut body);
                            for index in 0..3 {
                                body.row(look.row_height(), |row| {
                                    let response = lines.row(row, index == 1, |row| {
                                        look.each_col(row, 2, |row, _| {
                                            row.col(|ui| {
                                                ui.label("cell");
                                            });
                                        });
                                    });
                                    rows.push(response.rect);
                                });
                            }
                        });
                });
            });
        }));
    }
    let shapes = out
        .map(|out| {
            out.shapes
                .into_iter()
                .flat_map(|clipped| {
                    let clip = clipped.clip_rect;
                    flat_shape(clipped.shape)
                        .into_iter()
                        .map(move |shape| (shape, clip))
                })
                .collect()
        })
        .unwrap_or_default();
    (titles, rows, shapes, seen)
}

/// The row fills and the grid's lines of `shapes` that reach below `body`, the rows, within the
/// 1000 px under it: the view's own fill, taller than the rows, aside (kde-more.md K256: nothing
/// is drawn below the last row).
fn below_the_rows(shapes: &[egui::Shape], body: egui::Rect) -> Vec<egui::Shape> {
    let below = egui::Rect::from_x_y_ranges(
        f32::NEG_INFINITY..=f32::INFINITY,
        body.bottom() + 0.5..=body.bottom() + 1000.0,
    );
    shapes
        .iter()
        .filter(|shape| match shape {
            egui::Shape::Rect(r) => {
                r.fill.a() > 0 && r.rect.height() < body.height() - 1.0 && r.rect.intersects(below)
            }
            egui::Shape::LineSegment { points, .. } => {
                egui::Rect::from_two_pos(points[0], points[1]).intersects(below)
            }
            _ => false,
        })
        .cloned()
        .collect()
}

/// K256: a row's fill, an alternate row's and the selected row's highlight, and the grid, end
/// at the last column's far edge, its left edge right to left; the rest of the view is the
/// view's own, and the grid's vertical line stands on each column's left edge right to left,
/// on its right edge left to right (kde-more.md K256).
#[test]
fn a_tables_rows_and_grid_end_at_its_last_column() {
    use native_theme_egui::native_theme::Direction;
    for direction in [Direction::Ltr, Direction::Rtl] {
        let (titles, rows, shapes) = rows_in_view(Preset::KdeBreeze, direction, 400.0);
        let [first, last] = titles;
        let span = first.union(last);
        assert!(span.width() < 400.0 - 1.0, "{direction:?}: {span:?}");
        let body = rows
            .iter()
            .fold(egui::Rect::NOTHING, |body, row| body.union(*row));
        assert_eq!(body.x_range(), span.x_range(), "{direction:?}: the rows");
        let below = below_the_rows(&shapes, body);
        assert!(below.is_empty(), "{direction:?}: below the rows {below:?}");
        let rtl = direction == Direction::Rtl;
        // each column's line: its left edge from right to left, its right edge left to right
        let edge = |title: egui::Rect| {
            if rtl {
                title.left() - 0.5
            } else {
                title.right() + 0.5
            }
        };
        let within = |rect: egui::Rect| rect.left() >= span.left() && rect.right() <= span.right();
        // the rows' height across the whole window
        let band = egui::Rect::from_x_y_ranges(
            f32::NEG_INFINITY..=f32::INFINITY,
            body.top() + 1.0..=body.bottom() - 1.0,
        );
        let mut upright = Vec::new();
        let mut fills = 0;
        for shape in &shapes {
            match shape {
                // the view's own fill runs across it
                egui::Shape::Rect(r) if r.fill.a() > 0 && r.rect.width() < 400.0 - 1.0 => {
                    if !r.rect.intersects(band) {
                        continue;
                    }
                    fills += 1;
                    assert!(
                        within(r.rect),
                        "{direction:?}: a row's fill {r:?} beyond {span:?}"
                    );
                }
                egui::Shape::LineSegment { points, .. } => {
                    let line = egui::Rect::from_two_pos(points[0], points[1]);
                    if !line.intersects(band) {
                        continue;
                    }
                    if points[0].x == points[1].x {
                        upright.push(points[0].x);
                    } else {
                        assert!(
                            within(line),
                            "{direction:?}: a row's line {line:?} beyond {span:?}"
                        );
                    }
                }
                _ => {}
            }
        }
        assert!(fills >= 2, "{direction:?}: the stripe and the highlight");
        upright.sort_by(f32::total_cmp);
        upright.dedup();
        let mut want = vec![edge(first), edge(last)];
        want.sort_by(f32::total_cmp);
        assert_eq!(upright, want, "{direction:?}: the grid's upright lines");
    }
}

/// Where a table's columns fill its view the grid's line at the last column's far edge lies on
/// that column's last pixel inside the view, as Breeze's on a column's last pixel (kde-more.md
/// K256: x 239 of three columns of 80), not beyond it in the frame's padding, from left to right
/// and from right to left.
#[test]
fn a_far_line_lies_inside_a_view_the_columns_fill() {
    use native_theme_egui::native_theme::Direction;
    for direction in [Direction::Ltr, Direction::Rtl] {
        let ctx = installed_atlas(&atlas_of(&NtTheme::preset(Preset::KdeBreeze), |c| {
            c.with_direction(direction)
        }));
        let mut row = egui::Rect::NOTHING;
        let mut show = |ui: &mut egui::Ui| {
            ui.set_max_width(300.0);
            Table::new(ui).show(|builder, look| {
                let first = tables::Column::exact(80.0);
                look.columns(builder.vscroll(false), [first, tables::Column::remainder()])
                    .body(|mut body| {
                        let rows = look.body(&mut body);
                        body.row(look.row_height(), |r| {
                            row = rows
                                .row(r, false, |r| {
                                    look.each_col(r, 2, |r, _| {
                                        r.col(|_| {});
                                    });
                                })
                                .rect;
                        });
                    });
            });
        };
        for _ in 0..3 {
            let _ = pass(&ctx, idle(), &mut show);
        }
        let out = pass(&ctx, idle(), &mut show);
        let mut upright: Vec<f32> = flat(&out.shapes)
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::LineSegment { points: [a, b], .. } if a.x == b.x => Some(a.x),
                _ => None,
            })
            .collect();
        upright.sort_by(f32::total_cmp);
        upright.dedup();
        let (far, other) = if direction == Direction::Rtl {
            (row.left() + 0.5, upright.last().copied())
        } else {
            (row.right() - 0.5, upright.first().copied())
        };
        assert_eq!(upright.len(), 2, "{direction:?}: {upright:?} in {row:?}");
        assert!(
            upright.contains(&far),
            "{direction:?}: {upright:?}, {row:?}"
        );
        assert_ne!(other, Some(far), "{direction:?}: the line between the two");
    }
}

/// In a table as wide as its columns, which end where its view does, the same line lies on the
/// last column's last pixel, not in the frame's padding beside the frame's own line, where the
/// two look as one line doubled: at the end the text reads to, light and dark.
#[test]
fn a_far_line_of_a_table_as_wide_as_its_columns_leaves_the_frames_alone() {
    use native_theme_egui::native_theme::Direction;
    for (scheme, direction) in [
        (egui::Theme::Light, Direction::Ltr),
        (egui::Theme::Dark, Direction::Ltr),
        (egui::Theme::Light, Direction::Rtl),
    ] {
        let ctx = installed_atlas(&atlas_of(&NtTheme::preset(Preset::KdeBreeze), |c| {
            c.with_direction(direction)
        }));
        ctx.set_theme(scheme);
        let mut row = egui::Rect::NOTHING;
        let mut show = |ui: &mut egui::Ui| {
            Table::new(ui).show(|builder, look| {
                look.columns(builder.vscroll(false), [tables::Column::exact(80.0); 2])
                    .body(|mut body| {
                        let rows = look.body(&mut body);
                        body.row(look.row_height(), |r| {
                            row = rows
                                .row(r, false, |r| {
                                    look.each_col(r, 2, |r, _| {
                                        r.col(|_| {});
                                    });
                                })
                                .rect;
                        });
                    });
            });
        };
        for _ in 0..3 {
            let _ = pass(&ctx, idle(), &mut show);
        }
        let out = pass(&ctx, idle(), &mut show);
        let case = format!("{scheme:?} {direction:?}");
        let mut upright: Vec<f32> = flat(&out.shapes)
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::LineSegment { points: [a, b], .. } if a.x == b.x => Some(a.x),
                _ => None,
            })
            .collect();
        upright.sort_by(f32::total_cmp);
        upright.dedup();
        assert_eq!(upright.len(), 2, "{case}: {upright:?} in {row:?}");
        // the frame's own line, a stroked box round the rows
        let frame = rects(&out)
            .into_iter()
            .find(|r| r.stroke.width > 0.0 && r.rect.contains_rect(row))
            .map(|r| r.rect);
        let gap = |rect: egui::Rect| {
            if direction == Direction::Rtl {
                upright.first().map(|x| x - 0.5 - rect.left())
            } else {
                upright.last().map(|x| rect.right() - (x + 0.5))
            }
        };
        assert_eq!(gap(row), Some(0.0), "{case}: {upright:?} in {row:?}");
        assert!(
            frame.and_then(gap).is_some_and(|gap| gap >= 1.0),
            "{case}: {upright:?} in the frame {frame:?}"
        );
    }
}

/// K256's line at the last column's far edge is drawn where the theme states
/// `list.grid_line_after_last_column` `Some(true)`, as kde-breeze does: a theme that leaves it
/// unstated, as the other presets do, or states `false` keeps egui_extras' own, the lines
/// between two columns alone; adwaita patched to state `true` draws it. Each theme states a
/// grid width, which only kde-breeze does of the presets.
#[test]
fn a_line_at_the_last_columns_far_edge_is_the_themes() {
    use native_theme_egui::native_theme::Direction;
    // every theme with a grid width stated, as kde-breeze's (K818), so that egui_extras draws
    // the lines between two columns where the others state none
    // shown, as adwaita does not show its grid (GN-49)
    let width = "[widgets.list]\ngrid_width = 1.0\ngrid_shown = true\n";
    let stated = |preset, line: bool| {
        let patch = format!("{width}grid_line_after_last_column = {line}\n");
        (
            format!("{preset:?}, {line}"),
            patched_theme(preset, &patch),
            line,
        )
    };
    let mut themes: Vec<(String, NtTheme, bool)> = [
        Preset::Adwaita,
        Preset::MacosTahoe,
        Preset::Windows11,
        Preset::Material3,
    ]
    .into_iter()
    .map(|preset| (format!("{preset:?}"), patched_theme(preset, width), false))
    .collect();
    themes.push(stated(Preset::KdeBreeze, false));
    themes.push(stated(Preset::Adwaita, true));
    for (name, theme, line) in &themes {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let (titles, rows, shapes, _) = rows_in(theme, direction, 400.0);
            let [first, last] = titles;
            let body = rows
                .iter()
                .fold(egui::Rect::NOTHING, |body, row| body.union(*row));
            let rtl = direction == Direction::Rtl;
            let (between, far) = if rtl {
                (first.left(), last.left())
            } else {
                (first.right(), last.right())
            };
            // a line thinner than a device pixel is one device column, a filled rectangle
            let upright: Vec<f32> = shapes
                .iter()
                .filter_map(|shape| match shape {
                    egui::Shape::LineSegment { points, .. }
                        if points[0].x == points[1].x
                            && points[1].y > body.top() + 1.0
                            && points[0].y < body.bottom() - 1.0 =>
                    {
                        Some(points[0].x)
                    }
                    egui::Shape::Rect(drawn)
                        if drawn.rect.width() <= 1.0
                            && drawn.rect.bottom() > body.top() + 1.0
                            && drawn.rect.top() < body.bottom() - 1.0 =>
                    {
                        Some(drawn.rect.center().x)
                    }
                    _ => None,
                })
                .collect();
            let at = |edge: f32| move |x: &f32| (x - edge).abs() < 1.5;
            let at_either = |x: &f32| at(between)(x) || at(far)(x);
            assert!(
                upright.iter().any(at(between)) && upright.iter().any(at(far)) == *line,
                "{name} {direction:?}: {upright:?}, between {between}, far {far}"
            );
            assert!(
                upright.iter().all(at_either),
                "{name} {direction:?}: {upright:?}, between {between}, far {far}"
            );
        }
    }
}

/// The line at the last column's far edge follows `list.grid_line_after_last_column` against
/// the preset (K256): adwaita told to draw it draws it, kde-breeze told not to draws the line
/// between the two columns alone, each column's line once, from left to right and from right to
/// left.
#[test]
fn a_patched_far_line_is_drawn_or_left_against_the_preset() {
    use native_theme_egui::native_theme::Direction;
    for (preset, drawn) in [(Preset::Adwaita, true), (Preset::KdeBreeze, false)] {
        // a grid width stated, as kde-breeze's (K818), and the grid shown, which adwaita's is
        // not (GN-49), so that egui_extras draws the lines
        let patch = format!(
            "[widgets.list]\ngrid_width = 1.0\ngrid_shown = true\ngrid_line_after_last_column = {drawn}\n"
        );
        let theme = patched_theme(preset, &patch);
        assert_eq!(light(&theme).list.grid_line_after_last_column, Some(drawn));
        for direction in [Direction::Ltr, Direction::Rtl] {
            let (titles, rows, shapes, _) = rows_in(&theme, direction, 400.0);
            let body = rows
                .iter()
                .fold(egui::Rect::NOTHING, |body, row| body.union(*row));
            let mut upright: Vec<f32> = shapes
                .iter()
                .filter_map(|shape| match shape {
                    egui::Shape::LineSegment { points, .. }
                        if points[0].x == points[1].x
                            && points[1].y > body.top() + 1.0
                            && points[0].y < body.bottom() - 1.0 =>
                    {
                        Some(points[0].x)
                    }
                    _ => None,
                })
                .collect();
            upright.sort_by(f32::total_cmp);
            upright.dedup();
            // each column's line: its left edge from right to left, its right edge left to right
            let edge = |title: egui::Rect| {
                if direction == Direction::Rtl {
                    title.left() - 0.5
                } else {
                    title.right() + 0.5
                }
            };
            let [first, last] = titles;
            let mut want = vec![edge(first)];
            if drawn {
                want.push(edge(last));
            }
            want.sort_by(f32::total_cmp);
            let near = upright.len() == want.len()
                && upright.iter().zip(&want).all(|(x, w)| (x - w).abs() < 1.5);
            assert!(near, "{preset:?} {direction:?}: {upright:?}, want {want:?}");
        }
    }
}

/// Where the theme states `list.rows_end_at_last_column` `Some(false)`, only the lines between the
/// table's own rows run across the view: a line the application draws in a cell in the rows' own
/// stroke keeps its length (review H should-fix 4; seen failing where every level line a row
/// drew ran across, review I minor 4).
#[test]
fn a_line_in_a_cell_keeps_its_length() -> TestResult {
    use native_theme_egui::{NativeThemeUiExt as _, Role, RoleVariant};
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.list]\nrows_end_at_last_column = false\n",
    );
    let ctx = installed(&theme);
    let mut drawn = None;
    let mut out = None;
    for _ in 0..3 {
        out = Some(pass(&ctx, idle(), |ui| {
            let stroke = ui
                .native_scope(Role::List, RoleVariant::Normal, |ui| {
                    ui.visuals().table.row_stroke
                })
                .inner;
            Table::new(ui).show(|builder, look| {
                builder
                    .column(Column::exact(80.0))
                    .column(Column::exact(80.0))
                    .body(|mut body| {
                        let rows = look.body(&mut body);
                        for index in 0..3 {
                            body.row(look.row_height(), |row| {
                                let _ = rows.row(row, false, |row| {
                                    row.col(|ui| {
                                        let cell = ui.max_rect();
                                        if index == 1 {
                                            let y = cell.center().y;
                                            ui.painter().hline(cell.x_range(), y, stroke);
                                            drawn = Some((cell.x_range(), y));
                                        }
                                    });
                                    row.col(|ui| {
                                        ui.label("cell");
                                    });
                                });
                            });
                        }
                    });
            });
        }));
    }
    let (x, y) = drawn.ok_or("the line in the cell")?;
    let lines: Vec<egui::Rangef> = flat(&out.ok_or("a pass")?.shapes)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, .. } if points[0].y == y && points[1].y == y => {
                Some(egui::Rangef::new(
                    points[0].x.min(points[1].x),
                    points[0].x.max(points[1].x),
                ))
            }
            _ => None,
        })
        .collect();
    assert_eq!(lines, vec![x], "the line in the cell");
    Ok(())
}

/// Where the theme hides the grid (`list.grid_shown` `false`), egui_extras draws no line between
/// two rows, so the shapes drawn just before and after a row are its neighbours' own: a line a
/// cell draws at its row's bottom edge, where the next row's gap line would lie, keeps its length
/// where the rows run across the view (review J minor 2).
#[test]
fn a_line_at_a_cell_s_edge_keeps_its_length_without_row_lines() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.list]\ngrid_shown = false\nrows_end_at_last_column = false\n",
    );
    let ctx = installed(&theme);
    let mut drawn = None;
    let mut out = None;
    // the second row's top as the last pass laid it, where the line is drawn
    let mut next_top = None;
    for _ in 0..3 {
        out = Some(pass(&ctx, idle(), |ui| {
            let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
            Table::new(ui).show(|builder, look| {
                builder
                    .column(Column::exact(80.0))
                    .column(Column::exact(80.0))
                    .body(|mut body| {
                        assert!(body.ui_mut().visuals().table.row_stroke.is_empty());
                        let rows = look.body(&mut body);
                        for index in 0..3 {
                            body.row(look.row_height(), |row| {
                                let laid = rows.row(row, false, |row| {
                                    row.col(|ui| {
                                        ui.label("cell");
                                    });
                                    row.col(|ui| {
                                        let cell = ui.max_rect();
                                        if let Some(y) = next_top.filter(|_| index == 0) {
                                            ui.painter().hline(cell.x_range(), y, stroke);
                                            drawn = Some((cell.x_range(), y));
                                        }
                                    });
                                });
                                if index == 1 {
                                    next_top = Some(laid.rect.top());
                                }
                            });
                        }
                    });
            });
        }));
    }
    let (x, y) = drawn.ok_or("the line in the cell")?;
    let lines: Vec<egui::Rangef> = flat(&out.ok_or("a pass")?.shapes)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, .. } if points[0].y == y && points[1].y == y => {
                Some(egui::Rangef::new(
                    points[0].x.min(points[1].x),
                    points[0].x.max(points[1].x),
                ))
            }
            _ => None,
        })
        .collect();
    assert_eq!(lines, vec![x], "the line at the cell's edge");
    Ok(())
}

/// Where the theme states `list.rows_end_at_last_column` `Some(false)`, a table's rows run
/// across the view: the stripe, the selected row's highlight and the line between two rows reach
/// from the room inside the frame's line and padding to its other side, before the vertical
/// bar, both ways, past the last column's far edge, where kde-breeze's end (K256). A table
/// shrunk to its columns (egui_extras' default `auto_shrink`) has its frame end at them, and its
/// rows' lines with its fills inside it (review H must-fix 3).
#[test]
fn rows_run_across_the_view_where_the_theme_says_so() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.list]\nrows_end_at_last_column = false\n",
    );
    let r = light(&theme);
    let container = r.list.container(q(S::NONE, false));
    let line = reads::stroke_width_of(&container).ok_or("the container's line")?;
    let [_, right, _, left] = native_theme_egui::padding_of(&container);
    let (left, right) = (
        left.ok_or("the left padding")?,
        right.ok_or("the right padding")?,
    );
    let cases =
        [Direction::Ltr, Direction::Rtl].map(|direction| [(direction, false), (direction, true)]);
    for (direction, shrink) in cases.into_iter().flatten() {
        let (titles, rows, shapes, view) = rows_shrunk(&theme, direction, 400.0, shrink);
        // shrunk, the frame ends at the last column
        let ends = shrink;
        let span = titles[0].union(titles[1]);
        let body = rows
            .iter()
            .fold(egui::Rect::NOTHING, |body, row| body.union(*row));
        let band = egui::Rect::from_x_y_ranges(
            f32::NEG_INFINITY..=f32::INFINITY,
            body.top() + 1.0..=body.bottom() - 1.0,
        );
        let room = egui::Rangef::new(view.left() + line + left, view.right() - line - right);
        let mut fills = Vec::new();
        let mut lines = Vec::new();
        // each with the clip it is drawn in
        for (shape, clip) in &shapes {
            match shape {
                // a row's fill is a row high; the view's own runs down the frame
                egui::Shape::Rect(r)
                    if r.fill.a() > 0
                        && r.rect.intersects(band)
                        && r.rect.height() < body.height() - 1.0 =>
                {
                    fills.push((r.rect.x_range(), clip.x_range()));
                }
                egui::Shape::LineSegment { points, .. }
                    if points[0].y == points[1].y && band.contains(points[0]) =>
                {
                    let x = egui::Rangef::new(
                        points[0].x.min(points[1].x),
                        points[0].x.max(points[1].x),
                    );
                    lines.push((x, clip.x_range()));
                }
                _ => {}
            }
        }
        let case = format!("{direction:?}, shrunk {shrink}");
        let drawn: Vec<egui::Shape> = shapes.iter().map(|(shape, _)| shape.clone()).collect();
        let below = below_the_rows(&drawn, body);
        assert!(below.is_empty(), "{case}: below the rows {below:?}");
        // the line under the header is the header's, which its rest carries on
        let under_header: Vec<&egui::Shape> = drawn
            .iter()
            .filter(|shape| match shape {
                egui::Shape::LineSegment { points, .. } => {
                    points[0].y == points[1].y
                        && points[0].y >= span.bottom() - 0.01
                        && points[0].y <= body.top() + 0.01
                        && (points[0].x.min(points[1].x) < span.left() - 0.5
                            || points[0].x.max(points[1].x) > span.right() + 0.5)
                }
                _ => false,
            })
            .collect();
        assert!(
            under_header.is_empty(),
            "{case}: under the header {under_header:?}, the titles {span:?}"
        );
        assert!(fills.len() >= 2, "{case}: the stripe and the highlight");
        assert!(!lines.is_empty(), "{case}: a line between two rows");
        let (across, _) = fills.first().copied().ok_or("a fill")?;
        if ends {
            // the frame's inside edge, where the last title ends
            assert!(
                (across.max - span.right()).abs() < 0.5,
                "{case}: {across:?} ends off the columns {span:?}"
            );
        } else {
            assert!(
                across.min <= span.left() - 100.0 || across.max >= span.right() + 100.0,
                "{case}: {across:?} ends near the columns {span:?}"
            );
            // no vertical bar beside three rows
            assert!(
                (across.max - room.max).abs() < 0.5,
                "{case}: {across:?} {room:?}"
            );
        }
        assert!(
            (across.min - room.min).abs() < 0.5,
            "{case}: {across:?} {room:?}"
        );
        assert!(across.max <= room.max + 0.5, "{case}: {across:?} {room:?}");
        for (x, clip) in fills.iter().chain(&lines) {
            assert!(
                (x.min - across.min).abs() < 0.5 && (x.max - across.max).abs() < 0.5,
                "{case}: {x:?}, the rows {across:?}"
            );
            assert!(
                clip.min <= across.min + 0.5 && clip.max >= across.max - 0.5,
                "{case}: {x:?} cut to {clip:?}, the rows {across:?}"
            );
        }
    }
    Ok(())
}

/// What [`across_rows`] laid in its last pass.
struct AcrossRows {
    /// The shapes, each with the clip it is drawn in.
    shapes: Clipped,
    /// The rectangles `lay` gave of the rows it laid, as their responses hold them.
    rows: Vec<egui::Rect>,
}

impl AcrossRows {
    /// The horizontal lines drawn in the gap between `above` and `below`, each across its x-range,
    /// with its colour and the clip it is drawn in.
    fn lines_between(
        &self,
        above: egui::Rect,
        below: egui::Rect,
    ) -> Vec<(egui::Rangef, egui::Color32, egui::Rangef)> {
        self.shapes
            .iter()
            .filter_map(|(shape, clip)| match shape {
                egui::Shape::LineSegment { points, stroke }
                    if points[0].y == points[1].y
                        && points[0].y >= above.bottom() - 0.01
                        && points[0].y <= below.top() + 0.01 =>
                {
                    let x = egui::Rangef::new(
                        points[0].x.min(points[1].x),
                        points[0].x.max(points[1].x),
                    );
                    Some((x, stroke.color, clip.x_range()))
                }
                _ => None,
            })
            .collect()
    }

    /// The x-range of the stripe drawn under `row`, a striped row laid by [`Rows::row`].
    fn stripe(&self, row: egui::Rect) -> Option<egui::Rangef> {
        self.shapes.iter().find_map(|(shape, _)| match shape {
            egui::Shape::Rect(r)
                if r.fill.a() > 0
                    && (r.rect.height() - row.height()).abs() < 1.0
                    && (r.rect.center().y - row.center().y).abs() < 1.0 =>
            {
                Some(r.rect.x_range())
            }
            _ => None,
        })
    }
}

/// A striped kde-breeze table patched to run its rows across the view
/// (`list.rows_end_at_last_column` `false`), of `columns`, in a view 400 wide at the window's
/// right edge, its body `height` tall where given (`TableBuilder::max_scroll_height`, no least
/// height) and laid by `lay`, which gives the rectangles of the rows it laid: after three passes.
fn across_rows(
    columns: [Column; 2],
    height: Option<f32>,
    lay: impl Fn(egui_extras::TableBody<'_>, &Rows<'_>, &tables::Look) -> Vec<egui::Rect>,
) -> Option<AcrossRows> {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.list]\nrows_end_at_last_column = false\n",
    );
    let ctx = installed(&theme);
    let mut rows = Vec::new();
    let mut out = None;
    for _ in 0..3 {
        out = Some(pass(&ctx, idle(), |ui| {
            let room = ui.available_rect_before_wrap();
            let at =
                egui::Rect::from_x_y_ranges(room.right() - 400.0..=room.right(), room.y_range());
            ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                Table::new(ui).striped(true).show(|builder, look| {
                    let builder = match height {
                        Some(height) => builder.max_scroll_height(height).min_scrolled_height(0.0),
                        None => builder,
                    };
                    builder
                        .auto_shrink(false)
                        .column(columns[0])
                        .column(columns[1])
                        .body(|mut body| {
                            let laid = look.body(&mut body);
                            rows = lay(body, &laid, look);
                        });
                });
            });
        }));
    }
    let shapes = out?
        .shapes
        .into_iter()
        .flat_map(|clipped| {
            let clip = clipped.clip_rect;
            flat_shape(clipped.shape)
                .into_iter()
                .map(move |shape| (shape, clip))
        })
        .collect();
    Some(AcrossRows { shapes, rows })
}

/// Where a table's rows run across the view (`list.rows_end_at_last_column` `Some(false)`), the
/// rows the application lays without [`Rows::row`] and a plain egui_extras table in a cell keep
/// egui_extras' lines between their rows, and the line between a row of [`Rows::row`] and a plain
/// row after it runs across the view as the line between two of its rows does (review I
/// should-fix 2 and 3).
#[test]
fn with_rows_across_plain_rows_and_a_nested_table_keep_their_lines() -> TestResult {
    let nested = std::cell::RefCell::new(Vec::new());
    let across = across_rows([Column::exact(80.0); 2], None, |mut body, laid, look| {
        let mut rows = Vec::new();
        for index in 0..2 {
            let tall = if index == 1 { 4.0 } else { 1.0 };
            body.row(look.row_height() * tall, |row| {
                let response = laid.row(row, false, |row| {
                    row.col(|ui| {
                        if index == 1 {
                            egui_extras::TableBuilder::new(ui)
                                .id_salt("nested")
                                .vscroll(false)
                                .column(Column::exact(60.0))
                                .body(|mut body| {
                                    let mut inner = nested.borrow_mut();
                                    inner.clear();
                                    for _ in 0..3 {
                                        body.row(look.row_height(), |mut row| {
                                            let (_, cell) = row.col(|ui| {
                                                ui.label("nested");
                                            });
                                            inner.push(cell.rect);
                                        });
                                    }
                                });
                        } else {
                            ui.label("cell");
                        }
                    });
                    row.col(|ui| {
                        ui.label("cell");
                    });
                });
                rows.push(response.rect);
            });
        }
        for _ in 0..2 {
            body.row(look.row_height(), |mut row| {
                let (_, cell) = row.col(|ui| {
                    ui.label("plain");
                });
                rows.push(cell.rect);
            });
        }
        rows
    })
    .ok_or("a pass")?;
    let [first, second, plain, last] = across.rows[..] else {
        return Err(format!("four rows: {:?}", across.rows).into());
    };
    let wide = across.stripe(second).ok_or("the second row's stripe")?;
    for (above, below, case) in [
        (first, second, "two rows of the table's own"),
        (second, plain, "its own and a plain one"),
    ] {
        let lines = across.lines_between(above, below);
        assert!(
            lines.iter().any(|(x, colour, clip)| {
                colour.a() > 0
                    && (x.min - wide.min).abs() < 0.5
                    && (x.max - wide.max).abs() < 0.5
                    && clip.min <= wide.min + 0.5
                    && clip.max >= wide.max - 0.5
            }),
            "{case}: {lines:?}, across {wide:?}"
        );
    }
    let lines = across.lines_between(plain, last);
    assert!(
        lines.iter().any(|(_, colour, _)| colour.a() > 0),
        "two plain rows: {lines:?}"
    );
    let inner = nested.take();
    let [one, two, three] = inner[..] else {
        return Err(format!("three nested rows: {inner:?}").into());
    };
    for (above, below) in [(one, two), (two, three)] {
        let lines = across.lines_between(above, below);
        assert!(
            lines.iter().any(|(x, colour, _)| colour.a() > 0
                && x.min >= one.left() - 0.5
                && x.max <= one.right() + 0.5),
            "the nested table: {lines:?} in {one:?}"
        );
    }
    Ok(())
}

/// Where a table's rows run across the view (`list.rows_end_at_last_column` `Some(false)`) and its
/// body's view ends in the gap below a row with more rows after it, which egui_extras' virtual rows
/// do not lay (`TableBody::heterogeneous_rows`), the line in that gap runs across the view too
/// (review I should-fix 3).
#[test]
fn with_rows_across_the_line_at_the_views_bottom_runs_across() -> TestResult {
    let lay = |body: egui_extras::TableBody<'_>, laid: &Rows<'_>, look: &tables::Look| {
        let mut rows = Vec::new();
        let heights = std::iter::repeat_n(look.row_height(), 4);
        body.heterogeneous_rows(heights, |row| {
            let response = laid.row(row, false, |row| {
                row.col(|ui| {
                    ui.label("cell");
                });
                row.col(|ui| {
                    ui.label("cell");
                });
            });
            rows.push(response.rect);
        });
        rows
    };
    let columns = [Column::exact(80.0); 2];
    let whole = across_rows(columns, None, lay).ok_or("a pass")?;
    let [first, second, ..] = whole.rows[..] else {
        return Err(format!("the rows: {:?}", whole.rows).into());
    };
    let gap = second.top() - first.bottom();
    // the body's view ends in the middle of the gap below the second row
    let height = second.bottom() - first.top() + 0.5 * gap;
    let cut = across_rows(columns, Some(height), lay).ok_or("a pass")?;
    assert_eq!(cut.rows, [first, second], "the rows laid");
    let wide = cut.stripe(second).ok_or("the second row's stripe")?;
    let next = second.translate(egui::vec2(0.0, second.height() + gap));
    let lines = cut.lines_between(second, next);
    assert!(
        lines.iter().any(|(x, colour, clip)| {
            colour.a() > 0
                && (x.min - wide.min).abs() < 0.5
                && (x.max - wide.max).abs() < 0.5
                && clip.min <= wide.min + 0.5
                && clip.max >= wide.max - 0.5
        }),
        "{lines:?}, across {wide:?}"
    );
    Ok(())
}

/// Where a table's rows run across the view (`list.rows_end_at_last_column` `Some(false)`), the
/// line below a row whose clipped cell holds more than the row's height runs across the view as
/// the others do (review I minor 3).
#[test]
fn with_rows_across_a_clipped_cell_taller_than_its_row_keeps_the_line_below() -> TestResult {
    let columns = [Column::exact(80.0).clip(true), Column::exact(80.0)];
    let across = across_rows(columns, None, |mut body, laid, look| {
        let mut rows = Vec::new();
        for index in 0..3 {
            body.row(look.row_height(), |row| {
                let response = laid.row(row, false, |row| {
                    // a clipped cell truncates a label to one line: four labels
                    row.col(|ui| {
                        let lines = if index == 0 { 4 } else { 1 };
                        for _ in 0..lines {
                            ui.label("cell");
                        }
                    });
                    row.col(|ui| {
                        ui.label("cell");
                    });
                });
                rows.push(response.rect);
            });
        }
        rows
    })
    .ok_or("a pass")?;
    let [_, second, third] = across.rows[..] else {
        return Err(format!("three rows: {:?}", across.rows).into());
    };
    let gap = third.top() - second.bottom();
    let first = second.translate(egui::vec2(0.0, -second.height() - gap));
    let wide = across.stripe(second).ok_or("the second row's stripe")?;
    let lines = across.lines_between(first, second);
    assert!(
        lines.iter().any(|(x, colour, _)| {
            colour.a() > 0 && (x.min - wide.min).abs() < 0.5 && (x.max - wide.max).abs() < 0.5
        }),
        "{lines:?}, across {wide:?}"
    );
    Ok(())
}

/// K445: Escape on a table that holds the focus inside a dialog reaches the dialog, which
/// closes, where in a window it leaves the view the focus (K381).
#[test]
fn escape_on_a_table_in_a_dialog_closes_the_dialog() -> TestResult {
    use crate::dialog::{Dialog, buttons};
    let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
    let closed = std::cell::Cell::new(0);
    let held = std::cell::Cell::new(false);
    let step = |events: Vec<egui::Event>| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 700.0),
            )),
            focused: true,
            events,
            ..Default::default()
        };
        let _ = pass(&ctx, input, |ui| {
            let dialog = Dialog::new(egui::Id::unique("form"))
                .title("Form")
                .open(closed.get() == 0)
                .on_close(|| closed.set(closed.get() + 1));
            let _ = dialog.show(
                ui.ctx(),
                |ui| {
                    held.set(false);
                    Table::new(ui).row_count(4).show(|builder, look| {
                        let builder = builder
                            .sense(egui::Sense::click())
                            .min_scrolled_height(160.0)
                            .max_scroll_height(160.0);
                        look.columns(builder, [tables::Column::exact(120.0); 2])
                            .header(look.header_height(), |mut row| {
                                let _ = look.title(&mut row, "Name", None);
                                let _ = look.title(&mut row, "Size", None);
                            })
                            .body(|mut body| {
                                let rows: Rows<'_> = look.body(&mut body);
                                let height = look.row_height();
                                for n in 0..4 {
                                    body.row(height, |laid| {
                                        let shown = rows.row(laid, n == 1, |r| {
                                            let _ = r.col(|ui| {
                                                let _ = ui.label(format!("{n}"));
                                            });
                                            let _ = r.col(|ui| {
                                                let _ = ui.label("1");
                                            });
                                        });
                                        if shown.has_focus() {
                                            held.set(true);
                                        }
                                    });
                                }
                            });
                    });
                },
                |ui| {
                    let _ = buttons(ui, "OK", "Cancel");
                },
            );
        });
    };
    let key = |key: egui::Key| {
        let strike = |pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        step(vec![strike(true)]);
        step(vec![strike(false)]);
        (0..3).for_each(|_| step(Vec::new()));
    };
    (0..4).for_each(|_| step(Vec::new()));
    for _ in 0..6 {
        if held.get() {
            break;
        }
        key(egui::Key::Tab);
    }
    assert!(held.get(), "a Tab gave a row of the table the focus");
    key(egui::Key::ArrowDown);
    assert!(held.get(), "the Down kept it in the table");
    assert_eq!(closed.get(), 0, "open before the Escape");
    key(egui::Key::Escape);
    assert_eq!(closed.get(), 1, "Escape closed the dialog");
    Ok(())
}

/// Probe Q6 (K508): below scale 1 a striped kde-breeze table's rows meet as KDE's do. With
/// the grid off the device row holding the edge between two rows is wholly one row's colour,
/// never a blend: the row holding its centre, a centre on the edge going to the upper row
/// (Base #ffffff, AlternateBase #f7f7f7, a selected row #c2e0f5). With the grid on the line is
/// one device row, the one holding the centre of the point row above the edge,
/// floor((edge − 0.5) × scale), in the colour KDE's reads there over the row above: at 0.75
/// #d3d6d9 over Base, at 0.6 #dcdee1 over Base and #d9dbde over AlternateBase. The edges are the
/// table's frame's, the header's, where the table draws its rows (`body_shift`): the body's
/// top at rest below the header and its line, each row's edge as far from it as egui laid it.
/// The theme's tints of a selected alternate row's edge rows (`list.selected_edge_fills`, probe
/// Q32) are taken away here: [`a_selected_alternate_rows_edge_rows_are_q32s`] reads them.
#[test]
fn below_one_the_rows_meet_on_whole_device_rows() -> TestResult {
    let hex = |s: &str| egui::Color32::from_hex(s).map_err(|e| format!("{s}: {e:?}"));
    let (base, alternate, selected) = (hex("#ffffff")?, hex("#f7f7f7")?, hex("#c2e0f5")?);
    let fills = [base, alternate, base, selected];
    let lines = [
        (0.75, base, hex("#d3d6d9")?),
        (0.6, base, hex("#dcdee1")?),
        (0.6, alternate, hex("#d9dbde")?),
    ];
    // the device row an edge at device `d` cuts, and whether it goes to the row above
    let cut = |d: f32| (d.floor(), d - d.floor() >= 0.5);
    let mut used = [false; 3];
    for grid in [false, true] {
        for s in [0.75_f32, 0.6] {
            let theme = NtTheme::preset(Preset::KdeBreeze).with_transform(move |r| {
                r.list.grid_shown = Some(grid);
                r.list.selected_edge_fills = None;
            });
            let ctx = installed_still(&theme);
            ctx.set_pixels_per_point(s);
            let mut d = Drawn::default();
            let mut out = None;
            for _ in 0..3 {
                d = Drawn::default();
                out = Some(pass(&ctx, idle(), |ui| {
                    table(
                        Table::new(ui).focused(false).striped(true),
                        None,
                        Some(3),
                        &mut d,
                    )
                }));
            }
            let picture = super::pixels::Picture::of(&ctx, out.ok_or("a pass")?.shapes);
            let mut rule = None;
            let _ = pass(&ctx, idle(), |ui| {
                ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
                    rule = Some(ui.visuals().table.header_stroke.width);
                });
            });
            let rule = rule.ok_or("the list scope")?;
            let header = d.titles.first().ok_or("a title")?.rect;
            let first = d.rows.first().ok_or("a row")?.rect;
            let shift = egui::vec2(0.0, first.top() - (header.bottom() + rule));
            let rows: Vec<egui::Rect> = d.rows.iter().map(|r| r.rect.translate(-shift)).collect();
            let x = rows.first().ok_or("a row")?.left() + 60.0;
            let pixel = |k: f32| picture.at(base, egui::pos2(x, (k + 0.5) / s));
            let case = format!("grid {grid}, {s}");
            for (i, pair) in rows.windows(2).enumerate() {
                let (upper, lower) = (fills[i], fills[i + 1]);
                let edge = pair[1].top();
                if grid {
                    let (k, _) = cut((edge - 0.5) * s);
                    // what lies under the line: the upper row's fill, drawn to the line's top
                    // and rounded to whole device rows, where it reaches the line's device row
                    let (end, _) = cut((edge - 1.0) * s + 0.5);
                    let under = if end > k { upper } else { base };
                    let read = lines
                        .iter()
                        .position(|(at, on, _)| *at == s && *on == under)
                        .ok_or(format!("{case}: no reading over {under:?}"))?;
                    let (_, _, want) = lines[read];
                    used[read] = true;
                    let got = pixel(k);
                    assert!(
                        super::pixels::apart(got, want) <= 1,
                        "{case}: the line at {edge} on device row {k}: {got:?}, not {want:?}"
                    );
                    assert_eq!(pixel(k + 1.0), lower, "{case}: under the line at {edge}");
                } else {
                    let (k, up) = cut(edge * s);
                    let (before, after) = if edge * s == k { (k - 1.0, k) } else { (k, k) };
                    let want = if up || edge * s == k { upper } else { lower };
                    assert_eq!(pixel(before), want, "{case}: the edge at {edge}");
                    if after > before {
                        assert_eq!(pixel(after), lower, "{case}: the edge at {edge}");
                    }
                    assert_eq!(pixel(k - 1.0), upper, "{case}: above the edge at {edge}");
                    assert_eq!(pixel(k + 1.0), lower, "{case}: below the edge at {edge}");
                }
            }
        }
    }
    assert_eq!(used, [true; 3], "each reading of the line met");
    Ok(())
}

/// A striped table in `ctx`, `focused` or not, of twelve rows, row 3 selected, its body scrolled
/// by `offset`, after three passes: the rectangles drawn, the header's bottom, and the tops of
/// rows 0 and 1 as egui laid them.
fn scrolled_rows(
    ctx: &egui::Context,
    focused: bool,
    offset: f32,
) -> Option<(Vec<egui::epaint::RectShape>, f32, [f32; 2])> {
    let mut out = None;
    let mut header = f32::NAN;
    let mut tops = [f32::NAN; 2];
    for _ in 0..3 {
        out = Some(pass(ctx, idle(), |ui| {
            Table::new(ui)
                .focused(focused)
                .striped(true)
                .show(|builder, look| {
                    builder
                        .column(Column::exact(80.0))
                        .column(Column::exact(80.0))
                        .max_scroll_height(200.0)
                        .vertical_scroll_offset(offset)
                        .header(look.header_height(), |mut row| {
                            header = look.title(&mut row, "Name", None).rect.bottom();
                            let _ = look.title(&mut row, "Size", None);
                        })
                        .body(|mut body| {
                            let rows: Rows<'_> = look.body(&mut body);
                            for i in 0..12_usize {
                                body.row(look.row_height(), |row| {
                                    let _ = rows.row(row, i == 3, |row| {
                                        row.col(|ui| {
                                            if let Some(top) = tops.get_mut(i) {
                                                *top = ui.max_rect().top();
                                            }
                                            ui.label(format!("row {i}"));
                                        });
                                        row.col(|ui| {
                                            ui.label("cell");
                                        });
                                    });
                                });
                            }
                        });
                });
        }));
    }
    out.map(|out| (rects(&out), header, tops))
}

/// The device rows r(s × y) gives at `scale`, `r(v)` being `floor(v + 0.5)`: both where s × y
/// lies within the `f32` error of a tie.
fn centre_rule(y: f64, scale: f64) -> [f64; 2] {
    let at = scale * y;
    [(at + 0.5 - 1e-4).floor(), (at + 0.5 + 1e-4).floor()]
}

/// The rectangles of `drawn` filled in one of `fills` that show a whole row: not cut by the
/// table's bottom, where every row below the view ends, cut to nothing past it (the rows' fills
/// are cut to the table's rectangle, `Look::finish_rows`).
fn whole_row_fills(
    drawn: &[egui::epaint::RectShape],
    fills: [egui::Color32; 2],
) -> Vec<&egui::epaint::RectShape> {
    let filled: Vec<&egui::epaint::RectShape> =
        drawn.iter().filter(|d| fills.contains(&d.fill)).collect();
    let end = filled
        .iter()
        .map(|d| d.rect.bottom())
        .fold(f32::NEG_INFINITY, f32::max);
    filled
        .into_iter()
        .filter(|d| d.rect.top() < d.rect.bottom() && d.rect.bottom() < end)
        .collect()
}

/// kde-more.md K1088: below 1, in a kde-breeze table without its grid, striped, row 3 selected,
/// its body scrolled by v = 0 to 12 points, a row whose top at rest in the table's frame is Y,
/// scrolled to B = Y − v, fills from r(s × B) to the device row before the next row's start,
/// r(s × (B + h)), h the row's height, `r(v)` being `floor(v + 0.5)`: the alternate rows' fills
/// and the selected row's highlight, of the rows wholly in the view ([`whole_row_fills`]), at 0.9, 0.8, 0.75, 0.7, 0.6 and 0.5, focused and not (the
/// centre rule of K386 and K508 under scrolling). Where the theme states no Qt raster
/// (`layout.raster_rule`), egui's own: the fills moved by the whole device pixels egui moved
/// the content by, off Qt's rows somewhere.
#[test]
fn below_one_a_scrolled_rows_fill_lies_on_the_centre_rule_of_its_place() -> TestResult {
    let theme =
        NtTheme::preset(Preset::KdeBreeze).with_transform(|r| r.list.grid_shown = Some(false));
    let unruled = NtTheme::preset(Preset::KdeBreeze).with_transform(|r| {
        r.list.grid_shown = Some(false);
        r.layout.raster_rule = None;
    });
    let r = light(&theme);
    let mut egui_off = 0;
    for s in [0.9_f32, 0.8, 0.75, 0.7, 0.6, 0.5] {
        let scale = native_theme_egui::pixels::device_scale(s);
        for focused in [true, false] {
            let view = if focused { S::NONE } else { S::UNFOCUSED_VIEW };
            let stripe = reads::fill_of(&r.list.row(q(view, true)), "test")
                .ok()
                .flatten()
                .ok_or("an alternate row's fill")?;
            let selected =
                reads::fill_of(&r.list.highlight(q(S::SELECTED.union(view), true)), "test")
                    .ok()
                    .flatten()
                    .ok_or("a selected row's fill")?;
            for (themed, qt) in [(&theme, true), (&unruled, false)] {
                let ctx = installed_still(themed);
                ctx.set_pixels_per_point(s);
                let mut rule = None;
                let _ = pass(&ctx, idle(), |ui| {
                    ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
                        rule = Some(ui.visuals().table.header_stroke.width);
                    });
                });
                let rule = rule.ok_or("the list scope")?;
                let (_, header, tops) = scrolled_rows(&ctx, focused, 0.0).ok_or("at rest")?;
                let rest = header + rule;
                let h = tops[1] - tops[0];
                assert!(h > 10.0, "{s}: the row's height {h}");
                for v in 0..=12_u8 {
                    let v = f32::from(v);
                    let (drawn, _, _) = scrolled_rows(&ctx, focused, v).ok_or("scrolled")?;
                    let mut met = (0, 0);
                    let fills = whole_row_fills(&drawn, [stripe, selected]);
                    for d in fills {
                        // egui's rounding of the rectangle to device pixels
                        let device = |y: f32| f64::from((y * s).round());
                        let (top, bottom) = (device(d.rect.top()), device(d.rect.bottom()));
                        // the row filled, by its top at rest; none of the body's, the header's
                        let i = ((d.rect.top() + v - rest) / h).round();
                        if !(0.0..12.0).contains(&i) {
                            continue;
                        }
                        let b = f64::from(rest) + f64::from(i) * f64::from(h) - f64::from(v);
                        let fits = centre_rule(b, scale).contains(&top)
                            && centre_rule(b + f64::from(h), scale).contains(&bottom);
                        let case = format!(
                            "{s}, focused {focused}, v {v}, row {i}: device rows {top} to \
                             {bottom}, B {b}"
                        );
                        if qt {
                            assert!(fits, "{case}");
                        } else if !fits {
                            egui_off += 1;
                        }
                        if d.fill == selected {
                            met.1 += 1;
                        } else {
                            met.0 += 1;
                        }
                    }
                    // the alternate rows wholly in the view, two at least, and the selected one
                    assert!(met.0 >= 2 && met.1 >= 1, "{s}, v {v}: fills met {met:?}");
                }
            }
        }
    }
    assert!(egui_off > 0, "egui's own fills nowhere off Qt's rows");
    Ok(())
}

/// kde-more.md K1089 (K720): below 1, in a kde-breeze table with its grid, striped, row 3
/// selected, its body scrolled by v = 0 to 12 points, the line between two rows lies on the
/// device row floor(s × (c − v)), c its middle at rest in the table's frame, and a row fills
/// from the device row after the line above it, not from the centre rule's row, at least to the
/// one before its line below, the alternate rows' fills and the selected row's highlight alike
/// (of the rows wholly in the view, [`whole_row_fills`]),
/// at 0.9, 0.8, 0.75, 0.7 and 0.6, focused and not; its bottom keeps the centre rule, under the
/// line below where that reaches it (K508). Where the theme states no Qt raster
/// (`layout.raster_rule`), egui's own: its fills off those rows somewhere.
#[test]
fn below_one_a_rows_fill_follows_the_grids_lines() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let unruled = NtTheme::preset(Preset::KdeBreeze).with_transform(|r| {
        r.layout.raster_rule = None;
    });
    let r = light(&theme);
    let mut egui_off = 0;
    for s in [0.9_f32, 0.8, 0.75, 0.7, 0.6] {
        let scale = native_theme_egui::pixels::device_scale(s);
        // the device row the thin pen lays a line whose middle is c on, either where s × c lies
        // within the `f32` error of a whole one
        let line = |c: f64| {
            let at = scale * c;
            [(at - 1e-4).floor(), (at + 1e-4).floor()]
        };
        for focused in [true, false] {
            let view = if focused { S::NONE } else { S::UNFOCUSED_VIEW };
            let stripe = reads::fill_of(&r.list.row(q(view, true)), "test")
                .ok()
                .flatten()
                .ok_or("an alternate row's fill")?;
            let selected =
                reads::fill_of(&r.list.highlight(q(S::SELECTED.union(view), true)), "test")
                    .ok()
                    .flatten()
                    .ok_or("a selected row's fill")?;
            for (themed, qt) in [(&theme, true), (&unruled, false)] {
                let ctx = installed_still(themed);
                ctx.set_pixels_per_point(s);
                let mut rules = None;
                let _ = pass(&ctx, idle(), |ui| {
                    ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
                        let table = ui.visuals().table;
                        rules = Some((table.header_stroke.width, table.row_stroke.width));
                    });
                });
                let (rule, row_line) = rules.ok_or("the list scope")?;
                assert!(row_line > 0.0, "{s}: the grid's lines across");
                let (_, header, tops) = scrolled_rows(&ctx, focused, 0.0).ok_or("at rest")?;
                let rest = header + rule;
                let h = tops[1] - tops[0];
                assert!(h > 10.0, "{s}: the row's height {h}");
                for v in 0..=12_u8 {
                    let v = f32::from(v);
                    let (drawn, _, _) = scrolled_rows(&ctx, focused, v).ok_or("scrolled")?;
                    let mut met = (0, 0);
                    let fills = whole_row_fills(&drawn, [stripe, selected]);
                    for d in fills {
                        // egui's rounding of the rectangle to device pixels
                        let device = |y: f32| f64::from((y * s).round());
                        let (top, bottom) = (device(d.rect.top()), device(d.rect.bottom()));
                        // the row filled, by its top at rest; none of the body's, the header's
                        let i = ((d.rect.top() + v - rest) / h).round();
                        if !(0.0..12.0).contains(&i) {
                            continue;
                        }
                        // from the device row after the line above the row, the middle of which
                        // lies half a line above the row's top B, scrolled (the first row has
                        // none above it: the centre rule, K1088), to the row's bottom by the
                        // centre rule, which reaches at least the device row before the line
                        // below (K1089) and lies under that line where it reaches it (K508)
                        let b = f64::from(rest) + f64::from(i) * f64::from(h) - f64::from(v);
                        let half = 0.5 * f64::from(row_line);
                        let above = if i > 0.0 {
                            line(b - half).map(|row| row + 1.0)
                        } else {
                            centre_rule(b, scale)
                        };
                        let below = centre_rule(b + f64::from(h - row_line), scale);
                        let next = line(b + f64::from(h) - half);
                        let fits = above.contains(&top)
                            && below.contains(&bottom)
                            && next.iter().all(|row| bottom >= *row);
                        let case = format!(
                            "{s}, focused {focused}, v {v}, row {i}: device rows {top} to \
                             {bottom}, not {above:?} to {below:?}, the next line on {next:?}"
                        );
                        if qt {
                            assert!(fits, "{case}");
                        } else if !fits {
                            egui_off += 1;
                        }
                        if d.fill == selected {
                            met.1 += 1;
                        } else {
                            met.0 += 1;
                        }
                    }
                    // the alternate rows wholly in the view, two at least, and the selected one
                    assert!(met.0 >= 2 && met.1 >= 1, "{s}, v {v}: fills met {met:?}");
                }
            }
        }
    }
    assert!(
        egui_off > 0,
        "egui's own fills nowhere off the grid's lines"
    );
    Ok(())
}

/// Probe Q32's tints of kde-breeze light (kde-more.md K747, K751; `SELECTED_EDGE_FILLS`): at a
/// scale, the top edge or not, and the selected row's share of the device row in hundredths, the
/// colour with the view's focus and without it.
const Q32_LIGHT: [(f32, bool, u8, &str, &str); 14] = [
    (0.9, true, 60, "#46b1e9", "#c4e1f5"),
    (0.9, true, 70, "#48b2ea", "#c5e1f5"),
    (0.9, true, 80, "#49b3e9", "#c5e2f5"),
    (0.9, true, 90, "#45b1e9", "#c4e0f5"),
    (0.9, false, 50, "#42b0e9", "#c3e0f5"),
    (0.9, false, 60, "#46b1e9", "#c4e1f5"),
    (0.9, false, 70, "#47b2ea", "#c5e2f5"),
    (0.9, false, 80, "#48b2ea", "#c5e2f5"),
    (0.9, false, 90, "#44b1e9", "#c5e1f5"),
    (0.75, true, 75, "#4cb3eb", "#c7e1f5"),
    (0.75, false, 50, "#49b2ea", "#c5e2f5"),
    (0.75, false, 75, "#4cb4eb", "#c7e2f5"),
    (1.25, true, 75, "#42b0ea", "#c3e1f5"),
    (1.25, false, 75, "#42b0ea", "#c3e1f5"),
];

/// Probe Q32 (kde-more.md K747, K748, K751, #164): the device row that holds an edge of a
/// selected alternate row of a kde-breeze light table without its grid, the body at rest and
/// scrolled, its first row made taller by each 1/32 of a point (egui lays a row on 1/32 of a
/// point) up to 10 at 0.9 and 4 at the others, where s / 32 steps through every 1/320 or 1/128
/// of a device pixel, so that the selected row's edges cut their device rows at every share Q32
/// read to the hundredth: Breeze gives the device row
/// to the row holding its centre and a tie to the upper row, so where the selected row covers
/// more than half of it, or half at its bottom edge, Q32's tint for the scale, edge and share
/// (`ListWidget::selected_edge_fill`), else the selection's plain fill; where it covers less, or
/// half at its top edge, the neighbour's plain colour, the view's Base. The share comes from the
/// edge's place in the window, s × y: 1.5's top edge at a share of 1/2 is the neighbour's, not
/// the highlight's.
#[test]
fn a_selected_alternate_rows_edge_rows_are_q32s() -> TestResult {
    let theme =
        NtTheme::preset(Preset::KdeBreeze).with_transform(|r| r.list.grid_shown = Some(false));
    let hex = |s: &str| egui::Color32::from_hex(s).map_err(|e| format!("{s}: {e:?}"));
    let (base, alternate) = (hex("#ffffff")?, hex("#f7f7f7")?);
    let mut seen_tie = [false; 2];
    let mut tinted = [false; Q32_LIGHT.len()];
    for s in [0.9_f32, 0.75, 1.25, 1.5] {
        let scale = native_theme_egui::pixels::device_scale(s);
        for focused in [true, false] {
            let plain = hex(if focused { "#3daee9" } else { "#c2e0f5" })?;
            let ctx = installed_still(&theme);
            ctx.set_pixels_per_point(s);
            // the selected row 3's place and the picture, the first row `extra` taller
            let drawn = |extra: f32, offset: f32| {
                let mut out = None;
                for _ in 0..3 {
                    out = Some(pass(&ctx, idle(), |ui| {
                        Table::new(ui)
                            .focused(focused)
                            .striped(true)
                            .show(|builder, look| {
                                builder
                                    .column(Column::exact(80.0))
                                    .column(Column::exact(80.0))
                                    .max_scroll_height(200.0)
                                    .vertical_scroll_offset(offset)
                                    .header(look.header_height(), |mut row| {
                                        let _ = look.title(&mut row, "Name", None);
                                    })
                                    .body(|mut body| {
                                        let rows: Rows<'_> = look.body(&mut body);
                                        for i in 0..12 {
                                            let more = if i == 0 { extra } else { 0.0 };
                                            body.row(look.row_height() + more, |row| {
                                                let _ = rows.row(row, i == 3, |row| {
                                                    row.col(|ui| {
                                                        ui.label(format!("row {i}"));
                                                    });
                                                    row.col(|ui| {
                                                        ui.label("cell");
                                                    });
                                                });
                                            });
                                        }
                                    });
                            });
                    }));
                }
                let out = out?;
                let drawn = rects(&out);
                let lit = drawn
                    .iter()
                    .find(|d| d.fill == plain && d.rect.height() > 20.0)?
                    .rect;
                // the row's own place: its alternate fill, laid where the row is, under the
                // highlight, which is cut to device pixels
                let row = drawn
                    .iter()
                    .find(|d| d.fill == alternate && d.rect.contains(lit.center()))?
                    .rect;
                Some((row, super::pixels::Picture::of(&ctx, out.shapes)))
            };
            for offset in [0.0_f32, 13.3] {
                let steps: u16 = if s == 0.9 { 320 } else { 128 };
                for step in 0..steps {
                    let extra = f32::from(step) / 32.0;
                    let (lit, picture) = drawn(extra, offset).ok_or("the table")?;
                    for (top, y) in [(true, lit.top()), (false, lit.bottom())] {
                        let at = f64::from(y) * scale;
                        let row = at.floor();
                        let fract = at - row;
                        let cover = if top { 1.0 - fract } else { fract };
                        let hundredths = (cover * 100.0).round();
                        if !(1.0..=99.0).contains(&hundredths) {
                            continue;
                        }
                        let held = hundredths > 50.0 || (hundredths > 49.0 && !top);
                        let tint = Q32_LIGHT.iter().position(|&(at_s, at_top, h, ..)| {
                            at_s == s && at_top == top && f64::from(h) == hundredths
                        });
                        let expected = match tint.zip(tint.and_then(|i| Q32_LIGHT.get(i))) {
                            _ if !held => base,
                            Some((i, &(.., on, off))) => {
                                if let Some(met) = tinted.get_mut(i) {
                                    *met = true;
                                }
                                hex(if focused { on } else { off })?
                            }
                            None => plain,
                        };
                        let centre = egui::pos2(lit.left() + 40.0, ((row + 0.5) / scale) as f32);
                        // K751's literal reading at 1.5: a tie's device row is the upper row's
                        // plain colour, the neighbour's Base #ffffff above the selected row, the
                        // selection's own fill below it, no tint
                        if s == 1.5 && hundredths == 50.0 {
                            seen_tie[usize::from(!top)] = true;
                            let literal = if top { hex("#ffffff")? } else { plain };
                            assert_eq!(
                                picture.at(egui::Color32::BLACK, centre),
                                literal,
                                "K751 at 1.5, the {} edge's tie",
                                if top { "top" } else { "bottom" }
                            );
                        }
                        let case = format!(
                            "{s}, focused {focused}, scrolled {offset}, the {} edge at {at:.3}, \
                             cover {hundredths}",
                            if top { "top" } else { "bottom" }
                        );
                        assert_eq!(picture.at(egui::Color32::BLACK, centre), expected, "{case}");
                    }
                }
            }
        }
    }
    assert_eq!(
        seen_tie, [true; 2],
        "1.5's ties at the top and the bottom edge met"
    );
    assert_eq!(
        tinted,
        [true; Q32_LIGHT.len()],
        "every tint of Q32's table met"
    );
    Ok(())
}

/// Where the table keeps the widths itself (kde-breeze, `list.header_line_placement`
/// `AliasedClipped`, kde-more.md K1085) its first passes are egui_extras' own: egui_extras' first
/// pass measures a column sized to its contents at its suggested width, its cells laid from the
/// last pass's widths, so in the first pass the cells after the first stand where the columns
/// laid before them measured; the table's own columns lay the same widths and the same cells as
/// the same columns given to egui_extras' builder, in every pass from the first.
#[test]
fn where_the_table_keeps_the_widths_its_first_passes_are_egui_extras_own() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(
        light(&theme).list.header_line_placement,
        Some(native_theme_egui::native_theme::HeaderLinePlacement::AliasedClipped)
    );
    let passes = |ours: bool| {
        let ctx = installed(&theme);
        let mut all = Vec::new();
        for _ in 0..4 {
            let mut seen = (Vec::new(), Vec::new());
            let _ = pass(&ctx, idle(), |ui| {
                Table::new(ui).show(|builder, look| {
                    let builder = builder.resizable(true);
                    let builder = if ours {
                        let columns = [
                            tables::Column::initial(60.0).at_least(40.0),
                            tables::Column::auto().clip(true).resizable(true),
                            tables::Column::remainder().at_most(400.0),
                        ];
                        look.columns(builder, columns)
                    } else {
                        builder
                            .column(Column::initial(60.0).at_least(40.0))
                            .column(Column::auto().clip(true).resizable(true))
                            .column(Column::remainder().at_most(400.0))
                    };
                    builder.body(|mut body| {
                        seen.0 = body.widths().to_vec();
                        let rows = look.body(&mut body);
                        body.row(look.row_height(), |row| {
                            let _ = rows.row(row, false, |row| {
                                for text in ["a", "a longer text", "c"] {
                                    let (r, _) = row.col(|ui| {
                                        ui.label(text);
                                    });
                                    seen.1.push(r);
                                }
                            });
                        });
                    });
                });
            });
            all.push(seen);
        }
        all
    };
    let (ours, own) = (passes(true), passes(false));
    let first = ours
        .first()
        .map(|(_, cells)| cells.clone())
        .unwrap_or_default();
    let last = ours
        .last()
        .map(|(_, cells)| cells.clone())
        .unwrap_or_default();
    assert!(
        matches!((first.get(1), last.get(1)), (Some(a), Some(b)) if a.left() < b.left()),
        "the first pass lays the second cell left of where it stands after: {first:?} {last:?}"
    );
    assert_eq!(ours, own);
}
