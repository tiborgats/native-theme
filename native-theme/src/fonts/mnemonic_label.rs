//! A label written with mnemonics as KDE's Qt reads it: the text it shows, the characters it
//! marks with `&`, its key, and the pieces Qt shapes apart while the mnemonic's line shows
//! (kde-more.md K257, K599 to K604, K637, K638, K707, K711 to K713). Pure string code, compiled
//! unconditionally.

use std::borrow::Cow;
use std::ops::Range;

/// One walk over a label: the text it shows and every character it marks with `&`, each with its
/// byte range in that text, in the label's order. Each `&` is dropped and the character after it
/// kept: `&&` shows `&` and marks nothing, a `&` at the end marks nothing, a `&` before a space
/// marks the space (K257, K599 to K602).
fn walk(text: &str) -> (String, Vec<(char, Range<usize>)>) {
    let mut marks = Vec::new();
    let mut shown = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '&' {
            match chars.next() {
                Some('&') => shown.push('&'),
                Some(next) => {
                    let start = shown.len();
                    shown.push(next);
                    marks.push((next, start..shown.len()));
                }
                None => {}
            }
        } else {
            shown.push(c);
        }
    }
    (shown, marks)
}

/// The text Qt shows of a label written with mnemonics, as `Qt::TextShowMnemonic` lays it out
/// (K257): each `&` is dropped and the character after it kept, so `&&` gives `&`; a `&` at the
/// end is dropped. The text a caller shapes for `qt_natural_width`; borrowed where it holds no
/// `&`.
#[must_use]
pub fn qt_strip_mnemonics(text: &str) -> Cow<'_, str> {
    if text.contains('&') {
        Cow::Owned(walk(text).0)
    } else {
        Cow::Borrowed(text)
    }
}

/// A label's mnemonic as Qt reads it: the first character the label marks with `&` and its byte
/// range in the shown text ([`qt_strip_mnemonics`]), `None` where it marks none. A label with
/// several marks takes the first as its key (K599: `&Fi&le` opens with Alt+F, Alt+L does nothing;
/// in `N&e&w` e triggers it, w does nothing); `&&` is a literal `&` and marks nothing (K602: `A&&B`
/// has no key, `&&&Copy` marks the C); a `&` at the end marks nothing (K601); a `&` before a space
/// marks the space, whose key is Space (K600). The mark keeps its case: the key matches it in
/// either case (K603), an accented or a non-Latin letter as any other (K604).
#[must_use]
pub fn qt_mnemonic(text: &str) -> Option<(char, Range<usize>)> {
    walk(text).1.into_iter().next()
}

/// The byte ranges in a label's shown text ([`qt_strip_mnemonics`]) of every character it marks
/// with `&`, each underlined where the line shows, the first the key (K599: `&Fi&le` underlines
/// the F and the l, `N&e&w` the e and the w; `Go& Home` the space, K600). Empty where the label
/// marks none.
#[must_use]
pub fn qt_mnemonic_underlines(text: &str) -> Vec<Range<usize>> {
    walk(text).1.into_iter().map(|(_, range)| range).collect()
}

