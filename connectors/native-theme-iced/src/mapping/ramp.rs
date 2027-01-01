//! A fill whose layers come to one linear gradient, in the model's terms and
//! in iced's.

use std::sync::Arc;

use iced_core::gradient::{ColorStop, Linear};
use iced_core::{Background, Color, Radians};
use native_theme::{BlendMode, Paint, PaintLayer};

use super::to_color;

/// The most stops iced's linear gradient holds (iced_core 0.14.0
/// `src/gradient.rs`, `Linear::stops`).
const ICED_STOPS: usize = 8;

/// One linear gradient: its line's angle in degrees, 0 upwards and clockwise
/// from there as CSS's and iced's, and its stops in order, their colours
/// mixed premultiplied in between.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ramp {
    angle: f32,
    stops: Arc<[(f32, Color)]>,
}

/// `c` as the model holds it.
fn model(c: Color) -> native_theme::Color {
    native_theme::Color::new(c.r, c.g, c.b, c.a)
}

/// `layer` composited over `base`.
fn over(layer: Color, base: Color) -> Color {
    if base.a <= 0.0 {
        layer
    } else {
        to_color(model(layer).composite_over(model(base)))
    }
}

/// `a` and `b` mixed premultiplied, `t` of the way to `b`.
fn between(a: Color, b: Color, t: f32) -> Color {
    to_color(native_theme::Color::mix_weighted_srgb(&[
        (model(a), 1.0 - t),
        (model(b), t),
    ]))
}

impl Ramp {
    /// The gradient `paint` draws: its one linear gradient over what lies
    /// under it and under what lies over it, each of those one colour, a
    /// material its fallback. `None` where no layer is a gradient, and where
    /// the layers come to no one linear gradient: two of them, a radial one,
    /// a layer that blends, stops out of order.
    pub(crate) fn of(paint: &Paint) -> Option<Self> {
        let Paint::Complex(complex) = paint else {
            return None;
        };
        let mut under = Color::TRANSPARENT;
        let mut ramp: Option<Self> = None;
        for layer in complex.layers.iter() {
            let color = match layer {
                PaintLayer::Solid {
                    color,
                    blend: BlendMode::Normal,
                } => to_color(*color),
                PaintLayer::Material(material) => to_color(material.fallback),
                PaintLayer::LinearGradient {
                    angle_deg,
                    stops,
                    blend: BlendMode::Normal,
                } if ramp.is_none() => {
                    let in_order = stops
                        .iter()
                        .zip(stops.iter().skip(1))
                        .all(|(one, next)| one.offset <= next.offset);
                    let within = (stops.iter()).all(|stop| (0.0..=1.0).contains(&stop.offset));
                    if stops.is_empty() || !in_order || !within || !angle_deg.is_finite() {
                        return None;
                    }
                    ramp = Some(Self {
                        angle: *angle_deg,
                        stops: stops
                            .iter()
                            .map(|stop| (stop.offset, over(to_color(stop.color), under)))
                            .collect(),
                    });
                    continue;
                }
                _ => return None,
            };
            match &mut ramp {
                Some(ramp) => *ramp = ramp.mapped(|stop| over(color, stop)),
                None => under = over(color, under),
            }
        }
        ramp
    }

    /// Each stop's colour as `to` makes it.
    pub(crate) fn mapped(&self, to: impl Fn(Color) -> Color) -> Self {
        Self {
            angle: self.angle,
            stops: (self.stops.iter())
                .map(|(offset, color)| (*offset, to(*color)))
                .collect(),
        }
    }

    /// The colour `t` of the way along, 0 to 1.
    pub(crate) fn at(&self, t: f32) -> Color {
        let after = self.stops.iter().position(|(offset, _)| *offset >= t);
        let stop = |index: usize| self.stops.get(index).copied();
        let (before, after) = match after {
            Some(index) => (stop(index.saturating_sub(1)), stop(index)),
            None => (self.stops.last().copied(), self.stops.last().copied()),
        };
        match (before, after) {
            (Some((near, one)), Some((far, other))) if far > near && t > near => {
                between(one, other, (t - near) / (far - near))
            }
            (_, Some((_, color))) => color,
            _ => Color::TRANSPARENT,
        }
    }

    /// The colour halfway along, which stands for the gradient where one
    /// colour is needed.
    pub(crate) fn middle(&self) -> Color {
        self.at(0.5)
    }

    /// As iced's own widgets take it; its middle colour where it has more
    /// stops than iced holds.
    pub(crate) fn background(&self) -> Background {
        if self.stops.len() > ICED_STOPS {
            return Background::Color(self.middle());
        }
        // Not `Linear::add_stop`, which puts a stop in the place of another
        // at its offset: two there are a step.
        let mut stops = [None; ICED_STOPS];
        for (stop, &(offset, color)) in stops.iter_mut().zip(self.stops.iter()) {
            *stop = Some(ColorStop { offset, color });
        }
        Linear {
            angle: Radians(self.angle.to_radians()),
            stops,
        }
        .into()
    }
}

/// The parts of a [`Ramp`] the crate's painter reads.
#[cfg(feature = "widgets")]
impl Ramp {
    /// iced's gradient, as a style function gives it.
    pub(crate) fn of_iced(gradient: &iced_core::Gradient) -> Self {
        let iced_core::Gradient::Linear(linear) = gradient;
        Self {
            angle: linear.angle.0.to_degrees(),
            stops: (linear.stops.iter().flatten())
                .map(|stop| (stop.offset, stop.color))
                .collect(),
        }
    }

