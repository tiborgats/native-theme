//! The ring round a check box and a radio button with their label that comes
//! along a stated transition (`FocusIndicator::transition`).

use native_theme::{Timing, Transition};

use super::*;

/// The pixel in the middle of the ring's upper side, 3 to 1 above the whole
/// control, in the window drawn now.
fn side(window: &mut Window<'_>) -> Result<[u8; 3], Box<dyn std::error::Error>> {
    let whole = bounds(window).ok_or("no control")?;
    let shot = window.shot(1.0);
    let at = (whole.center_x() as u32, (whole.y - 2.0) as u32);
    Ok(window.pixel(&shot, 1.0, at.0, at.1).ok_or("outside")?)
}

/// A ring of 200 ms, GNOME's time, is half in 100 ms after the frame that
/// shows the focus, whole at 200, with no frame asked for then. Without the
/// transition read it is whole at once.
#[test]
fn the_containers_ring_comes_along_its_transition() -> TestResult {
    let mut own = ring(None);
    own.transition = Some(Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::Linear,
    });
    let r = ringed(Some(own), Direction::Ltr);
    for which in [Control::Checkbox, Control::Radio] {
        let mut window = Window::new(swatched(&r, which)?, SIZE)?;
        let start = Instant::now() + Duration::from_secs(1);
        let _ = window.redraw_at(start);
        let none = side(&mut window)?;
        let _ = focus_by_key(&mut window);
        for (ms, part) in [(100, 0.0), (200, 0.5), (300, 1.0)] {
            let asked = window.redraw_at(start + Duration::from_millis(ms)).asked;
            let what = format!("{which:?} at {ms} ms");
            assert_between(side(&mut window)?, none, [255, 0, 0], part, &what);
            let want = if ms < 300 {
                RedrawRequest::NextFrame
            } else {
                RedrawRequest::Wait
            };
            assert_eq!(asked, want, "{what}");
        }
    }
    Ok(())
}
