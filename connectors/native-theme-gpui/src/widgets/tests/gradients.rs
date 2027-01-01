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
