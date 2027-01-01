//! The keys of WinUI's `ListView` and of the items of its `NavigationView`'s pane, the arms of
//! [`Walk`](super::Walk) of their own.

use native_theme_egui::egui::{Key, Modifiers};

use super::{Did, Rows};

/// What `key` pressed with `held` does in a `ListView` from the row `at`, the one the focus is
/// on: Down, Up, Home and End go to the next, the previous, the first and the last enabled row,
/// the page keys to the last and the first one wholly shown, a page on from there or past it
/// ([`Rows::page_down`]), and select it, with Ctrl the focus alone goes; at an end nothing is
/// chosen, the view shows that end and the key goes on (E36, E37). Enter and Space select the
/// row, Ctrl+Space turns its selection over and Alt+Space is the window's, whose menu the system
/// opens (E38). Left and Right do nothing and go on (E36). Where several rows may be selected,
/// Shift with a key that moves selects the range and Ctrl+A every row (E43); where one is selected
/// at a time Shift changes nothing (E109). The other keys no row reads: they go on as egui's.
pub(super) fn list(key: Key, held: Modifiers, at: Option<usize>, rows: Rows<'_>) -> Did {
    let held = Modifiers {
        shift: held.shift && rows.several,
        ..held
    };
    let ctrl = held.ctrl || held.command;
    if held.alt {
        return other_alt(key);
    }
    let to = match key {
        Key::ArrowLeft | Key::ArrowRight => return Did::GoesOn,
        Key::A if ctrl && !held.shift && rows.several => return Did::All,
        Key::Space if ctrl && !held.shift => return at.map_or(Did::Nothing, Did::Turn),
        Key::Enter | Key::Space if !held.any() => return at.map_or(Did::Nothing, Did::Select),
        Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End | Key::PageDown | Key::PageUp => {
            match (key, at) {
                (Key::Home, _) => rows.first().filter(|row| Some(*row) != at),
                (Key::End, _) => rows.last().filter(|row| Some(*row) != at),
                (_, None) => rows.first(),
                (Key::ArrowDown, Some(at)) => rows.after(at, at.saturating_add(1)),
                (Key::ArrowUp, Some(at)) => rows.before(at, at.saturating_sub(1)),
                (Key::PageDown, Some(at)) => rows.after(at, rows.page_down(at)),
                (_, Some(at)) => rows.before(at, rows.page_up(at)),
            }
        }
        _ => return Did::Passes,
    };
    match to {
        None => Did::AtEnd(matches!(key, Key::ArrowDown | Key::End | Key::PageDown)),
        Some(to) if held.shift => Did::Range { to, keep: ctrl },
        Some(to) if ctrl => Did::Focus(to),
        Some(to) => Did::Select(to),
    }
}

/// What `key` pressed with `held` does in a `NavigationView`'s pane from the item `at`: Down,
/// Up, Home and End move the focus alone and stay at the ends (E45), Enter and Space select the
/// item (E46), the other keys have no rule of the pane's (E47), nor was Ctrl or Shift read.
pub(super) fn pane(key: Key, held: Modifiers, at: Option<usize>, rows: Rows<'_>) -> Did {
    if held.alt {
        return other_alt(key);
    }
    if held.any() {
        return Did::Passes;
    }
    let to = match (key, at) {
        (Key::Enter | Key::Space, _) => return at.map_or(Did::Nothing, Did::Select),
        (Key::Home, _) => rows.first(),
        (Key::End, _) => rows.last(),
        (Key::ArrowDown | Key::ArrowUp, None) => rows.first(),
        (Key::ArrowDown, Some(at)) => rows.after(at, at.saturating_add(1)),
        (Key::ArrowUp, Some(at)) => rows.before(at, at.saturating_sub(1)),
        _ => return Did::Passes,
    };
    to.map_or(Did::Nothing, Did::Focus)
}

/// A key with Alt: Space is the window's (E38, E46), which egui would click the row at; the
/// others go on.
fn other_alt(key: Key) -> Did {
    if key == Key::Space {
        Did::Nothing
    } else {
        Did::Passes
    }
}

#[cfg(test)]
mod tests {
    use crate::row_walk::{Did, Rows, Walk};
    use native_theme_egui::egui::{Key, Modifiers};

