//! Looks the theme states for a state are drawn in it, whatever
//! `interaction` the theme states: a switch pressed, on and off (D6), a
//! slider's rail and filled part hovered and pressed (D9), an open
//! expander's arrow (D11).

use gpui::{Modifiers, MouseButton};
use native_theme::{
    Color, ExpanderRule, IconPatch, MarkShape, Paint, PartPatch, ResolvedTheme, SliderRule,
    SwitchRule, ThemePatch,
};

use super::fades::{filled, off, pass};
use super::*;
use crate::widgets::expander::arrow_colours;
use crate::widgets::{Expander, ExpanderItem, ExpanderLook, Slider, Switch};

/// Colours no preset states.
const CYAN: Color = Color::new(0.0, 1.0, 1.0, 1.0);
const PINK: Color = Color::new(1.0, 0.0, 1.0, 1.0);
const LIME: Color = Color::new(0.5, 1.0, 0.0, 1.0);

fn filled_in(colour: Color) -> PartPatch {
    PartPatch::new().fill(Paint::Solid(colour))
}

/// kde-breeze light with `patch` over it.
fn breeze_with(patch: &ThemePatch) -> ResolvedTheme {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.apply_patch(patch);
    r
}

/// D6: a pressed switch's track and thumb are filled as the theme states
/// them pressed, off and on, and as at rest again after the release.
/// Without the pressed fill read, the press drew the hovered one.
#[gpui::test]
fn a_pressed_switch_is_filled_as_stated(cx: &mut TestAppContext) {
    let r = breeze_with(
        &ThemePatch::new()
            .switch(
                SwitchRule::new()
                    .states(WidgetState::PRESSED)
                    .track(filled_in(CYAN))
                    .thumb(filled_in(LIME)),
            )
            .switch(
                SwitchRule::new()
                    .states(WidgetState::PRESSED | WidgetState::CHECKED)
                    .track(filled_in(PINK)),
            ),
    );
    for (checked, stated) in [(false, CYAN), (true, PINK)] {
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| Switch::new("s").checked(checked).into_any_element()),
        );
        let (stated, lime) = (crate::hsla(stated), crate::hsla(LIME));
        let track = bounds(cx, "native-switch-track");
        let thumb = bounds(cx, "native-switch-thumb");
        let at = centre(track);
        cx.simulate_mouse_move(at, None, Modifiers::default());
        pass(cx, 200);
        assert!(
            !filled(cx, track, stated) && !filled(cx, thumb, lime),
            "checked {checked}: hovered, it is drawn pressed"
        );
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        pass(cx, 200);
        assert!(
            filled(cx, track, stated),
            "checked {checked}: the pressed track is not filled as stated"
        );
        assert!(
            filled(cx, thumb, lime),
            "checked {checked}: the pressed thumb is not filled as stated"
        );
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        off(cx);
        pass(cx, 200);
        assert!(
            !filled(cx, track, stated) && !filled(cx, thumb, lime),
            "checked {checked}: released, it is drawn pressed"
        );
    }
}

