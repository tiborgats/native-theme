//! The handle's shadow (`scrollbar.thumb.shadows`), macOS 15's one pixel
//! round it, which no blur softens.

use native_theme::{PartPatch, ScrollbarRule, SystemOverrides};

use super::*;

/// macos-monterey in the dark scheme, its bars floating or beside the
/// content, with its handle's shadow or without.
fn theme(overlay: bool, shadow: bool) -> ResolvedTheme {
    let mut system = SystemOverrides::default();
    system.overlay_scrollbars = Some(overlay);
    let mut patch = ThemePatch::new();
    if !shadow {
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
            let bare = PartPatch::new().shadows(None);
            patch = patch.scrollbar(ScrollbarRule::new().states(state).thumb(bare));
        }
    }
    let mut r = native_theme::Theme::preset(Preset::MacosMonterey)
        .with_system_overrides(system)
        .with_patch(patch)
        .resolve(&ThemeContext::dark());
    r.scrollbar.reveal = None;
    r
}

/// The handle has its shadow in the states the theme states it in: floating
/// under the pointer and held, beside the content in every one; macOS 26
/// states none.
#[test]
fn the_handle_has_the_shadow_of_its_state() -> TestResult {
    let drawn = |r: &ResolvedTheme| -> Result<[bool; 4], Box<dyn std::error::Error>> {
        let look = scroll_look(r, WidgetState::NONE)?;
        let [bar, _] = &*look.bars;
        Ok(bar.thumbs.each_ref().map(Look::draws_shadow))
    };
    assert_eq!(drawn(&theme(true, true))?, [false, false, true, true]);
    assert_eq!(drawn(&theme(false, true))?, [true; 4]);
    let tahoe = native_theme::Theme::preset(Preset::MacosTahoe).resolve(&ThemeContext::dark());
    assert_eq!(drawn(&tahoe)?, [false; 4]);
    Ok(())
}

/// Under the pointer the floating handle, 11 wide and 2 from the area's
/// edge, darkens one pixel on each side of it by the shadow's black at
/// 46/255, and no other: not itself, which it does not lie under. Without
/// the code that paints it the two rows are the same.
#[test]
fn a_shadow_without_blur_is_a_line_round_the_handle() -> TestResult {
    let row = |shadow: bool| -> Result<Vec<[u8; 3]>, Box<dyn std::error::Error>> {
        let content = Size::new(100.0, 1000.0);
        let r = theme(true, shadow);
        let area = area(&r, WidgetState::NONE, Scroll::Vertical, content)?;
        let mut window = Window::new(area, WINDOW)?;
        // On the handle as it is at rest, 7 wide, which then grows.
        let _ = redraw(&mut window, at(195.0, 20.0));
        let shot = window.shot(1.0);
        let pixels: Option<Vec<_>> = (180..200)
            .map(|x| window.pixel(&shot, 1.0, x, 20))
            .collect();
        Ok(pixels.ok_or("no such pixel")?)
    };
    let (with, bare) = (row(true)?, row(false)?);
    for (x, (with, bare)) in (180..200).zip(with.into_iter().zip(bare)) {
        let under = if x == 186 || x == 198 { 46.0 } else { 0.0 };
        for (got, bare) in with.into_iter().zip(bare) {
            let want = f32::from(bare) * (1.0 - under / 255.0);
            assert!((f32::from(got) - want).abs() <= 2.0, "{x}: {got}, {want}");
        }
    }
    Ok(())
}
