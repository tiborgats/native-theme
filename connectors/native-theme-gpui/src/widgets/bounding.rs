//! The width KDE's Qt gives a text, `QFontMetrics::boundingRect(text).width()`,
//! computed from the system's face of the text's family
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K251). The text is
//! shaped here by harfrust, the shaper both engines' cosmic-text shapes
//! with; the rule is the core's, `native_theme::fonts::TextWidthFace`, one
//! kept per face.
//! gpui gives no face's bytes, so the face is the one
//! `native_theme::fonts::system_face` chooses for the family, weight and
//! slant gpui is asked for.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use harfrust::{BufferFlags, FontRef, ShaperData, UnicodeBuffer};
use native_theme::FontStyle;
use native_theme::fonts::{ShapedGlyph, TextWidthFace, system_face};

/// A system face kept for measuring: its file, its index in it, the
/// shaper's tables read from it, and the core's reading of it, which keeps
/// what it computed from the face from one text to the next.
struct Kept {
    data: Arc<[u8]>,
    index: u32,
    shaping: ShaperData,
    width: TextWidthFace<Arc<[u8]>>,
}

/// The system's faces asked for so far, by family, weight and slant: `None`
/// where the system has none of them, or one of another weight or slant, or
/// one the core measures no text in.
type Faces = HashMap<(Arc<str>, u16, FontStyle), Option<Arc<Kept>>>;

