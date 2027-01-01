//! The shadow a surface casts where its theme states none, under a surface
//! seen through: it lies outside the surface alone.

use gpui::size;
use native_theme::{Color, Paint, PartStated, ShadowLayer, Stroke};

use super::*;
use crate::widgets::Tooltip;

/// What the last frame painted of a shadow cut out of `panel`: the alpha of
/// the quad a pixel below the middle of its lower edge, and whether a quad
/// that does not hold the whole panel lies under it: further in than the
/// pixels its edge cuts, whose far corner is the diagonal of one away. Its
/// corners are round by the greatest radius of the quads that do hold it:
/// what lies in a corner of its box and outside the curve is beside the
/// panel, not under it.
pub(super) fn cut_shadow(cx: &mut VisualTestContext, panel: Bounds<Pixels>) -> (Option<f32>, bool) {
    cx.update(|window, _| {
        let panel = panel.scale(window.scale_factor());
        let below = point(panel.center().x, panel.bottom() + gpui::ScaledPixels(0.5));
        let (holding, others): (Vec<_>, Vec<_>) = scene_quads(window)
            .into_iter()
            .partition(|quad| quad.bounds.contains(&panel.center()));
        let radius = holding
            .iter()
            .map(|quad| quad.corner_radii.top_left.0)
            .fold(0.0, f32::max);
        let quads: Vec<_> = others
            .into_iter()
            .filter_map(|quad| Some((quad.bounds, quad.background.as_solid()?.a)))
            .filter(|(_, alpha)| *alpha > 0.0)
            .collect();
        (
            quads
                .iter()
                .find(|(bounds, _)| bounds.contains(&below))
                .map(|(_, alpha)| *alpha),
            quads
                .iter()
                .any(|(bounds, _)| reaches_in(*bounds, panel, radius, 1.5)),
        )
    })
}

/// Whether `quad` reaches further than `depth` into `panel`, whose corners
/// are round by `radius`: into the panel less `depth` on every side, a box
/// whose corners are round by as much less.
fn reaches_in(
    quad: Bounds<gpui::ScaledPixels>,
    panel: Bounds<gpui::ScaledPixels>,
    radius: f32,
    depth: f32,
) -> bool {
    let round = (radius - depth).max(0.0);
    // Per axis, how far the quad lies from the span of the corners' middles.
    let away = |low: f32, high: f32, from: f32, to: f32| {
        let (from, to) = (from + depth + round, to - depth - round);
        (from - high).max(low - to).max(0.0)
    };
    let across = away(
        quad.left().0,
        quad.right().0,
        panel.left().0,
        panel.right().0,
    );
    let down = away(
        quad.top().0,
        quad.bottom().0,
        panel.top().0,
        panel.bottom().0,
    );
    if round > 0.0 {
        across.hypot(down) < round
    } else {
        across <= 0.0 && down <= 0.0
    }
}

/// [`reaches_in`] on a panel of 40 by 30 round by 9: the pixel in its box's
/// corner lies outside the curve, one further along the diagonal and one a
/// few pixels in from a side lie under the panel.
#[test]
fn a_pixel_in_a_round_corner_is_beside_the_panel() {
    let at = |x: f32, y: f32, w: f32, h: f32| {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h))).scale(1.0)
    };
    let panel = at(10., 10., 40., 30.);
    for (quad, under) in [
        (at(10., 10., 2., 2.), false),
        (at(11., 11., 1., 1.), false),
        (at(14., 14., 1., 1.), true),
        (at(10., 20., 1., 5.), false),
        (at(12., 20., 1., 5.), true),
        (at(0., 41., 60., 4.), false),
        (at(0., 35., 60., 4.), true),
    ] {
        assert_eq!(reaches_in(quad, panel, 9.0, 1.5), under, "{quad:?}");
    }
    assert!(
        reaches_in(at(11., 11., 1., 1.), panel, 0.0, 0.5),
        "a square corner"
    );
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
