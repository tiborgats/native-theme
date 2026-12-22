//! E7: a table's current item, its ring and its keys (kde-more.md K267, K271).

use super::*;

use super::pixels::Picture;
use crate::reads;
use crate::table::{self as tables, Rows, Table};
use native_theme_egui::native_theme::{ListKind, ListQuery, ListVariant, WidgetState as S};
use std::cell::RefCell;

/// The rows and the cells of a row in K271's `QTableWidget`.
const ROWS: usize = 5;
const COLUMNS: usize = 3;

/// A window of a button "before", a table of [`ROWS`] rows of [`COLUMNS`] cells under a
/// header that senses clicks, with room under its rows, and a button "after", under kde-breeze
/// dark at scale 1, as K271 laid it; the application selects one row, the one clicked, and a
/// Ctrl+click on the selected row clears the selection.
struct Window {
    ctx: egui::Context,
    selected: RefCell<Option<usize>>,
    cells: RefCell<Vec<Vec<egui::Response>>>,
    titles: RefCell<Vec<egui::Rect>>,
    buttons: RefCell<Vec<egui::Response>>,
    table: RefCell<egui::Rect>,
    /// Whether the next pass lays its rows anew ([`Table::rows_replaced`]).
    replaced: std::cell::Cell<bool>,
    out: egui::FullOutput,
}

impl Window {
    fn new() -> Self {
        Self::with(|ctx| ctx)
    }

    /// From right to left.
    fn rtl() -> Self {
        use native_theme_egui::native_theme::Direction;
        Self::with(|ctx| ctx.with_direction(Direction::Rtl))
    }

    fn with(adjust: impl Fn(ThemeContext) -> ThemeContext) -> Self {
        use native_theme_egui::native_theme::MotionPreference;
        let theme = NtTheme::preset(Preset::KdeBreeze);
        let ctx = installed_atlas(&atlas_of(&theme, |ctx| {
            adjust(ctx.with_motion(MotionPreference::Reduced))
        }));
        ctx.set_theme(egui::Theme::Dark);
        let mut window = Self {
            ctx,
            selected: RefCell::new(None),
            cells: RefCell::new(Vec::new()),
            titles: RefCell::new(Vec::new()),
            buttons: RefCell::new(Vec::new()),
            table: RefCell::new(egui::Rect::NOTHING),
            replaced: std::cell::Cell::new(false),
            out: egui::FullOutput::default(),
        };
        window.settle(idle());
        window
    }

