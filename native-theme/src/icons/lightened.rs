// An icon lightened channel by channel: what KDE draws on a hovered or pressed
// auto-raised tool button, and what `IconRenderingMode::Lightened` asks for.

use super::IconData;
use super::gray::filtered_svg;
use crate::Color;
use crate::platform::kde_icon_active::kde_icon_active;

/// What a table value adds to its channel: a 64th of an 8-bit step, so that a
/// renderer that cuts the fraction off (resvg 0.50.0
/// `src/filter/component_transfer.rs` `transfer`) draws the step itself, and
/// one that rounds draws it too.
const TABLE_BIAS: f64 = 1.0 / 64.0;

/// `color` with each of its red, green and blue 8-bit sRGB channels
/// ([`Color::to_srgb8`]) `v` turned to `⌊255 (v / 255)^(1 / 1.9)⌋`, the alpha
/// kept as it is: the KDE icon engine's Active mode, in which Breeze draws an
/// auto-raised tool button's icon under the pointer and pressed (kde-more.md
/// K268, measured). A channel of 0, 253, 254 or 255 stays as it is; every
/// other channel rises, a dark one most.
///
/// What an icon drawn in one colour is painted in where its style states
/// [`IconRenderingMode::Lightened`](crate::IconRenderingMode::Lightened). An
/// icon in its own colours goes through [`lightened_icon`].
///
/// # Examples
///
/// ```
/// use native_theme::Color;
/// use native_theme::icons::lightened;
///
/// let text = Color::from_srgb8(0x23, 0x26, 0x29, 0xff);
/// assert_eq!(lightened(text).to_srgb8(), [0x59, 0x5d, 0x61, 0xff]);
/// ```
#[must_use]
pub fn lightened(color: Color) -> Color {
    let [r, g, b, _] = color.to_srgb8();
    let [r, g, b] = [r, g, b].map(kde_icon_active);
    Color {
        a: color.a,
        ..Color::from_srgb8(r, g, b, u8::MAX)
    }
}

/// `icon` with every colour lightened ([`lightened`]), its alpha kept: what
/// an icon in its own colours is drawn from where its style states
/// [`IconRenderingMode::Lightened`](crate::IconRenderingMode::Lightened).
///
/// - [`IconData::Rgba`]: pixel by pixel, exact.
/// - [`IconData::Svg`]: the same document with all it draws in one group
///   behind a filter that maps each channel through the 256 values, so it
///   stays an SVG of the same size that any renderer with SVG filters draws
///   at any scale. Drawn by `resvg` an opaque pixel is the lightened pixel it
///   stands for. A translucent one is within one 8-bit step, as seen, of the
///   lightened value of a colour whose premultiplied value lies within one
///   step of its own: its straight colour is known only to that rounding, and
///   the lightening, steepest at dark values (0 to 13 in one step), carries
///   the difference on.
///
/// # Errors
///
/// [`crate::Error::ReaderFailed`] with reader `"svg-lightened"` where an SVG
/// cannot be read or would not come out lightened, for the reasons
/// [`gray_icon`](super::gray_icon) gives for its grey.
///
/// # Examples
///
/// ```
/// use native_theme::icons::{IconData, lightened_icon};
///
/// // One orange pixel, half covered.
/// let orange = IconData::rgba(1, 1, vec![0xf6, 0x74, 0x00, 0x80]).unwrap();
/// assert_eq!(lightened_icon(&orange).unwrap().bytes(), [0xfa, 0xa8, 0x00, 0x80]);
/// ```
pub fn lightened_icon(icon: &IconData) -> crate::Result<IconData> {
    let failed = |message: &str| crate::Error::ReaderFailed {
        reader: crate::reader_names::SVG_LIGHTENED,
        message: message.to_owned(),
    };
    match icon {
        IconData::Svg(svg) => {
            let text = std::str::from_utf8(svg).map_err(|e| failed(&e.to_string()))?;
            let lightened = filtered_svg(text, "lightened", transfer).map_err(failed)?;
            Ok(IconData::Svg(lightened.into_bytes().into()))
        }
        IconData::Rgba(rgba) => {
            let mut data = rgba.data().to_vec();
            for pixel in data.as_chunks_mut::<4>().0 {
                let [r, g, b, a] = *pixel;
                let [r, g, b] = [r, g, b].map(kde_icon_active);
                *pixel = [r, g, b, a];
            }
            IconData::rgba(rgba.width(), rgba.height(), data)
                .ok_or_else(|| failed("the pixels do not fill the icon's size"))
        }
    }
}

