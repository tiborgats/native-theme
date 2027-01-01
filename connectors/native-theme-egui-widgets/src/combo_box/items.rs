//! The drop-down that knows its rows, and its keys
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K185).

use std::cell::Cell;

use native_theme_egui::ThemeAtlas;
use native_theme_egui::egui;

use super::pop_up::PopUp;
use super::{ComboBox, Current, Shown, color, current_key, lights_one_row_in, list_row, popup_id};
use super::{gtk, opening, win_ui};
use crate::keyboard;

/// A row of a drop-down that knows its rows ([`ComboBox::show_index`],
/// [`ComboBox::show_editable`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub(super) text: String,
    pub(super) enabled: bool,
    pub(super) color: Option<egui::Color32>,
    id: Option<egui::Id>,
}

impl Item {
    /// The row of `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            enabled: true,
            color: None,
            id: None,
        }
    }

    /// What makes the row the same item from pass to pass, whatever its text, as a row whose
    /// text is a live value: the place the keys came to in the open list stays with it, as
    /// QMenu's current row stays with its action. Unset, the row's text and colour, and among
    /// rows alike in both its place among them: the second of two rows "A" stays the second.
    /// Whether the row is enabled is not part of it: a row that turns disabled keeps the place,
    /// as QMenu keeps its current action while the action is in the menu.
    #[must_use]
    pub fn id(mut self, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id = Some(egui::Id::unique(id));
        self
    }

    /// The row's [`Self::id`], else its text and colour.
    pub(super) fn key(&self) -> egui::Id {
        self.id.unwrap_or_else(|| {
            let color = self.color.map(|color| color.to_array());
            egui::Id::unique((&self.text, color))
        })
    }

    /// The row shows `color`, under its text where it has one: a row of a drop-down of colours.
    #[must_use]
    pub fn color(mut self, color: egui::Color32) -> Self {
        self.color = Some(color);
        self
    }

    /// `false` shows the row disabled; the keys pass over it.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl From<&str> for Item {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

impl From<String> for Item {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

impl From<egui::Color32> for Item {
    fn from(color: egui::Color32) -> Self {
        Self::new("").color(color)
    }
}

/// The `len` rows of `get`.
pub(super) fn items<T: Into<Item>>(len: usize, get: impl Fn(usize) -> T) -> Vec<Item> {
    (0..len).map(|row| get(row).into()).collect()
}

impl ComboBox {
    /// Show the drop-down of the `len` rows of `get`, `selected` the chosen one's number, as
    /// `egui::ComboBox::show_index`; `changed()` where the choice changed in this pass.
    ///
    /// It knows its rows, so it has the keys of a `QComboBox` where the installed theme states
    /// `combo_box.interaction` `QComboBox`; where it states none, or no atlas is installed, its
    /// keys are egui's `ComboBox`'s.
    /// Closed, with the focus: Down and Page Down choose the next row, Up and Page Up the one
    /// before, Home and End the first and the last, a letter the next that starts with it; Space,
    /// Alt+Down and F4 open the list. Open, Up, Down, Home, End and a letter move the highlight,
    /// Enter, Alt+Down and F4 choose its row (the Enter then passes on, to a dialog's default
    /// button, where `combo_box.list_enter_reaches_parent` is stated true, but not from a row with
    /// a text among colours, which asks the application for one), Escape closes the list as it
    /// was; Space and Tab do nothing, and the focus stays on the drop-down. The keys pass over a
    /// disabled row. Without rows no list opens.
    ///
    /// Under `NsPopUpButton` the open list's keys are a menu's (F2I-11): Down and Up move the
    /// highlight and stay at an end, a letter moves it to the first row that starts with it, Enter
    /// and Space choose its row, Escape closes the list. The closed drop-down's keys are
    /// [`ComboBox`]'s.
    ///
    /// Under `GtkDropDown` the open list has a mark, drawn as the chosen row, which the arrows,
    /// Home, End, the page keys, Space and the pointer move; the focus starts on the first row, and
    /// an arrow marks its row before it moves. Enter alone chooses the marked row, Tab walks the
    /// focus round the rows, a letter does nothing and Escape closes the list (GN-28, GN-86.2).
    ///
    /// Under `WinUiComboBox` Down, Up, Home, End, a letter and the wheel over the focused, closed
    /// drop-down choose a row at once, Page Up and Page Down do not (windows.md E56, E57, E61).
    /// The open list's keys move the focus alone and Enter and Space choose its row, with Ctrl
    /// another row than the chosen one alone ([`Self::show_index_optional`]); F4, Alt+Up,
    /// Alt+Down and Tab close and choose none; a letter chooses at once and leaves the list open,
    /// and Escape brings back the row it opened with (E59, E103, E105).
    ///
    /// Where a row has a colour ([`Item::color`]) it is a drop-down of colours
    /// ([`Self::selected_color`]): each row is a [`color_row`](super::color_row) or a
    /// [`color_text_row`](super::color_text_row), and the chosen row's colour is shown, or the
    /// one given to [`Self::selected_color`] where `selected` is no row's number.
    pub fn show_index<T: Into<Item>>(
        self,
        ui: &mut egui::Ui,
        selected: &mut usize,
        len: usize,
        get: impl Fn(usize) -> T,
    ) -> egui::Response {
        let mut row = Some(*selected);
        let response = self.show_rows(ui, (&mut row, false), items(len, get));
        if let Some(row) = row {
            *selected = row;
        }
        response
    }

