//! The keys and presses of a list, a table or a side bar where the theme
//! states an interaction other than Qt's, whose own are the views' code:
//! GTK's list box, its list and column views and `AdwSidebar`, AppKit's
//! table view and WinUI's list and navigation views (`list.interaction`
//! `GtkListBox`, `NsTableView`, `WinUiListView`; `sidebar.interaction`
//! `GtkListBox`, `NsOutlineView`, `WinUiNavigationView`). A key no source
//! reads goes on, as under a theme that states none.

use iced_core::keyboard::key::Named;
use iced_core::keyboard::{self, Modifiers};
use iced_core::widget::{self, Operation};
use iced_core::{Event, Rectangle, mouse, touch};
use native_theme::{ListInteraction, SidebarInteraction};

use super::{Current, Keys, Move, RowSet, is_disabled, key_move};
use crate::focus_ring::Focus;
use crate::scale::is_menu_key;
use crate::widgets::selection::{Change, press_change};
use crate::widgets::typed::{Prefix, begins_with};

mod gtk;
mod winui;

/// Whose keys and presses a view has, where they are not Qt's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rule {
    /// A `GtkListBox` that selects one row (gnome-rows.md GN-29, GN-89.1 to
    /// GN-89.9).
    GtkList,
    /// A `GtkListView` or a `GtkColumnView`: a list that selects several rows
    /// and a table under the same interaction (GN-89.2 to GN-89.9).
    GtkView,
    /// An `AdwSidebar` (GN-83.19, GN-89.13, GN-89.14).
    GtkSideBar,
    /// An `NSTableView` or `NSOutlineView` (macos-rows.md F2I-3.1 to
    /// F2I-3.4, MAC-48.1).
    Ns,
    /// A `ListView`, its mode Extended where it selects several rows
    /// (windows.md E35 to E44).
    WinList,
    /// A `NavigationView`'s pane (E45 to E49).
    WinSideBar,
}

impl Rule {
    /// The rule of a list of one chosen row.
    pub(crate) fn of_list(interaction: Option<ListInteraction>) -> Option<Self> {
        match interaction? {
            ListInteraction::GtkListBox => Some(Self::GtkList),
            ListInteraction::NsTableView => Some(Self::Ns),
            ListInteraction::WinUiListView => Some(Self::WinList),
            _ => None,
        }
    }

    /// The rule in place of this one, a list's ([`Self::of_list`]), in a
    /// list of several rows and in a table: GTK's are views of another kind
    /// (GN-89.8).
    pub(crate) fn of_view(self) -> Self {
        match self {
            Self::GtkList => Self::GtkView,
            rule => rule,
        }
    }

    /// The rule of a side bar.
    pub(crate) fn of_side_bar(interaction: Option<SidebarInteraction>) -> Option<Self> {
        match interaction? {
            SidebarInteraction::GtkListBox => Some(Self::GtkSideBar),
            SidebarInteraction::NsOutlineView => Some(Self::Ns),
            SidebarInteraction::WinUiNavigationView => Some(Self::WinSideBar),
            _ => None,
        }
    }

    /// Whether the release of a press on a row chooses it, the press not
    /// (GN-29; windows.md E40, E48), where the theme does not state it
    /// ([`chooses_at_release`]).
    fn chooses_at_release(self) -> bool {
        self != Self::Ns
    }

    /// Whether the release that chooses a row also gives the view the
    /// focus, a press on a row not (E40, E48; GN-89.8, GN-89.14).
    pub(crate) fn focuses_at_release(self) -> bool {
        matches!(
            self,
            Self::GtkList | Self::GtkSideBar | Self::WinList | Self::WinSideBar
        )
    }

    /// Whether a press on a row makes it the current one, its release
    /// choosing it wherever that falls (GN-89.8, GN-89.9).
    pub(crate) fn press_makes_current(self) -> bool {
        self == Self::GtkView
    }

    /// Whether the pointer gone from the row pressed ends the press, its
    /// release back on the row choosing nothing (GN-89.9).
    pub(crate) fn drops_a_left_press(self) -> bool {
        matches!(self, Self::GtkList | Self::GtkSideBar)
    }

