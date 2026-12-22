//! The width KDE's Qt gives a text, `QFontMetrics::boundingRect(text).width()`, computed from the
//! face epaint draws it in (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K251; measured on
//! Qt 6.12.1 against 21 600 strings, the rule's description in
//! `scratch-keep/todo_v0.8.3_correct-values/kde-measure/text-bounding-width/RESULT.md`). The
//! text is shaped here, by epaint's own shaper; the rule is the core's,
//! `native_theme::fonts::qt_bounding_width`.

use std::sync::{Arc, Mutex, PoisonError};

use egui::FontData;
use egui::FontDefinitions;
use native_theme::fonts::{ShapedGlyph, TextWidthFace};

/// A face's bytes as epaint shares them (`FontData::font`).
type Shared = Arc<dyn AsRef<[u8]> + Send + Sync>;

/// [`Shared`] bytes for a [`TextWidthFace`].
struct Bytes(Shared);

impl AsRef<[u8]> for Bytes {
    fn as_ref(&self) -> &[u8] {
        (*self.0).as_ref()
    }
}

/// A face kept for measuring, `None` where the core cannot measure in it.
type Kept = Option<Arc<TextWidthFace<Bytes>>>;

/// A face measured in: its bytes, its index and what was read of it.
struct Face {
    bytes: Shared,
    index: u32,
    kept: Kept,
}

impl Face {
    /// Whether anything but this holds the face's bytes: epaint, while the face is among its
    /// fonts.
    fn in_use(&self) -> bool {
        let own = if self.kept.is_some() { 2 } else { 1 };
        Arc::strong_count(&self.bytes) > own
    }
}

/// The faces measured in so far, each read once, so that the core prepares each once
/// (`TextWidthFace`): found by their bytes (the same allocation, which a kept face holds, so it
/// names no other face meanwhile) and index, and dropped once epaint holds their bytes no more,
/// its fonts changed.
static FACES: Mutex<Vec<Face>> = Mutex::new(Vec::new());

/// Drops the kept faces epaint holds no more ([`FACES`]): at the start of every pass the
/// connector's plugin runs, so that a face is not held after the fonts changed until a text is
/// measured again, which may never come.
pub(crate) fn release_dropped_faces() {
    let mut faces = FACES.lock().unwrap_or_else(PoisonError::into_inner);
    faces.retain(Face::in_use);
}

/// The face `data` holds, kept for measuring ([`FACES`]).
fn kept(data: &FontData) -> Kept {
    let mut faces = FACES.lock().unwrap_or_else(PoisonError::into_inner);
    faces.retain(Face::in_use);
    if let Some(face) = faces
        .iter()
        .find(|face| Arc::ptr_eq(&face.bytes, &data.font) && face.index == data.index)
    {
        return face.kept.clone();
    }
    let kept = TextWidthFace::new(Bytes(data.font.clone()), data.index).map(Arc::new);
    faces.push(Face {
        bytes: data.font.clone(),
        index: data.index,
        kept: kept.clone(),
    });
    kept
}

