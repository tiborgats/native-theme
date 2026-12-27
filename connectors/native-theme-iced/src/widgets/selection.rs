//! What a [`super::List`] or a [`super::Table`] selects beside the one
//! chosen row it is built with: several rows, as Qt's item views select
//! them under `ExtendedSelection` (kde-more.md K281, K1172, K1173; probe
//! Q63, KQ-63.3), a table's columns, one at most or several (K1182, K1183;
//! probe Q65, KQ-65.1, KQ-65.2), or nothing (K1184, KQ-65.3); and what the
//! view keeps beside the items the application holds, the anchor a Shift
//! range runs from and the items such a range keeps.

use std::collections::BTreeSet;
use std::rc::Rc;

use iced_core::{Event, keyboard, mouse};

use super::rows::is_disabled;

/// The items the application holds selected, rows or columns, and the
/// message that hands it the items selected after a press or a key, in
/// order.
pub(crate) struct Selection<'a, Message> {
    pub(crate) items: BTreeSet<usize>,
    pub(crate) on_change: Rc<dyn Fn(Vec<usize>) -> Message + 'a>,
}

impl<Message> Clone for Selection<'_, Message> {
    fn clone(&self) -> Self {
        Self {
            items: self.items.clone(),
            on_change: Rc::clone(&self.on_change),
        }
    }
}

impl<'a, Message> Selection<'a, Message> {
    /// The selection of `items`, `on_change` making the message that hands
    /// over the items selected after a press or a key.
    pub(crate) fn new(
        items: impl IntoIterator<Item = usize>,
        on_change: impl Fn(Vec<usize>) -> Message + 'a,
    ) -> Self {
        Self {
            items: items.into_iter().collect(),
            on_change: Rc::new(on_change),
        }
    }

    /// The message handing `items` over, where they differ from the items
    /// held.
    pub(crate) fn changed(&self, items: &BTreeSet<usize>) -> Option<Message> {
        (*items != self.items).then(|| (self.on_change)(items.iter().copied().collect()))
    }
}

/// What a view selects.
pub(crate) enum Mode<'a, Message> {
    /// The one chosen row the view is built with.
    One,
    /// Several rows.
    Rows(Selection<'a, Message>),
    /// A table's columns, at most one where `single`.
    Columns(Selection<'a, Message>, bool),
    /// Nothing: no row or column is ever selected or drawn so.
    Nothing,
}

impl<Message> Clone for Mode<'_, Message> {
    fn clone(&self) -> Self {
        match self {
            Self::One => Self::One,
            Self::Rows(selection) => Self::Rows(selection.clone()),
            Self::Columns(selection, single) => Self::Columns(selection.clone(), *single),
            Self::Nothing => Self::Nothing,
        }
    }
}

impl<Message> Mode<'_, Message> {
    /// Whether the view selects its one chosen row.
    pub(crate) fn is_one(&self) -> bool {
        matches!(self, Self::One)
    }

    /// Whether the cell at row `row` and column `column` is selected, the
    /// one chosen row being `one`; a disabled row's never is (K281).
    pub(crate) fn selects(&self, one: Option<usize>, (row, column): (usize, usize)) -> bool {
        match self {
            Self::One => one == Some(row),
            Self::Rows(selection) => selection.items.contains(&row),
            Self::Columns(selection, _) => selection.items.contains(&column),
            Self::Nothing => false,
        }
    }

    /// Whether the view selects several items, rows or columns, every one
    /// of which Ctrl+A selects.
    pub(crate) fn extended(&self) -> bool {
        matches!(self, Self::Rows(_) | Self::Columns(_, false))
    }
}

