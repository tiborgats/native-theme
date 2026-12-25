//! The direction flag Qt draws on the caret in a line of both directions
//! (`caret.direction_mark` [`CaretDirectionMark::QtFlag`], kde-more.md
//! K808): one caret at every position, standing where the text before it
//! ends, a flag at its top pointing the way that text runs.

use std::any::Any;

use iced_core::renderer::{self, Quad};
use iced_core::text;
use iced_core::{Color, Rectangle};
use iced_widget::graphics::text as graphics;
use native_theme::CaretDirectionMark;
use unicode_segmentation::UnicodeSegmentation;

use crate::opacity::ink;

/// The flag's device pixels toward the right at scale 1, from the stem's
/// column `s` and its top row `t`: each row's offset from `t` and its
/// columns' offsets from `s`, inclusive (K808: a hollow `>` 2 px beyond
/// the stem). Toward the left, its mirror.
const AT_1: &[(i16, i16, i16)] = &[(1, 1, 1), (2, 2, 2), (3, 1, 1)];

/// Toward the right at scale 2, the stem 2 device pixels wide: a filled
/// wedge 3 px beyond it (K808).
const RIGHT_AT_2: &[(i16, i16, i16)] = &[
    (-1, -1, 0),
    (0, -1, 1),
    (1, 0, 2),
    (2, 0, 3),
    (3, 0, 4),
    (4, 0, 4),
    (5, 0, 3),
    (6, 0, 2),
    (7, -1, 1),
    (8, -1, 1),
];

/// Toward the left at scale 2: a hollow `<` 4 px beyond the stem (K808).
const LEFT_AT_2: &[(i16, i16, i16)] = &[
    (-1, 0, 0),
    (0, -1, 1),
    (1, -2, 1),
    (2, -3, -2),
    (2, 0, 1),
    (3, -4, -3),
    (3, 0, 1),
    (4, -4, -3),
    (4, 0, 1),
    (5, -3, -2),
    (5, 0, 1),
    (6, -2, 1),
    (7, -1, 1),
];

/// Where the caret before grapheme `index` of `paragraph`'s first line
/// stands, and whether its flag points left, under
/// [`CaretDirectionMark::QtFlag`]: the line holding glyphs of both
/// directions (as shaped, cosmic-text's bidirectional levels), the caret
/// at the end of the character before it, its right edge where that runs
/// left to right and its left edge where it runs right to left, the flag
/// pointing its way; at the line's start, where its first character
/// begins, its way (K808, `abc אבג` at positions 0 to 7). `None` where the
/// line runs one way (K808 read Latin alone with no flag; a line wholly
/// right to left was not measured), where the paragraph is not iced's own,
/// or where `mark` states no flag. The place is from the line's start.
pub(crate) fn caret_flag<P: text::Paragraph + 'static>(
    mark: Option<CaretDirectionMark>,
    paragraph: &P,
    index: usize,
) -> Option<(f32, bool)> {
    if mark != Some(CaretDirectionMark::QtFlag) {
        return None;
    }
    let any: &dyn Any = paragraph;
    let paragraph = any.downcast_ref::<graphics::Paragraph>()?;
    let run = paragraph.buffer().layout_runs().next()?;
    let glyphs = run.glyphs;
    let both = glyphs.iter().any(|glyph| glyph.level.is_rtl())
        && glyphs.iter().any(|glyph| glyph.level.is_ltr());
    if !both {
        return None;
    }
    let byte = match run.text.grapheme_indices(true).nth(index) {
        Some((byte, _)) => byte,
        None => run.text.len(),
    };
    let (target, after) = match run.text.get(..byte)?.char_indices().next_back() {
        Some((at, _)) => (at, true),
        None => (0, false),
    };
    let glyph = glyphs
        .iter()
        .find(|glyph| glyph.start <= target && target < glyph.end)?;
    let left = glyph.level.is_rtl();
    Some((edge(glyph, after, left), left))
}

/// Where the caret at byte `column` of `line`, a line of a multi-line
/// area, stands, and whether its flag points left, under
/// [`CaretDirectionMark::QtFlag`]: as [`caret_flag`] places it, the
/// directions found by Unicode's bidirectional algorithm over `line`, its
/// paragraph's direction from its first strong character as cosmic-text
/// takes it, and the place from the paragraph `lay` gives, `line` laid as
/// the area lays it, from the line's start; `lay` is called only for a
/// line of both directions. `None` where the line runs one way, where it
/// wraps (K808 read a single line), where the paragraph is not iced's own
/// or where `mark` states no flag.
pub(crate) fn line_caret_flag<P: text::Paragraph + 'static>(
    mark: Option<CaretDirectionMark>,
    line: &str,
    column: usize,
    lay: impl FnOnce() -> P,
) -> Option<(f32, bool)> {
    if mark != Some(CaretDirectionMark::QtFlag) {
        return None;
    }
    let levels = unicode_bidi::BidiInfo::new(line, None).levels;
    let level = |at: usize| levels.get(at).copied();
    let both = line
        .char_indices()
        .any(|(at, _)| level(at).is_some_and(|level| level.is_rtl()))
        && line
            .char_indices()
            .any(|(at, _)| level(at).is_some_and(|level| level.is_ltr()));
    if !both {
        return None;
    }
    let (target, after) = match line.get(..column)?.char_indices().next_back() {
        Some((at, _)) => (at, true),
        None => (0, false),
    };
    let left = level(target)?.is_rtl();
    let paragraph = lay();
    let any: &dyn Any = &paragraph;
    let paragraph = any.downcast_ref::<graphics::Paragraph>()?;
    let mut runs = paragraph.buffer().layout_runs();
    let run = runs.next()?;
    if runs.next().is_some() {
        return None;
    }
    let glyph = run
        .glyphs
        .iter()
        .find(|glyph| glyph.start <= target && target < glyph.end)?;
    Some((edge(glyph, after, left), left))
}

/// The edge of `glyph` the caret stands at, from the line's start: where
/// the character before the caret ends (`after`), its right edge where it
/// runs left to right and its left edge where it runs right to left
/// (`left`); before the line's first character, where it begins.
fn edge(glyph: &graphics::cosmic_text::LayoutGlyph, after: bool, left: bool) -> f32 {
    let x = glyph.x + glyph.x_offset * glyph.font_size;
    if after == left { x } else { x + glyph.w }
}

/// Draws the flag on `stem`, the caret's bar, pointing left where `left`,
/// in `color`, at `scale` device pixels a logical one: K808's pixels at
/// scales 1 and 2, none at another scale, which K808 did not measure.
pub(crate) fn draw_flag<Renderer: renderer::Renderer>(
    renderer: &mut Renderer,
    stem: Rectangle,
    left: bool,
    color: Color,
    scale: f32,
) {
    let (rows, mirrored): (&[(i16, i16, i16)], bool) = if scale == 1.0 {
        (AT_1, left)
    } else if scale == 2.0 {
        (if left { LEFT_AT_2 } else { RIGHT_AT_2 }, false)
    } else {
        return;
    };
    let pixel = 1.0 / scale;
    let (s, t) = ((stem.x * scale).round(), (stem.y * scale).round());
    for &(row, from, to) in rows {
        let (row, from, to) = (f32::from(row), f32::from(from), f32::from(to));
        let (from, to) = if mirrored { (-to, -from) } else { (from, to) };
        renderer.fill_quad(
            Quad {
                bounds: Rectangle {
                    x: (s + from) * pixel,
                    y: (t + row) * pixel,
                    width: (to - from + 1.0) * pixel,
                    height: pixel,
                },
                ..Quad::default()
            },
            ink(color),
        );
    }
}