    /// Twelve rows, the third and the last disabled, four whole in view from the fourth on.
    fn rows(several: bool) -> Rows<'static> {
        fn dead(row: usize) -> bool {
            row == 2 || row == 11
        }
        Rows {
            count: 12,
            whole: 4,
            shown: Some((3, 6)),
            several,
            dead: &dead,
        }
    }

    /// Every key from the row 4, with its fact. Were the arm GTK's, a page would go on by three
    /// rows, Left would be taken and Ctrl+Space would select.
    #[test]
    fn each_key_does_what_win_ui_reads() {
        let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
        let both = Modifiers::CTRL | Modifiers::SHIFT;
        let range = |to, keep| Did::Range { to, keep };
        for (several, key, held, want) in [
            // E36
            (false, Key::ArrowDown, none, Did::Select(5)),
            (false, Key::ArrowUp, none, Did::Select(3)),
            (false, Key::Home, none, Did::Select(0)),
            (false, Key::End, none, Did::Select(10)),
            (false, Key::ArrowDown, ctrl, Did::Focus(5)),
            (false, Key::End, ctrl, Did::Focus(10)),
            (false, Key::ArrowLeft, none, Did::GoesOn),
            (false, Key::ArrowRight, none, Did::GoesOn),
            // E37
            (false, Key::PageDown, none, Did::Select(6)),
            (false, Key::PageUp, none, Did::Select(3)),
            (false, Key::PageDown, ctrl, Did::Focus(6)),
            // E38
            (false, Key::Enter, none, Did::Select(4)),
            (false, Key::Space, none, Did::Select(4)),
            (false, Key::Space, ctrl, Did::Turn(4)),
            (false, Key::Space, Modifiers::ALT, Did::Nothing),
            // E41
            (false, Key::Tab, none, Did::Leaves(false)),
            // E43
            (true, Key::ArrowDown, none, Did::Select(5)),
            (true, Key::ArrowDown, shift, range(5, false)),
            (true, Key::ArrowDown, both, range(5, true)),
            (true, Key::A, ctrl, Did::All),
            (false, Key::A, ctrl, Did::Passes),
            // E109
            (false, Key::ArrowDown, shift, Did::Select(5)),
            (false, Key::ArrowDown, both, Did::Focus(5)),
            (false, Key::Space, shift, Did::Select(4)),
        ] {
            let did = Walk::WinUi.key(key, held, Some(4), rows(several));
            assert_eq!(did, want, "{key:?} with {held:?}, several: {several}");
        }
    }

    /// E36, E37: a disabled row is passed over, at an end nothing is chosen and the key goes on,
    /// and a page from the last or the first wholly shown row, or past it, goes on by a page.
    /// Were the page counted from the rows in view alone, it would stay at the row 6.
    #[test]
    fn a_move_ends_at_the_ends_and_a_page_goes_on_by_a_page() {
        let from = |key, at| Walk::WinUi.key(key, Modifiers::NONE, Some(at), rows(false));
        assert_eq!(from(Key::ArrowDown, 1), Did::Select(3));
        assert_eq!(from(Key::ArrowDown, 10), Did::AtEnd(true));
        assert_eq!(from(Key::End, 10), Did::AtEnd(true));
        assert_eq!(from(Key::ArrowUp, 0), Did::AtEnd(false));
        assert_eq!(from(Key::Home, 0), Did::AtEnd(false));
        assert_eq!(from(Key::PageDown, 6), Did::Select(10));
        assert_eq!(from(Key::PageDown, 9), Did::Select(10));
        assert_eq!(from(Key::PageUp, 3), Did::Select(0));
        assert_eq!(from(Key::PageUp, 0), Did::AtEnd(false));
    }

    /// E45 to E47: in the pane the moving keys move the focus alone and Enter and Space choose.
    /// Were the pane's arm the list's, Down would select.
    #[test]
    fn the_keys_of_the_pane_move_the_focus_alone() {
        for (key, want) in [
            (Key::ArrowDown, Did::Focus(5)),
            (Key::ArrowUp, Did::Focus(3)),
            (Key::Home, Did::Focus(0)),
            (Key::End, Did::Focus(10)),
            (Key::Enter, Did::Select(4)),
            (Key::Space, Did::Select(4)),
            (Key::ArrowLeft, Did::Passes),
            (Key::PageDown, Did::Passes),
            (Key::Tab, Did::Leaves(false)),
        ] {
            let did = Walk::WinUiPane.key(key, Modifiers::NONE, Some(4), rows(false));
            assert_eq!(did, want, "{key:?}");
        }
        let end = Walk::WinUiPane.key(Key::ArrowDown, Modifiers::NONE, Some(10), rows(false));
        assert_eq!(end, Did::Nothing, "no wrap");
    }
}