/// How a press or a key changes the selection, the item it reaches (the
/// row, or a table's column) made current.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    /// The item reached selected alone, the anchor there: a plain press or
    /// a plain moving key (KQ-63.3: a plain move then selects its row
    /// alone; K281: plain Down selects row 6 alone).
    Alone,
    /// The range from the anchor to the item reached, with the items a
    /// Control press or Ctrl+Space left selected: Shift with a moving key
    /// or a press (KQ-63.3).
    Extend,
    /// The item reached's selection turned over, the anchor there, the
    /// items selected then kept beside a later range: Control with a press,
    /// or Ctrl+Space (K281: Ctrl+click adds a row, Ctrl+Space selects the
    /// current row besides; KQ-63.3: after a Ctrl+click on row 8 the
    /// earlier row is kept beside the range from 8, Ctrl+Space deselects
    /// row 9 and makes it the anchor).
    Toggle,
    /// The selection kept, the anchor at the item reached, no item kept
    /// beside a later range: Control with a moving key, Control and Shift
    /// with Home or End (K281: Ctrl+Down moves the current row alone;
    /// KQ-63.3: after Ctrl+Down twice Shift+Down selects from the current
    /// row alone; Ctrl+Shift+Home and Ctrl+Shift+End do not extend).
    Move,
    /// The selection kept: a right press on a selected row (K1224).
    Keep,
    /// The item reached added to the selection: Space (K281: Space keeps a
    /// row selected; on an unselected current row not measured).
    Add,
    /// Every item not disabled selected, the anchor kept, no item kept
    /// beside a later range: Ctrl+A (KQ-63.3: Shift+Down after Ctrl+A
    /// selects the anchor's range alone).
    All,
    /// A view selecting one item at most: the item reached selected alone,
    /// and with Control (`true`) where it is the one selected, its
    /// selection turned off (K277 (M1); KQ-65.1: Ctrl+Home inside the
    /// selected column deselects it, to another column selects that alone).
    One(bool),
}

/// What a view keeps of its selection between events: the anchor a Shift
/// range runs from, and the items a range keeps beside it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Anchor {
    at: Option<usize>,
    kept: BTreeSet<usize>,
}

impl Anchor {
    /// The items selected after `change` from the items `now` selected, the
    /// key or the press moving the current item from `from` to `to`, among
    /// `count` items of which those `disabled` are never selected (K281:
    /// row 5 disabled is never among the selected rows). A range with no
    /// anchor yet runs from `from`, else from `to`.
    pub(crate) fn apply(
        &mut self,
        change: Change,
        (from, to): (Option<usize>, usize),
        now: &BTreeSet<usize>,
        count: usize,
        disabled: &[bool],
    ) -> BTreeSet<usize> {
        let enabled = |item: &usize| *item < count && !is_disabled(disabled, *item);
        match change {
            Change::Alone => {
                self.at = Some(to);
                self.kept.clear();
                std::iter::once(to).filter(enabled).collect()
            }
            Change::Extend => {
                let anchor = *self.at.get_or_insert(from.unwrap_or(to));
                let range = anchor.min(to)..=anchor.max(to);
                self.kept
                    .iter()
                    .copied()
                    .chain(range)
                    .filter(enabled)
                    .collect()
            }
            Change::Toggle => {
                let mut items: BTreeSet<usize> = now.iter().copied().filter(enabled).collect();
                if !items.remove(&to) && enabled(&to) {
                    items.insert(to);
                }
                self.at = Some(to);
                self.kept.clone_from(&items);
                items
            }
            Change::Move => {
                self.at = Some(to);
                self.kept.clear();
                now.clone()
            }
            Change::Keep => now.clone(),
            Change::Add => now.iter().copied().chain([to]).filter(enabled).collect(),
            Change::All => {
                self.kept.clear();
                (0..count).filter(enabled).collect()
            }
            Change::One(control) => {
                self.at = Some(to);
                self.kept.clear();
                if !now.contains(&to) {
                    std::iter::once(to).filter(enabled).collect()
                } else if control {
                    BTreeSet::new()
                } else {
                    now.clone()
                }
            }
        }
    }
}

