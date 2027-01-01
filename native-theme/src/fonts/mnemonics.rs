//! What a key does to a window's controls, its menu bar and its menus whose labels carry
//! mnemonics, and whether a mnemonic's line shows, as KDE's Qt Widgets under Breeze do it
//! (kde-more.md K171, K580, K588 to K666, K675 to K700). Pure functions over each label's
//! marked character ([`qt_mnemonic`](crate::fonts::qt_mnemonic) reads it with Qt's rule), for
//! every connector alike: a connector asks these functions what a key does, and does it with its
//! toolkit.
//!
//! A theme's labels take mnemonic keys only where it states a mode
//! (`typography.mnemonic_underline`, [`mnemonic_keys_active`]): under every mode Breeze states,
//! `Never` too (K595, K646), and under none where it states nothing, the platform's toolkits
//! then having no mnemonics. A connector asks the key functions only where
//! [`mnemonic_keys_active`] is `true`, and passes every key on as typed elsewhere.
//!
//! A case no probe has measured is answered `None`, never guessed: among them Alt and Shift with
//! a letter in an open menu, Alt with a letter several entries or an entry and a title mark there,
//! a disabled title whose menu holds no entries, and a tie whose last press went elsewhere.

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
    /// A window's own shortcut on Alt and a letter (Qt's `QShortcut` of the window), its letter
    /// the control's mark: it shares the letter as a control does, its turn after the other
    /// controls' and before the titles' (K691, K696 to K699). The connector passes it shown
    /// (`shown: true`) and `enabled` as the shortcut's own enabled state; a disabled one beside one
    /// other control marking its letter leaves that control alone (K700); otherwise a shortcut
    /// passed disabled or not shown is answered `None` (not measured).
    Shortcut,
}

/// One control of a window, as the keys see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MnemonicControl {
    /// The character its label marks, `None` where it marks none.
    pub mark: Option<char>,
    /// Whether it is enabled.
    pub enabled: bool,
    /// Whether it is shown: `false` on a tab that is not the current one (K624); `true` for a
    /// window's shortcut ([`MnemonicControlKind::Shortcut`]).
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
    /// button, a check box or a radio button, checked or not, sharing its letter (K621, K622,
    /// K644, K647, K651, K662, K664, K677, K696 to K698).
    Focus,
    /// A group box that cannot be checked gives the focus to its first child, in the order the
    /// children were made, that is shown and takes the focus (K619, K657): a hidden child or one
    /// taking no focus (a label) is passed over; a disabled one in front stops it, nothing taking
    /// the focus; without such a child nothing changes, the key used up (K657). In a tie with a
    /// push button a group box whose first child is disabled, or that has no child, keeps its
    /// turn and nothing changes (K652); a group box holding only children that take no focus, or
    /// whose first child is hidden, was measured alone, and no such owner in a tie of three or
    /// more.
    FocusFirstChild,
    /// A label gives the focus to its buddy (K620); a buddy disabled, hidden or taking no focus
    /// takes nothing and nothing changes, the key used up (K658). In a tie with a push button a
    /// label whose buddy is disabled or hidden keeps its turn and nothing changes (K652); a buddy
    /// taking no focus was measured alone, and no such label in a tie of three or more.
    FocusBuddy,
    /// A tab that is not the current one becomes current; the focus stays where it was (K624,
    /// K649, K678).
    ShowTab,
    /// The control takes the key and nothing changes: the current tab's title, alone (K624) or
    /// on its turn in a tie (K649, K678).
    Nothing,
    /// A window's shortcut, alone owning its letter, is activated (Qt's `activated`); the focus
    /// stays where it was (K688, K690).
    Activate,
    /// A window's shortcut, on its turn where it shares its letter, is told the key is ambiguous
    /// (Qt's `activatedAmbiguously`), not activated; the focus stays where it was (K691, K696 to
    /// K699).
    ActivateAmbiguously,
}

/// What a key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MnemonicAction {
    /// Nothing: the key is used up, it goes to no other widget, and nothing changes; Alt alone
    /// changes only whether the line shows ([`mnemonic_line_shown`]).
    Nothing,
    /// No mnemonic: the key goes on as it was typed. With the menus closed
    /// ([`mnemonic_in_window`], [`mnemonic_on_closed_bar`]) to the focused widget, a line edit
    /// inserting the letter (K626), a window without a focused widget doing nothing (K588, K625),
    /// a focused push button too (K644). From an open menu of the menu bar
    /// ([`mnemonic_in_open_menu`]) past the menu to the menu bar and the window as a plain key
    /// press, the menu staying open as it was: it reaches no shortcut and no focused widget (K682:
    /// a focused field stays empty; K694: a window's shortcut on the letter is not activated, nor
    /// told the key is ambiguous, and no title opens, Alt and its letter too). A connector whose
    /// toolkit delivers the application's shortcuts and key handlers by one route (iced's
    /// subscriptions, egui's input, gpui's actions) does not deliver this key to the application:
    /// it is used up there, and the connector records as its limit that a plain key handler on the
    /// window, which Qt's key press reaches, is not reached.
    PassOn,
    /// The menu of the bar's title at this index opens, its first enabled, shown entry active,
    /// separators passed over, none where every entry is disabled (K599, K655, K659).
    OpenTitle(usize),
    /// The bar's title at this index, whose menu holds no entries, is lit with no menu open, as a
    /// click lights it; the focus stays where it was and the bar takes no key
    /// ([`menu_bar_key_on_lit_title`] with the bar not focused) (K653, K654).
    LightTitle(usize),
    /// The bar's disabled title at this index, whose menu holds entries, takes the press: no
    /// menu opens, the focus stays where it was, and the title is drawn as before (K609, measured
    /// with the title alone). Qt's bar keeps it as its active title, through Escape too, and in a
    /// tie it takes its turn as a title whose menu holds no entries does (K680, K681).
    DisabledTitle(usize),
    /// The open menu's entry at this index is triggered, and every menu closes.
    Trigger(usize),
    /// The open menu's entry at this index becomes its active entry and opens its submenu, the
    /// submenu's first enabled, shown entry active (none where every entry is disabled), nothing
    /// triggered (K580, K642, K659); the submenu's keys are then
    /// its own ([`mnemonic_in_open_menu`] with its entries).
    OpenSubmenu(usize),
    /// The open menu's entry at this index becomes the active one, nothing triggered; Return
    /// then triggers it (K606).
    Activate(usize),
    /// The window's control at this index takes the effect.
    Control(usize, MnemonicEffect),
}

