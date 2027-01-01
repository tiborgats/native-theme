//! What a key asks of the rows of a list, a tree or a side bar under the
//! toolkit the theme states (`list.interaction`, `sidebar.interaction`), and
//! the letters typed in one ([`TypedLetters`]).

use gpui::{KeyDownEvent, SharedString};

use super::CurrentKey;
use super::interaction::Toolkit;

/// What a key asks of a list's rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowAsk {
    /// The current row moves as by this key and the selection follows, with
    /// Shift where `true`.
    Move(CurrentKey, bool),
    /// The current row moves as by this key, and the selection stays.
    MoveAlone(CurrentKey),
    /// The current row is selected, and never unselected.
    Select,
    /// The view scrolls to its last row; the current row and the selection
    /// stay.
    ScrollToEnd,
}

impl Toolkit {
    /// What `key`, with Shift where `shift`, asks of a list's or a tree's
    /// rows; `None` for a key the view does not take. A key no row measured
    /// is taken only where gpui-component's own `List` takes it, and then does
    /// what it does there.
    ///
    /// * Qt's item view takes every one ([`super::RowSelection::key`]).
    /// * `GtkListBox`: the keys without Control move and select; Control with
    ///   Up and Down moves the focus alone; Space selects the focused row
    ///   (gnome-rows.md GN-29), and with Control too (GN-83.19, read on a
    ///   side bar's list box); Left and Right do nothing (GN-29).
    /// * `NSTableView`: Up and Down move and select (macos-rows.md F2I-3.1);
    ///   End scrolls to the end, the selection staying (F2I-3.2); Home, which
    ///   is not measured, as gpui-component's.
    pub(super) fn row_ask(self, key: CurrentKey, shift: bool) -> Option<RowAsk> {
        use CurrentKey as K;
        match self {
            Self::Qt => Some(RowAsk::Move(key, shift)),
            Self::Gtk => match key {
                K::Up | K::Down | K::Home | K::End | K::PageUp | K::PageDown => {
                    Some(RowAsk::Move(key, shift))
                }
                K::ControlUp => Some(RowAsk::MoveAlone(K::Up)),
                K::ControlDown => Some(RowAsk::MoveAlone(K::Down)),
                K::Space | K::ControlSpace => Some(RowAsk::Select),
                _ => None,
            },
            Self::AppKit => match key {
                K::Up | K::Down => Some(RowAsk::Move(key, shift)),
                K::Home if !shift => Some(RowAsk::Move(key, shift)),
                K::End if !shift => Some(RowAsk::ScrollToEnd),
                _ => None,
            },
        }
    }

    /// Whether a click chooses its row at the release, the row chosen before
    /// staying so while the button is held (gnome-rows.md GN-29; AppKit's
    /// is not measured and is as gpui-component's `List`'s click); else the
    /// press chooses.
    pub(super) fn chooses_at_release(self) -> bool {
        self != Self::Qt
    }

    /// Whether Enter selects the current row before it confirms it
    /// (gnome-rows.md GN-83.19, read on a side bar's list box).
    pub(super) fn enter_selects(self) -> bool {
        self == Self::Gtk
    }

    /// Whether letters typed in a list choose the first row that begins with
    /// them (macos-rows.md F2I-3.3).
    pub(super) fn letters_choose(self) -> bool {
        self == Self::AppKit
    }
}

/// The letter `event` types, lower-cased, for [`TypedLetters`]: none with
/// Control, Alt, Command or the function key, and none for a key that types
/// no one visible character.
pub(super) fn letter_of(event: &KeyDownEvent) -> Option<String> {
    let stroke = &event.keystroke;
    let m = stroke.modifiers;
    if m.control || m.alt || m.platform || m.function {
        return None;
    }
    stroke
        .key_char
        .as_deref()
        .or(Some(stroke.key.as_str()))
        .filter(|typed| !typed.trim().is_empty() && typed.chars().count() == 1)
        .map(str::to_lowercase)
}

/// The letters typed in a list, which together are the beginning of the row
/// they choose (macos-rows.md F2I-3.3: "b" chose the first row that begins
/// with it, "e" typed 200 ms later the first with "be"). The time after which
/// they begin anew is not measured, and none is made up: they do where no row
/// begins with them and the next letter, and where a key, a press or the focus
/// leaving comes between ([`TypedLetters::clear`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct TypedLetters(String);

impl TypedLetters {
    /// `letter` typed in a list of the rows `texts`, `None` for one that is
    /// disabled or has no text: the row it chooses.
    pub(super) fn typed(&mut self, letter: &str, texts: &[Option<SharedString>]) -> Option<usize> {
        let begins = |prefix: &str| {
            texts.iter().position(|text| {
                text.as_ref()
                    .is_some_and(|text| text.to_lowercase().starts_with(prefix))
            })
        };
        let longer = format!("{}{letter}", self.0);
        let (prefix, row) = match begins(&longer) {
            Some(row) => (longer, Some(row)),
            None => (letter.to_owned(), begins(letter)),
        };
        self.0 = if row.is_some() { prefix } else { String::new() };
        row
    }

    /// The next letter begins anew.
    pub(super) fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(rows: &[&str]) -> Vec<Option<SharedString>> {
        rows.iter()
            .map(|row| Some(SharedString::from(row.to_string())))
            .collect()
    }

    /// F2I-3.3: "b" chooses bravo, "e" after it beta; a letter that leaves no
    /// row begins anew, and so does one after [`TypedLetters::clear`]. Without
    /// the prefix "e" would choose echo at once.
    #[test]
    fn letters_build_one_beginning() {
        let rows = texts(&["alpha", "bravo", "Beta", "echo"]);
        let mut letters = TypedLetters::default();
        assert_eq!(letters.typed("b", &rows), Some(1));
        assert_eq!(letters.typed("e", &rows), Some(2), "be");
        assert_eq!(letters.typed("a", &rows), Some(0), "bea is none's: a");
        assert_eq!(letters.typed("z", &rows), None);
        assert_eq!(letters.typed("b", &rows), Some(1), "after none");
        letters.clear();
        assert_eq!(letters.typed("e", &rows), Some(3), "after another key");
    }

    /// A disabled row, whose text is not given, is passed over.
    #[test]
    fn letters_pass_over_a_disabled_row() {
        let mut rows = texts(&["beta"]);
        rows.insert(0, None);
        assert_eq!(TypedLetters::default().typed("b", &rows), Some(1));
    }
}
