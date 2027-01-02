//! Typography: the text styles of a theme's content roles and how text is
//! rendered.

use std::sync::Arc;

use super::style::{FACE_PROPS, TextDecoration, TextStated, TextStyle};

/// The text styles of a resolved theme.
///
/// `body` and `monospace` are always present. Every other slot is `None` on a
/// platform that defines no such style: no size is invented for it, and
/// callers can fall back to `body` via [`over_body`](Self::over_body). The
/// slots represent semantic content roles rather than platform-specific style
/// names (so libadwaita's `.title-2` is `title1` and its `.title-1` is
/// `display`). A slot or a widget's text part that states a `line_height`
/// is laid at exactly that line, in logical pixels (`kde-breeze` states Qt's
/// text line, whole pixels, on every slot and every widget text part). When a
/// slot's source does not state a `line_height`, it is computed as
/// `line_height_multiplier` times the slot's size before whole-pixel
/// rounding (`body` follows the same rule); text at a size no style gives
/// takes the multiplier too.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Typography {
    /// The largest display text.
    pub display: Option<TextStyle>,
    /// A first-level title (such as a dialog or page title).
    pub title1: Option<TextStyle>,
    /// A second-level title.
    pub title2: Option<TextStyle>,
    /// A third-level title.
    pub title3: Option<TextStyle>,
    /// A fourth-level title.
    pub title4: Option<TextStyle>,
    /// A section headline.
    pub headline: Option<TextStyle>,
    /// Body text; always present.
    pub body: TextStyle,
    /// A callout.
    pub callout: Option<TextStyle>,
    /// A subheadline.
    pub subheadline: Option<TextStyle>,
    /// A caption or small label.
    pub caption: Option<TextStyle>,
    /// Monospaced text; always present.
    pub monospace: TextStyle,
    /// The global default line-height multiplier.
    pub line_height_multiplier: f32,
    /// The fallback font families, in order.
    pub fallbacks: Arc<[Arc<str>]>,
    /// The emoji font family, when stated.
    pub emoji_family: Option<Arc<str>>,
    /// How text is rendered.
    pub rendering: TextRendering,
    /// The line under text an input method is still composing; a colour or
    /// a thickness it leaves `None` is the text's colour or the font's
    /// thickness. `None` where no source states it.
    pub composition_underline: Option<TextDecoration>,
    /// When the line under a label's mnemonic shows. `None` where no source
    /// states it: a connector then shows a label written with Qt's `&` marks
    /// without them, with no line and no key, as under
    /// [`MnemonicUnderline::NoMnemonics`], which a platform without mnemonics
    /// states. `kde-breeze` states it from the user's
    /// Breeze setting ([`SystemOverrides::mnemonic_underline`](crate::SystemOverrides::mnemonic_underline)),
    /// [`MnemonicUnderline::WhileAltHeld`] where none is read (kde-more.md
    /// K593). A theme file or a patch states it as `[typography]
    /// mnemonic_underline` (`"while_alt_held"`, `"always"`, `"never"`,
    /// `"no_mnemonics"`). It
    /// states when the line shows, not where or how thick it is drawn, which
    /// [`mnemonic_line`](Self::mnemonic_line) states.
    ///
    /// Where it states a mode other than [`MnemonicUnderline::NoMnemonics`],
    /// [`MnemonicUnderline::Never`] too, the labels'
    /// mnemonics take Qt's keys (kde-more.md K616 to K679): Alt and a
    /// label's letter clicks its control or gives it the focus, as each kind
    /// of control does; controls that share a letter take it in turns, in
    /// the order they were made, going round, each turn doing what its kind
    /// of control does in a tie (K647 to K650): a button, a check box and a
    /// radio button take the focus alone, a label gives it to its buddy, a
    /// group box to its first child, a tab becomes current and moves no
    /// focus, and a checkable group box is toggled and focused; the menu
    /// bar's titles and an open menu's entries answer as
    /// their own rows read.
    /// [`mnemonic_keys_active`](crate::fonts::mnemonic_keys_active) says
    /// where they apply, and
    /// [`mnemonic_in_window`](crate::fonts::mnemonic_in_window),
    /// [`mnemonic_on_closed_bar`](crate::fonts::mnemonic_on_closed_bar) and
    /// [`mnemonic_in_open_menu`](crate::fonts::mnemonic_in_open_menu) give
    /// each key's effect.
    pub mnemonic_underline: Option<MnemonicUnderline>,
    /// The logical font DPI: 72.0 in the Apple presets (`macos-monterey`,
    /// `macos-tahoe`, `macos-golden-gate`, `ios-13`) and 96.0 in the others,
    /// unless the system's settings state one ([`SystemOverrides::font_dpi`](crate::SystemOverrides::font_dpi)).
    pub font_dpi: f32,
    /// Whether font sizes are rounded to whole pixels: `Some(true)` on
    /// Qt/KDE, `None` where unstated. It states the size alone: not how a
    /// text's width is measured, which [`text_metrics`](Self::text_metrics)
    /// states, nor that a label is laid out on whole pixels.
    pub font_whole_pixels: Option<bool>,
    /// How the toolkit measures a text's width for a control's size: its
    /// bounding width, its natural width and the space's advance; `None`
    /// where no source states it (the toolkit's own measure). A connector
    /// sizes a control by its rule where it is stated, whatever the face,
    /// the size or a widget's metrics, and not where it is `None`.
    pub text_metrics: Option<TextMetrics>,
    /// Where and how thick the line under a label's mnemonic is drawn on
    /// device pixels, apart from when it shows
    /// ([`mnemonic_underline`](Self::mnemonic_underline)); `None` where no
    /// source states it (the toolkit's own underline). A connector draws the
    /// line by its rule where it is stated, whatever the mode or the label's
    /// metrics, and not where it is `None`.
    pub mnemonic_line: Option<MnemonicLinePlacement>,
    /// How long Alt is held, in milliseconds, before the lines under the
    /// mnemonics show under [`MnemonicUnderline::WhileAltHeld`]; the keys do
    /// not wait for it, and the lines go when Alt is released. `None` where
    /// no source states it: at once.
    pub mnemonic_delay_ms: Option<u32>,
}

