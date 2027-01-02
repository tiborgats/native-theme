use iced_core::keyboard::{self, key::Named};
use iced_core::{Vector, mouse};
use native_theme::{Preset, ThemeContext};

use super::super::tests::kde;
use super::super::{ContextWait, Entry, context, menu_look};
use super::*;
use crate::widgets::drop_down::tests::{key_event, send, send_told};
use crate::widgets::text_field::tests::{TestResult, Window};

/// The window the menus open in: 400 high, so a menu of [`ROWS`] rows is
/// taller.
const SIZE: Size = Size::new(500.0, 400.0);

/// The rows of the long menu, as the showcase's.
const ROWS: usize = 40;

/// Where the menu is opened.
const PLACE: Point = Point::new(100.0, 80.0);

/// A menu of `count` rows 29 high, the panel's margin 4 above and below,
/// `height` high, its scrollers `reach` high: Q45's and Q49's menus
/// (kde-more.md K1005, K1090, K1091; `PM_MenuVMargin` 4, the items 29
/// high).
fn laid(count: usize, height: f32, reach: Option<f32>) -> Laid {
    let (margin, row) = (4.0, 29.0);
    let spans: Vec<(f32, f32)> = (0..count)
        .map(|i| {
            let top = margin + row * i as f32;
            (top, top + row)
        })
        .collect();
    let natural = margin + row * count as f32 + margin;
    Laid {
        height,
        end: natural - height,
        spans,
        pads: [margin, margin],
        reach,
        every: Some(Duration::from_millis(50)),
        turn: None,
    }
}

/// Q49's menu of 37 rows at `height`: 599 at 1, 299 at 2, its scrollers
/// 10 high (`PM_MenuScrollerHeight`, K823).
fn q49(height: f32) -> Laid {
    laid(37, height, Some(10.0))
}

/// Page Down or Page Up from `offset` with every row enabled.
fn paged(laid: &Laid, offset: f32, forward: bool) -> Option<(usize, f32)> {
    laid.page(offset, forward, |_| true).flatten()
}

/// K1005: a scroller's first step brings a row's edge to the scroller's
/// height from the menu's outer edge, 24 down at 1 and 5 at 2, each later
/// one a row; up, 1 at 1 from 1126 and 11 at 2 from 1107, the places the
/// hover's steps down reach.
#[test]
fn a_scrollers_step_stops_where_qmenus_does() {
    let at_1 = laid(60, 599.0, Some(10.0));
    assert_eq!(at_1.step(0.0, true), 24.0, "the first step down at 1");
    assert_eq!(at_1.step(24.0, true), 53.0, "the next, a row");
    assert_eq!(at_1.step(1126.0, false), 1125.0, "up at 1: item 39 by 1");
    let at_2 = laid(60, 299.0, Some(10.0));
    assert_eq!(at_2.step(0.0, true), 5.0, "the first step down at 2");
    assert_eq!(at_2.step(1107.0, false), 1096.0, "up at 2: item 38 by 11");
    assert_eq!(at_1.step(at_1.end, true), at_1.end, "no step past the end");
    assert_eq!(at_1.step(0.0, false), 0.0, "no step before the start");
}

/// K1092: Down past the view scrolls the row it makes current to where a
/// scroller's step stops: 24 the first time at 1 (Down #20), then 29; 5 at
/// 2 (Down #9); and Up from the first row, wrapping to the last, takes the
/// menu to its end.
#[test]
fn a_key_reveals_its_row_where_a_step_stops() {
    let at_1 = q49(599.0);
    assert_eq!(at_1.reveal(0.0, 20), 24.0);
    assert_eq!(at_1.reveal(24.0, 21), 53.0);
    assert_eq!(at_1.reveal(24.0, 5), 24.0, "a row in view moves nothing");
    let at_2 = q49(299.0);
    assert_eq!(at_2.reveal(0.0, 9), 5.0);
    assert_eq!(at_2.reveal(0.0, 36), at_2.end, "the wrap to the last row");
    assert_eq!(at_2.reveal(at_2.end, 0), 0.0, "and back to the first");
}

