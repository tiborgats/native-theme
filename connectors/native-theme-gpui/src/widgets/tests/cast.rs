//! The shadow a surface casts where its theme states none, under a surface
//! seen through: it lies outside the surface alone.

use gpui::size;
use native_theme::{Color, Paint, PartStated, ShadowLayer, Stroke};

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

/// Round an opaque panel with continuous corners of 13, as a dialog's under
/// ios-13, gpui-component's dialog's shadow is gpui's own, which its blur
/// makes the curve's within a tenth of a step of 255: no quad lies below the
/// panel, where its mesh laid some thousand a frame. One blurred by 2 or
/// not at all, a popover's or a line, follows the curve still, as does the
/// dialog's while the panel is seen through.
#[gpui::test]
fn a_dialogs_shadow_round_a_continuous_corner_is_gpuis(cx: &mut TestAppContext) {
    let layer = |down: f32, blur: f32, spread: f32| {
        gpui::BoxShadow::new(px(0.), px(down), gpui::black().opacity(0.1))
            .blur_radius(px(blur))
            .spread_radius(px(spread))
    };
    let dialog = vec![layer(20., 25., -5.), layer(8., 10., -6.)];
    let popover = vec![layer(4., 3., -1.), layer(2., 2., -2.)];
    let line = vec![layer(0., 0., 1.)];
    for (what, shadows, alpha, meshed) in [
        ("a dialog's", dialog.clone(), 1.0, false),
        ("a dialog's, seen through", dialog, 0.8, true),
        ("a popover's", popover, 1.0, true),
        ("a line", line, 1.0, true),
    ] {
        let mut part = native_theme::PartStyle::default();
        part.fill = Paint::Solid(Color::new(1.0, 1.0, 1.0, alpha));
        part.corners = native_theme::Corners::continuous(13.0);
        part.stated |= PartStated::FILL | PartStated::CORNERS;
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &preset_resolved(Preset::Ios13, &ThemeContext::light()),
            Box::new(move |_, _| {
                let frame = crate::widgets::PartFrame::new(&part, "test.part")
                    .expect("the part maps")
                    .casting(&part, shadows.clone())
                    .flex_none()
                    .w(px(200.))
                    .h(px(120.));
                div().p(px(60.)).flex().child(frame).into_any_element()
            }),
        );
        repaint(cx);
        let panel = Bounds::new(point(px(60.), px(60.)), size(px(200.), px(120.)));
        let (below, _) = cut_shadow(cx, panel);
        assert_eq!(below.is_some(), meshed, "{what}: {below:?} below the panel");
    }
}

/// A tooltip 80 % opaque (GNOME's), its shadow unstated and then stated:
/// each lies outside the panel, and none of it under it. Cast under the
/// whole box, as gpui casts one, it darkened the panel, and no quad of it
/// lay outside. The panel's line is opaque, a pixel wide, so that the quads
/// under the panel can only be a shadow's.
#[gpui::test]
fn no_shadow_lies_under_a_tooltip_seen_through(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let panel = &mut r.tooltip.panel;
    assert!(
        crate::fill_color(panel).is_some_and(|fill| (fill.a - 0.8).abs() < 1e-3),
        "precondition: GNOME's tool tip is seen through"
    );
    panel.stroke = Stroke::uniform(1.0, Color::from_srgb8(0xdc, 0xdc, 0xdd, 0xff));
    panel.shadows = None;
    panel.stated = panel.stated.difference(PartStated::SHADOWS);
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
