//! What gpui's one-colour mask makes of an icon: an icon's pixels as an SVG a
//! mask carries, and the icons of one colour a mask would take it from.

use std::borrow::Cow;
use std::io::Cursor;

use native_theme::icons::{IconData, RgbaData};

use super::{
    ONE_COLOUR_TEST_SIZE, ONE_COLOUR_TOLERANCE, densest_pixel, mask_drawable, one_colour_deviation,
};

/// How every SVG [`framed`] writes begins, by which
/// [`mask_drawable`] knows one: it embeds an image, which native-theme's
/// rasteriser does not draw, so it is not judged by what it paints.
const OPEN: &str =
    r#"<svg xmlns="http://www.w3.org/2000/svg" data-mask="native-theme-gpui" viewBox=""#;

/// The SVG gpui draws `data` by as a mask in the widget's text colour, for a
/// place that takes a gpui-component `Icon` or a [`gpui::svg`] and nothing
/// else (`Icon::default().data(&svg)`): an SVG a mask carries as it is
/// ([`mask_drawable`]), and an icon of one colour that is pixels alone, as an
/// SF Symbol and a Segoe Fluent glyph are, as an SVG with the pixels in it,
/// centred in a square as large as their longer side. `None` where a mask
/// carries neither: an icon of several colours, or one that paints nothing.
///
/// The SVG of a pixel icon is gpui's to draw: native-theme's rasteriser draws
/// no image an SVG embeds, so [`to_image_source`](super::to_image_source) of
/// it is empty; give it the pixels. gpui draws a mask at twice the device
/// pixels it is shown at, so pixels that many across are drawn as they are
/// (gpui `src/svg_renderer.rs`, `SMOOTH_SVG_SCALE_FACTOR`).
///
/// ```no_run
/// use gpui_kit::component::Icon;
/// use native_theme_gpui::icons::mask_svg;
/// use native_theme_gpui::native_theme::icons::{IconRole, SfSymbolsLoader};
///
/// let trash = SfSymbolsLoader::new(IconRole::ActionDelete).load();
/// let icon = trash
///     .as_ref()
///     .and_then(mask_svg)
///     .map(|svg| Icon::default().data(&svg));
/// ```
#[must_use]
pub fn mask_svg(data: &IconData) -> Option<Cow<'_, [u8]>> {
    match data {
        IconData::Svg(svg) => {
            (mask_drawable(data) == Some(true)).then(|| Cow::Borrowed(svg.as_ref()))
        }
        IconData::Rgba(pixels) if one_colour(pixels) => framed(pixels, None).map(Cow::Owned),
        _ => None,
    }
}

/// Whether `data` is an icon of one colour that is its own, not the text's: a
/// freedesktop icon whose `current-color-scheme` style sheet gives what it
/// paints another class than `ColorScheme-Text`, as Breeze's `edit-delete`
/// is drawn in the scheme's negative text (kde-more.md K985). A mask carries
/// it ([`mask_drawable`]) and takes that colour from it, so a place that
/// takes an image draws it with [`gpui::img`] instead, as the platform does
/// ([`to_image_source`](super::to_image_source)). Loaded in the colours of a
/// selected row, where every class is the selection's text, it is none.
#[must_use]
pub fn has_own_colour(data: &IconData) -> bool {
    let IconData::Svg(svg) = data else {
        return false;
    };
    let Some(sheet) = std::str::from_utf8(svg).ok().and_then(scheme_sheet) else {
        return false;
    };
    let Ok(IconData::Rgba(pixels)) =
        native_theme::rasterize::rasterize_svg(svg, ONE_COLOUR_TEST_SIZE)
    else {
        return false;
    };
    if !one_colour(&pixels) {
        return false;
    }
    let Some([r, g, b, a]) = densest_pixel(&pixels) else {
        return false;
    };
    match text_colour(sheet) {
        TextColour::Unstated => true,
        TextColour::Unread => false,
        TextColour::Stated([text_r, text_g, text_b]) => [(r, text_r), (g, text_g), (b, text_b)]
            .into_iter()
            .any(|(painted, text)| {
                u32::from(a).saturating_mul(u32::from(painted.abs_diff(text)))
                    > ONE_COLOUR_TOLERANCE
            }),
    }
}

/// The SVG of an icon that is pixels of one colour, in a square `side` across
/// or as large as their longer side, whichever is the larger; `None` for any
/// other icon.
pub(super) fn framed_icon(data: &IconData, side: Option<u32>) -> Option<IconData> {
    match data {
        IconData::Rgba(pixels) if one_colour(pixels) => {
            framed(pixels, side).map(|svg| IconData::Svg(Cow::Owned(svg)))
        }
        _ => None,
    }
}

/// Whether every pixel `pixels` paints is of one colour, within the
/// tolerance [`mask_drawable`] has; `false` where none is painted.
fn one_colour(pixels: &RgbaData) -> bool {
    one_colour_deviation(pixels).is_some_and(|deviation| deviation <= ONE_COLOUR_TOLERANCE)
}

