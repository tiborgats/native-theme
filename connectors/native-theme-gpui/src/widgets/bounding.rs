//! The width KDE's Qt gives a text, `QFontMetrics::boundingRect(text).width()`,
//! computed from the system's face of the text's family
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K251), its natural
//! width and the space's advance (K257, K258). The text is shaped here by
//! harfrust, the shaper both engines' cosmic-text shapes with, in the
//! language KDE's Qt shapes in (K260); the rule is the core's,
//! `native_theme::fonts::TextWidthFace`, one kept per face.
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
    let glyphs = shaped(&face, text)?;
    let width = face.width.qt_bounding_width(size_px, scale, glyphs)?;
    // a text's width in pixels lies far inside f32's exact integers
    #[allow(clippy::cast_precision_loss)]
    Some(width as f32)
}

/// The natural width of `text` in the system's face of `family`, `weight`
/// and `style` at `size_px` logical pixels, as KDE's Qt gives it,
/// `QFontMetrics::size(Qt::TextShowMnemonic, text).width()`, in whole pixels
/// (kde-more.md K257), where it is drawn at `scale` device pixels to the
/// logical one: the text shaped as [`bounding_width`] shapes it and measured
/// by the core's `qt_natural_width`. The text is the one drawn: a `&` in it
/// is a character, as the label shows it, not a mnemonic's mark.
///
/// `None` in [`bounding_width`]'s cases of the text and the face, and where
/// the core's `qt_natural_width` refuses the face, the size, the scale or a
/// glyph.
pub(super) fn natural_width(
    (family, weight, style): (&Arc<str>, u16, FontStyle),
    size_px: f32,
    text: &str,
    scale: f32,
) -> Option<f32> {
    if !one_run(text) {
        return None;
    }
    let face = face(family, weight, style)?;
    let language = native_theme::fonts::qt_shaping_language().parse().ok()?;
    let glyphs = clustered(&face, text, language)?;
    let last = text_end(text, &glyphs);
    let width = face.width.qt_natural_width(
        size_px,
        scale,
        glyphs.into_iter().map(|(glyph, _)| glyph),
        last,
    )?;
    // a text's width in pixels lies far inside f32's exact integers
    #[allow(clippy::cast_precision_loss)]
    Some(width as f32)
}

/// The space's advance in the system's face of `family`, `weight` and
/// `style` at `size_px` logical pixels, as KDE's Qt gives it,
/// `QFontMetrics::horizontalAdvance(u' ')`, in whole pixels (kde-more.md
/// K258): the core's `qt_space_advance` of the glyph the shaper gives a
/// space. `None` where the system has no such face ([`bounding_width`]), the
/// shaper gives a space no one glyph, and where the core refuses the face,
/// the size or the glyph.
pub(super) fn space_advance(
    (family, weight, style): (&Arc<str>, u16, FontStyle),
    size_px: f32,
) -> Option<f32> {
    let face = face(family, weight, style)?;
    let [space] = shaped(&face, " ")?[..] else {
        return None;
    };
    let advance = face.width.qt_space_advance(size_px, space.glyph_id)?;
    // a space's advance in pixels lies far inside f32's exact integers
    #[allow(clippy::cast_precision_loss)]
    Some(advance as f32)
}

/// The glyphs harfrust shapes `text` into in `face`, as one run, at the
/// start and the end of its text, in the language KDE's Qt hands its shaper
/// (kde-more.md K260, the core's `qt_shaping_language`), which turns on the
/// face's `locl` forms for it. `None` for a glyph id beyond 16 bits, and
/// where that language is no tag harfrust takes.
fn shaped(face: &Kept, text: &str) -> Option<Vec<ShapedGlyph>> {
    let language = native_theme::fonts::qt_shaping_language().parse().ok()?;
    shaped_in(face, text, language)
}

/// [`shaped`] in `language`.
fn shaped_in(face: &Kept, text: &str, language: harfrust::Language) -> Option<Vec<ShapedGlyph>> {
    Some(
        clustered(face, text, language)?
            .into_iter()
            .map(|(glyph, _)| glyph)
            .collect(),
    )
}

