//! The width KDE's Qt gives a text, `QFontMetrics::boundingRect(text).width()`, computed from the
//! face epaint draws it in (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K251; measured on
//! Qt 6.12.1 against 21 600 strings, the rule's description in
//! `scratch-keep/todo_v0.8.3_correct-values/kde-measure/text-bounding-width/RESULT.md`), and the
//! natural width it sizes a label by, `QFontMetrics::size(Qt::TextShowMnemonic, text).width()`
//! (K257), and the space's advance a text-only tool button adds beside its label (K258). The
//! text is shaped here, by epaint's own shaper in Qt's language (K260); the rules are the
//! core's, `native_theme::fonts::qt_bounding_width`, `qt_natural_width` and `qt_space_advance`.

use std::sync::{Arc, Mutex, PoisonError};

use egui::FontData;
use egui::FontDefinitions;
use egui::epaint::text::VariationCoords;
use native_theme::FontHinting;
use native_theme::fonts::{MnemonicLineHost, QtMnemonicLine, ShapedGlyph, TextWidthFace};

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

/// A face measured in: its bytes, its index, the variation coordinates epaint draws it at
/// (`FontTweak::coords`) and what was read of it.
struct Face {
    bytes: Shared,
    index: u32,
    coords: VariationCoords,
    kept: Kept,
}

impl Face {
    /// How many holds on its bytes this entry has: its own, and its kept face's.
    fn holds(&self) -> usize {
        if self.kept.is_some() { 2 } else { 1 }
    }
}

/// The faces measured in so far, each read once, so that the core prepares each once
/// (`TextWidthFace`): found by their bytes (the same allocation, which a kept face holds, so it
/// names no other face meanwhile), index and variation coordinates, and dropped once epaint
/// holds their bytes no more, its fonts changed.
static FACES: Mutex<Vec<Face>> = Mutex::new(Vec::new());

/// Drops from `faces` each face whose bytes nothing holds but the entries of `faces`: epaint
/// holds them no more.
fn retain_in_use(faces: &mut Vec<Face>) {
    let in_use: Vec<bool> = faces
        .iter()
        .map(|face| {
            let own: usize = faces
                .iter()
                .filter(|other| Arc::ptr_eq(&other.bytes, &face.bytes))
                .map(Face::holds)
                .sum();
            Arc::strong_count(&face.bytes) > own
        })
        .collect();
    let mut in_use = in_use.into_iter();
    faces.retain(|_| in_use.next().unwrap_or(false));
}

/// Drops the kept faces epaint holds no more ([`FACES`]): at the start of every pass the
/// connector's plugin runs, so that a face is not held after the fonts changed until a text is
/// measured again, which may never come.
pub(crate) fn release_dropped_faces() {
    let mut faces = FACES.lock().unwrap_or_else(PoisonError::into_inner);
    retain_in_use(&mut faces);
}

/// The face `data` holds, kept for measuring ([`FACES`]).
fn kept(data: &FontData) -> Kept {
    let mut faces = FACES.lock().unwrap_or_else(PoisonError::into_inner);
    retain_in_use(&mut faces);
    if let Some(face) = faces.iter().find(|face| {
        Arc::ptr_eq(&face.bytes, &data.font)
            && face.index == data.index
            && face.coords == data.tweak.coords
    }) {
        return face.kept.clone();
    }
    let kept = read(data).map(Arc::new);
    faces.push(Face {
        bytes: data.font.clone(),
        index: data.index,
        coords: data.tweak.coords.clone(),
        kept: kept.clone(),
    });
    kept
}

/// The face `data` holds, read for the rules: as it is where it has no variation axes; else at
/// its default instance where epaint draws it there ([`drawn_at_default`],
/// `TextWidthFace::at_default_instance`, K323, M45); `None` where the core cannot measure in it.
fn read(data: &FontData) -> Option<TextWidthFace<Bytes>> {
    if let Some(face) = TextWidthFace::new(Bytes(data.font.clone()), data.index) {
        return Some(face);
    }
    let (weight, width, style) = drawn_at_default(data)?;
    TextWidthFace::at_default_instance(Bytes(data.font.clone()), data.index, weight, width, style)
}

/// The font epaint draws the face `data` holds as, for `TextWidthFace::at_default_instance`:
/// its weight, width class and slant. epaint varies a face by its tweak's coordinates alone
/// (`FontTweak::coords`, a text laid from a `FontId` setting none: `TextFormat::simple`;
/// `epaint-0.38.0` `src/text/text_layout.rs`, `shape_text`, and `src/text/font_face.rs`,
/// `styled_metrics`), and never slants or widens one: so the weight is the last `wght`
/// coordinate, the face's own `usWeightClass` where none is set, and the width class and the
/// slant are the face's own (`usWidthClass`; the italic bit of `fsSelection`, else from `OS/2`
/// version 4 its oblique bit), which the core then checks the face's default instance against.
/// `None` where the tweak sets another axis than `wght`, or a `wght` that is not a whole weight
/// of 1 to 1000, where the face does not parse or has no `OS/2` table.
fn drawn_at_default(data: &FontData) -> Option<(u16, u16, native_theme::FontStyle)> {
    use skrifa::raw::TableProvider as _;
    use skrifa::raw::tables::os2::SelectionFlags;
    let face = skrifa::FontRef::from_index((*data.font).as_ref(), data.index).ok()?;
    let os2 = face.os2().ok()?;
    let mut weight = os2.us_weight_class();
    for &(tag, value) in data.tweak.coords.as_ref() {
        if tag != egui::epaint::text::Tag::new(b"wght") {
            return None;
        }
        weight = (1..=1000_u16).find(|&whole| f32::from(whole) == value)?;
    }
    let selection = os2.fs_selection();
    let style = if selection.contains(SelectionFlags::ITALIC) {
        native_theme::FontStyle::Italic
    } else if os2.version() >= 4 && selection.contains(SelectionFlags::OBLIQUE) {
        native_theme::FontStyle::Oblique
    } else {
        native_theme::FontStyle::Normal
    };
    Some((weight, os2.us_width_class(), style))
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
/// (`TextFormat::simple`): one run, at the start and the end of its text; but in the language
/// Qt shapes in, its locale's (`native_theme::fonts::qt_shaping_language`, K260), which epaint
/// gives its shaper none of: under a Serbian or a Macedonian locale the width is of Noto Sans'
/// local б, a little wider than the б epaint draws. A face with variation axes is measured where
/// epaint draws it at its default instance, as the core's `TextWidthFace::at_default_instance`
/// takes it (K323, M45: Adwaita Sans Regular), its tweak setting no coordinate but a `wght` at
/// the axis's default.
///
/// A text that is not one run as K251 measured it (of more than one script, Common and
/// Inherited characters such as spaces, digits and marks belonging to any, or with a
/// right-to-left character or a bidi control) is measured as Qt lays it out, item by item
/// (K323, M45): in the items the core's `native_theme::fonts::qt_text_items` gives (a new item
/// where Latin, Greek or Cyrillic letters change script; a U+200F an item of its own, the
/// characters after it another), each shaped alone, by the core's
/// `TextWidthFace::qt_bounding_width_items`: "Echo Ελλάδα" in Noto Sans Regular is 77 px at
/// 13 px, where one item gives 76.
///
/// `None` where the rule was not measured or cannot be followed: a text the core's
/// `qt_text_items` does not split (a right-to-left character, a bidi control but U+200E and
/// U+200F, a character of another script than those three, among others: its documentation
/// lists each), no face heads the family, and every case the core's `qt_bounding_width` refuses: a
/// face that does not parse, has no `glyf` outlines or has variation axes epaint does not draw
/// at their defaults or the core does not take there, a character the face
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
    let data = heading(defs, font)?;
    let width = if one_run(text) {
        let glyphs = shaped_as_qt(data, text)?;
        kept(data)?.qt_bounding_width(font.size, scale, glyphs)?
    } else {
        let language = native_theme::fonts::qt_shaping_language();
        let items = native_theme::fonts::qt_text_items(text)?
            .into_iter()
            .map(|item| Some(shaped_alone(data, text.get(item)?, language)?.0))
            .collect::<Option<Vec<_>>>()?;
        kept(data)?.qt_bounding_width_items(font.size, scale, items)?
    };
    // a text's width in pixels lies far inside f32's exact integers
    Some(width as f32)
}

