//! The shadow a surface casts where its theme states none, under a surface
//! seen through: it lies outside the surface alone.

use native_theme::{Color, Paint, PartStated, ShadowLayer};

use super::*;
use crate::widgets::Tooltip;

/// What the last frame painted of a shadow cut out of `panel`: the alpha of
/// the quad a pixel below the middle of its lower edge, and whether a quad
/// that does not hold the whole panel lies under it, further in than a
/// pixel.
pub(super) fn cut_shadow(cx: &mut VisualTestContext, panel: Bounds<Pixels>) -> (Option<f32>, bool) {
    cx.update(|window, _| {
        let panel = panel.scale(window.scale_factor());
        let one = gpui::ScaledPixels(1.0);
        let below = point(panel.center().x, panel.bottom() + gpui::ScaledPixels(0.5));
        let quads: Vec<_> = scene_quads(window)
            .into_iter()
            .filter(|quad| !quad.bounds.contains(&panel.center()))
            .filter_map(|quad| Some((quad.bounds, quad.background.as_solid()?.a)))
            .filter(|(_, alpha)| *alpha > 0.0)
            .collect();
        let under = panel.dilate(-one);
        (
            quads
                .iter()
                .find(|(bounds, _)| bounds.contains(&below))
                .map(|(_, alpha)| *alpha),
            quads.iter().any(|(bounds, _)| bounds.intersects(&under)),
        )
    })
}

/// A tooltip 80 % opaque (GNOME's), whose theme states no shadow and then
/// one: each lies outside the panel, and none of it under it. Cast under the
/// whole box, as gpui casts one, it darkened the panel, and no quad of it
/// lay outside.
#[gpui::test]
fn no_shadow_lies_under_a_tooltip_seen_through(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let panel = &mut r.tooltip.panel;
    panel.fill = Paint::Solid(Color::new(0.0, 0.0, 0.02, 0.8));
    panel.stated |= PartStated::FILL;
    assert!(
        !panel.stated.contains(PartStated::SHADOWS),
        "precondition: adwaita states no shadow of it"
    );
    for stated in [false, true] {
        if stated {
            r.tooltip.panel.shadows = Some(
                vec![ShadowLayer {
                    offset_y: 3.0,
                    blur: 6.0,
                    color: Color::new(0.0, 0.0, 0.0, 0.3),
                    ..ShadowLayer::default()
                }]
                .into(),
            );
            r.tooltip.panel.stated |= PartStated::SHADOWS;
        }
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|window, cx| {
                div()
                    .p(px(40.))
                    .flex()
                    .child(Tooltip::new("Saves the file").build(window, cx))
                    .into_any_element()
            }),
        );
        // The element round the frame, whose box is the frame's.
        let panel = bounds(cx, "native-tooltip");
        let (below, under) = cut_shadow(cx, panel);
        assert!(
            below.is_some_and(|alpha| alpha > 0.01),
            "stated {stated}: below the panel {below:?}"
        );
        assert!(!under, "stated {stated}: shadow under the panel");
    }
}
