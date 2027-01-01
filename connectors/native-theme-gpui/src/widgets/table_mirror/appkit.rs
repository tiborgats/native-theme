//! A table of rows under macOS' rules. Its list is an `NSTableView`
//! (`list.interaction` `NsTableView`), which selects rows whatever its
//! columns are, so the table's rows answer as a
//! [`super::super::SelectingList`]'s, by the same [`row_stroke`] and
//! [`RowSelection`] (macos-rows.md F2I-3.1 to F2I-3.4, MAC-48.1, MAC-57.22).
//! Left and Right, which no row reads, stay gpui-component's, and so does a
//! table that selects cells or columns, which AppKit has not.

use gpui::{KeyDownEvent, Keystroke, WeakEntity};
use gpui_base::actions::{Cancel, SelectNextColumn, SelectPrevColumn};

use super::super::RowSelection;
use super::super::list_keys::{RowAsk, TypedLetters, hear_keys, letter_in};
use super::super::list_select::{RowStroke, press_focuses, row_stroke, shown_after, stroke_key};
use super::super::reveal_wait::ended_by_keys;
use super::*;

/// What macOS' rules keep of a table's rows between its events.
#[derive(Default)]
pub(super) struct AppKitRows {
    /// Whether they hold, set by the [`super::super::TablePlace`] holding
    /// the table.
    holds: Cell<bool>,
    /// The letters typed in the table.
    letters: Cell<TypedLetters>,
}

impl<S: TableSource> TableMirror<S> {
    /// Whether the table answers as macOS' rows, as its place last set it.
    pub(super) fn appkit(&self) -> bool {
        self.list_rows.holds.get()
    }

    /// Sets whether the table answers as macOS' rows.
    pub(in super::super) fn hold_appkit(&self, holds: bool) {
        self.list_rows.holds.set(holds);
        if !holds {
            self.forget_letters();
        }
    }

    /// The next letter typed in the table begins anew.
    pub(super) fn forget_letters(&self) {
        self.list_rows.letters.set(TypedLetters::default());
    }

    /// `change` made to `table`'s rows as to a list's, given which are
    /// disabled: its current row, in the column `col` or the one it was in,
    /// and its selection, the mirror's own where it keeps it, else
    /// component's, of which it chooses one row.
    fn as_list<T>(
        table: &mut TableState<Self>,
        col: Option<usize>,
        cx: &mut TableCx<'_, S>,
        change: impl FnOnce(&mut RowSelection, &dyn Fn(usize) -> bool) -> T,
    ) -> T {
        let mirror = table.delegate();
        let owned = mirror.owned.get().is_some();
        let before = if owned {
            mirror.selection()
        } else {
            // Several, by component's `multiple` mode, count as none here: a
            // row chosen then always takes their place.
            let mut one = ItemSelection::default();
            if let TableSelection::Row(row) = table.selection()
                && table.selected_row_count(cx) == 1
            {
                one.select_alone((row, 0));
            }
            one
        };
        let current = mirror.current.get();
        let letters = mirror.list_rows.letters.take();
        let mut rows = RowSelection::of_table(current, before.clone(), letters);
        let out = change(&mut rows, &mirror.disabled(cx));
        let (mut now, selection, letters) = rows.into_table();
        mirror.list_rows.letters.set(letters);
        let col = col.or(current.get().map(|(_, col)| col));
        if let Some((row, _)) = now.get() {
            now.chosen(row, col.unwrap_or_default());
        }
        mirror.current.set(now);
        if owned {
            mirror.change_selection(|kept| *kept = selection);
            Self::selection_told(table, &before, cx);
        } else if selection.rows() != before.rows() {
            match selection.rows().first() {
                Some(&row) => table.set_selected_row(row, cx),
                None => table.clear_selection(cx),
            }
        }
        cx.notify();
        out
    }

