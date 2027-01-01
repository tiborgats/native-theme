//! A table of rows under GNOME's rules, as a `GtkColumnView` answers its
//! keys and presses (gnome-rows.md GN-89.1 to GN-89.9): the rules of a
//! `GtkListView`, which a list of several rows has ([`view_ask`],
//! [`ItemSelection::picked`]). GTK has no view that selects cells or
//! columns, so a table that does keeps gpui-component's own.

use gpui::{KeyDownEvent, Keystroke, WeakEntity};

use super::super::interaction::Toolkit;
use super::super::item_selection::RowPick;
use super::super::list_keys::{RowAsk, hear_keys, leave, view_ask};
use super::super::list_select::{
    adds_row, keeping_key, losses, press_focuses, releases, stroke_key,
};
use super::*;

/// What GNOME's rules keep of a table's rows between its events.
#[derive(Default)]
pub(super) struct GnomeRows {
    /// Whether they hold, set by the [`super::super::TablePlace`] holding
    /// the table.
    holds: Cell<bool>,
    /// The press whose release selects its row.
    held: Cell<Option<HeldRow>>,
    /// Whether the last key was Tab, and with Shift.
    tabbed: Cell<Option<bool>>,
    /// Whether the table had the focus when it was last drawn, its window
    /// active or not.
    focused: Cell<bool>,
}

/// A press on a row.
#[derive(Clone, Copy)]
struct HeldRow {
    row: usize,
    how: RowPick,
    /// The current row before it.
    from: Option<(usize, usize)>,
    /// Whether it makes a double click.
    double: bool,
}

impl<S: TableSource> TableMirror<S> {
    /// Whether the table answers as GNOME's rows, as its place last set it.
    pub(super) fn gnome(&self) -> bool {
        self.rows.holds.get()
    }

    /// Whether `table` answers as GNOME's rows where the theme states them,
    /// `named` the mode and the unit its source names: whether it selects
    /// rows, by the application's own flags where the source names none.
    pub(in super::super) fn of_rows(
        table: &TableState<Self>,
        named: Option<(SelectionMode, SelectionUnit)>,
    ) -> bool {
        match (named, table.delegate().flags.get()) {
            (Some((_, unit)), _) => unit == SelectionUnit::Rows,
            (None, Some(flags)) => flags.rows && !flags.cells,
            (None, None) => table.row_selectable && !table.cell_selectable,
        }
    }

    /// Sets whether the table answers as GNOME's rows.
    pub(in super::super) fn hold_gnome(&self, holds: bool) {
        self.rows.holds.set(holds);
        if !holds {
            self.rows.held.set(None);
        }
    }

