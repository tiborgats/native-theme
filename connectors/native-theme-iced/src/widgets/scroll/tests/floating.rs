//! A bar laid over the content: where its handle stands across it, where a
//! press takes the handle, and the groove that comes with the pointer.

use native_theme::{Corners, PartPatch, ScrollbarRule, Timing, Transition};

use super::*;

/// The handle stands as far from the area's edge as `scrollbar.thumb`'s
/// margin says, off the bar and held, at the right, the bottom and, from
/// right to left, the left one: windows-11's 2 and 6 wide, both 3 from it
/// (windows-rows.md W-55), adwaita's 3 and 8 wide, 4 and 8 from it
/// (GN-84.19), macos-monterey's 7 and 11 wide, both 2 from it (MAC-CTL-10.1).
/// In the middle of its bar, windows-11's is 5 from it off the bar,
/// macos-monterey's 4.5 and 2.5.
#[test]
fn a_handle_stands_its_margin_from_the_edge() -> TestResult {
    let area = Rectangle::new(Point::ORIGIN, Size::new(200.0, 200.0));
    let content = Size::new(1000.0, 1000.0);
    for (preset, want) in [
        (Preset::Windows11, [[3.0, 2.0], [3.0, 6.0]]),
        (Preset::Adwaita, [[4.0, 3.0], [8.0, 8.0]]),
        (Preset::MacosMonterey, [[2.0, 7.0], [2.0, 11.0]]),
    ] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let context = ThemeContext::light().with_direction(direction);
            let r = native_theme::Theme::preset(preset).resolve(&context);
            let ours =
                scroll::<(), iced::Renderer>(&r, WidgetState::NONE, Scroll::Both, Space::new())?;
            assert!(ours.look.overlay, "{preset:?}");
            for (pointer, want) in [0, 3].into_iter().zip(want) {
                let [vertical, horizontal] = &*ours.look.bars;
                let widths = [vertical, horizontal]
                    .map(|bar| bar.widths(pointer).map(|w| w.map(|w| w.across)));
                let [Some(vertical), Some(horizontal)] = widths else {
                    return Err("no such pointer".into());
                };
                let widths = [vertical, horizontal];
                let bars = ours.bars(area, area, content, Vector::ZERO, widths);
                let vertical = bars.vertical.ok_or("no vertical bar")?.handle;
                let horizontal = bars.horizontal.ok_or("no horizontal bar")?.handle;
                let what = format!("{preset:?} {direction:?} {pointer}");
                let from_edge = match direction {
                    Direction::Rtl => vertical.x,
                    _ => 200.0 - vertical.x - vertical.width,
                };
                assert_eq!([from_edge, vertical.width], want, "{what}");
                let from_edge = 200.0 - horizontal.y - horizontal.height;
                assert_eq!([from_edge, horizontal.height], want, "{what}");
            }
        }
    }
    Ok(())
}

/// In a bar beside the content too the margin is the one on the side at the
/// area's edge, counted from the groove's side whatever its line takes: the
/// right one, the left one from right to left, the bottom one. kde-breeze,
/// which states none, has its handle, 8 wide in 21, in the middle of the 20
/// its line leaves.
#[test]
fn a_margin_is_the_one_at_the_areas_edge() -> TestResult {
    use native_theme::Edges;
    let themed = |direction, margin| {
        let thumb = PartPatch::new().margin(margin);
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_patch(ThemePatch::new().scrollbar(ScrollbarRule::new().thumb(thumb)))
            .resolve(&ThemeContext::light().with_direction(direction));
        scroll_look(&r, WidgetState::NONE)
    };
    let centred = scroll_look(&kde(), WidgetState::NONE)?.bars[0].at_rest();
    assert_eq!(centred, [21.0, 8.0, 6.0]);
    for (direction, margin) in [
        (Direction::Ltr, Edges::new(0.0, 2.0, 3.0, 1.0)),
        (Direction::Rtl, Edges::new(0.0, 1.0, 3.0, 2.0)),
    ] {
        let look = themed(direction, margin)?;
        let [vertical, horizontal] = look.at_rest();
        assert_eq!(vertical, [21.0, 8.0, 2.0], "{direction:?}");
        assert_eq!(horizontal, [21.0, 8.0, 3.0], "{direction:?}");
    }
    Ok(())
}