/// How `text` ends, as the core's `qt_natural_width` takes it (kde-more.md
/// K263), its `glyphs` shaped with their clusters ([`clustered`]): the first
/// character of the last glyph's cluster where that cluster is one glyph or
/// starts with white space as Qt counts it (`fonts::qt_is_space`), `None`
/// where it is neither. The clusters, not the text's characters
/// (`fonts::qt_text_end`), say where the last cluster starts: the shaper
/// joins a combining mark or U+200D to the cluster before as it shapes it.
fn text_end(text: &str, glyphs: &[(ShapedGlyph, u32)]) -> Option<char> {
    let &(_, cluster) = glyphs.last()?;
    let first = text.get(usize::try_from(cluster).ok()?..)?.chars().next()?;
    let alone = glyphs
        .iter()
        .rev()
        .take_while(|(_, c)| *c == cluster)
        .count()
        == 1;
    (alone || native_theme::fonts::qt_is_space(first)).then_some(first)
}

/// [`shaped_in`], each glyph with its cluster, the byte offset in `text` of
/// the first character it was shaped from.
fn clustered(
    face: &Kept,
    text: &str,
    language: harfrust::Language,
) -> Option<Vec<(ShapedGlyph, u32)>> {
    let font = FontRef::from_index(&face.data, face.index).ok()?;
    let shaper = face.shaping.shaper(&font).build();
    let mut buffer = UnicodeBuffer::new();
    buffer.set_flags(BufferFlags::BEGINNING_OF_TEXT | BufferFlags::END_OF_TEXT);
    buffer.set_language(language);
    buffer.push_str(text);
    buffer.guess_segment_properties();
    let shaped = shaper.shape(buffer, &[]);
    shaped
        .glyph_infos()
        .iter()
        .zip(shaped.glyph_positions())
        .map(|(info, position)| {
            let glyph = ShapedGlyph {
                glyph_id: u16::try_from(info.glyph_id).ok()?,
                x_advance: position.x_advance,
                x_offset: position.x_offset,
            };
            Some((glyph, info.cluster))
        })
        .collect()
}

/// Whether the character a label marks kerns as KDE's Qt draws it, which
/// is where Qt cuts the line under it at the label's rect
/// (`QtMnemonicLine::cut_to_label`, kde-more.md K637, K638, K670): the
/// pieces Qt draws the label in, `pieces` of the shown text `shown`
/// (`fonts::qt_mnemonic_pieces`), have Qt's advances (`qt_advance`) that
/// sum to more than the unsplit text's, each shaped by harfrust as one text
/// in the system's face of `family`, `weight` and `style` at `size_px`.
///
/// `None` where the system has no such face ([`bounding_width`]), a piece
/// does not lie in `shown`, the face lacks a character of the text (Qt
/// draws it in a fallback face, a text item of its own), and where the
/// core refuses the face, the size or a glyph.
pub(super) fn mark_kerns(
    (family, weight, style): (&Arc<str>, u16, FontStyle),
    size_px: f32,
    shown: &str,
    pieces: &[std::ops::Range<usize>],
) -> Option<bool> {
    let face = face(family, weight, style)?;
    let advance = |text: &str| -> Option<u64> {
        let glyphs = shaped(&face, text)?;
        if glyphs.iter().any(|glyph| glyph.glyph_id == 0) {
            return None;
        }
        face.width.qt_advance(size_px, glyphs).map(u64::from)
    };
    let whole = advance(shown)?;
    let mut sum: u64 = 0;
    for piece in pieces {
        sum = sum.checked_add(advance(shown.get(piece.clone())?)?)?;
    }
    Some(sum > whole)
}