    /// The press `event` on the cell at `row` and `col`, `double` where it
    /// makes a double click: the left button gives the table the focus and
    /// makes the row current at once, its release selecting it; a disabled
    /// row and the other buttons do nothing (GN-89.8 to GN-89.10), a row's
    /// context menu still opening. Always taken.
    pub(super) fn gnome_pressed(
        table: &mut TableState<Self>,
        (row, col): (usize, usize),
        (event, double): (&MouseDownEvent, bool),
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> bool {
        // Content that took the focus, or declined it, keeps it.
        let content = window.default_prevented();
        window.prevent_default();
        let mirror = table.delegate();
        mirror.rows.held.set(None);
        if event.button != MouseButton::Left || mirror.source.row_disabled(row, cx) {
            return true;
        }
        let how = match (event.modifiers.shift, event.modifiers.secondary(cx)) {
            (true, keep) => RowPick::Range { keep },
            (false, true) => RowPick::TurnOver,
            (false, false) => RowPick::Alone,
        };
        let from = mirror.current.get().get();
        mirror.with_current(|current| current.chosen(row, col));
        mirror.rows.held.set(Some(HeldRow {
            row,
            how,
            from,
            double,
        }));
        if !content && press_focuses(cx) {
            table.focus_handle(cx).focus(window, cx);
        }
        if !Toolkit::Gtk.waits(selects_at_press(cx), event.button) {
            Self::gnome_released(table, event.button, cx);
        }
        cx.notify();
        true
    }

    /// A release of `button` in the window: the row pressed is selected
    /// wherever that is (GN-89.9), and a double click's is told.
    fn gnome_released(table: &mut TableState<Self>, button: MouseButton, cx: &mut TableCx<'_, S>) {
        if button != MouseButton::Left {
            return;
        }
        let mirror = table.delegate();
        let Some(held) = mirror.rows.held.take() else {
            return;
        };
        let gone = held.row >= mirror.source.rows_count(cx);
        if gone || mirror.source.row_disabled(held.row, cx) {
            return;
        }
        Self::gnome_picks(table, held.from, held.row, held.how, cx);
        Self::reveal(table, held.row, cx);
        if held.double {
            cx.emit(TableEvent::DoubleClickedRow(held.row));
        }
    }

    /// The rows of `table` changed: a press held no longer knows its row.
    pub(super) fn gnome_rows_changed(&self) {
        self.rows.held.set(None);
    }

    /// `row` selected as `how` says, `from` the current row before, by the
    /// mirror's own selection where it keeps it
    /// ([`ItemSelection::picked`]), else alone by component's, which holds
    /// one.
    fn gnome_picks(
        table: &mut TableState<Self>,
        from: Option<(usize, usize)>,
        row: usize,
        how: RowPick,
        cx: &mut TableCx<'_, S>,
    ) {
        let mirror = table.delegate();
        if mirror.owned.get().is_some() {
            let before = mirror.selection();
            mirror.change_selection(|selection| {
                let disabled = mirror.disabled(cx);
                selection.picked(from, (row, 0), how, &disabled);
            });
            Self::selection_told(table, &before, cx);
        } else if table.selection() != TableSelection::Row(row) {
            table.set_selected_row(row, cx);
        }
        cx.notify();
    }

    /// The current row moved as by `key`, one without Control, and selected
    /// where `how` says how. Whether it moved.
    fn gnome_goes(
        table: &mut TableState<Self>,
        key: CurrentKey,
        how: Option<RowPick>,
        cx: &mut TableCx<'_, S>,
    ) -> bool {
        // A table's Home and End stay in the row, as Qt's.
        let key = match key {
            CurrentKey::Home => CurrentKey::ControlHome,
            CurrentKey::End => CurrentKey::ControlEnd,
            key => key,
        };
        let page = match Self::in_view(table, cx) {
            Some(view) => view.fit,
            None => table.visible_range().rows().len(),
        };
        let mirror = table.delegate();
        let view = CurrentView {
            rows: mirror.source.rows_count(cx),
            columns: mirror.source.columns_count(cx),
            table: true,
            page: page.max(1),
            right_to_left: mirror.rtl,
            selected: false,
            whole_rows: true,
        };
        let from = mirror.current.get().get();
        let source = &mirror.source;
        let act = mirror.with_current(|current| {
            current.key_skipping(key, view, |row| source.row_disabled(row, cx))
        });
        let CurrentAct::Select(row, _) = act else {
            return false;
        };
        if from.is_some_and(|(before, _)| before == row) {
            return false;
        }
        if let Some(how) = how {
            Self::gnome_picks(table, from, row, how, cx);
        }
        Self::reveal(table, row, cx);
        cx.notify();
        true
    }

    /// The key `event` in `table` or in a cell of it: whether the table took
    /// it. Enter tells a double click of the current row, the one way a
    /// table tells that a row is activated, and leaves the selection
    /// (GN-89.5). A repeat of a held key activates and turns over nothing
    /// more.
    fn gnome_typed(
        table: &mut TableState<Self>,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> bool {
        let m = event.keystroke.modifiers;
        let control = m.secondary(cx);
        let name = event.keystroke.key.as_str();
        if m.alt {
            return false;
        }
        let own = table.focus_handle(cx).is_focused(window);
        if name == "tab" {
            let key = if m.shift {
                CurrentKey::Up
            } else {
                CurrentKey::Down
            };
            if !own || control || !Self::gnome_goes(table, key, None, cx) {
                leave(m.shift, window, cx);
            }
            return true;
        }
        if !own {
            return false;
        }
        let mirror = table.delegate();
        let current = mirror
            .current
            .get()
            .get()
            .filter(|&(row, _)| row < mirror.source.rows_count(cx))
            .filter(|&(row, _)| !mirror.source.row_disabled(row, cx));
        match name {
            "a" if control => {
                if m.shift {
                    Self::set_selection(table, ItemSelection::emptied, cx);
                } else {
                    Self::select_all(table, cx);
                }
                return true;
            }
            "enter" if !control && !m.shift => {
                if let Some((row, _)) = current.filter(|_| !event.is_held) {
                    cx.emit(TableEvent::DoubleClickedRow(row));
                }
                return true;
            }
            "left" | "right" if !control && !m.shift => return true,
            _ => {}
        }
        let stroke = keeping_key(event, cx)
            .map(|key| (key, true))
            .or_else(|| stroke_key(event, false, cx));
        let ask = if adds_row(event) {
            Some(RowAsk::Take(RowPick::Add))
        } else {
            stroke.and_then(|(key, shift)| view_ask(key, shift))
        };
        match ask {
            Some(RowAsk::Take(how)) => {
                if let Some((row, _)) = current.filter(|_| !event.is_held) {
                    Self::gnome_picks(table, current, row, how, cx);
                }
                true
            }
            Some(RowAsk::Step(key, how)) => {
                Self::gnome_goes(table, key, Some(how), cx);
                true
            }
            Some(RowAsk::MoveAlone(key)) => {
                Self::gnome_goes(table, key, None, cx);
                true
            }
            _ => false,
        }
    }

    /// The row Tab makes current as it brings the focus into the table,
    /// which is being drawn: the first enabled one whatever is selected,
    /// with Shift the last where the focus was in it before; nothing is
    /// selected by it (GN-89.7). `None` where the focus did not come so.
    pub(super) fn gnome_tabbed_into(&self, window: &Window, cx: &App) -> Option<usize> {
        let focused = self
            .focus
            .as_ref()
            .is_some_and(|focus| focus.contains_focused(window, cx));
        let before = self.rows.focused.replace(focused);
        let came = focused && !before;
        let back = self.rows.tabbed.take().filter(|_| came && self.gnome())?;
        let on = |row: &usize| !self.source.row_disabled(*row, cx);
        let rows = self.source.rows_count(cx);
        let row = if back && self.current.get().get().is_some() {
            (0..rows).rev().find(on)
        } else {
            (0..rows).find(on)
        }?;
        self.with_current(|current| current.chosen(row, 0));
        Some(row)
    }
}

/// The room of a table that answers as GNOME's rows: what its keys and its
/// presses' releases do.
pub(in super::super) struct GnomeRoom {
    id: EntityId,
    typed: Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App) -> bool>,
    heard: Rc<dyn Fn(&Keystroke, &mut App)>,
    released: Rc<dyn Fn(MouseButton, &mut App)>,
    pressed: Rc<dyn Fn(&MouseDownEvent, &mut App)>,
    lost: Rc<dyn Fn(&mut App)>,
}

impl GnomeRoom {
    /// The room of `state`.
    pub(in super::super) fn of<S: TableSource>(state: &Entity<TableState<TableMirror<S>>>) -> Self {
        let table: WeakEntity<TableState<TableMirror<S>>> = state.downgrade();
        let (heard, released, pressed) = (table.clone(), table.clone(), table.clone());
        let lost = table.clone();
        Self {
            id: state.entity_id(),
            typed: Rc::new(move |event, window, cx| {
                table
                    .update(cx, |table, cx| {
                        TableMirror::gnome_typed(table, event, window, cx)
                    })
                    .unwrap_or(false)
            }),
            heard: Rc::new(move |stroke, cx| {
                let m = stroke.modifiers;
                let tab = stroke.key == "tab" && !(m.control || m.alt || m.platform || m.function);
                let _ = heard.update(cx, |table, cx| {
                    table.delegate().rows.tabbed.set(tab.then_some(m.shift));
                    if tab {
                        cx.notify();
                    }
                });
            }),
            released: Rc::new(move |button, cx| {
                let _ = released.update(cx, |table, cx| {
                    TableMirror::gnome_released(table, button, cx);
                });
            }),
            pressed: Rc::new(move |event, cx| {
                let _ = pressed.update(cx, |table, cx| {
                    table.delegate().pressed(event, cx);
                    // GTK's column title selects no column.
                    table.col_selectable = false;
                });
            }),
            lost: Rc::new(move |cx| {
                let _ = lost.update(cx, |table, _| table.delegate().rows.held.set(None));
            }),
        }
    }

    /// `room`, holding the table, answering so.
    pub(in super::super) fn answering(self, room: Div, window: &mut Window, cx: &mut App) -> Div {
        let Self {
            id,
            typed,
            heard,
            released,
            pressed,
            lost,
        } = self;
        hear_keys(("native-table-heard", id), window, cx, move |stroke, cx| {
            heard(stroke, cx);
        });
        let lost = losses(("native-table-lost", id), window, cx, move |cx| lost(cx));
        room.key_context(super::super::keys::TABLE_GNOME)
            .capture_any_mouse_down(move |event, _, cx| pressed(event, cx))
            .on_key_down(move |event, window, cx| {
                if typed(event, window, cx) {
                    cx.stop_propagation();
                }
            })
            .child(lost)
            .child(releases(move |button, _, cx| released(button, cx)))
    }
}