    /// [`Self::show_index`] where no row may be chosen: with `None` the drop-down shows
    /// [`Self::selected_text`], and its keys start from no row. Under `combo_box.interaction`
    /// `WinUiComboBox` Ctrl with Enter or Space on the chosen row of the open list sets `selected`
    /// to `None`, and the list stays open (windows.md E59); no key of another model does.
    ///
    /// ```rust,no_run
    /// use native_theme_egui_widgets::combo_box::ComboBox;
    /// use native_theme_egui_widgets::connector::egui;
    ///
    /// fn printer(ui: &mut egui::Ui, printer: &mut Option<usize>) {
    ///     let names = ["Hall", "Office"];
    ///     ComboBox::from_id_salt("printer")
    ///         .selected_text("Choose a printer")
    ///         .show_index_optional(ui, printer, names.len(), |row| names[row]);
    /// }
    /// ```
    pub fn show_index_optional<T: Into<Item>>(
        self,
        ui: &mut egui::Ui,
        selected: &mut Option<usize>,
        len: usize,
        get: impl Fn(usize) -> T,
    ) -> egui::Response {
        self.show_rows(ui, (selected, true), items(len, get))
    }

    /// The drop-down of `items`, `selected` the chosen one's number, which a key may take away
    /// where it `clears`.
    fn show_rows(
        self,
        ui: &mut egui::Ui,
        (selected, clears): (&mut Option<usize>, bool),
        items: Vec<Item>,
    ) -> egui::Response {
        let none = self.selected_text.clone();
        let text = |row: Option<usize>| match row {
            Some(row) => {
                let text = items.get(row).map(|item| item.text.clone());
                egui::WidgetText::from(text.unwrap_or_default())
            }
            None => none.clone(),
        };
        // the chosen row's colour, the application's where `selected` is no row's
        let own = self.selected_color;
        let color = |row: Option<usize>| {
            let item = row.and_then(|row| items.get(row));
            item.map_or(own, |item| item.color)
        };
        let chosen = Cell::new(*selected);
        let was_open = Cell::new(false);
        let keyed = lights_one_row_in(ui.ctx());
        let model = PopUp::in_ctx(ui.ctx());
        let keys = |ui: &egui::Ui, id: egui::Id| {
            let ctx = ui.ctx();
            let popup = popup_id(id);
            was_open.set(egui::Popup::is_id_open(ctx, popup));
            let mut cleared = false;
            let picked = if model == Some(PopUp::Gtk) {
                let done = if was_open.get() {
                    gtk::open(ctx, popup, &items, chosen.get())
                } else {
                    Done::default()
                };
                if done.closed {
                    egui::Popup::close_id(ctx, popup);
                    PopUp::Gtk.closed(ctx, id);
                }
                done.chosen
            } else if model == Some(PopUp::WinUi) {
                if was_open.get() {
                    let done = win_ui::open(ctx, (id, popup), &items, (chosen.get(), clears));
                    if done.closed {
                        egui::Popup::close_id(ctx, popup);
                    }
                    cleared = done.cleared;
                    done.chosen
                } else {
                    // a number that is no row's is none chosen
                    let at = chosen.get().filter(|row| *row < items.len());
                    win_ui::closed(ui, id, &items, at)
                }
            } else if !keyed {
                None
            } else if was_open.get() {
                hold_focus(ctx, id);
                let whose = match model {
                    Some(_) => ListKeys::AppKit,
                    None => ListKeys::Qt,
                };
                let done = open_keys(ctx, popup, &items, chosen.get(), whose);
                if done.closed {
                    egui::Popup::close_id(ctx, popup);
                }
                done.chosen
            } else if model.is_none() && ctx.memory(|m| m.has_focus(id)) {
                hold_arrows(ctx, id);
                closed_keys(ctx, &items, chosen.get(), false)
            } else {
                None
            };
            (picked.is_some() || cleared).then(|| {
                chosen.set(picked);
                Shown {
                    text: text(picked),
                    color: color(picked),
                }
            })
        };
        let mut combo = self.selected_text(text(*selected));
        combo.rows = items.iter().map(|item| item.text.clone()).collect();
        if of_colors(&items) {
            combo = combo.selected_color(color(*selected));
        }
        let mut response = combo
            .drop_down(ui, keys, |ui| {
                if let Some(row) = rows(ui, &items, chosen.get(), (keyed, false)) {
                    chosen.set(Some(row));
                }
            })
            .response;
        if items.is_empty() {
            close_unseen(ui.ctx(), popup_id(response.id));
        }
        if keyed && was_open.get() && !egui::ComboBox::is_open(ui.ctx(), response.id) {
            close(ui.ctx(), response.id);
        }
        if chosen.get() != *selected {
            *selected = chosen.get();
            response.mark_changed();
            // a choice in the list comes after the drop-down was drawn
            ui.ctx().request_repaint();
        }
        response
    }
}

/// Closes the list `popup` in the pass egui opened it in, and takes back what egui painted of it.
fn close_unseen(ctx: &egui::Context, popup: egui::Id) {
    if !egui::Popup::is_id_open(ctx, popup) {
        return;
    }
    egui::Popup::close_id(ctx, popup);
    let layer = egui::LayerId::new(egui::PopupKind::Menu.order(), popup);
    ctx.graphics_mut(|graphics| {
        let list = graphics.entry(layer);
        for at in 0..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(at), |drawn| {
                drawn.shape = egui::Shape::Noop;
            });
        }
    });
}

