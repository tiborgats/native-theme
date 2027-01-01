//! What is GNOME's alone in a [`SelectingList`] and a [`SelectingTree`]
//! (gnome-rows.md GN-89.1 to GN-89.12): a list of one selectable row answers
//! as `GtkListBox` ([`RowSelection::boxed`]), one of several rows and a tree
//! as `GtkListView`, whose rows [`view_ask`] and [`ItemSelection::picked`]
//! move and select.

use gpui::{ElementId, MouseMoveEvent};

use super::super::list_keys::{leave, view_ask};
use super::*;

/// What a key asks of GNOME's rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stroke {
    /// What [`RowSelection::asked`] does.
    Ask(RowAsk),
    /// Enter, which a list's row and a tree's folder are activated by.
    Enter,
    /// Space in a list of one row, which selects it and activates it.
    Activate,
    /// Control with Space there, which turns the row over and activates it
    /// where it is then selected (GN-89.4).
    TurnOver,
    /// Ctrl+A.
    All,
    /// Ctrl+Shift+A: no row is selected, in a list of one too (GN-89.6).
    Clear,
    /// Tab: to the next row, with Shift to the one before.
    Tab { back: bool },
    /// Control with Tab: out of the view.
    Leave { back: bool },
    /// A tree's folder opened or closed.
    Fold(Fold),
    /// A key the view keeps and does nothing with.
    Kept,
}

/// How a key opens and closes a folder (GN-89.11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fold {
    Open,
    Close,
    Turn,
}

/// What `event` asks of GNOME's rows, a `boxed` list's or a view's. While
/// the focus is a searchable list's query's only Up, Down, the page keys and
/// Enter alone are the rows', and Tab leaves.
fn stroke(event: &KeyDownEvent, boxed: bool, window: &Window, cx: &App) -> Option<Stroke> {
    let typed = super::super::keys::within("Input", window);
    let m = event.keystroke.modifiers;
    if event.keystroke.key == "enter" && !m.modified() {
        return Some(Stroke::Enter);
    }
    if event.keystroke.key == "tab" && !m.alt {
        let back = m.shift;
        return Some(if typed || m.secondary(cx) {
            Stroke::Leave { back }
        } else {
            Stroke::Tab { back }
        });
    }
    let asks = |key, shift| {
        if boxed {
            Toolkit::Gtk.row_ask(key, shift)
        } else {
            view_ask(key, shift)
        }
    };
    if typed {
        let (key, shift) = stroke_key(event, false, cx)?;
        let moves = matches!(
            key,
            CurrentKey::Up | CurrentKey::Down | CurrentKey::PageUp | CurrentKey::PageDown
        );
        return asks(key, shift)
            .filter(|_| moves && !shift)
            .map(Stroke::Ask);
    }
    if is_select_all(event, cx) {
        return Some(Stroke::All);
    }
    if event.keystroke.key == "a" && m.secondary(cx) && m.shift && !m.alt {
        return Some(Stroke::Clear);
    }
    if let Some(key) = keeping_key(event, cx) {
        // GN-89.3: with Control and Shift a `GtkListBox` moves the focus
        // alone, a `GtkListView` as with Shift.
        return if boxed {
            Some(Stroke::Ask(RowAsk::MoveAlone(key)))
        } else {
            view_ask(key, true).map(Stroke::Ask)
        };
    }
    if adds_row(event) {
        return (!boxed).then_some(Stroke::Ask(RowAsk::Take(RowPick::Add)));
    }
    let (key, shift) = stroke_key(event, false, cx)?;
    match key {
        CurrentKey::Space if boxed => Some(Stroke::Activate),
        CurrentKey::ControlSpace if boxed => Some(Stroke::TurnOver),
        _ => asks(key, shift).map(Stroke::Ask),
    }
}

