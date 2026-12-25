//! Rich text: the inline code, the list markers and the block quotes a text
//! view draws in a document, such as one from Markdown (backlog 5481).

use super::WidgetOrigin;
use crate::layout::TitleAlign;
use crate::style::{PartStyle, TextStyle};

/// How a rich-text document lays its list markers by its font, its levels
/// and its direction ([`RichTextWidget::layout`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum RichTextLayout {
    /// Qt's `QTextDocument` as a `QTextBrowser` lays Markdown (Qt 6.12.1,
    /// the style `breeze`; kde-more.md K743 to K746, K792 to K796):
    ///
    /// * **A marker's end.** A list item's marker ends one space before its
    ///   text: at the item text's start less the whole advance of a space in
    ///   the item's font ([`marker_end`](Self::marker_end); Qt's integer
    ///   `QFontMetrics::horizontalAdvance(u' ')`, which
    ///   `fonts::qt_space_advance` gives, feature `text-width`, K258). A
    ///   bullet's last ink stands there (K793: 42 of 42 discs, gaps 2 to 8
    ///   at fonts of 8 to 24 pt and Cantarell 8); a number is right-aligned
    ///   against it, starting its own whole advance before it
    ///   ([`number_start`](Self::number_start); K792: 284 of 284 exact fits,
    ///   "1." to "102.", at the same fonts). That advance is the number and
    ///   its mark as one text, its advance in 1/64 px (`fonts::qt_advance`)
    ///   rounded to the nearest whole pixel, the half up (K792: the one half
    ///   read, 15.5 of "10." and "11." at 8 pt, gives 16; a half rounded
    ///   to an even number, which would give 16 there too, was not told
    ///   apart). A number wider than the room before its text runs out of
    ///   the view on the left and is cut there (K792).
    /// * **A bullet's size** at the item's font: a third of the font height,
    ///   rounded down ([`bullet_size`](Self::bullet_size); K793: 4 to 14
    ///   logical pixels at font heights 13 to 43, scales 1 and 2). The font
    ///   height is Qt's `QFontMetrics::height`, the face's ascent and
    ///   descent at the size each rounded to a whole pixel, halves up, and
    ///   summed (K173; `fonts::qt_font_height` gives it, feature
    ///   `text-width`), not the text line Qt lays the item's line at
    ///   (`QTextLine::height`, one more at some sizes: 24 against 23 at
    ///   Noto Sans 13 pt, where a third of the line would give 8 and the
    ///   disc is 7). The bullet's stated [`min_size`](PartStyle::min_size)
    ///   is that size at the font it was read with, and under another font
    ///   this rule gives it.
    /// * **Right to left.** A block lays in its own text's direction, not the
    ///   application's: a Latin document under a right-to-left application
    ///   stays left to right (K794). A right-to-left block's markers stand
    ///   right of its text; a number starts one space after the line's end
    ///   as laid from its start rounded to a whole logical pixel, halves up
    ///   ([`right_to_left_number_start`](Self::right_to_left_number_start);
    ///   K795: 24 of 24 exact fits at scale 1, 18 of 18 at 2, light and
    ///   dark), its text drawn right to left (".1"). A right-to-left bullet's
    ///   ink starts one space after the line's glyphs, from their left end
    ///   rounded to a whole logical pixel, halves up, as a number does, at
    ///   the first device column
    ///   [`right_to_left_bullet_column`](Self::right_to_left_bullet_column)
    ///   gives (K1017, probe Q46: 1600 of 1600 blocks, mixed-direction texts
    ///   among them, which K794, K841 and K885 read without a rule). The
    ///   glyphs' left end is their right end less the line's advance, which
    ///   is the start of the text only where its first character is a
    ///   right-to-left one. A block whose first strong character is Latin
    ///   lays left to right, its bullet on the left (K1019). A quote keeps
    ///   its margins on both sides. Arabic is laid as Hebrew (K842).
    /// * **Levels.** Each level of a nested list indents its items' text by
    ///   [`list_indent`](RichTextWidget::list_indent) more, the markers
    ///   following their text; every bulleted level draws the same bullet,
    ///   and a nested numbered list counts from 1 again; a nested quote adds
    ///   the quote's left margin once per level, its right margin the same at
    ///   every level (K796: three levels of each, light and dark, scales 1
    ///   and 2; K839, probe Q37: five levels of bullets and numbers, every
    ///   bulleted level a disc). A list inside a quote indents its text by
    ///   the quote's margin and the list's indent together, its markers as
    ///   outside a quote, and nothing is drawn for the quote (K840).
    /// * **A bullet's height.** A left-to-right bullet is centred on its
    ///   line's box (K843, probe Q37: rows 6 to 11 of an 18 px line at
    ///   Noto Sans 10 pt).
    ///
    /// * **Blocks.** Every block, a paragraph or a list item, has the same
    ///   margin above and below, a half of the font's size in logical pixels
    ///   (its [`size_px`](TextStyle::size_px)) rounded down
    ///   ([`block_spacing`](Self::block_spacing)), and two blocks stand one
    ///   margin apart, not the two margins' sum, line box to line box: item
    ///   to item, an item's first paragraph to its next (a block of its own
    ///   outside the list, its text at the item text's x), the paragraph
    ///   before a list to its first item and its last item to the paragraph
    ///   after, and into and out of a nested level alike, a list adding
    ///   nothing at its start or end; the document's first top margin and
    ///   last bottom margin are not laid, its margin standing there; a loose
    ///   list (blank lines between its items) is laid as a tight one
    ///   (kde-more.md K797 to K801, probe Q36: Noto Sans 8, 10, 13, 14, 16,
    ///   20 and 24 pt, 7 of 7 sizes, light at scale 1; 10 and 14 pt also
    ///   dark and at scale 2). A heading and a fenced code block have no
    ///   margins of their own: the paragraphs' margin stands between them
    ///   and a paragraph (K834, K835, probe Q37).
    /// * **Inline formats** (K837, probe Q37, scales 1 and 2, light and
    ///   dark): bold is weight 700; inline code has no fill (K837, K192). A
    ///   strike-out is drawn in the text's colour at the face's strike-out
    ///   position above the baseline (K837, the rich-text document at Noto
    ///   Sans 10 pt: one device row at 1, row 13 at the baseline 17.89, the
    ///   position 4.63). That position is Qt's, a third of the face's ascent
    ///   at its whole pixel size, not the face's own OS/2 strike-out position
    ///   (K1006, probe Q45: 16 families at 7 to 36 pt, 187 of 187 face sizes,
    ///   light and dark at 1 and 2). The strike is a band centred on the
    ///   device y `S × (baseline − position)`, `S × w` device pixels high, `S` the scale and `w` Qt's line width of the face
    ///   (`QFontMetricsF::lineWidth`), the position and the width those of
    ///   the face that draws the letters, a fallback face's where one does
    ///   (K1034, probe Q46: 16 faces at 7 to 36 pt, at 1, 1.25, 1.5 and 2).
    ///   At 1.25, 1.5 and 2 the band is antialiased, each device row covered
    ///   by its overlap with the band, whatever the text's antialiasing hint
    ///   (every image read). At 1 it is drawn solid on the rows whose centre
    ///   lies below its top and not below its bottom where the text is not
    ///   antialiased (712 of 712 images), and by coverage where it is (695
    ///   of 701; the 6 others a sliver of 1/96 px under the band's edge not
    ///   drawn, a threshold not settled).
    /// * **A task's mark** (K838, probe Q37, a redraw exact at 1 and 2, light
    ///   and dark): the [`task_box`](RichTextWidget::task_box) is four lines
    ///   one device pixel thick at every scale, not joined at the corners,
    ///   centred on the item's first line; an unchecked box is empty, a
    ///   checked one holds an X, two diagonals through the box's centre to 3
    ///   from it each way, a pen of 2 logical pixels with square caps, in the
    ///   text's colour. The item's text is at the list's indent, 40.
    ///
    /// A line ending in a "4" is one pixel wider than its advance at Noto Sans
    /// 8 and 10 pt (K795) as the 4's right bearing is −1 there (K1018).
    ///
    /// Not measured: a bullet's height at other fonts than K843's, the
    /// exact threshold of the right-to-left bullet's rounding (K1017), and
    /// the margins of quotes
    /// and items of more than one line, fonts other than Noto Sans, a
    /// logical dpi other than 96 and
    /// fractional point sizes, where the size at 96 dpi and Qt's whole
    /// pixel size of it give two margins (8.7 pt: 11.6 px gives 5, 12 px
    /// gives 6) (K797, K798).
    QTextDocument,
}

