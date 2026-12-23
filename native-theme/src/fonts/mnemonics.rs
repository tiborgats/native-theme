//! What a key does to a window's controls, its menu bar and its menus whose labels carry
//! mnemonics, and whether a mnemonic's line shows, as KDE's Qt Widgets under Breeze do it
//! (kde-more.md K171, K580, K588 to K646). Pure functions over each label's marked character
//! ([`qt_mnemonic`](crate::fonts::qt_mnemonic) reads it with Qt's rule), for every connector
//! alike: a connector asks these functions what a key does, and does it with its toolkit.
//!
//! A theme's labels take mnemonic keys only where it states a mode
//! (`typography.mnemonic_underline`, [`mnemonic_keys_active`]): under every mode Breeze states,
//! `Never` too (K595, K646), and under none where it states nothing, the platform's toolkits
//! then having no mnemonics. A connector asks the key functions only where
//! [`mnemonic_keys_active`] is `true`, and passes every key on as typed elsewhere.
//!
//! A case no probe has measured is answered `None`, never guessed: among them Alt and Shift with
//! a letter in an open menu, Alt with a letter several entries or an entry and a title mark there,
//! a disabled title sharing its letter, a marked title whose menu holds no entries, a tie among
//! controls other than push buttons and check boxes, a control other than a push button sharing
//! its letter with a title, a control and a title sharing a letter past their first two presses,
//! and a tie whose last press went elsewhere.

use crate::query::Direction;
use crate::typography::MnemonicUnderline;

/// One title of a menu bar or one entry of a menu, as the keys see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MnemonicItem {
    /// The character its label marks (Qt's `&x`), `None` where it marks none.
    pub mark: Option<char>,
    /// Whether it is enabled.
    pub enabled: bool,
    /// Whether it opens a menu of its own that holds entries: an entry's submenu, a title's
    /// menu. A title whose menu is empty (it lights with no menu, K556) is `false`; every
    /// function here reads it so.
    pub has_submenu: bool,
}

impl MnemonicItem {
    /// An item marking `mark`, enabled or not, opening a menu that holds entries or not
    /// ([`has_submenu`](Self::has_submenu)).
    #[must_use]
    pub fn new(mark: Option<char>, enabled: bool, has_submenu: bool) -> Self {
        Self {
            mark,
            enabled,
            has_submenu,
        }
    }

    /// An enabled item marking `mark` that opens no menu: an entry without a submenu.
    #[must_use]
    pub fn marking(mark: Option<char>) -> Self {
        Self::new(mark, true, false)
    }

    /// This item disabled.
    #[must_use]
    pub fn disabled(self) -> Self {
        Self {
            enabled: false,
            ..self
        }
    }

    /// This item opening a menu that holds entries: an entry with a submenu, a title whose
    /// menu is not empty.
    #[must_use]
    pub fn with_entries(self) -> Self {
        Self {
            has_submenu: true,
            ..self
        }
    }
}

/// What kind of control a window's mnemonic reaches, with the state its effect depends on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MnemonicControlKind {
    /// A push button.
    Button,
    /// A check box.
    CheckBox,
    /// A radio button, checked or not.
    Radio {
        /// Whether it is checked.
        checked: bool,
    },
    /// A group box that cannot be checked; its title carries the mark.
    GroupBox,
    /// A group box that can be checked; its title carries the mark.
    CheckableGroupBox,
    /// A label with a buddy. A label without one marks nothing: Qt shows its `&` as written
    /// (K620), so it is no control here.
    Label,
    /// A tab's title, the current tab's or not.
    Tab {
        /// Whether its tab is the current one.
        current: bool,
    },
}

/// One control of a window, as the keys see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MnemonicControl {
    /// The character its label marks, `None` where it marks none.
    pub mark: Option<char>,
    /// Whether it is enabled.
    pub enabled: bool,
    /// Whether it is shown: `false` on a tab that is not the current one (K624).
    pub shown: bool,
    /// Its kind.
    pub kind: MnemonicControlKind,
}

impl MnemonicControl {
    /// A control of `kind` marking `mark`, enabled or not, shown or not.
    #[must_use]
    pub fn new(mark: Option<char>, enabled: bool, shown: bool, kind: MnemonicControlKind) -> Self {
        Self {
            mark,
            enabled,
            shown,
            kind,
        }
    }
}

/// A key as the mnemonics see it. Keys with Ctrl, Meta or AltGr held were not measured as
/// mnemonic keys: a connector does not pass them here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MnemonicKey {
    /// Alt pressed or released alone.
    Alt,
    /// A key that types `ch`, with Alt held (`alt`) or not and Shift held (`shift`) or not.
    Char {
        /// The character the key types, in the case it types it.
        ch: char,
        /// Whether Alt is held.
        alt: bool,
        /// Whether Shift is held (Caps Lock is not Shift: it changes only `ch`'s case).
        shift: bool,
    },
}

/// What a window's mnemonic does to the control it reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MnemonicEffect {
    /// A push button is clicked; the focus stays where it was (K616, K644).
    Click,
    /// A check box, or a group box that can be checked, toggles and takes the focus (K617,
    /// K619).
    ToggleAndFocus,
    /// A radio button that is not checked is checked and takes the focus (K618).
    CheckAndFocus,
    /// The control takes the focus and nothing else: a checked radio button (K618), a push
    /// button or a check box sharing its letter (K621, K622, K644).
    Focus,
    /// A group box that cannot be checked gives the focus to its first child (K619: an enabled
    /// line edit). A group box without a child, or whose first child is disabled or takes no
    /// focus, was not measured: a connector does not act on the effect there.
    FocusFirstChild,
    /// A label gives the focus to its buddy (K620: an enabled, shown line edit). A disabled or
    /// hidden buddy was not measured: a connector does not act on the effect there.
    FocusBuddy,
    /// A tab that is not the current one becomes current; the focus stays where it was (K624).
    ShowTab,
}

