//! The groove that begins and ends inside the ends of its bar
//! (`scrollbar.track.margin`, macos-rows.md MAC-60.52).

use native_theme::{Edges, PartPatch, ScrollbarRule, Stroke};

use super::*;

/// kde-breeze with a red groove with no line, `margin` from the bar's ends
/// where one is stated.
fn theme(margin: Option<Edges>) -> ResolvedTheme {
    let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
    let mut track = PartPatch::new()
        .fill(Paint::Solid(red))
        .stroke(Stroke::None);
    if let Some(margin) = margin {
        track = track.margin(margin);
    }
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().scrollbar(ScrollbarRule::new().track(track)))
        .resolve(&ThemeContext::light())
}

/// The groove's run and the handle of an area 200 by 200 over content 1000
/// by 1000 at `offset`, along the vertical bar and along the horizontal one,
/// each its start and its length.
fn along(
    r: &ResolvedTheme,
    offset: f32,
) -> Result<[[(f32, f32); 2]; 2], Box<dyn std::error::Error>> {
    let area = Rectangle::new(Point::ORIGIN, Size::new(200.0, 200.0));
    let ours = scroll::<(), iced::Renderer>(r, WidgetState::NONE, Scroll::Both, Space::new())?;
    let bars = ours.bars(
        area,
        area,
        Size::new(1000.0, 1000.0),
        Vector::new(offset, offset),
        ours.look.at_rest(),
    );
    let (v, h) = (bars.vertical.ok_or("none")?, bars.horizontal.ok_or("none")?);
    Ok([
        [v.run, v.handle].map(|part| (part.y, part.height)),
        [h.run, h.handle].map(|part| (part.x, part.width)),
    ])
}

/// The groove begins and ends as far inside the bar's ends as the theme
/// states, the top and the bottom one of an upright bar and the left and the
/// right one of a flat one, and the handle runs in it from end to end:
/// macOS 26's and 27's 3 and 3. Unstated it is the whole bar. Without the
/// code each is the whole bar.
#[test]
fn the_groove_ends_its_margin_inside_the_bar() -> TestResult {
    // A bar of kde-breeze is 179 long beside the other, 21 wide.
    let margin = Edges::new(4.0, 7.0, 6.0, 2.0);
    let stated = theme(Some(margin));
    for (offset, at_end) in [(0.0, false), (800.0, true)] {
        let [vertical, horizontal] = along(&stated, offset)?;
        let [whole, _] = along(&theme(None), offset)?;
        assert_eq!(whole[0], (0.0, 179.0), "unstated");
        for (parts, start, length) in [(vertical, 4.0, 169.0), (horizontal, 2.0, 170.0)] {
            let [run, handle] = parts;
            assert_eq!(run, (start, length));
            let from = if at_end {
                start + length - handle.1
            } else {
                start
            };
            assert!((handle.0 - from).abs() < 1e-3, "{handle:?} at {offset}");
        }
    }
    for preset in [Preset::MacosTahoe, Preset::MacosGoldenGate] {
        let r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        let [v, h] = &*scroll_look(&r, WidgetState::NONE)?.bars;
        assert_eq!([v.ends, h.ends], [[3.0; 2]; 2], "{preset:?}");
    }
    Ok(())
}

/// The groove is painted between its two margins and nothing of it beyond
/// them, and a press there is the bar's still: one at the foot moves the
/// handle to the groove's end. Without the code the groove is red from end
/// to end.
#[test]
fn nothing_of_the_groove_is_painted_at_its_ends() -> TestResult {
    let r = theme(Some(Edges::new(4.0, 0.0, 6.0, 0.0)));
    let content = Size::new(100.0, 1000.0);
    let area = area(&r, WidgetState::UNFOCUSED_VIEW, Scroll::Vertical, content)?;
    let mut window = Window::new(area, WINDOW)?;
    let _ = redraw(&mut window, mouse::Cursor::Unavailable);
    let shot = window.shot(1.0);
    // Beside the handle, which is 8 wide in the middle of 21.
    let red: Vec<u32> = (0..210)
        .filter(|y| same(window.pixel(&shot, 1.0, 181, *y), Some([255, 0, 0])))
        .collect();
    assert_eq!(red, (4..194).collect::<Vec<u32>>());
    let _ = press(&mut window, 190.0, 198.0);
    let moved = offset(&mut window, ID);
    assert_eq!(moved, Some(Vector::new(0.0, 800.0)));
    Ok(())
}

/// A handle as long as its run has no way to go: in a view so low, or so
/// narrow, that the least handle fills the groove between its margins, a
/// press on the handle, beside it or on a margin at either end, and a drag
/// from there, leave the content where it was scrolled to, in a bar beside
/// the content and in macos-tahoe's over it. Without the code each of them
/// shows the content's start.
#[test]
fn a_handle_with_no_way_to_go_moves_nothing() -> TestResult {
    use iced_core::widget::operation::scrollable::scroll_to;
    let beside = theme(Some(Edges::all(3.0)));
    let mut over = native_theme::Theme::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
    assert!(over.scrollbar.overlay_mode);
    over.scrollbar.reveal = None;
    for (what, r) in [("beside", &beside), ("over", &over)] {
        let least = r.scrollbar.min_thumb_length + 6.0;
        let along = [1.0, least / 2.0, least - 1.0];
        for (direction, size, content) in [
            (
                Scroll::Vertical,
                Size::new(200.0, least),
                Size::new(100.0, 1000.0),
            ),
            (
                Scroll::Horizontal,
                Size::new(least, 200.0),
                Size::new(1000.0, 100.0),
            ),
        ] {
            let upright = direction == Scroll::Vertical;
            let space = Space::new().width(content.width).height(content.height);
            let area = scroll(r, WidgetState::NONE, direction, space)?
                .width(size.width)
                .height(size.height)
                .id(ID);
            let mut window = Window::new(area.into(), WINDOW)?;
            let to = AbsoluteOffset {
                x: (!upright).then_some(500.0),
                y: upright.then_some(500.0),
            };
            window.operate(&mut scroll_to(widget::Id::new(ID), to));
            let scrolled = offset(&mut window, ID).ok_or("no area")?;
            assert_ne!(scrolled, Vector::ZERO);
            for from in along {
                // 1 in from the area's edge and 10, and a drag to its middle
                // and far past it.
                for across in [199.0, 190.0] {
                    let point = |along: f32| {
                        if upright {
                            (across, along)
                        } else {
                            (along, across)
                        }
                    };
                    let case = format!("{what}, {direction:?}, {from} along, {across} across");
                    let (x, y) = point(from);
                    let _ = redraw(&mut window, at(x, y));
                    let _ = press(&mut window, x, y);
                    assert_eq!(offset(&mut window, ID), Some(scrolled), "{case}: pressed");
                    for to in [least / 2.0 + 2.0, 500.0] {
                        let (x, y) = point(to);
                        let _ = move_to(&mut window, x, y);
                        assert_eq!(offset(&mut window, ID), Some(scrolled), "{case}: to {to}");
                    }
                    release(&mut window, x, y);
                }
            }
        }
    }
    Ok(())
}

/// A margin no groove can have is named, not drawn as another.
#[test]
fn a_margin_below_0_is_named() {
    let r = theme(Some(Edges::new(-1.0, 0.0, 0.0, 0.0)));
    let look = scroll_look(&r, WidgetState::NONE);
    assert_eq!(look.err(), Some(Unmapped("scrollbar.track(NONE).margin")));
}