/// Where a key goes among the rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Move {
    Next,
    Previous,
    First,
    Last,
    /// The next row that starts with the text, round from the last to the first.
    Letter(String),
}

impl Move {
    /// The row it goes to from the row `at`; `None` where no enabled row lies there.
    pub(super) fn to(&self, items: &[Item], at: Option<usize>) -> Option<usize> {
        let enabled = |(row, item): (usize, &Item)| item.enabled.then_some(row);
        let mut rows = items.iter().enumerate().filter_map(enabled);
        let after = |row: &usize| at.is_none_or(|at| *row > at);
        match self {
            Self::Next => rows.find(after),
            Self::Previous => rows.take_while(|row| at.is_some_and(|at| *row < at)).last(),
            Self::First => rows.next(),
            Self::Last => rows.next_back(),
            Self::Letter(letter) => {
                let letter = letter.to_lowercase();
                let starts = |row: &usize| {
                    items
                        .get(*row)
                        .is_some_and(|item| item.text.to_lowercase().starts_with(&letter))
                };
                let found: Vec<usize> = rows.filter(starts).collect();
                let next = found.iter().copied().find(after);
                next.or(found.first().copied())
            }
        }
    }
}

/// Where the row `row` of the rows `before` is among the rows `keys` ([`Item::key`]): the place
/// stays with its item while that is among them, wherever it now stands, as QMenu's current row
/// stays with its action; among rows alike, the n-th of them stays the n-th.
pub(super) fn place_of(before: &[egui::Id], keys: &[egui::Id], row: usize) -> Option<usize> {
    let item = before.get(row)?;
    let nth = before.iter().take(row).filter(|key| *key == item).count();
    keys.iter()
        .enumerate()
        .filter(|(_, key)| *key == item)
        .nth(nth)
        .map(|(at, _)| at)
}