/// How `event` opens or closes a tree's folder, as the keys do with the
/// focus on GTK's row arrow, where our row's one focus stands for both
/// (GN-89.11); right to left Shift with Left opens. A main key tells its
/// sign by what it types, a keypad's that types nothing by its name.
fn fold_of(event: &KeyDownEvent, cx: &App) -> Option<Fold> {
    let m = event.keystroke.modifiers;
    if m.alt {
        return None;
    }
    let control = m.secondary(cx);
    let opens = |right: bool| {
        if right == LayoutDirection::global(cx).is_rtl() {
            Fold::Close
        } else {
            Fold::Open
        }
    };
    match event.keystroke.key.as_str() {
        "left" if m.shift => return Some(opens(false)),
        "right" if m.shift => return Some(opens(true)),
        "space" if control && !m.shift => return Some(Fold::Turn),
        "add" | "multiply" if !control => return Some(Fold::Open),
        "subtract" if !control => return Some(Fold::Close),
        _ => {}
    }
    match letter_in(&event.keystroke)?.as_str() {
        "+" | "*" => Some(Fold::Open),
        "-" => Some(Fold::Close),
        _ => None,
    }
}

/// What Tab asks of the rows (GN-89.7): the next row, `back` the one before,
/// selected in a `boxed` list, the focus alone in a view.
fn tab_ask(back: bool, boxed: bool) -> RowAsk {
    let key = if back {
        CurrentKey::Up
    } else {
        CurrentKey::Down
    };
    if boxed {
        RowAsk::Move(key, false)
    } else {
        RowAsk::MoveAlone(key)
    }
}

/// The List's and the Tree's own Enter, whose binding
/// (`keys::SELECTING_VIEWS`) is taken from them, as an action does not tell a
/// held key's repeats.
fn confirm(window: &mut Window, cx: &mut App) {
    window.dispatch_action(Box::new(Confirm { secondary: false }), cx);
}

/// The key `event` in `list`, which has the focus: whether the list took it.
/// A repeat of a held key activates and turns over nothing more.
pub(super) fn list_typed<D: SelectingListDelegate>(
    list: &WeakEntity<ListState<D>>,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let Some(list) = list.upgrade() else {
        return false;
    };
    let rows = list.read(cx).delegate().row_selection();
    let boxed = rows.boxed(Toolkit::Gtk);
    let selected = rows.current().is_some_and(|row| rows.is_selected(row));
    let Some(stroke) = stroke(event, boxed, window, cx) else {
        return false;
    };
    match stroke {
        Stroke::Ask(RowAsk::Take(_)) | Stroke::Enter | Stroke::Activate | Stroke::TurnOver
            if event.is_held =>
        {
            true
        }
        Stroke::Ask(ask) => list.update(cx, |list, cx| list_key(list, ask, window, cx)),
        Stroke::TurnOver if selected => {
            list.update(cx, |list, cx| list_key(list, RowAsk::TurnOver, window, cx))
        }
        // In a list of one the row is selected before it is confirmed.
        Stroke::Enter | Stroke::Activate | Stroke::TurnOver => {
            confirm(window, cx);
            true
        }
        Stroke::All => list.update(cx, |list, cx| list_all(list, Toolkit::Gtk, window, cx)),
        Stroke::Clear => {
            list.update(cx, |list, cx| {
                change_list(list, window, cx, |rows, _, _| {
                    if boxed {
                        rows.selection.clear();
                    } else {
                        rows.selection.emptied();
                    }
                });
            });
            true
        }
        Stroke::Tab { back } => {
            let moved = list.update(cx, |list, cx| {
                let ask = tab_ask(back, boxed);
                let act = change_list(list, window, cx, |rows, disabled, (page, _)| {
                    rows.asked(ask, (disabled.len(), page), None, &off(disabled))
                });
                if let RowKeyAct::Moved(row) = act {
                    list_shows(list, row, window, cx);
                }
                act != RowKeyAct::Stayed
            });
            if !moved {
                leave(back, window, cx);
            }
            true
        }
        Stroke::Leave { back } => {
            leave(back, window, cx);
            true
        }
        // A tree's alone.
        Stroke::Fold(_) | Stroke::Kept => false,
    }
}

