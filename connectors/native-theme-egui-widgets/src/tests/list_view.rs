//! [`List`]: a list view's keys and its selection (kde-more.md K271, K275, K277, K300; probe
//! Q77's rows KQ-77.1 to KQ-77.12; KQ-72.1, KQ-72.2).

use super::*;

use crate::list::{List, ListOutput};
use crate::table::Selection;
use std::cell::{Cell, RefCell};

/// The rows of the list.
const ROWS: usize = 12;

/// A window of a button "before", a list of [`ROWS`] rows and a button "after", under
/// kde-breeze dark at scale 1.
struct Window {
    ctx: egui::Context,
    mode: Cell<Option<Selection>>,
    disabled: RefCell<Vec<usize>>,
    removed: RefCell<Option<usize>>,
    count: Cell<usize>,
    out: RefCell<ListOutput>,
    buttons: RefCell<Vec<egui::Response>>,
    list: RefCell<egui::Rect>,
    /// The list's view's height: 180 points, part of the rows in view, unless set.
    high: Cell<f32>,
}

impl Window {
    fn new(mode: Option<Selection>) -> Self {
        use native_theme_egui::native_theme::MotionPreference;
        let ctx = installed_atlas(&atlas_of(&NtTheme::preset(Preset::KdeBreeze), |ctx| {
            ctx.with_motion(MotionPreference::Reduced)
        }));
        ctx.set_theme(egui::Theme::Dark);
        let mut window = Self {
            ctx,
            mode: Cell::new(mode),
            disabled: RefCell::new(Vec::new()),
            removed: RefCell::new(None),
            count: Cell::new(ROWS),
            out: RefCell::new(ListOutput::default()),
            buttons: RefCell::new(Vec::new()),
            list: RefCell::new(egui::Rect::NOTHING),
            high: Cell::new(180.0),
        };
        window.settle(idle());
        window
    }

    fn pass(&mut self, input: egui::RawInput) {
        self.buttons.borrow_mut().clear();
        let removed = self.removed.take();
        let _ = pass(&self.ctx, input, |ui| {
            self.buttons.borrow_mut().push(ui.button("before"));
            let mut list = List::new(ui)
                .height(self.high.get())
                .disabled(&self.disabled.borrow());
            if let Some(mode) = self.mode.get() {
                list = list.selection(mode);
            }
            if let Some(at) = removed {
                list = list.rows_removed(at, 1);
            }
            let out = list.show(self.count.get(), |ui, row| {
                ui.label(format!("Row {row}"));
            });
            if let Some(all) = out
                .rows
                .iter()
                .map(|(_, r)| r.rect)
                .reduce(|a, b| a.union(b))
            {
                *self.list.borrow_mut() = all;
            }
            *self.out.borrow_mut() = out;
            self.buttons.borrow_mut().push(ui.button("after"));
        });
    }

    /// A pass with `input`, then three idle ones.
    fn settle(&mut self, input: egui::RawInput) {
        self.pass(input);
        for _ in 0..3 {
            self.pass(idle());
        }
    }

    fn key(&mut self, key: egui::Key) {
        self.key_with(egui::Modifiers::NONE, key);
    }