/// What a key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MnemonicAction {
    /// Nothing: the key is taken and nothing changes; Alt alone changes only whether the line
    /// shows ([`mnemonic_line_shown`]).
    Nothing,
    /// No mnemonic: the key goes on to the focused widget as it was typed, a line edit inserting
    /// the letter (K626), a window without a focused widget doing nothing (K588, K625), a focused
    /// push button too (K644).
    PassOn,
    /// The menu of the bar's title at this index opens, its first entry active (K599). Whether a
    /// disabled first entry is passed over was not measured.
    OpenTitle(usize),
    /// The open menu's entry at this index is triggered, and every menu closes.
    Trigger(usize),
    /// The open menu's entry at this index becomes its active entry and opens its submenu, the
    /// submenu's first entry active, nothing triggered (K580, K642); the submenu's keys are then
    /// its own ([`mnemonic_in_open_menu`] with its entries).
    OpenSubmenu(usize),
    /// The open menu's entry at this index becomes the active one, nothing triggered; Return
    /// then triggers it (K606).
    Activate(usize),
    /// The window's control at this index takes the effect.
    Control(usize, MnemonicEffect),
}

/// What a letter's press went to, kept by the caller for the letter's next press where several
/// controls or titles share it (K605, K621, K622).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MnemonicTarget {
    /// The window's control at this index.
    Control(usize),
    /// The bar's title at this index.
    Title(usize),
}

impl MnemonicAction {
    /// The control or title this action went to, which the caller keeps as the letter's `last`
    /// ([`mnemonic_in_window`], [`mnemonic_on_closed_bar`]); `None` for the others.
    #[must_use]
    pub fn target(self) -> Option<MnemonicTarget> {
        match self {
            Self::OpenTitle(index) => Some(MnemonicTarget::Title(index)),
            Self::Control(index, _) => Some(MnemonicTarget::Control(index)),
            _ => None,
        }
    }
}

/// Whether the key `key` types the letter `mark`: the same letter in either case, a lower-case
/// mark too (K603: Alt+e opens `&edit`, Shift+o and o with Caps Lock trigger `&Open`); an
/// accented or a non-Latin letter as any other, an unaccented letter not matching an accented
/// mark (K604: Alt+é opens `&Édition`, Alt+e does not; ф triggers `&файл`; K645: Shift+Ö
/// triggers `&Öffnen`).
fn same_letter(key: char, mark: char) -> bool {
    key.to_lowercase().eq(mark.to_lowercase())
}

/// Whether `mark` is the letter `key` types.
fn marks(mark: Option<char>, key: char) -> bool {
    mark.is_some_and(|mark| same_letter(key, mark))
}

/// The member of `sharers` after `last` in their order, wrapping; the first where `last` is
/// `None`; `None` where `last` is not among them (not measured).
fn next_after(sharers: &[usize], last: Option<usize>) -> Option<usize> {
    match last {
        None => sharers.first().copied(),
        Some(last) if sharers.contains(&last) => sharers
            .iter()
            .skip_while(|&&index| index != last)
            .nth(1)
            .or(sharers.first())
            .copied(),
        Some(_) => None,
    }
}

/// The effect a window's mnemonic has on a control of `kind` it reaches alone.
fn effect(kind: MnemonicControlKind) -> Option<MnemonicEffect> {
    match kind {
        MnemonicControlKind::Button => Some(MnemonicEffect::Click),
        MnemonicControlKind::CheckBox | MnemonicControlKind::CheckableGroupBox => {
            Some(MnemonicEffect::ToggleAndFocus)
        }
        MnemonicControlKind::Radio { checked: false } => Some(MnemonicEffect::CheckAndFocus),
        MnemonicControlKind::Radio { checked: true } => Some(MnemonicEffect::Focus),
        MnemonicControlKind::GroupBox => Some(MnemonicEffect::FocusFirstChild),
        MnemonicControlKind::Label => Some(MnemonicEffect::FocusBuddy),
        MnemonicControlKind::Tab { current: false } => Some(MnemonicEffect::ShowTab),
        MnemonicControlKind::Tab { current: true } => None,
    }
}