/// The key `event` in the tree, which has the focus, `of` its selection and
/// its state: whether the tree took it.
pub(super) fn tree_typed(
    (selection, tree): (&WeakEntity<TreeSelection>, &WeakEntity<TreeState>),
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let plain = !event.keystroke.modifiers.modified();
    let fold = fold_of(event, cx).filter(|_| on_folder(tree, cx));
    let stroke = match fold {
        Some(fold) => Stroke::Fold(fold),
        None if plain && matches!(event.keystroke.key.as_str(), "left" | "right") => Stroke::Kept,
        None => match stroke(event, false, window, cx) {
            Some(stroke) => stroke,
            None => return false,
        },
    };
    match stroke {
        Stroke::Ask(RowAsk::Take(_)) | Stroke::Enter | Stroke::Fold(Fold::Turn)
            if event.is_held =>
        {
            true
        }
        Stroke::Ask(ask) => tree_key(selection, tree, ask, cx),
        Stroke::Enter => {
            confirm(window, cx);
            true
        }
        Stroke::All => tree_all(selection, tree, Toolkit::Gtk, cx),
        Stroke::Clear => {
            let (Some(selection), Some(tree)) = (selection.upgrade(), tree.upgrade()) else {
                return false;
            };
            change_tree(&selection, &tree, cx, |rows, _, _| rows.selection.emptied());
            true
        }
        Stroke::Tab { back } => {
            let (Some(rows), Some(state)) = (selection.upgrade(), tree.upgrade()) else {
                return false;
            };
            let act = change_tree(&rows, &state, cx, |rows, disabled, (page, _)| {
                let ask = tab_ask(back, false);
                rows.asked(ask, (disabled.len(), page), None, &off(disabled))
            });
            match act {
                RowKeyAct::Moved(row) => tree_shows(&state, row, cx),
                RowKeyAct::Stayed => leave(back, window, cx),
            }
            true
        }
        Stroke::Leave { back } => {
            leave(back, window, cx);
            true
        }
        Stroke::Fold(fold) => {
            folds(tree, fold, window, cx);
            true
        }
        Stroke::Kept => true,
        // A list's of one row alone.
        Stroke::Activate | Stroke::TurnOver => false,
    }
}

/// Whether the current entry of `tree` is a folder a key opens and closes.
fn on_folder(tree: &WeakEntity<TreeState>, cx: &App) -> bool {
    tree.upgrade().is_some_and(|tree| {
        tree.read(cx)
            .selected_entry()
            .is_some_and(|entry| entry.is_folder() && !entry.is_disabled())
    })
}

/// The current folder of `tree` opened or closed by gpui-base's own action,
/// which on a folder in that state already would go to another entry.
fn folds(tree: &WeakEntity<TreeState>, fold: Fold, window: &mut Window, cx: &mut App) {
    let Some(open) = tree.upgrade().and_then(|tree| {
        let state = tree.read(cx);
        state.selected_entry().map(TreeEntry::is_expanded)
    }) else {
        return;
    };
    let opens = match fold {
        Fold::Open => true,
        Fold::Close => false,
        Fold::Turn => !open,
    };
    if opens == open {
        return;
    }
    let action: Box<dyn Action> = if opens == LayoutDirection::global(cx).is_rtl() {
        Box::new(SelectLeft)
    } else {
        Box::new(SelectRight)
    };
    window.dispatch_action(action, cx);
}

impl RowSelection {
    /// Whether the rows answer as GNOME's `GtkListBox` under `toolkit`: a
    /// list's whose one row is selected. Every other list's and every tree's
    /// answer there as `GtkListView`, GNOME's widget for choosing several; a
    /// `GtkListBox` of several rows only ever adds one at a click (GN-89.8).
    pub(super) fn boxed(&self, toolkit: Toolkit) -> bool {
        toolkit == Toolkit::Gtk && !self.tree && self.mode() == SelectionMode::Single
    }

    /// The focus came to a view of `rows` rows by Tab, `back` with Shift
    /// (GN-89.7): in a `GtkListBox` to the selected row, else to the first
    /// enabled one, `back` to the last, which is then selected; in a
    /// `GtkListView` to the first, `back` to the last where the focus was in
    /// it before, and nothing is selected by it.
    pub(super) fn tabbed_into(
        &mut self,
        back: bool,
        rows: usize,
        disabled: &dyn Fn(usize) -> bool,
    ) {
        let on = |row: &usize| !disabled(*row);
        let (first, last) = ((0..rows).find(on), (0..rows).rev().find(on));
        if self.boxed(Toolkit::Gtk) {
            let picked = self.rows().into_iter().find(|row| *row < rows && on(row));
            if let Some(row) = picked.or(if back { last } else { first }) {
                self.chosen(row, disabled);
            }
        } else {
            let to = if back && self.current().is_some() {
                last
            } else {
                first
            };
            if let Some(row) = to {
                self.current.chosen(row, 0);
            }
        }
    }

