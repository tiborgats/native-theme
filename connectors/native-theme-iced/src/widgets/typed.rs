//! Letters typed to find a row by the beginning of its label, and those an
//! application has for its shortcuts.

use iced_core::Event;
use iced_core::keyboard::{self, Key};

/// Whether `event` presses an application's shortcut: a letter with Ctrl or
/// the logo key. An open menu or list, which has the keyboard, lets that
/// alone go on.
pub(crate) fn is_shortcut(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Character(_),
            modifiers,
            ..
        }) if modifiers.control() || modifiers.logo()
    )
}

/// Whether `label` begins with `typed`, in either case; not where nothing
/// was typed.
pub(crate) fn begins_with(label: &str, typed: &str) -> bool {
    !typed.is_empty() && label.to_lowercase().starts_with(&typed.to_lowercase())
}

/// The letters typed in a row, one prefix together (macos-rows.md F2I-3.3).
/// The time after which AppKit begins anew is not measured, so none is kept:
/// a letter that no row's label goes on with begins anew, and so does the
/// first letter after [`Self::clear`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Prefix(String);

impl Prefix {
    /// Takes in `typed`, a key's text: what `find` finds with the letters so
    /// far and it, else with it alone.
    pub(crate) fn push<T>(&mut self, typed: &str, find: impl Fn(&str) -> Option<T>) -> Option<T> {
        self.0.push_str(typed);
        let found = find(&self.0);
        if found.is_some() {
            return found;
        }
        self.0.clear();
        self.0.push_str(typed);
        find(&self.0)
    }

    /// Forgets the letters, as another key, a press and the focus lost do.
    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F2I-3.3's rows: b finds bravo, e after it beta; a letter no row goes
    /// on with begins anew, and so does one after a clear. With each letter
    /// alone, e would find echo at once.
    #[test]
    fn letters_build_one_prefix() {
        let rows = ["alpha", "Bravo", "beta", "echo"];
        let find = |typed: &str| rows.iter().position(|row| begins_with(row, typed));
        let mut prefix = Prefix::default();
        assert_eq!(prefix.push("b", find), Some(1));
        assert_eq!(prefix.push("e", find), Some(2));
        assert_eq!(prefix.push("a", find), Some(0), "bea is no row's");
        prefix.clear();
        assert_eq!(prefix.push("E", find), Some(3), "in either case");
        assert_eq!(prefix.push("x", find), None);
    }

    /// An empty text finds nothing, where every label begins with it.
    #[test]
    fn no_letter_finds_nothing() {
        assert!(!begins_with("alpha", ""));
    }
}
