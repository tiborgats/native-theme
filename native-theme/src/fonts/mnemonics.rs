//! What a key does to a menu bar and its menus whose labels carry mnemonics, and whether a
//! mnemonic's line shows, as KDE's Qt Widgets under Breeze do it (kde-more.md K171, K580,
//! K588 to K595). Pure functions over each label's marked character, for every connector alike:
//! a connector reads a label's mark with Qt's rule, asks these functions what a key does, and
//! does it with its toolkit.
//!
//! A case no probe has measured yet is answered `None`, never guessed: several entries or titles
//! sharing a letter, a disabled entry's or title's letter, Alt with an entry's letter inside an
//! open menu, a plain letter on a closed bar (probe Q17 of the mnemonics ruling).

use crate::typography::MnemonicUnderline;

/// One title of a menu bar or one entry of a menu, as the keys see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MnemonicItem {
    /// The character its label marks (Qt's `&x`), `None` where it marks none.
    pub mark: Option<char>,
    /// Whether it is enabled.
    pub enabled: bool,
    /// Whether it opens a submenu (an entry; `false` for a title).
    pub has_submenu: bool,
}

impl MnemonicItem {
    /// An item marking `mark`, enabled or not, opening a submenu or not.
    #[must_use]
    pub fn new(mark: Option<char>, enabled: bool, has_submenu: bool) -> Self {
        Self {
            mark,
            enabled,
            has_submenu,
        }
    }
}

/// A key as the mnemonics see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MnemonicKey {
    /// Alt pressed or released alone.
    Alt,
    /// A key that types `ch`, with Alt held (`alt`) or not.
    Char {
        /// The character the key types.
        ch: char,
        /// Whether Alt is held.
        alt: bool,
    },
}

/// What a key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MnemonicAction {
    /// Nothing; Alt alone changes only whether the line shows ([`mnemonic_line_shown`]).
    Nothing,
    /// The menu of the bar's title at this index opens.
    OpenTitle(usize),
    /// The open menu's entry at this index is triggered, and every menu closes.
    Trigger(usize),
    /// The open menu's entry at this index opens its submenu, the submenu's first entry active.
    OpenSubmenu(usize),
}

/// Whether the key `key` types the letter `mark`: the same letter, in either case. Measured with
/// lower-case keys on upper-case marks (K590: Alt+f on `&File`; K591: o on `&Open`); a key typed
/// with Shift and a non-ASCII letter wait for probe Q17.
fn same_letter(key: char, mark: char) -> bool {
    key.to_lowercase().eq(mark.to_lowercase())
}

/// The indices of `items` whose mark is the letter `key` types.
fn marked(items: &[MnemonicItem], key: char) -> impl Iterator<Item = usize> + '_ {
    items
        .iter()
        .enumerate()
        .filter(move |(_, item)| item.mark.is_some_and(|mark| same_letter(key, mark)))
        .map(|(index, _)| index)
}

/// The one item of `items` marking the letter `key` types, or `Err(())` where several do;
/// `Ok(None)` where none does.
fn the_one(items: &[MnemonicItem], key: char) -> Result<Option<usize>, ()> {
    let mut found = marked(items, key);
    match (found.next(), found.next()) {
        (first, None) => Ok(first),
        _ => Err(()),
    }
}

/// What `key` does to a menu bar whose menus are all closed, its titles `titles`.
///
/// - Alt alone: nothing (K171: no title becomes active; K593: only the line shows while held).
/// - Alt and a letter one enabled title marks: that title's menu opens (K590, K171). Which of its
///   entries is active then was not read (K590); K575 and K578 read the first entry active where
///   Right or Left opens a title from an open menu.
/// - Alt and a letter no title marks: nothing (K588: Alt+F, Alt+E and Alt+V open nothing on a
///   bar whose labels mark none).
/// - `None`, not measured: a letter several titles mark, a disabled title's letter, a letter
///   without Alt.
#[must_use]
pub fn mnemonic_on_closed_bar(titles: &[MnemonicItem], key: MnemonicKey) -> Option<MnemonicAction> {
    match key {
        MnemonicKey::Alt => Some(MnemonicAction::Nothing),
        MnemonicKey::Char { alt: false, .. } => None,
        MnemonicKey::Char { ch, alt: true } => match the_one(titles, ch).ok()? {
            None => Some(MnemonicAction::Nothing),
            Some(index) => titles
                .get(index)
                .filter(|title| title.enabled)
                .map(|_| MnemonicAction::OpenTitle(index)),
        },
    }
}

