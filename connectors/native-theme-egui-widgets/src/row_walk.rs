//! The keys of a list, a table and a side bar under the models of GTK, AppKit and WinUI
//! (`list.interaction` and `sidebar.interaction`): one pure step a key, which the views carry out.
//! Qt's model is the views' own.

use native_theme_egui::egui::{self, Event, Key};
#[cfg(feature = "tables")]
use native_theme_egui::native_theme::ListInteraction;
use native_theme_egui::native_theme::{ResolvedTheme, SidebarInteraction};

use crate::keyboard;

mod list_view;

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

/// The letters typed in a view, one word until no row goes on with it, a key that types no letter
/// or a press ends it. Letters 200 ms apart were one word (F2I-3.3); no time was measured to end
/// one, and none does here.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Typed {
    word: String,
    /// Whether a key went down whose letter has not come: egui tells the letter after its key.
    key: bool,
}

impl Typed {
    /// Takes note of `event`, each of a pass's in their order, before its letter is looked up
    /// ([`Self::find`]).
    pub(crate) fn hear(&mut self, event: &Event) {
        match event {
            Event::Key {
                key, pressed: true, ..
            } if !keyboard::is_modifier(*key) => {
                if std::mem::replace(&mut self.key, true) {
                    self.word.clear();
                }
            }
            Event::Text(text) => {
                self.key = false;
                if text.trim().is_empty() {
                    self.word.clear();
                }
            }
            // a clipboard's shortcut comes as its event alone, without the key
            Event::PointerButton { pressed: true, .. }
            | Event::Copy
            | Event::Cut
            | Event::Paste(_) => self.word.clear(),
            _ => {}
        }
    }

    /// After a pass's events: a key whose letter has not come types none.
    pub(crate) fn heard(&mut self) {
        if std::mem::take(&mut self.key) {
            self.word.clear();
        }
    }

    /// The first enabled row of `rows` whose `words` begin with the word typed and `text`, their
    /// case not counting, else with `text` alone, which begins the word anew; `None` for a white
    /// space, which is no letter, and where no row begins so.
    pub(crate) fn find(
        &mut self,
        text: &str,
        rows: Rows<'_>,
        words: impl Fn(usize) -> Option<String>,
    ) -> Option<usize> {
        if text.trim().is_empty() {
            return None;
        }
        let begins = |word: &str| {
            (0..rows.count)
                .filter(|row| !(rows.dead)(*row))
                .find(|row| words(*row).is_some_and(|words| words.to_lowercase().starts_with(word)))
        };
        let text = text.to_lowercase();
        let longer = format!("{}{text}", self.word);
        for word in [longer, text] {
            if let Some(row) = begins(&word) {
                self.word = word;
                return Some(row);
            }
        }
        self.word.clear();
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{Did, Rows, Typed, Walk};
    use native_theme_egui::egui::{self, Event, Key, Modifiers};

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

    /// The letters of a word find the first row that begins with them (F2I-3.3), a letter no row
    /// goes on with the first that begins with it alone, and after a key that types none, one the
    /// view does not use too, a space or a press the next letter begins anew; a modifier pressed
    /// alone ends no word. Were each letter read alone, "ap" would find Pear; were the word never
    /// ended, the last "p" of each row below would find Apricot.
    #[test]
    fn the_letters_of_a_word_find_its_row() {
        let key = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let command = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        let text = |text: &str| Event::Text(text.to_owned());
        let press = Event::PointerButton {
            pos: egui::Pos2::ZERO,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        let words = ["Banana", "Apple", "Apricot", "Pear"];
        let rows = Rows {
            count: words.len(),
            whole: 4,
            shown: None,
            several: false,
            dead: &|_| false,
        };
        let word = |row: usize| words.get(row).map(|word| (*word).to_owned());
        // each pass's events, and the row the last letter of it finds
        for passes in [
            vec![
                (vec![key(Key::A), text("a")], Some(1)),
                (vec![key(Key::ShiftLeft)], None),
                (vec![key(Key::P), text("P")], Some(1)),
                (vec![key(Key::R), text("r")], Some(2)),
                (vec![key(Key::P), text("p")], Some(3)),
                (vec![key(Key::X), text("x")], None),
            ],
            vec![
                (vec![text("a")], Some(1)),
                (vec![key(Key::F5)], None),
                (vec![text("p")], Some(3)),
            ],
            vec![(
                vec![text("a"), key(Key::ArrowDown), key(Key::P), text("p")],
                Some(3),
            )],
            vec![(vec![text("a"), press, text("p")], Some(3))],
            vec![(vec![text("a"), key(Key::A), text("p")], Some(1))],
            vec![
                (vec![text("a")], Some(1)),
                (vec![command(Key::A)], None),
                (vec![key(Key::P), text("p")], Some(3)),
            ],
            vec![(vec![text("a"), Event::Copy, text("p")], Some(3))],
            vec![(
                vec![text("a"), key(Key::Space), text(" "), text("p")],
                Some(3),
            )],
        ] {
            let mut typed = Typed::default();
            for (events, want) in passes {
                let mut found = None;
                for event in &events {
                    typed.hear(event);
                    if let Event::Text(text) = event {
                        found = typed.find(text, rows, word);
                    }
                }
                typed.heard();
                assert_eq!(found, want, "{events:?}");
            }
        }
    }
}