    pub(crate) fn angle(&self) -> f32 {
        self.angle
    }

    pub(crate) fn stops(&self) -> &[(f32, Color)] {
        &self.stops
    }

    /// The fills `looks`, each a gradient or one colour, summed by their
    /// weights as [`crate::fade::mix_colors`] sums colours; `None` where none
    /// is a gradient, or two run at different angles.
    pub(crate) fn mixed(looks: &[(Option<&Self>, Option<Color>, f32)]) -> Option<Self> {
        let ramps = || looks.iter().filter_map(|(ramp, ..)| *ramp);
        let angle = ramps().next()?.angle;
        if ramps().any(|ramp| ramp.angle != angle) {
            return None;
        }
        let mut offsets: Vec<f32> = ramps()
            .flat_map(|ramp| ramp.stops.iter().map(|(offset, _)| *offset))
            .collect();
        offsets.sort_by(f32::total_cmp);
        offsets.dedup();
        let stops = offsets
            .into_iter()
            .filter_map(|offset| {
                let colors: Vec<(Option<Color>, f32)> = looks
                    .iter()
                    .map(|(ramp, flat, w)| (ramp.map(|ramp| ramp.at(offset)).or(*flat), *w))
                    .collect();
                Some((offset, crate::fade::mix_colors(&colors)?))
            })
            .collect();
        Some(Self { angle, stops })
    }
}

#[cfg(test)]
mod tests {
    use native_theme::{Color as Model, GradientStop};

    use super::*;

    fn gradient(angle_deg: f32, stops: &[(f32, Model)]) -> PaintLayer {
        PaintLayer::LinearGradient {
            angle_deg,
            stops: (stops.iter())
                .map(|&(offset, color)| GradientStop { offset, color })
                .collect(),
            blend: BlendMode::Normal,
        }
    }

    const TOP: Model = Model::new(1.0, 0.0, 0.0, 1.0);
    const FOOT: Model = Model::new(0.0, 0.0, 1.0, 1.0);

    /// A translucent layer over the gradient, and the gradient's own over a
    /// colour under it, are in its stops; without that the layers' colours
    /// would be lost.
    #[test]
    fn a_gradient_between_two_colours_is_one_gradient() {
        let over = Model::new(0.0, 1.0, 0.0, 0.5);
        let clear = Model::new(1.0, 1.0, 1.0, 0.0);
        let paint = Paint::layers(vec![
            PaintLayer::Solid {
                color: TOP,
                blend: BlendMode::Normal,
            },
            gradient(180.0, &[(0.0, clear), (1.0, FOOT)]),
            PaintLayer::Solid {
                color: over,
                blend: BlendMode::Normal,
            },
        ]);
        let ramp = Ramp::of(&paint);
        let stop = |offset, r, g, b| (offset, Color { r, g, b, a: 1.0 });
        assert_eq!(
            ramp.map(|ramp| (ramp.angle, ramp.stops.to_vec())),
            Some((
                180.0,
                vec![stop(0.0, 0.5, 0.5, 0.0), stop(1.0, 0.0, 0.5, 0.5)]
            ))
        );
    }

    /// Two gradients, a blended layer and a plain colour are no one gradient.
    #[test]
    fn layers_of_two_gradients_are_none() {
        let one = gradient(180.0, &[(0.0, TOP), (1.0, FOOT)]);
        assert!(Ramp::of(&Paint::layers(vec![one.clone()])).is_some());
        assert_eq!(Ramp::of(&Paint::layers(vec![one.clone(), one])), None);
        assert_eq!(Ramp::of(&Paint::Solid(TOP)), None);
        let blended = PaintLayer::LinearGradient {
            angle_deg: 180.0,
            stops: Arc::from([GradientStop {
                offset: 0.0,
                color: TOP,
            }]),
            blend: BlendMode::Multiply,
        };
        assert_eq!(Ramp::of(&Paint::layers(vec![blended])), None);
    }

    /// The colour between two stops, and even beyond the first and the last,
    /// as the fits of macOS 15's gradients read them (fits-accents.md §3.2).
    #[test]
    fn a_colour_is_even_beyond_the_stops() {
        let ramp = Ramp::of(&Paint::layers(vec![gradient(
            180.0,
            &[(0.4, TOP), (0.8, FOOT)],
        )]));
        let at = |t| ramp.as_ref().map(|ramp| ramp.at(t));
        assert_eq!(at(0.0), Some(to_color(TOP)));
        assert_eq!(at(1.0), Some(to_color(FOOT)));
        let middle = at(0.6).unwrap_or_default();
        assert!((middle.r - 0.5).abs() < 1e-6 && (middle.b - 0.5).abs() < 1e-6);
    }

    /// iced takes the same angle and stops, and gives them back.
    #[cfg(feature = "widgets")]
    #[test]
    fn iceds_gradient_is_the_same() {
        let ramp = Ramp::of(&Paint::layers(vec![gradient(
            180.0,
            &[(0.0, TOP), (0.5, FOOT), (1.0, TOP)],
        )]));
        let Some(ramp) = ramp else {
            panic!("one gradient")
        };
        let Background::Gradient(iced) = ramp.background() else {
            panic!("a gradient")
        };
        let back = Ramp::of_iced(&iced);
        assert!((back.angle - 180.0).abs() < 1e-4);
        assert_eq!(back.stops, ramp.stops);
    }
}