/// What `key` does to a window whose menus are all closed: its controls `controls` in the order
/// they were made, its menu bar's titles `titles` (empty in a dialog), `last` what this letter's
/// previous press went to ([`MnemonicAction::target`]; `None` at the first press). The same in a
/// dialog as in a main window (K625, K644: a button box's `&OK` and `&Cancel` take Alt+O and
/// Alt+C), and right to left (K641).
///
/// - Alt alone: nothing (K171; K593: only the line shows while held).
/// - A letter without Alt, or Alt and Shift with a letter: no mnemonic, the key goes on
///   (K625: a plain letter does nothing on a radio button; K644: nor on a focused push button;
///   K603, K645: Alt+Shift+F and Alt+Shift+É open nothing; K616: Alt+Shift+A types `A` in a
///   focused line edit).
/// - Alt and a letter one enabled, shown control marks and no title: the control's effect: a
///   button clicked, the focus kept (K616); a check box toggled and focused (K617); a radio button
///   checked and focused, or focused where already checked (K618); a group box's first child
///   focused, or a checkable one toggled and focused (K619); a label's buddy focused (K620); a tab
///   that is not current made current, the focus kept (K624); the current tab's title: nothing
///   (K624).
/// - Alt and a letter one enabled title whose menu holds entries marks and no control: its menu
///   opens (K590, K171).
/// - Alt and a letter several enabled, shown push buttons or check boxes mark and no title: the
///   next of them after `last` takes the focus alone, in the order they were made, wrapping, the
///   first at the first press (K621, K644: Space then presses it).
/// - Alt and a letter several enabled titles mark and no control: the next of them after `last`
///   opens, in the bar's order, wrapping, the first at the first press (K605).
/// - Alt and a letter one push button and one title mark: the button takes the focus first, the
///   title's menu opens at the next press (K622).
/// - Alt and a letter a disabled title alone marks: nothing, no menu (K609).
/// - Alt and a letter no enabled, shown control and no title marks: the key goes on; a disabled
///   control or one on a tab not shown neither reacts nor counts in a tie (K623, K624, K626, K588).
/// - `None`, not measured: a disabled title sharing its letter; a marked title whose menu holds
///   no entries (K610 lit `&Empty` only by click and arrows); a tie among controls that are not
///   all push buttons or check boxes; a control other than a push button sharing its letter with a
///   title; a control and a title sharing a letter past those two presses or with more sharers; a
///   tie whose `last` is not among the sharers.
#[must_use]
pub fn mnemonic_in_window(
    controls: &[MnemonicControl],
    titles: &[MnemonicItem],
    key: MnemonicKey,
    last: Option<MnemonicTarget>,
) -> Option<MnemonicAction> {
    let ch = match key {
        MnemonicKey::Alt => return Some(MnemonicAction::Nothing),
        MnemonicKey::Char {
            ch,
            alt: true,
            shift: false,
        } => ch,
        MnemonicKey::Char { .. } => return Some(MnemonicAction::PassOn),
    };
    let live_controls: Vec<usize> = controls
        .iter()
        .enumerate()
        .filter(|(_, control)| control.enabled && control.shown && marks(control.mark, ch))
        .map(|(index, _)| index)
        .collect();
    let (live_titles, dead_titles): (Vec<usize>, Vec<usize>) = titles
        .iter()
        .enumerate()
        .filter(|(_, title)| marks(title.mark, ch))
        .map(|(index, _)| index)
        .partition(|&index| titles.get(index).is_some_and(|title| title.enabled));
    if !dead_titles.is_empty() {
        let alone = live_controls.is_empty() && live_titles.is_empty() && dead_titles.len() == 1;
        return alone.then_some(MnemonicAction::Nothing);
    }
    if live_titles
        .iter()
        .any(|&index| titles.get(index).is_none_or(|title| !title.has_submenu))
    {
        return None;
    }
    let kind = |index: usize| controls.get(index).map(|control| control.kind);
    let measured_in_a_tie = |index: &usize| {
        matches!(
            kind(*index),
            Some(MnemonicControlKind::Button | MnemonicControlKind::CheckBox)
        )
    };
    let last_control = |last: Option<MnemonicTarget>| match last {
        None => Some(None),
        Some(MnemonicTarget::Control(index)) => Some(Some(index)),
        Some(MnemonicTarget::Title(_)) => None,
    };
    let last_title = |last: Option<MnemonicTarget>| match last {
        None => Some(None),
        Some(MnemonicTarget::Title(index)) => Some(Some(index)),
        Some(MnemonicTarget::Control(_)) => None,
    };
    match (live_controls.as_slice(), live_titles.as_slice()) {
        ([], []) => Some(MnemonicAction::PassOn),
        ([index], []) => Some(
            effect(kind(*index)?).map_or(MnemonicAction::Nothing, |effect| {
                MnemonicAction::Control(*index, effect)
            }),
        ),
        ([], [index]) => Some(MnemonicAction::OpenTitle(*index)),
        (sharers, []) if sharers.iter().all(measured_in_a_tie) => {
            next_after(sharers, last_control(last)?)
                .map(|index| MnemonicAction::Control(index, MnemonicEffect::Focus))
        }
        ([], sharers) => next_after(sharers, last_title(last)?).map(MnemonicAction::OpenTitle),
        ([control], [title]) if kind(*control) == Some(MnemonicControlKind::Button) => match last {
            None => Some(MnemonicAction::Control(*control, MnemonicEffect::Focus)),
            Some(MnemonicTarget::Control(index)) if index == *control => {
                Some(MnemonicAction::OpenTitle(*title))
            }
            Some(_) => None,
        },
        _ => None,
    }
}

/// What `key` does to a menu bar whose menus are all closed, its titles `titles`, in a window
/// without other controls; `last` the title this letter's previous press opened. As
/// [`mnemonic_in_window`] with no controls: Alt alone nothing (K171, K593); Alt and a letter one
/// enabled title marks opens its menu (K590), several the next after `last`, wrapping (K605); a
/// disabled title's letter nothing (K609); a letter without Alt, Alt and Shift with a letter, or
/// one no title marks goes on (K625, K603, K645, K588); a marked title whose menu holds no
/// entries `None`, not measured.
#[must_use]
pub fn mnemonic_on_closed_bar(
    titles: &[MnemonicItem],
    key: MnemonicKey,
    last: Option<usize>,
) -> Option<MnemonicAction> {
    mnemonic_in_window(&[], titles, key, last.map(MnemonicTarget::Title))
}