/// The attributes of a transfer function that maps a channel's 256 values as
/// [`kde_icon_active`] does: a discrete table of 256 values, the `v`-th for
/// the channel `v` (Filter Effects Module Level 1, `feComponentTransfer`,
/// `discrete`).
fn discrete_table() -> String {
    let max = f64::from(u8::MAX);
    let values: Vec<String> = (0..=u8::MAX)
        .map(|v| {
            let value = ((f64::from(kde_icon_active(v)) + TABLE_BIAS) / max).min(1.0);
            format!("{value:.8}")
        })
        .collect();
    format!("type=\"discrete\" tableValues=\"{}\"", values.join(" "))
}

/// The filter's primitive for the namespace prefix `prefix`: red, green and
/// blue each through [`discrete_table`], the alpha kept.
fn transfer(prefix: &str) -> String {
    let table = discrete_table();
    format!(
        "<{prefix}feComponentTransfer><{prefix}feFuncR {table}/><{prefix}feFuncG {table}/>\
         <{prefix}feFuncB {table}/></{prefix}feComponentTransfer>"
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn svg(text: impl Into<String>) -> IconData {
        IconData::Svg(text.into().into_bytes().into())
    }

    /// K268's pairs (kde-more.md, measured): Breeze's icon colour in light and
    /// in dark, and the own-colour `dialog-warning`'s orange and white.
    #[test]
    fn lightened_is_kde_s_active_mode() {
        for (rgb, active) in [
            ([0x23, 0x26, 0x29], [0x59, 0x5d, 0x61]),
            ([0xfc, 0xfc, 0xfc], [0xfd, 0xfd, 0xfd]),
            ([0xf6, 0x74, 0x00], [0xfa, 0xa8, 0x00]),
            ([0xff, 0xff, 0xff], [0xff, 0xff, 0xff]),
        ] {
            let [r, g, b] = rgb;
            let color = Color::from_srgb8(r, g, b, 0xff).with_alpha(0.3);
            let got = lightened(color);
            assert_eq!(got.to_srgb8()[..3], active, "{rgb:x?}");
            assert_eq!(got.a, color.a, "the alpha is kept");
        }
    }

    #[test]
    fn a_raster_is_lightened_pixel_by_pixel() {
        let icon = IconData::rgba(2, 1, vec![0x23, 0x26, 0x29, 0x80, 0, 1, 255, 0]).unwrap();
        assert_eq!(
            lightened_icon(&icon).unwrap(),
            IconData::rgba(2, 1, vec![0x59, 0x5d, 0x61, 0x80, 0, 13, 255, 0]).unwrap()
        );
    }

    /// The table's values, read back as a renderer that cuts the fraction
    /// off reads them, and as one that rounds: each the channel's own.
    #[test]
    fn the_svg_table_is_the_channel_function() {
        let table = discrete_table();
        let values: Vec<f32> = table
            .split('"')
            .nth(3)
            .unwrap()
            .split(' ')
            .map(|value| value.parse().unwrap())
            .collect();
        assert_eq!(values.len(), 256);
        for (v, value) in (0..=u8::MAX).zip(values) {
            let expected = f32::from(kde_icon_active(v));
            let channel = value * f32::from(u8::MAX);
            assert_eq!(channel.trunc(), expected, "{v}");
            assert_eq!(channel.round(), expected, "{v}");
        }
    }

    #[test]
    fn an_svg_it_cannot_read_is_an_error() {
        for text in [
            "",
            "<svg>",
            "<svg viewBox='0 0 16'></svg>",
            "<svg viewBox='0 0 16 16' filter='url(#f)'><path d='M0 0'/></svg>",
        ] {
            let err = lightened_icon(&svg(text)).expect_err(text);
            assert!(err.to_string().starts_with("svg-lightened"), "{err}");
        }
    }

    #[test]
    fn a_second_lightening_takes_another_id() {
        let icon =
            svg("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1 1'><path d='M0 0'/></svg>");
        let twice = lightened_icon(&lightened_icon(&icon).unwrap()).unwrap();
        let text = String::from_utf8(twice.bytes().to_vec()).unwrap();
        for id in ["native-theme-lightened-0", "native-theme-lightened-1"] {
            assert_eq!(text.matches(&format!("id=\"{id}\"")).count(), 1, "{id}");
        }
    }

    #[cfg(feature = "svg-rasterize")]
    mod drawn {
        use super::*;
        use crate::rasterize::rasterize_svg;

        /// The pixels of an SVG drawn at `size`.
        fn pixels(icon: &IconData, size: u32) -> Vec<[u8; 4]> {
            let IconData::Svg(bytes) = icon else {
                panic!("not an SVG");
            };
            let drawn = rasterize_svg(bytes, size).unwrap();
            drawn.bytes().as_chunks::<4>().0.to_vec()
        }

        /// What a pixel adds to any ground it is drawn over: its colour by
        /// its alpha.
        fn share(value: u8, alpha: u8) -> f32 {
            f32::from(value) * f32::from(alpha) / f32::from(u8::MAX)
        }

        /// `lightened_icon` of the drawing against the drawing lightened,
        /// pixel by pixel, the drawing being the same group behind a filter
        /// that changes nothing: the same alpha, the colour exact where the
        /// pixel is opaque, and where it is not within one step of what is
        /// seen of a channel lightened whose premultiplied value lies within
        /// one step of the drawn one's. The filter reads the straight colour
        /// back from the premultiplied one rounded, the drawing rounded down,
        /// and a dark channel rises by up to 13 steps a step (0 to 13), so
        /// that rounding shows in the output.
        fn assert_lightened(name: &str, icon: &IconData) -> crate::Result<()> {
            let lightened = lightened_icon(icon)?;
            let table = discrete_table();
            let text = String::from_utf8_lossy(lightened.bytes());
            assert_eq!(text.matches(&table).count(), 3, "{name}");
            let unchanged = svg(text.replace(&table, "type=\"identity\""));
            for size in [16, 22, 33, 64] {
                let original = pixels(&unchanged, size);
                assert!(original.iter().any(|p| p[3] > 0), "{name} draws nothing");
                for (i, (&[r, g, b, a], drawn)) in
                    original.iter().zip(pixels(&lightened, size)).enumerate()
                {
                    let expected = [r, g, b].map(kde_icon_active);
                    let at = format!(
                        "{name} at {size}, pixel {i}: {:?} drawn, {drawn:?} lightened, \
                         {expected:?} expected",
                        [r, g, b, a]
                    );
                    assert_eq!(drawn[3], a, "{at}");
                    if a == u8::MAX {
                        assert_eq!(drawn[..3], expected, "{at}");
                        continue;
                    }
                    for (value, input) in drawn[..3].iter().zip([r, g, b]) {
                        let seen = share(input, a).round();
                        let near = (0..=u8::MAX)
                            .filter(|&v| (share(v, a).round() - seen).abs() <= 1.0)
                            .map(kde_icon_active)
                            .any(|lifted| (share(*value, a) - share(lifted, a)).abs() <= 1.0);
                        assert!(near, "{at}");
                    }
                }
            }
            Ok(())
        }

        /// Breeze's text colour and an orange on a half-covered square, a
        /// gradient through every grey and a line.
        #[test]
        fn an_svg_is_lightened_as_its_pixels() -> crate::Result<()> {
            let icon = svg(
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'>\
                 <defs><linearGradient id='g'><stop offset='0' stop-color='#000'/>\
                 <stop offset='1' stop-color='#fff'/></linearGradient></defs>\
                 <path d='M0 0h8v8H0z' fill='#232629'/>\
                 <path d='M8 0h8v8H8z' fill='#f67400' opacity='.5'/>\
                 <path d='M0 8h16v6H0z' fill='url(#g)'/>\
                 <path d='M1 15h14' stroke='#3daee9'/></svg>",
            );
            assert_lightened("colours", &icon)?;
            let drawn = pixels(&lightened_icon(&icon)?, 16);
            assert_eq!(drawn[0], [0x59, 0x5d, 0x61, u8::MAX]);
            Ok(())
        }

        /// Every bundled icon in Breeze's text colour.
        #[test]
        fn a_bundled_icon_is_lightened() -> crate::Result<()> {
            let icons = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("icons");
            for set in ["lucide", "material"] {
                for entry in std::fs::read_dir(icons.join(set)).unwrap() {
                    let path = entry.unwrap().path();
                    let bytes = std::fs::read(&path).unwrap();
                    let text = Color::from_srgb8(0x23, 0x26, 0x29, 0xff);
                    let colored = crate::icons::colorize_monochrome_svg(&bytes, text);
                    assert_lightened(&path.display().to_string(), &IconData::Svg(colored.into()))?;
                }
            }
            Ok(())
        }
    }
}
