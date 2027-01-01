//! The keys of GTK's `GtkListBox` of one selectable row, of its `GtkListView` and `GtkColumnView`
//! and of libadwaita's `AdwSidebar`, the arms of [`Walk`](super::Walk) of their own (GN-29,
//! GN-83.19, GN-89.1 to GN-89.13).

use native_theme_egui::egui::{Key, Modifiers};

use super::{Did, Rows};

/// What `key` pressed with `held` does in a `GtkListBox` that selects one row, from the row `at`,
/// the one the focus is on: Down, Up, Home, End, Page Down and Page Up go to a row and select it,
/// a page the whole rows in view less one, Shift changing nothing, and with Ctrl the focus goes
/// alone; at an end nothing changes (GN-29, GN-89.1 to GN-89.3). Space and Enter select and
/// activate the row, Ctrl+Space turns it over, and Space with Shift and Enter with Ctrl or Shift
/// do nothing, taken all the same, as egui would click the row at them (GN-89.4, GN-89.5). Tab
/// and Shift+Tab go to the next and the previous row and select it, off the last and the first
/// they leave the list, and with Ctrl at once (GN-89.7). Left and Right do nothing (GN-29).
pub(super) fn list_box(key: Key, held: Modifiers, at: Option<usize>, rows: Rows<'_>) -> Did {
    if held.alt || held.mac_cmd {
        return Did::Passes;
    }
    let ctrl = held.ctrl || held.command;
    let activate = |row| Did::Activate { row, select: true };
    match key {
        Key::Tab if ctrl => Did::Leaves(held.shift),
        Key::Tab => beside(held.shift, at, rows).map_or(Did::Leaves(held.shift), Did::Select),
        Key::Space if held.shift => Did::Nothing,
        Key::Space if ctrl => live(at, rows).map_or(Did::Nothing, Did::Turn),
        Key::Enter if ctrl || held.shift => Did::Nothing,
        Key::Space | Key::Enter => live(at, rows).map_or(Did::Nothing, activate),
        Key::ArrowLeft | Key::ArrowRight => Did::Nothing,
        _ if !moves(key) => Did::Passes,
        _ => match target(key, at, rows) {
            None => Did::Nothing,
            Some(row) if ctrl => Did::Focus(row),
            Some(row) => Did::Select(row),
        },
    }
}

/// What `key` pressed with `held` does in a `GtkListView` or a `GtkColumnView`, which a list of
/// several selectable rows and a table follow: the moving keys as a [`list_box`]'s, but with Shift
/// they select the range from the anchor where several rows may be selected, with Ctrl too
/// (GN-89.2, GN-89.3); Space turns the row over there, with Ctrl too, and with Shift adds it, and
/// selects it where one row is (GN-89.4). Enter activates the row and leaves the selection
/// (GN-89.5); Ctrl+A selects every row of several and Ctrl+Shift+A none (GN-89.6). Tab and
/// Shift+Tab move the focus alone, and leave as a list box's (GN-89.7).
pub(super) fn view(key: Key, held: Modifiers, at: Option<usize>, rows: Rows<'_>) -> Did {
    if held.alt || held.mac_cmd {
        return Did::Passes;
    }
    let ctrl = held.ctrl || held.command;
    let activate = |row| Did::Activate { row, select: false };
    match key {
        Key::Tab if ctrl => Did::Leaves(held.shift),
        Key::Tab => beside(held.shift, at, rows).map_or(Did::Leaves(held.shift), Did::Focus),
        Key::A if ctrl && rows.several => Did::Whole(!held.shift),
        Key::Space if rows.several && held.shift => live(at, rows).map_or(Did::Nothing, Did::Add),
        Key::Space if rows.several => live(at, rows).map_or(Did::Nothing, Did::Turn),
        Key::Space => live(at, rows).map_or(Did::Nothing, Did::Select),
        Key::Enter if ctrl || held.shift => Did::Nothing,
        Key::Enter => live(at, rows).map_or(Did::Nothing, activate),
        Key::ArrowLeft | Key::ArrowRight => Did::Nothing,
        _ if !moves(key) => Did::Passes,
        _ => match target(key, at, rows) {
            None => Did::Nothing,
            Some(to) if held.shift && rows.several => Did::Range { to, keep: false },
            Some(row) if ctrl && !held.shift => Did::Focus(row),
            Some(row) => Did::Select(row),
        },
    }
}