/// Where and how thick the line under a label's mnemonic is drawn on device
/// pixels ([`Typography::mnemonic_line`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum MnemonicLinePlacement {
    /// KDE's Qt (Qt 6.12.1, Breeze; `fonts::qt_mnemonic_line`, feature
    /// `text-width`), in the label font's `QFontMetricsF` figures, logical
    /// px, a device pixel the scale `s` times smaller.
    ///
    /// While the line shows, the label is drawn in the pieces
    /// `fonts::qt_mnemonic_pieces` splits at its mark, each shaped alone, so
    /// the kerning across the mark is lost and kept inside a piece; while it
    /// is hidden, as one text, kerned (kde-more.md K637). The label's
    /// laid-out width stays the unsplit text's: one laid from its start
    /// keeps its start, right to left too, and a centred one is centred on
    /// the width it is drawn in (K638, K707, K709 to K711; a label laid from
    /// its end was not measured). A connector splits the label only
    /// under this placement; under any other, or `None`, it draws the label
    /// as the toolkit does, the line shown or not.
    ///
    /// * **The band**, `w` thick, its top `min(ceil(underlinePos), descent
    ///   − w)` below the unrounded baseline, `w` the font's `lineWidth`, or
    ///   `max(1, round(lineWidth))`, halves up, at scale 1 where the line is
    ///   not antialiased (kde-more.md K667: 9 856 sweep images and 160 widget
    ///   lines), `lineWidth` being `max(1, post.underlineThickness × px /
    ///   unitsPerEm)` rounded to 1/64 px (K672: 245 of 245 face sizes).
    /// * **Its rows**: a menu bar's title antialiased, each device row
    ///   covered by its overlap with the band; a menu's entry and a control's
    ///   label not, the rows whose centre lies in `(top, bottom]`, solid
    ///   (K668, K671).
    /// * **Its columns**: from `int(x)` to `int(x + advance)` of the marked
    ///   piece, times `s`, antialiased every column it overlaps, not the
    ///   columns whose centre lies in `(left, right]` (K669: the 9 856 images
    ///   and 151 of 160 widget lines); cut at the label's rect where the mark
    ///   kerns (K670, K709; a left-aligned label with a buddy never, K710)
    ///   and at a push button's rect less 2 logical pixels a side (K708).
    /// * **The glyphs** stand on the baseline rounded to the device grid, the
    ///   band on the unrounded one, so the gap under a letter moves by up to
    ///   a device pixel (K673).
    ///
    /// Measured in the dark scheme at scales 1, 1.25, 1.5 and 2 (probe QU,
    /// K668), in seven faces (K672); in the light scheme at scales 1 and 2
    /// (probe Q26, K707 to K710), where the push button's cut was read too
    /// (K708; at 1.25, 1.5 and in dark it was not). Not measured, as K674
    /// names them: the first column at an exact half pixel under a line
    /// thicker than a pixel and not antialiased; whether a title's right
    /// edge cuts its band; a face whose underline thickness is 0 or less, or
    /// with embedded bitmaps; the descent under medium or full hinting at
    /// scale 1; a pen left of the window's edge; disabled labels, other
    /// faces, and controls other than push buttons, check boxes, radio
    /// buttons and left-aligned labels with a buddy; a mark whose pieces sum
    /// to less than the unsplit text; the descent's bound under a fallback
    /// face; an odd thickness half of which puts the line in two places.
    QtBand,
}

