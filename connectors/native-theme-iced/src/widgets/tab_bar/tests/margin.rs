//! A tab's margin, which is paint alone.

use native_theme::{Corners, Edges, PartPatch, TabRule, ThemePatch};

use super::*;

const RED: native_theme::Color = native_theme::Color::rgb(1.0, 0.0, 0.0);

/// kde-breeze's tabs, those in `state` square boxes of red without a line,
/// `margin` from their places.
fn boxed(state: WidgetState, margin: Edges) -> ResolvedTheme {
    let part = PartPatch::new()
        .fill(solid(RED))
        .stroke(Stroke::uniform(0.0, RED))
        .corners(Corners::uniform(0.0))
        .margin(margin);
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().tab(TabRule::new().states(state).tab(part)))
        .resolve(&ThemeContext::light())
}

/// Whether the pixel at `(x, y)` is red.
fn is_red(window: &Window<'_>, shot: &[u8], x: f32, y: f32) -> bool {
    near(px(window, shot, x, y), crate::to_color(RED), 2.0)
}

/// The selected tab's box is drawn 4 in at its left, 2 at its top and 3 over
/// its right neighbour, and the tabs' places and labels stay where they are
/// without a margin. Without the reader the box fills its place.
#[test]
fn a_tabs_box_is_drawn_its_margin_from_its_place() -> TestResult {
    let r = boxed(WidgetState::SELECTED, Edges::new(2.0, -3.0, 0.0, 4.0));
    let plain = boxed(WidgetState::SELECTED, Edges::all(0.0));
    let (mut window, _) = three(&r, 1)?;
    let (without, _) = three(&plain, 1)?;
    assert_eq!(nodes(&window), nodes(&without));
    let (_, tabs) = nodes(&window);
    let tab = *tabs.get(1).ok_or("no tab")?;
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    let red = |x: f32, y: f32| is_red(&window, &shot, x, y);
    // kde-breeze's indicator line lies along the top: read below it.
    let (left, right, low) = (tab.x.round(), (tab.x + tab.width).round(), tab.y + 24.0);
    for (x, drawn) in [
        (left + 1.0, false),
        (left + 3.0, false),
        (left + 5.0, true),
        (right - 1.0, true),
        (right + 1.0, true),
        (right + 4.0, false),
    ] {
        assert_eq!(red(x, low), drawn, "{x} of {tab:?}");
    }
    let margin = tab_bar_look(&r, true)?
        .tabs
        .get(index_of(true, 0, 0).ok_or("no state")?)
        .ok_or("no look")?
        .margin;
    assert_eq!(
        margin.inside(tab),
        Rectangle {
            x: tab.x + 4.0,
            y: tab.y + 2.0,
            width: tab.width - 1.0,
            height: tab.height - 2.0,
        }
    );
    Ok(())
}

/// A hovered tab that reaches 3 over the one after it is drawn over it,
/// though that one is later in the bar.
#[test]
fn a_tab_that_reaches_out_lies_over_its_neighbour() -> TestResult {
    let r = boxed(WidgetState::HOVER, Edges::new(0.0, -3.0, 0.0, 0.0));
    let (mut window, _) = three(&r, 2)?;
    let (_, tabs) = nodes(&window);
    let first = *tabs.first().ok_or("no tab")?;
    let shot = shot_at(&mut window, at(first.center()));
    let right = (first.x + first.width).round();
    let low = first.y + 24.0;
    assert!(is_red(&window, &shot, right + 1.0, low), "{first:?}");
    assert!(!is_red(&window, &shot, right + 4.0, low), "{first:?}");
    Ok(())
}