/// What `key` does in an open menu, its entries `entries`, the bar's titles `titles` (empty for a
/// context menu).
///
/// - Alt alone: nothing (K171, K593).
/// - A letter, without Alt, one enabled entry marks: that entry is triggered and every menu closes
///   (K580: c triggers Close, n triggers New though another entry is active; K591), or, where it
///   opens a submenu, the submenu opens with its first entry active, nothing triggered (K580).
/// - A letter, without Alt, no entry marks: nothing, another title's letter too (K580: o, marked
///   only in the submenu, and h, the Help title's, do nothing, the menu stays open).
/// - Alt and a letter a title marks and no entry does: nothing, the menu stays open (K580: Alt+H).
/// - `None`, not measured: a letter several entries mark, a disabled entry's letter, Alt with a
///   letter an entry marks, Alt with a letter neither an entry nor a title marks.
#[must_use]
pub fn mnemonic_in_open_menu(
    entries: &[MnemonicItem],
    titles: &[MnemonicItem],
    key: MnemonicKey,
) -> Option<MnemonicAction> {
    match key {
        MnemonicKey::Alt => Some(MnemonicAction::Nothing),
        MnemonicKey::Char { ch, alt: false } => match the_one(entries, ch).ok()? {
            None => Some(MnemonicAction::Nothing),
            Some(index) => entries
                .get(index)
                .filter(|entry| entry.enabled)
                .map(|entry| {
                    if entry.has_submenu {
                        MnemonicAction::OpenSubmenu(index)
                    } else {
                        MnemonicAction::Trigger(index)
                    }
                }),
        },
        MnemonicKey::Char { ch, alt: true } => {
            let in_entries = marked(entries, ch).next().is_some();
            let in_titles = marked(titles, ch).next().is_some();
            (!in_entries && in_titles).then_some(MnemonicAction::Nothing)
        }
    }
}