/// The natural width of a label as Qt's `QFontMetrics::size(Qt::TextShowMnemonic, text)` gives
/// it, in whole pixels (K257), where it is drawn at `scale` device pixels to a point
/// (`pixels_per_point`): what a tab and a text tool button size their label by. `text` as the
/// label is written, with mnemonics: each `&` is dropped and the character after it kept
/// (`native_theme::fonts::qt_strip_mnemonics`), and the rest shaped and measured as
/// [`bounding_width`] says, by the core's `native_theme::fonts::qt_natural_width`: the sum of the
/// glyphs' advances, every space counted, trailing ones too, and the last glyph's overhang past
/// its own advance, none where the text left ends in white space as Qt counts it
/// (`native_theme::fonts::qt_is_space`), rounded up to a whole pixel (the core's documentation
/// says how). The text's end is the first character of the last cluster the shaper made, where
/// that cluster is one glyph or the character is white space: an `e` with a combining acute the
/// face sets as one glyph ends in the `e`.
///
/// `None` where [`bounding_width`] would give none for the text left, where its last cluster is
/// more than one glyph and does not start with white space (a letter and a mark of glyphs of
/// their own), and where the core's `qt_natural_width` refuses it (its documentation lists each
/// case): the text left ends in U+0009 or U+000D, which Qt lays out as the space, or in U+000C or
/// U+2029, which it gives no width, whatever their glyphs; in a character that joins the one
/// before it (a combining mark, U+200D) or in one where Qt ends the line (U+000A, U+2028), its
/// last glyph a mark; in a format character (Unicode's Cf: the soft hyphen U+00AD, U+200B,
/// U+2060, U+FEFF among them), whose width the glyphs do not show as Qt lays them out; or in a
/// character Unicode 16.0.0 does not assign.
pub fn natural_width(
    defs: &FontDefinitions,
    font: &egui::FontId,
    text: &str,
    scale: f32,
) -> Option<f32> {
    let data = heading(defs, font)?;
    let shown = native_theme::fonts::qt_strip_mnemonics(text);
    let language = native_theme::fonts::qt_shaping_language();
    let (glyphs, clusters) = shaped_with_clusters(data, &shown, language)?;
    let last = last_of(&shown, &clusters);
    let width = kept(data)?.qt_natural_width(font.size, scale, glyphs, last)?;
    // a text's width in pixels lies far inside f32's exact integers
    Some(width as f32)
}

/// The width of `text` in `font` as the ceiling of Qt's `QFontMetricsF::horizontalAdvance`, in
/// whole pixels: each line of `text` shaped as [`bounding_width`] shapes a text, its advance the
/// core's `native_theme::fonts::qt_advance` at `font.size` (each glyph's linear advance cut to
/// 1/64 px, with the shaper's adjustment; logical, the same at every device-pixel ratio) rounded
/// up to a whole pixel, and the widest line's taken. What a header section sized to its contents
/// measures its label by in the bold copy of the header's font
/// (`HeaderLinePlacement::AliasedClipped`; kde-more.md K1117: 32 of 34 labels).
///
/// `None` where no face heads the family, a line is not one run as [`bounding_width`] says, and
/// where the core's `qt_advance` refuses the face, the size or a glyph.
pub fn advance_width(defs: &FontDefinitions, font: &egui::FontId, text: &str) -> Option<f32> {
    let data = heading(defs, font)?;
    let face = kept(data)?;
    let mut widest: u32 = 0;
    for line in text.split('\n') {
        let glyphs = shaped_as_qt(data, line)?;
        let advance = face.qt_advance(font.size, glyphs)?;
        widest = widest.max(advance.div_ceil(64));
    }
    // a text's width in pixels lies far inside f32's exact integers
    Some(widest as f32)
}

/// The advance of the one line `text` in `font` as Qt's `QFontMetricsF::horizontalAdvance` gives
/// it, in 1/64 px, logical, not rounded: the line shaped as [`bounding_width`] shapes a text, its
/// advance the core's `native_theme::fonts::qt_advance` at `font.size`. What KDE's Qt starts the
/// pen of a text it centres by (`native_theme::fonts::qt_centred_pen_x`, kde-more.md K325, K350).
///
/// `None` where `text` holds a line break, and as [`advance_width`] says.
pub fn advance_units(defs: &FontDefinitions, font: &egui::FontId, text: &str) -> Option<u32> {
    if text.contains('\n') {
        return None;
    }
    let data = heading(defs, font)?;
    let glyphs = shaped_as_qt(data, text)?;
    kept(data)?.qt_advance(font.size, glyphs)
}

/// The space's advance in `font` as Qt's `QFontMetrics::horizontalAdvance(u' ')` gives it, in
/// whole pixels (K258): what a text-only tool button adds two of beside its label's
/// [`natural_width`]. The space's glyph is the one epaint's shaper gives U+0020 in the face that
/// heads `font`'s family, shaped as [`bounding_width`] shapes a text, and its advance the core's
/// `native_theme::fonts::qt_space_advance` at the pixel size Qt takes for `font.size`: its own
/// advance scaled as FreeType scales it, rounded to a whole pixel, halves up. It does not depend
/// on the device-pixel ratio (measured at 1, 1.25 and 2), so it takes none.
///
/// `None` where no face heads the family, the space does not shape to one glyph of the face, and
/// where the core's `qt_space_advance` refuses the face, the size or the glyph.
pub fn space_advance(defs: &FontDefinitions, font: &egui::FontId) -> Option<f32> {
    let data = heading(defs, font)?;
    let glyphs = shaped_as_qt(data, " ")?;
    let [space] = glyphs.as_slice() else {
        return None;
    };
    let advance = kept(data)?.qt_space_advance(font.size, space.glyph_id)?;
    // an advance in pixels lies far inside f32's exact integers
    Some(advance as f32)
}

