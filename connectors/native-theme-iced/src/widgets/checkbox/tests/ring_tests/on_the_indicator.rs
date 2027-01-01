//! The ring a theme states on the indicator of a check box or a radio button
//! alone.

use super::*;

/// macOS 26's theme, the indicators of its check box and its radio button
/// with a red ring 2 wide, 1 out on every side, their containers as
/// `container` states them while focused, and which takes the focus: the
/// preset states no `button.interaction`, and that Tab passes them by.
fn on_the_indicator(container: PartPatch) -> ResolvedTheme {
    let own = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, native_theme::Color::rgb(1.0, 0.0, 0.0)),
        Stroke::None,
        1.0,
        None,
        None,
    );
    // Corners small enough that the ring has straight sides.
    let part = PartPatch::new()
        .focus(Some(Arc::new(own)))
        .corners(native_theme::Corners::uniform(4.0));
    let patch = ThemePatch::new()
        .checkbox(
            CheckboxRule::new()
                .states(WidgetState::FOCUSED)
                .indicator(part.clone())
                .container(container.clone()),
        )
        .radio(
            RadioRule::new()
                .states(WidgetState::FOCUSED)
                .indicator(part)
                .container(container),
        );
    let mut r = NativeTheme::preset(Preset::MacosTahoe)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    r.button.interaction = Some(native_theme::ButtonInteraction::QAbstractButton);
    r.button.takes_tab = None;
    r
}

/// The ring goes round the indicator and none round the whole control,
/// whether the container states none or nothing. Without the indicator's read
/// the ring would be the theme's own, round the label too.
#[test]
fn an_indicators_ring_is_the_one_ring() -> TestResult {
    for (stated, container) in [
        ("none", PartPatch::new().focus(None)),
        ("nothing", PartPatch::new()),
    ] {
        let r = on_the_indicator(container);
        for which in [Control::Checkbox, Control::Radio] {
            let case = format!("{which:?}, the container states {stated}");
            let look = toggle_look(&r, which)?;
            assert!(look.ring_on_indicator, "{case}");
            assert_eq!(look.container.rings, (None, None), "{case}");
            let mut window = Window::new(swatched(&r, which)?, SIZE)?;
            let _ = focus_by_key(&mut window);
            let _ = window.redraw_at(Instant::now());
            let box_at = indicator(&window).ok_or("no indicator")?;
            assert_eq!(
                drawn_box(&mut window, RED),
                Some(box_at.expand(Padding::new(3.0))),
                "{case}"
            );
        }
    }
    Ok(())
}
