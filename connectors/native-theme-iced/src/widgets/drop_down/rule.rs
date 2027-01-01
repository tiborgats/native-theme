//! The keys and presses of a combo box where the theme states a
//! `combo_box.interaction` other than `QComboBox`, whose own are the
//! widgets' code: GTK's `GtkDropDown` and AppKit's `NsPopUpButton`. A key no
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
    /// A `GtkDropDown` (gnome-rows.md GN-28, GN-83.6), which has no
    /// editable box.
    Gtk,
    /// An `NSPopUpButton`, and an `NSComboBox` the editable box
    /// (macos-rows.md F2I-5.1, F2I-5.2, MENUS-5.1).
    Ns,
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
    /// The row at this index taken.
    Take(usize),
    /// The list closes, the choice kept.
    Close,
}

impl Rule {
    /// The rule of a combo box.
    pub(crate) fn of(interaction: Option<ComboBoxInteraction>) -> Option<Self> {
        match interaction? {
            ComboBoxInteraction::GtkDropDown => Some(Self::Gtk),
            ComboBoxInteraction::NsPopUpButton => Some(Self::Ns),
            _ => None,
        }
    }

    /// Whether the list opens at the release of the press on the field
    /// (GN-83.6), not at the press (MENUS-5.1).
    pub(crate) fn opens_at_release(self) -> bool {
        self == Self::Gtk
    }

    /// Whether the list opens with its first row current and draws no row
    /// so but the one under the pointer: GTK's focused row draws nothing
    /// (GN-83.6), and is the one last under the pointer (GN-28).
    pub(crate) fn lights_the_pointers_row_alone(self) -> bool {
        self == Self::Gtk
    }

    /// Whether `event` is a key that opens the closed list of a box of
    /// `keys`, a drop-down's or an editable one's.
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

    /// What `event` does in the open list of rows `texts`, the one at
    /// `current` current: GTK's Enter alone is read, and
    /// Escape closes its list as it does GTK's other popovers; AppKit's is a
    /// menu (F2I-11.1, F2I-11.2), whose letters an editable box's text
    /// takes. A drop-down's open list has the keyboard, as a menu has it: a
    /// key no source reads does nothing there; an editable box's is the
    /// text's.
    pub(crate) fn act(
        self,
        event: &Event,
        texts: &[String],
        current: Option<usize>,
        keys: ListKeys,
    ) -> Act {
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modified_key,
            modifiers,
            ..
        }) = event
        else {
            return Act::PassOn;
        };
        let ns = self == Self::Ns;
        let all = keys == ListKeys::All;
        let unread = if all && !is_shortcut(event) {
            Act::Stay
        } else {
            Act::PassOn
        };
        if let (Key::Character(_), Key::Character(typed)) = (key, modified_key) {
            let plain = modifiers.difference(Modifiers::SHIFT).is_empty();
            return (texts.iter().position(|text| begins_with(text, typed)))
                .filter(|_| ns && plain && all)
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
            Named::ArrowDown if ns => to(match current {
                None => last.map(|_| 0),
                Some(row) => (row.checked_add(1)).filter(|next| Some(*next) <= last),
            }),
            Named::ArrowUp if ns => to(match current {
                None => last,
                Some(row) => row.checked_sub(1),
            }),
            // GTK's as its other popovers close at it (GN-27, GN-84.8), the
            // list's own not read.
            Named::Escape => Act::Close,
            _ => unread,
        }
    }
}
