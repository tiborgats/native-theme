//! Where the theme states a look that none of gpui-component's theme colours
//! carries, the page draws the connector's own.

use super::*;

/// The textarea's `InputGroup`, the last of the sample's three, is filled as
/// the theme states a text area, in light and in dark. Without it it had no
/// fill in light, and in dark the border's colour at 0.3.
#[gpui::test]
fn the_textarea_group_has_the_text_areas_fill(cx: &mut TestAppContext) {
    use native_theme::WidgetState;
    let (showcase, _root, mut cx) = open(cx, TALL_WINDOW);
    without_motion(&mut cx);
    use_light_preset(&mut cx, &showcase, "adwaita");
    for mode in [AppColorMode::Light, AppColorMode::Dark] {
        cx.update(|window, cx| window.dispatch_action(Box::new(SetColorMode(mode)), cx));
        cx.run_until_parked();
        show(&mut cx, &showcase, Page::Inputs);
        pass_transitions(&mut cx);
        let stated = theme(&mut cx, &showcase)
            .and_then(|r| drawn_fill(&r.text_area.field(WidgetState::NONE)));
        assert!(
            stated.is_some(),
            "adwaita states no text area's fill, so this proves nothing"
        );
        let sample = bounds_of(&mut cx, "inputs-input-groups");
        let bottom = cx.update(|window, _| sample.scale(window.scale_factor()).bottom());
        let drawn: Vec<_> = quads_inside(&mut cx, "inputs-input-groups")
            .into_iter()
            .filter(|q| (q.bounds.bottom().0 - bottom.0).abs() <= 1.0)
            .map(|q| q.background.as_solid())
            .collect();
        assert!(
            drawn.contains(&stated),
            "{mode:?}: filled {drawn:?}, not {stated:?}"
        );
    }
}

/// The Button that opens the AlertDialog is filled as the theme states a
/// destructive button. Without it it was gpui-component's Danger one, solid
/// in `button_danger`.
#[cfg(feature = "widgets")]
#[gpui::test]
fn the_alerts_button_is_the_themes_destructive_one(cx: &mut TestAppContext) {
    const TRIGGER: &str = "overlays-alert-dialog-trigger";
    let (showcase, _root, mut cx) = open(cx, TALL_WINDOW);
    without_motion(&mut cx);
    use_light_preset(&mut cx, &showcase, "adwaita");
    show(&mut cx, &showcase, Page::Overlays);
    draw(&mut cx);
    let stated = theme(&mut cx, &showcase).and_then(|r| {
        let destructive = native_theme::ButtonQuery::from(native_theme::ButtonVariant::Destructive);
        crate::support::drawn_fill(&r.button.body(destructive))
    });
    assert!(
        stated.is_some(),
        "adwaita states no destructive button's fill, so this proves nothing"
    );
    assert_eq!(painted_fill(&mut cx, TRIGGER), stated);
    let info = settle_on(&mut cx, &showcase, TRIGGER);
    assert_eq!(
        info.map(|info| info.title()).as_deref(),
        Some("Button · Destructive")
    );
}
