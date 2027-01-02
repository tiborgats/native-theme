//! The width KDE gives a text where it sizes a widget by "text + n": the
//! bounding width K251 reads, which
//! [`native_theme::fonts::qt_bounding_width`] computes from the glyphs a
//! shaper laid out and the face they are drawn in. Here the face is the one
//! cosmic-text drew iced's own paragraph in, on iced's font system, and the
//! glyphs are its whole line shaped in that face by harfrust, cosmic-text's
//! shaper, as Qt shapes a line whole, where cosmic-text shapes each word
//! apart. The natural width a tab and a tool button size their label by
//! (K257), and the space's advance (K258), are read the same way.

use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use iced_core::text::{self, Paragraph as _, paragraph};
use iced_core::widget::Tree;
use iced_widget::graphics::text::cosmic_text::{fontdb, harfrust};
use iced_widget::graphics::text::{self as graphics, Version, cosmic_text};
use native_theme::fonts::{MnemonicLineHost, QtMnemonicLine, ShapedGlyph, TextWidthFace};

use crate::widgets::row::Label;
use crate::widgets::state_of;

/// Whether `r` measures a control's text as Qt's `QFontMetrics` does
/// (`typography.text_metrics` `QtFontMetrics`): only there a widget takes
/// these widths (K251, K257, K258) and its fonts' whole pixels; elsewhere
/// iced's own measure.
pub(crate) fn qt_metrics(r: &native_theme::ResolvedTheme) -> bool {
    matches!(
        r.typography.text_metrics,
        Some(native_theme::TextMetrics::QtFontMetrics)
    )
}

/// `typography.font_whole_pixels` where `r` measures as Qt does
/// ([`qt_metrics`]): a line box and a label's width on whole pixels.
pub(crate) fn whole_pixels(r: &native_theme::ResolvedTheme) -> bool {
    qt_metrics(r) && r.typography.font_whole_pixels == Some(true)
}

/// The paragraph a label element shows, read from its tree: a
/// [`crate::widgets::TextLine`]'s or iced's own `text`'s, on iced's own
/// renderers; `None` for any other element.
pub(crate) fn label_paragraph(tree: &Tree) -> Option<&graphics::Paragraph> {
    if let Some(label) = state_of::<Label<graphics::Paragraph>>(tree) {
        return Some(label.paragraph());
    }
    state_of::<paragraph::Plain<graphics::Paragraph>>(tree).map(paragraph::Plain::raw)
}

/// What a label was measured for: its text, size and font, the scale and
/// the version of iced's font system, which a font loaded since changes,
/// as it may change the face the text is drawn in (`None` only where a
/// test stands for another version).
#[derive(Debug, PartialEq)]
struct Measured {
    text: String,
    size: f32,
    font: iced_core::Font,
    scale: f32,
    version: Option<Version>,
}

/// A label's measures, each taken when first asked for: its natural width
/// ([`natural_width`]) and its space's advance ([`space_advance`]); `None`
/// inside where it is not read so.
#[derive(Debug)]
struct Kept {
    measured: Measured,
    width: Option<Option<f32>>,
    /// The space's advance, and whether it was asked for Qt's.
    space: Option<(bool, Option<Advance>)>,
}

/// The natural widths and spaces' advances of a widget's labels, each kept
/// while its text, size, font, the scale and the font system's version
/// stay, so that a layout shapes a label again only where one of them
/// changed.
#[derive(Debug, Default)]
pub(crate) struct NaturalWidths(Vec<Option<Kept>>);

impl NaturalWidths {
    /// The natural width of label `i`, which shows `paragraph`, at
    /// `scale`: the one kept where it was measured for the same, else
    /// measured now and kept.
    pub(crate) fn width(
        &mut self,
        i: usize,
        paragraph: &graphics::Paragraph,
        scale: f32,
    ) -> Option<f32> {
        let kept = self.kept(i, paragraph, scale)?;
        *kept
            .width
            .get_or_insert_with(|| natural_width(paragraph, scale))
    }

    /// The advance of a space in the face and size label `i`, which shows
    /// `paragraph`, is drawn in ([`space_advance`], Qt's where `qt`): the
    /// one kept where it was measured for the same, else measured now and
    /// kept.
    pub(crate) fn space(
        &mut self,
        i: usize,
        paragraph: &graphics::Paragraph,
        scale: f32,
        qt: bool,
    ) -> Option<Advance> {
        let kept = self.kept(i, paragraph, scale)?;
        match kept.space {
            Some((asked, space)) if asked == qt => space,
            _ => {
                let space = space_advance(paragraph, qt);
                kept.space = Some((qt, space));
                space
            }
        }
    }

    /// What is kept for label `i`, emptied where it was measured for
    /// another text, size, font, scale or version than `paragraph` shows
    /// now at `scale`.
    fn kept(&mut self, i: usize, paragraph: &graphics::Paragraph, scale: f32) -> Option<&mut Kept> {
        let measured = Measured {
            text: paragraph
                .buffer()
                .lines
                .iter()
                .map(cosmic_text::BufferLine::text)
                .collect::<Vec<_>>()
                .join("\n"),
            size: paragraph.size().0,
            font: paragraph.font(),
            scale,
            version: Some(
                graphics::font_system()
                    .read()
                    .unwrap_or_else(PoisonError::into_inner)
                    .version(),
            ),
        };
        if self.0.len() <= i {
            self.0.resize_with(i.saturating_add(1), || None);
        }
        let kept = self.0.get_mut(i)?;
        if kept.as_ref().is_none_or(|kept| kept.measured != measured) {
            *kept = Some(Kept {
                measured,
                width: None,
                space: None,
            });
        }
        kept.as_mut()
    }

    /// Drops what is kept for labels from `count` on.
    pub(crate) fn truncate(&mut self, count: usize) {
        self.0.truncate(count);
    }
}

/// A face's bytes as cosmic-text holds them, shared, not copied.
#[derive(Debug)]
struct Bytes(Arc<cosmic_text::Font>);

impl AsRef<[u8]> for Bytes {
    fn as_ref(&self) -> &[u8] {
        self.0.data()
    }
}

