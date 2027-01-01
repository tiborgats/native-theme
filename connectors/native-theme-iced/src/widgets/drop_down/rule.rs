//! The keys and presses of a combo box where the theme states a
//! `combo_box.interaction` other than `QComboBox`, whose own are the
//! widgets' code: GTK's `GtkDropDown` and AppKit's `NsPopUpButton`, and what
//! of WinUI's `WinUiComboBox` is no key's ([`super::winui`]). A key no
//! source reads goes on from a closed box, as under a theme that states none,
//! and does nothing in a drop-down's open list.

use iced_core::Event;
use iced_core::keyboard::key::Named;
use iced_core::keyboard::{self, Key, Modifiers};
use native_theme::ComboBoxInteraction;

use super::ListKeys;
use crate::widgets::typed::{begins_with, is_shortcut};

/// Whose keys and presses a combo box has, where they are not Qt's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rule {
    /// A `GtkDropDown` (gnome-rows.md GN-28, GN-83.6, GN-86.1, GN-86.2), and
    /// a `GtkComboBox` with an entry the editable box (GN-92.22).
    Gtk,
    /// An `NSPopUpButton`, and an `NSComboBox` the editable box
    /// (macos-rows.md F2I-5.1, F2I-5.2, MENUS-5.1).
    Ns,
    /// A WinUI `ComboBox`, editable or not (windows.md E56 to E61), whose
    /// keys are [`super::winui`]'s.
    Win,
}

/// What a key does to the open list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    /// The key goes on.
    PassOn,
    /// The key is used up, nothing changing.
    Stay,
    /// The row at this index made current.
    Current(usize),
    /// The row at this index made current and marked ([`Open::marked`]).
    Mark(usize),
    /// The row at this index taken.
    Take(usize),
    /// The list closes, the choice kept.
    Close,
    /// The row at this index chosen at once, the list open.
    Choose(usize),
    /// The list closes, what was chosen at its opening chosen again.
    Restore,
    /// The list closes, no row chosen.
    Clear,
    /// The list closes, an editable box taking the row its text is.
    Commit,
    /// As [`Self::Commit`], the key going on.
    Leave,
}

/// The open list as a key finds it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Open<'a> {
    pub(crate) texts: &'a [String],
    /// The row the keys move, GTK's focused one.
    pub(crate) current: Option<usize>,
    /// The list's own chosen row, under GTK's rule alone, which the keys
    /// move.
    pub(crate) marked: Option<usize>,
    /// The row the pointer was last on, since the opening and the last key.
    pub(crate) pointed: Option<usize>,
    /// The box's chosen row.
    pub(crate) selected: Option<usize>,
    /// The rows a page key moves by, at least one: as many as the list shows
    /// whole, under GTK's rule one less.
    pub(crate) page: usize,
    pub(crate) keys: ListKeys,
}

impl Rule {
    /// The rule of a combo box.
    pub(crate) fn of(interaction: Option<ComboBoxInteraction>) -> Option<Self> {
        match interaction? {
            ComboBoxInteraction::GtkDropDown => Some(Self::Gtk),
            ComboBoxInteraction::NsPopUpButton => Some(Self::Ns),
            ComboBoxInteraction::WinUiComboBox => Some(Self::Win),
            _ => None,
        }
    }

    /// Whether the list opens at the release of the press on the field
    /// (GN-83.6, E60), not at the press (MENUS-5.1).
    pub(crate) fn opens_at_release(self) -> bool {
        self != Self::Ns
    }

    /// The row current as the list opens, the one at `selected` chosen: the
    /// first under GTK's rule (GN-86.2, GN-92.22), and under WinUI's where none is
    /// chosen (E60).
    pub(crate) fn current_at_opening(self, selected: Option<usize>) -> Option<usize> {
        match self {
            Self::Gtk => Some(0),
            Self::Ns => selected,
            Self::Win => selected.or(Some(0)),
        }
    }

    /// Whether the pointer on a row leaves the current one as it is: WinUI's
    /// lights beside it (E60), and GTK's marks nothing (GN-28).
    pub(crate) fn keeps_the_current_row(self) -> bool {
        self != Self::Ns
    }

    /// Whether the list opens with its first row current and draws no row
    /// so but the one under the pointer: GTK's focused row draws nothing
    /// (GN-83.6). In the list of its editable box the focused row is the one
    /// drawn so (GN-92.27), which the list sees to.
    pub(crate) fn lights_the_pointers_row_alone(self) -> bool {
        self == Self::Gtk
    }