/// What `key` pressed with `held` does in an `AdwSidebar`: the moving keys as a [`list_box`]'s,
/// but at an end Down, Up and the page keys give the focus to the control after the side bar or
/// before it, and the selection stays (GN-89.13; with Ctrl not measured, alike). Space, Ctrl+Space
/// and Enter select and activate the item the focus is on, and Shift+Space does nothing. Tab
/// leaves (GN-83.19).
pub(super) fn side_bar(key: Key, held: Modifiers, at: Option<usize>, rows: Rows<'_>) -> Did {
    let ctrl = held.ctrl || held.command;
    if key == Key::Tab && !ctrl && !held.alt {
        return Did::Leaves(held.shift);
    }
    if held.alt || held.mac_cmd {
        return Did::Passes;
    }
    let activate = |row| Did::Activate { row, select: true };
    match key {
        Key::Space if held.shift => Did::Nothing,
        Key::Space => live(at, rows).map_or(Did::Nothing, activate),
        Key::Enter if !held.any() => live(at, rows).map_or(Did::Nothing, activate),
        Key::ArrowLeft | Key::ArrowRight => Did::Nothing,
        _ if !moves(key) => Did::Passes,
        _ => match target(key, at, rows) {
            None if rows.count == 0 => Did::Nothing,
            None => Did::Beyond(matches!(key, Key::ArrowUp | Key::PageUp)),
            Some(row) if ctrl => Did::Focus(row),
            Some(row) => Did::Select(row),
        },
    }
}

/// The row `at` where it is enabled: the application may have disabled it since it got the focus,
/// and Space and Enter then do nothing on it (not measured).
fn live(at: Option<usize>, rows: Rows<'_>) -> Option<usize> {
    at.filter(|row| rows.live(*row))
}

/// Whether `key` goes to another row ([`target`]).
fn moves(key: Key) -> bool {
    matches!(
        key,
        Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End | Key::PageDown | Key::PageUp
    )
}

/// The row the moving `key` goes to from `at`, the first one from none; `None` at an end, where
/// Home and End stay on their row.
fn target(key: Key, at: Option<usize>, rows: Rows<'_>) -> Option<usize> {
    let page = rows.whole.saturating_sub(1).max(1);
    match (key, at) {
        (Key::End, _) => rows.last(),
        (Key::ArrowDown, Some(at)) => rows.after(at, at.saturating_add(1)),
        (Key::ArrowUp, Some(at)) => rows.before(at, at.saturating_sub(1)),
        (Key::PageDown, Some(at)) => rows.after(at, at.saturating_add(page)),
        (Key::PageUp, Some(at)) => rows.before(at, at.saturating_sub(page)),
        _ => rows.first(),
    }
}

/// The row after `at`, the one before where `back`; from none the first, the last where `back`.
fn beside(back: bool, at: Option<usize>, rows: Rows<'_>) -> Option<usize> {
    match at {
        Some(at) if back => rows.before(at, at.saturating_sub(1)),
        Some(at) => rows.after(at, at.saturating_add(1)),
        None if back => rows.last(),
        None => rows.first(),
    }
}

#[cfg(test)]
mod tests {
    use crate::row_walk::{Did, Rows, Walk};
    use native_theme_egui::egui::{Key, Modifiers};

