//! A fill painted in linear gradients: gpui's own gradient between two
//! stops, and one between each two neighbours where there are more.

use gpui::{Background, Bounds, Hsla, Pixels, linear_color_stop, linear_gradient};
use native_theme::{BlendMode, Color, Paint, PaintLayer, PartStated, PartStyle};

use super::{from_sides, mix, round_half_toward_zero, sides_of};
use crate::{Mapped, fill_of};

/// A linear gradient over a part's fill.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Gradient {
    /// The gradient line's angle as gpui and CSS take it, which the model's
    /// is read as: 0 towards the top, growing clockwise; 0 up to 360.
    angle: f32,
    /// Each stop's place along the line, 0 to 1, and its colour: two at
    /// least, and two alone where the line runs along no side.
    stops: Vec<(f32, Hsla)>,
}

/// What a widget's look made of the fill it holds, for the gradients its
/// frame paints over that fill ([`PartFrame::filled`]).
///
/// [`PartFrame::filled`]: super::PartFrame::filled
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LayerFade {
    alpha: f32,
    over: Option<(Hsla, f32)>,
}

impl LayerFade {
    /// The colours as the theme states them.
    pub(crate) const NONE: Self = Self {
        alpha: 1.0,
        over: None,
    };

    /// The fill at `alpha` of its own, the enabled one of a part the theme
    /// states no disabled fill for.
    pub(crate) fn dimmed(alpha: f32) -> Self {
        Self { alpha, over: None }
    }

    /// The widget then faded as one by `opacity` over `ground`.
    pub(crate) fn over(self, ground: Hsla, opacity: f32) -> Self {
        Self {
            over: Some((ground, opacity)),
            ..self
        }
    }

    /// What it makes of an opaque `colour`.
    pub(crate) fn of(self, colour: Hsla) -> Hsla {
        let colour = match self.over {
            Some((ground, opacity)) => crate::widgets::faded(ground, ground, colour, opacity),
            None => colour,
        };
        colour.opacity(self.alpha)
    }
}

/// `part`'s fill as it is painted: its one colour, and the gradients over
/// it, the lowest first. Of a layered fill with a linear gradient the colour
/// is that of the layers under the lowest one, composited, and each layer
/// over that one is a gradient, a solid one of a single colour. A fill
/// without one, or with a layer that is not drawn so (a radial gradient, a
/// blend mode, three stops along a slant), is its one colour
/// ([`crate::fill_of`]).
///
/// # Errors
///
/// As [`crate::fill_of`], where no gradient is drawn either.
pub(super) fn fill_layers(
    part: &PartStyle,
    home: &'static str,
) -> Mapped<(Option<Hsla>, Vec<Gradient>)> {
    let drawn = part
        .stated
        .contains(PartStated::FILL)
        .then(|| layers(&part.fill))
        .flatten();
    match drawn {
        Some(drawn) => Ok(drawn),
        None => Ok((fill_of(part, home)?, Vec::new())),
    }
}

/// Whether a frame paints linear gradients in `part`'s fill.
pub(crate) fn has_gradients(part: &PartStyle) -> bool {
    part.stated.contains(PartStated::FILL)
        && layers(&part.fill).is_some_and(|(_, over)| !over.is_empty())
}

/// The one colour a widget's look holds of `part`'s fill, over which its
/// frame paints the gradients: where they are drawn that of the layers under
/// the lowest, transparent where there is none (macOS's checked controls);
/// else as [`crate::fill`] reads it.
///
/// # Errors
///
/// As [`crate::fill`]; and for a fill with gradients where a
/// [`PartFrame`](super::PartFrame) does not draw the part, as nothing else
/// paints them.
pub(crate) fn painted_fill(part: &PartStyle, home: &'static str) -> Mapped<Hsla> {
    if !has_gradients(part) {
        return crate::fill(part, home);
    }
    super::PartFrame::new(part, home)?;
    let (ground, _) = fill_layers(part, home)?;
    Ok(ground.unwrap_or_else(gpui::transparent_black))
}