/// The width of `text` in `font` as Qt's `QFontMetrics::boundingRect` gives it, in whole
/// pixels (K251), where it is drawn at `scale` device pixels to a point (`pixels_per_point`):
/// the text shaped by epaint's own shaper in the face that heads `font`'s family, and measured
/// by the core's `native_theme::fonts::qt_bounding_width` at the pixel size Qt takes for it,
/// `font.size` rounded to a whole pixel: each glyph with an advance counts with its outline's
/// control box widened to whole pixels, each after the first starting at its pen rounded up to
/// a whole pixel, the pens kept in 1/64 px from the font-unit advances and kerning, the
/// outlines loaded as FreeType loads them at `scale` (the core's documentation says how). Not
/// its ink and not its advance: up to a few pixels off either. Each face is read for the rule
/// once and kept (`native_theme::fonts::TextWidthFace`) while epaint holds it.
///
/// The text is shaped as epaint shapes a text laid from a `FontId` alone
/// (`TextFormat::simple`): one run, at the start and the end of its text. A face with
/// variation axes gives `None` from the core, so its coordinates take no part.
///
/// `None` where the rule was not measured or cannot be followed: text of more than one script
/// (Common and Inherited characters, such as spaces, digits and marks, belong to any), or with a
/// right-to-left character or a bidi control (Qt lays each such part as a text item of its
/// own), no face heads the family, and every case the core's `qt_bounding_width` refuses: a
/// face that does not parse, has no `glyf` outlines or has variation axes, a character the face
/// lacks (drawn in a fallback face, which Qt lays as a text item of its own too), a size that
/// is not a positive number of pixels or a `scale` that is not a positive number, a glyph
/// without metrics, and at a `scale` of 1 a glyph FreeType's auto-hinter does not hint as
/// Latin.
pub fn bounding_width(
    defs: &FontDefinitions,
    font: &egui::FontId,
    text: &str,
    scale: f32,
) -> Option<f32> {
    if !one_run(text) {
        return None;
    }
    let name = defs.families.get(&font.family)?.first()?;
    let data = defs.font_data.get(name)?;
    let face = harfrust::Font::new(harfrust::font::Blob::from(data.font.clone()), data.index)?;

    let mut buffer = harfrust::Buffer::new();
    // epaint's flags for the one run of a text (`text_layout.rs`, `layout_section`)
    buffer.set_flags(harfrust::BufferFlags::BEGINNING_OF_TEXT | harfrust::BufferFlags::END_OF_TEXT);
    buffer.push_str(text);
    buffer.guess_segment_properties();
    let shaper = harfrust::ShaperFont::new(&face);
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
    let width = kept(data)?.qt_bounding_width(font.size, scale, glyphs)?;
    // a text's width in pixels lies far inside f32's exact integers
    Some(width as f32)
}

/// Whether `text` is one run as K251 measured it: of one script at most, Common and Inherited
/// characters aside, and with no right-to-left character (bidi class R or AL) and no bidi
/// control.
fn one_run(text: &str) -> bool {
    use harfrust::Script;
    use unicode_bidi::BidiClass;
    let mut script = None;
    for c in text.chars() {
        match unicode_bidi::bidi_class(c) {
            BidiClass::R
            | BidiClass::AL
            | BidiClass::LRE
            | BidiClass::LRO
            | BidiClass::RLE
            | BidiClass::RLO
            | BidiClass::PDF
            | BidiClass::LRI
            | BidiClass::RLI
            | BidiClass::FSI
            | BidiClass::PDI => return false,
            _ => {}
        }
        let own = harfrust::unicode::script(u32::from(c));
        if own == Script::COMMON || own == Script::INHERITED {
            continue;
        }
        match script {
            Some(first) if first != own => return false,
            _ => script = Some(own),
        }
    }
    true
}

#[cfg(test)]
mod runs {
    use super::*;

    /// Text K251 did not measure is refused before any face is read: more than one script, a
    /// right-to-left character, a bidi control. One script with spaces, digits and marks is
    /// measured.
    #[test]
    fn mixed_scripts_and_right_to_left_text_are_not_measured() {
        let defs = FontDefinitions::default();
        let font = egui::FontId::proportional(13.0);
        for text in [
            "Wolf Привет",
            "Wolf α",
            "שלום",
            "Wolf שלום",
            "مرحبا",
            "Wolf \u{200F}",
            "Wolf \u{2067}x\u{2069}",
            "؟",
        ] {
            assert_eq!(bounding_width(&defs, &font, text, 1.0), None, "{text:?}");
        }
        for text in ["Wolf", "Wolf 12, (x)", "Привет 12", "e\u{301}te", ""] {
            assert!(one_run(text), "{text:?}");
        }
        assert!(bounding_width(&defs, &font, "Wolf 12", 1.0).is_some());
    }

