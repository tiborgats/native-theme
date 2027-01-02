//! What shows a floating bar that hides, and when it hides.

use std::time::Duration;

use iced_core::time::Instant;
use native_theme::ScrollbarReveal;

use super::*;

/// kde-breeze with floating bars that hide 1000 ms after `reveal`.
fn hiding(reveal: Option<ScrollbarReveal>, wait: Option<u32>) -> ResolvedTheme {
    let mut r = kde();
    r.scrollbar.overlay_mode = true;
    r.scrollbar.reveal = reveal;
    r.timings.scrollbar_auto_hide_ms = wait;
    r
}

/// The area of `r` over content higher than it.
fn window_of(r: &ResolvedTheme) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let high = Size::new(100.0, 1000.0);
    let area = area(r, WidgetState::NONE, Scroll::Vertical, high)?;
    Ok(Window::new(area, WINDOW)?)
}

/// Whether the vertical bar is drawn in the frame `ms` after `start`, the
/// pointer at `cursor`, and the time of the next frame asked for.
fn bar_at(
    window: &mut Window<'_>,
    (start, ms): (Instant, u64),
    cursor: mouse::Cursor,
) -> (bool, window::RedrawRequest) {
    let asked = window
        .frame(start + Duration::from_millis(ms), cursor)
        .asked;
    let shot = window.shot(1.0);
    // The groove's column: the handle and the groove differ from the page.
    let drawn = (0..200).any(|y| !same(window.pixel(&shot, 1.0, 190, y), Some([255; 3])));
    (drawn, asked)
}

/// A bar that hides comes with a scroll and goes 1000 ms after the last one,
/// the frame it goes in asked for at once; the pointer over the area shows
/// it only under `ScrollOrPointer`, by each of its moves, and a pointer that
/// rests there does not keep it. Without the reader it shows while the
/// pointer is over the area and with nothing else.
#[test]
fn a_hidden_bar_comes_with_a_scroll_and_goes_after_the_wait() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let inside = at(50.0, 50.0);
    for (reveal, by_pointer) in [
        (ScrollbarReveal::Scroll, false),
        (ScrollbarReveal::ScrollOrBar, false),
        (ScrollbarReveal::ScrollOrPointer, true),
    ] {
        let r = hiding(Some(reveal), Some(1000));
        let mut window = window_of(&r)?;
        let start = Instant::now();
        let shows = |window: &mut Window<'_>, ms: u64, cursor| {
            let (drawn, _) = bar_at(window, (start, ms), cursor);
            drawn
        };
        assert!(!shows(&mut window, 0, none), "{reveal:?}: at the start");
        assert!(!shows(&mut window, 10, inside), "{reveal:?}: resting");

        let _ = move_to(&mut window, 50.0, 50.0);
        assert_eq!(shows(&mut window, 100, inside), by_pointer, "{reveal:?}");
        let _ = move_to(&mut window, 52.0, 50.0);
        assert_eq!(shows(&mut window, 900, inside), by_pointer, "{reveal:?}");
        assert_eq!(
            shows(&mut window, 1800, inside),
            by_pointer,
            "{reveal:?}: 900 after the last move"
        );
        assert!(
            !shows(&mut window, 1900, inside),
            "{reveal:?}: 1000 after it"
        );

        wheel(&mut window, mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 });
        assert!(shows(&mut window, 3000, none), "{reveal:?}: scrolled");
        let (drawn, asked) = bar_at(&mut window, (start, 3999), none);
        assert!(drawn, "{reveal:?}: 999 after the scroll");
        let hides = start + Duration::from_millis(4000);
        assert_eq!(asked, window::RedrawRequest::At(hides), "{reveal:?}");
        assert!(!shows(&mut window, 4000, none), "{reveal:?}: hidden");
    }
    Ok(())
}

/// How dark the bar's handle is in the frame `ms` after `start`: 0 with no
/// bar drawn.
fn darkness(
    window: &mut Window<'_>,
    (start, ms): (Instant, u64),
) -> Result<f32, Box<dyn std::error::Error>> {
    let at = start + Duration::from_millis(ms);
    let _ = window.frame(at, mouse::Cursor::Unavailable);
    let shot = window.shot(1.0);
    // On the handle, 40 long, after one notch of 60 and after two.
    let handle = window.pixel(&shot, 1.0, 190, 38).ok_or("no pixel")?;
    Ok(handle.iter().map(|c| f32::from(255 - c)).sum())
}

