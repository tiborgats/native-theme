//! Looks the theme states for a state are drawn in it, whatever
//! `interaction` the theme states: a switch pressed, on and off (D6).

use gpui::{Modifiers, MouseButton};
use native_theme::{Color, Paint, PartPatch, ResolvedTheme, SwitchRule, ThemePatch};

use super::fades::{filled, off, pass};
use super::*;
use crate::widgets::Switch;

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
