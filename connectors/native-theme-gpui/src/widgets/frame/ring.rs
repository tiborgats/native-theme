//! A line round a whole box, some of whose sides have a colour or a width of
//! their own.

use gpui::{Bounds, ContentMask, Hsla, Pixels, Window, px};

use super::{from_sides, moved, side_bands, sides_of, snapped, snapped_stroke};
use crate::StrokeSides;

/// A line on all four sides of a box: `colour` and `width` its round
/// corners' and every side's that has none of its `own` (top, right, bottom,
/// left). A side of its own is a thin box on that edge, as high or as wide
/// as its line: Windows' darker lower edge beside the round corners of its
/// buttons and fields, and a focused field's, in the accent colour and 2
/// thick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ring {
    pub(super) colour: Hsla,
    pub(super) width: f32,
    own: [Option<(Hsla, f32)>; 4],
}

impl Ring {
    /// The ring `sides` make; `None` where a side has no line, or where
    /// neither the left and the right nor the top and the bottom side are
    /// one line, which would be the corners'.
    pub(super) fn of(sides: &StrokeSides) -> Option<Self> {
        let [Some(top), Some(right), Some(bottom), Some(left)] = *sides else {
            return None;
        };
        let shared = if left == right {
            left
        } else if top == bottom {
            top
        } else {
            return None;
        };
        let (colour, width) = shared;
        Some(Self {
            colour,
            width,
            own: [top, right, bottom, left].map(|own| (own != shared).then_some(own)),
        })
    }

    /// Whether all four sides are one line.
    pub(super) fn of_one_line(&self) -> bool {
        self.own.iter().all(Option::is_none)
    }

    /// Each side's width, top, right, bottom, left.
    pub(super) fn widths(&self) -> [f32; 4] {
        self.own.map(|own| match own {
            Some((_, width)) => width,
            None => self.width,
        })
    }

    /// Calls `paint` with each of the ring's lines, its colour and width, the
    /// window masked to the device pixels of `scale` drawn in it: the sides
    /// of their own on the edges of `line_box`, the line's box, and the
    /// rest. No pixel lies in two of them, so a translucent line is laid
    /// once.
    pub(super) fn each(
        &self,
        line_box: Bounds<Pixels>,
        scale: f32,
        window: &mut Window,
        mut paint: impl FnMut(Hsla, f32, &mut Window),
    ) {
        if self.of_one_line() {
            paint(self.colour, self.width, window);
            return;
        }
        // A device pixel more on each side: a path's anti-aliased rim.
        let rim = 1.0 / scale;
        let outer = moved(snapped(line_box, scale), [Some(rim); 4]);
        let widths = self
            .own
            .map(|own| own.map(|(_, width)| snapped_stroke(width, scale) + rim));
        let rest = moved(outer, widths.map(|width| width.map(|width| -width)));
        let bands = side_bands(outer, widths)
            .into_iter()
            .zip(self.own)
            .filter_map(|(band, own)| band.zip(own))
            .chain([(rest, (self.colour, self.width))]);
        for (band, (colour, width)) in bands {
            window.with_content_mask(Some(device_mask(band, scale)), |window| {
                paint(colour, width, window);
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
        assert_eq!(ring, Some((PALE, [None, None, Some((DARK, 1.0)), None])));
        let left = Ring::of(&sides([PALE, PALE, PALE, DARK]));
        assert_eq!(
            left.map(|ring| (ring.colour, ring.own)),
            Some((PALE, [None, None, None, Some((DARK, 1.0))]))
        );
    }

    /// A focused field's of Windows: three sides 1 wide, the bottom 2 wide;
    /// of its own where its width alone differs, too.
    #[test]
    fn the_odd_side_keeps_its_width() {
        for colour in [DARK, PALE] {
            let mut wider = sides([PALE; 4]);
            wider[2] = Some((colour, 2.0));
            let ring = Ring::of(&wider);
            assert_eq!(
                ring.map(|ring| (ring.width, ring.own, ring.widths())),
                Some((
                    1.0,
                    [None, None, Some((colour, 2.0)), None],
                    [1.0, 1.0, 2.0, 1.0]
                ))
            );
        }
    }

    /// Two and two colours, no two opposite sides as wide and a side without
    /// a line have no ring.
    #[test]
    fn sides_without_one_line_make_no_ring() {
        assert_eq!(Ring::of(&sides([PALE, PALE, DARK, DARK])), None);
        let widths = [1.0, 2.0, 3.0, 4.0].map(|width| Some((PALE, width)));
        assert_eq!(Ring::of(&widths), None);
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
