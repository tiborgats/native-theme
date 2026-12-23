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
///   one within one 8-bit step of it as seen.
///
/// # Errors
///
/// [`crate::Error::ReaderFailed`] with reader `"svg-gray"` where an SVG
/// cannot be read or would not come out as its grey:
///
/// - it is not UTF-8, or its root element is not an `<svg>` that is closed at
///   the end of the document;
/// - its `viewBox` is not four numbers with a positive width and height, or
///   it has one and its `width` and `height` are in units whose ratio the
///   file does not tell (`width="32" height="100%"`);
/// - it has no `viewBox`, and its `width` or `height` is absent or in percent:
///   the file does not tell its size;
/// - its root has a `filter` of its own, as an attribute, in its `style` or
///   by a style sheet;
/// - a rule of a style sheet in it could select the group: one with `*`, the
///   element `a`, or an attribute or a pseudo-class alone (`[x]`,
///   `:first-child`) anywhere in its selector;
/// - a rule could select the root's children as such (`svg > path`, and
///   `.c > path` where the root has a class or an id), which they are no
///   longer inside the group;
/// - a style sheet in it holds an entity reference other than `&gt;`;
/// - it takes a style sheet from another file (`@import`,
///   `<?xml-stylesheet?>`).
///
/// Where `width` and `height` are both in percent or absent beside a
/// `viewBox`, the viewport is the renderer's own: what it shows more than the
/// view box's larger side beside the view box is cut off.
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

/// The document with its root's content in one group behind the grey's
/// filter ([`filtered_svg`]).
fn gray_svg(svg: &str) -> Result<String, &'static str> {
    filtered_svg(svg, "gray", |prefix| {
        format!(
            "<{prefix}feColorMatrix type=\"matrix\" \
             values=\"{GRAY_ROW} {GRAY_ROW} {GRAY_ROW} {ALPHA_ROW}\"/>"
        )
    })
}

/// The document with its root's content in one group behind a filter of the
/// primitives `primitives` writes for the document's namespace prefix, in
/// sRGB, its id `native-theme-{name}-` and the first number no other text of
/// the document holds after it; what is wrong with it otherwise. The group is
/// an `<a>` without a link, a container as `<g>` is (usvg 0.50.0
/// `parser/svgtree/parse.rs` `parse_xml_node` reads it as one), which a style
/// sheet's rule for `g` does not select.
pub(super) fn filtered_svg(
    svg: &str,
    name: &str,
    primitives: impl FnOnce(&str) -> String,
) -> Result<String, &'static str> {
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
    check_styles(svg, attributes)?;
    let id = (0..=u32::MAX)
        .map(|n| format!("native-theme-{name}-{n}"))
        .find(|id| !svg.contains(id.as_str()))
        .ok_or("no id is free for the filter")?;
    let primitives = primitives(prefix);
    Ok(format!(
        "{before}<{prefix}filter id=\"{id}\" filterUnits=\"userSpaceOnUse\" \
         x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" \
         color-interpolation-filters=\"sRGB\">{primitives}</{prefix}filter>\
         <{prefix}a style=\"filter:url(#{id})\">{text}</{prefix}a>{after}"
    ))
}

/// What is wrong where the root has a filter, which would run on the grey, or
/// a style sheet in the document `svg` could reach the filtered group. It
/// reads the text, not the document, and refuses what it cannot tell: a
/// sheet in a comment counts too.
fn check_styles(svg: &str, root: &str) -> Result<(), &'static str> {
    if attribute(root, "filter").is_some_and(|value| value.trim() != "none")
        || attribute(root, "style").is_some_and(states_filter)
    {
        return Err(ROOT_FILTER);
    }
    if svg.contains("<?xml-stylesheet") {
        return Err(OTHER_SHEET);
    }
    let root_is_named = ["class", "id"]
        .iter()
        .any(|name| attribute(root, name).is_some());
    let mut rest = svg;
    while let Some((_, tag)) = rest.split_once('<') {
        rest = tag;
        let name = tag
            .split(|c: char| c.is_ascii_whitespace() || matches!(c, '>' | '/'))
            .next()
            .filter(|name| name.rsplit(':').next() == Some("style"));
        let Some(name) = name else { continue };
        let sheet = after_declaration(tag).ok_or("a <style> is not closed")?;
        if tag
            .strip_suffix(sheet)
            .is_some_and(|opening| opening.ends_with("/>"))
        {
            continue;
        }
        let (sheet, _) = sheet
            .split_once(&format!("</{name}"))
            .ok_or("a <style> is not closed")?;
        check_sheet(sheet, root_is_named)?;
    }
    Ok(())
}