/// The modifiers of a key press: none for other events.
pub(crate) fn key_modifiers(event: &Event) -> keyboard::Modifiers {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed { modifiers, .. }) => *modifiers,
        _ => keyboard::Modifiers::default(),
    }
}

/// How a moving key held with `modifiers` changes a selection of several
/// items ([`Change`]): Control, with Shift or not, moves alone; Shift
/// extends; neither selects the item reached alone. Where `single`, the
/// view selecting one item at most, [`Change::One`].
pub(crate) fn key_change(modifiers: keyboard::Modifiers, single: bool) -> Change {
    if single {
        Change::One(modifiers.control())
    } else if modifiers.control() {
        Change::Move
    } else if modifiers.shift() {
        Change::Extend
    } else {
        Change::Alone
    }
}

/// How a press of `event`'s button on an item, `selected` or not, with
/// `modifiers` held changes a selection of several items: in a list
/// (`list`) a press of the right button keeps a selection it lands in and
/// else selects its item alone, Shift or Control not counted (K1224, which
/// core's `ListInteraction::QtItemView` states for lists and trees alone;
/// with Shift or Control not measured); else, a table's right button as the
/// left (K293, K300), Shift extends, Control turns the item over, a plain
/// press selects it alone (KQ-63.3, K281), the middle button as the left
/// (not measured). Where `single`, the view selecting one item at most,
/// [`Change::One`], with Control for the left and the middle button.
pub(crate) fn press_change(
    event: &Event,
    modifiers: keyboard::Modifiers,
    selected: bool,
    (single, list): (bool, bool),
) -> Change {
    let right = list
        && matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
        );
    if single {
        Change::One(!right && modifiers.control())
    } else if right {
        if selected {
            Change::Keep
        } else {
            Change::Alone
        }
    } else if modifiers.shift() {
        Change::Extend
    } else if modifiers.control() {
        Change::Toggle
    } else {
        Change::Alone
    }
}

