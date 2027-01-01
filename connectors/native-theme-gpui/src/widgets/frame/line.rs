//! A line round a box whose corners gpui's quad does not draw, quarter
//! ellipses and continuous ones: a path's stroke.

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

    /// Strokes `ring`'s line of the part on `bounds`, in the colours `faded`
    /// makes of its own.
    pub(super) fn stroke_line(
        &self,
        ring: &Ring,
        bounds: Bounds<Pixels>,
        faded: &impl Fn(Hsla) -> Hsla,
        window: &mut Window,
    ) {
        let scale = window.scale_factor();
        let (path, width) = self.stroked(ring, bounds, scale);
        if width <= 0.0 {
            return;
        }
        let Some(stroke) = path.path(PathBuilder::stroke(px(width))) else {
            return;
        };
        let line_box = moved(bounds, self.line_offsets());
        ring.each(line_box, scale, window, |colour, window| {
            let colour = if self.continuous {
                faded(pixel_share(colour, ring.width, scale))
            } else {
                faded(colour)
            };
            #[cfg(test)]
            super::record_path(path.bounds().scale(scale), Some(width * scale), colour);
            window.paint_path(stroke.clone(), colour);
        });
    }
}