/// Where KDE's Qt draws a mnemonic's line under a label in `font`, and how thick
/// (kde-more.md K667 to K673): the core's `native_theme::fonts::qt_mnemonic_line_hinted` in the
/// face the marked character `mark` is shaped in, the first face of `font`'s family that holds a
/// glyph for it, as epaint falls back (K640: a fallback face's line lies where its own position
/// puts it), at `font.size` and `scale` device pixels to a point (`pixels_per_point`), under the
/// system's font hinting `hinting` (`TextRendering::hinting`: medium or full at a scale of 1
/// rounds the face's descent to a whole pixel, K783), for a label of `host`. `baseline` is the
/// label's unrounded baseline ([`line_ascent`] below its line box's top, at the same scale and
/// hinting) and `piece` the left and right edges of the piece holding the marked character, in
/// points from the window's top left corner; the band comes back in device pixels, and whether
/// Qt antialiases it.
///
/// A hinting not read (`hinting` `None`) lays the line by the core's light function,
/// `native_theme::fonts::qt_mnemonic_line`, where the core's hinted one gives none: KDE always
/// draws the line, and a theme that read no system's hinting (the bundled presets read none) is
/// laid as K783's session read it, slight, whose metrics are the light functions' (kde-more.md
/// K783: slight equals no fonts.conf of its own at 70 of 70 sizes). The atlas reports the
/// hinting not read ([`Note::Unread`](crate::Note::Unread)).
///
/// `None` where no face of the family holds the character, and every case the core refuses (its
/// documentation lists each): a face that does not parse, has no `post` table, an underline
/// thickness of 0 or less or an odd one, or embedded bitmaps; a size or a `scale` it refuses, a
/// baseline that is not finite, a piece starting left of the window's edge or not ending at or
/// after its start.
#[allow(
    clippy::too_many_arguments,
    reason = "the core's qt_mnemonic_line_hinted inputs, the face read from the definitions"
)]
pub fn mnemonic_line(
    defs: &FontDefinitions,
    font: &egui::FontId,
    mark: char,
    scale: f32,
    hinting: Option<FontHinting>,
    host: MnemonicLineHost,
    baseline: f32,
    piece: std::ops::Range<f32>,
) -> Option<QtMnemonicLine> {
    let data = holding(defs, font, mark)?;
    let face = (*data.font).as_ref();
    match hinting {
        Some(hinting) => native_theme::fonts::qt_mnemonic_line_hinted(
            face,
            data.index,
            font.size,
            scale,
            Some(hinting),
            host,
            baseline,
            piece,
        ),
        None => native_theme::fonts::qt_mnemonic_line(
            face, data.index, font.size, scale, host, baseline, piece,
        ),
    }
}

/// How far below the top of a label's line box in `font` KDE's Qt lays its baseline, unrounded,
/// in points: the core's `native_theme::fonts::qt_line_ascent_hinted` in the face that heads
/// `font`'s family, the label's own, at `font.size`, `scale` device pixels to a point and the
/// system's font hinting `hinting` (kde-more.md K672, K673; K783: medium or full at a scale of 1
/// takes the ascent rounded to a whole pixel). A label whose line box egui lays at a top `y` has
/// Qt's baseline at `y` plus this, whatever device row epaint draws its glyphs on.
///
/// A hinting not read (`hinting` `None`) takes the core's light function,
/// `native_theme::fonts::qt_line_ascent`, as [`mnemonic_line`] says why.
///
/// `None` where no face heads the family, and every case the core refuses: a face that does not
/// parse, has embedded bitmaps, no ascent and descent pair or one that sums to 0 or less, or 0
/// units per em; a size it refuses, a scale that is not a positive number.
pub fn line_ascent(
    defs: &FontDefinitions,
    font: &egui::FontId,
    scale: f32,
    hinting: Option<FontHinting>,
) -> Option<f32> {
    let data = heading(defs, font)?;
    let face = (*data.font).as_ref();
    match hinting {
        Some(hinting) => native_theme::fonts::qt_line_ascent_hinted(
            face,
            data.index,
            font.size,
            scale,
            Some(hinting),
        ),
        None if scale.is_finite() && scale > 0.0 => {
            native_theme::fonts::qt_line_ascent(face, data.index, font.size)
        }
        None => None,
    }
}

/// Whether a label's marked character kerns, so that KDE's Qt cuts its mnemonic's line at the
/// label's rect (kde-more.md K670): the core's `native_theme::fonts::qt_mark_kerns` in the face
/// the marked character `mark` is drawn in, the first of `font`'s family whose character map
/// holds it (the face its band is taken from, K640), at `font.size`, `pieces` the widths of the
/// pieces the label is drawn in summed and `unsplit` the unsplit text's width, in points from 0.
///
/// `None` where no face of the family holds `mark`, and every case the core answers `None`: no
/// rule covers it (the pieces narrower than the text by more than half a font unit, K674), a
/// width that is not finite, a face or a size it refuses.
pub fn mark_kerns(
    defs: &FontDefinitions,
    font: &egui::FontId,
    mark: char,
    (pieces, unsplit): (f32, f32),
) -> Option<bool> {
    let data = holding(defs, font, mark)?;
    native_theme::fonts::qt_mark_kerns(
        (*data.font).as_ref(),
        data.index,
        font.size,
        pieces,
        unsplit,
    )
}

/// The face that heads `font`'s family.
fn heading<'a>(defs: &'a FontDefinitions, font: &egui::FontId) -> Option<&'a FontData> {
    let name = defs.families.get(&font.family)?.first()?;
    defs.font_data.get(name).map(|data| &**data)
}

/// The first face of `font`'s family whose character map holds `ch`, the one epaint draws it
/// in: epaint takes a character from the first face of the family's chain whose charmap
/// supports it (`epaint-0.38.0` `src/text/family.rs`, `find_face_for_char`).
fn holding<'a>(defs: &'a FontDefinitions, font: &egui::FontId, ch: char) -> Option<&'a FontData> {
    use skrifa::MetadataProvider as _;
    defs.families
        .get(&font.family)?
        .iter()
        .filter_map(|name| defs.font_data.get(name))
        .map(|data| &**data)
        .find(|data| {
            skrifa::FontRef::from_index((*data.font).as_ref(), data.index)
                .is_ok_and(|face| face.charmap().map(ch).is_some())
        })
}

