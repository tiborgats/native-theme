//! Where the theme states a look that none of gpui-component's theme colours
//! carries, the page draws the connector's own.

use super::*;

/// The two single-line `InputGroup`s are filled as the theme states a field
/// and the textarea's as it states a text area, in light and in dark. Without
/// it none was filled in light, and in dark each with the border's colour at
/// 0.3.
#[gpui::test]
fn the_input_groups_are_filled_as_the_themes_fields(cx: &mut TestAppContext) {
    use native_theme::WidgetState;
    let (showcase, _root, mut cx) = open(cx, TALL_WINDOW);
    without_motion(&mut cx);
    use_light_preset(&mut cx, &showcase, "adwaita");
    for mode in [AppColorMode::Light, AppColorMode::Dark] {
        cx.update(|window, cx| window.dispatch_action(Box::new(SetColorMode(mode)), cx));
        cx.run_until_parked();
        show(&mut cx, &showcase, Page::Inputs);
        pass_transitions(&mut cx);
        let stated = theme(&mut cx, &showcase).and_then(|r| {
            Some((
                drawn_fill(&r.input.field(WidgetState::NONE))?,
                drawn_fill(&r.text_area.field(WidgetState::NONE))?,
            ))
        });
        let Some((field, area)) = stated else {
            panic!("adwaita states no field's or no text area's fill, so this proves nothing");
        };
        let filled: Vec<_> = quads_inside(&mut cx, "inputs-input-groups")
            .into_iter()
            .filter_map(|q| q.background.as_solid())
            .collect();
        let of = |fill| filled.iter().filter(|&&shown| shown == fill).count();
        let (fields, areas) = if field == area { (3, 3) } else { (2, 1) };
        assert_eq!(
            [of(field), of(area)],
            [fields, areas],
            "{mode:?}: {filled:?}"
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