/// A press 1 from the area's edge, beside the handle as it is drawn, holds
/// it where it is, and a move then drags it: 40 of its 142 of travel, 225 of
/// the 800 to scroll, under adwaita, whose groove ends 9 inside the bar
/// (gnome-rows.md GN-92.30) and whose handle is 40 long; of 140.8, 227, under
/// windows-11, whose handle, a fifth of its run, keeps an arrow's 12 clear
/// of either end (windows-rows.md W-133). Without the code the press moves
/// the handle's middle there.
#[test]
fn a_press_at_the_very_edge_holds_a_floating_handle() -> TestResult {
    for (preset, want) in [(Preset::Adwaita, 225.0), (Preset::Windows11, 227.0)] {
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
        assert_eq!(moved, Some(Vector::new(0.0, want)), "{preset:?}");
    }
    Ok(())
}

/// adwaita's trough, red off the bar here and green under the pointer, goes
/// from one to the other by the groove's transition, in a bar that floats
/// and in one beside the content. Without the code it is green in the first
/// frame.
#[test]
fn a_groove_goes_to_its_look_by_its_transition() -> TestResult {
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
    for floats in [true, false] {
        r.scrollbar.overlay_mode = floats;
        let area = area(&r, WidgetState::NONE, Scroll::Vertical, content)?;
        let mut s = Timed::new(area, WINDOW)?;
        // In the trough, 8 wide in the middle of 11 and of 24, below the
        // handle.
        let trough = (191, 150);
        let (off, on) = (at(50.0, 50.0), at(195.0, 150.0));
        assert_eq!(s.at(0, off).px(trough), RED, "{floats}");
        assert_eq!(s.at(100, on).px(trough), RED, "{floats}: its start");
        assert!(s.redraw, "{floats}: the next frame");
        assert_between(s.at(200, on).px(trough), RED, GREEN, 0.5, "half-way");
        assert_eq!(s.at(300, on).px(trough), GREEN, "{floats}: its end");
        let _ = s.at(400, off);
        assert_between(s.at(500, off).px(trough), GREEN, RED, 0.5, "half-way back");
        assert_eq!(s.at(600, off).px(trough), RED, "{floats}: off the bar");
    }
    Ok(())
}

/// A handle that states no fades, as adwaita's, goes from its look at rest
/// to the one under the pointer by its transition, here from white to red
/// over 100 ms. Without the code it is red in the first frame, as it widens.
#[test]
fn a_handle_without_fades_goes_along_its_transition() -> TestResult {
    use crate::widgets::text_field::tests::reddened;
    // The groove, which goes along its own, is at once.
    let at_once = Transition {
        duration_ms: 0,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let r = reddened(
        Preset::Adwaita,
        WidgetState::HOVER,
        |patch, states, part| {
            let groove = PartPatch::new().transition(Some(at_once));
            patch.scrollbar(
                ScrollbarRule::new()
                    .states(states)
                    .thumb(part)
                    .track(groove),
            )
        },
    );
    let look = scroll_look(&r, WidgetState::NONE)?;
    let [bar, _] = &*look.bars;
    let fades = Fades::default();
    let mut ways = <[PartFade; 2]>::default();
    let start = Instant::now();
    for (ms, pointer, share, runs) in [
        (0, 0, 0.0, false),
        (1000, 2, 0.0, true),
        (1050, 2, 0.5, true),
        (1100, 2, 1.0, false),
    ] {
        let now = start + std::time::Duration::from_millis(ms);
        let running = bar.frame(&mut ways, pointer, look.thumb_state(pointer), now);
        assert_eq!(running, runs, "{ms}");
        let [_, way] = &ways;
        let handle = look.thumb(bar, pointer, (&fades, way));
        let fill = handle.and_then(|look| look.fill()).ok_or("no fill")?;
        let green = 1.0 - share;
        assert!((fill.g - green).abs() < 1e-3, "{ms}: {fill:?}");
    }
    Ok(())
}