    /// Whether the right button gives a row the focus, choosing nothing
    /// (E40); a navigation view's is not read.
    pub(crate) fn right_press_focuses(self) -> bool {
        self == Self::WinList
    }

    /// Whether Control with a click on the one chosen row clears its choice
    /// (E40).
    pub(crate) fn turns_over(self) -> bool {
        self == Self::WinList
    }

    /// Whether a row shown in part is shown whole as it is chosen by the
    /// pointer (GN-83.22, E42); AppKit's waits (MAC-48.1:
    /// [`super::RowsLook::reveal_wait`]), and a navigation view's is not
    /// read.
    pub(crate) fn reveals_at_once(self) -> bool {
        matches!(
            self,
            Self::GtkList | Self::GtkView | Self::GtkSideBar | Self::WinList
        )
    }

    /// Whether `event` asks for the context menu of a row: of WinUI's focused
    /// one the press of Shift+F10 and the release of the Menu key (E44), of a
    /// GTK side bar's chosen one the press of either (GN-89.14).
    pub(crate) fn asks_for_menu(self, event: &Event) -> bool {
        let asks = crate::scale::asks_for_menu(event);
        match self {
            Self::WinList => asks && !is_menu_key(event),
            Self::GtkSideBar => {
                asks && matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }))
            }
            Self::GtkList | Self::GtkView | Self::Ns | Self::WinSideBar => false,
        }
    }

    /// Whether the menu [`Self::asks_for_menu`] opens is the chosen row's,
    /// whichever has the focus (GN-89.14).
    pub(crate) fn menu_of_the_chosen(self) -> bool {
        self == Self::GtkSideBar
    }

    /// Whether a part-shown row pressed waits before it is shown whole.
    pub(crate) fn waits(self) -> bool {
        self == Self::Ns
    }

    /// The modifiers a press on one of several rows is read with: AppKit's
    /// Shift the range and Command the row added (F2I-3.4), Command being
    /// the key `iced` names so, Control off macOS; WinUI's and GTK's Shift
    /// and Control (E43, GN-89.8).
    pub(crate) fn press_modifiers(self, held: Modifiers) -> Modifiers {
        let mut read = Modifiers::empty();
        match self {
            Self::Ns => {
                read.set(Modifiers::SHIFT, held.shift());
                read.set(Modifiers::CTRL, held.command());
            }
            Self::WinList | Self::GtkView => read = held & (Modifiers::SHIFT | Modifiers::CTRL),
            Self::GtkList | Self::GtkSideBar | Self::WinSideBar => {}
        }
        read
    }

    /// How a press or the release that ends one, `event`, changes several
    /// selected rows, the row pressed `selected` or not, with the
    /// `modifiers` [`Self::press_modifiers`] reads: [`press_change`], but
    /// WinUI's and GTK's Shift, whose range leaves no row of an earlier
    /// Control press beside it, and keeps every one with Control held too
    /// (E43, GN-89.8).
    pub(crate) fn press_change(
        self,
        event: &Event,
        modifiers: Modifiers,
        selected: bool,
    ) -> Change {
        if matches!(self, Self::WinList | Self::GtkView) && modifiers.shift() {
            Change::Range(modifiers.control())
        } else {
            press_change(event, modifiers, selected, false)
        }
    }

    /// The focus the view's [`Current`] is told: AppKit's gives no row by
    /// itself. WinUI's always lies on a row, the first where none is chosen
    /// and none had it (E107).
    fn focus(self, focus: &Focus) -> Focus {
        match self {
            Self::GtkList | Self::GtkView | Self::GtkSideBar | Self::WinList | Self::WinSideBar => {
                *focus
            }
            Self::Ns => Focus::default(),
        }
    }
}

/// Whether the release of a press on a row chooses it, the press not: as
/// `stated`, `list.selects_at_press` or `sidebar.selects_at_press`, says,
/// else as the view's `rule` does, a view without one choosing at the press.
pub(crate) fn chooses_at_release(stated: Option<bool>, rule: Option<Rule>) -> bool {
    stated.map_or(rule.is_some_and(Rule::chooses_at_release), |at_press| {
        !at_press
    })
}