/// K1090 at 2: Page Down from the top makes rows 9, 18, 27 and 36 current,
/// item 0's y 4 → −261 → −512 → −773 → −778; after a scroll by Down (row
/// 11 current at 260..289) row 12 at y 10.
#[test]
fn page_down_at_2_goes_as_qmenus() {
    let menu = q49(299.0);
    let mut offset = 0.0;
    let mut seen = Vec::new();
    for _ in 0..4 {
        let (row, to) = paged(&menu, offset, true).unwrap_or((usize::MAX, f32::NAN));
        offset = to;
        seen.push((row, 4.0 - offset));
    }
    assert_eq!(
        seen,
        vec![(9, -261.0), (18, -512.0), (27, -773.0), (36, -778.0)]
    );
    assert_eq!(
        paged(&menu, 63.0, true),
        Some((12, 342.0)),
        "row 12 at y 10"
    );
}

/// K1091 at 2: Page Up from the end makes rows 27, 18, 9 and 0 current,
/// item 0's y −778 → −513 → −262 → −1 → 4.
#[test]
fn page_up_at_2_goes_as_qmenus() {
    let menu = q49(299.0);
    let mut offset = menu.end;
    let mut seen = Vec::new();
    for _ in 0..4 {
        let (row, to) = paged(&menu, offset, false).unwrap_or((usize::MAX, f32::NAN));
        offset = to;
        seen.push((row, 4.0 - offset));
    }
    assert_eq!(seen, vec![(27, -513.0), (18, -262.0), (9, -1.0), (0, 4.0)]);
}

/// K1090 and K1091 at 1: Page Down from the top makes row 20 current with
/// the menu at its end at once, then row 36 with no scroll; Page Up from
/// the end row 16 and the menu at its top, then row 0 with no scroll.
#[test]
fn the_page_keys_at_1_go_as_qmenus() {
    let menu = q49(599.0);
    assert_eq!(paged(&menu, 0.0, true), Some((20, menu.end)));
    assert_eq!(paged(&menu, menu.end, true), Some((36, menu.end)));
    assert_eq!(paged(&menu, menu.end, false), Some((16, 0.0)));
    assert_eq!(paged(&menu, 0.0, false), Some((0, 0.0)));
}

/// A page key whose row a key cannot make current makes none and leaves
/// the scroll (not measured); without scrollers the page keys are the
/// menu's own.
#[test]
fn a_page_key_on_a_disabled_row_makes_none_current() {
    let menu = q49(599.0);
    assert_eq!(menu.page(0.0, true, |row| row != 20), Some(None));
    assert_eq!(laid(37, 599.0, None).page(0.0, true, |_| true), None);
}

/// K1005: the top scroller only once the rows have scrolled, the bottom
/// one until they reach their end; the rows' view between the shown ones,
/// inside the panel's margin.
#[test]
fn the_scrollers_show_where_the_rows_can_scroll() {
    let menu = q49(599.0);
    assert!(!menu.shown(0.0, true) && menu.shown(0.0, false));
    assert!(menu.shown(24.0, true) && menu.shown(24.0, false));
    assert!(menu.shown(menu.end, true) && !menu.shown(menu.end, false));
    assert_eq!(
        menu.view(0.0),
        (4.0, 585.0),
        "inside the margin and the bottom scroller"
    );
    assert_eq!(menu.view(24.0), (14.0, 585.0));
    assert_eq!(menu.view(menu.end), (14.0, 595.0));
}