/// The pieces of a label's shown text ([`qt_strip_mnemonics`]) Qt shapes and draws apart while
/// the mnemonic's line shows (`fonts::mnemonic_line_shown`), as byte ranges in the text's
/// logical order, empty pieces left out: the text before the marked character, the character,
/// the text after it (K637). A kerning pair across the mark is lost, so the label is drawn wider
/// than at rest (`&AV` 15.5781 px at rest, 8.2969 + 7.7969 = 16.0938 px with the line, Noto Sans
/// 10); a pair inside a piece is kept (`Ta&b`'s `Ta`). While the line is hidden the text is one
/// piece, kerned. Bidi places the pieces as it places the text (K640), and Qt keeps an Arabic
/// letter's joined form across the split (K640).
///
/// The label's laid-out width stays the unsplit text's: a widget's size and a menu bar title's
/// width do not change with the line (K638). A centred label is centred on the width it is drawn
/// in, so it moves left by half the width the split adds: a menu bar's title (K638) and a push
/// button (K707: at `fonts::qt_centred_pen_x` of the button's width and the pieces' advances
/// summed, the half taken toward zero; Noto Sans `&AV` in a button 84 wide from 34.2031 to
/// 33.9531). A label laid from its start keeps its start: a check box's, a radio button's, a
/// left-aligned label's with a buddy (K709, K710) and a menu entry's (K638; right to left at the
/// entry's right, K711).
///
/// Right to left and in other scripts the label is drawn in the same pieces (K711 to K713, in
/// push buttons and popup menu entries, either direction): the Hebrew and Arabic labels measured,
/// none with a kerning pair at its mark and all drawn in the fallback DejaVu Sans, lose no
/// advance, their pieces' advances summing to the unsplit text's (a label with a pair at its mark
/// was not measured), and an Arabic letter keeps its joined form, each piece shaped in its
/// context; a mixed label's piece after the mark is drawn in its bidi runs, which depend on the
/// direction (`&File קובץ`: left to right `F`, then `ile ` and `קובץ`; right to left `קובץ`, then
/// ` ` a run of its own, `F` and `ile`). A push button's figures are the
/// same under either direction. Not measured: right-to-left check boxes, radio buttons and
/// labels, a mark on a mixed label's right-to-left part or on a label's last letter, dark, and
/// scales other than 1 and 2 (K707 to K713).
///
/// The line under the marked piece is `fonts::qt_mnemonic_line`'s (behind the `text-width`
/// feature): where and how thick Qt draws it from the face's tables (K667 to K673).
///
/// One piece, the whole text, where the label marks nothing; none for an empty text. `None` for a
/// label with several marks: how Qt splits it was not measured.
#[must_use]
pub fn qt_mnemonic_pieces(text: &str) -> Option<Vec<Range<usize>>> {
    let (shown, marks) = walk(text);
    let end = shown.len();
    let pieces: [Range<usize>; 3] = match marks.as_slice() {
        [] => [0..end, end..end, end..end],
        [(_, mark)] => [0..mark.start, mark.clone(), mark.end..end],
        _ => return None,
    };
    Some(
        pieces
            .into_iter()
            .filter(|piece| !piece.is_empty())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A label's mnemonics stripped, borrowed where it holds none.
    #[test]
    fn mnemonics_are_stripped() {
        assert!(matches!(qt_strip_mnemonics("Wolf"), Cow::Borrowed("Wolf")));
        assert_eq!(qt_strip_mnemonics("&Datei && Öffnen&"), "Datei & Öffnen");
        assert_eq!(qt_strip_mnemonics("&&&"), "&");
    }

    /// Every label of probe Q17 (kde-more.md K599 to K604, K616 to K626): its key and its
    /// underlines, each range in the text `qt_strip_mnemonics` shows and holding the marked
    /// character.
    #[test]
    fn a_label_s_mnemonic_is_its_first_mark() {
        /// A label, the text shown, its key and the starts and ends of its underlines.
        type Label = (
            &'static str,
            &'static str,
            Option<char>,
            &'static [(usize, usize)],
        );
        let labels: [Label; 22] = [
            ("&Fi&le", "File", Some('F'), &[(0, 1), (2, 3)]),
            ("N&e&w", "New", Some('e'), &[(1, 2), (2, 3)]),
            ("Ne&w", "New", Some('w'), &[(2, 3)]),
            ("Go& Home", "Go Home", Some(' '), &[(2, 3)]),
            ("Sp& ace", "Sp ace", Some(' '), &[(2, 3)]),
            ("End&", "End", None, &[]),
            ("Last&", "Last", None, &[]),
            ("A&&B", "A&B", None, &[]),
            ("&&&Copy", "&Copy", Some('C'), &[(1, 2)]),
            ("&save", "save", Some('s'), &[(0, 1)]),
            ("x&Y", "xY", Some('Y'), &[(1, 2)]),
            ("&edit", "edit", Some('e'), &[(0, 1)]),
            ("&Édition", "Édition", Some('É'), &[(0, 2)]),
            ("&Öffnen", "Öffnen", Some('Ö'), &[(0, 2)]),
            ("&файл", "файл", Some('ф'), &[(0, 2)]),
            ("Gro&up", "Group", Some('u'), &[(3, 4)]),
            ("&Name:", "Name:", Some('N'), &[(0, 1)]),
            ("&Checkable", "Checkable", Some('C'), &[(0, 1)]),
            ("&Tabs", "Tabs", Some('T'), &[(0, 1)]),
            ("&Wrap", "Wrap", Some('W'), &[(0, 1)]),
            ("Fi&le", "File", Some('l'), &[(2, 3)]),
            ("New", "New", None, &[]),
        ];
        for (label, shown, key, underlines) in labels {
            let underlines: Vec<Range<usize>> =
                underlines.iter().map(|&(start, end)| start..end).collect();
            assert_eq!(qt_strip_mnemonics(label), shown, "{label}");
            let mnemonic = qt_mnemonic(label);
            assert_eq!(mnemonic.as_ref().map(|(c, _)| *c), key, "{label}");
            assert_eq!(
                mnemonic.map(|(_, range)| range),
                underlines.first().cloned(),
                "{label}"
            );
            assert_eq!(qt_mnemonic_underlines(label), underlines, "{label}");
            for range in &underlines {
                let marked = shown.get(range.clone()).and_then(|s| s.chars().next());
                assert!(
                    walk(label)
                        .1
                        .iter()
                        .any(|(c, r)| r == range && Some(*c) == marked),
                    "{label} {range:?}"
                );
            }
        }
        let others = [
            "&Paste",
            "&Zoom",
            "&Undo",
            "&Redo",
            "&File",
            "&Open",
            "&Close",
            "&Help",
            "&About",
            "&Save",
            "&Send",
            "S&how",
            "&Format",
            "&Favorites",
            "&Bold",
            "&New",
            "&Print",
            "&Delete",
            "&Duplicate",
            "&Tools",
            "&Xray",
            "&Empty",
            "&Handbook",
            "&Apply",
            "&Red",
            "&Green",
            "&Keep",
            "&Pretty",
            "&Mute",
            "&Mirror",
            "&Find",
            "&Visible",
            "&Other",
            "&Hidden",
            "&Visual",
            "&View",
            "&Edit",
        ];
        for label in others {
            let shown = qt_strip_mnemonics(label);
            let (key, range) = qt_mnemonic(label).unwrap_or((' ', 0..0));
            assert_eq!(
                shown.get(range).and_then(|s| s.chars().next()),
                Some(key),
                "{label}"
            );
            assert_eq!(qt_mnemonic_underlines(label).len(), 1, "{label}");
        }
    }

    /// Probe Q19's labels (K637, K640) and Q26's (K711 to K713: `م&لف`, the mixed `&File קובץ`,
    /// whose piece after the mark Qt draws in its bidi runs, left to right `ile ` and `קובץ`): the
    /// text before the mark, the marked character and the text after it, in logical order, empty
    /// pieces left out; a label without a mark one piece; several marks not measured.
    #[test]
    fn a_label_is_drawn_in_pieces_split_at_its_mark() {
        /// A label and the pieces of its shown text.
        type Pieces = (&'static str, &'static [&'static str]);
        let labels: [Pieces; 16] = [
            ("م&لف", &["م", "ل", "ف"]),
            ("&File קובץ", &["F", "ile קובץ"]),
            ("&AV", &["A", "V"]),
            ("A&V", &["A", "V"]),
            ("T&ab", &["T", "a", "b"]),
            ("Ta&b", &["Ta", "b"]),
            ("&Wrap", &["W", "rap"]),
            ("W&rap", &["W", "r", "ap"]),
            ("N&ew", &["N", "e", "w"]),
            ("Ne&w", &["Ne", "w"]),
            ("AV&A", &["AV", "A"]),
            ("Te&xt", &["Te", "x", "t"]),
            ("&קובץ", &["ק", "ובץ"]),
            ("קו&בץ", &["קו", "ב", "ץ"]),
            ("&ملف", &["م", "لف"]),
            ("Tools", &["Tools"]),
        ];
        for (label, want) in labels {
            let shown = qt_strip_mnemonics(label);
            let pieces: Option<Vec<&str>> = qt_mnemonic_pieces(label)
                .map(|pieces| pieces.into_iter().filter_map(|p| shown.get(p)).collect());
            assert_eq!(pieces.as_deref(), Some(want), "{label}");
        }
        assert_eq!(qt_mnemonic_pieces(""), Some(Vec::new()));
        assert_eq!(qt_mnemonic_pieces("&"), Some(Vec::new()));
        assert_eq!(qt_mnemonic_pieces("&Fi&le"), None);
    }
}
