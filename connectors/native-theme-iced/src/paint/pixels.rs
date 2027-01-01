//! Lines and boxes on whole physical pixels where a
//! [`window_scale`](crate::widgets::window_scale) states the scale and no
//! raster rule holds: one edge lies on the nearest pixel edge and the length
//! is a whole number of pixels, so that a line is as wide wherever it
//! stands. iced snaps each edge by itself, which at 1.25 makes a line of 1
//! one pixel wide in one place and two in another.

use iced_core::Rectangle;

/// The scale whole pixels are counted at; `None` where nothing is snapped.
fn scale() -> Option<f32> {
    crate::scale::stated().filter(|_| !crate::scale::qt_raster())
}

/// The pixel edge nearest to `v`, in pixels, as iced's shader rounds
/// (iced_wgpu 0.14.0 `src/shader/quad/solid.wgsl`, `solid_vs_main`).
fn edge(v: f32) -> f32 {
    (v + 0.501).floor()
}

/// `length` as a whole number of pixels, one at least; none as none.
pub(crate) fn whole_length(length: f32) -> f32 {
    match scale() {
        Some(scale) if length > 0.0 => (length * scale).round().max(1.0) / scale,
        _ => length,
    }
}

/// The span from `at` of [`whole_length`] `length`, its end on the nearest
/// pixel edge where `from_end`, else its start.
pub(crate) fn whole_span((at, length): (f32, f32), from_end: bool) -> (f32, f32) {
    let Some(scale) = scale().filter(|_| length > 0.0) else {
        return (at, length);
    };
    let whole = whole_length(length);
    if from_end {
        (edge((at + length) * scale) / scale - whole, whole)
    } else {
        (edge(at * scale) / scale, whole)
    }
}

/// [`whole_span`] down the window, the scroll
/// ([`crate::scale::scrolled`]) taken off while it is snapped.
pub(crate) fn whole_rows((at, length): (f32, f32), from_end: bool) -> (f32, f32) {
    let moved = crate::scale::scrolled();
    let (at, length) = whole_span((at - moved, length), from_end);
    (at + moved, length)
}

/// `bounds` with each side on the nearest pixel edge, as iced draws a quad.
pub(crate) fn whole_box(bounds: Rectangle) -> Rectangle {
    let Some(scale) = scale() else {
        return bounds;
    };
    let moved = crate::scale::scrolled();
    let on = |v: f32| edge(v * scale) / scale;
    let (left, right) = (on(bounds.x), on(bounds.x + bounds.width));
    let top = on(bounds.y - moved);
    let bottom = on(bounds.y - moved + bounds.height);
    Rectangle {
        x: left,
        y: top + moved,
        width: right - left,
        height: bottom - top,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scale::with_scale;

    /// A line of 1 is one pixel wide at 1.25 and two at 1.5 wherever it
    /// starts, and one of 3 is 4 and 5. Each edge snapped by itself, it is
    /// one wider or narrower in some places.
    #[test]
    fn a_line_is_as_wide_wherever_it_stands() {
        for (scale, length, pixels) in [
            (1.25, 1.0, 1.0),
            (1.5, 1.0, 2.0),
            (1.25, 3.0, 4.0),
            (1.5, 3.0, 5.0),
            (1.0, 0.5, 1.0),
        ] {
            for at in 0..40 {
                let at = at as f32 * 0.25;
                for from_end in [false, true] {
                    let (start, drawn) =
                        with_scale(Some(scale), || whole_span((at, length), from_end));
                    let (start, drawn) = (start * scale, drawn * scale);
                    assert!((drawn - pixels).abs() < 1e-3, "{scale}, {at}: {drawn}");
                    assert!((start - start.round()).abs() < 1e-3, "{scale}, {at}");
                }
            }
        }
    }

    /// A span keeps the edge it is counted from.
    #[test]
    fn a_span_lies_at_its_edge() {
        // 280 and 279 at 1.5: pixels 420 and 419.
        let end = with_scale(Some(1.5), || whole_span((279.0, 1.0), true));
        assert!((end.0 * 1.5 - 418.0).abs() < 1e-3, "{end:?}");
        let start = with_scale(Some(1.5), || whole_span((280.0, 1.0), false));
        assert!((start.0 * 1.5 - 420.0).abs() < 1e-3, "{start:?}");
    }

    /// Without a stated scale, and on whole pixels, nothing moves.
    #[test]
    fn nothing_moves_without_a_scale() {
        assert_eq!(whole_span((10.3, 1.0), false), (10.3, 1.0));
        let whole = with_scale(Some(1.0), || whole_span((10.0, 3.0), true));
        assert_eq!(whole, (10.0, 3.0));
    }
}
