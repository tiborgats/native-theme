//! A list's and a table's keys and presses under GTK's models (`list.interaction` `GtkListBox`;
//! gnome-rows.md GN-89.1 to GN-89.10): the `GtkListBox` of one selectable row, and the
//! `GtkListView` and the `GtkColumnView` a list of several and a table follow.

use super::*;
use crate::table::{Column, Table};

/// A list's height that holds every one of [`ROWS`].
const HIGH: f32 = 800.0;

/// The row `row`'s centre.
fn centre(window: &Window, row: usize) -> Result<egui::Pos2, String> {
    Ok(window.row(row)?.center())
}

/// `button` pressed or let go at `pos`.
fn button(pos: egui::Pos2, which: egui::PointerButton, down: bool) -> egui::RawInput {
    let mut input = pointer(pos, down);
    for event in &mut input.events {
        if let egui::Event::PointerButton { button, .. } = event {
            *button = which;
        }
    }
    input
}

/// GN-89.4, GN-89.5: from the row 5, which Ctrl+Down moved the focus to, the row 4 selected,
/// each key's selection and the row it activates. Without the arms Enter would do nothing and
/// Ctrl+Space select.
#[test]
fn space_and_enter_select_and_activate_the_focused_row() -> TestResult {
    use egui::{Key, Modifiers};
    let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
    for (key, held, want, activated) in [
        (Key::Space, none, 5, vec![5]),
        (Key::Enter, none, 5, vec![5]),
        (Key::Space, ctrl, 5, vec![]),
        (Key::Space, shift, 4, vec![]),
        (Key::Enter, ctrl, 4, vec![]),
        (Key::Enter, shift, 4, vec![]),
    ] {
        let window = Window::new(GTK, Some(Selection::Row), HIGH);
        window.click(4, none)?;
        tapped(&window, ctrl, Key::ArrowDown);
        window.activated.borrow_mut().clear();
        tapped(&window, held, key);
        assert_eq!(window.selected(), [want], "{key:?} with {held:?}");
        assert_eq!(*window.activated.borrow(), activated, "{key:?}, {held:?}");
    }
    // on the selected row Ctrl+Space takes its selection away, and Space never does
    let window = Window::new(GTK, Some(Selection::Row), HIGH);
    window.click(4, none)?;
    tapped(&window, none, Key::Space);
    assert_eq!(window.selected(), [4], "Space");
    tapped(&window, ctrl, Key::Space);
    assert!(window.selected().is_empty(), "Ctrl+Space");
    Ok(())
}

/// GN-89.2: Ctrl with the other moving keys moves the focus alone, as Space then shows. Were the
/// focus not moved, Space would select the row 4 again.
#[test]
fn ctrl_moves_the_focus_alone_with_every_moving_key() -> TestResult {
    use egui::{Key, Modifiers};
    for (key, want) in [
        (Key::ArrowUp, 3),
        (Key::Home, 0),
        (Key::End, 11),
        (Key::PageDown, 11),
        (Key::PageUp, 0),
    ] {
        let window = Window::new(GTK, Some(Selection::Row), HIGH);
        window.click(4, Modifiers::NONE)?;
        tapped(&window, Modifiers::CTRL, key);
        assert_eq!(window.selected(), [4], "{key:?}");
        tapped(&window, Modifiers::NONE, Key::Space);
        assert_eq!(window.selected(), [want], "{key:?}");
    }
    Ok(())
}

