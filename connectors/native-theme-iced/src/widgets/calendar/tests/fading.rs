//! A calendar that fades in by `calendar.popup`'s transition.

use std::time::Duration;

use iced_core::time::Instant;
use iced_core::window;
use native_theme::{Paint, Timing, Transition};

use super::*;
use crate::widgets::drop_down::tests::{drawn, px, send};
use crate::widgets::text_field::tests::{El, Window, assert_between};

const WHITE: [u8; 3] = [255; 3];

/// What the frame at `at` shows at `points`.
fn frame(
    window: &mut Window<'_>,
    at: Instant,
    points: [Point; 2],
) -> Result<[[u8; 3]; 2], &'static str> {
    let none = mouse::Cursor::Unavailable;
    let _ = send(
        window,
        Event::Window(window::Event::RedrawRequested(at)),
        none,
    );
    let shot = drawn(window, none);
    let [a, b] = points.map(|at| px(&shot, at.x, at.y));
    Ok([a.ok_or("no pixel")?, b.ok_or("no pixel")?])
}

/// A pixel of a calendar's panel, filled `panel`, and one of its button over
/// a white window, half way through the popup's transition of 200 ms and at
/// its end, and half way again after the calendar was closed.
fn opened_twice(
    panel: native_theme::Color,
) -> Result<[[[u8; 3]; 2]; 3], Box<dyn std::error::Error>> {
    let mut r = theme(Preset::KdeBreeze, Direction::Ltr);
    r.calendar.popup.fill = Paint::solid(panel);
    r.calendar.popup.transition = Some(Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::Linear,
    });
    let made = |shown: bool| -> crate::Mapped<El<'static>> {
        let style = crate::styles::aw::date_picker(&r)?;
        let text = iced_widget::text("Date");
        let picker = DatePicker::new(shown, DATE, text, (), |_| ()).style(style);
        Ok(date_picker(&r, picker))
    };
    let mut window = Window::new(made(true)?, SIZE)?;
    let layout = {
        let mut overlay = (window.element.as_widget_mut())
            .overlay(
                &mut window.tree,
                Layout::new(&window.node),
                &window.renderer,
                &Rectangle::with_size(SIZE),
                Vector::ZERO,
            )
            .ok_or("no calendar")?;
        overlay.as_overlay_mut().layout(&window.renderer, SIZE)
    };
    let panel = layout.bounds();
    let ok = Parts::of(Layout::new(&layout)).ok_or("no parts")?.submit;
    // Above the month's row, and past the button's line and before its mark.
    let points = [
        Point::new(panel.center_x(), panel.y + 4.0),
        Point::new(ok.x + 6.0, ok.center_y()),
    ];
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let first = frame(&mut window, at(0), points)?;
    assert_eq!(first, [WHITE; 2], "the first frame");
    let half = frame(&mut window, at(100), points)?;
    let whole = frame(&mut window, at(200), points)?;
    window.rebuild(made(false)?);
    let closed = frame(&mut window, at(300), points)?;
    assert_eq!(closed, [WHITE; 2], "closed at once");
    window.rebuild(made(true)?);
    let _ = frame(&mut window, at(400), points)?;
    let again = frame(&mut window, at(500), points)?;
    Ok([half, whole, again])
}

/// The calendar's panel, in the theme's colour, is half there half way
/// through its popup's transition, and its button half over it; the one
/// opened after it was closed begins anew. Without the code both are whole
/// in the first frame.
#[test]
fn a_calendar_fades_in() -> TestResult {
    let red = [255, 0, 0];
    let [half, whole, again] = opened_twice(native_theme::Color::rgb(1.0, 0.0, 0.0))?;
    assert_between(half[0], WHITE, red, 0.5, "the panel half way");
    assert_eq!(whole[0], red, "the panel");
    assert_between(again[0], WHITE, red, 0.5, "opened again");

    // Breeze's button lets the panel through: on a white one over the white
    // window its pixel goes evenly from white.
    let [half, whole, _] = opened_twice(native_theme::Color::rgb(1.0, 1.0, 1.0))?;
    assert_eq!(whole[0], WHITE, "the white panel");
    assert_ne!(whole[1], WHITE, "the button has its own fill");
    assert_between(half[1], WHITE, whole[1], 0.5, "the button half way");
    Ok(())
}