    /// Whether `event` is a key that opens the closed list of a box of
    /// `keys`, a drop-down's or an editable one's; WinUI's are
    /// [`super::winui::closed`]'s, and those of GTK's editable box, which go
    /// by its part with the focus, the combo box's own.
    pub(crate) fn opens(self, event: &Event, keys: ListKeys) -> bool {
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(named),
            modifiers,
            ..
        }) = event
        else {
            return false;
        };
        let plain = modifiers.is_empty();
        match (self, keys, named) {
            (Self::Gtk, ListKeys::All, Named::Space | Named::Enter) => plain,
            (Self::Ns, ListKeys::All, Named::Space) => plain,
            (Self::Ns, ListKeys::All, Named::ArrowDown) => plain || *modifiers == Modifiers::ALT,
            (Self::Ns, ListKeys::Arrows, Named::ArrowDown) => plain,
            _ => false,
        }
    }

    /// What `event` does in the open list `open`: GTK's keys are [`gtk`]'s;
    /// AppKit's is a menu (F2I-11.1, F2I-11.2), whose letters an editable
    /// box's text takes. A drop-down's open list has the keyboard, as a menu
    /// has it: a key no source reads does nothing there; an editable box's
    /// is the text's.
    pub(crate) fn act(self, event: &Event, open: &Open<'_>) -> Act {
        let &Open {
            texts,
            current,
            keys,
            ..
        } = open;
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modified_key,
            modifiers,
            ..
        }) = event
        else {
            return Act::PassOn;
        };
        let all = keys == ListKeys::All;
        // GTK's editable box gives its open list the focus (GN-92.22).
        let unread = if (all || self == Self::Gtk) && !is_shortcut(event) {
            Act::Stay
        } else {
            Act::PassOn
        };
        match self {
            Self::Gtk if !all => {
                return match editable_gtk(key, *modifiers, open) {
                    // No mark is read of it.
                    Some(Act::Mark(row)) => Act::Current(row),
                    act => act.unwrap_or(unread),
                };
            }
            Self::Gtk => return gtk(key, *modifiers, open).unwrap_or(unread),
            Self::Win => return Act::PassOn,
            Self::Ns => {}
        }
        if let (Key::Character(_), Key::Character(typed)) = (key, modified_key) {
            let plain = modifiers.difference(Modifiers::SHIFT).is_empty();
            return (texts.iter().position(|text| begins_with(text, typed)))
                .filter(|_| plain && all)
                .map_or(unread, Act::Current);
        }
        let Key::Named(named) = key else {
            return unread;
        };
        if !modifiers.is_empty() {
            return unread;
        }
        let last = texts.len().checked_sub(1);
        let to = |row: Option<usize>| row.map_or(Act::Stay, Act::Current);
        match *named {
            Named::Enter => current
                .filter(|row| *row < texts.len())
                .map_or(unread, Act::Take),
            Named::ArrowDown => to(match current {
                None => last.map(|_| 0),
                Some(row) => (row.checked_add(1)).filter(|next| Some(*next) <= last),
            }),
            Named::ArrowUp => to(match current {
                None => last,
                Some(row) => row.checked_sub(1),
            }),
            Named::Escape => Act::Close,
            _ => unread,
        }
    }
}

/// What `key` does in the open list of GTK's editable box: as [`gtk`], the
/// row with the focus the one Up and Down go on from and Enter takes
/// (GN-92.22: Down and Return take the second row). Its other keys are not
/// measured.
fn editable_gtk(key: &Key, modifiers: Modifiers, open: &Open<'_>) -> Option<Act> {
    let marked = open.current;
    gtk(key, modifiers, &Open { marked, ..*open })
}

/// What `key` does in GTK's open list (GN-86.2), whose focused row
/// ([`Open::current`]) and marked row ([`Open::marked`]) are two: an arrow
/// on a focused row without the mark marks it and does not move, else Up
/// and Down move both by one, not past the ends; Home and End move both to
/// the first and the last, Page Up and Page Down by a page; Space marks the
/// focused row; Tab and Shift+Tab move the focus alone, round at the ends;
/// Enter takes the row last under the pointer, where no key came since
/// (GN-28), else the marked one, the chosen one leaving the value as it is;
/// Escape closes the list. Page Up below the first row is not measured and
/// is Page Down the other way; `None` for every other key, which does
/// nothing (a letter), or was not read (Left and Right on the marked row, a
/// key with a modifier).
fn gtk(key: &Key, modifiers: Modifiers, open: &Open<'_>) -> Option<Act> {
    let Key::Named(named) = key else {
        return None;
    };
    let back = *named == Named::Tab && modifiers == Modifiers::SHIFT;
    if !modifiers.is_empty() && !back {
        return None;
    }
    if *named == Named::Escape {
        return Some(Act::Close);
    }
    let last = open.texts.len().checked_sub(1)?;
    let focused = open.current?.min(last);
    let marked = open.marked == Some(focused);
    Some(match *named {
        Named::ArrowUp | Named::ArrowDown | Named::ArrowLeft | Named::ArrowRight if !marked => {
            Act::Mark(focused)
        }
        Named::ArrowUp => Act::Mark(focused.saturating_sub(1)),
        Named::ArrowDown => Act::Mark(focused.saturating_add(1).min(last)),
        Named::Home => Act::Mark(0),
        Named::End => Act::Mark(last),
        Named::PageUp => Act::Mark(focused.saturating_sub(open.page)),
        Named::PageDown => Act::Mark(focused.saturating_add(open.page).min(last)),
        Named::Space => Act::Mark(focused),
        Named::Tab if back => Act::Current(focused.checked_sub(1).unwrap_or(last)),
        Named::Tab => Act::Current(if focused >= last {
            0
        } else {
            focused.saturating_add(1)
        }),
        Named::Enter => {
            match (open.pointed.or(open.marked)).filter(|row| Some(*row) != open.selected) {
                Some(row) => Act::Take(row.min(last)),
                None => Act::Close,
            }
        }
        _ => return None,
    })
}
