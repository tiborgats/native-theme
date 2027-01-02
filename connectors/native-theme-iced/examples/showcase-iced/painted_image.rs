//! An icon made of pixels in the colour its place gives it. iced's image
//! widget takes no colour (iced_widget 0.14.2 `src/image.rs`), where its svg
//! widget does, so an SF Symbol or a Segoe Fluent glyph, which the system
//! hands over as pixels, is painted before it becomes a handle.

use iced::Color;
use native_theme::icons::IconData;

/// `icon` with every pixel in `color`, each at its own coverage times
/// `color`'s alpha; `None` for an icon that is no image.
pub fn painted(icon: &IconData, color: Color) -> Option<IconData> {
    let IconData::Rgba(pixels) = icon else {
        return None;
    };
    let [r, g, b, alpha] = color.into_rgba8();
    let data = pixels
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|[.., cover]| [r, g, b, scaled(*cover, alpha)])
        .collect();
    IconData::rgba(pixels.width(), pixels.height(), data)
}

/// `cover` of 255 times `alpha` of 255, rounded to the nearest.
fn scaled(cover: u8, alpha: u8) -> u8 {
    (f32::from(cover) * f32::from(alpha) / 255.0).round() as u8
}
