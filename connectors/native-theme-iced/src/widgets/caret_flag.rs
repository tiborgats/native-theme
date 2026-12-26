//! The direction flag Qt draws on the caret in a line of both directions
//! and, in a text area, in a line holding any right-to-left character
//! (`caret.direction_mark` [`CaretDirectionMark::QtFlag`], kde-more.md
//! K808, K1094): one caret at every position, standing where the text before it
//! ends, a flag at its top pointing against the paragraph's direction only
//! where the characters on both sides of the caret are resolved against
//! it, else the paragraph's way, at the text's end the way of the text
//! before it (K1031, [`points_left`]); a wrapped paragraph is flagged as
//! on one line.

use std::any::Any;
use std::ops::Range;

use iced_core::renderer::{self, Quad};
use iced_core::text;
use iced_core::{Color, Point, Rectangle};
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
/// flag; a line wholly right to left K1094 read in a text area alone, so
/// a field's keeps iced's own caret), where the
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
/// the area lays it, from the left of the text box `width` wide, where the
/// area's editor stands its lines (a right-to-left line at the box's right
/// end); `lay` is called only for a line holding a
/// right-to-left character. A line that wraps flags its caret as the same
/// line unwrapped does (K1031: 159 of 160 positions; K1094), the caret on
/// the visual line where the text before it ends, but after the one space
/// a visual line starts at, on that line ([`wrapped_x`], K1093); at two
/// spaces, which K1093 did not read, whether cosmic-text lays the first at
/// the line before's end or neither, and after another character a line
/// wraps at that it lays no glyph for, where iced stands it. iced's own
/// caret, at `iced_x` from the box's left, tells which line iced stands it
/// on ([`iced_line`]).
/// `None` where the line holds no right-to-left character (K808 read
/// Latin alone with no flag; a wholly Hebrew paragraph is flagged, K1094),
/// where the paragraph is not iced's own or where `mark` states no flag.
pub(crate) fn line_caret_flag<P: text::Paragraph + 'static>(
    mark: Option<CaretDirectionMark>,
    line: &str,
    column: usize,
    (iced_x, width): (f32, f32),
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
    // iced lays a paragraph holding a right-to-left line again at its
    // widest line's width (iced_graphics 0.14.0 `src/text.rs`, `align`),
    // where cosmic-text stands a right-to-left line at the buffer's right
    // end; the area's editor lays its buffer `width` wide, unaligned
    // (`src/text/editor.rs`, `update`), so such a line stands that much
    // further right there.
    let shift = width - paragraph.buffer().size().0?;
    let moved = |index: usize| runs.get(index).map(|run| if run.rtl { shift } else { 0.0 });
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
    let unlaid = before.filter(|&(at, _)| at > target);
    // The last laid character, not a space itself, and the one space after
    // it alone (at two spaces cosmic-text may lay the first at the line's
    // end).
    let one_space = line
        .get(target..column)
        .map(|between| between.chars().count())
        == Some(2)
        && line
            .get(target..)
            .and_then(|rest| rest.chars().next())
            .is_some_and(|laid| !laid.is_whitespace());
    let (ours, x) = match (unlaid, laid(column)) {
        // The caret after the one space a later visual line starts at: on
        // that line ([`wrapped_x`]).
        (Some((space, ' ')), Some((next, start))) if next > ours && one_space => {
            let x = wrapped_x(
                rtl,
                (rtl_of(space)?, rtl_of(column)?),
                start,
                runs.get(next)?,
                width,
            );
            (next, x + moved(next)?)
        }
        // After another unlaid character, which K1093 did not read (two
        // spaces at a break): iced's own place.
        (Some(_), _) => (iced, iced_x),
        _ => (ours, edge(glyph, after, rtl_of(target)?) + moved(ours)?),
    };
    Some(LineFlag {
        x,
        left,
        below: runs.get(ours)?.line_top - runs.get(iced)?.line_top,
    })
}

/// What takes the caret to the end of a visual line that wraps
/// ([`qt_wrap_press`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum WrapMove {
    /// End, on the visual line the caret is shown on.
    End,
    /// End with a selection, from the cursor alone, on the visual line Qt
    /// shows it on ([`selection_line`]), the selection dropped (K1158 to
    /// K1162).
    SelectedEnd,
    /// A single press at this point of the text box, from its top left,
    /// before iced's editor takes it.
    Press(Point),
}

