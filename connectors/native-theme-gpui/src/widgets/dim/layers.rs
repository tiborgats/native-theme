//! A disabled part's fill with linear gradients, dimmed layer by layer.

use native_theme::{Color, GradientStop, Paint, PaintLayer};

/// `paint`, one with a linear gradient, dimmed by `opacity`: over `ground`,
/// the opaque colour under the part, each colour mixed with that and at its
/// own alpha, the layers then those of the whole faded as one; without it
/// each at the opacity. `None` for any other paint, which is drawn in its one
/// colour.
pub(super) fn dimmed(paint: &Paint, opacity: f32, ground: Option<Color>) -> Option<Paint> {
    changed(paint, |_, colour| match ground {
        Some(ground) => Color {
            a: colour.a,
            ..Color { a: 1.0, ..colour }
                .mul_alpha(opacity)
                .composite_over(ground)
        },
        None => colour.mul_alpha(opacity),
    })
}

/// `paint`, one with a linear gradient, with its lowest layer composited over
/// `ground`, which the others then lie on; `None` for any other.
pub(super) fn over(paint: &Paint, ground: Color) -> Option<Paint> {
    changed(paint, |nth, colour| {
        if nth == 0 {
            colour.composite_over(ground)
        } else {
            colour
        }
    })
}

/// `paint` with each colour of each layer, counted from the lowest, in what
/// `change` makes of it, a material in its fallback's; `None` where no layer
/// is a linear gradient.
fn changed(paint: &Paint, change: impl Fn(usize, Color) -> Color) -> Option<Paint> {
    let Paint::Complex(paint) = paint else {
        return None;
    };
    let linear = |layer: &PaintLayer| matches!(layer, PaintLayer::LinearGradient { .. });
    if !paint.layers.iter().any(linear) {
        return None;
    }
    let layers: Vec<_> = paint
        .layers
        .iter()
        .enumerate()
        .map(|(nth, layer)| {
            let mut layer = layer.clone();
            match &mut layer {
                PaintLayer::Solid { color, .. } => *color = change(nth, *color),
                PaintLayer::Material(material) => {
                    material.fallback = change(nth, material.fallback);
                }
                PaintLayer::LinearGradient { stops, .. }
                | PaintLayer::RadialGradient { stops, .. } => {
                    *stops = stops
                        .iter()
                        .map(|stop| GradientStop {
                            offset: stop.offset,
                            color: change(nth, stop.color),
                        })
                        .collect();
                }
                _ => {}
            }
            layer
        })
        .collect();
    Some(Paint::layers(layers))
}

#[cfg(test)]
mod tests {
    use native_theme::BlendMode;

    use super::*;

    const INK: Color = Color::new(0.2, 0.4, 0.6, 1.0);

    fn gradient(alpha: f32) -> PaintLayer {
        let stop = |offset, color| GradientStop { offset, color };
        PaintLayer::LinearGradient {
            angle_deg: 180.0,
            stops: vec![stop(0.0, Color { a: alpha, ..INK }), stop(1.0, INK)].into(),
            blend: BlendMode::Normal,
        }
    }

    /// The colour the layers of `paint` make on `ground` at a gradient's
    /// first stop.
    fn seen(paint: &Paint, ground: Color) -> Color {
        let Paint::Complex(paint) = paint else {
            return ground;
        };
        let mut seen = ground;
        for layer in paint.layers.iter() {
            let colour = match layer {
                PaintLayer::Solid { color, .. } => Some(*color),
                PaintLayer::LinearGradient { stops, .. } => stops.first().map(|stop| stop.color),
                _ => None,
            };
            seen = colour.map_or(seen, |colour| colour.composite_over(seen));
        }
        seen
    }

    /// A fill of a colour and a translucent gradient over it, and one of a
    /// gradient alone, dimmed are what the whole fill at that opacity shows:
    /// dimmed as its fallback colour the gradient would be lost, and one
    /// alone kept as enabled.
    #[test]
    fn a_dimmed_gradient_is_the_whole_fill_at_the_opacity() {
        let base = PaintLayer::Solid {
            color: Color::rgb(0.9, 0.1, 0.1),
            blend: BlendMode::Normal,
        };
        for layers in [vec![base, gradient(0.5)], vec![gradient(0.5)]] {
            let paint = Paint::layers(layers);
            let whole = seen(&paint, Color::WHITE);
            let drawn = dimmed(&paint, 0.4, Some(Color::WHITE))
                .and_then(|paint| over(&paint, Color::WHITE))
                .map(|paint| seen(&paint, Color::WHITE));
            let wanted = whole.mul_alpha(0.4).composite_over(Color::WHITE);
            let near = drawn.is_some_and(|c| {
                [(c.r, wanted.r), (c.g, wanted.g), (c.b, wanted.b)]
                    .iter()
                    .all(|(a, b)| (a - b).abs() < 1e-4)
            });
            assert!(near, "{drawn:?} for {wanted:?}");
        }
        assert_eq!(dimmed(&Paint::solid(INK), 0.4, None), None, "one colour");
    }
}