    /// The press `event` on the cell at `row` and `col`, `double` where it
    /// makes a double click: the left button's gives the table the focus,
    /// unless the theme says it does not (`list.takes_focus_at_press`), and
    /// chooses the row ([`TableMirror::appkit_chosen`]), at its release over
    /// the row where the theme says so (MAC-57.22); one on a disabled row
    /// gives the focus alone, and a double click tells
    /// `TableEvent::DoubleClickedRow`. Whether it is taken: another button's
    /// is component's, and so is one with Shift or Command where component
    /// keeps the selection, which then selects several under its own
    /// `multiple` mode.
    pub(super) fn appkit_pressed(
        table: &mut TableState<Self>,
        (row, col): (usize, usize),
        (event, double): (&MouseDownEvent, bool),
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> bool {
        let left = event.button == MouseButton::Left;
        let mirror = table.delegate();
        let disabled = mirror.source.row_disabled(row, cx);
        let press = SelectPress {
            button: event.button,
            shift: event.modifiers.shift,
            control: event.modifiers.secondary(cx),
        };
        let several = press.shift || press.control;
        if !disabled && (!left || (several && mirror.owned.get().is_none())) {
            return false;
        }
        if left {
            // Content that took the focus, or declined it, keeps it.
            let content = window.default_prevented();
            window.prevent_default();
            if !content && press_focuses(cx) {
                table.focus_handle(cx).focus(window, cx);
            }
        }
        if disabled {
            return true;
        }
        if double {
            cx.emit(TableEvent::DoubleClickedRow(row));
        } else if Toolkit::AppKit.waits(selects_at_press(cx), event.button) {
            let mirror = table.delegate();
            let mut presses = mirror.presses.get();
            presses.waits = Some(((row, col), press));
            mirror.presses.set(presses);
        } else {
            Self::appkit_chosen(table, (row, col), press, window, cx);
        }
        true
    }

    /// `press` on the enabled row `row` chooses it as a list's: alone, with
    /// Shift the range from the anchor, with Command turned over (F2I-3.4);
    /// one in view in part is scrolled whole after the theme's wait, counted
    /// from the press (MAC-48.1).
    pub(super) fn appkit_chosen(
        table: &mut TableState<Self>,
        (row, col): (usize, usize),
        press: SelectPress,
        window: &Window,
        cx: &mut TableCx<'_, S>,
    ) {
        let first = Self::corner_item(table, window, cx).map(|(first, _)| first);
        Self::as_list(table, Some(col), cx, |rows, disabled| {
            rows.pressed(row, press, first, disabled);
        });
        let now = cx.background_executor().now();
        let pressed = table.delegate().presses.get().last;
        let held = pressed.map(|press| press.ago(now)).unwrap_or_default();
        Self::start_wait(table, Toolkit::AppKit, held, cx);
    }

    /// The key `event` in `table`: whether the table took it. Those of a
    /// list's rows do what they do there ([`row_stroke`]): Up, Down and Home
    /// move and select, End scrolls to the end with the selection where it
    /// was, a letter goes to the first row that begins with those typed, and
    /// where the mirror keeps the selection Up and Down with Shift select
    /// the range and Command with A every row. Page Up and Page Down, which
    /// no row reads, move a page and select as component's table does, over
    /// the disabled rows.
    fn appkit_typed(
        table: &mut TableState<Self>,
        event: &KeyDownEvent,
        window: &Window,
        cx: &mut TableCx<'_, S>,
    ) -> bool {
        let own = table.focus_handle(cx).is_focused(window);
        let ask = match row_stroke(event, own, false, Toolkit::AppKit, window, cx) {
            Some(RowStroke::Ask(ask)) => ask,
            Some(RowStroke::Letter(letter)) => return Self::appkit_letter(table, &letter, cx),
            Some(RowStroke::All) => return Self::select_all(table, cx),
            Some(RowStroke::Menu) => return false,
            None => match stroke_key(event, false, cx).filter(|_| own) {
                Some((key @ (CurrentKey::PageUp | CurrentKey::PageDown), false)) => {
                    RowAsk::Move(key, false)
                }
                _ => return false,
            },
        };
        let page = match Self::in_view(table, cx) {
            Some(view) => view.fit,
            None => table.visible_range().rows().len(),
        };
        // A list's page leaves one row of it in view, a table's none.
        let page = page.max(1).saturating_add(1);
        let count = table.delegate().source.rows_count(cx);
        let before = table.delegate().current.get().get();
        let act = Self::as_list(table, None, cx, |rows, disabled| {
            rows.asked(ask, (count, page), None, disabled)
        });
        Self::key_moved(table, before);
        Self::key_received(table);
        let (shown, taken) = shown_after(ask, act, count);
        if let Some(row) = shown {
            Self::reveal(table, row, cx);
        }
        taken
    }

    /// `letter` typed in `table` ([`RowSelection::letter`]): the row it chose
    /// is scrolled into view. A row's text is its first column's
    /// ([`TableSource::cell_text`]), else its label
    /// ([`TableSource::row_label`]). Whether the source gives any, and the
    /// table so took the letter.
    fn appkit_letter(table: &mut TableState<Self>, letter: &str, cx: &mut TableCx<'_, S>) -> bool {
        let source = &table.delegate().source;
        let texts: Vec<Option<SharedString>> = (0..source.rows_count(cx))
            .map(|row| {
                if source.row_disabled(row, cx) {
                    return None;
                }
                let text = Some(source.cell_text(row, 0, cx)).filter(|text| !text.is_empty());
                text.map(SharedString::from)
                    .or_else(|| source.row_label(row, cx))
            })
            .collect();
        if texts.iter().all(Option::is_none) {
            return false;
        }
        let before = table.delegate().current.get().get();
        let chosen = Self::as_list(table, None, cx, |rows, _| rows.letter(letter, &texts));
        Self::key_moved(table, before);
        Self::key_received(table);
        if let Some(row) = chosen {
            Self::reveal(table, row, cx);
        }
        true
    }
}

/// The room of a table that answers as macOS' rows: what its keys and its
/// presses do.
pub(in super::super) struct AppKitRoom {
    id: EntityId,
    /// The table's focus.
    focus: FocusHandle,
    /// Whether the mirror keeps the selection itself.
    owned: bool,
    typed: Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App) -> bool>,
    /// A key pressed in the window, before anything acts on it.
    heard: Rc<dyn Fn(&Keystroke, &mut App)>,
    /// A key the table received ([`TableMirror::key_received`]).
    received: Rc<dyn Fn(&mut App)>,
    pressed: Rc<dyn Fn(&MouseDownEvent, &mut App)>,
    drawn: Rc<dyn Fn(f32, &mut App)>,
}