    /// Two texts measured in one face read it once: the second call is given the face the
    /// first kept. A face whose bytes epaint no longer holds is dropped.
    #[test]
    fn a_face_is_read_once_and_dropped_with_its_fonts() -> Result<(), &'static str> {
        let held = |data: &FontData| {
            let faces = FACES.lock().unwrap_or_else(PoisonError::into_inner);
            faces
                .iter()
                .any(|face| Arc::ptr_eq(&face.bytes, &data.font))
        };
        let data = {
            let defs = FontDefinitions::default();
            let font = egui::FontId::proportional(13.0);
            let name = defs
                .families
                .get(&font.family)
                .and_then(|chain| chain.first())
                .ok_or("no face")?;
            let data = defs.font_data.get(name).ok_or("no face's data")?;
            let first = kept(data).ok_or("the face is not measured in")?;
            assert!(bounding_width(&defs, &font, "Wolf", 1.0).is_some());
            assert!(bounding_width(&defs, &font, "Echo", 1.25).is_some());
            let again = kept(data).ok_or("the face is not measured in")?;
            assert!(Arc::ptr_eq(&first, &again), "read twice");
            FontData::from_blob(data.font.clone(), data.index)
        };
        assert!(held(&data));
        let bytes = Arc::downgrade(&data.font);
        let other = FontData::from_owned(data.bytes().to_vec());
        drop(data);
        let _ = kept(&other);
        assert!(bytes.upgrade().is_none(), "a face epaint dropped is kept");
        Ok(())
    }

    /// A face whose bytes nothing holds but the kept face is dropped at the start of the next
    /// pass the connector's plugin runs, though no text is measured again (review E minor 3).
    #[test]
    fn a_dropped_face_is_released_at_the_next_pass() -> Result<(), &'static str> {
        let defs = FontDefinitions::default();
        let name = defs
            .families
            .get(&egui::FontFamily::Proportional)
            .and_then(|chain| chain.first())
            .ok_or("no face")?;
        let own = defs.font_data.get(name).ok_or("no face's data")?;
        let data = FontData::from_owned(own.bytes().to_vec());
        let _ = kept(&data).ok_or("the face is not measured in")?;
        let bytes = Arc::downgrade(&data.font);
        drop(data);
        assert!(bytes.upgrade().is_some(), "kept until released");
        let ctx = egui::Context::default();
        ctx.add_plugin(crate::plugin::NativeThemePlugin::default());
        for _ in 0..2 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
            // no renderer takes the font atlas's texture here
            out.textures_delta.clear();
        }
        assert!(bytes.upgrade().is_none(), "a face epaint dropped is kept");
        Ok(())
    }
}

#[cfg(all(test, feature = "system-fonts"))]
mod tests {
    use super::*;

    /// K251's check: kde-breeze's body face from the system, where it is static Noto Sans
    /// Regular as on the measured desktop, gives K250's six texts at 10 pt (13 px) the widths
    /// Qt 6.12.1 gave them, "Echo" the worked example's 29 where its advance is 29.34, at the
    /// scales 1 and 1.25 (K250 measured both). Another face was not measured: the test is
    /// skipped there, its reason and widths printed.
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
        if !measured {
            println!(
                "skipped: the body face is {family:?} {style:?} with {} axes, not static Noto \
                 Sans Regular, which K251 measured",
                face.axes().len()
            );
        }
        for scale in [1.0, 1.25] {
            for (text, qt) in texts {
                let width = bounding_width(&defs, &font, text, scale);
                if measured {
                    assert_eq!(
                        width,
                        Some(qt),
                        "{text:?} at {} px, scale {scale}",
                        font.size
                    );
                } else {
                    println!("{text:?} at scale {scale}: {width:?}, Noto Sans {qt}");
                }
            }
        }
        Ok(())
    }
}