/// GN-89.7: Tab and Shift+Tab select the next and the previous row, off the last and the first
/// they leave the list, and with Ctrl at once; into the list Tab goes to the selected row, with
/// none to the first and Shift+Tab to the last, which is then selected. Were Tab left to egui, it
/// would leave the list at the row 4.
#[test]
fn tab_goes_through_the_rows_of_a_list_box() -> TestResult {
    use egui::{Key, Modifiers};
    let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
    let window = Window::new(GTK, Some(Selection::Row), HIGH);
    window.click(4, none)?;
    tapped(&window, none, Key::Tab);
    assert_eq!(window.selected(), [5], "Tab");
    tapped(&window, shift, Key::Tab);
    assert_eq!(window.selected(), [4], "Shift+Tab");
    assert!(window.in_list());
    tapped(&window, ctrl, Key::ArrowDown);
    tapped(&window, ctrl, Key::Tab);
    assert_eq!(window.focused(), window.after.get(), "Ctrl+Tab leaves");
    assert_eq!(window.selected(), [4], "Ctrl+Tab");
    tapped(&window, shift, Key::Tab);
    assert!(window.in_list(), "Shift+Tab comes back");
    tapped(&window, none, Key::ArrowDown);
    assert_eq!(window.selected(), [5], "from the selected row");
    for (row, held, out) in [
        (11, none, window.after.get()),
        (0, shift, window.before.get()),
    ] {
        window.click(row, none)?;
        tapped(&window, held, Key::Tab);
        assert_eq!(window.focused(), out, "off the row {row}");
        assert_eq!(window.selected(), [row], "off the row {row}");
    }
    for (held, want) in [(none, 0), (shift, 11)] {
        let window = Window::new(GTK, Some(Selection::Row), HIGH);
        let from = if held == none {
            window.before.get()
        } else {
            window.after.get()
        };
        if let Some(from) = from {
            window.ctx.memory_mut(|m| m.request_focus(from));
        }
        window.settle(idle());
        tapped(&window, held, Key::Tab);
        assert!(window.in_list(), "{held:?}: into the list");
        assert_eq!(window.selected(), [want], "{held:?}: with none selected");
    }
    Ok(())
}

/// GN-89.7: Tab into a list whose selection the application keeps goes to the row it shows
/// selected, out of view too, and changes nothing. Were only the rows in view known, Tab would
/// select the first row in its place.
#[test]
fn tab_goes_to_an_applications_row_out_of_view() {
    use egui::{Key, Modifiers};
    let window = Window::new(GTK, None, 120.0);
    window.shown.set(Some(11));
    window.settle(idle());
    assert!(window.row(11).is_err(), "the row is out of view");
    if let Some(before) = window.before.get() {
        window.ctx.memory_mut(|memory| memory.request_focus(before));
    }
    window.settle(idle());
    tapped(&window, Modifiers::NONE, Key::Tab);
    assert!(window.in_list(), "into the list");
    assert_eq!(window.shown.get(), Some(11), "Tab");
    tapped(&window, Modifiers::NONE, Key::ArrowUp);
    assert_eq!(window.shown.get(), Some(10), "Up from it");
}

/// GN-89.8, GN-89.9: the release of a click selects, gives the focus and activates, the press
/// alone nothing; let go on another row, or dragged off and back, nothing; the other buttons
/// nothing; a press held for 3 s as a short one, other than GTK's, the model holding no time for
/// it. Were the focus given at the press, the first assertion would find it in the list.
#[test]
fn a_list_box_answers_the_release_of_the_left_button() -> TestResult {
    use egui::PointerButton::{Middle, Primary, Secondary};
    let window = Window::new(GTK, Some(Selection::Row), HIGH);
    let (at, other) = (centre(&window, 4)?, centre(&window, 7)?);
    window.settle(button(at, Primary, true));
    assert!(!window.in_list() && window.selected().is_empty(), "held");
    assert!(window.activated.borrow().is_empty(), "held");
    window.settle(button(at, Primary, false));
    assert!(window.in_list(), "the focus");
    assert_eq!(window.selected(), [4], "the release");
    assert_eq!(*window.activated.borrow(), [4]);
    window.settle(button(other, Primary, true));
    window.settle(button(at, Primary, false));
    assert_eq!(window.selected(), [4], "let go on another row");
    window.settle(button(other, Primary, true));
    window.settle(moved(at));
    window.settle(moved(other));
    window.settle(button(other, Primary, false));
    assert_eq!(window.selected(), [4], "off and back");
    for which in [Secondary, Middle] {
        let window = Window::new(GTK, Some(Selection::Row), HIGH);
        window.settle(button(at, which, true));
        window.settle(button(at, which, false));
        assert!(window.selected().is_empty(), "{which:?}");
        assert!(!window.in_list(), "{which:?}");
    }
    let held = |down, time| egui::RawInput {
        time: Some(time),
        ..button(other, Primary, down)
    };
    window.pass(held(true, 20.0));
    window.pass(held(false, 23.0));
    window.settle(idle());
    assert_eq!(window.selected(), [7], "held for 3 s");
    Ok(())
}

