//! Device pixels as KDE's Qt lays and draws them, for the parts the connector and the widgets
//! crate paint themselves (the ruling on scales below 1, part 2, rules CHILD and PEN; kde-more.md
//! K394 to K417). egui rounds a rectangle's edges and a clip to device pixels itself, halves up,
//! but from its `f32` product of a place and the scale, which at a scale such as 0.7 puts a tie
//! on the other side; here every rule is worked in doubles from the scale as the platform states
//! it ([`device_scale`]), and egui is handed a place already on a whole device pixel, which its
//! own rounding then leaves.

use egui::Rect;

/// `pixels_per_point`, egui's device scale, as the double the platform states it: the shortest
/// decimal that gives back egui's `f32` (0.9, not 0.89999997615814209), which Qt holds as a
/// double. A rule of whole device pixels taken from KDE needs it: at a product such as 0.9 × 60
/// the two lie on either side of a whole device pixel.
#[must_use]
pub fn device_scale(pixels_per_point: f32) -> f64 {
    match pixels_per_point.to_string().parse::<f64>() {
        Ok(stated) => stated,
        Err(_) => f64::from(pixels_per_point),
    }
}

/// The device pixels a child widget at `start`, `length` long, covers along one axis, in logical
/// pixels from the window's origin, at `pixels_per_point` (rule CHILD, kde-more.md K409: 768 of
/// 768 readings below 1): the first `r(s × start)`, the one past the last `r(fma(s, length, s ×
/// start))`, `r(v)` being `floor(v + 0.5)`, one rounding of the fused sum. As device pixels, the
/// end not included; `None` where a value is not finite or the scale not positive.
#[must_use]
pub fn device_span(start: f32, length: f32, pixels_per_point: f32) -> Option<(f64, f64)> {
    device_span_at(
        f64::from(start),
        f64::from(length),
        device_scale(pixels_per_point),
    )
}

/// [`device_span`] at `scale`, the scale as stated ([`device_scale`]), of a child widget at
/// `start`, `length` long, in logical pixels from an origin on a whole device pixel.
#[must_use]
pub fn device_span_at(start: f64, length: f64, scale: f64) -> Option<(f64, f64)> {
    let (s, x, w) = (scale, start, length);
    if !(s.is_finite() && s > 0.0 && x.is_finite() && w.is_finite()) {
        return None;
    }
    let first = (s * x + 0.5).floor();
    let end = (s.mul_add(w, s * x) + 0.5).floor();
    Some((first, end.max(first)))
}

/// A box of whole device pixels from the window's origin, each axis from its first pixel to the
/// one past its last, at a scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeviceBox {
    /// The first column and the one past the last.
    pub x: (f64, f64),
    /// The first row and the one past the last.
    pub y: (f64, f64),
    /// The scale as stated ([`device_scale`]).
    scale: f64,
}

impl DeviceBox {
    /// The box `x` by `y` of device pixels at `pixels_per_point`.
    #[must_use]
    pub fn new(x: (f64, f64), y: (f64, f64), pixels_per_point: f32) -> Self {
        Self {
            x,
            y,
            scale: device_scale(pixels_per_point),
        }
    }

    /// The device pixels KDE's widget of `rect`'s place and size paints in and is clipped to:
    /// [`device_span`] on both axes. `None` where a value is not finite or the scale not
    /// positive.
    #[must_use]
    pub fn of_widget(rect: Rect, pixels_per_point: f32) -> Option<Self> {
        let x = device_span(rect.min.x, rect.width(), pixels_per_point)?;
        let y = device_span(rect.min.y, rect.height(), pixels_per_point)?;
        Some(Self::new(x, y, pixels_per_point))
    }

    /// The pixels both boxes hold.
    #[must_use]
    pub fn intersect(self, other: Self) -> Self {
        let cut = |a: (f64, f64), b: (f64, f64)| (a.0.max(b.0), a.1.min(b.1));
        Self {
            x: cut(self.x, other.x),
            y: cut(self.y, other.y),
            scale: self.scale,
        }
    }

    /// The box in logical pixels, each edge on its whole device pixel; `None` where it holds no
    /// pixel.
    #[must_use]
    pub fn to_rect(self) -> Option<Rect> {
        let logical = |device: f64| (device / self.scale) as f32;
        let rect = Rect::from_min_max(
            egui::pos2(logical(self.x.0), logical(self.y.0)),
            egui::pos2(logical(self.x.1), logical(self.y.1)),
        );
        (self.x.0 < self.x.1 && self.y.0 < self.y.1 && rect.is_finite()).then_some(rect)
    }
}

/// A straight line a pen narrower than a device pixel draws (rule PEN, kde-more.md K252, K164,
/// K201, K239, K130, K152; the ruling on scales below 1): one device pixel thick, on the device
/// row or column `floor(s × c)` in doubles, `c` the coordinate the line is drawn at in logical
/// pixels from the window's origin (a line's row at scale 1 for Breeze's lines; the middle of
/// the logical pixel for a table's grid, K152), its colour at the pen's width times the scale of
/// its alpha; drawn also where no device pixel's middle lies under the pen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThinPen {
    /// The line's device row or column, from the window's origin.
    pub device: f64,
    /// The share of the pen's colour drawn on it: its width times the scale.
    pub share: f32,
    /// The scale as stated ([`device_scale`]).
    scale: f64,
}

