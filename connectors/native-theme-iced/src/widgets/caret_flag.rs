//! The direction flag Qt draws on the caret in a line of both directions
//! (`caret.direction_mark` [`CaretDirectionMark::QtFlag`], kde-more.md
//! K808): one caret at every position, standing where the text before it
//! ends, a flag at its top pointing against the paragraph's direction only
//! where the characters on both sides of the caret are resolved against
//! it, else the paragraph's way, at the text's end the way of the text
//! before it (K1031, [`points_left`]); a wrapped paragraph is flagged as
//! on one line.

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
/// left to right and its left edge where it runs right to left; at the
/// line's start, where its first character begins (K808, `abc אבג` at
/// positions 0 to 7). The flag points as [`points_left`] reads K1031.
/// `None` where the line runs one way (K808 read Latin alone with no
/// flag; a line wholly right to left was not measured), where the
/// paragraph is not iced's own, or where `mark` states no flag. The place
/// is from the line's start.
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
    let glyph_at = |at: usize| {
        glyphs
            .iter()
            .find(|glyph| glyph.start <= at && at < glyph.end)
    };
    let before = run.text.get(..byte)?.char_indices().next_back();
    let (target, after) = match before {
        Some((at, _)) => (at, true),
        None => (0, false),
    };
    let glyph = glyph_at(target)?;
    let rtl_of = |at: usize| glyph_at(at).map(|glyph| glyph.level.is_rtl());
    let left = points_left(
        run.rtl,
        before.and_then(|(at, _)| rtl_of(at)),
        (byte < run.text.len()).then(|| rtl_of(byte)).flatten(),
    );
    Some((edge(glyph, after, glyph.level.is_rtl()), left))
}

/// A caret's flag in a line of a multi-line area ([`line_caret_flag`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LineFlag {
    /// Where the caret's stem stands, from the start of its visual line.
    pub(crate) x: f32,
    /// Whether the flag points left.
    pub(crate) left: bool,
    /// How far below the visual line iced stands its caret on the caret's
    /// own lies (above where less than 0).
    pub(crate) below: f32,
}

/// Where the caret at byte `column` of `line`, a line of a multi-line
/// area, stands, and whether its flag points left, under
/// [`CaretDirectionMark::QtFlag`]: as [`caret_flag`] places it, the
/// directions found by Unicode's bidirectional algorithm over `line`, its
/// paragraph's direction from its first strong character as cosmic-text
/// takes it, and the place from the paragraph `lay` gives, `line` laid as
/// the area lays it, from the start of the visual line that holds the
/// character before the caret; `lay` is called only for a line holding a
/// right-to-left character. A line that wraps flags its caret as the same
/// line unwrapped does (K1031: 159 of 160 positions; K1094), the caret on
/// the visual line where the text before it ends, but where a visual line
/// starts, on that line ([`wrapped_x`], K1093); iced's own caret, at `iced_x` from its visual
/// line's start, telling which line iced stands it on ([`iced_line`]).
/// `None` where the line holds no right-to-left character (K808 read
/// Latin alone with no flag; a wholly Hebrew paragraph wrapped is flagged
/// at its breaks, K1094), where the paragraph is not iced's own or where
/// `mark` states no flag.
pub(crate) fn line_caret_flag<P: text::Paragraph + 'static>(
    mark: Option<CaretDirectionMark>,
    line: &str,
    column: usize,
    iced_x: f32,
    lay: impl FnOnce() -> P,
) -> Option<LineFlag> {
    if mark != Some(CaretDirectionMark::QtFlag) {
        return None;
    }
    let info = unicode_bidi::BidiInfo::new(line, None);
    let level = |at: usize| info.levels.get(at).copied();
    if !(line.char_indices()).any(|(at, _)| level(at).is_some_and(|level| level.is_rtl())) {
        return None;
    }
    let rtl = info.paragraphs.first()?.level.is_rtl();
    let before = line.get(..column)?.char_indices().next_back();
    let rtl_of = |at: usize| level(at).map(|level| level.is_rtl());
    let left = points_left(
        rtl,
        before.and_then(|(at, _)| rtl_of(at)),
        (column < line.len()).then(|| rtl_of(column)).flatten(),
    );
    let paragraph = lay();
    let any: &dyn Any = &paragraph;
    let paragraph = any.downcast_ref::<graphics::Paragraph>()?;
    let runs: Vec<_> = paragraph.buffer().layout_runs().collect();
    let laid = |at: usize| {
        runs.iter().enumerate().find_map(|(index, run)| {
            (run.glyphs.iter())
                .find(|glyph| glyph.start <= at && at < glyph.end)
                .map(|glyph| (index, glyph))
        })
    };
    // At the end of the last character before the caret that is laid
    // (cosmic-text lays no glyph for the space a line wraps at).
    let (target, (ours, glyph), after) = match before {
        Some(_) => (line.get(..column)?.char_indices().rev())
            .find_map(|(at, _)| laid(at).map(|found| (at, found, true)))?,
        None => (0, laid(0)?, false),
    };
    let iced = iced_line(&runs, column, iced_x)?;
    let (ours, x) = match (before, laid(column)) {
        // The caret where a later visual line starts: on that line
        // ([`wrapped_x`]).
        (Some((space, _)), Some((next, start))) if next > ours => {
            let x = wrapped_x(
                rtl,
                (rtl_of(space)?, rtl_of(column)?),
                start,
                runs.get(next)?,
                paragraph.buffer().size().0?,
            );
            (next, x)
        }
        _ => (ours, edge(glyph, after, rtl_of(target)?)),
    };
    Some(LineFlag {
        x,
        left,
        below: runs.get(ours)?.line_top - runs.get(iced)?.line_top,
    })
}

