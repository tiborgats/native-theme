//! A part's box as its theme states it (0.8.3 spec, the gpui part, G1).
//!
//! gpui's list of shadows (`Styled::shadow`) can neither cut the part's box
//! out of its outer shadows nor round a spread layer's corners: it paints
//! each layer under the whole box, and grows the box by the spread but not
//! its corners (gpui `window.rs`, `Window::paint_drop_shadows`). The
//! painter here does both, as CSS Backgrounds and Borders Level 3 §6.1
//! draws a box shadow. Until `PartFrame` paints through it, only the shadow
//! trial calls it.

#![cfg_attr(not(test), allow(dead_code))]

use gpui::{Bounds, BoxShadow, ContentMask, Corners, Hsla, PathBuilder, Pixels, Window, point, px};
use native_theme::ShadowLayer;

use crate::mapping::hsla;

/// How a layer with no blur is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unblurred {
    /// Through `Window::paint_drop_shadows`, as a blurred layer: its box is
    /// snapped outward to device pixels (`Window::cover_bounds`).
    DropShadow,
    /// As a filled path, whose edges keep their fractional positions.
    Path,
}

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

    fn bounds(&self) -> Bounds<Pixels> {
        Bounds::from_corners(
            point(px(self.left), px(self.top)),
            point(px(self.right), px(self.bottom)),
        )
    }

    fn corners(&self) -> Corners<Pixels> {
        let [top_left, top_right, bottom_right, bottom_left] = self.radii.map(px);
        Corners {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        }
    }

    /// The box's left edge at the height `y`, inside it.
    fn left_at(&self, y: f32) -> f32 {
        let [tl, _, _, bl] = self.radii;
        self.left + inset_at(tl, self.top + tl - y).max(inset_at(bl, y - (self.bottom - bl)))
    }

    /// The box's right edge at the height `y`, inside it.
    fn right_at(&self, y: f32) -> f32 {
        let [_, tr, br, _] = self.radii;
        self.right - inset_at(tr, self.top + tr - y).max(inset_at(br, y - (self.bottom - br)))
    }

    /// The leftmost of the box's left edge and the rightmost of its right
    /// edge between the heights `a` and `b`, inside it. Each edge runs
    /// straight between its two corners, and in a corner away from it, so
    /// the extremes lie at `a`, at `b` or where a corner meets the straight
    /// part.
    fn span(&self, a: f32, b: f32) -> (f32, f32) {
        let [tl, tr, br, bl] = self.radii;
        let heights = |top: f32, bottom: f32| {
            [
                a,
                b,
                (self.top + top).clamp(a, b),
                (self.bottom - bottom).clamp(a, b),
            ]
        };
        let left = heights(tl, bl)
            .into_iter()
            .map(|y| self.left_at(y))
            .fold(f32::INFINITY, f32::min);
        let right = heights(tr, br)
            .into_iter()
            .map(|y| self.right_at(y))
            .fold(f32::NEG_INFINITY, f32::max);
        (left, right)
    }

    /// The box's outline as a closed path, clockwise.
    fn path(&self) -> Option<gpui::Path> {
        let [tl, tr, br, bl] = self.radii;
        let (l, t, r, b) = (self.left, self.top, self.right, self.bottom);
        let at = |x: f32, y: f32| point(px(x), px(y));
        let mut path = PathBuilder::fill();
        path.move_to(at(l + tl, t));
        path.line_to(at(r - tr, t));
        arc(&mut path, tr, at(r, t + tr));
        path.line_to(at(r, b - br));
        arc(&mut path, br, at(r - br, b));
        path.line_to(at(l + bl, b));
        arc(&mut path, bl, at(l, b - bl));
        path.line_to(at(l, t + tl));
        arc(&mut path, tl, at(l + tl, t));
        path.close();
        path.build().ok()
    }
}

/// A quarter circle of `radius` to `to`, clockwise; none where the corner
/// is square.
fn arc(path: &mut PathBuilder, radius: f32, to: gpui::Point<Pixels>) {
    if radius > 0.0 {
        path.arc_to(point(px(radius), px(radius)), px(0.0), false, true, to);
    }
}

