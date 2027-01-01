//! A frame at a part of its size: a dialog on its way in from a smaller one
//! (0.8.4 spec, K5). gpui scales no element, so the box is painted smaller or
//! larger about its middle, and the content, laid at its full size, shows
//! where the box is.

use gpui::{Bounds, ContentMask, HitboxBehavior, IntoElement, Pixels, Styled as _, Window, canvas};

use super::{Look, from_sides, sides_of, snapped};

/// `bounds` at `size` of itself about its middle, on gpui's device pixels at
/// `scale`.
fn about_middle(bounds: Bounds<Pixels>, size: f32, scale: f32) -> Bounds<Pixels> {
    let [left, top, right, bottom] = sides_of(bounds);
    let (x, y) = ((left + right) / 2.0, (top + bottom) / 2.0);
    let at = |middle: f32, side: f32| middle + (side - middle) * size;
    let sized = from_sides(at(x, left), at(y, top), at(x, right), at(y, bottom));
    snapped(sized, scale)
}

/// The box a frame laid on `bounds` is painted on at `size`, `bounds` at its
/// full size (`None`).
pub(super) fn painted(
    bounds: Bounds<Pixels>,
    size: Option<f32>,
    window: &Window,
) -> Bounds<Pixels> {
    match size {
        Some(size) => about_middle(bounds, size, window.scale_factor()),
        None => bounds,
    }
}

/// What shows of the content of a frame laid on `bounds`: all of it at the
/// frame's full size, else what lies in its box.
pub(super) fn mask(
    bounds: Bounds<Pixels>,
    size: Option<f32>,
    window: &Window,
) -> Option<ContentMask<Pixels>> {
    size.is_some().then(|| ContentMask {
        bounds: painted(bounds, size, window),
    })
}

/// Blocks the pointer from what lies behind the box that a frame as large as
/// the parent is painted on at `size`, and from nothing beside it.
pub(in crate::widgets) fn cover(size: f32) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            let bounds = painted(bounds, Some(size), window);
            window.insert_hitbox(bounds, HitboxBehavior::BlockMouse);
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl Look {
    /// The look of a box at `size`, its corners as much smaller or larger.
    pub(super) fn sized(mut self, size: Option<f32>) -> Self {
        if let Some(size) = size {
            self.radii = self.radii.map(|radius| radius * size);
            self.fill_radii = self.fill_radii.map(|radii| radii.map(|r| r * size));
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box of 200 by 100 at 0.8 and at 1.05, about its middle, its edges on
    /// device pixels at scale 2.
    #[test]
    fn a_box_grows_about_its_middle() {
        let full = from_sides(100., 50., 300., 150.);
        let part = about_middle(full, 0.8, 2.);
        assert_eq!(part, from_sides(120., 60., 280., 140.));
        let over = about_middle(full, 1.05, 2.);
        assert_eq!(over, from_sides(95., 47.5, 305., 152.5));
        assert_eq!(about_middle(full, 1., 2.), full);
    }
}