/// What a right-to-left bullet's device edge gains before it is rounded
/// down: kde-more.md K1017 (fitted, probe Q46): 1/128 device px, which mends
/// the 4 of 1600 edges whose fraction is 127/128 while the hits reach 63/64;
/// the threshold lies between the two, not pinned.
const RIGHT_TO_LEFT_BULLET_NUDGE: f64 = 1.0 / 128.0;

impl RichTextLayout {
    /// Where a list item's marker ends, left to right: `text_start`, the
    /// item text's logical x, less `space_advance`, the whole advance of a
    /// space in the item's font (`fonts::qt_space_advance`, feature
    /// `text-width`).
    #[must_use]
    pub fn marker_end(self, text_start: f32, space_advance: f32) -> f32 {
        match self {
            Self::QTextDocument => text_start - space_advance,
        }
    }

    /// Where a numbered item's number starts, left to right: its
    /// [`marker_end`](Self::marker_end) less `number_advance`, the number's
    /// own whole advance ("1." as one text: `fonts::qt_advance`'s 1/64 px
    /// rounded to the nearest whole pixel, the half up, K792).
    #[must_use]
    pub fn number_start(self, text_start: f32, space_advance: f32, number_advance: f32) -> f32 {
        match self {
            Self::QTextDocument => self.marker_end(text_start, space_advance) - number_advance,
        }
    }

