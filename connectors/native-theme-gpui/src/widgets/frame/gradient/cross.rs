//! The fills of several looks drawn together while a fade runs between them,
//! where one of them has gradients.

use gpui::Hsla;

use super::Gradient;

/// A look's fill, the gradients over it, the lowest first, and the look's
/// weight among the others, 0 to 1.
pub(in crate::widgets::frame) type Weighed<'a> = (Option<Hsla>, &'a [Gradient], f32);

impl Gradient {
    /// The gradients `looks` have alike but for their colours, each stop in
    /// what `sum` makes of its colours in them; `None` where they differ in
    /// more.
    pub(in crate::widgets::frame) fn stop_by_stop(
        looks: &[&[Self]],
        sum: impl Fn(&[Hsla]) -> Option<Hsla>,
    ) -> Option<Vec<Self>> {
        let (first, others) = looks.split_first()?;
        let alike = others.iter().all(|other| {
            other.len() == first.len() && first.iter().zip(*other).all(|(a, b)| a.alike(b))
        });
        if !alike {
            return None;
        }
        let summed = |(at, one): (usize, &Self)| {
            let stops: Option<Vec<_>> = one
                .stops
                .iter()
                .enumerate()
                .map(|(stop, &(place, _))| {
                    let colours: Vec<_> = looks
                        .iter()
                        .filter_map(|look| Some(look.get(at)?.stops.get(stop)?.1))
                        .collect();
                    Some((place, sum(&colours)?))
                })
                .collect();
            Some(Self {
                angle: one.angle,
                stops: stops?,
            })
        };
        first.iter().enumerate().map(summed).collect()
    }

    /// Whether `other` differs in its colours alone.
    fn alike(&self, other: &Self) -> bool {
        self.angle == other.angle
            && self.stops.len() == other.stops.len()
            && self
                .stops
                .iter()
                .zip(&other.stops)
                .all(|((a, _), (b, _))| a == b)
    }

    /// Its colour where it has one alone.
    fn only_colour(&self) -> Option<Hsla> {
        let ((_, first), others) = self.stops.split_first()?;
        others.iter().all(|(_, c)| c == first).then_some(*first)
    }
}

/// The fills of `looks` laid one over the other so that of each as much is
/// seen as it weighs: a layer's share is what is to be seen of it by what
/// the layers over it leave to be seen. Two opaque looks halfway are the
/// upper one at half over the lower one whole, and hide the ground as either
/// does; each at half, they would let a quarter of it through. A gradient of
/// several alphas counts by its least.
pub(in crate::widgets::frame) fn laid(looks: &[Weighed]) -> (Option<Hsla>, Vec<Gradient>) {
    let mut left = 1.0_f32;
    let mut over = Vec::new();
    for (fill, gradients, weight) in looks.iter().rev() {
        let mut seen = weight.clamp(0.0, 1.0);
        let fill = fill.map(Gradient::solid);
        for layer in gradients.iter().rev().chain(&fill) {
            if seen <= 0.0 || left <= 0.0 {
                break;
            }
            let alpha = layer.least_alpha();
            over.push(layer.faded((seen / left).min(1.0)));
            left -= seen * alpha;
            seen *= 1.0 - alpha;
        }
    }
    // The lowest layer is the fill where it is of one colour.
    let fill = over.last().and_then(Gradient::only_colour);
    if fill.is_some() {
        over.pop();
    }
    over.reverse();
    (fill, over)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use gpui::{blue, red, white};

    use super::super::super::{Look, fades::summed};
    use super::*;

    fn gradient(from: Hsla, to: Hsla) -> Gradient {
        Gradient {
            angle: 180.0,
            stops: vec![(0.0, from), (1.0, to)],
        }
    }

    /// The red, green and blue, each by the alpha, and the alpha that `fill`
    /// and the first stops of `over` make where nothing lies under them.
    fn composited(fill: Option<Hsla>, over: &[Gradient]) -> [f32; 4] {
        let firsts = over.iter().filter_map(|one| Some(one.stops.first()?.1));
        fill.into_iter().chain(firsts).fold([0.0; 4], |below, c| {
            let c = c.to_rgb();
            let above = [c.r * c.a, c.g * c.a, c.b * c.a, c.a];
            let mut out = below;
            for (out, above) in out.iter_mut().zip(above) {
                *out = above + *out * (1.0 - c.a);
            }
            out
        })
    }

    fn near(found: [f32; 4], wanted: [f32; 4]) -> bool {
        found.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-3)
    }

    /// At every share of the way from an opaque gradient, alone or over a
    /// fill, to a solid fill, to a gradient another way and to a half
    /// transparent one, each look is seen by its weight, and the whole is as
    /// opaque as the two weighed. Each look laid at its own weight, two
    /// opaque ones were 0.75 opaque halfway.
    #[test]
    fn looks_laid_together_are_each_seen_by_their_weight() {
        let up = [gradient(red(), blue())];
        let across = [Gradient {
            angle: 90.0,
            ..gradient(blue(), red())
        }];
        let pale = [gradient(blue().opacity(0.5), blue().opacity(0.5))];
        let from = (None, &up[..]);
        let over_white = (Some(white()), &up[..]);
        let none: &[Gradient] = &[];
        let to = [(Some(blue()), none), (None, &across[..]), (None, &pale[..])];
        for from in [from, over_white] {
            for to in to {
                for step in 0..=10_u8 {
                    let share = f32::from(step) / 10.0;
                    let (fill, over) = laid(&[(from.0, from.1, 1.0 - share), (to.0, to.1, share)]);
                    let [a, b] = [from, to].map(|(fill, over)| composited(fill, over));
                    let mut wanted = [0.0; 4];
                    for (wanted, (a, b)) in wanted.iter_mut().zip(a.into_iter().zip(b)) {
                        *wanted = a * (1.0 - share) + b * share;
                    }
                    let found = composited(fill, &over);
                    assert!(
                        near(found, wanted),
                        "{share} from {from:?} to {to:?}: {found:?}, not {wanted:?}"
                    );
                }
            }
        }
    }

    /// Gradients alike but for their colours are summed stop by stop, as one
    /// gradient; of another angle they are not.
    #[test]
    fn alike_gradients_stay_one() {
        let (one, two) = ([gradient(red(), blue())], [gradient(blue(), blue())]);
        let half = |colours: &[Hsla]| summed(colours.iter().map(|c| (Some(*c), 0.5)));
        let found = Gradient::stop_by_stop(&[&one, &two], half).expect("alike");
        assert_eq!(found.len(), 1);
        assert!(near(composited(None, &found), [0.5, 0.0, 0.5, 1.0]));
        let turned = [Gradient {
            angle: 0.0,
            ..gradient(blue(), blue())
        }];
        assert_eq!(Gradient::stop_by_stop(&[&one, &turned], half), None);
    }

    /// A transition's halfway look from a gradient alone to a solid fill
    /// hides the ground.
    #[test]
    fn a_transition_from_a_gradient_to_a_fill_hides_the_ground() {
        use gpui_base::Interpolate as _;
        let bare = Look::of(&native_theme::PartStyle::default(), "test").expect("a look");
        let mut from = bare.clone();
        from.gradients = vec![gradient(red(), red())];
        let mut to = bare;
        to.fill = Some(blue());
        let half = from.interpolate(&to, 0.5);
        let found = composited(half.fill, &half.gradients);
        assert!(near(found, [0.5, 0.0, 0.5, 1.0]), "{found:?}");
    }
}