/// A face read once for K251's rule.
type Face = Arc<TextWidthFace<Bytes>>;

/// The font a face is drawn as where the face may have variation axes:
/// the weight cosmic-text draws it at (its `wght` axis set to it, cosmic-text
/// 0.15.0 `Font::new` and `swash_image`, no other axis set), the width class
/// (1 to 9) and the slant asked for
/// ([`TextWidthFace::at_default_instance`]).
type Drawn = (u16, u16, native_theme::FontStyle);

/// The faces texts were measured in: one per face of iced's font system
/// that K251's rule reads as it is, keyed by its id alone (`None` in the
/// key), and one per face with variation axes and font it is drawn as
/// (`None` for one K251's rule cannot measure in), so that a face is read,
/// and the auto-hinter's filing of its glyphs computed, once; all dropped
/// when the font system's version changes, as a font loaded since may have
/// changed what a face id names.
#[derive(Debug, Default)]
struct Faces {
    version: Option<Version>,
    faces: HashMap<(fontdb::ID, Option<Drawn>), Option<Face>>,
}

impl Faces {
    /// The face `id` of the font system at `version`, read from what `font`
    /// gives (its bytes and its index in them) where it is not kept yet: a
    /// face without variation axes, whatever `drawn` says; else, where
    /// `drawn` names the font it is drawn as, one drawn at its default
    /// instance (K323, M45).
    fn face(
        &mut self,
        version: Version,
        (id, drawn): (fontdb::ID, Option<Drawn>),
        font: impl FnOnce() -> Option<(Arc<cosmic_text::Font>, u32)>,
    ) -> Option<Face> {
        if self.version != Some(version) {
            self.faces.clear();
            self.version = Some(version);
        }
        let mut font = Some(font);
        let mut loaded = None;
        let fixed = self
            .faces
            .entry((id, None))
            .or_insert_with(|| {
                loaded = font.take().and_then(|font| font());
                loaded.as_ref().and_then(|(bytes, index)| {
                    TextWidthFace::new(Bytes(Arc::clone(bytes)), *index).map(Arc::new)
                })
            })
            .clone();
        let Some(drawn) = drawn.filter(|_| fixed.is_none()) else {
            return fixed;
        };
        if let Some(kept) = self.faces.get(&(id, Some(drawn))) {
            return kept.clone();
        }
        if loaded.is_none() {
            loaded = font.take().and_then(|font| font());
        }
        let (weight, width, style) = drawn;
        let varied = loaded.and_then(|(bytes, index)| {
            TextWidthFace::at_default_instance(Bytes(bytes), index, weight, width, style)
                .map(Arc::new)
        });
        self.faces.insert((id, Some(drawn)), varied.clone());
        varied
    }
}

/// The faces of [`text_width`].
static FACES: LazyLock<Mutex<Faces>> = LazyLock::new(Mutex::default);

/// The width K251 gives the text of `paragraph` drawn at the device-pixel
/// ratio `scale`, in whole logical pixels: its line shaped whole, so a pair
/// the face kerns or joins across a break cosmic-text shapes the words of
/// apart (a space, a hyphen, every break of UAX #14) is kerned as Qt kerns
/// it, and boxed item by item as Qt boxes a text of more than one script
/// (K323, M45: [`native_theme::fonts::qt_text_items`], each item shaped
/// alone, [`TextWidthFace::qt_bounding_width_items`]). `None` where it
/// cannot be read so, and the caller keeps the text's advance: where the
/// paragraph is not iced's own (`iced_graphics`'), whose shaped line this
/// reads, or is not one shaped line; where a glyph comes from another face
/// than the first's, runs right to left (a U+200F alone aside) or carries a
/// size of its own; where the glyphs come from a face that is not of the
/// asked family (a fallback face, the whole text's included, as for a
/// family not installed); where the line has no glyph, or has spans of
/// attributes of their own or a letter spacing; where the core splits it
/// into no items (a character or a bidi control Qt's split was not
/// measured for); where the face's bytes cannot be read; and where the core
/// gives none ([`TextWidthFace`]: a face it cannot follow the rule in, a
/// face with variation axes but one cosmic-text draws at its default
/// instance, a glyph the face lacks, at a `scale` of 1 a glyph FreeType's
/// auto-hinter does not file under a Latin script, a size or a width beyond
/// what it holds) or a width beyond 65535 pixels.
pub(crate) fn text_width<P: text::Paragraph + 'static>(paragraph: &P, scale: f32) -> Option<f32> {
    let line = Items::of(paragraph)?;
    let width = line
        .face
        .qt_bounding_width_items(line.size, scale, line.items)?;
    u16::try_from(width).ok().map(f32::from)
}

/// Where KDE's Qt draws a mnemonic's line under the marked piece the text
/// of `paragraph` holds ([`native_theme::fonts::qt_mnemonic_line`],
/// kde-more.md K667 to K673): in the face cosmic-text drew the piece's first
/// glyph in, at the paragraph's size, the device-pixel ratio `scale`, under
/// a label of `host`, the label's unrounded `baseline` and the piece's pen
/// span `piece`, in logical pixels from the window's top left corner; under
/// the system's font hinting `hinting` where the theme read it
/// ([`native_theme::fonts::qt_mnemonic_line_hinted`], on the baseline it
/// asks for, [`hinted_baseline`]), else by the light
/// functions ([`mnemonic_line_unmapped`](crate::widgets::mnemonic_line_unmapped)
/// reports it). `None` where the paragraph is not iced's own
/// (`iced_graphics`') or one shaped line with a glyph, the face's bytes
/// cannot be read, and where the core gives none.
pub(crate) fn mnemonic_line<P: text::Paragraph + 'static>(
    paragraph: &P,
    (scale, hinting): (f32, Option<native_theme::FontHinting>),
    host: MnemonicLineHost,
    baseline: f32,
    piece: std::ops::Range<f32>,
) -> Option<QtMnemonicLine> {
    with_first_face(paragraph, |face, index, size| match hinting {
        Some(hinting) => native_theme::fonts::qt_mnemonic_line_hinted(
            face,
            index,
            size,
            scale,
            Some(hinting),
            host,
            hinted_baseline(face, index, size, (scale, hinting), baseline)?,
            piece,
        ),
        None => {
            native_theme::fonts::qt_mnemonic_line(face, index, size, scale, host, baseline, piece)
        }
    })
}