/// How far a corner of `radius` lies inside the straight edge at `depth`
/// from its centre towards the corner; 0 outside the corner.
fn inset_at(radius: f32, depth: f32) -> f32 {
    if radius <= 0.0 || depth <= 0.0 {
        return 0.0;
    }
    let depth = depth.min(radius);
    radius - (radius * radius - depth * depth).max(0.0).sqrt()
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

/// The masks that hold everything outside `part` within `reach`, in device
/// pixels of `scale`: a band above, a band below, and beside the part one
/// mask per run of device rows that leave the same room, so the rows of a
/// round corner get one each. No two overlap, and none holds a device
/// pixel the part covers any of.
fn outside_masks(part: &RoundBox, reach: &RoundBox, scale: f32) -> Vec<Bounds<Pixels>> {
    let device = |logical: f32| logical * scale;
    let logical = |device: f32| device / scale;
    let rect = |left: f32, top: f32, right: f32, bottom: f32| {
        (right > left && bottom > top)
            .then(|| Bounds::from_corners(point(px(left), px(top)), point(px(right), px(bottom))))
    };
    let first_row = device(part.top).floor();
    let end_row = device(part.bottom).ceil();
    let mut masks: Vec<Bounds<Pixels>> = Vec::new();
    masks.extend(rect(reach.left, reach.top, reach.right, logical(first_row)));
    masks.extend(rect(
        reach.left,
        logical(end_row),
        reach.right,
        reach.bottom,
    ));
    let mut runs: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut row = first_row;
    while row < end_row {
        let a = logical(row).max(part.top);
        let b = logical(row + 1.0).min(part.bottom);
        let (left, right) = part.span(a, b);
        let left = logical(device(left).floor());
        let right = logical(device(right).ceil());
        let top = logical(row);
        let bottom = logical(row + 1.0);
        match runs.last_mut() {
            Some(run) if run.0 == left && run.1 == right => run.3 = bottom,
            _ => runs.push((left, right, top, bottom)),
        }
        row += 1.0;
    }
    for (left, right, top, bottom) in runs {
        masks.extend(rect(reach.left, top, left, bottom));
        masks.extend(rect(right, top, reach.right, bottom));
    }
    masks
}

/// Paints `layers` (the model's list, the front one first) outside `part`,
/// cut out of its box: each layer's box is the part's grown by its spread,
/// with its corners grown as CSS's, moved by its offset and blurred by a
/// Gaussian of half its `blur`; a layer with no blur is drawn as
/// `unblurred` says. Inner layers are left to `Window::paint_inset_shadows`.
pub(crate) fn paint_outer_shadows(
    part: RoundBox,
    layers: &[ShadowLayer],
    unblurred: Unblurred,
    window: &mut Window,
) {
    let outer: Vec<(RoundBox, f32, Hsla)> = layers
        .iter()
        .rev()
        .filter(|layer| !layer.inset)
        .map(|layer| {
            (
                part.shadow(layer.spread, layer.offset_x, layer.offset_y),
                layer.blur / 2.0,
                hsla(layer.color),
            )
        })
        .collect();
    if outer.is_empty() {
        return;
    }
    // gpui paints a blurred box out to three standard deviations
    // (`Window::paint_drop_shadows`); one more device pixel for its snap.
    let reach = outer.iter().fold(part, |reach, (shape, sigma, _)| {
        let room = 3.0 * sigma + 1.0;
        RoundBox {
            left: reach.left.min(shape.left - room),
            top: reach.top.min(shape.top - room),
            right: reach.right.max(shape.right + room),
            bottom: reach.bottom.max(shape.bottom + room),
            radii: reach.radii,
        }
    });
    let masks = outside_masks(&part, &reach, window.scale_factor());
    for mask in masks {
        window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
            for (shape, sigma, color) in &outer {
                let path = (*sigma <= 0.0 && unblurred == Unblurred::Path)
                    .then(|| shape.path())
                    .flatten();
                match path {
                    Some(path) => window.paint_path(path, *color),
                    None => window.paint_drop_shadows(
                        shape.bounds(),
                        shape.corners(),
                        &[BoxShadow::new(px(0.0), px(0.0), *color).blur_radius(px(*sigma))],
                    ),
                }
            }
        });
    }
}

#[cfg(test)]
mod tests;
