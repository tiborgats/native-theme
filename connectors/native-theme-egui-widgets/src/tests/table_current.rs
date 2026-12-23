//! E7: a table's current item, its ring and its keys (kde-more.md K267, K271).

use super::*;

use super::pixels::Picture;
use crate::reads;
use crate::table::egui_extras::TableRow;
use crate::table::{self as tables, Rows, Table};
use native_theme_egui::native_theme::{ListKind, ListQuery, ListVariant, WidgetState as S};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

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
    /// The cells laid in the last pass, by their row.
    cells: RefCell<BTreeMap<usize, Vec<egui::Response>>>,
    titles: RefCell<Vec<egui::Rect>>,
    buttons: RefCell<Vec<egui::Response>>,
    table: RefCell<egui::Rect>,
    /// How many rows the data holds, and its key ([`Table::rows_key`]).
    data: Cell<(usize, u64)>,
    /// Whether the body lays the rows in view alone (`TableBody::rows`).
    lazy: bool,
    /// Whether a label stands before the table.
    label: Cell<bool>,
    /// The row laid disabled ([`Rows::disabled_row`]).
    disabled: Cell<Option<usize>>,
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

    /// A table of `rows` rows, its body laying those in view alone where `lazy`.
    fn of(rows: usize, lazy: bool) -> Self {
        Self::made(|ctx| ctx, rows, lazy)
    }

    fn with(adjust: impl Fn(ThemeContext) -> ThemeContext) -> Self {
        Self::made(adjust, ROWS, false)
    }

    fn made(adjust: impl Fn(ThemeContext) -> ThemeContext, rows: usize, lazy: bool) -> Self {
        use native_theme_egui::native_theme::MotionPreference;
        let theme = NtTheme::preset(Preset::KdeBreeze);
        let ctx = installed_atlas(&atlas_of(&theme, |ctx| {
            adjust(ctx.with_motion(MotionPreference::Reduced))
        }));
        ctx.set_theme(egui::Theme::Dark);
        let mut window = Self {
            ctx,
            selected: RefCell::new(None),
            cells: RefCell::new(BTreeMap::new()),
            titles: RefCell::new(Vec::new()),
            buttons: RefCell::new(Vec::new()),
            table: RefCell::new(egui::Rect::NOTHING),
            data: Cell::new((rows, 0)),
            lazy,
            label: Cell::new(false),
            disabled: Cell::new(None),
            out: egui::FullOutput::default(),
        };
        window.settle(idle());
        window
    }

    /// The data replaced by `rows` rows ([`Table::rows_key`]).
    fn replace(&mut self, rows: usize) {
        let (_, key) = self.data.get();
        self.data.set((rows, key.wrapping_add(1)));
        self.settle(idle());
    }

    /// The highest row laid in the last pass.
    fn last_laid(&self) -> Option<usize> {
        self.cells.borrow().keys().next_back().copied()
    }

    /// One pass with `input`.
    fn pass(&mut self, input: egui::RawInput) {
        self.cells.borrow_mut().clear();
        self.titles.borrow_mut().clear();
        self.buttons.borrow_mut().clear();
        let (count, key) = self.data.get();
        self.out = pass(&self.ctx, input, |ui| {
            let ctrl = ui.input(|i| i.modifiers.ctrl);
            self.buttons.borrow_mut().push(ui.button("before"));
            if self.label.get() {
                ui.label("a label before the table");
            }
            let shown = ui.scope(|ui| {
                let table = Table::new(ui).row_count(count).rows_key(key);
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
                            let height = look.row_height();
                            if self.lazy {
                                body.rows(height, count, |row| self.row(&rows, look, row, ctrl));
                            } else {
                                for _ in 0..count {
                                    body.row(height, |row| self.row(&rows, look, row, ctrl));
                                }
                            }
                        });
                });
            });
            *self.table.borrow_mut() = shown.response.rect;
            self.buttons.borrow_mut().push(ui.button("after"));
        });
    }

    /// A body row, its cells kept; a click selects it, a Ctrl+click on the selected row clears
    /// the selection.
    fn row(&self, rows: &Rows<'_>, look: &tables::Look, row: TableRow<'_, '_>, ctrl: bool) {
        let i = row.index();
        let chosen = *self.selected.borrow() == Some(i);
        let mut cells = Vec::new();
        let response = if self.disabled.get() == Some(i) {
            rows.disabled_row(row, |row| {
                row.each_col(COLUMNS, |row, j| {
                    let (_, cell) = row.col(|ui| {
                        ui.label(format!("{i}, {j}"));
                    });
                    cells.push((j, cell));
                });
            })
        } else {
            rows.row(row, chosen, |row| {
                look.each_col(row, COLUMNS, |row, j| {
                    let (_, cell) = row.col(|ui| {
                        ui.label(format!("{i}, {j}"));
                    });
                    cells.push((j, cell));
                });
            })
        };
        cells.sort_by_key(|(j, _)| *j);
        let cells = cells.into_iter().map(|(_, cell)| cell).collect();
        self.cells.borrow_mut().insert(i, cells);
        if response.clicked() {
            let mut selected = self.selected.borrow_mut();
            *selected = if ctrl && *selected == Some(i) {
                None
            } else {
                Some(i)
            };
        }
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

    /// The keys `keys`, each with the modifiers it is held with, pressed in one pass in this
    /// order.
    fn keys(&mut self, keys: &[(egui::Modifiers, egui::Key)]) {
        let mut input = idle();
        for &(modifiers, key) in keys {
            input.events.push(egui::Event::ModifiersChanged(modifiers));
            input.events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            });
        }
        self.pass(input);
        let mut input = idle();
        input
            .events
            .push(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        self.settle(input);
    }

    /// The body scrolled down by `by` points by the wheel, the pointer over the table.
    fn wheel(&mut self, by: f32) {
        let at = self.table.borrow().center();
        let mut input = idle();
        input.events.push(egui::Event::PointerMoved(at));
        input.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -by),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        self.pass(input);
        self.rest();
    }

    /// Passes enough for a scroll to come to rest, as egui animates it.
    fn rest(&mut self) {
        for _ in 0..30 {
            self.pass(idle());
        }
    }

    /// The pointer pressed at `from`, moved to `to` and released there.
    fn drag(&mut self, from: egui::Pos2, to: egui::Pos2) -> TestResult {
        self.pass(pointer(from, true));
        let mut input = idle();
        input.events.push(egui::Event::PointerMoved(to));
        self.settle(input);
        self.settle(pointer(to, false));
        Ok(())
    }

    fn cell(&self, row: usize, column: usize) -> Result<egui::Rect, String> {
        let cells = self.cells.borrow();
        let cell = cells.get(&row).and_then(|cells| cells.get(column));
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
        let last = self.last_laid().ok_or("no row")?;
        let last = self.cell(last, 0)?;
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
        let laid: Vec<usize> = self.cells.borrow().keys().copied().collect();
        for row in laid {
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
        .get(&3)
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

/// K274 (1), a row-selecting `QTableWidget`: one key right after the Tab, from the first cell
/// current and unselected; Shift+Tab wraps to the last cell, Ctrl+Tab and Ctrl+Right choose.
#[test]
fn the_keys_move_from_the_current_item() -> TestResult {
    use egui::{Key, Modifiers};
    let none = Modifiers::NONE;
    for (modifiers, key, selected, current) in [
        (none, Key::ArrowDown, Some(1), (1, 0)),
        (none, Key::ArrowUp, None, (0, 0)),
        (none, Key::Home, None, (0, 0)),
        (none, Key::PageUp, None, (0, 0)),
        (none, Key::End, Some(0), (0, 2)),
        (none, Key::PageDown, Some(4), (4, 0)),
        (none, Key::ArrowRight, Some(0), (0, 1)),
        (none, Key::ArrowLeft, None, (0, 0)),
        (none, Key::Space, Some(0), (0, 0)),
        (none, Key::Tab, Some(0), (0, 1)),
        (
            Modifiers::SHIFT,
            Key::Tab,
            Some(ROWS - 1),
            (ROWS - 1, COLUMNS - 1),
        ),
        (Modifiers::CTRL, Key::Tab, Some(0), (0, 1)),
        (Modifiers::CTRL, Key::ArrowRight, Some(0), (0, 1)),
    ] {
        let mut window = Window::new();
        window.focus_button(0)?;
        window.key(Key::Tab);
        window.key_with(modifiers, key);
        let key = format!("{modifiers:?} {key:?}");
        assert!(window.table_focused(), "{key}: the focus kept");
        assert_eq!(window.selected(), selected, "{key}");
        if selected.is_none() {
            assert_eq!(window.ringed()?, [current], "{key}: unchanged, ringed");
        } else {
            assert!(window.ringed()?.is_empty(), "{key}: selected");
        }
        assert_eq!(window.current()?, [current], "{key}");
    }
    Ok(())
}

/// K274 (2): a click makes its cell current and selects its row; Right moves the current cell
/// along the row, which stays selected; a Ctrl+click on the current cell clears the selection,
/// the cell kept current and ringed, and Ctrl+Space selects the row again; a Ctrl+click on
/// another cell of the selected row makes it current, nothing selected, ringed.
#[test]
fn a_ctrl_click_in_the_selected_row_clears_it() -> TestResult {
    use egui::{Key, Modifiers};
    for (ctrl_click, current) in [((2, 2), (2, 2)), ((2, 1), (2, 1))] {
        let mut window = Window::new();
        window.click_cell(2, 1, false)?;
        assert_eq!(window.selected(), Some(2), "the click");
        window.key(Key::ArrowRight);
        assert_eq!(window.selected(), Some(2), "Right keeps the row selected");
        assert!(window.ringed()?.is_empty(), "Right: selected");
        window.click_cell(ctrl_click.0, ctrl_click.1, true)?;
        assert_eq!(window.selected(), None, "the Ctrl+click on {ctrl_click:?}");
        assert_eq!(window.ringed()?, [current], "{ctrl_click:?}");
        window.key_with(Modifiers::CTRL, Key::Space);
        assert_eq!(window.selected(), Some(2), "Ctrl+Space");
        assert!(window.ringed()?.is_empty());
    }
    Ok(())
}

/// K274 (6): Up and Down pass over a disabled row; a click on it gives the view the focus and
/// leaves no item current, nothing selected.
#[test]
fn the_keys_pass_over_a_disabled_row() -> TestResult {
    use egui::Key;
    let mut window = Window::new();
    window.disabled.set(Some(1));
    window.focus_button(0)?;
    window.key(Key::Tab);
    assert_eq!(window.ringed()?, [(0, 0)], "the Tab");
    window.key(Key::ArrowDown);
    assert_eq!(window.selected(), Some(2), "Down passes row 1");
    assert_eq!(window.current()?, [(2, 0)]);
    window.key(Key::ArrowUp);
    assert_eq!(window.selected(), Some(0), "Up passes row 1");
    assert_eq!(window.current()?, [(0, 0)]);

    let mut window = Window::new();
    window.disabled.set(Some(1));
    window.click_cell(2, 0, false)?;
    window.key(Key::ArrowUp);
    assert_eq!(window.selected(), Some(0), "Up from a click");
    window.key(Key::ArrowUp);
    assert_eq!(window.selected(), Some(0), "a second Up");
    assert_eq!(window.current()?, [(0, 0)]);

    let mut window = Window::new();
    window.disabled.set(Some(1));
    window.focus_button(0)?;
    window.click_cell(1, 1, false)?;
    assert!(window.table_focused(), "the click focuses the view");
    assert_eq!(window.selected(), None, "nothing selected");
    assert!(window.ringed()?.is_empty(), "none current");
    Ok(())
}

/// K274 (4) and its ruling: from right to left the table is the exact mirror of the one from
/// left to right: the current cell's box, its ring and the column line beside it, pixel for
/// pixel mirrored, the line at the box's left where it stands at its right from left to right,
/// and no pixel's offset.
#[test]
fn right_to_left_the_ring_is_the_mirror() -> TestResult {
    let mut both = Vec::new();
    for mut window in [Window::new(), Window::rtl()] {
        window.focus_button(0)?;
        window.key(egui::Key::Tab);
        assert_eq!(window.ringed()?, [(0, 0)]);
        both.push(window);
    }
    let [ltr, rtl] = both.as_slice() else {
        return Err("two windows".into());
    };
    let (a, b) = (ltr.cell(0, 0)?, rtl.cell(0, 0)?);
    assert_eq!(a.size(), b.size(), "one box");
    let pictures = [ltr, rtl].map(|w| Picture::of(&w.ctx, w.out.shapes.clone()));
    let ground = egui::Color32::BLACK;
    // within the rounding of an antialiased arc's edge, drawn the other way round
    let near = |a: egui::Color32, b: egui::Color32| {
        let (a, b) = (a.to_array(), b.to_array());
        a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 2)
    };
    // the row above the ring, its top line and the middle of the box (its sides alone, the text
    // left out), across the box and four pixels beyond each side
    for y in [a.top() + 0.5, a.top() + 1.5, a.center().y] {
        let width = a.width().round() as i32;
        for d in -4..width + 4 {
            let d = d as f32 + 0.5;
            if y == a.center().y && d > 4.0 && d < a.width() - 4.0 {
                continue;
            }
            let left = pictures[0].at(ground, egui::pos2(a.left() + d, y));
            let right = pictures[1].at(ground, egui::pos2(b.right() - d, y));
            assert!(
                near(left, right),
                "{d} from the box's leading edge, at {y}: {left:?}, {right:?}"
            );
        }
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

/// K271 (5), K274 (1): the table keeps Tab: Tab and Shift+Tab move the current cell along the
/// rows, from a row's last cell to the next row's first and from the last cell to the first,
/// each choosing its row, the focus kept in the table; Ctrl+Tab and Ctrl+Shift+Tab move it
/// alike and choose too, the row that was selected left so.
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
    window.click_cell(1, 1, false)?;
    window.key_with(Modifiers::CTRL, Key::Tab);
    assert_eq!(window.selected(), Some(1), "Ctrl+Tab in the selected row");
    assert_eq!(window.current()?, [(1, 2)], "Ctrl+Tab");
    window.key_with(Modifiers::CTRL, Key::Tab);
    assert_eq!(window.selected(), Some(2), "Ctrl+Tab chooses the next row");
    assert_eq!(window.current()?, [(2, 0)], "Ctrl+Tab");
    window.key_with(ctrl_shift, Key::Tab);
    assert_eq!(window.selected(), Some(1), "Ctrl+Shift+Tab chooses");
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

    // K274 (1): after the Tab, Ctrl+Space selects the first row, a second deselects it
    let mut window = Window::new();
    window.focus_button(0)?;
    window.key(Key::Tab);
    window.key_with(Modifiers::CTRL, Key::Space);
    assert_eq!(window.selected(), Some(0), "the first Ctrl+Space");
    window.key_with(Modifiers::CTRL, Key::Space);
    assert_eq!(window.selected(), None, "the second");
    assert_eq!(window.ringed()?, [(0, 0)], "the ring back");

    let mut window = Window::new();
    window.click_empty()?;
    window.key_with(Modifiers::CTRL, Key::Space);
    assert_eq!(window.selected(), None, "none current");
    assert!(window.ringed()?.is_empty());
    Ok(())
}

/// K274 (3), a row-selecting `QTableWidget`: a press on a header section gives the view the
/// focus and nothing else, no item current and nothing selected; Down then chooses the first
/// cell.
#[test]
fn a_press_on_a_header_section_gives_the_focus_alone() -> TestResult {
    for column in [0, 1] {
        let mut window = Window::new();
        window.click_title(column)?;
        assert!(window.table_focused(), "the view focused");
        assert_eq!(window.selected(), None);
        assert!(
            window.ringed()?.is_empty(),
            "section {column}: none current"
        );
        window.key(egui::Key::ArrowDown);
        assert_eq!(window.selected(), Some(0), "Down");
        assert_eq!(window.current()?, [(0, 0)]);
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
    window.replace(ROWS);
    assert!(window.table_focused(), "the focus kept");
    assert!(window.ringed()?.is_empty(), "none current");
    window.key(egui::Key::ArrowDown);
    assert_eq!(window.selected(), Some(0));
    assert_eq!(window.current()?, [(0, 0)]);
    Ok(())
}

/// K273 (5): the rows replaced by fewer than the focused cell's row, and by none, the view
/// keeps the focus, with no current item; refilled, none comes back, and Down chooses the first
/// row.
#[test]
fn a_table_emptied_and_refilled_keeps_the_focus() -> TestResult {
    let mut window = Window::of(12, false);
    window.focus_button(0)?;
    window.key(egui::Key::Tab);
    window.key(egui::Key::PageDown);
    let row = window.selected().ok_or("PageDown chose a row")?;
    assert!(row >= 3, "a row past the three kept: {row}");
    window.selected.replace(None);
    window.replace(3);
    assert!(window.table_focused(), "fewer rows: the focus kept");
    assert!(window.ringed()?.is_empty(), "fewer rows: none current");
    window.replace(0);
    assert!(window.table_focused(), "no rows: the focus kept");
    window.replace(ROWS);
    assert!(window.table_focused(), "refilled: the focus kept");
    assert!(window.ringed()?.is_empty(), "refilled: none current");
    assert_eq!(window.selected(), None);
    window.key(egui::Key::ArrowDown);
    assert_eq!(window.selected(), Some(0), "Down");
    assert_eq!(window.current()?, [(0, 0)]);
    Ok(())
}

/// Must 1 of review N: in a body that lays the rows in view alone, PageDown chooses a row the
/// pass does not lay, the focus going on to it; twice, past the rows laid before.
#[test]
fn page_down_chooses_a_row_out_of_view() -> TestResult {
    let mut window = Window::of(40, true);
    window.focus_button(0)?;
    window.key(egui::Key::Tab);
    assert_eq!(window.ringed()?, [(0, 0)], "the Tab");
    let mut last = 0;
    for n in 1..=2 {
        let laid = window.last_laid().ok_or("rows laid")?;
        window.key(egui::Key::PageDown);
        let row = window
            .selected()
            .ok_or(format!("PageDown {n} chose no row"))?;
        assert!(row > last, "PageDown {n}: {row}");
        if n == 2 {
            assert!(row > laid, "past the rows laid before: {row}, {laid}");
        }
        assert!(window.table_focused(), "PageDown {n}: the focus kept");
        window.rest();
        assert!(
            window.table_focused(),
            "PageDown {n}: scrolled, the focus kept"
        );
        assert_eq!(window.current()?, [(row, 0)], "PageDown {n}");
        last = row;
    }
    Ok(())
}

/// Must 1 and should 1 of review N: in a body that lays the rows in view alone, the focused
/// cell scrolled out of the rows laid leaves the focus in the view, and Up from a row above the
/// view chooses the row above it, the focus going on to it.
#[test]
fn up_from_a_row_scrolled_away_chooses_the_row_above() -> TestResult {
    let mut window = Window::of(40, true);
    window.click_cell(2, 1, false)?;
    assert_eq!(window.selected(), Some(2));
    window.wheel(400.0);
    let first = *window.cells.borrow().keys().next().ok_or("rows laid")?;
    assert!(first > 2, "row 2 scrolled away: rows from {first}");
    assert!(window.table_focused(), "the focus kept");
    window.key(egui::Key::ArrowUp);
    assert_eq!(window.selected(), Some(1), "Up");
    assert!(window.table_focused(), "Up: the focus kept");
    window.rest();
    assert_eq!(window.current()?, [(1, 1)]);
    Ok(())
}

/// Should 2 of review N: a press on a cell moved off every cell while held, short of a drag,
/// leaves that cell current.
#[test]
fn a_press_moved_off_its_cell_keeps_it() -> TestResult {
    let mut window = Window::new();
    let cell = window.cell(2, 2)?;
    let from = egui::pos2(cell.right() - 1.0, cell.center().y);
    window.drag(from, from + egui::vec2(4.0, 0.0))?;
    assert_eq!(window.selected(), Some(2), "a click");
    window.selected.replace(None);
    window.settle(idle());
    assert_eq!(window.ringed()?, [(2, 2)]);
    Ok(())
}

/// Should 3 of review N: the current item outlives a widget appearing before the table.
#[test]
fn the_current_item_outlives_a_widget_before_the_table() -> TestResult {
    let mut window = Window::new();
    window.click_cell(2, 1, false)?;
    window.click_cell(2, 1, true)?;
    assert_eq!(window.ringed()?, [(2, 1)]);
    window.label.set(true);
    window.settle(idle());
    window.focus_button(0)?;
    window.key(egui::Key::Tab);
    assert_eq!(window.ringed()?, [(2, 1)], "kept");
    Ok(())
}

/// Minor 1 of review N: a key with Alt held is left to the application (Alt+Space too, which
/// egui's focused cell then reports as its own click); Shift+Down, not measured, moves as Down.
#[test]
fn alt_keys_are_left_and_shift_moves() -> TestResult {
    use egui::{Key, Modifiers};
    let mut window = Window::new();
    window.focus_button(0)?;
    window.key(Key::Tab);
    for key in [Key::ArrowDown, Key::ArrowUp, Key::ArrowRight, Key::End] {
        window.key_with(Modifiers::ALT, key);
        assert_eq!(window.selected(), None, "Alt+{key:?}");
        assert_eq!(window.ringed()?, [(0, 0)], "Alt+{key:?}");
    }
    window.key_with(Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!(window.selected(), Some(1), "Shift+Down");
    assert_eq!(window.current()?, [(1, 0)]);
    Ok(())
}

/// Minor 2 of review N: the keys of one pass act in the order they were pressed.
#[test]
fn the_keys_of_one_pass_act_in_their_order() -> TestResult {
    use egui::{Key, Modifiers};
    let none = Modifiers::NONE;
    let mut window = Window::new();
    window.focus_button(0)?;
    window.key(Key::Tab);
    window.keys(&[(none, Key::ArrowRight), (none, Key::Home)]);
    assert_eq!(window.current()?, [(0, 0)], "Right, Home");
    window.keys(&[(none, Key::Home), (none, Key::ArrowRight)]);
    assert_eq!(window.current()?, [(0, 1)], "Home, Right");
    Ok(())
}
