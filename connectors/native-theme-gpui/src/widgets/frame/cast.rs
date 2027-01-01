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
    /// through, and those round a continuous corner follow it.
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
        if covered && !self.continuous {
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
}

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
#[cfg(test)]
pub(crate) fn take_casts() -> Vec<Cast> {
    CASTS.with(|casts| {
        casts
            .try_borrow_mut()
            .map(|mut casts| std::mem::take(&mut *casts))
            .unwrap_or_default()
    })
}