/// `read` of the face cosmic-text drew the first glyph of `paragraph` in,
/// its index in its file and the paragraph's size in pixels. `None` where
/// the paragraph is not iced's own (`iced_graphics`') or one shaped line
/// with a glyph, the face's bytes cannot be read, or `read` gives none.
pub(crate) fn with_first_face<P: text::Paragraph + 'static, R>(
    paragraph: &P,
    read: impl FnOnce(&[u8], u32, f32) -> Option<R>,
) -> Option<R> {
    let any: &dyn Any = paragraph;
    let paragraph = any.downcast_ref::<graphics::Paragraph>()?;
    let buffer = paragraph.buffer();
    let [line] = buffer.lines.as_slice() else {
        return None;
    };
    let first = line
        .shape_opt()?
        .spans
        .iter()
        .flat_map(|span| span.words.iter())
        .flat_map(|word| word.glyphs.iter())
        .next()?;
    let (id, weight) = (first.font_id, first.font_weight);
    let mut held = graphics::font_system()
        .write()
        .unwrap_or_else(PoisonError::into_inner);
    let system = held.raw();
    let index = system.db().face(id)?.index;
    let font = system.get_font(id, weight)?;
    drop(held);
    read(font.data(), index, buffer.metrics().font_size)
}

/// The baseline the hinted line asks for
/// ([`native_theme::fonts::qt_mnemonic_line_hinted`]): the label's line box
/// kept where its light `baseline` puts it, the face's ascent below its top
/// under `hinting` at `scale` ([`native_theme::fonts::qt_line_ascent_hinted`];
/// K783, K1024: medium and full at a scale of 1 round it to a whole pixel)
/// in place of the light ascent the style's `centre_baseline` lays it by
/// ([`native_theme::fonts::qt_line_ascent`], K173, K188), in the face
/// `face` at `index` the marked piece is drawn in, at `size` pixels. The
/// line so stands where KDE's Qt draws it in the window, not at Qt's
/// distance from the glyphs: iced's glyphs are its renderer's, unhinted, on
/// the light `baseline`, so under hinting the line moves from them by the
/// hinted ascent less the light one. `None` where the core reads neither
/// ascent.
fn hinted_baseline(
    face: &[u8],
    index: u32,
    size: f32,
    (scale, hinting): (f32, native_theme::FontHinting),
    baseline: f32,
) -> Option<f32> {
    let light = native_theme::fonts::qt_line_ascent(face, index, size)?;
    let hinted =
        native_theme::fonts::qt_line_ascent_hinted(face, index, size, scale, Some(hinting))?;
    Some(baseline - light + hinted)
}

/// Which fonts iced's font system holds: a face found for a text before a
/// font is loaded may not be the one found after.
pub(crate) type Fonts = Version;

/// The [`Fonts`] iced's font system holds now.
pub(crate) fn fonts_loaded() -> Fonts {
    graphics::font_system()
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .version()
}

/// Whether the marked character of the label `paragraph` holds kerns, so
/// that KDE's Qt cuts its line at the label's rect
/// ([`native_theme::fonts::qt_mark_kerns`], K670): the pieces it is drawn in
/// `pieces` wide, summed, against its unsplit width `unsplit`, in the face
/// cosmic-text drew its first glyph in, at the paragraph's size. `None`
/// where the paragraph is not iced's own or one shaped line with a glyph,
/// the face's bytes cannot be read, and where the core gives none.
pub(crate) fn mark_kerns<P: text::Paragraph + 'static>(
    paragraph: &P,
    pieces: f32,
    unsplit: f32,
) -> Option<bool> {
    let any: &dyn Any = paragraph;
    let paragraph = any.downcast_ref::<graphics::Paragraph>()?;
    let buffer = paragraph.buffer();
    let [line] = buffer.lines.as_slice() else {
        return None;
    };
    let first = line
        .shape_opt()?
        .spans
        .iter()
        .flat_map(|span| span.words.iter())
        .flat_map(|word| word.glyphs.iter())
        .next()?;
    let (id, weight) = (first.font_id, first.font_weight);
    let mut held = graphics::font_system()
        .write()
        .unwrap_or_else(PoisonError::into_inner);
    let system = held.raw();
    let index = system.db().face(id)?.index;
    let font = system.get_font(id, weight)?;
    drop(held);
    native_theme::fonts::qt_mark_kerns(
        font.data(),
        index,
        buffer.metrics().font_size,
        pieces,
        unsplit,
    )
}

/// The natural width K257 gives the text of `paragraph` drawn at the
/// device-pixel ratio `scale`, in whole logical pixels, by which a tab and
/// a tool button size their label
/// ([`native_theme::fonts::qt_natural_width`]). The text is measured as it
/// is drawn: iced shows no mnemonics, so no `&` is taken out. `None` where
/// [`text_width`] gives none for any reason but the core's or its items,
/// where the line holds a U+200F or characters of more than one script,
/// which Qt shapes in runs of one script each (not measured for this
/// width), and where the core gives none.
pub(crate) fn natural_width<P: text::Paragraph + 'static>(
    paragraph: &P,
    scale: f32,
) -> Option<f32> {
    natural_units(paragraph, scale).map(f32::from)
}

/// [`natural_width`] as the whole number of logical pixels it is.
pub(crate) fn natural_units<P: text::Paragraph + 'static>(
    paragraph: &P,
    scale: f32,
) -> Option<u16> {
    let line = Line::of(paragraph)?;
    let width = line
        .face
        .qt_natural_width(line.size, scale, line.glyphs, line.last)?;
    u16::try_from(width).ok()
}