/// What a letter's press went to, kept by the caller for the letter's next press where several
/// controls or titles share it (K605, K621, K622). A press whose action names no target, one made
/// while a menu was open ([`mnemonic_in_open_menu`]) among them, leaves it as it was: after a title's
/// menu was closed by Escape, the letter's next press takes the turn after that title's (K654,
/// K675); a letter pressed into a menu a click opened, whose tie had no turn before, starts at
/// the tie's first owner after the menu closed (K695).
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
    /// ([`mnemonic_in_window`], [`mnemonic_on_closed_bar`]); `None` for the others, after which
    /// the caller keeps the letter's `last` as it was (an Alt+letter press with a menu open
    /// among them, K654, K675).
    #[must_use]
    pub fn target(self) -> Option<MnemonicTarget> {
        match self {
            Self::OpenTitle(index) | Self::LightTitle(index) | Self::DisabledTitle(index) => {
                Some(MnemonicTarget::Title(index))
            }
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
fn next_after<T: Copy + PartialEq>(sharers: &[T], last: Option<T>) -> Option<T> {
    match last {
        None => sharers.first().copied(),
        Some(last) if sharers.contains(&last) => sharers
            .iter()
            .skip_while(|&&sharer| sharer != last)
            .nth(1)
            .or(sharers.first())
            .copied(),
        Some(_) => None,
    }
}

/// The effect a window's mnemonic has on a control of `kind` it reaches alone.
fn effect(kind: MnemonicControlKind) -> MnemonicEffect {
    match kind {
        MnemonicControlKind::Button => MnemonicEffect::Click,
        MnemonicControlKind::CheckBox | MnemonicControlKind::CheckableGroupBox => {
            MnemonicEffect::ToggleAndFocus
        }
        MnemonicControlKind::Radio { checked: false } => MnemonicEffect::CheckAndFocus,
        MnemonicControlKind::Radio { checked: true } => MnemonicEffect::Focus,
        MnemonicControlKind::GroupBox => MnemonicEffect::FocusFirstChild,
        MnemonicControlKind::Label => MnemonicEffect::FocusBuddy,
        MnemonicControlKind::Tab { current: false } => MnemonicEffect::ShowTab,
        MnemonicControlKind::Tab { current: true } => MnemonicEffect::Nothing,
        MnemonicControlKind::Shortcut => MnemonicEffect::Activate,
    }
}

/// The effect a control of `kind` has on its turn where it shares its letter (K621, K647 to
/// K652, K660, K662, K664, K677, K691, K696 to K699): a push button, a check box, checked or
/// not, and a radio button, checked or not, take the focus alone, a window's shortcut is told
/// the key is ambiguous, the others do what they do alone.
fn turn_effect(kind: MnemonicControlKind) -> MnemonicEffect {
    match kind {
        MnemonicControlKind::Button
        | MnemonicControlKind::CheckBox
        | MnemonicControlKind::Radio { .. } => MnemonicEffect::Focus,
        MnemonicControlKind::Shortcut => MnemonicEffect::ActivateAmbiguously,
        other => effect(other),
    }
}

/// What the press reaching the bar's title at `index` does: its menu opens, or, where the menu
/// holds no entries, the title is lit with no menu (K653); a disabled title takes the press and
/// nothing shows (K609, K680).
fn title_action(titles: &[MnemonicItem], index: usize) -> MnemonicAction {
    match titles.get(index) {
        Some(title) if !title.enabled => MnemonicAction::DisabledTitle(index),
        Some(title) if title.has_submenu => MnemonicAction::OpenTitle(index),
        _ => MnemonicAction::LightTitle(index),
    }
}

/// What `key` does to a window whose menus are all closed: its controls `controls` in the order
/// they were made, its menu bar's titles `titles` (empty in a dialog), `last` what this letter's
/// previous press went to ([`MnemonicAction::target`]; `None` at the first press; a press whose
/// action has no target, an Alt+letter press while a menu was open among them, leaves it as it
/// was, K654, K675). A `last` that is not one of the letter's sharers now (one kept from another
/// window or bar, or from before the controls changed) is answered `None`, though a tie is
/// there: the caller drops it and asks again with `None`, the first press. The same in a dialog as in a main window (K625, K644: a button box's `&OK`
/// and `&Cancel` take Alt+O and Alt+C; K677, K678), and right to left (K641).
///
/// A menu bar that is hidden or disabled is passed with no titles (`titles` empty): its titles
/// take no letter and leave every tie, the letter going to a control sharing it as though it
/// were alone, or on as typed (K688, K689, K690). A disabled bar is not passed as titles each
/// disabled: a disabled title takes the press ([`MnemonicAction::DisabledTitle`]), a disabled
/// bar's does not. Shown again (K692) or enabled again (K693), the bar takes its letters at once,
/// and the presses made while it was hidden or disabled are no tie's turns: the caller drops a
/// `last` kept from them (K692: after Alt+F clicked a button alone twice with the bar hidden, the
/// bar shown, the first press goes to the button again, the tie's first turn; K693: the same
/// after Alt+F clicked the button and Alt+E activated a window's shortcut once each with the bar
/// disabled, the bar enabled). A tie's turn taken before the bar was hidden or disabled survives
/// the hide and the disable: the caller keeps that `last` (K733: after Alt+F focused a push button
/// in a tie with a title, the bar hidden and shown, or disabled and enabled, the next Alt+F opens
/// the title, as without the hide). A window's own shortcut on Alt and a letter
/// is a control of the kind [`MnemonicControlKind::Shortcut`]; in a tie the shortcuts take their
/// turns after the other controls', in the order made, and before the titles' (K691, K696 to
/// K699).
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
///   ([`MnemonicEffect::Nothing`], K624); a window's shortcut activated, the focus kept
///   ([`MnemonicEffect::Activate`], K688, K690).
/// - Alt and a letter one enabled title marks and no control: its menu opens (K590, K171), or,
///   where it holds no entries, the title is lit with no menu, the focus kept (K653).
/// - Alt and a letter one disabled title marks and no control: the title takes the press, no menu
///   opens and nothing shows ([`MnemonicAction::DisabledTitle`], K609, K680).
/// - Alt and a letter several enabled, shown controls mark and no title, of any kinds and any
///   number: each in turn after `last`, in the order they were made, wrapping, the first at the
///   first press, takes its turn's effect: a push button, a check box or a radio button, checked
///   or not, the focus alone, nothing clicked, toggled or checked (K621, K644: Space then presses
///   it; K647, K662, K664; radio buttons of different exclusive groups or parents too, K677), a
///   label its buddy's focus, a group box its first child's focus, a checkable group box toggled
///   and focused, a tab made current, the current tab nothing (K647 to K652, K660; tabs of
///   different tab widgets too, each made current in its own, K678); a window's shortcut, after
///   the other controls, in the order the shortcuts were made, is told the key is ambiguous, the
///   focus kept ([`MnemonicEffect::ActivateAmbiguously`]; K696: a push button and a shortcut;
///   K698: two push buttons and a shortcut; K699: two shortcuts, neither ever activated).
/// - Alt and a letter several titles mark, enabled or disabled, and no control: the next of them
///   after `last` takes its turn, in the bar's order, wrapping, the first at the first press: its
///   menu opens, or it is lit where its menu holds no entries, or, disabled, it takes the press
///   with nothing shown (K605, K654, K681, K683).
/// - Alt and a letter one or more controls and one or more titles mark: the controls take their
///   turns first, in the order they were made, then the titles theirs in the bar's order, each
///   title's turn as above, whether the bar was made before the controls or after (K622, K651,
///   K654, K661, K663, K666, K675, K676, K679, K681); a window's shortcut on its turn, after the
///   other controls' and before the titles', is told the key is ambiguous, the focus kept
///   ([`MnemonicEffect::ActivateAmbiguously`], K691; K697: a push button, a shortcut and a title,
///   the title last though the bar was made first); while a menu is open a press of the letter
///   goes on past it, no title, control or window's shortcut taking it (K694: the shortcut not
///   activated, nor told the key is ambiguous), and moves no turn ([`mnemonic_in_open_menu`],
///   K654, K675, K695); after the last title's turn, its
///   menu closed by Escape or the title lit, the first control's turn comes again (K654, K661,
///   K665, K675).
/// - Alt and a letter no enabled, shown control and no title marks: the key goes on; a disabled
///   control or one on a tab not shown neither reacts nor counts in a tie (K623, K624, K626, K588).
/// - Alt and a letter a disabled window's shortcut and one other control mark, no title: the
///   shortcut leaves the tie, the control takes its effect alone (K700: a push button clicked on
///   every press, the focus kept).
/// - Answered as the cases above, though not measured apart from them: whether a tie among
///   controls follows the order they were made or their layout's (the two were the same in every
///   probe's window); a tristate check box (answered as a check box); whether the shortcuts' turns
///   come after the other controls' because they are shortcuts or because they were made after
///   them (every probe made them after; the order of the making was not varied, K696 to K699); a
///   shortcut beside controls of kinds other than a push button, or in ties larger than K697's
///   and K698's; a disabled shortcut beside one control of another kind than a push button; a
///   shortcut beside a disabled or hidden control marking its letter (answered as the shortcut
///   alone, the control not counting).
/// - `None`, not measured: a disabled title whose menu holds no entries marking the letter; a tie
///   whose `last` is not among the sharers; a window's shortcut marking the letter that is not
///   shown; a disabled one alone, beside a title alone, beside another shortcut, or beside two or
///   more owners, or two disabled ones.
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
    let marked_titles: Vec<usize> = titles
        .iter()
        .enumerate()
        .filter(|(_, title)| marks(title.mark, ch))
        .map(|(index, _)| index)
        .collect();
    let unmeasured = marked_titles.iter().any(|&index| {
        titles
            .get(index)
            .is_some_and(|title| !title.enabled && !title.has_submenu)
    });
    if unmeasured {
        return None;
    }
    let owning = |shortcuts: bool| {
        controls
            .iter()
            .enumerate()
            .filter(move |(_, control)| {
                (control.kind == MnemonicControlKind::Shortcut) == shortcuts
                    && control.enabled
                    && control.shown
                    && marks(control.mark, ch)
            })
            .map(|(index, _)| MnemonicTarget::Control(index))
    };
    let owners: Vec<MnemonicTarget> = owning(false)
        .chain(owning(true))
        .chain(marked_titles.into_iter().map(MnemonicTarget::Title))
        .collect();
    let shortcut_marking = |control: &&MnemonicControl| {
        control.kind == MnemonicControlKind::Shortcut && marks(control.mark, ch)
    };
    if controls
        .iter()
        .filter(shortcut_marking)
        .any(|control| !control.shown)
    {
        return None;
    }
    let disabled_shortcuts = controls
        .iter()
        .filter(shortcut_marking)
        .filter(|control| !control.enabled)
        .count();
    let beside_one_control = match owners.as_slice() {
        [MnemonicTarget::Control(index)] => controls
            .get(*index)
            .is_some_and(|control| control.kind != MnemonicControlKind::Shortcut),
        _ => false,
    };
    if disabled_shortcuts > 1 || (disabled_shortcuts == 1 && !beside_one_control) {
        return None;
    }
    let (target, alone) = match owners.as_slice() {
        [] => return Some(MnemonicAction::PassOn),
        [only] => (*only, true),
        sharers => (next_after(sharers, last)?, false),
    };
    Some(match target {
        MnemonicTarget::Control(index) => {
            let kind = controls.get(index)?.kind;
            let effect = if alone {
                effect(kind)
            } else {
                turn_effect(kind)
            };
            MnemonicAction::Control(index, effect)
        }
        MnemonicTarget::Title(index) => title_action(titles, index),
    })
}

/// What `key` does to a menu bar whose menus are all closed, its titles `titles`, in a window
/// without other controls; `last` the title this letter's previous press went to, kept as it was
/// after a press whose action has no target ([`MnemonicAction::target`]); a `last` that is not
/// one of the letter's sharers now (one kept from another bar) is answered `None` where titles
/// tie, and the caller drops it and asks again with `None`. As
/// [`mnemonic_in_window`] with no controls: Alt alone nothing (K171, K593); Alt and a letter one
/// enabled title marks opens its menu (K590), or lights it where its menu holds no entries (K653),
/// several the next after `last`, wrapping (K605, K654, K683); a disabled title takes the press
/// with nothing shown, alone or on its turn (K609, K680, K681); a letter without Alt, Alt and
/// Shift with a letter, or one no title marks goes on (K625, K603, K645, K588). A hidden or
/// disabled bar is passed with no titles, as to [`mnemonic_in_window`] (K688 to K690).
#[must_use]
pub fn mnemonic_on_closed_bar(
    titles: &[MnemonicItem],
    key: MnemonicKey,
    last: Option<usize>,
) -> Option<MnemonicAction> {
    mnemonic_in_window(&[], titles, key, last.map(MnemonicTarget::Title))
}

/// What `key` does in an open menu of the menu bar, its entries `entries`, its active entry
/// `active` (`None` in a menu a click opened), the window's menu bar titles `titles`; an open
/// submenu takes the keys with its own entries (K642). A context menu is answered by
/// [`mnemonic_in_context_menu`]. A key the menu does not take goes on past it to the menu bar and
/// the window, the menu staying open with its active entry ([`MnemonicAction::PassOn`]: probes
/// Q17 to Q22 and Q25 logged it reaching the `QMenuBar` and the `QMainWindow` as a key press, not
/// the focused widget and no shortcut, K682's focused field staying empty, K694's window shortcut
/// not activated; K605, K607, K608, K642, K651, K654, K682, K694); a key it takes is used up
/// ([`MnemonicAction::Nothing`] where it changes nothing).
///
/// - Alt alone: nothing (K171, K593, K643).
/// - A letter, without Alt, with Shift or not, one enabled entry marks: that entry is triggered
///   and every menu closes (K580: c triggers Close, n triggers New though another entry is
///   active; K591; K603: Shift+o triggers `&Open`; K645: Shift with Ö, Ф or É triggers
///   `&Öffnen`, `&файл`, `&Écrire`), or, where it opens a submenu, the entry becomes active and
///   its submenu opens with its first entry active, nothing triggered (K580, K642); a disabled
///   entry sharing the letter does not count (K608: d triggers `&Duplicate` beside a disabled
///   `&Delete`).
/// - A letter, without Alt, several enabled entries mark: where the active entry is one of them,
///   the next of them after it becomes active, wrapping over them (K606, K643, K687: `&Apple`
///   active, a steps `&Avocado`, `&Alpha`, `&Apple`); where none is active or the active entry
///   is none of them, wherever it lies, the first of them from the top (K606, K642; K684:
///   `&Apple` active, b makes `&Beta` active, above it, not `&Bravo` below; K685, K686), and
///   then each in turn; nothing triggered. Where that entry opens a submenu, the submenu opens
///   too, its first entry active (K642: `&Recent` beside `Re&load`). The same in a submenu as in
///   a bar's menu (K684 to K687), measured with the active entry set by the arrow keys.
/// - A letter, without Alt, no enabled entry marks: it goes on (`PassOn`), nothing changes, the
///   menu stays open: a letter no entry marks, another title's (K580: o, marked only in the
///   submenu, and h, the Help title's; K642: a parent menu's letter in a submenu; K694: e, a
///   window's shortcut's and another title's, and f, the open title's own), a disabled entry's
///   (K608).
/// - Alt and a letter one enabled entry marks and no title: as the letter alone (K607: Alt+o
///   triggers `&Open`; K642, K643).
/// - Alt and a letter titles mark, one of them at least with a menu holding entries or enabled,
///   or two or more of them, and no entry: it goes on (`PassOn`), the menu stays open, its active
///   entry kept, no title takes it and the letter's turn does not move (K580: Alt+H; K605: Alt+F
///   with a title sharing F open; K642; K651; K654: Alt+E with `&Edit`'s menu open beside an
///   empty `&Empty`; K682, K683: Alt+E with `&File`'s menu open, opened by a key or a click,
///   `&Edit` and `&Empty` sharing E, `&Edit` with entries or without; K694, K695: with `&File`'s
///   menu open, opened by a key or a click, Alt+F, File's own letter, and Alt+E, `&Edit`'s, with
///   entries or without, shared by a window's shortcut, which is not activated).
/// - A letter, with Shift or not, works alike for capital and lower-case marks, accented ones too
///   (K645, K656).
/// - `None`, not measured: several enabled entries sharing the letter where the active entry is
///   a disabled entry marking it, or is outside `entries`; Alt and Shift with a letter; Alt with a letter several entries, a disabled
///   entry, both an entry and a title, or neither mark; Alt with a letter one disabled title alone
///   marks whose menu holds no entries.
#[must_use]
pub fn mnemonic_in_open_menu(
    entries: &[MnemonicItem],
    titles: &[MnemonicItem],
    active: Option<usize>,
    key: MnemonicKey,
) -> Option<MnemonicAction> {
    in_menu(entries, titles, active, key, MenuOpener::Bar)
}

/// What `key` does in an open context menu, its entries `entries`, its active entry `active`
/// (`None` as it opens), the window's menu bar titles `titles` (empty where it has none): as
/// [`mnemonic_in_open_menu`] but that a key no entry takes is taken by the context menu and goes
/// no further ([`MnemonicAction::Nothing`]), where a bar's menu passes it on (K643, probe Q19's
/// key log: x and Alt+F reach the context menu alone, not the window). Measured there: letters,
/// Alt and a letter, Shift and a letter trigger its entries, entries sharing a letter become
/// active in turn from no active entry, a letter no entry marks, Alt alone and the Alt+letter of
/// a bar title whose menu holds entries, alone marking the letter, do nothing (K643). Answered
/// as a bar's menu, not measured in a context menu: a disabled entry's letter, an entry that
/// opens a submenu, and a letter entries share with an entry active (K684 to K687). `None`
/// besides [`mnemonic_in_open_menu`]'s cases: Alt and a letter several titles mark, or one title
/// whose menu holds no entries.
#[must_use]
pub fn mnemonic_in_context_menu(
    entries: &[MnemonicItem],
    titles: &[MnemonicItem],
    active: Option<usize>,
    key: MnemonicKey,
) -> Option<MnemonicAction> {
    in_menu(entries, titles, active, key, MenuOpener::Context)
}

/// What opened a menu, which decides where a key the menu does not take goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuOpener {
    /// A menu bar's title, or a menu it opened: the key goes on to the menu bar and the window
    /// (K605, K607, K642, K651, K654, K682).
    Bar,
    /// A context menu: the menu takes it (K643).
    Context,
}

