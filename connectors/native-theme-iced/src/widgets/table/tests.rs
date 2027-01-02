use std::cell::RefCell;

use iced_core::keyboard::key;
use iced_core::text::LineHeight;
use iced_core::widget::operation::focusable;
use iced_core::{Pixels, keyboard};
use native_theme::{ListRule, MotionPreference, Preset, ThemeContext};

use super::*;
use crate::widgets::drop_down::tests::{
    key_event, near, not_static_noto_sans, over, send, send_told,
};
use crate::widgets::list::tests::{
    ScrollTo, assert_dimmed_once, assert_kept_in_the_corners, dimming, unstated_disabled, wait_of,
    wheel_by, window_under,
};
use crate::widgets::text_field::tests::{
    El, Swatch, TestResult, Timed, Window, assert_between,
    assert_focus_fades_from_the_hovered_line, kde, lined,
};

mod fills;
mod frame;
mod rule;

const SIZE: Size = Size::new(300.0, 200.0);
const ID: &str = "table";

/// What the table sent: a row chosen or a column sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sent {
    Row(usize),
    Sort(usize),
}

type Log = Rc<RefCell<Vec<Sent>>>;

/// A label of 14 px on a line of 18, as a 10 pt Noto Sans line is (K173).
fn label(text: &str) -> El<'_> {
    iced_widget::text(text)
        .size(Pixels(14.0))
        .line_height(LineHeight::Absolute(Pixels(18.0)))
        .into()
}

/// How a test table is built.
struct Spec {
    widths: Vec<Length>,
    sorts: Vec<Option<Sort>>,
    /// Every column's title, where given; else "Name", then "Size".
    title: Option<&'static str>,
    rows: usize,
    cell: &'static str,
    selected: Option<usize>,
    grid: Option<bool>,
    stripes: Option<bool>,
    height: Length,
    enabled: bool,
    stretch_last: bool,
    /// Whether the table has `on_deselect`, whose message the log does not
    /// hold: only the count of messages tells it.
    deselect: bool,
    /// The rows disabled.
    disabled_rows: Vec<usize>,
    /// The rows' keys, where given.
    keys: Option<Vec<u32>>,
    /// The scale a [`crate::widgets::window_scale`] round the table states,
    /// where one does.
    scale: Option<f32>,
    /// How far down the window the table lies, in a container of its own
    /// where above 0.
    above: f32,
}

impl Default for Spec {
    fn default() -> Self {
        Self {
            widths: vec![Length::Shrink, Length::Shrink],
            sorts: vec![None, None],
            title: None,
            rows: 3,
            cell: "Cell",
            selected: None,
            grid: None,
            stripes: None,
            height: Length::Shrink,
            enabled: true,
            stretch_last: false,
            deselect: false,
            disabled_rows: Vec::new(),
            keys: None,
            scale: None,
            above: 0.0,
        }
    }
}

/// The table of `r` built by `spec` at the window's top-left corner, each
/// message pushed to the log returned.
fn table_of(
    r: &ResolvedTheme,
    spec: Spec,
) -> Result<(Window<'static>, Log), Box<dyn std::error::Error>> {
    let log: Log = Rc::default();
    let (select, sort) = (Rc::clone(&log), Rc::clone(&log));
    let columns = spec
        .widths
        .iter()
        .zip(&spec.sorts)
        .enumerate()
        .map(|(i, (width, sorted))| {
            let title = match spec.title {
                Some(title) => title,
                None if i == 0 => "Name",
                None => "Size",
            };
            Column::new(label(title)).width(*width).sort(*sorted)
        })
        .collect();
    let rows = (0..spec.rows)
        .map(|_| spec.widths.iter().map(|_| label(spec.cell)).collect())
        .collect();
    let mut table = Table::new(r, columns, rows, spec.selected, move |i| {
        select.borrow_mut().push(Sent::Row(i));
    })?
    .on_sort(move |i| sort.borrow_mut().push(Sent::Sort(i)))
    .height(spec.height)
    .enabled(spec.enabled)
    .stretch_last(spec.stretch_last)
    .disabled_rows(spec.disabled_rows)
    .row_keys(spec.keys.iter().flatten().copied())
    .id(widget::Id::new(ID));
    if let Some(grid) = spec.grid {
        table = table.grid(grid);
    }
    if let Some(stripes) = spec.stripes {
        table = table.stripes(stripes);
    }
    if spec.deselect {
        table = table.on_deselect(());
    }
    let table: Element<'static, (), Theme, iced::Renderer> = if spec.above > 0.0 {
        let above = Padding::ZERO.top(spec.above);
        iced_widget::container(table).padding(above).into()
    } else {
        table.into()
    };
    let element: Element<'static, (), Theme, iced::Renderer> = match spec.scale {
        Some(scale) => crate::widgets::window_scale(Some(scale), table),
        None => table,
    };
    Ok((Window::new(element, SIZE)?, log))
}

/// The table's box, its header sections and its rows, each row's cells.
fn nodes(window: &Window<'_>) -> (Rectangle, Vec<Rectangle>, Vec<Vec<Rectangle>>) {
    let table = Layout::new(&window.node);
    let count = table.children().count().saturating_sub(1);
    let headers = table.children().take(count).map(|n| n.bounds()).collect();
    let rows = body(table)
        .map(|rows| {
            rows.children()
                .map(|row| row.children().map(|cell| cell.bounds()).collect())
                .collect()
        })
        .unwrap_or_default();
    (table.bounds(), headers, rows)
}

/// The pixel at logical `(x, y)` of a scale 1 shot.
fn px(window: &Window<'_>, shot: &[u8], x: f32, y: f32) -> Option<[u8; 3]> {
    window.pixel(shot, 1.0, x as u32, y as u32)
}

fn at(point: Point) -> mouse::Cursor {
    mouse::Cursor::Available(point)
}

fn press() -> Event {
    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
}

fn release() -> Event {
    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
}

/// The window drawn at scale 1 over white with the pointer at `cursor`.
fn shot_at(window: &mut Window<'_>, cursor: mouse::Cursor) -> Vec<u8> {
    let viewport = Rectangle::with_size(window.size);
    shot_in(window, cursor, viewport)
}

/// [`shot_at`], the widgets told that `viewport` is what is shown of them.
fn shot_in(window: &mut Window<'_>, cursor: mouse::Cursor, viewport: Rectangle) -> Vec<u8> {
    use iced::advanced::renderer::Headless as _;
    use iced_core::Renderer as _;
    window.renderer.reset(Rectangle::with_size(window.size));
    window.element.as_widget().draw(
        &window.tree,
        &mut window.renderer,
        &Theme::Light,
        &renderer::Style {
            text_color: Color::BLACK,
        },
        Layout::new(&window.node),
        cursor,
        &viewport,
    );
    let physical = Size::new(window.size.width as u32, window.size.height as u32);
    window.renderer.screenshot(physical, 1.0, Color::WHITE)
}

/// A part's fill, where stated as one colour.
fn fill(part: &native_theme::PartStyle) -> Result<Color, Box<dyn std::error::Error>> {
    Ok(crate::fill_of(part, "fill")?.ok_or("no fill")?)
}

/// A table part's query in `flags`.
fn q(flags: WidgetState) -> ListQuery {
    table_query(flags, false)
}

/// The grid's and the header's lines are `list.grid_width` and
/// `list.header_separator(NONE).min_size[0]` wide, and the sort arrow
/// `list.sort_arrow`'s size and pen (kde-breeze 1, 1, 10 and 1.0, K817,
/// K818); a patch of 3, 2, 14 and 2 moves each, and a negative width is
/// unmapped.
#[test]
fn the_tables_lines_and_sort_arrow_are_the_lists() -> TestResult {
    let r = kde();
    let look = table_look(&r, true)?;
    assert_eq!((look.grid_width, look.section_line), (1.0, 1.0));
    let arrows = look.arrows.ok_or("no sort arrows")?;
    assert_eq!(arrows.ascending.size, 10.0);
    let rule = ListRule::new()
        .header_separator(native_theme::PartPatch::new().min_size([Some(2.0), None]))
        .sort_arrow(
            native_theme::IconPatch::new()
                .size(14.0)
                .stroke_width(Some(2.0)),
        );
    let mut patched = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(native_theme::ThemePatch::new().list(rule))
        .resolve(&ThemeContext::light());
    patched.list.grid_width = Some(3.0);
    let look = table_look(&patched, true)?;
    assert_eq!((look.grid_width, look.section_line), (3.0, 2.0));
    let arrows = look.arrows.ok_or("no sort arrows")?;
    assert_eq!(arrows.ascending.size, 14.0);
    let mut bad = patched;
    bad.list.grid_width = Some(-1.0);
    assert!(matches!(
        table_look(&bad, true),
        Err(Unmapped("list.grid_width"))
    ));
    Ok(())
}

/// kde-breeze's table (K152, K75, D42): the header and the cells start 2
/// inside the frame's edge; each row 30 high, its last pixel row and each
/// cell's last column the grid in `list.grid_color`; the columns end
/// before the view does, as a `QTableView`'s, whose header stretches no
/// section.
#[test]
fn kde_rows_are_30_with_the_grid_in_their_last_pixel_row() -> TestResult {
    let r = kde();
    let (mut window, _) = table_of(&r, Spec::default())?;
    let (table, headers, rows) = nodes(&window);
    let header = headers.first().ok_or("no header")?;
    assert_eq!((header.x - table.x, header.y - table.y), (2.0, 2.0));
    let (Some(first), Some(last)) = (rows.first(), rows.get(2)) else {
        return Err("no rows".into());
    };
    let (Some(cell), Some(end)) = (first.first(), last.get(1)) else {
        return Err("no cells".into());
    };
    assert_eq!(cell.height, 30.0);
    assert_eq!(cell.y, header.y + header.height, "below the header");
    assert!(
        end.x + end.width < table.x + table.width - 2.0,
        "the last column takes no rest"
    );
    let grid = crate::to_color(r.list.grid_color);
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    let bottom = cell.y + cell.height - 1.0;
    let right = cell.x + cell.width - 1.0;
    assert!(near(px(&window, &shot, cell.center_x(), bottom), grid, 2.0));
    assert!(near(px(&window, &shot, right, cell.center_y()), grid, 2.0));
    let inside = fill(&r.list.container(q(WidgetState::NONE)))?;
    assert!(near(
        px(&window, &shot, right - 1.0, bottom - 1.0),
        inside,
        2.0
    ));
    Ok(())
}

/// `grid(false)` draws no line: the cell's last pixel row is the frame's
/// fill.
#[test]
fn grid_off_draws_no_line() -> TestResult {
    let r = kde();
    let spec = Spec {
        grid: Some(false),
        ..Spec::default()
    };
    let (mut window, _) = table_of(&r, spec)?;
    let (_, _, rows) = nodes(&window);
    let cell = rows.first().and_then(|row| row.first()).ok_or("no cell")?;
    let inside = fill(&r.list.container(q(WidgetState::NONE)))?;
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    assert!(near(
        px(&window, &shot, cell.center_x(), cell.y + cell.height - 1.0),
        inside,
        2.0
    ));
    Ok(())
}

/// adwaita states `list.grid_shown` `false` (GN-49): its table draws no
/// grid, a cell's last pixel row the frame's fill, and its rows abut, each
/// as tall as with the grid less the grid's width (`separator.thickness`,
/// which `grid(true)` lays under each row).
#[test]
fn adwaitas_rows_have_no_grid_and_abut() -> TestResult {
    let r = native_theme::Theme::preset(native_theme::Preset::Adwaita)
        .resolve(&native_theme::ThemeContext::light());
    assert_eq!(r.list.grid_shown, Some(false));
    let heights = |grid: Option<bool>| -> Result<(f32, f32, Window<'static>), String> {
        let spec = Spec {
            grid,
            ..Spec::default()
        };
        let (window, _) = table_of(&r, spec).map_err(|e| e.to_string())?;
        let (_, _, rows) = nodes(&window);
        let (Some(first), Some(second)) = (
            rows.first().and_then(|row| row.first()).copied(),
            rows.get(1).and_then(|row| row.first()).copied(),
        ) else {
            return Err("no rows".to_owned());
        };
        Ok((first.height, second.y - first.y, window))
    };
    let (height, pitch, mut window) = heights(None)?;
    let (gridded, _, _) = heights(Some(true))?;
    assert_eq!(pitch, height, "the rows abut");
    assert_eq!(gridded - height, r.separator.thickness, "no grid's room");
    let (_, _, rows) = nodes(&window);
    let cell = rows.first().and_then(|row| row.first()).ok_or("no cell")?;
    let inside = fill(&r.list.container(q(WidgetState::NONE)))?;
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    assert!(near(
        px(&window, &shot, cell.center_x(), cell.y + cell.height - 1.0),
        inside,
        2.0
    ));
    Ok(())
}

/// kde-breeze stripes no rows (K76); `stripes(true)` fills the second row
/// in `list.row`'s alternate fill, the first not.
#[test]
fn stripes_follow_the_theme_and_the_setter() -> TestResult {
    let r = kde();
    let inside = fill(&r.list.container(q(WidgetState::NONE)))?;
    let stripe = fill(&r.list.row(table_query(WidgetState::NONE, true)))?;
    assert_ne!(inside, stripe);
    for (stripes, want) in [(None, inside), (Some(true), stripe)] {
        let spec = Spec {
            stripes,
            ..Spec::default()
        };
        let (mut window, _) = table_of(&r, spec)?;
        let (_, _, rows) = nodes(&window);
        let (Some(first), Some(second)) = (
            rows.first().and_then(|row| row.first()),
            rows.get(1).and_then(|row| row.first()),
        ) else {
            return Err("no rows".into());
        };
        let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
        assert!(near(
            px(&window, &shot, first.x + 2.0, first.y + 2.0),
            inside,
            2.0
        ));
        assert!(
            near(
                px(&window, &shot, second.x + 2.0, second.y + 2.0),
                want,
                2.0
            ),
            "{stripes:?}"
        );
    }
    Ok(())
}

/// The header (B22): 30 high, its bottom line 1 px in its stroke's colour;
/// hovered and pressed in their fills; over a selected row in its
/// `SELECTED` fill (the measurement of 2026-12-15).
#[test]
fn the_header_by_state() -> TestResult {
    let r = kde();
    let l = &r.list;
    let (mut window, log) = table_of(&r, Spec::default())?;
    let (_, headers, _) = nodes(&window);
    let header = *headers.first().ok_or("no header")?;
    assert_eq!(header.height, 30.0);
    let rest = fill(&l.header(q(WidgetState::NONE)))?;
    let hover = fill(&l.header(q(WidgetState::HOVER)))?;
    let pressed = fill(&l.header(q(WidgetState::PRESSED | WidgetState::HOVER)))?;
    assert_ne!(rest, hover);
    let corner = (header.x + 3.0, header.y + 3.0);
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    assert!(near(px(&window, &shot, corner.0, corner.1), rest, 2.0));
    let below = px(
        &window,
        &shot,
        header.center_x(),
        header.y + header.height - 1.0,
    );
    assert!(!near(below, rest, 2.0), "the bottom line");
    let shot = shot_at(&mut window, at(header.center()));
    assert!(near(px(&window, &shot, corner.0, corner.1), hover, 2.0));
    let _ = send(&mut window, press(), at(header.center()));
    assert_eq!(*log.borrow(), vec![], "no sort at the press");
    let shot = shot_at(&mut window, at(header.center()));
    assert!(near(px(&window, &shot, corner.0, corner.1), pressed, 2.0));
    let _ = send(&mut window, release(), at(header.center()));
    assert_eq!(*log.borrow(), vec![Sent::Sort(0)], "sorted at the release");
    // Pressed on one section and released on another: no sort (the
    // `(KDE K243)` entry, item 7).
    let other = *headers.get(1).ok_or("no second header")?;
    let _ = send(&mut window, press(), at(header.center()));
    let _ = send(&mut window, release(), at(other.center()));
    assert_eq!(*log.borrow(), vec![Sent::Sort(0)], "released elsewhere");
    let selected = fill(&l.header(q(WidgetState::SELECTED)))?;
    let spec = Spec {
        selected: Some(1),
        ..Spec::default()
    };
    let (mut window, _) = table_of(&r, spec)?;
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    assert!(near(px(&window, &shot, corner.0, corner.1), selected, 2.0));
    Ok(())
}

/// The ruling's F2 (K217, K275): in a table selecting rows the hover covers
/// the cell under the pointer alone, on an enabled row, unselected or
/// selected, as on a disabled one: under kde-breeze the hovered cell is
/// drawn hovered, the other cell of its row as at rest, up to the pixels
/// just outside the hovered cell's edges.
#[test]
fn an_enabled_rows_hover_covers_its_cell_alone() -> TestResult {
    let r = kde();
    let l = &r.list;
    let view = WidgetState::UNFOCUSED_VIEW;
    for selected in [WidgetState::NONE, WidgetState::SELECTED] {
        assert_ne!(
            l.highlight(q(view | selected | WidgetState::HOVER)),
            l.highlight(q(view | selected)),
            "{selected:?}: kde-breeze draws the hover"
        );
    }
    // Unstated, and at a stated 1, where the painter lays cells on whole
    // pixels: the hovered cell's edge pixel is the same. No grid, which
    // would lie over the cells' edges.
    let mut edges = Vec::new();
    for scale in [None, Some(1.0)] {
        let chosen = Spec {
            selected: Some(1),
            scale,
            grid: Some(false),
            ..three_columns()
        };
        let (mut window, _) = table_of(&r, chosen)?;
        let (_, _, rows) = nodes(&window);
        for row in [0, 1] {
            let cells = rows.get(row).ok_or("no row")?;
            let (Some(first), Some(second)) = (cells.first(), cells.get(1)) else {
                return Err("no cells".into());
            };
            let rest = shot_at(&mut window, mouse::Cursor::Unavailable);
            let on = shot_at(&mut window, at(first.center()));
            let (x, y) = (first.x + 3.0, first.y + 3.0);
            assert_ne!(
                px(&window, &rest, x, y),
                px(&window, &on, x, y),
                "{scale:?}, row {row}: hovered"
            );
            let (x, y) = (second.x + 3.0, second.y + 3.0);
            assert_eq!(
                px(&window, &rest, x, y),
                px(&window, &on, x, y),
                "{scale:?}, row {row}: beside it"
            );
            // The cell's clip (K449) cuts its pen's outer half: the pixels
            // just outside its edges are as at rest, above it the row
            // painted before it.
            let (middle_x, middle_y) = (first.center_x(), first.center_y());
            let right = first.x + first.width;
            let above = (row > 0).then_some(("above", middle_x, first.y - 0.5));
            for (what, x, y) in [
                ("right", right + 0.5, middle_y),
                ("below", middle_x, first.y + first.height + 0.5),
            ]
            .into_iter()
            .chain(above)
            {
                assert_eq!(
                    px(&window, &rest, x, y),
                    px(&window, &on, x, y),
                    "{scale:?}, row {row}: just {what} the cell"
                );
            }
            edges.push(px(&window, &on, right - 0.5, middle_y));
        }
    }
    // Within 2 steps: iced's quad and the painter's cells round apart.
    let (unstated, stated) = edges.split_at(2);
    for (a, b) in unstated.iter().zip(stated) {
        let (Some(a), Some(b)) = (a, b) else {
            return Err("no edge pixel".into());
        };
        assert!(
            a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 2),
            "the hovered cell's edge pixel: {a:02x?} unstated, {b:02x?} at 1"
        );
    }
    Ok(())
}

/// Probe Q2 (K478, K479) in kde-breeze's row-selecting table, inside
/// the hovered cell: on an unselected row K217's fill over the cell
/// (#c4e6f8 / #204357), on the selected row its fill turned #44bfff in both
/// schemes, the row's other cells kept #3daee9; disabled, a hover drawn
/// all the same, #eeefef / #16191b on an unselected cell, #fafcfe /
/// #222528 on the selected one.
#[test]
fn a_hovered_cell_is_drawn_as_probe_q2_reads_it() -> TestResult {
    let rgb = |c: u32| Color::from_rgb8((c >> 16) as u8, (c >> 8) as u8, c as u8);
    for (ctx, unselected, selected, off, off_selected) in [
        (
            ThemeContext::light(),
            0xc4e6f8,
            0x44bfff,
            0xeeefef,
            0xfafcfe,
        ),
        (ThemeContext::dark(), 0x204357, 0x44bfff, 0x16191b, 0x222528),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        for enabled in [true, false] {
            let spec = Spec {
                selected: Some(1),
                enabled,
                ..three_columns()
            };
            let (mut window, _) = table_of(&r, spec)?;
            window.focus(ID);
            let (_, _, rows) = nodes(&window);
            for (row, want) in [
                (0, if enabled { unselected } else { off }),
                (1, if enabled { selected } else { off_selected }),
            ] {
                let cells = rows.get(row).ok_or("no row")?;
                let (Some(first), Some(second)) = (cells.first(), cells.get(1)) else {
                    return Err("no cells".into());
                };
                let shot = shot_at(&mut window, at(first.center()));
                let got = px(&window, &shot, first.x + 3.0, first.y + 3.0);
                assert!(
                    near(got, rgb(want), 1.0),
                    "{:?}, enabled {enabled}, row {row}: {got:02x?}, not {want:06x}",
                    r.scheme()
                );
                if enabled && row == 1 {
                    let beside = px(&window, &shot, second.x + 3.0, second.y + 3.0);
                    assert!(near(beside, rgb(0x3daee9), 1.0), "beside: {beside:02x?}");
                }
            }
        }
    }
    Ok(())
}

/// A table's cells go along their highlight's transition: under adwaita the
/// whole row the pointer comes to, the part beside its last column too, and
/// under kde-breeze its cell alone. Without the code they change in the
/// frame of the pointer's move.
#[test]
fn the_cells_go_along_their_transition() -> TestResult {
    use crate::widgets::text_field::tests::reddened;

    let hover = WidgetState::HOVER;
    for preset in [Preset::Adwaita, Preset::KdeBreeze] {
        let r = reddened(preset, hover, |patch, states, part| {
            patch.list(ListRule::new().states(states).highlight(part))
        });
        let swatch = || Element::new(Swatch(16.0));
        let columns = (0..2)
            .map(|_| Column::new(swatch()).width(Length::Fixed(80.0)))
            .collect();
        let rows = (0..3).map(|_| vec![swatch(), swatch()]).collect();
        let table: Table<'_, (), iced::Renderer> =
            Table::new(&r, columns, rows, None, |_| ())?.stripes(false);
        let mut t = Timed::new(table.into(), SIZE)?;
        let (_, _, rows) = nodes(&t.window);
        let [first, second] = [0, 1].map(|c| rows.get(1).and_then(|row| row.get(c)).copied());
        let (first, second) = (first.ok_or("no cell")?, second.ok_or("no cell")?);
        let inside = |cell: Rectangle| ((cell.x + 60.0) as u32, cell.center_y() as u32);
        let beside = (
            (second.x + second.width + 40.0) as u32,
            second.center_y() as u32,
        );
        let over = at(Point::new(first.x + 60.0, first.center_y()));
        let (white, red) = ([255; 3], [255, 0, 0]);
        for (ms, part) in [(100, 0.0), (150, 0.5), (200, 1.0), (1000, 1.0)] {
            let shown = t.at(ms, over);
            let what = format!("{preset:?} at {ms}");
            assert_between(shown.px(inside(first)), white, red, part, &what);
            let row = if r.list.interaction == Some(native_theme::ListInteraction::QtItemView) {
                0.0
            } else {
                part
            };
            assert_between(shown.px(inside(second)), white, red, row, &what);
            if r.list.rows_end_at_last_column != Some(true) {
                assert_between(shown.px(beside), white, red, row, &what);
            }
        }
    }
    Ok(())
}

/// The header the pointer comes to goes along its transition, the other one
/// resting, and so does the frame round the table. Without the code each
/// changes in the frame of the pointer's move, and no list names it.
#[test]
fn a_header_and_the_frame_go_along_their_transition() -> TestResult {
    use crate::widgets::text_field::tests::reddened;

    let hover = WidgetState::HOVER;
    let header = reddened(Preset::Adwaita, hover, |patch, states, part| {
        patch.list(ListRule::new().states(states).header(part))
    });
    let frame = reddened(Preset::Adwaita, hover, |patch, states, part| {
        patch.list(ListRule::new().states(states).container(part))
    });
    let (white, red) = ([255; 3], [255, 0, 0]);
    let steps = [(1000, 0.0), (1050, 0.5), (1200, 1.0)];
    let pixel = |point: Point| (point.x as u32, point.y as u32);

    let mut t = followed(&header)?;
    let (_, headers, _) = nodes(&t.window);
    let [a, b] = headers.as_slice() else {
        return Err("two headers".into());
    };
    // Above the titles.
    let [a, b] = [a, b].map(|header| Point::new(header.center_x(), header.y + 2.0));
    assert_eq!(t.at(0, mouse::Cursor::Unavailable).px(pixel(a)), white);
    for (ms, share) in steps {
        let shown = t.at(ms, at(a));
        let what = format!("the header at {ms}");
        assert_between(shown.px(pixel(a)), white, red, share, &what);
        assert_eq!(shown.px(pixel(b)), white, "the other at {ms}");
        assert_eq!(shown.redraw, share < 1.0, "{what}");
    }

    let mut t = followed(&frame)?;
    // Below the one row.
    let inside = Point::new(20.0, 90.0);
    assert_eq!(t.at(0, mouse::Cursor::Unavailable).px(pixel(inside)), white);
    for (ms, share) in steps {
        let shown = t.at(ms, at(inside));
        assert_between(shown.px(pixel(inside)), white, red, share, "the frame");
    }
    Ok(())
}

/// Over all presets the pointer lights what a press there selects, the row,
/// the column or, where it selects nothing, nothing, but where the theme
/// states how the view behaves (kde-breeze, K217) the cell alone; over a
/// disabled row of a theme that does not, nothing.
#[test]
fn the_pointer_lights_what_a_press_selects() -> TestResult {
    let swatch = || Element::new(Swatch(16.0));
    let mut seen = 0;
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            let alone = r.list.interaction == Some(native_theme::ListInteraction::QtItemView);
            // A preset may state no look for a hovered row.
            let state = WidgetState::HOVER | WidgetState::UNFOCUSED_VIEW;
            let drawn = fill(&r.list.highlight(q(state))).is_ok_and(|color| color.a > 0.0);
            for what in ["row", "rows", "columns", "nothing"] {
                let table: Table<'_, (), iced::Renderer> = Table::new(
                    &r,
                    (0..2)
                        .map(|_| Column::new(swatch()).width(Length::Fixed(80.0)))
                        .collect(),
                    (0..4).map(|_| vec![swatch(), swatch()]).collect(),
                    None,
                    |_| (),
                )?
                .stripes(false)
                .disabled_rows([3]);
                let table = match what {
                    "row" => table,
                    "rows" => table.selection([], |_| ()),
                    "columns" => table.column_selection([], true, |_| ()),
                    _ => table.no_selection(),
                };
                let mut window = Window::new(table.into(), SIZE)?;
                let (_, _, rows) = nodes(&window);
                let rest = shot_at(&mut window, mouse::Cursor::Unavailable);
                for (on, enabled) in [((1, 0), true), ((3, 0), false)] {
                    let cell = rows.get(on.0).and_then(|row| row.get(on.1));
                    let shot = shot_at(&mut window, at(cell.ok_or("no cell")?.center()));
                    for (i, row) in rows.iter().enumerate().take(3) {
                        for (c, cell) in row.iter().enumerate() {
                            let (x, y) = (cell.x + 60.0, cell.center_y());
                            let lit = px(&window, &shot, x, y) != px(&window, &rest, x, y);
                            let wanted = enabled
                                && match what {
                                    _ if alone => (i, c) == on,
                                    "row" | "rows" => i == on.0,
                                    "columns" => c == on.1,
                                    _ => false,
                                };
                            seen += usize::from(lit);
                            assert_eq!(
                                lit,
                                wanted && drawn,
                                "{preset:?} {:?} {what}, on {on:?}: cell {i}, {c}",
                                context.scheme
                            );
                        }
                    }
                }
            }
        }
    }
    assert!(seen > 0, "a preset lights a hovered row");
    Ok(())
}

/// Each part of a disabled table is the theme's answer with `DISABLED`
/// (kde-breeze, K222): the headers, their lines and titles, the cells, their
/// labels and the grid, hovered and selected ones too; it answers no press
/// and no key and is no Tab stop.
#[test]
fn a_disabled_table_asks_every_part_so() -> TestResult {
    let r = kde();
    let l = &r.list;
    let disabled = WidgetState::DISABLED;
    let layer = |under: Color, part: &native_theme::PartStyle| -> Mapped<Color> {
        Ok(over(
            under,
            crate::fill_of(part, "fill")?.unwrap_or(Color::TRANSPARENT),
        ))
    };
    let log: Log = Rc::default();
    let (select, sort) = (Rc::clone(&log), Rc::clone(&log));
    let swatch = || Element::new(Swatch(16.0));
    let table = Table::new(
        &r,
        vec![
            Column::new(swatch())
                .width(Length::Fixed(80.0))
                .sort(Some(Sort::Ascending)),
            Column::new(swatch()),
        ],
        (0..3).map(|_| vec![swatch(), swatch()]).collect(),
        Some(1),
        move |i| select.borrow_mut().push(Sent::Row(i)),
    )?
    .on_sort(move |i| sort.borrow_mut().push(Sent::Sort(i)))
    .id(widget::Id::new(ID))
    .enabled(false);
    let mut window = Window::new(table.into(), SIZE)?;
    let (_, headers, rows) = nodes(&window);
    let first = *headers.first().ok_or("no header")?;
    let cell = *rows.first().and_then(|row| row.first()).ok_or("no cell")?;
    let chosen = *rows.get(1).and_then(|row| row.first()).ok_or("no cell")?;
    let frame = over(Color::WHITE, fill(&l.container(q(disabled)))?);
    for cursor in [
        mouse::Cursor::Unavailable,
        at(first.center()),
        at(cell.center()),
        at(chosen.center()),
    ] {
        let hovered = |area: Rectangle| {
            if cursor.is_over(area) {
                WidgetState::HOVER
            } else {
                WidgetState::NONE
            }
        };
        let shot = shot_at(&mut window, cursor);
        let flags = disabled | WidgetState::SELECTED | hovered(first);
        let inside = layer(frame, &l.header(q(flags)))?;
        let got = px(&window, &shot, first.x + 3.0, first.y + 3.0);
        assert!(near(got, inside, 1.0), "header {flags:?}: {got:?}");
        let line = layer(inside, &l.header_separator(q(disabled)))?;
        let got = px(&window, &shot, first.x + first.width - 1.0, first.y + 10.0);
        assert!(near(got, line, 1.0), "section line: {got:?} not {line:?}");
        let title = text_color_of(&l.header_label(q(flags))).ok_or("no title colour")?;
        let at_title = Layout::new(&window.node)
            .children()
            .next()
            .and_then(|header| header.children().next())
            .ok_or("no title")?
            .bounds()
            .center();
        let got = px(&window, &shot, at_title.x, at_title.y);
        assert!(near(got, over(inside, title), 1.0), "title: {got:?}");
        for (cell, selected) in [(cell, WidgetState::NONE), (chosen, WidgetState::SELECTED)] {
            let view = disabled | WidgetState::UNFOCUSED_VIEW;
            let flags = view | selected | hovered(cell);
            let inside = layer(layer(frame, &l.row(q(flags)))?, &l.highlight(q(flags)))?;
            let got = px(&window, &shot, cell.x + 3.0, cell.y + 3.0);
            assert!(near(got, inside, 1.0), "cell {flags:?}: {got:?}");
            let label = text_color_of(&l.item_label(q(flags))).ok_or("no label colour")?;
            let (x, y) = (cell.x + 14.0, cell.center_y());
            let got = px(&window, &shot, x, y);
            assert!(near(got, over(inside, label), 1.0), "label: {got:?}");
            let grid = crate::to_color(l.grid_color_disabled.ok_or("no grid colour")?);
            let got = px(&window, &shot, cell.x + cell.width - 1.0, y);
            assert!(near(got, over(frame, grid), 1.0), "grid: {got:?}");
        }
    }
    let look = table_look(&r, false)?;
    assert_eq!(
        look.headers.first().map(|header| header.arrow),
        Some(MarkPaint::of(&l.sort_arrow(q(disabled)))),
        "the sort arrow"
    );
    for at in [at(first.center()), at(cell.center())] {
        for event in [press(), release()] {
            assert!(!window.event(event, at).captured);
        }
    }
    window.focus(ID);
    assert_eq!(window.focused(), None);
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(!window.event(down, at(cell.center())).captured);
    assert_eq!(*log.borrow(), vec![]);
    Ok(())
}

/// A selected row's cells are each filled to their corners, square, the
/// grid between them and under the row unchanged, no line of their own
/// (K152; kde-more.md K308, M31).
#[test]
fn a_selected_row_is_square_and_covers_its_cells() -> TestResult {
    let r = kde();
    let spec = Spec {
        selected: Some(1),
        ..Spec::default()
    };
    let (mut window, _) = table_of(&r, spec)?;
    window.focus(ID);
    let (_, _, rows) = nodes(&window);
    let row = rows.get(1).ok_or("no row")?;
    let selected = fill(&r.list.highlight(q(WidgetState::SELECTED)))?;
    let grid = crate::to_color(r.list.grid_color);
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    for cell in row {
        let last = (cell.x + cell.width - 2.0, cell.y + cell.height - 2.0);
        for (x, y) in [(cell.x, cell.y), last] {
            assert!(near(px(&window, &shot, x, y), selected, 2.0), "({x}, {y})");
        }
        let line = (cell.x + cell.width - 1.0, cell.center_y());
        assert!(near(px(&window, &shot, line.0, line.1), grid, 2.0));
        let under = (cell.center_x(), cell.y + cell.height - 1.0);
        assert!(near(px(&window, &shot, under.0, under.1), grid, 2.0));
    }
    Ok(())
}

/// The sort arrow is `marks.arrow` at `list.sort_arrow`'s size and stroke
/// (K817), up for an ascending sort under kde-breeze (K47), down for a
/// descending one; the widget's own where the theme does not state its way,
/// and where it states no shape, in the size and the way it does state.
#[test]
fn the_sort_arrow_points_up_for_ascending() -> TestResult {
    let r = kde();
    let shape = r.marks.arrow.as_ref().ok_or("no arrow")?;
    let chevron = r.list.sort_arrow(table_query(WidgetState::NONE, false));
    let look = table_look(&r, true)?;
    let arrows = look.arrows.ok_or("no arrows")?;
    let written = |turn| Written::of(shape, &chevron, turn).map_err(|_| "unwritten");
    assert_eq!(arrows.ascending, written(Turn::Up)?);
    assert_eq!(arrows.descending, written(Turn::Down)?);
    let mut r = kde();
    r.list.ascending_arrow_up = None;
    assert!(table_look(&r, true)?.arrows.is_none());
    let mut r = kde();
    r.marks.arrow = None;
    for up in [true, false] {
        r.list.ascending_arrow_up = Some(up);
        let look = table_look(&r, true)?;
        assert!(look.arrows.is_none());
        assert_eq!((look.own_arrow, look.own_arrow_up), (Some(10.0), up));
    }
    // macOS states its size and no line to draw the theme's arrow with.
    let r = native_theme::Theme::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
    assert!(r.marks.arrow.is_some());
    let arrow = r.list.sort_arrow(table_query(WidgetState::NONE, false));
    let look = table_look(&r, true)?;
    assert!(look.arrows.is_none());
    assert_eq!(
        (arrow.stroke_width, look.own_arrow),
        (None, Some(arrow.size))
    );
    Ok(())
}

/// Under every preset, light and dark, a table with a sorted column shows
/// an arrow in its header at the trailing padding, up for an ascending sort
/// and down for a descending one, and none in a column not sorted; the
/// title makes room for it.
#[test]
fn a_sorted_column_shows_which_way_under_every_preset() -> TestResult {
    let wide = |sort: Option<Sort>, r: &ResolvedTheme| {
        let spec = Spec {
            widths: vec![Length::Fixed(100.0), Length::Fixed(100.0)],
            sorts: vec![sort, None],
            ..Spec::default()
        };
        table_of(r, spec)
    };
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&ctx);
            let what = format!("{preset:?} {:?}", ctx.scheme);
            let look = table_look(&r, true)?;
            let (mut plain, _) = wide(None, &r)?;
            let unsorted = plain.shot(1.0);
            for sort in [Sort::Ascending, Sort::Descending] {
                let (mut window, _) = wide(Some(sort), &r)?;
                let (_, headers, _) = nodes(&window);
                let section = *headers.first().ok_or("no header")?;
                let size = match &look.arrows {
                    Some(arrows) => arrows.ascending.size,
                    None => look
                        .own_arrow
                        .unwrap_or(text::Renderer::default_size(&window.renderer).0),
                };
                let end = section.x + section.width - look.header_padding.right;
                let shot = window.shot(1.0);
                // The columns the arrow's ink spans in each of its rows.
                let spans: Vec<u32> = (section.y as u32..(section.y + section.height) as u32)
                    .filter_map(|y| {
                        let ink: Vec<u32> = ((end - size) as u32..end.ceil() as u32)
                            .filter(|x| {
                                window.pixel(&shot, 1.0, *x, y)
                                    != plain.pixel(&unsorted, 1.0, *x, y)
                            })
                            .collect();
                        Some(ink.last()? - ink.first()?)
                    })
                    .collect();
                let (Some(top), Some(bottom)) = (spans.first(), spans.last()) else {
                    return Err(format!("{what} {sort:?}: no arrow").into());
                };
                let up = top < bottom;
                assert_eq!(up, sort == Sort::Ascending, "{what} {sort:?}: {spans:?}");
                assert!(
                    spans.len() as f32 <= size.ceil(),
                    "{what} {sort:?}: {spans:?}"
                );
            }
        }
    }
    Ok(())
}

/// Under every preset that states no sort arrow, light and dark, in both
/// directions, the widget's own is as large as the title's text and no
/// higher than its line, and stands `list.sort_arrow_gap` from the title,
/// `layout.widget_gap` where that is unstated, none where neither is
/// stated.
#[test]
fn the_own_sort_arrow_is_as_large_as_the_title_and_stands_off_it() -> TestResult {
    let mut faults = Vec::new();
    let mut own = 0;
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            for direction in [Direction::Ltr, Direction::Rtl] {
                let ctx = ctx.clone().with_direction(direction);
                let mut r = native_theme::Theme::preset(*preset).resolve(&ctx);
                if r.list.ascending_arrow_up.is_some() {
                    continue;
                }
                own += 1;
                let what = format!("{preset:?} {:?} {direction:?}", ctx.scheme);
                let widget_gap = r.layout.widget_gap.ok_or("no widget gap")?;
                for (stated, between, want) in [
                    (None, Some(widget_gap), widget_gap),
                    (Some(3.0), Some(widget_gap), 3.0),
                    (None, None, 0.0),
                ] {
                    r.list.sort_arrow_gap = stated;
                    r.layout.widget_gap = between;
                    let columns = vec![Column::titled(&r, "Name").sort(Some(Sort::Ascending))];
                    let table = Table::new(&r, columns, vec![vec![label("o")]], None, |_| ())?;
                    let mut window = Window::new(table.into(), SIZE)?;
                    let header = Layout::new(&window.node).children().next();
                    let header = header.ok_or("no header")?;
                    let section = header.bounds();
                    let title = header.children().next().ok_or("no title")?.bounds();
                    let look = table_look(&r, true)?;
                    let default = text::Renderer::default_size(&window.renderer).0;
                    let text = r.list.header_label(q(WidgetState::NONE));
                    let size = super::super::drop_down::text_size(&text).unwrap_or(default);
                    let hp = look.header_padding;
                    // The arrow's box, flush with the trailing padding, and
                    // the columns between the title and the section's line.
                    let end = section.x + section.width;
                    let (left, gap, beside) = if direction == Direction::Rtl {
                        let left = section.x + hp.right;
                        let beside = section.x + 2.0..title.x;
                        (left, title.x - left - size, beside)
                    } else {
                        let left = end - hp.right - size;
                        let beside = title.x + title.width..end - 2.0;
                        (left, left - beside.start, beside)
                    };
                    let shot = window.shot(1.0);
                    let dark: Vec<u32> = (beside.start.ceil() as u32..beside.end as u32)
                        .filter(|x| {
                            let at = |y: u32| window.pixel(&shot, 1.0, *x, y);
                            let top = (section.center_y() - size / 2.0) as u32;
                            let ground = at(top);
                            (top..top + size as u32).any(|y| at(y) != ground)
                        })
                        .collect();
                    let drawn = (dark.first().zip(dark.last()))
                        .map(|(first, last)| (first + last + 1) as f32 / 2.0);
                    if drawn.is_none_or(|x| (x - left - size / 2.0).abs() > 1.5) {
                        faults.push(format!("{what}: drawn round {drawn:?}, not in its box"));
                    }
                    // The section is a whole pixel wide, its title's and the
                    // arrow's room rounded up.
                    if !(want - 0.01..want + 1.01).contains(&gap) {
                        faults.push(format!("{what}: {gap} from the title, not {want}"));
                    }
                    if size > title.height {
                        faults.push(format!("{what}: {size} over a line of {}", title.height));
                    }
                }
            }
        }
    }
    assert!(own > 0, "every preset states a sort arrow");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

/// A centred title moves half the arrow and its gap towards the leading
/// side in a sorted column (K163, K170); the arrow stands flush with the
/// header's trailing padding.
#[test]
fn a_sorted_title_makes_room_for_the_arrow() -> TestResult {
    let r = kde();
    let look = table_look(&r, true)?;
    let arrows = look.arrows.as_ref().ok_or("no arrows")?;
    let title = |sorts: Vec<Option<Sort>>| -> Result<Rectangle, Box<dyn std::error::Error>> {
        let spec = Spec {
            widths: vec![Length::Fixed(100.0), Length::Fixed(100.0)],
            sorts,
            ..Spec::default()
        };
        let (window, _) = table_of(&r, spec)?;
        let table = Layout::new(&window.node);
        Ok(table
            .children()
            .next()
            .and_then(|header| header.children().next())
            .ok_or("no title")?
            .bounds())
    };
    let plain = title(vec![None, None])?;
    let sorted = title(vec![Some(Sort::Ascending), None])?;
    assert_eq!(
        plain.x - sorted.x,
        (arrows.ascending.size + look.arrow_gap) / 2.0
    );
    Ok(())
}

/// Below scale 1 the sort arrow keeps its logical box, drawn at s × its
/// place, not snapped (K163 below 1, K401: in a section 100 wide its ink
/// lies in the device columns of s × [83, 95) of the section, at 0.9 to
/// 0.5), and the separator after the section lies on floor(s × its column)
/// (K401: floor(s × 99) of the section; K429).
#[test]
fn the_sort_arrow_below_a_pixel_keeps_its_logical_box() -> TestResult {
    let r = kde();
    for scale in [0.9_f32, 0.8, 0.75, 0.7, 0.6, 0.5] {
        let columns = vec![
            Column::new(label("Name"))
                .width(Length::Fixed(100.0))
                .sort(Some(Sort::Ascending)),
            Column::new(label("Size")).width(Length::Fixed(100.0)),
        ];
        let rows = (0..3).map(|_| vec![label("Cell"), label("Cell")]).collect();
        let table: El<'static> = Table::new(&r, columns, rows, None, |_| ())?.into();
        let element = crate::widgets::window_scale_ruled(Some(scale), r.layout.raster_rule, table);
        let mut window = Window::new(element, SIZE)?;
        let (_, headers, _) = nodes(&window);
        let section = *headers.first().ok_or("no header")?;
        let shot = window.shot(scale);
        let s = f64::from(scale);
        let device = |logical: f32| s * f64::from(logical);
        let row = device(section.center_y()) as u32;
        let ground_at = device(section.x + 70.0) as u32;
        let ground = window
            .pixel(&shot, scale, ground_at, row)
            .ok_or("no ground")?;
        let differs = |pixel: [u8; 3]| pixel.iter().zip(ground).any(|(a, b)| a.abs_diff(b) > 8);
        let (first, end) = (
            device(section.x + 83.0).floor() as u32,
            device(section.x + 95.0).ceil() as u32,
        );
        let separator = device(section.x + section.width - 1.0).floor() as u32;
        // The section's rows above its bottom line's.
        let top = device(section.y).ceil() as u32;
        let bottom = device(section.y + section.height - 1.0).floor() as u32;
        let mut inked = false;
        for x in ground_at..separator {
            for y in top..bottom {
                let pixel = window.pixel(&shot, scale, x, y).ok_or("no pixel")?;
                if differs(pixel) {
                    inked = true;
                    assert!(
                        (first..end).contains(&x),
                        "at {scale}: ink at {x}, {y}, out of {first}..{end}"
                    );
                }
            }
        }
        assert!(inked, "at {scale}: no arrow");
        let line = window
            .pixel(&shot, scale, separator, row)
            .ok_or("no line")?;
        assert!(differs(line), "at {scale}: no separator on {separator}");
    }
    Ok(())
}

/// Below scale 1 a header scrolled with the cells keeps its lines on the
/// window's pixels (review 29, minor 4): two sections 200 wide scrolled to
/// their end (104) at 0.7 put the line after the first, on its last column
/// 201, at window 97, on floor(0.7 × 97) = 67 alone; the column beside it
/// holds the header's fill as the one two further does.
#[test]
fn a_scrolled_headers_line_below_a_pixel_lies_on_a_window_pixel() -> TestResult {
    let r = kde();
    let columns = vec![
        Column::new(label("Name")).width(Length::Fixed(200.0)),
        Column::new(label("Size")).width(Length::Fixed(200.0)),
    ];
    let rows = (0..3).map(|_| vec![label("Cell"), label("Cell")]).collect();
    let table: El<'static> = Table::new(&r, columns, rows, None, |_| ())?.into();
    let scale = 0.7_f32;
    let ruled = crate::widgets::window_scale_ruled(Some(scale), r.layout.raster_rule, table);
    let mut window = Window::new(ruled, SIZE)?;
    let (table, headers, _) = nodes(&window);
    let first = *headers.first().ok_or("no header")?;
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: -150.0, y: 0.0 },
        }),
        at(table.center()),
    );
    let scrolled = state_of::<State>(&window.tree).map(|state| state.scrolled);
    assert_eq!(scrolled, Some(104.0));
    let x = first.x + first.width - 1.0 - 104.0;
    assert_eq!(x, 97.0);
    let shot = window.shot(scale);
    let y = (scale * first.center_y()) as u32;
    let pixel = |x: u32| window.pixel(&shot, scale, x, y).unwrap_or_default();
    let off = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).map(|(a, b)| a.abs_diff(b)).max();
    let ground = pixel(70);
    assert!(off(pixel(67), ground) > Some(8), "the line on 67");
    assert!(off(pixel(68), ground) <= Some(1), "nothing of it on 68");
    Ok(())
}

/// The headers follow the cells' horizontal scroll: after the wheel moves
/// the cells left, a press where the first header stood sorts by a later
/// column.
#[test]
fn the_header_follows_the_horizontal_scroll() -> TestResult {
    let r = kde();
    let spec = Spec {
        widths: vec![Length::Fixed(200.0), Length::Fixed(200.0)],
        sorts: vec![None, None],
        ..Spec::default()
    };
    let (mut window, log) = table_of(&r, spec)?;
    let (table, headers, _) = nodes(&window);
    let first = *headers.first().ok_or("no header")?;
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: -150.0, y: 0.0 },
        }),
        at(table.center()),
    );
    // The cells scroll to their end: 400 wide in a view of 296.
    let scrolled = state_of::<State>(&window.tree).map(|state| state.scrolled);
    assert_eq!(scrolled, Some(400.0 - (table.width - 4.0)));
    // Before the scroll, the first header's; after it, the second's.
    let point = Point::new(first.x + 150.0, first.center_y());
    let _ = send(&mut window, press(), at(point));
    let _ = send(&mut window, release(), at(point));
    assert_eq!(*log.borrow(), vec![Sent::Sort(1)]);
    Ok(())
}

/// The keys as KDE's table moves its current cell, rows selected (K271,
/// K296): Home and End alone move the column and leave the row (taken,
/// nothing sent); Control with Home or End the first or the last row; Page
/// Up and Page Down by the view; with no row chosen each key chooses the
/// first.
#[test]
fn the_tables_keys_follow_qtableview() -> TestResult {
    let r = kde();
    let control = |named| {
        crate::widgets::drop_down::tests::held_key(
            keyboard::Key::Named(named),
            None,
            false,
            keyboard::Modifiers::CTRL,
        )
    };
    let key = |named| key_event(keyboard::Key::Named(named), None, false);
    let spec = || Spec {
        rows: 12,
        selected: Some(5),
        height: Length::Fill,
        ..Spec::default()
    };
    let (mut window, log) = table_of(&r, spec())?;
    window.focus(ID);
    for named in [key::Named::Home, key::Named::End] {
        assert!(send(&mut window, key(named), mouse::Cursor::Unavailable));
    }
    assert_eq!(*log.borrow(), vec![], "Home and End leave the row");
    let (mut window, log) = table_of(&r, spec())?;
    window.focus(ID);
    let _ = send(
        &mut window,
        control(key::Named::End),
        mouse::Cursor::Unavailable,
    );
    let (mut window2, log2) = table_of(&r, spec())?;
    window2.focus(ID);
    let _ = send(
        &mut window2,
        control(key::Named::Home),
        mouse::Cursor::Unavailable,
    );
    assert_eq!(*log.borrow(), vec![Sent::Row(11)], "Ctrl+End");
    assert_eq!(*log2.borrow(), vec![Sent::Row(0)], "Ctrl+Home");
    // K271: given the focus with none chosen, the first cell is current,
    // unselected; Home and Up stay on it and change nothing.
    for (named, want) in [
        (key::Named::Home, None),
        (key::Named::ArrowUp, None),
        (key::Named::ArrowDown, Some(Sent::Row(1))),
    ] {
        let (mut window, log) = table_of(
            &r,
            Spec {
                selected: None,
                ..spec()
            },
        )?;
        window.focus(ID);
        assert!(send(&mut window, key(named), mouse::Cursor::Unavailable));
        assert_eq!(
            log.borrow().first().copied(),
            want,
            "{named:?}, none chosen"
        );
    }
    let (mut window, log) = table_of(&r, spec())?;
    window.focus(ID);
    let _ = send(
        &mut window,
        key(key::Named::PageDown),
        mouse::Cursor::Unavailable,
    );
    let _ = send(
        &mut window,
        key(key::Named::PageUp),
        mouse::Cursor::Unavailable,
    );
    let sent = log.borrow().clone();
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert!(
        matches!(sent.first(), Some(Sent::Row(down)) if *down > 5),
        "{sent:?}"
    );
    Ok(())
}

/// K274 (1): in a table of 12 rows whose view is 166 high (five rows of
/// 30 whole and part of row 5), Page Down from (0, 0), which Tab made
/// current, makes (5, 0) current and chooses row 5, which is scrolled just
/// so far that it is wholly in view.
#[test]
fn page_down_reaches_the_row_partly_in_view() -> TestResult {
    let r = kde();
    let spec = |height| Spec {
        rows: 12,
        height: Length::Fixed(height),
        ..Spec::default()
    };
    let (window, _) = table_of(&r, spec(200.0))?;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let (mut window, log) = table_of(&r, spec(200.0 + 166.0 - view.height))?;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    assert!((view.height - 166.0).abs() < 0.01, "{view:?}");
    tab_in(&mut window);
    let away = mouse::Cursor::Unavailable;
    assert!(send(&mut window, plain_key(key::Named::PageDown), away));
    assert_eq!(*log.borrow(), vec![Sent::Row(5)]);
    let (_, _, rows) = nodes(&window);
    let row = *rows.get(5).and_then(|row| row.first()).ok_or("no row")?;
    let needed = row.y + row.height - (view.y + view.height);
    assert!(needed > 0.0, "row 5 partly out of view: {needed}");
    let area = window.tree.children.get(2).ok_or("no area")?;
    let offset = offset_of(area).ok_or("no scroll")?;
    assert!((offset.y - needed).abs() < 0.01, "{offset:?} for {needed}");
    Ok(())
}

/// Probe Q1, K472: a page from a table of 12 rows of 30 in a view 166
/// high scrolled 7 px, part of row 0: Page Down reaches the row a whole-row
/// scroll gives, `floor(166 / 30)` = 5 rows on (from row 0 row 5, from 1
/// row 6, from 3 row 8), and the table then scrolls the least that shows
/// it whole (14, 44, 104); Page Up from rows 1 and 3 reaches row 0,
/// scrolled to 0; Page Up on the cut top row 0 moves nothing and scrolls
/// nothing, the row left cut.
#[test]
fn a_page_from_a_table_scrolled_part_of_a_row() -> TestResult {
    let r = kde();
    let spec = |height, selected| Spec {
        rows: 12,
        height: Length::Fixed(height),
        selected: Some(selected),
        ..Spec::default()
    };
    let (window, _) = table_of(&r, spec(200.0, 0))?;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let height = 200.0 + 166.0 - view.height;
    let away = mouse::Cursor::Unavailable;
    for (from, named, to, scrolled) in [
        (0, key::Named::PageDown, Some(5), 14.0),
        (1, key::Named::PageDown, Some(6), 44.0),
        (3, key::Named::PageDown, Some(8), 104.0),
        (1, key::Named::PageUp, Some(0), 0.0),
        (3, key::Named::PageUp, Some(0), 0.0),
        (0, key::Named::PageUp, None, 7.0),
    ] {
        let what = format!("{named:?} from row {from}");
        let (mut window, log) = table_of(&r, spec(height, from))?;
        let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
        assert!((view.height - 166.0).abs() < 0.01, "{view:?}");
        let _ = send(&mut window, wheel_by(-7.0), at(view.center()));
        let _ = window.redraw_at(iced_core::time::Instant::now());
        assert_eq!(scrolled_y(&window)?, 7.0, "{what}: before");
        window.focus(ID);
        log.borrow_mut().clear();
        let _ = send(&mut window, plain_key(named), away);
        let want: Vec<Sent> = to.into_iter().map(Sent::Row).collect();
        assert_eq!(*log.borrow(), want, "{what}");
        assert_eq!(scrolled_y(&window)?, scrolled, "{what}: after");
    }
    Ok(())
}

/// Page Up with the grid shown, as read of KDE's table (not measured: the
/// `(KDE K243)` entry, item 4): the selected row's visual
/// rectangle is a row less its grid line, so from
/// row 20 of rows 30 high in a view 299 high it lands on row 10, where a
/// row with no line under it would land on row 11 (the I11 review's case).
#[test]
fn page_up_measures_from_the_row_above_its_grid_line() {
    use super::super::rows::{Keys, key_target};
    let rows: Vec<Rectangle> = (0..30)
        .map(|i| Rectangle::new(Point::new(0.0, 30.0 * i as f32), Size::new(100.0, 30.0)))
        .collect();
    let page_up = |grid| {
        key_target(
            (key::Named::PageUp, false),
            Keys::Table,
            Some(20),
            &rows,
            Some(299.0),
            grid,
        )
    };
    assert_eq!(page_up(1.0), Some(10));
    assert_eq!(page_up(0.0), Some(11));
}

/// The table of [`table_of`]'s columns under `r` in a window whose frames
/// are taken at set times.
fn followed(r: &ResolvedTheme) -> Result<Timed<'static>, Box<dyn std::error::Error>> {
    let columns = vec![Column::new(label("Name")), Column::new(label("Size"))];
    let rows = vec![vec![label("Cell"), label("Cell")]];
    let table = Table::new(r, columns, rows, None, |_| ())?
        .height(Length::Fixed(120.0))
        .id(widget::Id::new(ID));
    Ok(Timed::new(table.into(), SIZE)?)
}

/// K194 on the frame round a table: its line fades as a field's.
#[test]
fn the_frames_focus_fade_starts_from_the_hovered_line() -> TestResult {
    let r = lined(|patch, state, part| patch.list(ListRule::new().states(state).container(part)));
    let columns = vec![Column::new(label("Name"))];
    let table = Table::new(&r, columns, vec![vec![label("Cell")]], None, |_| ())?
        .height(Length::Fixed(120.0))
        .id(widget::Id::new(ID));
    assert_focus_fades_from_the_hovered_line(
        table.into(),
        SIZE,
        (0, 60),
        Point::new(20.0, 90.0),
        ID,
    )
}

/// K200: a header's hovered fill fades over 100 ms each way and starts
/// again where it turns; of the headers going off the last alone is drawn
/// so; at once under less motion.
#[test]
fn a_hovered_headers_fill_fades_and_starts_again() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let mut t = followed(&kde())?;
    let (_, headers, _) = nodes(&t.window);
    let [a, b] = headers.as_slice() else {
        return Err("two headers".into());
    };
    let (first, second) = (
        at(Point::new(a.x + 3.0, a.y + 3.0)),
        at(Point::new(b.x + 3.0, b.y + 3.0)),
    );
    let [a, b] = [a, b].map(|h| ((h.x + 3.0) as u32, (h.y + 3.0) as u32));
    let rest = t.at(0, none).px(a);
    assert_eq!(t.at(100, first).px(a), rest, "the fade's start");
    assert!(t.redraw);
    let half = t.at(150, first).px(a);
    let hovered = t.at(200, first).px(a);
    assert_ne!(hovered, rest);
    assert_between(half, rest, hovered, 0.5, "coming on");

    let _ = t.at(300, second);
    let frame = t.at(350, second);
    assert_between(frame.px(a), hovered, rest, 0.5, "the first going off");
    assert_between(frame.px(b), rest, hovered, 0.5, "the second coming on");
    let frame = t.at(360, none);
    assert_eq!(frame.px(b), hovered, "off from whole");
    assert_eq!(frame.px(a), rest, "the earlier one gone");
    assert_between(t.at(410, none).px(b), hovered, rest, 0.5, "going off");
    assert_eq!(t.at(420, second).px(b), rest, "on from none");

    for motion in [MotionPreference::None, MotionPreference::Reduced] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_motion(motion));
        let mut t = followed(&r)?;
        assert_eq!(t.at(0, none).px(a), rest);
        assert_eq!(t.at(100, first).px(a), hovered, "{motion:?}");
        assert_eq!(t.at(200, none).px(a), rest, "{motion:?}");
    }
    Ok(())
}

/// The first and the last row keep inside the frame's rounded corners: no
/// pixel whose centre lies outside the frame's inside, its line's inner
/// edge rounded by `inner_radius`, takes the selection's fill, the last
/// row selected (its foot at the frame's foot) or the first (under the
/// header, which keeps inside the top corners the same way).
#[test]
fn the_first_and_last_rows_keep_inside_the_frames_corners() -> TestResult {
    let r = kde();
    let look = table_look(&r, true)?;
    let radius = look.inner_radius;
    assert!(radius > 0.0, "kde-breeze's frame is rounded");
    let [top, right, bottom, left] = look.frame.rest().line_sides();
    let selected = fill(&r.list.highlight(q(WidgetState::SELECTED)))?;
    for row in [0, 2] {
        let spec = Spec {
            selected: Some(row),
            ..Spec::default()
        };
        let (mut window, _) = table_of(&r, spec)?;
        window.focus(ID);
        let (table, _, _) = nodes(&window);
        let inside = Rectangle {
            x: table.x + left,
            y: table.y + top,
            width: table.width - left - right,
            height: table.height - top - bottom,
        };
        let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
        let corners = [
            (inside.x + radius, inside.y + radius),
            (inside.x + inside.width - radius, inside.y + radius),
            (inside.x + radius, inside.y + inside.height - radius),
            (
                inside.x + inside.width - radius,
                inside.y + inside.height - radius,
            ),
        ];
        for (cx, cy) in corners {
            let (x0, y0) = ((cx - radius).floor(), (cy - radius).floor());
            for dy in 0..(2.0 * radius).ceil() as u32 {
                for dx in 0..(2.0 * radius).ceil() as u32 {
                    let (x, y) = (x0 + dx as f32, y0 + dy as f32);
                    let (ox, oy) = (x + 0.5 - cx, y + 0.5 - cy);
                    let outward = ox * (inside.center_x() - cx) <= 0.0
                        && oy * (inside.center_y() - cy) <= 0.0;
                    if !outward || (ox * ox + oy * oy).sqrt() <= radius + 0.5 {
                        continue;
                    }
                    let got = px(&window, &shot, x, y);
                    assert!(!near(got, selected, 2.0), "row {row}: ({x}, {y}) {got:?}");
                }
            }
        }
    }
    Ok(())
}

/// Every preset's table keeps its headers, its rows and its bars inside its
/// frame's rounded corners, the first row selected and the last, the bars
/// beside the rows and over them, its rows all shown and cut; a disabled one
/// too. Its headers' titles, "Name" and "Size", are checked against the
/// corners only where the face is static Noto Sans Regular.
#[test]
fn every_table_keeps_inside_its_frames_corners() -> TestResult {
    // iced clips a text to a rectangle alone: a title in a corner's arc box
    // keeps inside the arc by its face's ink alone, so the titles are
    // checked in the measured desktop's face, and blank in every face.
    let face = not_static_noto_sans()?;
    if let Some(reason) = &face {
        println!("skipped: the headers' titles in the frame's corners: {reason}");
    }
    for preset in Preset::ALL {
        for overlay in [false, true] {
            let mut r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
            r.scrollbar.overlay_mode = overlay;
            for (enabled, rows, selected, height, width, title) in [
                (true, 20, 0, Length::Fixed(120.0), Length::Shrink, Some(" ")),
                (
                    true,
                    20,
                    0,
                    Length::Fixed(120.0),
                    Length::Fixed(250.0),
                    Some(" "),
                ),
                (true, 2, 1, Length::Shrink, Length::Shrink, Some(" ")),
                (
                    false,
                    20,
                    0,
                    Length::Fixed(120.0),
                    Length::Fixed(250.0),
                    Some(" "),
                ),
                (false, 2, 1, Length::Shrink, Length::Shrink, Some(" ")),
                (true, 20, 0, Length::Fixed(120.0), Length::Shrink, None),
            ] {
                if title.is_none() && face.is_some() {
                    continue;
                }
                let look = table_look(&r, enabled)?;
                let spec = Spec {
                    widths: vec![width; 2],
                    rows,
                    title,
                    // iced clips a text to a rectangle alone: no text.
                    cell: " ",
                    height,
                    selected: Some(selected),
                    stripes: Some(true),
                    enabled,
                    ..Spec::default()
                };
                let (mut window, _) = table_of(&r, spec)?;
                let what = format!(
                    "{preset:?}, overlay {overlay}, enabled {enabled}, {rows} rows, {width:?}, \
                     titles {title:?}"
                );
                assert_kept_in_the_corners(&mut window, &look.frame.looks, &what)?;
            }
        }
    }
    Ok(())
}

/// A table's row is as high as a list's of the same text where the theme
/// states neither a row's height nor its padding above and below
/// (material-3).
#[test]
fn a_tables_rows_are_as_high_as_a_lists_where_no_height_is_stated() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Material3).resolve(&ThemeContext::light());
    let row = r.list.row(q(WidgetState::NONE));
    assert_eq!(row.min_size[1], None, "material-3 states a row's height");
    let rows = vec![crate::widgets::ListRow::new(label("Cell"))];
    let list = crate::widgets::List::new(&r, rows, None, |_| ())?;
    let list = Window::new(Element::from(list), SIZE)?;
    let list_row = crate::widgets::rows::content(Layout::new(&list.node))
        .and_then(|rows| rows.children().next())
        .ok_or("no row")?
        .bounds();
    let (window, _) = table_of(&r, Spec::default())?;
    let (_, _, rows) = nodes(&window);
    let cell = rows.first().and_then(|row| row.first()).ok_or("no cell")?;
    assert_eq!(cell.height, list_row.height);
    Ok(())
}

/// ios-13, light, its table's rows with no padding, so that a row is lower
/// than the two corners of 9.5 at its end need.
fn ios_without_padding() -> ResolvedTheme {
    let rule =
        ListRule::new().row(native_theme::PartPatch::new().padding(native_theme::Edges::all(0.0)));
    native_theme::Theme::preset(Preset::Ios13)
        .with_patch(native_theme::ThemePatch::new().list(rule))
        .resolve(&ThemeContext::light())
}

/// An ios-13 table's first header, 18 high under the frame's corner of 9.5,
/// is filled in a layer of its own and shows its label over the fill: the
/// label's middle rows past the corner's arc are not the fill alone.
#[test]
fn a_header_filled_in_a_layer_of_its_own_shows_its_label() -> TestResult {
    let r = ios_without_padding();
    let look = table_look(&r, true)?;
    let radius = (look.frame.looks.first())
        .map(crate::paint::Look::radius)
        .ok_or("no frame")?;
    let header = header_index(false, 0)
        .and_then(|i| look.headers.get(i))
        .ok_or("no header at rest")?;
    assert!(
        header.part.fills_alone(),
        "the header a fill alone, no corners, line or shadow of its own: {header:?}"
    );
    let (mut window, _) = table_of(&r, Spec::default())?;
    let header = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no header")?;
    // Lower than its two rounded corners need: iced draws a corner no
    // rounder than half the shorter side, so the fill is drawn in a layer
    // of its own (`row::paint_square`).
    assert!(
        header.bounds().height < 2.0 * look.inner_radius,
        "the header {:?} under corners of {}",
        header.bounds(),
        look.inner_radius
    );
    let title = header.children().next().ok_or("no label")?.bounds();
    let shot = window.shot(1.0);
    let xs = (title.x + radius).ceil() as u32..(title.x + title.width).floor() as u32;
    let middle = title.center_y().floor() as u32;
    let pixels: Vec<[u8; 3]> = (middle.saturating_sub(1)..=middle.saturating_add(1))
        .flat_map(|y| xs.clone().map(move |x| (x, y)))
        .filter_map(|(x, y)| window.pixel(&shot, 1.0, x, y))
        .collect();
    assert!(
        pixels.iter().any(|pixel| Some(pixel) != pixels.first()),
        "the fill alone in {title:?}: {:?}",
        pixels.first()
    );
    Ok(())
}

/// An ios-13 table's selected last row, its foot at the view's, the
/// frame's, shows its first cell's label over the cell's fill: whole, 19
/// high, as high as its corners of 9.5 need, and cut by the view's foot to
/// less, its fill then in a layer of its own. The label's rows the view
/// shows past the corner's arc are not the fill alone.
#[test]
fn a_cell_filled_in_a_layer_of_its_own_shows_its_label() -> TestResult {
    /// The view of the table in `window`, and the box of its last row's
    /// first cell.
    fn last_cell(window: &Window<'_>) -> Result<(Rectangle, Rectangle), &'static str> {
        let table = Layout::new(&window.node);
        let view = (table.children().last())
            .and_then(|panel| panel.children().next())
            .ok_or("no view")?;
        let cell = body(table)
            .and_then(|rows| rows.children().last())
            .and_then(|row| row.children().next())
            .ok_or("no cell")?;
        Ok((view.bounds(), cell.bounds()))
    }
    /// Asserts that the rows of the label of the last row's first cell in
    /// `window` that the view shows, past `radius` from its left, are not
    /// one colour.
    fn assert_label_shown(window: &mut Window<'_>, radius: f32, what: &str) -> TestResult {
        let (view, _) = last_cell(window)?;
        let title = body(Layout::new(&window.node))
            .and_then(|rows| rows.children().last())
            .and_then(|row| row.children().next())
            .and_then(|cell| cell.children().next())
            .ok_or("no label")?
            .bounds();
        let foot = view.y + view.height;
        assert!(title.y < foot, "{what}: the label {title:?} above {foot}");
        let shot = window.shot(1.0);
        let xs = (title.x + radius).ceil() as u32..(title.x + title.width).floor() as u32;
        let ys = title.y.ceil() as u32..(title.y + title.height).min(foot).floor() as u32;
        let pixels: Vec<[u8; 3]> = ys
            .flat_map(|y| xs.clone().map(move |x| (x, y)))
            .filter_map(|(x, y)| window.pixel(&shot, 1.0, x, y))
            .collect();
        assert!(
            pixels.iter().any(|pixel| Some(pixel) != pixels.first()),
            "{what}: the fill alone in {title:?} above {foot}: {:?}",
            pixels.first()
        );
        Ok(())
    }
    // A line of 1 at each row's foot: rows of 18 and 1.
    let mut r = ios_without_padding();
    r.list.grid_width = Some(1.0);
    let look = table_look(&r, true)?;
    let radius = look.inner_radius;
    // The table holds no focus: a selected cell, of a plain row or an
    // alternate one, in a view without it.
    for alternate in [false, true] {
        let paint = cell_index(alternate, true, 0, 1)
            .and_then(|i| look.cells.get(i))
            .ok_or("no selected cell")?;
        assert!(
            paint.look.fills_alone(),
            "the selected cell a fill alone, no corners, line or shadow of its own: {paint:?}"
        );
    }
    let spec = || Spec {
        rows: 2,
        selected: Some(1),
        ..Spec::default()
    };
    let (mut whole, _) = table_of(&r, spec())?;
    let (view, last) = last_cell(&whole)?;
    assert_eq!(
        (view.y + view.height, last.height),
        (last.y + last.height, 2.0 * radius),
        "the last row's foot at the view's, the row as high as its corners need"
    );
    assert_label_shown(&mut whole, radius, "whole")?;
    // The most whole pixels of the row under the two corners' 2 x 9.5.
    let shown = (2.0 * radius).ceil() - 1.0;
    let table = Layout::new(&whole.node).bounds();
    let (mut cut, _) = table_of(
        &r,
        Spec {
            height: Length::Fixed(table.height - (last.height - shown)),
            ..spec()
        },
    )?;
    let (view, last) = last_cell(&cut)?;
    assert_eq!(
        view.y + view.height - last.y,
        shown,
        "the last row's part shown: {last:?} in {view:?}"
    );
    assert_label_shown(&mut cut, radius, "cut")
}

/// Under every preset, light and dark, with the grid and without, whole and
/// cut by a view of a fractional height, every header, cell and grid line of
/// a table keeps its own clip on wgpu, as a list's rows do
/// (`no_row_of_a_list_is_cut_by_anothers_layer`).
#[test]
fn no_cell_of_a_table_is_cut_by_anothers_layer() -> TestResult {
    let mut faults = Vec::new();
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            for (selected, grid, height, scale) in [
                (Some(1), None, Length::Shrink, 1.0),
                (Some(0), Some(true), Length::Shrink, 1.25),
                (Some(2), Some(false), Length::Shrink, 0.75),
                (None, Some(true), Length::Shrink, 1.5),
                (Some(1), None, Length::Fixed(71.3), 1.0),
                (Some(1), Some(true), Length::Fixed(71.3), 1.25),
            ] {
                let spec = Spec {
                    selected,
                    grid,
                    height,
                    disabled_rows: vec![2],
                    ..Spec::default()
                };
                let (mut window, _) = table_of(&r, spec)?;
                let moved = window.moved_clips(scale)?;
                if !moved.is_empty() {
                    faults.push(format!(
                        "{preset:?} {:?}, {selected:?} selected, grid {grid:?}, {height:?} at \
                         {scale}: {moved:?}",
                        r.context.scheme
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

/// The same with the pointer on a corner cell of the last row in view, a few
/// pixels of it shown (`no_row_of_a_list_is_cut_by_a_hovered_rows_layer`),
/// and on one of the first.
#[test]
fn no_cell_of_a_table_is_cut_by_a_hovered_cells_layer() -> TestResult {
    let mut faults = Vec::new();
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            for (grid, shown) in [(None, 3.0), (None, 6.0), (Some(false), 4.0)] {
                let spec = |height| Spec {
                    widths: vec![Length::Fill, Length::Fill],
                    rows: 6,
                    selected: Some(1),
                    grid,
                    height,
                    ..Spec::default()
                };
                let (whole, _) = table_of(&r, spec(Length::Shrink))?;
                let (_, _, rows) = nodes(&whole);
                let third = *rows.get(2).and_then(|row| row.first()).ok_or("no cell")?;
                let (table, _, _) = nodes(&whole);
                let last = rows
                    .last()
                    .and_then(|row| row.first())
                    .ok_or("no last row")?;
                let below = table.y + table.height - last.y - last.height;
                let height = third.y + shown + below - table.y;
                let (mut window, _) = table_of(&r, spec(Length::Fixed(height)))?;
                let (_, _, rows) = nodes(&window);
                for (row, y) in [
                    (2, third.y + shown / 2.0),
                    (0, third.y - third.height * 1.5),
                ] {
                    for column in [0, 1] {
                        let cell = *(rows.get(row).and_then(|row| row.get(column)))
                            .ok_or("no such cell")?;
                        let pointer = at(Point::new(cell.center_x(), y));
                        let moved = window.moved_clips_under(1.0, pointer)?;
                        if !moved.is_empty() {
                            faults.push(format!(
                                "{preset:?} {:?}, grid {grid:?}, {shown} of the last row, the \
                                 pointer on ({row}, {column}): {moved:?}",
                                r.context.scheme
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

/// Where the frame's rounded inside touches the headers and the cells,
/// material-3 with no padding in its frame, its corners 12 round and its
/// headers red, their fills are rounded with it: the headers' at its top,
/// the last row's at its foot. The first row is square under the headers,
/// where no corner of the frame lies.
#[test]
fn headers_and_cells_are_rounded_only_at_the_frames_corners() -> TestResult {
    let frame = native_theme::PartPatch::new()
        .corners(native_theme::Corners::uniform(12.0))
        .padding(native_theme::Edges::all(0.0));
    let red = native_theme::Paint::solid(native_theme::Color::rgb(1.0, 0.0, 0.0));
    let header = native_theme::PartPatch::new().fill(red);
    let rule = ListRule::new().container(frame).header(header);
    let r = native_theme::Theme::preset(Preset::Material3)
        .with_patch(native_theme::ThemePatch::new().list(rule))
        .resolve(&ThemeContext::light());
    let highlight = r
        .list
        .highlight(q(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW));
    assert_eq!(
        crate::mapping::radius_of(&highlight),
        None,
        "its own corners"
    );
    let selected = over(
        fill(&r.list.container(q(WidgetState::UNFOCUSED_VIEW)))?,
        fill(&highlight)?,
    );
    let header = fill(&r.list.header(q(WidgetState::SELECTED)))?;
    for row in [0, 2] {
        let spec = Spec {
            selected: Some(row),
            ..Spec::default()
        };
        let (mut window, _) = table_of(&r, spec)?;
        let (table, headers, rows) = nodes(&window);
        let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
        let at = |x: f32, y: f32| px(&window, &shot, x, y);
        let (right, foot) = (table.width - 2.0, table.height - 2.0);
        for (x, y) in [(1.0, 1.0), (right, 1.0)] {
            assert!(!near(at(x, y), header, 2.0), "row {row}: header ({x}, {y})");
        }
        let top = headers.first().ok_or("no header")?;
        let (x, y) = (top.x + 12.0, top.y);
        let got = at(x, y);
        assert!(
            near(got, header, 2.0),
            "row {row}: header ({x}, {y}) {got:?}"
        );
        let cell = *rows
            .get(row)
            .and_then(|cells| cells.first())
            .ok_or("no cell")?;
        if row == 0 {
            assert!(near(at(cell.x, cell.y), selected, 2.0), "under the header");
        } else {
            assert!(near(at(cell.x, cell.y), selected, 2.0), "under a row");
            assert!(!near(at(cell.x, foot), selected, 2.0), "the foot's corner");
        }
    }
    Ok(())
}

/// Columns that fill a view of a fractional width end at its edge: no
/// column rounds past it and no horizontal bar shows (the I11 review).
/// Columns that do not take the free width keep their whole widths, but
/// where rounded past the view.
#[test]
fn columns_end_at_a_fractional_views_edge() {
    let view = 296.6;
    for (lengths, stretch_last) in [
        (vec![Length::Shrink, Length::Shrink], true),
        (vec![Length::Fill, Length::FillPortion(2)], false),
        (vec![Length::Fill, Length::FillPortion(2)], true),
    ] {
        let widths = widths(&lengths, &[40.2, 61.7], view, stretch_last);
        let total: f32 = widths.iter().sum();
        assert!((total - view).abs() < 1e-3, "{widths:?} in {view}");
    }
    assert_eq!(
        widths(
            &[Length::Shrink, Length::Shrink],
            &[40.2, 61.7],
            view,
            false
        ),
        vec![41.0, 62.0],
        "the free width left"
    );
    assert_eq!(
        widths(
            &[Length::Fixed(100.0), Length::Fixed(196.55)],
            &[0.0, 0.0],
            view,
            false
        ),
        vec![100.0, 196.6],
        "an edge rounded past the view ends at it"
    );
    for stretch_last in [false, true] {
        let wide = widths(
            &[Length::Fixed(200.0), Length::Fixed(200.0)],
            &[0.0, 0.0],
            view,
            stretch_last,
        );
        assert_eq!(
            wide,
            vec![200.0, 200.0],
            "columns past the view keep theirs"
        );
    }
}

/// A table in a frame of a fractional width shows no horizontal bar: its
/// columns fill the view and stop at its edge.
#[test]
fn a_fractional_table_shows_no_horizontal_bar() -> TestResult {
    let r = kde();
    let log: Log = Rc::default();
    let select = Rc::clone(&log);
    let columns = vec![Column::new(label("Name")), Column::new(label("Size"))];
    let rows = (0..3).map(|_| vec![label("Cell"), label("Cell")]).collect();
    let table = Table::new(&r, columns, rows, None, move |i| {
        select.borrow_mut().push(Sent::Row(i));
    })?
    .height(Length::Fill);
    let element: El<'static> = iced_widget::container(Element::from(table))
        .width(300.6)
        .into();
    let mut window = Window::new(element, SIZE)?;
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    let table = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no table")?;
    let last = body(table)
        .and_then(|rows| rows.children().last())
        .and_then(|row| row.children().last())
        .map(|cell| cell.bounds())
        .ok_or("no cell")?;
    let view = view_of(table).ok_or("no view")?;
    assert!(
        last.x + last.width <= view.x + view.width + 1e-3,
        "{last:?} past {view:?}"
    );
    // Below the last row, where a horizontal bar would stand, the frame's
    // own fill.
    let inside = fill(&r.list.container(q(WidgetState::NONE)))?;
    let under = last.y + last.height + 4.0;
    assert!(under < view.y + view.height, "room under the rows");
    assert!(near(
        px(&window, &shot, view.center_x(), view.y + view.height - 2.0),
        inside,
        2.0
    ));
    Ok(())
}

/// A table of kde-breeze from right to left, 400 wide in a narrower view.
fn wide_rtl() -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let spec = Spec {
        widths: vec![Length::Fixed(200.0), Length::Fixed(200.0)],
        ..Spec::default()
    };
    let (mut window, _) = table_of(&r, spec)?;
    let _ = window.redraw_at(iced_core::time::Instant::now());
    Ok(window)
}

/// The cells' horizontal scroll in a table's `window`, from the left.
fn scrolled(window: &Window<'_>) -> Option<f32> {
    state_of::<State>(&window.tree).map(|state| state.scrolled)
}

/// From right to left a wide table's horizontal bar answers as it is
/// drawn: a press on its handle leaves the scroll, the handle dragged to
/// the left end shows the last column, to the right end the first again,
/// and the wheel over the bar moves the cells as over them.
#[test]
fn a_wide_tables_bar_from_right_to_left_moves_as_drawn() -> TestResult {
    let mut window = wide_rtl()?;
    let (table, _, _) = nodes(&window);
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let end = 400.0 - view.width;
    assert_eq!(scrolled(&window), Some(end), "opens at the right end");
    // The groove lies between the view and the frame; the handle at its
    // right end.
    let y = (view.y + view.height + table.y + table.height) / 2.0;
    let handle = Point::new(view.x + view.width - 10.0, y);
    let _ = send(&mut window, press(), at(handle));
    assert_eq!(scrolled(&window), Some(end), "pressed");
    let left = Point::new(view.x - 100.0, y);
    let moved = |position| Event::Mouse(mouse::Event::CursorMoved { position });
    let _ = send(&mut window, moved(left), at(left));
    assert_eq!(scrolled(&window), Some(0.0), "dragged to the left end");
    let right = Point::new(view.x + view.width + 100.0, y);
    let _ = send(&mut window, moved(right), at(right));
    assert_eq!(scrolled(&window), Some(end), "and to the right end");

    let wheel = |x| {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x, y: 0.0 },
        })
    };
    let over = |point| -> Result<Vec<Option<f32>>, Box<dyn std::error::Error>> {
        let mut window = wide_rtl()?;
        Ok([40.0, -15.0]
            .into_iter()
            .map(|x| {
                let _ = send(&mut window, wheel(x), at(point));
                scrolled(&window)
            })
            .collect())
    };
    let cells = over(view.center())?;
    assert_eq!(cells, vec![Some(end - 40.0), Some(end - 25.0)]);
    assert_eq!(over(Point::new(view.center_x(), y))?, cells);
    Ok(())
}

/// From right to left a table wider than its view opens on its first
/// column, at the right end, its header over it.
#[test]
fn a_wide_table_from_right_to_left_opens_on_its_first_column() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let spec = Spec {
        widths: vec![Length::Fixed(200.0), Length::Fixed(200.0)],
        sorts: vec![Some(Sort::Ascending), None],
        ..Spec::default()
    };
    let (mut window, log) = table_of(&r, spec)?;
    let _ = window.redraw_at(iced_core::time::Instant::now());
    let (table, headers, rows) = nodes(&window);
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let scrolled = state_of::<State>(&window.tree)
        .map(|state| state.scrolled)
        .ok_or("no state")?;
    let first = rows.first().and_then(|row| row.first()).ok_or("no cell")?;
    let shown_first = first.x - scrolled;
    assert!(
        (shown_first + first.width - (view.x + view.width)).abs() < 1e-3,
        "the first column's right edge {} at the view's {}",
        shown_first + first.width,
        view.x + view.width
    );
    let header = headers.first().ok_or("no header")?;
    assert_eq!(header.x, first.x, "the header over its column");
    // A click on the right end sorts by the first column.
    let point = Point::new(view.x + view.width - 20.0, header.center_y());
    let _ = send(&mut window, press(), at(point));
    let _ = send(&mut window, release(), at(point));
    assert_eq!(*log.borrow(), vec![Sent::Sort(0)]);
    // The sort arrow stands at the header's leading padding from right to
    // left: inside the shown part of the first header.
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    let text = crate::to_color(r.list.header_label(q(WidgetState::NONE)).color);
    let shown = Rectangle {
        x: header.x - scrolled,
        ..*header
    };
    let found = (shown.x as u32..(shown.x + shown.width) as u32)
        .any(|x| near(px(&window, &shot, x as f32, shown.center_y()), text, 40.0));
    assert!(found, "the header's title and arrow shown at {shown:?}");
    assert!(table.width < 400.0, "wider than its view");
    Ok(())
}

/// A press on a table's header with any mouse button gives the table the
/// focus, at the press, on a section that sorts and on one that does not
/// (measured on Breeze, Qt 6.12.1: the view's own `StrongFocus` through its
/// header's `NoFocus`); it sends nothing and chooses nothing, and, as in
/// KDE's table choosing rows, makes no cell current, the left button's too
/// (K274 (3)): Down then makes (0, 0) current and chooses row 0, or moves
/// from the chosen row 1 to (2, 0).
#[test]
fn a_press_on_the_header_gives_the_table_the_focus() -> TestResult {
    let r = kde();
    let buttons = [
        mouse::Button::Left,
        mouse::Button::Right,
        mouse::Button::Middle,
    ];
    for button in buttons {
        for (selected, next) in [(None, 0), (Some(1), 2)] {
            let next = vec![Sent::Row(next)];
            for section in [0, 1] {
                let spec = Spec {
                    sorts: vec![Some(Sort::Ascending), None],
                    rows: 4,
                    selected,
                    ..Spec::default()
                };
                let (mut window, log) = table_of(&r, spec)?;
                let (_, headers, _) = nodes(&window);
                let header = headers.get(section).ok_or("no header")?.center();
                let pressed = Event::Mouse(mouse::Event::ButtonPressed(button));
                let _ = send(&mut window, pressed, at(header));
                let what = format!("{button:?}, section {section}, {selected:?}");
                assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{what}");
                assert!(log.borrow().is_empty(), "{what}");
                let down = keyboard::Key::Named(key::Named::ArrowDown);
                let _ = send(&mut window, key_event(down, None, false), at(header));
                assert_eq!(*log.borrow(), next, "{what}");
                assert_eq!(column_of(&window), Some(0), "{what}");
            }
        }
    }
    Ok(())
}

/// The header's press with any button takes the focus from a field of
/// iced's, which only a left press elsewhere takes it from, in a window that
/// [`crate::window_scale`] wraps: one widget holds it, and a right press
/// that gives it to none leaves it where it is.
#[test]
fn a_press_on_the_header_leaves_one_widget_focused() -> TestResult {
    const FIELD: &str = "field";
    let r = kde();
    for button in [
        mouse::Button::Left,
        mouse::Button::Right,
        mouse::Button::Middle,
    ] {
        let table = Table::new(
            &r,
            vec![Column::new(label("Name"))],
            vec![vec![label("Cell")]],
            None,
            |_| (),
        )?
        .id(widget::Id::new(ID));
        let field = iced_widget::text_input("", "").id(FIELD).on_input(|_| ());
        let page = iced_widget::column![field, table];
        let mut window = Window::new(crate::window_scale(Some(1.0), page), SIZE)?;
        let header = Layout::new(&window.node)
            .children()
            .last()
            .and_then(|table| table.children().next())
            .ok_or("no header")?
            .bounds()
            .center();
        let pressed = Event::Mouse(mouse::Event::ButtonPressed(button));
        window.focus(FIELD);
        if button != mouse::Button::Left {
            let below = Point::new(header.x, SIZE.height - 1.0);
            let _ = send(&mut window, pressed.clone(), at(below));
            assert_eq!(window.focused(), Some(widget::Id::new(FIELD)), "{button:?}");
        }
        let _ = send(&mut window, pressed, at(header));
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{button:?}");
        let mut held = focusable::is_focused(widget::Id::new(FIELD));
        window.operate(&mut widget::operation::black_box(&mut held));
        let widget::operation::Outcome::Some(held) = held.finish() else {
            return Err("no field".into());
        };
        assert!(!held, "{button:?}: the field kept it");
    }
    Ok(())
}

/// A press on the table's scroll bar gives the table the focus, as a press
/// on a cell does (K212): after the press and a release with the pointer
/// off the bar, the table holds the focus and the handle is drawn as in a
/// table that held it before; nothing is chosen.
#[test]
fn a_press_on_the_bar_gives_the_table_the_focus() -> TestResult {
    let r = kde();
    let mut shots = Vec::new();
    for focused_before in [false, true] {
        let spec = Spec {
            rows: 20,
            height: Length::Fill,
            ..Spec::default()
        };
        let (mut window, log) = table_of(&r, spec)?;
        if focused_before {
            window.focus(ID);
        }
        // The scroll area, its bars beside the cells' view.
        let view = Layout::new(&window.node)
            .children()
            .last()
            .ok_or("no area")?
            .bounds();
        let bar = Point::new(view.x + view.width - 4.0, view.center_y());
        let off = Point::new(view.x + 20.0, view.center_y());
        let moved = |position| Event::Mouse(mouse::Event::CursorMoved { position });
        let _ = send(&mut window, moved(bar), at(bar));
        assert!(
            send(&mut window, press(), at(bar)),
            "the bar takes the press"
        );
        let _ = send(&mut window, moved(off), at(off));
        let _ = send(&mut window, release(), at(off));
        assert_eq!(window.focused(), Some(widget::Id::new(ID)));
        assert!(log.borrow().is_empty(), "nothing chosen");
        let shot = shot_at(&mut window, at(off));
        shots.push(px(&window, &shot, bar.x, bar.y));
    }
    assert_eq!(shots.first(), shots.get(1), "the focused view's handle");
    Ok(())
}

/// A press on a cell chooses its row and gives the table the focus, the
/// press alone, before its release, as KDE's (kde-more.md K300); then the
/// keys move the selection as a list's.
#[test]
fn a_press_selects_and_keys_move() -> TestResult {
    let r = kde();
    let (mut window, log) = table_of(&r, Spec::default())?;
    let (_, _, rows) = nodes(&window);
    let cell = *rows.get(1).and_then(|row| row.get(1)).ok_or("no cell")?;
    let (captured, published) = send_told(&mut window, press(), at(cell.center()));
    assert!(captured);
    assert_eq!(published, 1);
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    assert_eq!(*log.borrow(), vec![Sent::Row(1)]);
    let key = |named| key_event(keyboard::Key::Named(named), None, true);
    let spec = Spec {
        selected: Some(1),
        ..Spec::default()
    };
    let (mut window, log) = table_of(&r, spec)?;
    window.focus(ID);
    for named in [
        key::Named::ArrowDown,
        key::Named::ArrowUp,
        key::Named::ArrowUp,
    ] {
        assert!(send(&mut window, key(named), mouse::Cursor::Unavailable));
    }
    assert_eq!(
        *log.borrow(),
        vec![Sent::Row(2), Sent::Row(0), Sent::Row(0)]
    );
    Ok(())
}

/// K248: a title of the crate's own stands in `SELECTED`'s font while its
/// column holds a selected cell, and no column is wider then: the width is
/// the larger font's in both.
#[test]
fn a_title_takes_the_selected_font_and_its_column_keeps_its_width() -> TestResult {
    let large = ListRule::new()
        .states(WidgetState::SELECTED)
        .header_label(native_theme::TextPatch::new().size_px(20.0));
    let plain = kde();
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(native_theme::ThemePatch::new().list(large))
        .resolve(&ThemeContext::light());
    let table = |r: &ResolvedTheme, selected| {
        let columns = vec![Column::titled(r, "ooooooo"), Column::titled(r, "oo")];
        let rows = vec![vec![label("o"), label("o")]];
        Table::new(r, columns, rows, selected, |_| ())
            .map(|table| Window::new(table.into(), SIZE))?
            .map_err(Into::<Box<dyn std::error::Error>>::into)
    };
    let shown = |window: &Window<'_>| -> Option<(f32, Rectangle)> {
        let header = Layout::new(&window.node).children().next()?;
        let line = header.children().next()?.children().next()?;
        Some((header.bounds().width, line.bounds()))
    };
    let of = |r, selected| -> Result<(f32, Rectangle), Box<dyn std::error::Error>> {
        Ok(shown(&table(r, selected)?).ok_or("no title")?)
    };
    let (small, rest, chosen) = (of(&plain, None)?, of(&r, None)?, of(&r, Some(0))?);
    assert_eq!(rest.0, chosen.0, "the column moves");
    assert!(rest.0 > small.0, "{} is not over {}", rest.0, small.0);
    assert_eq!(rest.1.width, small.1.width, "unselected");
    assert!(chosen.1.width > rest.1.width, "selected");
    assert!((rest.1.center_x() - chosen.1.center_x()).abs() < 0.01);
    Ok(())
}

/// Why the bold copy of `r`'s header font is not drawn here in a static
/// Noto Sans Bold face, the face K1117 read; `None` where it is. The line
/// is as high as the text's size: only the face is read.
fn not_static_noto_sans_bold(
    r: &ResolvedTheme,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    use iced_widget::graphics::text as graphics;
    use iced_widget::graphics::text::cosmic_text::skrifa::string::StringId;
    use iced_widget::graphics::text::cosmic_text::skrifa::{FontRef, MetadataProvider as _};
    let style = r.list.header_label(q(WidgetState::NONE));
    let size = crate::widgets::drop_down::text_size(&style).ok_or("no header label size")?;
    let font = Font {
        weight: iced_core::font::Weight::Bold,
        ..crate::font(&style)?
    };
    let paragraph = <graphics::Paragraph as text::Paragraph>::with_text(
        crate::widgets::drop_down::line_text("Name", size, size, font),
    );
    let id = paragraph
        .buffer()
        .layout_runs()
        .find_map(|run| run.glyphs.first().map(|glyph| glyph.font_id))
        .ok_or("no glyph")?;
    let mut system = graphics::font_system()
        .write()
        .map_err(|_| "no font system")?;
    let system = system.raw();
    let (index, weight) = {
        let info = system.db().face(id).ok_or("no face")?;
        (info.index, info.weight)
    };
    let face_font = system.get_font(id, weight).ok_or("no font")?;
    let face = FontRef::from_index(face_font.data(), index).map_err(|error| format!("{error}"))?;
    let named = |id| {
        face.localized_strings(id)
            .english_or_first()
            .map(|name| name.to_string())
    };
    let family = named(StringId::FAMILY_NAME);
    let subfamily = named(StringId::SUBFAMILY_NAME);
    let axes = face.axes().len();
    let fits = family.as_deref() == Some("Noto Sans") && subfamily.as_deref() == Some("Bold");
    Ok((!fits || axes > 0).then(|| {
        format!("the face is {family:?} {subfamily:?} with {axes} axes, not static Noto Sans Bold")
    }))
}

/// K1117 (its readings of K1085's labels): under kde-breeze's
/// `QHeaderView` (`AliasedClipped`) a column sized to its title is 12 +
/// Wb wide, Wb the title's width in bold Noto Sans 10 pt, though it is
/// drawn regular: "Name" 51, "Size in bytes" 92, "Modified date" 103;
/// while a column is sorted every column is 14 wider, the sorted one and
/// the others alike. Skipped where the bold face is not static Noto Sans
/// Bold.
#[test]
fn a_column_sized_to_its_title_takes_k1117s_hint() -> TestResult {
    let r = crate::widgets::drop_down::tests::kde_at_points(10.0);
    if let Some(reason) = not_static_noto_sans_bold(&r)? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let widths = |sorts: [Option<Sort>; 3]| -> Result<Vec<f32>, Box<dyn std::error::Error>> {
        let columns = ["Name", "Size in bytes", "Modified date"]
            .into_iter()
            .zip(sorts)
            .map(|(title, sort)| Column::titled(&r, title).sort(sort))
            .collect();
        let rows = vec![vec![label("o"), label("o"), label("o")]];
        let table = Table::new(&r, columns, rows, None, |_| ())?;
        let window = Window::new(table.into(), Size::new(400.0, 200.0))?;
        let (_, headers, _) = nodes(&window);
        Ok(headers.iter().map(|header| header.width).collect())
    };
    assert_eq!(widths([None; 3])?, vec![51.0, 92.0, 103.0]);
    assert_eq!(
        widths([None, Some(Sort::Descending), None])?,
        vec![65.0, 106.0, 117.0],
        "the sort indicator's room on every column"
    );
    Ok(())
}

/// Whatever the face: under `QHeaderView` (`list.header_line_placement`
/// `AliasedClipped`) a column sized to its title is the header's padding
/// and the ceiling of the title's advance in the bold copy of its font
/// (K1117), here a title drawn regular in both its looks, so that the bold
/// width shows: without the hint (`Title::qt_hint` false) the column takes
/// the regular width, narrower. Skipped where the core reads no advance in
/// kde-breeze's bold face.
#[test]
fn a_titled_columns_hint_is_its_padding_and_its_bold_advance() -> TestResult {
    let r = kde();
    let title = "Modified date";
    let padding = table_look(&r, true)?.header_padding;
    let style = r.list.header_label(table_query(WidgetState::NONE, false));
    let line = crate::widgets::TextLine::new(&r, &style, title);
    let width = |qt_hint: bool| -> Result<(f32, Option<f32>), Box<dyn std::error::Error>> {
        let header = Title {
            line: line.clone(),
            other: line.clone(),
            align: r.list.header_align,
            rtl: false,
            qt_hint,
        };
        let columns = vec![Column::new(Element::new(header))];
        let rows = vec![vec![label("o")]];
        let table = Table::new(&r, columns, rows, None, |_| ())?;
        let window = Window::new(table.into(), Size::new(400.0, 200.0))?;
        let (_, headers, _) = nodes(&window);
        let width = headers
            .first()
            .map(|header| header.width)
            .ok_or("no header")?;
        Ok((width, line.bold_advance_width(&window.renderer)))
    };
    let (hinted, bold) = width(true)?;
    let Some(bold) = bold else {
        println!("skipped: no advance read in kde-breeze's bold face");
        return Ok(());
    };
    assert_eq!(hinted, padding.x() + bold, "the hint");
    let (regular, _) = width(false)?;
    assert!(
        regular < hinted,
        "without the hint {regular}, with it {hinted}"
    );
    Ok(())
}

/// A sortable `QHeaderView` shows its sort indicator before any sort
/// (measured for the Q56 rows: `setSortingEnabled(true)` shows it, on
/// section 0), and keeps its room in every section's hint (K1117): under
/// kde-breeze a table that sorts ([`Table::on_sort`]), no column sorted
/// yet, has every column sized to its title the indicator's room wider
/// than one that does not sort.
#[test]
fn a_sortable_tables_titled_columns_keep_the_indicators_room() -> TestResult {
    let r = kde();
    let look = table_look(&r, true)?;
    let arrows = look.arrows.as_ref().ok_or("no arrows")?;
    let room = arrows.ascending.size + look.arrow_gap;
    let widths = |sortable: bool| -> Result<Vec<f32>, Box<dyn std::error::Error>> {
        let columns = ["Name", "Size in bytes"]
            .into_iter()
            .map(|title| Column::titled(&r, title))
            .collect();
        let rows = vec![vec![label("o"), label("o")]];
        let table = Table::new(&r, columns, rows, None, |_| ())?;
        let table = if sortable {
            table.on_sort(|_| ())
        } else {
            table
        };
        let window = Window::new(table.into(), Size::new(400.0, 200.0))?;
        let (_, headers, _) = nodes(&window);
        Ok(headers.iter().map(|header| header.width).collect())
    };
    let plain = widths(false)?;
    let want: Vec<f32> = plain.iter().map(|width| width + room).collect();
    assert_eq!(widths(true)?, want);
    Ok(())
}

/// Under kde-breeze's `QHeaderView` a sort keeps the indicator's room in
/// every column sized to its title (K1117); where the theme does not lay
/// its header so (`list.header_line_placement` unstated, kde-breeze's
/// other data kept), a sort in a table that does not sort itself (no
/// [`Table::on_sort`]) widens its own column alone.
#[test]
fn the_sort_indicators_room_is_on_every_column_under_qheaderview_alone() -> TestResult {
    let mut r = kde();
    let look = table_look(&r, true)?;
    let arrows = look.arrows.as_ref().ok_or("no arrows")?;
    let room = arrows.ascending.size + look.arrow_gap;
    let widths = |r: &ResolvedTheme,
                  sorts: [Option<Sort>; 2]|
     -> Result<Vec<f32>, Box<dyn std::error::Error>> {
        let columns = ["Name", "Size in bytes"]
            .into_iter()
            .zip(sorts)
            .map(|(title, sort)| Column::titled(r, title).sort(sort))
            .collect();
        let rows = vec![vec![label("o"), label("o")]];
        let table = Table::new(r, columns, rows, None, |_| ())?;
        let window = Window::new(table.into(), Size::new(400.0, 200.0))?;
        let (_, headers, _) = nodes(&window);
        Ok(headers.iter().map(|header| header.width).collect())
    };
    let sorted = widths(&r, [Some(Sort::Ascending), None])?;
    let plain = widths(&r, [None, None])?;
    assert_eq!(
        sorted.get(1).copied(),
        plain.get(1).map(|width| width + room),
        "under QHeaderView the unsorted column keeps the indicator's room"
    );
    r.list.header_line_placement = None;
    let sorted = widths(&r, [Some(Sort::Ascending), None])?;
    let plain = widths(&r, [None, None])?;
    assert_eq!(sorted.get(1), plain.get(1), "the unsorted column widened");
    assert_eq!(
        sorted.first().copied(),
        plain.first().map(|width| width + room),
        "the sorted column"
    );
    Ok(())
}

/// Under every preset, light and dark, a click that sorts a table
/// ([`Table::on_sort`]) moves no column: each is as wide with no column
/// sorted as with either one sorted, either way, whether it is sized to its
/// title or shares the width left free.
#[test]
fn a_sort_moves_no_column_under_every_preset() -> TestResult {
    let mut faults = Vec::new();
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&ctx);
            for lengths in [
                [Length::Shrink, Length::Shrink],
                [Length::Fill, Length::Shrink],
                [Length::Fill, Length::Fill],
            ] {
                let widths =
                    |sorts: [Option<Sort>; 2]| -> Result<Vec<f32>, Box<dyn std::error::Error>> {
                        let columns = ["Name", "Size in bytes"]
                            .into_iter()
                            .zip(lengths)
                            .zip(sorts)
                            .map(|((title, width), sort)| {
                                Column::titled(&r, title).width(width).sort(sort)
                            })
                            .collect();
                        let rows = vec![vec![label("o"), label("o")]];
                        let table = Table::new(&r, columns, rows, None, |_| ())?.on_sort(|_| ());
                        let window = Window::new(table.into(), Size::new(400.0, 200.0))?;
                        let (_, headers, _) = nodes(&window);
                        Ok(headers.iter().map(|header| header.width).collect())
                    };
                let plain = widths([None, None])?;
                assert_eq!(plain.len(), 2);
                for sorts in [
                    [Some(Sort::Ascending), None],
                    [Some(Sort::Descending), None],
                    [None, Some(Sort::Ascending)],
                    [None, Some(Sort::Descending)],
                ] {
                    let sorted = widths(sorts)?;
                    if sorted != plain {
                        faults.push(format!(
                            "{preset:?} {:?} {lengths:?} {sorts:?}: {sorted:?}, unsorted {plain:?}",
                            ctx.scheme
                        ));
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

/// Review 57's MINOR 3: `Column::titled` reads K1117's hint under
/// `QHeaderView` alone. kde-breeze with the selected title in the resting
/// title's weight, so that both looks are regular and the bold width
/// shows: under `QHeaderView` the column is the padding and the bold
/// advance's ceiling; with `list.header_line_placement` unstated it is the
/// padding and the title's own regular width (within the pixel the laid
/// title rounds it up to), narrower. Skipped where the
/// core reads no advance in kde-breeze's bold face.
#[test]
fn a_titled_column_takes_the_hint_under_qheaderview_alone() -> TestResult {
    let title = "Modified date";
    let rest = kde()
        .list
        .header_label(table_query(WidgetState::NONE, false))
        .weight;
    let regular = ListRule::new()
        .states(WidgetState::SELECTED)
        .header_label(native_theme::TextPatch::new().weight(rest));
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(native_theme::ThemePatch::new().list(regular))
        .resolve(&ThemeContext::light());
    let padding = table_look(&r, true)?.header_padding;
    let style = r.list.header_label(table_query(WidgetState::NONE, false));
    let line = crate::widgets::TextLine::new(&r, &style, title);
    let width = |r: &ResolvedTheme| -> Result<f32, Box<dyn std::error::Error>> {
        let columns = vec![Column::titled(r, title)];
        let rows = vec![vec![label("o")]];
        let table = Table::new(r, columns, rows, None, |_| ())?;
        let window = Window::new(table.into(), Size::new(400.0, 200.0))?;
        let (_, headers, _) = nodes(&window);
        Ok(headers
            .first()
            .map(|header| header.width)
            .ok_or("no header")?)
    };
    let renderer = crate::widgets::text_field::tests::renderer()?;
    let Some(bold) = line.bold_advance_width(&renderer) else {
        println!("skipped: no advance read in kde-breeze's bold face");
        return Ok(());
    };
    let own = line.whole_size(&renderer).width;
    let hinted = width(&r)?;
    assert_eq!(hinted, padding.x() + bold, "under QHeaderView");
    r.list.header_line_placement = None;
    let unstated = width(&r)?;
    assert!(
        unstated < hinted && (unstated - padding.x() - own).abs() < 1.0,
        "unstated {unstated}: not the padding {} and the regular width {own}, under {hinted}",
        padding.x()
    );
    Ok(())
}

/// Core 78 (K1117, K1146): a column sized to a short title is as wide as
/// `list.header_min_section_size` where its hint is narrower, under
/// kde-breeze; with the size unstated it is its hint, narrower.
#[test]
fn a_short_titles_column_is_the_least_section_size_wide() -> TestResult {
    let mut r = kde();
    let least = r
        .list
        .header_min_section_size
        .ok_or("kde-breeze states no least section size")?;
    let width = |r: &ResolvedTheme| -> Result<f32, Box<dyn std::error::Error>> {
        let columns = vec![Column::titled(r, "a"), Column::titled(r, "Modified date")];
        let rows = vec![vec![label("o"), label("o")]];
        let table = Table::new(r, columns, rows, None, |_| ())?;
        let window = Window::new(table.into(), Size::new(400.0, 200.0))?;
        let (_, headers, _) = nodes(&window);
        Ok(headers
            .first()
            .map(|header| header.width)
            .ok_or("no header")?)
    };
    assert_eq!(width(&r)?, least, "the short title's column");
    r.list.header_min_section_size = None;
    let hint = width(&r)?;
    assert!(hint < least, "the hint {hint}, not under {least}");
    Ok(())
}

/// From right to left the columns are mirrored: the first column on the
/// right, its grid line on its left.
#[test]
fn the_columns_from_right_to_left_are_mirrored() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let (mut window, _) = table_of(&r, Spec::default())?;
    let (table, headers, rows) = nodes(&window);
    let (Some(first), Some(second)) = (headers.first(), headers.get(1)) else {
        return Err("no headers".into());
    };
    assert!(first.x > second.x);
    assert_eq!(first.x + first.width, table.x + table.width - 2.0);
    let cell = rows.first().and_then(|row| row.first()).ok_or("no cell")?;
    let grid = crate::to_color(r.list.grid_color);
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    assert!(near(px(&window, &shot, cell.x, cell.center_y()), grid, 2.0));
    Ok(())
}

/// K256, both ways, in a view taller than the rows, striped, a row
/// selected: each row's fill, stripe and highlight end in its cells, inside
/// the grid; the grid's vertical line stands on each column's right edge
/// left to right and on its left edge right to left, none on the other;
/// the horizontal lines span the columns; below the last row the view is
/// the frame's fill, no stripe and no line. The first column stands at the
/// view's near edge, at its right right to left. As a `QTableView`'s, the
/// columns end before the view does: beside the last one each row is the
/// frame's fill, and the headers' row is `list.header_rest`, the resting
/// header's fill over K227's paler line (#e6e6e6), however the sections
/// over the selected row are drawn, the last section keeping its
/// trailing separator. Where the last column takes the rest, its far edge
/// is the view's and no separator follows it.
#[test]
fn rows_and_grid_end_at_the_columns_both_ways() -> TestResult {
    const REST_LINE: Color = Color::from_rgb8(0xe6, 0xe6, 0xe6);
    for (direction, stretch_last) in [
        (Direction::Ltr, false),
        (Direction::Rtl, false),
        (Direction::Ltr, true),
        (Direction::Rtl, true),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        let spec = Spec {
            widths: vec![Length::Shrink; 3],
            sorts: vec![None; 3],
            selected: Some(1),
            stripes: Some(true),
            height: Length::Fixed(190.0),
            stretch_last,
            ..Spec::default()
        };
        let (mut window, _) = table_of(&r, spec)?;
        window.focus(ID);
        let (table, headers, rows) = nodes(&window);
        let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
        let grid = crate::to_color(r.list.grid_color);
        let inside = fill(&r.list.container(q(WidgetState::NONE)))?;
        let stripe = fill(&r.list.row(table_query(WidgetState::NONE, true)))?;
        let selected = fill(&r.list.highlight(q(WidgetState::SELECTED)))?;
        let rest_fill = fill(&r.list.header_rest(q(WidgetState::NONE)))?;
        assert_eq!(rest_fill, fill(&r.list.header(q(WidgetState::NONE)))?);
        // The line after the last section is the rest's own, over its fill
        // (K458; K454).
        let section_line = over(
            rest_fill,
            fill(&r.list.header_separator(q(WidgetState::NONE)))?,
        );
        let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
        let rtl = direction == Direction::Rtl;
        let what = |at: &str| format!("{direction:?}, stretched {stretch_last}: {at}");
        let last = headers.last().ok_or("no headers")?;
        let (trailing, rest) = if rtl {
            (last.x, Some((view.x, last.x)))
        } else {
            // The rest's own line on its first column (K458).
            (
                last.x + last.width,
                Some((last.x + last.width, view.x + view.width)),
            )
        };
        let rest = rest.filter(|_| !stretch_last);
        let middle = last.center_y();
        let foot = last.y + last.height - 1.0;
        assert_eq!(
            near(px(&window, &shot, trailing, middle), section_line, 2.0),
            !stretch_last,
            "{}",
            what("the last section's trailing separator")
        );
        match rest {
            Some((from, to)) => {
                assert!(to - from > 20.0, "{}", what("a rest"));
                let x = (from + to) / 2.0;
                assert!(
                    near(px(&window, &shot, x, middle), rest_fill, 2.0),
                    "{}",
                    what("the rest's fill")
                );
                assert!(
                    near(px(&window, &shot, x, foot), REST_LINE, 2.0),
                    "{}",
                    what("the rest's line")
                );
            }
            None => assert_eq!(
                if rtl { last.x } else { last.x + last.width },
                if rtl { view.x } else { view.x + view.width },
                "{}",
                what("the last section ends at the view")
            ),
        }
        for (i, row) in rows.iter().enumerate() {
            let own = match i {
                1 => selected,
                _ if i % 2 == 1 => stripe,
                _ => inside,
            };
            for (c, cell) in row.iter().enumerate() {
                let (line, open) = if rtl {
                    (cell.x, cell.x + cell.width - 1.0)
                } else {
                    (cell.x + cell.width - 1.0, cell.x)
                };
                let y = cell.center_y();
                let at = what(&format!("row {i}, column {c}"));
                assert!(near(px(&window, &shot, line, y), grid, 2.0), "{at}: line");
                assert!(near(px(&window, &shot, open, y), own, 2.0), "{at}: no line");
                let foot = cell.y + cell.height - 1.0;
                for x in [cell.x, cell.center_x(), cell.x + cell.width - 1.0] {
                    assert!(
                        near(px(&window, &shot, x, foot), grid, 2.0),
                        "{at}: foot {x}"
                    );
                }
            }
            let (Some(first), Some(last)) = (row.first(), row.last()) else {
                return Err("no cells".into());
            };
            let (near_end, far_end) = if rtl {
                (first.x + first.width, last.x)
            } else {
                (first.x, last.x + last.width)
            };
            let (from, to) = (near_end.min(far_end), near_end.max(far_end));
            let near_edge = if rtl { view.x + view.width } else { view.x };
            assert_eq!(near_end, near_edge, "{}", what("the first column"));
            match rest {
                None => assert_eq!(
                    (from, to),
                    (view.x, view.x + view.width),
                    "{}",
                    what("the row")
                ),
                Some((rest_from, rest_to)) => {
                    assert_eq!(
                        if rtl { from } else { to },
                        if rtl { rest_to } else { rest_from },
                        "{}",
                        what("the row ends where the header's rest starts")
                    );
                    let x = (rest_from + rest_to) / 2.0;
                    let y = first.center_y();
                    assert!(
                        near(px(&window, &shot, x, y), inside, 2.0),
                        "{}",
                        what(&format!("row {i} beside the last column"))
                    );
                }
            }
        }
        let last = rows.last().and_then(|row| row.first()).ok_or("no rows")?;
        let below = last.y + last.height + 4.0;
        assert!(below < view.y + view.height, "{}", what("no room below"));
        for x in [view.x + 2.0, view.center_x(), view.x + view.width - 3.0] {
            assert!(
                near(px(&window, &shot, x, below), inside, 2.0),
                "{}",
                what(&format!("below the rows at {x}"))
            );
        }
        assert!(table.contains(Point::new(view.x, below)));
    }
    Ok(())
}

/// `list.grid_line_after_last_column`: kde-breeze states it (K256), and the
/// last column's cells have the grid's line at their far edge, as every
/// other column's; where a theme leaves it unstated, the lines
/// stand between two columns alone, as iced's own table's, the last
/// column's far edge the row's fill, a striped row's the stripe; both ways.
#[test]
fn the_last_columns_far_line_is_the_themes() -> TestResult {
    let r = kde();
    assert_eq!(r.list.grid_line_after_last_column, Some(true));
    assert_eq!(r.list.rows_end_at_last_column, Some(true));
    for (direction, after_last) in [
        (Direction::Ltr, Some(true)),
        (Direction::Rtl, Some(true)),
        (Direction::Ltr, None),
        (Direction::Rtl, None),
    ] {
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        r.list.grid_line_after_last_column = after_last;
        let spec = Spec {
            widths: vec![Length::Shrink; 3],
            sorts: vec![None; 3],
            stripes: Some(true),
            ..Spec::default()
        };
        let (mut window, _) = table_of(&r, spec)?;
        let (_, _, rows) = nodes(&window);
        let grid = crate::to_color(r.list.grid_color);
        let inside = fill(&r.list.container(q(WidgetState::NONE)))?;
        let stripe = fill(&r.list.row(table_query(WidgetState::NONE, true)))?;
        assert_ne!(stripe, inside, "the stripe tells nothing");
        let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
        let rtl = direction == Direction::Rtl;
        for (i, own) in [(0, inside), (1, stripe)] {
            let row = rows.get(i).ok_or("too few rows")?;
            for (c, cell) in row.iter().enumerate() {
                let far = if rtl {
                    cell.x
                } else {
                    cell.x + cell.width - 1.0
                };
                let lined = c + 1 < row.len() || after_last == Some(true);
                let want = if lined { grid } else { own };
                assert!(
                    near(px(&window, &shot, far, cell.center_y()), want, 2.0),
                    "{direction:?}, {after_last:?}: row {i}, column {c}'s far edge, lined {lined}"
                );
            }
        }
    }
    Ok(())
}

/// A theme stating rows that run across the view
/// (`list.rows_end_at_last_column` `false`): beside the last column each
/// row is drawn on to the view's far edge, a stripe, a selected row's
/// highlight and the grid's line at its foot, the last column's far line
/// still `list.grid_line_after_last_column`'s, where it is unstated the
/// row's own fill with no gap; nothing below the last row; both ways.
#[test]
fn rows_run_across_the_view_where_the_theme_says_so() -> TestResult {
    for (direction, after_last) in [
        (Direction::Ltr, Some(true)),
        (Direction::Rtl, Some(true)),
        (Direction::Ltr, None),
        (Direction::Rtl, None),
    ] {
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        r.list.rows_end_at_last_column = Some(false);
        r.list.grid_line_after_last_column = after_last;
        let spec = Spec {
            widths: vec![Length::Shrink; 3],
            sorts: vec![None; 3],
            selected: Some(1),
            stripes: Some(true),
            height: Length::Fixed(190.0),
            ..Spec::default()
        };
        let (mut window, _) = table_of(&r, spec)?;
        window.focus(ID);
        let (_, _, rows) = nodes(&window);
        let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
        let grid = crate::to_color(r.list.grid_color);
        let inside = fill(&r.list.container(q(WidgetState::NONE)))?;
        let stripe = fill(&r.list.row(table_query(WidgetState::NONE, true)))?;
        let selected = fill(&r.list.highlight(q(WidgetState::SELECTED)))?;
        let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
        let rtl = direction == Direction::Rtl;
        for (i, row) in rows.iter().enumerate() {
            let own = match i {
                1 => selected,
                _ if i % 2 == 1 => stripe,
                _ => inside,
            };
            let last = row.last().ok_or("no cells")?;
            let (from, to) = if rtl {
                (view.x, last.x)
            } else {
                (last.x + last.width, view.x + view.width)
            };
            assert!(
                to - from > 20.0,
                "{direction:?}, {after_last:?}: no room beside the columns"
            );
            let foot = last.y + last.height - 1.0;
            for x in [from + 2.0, (from + to) / 2.0, to - 3.0] {
                assert!(
                    near(px(&window, &shot, x, last.center_y()), own, 2.0),
                    "{direction:?}, {after_last:?}: row {i} beside the last column at {x}"
                );
                assert!(
                    near(px(&window, &shot, x, foot), grid, 2.0),
                    "{direction:?}, {after_last:?}: row {i}'s foot beside the last column at {x}"
                );
            }
            let far = if rtl { last.x } else { from - 1.0 };
            let want = if after_last == Some(true) { grid } else { own };
            assert!(
                near(px(&window, &shot, far, last.center_y()), want, 2.0),
                "{direction:?}, {after_last:?}: row {i}'s last cell's far edge"
            );
        }
        let last = rows.last().and_then(|row| row.first()).ok_or("no rows")?;
        let below = last.y + last.height + 4.0;
        assert!(
            below < view.y + view.height,
            "{direction:?}, {after_last:?}: no room below"
        );
        for x in [view.x + 2.0, view.center_x(), view.x + view.width - 3.0] {
            assert!(
                near(px(&window, &shot, x, below), inside, 2.0),
                "{direction:?}, {after_last:?}: below the rows at {x}"
            );
        }
    }
    Ok(())
}

/// Under every preset, light and dark, both ways, a hovered, a selected, a
/// plain and a striped row of a table wider than its columns are each
/// drawn beside the last column as in it, on to the view's far edge; where
/// the theme states that rows end at the last column
/// (`list.rows_end_at_last_column` `true`, kde-breeze) the frame's fill
/// stands there.
#[test]
fn a_rows_fill_reaches_the_views_edge_under_every_preset() -> TestResult {
    let mut faults = Vec::new();
    let mut seen = [0; 4];
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            for direction in [Direction::Ltr, Direction::Rtl] {
                let ctx = ctx.clone().with_direction(direction);
                let r = native_theme::Theme::preset(*preset).resolve(&ctx);
                let ends = r.list.rows_end_at_last_column == Some(true);
                let spec = Spec {
                    rows: 4,
                    selected: Some(1),
                    stripes: Some(true),
                    height: Length::Fixed(260.0),
                    ..Spec::default()
                };
                let (mut window, _) = table_of(&r, spec)?;
                window.focus(ID);
                let (_, _, rows) = nodes(&window);
                let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
                let over = rows.first().and_then(|row| row.first()).ok_or("no rows")?;
                let shot = shot_at(&mut window, at(over.center()));
                let last = rows.last().and_then(|row| row.last()).ok_or("no rows")?;
                let below = last.y + last.height + 4.0;
                let ground = px(&window, &shot, view.center_x(), below);
                let names = ["hovered", "selected", "plain", "striped"];
                for ((name, row), seen) in names.iter().zip(&rows).zip(&mut seen) {
                    let last = row.last().ok_or("no cells")?;
                    let (inside, xs) = if direction == Direction::Rtl {
                        (last.x + 2.0, [last.x - 2.0, view.x + 1.0])
                    } else {
                        let far = last.x + last.width;
                        (far - 3.0, [far + 2.0, view.x + view.width - 2.0])
                    };
                    let y = last.center_y();
                    let cell = px(&window, &shot, inside, y);
                    *seen += usize::from(!ends && cell != ground);
                    let want = if ends { ground } else { cell };
                    for x in xs {
                        let drawn = px(&window, &shot, x, y);
                        if drawn.is_none() || drawn != want {
                            faults.push(format!(
                                "{preset:?} {:?} {direction:?}, {name} at {x}: {drawn:?}, not {want:?}",
                                ctx.scheme
                            ));
                        }
                    }
                }
            }
        }
    }
    let [hovered, selected, _, striped] = seen;
    assert!(
        hovered > 0 && selected > 0 && striped > 0,
        "the fills tell nothing: {seen:?}"
    );
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

/// The headers' rest does not hang on how much of the table is shown: a
/// kde-breeze table whose shown part ends on the line after its last
/// section, the rest's first column (K458), as where an outer
/// scrollable's edge falls there, still draws that line, left to right and
/// right to left.
#[test]
fn the_last_sections_separator_is_drawn_at_the_shown_parts_edge() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        let spec = Spec {
            widths: vec![Length::Shrink; 3],
            sorts: vec![None; 3],
            ..Spec::default()
        };
        let (mut window, _) = table_of(&r, spec)?;
        let (_, headers, _) = nodes(&window);
        let last = *headers.last().ok_or("no headers")?;
        let section_line = over(
            fill(&r.list.header(q(WidgetState::NONE)))?,
            fill(&r.list.header_separator(q(WidgetState::NONE)))?,
        );
        let (trailing, shown) = if direction == Direction::Rtl {
            let x = last.x;
            (
                x,
                Rectangle::new(Point::new(x, 0.0), Size::new(SIZE.width - x, SIZE.height)),
            )
        } else {
            let x = last.x + last.width;
            (
                x,
                Rectangle::new(Point::ORIGIN, Size::new(x + 1.0, SIZE.height)),
            )
        };
        let shot = shot_in(&mut window, mouse::Cursor::Unavailable, shown);
        assert!(
            near(
                px(&window, &shot, trailing, last.center_y()),
                section_line,
                2.0
            ),
            "{direction:?}: the separator at {trailing}"
        );
    }
    Ok(())
}

/// The focus rectangle's line in kde-breeze dark, and the view's Base it
/// stands on (K267: #23262a on #141618).
const FOCUS_LINE: Color = Color::from_rgb8(0x23, 0x26, 0x2a);
const DARK_BASE: Color = Color::from_rgb8(0x14, 0x16, 0x18);

/// A table of two columns over three rows of `r`, the row at `selected`
/// chosen.
fn two_by_three(r: &ResolvedTheme, selected: Option<usize>) -> Mapped<El<'static>> {
    let columns = vec![Column::new(label("Name")), Column::new(label("Size"))];
    let rows = (0..3).map(|_| vec![label("Cell"), label("Cell")]).collect();
    Ok(Table::new(r, columns, rows, selected, |_| ())?
        .id(widget::Id::new(ID))
        .into())
}

/// A Tab press reaching the window, then the focus moved on as iced's
/// runtime moves it for Tab: the table's focus is one a key gave.
fn tab_in(window: &mut Window<'_>) {
    let tab = key_event(keyboard::Key::Named(key::Named::Tab), None, false);
    let _ = send(window, tab, mouse::Cursor::Unavailable);
    window.operate_chained(focusable::focus_next());
}

/// K273 (3), K274 (4) and the ruling on them (no offset): from right to
/// left the table is the mirror of the left to right one, each column's
/// grid line at its section's left edge and the cell's box the rest of the
/// section, and the ring of the current cell lies in that box as left to
/// right: in kde-breeze dark after Tab, (0, 0), at the right, ringed 2
/// inside its box's left and right and 1 inside its top and bottom, the
/// Base inside the line, nothing on the grid line or 1 inside it.
#[test]
fn right_to_left_the_ring_lies_in_the_mirrored_cell() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::dark().with_direction(Direction::Rtl));
    let away = mouse::Cursor::Unavailable;
    let mut window = Window::new(two_by_three(&r, None)?, SIZE)?;
    tab_in(&mut window);
    let (_, _, rows) = nodes(&window);
    let first = rows.first().ok_or("no row")?;
    let (Some(&cell), Some(&beside)) = (first.first(), first.get(1)) else {
        return Err("no cells".into());
    };
    assert!(beside.x < cell.x, "column 0 at the right");
    let grid = r.separator.thickness;
    let shot = shot_at(&mut window, away);
    let line = |x: f32, y: f32| near(px(&window, &shot, x, y), FOCUS_LINE, 1.0);
    let (left, right, middle) = (cell.x + grid, cell.x + cell.width, cell.center_y());
    assert!(line(left + 2.0, middle), "left");
    assert!(!line(left + 1.0, middle), "1 inside the box");
    assert!(!line(cell.x, middle), "the grid line");
    assert!(line(right - 3.0, middle), "right");
    assert!(!line(right - 2.0, middle), "right, 1 inside the box");
    assert!(line(cell.center_x(), cell.y + 1.0), "top");
    assert!(
        line(cell.center_x(), cell.y + cell.height - grid - 2.0),
        "bottom"
    );
    assert!(near(px(&window, &shot, left + 3.0, middle), DARK_BASE, 1.0));
    Ok(())
}

/// Whether the shot holds `color` at the left of `cell`'s rectangle, 2
/// inside the cell, down its middle.
fn ringed(window: &Window<'_>, shot: &[u8], cell: Rectangle, color: Color) -> bool {
    near(px(window, shot, cell.x + 2.0, cell.center_y()), color, 1.0)
}

/// K267: Tab into a table with no row chosen makes its first cell current,
/// unselected, and kde-breeze dark rings it in #23262a, 2 inside the
/// cell's box without its grid lines at the sides, 1 inside it at the top
/// and the bottom; the cell beside it is not ringed. The focus the
/// application gives makes it current and rings it too (K271); a selected
/// current cell and a table without the focus show none.
#[test]
fn tab_into_a_table_rings_its_first_cell() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    let mut window = Window::new(two_by_three(&r, None)?, SIZE)?;
    tab_in(&mut window);
    let (_, _, rows) = nodes(&window);
    let first = rows.first().ok_or("no row")?;
    let (Some(&cell), Some(&beside)) = (first.first(), first.get(1)) else {
        return Err("no cells".into());
    };
    let grid = r.separator.thickness;
    let shot = shot_at(&mut window, away);
    let line = |x: f32, y: f32| near(px(&window, &shot, x, y), FOCUS_LINE, 1.0);
    let (middle, right) = (cell.center_y(), cell.x + cell.width - grid);
    assert!(line(cell.x + 2.0, middle), "left");
    assert!(line(right - 3.0, middle), "right");
    assert!(line(cell.center_x(), cell.y + 1.0), "top");
    assert!(
        line(cell.center_x(), cell.y + cell.height - grid - 2.0),
        "bottom"
    );
    assert!(near(
        px(&window, &shot, cell.x + 3.0, middle),
        DARK_BASE,
        1.0
    ));
    assert!(ringed(&window, &shot, beside, DARK_BASE), "the cell beside");
    let mut window = Window::new(two_by_three(&r, Some(0))?, SIZE)?;
    tab_in(&mut window);
    let shot = shot_at(&mut window, away);
    assert!(!ringed(&window, &shot, cell, FOCUS_LINE), "selected");
    let mut window = Window::new(two_by_three(&r, None)?, SIZE)?;
    window.focus(ID);
    let shot = shot_at(&mut window, away);
    assert!(
        ringed(&window, &shot, cell, FOCUS_LINE),
        "a focus the application gave (K271)"
    );
    let mut window = Window::new(two_by_three(&r, None)?, SIZE)?;
    let shot = shot_at(&mut window, away);
    assert!(ringed(&window, &shot, cell, DARK_BASE), "unfocused");
    Ok(())
}

/// Pending (565): a selected row's fill and a stripe's lie inside the line
/// of the table's frame, under every preset that draws one: the whole
/// device pixels of the line at the row's left, its right and the table's
/// foot are those of a table whose rows have no fill of their own.
#[test]
fn no_rows_fill_lies_over_the_tables_frame() -> TestResult {
    let mut framed = 0;
    for preset in Preset::ALL {
        let r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        let look = table_look(&r, true)?;
        let [_, right, bottom, left] = look.frame.rest().line_sides();
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let table = |filled: bool| -> Result<_, Box<dyn std::error::Error>> {
                let spec = Spec {
                    rows: 2,
                    cell: " ",
                    selected: filled.then_some(1),
                    stripes: Some(filled),
                    scale: Some(scale),
                    ..Spec::default()
                };
                let (mut window, _) = table_of(&r, spec)?;
                let shot = window.shot(scale);
                Ok((window, shot))
            };
            let (plain, without) = table(false)?;
            let (window, with) = table(true)?;
            let (bounds, _, rows) = nodes(&window);
            assert_eq!(bounds, nodes(&plain).0, "{preset:?} at {scale}");
            let row = rows
                .last()
                .and_then(|row| row.first())
                .ok_or("no row")?
                .center_y();
            let physical = |at: f32| (at * scale).round() as u32;
            let whole = |width: f32| (width * scale + 0.01).floor() as u32;
            let (x0, x1) = (physical(bounds.x), physical(bounds.x + bounds.width));
            let y1 = physical(bounds.y + bounds.height);
            let (x, y) = (physical(bounds.center_x()), physical(row));
            let places = (0..whole(left))
                .map(|i| (x0 + i, y, "left"))
                .chain((1..=whole(right)).map(|i| (x1 - i, y, "right")))
                .chain((1..=whole(bottom)).map(|i| (x, y1 - i, "foot")));
            for (x, y, side) in places {
                framed += 1;
                let got = window.pixel(&with, scale, x, y);
                let want = plain.pixel(&without, scale, x, y);
                assert!(got.is_some(), "{preset:?} at {scale}: outside");
                assert_eq!(got, want, "{preset:?} at {scale}: {side} ({x}, {y})");
            }
        }
    }
    assert!(framed > 0, "no preset frames a table");
    Ok(())
}

/// The current cell's column is the one last pressed, or moved to by Home
/// or End: with a theme that rings a selected current cell too, a press on
/// the second column's cell rings it, End keeps it there, Home moves the
/// ring to the first column.
#[test]
fn the_current_cell_follows_presses_home_and_end() -> TestResult {
    let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
    let stroke = native_theme::Stroke::uniform_aligned(1.0, red, native_theme::StrokeAlign::Center);
    let rule = ListRule::new()
        .states(WidgetState::FOCUSED)
        .item_focus(native_theme::PartPatch::new().stroke(stroke));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(native_theme::ThemePatch::new().list(rule))
        .resolve(&ThemeContext::dark());
    let red = Color::from_rgb(1.0, 0.0, 0.0);
    let away = mouse::Cursor::Unavailable;
    let mut window = Window::new(three_by_three(&r, None)?, SIZE)?;
    let (_, _, rows) = nodes(&window);
    let row = rows.get(1).ok_or("no row")?;
    let (Some(&first), Some(&second), Some(&third)) = (row.first(), row.get(1), row.get(2)) else {
        return Err("no cells".into());
    };
    let _ = send(&mut window, press(), at(second.center()));
    let _ = send(&mut window, release(), at(second.center()));
    window.rebuild(three_by_three(&r, Some(1))?);
    let shot = shot_at(&mut window, away);
    assert!(ringed(&window, &shot, second, red), "the pressed cell");
    assert!(!ringed(&window, &shot, first, red), "not the first");
    assert!(!ringed(&window, &shot, third, red), "not the third");
    let key = |named| key_event(keyboard::Key::Named(named), None, false);
    let _ = send(&mut window, key(key::Named::End), away);
    let shot = shot_at(&mut window, away);
    assert!(ringed(&window, &shot, third, red), "End: the last");
    assert!(!ringed(&window, &shot, second, red), "End: not the second");
    let _ = send(&mut window, key(key::Named::Home), away);
    let shot = shot_at(&mut window, away);
    assert!(ringed(&window, &shot, first, red), "Home: the first");
    assert!(!ringed(&window, &shot, third, red), "Home: not the last");
    Ok(())
}

/// A table of three columns and three rows, `selected` chosen.
fn three_by_three(r: &ResolvedTheme, selected: Option<usize>) -> Mapped<El<'static>> {
    let columns = ["Name", "Size", "Date"].map(|title| Column::new(label(title)));
    let rows = (0..3)
        .map(|_| vec![label("Cell"), label("Cell"), label("Cell")])
        .collect();
    Ok(Table::new(r, columns.into(), rows, selected, |_| ())?
        .id(widget::Id::new(ID))
        .into())
}

/// The spec of a table of three columns and three rows filling the
/// window, room under its rows.
fn three_columns() -> Spec {
    Spec {
        widths: vec![Length::Shrink; 3],
        sorts: vec![None; 3],
        height: Length::Fill,
        ..Spec::default()
    }
}

/// The current cell's column in the table of `window`.
fn column_of(window: &Window<'_>) -> Option<usize> {
    state_of::<State>(&window.tree).map(|state| state.column)
}

/// The table of [`three_columns`] in `r`, given the focus by a press and a
/// release under its rows, where no cell is.
fn pressed_under_the_rows(
    r: &ResolvedTheme,
) -> Result<(Window<'static>, Log), Box<dyn std::error::Error>> {
    let (mut window, log) = table_of(r, three_columns())?;
    let (table, _, rows) = nodes(&window);
    let last = rows.last().and_then(|row| row.first()).ok_or("no row")?;
    let point = Point::new(last.center_x(), last.y + last.height + 10.0);
    if !table.contains(point) {
        return Err("no room under the rows".into());
    }
    let _ = send(&mut window, press(), at(point));
    let _ = send(&mut window, release(), at(point));
    if window.focused() != Some(widget::Id::new(ID)) {
        return Err("the press gave no focus".into());
    }
    Ok((window, log))
}

/// K293, K300 (M20): a press of the right or the middle button acts as
/// the left one: on a cell of row 2 it gives the table the focus and
/// chooses the row; under the rows it gives the focus and makes no cell
/// current, and Down then chooses the first row. The table keeps neither
/// press from what is round it, and one outside the table takes no focus
/// away (not measured), where a left one there takes it.
#[test]
fn the_right_and_middle_buttons_press_as_the_left() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    for button in [mouse::Button::Right, mouse::Button::Middle] {
        let pressed = Event::Mouse(mouse::Event::ButtonPressed(button));
        let released = Event::Mouse(mouse::Event::ButtonReleased(button));
        let (mut window, log) = table_of(&r, three_columns())?;
        let (table, _, rows) = nodes(&window);
        let cell = *rows.get(2).and_then(|row| row.get(1)).ok_or("no cell")?;
        let last = *rows.last().and_then(|row| row.first()).ok_or("no row")?;
        let under = Point::new(last.center_x(), last.y + last.height + 10.0);
        if !table.contains(under) {
            return Err("no room under the rows".into());
        }
        // The press goes on to what is round the table (K300).
        assert!(
            !send(&mut window, pressed.clone(), at(cell.center())),
            "{button:?}"
        );
        assert!(!send(&mut window, released.clone(), at(cell.center())));
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{button:?}");
        assert_eq!(*log.borrow(), vec![Sent::Row(2)], "{button:?} on row 2");

        let (mut window, log) = table_of(&r, three_columns())?;
        assert!(
            !send(&mut window, pressed.clone(), at(under)),
            "{button:?} under"
        );
        let _ = send(&mut window, released.clone(), at(under));
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{button:?}");
        assert!(log.borrow().is_empty(), "{button:?} under the rows");
        let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
        assert!(send(&mut window, down, away));
        assert_eq!(*log.borrow(), vec![Sent::Row(0)], "{button:?}, then Down");

        let short = Spec {
            height: Length::Fixed(120.0),
            ..three_columns()
        };
        let (mut window, _) = table_of(&r, short)?;
        let (table, _, _) = nodes(&window);
        let outside = Point::new(table.center_x(), table.y + table.height + 20.0);
        if table.contains(outside) || outside.y >= SIZE.height {
            return Err("no room under the table".into());
        }
        tab_in(&mut window);
        let _ = send(&mut window, pressed, at(outside));
        let _ = send(&mut window, released, at(outside));
        assert_eq!(
            window.focused(),
            Some(widget::Id::new(ID)),
            "{button:?} outside"
        );
        let _ = send(&mut window, press(), at(outside));
        assert_eq!(window.focused(), None, "the left button outside");
    }
    Ok(())
}

/// K271: Tab, then Down, moves from the first cell Tab made current and
/// chooses the second row.
#[test]
fn down_after_tab_chooses_the_second_row() -> TestResult {
    let r = kde();
    let (mut window, log) = table_of(&r, Spec::default())?;
    tab_in(&mut window);
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(send(&mut window, down, mouse::Cursor::Unavailable));
    assert_eq!(*log.borrow(), vec![Sent::Row(1)]);
    Ok(())
}

/// K380, for a table that chooses one row: a right press on a cell of
/// the chosen row leaves the choice and makes the cell current; one on
/// another row makes it current and chooses it alone; the release changes
/// nothing and the table keeps the focus. A middle press is taken as the
/// right one (not measured).
#[test]
fn a_right_press_on_the_chosen_row_keeps_the_choice() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let down = || key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    for button in [mouse::Button::Right, mouse::Button::Middle] {
        let pressed = Event::Mouse(mouse::Event::ButtonPressed(button));
        let released = Event::Mouse(mouse::Event::ButtonReleased(button));
        for (row, sent) in [(2, vec![]), (4, vec![Sent::Row(4)])] {
            let spec = Spec {
                rows: 6,
                selected: Some(2),
                ..three_columns()
            };
            let (mut window, log) = table_of(&r, spec)?;
            let (_, _, rows) = nodes(&window);
            let cell = *rows.get(row).and_then(|row| row.get(1)).ok_or("no cell")?;
            let _ = send(&mut window, pressed.clone(), at(cell.center()));
            assert_eq!(*log.borrow(), sent, "{button:?} on row {row}");
            let _ = send(&mut window, released.clone(), at(cell.center()));
            assert_eq!(*log.borrow(), sent, "{button:?}'s release on row {row}");
            assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{button:?}");
            // The application shows the row it was told is chosen.
            let shown = Spec {
                rows: 6,
                selected: Some(row),
                ..three_columns()
            };
            let log = rebuilt(&mut window, &r, shown)?;
            assert!(send(&mut window, down(), away));
            assert_eq!(
                *log.borrow(),
                vec![Sent::Row(row + 1)],
                "{button:?} on row {row}, then Down"
            );
            assert_eq!(column_of(&window), Some(1), "{button:?}: the cell's column");
        }
    }
    Ok(())
}

/// K381: Escape on a focused table, twice, leaves it the focus, its
/// current cell and its choice, and the table never keeps it, so a dialog
/// round it closes (probe G5, K445: 27 of 27).
#[test]
fn escape_leaves_a_table_as_it_is() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let spec = Spec {
        rows: 6,
        selected: Some(2),
        ..three_columns()
    };
    let (mut window, log) = table_of(&r, spec)?;
    tab_in(&mut window);
    let escape = key_event(keyboard::Key::Named(key::Named::Escape), None, false);
    for _ in 0..2 {
        assert!(!send(&mut window, escape.clone(), away), "Escape kept");
        assert!(log.borrow().is_empty(), "Escape sent {:?}", log.borrow());
        assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    }
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(send(&mut window, down, away));
    assert_eq!(*log.borrow(), vec![Sent::Row(3)], "the current cell kept");
    Ok(())
}

/// K271: after Tab made cell (0, 0) current, unselected, Up and Home
/// change nothing, Left changes nothing, Right makes (0, 1) current and
/// chooses row 0, End makes (0, 2) current and chooses row 0, Page Down
/// moves a page down (every row in view: the last), and Space chooses row
/// 0, its column kept. From right to left the table stands mirrored, and
/// Left moves to the next column.
#[test]
fn keys_after_tab_move_from_the_first_cell() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let key = |named| key_event(keyboard::Key::Named(named), None, false);
    for (named, sent, column) in [
        (key::Named::ArrowUp, vec![], 0),
        (key::Named::Home, vec![], 0),
        (key::Named::ArrowLeft, vec![], 0),
        (key::Named::ArrowRight, vec![Sent::Row(0)], 1),
        (key::Named::End, vec![Sent::Row(0)], 2),
        (key::Named::PageDown, vec![Sent::Row(2)], 0),
    ] {
        let (mut window, log) = table_of(&r, three_columns())?;
        tab_in(&mut window);
        assert!(send(&mut window, key(named), away), "{named:?}: taken");
        assert_eq!(*log.borrow(), sent, "{named:?}");
        assert_eq!(column_of(&window), Some(column), "{named:?}");
    }
    let (mut window, log) = table_of(&r, three_columns())?;
    tab_in(&mut window);
    let _ = send(&mut window, key(key::Named::ArrowRight), away);
    log.borrow_mut().clear();
    let space = key_event(keyboard::Key::Named(key::Named::Space), Some(" "), false);
    assert!(send(&mut window, space, away), "Space taken");
    assert_eq!(*log.borrow(), vec![Sent::Row(0)], "Space");
    assert_eq!(column_of(&window), Some(1), "Space");
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    for (named, column) in [(key::Named::ArrowLeft, 1), (key::Named::ArrowRight, 0)] {
        let (mut window, _) = table_of(&rtl, three_columns())?;
        tab_in(&mut window);
        let _ = send(&mut window, key(named), away);
        assert_eq!(column_of(&window), Some(column), "right to left: {named:?}");
    }
    Ok(())
}

/// K271 (6): given the focus by a press under its rows, the table has no
/// current cell; then Down, Up, Home, End, Page Down, Right and Left each
/// make cell (0, 0) current and choose row 0, End too in the first
/// column, and Space does nothing and is left to what is round it.
#[test]
fn from_no_current_cell_a_key_chooses_the_first() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    for named in [
        key::Named::ArrowDown,
        key::Named::ArrowUp,
        key::Named::Home,
        key::Named::End,
        key::Named::PageDown,
        key::Named::ArrowRight,
        key::Named::ArrowLeft,
    ] {
        let (mut window, log) = pressed_under_the_rows(&r)?;
        let key = key_event(keyboard::Key::Named(named), None, false);
        assert!(send(&mut window, key, away), "{named:?}: taken");
        assert_eq!(*log.borrow(), vec![Sent::Row(0)], "{named:?}");
        assert_eq!(column_of(&window), Some(0), "{named:?}");
    }
    let (mut window, log) = pressed_under_the_rows(&r)?;
    let space = key_event(keyboard::Key::Named(key::Named::Space), Some(" "), false);
    assert!(!send(&mut window, space, away), "Space left");
    assert!(log.borrow().is_empty(), "Space");
    Ok(())
}

/// K271: the cell current when the application clears the choice stays
/// current, ringed while the table holds the focus, across the focus going
/// away and the application giving it back, and Down moves on from it.
#[test]
fn a_cleared_choice_leaves_its_cell_current() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    let (mut window, _) = table_of(
        &r,
        Spec {
            selected: Some(1),
            ..Spec::default()
        },
    )?;
    tab_in(&mut window);
    let (mut cleared, log) = table_of(&r, Spec::default())?;
    std::mem::swap(&mut window.element, &mut cleared.element);
    window.tree.diff(window.element.as_widget());
    window.relayout();
    let (_, _, rows) = nodes(&window);
    let (Some(first), Some(second)) = (
        rows.first().and_then(|row| row.first()),
        rows.get(1).and_then(|row| row.first()),
    ) else {
        return Err("no cells".into());
    };
    let shot = shot_at(&mut window, away);
    assert!(
        ringed(&window, &shot, *second, FOCUS_LINE),
        "the second ringed"
    );
    assert!(ringed(&window, &shot, *first, DARK_BASE), "the first not");
    window.operate_chained(focusable::unfocus());
    window.focus(ID);
    let shot = shot_at(&mut window, away);
    assert!(
        ringed(&window, &shot, *second, FOCUS_LINE),
        "after the focus came back"
    );
    log.borrow_mut().clear();
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(send(&mut window, down, away));
    assert_eq!(*log.borrow(), vec![Sent::Row(2)]);
    Ok(())
}

/// The table of `window` built again from `spec` in `r`, its state kept, as
/// the application's next view builds it: the log of the new table.
fn rebuilt(
    window: &mut Window<'static>,
    r: &ResolvedTheme,
    spec: Spec,
) -> Result<Log, Box<dyn std::error::Error>> {
    let (mut next, log) = table_of(r, spec)?;
    std::mem::swap(&mut window.element, &mut next.element);
    window.tree.diff(window.element.as_widget());
    window.relayout();
    Ok(log)
}

/// The press of Tab with `modifiers`.
fn tab_with(modifiers: keyboard::Modifiers) -> Event {
    crate::widgets::drop_down::tests::held_key(
        keyboard::Key::Named(key::Named::Tab),
        None,
        false,
        modifiers,
    )
}

/// K271 (5): a table keeps Tab: after Tab made (0, 0) current, Tab moves
/// the current cell along the row and on to the next row's first, from the
/// last cell to (0, 0), choosing its row; Shift+Tab moves it back, from
/// (0, 0) to the last cell; the table takes each key, so the focus stays.
#[test]
fn tab_moves_the_current_cell_along_the_rows() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let (mut window, log) = table_of(&r, three_columns())?;
    tab_in(&mut window);
    let mut cells = Vec::new();
    for _ in 0..9 {
        assert!(send(
            &mut window,
            tab_with(keyboard::Modifiers::default()),
            away
        ));
        let row = log.borrow_mut().pop();
        cells.push((row, column_of(&window)));
    }
    let r_ = |row| Some(Sent::Row(row));
    let want = [
        (r_(0), Some(1)),
        (r_(0), Some(2)),
        (r_(1), Some(0)),
        (r_(1), Some(1)),
        (r_(1), Some(2)),
        (r_(2), Some(0)),
        (r_(2), Some(1)),
        (r_(2), Some(2)),
        (r_(0), Some(0)),
    ];
    assert_eq!(cells, want, "Tab");
    let mut cells = Vec::new();
    for _ in 0..4 {
        assert!(send(
            &mut window,
            tab_with(keyboard::Modifiers::SHIFT),
            away
        ));
        let row = log.borrow_mut().pop();
        cells.push((row, column_of(&window)));
    }
    let want = [
        (r_(2), Some(2)),
        (r_(2), Some(1)),
        (r_(2), Some(0)),
        (r_(1), Some(2)),
    ];
    assert_eq!(cells, want, "Shift+Tab");
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    Ok(())
}

/// K274 (1): in a table choosing rows Ctrl+Tab and Ctrl+Shift+Tab move the
/// current cell as Tab and Shift+Tab do and choose its row: after Tab made
/// (0, 0) current, Ctrl+Tab makes (0, 1), (0, 2) and (1, 0) current,
/// choosing rows 0, 0 and 1, and Ctrl+Shift+Tab (0, 2) again, choosing
/// row 0; the table takes each key. Given the focus with no cell current,
/// Ctrl+Tab makes (0, 0) current and chooses row 0.
#[test]
fn control_tab_moves_the_current_cell_as_tab_does() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let control = keyboard::Modifiers::CTRL;
    let (mut window, log) = table_of(&r, three_columns())?;
    tab_in(&mut window);
    let mut cells = Vec::new();
    for _ in 0..3 {
        assert!(send(&mut window, tab_with(control), away), "Ctrl+Tab");
        cells.push((log.borrow_mut().pop(), column_of(&window)));
    }
    let back = control.union(keyboard::Modifiers::SHIFT);
    assert!(send(&mut window, tab_with(back), away), "Ctrl+Shift+Tab");
    cells.push((log.borrow_mut().pop(), column_of(&window)));
    let r_ = |row| Some(Sent::Row(row));
    let want = [
        (r_(0), Some(1)),
        (r_(0), Some(2)),
        (r_(1), Some(0)),
        (r_(0), Some(2)),
    ];
    assert_eq!(cells, want);
    let (mut window, log) = pressed_under_the_rows(&r)?;
    assert!(send(&mut window, tab_with(control), away), "from none");
    assert_eq!(*log.borrow(), vec![Sent::Row(0)], "from none");
    assert_eq!(column_of(&window), Some(0), "from none");
    Ok(())
}

/// K274 (1), (5): with no cell current, after a press under the rows gave
/// the table the focus, Space and Ctrl+Space choose nothing and are not
/// the table's; after Tab made (0, 0) current, Space chooses row 0.
#[test]
fn space_with_no_current_cell_chooses_nothing() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let space = || key_event(keyboard::Key::Named(key::Named::Space), Some(" "), false);
    let (mut window, log) = pressed_under_the_rows(&r)?;
    for _ in 0..2 {
        assert_eq!(send_told(&mut window, control_space(), away), (false, 0));
    }
    assert_eq!(send_told(&mut window, space(), away), (false, 0));
    assert!(log.borrow().is_empty());
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let (mut window, log) = table_of(&r, three_columns())?;
    tab_in(&mut window);
    assert!(send(&mut window, space(), away));
    assert_eq!(*log.borrow(), vec![Sent::Row(0)]);
    Ok(())
}

/// K274 (2), (3): a table choosing rows rings its current cell alone, and
/// only while its row is unselected, in kde-breeze dark: a press on (2, 1)
/// chooses row 2 and rings no cell, nor does Right, which makes (2, 2)
/// current; Ctrl+click on the current cell clears the choice and, the
/// application clearing it, rings (2, 2) and not (2, 0) or (2, 1);
/// Ctrl+click on another cell of the chosen row, (2, 1) after Right,
/// rings (2, 1) alone. A press on the header rings no cell.
#[test]
fn the_ring_goes_round_the_current_cell_of_an_unselected_row() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    let spec = |selected| Spec {
        selected,
        deselect: true,
        ..three_columns()
    };
    let control = |modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
    let right = || key_event(keyboard::Key::Named(key::Named::ArrowRight), None, false);
    for pressed_column in [2, 1] {
        let what = format!("Ctrl+click on (2, {pressed_column})");
        let (mut window, log) = table_of(&r, spec(None))?;
        let (_, _, rows) = nodes(&window);
        let row = rows.get(2).ok_or("no row")?.clone();
        let cell = |column: usize| row.get(column).copied().ok_or("no cell");
        let rung = |window: &mut Window<'static>| -> Result<Vec<bool>, Box<dyn std::error::Error>> {
            let shot = shot_at(window, away);
            (0..3)
                .map(|column| Ok(ringed(window, &shot, cell(column)?, FOCUS_LINE)))
                .collect()
        };
        let _ = send(&mut window, press(), at(cell(1)?.center()));
        let _ = send(&mut window, release(), at(cell(1)?.center()));
        assert_eq!(*log.borrow(), vec![Sent::Row(2)], "{what}");
        let _ = rebuilt(&mut window, &r, spec(Some(2)))?;
        assert_eq!(rung(&mut window)?, [false; 3], "{what}: chosen");
        assert!(send(&mut window, right(), away), "{what}: Right");
        assert_eq!(column_of(&window), Some(2), "{what}: Right");
        assert_eq!(rung(&mut window)?, [false; 3], "{what}: Right");
        let _ = send(&mut window, control(keyboard::Modifiers::CTRL), away);
        window.a_while_later();
        let point = cell(pressed_column)?.center();
        assert_eq!(
            send_told(&mut window, press(), at(point)),
            (true, 0),
            "{what}"
        );
        assert_eq!(
            send_told(&mut window, release(), at(point)).1,
            1,
            "{what}: the release"
        );
        let _ = send(&mut window, control(keyboard::Modifiers::default()), away);
        let _ = rebuilt(&mut window, &r, spec(None))?;
        let want: Vec<bool> = (0..3).map(|column| column == pressed_column).collect();
        assert_eq!(rung(&mut window)?, want, "{what}");
    }
    let (mut window, _) = table_of(&r, spec(None))?;
    let (_, headers, rows) = nodes(&window);
    let header = headers.get(1).ok_or("no header")?.center();
    let _ = send(&mut window, press(), at(header));
    let _ = send(&mut window, release(), at(header));
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let shot = shot_at(&mut window, away);
    for (i, row) in rows.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            assert!(
                !ringed(&window, &shot, *cell, FOCUS_LINE),
                "after the header: ({i}, {j})"
            );
        }
    }
    Ok(())
}

/// The press of Space with Control.
fn control_space() -> Event {
    crate::widgets::drop_down::tests::held_key(
        keyboard::Key::Named(key::Named::Space),
        Some(" "),
        false,
        keyboard::Modifiers::CTRL,
    )
}

/// K271 (2), K273 (4): in a table Ctrl+Space chooses the current cell's
/// row, and on a cell of the chosen row sends the cleared choice, the cell
/// staying current and ringed once the application clears it; without
/// `on_deselect` it sends nothing there, though the table takes it.
#[test]
fn control_space_toggles_the_current_rows_choice() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    let spec = |selected, deselect| Spec {
        selected,
        deselect,
        ..three_columns()
    };
    let (mut window, log) = table_of(&r, spec(None, true))?;
    tab_in(&mut window);
    assert_eq!(send_told(&mut window, control_space(), away), (true, 1));
    assert_eq!(*log.borrow(), vec![Sent::Row(0)]);
    let log = rebuilt(&mut window, &r, spec(Some(0), true))?;
    assert_eq!(send_told(&mut window, control_space(), away), (true, 1));
    assert!(
        log.borrow().is_empty(),
        "the choice cleared, nothing chosen"
    );
    let _ = rebuilt(&mut window, &r, spec(None, true))?;
    let (_, _, rows) = nodes(&window);
    let first = *rows.first().and_then(|row| row.first()).ok_or("no cell")?;
    let shot = shot_at(&mut window, away);
    assert!(ringed(&window, &shot, first, FOCUS_LINE), "current, ringed");
    let (mut window, _) = table_of(&r, spec(Some(0), false))?;
    tab_in(&mut window);
    assert_eq!(send_told(&mut window, control_space(), away), (true, 0));
    Ok(())
}

/// A theme that states no item view model takes a press on the table as
/// iced's own widgets take one (iced_widget 0.14.2 `src/button.rs`: the
/// left button and a finger) and pairs presses over the view alone, as
/// iced's click is made (iced_core 0.14.0 `mouse::click`), as the list's
/// `a_list_with_no_interaction_stated_takes_left_presses_over_it_alone`:
/// a right or a middle press on a cell or on the header chooses nothing
/// and gives no focus, a Ctrl+click on the chosen row clears nothing with
/// `on_deselect` too, and a press beside the table, a few pixels from its
/// last row, pairs with nothing: of the two left presses on that row 100 ms
/// after it, the first chooses the row and the second is a double click,
/// which sends nothing.
#[test]
fn a_table_with_no_interaction_stated_takes_left_presses_over_it_alone() -> TestResult {
    use iced_core::time::Instant;
    let mut r = kde();
    r.list.interaction = None;
    for button in [mouse::Button::Right, mouse::Button::Middle] {
        let (mut window, log) = table_of(&r, three_columns())?;
        let (_, headers, rows) = nodes(&window);
        let cell = rows.get(2).and_then(|row| row.get(1)).ok_or("no cell")?;
        let header = headers.first().ok_or("no header")?;
        for (point, what) in [(cell.center(), "a cell"), (header.center(), "the header")] {
            let pressed = Event::Mouse(mouse::Event::ButtonPressed(button));
            let released = Event::Mouse(mouse::Event::ButtonReleased(button));
            let _ = send(&mut window, pressed, at(point));
            let _ = send(&mut window, released, at(point));
            assert!(log.borrow().is_empty(), "{button:?} on {what}");
            assert_eq!(window.focused(), None, "{button:?} on {what}");
        }
    }

    let spec = Spec {
        selected: Some(1),
        deselect: true,
        ..three_columns()
    };
    let (mut window, log) = table_of(&r, spec)?;
    let (_, _, rows) = nodes(&window);
    let chosen = rows.get(1).and_then(|row| row.get(2)).ok_or("no cell")?;
    let control = Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::CTRL));
    let _ = send(&mut window, control, mouse::Cursor::Unavailable);
    window.a_while_later();
    let (_, at_press) = send_told(&mut window, press(), at(chosen.center()));
    let (_, at_release) = send_told(&mut window, release(), at(chosen.center()));
    assert_eq!(
        at_release, 0,
        "Ctrl+click on the chosen row: no choice cleared"
    );
    assert_eq!(
        at_press,
        log.borrow().len(),
        "the press's messages are rows"
    );
    assert!(log.borrow().iter().all(|sent| *sent == Sent::Row(1)));

    let (mut window, log) = table_of(&r, Spec::default())?;
    let (table, _, rows) = nodes(&window);
    let last = *rows.last().and_then(|row| row.first()).ok_or("no row")?;
    let on_row = Point::new(last.center_x(), last.y + last.height - 1.0);
    let beside = Point::new(on_row.x, table.y + table.height + 1.0);
    assert!(
        on_row.distance(beside) < 6.0,
        "{on_row:?} and {beside:?}: as near as iced's click distance"
    );
    let start = Instant::now() + Duration::from_secs(60);
    let left = mouse::Button::Left;
    let (_, sent) = crate::widgets::list::tests::clicked_in_turn(
        &mut window,
        (start, Duration::from_millis(100)),
        &[(beside, left), (on_row, left), (on_row, left)],
    );
    assert_eq!(sent, [[0, 0], [1, 0], [0, 0]]);
    assert_eq!(*log.borrow(), vec![Sent::Row(2)]);
    Ok(())
}

/// Under every preset whose rows run across the view
/// (`list.rows_end_at_last_column` not `true`), light and dark, both ways,
/// the part of a row beside its last column answers a hover, a click, a
/// double click and a right press as that cell does where a press selects
/// rows, a disabled row's too; in a table that selects columns or nothing
/// it answers as the view under the rows.
#[test]
fn the_part_beside_the_last_column_answers_as_its_cell() -> TestResult {
    let swatch = || Element::new(Swatch(16.0));
    let mut faults = Vec::new();
    let (mut lit, mut chose) = (0, 0);
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            for direction in [Direction::Ltr, Direction::Rtl] {
                let ctx = ctx.clone().with_direction(direction);
                let r = native_theme::Theme::preset(*preset).resolve(&ctx);
                if r.list.rows_end_at_last_column == Some(true) {
                    continue;
                }
                for (what, row) in [
                    ("row", 1),
                    ("row", 3),
                    ("rows", 1),
                    ("columns", 1),
                    ("nothing", 1),
                ] {
                    // What a pointer beside row `row`'s last column, on that
                    // cell and under the rows gets: its shape, the window
                    // drawn, what each event did and the messages.
                    let answers = |place: usize| -> Result<_, Box<dyn std::error::Error>> {
                        let log: Rc<RefCell<Vec<Vec<usize>>>> = Rc::default();
                        let (one, several) = (Rc::clone(&log), Rc::clone(&log));
                        let table: Table<'_, (), iced::Renderer> = Table::new(
                            &r,
                            (0..2)
                                .map(|_| Column::new(swatch()).width(Length::Fixed(60.0)))
                                .collect(),
                            (0..4).map(|_| vec![swatch(), swatch()]).collect(),
                            None,
                            move |i| one.borrow_mut().push(vec![i]),
                        )?
                        .height(Length::Fixed(260.0))
                        .disabled_rows([3]);
                        let told = move |items| several.borrow_mut().push(items);
                        let table = match what {
                            "row" => table,
                            "rows" => table.selection([], told),
                            "columns" => table.column_selection([], true, told),
                            _ => table.no_selection(),
                        };
                        let mut window = Window::new(table.into(), Size::new(300.0, 260.0))?;
                        let (_, _, rows) = nodes(&window);
                        let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
                        let cell = *rows.get(row).and_then(|row| row.last()).ok_or("no cell")?;
                        let foot = rows.last().and_then(|row| row.last()).ok_or("no cell")?;
                        let beside = if direction == Direction::Rtl {
                            (view.x + cell.x) / 2.0
                        } else {
                            (cell.x + cell.width + view.x + view.width) / 2.0
                        };
                        let point = match place {
                            0 => Point::new(beside, cell.center_y()),
                            1 => cell.center(),
                            _ => Point::new(beside, foot.y + foot.height + 4.0),
                        };
                        assert!(view.contains(point), "{point:?} is not in {view:?}");
                        let shape = window.element.as_widget().mouse_interaction(
                            &window.tree,
                            Layout::new(&window.node),
                            at(point),
                            &Rectangle::with_size(window.size),
                            &window.renderer,
                        );
                        let shot = shot_at(&mut window, at(point));
                        let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
                        let told: Vec<_> = [press(), release(), press(), release(), right]
                            .into_iter()
                            .map(|event| {
                                let handled = window.event(event, at(point));
                                (handled.captured, handled.published)
                            })
                            .collect();
                        let sent = log.borrow().clone();
                        Ok((shape, shot, told, sent))
                    };
                    let (beside, cell, under) = (answers(0)?, answers(1)?, answers(2)?);
                    let rows = matches!(what, "row" | "rows");
                    let want = if rows { &cell } else { &under };
                    if rows && row == 1 {
                        lit += usize::from(cell.1 != under.1);
                        chose += cell.3.len();
                    }
                    if beside != *want {
                        faults.push(format!(
                            "{preset:?} {:?} {direction:?} {what} {row}: drawn alike {}, {:?}, not {:?}",
                            ctx.scheme,
                            beside.1 == want.1,
                            (beside.0, &beside.2, &beside.3),
                            (want.0, &want.2, &want.3)
                        ));
                    }
                }
            }
        }
    }
    assert!(
        lit > 0 && chose > 0,
        "nothing told: {lit} lit, {chose} chosen"
    );
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

/// K271 (3), K274: Ctrl+click on a cell of the chosen row sends the
/// cleared choice at its release, nothing at its press (K447: the table
/// chooses one row, SingleSelection), and makes the cell current at the
/// press, also where the application builds its view again between the
/// press of Ctrl and the click; released on another row it clears
/// nothing; Ctrl+click on another row's cell chooses its row; without
/// `on_deselect` Ctrl+click on the chosen row sends nothing.
#[test]
fn control_click_on_the_chosen_row_clears_the_choice() -> TestResult {
    let r = kde();
    let control = Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::CTRL));
    for (deselect, again) in [(true, false), (true, true), (false, false), (false, true)] {
        let spec = || Spec {
            selected: Some(1),
            deselect,
            ..three_columns()
        };
        let (mut window, log) = table_of(&r, spec())?;
        let (_, _, rows) = nodes(&window);
        let cell = |row: usize| -> Result<Point, Box<dyn std::error::Error>> {
            let cell = rows.get(row).and_then(|cells| cells.get(2));
            Ok(cell.ok_or("no cell")?.center())
        };
        let _ = send(&mut window, control.clone(), mouse::Cursor::Unavailable);
        let log = if again {
            rebuilt(&mut window, &r, spec())?
        } else {
            log
        };
        let what = format!("on_deselect {deselect}, rebuilt {again}");
        let (taken, published) = send_told(&mut window, press(), at(cell(1)?));
        assert!(taken, "{what}");
        assert_eq!(published, 0, "{what}: at the press");
        assert_eq!(column_of(&window), Some(2), "{what}");
        let (_, published) = send_told(&mut window, release(), at(cell(1)?));
        assert_eq!(published, usize::from(deselect), "{what}: at the release");
        assert!(log.borrow().is_empty(), "{what}");
        let _ = send(&mut window, press(), at(cell(2)?));
        assert_eq!(*log.borrow(), vec![Sent::Row(2)], "{what}");
        let _ = send(&mut window, release(), at(cell(2)?));
        let log = rebuilt(&mut window, &r, spec())?;
        window.a_while_later();
        let (_, published) = send_told(&mut window, press(), at(cell(1)?));
        assert_eq!(published, 0, "{what}: pressed again");
        let (_, published) = send_told(&mut window, release(), at(cell(0)?));
        assert_eq!(published, 0, "{what}: released on row 0");
        assert!(log.borrow().is_empty(), "{what}: released on row 0");
    }
    Ok(())
}

/// K271 (3) with a finger, a cancelled touch no release (not measured):
/// Ctrl held, a finger pressed on a cell of the chosen row sends nothing,
/// and lost there clears no choice; lifted there, as a left button's
/// release, it sends the cleared choice.
#[test]
fn a_tables_lost_finger_with_control_clears_no_choice() -> TestResult {
    use iced_core::touch;
    let r = kde();
    let id = touch::Finger(0);
    let control = Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::CTRL));
    for (lost, want) in [(true, 0), (false, 1)] {
        let spec = Spec {
            selected: Some(1),
            deselect: true,
            ..three_columns()
        };
        let (mut window, log) = table_of(&r, spec)?;
        let _ = send(&mut window, control.clone(), mouse::Cursor::Unavailable);
        let (_, _, rows) = nodes(&window);
        let position = (rows.get(1).and_then(|cells| cells.get(2)))
            .ok_or("no cell")?
            .center();
        let touched = Event::Touch(touch::Event::FingerPressed { id, position });
        let (_, told) = send_told(&mut window, touched, at(position));
        assert_eq!(told, 0, "lost {lost}: the press");
        let ended = if lost {
            touch::Event::FingerLost { id, position }
        } else {
            touch::Event::FingerLifted { id, position }
        };
        let (_, told) = send_told(&mut window, Event::Touch(ended), at(position));
        assert_eq!(told, want, "lost {lost}");
        assert!(log.borrow().is_empty(), "lost {lost}: nothing chosen");
    }
    Ok(())
}

/// K273 (2): a press on the scroll bar of a table with no current cell
/// gives it the focus with none current: Down then chooses the first row.
#[test]
fn a_press_on_the_bar_makes_no_cell_current() -> TestResult {
    let r = kde();
    let spec = Spec {
        rows: 20,
        height: Length::Fill,
        ..Spec::default()
    };
    let (mut window, log) = table_of(&r, spec)?;
    let view = Layout::new(&window.node)
        .children()
        .last()
        .ok_or("no area")?
        .bounds();
    let bar = Point::new(view.x + view.width - 4.0, view.center_y());
    assert!(
        send(&mut window, press(), at(bar)),
        "the bar takes the press"
    );
    let _ = send(&mut window, release(), at(bar));
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(send(&mut window, down, mouse::Cursor::Unavailable));
    assert_eq!(*log.borrow(), vec![Sent::Row(0)]);
    Ok(())
}

/// The spec of a table of [`three_columns`] with a row for each of `keys`,
/// keyed by them, the rows at `off` disabled, the row at `selected` chosen,
/// with `on_deselect`.
fn keyed(keys: &[u32], off: &[usize], selected: Option<usize>) -> Spec {
    Spec {
        rows: keys.len(),
        keys: Some(keys.to_vec()),
        disabled_rows: off.to_vec(),
        selected,
        deselect: true,
        ..three_columns()
    }
}

/// The table of [`keyed`] in `r`, given the focus by Tab with row
/// `current` chosen, the current cell moved to column `column` by End where
/// it is 2, then the row's choice cleared by Ctrl+Space where `cleared`.
fn current_at(
    r: &ResolvedTheme,
    (keys, off): (&[u32], &[usize]),
    (current, column): (usize, usize),
    cleared: bool,
) -> Result<(Window<'static>, Log), Box<dyn std::error::Error>> {
    let away = mouse::Cursor::Unavailable;
    let (mut window, log) = table_of(r, keyed(keys, off, Some(current)))?;
    tab_in(&mut window);
    if column == 2 {
        let _ = send(
            &mut window,
            key_event(keyboard::Key::Named(key::Named::End), None, false),
            away,
        );
    }
    let log = if cleared {
        let _ = send(&mut window, control_space(), away);
        rebuilt(&mut window, r, keyed(keys, off, None))?
    } else {
        log
    };
    Ok((window, log))
}

/// K273 (5): where the application replaces the rows, none of their keys
/// kept, no cell is current, none ringed, whether a row was chosen or Tab
/// made (0, 0) current, and none comes back while the table keeps the
/// focus; Down then makes (0, 0) current and chooses row 0.
#[test]
fn replaced_rows_have_no_current_cell() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    for selected in [None, Some(2)] {
        let (mut window, _) = table_of(&r, keyed(&[0, 1, 2], &[], selected))?;
        tab_in(&mut window);
        let _ = send(
            &mut window,
            key_event(keyboard::Key::Named(key::Named::End), None, false),
            away,
        );
        let log = rebuilt(&mut window, &r, keyed(&[10, 11, 12, 13], &[], None))?;
        assert_eq!(window.focused(), Some(widget::Id::new(ID)));
        let (_, _, rows) = nodes(&window);
        let shot = shot_at(&mut window, away);
        for (i, row) in rows.iter().enumerate() {
            for (j, cell) in row.iter().enumerate() {
                assert!(
                    !ringed(&window, &shot, *cell, FOCUS_LINE),
                    "{selected:?}: ({i}, {j})"
                );
            }
        }
        let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
        assert!(send(&mut window, down, away), "{selected:?}");
        assert_eq!(*log.borrow(), vec![Sent::Row(0)], "{selected:?}");
        assert_eq!(column_of(&window), Some(0), "{selected:?}");
    }
    Ok(())
}

/// K355: replaced rows keep the scroll, and the cell made current when the
/// focus comes back is not scrolled into view. In a table of 12 rows whose
/// view holds 5, the view at row 1, row 2 current: the rows replaced, the
/// view stays at row 1 and nothing is sent; the focus taken away and given
/// back by Tab makes (0, 0) current, unselected, at y −1 row, with no
/// scroll; Down then chooses row 1, in view, with no scroll.
#[test]
fn replaced_rows_keep_the_scroll_and_the_focus_back_scrolls_nothing() -> TestResult {
    let r = kde();
    let now = iced_core::time::Instant::now;
    let away = mouse::Cursor::Unavailable;
    let keys: Vec<u32> = (0..12).collect();
    let (window, _) = table_of(&r, keyed(&keys, &[], None))?;
    let (table, _, rows) = nodes(&window);
    let cell_at = |i: usize| {
        rows.get(i)
            .and_then(|row| row.first())
            .copied()
            .ok_or("no row")
    };
    let pitch = cell_at(1)?.y - cell_at(0)?.y;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let high = Length::Fixed(5.0 * pitch + table.height - view.height);
    let spec = |keys: &[u32], selected| Spec {
        height: high,
        ..keyed(keys, &[], selected)
    };
    let (mut window, _) = table_of(&r, spec(&keys, Some(2)))?;
    tab_in(&mut window);
    let (bounds, _, _) = nodes(&window);
    let wheel = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -pitch },
    });
    let _ = send(&mut window, wheel, at(bounds.center()));
    let _ = window.redraw_at(now());
    assert_eq!(scrolled_y(&window)?, pitch, "before");
    let replaced: Vec<u32> = (100..112).collect();
    let log = rebuilt(&mut window, &r, spec(&replaced, None))?;
    let _ = window.redraw_at(now());
    assert_eq!(scrolled_y(&window)?, pitch, "the rows replaced");
    assert!(log.borrow().is_empty(), "{:?}", log.borrow());
    window.operate_chained(focusable::unfocus());
    let _ = window.redraw_at(now());
    tab_in(&mut window);
    let _ = window.redraw_at(now());
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    assert_eq!(scrolled_y(&window)?, pitch, "the focus back");
    assert!(log.borrow().is_empty(), "{:?}", log.borrow());
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(send(&mut window, down, away));
    let _ = window.redraw_at(now());
    assert_eq!(*log.borrow(), vec![Sent::Row(1)]);
    assert_eq!(scrolled_y(&window)?, pitch, "Down");
    Ok(())
}

/// The press of `named` with Control.
fn control_key(named: key::Named) -> Event {
    crate::widgets::drop_down::tests::held_key(
        keyboard::Key::Named(named),
        None,
        false,
        keyboard::Modifiers::CTRL,
    )
}

/// The press of `named`.
fn plain_key(named: key::Named) -> Event {
    key_event(keyboard::Key::Named(named), None, false)
}

/// Whether the shot of `window` rings cell `(row, column)` in `color`.
fn ringed_cell(
    window: &mut Window<'_>,
    (row, column): (usize, usize),
    color: Color,
) -> Result<bool, Box<dyn std::error::Error>> {
    let (_, _, rows) = nodes(window);
    let cell = *rows
        .get(row)
        .and_then(|cells| cells.get(column))
        .ok_or("no cell")?;
    let shot = shot_at(window, mouse::Cursor::Unavailable);
    Ok(ringed(window, &shot, cell, color))
}

/// Without keys the current cell keeps its row's number where the rows
/// change: Tab made (0, 0) current, and with a row added it stays ringed,
/// Down then choosing row 1.
#[test]
fn without_keys_the_current_cell_keeps_its_number() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let (mut window, _) = table_of(&r, three_columns())?;
    tab_in(&mut window);
    let log = rebuilt(
        &mut window,
        &r,
        Spec {
            rows: 4,
            ..three_columns()
        },
    )?;
    assert!(ringed_cell(&mut window, (0, 0), FOCUS_LINE)?, "kept");
    let away = mouse::Cursor::Unavailable;
    assert!(send(&mut window, plain_key(key::Named::ArrowDown), away));
    assert_eq!(*log.borrow(), vec![Sent::Row(1)]);
    Ok(())
}

/// K275 (7): with keys, the current cell (2, 2), its row's choice cleared,
/// moves with its row where a row is added or removed before it and stays
/// where one is added after it, in its column, ringed; nothing is chosen;
/// Down then chooses the row after it.
#[test]
fn with_keys_the_current_cell_moves_with_its_row() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let (mut window, _) = current_at(&r, (&[0, 1, 2, 3], &[]), (2, 2), true)?;
    let mut last = None;
    for (keys, at) in [
        (&[0, 9, 1, 2, 3][..], 3),
        (&[1, 2, 3][..], 1),
        (&[1, 2, 8, 3][..], 1),
    ] {
        let log = rebuilt(&mut window, &r, keyed(keys, &[], None))?;
        let _ = window.redraw_at(iced_core::time::Instant::now());
        for row in 0..keys.len() {
            let ring = ringed_cell(&mut window, (row, 2), FOCUS_LINE)?;
            assert_eq!(ring, row == at, "{keys:?}: row {row}");
        }
        assert!(log.borrow().is_empty(), "{keys:?}");
        last = Some(log);
    }
    let log = last.ok_or("no rows")?;
    let away = mouse::Cursor::Unavailable;
    assert!(send(&mut window, plain_key(key::Named::ArrowDown), away));
    assert_eq!(*log.borrow(), vec![Sent::Row(2)]);
    assert_eq!(column_of(&window), Some(2));
    Ok(())
}

/// K275 (7), K277: with keys, removing the current row makes the first row
/// not disabled after it current, in the same column, and chooses it;
/// where no row follows, the new last row; where every row after it is
/// disabled, the nearest enabled row before it (K777).
#[test]
fn removing_the_current_row_chooses_the_next() -> TestResult {
    let r = kde();
    let now = iced_core::time::Instant::now;
    for cleared in [false, true] {
        let (mut window, _) = current_at(&r, (&[0, 1, 2, 3, 4], &[]), (2, 2), cleared)?;
        let log = rebuilt(&mut window, &r, keyed(&[0, 1, 3, 4], &[2], None))?;
        let _ = window.redraw_at(now());
        assert_eq!(*log.borrow(), vec![Sent::Row(3)], "cleared {cleared}");
        assert_eq!(column_of(&window), Some(2), "cleared {cleared}");
    }
    let (mut window, _) = current_at(&r, (&[0, 1, 2], &[]), (2, 0), true)?;
    let log = rebuilt(&mut window, &r, keyed(&[0, 1], &[], None))?;
    let _ = window.redraw_at(now());
    assert_eq!(*log.borrow(), vec![Sent::Row(1)], "the new last row");
    let (mut window, _) = current_at(&r, (&[0, 1, 2, 3, 4], &[]), (2, 2), true)?;
    let log = rebuilt(&mut window, &r, keyed(&[0, 1, 3, 4], &[2, 3], None))?;
    let _ = window.redraw_at(now());
    assert_eq!(*log.borrow(), vec![Sent::Row(1)], "every row after it off");
    assert_eq!(column_of(&window), Some(2), "every row after it off");
    Ok(())
}

/// The vertical scroll of the cells of the table in `window`.
fn scrolled_y(window: &Window<'_>) -> Result<f32, Box<dyn std::error::Error>> {
    let area = window.tree.children.last().ok_or("no area")?;
    Ok(offset_of(area).ok_or("no scroll")?.y)
}

/// K277 (M5), the ruling's Addendum 2: in a table of 12 rows filling the
/// window, removing the chosen row 5 where row 6 is disabled chooses the
/// old row 7, now row 6, and scrolls just so far that it is wholly in view
/// at the place it held before the removal, one row lower, farther than
/// its new place needs (KDE: 3 rows, where its new place needs 2);
/// removing row 1 chooses the old row 2, in view at both places, and
/// nothing scrolls. Where the application names its own chosen row,
/// nothing is chosen and nothing scrolls. A disabled table does the same
/// as an enabled one (K288).
#[test]
fn removing_the_current_row_scrolls_its_successor_into_view() -> TestResult {
    let r = kde();
    let now = iced_core::time::Instant::now;
    let keys: Vec<u32> = (0..12).collect();
    let without = |gone: u32| -> Vec<u32> { keys.iter().copied().filter(|k| *k != gone).collect() };
    for (gone, renamed, enabled, want) in [
        (5, None, true, Some(6_usize)),
        (1, None, true, Some(1)),
        (5, Some(0), true, None),
        (5, None, false, Some(6)),
        (1, None, false, Some(1)),
    ] {
        let what = format!("row {gone}, named {renamed:?}, enabled {enabled}");
        let current = usize::try_from(gone)?;
        // The row of key 6 disabled: row 6 before, row 5 after.
        let spec = |keys: &[u32], off, selected| Spec {
            enabled,
            ..keyed(keys, &[off], selected)
        };
        let (mut window, _) = table_of(&r, spec(&keys, 6, Some(current)))?;
        tab_in(&mut window);
        let _ = window.redraw_at(now());
        let needed_for =
            |window: &Window<'_>, row: usize| -> Result<f32, Box<dyn std::error::Error>> {
                let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
                let (_, _, rows) = nodes(window);
                let cell = *rows.get(row).and_then(|row| row.first()).ok_or("no row")?;
                Ok(cell.y + cell.height - (view.y + view.height))
            };
        // The successor's place before the removal: one row lower.
        let needed = match want {
            Some(row) => needed_for(&window, row.saturating_add(1))?.max(0.0),
            None => 0.0,
        };
        let log = rebuilt(&mut window, &r, spec(&without(gone), 5, renamed))?;
        let _ = window.redraw_at(now());
        assert_eq!(log.borrow().first().copied(), want.map(Sent::Row), "{what}");
        let offset = scrolled_y(&window)?;
        assert!(
            (offset - needed).abs() < 0.01,
            "{what}: {offset} for {needed}"
        );
        if gone == 5
            && let Some(row) = want
        {
            let new = needed_for(&window, row)?;
            assert!(new > 0.0, "{what}: row 6 partly out of view");
            assert!(needed > new, "{what}: {needed} past {new}");
        }
    }
    Ok(())
}

/// X1, K298: where the current row is removed outside the view, the view
/// scrolls to the place its successor held before the removal, clamped. In
/// a table of 12 rows whose view holds 5, as K298's: row 2 current, the
/// view scrolled to row 6, row 2 removed: the view at row 3, the new
/// current row 2 one row above it; row 11 current, the view at row 0, row
/// 11 removed: the view at row 6, its successor row 10 at its foot; row 9
/// current with row 10 disabled, the view at row 0, row 9 removed: the
/// view at row 6 (7, clamped), its successor row 10 (old 11) at its foot.
#[test]
fn a_current_row_removed_outside_the_view_scrolls_to_its_successors_old_place() -> TestResult {
    let r = kde();
    let now = iced_core::time::Instant::now;
    let keys: Vec<u32> = (0..12).collect();
    let without = |gone: u32| -> Vec<u32> { keys.iter().copied().filter(|k| *k != gone).collect() };
    // The table's height that leaves a view of 5 rows: the rows' pitch,
    // and what the header and the frame take round the view.
    let (window, _) = table_of(&r, keyed(&keys, &[], None))?;
    let (table, _, rows) = nodes(&window);
    let cell_at = |i: usize| {
        rows.get(i)
            .and_then(|row| row.first())
            .copied()
            .ok_or("no row")
    };
    let (first, second) = (cell_at(0)?, cell_at(1)?);
    let pitch = second.y - first.y;
    assert_eq!(first.height, pitch, "rows that meet");
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    assert_eq!(view.y, first.y, "the rows start at the view's top");
    let high = Length::Fixed(5.0 * pitch + table.height - view.height);
    for (gone, off, top, want, made) in [
        (2_u32, &[][..], 6.0_f32, 3.0_f32, 2_usize),
        (11, &[][..], 0.0, 6.0, 10),
        (9, &[10_usize][..], 0.0, 6.0, 10),
    ] {
        let what = format!("row {gone} removed, the view at row {top}");
        let current = usize::try_from(gone)?;
        let spec = |keys: &[u32], off: &[usize], selected| Spec {
            height: high,
            ..keyed(keys, off, selected)
        };
        let (mut window, _) = table_of(&r, spec(&keys, off, Some(current)))?;
        tab_in(&mut window);
        let (bounds, _, _) = nodes(&window);
        let wheel = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels {
                x: 0.0,
                y: -top * pitch,
            },
        });
        let _ = send(&mut window, wheel, at(bounds.center()));
        let _ = window.redraw_at(now());
        assert_eq!(scrolled_y(&window)?, top * pitch, "{what}: before");
        // A disabled row after the removed one moves up by one.
        let off_after: Vec<usize> = off
            .iter()
            .map(|&i| if i > current { i.saturating_sub(1) } else { i })
            .collect();
        let log = rebuilt(&mut window, &r, spec(&without(gone), &off_after, None))?;
        let _ = window.redraw_at(now());
        assert_eq!(*log.borrow(), vec![Sent::Row(made)], "{what}: chosen");
        let offset = scrolled_y(&window)?;
        assert!(
            (offset - want * pitch).abs() < 0.01,
            "{what}: the view at {offset}, not {}",
            want * pitch
        );
        let (_, _, rows) = nodes(&window);
        let row = rows.get(made).and_then(|row| row.first()).copied();
        let row = row.ok_or("no row")?;
        let edge = if top > 0.0 {
            row.y + row.height - first.y
        } else {
            row.y + row.height - first.y - 5.0 * pitch
        };
        assert!(
            (edge - offset).abs() < 0.01,
            "{what}: the successor at {edge}"
        );
    }
    Ok(())
}

/// K354: where a block of rows holding the current row is removed, the view
/// scrolls the least that shows wholly the place the new current row
/// itself held before the removal, none where it was wholly shown, then as
/// far as the rows left allow. In a table of 40 rows whose view holds 5,
/// the view at row 20, row 5 current: rows 5 to 14 removed, the view at row
/// 15; rows 3 to 12, at row 13; rows 5 to 22, at the new end, row 17. Row
/// 25 current with the view at row 0, rows 20 to 29 removed: the place 30
/// at the foot, row 26, then the end, row 25. In the view left at half a
/// row, row 20.5: row 19 removed, the place of row 20, cut at the top,
/// brought to the top; rows 22 and 23 with row 22 current, the place of row
/// 24 wholly shown, nothing; rows 30 and 31 with row 30 current, the place
/// of row 32, below, its foot at the view's.
#[test]
fn a_removed_block_scrolls_to_the_new_current_rows_old_place() -> TestResult {
    let r = kde();
    let now = iced_core::time::Instant::now;
    let keys: Vec<u32> = (0..40).collect();
    let (window, _) = table_of(&r, keyed(&keys, &[], None))?;
    let (table, _, rows) = nodes(&window);
    let cell_at = |i: usize| {
        rows.get(i)
            .and_then(|row| row.first())
            .copied()
            .ok_or("no row")
    };
    let pitch = cell_at(1)?.y - cell_at(0)?.y;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let high = Length::Fixed(5.0 * pitch + table.height - view.height);
    let spec = |keys: &[u32], selected| Spec {
        height: high,
        ..keyed(keys, &[], selected)
    };
    let half = 20.5_f32;
    for (current, top, block, want, made) in [
        (5_usize, 20.0_f32, 5..=14_u32, 15.0_f32, 5_usize),
        (5, 20.0, 3..=12, 13.0, 3),
        (5, 20.0, 5..=22, 17.0, 5),
        (25, 0.0, 20..=29, 25.0, 20),
        (19, half, 19..=19, 20.0, 19),
        (22, half, 22..=23, half, 22),
        (30, half, 30..=31, 28.0, 30),
    ] {
        let what = format!("row {current} current, rows {block:?} removed, the view at {top}");
        let (mut window, _) = table_of(&r, spec(&keys, Some(current)))?;
        tab_in(&mut window);
        let (bounds, _, _) = nodes(&window);
        let wheel = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels {
                x: 0.0,
                y: -top * pitch,
            },
        });
        let _ = send(&mut window, wheel, at(bounds.center()));
        let _ = window.redraw_at(now());
        assert_eq!(scrolled_y(&window)?, top * pitch, "{what}: before");
        let left: Vec<u32> = keys
            .iter()
            .copied()
            .filter(|k| !block.contains(k))
            .collect();
        let log = rebuilt(&mut window, &r, spec(&left, None))?;
        let _ = window.redraw_at(now());
        assert_eq!(*log.borrow(), vec![Sent::Row(made)], "{what}: chosen");
        let offset = scrolled_y(&window)?;
        assert!(
            (offset - want * pitch).abs() < 0.01,
            "{what}: the view at {offset}, not {}",
            want * pitch
        );
    }
    Ok(())
}

/// K348, R1 (the ruling on the probes P1 to P8, section 2.1): in a table
/// of 12 rows whose view holds 5.5, a press on the cell of row 5 shown in
/// part chooses its row and scrolls nothing; the double-click interval and
/// 100 ms later (`timings.double_click_ms`, kde-breeze's 400 ms, K83;
/// probe Q6, K503), counted from the first frame after the press, the
/// view scrolls the least that shows the row whole, and not a frame
/// before. A theme that states no interval never scrolls at a press, and a
/// switch to one ends a wait. Once the press is drawn, the table asks iced
/// for the frame at the interval's end, then for the frame at the wait's,
/// and for no timed frame after it.
#[test]
fn a_press_shows_the_current_row_one_double_click_later() -> TestResult {
    let r = kde();
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let double = iced_core::time::Duration::from_millis(u64::from(ms));
    let wait = wait_of(double);
    let before_end = wait
        .checked_sub(iced_core::time::Duration::from_millis(1))
        .ok_or("no interval")?;
    let keys: Vec<u32> = (0..12).collect();
    let (window, _) = table_of(&r, keyed(&keys, &[], None))?;
    let (table, _, rows) = nodes(&window);
    let cell_at = |rows: &[Vec<Rectangle>], i: usize| {
        rows.get(i)
            .and_then(|row| row.first())
            .copied()
            .ok_or("no row")
    };
    let pitch = cell_at(&rows, 1)?.y - cell_at(&rows, 0)?.y;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let high = Length::Fixed(5.5 * pitch + table.height - view.height);
    let spec = |keys: &[u32], selected| Spec {
        height: high,
        ..keyed(keys, &[], selected)
    };
    let mut plain = r.clone();
    plain.timings.double_click_ms = None;
    for (theme, timed) in [(&r, true), (&plain, false)] {
        let start = iced_core::time::Instant::now();
        let (mut window, log) = table_of(theme, spec(&keys, None))?;
        let _ = window.redraw_at(start);
        let (_, _, rows) = nodes(&window);
        let cell = cell_at(&rows, 5)?;
        let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
        let needed = cell.y + cell.height - (view.y + view.height);
        assert!(needed > 0.0, "row 5 shown in part");
        let point = Point::new(cell.center_x(), cell.y + 1.0);
        let _ = send(&mut window, press(), at(point));
        let _ = send(&mut window, release(), at(point));
        assert_eq!(*log.borrow(), vec![Sent::Row(5)], "timed {timed}");
        let _ = rebuilt(&mut window, theme, spec(&keys, Some(5)))?;
        let _ = window.redraw_at(start);
        assert_eq!(scrolled_y(&window)?, 0.0, "timed {timed}: at the press");
        let _ = window.redraw_at(start + before_end);
        assert_eq!(scrolled_y(&window)?, 0.0, "timed {timed}: before the end");
        let _ = window.redraw_at(start + wait);
        let want = if timed { needed } else { 0.0 };
        assert_eq!(scrolled_y(&window)?, want, "timed {timed}: at the end");
    }

    // With no fade asking for every frame, the frame at the end is the one
    // the table asks for once the press is drawn, and none after it.
    let still = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_motion(MotionPreference::None));
    let start = iced_core::time::Instant::now();
    let tick = iced_core::time::Duration::from_millis(1);
    let (mut window, _) = table_of(&still, spec(&keys, None))?;
    let _ = window.redraw_at(start);
    let (_, _, rows) = nodes(&window);
    let cell = cell_at(&rows, 5)?;
    let point = Point::new(cell.center_x(), cell.y + 1.0);
    let _ = send(&mut window, press(), at(point));
    let _ = send(&mut window, release(), at(point));
    let _ = rebuilt(&mut window, &still, spec(&keys, Some(5)))?;
    let end = window::RedrawRequest::At(start + wait);
    let first = window.redraw_at(start);
    assert_eq!(
        first.asked,
        window::RedrawRequest::NextFrame,
        "the press's frame"
    );
    let next = window.redraw_at(start + tick);
    let double_end = window::RedrawRequest::At(start + double);
    assert_eq!(
        next.asked, double_end,
        "the interval's end at the next frame"
    );
    let then = window.redraw_at(start + double);
    assert_eq!(then.asked, end, "the end asked for at the interval's");
    let last = window.redraw_at(start + before_end);
    assert_eq!(last.asked, end, "the end asked for just before it");
    let _ = window.redraw_at(start + wait);
    assert!(scrolled_y(&window)? > 0.0, "shown at the end, still");
    let after = window.redraw_at(start + wait + tick);
    assert_eq!(
        after.asked,
        window::RedrawRequest::Wait,
        "a frame asked for after the end"
    );

    // A switch to a theme that states no interval ends the wait; back to
    // one that does, nothing is shown at what would have been its end.
    let (mut window, _) = table_of(&r, spec(&keys, None))?;
    let _ = window.redraw_at(start);
    let _ = send(&mut window, press(), at(point));
    let _ = send(&mut window, release(), at(point));
    let _ = rebuilt(&mut window, &r, spec(&keys, Some(5)))?;
    let _ = window.redraw_at(start);
    let _ = rebuilt(&mut window, &plain, spec(&keys, Some(5)))?;
    let _ = window.redraw_at(start + tick);
    let _ = rebuilt(&mut window, &r, spec(&keys, Some(5)))?;
    for when in [start + wait, start + wait + wait] {
        let _ = window.redraw_at(when);
    }
    assert_eq!(scrolled_y(&window)?, 0.0, "the wait ended with no interval");

    // A second press on the cell less than the interval after the first, a
    // double click, sends nothing and shows nothing (probe Q6, K500,
    // K501).
    let (mut window, log) = table_of(&r, spec(&keys, None))?;
    let _ = window.redraw_at(start);
    for _ in 0..2 {
        let _ = send(&mut window, press(), at(point));
        let _ = send(&mut window, release(), at(point));
        let _ = window.redraw_at(start);
    }
    assert_eq!(*log.borrow(), vec![Sent::Row(5)], "a double click");
    for when in [start + wait, start + wait + wait] {
        let _ = window.redraw_at(when);
    }
    assert_eq!(scrolled_y(&window)?, 0.0, "a double click: nothing shown");
    Ok(())
}

/// Probe Q29 on the table, in the view of 5.5 rows Q11's is, row 5 shown in
/// part, presses 100 ms apart, the application not told of choices:
/// K728: left on row 4, then three on row 5 within 3 px: the fourth
/// pairs with the third, a double click, which ends the third's wait, so
/// row 5 is never scrolled whole; left on row 5's first cell, then on its
/// third: two plain presses, no double click, the wait run from the second;
/// K729: left on row 4, then right on row 5: the right press starts its
/// own wait; left then right at one point, and right (middle) on row 4 then
/// on row 5 within 3 px: no double click of the view, the wait run from the
/// second.
#[test]
fn a_fourth_press_another_cell_and_a_right_press_as_probe_q29_reads_them() -> TestResult {
    use crate::widgets::list::tests::clicked_in_turn;
    let r = kde();
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let wait = wait_of(iced_core::time::Duration::from_millis(u64::from(ms)));
    let tick = iced_core::time::Duration::from_millis(1);
    let gap = iced_core::time::Duration::from_millis(100);
    let start = iced_core::time::Instant::now();
    let keys: Vec<u32> = (0..12).collect();
    let (window, _) = table_of(&r, keyed(&keys, &[], None))?;
    let (table, _, rows) = nodes(&window);
    let cell_at = |rows: &[Vec<Rectangle>], i: usize, column: usize| {
        rows.get(i)
            .and_then(|row| row.get(column))
            .copied()
            .ok_or("no cell")
    };
    let pitch = cell_at(&rows, 1, 0)?.y - cell_at(&rows, 0, 0)?.y;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let high = Length::Fixed(5.5 * pitch + table.height - view.height);
    let made = || -> Result<(Window<'static>, Log), Box<dyn std::error::Error>> {
        let spec = Spec {
            height: high,
            ..keyed(&keys, &[], None)
        };
        let (mut window, log) = table_of(&r, spec)?;
        let _ = window.redraw_at(start);
        Ok((window, log))
    };
    let (window, _) = made()?;
    let (_, _, rows) = nodes(&window);
    let five = cell_at(&rows, 5, 0)?;
    let third_cell = cell_at(&rows, 5, 2)?;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let needed = five.y + five.height - (view.y + view.height);
    assert!(needed > 0.0, "row 5 shown in part");
    let four = Point::new(five.center_x(), five.y - 2.0);
    let on = Point::new(five.center_x(), five.y + 1.0);
    let far = Point::new(third_cell.center_x(), five.y + 1.0);
    assert!(far.x - on.x > 5.0, "the third cell more than 5 px off");
    let (left, right) = (mouse::Button::Left, mouse::Button::Right);
    let shown_after = |window: &mut Window<'static>, last, what: &str| -> TestResult {
        let _ = window.redraw_at(last + wait - tick);
        assert_eq!(scrolled_y(window)?, 0.0, "{what}: before the wait");
        let _ = window.redraw_at(last + wait);
        assert_eq!(scrolled_y(window)?, needed, "{what}: the wait");
        Ok(())
    };

    let (mut window, log) = made()?;
    let clicks = [(four, left), (on, left), (on, left), (on, left)];
    let (last, _) = clicked_in_turn(&mut window, (start, gap), &clicks);
    let want = vec![Sent::Row(4), Sent::Row(5), Sent::Row(5)];
    assert_eq!(*log.borrow(), want, "K728: the fourth a double click");
    let _ = window.redraw_at(last + wait);
    assert_eq!(
        scrolled_y(&window)?,
        0.0,
        "K728: the fourth ends the third's wait"
    );

    let (mut window, log) = made()?;
    let (last, _) = clicked_in_turn(&mut window, (start, gap), &[(on, left), (far, left)]);
    let want = vec![Sent::Row(5), Sent::Row(5)];
    assert_eq!(*log.borrow(), want, "K728: another cell of the row");
    shown_after(&mut window, last, "K728: another cell of the row")?;

    let middle = mouse::Button::Middle;
    for (first, second, what) in [
        ((four, left), right, "K729: left on 4, right on 5"),
        ((on, left), right, "K729: left then right"),
        ((four, right), right, "K729: right on 4 and on 5"),
        ((four, middle), middle, "K729: middle on 4 and on 5"),
    ] {
        let (mut window, _) = made()?;
        let (last, _) = clicked_in_turn(&mut window, (start, gap), &[first, (on, second)]);
        shown_after(&mut window, last, what)?;
    }
    Ok(())
}

/// Probe Q11 (amendment 7) on the table, as on the list: in a view of 5.5
/// rows, row 5 shown in part, presses 100 ms apart within 3 px of each
/// other, the application not told of choices, so each plain press on a
/// row chooses it anew: K549: left on row 4, left on row 5 (a
/// double-click press on another row: a plain press there), left on row 5
/// again: a plain press, row 5 shown a wait after it and not before;
/// K552: right twice (middle twice) on row 5: the second chooses
/// nothing and leaves the first press's wait running; K554: Control and
/// two left presses on the chosen row 2: nothing at the first press, its
/// choice cleared at the first release, nothing at the double click's
/// press and release.
#[test]
fn presses_pair_as_qts_in_the_table() -> TestResult {
    use crate::widgets::list::tests::clicked_in_turn;
    let r = kde();
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let wait = wait_of(iced_core::time::Duration::from_millis(u64::from(ms)));
    let tick = iced_core::time::Duration::from_millis(1);
    let gap = iced_core::time::Duration::from_millis(100);
    let start = iced_core::time::Instant::now();
    let keys: Vec<u32> = (0..12).collect();
    let (window, _) = table_of(&r, keyed(&keys, &[], None))?;
    let (table, _, rows) = nodes(&window);
    let cell_at = |rows: &[Vec<Rectangle>], i: usize| {
        rows.get(i)
            .and_then(|row| row.first())
            .copied()
            .ok_or("no row")
    };
    let pitch = cell_at(&rows, 1)?.y - cell_at(&rows, 0)?.y;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let high = Length::Fixed(5.5 * pitch + table.height - view.height);
    let spec = |selected| Spec {
        height: high,
        ..keyed(&keys, &[], selected)
    };
    let made = |selected| -> Result<(Window<'static>, Log), Box<dyn std::error::Error>> {
        let (mut window, log) = table_of(&r, spec(selected))?;
        let _ = window.redraw_at(start);
        Ok((window, log))
    };
    let (window, _) = made(None)?;
    let (_, _, rows) = nodes(&window);
    let five = cell_at(&rows, 5)?;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let needed = five.y + five.height - (view.y + view.height);
    assert!(needed > 0.0, "row 5 shown in part");
    let (four, on) = (
        Point::new(five.center_x(), five.y - 2.0),
        Point::new(five.center_x(), five.y + 1.0),
    );
    let two = cell_at(&rows, 2)?.center();
    let (left, right, middle) = (
        mouse::Button::Left,
        mouse::Button::Right,
        mouse::Button::Middle,
    );

    let (mut window, log) = made(None)?;
    let clicks = [(four, left), (on, left), (on, left)];
    let (last, _) = clicked_in_turn(&mut window, (start, gap), &clicks);
    let want = vec![Sent::Row(4), Sent::Row(5), Sent::Row(5)];
    assert_eq!(*log.borrow(), want, "K549: the third plain");
    let _ = window.redraw_at(last + wait - tick);
    assert_eq!(scrolled_y(&window)?, 0.0, "K549: before the third's wait");
    let _ = window.redraw_at(last + wait);
    assert_eq!(scrolled_y(&window)?, needed, "K549: the third's wait");

    for button in [right, middle] {
        let (mut window, log) = made(None)?;
        let first = start + gap;
        let clicks = [(on, button), (on, button)];
        let _ = clicked_in_turn(&mut window, (start, gap), &clicks);
        assert_eq!(*log.borrow(), vec![Sent::Row(5)], "K552, {button:?}");
        let _ = window.redraw_at(first + wait - tick);
        assert_eq!(scrolled_y(&window)?, 0.0, "K552, {button:?}: before");
        let _ = window.redraw_at(first + wait);
        assert_eq!(
            scrolled_y(&window)?,
            needed,
            "K552, {button:?}: the first press's wait runs on"
        );
    }

    let (mut window, log) = made(Some(2))?;
    let control = Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::CTRL));
    let _ = send(&mut window, control, at(two));
    let (_, sent) = clicked_in_turn(&mut window, (start, gap), &[(two, left), (two, left)]);
    assert_eq!(
        sent,
        vec![[0, 1], [0, 0]],
        "K554: cleared at the first release alone"
    );
    assert!(log.borrow().is_empty(), "K554: nothing chosen");
    Ok(())
}

/// K362, K363: any key the focused table receives (Down, F5 and a lone
/// Shift, which change nothing, and Tab, which the table keeps) or a
/// change of its scroll during the wait a press started (the wheel, a drag
/// of the handle, a press on the groove below it, the application's
/// `scroll_to` to another place) ends the wait, and nothing is shown at its
/// end; a change of the rows does not, and the row current at the end is
/// shown whole, though wholly out of view; nor does a key sent while
/// another widget holds the focus, a press and release on the scroll bar's
/// handle that moves nothing (the view scrolled by the wheel before the
/// row's press), nor `scroll_to` the place the view is at. A right press
/// starts the wait as a left one. Row 1 pressed, in a view of 5.5 rows;
/// then the case, before eight rows are put above the others, which move
/// the current row out of view below. Last, rows removed at the bottom of
/// a view at the rows' end, which holds the view to the rows' end, with an
/// operation run before the next frame, as iced runs a widget task right
/// after the view is rebuilt: no wait ended.
#[test]
fn a_key_or_a_scroll_ends_the_wait_and_the_rows_changing_does_not() -> TestResult {
    let r = kde();
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let wait = wait_of(iced_core::time::Duration::from_millis(u64::from(ms)));
    let tick = iced_core::time::Duration::from_millis(1);
    let keys: Vec<u32> = (0..12).collect();
    let inserted: Vec<u32> = (100..108).chain(keys.iter().copied()).collect();
    let (window, _) = table_of(&r, keyed(&keys, &[], None))?;
    let (table, _, rows) = nodes(&window);
    let cell_at = |rows: &[Vec<Rectangle>], i: usize| {
        rows.get(i)
            .and_then(|row| row.first())
            .copied()
            .ok_or("no row")
    };
    let pitch = cell_at(&rows, 1)?.y - cell_at(&rows, 0)?.y;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let high = Length::Fixed(5.5 * pitch + table.height - view.height);
    let spec = |keys: &[u32], selected| Spec {
        height: high,
        ..keyed(keys, &[], selected)
    };
    let start = iced_core::time::Instant::now();
    let away = mouse::Cursor::Unavailable;
    let named = |named| key_event(keyboard::Key::Named(named), None, false);
    let area_of = |window: &Window<'_>| {
        (Layout::new(&window.node).children().last())
            .map(|area| area.bounds())
            .ok_or("no area")
    };
    for between in [
        "nothing",
        "right",
        "Down",
        "wheel",
        "F5",
        "F5 elsewhere",
        "Shift",
        "Tab",
        "handle",
        "drag",
        "groove",
        "scroll_to",
        "scroll_to the same",
    ] {
        let (mut window, _) = table_of(&r, spec(&keys, None))?;
        let _ = window.redraw_at(start);
        let (_, _, rows) = nodes(&window);
        let cell = cell_at(&rows, 1)?;
        let first = if between == "handle" {
            let _ = send(&mut window, wheel_by(-10.0), at(cell.center()));
            let _ = window.redraw_at(start);
            10.0
        } else {
            0.0
        };
        assert_eq!(scrolled_y(&window)?, first, "{between}: before the press");
        let point = Point::new(cell.center_x(), cell.center_y() - first);
        if between == "right" {
            let right = mouse::Button::Right;
            let _ = send(
                &mut window,
                Event::Mouse(mouse::Event::ButtonPressed(right)),
                at(point),
            );
            let _ = send(
                &mut window,
                Event::Mouse(mouse::Event::ButtonReleased(right)),
                at(point),
            );
        } else {
            let _ = send(&mut window, press(), at(point));
            let _ = send(&mut window, release(), at(point));
        }
        let _ = rebuilt(&mut window, &r, spec(&keys, Some(1)))?;
        let _ = window.redraw_at(start);
        let current = match between {
            "Down" => {
                let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
                assert!(
                    send(&mut window, down, mouse::Cursor::Unavailable),
                    "Down taken"
                );
                let _ = rebuilt(&mut window, &r, spec(&keys, Some(2)))?;
                2
            }
            "wheel" => {
                let _ = send(&mut window, wheel_by(-10.0), at(point));
                1
            }
            "F5" => {
                let _ = send(&mut window, named(key::Named::F5), away);
                1
            }
            "F5 elsewhere" => {
                window.operate_chained(focusable::unfocus());
                assert_eq!(window.focused(), None, "the focus away");
                let _ = send(&mut window, named(key::Named::F5), away);
                1
            }
            "Shift" => {
                let _ = send(&mut window, named(key::Named::Shift), away);
                1
            }
            "Tab" => {
                assert!(
                    send(&mut window, named(key::Named::Tab), away),
                    "the table keeps Tab"
                );
                1
            }
            "handle" | "drag" | "groove" => {
                let area = area_of(&window)?;
                // The vertical bar's middle column, near the handle's top
                // or, for the groove, below the handle.
                let x = area.x + area.width - 10.0;
                let point = if between == "groove" {
                    Point::new(x, area.y + area.height * 0.8)
                } else {
                    Point::new(x, area.y + 20.0)
                };
                let moved = |position| Event::Mouse(mouse::Event::CursorMoved { position });
                let _ = send(&mut window, moved(point), at(point));
                assert!(
                    send(&mut window, press(), at(point)),
                    "{between}: the bar takes the press"
                );
                match between {
                    "handle" => {
                        assert_eq!(scrolled_y(&window)?, first, "the press moves nothing");
                        // A move across the bar alone moves nothing
                        // (review 27, S1).
                        let across = Point::new(point.x + 3.0, point.y);
                        let _ = send(&mut window, moved(across), at(across));
                    }
                    "groove" => {
                        assert!(scrolled_y(&window)? > 0.0, "the groove's press scrolls");
                    }
                    _ => {
                        let down = Point::new(point.x, point.y + 30.0);
                        let _ = send(&mut window, moved(down), at(down));
                        assert!(scrolled_y(&window)? > 0.0, "the drag scrolls");
                        let _ = send(&mut window, moved(point), at(point));
                    }
                }
                let _ = send(&mut window, release(), at(point));
                1
            }
            "scroll_to" | "scroll_to the same" => {
                let to = if between == "scroll_to" { 10.0 } else { 0.0 };
                window.operate_chained(ScrollTo(to));
                assert_eq!(scrolled_y(&window)?, to, "{between}");
                1
            }
            _ => 1,
        };
        let _ = window.redraw_at(start + tick);
        let before = scrolled_y(&window)?;
        if between == "groove" {
            assert!(before > 0.0, "groove: scrolled");
        } else {
            let scrolled = matches!(between, "wheel" | "handle" | "scroll_to");
            assert_eq!(before, if scrolled { 10.0 } else { 0.0 }, "{between}");
        }
        let _ = rebuilt(&mut window, &r, spec(&inserted, Some(current + 8)))?;
        let _ = window.redraw_at(start + tick + tick);
        assert_eq!(scrolled_y(&window)?, before, "{between}: at the insert");
        let _ = window.redraw_at(start + wait);
        let after = scrolled_y(&window)?;
        if matches!(
            between,
            "nothing" | "right" | "F5 elsewhere" | "handle" | "scroll_to the same"
        ) {
            assert!(
                after > before,
                "{between}: the row out of view shown at the end: {after}"
            );
        } else {
            assert_eq!(after, before, "{between}: at the end");
        }
    }

    let (mut window, _) = table_of(&r, spec(&keys, None))?;
    let _ = window.redraw_at(start);
    let area = area_of(&window)?;
    let _ = send(&mut window, wheel_by(-1000.0), at(area.center()));
    let _ = window.redraw_at(start);
    let at_end = scrolled_y(&window)?;
    assert!(at_end > 0.0, "the view at the rows' end");
    let (_, _, rows) = nodes(&window);
    let cell = cell_at(&rows, 10)?;
    let point = Point::new(cell.center_x(), cell.center_y() - at_end);
    let _ = send(&mut window, press(), at(point));
    let _ = send(&mut window, release(), at(point));
    let _ = rebuilt(&mut window, &r, spec(&keys, Some(10)))?;
    let _ = window.redraw_at(start);
    let fewer: Vec<u32> = (0..11).collect();
    let _ = rebuilt(&mut window, &r, spec(&fewer, Some(10)))?;
    window.operate_chained(focusable::focus(widget::Id::new(ID)));
    let _ = window.redraw_at(start + tick);
    let held = scrolled_y(&window)?;
    assert!(held < at_end, "the view held to the rows' end");
    let more: Vec<u32> = (100..108).chain(fewer.iter().copied()).collect();
    let _ = rebuilt(&mut window, &r, spec(&more, Some(18)))?;
    let _ = window.redraw_at(start + tick + tick);
    let _ = window.redraw_at(start + wait);
    let after = scrolled_y(&window)?;
    assert!(
        after > at_end,
        "removed rows: row 18 shown at the end: {after}"
    );
    Ok(())
}

/// K363 at a disabled wrap (the review of iced round 26): a Tab the table
/// leaves to what is round it, from the last cell of row 10 with rows 11
/// and 0 to 3 disabled (K275 (2)), ends the wait a press on that cell
/// started at the next frame where the table still holds the focus then,
/// and nothing is shown at the wait's end; where the focus was taken away
/// before that frame the wait runs on, and the row current at its end,
/// moved out of view below by eight rows put above the others, is shown
/// whole. A view of 5.5 rows, scrolled to the rows' end before the press.
#[test]
fn a_tab_the_table_leaves_at_a_disabled_wrap_ends_the_wait_at_the_next_frame() -> TestResult {
    let r = kde();
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let wait = wait_of(iced_core::time::Duration::from_millis(u64::from(ms)));
    let tick = iced_core::time::Duration::from_millis(1);
    let keys: Vec<u32> = (0..12).collect();
    let off = [0, 1, 2, 3, 11];
    let inserted: Vec<u32> = (100..108).chain(keys.iter().copied()).collect();
    let moved_off: Vec<usize> = off.iter().map(|row| row + 8).collect();
    let (window, _) = table_of(&r, keyed(&keys, &off, None))?;
    let (table, _, rows) = nodes(&window);
    let first_cell = |rows: &[Vec<Rectangle>], i: usize| {
        rows.get(i)
            .and_then(|row| row.first())
            .copied()
            .ok_or("no row")
    };
    let pitch = first_cell(&rows, 1)?.y - first_cell(&rows, 0)?.y;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let high = Length::Fixed(5.5 * pitch + table.height - view.height);
    let spec = |keys: &[u32], off: &[usize], selected| Spec {
        height: high,
        ..keyed(keys, off, selected)
    };
    let start = iced_core::time::Instant::now();
    let away = mouse::Cursor::Unavailable;
    for kept in [true, false] {
        let (mut window, _) = table_of(&r, spec(&keys, &off, None))?;
        let _ = window.redraw_at(start);
        let area = (Layout::new(&window.node).children().last())
            .map(|area| area.bounds())
            .ok_or("no area")?;
        let _ = send(&mut window, wheel_by(-1000.0), at(area.center()));
        let _ = window.redraw_at(start);
        let at_end = scrolled_y(&window)?;
        assert!(at_end > 0.0, "the view at the rows' end");
        let (_, _, rows) = nodes(&window);
        let cell = rows
            .get(10)
            .and_then(|row| row.last())
            .copied()
            .ok_or("no cell")?;
        let point = Point::new(cell.center_x(), cell.center_y() - at_end);
        let _ = send(&mut window, press(), at(point));
        let _ = send(&mut window, release(), at(point));
        let _ = rebuilt(&mut window, &r, spec(&keys, &off, Some(10)))?;
        let _ = window.redraw_at(start);
        assert_eq!(column_of(&window), Some(2), "the last cell current");
        let tab = tab_with(keyboard::Modifiers::default());
        assert_eq!(send_told(&mut window, tab, away), (false, 0), "Tab left");
        if kept {
            assert_eq!(
                window.focused(),
                Some(widget::Id::new(ID)),
                "the focus kept"
            );
        } else {
            window.operate_chained(focusable::unfocus());
            assert_eq!(window.focused(), None, "the focus away");
        }
        let _ = window.redraw_at(start + tick);
        let before = scrolled_y(&window)?;
        assert_eq!(before, at_end, "kept {kept}: nothing scrolled");
        let _ = rebuilt(&mut window, &r, spec(&inserted, &moved_off, Some(18)))?;
        let _ = window.redraw_at(start + tick + tick);
        assert_eq!(scrolled_y(&window)?, before, "kept {kept}: at the insert");
        let _ = window.redraw_at(start + wait);
        let after = scrolled_y(&window)?;
        if kept {
            assert_eq!(after, before, "the focus kept: nothing shown at the end");
        } else {
            assert!(
                after > before,
                "the focus away: row 18 shown at the end: {after}"
            );
        }
    }
    Ok(())
}

/// M14, kde-more.md K289: a reorder moves the current row with its item,
/// its choice as it was, and scrolls nothing. In a table of 12 rows whose
/// view holds 5, the keys turned round: row 2 current and chosen, the view
/// at row 0, stands at row 9, below the view; row 8 current and unchosen,
/// the view at row 6, stands at row 3, above it. The view stays where it
/// was, nothing is sent, and Down then chooses the row after the new place.
/// While the wait a press on a row started runs (K348, R1), the reorder
/// scrolls nothing either, and at the wait's end, one double-click interval
/// after the press, the view shows the row at its new place whole (K303):
/// row 2 pressed in a view at row 0 and moved to row 9, below the view.
#[test]
fn a_reorder_moves_the_current_row_and_scrolls_nothing() -> TestResult {
    let r = kde();
    let now = iced_core::time::Instant::now;
    let away = mouse::Cursor::Unavailable;
    let keys: Vec<u32> = (0..12).collect();
    let turned: Vec<u32> = keys.iter().rev().copied().collect();
    let (window, _) = table_of(&r, keyed(&keys, &[], None))?;
    let (table, _, rows) = nodes(&window);
    let cell_at = |i: usize| {
        rows.get(i)
            .and_then(|row| row.first())
            .copied()
            .ok_or("no row")
    };
    let pitch = cell_at(1)?.y - cell_at(0)?.y;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let high = Length::Fixed(5.0 * pitch + table.height - view.height);
    let spec = |keys: &[u32], selected| Spec {
        height: high,
        ..keyed(keys, &[], selected)
    };
    for (current, top, chosen, moved) in [(2_usize, 0.0_f32, true, 9_usize), (8, 6.0, false, 3)] {
        let what = format!("row {current}, chosen: {chosen}, the view at row {top}");
        let (mut window, _) = table_of(&r, spec(&keys, Some(current)))?;
        tab_in(&mut window);
        if !chosen {
            let _ = send(&mut window, control_space(), away);
            let _ = rebuilt(&mut window, &r, spec(&keys, None))?;
        }
        let (bounds, _, _) = nodes(&window);
        let wheel = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels {
                x: 0.0,
                y: -top * pitch,
            },
        });
        let _ = send(&mut window, wheel, at(bounds.center()));
        let _ = window.redraw_at(now());
        assert_eq!(scrolled_y(&window)?, top * pitch, "{what}: before");
        let log = rebuilt(&mut window, &r, spec(&turned, chosen.then_some(moved)))?;
        let _ = window.redraw_at(now());
        assert!(log.borrow().is_empty(), "{what}: {:?}", log.borrow());
        assert_eq!(scrolled_y(&window)?, top * pitch, "{what}: after");
        let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
        assert!(send(&mut window, down, away), "{what}: Down");
        assert_eq!(*log.borrow(), vec![Sent::Row(moved + 1)], "{what}: Down");
    }

    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let wait = wait_of(iced_core::time::Duration::from_millis(u64::from(ms)));
    let start = now();
    let (mut window, _) = table_of(&r, spec(&keys, None))?;
    let _ = window.redraw_at(start);
    let cell = cell_at(2)?;
    let _ = send(&mut window, press(), at(cell.center()));
    let _ = send(&mut window, release(), at(cell.center()));
    let _ = rebuilt(&mut window, &r, spec(&keys, Some(2)))?;
    let _ = window.redraw_at(start);
    let log = rebuilt(&mut window, &r, spec(&turned, Some(9)))?;
    let _ = window.redraw_at(start);
    assert_eq!(scrolled_y(&window)?, 0.0, "a wait running: at the reorder");
    let _ = window.redraw_at(start + wait);
    let (_, _, rows) = nodes(&window);
    let row = *rows.get(9).and_then(|row| row.first()).ok_or("no row")?;
    let view = view_of(Layout::new(&window.node)).ok_or("no view")?;
    let needed = row.y + row.height - (view.y + view.height);
    assert!(needed > 0.0, "row 9 below the view");
    assert_eq!(scrolled_y(&window)?, needed, "a wait running: at its end");
    assert!(log.borrow().is_empty(), "{:?}", log.borrow());
    Ok(())
}

/// kde-more.md K292 (M19): Up from a current row disabled later goes to the
/// nearest enabled row above, chosen, from a chosen and an unchosen start:
/// row 5 current, then disabled: Up chooses row 4; with row 4 disabled too,
/// row 3; Down chooses row 6.
#[test]
fn up_from_a_disabled_current_row_goes_to_the_nearest_enabled_above() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let keys: Vec<u32> = (0..12).collect();
    for (named, off, want) in [
        (key::Named::ArrowUp, &[5_usize][..], 4_usize),
        (key::Named::ArrowUp, &[4, 5][..], 3),
        (key::Named::ArrowDown, &[5][..], 6),
    ] {
        for cleared in [false, true] {
            let what = format!("{named:?} past {off:?}, cleared: {cleared}");
            let (mut window, _) = current_at(&r, (&keys, &[]), (5, 0), cleared)?;
            let log = rebuilt(&mut window, &r, keyed(&keys, off, None))?;
            let key = key_event(keyboard::Key::Named(named), None, false);
            assert!(send(&mut window, key, away), "{what}");
            assert_eq!(*log.borrow(), vec![Sent::Row(want)], "{what}");
        }
    }
    Ok(())
}

/// The review's S2 (T1, K274 (1)): where the current cell (3, 2) is lost
/// with its rows, replaced with keys or cut short without them, the
/// window's activation makes (0, 0) current, ringed, and Down then makes
/// (1, 0) current and chooses row 1.
#[test]
fn a_lost_current_cell_leaves_the_first_column_next() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    for with_keys in [true, false] {
        let what = format!("keys {with_keys}");
        let spec = |rows: &[u32]| {
            let spec = keyed(rows, &[], None);
            if with_keys {
                spec
            } else {
                Spec { keys: None, ..spec }
            }
        };
        let (mut window, _) = table_of(&r, spec(&[0, 1, 2, 3, 4, 5]))?;
        let (_, _, rows) = nodes(&window);
        let cell = *rows.get(3).and_then(|row| row.get(2)).ok_or("no cell")?;
        let _ = send(&mut window, press(), at(cell.center()));
        let _ = send(&mut window, release(), at(cell.center()));
        assert_eq!(column_of(&window), Some(2), "{what}");
        let next: &[u32] = if with_keys { &[10, 11, 12] } else { &[0, 1] };
        let log = rebuilt(&mut window, &r, spec(next))?;
        let _ = window.redraw_at(iced_core::time::Instant::now());
        for event in [window::Event::Unfocused, window::Event::Focused] {
            let _ = send(&mut window, Event::Window(event), away);
        }
        assert!(ringed_cell(&mut window, (0, 0), FOCUS_LINE)?, "{what}");
        assert!(send(&mut window, plain_key(key::Named::ArrowDown), away));
        assert_eq!(*log.borrow(), vec![Sent::Row(1)], "{what}");
        assert_eq!(column_of(&window), Some(0), "{what}");
    }
    Ok(())
}

/// Where two rows have one key, or the keys are fewer than the rows, the
/// current cell keeps its row's number as without keys: (2, 2), its row's
/// choice cleared, stays ringed where rows come in before it.
#[test]
fn keys_not_one_a_row_keep_the_current_rows_number() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    for (keys, rows) in [(&[9, 9, 0, 1, 2, 3][..], 6), (&[0, 1, 2, 3][..], 6)] {
        let what = format!("{keys:?}, {rows} rows");
        let (mut window, _) = current_at(&r, (&[0, 1, 2, 3], &[]), (2, 2), true)?;
        let spec = Spec {
            rows,
            ..keyed(keys, &[], None)
        };
        let log = rebuilt(&mut window, &r, spec)?;
        let _ = window.redraw_at(iced_core::time::Instant::now());
        for row in 0..rows {
            let ring = ringed_cell(&mut window, (row, 2), FOCUS_LINE)?;
            assert_eq!(ring, row == 2, "{what}: row {row}");
        }
        assert!(log.borrow().is_empty(), "{what}");
    }
    Ok(())
}

/// With keys a reorder keeps the current cell on its row (K289):
/// (2, 2), its row's choice cleared, is ringed at (1, 2) where the keys
/// turn round, and Down then chooses row 2.
#[test]
fn with_keys_the_current_cell_follows_a_reorder() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let (mut window, _) = current_at(&r, (&[0, 1, 2, 3], &[]), (2, 2), true)?;
    let log = rebuilt(&mut window, &r, keyed(&[3, 2, 1, 0], &[], None))?;
    let _ = window.redraw_at(iced_core::time::Instant::now());
    for row in 0..4 {
        let ring = ringed_cell(&mut window, (row, 2), FOCUS_LINE)?;
        assert_eq!(ring, row == 1, "row {row}");
    }
    let away = mouse::Cursor::Unavailable;
    assert!(send(&mut window, plain_key(key::Named::ArrowDown), away));
    assert_eq!(*log.borrow(), vec![Sent::Row(2)]);
    Ok(())
}

/// The review's minor 1: a press that comes before any redraw after rows
/// were added before the cell pressed makes that cell current, its row's
/// number the new rows': with keys 0 to 2 turned into 9, 0, 1, 2, a press
/// on (2, 1) chooses row 2, and Down then chooses row 3.
#[test]
fn a_press_after_a_change_takes_the_new_rows_number() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let (mut window, _) = table_of(&r, keyed(&[0, 1, 2], &[], None))?;
    tab_in(&mut window);
    let log = rebuilt(&mut window, &r, keyed(&[9, 0, 1, 2], &[], None))?;
    let (_, _, rows) = nodes(&window);
    let cell = *rows.get(2).and_then(|row| row.get(1)).ok_or("no cell")?;
    let _ = send(&mut window, press(), at(cell.center()));
    let _ = send(&mut window, release(), at(cell.center()));
    let away = mouse::Cursor::Unavailable;
    assert!(send(&mut window, plain_key(key::Named::ArrowDown), away));
    assert_eq!(*log.borrow(), vec![Sent::Row(2), Sent::Row(3)]);
    assert_eq!(column_of(&window), Some(1));
    Ok(())
}

/// K275 (6), K277 (the ruling's T6): Control turns the row of the cell it
/// reaches over: from (5, 2) of the chosen row Ctrl+Left makes (5, 1)
/// current and clears the choice, a second Ctrl+Left makes (5, 0) current
/// and chooses row 5, a third at the row's end does nothing; Ctrl+Tab
/// within the chosen row clears the choice; Ctrl+Down chooses the row
/// below; Ctrl+Home from (0, 2) of the chosen row 0 clears it, and Ctrl+End
/// chooses the last row.
#[test]
fn control_turns_the_rows_choice_over() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let keys: Vec<u32> = (0..12).collect();
    let (mut window, log) = current_at(&r, (&keys, &[]), (5, 2), false)?;
    let left = || control_key(key::Named::ArrowLeft);
    assert_eq!(send_told(&mut window, left(), away), (true, 1), "cleared");
    assert!(log.borrow().is_empty());
    assert_eq!(column_of(&window), Some(1));
    let log = rebuilt(&mut window, &r, keyed(&keys, &[], None))?;
    assert_eq!(send_told(&mut window, left(), away), (true, 1));
    assert_eq!(*log.borrow(), vec![Sent::Row(5)], "chosen again");
    assert_eq!(column_of(&window), Some(0));
    let _ = rebuilt(&mut window, &r, keyed(&keys, &[], Some(5)))?;
    assert_eq!(send_told(&mut window, left(), away), (true, 0), "the end");
    let control_tab = tab_with(keyboard::Modifiers::CTRL);
    assert_eq!(send_told(&mut window, control_tab, away), (true, 1));
    assert_eq!(column_of(&window), Some(1), "Ctrl+Tab");
    let log = rebuilt(&mut window, &r, keyed(&keys, &[], Some(5)))?;
    let down = control_key(key::Named::ArrowDown);
    assert_eq!(send_told(&mut window, down, away), (true, 1));
    assert_eq!(*log.borrow(), vec![Sent::Row(6)], "Ctrl+Down");
    let (mut window, log) = current_at(&r, (&keys, &[]), (0, 2), false)?;
    let home = control_key(key::Named::Home);
    assert_eq!(send_told(&mut window, home, away), (true, 1), "Ctrl+Home");
    assert!(log.borrow().is_empty(), "Ctrl+Home");
    assert_eq!(column_of(&window), Some(0), "Ctrl+Home");
    let end = control_key(key::Named::End);
    assert_eq!(send_told(&mut window, end, away), (true, 1), "Ctrl+End");
    assert_eq!(*log.borrow(), vec![Sent::Row(11)], "Ctrl+End");
    Ok(())
}

/// K277: Tab and Shift+Tab pass over a disabled row between others: with
/// row 5 disabled, Tab from (4, 2) makes (6, 0) current and Shift+Tab from
/// there (4, 2), each choosing its row; with row 11 alone disabled, Tab
/// from (10, 2) wraps to (0, 0); with row 0 alone disabled, Shift+Tab from
/// (1, 0) wraps to (11, 2); with rows 0 to 3 and 11 disabled (K275
/// (2)), Tab from (10, 2) and Shift+Tab from (4, 0) are not the table's,
/// the current cell kept.
#[test]
fn tab_passes_over_a_disabled_row() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let keys: Vec<u32> = (0..12).collect();
    let plain = keyboard::Modifiers::default();
    let (mut window, log) = current_at(&r, (&keys, &[5]), (4, 2), false)?;
    assert!(send(&mut window, tab_with(plain), away), "Tab");
    assert_eq!(*log.borrow(), vec![Sent::Row(6)], "Tab");
    assert_eq!(column_of(&window), Some(0), "Tab");
    let log = rebuilt(&mut window, &r, keyed(&keys, &[5], Some(6)))?;
    assert!(send(
        &mut window,
        tab_with(keyboard::Modifiers::SHIFT),
        away
    ));
    assert_eq!(*log.borrow(), vec![Sent::Row(4)], "Shift+Tab");
    assert_eq!(column_of(&window), Some(2), "Shift+Tab");
    let (mut window, log) = current_at(&r, (&keys, &[11]), (10, 2), false)?;
    assert!(send(&mut window, tab_with(plain), away), "the wrap");
    assert_eq!(*log.borrow(), vec![Sent::Row(0)], "the wrap");
    let (mut window, log) = current_at(&r, (&keys, &[0]), (1, 0), false)?;
    let back = tab_with(keyboard::Modifiers::SHIFT);
    assert!(send(&mut window, back, away), "the wrap back");
    assert_eq!(*log.borrow(), vec![Sent::Row(11)], "the wrap back");
    assert_eq!(column_of(&window), Some(2), "the wrap back");
    let off = [0, 1, 2, 3, 11];
    for (row, column, back) in [(10, 2, false), (4, 0, true)] {
        let (mut window, log) = current_at(&r, (&keys, &off), (row, column), false)?;
        let tab = tab_with(if back {
            keyboard::Modifiers::SHIFT
        } else {
            plain
        });
        assert_eq!(send_told(&mut window, tab, away), (false, 0), "{row}");
        assert!(log.borrow().is_empty(), "{row}");
        assert_eq!(column_of(&window), Some(column), "{row}");
    }
    Ok(())
}

/// kde-more.md K291 (M17, M18): Tab and Shift+Tab beside several disabled
/// rows: rows 5 and 6 disabled, Tab from (4, 2) to (7, 0) and Shift+Tab
/// from (7, 0) to (4, 2); rows 5 to 7, Tab to (8, 0) and Shift+Tab from
/// (8, 0) to (4, 2); rows 10 and 11, Tab from (9, 2) wraps to (0, 0); rows
/// 0 and 1, Shift+Tab from (2, 0) wraps to (11, 2); each choosing its row.
/// Shift+Tab from (0, 0) with row 11 alone or rows 10 and 11 disabled, and
/// Tab from (11, 2) with rows 0 and 1, leave the table, the cell kept.
#[test]
fn tab_passes_over_several_disabled_rows() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let keys: Vec<u32> = (0..12).collect();
    let tab = |back: bool| {
        tab_with(if back {
            keyboard::Modifiers::SHIFT
        } else {
            keyboard::Modifiers::default()
        })
    };
    for (off, from, back, to) in [
        (
            &[5_usize, 6][..],
            (4_usize, 2_usize),
            false,
            (7_usize, 0_usize),
        ),
        (&[5, 6], (7, 0), true, (4, 2)),
        (&[5, 6, 7], (4, 2), false, (8, 0)),
        (&[5, 6, 7], (8, 0), true, (4, 2)),
        (&[10, 11], (9, 2), false, (0, 0)),
        (&[0, 1], (2, 0), true, (11, 2)),
    ] {
        let what = format!("{off:?} from {from:?}, back: {back}");
        let (mut window, log) = current_at(&r, (&keys, off), from, false)?;
        assert!(send(&mut window, tab(back), away), "{what}");
        assert_eq!(*log.borrow(), vec![Sent::Row(to.0)], "{what}");
        assert_eq!(column_of(&window), Some(to.1), "{what}");
    }
    for (off, from, back) in [
        (&[11_usize][..], (0_usize, 0_usize), true),
        (&[10, 11], (0, 0), true),
        (&[0, 1], (11, 2), false),
    ] {
        let what = format!("{off:?} from {from:?}, back: {back}");
        let (mut window, log) = current_at(&r, (&keys, off), from, false)?;
        assert_eq!(
            send_told(&mut window, tab(back), away),
            (false, 0),
            "{what}"
        );
        assert!(log.borrow().is_empty(), "{what}");
        assert_eq!(column_of(&window), Some(from.1), "{what}");
    }
    Ok(())
}

/// kde-more.md K290 (M15): Control with Page Down and Page Up goes and
/// chooses as without Control, from (5, 1), chosen or not.
#[test]
fn control_with_the_page_keys_goes_as_without() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let keys: Vec<u32> = (0..12).collect();
    for named in [key::Named::PageDown, key::Named::PageUp] {
        for cleared in [false, true] {
            let what = format!("{named:?}, cleared: {cleared}");
            let mut reached = Vec::new();
            for event in [plain_key(named), control_key(named)] {
                let (mut window, _) = current_at(&r, (&keys, &[]), (5, 0), cleared)?;
                let log = rebuilt(&mut window, &r, keyed(&keys, &[], (!cleared).then_some(5)))?;
                let right = plain_key(key::Named::ArrowRight);
                let _ = send(&mut window, right, away);
                log.borrow_mut().clear();
                assert!(send(&mut window, event, away), "{what}");
                reached.push((log.borrow().clone(), column_of(&window)));
            }
            let [plain, control] = reached.as_slice() else {
                return Err("two runs".into());
            };
            assert_eq!(plain.0.len(), 1, "{what}");
            assert_eq!(plain.1, Some(1), "{what}");
            assert_eq!(plain, control, "{what}");
        }
    }
    Ok(())
}

/// K275 (2): with rows 0 to 3 and 11 disabled, from (8, 0) of the chosen
/// row 8, Page Up and Ctrl+Home make (4, 0) current, Page Down (10, 0),
/// Ctrl+End (10, 2), each choosing its row; Home and End stay in row 8.
#[test]
fn page_and_control_keys_stop_short_of_disabled_rows() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let keys: Vec<u32> = (0..12).collect();
    let off = [0, 1, 2, 3, 11];
    for (key, want, column) in [
        (plain_key(key::Named::PageUp), vec![Sent::Row(4)], 0),
        (control_key(key::Named::Home), vec![Sent::Row(4)], 0),
        (plain_key(key::Named::PageDown), vec![Sent::Row(10)], 0),
        (control_key(key::Named::End), vec![Sent::Row(10)], 2),
        (plain_key(key::Named::End), vec![], 2),
    ] {
        let what = format!("{key:?}");
        let (mut window, log) = current_at(&r, (&keys, &off), (8, 0), false)?;
        assert!(send(&mut window, key, away), "{what}");
        assert_eq!(*log.borrow(), want, "{what}");
        assert_eq!(column_of(&window), Some(column), "{what}");
    }
    Ok(())
}

/// The colour of kde-breeze's ring round a disabled current item:
/// `list.item_focus` asked with `FOCUSED` and `DISABLED` (kde-more.md K275
/// (1), (5)).
const DISABLED_FOCUS_DARK: Color = Color::from_rgb8(0x22, 0x25, 0x28);
const DISABLED_FOCUS_LIGHT: Color = Color::from_rgb8(0xfa, 0xfc, 0xfe);

/// K275 (5), K277: a current row disabled later stays current, its cell
/// ringed in `list.item_focus` asked with `DISABLED` (kde-breeze #222528
/// dark, #fafcfe light), chosen before or not; Space, Ctrl+Space, Left,
/// Right, Home and End send nothing and leave the cell, the table taking
/// them; Down chooses the row below, and Tab passes over the rest of the
/// row to the next row's first cell.
#[test]
fn a_current_row_disabled_later_stays_current() -> TestResult {
    let light = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let dark = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    let keys = [0, 1, 2, 3, 4];
    for (r, ring) in [(dark, DISABLED_FOCUS_DARK), (light, DISABLED_FOCUS_LIGHT)] {
        for cleared in [false, true] {
            let what = format!("{ring:?}, cleared {cleared}");
            let (mut window, _) = current_at(&r, (&keys, &[]), (2, 2), cleared)?;
            let selected = (!cleared).then_some(2);
            let log = rebuilt(&mut window, &r, keyed(&keys, &[2], selected))?;
            assert!(ringed_cell(&mut window, (2, 2), ring)?, "{what}");
            let space = key_event(keyboard::Key::Named(key::Named::Space), Some(" "), false);
            for key in [
                space,
                control_space(),
                plain_key(key::Named::ArrowLeft),
                plain_key(key::Named::ArrowRight),
                plain_key(key::Named::Home),
                plain_key(key::Named::End),
            ] {
                let told = send_told(&mut window, key.clone(), away);
                assert_eq!(told, (true, 0), "{what}: {key:?}");
                assert_eq!(column_of(&window), Some(2), "{what}: {key:?}");
            }
            assert!(log.borrow().is_empty(), "{what}");
            assert!(send(&mut window, plain_key(key::Named::ArrowDown), away));
            assert_eq!(*log.borrow(), vec![Sent::Row(3)], "{what}");
            let (mut window, _) = current_at(&r, (&keys, &[]), (2, 2), cleared)?;
            let log = rebuilt(&mut window, &r, keyed(&keys, &[2], selected))?;
            let plain = keyboard::Modifiers::default();
            assert!(send(&mut window, tab_with(plain), away), "{what}");
            assert_eq!(*log.borrow(), vec![Sent::Row(3)], "{what}: Tab");
            assert_eq!(column_of(&window), Some(0), "{what}: Tab");
        }
    }
    Ok(())
}

/// The ruling's T1 and D2 (K275 (2): KDE's table makes no cell current
/// here, a defect not copied): with row 0 disabled, Tab makes (1, 0)
/// current, unselected, ringed, and Down then chooses row 2; after a press
/// on row 0 with none current, Down makes (1, 0) current and chooses row 1
/// (K277: as KDE's list does).
#[test]
fn a_disabled_first_row_gives_the_focus_to_the_next() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    let (mut window, log) = table_of(&r, keyed(&[0, 1, 2], &[0], None))?;
    tab_in(&mut window);
    assert!(ringed_cell(&mut window, (1, 0), FOCUS_LINE)?, "Tab");
    assert!(send(&mut window, plain_key(key::Named::ArrowDown), away));
    assert_eq!(*log.borrow(), vec![Sent::Row(2)], "Down after Tab");
    let (mut window, log) = table_of(&r, keyed(&[0, 1, 2], &[0], None))?;
    let (_, _, rows) = nodes(&window);
    let cell = rows.first().and_then(|row| row.first()).ok_or("no cell")?;
    let _ = send(&mut window, press(), at(cell.center()));
    let _ = send(&mut window, release(), at(cell.center()));
    assert!(send(&mut window, plain_key(key::Named::ArrowDown), away));
    assert_eq!(*log.borrow(), vec![Sent::Row(1)], "Down after the press");
    Ok(())
}

/// K276 (3): with (1, 2) current, chosen or not, a press on a disabled row
/// sends nothing and keeps the cell, ringed where unchosen; Down then
/// chooses row 2 in column 2.
#[test]
fn a_press_on_a_disabled_row_keeps_the_current_cell() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    for cleared in [false, true] {
        let (mut window, log) = current_at(&r, (&[0, 1, 2, 3], &[3]), (1, 2), cleared)?;
        let (_, _, rows) = nodes(&window);
        let cell = rows.get(3).and_then(|row| row.get(1)).ok_or("no cell")?;
        let point = cell.center();
        assert_eq!(send_told(&mut window, press(), at(point)).1, 0, "{cleared}");
        let _ = send(&mut window, release(), at(point));
        if cleared {
            assert!(ringed_cell(&mut window, (1, 2), FOCUS_LINE)?, "ringed");
        }
        assert!(send(&mut window, plain_key(key::Named::ArrowDown), away));
        assert_eq!(*log.borrow(), vec![Sent::Row(2)], "{cleared}");
        assert_eq!(column_of(&window), Some(2), "{cleared}");
    }
    Ok(())
}

/// K275 (1): a disabled row named as chosen is not drawn chosen: its cells
/// are drawn as with nothing chosen.
#[test]
fn a_disabled_row_named_chosen_is_not_drawn_so() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    let mut seen = Vec::new();
    for selected in [Some(1), None] {
        let (mut window, _) = table_of(&r, keyed(&[0, 1, 2], &[1], selected))?;
        let (_, _, rows) = nodes(&window);
        let row = rows.get(1).ok_or("no row")?;
        let shot = shot_at(&mut window, away);
        seen.push(inside_cells(&window, &shot, row));
    }
    assert_eq!(seen.first(), seen.get(1));
    Ok(())
}

/// K273 (3): from right to left the keys follow the screen: after Tab made
/// (0, 0) current, Left makes (0, 1) current, then Right (0, 0); Right first
/// changes nothing, then Left makes (0, 1) current; Home then (0, 0) and
/// End (0, 2).
#[test]
fn right_to_left_the_side_keys_follow_the_screen() -> TestResult {
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::dark().with_direction(Direction::Rtl));
    let away = mouse::Cursor::Unavailable;
    let key = |named| key_event(keyboard::Key::Named(named), None, false);
    let (left, right) = (key::Named::ArrowLeft, key::Named::ArrowRight);
    for (keys, want) in [
        (vec![left, right], vec![1, 0]),
        (
            vec![right, left, key::Named::Home, key::Named::End],
            vec![0, 1, 0, 2],
        ),
    ] {
        let (mut window, _) = table_of(&rtl, three_columns())?;
        tab_in(&mut window);
        let columns: Vec<Option<usize>> = keys
            .iter()
            .map(|named| {
                let _ = send(&mut window, key(*named), away);
                column_of(&window)
            })
            .collect();
        let want: Vec<Option<usize>> = want.into_iter().map(Some).collect();
        assert_eq!(columns, want, "{keys:?}");
    }
    Ok(())
}

/// A table of five rows and three columns, row 1 disabled, the row at
/// `selected` chosen.
fn row_1_disabled(selected: Option<usize>) -> Spec {
    Spec {
        rows: 5,
        selected,
        disabled_rows: vec![1],
        ..three_columns()
    }
}

/// K274 (6): in a table whose row 1 is disabled, after Tab made (0, 0)
/// current, Down makes (2, 0) current and chooses row 2, past row 1, and Up
/// from there chooses row 0; after a press on row 2, Up chooses row 0 and
/// a second Up does nothing, the table taking it. Tab and Shift+Tab pass
/// over the row's cells too (K277): from (0, 2) Tab makes (2, 0) current,
/// choosing row 2, and Shift+Tab (0, 2) again, choosing row 0.
#[test]
fn the_keys_pass_over_a_disabled_row() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let key = |named| key_event(keyboard::Key::Named(named), None, false);
    let (up, down) = (key::Named::ArrowUp, key::Named::ArrowDown);
    let (mut window, log) = table_of(&r, row_1_disabled(None))?;
    tab_in(&mut window);
    assert!(send(&mut window, key(down), away), "Down");
    assert_eq!(*log.borrow(), vec![Sent::Row(2)], "Down");
    let log = rebuilt(&mut window, &r, row_1_disabled(Some(2)))?;
    assert!(send(&mut window, key(up), away), "Up");
    assert_eq!(*log.borrow(), vec![Sent::Row(0)], "Up");
    let (mut window, log) = table_of(&r, row_1_disabled(None))?;
    let (_, _, rows) = nodes(&window);
    let pressed = rows.get(2).and_then(|row| row.first()).ok_or("no cell")?;
    let _ = send(&mut window, press(), at(pressed.center()));
    let _ = send(&mut window, release(), at(pressed.center()));
    assert_eq!(*log.borrow(), vec![Sent::Row(2)], "the press");
    let log = rebuilt(&mut window, &r, row_1_disabled(Some(2)))?;
    assert!(send(&mut window, key(up), away), "Up after the press");
    assert_eq!(*log.borrow(), vec![Sent::Row(0)], "Up after the press");
    let log = rebuilt(&mut window, &r, row_1_disabled(Some(0)))?;
    assert!(send(&mut window, key(up), away), "a second Up");
    assert!(log.borrow().is_empty(), "a second Up");
    let (mut window, log) = table_of(&r, row_1_disabled(None))?;
    tab_in(&mut window);
    let plain = keyboard::Modifiers::default();
    for _ in 0..2 {
        let _ = send(&mut window, tab_with(plain), away);
    }
    assert_eq!(column_of(&window), Some(2), "(0, 2)");
    log.borrow_mut().clear();
    assert!(send(&mut window, tab_with(plain), away), "Tab");
    assert_eq!(*log.borrow(), vec![Sent::Row(2)], "Tab");
    assert_eq!(column_of(&window), Some(0), "Tab");
    assert!(send(
        &mut window,
        tab_with(keyboard::Modifiers::SHIFT),
        away
    ));
    assert_eq!(*log.borrow(), vec![Sent::Row(2), Sent::Row(0)], "Shift+Tab");
    assert_eq!(column_of(&window), Some(2), "Shift+Tab");
    Ok(())
}

/// K274 (6): a press on a disabled row gives the table the focus with no
/// cell current and chooses nothing: kde-breeze dark rings no cell.
#[test]
fn a_press_on_a_disabled_row_chooses_nothing() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    let (mut window, log) = table_of(&r, row_1_disabled(None))?;
    let (_, _, rows) = nodes(&window);
    let pressed = rows.get(1).and_then(|row| row.get(1)).ok_or("no cell")?;
    let _ = send(&mut window, press(), at(pressed.center()));
    let _ = send(&mut window, release(), at(pressed.center()));
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    assert!(log.borrow().is_empty(), "{:?}", log.borrow());
    let shot = shot_at(&mut window, away);
    for (i, row) in rows.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            assert!(!ringed(&window, &shot, *cell, FOCUS_LINE), "({i}, {j})");
        }
    }
    Ok(())
}

/// The pixels of a shot inside the cells of `row`, 1 in from each side.
fn inside_cells(window: &Window<'_>, shot: &[u8], row: &[Rectangle]) -> Vec<Option<[u8; 3]>> {
    let mut pixels = Vec::new();
    for cell in row {
        let (x0, y0) = (cell.x.ceil() as u32 + 1, cell.y.ceil() as u32 + 1);
        let (x1, y1) = (
            (cell.x + cell.width).floor() as u32,
            (cell.y + cell.height).floor() as u32,
        );
        for y in y0..y1.saturating_sub(1) {
            for x in x0..x1.saturating_sub(1) {
                pixels.push(px(window, shot, x as f32, y as f32));
            }
        }
    }
    pixels
}

/// A disabled row's cells are drawn as a disabled table's, their part,
/// highlight and label asked with `DISABLED`: in kde-breeze dark, inside
/// their grid lines, the pixels of row 1 are those of row 1 of the same
/// table made `enabled(false)`, and not those of a table whose rows are
/// all enabled.
#[test]
fn a_disabled_rows_cells_are_drawn_as_a_disabled_tables() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    let mut seen = Vec::new();
    for spec in [
        row_1_disabled(None),
        Spec {
            enabled: false,
            ..row_1_disabled(None)
        },
        Spec {
            disabled_rows: Vec::new(),
            ..row_1_disabled(None)
        },
    ] {
        let (mut window, _) = table_of(&r, spec)?;
        let (_, _, rows) = nodes(&window);
        let row = rows.get(1).ok_or("no row")?;
        let shot = shot_at(&mut window, away);
        seen.push(inside_cells(&window, &shot, row));
    }
    let [off, disabled, enabled] = seen.as_slice() else {
        return Err("three tables".into());
    };
    crate::widgets::list::tests::assert_same_ink(off, disabled, enabled)
}

/// The cells of a disabled row are dimmed once, as a list's row
/// (`list::tests::a_disabled_row_is_dimmed_once`), in an enabled table and
/// in a disabled one, the selected row too.
#[test]
fn a_disabled_rows_cells_are_dimmed_once() -> TestResult {
    for (what, r, dim) in dimming() {
        for enabled in [true, false] {
            let rows = (0..3)
                .map(|_| vec![El::new(Swatch(16.0)), El::new(Swatch(16.0))])
                .collect();
            let columns = vec![Column::new(label("Name")), Column::new(label("Size"))];
            let table = Table::new(&r, columns, rows, Some(0), |_| ())?
                .enabled(enabled)
                .stripes(false)
                .disabled_rows([1]);
            let mut window = Window::new(table.into(), SIZE)?;
            let (_, _, rows) = nodes(&window);
            let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
            for (i, cells) in rows.iter().enumerate() {
                let mut flags = WidgetState::UNFOCUSED_VIEW;
                if i == 0 {
                    flags |= WidgetState::SELECTED;
                }
                let disabled = !enabled || i == 1;
                if disabled {
                    flags |= WidgetState::DISABLED;
                }
                let color = text_color_of(&r.list.item_label(flags)).ok_or("no label colour")?;
                for (column, cell) in cells.iter().enumerate() {
                    let row = r.list.row(WidgetState::NONE);
                    let [_, _, _, left] = crate::padding_of(&row);
                    let at = Rectangle {
                        x: cell.x + left.unwrap_or_default(),
                        y: cell.center_y() - 8.0,
                        width: 16.0,
                        height: 16.0,
                    };
                    let what = format!("{what}, the table enabled {enabled}, ({i}, {column})");
                    let dim = dim.filter(|_| disabled);
                    let paint = (color, dim, window_under(&r, enabled));
                    assert_dimmed_once((&window, &shot), (at, at), paint, &what)?;
                }
            }
        }
    }
    Ok(())
}

/// The titles of a disabled table are dimmed once, as its cells are, and
/// those of an enabled one are not.
#[test]
fn a_disabled_tables_titles_are_dimmed_once() -> TestResult {
    for (what, r, dim) in dimming() {
        for enabled in [true, false] {
            let swatch = || El::new(Swatch(16.0));
            let columns = vec![Column::new(swatch()), Column::new(swatch())];
            let rows = vec![vec![label("Longer"), label("Longer")]];
            let table = Table::new(&r, columns, rows, None, |_| ())?.enabled(enabled);
            // On the theme's window, over which its parts are faded.
            let ground = (r.colors.window.background.map(crate::to_color)).ok_or("no window")?;
            let page = iced_widget::container(Element::from(table))
                .width(SIZE.width)
                .height(SIZE.height)
                .style(move |_: &Theme| iced_widget::container::background(ground));
            let mut window = Window::new(page.into(), SIZE)?;
            let titles: Vec<Rectangle> = Layout::new(&window.node)
                .children()
                .flat_map(|table| table.children())
                .take(2)
                .filter_map(|header| Some(header.children().next()?.bounds()))
                .collect();
            assert_eq!(titles.len(), 2);
            let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
            let mut flags = WidgetState::UNFOCUSED_VIEW;
            if !enabled {
                flags |= WidgetState::DISABLED;
            }
            let color = unstated_disabled(&r, dim, |state| r.list.header_label(q(state)))
                .filter(|_| !enabled)
                .or_else(|| text_color_of(&r.list.header_label(q(flags))))
                .ok_or("no title colour")?;
            let dim = dim.filter(|_| !enabled);
            // the header's ground is read past the title, its leading side
            // being the line between two headers where the padding is small
            let title = *titles.get(1).ok_or("no second title")?;
            let past = Rectangle {
                x: title.x + title.width + 4.0,
                ..title
            };
            let what = format!("{what}, the table enabled {enabled}: its title");
            let paint = (color, dim, window_under(&r, enabled));
            assert_dimmed_once((&window, &shot), (past, title), paint, &what)?;
        }
    }
    Ok(())
}

/// The header of a disabled table under adwaita, in its container's colour,
/// is dimmed once with it: over a black window the header, its rest beyond
/// the last section and the container below the rows are one colour, the
/// view's at `colors.disabled_opacity`, and the title is the enabled one's
/// at that opacity. Drawn at the opacity over the dimmed container, the
/// header showed the view's at three quarters.
#[test]
fn a_disabled_tables_header_is_dimmed_once() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.colors.window.background = Some(native_theme::Color::rgb(0.0, 0.0, 0.0));
    let dim = r.colors.disabled_opacity;
    let off = q(WidgetState::DISABLED);
    let fill = |part| crate::fill_of(&part, "fill").map_err(|e| format!("{e:?}"));
    let header = fill(r.list.header(off))?.ok_or("no header fill")?;
    assert_eq!(fill(r.list.container(off))?, Some(header), "the preset's");
    let title = text_color_of(&r.list.header_label(off)).ok_or("no title colour")?;
    let column = Column::new(El::new(Swatch(16.0))).width(Length::Fixed(80.0));
    let rows = vec![vec![label("A")]];
    let table = Table::new(&r, vec![column], rows, None, |_| ())?
        .height(Length::Fixed(150.0))
        .enabled(false);
    let page = iced_widget::container(Element::from(table))
        .width(SIZE.width)
        .height(SIZE.height)
        .style(|_: &Theme| iced_widget::container::background(Color::BLACK));
    let mut window = Window::new(page.into(), SIZE)?;
    let layout = Layout::new(&window.node);
    let table = layout.children().next().ok_or("no table")?;
    let bounds = table.bounds();
    let section = table.children().next().ok_or("no header")?;
    let at_title = section.children().next().ok_or("no title")?.bounds();
    let section = section.bounds();
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    let want = over(Color::BLACK, header.scale_alpha(dim));
    for (what, x, y) in [
        ("the header", at_title.x + 24.0, section.center_y()),
        ("its rest", bounds.x + 150.0, section.center_y()),
        ("the container", bounds.x + 30.0, bounds.y + 130.0),
    ] {
        let got = px(&window, &shot, x, y);
        assert!(near(got, want, 1.0), "{what}: {got:?}, not {want:?}");
    }
    let want = over(Color::BLACK, over(header, title).scale_alpha(dim));
    let got = px(&window, &shot, at_title.center_x(), at_title.center_y());
    assert!(near(got, want, 1.0), "the title: {got:?}, not {want:?}");
    Ok(())
}

/// A header stands over its column where the theme states nothing for it
/// (material-3, ios-13): its title begins where the
/// cells' text does, `list.row(NONE).padding` in, it is no lower than a row
/// may be, and the grid's lines run on through it, one between two titles
/// and one along its foot, in `list.grid_color`.
#[test]
fn a_header_without_a_look_of_its_own_is_laid_as_the_rows() -> TestResult {
    let mut padded = Vec::new();
    for preset in [Preset::Material3, Preset::Ios13] {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&context);
            let what = format!("{preset:?} {:?}", r.context.scheme);
            let header = r.list.header(q(WidgetState::NONE));
            assert_eq!(crate::padding_of(&header), [None; 4], "{what}");
            assert!(!header.stated.contains(PartStated::STROKE), "{what}");
            assert_eq!(r.list.grid_shown, None, "{what}");
            let columns = ["Name", "Size"].map(|title| Column::new(label(title)).width(80.0));
            let columns = columns.into();
            let row = || vec![label("Longer"), label("Longer")];
            let table = Table::new(&r, columns, vec![row(), row()], None, |_| ())?;
            let mut window = Window::new(table.into(), SIZE)?;
            let (_, headers, rows) = nodes(&window);
            let title = Layout::new(&window.node)
                .children()
                .next()
                .and_then(|header| Some(header.children().next()?.bounds()))
                .ok_or("no title")?;
            let (first, cell) = (
                *headers.first().ok_or("no header")?,
                *rows.first().and_then(|row| row.first()).ok_or("no cell")?,
            );
            let part = r.list.row(q(WidgetState::NONE));
            let [_, _, _, left] = crate::padding_of(&part);
            let left = match left {
                Some(left) => left,
                None => ICED_CELL_PADDING.left,
            };
            assert_eq!(first.x, cell.x, "{what}");
            // a title the theme aligns to the centre stands in the middle of
            // the same room
            if r.list.header_align != Some(TitleAlign::Center) {
                assert!(
                    (title.x - first.x - left).abs() < 1e-3,
                    "{what}: the title {title:?} in {first:?}, the rows' padding {left}"
                );
            }
            if left > 0.0 {
                padded.push(preset);
            }
            if let Some(least) = part.min_size[1] {
                assert!(first.height >= least, "{what}: {first:?} under {least}");
            }
            // at 2, where a line of half a pixel, ios-13's, is one
            const SCALE: f32 = 2.0;
            let shot = window.shot_under(SCALE, mouse::Cursor::Unavailable);
            let device = |x: f32, y: f32| {
                let (x, y) = ((x * SCALE).floor(), (y * SCALE).floor());
                window.pixel(&shot, SCALE, x as u32, y as u32)
            };
            let ground = device(first.x + 2.0, first.center_y()).ok_or("no ground")?;
            let [red, green, blue] = ground;
            let grid = over(
                Color::from_rgb8(red, green, blue),
                crate::to_color(r.list.grid_color),
            );
            assert!(!near(Some(ground), grid, 2.0), "{what}: no line to see");
            let between = device(first.x + first.width - 0.25, first.center_y());
            assert!(near(between, grid, 2.0), "{what}: {between:?} between");
            let under = device(first.center_x(), first.y + first.height - 0.25);
            assert!(near(under, grid, 2.0), "{what}: {under:?} at the foot");
        }
    }
    assert!(padded.contains(&Preset::Material3), "{padded:?}");
    Ok(())
}

/// A theme that states neither whether a table's grid is shown nor its
/// width has a line between two
/// columns, `separator.thickness` wide, and none under a row: the rows abut,
/// each as tall as without a grid; `grid(true)` draws the lines under the
/// rows too, as wide.
#[test]
fn an_unstated_grid_is_the_line_between_two_columns() -> TestResult {
    const SCALE: f32 = 2.0;
    for preset in [
        Preset::Windows11,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
        Preset::MacosMonterey,
        Preset::Material3,
    ] {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = native_theme::Theme::preset(preset).resolve(&context);
            let what = format!("{preset:?} {:?}", r.context.scheme);
            (r.list.grid_shown, r.list.grid_width) = (None, None);
            assert_eq!(
                table_look(&r, true)?.grid_width,
                r.separator.thickness,
                "{what}"
            );
            let mut heights = Vec::new();
            for grid in [Some(false), None, Some(true)] {
                let what = format!("{what}, grid {grid:?}");
                let spec = Spec {
                    widths: vec![Length::Fixed(80.0), Length::Fixed(80.0)],
                    stripes: Some(false),
                    grid,
                    ..Spec::default()
                };
                let (mut window, _) = table_of(&r, spec)?;
                let (_, _, rows) = nodes(&window);
                let cell = *rows.first().and_then(|row| row.first()).ok_or("no cell")?;
                heights.push(cell.height);
                let shot = window.shot_under(SCALE, mouse::Cursor::Unavailable);
                let device = |x: f32, y: f32| {
                    let (x, y) = ((x * SCALE).floor(), (y * SCALE).floor());
                    window.pixel(&shot, SCALE, x as u32, y as u32)
                };
                let [red, green, blue] = device(cell.x + 2.0, cell.y + 2.0).ok_or("no ground")?;
                let ground = Color::from_rgb8(red, green, blue);
                let line = over(ground, crate::to_color(r.list.grid_color));
                let between = device(cell.x + cell.width - 0.25, cell.center_y());
                let foot = device(cell.x + 2.0, cell.y + cell.height - 0.25);
                for (at, got, drawn) in [
                    ("between", between, grid != Some(false)),
                    ("under a row", foot, grid == Some(true)),
                ] {
                    let want = if drawn { line } else { ground };
                    assert!(near(got, want, 2.0), "{what}, {at}: {got:?}");
                }
            }
            let [without, unstated, whole] = heights[..] else {
                return Err("three tables".into());
            };
            assert_eq!(unstated, without, "{what}: no line's room");
            assert!(whole >= unstated, "{what}: {heights:?}");
        }
    }
    Ok(())
}

/// Lines half a logical pixel wide are one physical
/// pixel each in their whole colour, in both directions, at every scale
/// stated and at 2 where none is: the one between two columns in a selected
/// row, whose cells' fills do not cover it, and the one at the header's
/// foot, wherever the table lies.
#[test]
fn a_half_pixel_line_is_one_pixel() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let context = ThemeContext::light().with_direction(direction);
        let mut r = half_pixel_lines(&context);
        r.list.grid_color = native_theme::Color::rgb(1.0, 0.0, 0.0);
        let spec = |scale, above| Spec {
            widths: vec![Length::Fixed(80.0), Length::Fixed(80.0)],
            selected: Some(1),
            scale,
            above,
            ..Spec::default()
        };
        let (window, _) = table_of(&r, spec(None, 0.0))?;
        let (_, headers, rows) = nodes(&window);
        let header = *headers.first().ok_or("no header")?;
        let row = rows.get(1).ok_or("no second row")?;
        let from = row.iter().map(|cell| cell.x).fold(f32::INFINITY, f32::min);
        let y = row.first().ok_or("no cell")?.center_y();
        for (stated, scale) in [
            (None, 2.0_f32),
            (Some(0.8), 0.8),
            (Some(1.0), 1.0),
            (Some(1.25), 1.25),
            (Some(1.5), 1.5),
            (Some(2.0), 2.0),
        ] {
            // The tests' renderer, iced_tiny_skia, does not snap a quad: a
            // line the painter does not lay on the pixels has to lie on them.
            let places: &[f32] = match stated {
                Some(_) => &[0.0, 0.4, 0.5, 0.9],
                None => &[0.0, 0.5],
            };
            for &above in places {
                let what = format!("{direction:?} at {scale}, stated {stated:?}, {above} down");
                let (mut window, _) = table_of(&r, spec(stated, above))?;
                let shot = window.shot_under(scale, mouse::Cursor::Unavailable);
                let red = |x: f32, y: f32, rest: u8| {
                    let at = window.pixel(&shot, scale, x as u32, y as u32);
                    matches!(at, Some([r, g, b]) if r > 250 - rest && g < 5 + rest && b < 5 + rest)
                };
                let width = (160.0 * scale) as u16;
                let between = (0..width)
                    .filter(|x| red(from * scale + f32::from(*x), (y + above) * scale, 0))
                    .count();
                assert_eq!(between, 1, "{what}: between the columns");
                // The header's own clip, not snapped here, may cut the
                // line's pixel: up to half of its colour goes.
                let high = ((header.height + 4.0) * scale) as u16;
                let foot = (0..high)
                    .filter(|y| red((header.x + 3.0) * scale, f32::from(*y), 128))
                    .count();
                assert_eq!(foot, 1, "{what}: at the header's foot");
            }
        }
    }
    Ok(())
}

/// ios-13, which states nothing of a table's header, with its lines half a
/// logical pixel wide and a table's
/// grid left unstated: a line between two columns alone.
fn half_pixel_lines(context: &ThemeContext) -> ResolvedTheme {
    let mut r = native_theme::Theme::preset(Preset::Ios13).resolve(context);
    r.separator.thickness = 0.5;
    r.list.grid_shown = None;
    r.list.grid_width = None;
    r
}

/// In a table scrolled sideways a line of half a pixel between two columns
/// stands on one window pixel in the header and in the rows.
#[test]
fn a_scrolled_half_pixel_line_is_one_line_with_the_headers() -> TestResult {
    let mut r = half_pixel_lines(&ThemeContext::light());
    let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
    r.list.grid_color = red;
    for scale in [0.8_f32, 1.25, 1.5] {
        for by in [1.0_f32, 2.0, 3.0, 4.0] {
            let what = format!("at {scale}, scrolled {by}");
            let spec = Spec {
                widths: vec![Length::Fixed(200.0), Length::Fixed(200.0)],
                selected: Some(1),
                scale: Some(scale),
                ..Spec::default()
            };
            let (mut window, _) = table_of(&r, spec)?;
            let (table, headers, rows) = nodes(&window);
            let header = *headers.first().ok_or("no header")?;
            let row = rows.get(1).ok_or("no second row")?;
            let cell = *row.first().ok_or("no cell")?;
            let _ = send(
                &mut window,
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Pixels { x: -by, y: 0.0 },
                }),
                at(table.center()),
            );
            assert_eq!(scrolled(&window), Some(by), "{what}");
            let shot = window.shot_under(scale, mouse::Cursor::Unavailable);
            let lines = |y: f32| -> Vec<u16> {
                let y = (y * scale) as u32;
                (0..(SIZE.width * scale) as u16)
                    .filter(|x| {
                        let at = window.pixel(&shot, scale, u32::from(*x), y);
                        matches!(at, Some([r, g, b]) if r > 250 && g < 5 && b < 5)
                    })
                    .collect()
            };
            let between = lines(cell.center_y());
            assert_eq!(between.len(), 1, "{what}: {between:?}");
            assert_eq!(lines(header.center_y()), between, "{what}: the header's");
        }
    }
    Ok(())
}

/// K276 (1): with (2, 1) current a press on a column header changes
/// nothing: from the chosen row nothing is sent and Down then chooses row
/// 3 in column 1; from the cleared choice (2, 1) stays current and ringed,
/// and Down chooses row 3 likewise.
#[test]
fn a_press_on_the_header_keeps_the_current_cell() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    let spec = |selected| Spec {
        rows: 5,
        selected,
        deselect: true,
        ..three_columns()
    };
    let down = || key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    for cleared in [false, true] {
        let what = format!("cleared {cleared}");
        let (mut window, _) = table_of(&r, spec(None))?;
        let (_, headers, rows) = nodes(&window);
        let cell = *rows.get(2).and_then(|row| row.get(1)).ok_or("no cell")?;
        let header = headers.first().ok_or("no header")?.center();
        let _ = send(&mut window, press(), at(cell.center()));
        let _ = send(&mut window, release(), at(cell.center()));
        let mut log = rebuilt(&mut window, &r, spec(Some(2)))?;
        if cleared {
            let _ = send(&mut window, control_space(), away);
            log = rebuilt(&mut window, &r, spec(None))?;
        }
        log.borrow_mut().clear();
        let _ = send(&mut window, press(), at(header));
        let _ = send(&mut window, release(), at(header));
        assert_eq!(*log.borrow(), vec![Sent::Sort(0)], "{what}");
        log.borrow_mut().clear();
        assert_eq!(column_of(&window), Some(1), "{what}");
        let shot = shot_at(&mut window, away);
        assert_eq!(ringed(&window, &shot, cell, FOCUS_LINE), cleared, "{what}");
        assert!(send(&mut window, down(), away), "{what}");
        assert_eq!(*log.borrow(), vec![Sent::Row(3)], "{what}");
        assert_eq!(column_of(&window), Some(1), "{what}");
    }
    Ok(())
}

/// A control in a row the application disables later loses the focus at
/// the next frame, as a control in a disabled table does: a field focused
/// in a cell of row 0 asks for the input method no more once its row is
/// disabled, nor once the row is enabled again.
#[test]
fn a_control_in_a_row_disabled_later_loses_the_focus() -> TestResult {
    use crate::widgets::text_field::tests::InputMethodShown;
    const FIELD: &str = "field";
    let r = kde();
    let view = |disabled: Vec<usize>| -> Mapped<El<'static>> {
        let field = iced_widget::text_input("", "").id(FIELD).on_input(|_| ());
        let rows = vec![vec![field.into()], vec![label("Cell")]];
        Ok(
            Table::new(&r, vec![Column::new(label("Name"))], rows, None, |_| ())?
                .disabled_rows(disabled)
                .id(widget::Id::new(ID))
                .into(),
        )
    };
    let shown = |window: &mut Window<'_>| {
        window
            .redraw_at(iced_core::time::Instant::now())
            .input_method
    };
    let mut window = Window::new(view(Vec::new())?, SIZE)?;
    window.focus(FIELD);
    assert_eq!(shown(&mut window), InputMethodShown::Enabled, "focused");
    window.rebuild(view(vec![0])?);
    assert_eq!(shown(&mut window), InputMethodShown::Disabled, "disabled");
    window.rebuild(view(Vec::new())?);
    assert_eq!(shown(&mut window), InputMethodShown::Disabled, "again");
    Ok(())
}

/// From right to left a header's separators lie where `QHeaderView` draws
/// them (probe G10, K454): sections 102 and 97 wide in a header 260
/// wide at window x 10 and 13, mirrored to 158 and 61 in it; the line
/// between them on 159 (169 at 10 at scale 1), below 1 on floor(s × 169)
/// and floor(s × 172) except where that column lies left of the rect's
/// device span (0.5 and 0.75 at 10, 0.8 and 0.9 at 13), the last
/// section's on 61 (71 at 10) at every scale to 1; at 2 each half a
/// logical pixel left, cut to the rect: the outer on device 141 to 142,
/// the inner on 338 alone (at 10).
#[test]
fn a_headers_separators_from_right_to_left_lie_where_qheaderview_draws_them() {
    let device = |x: f32, scale: f32| (f64::from(scale) * f64::from(x)).floor() as i32;
    for (at, gone) in [(10.0_f32, [0.75_f32, 0.5]), (13.0, [0.9, 0.8])] {
        let first = Rectangle::new(Point::new(at + 158.0, 0.0), Size::new(102.0, 30.0));
        let second = Rectangle::new(Point::new(at + 61.0, 0.0), Size::new(97.0, 30.0));
        for scale in [1.0_f32, 0.9, 0.8, 0.75, 0.7, 0.6, 0.5] {
            crate::scale::with_qt_scale(Some(scale), || {
                let inner = section_line_at(first, 1.0, true, true, true);
                if gone.contains(&scale) {
                    assert_eq!(inner, None, "at {at}, {scale}");
                } else {
                    let (x, width, pen) = inner.unwrap_or((f32::NAN, 0.0, PenAt::Middle));
                    assert_eq!((width, pen), (1.0, PenAt::Drawn), "at {at}, {scale}");
                    assert_eq!(
                        device(x, scale),
                        device(at + 159.0, scale),
                        "at {at}, {scale}"
                    );
                }
                let outer = section_line_at(second, 1.0, true, false, true);
                assert_eq!(
                    outer,
                    Some((at + 61.0, 1.0, PenAt::Drawn)),
                    "at {at}, {scale}"
                );
            });
        }
    }
    let first = Rectangle::new(Point::new(168.0, 0.0), Size::new(102.0, 30.0));
    let second = Rectangle::new(Point::new(71.0, 0.0), Size::new(97.0, 30.0));
    crate::scale::with_scale(Some(2.0), || {
        let device = |(x, width, _): (f32, f32, PenAt)| (2.0 * x, 2.0 * (x + width));
        assert_eq!(
            section_line_at(second, 1.0, true, false, true).map(device),
            Some((141.0, 143.0)),
            "the outer line at 2"
        );
        assert_eq!(
            section_line_at(first, 1.0, true, true, true).map(device),
            Some((338.0, 339.0)),
            "the inner line at 2"
        );
    });
}

/// K152: a hovered section's separator and bottom line are
/// `list.header_separator(HOVER)` and `list.header(HOVER)`'s line over that
/// section's own fill, #b2c5ce light and #566a76 dark (measured), the
/// resting section's beside it over the resting fill.
#[test]
fn a_hovered_sections_lines_lie_over_its_own_fill() -> TestResult {
    for (context, measured) in [
        (ThemeContext::light(), Color::from_rgb8(0xb2, 0xc5, 0xce)),
        (ThemeContext::dark(), Color::from_rgb8(0x56, 0x6a, 0x76)),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let spec = Spec {
            widths: vec![Length::Fixed(100.0), Length::Fixed(100.0)],
            ..Spec::default()
        };
        let (mut window, _) = table_of(&r, spec)?;
        let (_, headers, _) = nodes(&window);
        let (first, second) = (
            *headers.first().ok_or("no header")?,
            *headers.get(1).ok_or("no second header")?,
        );
        let hovered = WidgetState::HOVER;
        let separator = over(
            fill(&r.list.header(q(hovered)))?,
            fill(&r.list.header_separator(q(hovered)))?,
        );
        let rest = over(
            fill(&r.list.header(q(WidgetState::NONE)))?,
            fill(&r.list.header_separator(q(WidgetState::NONE)))?,
        );
        let [red, green, blue, _] = separator.into_rgba8();
        assert!(near(Some([red, green, blue]), measured, 2.0));
        let shot = shot_at(&mut window, at(first.center()));
        let (y, foot) = (first.center_y(), first.y + first.height - 1.0);
        let last = first.x + first.width - 1.0;
        assert!(
            near(px(&window, &shot, last, y), measured, 2.0),
            "{context:?}: the hovered section's separator"
        );
        assert!(
            near(px(&window, &shot, first.center_x(), foot), measured, 2.0),
            "{context:?}: the hovered section's bottom line"
        );
        assert!(
            near(px(&window, &shot, second.center_x(), foot), rest, 2.0),
            "{context:?}: the resting section's bottom line"
        );
    }
    Ok(())
}

/// Under the headers of a theme that states no line of the header's
/// (material-3) the line is the stated `list.header_separator(NONE).fill`,
/// as the one between two headers, and the grid's colour where that is
/// unstated.
#[test]
fn the_line_under_the_headers_takes_the_stated_separators_colour() -> TestResult {
    let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
    let separator = ListRule::new()
        .header_separator(native_theme::PartPatch::new().fill(native_theme::Paint::solid(red)));
    let theme = || native_theme::Theme::preset(Preset::Material3);
    let plain = theme().resolve(&ThemeContext::light());
    let stated = theme()
        .with_patch(native_theme::ThemePatch::new().list(separator))
        .resolve(&ThemeContext::light());
    let grid = crate::to_color(plain.list.grid_color);
    for (r, line) in [(&plain, grid), (&stated, crate::to_color(red))] {
        let spec = Spec {
            widths: vec![Length::Fixed(100.0), Length::Fixed(100.0)],
            ..Spec::default()
        };
        let (mut window, _) = table_of(r, spec)?;
        let (_, headers, _) = nodes(&window);
        let first = *headers.first().ok_or("no header")?;
        let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
        let foot = first.y + first.height - 1.0;
        let ground = px(&window, &shot, first.x + 2.0, first.y + 2.0).ok_or("no ground")?;
        let ground = Color::from_rgb8(ground[0], ground[1], ground[2]);
        for (what, x, y) in [
            ("under the headers", first.x + 2.0, foot),
            ("between two", first.x + first.width - 1.0, first.center_y()),
        ] {
            let got = px(&window, &shot, x, y);
            assert!(near(got, over(ground, line), 2.0), "{what}: {got:?}");
        }
    }
    Ok(())
}

/// A theme whose hovered header states a separator of its own: the hovered
/// first section's line between it and the second is that colour, and the
/// line after the hovered last section, the empty rest's own (F5, K429),
/// keeps the rest's resting colour.
#[test]
fn a_hovered_sections_separator_is_its_states_and_the_rests_line_the_rests() -> TestResult {
    let red = native_theme::Paint::solid(native_theme::Color::rgb(1.0, 0.0, 0.0));
    let rule = ListRule::new()
        .states(WidgetState::HOVER)
        .header_separator(native_theme::PartPatch::new().fill(red));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(native_theme::ThemePatch::new().list(rule))
        .resolve(&ThemeContext::light());
    let resting = over(
        fill(&r.list.header(q(WidgetState::NONE)))?,
        fill(&r.list.header_separator(q(WidgetState::NONE)))?,
    );
    let spec = Spec {
        widths: vec![Length::Fixed(100.0), Length::Fixed(100.0)],
        ..Spec::default()
    };
    let (mut window, _) = table_of(&r, spec)?;
    let (_, headers, _) = nodes(&window);
    let (first, second) = (
        *headers.first().ok_or("no header")?,
        *headers.get(1).ok_or("no second header")?,
    );
    let y = first.center_y();
    let between = first.x + first.width - 1.0;
    let after = second.x + second.width;
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    assert!(
        near(px(&window, &shot, after, y), resting, 2.0),
        "at rest, the line after the last section"
    );
    let shot = shot_at(&mut window, at(first.center()));
    assert!(
        near(
            px(&window, &shot, between, y),
            Color::from_rgb(1.0, 0.0, 0.0),
            2.0
        ),
        "the hovered first section's separator"
    );
    let shot = shot_at(&mut window, at(second.center()));
    assert!(
        near(px(&window, &shot, after, y), resting, 2.0),
        "the line after the hovered last section"
    );
    Ok(())
}

/// From right to left `QHeaderView` draws each section's rect one column
/// right of its mirrored place, at W − position − size + 1, and the empty
/// rest up to it (probe G10, K454: sections 102 and 97 in a header 260
/// wide, the first drawn from 159, the rest (0, 0, 62, 30)): the hovered
/// first section's fill starts one column right of its laid-out left edge,
/// the column there keeps the second section's.
#[test]
fn right_to_left_a_section_is_drawn_one_column_right() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let spec = Spec {
        widths: vec![Length::Fixed(102.0), Length::Fixed(97.0)],
        ..Spec::default()
    };
    let (mut window, _) = table_of(&r, spec)?;
    let (_, headers, _) = nodes(&window);
    let (first, second) = (
        *headers.first().ok_or("no header")?,
        *headers.get(1).ok_or("no second header")?,
    );
    assert!(second.x < first.x, "mirrored");
    let hovered = fill(&r.list.header(q(WidgetState::HOVER)))?;
    let rest = fill(&r.list.header(q(WidgetState::NONE)))?;
    assert_ne!(hovered, rest);
    let shot = shot_at(&mut window, at(first.center()));
    let y = first.center_y();
    assert!(
        near(px(&window, &shot, first.x + 2.0, y), hovered, 2.0),
        "the hovered fill inside"
    );
    assert!(
        near(px(&window, &shot, first.x - 1.0, y), rest, 2.0),
        "the second section's fill on the column left of the first's line"
    );
    assert!(
        near(px(&window, &shot, first.x, y), rest, 2.0),
        "the first's laid-out left column the second section's, at rest"
    );
    let shot = shot_at(&mut window, at(second.center()));
    assert!(
        near(px(&window, &shot, second.x + second.width, y), hovered, 2.0),
        "the second section, hovered, reaches one column into the first's place"
    );
    assert!(
        near(px(&window, &shot, second.x + 1.0, y), hovered, 2.0),
        "and starts one column right"
    );
    assert!(
        near(px(&window, &shot, second.x - 1.0, y), rest, 2.0),
        "the column left of its line the rest's, at rest"
    );
    assert!(
        !near(px(&window, &shot, second.x, y), hovered, 2.0),
        "its laid-out left column its line, not its fill"
    );
    Ok(())
}

/// From right to left with no rest, the column left of the sections, drawn
/// one column right, is the header's fill alone from below the frame's
/// rounded corner to the strip's foot, at 1 and at 2 (both its device
/// columns), not the frame's ground and no bottom line under it (K454, a
/// table without a frame: `QHeaderView` fills the strip with
/// `fillRect (0, 0, W, 30)` before its sections, no line; review 30, minor
/// 2).
#[test]
fn right_to_left_with_no_rest_the_first_column_is_the_fill_alone() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let ground = fill(&r.list.header(q(WidgetState::NONE)))?;
    let frame = over(Color::WHITE, fill(&r.list.container(q(WidgetState::NONE)))?);
    let bytes = |c: Color| [c.r, c.g, c.b].map(|c| (c * 255.0).round() as u8);
    assert!(
        !near(Some(bytes(frame)), ground, 1.0),
        "the test tells the two apart"
    );
    for scale in [1.0_f32, 2.0] {
        let columns: Vec<_> = (0..2)
            .map(|i| {
                Column::new(label(if i == 0 { "Name" } else { "Size" })).width(Length::Fixed(100.0))
            })
            .collect();
        let rows = (0..3).map(|_| vec![label("Cell"), label("Cell")]).collect();
        let table: El<'static> = Table::new(&r, columns, rows, None, |_| ())?
            .stretch_last(true)
            .into();
        let mut window = Window::new(crate::widgets::window_scale(Some(scale), table), SIZE)?;
        let (_, headers, _) = nodes(&window);
        let last = *headers.last().ok_or("no header")?;
        let shot = window.shot(scale);
        let pixel = |x: f32, y: f32| window.pixel(&shot, scale, x as u32, y as u32);
        let (top, foot) = (scale * last.y, scale * (last.y + last.height));
        for column in (0..scale as u32).map(|i| scale * last.x + i as f32) {
            for row in ((top + scale) as u32..foot as u32).map(|row| row as f32) {
                let got = pixel(column, row);
                assert!(
                    near(got, ground, 1.0),
                    "at {scale}, ({column}, {row}): {got:?}, not the fill"
                );
            }
        }
        let beside = scale * (last.x + 1.0);
        assert!(
            !(top as u32..foot as u32).all(|row| near(pixel(beside, row as f32), ground, 1.0)),
            "at {scale}: the section's bottom line beside it"
        );
    }
    Ok(())
}

/// At 2 the header's bottom line lies half a logical pixel up, on the two
/// device rows above the header's last, cut to each section, whose last
/// device column it leaves bare, in both directions (K163 left to right:
/// rows 57 and 58 of a header 30 high, row 59 bare, columns 199 and 399
/// bare; K454 right to left: rows 97 and 98 of one ending at 50, the
/// sections drawn one column right, columns 143 and 337 bare).
#[test]
fn at_two_the_headers_bottom_line_lies_half_a_pixel_up_cut_to_each_section() -> TestResult {
    let scale = 2.0_f32;
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        let header = r.list.header(q(WidgetState::NONE));
        let (_, line) = Look::of(&header, "list.header", None)?.without_bottom_line();
        let (width, line) = line.ok_or("no bottom line")?;
        assert_eq!(width, 1.0);
        let ground = fill(&header)?;
        let line = over(ground, line);
        let columns: Vec<_> = (0..2)
            .map(|i| {
                Column::new(label(if i == 0 { "Name" } else { "Size" })).width(Length::Fixed(100.0))
            })
            .collect();
        let rows = (0..3).map(|_| vec![label("Cell"), label("Cell")]).collect();
        let table: El<'static> = Table::new(&r, columns, rows, None, |_| ())?.into();
        let mut window = Window::new(crate::widgets::window_scale(Some(scale), table), SIZE)?;
        let (_, headers, _) = nodes(&window);
        let shot = window.shot(scale);
        let pixel = |x: f32, y: f32| window.pixel(&shot, scale, x as u32, y as u32);
        let shift = if direction == Direction::Rtl {
            1.0
        } else {
            0.0
        };
        for (i, section) in headers.iter().enumerate() {
            let what = format!("{direction:?}, section {i}");
            let bottom = scale * (section.y + section.height);
            let inside = scale * (section.x + shift + 20.0);
            for row in [bottom - 3.0, bottom - 2.0] {
                assert!(
                    near(pixel(inside, row), line, 2.0),
                    "{what}: the line on {row}"
                );
            }
            for row in [bottom - 4.0, bottom - 1.0] {
                assert!(near(pixel(inside, row), ground, 2.0), "{what}: {row} bare");
            }
            let end = scale * (section.x + shift + section.width);
            // The last column of a section with another after it: left to
            // right the first, right to left the second, left of the first.
            // Left to right the separator covers the columns before it.
            if i + usize::from(direction == Direction::Ltr) == 1 {
                assert!(
                    direction == Direction::Ltr || near(pixel(end - 2.0, bottom - 2.0), line, 2.0),
                    "{what}: the line on the column before the last"
                );
                assert!(
                    !near(pixel(end - 1.0, bottom - 2.0), line, 2.0),
                    "{what}: the last column bare"
                );
            }
        }
    }
    Ok(())
}

/// Above 1 a table draws its header's bottom line on the device rows
/// [`bottom_line_at`] gives and no other, the separator above it down to
/// them, in both directions (K721's rule R at 1.25, 1.5, 1.75 and 3).
#[test]
fn above_one_the_headers_bottom_line_is_drawn_on_the_rows_rule_r_gives() -> TestResult {
    for scale in [1.25_f32, 1.5, 1.75, 3.0] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let r = native_theme::Theme::preset(Preset::KdeBreeze)
                .resolve(&ThemeContext::light().with_direction(direction));
            let header = r.list.header(q(WidgetState::NONE));
            let ground = fill(&header)?;
            let (_, line) = Look::of(&header, "list.header", None)?.without_bottom_line();
            let (width, line) = line.ok_or("no bottom line")?;
            let line = over(ground, line);
            let columns: Vec<_> = (0..2)
                .map(|i| {
                    Column::new(label(if i == 0 { "Name" } else { "Size" }))
                        .width(Length::Fixed(100.0))
                })
                .collect();
            let rows = (0..3).map(|_| vec![label("Cell"), label("Cell")]).collect();
            let table: El<'static> = Table::new(&r, columns, rows, None, |_| ())?.into();
            let mut window = Window::new(crate::widgets::window_scale(Some(scale), table), SIZE)?;
            let (_, headers, _) = nodes(&window);
            let shot = window.shot(scale);
            let pixel = |x: f32, y: f32| window.pixel(&shot, scale, x as u32, y as u32);
            let shift = if direction == Direction::Rtl {
                1.0
            } else {
                0.0
            };
            for (i, section) in headers.iter().enumerate() {
                let what = format!("{direction:?} at {scale}, section {i}");
                let drawn = Rectangle {
                    x: section.x + shift,
                    ..*section
                };
                let bottom =
                    crate::scale::with_scale(Some(scale), || bottom_line_at(drawn, width, true))
                        .ok_or("no bottom line drawn")?;
                let (first, end) = (
                    (scale * bottom.y).round(),
                    (scale * (bottom.y + bottom.height)).round(),
                );
                let inside = (scale * (drawn.x + 20.0)).floor();
                for row in (first as u32..end as u32).map(|row| row as f32) {
                    assert!(
                        near(pixel(inside, row), line, 2.0),
                        "{what}: the line on {row}"
                    );
                }
                for row in [first - 1.0, end] {
                    assert!(near(pixel(inside, row), ground, 2.0), "{what}: {row} bare");
                }
            }
        }
    }
    Ok(())
}

/// At 1 and 2, in both directions, a header's line ends where the bottom
/// line under it starts: where the two cross the pixel is the line's colour
/// once, and on the rest's line the rest's own paler bottom line alone; at
/// 2 the device row under both bare (K163 left to right: at 1 column 99
/// rows 0 to 29 #d1d2d2, column 300 row 29 #e6e6e6; at 2 column 198 rows 0
/// to 58 #d1d2d2, row 59 bare, column 599 rows 57 and 58 #e6e6e6; K454
/// right to left: at 1 column 169 row 49 #d1d2d2, 71 #e6e6e6; at 2 column
/// 338 rows 97 and 98 #d1d2d2, 141 and 142 #e6e6e6, row 99 bare).
#[test]
fn where_a_headers_line_crosses_its_bottom_line_the_pixel_is_drawn_once() -> TestResult {
    for scale in [1.0_f32, 2.0] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let r = native_theme::Theme::preset(Preset::KdeBreeze)
                .resolve(&ThemeContext::light().with_direction(direction));
            let ground = fill(&r.list.header(q(WidgetState::NONE)))?;
            let line = over(
                ground,
                fill(&r.list.header_separator(q(WidgetState::NONE)))?,
            );
            let rest = r.list.header_rest(q(WidgetState::NONE));
            let (_, rest_line) = Look::of(&rest, "list.header_rest", None)?.without_bottom_line();
            let (_, rest_line) = rest_line.ok_or("no bottom line on the rest")?;
            let rest_line = over(fill(&rest)?, rest_line);
            let columns: Vec<_> = (0..2)
                .map(|i| {
                    Column::new(label(if i == 0 { "Name" } else { "Size" }))
                        .width(Length::Fixed(100.0))
                })
                .collect();
            let rows = (0..3).map(|_| vec![label("Cell"), label("Cell")]).collect();
            let table: El<'static> = Table::new(&r, columns, rows, None, |_| ())?.into();
            let mut window = Window::new(crate::widgets::window_scale(Some(scale), table), SIZE)?;
            let (_, headers, _) = nodes(&window);
            let (first, second) = (
                *headers.first().ok_or("no header")?,
                *headers.get(1).ok_or("no second header")?,
            );
            let shot = window.shot(scale);
            let pixel = |x: f32, y: f32| window.pixel(&shot, scale, x as u32, y as u32);
            // The device column of each line, as the readings place it.
            let (inner, outer) = if direction == Direction::Rtl {
                (scale * (first.x + 1.0), scale * second.x - (scale - 1.0))
            } else {
                (
                    scale * (first.x + first.width) - scale,
                    scale * (second.x + second.width) - (scale - 1.0),
                )
            };
            let bottom = scale * (first.y + first.height);
            // The bottom line's device rows: the last at 1, the two above
            // the last at 2.
            let on_lines = if scale > 1.0 {
                vec![bottom - 3.0, bottom - 2.0]
            } else {
                vec![bottom - 1.0]
            };
            let above = bottom - 2.0 * scale - 1.0;
            let what = |at: &str| format!("{direction:?} at {scale}: {at}");
            assert!(
                near(pixel(inner, above), line, 2.0),
                "{}",
                what("the inner line above the bottom line")
            );
            assert!(
                near(pixel(outer, above), line, 2.0),
                "{}",
                what("the rest's line above the bottom line")
            );
            for on_line in on_lines {
                assert!(
                    near(pixel(inner, on_line), line, 2.0),
                    "{}",
                    what(&format!(
                        "the inner line on the bottom line's row {on_line}, once"
                    ))
                );
                assert!(
                    near(pixel(outer, on_line), rest_line, 2.0),
                    "{}",
                    what(&format!(
                        "the rest's bottom line alone under the rest's line on {on_line}"
                    ))
                );
            }
            if scale > 1.0 {
                for x in [inner, outer] {
                    assert!(
                        near(pixel(x, bottom - 1.0), ground, 2.0),
                        "{}",
                        what(&format!("column {x} on the last row bare"))
                    );
                }
            }
        }
    }
    Ok(())
}

/// Left to right the line between two sections lies on the first's last
/// column, cut to its rect, and the line after the last section on the
/// header's empty rest's first column, at scale 1 as below it (probe F5,
/// K429; probe H2, K458: sections 102 and 97 from 10 give 111 and 209,
/// from 13 114 and 212; above 1
/// `above_one_a_headers_lines_cover_the_device_pixels_qheaderview_does`).
/// The cut removes the inner line only where the fraction of s × its
/// column and s add up to less than one half (arithmetic from K458's clip:
/// at 0.2 the line of the section from 10 on floor(22.2) lies right of the
/// section's span, which ends on 22).
#[test]
fn a_headers_separators_from_left_to_right_lie_where_qheaderview_draws_them() {
    for (at, inner, outer) in [(10.0_f32, 111.0, 209.0), (13.0, 114.0, 212.0)] {
        let first = Rectangle::new(Point::new(at, 0.0), Size::new(102.0, 30.0));
        let second = Rectangle::new(Point::new(at + 102.0, 0.0), Size::new(97.0, 30.0));
        crate::scale::with_scale(Some(1.0), || {
            assert_eq!(
                section_line_at(first, 1.0, false, true, true),
                Some((inner, 1.0, PenAt::Drawn)),
                "at {at}"
            );
            assert_eq!(
                section_line_at(second, 1.0, false, false, true),
                Some((outer, 1.0, PenAt::Drawn)),
                "at {at}"
            );
        });
    }
    // K163 at 2: sections of 100 from 0, the lines on device 197 to 198 and
    // 397 to 398, the rest's after the third on 599 to 600.
    crate::scale::with_scale(Some(2.0), || {
        let device = |(x, width, _): (f32, f32, PenAt)| (2.0 * x, 2.0 * (x + width));
        for (i, (from, to)) in [(197.0, 199.0), (397.0, 399.0)].into_iter().enumerate() {
            let section = Rectangle::new(Point::new(100.0 * i as f32, 0.0), Size::new(100.0, 30.0));
            assert_eq!(
                section_line_at(section, 1.0, false, true, true).map(device),
                Some((from, to)),
                "the line after section {i} at 2"
            );
        }
        let last = Rectangle::new(Point::new(200.0, 0.0), Size::new(100.0, 30.0));
        assert_eq!(
            section_line_at(last, 1.0, false, false, true).map(device),
            Some((599.0, 601.0)),
            "the rest's line at 2"
        );
    });
    let first = Rectangle::new(Point::new(10.0, 0.0), Size::new(102.0, 30.0));
    for (scale, shown) in [(0.3_f32, true), (0.2, false)] {
        crate::scale::with_qt_scale(Some(scale), || {
            assert_eq!(
                section_line_at(first, 1.0, false, true, true).is_some(),
                shown,
                "at {scale}"
            );
        });
    }
}

/// What a device column of a header's bottom row holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Px {
    /// A section's bottom line or a line between sections, #d1d2d2.
    Line,
    /// The empty rest's own bottom line, #e6e6e6.
    Rest,
    /// The fill, #fcfcfc.
    Bare,
}

/// Above scale 1 a header's lines cover the device pixels `QHeaderView`'s
/// do, by rule R (probe Q29, K721: F5's and G10's header, sections 102
/// and 97 wide in one 260 by 30 at window (10, 20) and (13, 20), left to
/// right and right to left, light, at 1.25, 1.5, 1.75, 2, 3 and 4; the
/// readings of `out_q29_header_*`, each run twice alike): the separators'
/// device columns in the order of x, none for the inner line right to left
/// at 1.5 from 10; the bottom line's device rows; and the bottom row's
/// columns, from the header's first device column to its end, each
/// section's line cut to its rect, the rest's left to right not, its line
/// over the sections'. A separator ends where the bottom line starts.
#[test]
fn above_one_a_headers_lines_cover_the_device_pixels_qheaderview_does() -> TestResult {
    use Px::{Bare, Line, Rest};
    type Case = (
        bool,
        f32,
        f32,
        &'static [(i32, i32)],
        (i32, i32),
        &'static [(i32, i32, Px)],
    );
    #[rustfmt::skip]
    let cases: [Case; 24] = [
        (false, 10.0, 1.25, &[(138, 139), (261, 262)], (61, 62), &[(13, 139, Line), (139, 140, Bare), (140, 261, Line), (261, 337, Rest), (337, 338, Bare)]),
        (false, 10.0, 1.5, &[(166, 167), (313, 314)], (73, 74), &[(15, 167, Line), (167, 168, Bare), (168, 313, Line), (313, 404, Rest), (404, 405, Bare)]),
        (false, 10.0, 1.75, &[(193, 195), (365, 367)], (85, 87), &[(18, 195, Line), (195, 196, Bare), (196, 365, Line), (365, 472, Rest), (472, 473, Bare)]),
        (false, 10.0, 2.0, &[(221, 223), (417, 419)], (97, 99), &[(20, 223, Line), (223, 224, Bare), (224, 417, Line), (417, 539, Rest), (539, 540, Bare)]),
        (false, 10.0, 3.0, &[(332, 335), (626, 629)], (146, 149), &[(30, 335, Line), (335, 336, Bare), (336, 626, Line), (626, 809, Rest), (809, 810, Bare)]),
        (false, 10.0, 4.0, &[(442, 446), (834, 838)], (194, 198), &[(40, 446, Line), (446, 448, Bare), (448, 834, Line), (834, 1078, Rest), (1078, 1080, Bare)]),
        (false, 13.0, 1.25, &[(142, 143), (264, 266)], (61, 62), &[(16, 143, Line), (143, 144, Bare), (144, 264, Line), (264, 341, Rest)]),
        (false, 13.0, 1.5, &[(170, 172), (317, 319)], (73, 74), &[(20, 172, Line), (172, 173, Bare), (173, 317, Line), (317, 409, Rest), (409, 410, Bare)]),
        (false, 13.0, 1.75, &[(199, 200), (370, 372)], (85, 87), &[(23, 200, Line), (200, 201, Bare), (201, 370, Line), (370, 477, Rest), (477, 478, Bare)]),
        (false, 13.0, 2.0, &[(227, 229), (423, 425)], (97, 99), &[(26, 229, Line), (229, 230, Bare), (230, 423, Line), (423, 545, Rest), (545, 546, Bare)]),
        (false, 13.0, 3.0, &[(341, 344), (635, 638)], (146, 149), &[(39, 344, Line), (344, 345, Bare), (345, 635, Line), (635, 818, Rest), (818, 819, Bare)]),
        (false, 13.0, 4.0, &[(454, 458), (846, 850)], (194, 198), &[(52, 458, Line), (458, 460, Bare), (460, 846, Line), (846, 1090, Rest), (1090, 1092, Bare)]),
        (true, 10.0, 1.25, &[(88, 89), (211, 212)], (61, 62), &[(13, 89, Rest), (89, 90, Bare), (90, 338, Line)]),
        (true, 10.0, 1.5, &[(106, 107)], (73, 74), &[(15, 107, Rest), (107, 108, Bare), (108, 253, Line), (253, 254, Bare), (254, 405, Line)]),
        (true, 10.0, 1.75, &[(123, 125), (296, 297)], (85, 87), &[(18, 125, Rest), (125, 126, Bare), (126, 295, Line), (295, 296, Bare), (296, 473, Line)]),
        (true, 10.0, 2.0, &[(141, 143), (338, 339)], (97, 99), &[(20, 143, Rest), (143, 144, Bare), (144, 337, Line), (337, 338, Bare), (338, 540, Line)]),
        (true, 10.0, 3.0, &[(212, 215), (507, 509)], (146, 149), &[(30, 215, Rest), (215, 216, Bare), (216, 506, Line), (506, 507, Bare), (507, 810, Line)]),
        (true, 10.0, 4.0, &[(282, 286), (676, 678)], (194, 198), &[(40, 286, Rest), (286, 288, Bare), (288, 674, Line), (674, 676, Bare), (676, 1080, Line)]),
        (true, 13.0, 1.25, &[(92, 93), (215, 216)], (61, 62), &[(16, 93, Rest), (93, 94, Bare), (94, 214, Line), (214, 215, Bare), (215, 341, Line)]),
        (true, 13.0, 1.5, &[(110, 112), (258, 259)], (73, 74), &[(20, 112, Rest), (112, 113, Bare), (113, 257, Line), (257, 258, Bare), (258, 410, Line)]),
        (true, 13.0, 1.75, &[(129, 130), (301, 302)], (85, 87), &[(23, 130, Rest), (130, 131, Bare), (131, 300, Line), (300, 301, Bare), (301, 478, Line)]),
        (true, 13.0, 2.0, &[(147, 149), (344, 345)], (97, 99), &[(26, 149, Rest), (149, 150, Bare), (150, 343, Line), (343, 344, Bare), (344, 546, Line)]),
        (true, 13.0, 3.0, &[(221, 224), (516, 518)], (146, 149), &[(39, 224, Rest), (224, 225, Bare), (225, 515, Line), (515, 516, Bare), (516, 819, Line)]),
        (true, 13.0, 4.0, &[(294, 298), (688, 690)], (194, 198), &[(52, 298, Rest), (298, 300, Bare), (300, 686, Line), (686, 688, Bare), (688, 1092, Line)]),
    ];
    let header = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light())
        .list
        .header(q(WidgetState::NONE));
    let part = Fitted {
        look: Look::of(&header, "list.header", None)?,
        corners: false,
    };
    assert_eq!(part.look.bottom_line_width(), Some(1.0));
    let rect = |x: f32, width: f32| Rectangle::new(Point::new(x, 20.0), Size::new(width, 30.0));
    for (rtl, at, scale, separators, rows, bottom) in cases {
        let what = format!("{} from {at} at {scale}", if rtl { "rtl" } else { "ltr" });
        let device = |v: f32| (scale * v).round() as i32;
        crate::scale::with_scale(Some(scale), || {
            // The sections as laid (right to left mirrored, drawn one
            // column right), each line with whether a section follows it.
            let lines = if rtl {
                [
                    (rect(at + 61.0, 97.0), false),
                    (rect(at + 158.0, 102.0), true),
                ]
            } else {
                [(rect(at, 102.0), true), (rect(at + 102.0, 97.0), false)]
            };
            let got: Vec<_> = lines
                .iter()
                .filter_map(|&(section, inner)| section_line_at(section, 1.0, rtl, inner, true))
                .map(|(x, width, pen)| {
                    assert_eq!(pen, PenAt::Drawn, "{what}");
                    (device(x), device(x + width))
                })
                .collect();
            assert_eq!(got, separators, "{what}: the separators");
            let foot = above_bottom_line(&part, 50.0, true);
            assert_eq!(device(50.0 - foot), rows.0, "{what}: the separators' foot");
            // Each part's drawn rect, whether its line is cut to it, and
            // what it draws, in the order drawn: the sections, then the
            // rest.
            let parts = if rtl {
                [
                    (rect(at + 159.0, 102.0), true, Line),
                    (rect(at + 62.0, 97.0), true, Line),
                    (rect(at, 62.0), true, Rest),
                ]
            } else {
                [
                    (rect(at, 102.0), true, Line),
                    (rect(at + 102.0, 97.0), true, Line),
                    (rect(at + 199.0, 61.0), false, Rest),
                ]
            };
            let (first, end) = (device(at), device(at + 260.0));
            let mut columns = vec![Bare; (end - first) as usize];
            for (drawn, cut, px) in parts {
                let line = bottom_line_at(drawn, 1.0, cut);
                let line = line.unwrap_or(Rectangle::new(Point::ORIGIN, Size::ZERO));
                assert_eq!(
                    (device(line.y), device(line.y + line.height)),
                    rows,
                    "{what}: the bottom line's rows under {drawn:?}"
                );
                for column in device(line.x).max(first)..device(line.x + line.width).min(end) {
                    if let Some(at) = columns.get_mut((column - first) as usize) {
                        *at = px;
                    }
                }
            }
            let mut read = Vec::with_capacity(columns.len());
            for &(from, to, px) in bottom {
                read.extend((from..to).map(|_| px));
            }
            assert_eq!(columns, read, "{what}: the bottom row from {first}");
        });
    }
    Ok(())
}

/// The header's bottom row as the table draws it, column by column, is
/// G10's right to left from 10 at 1.5 (probe Q29, K721,
/// `out_q29_header_rtl_at10_light_x1.5`: sections 102 and 97 wide in a
/// header 260 by 30 at window (10, 20); device row 73 holds the rest's
/// line #e6e6e6 on columns 15 to 106, the fill #fcfcfc on 107, the
/// sections' line #d1d2d2 on 108 to 252, the fill on 253, the line on 254
/// to 404), so the painter's own arguments (the rects shown, the cut, the
/// rest's extra column right to left) are those rule R was read with.
#[test]
fn right_to_left_at_1_5_the_drawn_bottom_row_is_g10_s() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let columns = vec![
        Column::new(label("Name")).width(Length::Fixed(102.0)),
        Column::new(label("Size")).width(Length::Fixed(97.0)),
    ];
    let rows = (0..3).map(|_| vec![label("Cell"), label("Cell")]).collect();
    let table: El<'static> = Table::new(&r, columns, rows, None, |_| ())?.into();
    let placed: El<'static> = iced_widget::container(table)
        .padding(iced_core::Padding {
            top: 18.0,
            right: 0.0,
            bottom: 0.0,
            left: 8.0,
        })
        .width(Length::Fixed(272.0))
        .into();
    let scale = 1.5_f32;
    let mut window = Window::new(crate::widgets::window_scale(Some(scale), placed), SIZE)?;
    let table = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no table")?;
    let sections: Vec<Rectangle> = table
        .children()
        .take(2)
        .map(|section| section.bounds())
        .collect();
    let left = sections.iter().map(|s| s.x).fold(f32::INFINITY, f32::min);
    let right = sections
        .iter()
        .map(|s| s.x + s.width)
        .fold(f32::NEG_INFINITY, f32::max);
    assert_eq!(
        (left, right, sections.first().map(|s| (s.y, s.height))),
        (71.0, 270.0, Some((20.0, 30.0))),
        "the sections laid as G10's: {sections:?}"
    );
    let shot = window.shot(scale);
    let [line, rest, bare] = [[0xd1, 0xd2, 0xd2], [0xe6, 0xe6, 0xe6], [0xfc, 0xfc, 0xfc]];
    let read = [
        (15, 107, rest),
        (107, 108, bare),
        (108, 253, line),
        (253, 254, bare),
        (254, 405, line),
    ];
    // One step of blending arithmetic is allowed: the columns are the test.
    for (from, to, [r, g, b]) in read {
        for column in from..to {
            let got = window.pixel(&shot, scale, column, 73);
            assert!(
                near(got, Color::from_rgb8(r, g, b), 1.0),
                "column {column} of device row 73: {got:?}, read #{r:02x}{g:02x}{b:02x}"
            );
        }
    }
    Ok(())
}

/// A theme that lays no header line as `QHeaderView` does
/// (`list.header_line_placement` unstated, kde-breeze's lines and colours
/// kept) draws G10's header right to left at 1.5 without K721's cut and
/// K454's column right: device columns 107 and 253 of row 73, the fill
/// #fcfcfc in Qt's bottom row (the cut's bare columns), hold a line there.
#[test]
fn a_header_with_no_placement_stated_has_no_qt_cut_or_shift() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    r.list.header_line_placement = None;
    let columns = vec![
        Column::new(label("Name")).width(Length::Fixed(102.0)),
        Column::new(label("Size")).width(Length::Fixed(97.0)),
    ];
    let rows = (0..3).map(|_| vec![label("Cell"), label("Cell")]).collect();
    let table: El<'static> = Table::new(&r, columns, rows, None, |_| ())?.into();
    let placed: El<'static> = iced_widget::container(table)
        .padding(iced_core::Padding {
            top: 18.0,
            right: 0.0,
            bottom: 0.0,
            left: 8.0,
        })
        .width(Length::Fixed(272.0))
        .into();
    let scale = 1.5_f32;
    let mut window = Window::new(crate::widgets::window_scale(Some(scale), placed), SIZE)?;
    let shot = window.shot(scale);
    let bare = Color::from_rgb8(0xfc, 0xfc, 0xfc);
    for column in [107, 253] {
        let got = window.pixel(&shot, scale, column, 73);
        assert!(
            got.is_some() && !near(got, bare, 1.0),
            "device ({column}, 73): {got:?}, Qt's bare column"
        );
    }
    Ok(())
}

/// The colour probe Q32 read on the device row holding `edge` of a selected
/// odd row of kde-breeze's light table with the grid off, the view without
/// the focus, where the row covers `hundredths` of that device row at
/// `scale`; none where this test states none. The neighbour's plain Base
/// where the device row's centre lies in it, a top edge's tie too (K747,
/// K748, K751); the plain fill at a bottom edge's tie at 1.25 and 1.5
/// (K751); else the tints K748 and K751 quote.
fn q32_light_unfocused(scale: f32, edge: RowEdge, hundredths: u32) -> Option<[u8; 3]> {
    const BASE: [u8; 3] = [0xff, 0xff, 0xff];
    const FILL: [u8; 3] = [0xc2, 0xe0, 0xf5];
    if hundredths < 50 || (hundredths == 50 && edge == RowEdge::Top) {
        return Some(BASE);
    }
    let read: [(f32, RowEdge, u32, [u8; 3]); 12] = [
        (0.9, RowEdge::Top, 70, [0xc5, 0xe1, 0xf5]),
        (0.9, RowEdge::Bottom, 70, [0xc5, 0xe2, 0xf5]),
        (0.9, RowEdge::Top, 90, [0xc4, 0xe0, 0xf5]),
        (0.9, RowEdge::Bottom, 90, [0xc5, 0xe1, 0xf5]),
        (0.75, RowEdge::Top, 75, [0xc7, 0xe1, 0xf5]),
        (0.75, RowEdge::Bottom, 75, [0xc7, 0xe2, 0xf5]),
        (0.6, RowEdge::Top, 60, [0xc7, 0xe2, 0xf5]),
        (0.6, RowEdge::Bottom, 60, [0xc8, 0xe3, 0xf5]),
        (1.25, RowEdge::Top, 75, [0xc3, 0xe1, 0xf5]),
        (1.25, RowEdge::Bottom, 75, [0xc3, 0xe1, 0xf5]),
        (1.25, RowEdge::Bottom, 50, FILL),
        (1.5, RowEdge::Bottom, 50, FILL),
    ];
    read.iter()
        .find(|(at, side, cover, _)| *at == scale && *side == edge && *cover == hundredths)
        .map(|(.., color)| *color)
}

/// A one-column table of kde-breeze, light, its grid off and its rows
/// alternating, row 1 selected, `rows` rows in a view `height` high, the
/// table `dy` below the window's top, at `scale`.
fn edge_table(
    dy: f32,
    scale: f32,
    rows: usize,
    height: Length,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    edge_table_of(&kde(), dy, scale, rows, height)
}

/// [`edge_table`] of the theme `r`.
fn edge_table_of(
    r: &ResolvedTheme,
    dy: f32,
    scale: f32,
    rows: usize,
    height: Length,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let columns = vec![Column::new(label("Name")).width(Length::Fixed(100.0))];
    let rows = (0..rows).map(|_| vec![label("Cell")]).collect();
    let table: El<'static> = Table::new(r, columns, rows, Some(1), |_| ())?
        .grid(false)
        .stripes(true)
        .height(height)
        .id(widget::Id::new(ID))
        .into();
    let shifted: El<'static> =
        iced_widget::column![iced_widget::Space::new().height(dy), table].into();
    Ok(Window::new(
        crate::widgets::window_scale_ruled(Some(scale), r.layout.raster_rule, shifted),
        SIZE,
    )?)
}

/// The selected row 1's cell in an [`edge_table`]'s `window`, in the
/// cells' own coordinates (the column holds the spacer only where it is
/// not void).
fn selected_cell(window: &Window<'_>) -> Result<Rectangle, Box<dyn std::error::Error>> {
    let table = Layout::new(&window.node)
        .children()
        .last()
        .ok_or("no table")?;
    Ok(body(table)
        .and_then(|rows| rows.children().nth(1))
        .and_then(|row| row.children().next())
        .ok_or("no cell")?
        .bounds())
}

/// The selected row's top and bottom edges in `window`, each with the
/// device row that holds it and the row's cover there in hundredths, the
/// edge at its logical place less `scrolled`, from the window's top; and
/// the device column to read, inside the cell past its text.
fn edge_rows_of(cell: Rectangle, scale: f32, scrolled: f32) -> (Vec<(RowEdge, u32, u32)>, u32) {
    let s = crate::scale::device_scale(scale);
    let rows = [
        (RowEdge::Top, cell.y),
        (RowEdge::Bottom, cell.y + cell.height),
    ]
    .into_iter()
    .map(|(edge, y)| {
        let place = s * f64::from(y - scrolled);
        let fraction = place - place.floor();
        let cover = if edge == RowEdge::Top {
            1.0 - fraction
        } else {
            fraction
        };
        (edge, place.floor() as u32, (cover * 100.0).round() as u32)
    })
    .collect();
    (rows, (s * f64::from(cell.x + 80.0)).floor() as u32)
}

/// #197, core round 54: the device row holding a selected alternate row's
/// edge is the colour probe Q32 read for its scale, edge and cover, the
/// cover counted from the window's top (K747, K748): the side matters (0.9
/// cover 0.7 top #c5e1f5, bottom #c5e2f5); at 1.25 the tint at cover 0.75
/// is the same on both sides, cover 0.25 the neighbour's, the tie at a
/// bottom edge the plain fill; at 1.5 every edge row is the upper row's
/// plain colour, a top edge's tie the neighbour's Base, not the highlight
/// (K751). Each case of [`q32_light_unfocused`] is met at some offset.
#[test]
fn a_selected_alternate_row_s_edge_rows_are_q32_s() -> TestResult {
    let mut met = Vec::new();
    for scale in [0.9_f32, 0.75, 0.6, 1.25, 1.5] {
        for dy in 0..10_u8 {
            let mut window = edge_table(f32::from(dy), scale, 3, Length::Shrink)?;
            let cell = selected_cell(&window)?;
            let shot = window.shot(scale);
            let (edges, x) = edge_rows_of(cell, scale, 0.0);
            for (edge, row, cover) in edges {
                if cover == 0 || cover == 100 {
                    continue;
                }
                let Some(want) = q32_light_unfocused(scale, edge, cover) else {
                    continue;
                };
                let got = window.pixel(&shot, scale, x, row);
                assert_eq!(
                    got,
                    Some(want),
                    "{scale}, dy {dy}, {edge:?} edge on device row {row}, cover {cover}"
                );
                met.push((scale, edge, cover));
            }
        }
    }
    for (scale, edge, cover) in [
        (0.9, RowEdge::Top, 70),
        (0.9, RowEdge::Bottom, 70),
        (0.9, RowEdge::Top, 90),
        (0.9, RowEdge::Bottom, 90),
        (0.75, RowEdge::Top, 75),
        (0.75, RowEdge::Bottom, 75),
        (0.6, RowEdge::Top, 60),
        (0.6, RowEdge::Bottom, 60),
        (1.25, RowEdge::Top, 75),
        (1.25, RowEdge::Bottom, 75),
        (1.25, RowEdge::Top, 25),
        (1.25, RowEdge::Bottom, 50),
        (1.5, RowEdge::Top, 50),
        (1.5, RowEdge::Bottom, 50),
    ] {
        assert!(
            met.contains(&(scale, edge, cover)),
            "{scale}, {edge:?} edge, cover {cover} not met"
        );
    }
    Ok(())
}

/// #197: in a scrolled view the cover is counted from the window's top,
/// the scroll taken off: the edge rows of the selected row read the tints
/// for the covers its place in the window gives, which differ from those
/// its place in the cells' own coordinates would give.
#[test]
fn a_scrolled_selected_row_s_edge_rows_are_counted_from_the_window() -> TestResult {
    let scale = 0.9_f32;
    let mut window = edge_table(0.0, scale, 8, Length::Fixed(100.0))?;
    let table = Layout::new(&window.node)
        .children()
        .last()
        .ok_or("no table")?;
    let view = view_of(table).ok_or("no view")?;
    let _ = send(&mut window, wheel_by(-5.0), at(view.center()));
    let _ = window.redraw_at(iced_core::time::Instant::now());
    let area = window
        .tree
        .children
        .last()
        .and_then(|table| table.children.last())
        .ok_or("no area")?;
    let scrolled = offset_of(area).ok_or("no scroll")?.y;
    let cell = selected_cell(&window)?;
    let (edges, x) = edge_rows_of(cell, scale, scrolled);
    let (unscrolled, _) = edge_rows_of(cell, scale, 0.0);
    assert_ne!(
        edges.iter().map(|(.., cover)| *cover).collect::<Vec<_>>(),
        unscrolled
            .iter()
            .map(|(.., cover)| *cover)
            .collect::<Vec<_>>(),
        "scrolled by {scrolled}: the same covers"
    );
    let shot = window.shot(scale);
    let mut tinted = 0;
    for (edge, row, cover) in edges {
        if let Some(want) = q32_light_unfocused(scale, edge, cover) {
            assert_eq!(
                window.pixel(&shot, scale, x, row),
                Some(want),
                "scrolled by {scrolled}: {edge:?} edge on device row {row}, cover {cover}"
            );
            if cover > 50 {
                tinted += 1;
            }
        }
    }
    assert!(tinted > 0, "scrolled by {scrolled}: no tinted edge read");
    Ok(())
}

/// Review 45, S2: above scale 1 a table's rows lie on whole device rows
/// (K751) only where the theme states Qt's raster rule
/// (`layout.raster_rule`): kde-breeze's striped rows at 1.25, from 0 to 3
/// below the window's top, show only their two fills down the column under
/// its rule, and under no rule (a [`crate::widgets::window_scale`]) a row
/// whose edge crosses a device row blends the two on tiny-skia, iced's own
/// there (wgpu snaps the quads as iced its own).
#[test]
fn above_one_rows_lie_on_device_rows_only_under_qts_rule() -> TestResult {
    let r = kde();
    let scale = 1.25_f32;
    for (rule, whole) in [(r.layout.raster_rule, true), (None, false)] {
        let mut blended = Vec::new();
        for dy in 0..4_u8 {
            let columns = vec![Column::new(label("Name")).width(Length::Fixed(100.0))];
            let rows = (0..4).map(|_| vec![label("Cell")]).collect();
            let table: El<'static> = Table::new(&r, columns, rows, None, |_| ())?
                .grid(false)
                .stripes(true)
                .id(widget::Id::new(ID))
                .into();
            let shifted: El<'static> =
                iced_widget::column![iced_widget::Space::new().height(f32::from(dy)), table].into();
            let ruled = match rule {
                Some(_) => crate::widgets::window_scale_ruled(Some(scale), rule, shifted),
                None => crate::widgets::window_scale(Some(scale), shifted),
            };
            let mut window = Window::new(ruled, SIZE)?;
            let table = Layout::new(&window.node)
                .children()
                .last()
                .ok_or("no table")?;
            let cells: Vec<Rectangle> = body(table)
                .ok_or("no body")?
                .children()
                .filter_map(|row| row.children().next().map(|cell| cell.bounds()))
                .collect();
            let (Some(first), Some(last)) = (cells.first(), cells.last()) else {
                return Err("no rows".into());
            };
            let shot = window.shot(scale);
            let x = (scale * (first.x + 80.0)).floor() as u32;
            let middle = |cell: &Rectangle| (scale * cell.center_y()) as u32;
            let fills: Vec<_> = cells
                .iter()
                .take(2)
                .map(|cell| window.pixel(&shot, scale, x, middle(cell)))
                .collect();
            for row in middle(first)..=middle(last) {
                let got = window.pixel(&shot, scale, x, row);
                if !fills.contains(&got) {
                    blended.push((dy, row, got));
                }
            }
        }
        assert_eq!(blended.is_empty(), whole, "{rule:?}: {blended:?}");
    }
    Ok(())
}

/// Review 45, minor 4: where the theme states no selected row's edge fills
/// (`list.selected_edge_fills` unstated, kde-breeze's other data kept), the
/// device row holding a selected row's edge takes no tint: the look asks
/// none ([`edge_tint`] gives `None` at every scale, edge and cover), and at
/// 0.9, 0.75, 0.6, 1.25 and 1.5, from 0 to 9 below the window's top, an
/// edge row where kde-breeze's stated fills draw probe Q32's tint is
/// another colour in some case.
#[test]
fn a_selected_row_s_edge_takes_no_tint_where_no_fills_are_stated() -> TestResult {
    let r = kde();
    let mut plain = kde();
    plain.list.selected_edge_fills = None;
    let (stated, unstated) = (table_look(&r, true)?, table_look(&plain, true)?);
    let chosen = Chosen {
        alternate: true,
        pointer: 0,
        view: 0,
    };
    assert!(unstated.edge_fills.is_none());
    assert!(edge_tint(&stated, chosen, 0.75, RowEdge::Top, 0.75).is_some());
    for scale in [0.9_f32, 0.75, 0.6, 1.25, 1.5] {
        for edge in [RowEdge::Top, RowEdge::Bottom] {
            for cover in [0.25_f32, 0.5, 0.75] {
                assert_eq!(edge_tint(&unstated, chosen, scale, edge, cover), None);
            }
        }
    }
    let mut untinted = 0;
    for scale in [0.9_f32, 0.75, 0.6, 1.25, 1.5] {
        for dy in 0..10_u8 {
            let mut tinted = edge_table_of(&r, f32::from(dy), scale, 3, Length::Shrink)?;
            let mut window = edge_table_of(&plain, f32::from(dy), scale, 3, Length::Shrink)?;
            let cell = selected_cell(&window)?;
            let (shot, tinted_shot) = (window.shot(scale), tinted.shot(scale));
            let (edges, x) = edge_rows_of(cell, scale, 0.0);
            for (edge, row, cover) in edges {
                let Some(want) = q32_light_unfocused(scale, edge, cover) else {
                    continue;
                };
                let (got, tint) = (
                    window.pixel(&shot, scale, x, row),
                    tinted.pixel(&tinted_shot, scale, x, row),
                );
                if tint == Some(want) && got != tint {
                    untinted += 1;
                }
            }
        }
    }
    assert!(untinted > 0, "no edge row where the tint is left out");
    Ok(())
}

/// What a [`Picked`] table selects.
#[derive(Clone, Copy, Debug)]
enum Selecting {
    Rows,
    /// Columns, several where `true`.
    Columns(bool),
    Nothing,
}

/// The items a selection's message would hand over, kept from the making of
/// the message till the event's end.
type Staged = Rc<RefCell<Option<Vec<usize>>>>;

/// The window of a [`Picked`] table: its 12 rows in view.
const TALL: Size = Size::new(300.0, 420.0);

/// A table of three columns over 12 rows selecting as `selecting` says,
/// the window [`TALL`], rebuilt after each event with the items the last
/// change the table published handed over, as an application holding them
/// does; every message of the one chosen row's pushed to `chosen`. Each row
/// has a key, the item it shows, at first its number ([`Self::reorder`]).
struct Picked {
    window: Window<'static>,
    r: ResolvedTheme,
    selecting: Selecting,
    selected: Rc<RefCell<Vec<usize>>>,
    staged: Staged,
    chosen: Rc<RefCell<Vec<usize>>>,
    order: Vec<usize>,
    disabled: Vec<usize>,
}

impl Picked {
    const ROWS: usize = 12;

    fn new(r: ResolvedTheme, selecting: Selecting) -> Result<Self, Box<dyn std::error::Error>> {
        let (selected, staged, chosen) = (Rc::default(), Rc::default(), Rc::default());
        let order: Vec<usize> = (0..Self::ROWS).collect();
        let shown = (order.as_slice(), [].as_slice());
        let element = Self::table(&r, selecting, (&selected, &staged), &chosen, shown)?;
        Ok(Self {
            window: Window::new(element, TALL)?,
            r,
            selecting,
            selected,
            staged,
            chosen,
            order,
            disabled: Vec::new(),
        })
    }

    fn table(
        r: &ResolvedTheme,
        selecting: Selecting,
        (selected, staged): (&Rc<RefCell<Vec<usize>>>, &Staged),
        chosen: &Rc<RefCell<Vec<usize>>>,
        (order, disabled): (&[usize], &[usize]),
    ) -> Result<El<'static>, Box<dyn std::error::Error>> {
        let columns = ["Name", "Size", "Date"].map(|title| Column::new(label(title)));
        let rows = (order.iter())
            .map(|_| vec![label("Cell"), label("Cell"), label("Cell")])
            .collect();
        let (push, held) = (Rc::clone(staged), selected.borrow().clone());
        let choose = Rc::clone(chosen);
        let on_change = move |items| *push.borrow_mut() = Some(items);
        let table = Table::new(r, columns.into(), rows, None, move |i| {
            choose.borrow_mut().push(i);
        })?
        .height(Length::Fill)
        .id(widget::Id::new(ID))
        .row_keys(order.iter().copied())
        .disabled_rows(disabled.iter().copied());
        let table = match selecting {
            Selecting::Rows => table.selection(held, on_change),
            Selecting::Columns(several) => table.column_selection(held, several, on_change),
            Selecting::Nothing => table.no_selection(),
        };
        Ok(table.into())
    }

    /// `event` sent with the pointer at `cursor`, the items of a change the
    /// table published then held and the table rebuilt: the items selected.
    fn send(
        &mut self,
        event: Event,
        cursor: mouse::Cursor,
    ) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let (_, published) = send_told(&mut self.window, event, cursor);
        let staged = self.staged.borrow_mut().take();
        if let Some(items) = staged.filter(|_| published > 0) {
            *self.selected.borrow_mut() = items;
        }
        self.rebuild()?;
        Ok(self.selected.borrow().clone())
    }

    /// The table rebuilt with the items held.
    fn rebuild(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let held = (&self.selected, &self.staged);
        let shown = (self.order.as_slice(), self.disabled.as_slice());
        let element = Self::table(&self.r, self.selecting, held, &self.chosen, shown)?;
        self.window.rebuild(element);
        Ok(())
    }

    /// The rows at `rows` disabled: the table rebuilt.
    fn disable(&mut self, rows: Vec<usize>) -> Result<(), Box<dyn std::error::Error>> {
        self.disabled = rows;
        self.rebuild()
    }

    /// The rows shown in `order`, each the item it names, as a sort shows
    /// them, the rows held selected following their items, as an
    /// application holding items does: the rows selected.
    fn reorder(&mut self, order: Vec<usize>) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let items: Vec<usize> = (self.selected.borrow().iter())
            .filter_map(|row| self.order.get(*row).copied())
            .collect();
        let mut rows: Vec<usize> = (items.iter())
            .filter_map(|item| order.iter().position(|shown| shown == item))
            .collect();
        rows.sort_unstable();
        *self.selected.borrow_mut() = rows;
        self.order = order;
        self.rebuild()?;
        Ok(self.selected.borrow().clone())
    }

    /// The rows held selected set by the application, as code sets them:
    /// the table rebuilt.
    fn hold(&mut self, rows: Vec<usize>) -> Result<(), Box<dyn std::error::Error>> {
        *self.selected.borrow_mut() = rows;
        self.rebuild()
    }

    /// The press of `key` with `modifiers`: the items selected.
    fn key(
        &mut self,
        key: keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let text = match &key {
            keyboard::Key::Character(text) => Some(text.to_string()),
            _ => None,
        };
        let event =
            crate::widgets::drop_down::tests::held_key(key, text.as_deref(), false, modifiers);
        self.send(event, mouse::Cursor::Unavailable)
    }

    /// The press of `named` with `modifiers`: the items selected.
    fn named(
        &mut self,
        named: key::Named,
        modifiers: keyboard::Modifiers,
    ) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        self.key(keyboard::Key::Named(named), modifiers)
    }

    /// A press and a release of the left button at `point` with
    /// `modifiers` held, then let go: the items selected.
    fn click_at(
        &mut self,
        point: Point,
        modifiers: keyboard::Modifiers,
    ) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let cursor = at(point);
        let held = |modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
        let _ = self.send(held(modifiers), cursor)?;
        let _ = self.send(press(), cursor)?;
        let _ = self.send(release(), cursor)?;
        self.send(held(keyboard::Modifiers::empty()), cursor)
    }

    /// [`Self::click_at`] cell `(row, column)`'s centre.
    fn click(
        &mut self,
        (row, column): (usize, usize),
        modifiers: keyboard::Modifiers,
    ) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let (_, _, rows) = nodes(&self.window);
        let cell = rows
            .get(row)
            .and_then(|row| row.get(column))
            .ok_or("no cell")?;
        self.click_at(cell.center(), modifiers)
    }

    /// [`Self::click_at`] header `i`'s centre.
    fn header(&mut self, i: usize) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        self.header_with(i, keyboard::Modifiers::empty())
    }

    /// [`Self::click_at`] header `i`'s centre with `modifiers` held.
    fn header_with(
        &mut self,
        i: usize,
        modifiers: keyboard::Modifiers,
    ) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let (_, headers, _) = nodes(&self.window);
        let header = *headers.get(i).ok_or("no header")?;
        self.click_at(header.center(), modifiers)
    }

    /// A press and a release of `button` on cell `(row, column)` with
    /// `modifiers` held, then let go: the items selected.
    fn press_with(
        &mut self,
        button: mouse::Button,
        (row, column): (usize, usize),
        modifiers: keyboard::Modifiers,
    ) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let (_, _, rows) = nodes(&self.window);
        let cell = rows
            .get(row)
            .and_then(|row| row.get(column))
            .ok_or("no cell")?;
        let cursor = at(cell.center());
        let held = |modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
        let _ = self.send(held(modifiers), cursor)?;
        let _ = self.send(Event::Mouse(mouse::Event::ButtonPressed(button)), cursor)?;
        let _ = self.send(Event::Mouse(mouse::Event::ButtonReleased(button)), cursor)?;
        self.send(held(keyboard::Modifiers::empty()), cursor)
    }

    /// Row `row` removed, the rows held selected following their items, as
    /// an application removing an item does, and the pointer moved off the
    /// table: the rows selected.
    fn remove(&mut self, row: usize) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let order: Vec<usize> = (self.order.iter().enumerate())
            .filter(|(i, _)| *i != row)
            .map(|(_, item)| *item)
            .collect();
        let _ = self.reorder(order)?;
        let moved = Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(-10.0, -10.0),
        });
        self.send(moved, mouse::Cursor::Unavailable)
    }

    /// Row `row` removed by an application that keeps the row numbers it
    /// held selected, and the pointer moved off the table: the messages the
    /// table published then, and the rows selected after them.
    fn remove_unfollowed(
        &mut self,
        row: usize,
    ) -> Result<(usize, Vec<usize>), Box<dyn std::error::Error>> {
        let moved = Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(-10.0, -10.0),
        });
        self.remove_then(row, None, (moved, mouse::Cursor::Unavailable))
    }

    /// Row `row` removed by an application that then holds the rows `held`
    /// selected, or keeps the row numbers it held where `None`, and `event`
    /// sent with the pointer at `cursor`: the messages the table published
    /// then, and the rows selected after them.
    fn remove_then(
        &mut self,
        row: usize,
        held: Option<Vec<usize>>,
        (event, cursor): (Event, mouse::Cursor),
    ) -> Result<(usize, Vec<usize>), Box<dyn std::error::Error>> {
        self.order = (self.order.iter().enumerate())
            .filter(|(i, _)| *i != row)
            .map(|(_, item)| *item)
            .collect();
        if let Some(held) = held {
            *self.selected.borrow_mut() = held;
        }
        self.rebuild()?;
        let (_, published) = send_told(&mut self.window, event, cursor);
        if let Some(items) = self.staged.borrow_mut().take().filter(|_| published > 0) {
            *self.selected.borrow_mut() = items;
        }
        self.rebuild()?;
        Ok((published, self.selected.borrow().clone()))
    }

    /// Cell `(row, column)`'s centre.
    fn centre(
        &self,
        (row, column): (usize, usize),
    ) -> Result<mouse::Cursor, Box<dyn std::error::Error>> {
        let (_, _, rows) = nodes(&self.window);
        let cell = rows
            .get(row)
            .and_then(|row| row.get(column))
            .ok_or("no cell")?;
        Ok(at(cell.center()))
    }

    /// The current cell.
    fn current(&self) -> Option<(usize, usize)> {
        let state = state_of::<State>(&self.window.tree)?;
        let rows = RowSet {
            count: self.order.len(),
            disabled: &[],
            keys: None,
            above: false,
        };
        Some((state.current.row(None, rows, &state.focus)?, state.column))
    }
}

const NO: keyboard::Modifiers = keyboard::Modifiers::empty();
const SHIFT: keyboard::Modifiers = keyboard::Modifiers::SHIFT;
const CTRL: keyboard::Modifiers = keyboard::Modifiers::CTRL;

/// kde-more.md K1173 (probe Q63) in a table selecting several
/// rows: from a click on (5, 1) Shift+Down selects 5-6; Shift+Right moves
/// the current cell to (6, 2) and Shift+Home to (6, 0), the selection
/// kept; Ctrl+Shift+End moves it to (11, 2) without extending; a Ctrl+click
/// on (8, 1) adds row 8; Ctrl+A selects every row; Tab then wraps to (0,
/// 0) and selects row 0 alone. No message of the one chosen row is sent.
#[test]
fn a_table_selecting_several_rows_keeps_them_as_a_list_does() -> TestResult {
    use key::Named::{ArrowDown, ArrowRight, End, Home, Tab};
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    assert_eq!(table.click((5, 1), NO)?, vec![5]);
    assert_eq!(table.named(ArrowDown, SHIFT)?, vec![5, 6]);
    assert_eq!(table.named(ArrowRight, SHIFT)?, vec![5, 6], "Shift+Right");
    assert_eq!(table.current(), Some((6, 2)));
    assert_eq!(table.named(Home, SHIFT)?, vec![5, 6], "Shift+Home");
    assert_eq!(table.current(), Some((6, 0)));
    assert_eq!(
        table.named(End, CTRL | SHIFT)?,
        vec![5, 6],
        "Ctrl+Shift+End"
    );
    assert_eq!(table.current(), Some((11, 2)));
    assert_eq!(table.click((8, 1), CTRL)?, vec![5, 6, 8], "Ctrl+click");
    let all = table.key(keyboard::Key::Character("a".into()), CTRL)?;
    assert_eq!(all, (0..Picked::ROWS).collect::<Vec<_>>(), "Ctrl+A");
    let _ = table.named(End, CTRL)?;
    assert_eq!(table.named(Tab, NO)?, vec![0], "Tab wraps");
    assert_eq!(table.current(), Some((0, 0)));
    assert!(table.chosen.borrow().is_empty(), "no row chosen");
    Ok(())
}

/// Probe Q77 in a table selecting several rows: with rows 3 and 5 selected
/// by a click and a Ctrl+click, a plain right press on selected row 3
/// keeps both, row 3 current (K1270), and is the anchor, a Shift+click
/// on row 1 then selecting rows 1-3 alone (K1267); on unselected row 8
/// it selects it alone. With Shift or with Control a right press moves the
/// current row alone, the selection as it was, on an unselected, a
/// selected and the current row (K1263). The middle button presses as a
/// plain left one: on unselected row 8 it selects it alone (K1261).
#[test]
fn a_tables_right_press_keeps_a_selection_and_with_a_modifier_moves_alone() -> TestResult {
    let (right, middle) = (mouse::Button::Right, mouse::Button::Middle);
    let rows_3_and_5 = || -> Result<Picked, Box<dyn std::error::Error>> {
        let mut table = Picked::new(kde(), Selecting::Rows)?;
        table.click((3, 0), NO)?;
        assert_eq!(table.click((5, 0), CTRL)?, vec![3, 5]);
        Ok(table)
    };
    let mut table = rows_3_and_5()?;
    assert_eq!(table.press_with(right, (3, 1), NO)?, vec![3, 5], "on 3");
    assert_eq!(table.current(), Some((3, 1)));
    assert_eq!(table.click((1, 1), SHIFT)?, vec![1, 2, 3], "Shift+click 1");
    let mut table = rows_3_and_5()?;
    assert_eq!(table.press_with(right, (8, 1), NO)?, vec![8], "on 8");
    for modifiers in [SHIFT, CTRL] {
        for row in [8, 3, 5] {
            let mut table = rows_3_and_5()?;
            let kept = table.press_with(right, (row, 1), modifiers)?;
            assert_eq!(kept, vec![3, 5], "{modifiers:?} on {row}");
            assert_eq!(table.current(), Some((row, 1)), "{modifiers:?} on {row}");
        }
    }
    let mut table = rows_3_and_5()?;
    assert_eq!(table.press_with(middle, (8, 1), NO)?, vec![8], "middle");
    assert_eq!(table.current(), Some((8, 1)));
    Ok(())
}

/// K1262: in a table selecting several rows, the current row removed
/// makes the row above it current, unselected, the other rows' selection
/// kept, and hands over the rows then selected, as `selectionChanged`
/// fires: rows 2, 8 and 5 selected in that order, 5 current, row 5 removed
/// by an application that keeps the row numbers it held (2, 5 and 8): one
/// message, rows 2 and 7, row 4 current, and Down then selects row 5
/// alone; the last row removed with rows 9-11 selected: rows 9 and 10, row
/// 10 current. An application that follows its rows by their keys holds
/// rows 2 and 7 already, which no message repeats.
#[test]
fn a_removed_current_row_makes_the_row_above_current_where_several_are_selected() -> TestResult {
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    table.click((2, 1), NO)?;
    table.click((8, 1), CTRL)?;
    assert_eq!(table.click((5, 1), CTRL)?, vec![2, 5, 8]);
    let removed = table.remove_unfollowed(5)?;
    assert_eq!(removed, (1, vec![2, 7]), "row 5 removed");
    assert_eq!(table.current(), Some((4, 1)));
    assert_eq!(table.named(key::Named::ArrowDown, NO)?, vec![5], "Down");
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    table.click((9, 1), NO)?;
    table.click((10, 1), CTRL)?;
    assert_eq!(table.click((11, 1), CTRL)?, vec![9, 10, 11]);
    let removed = table.remove_unfollowed(11)?;
    assert_eq!(removed, (1, vec![9, 10]), "the last row removed");
    assert_eq!(table.current(), Some((10, 1)));
    assert!(table.chosen.borrow().is_empty(), "no row chosen");
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    table.click((2, 1), NO)?;
    table.click((8, 1), CTRL)?;
    assert_eq!(table.click((5, 1), CTRL)?, vec![2, 5, 8]);
    assert_eq!(table.remove(5)?, vec![2, 7], "followed by the application");
    assert_eq!(table.current(), Some((4, 1)));
    Ok(())
}

/// A lost finger, a cancelled touch, is no release (not measured): in a
/// table selecting several rows, rows 3 and 5 selected, a finger pressed
/// on (3, 1) sends nothing, and lost there leaves rows 3 and 5 selected;
/// lifted there, as a left button's release, it selects row 3 alone (K446,
/// K474).
#[test]
fn a_tables_lost_finger_selects_nothing() -> TestResult {
    use iced_core::touch;
    let id = touch::Finger(0);
    for (lost, want) in [(true, vec![3, 5]), (false, vec![3])] {
        let mut table = Picked::new(kde(), Selecting::Rows)?;
        table.click((3, 1), NO)?;
        assert_eq!(table.click((5, 1), CTRL)?, vec![3, 5]);
        let (_, _, rows) = nodes(&table.window);
        let position = (rows.get(3).and_then(|row| row.get(1)))
            .ok_or("no cell")?
            .center();
        let touched = Event::Touch(touch::Event::FingerPressed { id, position });
        assert_eq!(
            table.send(touched, at(position))?,
            vec![3, 5],
            "lost {lost}: the press"
        );
        let ended = if lost {
            touch::Event::FingerLost { id, position }
        } else {
            touch::Event::FingerLifted { id, position }
        };
        assert_eq!(
            table.send(Event::Touch(ended), at(position))?,
            want,
            "lost {lost}"
        );
    }
    Ok(())
}

/// K1262 against the application's own selection: in a table selecting
/// several rows, rows 2, 5 and 8 selected, 5 current, row 5 removed by an
/// application that in the same update clears its selection or selects
/// row 0: the table sends nothing, then or at the next event, the
/// application's rows standing.
#[test]
fn a_tables_removal_leaves_the_applications_own_selection_standing() -> TestResult {
    for held in [vec![], vec![0]] {
        let mut table = Picked::new(kde(), Selecting::Rows)?;
        table.click((2, 1), NO)?;
        table.click((8, 1), CTRL)?;
        assert_eq!(table.click((5, 1), CTRL)?, vec![2, 5, 8]);
        let moved = Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(-10.0, -10.0),
        });
        let off = (moved.clone(), mouse::Cursor::Unavailable);
        let removed = table.remove_then(5, Some(held.clone()), off)?;
        assert_eq!(removed, (0, held.clone()), "held {held:?}");
        let (_, told) = send_told(&mut table.window, moved, mouse::Cursor::Unavailable);
        assert_eq!(told, 0, "held {held:?}: the next event");
    }
    Ok(())
}

/// K1262 with a press as the first event after the removal: in a table
/// selecting several rows, rows 2, 5 and 8 selected, 5 current, row 5
/// removed by an application that keeps the row numbers it held; a
/// Ctrl+press on (0, 1) then turns row 0 over among the rows the removal
/// hands over, 2 and 7, in one message, rows 0, 2 and 7; a plain press on
/// (8, 1), its row selected before the removal and not after it, selects
/// row 8 alone in one message (row 5, pressed just before, would make it a
/// double click); a plain press on (7, 1), its row selected after the
/// removal and not before it, sends rows 2 and 7 in one message, and its
/// release there selects row 7 alone (K446, K474).
#[test]
fn a_tables_press_after_a_removal_acts_on_the_rows_it_hands_over() -> TestResult {
    let held = |modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
    let rows_2_5_8 = || -> Result<Picked, Box<dyn std::error::Error>> {
        let mut table = Picked::new(kde(), Selecting::Rows)?;
        table.click((2, 1), NO)?;
        table.click((8, 1), CTRL)?;
        assert_eq!(table.click((5, 1), CTRL)?, vec![2, 5, 8]);
        Ok(table)
    };
    let mut table = rows_2_5_8()?;
    let on_0 = table.centre((0, 1))?;
    let _ = table.send(held(CTRL), on_0)?;
    let pressed = table.remove_then(5, None, (press(), on_0))?;
    assert_eq!(pressed, (1, vec![0, 2, 7]), "Ctrl+press on (0, 1)");
    let _ = table.send(release(), on_0)?;
    assert_eq!(table.send(held(NO), on_0)?, vec![0, 2, 7], "released");
    let mut table = rows_2_5_8()?;
    let on_8 = table.centre((8, 1))?;
    let pressed = table.remove_then(5, None, (press(), on_8))?;
    assert_eq!(pressed, (1, vec![8]), "press on (8, 1)");
    assert_eq!(table.send(release(), on_8)?, vec![8], "released");
    let mut table = rows_2_5_8()?;
    let on_7 = table.centre((7, 1))?;
    let pressed = table.remove_then(5, None, (press(), on_7))?;
    assert_eq!(pressed, (1, vec![2, 7]), "press on (7, 1)");
    assert_eq!(table.send(release(), on_7)?, vec![7], "released on (7, 1)");
    Ok(())
}

/// K446, K474, K1261: in a table selecting several rows, rows 3
/// and 5 selected, a plain press of the left or the middle button on
/// selected row 3 sends nothing, row 3 made current; its release there
/// selects row 3 alone. Released on row 7 instead it changes nothing (not
/// measured).
#[test]
fn a_plain_press_on_a_selected_row_selects_it_alone_at_its_release() -> TestResult {
    for button in [mouse::Button::Left, mouse::Button::Middle] {
        let mut table = Picked::new(kde(), Selecting::Rows)?;
        table.click((3, 1), NO)?;
        assert_eq!(table.click((5, 1), CTRL)?, vec![3, 5]);
        let (_, _, rows) = nodes(&table.window);
        let centre = |row: usize| {
            rows.get(row)
                .and_then(|cells| cells.get(1))
                .map(|cell| at(cell.center()))
                .ok_or("no cell")
        };
        let on_3 = centre(3)?;
        let pressed = Event::Mouse(mouse::Event::ButtonPressed(button));
        let released = Event::Mouse(mouse::Event::ButtonReleased(button));
        let (_, told) = send_told(&mut table.window, pressed.clone(), on_3);
        assert_eq!(told, 0, "{button:?}: the press sends nothing");
        table.rebuild()?;
        assert_eq!(table.current(), Some((3, 1)), "{button:?}");
        assert_eq!(table.send(released.clone(), on_3)?, vec![3], "{button:?}");
        let mut table = Picked::new(kde(), Selecting::Rows)?;
        table.click((3, 1), NO)?;
        assert_eq!(table.click((5, 1), CTRL)?, vec![3, 5]);
        let _ = table.send(pressed, on_3)?;
        let elsewhere = table.send(released, centre(7)?)?;
        assert_eq!(elsewhere, vec![3, 5], "{button:?}: released on row 7");
    }
    Ok(())
}

/// K1266: with no row current a Shift+click selects from the row at the
/// view's top, row 0 unscrolled: rows 0-6; after a Tab in, which makes
/// (0, 0) current, Shift+Down selects rows 0 and 1.
#[test]
fn a_range_with_no_anchor_runs_from_the_current_row_or_the_top_one() -> TestResult {
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    assert_eq!(table.current(), None);
    let range = table.click((6, 1), SHIFT)?;
    assert_eq!(range, (0..=6).collect::<Vec<_>>(), "none current");
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    tab_in(&mut table.window);
    let range = table.named(key::Named::ArrowDown, SHIFT)?;
    assert_eq!(range, vec![0, 1], "after a Tab in");
    // Right to left the columns, narrower than the view, leave its top
    // left corner bare: a Shift+click selects nothing, its cell current.
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let mut table = Picked::new(r, Selecting::Rows)?;
    let (bounds, _, rows) = nodes(&table.window);
    let left = (rows.iter().flatten())
        .map(|cell| cell.x)
        .reduce(f32::min)
        .ok_or("no cell")?;
    assert!(left > bounds.x, "the columns reach the left edge: {left}");
    assert!(table.click((6, 1), SHIFT)?.is_empty(), "right to left");
    assert_eq!(table.current(), Some((6, 1)));
    Ok(())
}

/// K1259: Tab moves the current cell as Right does and Shift+Tab as
/// Left, with the selection change of that plain key, wrapping at a row's
/// end to the next row's first cell and at its start to the row above's
/// last: from (5, 1) Tab selects row 5 at (5, 2); with rows 5 and 8
/// selected and (8, 0) current Tab selects row 8 alone at (8, 1); from
/// (5, 2) Tab selects row 6 at (6, 0), and from (5, 0) Shift+Tab row 4 at
/// (4, 2). In a table selecting several columns Tab from (5, 1) selects
/// column 2 alone.
#[test]
fn tab_moves_and_selects_as_right_and_wraps() -> TestResult {
    use key::Named::Tab;
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    table.click((5, 1), NO)?;
    assert_eq!(table.named(Tab, NO)?, vec![5], "Tab");
    assert_eq!(table.current(), Some((5, 2)));
    assert_eq!(table.named(Tab, NO)?, vec![6], "Tab at the row's end");
    assert_eq!(table.current(), Some((6, 0)));
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    table.click((5, 1), NO)?;
    assert_eq!(table.click((8, 0), CTRL)?, vec![5, 8]);
    assert_eq!(table.named(Tab, NO)?, vec![8], "Tab from (8, 0)");
    assert_eq!(table.current(), Some((8, 1)));
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    table.click((5, 0), NO)?;
    assert_eq!(table.named(Tab, SHIFT)?, vec![4], "Shift+Tab");
    assert_eq!(table.current(), Some((4, 2)));
    let mut table = Picked::new(kde(), Selecting::Columns(true))?;
    table.click((5, 1), NO)?;
    assert_eq!(table.named(Tab, NO)?, vec![2], "columns: Tab");
    assert_eq!(table.current(), Some((5, 2)));
    Ok(())
}

/// K1258 in a table selecting several columns (Extended): from a click on
/// (5, 1) Shift+Right selects columns 1-2; Ctrl+Space turns column 1 off
/// and on again, Space keeps it; Ctrl+Right moves the current cell alone,
/// Space then adds column 2; Ctrl+A selects every column, Ctrl+Space then
/// turns the current one off, and Down selects the current column alone.
#[test]
fn a_table_selecting_several_columns_keys_them_as_extended() -> TestResult {
    use key::Named::{ArrowDown, ArrowRight, Space};
    let mut table = Picked::new(kde(), Selecting::Columns(true))?;
    table.click((5, 1), NO)?;
    assert_eq!(table.named(ArrowRight, SHIFT)?, vec![1, 2], "Shift+Right");
    let mut table = Picked::new(kde(), Selecting::Columns(true))?;
    table.click((5, 1), NO)?;
    assert!(table.named(Space, CTRL)?.is_empty(), "Ctrl+Space");
    assert_eq!(table.named(Space, CTRL)?, vec![1], "Ctrl+Space again");
    assert_eq!(table.named(Space, NO)?, vec![1], "Space");
    assert_eq!(table.named(ArrowRight, CTRL)?, vec![1], "Ctrl+Right");
    assert_eq!(table.current(), Some((5, 2)));
    assert_eq!(table.named(Space, NO)?, vec![1, 2], "Space adds");
    let all = table.key(keyboard::Key::Character("a".into()), CTRL)?;
    assert_eq!(all, vec![0, 1, 2], "Ctrl+A");
    assert_eq!(table.current(), Some((5, 2)));
    assert_eq!(table.named(Space, CTRL)?, vec![0, 1], "Ctrl+Space");
    assert_eq!(table.named(ArrowDown, NO)?, vec![2], "Down");
    assert_eq!(table.current(), Some((6, 2)));
    Ok(())
}

/// K1264, K1265: a header press makes row 0's cell in its column
/// current. Selecting several columns, from a click on (5, 1): plain on
/// header 2 selects column 2 alone; Shift columns 1-2; Control adds column
/// 2, and on header 1 turns column 1 off, (0, 1) current. With row 0
/// disabled a press on header 0 still makes (0, 0) current, and Down then
/// (1, 0). In a table selecting nothing Shift and Control change nothing
/// of it: (0, 2) current.
#[test]
fn a_header_press_makes_row_0_current_and_counts_shift_and_control() -> TestResult {
    let from_5_1 = |selecting| -> Result<Picked, Box<dyn std::error::Error>> {
        let mut table = Picked::new(kde(), selecting)?;
        table.click((5, 1), NO)?;
        Ok(table)
    };
    let several = Selecting::Columns(true);
    let mut table = from_5_1(several)?;
    assert_eq!(table.header(2)?, vec![2], "plain");
    assert_eq!(table.current(), Some((0, 2)));
    assert_eq!(
        from_5_1(several)?.header_with(2, SHIFT)?,
        vec![1, 2],
        "Shift"
    );
    assert_eq!(from_5_1(several)?.header_with(2, CTRL)?, vec![1, 2], "Ctrl");
    let mut table = from_5_1(several)?;
    assert!(table.header_with(1, CTRL)?.is_empty(), "Ctrl on column 1");
    assert_eq!(table.current(), Some((0, 1)));
    let mut table = Picked::new(kde(), several)?;
    table.disable(vec![0])?;
    assert_eq!(table.header(0)?, vec![0], "row 0 disabled");
    assert_eq!(table.current(), Some((0, 0)));
    let _ = table.named(key::Named::ArrowDown, NO)?;
    assert_eq!(table.current(), Some((1, 0)), "Down");
    for modifiers in [SHIFT, CTRL] {
        let mut table = from_5_1(Selecting::Nothing)?;
        assert!(table.header_with(2, modifiers)?.is_empty());
        assert_eq!(table.current(), Some((0, 2)), "{modifiers:?}");
    }
    Ok(())
}

/// K1274: Ctrl+Tab and Ctrl+Shift+Tab move the current cell as Tab and
/// Shift+Tab do, wrapping round inside the table at its ends, the
/// selection of several rows or columns kept: from (5, 1) Ctrl+Tab goes to
/// (5, 2), row 5 kept; from (11, 2) to (0, 0), row 11 kept, and
/// Ctrl+Shift+Tab back to (11, 2); in a table selecting several columns
/// from (5, 1) to (5, 2), column 1 kept.
#[test]
fn control_tab_moves_as_tab_and_keeps_the_selection() -> TestResult {
    use key::Named::Tab;
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    table.click((5, 1), NO)?;
    assert_eq!(table.named(Tab, CTRL)?, vec![5], "Ctrl+Tab");
    assert_eq!(table.current(), Some((5, 2)));
    table.click((11, 2), NO)?;
    assert_eq!(table.named(Tab, CTRL)?, vec![11], "Ctrl+Tab at the end");
    assert_eq!(table.current(), Some((0, 0)));
    assert_eq!(table.named(Tab, CTRL | SHIFT)?, vec![11], "Ctrl+Shift+Tab");
    assert_eq!(table.current(), Some((11, 2)));
    let mut table = Picked::new(kde(), Selecting::Columns(true))?;
    table.click((5, 1), NO)?;
    assert_eq!(table.named(Tab, CTRL)?, vec![1], "columns: Ctrl+Tab");
    assert_eq!(table.current(), Some((5, 2)));
    Ok(())
}

/// K1276: a right press in a table selecting columns makes its cell
/// current. Several columns, 0 and 1 by a click and a Ctrl+click: a plain
/// press on selected column 0 keeps both, on column 2 selects it alone;
/// with Shift or Control on column 2 both are kept. One column at most,
/// every right press, with Shift or Control too, selects its column alone.
#[test]
fn a_right_press_in_a_column_table_keeps_or_selects_by_mode() -> TestResult {
    let right = mouse::Button::Right;
    let columns_0_and_1 = || -> Result<Picked, Box<dyn std::error::Error>> {
        let mut table = Picked::new(kde(), Selecting::Columns(true))?;
        table.click((5, 0), NO)?;
        assert_eq!(table.click((5, 1), CTRL)?, vec![0, 1]);
        Ok(table)
    };
    let mut table = columns_0_and_1()?;
    assert_eq!(table.press_with(right, (8, 0), NO)?, vec![0, 1], "on 0");
    assert_eq!(table.current(), Some((8, 0)));
    assert_eq!(columns_0_and_1()?.press_with(right, (8, 2), NO)?, vec![2]);
    for modifiers in [SHIFT, CTRL] {
        let mut table = columns_0_and_1()?;
        let kept = table.press_with(right, (8, 2), modifiers)?;
        assert_eq!(kept, vec![0, 1], "{modifiers:?}");
        assert_eq!(table.current(), Some((8, 2)), "{modifiers:?}");
    }
    for modifiers in [NO, SHIFT, CTRL] {
        let mut table = Picked::new(kde(), Selecting::Columns(false))?;
        table.click((5, 1), NO)?;
        let alone = table.press_with(right, (8, 2), modifiers)?;
        assert_eq!(alone, vec![2], "one at most, {modifiers:?}");
    }
    Ok(())
}

/// K1273: with rows 3 and 5 selected by a click and a Ctrl+click, row 5
/// current, Space changes nothing, Ctrl+Space turns row 5 alone off and
/// Space adds it back; one column at most, columns 0 and 2 named by the
/// application with column 2 current, Space selects column 2 alone.
#[test]
fn space_with_others_selected_acts_on_the_current_alone() -> TestResult {
    use key::Named::Space;
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    table.click((3, 1), NO)?;
    assert_eq!(table.click((5, 1), CTRL)?, vec![3, 5]);
    assert_eq!(table.named(Space, NO)?, vec![3, 5], "Space");
    assert_eq!(table.named(Space, CTRL)?, vec![3], "Ctrl+Space");
    assert_eq!(table.named(Space, NO)?, vec![3, 5], "Space after it");
    let mut table = Picked::new(kde(), Selecting::Columns(false))?;
    table.click((5, 2), NO)?;
    table.hold(vec![0, 2])?;
    assert_eq!(table.named(Space, NO)?, vec![2], "one at most: Space");
    table.hold(vec![0, 2])?;
    assert_eq!(
        table.named(Space, CTRL)?,
        vec![0],
        "one at most: Ctrl+Space"
    );
    Ok(())
}

/// K1269: Ctrl+A with no row current, after a press under the rows
/// gave the focus, selects every row and makes none current; Down then
/// makes (0, 0) current and selects row 0 alone.
#[test]
fn control_a_with_none_current_makes_none_current() -> TestResult {
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    let under = Point::new(TALL.width / 2.0, TALL.height - 4.0);
    let _ = table.click_at(under, NO)?;
    assert_eq!(table.current(), None, "the press under the rows");
    let all = table.key(keyboard::Key::Character("a".into()), CTRL)?;
    assert_eq!(all, (0..Picked::ROWS).collect::<Vec<_>>(), "Ctrl+A");
    assert_eq!(table.current(), None);
    assert_eq!(table.named(key::Named::ArrowDown, NO)?, vec![0], "Down");
    assert_eq!(table.current(), Some((0, 0)));
    Ok(())
}

/// K1173: the anchor is the row clicked, an item. Rows 1 and 3 selected
/// by a click and a Ctrl+click, the rows then shown in the reverse order
/// (items 1 and 3 now at rows 10 and 8), a Shift+click on row 5 selects the
/// range from item 3 to row 5 and keeps item 1: rows 5-8 and 10. The
/// selection cleared in code, a Shift+click keeps none of the rows a
/// Control press kept: the range from the anchor alone.
#[test]
fn the_anchor_and_the_kept_rows_follow_their_items() -> TestResult {
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    table.click((1, 0), NO)?;
    assert_eq!(table.click((3, 0), CTRL)?, vec![1, 3]);
    assert_eq!(
        table.reorder((0..Picked::ROWS).rev().collect())?,
        vec![8, 10]
    );
    assert_eq!(table.click((5, 0), SHIFT)?, vec![5, 6, 7, 8, 10], "sorted");

    let mut table = Picked::new(kde(), Selecting::Rows)?;
    table.click((1, 0), NO)?;
    assert_eq!(table.click((3, 0), CTRL)?, vec![1, 3]);
    table.hold(Vec::new())?;
    assert_eq!(table.click((5, 0), SHIFT)?, vec![3, 4, 5], "cleared");
    Ok(())
}

/// kde-more.md K1182 (probe Q65): a table selecting columns, one
/// at most and several alike but where named: after Tab in (0, 0) is
/// current and nothing selected; Down selects column 0, Right column 1;
/// Ctrl+End makes (11, 2) current, selecting column 2 alone where one at
/// most, keeping column 1 where several. From a click on (5, 1), which
/// selects column 1, Down and Up keep it, Right selects column 2 alone,
/// Left column 1, and Ctrl+Home makes (0, 0) current, selecting column 0
/// alone where one at most, keeping column 1 where several. From a click on
/// (5, 0), inside the selected column, Ctrl+Home deselects it where one at
/// most and keeps it where several.
#[test]
fn a_table_selecting_columns_is_a_row_selecting_one_traded() -> TestResult {
    use key::Named::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, End, Home};
    for several in [false, true] {
        let mut table = Picked::new(kde(), Selecting::Columns(several))?;
        tab_in(&mut table.window);
        assert_eq!(table.current(), Some((0, 0)), "{several}: Tab in");
        assert!(table.selected.borrow().is_empty());
        assert_eq!(table.named(ArrowDown, NO)?, vec![0], "{several}: Down");
        assert_eq!(table.current(), Some((1, 0)));
        assert_eq!(table.named(ArrowRight, NO)?, vec![1], "{several}: Right");
        let end = table.named(End, CTRL)?;
        assert_eq!(end, if several { vec![1] } else { vec![2] }, "{several}");
        assert_eq!(table.current(), Some((11, 2)));

        let mut table = Picked::new(kde(), Selecting::Columns(several))?;
        assert_eq!(table.click((5, 1), NO)?, vec![1], "{several}: the click");
        assert_eq!(table.named(ArrowDown, NO)?, vec![1], "{several}: Down");
        assert_eq!(table.current(), Some((6, 1)));
        assert_eq!(table.named(ArrowUp, NO)?, vec![1], "{several}: Up");
        assert_eq!(table.named(ArrowRight, NO)?, vec![2], "{several}: Right");
        assert_eq!(table.named(ArrowLeft, NO)?, vec![1], "{several}: Left");
        let home = table.named(Home, CTRL)?;
        assert_eq!(home, if several { vec![1] } else { vec![0] }, "{several}");
        assert_eq!(table.current(), Some((0, 0)));

        let mut table = Picked::new(kde(), Selecting::Columns(several))?;
        assert_eq!(table.click((5, 0), NO)?, vec![0]);
        let home = table.named(Home, CTRL)?;
        assert_eq!(
            home,
            if several { vec![0] } else { vec![] },
            "{several}: inside"
        );
        assert_eq!(table.current(), Some((0, 0)));
        assert!(table.chosen.borrow().is_empty(), "no row chosen");
    }
    Ok(())
}

/// kde-more.md K1183 (probe Q65): in a table selecting columns a
/// press on header 1 with no cell current makes (0, 1) current and
/// selects column 1, Down then (1, 1), the column kept; with (2, 1)
/// current a press on header 0 makes (0, 0) current, row 0 rather than
/// row 2, and selects column 0 alone. In a table choosing rows a press on
/// a header makes no cell current (K274 (3)).
#[test]
fn a_header_press_makes_its_columns_first_cell_current() -> TestResult {
    for several in [false, true] {
        let mut table = Picked::new(kde(), Selecting::Columns(several))?;
        assert_eq!(table.header(1)?, vec![1], "{several}: header 1");
        assert_eq!(table.current(), Some((0, 1)));
        assert_eq!(table.named(key::Named::ArrowDown, NO)?, vec![1]);
        assert_eq!(table.current(), Some((1, 1)));
        table.click((2, 1), NO)?;
        assert_eq!(table.header(0)?, vec![0], "{several}: header 0");
        assert_eq!(table.current(), Some((0, 0)));
    }
    let mut table = Picked::new(kde(), Selecting::Rows)?;
    assert!(table.header(1)?.is_empty());
    assert_eq!(table.current(), None, "a table choosing rows");
    Ok(())
}

/// kde-more.md K1184 (probe Q65): a table selecting nothing
/// never selects or draws a cell selected, and rings its current cell
/// while focused (kde-breeze dark #23262a, K267): after Tab (0, 0), Down
/// (1, 0); a press on header 1 makes (0, 1) current; a click on (2, 1)
/// makes it current, drawn as the view's ground inside the ring, and
/// sends no message; Space, Ctrl+Space and Ctrl+A select nothing.
#[test]
fn a_table_selecting_nothing_rings_its_current_cell() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    let mut table = Picked::new(r, Selecting::Nothing)?;
    let (_, _, rows) = nodes(&table.window);
    let cell = |row: usize, column: usize| {
        rows.get(row)
            .and_then(|cells| cells.get(column))
            .copied()
            .ok_or("no cell")
    };
    tab_in(&mut table.window);
    assert_eq!(table.current(), Some((0, 0)), "Tab in");
    let shot = shot_at(&mut table.window, away);
    assert!(
        ringed(&table.window, &shot, cell(0, 0)?, FOCUS_LINE),
        "(0, 0)"
    );
    let _ = table.named(key::Named::ArrowDown, NO)?;
    assert_eq!(table.current(), Some((1, 0)), "Down");
    let _ = table.header(1)?;
    assert_eq!(table.current(), Some((0, 1)), "header 1");
    let _ = table.click((2, 1), NO)?;
    assert_eq!(table.current(), Some((2, 1)), "the click");
    let shot = shot_at(&mut table.window, away);
    let pressed = cell(2, 1)?;
    assert!(ringed(&table.window, &shot, pressed, FOCUS_LINE), "(2, 1)");
    let inside = (pressed.x + 4.0, pressed.center_y());
    assert!(near(
        px(&table.window, &shot, inside.0, inside.1),
        DARK_BASE,
        1.0
    ));
    let _ = table.named(key::Named::Space, NO)?;
    let _ = table.named(key::Named::Space, CTRL)?;
    let _ = table.key(keyboard::Key::Character("a".into()), CTRL)?;
    assert!(table.selected.borrow().is_empty(), "nothing selected");
    assert!(table.chosen.borrow().is_empty(), "no row chosen");
    Ok(())
}

/// kde-more.md K1182 (its marks): a selected column's cells in view
/// are drawn selected and the others not, and its header stands over a
/// selected cell, `list.header(SELECTED)`, the others at rest.
#[test]
fn a_selected_columns_cells_and_header_are_drawn_selected() -> TestResult {
    let r = kde();
    let l = &r.list;
    let selected = fill(&l.highlight(q(WidgetState::SELECTED)))?;
    let (rest, over) = (
        fill(&l.header(q(WidgetState::NONE)))?,
        fill(&l.header(q(WidgetState::SELECTED)))?,
    );
    assert_ne!(rest, over);
    let mut table = Picked::new(r.clone(), Selecting::Columns(true))?;
    assert_eq!(table.click((5, 1), NO)?, vec![1]);
    let (_, headers, rows) = nodes(&table.window);
    let shot = shot_at(&mut table.window, mouse::Cursor::Unavailable);
    for (i, header) in headers.iter().enumerate() {
        let got = px(&table.window, &shot, header.x + 3.0, header.y + 3.0);
        let want = if i == 1 { over } else { rest };
        assert!(near(got, want, 2.0), "header {i}");
    }
    for (r, row) in rows.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            let got = px(&table.window, &shot, cell.x + 1.0, cell.y + 1.0);
            assert_eq!(near(got, selected, 2.0), c == 1, "({r}, {c})");
        }
    }
    Ok(())
}