/// K1005: the pointer resting on the bottom scroller steps the rows every
/// 50 ms from when it came there, and asks for the frame of the next step;
/// moving to the top one starts its count anew.
#[test]
fn the_pointer_on_a_scroller_steps_every_50_ms() -> TestResult {
    let mut scroll = Scroll {
        laid: Some(laid(60, 599.0, Some(10.0))),
        ..Scroll::default()
    };
    let start = Instant::now();
    let later = |ms: u64| {
        start
            .checked_add(Duration::from_millis(ms))
            .ok_or("no instant")
    };
    let (moved, next) = scroll.hover(true, start);
    assert!(!moved, "no step at once");
    assert_eq!(next, Some(later(50)?));
    let (moved, next) = scroll.hover(true, later(120)?);
    assert!(moved);
    assert_eq!(scroll.offset, 53.0, "two steps: 24, then a row");
    assert_eq!(next, Some(later(150)?));
    let (moved, _) = scroll.hover(false, later(130)?);
    assert!(!moved, "the top one's count starts anew");
    let (moved, _) = scroll.hover(false, later(180)?);
    assert!(moved);
    assert_eq!(scroll.offset, 52.0, "up: row 2's top at 10");
    Ok(())
}

/// The time between two steps is `menu.scroll_step_ms`, and a theme that
/// states none has a resting pointer scroll nothing; a fixed 50 ms would
/// step twice by 120 under each.
#[test]
fn the_themes_time_is_a_scrollers_step() -> TestResult {
    for (ms, steps, next_ms) in [(Some(80), 1, Some(160)), (None, 0, None)] {
        let mut r = kde();
        r.menu.scroll_step_ms = ms;
        let every = Scrollers::of(&r, true)?.ok_or("no scrollers")?.every;
        let menu = laid(60, 599.0, Some(10.0));
        let mut scroll = Scroll {
            laid: Some(Laid { every, ..menu }),
            ..Scroll::default()
        };
        let start = Instant::now();
        let later = |ms: u64| start.checked_add(Duration::from_millis(ms));
        let _ = scroll.hover(true, start);
        let (_, next) = scroll.hover(true, later(120).ok_or("no instant")?);
        let want = if steps == 1 { 24.0 } else { 0.0 };
        assert_eq!(scroll.offset, want, "{ms:?}");
        assert_eq!(next, next_ms.and_then(later), "{ms:?}");
    }
    Ok(())
}

/// Page Down scrolls the rows by `menu.page_scroll` of their view, and not
/// at all where the theme states no part; a whole view would be 591 under
/// each.
#[test]
fn the_themes_part_is_a_page() {
    for (part, want) in [(Some(0.9), 531.9), (Some(0.5), 295.5), (None, 0.0)] {
        let mut r = kde();
        r.menu.page_scroll = part;
        let menu = laid(60, 599.0, None);
        let mut scroll = Scroll {
            laid: Some(Laid {
                turn: page_scroll(&r),
                ..menu
            }),
            ..Scroll::default()
        };
        assert_eq!(scroll.turn(true), part.is_some(), "{part:?}");
        let off = (scroll.offset - want).abs();
        assert!(off < 0.01, "{part:?}: {}", scroll.offset);
        let _ = scroll.turn(false);
        assert_eq!(scroll.offset, 0.0, "{part:?}: back");
    }
}