/// How the toolkit measures a text's width for a control's size
/// ([`Typography::text_metrics`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TextMetrics {
    /// Qt 6's `QFontMetrics` over FreeType and HarfBuzz, as KDE's widgets
    /// measure their labels (Qt 6.12.1, offscreen, Breeze 6.8.4), in 1/64
    /// px, each advance the font-unit advance scaled by FreeType and cut to
    /// 1/64, plus the GPOS kerning HarfBuzz scales, the pixel size rounded
    /// to a whole pixel, halves up (the functions of `fonts`, feature
    /// `text-width`):
    ///
    /// * **The bounding width**, `QFontMetrics::boundingRect(text).width()`,
    ///   which a combo box's field is sized by (`fonts::qt_bounding_width`):
    ///   each glyph with an advance the box from the floor of its outline's
    ///   least x to the ceiling of its greatest at its pen, the width from
    ///   the least left to the greatest right (kde-more.md K251: 21 600 of
    ///   21 600 strings in Noto Sans at 9, 10 and 13.5 pt, regular and bold,
    ///   at scales 1, 1.25 and 2; at scale 1 only glyphs the auto-hinter
    ///   files under a Latin script).
    /// * **The natural width**, `QFontMetrics::size(Qt::TextShowMnemonic,
    ///   text).width()`, which a tab and a text tool button are sized by
    ///   (`fonts::qt_natural_width`): the sum of the advances, spaces counted
    ///   wherever they stand, and the last glyph's overhang, rounded up to a
    ///   whole pixel, each `&` dropped (K257: 64 800 of 64 800 widths in 18
    ///   fonts, Noto Sans regular and bold at nine sizes from 7 to 14 pt, at
    ///   scales 1, 1.25 and 2; a text-only tab `max(80, W + 16)` wide, 8 100
    ///   of 8 100).
    /// * **The space's advance**, `QFontMetrics::horizontalAdvance(u' ')`,
    ///   which a text tool button adds twice to its label's natural width
    ///   (`fonts::qt_space_advance`): the space's scaled advance rounded to a
    ///   whole pixel, halves up (K258: 54 of 54, at 7 to 14 pt and scales 1,
    ///   1.25 and 2; the buttons 8 100 of 8 100 auto-raised and not).
    /// * **A combo box without rows** is measured as the wider of 7 advances
    ///   of "x" and the bounding width of `QComboBox`'s own placeholder text,
    ///   for a plain box and an editable one alike, the box 38 wider than
    ///   that (K250's 38); an editable box's line edit's placeholder takes
    ///   no part (K762: 448 of 448 readings a run at Noto Sans 10, light and
    ///   dark, scales 1 and 2, the empty box 87 wide, the advance of "x" 7;
    ///   the bounding width and not the advance in 112 of 112 per scheme and
    ///   scale). With rows the placeholder's bounding width counts beside the
    ///   widest row's, and there is no floor of 7 × "x" (K763).
    /// * **The line boxes** of a text of several lines lie a whole logical
    ///   pixel apart, each line [`TextStyle::line_height`] high and
    ///   [`TextStyle::line_gap`] below the one before
    ///   ([`line_advance`](Self::line_advance); K991: 18 for Noto Sans 10,
    ///   whose `QFontMetricsF` height is 17.6875, in a `QLabel` and a
    ///   `QPlainTextEdit`; K992: the same in Qt Quick, a `Label`'s
    ///   `contentHeight` 54 for three lines). Each line's glyphs are snapped
    ///   to whole device rows on their own: the line's top on the device row
    ///   [`line_device_row`](Self::line_device_row) gives, so at 1.25 the
    ///   lines of 18 lie 22 and 23 device rows apart, by where the text
    ///   starts, at 1.5 27 (K991: the ink tops of every line one darkness
    ///   profile, none at a fractional place; K992 alike).
    ///
    /// The rule does not hold under full hinting, under which Qt rounds each
    /// advance to a whole pixel (K251). Not measured: other scales, faces
    /// outside K251's and K257's sets (a face with variation axes only at
    /// its default instance, K323), and Qt Quick's text but its line boxes
    /// (K992); the line boxes in other fonts and sizes, and at scales other
    /// than 1, 1.25 and 1.5.
    QtFontMetrics,
}