/// `text` shaped in the face `data` holds as [`shaped`] shapes it, in the language Qt shapes in,
/// its locale's (`native_theme::fonts::qt_shaping_language`, K260).
fn shaped_as_qt(data: &FontData, text: &str) -> Option<Vec<ShapedGlyph>> {
    shaped(data, text, native_theme::fonts::qt_shaping_language())
}

/// `text` shaped in the face `data` holds as epaint shapes one run of it, but in `language`, a
/// BCP 47 tag, as Qt shapes it in its locale's (K260; epaint gives its shaper none); `None`
/// where it is not one run ([`one_run`]), the face does not parse, `language` is empty, or a
/// glyph's id is beyond 16 bits.
fn shaped(data: &FontData, text: &str, language: &str) -> Option<Vec<ShapedGlyph>> {
    shaped_with_clusters(data, text, language).map(|(glyphs, _)| glyphs)
}

/// The text's end the core's `native_theme::fonts::qt_natural_width` takes for `text` shaped into
/// glyphs of the `clusters` (harfrust's `GlyphInfo::cluster`: the byte in `text` its cluster
/// starts at), in visual order, left to right: the first character of the last cluster, where
/// that cluster is one glyph or the character is white space as Qt counts it
/// (`native_theme::fonts::qt_is_space`). `None` for no glyph, where the last cluster is more
/// glyphs and does not start with white space, and where no character starts at its byte.
fn last_of(text: &str, clusters: &[u32]) -> Option<char> {
    let &cluster = clusters.last()?;
    let first = text.get(usize::try_from(cluster).ok()?..)?.chars().next()?;
    let glyphs = clusters.iter().filter(|&&each| each == cluster).count();
    (glyphs == 1 || native_theme::fonts::qt_is_space(first)).then_some(first)
}

/// [`shaped`], and each glyph's cluster: the byte in `text` its cluster starts at.
fn shaped_with_clusters(
    data: &FontData,
    text: &str,
    language: &str,
) -> Option<(Vec<ShapedGlyph>, Vec<u32>)> {
    if !one_run(text) {
        return None;
    }
    shaped_alone(data, text, language)
}

