//! The width KDE gives a text where it sizes a widget by "text + n": Qt's
//! `QFontMetrics::boundingRect(text).width()` (K251), which
//! [`native_theme::fonts::qt_bounding_width`] computes from the glyphs a
//! shaper laid out and the face they are drawn in. Here the face is the one
//! cosmic-text drew iced's own paragraph in, on iced's font system, and the
//! glyphs are its whole line shaped in that face by harfrust, cosmic-text's
//! shaper, as Qt shapes a line whole, where cosmic-text shapes each word
//! apart.

use std::any::Any;
use std::sync::PoisonError;

use iced_core::text;
use iced_widget::graphics::text::cosmic_text::harfrust;
use iced_widget::graphics::text::{self as graphics, cosmic_text};
use native_theme::fonts::{ShapedGlyph, qt_bounding_width};

/// The width K251 gives the text of `paragraph` drawn at the device-pixel
/// ratio `scale`, in whole logical pixels: its line shaped whole, so a pair
/// the face kerns or joins across a break cosmic-text shapes the words of
/// apart (a space, a hyphen, every break of UAX #14) is kerned as Qt kerns
/// it. `None` where it cannot be read so, and the caller keeps the text's
/// advance: where the paragraph is not iced's own (`iced_graphics`'), whose
/// shaped line this reads, or is not one shaped line; where a glyph comes
/// from another face than the first's, runs right to left or carries a
/// size of its own; where the glyphs come from a face that is not of the
/// asked family (a fallback face, the whole text's included, as for a
/// family not installed); where the line has no glyph, has spans of
/// attributes of their own or a letter spacing, or holds characters of
/// more than one script, which Qt shapes in runs of one script each, not
/// measured; where the face's bytes cannot be read; and where the core
/// gives none ([`qt_bounding_width`]: a face it cannot follow the rule in, a
/// face with variation axes among them, a glyph the face lacks, at a
/// `scale` of 1 a glyph FreeType's auto-hinter does not file under a Latin
/// script, a size or a width beyond what it holds) or a width beyond 65535
/// pixels.
pub(crate) fn text_width<P: text::Paragraph + 'static>(paragraph: &P, scale: f32) -> Option<f32> {
    let any: &dyn Any = paragraph;
    let paragraph = any.downcast_ref::<graphics::Paragraph>()?;
    let buffer = paragraph.buffer();
    let [line] = buffer.lines.as_slice() else {
        return None;
    };
    let shaped = line.shape_opt()?;
    if shaped.rtl || shaped.spans.iter().any(|span| span.level.is_rtl()) {
        return None;
    }
    let attrs = line.attrs_list();
    let defaults = attrs.defaults();
    if attrs.spans_iter().next().is_some() || defaults.letter_spacing_opt.is_some() {
        return None;
    }
    let glyphs: Vec<&cosmic_text::ShapeGlyph> = shaped
        .spans
        .iter()
        .flat_map(|span| span.words.iter())
        .flat_map(|word| word.glyphs.iter())
        .collect();
    let first = glyphs.first()?;
    let (id, weight) = (first.font_id, first.font_weight);
    if glyphs.iter().any(|glyph| {
        glyph.font_id != id || glyph.font_weight != weight || glyph.metrics_opt.is_some()
    }) {
        return None;
    }
    let text = line.text();
    if !of_one_script(text) {
        return None;
    }
    let mut system = graphics::font_system()
        .write()
        .unwrap_or_else(PoisonError::into_inner);
    let system = system.raw();
    // A face of the asked family, as cosmic-text picks one before it falls
    // back: a fallback face is not the face the text was asked in.
    let db = system.db();
    let info = db.face(id)?;
    let family = db.family_name(&defaults.family);
    if !info.families.iter().any(|(name, _)| name == family) {
        return None;
    }
    let index = info.index;
    let font = system.get_font(id, weight)?;
    let features: Vec<harfrust::Feature> = defaults
        .font_features
        .features
        .iter()
        .map(|feature| {
            harfrust::Feature::new(
                harfrust::Tag::new(feature.tag.as_bytes()),
                feature.value,
                0..usize::MAX,
            )
        })
        .collect();
    let glyphs = shape(&font, &features, text)?;
    let size = buffer.metrics().font_size;
    let width = qt_bounding_width(font.data(), index, size, scale, glyphs)?;
    u16::try_from(width).ok().map(f32::from)
}

/// Whether the characters of `text` that belong to a script, as harfrust
/// files them (not Common, Inherited or Unknown), belong to one.
fn of_one_script(text: &str) -> bool {
    let mut seen = None;
    for character in text.chars() {
        let mut buffer = harfrust::UnicodeBuffer::new();
        buffer.add(character, 0);
        buffer.guess_segment_properties();
        let script = buffer.script();
        if script == harfrust::script::UNKNOWN {
            continue;
        }
        if seen.is_some_and(|seen| seen != script) {
            return false;
        }
        seen = Some(script);
    }
    true
}

/// The glyphs `font` shapes the whole of `text` into with `features`, left
/// to right, in font units, as cosmic-text shapes a word: a tab as a space.
/// `None` for a glyph id beyond 16 bits.
fn shape(
    font: &cosmic_text::Font,
    features: &[harfrust::Feature],
    text: &str,
) -> Option<Vec<ShapedGlyph>> {
    let mut buffer = harfrust::UnicodeBuffer::new();
    buffer.set_direction(harfrust::Direction::LeftToRight);
    buffer.push_str(&text.replace('\t', " "));
    buffer.guess_segment_properties();
    let plan = harfrust::ShapePlan::new(
        font.shaper(),
        buffer.direction(),
        Some(buffer.script()),
        buffer.language().as_ref(),
        features,
    );
    let glyphs = font.shaper().shape_with_plan(&plan, buffer, features);
    glyphs
        .glyph_infos()
        .iter()
        .zip(glyphs.glyph_positions())
        .map(|(info, at)| {
            Some(ShapedGlyph {
                glyph_id: u16::try_from(info.glyph_id).ok()?,
                x_advance: at.x_advance,
                x_offset: at.x_offset,
            })
        })
        .collect()
}
