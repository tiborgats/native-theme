//! The groove painted narrower than it is (`scrollbar.track_painted_width`,
//! gnome-rows.md GN-84.19).

use native_theme::{
    PartPatch, ScrollbarPatch, ScrollbarRule, Stroke, StrokeAlign, ThemePatch, WidgetPatchMap,
};

use super::*;

/// kde-breeze with a red groove with no line, painted `width` wide.
fn theme(width: Option<f32>, line: Stroke) -> ResolvedTheme {
    let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
    let track = PartPatch::new()
        .fill(native_theme::Paint::Solid(red))
        .stroke(line);
    let mut patch = ThemePatch::new();
    if let Some(width) = width {
        let painted = ScrollbarPatch::new().track_painted_width(width);
        patch = patch.widget_rules(WidgetPatchMap::new().scrollbar(painted));
    }
    let patch = patch.scrollbar(ScrollbarRule::new().track(track));
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light())
}

/// The columns of a vertical bar's 21 (179 to 199) that are `color` at
/// `row`, under the handle, which stands at the view's top.
fn columns(
    r: &ResolvedTheme,
    color: [u8; 3],
    row: u32,
) -> Result<Vec<u32>, Box<dyn std::error::Error>> {
    let content = Size::new(100.0, 1000.0);
    let area = area(r, WidgetState::UNFOCUSED_VIEW, Scroll::Vertical, content)?;
    let mut window = Window::new(area, WINDOW)?;
    let _ = redraw(&mut window, mouse::Cursor::Unavailable);
    let shot = window.shot(1.0);
    Ok((170..210)
        .filter(|x| same(window.pixel(&shot, 1.0, *x, row), Some(color)))
        .collect())
}

/// The groove's fill and line are painted as wide as the theme states, in
/// the middle of the groove's own 21; a groove that states no such width,
/// and one that states more than its own, is painted whole. Without the
/// reader all three are the last.
#[test]
fn the_groove_is_painted_in_the_stated_width() -> TestResult {
    let red = [255, 0, 0];
    let painted = columns(&theme(Some(7.0), Stroke::None), red, 150)?;
    assert_eq!(painted, (186..193).collect::<Vec<u32>>());
    let whole = (179..200).collect::<Vec<u32>>();
    for width in [None, Some(40.0)] {
        assert_eq!(columns(&theme(width, Stroke::None), red, 150)?, whole);
    }
    let green = native_theme::Color::rgb(0.0, 1.0, 0.0);
    let line = Stroke::uniform_aligned(1.0, green, StrokeAlign::Inside);
    let lined = columns(&theme(Some(7.0), line), [0, 255, 0], 150)?;
    assert_eq!(lined, [186, 192], "its line");
    Ok(())
}

/// The handle stands where it stands in the groove's own width, and the
/// groove takes a press across all of it.
#[test]
fn the_handle_and_the_press_keep_the_grooves_own_width() -> TestResult {
    let [whole, narrow] = [None, Some(7.0)].map(|width| theme(width, Stroke::None));
    let handle = |r: &ResolvedTheme| -> Result<[f32; 3], Box<dyn std::error::Error>> {
        let look = scroll_look(r, WidgetState::UNFOCUSED_VIEW)?;
        let [bar, _] = &*look.bars;
        Ok(bar.at_rest())
    };
    assert_eq!(handle(&whole)?, handle(&narrow)?);
    for r in [&whole, &narrow] {
        let content = Size::new(100.0, 1000.0);
        let area = area(r, WidgetState::NONE, Scroll::Vertical, content)?;
        let mut window = Window::new(area, WINDOW)?;
        let _ = press(&mut window, 180.0, 150.0);
        let moved = offset(&mut window, ID).ok_or("no area")?;
        assert!(moved.y > 0.0, "a press beside the painted groove");
    }
    Ok(())
}