/// `text` shaped in the face `data` holds as one run, whatever its characters, in `language`, as
/// [`shaped_with_clusters`] shapes it: an item of a text Qt lays out as several
/// (`native_theme::fonts::qt_text_items`), shaped alone as Qt shapes it, so that no kerning pair
/// spans two items; a U+200F or U+200E alone the face's space glyph at no advance, which harfrust
/// gives a default-ignorable character where the face maps the space, as Qt lays it out (K323).
/// `None` where the face does not parse, `language` is empty, or a glyph's id is beyond 16 bits.
fn shaped_alone(
    data: &FontData,
    text: &str,
    language: &str,
) -> Option<(Vec<ShapedGlyph>, Vec<u32>)> {
    let face = harfrust::Font::new(harfrust::font::Blob::from(data.font.clone()), data.index)?;
    let language = language.parse::<harfrust::Language>().ok()?;

    let mut buffer = harfrust::Buffer::new();
    // epaint's flags for the one run of a text (`text_layout.rs`, `layout_section`)
    buffer.set_flags(harfrust::BufferFlags::BEGINNING_OF_TEXT | harfrust::BufferFlags::END_OF_TEXT);
    buffer.push_str(text);
    buffer.set_language(Some(language));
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
    let clusters = buffer
        .glyph_infos()
        .iter()
        .map(|info| info.cluster)
        .collect();
    Some((glyphs, clusters))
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

    /// Text neither K251 nor K323 measured is not measured: a right-to-left character, a bidi
    /// control but U+200E and U+200F. One script with spaces, digits and marks is one run;
    /// Latin, Greek and Cyrillic mixed, and a U+200F after a letter, are measured item by item
    /// (K323); their natural width, not measured for more than one item, is none.
    #[test]
    fn mixed_scripts_and_right_to_left_text_are_not_measured() {
        let defs = FontDefinitions::default();
        let font = egui::FontId::proportional(13.0);
        for text in ["שלום", "Wolf שלום", "مرحبا", "Wolf \u{2067}x\u{2069}", "؟"] {
            assert_eq!(bounding_width(&defs, &font, text, 1.0), None, "{text:?}");
        }
        for text in ["Wolf", "Wolf 12, (x)", "Привет 12", "e\u{301}te", ""] {
            assert!(one_run(text), "{text:?}");
        }
        assert!(bounding_width(&defs, &font, "Wolf 12", 1.0).is_some());
        for text in ["Wolf Привет", "Wolf α", "Wolf \u{200F}"] {
            assert!(!one_run(text), "{text:?}");
            assert!(
                bounding_width(&defs, &font, text, 1.25).is_some(),
                "{text:?}"
            );
        }
        for text in ["Wolf Привет", "&Wolf α", "שלום", "a\u{200F}b"] {
            assert_eq!(natural_width(&defs, &font, text, 1.0), None, "{text:?}");
        }
    }

    /// K323 (M45): a text Qt lays out as several items is boxed item by item: the core's
    /// `qt_bounding_width_items` of the core's `qt_text_items`, each item shaped alone, a U+200F
    /// alone the face's space glyph at no advance, as Qt lays it out.
    #[test]
    fn a_text_of_several_items_is_boxed_item_by_item() -> Result<(), &'static str> {
        let defs = FontDefinitions::default();
        let font = egui::FontId::proportional(13.0);
        let data = heading(&defs, &font).ok_or("no face")?;
        let face = kept(data).ok_or("not measured in")?;
        let language = native_theme::fonts::qt_shaping_language();
        let space = shaped(data, " ", language).ok_or("no space")?;
        let space = space.first().ok_or("no space glyph")?.glyph_id;
        let mark = shaped_alone(data, "\u{200f}", language).ok_or("U+200F not shaped")?;
        assert_eq!(
            mark.0
                .iter()
                .map(|g| (g.glyph_id, g.x_advance))
                .collect::<Vec<_>>(),
            [(space, 0)],
            "U+200F alone"
        );
        for text in [
            "Echo \u{395}\u{3bb}\u{3bb}\u{3ac}\u{3b4}\u{3b1}",
            "Echo \u{41f}\u{440}\u{438}\u{432}\u{435}\u{442}",
            "a\u{200f}b",
            "a\u{200e}b\u{200f}",
            "Wolf\u{200f} Wolf",
        ] {
            let items = native_theme::fonts::qt_text_items(text).ok_or("not split")?;
            assert!(items.len() > 1, "{text:?}: {items:?}");
            let shaped = items
                .into_iter()
                .map(|item| Some(shaped_alone(data, text.get(item)?, language)?.0))
                .collect::<Option<Vec<_>>>()
                .ok_or("an item not shaped")?;
            // at 1.25, where the core takes every glyph whatever the auto-hinter files it under
            let core = face.qt_bounding_width_items(font.size, 1.25, shaped);
            assert!(core.is_some(), "{text:?}");
            assert_eq!(
                bounding_width(&defs, &font, text, 1.25),
                core.map(|w| w as f32),
                "{text:?}"
            );
        }
        Ok(())
    }

    /// A label's natural width is of the text Qt shows: each `&` dropped and the character after
    /// it kept (K257); a trailing space counts, where the bounding width ends at the last
    /// glyph's box.
    #[test]
    fn a_label_is_measured_without_its_mnemonics() -> Result<(), &'static str> {
        let defs = FontDefinitions::default();
        let font = egui::FontId::proportional(13.0);
        let natural = |text| natural_width(&defs, &font, text, 1.25);
        let data = heading(&defs, &font).ok_or("no face")?;
        let face = kept(data).ok_or("not measured in")?;
        let language = native_theme::fonts::qt_shaping_language();
        for (written, shown, last) in [
            ("&File", "File", 'e'),
            ("E&xit", "Exit", 't'),
            ("Save && Close", "Save & Close", 'e'),
            ("Trailing&", "Trailing", 'g'),
            ("&Spaced ", "Spaced ", ' '),
        ] {
            let glyphs = shaped(data, shown, language).ok_or("not shaped")?;
            let width = face.qt_natural_width(font.size, 1.25, glyphs, Some(last));
            assert!(width.is_some(), "{shown:?}");
            assert_eq!(natural(written), width.map(|w| w as f32), "{written:?}");
        }
        assert_eq!(natural(""), Some(0.0));
        assert_eq!(natural("&"), Some(0.0));
        // a text ending in a combining mark the shaper sets with the letter before it in one
        // glyph, which egui's own face has: the cluster's first character is the text's end
        // (review I minor 5)
        let (glyphs, clusters) =
            shaped_with_clusters(data, "e\u{301}", language).ok_or("not shaped")?;
        assert_eq!(clusters, [0], "one glyph");
        let width = face.qt_natural_width(font.size, 1.25, glyphs, Some('e'));
        assert!(width.is_some());
        assert_eq!(natural("e\u{301}"), width.map(|w| w as f32));
        assert!(natural("Wolf ") > natural("Wolf"));
        // a label ending in a format character (Cf), a tab or a carriage return, which the glyphs
        // do not show as Qt lays them out, or in U+000C or U+2029, which Qt gives no width,
        // whatever their glyphs (the core's `qt_natural_width`)
        for text in [
            "Wolf\u{ad}",
            "Wolf\u{200b}",
            "Wolf\u{2060}",
            "Wolf\u{feff}",
            "Wolf\t",
            "Wolf\r",
            "Wolf\u{c}",
            "Wolf\u{2029}",
        ] {
            assert_eq!(natural(text), None, "{text:?}");
        }
        Ok(())
    }

    /// The text's end the core's `qt_natural_width` takes is the first character of the last
    /// cluster the shaper made, where that cluster is one glyph or starts with white space as Qt
    /// counts it; none where it is more glyphs, also of one character the shaper broke up, which
    /// the text alone (`qt_text_end`) cannot tell (review I minor 5; the shaper's clusters, core
    /// round 11).
    #[test]
    fn the_text_s_end_is_the_last_cluster_s_first_character() {
        for (text, clusters, last) in [
            ("Wolf", &[0, 1, 2, 3][..], Some('f')),
            // a ligature of two characters
            ("fi", &[0], Some('f')),
            // a mark set with its letter in one glyph
            ("e\u{301}", &[0], Some('e')),
            // a letter and a mark of glyphs of their own
            ("x\u{301}", &[0, 0], None),
            // a letter the shaper broke up into a letter and a mark
            ("\u{e9}", &[0, 0], None),
            // white space of two glyphs
            ("a ", &[0, 1, 1], Some(' ')),
            ("", &[], None),
            // no character starts there
            ("\u{e9}", &[1], None),
        ] {
            assert_eq!(last_of(text, clusters), last, "{text:?} {clusters:?}");
        }
        assert_eq!(native_theme::fonts::qt_text_end("\u{e9}"), Some('\u{e9}'));
    }

    /// The text is shaped in the language given, as Qt shapes it in its locale's (K260): a
    /// face's `locl` for that language takes part. egui's own face has a Serbian б of its own.
    #[test]
    fn a_text_is_shaped_in_the_language_given() -> Result<(), &'static str> {
        let defs = FontDefinitions::default();
        let font = egui::FontId::proportional(13.0);
        let data = heading(&defs, &font).ok_or("no face")?;
        let glyph = |language| -> Result<u16, &'static str> {
            let glyphs = shaped(data, "б", language).ok_or("not shaped")?;
            glyphs.first().map(|g| g.glyph_id).ok_or("no glyph")
        };
        assert_ne!(glyph("sr-RS")?, glyph("en-US")?);
        assert_eq!(glyph("ru-RU")?, glyph("en-US")?);
        assert_eq!(shaped(data, "б", ""), None, "no language");
        Ok(())
    }

    /// The measurements shape in the language of the locale, as Qt does (K260): this test runs
    /// itself again under a Serbian locale, where egui's own face draws б in its Serbian form,
    /// and there [`bounding_width`] and [`natural_width`] measure that form, the bounding width
    /// of it another than of the general form at some sizes (review F minor 2).
    #[test]
    fn a_text_is_measured_in_the_locale_s_language() -> Result<(), Box<dyn std::error::Error>> {
        const CHILD: &str = "NATIVE_THEME_EGUI_TEST_SHAPING";
        const NAME: &str = "fonts::bounding::runs::a_text_is_measured_in_the_locale_s_language";
        if std::env::var_os(CHILD).is_none() {
            let out = std::process::Command::new(std::env::current_exe()?)
                .args(["--exact", NAME, "--nocapture", "--test-threads=1"])
                .env(CHILD, "1")
                .env("LC_ALL", "sr_RS.UTF-8")
                .env_remove("LANGUAGE")
                .output()?;
            let said = String::from_utf8_lossy(&out.stdout);
            let errors = String::from_utf8_lossy(&out.stderr);
            assert!(
                out.status.success() && said.contains("1 passed"),
                "{said}{errors}"
            );
            return Ok(());
        }
        // Qt's BCP 47 name of sr_RS, the language alone, the territory and the script being its
        // likely ones (core round 9)
        assert_eq!(native_theme::fonts::qt_shaping_language(), "sr");
        let defs = FontDefinitions::default();
        let data = heading(&defs, &egui::FontId::proportional(13.0)).ok_or("no face")?;
        let face = kept(data).ok_or("not measured in")?;
        let ids = |glyphs: &[ShapedGlyph]| glyphs.iter().map(|g| g.glyph_id).collect::<Vec<_>>();
        let local = shaped(data, "б", "sr").ok_or("not shaped")?;
        let general = shaped(data, "б", "en").ok_or("not shaped")?;
        assert_ne!(ids(&local), ids(&general));
        // the two forms' boxes part by a whole pixel at some sizes; their advances and their
        // overhang are alike in this face, so the natural width, shaped as the bounding width,
        // is the same of both
        let mut apart = 0;
        for size in 9..=24_u8 {
            let font = egui::FontId::proportional(f32::from(size));
            for scale in [1.25, 2.0] {
                let bounding = |glyphs: &[ShapedGlyph]| {
                    let width = face.qt_bounding_width(font.size, scale, glyphs.iter().copied());
                    width.map(|w| w as f32)
                };
                let natural = |glyphs: &[ShapedGlyph]| {
                    let glyphs = glyphs.iter().copied();
                    let width = face.qt_natural_width(font.size, scale, glyphs, Some('б'));
                    width.map(|w| w as f32)
                };
                assert!(bounding(&local).is_some(), "{size} px at {scale}");
                let measured = bounding_width(&defs, &font, "б", scale);
                assert_eq!(measured, bounding(&local), "{size} px at {scale}");
                assert!(natural(&local).is_some(), "{size} px at {scale}");
                let measured = natural_width(&defs, &font, "б", scale);
                assert_eq!(measured, natural(&local), "{size} px at {scale}");
                if bounding(&local) != bounding(&general) {
                    apart += 1;
                }
            }
        }
        assert!(apart > 0, "the two forms are measured alike at every size");
        Ok(())
    }

    /// The space's advance is the core's of the glyph egui's own face maps U+0020 to (K258), at
    /// K258's nine sizes; a family no face heads has none.
    #[test]
    fn the_space_s_advance_is_the_core_s() -> Result<(), Box<dyn std::error::Error>> {
        use skrifa::MetadataProvider as _;
        let defs = FontDefinitions::default();
        let font = egui::FontId::proportional(13.0);
        let data = heading(&defs, &font).ok_or("no face")?;
        let face = skrifa::FontRef::from_index(data.bytes(), data.index)?;
        let space = face.charmap().map(' ').ok_or("no space")?;
        let space = u16::try_from(space.to_u32())?;
        for points in [7.0, 8.0, 9.0, 10.0, 10.5, 11.0, 12.0, 13.5, 14.0] {
            let font = egui::FontId::proportional(points * 96.0 / 72.0);
            let core =
                native_theme::fonts::qt_space_advance(data.bytes(), data.index, font.size, space);
            assert!(core.is_some(), "{points} pt");
            let core = core.map(|advance| advance as f32);
            assert_eq!(space_advance(&defs, &font), core, "{points} pt");
        }
        let nameless = egui::FontId::new(13.0, egui::FontFamily::Name("no such family".into()));
        assert_eq!(space_advance(&defs, &nameless), None);
        Ok(())
    }

    /// The line's baseline is the core's ascent of the face that heads the family, the label's
    /// (K672); its band is the core's in the face epaint draws the marked character in: the
    /// family's head for a Latin letter, the first fallback holding it for one the head lacks
    /// (K640). A family no face heads has neither.
    #[test]
    fn the_line_s_ascent_and_face_are_the_label_s_and_the_mark_s()
    -> Result<(), Box<dyn std::error::Error>> {
        let defs = FontDefinitions::default();
        let font = egui::FontId::proportional(13.0);
        let head = heading(&defs, &font).ok_or("no face")?;
        let core = native_theme::fonts::qt_line_ascent(head.bytes(), head.index, font.size);
        assert!(core.is_some());
        // an unread hinting takes the light function's (the ruling of 2026-12-27)
        assert_eq!(line_ascent(&defs, &font, 1.0, None), core);
        assert_eq!(line_ascent(&defs, &font, 0.0, None), None);
        // the system's hinting reaches the core: medium or full at 1 takes the ascent whole
        // (K783), slight and none light's cut, as does medium at another scale
        let light = core.ok_or("no ascent")?;
        let hinted = native_theme::fonts::qt_line_ascent_hinted(
            head.bytes(),
            head.index,
            font.size,
            1.0,
            Some(FontHinting::Medium),
        )
        .ok_or("no hinted ascent")?;
        assert_ne!(
            hinted, light,
            "egui's head face at 13 px has no whole ascent"
        );
        assert_eq!(hinted, hinted.round());
        for (scale, hinting, want) in [
            (1.0, Some(FontHinting::Medium), hinted),
            (1.0, Some(FontHinting::Full), hinted),
            (1.0, Some(FontHinting::Slight), light),
            (1.0, Some(FontHinting::None), light),
            (1.5, Some(FontHinting::Medium), light),
        ] {
            assert_eq!(
                line_ascent(&defs, &font, scale, hinting),
                Some(want),
                "{scale} {hinting:?}"
            );
        }
        let held = holding(&defs, &font, 'F').ok_or("no face holds F")?;
        assert!(std::ptr::eq(held, head), "F in the head");
        // a character egui's head face lacks and a later face of the family holds
        use skrifa::MetadataProvider as _;
        let map = skrifa::FontRef::from_index(head.bytes(), head.index)?.charmap();
        let names = defs.families.get(&font.family).ok_or("no family")?;
        let second = names.get(1).and_then(|name| defs.font_data.get(name));
        let second = second.ok_or("no fallback face in egui's family")?;
        let lacking = skrifa::FontRef::from_index(second.bytes(), second.index)?
            .charmap()
            .mappings()
            .filter_map(|(code, _)| char::from_u32(code))
            .find(|c| map.map(*c).is_none())
            .ok_or("the fallback holds nothing the head lacks")?;
        let held = holding(&defs, &font, lacking).ok_or("no fallback holds it")?;
        assert!(!std::ptr::eq(held, head), "{lacking:?}: a fallback");
        let piece = 10.0..20.0;
        for hinting in [None, Some(FontHinting::Slight), Some(FontHinting::Full)] {
            // an unread hinting is laid by the light function (the ruling of 2026-12-27)
            let own = match hinting {
                Some(_) => native_theme::fonts::qt_mnemonic_line_hinted(
                    held.bytes(),
                    held.index,
                    font.size,
                    1.0,
                    hinting,
                    MnemonicLineHost::MenuEntry,
                    20.0,
                    piece.clone(),
                ),
                None => native_theme::fonts::qt_mnemonic_line(
                    held.bytes(),
                    held.index,
                    font.size,
                    1.0,
                    MnemonicLineHost::MenuEntry,
                    20.0,
                    piece.clone(),
                ),
            };
            assert!(own.is_some(), "{hinting:?}");
            assert_eq!(
                mnemonic_line(
                    &defs,
                    &font,
                    lacking,
                    1.0,
                    hinting,
                    MnemonicLineHost::MenuEntry,
                    20.0,
                    piece.clone()
                ),
                own,
                "{hinting:?}"
            );
        }
        let nameless = egui::FontId::new(13.0, egui::FontFamily::Name("no such family".into()));
        let hinted = Some(FontHinting::Slight);
        assert_eq!(line_ascent(&defs, &nameless, 1.0, hinted), None);
        Ok(())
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
        {
            // held, so that no other test's pass or measurement releases the face meanwhile
            let _faces = FACES.lock().unwrap_or_else(PoisonError::into_inner);
            drop(data);
            assert!(bytes.upgrade().is_some(), "kept until released");
        }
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

    /// kde-breeze's body font from the system, and whether its face is static Noto Sans
    /// Regular, revision `revision` where one is given; where not, why, printed.
    fn kde_body(
        revision: Option<u32>,
    ) -> Result<(FontDefinitions, egui::FontId, bool), Box<dyn std::error::Error>> {
        use native_theme::{Preset, Theme, ThemeContext};
        use skrifa::MetadataProvider as _;
        use skrifa::raw::TableProvider as _;
        use skrifa::string::StringId;

        let t = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let (defs, _) = crate::font_definitions(&t, &crate::font_plan_from_system(&t));
        let font = egui::FontId::proportional(crate::font_size(&t));
        let data = heading(&defs, &font).ok_or("no body face")?;
        let face = skrifa::FontRef::from_index(data.bytes(), data.index)?;
        let named = |id| {
            let strings = face.localized_strings(id);
            strings.english_or_first().map(|s| s.to_string())
        };
        let (family, style) = (
            named(StringId::FAMILY_NAME),
            named(StringId::SUBFAMILY_NAME),
        );
        let own = face.head()?.font_revision().to_bits().cast_unsigned();
        let measured = family.as_deref() == Some("Noto Sans")
            && style.as_deref() == Some("Regular")
            && face.axes().is_empty()
            && revision.is_none_or(|revision| revision == own);
        if !measured {
            println!(
                "skipped: the body face is {family:?} {style:?} revision {own:#010x} with {} \
                 axes, not static Noto Sans Regular{}, which was measured",
                face.axes().len(),
                revision.map_or(String::new(), |r| format!(" revision {r:#010x}"))
            );
        }
        Ok((defs, font, measured))
    }

    /// adwaita's body font from the system, and whether its face is Adwaita Sans Regular of the
    /// `fontRevision` and `checkSumAdjustment` K323 measured
    /// (`native-theme/tests/fixtures/qt-width-adwaita.txt`, its `face` line); where not, why,
    /// printed.
    fn adwaita_body() -> Result<(FontDefinitions, egui::FontId, bool), Box<dyn std::error::Error>> {
        use native_theme::{Preset, Theme, ThemeContext};
        use skrifa::MetadataProvider as _;
        use skrifa::raw::TableProvider as _;
        use skrifa::string::StringId;

        let t = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        let (defs, _) = crate::font_definitions(&t, &crate::font_plan_from_system(&t));
        let font = egui::FontId::proportional(crate::font_size(&t));
        let data = heading(&defs, &font).ok_or("no body face")?;
        let face = skrifa::FontRef::from_index(data.bytes(), data.index)?;
        let named = |id| {
            let strings = face.localized_strings(id);
            strings.english_or_first().map(|s| s.to_string())
        };
        let (family, style) = (
            named(StringId::FAMILY_NAME),
            named(StringId::SUBFAMILY_NAME),
        );
        let head = face.head()?;
        let stamp = (
            head.font_revision().to_bits().cast_unsigned(),
            head.checksum_adjustment(),
        );
        let measured = family.as_deref() == Some("Adwaita Sans")
            && style.as_deref() == Some("Regular")
            && stamp == (0x0004_0042, 0x4cfd_0caf);
        if !measured {
            println!(
                "skipped: the body face is {family:?} {style:?} revision {:#010x} checksum \
                 {:#010x}, not Adwaita Sans Regular 0x00040042 0x4cfd0caf, which was measured",
                stamp.0, stamp.1
            );
        }
        Ok((defs, font, measured))
    }

    /// K323's check of a face with variation axes (M45): adwaita's body face from the system,
    /// where it is the Adwaita Sans Regular measured, which epaint draws at its default instance
    /// (`wght` 400, `opsz` at its least, 14), gives K323's labels the bounding widths (K251) and
    /// natural widths (K257) Qt 6.12.1 gave them at 12, 13 and 18 px and the scales 1 and 1.25
    /// (`native-theme/tests/fixtures/qt-width-adwaita.txt`); the same face drawn at `wght` 700,
    /// not its default instance, gives none.
    #[test]
    fn a_variable_face_at_its_default_instance_is_measured_as_qt_measures_it()
    -> Result<(), Box<dyn std::error::Error>> {
        let (defs, body, measured) = adwaita_body()?;
        if !measured {
            return Ok(());
        }
        // text; bounding width at 12, 13, 18 px; natural width at 12, 13, 18 px
        let labels = [
            ("Echo", [28.0, 30.0, 41.0], [29.0, 31.0, 43.0]),
            ("First", [24.0, 26.0, 37.0], [25.0, 27.0, 38.0]),
            ("Apply", [34.0, 36.0, 50.0], [33.0, 36.0, 50.0]),
            ("Settings", [46.0, 51.0, 68.0], [47.0, 51.0, 70.0]),
            ("Echo\u{301}", [28.0, 30.0, 41.0], [29.0, 31.0, 43.0]),
        ];
        let mut wrong = Vec::new();
        for (text, bounding, natural) in labels {
            for (i, px) in [12.0, 13.0, 18.0].into_iter().enumerate() {
                let font = egui::FontId::new(px, body.family.clone());
                let qt = (bounding.get(i).copied(), natural.get(i).copied());
                for scale in [1.0, 1.25] {
                    let found = (
                        bounding_width(&defs, &font, text, scale),
                        natural_width(&defs, &font, text, scale),
                    );
                    if found != qt {
                        wrong.push(format!(
                            "{text:?} at {px} px, {scale}: {found:?}, Qt {qt:?}"
                        ));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        let name = defs
            .families
            .get(&body.family)
            .and_then(|chain| chain.first())
            .ok_or("no body face")?
            .clone();
        let mut bold = defs.clone();
        let data = bold.font_data.get(&name).ok_or("no body face's data")?;
        let mut varied = FontData::clone(data);
        varied.tweak.coords = crate::fonts::weight_coords(700);
        bold.font_data.insert(name, Arc::new(varied));
        let font = egui::FontId::new(13.0, body.family.clone());
        assert_eq!(
            bounding_width(&bold, &font, "Echo", 1.0),
            None,
            "at wght 700"
        );
        Ok(())
    }

    /// K323's check of texts Qt lays out as several items (M45): kde-breeze's body face from the
    /// system, where it is static Noto Sans Regular of the revision measured, gives them the
    /// widths Qt 6.12.1 gave them at 12, 13 and 18 px, the same at the scales 1 and 1.25
    /// (`native-theme/tests/fixtures/qt-bounding-width-items.txt`, its `regular` rows): "Echo
    /// Ελλάδα" 77 at 13 px, where one item gives 76.
    #[test]
    fn kde_s_texts_of_several_items_are_as_wide_as_qt_measures_them()
    -> Result<(), Box<dyn std::error::Error>> {
        // the fixture's `face regular fontRevision`
        let (defs, body, measured) = kde_body(Some(0x0002_03d7))?;
        // text; Qt's width at 12, 13 and 18 px
        let texts = [
            (
                "Echo \u{395}\u{3bb}\u{3bb}\u{3ac}\u{3b4}\u{3b1}",
                [71.0, 77.0, 106.0],
            ),
            (
                "\u{395}\u{3bb}\u{3bb}\u{3ac}\u{3b4}\u{3b1} Echo",
                [70.0, 77.0, 105.0],
            ),
            (
                "Echo, \u{395}\u{3bb}\u{3bb}\u{3ac}\u{3b4}\u{3b1}!",
                [76.0, 83.0, 115.0],
            ),
            (
                "Echo \u{41f}\u{440}\u{438}\u{432}\u{435}\u{442}",
                [72.0, 78.0, 109.0],
            ),
            ("a\u{200f}b", [13.0, 14.0, 20.0]),
            ("a\u{200e}b\u{200f}", [14.0, 16.0, 22.0]),
        ];
        let mut wrong = Vec::new();
        for (text, qt) in texts {
            for (i, px) in [12.0, 13.0, 18.0].into_iter().enumerate() {
                let font = egui::FontId::new(px, body.family.clone());
                for scale in [1.0, 1.25] {
                    let width = bounding_width(&defs, &font, text, scale);
                    if !measured {
                        println!("{text:?} at {px} px, scale {scale}: {width:?}");
                    } else if width != qt.get(i).copied() {
                        wrong.push(format!(
                            "{text:?} at {px} px, {scale}: {width:?}, Qt {qt:?}"
                        ));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        Ok(())
    }

    /// K257's check: kde-breeze's body face from the system, where it is static Noto Sans
    /// Regular of the revision measured, gives labels at 10 pt (13 px) the natural widths Qt
    /// 6.12.1 gave them (`native-theme/tests/fixtures/qt-natural-width.txt`, the same at the
    /// scales 1, 1.25 and 2), mnemonics written as Qt was given them.
    #[test]
    fn kde_s_labels_are_as_wide_as_qt_sizes_them() -> Result<(), Box<dyn std::error::Error>> {
        // the fixture's `face regular fontRevision`
        let (defs, font, measured) = kde_body(Some(0x0002_03d7))?;
        let labels = [
            ("First", 27.0),
            ("Second", 45.0),
            ("Third", 32.0),
            ("H", 10.0),
            ("Echo", 30.0),
            ("Wide item", 62.0),
            ("A longer item, number 12", 157.0),
            ("Wolf", 30.0),
            ("jiffy", 23.0),
            ("&File", 21.0),
            ("E&xit", 23.0),
            ("Save && Close", 78.0),
            ("Trailing&", 45.0),
            ("", 0.0),
            ("&", 0.0),
        ];
        for scale in [1.0, 1.25, 2.0] {
            for (label, qt) in labels {
                let width = natural_width(&defs, &font, label, scale);
                if measured {
                    assert_eq!(
                        width,
                        Some(qt),
                        "{label:?} at {} px, scale {scale}",
                        font.size
                    );
                } else {
                    println!("{label:?} at scale {scale}: {width:?}, Noto Sans {qt}");
                }
            }
        }
        Ok(())
    }

    /// K258's check: kde-breeze's body face from the system, where it is static Noto Sans Regular
    /// of the revision measured, gives the space Qt 6.12.1's advance at the nine sizes measured
    /// (`native-theme/tests/fixtures/qt-natural-width.txt`, the same at the scales 1, 1.25 and 2).
    #[test]
    fn kde_s_space_is_as_wide_as_qt_measures_it() -> Result<(), Box<dyn std::error::Error>> {
        // the fixture's `face regular fontRevision`
        let (defs, body, measured) = kde_body(Some(0x0002_03d7))?;
        let advances = [
            (7.0, 2.0),
            (8.0, 3.0),
            (9.0, 3.0),
            (10.0, 3.0),
            (10.5, 4.0),
            (11.0, 4.0),
            (12.0, 4.0),
            (13.5, 5.0),
            (14.0, 5.0),
        ];
        for (points, qt) in advances {
            let font = egui::FontId::new(points * 96.0 / 72.0, body.family.clone());
            let advance = space_advance(&defs, &font);
            if measured {
                assert_eq!(advance, Some(qt), "{points} pt");
            } else {
                println!("the space at {points} pt: {advance:?}, Noto Sans {qt}");
            }
        }
        Ok(())
    }

    /// K260's check: in kde-breeze's body face from the system, where it is static Noto Sans
    /// Regular, б is glyph 2092 shaped in Serbian or Macedonian and 457 in English, Bulgarian
    /// and Russian, as Qt 6.12.1 shaped it under those locales.
    #[test]
    fn kde_s_text_takes_the_locale_s_local_forms() -> Result<(), Box<dyn std::error::Error>> {
        let (defs, font, measured) = kde_body(None)?;
        let data = heading(&defs, &font).ok_or("no body face")?;
        for (language, qt) in [
            ("sr", 2092),
            ("mk", 2092),
            ("en", 457),
            ("bg", 457),
            ("ru", 457),
        ] {
            let glyphs = shaped(data, "б", language).ok_or("not shaped")?;
            let glyph = glyphs.first().map(|g| g.glyph_id);
            if measured {
                assert_eq!(glyph, Some(qt), "{language}");
            } else {
                println!("б in {language}: {glyph:?}, Noto Sans {qt}");
            }
        }
        Ok(())
    }

    /// K251's check: kde-breeze's body face from the system, where it is static Noto Sans
    /// Regular as on the measured desktop, gives K250's six texts at 10 pt (13 px) the widths
    /// Qt 6.12.1 gave them, "Echo" the worked example's 29 where its advance is 29.34, at the
    /// scales 1 and 1.25 (K250 measured both). Another face was not measured: the test is
    /// skipped there, its reason and widths printed.
    #[test]
    fn kde_s_texts_are_as_wide_as_qt_measures_them() -> Result<(), Box<dyn std::error::Error>> {
        let (defs, font, measured) = kde_body(None)?;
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