/// Where Qt puts the caret that `moved` takes to a visual line's end in
/// `line`, a line of a multi-line area that wraps at one space, the caret
/// at byte `column` (kde-more.md K1093, K1095), a point of the text box,
/// from its top left, at which a press places iced's editor's caret before
/// the space, and whether one step forward from there (`Motion::Left` in a
/// right-to-left paragraph, cosmic-text's next character there) takes it
/// over the space, as a point on the line the press is on stays in view
/// where the next line may not: End on the line stops before the space
/// (K1093); a press past the line's trailing end there in a left-to-right
/// paragraph, and in a right-to-left one, past its trailing (left) end,
/// after the space, at the next line's start (K1095). Under [`CaretDirectionMark::QtFlag`],
/// which states the rule (the mark's doc), in a line holding a
/// right-to-left character, laid as [`line_caret_flag`] lays it. For End,
/// iced's caret stands at `iced_x` from the box's left on the visual line
/// whose top is `top` from the box's, and the caret is shown `below` that
/// line ([`LineFlag::below`]; 0 where iced's own caret is shown); for End
/// with a selection, `column` is the cursor's, `top` the top of the line's
/// first visual line, and `iced_x` and `below` are not read; for a
/// press, `line` is the line under it, `top` its first visual line's top,
/// and `column`, `iced_x` and `below` are not read. The point is
/// in whole pixels, as iced's editor hands a press to cosmic-text, inside
/// the line's last laid character, at the middle of the half of it
/// cosmic-text's `Buffer::hit` takes to its end, and the place before the
/// space is checked by that hit on the line as laid. `None` in a line with no
/// right-to-left character, where iced's own End and press already stop
/// before the space (cosmic-text lays no glyph for it, and its End and a
/// press past the line's glyphs go to the last one's end); on the
/// paragraph's last visual line, but for End from a caret shown there,
/// where the line before wraps at one space, which goes to the paragraph's
/// end, where Qt's does (K1147 to K1149); at a line that wraps at another character
/// (a hyphen, two spaces), which K1093 did not read; a press elsewhere on
/// the line; and where the hit does not give the place.
pub(crate) fn qt_wrap_press<P: text::Paragraph + 'static>(
    mark: Option<CaretDirectionMark>,
    line: &str,
    column: usize,
    (iced_x, top, below, width): (f32, f32, f32, f32),
    moved: WrapMove,
    lay: impl FnOnce() -> P,
) -> Option<(usize, Point, bool)> {
    if mark != Some(CaretDirectionMark::QtFlag) {
        return None;
    }
    let info = unicode_bidi::BidiInfo::new(line, None);
    if !info.levels.iter().any(|level| level.is_rtl()) {
        return None;
    }
    let rtl = info.paragraphs.first()?.level.is_rtl();
    let paragraph = lay();
    let any: &dyn Any = &paragraph;
    let paragraph = any.downcast_ref::<graphics::Paragraph>()?;
    let buffer = paragraph.buffer();
    let runs: Vec<_> = buffer.layout_runs().collect();
    // As in [`line_caret_flag`]: the editor's right-to-left lines stand
    // this much further right than iced's paragraph lays them.
    let shift = width - buffer.size().0?;
    let shifted = |index: usize| runs.get(index).map(|run| if run.rtl { shift } else { 0.0 });
    let iced = match moved {
        WrapMove::End => iced_line(&runs, column, iced_x)?,
        WrapMove::SelectedEnd | WrapMove::Press(_) => 0,
    };
    let height = runs.get(iced)?.line_height;
    let lines = match moved {
        WrapMove::End => (below / height).round(),
        WrapMove::SelectedEnd => selection_line(&runs, column)? as f32,
        WrapMove::Press(at) => ((at.y - top) / height).floor(),
    };
    let wrapped = iced as f32 + lines;
    if !(wrapped.is_finite() && wrapped >= 0.0) {
        return None;
    }
    let wrapped = wrapped as usize;
    let below_it = wrapped.checked_add(1)?;
    // End from a caret shown on the paragraph's last visual line, which the
    // line before wraps onto at one space: the paragraph's end (K1147 to
    // K1149), where iced's own End from the place after the space (K1093's,
    // drawn there by the flag or by iced) goes elsewhere. The point is
    // checked by the hit.
    if matches!(moved, WrapMove::End | WrapMove::SelectedEnd) && runs.get(below_it).is_none() {
        let (before, run) = (runs.get(wrapped.checked_sub(1)?)?, runs.get(wrapped)?);
        let end = before.glyphs.iter().map(|glyph| glyph.end).max()?;
        let start = run.glyphs.iter().map(|glyph| glyph.start).min()?;
        let laid_last = line.get(..end).and_then(|laid| laid.chars().next_back());
        if line.get(end..start) != Some(" ") || laid_last.is_none_or(char::is_whitespace) {
            return None;
        }
        // Inside the paragraph's last character, in the half cosmic-text
        // takes to its end, as for the press below.
        let last = (run.glyphs.iter()).find(|glyph| glyph.end == line.len())?;
        let quarter = last.w / 4.0;
        let inside = if last.level.is_rtl() {
            quarter
        } else {
            last.w - quarter
        };
        let line_top = top + (wrapped as f32 - iced as f32) * height;
        let point = Point::new(
            (last.x + inside + shifted(wrapped)?).trunc(),
            (line_top + height / 2.0).trunc(),
        );
        let hit = buffer.hit(
            point.x - shifted(wrapped)?,
            run.line_top + point.y - line_top,
        )?;
        return (hit.line == 0 && hit.index == line.len()).then_some((line.len(), point, false));
    }
    let (run, next) = (runs.get(wrapped)?, runs.get(below_it)?);
    let end = run.glyphs.iter().map(|glyph| glyph.end).max()?;
    let start = next.glyphs.iter().map(|glyph| glyph.start).min()?;
    // One space alone: the line's last laid character is no space (at two
    // spaces cosmic-text may lay the first at the line's end).
    let laid_last = line.get(..end).and_then(|laid| laid.chars().next_back());
    if line.get(end..start) != Some(" ") || laid_last.is_none_or(char::is_whitespace) {
        return None;
    }
    let (left, right) = (run.glyphs.iter())
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(l, r), g| {
            (l.min(g.x), r.max(g.x + g.w))
        });
    let (target, step) = match moved {
        WrapMove::End | WrapMove::SelectedEnd => (end, false),
        WrapMove::Press(at) if !rtl && at.x > right + shifted(wrapped)? => (end, false),
        WrapMove::Press(at) if rtl && at.x < left + shifted(wrapped)? => (start, true),
        WrapMove::Press(_) => return None,
    };
    let glyph = (run.glyphs.iter()).find(|glyph| glyph.end == end)?;
    // cosmic-text puts a press on a glyph's right half after it where it
    // runs left to right, before it where it runs right to left.
    let right_half = !glyph.level.is_rtl();
    let quarter = glyph.w / 4.0;
    let inside = if right_half {
        glyph.w - quarter
    } else {
        quarter
    };
    let line_top = top + (wrapped as f32 - iced as f32) * height;
    let point = Point::new(
        (glyph.x + inside + shifted(wrapped)?).trunc(),
        (line_top + height / 2.0).trunc(),
    );
    let hit = buffer.hit(
        point.x - shifted(wrapped)?,
        run.line_top + point.y - line_top,
    )?;
    (hit.line == 0 && hit.index == end).then_some((target, point, step))
}