const ROOT_FILTER: &str = "the root element has a filter of its own";
const OTHER_SHEET: &str = "it takes a style sheet from another file";

/// [`check_styles`] for one sheet; `root_is_named` where the root has a class
/// or an id.
fn check_sheet(sheet: &str, root_is_named: bool) -> Result<(), &'static str> {
    let mut text = String::new();
    let mut rest = sheet;
    while let Some((kept, comment)) = rest.split_once("/*") {
        text.push_str(kept);
        text.push(' ');
        // A comment that is not closed runs to the sheet's end.
        rest = comment.split_once("*/").map_or("", |(_, rest)| rest);
    }
    text.push_str(rest);
    let text = text
        .replace("<![CDATA[", " ")
        .replace("]]>", " ")
        .replace("&gt;", ">");
    if text.contains('&') {
        return Err("a style sheet holds an entity reference");
    }
    if text.to_ascii_lowercase().contains("@import") {
        return Err(OTHER_SHEET);
    }
    let may_be_the_root = |compound: &str| {
        compound.starts_with("svg") || (root_is_named && compound.starts_with(['.', '#']))
    };
    let mut selectors = Vec::new();
    for part in text.split_inclusive(['{', '}', ';']) {
        if let Some(selector) = part.strip_suffix('{') {
            selectors = compound_selectors(selector);
            if selector.trim_start().starts_with('@') {
                continue;
            }
            // A nested rule may start with the combinator: its parent is not told.
            let mut parent = None;
            for compound in &selectors {
                if compound == CHILD {
                    if parent.is_none_or(may_be_the_root) {
                        return Err("a style sheet's rule could select a child of the root");
                    }
                } else if !spares_the_group(compound) {
                    return Err("a style sheet's rule could select the filtered group");
                }
                parent = Some(compound.as_str());
            }
        } else if states_filter(part.trim_end_matches(['}', ';']))
            && selectors.iter().any(|compound| may_be_the_root(compound))
        {
            return Err(ROOT_FILTER);
        }
    }
    Ok(())
}

/// The child combinator.
const CHILD: &str = ">";