/// GN-89.3, GN-89.4, GN-89.6, GN-89.8: in a list of several selectable rows Ctrl, Shift and both
/// with a click, Shift with a moving key, Space, and Ctrl+A, twice, and Ctrl+Shift+A. Were the
/// clicks the table's own rule, Ctrl+Shift would do nothing; were Ctrl+A WinUI's, the second
/// would select none.
#[test]
fn several_rows_are_selected_as_gtks_list_view() -> TestResult {
    use egui::{Key, Modifiers};
    let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
    let both = Modifiers::CTRL | Modifiers::SHIFT;
    let window = Window::new(GTK, Some(Selection::Rows), HIGH);
    window.click(2, none)?;
    window.click(4, ctrl)?;
    assert_eq!(window.selected(), [2, 4], "Ctrl adds");
    window.click(4, ctrl)?;
    assert_eq!(window.selected(), [2], "and takes away");
    window.click(1, none)?;
    assert_eq!(window.selected(), [1], "a click alone");
    window.click(8, ctrl)?;
    window.click(6, shift)?;
    assert_eq!(window.selected(), [6, 7, 8], "Shift, in place of the rest");
    window.click(10, ctrl)?;
    window.click(11, both)?;
    assert_eq!(window.selected(), [6, 7, 8, 10, 11], "Ctrl and Shift");
    window.click(2, none)?;
    tapped(&window, shift, Key::ArrowDown);
    tapped(&window, shift, Key::ArrowDown);
    assert_eq!(window.selected(), [2, 3, 4], "Shift+Down twice");
    tapped(&window, both, Key::ArrowUp);
    assert_eq!(window.selected(), [2, 3], "Ctrl+Shift+Up");
    for held in [none, ctrl] {
        tapped(&window, held, Key::Space);
        assert_eq!(window.selected(), [2], "{held:?}: Space takes away");
        tapped(&window, held, Key::Space);
        assert_eq!(window.selected(), [2, 3], "{held:?}: and adds");
    }
    for _ in 0..2 {
        tapped(&window, ctrl, Key::A);
        assert_eq!(window.selected().len(), ROWS.len(), "Ctrl+A");
    }
    tapped(&window, both, Key::A);
    assert!(window.selected().is_empty(), "Ctrl+Shift+A");
    tapped(&window, shift, Key::Space);
    assert_eq!(window.selected(), [3], "Shift+Space adds");
    Ok(())
}

/// GN-89.5, GN-89.7, GN-89.8: in a list of several selectable rows the press gives the focus and
/// its row the keys, the selection comes at the release; Tab moves the focus alone and Enter
/// activates it, the selection as it was. Were the list a `GtkListBox`, the press would give no
/// focus and Tab and Enter select.
#[test]
fn a_list_views_press_takes_the_focus_and_enter_activates() -> TestResult {
    use egui::{Key, Modifiers, PointerButton::Primary};
    let window = Window::new(GTK, Some(Selection::Rows), HIGH);
    window.click(1, Modifiers::NONE)?;
    let at = centre(&window, 4)?;
    window.ctx.memory_mut(|memory| {
        if let Some(before) = window.before.get() {
            memory.request_focus(before);
        }
    });
    window.settle(idle());
    window.settle(button(at, Primary, true));
    assert!(window.in_list(), "the press gives the focus");
    assert_eq!(window.selected(), [1], "the press");
    window.settle(button(at, Primary, false));
    assert_eq!(window.selected(), [4], "the release");
    assert!(window.activated.borrow().is_empty(), "a click");
    tapped(&window, Modifiers::NONE, Key::Tab);
    tapped(&window, Modifiers::NONE, Key::Enter);
    assert_eq!(window.selected(), [4], "Tab and Enter");
    assert_eq!(*window.activated.borrow(), [5], "Enter");
    Ok(())
}