/// What a key does to the rows of a view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    /// The key goes on.
    PassOn,
    /// The key is used up, nothing changing.
    Stay,
    /// The row at this index made current and chosen alone.
    To(usize),
    /// The row at this index, the current one, chosen, beside the others
    /// where the view selects several.
    Select(usize),
    /// The row at this index made current, the choice kept.
    Focus(usize),
    /// The row at this index scrolled into view, nothing else changing.
    Show(usize),
    /// The choice of the row at this index, the current one, turned over.
    Toggle(usize),
    /// The row at this index made current and, of several rows, the range
    /// from the anchor to it selected, the rest kept where `true`.
    Range(usize, bool),
    /// Every one of several rows changed so, the current one kept: WinUI's
    /// Ctrl+A, GTK's and its Ctrl+Shift+A.
    Every(Change),
    /// The focus goes to the next control where `true`, else to the one
    /// before ([`crate::scale::leave_focus`]), and the key goes on.
    Leave(bool),
    /// The view scrolled to its foot where `true`, else to its top, and the
    /// key goes on.
    Rest(bool),
}

/// The rows of a view as a key finds them, where they are laid out before
/// the view scrolls them.
pub(crate) struct Laid<'a> {
    /// Each row's box.
    pub(crate) rows: &'a [Rectangle],
    /// The box round everything the view scrolls.
    pub(crate) content: Rectangle,
    /// The part of it the view shows.
    pub(crate) view: Option<Rectangle>,
    /// The rows' texts ([`labels`]).
    pub(crate) labels: &'a [String],
    /// Whether the view selects several rows.
    pub(crate) several: bool,
}

impl Laid<'_> {
    /// What is scrolled into view with the row at `row`, which `event`
    /// reached under `rule`: its span from the content's top where that is
    /// more than the row's own.
    pub(crate) fn span(&self, rule: Rule, event: &Event, row: usize) -> Option<(f32, f32)> {
        let row = self.rows.get(row).filter(|_| rule == Rule::WinList)?;
        winui::page_span(event, *row, self)
    }

    /// The content's very top or foot ([`Act::Rest`]), as [`Self::span`]
    /// gives a span.
    pub(crate) fn end(&self, foot: bool) -> (f32, f32) {
        let y = if foot { self.content.height } else { 0.0 };
        (y, y)
    }
}

/// The application's chosen row as last seen, with its key where the rows
/// have keys.
type Chosen = Option<(usize, Option<u64>)>;

/// What a view under a [`Rule`] keeps between events beside its
/// [`Current`]: the chosen row it last took as the current one, so that the
/// current row may leave it ([`Act::Focus`]) until the application names
/// another, and the letters typed.
#[derive(Clone, Debug, Default)]
pub(crate) struct Led {
    chosen: Chosen,
    typed: Prefix,
    /// Where the last key or press was Tab, whether Shift was held: with it
    /// a view that has no row chosen is entered from its foot (E108,
    /// GN-89.7).
    tab: Option<bool>,
    /// Whether the view held the focus at the last [`Self::follow`].
    held: bool,
    /// Tab gave the view the focus, and the row it lies on is still to be
    /// chosen ([`Self::take_entered`]).
    came: bool,
}

/// The chosen row at `selected` as [`Led::chosen`] keeps it.
fn named(selected: Option<usize>, rows: RowSet<'_>) -> Chosen {
    let row = selected?;
    let key = rows.keys.and_then(|keys| keys.get(row)).copied();
    Some((row, key))
}

impl Led {
    /// The chosen row at `selected` where the application named it since
    /// [`Self::follow`], by its key where the rows have keys: the row then
    /// current.
    fn newly(&self, selected: Option<usize>, rows: RowSet<'_>) -> Option<usize> {
        let now = named(selected.filter(|row| rows.enabled(*row)), rows)?;
        let same = match (self.chosen, now) {
            (Some((_, Some(was))), (_, Some(key))) => was == key,
            (Some((was, _)), (row, _)) => was == row,
            (None, _) => false,
        };
        (!same).then_some(now.0)
    }

