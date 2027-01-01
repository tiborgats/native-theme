//! What a [`super::List`] or a [`super::Table`] selects beside the one
//! chosen row it is built with: several rows, as Qt's item views select
//! them under `ExtendedSelection` (kde-more.md K281, K1172, K1173; probe
//! Q63), a table's columns, one at most or several (K1182, K1183;
//! probe Q65), or nothing (K1184); and what the
//! view keeps beside the items the application holds, the anchor a Shift
//! range runs from and the items such a range keeps.

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use iced_core::{Event, keyboard, mouse};

use super::rows::{RowSet, is_disabled};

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

    /// The first row selected of `rows`, none of them disabled.
    pub(crate) fn first(&self, rows: RowSet<'_>) -> Option<usize> {
        (self.items.iter().copied()).find(|row| rows.enabled(*row))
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

    /// Whether a press on the cell at `pressed`, a row and a column, selects
    /// the one at `cell` with it.
    pub(crate) fn joins(&self, pressed: (usize, usize), cell: (usize, usize)) -> bool {
        match self {
            Self::One | Self::Rows(_) => pressed.0 == cell.0,
            Self::Columns(..) => pressed.1 == cell.1,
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
    /// a plain moving key (K1173: a plain move then selects its row
    /// alone; K281: plain Down selects row 6 alone).
    Alone,
    /// The range from the anchor to the item reached, with the items a
    /// Control press or Ctrl+Space left selected: Shift with a moving key
    /// or a press (K1173).
    Extend,
    /// The item reached's selection turned over, the anchor there, the
    /// other items selected then kept beside a later range: Control with a
    /// press, or Ctrl+Space (K281: Ctrl+click adds a row, Ctrl+Space selects
    /// the current row besides; K1173: after a Ctrl+click on row 8 the
    /// earlier row is kept beside the range from 8, Ctrl+Space deselects
    /// row 9 and makes it the anchor; K1273: Ctrl+Space turns the current
    /// item alone over, the others kept; K1275: rows 3 and 5 by a click
    /// and a Ctrl+click, Ctrl+Shift+Home, then a Shift+click on row 2
    /// selects rows 0-3, row 5 dropped).
    Toggle,
    /// The selection and the items kept beside a later range kept, the
    /// anchor at the item reached: Control with a moving key, Control and
    /// Shift with Home or End, a plain right press on a selected item
    /// (K281: Ctrl+Down moves the current row alone; K1173: after
    /// Ctrl+Down twice Shift+Down selects from the current row alone;
    /// K1275: Ctrl+Shift+Home and Ctrl+Shift+End act as Ctrl+Home and
    /// Ctrl+End, the anchor at the new current row; K1268: Ctrl+Up,
    /// Ctrl+Down, Ctrl+Page Up and Ctrl+Page Down; K1274: Ctrl+Tab and
    /// Ctrl+Shift+Tab; K1224, K1270, K1276: a right press keeps a
    /// selection it lands in, list and table, rows and columns; K1267:
    /// the row it pressed is the anchor, a Shift range then running from
    /// it; K446, K474, K1261: a plain left or middle press on a selected
    /// item keeps the selection until its release, [`leaves_to_release`]).
    /// The items an earlier Control press left beside a later range stay
    /// so, not replaced by the range: K1267's ranges read the same
    /// either way, so whether a range after a right press keeps an item a
    /// Control press left outside it is not measured.
    Move,
    /// The selection and the anchor kept, the current item moved: a right
    /// press with Shift or Control (K1263: the selection exactly as it
    /// was, on an unselected, a selected or the current row; the anchor
    /// after it not measured).
    Keep,
    /// The item reached added to the selection, kept where it is selected:
    /// Space (K281; K1260: Space on an unselected current row adds it, a
    /// second keeps it; K1258: a column-selecting table's Space adds the
    /// current column). The anchor and the items kept beside a later range
    /// stay as they were, so a Shift range after it runs from the earlier
    /// anchor and leaves the added item out: not measured.
    Add,
    /// Every item not disabled selected, the anchor kept, no item kept
    /// beside a later range: Ctrl+A (K1173: Shift+Down after Ctrl+A
    /// selects the anchor's range alone; K1269: with no item current
    /// none becomes current).
    All,
    /// A view selecting one item at most: the item reached selected alone,
    /// and with Control (`true`) where it is selected, its selection turned
    /// off, the others an application named kept, by a press or a key other
    /// than Space not measured (K277 (M1); K1182:
    /// Ctrl+Home inside the selected column deselects it, to another column
    /// selects that alone; K1273: columns 0 and 2 selected by code, 2
    /// current, Space selects column 2 alone, Ctrl+Space leaves column 0).
    One(bool),
    /// The range from the anchor to the item reached, the rest cleared, or
    /// kept where `true`: WinUI's Shift, with Control too, in a view that
    /// selects as its mode Extended does (windows.md E43), and GTK's in a
    /// view of several rows (gnome-rows.md GN-89.3, GN-89.8).
    Range(bool),
    /// Every item not disabled selected, none where every one is already,
    /// the anchor kept: WinUI's Ctrl+A (E43).
    AllOrNone,
    /// No item selected, the anchor kept: GTK's Ctrl+Shift+A (gnome-rows.md
    /// GN-89.6).
    Nothing,
}

/// What a view keeps of its selection between events: the anchor a Shift
/// range runs from, the items a range keeps beside it, and the items the
/// application held selected when last seen, each an item, found again by
/// its key where the items change ([`Self::follow`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Anchor {
    at: Option<usize>,
    kept: BTreeSet<usize>,
    /// The items the application held selected at the last [`Self::hold`],
    /// as it numbered them then.
    held: BTreeSet<usize>,
    /// The items `held` names, found again by their keys where the items
    /// changed since ([`Self::follow`]).
    followed: BTreeSet<usize>,
    /// The followed items a removal hands over, not yet handed
    /// ([`Self::removed`]).
    handed: Option<BTreeSet<usize>>,
    /// The items' keys the last [`Self::follow`] saw, where it saw keys.
    keys: Option<Vec<u64>>,
}

impl Anchor {
    /// The anchor, the kept items and the items held after the items
    /// changed to those with `keys`: each found again by its key, as the
    /// current row is ([`super::rows::Current::follow`]), through a sort, an
    /// insert or a removal, since the anchor is the item pressed or reached
    /// (K1173: "the clicked row"); one whose item is gone is dropped, the
    /// anchor then none, a later range running from the current item (not
    /// measured). Without keys each keeps its number.
    pub(crate) fn follow(&mut self, keys: Option<&[u64]>) {
        if let (Some(old), Some(new)) = (self.keys.as_deref(), keys)
            && old != new
        {
            let places: HashMap<u64, usize> =
                new.iter().enumerate().map(|(i, key)| (*key, i)).collect();
            let place = |item: usize| old.get(item).and_then(|key| places.get(key)).copied();
            self.at = self.at.and_then(place);
            self.kept = self.kept.iter().copied().filter_map(place).collect();
            self.followed = self.followed.iter().copied().filter_map(place).collect();
        }
        if self.keys.as_deref() != keys {
            self.keys = keys.map(<[u64]>::to_vec);
        }
    }

    /// The items the application holds selected now, `items`, kept for a
    /// later [`Self::removed`].
    pub(crate) fn hold(&mut self, items: &BTreeSet<usize>) {
        self.held.clone_from(items);
        self.followed.clone_from(items);
    }

    /// The current item removed, the application holding `items` selected
    /// now: where these are the items it held at the last [`Self::hold`],
    /// as it numbered them then, the items they name, found again by their
    /// keys, one whose item is gone dropped ([`Self::follow`]), are handed
    /// over where they differ (K1262: `selectionChanged` fires), by the
    /// press or the key this event brings, which acts on them
    /// ([`Self::items`], [`Self::take_handed`]), else by themselves. An
    /// application that changed its selection itself, in the update that
    /// removed the item, keeps its own: in KDE's Qt the removal's
    /// `selectionChanged` comes before the application's change.
    pub(crate) fn removed(&mut self, items: &BTreeSet<usize>) {
        self.handed =
            (*items == self.held && self.followed != *items).then(|| self.followed.clone());
    }

    /// The items a press or a key acts on, the application holding `items`
    /// selected: the items a removal hands over where not yet handed
    /// ([`Self::removed`]), else `items`.
    pub(crate) fn items<'s>(&'s self, items: &'s BTreeSet<usize>) -> &'s BTreeSet<usize> {
        self.handed.as_ref().unwrap_or(items)
    }

    /// The items a removal hands over, not yet handed ([`Self::removed`]):
    /// once.
    pub(crate) fn take_handed(&mut self) -> Option<BTreeSet<usize>> {
        self.handed.take()
    }

    /// The items selected after `change` from the items `now` selected, the
    /// key or the press moving the current item from `from` to `to`, among
    /// `count` items of which those `disabled` are never selected (K281:
    /// row 5 disabled is never among the selected rows). A range with no
    /// anchor yet runs from `from`, the current item, which a view gives as
    /// the row at its top where none is current (K1266: after a Tab in,
    /// Shift+Down 0-1; row 3 current by code, a Shift+click on 6 3-6; none
    /// current, a Shift+click on row 6 0-6), else from `to`; WinUI's
    /// [`Change::Range`] from the first selected one (E117). The items
    /// kept beside a range are only those `now` still holds: the
    /// application's own change of the selection, a clear in code, drops
    /// the others; the anchor it keeps, a later Shift range running from
    /// it (not measured).
    pub(crate) fn apply(
        &mut self,
        change: Change,
        (from, to): (Option<usize>, usize),
        now: &BTreeSet<usize>,
        count: usize,
        disabled: &[bool],
    ) -> BTreeSet<usize> {
        self.kept.retain(|item| now.contains(item));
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
                self.kept = items.iter().copied().filter(|item| *item != to).collect();
                items
            }
            Change::Move => {
                self.at = Some(to);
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
                if control && now.contains(&to) {
                    now.iter().copied().filter(|item| *item != to).collect()
                } else {
                    std::iter::once(to).filter(enabled).collect()
                }
            }
            Change::Range(keep) => {
                // With no anchor yet the first selected item is it, else the
                // first of all (windows.md E117; GTK's is not read).
                let anchor =
                    *(self.at).get_or_insert_with(|| now.first().copied().unwrap_or_default());
                self.kept.clear();
                let rest = now.iter().copied().filter(|_| keep);
                (anchor.min(to)..=anchor.max(to))
                    .chain(rest)
                    .filter(enabled)
                    .collect()
            }
            Change::Nothing => {
                self.kept.clear();
                BTreeSet::new()
            }
            Change::AllOrNone => {
                self.kept.clear();
                let all: BTreeSet<usize> = (0..count).filter(enabled).collect();
                if all.is_subset(now) {
                    BTreeSet::new()
                } else {
                    all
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
/// items ([`Change`]): Control, with Shift or not, moves alone (K281,
/// K1173: Ctrl+Down; Ctrl+Shift+Home and Ctrl+Shift+End; K1268:
/// Control with Up, Down and the page keys; K1258: with the arrows in a
/// table selecting columns; Control and Shift together with Up, Down and
/// the page keys not measured); Shift extends (K1173, K1268, K1258);
/// neither selects the item reached alone. Where `single`, the view
/// selecting one item at most, [`Change::One`].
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
/// `modifiers` held changes a selection of several items, in a list and a
/// table alike: a press of the right button with Shift or Control moves
/// the current item alone (K1263), a plain one keeps a selection it
/// lands in, the anchor there (K1224, K1270, K1267), and
/// else selects its item alone; the left and the middle button (K1261:
/// the middle as a plain left press) extend with Shift, turn the item over
/// with Control and else select it alone (K1173, K281; K473, K474: at
/// the press), the middle button with Shift or Control as the left one
/// (not measured: K1261 did not run it); a table's columns alike
/// (K1276). A plain press on a selected item that [`leaves_to_release`]
/// is the view's to take as [`Change::Move`] instead. Where `single`, the
/// view selecting one item at most, [`Change::One`], with Control for the
/// left and the middle button, and every right press, with Shift or
/// Control too, selecting its item alone (K1276; a left press with Shift
/// not measured).
pub(crate) fn press_change(
    event: &Event,
    modifiers: keyboard::Modifiers,
    selected: bool,
    single: bool,
) -> Change {
    let right = matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
    );
    if single {
        Change::One(!right && modifiers.control())
    } else if right {
        if modifiers.shift() || modifiers.control() {
            Change::Keep
        } else if selected {
            Change::Move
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

/// Whether a press of `event`'s button on an item, `selected` or not, with
/// `modifiers` held leaves the change of a selection of several items to
/// its release: a plain press of the left or the middle button, or a
/// finger as the left button (not measured), on a selected item keeps the
/// selection, the item made current and the anchor there
/// ([`Change::Move`]), and its release on that item selects it alone
/// ([`Change::Alone`]) (K446, K474: a left press on row 3 or 4 of rows 2 to
/// 5 keeps them, held 1 s too, and the release selects the row alone;
/// K1261: a middle press on row 3 of rows 3 and 5, or 3 to 5,
/// alike). Not measured: a release elsewhere, or after a key during the
/// hold, which changes nothing here, nor does a finger lost, a cancelled
/// touch; the items changing during the hold, the press then following its
/// item by the key the application gave it. Never where `single`, the view
/// selecting one item at most.
pub(crate) fn leaves_to_release(
    event: &Event,
    modifiers: keyboard::Modifiers,
    selected: bool,
    single: bool,
) -> bool {
    let right = matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
    );
    selected && !single && !right && !modifiers.shift() && !modifiers.control()
}

/// Whether `event` is Ctrl+A, which selects every item (K1173): the key
/// read as its Latin letter, on a layout of another script the key at A's
/// place, as iced's own text widgets read Ctrl+C (iced_widget 0.14.2
/// `text_input.rs`, `Key::to_latin`): the toolkit's reading, as what KDE's
/// Qt does on such a layout is not measured (K1271: no Russian key map
/// could be set; a Cyrillic key with no Latin symbol selects nothing).
pub(crate) fn is_select_all(event: &Event) -> bool {
    is_a_with(event, keyboard::Modifiers::CTRL)
}

/// Whether `event` is Ctrl+Shift+A, which in GTK's views selects nothing
/// (gnome-rows.md GN-89.6), the letter read as [`is_select_all`] reads it.
pub(crate) fn is_select_none(event: &Event) -> bool {
    is_a_with(
        event,
        keyboard::Modifiers::CTRL | keyboard::Modifiers::SHIFT,
    )
}

/// Whether `event` is the press of the key A with `held`, and no other
/// modifier.
fn is_a_with(event: &Event, held: keyboard::Modifiers) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            ..
        }) if key
            .to_latin(*physical_key)
            .is_some_and(|letter| letter.eq_ignore_ascii_case(&'a'))
            && *modifiers == held
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(items: &[usize]) -> BTreeSet<usize> {
        items.iter().copied().collect()
    }

    /// K1173: Shift+Down and Shift+Up from the clicked row 5 extend and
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

    /// E117: WinUI's range with no anchor yet runs from the first selected
    /// row, the later ones from there too, and from the first row of all
    /// where none is selected; from the current row, as Qt's runs, it would
    /// be 6-7 and 7.
    #[test]
    fn winuis_range_without_an_anchor_runs_from_the_first_selected_row() {
        let mut anchor = Anchor::default();
        let now = anchor.apply(Change::Range(false), (Some(6), 7), &set(&[4, 9]), 40, &[]);
        assert_eq!(now, set(&[4, 5, 6, 7]));
        let now = anchor.apply(Change::Range(false), (Some(7), 2), &now, 40, &[]);
        assert_eq!(now, set(&[2, 3, 4]));
        let mut anchor = Anchor::default();
        let now = anchor.apply(Change::Range(false), (Some(7), 2), &set(&[]), 40, &[]);
        assert_eq!(now, set(&[0, 1, 2]));
    }

    /// K1173: after a Ctrl+click on row 8 (rows 5 and 8 selected) Shift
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

    /// K1173: rows 5-6 selected, Ctrl+Down twice (current 8, the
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

    /// K1275: rows 3 and 5 by a click and a Ctrl+click; Ctrl+Shift+Home
    /// (row 0 current, the selection kept), then a Shift+click on row 2
    /// selects rows 0-3, row 5 dropped; Ctrl+Shift+End instead, then a
    /// Shift+click on row 8, rows 3 and 8-11.
    #[test]
    fn a_control_move_keeps_the_rows_before_the_control_press() {
        for (end, click, want) in [(0, 2, set(&[0, 1, 2, 3])), (11, 8, set(&[3, 8, 9, 10, 11]))] {
            let mut anchor = Anchor::default();
            let now = anchor.apply(Change::Alone, (None, 3), &set(&[]), 12, &[]);
            let now = anchor.apply(Change::Toggle, (Some(3), 5), &now, 12, &[]);
            let now = anchor.apply(Change::Move, (Some(5), end), &now, 12, &[]);
            assert_eq!(now, set(&[3, 5]), "to {end}");
            let now = anchor.apply(Change::Extend, (Some(end), click), &now, 12, &[]);
            assert_eq!(now, want, "to {end}, then {click}");
        }
    }

    /// K1273, one column at most, columns 0 and 2 named by the
    /// application, column 2 current: Space selects column 2 alone;
    /// Ctrl+Space leaves column 0, and again selects column 2 alone.
    #[test]
    fn one_at_most_space_selects_the_current_alone_control_space_turns_it_off() {
        let mut anchor = Anchor::default();
        let both = set(&[0, 2]);
        let now = anchor.apply(Change::One(false), (Some(2), 2), &both, 3, &[]);
        assert_eq!(now, set(&[2]), "Space");
        let now = anchor.apply(Change::One(true), (Some(2), 2), &both, 3, &[]);
        assert_eq!(now, set(&[0]), "Ctrl+Space");
        let now = anchor.apply(Change::One(true), (Some(2), 2), &now, 3, &[]);
        assert_eq!(now, set(&[2]), "Ctrl+Space again");
    }

    /// K1173: Ctrl+A selects every row, the anchor kept; Shift+Down then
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

    /// The anchor and the kept items follow their keys: rows 1 and 3 kept,
    /// the anchor 3, the rows reversed, 5-8 and 10 from a range to 5; a
    /// removed item dropped; without keys each keeps its number.
    #[test]
    fn the_anchor_and_the_kept_items_follow_their_keys() {
        let keys: Vec<u64> = (0..12).collect();
        let reversed: Vec<u64> = (0..12).rev().collect();
        let mut anchor = Anchor::default();
        anchor.follow(Some(&keys));
        let now = anchor.apply(Change::Alone, (None, 1), &set(&[]), 12, &[]);
        let now = anchor.apply(Change::Toggle, (Some(1), 3), &now, 12, &[]);
        assert_eq!(now, set(&[1, 3]));
        anchor.follow(Some(&reversed));
        let now = anchor.apply(Change::Extend, (Some(8), 5), &set(&[8, 10]), 12, &[]);
        assert_eq!(now, set(&[5, 6, 7, 8, 10]));
        let without_3: Vec<u64> = reversed.iter().copied().filter(|key| *key != 3).collect();
        anchor.follow(Some(&without_3));
        assert_eq!(anchor.at, None);
        anchor.follow(None);
        let now = anchor.apply(Change::Toggle, (Some(0), 2), &set(&[]), 12, &[]);
        anchor.follow(None);
        assert_eq!(
            anchor.apply(Change::Extend, (Some(2), 4), &now, 12, &[]),
            set(&[2, 3, 4])
        );
    }

    /// Ctrl+A is read at A's place on a layout of another script: the key
    /// 'ф' (a Russian layout) at `KeyA`; 'ф' elsewhere, Ctrl+Shift+A and
    /// a plain A are not.
    #[test]
    fn control_a_is_read_on_a_layout_of_another_script() {
        use keyboard::key::{Code, Physical};
        let press = |letter: &str, physical, modifiers| {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Character(letter.into()),
                modified_key: keyboard::Key::Character(letter.into()),
                physical_key: physical,
                location: keyboard::Location::Standard,
                modifiers,
                text: None,
                repeat: false,
            })
        };
        let ctrl = keyboard::Modifiers::CTRL;
        assert!(is_select_all(&press("a", Physical::Code(Code::KeyA), ctrl)));
        assert!(is_select_all(&press("ф", Physical::Code(Code::KeyA), ctrl)));
        assert!(!is_select_all(&press(
            "ф",
            Physical::Code(Code::KeyS),
            ctrl
        )));
        let shifted = ctrl | keyboard::Modifiers::SHIFT;
        assert!(!is_select_all(&press(
            "a",
            Physical::Code(Code::KeyA),
            shifted
        )));
        let plain = keyboard::Modifiers::empty();
        assert!(!is_select_all(&press(
            "a",
            Physical::Code(Code::KeyA),
            plain
        )));
    }

    /// Items no longer selected, the selection cleared in code, are not
    /// kept beside a later range.
    #[test]
    fn a_range_keeps_no_item_the_selection_dropped() {
        let mut anchor = Anchor::default();
        let now = anchor.apply(Change::Alone, (None, 1), &set(&[]), 12, &[]);
        let _ = anchor.apply(Change::Toggle, (Some(1), 3), &now, 12, &[]);
        let now = anchor.apply(Change::Extend, (Some(3), 5), &set(&[]), 12, &[]);
        assert_eq!(now, set(&[3, 4, 5]));
    }

    /// K277 (M1), K1182: one item at most: a move selects the item it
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
