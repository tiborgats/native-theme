//! What the letters typed on WinUI's combo box are compared as (windows.md E149).

use std::iter;

use icu_normalizer::{ComposingNormalizerBorrowed, DecomposingNormalizerBorrowed};
use unicase::UniCase;

/// How far a katakana letter stands behind its hiragana one in Unicode.
const KATAKANA_FROM_HIRAGANA: u32 = 0x60;

/// The form of `text` in which WinUI's combo box compares typed letters
/// ([`ComboBoxInteraction::WinUiComboBox`](crate::ComboBoxInteraction::WinUiComboBox),
/// windows.md E149): two texts its search takes as the same have equal keys,
/// and where a typed text begins an item, its key begins the item's.
///
/// * **Not told apart**: capital and small letters; a letter with accents
///   and without; katakana and hiragana; the full-width Latin letters, digits
///   and signs, the half-width katakana and the ideographic space and their
///   usual forms; ø and o, ł and l, đ, ð and d, ħ and h, ı and i, ß and ss,
///   æ and ae, œ and oe, þ and th.
/// * **Cut off**: the spaces at the start.
/// * **Kept apart**: every other letter and sign, as ŧ and t, and は, ば and
///   ぱ, of which the row says nothing; a Hangul syllable, a vowel sign and
///   an emoji of several characters stay whole.
///
/// Make the key of the whole typed text, not of each letter as it comes: the
/// key of a space or of an accent alone is empty, and an empty key begins
/// every item.
///
/// What the key does not know:
///
/// * **The user's language.** Windows keeps a letter apart where the user's
///   language has it as one of its own: ö and ő go together in Hungarian and
///   are not o, ø is not o in Danish, ł not l in Polish, and ı goes with I,
///   İ with i, in Turkish. German and English have no such letter. The key is
///   the same in every language.
/// * **The texts' lengths.** WinUI takes no item that is shorter than the
///   typed text, so "ae" does not find an item "æ" there; the keys are equal.
///
/// Not read on Windows: the accents of scripts other than Latin (here those of
/// Greek and Cyrillic are dropped, by Unicode's canonical decomposition, and
/// the marks of every other script kept), and whether a text that ends inside
/// ß's ss ("stras") finds "Straße", as it does here.
///
/// Requires the `text-search` feature.
///
/// ```
/// use native_theme::win_ui_search_key;
///
/// let item = win_ui_search_key("Évora");
/// assert!(item.starts_with(&win_ui_search_key("EV")));
/// assert_eq!(win_ui_search_key("Straße"), win_ui_search_key("STRASSE"));
/// ```
#[must_use]
pub fn win_ui_search_key(text: &str) -> String {
    let unaccented: String = DecomposingNormalizerBorrowed::new_nfd()
        .normalize_iter(usual_width(text).chars())
        .filter(|c| !is_accent(*c))
        .collect();
    let mut plain = String::with_capacity(unaccented.len());
    // the case folding makes ß and ẞ ss
    for c in UniCase::new(unaccented).to_folded_case().chars() {
        match c {
            'ø' => plain.push('o'),
            'ł' => plain.push('l'),
            'đ' | 'ð' => plain.push('d'),
            'ħ' => plain.push('h'),
            'ı' => plain.push('i'),
            'æ' => plain.push_str("ae"),
            'œ' => plain.push_str("oe"),
            'þ' => plain.push_str("th"),
            _ => plain.push(hiragana(c)),
        }
    }
    // composed again: in parts, は would begin ば, and 가 begin 각
    ComposingNormalizerBorrowed::new_nfc()
        .normalize(&plain)
        .trim_start_matches(' ')
        .to_owned()
}

/// `text` with its full-width Latin characters, its half-width katakana and
/// its ideographic spaces in their usual width.
fn usual_width(text: &str) -> String {
    let compatible = DecomposingNormalizerBorrowed::new_nfkd();
    let mut usual = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{3000}' | '\u{FF01}'..='\u{FF9F}' => {
                usual.extend(compatible.normalize_iter(iter::once(c)));
            }
            _ => usual.push(c),
        }
    }
    usual
}

/// Whether `c` is an accent of a Latin, Greek or Cyrillic letter: Unicode's
/// block Combining Diacritical Marks, without the strokes through a sign
/// (U+0334 to U+0338, the last of them that of ≠) and the small letters over
/// another (from U+0363).
fn is_accent(c: char) -> bool {
    matches!(c, '\u{0300}'..='\u{0333}' | '\u{0339}'..='\u{0362}')
}