/// What `key` does in an open menu, its entries `entries`, its active entry `active` (`None` in
/// a menu a click opened), the window's menu bar titles `titles` (empty where it has none). A
/// context menu is an open menu as a bar's (K643: letters, Alt and a letter, Shift and a letter
/// trigger its entries, entries sharing a letter become active in turn, Alt alone and a bar
/// title's Alt+letter do nothing); an open submenu takes the keys with its own entries (K642).
///
/// - Alt alone: nothing (K171, K593, K643).
/// - A letter, without Alt, with Shift or not, one enabled entry marks: that entry is triggered
///   and every menu closes (K580: c triggers Close, n triggers New though another entry is
///   active; K591; K603: Shift+o triggers `&Open`; K645: Shift with Ö, Ф or É triggers
///   `&Öffnen`, `&файл`, `&Écrire`), or, where it opens a submenu, the entry becomes active and
///   its submenu opens with its first entry active, nothing triggered (K580, K642); a disabled
///   entry sharing the letter does not count (K608: d triggers `&Duplicate` beside a disabled
///   `&Delete`).
/// - A letter, without Alt, several enabled entries mark: the next of them after the active entry
///   becomes active, nothing triggered, wrapping over them, the first where none is active
///   (K606, K643); where that entry opens a submenu, the submenu opens too, its first entry
///   active (K642: `&Recent` beside `Re&load`).
/// - A letter, without Alt, no enabled entry marks: nothing, the menu stays open: a letter no
///   entry marks, another title's (K580: o, marked only in the submenu, and h, the Help title's;
///   K642: a parent menu's letter in a submenu), a disabled entry's (K608).
/// - Alt and a letter one enabled entry marks and no title: as the letter alone (K607: Alt+o
///   triggers `&Open`; K642, K643).
/// - Alt and a letter titles whose menus hold entries mark and no entry: nothing, the menu stays
///   open (K580: Alt+H; K605: Alt+F with a title sharing F open; K642, K643).
/// - `None`, not measured: several enabled entries sharing the letter where the active entry is
///   not one of them; Alt and Shift with a letter; Alt with a letter several entries, a disabled
///   entry, both an entry and a title, a title whose menu holds no entries, or neither mark.
#[must_use]
pub fn mnemonic_in_open_menu(
    entries: &[MnemonicItem],
    titles: &[MnemonicItem],
    active: Option<usize>,
    key: MnemonicKey,
) -> Option<MnemonicAction> {
    let (ch, alt) = match key {
        MnemonicKey::Alt => return Some(MnemonicAction::Nothing),
        MnemonicKey::Char {
            alt: true,
            shift: true,
            ..
        } => return None,
        MnemonicKey::Char { ch, alt, .. } => (ch, alt),
    };
    let marked: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| marks(entry.mark, ch))
        .map(|(index, _)| index)
        .collect();
    let live: Vec<usize> = marked
        .iter()
        .copied()
        .filter(|&index| entries.get(index).is_some_and(|entry| entry.enabled))
        .collect();
    if alt {
        let in_titles: Vec<&MnemonicItem> = titles
            .iter()
            .filter(|title| marks(title.mark, ch))
            .collect();
        let titles_hold_entries = in_titles.iter().all(|title| title.has_submenu);
        return match (marked.as_slice(), in_titles.is_empty()) {
            ([], false) if titles_hold_entries => Some(MnemonicAction::Nothing),
            ([index], true) if live == [*index] => open_or_trigger(entries, *index),
            _ => None,
        };
    }
    match live.as_slice() {
        [] => Some(MnemonicAction::Nothing),
        [index] => open_or_trigger(entries, *index),
        sharers => {
            let next = next_after(sharers, active)?;
            let opens = entries.get(next).is_some_and(|entry| entry.has_submenu);
            Some(if opens {
                MnemonicAction::OpenSubmenu(next)
            } else {
                MnemonicAction::Activate(next)
            })
        }
    }
}

/// The entry at `index` triggered, or its submenu opened where it has one.
fn open_or_trigger(entries: &[MnemonicItem], index: usize) -> Option<MnemonicAction> {
    entries.get(index).map(|entry| {
        if entry.has_submenu {
            MnemonicAction::OpenSubmenu(index)
        } else {
            MnemonicAction::Trigger(index)
        }
    })
}

/// A key a menu bar may take while one of its titles is lit with no menu open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BarKey {
    /// The Left arrow.
    Left,
    /// The Right arrow.
    Right,
    /// The Down arrow.
    Down,
    /// Return.
    Return,
    /// Escape.
    Escape,
}

/// What a key does to a menu bar whose title at `lit` a click lit without opening a menu (a
/// title with an empty menu, K556), the bar holding the keyboard focus (`bar_focused`: after
/// Escape from a menu Left or Right had moved to, K634) or not, its titles `titles` laid out in
/// `direction`.
///
/// - The bar not holding the focus: no key reaches it; each goes on to the focused widget or the
///   window, the title staying lit (K567, K631, K635).
/// - Right: the menu of the title beside it on the screen's right opens, its first entry active,
///   wrapping round the bar: the next title left to right, the previous right to left (K635,
///   K630); Left: the one on the screen's left. The neighbour enabled and its menu holding
///   entries, as measured.
/// - Down, Return: nothing opens; the key goes on to the window (K635).
/// - Escape: the title is no longer lit; the bar keeps the focus (K635).
/// - `None`, not measured: a neighbour that is itself disabled or whose menu holds no entries, a
///   title index outside the bar.
#[must_use]
pub fn menu_bar_key_on_lit_title(
    titles: &[MnemonicItem],
    lit: usize,
    bar_focused: bool,
    direction: Direction,
    key: BarKey,
) -> Option<MenuBarAction> {
    if lit >= titles.len() {
        return None;
    }
    if !bar_focused {
        return Some(MenuBarAction::PassOn);
    }
    let count = titles.len();
    let forward = match (key, direction) {
        (BarKey::Right, Direction::Ltr) | (BarKey::Left, Direction::Rtl) => true,
        (BarKey::Left, Direction::Ltr) | (BarKey::Right, Direction::Rtl) => false,
        (BarKey::Down | BarKey::Return, _) => return Some(MenuBarAction::PassOn),
        (BarKey::Escape, _) => return Some(MenuBarAction::Unlight),
    };
    let next = if forward {
        (0..count)
            .skip_while(|&index| index != lit)
            .nth(1)
            .or((0..count).next())
    } else {
        (0..count)
            .rev()
            .skip_while(|&index| index != lit)
            .nth(1)
            .or((0..count).next_back())
    }?;
    titles
        .get(next)
        .filter(|title| title.enabled && title.has_submenu)
        .map(|_| MenuBarAction::OpenTitle(next))
}

/// What a key does to a menu bar with a lit title ([`menu_bar_key_on_lit_title`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MenuBarAction {
    /// The key goes on to the focused widget or the window; nothing on the bar changes.
    PassOn,
    /// The menu of the title at this index opens, its first entry active.
    OpenTitle(usize),
    /// The lit title is no longer lit; the bar keeps the focus.
    Unlight,
}

/// Whether a theme's labels take mnemonic keys under the mode `mode`
/// (`typography.mnemonic_underline`): under every mode stated, [`MnemonicUnderline::Never`] too,
/// whose line never shows while every key works (K595, K646); not where the theme states no mode,
/// the platform's toolkits then having no mnemonics. Where it is `false` a connector passes every
/// key on as typed and asks none of [`mnemonic_in_window`], [`mnemonic_on_closed_bar`] and
/// [`mnemonic_in_open_menu`].
#[must_use]
pub fn mnemonic_keys_active(mode: Option<MnemonicUnderline>) -> bool {
    mode.is_some()
}

