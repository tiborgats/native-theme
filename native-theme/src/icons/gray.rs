// An icon in its greys: what KDE draws on a disabled control, and what
// `IconRenderingMode::Grayscale` asks for.

use super::IconData;
use crate::Color;

/// Qt's weights of red, green and blue in a grey, in 32nds (`qGray`,
/// qtbase v6.12.1 `src/gui/painting/qrgb.h`).
const GRAY_WEIGHTS: [u16; 3] = [11, 16, 5];
/// The weights' sum is 2 to this power.
const GRAY_SHIFT: u32 = 5;
/// The same weights as fractions of 1, one row of an SVG `feColorMatrix`. Its
/// last number adds a 64th of an 8-bit step, 1 / (64 × 255): a whole grey
/// computed in floating point can fall just below itself, and a renderer that
/// cuts the fraction off (resvg 0.50.0 `src/filter/color_matrix.rs`
/// `from_normalized`) would then draw it one step darker; a grey's own
/// fraction is in 32nds, so no other value changes.
const GRAY_ROW: &str = "0.34375 0.5 0.15625 0 0.00006127";
/// The `feColorMatrix` row that keeps the alpha.
const ALPHA_ROW: &str = "0 0 0 1 0";

/// The grey of 8-bit sRGB channels.
fn gray8([r, g, b]: [u8; 3]) -> u8 {
    let [wr, wg, wb] = GRAY_WEIGHTS;
    let weighted = |v: u8, weight: u16| u16::from(v).saturating_mul(weight);
    let sum = weighted(r, wr)
        .saturating_add(weighted(g, wg))
        .saturating_add(weighted(b, wb));
    // 32 × 255 is the largest sum, so the shifted value is a byte.
    (sum >> GRAY_SHIFT) as u8
}

/// The grey of `color`: `(11 r + 16 g + 5 b) / 32` of its 8-bit sRGB
/// channels ([`Color::to_srgb8`]), rounded down, in all three channels; the
/// alpha is kept as it is. This is Qt's `qGray`, the grey of KDE's disabled
/// icons.
///
/// What an icon drawn in one colour is painted in where its style states
/// [`IconRenderingMode::Grayscale`](crate::IconRenderingMode::Grayscale). An
/// icon in its own colours goes through [`gray_icon`]. The grey of a grey is
/// itself.
///
/// # Examples
///
/// ```
/// use native_theme::Color;
/// use native_theme::icons::gray;
///
/// let red = Color::from_srgb8(0xd4, 0x22, 0x35, 0xff);
/// assert_eq!(gray(red).to_srgb8(), [98, 98, 98, 255]);
/// ```
#[must_use]
pub fn gray(color: Color) -> Color {
    let [r, g, b, _] = color.to_srgb8();
    let value = gray8([r, g, b]);
    Color {
        a: color.a,
        ..Color::from_srgb8(value, value, value, u8::MAX)
    }
}

/// `icon` with every colour turned to its grey ([`gray`]), its alpha kept:
/// what an icon in its own colours is drawn from where its style states
/// [`IconRenderingMode::Grayscale`](crate::IconRenderingMode::Grayscale). The
/// style's [`opacity`](crate::IconStyle::opacity) is not applied here; the
/// connector draws the result at it.
///
/// - [`IconData::Rgba`]: pixel by pixel, exact.
/// - [`IconData::Svg`]: the same document with all it draws in one group
///   behind a filter of those weights, so it stays an SVG of the same size
///   that any renderer with SVG filters draws at any scale. Drawn by `resvg`
///   an opaque pixel is the grey of the pixel it stands for, a translucent
///   one within one 8-bit step of it as seen. An element that a style sheet
///   selects as a child of the root (`svg > path`) is no longer one, and
///   loses that rule.
///
/// # Errors
///
/// [`crate::Error::ReaderFailed`] with reader `"svg-gray"` where an SVG is
/// not UTF-8, its root element is not an `<svg>` that is closed at the end of
/// the document, or its `viewBox` is not four numbers with a positive width
/// and height.
///
/// # Examples
///
/// ```
/// use native_theme::icons::{IconData, gray_icon};
///
/// // One red pixel.
/// let red = IconData::rgba(1, 1, vec![255, 0, 0, 255]).unwrap();
/// assert_eq!(gray_icon(&red).unwrap().bytes(), [87, 87, 87, 255]);
/// ```
pub fn gray_icon(icon: &IconData) -> crate::Result<IconData> {
    let failed = |message: &str| crate::Error::ReaderFailed {
        reader: crate::reader_names::SVG_GRAY,
        message: message.to_owned(),
    };
    match icon {
        IconData::Svg(svg) => {
            let text = std::str::from_utf8(svg).map_err(|e| failed(&e.to_string()))?;
            let gray = gray_svg(text).map_err(failed)?;
            Ok(IconData::Svg(gray.into_bytes().into()))
        }
        IconData::Rgba(rgba) => {
            let mut data = rgba.data().to_vec();
            for pixel in data.as_chunks_mut::<4>().0 {
                let [r, g, b, a] = *pixel;
                let value = gray8([r, g, b]);
                *pixel = [value, value, value, a];
            }
            IconData::rgba(rgba.width(), rgba.height(), data)
                .ok_or_else(|| failed("the pixels do not fill the icon's size"))
        }
    }
}

