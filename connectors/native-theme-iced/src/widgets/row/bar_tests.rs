//! The bar at the start of a selected row, in the list, the side bar and
//! the table.

use iced_core::{Element, Length, Rectangle, Size};
use iced_widget::Space;
use native_theme::{
    Corners, Direction, Edges, ListRule, Paint, PartPatch, Preset, SidebarRule, Theme,
    ThemeContext, ThemePatch,
};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Window};
use crate::widgets::{Column, List, ListRow, SideBar, Table};

const SIZE: Size = Size::new(200.0, 160.0);
const RED: [u8; 3] = [255, 0, 0];

/// A square bar 3 by 16 in red, 4 from the row's start, as WinUI's is laid, the
/// margin on the side a preset states it on in `direction`.
fn pill(direction: Direction) -> PartPatch {
    let (left, right) = match direction {
        Direction::Rtl => (0.0, 4.0),
        _ => (4.0, 0.0),
    };
    PartPatch::new()
        .fill(Paint::solid(native_theme::Color::rgb(1.0, 0.0, 0.0)))
        .min_size([Some(3.0), Some(16.0)])
        .corners(Corners::uniform(0.0))
        .margin(Edges {
            left,
            right,
            ..Edges::ZERO
        })
}

/// Windows 11 whose selected rows have [`pill`], read in `direction`.
fn theme(direction: Direction) -> ResolvedTheme {
    let selected = WidgetState::SELECTED;
    let list = ListRule::new()
        .states(selected)
        .selection_indicator(pill(direction));
    let side = SidebarRule::new()
        .states(selected)
        .selection_indicator(pill(direction));
    Theme::preset(Preset::Windows11)
        .with_patch(ThemePatch::new().list(list).sidebar(side))
        .resolve(&ThemeContext::light().with_direction(direction))
}

/// A row's content, 30 high.
fn blank() -> El<'static> {
    Space::new()
        .width(Length::Fixed(40.0))
        .height(Length::Fixed(30.0))
        .into()
}

fn rows() -> Vec<ListRow<'static, (), iced::Renderer>> {
    (0..3).map(|_| ListRow::new(blank())).collect()
}

/// The box round every red pixel the window draws, and how many there are;
/// `None` where there is none.
fn red(window: &mut Window<'_>) -> Option<(Rectangle, usize)> {
    let shot = window.shot(1.0);
    let (width, height) = (window.size.width as u32, window.size.height as u32);
    let found: Vec<(u32, u32)> = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .filter(|(x, y)| window.pixel(&shot, 1.0, *x, *y) == Some(RED))
        .collect();
    let (left, right) = (
        found.iter().map(|(x, _)| *x).min()?,
        found.iter().map(|(x, _)| *x).max()?,
    );
    let (top, bottom) = (
        found.iter().map(|(_, y)| *y).min()?,
        found.iter().map(|(_, y)| *y).max()?,
    );
    let bounds = Rectangle {
        x: left as f32,
        y: top as f32,
        width: (right - left + 1) as f32,
        height: (bottom - top + 1) as f32,
    };
    Some((bounds, found.len()))
}

/// The second row's box in a list or side bar.
fn second_row(window: &Window<'_>) -> Option<Rectangle> {
    let rows = crate::widgets::rows::content(iced_core::Layout::new(&window.node))?;
    let second = rows.children().nth(1)?;
    Some(second.bounds())
}

/// The chosen row of a list and of a side bar has its bar at its start, 4
/// in from its highlight and in the middle of its height, at the other end
/// from right to left. Without it a WinUI row is told by its fill alone.
#[test]
fn a_chosen_row_has_its_bar() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = theme(direction);
        let state = WidgetState::SELECTED;
        let list: El<'static> = List::new(&r, rows(), Some(1), |_| ())?.into();
        let side: El<'static> = SideBar::new(&r, rows(), 1, |_| ())?.into();
        for (what, element, margin) in [
            ("list", list, r.list.highlight(state).margin),
            ("sidebar", side, r.sidebar.item(state).margin),
        ] {
            let mut window = Window::new(element, SIZE)?;
            let row = second_row(&window).ok_or("no row")?;
            let (bar, count) = red(&mut window).ok_or_else(|| format!("{what}: no bar"))?;
            assert_eq!((bar.width, bar.height, count), (3.0, 16.0, 48), "{what}");
            let (inset, margin_there) = if direction == Direction::Rtl {
                (row.x + row.width - bar.x - bar.width, margin.right)
            } else {
                (bar.x - row.x, margin.left)
            };
            let off = inset - margin_there - 4.0;
            assert!(off.abs() <= 0.5, "{what}: {inset}");
            let middle = row.center_y() + (margin.top - margin.bottom) / 2.0;
            assert!((bar.center_y() - middle).abs() <= 0.5, "{what}: {bar:?}");
        }
    }
    Ok(())
}

/// A list with no row chosen has no bar.
#[test]
fn a_row_not_chosen_has_no_bar() -> TestResult {
    let r = theme(Direction::Ltr);
    let list: El<'static> = List::new(&r, rows(), None, |_| ())?.into();
    assert_eq!(red(&mut Window::new(list, SIZE)?), None);
    Ok(())
}

/// A table's chosen row has one bar, in its first cell. Drawn with each
/// cell's highlight it would stand in every column.
#[test]
fn a_tables_row_has_one_bar() -> TestResult {
    let r = theme(Direction::Ltr);
    let columns = (0..2)
        .map(|_| Column::new(blank()).width(Length::Fixed(80.0)))
        .collect();
    let cells = (0..3).map(|_| vec![blank(), blank()]).collect();
    let table: Table<'static, (), iced::Renderer> =
        Table::new(&r, columns, cells, Some(1), |_| ())?;
    let element: Element<'static, (), iced_core::Theme, iced::Renderer> = table.into();
    let (bar, count) = red(&mut Window::new(element, SIZE)?).ok_or("no bar")?;
    assert_eq!((bar.width, bar.height, count), (3.0, 16.0, 48));
    assert!(bar.x < 80.0, "{bar:?}");
    Ok(())
}

/// kde-breeze states no bar, and no row of it has one.
#[test]
fn a_silent_theme_has_no_bars() -> TestResult {
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    for enabled in [true, false] {
        let list = crate::widgets::list::list_look(&r, enabled)?;
        assert!(list.rows.iter().all(|row| !row.look.has_bar()));
    }
    Ok(())
}