/// The file and the index in it of the system's face of `family`, `weight`
/// and `style`, the one [`bounding_width`] measures in; `None` in its cases
/// of the face.
pub(super) fn face_data(
    (family, weight, style): (&Arc<str>, u16, FontStyle),
) -> Option<(Arc<[u8]>, u32)> {
    let face = face(family, weight, style)?;
    Some((face.data.clone(), face.index))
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
pub(super) mod tests {
    use super::*;

    /// How a text ends (K263): the first character of its last cluster where
    /// that cluster is one glyph ("ffi" shaped to one glyph from its "f") or
    /// starts with white space as Qt counts it (a space, not a no-break
    /// space), else none; none for no text and a text whose last cluster is
    /// two glyphs (a combining mark or U+200D shaped as a glyph of its own
    /// in the cluster before), and the cluster's first character where the
    /// shaper made one glyph of it ("e" with U+0301 composed), as the
    /// clusters, not the text's characters, say how the text ends.
    #[test]
    fn a_text_ends_in_its_last_clusters_first_character() {
        let glyph = |glyph_id: u16, cluster: u32| {
            let glyph = ShapedGlyph {
                glyph_id,
                x_advance: 600,
                x_offset: 0,
            };
            (glyph, cluster)
        };
        assert_eq!(
            text_end(
                "Wolf",
                &[glyph(1, 0), glyph(2, 1), glyph(3, 2), glyph(4, 3)]
            ),
            Some('f')
        );
        assert_eq!(text_end("ffi", &[glyph(5, 0)]), Some('f'));
        assert_eq!(text_end("a ", &[glyph(1, 0), glyph(9, 1)]), Some(' '));
        assert_eq!(
            text_end("a \u{301}", &[glyph(1, 0), glyph(9, 1), glyph(10, 1)]),
            Some(' ')
        );
        assert_eq!(
            text_end("ab", &[glyph(1, 0), glyph(2, 1), glyph(3, 1)]),
            None
        );
        assert_eq!(
            text_end("a\u{a0}", &[glyph(1, 0), glyph(9, 1), glyph(10, 1)]),
            None
        );
        assert_eq!(
            text_end("a\u{3000}", &[glyph(1, 0), glyph(9, 1), glyph(10, 1)]),
            Some('\u{3000}')
        );
        assert_eq!(text_end("e\u{301}", &[glyph(6, 0)]), Some('e'));
        assert_eq!(text_end("e\u{301}", &[glyph(6, 0), glyph(7, 0)]), None);
        assert_eq!(text_end("e\u{200d}", &[glyph(6, 0), glyph(8, 0)]), None);
        assert_eq!(text_end("", &[]), None);
    }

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

    /// kde-breeze's body face from the system where it is static Noto Sans
    /// Regular, as K251, K257 and K258 measured; else why not.
    pub(in crate::widgets) fn noto_sans() -> Result<Arc<str>, String> {
        let family: Arc<str> = Arc::from("Noto Sans");
        let named = system_face(&family, 400, FontStyle::Normal)
            .filter(|face| face.weight == 400 && face.style == FontStyle::Normal)
            .and_then(|face| {
                let font = FontRef::from_index(&face.data, face.index).ok()?;
                Some((face.family.clone(), static_face(&font)))
            });
        match named {
            Some((found, true))
                if found.as_ref() == "Noto Sans"
                    && face(&family, 400, FontStyle::Normal).is_some() =>
            {
                Ok(family)
            }
            other => Err(format!("the system's Noto Sans Regular is {other:?}")),
        }
    }

    /// K260: the language a text is shaped in turns on the face's `locl`
    /// forms. In Noto Sans, б (U+0431) takes its Serbian and Macedonian form
    /// under sr and mk, and the general one under en, bg and ru, as Qt's
    /// glyphs under those locales; the core's language, in which `shaped`
    /// shapes, is one harfrust takes, so a width is not refused for it.
    /// Skipped where the face is not static Noto Sans Regular, its reason
    /// printed after "K260 gpui check skipped:", on which
    /// `scripts/check_release.sh` fails.
    #[test]
    fn the_shaping_language_chooses_k260s_form() {
        let family = match noto_sans() {
            Ok(family) => family,
            Err(reason) => {
                println!("K260 gpui check skipped: {reason}");
                return;
            }
        };
        let kept = face(&family, 400, FontStyle::Normal);
        assert!(kept.is_some(), "the face is read");
        let Some(kept) = kept else { return };
        let glyph = |language: &str| {
            let language = language.parse().ok()?;
            match shaped_in(&kept, "\u{431}", language)?[..] {
                [one] => Some(one.glyph_id),
                _ => None,
            }
        };
        let (general, local) = (glyph("en"), glyph("sr"));
        assert!(general.is_some() && local.is_some(), "shaped");
        assert_ne!(local, general, "sr's form");
        assert_eq!(glyph("mk"), local, "mk's form");
        assert_eq!(glyph("bg"), general, "bg's");
        assert_eq!(glyph("ru"), general, "ru's");
        let ours = native_theme::fonts::qt_shaping_language().parse::<harfrust::Language>();
        assert!(ours.is_ok(), "the core's language is a tag harfrust takes");
    }

    /// K257 and K258: "First", "Second" and "Third" in Noto Sans Regular are
    /// as wide as Qt measured them at 7 to 14 pt and scales 1, 1.25 and 2,
    /// and the space as far (the core's `tests/fixtures/qt-natural-width.txt`).
    /// Skipped where the face is not static Noto Sans Regular, its reason
    /// printed after "K257 gpui check skipped:", on which
    /// `scripts/check_release.sh` fails.
    #[test]
    fn natural_widths_and_the_space_are_qts() {
        let family = match noto_sans() {
            Ok(family) => family,
            Err(reason) => {
                println!("K257 gpui check skipped: {reason}");
                return;
            }
        };
        let asked = (&family, 400, FontStyle::Normal);
        for (points, widths, space) in K257 {
            let size = points * 96.0 / 72.0;
            assert_eq!(space_advance(asked, size), Some(space), "{points} pt");
            for scale in [1.0, 1.25, 2.0] {
                for (text, qt) in ["First", "Second", "Third"].into_iter().zip(widths) {
                    assert_eq!(
                        natural_width(asked, size, text, scale),
                        Some(qt),
                        "{text:?} at {points} pt, scale {scale}"
                    );
                }
            }
        }
    }

    /// A label whose text ends in a character Qt lays out otherwise than its
    /// glyph shows, U+0009 and U+000D, or a format character (general
    /// category Cf: U+00AD, U+200B, U+2060), has no natural width: the core
    /// refuses it, and the label keeps gpui's own layout. "First" alone is
    /// K257's. Skipped where the face is not static Noto Sans Regular, its
    /// reason printed after "Noto Sans figures skipped:", on which
    /// `scripts/check_release.sh` fails.
    #[test]
    fn a_label_ending_in_a_tab_a_return_or_a_format_character_is_refused() {
        let family = match noto_sans() {
            Ok(family) => family,
            Err(reason) => {
                println!("Noto Sans figures skipped: {reason}");
                return;
            }
        };
        let asked = (&family, 400, FontStyle::Normal);
        let size = 10.0 * 96.0 / 72.0;
        let first = K257.iter().find(|(points, _, _)| *points == 10.0);
        assert_eq!(
            natural_width(asked, size, "First", 1.0),
            first.map(|(_, [first, _, _], _)| *first),
            "First at 10 pt"
        );
        for end in ['\u{9}', '\u{d}', '\u{ad}', '\u{200b}', '\u{2060}'] {
            let text = format!("First{end}");
            assert_eq!(natural_width(asked, size, &text, 1.0), None, "{text:?}");
        }
    }

    /// K257's natural widths of "First", "Second" and "Third" in Noto Sans
    /// Regular, the same at scales 1, 1.25 and 2, and K258's space, in px,
    /// at 7, 8, 9, 10, 10.5, 11, 12, 13.5 and 14 pt (the core's
    /// `tests/fixtures/qt-natural-width.txt`).
    pub(in crate::widgets) const K257: [(f32, [f32; 3], f32); 9] = [
        // points, the widths, the space
        (7.0, [20.0, 31.0, 22.0], 2.0),
        (8.0, [23.0, 38.0, 27.0], 3.0),
        (9.0, [26.0, 42.0, 30.0], 3.0),
        (10.0, [27.0, 45.0, 32.0], 3.0),
        (10.5, [29.0, 48.0, 35.0], 4.0),
        (11.0, [32.0, 52.0, 37.0], 4.0),
        (12.0, [33.0, 55.0, 39.0], 4.0),
        (13.5, [37.0, 62.0, 44.0], 5.0),
        (14.0, [39.0, 66.0, 47.0], 5.0),
    ];
}
