//! A menu that fades in by its panel's transition and out by
//! `menu.exit_transition`.

use std::time::Duration;

use iced_core::keyboard::key::Named;
use iced_core::time::Instant;
use native_theme::{MenuRule, PartPatch, ThemePatch, Timing, Transition};

use super::*;
use crate::widgets::drop_down::tests::named;
use crate::widgets::text_field::tests::assert_between;

const RED: [u8; 3] = [255, 0, 0];
const WHITE: [u8; 3] = [255; 3];

/// kde-breeze with a red menu that casts no shadow, which comes in 200 ms
/// and goes in 400, each at an even pace.
fn fading() -> ResolvedTheme {
    let linear = |duration_ms| Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let [red, green, blue] = RED;
    let fill = native_theme::Color::from_srgb8(red, green, blue, u8::MAX);
    let panel = PartPatch::new()
        .fill(native_theme::Paint::solid(fill))
        .shadows(None)
        .transition(Some(linear(200)));
    let mut r = shared::kde();
    r.apply_patch(&ThemePatch::new().menu(MenuRule::new().panel(panel)));
    r.menu.exit_transition = Some(linear(400));
    r
}

fn row(r: &ResolvedTheme, label: &str) -> Entry<'static, (), iced::Renderer> {
    Entry::new(r, label).on_press_maybe(Some(()))
}

/// The middle of `row`, past its text.
fn past_text(row: Rectangle) -> Point {
    Point::new(row.x + row.width - 12.0, row.center_y())
}

/// A window whose frames come at times of the test's own, its pointer at
/// rest.
struct Timed {
    window: Window<'static>,
    pointer: Point,
    start: Instant,
}

impl Timed {
    fn new(window: Window<'static>, pointer: Point) -> Self {
        Self {
            window,
            pointer,
            start: Instant::now(),
        }
    }

    /// The pixel at `point` in the frame `ms` in.
    fn at(&mut self, ms: u64, point: Point) -> Result<[u8; 3], &'static str> {
        let now = self.start + Duration::from_millis(ms);
        let redraw = Event::Window(window::Event::RedrawRequested(now));
        let _ = send(&mut self.window, redraw, at(self.pointer));
        let shot = shot(&mut self.window, at(self.pointer));
        (self.window)
            .pixel(&shot, 1.0, point.x.round() as u32, point.y.round() as u32)
            .ok_or("no pixel")
    }
}

/// A bar's menu and a context menu are half there half way through the
/// panel's transition. Once Escape has closed them nothing of them is open,
/// and what they drew is there whole in the next frame, half there half way
/// through the exit and gone at its end, while a press where it stands goes
/// on to what lies under it. Without the two motions' readers the menu is
/// red in its first frame and gone in the one after Escape.
#[test]
fn a_menu_fades_in_and_out() -> TestResult {
    let r = fading();
    for bar in [true, false] {
        let rows = ["First", "Second"].map(|label| row(&r, label)).into();
        let (window, pointer, last) = if bar {
            let mut window = bar_of(&r, rows)?;
            let file = *titles(&window).first().ok_or("no title")?;
            let _ = click(&mut window, file.center());
            let menu = open(&mut window).into_iter().next().ok_or("not open")?;
            let last = *menu.rows.last().ok_or("no row")?;
            (window, file.center(), last)
        } else {
            let mut window = context_window_of(&r, rows)?;
            let pointer = Point::new(100.0, 80.0);
            right_click(&mut window, pointer);
            let (_, rows) = context_open(&mut window).ok_or("not open")?;
            (window, pointer, *rows.last().ok_or("no row")?)
        };
        let on = past_text(last);
        let mut timed = Timed::new(window, pointer);
        for (ms, part) in [(0, 0.0), (100, 0.5), (200, 1.0), (300, 1.0)] {
            let what = format!("bar {bar}, {ms} ms in");
            assert_between(timed.at(ms, on)?, WHITE, RED, part, &what);
        }

        assert!(named(&mut timed.window, Named::Escape), "bar {bar}");
        let is_open = if bar {
            !open(&mut timed.window).is_empty()
        } else {
            context_open(&mut timed.window).is_some()
        };
        assert!(!is_open, "bar {bar}: closed at once");
        for (ms, part) in [(1000, 1.0), (1200, 0.5), (1400, 0.0)] {
            let what = format!("bar {bar}, {ms} ms in");
            assert_between(timed.at(ms, on)?, WHITE, RED, part, &what);
            if ms == 1200 {
                let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
                assert!(!send(&mut timed.window, press, at(on)), "{what}: a press");
            }
        }
    }
    Ok(())
}