/// [`painted_fill`] where a rule states the part's fill for its state
/// ([`crate::state_fill_of`]); `None` where none does.
pub(crate) fn painted_state_fill(part: &PartStyle, home: &'static str) -> Mapped<Option<Hsla>> {
    if part.from_state.contains(PartStated::FILL) {
        painted_fill(part, home).map(Some)
    } else {
        Ok(None)
    }
}

/// [`fill_layers`] of a paint with a linear gradient; `None` where it has
/// none or a layer that is not drawn.
fn layers(paint: &Paint) -> Option<(Option<Hsla>, Vec<Gradient>)> {
    let Paint::Complex(paint) = paint else {
        return None;
    };
    let linear = |layer: &PaintLayer| matches!(layer, PaintLayer::LinearGradient { .. });
    let first = paint.layers.iter().position(linear)?;
    let (under, over) = paint.layers.split_at_checked(first)?;
    let mut ground: Option<Color> = None;
    for layer in under {
        let colour = one_colour(layer)?;
        ground = Some(match ground {
            Some(ground) => colour.composite_over(ground),
            None => colour,
        });
    }
    let over: Option<Vec<_>> = over.iter().map(Gradient::of).collect();
    Some((ground.map(crate::hsla), over?))
}

/// The one colour of a solid layer laid over what is below it, or of a
/// material's fallback.
fn one_colour(layer: &PaintLayer) -> Option<Color> {
    match layer {
        PaintLayer::Solid {
            color,
            blend: BlendMode::Normal,
        } => Some(*color),
        PaintLayer::Material(material) => Some(material.fallback),
        _ => None,
    }
}

impl Gradient {
    /// The gradient `layer` is drawn as.
    fn of(layer: &PaintLayer) -> Option<Self> {
        let PaintLayer::LinearGradient {
            angle_deg,
            stops,
            blend: BlendMode::Normal,
        } = layer
        else {
            let colour = crate::hsla(one_colour(layer)?);
            return Some(Self {
                angle: 0.0,
                stops: vec![(0.0, colour), (1.0, colour)],
            });
        };
        let angle = angle_deg.rem_euclid(360.0);
        let stops: Vec<_> = stops
            .iter()
            .map(|stop| (stop.offset, crate::hsla(stop.color)))
            .collect();
        let along_a_side = angle % 90.0 == 0.0;
        let drawn = angle.is_finite()
            && stops.iter().all(|(offset, _)| offset.is_finite())
            && (stops.len() == 2 || (stops.len() > 2 && along_a_side));
        drawn.then_some(Self { angle, stops })
    }

    /// The least alpha of its stops.
    pub(super) fn least_alpha(&self) -> f32 {
        self.stops.iter().map(|(_, c)| c.a).fold(1.0, f32::min)
    }

    /// The gradient with every stop's colour in what `colour` makes of it.
    fn coloured(&self, colour: impl Fn(Hsla) -> Hsla) -> Self {
        Self {
            angle: self.angle,
            stops: self.stops.iter().map(|&(at, c)| (at, colour(c))).collect(),
        }
    }

    /// The gradient over a fill its widget's look draws in what `fade` makes
    /// of an opaque colour: the fade of an opaque colour with the ground under
    /// it, and each stop's own alpha times that of the fade. Over the fill in
    /// the same fade it is the two faded as one.
    pub(super) fn toned(&self, fade: impl Fn(Hsla) -> Hsla) -> Self {
        self.coloured(|own| {
            let faded = fade(Hsla { a: 1.0, ..own });
            Hsla {
                a: own.a * faded.a,
                ..faded
            }
        })
    }

    /// The gradient at `share` of its alpha.
    pub(super) fn faded(&self, share: f32) -> Self {
        self.coloured(|colour| colour.opacity(share))
    }

