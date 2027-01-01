//! The keys and presses of a list, a table or a side bar where the theme
//! states an interaction other than Qt's, whose own are the views' code:
//! GTK's list box and AppKit's table view (`list.interaction` `GtkListBox`,
//! `NsTableView`; `sidebar.interaction` `GtkListBox`, `NsOutlineView`). A
//! key no source reads goes on, as under a theme that states none.

use iced_core::keyboard::key::Named;
use iced_core::keyboard::{self, Modifiers};
use iced_core::widget::{self, Operation};
use iced_core::{Event, Rectangle};
use native_theme::{ListInteraction, SidebarInteraction};

use super::{Current, Keys, Move, RowSet, is_disabled, key_move};
use crate::focus_ring::Focus;
use crate::widgets::typed::{Prefix, begins_with};

/// Whose keys and presses a view has, where they are not Qt's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rule {
    /// A `GtkListBox` or `GtkListView` (gnome-rows.md GN-29, GN-83.22).
    GtkList,
    /// The same as a side bar (GN-83.19), where Return and Ctrl+Space
    /// select the focused row too.
    GtkSideBar,
    /// An `NSTableView` or `NSOutlineView` (macos-rows.md F2I-3.1 to
    /// F2I-3.4, MAC-48.1).
    Ns,
}

impl Rule {
    /// The rule of a list or a table.
    pub(crate) fn of_list(interaction: Option<ListInteraction>) -> Option<Self> {
        match interaction? {
            ListInteraction::GtkListBox => Some(Self::GtkList),
            ListInteraction::NsTableView => Some(Self::Ns),
            _ => None,
        }
    }

    /// The rule of a side bar.
    pub(crate) fn of_side_bar(interaction: Option<SidebarInteraction>) -> Option<Self> {
        match interaction? {
            SidebarInteraction::GtkListBox => Some(Self::GtkSideBar),
            SidebarInteraction::NsOutlineView => Some(Self::Ns),
            _ => None,
        }
    }

    /// Whether the release of a press on a row chooses it, the press not
    /// (GN-29).
    pub(crate) fn chooses_at_release(self) -> bool {
        matches!(self, Self::GtkList | Self::GtkSideBar)
    }

    /// Whether a row shown in part is shown whole as it is chosen by the
    /// pointer (GN-83.22); AppKit's waits (MAC-48.1:
    /// [`super::RowsLook::reveal_wait`]).
    pub(crate) fn reveals_at_once(self) -> bool {
        self.chooses_at_release()
    }

    /// Whether a part-shown row pressed waits before it is shown whole.
    pub(crate) fn waits(self) -> bool {
        self == Self::Ns
    }

    /// The modifiers a press on one of several rows is read with: AppKit's
    /// Shift the range and Command the row added (F2I-3.4), Command being
    /// the key `iced` names so, Control off macOS; GTK's are not read.
    pub(crate) fn press_modifiers(self, held: Modifiers) -> Modifiers {
        let mut read = Modifiers::empty();
        if self == Self::Ns {
            read.set(Modifiers::SHIFT, held.shift());
            read.set(Modifiers::CTRL, held.command());
        }
        read
    }

    /// The focus the view's [`Current`] is told: AppKit's gives no row by
    /// itself.
    fn focus(self, focus: &Focus) -> Focus {
        match self {
            Self::GtkList | Self::GtkSideBar => *focus,
            Self::Ns => Focus::default(),
        }
    }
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

    /// The current row of a view of `rows` under `rule`, the one at
    /// `selected` chosen: none where AppKit's view has none chosen, and the
    /// first row not disabled where GTK's holds the focus with none.
    pub(crate) fn row(
        &self,
        rule: Rule,
        current: &Current,
        (selected, rows): (Option<usize>, RowSet<'_>),
        focus: &Focus,
    ) -> Option<usize> {
        self.newly(selected, rows)
            .or_else(|| current.row(None, rows, &rule.focus(focus)))
    }

    /// Takes in an event's outcome as [`Current::follow`] does. A removed
    /// current row chooses none in its place, which no source reads.
    pub(crate) fn follow(
        &mut self,
        rule: Rule,
        current: &mut Current,
        (selected, rows): (Option<usize>, RowSet<'_>),
        focus: &Focus,
        event: (bool, bool),
    ) {
        let newly = self.newly(selected, rows);
        current.follow(None, rows, &rule.focus(focus), event);
        if let Some(row) = newly {
            current.set(row);
        }
        self.chosen = named(selected, rows);
        let _ = current.take_removed();
        let _ = current.take_chosen();
        if !focus.field {
            self.typed.clear();
        }
    }

    /// Forgets the letters typed, as a press does.
    pub(crate) fn pressed(&mut self) {
        self.typed.clear();
    }

    /// What `event` does in a view under `rule` whose current row is
    /// `from`, among the rows at `rows` in a view `page` high, those
    /// `disabled` passed over; `labels` the rows' texts ([`labels`]). No
    /// move wraps round (not read: as KDE's views, the plain case).
    pub(crate) fn act(
        &mut self,
        rule: Rule,
        event: &Event,
        from: Option<usize>,
        (rows, page): (&[Rectangle], Option<f32>),
        (disabled, labels): (&[bool], &[String]),
    ) -> Act {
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
        let plain = modifiers.is_empty();
        let control = *modifiers == Modifiers::CTRL;
        let gtk = rule != Rule::Ns;
        let moved = |alone: bool| {
            let moved = key_move(
                (named, false),
                Keys::List,
                from,
                (rows, page, 0.0),
                disabled,
                false,
            );
            match moved {
                Move::Pass => Act::PassOn,
                Move::Stay => Act::Stay,
                Move::To(row) if alone => Act::Focus(row),
                Move::To(row) => Act::To(row),
            }
        };
        let select = || {
            from.filter(|row| !is_disabled(disabled, *row))
                .map_or(Act::PassOn, Act::Select)
        };
        let act = match named {
            Named::ArrowDown | Named::ArrowUp if plain => moved(false),
            Named::ArrowDown | Named::ArrowUp if gtk && *modifiers == Modifiers::SHIFT => {
                moved(false)
            }
            Named::ArrowDown | Named::ArrowUp if gtk && control => moved(true),
            Named::Home | Named::End | Named::PageUp | Named::PageDown if gtk && plain => {
                moved(false)
            }
            Named::End if plain => rows.len().checked_sub(1).map_or(Act::PassOn, Act::Show),
            Named::Space if gtk && plain => select(),
            Named::Space if rule == Rule::GtkSideBar && control => select(),
            Named::Enter if rule == Rule::GtkSideBar && plain => select(),
            _ => Act::PassOn,
        };
        if act != Act::PassOn {
            self.typed.clear();
        }
        act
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
