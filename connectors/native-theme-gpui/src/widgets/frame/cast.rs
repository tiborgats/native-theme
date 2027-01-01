//! The shadow a frame casts where its theme states none
//! ([`PartFrame::casting`](super::PartFrame)).

#[cfg(test)]
use std::cell::RefCell;

use gpui::{Bounds, BoxShadow, Corners, Pixels, Window, px};

use super::mesh::MeshLayer;
use super::{Look, RoundBox, paint_mesh};

impl Look {
    /// Paints [`PartFrame::casting`](super::PartFrame)'s `shadows` of the
    /// look, at the share `ink` of theirs, on `bounds`, faded as
    /// [`Look::paint`] fades it, and by the cube of `shown` too: gpui's own,
    /// which lie under the whole box, where an opaque box covers them, in an
    /// element that does not fade it, and elsewhere as the theme's are
    /// painted, outside the box alone. So none shows through a part seen
    /// through, and those round a continuous corner follow it wherever it
    /// shows ([`Look::blurs_its_curve`]).
    pub(super) fn cast(
        &self,
        shadows: &[BoxShadow],
        ink: f32,
        bounds: Bounds<Pixels>,
        shown: Option<f32>,
        window: &mut Window,
    ) {
        #[cfg(test)]
        record_cast(bounds, shadows);
        let (fade, faint) = match shown {
            Some(shown) => ((self.opacity * shown).clamp(0.0, 1.0), ink * shown.powi(3)),
            None => (self.opacity, ink),
        };
        let under = self.under(fade, window.scale_factor());
        let filled = self
            .fill
            .is_some_and(|fill| fill.a * fade * self.around >= 1.0);
        let covered = filled && under.is_some_and(|under| under >= 1.0);
        if covered && (!self.continuous || self.blurs_its_curve(shadows)) {
            let faded: Vec<_> = shadows
                .iter()
                .map(|layer| BoxShadow {
                    color: layer.color.opacity(fade * faint),
                    ..layer.clone()
                })
                .collect();
            let [top_left, top_right, bottom_right, bottom_left] = self.radii.map(px);
            let corners = Corners {
                top_left,
                top_right,
                bottom_right,
                bottom_left,
            };
            let corners = corners.clamp_radii_for_quad_size(bounds.size);
            window.paint_drop_shadows(bounds, corners, &faded);
            return;
        }
        let outline = RoundBox::new(bounds, self.radii, self.qt_corners).curving(self.continuous);
        let layers = mesh_layers(shadows, window.scale_factor());
        paint_mesh(outline, &layers, under, fade * faint, self.home, window);
    }

    /// Whether `shadows` blur a continuous corner so far that gpui's own,
    /// round the circle of its radius, differ from them by no more than half
    /// a step of 255: a dialog's, whose mesh would be some thousand quads. A
    /// Gaussian holds no more of the area between the two edges than that
    /// area times its greatest value, `1 / (2πσ²)`.
    fn blurs_its_curve(&self, shadows: &[BoxShadow]) -> bool {
        let radius = self.radii.into_iter().fold(0.0, f32::max);
        let most: f32 = shadows
            .iter()
            .filter(|layer| !layer.inset)
            .map(|layer| {
                // gpui's blur radius is the Gaussian's sigma.
                let [grown, sigma] = [layer.spread_radius, layer.blur_radius].map(f32::from);
                let across = (radius + grown.max(0.0)) / sigma;
                layer.color.a * BETWEEN * across * across / std::f32::consts::TAU
            })
            .sum();
        most <= 0.5 / 255.0
    }
}

/// The area between a continuous corner's curve and the circle of its
/// radius, in radii squared: [`curve::corner`](super::curve) and the circle
/// summed line by line.
const BETWEEN: f32 = 0.0119;

/// gpui's outer `shadows`, painted one over the other, as the mesh takes
/// them, in the device pixels of `scale`: gpui's blur radius is the
/// Gaussian's sigma.
fn mesh_layers(shadows: &[BoxShadow], scale: f32) -> Vec<MeshLayer> {
    let device = |logical: Pixels| f64::from(f32::from(logical)) * f64::from(scale);
    shadows
        .iter()
        .filter(|layer| !layer.inset)
        .map(|layer| {
            let gpui::Rgba { r, g, b, a } = layer.color.into();
            MeshLayer {
                growth: device(layer.spread_radius),
                dx: device(layer.offset.x),
                dy: device(layer.offset.y),
                sigma: device(layer.blur_radius),
                color: [r, g, b, a],
            }
        })
        .collect()
}

/// A box that cast shadows, and the shadows, not faded.
#[cfg(test)]
pub(crate) type Cast = (Bounds<Pixels>, Vec<BoxShadow>);

#[cfg(test)]
thread_local! {
    /// What was cast on this thread since the last [`take_casts`].
    static CASTS: RefCell<Vec<Cast>> = const { RefCell::new(Vec::new()) };
}

#[cfg(test)]
fn record_cast(bounds: Bounds<Pixels>, shadows: &[BoxShadow]) {
    CASTS.with(|casts| {
        if let Ok(mut casts) = casts.try_borrow_mut() {
            casts.push((bounds, shadows.to_vec()));
        }
    });
}

/// What was cast on this thread since the last call, in paint order: a
/// shadow cut out of its box is no shadow in the scene, but quads.
#[cfg(all(test, feature = "gpui-fast"))]
pub(crate) fn take_casts() -> Vec<Cast> {
    CASTS.with(|casts| {
        casts
            .try_borrow_mut()
            .map(|mut casts| std::mem::take(&mut *casts))
            .unwrap_or_default()
    })
}

#[cfg(test)]
mod tests {
    use super::super::curve::{corner, parts};
    use super::BETWEEN;

    /// [`BETWEEN`] is the area between the curve and the circle, each edge
    /// read along the curve: a chord's strip by how far its middle lies from
    /// the circle.
    #[test]
    fn the_area_between_the_curve_and_the_circle() {
        let [a, b, c, d, e, f, g, h, i, j] = corner(1.0, [8.0, 8.0]);
        let mut last = a;
        let mut area = 0.0;
        for cubic in [[a, b, c, d], [d, e, f, g], [g, h, i, j]] {
            let mut from = last;
            for [one, other, to] in parts(cubic) {
                for step in 1..=64_u8 {
                    let t = f32::from(step) / 64.0;
                    let s = 1.0 - t;
                    let at = [0, 1].map(|axis: usize| {
                        let of = |p: [f32; 2]| p.get(axis).copied().unwrap_or(f32::NAN);
                        s * s * s * of(from)
                            + 3.0 * s * s * t * of(one)
                            + 3.0 * s * t * t * of(other)
                            + t * t * t * of(to)
                    });
                    let ([x0, y0], [x1, y1]) = (last, at);
                    let depth = 1.0 - (y0 + y1) / 2.0;
                    let circle = 1.0 - (1.0 - depth.max(0.0).powi(2)).max(0.0).sqrt();
                    area += ((x0 + x1) / 2.0 - circle).abs() * (y1 - y0);
                    last = at;
                }
                from = to;
            }
        }
        assert!((area - BETWEEN).abs() < 1e-4, "{area}");
    }
}