impl TextMetrics {
    /// The distance from one line's top to the next line's of a paragraph in
    /// `style`, in logical pixels: its line height and its line gap, the
    /// line height alone where `style` states no gap (kde-more.md K991,
    /// K992).
    #[must_use]
    pub fn line_advance(self, style: &TextStyle) -> f32 {
        match self {
            Self::QtFontMetrics => style
                .line_gap
                .map_or(style.line_height, |gap| style.line_height + gap),
        }
    }

    /// The device row on which line `index` (0 the first) of a paragraph
    /// whose first line's top lies at logical `top` is drawn at the display
    /// scale `scale`, each line `advance` below the one before
    /// ([`line_advance`](Self::line_advance)): its logical top in device
    /// pixels rounded to the nearest row, halves down the screen (kde-more.md
    /// K991: a `QPlainTextEdit`'s blocks at 4, 22 and 40, their ink tops 23
    /// and 22 rows apart at 1.25, 18 at 1 and 27 at 1.5, the half at 27.5
    /// going down; K992: a Qt Quick label's ink 23 and 22 rows apart).
    #[must_use]
    pub fn line_device_row(self, top: f32, advance: f32, index: u32, scale: f32) -> f32 {
        match self {
            Self::QtFontMetrics => {
                let logical = f64::from(top) + f64::from(index) * f64::from(advance);
                (f64::from(scale) * logical + 0.5).floor() as f32
            }
        }
    }
}