impl ThinPen {
    /// The pen `width` wide drawing at `c` at `pixels_per_point`, where `width × scale` is less
    /// than one device pixel; `None` where it is one or more, or not positive, or a value is not
    /// finite: a site then draws its line as it does.
    #[must_use]
    pub fn at(c: f32, width: f32, pixels_per_point: f32) -> Option<Self> {
        let share = width * pixels_per_point;
        let scale = device_scale(pixels_per_point);
        let device = (scale * f64::from(c)).floor();
        (share > 0.0 && share < 1.0 && device.is_finite()).then_some(Self {
            device,
            share,
            scale,
        })
    }

    /// The device pixel the line lies on and the one past it.
    #[must_use]
    pub fn across(&self) -> (f64, f64) {
        (self.device, self.device + 1.0)
    }

    /// The device pixels from the one that holds `from` to the one that holds `to`, the first
    /// and the one past the last (an underline's ends: kde-more.md K394, first `floor(s × L)`,
    /// last `floor(s × R)`).
    #[must_use]
    pub fn along(&self, from: f32, to: f32) -> (f64, f64) {
        let first = (self.scale * f64::from(from)).floor();
        let last = (self.scale * f64::from(to)).floor().max(first);
        (first, last + 1.0)
    }

    /// `color` at the pen's share of its alpha.
    #[must_use]
    pub fn color(&self, color: egui::Color32) -> egui::Color32 {
        color.gamma_multiply(self.share)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;

    /// The device pixel a logical place `v` falls on at `ppp`, as egui's own rounding of a
    /// rectangle's edge has it: its `f32` product, halves up.
    fn egui_rounds(v: f32, ppp: f32) -> f32 {
        use egui::emath::GuiRounding as _;
        (v.round_to_pixels(ppp) * ppp).round()
    }

    /// CHILD's first pixel in doubles from the stated 0.7 against egui's `f32` product: they
    /// part on 36 of the whole places below 2,000 (45, 85, 165, ...), where the `f32` product
    /// lies under the tie; and the box hands egui edges its own rounding leaves where they are.
    #[test]
    fn a_span_is_worked_in_doubles_from_the_stated_scale() {
        let ppp = 0.7_f32;
        let mut parted = Vec::new();
        for c in 0_u16..2000 {
            let c = f32::from(c);
            let (first, _) = device_span(c, 1.0, ppp).unwrap();
            assert_eq!(first, (0.7 * f64::from(c) + 0.5).floor(), "{c}");
            if f64::from(egui_rounds(c, ppp)) != first {
                parted.push(c);
            }
            let widget = Rect::from_min_size(egui::pos2(c, c), egui::vec2(1.0, 1.0));
            let laid = DeviceBox::of_widget(widget, ppp).unwrap().to_rect();
            if let Some(laid) = laid {
                assert_eq!(f64::from(egui_rounds(laid.min.x, ppp)), first, "{c}");
                assert_eq!(f64::from(egui_rounds(laid.min.y, ppp)), first, "{c}");
            }
        }
        assert_eq!(parted.len(), 36, "{parted:?}");
        assert_eq!(parted[..3], [45.0, 85.0, 165.0]);
    }

    /// CHILD's far edge is one rounding of the fused sum: 0.7 × 12 + 0.7 × 13 is 17.5 summed in
    /// doubles and 17.499999999999996 fused, so a widget 13 wide at 12 ends before device 17
    /// (kde-more.md K409, the 0.7 tie); one 22 high at 50 ends at 65 at 0.9 and 54 at 0.75.
    #[test]
    fn a_spans_far_edge_rounds_the_fused_sum_once() {
        assert_eq!(device_span(12.0, 13.0, 0.7), Some((8.0, 17.0)));
        assert_eq!(device_span(50.0, 22.0, 0.9), Some((45.0, 65.0)));
        assert_eq!(device_span(50.0, 22.0, 0.75), Some((38.0, 54.0)));
        assert_eq!(device_span(0.0, 22.0, 0.75), Some((0.0, 17.0)));
        assert_eq!(device_span(0.0, 22.0, f32::NAN), None);
    }

    /// PEN's row from the stated scale: c 10 is 9 at 0.9 and 7 at 0.7, c 60 is 54 at 0.9, where
    /// the `f32` scale widened to a double gives 8, 6 and 53; K164's c 26 is 19 at 0.75 and 13
    /// at 0.5, at a share of the scale; a pen of a device pixel or more is none.
    #[test]
    fn a_thin_pen_lies_on_the_floor_of_the_stated_product() {
        let row = |c: f32, ppp: f32| ThinPen::at(c, 1.0, ppp).map(|pen| pen.device);
        assert_eq!(row(10.0, 0.9), Some(9.0));
        assert_eq!(row(10.0, 0.7), Some(7.0));
        assert_eq!(row(60.0, 0.9), Some(54.0));
        assert_eq!((f64::from(0.9_f32) * 10.0).floor(), 8.0);
        assert_eq!((f64::from(0.7_f32) * 10.0).floor(), 6.0);
        assert_eq!((f64::from(0.9_f32) * 60.0).floor(), 53.0);
        assert_eq!(row(26.0, 0.75), Some(19.0));
        assert_eq!(row(26.0, 0.5), Some(13.0));
        assert_eq!(
            ThinPen::at(26.0, 1.0, 0.75).map(|pen| pen.share),
            Some(0.75)
        );
        assert_eq!(row(26.0, 1.0), None);
        assert_eq!(ThinPen::at(26.0, 2.0, 0.5), None);
        // K164-cont's ends, L 26 and R 54: 19..40 at 0.75, 13..27 at 0.5
        let ends = |ppp: f32| ThinPen::at(26.0, 1.0, ppp).unwrap().along(26.0, 54.0);
        assert_eq!(ends(0.75), (19.0, 41.0));
        assert_eq!(ends(0.5), (13.0, 28.0));
    }
}