/// Whether `svg` is one [`framed`] wrote.
pub(super) fn is_framed(svg: &[u8]) -> bool {
    svg.starts_with(OPEN.as_bytes())
}

/// An SVG with `pixels` in it, each a unit of it, centred in a square as
/// large as their longer side, or `side` across where that is larger. `None`
/// where the pixels do not encode.
fn framed(pixels: &RgbaData, side: Option<u32>) -> Option<Vec<u8>> {
    let (width, height) = (pixels.width(), pixels.height());
    let longer = width.max(height);
    let side = match side {
        Some(side) => side.max(longer),
        None => longer,
    };
    let x = side.checked_sub(width)?.checked_div(2)?;
    let y = side.checked_sub(height)?.checked_div(2)?;
    let image = image::RgbaImage::from_raw(width, height, pixels.data().to_vec())?;
    let mut png = Cursor::new(Vec::new());
    image.write_to(&mut png, image::ImageFormat::Png).ok()?;
    let png = base64(png.get_ref())?;
    Some(
        format!(
            r#"{OPEN}0 0 {side} {side}"><image x="{x}" y="{y}" width="{width}" height="{height}" href="data:image/png;base64,{png}"/></svg>"#
        )
        .into_bytes(),
    )
}

/// `bytes` in base64 (RFC 4648, section 4), padded.
fn base64(bytes: &[u8]) -> Option<String> {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3).saturating_mul(4));
    for group in bytes.chunks(3) {
        let (bits, shifts, padding): (u32, &[u32], &str) = match *group {
            [a, b, c] => (
                u32::from(a) << 16 | u32::from(b) << 8 | u32::from(c),
                &[18, 12, 6, 0],
                "",
            ),
            [a, b] => (u32::from(a) << 16 | u32::from(b) << 8, &[18, 12, 6], "="),
            [a] => (u32::from(a) << 16, &[18, 12], "=="),
            _ => return None,
        };
        for shift in shifts {
            let digit = DIGITS.get((bits >> shift & 63) as usize)?;
            text.push(char::from(*digit));
        }
        text.push_str(padding);
    }
    Some(text)
}

/// The content of the `current-color-scheme` style sheet of `svg`; `None`
/// where it has none.
fn scheme_sheet(svg: &str) -> Option<&str> {
    let (_, after) = svg.split_once("current-color-scheme")?;
    let (_, content) = after.split_once('>')?;
    let (sheet, _) = content.split_once("</style")?;
    Some(sheet)
}

/// What a style sheet says of its text class.
enum TextColour {
    /// No rule for it.
    Unstated,
    /// A colour that is not read.
    Unread,
    Stated([u8; 3]),
}

