//! A line round a whole box, some of whose sides have a colour of their own.

use gpui::{Bounds, ContentMask, Hsla, Pixels, Window, px};

use super::{from_sides, moved, side_bands, sides_of, snapped, snapped_stroke};
use crate::StrokeSides;

/// A line of one width on all four sides of a box: `colour` its round
/// corners' and every side's that has none of its `own` (top, right, bottom,
/// left). A side of its own colour is a thin box on that edge, as high or as
/// wide as the line: Windows' darker lower edge beside the round corners of
/// its buttons and fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ring {
    pub(super) colour: Hsla,
    pub(super) width: f32,
    own: [Option<Hsla>; 4],
}

impl Ring {
    /// The ring `sides` make; `None` where a side has no line or one of
    /// another width, or where neither the left and the right nor the top
    /// and the bottom side share a colour, which would be the corners'.
    pub(super) fn of(sides: &StrokeSides) -> Option<Self> {
        let [Some(top), Some(right), Some(bottom), Some(left)] = *sides else {
            return None;
        };
        let (_, width) = top;
        if [right, bottom, left]
            .iter()
            .any(|(_, other)| *other != width)
        {
            return None;
        }
        let colour = if left.0 == right.0 {
            left.0
        } else if top.0 == bottom.0 {
            top.0
        } else {
            return None;
        };
        Some(Self {
            colour,
            width,
            own: [top, right, bottom, left].map(|(own, _)| (own != colour).then_some(own)),
        })
    }

    /// Whether all four sides have one colour.
    pub(super) fn of_one_colour(&self) -> bool {
        self.own.iter().all(Option::is_none)
    }

    /// Calls `paint` with each of the ring's colours, the window masked to
    /// the device pixels of `scale` drawn in it: the sides of their own
    /// colour on the edges of `line_box`, the line's box, and the rest. No
    /// pixel lies in two of them, so a translucent line is laid once.
    pub(super) fn each(
        &self,
        line_box: Bounds<Pixels>,
        scale: f32,
        window: &mut Window,
        mut paint: impl FnMut(Hsla, &mut Window),
    ) {
        if self.of_one_colour() {
            paint(self.colour, window);
            return;
        }
        // A device pixel more on each side: a path's anti-aliased rim.
        let rim = 1.0 / scale;
        let outer = moved(snapped(line_box, scale), [Some(rim); 4]);
        let width = snapped_stroke(self.width, scale) + rim;
        let widths = self.own.map(|own| own.map(|_| width));
        let rest = moved(outer, widths.map(|width| width.map(|width| -width)));
        let bands = side_bands(outer, widths)
            .into_iter()
            .zip(self.own)
            .filter_map(|(band, own)| band.zip(own))
            .chain([(rest, self.colour)]);
        for (band, colour) in bands {
            window.with_content_mask(Some(device_mask(band, scale)), |window| {
                paint(colour, window);
            });
        }
    }
}

/// A content mask of `band`, whose edges lie on the device pixels of
/// `scale`: a quarter of one inside them, so that gpui's rounding outward
/// (`Window::cover_bounds`) ends at the band's own edges whatever `f32`
/// makes of them, and a path's pixels are masked by their middles.
pub(super) fn device_mask(band: Bounds<Pixels>, scale: f32) -> ContentMask<Pixels> {
    let inward = 0.25 / scale;
    let [l, t, r, b] = sides_of(band);
    let bounds = if r - l > 2.0 * inward && b - t > 2.0 * inward {
        from_sides(l + inward, t + inward, r - inward, b - inward)
    } else {
        Bounds::new(band.origin, gpui::size(px(0.), px(0.)))
    };
    ContentMask { bounds }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: Hsla = Hsla {
        h: 0.0,
        s: 0.0,
        l: 0.0,
        a: 0.16,
    };
    const PALE: Hsla = Hsla { a: 0.06, ..DARK };

    fn sides(colours: [Hsla; 4]) -> StrokeSides {
        colours.map(|colour| Some((colour, 1.0)))
    }

    /// Windows' control line: three sides of one colour, a darker bottom.
    #[test]
    fn the_odd_side_keeps_its_colour() {
        let ring = Ring::of(&sides([PALE, PALE, DARK, PALE]));
        let ring = ring.map(|ring| (ring.colour, ring.own));
        assert_eq!(ring, Some((PALE, [None, None, Some(DARK), None])));
        let left = Ring::of(&sides([PALE, PALE, PALE, DARK]));
        assert_eq!(
            left.map(|ring| (ring.colour, ring.own)),
            Some((PALE, [None, None, None, Some(DARK)]))
        );
    }

    /// Two and two colours, a width of its own and a side without a line
    /// have no ring.
    #[test]
    fn sides_without_one_line_make_no_ring() {
        assert_eq!(Ring::of(&sides([PALE, PALE, DARK, DARK])), None);
        let mut wider = sides([PALE; 4]);
        wider[2] = Some((PALE, 2.0));
        assert_eq!(Ring::of(&wider), None);
        let mut open = sides([PALE; 4]);
        open[2] = None;
        assert_eq!(Ring::of(&open), None);
    }

    /// The mask's edges lie inside the band's device pixels at a scale
    /// `f32` does not hold exactly.
    #[test]
    fn a_mask_covers_its_bands_device_pixels_and_no_more() {
        for scale in [1.0_f32, 1.1, 1.25, 1.5, 2.0] {
            for from in 0..40_u8 {
                let (from, to) = (f32::from(from), f32::from(from) + 1.0);
                let band = from_sides(from / scale, from / scale, to / scale, to / scale);
                let mask = sides_of(device_mask(band, scale).bounds).map(|at| at * scale);
                assert_eq!(
                    [mask[0].floor(), mask[2].ceil()],
                    [from, to],
                    "{scale} {from}"
                );
            }
        }
    }
}
