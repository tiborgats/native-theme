//! A line round a box whose corners gpui's quad does not draw, quarter
//! ellipses and continuous ones: a path's stroke, or where a side is thicker
//! or thinner than the others, the area between two paths.

use gpui::{Bounds, Hsla, PathBuilder, Pixels, Window, px};

use super::ring::Ring;
use super::{Look, RoundBox, adjusted, moved, pixel_share, snapped, snapped_stroke};

impl Look {
    /// The path `ring`'s line of the part on `bounds` runs along, its centre
    /// line, and the width it is stroked in, at `scale`. Beside a continuous
    /// corner both as gpui lays a quad's border, the line's box and its width
    /// on whole device pixels; with Qt's corners as Breeze's pen has them
    /// ([`Look::line_path`]).
    pub(super) fn stroked(
        &self,
        ring: &Ring,
        bounds: Bounds<Pixels>,
        scale: f32,
    ) -> (RoundBox, f32) {
        if !self.continuous {
            let width = ring.width.max(0.0);
            return (self.line_path(snapped(bounds, scale), width), width);
        }
        let by = self.line_offsets();
        let edge = snapped(moved(bounds, by), scale);
        let width = snapped_stroke(ring.width, scale);
        let path = RoundBox::inside(edge, adjusted(self.radii, by), [width / 2.0; 4], false);
        (path.curving(true), width)
    }

    /// The boxes `ring`'s line of the part on `bounds` lies between, its
    /// outer edge and the same moved in by each side's own width, at
    /// `scale`: both on whole device pixels, as gpui lays a quad's border of
    /// four widths, so that a side runs out into the next one's width along
    /// the corner.
    pub(super) fn banded(
        &self,
        ring: &Ring,
        bounds: Bounds<Pixels>,
        scale: f32,
    ) -> (RoundBox, RoundBox) {
        let by = self.line_offsets();
        let edge = snapped(moved(bounds, by), scale);
        let radii = adjusted(self.radii, by);
        let moved_in =
            |by| RoundBox::inside(edge, radii, by, self.qt_corners).curving(self.continuous);
        let widths = ring.widths().map(|width| snapped_stroke(width, scale));
        (moved_in([0.0; 4]), moved_in(widths))
    }

    /// Paints `ring`'s line of the part on `bounds`, in the colours `faded`
    /// makes of its own: stroked where its sides are all as wide, else the
    /// area [`Look::banded`] states.
    pub(super) fn stroke_line(
        &self,
        ring: &Ring,
        bounds: Bounds<Pixels>,
        faded: &impl Fn(Hsla) -> Hsla,
        window: &mut Window,
    ) {
        let scale = window.scale_factor();
        let even = ring.widths().iter().all(|width| *width == ring.width);
        #[cfg_attr(not(test), allow(unused_variables))]
        let (path, drawn, stroke) = if even {
            let (path, width) = self.stroked(ring, bounds, scale);
            let drawn = (width > 0.0)
                .then(|| path.path(PathBuilder::stroke(px(width))))
                .flatten();
            (path, drawn, Some(width))
        } else {
            let (outer, inner) = self.banded(ring, bounds, scale);
            (outer, outer.less(&inner), None)
        };
        let Some(drawn) = drawn else {
            return;
        };
        let line_box = moved(bounds, self.line_offsets());
        ring.each(line_box, scale, window, |colour, width, window| {
            let colour = if even && !self.continuous {
                faded(colour)
            } else {
                faded(pixel_share(colour, width, scale))
            };
            #[cfg(test)]
            super::record_path(
                path.bounds().scale(scale),
                stroke.map(|width| width * scale),
                colour,
            );
            window.paint_path(drawn.clone(), colour);
        });
    }
}
