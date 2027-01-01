//! gpui-component's `Toggle` that is on is drawn as the theme states a
//! checked push button, or in a segmented group a selected segment, not in
//! `accent`, the menus' highlight (backlog 3209).

use super::*;

/// The opaque colour `0xrrggbb` as gpui paints it.
fn stated(rgb: u32) -> gpui::Hsla {
    let [_, r, g, b] = rgb.to_be_bytes();
    native_theme_gpui::to_hsla(native_theme::Color::from_srgb8(r, g, b, u8::MAX))
}

/// The Star Toggle, turned on by a click, is filled and lettered as each
/// preset states its checked push button, and its info claims the same: under
/// kde-breeze #e1e1e2 and #232629, its `button.body(CHECKED).fill` and
/// `button.label(CHECKED).color`. Without `geometry::toggle_checked` it was
/// filled in `accent`, and its info claimed that.
#[gpui::test]
fn a_toggle_that_is_on_is_drawn_as_the_checked_button(cx: &mut TestAppContext) {
    let (showcase, _root, mut cx) = open(cx, TALL_WINDOW);
    without_motion(&mut cx);
    show(&mut cx, &showcase, Page::Buttons);
    click(&mut cx, BUTTONS_TOGGLE_STAR);
    for (preset, fill, label) in [
        ("kde-breeze", 0xe1e1e2, 0x232629),
        ("material-3", 0x625b71, 0xffffff),
    ] {
        use_light_preset(&mut cx, &showcase, preset);
        let info = settle_on(&mut cx, &showcase, BUTTONS_TOGGLE_STAR).unwrap_or_default();
        assert_eq!(info.title(), "Toggle · Ghost, checked", "{preset}");
        assert_eq!(
            painted_fill(&mut cx, BUTTONS_TOGGLE_STAR),
            Some(stated(fill)),
            "{preset}: the fill painted"
        );
        assert_eq!(
            claim_of(&info, "button.body(CHECKED).fill"),
            Some(stated(fill)),
            "{preset}: the fill claimed"
        );
        assert_eq!(
            claim_of(&info, "button.label(CHECKED).color"),
            Some(stated(label)),
            "{preset}: the label claimed"
        );
        assert_eq!(
            claim_of(&info, "accent"),
            None,
            "{preset}: a Toggle that is on is not in the menus' highlight"
        );
    }
}

/// The segmented group's Week, on at the start, keeps what kde-breeze's rows
/// say of a selected segment: filled #e3e5e7, in a line #3daee9 on all four
/// sides, which covers Day's trailing edge. Without
/// `geometry::toggle_segment_checked` it was filled in `accent` and had no
/// left edge, Day's gray one standing there.
#[gpui::test]
fn a_segment_that_is_on_is_drawn_as_the_selected_segment(cx: &mut TestAppContext) {
    const GROUP: &str = "buttons-toggle-segmented";
    let (showcase, _root, mut cx) = open(cx, TALL_WINDOW);
    without_motion(&mut cx);
    use_light_preset(&mut cx, &showcase, "kde-breeze");
    show(&mut cx, &showcase, Page::Buttons);
    let quads = quads_inside(&mut cx, GROUP);
    let week = quads
        .iter()
        .find(|q| q.background.as_solid() == Some(stated(0xe3e5e7)));
    assert!(
        week.is_some(),
        "no segment is filled as kde-breeze's selected one"
    );
    let Some(week) = week else {
        return;
    };
    // gpui paints a box's line as a quad of its own on the box's bounds,
    // over its fill (gpui `src/style.rs`, `Style::paint`).
    let line = quads
        .iter()
        .find(|q| q.bounds == week.bounds && q.border_color == stated(0x3daee9));
    assert!(line.is_some(), "no line #3daee9 on Week: {quads:?}");
    let Some(line) = line else {
        return;
    };
    let edges = &line.border_widths;
    assert!(
        [edges.top, edges.right, edges.bottom, edges.left]
            .iter()
            .all(|width| width.0 > 0.0),
        "Week's line is not on all four sides: {edges:?}"
    );
    let day = quads
        .iter()
        .filter(|q| q.border_widths.top.0 > 0.0 && q.bounds.left().0 < week.bounds.left().0)
        .map(|q| q.bounds.right().0)
        .max_by(f32::total_cmp);
    assert!(
        day.is_some_and(|right| right > week.bounds.left().0),
        "Week's line at {} does not cover Day's trailing edge, which ends at {day:?}",
        week.bounds.left().0
    );

    let info = settle_on(&mut cx, &showcase, GROUP).unwrap_or_default();
    for (field, want) in [
        ("segmented_control.segment(SELECTED).fill", 0xe3e5e7),
        ("segmented_control.label(SELECTED).color", 0x232629),
        ("segmented_control.segment(SELECTED).stroke.color", 0x3daee9),
    ] {
        assert_eq!(claim_of(&info, field), Some(stated(want)), "{field}");
    }
}

/// A view holding one Toggle that is on and disabled, refined as the
/// installed theme's `geometry::toggle_checked` gives, tagged `one-toggle`.
struct OneToggle;

impl gpui::Render for OneToggle {
    fn render(&mut self, _: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        use gpui_component::{Disableable as _, button::Toggle};
        let look = crate::support::resolved(cx)
            .and_then(|r| native_theme_gpui::geometry::toggle_checked(r, true).ok());
        let toggle = Toggle::new("on").label("On").checked(true).disabled(true);
        gpui::div().size_full().child(
            gpui::div()
                .debug_selector(|| "one-toggle".into())
                .child(crate::support::refined(toggle, look.as_ref())),
        )
    }
}

/// A disabled Toggle that is on is filled as kde-breeze states a disabled
/// checked push button, #e7e7e7, not #e1e1e2, an enabled one's, which
/// `geometry::button_checked` laid over it gives, nor `accent` at half
/// strength, gpui-component's own.
#[gpui::test]
fn a_disabled_toggle_that_is_on_is_drawn_disabled(cx: &mut TestAppContext) {
    let r = native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
        .resolve(&native_theme::ThemeContext::light());
    cx.update(gpui_kit::init);
    let (_, cx) = cx.add_window_view(|_, _| OneToggle);
    install_next(cx, &r);
    assert_eq!(painted_fill(cx, "one-toggle"), Some(stated(0xe7e7e7)));
}