impl Typography {
    /// The text style a slot's text is drawn in: `slot` (one of the optional
    /// slots, such as `self.caption.as_ref()`) laid over `body`, or `body`
    /// itself when `slot` is `None`.
    ///
    /// Optional slots typically state only the properties that differ from
    /// `body` (such as size, weight, and line height). Every property `slot`
    /// leaves unstated is inherited from `body`, except size-dependent
    /// properties (`line_height`, `letter_spacing`, `optical_size`, and
    /// `defined_size`), which are inherited only when `slot` does not state
    /// `size_px`. `centre_baseline` and `line_gap`, which belong to the face
    /// and the size, are each inherited only when `slot` states none of
    /// family, size, weight, style and width and has none of its own. The
    /// returned style's `stated` bits are the union of `slot`'s and the
    /// inherited bits from `body`; `from_state` is `slot`'s. `monospace` is
    /// never laid over `body`.
    #[must_use]
    pub fn over_body(&self, slot: Option<&TextStyle>) -> TextStyle {
        let Some(slot) = slot else {
            return self.body.clone();
        };
        let body = &self.body;
        let mut taken = body.stated.difference(slot.stated);
        if slot.stated.contains(TextStated::SIZE_PX) {
            taken = taken.difference(
                TextStated::LINE_HEIGHT | TextStated::LETTER_SPACING | TextStated::OPTICAL_SIZE,
            );
        }
        let mut out = slot.clone();
        let take = |bit: TextStated| taken.contains(bit);
        if take(TextStated::FAMILY) {
            out.family = body.family.clone();
        }
        if take(TextStated::COLOR) {
            out.color = body.color;
        }
        if take(TextStated::SIZE_PX) {
            out.size_px = body.size_px;
            out.defined_size = body.defined_size;
        }
        if take(TextStated::WEIGHT) {
            out.weight = body.weight;
        }
        if take(TextStated::STYLE) {
            out.style = body.style;
        }
        if take(TextStated::WIDTH) {
            out.width = body.width;
        }
        if take(TextStated::LINE_HEIGHT) {
            out.line_height = body.line_height;
        }
        if take(TextStated::LETTER_SPACING) {
            out.letter_spacing = body.letter_spacing;
        }
        if take(TextStated::OPTICAL_SIZE) {
            out.optical_size = body.optical_size;
        }
        if take(TextStated::DECORATION) {
            out.decoration = body.decoration;
        }
        if take(TextStated::BLEND_MODE) {
            out.blend_mode = body.blend_mode;
        }
        if !slot.stated.intersects(FACE_PROPS) {
            out.centre_baseline = out.centre_baseline.or(body.centre_baseline);
            out.line_gap = out.line_gap.or(body.line_gap);
        }
        out.stated |= taken;
        out
    }
}

/// How text is rendered; each `None` where neither the preset nor the live
/// system states it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct TextRendering {
    /// The antialiasing.
    pub antialiasing: Option<Antialiasing>,
    /// The hinting.
    pub hinting: Option<FontHinting>,
    /// The subpixel order.
    pub subpixel_order: Option<SubpixelOrder>,
    /// Font smoothing (macOS `AppleFontSmoothing`).
    pub smoothing: Option<bool>, // macOS AppleFontSmoothing
    /// How a glyph's coverage becomes its alpha.
    pub coverage: Option<TextCoverage>,
}

impl TextRendering {
    /// Text rendering of these fields.
    #[must_use]
    pub fn new(
        antialiasing: Option<Antialiasing>,
        hinting: Option<FontHinting>,
        subpixel_order: Option<SubpixelOrder>,
        smoothing: Option<bool>,
        coverage: Option<TextCoverage>,
    ) -> Self {
        Self {
            antialiasing,
            hinting,
            subpixel_order,
            smoothing,
            coverage,
        }
    }
}

/// When the line under a label's mnemonic (its keyboard accelerator, the
/// character Qt marks with `&`) shows. The keys work in every mode but
/// [`NoMnemonics`](Self::NoMnemonics); only the line follows it (kde-more.md
/// K593 to K595).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum MnemonicUnderline {
    /// Only while Alt is held, on a menu bar's titles and on an open menu's
    /// entries alike; not at rest, nor after Alt is released, even in a menu
    /// Alt+letter opened (kde-more.md K593). Alt counts as held once it has
    /// been down for [`Typography::mnemonic_delay_ms`].
    WhileAltHeld,
    /// Always: a menu bar's titles at rest, an open menu's entries whenever
    /// it is open (kde-more.md K594).
    Always,
    /// Never, Alt held or not (kde-more.md K595); the keys work.
    Never,
    /// Neither the line nor the keys: the platform has no mnemonics (macOS).
    NoMnemonics,
}

/// Font antialiasing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
pub enum Antialiasing {
    /// None.
    None,
    /// Greyscale.
    Grayscale,
    /// Subpixel.
    Subpixel,
}

/// Font hinting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
pub enum FontHinting {
    /// None.
    None,
    /// Slight.
    Slight,
    /// Medium.
    Medium,
    /// Full.
    Full,
}

