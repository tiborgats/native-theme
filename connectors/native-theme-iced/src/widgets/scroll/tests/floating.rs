//! A bar laid over the content: where its handle stands across it, where a
//! press takes the handle, and the groove that comes with the pointer.

use native_theme::{Corners, PartPatch, ScrollbarRule, Timing, Transition};

use super::*;

/// windows-11's bar is 12 wide off and under the pointer, its handle 2 and
/// 6, both 3 from the area's edge (windows-rows.md W-55), at the right, the
/// bottom and, from right to left, the left one. Centred in both, the handle
/// is 5 from it off the bar.
#[test]
fn a_handle_keeps_its_distance_from_the_edge_in_a_bar_as_wide() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let mut ours = scroll::<(), iced::Renderer>(&r, WidgetState::NONE, Scroll::Both, Space::new())?;
    assert!(ours.look.overlay);
    assert_eq!(ours.look.at_rest(), [[12.0, 2.0]; 2]);
    let area = Rectangle::new(Point::ORIGIN, Size::new(200.0, 200.0));
    let content = Size::new(1000.0, 1000.0);
    for (rtl, thick) in [(false, 2.0), (false, 6.0), (true, 2.0), (true, 6.0)] {
        ours.look.rtl = rtl;
        let bars = ours.bars(area, area, content, Vector::ZERO, [[12.0, thick]; 2]);
        let vertical = bars.vertical.ok_or("no vertical bar")?.handle;
        let horizontal = bars.horizontal.ok_or("no horizontal bar")?.handle;
        let from_edge = if rtl {
            vertical.x
        } else {
            200.0 - vertical.x - vertical.width
        };
        assert_eq!((from_edge, vertical.width), (3.0, thick), "{rtl}");
        let from_edge = 200.0 - horizontal.y - horizontal.height;
        assert_eq!((from_edge, horizontal.height), (3.0, thick), "{rtl}");
    }
    Ok(())
}

/// A press 1 from the area's edge, beside the handle as it is drawn, holds
/// it where it is, and a move then drags it: 40 of its 160 of travel, 200 of
/// the 800 to scroll. Without the code the press moves the handle's middle
/// there.
#[test]
fn a_press_at_the_very_edge_holds_a_floating_handle() -> TestResult {
    for preset in [Preset::Adwaita, Preset::Windows11] {
        let mut r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        assert!(r.scrollbar.overlay_mode, "{preset:?}");
        r.scrollbar.reveal = None;
        let content = Size::new(100.0, 1000.0);
        let area = area(&r, WidgetState::NONE, Scroll::Vertical, content)?;
        let mut window = Window::new(area, WINDOW)?;
        let _ = redraw(&mut window, at(199.0, 10.0));
        let _ = press(&mut window, 199.0, 10.0);
        let held = offset(&mut window, ID);
        assert_eq!(held, Some(Vector::ZERO), "{preset:?}: no jump");
        let _ = move_to(&mut window, 199.0, 50.0);
        let moved = offset(&mut window, ID);
        assert_eq!(moved, Some(Vector::new(0.0, 200.0)), "{preset:?}");
    }
    Ok(())
}

/// adwaita's trough, red off the bar here and green under the pointer, goes
/// from one to the other by the groove's transition. Without the code it is
/// green in the first frame.
#[test]
fn a_floating_groove_goes_to_its_look_by_its_transition() -> TestResult {
    const RED: [u8; 3] = [255, 0, 0];
    const GREEN: [u8; 3] = [0, 255, 0];
    let track = |red, green| {
        ScrollbarRule::new().track(
            PartPatch::new()
                .fill(Paint::Solid(native_theme::Color::rgb(red, green, 0.0)))
                .corners(Corners::uniform(0.0))
                .transition(Some(Transition {
                    duration_ms: 200,
                    delay_ms: 0,
                    timing: Timing::Linear,
                })),
        )
    };
    let patch = ThemePatch::new()
        .scrollbar(track(1.0, 0.0))
        .scrollbar(track(0.0, 1.0).states(WidgetState::HOVER_WITHIN))
        .scrollbar(track(0.0, 1.0).states(WidgetState::HOVER));
    let mut r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light().with_motion(MotionPreference::Full));
    assert!(r.scrollbar.overlay_mode);
    r.scrollbar.reveal = None;
    let content = Size::new(100.0, 1000.0);
    let area = area(&r, WidgetState::NONE, Scroll::Vertical, content)?;
    let mut s = Timed::new(area, WINDOW)?;
    // In the trough, 8 wide in the middle of 11 and of 24, below the handle.
    let trough = (191, 150);
    let (off, on) = (at(50.0, 50.0), at(195.0, 150.0));
    assert_eq!(s.at(0, off).px(trough), RED);
    assert_eq!(s.at(100, on).px(trough), RED, "its start");
    assert!(s.redraw, "the next frame");
    assert_between(s.at(200, on).px(trough), RED, GREEN, 0.5, "half-way");
    assert_eq!(s.at(300, on).px(trough), GREEN, "its end");
    let _ = s.at(400, off);
    assert_between(s.at(500, off).px(trough), GREEN, RED, 0.5, "half-way back");
    assert_eq!(s.at(600, off).px(trough), RED, "off the bar");
    Ok(())
}