/// The compound selectors of a rule's selectors, without what stands in their
/// brackets, and each [`CHILD`] between them.
fn compound_selectors(selectors: &str) -> Vec<String> {
    let mut depth = 0_usize;
    let mut outline = String::new();
    for c in selectors.chars() {
        if matches!(c, ')' | ']') {
            depth = depth.saturating_sub(1);
        } else if depth == 0 {
            outline.push(c);
        }
        if matches!(c, '(' | '[') {
            depth = depth.saturating_add(1);
        }
    }
    outline
        .replace(CHILD, " > ")
        .split(|c: char| c.is_ascii_whitespace() || matches!(c, ',' | '+' | '~'))
        .filter(|compound| !compound.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Whether a compound selector cannot select an `<a>` that has neither a
/// class nor an id: it starts with one, or names another element.
fn spares_the_group(compound: &str) -> bool {
    if compound.starts_with(['.', '#']) {
        return true;
    }
    let element = compound.split(['.', '#', ':', '[']).next();
    element.is_some_and(|name| {
        name.starts_with(|c: char| c.is_ascii_alphabetic())
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            && !name.eq_ignore_ascii_case("a")
    })
}

/// Whether CSS declarations state a filter other than `none`.
fn states_filter(declarations: &str) -> bool {
    declarations.split(';').any(|declaration| {
        declaration.split_once(':').is_some_and(|(name, value)| {
            name.trim().to_ascii_lowercase().ends_with("filter") && value.trim() != "none"
        })
    })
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
    /// The view box and more on every side, so that nothing the viewport shows
    /// beside the view box is cut off: all the room a viewport of the root's
    /// `width` and `height` has beside it, and at least the view box's larger
    /// side, which is all there is where the file does not tell the
    /// viewport's shape. In percent of the viewport where the root has no
    /// `viewBox` but a `width` and a `height`: its user space is then the
    /// viewport. With neither, percentages would be of a size the renderer
    /// makes up (usvg 0.50.0 `parser/converter.rs` `resolve_svg_size`: 100 x
    /// 100). Not the drawing's own bounding box, the default: one straight
    /// line has none, and would not be drawn.
    fn of(attributes: &str) -> Result<Self, &'static str> {
        let size = |name| attribute(attributes, name).and_then(Length::parse);
        let (root_width, root_height) = (size("width"), size("height"));
        let relative = |length: &Option<Length>| {
            length
                .as_ref()
                .is_none_or(|length| length.unit == LengthUnit::Percent)
        };
        let Some(view_box) = attribute(attributes, "viewBox") else {
            if relative(&root_width) || relative(&root_height) {
                return Err("it has no viewBox, and its width and height do not tell its size");
            }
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
                let side = width.max(height);
                let margin = match (root_width, root_height) {
                    (Some(w), Some(h)) if w.unit != h.unit => {
                        return Err("its width and height are in units that do not compare");
                    }
                    (Some(w), Some(h)) if w.unit != LengthUnit::Percent => {
                        let scale = (w.number / width).min(h.number / height);
                        side.max(w.number / scale - width)
                            .max(h.number / scale - height)
                    }
                    // One alone is laid in the view box's proportions.
                    _ => side,
                };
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

/// A positive length of the root's `width` or `height`.
struct Length {
    number: f64,
    unit: LengthUnit,
}

/// What a [`Length`] counts in; an absolute one is held in `px`.
#[derive(PartialEq)]
enum LengthUnit {
    Px,
    Em,
    Ex,
    Percent,
}

impl Length {
    /// `None` for what is no positive length (`auto`), which a renderer takes
    /// as an absent one.
    fn parse(text: &str) -> Option<Self> {
        // CSS Values and Units Level 4, "Absolute lengths": 1in is 96px,
        // 2.54cm, 25.4mm, 72pt and 6pc.
        let (number, unit, per_unit) = [
            ("%", LengthUnit::Percent, 1.0),
            ("em", LengthUnit::Em, 1.0),
            ("ex", LengthUnit::Ex, 1.0),
            ("px", LengthUnit::Px, 1.0),
            ("in", LengthUnit::Px, 96.0),
            ("cm", LengthUnit::Px, 96.0 / 2.54),
            ("mm", LengthUnit::Px, 96.0 / 25.4),
            ("pt", LengthUnit::Px, 96.0 / 72.0),
            ("pc", LengthUnit::Px, 96.0 / 6.0),
            ("", LengthUnit::Px, 1.0),
        ]
        .into_iter()
        .find_map(|(name, unit, px)| Some((text.trim().strip_suffix(name)?, unit, px)))?;
        let number = number.parse::<f64>().ok()? * per_unit;
        (number.is_finite() && number > 0.0).then_some(Self { number, unit })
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
            "<svg viewBox='0 0 16 16'><style>.c{}</svg>",
        ] {
            let err = gray_icon(&svg(text)).expect_err(text);
            assert_eq!(err.kind(), crate::ErrorKind::Platform, "{text}");
            assert!(err.to_string().starts_with("svg-gray"), "{err}");
        }
        assert!(gray_icon(&IconData::Svg(b"<svg>\xff</svg>".into())).is_err());
    }

    /// The message of the error `gray_icon` gives for a root with these
    /// attributes and this content; `None` where it gives the grey.
    fn refused(root: &str, content: &str) -> Option<String> {
        let icon = svg(format!(
            "<svg xmlns='http://www.w3.org/2000/svg' {root}>{content}<path d='M0 0h512v512H0z'/></svg>"
        ));
        gray_icon(&icon).err().map(|error| error.to_string())
    }

    /// A renderer sizes such a picture by its content, so no region in the
    /// file is sure to hold it.
    #[test]
    fn an_svg_that_does_not_tell_its_size_is_an_error() {
        for root in [
            "",
            "width='100%'",
            "width='100%' height='100%'",
            "width='512'",
            "height='512'",
            "width='512' height='100%'",
            "width='auto' height='512'",
        ] {
            let error = refused(root, "").expect(root);
            assert!(error.contains("do not tell its size"), "{root}: {error}");
        }
        for root in [
            "width='32' height='100%' viewBox='0 0 16 16'",
            "width='32' height='1em' viewBox='0 0 16 16'",
        ] {
            let error = refused(root, "").expect(root);
            assert!(error.contains("do not compare"), "{root}: {error}");
        }
        for root in [
            "width='20' height='10px'",
            "width='1em' height='1em' viewBox='0 0 16 16'",
            "width='100%' height='100%' viewBox='0 0 16 16'",
            "width='5cm' height='50mm' viewBox='0 0 16 16'",
            "width='32' viewBox='0 0 16 16'",
        ] {
            assert_eq!(refused(root, ""), None, "{root}");
        }
    }

    #[test]
    fn a_root_with_a_filter_is_an_error() {
        let view_box = "viewBox='0 0 512 512'";
        for (root, content) in [
            ("filter='url(#f)'", ""),
            ("style='opacity:1; filter: url(#f)'", ""),
            ("", "<style>svg { fill: red; filter: url(#f) }</style>"),
            ("class='r'", "<style>.r { filter: url(#f) }</style>"),
            ("id='r'", "<style>#r{filter:url(#f)}</style>"),
        ] {
            let error = refused(&format!("{view_box} {root}"), content).expect(content);
            assert!(error.contains("filter of its own"), "{root}: {error}");
        }
        for (root, content) in [
            ("filter='none' style='filter:none'", ""),
            ("", "<style>.r { filter: url(#f) }</style>"),
            (
                "id='r'",
                "<style>.c { color-interpolation-filters: sRGB }</style>",
            ),
        ] {
            assert_eq!(refused(&format!("{view_box} {root}"), content), None);
        }
    }

    /// `svg > path` selects no path inside the group: the icon would lose that
    /// rule's colour in silence.
    #[test]
    fn a_rule_for_the_root_s_children_is_an_error() {
        let view_box = "viewBox='0 0 512 512'";
        let sheet = |rule: &str| format!("<style>{rule} {{ fill: red }}</style>");
        for (root, rule) in [
            ("", "svg > path"),
            ("", "svg>path"),
            ("", "g, svg &gt; .c"),
            ("", "svg[x='>'] > g > path"),
            ("", "> path"),
            ("class='c'", ".c > path"),
            ("id='r'", "#r > path"),
        ] {
            let error = refused(&format!("{view_box} {root}"), &sheet(rule)).expect(rule);
            assert!(error.contains("child of the root"), "{rule}: {error}");
        }
        let error = refused(view_box, &sheet("svg &#62; path")).expect("a reference");
        assert!(error.contains("entity reference"), "{error}");
        for (root, rule) in [
            ("", "svg path"),
            ("", ".c > path"),
            ("class='c'", "g > path"),
            ("", "svg, g > path"),
        ] {
            let root = format!("{view_box} {root}");
            assert_eq!(refused(&root, &sheet(rule)), None, "{rule}");
        }
    }

    #[test]
    fn a_style_sheet_that_could_reach_the_group_is_an_error() {
        let view_box = "viewBox='0 0 512 512'";
        for rule in [
            "* { opacity: .5 }",
            "a { fill: red }",
            "path, a:hover { fill: red }",
            "svg > * { opacity: .5 !important }",
            ":first-child { fill: red }",
            "[style] { fill: red }",
            "[x='a b'] { fill: red }",
            "a path { fill: red }",
            "/* path */ */**/{ fill: red }",
            "@media screen { * { fill: red } }",
            "<![CDATA[ * { fill: red } ]]>",
            "@import 'other.css';",
        ] {
            for element in ["style", "style type='text/css'", "s:style"] {
                let close = element.split(' ').next().unwrap();
                let sheet = format!("<{element}>.c{{ fill: red }} {rule}</{close}>");
                assert!(refused(view_box, &sheet).is_some(), "{sheet}");
            }
        }
        for rule in [
            ".ColorScheme-Text { color: #232629; }",
            "g, path:hover, #a > rect, .b::after { opacity: .5 }",
            "path[d='a *'] { fill: red } /* * {} */",
            "@font-face { font-family: 'a' } @media print { g { fill: red } }",
            "<![CDATA[ svg { fill: red } ]]>",
            "",
        ] {
            let sheet = format!("<style/><style>{rule}</style>");
            assert_eq!(refused(view_box, &sheet), None, "{sheet}");
        }
        let linked = "<?xml-stylesheet href='other.css'?><svg viewBox='0 0 1 1'><g/></svg>";
        assert!(gray_icon(&svg(linked)).is_err());
    }

    #[test]
    fn what_stands_around_the_root_is_kept() {
        let before = "\u{feff}<?xml version='1.0'?><!-- <svg> don't -->\
            <!DOCTYPE svg [<!-- it's > --><!ENTITY a \"]>\">]>\n<s:svg \
            xmlns:s='http://www.w3.org/2000/svg' viewBox='0 0 1 1' id='a>b'>";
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
        assert!(inner.ends_with("><s:path d='M0 0'/></s:a>"), "{inner}");
    }

    #[test]
    fn an_empty_root_stays_as_it_is() {
        let empty = svg("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1 1'/>");
        assert_eq!(gray_icon(&empty).unwrap(), empty);
    }

    #[test]
    fn a_second_gray_takes_another_id() {
        let icon =
            svg("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1 1'><path d='M0 0'/></svg>");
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

        /// A rule for `g` reaches the icon's own groups, once, and not the
        /// group `gray_icon` adds.
        #[test]
        fn a_style_sheet_s_groups_are_the_icon_s_own() -> crate::Result<()> {
            let icon = svg(
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'>\
                 <style>g { fill: #d42235; opacity: .5; filter: none }</style>\
                 <path d='M0 0h8v16H0z' fill='#3daee9'/><path d='M8 0h4v16H8z'/>\
                 <g><path d='M12 0h4v16h-4z'/></g></svg>",
            );
            assert_gray("a rule for g", &icon)?;
            let drawn = pixels(&gray_icon(&icon)?, 16);
            let half = u8::MAX.div_ceil(2);
            assert_eq!(drawn[0], [144, 144, 144, u8::MAX]);
            assert_eq!(drawn[9], [0, 0, 0, u8::MAX]);
            assert!(drawn[14][3].abs_diff(half) <= 1, "{:?}", drawn[14]);
            Ok(())
        }

        /// Beside a view box that the viewport does not fill, however wide it
        /// is, at an offset origin, and with no view box at all.
        #[test]
        fn nothing_the_viewport_shows_is_cut_off() -> crate::Result<()> {
            for root in [
                "width='32' height='16' viewBox='0 0 16 16'",
                "width='160' height='16' viewBox='0 0 16 16' preserveAspectRatio='xMinYMin'",
                "width='1in' height='640' viewBox='0 0 16 16' preserveAspectRatio='xMaxYMax'",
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