/// The advance of the one line of `paragraph` as KDE's Qt gives it, in
/// 1/64 logical px, where the pen of a centred text stands on it (K350;
/// [`native_theme::fonts::qt_advance`]), read as [`natural_width`] reads
/// the line. `None` where [`natural_width`] reads no line, and where the
/// core gives none.
pub(crate) fn advance<P: text::Paragraph + 'static>(paragraph: &P) -> Option<u32> {
    let line = Line::of(paragraph)?;
    line.face.qt_advance(line.size, line.glyphs)
}

/// [`advance`]'s 1/64 logical px in whole pixels, as Qt's integer
/// `QFontMetrics::horizontalAdvance` rounds it: the nearest, an exact half
/// up (kde-more.md K1053). `None` beyond 65535 pixels.
#[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
pub(crate) fn whole_advance(advance: u32) -> Option<f32> {
    let whole = advance.checked_add(32)?.checked_div(64)?;
    u16::try_from(whole).ok().map(f32::from)
}

/// The advance of a space in the face and size the text of `paragraph` is
/// asked in, in logical pixels, whatever its text, as Qt takes the space
/// from its font's own face (K258): the face cosmic-text puts first for
/// the paragraph's family, weight, stretch and style, where the family has
/// one; else the face its first glyph is drawn in. K258's
/// ([`native_theme::fonts::qt_space_advance`]), where the face is the
/// family's and the core gives one in it; else the face's own advance of
/// the space as iced's shaper gives it, and that alone where not `qt`.
/// `None` where the paragraph is not iced's own or shows no glyph, or the
/// face lacks the space.
pub(crate) fn space_advance<P: text::Paragraph + 'static>(
    paragraph: &P,
    qt: bool,
) -> Option<Advance> {
    let any: &dyn Any = paragraph;
    let paragraph = any.downcast_ref::<graphics::Paragraph>()?;
    let buffer = paragraph.buffer();
    let line = buffer.lines.first()?;
    let first = line
        .shape_opt()?
        .spans
        .iter()
        .flat_map(|span| span.words.iter())
        .flat_map(|word| word.glyphs.iter())
        .next()?;
    let defaults = line.attrs_list().defaults();
    let size = buffer.metrics().font_size;
    let mut held = graphics::font_system()
        .write()
        .unwrap_or_else(PoisonError::into_inner);
    let version = held.version();
    let system = held.raw();
    // The face cosmic-text tries first for the family (its `get_font_matches`
    // puts the database's answer to this query first).
    let query = fontdb::Query {
        families: &[defaults.family],
        weight: defaults.weight,
        stretch: defaults.stretch,
        style: defaults.style,
    };
    let asked = system
        .db()
        .query(&query)
        .and_then(|id| Some((id, system.db().face(id)?.index)));
    let font = match asked {
        Some((id, _)) => system.get_font(id, defaults.weight)?,
        None => system.get_font(first.font_id, first.font_weight)?,
    };
    drop(held);
    let space = space_glyph(&font)?;
    let qt = asked.filter(|_| qt).and_then(|(id, index)| {
        let face = FACES.lock().unwrap_or_else(PoisonError::into_inner).face(
            version,
            (id, None),
            || Some((Arc::clone(&font), index)),
        )?;
        face.qt_space_advance(size, space.glyph_id)
    });
    if let Some(advance) = qt {
        return u16::try_from(advance)
            .ok()
            .map(|advance| Advance::Qt(f32::from(advance)));
    }
    let em = f32::from(font.metrics().units_per_em);
    (em > 0.0).then_some(Advance::Own(space.x_advance as f32 / em * size))
}

/// A space's advance in logical pixels: KDE's Qt's (K258), in whole pixels,
/// or the face's own as its shaper gives it, not rounded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Advance {
    Qt(f32),
    Own(f32),
}

/// The space's glyph in `font`, as its shaper gives it; `None` where the
/// face has none.
fn space_glyph(font: &cosmic_text::Font) -> Option<ShapedGlyph> {
    match shape(font, &[], " ")?.glyphs.as_slice() {
        [space] if space.glyph_id != 0 => Some(*space),
        _ => None,
    }
}

/// A paragraph's one line as K257's rule reads it: its face, read once
/// ([`FACES`]), the whole line shaped again in it, and its size.
struct Line {
    face: Face,
    glyphs: Vec<ShapedGlyph>,
    size: f32,
    /// The end of the line as Qt reads it for its overhang, by the clusters
    /// the line is shaped into ([`Shaped::last`]).
    last: Option<char>,
}

impl Line {
    /// `paragraph`'s line, where [`natural_width`] reads it: of one script.
    fn of<P: text::Paragraph + 'static>(paragraph: &P) -> Option<Self> {
        let any: &dyn Any = paragraph;
        let paragraph = any.downcast_ref::<graphics::Paragraph>()?;
        let source = Source::read(paragraph, false)?;
        if !of_one_script(&source.text) {
            return None;
        }
        let Shaped { glyphs, last } = shape(&source.font, &source.features, &source.text)?;
        Some(Self {
            face: source.face,
            glyphs,
            size: source.size,
            last,
        })
    }
}

/// A paragraph's one line as K251's rule reads it item by item (K323, M45):
/// its face, read once ([`FACES`]), its size, and each item of
/// [`native_theme::fonts::qt_text_items`] shaped alone in that face, in the
/// line's order.
struct Items {
    face: Face,
    size: f32,
    items: Vec<Vec<ShapedGlyph>>,
}

impl Items {
    /// `paragraph`'s line, where [`text_width`] reads it: in the items Qt
    /// was measured to split it into, a U+200F among them, which iced lays
    /// out right to left alone.
    fn of<P: text::Paragraph + 'static>(paragraph: &P) -> Option<Self> {
        let any: &dyn Any = paragraph;
        let paragraph = any.downcast_ref::<graphics::Paragraph>()?;
        let source = Source::read(paragraph, true)?;
        let items = native_theme::fonts::qt_text_items(&source.text)?
            .into_iter()
            .map(|item| {
                let text = source.text.get(item)?;
                Some(shape(&source.font, &source.features, text)?.glyphs)
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            face: source.face,
            size: source.size,
            items,
        })
    }
}