    /// The gradients `t` of the way from `from` to `to`: alike ones stop by
    /// stop, one side's alone faded in or out, and any other pair `to`'s.
    pub(super) fn mixed(from: &[Self], to: &[Self], t: f32) -> Vec<Self> {
        let t = t.clamp(0.0, 1.0);
        match (from, to) {
            (_, []) => from.iter().map(|one| one.faded(1.0 - t)).collect(),
            ([], _) => to.iter().map(|one| one.faded(t)).collect(),
            _ if from.len() == to.len() && from.iter().zip(to).all(|(a, b)| a.alike(b)) => from
                .iter()
                .zip(to)
                .map(|(from, to)| Self {
                    angle: to.angle,
                    stops: from
                        .stops
                        .iter()
                        .zip(&to.stops)
                        .map(|(&(_, a), &(at, b))| (at, mix(a, b, t)))
                        .collect(),
                })
                .collect(),
            _ => to.to_vec(),
        }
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

    /// What is painted on `bounds`, the fill's box, each colour as `colour`
    /// makes it: a background of two stops, and the band of `bounds` it is
    /// painted in, its edges on the device pixels of `scale`; `None` for the
    /// whole of it. gpui clamps a colour past its two stops, so every band is
    /// painted as the whole box under a mask.
    pub(super) fn bands(
        &self,
        bounds: Bounds<Pixels>,
        scale: f32,
        colour: impl Fn(Hsla) -> Hsla,
    ) -> Vec<(Option<Bounds<Pixels>>, Background)> {
        let between = |(from, a): (f32, Hsla), (to, b): (f32, Hsla)| {
            linear_gradient(
                self.angle,
                linear_color_stop(colour(a), from),
                linear_color_stop(colour(b), to),
            )
        };
        if let [from, to] = self.stops.as_slice() {
            return vec![(None, between(*from, *to))];
        }
        // The band between two offsets, a pixel past the box at its ends.
        let [l, t, r, b] = sides_of(bounds);
        let snap = |at: f32| round_half_toward_zero(at * scale) / scale;
        let rim = 1.0 / scale;
        let backwards = self.angle == 0.0 || self.angle == 270.0;
        let across = self.angle == 90.0 || self.angle == 270.0;
        let (near, far) = if across { (l, r) } else { (t, b) };
        let at = |offset: f32| {
            let offset = offset.clamp(0.0, 1.0);
            let share = if backwards { 1.0 - offset } else { offset };
            snap(near + (far - near) * share)
        };
        let end = |last: bool| {
            if last == backwards {
                snap(near) - rim
            } else {
                snap(far) + rim
            }
        };
        let last = self.stops.len().saturating_sub(2);
        self.stops
            .iter()
            .zip(self.stops.iter().skip(1))
            .enumerate()
            .filter_map(|(nth, (&from, &to))| {
                let start = if nth == 0 { end(false) } else { at(from.0) };
                let stop = if nth == last { end(true) } else { at(to.0) };
                let (low, high) = (start.min(stop), start.max(stop));
                if high - low < 0.5 / scale {
                    return None;
                }
                let band = if across {
                    from_sides(low, t - rim, high, b + rim)
                } else {
                    from_sides(l - rim, low, r + rim, high)
                };
                Some((Some(band), between(from, to)))
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use native_theme::GradientStop;

    use super::*;

    const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
    const BLUE: Color = Color::new(0.0, 0.0, 1.0, 1.0);

    fn linear(angle_deg: f32, offsets: &[f32]) -> PaintLayer {
        let stop = |&offset: &f32| GradientStop { offset, color: RED };
        PaintLayer::LinearGradient {
            angle_deg,
            stops: offsets.iter().map(stop).collect::<Vec<_>>().into(),
            blend: BlendMode::Normal,
        }
    }

    fn part(layers: Vec<PaintLayer>) -> PartStyle {
        let mut part = PartStyle::default();
        part.fill = Paint::layers(layers);
        part.stated |= PartStated::FILL;
        part
    }

    /// Three stops are two gradients, one above the other, that meet on a
    /// device pixel's edge.
    #[test]
    fn three_stops_are_two_bands_that_meet() {
        let (ground, over) =
            fill_layers(&part(vec![linear(180.0, &[0.0, 0.25, 1.0])]), "part").expect("drawn");
        assert_eq!(ground, None);
        let [gradient] = over.as_slice() else {
            panic!("one gradient: {over:?}");
        };
        let bands = gradient.bands(from_sides(10.0, 10.0, 50.0, 30.0), 1.5, |c| c);
        let edges: Vec<_> = bands
            .iter()
            .filter_map(|(band, _)| band.map(|band| sides_of(band).map(|at| at * 1.5)))
            .collect();
        let [upper, lower] = edges.as_slice() else {
            panic!("two bands: {edges:?}");
        };
        // 10 + 20 / 4 is 15, the device row 22.5, which goes to 22.
        assert!((upper[3] - 22.0).abs() < 1e-3, "{edges:?}");
        assert_eq!(upper[3], lower[1]);
        assert!(
            upper[1] < 15.0 && lower[3] > 45.0,
            "past the box: {edges:?}"
        );
    }

    /// Towards the top the first stop's band is the lowest.
    #[test]
    fn a_gradient_towards_the_top_starts_below() {
        let gradient = Gradient::of(&linear(0.0, &[0.0, 0.25, 1.0])).expect("drawn");
        let bands = gradient.bands(from_sides(0.0, 0.0, 10.0, 40.0), 1.0, |c| c);
        let rows: Vec<_> = bands
            .iter()
            .filter_map(|(band, _)| band.map(|band| [sides_of(band)[1], sides_of(band)[3]]))
            .collect();
        assert_eq!(rows, vec![[30.0, 41.0], [-1.0, 30.0]]);
    }

    /// A frame in the fill of a look faded over its ground takes the
    /// gradient over it along: a stop at half alpha, mixed 2 in 5 with the
    /// white ground, still at half. Painted as the part states it, it would
    /// hide the faded fill. A line alone keeps neither.
    #[test]
    fn a_fade_of_the_fill_fades_the_gradients_over_it() {
        use super::super::PartFrame;
        let solid = PaintLayer::Solid {
            color: RED,
            blend: BlendMode::Normal,
        };
        let stop = |offset| GradientStop {
            offset,
            color: Color { a: 0.5, ..BLUE },
        };
        let over = PaintLayer::LinearGradient {
            angle_deg: 180.0,
            stops: vec![stop(0.0), stop(1.0)].into(),
            blend: BlendMode::Normal,
        };
        let part = part(vec![solid, over]);
        let frame = || PartFrame::new(&part, "part").expect("drawn");
        let white = crate::hsla(Color::WHITE);
        let fade = LayerFade::NONE.over(white, 0.4);
        let fill = crate::hsla(RED);
        for (layers, alpha) in [(fade, 0.5), (LayerFade { alpha: 0.5, ..fade }, 0.25)] {
            let faded = frame().filled([fill; 3], |own| layers.of(own));
            let look = faded.rest();
            assert_eq!(look.fill, Some(fill));
            let [gradient] = look.gradients.as_slice() else {
                panic!("one gradient: {:?}", look.gradients);
            };
            for (_, colour) in &gradient.stops {
                let c = colour.to_rgb();
                let off = [(c.r, 0.6), (c.g, 0.6), (c.b, 1.0), (c.a, alpha)];
                let near = off.iter().all(|(a, b)| (a - b).abs() < 1e-3);
                assert!(near, "{layers:?}: {c:?}");
            }
        }
        let line = frame().line_only();
        assert_eq!(line.rest().fill, None);
        assert_eq!(line.rest().gradients, Vec::new());
    }

    /// A solid layer under a gradient is the fill, one over it a gradient of
    /// one colour; a slant with three stops and a gradient without stops are
    /// not drawn, and the fill is then its one colour or unmapped.
    #[test]
    fn what_is_drawn_of_a_layered_fill() {
        let solid = PaintLayer::Solid {
            color: BLUE,
            blend: BlendMode::Normal,
        };
        let (ground, over) = fill_layers(
            &part(vec![
                solid.clone(),
                linear(180.0, &[0.0, 1.0]),
                solid.clone(),
            ]),
            "part",
        )
        .expect("drawn");
        assert_eq!(ground, Some(crate::hsla(BLUE)));
        assert_eq!(over.len(), 2);
        let slant = linear(45.0, &[0.0, 0.5, 1.0]);
        assert_eq!(
            fill_layers(&part(vec![solid, slant.clone()]), "part"),
            Ok((Some(crate::hsla(BLUE)), Vec::new()))
        );
        for layer in [slant, linear(180.0, &[])] {
            assert!(fill_layers(&part(vec![layer]), "part").is_err());
        }
    }
}