impl AppKitRoom {
    /// The room of `state`, which has the focus by `focus` and whose mirror
    /// keeps the selection itself where `owned`.
    pub(in super::super) fn of<S: TableSource>(
        state: &Entity<TableState<TableMirror<S>>>,
        focus: FocusHandle,
        owned: bool,
    ) -> Self {
        let table: WeakEntity<TableState<TableMirror<S>>> = state.downgrade();
        let (heard, pressed, drawn) = (table.clone(), table.clone(), table.clone());
        let received = table.clone();
        Self {
            id: state.entity_id(),
            focus,
            owned,
            typed: Rc::new(move |event, window, cx| {
                table
                    .update(cx, |table, cx| {
                        TableMirror::appkit_typed(table, event, window, cx)
                    })
                    .unwrap_or(false)
            }),
            heard: Rc::new(move |stroke, cx| {
                if letter_in(stroke).is_none() {
                    let _ = heard.update(cx, |table, _| table.delegate().forget_letters());
                }
            }),
            received: Rc::new(move |cx| {
                let _ = received.update(cx, |table, _| TableMirror::key_received(table));
            }),
            pressed: Rc::new(move |event, cx| {
                let _ = pressed.update(cx, |table, cx| {
                    table.delegate().pressed(event, cx);
                    table.delegate().forget_letters();
                    table.delegate_mut().wait.end();
                });
            }),
            drawn: Rc::new(move |scale, cx| {
                let _ = drawn.update(cx, |table, _| TableMirror::drawn_scrolled(table, scale));
            }),
        }
    }

    /// What is to hear that the table was drawn at a scale
    /// ([`TableMirror::drawn_scrolled`]).
    pub(in super::super) fn drawn(&self) -> Rc<dyn Fn(f32, &mut App)> {
        self.drawn.clone()
    }

    /// `room`, holding the table, answering so.
    pub(in super::super) fn answering(self, room: Div, window: &mut Window, cx: &mut App) -> Div {
        let Self {
            id,
            focus,
            owned,
            typed,
            heard,
            received,
            pressed,
            ..
        } = self;
        let hears = ("native-table-letters", id);
        hear_keys(hears, window, cx, move |stroke, cx| heard(stroke, cx));
        let context = if owned {
            super::super::keys::TABLE_MAC_SELECTS
        } else {
            super::super::keys::TABLE_MAC
        };
        // Escape, Left and Right stay component's: taken as its actions they
        // reach no key listener, and end the wait as any key does.
        let ends: Rc<dyn Fn(&Window, &mut App)> = Rc::new({
            let (focus, received) = (focus.clone(), received.clone());
            move |window, cx| {
                if focus.is_focused(window) {
                    received(cx);
                }
            }
        });
        let [cancel, left, right] = [ends.clone(), ends.clone(), ends];
        let own = move |window: &Window, _: &App| focus.is_focused(window);
        ended_by_keys(room, window.modifiers(), own, move |cx| received(cx))
            .capture_action(move |_: &Cancel, window, cx| cancel(window, cx))
            .capture_action(move |_: &SelectPrevColumn, window, cx| left(window, cx))
            .capture_action(move |_: &SelectNextColumn, window, cx| right(window, cx))
            .key_context(context)
            .capture_any_mouse_down(move |event, _, cx| pressed(event, cx))
            .on_key_down(move |event, window, cx| {
                if typed(event, window, cx) {
                    cx.stop_propagation();
                }
            })
    }
}
