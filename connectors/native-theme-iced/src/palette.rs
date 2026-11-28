//! Converts a [`native_theme::color::Rgba`] to an [`iced_core::Color`].
//!
//! Note: `to_color()` preserves the alpha channel: a reader may state a
//! colour translucent (the macOS reader keeps each `NSColor`'s alpha), and
//! whatever alpha arrives is kept.

use native_theme::color::Rgba;

/// Convert a [`native_theme::color::Rgba`] to [`iced_core::Color`]. The
/// alpha channel is preserved faithfully.
#[must_use]
pub fn to_color(rgba: Rgba) -> iced_core::Color {
    let [r, g, b, a] = rgba.to_f32_array();
    iced_core::Color { r, g, b, a }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_color_converts_rgba() {
        let result = to_color(Rgba::rgb(255, 0, 0));
        // 255/255.0 = 1.0 exactly in f32, so exact comparison is safe
        assert_eq!(
            result,
            iced_core::Color {
                r: 1.0,
                g: 0.0,
                b: 0.0,
                a: 1.0
            },
            "expected exact red, got {:?}",
            result
        );
    }

    #[test]
    fn to_color_preserves_alpha() {
        let result = to_color(Rgba::new(0, 0, 0, 128));
        let expected_alpha = 128.0 / 255.0;
        assert!(
            (result.a - expected_alpha).abs() < 1e-6,
            "alpha should be ~{expected_alpha}, got {}",
            result.a
        );
        assert!((result.r).abs() < 1e-6, "r should be ~0, got {}", result.r);
    }
}