    fn key_with(&mut self, modifiers: egui::Modifiers, key: egui::Key) {
        let mut input = pressed(key);
        if let Some(egui::Event::Key { modifiers: m, .. }) = input.events.first_mut() {
            *m = modifiers;
        }
        input
            .events
            .insert(0, egui::Event::ModifiersChanged(modifiers));
        self.pass(input);
        let mut input = idle();
        input
            .events
            .push(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        self.settle(input);
    }

    /// The rectangle of row `row` as the last pass laid it.
    fn row(&self, row: usize) -> Result<egui::Rect, String> {
        let out = self.out.borrow();
        let laid = out.rows.iter().find(|(i, _)| *i == row);
        laid.map(|(_, r)| r.rect)
            .ok_or_else(|| format!("row {row} not laid"))
    }

    /// A click on row `row` with `modifiers` held.
    fn click(&mut self, row: usize, modifiers: egui::Modifiers) -> TestResult {
        let at = self.row(row)?.center();
        for down in [true, false] {
            let mut input = pointer(at, down);
            for event in &mut input.events {
                if let egui::Event::PointerButton { modifiers: m, .. } = event {
                    *m = modifiers;
                }
            }
            if down {
                input
                    .events
                    .insert(0, egui::Event::ModifiersChanged(modifiers));
            }
            self.pass(input);
        }
        let mut input = idle();
        input
            .events
            .push(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        self.settle(input);
        Ok(())
    }

    /// The focus on the button "before" (0) or "after" (1).
    fn focus_button(&mut self, index: usize) -> TestResult {
        let id = self.buttons.borrow().get(index).ok_or("no button")?.id;
        self.ctx.memory_mut(|m| m.request_focus(id));
        self.settle(idle());
        Ok(())
    }

    fn focused_button(&self) -> Option<usize> {
        let held = self.ctx.memory(|m| m.focused())?;
        self.buttons.borrow().iter().position(|b| b.id == held)
    }

    fn selected(&self) -> Vec<usize> {
        self.out.borrow().selected.clone()
    }
}

/// A list keeping one row at a time: the Tab in makes row 0 current, Space selects it (K274
/// (1)), Down and Up move the selection, Home and End go to the first and the last row, and
/// PageDown and PageUp a page.
#[test]
fn one_row_at_a_time_takes_a_lists_keys() -> TestResult {
    use egui::Key;
    let mut window = Window::new(Some(Selection::Row));
    assert!(window.out.borrow().keeps_selection, "the list keeps it");
    window.focus_button(0)?;
    window.key(Key::Tab);
    assert_eq!(window.focused_button(), None, "the Tab into the list");
    assert_eq!(
        window.selected(),
        [] as [usize; 0],
        "the Tab selects nothing"
    );
    window.key(Key::Space);
    assert_eq!(window.selected(), [0], "Space");
    window.key(Key::ArrowDown);
    assert_eq!(window.selected(), [1], "Down");
    window.key(Key::End);
    assert_eq!(window.selected(), [ROWS - 1], "End");
    window.key(Key::Home);
    assert_eq!(window.selected(), [0], "Home");
    window.key(Key::PageDown);
    let page = window.selected();
    assert!(
        page.first().is_some_and(|row| *row > 1 && *row < ROWS - 1),
        "PageDown a page: {page:?}"
    );
    window.key(Key::PageUp);
    assert_eq!(window.selected(), [0], "PageUp back");
    Ok(())
}

/// K271 (5), K275 (2): a list takes no Tab: Tab and Shift+Tab pass the focus on, from a
/// current row too.
#[test]
fn tab_passes_the_focus_on() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Row));
    window.click(3, M::NONE)?;
    assert_eq!(window.selected(), [3]);
    window.key(Key::Tab);
    assert_eq!(window.focused_button(), Some(1), "Tab to after");
    window.click(3, M::NONE)?;
    window.key_with(M::SHIFT, Key::Tab);
    assert_eq!(window.focused_button(), Some(0), "Shift+Tab to before");
    assert_eq!(window.selected(), [3], "the selection kept");
    Ok(())
}

/// K275 (2), K277: Home, End, PageDown and PageUp do nothing where their row is disabled,
/// from a disabled current row too; Down passes over a disabled row.
#[test]
fn a_disabled_target_stops_the_lists_jumps() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Row));
    // every row in view, so that the list knows the disabled rows, as it learns them laid
    window.high.set(480.0);
    window.disabled.borrow_mut().extend([0, ROWS - 1, 6]);
    window.settle(idle());
    window.click(5, M::NONE)?;
    assert_eq!(window.selected(), [5]);
    for key in [Key::Home, Key::End] {
        window.key(key);
        assert_eq!(window.selected(), [5], "{key:?} onto a disabled row");
    }
    window.key(Key::ArrowDown);
    assert_eq!(window.selected(), [7], "Down passes over row 6");
    window.key(Key::ArrowUp);
    assert_eq!(window.selected(), [5], "Up passes over row 6");
    Ok(())
}

/// Review AV, M1 (K275 (2), KQ-77.12): a scrolling list knows the disabled rows it is given
/// before it lays them: Down from the last row laid passes over the two disabled rows after it,
/// the second not laid when the Down comes (the scroll that shows the last row whole lays part
/// of the first: review AW, MINOR 3), End onto the disabled last row does nothing, and Ctrl+A
/// leaves the three out.
#[test]
fn a_scrolling_list_knows_its_disabled_rows_out_of_view() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Rows));
    window.high.set(100.0);
    window.settle(idle());
    let last = window
        .out
        .borrow()
        .rows
        .iter()
        .map(|(row, _)| *row)
        .max()
        .ok_or("no row laid")?;
    let (dead, unlaid) = (last + 1, last + 2);
    assert!(unlaid + 1 < ROWS - 1, "the list scrolls: {last} laid last");
    window
        .disabled
        .borrow_mut()
        .extend([dead, unlaid, ROWS - 1]);
    window.settle(idle());
    assert!(window.row(dead).is_err(), "row {dead} out of view");
    window.click(0, M::NONE)?;
    for _ in 0..last {
        window.key(Key::ArrowDown);
    }
    assert_eq!(window.selected(), [last], "Down to the last row laid");
    // the Down's pass lays what the pass before it laid: the second disabled row is not among
    // them
    assert!(
        window.row(unlaid).is_err(),
        "row {unlaid} not laid before the Down"
    );
    window.key(Key::ArrowDown);
    let next = unlaid + 1;
    assert_eq!(
        window.selected(),
        [next],
        "Down passes over {dead} and {unlaid}"
    );
    window.key(Key::End);
    assert_eq!(window.selected(), [next], "End onto the disabled row");
    window.key_with(M::CTRL, Key::A);
    let enabled: Vec<usize> = (0..ROWS)
        .filter(|row| ![dead, unlaid, ROWS - 1].contains(row))
        .collect();
    assert_eq!(window.selected(), enabled, "Ctrl+A");
    Ok(())
}