/// The document with its root's content in one filtered group; what is wrong
/// with it otherwise.
fn gray_svg(svg: &str) -> Result<String, &'static str> {
    let Root {
        before,
        prefix,
        attributes,
        content,
    } = Root::find(svg).ok_or("the root element is not a closed <svg>")?;
    let Some(Content { text, after }) = content else {
        // `<svg/>` draws nothing.
        return Ok(svg.to_owned());
    };
    let Region {
        x,
        y,
        width,
        height,
    } = Region::of(attributes)?;
    let id = (0..=u32::MAX)
        .map(|n| format!("native-theme-gray-{n}"))
        .find(|id| !svg.contains(id.as_str()))
        .ok_or("no id is free for the filter")?;
    Ok(format!(
        "{before}<{prefix}filter id=\"{id}\" filterUnits=\"userSpaceOnUse\" \
         x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" \
         color-interpolation-filters=\"sRGB\"><{prefix}feColorMatrix type=\"matrix\" \
         values=\"{GRAY_ROW} {GRAY_ROW} {GRAY_ROW} {ALPHA_ROW}\"/></{prefix}filter>\
         <{prefix}g filter=\"url(#{id})\">{text}</{prefix}g>{after}"
    ))
}

/// An SVG document cut at its root element.
struct Root<'a> {
    /// The document up to the end of the root's opening tag.
    before: &'a str,
    /// The namespace prefix of the root's name with its colon, or nothing.
    prefix: &'a str,
    /// The opening tag's text after the name.
    attributes: &'a str,
    /// What the root holds; `None` for a self-closing one.
    content: Option<Content<'a>>,
}

/// What lies after a root's opening tag.
struct Content<'a> {
    /// Up to the root's closing tag.
    text: &'a str,
    /// From the closing tag to the document's end.
    after: &'a str,
}

impl<'a> Root<'a> {
    fn find(svg: &'a str) -> Option<Self> {
        let mut rest = svg.trim_start_matches('\u{feff}').trim_start();
        // The XML declaration, comments and a document type stand before it.
        let tag = loop {
            rest = if let Some(instruction) = rest.strip_prefix("<?") {
                instruction.split_once("?>")?.1
            } else if let Some(comment) = rest.strip_prefix("<!--") {
                comment.split_once("-->")?.1
            } else if let Some(declaration) = rest.strip_prefix("<!") {
                after_declaration(declaration)?
            } else {
                break rest.strip_prefix('<')?;
            }
            .trim_start();
        };
        let after_tag = after_declaration(tag)?;
        let opening = tag.strip_suffix(after_tag)?.strip_suffix('>')?;
        let (opening, empty) = match opening.strip_suffix('/') {
            Some(opening) => (opening, true),
            None => (opening, false),
        };
        let name = opening.split(|c: char| c.is_ascii_whitespace()).next()?;
        let prefix = name.strip_suffix("svg")?;
        if !prefix.is_empty() && !prefix.ends_with(':') {
            return None;
        }
        Some(Self {
            before: svg.strip_suffix(after_tag)?,
            prefix,
            attributes: opening.strip_prefix(name)?,
            content: match empty {
                true => None,
                false => Some(Content::find(after_tag, name)?),
            },
        })
    }
}