    /// Where a numbered item's number starts in a right-to-left block:
    /// `line_start`, the logical x of the line's left end as laid, rounded
    /// to a whole number, halves up, plus `line_width`, the line's natural
    /// width, plus `space_advance`, the whole advance of a space in the
    /// item's font.
    #[must_use]
    pub fn right_to_left_number_start(
        self,
        line_start: f32,
        line_width: f32,
        space_advance: f32,
    ) -> f32 {
        match self {
            Self::QTextDocument => (line_start + 0.5).floor() + line_width + space_advance,
        }
    }

    /// The first device column of a right-to-left bullet's ink:
    /// [`right_to_left_number_start`](Self::right_to_left_number_start) of
    /// `glyphs_left`, the logical x of the left end of the line's glyphs
    /// (their right end less the line's `horizontalAdvance`), of
    /// `natural_width` and of `space_advance`, times `scale`, plus
    /// 1/128 device px, rounded down (K1017, probe Q46: 1600
    /// of 1600 right-to-left blocks in view, Hebrew alone and mixed with
    /// digits and Latin, nine fonts, scales 1, 1.25, 1.5 and 2). The natural
    /// width is the line's advance plus the room the last character in the
    /// text's order reaches past it, `max(0, −right bearing)` (K1018).
    #[must_use]
    pub fn right_to_left_bullet_column(
        self,
        glyphs_left: f32,
        natural_width: f32,
        space_advance: f32,
        scale: f32,
    ) -> f32 {
        match self {
            Self::QTextDocument => {
                let edge =
                    self.right_to_left_number_start(glyphs_left, natural_width, space_advance);
                (f64::from(scale) * f64::from(edge) + RIGHT_TO_LEFT_BULLET_NUDGE).floor() as f32
            }
        }
    }

    /// A bullet's width and height at an item font whose font height is
    /// `font_height` logical pixels (Qt's integer `QFontMetrics::height`,
    /// K173: `fonts::qt_font_height`, feature `text-width`), not its text
    /// line.
    #[must_use]
    pub fn bullet_size(self, font_height: f32) -> f32 {
        match self {
            Self::QTextDocument => (font_height / 3.0).floor(),
        }
    }

    /// The space between two blocks' line boxes at a font of `size_px`
    /// logical pixels, the theme's [`size_px`](TextStyle::size_px) of the
    /// document's font (measured at whole pixel sizes only, K798).
    #[must_use]
    pub fn block_spacing(self, size_px: f32) -> f32 {
        match self {
            Self::QTextDocument => (size_px / 2.0).floor(),
        }
    }
}