/// The order of a display's subpixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
pub enum SubpixelOrder {
    /// No subpixel order.
    None,
    /// Red, green, blue, horizontally.
    Rgb,
    /// Blue, green, red, horizontally.
    Bgr,
    /// Red, green, blue, vertically.
    Vrgb,
    /// Blue, green, red, vertically.
    Vbgr,
}

/// How the share of a pixel a glyph covers (its coverage) becomes the alpha
/// the text's colour is laid with, which decides how heavy the text looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
pub enum TextCoverage {
    /// The coverage is the alpha.
    Linear,
    /// DirectWrite's correction: the coverage raised by the enhanced contrast,
    /// then corrected by the gamma, both by how light the text's colour is.
    /// The levels are whole numbers in the units of DirectWrite's own
    /// settings.
    DirectWrite {
        /// The gamma, in thousandths: 1800 is a gamma of 1.8.
        gamma_level: u16,
        /// The enhanced contrast, in hundredths: 100 is a contrast of 1. It is
        /// the one DirectWrite uses for the antialiasing the text is drawn
        /// with ([`TextRendering::antialiasing`] where stated): its greyscale
        /// enhanced contrast for greyscale text, its enhanced contrast for
        /// subpixel text.
        contrast_level: u16,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;
    use crate::preset::{Preset, Theme};
    use crate::query::ThemeContext;
    use crate::style::FontSize;

    /// The optional slots of `t`, by name.
    fn slots(t: &Typography) -> [(&'static str, Option<&TextStyle>); 9] {
        [
            ("display", t.display.as_ref()),
            ("title1", t.title1.as_ref()),
            ("title2", t.title2.as_ref()),
            ("title3", t.title3.as_ref()),
            ("title4", t.title4.as_ref()),
            ("headline", t.headline.as_ref()),
            ("callout", t.callout.as_ref()),
            ("subheadline", t.subheadline.as_ref()),
            ("caption", t.caption.as_ref()),
        ]
    }

    fn typographies() -> Vec<(String, Typography)> {
        let mut out = Vec::new();
        for &preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let label = format!("{preset:?} {:?}", ctx.scheme);
                out.push((label, Theme::preset(preset).resolve(&ctx).typography));
            }
        }
        out
    }

    #[test]
    fn a_preset_slot_keeps_its_size_and_takes_the_bodys_family_colour_and_style() {
        let mut checked = 0;
        for (label, t) in typographies() {
            for (name, slot) in slots(&t) {
                let Some(slot) = slot else { continue };
                let at = format!("{label} {name}");
                assert!(!slot.stated.contains(TextStated::FAMILY), "{at}");
                let drawn = t.over_body(Some(slot));
                assert_eq!(
                    (drawn.size_px, drawn.weight, drawn.line_height),
                    (slot.size_px, slot.weight, slot.line_height),
                    "{at}"
                );
                assert_eq!(drawn.defined_size, slot.defined_size, "{at}");
                assert_eq!(drawn.centre_baseline, slot.centre_baseline, "{at}");
                assert_eq!(drawn.family, t.body.family, "{at}");
                assert_eq!(drawn.color, t.body.color, "{at}");
                assert_eq!(drawn.style, t.body.style, "{at}");
                assert_eq!(
                    drawn.stated,
                    slot.stated | TextStated::FAMILY | TextStated::COLOR | TextStated::STYLE,
                    "{at}"
                );
                assert_eq!(drawn.from_state, slot.from_state, "{at}");
                checked += 1;
            }
        }
        assert!(checked > 0);
    }

    #[test]
    fn no_slot_is_the_body() {
        for (label, t) in typographies() {
            assert_eq!(t.over_body(None), t.body, "{label}");
        }
    }

    /// Hand-built text: test inputs, not theme values.
    const BODY_SIZE: f32 = 13.0;
    const BODY_POINTS: f32 = 10.0;
    const BODY_LINE: f32 = 18.0;
    const BODY_SPACING: f32 = 0.5;
    const SLOT_SIZE: f32 = 20.0;
    const SLOT_WEIGHT: u16 = 700;