/// Where the caret at `start`, the first character of `run`, a visual
/// line a paragraph (right to left where `rtl`) wraps onto, stands, from
/// the line's start, as Qt draws it (K1093; only there, never at the
/// end of the line before): the space the line before ends at and
/// `start` resolved right to left or not (`directions`); `width` the
/// line's full width, the paragraph's wrap width. Where the space takes
/// the next word's direction, at the start of that word's run, the left
/// end of a left-to-right run, the right end of a right-to-left one;
/// where it takes the paragraph's and the next word goes against it, in a
/// left-to-right paragraph at the line's full width, past its text, in a
/// right-to-left one at the line's right text end.
fn wrapped_x(
    rtl: bool,
    directions: (bool, bool),
    start: &graphics::cosmic_text::LayoutGlyph,
    run: &graphics::cosmic_text::LayoutRun<'_>,
    width: f32,
) -> f32 {
    let (space, next) = directions;
    if space == next {
        edge(start, false, next)
    } else if !rtl {
        width
    } else {
        (run.glyphs.iter())
            .map(|glyph| glyph.x + glyph.w)
            .fold(0.0, f32::max)
    }
}

/// Whether a caret's flag points left (kde-more.md K1031): against the
/// paragraph's direction (`rtl`: right to left) only where the characters
/// on both sides of the caret are resolved against it (`before` and
/// `after`, each `Some(true)` for one resolved right to left: a letter its
/// own direction, a space between two letters of one direction theirs,
/// any other space the paragraph's), else the paragraph's way; at the
/// text's end the way of the text before it (K808: left after `abc אבג`).
fn points_left(rtl: bool, before: Option<bool>, after: Option<bool>) -> bool {
    match (before, after) {
        (Some(before), None) => before,
        (Some(before), Some(after)) if before != rtl && after != rtl => !rtl,
        _ => rtl,
    }
}

/// The visual line of `runs`, a line of glyphs laid as iced lays it, that
/// iced stands its caret at byte `index` on (iced_graphics 0.14.0
/// `src/text/editor.rs`, `Editor::selection`'s caret): the line before
/// the first whose first glyph starts past `index`, else the first whose
/// last glyph ends past it, or at it where the cursor leans back, else
/// the last line. Where the cursor's lean, which iced keeps to itself,
/// gives two lines, the one where iced's caret stands nearer `iced_x` from
/// the line's start, by the offset iced counts on it. `None` where a line
/// holds no glyph, which a line of both directions never lays.
fn iced_line(
    runs: &[graphics::cosmic_text::LayoutRun<'_>],
    index: usize,
    iced_x: f32,
) -> Option<usize> {
    let pick = |leans_back: bool| -> Option<(usize, f32)> {
        for (line, run) in runs.iter().enumerate() {
            let (first, last) = (run.glyphs.first()?, run.glyphs.last()?);
            if first.start > index {
                let before = line.checked_sub(1)?;
                return Some((before, runs.get(before)?.line_w));
            }
            if index < last.end || (leans_back && index == last.end) {
                let offset = (run.glyphs.iter())
                    .take_while(|glyph| index > glyph.start)
                    .map(|glyph| glyph.w)
                    .sum();
                return Some((line, offset));
            }
        }
        let last = runs.len().checked_sub(1)?;
        Some((last, runs.get(last)?.line_w))
    };
    let (back, on) = (pick(true)?, pick(false)?);
    Some(if (back.1 - iced_x).abs() <= (on.1 - iced_x).abs() {
        back.0
    } else {
        on.0
    })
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