    /// A press of `held` on a `GtkListView`'s row, at its release: the row is
    /// selected alone, with Control turned over, with Shift the range from the
    /// anchor in place of the rest, with both beside it (GN-89.8).
    pub(super) fn view_pressed(&mut self, held: HeldPress, disabled: &dyn Fn(usize) -> bool) {
        let HeldPress {
            row, press, from, ..
        } = held;
        let pick = match (press.shift, press.control) {
            (true, keep) => RowPick::Range { keep },
            (false, true) => RowPick::TurnOver,
            (false, false) => RowPick::Alone,
        };
        self.current.chosen(row, 0);
        self.selection.picked(from, (row, 0), pick, disabled);
    }

    /// The row of a press of `button` whose release chooses it wherever in
    /// the window that is, as a `GtkListView`'s (GN-89.9).
    pub(super) fn held_anywhere(&self, toolkit: Toolkit, button: MouseButton) -> Option<usize> {
        self.held
            .filter(|held| held.press.button == button)
            .filter(|_| toolkit == Toolkit::Gtk && !self.boxed(toolkit))
            .map(|held| held.row)
    }

    /// The pointer left `row` with the button held: a press on it chooses
    /// nothing at its release, back on the row too (GN-89.9).
    fn strays(&mut self, row: usize) {
        self.strayed |= self.held.is_some_and(|held| held.row == row);
    }
}

/// How a row of a `GtkListBox` hears that the press on it was dragged off it
/// ([`RowSelection::strays`]), and its click whether it was.
#[derive(Clone)]
pub(super) struct Stray {
    left: Rc<dyn Fn(&mut App)>,
    over: Rc<dyn Fn(&App) -> bool>,
}

impl Stray {
    /// Of the list's row `row`.
    pub(super) fn of<D: SelectingListDelegate>(row: usize, cx: &Context<ListState<D>>) -> Self {
        let (left, over) = (cx.entity().downgrade(), cx.entity().downgrade());
        Self {
            left: Rc::new(move |cx: &mut App| {
                let _ = left.update(cx, |list, _| {
                    list.delegate_mut().row_selection_mut().strays(row);
                });
            }),
            over: Rc::new(move |cx: &App| {
                over.upgrade()
                    .is_some_and(|list| list.read(cx).delegate().row_selection().strayed)
            }),
        }
    }

    /// Whether the press before the click left the row, which then confirms
    /// nothing.
    pub(super) fn over(&self, cx: &App) -> bool {
        (self.over)(cx)
    }

    /// Laid over the row, what hears the pointer leave it.
    pub(super) fn watched(self) -> impl IntoElement {
        watched(move |cx| (self.left)(cx))
    }
}

/// Laid in a view whose held press is chosen by a release anywhere in the
/// window: `lost` told that the one held, if any, will have none, at the next
/// press of the left button in the window, before anything acts on it, and as
/// the window is deactivated, as long as what asks by `id` is drawn.
pub(in super::super) fn losses(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
    lost: impl Fn(&mut App) + 'static,
) -> AnyElement {
    let lost = Rc::new(lost);
    let deactivated = lost.clone();
    window.use_keyed_state(id, cx, move |window, cx| {
        cx.observe_window_activation(window, move |_, window, cx| {
            if !window.is_window_active() {
                deactivated(cx);
            }
        })
    });
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                if phase.capture() && event.button == MouseButton::Left {
                    lost(cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
    .into_any_element()
}

/// Laid over a row: `left` told of each move of the pointer outside it with
/// the left button held.
pub(in super::super) fn watched(left: impl Fn(&mut App) + 'static) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |place, (), window, _| {
            let shown = place.intersect(&window.content_mask().bounds);
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase.capture()
                    && event.pressed_button == Some(MouseButton::Left)
                    && !shown.contains(&event.position)
                {
                    left(cx);
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
