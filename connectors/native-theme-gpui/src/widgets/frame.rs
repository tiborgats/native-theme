//! A part's box as its theme states it (0.8.3 spec, the gpui part, G1).
//!
//! gpui's list of shadows (`Styled::shadow`) can neither cut the part's box
//! out of its outer shadows nor round a spread layer's corners: it paints
//! each layer under the whole box, and grows the box by the spread but not
//! its corners (gpui `window.rs`, `Window::paint_drop_shadows`). Its shader
//! misses the Gaussian at the corners, too ([`mesh`]). The painter here
//! draws the outer shadows as CSS Backgrounds and Borders Level 3 §6.1
//! draws a box shadow, as a mesh of quads outside the part.

#![cfg_attr(not(test), allow(dead_code))]

mod mesh;

use gpui::{Bounds, Pixels, Window, point, px};
use native_theme::ShadowLayer;

use mesh::{DeviceBox, MeshLayer};

/// A box with rounded corners in logical pixels; radii top left, top
/// right, bottom right, bottom left, fitted to the box (CSS §4.5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RoundBox {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    radii: [f32; 4],
}

impl RoundBox {
    /// `bounds` with the corner radii `radii` (top left, top right, bottom
    /// right, bottom left), scaled down together where two of them do not
    /// fit their side (CSS §4.5).
    pub(crate) fn new(bounds: Bounds<Pixels>, radii: [f32; 4]) -> Self {
        Self {
            left: f32::from(bounds.left()),
            top: f32::from(bounds.top()),
            right: f32::from(bounds.right()),
            bottom: f32::from(bounds.bottom()),
            radii: radii.map(|radius| radius.max(0.0)),
        }
        .fitted()
    }

    fn width(&self) -> f32 {
        self.right - self.left
    }

    fn height(&self) -> f32 {
        self.bottom - self.top
    }

    fn fitted(mut self) -> Self {
        let [tl, tr, br, bl] = self.radii;
        let mut factor: f32 = 1.0;
        for (side, sum) in [
            (self.width(), tl + tr),
            (self.height(), tr + br),
            (self.width(), br + bl),
            (self.height(), bl + tl),
        ] {
            if sum > 0.0 {
                factor = factor.min(side.max(0.0) / sum);
            }
        }
        if factor < 1.0 {
            self.radii = self.radii.map(|radius| radius * factor);
        }
        self
    }

    /// The box grown by `growth` on every side (shrunk where negative), its
    /// corners grown as CSS §6.1.1 grows a shadow's, then moved by
    /// `(dx, dy)`.
    fn shadow(&self, growth: f32, dx: f32, dy: f32) -> Self {
        Self {
            left: self.left - growth + dx,
            top: self.top - growth + dy,
            right: self.right + growth + dx,
            bottom: self.bottom + growth + dy,
            radii: self.radii.map(|radius| grown_radius(radius, growth)),
        }
        .fitted()
    }

    /// The box in device pixels of `scale`.
    fn device(&self, scale: f32) -> DeviceBox {
        let d = |v: f32| f64::from(v) * f64::from(scale);
        DeviceBox {
            left: d(self.left),
            top: d(self.top),
            right: d(self.right),
            bottom: d(self.bottom),
            radii: self.radii.map(d),
        }
    }
}

/// A corner's radius when its box grows by `growth` (shrinks where
/// negative): CSS §6.1.1.
fn grown_radius(radius: f32, growth: f32) -> f32 {
    if growth <= 0.0 {
        return (radius + growth).max(0.0);
    }
    let growth = if radius < growth {
        let ratio = radius / growth;
        growth * (1.0 + (ratio - 1.0).powi(3))
    } else {
        growth
    };
    radius + growth
}

/// Paints `layers` (the model's list, the front one first) outside `part`,
/// cut out of its box: each layer's box is the part's grown by its spread,
/// with its corners grown as CSS's, moved by its offset and blurred by a
/// Gaussian of half its `blur`. A pixel the part's edge crosses is painted
/// where `opaque` (the part's fill covers its share), else left out with
/// the box. Inner layers are left to `Window::paint_inset_shadows`.
pub(crate) fn paint_outer_shadows(
    part: RoundBox,
    layers: &[ShadowLayer],
    opaque: bool,
    window: &mut Window,
) {
    let scale = window.scale_factor();
    for patch in outer_mesh(part, layers, opaque, scale).iter() {
        let logical = |device: i32| px(device as f32 / scale);
        let [r, g, b, a] = patch.color;
        window.paint_quad(gpui::fill(
            Bounds::from_corners(
                point(logical(patch.x0), logical(patch.y0)),
                point(logical(patch.x1), logical(patch.y1)),
            ),
            gpui::Rgba { r, g, b, a },
        ));
    }
}

/// The mesh [`paint_outer_shadows`] paints at `scale`.
fn outer_mesh(
    part: RoundBox,
    layers: &[ShadowLayer],
    opaque: bool,
    scale: f32,
) -> std::rc::Rc<[mesh::Patch]> {
    let outer: Vec<MeshLayer> = layers
        .iter()
        .rev()
        .filter(|layer| !layer.inset)
        .map(|layer| MeshLayer {
            shape: part
                .shadow(layer.spread, layer.offset_x, layer.offset_y)
                .device(scale),
            sigma: f64::from(layer.blur.max(0.0)) / 2.0 * f64::from(scale),
            color: [layer.color.r, layer.color.g, layer.color.b, layer.color.a],
        })
        .collect();
    mesh::mesh(&part.device(scale), &outer, opaque)
}

#[cfg(test)]
mod tests;
