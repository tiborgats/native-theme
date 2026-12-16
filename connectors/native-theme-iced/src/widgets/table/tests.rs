use std::cell::RefCell;

use iced_core::keyboard::key;
use iced_core::text::LineHeight;
use iced_core::{Pixels, keyboard};
use native_theme::{Preset, ThemeContext};

use super::*;
use crate::widgets::drop_down::tests::{key_event, near, send, send_told};
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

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
    rows: usize,
    selected: Option<usize>,
    grid: Option<bool>,
    stripes: Option<bool>,
    height: Length,
}

impl Default for Spec {
    fn default() -> Self {
        Self {
            widths: vec![Length::Shrink, Length::Shrink],
            sorts: vec![None, None],
            rows: 3,
            selected: None,
            grid: None,
            stripes: None,
            height: Length::Shrink,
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
            Column::new(label(if i == 0 { "Name" } else { "Size" }))
                .width(*width)
                .sort(*sorted)
        })
        .collect();
    let rows = (0..spec.rows)
        .map(|_| spec.widths.iter().map(|_| label("Cell")).collect())
        .collect();
    let mut table = Table::new(r, columns, rows, spec.selected, move |i| {
        select.borrow_mut().push(Sent::Row(i));
    })?
    .on_sort(move |i| sort.borrow_mut().push(Sent::Sort(i)))
    .height(spec.height)
    .id(widget::Id::new(ID));
    if let Some(grid) = spec.grid {
        table = table.grid(grid);
    }
    if let Some(stripes) = spec.stripes {
        table = table.stripes(stripes);
    }
    let element: Element<'static, (), Theme, iced::Renderer> = table.into();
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

/// The window drawn at scale 1 over white with the pointer at `cursor`.
fn shot_at(window: &mut Window<'_>, cursor: mouse::Cursor) -> Vec<u8> {
    use iced::advanced::renderer::Headless as _;
    use iced_core::Renderer as _;
    let viewport = Rectangle::with_size(window.size);
    window.renderer.reset(viewport);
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

/// kde-breeze's table (K152, K75, D42): the header and the cells start 2
/// inside the frame's edge; each row 30 high, its last pixel row and each
/// cell's last column the grid in `list.grid_color`; the last column takes
/// the width the others leave.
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
    assert_eq!(
        end.x + end.width,
        table.x + table.width - 2.0,
        "the last column takes the rest"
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
    assert_eq!(*log.borrow(), vec![Sent::Sort(0)]);
    let shot = shot_at(&mut window, at(header.center()));
    assert!(near(px(&window, &shot, corner.0, corner.1), pressed, 2.0));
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

/// A selected row's cells are each filled to their corners, square, the
/// grid between them (K152).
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
    }
    Ok(())
}

/// The sort arrow is `marks.arrow` at the chevron's size and stroke, up
/// for an ascending sort under kde-breeze (K47), down for a descending one,
/// none where the theme does not state its way.
#[test]
fn the_sort_arrow_points_up_for_ascending() -> TestResult {
    let r = kde();
    let shape = r.marks.arrow.as_ref().ok_or("no arrow")?;
    let chevron = r.combo_box.chevron(WidgetState::NONE);
    let look = table_look(&r)?;
    let arrows = look.arrows.ok_or("no arrows")?;
    let written = |turn| Written::of(shape, &chevron, turn).map_err(|_| "unwritten");
    assert_eq!(arrows.ascending, written(Turn::Up)?);
    assert_eq!(arrows.descending, written(Turn::Down)?);
    let mut r = kde();
    r.list.ascending_arrow_up = None;
    assert!(table_look(&r)?.arrows.is_none());
    let mut r = kde();
    r.marks.arrow = None;
    assert_eq!(table_look(&r).err(), Some(Unmapped("marks.arrow")));
    Ok(())
}

/// A centred title moves half the arrow and its gap towards the leading
/// side in a sorted column (K163, K170); the arrow stands flush with the
/// header's trailing padding.
#[test]
fn a_sorted_title_makes_room_for_the_arrow() -> TestResult {
    let r = kde();
    let look = table_look(&r)?;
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
    assert_eq!(*log.borrow(), vec![Sent::Sort(1)]);
    Ok(())
}

/// A press on a cell chooses its row and gives the table the focus; then
/// the keys move the selection as a list's.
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
    for named in [key::Named::End, key::Named::Home, key::Named::ArrowDown] {
        assert!(send(&mut window, key(named), mouse::Cursor::Unavailable));
    }
    assert_eq!(
        *log.borrow(),
        vec![Sent::Row(2), Sent::Row(0), Sent::Row(2)]
    );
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
