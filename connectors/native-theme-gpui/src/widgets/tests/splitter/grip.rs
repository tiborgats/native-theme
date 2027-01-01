//! The mark in the middle of a splitter's handle (`splitter.grip`).

use gpui::size;
use native_theme::Corners;

use super::*;

/// The grip's size across the split and along it, wider than the line.
const SIZE: [f32; 2] = [5.0, 24.0];

/// [`three_fills`], and a grip of [`SIZE`] in corners of 2, filled blue at
/// rest, red under the pointer and green while pressed.
fn with_grip(r: &mut ResolvedTheme) {
    three_fills(r);
    let grip = |c| {
        PartPatch::new()
            .fill(Paint::Solid(c))
            .min_size(SIZE.map(Some))
            .corners(Corners::uniform(2.0))
    };
    r.apply_patch(
        &ThemePatch::new()
            .splitter(SplitterRule::new().grip(grip(BLUE)))
            .splitter(
                SplitterRule::new()
                    .states(WidgetState::HOVER)
                    .grip(grip(RED)),
            )
            .splitter(
                SplitterRule::new()
                    .states(WidgetState::PRESSED)
                    .grip(grip(GREEN)),
            ),
    );
}

/// The grip's box, and the colour and the corners of the last quad painted
/// over the whole of it.
fn grip(cx: &mut VisualTestContext) -> (Bounds<Pixels>, Option<(Rgba, f32)>) {
    redraw(cx);
    let b = bounds(cx, "native-splitter-grip");
    let drawn = cx.update(|window, _| {
        let scale = window.scale_factor();
        let d = b.scale(scale);
        scene_quads(window)
            .into_iter()
            .rev()
            .filter(|q| q.bounds == d)
            .find_map(|q| {
                let radius = q.corner_radii.top_left.0 / scale;
                Some((q.background.as_solid()?.to_rgb(), radius))
            })
    });
    (b, drawn)
}

/// The grip stands over the line's middle, [`SIZE`] across the split and
/// along it whichever way the split goes, reaches past the line on both
/// sides, and has the colour of the handle's state. Without the reader
/// nothing is drawn there.
#[gpui::test]
fn the_grip_stands_in_the_handles_middle(base: &mut TestAppContext) {
    type Group = fn(&'static str) -> gpui_base::ResizablePanelGroup;
    let groups: [(Axis, Group); 2] = [
        (Axis::Horizontal, |id| crate::widgets::h_resizable(id)),
        (Axis::Vertical, |id| crate::widgets::v_resizable(id)),
    ];
    for (axis, group) in groups {
        let mut app = base.clone();
        let cx = group_window_of(&mut app, group, with_grip);
        let (line, _) = line(cx);
        let (at, drawn) = grip(cx);
        let [across, along] = SIZE.map(px);
        let want = if axis == Axis::Horizontal {
            size(across, along)
        } else {
            size(along, across)
        };
        assert_eq!(at.size, want, "{axis:?}");
        assert_eq!(at.center(), line.center(), "{axis:?}");
        let coloured = |drawn: Option<(Rgba, f32)>, colour| {
            drawn.is_some_and(|(c, radius)| same(c, colour) && radius == 2.0)
        };
        assert!(coloured(drawn, BLUE), "{axis:?}, at rest: {drawn:?}");
        let on = line.center();
        cx.simulate_mouse_move(on, None, Modifiers::default());
        let (_, drawn) = grip(cx);
        assert!(coloured(drawn, RED), "{axis:?}, hovered: {drawn:?}");
        cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::default());
        let (_, drawn) = grip(cx);
        assert!(coloured(drawn, GREEN), "{axis:?}, pressed: {drawn:?}");
        cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::default());
    }
}

/// A theme that states no fill for the grip, as kde-breeze, draws none and
/// names nothing; one that states a fill and no size draws none and names
/// it.
#[gpui::test]
fn a_handle_without_a_stated_grip_has_none(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
        let stated = r.splitter.grip(state).stated;
        assert!(
            !stated.contains(native_theme::PartStated::FILL),
            "precondition"
        );
    }
    let unsized_grip = |r: &mut ResolvedTheme| {
        three_fills(r);
        let fill = PartPatch::new().fill(Paint::Solid(BLUE));
        r.apply_patch(&ThemePatch::new().splitter(SplitterRule::new().grip(fill)));
    };
    type Edit = fn(&mut ResolvedTheme);
    let edits: [(Edit, Option<&str>); 2] =
        [(three_fills, None), (unsized_grip, Some("splitter.grip"))];
    for (edit, want) in edits {
        let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        edit(&mut r);
        let named = crate::widgets::splitter_unmapped(&r).map(|unmapped| unmapped.home());
        assert_eq!(named, want);
        let mut app = base.clone();
        let cx = group_window_of(&mut app, crate::widgets::h_resizable, edit);
        redraw(cx);
        assert!(cx.debug_bounds("native-splitter-line").is_some());
        assert!(cx.debug_bounds("native-splitter-grip").is_none());
    }
}
