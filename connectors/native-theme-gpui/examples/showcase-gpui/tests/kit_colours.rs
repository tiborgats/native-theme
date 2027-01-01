//! Where the theme states a look that none of gpui-component's theme colours
//! carries, the page draws the connector's own.

use super::*;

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