    /// Ten rows, the third and the last disabled, four whole in view.
    fn rows(several: bool) -> Rows<'static> {
        fn dead(row: usize) -> bool {
            row == 2 || row == 9
        }
        Rows {
            count: 10,
            whole: 4,
            shown: None,
            several,
            dead: &dead,
        }
    }

    /// Every key from the row 4 in each of GTK's three, with its fact. Were the side bar's arm the
    /// list box's, its Space would do with Shift what it does alone; were the view's the list
    /// box's, Tab would select and Space never unselect.
    #[test]
    fn each_key_does_what_gtk_measured() {
        let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
        let both = Modifiers::CTRL | Modifiers::SHIFT;
        let (list, view, pane) = (Walk::Gtk, Walk::GtkView, Walk::GtkPane);
        let chosen = Did::Activate {
            row: 4,
            select: true,
        };
        let activated = Did::Activate {
            row: 4,
            select: false,
        };
        let range = |to| Did::Range { to, keep: false };
        for (walk, several, key, held, want) in [
            // GN-29, GN-83.19, GN-89.2
            (list, false, Key::ArrowDown, none, Did::Select(5)),
            (list, false, Key::ArrowUp, none, Did::Select(3)),
            (list, false, Key::ArrowDown, shift, Did::Select(5)),
            (list, false, Key::ArrowDown, ctrl, Did::Focus(5)),
            (list, false, Key::ArrowUp, ctrl, Did::Focus(3)),
            (list, false, Key::ArrowDown, both, Did::Focus(5)),
            (list, false, Key::Home, none, Did::Select(0)),
            (list, false, Key::Home, ctrl, Did::Focus(0)),
            (list, false, Key::End, none, Did::Select(8)),
            (list, false, Key::End, ctrl, Did::Focus(8)),
            (list, false, Key::PageDown, none, Did::Select(7)),
            (list, false, Key::PageDown, ctrl, Did::Focus(7)),
            (list, false, Key::PageUp, none, Did::Select(1)),
            (list, false, Key::PageUp, ctrl, Did::Focus(1)),
            (list, false, Key::ArrowLeft, none, Did::Nothing),
            (list, false, Key::ArrowRight, none, Did::Nothing),
            // GN-89.4, GN-89.5
            (list, false, Key::Space, none, chosen),
            (list, false, Key::Space, ctrl, Did::Turn(4)),
            (list, false, Key::Space, shift, Did::Nothing),
            (list, false, Key::Space, both, Did::Nothing),
            (list, false, Key::Enter, none, chosen),
            (list, false, Key::Enter, ctrl, Did::Nothing),
            (list, false, Key::Enter, shift, Did::Nothing),
            // GN-89.6
            (list, false, Key::A, ctrl, Did::Passes),
            // GN-89.7
            (list, false, Key::Tab, none, Did::Select(5)),
            (list, false, Key::Tab, shift, Did::Select(3)),
            (list, false, Key::Tab, ctrl, Did::Leaves(false)),
            (list, false, Key::Tab, both, Did::Leaves(true)),
            // the views, one row selected
            (view, false, Key::ArrowDown, none, Did::Select(5)),
            (view, false, Key::ArrowDown, ctrl, Did::Focus(5)),
            (view, false, Key::ArrowDown, shift, Did::Select(5)),
            (view, false, Key::ArrowDown, both, Did::Select(5)),
            (view, false, Key::Space, none, Did::Select(4)),
            (view, false, Key::Space, ctrl, Did::Select(4)),
            (view, false, Key::Enter, none, activated),
            (view, false, Key::A, ctrl, Did::Passes),
            (view, false, Key::Tab, none, Did::Focus(5)),
            // and several
            (view, true, Key::ArrowDown, none, Did::Select(5)),
            (view, true, Key::ArrowDown, ctrl, Did::Focus(5)),
            (view, true, Key::ArrowDown, shift, range(5)),
            (view, true, Key::End, shift, range(8)),
            (view, true, Key::PageUp, shift, range(1)),
            (view, true, Key::ArrowDown, both, range(5)),
            (view, true, Key::Space, none, Did::Turn(4)),
            (view, true, Key::Space, ctrl, Did::Turn(4)),
            (view, true, Key::Space, shift, Did::Add(4)),
            (view, true, Key::Space, both, Did::Add(4)),
            (view, true, Key::Enter, none, activated),
            (view, true, Key::Enter, ctrl, Did::Nothing),
            (view, true, Key::A, ctrl, Did::Whole(true)),
            (view, true, Key::A, both, Did::Whole(false)),
            (view, true, Key::Tab, none, Did::Focus(5)),
            (view, true, Key::Tab, shift, Did::Focus(3)),
            (view, true, Key::Tab, ctrl, Did::Leaves(false)),
            // GN-89.13
            (pane, false, Key::ArrowDown, none, Did::Select(5)),
            (pane, false, Key::ArrowDown, shift, Did::Select(5)),
            (pane, false, Key::End, ctrl, Did::Focus(8)),
            (pane, false, Key::Space, none, chosen),
            (pane, false, Key::Space, ctrl, chosen),
            (pane, false, Key::Space, shift, Did::Nothing),
            (pane, false, Key::Enter, none, chosen),
            (pane, false, Key::ArrowLeft, none, Did::Nothing),
            (pane, false, Key::Tab, none, Did::Leaves(false)),
            (pane, false, Key::Tab, shift, Did::Leaves(true)),
        ] {
            let did = walk.key(key, held, Some(4), rows(several));
            assert_eq!(did, want, "{walk:?}, {several}: {key:?} with {held:?}");
        }
    }

    /// A row disabled since it got the focus is neither activated nor selected, added or turned
    /// over by Space and Enter. Were it not asked for, a list would tell the application to open
    /// it.
    #[test]
    fn space_and_enter_do_nothing_on_a_disabled_row() {
        let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
        for (walk, several) in [
            (Walk::Gtk, false),
            (Walk::GtkView, false),
            (Walk::GtkView, true),
            (Walk::GtkPane, false),
        ] {
            for (key, held) in [
                (Key::Space, none),
                (Key::Space, ctrl),
                (Key::Space, shift),
                (Key::Enter, none),
            ] {
                let did = walk.key(key, held, Some(2), rows(several));
                let case = format!("{walk:?}, {several}: {key:?} with {held:?}");
                assert_eq!(did, Did::Nothing, "{case}");
            }
        }
    }

    /// GN-89.1, GN-89.7, GN-89.13: a moving key at an end stays in a list and leaves the side bar,
    /// Home and End staying there too, and Tab leaves the list off its last row; a disabled row is
    /// passed over by each. Were the side bar's end the list's, Down would do nothing.
    #[test]
    fn an_end_is_each_ones_own() {
        let none = Modifiers::NONE;
        for (walk, key, at, want) in [
            (Walk::Gtk, Key::ArrowDown, Some(8), Did::Nothing),
            (Walk::Gtk, Key::PageUp, Some(0), Did::Nothing),
            (Walk::Gtk, Key::Tab, Some(8), Did::Leaves(false)),
            (Walk::Gtk, Key::Tab, Some(1), Did::Select(3)),
            (Walk::GtkView, Key::ArrowDown, Some(8), Did::Nothing),
            (Walk::GtkView, Key::Tab, Some(8), Did::Leaves(false)),
            (Walk::GtkView, Key::Tab, Some(1), Did::Focus(3)),
            (Walk::GtkPane, Key::ArrowDown, Some(8), Did::Beyond(false)),
            (Walk::GtkPane, Key::PageDown, Some(8), Did::Beyond(false)),
            (Walk::GtkPane, Key::ArrowUp, Some(0), Did::Beyond(true)),
            (Walk::GtkPane, Key::PageUp, Some(0), Did::Beyond(true)),
            (Walk::GtkPane, Key::End, Some(8), Did::Select(8)),
            (Walk::GtkPane, Key::ArrowDown, None, Did::Select(0)),
        ] {
            let did = walk.key(key, none, at, rows(false));
            assert_eq!(did, want, "{walk:?}: {key:?} from {at:?}");
        }
        for (walk, at, want) in [
            (Walk::Gtk, Some(0), Did::Leaves(true)),
            (Walk::Gtk, None, Did::Select(8)),
            (Walk::GtkView, Some(0), Did::Leaves(true)),
        ] {
            let did = walk.key(Key::Tab, Modifiers::SHIFT, at, rows(false));
            assert_eq!(did, want, "{walk:?}: Shift+Tab from {at:?}");
        }
    }
}
