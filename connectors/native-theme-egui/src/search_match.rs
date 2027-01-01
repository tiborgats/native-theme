//! The highlight of a search's matches in a text (`colors.find_highlight`), which egui has no
//! widget of.

use std::ops::Range;

use egui::Color32;
use egui::text::{ByteIndex, LayoutJob, LayoutSection};
use native_theme::ResolvedTheme;

/// Sets each place in `job` that reads `query`, whatever its letters' case, on the theme's colour
/// behind a search match (`colors.find_highlight`), the letters in their own; `job` as it is
/// where the theme states none. For a label, and for a field or an editor through
/// `egui::TextEdit::layouter`:
///
/// ```rust,no_run
/// # use native_theme_egui::{egui, native_theme::ResolvedTheme};
/// # fn show(ui: &mut egui::Ui, theme: &ResolvedTheme, text: &str, query: &str) {
/// let font = egui::TextStyle::Body.resolve(ui.style());
/// let color = ui.visuals().text_color();
/// let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, ui.available_width());
/// native_theme_egui::highlight_matches(theme, &mut job, query);
/// ui.label(job);
/// # }
/// ```
pub fn highlight_matches(r: &ResolvedTheme, job: &mut LayoutJob, query: &str) {
    let Some(color) = r.colors.find_highlight.map(crate::to_color32) else {
        return;
    };
    let found = matches(&job.text, query);
    if found.is_empty() {
        return;
    }
    job.sections = (job.sections.iter())
        .flat_map(|section| cut(section, &found, color))
        .collect();
}

/// The byte ranges of `text` that `query` matches, compared in lowercase, in order, none over
/// another, each on `text`'s character boundaries.
fn matches(text: &str, query: &str) -> Vec<Range<usize>> {
    // each lowercase character with the bytes of the character of `text` it comes from
    let lowered: Vec<(char, usize, usize)> = text
        .char_indices()
        .flat_map(|(at, c)| {
            let end = at.saturating_add(c.len_utf8());
            c.to_lowercase().map(move |l| (l, at, end))
        })
        .collect();
    let wanted: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    let mut found = Vec::new();
    if wanted.is_empty() {
        return found;
    }
    let mut at: usize = 0;
    while let Some(window) = lowered.get(at..at.saturating_add(wanted.len())) {
        let same = window.iter().map(|(c, _, _)| *c).eq(wanted.iter().copied());
        match (window.first(), window.last()) {
            (Some(first), Some(last)) if same => {
                found.push(first.1..last.2);
                at = at.saturating_add(wanted.len());
            }
            _ => at = at.saturating_add(1),
        }
    }
    found
}

/// `section` cut at the edges of the ranges `found`, those in it on `color`.
fn cut(section: &LayoutSection, found: &[Range<usize>], color: Color32) -> Vec<LayoutSection> {
    let (start, end) = (section.byte_range.start.0, section.byte_range.end.0);
    let mut pieces = Vec::new();
    let mut push = |from: usize, to: usize, marked: bool| {
        if from < to {
            let mut piece = section.clone();
            piece.byte_range = ByteIndex(from)..ByteIndex(to);
            if from > start {
                piece.leading_space = 0.0;
            }
            if marked {
                piece.format.background = color;
            }
            pieces.push(piece);
        }
    };
    let mut at = start;
    for range in found {
        let (from, to) = (
            range.start.max(start).min(end),
            range.end.max(start).min(end),
        );
        push(at, from, false);
        push(from, to, true);
        at = at.max(to);
    }
    push(at, end, false);
    if pieces.is_empty() {
        pieces.push(section.clone());
    }
    pieces
}