/// The width of `text` in the system's face of `family`, `weight` and
/// `style` at `size_px` logical pixels, as Qt's `QFontMetrics::boundingRect`
/// gives it, in whole pixels (K251), where it is drawn at `scale` device
/// pixels to the logical one: the text shaped by harfrust as one run, at the
/// start and the end of its text, and measured by the core's
/// `qt_bounding_width`. Not its ink and not its advance: up to a few pixels
/// off either.
///
/// `None` where the rule was not measured or cannot be followed: text of more
/// than one script (Common and Inherited characters, such as spaces, digits
/// and marks, belong to any), or with a right-to-left character or a bidi
/// control (Qt lays each such part as a text item of its own); no system face
/// of the family, or one whose own weight or slant is not the one asked for
/// (gpui would draw another face, or synthesise one); and every case the
/// core's `qt_bounding_width` refuses: a face that does not parse, has no
/// `glyf` outlines or has variation axes, a character the face lacks (drawn
/// in a fallback face, which Qt lays as a text item of its own too), a size
/// that is not a positive number of pixels or a `scale` that is not a
/// positive number, a glyph without metrics, and at a `scale` of 1 a glyph
/// FreeType's auto-hinter does not hint as Latin.
pub(super) fn bounding_width(
    (family, weight, style): (&Arc<str>, u16, FontStyle),
    size_px: f32,
    text: &str,
    scale: f32,
) -> Option<f32> {
    if !one_run(text) {
        return None;
    }
    let face = face(family, weight, style)?;
    let font = FontRef::from_index(&face.data, face.index).ok()?;
    let shaper = face.shaping.shaper(&font).build();
    let mut buffer = UnicodeBuffer::new();
    buffer.set_flags(BufferFlags::BEGINNING_OF_TEXT | BufferFlags::END_OF_TEXT);
    buffer.push_str(text);
    buffer.guess_segment_properties();
    let shaped = shaper.shape(buffer, &[]);
    let glyphs = shaped
        .glyph_infos()
        .iter()
        .zip(shaped.glyph_positions())
        .map(|(info, position)| {
            Some(ShapedGlyph {
                glyph_id: u16::try_from(info.glyph_id).ok()?,
                x_advance: position.x_advance,
                x_offset: position.x_offset,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let width = face.width.qt_bounding_width(size_px, scale, glyphs)?;
    // a text's width in pixels lies far inside f32's exact integers
    #[allow(clippy::cast_precision_loss)]
    Some(width as f32)
}

/// The system's face of `family`, `weight` and `style`, asked of the system
/// and read by the core once per process: `None` where it has none, where
/// the face it chooses is of another weight or slant, or where the core
/// measures no text in it (`TextWidthFace::new`).
fn face(family: &Arc<str>, weight: u16, style: FontStyle) -> Option<Arc<Kept>> {
    static FACES: Mutex<Option<Faces>> = Mutex::new(None);
    let key = (family.clone(), weight, style);
    if let Some(kept) = FACES
        .lock()
        .ok()?
        .as_ref()
        .and_then(|faces| faces.get(&key))
    {
        return kept.clone();
    }
    let found = system_face(family, weight, style)
        .filter(|face| face.weight == weight && face.style == style)
        .and_then(|face| {
            let shaping = ShaperData::new(&FontRef::from_index(&face.data, face.index).ok()?);
            Some(Arc::new(Kept {
                width: TextWidthFace::new(face.data.clone(), face.index)?,
                data: face.data,
                index: face.index,
                shaping,
            }))
        });
    FACES
        .lock()
        .ok()?
        .get_or_insert_with(HashMap::new)
        .insert(key, found.clone());
    found
}

/// Whether `text` is one run as K251 measured it: of one script at most,
/// Common and Inherited characters aside, and with no right-to-left
/// character (bidi class R or AL) and no bidi control. The scripts are
/// harfrust's, as it guesses a run's from its first character of a script.
fn one_run(text: &str) -> bool {
    use unicode_bidi::BidiClass;
    let mut first = None;
    let mut buffer = UnicodeBuffer::new();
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
        // harfrust names a character's script only through a buffer's
        // guess, which passes over Common, Inherited and Unknown ones.
        buffer.clear();
        buffer.add(c, 0);
        buffer.guess_segment_properties();
        let own = buffer.script();
        if own == harfrust::script::UNKNOWN {
            continue;
        }
        match first {
            Some(first) if first != own => return false,
            _ => first = Some(own),
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Text K251 did not measure is refused before any face is read: more
    /// than one script, a right-to-left character, a bidi control. One
    /// script with spaces, digits and marks is one run.
    #[test]
    fn mixed_scripts_and_right_to_left_text_are_not_measured() {
        let family: Arc<str> = Arc::from("Noto Sans");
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
            assert!(!one_run(text), "{text:?}");
            assert_eq!(
                bounding_width((&family, 400, FontStyle::Normal), 13.0, text, 1.0),
                None,
                "{text:?}"
            );
        }
        for text in ["Wolf", "Wolf 12, (x)", "Привет 12", "e\u{301}te", ""] {
            assert!(one_run(text), "{text:?}");
        }
    }

    /// K251's check: kde-breeze's body face from the system, where it is
    /// static Noto Sans Regular as on the measured desktop, gives K250's six
    /// texts at 10 pt (13 px) the widths Qt 6.12.1 gave them, "Echo" the
    /// worked example's 29 where its advance is 29.34, at the scales 1 and
    /// 1.25 (K250 measured both). Another face was not measured: the test
    /// is skipped there, its reason printed after "K251 gpui check
    /// skipped:", on which `scripts/check_release.sh` fails, and its widths.
    #[test]
    fn kde_s_texts_are_as_wide_as_qt_measures_them() {
        use native_theme::{Preset, Theme, ThemeContext, WidgetState};
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let label = r.combo_box.label(WidgetState::NONE);
        let family: Arc<str> = Arc::from(crate::font_family(&label.family).as_ref());
        let asked = (&family, label.weight, label.style);
        let named = system_face(&family, label.weight, label.style)
            .filter(|face| face.weight == label.weight && face.style == label.style)
            .and_then(|face| {
                let font = FontRef::from_index(&face.data, face.index).ok()?;
                Some((face.family.clone(), static_face(&font)))
            });
        let measured = face(&family, label.weight, label.style).is_some()
            && matches!(&named, Some((family, true)) if family.as_ref() == "Noto Sans")
            && (label.weight, label.style) == (400, FontStyle::Normal)
            && label.size_px == 13.0;
        if !measured {
            println!(
                "K251 gpui check skipped: the body face is {named:?} at {} px, not static Noto \
                 Sans Regular at 13 px, which K251 measured",
                label.size_px
            );
        }
        let texts = [
            ("H", 8.0),
            ("Echo", 29.0),
            ("Wide item", 62.0),
            ("A longer item, number 12", 156.0),
            ("Wolf", 30.0),
            ("jiffy", 24.0),
        ];
        for scale in [1.0, 1.25] {
            for (text, qt) in texts {
                let width = bounding_width(asked, label.size_px, text, scale);
                if measured {
                    assert_eq!(width, Some(qt), "{text:?} at scale {scale}");
                } else {
                    println!("{text:?} at scale {scale}: {width:?}, Noto Sans {qt}");
                }
            }
        }
    }

    /// Whether `font` has no variation axes.
    fn static_face(font: &FontRef) -> bool {
        font.table_data(harfrust::Tag::new(b"fvar")).is_none()
    }
}
