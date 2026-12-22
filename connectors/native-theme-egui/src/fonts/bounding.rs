//! The width KDE's Qt gives a text, `QFontMetrics::boundingRect(text).width()`, computed from the
//! face epaint draws it in (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K251; measured on
//! Qt 6.12.1 against 21 600 strings, the rule's description in
//! `scratch-keep/todo_v0.8.3_correct-values/kde-measure/text-bounding-width/RESULT.md`). The
//! text is shaped here, by epaint's own shaper; the rule is the core's,
//! `native_theme::fonts::qt_bounding_width`.

use egui::FontDefinitions;
use native_theme::fonts::{ShapedGlyph, qt_bounding_width};

/// The width of `text` in `font` as Qt's `QFontMetrics::boundingRect` gives it, in whole
/// pixels (K251): the text shaped by epaint's own shaper in the face that heads `font`'s
/// family, at the variation coordinates epaint draws that face at (`FontTweak::coords`), and
/// measured by the core's `native_theme::fonts::qt_bounding_width` at the pixel size Qt takes
/// for it, `font.size` rounded to a whole pixel: each glyph with an advance counts with its
/// outline's control box widened to whole pixels, each after the first starting at its pen
/// rounded up to a whole pixel, the pens kept in 1/64 px from the font-unit advances and
/// kerning. Not its ink and not its advance: up to a few pixels off either. A varied face is
/// measured at its coordinates, as Qt measures the outline it loaded, which was not measured
/// on a varied face (the core's documentation says what follows Qt's source there).
///
/// `None` where the rule was not measured or cannot be followed: no face heads the family, the
/// face does not parse or has no `glyf` outlines, a character the face lacks (drawn in a
/// fallback face, which Qt lays as a text item of its own), a size that is not a positive
/// number of pixels, or a glyph without metrics.
pub fn bounding_width(defs: &FontDefinitions, font: &egui::FontId, text: &str) -> Option<f32> {
    let name = defs.families.get(&font.family)?.first()?;
    let data = defs.font_data.get(name)?;
    let face = harfrust::Font::new(harfrust::font::Blob::from(data.font.clone()), data.index)?;
    let coords = data.tweak.coords.as_ref();
    // the instance epaint shapes with where the face's tweak sets coordinates
    // (`epaint-0.38.0/src/text/text_layout.rs`, `shape_text`)
    let instance = (!coords.is_empty()).then(|| face.instance_builder().variations(coords).build());
    let shaped = instance.as_ref().unwrap_or(&face);

    let mut buffer = harfrust::Buffer::new();
    buffer.push_str(text);
    buffer.guess_segment_properties();
    let shaper = harfrust::ShaperFont::new(shaped);
    harfrust::shape(&shaper, &mut buffer, harfrust::ShapeOptions::new()).ok()?;

    let glyphs = buffer
        .glyph_infos()
        .iter()
        .zip(buffer.glyph_positions())
        .map(|(info, position)| {
            Some(ShapedGlyph {
                glyph_id: u16::try_from(info.glyph_id).ok()?,
                x_advance: position.x_advance,
                x_offset: position.x_offset,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let variations: Vec<([u8; 4], f32)> = coords
        .iter()
        .map(|(tag, value)| (tag.to_be_bytes(), *value))
        .collect();
    let width = qt_bounding_width(data.bytes(), data.index, &variations, font.size, glyphs)?;
    // a text's width in pixels lies far inside f32's exact integers
    Some(width as f32)
}

#[cfg(all(test, feature = "system-fonts"))]
mod tests {
    use super::*;

    /// K251's check: kde-breeze's body face from the system, where it is Noto Sans Regular as
    /// on the measured desktop, gives K250's six texts at 10 pt (13 px) the widths Qt 6.12.1
    /// gave them, "Echo" the worked example's 29 where its advance is 29.34. Another face was
    /// not measured: the widths are printed, not asserted.
    #[test]
    fn kde_s_texts_are_as_wide_as_qt_measures_them() -> Result<(), Box<dyn std::error::Error>> {
        use native_theme::{Preset, Theme, ThemeContext};
        use skrifa::MetadataProvider as _;
        use skrifa::string::StringId;

        let t = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let (defs, _) = crate::font_definitions(&t, &crate::font_plan_from_system(&t));
        let font = egui::FontId::proportional(crate::font_size(&t));
        let name = defs
            .families
            .get(&font.family)
            .and_then(|chain| chain.first())
            .ok_or("no body face")?;
        let data = defs.font_data.get(name).ok_or("no body face's data")?;
        let face = skrifa::FontRef::from_index(data.bytes(), data.index)?;
        let named = |id| {
            let strings = face.localized_strings(id);
            strings.english_or_first().map(|s| s.to_string())
        };
        let (family, style) = (
            named(StringId::FAMILY_NAME),
            named(StringId::SUBFAMILY_NAME),
        );
        let texts = [
            ("H", 8.0),
            ("Echo", 29.0),
            ("Wide item", 62.0),
            ("A longer item, number 12", 156.0),
            ("Wolf", 30.0),
            ("jiffy", 24.0),
        ];
        let measured = family.as_deref() == Some("Noto Sans")
            && style.as_deref() == Some("Regular")
            && face.axes().is_empty();
        for (text, qt) in texts {
            let width = bounding_width(&defs, &font, text);
            if measured {
                assert_eq!(width, Some(qt), "{text:?} at {}", font.size);
            } else {
                println!("{family:?} {style:?}: {text:?} {width:?}, Noto Sans {qt}");
            }
        }
        Ok(())
    }
}