/// A bar that hides comes over `scrollbar.reveal_transition` and goes over
/// `scrollbar.hide_transition` after the wait, half drawn half way, a scroll
/// while it goes turning it round from where it stands. Unread it is whole
/// and gone at once. The way out runs for a user who asks for reduced motion
/// too, as the theme states it then, and not for one who asks for none.
#[test]
fn a_bar_fades_in_and_out() -> TestResult {
    let linear = |duration_ms| {
        Some(native_theme::Transition {
            duration_ms,
            delay_ms: 0,
            timing: native_theme::Timing::Linear,
        })
    };
    let mut r = hiding(Some(ScrollbarReveal::Scroll), Some(1000));
    r.scrollbar.reveal_transition = linear(200);
    r.scrollbar.hide_transition = linear(400);
    let down = mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 };
    let mut window = window_of(&r)?;
    let start = Instant::now();
    // Each part fades by itself, so the groove shows through the handle.
    let near = |got: f32, want: f32| (got - want).abs() <= want * 0.1 + 4.0;
    assert_eq!(darkness(&mut window, (start, 0))?, 0.0, "hidden");
    wheel(&mut window, down);
    assert_eq!(darkness(&mut window, (start, 1000))?, 0.0, "it sets off");
    let coming = darkness(&mut window, (start, 1100))?;
    let whole = darkness(&mut window, (start, 1200))?;
    assert!(whole > 0.0, "drawn");
    assert!(near(coming, whole / 2.0), "half in: {coming} of {whole}");
    assert_eq!(darkness(&mut window, (start, 1999))?, whole, "shown");
    assert_eq!(darkness(&mut window, (start, 2000))?, whole, "it sets off");
    let going = darkness(&mut window, (start, 2200))?;
    assert!(near(going, whole / 2.0), "half out: {going} of {whole}");
    wheel(&mut window, down);
    let turned = darkness(&mut window, (start, 2200))?;
    assert!(near(turned, going), "turned round: {turned}");
    assert_eq!(darkness(&mut window, (start, 2400))?, whole, "back");
    let _ = darkness(&mut window, (start, 3200))?;
    assert_eq!(darkness(&mut window, (start, 3600))?, 0.0, "gone");

    for (motion, fades) in [
        (native_theme::MotionPreference::Reduced, true),
        (native_theme::MotionPreference::None, false),
    ] {
        r.context.motion = motion;
        let mut window = window_of(&r)?;
        let _ = darkness(&mut window, (start, 0))?;
        wheel(&mut window, down);
        let shown = darkness(&mut window, (start, 1000))?;
        assert!(shown > 0.0, "{motion:?}: it comes at once");
        let _ = darkness(&mut window, (start, 2000))?;
        let going = darkness(&mut window, (start, 2200))?;
        assert_eq!(going > 0.0, fades, "{motion:?}: {going}");
    }
    Ok(())
}

/// The pointer on a hidden bar's strip shows it under `ScrollOrBar`, and
/// under `ScrollOrPointer` as a move in the view, not under `Scroll`; on a
/// bar that shows it keeps it under each, without asking for a further
/// frame while it rests there, and the 1000 ms start as it leaves. Without
/// the strip's part the bar goes under the resting pointer, and with the
/// wait started anew at each frame a resting view is drawn once a wait.
#[test]
fn the_pointer_on_a_bar_keeps_it() -> TestResult {
    let (strip, inside) = (at(190.0, 100.0), at(50.0, 50.0));
    for (reveal, by_strip) in [
        (ScrollbarReveal::Scroll, false),
        (ScrollbarReveal::ScrollOrBar, true),
        (ScrollbarReveal::ScrollOrPointer, true),
    ] {
        let mut window = window_of(&hiding(Some(reveal), Some(1000)))?;
        let start = Instant::now();
        let shows = |window: &mut Window<'_>, ms: u64, cursor| {
            let (drawn, _) = bar_at(window, (start, ms), cursor);
            drawn
        };
        assert!(!shows(&mut window, 0, mouse::Cursor::Unavailable));
        let _ = move_to(&mut window, 190.0, 100.0);
        assert_eq!(shows(&mut window, 100, strip), by_strip, "{reveal:?}");
        assert_eq!(shows(&mut window, 9000, strip), by_strip, "{reveal:?}");

        wheel(&mut window, mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 });
        let _ = move_to(&mut window, 190.0, 100.0);
        assert!(shows(&mut window, 9100, strip), "{reveal:?}: scrolled");
        assert!(shows(&mut window, 20_000, strip), "{reveal:?}: resting");
        let (drawn, asked) = bar_at(&mut window, (start, 20_010), strip);
        assert!(drawn, "{reveal:?}: resting on");
        assert_eq!(asked, window::RedrawRequest::Wait, "{reveal:?}");

        let _ = move_to(&mut window, 50.0, 50.0);
        assert!(shows(&mut window, 20_100, inside), "{reveal:?}: left");
        assert!(shows(&mut window, 21_050, inside), "{reveal:?}: 950 after");
        assert!(!shows(&mut window, 21_100, inside), "{reveal:?}: hidden");
    }
    Ok(())
}

/// A handle held keeps the bar, and the wait starts at the first frame after
/// it is let go off the bar; a bar that is hidden takes no press.
#[test]
fn a_held_handle_keeps_the_bar() -> TestResult {
    let r = hiding(Some(ScrollbarReveal::Scroll), Some(1000));
    let mut window = window_of(&r)?;
    let none = mouse::Cursor::Unavailable;
    let start = Instant::now();
    let _ = bar_at(&mut window, (start, 0), none);
    let _ = press(&mut window, 190.0, 150.0);
    assert_eq!(offset(&mut window, ID).map(|at| at.y), Some(0.0), "hidden");
    release(&mut window, 190.0, 150.0);

    wheel(&mut window, mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 });
    assert!(bar_at(&mut window, (start, 100), none).0);
    let _ = press(&mut window, 190.0, 20.0);
    assert!(bar_at(&mut window, (start, 5000), none).0, "held");
    release(&mut window, 190.0, 20.0);
    assert!(bar_at(&mut window, (start, 5900), none).0, "let go");
    assert!(!bar_at(&mut window, (start, 6900), none).0, "hidden again");
    Ok(())
}

/// A theme that states only one of what shows the bars and how long keeps
/// them as one that states neither: shown while the pointer is over the area.
#[test]
fn a_bar_without_its_wait_follows_the_pointer() -> TestResult {
    for (reveal, wait) in [
        (None, None),
        (None, Some(1000)),
        (Some(ScrollbarReveal::Scroll), None),
    ] {
        let mut window = window_of(&hiding(reveal, wait))?;
        let start = Instant::now();
        let (over, _) = bar_at(&mut window, (start, 0), at(50.0, 50.0));
        let (still, _) = bar_at(&mut window, (start, 9000), at(50.0, 50.0));
        let (away, _) = bar_at(&mut window, (start, 9100), at(250.0, 250.0));
        assert_eq!((over, still, away), (true, true, false), "{reveal:?}");
    }
    Ok(())
}
