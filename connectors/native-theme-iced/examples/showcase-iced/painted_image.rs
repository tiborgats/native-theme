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
        .chunks_exact(4)
        .flat_map(|pixel| {
            let cover = pixel.last().copied().unwrap_or_default();
            [r, g, b, scaled(cover, alpha)]
        })
        .collect();
    IconData::rgba(pixels.width(), pixels.height(), data)
}

/// `cover` of 255 times `alpha` of 255, rounded to the nearest.
fn scaled(cover: u8, alpha: u8) -> u8 {
    let product = u16::from(cover) * u16::from(alpha);
    u8::try_from((product + 127) / 255).unwrap_or(u8::MAX)
}
