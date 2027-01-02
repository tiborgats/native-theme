//! Lines and small boxes on whole device pixels, as wide wherever they stand: egui rounds each edge
//! of a rectangle by itself (`GuiRounding::round_to_pixels`), which at a scale of 1.25 makes a line
//! 1 wide one pixel in one place and two in another.

use egui::Rect;

use crate::vectors::{moved, scaled};

/// `length` as a whole number of device pixels at `pixels_per_point`, halves up, one at least; a
/// length that is not above 0 as it is.
#[must_use]
pub fn whole_length(length: f32, pixels_per_point: f32) -> f32 {
    if length > 0.0 {
        (length * pixels_per_point).round().max(1.0) / pixels_per_point
    } else {
        length
    }
}

/// `rect` on whole device pixels at `pixels_per_point`, its width and height [`whole_length`]s, as
/// near to its own place as such a box lies: an edge that lay on a pixel's edge stays there.
#[must_use]
pub fn whole_rect(rect: Rect, pixels_per_point: f32) -> Rect {
    let size = egui::vec2(
        whole_length(rect.width(), pixels_per_point),
        whole_length(rect.height(), pixels_per_point),
    );
    let least = moved(rect.center(), scaled(size, -0.5));
    let on = |v: f32| (v * pixels_per_point).round() / pixels_per_point;
    Rect::from_min_size(egui::pos2(on(least.x), on(least.y)), size)
}

/// The width a line `width` wide of a part's box is drawn in: a [`whole_length`] from one device
/// pixel on, a thinner line as it is, which is drawn at its share of a pixel.
pub(crate) fn whole_line(width: f32, pixels_per_point: f32) -> f32 {
    if width * pixels_per_point >= 1.0 {
        whole_length(width, pixels_per_point)
    } else {
        width
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line of 1 is one pixel at 1.25 and two at 1.5 wherever it stands, one of 3 four and five;
    /// each edge rounded by itself, it is one wider or narrower in some places.
    #[test]
    fn a_line_is_as_wide_wherever_it_stands() {
        use egui::emath::GuiRounding as _;
        let mut differ = false;
        for (ppp, length, pixels) in [
            (1.25_f32, 1.0_f32, 1.0_f32),
            (1.5, 1.0, 2.0),
            (1.25, 3.0, 4.0),
            (1.5, 3.0, 5.0),
            (1.0, 0.5, 1.0),
        ] {
            for step in 0_u8..40 {
                let at = egui::pos2(f32::from(step) * 0.25, 7.0);
                let line = Rect::from_min_size(at, egui::vec2(length, 20.0));
                let drawn = whole_rect(line, ppp);
                let wide = drawn.width() * ppp;
                assert!((wide - pixels).abs() < 1e-3, "{ppp}, {at:?}: {wide}");
                let edge = drawn.left() * ppp;
                assert!((edge - edge.round()).abs() < 1e-3, "{ppp}, {at:?}: {edge}");
                let own = line.round_to_pixels(ppp).width() * ppp;
                differ |= (own - pixels).abs() > 0.5;
            }
        }
        assert!(differ, "each edge rounded by itself is the same");
    }

    /// A line beside a box's edge that lies on a pixel's keeps that edge, on either side.
    #[test]
    fn a_line_keeps_the_edge_it_lies_at() {
        for ppp in [1.25_f32, 1.5, 1.75] {
            for length in [1.0_f32, 2.0, 3.0] {
                let edge = 21.0 / ppp;
                let y = 0.0..=20.0;
                let after = Rect::from_x_y_ranges(edge..=edge + length, y.clone());
                let before = Rect::from_x_y_ranges(edge - length..=edge, y);
                let (left, right) = (
                    whole_rect(after, ppp).left(),
                    whole_rect(before, ppp).right(),
                );
                assert!((left - edge).abs() < 1e-4, "{ppp}, {length}: {left}");
                assert!((right - edge).abs() < 1e-4, "{ppp}, {length}: {right}");
            }
        }
    }
}