    fn hand_built() -> Typography {
        let mut t = Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light())
            .typography;
        t.body = TextStyle {
            family: Arc::from("Body Sans"),
            color: Color::rgb(0.0, 0.0, 1.0),
            size_px: BODY_SIZE,
            defined_size: Some(FontSize::Pt(BODY_POINTS)),
            line_height: BODY_LINE,
            letter_spacing: BODY_SPACING,
            stated: TextStated::FAMILY
                | TextStated::COLOR
                | TextStated::SIZE_PX
                | TextStated::WEIGHT
                | TextStated::LINE_HEIGHT
                | TextStated::LETTER_SPACING,
            ..TextStyle::default()
        };
        t
    }

    #[test]
    fn a_slot_without_a_size_takes_the_bodys_size_and_what_belongs_to_it() {
        let t = hand_built();
        let slot = TextStyle {
            weight: SLOT_WEIGHT,
            stated: TextStated::WEIGHT,
            ..TextStyle::default()
        };
        let drawn = t.over_body(Some(&slot));
        assert_eq!(drawn.weight, SLOT_WEIGHT);
        assert_eq!(drawn.size_px, BODY_SIZE);
        assert_eq!(drawn.defined_size, Some(FontSize::Pt(BODY_POINTS)));
        assert_eq!(drawn.line_height, BODY_LINE);
        assert_eq!(drawn.letter_spacing, BODY_SPACING);
        assert_eq!(&*drawn.family, "Body Sans");
        assert_eq!(drawn.stated, t.body.stated);
    }

    /// `line_gap` belongs to the face and the size as `centre_baseline` does, each inherited by
    /// itself.
    #[test]
    fn a_slot_takes_the_bodys_line_gap_only_with_the_bodys_face() {
        let mut t = hand_built();
        t.body.line_gap = Some(3.0);
        t.body.centre_baseline = Some(5.0);
        let slot = |stated: TextStated, line_gap: Option<f32>| TextStyle {
            stated,
            line_gap,
            ..TextStyle::default()
        };
        let drawn = |slot: &TextStyle| t.over_body(Some(slot)).line_gap;
        assert_eq!(drawn(&slot(TextStated::COLOR, None)), Some(3.0));
        let own = slot(TextStated::COLOR, Some(0.0));
        assert_eq!(drawn(&own), Some(0.0));
        assert_eq!(t.over_body(Some(&own)).centre_baseline, Some(5.0));
        assert_eq!(drawn(&slot(TextStated::WEIGHT, None)), None);
        assert_eq!(drawn(&slot(TextStated::SIZE_PX, Some(1.0))), Some(1.0));
    }

    /// `centre_baseline` belongs to the face and the size: a slot that states none of family,
    /// size, weight, style and width takes the body's, unless it has its own; one that states any
    /// of them keeps its own, also none.
    #[test]
    fn a_slot_takes_the_bodys_baseline_offset_only_with_the_bodys_face() {
        const BODY_OFFSET: f32 = 5.0;
        const SLOT_OFFSET: f32 = 7.0;
        let mut t = hand_built();
        t.body.centre_baseline = Some(BODY_OFFSET);
        let coloured = TextStyle {
            color: Color::rgb(1.0, 0.0, 0.0),
            stated: TextStated::COLOR,
            ..TextStyle::default()
        };
        assert_eq!(
            t.over_body(Some(&coloured)).centre_baseline,
            Some(BODY_OFFSET)
        );
        let own = TextStyle {
            centre_baseline: Some(SLOT_OFFSET),
            ..coloured.clone()
        };
        assert_eq!(t.over_body(Some(&own)).centre_baseline, Some(SLOT_OFFSET));
        for stated in [
            TextStated::FAMILY,
            TextStated::SIZE_PX,
            TextStated::WEIGHT,
            TextStated::STYLE,
            TextStated::WIDTH,
        ] {
            let slot = TextStyle {
                stated,
                ..TextStyle::default()
            };
            assert_eq!(t.over_body(Some(&slot)).centre_baseline, None, "{stated:?}");
            let slot = TextStyle {
                centre_baseline: Some(SLOT_OFFSET),
                ..slot
            };
            assert_eq!(
                t.over_body(Some(&slot)).centre_baseline,
                Some(SLOT_OFFSET),
                "{stated:?}"
            );
        }
    }

    #[test]
    fn a_slot_with_a_size_keeps_what_belongs_to_its_size() {
        let t = hand_built();
        let slot = TextStyle {
            size_px: SLOT_SIZE,
            stated: TextStated::SIZE_PX,
            ..TextStyle::default()
        };
        let drawn = t.over_body(Some(&slot));
        assert_eq!(drawn.size_px, SLOT_SIZE);
        assert_eq!(drawn.defined_size, None);
        assert!(t.body.stated.contains(TextStated::LINE_HEIGHT));
        assert!(!drawn.stated.contains(TextStated::LINE_HEIGHT));
        assert_eq!(drawn.line_height, slot.line_height);
        assert!(t.body.stated.contains(TextStated::LETTER_SPACING));
        assert!(!drawn.stated.contains(TextStated::LETTER_SPACING));
        assert_eq!(drawn.letter_spacing, slot.letter_spacing);
        assert_eq!(&*drawn.family, "Body Sans");
        assert_eq!(drawn.weight, t.body.weight);
        assert_eq!(
            drawn.stated,
            TextStated::SIZE_PX | TextStated::FAMILY | TextStated::COLOR | TextStated::WEIGHT
        );
    }

    #[test]
    fn text_rendering_constructor_and_default() {
        let d = TextRendering::default();
        assert_eq!(d, TextRendering::new(None, None, None, None, None));
        let r = TextRendering::new(
            Some(Antialiasing::Subpixel),
            Some(FontHinting::Slight),
            Some(SubpixelOrder::Rgb),
            None,
            Some(TextCoverage::Linear),
        );
        assert_eq!(r.antialiasing, Some(Antialiasing::Subpixel));
        assert_eq!(r.hinting, Some(FontHinting::Slight));
        assert_eq!(r.subpixel_order, Some(SubpixelOrder::Rgb));
        assert_eq!(r.smoothing, None);
        assert_eq!(r.coverage, Some(TextCoverage::Linear));
    }

    /// GNOME and KDE lay a glyph's coverage as it is (gnome-rows.md GN-90; kde-more.md K1285,
    /// K1286); WinUI corrects it as DirectWrite does for greyscale text (windows-rows.md W-42).
    /// The other presets state nothing.
    #[test]
    fn the_coverage_is_stated_where_it_was_measured() {
        let winui = TextCoverage::DirectWrite {
            gamma_level: 1800,
            contrast_level: 100,
        };
        for preset in Preset::ALL {
            let want = match preset {
                Preset::Adwaita | Preset::KdeBreeze => Some(TextCoverage::Linear),
                Preset::Windows11 => Some(winui),
                _ => None,
            };
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let rendering = Theme::preset(*preset).resolve(&ctx).typography.rendering;
                assert_eq!(rendering.coverage, want, "{preset:?}");
            }
        }
    }

    /// WinUI draws its text greyscale though ClearType is on (windows-rows.md W-42, W-31), so
    /// windows-11 states it and nothing else of the rendering but the coverage. Without the
    /// statement a toolkit keeps its own mode, which is LCD colours where the system asks for them.
    #[test]
    fn windows_text_is_greyscale() {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let rendering = Theme::preset(Preset::Windows11)
                .resolve(&ctx)
                .typography
                .rendering;
            assert_eq!(
                rendering,
                TextRendering::new(
                    Some(Antialiasing::Grayscale),
                    None,
                    None,
                    None,
                    rendering.coverage
                )
            );
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_coverage_serialises_by_its_name_and_levels() -> Result<(), serde_json::Error> {
        assert_eq!(
            serde_json::to_value(TextCoverage::Linear)?,
            serde_json::json!("linear")
        );
        assert_eq!(
            serde_json::to_value(TextCoverage::DirectWrite {
                gamma_level: 1800,
                contrast_level: 100,
            })?,
            serde_json::json!({ "direct_write": { "gamma_level": 1800, "contrast_level": 100 } })
        );
        Ok(())
    }
}
