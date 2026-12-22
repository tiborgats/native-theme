//! The width KDE gives a text where it sizes a widget by "text + n": Qt's
//! `QFontMetrics::boundingRect(text).width()` (K251), which
//! [`native_theme::fonts::qt_bounding_width`] computes from the glyphs a
//! shaper laid out and the face they are drawn in. Here those are the line
//! cosmic-text shaped for iced's own paragraph, on iced's font system, and
//! the face's bytes cosmic-text shaped it with.

use std::any::Any;
use std::sync::PoisonError;

use iced_core::text;
use iced_widget::graphics::text::cosmic_text::harfrust;
use iced_widget::graphics::text::{self as graphics, cosmic_text};
use native_theme::fonts::{ShapedGlyph, qt_bounding_width, units_per_em};

/// The width K251 gives the text of `paragraph` drawn at the device-pixel
/// ratio `scale`, in whole logical pixels. `None`
/// where it cannot be read so, and the caller keeps the text's advance:
/// where the paragraph is not iced's own (`iced_graphics`'), whose shaped
/// line this reads, or is not one shaped line; where a glyph comes from
/// another face than the first's, runs right to left or carries a size of
/// its own; where the glyphs come from a face that is not of the asked
/// family (a fallback face, the whole text's included, as for a family
/// not installed); where a pair the face kerns or joins falls across the
/// break between two of the words cosmic-text shapes apart (after a
/// hyphen, before or after a space), as Qt shapes the whole line and keeps
/// it; where the line has no glyph; where the face's
/// bytes cannot be read; and where the core gives none
/// ([`qt_bounding_width`]: a face it cannot follow the rule in, a face with
/// variation axes among them, a glyph the face lacks, at a `scale` of 1 a
/// glyph FreeType's auto-hinter does not file under a Latin script, a size
/// or a width beyond what it holds) or a width beyond 65535 pixels.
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
    // Left to right, the words in their spans stand in visual order.
    let words: Vec<&[cosmic_text::ShapeGlyph]> = shaped
        .spans
        .iter()
        .flat_map(|span| span.words.iter())
        .map(|word| word.glyphs.as_slice())
        .filter(|glyphs| !glyphs.is_empty())
        .collect();
    let glyphs: Vec<&cosmic_text::ShapeGlyph> = words.iter().flat_map(|word| word.iter()).collect();
    let first = glyphs.first()?;
    let (id, weight) = (first.font_id, first.font_weight);
    if glyphs.iter().any(|glyph| {
        glyph.font_id != id || glyph.font_weight != weight || glyph.metrics_opt.is_some()
    }) {
        return None;
    }
    let mut system = graphics::font_system()
        .write()
        .unwrap_or_else(PoisonError::into_inner);
    let system = system.raw();
    // A face of the asked family, as cosmic-text picks one before it falls
    // back: a fallback face is not the face the text was asked in.
    let asked = line.attrs_list().defaults().family;
    let db = system.db();
    let info = db.face(id)?;
    let family = db.family_name(&asked);
    if !info.families.iter().any(|(name, _)| name == family) {
        return None;
    }
    let index = info.index;
    let font = system.get_font(id, weight)?;
    // cosmic-text shapes each word apart, so a pair the face kerns across
    // the break between two words (after a hyphen, before or after a space)
    // loses its kerning, which Qt, shaping the whole line, keeps.
    let text = line.text();
    let features: Vec<harfrust::Feature> = line
        .attrs_list()
        .defaults()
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
    for pair in words.windows(2) {
        let (Some(last), Some(next)) = (
            pair.first().and_then(|word| word.last()),
            pair.get(1).and_then(|word| word.first()),
        ) else {
            return None;
        };
        let before = text.get(last.start..last.end)?;
        let after = text.get(next.start..next.end)?;
        if kerned_across(&font, &features, before, after) {
            return None;
        }
    }
    let face = font.data();
    let upem = f32::from(units_per_em(face, index)?);
    // cosmic-text holds a shaper's position as a share of the em: in font
    // units it is that share times the units per em, rounded.
    let units = |em: f32| {
        let units = (em * upem).round();
        (units.is_finite() && units >= i32::MIN as f32 && units <= i32::MAX as f32)
            .then_some(units as i32)
    };
    let glyphs = glyphs
        .iter()
        .map(|glyph| {
            Some(ShapedGlyph {
                glyph_id: glyph.glyph_id,
                x_advance: units(glyph.x_advance)?,
                x_offset: units(glyph.x_offset)?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let size = buffer.metrics().font_size;
    let width = qt_bounding_width(face, index, size, scale, glyphs)?;
    u16::try_from(width).ok().map(f32::from)
}

/// Whether `font` shapes `before` and `after` together otherwise than each
/// alone, one after the other, with `features`: a pair it kerns, or joins.
fn kerned_across(
    font: &cosmic_text::Font,
    features: &[harfrust::Feature],
    before: &str,
    after: &str,
) -> bool {
    let apart = [before, after].map(|text| shape(font, features, text));
    let together = shape(font, features, &[before, after].concat());
    together.iter().ne(apart.iter().flatten())
}

/// The glyphs and their positions `font` shapes `text` into with
/// `features`, left to right, as cosmic-text shapes a word: a tab as a
/// space.
fn shape(
    font: &cosmic_text::Font,
    features: &[harfrust::Feature],
    text: &str,
) -> Vec<(u32, i32, i32, i32, i32)> {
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
            (
                info.glyph_id,
                at.x_advance,
                at.y_advance,
                at.x_offset,
                at.y_offset,
            )
        })
        .collect()
}