/// K1005: the scrollers' chevrons lie where QMenu's lie in its menu 599
/// high, its margin 4 and its scrollers 10 high: the top one through
/// (38.5, 10.5), (43, 6), (47.5, 10.5) and the bottom one through (38.5,
/// 588.5), (43, 593), (47.5, 588.5), x 43 the scroller's middle; drawn at
/// scale 1, no pixel rounding moving them. The arrows are written from
/// `marks.arrow` with `menu.scroller_arrow`'s own pen, K42's, as kde-breeze
/// states it.
#[test]
fn the_scrollers_arrows_lie_on_qmenus_chevrons() -> TestResult {
    let r = kde();
    let pen = r.menu.scroller_arrow(WidgetState::NONE);
    assert!(
        pen.stated.contains(IconStated::STROKE_WIDTH),
        "no pen stated"
    );
    let scrollers = Scrollers::of(&r, true)?.ok_or("no scrollers")?;
    let scroll = Scroll {
        offset: 24.0,
        laid: Some(laid(60, 599.0, Some(10.0))),
        ..Scroll::default()
    };
    let menu = Rectangle::new(Point::ORIGIN, Size::new(86.0, 599.0));
    let [top, bottom] = scroll.boxes_at(menu, [0.0, 0.0]);
    for (up, rect, want) in [
        (true, top, [(47.5, 10.5), (43.0, 6.0), (38.5, 10.5)]),
        (false, bottom, [(38.5, 588.5), (43.0, 593.0), (47.5, 588.5)]),
    ] {
        let rect = rect.ok_or("a scroller not shown")?;
        let (arrow, centre) = scrollers.arrow(rect, up);
        let lines = (arrow.ok_or("no arrow")?)
            .lines_at(centre)
            .ok_or("no lines")?;
        let [line] = lines.as_slice() else {
            return Err(format!("{} lines", lines.len()).into());
        };
        assert_eq!(line.len(), want.len(), "up {up}: {line:?}");
        for (point, (x, y)) in line.iter().zip(want) {
            assert!(
                (point.x - x).abs() < 1e-4 && (point.y - y).abs() < 1e-4,
                "up {up}: {line:?}"
            );
        }
    }
    Ok(())
}

/// A closed menu keeps no scroll: the one opened again starts at its top.
#[test]
fn a_closed_menu_forgets_its_scroll() {
    let wait = ContextWait {
        open: true,
        scroll: Scroll {
            offset: 100.0,
            laid: Some(q49(599.0)),
            ..Scroll::default()
        },
        ..ContextWait::default()
    };
    assert_eq!(wait.closed().scroll, Scroll::default());
}

/// A window of a context menu of [`ROWS`] rows over an empty underlay.
fn long_window(r: &ResolvedTheme) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let entries: Vec<Entry<'static, (), iced::Renderer>> = (1..=ROWS)
        .map(|row| Entry::new(r, &format!("Item {row}")).on_press_maybe(Some(())))
        .collect();
    let underlay = iced_widget::container(iced_widget::Space::new())
        .width(Length::Fill)
        .height(Length::Fill);
    let menu = context(r, underlay, entries, Vec::new())?;
    Ok(Window::new(Element::from(menu), SIZE)?)
}

/// The open menu's box and its entries, as laid out; `None` where it is
/// closed.
fn open(window: &mut Window<'_>) -> Option<(Rectangle, Vec<Rectangle>)> {
    let viewport = Rectangle::with_size(window.size);
    let mut overlay = window.element.as_widget_mut().overlay(
        &mut window.tree,
        Layout::new(&window.node),
        &window.renderer,
        &viewport,
        Vector::ZERO,
    )?;
    let node = overlay
        .as_overlay_mut()
        .layout(&window.renderer, window.size);
    let content = Layout::new(&node).children().next()?;
    Some((
        content.bounds(),
        content.children().map(|entry| entry.bounds()).collect(),
    ))
}

fn at(point: Point) -> mouse::Cursor {
    mouse::Cursor::Available(point)
}

/// The pointer moved to `point`.
fn moved_to(window: &mut Window<'_>, point: Point) {
    let _ = send(
        window,
        Event::Mouse(mouse::Event::CursorMoved { position: point }),
        at(point),
    );
}

/// The menu opened by a right click at [`PLACE`].
fn right_click(window: &mut Window<'_>) {
    moved_to(window, PLACE);
    for event in [
        mouse::Event::ButtonPressed(mouse::Button::Right),
        mouse::Event::ButtonReleased(mouse::Button::Right),
    ] {
        let _ = send(window, Event::Mouse(event), at(PLACE));
    }
}

/// `named` pressed with the pointer at [`PLACE`].
fn key(window: &mut Window<'_>, named: Named) {
    let event = key_event(keyboard::Key::Named(named), None, false);
    let _ = send(window, event, at(PLACE));
}