/// A submenu of a bar's menu that opens where the one before it stood fades
/// in as its own: of two rows one under the other, the upper one above the
/// window's middle opens its two rows downward and the lower one upward, so
/// both stand at one place. Told by where it stands, the second would be
/// there whole in its first frame.
#[test]
fn a_submenu_fades_in_at_the_place_of_another() -> TestResult {
    let mut r = fading();
    r.menu.exit_transition = None;
    r.menu.submenu_offset = None;
    // The pointer alone then opens the second in the place of the first, in
    // one move.
    r.menu.interaction = None;
    r.timings.menu_hover_open_ms = None;
    r.timings.menu_hover_close_ms = None;
    let window_of = |high: f32| -> Result<Window<'static>, Box<dyn std::error::Error>> {
        let submenu = |label| {
            let rows = ["One", "Two"].map(|label| row(&r, label)).into();
            Entry::new(&r, label).submenu(rows)
        };
        let menus = vec![(title("File"), vec![submenu("Upper"), submenu("Lower")])];
        let size = Size::new(SIZE.width, high);
        let mut window = Window::new(framed(bar(&r, menus)?, None), size)?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let _ = shot(&mut window, mouse::Cursor::Unavailable);
        Ok(window)
    };
    let rows = |window: &mut Window<'_>| -> Result<[Rectangle; 2], &'static str> {
        let menu = open(window).into_iter().next().ok_or("not open")?;
        <[Rectangle; 2]>::try_from(menu.rows).map_err(|_| "not two rows")
    };
    let [_, lower] = rows(&mut window_of(SIZE.height)?)?;
    let mut window = window_of((2.0 * lower.y).round())?;
    let [upper, lower] = rows(&mut window)?;

    hover(&mut window, upper.center());
    let menus = open(&mut window);
    let first = menus.get(1).ok_or("no submenu")?;
    let on = past_text(*first.rows.last().ok_or("no row")?);
    let mut timed = Timed::new(window, upper.center());
    let _ = timed.at(0, on)?;
    assert_between(timed.at(300, on)?, WHITE, RED, 1.0, "the first");

    timed.pointer = lower.center();
    let position = lower.center();
    let moved = Event::Mouse(mouse::Event::CursorMoved { position });
    let _ = send(&mut timed.window, moved, at(position));
    let menus = open(&mut timed.window);
    let second = menus.get(1).ok_or("no second submenu")?;
    let off = second.items.position() - first.items.position();
    assert!(off.x.abs() < 0.01 && off.y.abs() < 0.01, "{off:?} apart");
    for (ms, part) in [(1000, 0.0), (1100, 0.5), (1200, 1.0)] {
        let what = format!("the second, {ms} ms in");
        assert_between(timed.at(ms, on)?, WHITE, RED, part, &what);
    }
    Ok(())
}

/// A submenu closed by Left fades out beside its menu, which stays whole.
/// Were what the menus draw kept for all of them alone, the submenu would be
/// gone at once.
#[test]
fn a_closed_submenu_fades_out_beside_its_menu() -> TestResult {
    let r = fading();
    let submenu = ["One", "Two"].map(|label| row(&r, label)).into();
    let entries = vec![Entry::new(&r, "More").submenu(submenu), row(&r, "Last")];
    let mut window = context_window_of(&r, entries)?;
    let pointer = Point::new(100.0, 80.0);
    right_click(&mut window, pointer);
    let _ = shot(&mut window, at(pointer));
    assert!(named(&mut window, Named::ArrowDown));
    assert!(named(&mut window, Named::ArrowRight));
    let places: Vec<Point> = (context_menus(&mut window).iter())
        .filter_map(|(_, rows)| rows.last().copied().map(past_text))
        .collect();
    let [menu, submenu] = places[..] else {
        return Err(format!("{} menus open", places.len()).into());
    };
    let mut timed = Timed::new(window, pointer);
    let _ = timed.at(0, submenu)?;
    assert_between(timed.at(300, submenu)?, WHITE, RED, 1.0, "open");
    assert!(named(&mut timed.window, Named::ArrowLeft));
    assert_eq!(context_menus(&mut timed.window).len(), 1, "closed at once");
    for (ms, part) in [(1000, 1.0), (1200, 0.5), (1400, 0.0)] {
        let what = format!("{ms} ms in");
        assert_between(timed.at(ms, submenu)?, WHITE, RED, part, &what);
        assert_between(timed.at(ms, menu)?, WHITE, RED, 1.0, "the menu");
    }
    Ok(())
}