/// GN-89.9: in a list of several selectable rows the pressed row is selected at the release
/// wherever that is, and told as clicked; the other buttons select nothing. Were the release
/// left to egui, which counts no click once the pointer has gone, the row 1 would stay selected.
#[test]
fn a_list_view_selects_the_pressed_row_wherever_it_is_let_go() -> TestResult {
    use egui::PointerButton::{Middle, Primary, Secondary};
    for (which, way, want) in [
        (Primary, vec![Some(7)], 4),
        (Primary, vec![None], 4),
        (Primary, vec![None, Some(4)], 4),
        (Secondary, vec![Some(7)], 1),
        (Middle, vec![None], 1),
    ] {
        let window = Window::new(GTK, Some(Selection::Rows), HIGH);
        window.click(1, egui::Modifiers::NONE)?;
        let mut at = centre(&window, 4)?;
        window.settle(button(at, which, true));
        for to in &way {
            at = match to {
                Some(row) => centre(&window, *row)?,
                None => egui::pos2(-50.0, 20.0),
            };
            window.settle(moved(at));
        }
        assert_eq!(window.selected(), [1], "{which:?} {way:?}, held");
        window.pass(button(at, which, false));
        let clicked = window.out.borrow().clicked.map(|(row, _)| row);
        let told = (want == 4).then_some(4);
        assert_eq!(clicked, told, "{which:?} {way:?}, the click");
        window.settle(idle());
        assert_eq!(window.selected(), [want], "{which:?} {way:?}");
    }
    Ok(())
}

