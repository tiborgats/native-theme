use iced_core::Size;

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

const SIZE: Size = Size::new(200.0, 40.0);

/// The pixels of `text` at scale 1, what `query` matches marked under `r`.
fn shot(r: &ResolvedTheme, text: &str, query: &str) -> Result<Vec<u8>, String> {
    let rich: Rich<'_, Infallible, (), Theme, iced::Renderer> = match_highlighted(r, text, query);
    Ok(Window::new(El::from(rich), SIZE)?.shot(1.0))
}

/// How many pixels of `shot` are `color`.
fn count(shot: &[u8], color: iced_core::Color) -> usize {
    let [r, g, b, _] = color.into_rgba8();
    shot.as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel.starts_with(&[r, g, b]))
        .count()
}

/// K71: what a search matches lies on `colors.find_highlight`, each
/// match of a word, two of two letters more than one of three; a query that matches nothing and a theme that
/// states no such colour mark nothing. Without the reader no pixel is in
/// the colour.
#[test]
fn a_match_lies_on_the_find_highlight() -> TestResult {
    let r = kde();
    let fill = to_color(r.colors.find_highlight.ok_or("kde-breeze states it")?);
    let one = count(&shot(&r, "xx wwww xx", "WW")?, fill);
    let part = count(&shot(&r, "xx wwww xx", "www")?, fill);
    assert!(0 < part && part < one, "one match {part}, two {one}");
    let plain = shot(&r, "xx wwww xx", "")?;
    assert_eq!(count(&plain, fill), 0);
    assert!(shot(&r, "xx wwww xx", "q")? == plain, "nothing matched");
    let mut silent = kde();
    silent.colors.find_highlight = None;
    assert!(
        shot(&silent, "xx wwww xx", "ww")? == plain,
        "no colour stated"
    );
    Ok(())
}

/// A match is found in either case and on `text`'s character boundaries,
/// each once.
#[test]
fn matches_are_found_on_character_boundaries() {
    assert_eq!(match_ranges("Breeze Dark", "e"), [2..3, 3..4, 5..6]);
    assert_eq!(match_ranges("Breeze Dark", "DARK"), vec![7..11]);
    assert_eq!(match_ranges("Ärger ärger", "är"), [0..3, 7..10]);
    assert_eq!(match_ranges("aaa", "aa"), vec![0..2]);
    assert!(match_ranges("Breeze", "").is_empty());
    assert!(match_ranges("", "a").is_empty());
}

/// Two matches that meet within one character, `İ`, whose lowercase is an
/// `i` and a dot above it, share none of it, and the whole text is shown
/// once. With each match from its own first character on, the second starts
/// before the first one's end.
#[test]
fn two_matches_within_one_character_do_not_overlap() {
    assert_eq!(match_ranges("İİİ", "\u{307}i"), [0..4, 4..6]);
}
