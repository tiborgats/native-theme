//! A segment's margin, which is paint alone.

use native_theme::{Corners, Edges, PartPatch, SegmentedControlRule, ThemePatch};

use super::*;

const RED: native_theme::Color = native_theme::Color::rgb(1.0, 0.0, 0.0);

/// The chosen segment's box is drawn 4 in at its left and 2 over the segment
/// at its right, where the theme states the segments' gap (kde-breeze) and
/// where it states none and the control has a track (material-3), and the
/// segments' places stay where they are without a margin. Without the reader
/// the box fills its place.
#[test]
fn a_segments_box_is_drawn_its_margin_from_its_place() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Material3] {
        let theme = |margin: Edges| {
            let part = PartPatch::new()
                .fill(native_theme::Paint::solid(RED))
                .stroke(Stroke::uniform(0.0, RED))
                .corners(Corners::uniform(0.0))
                .margin(margin);
            let rule = SegmentedControlRule::new()
                .states(WidgetState::SELECTED)
                .segment(part);
            native_theme::Theme::preset(preset)
                .with_patch(ThemePatch::new().segmented_control(rule))
                .resolve(&ThemeContext::light())
        };
        let r = theme(Edges::new(3.0, -2.0, 3.0, 4.0));
        assert_eq!(
            r.segmented_control.segment_gap.is_some(),
            preset == Preset::KdeBreeze
        );
        let (mut window, _) = window_of(&r, 0, true)?;
        let (without, _) = window_of(&theme(Edges::all(0.0)), 0, true)?;
        assert_eq!(segments(&window), segments(&without), "{preset:?}");
        let chosen = *segments(&window).first().ok_or("no segment")?;
        let shot = window.shot(1.0);
        let red = |x: f32, y: f32| near(px(&window, &shot, x, y), crate::to_color(RED), 2.0);
        let left = chosen.x.round();
        // Left of the label.
        let middle = chosen.center_y().round();
        for (x, drawn) in [(left + 2.0, false), (left + 5.0, true)] {
            assert_eq!(red(x, middle), drawn, "{preset:?}: {x} of {chosen:?}");
        }
        let foot = (chosen.y + chosen.height).round();
        assert!(!red(left + 20.0, foot - 2.0), "{preset:?}: below the box");
        if r.segmented_control.segment_gap.is_some() {
            let right = (chosen.x + chosen.width).round();
            assert!(red(right, middle), "{preset:?}: over the next one");
            assert!(!red(right + 3.0, middle), "{preset:?}");
        }
    }
    Ok(())
}