/// The panel's margin above and below the rows, and the scrollers'
/// height, under `r`.
fn margins(r: &ResolvedTheme) -> Result<([f32; 2], f32), Box<dyn std::error::Error>> {
    let (pads, _) = menu_look(r)?.pads(0);
    let reach = r.menu.scroller(WidgetState::NONE).min_size[1].ok_or("no scroller height")?;
    Ok((pads, reach))
}

/// Under kde-breeze a context menu of 40 rows in a window 400 high is cut
/// to one pixel less than the window, at its top (K1005: 599 on 600, at y
/// 0), its first row the panel's margin below its top; End takes its last
/// row's bottom to the margin above its foot, Home back; Up from the first
/// row wraps to the last and the end (K1005); and a menu opened again after
/// Escape starts at its top.
#[test]
fn a_long_context_menu_is_cut_to_its_window_and_led_by_its_keys() -> TestResult {
    let r = kde();
    let ([above, below], _) = margins(&r)?;
    let mut window = long_window(&r)?;
    right_click(&mut window);
    let (menu, rows) = open(&mut window).ok_or("a right click opens it")?;
    assert_eq!(menu.height, SIZE.height - SHORT_OF_WINDOW);
    assert_eq!(menu.y, 0.0, "cut to the window, at its top");
    let first = |rows: &[Rectangle]| rows.first().map(|row| row.y);
    let last = |rows: &[Rectangle]| rows.last().map(|row| row.y + row.height);
    assert_eq!(first(&rows), Some(menu.y + above));
    key(&mut window, Named::End);
    let (menu, rows) = open(&mut window).ok_or("open after End")?;
    assert_eq!(
        last(&rows),
        Some(menu.y + menu.height - below),
        "End: the end"
    );
    key(&mut window, Named::Home);
    let (menu, rows) = open(&mut window).ok_or("open after Home")?;
    assert_eq!(first(&rows), Some(menu.y + above), "Home: the start");
    key(&mut window, Named::ArrowUp);
    let (menu, rows) = open(&mut window).ok_or("open after Up")?;
    assert_eq!(last(&rows), Some(menu.y + menu.height - below), "Up wraps");
    key(&mut window, Named::Escape);
    assert!(open(&mut window).is_none(), "closed by Escape");
    right_click(&mut window);
    let (menu, rows) = open(&mut window).ok_or("opened again")?;
    assert_eq!(
        first(&rows),
        Some(menu.y + above),
        "opened again at its top"
    );
    Ok(())
}

/// Under kde-breeze, Home then Page Down makes current the row under the
/// bottom scroller's first pixel row and brings its top to the menu's top
/// edge, the rows not scrolled before (K1090).
#[test]
fn page_down_brings_the_row_under_the_bottom_scroller_to_the_top() -> TestResult {
    let r = kde();
    let (_, reach) = margins(&r)?;
    let mut window = long_window(&r)?;
    right_click(&mut window);
    let (menu, rows) = open(&mut window).ok_or("open")?;
    let line = menu.y + menu.height - reach + 0.5;
    let target = rows
        .iter()
        .position(|row| row.y <= line && line < row.y + row.height)
        .ok_or("no row under the line")?;
    key(&mut window, Named::Home);
    key(&mut window, Named::PageDown);
    let (menu, rows) = open(&mut window).ok_or("open after Page Down")?;
    assert_eq!(rows.get(target).map(|row| row.y), Some(menu.y));
    Ok(())
}