/// What the keys of a pass did to an open list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Done {
    pub(super) chosen: Option<usize>,
    pub(super) closed: bool,
    /// No row is chosen any more.
    pub(super) cleared: bool,
    /// The Enter that chose the row is not used.
    pub(super) passed: bool,
}

/// Whether the Enter that chose a row of an open list and closed it passes on to the window
/// (`combo_box.list_enter_reaches_parent`).
pub(super) fn enter_passes(ctx: &egui::Context) -> bool {
    ThemeAtlas::from_ctx(ctx)
        .and_then(|atlas| {
            let r = atlas.resolved(ctx)?;
            r.combo_box.list_enter_reaches_parent
        })
        .unwrap_or(false)
}

/// Whether the keyboard's focus is on a row of the open list in the layer `list`, which takes
/// Enter then: a widget there that is clicked and not dragged, as a text field in it would be.
pub(super) fn row_has_focus(ctx: &egui::Context, list: egui::Id) -> bool {
    ctx.memory(|m| m.focused())
        .and_then(|id| ctx.read_response(id))
        .is_some_and(|r| r.layer_id.id == list && r.sense.senses_click() && !r.sense.senses_drag())
}

/// Takes the events `take` answers `true` for out of this pass's input.
fn taken(ctx: &egui::Context, mut take: impl FnMut(&egui::Event) -> bool) {
    ctx.input_mut(|i| i.events.retain(|event| !take(event)));
}

/// The text typed by `event`, where it is one a list is searched by.
fn typed(event: &egui::Event) -> Option<&str> {
    match event {
        egui::Event::Text(text) if !text.trim().is_empty() => Some(text),
        _ => None,
    }
}

/// Whether a key of this pass opens a closed drop-down, Alt+Down or F4; the key is used.
pub(super) fn opening(ctx: &egui::Context) -> bool {
    let mut opens = false;
    taken(ctx, |event| {
        let opening = matches!(event, egui::Event::Key { key: egui::Key::ArrowDown, pressed: true, modifiers, .. } if modifiers.alt)
            || matches!(event, egui::Event::Key { key: egui::Key::F4, pressed: true, modifiers, .. } if *modifiers == egui::Modifiers::NONE);
        opens |= opening;
        opening
    });
    opens
}

/// The row the keys of this pass go to from `at` on a focused, closed drop-down of `items`: Down
/// and Page Down the next, Up and Page Up the one before, and, where the text is no field
/// (`editable`), Home the first, End the last and a letter the next that starts with it. Those
/// keys are used; Alt+Down, which opens the list, is not.
pub(super) fn closed_keys(
    ctx: &egui::Context,
    items: &[Item],
    at: Option<usize>,
    editable: bool,
) -> Option<usize> {
    let mut row = at;
    let mut moved = None;
    taken(ctx, |event| {
        let step = match event {
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => match key {
                egui::Key::ArrowDown if modifiers.alt => None,
                egui::Key::ArrowDown | egui::Key::PageDown => Some(Move::Next),
                egui::Key::ArrowUp | egui::Key::PageUp => Some(Move::Previous),
                egui::Key::Home if !editable => Some(Move::First),
                egui::Key::End if !editable => Some(Move::Last),
                _ => None,
            },
            _ if editable => None,
            _ => typed(event).map(|text| Move::Letter(text.to_owned())),
        };
        let Some(step) = step else {
            return false;
        };
        if let Some(to) = step.to(items, row) {
            row = Some(to);
            moved = Some(to);
        }
        true
    });
    moved
}

/// Whose keys an open list has ([`open_keys`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ListKeys<'a> {
    Qt,
    /// A menu's (F2I-11), as the pop-up button's list is one.
    AppKit,
    /// [`ListKeys::AppKit`] in the list of an editable drop-down whose field holds the text: what
    /// is typed is the field's (F2I-5.2).
    AppKitField(&'a str),
}

