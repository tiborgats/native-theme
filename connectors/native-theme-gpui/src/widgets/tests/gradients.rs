//! A widget's part filled in a linear gradient, whose look replaces or fades
//! the part's fill: the gradient goes with it. Stated by a patch, as no
//! preset states one.

use native_theme::{
    BlendMode, Color, GradientStop, Paint, PaintLayer, PartPatch, ProgressBarRule, ResolvedTheme,
    ThemePatch,
};

use super::*;
use crate::widgets::ProgressBar;

/// A gradient from `from` at the top to `to` at the foot.
fn gradient(from: Color, to: Color) -> PaintLayer {
    let stop = |offset, color| GradientStop { offset, color };
    PaintLayer::LinearGradient {
        angle_deg: 180.0,
        stops: vec![stop(0.0, from), stop(1.0, to)].into(),
        blend: BlendMode::Normal,
    }
}

const PINK: Color = Color::rgb(1.0, 0.5, 1.0);
const VIOLET: Color = Color::rgb(0.5, 0.0, 1.0);

/// Left and right of the gradients the last frame painted that reach over
/// `x`, in logical pixels, in the order of the scene.
fn gradients_at(cx: &mut VisualTestContext, x: f32) -> Vec<(f32, f32)> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        scene_quads(window)
            .iter()
            .filter(|q| !q.background.is_transparent() && q.background.as_solid().is_none())
            .map(|q| q.bounds.intersect(&q.content_mask.bounds))
            .map(|b| (b.left().0 / scale, b.right().0 / scale))
            .filter(|(left, right)| *left < x && x < *right)
            .collect()
    })
}

/// The box of the selected element's gradients the last frame painted.
fn gradient_in(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    let part = bounds(cx, selector);
    cx.update(|window, _| {
        let scaled = part.scale(window.scale_factor());
        scene_quads(window)
            .iter()
            .filter(|q| !q.background.is_transparent() && q.background.as_solid().is_none())
            .any(|q| scaled.contains(&q.bounds.center()))
    })
}

/// macOS's checked controls (L31): a check box, a radio and a switch whose
/// checked fill is a gradient alone are drawn by this crate with it,
/// enabled and disabled, and without it unchecked. Read as one colour the
/// fill would be `Unmapped`, and gpui-component's own control drawn, which
/// has no such part.
#[gpui::test]
fn a_checked_fill_of_a_gradient_alone_is_drawn(cx: &mut TestAppContext) {
    use crate::widgets::{CheckboxLook, SwitchLook};
    use native_theme::{CheckboxRule, RadioRule, SwitchRule, WidgetState};
    let fill = || PartPatch::new().fill(Paint::layers(vec![gradient(PINK, VIOLET)]));
    let on = WidgetState::CHECKED;
    let patch = ThemePatch::new()
        .checkbox(CheckboxRule::new().states(on).indicator(fill()))
        .radio(RadioRule::new().states(on).indicator(fill()))
        .switch(SwitchRule::new().states(on).track(fill()));
    let mut r = preset_resolved(Preset::MacosMonterey, &ThemeContext::light());
    r.apply_patch(&patch);
    for disabled in [false, true] {
        let maps = [
            CheckboxLook::of(&r, true, disabled).is_ok(),
            CheckboxLook::radio(&r, true, disabled).is_ok(),
            SwitchLook::of(&r, true, disabled).is_ok(),
        ];
        assert_eq!(maps, [true; 3], "disabled {disabled}");
        for checked in [true, false] {
            let mut app = cx.clone();
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(move |_, _| {
                    let row = |name: &'static str, control: gpui::AnyElement| {
                        div().debug_selector(move || name.into()).child(control)
                    };
                    let check = Checkbox::new("c").checked(checked).disabled(disabled);
                    let radio = Radio::new("r").checked(checked).disabled(disabled);
                    let switch = Switch::new("s").checked(checked).disabled(disabled);
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .child(row("check", check.into_any_element()))
                        .child(row("radio", radio.into_any_element()))
                        .child(row("switch", switch.into_any_element()))
                        .into_any_element()
                }),
            );
            repaint(cx);
            for name in ["check", "radio", "switch"] {
                let drawn = gradient_in(cx, name);
                assert_eq!(drawn, checked, "{name}, disabled {disabled}");
            }
        }
    }
}

/// The gradient of a progress bar's track lies under its filled part once,
/// not over it again with the track's line.
#[gpui::test]
fn a_tracks_gradient_is_not_laid_over_the_filled_part(cx: &mut TestAppContext) {
    let under = PaintLayer::Solid {
        color: Color::WHITE,
        blend: BlendMode::Normal,
    };
    let layers = vec![under, gradient(PINK, VIOLET)];
    let track = PartPatch::new().fill(Paint::layers(layers));
    let mut r: ResolvedTheme = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.apply_patch(&ThemePatch::new().progress_bar(ProgressBarRule::new().track(track)));
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            div()
                .w(px(200.))
                .debug_selector(|| "bar".into())
                .child(ProgressBar::new("p").value(50.))
                .into_any_element()
        }),
    );
    repaint(cx);
    let bar = bounds(cx, "bar");
    let quarter = f32::from(bar.left()) + 50.0;
    let found = gradients_at(cx, quarter);
    assert_eq!(found.len(), 1, "the track's alone: {found:?}");
}