/// D9: a slider's rail and its filled part are filled as the theme states
/// them under the pointer, which is on the slider and not on the rail, and
/// pressed, by a press on the thumb too, which gpui-base's thumb keeps to
/// itself; under `QSlider` and with no interaction stated, and never where
/// the slider is disabled. Without it both parts had one look, the one at
/// rest.
#[gpui::test]
fn a_sliders_rail_answers_the_pointer_as_stated(cx: &mut TestAppContext) {
    const AMBER: Color = Color::new(1.0, 0.75, 0.0, 1.0);
    let mut qt = breeze_with(
        &ThemePatch::new()
            .slider(
                SliderRule::new()
                    .states(WidgetState::HOVER)
                    .track(filled_in(CYAN))
                    .active_track(filled_in(LIME)),
            )
            .slider(
                SliderRule::new()
                    .states(WidgetState::PRESSED)
                    .track(filled_in(PINK))
                    .active_track(filled_in(AMBER)),
            ),
    );
    let mut plain = qt.clone();
    plain.slider.interaction = None;
    qt.slider.interaction = Some(native_theme::SliderInteraction::QSlider);
    let hovered = [CYAN, LIME].map(crate::hsla);
    let pressed = [PINK, AMBER].map(crate::hsla);
    for (r, disabled) in [(&qt, false), (&plain, false), (&plain, true)] {
        let what = format!("{:?}, disabled {disabled}", r.slider.interaction);
        let state = cx.new(|_| SliderState::new().default_value(50.));
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            r,
            Box::new(move |_, _| {
                div()
                    .pt(px(40.))
                    .child(Slider::new(&state).w(px(140.)).disabled(disabled))
                    .into_any_element()
            }),
        );
        let parts = ["native-slider-rail", "native-slider-fill"].map(|part| bounds(cx, part));
        let drawn = |cx: &mut VisualTestContext, colours: [gpui::Hsla; 2]| {
            [0, 1].map(|ix| filled(cx, parts[ix], colours[ix]))
        };
        off(cx);
        pass(cx, 200);
        assert_eq!(drawn(cx, hovered), [false; 2], "{what}: at rest");
        // Beside the rail, inside the slider.
        let slider = bounds(cx, "native-slider");
        let beside = point(slider.center().x, slider.origin.y + px(1.));
        assert!(
            !parts[0].contains(&beside),
            "{what}: {beside:?} is the rail"
        );
        cx.simulate_mouse_move(beside, None, Modifiers::default());
        pass(cx, 200);
        assert_eq!(drawn(cx, hovered), [!disabled; 2], "{what}: hovered");
        let thumb = centre(bounds(cx, "native-slider-thumb"));
        cx.simulate_mouse_move(thumb, None, Modifiers::default());
        cx.simulate_mouse_down(thumb, MouseButton::Left, Modifiers::default());
        pass(cx, 200);
        assert_eq!(drawn(cx, pressed), [!disabled; 2], "{what}: pressed");
        cx.simulate_mouse_up(thumb, MouseButton::Left, Modifiers::default());
        off(cx);
        pass(cx, 200);
        assert_eq!(drawn(cx, pressed), [false; 2], "{what}: released");
        assert_eq!(drawn(cx, hovered), [false; 2], "{what}: left");
    }
}

/// D11: an open item's arrow is drawn in the colour the theme states with
/// OPEN, with the pointer on its row and off it, and a closed one's is not.
/// Without it the open item's arrow had the closed one's colour. The mark is
/// a box, which a test reads as a quad under both engines.
#[gpui::test]
fn an_open_items_arrow_is_coloured_as_stated(cx: &mut TestAppContext) {
    let mut r = breeze_with(
        &ThemePatch::new().expander(
            ExpanderRule::new()
                .states(WidgetState::OPEN)
                .arrow(IconPatch::new().color(CYAN)),
        ),
    );
    r.marks.arrow = Some(MarkShape::Boxes {
        boxes: std::sync::Arc::new([[0.0, 0.0, 1.0, 1.0]]),
        corner_radius: 0.0,
    });
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            Expander::new("e")
                .item(ExpanderItem::new("Details").open(true).child("Content"))
                .item(ExpanderItem::new("More").child("More content"))
                .into_any_element()
        }),
    );
    off(cx);
    let cyan = crate::hsla(CYAN);
    let arrows = ["e-arrow-0", "e-arrow-1"].map(|arrow| bounds(cx, arrow));
    assert!(filled(cx, arrows[0], cyan), "the open arrow");
    assert!(!filled(cx, arrows[1], cyan), "the closed arrow");
    cx.simulate_mouse_move(arrows[0].center(), None, Modifiers::default());
    pass(cx, 200);
    assert!(filled(cx, arrows[0], cyan), "the open arrow, hovered");
}

/// What the presets state of it: adwaita's open arrow is in the accent's
/// standalone colour (gnome.md 1.22), and kde-breeze, which states no OPEN,
/// draws an open item's as a closed one's.
#[test]
fn adwaitas_open_arrow_is_the_accents_and_breezes_is_unchanged() {
    let own = gpui::hsla(0.3, 1.0, 0.5, 1.0);
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let colours = |r: &ResolvedTheme| {
            let look = ExpanderLook::of(r).expect("the expander maps");
            arrow_colours(r, &look, WidgetState::NONE, own)
        };
        let r = preset_resolved(Preset::Adwaita, &ctx);
        let [closed, open] = colours(&r);
        let stated = r.expander.arrow(WidgetState::OPEN);
        assert_eq!(open[0], crate::icon_color(&stated), "adwaita, open");
        assert_ne!(open[0], closed[0], "adwaita, closed");
        let [closed, open] = colours(&preset_resolved(Preset::KdeBreeze, &ctx));
        assert_eq!(open, closed, "kde-breeze");
    }
}