/// The colour `sheet` gives `.ColorScheme-Text`, by its last rule.
fn text_colour(sheet: &str) -> TextColour {
    let mut found = TextColour::Unstated;
    for after in sheet.split(".ColorScheme-Text").skip(1) {
        // The class's own rule: not a longer name's, nor one of a list.
        let Some((body, _)) = after
            .trim_start()
            .strip_prefix('{')
            .and_then(|rule| rule.split_once('}'))
        else {
            continue;
        };
        for stated in body.split(';') {
            if let Some((name, value)) = stated.split_once(':')
                && name.trim() == "color"
            {
                found = match native_theme::Color::from_hex(value.trim()) {
                    Ok(colour) => {
                        let [r, g, b, _] = colour.to_srgb8();
                        TextColour::Stated([r, g, b])
                    }
                    Err(_) => TextColour::Unread,
                };
            }
        }
    }
    found
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// `width` x `height` pixels, each `of` its column (test data).
    fn pixels(width: u32, height: u32, of: impl Fn(u32) -> [u8; 4]) -> IconData {
        let mut data = Vec::new();
        for _ in 0..height {
            for x in 0..width {
                data.extend(of(x));
            }
        }
        IconData::rgba(width, height, data).expect("four bytes a pixel")
    }

    /// A tall glyph of one colour, one of its edges half covered (test data).
    fn glyph() -> IconData {
        pixels(4, 8, |x| match x {
            1 => [10, 20, 30, 255],
            2 => [10, 20, 30, 127],
            _ => [0, 0, 0, 0],
        })
    }

    #[test]
    fn base64_is_rfc_4648s() {
        // The RFC's own vectors, section 10.
        for (bytes, text) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(bytes.as_bytes()).as_deref(), Some(text));
        }
        // 11111011 11111111 is 62, 63 and 60: the last two digits are used.
        assert_eq!(base64(&[0xfb, 0xff]).as_deref(), Some("+/8="));
    }

    /// An icon that is pixels of one colour is an SVG a mask carries, in a
    /// square with the glyph in its middle; without it every place that takes
    /// an `Icon` alone is empty under SF Symbols and Segoe Fluent.
    #[test]
    fn a_pixel_icon_of_one_colour_is_an_svg_for_a_mask() {
        let data = glyph();
        assert_eq!(mask_drawable(&data), Some(false), "pixels as they are");
        let svg = mask_svg(&data).expect("one colour").into_owned();
        let text = String::from_utf8(svg.clone()).expect("text");
        assert!(text.contains(r#"viewBox="0 0 8 8""#), "{text}");
        assert!(
            text.contains(r#"<image x="2" y="0" width="4" height="8" "#),
            "{text}"
        );
        assert_eq!(
            mask_drawable(&IconData::Svg(Cow::Owned(svg))),
            Some(true),
            "its own SVG"
        );
    }

    /// The pixels are in the SVG unchanged.
    #[test]
    fn the_pixels_come_through_whole() {
        let IconData::Rgba(pixels) = glyph() else {
            panic!("pixels");
        };
        let image = image::RgbaImage::from_raw(4, 8, pixels.data().to_vec()).unwrap();
        let mut png = Cursor::new(Vec::new());
        image.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let text = String::from_utf8(framed(&pixels, None).unwrap()).unwrap();
        let (_, rest) = text.split_once("base64,").expect("a data URL");
        let (encoded, _) = rest.split_once('"').expect("its end");
        assert_eq!(Some(encoded), base64(png.get_ref()).as_deref());
        assert!(
            image::load_from_memory(png.get_ref()).is_ok_and(|read| read.to_rgba8() == image),
            "the PNG reads back"
        );
    }

    /// A square larger than the glyph keeps the glyph's size in it.
    #[test]
    fn a_larger_square_keeps_the_glyphs_size() {
        let IconData::Rgba(pixels) = glyph() else {
            panic!("pixels");
        };
        let text = String::from_utf8(framed(&pixels, Some(16)).unwrap()).unwrap();
        assert!(text.contains(r#"viewBox="0 0 16 16""#), "{text}");
        assert!(
            text.contains(r#"<image x="6" y="4" width="4" height="8" "#),
            "{text}"
        );
    }

    /// Nothing is made one colour that is not: a stock icon of Windows stays
    /// a picture.
    #[test]
    fn several_colours_and_nothing_are_no_mask() {
        let two = pixels(4, 4, |x| {
            if x < 2 {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            }
        });
        assert_eq!(mask_svg(&two), None);
        assert_eq!(mask_svg(&pixels(4, 4, |_| [0, 0, 0, 0])), None);
    }

    #[test]
    fn an_svg_is_its_own_mask_or_none() {
        let one = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M2 2h12v12H2z"/></svg>"#;
        assert_eq!(
            mask_svg(&IconData::Svg(Cow::Borrowed(one))).as_deref(),
            Some(one.as_slice())
        );
        let two = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#ff0000" d="M1 1h6v14H1z"/><path fill="#0000ff" d="M9 1h6v14H9z"/></svg>"##;
        assert_eq!(mask_svg(&IconData::Svg(Cow::Borrowed(two))), None);
    }

    /// A square of `class` under the style sheet `sheet` (test data).
    fn scheme_icon(sheet: &str, class: &str) -> IconData {
        IconData::Svg(Cow::Owned(
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><defs><style type="text/css" id="current-color-scheme">{sheet}</style></defs><path style="fill:currentColor" d="M2 2h12v12H2z" class="{class}"/></svg>"#
            )
            .into_bytes(),
        ))
    }

    /// A trash can in the scheme's negative text keeps its red, which a mask
    /// painted in the text's colour; an icon in the text's colour stays the
    /// widget's to colour. The colours are test data.
    #[test]
    fn an_icon_in_another_class_than_the_texts_has_its_own_colour() {
        const SHEET: &str =
            ".ColorScheme-Text { color:#232629; }.ColorScheme-NegativeText { color:#da4453; }";
        let negative = scheme_icon(SHEET, "ColorScheme-NegativeText");
        assert_eq!(mask_drawable(&negative), Some(true), "one colour");
        assert!(has_own_colour(&negative));
        assert!(!has_own_colour(&scheme_icon(SHEET, "ColorScheme-Text")));
        let only = ".ColorScheme-NegativeText { color:#da4453; }";
        assert!(
            has_own_colour(&scheme_icon(only, "ColorScheme-NegativeText")),
            "a file whose sheet has no text class"
        );
        let selected =
            ".ColorScheme-Text { color:#fcfcfc; }.ColorScheme-NegativeText { color:#fcfcfc; }";
        assert!(
            !has_own_colour(&scheme_icon(selected, "ColorScheme-NegativeText")),
            "on a selected row it is the selection's text"
        );
    }

    /// An icon outside a colour scheme has no text colour to differ from:
    /// Adwaita's symbolic icons and the bundled sets are the widget's to
    /// colour, whatever grey their files are in.
    #[test]
    fn an_icon_without_a_scheme_sheet_has_no_colour_of_its_own() {
        let grey = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#2e3436" d="M2 2h12v12H2z"/></svg>"##;
        assert!(!has_own_colour(&IconData::Svg(Cow::Borrowed(grey))));
        assert!(!has_own_colour(&glyph()));
    }
}