/// KQ-77.1, KQ-77.3, KQ-77.12: a list keeping several rows: a Ctrl+click adds, Shift+Down
/// extends from the anchor, Ctrl+Space turns the current row over, Ctrl+A selects every row,
/// a plain Down its row alone.
#[test]
fn several_rows_extend_and_turn_over() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Rows));
    window.click(2, M::NONE)?;
    window.click(5, M::CTRL)?;
    assert_eq!(window.selected(), [2, 5], "a Ctrl+click adds");
    window.key_with(M::SHIFT, Key::ArrowDown);
    assert_eq!(window.selected(), [2, 5, 6], "Shift+Down from row 5");
    window.key_with(M::CTRL, Key::Space);
    assert_eq!(window.selected(), [2, 5], "Ctrl+Space");
    window.key_with(M::CTRL, Key::A);
    assert_eq!(window.selected(), (0..ROWS).collect::<Vec<_>>(), "Ctrl+A");
    window.key(Key::ArrowDown);
    assert_eq!(window.selected(), [7], "Down: its row alone");
    Ok(())
}

/// A column-selecting mode selects rows in a list, as its row mode.
#[test]
fn a_column_mode_selects_rows() -> TestResult {
    use egui::Modifiers as M;
    let mut window = Window::new(Some(Selection::Columns));
    window.click(2, M::NONE)?;
    window.click(4, M::CTRL)?;
    assert_eq!(window.selected(), [2, 4], "as Rows");
    Ok(())
}

/// KQ-65.3 (kde-more.md K1184): a list that selects nothing moves its current row and selects none; the Menu key
/// asks for the menu at the current row's centre (K300, KQ-72.1).
#[test]
fn a_list_that_selects_nothing_still_moves_and_asks_for_its_menu() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Nothing));
    window.click(2, M::NONE)?;
    window.key(Key::ArrowDown);
    assert_eq!(window.selected(), [] as [usize; 0], "nothing selected");
    window.pass(pressed(Key::Menu));
    let point = window.out.borrow().menu_key_point.ok_or("no point")?;
    let row = window.row(3)?;
    let middle = |low: f32, high: f32| (0.5 * (low + high - 1.0)).floor();
    assert_eq!(
        point,
        egui::pos2(
            middle(row.left(), row.right()),
            middle(row.top(), row.bottom())
        ),
        "row 3's centre"
    );
    Ok(())
}

/// KQ-77.5: several rows selected, the current row removed, the row above is current and
/// unselected; one row at a time, the next row is current and selected (K275 (7)).
#[test]
fn removing_the_current_row() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Rows));
    window.click(2, M::NONE)?;
    window.click(5, M::CTRL)?;
    *window.removed.borrow_mut() = Some(5);
    window.count.set(ROWS - 1);
    window.settle(idle());
    assert_eq!(window.selected(), [2], "row 5 gone, row 4 not selected");
    window.key(Key::ArrowDown);
    assert_eq!(window.selected(), [5], "Down from row 4: its row alone");
    let mut window = Window::new(Some(Selection::Row));
    window.click(5, M::NONE)?;
    *window.removed.borrow_mut() = Some(5);
    window.count.set(ROWS - 1);
    window.settle(idle());
    assert_eq!(window.selected(), [5], "the next row selected");
    Ok(())
}

/// Without a selection the list reports its rows' clicks and draws the rows it is given.
#[test]
fn without_a_selection_the_application_selects() -> TestResult {
    let mut window = Window::new(None);
    assert!(!window.out.borrow().keeps_selection);
    let at = window.row(4)?.center();
    window.pass(pointer(at, true));
    window.pass(pointer(at, false));
    assert_eq!(
        window.out.borrow().clicked,
        Some((4, false)),
        "row 4 clicked"
    );
    Ok(())
}