/// [`mnemonic_in_open_menu`] and [`mnemonic_in_context_menu`], for a menu `opener` opened.
fn in_menu(
    entries: &[MnemonicItem],
    titles: &[MnemonicItem],
    active: Option<usize>,
    key: MnemonicKey,
    opener: MenuOpener,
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
    let untaken = match opener {
        MenuOpener::Bar => MnemonicAction::PassOn,
        MenuOpener::Context => MnemonicAction::Nothing,
    };
    if alt {
        let in_titles: Vec<&MnemonicItem> = titles
            .iter()
            .filter(|title| marks(title.mark, ch))
            .collect();
        let measured = match opener {
            MenuOpener::Bar => {
                in_titles.len() > 1
                    || in_titles
                        .iter()
                        .any(|title| title.has_submenu || title.enabled)
            }
            MenuOpener::Context => matches!(in_titles.as_slice(), [title] if title.has_submenu),
        };
        return match (marked.as_slice(), in_titles.is_empty()) {
            ([], false) if measured => Some(untaken),
            ([index], true) if live == [*index] => open_or_trigger(entries, *index),
            _ => None,
        };
    }
    match live.as_slice() {
        [] => Some(untaken),
        [index] => open_or_trigger(entries, *index),
        sharers => {
            // the active entry one of them: the next after it; any other, wherever it lies:
            // the first of them (K642, K684 to K687)
            let from = match active {
                Some(index) if sharers.contains(&index) => Some(index),
                Some(index) if entries.get(index).is_none() || marked.contains(&index) => {
                    return None;
                }
                _ => None,
            };
            let next = next_after(sharers, from)?;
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

/// What a key does to a menu bar whose title at `lit` a click or its Alt+letter lit without
/// opening a menu (a title with an empty menu, K556, K653: lit by Alt+letter, the bar does not
/// take the focus), the bar holding the keyboard focus (`bar_focused`: after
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
/// (`typography.mnemonic_underline`): under every mode stated but
/// [`MnemonicUnderline::NoMnemonics`], [`MnemonicUnderline::Never`] too, whose line never shows
/// while every key works (K595, K646); not where the theme states no mode. Where it is `true` the
/// keys are Qt's, as kde-more.md K616 to K679 read them (a click or the focus per kind of control,
/// the turns and ties of a shared letter, the bar's titles and an open menu's entries), and a
/// connector asks [`mnemonic_in_window`], [`mnemonic_on_closed_bar`] and
/// [`mnemonic_in_open_menu`] for each key's effect; where it is `false` it passes every key on as
/// typed and asks none of them.
#[must_use]
pub fn mnemonic_keys_active(mode: Option<MnemonicUnderline>) -> bool {
    !matches!(mode, None | Some(MnemonicUnderline::NoMnemonics))
}

/// Whether a mnemonic's line shows under the mode `mode` (`typography.mnemonic_underline`) with
/// Alt held (`alt_held`, `true` once it has been down for `typography.mnemonic_delay_ms`, where
/// that is stated) or not: while Alt is held under [`MnemonicUnderline::WhileAltHeld`],
/// on the bar's titles, an open menu's entries and the controls alike, and not once Alt is up,
/// even in a menu Alt+letter, Right or Left opened (K593, K611, K628); always under
/// [`MnemonicUnderline::Always`], drawn as it is with Alt held (K594, K614); never under
/// [`MnemonicUnderline::Never`] (K595, K646) or [`MnemonicUnderline::NoMnemonics`]; never where
/// the theme states no mode. A disabled title shows it as an enabled one does, in
/// its disabled colours, and so do the titles of a disabled bar, whose letters take no key
/// (K609, K690).
#[must_use]
pub fn mnemonic_line_shown(mode: Option<MnemonicUnderline>, alt_held: bool) -> bool {
    match mode {
        Some(MnemonicUnderline::WhileAltHeld) => alt_held,
        Some(MnemonicUnderline::Always) => true,
        Some(MnemonicUnderline::Never | MnemonicUnderline::NoMnemonics) | None => false,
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
    /// the first press; K609, K680: a disabled title's letter opens nothing.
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
        for last in [None, Some(1)] {
            assert_eq!(
                mnemonic_on_closed_bar(&tools, alt('t'), last),
                Some(MnemonicAction::DisabledTitle(1))
            );
        }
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

    /// K580: a letter no entry marks does nothing in a bar's menu, another title's too, with Alt
    /// or not, and goes on past the menu to the bar and the window (probe Q17's key log: h, and
    /// K607's Alt+e, reach the `QMenuBar` and the `QMainWindow`); a letter on a menu whose labels
    /// mark nothing likewise.
    #[test]
    fn a_letter_no_entry_marks_does_nothing() {
        let help = [title('F'), title('H')];
        for key in [plain('x'), plain('h'), alt('h'), alt('f')] {
            assert_eq!(
                mnemonic_in_open_menu(&file(), &help, None, key),
                Some(MnemonicAction::PassOn),
                "{key:?}"
            );
        }
        let unmarked = [MnemonicItem::marking(None); 3];
        for ch in ['n', 'o', 'c'] {
            assert_eq!(
                mnemonic_in_open_menu(&unmarked, &[], None, plain(ch)),
                Some(MnemonicAction::PassOn),
                "{ch}"
            );
        }
    }

    /// K606: entries sharing a letter become active in turn, nothing triggered, wrapping over
    /// them, the first where none is active; K608: a disabled entry's letter does nothing, going
    /// on to the bar and the window (probe Q17's key log), and a disabled entry does not count in
    /// a tie.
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
            Some(MnemonicAction::PassOn)
        );
        assert_eq!(
            mnemonic_in_open_menu(&b5, &[], None, plain('d')),
            Some(MnemonicAction::Trigger(3))
        );
    }

    /// K642: Q19's S2, `&Recent` (a submenu) beside `Re&load`: from no active entry r makes
    /// Recent active and opens its submenu; from Recent, r makes Reload active; from Reload, r
    /// opens Recent's submenu again. Inside the submenu a parent's letter and another title's
    /// Alt+letter do nothing and go on to the bar and the window (probe Q19's key log).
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
            (plain('o'), MnemonicAction::PassOn),
            (alt('e'), MnemonicAction::PassOn),
        ] {
            assert_eq!(
                mnemonic_in_open_menu(&recent, &titles(), Some(0), key),
                Some(want),
                "{key:?}"
            );
        }
        // b, b, b, b from `&Alpha` active, none of b's sharers: Beta, Bravo, Beta, Bravo
        let mut active = Some(0);
        for want in [1, 2, 1, 2] {
            let pressed = mnemonic_in_open_menu(&recent, &titles(), active, plain('b'));
            assert_eq!(pressed, Some(MnemonicAction::Activate(want)), "{active:?}");
            active = Some(want);
        }
    }

    /// K684 to K687 (probe Q23): `&Alpha`, `&Beta`, `&Apple`, `&Bravo`, `&Avocado`, File's own
    /// entries or `&Recent`'s submenu's (the same answers), the bar `&File`, `&Edit`; entry k
    /// active, the letter four times. The active entry a sharer: the next after it, wrapping
    /// (K687); not a sharer, wherever it lies: the first sharer (K684 between sharers, K685
    /// below them all, K686 above them all), then in turn. Nothing triggered.
    #[test]
    fn a_shared_letter_starts_at_the_first_sharer_unless_the_active_entry_shares_it() {
        let entries = [entry('A'), entry('B'), entry('A'), entry('B'), entry('A')];
        let bar = [title('F'), title('E')];
        let measured: [(usize, char, [usize; 4]); 10] = [
            (0, 'a', [2, 4, 0, 2]),
            (0, 'b', [1, 3, 1, 3]),
            (1, 'a', [0, 2, 4, 0]),
            (1, 'b', [3, 1, 3, 1]),
            (2, 'a', [4, 0, 2, 4]),
            (2, 'b', [1, 3, 1, 3]),
            (3, 'a', [0, 2, 4, 0]),
            (3, 'b', [1, 3, 1, 3]),
            (4, 'a', [0, 2, 4, 0]),
            (4, 'b', [1, 3, 1, 3]),
        ];
        for (start, letter, steps) in measured {
            let mut active = Some(start);
            for want in steps {
                let pressed = mnemonic_in_open_menu(&entries, &bar, active, plain(letter));
                assert_eq!(
                    pressed,
                    Some(MnemonicAction::Activate(want)),
                    "{start} {letter} {active:?}"
                );
                active = Some(want);
            }
        }
    }

    /// K643: a context menu, the window's bar holding File: p and Alt+p trigger Paste, Shift+p
    /// too, d steps Delete and Duplicate, x does nothing, Alt alone nothing, Alt+F nothing, the
    /// last three taken by the context menu (probe Q19's key log: x and Alt+F reach it alone),
    /// where a bar's menu passes x and Alt+F on; Alt and a letter two titles mark, not measured
    /// there.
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
                mnemonic_in_context_menu(&context, &bar, active, key),
                Some(want),
                "{key:?} {active:?}"
            );
        }
        for key in [plain('x'), alt('f')] {
            assert_eq!(
                mnemonic_in_open_menu(&context, &bar, None, key),
                Some(MnemonicAction::PassOn),
                "{key:?}"
            );
        }
        let shared = [title('F'), title('F')];
        assert_eq!(
            mnemonic_in_context_menu(&context, &shared, None, alt('f')),
            None
        );
        assert_eq!(
            mnemonic_in_context_menu(
                &context,
                &[MnemonicItem::marking(Some('F'))],
                None,
                alt('f')
            ),
            None
        );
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
            (
                't',
                Some(MnemonicAction::Control(7, MnemonicEffect::Nothing)),
            ),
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
        // a disabled entry marking the letter active among enabled sharers; an active entry
        // outside the menu
        let beside = [entry('O').disabled(), entry('O'), entry('O')];
        assert_eq!(
            mnemonic_in_open_menu(&beside, &[], Some(0), plain('o')),
            None
        );
        assert_eq!(
            mnemonic_in_open_menu(&shared, &[], Some(3), plain('o')),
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
        // a disabled title whose menu holds no entries, alone, in a tie, beside a control
        let void = MnemonicItem::marking(Some('O')).disabled();
        for bar in [vec![title('F'), void], vec![title('O'), void]] {
            assert_eq!(mnemonic_on_closed_bar(&bar, alt('o'), None), None);
            assert_eq!(
                mnemonic_in_window(&[control('O', Kind::Button)], &bar, alt('o'), None),
                None
            );
        }
        let bar_tie = [title('O'), title('O'), title('X')];
        assert_eq!(mnemonic_on_closed_bar(&bar_tie, alt('o'), Some(2)), None);
        let window = [control('F', Kind::Button)];
        // a last press that went to none of the sharers
        let bar = [title('F'), title('X')];
        for last in [MnemonicTarget::Title(1), MnemonicTarget::Control(3)] {
            assert_eq!(
                mnemonic_in_window(&window, &bar, alt('f'), Some(last)),
                None,
                "{last:?}"
            );
        }
        let pair = [control('G', Kind::Label), control('G', Kind::Button)];
        assert_eq!(
            mnemonic_in_window(&pair, &[], alt('g'), Some(MnemonicTarget::Control(5))),
            None
        );
        // Alt with only one title, disabled, whose menu holds no entries, another menu open
        let empty = [title('F'), MnemonicItem::marking(Some('E')).disabled()];
        assert_eq!(mnemonic_in_open_menu(&file(), &empty, None, alt('e')), None);
    }

    /// The turns of `window`'s letter `ch` over `presses` presses, from the first; a tab made
    /// current becomes the current one of the window's tabs, as one tab bar's.
    fn turns(
        mut window: Vec<MnemonicControl>,
        titles: &[MnemonicItem],
        ch: char,
        presses: usize,
    ) -> Vec<Option<MnemonicAction>> {
        let mut last = None;
        let mut actions = Vec::new();
        for _ in 0..presses {
            let action = mnemonic_in_window(&window, titles, alt(ch), last);
            if let Some(MnemonicAction::Control(shown, MnemonicEffect::ShowTab)) = action {
                for (index, control) in window.iter_mut().enumerate() {
                    if let MnemonicControlKind::Tab { current } = &mut control.kind {
                        *current = index == shown;
                    }
                }
            }
            if let Some(target) = action.and_then(MnemonicAction::target) {
                last = Some(target);
            }
            actions.push(action);
        }
        actions
    }

    /// A step of a probe's key sequence: Alt and the letter, or Escape pressed twice (the open
    /// menu closed, the lit title left lit or not, as the probe found).
    #[derive(Clone, Copy)]
    enum Step {
        Press,
        Escape,
    }

    /// The probes' forms: x, the letter then Escape twice, five times; p, the letter five times,
    /// Escape twice, the letter twice; q, the letter four times, Escape twice, the letter twice.
    const X: [Step; 10] = [
        Step::Press,
        Step::Escape,
        Step::Press,
        Step::Escape,
        Step::Press,
        Step::Escape,
        Step::Press,
        Step::Escape,
        Step::Press,
        Step::Escape,
    ];
    const P: [Step; 8] = [
        Step::Press,
        Step::Press,
        Step::Press,
        Step::Press,
        Step::Press,
        Step::Escape,
        Step::Press,
        Step::Press,
    ];
    const Q: [Step; 7] = [
        Step::Press,
        Step::Press,
        Step::Press,
        Step::Press,
        Step::Escape,
        Step::Press,
        Step::Press,
    ];

    /// What each press of Alt and `ch` does over `steps`, a connector's way: with a title's menu
    /// open (from `menus`, by the title's index, its first entry active) the open menu takes the
    /// key, otherwise the window; the letter's `last` kept where an action names no target.
    fn session(
        controls: &[MnemonicControl],
        titles: &[MnemonicItem],
        menus: &[Vec<MnemonicItem>],
        ch: char,
        steps: &[Step],
    ) -> Vec<Option<MnemonicAction>> {
        let mut last = None;
        let mut open: Option<usize> = None;
        let mut actions = Vec::new();
        for step in steps {
            match step {
                Step::Escape => open = None,
                Step::Press => {
                    let action = match open.and_then(|title| menus.get(title)) {
                        Some(entries) => mnemonic_in_open_menu(entries, titles, Some(0), alt(ch)),
                        None => mnemonic_in_window(controls, titles, alt(ch), last),
                    };
                    if let Some(MnemonicAction::OpenTitle(title)) = action {
                        open = Some(title);
                    }
                    if let Some(target) = action.and_then(MnemonicAction::target) {
                        last = Some(target);
                    }
                    actions.push(action);
                }
            }
        }
        actions
    }

    /// K647 to K650, K652: two controls of other kinds sharing a letter take turns in the order
    /// they were made, wrapping, each its turn's effect: a radio button the focus, not checked; a
    /// label its buddy's focus; a tab made current, the current one nothing; a group box its first
    /// child's focus; a checkable group box toggled and focused.
    #[test]
    fn two_controls_of_other_kinds_sharing_a_letter_take_turns() {
        use MnemonicControlKind as Kind;
        use MnemonicEffect as Effect;
        let radio = Kind::Radio { checked: false };
        let tab = Kind::Tab { current: false };
        let current = Kind::Tab { current: true };
        let on = |index, effect| Some(MnemonicAction::Control(index, effect));
        for (kinds, want) in [
            (
                [radio, radio],
                [
                    on(0, Effect::Focus),
                    on(1, Effect::Focus),
                    on(0, Effect::Focus),
                ],
            ),
            (
                [radio, Kind::Button],
                [
                    on(0, Effect::Focus),
                    on(1, Effect::Focus),
                    on(0, Effect::Focus),
                ],
            ),
            (
                [Kind::Button, radio],
                [
                    on(0, Effect::Focus),
                    on(1, Effect::Focus),
                    on(0, Effect::Focus),
                ],
            ),
            (
                [Kind::Label, Kind::Button],
                [
                    on(0, Effect::FocusBuddy),
                    on(1, Effect::Focus),
                    on(0, Effect::FocusBuddy),
                ],
            ),
            (
                [Kind::Label, Kind::Label],
                [
                    on(0, Effect::FocusBuddy),
                    on(1, Effect::FocusBuddy),
                    on(0, Effect::FocusBuddy),
                ],
            ),
            (
                [tab, Kind::Button],
                [
                    on(0, Effect::ShowTab),
                    on(1, Effect::Focus),
                    on(0, Effect::Nothing),
                ],
            ),
            (
                [current, Kind::Button],
                [
                    on(0, Effect::Nothing),
                    on(1, Effect::Focus),
                    on(0, Effect::Nothing),
                ],
            ),
            (
                [tab, tab],
                [
                    on(0, Effect::ShowTab),
                    on(1, Effect::ShowTab),
                    on(0, Effect::ShowTab),
                ],
            ),
            (
                [current, tab],
                [
                    on(0, Effect::Nothing),
                    on(1, Effect::ShowTab),
                    on(0, Effect::ShowTab),
                ],
            ),
            (
                [Kind::GroupBox, Kind::Button],
                [
                    on(0, Effect::FocusFirstChild),
                    on(1, Effect::Focus),
                    on(0, Effect::FocusFirstChild),
                ],
            ),
            (
                [Kind::Button, Kind::CheckableGroupBox],
                [
                    on(0, Effect::Focus),
                    on(1, Effect::ToggleAndFocus),
                    on(0, Effect::Focus),
                ],
            ),
        ] {
            let window = kinds.map(|kind| control('G', kind)).to_vec();
            assert_eq!(turns(window, &[], 'g', 3), want, "{kinds:?}");
        }
    }

    /// K622, K651: a control and a title sharing a letter: the control takes its turn's effect,
    /// then the title's menu opens, its first entry active; with the menu open the letter does
    /// nothing and goes on to the bar and the window (probe Q20's key log).
    #[test]
    fn a_control_of_any_kind_and_a_title_sharing_a_letter_take_turns() {
        use MnemonicControlKind as Kind;
        use MnemonicEffect as Effect;
        let bar = [title('G')];
        for (kind, effect) in [
            (Kind::Button, Effect::Focus),
            (Kind::Radio { checked: false }, Effect::Focus),
            (Kind::Label, Effect::FocusBuddy),
            (Kind::Tab { current: false }, Effect::ShowTab),
            (Kind::Tab { current: true }, Effect::Nothing),
            (Kind::GroupBox, Effect::FocusFirstChild),
            (Kind::CheckableGroupBox, Effect::ToggleAndFocus),
        ] {
            assert_eq!(
                turns(vec![control('G', kind)], &bar, 'g', 2),
                [
                    Some(MnemonicAction::Control(0, effect)),
                    Some(MnemonicAction::OpenTitle(0))
                ],
                "{kind:?}"
            );
        }
        let go = [entry('B'), entry('F')];
        assert_eq!(
            mnemonic_in_open_menu(&go, &bar, Some(0), alt('g')),
            Some(MnemonicAction::PassOn)
        );
    }

    /// K653: Alt and the letter of a title whose menu holds no entries lights it, no menu, again
    /// too; another title's letter opens its menu. K654: such a title takes its turn among titles
    /// and beside a push button, whose turn then comes again. K655: a title whose entries are all
    /// disabled opens its menu.
    #[test]
    fn a_title_without_entries_is_lit_with_no_menu() {
        let empty = MnemonicItem::marking(Some('E'));
        let bar = [title('F'), empty, title('H')];
        assert_eq!(
            mnemonic_on_closed_bar(&bar, alt('e'), None),
            Some(MnemonicAction::LightTitle(1))
        );
        assert_eq!(
            mnemonic_on_closed_bar(&bar, alt('e'), Some(1)),
            Some(MnemonicAction::LightTitle(1))
        );
        assert_eq!(
            mnemonic_on_closed_bar(&bar, alt('h'), None),
            Some(MnemonicAction::OpenTitle(2))
        );
        for (shared, want) in [
            (
                [title('E'), empty, title('H')],
                [
                    MnemonicAction::OpenTitle(0),
                    MnemonicAction::LightTitle(1),
                    MnemonicAction::OpenTitle(0),
                ],
            ),
            (
                [empty, title('E'), title('H')],
                [
                    MnemonicAction::LightTitle(0),
                    MnemonicAction::OpenTitle(1),
                    MnemonicAction::LightTitle(0),
                ],
            ),
        ] {
            let mut last = None;
            for want in want {
                let action = mnemonic_on_closed_bar(&shared, alt('e'), last);
                assert_eq!(action, Some(want), "{shared:?}");
                last = action
                    .and_then(MnemonicAction::target)
                    .and_then(|target| match target {
                        MnemonicTarget::Title(index) => Some(index),
                        MnemonicTarget::Control(_) => None,
                    });
            }
        }
        // `&Edit`'s menu open: Alt+E does nothing and goes on (as K605)
        assert_eq!(
            mnemonic_in_open_menu(
                &[entry('U'), entry('R')],
                &[title('E'), empty],
                Some(0),
                alt('e')
            ),
            Some(MnemonicAction::PassOn)
        );
        assert_eq!(
            turns(
                vec![control('E', MnemonicControlKind::Button)],
                &[title('F'), empty],
                'e',
                3
            ),
            [
                Some(MnemonicAction::Control(0, MnemonicEffect::Focus)),
                Some(MnemonicAction::LightTitle(1)),
                Some(MnemonicAction::Control(0, MnemonicEffect::Focus)),
            ]
        );
        let void = [MnemonicItem::marking(Some('V')).with_entries()];
        assert_eq!(
            mnemonic_on_closed_bar(&void, alt('v'), None),
            Some(MnemonicAction::OpenTitle(0))
        );
    }

    /// K660, K662, K664: a tie of any size and kinds takes turns in the order the controls were
    /// made, wrapping, each its pair's effect; a check box and a radio button, checked or not,
    /// take the focus alone.
    #[test]
    fn a_tie_of_any_size_takes_turns_each_its_pair_s_effect() {
        use MnemonicControlKind as Kind;
        use MnemonicEffect as Effect;
        let radio = Kind::Radio { checked: false };
        let checked = Kind::Radio { checked: true };
        let tab = Kind::Tab { current: false };
        let on = |index, effect| Some(MnemonicAction::Control(index, effect));
        for (kinds, want) in [
            (
                vec![Kind::Button, radio, Kind::Label],
                vec![
                    on(0, Effect::Focus),
                    on(1, Effect::Focus),
                    on(2, Effect::FocusBuddy),
                    on(0, Effect::Focus),
                    on(1, Effect::Focus),
                ],
            ),
            (
                vec![radio, radio, tab],
                vec![
                    on(0, Effect::Focus),
                    on(1, Effect::Focus),
                    on(2, Effect::ShowTab),
                    on(0, Effect::Focus),
                    on(1, Effect::Focus),
                ],
            ),
            (
                vec![Kind::CheckableGroupBox, Kind::Button, radio],
                vec![
                    on(0, Effect::ToggleAndFocus),
                    on(1, Effect::Focus),
                    on(2, Effect::Focus),
                    on(0, Effect::ToggleAndFocus),
                    on(1, Effect::Focus),
                ],
            ),
            (
                vec![tab, Kind::Label, radio],
                vec![
                    on(0, Effect::ShowTab),
                    on(1, Effect::FocusBuddy),
                    on(2, Effect::Focus),
                    on(0, Effect::Nothing),
                    on(1, Effect::FocusBuddy),
                ],
            ),
            (
                vec![Kind::CheckBox, radio, Kind::Label],
                vec![
                    on(0, Effect::Focus),
                    on(1, Effect::Focus),
                    on(2, Effect::FocusBuddy),
                    on(0, Effect::Focus),
                    on(1, Effect::Focus),
                ],
            ),
            (
                vec![Kind::Button, radio, Kind::Label, tab],
                vec![
                    on(0, Effect::Focus),
                    on(1, Effect::Focus),
                    on(2, Effect::FocusBuddy),
                    on(3, Effect::ShowTab),
                    on(0, Effect::Focus),
                    on(1, Effect::Focus),
                ],
            ),
            (
                vec![Kind::CheckBox, Kind::CheckableGroupBox],
                vec![
                    on(0, Effect::Focus),
                    on(1, Effect::ToggleAndFocus),
                    on(0, Effect::Focus),
                ],
            ),
            (
                vec![Kind::Label, Kind::CheckBox],
                vec![
                    on(0, Effect::FocusBuddy),
                    on(1, Effect::Focus),
                    on(0, Effect::FocusBuddy),
                ],
            ),
            (
                vec![checked, radio],
                vec![
                    on(0, Effect::Focus),
                    on(1, Effect::Focus),
                    on(0, Effect::Focus),
                ],
            ),
            (
                vec![Kind::GroupBox, checked],
                vec![
                    on(0, Effect::FocusFirstChild),
                    on(1, Effect::Focus),
                    on(0, Effect::FocusFirstChild),
                ],
            ),
        ] {
            let presses = want.len();
            let window = kinds.iter().map(|&kind| control('G', kind)).collect();
            assert_eq!(turns(window, &[], 'g', presses), want, "{kinds:?}");
        }
    }

    /// K661, K663, K664, K665: controls and one title sharing a letter: the controls' turns in
    /// the order they were made, then the title's menu opens or the title is lit; after it, its
    /// menu closed by Escape or the title lit, the first control's turn again, for every kind.
    #[test]
    fn controls_and_a_title_take_turns_the_title_last() {
        use MnemonicControlKind as Kind;
        use MnemonicEffect as Effect;
        let on = |index, effect| Some(MnemonicAction::Control(index, effect));
        let radio = Kind::Radio { checked: false };
        let bar = [title('G')];
        assert_eq!(
            turns(
                vec![control('G', Kind::Button), control('G', radio)],
                &bar,
                'g',
                5
            ),
            [
                on(0, Effect::Focus),
                on(1, Effect::Focus),
                Some(MnemonicAction::OpenTitle(0)),
                on(0, Effect::Focus),
                on(1, Effect::Focus),
            ]
        );
        assert_eq!(
            turns(
                vec![control('G', radio), control('G', Kind::Label)],
                &bar,
                'g',
                3
            ),
            [
                on(0, Effect::Focus),
                on(1, Effect::FocusBuddy),
                Some(MnemonicAction::OpenTitle(0)),
            ]
        );
        let empty = [MnemonicItem::marking(Some('E'))];
        for (kind, effect) in [
            (Kind::Button, Effect::Focus),
            (radio, Effect::Focus),
            (Kind::Radio { checked: true }, Effect::Focus),
            (Kind::CheckBox, Effect::Focus),
            (Kind::Label, Effect::FocusBuddy),
            (Kind::Tab { current: true }, Effect::Nothing),
            (Kind::GroupBox, Effect::FocusFirstChild),
            (Kind::CheckableGroupBox, Effect::ToggleAndFocus),
        ] {
            assert_eq!(
                turns(vec![control('G', kind)], &bar, 'g', 3),
                [
                    on(0, effect),
                    Some(MnemonicAction::OpenTitle(0)),
                    on(0, effect),
                ],
                "{kind:?}"
            );
            assert_eq!(
                turns(vec![control('E', kind)], &empty, 'e', 5),
                [
                    on(0, effect),
                    Some(MnemonicAction::LightTitle(0)),
                    on(0, effect),
                    Some(MnemonicAction::LightTitle(0)),
                    on(0, effect),
                ],
                "{kind:?}"
            );
        }
        assert_eq!(
            turns(
                vec![control('E', radio), control('E', Kind::Button)],
                &empty,
                'e',
                5
            ),
            [
                on(0, Effect::Focus),
                on(1, Effect::Focus),
                Some(MnemonicAction::LightTitle(0)),
                on(0, Effect::Focus),
                on(1, Effect::Focus),
            ]
        );
    }

    /// K654's E2_cycle, a connector's way: Alt+E opens `&Edit`; Alt+E with its menu open does
    /// nothing, going on to the bar and the window, and keeps the letter's turn, so after Escape
    /// Alt+E lights `&Empty`, then opens `&Edit` again, and after Escape lights `&Empty`.
    #[test]
    fn a_press_into_an_open_menu_keeps_the_letter_s_turn() {
        use MnemonicAction::{LightTitle, OpenTitle, PassOn};
        let bar = [title('E'), MnemonicItem::marking(Some('E')), title('H')];
        let menus = [vec![entry('U'), entry('R')], vec![], vec![entry('A')]];
        let steps = [
            Step::Press,
            Step::Press,
            Step::Escape,
            Step::Press,
            Step::Press,
            Step::Escape,
            Step::Press,
        ];
        assert_eq!(
            session(&[], &bar, &menus, 'e', &steps),
            [
                Some(OpenTitle(0)),
                Some(PassOn),
                Some(LightTitle(1)),
                Some(OpenTitle(0)),
                Some(LightTitle(1)),
            ]
        );
    }

    /// The bar of probe Q22's windows: `&File` [`&New`] first, then `rest`, each with its menu's
    /// entries: `&Go` [`&Back`, `&Forward`], `&Gear` [`&Tools`, `&Options`], `&Gone` none.
    fn q22_bar(rest: &[(MnemonicItem, &[MnemonicItem])]) -> Q22Bar {
        let mut titles = vec![title('F')];
        let mut menus = vec![q22_file().to_vec()];
        for (item, entries) in rest {
            titles.push(*item);
            menus.push(entries.to_vec());
        }
        (titles, menus)
    }

    type Q22Bar = (Vec<MnemonicItem>, Vec<Vec<MnemonicItem>>);

    fn q22_file() -> [MnemonicItem; 1] {
        [entry('N')]
    }

    fn q22_go() -> [MnemonicItem; 2] {
        [entry('B'), entry('F')]
    }

    fn q22_gear() -> [MnemonicItem; 2] {
        [entry('T'), entry('O')]
    }

    /// K675, K676: one control (a push button, a radio button not checked) sharing G with two
    /// titles, both with entries or one without, in both bar orders: the control's turn (the
    /// focus), then each title's in the bar's order, wrapping; a press with a menu open does
    /// nothing, goes on to the bar and the window, and moves no turn; without the control the
    /// titles alternate.
    #[test]
    fn a_control_and_two_titles_take_turns_in_the_bar_s_order() {
        use MnemonicAction::{Control, LightTitle, OpenTitle, PassOn};
        let open = |index| Some(OpenTitle(index));
        let lit = |index| Some(LightTitle(index));
        let none = Some(PassOn);
        let go = MnemonicItem::marking(Some('G')).with_entries();
        let gone = MnemonicItem::marking(Some('G'));
        let two = q22_bar(&[(go, &q22_go()), (go, &q22_gear())]);
        let te = q22_bar(&[(go, &q22_go()), (gone, &[])]);
        let et = q22_bar(&[(gone, &[]), (go, &q22_go())]);
        for kind in [
            MnemonicControlKind::Button,
            MnemonicControlKind::Radio { checked: false },
        ] {
            let window = [control('G', kind)];
            let focus = Some(Control(0, MnemonicEffect::Focus));
            for ((titles, menus), steps, want) in [
                (&two, &X[..], vec![focus, open(1), open(2), focus, open(1)]),
                (
                    &two,
                    &P[..],
                    vec![focus, open(1), none, none, none, open(2), none],
                ),
                (&te, &X[..], vec![focus, open(1), lit(2), focus, open(1)]),
                (
                    &te,
                    &P[..],
                    vec![focus, open(1), none, none, none, lit(2), focus],
                ),
                (&et, &X[..], vec![focus, lit(1), open(2), focus, lit(1)]),
                (
                    &et,
                    &P[..],
                    vec![focus, lit(1), open(2), none, none, focus, lit(1)],
                ),
            ] {
                assert_eq!(
                    session(&window, titles, menus, 'g', steps),
                    want,
                    "{kind:?} {titles:?}"
                );
            }
        }
        for ((titles, menus), steps, want) in [
            (
                &two,
                &X[..],
                vec![open(1), open(2), open(1), open(2), open(1)],
            ),
            (
                &two,
                &P[..],
                vec![open(1), none, none, none, none, open(2), none],
            ),
            (&te, &X[..], vec![open(1), lit(2), open(1), lit(2), open(1)]),
            (
                &te,
                &P[..],
                vec![open(1), none, none, none, none, lit(2), open(1)],
            ),
            (&et, &X[..], vec![lit(1), open(2), lit(1), open(2), lit(1)]),
            (
                &et,
                &P[..],
                vec![lit(1), open(2), none, none, none, lit(1), open(2)],
            ),
        ] {
            assert_eq!(session(&[], titles, menus, 'g', steps), want, "{titles:?}");
        }
    }

    /// K677: radio buttons of different exclusive groups or parents sharing a letter take the
    /// focus in turn, whatever is checked, a checked unmarked sibling in each group too; none is
    /// checked or unchecked.
    #[test]
    fn radio_buttons_of_two_groups_take_the_focus_in_turn() {
        let focus = |index| Some(MnemonicAction::Control(index, MnemonicEffect::Focus));
        let radio = |checked| control('G', MnemonicControlKind::Radio { checked });
        for (a, b) in [(false, false), (true, false), (false, true), (true, true)] {
            assert_eq!(
                turns(vec![radio(a), radio(b)], &[], 'g', 5),
                [focus(0), focus(1), focus(0), focus(1), focus(0)],
                "{a} {b}"
            );
        }
        let other = MnemonicControl::new(
            None,
            true,
            true,
            MnemonicControlKind::Radio { checked: true },
        );
        assert_eq!(
            turns(vec![radio(false), other, radio(false), other], &[], 'g', 5),
            [focus(0), focus(2), focus(0), focus(2), focus(0)]
        );
    }

    /// K678: tabs of two tab widgets sharing a letter take turns in the order they were made,
    /// wrapping; a tab not current is made current in its own widget, a current one nothing.
    #[test]
    fn tabs_of_two_tab_widgets_take_turns() {
        use MnemonicEffect::{Nothing, ShowTab};
        let on = |index, effect| Some(MnemonicAction::Control(index, effect));
        for (a, b, want) in [
            (
                false,
                false,
                [
                    on(0, ShowTab),
                    on(1, ShowTab),
                    on(0, Nothing),
                    on(1, Nothing),
                    on(0, Nothing),
                ],
            ),
            (
                true,
                false,
                [
                    on(0, Nothing),
                    on(1, ShowTab),
                    on(0, Nothing),
                    on(1, Nothing),
                    on(0, Nothing),
                ],
            ),
            (
                false,
                true,
                [
                    on(0, ShowTab),
                    on(1, Nothing),
                    on(0, Nothing),
                    on(1, Nothing),
                    on(0, Nothing),
                ],
            ),
            (
                true,
                true,
                [
                    on(0, Nothing),
                    on(1, Nothing),
                    on(0, Nothing),
                    on(1, Nothing),
                    on(0, Nothing),
                ],
            ),
        ] {
            let tab = |current| control('G', MnemonicControlKind::Tab { current });
            let mut window = [tab(a), tab(b)];
            let mut last = None;
            let mut actions = Vec::new();
            for _ in 0..5 {
                let action = mnemonic_in_window(&window, &[], alt('g'), last);
                if let Some(MnemonicAction::Control(index, ShowTab)) = action
                    && let Some(shown) = window.get_mut(index)
                {
                    *shown = tab(true);
                }
                last = action.and_then(MnemonicAction::target);
                actions.push(action);
            }
            assert_eq!(actions, want, "{a} {b}");
        }
    }

    /// K679: a push button and a check box, in either order, sharing G with a title: the
    /// controls' turns, the focus alone, then the title's menu, nothing with it open, after
    /// Escape the first control's turn.
    #[test]
    fn a_button_a_check_box_and_a_title_take_turns() {
        use MnemonicControlKind as Kind;
        let focus = |index| Some(MnemonicAction::Control(index, MnemonicEffect::Focus));
        let open = Some(MnemonicAction::OpenTitle(1));
        let (titles, menus) = q22_bar(&[(title('G'), &q22_go())]);
        for kinds in [
            [Kind::Button, Kind::CheckBox],
            [Kind::CheckBox, Kind::Button],
        ] {
            let window = kinds.map(|kind| control('G', kind));
            assert_eq!(
                session(&window, &titles, &menus, 'g', &Q),
                [
                    focus(0),
                    focus(1),
                    open,
                    Some(MnemonicAction::PassOn),
                    focus(0),
                    focus(1),
                ],
                "{kinds:?}"
            );
            assert_eq!(
                session(&window, &titles, &menus, 'g', &X),
                [focus(0), focus(1), open, focus(0), focus(1)],
                "{kinds:?}"
            );
        }
    }

    /// K680, K681: a disabled title whose menu holds entries takes every press alone, no menu
    /// opening; in a tie it takes its turn as a title without entries does, after the controls,
    /// in the bar's order, wrapping.
    #[test]
    fn a_disabled_title_takes_its_turn_with_no_menu() {
        use MnemonicAction::{Control, DisabledTitle, OpenTitle, PassOn};
        let open = |index| Some(OpenTitle(index));
        let dis = |index| Some(DisabledTitle(index));
        let none = Some(PassOn);
        let go = title('G').disabled();
        let gear = title('G');
        let alone = q22_bar(&[(go, &q22_go())]);
        let dis_en = q22_bar(&[(go, &q22_go()), (gear, &q22_gear())]);
        let en_dis = q22_bar(&[(gear, &q22_gear()), (go, &q22_go())]);
        assert_eq!(session(&[], &alone.0, &alone.1, 'g', &X), [dis(1); 5]);
        assert_eq!(session(&[], &alone.0, &alone.1, 'g', &P), [dis(1); 7]);
        for kind in [MnemonicControlKind::Button, MnemonicControlKind::CheckBox] {
            let window = [control('G', kind)];
            let focus = Some(Control(0, MnemonicEffect::Focus));
            for ((titles, menus), steps, want) in [
                (&alone, &X[..], vec![focus, dis(1), focus, dis(1), focus]),
                (
                    &alone,
                    &P[..],
                    vec![focus, dis(1), focus, dis(1), focus, dis(1), focus],
                ),
                (&dis_en, &X[..], vec![focus, dis(1), open(2), focus, dis(1)]),
                (
                    &dis_en,
                    &P[..],
                    vec![focus, dis(1), open(2), none, none, focus, dis(1)],
                ),
                (
                    &en_dis,
                    &X[..],
                    vec![focus, open(1), dis(2), focus, open(1)],
                ),
                (
                    &en_dis,
                    &P[..],
                    vec![focus, open(1), none, none, none, dis(2), focus],
                ),
            ] {
                assert_eq!(
                    session(&window, titles, menus, 'g', steps),
                    want,
                    "{kind:?} {titles:?}"
                );
            }
        }
        for ((titles, menus), steps, want) in [
            (
                &dis_en,
                &X[..],
                vec![dis(1), open(2), dis(1), open(2), dis(1)],
            ),
            (
                &dis_en,
                &P[..],
                vec![dis(1), open(2), none, none, none, dis(1), open(2)],
            ),
            (
                &en_dis,
                &X[..],
                vec![open(1), dis(2), open(1), dis(2), open(1)],
            ),
            (
                &en_dis,
                &P[..],
                vec![open(1), none, none, none, none, dis(2), open(1)],
            ),
        ] {
            assert_eq!(session(&[], titles, menus, 'g', steps), want, "{titles:?}");
        }
    }

    /// K682, K683: Alt+E with `&File`'s menu open, opened by Alt+F (its first entry active) or a
    /// click (none active), E shared by `&Edit` and `&Empty`, `&Edit` with entries or without:
    /// nothing, the key going on past the menu to the bar and the window (`PassOn`, the focused
    /// field not typed into); after Escape the letter's first turn, `&Edit`'s.
    #[test]
    fn alt_and_a_letter_two_other_titles_share_does_nothing_in_an_open_menu() {
        use MnemonicAction::{LightTitle, OpenTitle, PassOn};
        let open = |index| Some(OpenTitle(index));
        let lit = |index| Some(LightTitle(index));
        let none = Some(PassOn);
        let empty = MnemonicItem::marking(Some('E'));
        let with_entries = q22_bar(&[(title('E'), &[entry('U'), entry('R')]), (empty, &[])]);
        let without = q22_bar(&[(empty, &[]), (empty, &[])]);
        for (titles, _) in [&with_entries, &without] {
            for active in [Some(0), None] {
                assert_eq!(
                    mnemonic_in_open_menu(&q22_file(), titles, active, alt('e')),
                    none,
                    "{titles:?} {active:?}"
                );
            }
        }
        let two = [Step::Press, Step::Press];
        let base = [
            Step::Press,
            Step::Press,
            Step::Press,
            Step::Press,
            Step::Escape,
            Step::Press,
            Step::Press,
        ];
        let (titles, menus) = &with_entries;
        assert_eq!(session(&[], titles, menus, 'e', &two), [open(1), none]);
        assert_eq!(
            session(&[], titles, menus, 'e', &base),
            [open(1), none, none, none, lit(2), open(1)]
        );
        let (titles, menus) = &without;
        assert_eq!(session(&[], titles, menus, 'e', &two), [lit(1), lit(2)]);
        assert_eq!(
            session(&[], titles, menus, 'e', &base),
            [lit(1), lit(2), lit(1), lit(2), lit(1), lit(2)]
        );
    }

    /// K688 to K692, probe Q24: a `&Find` push button and a window's shortcut on Alt+E beside the
    /// bar `&File` [New, Open], `&Edit`, `&Help`, Edit and Help with entries (`ent`) or without
    /// (`lit`); each letter pressed twice with Escape between (Help's once). Shown, File's and
    /// Edit's letters tie, the control first; hidden or disabled, the bar passed with no titles,
    /// Find is clicked, the shortcut activated and Help's letter goes on; the bar shown again
    /// after presses made while hidden, with `last` dropped, the tie starts at the button.
    #[test]
    fn a_hidden_or_disabled_bar_leaves_its_letters_to_the_window() {
        use MnemonicAction::{Control, DisabledTitle, LightTitle, OpenTitle, PassOn};
        use MnemonicEffect::{Activate, ActivateAmbiguously, Click, Focus};
        let window = [
            control('F', MnemonicControlKind::Button),
            control('E', MnemonicControlKind::Shortcut),
        ];
        let twice = [Step::Press, Step::Escape, Step::Press, Step::Escape];
        let once = [Step::Press, Step::Escape];
        let ent = [title('F'), title('E'), title('H')];
        let ent_menus = vec![
            vec![entry('N'), entry('O')],
            vec![entry('U')],
            vec![entry('A')],
        ];
        let lit = [
            title('F'),
            MnemonicItem::marking(Some('E')),
            MnemonicItem::marking(Some('H')),
        ];
        let lit_menus = vec![vec![entry('N'), entry('O')], Vec::new(), Vec::new()];
        // shown (K691)
        for (bar, menus, edit, help) in [
            (&ent, &ent_menus, OpenTitle(1), OpenTitle(2)),
            (&lit, &lit_menus, LightTitle(1), LightTitle(2)),
        ] {
            assert_eq!(
                session(&window, bar, menus, 'f', &twice),
                [Some(Control(0, Focus)), Some(OpenTitle(0))]
            );
            assert_eq!(
                session(&window, bar, menus, 'e', &twice),
                [Some(Control(1, ActivateAmbiguously)), Some(edit)]
            );
            assert_eq!(session(&window, bar, menus, 'h', &once), [Some(help)]);
        }
        // hidden or disabled: no titles (K688 to K690)
        assert_eq!(
            session(&window, &[], &[], 'f', &twice),
            [Some(Control(0, Click)), Some(Control(0, Click))]
        );
        assert_eq!(
            session(&window, &[], &[], 'e', &twice),
            [Some(Control(1, Activate)), Some(Control(1, Activate))]
        );
        assert_eq!(session(&window, &[], &[], 'h', &once), [Some(PassOn)]);
        assert_eq!(mnemonic_on_closed_bar(&[], alt('h'), None), Some(PassOn));
        // a disabled bar passed as titles each disabled would take Help's letter, as a disabled
        // title does (K609), where the disabled bar lets it go on (K690)
        let greyed = ent.map(MnemonicItem::disabled);
        assert_eq!(
            mnemonic_in_window(&window, &greyed, alt('h'), None),
            Some(DisabledTitle(2))
        );
        // shown again after Alt+F clicked Find twice while hidden (K692): the caller drops the
        // kept `last`; kept, the bar's turn would come first
        let hidden = mnemonic_in_window(&window, &[], alt('f'), None);
        assert_eq!(hidden, Some(Control(0, Click)));
        assert_eq!(
            session(&window, &ent, &ent_menus, 'f', &twice),
            [Some(Control(0, Focus)), Some(OpenTitle(0))]
        );
        assert_eq!(
            mnemonic_in_window(
                &window,
                &ent,
                alt('f'),
                hidden.and_then(MnemonicAction::target)
            ),
            Some(OpenTitle(0))
        );
        // not measured: a disabled shortcut beside a title alone (K700 measured it beside a button)
        let off = [MnemonicControl::new(
            Some('E'),
            false,
            true,
            MnemonicControlKind::Shortcut,
        )];
        assert_eq!(mnemonic_in_window(&off, &ent, alt('e'), None), None);
    }

    /// K693, probe Q25: Q24's window, the bar disabled, Alt+F and Alt+E pressed once each (Find
    /// clicked, the shortcut activated), then enabled again: each tie's first press goes to its
    /// control, as in the window whose bar was never disabled (K691), so the caller drops the
    /// `last` the disabled presses left; kept, the bar's turn would come first.
    #[test]
    fn a_bar_enabled_again_takes_its_letters_at_once() {
        use MnemonicAction::{Control, LightTitle, OpenTitle};
        use MnemonicEffect::{Activate, ActivateAmbiguously, Click, Focus};
        let window = [
            control('F', MnemonicControlKind::Button),
            control('E', MnemonicControlKind::Shortcut),
        ];
        let twice = [Step::Press, Step::Escape, Step::Press, Step::Escape];
        let ent = [title('F'), title('E'), title('H')];
        let ent_menus = vec![
            vec![entry('N'), entry('O')],
            vec![entry('U')],
            vec![entry('A')],
        ];
        let lit = [
            title('F'),
            MnemonicItem::marking(Some('E')),
            MnemonicItem::marking(Some('H')),
        ];
        let lit_menus = vec![vec![entry('N'), entry('O')], Vec::new(), Vec::new()];
        let disabled_f = mnemonic_in_window(&window, &[], alt('f'), None);
        let disabled_e = mnemonic_in_window(&window, &[], alt('e'), None);
        assert_eq!(disabled_f, Some(Control(0, Click)));
        assert_eq!(disabled_e, Some(Control(1, Activate)));
        for (bar, menus, edit) in [
            (&ent, &ent_menus, OpenTitle(1)),
            (&lit, &lit_menus, LightTitle(1)),
        ] {
            assert_eq!(
                session(&window, bar, menus, 'f', &twice),
                [Some(Control(0, Focus)), Some(OpenTitle(0))]
            );
            assert_eq!(
                session(&window, bar, menus, 'e', &twice),
                [Some(Control(1, ActivateAmbiguously)), Some(edit)]
            );
            for (key, kept, bars_turn) in [('f', disabled_f, OpenTitle(0)), ('e', disabled_e, edit)]
            {
                assert_eq!(
                    mnemonic_in_window(
                        &window,
                        bar,
                        alt(key),
                        kept.and_then(MnemonicAction::target)
                    ),
                    Some(bars_turn),
                    "{key}"
                );
            }
        }
    }

    /// K694, K695, probe Q25: Q24's window with File's menu [`&New`, `&Open`] open, opened by
    /// Alt+F on the bar's turn (`&New` active) or by a click (none active): Alt+E (the window's
    /// shortcut's and Edit's letter, Edit with entries or without), e, Alt+F (File's own) and f go
    /// on past the menu, nothing opening, closing or activated, and move no turn: after Escape
    /// each tie's next press is its control's.
    #[test]
    fn a_letter_no_entry_marks_goes_on_from_an_open_menu_and_moves_no_turn() {
        use MnemonicAction::{Control, OpenTitle, PassOn};
        use MnemonicEffect::{ActivateAmbiguously, Focus};
        let window = [
            control('F', MnemonicControlKind::Button),
            control('E', MnemonicControlKind::Shortcut),
        ];
        let file_menu = [entry('N'), entry('O')];
        let ent = [title('F'), title('E'), title('H')];
        let lit = [
            title('F'),
            MnemonicItem::marking(Some('E')),
            MnemonicItem::marking(Some('H')),
        ];
        for bar in [&ent, &lit] {
            for active in [Some(0), None] {
                for key in [alt('e'), plain('e'), alt('f'), plain('f')] {
                    assert_eq!(
                        mnemonic_in_open_menu(&file_menu, bar, active, key),
                        Some(PassOn),
                        "{bar:?} {active:?} {key:?}"
                    );
                }
            }
            // opened by Alt+F on the bar's turn, the letter's last press the bar's
            let mut last_f = None;
            for want in [Control(0, Focus), OpenTitle(0)] {
                let action = mnemonic_in_window(&window, bar, alt('f'), last_f);
                assert_eq!(action, Some(want), "{bar:?}");
                last_f = action.and_then(MnemonicAction::target).or(last_f);
            }
            // the press into the menu keeps each letter's last: the bar's for F after the Alt+F
            // opening, none after a click
            for (active, before_f) in [(Some(0), last_f), (None, None)] {
                for (key, last, want) in [
                    ('f', before_f, Control(0, Focus)),
                    ('e', None, Control(1, ActivateAmbiguously)),
                ] {
                    let in_menu = mnemonic_in_open_menu(&file_menu, bar, active, alt(key));
                    let kept = in_menu.and_then(MnemonicAction::target).or(last);
                    assert_eq!(
                        mnemonic_in_window(&window, bar, alt(key), kept),
                        Some(want),
                        "{bar:?} {active:?} {key}"
                    );
                }
            }
        }
    }

    /// K696 to K700, probe Q28: window shortcuts on Alt+F, made after the push buttons `&Find`
    /// and `&Fix`, under a bar `&Edit`, `&Help` or no bar, or under `&File` [New, Open], `&Edit`,
    /// `&Help`: the buttons' turns first (the focus alone), then the shortcuts' (told the key is
    /// ambiguous), then the title's, wrapping; a disabled shortcut beside one button leaves the
    /// tie, the button clicked on every press.
    #[test]
    fn a_window_s_shortcuts_take_their_turns_after_the_controls() {
        use MnemonicAction::{Control, OpenTitle};
        use MnemonicControlKind::{Button, Shortcut};
        use MnemonicEffect::{ActivateAmbiguously, Click, Focus};
        let find = control('F', Button);
        let shortcut = control('F', Shortcut);
        let off = MnemonicControl::new(Some('F'), false, true, Shortcut);
        let no_f: [MnemonicItem; 2] = [title('E'), title('H')];
        for bar in [&no_f[..], &[]] {
            // K696
            assert_eq!(
                turns(vec![find, shortcut], bar, 'f', 4),
                [
                    Some(Control(0, Focus)),
                    Some(Control(1, ActivateAmbiguously)),
                    Some(Control(0, Focus)),
                    Some(Control(1, ActivateAmbiguously)),
                ]
            );
            // K698
            assert_eq!(
                turns(vec![find, find, shortcut], bar, 'f', 4),
                [
                    Some(Control(0, Focus)),
                    Some(Control(1, Focus)),
                    Some(Control(2, ActivateAmbiguously)),
                    Some(Control(0, Focus)),
                ]
            );
            // K699
            assert_eq!(
                turns(vec![shortcut, shortcut], bar, 'f', 4),
                [
                    Some(Control(0, ActivateAmbiguously)),
                    Some(Control(1, ActivateAmbiguously)),
                    Some(Control(0, ActivateAmbiguously)),
                    Some(Control(1, ActivateAmbiguously)),
                ]
            );
            // K700
            assert_eq!(
                turns(vec![find, off], bar, 'f', 4),
                [Some(Control(0, Click)); 4]
            );
        }
        // K697: File's menu opens on the third press, Escape closes it, Find's turn comes again
        let ent = [title('F'), title('E'), title('H')];
        let ent_menus = vec![
            vec![entry('N'), entry('O')],
            vec![entry('U')],
            vec![entry('A')],
        ];
        let steps = [
            Step::Press,
            Step::Press,
            Step::Press,
            Step::Escape,
            Step::Press,
        ];
        assert_eq!(
            session(&[find, shortcut], &ent, &ent_menus, 'f', &steps),
            [
                Some(Control(0, Focus)),
                Some(Control(1, ActivateAmbiguously)),
                Some(OpenTitle(0)),
                Some(Control(0, Focus)),
            ]
        );
        // answered in the measured order, the shortcuts after the other controls, though passed
        // first: not measured, every probe made its shortcuts last
        assert_eq!(
            turns(vec![shortcut, find], &[], 'f', 2),
            [
                Some(Control(1, Focus)),
                Some(Control(0, ActivateAmbiguously)),
            ]
        );
        // not measured: a shortcut not shown; a disabled one alone, beside a title alone, beside
        // two owners, or beside another shortcut
        let hidden = MnemonicControl::new(Some('F'), true, false, Shortcut);
        for (window, bar) in [
            (vec![find, hidden], &[][..]),
            (vec![off], &[][..]),
            (vec![off], &ent[..]),
            (vec![find, off], &ent[..]),
            (vec![find, find, off], &[][..]),
            (vec![shortcut, off], &[][..]),
        ] {
            assert_eq!(
                mnemonic_in_window(&window, bar, alt('f'), None),
                None,
                "{window:?} {bar:?}"
            );
        }
    }

    /// K656: Shift with an accented or a plain capital triggers the entry marking its letter in
    /// either case, in a menu a click or Alt+letter opened.
    #[test]
    fn shift_with_a_capital_triggers_a_mark_of_either_case() {
        for marks in [['Ö', 'É', 'C'], ['ö', 'é', 'c']] {
            let menu = marks.map(entry);
            for active in [None, Some(0)] {
                for (key, want) in [('Ö', 0), ('É', 1), ('C', 2), ('ö', 0), ('é', 1)] {
                    let key = if key.is_uppercase() {
                        shifted(key)
                    } else {
                        plain(key)
                    };
                    assert_eq!(
                        mnemonic_in_open_menu(&menu, &[], active, key),
                        Some(MnemonicAction::Trigger(want)),
                        "{marks:?} {active:?} {key:?}"
                    );
                }
            }
        }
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
            (Some(MnemonicUnderline::NoMnemonics), false, false),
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

    /// K595, K646: the keys work under every stated mode, `Never` too, but `NoMnemonics`; no mode,
    /// no keys.
    #[test]
    fn the_keys_work_under_every_stated_mode_but_no_mnemonics() {
        for mode in [
            MnemonicUnderline::WhileAltHeld,
            MnemonicUnderline::Always,
            MnemonicUnderline::Never,
        ] {
            assert!(mnemonic_keys_active(Some(mode)), "{mode:?}");
        }
        assert!(!mnemonic_keys_active(Some(MnemonicUnderline::NoMnemonics)));
        assert!(!mnemonic_keys_active(None));
    }
}