impl<'a> Content<'a> {
    /// The content of the root `name`, whose opening tag `rest` follows.
    fn find(rest: &'a str, name: &str) -> Option<Self> {
        // Comments and processing instructions may follow the root.
        let mut end = rest.trim_end();
        loop {
            end = if let Some(comment) = end.strip_suffix("-->") {
                comment.rsplit_once("<!--")?.0
            } else if let Some(instruction) = end.strip_suffix("?>") {
                instruction.rsplit_once("<?")?.0
            } else {
                break;
            }
            .trim_end();
        }
        let (text, closing) = end.rsplit_once("</")?;
        (closing.strip_suffix('>')?.trim_end() == name).then_some(Self {
            text,
            after: rest.strip_prefix(text)?,
        })
    }
}

/// What follows the `>` that ends the tag or the declaration `text` starts
/// in: not one in quotes, in a comment or in a document type's brackets.
fn after_declaration(mut text: &str) -> Option<&str> {
    let mut in_brackets = false;
    loop {
        if let Some(comment) = text.strip_prefix("<!--") {
            text = comment.split_once("-->")?.1;
            continue;
        }
        let mut chars = text.chars();
        let c = chars.next()?;
        text = chars.as_str();
        match c {
            '"' | '\'' => text = text.split_once(c)?.1,
            '[' => in_brackets = true,
            ']' => in_brackets = false,
            '>' if !in_brackets => return Some(text),
            _ => {}
        }
    }
}

/// The filter's region, as its attributes' values in the root's user space.
struct Region {
    x: String,
    y: String,
    width: String,
    height: String,
}

impl Region {
    /// The view box and its larger side more on every side, so that nothing
    /// the viewport shows beside the view box is cut off. In percent of the
    /// viewport where the root has no `viewBox`: its user space is then the
    /// viewport. Not the drawing's own bounding box, the default: one straight
    /// line has none, and would not be drawn.
    fn of(attributes: &str) -> Result<Self, &'static str> {
        let Some(view_box) = attribute(attributes, "viewBox") else {
            return Ok(Self {
                x: "-100%".to_owned(),
                y: "-100%".to_owned(),
                width: "300%".to_owned(),
                height: "300%".to_owned(),
            });
        };
        let numbers: Option<Vec<f64>> = view_box
            .split(|c: char| c.is_ascii_whitespace() || c == ',')
            .filter(|number| !number.is_empty())
            .map(|number| number.parse().ok().filter(|n: &f64| n.is_finite()))
            .collect();
        match numbers.as_deref() {
            Some(&[x, y, width, height]) if width > 0.0 && height > 0.0 => {
                let margin = width.max(height);
                Ok(Self {
                    x: (x - margin).to_string(),
                    y: (y - margin).to_string(),
                    width: (margin + width + margin).to_string(),
                    height: (margin + height + margin).to_string(),
                })
            }
            _ => Err("the viewBox is not four numbers with a positive width and height"),
        }
    }
}