/// What the keys of this pass do to the open list `popup` of `items`, whose chosen row is
/// `selected`: Up, Down, Home, End and a letter move the highlight; Enter, Alt+Down and F4 choose
/// its row and close; Escape closes; Space and Tab do nothing. All of them are used, but for the
/// Enter that chose a row where it passes on ([`enter_passes`]).
///
/// Where `whose` is AppKit's, a letter goes to the first row that starts with it, not the next, and
/// Enter and Space choose, not one still held since it opened the list; Home, End and F4 are
/// not used. A change of the text in an editable drop-down's field, by whatever means, leaves no row
/// current, and Enter then closes the list and chooses none.
pub(super) fn open_keys(
    ctx: &egui::Context,
    popup: egui::Id,
    items: &[Item],
    selected: Option<usize>,
    whose: ListKeys<'_>,
) -> Done {
    let qt = whose == ListKeys::Qt;
    let text = match whose {
        ListKeys::AppKitField(text) => Some(text),
        ListKeys::Qt | ListKeys::AppKit => None,
    };
    let field = text.is_some();
    let key = current_key(popup);
    let mut current: Current = ctx
        .data(|d| d.get_temp(key))
        .unwrap_or_else(Current::opened);
    let of = egui::Id::unique((selected, text));
    let keys: Vec<egui::Id> = items.iter().map(Item::key).collect();
    let (mut moved, mut typed_in, mut done) = (false, false, Done::default());
    if current.of != Some(of) || current.items != keys {
        let place = if current.of.is_some() && current.of != Some(of) {
            // the program chose another row, or an input method, an undo or the program changed the
            // field's text: the place the keys had come to ends
            None
        } else if current.items.is_empty() {
            current.row.filter(|row| *row < items.len())
        } else {
            current
                .row
                .and_then(|row| place_of(&current.items, &keys, row))
        };
        if place != current.row {
            current.row = place;
            moved = true;
        }
        current.of = Some(of);
        current.items = keys;
        ctx.data_mut(|d| d.insert_temp(key, current.clone()));
    }
    let mut row = current.row.or(selected);
    let passes = qt && enter_passes(ctx);
    let mut answer = |event: &egui::Event| {
        if done.closed {
            // the list is closed: what follows is not its
            return false;
        }
        let step = match event {
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                repeat,
                ..
            } => {
                let choose = match key {
                    egui::Key::Enter => qt || !repeat,
                    egui::Key::Space => !qt && !field && !repeat,
                    egui::Key::F4 => qt,
                    egui::Key::ArrowDown => qt && modifiers.alt,
                    _ => false,
                };
                if choose {
                    done = Done {
                        chosen: row.filter(|row| items.get(*row).is_some_and(|item| item.enabled)),
                        closed: true,
                        ..Done::default()
                    };
                    let answers = |row: usize| {
                        let asks = |item: &Item| of_colors(items) && !item.text.is_empty();
                        !items.get(row).is_some_and(asks)
                    };
                    done.passed =
                        passes && *key == egui::Key::Enter && done.chosen.is_some_and(answers);
                    return !done.passed;
                }
                match key {
                    egui::Key::ArrowDown => Move::Next,
                    egui::Key::ArrowUp => Move::Previous,
                    egui::Key::Home if qt => Move::First,
                    egui::Key::End if qt => Move::Last,
                    egui::Key::Escape => {
                        done.closed = true;
                        return true;
                    }
                    // one still held
                    egui::Key::Enter => return true,
                    egui::Key::Space if field => return false,
                    egui::Key::Backspace | egui::Key::Delete if field => {
                        (row, moved, typed_in) = (None, true, true);
                        return false;
                    }
                    egui::Key::Space | egui::Key::Tab => return true,
                    _ => return field && keyboard::is_function(*key),
                }
            }
            egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Cut if field => {
                // the text is no row's until the next pass finds it one (F2I-5.2)
                (row, moved, typed_in) = (None, true, true);
                return false;
            }
            egui::Event::Text(_) => match typed(event) {
                Some(text) => Move::Letter(text.to_owned()),
                None => return true,
            },
            _ => return false,
        };
        let from = match step {
            Move::Letter(_) if !qt => None,
            _ => row,
        };
        if let Some(to) = step.to(items, from) {
            row = Some(to);
            moved = true;
        }
        true
    };
    // AppKit's list has the keyboard, which keeps what is typed for it
    keyboard::in_order(ctx, |event, left| {
        (left || matches!(event, egui::Event::Text(_))) && answer(event)
    });
    if moved {
        let pointer = ctx.input(|i| i.pointer.latest_pos());
        current.go(row, pointer, ctx.cumulative_pass_nr());
        if typed_in {
            // the field takes it later in the pass: the text it makes ends no place a key after it
            // came to
            current.of = None;
        }
        ctx.data_mut(|d| d.insert_temp(key, current));
    }
    done
}