    /// Takes in `event`, whoever used it up: whether it is a Tab, and
    /// whether it ends the word typed, as every key but a letter does, a
    /// shortcut too; Shift and Caps Lock are part of a capital.
    pub(crate) fn see(&mut self, event: &Event) {
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                let tab = *key == keyboard::Key::Named(Named::Tab)
                    && modifiers.difference(Modifiers::SHIFT).is_empty();
                self.tab = tab.then(|| modifiers.shift());
                let types = match key {
                    keyboard::Key::Character(_) => {
                        modifiers.difference(Modifiers::SHIFT).is_empty()
                    }
                    key => matches!(key, keyboard::Key::Named(Named::Shift | Named::CapsLock)),
                };
                if !types {
                    self.typed.clear();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => self.tab = None,
            _ => {}
        }
    }

    /// The last row not disabled, where the focus enters a view under
    /// `rule` by Shift+Tab and lies on `first`, its first: WinUI's
    /// navigation view's with none chosen (E108), and GTK's list box's and
    /// side bar's (GN-89.7).
    fn entered(
        &self,
        rule: Rule,
        current: &Current,
        rows: RowSet<'_>,
        first: Option<usize>,
    ) -> Option<usize> {
        let by_rule = matches!(rule, Rule::WinSideBar | Rule::GtkList | Rule::GtkSideBar);
        let back = self.tab == Some(true) && by_rule && current.is_none();
        let last = rows.last().filter(|_| back);
        first.map(|row| last.unwrap_or(row))
    }