/// Under kde-breeze the pointer resting on the bottom scroller scrolls the
/// rows: after 60 ms, one step, a row's bottom then at the scroller's
/// height above the menu's foot (K1005); a press and a release on it
/// publish nothing and keep the menu open.
#[test]
fn the_bottom_scroller_steps_and_takes_no_click() -> TestResult {
    let r = kde();
    let ([_, below], reach) = margins(&r)?;
    let mut window = long_window(&r)?;
    right_click(&mut window);
    let (menu, _) = open(&mut window).ok_or("open")?;
    let on = Point::new(
        menu.x + menu.width / 2.0,
        menu.y + menu.height - below - reach / 2.0,
    );
    moved_to(&mut window, on);
    let later = Instant::now()
        .checked_add(Duration::from_millis(60))
        .ok_or("no instant")?;
    let _ = send(
        &mut window,
        Event::Window(window::Event::RedrawRequested(later)),
        at(on),
    );
    let (menu, rows) = open(&mut window).ok_or("open after the step")?;
    let line = menu.y + menu.height - reach;
    assert!(
        rows.iter()
            .any(|row| (row.y + row.height - line).abs() < EDGE),
        "a row ends at the line: {rows:?}"
    );
    for event in [
        mouse::Event::ButtonPressed(mouse::Button::Left),
        mouse::Event::ButtonReleased(mouse::Button::Left),
    ] {
        let (captured, told) = send_told(&mut window, Event::Mouse(event), at(on));
        assert!(captured, "{event:?} is the scroller's");
        assert_eq!(told, 0, "{event:?} publishes nothing");
    }
    assert!(open(&mut window).is_some(), "still open");
    Ok(())
}

/// A theme that states no `menu.scroll_step_ms`, under `QMenu`, or no
/// `menu.page_scroll`, under `GtkPopoverMenu`, keeps no row out of reach: a
/// wheel's line, Down past the view and End still scroll the menu, and Home
/// takes it back. Were either asked by the wheel or those keys, the first
/// row would stay where it is.
#[test]
fn the_wheel_and_the_keys_scroll_a_menu_of_no_stated_step() -> TestResult {
    let mut qt = kde();
    qt.menu.scroll_step_ms = None;
    let mut gtk = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    gtk.menu.interaction = Some(native_theme::MenuInteraction::GtkPopoverMenu);
    gtk.menu.page_scroll = None;
    for (what, r) in [("QMenu", qt), ("GtkPopoverMenu", gtk)] {
        let mut window = long_window(&r)?;
        right_click(&mut window);
        let (menu, _) = open(&mut window).ok_or("open")?;
        let first = |window: &mut Window<'_>| {
            open(window).and_then(|(_, rows)| rows.first().map(|row| row.y))
        };
        let start = first(&mut window).ok_or("no rows")?;
        let over = Point::new(menu.x + menu.width / 2.0, menu.y + menu.height / 2.0);
        let wheel = mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
        };
        let _ = send(&mut window, Event::Mouse(wheel), at(over));
        let now = first(&mut window).ok_or("closed by the wheel")?;
        assert!(now < start, "{what}, the wheel: {now}");
        key(&mut window, Named::Home);
        assert_eq!(first(&mut window), Some(start), "{what}, Home");
        for _ in 1..ROWS {
            key(&mut window, Named::ArrowDown);
        }
        let now = first(&mut window).ok_or("closed by Down")?;
        assert!(now < start, "{what}, Down: {now}");
        key(&mut window, Named::Home);
        key(&mut window, Named::End);
        let now = first(&mut window).ok_or("closed by End")?;
        assert!(now < start, "{what}, End: {now}");
    }
    Ok(())
}

/// Under adwaita, which states no scrollers, a long context menu is cut to
/// its window and a wheel's line scrolls it as `iced_aw`'s `Menu` scrolls.
#[test]
fn without_scrollers_the_wheel_scrolls_as_iced_aws_menu() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let ([above, _], _) = menu_look(&r)?.pads(0);
    let mut window = long_window(&r)?;
    right_click(&mut window);
    let (menu, rows) = open(&mut window).ok_or("open")?;
    assert_eq!(menu.height, SIZE.height);
    let first = rows.first().map(|row| row.y).ok_or("no rows")?;
    assert_eq!(first, menu.y + above);
    let over = Point::new(menu.x + menu.width / 2.0, menu.y + menu.height / 2.0);
    let wheel = mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
    };
    let _ = send(&mut window, Event::Mouse(wheel), at(over));
    let (_, rows) = open(&mut window).ok_or("open after the wheel")?;
    assert_eq!(rows.first().map(|row| row.y), Some(first - AW_LINE));
    Ok(())
}
