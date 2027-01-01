//! A text with what a search matched marked.

use std::convert::Infallible;
use std::ops::Range;

use iced_core::{Color, Theme, text};
use iced_widget::text::{Rich, Span};
use native_theme::ResolvedTheme;

use crate::to_color;

/// `text` with every occurrence of `query`, compared in lowercase, set on
/// `colors.find_highlight`, the letters keeping their own colour
/// (kde-more.md K71): for a row's title while its list is searched, or a
/// found word. Where the theme states no such colour nothing is marked.
///
/// Requires the `widgets` feature (on by default).
#[must_use]
pub fn match_highlighted<'a, Message, Renderer>(
    r: &ResolvedTheme,
    text: &str,
    query: &str,
) -> Rich<'a, Infallible, Message, Theme, Renderer>
where
    Renderer: text::Renderer,
    Renderer::Font: 'a,
{
    let mut spans: Vec<Span<'a, Infallible, Renderer::Font>> = Vec::new();
    let mut add = |range: Range<usize>, fill: Option<Color>| {
        if let Some(piece) = text.get(range).filter(|piece| !piece.is_empty()) {
            spans.push(Span::new(piece.to_owned()).background_maybe(fill));
        }
    };
    let mut from = 0;
    if let Some(fill) = match_fill(r) {
        for range in match_ranges(text, query) {
            add(from..range.start, None);
            from = range.end;
            add(range, Some(fill));
        }
    }
    add(from..text.len(), None);
    Rich::with_spans(spans)
}

/// The fill of what a search matched, `colors.find_highlight`; `None` where
/// the theme states none.
pub(crate) fn match_fill(r: &ResolvedTheme) -> Option<Color> {
    r.colors.find_highlight.map(to_color)
}

/// The byte ranges of `text` that `query` matches, compared in lowercase,
/// not overlapping, each on `text`'s character boundaries.
fn match_ranges(text: &str, query: &str) -> Vec<Range<usize>> {
    // Each lowercase character with the byte range of the character of
    // `text` it comes from.
    let lowered: Vec<(char, usize, usize)> = text
        .char_indices()
        .flat_map(|(at, c)| {
            let end = at.saturating_add(c.len_utf8());
            c.to_lowercase().map(move |lower| (lower, at, end))
        })
        .collect();
    let wanted: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    let mut ranges = Vec::new();
    if wanted.is_empty() {
        return ranges;
    }
    // Where the last match ends: the next may begin within the character
    // whose lowercase that one ends within.
    let mut ended: usize = 0;
    let mut at: usize = 0;
    while let Some(window) = lowered.get(at..at.saturating_add(wanted.len())) {
        if window.iter().map(|(c, _, _)| *c).eq(wanted.iter().copied())
            && let (Some(first), Some(last)) = (window.first(), window.last())
        {
            ranges.push(first.1.max(ended)..last.2);
            ended = last.2;
            at = at.saturating_add(wanted.len());
        } else {
            at = at.saturating_add(1);
        }
    }
    ranges
}

#[cfg(test)]
mod tests;