/// The look of a rich-text document's own elements, as a text view draws
/// them: inline code, a list's markers, a block quote, the headings, a rule,
/// a table, a link and a task's box. The document's
/// plain text is the view's text, as elsewhere; this widget holds what
/// differs from it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct RichTextWidget {
    /// Native or synthesized. Where a preset states no part of the widget,
    /// it has not read its platform for it yet, and `Native` says nothing
    /// there.
    pub origin: WidgetOrigin,
    /// Inline code's box round its text: its fill, its line and its corners.
    pub code: PartStyle,
    /// Inline code's text.
    pub code_label: TextStyle,
    /// A bulleted list item's marker: its fill, its size (`min_size`) and
    /// its corners, centred on the item's first line,
    /// [`bullet_gap`](Self::bullet_gap) before the item's text.
    pub bullet: PartStyle,
    /// A numbered list item's marker, its number and the mark after it
    /// ("1."), as text.
    pub number: TextStyle,
    /// Where a numbered list's markers stand in their column, before the
    /// item's text; `None` where no source states it.
    pub number_align: Option<TitleAlign>,
    /// How far each level of a list indents its items' text from the edge
    /// of the document's text, in logical pixels; `None` where no source
    /// states it.
    pub list_indent: Option<f32>,
    /// The distance from a bullet's trailing edge to its item's text, in
    /// logical pixels; `None` where no source states it.
    pub bullet_gap: Option<f32>,
    /// A block quote's box: its distance from the edges of the document's
    /// text (`margin`), its line and its fill.
    pub quote: PartStyle,
    /// A block quote's text.
    pub quote_label: TextStyle,
    /// How the markers follow the font, the levels and the direction;
    /// `None` where no source states it (the toolkit's own).
    pub layout: Option<RichTextLayout>,
    /// The space between two blocks (paragraphs and list items) at the
    /// theme's body font, in logical pixels; `None` where no source states
    /// it. Under another font [`layout`](Self::layout)'s rule gives it
    /// ([`RichTextLayout::block_spacing`]). A connector lays a list of its
    /// own only where the theme states this spacing as well as the list's
    /// look (the bullet, the number, the indent or the gap); where this is
    /// `None` it draws its toolkit's own list unchanged. No preset states a
    /// list's look without it.
    pub block_spacing: Option<f32>,
    /// The headings of levels 1 to 6, in order: each its size, its weight
    /// and its line height, read at the theme's body font, the one they were
    /// stated with; a level that states nothing is the toolkit's own.
    pub headings: [TextStyle; 6],
    /// A horizontal rule: a block one body line high, with no margins, its
    /// line (`fill`, its thickness `min_size[1]` equal to `max_size[1]`)
    /// across the text's width, centred on the block's middle.
    pub rule: PartStyle,
    /// A table's outer lines (`stroke`, each side its own).
    pub table: PartStyle,
    /// A table cell: its padding and its trailing and bottom lines
    /// (`stroke`); the table's own lines are drawn over the last ones.
    pub table_cell: PartStyle,
    /// A header cell's text.
    pub table_header: TextStyle,
    /// A link's text in a document.
    pub link: TextStyle,
    /// A task list item's box, before the item's text: its size
    /// (`min_size`), its line and its `margin` before the text.
    pub task_box: PartStyle,
}

impl RichTextWidget {
    /// A rich-text widget of these parts, no metric stated.
    pub(crate) fn new(
        origin: WidgetOrigin,
        code: PartStyle,
        code_label: TextStyle,
        bullet: PartStyle,
        number: TextStyle,
        quote: PartStyle,
        quote_label: TextStyle,
    ) -> Self {
        Self {
            origin,
            code,
            code_label,
            bullet,
            number,
            number_align: None,
            list_indent: None,
            bullet_gap: None,
            quote,
            quote_label,
            layout: None,
            block_spacing: None,
            headings: Default::default(),
            rule: PartStyle::default(),
            table: PartStyle::default(),
            table_cell: PartStyle::default(),
            table_header: TextStyle::default(),
            link: TextStyle::default(),
            task_box: PartStyle::default(),
        }
    }

    /// A rich-text widget that states nothing: every part empty, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            PartStyle::default(),
            TextStyle::default(),
            PartStyle::default(),
            TextStyle::default(),
            PartStyle::default(),
            TextStyle::default(),
        )
    }

    /// Whether the rich text is the platform's own.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }
}
