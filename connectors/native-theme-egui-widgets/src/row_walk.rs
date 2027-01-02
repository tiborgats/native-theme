//! The keys of a list, a table and a side bar under the models of GTK, AppKit and WinUI
//! (`list.interaction` and `sidebar.interaction`): one pure step a key, which the views carry out.
//! Qt's model is the views' own.

use native_theme_egui::egui::{self, Event, Key};
#[cfg(feature = "tables")]
use native_theme_egui::native_theme::ListInteraction;
use native_theme_egui::native_theme::{ResolvedTheme, SidebarInteraction};

use crate::keyboard;

mod gtk;
mod list_view;

/// Whose keys a view has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Walk {
    /// GTK 4's `GtkListBox` of one selectable row (GN-29, GN-89).
    #[cfg_attr(
        not(feature = "tables"),
        allow(dead_code, reason = "a list is one of the tables")
    )]
    Gtk,
    /// GTK 4's `GtkListView` and `GtkColumnView`: a list of several selectable rows and a table
    /// (GN-89).
    #[cfg_attr(
        not(feature = "tables"),
        allow(dead_code, reason = "a list is one of the tables")
    )]
    GtkView,
    /// libadwaita's `AdwSidebar` (GN-83.19, GN-89.13, GN-89.14).
    GtkPane,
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
    /// The row the focus is on is activated, and selected too where `select`.
    Activate { row: usize, select: bool },
    /// The row the focus is on is selected beside the others.
    Add(usize),
    /// The focus goes to the row, and the rows from the anchor to it are selected, the others
    /// kept where `keep`.
    Range { to: usize, keep: bool },
    /// Every row is selected, or none where every one is already.
    All,
    /// Every row is selected, or none where `false`, whatever was.
    Whole(bool),
    /// The view scrolls to its end, the focus and the selection as they were.
    ShowEnd,
    /// No row is left on that side: the view scrolls to its end, to its start where `false`, and
    /// the key goes on, moving no focus of egui's.
    AtEnd(bool),
    /// No row is left on that side: the focus goes to the control after the view, before it where
    /// `true`, the selection as it was.
    Beyond(bool),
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
    /// The list's and the table's under `r`, `view` telling a table and a list of several
    /// selectable rows, which GTK has a widget of its own for; `None` under Qt's model and where
    /// none is stated.
    #[cfg(feature = "tables")]
    pub(crate) fn of_list(r: &ResolvedTheme, view: bool) -> Option<Self> {
        match r.list.interaction? {
            ListInteraction::GtkListBox if view => Some(Self::GtkView),
            ListInteraction::GtkListBox => Some(Self::Gtk),
            ListInteraction::NsTableView => Some(Self::AppKit),
            ListInteraction::WinUiListView => Some(Self::WinUi),
            _ => None,
        }
    }

    /// The side bar's under `r`; `None` under Qt's model and where none is stated.
    pub(crate) fn of_sidebar(r: &ResolvedTheme) -> Option<Self> {
        match r.sidebar.interaction? {
            SidebarInteraction::GtkListBox => Some(Self::GtkPane),
            SidebarInteraction::NsOutlineView => Some(Self::AppKit),
            SidebarInteraction::WinUiNavigationView => Some(Self::WinUiPane),
            _ => None,
        }
    }

    /// What `key` pressed with `held` does from the row `at`, the one the focus is on.
    ///
    /// GTK: `gtk`. AppKit: Down and Up select the next and the previous row and End shows the last
    /// one, the selection kept (F2I-3.1, F2I-3.2); the keys not measured go on. Tab leaves the
    /// view (F2F-1.1), and a move past an end, or from no row, which none of the rows measured,
    /// stays, or goes to the first row. WinUI: `list_view`; Tab leaves there too (E41, E49).
    pub(crate) fn key(
        self,
        key: Key,
        held: egui::Modifiers,
        at: Option<usize>,
        rows: Rows<'_>,
    ) -> Did {
        let leaves = key == Key::Tab && !held.ctrl && !held.command && !held.alt;
        match self {
            Self::Gtk => return gtk::list_box(key, held, at, rows),
            Self::GtkView => return gtk::view(key, held, at, rows),
            Self::GtkPane => return gtk::side_bar(key, held, at, rows),
            _ if leaves => return Did::Leaves(held.shift),
            Self::WinUi => return list_view::list(key, held, at, rows),
            Self::WinUiPane => return list_view::pane(key, held, at, rows),
            Self::AppKit => {}
        }
        if held.any() {
            return Did::Passes;
        }
        let to = match (key, at) {
            (Key::End, _) => return Did::ShowEnd,
            (Key::ArrowDown | Key::ArrowUp, None) => rows.first(),
            (Key::ArrowDown, Some(at)) => rows.after(at, at.saturating_add(1)),
            (Key::ArrowUp, Some(at)) => rows.before(at, at.saturating_sub(1)),
            _ => return Did::Passes,
        };
        to.map_or(Did::Nothing, Did::Select)
    }

    /// Whether typed letters select a row (F2I-3.3; no GTK list does, GN-89.6, GN-89.13, and no
    /// WinUI one reads them, E39, E47).
    pub(crate) fn finds(self) -> bool {
        self == Self::AppKit
    }

    /// Whether the model is one of GTK's, whose secondary and middle buttons select nothing and
    /// move no focus (GN-89.9, GN-89.14).
    #[cfg(feature = "tables")]
    pub(crate) fn gtk(self) -> bool {
        matches!(self, Self::Gtk | Self::GtkView | Self::GtkPane)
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

/// Whether the left button chooses at its release and not at its press: as the theme states it of
/// the list or the side bar (`selects_at_press`, `stated`; macOS 27's `false`, MAC-57.22), else as
/// the model `walk` does it, at the release under GTK's (GN-29) and WinUI's (E40, E48), at the
/// press under AppKit's and in a view of no model. Qt's is the views' own.
pub(crate) fn at_release(stated: Option<bool>, walk: Option<Walk>) -> bool {
    match stated {
        Some(at_press) => !at_press,
        None => walk.is_some_and(|walk| walk != Walk::AppKit),
    }
}

/// Whether egui moves its focus at `key` by itself (`Focus::begin_pass`).
pub(crate) fn moves_focus(key: Key) -> bool {
    matches!(
        key,
        Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight | Key::Tab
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

    /// Every key of AppKit's model from the row 4, with its fact; the cells no row measured are
    /// left out. Were its arm GTK's, End would select.
    #[test]
    fn each_key_does_what_app_kit_measured() {
        let (none, shift) = (Modifiers::NONE, Modifiers::SHIFT);
        for (walk, key, held, want) in [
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