/// The visual lines of `paragraph`, a line of a multi-line area laid as
/// iced lays the editor's text, as cosmic-text lays them: an empty line
/// one, as the editor counts it (iced_graphics 0.14.0
/// `src/text/editor.rs`, `visual_lines_offset`). `None` where the paragraph
/// is not iced's own.
pub(crate) fn visual_lines<P: text::Paragraph + 'static>(
    paragraph: &P,
) -> Option<Vec<graphics::cosmic_text::LayoutRun<'_>>> {
    let any: &dyn Any = paragraph;
    let paragraph = any.downcast_ref::<graphics::Paragraph>()?;
    Some(paragraph.buffer().layout_runs().collect())
}

/// The visual line of `runs` ([`visual_lines`]) on which iced stands its
/// caret at byte `column`, `iced_x` from the line's left ([`iced_line`]);
/// the only one of a line laid on one.
pub(crate) fn caret_line(
    runs: &[graphics::cosmic_text::LayoutRun<'_>],
    column: usize,
    iced_x: f32,
) -> Option<usize> {
    if runs.len() == 1 {
        return Some(0);
    }
    iced_line(runs, column, iced_x)
}

/// The visual line of `runs` ([`visual_lines`]) on which Qt shows the
/// cursor at byte `column` of a selection: the last whose first character
/// stands at or before it, so that the place after a wrapped space is the
/// next line's start (K1162, as K1093 reads it for a caret). `None`
/// where a line holds no glyph.
fn selection_line(runs: &[graphics::cosmic_text::LayoutRun<'_>], column: usize) -> Option<usize> {
    let mut on = None;
    for (line, run) in runs.iter().enumerate() {
        let start = run.glyphs.iter().map(|glyph| glyph.start).min()?;
        if start <= column {
            on = Some(line);
        }
    }
    on
}

/// The first visual line of `runs` ([`visual_lines`]) on which iced
/// highlights the bytes `from..to` of the selection, a width over 0, as
/// its editor's selection lays its first rectangle (iced_graphics 0.14.0
/// `src/text/editor.rs`, `highlight_line`, `Editor::selection`); `None`
/// where it highlights none there. A visual line with no glyph highlights
/// nothing.
pub(crate) fn first_highlighted(
    runs: &[graphics::cosmic_text::LayoutRun<'_>],
    from: usize,
    to: usize,
) -> Option<usize> {
    runs.iter().position(|run| {
        let (Some(first), Some(last)) = (run.glyphs.first(), run.glyphs.last()) else {
            return false;
        };
        let (start, end) = (first.start, last.end);
        let range = start.max(from)..end.min(to);
        if range.is_empty() {
            return false;
        }
        if range.start == start && range.end == end {
            return run.line_w > 0.0;
        }
        // From the first glyph at or past the range's start, else, as
        // iced, from the line's first.
        let glyphs = match (run.glyphs.iter()).position(|glyph| range.start <= glyph.start) {
            Some(at) => run.glyphs.get(at..),
            None => Some(run.glyphs),
        };
        let Some(glyphs) = glyphs else {
            return false;
        };
        let width: f32 = (glyphs.iter())
            .take_while(|glyph| range.end > glyph.start)
            .map(|glyph| glyph.w)
            .sum();
        width > 0.0
    })
}

/// The bytes of `from..to` on the line laid in `runs` ([`visual_lines`])
/// that stand in a glyph iced's selection fills, in order, as its editor
/// lays each visual line's rectangle (iced_graphics 0.14.0
/// `src/text/editor.rs`, `highlight_line`): the whole visual line where the
/// range reaches from its first glyph's start to its last glyph's end (the
/// glyphs in visual order), else the glyphs from the first that starts at
/// or past the range's start (the line's first where none does) while they
/// start before its end; a rectangle of no width fills nothing.
pub(crate) fn filled_bytes(
    runs: &[graphics::cosmic_text::LayoutRun<'_>],
    from: usize,
    to: usize,
) -> Vec<Range<usize>> {
    let mut bytes: Vec<Range<usize>> = Vec::new();
    for run in runs {
        let (Some(first), Some(last)) = (run.glyphs.first(), run.glyphs.last()) else {
            continue;
        };
        let (start, end) = (first.start, last.end);
        let range = start.max(from)..end.min(to);
        if range.is_empty() {
            continue;
        }
        let glyphs = if range.start == start && range.end == end {
            if run.line_w <= 0.0 {
                continue;
            }
            run.glyphs
        } else {
            let at = (run.glyphs.iter())
                .position(|glyph| range.start <= glyph.start)
                .unwrap_or_default();
            let rest = run.glyphs.get(at..).unwrap_or_default();
            let taken = (rest.iter())
                .take_while(|glyph| range.end > glyph.start)
                .count();
            let glyphs = rest.get(..taken).unwrap_or_default();
            if glyphs.iter().map(|glyph| glyph.w).sum::<f32>() <= 0.0 {
                continue;
            }
            glyphs
        };
        for glyph in glyphs {
            let selected = glyph.start.max(from)..glyph.end.min(to);
            if !selected.is_empty() {
                bytes.push(selected);
            }
        }
    }
    bytes.sort_by_key(|range| range.start);
    let mut merged: Vec<Range<usize>> = Vec::with_capacity(bytes.len());
    for range in bytes {
        match merged.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => merged.push(range),
        }
    }
    merged
}

/// Where iced's highlight of the bytes `from..to` starts on `run`, from
/// the line's left, as its editor lays the rectangle (iced_graphics 0.14.0
/// `src/text/editor.rs`, `highlight_line`): at the line's left where it
/// covers the whole line or where no glyph stands at or past `from`, else
/// past the glyphs before the first one that does.
pub(crate) fn highlight_start(
    run: &graphics::cosmic_text::LayoutRun<'_>,
    from: usize,
    to: usize,
) -> f32 {
    let (Some(first), Some(last)) = (run.glyphs.first(), run.glyphs.last()) else {
        return 0.0;
    };
    let (start, end) = (first.start, last.end);
    let range = start.max(from)..end.min(to);
    if range.is_empty() || (range.start == start && range.end == end) {
        return 0.0;
    }
    let Some(before) = (run.glyphs.iter()).position(|glyph| range.start <= glyph.start) else {
        return 0.0;
    };
    run.glyphs.iter().take(before).map(|glyph| glyph.w).sum()
}

/// Where the caret at `start`, the first character of `run`, a visual
/// line a paragraph (right to left where `rtl`) wraps onto, stands, from
/// the left of the line as `run` lays it, as Qt draws it (K1093; only
/// there, never at the end of the line before): the space the line before
/// ends at and `start` resolved right to left or not (`directions`);
/// `width` the line's full width, the text box's. Where the space takes
/// the next word's direction, at the start of that word's run, the left
/// end of a left-to-right run, the right end of a right-to-left one;
/// where it takes the paragraph's and the next word goes against it, in a
/// left-to-right paragraph at the line's full width, past its text, in a
/// right-to-left one at the line's right text end. Those two cases do not
/// run under cosmic-text 0.15: with word wrapping it starts no line at the
/// first word of a run against the paragraph's direction (the word joins
/// the line before, past the width), so a line wrapped at a space never
/// starts with such a word (measured 40 to 400 wide over five paragraphs,
/// iced round 56).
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