/// What a paragraph's one line is measured from: its face, read once
/// ([`FACES`]), the font cosmic-text drew it in, its features, its text and
/// its size.
struct Source {
    face: Face,
    font: Arc<cosmic_text::Font>,
    features: Vec<harfrust::Feature>,
    text: String,
    size: f32,
}

impl Source {
    /// `paragraph`'s line where it is one, of one face of the asked family,
    /// left to right but, where `marks`, a span cosmic-text lays right to
    /// left that holds U+200F alone.
    fn read(paragraph: &graphics::Paragraph, marks: bool) -> Option<Self> {
        let buffer = paragraph.buffer();
        let [line] = buffer.lines.as_slice() else {
            return None;
        };
        let shaped = line.shape_opt()?;
        let text = line.text();
        let mark_alone = |span: &cosmic_text::ShapeSpan| {
            marks
                && span
                    .words
                    .iter()
                    .flat_map(|word| word.glyphs.iter())
                    .all(|glyph| text.get(glyph.start..glyph.end) == Some("\u{200f}"))
        };
        if shaped.rtl
            || shaped
                .spans
                .iter()
                .any(|span| span.level.is_rtl() && !mark_alone(span))
        {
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
        let mut held = graphics::font_system()
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        let version = held.version();
        let system = held.raw();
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
        drop(held);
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
        let style = match defaults.style {
            fontdb::Style::Normal => native_theme::FontStyle::Normal,
            fontdb::Style::Italic => native_theme::FontStyle::Italic,
            fontdb::Style::Oblique => native_theme::FontStyle::Oblique,
        };
        let drawn = (weight.0, defaults.stretch.to_number(), style);
        let face = FACES.lock().unwrap_or_else(PoisonError::into_inner).face(
            version,
            (id, Some(drawn)),
            || Some((Arc::clone(&font), index)),
        )?;
        Some(Self {
            face,
            font,
            features,
            text: text.to_owned(),
            size: buffer.metrics().font_size,
        })
    }
}

/// Whether the characters of `text` that belong to a script, as harfrust
/// files them (not Common, Inherited or Unknown), belong to one. One buffer
/// asks each: its `clear` unsets the script it guessed (harfrust 0.3.2
/// `hb_buffer_t::clear`).
fn of_one_script(text: &str) -> bool {
    let mut seen = None;
    let mut buffer = harfrust::UnicodeBuffer::new();
    for character in text.chars() {
        buffer.clear();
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
/// to right, in font units, as cosmic-text shapes a word: a tab as a space;
/// in the language KDE's Qt hands its shaper (K260,
/// [`native_theme::fonts::qt_shaping_language`]), which turns on the face's
/// `locl` forms for it. `None` for a glyph id beyond 16 bits, and where that
/// language is no tag harfrust takes.
fn shape(font: &cosmic_text::Font, features: &[harfrust::Feature], text: &str) -> Option<Shaped> {
    let language = native_theme::fonts::qt_shaping_language().parse().ok()?;
    shape_in(font, features, text, language)
}

/// A text as [`shape`] shapes it.
struct Shaped {
    glyphs: Vec<ShapedGlyph>,
    /// The end of the text as Qt reads it for its overhang
    /// ([`native_theme::fonts::qt_natural_width`]'s `last`, K263): the first
    /// character of the last cluster, the text from the last glyph's cluster
    /// on, where that cluster is one glyph or starts with white space as Qt
    /// counts it ([`native_theme::fonts::qt_is_space`]); `None` where it is
    /// more than one glyph and does not, where it holds more than one
    /// character and the face maps no space ([`maps_the_space`]), as
    /// harfrust then deletes a default-ignorable character the text ends
    /// in, and for a text of no glyph.
    last: Option<char>,
}

/// [`shape`] in `language`.
fn shape_in(
    font: &cosmic_text::Font,
    features: &[harfrust::Feature],
    text: &str,
    language: harfrust::Language,
) -> Option<Shaped> {
    let mut buffer = harfrust::UnicodeBuffer::new();
    buffer.set_direction(harfrust::Direction::LeftToRight);
    buffer.set_language(language);
    // A glyph's cluster is the byte offset in the text of the character it
    // starts at (harfrust 0.3.2 `push_str`), which a tab as a space keeps.
    buffer.push_str(&text.replace('\t', " "));
    buffer.guess_segment_properties();
    let plan = harfrust::ShapePlan::new(
        font.shaper(),
        buffer.direction(),
        Some(buffer.script()),
        buffer.language().as_ref(),
        features,
    );
    let shaped = font.shaper().shape_with_plan(&plan, buffer, features);
    let infos = shaped.glyph_infos();
    let glyphs = infos
        .iter()
        .zip(shaped.glyph_positions())
        .map(|(info, at)| {
            Some(ShapedGlyph {
                glyph_id: u16::try_from(info.glyph_id).ok()?,
                x_advance: at.x_advance,
                x_offset: at.x_offset,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    // Left to right, at the default cluster level, the clusters rise: the
    // last glyph's is the last cluster, and its glyphs end the text.
    let last = infos.last().and_then(|end| {
        let mut characters = text.get(usize::try_from(end.cluster).ok()?..)?.chars();
        let first = characters.next()?;
        // In a face that maps no space, harfrust deletes a default-ignorable
        // character where it would hold the space's glyph, and the glyph
        // before it ends the text in a cluster holding both (harfrust 0.3.2
        // `hide_default_ignorables`; `delete_glyphs_inplace` merges no
        // cluster at the end).
        if characters.next().is_some() && !maps_the_space(font) {
            return None;
        }
        let glyphs = infos
            .iter()
            .filter(|info| info.cluster == end.cluster)
            .count();
        (glyphs == 1 || native_theme::fonts::qt_is_space(first)).then_some(first)
    });
    Some(Shaped { glyphs, last })
}

/// Whether harfrust maps the space (U+0020) to a glyph in `font`, as its
/// `hide_default_ignorables` asks the face's character map: the space
/// shaped alone, whose glyph is the face's nominal glyph for it, 0 (the
/// missing glyph) where it has none.
fn maps_the_space(font: &cosmic_text::Font) -> bool {
    let mut buffer = harfrust::UnicodeBuffer::new();
    buffer.push_str(" ");
    buffer.guess_segment_properties();
    matches!(
        font.shaper().shape(buffer, &[]).glyph_infos(),
        [space] if space.glyph_id != 0
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::drop_down::tests::{not_static_noto_sans, noto_sans};

    /// K260: the language a text is shaped in turns on the face's `locl`
    /// forms. In Noto Sans, б (U+0431) takes its Serbian and Macedonian
    /// form under sr and mk, and the general one under en, bg and ru, as
    /// Qt's glyphs under those locales; skipped where the face is not
    /// static Noto Sans Regular.
    #[test]
    fn the_shaping_language_chooses_k260s_form() -> Result<(), Box<dyn std::error::Error>> {
        if let Some(reason) = not_static_noto_sans()? {
            println!("skipped: {reason}");
            return Ok(());
        }
        let font = noto_sans_font()?;
        let general = be_in(&font, "en")?;
        let local = be_in(&font, "sr")?;
        assert_ne!(local, general, "sr's form");
        assert_eq!(be_in(&font, "mk")?, local, "mk's form");
        assert_eq!(be_in(&font, "bg")?, general, "bg's");
        assert_eq!(be_in(&font, "ru")?, general, "ru's");
        Ok(())
    }

    /// Set in the child process [`a_text_is_shaped_in_qts_language`] runs.
    const SERBIAN_CHILD: &str = "NT_K260_SERBIAN_CHILD";

    /// K260: a text is shaped in the language KDE's Qt hands its shaper,
    /// read from the locale: under `LC_ALL=sr_RS.UTF-8`, with no
    /// `LANGUAGE`, Qt's `sr` (as Qt 6.12.1 gives it,
    /// `tests/fixtures/qt-shaping-language.txt` of the core), [`shape`]
    /// gives б (U+0431) Noto Sans's Serbian form, not
    /// its general one. The language is read once a process, so the test
    /// runs itself again in a child process under that locale; skipped
    /// where the face is not static Noto Sans Regular.
    #[test]
    fn a_text_is_shaped_in_qts_language() -> Result<(), Box<dyn std::error::Error>> {
        if let Some(reason) = not_static_noto_sans()? {
            println!("skipped: {reason}");
            return Ok(());
        }
        if std::env::var_os(SERBIAN_CHILD).is_some() {
            let language = native_theme::fonts::qt_shaping_language();
            assert_eq!(language, "sr");
            let font = noto_sans_font()?;
            let shaped = shape(&font, &[], "\u{431}").ok_or("not shaped")?;
            let local = be_in(&font, "sr")?;
            assert_ne!(local, be_in(&font, "en")?, "sr's form");
            assert_eq!(
                shaped
                    .glyphs
                    .iter()
                    .map(|glyph| glyph.glyph_id)
                    .collect::<Vec<_>>(),
                [local],
                "shaped in Serbian"
            );
            return Ok(());
        }
        let out = std::process::Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "widgets::drop_down::bounding::tests::a_text_is_shaped_in_qts_language",
                "--nocapture",
                "--test-threads",
                "1",
            ])
            .env(SERBIAN_CHILD, "1")
            .env("LC_ALL", "sr_RS.UTF-8")
            .env_remove("LANGUAGE")
            .output()?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{stdout}\n{stderr}");
        assert!(stdout.contains("1 passed"), "the child ran it: {stdout}");
        Ok(())
    }

    /// The glyph `font` shapes б (U+0431) into in `language`.
    fn be_in(font: &cosmic_text::Font, language: &str) -> Result<u16, Box<dyn std::error::Error>> {
        let shaped = shape_in(font, &[], "\u{431}", language.parse()?).ok_or("not shaped")?;
        match shaped.glyphs.as_slice() {
            [one] => Ok(one.glyph_id),
            other => Err(format!("{language}: {other:?}").into()),
        }
    }

    /// The face iced's font system draws б in under Noto Sans.
    fn noto_sans_font() -> Result<Arc<cosmic_text::Font>, Box<dyn std::error::Error>> {
        let (paragraph, _) = noto_sans("\u{431}")?;
        let glyph = paragraph
            .buffer()
            .layout_runs()
            .find_map(|run| {
                run.glyphs
                    .first()
                    .map(|glyph| (glyph.font_id, glyph.font_weight))
            })
            .ok_or("no glyph")?;
        let font = graphics::font_system()
            .write()
            .map_err(|_| "no font system")?
            .raw()
            .get_font(glyph.0, glyph.1)
            .ok_or("no font")?;
        Ok(font)
    }

    /// K263: a label's natural width reads the end of its text as Qt does,
    /// by the clusters the text is shaped into ([`Shaped::last`]), not by
    /// its last character; skipped where the face is not static Noto Sans
    /// Regular, which shapes them so:
    /// - o and U+0301 make one glyph, ó: the end is o, and the text is as
    ///   wide as "Echó";
    /// - ≮ (U+226E), which the face has no glyph of, is < and U+0338, two
    ///   glyphs of one cluster that does not start with white space: no
    ///   end, and no width, where the character alone would be an end
    ///   (not checked where the face shapes it otherwise, as a release
    ///   that adds the glyph does);
    /// - a space and U+0301, two glyphs of a cluster that starts with white
    ///   space: the space;
    /// - the end handed on decides the overhang: "Ef" is wider than its
    ///   glyphs ending in white space, which adds none;
    /// - a no-break space, which Qt does not count as white space, and a
    ///   soft hyphen, each a cluster of its own, are the ends; the core
    ///   refuses the soft hyphen (general category Cf), in whose place
    ///   harfrust holds the space glyph where Qt measures its own.
    ///
    /// Where there is no width, the same glyphs are measured as a text that
    /// ends in white space, after which the core refuses no glyph: the end
    /// alone refuses them.
    #[test]
    fn a_labels_end_is_read_as_qt_reads_it() -> Result<(), Box<dyn std::error::Error>> {
        if let Some(reason) = not_static_noto_sans()? {
            println!("skipped: {reason}");
            return Ok(());
        }
        let read = |text: &str| -> Result<(Line, Option<f32>), Box<dyn std::error::Error>> {
            let (paragraph, _) = noto_sans(text)?;
            let line = Line::of(&paragraph).ok_or(format!("{text:?}: not read"))?;
            Ok((line, natural_width(&paragraph, 1.0)))
        };
        let (line, composed) = read("Echo\u{301}")?;
        assert_eq!(line.last, Some('o'), "ó");
        let (_, precomposed) = read("Ech\u{f3}")?;
        assert!(composed.is_some(), "Echó measured");
        assert_eq!(composed, precomposed, "as Echó");
        // The same glyphs measured as a text ending in white space, an end
        // the core refuses no glyph after.
        let measured = |line: &Line| {
            line.face
                .qt_natural_width(line.size, 1.0, line.glyphs.iter().copied(), Some(' '))
                .is_some()
        };
        let (line, width) = read("E\u{226e}")?;
        assert_eq!(
            native_theme::fonts::qt_text_end("E\u{226e}"),
            Some('\u{226e}')
        );
        if line.glyphs.len() == 3 {
            assert_eq!((line.last, width), (None, None), "a cluster of two glyphs");
            assert!(measured(&line), "E, < and U+0338 ending in white space");
        } else {
            println!(
                "≮ not checked: the face shapes it into {} glyphs, not E, < and U+0338",
                line.glyphs.len()
            );
        }
        let (line, _) = read("Echo \u{301}")?;
        assert_eq!(line.last, Some(' '), "a space and a mark");
        let (line, width) = read("Ef")?;
        assert_eq!(line.last, Some('f'), "f");
        let width = width.ok_or("Ef not measured")?;
        let white = line
            .face
            .qt_natural_width(line.size, 1.0, line.glyphs.iter().copied(), Some(' '))
            .ok_or("Ef not measured ending in white space")?;
        assert!(
            width > white as f32,
            "f's overhang: {width} against {white}"
        );
        let (line, _) = read("Echo\u{a0}")?;
        assert_eq!(line.last, Some('\u{a0}'), "a no-break space");
        let (line, width) = read("Echo\u{ad}")?;
        assert_eq!((line.last, width), (Some('\u{ad}'), None), "a soft hyphen");
        assert!(
            measured(&line),
            "Echo and a soft hyphen ending in white space"
        );
        Ok(())
    }

    /// The fixture face Fira Mono Medium of the core (SIL Open Font License
    /// 1.1, `native-theme/tests/fixtures/fonts/FiraMono-LICENSE`).
    const FIRA_MONO: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../native-theme/tests/fixtures/fonts/FiraMono-Medium.ttf"
    );

    /// The big-endian number `width` bytes long at `at` in `face`.
    fn number(face: &[u8], at: usize, width: usize) -> Result<usize, Box<dyn std::error::Error>> {
        let bytes = face
            .get(at..at.checked_add(width).ok_or("past the face")?)
            .ok_or(format!("no {width} bytes at {at}"))?;
        Ok(bytes
            .iter()
            .fold(0, |number, &byte| (number << 8) | usize::from(byte)))
    }

    /// `face`, a TrueType face, with the group of each format 12 subtable
    /// of its character map that maps the space (U+0020) alone moved to
    /// U+001F, so that a shaper reading a Unicode subtable finds no glyph
    /// for the space; an error where no subtable holds such a group after
    /// one that ends before U+001F.
    fn without_space(mut face: Vec<u8>) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let cmap = (0..number(&face, 4, 2)?)
            .map(|i| 12 + 16 * i)
            .find(|&record| face.get(record..record + 4) == Some(b"cmap".as_slice()))
            .ok_or("no cmap")?;
        let cmap = number(&face, cmap + 8, 4)?;
        let mut moved = 0;
        for record in 0..number(&face, cmap + 2, 2)? {
            let subtable = cmap + number(&face, cmap + 4 + 8 * record + 4, 4)?;
            if number(&face, subtable, 2)? != 12 {
                continue;
            }
            let mut before = None;
            for group in 0..number(&face, subtable + 12, 4)? {
                let at = subtable + 16 + 12 * group;
                let (start, end) = (number(&face, at, 4)?, number(&face, at + 4, 4)?);
                if (start, end) == (0x20, 0x20) && before.is_some_and(|before| before < 0x1f) {
                    let codes = face.get_mut(at..at + 8).ok_or("the group")?;
                    codes.copy_from_slice(&[0, 0, 0, 0x1f, 0, 0, 0, 0x1f]);
                    moved += 1;
                }
                before = Some(end);
            }
        }
        if moved == 0 {
            return Err("no group of the space alone".into());
        }
        Ok(face)
    }

    /// The one face of `bytes`, as cosmic-text reads it.
    fn font_of(bytes: Vec<u8>) -> Result<cosmic_text::Font, Box<dyn std::error::Error>> {
        let mut db = fontdb::Database::new();
        db.load_font_data(bytes);
        let face = db.faces().next().ok_or("no face")?;
        let (id, weight) = (face.id, face.weight);
        Ok(cosmic_text::Font::new(&db, id, weight).ok_or("not read")?)
    }

    /// A text that ends in a default-ignorable character has the end Qt
    /// reads only where the face maps the space (U+0020): harfrust holds
    /// the space's glyph in the character's place, a cluster of its own;
    /// in a face that maps none it deletes the character, and the glyph
    /// before it ends the text in a cluster that holds both, which says
    /// nothing of the end (harfrust 0.3.2 `hide_default_ignorables`,
    /// `delete_glyphs_inplace`). In the fixture face Fira Mono Medium, o
    /// and U+200C end in U+200C; in the face edited to map no space, that
    /// text has no end, where o would be one, and so has o and U+0301, its
    /// one glyph ó a cluster of two characters, while a last cluster of one
    /// character keeps its end.
    #[test]
    fn a_face_without_a_space_gives_a_deleted_character_no_end()
    -> Result<(), Box<dyn std::error::Error>> {
        let face = std::fs::read(FIRA_MONO)?;
        let spaced = font_of(face.clone())?;
        let spaceless = font_of(without_space(face)?)?;
        assert!(maps_the_space(&spaced), "Fira Mono's space");
        assert!(!maps_the_space(&spaceless), "no space");
        let end = |font: &cosmic_text::Font,
                   text: &str|
         -> Result<(usize, Option<char>), Box<dyn std::error::Error>> {
            let shaped = shape_in(font, &[], text, "en".parse()?).ok_or("not shaped")?;
            Ok((shaped.glyphs.len(), shaped.last))
        };
        assert_eq!(end(&spaced, "o\u{200c}")?, (2, Some('\u{200c}')), "spaced");
        assert_eq!(end(&spaceless, "o\u{200c}")?, (1, None), "U+200C deleted");
        assert_eq!(end(&spaced, "o\u{301}")?, (1, Some('o')), "ó, spaced");
        assert_eq!(end(&spaceless, "o\u{301}")?, (1, None), "ó, spaceless");
        assert_eq!(end(&spaceless, "Echo")?, (4, Some('o')), "Echo");
        Ok(())
    }

    /// A label's natural width and space are kept while its text, size,
    /// font, the scale and the font system's version stay, and measured
    /// again once the version is another, as after a font is loaded. The
    /// test puts marks in place of what was measured, and clears the kept
    /// version, which takes the branch another version takes.
    #[test]
    fn a_labels_measures_are_taken_again_for_another_version()
    -> Result<(), Box<dyn std::error::Error>> {
        let (paragraph, _) = noto_sans("Echo")?;
        let mut kept = NaturalWidths::default();
        let width = kept.width(0, &paragraph, 1.0);
        let space = kept.space(0, &paragraph, 1.0, true);
        assert!(space.is_some(), "a space");
        let entry = kept
            .0
            .first_mut()
            .and_then(Option::as_mut)
            .ok_or("not kept")?;
        entry.width = Some(Some(-1.0));
        entry.space = Some((true, Some(Advance::Own(-1.0))));
        assert_eq!(kept.width(0, &paragraph, 1.0), Some(-1.0), "the width kept");
        assert_eq!(
            kept.space(0, &paragraph, 1.0, true),
            Some(Advance::Own(-1.0)),
            "the space kept"
        );
        let entry = kept
            .0
            .first_mut()
            .and_then(Option::as_mut)
            .ok_or("not kept")?;
        entry.measured.version = None;
        assert_eq!(kept.width(0, &paragraph, 1.0), width, "the width again");
        assert_eq!(
            kept.space(0, &paragraph, 1.0, true),
            space,
            "the space again"
        );
        Ok(())
    }

    /// A space asked for not as Qt's is the face's own advance, not K258's,
    /// and asked for Qt's again it is Qt's; skipped where the face is not
    /// static Noto Sans Regular, where there is no Qt's.
    #[test]
    fn a_space_not_asked_as_qt_s_is_the_face_s_own() -> Result<(), Box<dyn std::error::Error>> {
        if let Some(reason) = not_static_noto_sans()? {
            println!("skipped: {reason}");
            return Ok(());
        }
        let (paragraph, _) = noto_sans("Echo")?;
        let mut kept = NaturalWidths::default();
        let qt = kept.space(0, &paragraph, 1.0, true);
        assert!(matches!(qt, Some(Advance::Qt(_))), "Qt's: {qt:?}");
        let own = kept.space(0, &paragraph, 1.0, false);
        assert!(
            matches!(own, Some(Advance::Own(_))),
            "the face's own: {own:?}"
        );
        assert_eq!(kept.space(0, &paragraph, 1.0, true), qt, "Qt's again");
        Ok(())
    }

    /// Two measures on one face read it once, the second taking the face
    /// the first read; once the kept version is not the font system's, it
    /// is read again. The test clears the kept version, which takes the
    /// branch another version takes.
    #[test]
    fn a_face_is_read_once_while_the_version_stays() -> Result<(), Box<dyn std::error::Error>> {
        let mut held = graphics::font_system()
            .write()
            .map_err(|_| "no font system")?;
        let version = held.version();
        let system = held.raw();
        let ids: Vec<(fontdb::ID, u32, fontdb::Weight)> = system
            .db()
            .faces()
            .map(|face| (face.id, face.index, face.weight))
            .collect();
        let found = ids.into_iter().find_map(|(id, index, weight)| {
            let font = system.get_font(id, weight)?;
            TextWidthFace::new(Bytes(Arc::clone(&font)), index).map(|_| (id, index, font))
        });
        drop(held);
        let (id, index, font) = found.ok_or("no face K251's rule measures in")?;
        let mut faces = Faces::default();
        let mut read = 0;
        let mut measure = |faces: &mut Faces, version| {
            faces.face(version, (id, None), || {
                read += 1;
                Some((Arc::clone(&font), index))
            })
        };
        let first = measure(&mut faces, version).ok_or("not read")?;
        let second = measure(&mut faces, version).ok_or("not kept")?;
        assert!(Arc::ptr_eq(&first, &second), "the face kept");
        // A face without variation axes is kept by its id alone, whatever
        // font it is drawn as.
        let bold = (700, 5, native_theme::FontStyle::Normal);
        let mut read_drawn = 0;
        let drawn = faces
            .face(version, (id, Some(bold)), || {
                read_drawn += 1;
                Some((Arc::clone(&font), index))
            })
            .ok_or("not kept for a drawn font")?;
        assert!(Arc::ptr_eq(&first, &drawn), "the face kept by its id");
        assert_eq!(read_drawn, 0, "not read again for a drawn font");
        // The kept version cleared: no longer the font system's, the kept
        // faces are dropped.
        faces.version = None;
        let third = measure(&mut faces, version).ok_or("not read again")?;
        assert!(!Arc::ptr_eq(&first, &third), "read again");
        assert_eq!(read, 2, "once a version");
        Ok(())
    }
}