/// The value of the attribute `name` in a tag's text after its name.
fn attribute<'a>(mut attributes: &'a str, name: &str) -> Option<&'a str> {
    loop {
        let (found, rest) = attributes.split_once('=')?;
        let rest = rest.trim_start();
        let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let (value, rest) = rest.strip_prefix(quote)?.split_once(quote)?;
        if found.trim() == name {
            return Some(value);
        }
        attributes = rest;
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn svg(text: impl Into<String>) -> IconData {
        IconData::Svg(text.into().into_bytes().into())
    }

    /// The greys of core C14's ruling: the icon's #232629 and #95979a, the
    /// red #d42235 and plain red.
    #[test]
    fn gray_is_qt_s() {
        for (rgb, gray_value) in [
            ([0x23, 0x26, 0x29], 37),
            ([0x95, 0x97, 0x9a], 150),
            ([0xd4, 0x22, 0x35], 98),
            ([0xff, 0x00, 0x00], 87),
            ([0xfc, 0xfc, 0xfc], 252),
            ([0xff, 0xff, 0xff], 255),
        ] {
            let [r, g, b] = rgb;
            let color = Color::from_srgb8(r, g, b, 0xff).with_alpha(0.3);
            let got = gray(color);
            assert_eq!(got.to_srgb8()[..3], [gray_value; 3], "{rgb:?}");
            assert_eq!(got.a, color.a, "the alpha is kept");
            assert_eq!(gray(got), got, "the grey of a grey is itself");
        }
    }

    #[test]
    fn a_raster_is_gray_pixel_by_pixel() {
        let icon = IconData::rgba(2, 1, vec![0xd4, 0x22, 0x35, 0x80, 1, 2, 3, 0]).unwrap();
        let gray = gray_icon(&icon).unwrap();
        assert_eq!(
            gray,
            IconData::rgba(2, 1, vec![98, 98, 98, 0x80, 1, 1, 1, 0]).unwrap()
        );
    }

    #[test]
    fn an_svg_it_cannot_read_is_an_error() {
        for text in [
            "",
            "not svg",
            "<html></html>",
            "<notsvg></notsvg>",
            "<svg>",
            "<svg><g></g>",
            "<svg viewBox='0 0 16'></svg>",
            "<svg viewBox='0 0 0 16'></svg>",
            "<svg viewBox='0 0 a 16'></svg>",
        ] {
            let err = gray_icon(&svg(text)).expect_err(text);
            assert_eq!(err.kind(), crate::ErrorKind::Platform, "{text}");
            assert!(err.to_string().starts_with("svg-gray"), "{err}");
        }
        assert!(gray_icon(&IconData::Svg(b"<svg>\xff</svg>".into())).is_err());
    }

    #[test]
    fn what_stands_around_the_root_is_kept() {
        let before = "\u{feff}<?xml version='1.0'?><!-- <svg> don't -->\
            <!DOCTYPE svg [<!-- it's > --><!ENTITY a \"]>\">]>\n<s:svg \
            xmlns:s='http://www.w3.org/2000/svg' id='a>b'>";
        let after = "</s:svg >\n<!-- </svg> -->\n";
        let IconData::Svg(bytes) =
            gray_icon(&svg(format!("{before}<s:path d='M0 0'/>{after}"))).unwrap()
        else {
            panic!("an SVG stays one");
        };
        let text = std::str::from_utf8(&bytes).unwrap();
        let inner = text
            .strip_prefix(before)
            .and_then(|t| t.strip_suffix(after))
            .expect("the document around the content");
        assert!(inner.starts_with("<s:filter "), "{inner}");
        assert!(inner.ends_with("><s:path d='M0 0'/></s:g>"), "{inner}");
    }

    #[test]
    fn an_empty_root_stays_as_it_is() {
        let empty = svg("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1 1'/>");
        assert_eq!(gray_icon(&empty).unwrap(), empty);
    }

    #[test]
    fn a_second_gray_takes_another_id() {
        let icon = svg("<svg xmlns='http://www.w3.org/2000/svg'><path d='M0 0'/></svg>");
        let twice = gray_icon(&gray_icon(&icon).unwrap()).unwrap();
        let text = String::from_utf8(twice.bytes().to_vec()).unwrap();
        for id in ["native-theme-gray-0", "native-theme-gray-1"] {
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

        /// The sizes compared, in pixels.
        const SIZES: [u32; 4] = [16, 22, 33, 64];

        /// `gray_icon` of the drawing against the grey of the drawing, pixel
        /// by pixel: the same alpha, the colour exact where the pixel is
        /// opaque and within one step of what is seen where it is not (its
        /// straight colour is then rounded by 255 / alpha).
        ///
        /// The drawing compared with is the same group behind a filter that
        /// changes nothing. resvg draws a filtered group, as one with an
        /// opacity, in a picture of its own, where an edge that falls on a
        /// quarter of a pixel can be rounded to the other side: the plain
        /// drawing then covers a pixel of that edge by a quarter more or less.
        fn assert_gray(name: &str, icon: &IconData) -> crate::Result<()> {
            let gray = gray_icon(icon)?;
            let matrix = format!("{GRAY_ROW} {GRAY_ROW} {GRAY_ROW}");
            let text = String::from_utf8_lossy(gray.bytes());
            assert!(text.contains(&matrix), "{name}");
            let unchanged = svg(text.replace(&matrix, "1 0 0 0 0 0 1 0 0 0 0 0 1 0 0"));
            for size in SIZES {
                let original = pixels(&unchanged, size);
                assert!(original.iter().any(|p| p[3] > 0), "{name} draws nothing");
                for (i, (&[r, g, b, a], drawn)) in
                    original.iter().zip(pixels(&gray, size)).enumerate()
                {
                    let expected = gray8([r, g, b]);
                    let at = format!(
                        "{name} at {size}, pixel {i}: {:?} drawn, {drawn:?} in grey, \
                         {expected} expected",
                        [r, g, b, a]
                    );
                    assert_eq!(drawn[3], a, "{at}");
                    for value in &drawn[..3] {
                        let off = (share(*value, a) - share(expected, a)).abs();
                        assert!(off <= 1.0, "{at}");
                        assert!(a < u8::MAX || *value == expected, "{at}");
                    }
                }
            }
            Ok(())
        }

        /// Every bundled icon, in Breeze's blue and in a red. Of all their
        /// pixels fewer than one in a hundred are covered otherwise than in
        /// the plain drawing.
        #[test]
        fn a_bundled_icon_is_the_gray_of_itself() -> crate::Result<()> {
            let icons = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("icons");
            let (mut drawn, mut covered_otherwise) = (0, 0);
            for set in ["lucide", "material"] {
                for entry in std::fs::read_dir(icons.join(set)).unwrap() {
                    let path = entry.unwrap().path();
                    let bytes = std::fs::read(&path).unwrap();
                    for color in [
                        Color::from_srgb8(0x3d, 0xae, 0xe9, 0xff),
                        Color::from_srgb8(0xd4, 0x22, 0x35, 0xff),
                    ] {
                        let colored = crate::icons::colorize_monochrome_svg(&bytes, color);
                        let icon = IconData::Svg(colored.into());
                        assert_gray(&path.display().to_string(), &icon)?;
                        let gray = gray_icon(&icon).unwrap();
                        for size in SIZES {
                            for (plain, gray) in pixels(&icon, size).iter().zip(pixels(&gray, size))
                            {
                                drawn += usize::from(plain[3] > 0);
                                covered_otherwise += usize::from(plain[3] != gray[3]);
                            }
                        }
                    }
                }
            }
            assert!(
                covered_otherwise < drawn / 100,
                "{covered_otherwise} of {drawn}"
            );
            Ok(())
        }

        const COLORS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48">
  <defs>
    <linearGradient id="a" x1="4" y1="4" x2="44" y2="44" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="#3daee9"/><stop offset=".5" stop-color="#f67400" stop-opacity=".4"/>
      <stop offset="1" stop-color="#da4453"/>
    </linearGradient>
    <radialGradient id="b"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="#27ae60" stop-opacity="0"/></radialGradient>
    <style>.c { color: #9b59b6 }</style>
  </defs>
  <rect x="4" y="4" width="40" height="40" rx="6" fill="url(#a)"/>
  <circle cx="30" cy="18" r="14" fill="url(#b)"/>
  <path class="c" d="M8 40 40 8" stroke="currentColor" stroke-width="3" opacity=".5"/>
  <g opacity=".6"><path d="M10 10h12v12H10z" fill="#ff0"/><path d="M16 16h12v12H16z" fill="#00f"/></g>
</svg>"##;

        #[test]
        fn gradients_and_half_transparent_parts_are_gray() -> crate::Result<()> {
            assert_gray("colours", &svg(COLORS))
        }

        /// A straight line's bounding box has no area, so a filter region by
        /// the box would draw nothing.
        #[test]
        fn one_straight_line_is_gray() -> crate::Result<()> {
            for d in ["M2 8h12", "M8 2v12"] {
                assert_gray(
                    d,
                    &svg(format!(
                        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'>\
                         <path d='{d}' stroke='#d42235'/></svg>"
                    )),
                )?;
            }
            Ok(())
        }

        /// Beside a view box that the viewport does not fill, at an offset
        /// origin, and with no view box at all.
        #[test]
        fn nothing_the_viewport_shows_is_cut_off() -> crate::Result<()> {
            for root in [
                "width='32' height='16' viewBox='0 0 16 16'",
                "viewBox='-2 -10 10 25'",
                "viewBox='0,-960,960,960'",
                "width='20' height='10'",
            ] {
                let icon = svg(format!(
                    "<svg xmlns='http://www.w3.org/2000/svg' {root}>\
                     <path d='M-999 -999h2999v2999h-2999z' fill='#3daee9'/></svg>"
                ));
                assert_gray(root, &icon)?;
                let gray = gray_icon(&icon)?;
                for size in SIZES {
                    let drawn = |icon: &IconData| -> Vec<bool> {
                        pixels(icon, size).iter().map(|p| p[3] > 0).collect()
                    };
                    assert!(drawn(&gray) == drawn(&icon), "{root} at {size}");
                }
            }
            Ok(())
        }
    }
}