/// Takes what is left of this pass's keys and text away from the field an open list belongs to,
/// but for an Enter that passes on (`enter`).
pub(super) fn grab(ctx: &egui::Context, enter: bool) {
    taken(ctx, |event| {
        let passes = matches!(
            event,
            egui::Event::Key {
                key: egui::Key::Enter,
                ..
            }
        ) && enter;
        !passes
            && matches!(
                event,
                egui::Event::Key { pressed: true, .. }
                    | egui::Event::Text(_)
                    | egui::Event::Paste(_)
                    | egui::Event::Cut
                    | egui::Event::Copy
                    | egui::Event::Ime(_)
            )
    });
}

/// Keeps the keyboard in the widget `id` while its list is open: Tab and the arrows do not
/// move the focus, and Escape does not take it.
pub(super) fn hold_focus(ctx: &egui::Context, id: egui::Id) {
    let all = egui::EventFilter {
        tab: true,
        horizontal_arrows: true,
        vertical_arrows: true,
        escape: true,
    };
    ctx.memory_mut(|m| {
        if !m.has_focus(id) {
            m.request_focus(id);
        }
        m.set_focus_lock_filter(id, all);
    });
}

/// Keeps Up and Down from moving the focus away from the closed drop-down `id`.
fn hold_arrows(ctx: &egui::Context, id: egui::Id) {
    let arrows = egui::EventFilter {
        vertical_arrows: true,
        ..Default::default()
    };
    ctx.memory_mut(|m| m.set_focus_lock_filter(id, arrows));
}

/// What the drop-down `id` does as its list closes: the list opened again starts at the chosen
/// row, and the focus comes back unless another widget took it.
pub(super) fn close(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| d.remove::<Current>(current_key(popup_id(id))));
    ctx.memory_mut(|m| {
        if m.focused().is_none() {
            m.request_focus(id);
        }
    });
}

/// Whether the rows are a colour drop-down's: one of them has a colour.
fn of_colors(items: &[Item]) -> bool {
    items.iter().any(|item| item.color.is_some())
}

/// The rows of an open list, and the one clicked in this pass; `keyed` where the list's keys
/// move its current row, `field` where the drop-down is editable.
pub(super) fn rows(
    ui: &mut egui::Ui,
    items: &[Item],
    chosen: Option<usize>,
    (keyed, field): (bool, bool),
) -> Option<usize> {
    let colors = of_colors(items);
    let model = PopUp::in_ctx(ui.ctx());
    let marked = match model {
        Some(PopUp::Gtk) if field => {
            gtk::light(ui);
            None
        }
        Some(PopUp::Gtk) => gtk::mark(ui.ctx(), ui.layer_id().id, items, chosen),
        _ => chosen,
    };
    if matches!(model, Some(PopUp::Gtk | PopUp::WinUi)) {
        opening::by_itself(ui);
    }
    // GTK's editable one takes a row at the press (GN-92.29)
    let at_press = model == Some(PopUp::Gtk) && field && ui.input(|i| i.pointer.primary_pressed());
    let mut clicked = None;
    let mut laid = Vec::new();
    for (row, item) in items.iter().enumerate() {
        let is_chosen = marked == Some(row);
        let text = item.text.as_str();
        let response = ui
            .add_enabled_ui(item.enabled, |ui| {
                if colors {
                    color::draw(ui, keyed, is_chosen, text, item.color)
                } else {
                    list_row(ui, keyed, is_chosen, text)
                }
            })
            .inner;
        if response.clicked() || (at_press && response.is_pointer_button_down_on()) {
            clicked = Some(row);
        }
        if !field && response.clicked_by(egui::PointerButton::Primary) {
            native_theme_egui::linger_popup(ui);
        }
        laid.push(response);
    }
    match model {
        Some(PopUp::WinUi) if clicked.is_none() => {
            win_ui::laid(ui, items, chosen, (&laid, !field));
        }
        Some(PopUp::Gtk) if clicked.is_none() && !field => gtk::laid(ui, items, chosen, &laid),
        Some(PopUp::Gtk) if clicked.is_none() => gtk::entered(ui, &laid),
        _ => {}
    }
    clicked
}