/// Whether `event` is Ctrl+A, which selects every item (KQ-63.3).
pub(crate) fn is_select_all(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Character(letter),
            modifiers,
            ..
        }) if letter.as_str().eq_ignore_ascii_case("a") && *modifiers == keyboard::Modifiers::CTRL
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(items: &[usize]) -> BTreeSet<usize> {
        items.iter().copied().collect()
    }

    /// KQ-63.3: Shift+Down and Shift+Up from the clicked row 5 extend and
    /// shrink: 5-6, 5-7, 5-6, 5, 4-5, 3-5.
    #[test]
    fn shift_moves_extend_and_shrink_from_the_anchor() {
        let mut anchor = Anchor::default();
        let mut now = anchor.apply(Change::Alone, (None, 5), &set(&[]), 40, &[]);
        assert_eq!(now, set(&[5]));
        let mut at = 5;
        for (to, want) in [
            (6, set(&[5, 6])),
            (7, set(&[5, 6, 7])),
            (6, set(&[5, 6])),
            (5, set(&[5])),
            (4, set(&[4, 5])),
            (3, set(&[3, 4, 5])),
        ] {
            now = anchor.apply(Change::Extend, (Some(at), to), &now, 40, &[]);
            assert_eq!(now, want, "to {to}");
            at = to;
        }
    }

    /// KQ-63.3: after a Ctrl+click on row 8 (rows 5 and 8 selected) Shift
    /// keeps row 5 beside the range from 8: Down 5, 8-9; Up 5, 8; 5, 7-8;
    /// 5-8; 5-8.
    #[test]
    fn a_control_press_keeps_its_rows_beside_a_later_range() {
        let mut anchor = Anchor::default();
        let now = anchor.apply(Change::Alone, (None, 5), &set(&[]), 40, &[]);
        let mut now = anchor.apply(Change::Toggle, (Some(5), 8), &now, 40, &[]);
        assert_eq!(now, set(&[5, 8]));
        let mut at = 8;
        for (to, want) in [
            (9, set(&[5, 8, 9])),
            (8, set(&[5, 8])),
            (7, set(&[5, 7, 8])),
            (6, set(&[5, 6, 7, 8])),
            (5, set(&[5, 6, 7, 8])),
        ] {
            now = anchor.apply(Change::Extend, (Some(at), to), &now, 40, &[]);
            assert_eq!(now, want, "to {to}");
            at = to;
        }
    }

    /// KQ-63.3: rows 5-6 selected, Ctrl+Down twice (current 8, the
    /// selection kept), Shift+Down gives 8-9 alone; Ctrl+Space deselects 9;
    /// Shift+Up gives 8-9, the anchor 9.
    #[test]
    fn control_moves_drop_the_earlier_rows_from_a_later_range() {
        let mut anchor = Anchor::default();
        let now = anchor.apply(Change::Alone, (None, 5), &set(&[]), 40, &[]);
        let now = anchor.apply(Change::Extend, (Some(5), 6), &now, 40, &[]);
        let now = anchor.apply(Change::Move, (Some(6), 7), &now, 40, &[]);
        let now = anchor.apply(Change::Move, (Some(7), 8), &now, 40, &[]);
        assert_eq!(now, set(&[5, 6]));
        let now = anchor.apply(Change::Extend, (Some(8), 9), &now, 40, &[]);
        assert_eq!(now, set(&[8, 9]));
        let now = anchor.apply(Change::Toggle, (Some(9), 9), &now, 40, &[]);
        assert_eq!(now, set(&[8]));
        let now = anchor.apply(Change::Extend, (Some(9), 8), &now, 40, &[]);
        assert_eq!(now, set(&[8, 9]));
    }

    /// KQ-63.3: Ctrl+A selects every row, the anchor kept; Shift+Down then
    /// selects the anchor's range alone (6-7). K281: a disabled row is never
    /// selected, by a range or by Ctrl+A.
    #[test]
    fn control_a_selects_all_and_a_range_then_runs_from_the_anchor() {
        let mut anchor = Anchor::default();
        let now = anchor.apply(Change::Alone, (None, 6), &set(&[]), 10, &[]);
        let now = anchor.apply(Change::All, (Some(6), 6), &now, 10, &[]);
        assert_eq!(now, (0..10).collect());
        let now = anchor.apply(Change::Extend, (Some(6), 7), &now, 10, &[]);
        assert_eq!(now, set(&[6, 7]));
        let disabled = [false, false, false, false, false, true];
        let mut anchor = Anchor::default();
        let now = anchor.apply(Change::Alone, (None, 4), &set(&[]), 10, &disabled);
        let now = anchor.apply(Change::Extend, (Some(4), 7), &now, 10, &disabled);
        assert_eq!(now, set(&[4, 6, 7]));
        let now = anchor.apply(Change::All, (Some(7), 7), &now, 10, &disabled);
        assert!(!now.contains(&5));
    }

    /// K277 (M1), KQ-65.1: one item at most: a move selects the item it
    /// reaches alone; with Control inside the selected item it deselects
    /// it, to another it selects that alone; without Control on the
    /// selected item nothing changes.
    #[test]
    fn one_at_most_moves_select_alone_and_control_inside_deselects() {
        let mut anchor = Anchor::default();
        let now = anchor.apply(Change::One(false), (None, 1), &set(&[]), 3, &[]);
        assert_eq!(now, set(&[1]));
        assert_eq!(
            anchor.apply(Change::One(false), (Some(1), 1), &now, 3, &[]),
            now
        );
        assert_eq!(
            anchor.apply(Change::One(true), (Some(1), 0), &now, 3, &[]),
            set(&[0])
        );
        assert!(
            anchor
                .apply(Change::One(true), (Some(1), 1), &now, 3, &[])
                .is_empty()
        );
    }
}