/// Whether a mnemonic's line shows under the mode `mode` (`typography.mnemonic_underline`) with
/// Alt held (`alt_held`) or not: while Alt is held under [`MnemonicUnderline::WhileAltHeld`],
/// on the bar's titles and an open menu's entries alike, and not once Alt is up, even in a menu
/// Alt+letter opened (K593); always under [`MnemonicUnderline::Always`] (K594); never under
/// [`MnemonicUnderline::Never`] (K595); never where the theme states no mode (the toolkits'
/// own, which have no mnemonics).
#[must_use]
pub fn mnemonic_line_shown(mode: Option<MnemonicUnderline>, alt_held: bool) -> bool {
    match mode {
        Some(MnemonicUnderline::WhileAltHeld) => alt_held,
        Some(MnemonicUnderline::Always) => true,
        Some(MnemonicUnderline::Never) | None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Q15's and probe M's menu bar with marks on every first letter: File (New, Open, Close),
    /// Edit (Undo), View (Zoom).
    fn titles() -> [MnemonicItem; 3] {
        [
            MnemonicItem::new(Some('F'), true, false),
            MnemonicItem::new(Some('E'), true, false),
            MnemonicItem::new(Some('V'), true, false),
        ]
    }

    /// File's entries: New, Open, Close.
    fn file() -> [MnemonicItem; 3] {
        [
            MnemonicItem::new(Some('N'), true, false),
            MnemonicItem::new(Some('O'), true, false),
            MnemonicItem::new(Some('C'), true, false),
        ]
    }

    fn alt(ch: char) -> MnemonicKey {
        MnemonicKey::Char { ch, alt: true }
    }

    fn plain(ch: char) -> MnemonicKey {
        MnemonicKey::Char { ch, alt: false }
    }

    /// K590 (K171): Alt+F, Alt+E and Alt+V open their titles' menus.
    #[test]
    fn alt_and_a_title_s_letter_opens_its_menu() {
        for (ch, index) in [('f', 0), ('e', 1), ('v', 2)] {
            assert_eq!(
                mnemonic_on_closed_bar(&titles(), alt(ch)),
                Some(MnemonicAction::OpenTitle(index)),
                "{ch}"
            );
        }
    }

    /// K588: on a bar whose labels mark nothing Alt+F, Alt+E and Alt+V open nothing; K171,
    /// K593: Alt alone does nothing.
    #[test]
    fn alt_and_an_unmarked_letter_or_alt_alone_does_nothing() {
        let unmarked = [MnemonicItem::new(None, true, false); 3];
        for ch in ['f', 'e', 'v'] {
            assert_eq!(
                mnemonic_on_closed_bar(&unmarked, alt(ch)),
                Some(MnemonicAction::Nothing),
                "{ch}"
            );
        }
        assert_eq!(
            mnemonic_on_closed_bar(&titles(), MnemonicKey::Alt),
            Some(MnemonicAction::Nothing)
        );
        assert_eq!(
            mnemonic_in_open_menu(&file(), &titles(), MnemonicKey::Alt),
            Some(MnemonicAction::Nothing)
        );
    }

    /// K591, K580: an entry's letter triggers it; one opening a submenu opens it.
    #[test]
    fn an_entry_s_letter_triggers_it_or_opens_its_submenu() {
        assert_eq!(
            mnemonic_in_open_menu(&file(), &titles(), plain('o')),
            Some(MnemonicAction::Trigger(1))
        );
        assert_eq!(
            mnemonic_in_open_menu(&file(), &titles(), plain('c')),
            Some(MnemonicAction::Trigger(2))
        );
        let with_recent = [
            MnemonicItem::new(Some('N'), true, false),
            MnemonicItem::new(Some('R'), true, true),
        ];
        assert_eq!(
            mnemonic_in_open_menu(&with_recent, &titles(), plain('r')),
            Some(MnemonicAction::OpenSubmenu(1))
        );
    }

    /// K580: a letter no entry marks does nothing, another title's too, with Alt or not; a letter
    /// on a menu whose labels mark nothing does nothing.
    #[test]
    fn a_letter_no_entry_marks_does_nothing() {
        let help = [
            MnemonicItem::new(Some('F'), true, false),
            MnemonicItem::new(Some('H'), true, false),
        ];
        for key in [plain('x'), plain('h'), alt('h')] {
            assert_eq!(
                mnemonic_in_open_menu(&file(), &help, key),
                Some(MnemonicAction::Nothing),
                "{key:?}"
            );
        }
        let unmarked = [MnemonicItem::new(None, true, false); 3];
        for ch in ['n', 'o', 'c'] {
            assert_eq!(
                mnemonic_in_open_menu(&unmarked, &[], plain(ch)),
                Some(MnemonicAction::Nothing),
                "{ch}"
            );
        }
    }

    /// The cases no probe has measured yet are answered `None` (probe Q17).
    #[test]
    fn what_no_probe_measured_is_not_answered() {
        let shared = [
            MnemonicItem::new(Some('O'), true, false),
            MnemonicItem::new(Some('O'), true, false),
        ];
        let disabled = [MnemonicItem::new(Some('O'), false, false)];
        assert_eq!(mnemonic_in_open_menu(&shared, &[], plain('o')), None);
        assert_eq!(mnemonic_in_open_menu(&disabled, &[], plain('o')), None);
        assert_eq!(mnemonic_in_open_menu(&file(), &titles(), alt('o')), None);
        assert_eq!(mnemonic_in_open_menu(&file(), &titles(), alt('x')), None);
        assert_eq!(mnemonic_on_closed_bar(&shared, alt('o')), None);
        assert_eq!(mnemonic_on_closed_bar(&disabled, alt('o')), None);
        assert_eq!(mnemonic_on_closed_bar(&titles(), plain('f')), None);
    }

    /// K593 to K595, and no line where no mode is stated.
    #[test]
    fn the_line_follows_the_mode_and_alt() {
        for (mode, at_rest, held) in [
            (Some(MnemonicUnderline::WhileAltHeld), false, true),
            (Some(MnemonicUnderline::Always), true, true),
            (Some(MnemonicUnderline::Never), false, false),
            (None, false, false),
        ] {
            assert_eq!(
                (
                    mnemonic_line_shown(mode, false),
                    mnemonic_line_shown(mode, true)
                ),
                (at_rest, held),
                "{mode:?}"
            );
        }
    }
}
