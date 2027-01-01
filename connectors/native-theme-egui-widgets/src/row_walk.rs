//! The keys of a list, a table and a side bar under the models of GTK, AppKit and WinUI
//! (`list.interaction` and `sidebar.interaction`): one pure step a key, which the views carry out.
//! Qt's model is the views' own.

use native_theme_egui::egui::{self, Key};
#[cfg(feature = "tables")]
use native_theme_egui::native_theme::ListInteraction;
use native_theme_egui::native_theme::{ResolvedTheme, SidebarInteraction};

mod list_view;

/// The seconds within which a letter joins the ones typed before it: letters 200 ms apart were
/// one prefix (F2I-3.3). A longer pause was not measured, and begins anew here.
const JOINED: f64 = 0.2;

/// Whose keys a view has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Walk {
    /// GTK 4's `GtkListBox` (GN-29; the side bar's GN-83.19).
    Gtk,
    /// AppKit's `NSTableView` and `NSOutlineView` (F2I-3).
    AppKit,
    /// WinUI's `ListView` (E35 to E44).
    #[cfg_attr(
        not(feature = "tables"),
        allow(dead_code, reason = "a list is one of the tables")
    )]
    WinUi,
    /// The items of the pane of WinUI's `NavigationView` (E45 to E49).
    WinUiPane,
}

/// The rows a key moves among.
#[derive(Clone, Copy)]
pub(crate) struct Rows<'a> {
    pub(crate) count: usize,
    /// How many rows the view holds whole.
    pub(crate) whole: usize,
    /// The first and the last row the view shows whole, where they are known.
    pub(crate) shown: Option<(usize, usize)>,
    /// Whether several rows may be selected at once.
    pub(crate) several: bool,
    /// Whether the row of a number is disabled: the keys pass over it.
    pub(crate) dead: &'a dyn Fn(usize) -> bool,
}

/// What a key does to a view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Did {
    /// The focus goes to the row, which is selected.
    Select(usize),
    /// The focus alone goes to the row, the selection as it was.
    Focus(usize),
    /// The focus goes to the row, whose selection is turned over.
    Turn(usize),
    /// The focus goes to the row, and the rows from the anchor to it are selected, the others
    /// kept where `keep`.
    Range { to: usize, keep: bool },
    /// Every row is selected, or none where every one is already.
    All,
    /// The view scrolls to its end, the focus and the selection as they were.
    ShowEnd,
    /// No row is left on that side: the view scrolls to its end, to its start where `false`, and
    /// the key goes on, moving no focus of egui's.
    AtEnd(bool),
    /// The key is used and changes nothing.
    Nothing,
    /// The key goes on and moves no focus of egui's.
    GoesOn,
    /// The key is not the view's and goes on.
    Passes,
    /// Tab leaves the view, backwards where `true`.
    Leaves(bool),
}

impl Walk {
    /// The list's and the table's under `r`; `None` under Qt's model and where none is stated.
    #[cfg(feature = "tables")]
    pub(crate) fn of_list(r: &ResolvedTheme) -> Option<Self> {
        match r.list.interaction? {
            ListInteraction::GtkListBox => Some(Self::Gtk),
            ListInteraction::NsTableView => Some(Self::AppKit),
            ListInteraction::WinUiListView => Some(Self::WinUi),
            _ => None,
        }
    }

    /// The side bar's under `r`; `None` under Qt's model and where none is stated.
    pub(crate) fn of_sidebar(r: &ResolvedTheme) -> Option<Self> {
        match r.sidebar.interaction? {
            SidebarInteraction::GtkListBox => Some(Self::Gtk),
            SidebarInteraction::NsOutlineView => Some(Self::AppKit),
            SidebarInteraction::WinUiNavigationView => Some(Self::WinUiPane),
            _ => None,
        }
    }