/// The hiragana letter of a katakana one, decomposed; any other character as
/// it is.
fn hiragana(c: char) -> char {
    match c {
        'ァ'..='ヶ' | 'ヽ' => u32::from(c)
            .checked_sub(KATAKANA_FROM_HIRAGANA)
            .and_then(char::from_u32)
            .unwrap_or(c),
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use super::win_ui_search_key;

    /// E149: what WinUI's search does not tell apart, in both directions, and
    /// how Unicode writes one letter in more than one way. Were a step of the
    /// key left out, its pairs would differ.
    #[test]
    fn texts_the_search_takes_as_the_same_have_one_key() {
        for (one, other) in [
            // case
            ("Blue", "bLUE"),
            ("ΟΔΟΣ", "οδος"),
            ("Москва", "МОСКВА"),
            // accents, written with the letter or behind it, several on one
            ("Évora", "evora"),
            ("e\u{0301}", "É"),
            ("Ấn", "an"),
            ("\u{212B}", "a"),
            ("Ώρα", "ωρα"),
            ("ᾳ", "α"),
            // width
            ("\u{FF22}\u{FF4C}\u{FF55}\u{FF45}\u{3000}\u{FF11}", "Blue 1"),
            ("\u{FF25}\u{0301}", "e"),
            ("ｱﾒﾘｶ", "アメリカ"),
            ("ｶﾞﾊﾟｰ", "ガパー"),
            // katakana and hiragana
            ("アメリカ", "あめりか"),
            ("ヴァ", "ゔぁ"),
            ("ヷ", "わ\u{3099}"),
            ("ヾ", "ゞ"),
            ("か\u{3099}", "が"),
            // the letters
            ("ØRE", "ore"),
            ("øre", "ore"),
            ("Ǿ", "o"),
            ("Łódź", "lodz"),
            ("łódź", "lodz"),
            ("Đđ", "dd"),
            ("Ðð", "dd"),
            ("Ħħ", "hh"),
            ("ı", "I"),
            ("İ", "i"),
            ("Straße", "STRASSE"),
            ("\u{1E9E}", "ss"),
            ("Ææ", "aeae"),
            ("Ǽ", "ae"),
            ("Œœ", "oeoe"),
            ("Þþ", "thth"),
            // spaces at the start
            ("  Blue", "blue"),
            ("\u{3000} Blue", "blue"),
            // one syllable in parts and whole
            ("\u{1100}\u{1161}\u{11A8}", "각"),
        ] {
            assert_eq!(
                win_ui_search_key(one),
                win_ui_search_key(other),
                "{one:?} and {other:?}"
            );
        }
    }

    /// What is another text stays another: E149's ŧ, the voicing of a kana, and
    /// the letters and signs that Unicode decomposes or joins, which a key that
    /// drops every combining mark would lose.
    #[test]
    fn other_texts_have_other_keys() {
        for (one, other) in [
            ("ŧ", "t"),
            ("o", "a"),
            ("は", "ば"),
            ("は", "ぱ"),
            ("ハ", "ﾊﾞ"),
            ("や", "ゃ"),
            ("가", "각"),
            ("가", "나"),
            ("ά", "έ"),
            ("กี", "กิ"),
            ("กุ", "ก"),
            ("ก่", "ก"),
            ("\u{1A00}\u{1A17}", "\u{1A00}"),
            ("कि", "क"),
            ("ש\u{05C1}", "ש\u{05C2}"),
            ("≠", "="),
            ("👩\u{200D}💻", "👩💻"),
            ("👍🏽", "👍"),
            ("Blue sky", "Bluesky"),
            ("Blue ", "Blue"),
        ] {
            assert_ne!(
                win_ui_search_key(one),
                win_ui_search_key(other),
                "{one:?} and {other:?}"
            );
        }
    }

    /// A text whose letters all have a place in the key is not shortened: each
    /// key is written out, where the pairs above would be equal too if a
    /// letter were dropped from both.
    #[test]
    fn no_letter_is_dropped() {
        for (text, want) in [
            ("Ώρα", "ωρα"),
            ("ᾳ", "α"),
            ("Ấn Độ", "an do"),
            ("각", "각"),
            ("กี่กุ", "กี่กุ"),
            ("ｶﾞﾊﾟｰ", "がぱー"),
            ("👩\u{200D}💻", "👩\u{200D}💻"),
            ("❤\u{FE0F}", "❤\u{FE0F}"),
            (" ", ""),
            ("\u{0301}", ""),
            ("", ""),
        ] {
            assert_eq!(win_ui_search_key(text), want, "{text:?}");
        }
    }

    /// E57 and E149: a typed beginning begins the item's key, its last letter
    /// an accented one or the first of a letter's two, and は does not begin
    /// ば, nor 가 begin 각, as they would in a key left decomposed.
    #[test]
    fn the_key_of_a_beginning_begins_the_key() {
        for (typed, item, begins) in [
            ("strass", "Straße", true),
            ("stras", "Straße", true),
            ("blue ", "Blue sky", true),
            ("zu", "Zürich", true),
            ("zü", "Zurich", true),
            ("å", "  Ångström", true),
            ("ガ", "がっこう", true),
            ("は", "ばら", false),
            ("가", "각", false),
            ("t", "ŧ", false),
            ("blues", "Blue sky", false),
        ] {
            assert_eq!(
                win_ui_search_key(item).starts_with(&win_ui_search_key(typed)),
                begins,
                "{typed:?} on {item:?}"
            );
        }
    }
}