/// GN-89.7: the first Tab into a list of several selectable rows goes to its first row and
/// selects nothing, and Shift+Tab back to the row that had the focus. Were no row current, Enter
/// would activate none and Down go to the first.
#[test]
fn tab_goes_to_the_first_row_of_a_list_view() {
    use egui::{Key, Modifiers};
    let window = Window::new(GTK, Some(Selection::Rows), HIGH);
    if let Some(before) = window.before.get() {
        window.ctx.memory_mut(|memory| memory.request_focus(before));
    }
    window.settle(idle());
    tapped(&window, Modifiers::NONE, Key::Tab);
    assert!(window.in_list(), "into the list");
    assert!(window.selected().is_empty(), "nothing is selected by it");
    tapped(&window, Modifiers::NONE, Key::Enter);
    assert_eq!(*window.activated.borrow(), [0], "Enter");
    tapped(&window, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(window.selected(), [1], "Down");
    tapped(&window, Modifiers::CTRL, Key::Tab);
    assert_eq!(window.focused(), window.after.get(), "Ctrl+Tab leaves");
    tapped(&window, Modifiers::SHIFT, Key::Tab);
    tapped(&window, Modifiers::NONE, Key::Enter);
    assert_eq!(*window.activated.borrow(), [0, 1], "back to its row");
}

/// A button "before" and a table of [`ROWS`], one row selected at a time.
struct ColumnView {
    ctx: egui::Context,
    /// The row the application selects in the next pass.
    select: Cell<Option<usize>>,
    before: Cell<Option<egui::Id>>,
    rows: RefCell<Vec<egui::Rect>>,
    selected: RefCell<Vec<usize>>,
    activated: RefCell<Vec<usize>>,
}

impl ColumnView {
    fn new(select: Option<usize>) -> Self {
        let view = Self {
            ctx: installed_still(&patched_theme(Preset::Adwaita, GTK)),
            select: Cell::new(select),
            before: Cell::default(),
            rows: RefCell::default(),
            selected: RefCell::default(),
            activated: RefCell::default(),
        };
        view.settle(idle());
        view
    }

    fn settle(&self, input: egui::RawInput) {
        for input in [input, idle(), idle()] {
            let _ = pass(&self.ctx, input, |ui| {
                self.before.set(Some(ui.button("before").id));
                let mut table = Table::new(ui)
                    .row_count(ROWS.len())
                    .selection(Selection::Row);
                if let Some(row) = self.select.take() {
                    table = table.select(&[row]);
                }
                table.show(|builder, look| {
                    let builder = builder.sense(egui::Sense::click());
                    self.rows.borrow_mut().clear();
                    look.columns(builder, [Column::remainder()])
                        .body(|mut body| {
                            let laid = look.body(&mut body);
                            body.rows(look.row_height(), ROWS.len(), |row| {
                                let index = row.index();
                                let response = laid.row(row, false, |row| {
                                    let _ = row.col(|ui| {
                                        ui.label(text(index));
                                    });
                                });
                                self.rows.borrow_mut().push(response.rect);
                            });
                        });
                    *self.selected.borrow_mut() = look.selected_rows();
                    self.activated.borrow_mut().extend(look.activated());
                });
            });
        }
    }

    fn key(&self, key: egui::Key, held: egui::Modifiers) {
        for down in [true, false] {
            let mut input = pressed(key);
            for event in &mut input.events {
                if let egui::Event::Key {
                    pressed, modifiers, ..
                } = event
                {
                    (*pressed, *modifiers) = (down, held);
                }
            }
            self.settle(input);
        }
    }
}

/// A table follows the `GtkColumnView` where one row is selected too (GN-89.4, GN-89.5,
/// GN-89.7): Tab moves the focus alone, Ctrl+Space selects and never takes away, Enter activates.
/// Were it a list box, Tab would select and Ctrl+Space take away.
#[test]
fn a_table_of_one_selectable_row_is_a_column_view() -> TestResult {
    use egui::{Key, Modifiers};
    let view = ColumnView::new(None);
    let at = view.rows.borrow().get(2).ok_or("no row 2")?.center();
    view.settle(pointer(at, true));
    view.settle(pointer(at, false));
    assert_eq!(*view.selected.borrow(), [2], "the click");
    view.key(Key::Tab, Modifiers::NONE);
    assert_eq!(*view.selected.borrow(), [2], "Tab");
    view.key(Key::Enter, Modifiers::NONE);
    assert_eq!(*view.activated.borrow(), [3], "Enter");
    assert_eq!(*view.selected.borrow(), [2], "Enter");
    for _ in 0..2 {
        view.key(Key::Space, Modifiers::CTRL);
        assert_eq!(*view.selected.borrow(), [3], "Ctrl+Space");
    }
    Ok(())
}

/// GN-89.7: the first Tab into a table goes to its first row whatever is selected, and leaves the
/// selection. Were it to go to the selected row, as into a list box, Enter would activate the row
/// 5; with none selected no row would be current, and Enter would activate none.
#[test]
fn tab_goes_to_the_first_row_of_a_table() {
    use egui::{Key, Modifiers};
    for select in [None, Some(5)] {
        let view = ColumnView::new(select);
        let selected: Vec<usize> = select.into_iter().collect();
        if let Some(before) = view.before.get() {
            view.ctx.memory_mut(|memory| memory.request_focus(before));
        }
        view.settle(idle());
        view.key(Key::Tab, Modifiers::NONE);
        view.key(Key::Enter, Modifiers::NONE);
        assert_eq!(*view.activated.borrow(), [0], "{select:?}: Enter");
        assert_eq!(*view.selected.borrow(), selected, "{select:?}: Tab");
        view.key(Key::ArrowDown, Modifiers::NONE);
        assert_eq!(*view.selected.borrow(), [1], "{select:?}: Down");
    }
}

/// Another theme's list keeps its own rules: kde-breeze's passes Tab on and activates nothing.
#[test]
fn a_kde_list_passes_tab_on() -> TestResult {
    let window = Window {
        ctx: installed_still(&NtTheme::preset(Preset::KdeBreeze)),
        ..Window::new(GTK, Some(Selection::Row), HIGH)
    };
    window.settle(idle());
    window.click(4, egui::Modifiers::NONE)?;
    window.activated.borrow_mut().clear();
    tapped(&window, egui::Modifiers::NONE, egui::Key::Enter);
    assert!(window.activated.borrow().is_empty());
    tapped(&window, egui::Modifiers::NONE, egui::Key::Tab);
    assert_eq!(window.focused(), window.after.get());
    assert_eq!(window.selected(), [4]);
    Ok(())
}
