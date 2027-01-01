//! The ring a theme states on the indicator of a check box or a radio button alone.

use super::*;

/// macOS 26's theme, the indicators of its check box and its radio button with a ring 2 wide in
/// [`OUTER`], 1 out on every side, their containers with `container`'s focus.
fn on_the_indicator(container: PartPatch) -> ResolvedTheme {
    let ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, OUTER),
        Stroke::None,
        1.0,
        None,
        Some(native_theme::FocusTrigger::KeyboardOnly),
    );
    let part = PartPatch::new().focus(Some(Arc::new(ring)));
    let mut r = with_containers(Preset::MacosTahoe, container);
    r.apply_patch(
        &ThemePatch::new()
            .checkbox(
                CheckboxRule::new()
                    .states(WidgetState::FOCUS_VISIBLE)
                    .indicator(part.clone()),
            )
            .radio(
                RadioRule::new()
                    .states(WidgetState::FOCUS_VISIBLE)
                    .indicator(part),
            ),
    );
    r
}

/// The ring goes round the indicator, its outer edge its offset and its width out, and none round
/// the row, whether the container states none or nothing. Without the indicator's read the ring
/// is the theme's own, round the row; without the container's an indicator beside a container
/// that states none has the theme's own round the row too.
#[gpui::test]
fn an_indicators_ring_is_the_one_ring(cx: &mut TestAppContext) {
    for (stated, container) in [
        ("none", PartPatch::new().focus(None)),
        ("nothing", PartPatch::new()),
    ] {
        let r = on_the_indicator(container);
        let global = FocusRing::of(&r).ok().flatten();
        for round in [false, true] {
            let what = format!("round {round}, the container states {stated}");
            let cx = focused(cx, &r, round);
            let indicator = bounds(cx, "native-checkbox-indicator");
            assert_eq!(
                cx.debug_bounds(FOCUS_RING_SELECTOR),
                Some(indicator.dilate(px(3.0))),
                "{what}"
            );
            let colours = cx.update(|window, _| {
                scene_quads(window)
                    .iter()
                    .filter(|q| q.border_widths.top.0 > 0.0)
                    .map(|q| q.border_color)
                    .collect::<Vec<_>>()
            });
            assert!(colours.contains(&crate::hsla(OUTER)), "{what}: {colours:?}");
            assert!(
                global.is_some_and(|ring| !colours.contains(&ring.color)),
                "{what}: the theme's own ring beside it: {colours:?}"
            );
        }
    }
}