    /// One pass with `input`.
    fn pass(&mut self, input: egui::RawInput) {
        self.cells.borrow_mut().clear();
        self.titles.borrow_mut().clear();
        self.buttons.borrow_mut().clear();
        let replaced = self.replaced.replace(false);
        self.out = pass(&self.ctx, input, |ui| {
            let ctrl = ui.input(|i| i.modifiers.ctrl);
            self.buttons.borrow_mut().push(ui.button("before"));
            let shown = ui.scope(|ui| {
                let table = Table::new(ui).row_count(ROWS).rows_replaced(replaced);
                table.show(|builder, look| {
                    let builder = builder
                        .sense(egui::Sense::click())
                        .auto_shrink(false)
                        .min_scrolled_height(220.0)
                        .max_scroll_height(220.0);
                    look.columns(builder, [tables::Column::exact(80.0); COLUMNS])
                        .header(look.header_height(), |mut row| {
                            let mut titles = Vec::new();
                            look.each_col(&mut row, COLUMNS, |row, j| {
                                titles.push((j, look.title(row, &format!("{j}"), None).rect));
                            });
                            titles.sort_by_key(|&(j, _)| j);
                            let titles = titles.into_iter().map(|(_, rect)| rect);
                            self.titles.borrow_mut().extend(titles);
                        })
                        .body(|mut body| {
                            let rows: Rows<'_> = look.body(&mut body);
                            for i in 0..ROWS {
                                body.row(look.row_height(), |row| {
                                    let chosen = *self.selected.borrow() == Some(i);
                                    let mut cells = Vec::new();
                                    let response = rows.row(row, chosen, |row| {
                                        look.each_col(row, COLUMNS, |row, j| {
                                            let (_, cell) = row.col(|ui| {
                                                ui.label(format!("{i}, {j}"));
                                            });
                                            cells.push((j, cell));
                                        });
                                    });
                                    cells.sort_by_key(|(j, _)| *j);
                                    let cells = cells.into_iter().map(|(_, cell)| cell).collect();
                                    self.cells.borrow_mut().push(cells);
                                    if response.clicked() {
                                        let mut selected = self.selected.borrow_mut();
                                        *selected = if ctrl && *selected == Some(i) {
                                            None
                                        } else {
                                            Some(i)
                                        };
                                    }
                                });
                            }
                        });
                });
            });
            *self.table.borrow_mut() = shown.response.rect;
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
        self.settle(pressed(key));
    }

    fn shift_tab(&mut self) {
        self.key_with(egui::Modifiers::SHIFT, egui::Key::Tab);
    }

    /// `key` with `modifiers` held through the pass it is pressed in.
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

    /// A click on the header section of `column`.
    fn click_title(&mut self, column: usize) -> TestResult {
        let title = self.titles.borrow().get(column).copied();
        self.click_at(title.ok_or("no title")?.center(), false);
        Ok(())
    }

    /// The focus on a cell of the table (none on "before" or "after").
    fn table_focused(&self) -> bool {
        let held = self.ctx.memory(|m| m.focused());
        held.is_some() && !self.buttons.borrow().iter().any(|b| Some(b.id) == held)
    }

    /// A click at `at`, Ctrl held where `ctrl`.
    fn click_at(&mut self, at: egui::Pos2, ctrl: bool) {
        let modifiers = if ctrl {
            egui::Modifiers::CTRL
        } else {
            egui::Modifiers::NONE
        };
        for pressed in [true, false] {
            let mut input = pointer(at, pressed);
            for event in &mut input.events {
                if let egui::Event::PointerButton { modifiers: m, .. } = event {
                    *m = modifiers;
                }
            }
            if pressed {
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
    }

    fn cell(&self, row: usize, column: usize) -> Result<egui::Rect, String> {
        let cells = self.cells.borrow();
        let cell = cells.get(row).and_then(|cells| cells.get(column));
        cell.map(|cell| cell.rect)
            .ok_or_else(|| format!("no cell ({row}, {column})"))
    }

    fn click_cell(&mut self, row: usize, column: usize, ctrl: bool) -> TestResult {
        let at = self.cell(row, column)?.center();
        self.click_at(at, ctrl);
        Ok(())
    }

    /// The focus on the button "before" (0) or "after" (1), as a Tab or Shift+Tab gives it
    /// (egui's button takes none at a click).
    fn focus_button(&mut self, index: usize) -> TestResult {
        let id = self.buttons.borrow().get(index).ok_or("no button")?.id;
        self.ctx.memory_mut(|m| m.request_focus(id));
        self.settle(idle());
        assert_eq!(self.ctx.memory(|m| m.focused()), Some(id));
        Ok(())
    }

    /// A click in the room under the rows.
    fn click_empty(&mut self) -> TestResult {
        let last = self.cell(ROWS - 1, 0)?;
        let table = *self.table.borrow();
        let at = egui::pos2(last.center().x, 0.5 * (last.bottom() + table.bottom()));
        assert!(
            at.y > last.bottom() + 10.0,
            "room under the rows: {table:?}"
        );
        self.click_at(at, false);
        Ok(())
    }

    /// Passes with the window inactive, then active again.
    fn away_and_back(&mut self) {
        let away = egui::RawInput {
            focused: false,
            ..Default::default()
        };
        for _ in 0..3 {
            self.pass(away.clone());
        }
        self.settle(idle());
    }

    /// The window inactive.
    fn away(&mut self) {
        let away = egui::RawInput {
            focused: false,
            ..Default::default()
        };
        for _ in 0..3 {
            self.pass(away.clone());
        }
    }

    fn selected(&self) -> Option<usize> {
        *self.selected.borrow()
    }

    /// The cells ringed in K267's line, #23262a 2 inside the cell's left side and its right,
    /// at its middle, the column inside it not.
    fn ringed(&self) -> Result<Vec<(usize, usize)>, String> {
        let ring = egui::Color32::from_rgb(0x23, 0x26, 0x2a);
        let picture = Picture::of(&self.ctx, self.out.shapes.clone());
        let ground = egui::Color32::BLACK;
        let mut ringed = Vec::new();
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                let cell = self.cell(row, column)?;
                let y = cell.center().y;
                let at = |x: f32| picture.at(ground, egui::pos2(x, y));
                let left = at(cell.left() + 2.5);
                let right = at(cell.right() - 2.5);
                if left == ring || right == ring {
                    assert_ne!(at(cell.left() + 3.5), ring, "the line 1 px wide");
                    assert_eq!((left, right), (ring, ring), "({row}, {column}): both sides");
                    ringed.push((row, column));
                }
            }
        }
        Ok(ringed)
    }

    /// The current item where it is not selected: the selection cleared by the application,
    /// the ringed cell read, and the selection put back.
    fn current(&mut self) -> Result<Vec<(usize, usize)>, String> {
        let selected = self.selected.replace(None);
        self.settle(idle());
        let ringed = self.ringed();
        *self.selected.borrow_mut() = selected;
        self.settle(idle());
        ringed
    }
}

/// K267: kde-breeze dark rings the current item in `list.item_focus`'s 1 px #23262a line.
#[test]
fn the_ring_is_k267s() -> TestResult {
    let dark = NtTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let query = ListQuery::new(S::FOCUSED).variant(ListKind {
        variant: ListVariant::Table,
        alternate: false,
    });
    let ring = reads::stroke_color_of(&dark.list.item_focus(query)).ok_or("no line")?;
    assert_eq!(ring, egui::Color32::from_rgb(0x23, 0x26, 0x2a));
    assert_eq!(
        reads::stroke_width_of(&dark.list.item_focus(query)),
        Some(1.0)
    );
    Ok(())
}

/// K271 (1): the view taking the focus by Tab, by Shift+Tab (the first cell too, not the
/// last) or by the program, with no current item, makes the first row's first cell current,
/// unselected, and rings it.
#[test]
fn the_focus_given_makes_the_first_cell_current() -> TestResult {
    let mut window = Window::new();
    window.focus_button(0)?;
    window.key(egui::Key::Tab);
    assert_eq!(window.ringed()?, [(0, 0)], "Tab");
    assert_eq!(window.selected(), None);

    let mut window = Window::new();
    window.focus_button(1)?;
    window.shift_tab();
    assert_eq!(window.ringed()?, [(0, 0)], "Shift+Tab");
    assert_eq!(window.selected(), None);

    let mut window = Window::new();
    let cell = window
        .cells
        .borrow()
        .get(3)
        .and_then(|cells| cells.get(1))
        .ok_or("a cell")?
        .id;
    window.ctx.memory_mut(|m| m.request_focus(cell));
    window.settle(idle());
    assert_eq!(window.ringed()?, [(0, 0)], "the program");
    assert_eq!(window.selected(), None);
    Ok(())
}

/// K271 (1): a click under the rows gives the view the focus with no current item and no ring;
/// the window left and activated again makes the first cell current, ringed.
#[test]
fn a_click_under_the_rows_leaves_none_current_until_the_window_comes_back() -> TestResult {
    let mut window = Window::new();
    window.click_empty()?;
    assert!(window.ringed()?.is_empty());
    assert_eq!(window.selected(), None);
    window.away_and_back();
    assert_eq!(window.ringed()?, [(0, 0)]);
    assert_eq!(window.selected(), None);
    Ok(())
}

/// K267: the ring is drawn only while the view holds the focus in an active window, and not on
/// a selected item.
#[test]
fn the_ring_needs_the_focus_and_an_unselected_item() -> TestResult {
    let mut window = Window::new();
    window.focus_button(0)?;
    window.key(egui::Key::Tab);
    assert_eq!(window.ringed()?, [(0, 0)]);
    window.away();
    assert!(window.ringed()?.is_empty(), "the window inactive");
    window.settle(idle());
    assert_eq!(window.ringed()?, [(0, 0)], "the window back");
    window.key(egui::Key::Space);
    assert_eq!(window.selected(), Some(0), "Space chooses the current row");
    assert!(window.ringed()?.is_empty(), "the row selected");
    Ok(())
}

/// K271 (3): a click makes the cell current and its row selected, with no ring; the selection
/// cleared, by a Ctrl+click or by the application, keeps the cell current and rings it, a
/// cell, not the row; the focus leaving takes the ring and keeps the item, and a Tab back rings
/// it again; Down moves from it.
#[test]
fn the_current_item_outlives_its_selection_and_the_focus() -> TestResult {
    let mut window = Window::new();
    window.click_cell(2, 1, false)?;
    assert_eq!(window.selected(), Some(2));
    assert!(window.ringed()?.is_empty(), "selected");
    window.click_cell(2, 1, true)?;
    assert_eq!(window.selected(), None, "the Ctrl+click");
    assert_eq!(window.ringed()?, [(2, 1)], "the cell, not the row");
    window.focus_button(0)?;
    assert!(window.ringed()?.is_empty(), "the focus gone");
    window.key(egui::Key::Tab);
    assert_eq!(window.ringed()?, [(2, 1)], "the Tab back");
    window.key(egui::Key::ArrowDown);
    assert_eq!(window.selected(), Some(3));
    assert_eq!(window.current()?, [(3, 1)]);

    let mut window = Window::new();
    window.click_cell(1, 2, false)?;
    window.selected.replace(None);
    window.settle(idle());
    assert_eq!(window.ringed()?, [(1, 2)], "cleared by the application");
    Ok(())
}

/// K271 (2), (4): one key right after the Tab, from the first cell current and unselected.
#[test]
fn the_keys_move_from_the_current_item() -> TestResult {
    use egui::Key;
    for (key, selected, current) in [
        (Key::ArrowDown, Some(1), (1, 0)),
        (Key::ArrowUp, None, (0, 0)),
        (Key::Home, None, (0, 0)),
        (Key::End, Some(0), (0, 2)),
        (Key::PageDown, Some(4), (4, 0)),
        (Key::ArrowRight, Some(0), (0, 1)),
        (Key::ArrowLeft, None, (0, 0)),
        (Key::Space, Some(0), (0, 0)),
    ] {
        let mut window = Window::new();
        window.focus_button(0)?;
        window.key(Key::Tab);
        window.key(key);
        assert_eq!(window.selected(), selected, "{key:?}");
        if selected.is_none() {
            assert_eq!(window.ringed()?, [current], "{key:?}: unchanged, ringed");
        } else {
            assert!(window.ringed()?.is_empty(), "{key:?}: selected");
        }
        assert_eq!(window.current()?, [current], "{key:?}");
    }
    Ok(())
}

/// K271 (6): with no current item, a click under the rows having given the focus, every moving
/// key makes the first cell current and selects its row; Space does nothing.
#[test]
fn with_none_current_a_key_chooses_the_first_cell() -> TestResult {
    use egui::Key;
    for key in [
        Key::ArrowDown,
        Key::ArrowUp,
        Key::Home,
        Key::End,
        Key::PageDown,
        Key::ArrowRight,
        Key::ArrowLeft,
        Key::Space,
    ] {
        let mut window = Window::new();
        window.click_empty()?;
        window.key(key);
        if key == Key::Space {
            assert_eq!(window.selected(), None, "Space");
            assert!(window.ringed()?.is_empty(), "Space");
            continue;
        }
        assert_eq!(window.selected(), Some(0), "{key:?}");
        assert_eq!(window.current()?, [(0, 0)], "{key:?}");
    }
    Ok(())
}

/// K271 (5): the table keeps Tab: Tab and Shift+Tab move the current cell along the rows, from
/// a row's last cell to the next row's first and from the last cell to the first, each
/// choosing its row, the focus kept in the table; Ctrl+Tab and Ctrl+Shift+Tab move it alike
/// and choose nothing.
#[test]
fn tab_moves_the_current_cell_along_the_rows() -> TestResult {
    use egui::{Key, Modifiers};
    let ctrl_shift = Modifiers {
        ctrl: true,
        shift: true,
        ..Modifiers::NONE
    };
    let mut window = Window::new();
    window.click_cell(2, 0, false)?;
    for (modifiers, selected, current) in [
        (Modifiers::NONE, 2, (2, 1)),
        (Modifiers::NONE, 2, (2, 2)),
        (Modifiers::SHIFT, 2, (2, 1)),
        (Modifiers::NONE, 2, (2, 2)),
        (Modifiers::NONE, 3, (3, 0)),
        (Modifiers::SHIFT, 2, (2, 2)),
    ] {
        window.key_with(modifiers, Key::Tab);
        assert!(
            window.table_focused(),
            "{modifiers:?} {current:?}: the focus kept"
        );
        assert_eq!(window.selected(), Some(selected), "{current:?}");
        assert_eq!(window.current()?, [current], "{modifiers:?}");
    }
    window.click_cell(4, 2, false)?;
    window.key(Key::Tab);
    assert_eq!(
        window.selected(),
        Some(0),
        "from the last cell to the first"
    );
    assert_eq!(window.current()?, [(0, 0)]);
    window.key_with(Modifiers::SHIFT, Key::Tab);
    assert_eq!(window.selected(), Some(4), "and back");
    assert_eq!(window.current()?, [(4, 2)]);

    let mut window = Window::new();
    window.click_cell(1, 2, false)?;
    window.key_with(Modifiers::CTRL, Key::Tab);
    assert_eq!(window.selected(), Some(1), "Ctrl+Tab chooses nothing");
    assert_eq!(window.ringed()?, [(2, 0)], "Ctrl+Tab");
    window.key_with(ctrl_shift, Key::Tab);
    assert_eq!(window.selected(), Some(1), "Ctrl+Shift+Tab chooses nothing");
    assert_eq!(window.current()?, [(1, 2)], "Ctrl+Shift+Tab");
    Ok(())
}

/// K271 (2), K273 (4): Ctrl+Space chooses the current row with Ctrl held, which the
/// application turns the selection of over: the selected current item deselected stays current
/// and is ringed, and a second Ctrl+Space selects it again; with none current it does nothing.
#[test]
fn ctrl_space_turns_the_current_rows_selection_over() -> TestResult {
    use egui::{Key, Modifiers};
    let mut window = Window::new();
    window.click_cell(2, 1, false)?;
    window.key_with(Modifiers::CTRL, Key::Space);
    assert_eq!(window.selected(), None, "deselected");
    assert_eq!(window.ringed()?, [(2, 1)], "kept current, ringed");
    assert!(window.table_focused());
    window.key_with(Modifiers::CTRL, Key::Space);
    assert_eq!(window.selected(), Some(2), "selected again");
    assert!(window.ringed()?.is_empty());

    let mut window = Window::new();
    window.click_empty()?;
    window.key_with(Modifiers::CTRL, Key::Space);
    assert_eq!(window.selected(), None, "none current");
    assert!(window.ringed()?.is_empty());
    Ok(())
}

/// K273 (1): a press on a header section gives the view the focus and makes its column's first
/// cell current (the table selects no column, so the cell stays unselected); Down then chooses
/// the cell below.
#[test]
fn a_press_on_a_header_section_makes_its_first_cell_current() -> TestResult {
    for column in [0, 1] {
        let mut window = Window::new();
        window.click_title(column)?;
        assert!(window.table_focused(), "the view focused");
        assert_eq!(window.selected(), None);
        assert_eq!(window.ringed()?, [(0, column)], "section {column}");
        window.key(egui::Key::ArrowDown);
        assert_eq!(window.selected(), Some(1), "Down");
        assert_eq!(window.current()?, [(1, column)]);
    }
    Ok(())
}

/// K273 (3): from right to left the keys follow the screen: after the Tab, Right changes
/// nothing and Left goes to column 1, Right back to column 0; End goes to the last column,
/// Home to column 0.
#[test]
fn right_to_left_the_arrows_follow_the_screen() -> TestResult {
    use egui::Key;
    let mut window = Window::rtl();
    let (first, second) = (window.cell(0, 0)?, window.cell(0, 1)?);
    assert!(first.left() > second.left(), "column 0 at the right");
    window.focus_button(0)?;
    window.key(Key::Tab);
    window.key(Key::ArrowRight);
    assert_eq!(window.selected(), None, "Right first changes nothing");
    assert_eq!(window.ringed()?, [(0, 0)]);
    for (key, current) in [
        (Key::ArrowLeft, (0, 1)),
        (Key::ArrowRight, (0, 0)),
        (Key::End, (0, 2)),
        (Key::Home, (0, 0)),
    ] {
        window.key(key);
        assert_eq!(window.selected(), Some(0), "{key:?}");
        assert_eq!(window.current()?, [current], "{key:?}");
    }
    Ok(())
}

/// K273 (5): the rows replaced leave no current item and no ring, the view keeping the focus;
/// Down then chooses the first row.
#[test]
fn rows_replaced_leave_none_current() -> TestResult {
    let mut window = Window::new();
    window.focus_button(0)?;
    window.key(egui::Key::Tab);
    window.key(egui::Key::ArrowDown);
    window.key(egui::Key::ArrowDown);
    window.selected.replace(None);
    window.replaced.set(true);
    window.settle(idle());
    assert!(window.table_focused(), "the focus kept");
    assert!(window.ringed()?.is_empty(), "none current");
    window.key(egui::Key::ArrowDown);
    assert_eq!(window.selected(), Some(0));
    assert_eq!(window.current()?, [(0, 0)]);
    Ok(())
}