/// Whether a mnemonic's line shows under the mode `mode` (`typography.mnemonic_underline`) with
/// Alt held (`alt_held`) or not: while Alt is held under [`MnemonicUnderline::WhileAltHeld`],
/// on the bar's titles, an open menu's entries and the controls alike, and not once Alt is up,
/// even in a menu Alt+letter, Right or Left opened (K593, K611, K628); always under
/// [`MnemonicUnderline::Always`], drawn as it is with Alt held (K594, K614); never under
/// [`MnemonicUnderline::Never`] (K595, K646); never where the theme states no mode (the
/// toolkits' own, which have no mnemonics).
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

    /// An enabled title whose menu holds entries.
    fn title(mark: char) -> MnemonicItem {
        MnemonicItem::marking(Some(mark)).with_entries()
    }

    /// An enabled entry without a submenu.
    fn entry(mark: char) -> MnemonicItem {
        MnemonicItem::marking(Some(mark))
    }

    /// Q15's and probe M's menu bar with marks on every first letter: File (New, Open, Close),
    /// Edit (Undo), View (Zoom).
    fn titles() -> [MnemonicItem; 3] {
        [title('F'), title('E'), title('V')]
    }

    /// File's entries: New, Open, Close.
    fn file() -> [MnemonicItem; 3] {
        [entry('N'), entry('O'), entry('C')]
    }

    fn alt(ch: char) -> MnemonicKey {
        MnemonicKey::Char {
            ch,
            alt: true,
            shift: false,
        }
    }

    fn alt_shift(ch: char) -> MnemonicKey {
        MnemonicKey::Char {
            ch,
            alt: true,
            shift: true,
        }
    }

    fn plain(ch: char) -> MnemonicKey {
        MnemonicKey::Char {
            ch,
            alt: false,
            shift: false,
        }
    }

    fn shifted(ch: char) -> MnemonicKey {
        MnemonicKey::Char {
            ch,
            alt: false,
            shift: true,
        }
    }

    fn control(mark: char, kind: MnemonicControlKind) -> MnemonicControl {
        MnemonicControl::new(Some(mark), true, true, kind)
    }

    /// The named constructors build what `new` builds.
    #[test]
    fn an_item_s_constructors_agree() {
        assert_eq!(
            MnemonicItem::marking(Some('R')).with_entries(),
            MnemonicItem::new(Some('R'), true, true)
        );
        assert_eq!(
            MnemonicItem::marking(None).disabled(),
            MnemonicItem::new(None, false, false)
        );
    }

    /// K590 (K171): Alt+F, Alt+E and Alt+V open their titles' menus; K603: Alt+e opens `&edit`,
    /// Alt+Shift+f and Alt+Shift+e nothing; K604: Alt+é opens `&Édition`, Alt+e does not; K645:
    /// Alt+Shift+É nothing.
    #[test]
    fn alt_and_a_title_s_letter_opens_its_menu() {
        for (ch, index) in [('f', 0), ('e', 1), ('v', 2), ('F', 0)] {
            assert_eq!(
                mnemonic_on_closed_bar(&titles(), alt(ch), None),
                Some(MnemonicAction::OpenTitle(index)),
                "{ch}"
            );
        }
        let lower = [title('F'), title('e')];
        assert_eq!(
            mnemonic_on_closed_bar(&lower, alt('e'), None),
            Some(MnemonicAction::OpenTitle(1))
        );
        for ch in ['F', 'E'] {
            assert_eq!(
                mnemonic_on_closed_bar(&lower, alt_shift(ch), None),
                Some(MnemonicAction::PassOn),
                "{ch}"
            );
        }
        let accented = [title('É'), title('H')];
        assert_eq!(
            mnemonic_on_closed_bar(&accented, alt('é'), None),
            Some(MnemonicAction::OpenTitle(0))
        );
        assert_eq!(
            mnemonic_on_closed_bar(&accented, alt('É'), None),
            Some(MnemonicAction::OpenTitle(0))
        );
        for key in [alt('e'), alt_shift('É')] {
            assert_eq!(
                mnemonic_on_closed_bar(&accented, key, None),
                Some(MnemonicAction::PassOn),
                "{key:?}"
            );
        }
    }

    /// K588: on a bar whose labels mark nothing Alt+F, Alt+E and Alt+V open nothing, the key
    /// going on; K171, K593: Alt alone does nothing; K625: a letter without Alt is no mnemonic.
    #[test]
    fn alt_and_an_unmarked_letter_or_alt_alone_does_nothing() {
        let unmarked = [MnemonicItem::marking(None).with_entries(); 3];
        for ch in ['f', 'e', 'v'] {
            assert_eq!(
                mnemonic_on_closed_bar(&unmarked, alt(ch), None),
                Some(MnemonicAction::PassOn),
                "{ch}"
            );
        }
        assert_eq!(
            mnemonic_on_closed_bar(&titles(), MnemonicKey::Alt, None),
            Some(MnemonicAction::Nothing)
        );
        assert_eq!(
            mnemonic_in_open_menu(&file(), &titles(), None, MnemonicKey::Alt),
            Some(MnemonicAction::Nothing)
        );
        assert_eq!(
            mnemonic_on_closed_bar(&titles(), plain('f'), None),
            Some(MnemonicAction::PassOn)
        );
    }

    /// K605: titles sharing a letter open in turn, in the bar's order, wrapping, the first at
    /// the first press; K609: a disabled title's letter opens nothing.
    #[test]
    fn titles_sharing_a_letter_open_in_turn() {
        let bar = [title('F'), title('F'), title('F'), title('H')];
        let mut last = None;
        let mut opened = Vec::new();
        for _ in 0..4 {
            let action = mnemonic_on_closed_bar(&bar, alt('f'), last);
            if let Some(MnemonicAction::OpenTitle(index)) = action {
                opened.push(index);
                last = Some(index);
            }
        }
        assert_eq!(opened, [0, 1, 2, 0]);
        let tools = [title('F'), title('T').disabled()];
        assert_eq!(
            mnemonic_on_closed_bar(&tools, alt('t'), None),
            Some(MnemonicAction::Nothing)
        );
    }

    /// K591, K580: an entry's letter triggers it, with Shift too (K603), an accented or a
    /// Cyrillic capital with Shift too (K645); one opening a submenu opens it (K642); K607: Alt
    /// and an entry's letter as the letter alone.
    #[test]
    fn an_entry_s_letter_triggers_it_or_opens_its_submenu() {
        for key in [plain('o'), shifted('O'), plain('O'), alt('o')] {
            for active in [None, Some(0)] {
                assert_eq!(
                    mnemonic_in_open_menu(&file(), &titles(), active, key),
                    Some(MnemonicAction::Trigger(1)),
                    "{key:?} {active:?}"
                );
            }
        }
        assert_eq!(
            mnemonic_in_open_menu(&file(), &titles(), None, plain('c')),
            Some(MnemonicAction::Trigger(2))
        );
        let with_recent = [entry('N'), entry('R').with_entries()];
        assert_eq!(
            mnemonic_in_open_menu(&with_recent, &titles(), None, plain('r')),
            Some(MnemonicAction::OpenSubmenu(1))
        );
        let edition = [entry('Ö'), entry('ф'), entry('É'), entry('C')];
        for (key, index) in [
            (shifted('Ö'), 0),
            (shifted('ö'), 0),
            (shifted('Ф'), 1),
            (shifted('É'), 2),
            (plain('é'), 2),
            (shifted('C'), 3),
        ] {
            assert_eq!(
                mnemonic_in_open_menu(&edition, &[title('É'), title('H')], None, key),
                Some(MnemonicAction::Trigger(index)),
                "{key:?}"
            );
        }
    }

    /// K580: a letter no entry marks does nothing, another title's too, with Alt or not; a letter
    /// on a menu whose labels mark nothing does nothing.
    #[test]
    fn a_letter_no_entry_marks_does_nothing() {
        let help = [title('F'), title('H')];
        for key in [plain('x'), plain('h'), alt('h'), alt('f')] {
            assert_eq!(
                mnemonic_in_open_menu(&file(), &help, None, key),
                Some(MnemonicAction::Nothing),
                "{key:?}"
            );
        }
        let unmarked = [MnemonicItem::marking(None); 3];
        for ch in ['n', 'o', 'c'] {
            assert_eq!(
                mnemonic_in_open_menu(&unmarked, &[], None, plain(ch)),
                Some(MnemonicAction::Nothing),
                "{ch}"
            );
        }
    }

    /// K606: entries sharing a letter become active in turn, nothing triggered, wrapping over
    /// them, the first where none is active; K608: a disabled entry's letter does nothing, and a
    /// disabled entry does not count in a tie.
    #[test]
    fn entries_sharing_a_letter_become_active_in_turn() {
        let b4 = [entry('S'), entry('S'), entry('h'), entry('O')];
        for (active, next) in [(None, 0), (Some(0), 1), (Some(1), 0)] {
            assert_eq!(
                mnemonic_in_open_menu(&b4, &[], active, plain('s')),
                Some(MnemonicAction::Activate(next)),
                "{active:?}"
            );
        }
        assert_eq!(
            mnemonic_in_open_menu(&b4, &[], None, plain('h')),
            Some(MnemonicAction::Trigger(2))
        );
        let b5 = [
            entry('N'),
            entry('P').disabled(),
            entry('D').disabled(),
            entry('D'),
        ];
        assert_eq!(
            mnemonic_in_open_menu(&b5, &[], None, plain('p')),
            Some(MnemonicAction::Nothing)
        );
        assert_eq!(
            mnemonic_in_open_menu(&b5, &[], None, plain('d')),
            Some(MnemonicAction::Trigger(3))
        );
    }

    /// K642: Q19's S2, `&Recent` (a submenu) beside `Re&load`: from no active entry r makes
    /// Recent active and opens its submenu; from Recent, r makes Reload active; from Reload, r
    /// opens Recent's submenu again. Inside the submenu a parent's letter and another title's
    /// Alt+letter do nothing.
    #[test]
    fn a_submenu_sharing_its_letter_opens_when_its_turn_comes() {
        let s2 = [
            entry('N'),
            entry('R').with_entries(),
            entry('O'),
            entry('R'),
        ];
        for (active, want) in [
            (None, MnemonicAction::OpenSubmenu(1)),
            (Some(1), MnemonicAction::Activate(3)),
            (Some(3), MnemonicAction::OpenSubmenu(1)),
        ] {
            assert_eq!(
                mnemonic_in_open_menu(&s2, &titles(), active, plain('r')),
                Some(want),
                "{active:?}"
            );
        }
        let recent = [entry('A'), entry('B'), entry('B'), entry('G')];
        for (key, want) in [
            (plain('a'), MnemonicAction::Trigger(0)),
            (alt('a'), MnemonicAction::Trigger(0)),
            (plain('g'), MnemonicAction::Trigger(3)),
            (plain('o'), MnemonicAction::Nothing),
            (alt('e'), MnemonicAction::Nothing),
        ] {
            assert_eq!(
                mnemonic_in_open_menu(&recent, &titles(), Some(0), key),
                Some(want),
                "{key:?}"
            );
        }
    }

    /// K643: a context menu, the window's bar holding File: p and Alt+p trigger Paste, Shift+p
    /// too, d steps Delete and Duplicate, x does nothing, Alt alone nothing, Alt+F nothing.
    #[test]
    fn a_context_menu_takes_the_keys_as_a_bar_s_menu() {
        let context = [
            entry('U'),
            entry('t'),
            entry('C'),
            entry('P'),
            entry('A'),
            entry('D'),
            entry('D'),
        ];
        let bar = [title('F')];
        for (key, active, want) in [
            (plain('p'), None, MnemonicAction::Trigger(3)),
            (alt('p'), None, MnemonicAction::Trigger(3)),
            (shifted('P'), None, MnemonicAction::Trigger(3)),
            (plain('t'), None, MnemonicAction::Trigger(1)),
            (plain('a'), None, MnemonicAction::Trigger(4)),
            (plain('d'), None, MnemonicAction::Activate(5)),
            (plain('d'), Some(5), MnemonicAction::Activate(6)),
            (plain('x'), None, MnemonicAction::Nothing),
            (MnemonicKey::Alt, None, MnemonicAction::Nothing),
            (alt('f'), None, MnemonicAction::Nothing),
        ] {
            assert_eq!(
                mnemonic_in_open_menu(&context, &bar, active, key),
                Some(want),
                "{key:?} {active:?}"
            );
        }
    }

    /// K616 to K620, K624: Alt and a control's letter, each kind's effect.
    #[test]
    fn alt_and_a_control_s_letter_takes_its_effect() {
        use MnemonicControlKind as Kind;
        let window = [
            control('A', Kind::Button),
            control('W', Kind::CheckBox),
            control('R', Kind::Radio { checked: true }),
            control('G', Kind::Radio { checked: false }),
            control('u', Kind::GroupBox),
            control('C', Kind::CheckableGroupBox),
            control('N', Kind::Label),
            control('T', Kind::Tab { current: true }),
            control('O', Kind::Tab { current: false }),
        ];
        let bar = [title('F')];
        for (ch, want) in [
            ('a', Some(MnemonicAction::Control(0, MnemonicEffect::Click))),
            (
                'w',
                Some(MnemonicAction::Control(1, MnemonicEffect::ToggleAndFocus)),
            ),
            ('r', Some(MnemonicAction::Control(2, MnemonicEffect::Focus))),
            (
                'g',
                Some(MnemonicAction::Control(3, MnemonicEffect::CheckAndFocus)),
            ),
            (
                'U',
                Some(MnemonicAction::Control(4, MnemonicEffect::FocusFirstChild)),
            ),
            (
                'c',
                Some(MnemonicAction::Control(5, MnemonicEffect::ToggleAndFocus)),
            ),
            (
                'n',
                Some(MnemonicAction::Control(6, MnemonicEffect::FocusBuddy)),
            ),
            ('t', Some(MnemonicAction::Nothing)),
            (
                'o',
                Some(MnemonicAction::Control(8, MnemonicEffect::ShowTab)),
            ),
            ('f', Some(MnemonicAction::OpenTitle(0))),
            ('k', Some(MnemonicAction::PassOn)),
        ] {
            for titles in [&bar[..], &bar[..0]] {
                let want = if ch == 'f' && titles.is_empty() {
                    Some(MnemonicAction::PassOn)
                } else {
                    want
                };
                assert_eq!(
                    mnemonic_in_window(&window, titles, alt(ch), None),
                    want,
                    "{ch} {}",
                    titles.len()
                );
            }
        }
        assert_eq!(
            mnemonic_in_window(&window, &bar, alt_shift('A'), None),
            Some(MnemonicAction::PassOn)
        );
        assert_eq!(
            mnemonic_in_window(&window, &bar, plain('s'), None),
            Some(MnemonicAction::PassOn)
        );
    }

    /// K621, K644: push buttons and check boxes sharing a letter take the focus in turn, in the
    /// order they were made, wrapping; K623, K624: a disabled control or one on a hidden tab
    /// neither reacts nor counts.
    #[test]
    fn controls_sharing_a_letter_take_the_focus_in_turn() {
        use MnemonicControlKind as Kind;
        let window = [
            control('S', Kind::Button),
            control('S', Kind::Button),
            control('P', Kind::Button),
            control('P', Kind::CheckBox),
            MnemonicControl::new(Some('D'), false, true, Kind::Button),
            MnemonicControl::new(Some('M'), false, true, Kind::Button),
            control('M', Kind::CheckBox),
            control('V', Kind::Button),
            MnemonicControl::new(Some('V'), true, false, Kind::CheckBox),
            MnemonicControl::new(Some('H'), true, false, Kind::Button),
        ];
        for (ch, first) in [('s', 0), ('p', 2)] {
            let mut last = None;
            let mut focused = Vec::new();
            for _ in 0..3 {
                let action = mnemonic_in_window(&window, &[], alt(ch), last);
                if let Some(MnemonicAction::Control(index, MnemonicEffect::Focus)) = action {
                    focused.push(index);
                }
                last = action.and_then(MnemonicAction::target);
            }
            assert_eq!(focused, [first, first + 1, first], "{ch}");
        }
        for (ch, want) in [
            ('d', MnemonicAction::PassOn),
            (
                'm',
                MnemonicAction::Control(6, MnemonicEffect::ToggleAndFocus),
            ),
            ('v', MnemonicAction::Control(7, MnemonicEffect::Click)),
            ('h', MnemonicAction::PassOn),
        ] {
            assert_eq!(
                mnemonic_in_window(&window, &[], alt(ch), Some(MnemonicTarget::Control(7))),
                Some(want),
                "{ch}"
            );
        }
    }

    /// K622: a control and a title sharing a letter: the control takes the focus, then the
    /// title's menu opens.
    #[test]
    fn a_control_and_a_title_sharing_a_letter_take_turns() {
        let window = [control('F', MnemonicControlKind::Button)];
        let bar = [title('F')];
        let first = mnemonic_in_window(&window, &bar, alt('f'), None);
        assert_eq!(
            first,
            Some(MnemonicAction::Control(0, MnemonicEffect::Focus))
        );
        assert_eq!(
            mnemonic_in_window(
                &window,
                &bar,
                alt('f'),
                first.and_then(MnemonicAction::target)
            ),
            Some(MnemonicAction::OpenTitle(0))
        );
    }

    /// The cases no probe has measured are answered `None`.
    #[test]
    fn what_no_probe_measured_is_not_answered() {
        use MnemonicControlKind as Kind;
        let shared = [entry('O'), entry('O'), entry('X')];
        let disabled = [entry('O').disabled()];
        assert_eq!(
            mnemonic_in_open_menu(&shared, &[], Some(2), plain('o')),
            None
        );
        assert_eq!(mnemonic_in_open_menu(&shared, &[], None, alt('o')), None);
        assert_eq!(mnemonic_in_open_menu(&disabled, &[], None, alt('o')), None);
        assert_eq!(
            mnemonic_in_open_menu(&file(), &titles(), None, alt('x')),
            None
        );
        assert_eq!(
            mnemonic_in_open_menu(&file(), &titles(), None, alt_shift('o')),
            None
        );
        let file_and_f = [entry('F')];
        assert_eq!(
            mnemonic_in_open_menu(&file_and_f, &titles(), None, alt('f')),
            None
        );
        let tie_with_disabled = [title('O'), title('O').disabled()];
        assert_eq!(
            mnemonic_on_closed_bar(&tie_with_disabled, alt('o'), None),
            None
        );
        let bar_tie = [title('O'), title('O'), title('X')];
        assert_eq!(mnemonic_on_closed_bar(&bar_tie, alt('o'), Some(2)), None);
        let window = [control('F', Kind::Button)];
        let bar = [title('F')];
        assert_eq!(
            mnemonic_in_window(&window, &bar, alt('f'), Some(MnemonicTarget::Title(0))),
            None
        );
        // a marked title whose menu holds no entries (K610 lit `&Empty` only by click and arrows)
        let empty = [title('F'), MnemonicItem::marking(Some('E'))];
        assert_eq!(mnemonic_on_closed_bar(&empty, alt('e'), None), None);
        assert_eq!(mnemonic_in_window(&[], &empty, alt('e'), None), None);
        assert_eq!(mnemonic_in_open_menu(&file(), &empty, None, alt('e')), None);
        // a disabled title beside a live control sharing its letter
        let tools = [title('F'), title('T').disabled()];
        assert_eq!(
            mnemonic_in_window(&[control('T', Kind::Button)], &tools, alt('t'), None),
            None
        );
        // ties among kinds other than push buttons and check boxes, and such a kind beside a title
        for kind in [
            Kind::Radio { checked: false },
            Kind::Radio { checked: true },
            Kind::Label,
            Kind::GroupBox,
            Kind::CheckableGroupBox,
            Kind::Tab { current: false },
        ] {
            let tie = [control('G', kind), control('G', Kind::Button)];
            assert_eq!(
                mnemonic_in_window(&tie, &[], alt('g'), None),
                None,
                "{kind:?}"
            );
            let beside_a_title = [control('F', kind)];
            assert_eq!(
                mnemonic_in_window(&beside_a_title, &bar, alt('f'), None),
                None,
                "{kind:?}"
            );
        }
        let check_box_and_title = [control('F', Kind::CheckBox)];
        assert_eq!(
            mnemonic_in_window(&check_box_and_title, &bar, alt('f'), None),
            None
        );
    }

    /// K635: Q18's bar (File, Edit, View empty, Help), View lit by a click: with the bar focused
    /// Right and Left open the neighbours on the screen, in both directions, Down and Return go
    /// on, Escape unlights; K567, K631: the bar not focused takes no key.
    #[test]
    fn a_focused_bar_s_lit_title_takes_the_arrows_and_escape() {
        let view = MnemonicItem::marking(Some('V'));
        let bar = [title('F'), title('E'), view, title('H')];
        for (direction, right, left) in [(Direction::Ltr, 3, 1), (Direction::Rtl, 1, 3)] {
            let key = |key| menu_bar_key_on_lit_title(&bar, 2, true, direction, key);
            assert_eq!(key(BarKey::Right), Some(MenuBarAction::OpenTitle(right)));
            assert_eq!(key(BarKey::Left), Some(MenuBarAction::OpenTitle(left)));
            assert_eq!(key(BarKey::Down), Some(MenuBarAction::PassOn));
            assert_eq!(key(BarKey::Return), Some(MenuBarAction::PassOn));
            assert_eq!(key(BarKey::Escape), Some(MenuBarAction::Unlight));
            for key in [BarKey::Right, BarKey::Left, BarKey::Escape] {
                assert_eq!(
                    menu_bar_key_on_lit_title(&bar, 2, false, direction, key),
                    Some(MenuBarAction::PassOn)
                );
            }
        }
        // wrapping round the bar at either end, in both directions (K629, K630, K635: "walk on
        // round the bar")
        let last_empty = [title('F'), title('E'), title('H'), view];
        let first_empty = [view, title('F'), title('E'), title('H')];
        for (titles, lit, direction, key, want) in [
            (&last_empty, 3, Direction::Ltr, BarKey::Right, 0),
            (&last_empty, 3, Direction::Rtl, BarKey::Left, 0),
            (&first_empty, 0, Direction::Ltr, BarKey::Left, 3),
            (&first_empty, 0, Direction::Rtl, BarKey::Right, 3),
        ] {
            assert_eq!(
                menu_bar_key_on_lit_title(titles, lit, true, direction, key),
                Some(MenuBarAction::OpenTitle(want)),
                "{lit} {direction:?} {key:?}"
            );
        }
        // a neighbour without entries or disabled: not measured
        assert_eq!(
            menu_bar_key_on_lit_title(&bar, 1, true, Direction::Ltr, BarKey::Right),
            None
        );
        let disabled_help = [title('F'), title('E'), view, title('H').disabled()];
        assert_eq!(
            menu_bar_key_on_lit_title(&disabled_help, 2, true, Direction::Ltr, BarKey::Right),
            None
        );
        assert_eq!(
            menu_bar_key_on_lit_title(&bar, 4, true, Direction::Ltr, BarKey::Right),
            None
        );
    }

    /// K593 to K595, K646, and no line where no mode is stated.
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

    /// K595, K646: the keys work under every stated mode, `Never` too; no mode, no keys.
    #[test]
    fn the_keys_work_under_every_stated_mode() {
        for mode in [
            MnemonicUnderline::WhileAltHeld,
            MnemonicUnderline::Always,
            MnemonicUnderline::Never,
        ] {
            assert!(mnemonic_keys_active(Some(mode)), "{mode:?}");
        }
        assert!(!mnemonic_keys_active(None));
    }
}