    /// The current row of a view of `rows` under `rule`, the one at
    /// `selected` chosen: none where AppKit's view has none chosen, and the
    /// first row not disabled where GTK's or WinUI's holds the focus with
    /// none chosen and none current before ([`Self::entered`] aside).
    pub(crate) fn row(
        &self,
        rule: Rule,
        current: &Current,
        (selected, rows): (Option<usize>, RowSet<'_>),
        focus: &Focus,
    ) -> Option<usize> {
        self.newly(selected, rows).or_else(|| {
            let row = current.row(None, rows, &rule.focus(focus));
            self.entered(rule, current, rows, row)
        })
    }

    /// Takes in an event's outcome as [`Current::follow`] does. A removed
    /// current row chooses none in its place, which no source reads. While
    /// the focus is away the row of `chosen` that can be current, the one
    /// chosen row of WinUI's views and of GTK's list box and side bar or the
    /// first of WinUI's several, is so again, and Tab comes back to it (E41,
    /// E49, GN-89.7, GN-89.13).
    pub(crate) fn follow(
        &mut self,
        rule: Rule,
        current: &mut Current,
        (selected, chosen, rows): (Option<usize>, Option<usize>, RowSet<'_>),
        focus: &Focus,
        event: (bool, bool),
    ) {
        let newly = self.newly(selected, rows);
        let first = current.row(None, rows, &rule.focus(focus));
        let entered = self.entered(rule, current, rows, first);
        current.follow(None, rows, &rule.focus(focus), event);
        if let Some(row) = newly.or(entered.filter(|_| entered != first)) {
            current.set(row);
        }
        self.chosen = named(selected, rows);
        let _ = current.take_removed();
        let _ = current.take_chosen();
        if focus.field && !self.held {
            self.came = self.tab.is_some() && matches!(rule, Rule::GtkList | Rule::GtkSideBar);
        }
        self.held = focus.field;
        if !focus.field {
            self.came = false;
            self.typed.clear();
            match (rule, chosen.filter(|row| rows.enabled(*row))) {
                (
                    Rule::WinList | Rule::WinSideBar | Rule::GtkList | Rule::GtkSideBar,
                    Some(row),
                ) => current.set(row),
                // The row the focus left is not remembered (E108; GN-89.7:
                // the first row), where WinUI's list's is (E107).
                (Rule::WinSideBar | Rule::GtkList | Rule::GtkSideBar, None) => current.forget(),
                (Rule::WinList, None) | (Rule::GtkView | Rule::Ns, _) => {}
            }
        }
    }

    /// Whether Tab gave the focus to a GTK list box or side bar since the
    /// last call: where it has no row chosen, the one the focus lies on is
    /// then chosen (GN-89.7).
    pub(crate) fn take_entered(&mut self) -> bool {
        std::mem::take(&mut self.came)
    }

    /// Forgets the letters typed, as a press does.
    pub(crate) fn pressed(&mut self) {
        self.typed.clear();
    }

    /// What `event` does in a view under `rule` whose current row is
    /// `from`, its rows lying as `laid` says, those `disabled` passed over.
    /// No move wraps round (read of WinUI alone: as KDE's views, the plain
    /// case).
    pub(crate) fn act(
        &mut self,
        rule: Rule,
        event: &Event,
        from: Option<usize>,
        laid: &Laid<'_>,
        disabled: &[bool],
    ) -> Act {
        match rule {
            Rule::WinList | Rule::WinSideBar => {
                return winui::act(rule, event, from, laid, disabled);
            }
            Rule::GtkList | Rule::GtkView | Rule::GtkSideBar => {
                return gtk::act(rule, event, from, laid, disabled);
            }
            Rule::Ns => {}
        }
        let Laid { rows, labels, .. } = *laid;
        let page = laid.view.map(|view| view.height);
        let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
            return Act::PassOn;
        };
        if let Some(typed) = letter(rule, event) {
            let find = |typed: &str| {
                (labels.iter().enumerate()).position(|(row, label)| {
                    !is_disabled(disabled, row) && begins_with(label, typed)
                })
            };
            return self.typed.push(typed, find).map_or(Act::PassOn, Act::To);
        }
        let keyboard::Key::Named(named) = *key else {
            return Act::PassOn;
        };
        if !modifiers.is_empty() {
            return Act::PassOn;
        }
        match named {
            Named::ArrowDown | Named::ArrowUp => {
                let key = (named, false);
                match key_move(key, Keys::List, from, (rows, page, 0.0), disabled, false) {
                    Move::Pass => Act::PassOn,
                    Move::Stay => Act::Stay,
                    Move::To(row) => Act::To(row),
                }
            }
            Named::End => rows.len().checked_sub(1).map_or(Act::PassOn, Act::Show),
            _ => Act::PassOn,
        }
    }
}

/// The text `event` types to find a row by under `rule` (F2I-3.3), with
/// Shift or no modifier.
fn letter(rule: Rule, event: &Event) -> Option<&str> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Character(_),
            modified_key: keyboard::Key::Character(typed),
            modifiers,
            ..
        }) if rule == Rule::Ns && modifiers.difference(Modifiers::SHIFT).is_empty() => {
            Some(typed.as_str())
        }
        _ => None,
    }
}

/// The texts an operation meets, each with its box.
#[derive(Default)]
struct Texts(Vec<(Rectangle, String)>);

impl Operation for Texts {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text(&mut self, _id: Option<&widget::Id>, bounds: Rectangle, text: &str) {
        self.0.push((bounds, text.to_owned()));
    }
}

/// The first text of each of the rows at `rows`, empty where a row has
/// none, where `event` types a letter that finds one under `rule`; else
/// none at all. `operate` hands an operation to the scroll area of the
/// rows.
pub(crate) fn labels(
    rule: Option<Rule>,
    event: &Event,
    rows: &[Rectangle],
    operate: impl FnOnce(&mut dyn Operation),
) -> Vec<String> {
    if rule.and_then(|rule| letter(rule, event)).is_none() {
        return Vec::new();
    }
    let mut texts = Texts::default();
    operate(&mut texts);
    rows.iter()
        .map(|row| {
            (texts.0.iter())
                .find(|(bounds, _)| {
                    let middle = bounds.center_y();
                    row.y <= middle && middle < row.y + row.height
                })
                .map(|(_, text)| text.clone())
                .unwrap_or_default()
        })
        .collect()
}

#[cfg(test)]
mod tests;