    /// What `key` pressed with `held` does from the row `at`, the one the focus is on.
    ///
    /// GTK: Down, Up, Home, End, Page Down and Page Up go to a row and select it, a page the
    /// whole rows in view less one, Shift changing nothing; with Ctrl the focus goes alone; Space
    /// selects the focused row, with Ctrl too; Left and Right do nothing (GN-29, GN-83.19).
    /// Measured with Ctrl: Down, Up and Space; Home, End and the page keys as those. AppKit: Down
    /// and Up select the next and the previous row and End shows the last one, the selection kept
    /// (F2I-3.1, F2I-3.2); the keys not measured go on. In both Tab leaves the view (an
    /// `AdwSidebar`'s, GN-83.19; F2F-1.1), and a move past an end, or from no row, which none of
    /// the rows measured, stays, or goes to the first row. WinUI: `list_view`; Tab leaves there
    /// too (E41, E49).
    pub(crate) fn key(
        self,
        key: Key,
        held: egui::Modifiers,
        at: Option<usize>,
        rows: Rows<'_>,
    ) -> Did {
        let ctrl = held.ctrl || held.command;
        if key == Key::Tab && !ctrl && !held.alt {
            return Did::Leaves(held.shift);
        }
        match self {
            Self::WinUi => return list_view::list(key, held, at, rows),
            Self::WinUiPane => return list_view::pane(key, held, at, rows),
            Self::Gtk | Self::AppKit => {}
        }
        if held.alt || held.mac_cmd && self == Self::Gtk {
            return Did::Passes;
        }
        let (first, last) = (rows.first(), rows.last());
        let page = rows.whole.saturating_sub(1).max(1);
        let down = |by: usize| match at {
            Some(at) => rows.after(at, at.saturating_add(by)),
            None => first,
        };
        let up = |by: usize| match at {
            Some(at) => rows.before(at, at.saturating_sub(by)),
            None => first,
        };
        let to = match (self, key) {
            (Self::Gtk, Key::Space) => return at.map_or(Did::Nothing, Did::Select),
            (Self::Gtk, Key::ArrowLeft | Key::ArrowRight) => return Did::Nothing,
            (Self::Gtk, Key::Home) => first,
            (Self::Gtk, Key::End) => last,
            (Self::Gtk, Key::PageDown) => down(page),
            (Self::Gtk, Key::PageUp) => up(page),
            (Self::AppKit, _) if held.any() => return Did::Passes,
            (Self::AppKit, Key::End) => return Did::ShowEnd,
            (_, Key::ArrowDown) => down(1),
            (_, Key::ArrowUp) => up(1),
            _ => return Did::Passes,
        };
        match to {
            None => Did::Nothing,
            Some(row) if ctrl => Did::Focus(row),
            Some(row) => Did::Select(row),
        }
    }

    /// Whether typed letters select a row (F2I-3.3; not measured on GNOME; no WinUI list reads
    /// them, E39, E47).
    pub(crate) fn finds(self) -> bool {
        self == Self::AppKit
    }

    /// Whether the left button chooses at its release (GN-29; E40, E48) and not at its press, as
    /// AppKit's on macOS 15 and 26 (MAC-57.22).
    pub(crate) fn at_release(self) -> bool {
        self != Self::AppKit
    }
}

impl Rows<'_> {
    fn live(self, row: usize) -> bool {
        !(self.dead)(row)
    }

    /// The first enabled row.
    fn first(self) -> Option<usize> {
        (0..self.count).find(|row| self.live(*row))
    }

    /// The last enabled row.
    fn last(self) -> Option<usize> {
        (0..self.count).rfind(|row| self.live(*row))
    }

    /// The enabled row after `at` nearest to `to` from there on, else before `to`.
    fn after(self, at: usize, to: usize) -> Option<usize> {
        let to = to.min(self.count.saturating_sub(1));
        (to..self.count)
            .find(|row| self.live(*row))
            .filter(|row| *row > at)
            .or_else(|| (at.saturating_add(1)..to).rfind(|row| self.live(*row)))
    }

    /// The enabled row before `at` nearest to `to` from there back, else after `to`.
    fn before(self, at: usize, to: usize) -> Option<usize> {
        (0..=to)
            .rfind(|row| self.live(*row))
            .filter(|row| *row < at)
            .or_else(|| (to.saturating_add(1)..at).find(|row| self.live(*row)))
    }

    /// Where a page down from `at` goes: the last row wholly shown, and from there or past it
    /// the one wholly shown a page further, at least one row on (E37); a page on where none is
    /// known shown.
    fn page_down(self, at: usize) -> usize {
        let page = self.whole.max(1);
        match self.shown {
            Some((_, last)) if at < last => last,
            Some((_, last)) => last.saturating_add(page).max(at.saturating_add(1)),
            None => at.saturating_add(page),
        }
    }

    /// Where a page up from `at` goes, as [`Self::page_down`]'s with the first row wholly shown.
    fn page_up(self, at: usize) -> usize {
        let page = self.whole.max(1);
        match self.shown {
            Some((first, _)) if at > first => first,
            Some((first, _)) => first.saturating_sub(page).min(at.saturating_sub(1)),
            None => at.saturating_sub(page),
        }
    }
}

/// Whether egui moves its focus at `key` by itself (`Focus::begin_pass`).
pub(crate) fn moves_focus(key: Key) -> bool {
    matches!(
        key,
        Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight
    )
}

/// The letters typed in a view, one prefix while each comes soon after the one before.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Typed {
    prefix: String,
    last: f64,
}

impl Typed {
    /// Adds `text` typed at the time `now` and answers the first enabled row of `rows` whose
    /// `words` begin with what is typed, its case not counting; `None` for a white space, which
    /// is no letter, and where no row begins so.
    pub(crate) fn find(
        &mut self,
        (text, now): (&str, f64),
        rows: Rows<'_>,
        words: impl Fn(usize) -> Option<String>,
    ) -> Option<usize> {
        if text.trim().is_empty() {
            return None;
        }
        // a pass's time is given in seconds: the pause in whole milliseconds
        let pause = (1000.0 * (now - self.last)).round();
        if pause > 1000.0 * JOINED {
            self.prefix.clear();
        }
        self.last = now;
        self.prefix.push_str(&text.to_lowercase());
        (0..rows.count)
            .filter(|row| !(rows.dead)(*row))
            .find(|row| {
                words(*row).is_some_and(|words| words.to_lowercase().starts_with(&self.prefix))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{Did, Rows, Typed, Walk};
    use native_theme_egui::egui::{Key, Modifiers};

    /// Ten rows, the third and the last disabled, four whole in view.
    fn rows() -> Rows<'static> {
        fn dead(row: usize) -> bool {
            row == 2 || row == 9
        }
        Rows {
            count: 10,
            whole: 4,
            shown: None,
            several: false,
            dead: &dead,
        }
    }

    /// Every key of each model from the row 4, with its fact; the cells no row measured are left
    /// out. Were a model's arm another's, its column would answer wrong: End selects in one and
    /// scrolls in the other, Ctrl moves the focus alone in one.
    #[test]
    fn each_key_does_what_its_model_measured() {
        let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
        for (walk, key, held, want) in [
            // GN-29, GN-83.19
            (Walk::Gtk, Key::ArrowDown, none, Did::Select(5)),
            (Walk::Gtk, Key::ArrowUp, none, Did::Select(3)),
            (Walk::Gtk, Key::ArrowDown, shift, Did::Select(5)),
            (Walk::Gtk, Key::ArrowDown, ctrl, Did::Focus(5)),
            (Walk::Gtk, Key::ArrowUp, ctrl, Did::Focus(3)),
            (Walk::Gtk, Key::Home, none, Did::Select(0)),
            (Walk::Gtk, Key::End, none, Did::Select(8)),
            (Walk::Gtk, Key::PageDown, none, Did::Select(7)),
            (Walk::Gtk, Key::PageUp, none, Did::Select(1)),
            (Walk::Gtk, Key::Space, none, Did::Select(4)),
            (Walk::Gtk, Key::Space, ctrl, Did::Select(4)),
            (Walk::Gtk, Key::ArrowLeft, none, Did::Nothing),
            (Walk::Gtk, Key::ArrowRight, none, Did::Nothing),
            (Walk::Gtk, Key::Tab, none, Did::Leaves(false)),
            // F2I-3.1, F2I-3.2, F2F-1.1
            (Walk::AppKit, Key::ArrowDown, none, Did::Select(5)),
            (Walk::AppKit, Key::ArrowUp, none, Did::Select(3)),
            (Walk::AppKit, Key::End, none, Did::ShowEnd),
            (Walk::AppKit, Key::Tab, none, Did::Leaves(false)),
            (Walk::AppKit, Key::Tab, shift, Did::Leaves(true)),
        ] {
            let did = walk.key(key, held, Some(4), rows());
            assert_eq!(did, want, "{walk:?}: {key:?} with {held:?}");
        }
    }

    /// The choices where no row measured: a disabled row passed over, no wrap at an end, the
    /// first row from none.
    #[test]
    fn a_move_passes_over_a_disabled_row_and_stays_at_an_end() {
        for walk in [Walk::Gtk, Walk::AppKit] {
            let from = |key, at| walk.key(key, Modifiers::NONE, at, rows());
            assert_eq!(from(Key::ArrowDown, Some(1)), Did::Select(3), "{walk:?}");
            assert_eq!(from(Key::ArrowUp, Some(3)), Did::Select(1), "{walk:?}");
            assert_eq!(from(Key::ArrowDown, Some(8)), Did::Nothing, "{walk:?}");
            assert_eq!(from(Key::ArrowUp, Some(0)), Did::Nothing, "{walk:?}");
            assert_eq!(from(Key::ArrowDown, None), Did::Select(0), "{walk:?}");
        }
        // a page that ends on a disabled row goes to the nearest one before it
        let page = Walk::Gtk.key(Key::PageDown, Modifiers::NONE, Some(6), rows());
        assert_eq!(page, Did::Select(8));
        let empty = Rows {
            count: 0,
            whole: 0,
            shown: None,
            several: false,
            dead: &|_| false,
        };
        let none = Walk::Gtk.key(Key::End, Modifiers::NONE, None, empty);
        assert_eq!(none, Did::Nothing, "no rows");
    }

    /// F2I-3.3: letters 200 ms apart are one prefix, whose first row is found; later ones begin
    /// anew. Were each letter read alone, "ap" would find Pear.
    #[test]
    fn letters_typed_soon_after_each_other_are_one_prefix() {
        let words = ["Banana", "Apple", "Apricot", "Pear"];
        let rows = Rows {
            count: words.len(),
            whole: 4,
            shown: None,
            several: false,
            dead: &|_| false,
        };
        let word = |row: usize| words.get(row).map(|word| (*word).to_owned());
        let mut typed = Typed::default();
        for (text, now, want) in [
            ("a", 10.0, Some(1)),
            ("p", 10.2, Some(1)),
            ("r", 10.4, Some(2)),
            ("p", 12.0, Some(3)),
            (" ", 12.1, None),
            ("x", 14.0, None),
        ] {
            assert_eq!(typed.find((text, now), rows, word), want, "{text} at {now}");
        }
    }
}
