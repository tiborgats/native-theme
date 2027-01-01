//! E7: a table's current item, its ring and its keys (kde-more.md K267, K271).

use super::*;

use super::pixels::Picture;
use crate::table::egui_extras::TableRow;
use crate::table::{self as tables, Rows, Table};
use crate::{reads, views};
use native_theme_egui::native_theme::{ListKind, ListQuery, ListVariant, WidgetState as S};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

mod row_ring;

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
    /// Whether the table is laid in a disabled `Ui`.
    off: Cell<bool>,
    /// The rows laid disabled ([`Rows::disabled_row`]).
    disabled: RefCell<Vec<usize>>,
    /// Whether the application selects several rows, as an `ExtendedSelection` view: a click
    /// selects its row alone, a Ctrl+click turns it over, a key's choice with Ctrl leaves the
    /// selection (kde-more.md K276 (6)); the rows in `several`.
    multi: Cell<bool>,
    several: RefCell<std::collections::BTreeSet<usize>>,
    /// The rows inserted (`true`) or removed since the last pass, told the table once
    /// ([`Table::rows_inserted`], [`Table::rows_removed`]).
    changes: RefCell<Vec<(bool, usize, usize)>>,
    /// The rows reordered since the last pass, each row's new number at its old one, told the
    /// table once after the `changes` ([`Table::rows_reordered`]).
    reorder: RefCell<Option<Vec<usize>>>,
    /// The body's view's height.
    height: Cell<f32>,
    /// Whether the columns are resizable, each [`Window::width`] wide at first.
    resizable: Cell<bool>,
    /// Each column's width, 80 points unless a test widens them.
    width: Cell<f32>,
    /// The body's view, as the last pass clipped it.
    view: RefCell<egui::Rect>,
    /// The row whose response last reported a secondary click.
    secondary: Cell<Option<usize>>,
    /// How many rows the body lays where fewer than the data holds, as an application telling
    /// its data's length and laying a filtered part of it.
    shown: Cell<Option<usize>>,
    /// `Look::chosen_by_press` and `Look::pressed_row` in the last pass.
    by_press: Cell<ByPress>,
    /// Every point `Look::menu_key_point` gave, in the order of the passes.
    menu_keys: RefCell<Vec<egui::Pos2>>,
    /// Whether the application selects at the press, as `Look::chosen_by_press` says: a row
    /// that press chose selected alone, and a row's click taken only where it is not the
    /// pointer's.
    at_press: Cell<bool>,
    /// The id of each row's response in the last pass.
    row_ids: RefCell<BTreeMap<usize, egui::Id>>,
    /// Every row `Look::chosen_by_removal` gave, in the order of the passes.
    by_removal: RefCell<Vec<usize>>,
    /// Every double click `Look::double_clicked` told, in the order of the passes.
    doubled: RefCell<Vec<(usize, egui::PointerButton)>>,
    /// Whether a body that lays the rows in view alone lays them of two heights, every second
    /// row twice as high (`TableBody::heterogeneous_rows`).
    uneven: Cell<bool>,
    /// Whether the application opens a popup ([`MENU`]) where the Menu key asks for the menu.
    opens_menu: Cell<bool>,
    /// What the table selects where it keeps its selection ([`Table::selection`]), and the rows
    /// and the columns it read selected in the last pass.
    mode: Cell<Option<tables::Selection>>,
    picked: RefCell<(Vec<usize>, Vec<usize>)>,
    /// The current item as the last pass left it (`Look::current_item`).
    current_item: Cell<Option<(usize, usize)>>,
    /// The rows the last pass drew pressed (`Look::drawn_pressed`).
    pressed_look: RefCell<Vec<usize>>,
    /// Every row whose response reported a click (`Response::clicked`), in the order of the
    /// passes.
    clicks: RefCell<Vec<usize>>,
    /// What the body's rows sense (egui_extras' `TableBuilder::sense`), a click unless a test
    /// says otherwise.
    sense: Cell<egui::Sense>,
    /// The widget each enabled row holds in its second cell in place of its label, and those
    /// widgets as the last pass laid them, by their row: their rectangle and id.
    inner: Cell<Inner>,
    inner_laid: RefCell<BTreeMap<usize, (egui::Rect, egui::Id)>>,
    /// Every row whose second cell's widget reported a click, in the order of the passes.
    inner_clicks: RefCell<Vec<usize>>,
    /// Every row whose response reported a secondary click (`Response::secondary_clicked`), and
    /// every row [`Rows::clicked_by_double`] held for, in the order of the passes.
    menus: RefCell<Vec<usize>>,
    by_double: RefCell<Vec<usize>>,
    /// Whether the next pass asks egui to discard it (`Context::request_discard`) in its first
    /// run, egui running it again with its input's events taken.
    discard: Cell<bool>,
    /// Whether a second table, of twelve rows the table selects several of, stands after the
    /// first, its cells and the rows it selects as the last pass laid them.
    twin: Cell<bool>,
    twin_cells: RefCell<BTreeMap<usize, Vec<egui::Response>>>,
    twin_picked: RefCell<Vec<usize>>,
    out: egui::FullOutput,
}

/// The widget an enabled row of [`Window`] holds in its second cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Inner {
    /// Its label, as every other cell.
    Label,
    /// A one-line text edit.
    Edit,
    /// A button.
    Button,
}

/// The popup the application opens at the Menu key ([`Window::opens_menu`]).
const MENU: &str = "the view's menu";

/// `Look::chosen_by_press` and `Look::pressed_row` of one pass.
type ByPress = (Option<usize>, Option<(usize, egui::PointerButton)>);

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
        Self::made_in(Preset::KdeBreeze, adjust, rows, lazy)
    }

    /// [`Window::made`] under `preset`.
    fn made_in(
        preset: Preset,
        adjust: impl Fn(ThemeContext) -> ThemeContext,
        rows: usize,
        lazy: bool,
    ) -> Self {
        Self::made_of(&NtTheme::preset(preset), adjust, rows, lazy)
    }

    /// [`Window::made`] under `theme`.
    fn made_of(
        theme: &NtTheme,
        adjust: impl Fn(ThemeContext) -> ThemeContext,
        rows: usize,
        lazy: bool,
    ) -> Self {
        use native_theme_egui::native_theme::MotionPreference;
        let ctx = installed_atlas(&atlas_of(theme, |ctx| {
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
            off: Cell::new(false),
            disabled: RefCell::new(Vec::new()),
            multi: Cell::new(false),
            several: RefCell::new(std::collections::BTreeSet::new()),
            changes: RefCell::new(Vec::new()),
            reorder: RefCell::new(None),
            height: Cell::new(220.0),
            resizable: Cell::new(false),
            width: Cell::new(80.0),
            view: RefCell::new(egui::Rect::NOTHING),
            secondary: Cell::new(None),
            shown: Cell::new(None),
            by_press: Cell::new((None, None)),
            menu_keys: RefCell::new(Vec::new()),
            at_press: Cell::new(false),
            row_ids: RefCell::new(BTreeMap::new()),
            by_removal: RefCell::new(Vec::new()),
            doubled: RefCell::new(Vec::new()),
            uneven: Cell::new(false),
            opens_menu: Cell::new(false),
            mode: Cell::new(None),
            picked: RefCell::new((Vec::new(), Vec::new())),
            current_item: Cell::new(None),
            pressed_look: RefCell::new(Vec::new()),
            clicks: RefCell::new(Vec::new()),
            sense: Cell::new(egui::Sense::click()),
            inner: Cell::new(Inner::Label),
            inner_laid: RefCell::new(BTreeMap::new()),
            inner_clicks: RefCell::new(Vec::new()),
            menus: RefCell::new(Vec::new()),
            by_double: RefCell::new(Vec::new()),
            discard: Cell::new(false),
            twin: Cell::new(false),
            twin_cells: RefCell::new(BTreeMap::new()),
            twin_picked: RefCell::new(Vec::new()),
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

    /// `count` rows inserted at `at` (`inserted`) or removed from `at` on, told the table in the
    /// next pass, the data's key kept.
    fn change(&mut self, inserted: bool, at: usize, count: usize) {
        self.changes_at_once(&[(inserted, at, count)]);
    }

    /// The `changes` of [`Window::change`] made one after another and told the table in one
    /// pass, in their order.
    fn changes_at_once(&mut self, changes: &[(bool, usize, usize)]) {
        let (mut rows, key) = self.data.get();
        for &(inserted, at, count) in changes {
            rows = if inserted { rows + count } else { rows - count };
            self.changes.borrow_mut().push((inserted, at, count));
        }
        self.data.set((rows, key));
        self.settle(idle());
    }

    /// Whether the row's cells lie wholly in the body's view.
    fn in_view(&self, row: usize) -> Result<bool, String> {
        let cell = self.cell(row, 0)?;
        let view = *self.view.borrow();
        Ok(cell.top() >= view.top() - 0.5 && cell.bottom() <= view.bottom() + 0.5)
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
        self.inner_laid.borrow_mut().clear();
        self.twin_cells.borrow_mut().clear();
        let discard = self.discard.take();
        let (count, key) = self.data.get();
        let changes = self.changes.take();
        let reorder = self.reorder.take();
        let height = self.height.get();
        let width = self.width.get();
        let column = if self.resizable.get() {
            tables::Column::initial(width).resizable(true)
        } else {
            tables::Column::exact(width)
        };
        self.out = pass(&self.ctx, input, |ui| {
            if discard && ui.ctx().current_pass_index() == 0 {
                ui.ctx().request_discard("a test's discarded pass");
            }
            self.buttons.borrow_mut().push(ui.button("before"));
            if self.label.get() {
                ui.label("a label before the table");
            }
            let shown = ui.scope(|ui| {
                if self.off.get() {
                    ui.disable();
                }
                let mut table = Table::new(ui).row_count(count).rows_key(key);
                for &(inserted, at, n) in &changes {
                    table = if inserted {
                        table.rows_inserted(at, n)
                    } else {
                        table.rows_removed(at, n)
                    };
                }
                if let Some(to) = &reorder {
                    table = table.rows_reordered(to);
                }
                if let Some(mode) = self.mode.get() {
                    table = table.selection(mode);
                }
                table.show(|builder, look| {
                    let builder = builder
                        .sense(self.sense.get())
                        .auto_shrink(false)
                        .min_scrolled_height(height)
                        .max_scroll_height(height);
                    look.columns(builder, [column; COLUMNS])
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
                            *self.view.borrow_mut() = body.ui_mut().clip_rect();
                            let rows: Rows<'_> = look.body(&mut body);
                            let height = look.row_height();
                            let shown = self.shown.get().unwrap_or(count);
                            if self.lazy && self.uneven.get() {
                                let heights = (0..shown).map(|i| height * (1 + i % 2) as f32);
                                body.heterogeneous_rows(heights, |row| self.row(&rows, look, row));
                            } else if self.lazy {
                                body.rows(height, shown, |row| self.row(&rows, look, row));
                            } else {
                                for _ in 0..shown {
                                    body.row(height, |row| self.row(&rows, look, row));
                                }
                            }
                        });
                    self.by_press
                        .set((look.chosen_by_press(), look.pressed_row()));
                    *self.picked.borrow_mut() = (look.selected_rows(), look.selected_columns());
                    self.current_item.set(look.current_item());
                    *self.pressed_look.borrow_mut() = look.drawn_pressed();
                    if let Some(point) = look.menu_key_point() {
                        self.menu_keys.borrow_mut().push(point);
                        if self.opens_menu.get() {
                            egui::Popup::open_id(&self.ctx, egui::Id::unique(MENU));
                        }
                    }
                    if let Some(doubled) = look.double_clicked() {
                        self.doubled.borrow_mut().push(doubled);
                    }
                    if self.at_press.get() {
                        let ctrl = self.ctx.input(|i| i.modifiers.ctrl);
                        // where a pass holds both, the release came first
                        let alone = look.chosen_by_release().map(|row| (row, false));
                        let pressed = look.chosen_by_press().map(|row| (row, true));
                        for (row, pressed) in alone.into_iter().chain(pressed) {
                            let turn = ctrl && pressed;
                            if self.multi.get() {
                                let mut several = self.several.borrow_mut();
                                if !turn {
                                    *several = [row].into();
                                } else if !several.remove(&row) {
                                    several.insert(row);
                                }
                            } else {
                                // a Ctrl+press on the selected row is taken away at its
                                // click ([`Window::row`])
                                let mut selected = self.selected.borrow_mut();
                                if !(turn && *selected == Some(row)) {
                                    *selected = Some(row);
                                }
                            }
                        }
                    }
                    // the row a removal made current, selected alone
                    if let Some(row) = look.chosen_by_removal() {
                        self.by_removal.borrow_mut().push(row);
                        if self.multi.get() {
                            *self.several.borrow_mut() = [row].into();
                        } else {
                            *self.selected.borrow_mut() = Some(row);
                        }
                    }
                });
            });
            *self.table.borrow_mut() = shown.response.rect;
            if self.twin.get() {
                ui.push_id("twin", |ui| self.lay_twin(ui, column, height));
            }
            self.buttons.borrow_mut().push(ui.button("after"));
            let menu = egui::Id::unique(MENU);
            let at = egui::PopupAnchor::Position(egui::pos2(300.0, 10.0));
            let layer = egui::LayerId::new(egui::Order::Foreground, menu);
            let _ = egui::Popup::new(menu, ui.ctx().clone(), at, layer)
                .open_memory(None)
                .close_behavior(egui::PopupCloseBehavior::IgnoreClicks)
                .show(|ui| ui.label("Copy"));
        });
    }

    /// A body row, its cells kept; a click selects it, a Ctrl+click turns its selection over;
    /// where the application selects several rows, a key's choice with Ctrl leaves them.
    fn row(&self, rows: &Rows<'_>, look: &tables::Look, row: TableRow<'_, '_>) {
        let i = row.index();
        let multi = self.multi.get();
        let chosen = if multi {
            self.several.borrow().contains(&i)
        } else {
            *self.selected.borrow() == Some(i)
        };
        let mut cells = Vec::new();
        let response = if self.disabled.borrow().contains(&i) {
            rows.disabled_row(row, |row| {
                row.each_col(COLUMNS, |row, j| {
                    let (_, cell) = row.col(|ui| {
                        ui.label(format!("{i}, {j}"));
                    });
                    cells.push((j, cell));
                });
            })
        } else {
            let inner = self.inner.get();
            rows.row(row, chosen, |row| {
                look.each_col(row, COLUMNS, |row, j| {
                    let (_, cell) = row.col(|ui| {
                        let laid = match inner {
                            Inner::Edit if j == 1 => {
                                let mut text = format!("{i}");
                                let edit = egui::TextEdit::singleline(&mut text)
                                    .id_salt(("edit", i))
                                    .desired_width(40.0);
                                Some(ui.add(edit))
                            }
                            Inner::Button if j == 1 => Some(ui.button("b")),
                            _ => {
                                ui.label(format!("{i}, {j}"));
                                None
                            }
                        };
                        if let Some(laid) = laid {
                            self.inner_laid.borrow_mut().insert(i, (laid.rect, laid.id));
                            if laid.clicked() {
                                self.inner_clicks.borrow_mut().push(i);
                            }
                        }
                    });
                    cells.push((j, cell));
                });
            })
        };
        cells.sort_by_key(|(j, _)| *j);
        let cells = cells.into_iter().map(|(_, cell)| cell).collect();
        self.cells.borrow_mut().insert(i, cells);
        self.row_ids.borrow_mut().insert(i, response.id);
        if response.secondary_clicked() {
            self.secondary.set(Some(i));
            self.menus.borrow_mut().push(i);
        }
        if response.clicked() {
            self.clicks.borrow_mut().push(i);
        }
        if rows.clicked_by_double(&response) {
            self.by_double.borrow_mut().push(i);
        }
        // an application that selects one row at the press takes a Ctrl+press on the selected
        // row away at its click, as a view that selects one row (K447; K554)
        let ctrl_off = !multi && chosen && rows.clicked_with_ctrl(&response);
        if !response.clicked()
            || rows.clicked_by_double(&response)
            || self.at_press.get() && response.clicked_by(egui::PointerButton::Primary) && !ctrl_off
        {
            return;
        }
        let ctrl = rows.clicked_with_ctrl(&response);
        if multi {
            let mut several = self.several.borrow_mut();
            match (ctrl, rows.clicked_by_key(&response)) {
                (false, _) => *several = [i].into(),
                (true, true) => {}
                (true, false) => {
                    if !several.remove(&i) {
                        several.insert(i);
                    }
                }
            }
        } else {
            let mut selected = self.selected.borrow_mut();
            *selected = if ctrl && *selected == Some(i) {
                None
            } else {
                Some(i)
            };
        }
    }

    /// The second table ([`Window::twin`]): twelve rows of labels, the table keeping its
    /// selection of several rows, its columns `column`, its body `height` high.
    fn lay_twin(&self, ui: &mut egui::Ui, column: tables::Column, height: f32) {
        let table = Table::new(ui)
            .row_count(ROWS)
            .selection(tables::Selection::Rows);
        table.show(|builder, look| {
            let builder = builder
                .sense(egui::Sense::click())
                .auto_shrink(false)
                .min_scrolled_height(height)
                .max_scroll_height(height);
            look.columns(builder, [column; COLUMNS]).body(|mut body| {
                let rows: Rows<'_> = look.body(&mut body);
                for _ in 0..ROWS {
                    body.row(look.row_height(), |row| {
                        let i = row.index();
                        let mut cells = Vec::new();
                        let _ = rows.row(row, false, |row| {
                            look.each_col(row, COLUMNS, |row, j| {
                                let (_, cell) = row.col(|ui| {
                                    ui.label(format!("{i}, {j}"));
                                });
                                cells.push((j, cell));
                            });
                        });
                        cells.sort_by_key(|(j, _)| *j);
                        let cells = cells.into_iter().map(|(_, cell)| cell).collect();
                        self.twin_cells.borrow_mut().insert(i, cells);
                    });
                }
            });
            *self.twin_picked.borrow_mut() = look.selected_rows();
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
        self.click_with(at, modifiers);
    }

    /// A click at `at` with `modifiers` held.
    fn click_with(&mut self, at: egui::Pos2, modifiers: egui::Modifiers) {
        self.click_by(at, egui::PointerButton::Primary, modifiers);
    }

    /// A click of `button` at `at` with `modifiers` held, as [`Window::click_with`].
    fn click_by(&mut self, at: egui::Pos2, by: egui::PointerButton, modifiers: egui::Modifiers) {
        for pressed in [true, false] {
            let mut input = pointer(at, pressed);
            for event in &mut input.events {
                if let egui::Event::PointerButton {
                    modifiers: m,
                    button,
                    ..
                } = event
                {
                    *m = modifiers;
                    *button = by;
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

    /// Passes enough for a scroll to come to rest, as egui animates it, and for the wait a press
    /// starts to end (one second of egui's own clock at its 60 passes a second).
    fn rest(&mut self) {
        for _ in 0..60 {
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
        self.ringed_in(egui::Color32::from_rgb(0x23, 0x26, 0x2a))
    }

    /// The cells ringed in `ring`, as [`Window::ringed`].
    fn ringed_in(&self, ring: egui::Color32) -> Result<Vec<(usize, usize)>, String> {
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
    window.rest();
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

/// K1185: the Menu key on the focused view asks for its context menu once, at the centre of the
/// current item's cell as `QRect::center` gives it, whatever the pointer's place, after a click
/// and after the keys moved the current item; Shift+F10 asks for none, nor the Menu key with
/// the focus on a button.
#[test]
fn the_menu_key_asks_for_the_menu_at_the_current_cells_centre() -> TestResult {
    use egui::{Key, Modifiers};
    // K1185's own numbers: the cell 100..198 × 150..178 (Qt's last pixels) at (149, 164)
    let k1185 = egui::Rect::from_min_max(egui::pos2(100.0, 150.0), egui::pos2(199.0, 179.0));
    assert_eq!(
        views::qt_centre(k1185, egui::Pos2::ZERO),
        egui::pos2(149.0, 164.0)
    );
    // K1218: a list's row 0..314 × 72..95 of its viewport at (157, 83)
    let row = egui::Rect::from_min_max(egui::pos2(0.0, 72.0), egui::pos2(315.0, 96.0));
    assert_eq!(
        views::qt_centre(row, egui::Pos2::ZERO),
        egui::pos2(157.0, 83.0)
    );
    // K1219: a list's row −72..−49 of its viewport, the viewport at (2, 2) in the window, at
    // y −58, Qt's integer division rounding toward zero; a tree's −192..−169 under a viewport
    // at y 32 at −148
    let above = egui::Rect::from_min_max(egui::pos2(2.0, -70.0), egui::pos2(317.0, -46.0));
    assert_eq!(views::qt_centre(above, egui::pos2(2.0, 2.0)).y, -58.0);
    let tree = egui::Rect::from_min_max(egui::pos2(0.0, -160.0), egui::pos2(100.0, -136.0));
    assert_eq!(views::qt_centre(tree, egui::pos2(0.0, 32.0)).y, -148.0);
    let centre = |cell: egui::Rect| views::qt_centre(cell, egui::Pos2::ZERO);
    let mut window = Window::new();
    window.click_cell(2, 1, false)?;
    window.key_with(Modifiers::SHIFT, Key::F10);
    assert!(window.menu_keys.borrow().is_empty(), "Shift+F10: none");
    window.key(Key::Menu);
    let want = centre(window.cell(2, 1)?);
    assert_eq!(
        *window.menu_keys.borrow(),
        [want],
        "after a click on (2, 1)"
    );
    assert!(
        want != window.cell(2, 1)?.center(),
        "egui's centre is another point"
    );
    window.menu_keys.borrow_mut().clear();
    window.key(Key::ArrowDown);
    window.key(Key::ArrowRight);
    window.settle(moved(egui::pos2(5.0, 5.0)));
    window.key(Key::Menu);
    let want = centre(window.cell(3, 2)?);
    assert_eq!(
        *window.menu_keys.borrow(),
        [want],
        "(3, 2), the pointer away"
    );
    window.menu_keys.borrow_mut().clear();
    window.focus_button(0)?;
    window.key(Key::Menu);
    assert!(
        window.menu_keys.borrow().is_empty(),
        "the focus on a button"
    );
    Ok(())
}

/// K1185: the Menu key asks for the menu at the current cell's centre where its row is
/// scrolled out of the rows the body lays, outside the view, the cell where the rows laid put
/// it; with no current item at the view's middle, its frame and its header in it; and for no
/// current row laid disabled.
#[test]
fn the_menu_key_asks_where_the_current_cell_is_not_laid_and_with_none() -> TestResult {
    use egui::Key;
    let mut window = Window::of(40, true);
    window.click_cell(2, 1, false)?;
    let before = window.cell(2, 1)?;
    window.rest();
    window.wheel(400.0);
    let first = *window.cells.borrow().keys().next().ok_or("rows laid")?;
    assert!(first > 3, "row 2 scrolled away: rows from {first}");
    let pitch = window.cell(first + 1, 1)?.top() - window.cell(first, 1)?.top();
    let scrolled = window.cell(first, 1)?.top() - (before.top() + pitch * (first - 2) as f32);
    window.key(Key::Menu);
    // `QRect::center` in the viewport's whole pixels, Qt's integer division rounding toward
    // zero (K1219), worked here apart from the crate's own function
    let cell = before.translate(egui::vec2(0.0, scrolled));
    let origin = window.view.borrow().min;
    let whole = |v: f32| -> Result<i32, String> {
        let n = v.round();
        if (n - v).abs() > 1e-3 {
            return Err(format!("{v} is no whole pixel"));
        }
        Ok(n as i32)
    };
    let qt = |low: f32, high: f32, o: f32| -> Result<f32, String> {
        let (l, h, o) = (whole(low)?, whole(high)?, whole(o)?);
        Ok((o + ((l - o) + (h - o) - 1) / 2) as f32)
    };
    let want = egui::pos2(
        qt(cell.left(), cell.right(), origin.x)?,
        qt(cell.top(), cell.bottom(), origin.y)?,
    );
    // a row 29 high halves exactly (top + bottom − 1 even): the floor and Qt's division part
    // only at an even height, which `qt_centre`'s own pins above hold (K1219's list row, 24)
    assert_eq!(*window.menu_keys.borrow(), [want], "row 2 out of view");
    assert!(
        want.y < window.view.borrow().top(),
        "above the view, as Qt's: {want:?}"
    );
    window.menu_keys.borrow_mut().clear();

    let mut window = Window::new();
    window.click_empty()?;
    assert_eq!(window.current()?, [], "none current");
    window.key(Key::Menu);
    let table = *window.table.borrow();
    // K1220: (width / 2, (height − 1) / 2), rounded down, at three sizes
    let view = |w: f32, h: f32| egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h));
    for (w, h, x, y) in [
        (340.0, 202.0, 170.0, 100.0),
        (341.0, 203.0, 170.0, 101.0),
        (342.0, 204.0, 171.0, 101.0),
    ] {
        let at = views::menu_key_point(view(w, h), None, egui::Pos2::ZERO);
        assert_eq!(at, egui::pos2(x, y));
    }
    assert_eq!(
        *window.menu_keys.borrow(),
        [egui::pos2(
            table.left() + (0.5 * table.width()).floor(),
            table.top() + (0.5 * (table.height() - 1.0)).floor()
        )],
        "the view's middle"
    );

    // a current row disabled later, laid and scrolled away
    let mut window = Window::of(40, true);
    window.click_cell(2, 1, false)?;
    window.disabled.replace(vec![2]);
    window.settle(idle());
    window.key(Key::Menu);
    assert!(
        window.menu_keys.borrow().is_empty(),
        "a disabled current row"
    );
    window.rest();
    window.wheel(400.0);
    assert!(
        !window.cells.borrow().contains_key(&2),
        "row 2 scrolled away"
    );
    window.key(Key::Menu);
    assert!(
        window.menu_keys.borrow().is_empty(),
        "a disabled current row out of view"
    );
    Ok(())
}

/// Review AT MINOR 4: rows of two heights (`TableBody::heterogeneous_rows`) give no pitch that
/// places a current row scrolled out of the rows laid, so the Menu key asks for no menu there;
/// a current row laid is placed by its own cell.
#[test]
fn the_menu_key_places_no_row_out_of_view_among_rows_of_two_heights() -> TestResult {
    use egui::Key;
    let mut window = Window::of(40, true);
    window.uneven.set(true);
    window.settle(idle());
    window.click_cell(2, 1, false)?;
    window.key(Key::Menu);
    let cell = window.cell(2, 1)?;
    let origin = window.view.borrow().min;
    assert_eq!(
        *window.menu_keys.borrow(),
        [views::qt_centre(cell, origin)],
        "row 2 laid: its own cell"
    );
    window.menu_keys.borrow_mut().clear();
    window.rest();
    window.wheel(400.0);
    assert!(
        !window.cells.borrow().contains_key(&2),
        "row 2 scrolled away"
    );
    window.key(Key::Menu);
    assert!(
        window.menu_keys.borrow().is_empty(),
        "no pitch places row 2"
    );
    Ok(())
}

/// K1220: when the menu the Menu key opened with no current item closes, the first row that
/// is not disabled is current, its first cell, nothing selected; a Menu key the application
/// opens no menu for leaves none current.
#[test]
fn the_menu_key_s_menu_closing_makes_the_first_row_current() -> TestResult {
    use egui::Key;
    let menu = egui::Id::unique(MENU);
    let mut window = Window::new();
    window.disabled.replace(vec![0]);
    window.opens_menu.set(true);
    window.click_empty()?;
    assert_eq!(window.current()?, [], "none current");
    window.key(Key::Menu);
    assert_eq!(
        window.menu_keys.borrow().len(),
        1,
        "the key asked for the menu"
    );
    assert!(egui::Popup::is_id_open(&window.ctx, menu), "the menu open");
    window.settle(idle());
    assert_eq!(window.current()?, [], "none current while the menu is open");
    egui::Popup::close_id(&window.ctx, menu);
    window.settle(idle());
    assert_eq!(window.selected(), None, "nothing selected");
    assert_eq!(
        window.current()?,
        [(1, 0)],
        "the first enabled row's first cell"
    );

    let mut window = Window::new();
    window.click_empty()?;
    window.key(Key::Menu);
    assert_eq!(
        window.menu_keys.borrow().len(),
        1,
        "the key asked for the menu"
    );
    window.settle(idle());
    window.settle(idle());
    assert_eq!(window.current()?, [], "no menu opened: none current");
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
        // past the double-click interval: a click of its own, no double click's second
        window.rest();
        window.click_cell(ctrl_click.0, ctrl_click.1, true)?;
        assert_eq!(window.selected(), None, "the Ctrl+click on {ctrl_click:?}");
        assert_eq!(window.ringed()?, [current], "{ctrl_click:?}");
        window.key_with(Modifiers::CTRL, Key::Space);
        assert_eq!(window.selected(), Some(2), "Ctrl+Space");
        assert!(window.ringed()?.is_empty());
    }
    Ok(())
}

/// K274 (6): Up and Down pass over a disabled row; a click on it with none current gives the
/// view the focus and leaves none current, nothing selected.
#[test]
fn the_keys_pass_over_a_disabled_row() -> TestResult {
    use egui::Key;
    let mut window = Window::new();
    window.disabled.replace(vec![1]);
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
    window.disabled.replace(vec![1]);
    window.click_cell(2, 0, false)?;
    window.key(Key::ArrowUp);
    assert_eq!(window.selected(), Some(0), "Up from a click");
    window.key(Key::ArrowUp);
    assert_eq!(window.selected(), Some(0), "a second Up");
    assert_eq!(window.current()?, [(0, 0)]);

    let mut window = Window::new();
    window.disabled.replace(vec![1]);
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

/// K271 (5), K274 (1), K277: the table keeps Tab: Tab and Shift+Tab move the current cell along
/// the rows, from a row's last cell to the next row's first and from the last cell to the first,
/// each choosing its row, the focus kept in the table; Ctrl+Tab and Ctrl+Shift+Tab move it alike
/// and turn the row's selection over: in the selected row they deselect it, onto another row
/// they select that.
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
    assert_eq!(window.selected(), None, "Ctrl+Tab in the selected row");
    assert_eq!(window.ringed()?, [(1, 2)], "Ctrl+Tab");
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
    // the press's wait over, which would scroll back to row 2 (kde-more.md K303, K348)
    window.rest();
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
    // past the double-click interval: a click of its own, no double click's second
    window.rest();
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

/// Where a press lands in [`a_press_elsewhere_keeps_the_current_item`].
#[derive(Clone, Copy, Debug)]
enum Press {
    DisabledRow,
    Header,
    Handle,
    HandleDrag,
    Under,
    Groove,
}

/// K276 (1)-(5), the ruling's B1, B1a and T10: with a cell current, its row selected or not, a
/// press on a disabled row, a header section, the handle between two (pressed alone or dragged),
/// the room under the rows or the scroll bar's groove keeps the view's focus, the current item,
/// its selection and its ring; Down then goes on from it, scrolling back to it.
#[test]
fn a_press_elsewhere_keeps_the_current_item() -> TestResult {
    use Press::*;
    for press in [DisabledRow, Header, Handle, HandleDrag, Under, Groove] {
        for selected in [true, false] {
            let mut window = if matches!(press, Groove) {
                Window::of(12, false)
            } else {
                Window::new()
            };
            window.resizable.set(matches!(press, Handle | HandleDrag));
            if matches!(press, DisabledRow) {
                window.disabled.replace(vec![4]);
            }
            window.settle(idle());
            window.click_cell(2, 1, false)?;
            if !selected {
                window.rest();
                window.click_cell(2, 1, true)?;
            }
            let case = format!("{press:?}, selected {selected}");
            let titles = window.titles.borrow().clone();
            let [first, second, ..] = titles.as_slice() else {
                return Err("titles".into());
            };
            let handle = egui::pos2(0.5 * (first.right() + second.left()), first.center().y);
            let top = window.cell(0, 0)?.top();
            match press {
                DisabledRow => window.click_cell(4, 1, false)?,
                Header => window.click_title(2)?,
                Handle => window.click_at(handle, false),
                HandleDrag => {
                    window.drag(handle, handle + egui::vec2(20.0, 0.0))?;
                    let width = window.cell(2, 0)?.width();
                    assert!(width > first.width() + 10.0, "{case}: resized, {width}");
                }
                Under => window.click_empty()?,
                Groove => {
                    let (view, table) = (*window.view.borrow(), *window.table.borrow());
                    window.click_at(egui::pos2(table.right() - 4.0, view.bottom() - 5.0), false);
                    window.rest();
                    let now = window.cell(0, 0)?.top();
                    assert!(now < top, "{case}: the groove scrolls, {view:?} {table:?}");
                }
            }
            assert!(window.table_focused(), "{case}: the focus");
            let kept = selected.then_some(2);
            assert_eq!(window.selected(), kept, "{case}: the selection kept");
            if !matches!(press, Groove) {
                let ring: &[(usize, usize)] = if selected { &[] } else { &[(2, 1)] };
                assert_eq!(window.ringed()?, ring, "{case}: the ring kept");
            }
            window.key(egui::Key::ArrowDown);
            window.rest();
            assert_eq!(window.selected(), Some(3), "{case}: Down from row 2");
            assert_eq!(window.current()?, [(3, 1)], "{case}: Down");
        }
    }
    Ok(())
}

/// The ruling's T1 and B10 (D2: KDE's table makes none current, a defect not copied), K275 (2),
/// K277: with the first row disabled the focus makes the first enabled row's first cell current,
/// unselected; with none current, after a press on the disabled row, a moving key makes it
/// current and selects it.
#[test]
fn the_focus_passes_a_disabled_first_row() -> TestResult {
    use egui::Key;
    let mut window = Window::new();
    window.disabled.replace(vec![0]);
    window.focus_button(0)?;
    window.key(Key::Tab);
    assert_eq!(window.ringed()?, [(1, 0)], "the Tab");
    assert_eq!(window.selected(), None);
    for key in [
        Key::ArrowDown,
        Key::ArrowUp,
        Key::Home,
        Key::End,
        Key::PageUp,
    ] {
        let mut window = Window::new();
        window.disabled.replace(vec![0]);
        window.settle(idle());
        window.click_cell(0, 1, false)?;
        assert!(window.table_focused(), "{key:?}: the press focuses");
        assert!(window.ringed()?.is_empty(), "{key:?}: none current");
        window.key(key);
        assert_eq!(window.selected(), Some(1), "{key:?}");
        assert_eq!(window.current()?, [(1, 0)], "{key:?}");
    }
    Ok(())
}

/// The ruling's B2, K275 (4): every row disabled, the focus makes none current, the keys do
/// nothing, and Tab goes on to the next widget.
#[test]
fn every_row_disabled_leaves_none_current() -> TestResult {
    use egui::{Key, Modifiers};
    let mut window = Window::new();
    window.disabled.replace((0..ROWS).collect());
    window.focus_button(0)?;
    window.key(Key::Tab);
    assert!(window.table_focused(), "the Tab");
    let disabled_ring = egui::Color32::from_rgb(0x22, 0x25, 0x28);
    for key in [Key::ArrowDown, Key::End, Key::Space] {
        window.key(key);
        assert_eq!(window.selected(), None, "{key:?}");
        assert!(window.ringed()?.is_empty(), "{key:?}");
        assert!(window.ringed_in(disabled_ring)?.is_empty(), "{key:?}");
    }
    window.key_with(Modifiers::CTRL, Key::Space);
    assert_eq!(window.selected(), None, "Ctrl+Space");
    window.key(Key::Tab);
    let after = window.buttons.borrow().get(1).map(|b| b.id);
    assert_eq!(window.ctx.memory(|m| m.focused()), after, "Tab leaves");
    Ok(())
}

/// kde-more.md K295: a table of no rows takes the focus from a Tab and lets the next Tab go on to the
/// widget after it, and a Shift+Tab to the one before, as a `QTableWidget` of no rows does.
#[test]
fn a_table_of_no_rows_lets_tab_go_on() -> TestResult {
    use egui::{Key, Modifiers};
    for (modifiers, to) in [(Modifiers::NONE, 1), (Modifiers::SHIFT, 0)] {
        let mut window = Window::of(0, false);
        window.focus_button(0)?;
        window.key(Key::Tab);
        assert!(window.table_focused(), "the Tab in");
        window.key_with(modifiers, Key::Tab);
        let button = window.buttons.borrow().get(to).map(|b| b.id);
        assert_eq!(
            window.ctx.memory(|m| m.focused()),
            button,
            "{modifiers:?} Tab leaves to button {to}"
        );
    }
    Ok(())
}

/// A pass of a button, then a table of no rows under kde-breeze dark whose header holds a title
/// and a `TextEdit` the application put in a cell, `filter` its text, the table's focus laid by
/// the application where `focused` ([`Table::focused`]); the button's and the edit's ids.
fn empty_table_pass(
    ctx: &egui::Context,
    input: egui::RawInput,
    filter: &mut String,
    focused: Option<bool>,
) -> (egui::Id, egui::Id) {
    let mut ids = (egui::Id::NULL, egui::Id::NULL);
    let _ = pass(ctx, input, |ui| {
        ids.0 = ui.button("before").id;
        let mut table = Table::new(ui).row_count(0);
        if let Some(focused) = focused {
            table = table.focused(focused);
        }
        table.show(|builder, look| {
            let builder = builder
                .sense(egui::Sense::click())
                .auto_shrink(false)
                .min_scrolled_height(120.0)
                .max_scroll_height(120.0);
            look.columns(builder, [tables::Column::exact(120.0); 2])
                .header(look.header_height(), |mut row| {
                    let _ = look.title(&mut row, "0", None);
                    let _ = row.col(|ui| {
                        ids.1 = ui.text_edit_singleline(filter).id;
                    });
                })
                .body(|mut body| {
                    let _: Rows<'_> = look.body(&mut body);
                });
        });
        let _ = ui.button("after");
    });
    ids
}

/// Review R, must 1: a table of no rows leaves the focus of a widget the application put in a
/// header cell, a filter's `TextEdit`, where only a title's goes to the view's own stop: the
/// edit keeps the focus from pass to pass and takes every letter typed.
#[test]
fn a_header_cells_edit_keeps_the_focus_in_a_table_of_no_rows() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_atlas(&atlas_of(&theme, |ctx| ctx));
    ctx.set_theme(egui::Theme::Dark);
    let mut filter = String::new();
    let (_, edit) = empty_table_pass(&ctx, idle(), &mut filter, None);
    ctx.memory_mut(|m| m.request_focus(edit));
    for letter in ["a", "b", "c"] {
        let input = egui::RawInput {
            events: vec![egui::Event::Text(letter.to_owned())],
            focused: true,
            ..Default::default()
        };
        let _ = empty_table_pass(&ctx, input, &mut filter, None);
        for _ in 0..3 {
            let _ = empty_table_pass(&ctx, idle(), &mut filter, None);
        }
        assert_eq!(ctx.memory(|m| m.focused()), Some(edit), "after {letter:?}");
    }
    assert_eq!(filter, "abc");
    Ok(())
}

/// Review R, must 1: a Tab into a table of no rows whose focus the application lays
/// ([`Table::focused`]), which lays no stop of its own, leaves the focus on the title it reached,
/// not lost.
#[test]
fn a_tab_into_an_empty_table_the_application_focuses_keeps_the_focus() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_atlas(&atlas_of(&theme, |ctx| ctx));
    ctx.set_theme(egui::Theme::Dark);
    let mut filter = String::new();
    let (before, edit) = empty_table_pass(&ctx, idle(), &mut filter, Some(false));
    ctx.memory_mut(|m| m.request_focus(before));
    let _ = empty_table_pass(&ctx, idle(), &mut filter, Some(false));
    let _ = empty_table_pass(&ctx, tab(), &mut filter, Some(false));
    let title = ctx.memory(|m| m.focused());
    assert!(
        title.is_some() && title != Some(before) && title != Some(edit),
        "the Tab reached the title: {title:?}"
    );
    for _ in 0..4 {
        let _ = empty_table_pass(&ctx, idle(), &mut filter, Some(true));
    }
    assert_eq!(ctx.memory(|m| m.focused()), title, "the focus kept");
    Ok(())
}

/// The ruling's T2, T3 (K275 (2)) and L2's rule: PageDown, PageUp, Ctrl+Home and Ctrl+End go
/// to the nearest enabled row short of a disabled target, the row selected.
#[test]
fn page_and_corner_keys_stop_short_of_a_disabled_row() -> TestResult {
    use egui::{Key, Modifiers};
    let mut window = Window::of(12, false);
    window.height.set(166.0);
    window.disabled.replace(vec![0, 6, 11]);
    window.settle(idle());
    window.click_cell(1, 1, false)?;
    // a page is five rows: from row 1 PageDown aims at row 6, from row 10 at row 11, from row 5
    // PageUp at row 0
    for (modifiers, key, row, column) in [
        (Modifiers::NONE, Key::PageDown, 5, 1),
        (Modifiers::NONE, Key::PageDown, 10, 1),
        (Modifiers::NONE, Key::PageDown, 10, 1),
        (Modifiers::NONE, Key::PageUp, 5, 1),
        (Modifiers::NONE, Key::PageUp, 1, 1),
        (Modifiers::CTRL, Key::End, 10, 2),
        (Modifiers::CTRL, Key::Home, 1, 0),
    ] {
        window.key_with(modifiers, key);
        window.rest();
        let case = format!("{modifiers:?} {key:?}");
        assert!(window.in_view(row)?, "{case}: row {row} in view");
        assert_eq!(window.selected(), Some(row), "{case}");
        assert_eq!(window.current()?, [(row, column)], "{case}");
    }
    Ok(())
}

/// Item 3 of round P, K274 (1), K275 (2): in a 166 px view of 12 rows, five wholly in view, one
/// page is those five rows: PageDown from the first cell chooses (5, 0), scrolled wholly into
/// view, and PageUp goes back to (0, 0).
#[test]
fn a_page_is_the_rows_wholly_in_view() -> TestResult {
    use egui::Key;
    let mut window = Window::of(12, false);
    window.height.set(166.0);
    window.settle(idle());
    let view = *window.view.borrow();
    let whole = (0..12)
        .filter(|&row| window.in_view(row).unwrap_or(false))
        .count();
    assert_eq!(whole, 5, "five rows wholly in the {view:?}");
    window.focus_button(0)?;
    window.key(Key::Tab);
    window.key(Key::PageDown);
    window.rest();
    assert_eq!(window.selected(), Some(5), "PageDown");
    assert!(window.in_view(5)?, "row 5 wholly in view");
    assert!(!window.in_view(0)?, "scrolled");
    assert_eq!(window.current()?, [(5, 0)]);
    window.key(Key::PageUp);
    window.rest();
    assert_eq!(window.selected(), Some(0), "PageUp");
    assert!(window.in_view(0)?, "row 0 wholly in view");
    Ok(())
}

/// K277, the ruling's T8: Tab and Shift+Tab pass over a disabled row between enabled ones; the
/// wrap lands on the far end's own cell, and where its row is disabled the key goes on to the
/// next widget, the current cell and the selection kept.
#[test]
fn tab_passes_a_disabled_row_and_leaves_at_a_disabled_end() -> TestResult {
    use egui::{Key, Modifiers};
    let made = |disabled: usize| -> Result<Window, String> {
        let mut window = Window::of(12, false);
        window.height.set(400.0);
        window.disabled.replace(vec![disabled]);
        window.settle(idle());
        Ok(window)
    };
    let mut window = made(5)?;
    window.click_cell(4, 2, false)?;
    window.key(Key::Tab);
    assert_eq!(window.selected(), Some(6), "Tab past row 5");
    assert_eq!(window.current()?, [(6, 0)]);
    window.shift_tab();
    assert_eq!(window.selected(), Some(4), "Shift+Tab past row 5");
    assert_eq!(window.current()?, [(4, 2)]);

    let mut window = made(11)?;
    window.click_cell(10, 2, false)?;
    window.key(Key::Tab);
    assert_eq!(window.selected(), Some(0), "row 11 disabled: the wrap");
    assert_eq!(window.current()?, [(0, 0)]);

    let mut window = made(0)?;
    window.click_cell(11, 2, false)?;
    window.key(Key::Tab);
    let after = window.buttons.borrow().get(1).map(|b| b.id);
    assert_eq!(
        window.ctx.memory(|m| m.focused()),
        after,
        "row 0 disabled: Tab leaves"
    );
    assert_eq!(window.selected(), Some(11), "the selection kept");
    window.focus_button(0)?;
    window.key(Key::Tab);
    assert_eq!(window.selected(), Some(11));
    assert_eq!(window.current()?, [(11, 2)], "the current cell kept");
    window.click_cell(1, 0, false)?;
    window.key_with(Modifiers::SHIFT, Key::Tab);
    assert_eq!(
        window.selected(),
        Some(11),
        "Shift+Tab wraps to the last cell"
    );
    assert_eq!(window.current()?, [(11, 2)]);
    Ok(())
}

/// kde-more.md K291 (M17, M18): Tab and Shift+Tab past two and three disabled rows side by
/// side, the wrap past two disabled rows at either end, and the wrap onto a disabled last row
/// or first row, which lets the key go on, the current cell kept.
#[test]
fn tab_passes_several_disabled_rows_as_kde_measured() -> TestResult {
    use egui::{Key, Modifiers};
    let made = |disabled: Vec<usize>| -> Result<Window, String> {
        let mut window = Window::of(12, false);
        window.height.set(400.0);
        window.disabled.replace(disabled);
        window.settle(idle());
        Ok(window)
    };
    for (disabled, beyond) in [(vec![5, 6], 7), (vec![5, 6, 7], 8)] {
        let mut window = made(disabled.clone())?;
        window.click_cell(4, 2, false)?;
        window.key(Key::Tab);
        assert_eq!(window.current()?, [(beyond, 0)], "{disabled:?}: Tab");
        assert_eq!(window.selected(), Some(beyond));
        window.shift_tab();
        assert_eq!(window.current()?, [(4, 2)], "{disabled:?}: Shift+Tab");
        assert_eq!(window.selected(), Some(4));
    }

    let mut window = made(vec![10, 11])?;
    window.click_cell(9, 2, false)?;
    window.key(Key::Tab);
    assert_eq!(
        window.current()?,
        [(0, 0)],
        "rows 10, 11 disabled: Tab wraps"
    );
    window.key_with(Modifiers::SHIFT, Key::Tab);
    let before = window.buttons.borrow().first().map(|b| b.id);
    assert_eq!(
        window.ctx.memory(|m| m.focused()),
        before,
        "rows 10, 11 disabled: Shift+Tab from the first cell leaves"
    );
    window.key(Key::Tab);
    assert_eq!(window.current()?, [(0, 0)], "the current cell kept");

    let mut window = made(vec![0, 1])?;
    window.click_cell(2, 0, false)?;
    window.key_with(Modifiers::SHIFT, Key::Tab);
    assert_eq!(
        window.current()?,
        [(11, 2)],
        "rows 0, 1 disabled: Shift+Tab wraps"
    );
    window.key(Key::Tab);
    let after = window.buttons.borrow().get(1).map(|b| b.id);
    assert_eq!(
        window.ctx.memory(|m| m.focused()),
        after,
        "rows 0, 1 disabled: Tab from the last cell leaves"
    );
    window.focus_button(0)?;
    window.key(Key::Tab);
    assert_eq!(window.current()?, [(11, 2)], "the current cell kept");
    Ok(())
}

/// K275 (5), K277, the ruling's B6, B7, B8, B9 and F4: a current row disabled later stays
/// current, ringed in `list.item_focus` asked with `DISABLED` (#222528 dark, #fafcfe light),
/// never drawn selected though the application holds it so; Space and Ctrl+Space choose
/// nothing, Left, Right, Home and End change nothing, and Down, Up and Tab go on from it.
#[test]
fn a_current_row_disabled_later_keeps_its_place() -> TestResult {
    use egui::{Key, Modifiers};
    let dark = egui::Color32::from_rgb(0x22, 0x25, 0x28);
    let light = egui::Color32::from_rgb(0xfa, 0xfc, 0xfe);
    for selected in [false, true] {
        let mut window = Window::new();
        window.click_cell(2, 1, false)?;
        if !selected {
            window.rest();
            window.click_cell(2, 1, true)?;
        }
        window.disabled.replace(vec![2]);
        window.settle(idle());
        let case = format!("selected {selected}");
        assert!(window.table_focused(), "{case}: the focus kept");
        assert!(window.ringed()?.is_empty(), "{case}: not the enabled ring");
        assert_eq!(
            window.ringed_in(dark)?,
            [(2, 1)],
            "{case}: the disabled ring"
        );
        let held = selected.then_some(2);
        for key in [
            Key::Space,
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::Home,
            Key::End,
        ] {
            window.key(key);
            assert_eq!(window.selected(), held, "{case}: {key:?}");
            assert_eq!(window.ringed_in(dark)?, [(2, 1)], "{case}: {key:?}");
        }
        window.key_with(Modifiers::CTRL, Key::Space);
        assert_eq!(window.selected(), held, "{case}: Ctrl+Space");
        window.ctx.set_theme(egui::Theme::Light);
        window.settle(idle());
        assert_eq!(window.ringed_in(light)?, [(2, 1)], "{case}: light");
        window.ctx.set_theme(egui::Theme::Dark);
        window.settle(idle());
        window.key(Key::ArrowDown);
        assert_eq!(window.selected(), Some(3), "{case}: Down");
        assert_eq!(window.current()?, [(3, 1)], "{case}: Down");
    }
    for (key, row, column) in [(Key::ArrowUp, 1, 1), (Key::Tab, 3, 0)] {
        let mut window = Window::new();
        window.click_cell(2, 1, false)?;
        window.disabled.replace(vec![2]);
        window.settle(idle());
        window.key(key);
        assert_eq!(window.selected(), Some(row), "{key:?}");
        assert_eq!(window.current()?, [(row, column)], "{key:?}");
    }
    Ok(())
}

/// K275 (1), the ruling's F1 and F2: the hover is the cell's under the pointer, on an enabled
/// and on a disabled row, the row's other cells as at rest; on a disabled cell
/// `list.highlight(DISABLED | HOVER)`'s fill, #17191c within one 8-bit step.
#[test]
fn the_hover_lights_the_cell_under_the_pointer() -> TestResult {
    let at_rest = |window: &Window, at: egui::Pos2| {
        let picture = Picture::of(&window.ctx, window.out.shapes.clone());
        picture.at(egui::Color32::BLACK, at)
    };
    for disabled in [false, true] {
        let mut window = Window::new();
        if disabled {
            window.disabled.replace(vec![2]);
        }
        window.settle(idle());
        let spot = |cell: egui::Rect| egui::pos2(cell.right() - 6.0, cell.bottom() - 4.0);
        let spots = [0, 1, 2].map(|column| window.cell(2, column).map(spot));
        let [a, b, c] = spots;
        let (a, b, c) = (a?, b?, c?);
        let before = [a, b, c].map(|at| at_rest(&window, at));
        let mut input = idle();
        input
            .events
            .push(egui::Event::PointerMoved(window.cell(2, 1)?.center()));
        window.settle(input);
        let after = [a, b, c].map(|at| at_rest(&window, at));
        let case = format!("disabled {disabled}");
        assert_eq!(after[0], before[0], "{case}: the cell before");
        assert_eq!(after[2], before[2], "{case}: the cell after");
        assert_ne!(after[1], before[1], "{case}: the hovered cell");
        if disabled {
            let near = |a: u8, b: u8| a.abs_diff(b) <= 1;
            let [r, g, bl, _] = after[1].to_array();
            assert!(
                near(r, 0x17) && near(g, 0x19) && near(bl, 0x1c),
                "{case}: {:?}",
                after[1]
            );
        }
    }
    Ok(())
}

/// Probe Q2 (K478): on a selected row of a focused table too the hover is the cell's under the
/// pointer alone, `list.highlight(SELECTED | HOVER)`'s fill, KDE's opaque #44bfff in light and
/// dark, the row's other cells kde-breeze's selected #3daee9 as at rest.
#[test]
fn on_a_selected_row_the_hover_lights_the_cell_under_the_pointer() -> TestResult {
    let hex = |s: &str| egui::Color32::from_hex(s).map_err(|e| format!("{s}: {e:?}"));
    let (selected, hovered) = (hex("#3daee9")?, hex("#44bfff")?);
    let mut window = Window::new();
    window.click_cell(2, 0, false)?;
    assert_eq!(window.selected(), Some(2), "the click");
    let mut away = idle();
    away.events.push(egui::Event::PointerGone);
    window.settle(away);
    let spot = |cell: egui::Rect| egui::pos2(cell.right() - 6.0, cell.bottom() - 4.0);
    let spots = [0, 1, 2].map(|column| window.cell(2, column).map(spot));
    let [a, b, c] = spots;
    let spots = [a?, b?, c?];
    let colours = |window: &Window| {
        let picture = Picture::of(&window.ctx, window.out.shapes.clone());
        spots.map(|at| picture.at(egui::Color32::BLACK, at))
    };
    assert_eq!(colours(&window), [selected; 3], "the row at rest");
    let mut input = idle();
    input
        .events
        .push(egui::Event::PointerMoved(window.cell(2, 1)?.center()));
    window.settle(input);
    assert_eq!(
        colours(&window),
        [selected, hovered, selected],
        "the cell under the pointer"
    );
    Ok(())
}

/// Probe Q29 (K719, K307): on a selected row of a table without the focus, the focus on a
/// button beside it, the hover is the cell's under the pointer alone, light #d8efff on the row's
/// #c2e0f5, dark #1e485e on #1b4155 (`list.highlight(SELECTED | HOVER)` in an unfocused view).
#[test]
fn on_a_selected_row_of_a_view_without_the_focus_the_hover_lights_its_cell() -> TestResult {
    let hex = |s: &str| egui::Color32::from_hex(s).map_err(|e| format!("{s}: {e:?}"));
    let mut window = Window::new();
    window.click_cell(1, 0, false)?;
    assert_eq!(window.selected(), Some(1), "the click");
    window.focus_button(0)?;
    let mut away = idle();
    away.events.push(egui::Event::PointerGone);
    window.settle(away);
    let spot = |cell: egui::Rect| egui::pos2(cell.right() - 6.0, cell.bottom() - 4.0);
    let spots = [0, 1, 2].map(|column| window.cell(1, column).map(spot));
    let [a, b, c] = spots;
    let spots = [a?, b?, c?];
    let colours = |window: &Window| {
        let picture = Picture::of(&window.ctx, window.out.shapes.clone());
        spots.map(|at| picture.at(egui::Color32::BLACK, at))
    };
    let mut input = idle();
    input
        .events
        .push(egui::Event::PointerMoved(window.cell(1, 1)?.center()));
    window.settle(input);
    for (scheme, selected, hovered) in [
        (egui::Theme::Dark, "#1b4155", "#1e485e"),
        (egui::Theme::Light, "#c2e0f5", "#d8efff"),
    ] {
        window.ctx.set_theme(scheme);
        window.settle(idle());
        assert!(!window.table_focused(), "{scheme:?}: the focus elsewhere");
        let (selected, hovered) = (hex(selected)?, hex(hovered)?);
        assert_eq!(
            colours(&window),
            [selected, hovered, selected],
            "{scheme:?}: the cell under the pointer"
        );
    }
    Ok(())
}

/// Probe Q2 (K479): a disabled view draws a hover too, on the cell under the pointer alone:
/// on an unselected row kde-breeze dark's #16191b within a step (`list.highlight(DISABLED |
/// HOVER)`), on the selected row #222528 (`DISABLED | SELECTED | HOVER`), the row's other cells
/// as at rest.
#[test]
fn a_disabled_view_lights_the_cell_under_the_pointer() -> TestResult {
    for (row, want) in [(2, [0x16, 0x19, 0x1b]), (1, [0x22, 0x25, 0x28])] {
        let mut window = Window::new();
        window.click_cell(1, 0, false)?;
        window.off.set(true);
        let mut away = idle();
        away.events.push(egui::Event::PointerGone);
        window.settle(away);
        let spot = |cell: egui::Rect| egui::pos2(cell.right() - 6.0, cell.bottom() - 4.0);
        let spots = [0, 1, 2].map(|column| window.cell(row, column).map(spot));
        let [a, b, c] = spots;
        let spots = [a?, b?, c?];
        let colours = |window: &Window| {
            let picture = Picture::of(&window.ctx, window.out.shapes.clone());
            spots.map(|at| picture.at(egui::Color32::BLACK, at))
        };
        let before = colours(&window);
        let mut input = idle();
        input
            .events
            .push(egui::Event::PointerMoved(window.cell(row, 1)?.center()));
        window.settle(input);
        let after = colours(&window);
        let case = format!("row {row}");
        assert_eq!([after[0], after[2]], [before[0], before[2]], "{case}");
        let near = |a: u8, b: u8| a.abs_diff(b) <= 1;
        let [r, g, b, _] = after[1].to_array();
        assert!(
            near(r, want[0]) && near(g, want[1]) && near(b, want[2]),
            "{case}: {:?}, before {:?}",
            after[1],
            before[1]
        );
    }
    Ok(())
}

/// K275 (7), K277, the ruling's E1 to E6: rows inserted at the current row's number or before
/// it move it by their count, removed before it move it back, inserted or removed after it
/// change nothing; the current row removed, the next enabled row is current in its column and
/// selected, the last row's removal makes the row before current, and the view keeps the focus
/// and does not scroll where the new current row's place before the removal is in view.
#[test]
fn rows_inserted_and_removed_move_the_current_item() -> TestResult {
    let mut window = Window::of(8, false);
    window.click_cell(2, 1, false)?;
    window.rest();
    window.click_cell(2, 1, true)?;
    for (inserted, at, count, row) in [
        (true, 0, 1, 3),
        (true, 3, 2, 5),
        (true, 6, 1, 5),
        (false, 0, 2, 3),
        (false, 4, 1, 3),
    ] {
        window.change(inserted, at, count);
        let case = format!("inserted {inserted}, at {at}, {count}");
        assert!(window.table_focused(), "{case}: the focus kept");
        assert_eq!(window.selected(), None, "{case}");
        assert_eq!(window.ringed()?, [(row, 1)], "{case}");
    }

    let mut window = Window::of(12, false);
    window.height.set(166.0);
    window.disabled.replace(vec![3]);
    window.settle(idle());
    window.click_cell(2, 1, false)?;
    let top = window.cell(0, 0)?.top();
    // row 2 removed, the disabled row after it is row 2 now
    window.disabled.replace(vec![2]);
    window.change(false, 2, 1);
    assert!(window.table_focused(), "the focus kept");
    assert_eq!(window.selected(), Some(3), "the next enabled row selected");
    assert_eq!(window.current()?, [(3, 1)]);
    assert_eq!(window.cell(0, 0)?.top(), top, "in view: no scroll");

    let mut window = Window::new();
    window.click_cell(ROWS - 1, 2, false)?;
    window.change(false, ROWS - 1, 1);
    assert_eq!(
        window.selected(),
        Some(ROWS - 2),
        "the last removed: the row before"
    );
    assert_eq!(window.current()?, [(ROWS - 2, 2)]);
    Ok(())
}

/// K277, the ruling's T6: Control with a key moves as the key and turns the target row's
/// selection over: Ctrl+Right in the selected row deselects it, Ctrl+Left at column 0 changes
/// nothing, Ctrl+Down onto another row selects it alone, Ctrl+Home from the selected first row
/// deselects it, Ctrl+End selects the last row.
#[test]
fn control_keys_turn_the_target_rows_selection_over() -> TestResult {
    use egui::{Key, Modifiers};
    let ctrl = Modifiers::CTRL;
    let mut window = Window::of(12, false);
    window.height.set(400.0);
    window.settle(idle());
    window.click_cell(5, 1, false)?;
    window.key_with(ctrl, Key::ArrowRight);
    assert_eq!(window.selected(), None, "Ctrl+Right in the selected row");
    assert_eq!(window.ringed()?, [(5, 2)]);
    window.click_cell(5, 0, false)?;
    window.key_with(ctrl, Key::ArrowLeft);
    assert_eq!(window.selected(), Some(5), "Ctrl+Left at column 0");
    window.key_with(ctrl, Key::ArrowDown);
    assert_eq!(window.selected(), Some(6), "Ctrl+Down");
    assert_eq!(window.current()?, [(6, 0)]);
    window.key_with(ctrl, Key::ArrowUp);
    assert_eq!(window.selected(), Some(5), "Ctrl+Up");
    window.click_cell(0, 2, false)?;
    window.key_with(ctrl, Key::Home);
    assert_eq!(
        window.selected(),
        None,
        "Ctrl+Home in the selected first row"
    );
    assert_eq!(window.ringed()?, [(0, 0)]);
    window.key_with(ctrl, Key::End);
    assert_eq!(window.selected(), Some(11), "Ctrl+End");
    assert_eq!(window.current()?, [(11, 2)]);
    Ok(())
}

/// K276 (6): where the application selects several rows, a plain Down selects the row reached
/// alone, and Ctrl+Up and Ctrl+Down move the current cell and keep the selection, the ring on
/// an unselected row reached.
#[test]
fn several_selected_a_ctrl_move_keeps_them() -> TestResult {
    use egui::{Key, Modifiers};
    let mut window = Window::new();
    window.multi.set(true);
    window.click_cell(1, 0, false)?;
    window.click_cell(3, 0, true)?;
    assert_eq!(
        *window.several.borrow(),
        [1, 3].into(),
        "the Ctrl+click adds"
    );
    window.key_with(Modifiers::CTRL, Key::ArrowUp);
    assert_eq!(
        *window.several.borrow(),
        [1, 3].into(),
        "Ctrl+Up keeps them"
    );
    assert_eq!(window.ringed()?, [(2, 0)], "the ring on row 2");
    window.key(Key::ArrowDown);
    assert_eq!(*window.several.borrow(), [3].into(), "Down: row 3 alone");
    Ok(())
}

/// kde-more.md K380: where the application selects several rows (2 to 5), a right press on a row inside
/// the selection makes it current and keeps the selection, the row reporting no click but its
/// own secondary click; one on a row outside it makes that row current and selected alone; the
/// view keeps the focus. The middle button, not measured, as the right.
#[test]
fn a_right_press_inside_a_selection_keeps_it() -> TestResult {
    for button in [egui::PointerButton::Secondary, egui::PointerButton::Middle] {
        let mut window = Window::of(10, false);
        window.height.set(400.0);
        window.multi.set(true);
        window.settle(idle());
        window.click_cell(2, 0, false)?;
        for row in 3..=5 {
            window.click_cell(row, 0, true)?;
        }
        let all: std::collections::BTreeSet<usize> = (2..=5).collect();
        assert_eq!(*window.several.borrow(), all, "rows 2 to 5 selected");
        let press = |window: &mut Window, row: usize| -> TestResult {
            let at = window.cell(row, 1)?.center();
            for pressed in [true, false] {
                window.pass(egui::RawInput {
                    events: vec![
                        egui::Event::PointerMoved(at),
                        egui::Event::PointerButton {
                            pos: at,
                            button,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    focused: true,
                    ..Default::default()
                });
            }
            window.settle(idle());
            Ok(())
        };
        window.secondary.set(None);
        press(&mut window, 3)?;
        assert_eq!(*window.several.borrow(), all, "{button:?}: inside, kept");
        assert!(window.table_focused(), "{button:?}: the focus kept");
        let secondary = (button == egui::PointerButton::Secondary).then_some(3);
        assert_eq!(
            window.secondary.get(),
            secondary,
            "{button:?}: its own click"
        );
        let several = window.several.replace(Default::default());
        assert_eq!(window.current()?, [(3, 1)], "{button:?}: row 3 current");
        *window.several.borrow_mut() = several;
        press(&mut window, 8)?;
        assert_eq!(
            *window.several.borrow(),
            [8].into(),
            "{button:?}: outside, row 8 alone"
        );
        assert!(window.table_focused(), "{button:?}: the focus kept");
        let several = window.several.replace(Default::default());
        assert_eq!(window.current()?, [(8, 1)], "{button:?}: row 8 current");
        *window.several.borrow_mut() = several;
    }
    Ok(())
}

/// Review S, should 5, kde-more.md K300, K380: `Look::chosen_by_press` tells the row a
/// press chose in the pass it went down in, for an application that selects there, as KDE's
/// table: a left press on an enabled row not shown selected (on a selected one its release
/// chooses, K446, K447), a right or a middle one on a row not shown selected;
/// `Look::pressed_row` the row and the button, for a context menu at the press; neither in the
/// release's pass nor on a disabled row.
#[test]
fn a_press_tells_its_row_at_the_press() -> TestResult {
    use egui::PointerButton::{Middle, Primary, Secondary};
    let mut window = Window::of(8, false);
    window.height.set(400.0);
    window.disabled.borrow_mut().push(5);
    window.settle(idle());
    window.click_cell(3, 0, false)?;
    assert_eq!(window.selected(), Some(3));
    let press = |window: &mut Window, row: usize, button, pressed| -> TestResult {
        let at = window.cell(row, 1)?.center();
        window.pass(egui::RawInput {
            events: vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            focused: true,
            ..Default::default()
        });
        Ok(())
    };
    let cases = [
        (1, Primary, Some(1)),
        (3, Primary, None),
        (1, Secondary, Some(1)),
        (3, Secondary, None),
        (1, Middle, Some(1)),
        (3, Middle, None),
    ];
    for (row, button, chosen) in cases {
        press(&mut window, row, button, true)?;
        assert_eq!(
            window.by_press.get(),
            (chosen, Some((row, button))),
            "row {row}, {button:?}: at the press"
        );
        press(&mut window, row, button, false)?;
        assert_eq!(
            window.by_press.get(),
            (None, None),
            "row {row}: the release"
        );
        window.settle(idle());
        *window.selected.borrow_mut() = Some(3);
        window.settle(idle());
    }
    press(&mut window, 5, Primary, true)?;
    assert_eq!(window.by_press.get(), (None, None), "a disabled row");
    press(&mut window, 5, Primary, false)?;
    Ok(())
}

/// Review W, must 1 (the side bar's, checked here too): a press and its release in one pass (a
/// tap, a click on a slow frame), which egui sees as a click with no button held on the row, is
/// a press: `Look::chosen_by_press` and `Look::pressed_row` tell its row in that pass, of the
/// left, the right and the middle button.
#[test]
fn a_tap_tells_its_row_as_a_press() -> TestResult {
    use egui::PointerButton::{Middle, Primary, Secondary};
    let mut window = Window::of(8, false);
    window.height.set(400.0);
    window.settle(idle());
    window.click_cell(3, 0, false)?;
    for button in [Primary, Secondary, Middle] {
        let at = window.cell(1, 1)?.center();
        let events = [true, false]
            .into_iter()
            .map(|pressed| egui::Event::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        window.pass(egui::RawInput {
            events: std::iter::once(egui::Event::PointerMoved(at))
                .chain(events)
                .collect(),
            focused: true,
            ..Default::default()
        });
        assert_eq!(
            window.by_press.get(),
            (Some(1), Some((1, button))),
            "{button:?}: the tap"
        );
        window.settle(idle());
        *window.selected.borrow_mut() = Some(3);
        window.settle(idle());
    }
    Ok(())
}

/// Review P, must 1, the ruling's E4: the current last row removed and two rows inserted in its
/// place, told in one pass, make the row before it current and chosen, and the insert after it
/// leaves it there.
#[test]
fn a_removal_then_an_insert_in_one_pass_keep_the_row_before() -> TestResult {
    let mut window = Window::of(10, false);
    window.height.set(400.0);
    window.settle(idle());
    window.click_cell(9, 0, false)?;
    window.changes_at_once(&[(false, 9, 1), (true, 9, 2)]);
    assert!(window.table_focused(), "the focus kept");
    assert_eq!(window.selected(), Some(8), "the row before chosen");
    assert_eq!(window.current()?, [(8, 0)]);
    Ok(())
}

/// Review Q, must 1: the rows before one pass's changes are found by undoing them from the last
/// to the first: of two rows, the current row 1, three rows inserted before it and then the four
/// from row 1 on removed, the current one among them, told in one pass, leave row 0 alone,
/// current and chosen.
#[test]
fn an_insert_then_a_removal_in_one_pass_keep_the_row_before() -> TestResult {
    let mut window = Window::of(2, false);
    window.height.set(400.0);
    window.settle(idle());
    window.click_cell(1, 0, false)?;
    window.changes_at_once(&[(true, 0, 3), (false, 1, 4)]);
    assert!(window.table_focused(), "the focus kept");
    assert_eq!(window.selected(), Some(0), "the row before chosen");
    assert_eq!(window.current()?, [(0, 0)]);
    Ok(())
}

/// The ruling's Addendum 2, E4's scroll (K275 (7), K277): the current row removed, the view
/// scrolls as far as shows the new current row wholly at the place it held before the removal:
/// row 5 current at the view's bottom, row 6 disabled, row 5 removed: the old row 7 is current
/// and the view scrolls two rows, where one would show it at its new place.
#[test]
fn a_removal_scrolls_to_the_new_rows_place_before_it() -> TestResult {
    use egui::Key;
    let mut window = Window::of(12, false);
    window.height.set(166.0);
    window.disabled.replace(vec![6]);
    window.settle(idle());
    window.click_cell(4, 0, false)?;
    window.key(Key::ArrowDown);
    window.rest();
    assert_eq!(window.selected(), Some(5), "Down");
    let view = *window.view.borrow();
    let stride = window.cell(1, 0)?.top() - window.cell(0, 0)?.top();
    let bottom = window.cell(5, 0)?.bottom();
    assert!(window.in_view(5)?, "row 5 in view");
    assert!(bottom + stride > view.bottom(), "row 5 at the bottom");
    let top = window.cell(0, 0)?.top();
    window.disabled.replace(vec![5]);
    window.change(false, 5, 1);
    window.rest();
    assert_eq!(window.selected(), Some(6), "the next enabled row chosen");
    assert_eq!(window.current()?, [(6, 0)]);
    let moved = top - window.cell(0, 0)?.top();
    // half a point: the rows are laid on the pixel grid, a point at scale 1, far finer than a
    // row's stride
    assert!(
        (moved - 2.0 * stride).abs() < 0.5,
        "scrolled {moved}, two rows of {stride}"
    );
    Ok(())
}

/// kde-more.md K287 (M12): the current row 5 removed with every row after it disabled: the
/// nearest row before it that is not disabled is current and chosen (rows 6 to 11 disabled:
/// row 4; rows 4 and 6 to 11: row 3); where no row is left that is not disabled (rows 0 to 4 and
/// 6 to 11), the disabled row 4 before it is current and chosen by none; no scroll in any case.
#[test]
fn a_removal_with_every_row_after_it_disabled_goes_back() -> TestResult {
    for (before, after, want, chosen) in [
        (
            (6..12).collect::<Vec<usize>>(),
            (5..11).collect::<Vec<usize>>(),
            4,
            Some(4),
        ),
        (
            [4].into_iter().chain(6..12).collect(),
            [4].into_iter().chain(5..11).collect(),
            3,
            Some(3),
        ),
        ((0..5).chain(6..12).collect(), (0..11).collect(), 4, None),
    ] {
        let mut window = Window::of(12, false);
        window.height.set(400.0);
        window.disabled.replace(before.clone());
        window.settle(idle());
        window.click_cell(5, 1, false)?;
        window.rest();
        assert_eq!(window.selected(), Some(5), "{before:?}");
        let top = window.cell(0, 0)?.top();
        let ring = if after.contains(&want) {
            // the ring of a disabled current row (K287: #222528)
            egui::Color32::from_rgb(0x22, 0x25, 0x28)
        } else {
            egui::Color32::from_rgb(0x23, 0x26, 0x2a)
        };
        window.disabled.replace(after);
        window.by_removal.replace(Vec::new());
        window.change(false, 5, 1);
        window.rest();
        assert_eq!(
            *window.by_removal.borrow(),
            Vec::from_iter(chosen),
            "{before:?}: chosen_by_removal"
        );
        // where none is chosen the application's selection stays as it was
        assert_eq!(window.selected(), chosen.or(Some(5)), "{before:?}: chosen");
        window.selected.replace(None);
        window.settle(idle());
        assert_eq!(window.ringed_in(ring)?, [(want, 1)], "{before:?}: current");
        assert_eq!(window.cell(0, 0)?.top(), top, "{before:?}: no scroll");
    }
    Ok(())
}

/// kde-more.md K285 (a block holding the current row, `removeRows(5, 2)`: the list's view from
/// row 0 to row 2), the place the new current row held before the removal: six whole rows in
/// view from row 0, row 5 current at the bottom, rows 5 and 6 removed: the old row 7, now 5, is
/// current and chosen, and the view scrolls two rows, to show the place it held, the row 7's;
/// in a body that lays every row and in one that lays the rows in view alone.
#[test]
fn a_block_removed_scrolls_to_the_new_rows_place_before_it() -> TestResult {
    use egui::Key;
    for lazy in [false, true] {
        let mut window = Window::of(12, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.click_cell(4, 0, false)?;
        window.key(Key::ArrowDown);
        window.rest();
        let view = *window.view.borrow();
        let stride = window.cell(1, 0)?.top() - window.cell(0, 0)?.top();
        assert!(window.in_view(5)?, "lazy {lazy}: row 5 in view");
        let bottom = window.cell(5, 0)?.bottom();
        assert!(
            bottom + stride > view.bottom(),
            "lazy {lazy}: row 5 at the bottom"
        );
        let top = window.cell(3, 0)?.top();
        window.change(false, 5, 2);
        window.rest();
        assert_eq!(
            window.selected(),
            Some(5),
            "lazy {lazy}: the old row 7 chosen"
        );
        assert_eq!(window.current()?, [(5, 0)], "lazy {lazy}");
        let moved = top - window.cell(3, 0)?.top();
        // half a point, as in [`a_removal_scrolls_to_the_new_rows_place_before_it`]
        assert!(
            (moved - 2.0 * stride).abs() < 0.5,
            "lazy {lazy}: scrolled {moved}, two rows of {stride}"
        );
    }
    Ok(())
}

/// kde-more.md K298 (the current row removed above the view: row 2 current, the view scrolled to
/// row 6, row 2 removed: the view at row 3 and the new current row 2, the old 3, selected one row
/// above it): the view scrolls up as far as shows the place the new current row held before the
/// removal, the row 3's, and no further, so the new current row stays one row above the view,
/// chosen at once; in a body that lays every row and in one that lays the rows in view alone.
#[test]
fn a_removal_above_the_view_leaves_the_new_row_one_above_it() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.click_cell(2, 0, false)?;
        // the press's wait over (kde-more.md K303, K348)
        window.rest();
        let stride = window.cell(1, 0)?.top() - window.cell(0, 0)?.top();
        window.wheel(6.0 * stride);
        let view = *window.view.borrow();
        let top = window.cell(6, 0)?.top();
        assert!(
            (top - view.top()).abs() < 0.5,
            "lazy {lazy}: the view from row 6, at {top} in {view:?}"
        );
        window.change(false, 2, 1);
        window.rest();
        assert_eq!(
            window.selected(),
            Some(2),
            "lazy {lazy}: the old row 3 chosen"
        );
        let view = *window.view.borrow();
        let top = window.cell(3, 0)?.top();
        // the view stands at row 3's own edge, as KDE's, though egui keeps the cells'
        // `item_spacing.y` between a row it scrolls to and the view's edge
        let margin = window.ctx.global_style().spacing.item_spacing.y;
        assert!(margin > 0.5, "a spacing to keep out: {margin}");
        assert!(
            (top - view.top()).abs() < 0.5,
            "lazy {lazy}: the view from row 3, at {top} in {view:?}"
        );
        let row_2 = window.cell(2, 0).map(|cell| cell.bottom());
        assert!(
            row_2.is_err() || row_2.is_ok_and(|bottom| bottom <= view.top() + 0.5),
            "lazy {lazy}: no part of row 2 in view"
        );
    }
    Ok(())
}

/// Review R, must 2, kde-more.md K285, K298: a block removed with the current row, in a body
/// that lays the rows in view alone, its new current row left outside the view and never laid,
/// is chosen in the pass the removal is told in ([`tables::Look::chosen_by_removal`]): above the
/// view, row 2 current, the view from row 6, rows 2 and 3 removed: the old row 4, now 2, chosen,
/// the view from row 4; below it, the last row wholly in view current, a block of it and more
/// than a page of rows after it removed: the view scrolls down to the place the new current row
/// held, which leaves that row above it, chosen. In a body that lays every row alike.
#[test]
fn a_block_removed_chooses_its_successor_laid_or_not() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(24, lazy);
        window.height.set(166.0);
        window.settle(idle());
        let stride = window.cell(1, 0)?.top() - window.cell(0, 0)?.top();
        // above the view, each press's wait over first (kde-more.md K303, K348)
        window.click_cell(2, 0, false)?;
        window.rest();
        window.wheel(6.0 * stride);
        let (rows, key) = window.data.get();
        window.data.set((rows - 2, key));
        window.changes.borrow_mut().push((false, 2, 2));
        window.pass(idle());
        assert_eq!(
            window.selected(),
            Some(2),
            "lazy {lazy}: the old row 4 chosen at once"
        );
        window.rest();
        let view = *window.view.borrow();
        let top = window.cell(4, 0)?.top();
        assert!(
            (top - view.top()).abs() < 0.5,
            "lazy {lazy}: the view from row 4, at {top} in {view:?}"
        );
        // below the view: the last row wholly in view current
        window.wheel(-24.0 * stride);
        let last = (0..22).take_while(|&row| window.in_view(row).unwrap_or(false));
        let Some(last) = last.last() else {
            return Err(format!("lazy {lazy}: no row in view").into());
        };
        window.click_cell(last, 0, false)?;
        window.rest();
        // the rows in view, a part of one too, and one more
        let count = last + 2;
        let (rows, key) = window.data.get();
        window.data.set((rows - count, key));
        window.changes.borrow_mut().push((false, last, count));
        window.pass(idle());
        assert_eq!(
            window.selected(),
            Some(last),
            "lazy {lazy}: the old row {} chosen at once",
            last + count
        );
        window.rest();
        let view = *window.view.borrow();
        let bottom = window.cell(last + count, 0)?.bottom();
        assert!(
            (bottom - view.bottom()).abs() < 0.5,
            "lazy {lazy}: row {} ends at {bottom} in {view:?}",
            last + count
        );
        let current = window.cell(last, 0).map(|cell| cell.bottom());
        assert!(
            current.is_err() || current.is_ok_and(|bottom| bottom <= view.top() + 0.5),
            "lazy {lazy}: the new current row above the view"
        );
    }
    Ok(())
}

/// Review R, should 4, kde-more.md K300: a right and a middle press on an enabled row make its
/// cell current and choose it, as a left one, the row reporting a click; the right one is still
/// the row's own secondary click, for a context menu.
#[test]
fn a_right_or_middle_click_chooses_a_row() -> TestResult {
    for button in [egui::PointerButton::Secondary, egui::PointerButton::Middle] {
        let mut window = Window::of(8, false);
        window.settle(idle());
        let at = window.cell(3, 1)?.center();
        for pressed in [true, false] {
            let input = egui::RawInput {
                events: vec![
                    egui::Event::PointerMoved(at),
                    egui::Event::PointerButton {
                        pos: at,
                        button,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                focused: true,
                ..Default::default()
            };
            window.pass(input);
        }
        window.settle(idle());
        assert_eq!(window.selected(), Some(3), "{button:?}: row 3 chosen");
        let held = window.ctx.memory(|m| m.focused());
        assert!(
            window.table_focused(),
            "{button:?}: the view focused: {held:?}"
        );
        assert_eq!(window.current()?, [(3, 1)], "{button:?}: its cell current");
        let secondary = (button == egui::PointerButton::Secondary).then_some(3);
        assert_eq!(
            window.secondary.get(),
            secondary,
            "{button:?}: the row's own secondary click"
        );
    }
    Ok(())
}

/// The first row the view does not show wholly, part of it in view, and a point of its second
/// cell's part in view.
fn part_shown(window: &Window) -> Result<(usize, egui::Pos2), String> {
    let view = *window.view.borrow();
    let row = (0..16)
        .find(|&row| {
            window
                .cell(row, 0)
                .is_ok_and(|cell| cell.top() < view.bottom() - 0.5 && cell.bottom() > view.bottom())
        })
        .ok_or("no row part shown")?;
    let cell = window.cell(row, 1)?;
    let at = egui::pos2(cell.center().x, 0.5 * (cell.top() + view.bottom()));
    Ok((row, at))
}

/// The design ruling on probes P1 to P8, R1 (kde-more.md K303, K348): a press on a row shown in
/// part scrolls nothing; the double-click interval (kde-breeze's `timings.double_click_ms`, 400,
/// K83) and 100 ms after the press (K503: 475 to 527 ms at 400) the view scrolls the least
/// that shows it whole; nothing before; in a body that lays every row and in one that lays the
/// rows in view alone.
#[test]
fn a_press_shows_its_row_whole_one_double_click_interval_later() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        let (row, at) = part_shown(&window)?;
        window.pass(pointer(at, true));
        let pressed = window.ctx.input(|i| i.time);
        window.pass(pointer(at, false));
        assert_eq!(
            window.selected(),
            Some(row),
            "lazy {lazy}: the click chooses"
        );
        // every pass short of the interval and 100 ms (K503)
        while window.ctx.input(|i| i.time) + 1.0 / 30.0 < pressed + 0.5 {
            window.pass(idle());
            assert!(
                window.in_view(0)?,
                "lazy {lazy}: no scroll before the interval"
            );
            assert!(
                !window.in_view(row)?,
                "lazy {lazy}: row {row} still in part"
            );
        }
        window.rest();
        assert!(
            window.in_view(row)?,
            "lazy {lazy}: row {row} whole after the interval"
        );
        let view = *window.view.borrow();
        let bottom = window.cell(row, 0)?.bottom();
        assert!(
            (bottom - view.bottom()).abs() < 0.5,
            "lazy {lazy}: the least scroll: row {row} ends at {bottom} in {view:?}"
        );
    }
    Ok(())
}

/// Probes Q1 and Q6 (K465, K501, K505): a double click on a row shown in part, its second
/// press 5 points right of the first, ends the wait its first press began with no scroll, at
/// the wait's end and after it; a second press 6 points off is no double click and starts the
/// wait anew, whose end shows the row whole; in a body that lays every row and in one that lays
/// the rows in view alone.
#[test]
fn a_double_click_ends_the_wait_with_no_scroll() -> TestResult {
    for lazy in [false, true] {
        for (off, double) in [(5.0, true), (6.0, false)] {
            let mut window = Window::of(16, lazy);
            window.height.set(166.0);
            window.settle(idle());
            let (row, at) = part_shown(&window)?;
            let second = at + egui::vec2(off, 0.0);
            window.pass(pointer(at, true));
            window.pass(pointer(at, false));
            window.pass(pointer(second, true));
            window.pass(pointer(second, false));
            assert_eq!(window.selected(), Some(row), "lazy {lazy}: the row chosen");
            window.rest();
            assert_eq!(
                window.in_view(row)?,
                !double,
                "lazy {lazy}, {off} points off: row {row} whole after the wait"
            );
        }
    }
    Ok(())
}

/// Probe Q6 (K504, K502): after a press on row 2 and Up, a second press on row 2 within the
/// interval is a double click: it chooses nothing and leaves the current item on row 1, where
/// the key put it, so Down goes to row 2; a press 4 points from the first but on the row below
/// is a press on that row, which it chooses; in an application that selects at the press as
/// KDE's (`Look::chosen_by_press`).
#[test]
fn a_double_click_leaves_the_current_item_where_a_key_put_it() -> TestResult {
    let mut window = Window::new();
    window.at_press.set(true);
    window.click_cell(2, 0, false)?;
    assert_eq!(window.selected(), Some(2), "the first click");
    window.key(egui::Key::ArrowUp);
    assert_eq!(window.selected(), Some(1), "Up");
    window.click_cell(2, 0, false)?;
    assert_eq!(
        window.selected(),
        Some(1),
        "the double click chooses nothing"
    );
    window.key(egui::Key::ArrowDown);
    assert_eq!(window.selected(), Some(2), "Down from the current row 1");
    // past the interval, then two presses 4 points apart across the edge of rows 2 and 3
    window.rest();
    let (two, three) = (window.cell(2, 0)?, window.cell(3, 0)?);
    window.click_at(egui::pos2(two.center().x, two.bottom() - 1.5), false);
    assert_eq!(window.selected(), Some(2), "the press on row 2");
    window.click_at(egui::pos2(two.center().x, three.top() + 1.5), false);
    assert_eq!(
        window.selected(),
        Some(3),
        "the press on row 3, 4 points off"
    );
    Ok(())
}

/// Amendment 6, item 3 (K540): in a view lower than a row a row reached by a key is shown with
/// its top at the view's top, from above (Down) and from below (Up), where egui would show its
/// bottom coming from below and leave it where it overlaps the view.
#[test]
fn a_row_taller_than_the_view_is_shown_from_its_top() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(16, lazy);
        window.height.set(20.0);
        window.settle(idle());
        window.click_cell(0, 0, false)?;
        window.rest();
        for (key, row) in [
            (egui::Key::ArrowDown, 1),
            (egui::Key::ArrowDown, 2),
            (egui::Key::ArrowDown, 3),
            (egui::Key::ArrowUp, 2),
            (egui::Key::ArrowUp, 1),
        ] {
            window.key(key);
            window.rest();
            assert_eq!(window.selected(), Some(row), "lazy {lazy}: {key:?}");
            let view = *window.view.borrow();
            let cell = window.cell(row, 0)?;
            assert!(cell.height() > view.height(), "lazy {lazy}: the row taller");
            assert!(
                (cell.top() - view.top()).abs() < 0.5,
                "lazy {lazy}: {key:?} to row {row}: its top {} at the view's {}",
                cell.top(),
                view.top()
            );
        }
    }
    Ok(())
}

/// Review X, minor 5: a row taller than the view that Ctrl+End or Ctrl+Home reaches beyond the
/// rows the body laid (a body that lays the rows in view alone) is painted from its top in every
/// frame after the key's, at the place it keeps, where egui_extras' scroll alone, laid again in
/// the next pass, showed for two frames the row 12 points below the view's top (Ctrl+End) or
/// the row after it (Ctrl+Home): the pass that asks for the row's top once more is laid again
/// at the offset that shows it ([`Cursor::offset`]). The key's own frame shows it so too, as
/// KDE's (K569): the key's pass is discarded, egui's second pass lays the row at egui_extras'
/// place and is discarded in turn, and the third, which the install plugin allows, lays it at
/// that offset (review Z, S5).
#[test]
fn a_tall_row_beyond_the_laid_rows_is_painted_from_its_top_at_once() -> TestResult {
    let mut window = Window::of(16, true);
    window.height.set(20.0);
    window.settle(idle());
    window.click_cell(0, 0, false)?;
    window.rest();
    for (key, row) in [(egui::Key::End, 15), (egui::Key::Home, 0)] {
        let mut frames = Vec::new();
        for frame in 0..7 {
            let mut input = idle();
            if frame == 0 {
                input = pressed(key);
                if let Some(egui::Event::Key { modifiers, .. }) = input.events.first_mut() {
                    *modifiers = egui::Modifiers::CTRL;
                }
                let held = egui::Event::ModifiersChanged(egui::Modifiers::CTRL);
                input.events.insert(0, held);
            } else if frame == 1 {
                let none = egui::Event::ModifiersChanged(egui::Modifiers::NONE);
                input.events.push(none);
            }
            window.pass(input);
            let view = *window.view.borrow();
            let mut labels = Vec::new();
            for clipped in &window.out.shapes {
                if let egui::Shape::Text(text) = &clipped.shape {
                    let rect = text.visual_bounding_rect().intersect(clipped.clip_rect);
                    if rect.is_positive() && rect.intersects(view) {
                        labels.push((text.galley.text().to_owned(), rect.top()));
                    }
                }
            }
            frames.push(labels);
        }
        assert_eq!(window.selected(), Some(row), "{key:?}");
        let view = *window.view.borrow();
        let cell = window.cell(row, 0)?;
        assert!(cell.height() > view.height(), "{key:?}: the row taller");
        assert!((cell.top() - view.top()).abs() < 0.5, "{key:?}: its top");
        let kept = frames.last().ok_or("no frame")?;
        let own = format!("{row}, 0");
        assert!(
            kept.iter().any(|(text, _)| *text == own),
            "{key:?}: {kept:?}"
        );
        for (frame, labels) in frames.iter().enumerate() {
            assert_eq!(labels, kept, "{key:?}, frame {frame}");
        }
    }
    Ok(())
}

/// K569 for a row the body laid: Ctrl+End, Ctrl+Home and Down to a row out of the view of a body
/// that lays every row paint the row whole in the key's own frame, as KDE's view paints it in the
/// first frame after the key, where egui's scroll alone showed the view as it was (review Z,
/// the report's last note).
#[test]
fn a_key_shows_a_laid_row_in_its_own_frame() -> TestResult {
    let mut window = Window::of(16, false);
    window.height.set(100.0);
    window.settle(idle());
    window.click_cell(0, 0, false)?;
    window.rest();
    let ctrl = egui::Modifiers::CTRL;
    let none = egui::Modifiers::NONE;
    let mut steps = vec![(ctrl, egui::Key::End, 15), (ctrl, egui::Key::Home, 0)];
    let mut row = 0;
    while window.in_view(row + 1)? {
        row += 1;
    }
    steps.extend((1..=row + 1).map(|row| (none, egui::Key::ArrowDown, row)));
    for (modifiers, key, row) in steps {
        let mut input = pressed(key);
        if let Some(egui::Event::Key { modifiers: m, .. }) = input.events.first_mut() {
            *m = modifiers;
        }
        input
            .events
            .insert(0, egui::Event::ModifiersChanged(modifiers));
        window.pass(input);
        assert_eq!(window.selected(), Some(row), "{modifiers:?} {key:?}");
        // the frame's painted text, as egui laid its last pass (a response's rectangle is the
        // pass before's)
        let view = *window.view.borrow();
        let own = format!("{row}, 0");
        let whole = window.out.shapes.iter().any(|clipped| {
            matches!(&clipped.shape, egui::Shape::Text(text) if text.galley.text() == own && {
                let rect = text.visual_bounding_rect();
                rect.top() >= view.top() - 0.5 && rect.bottom() <= view.bottom() + 0.5
            })
        });
        assert!(
            whole,
            "{modifiers:?} {key:?}: row {row} painted in the view"
        );
        let mut input = idle();
        input.events.push(egui::Event::ModifiersChanged(none));
        window.settle(input);
    }
    Ok(())
}

/// One press of `button` at `at` and its release, each in a pass of its own, `modifiers` held.
fn tap(
    window: &mut Window,
    button: egui::PointerButton,
    at: egui::Pos2,
    modifiers: egui::Modifiers,
) {
    for pressed in [true, false] {
        window.pass(egui::RawInput {
            events: vec![
                egui::Event::ModifiersChanged(modifiers),
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button,
                    pressed,
                    modifiers,
                },
            ],
            focused: true,
            ..Default::default()
        });
    }
}

/// The double clicks the table told, one a pass.
fn doubled(window: &Window) -> Vec<(usize, egui::PointerButton)> {
    let mut told = window.doubled.borrow().clone();
    told.dedup();
    told
}

/// K549: a left press on a row, one on the row below 3 points from
/// it within the interval (a double-click press, a plain press on that row, K502), and a third
/// on the row below again: the third is a plain press, no double click, which chooses the row
/// and starts the wait anew, whose end shows the part-shown row whole.
#[test]
fn a_third_press_after_a_near_double_click_is_a_plain_press() -> TestResult {
    let none = egui::Modifiers::NONE;
    let mut window = Window::of(16, false);
    window.height.set(166.0);
    window.at_press.set(true);
    window.settle(idle());
    let (row, at) = part_shown(&window)?;
    let above = window.cell(row - 1, 1)?;
    let first = egui::pos2(at.x, above.bottom() - 2.0);
    let second = egui::pos2(at.x, window.cell(row, 1)?.top() + 1.0);
    tap(&mut window, egui::PointerButton::Primary, first, none);
    tap(&mut window, egui::PointerButton::Primary, second, none);
    tap(&mut window, egui::PointerButton::Primary, second, none);
    assert_eq!(doubled(&window), [], "no double click");
    assert_eq!(window.selected(), Some(row), "the row chosen");
    window.rest();
    assert!(
        window.in_view(row)?,
        "row {row} whole after the third press's wait"
    );
    Ok(())
}

/// K550: a left press on row 3, one on the disabled row 4 within 3
/// points, and one on row 3 again within the interval: the press on the disabled row pairs
/// with the first and changes nothing, so the third is a plain press, no double click.
#[test]
fn a_press_on_a_disabled_row_spends_the_pair() -> TestResult {
    let none = egui::Modifiers::NONE;
    let mut window = Window::of(16, false);
    window.at_press.set(true);
    window.disabled.borrow_mut().push(4);
    window.settle(idle());
    let four = window.cell(4, 1)?;
    let first = egui::pos2(four.center().x, four.top() - 2.0);
    let second = egui::pos2(four.center().x, four.top() + 1.0);
    tap(&mut window, egui::PointerButton::Primary, first, none);
    tap(&mut window, egui::PointerButton::Primary, second, none);
    assert_eq!(window.selected(), Some(3), "the disabled row chose nothing");
    tap(&mut window, egui::PointerButton::Primary, first, none);
    assert_eq!(doubled(&window), [], "no double click");
    assert_eq!(window.selected(), Some(3), "row 3 chosen");
    Ok(())
}

/// K552: two right presses, or two middle ones, on one point of a
/// part-shown row within the interval are a double click, told with its button, which leaves
/// the wait the first press started running: the row is whole one wait after the first press,
/// before one after the second.
#[test]
fn a_right_or_middle_double_click_leaves_the_wait_running() -> TestResult {
    let none = egui::Modifiers::NONE;
    for button in [egui::PointerButton::Secondary, egui::PointerButton::Middle] {
        let mut window = Window::of(16, false);
        window.height.set(166.0);
        window.settle(idle());
        let (row, at) = part_shown(&window)?;
        let first = window.ctx.input(|i| i.time);
        tap(&mut window, button, at, none);
        while window.ctx.input(|i| i.time) < first + 0.2 {
            window.pass(idle());
        }
        let second = window.ctx.input(|i| i.time);
        tap(&mut window, button, at, none);
        assert_eq!(doubled(&window), [(row, button)], "{button:?}: told");
        // the wait is the interval and 100 ms (K503): the scroll has begun before one wait
        // after the second press
        while window.ctx.input(|i| i.time) < second + 0.45 {
            window.pass(idle());
        }
        assert!(
            !window.in_view(0)?,
            "{button:?}: scrolled after the first's wait"
        );
        window.rest();
        assert!(window.in_view(row)?, "{button:?}: row {row} whole");
    }
    Ok(())
}

/// K553: a right press on one row, then two left presses on a
/// part-shown row within the interval: the right press is a press on its own row alone, the
/// two left ones an ordinary double click, told, which ends the wait with no scroll.
#[test]
fn a_right_press_before_a_double_click_leaves_it_a_double_click() -> TestResult {
    let none = egui::Modifiers::NONE;
    let mut window = Window::of(16, false);
    window.height.set(166.0);
    window.settle(idle());
    let (row, at) = part_shown(&window)?;
    let right = egui::pos2(at.x, window.cell(row - 2, 1)?.center().y);
    tap(&mut window, egui::PointerButton::Secondary, right, none);
    tap(&mut window, egui::PointerButton::Primary, at, none);
    tap(&mut window, egui::PointerButton::Primary, at, none);
    assert_eq!(
        doubled(&window),
        [(row, egui::PointerButton::Primary)],
        "the left pair told"
    );
    window.rest();
    assert!(!window.in_view(row)?, "the double click ended the wait");
    Ok(())
}

/// Probe Q13 (K560): a press on row 3, Down, and a press of the same button on row 3 again
/// within the interval: the second is a double click's, told for row 3, and changes nothing,
/// row 4 staying current and selected where the key put it, of the left, the right and the
/// middle button (K564).
#[test]
fn a_key_between_two_presses_keeps_its_row_at_the_double_click() -> TestResult {
    let none = egui::Modifiers::NONE;
    for button in [
        egui::PointerButton::Primary,
        egui::PointerButton::Secondary,
        egui::PointerButton::Middle,
    ] {
        let mut window = Window::new();
        window.at_press.set(true);
        window.settle(idle());
        let at = window.cell(3, 0)?.center();
        tap(&mut window, button, at, none);
        assert_eq!(window.selected(), Some(3), "{button:?}: the first press");
        window.key(egui::Key::ArrowDown);
        assert_eq!(window.selected(), Some(4), "{button:?}: the key");
        tap(&mut window, button, at, none);
        assert_eq!(
            doubled(&window),
            [(3, button)],
            "{button:?}: told for row 3"
        );
        window.settle(idle());
        assert_eq!(window.selected(), Some(4), "{button:?}: row 4 kept");
        let current = window.current()?.first().map(|c| c.0);
        assert_eq!(current, Some(4), "{button:?}: row 4 current");
        // egui's focus stays on the current row's cell (review Z, S6)
        let held = window.ctx.memory(|m| m.focused());
        let row_four = window
            .cells
            .borrow()
            .get(&4)
            .map(|cells| cells.iter().map(|c| c.id).collect::<Vec<_>>());
        assert!(
            row_four.is_some_and(|ids| held.is_some_and(|held| ids.contains(&held))),
            "{button:?}: the focus on row 4, {held:?}"
        );
    }
    Ok(())
}

/// Review Y, should 1: as [`a_key_between_two_presses_keeps_its_row_at_the_double_click`], each
/// press and its release in one pass (a touchpad's tap), in an application that selects at the
/// click: the first right or middle tap makes row 3 current, though egui forgets a press's
/// origin at its release, and chooses it as a left click would (K300), so Down reaches row 4;
/// the second, a double click's, fakes no click, so row 4 stays selected.
#[test]
fn a_right_double_tap_after_a_key_fakes_no_click() -> TestResult {
    for button in [egui::PointerButton::Secondary, egui::PointerButton::Middle] {
        let mut window = Window::new();
        window.settle(idle());
        let at = window.cell(3, 0)?.center();
        let tap = |window: &mut Window| {
            let events = [true, false]
                .into_iter()
                .map(|pressed| egui::Event::PointerButton {
                    pos: at,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            window.pass(egui::RawInput {
                events: std::iter::once(egui::Event::PointerMoved(at))
                    .chain(events)
                    .collect(),
                focused: true,
                ..Default::default()
            });
        };
        tap(&mut window);
        assert_eq!(window.selected(), Some(3), "{button:?}: the first tap");
        window.key(egui::Key::ArrowDown);
        assert_eq!(window.selected(), Some(4), "{button:?}: the key");
        tap(&mut window);
        assert_eq!(
            doubled(&window),
            [(3, button)],
            "{button:?}: told for row 3"
        );
        window.settle(idle());
        assert_eq!(window.selected(), Some(4), "{button:?}: row 4 kept");
    }
    Ok(())
}

/// K554 (an `ExtendedSelection` view): a Ctrl double click on the
/// selected current row leaves it deselected and current: the first press turns it over, the
/// second toggles nothing.
#[test]
fn a_ctrl_double_click_on_the_selected_row_deselects_it() -> TestResult {
    let mut window = Window::new();
    window.multi.set(true);
    window.at_press.set(true);
    window.click_cell(3, 0, false)?;
    window.rest();
    assert!(window.several.borrow().contains(&3), "row 3 selected");
    let at = window.cell(3, 0)?.center();
    for _ in 0..2 {
        tap(
            &mut window,
            egui::PointerButton::Primary,
            at,
            egui::Modifiers::CTRL,
        );
    }
    window.settle(idle());
    assert!(!window.several.borrow().contains(&3), "row 3 deselected");
    assert_eq!(
        window.current()?.first().map(|c| c.0),
        Some(3),
        "row 3 current"
    );
    assert_eq!(
        doubled(&window),
        [(3, egui::PointerButton::Primary)],
        "the double click told"
    );
    Ok(())
}

/// K447, K554: in an application that selects one row, at the
/// press as KDE's and at the click, a Ctrl+press on the selected row leaves it selected and its
/// release on the row deselects it; in a Ctrl double click the second press and its release
/// change nothing, the row left deselected. Press and release each in a pass of their own.
#[test]
fn a_ctrl_click_on_the_one_selected_row_deselects_it_at_the_release() -> TestResult {
    let ctrl = egui::Modifiers::CTRL;
    for at_press in [true, false] {
        for double in [false, true] {
            let mut window = Window::new();
            window.at_press.set(at_press);
            window.click_cell(3, 0, false)?;
            window.rest();
            assert_eq!(window.selected(), Some(3), "{at_press}: row 3 selected");
            let at = window.cell(3, 0)?.center();
            let presses = if double { 2 } else { 1 };
            for press in 0..presses {
                let held = |pressed| egui::RawInput {
                    events: vec![
                        egui::Event::ModifiersChanged(ctrl),
                        egui::Event::PointerMoved(at),
                        egui::Event::PointerButton {
                            pos: at,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: ctrl,
                        },
                    ],
                    focused: true,
                    ..Default::default()
                };
                window.pass(held(true));
                let after_press = if press == 0 { Some(3) } else { None };
                assert_eq!(
                    window.selected(),
                    after_press,
                    "at press {at_press}, double {double}: after press {press}"
                );
                window.pass(held(false));
                assert_eq!(
                    window.selected(),
                    None,
                    "at press {at_press}, double {double}: after release {press}"
                );
            }
            window.rest();
            assert_eq!(
                window.selected(),
                None,
                "{at_press}, {double}: left deselected"
            );
        }
    }
    Ok(())
}

/// Probe Q1 (K472): from a view scrolled 7 points into its first row a page is as many rows as
/// the view's height holds whole, floor(viewport / row), not the fewer it shows whole then (the
/// table 5 of 166 / 30 from the cut row 0 and from row 1); the view then scrolls the least that
/// shows the row reached whole; Page Up on the cut top row moves nothing and scrolls nothing.
#[test]
fn a_page_from_a_view_scrolled_part_of_a_row_is_the_rows_its_height_holds() -> TestResult {
    for lazy in [false, true] {
        for start in [0, 1] {
            let mut window = Window::of(16, lazy);
            window.height.set(166.0);
            window.settle(idle());
            // a row's stride, its cells and the grid's line under them
            let row = window.cell(1, 0)?.top() - window.cell(0, 0)?.top();
            let view = *window.view.borrow();
            let fits = (view.height() / row).floor() as usize;
            window.click_cell(start, 0, false)?;
            window.rest();
            let top = window.cell(0, 0)?.top();
            assert!((top - view.top()).abs() < 0.5, "lazy {lazy}: row 0 whole");
            window.wheel(7.0);
            let cut = top - window.cell(0, 0)?.top();
            assert!((cut - 7.0).abs() < 0.5, "lazy {lazy}: scrolled {cut}");
            // the rows the view shows whole now are fewer than its height holds
            let whole = (0..16)
                .filter(|&r| {
                    window.cell(r, 0).is_ok_and(|c| {
                        c.top() >= view.top() - 0.01 && c.top() + row <= view.bottom() + 0.01
                    })
                })
                .count();
            assert!(whole < fits, "lazy {lazy}: {whole} whole, {fits} fit");
            if start == 0 {
                window.key(egui::Key::PageUp);
                window.rest();
                assert_eq!(window.selected(), Some(0), "lazy {lazy}: Page Up on row 0");
                let still = top - window.cell(0, 0)?.top();
                assert!(
                    (still - 7.0).abs() < 0.5,
                    "lazy {lazy}: Page Up on the cut row scrolled to {still}"
                );
            }
            window.key(egui::Key::PageDown);
            window.rest();
            let reached = start + fits;
            assert_eq!(
                window.selected(),
                Some(reached),
                "lazy {lazy}: Page Down from {start}"
            );
            let bottom = window.cell(reached, 0)?.bottom();
            assert!(
                (bottom - view.bottom()).abs() < 0.5,
                "lazy {lazy}: the least scroll shows row {reached} to {bottom} in {view:?}"
            );
        }
    }
    Ok(())
}

/// Probe Q1 (K470): a wheel notch over a disabled table of 16 rows in a scroll area scrolls
/// the table nothing and the scroll area round it, as a disabled `QTableWidget` in a
/// `QScrollArea` leaves its value and the scroll area scrolls; over an enabled one the table
/// scrolls and the scroll area round it does not.
#[test]
fn a_wheel_over_a_disabled_table_scrolls_what_surrounds_it() -> TestResult {
    use native_theme_egui::native_theme::MotionPreference;
    for off in [true, false] {
        let theme = NtTheme::preset(Preset::KdeBreeze);
        let ctx = installed_atlas(&atlas_of(&theme, |c| {
            c.with_motion(MotionPreference::Reduced)
        }));
        let table = Cell::new(egui::Rect::NOTHING);
        let first = Cell::new(egui::Rect::NOTHING);
        let run = |input: egui::RawInput| {
            pass(&ctx, input, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("outer")
                    .max_height(200.0)
                    .show(ui, |ui| {
                        let laid = ui.scope(|ui| {
                            if off {
                                ui.disable();
                            }
                            Table::new(ui).row_count(16).show(|builder, look| {
                                let builder = builder
                                    .id_salt("inner")
                                    .auto_shrink(false)
                                    .min_scrolled_height(120.0)
                                    .max_scroll_height(120.0);
                                look.columns(builder, [tables::Column::exact(80.0); COLUMNS])
                                    .body(|mut body| {
                                        let rows: Rows<'_> = look.body(&mut body);
                                        let height = look.row_height();
                                        for _ in 0..16 {
                                            body.row(height, |row| {
                                                let i = row.index();
                                                let response = rows.row(row, false, |row| {
                                                    look.each_col(row, COLUMNS, |row, j| {
                                                        row.col(|ui| {
                                                            ui.label(format!("{i}, {j}"));
                                                        });
                                                    });
                                                });
                                                if i == 0 {
                                                    first.set(response.rect);
                                                }
                                            });
                                        }
                                    });
                            });
                        });
                        table.set(laid.response.rect);
                        ui.add_space(600.0);
                    });
            });
        };
        for _ in 0..3 {
            run(idle());
        }
        let (row_before, table_before) = (first.get().top(), table.get().top());
        let mut input = idle();
        input
            .events
            .push(egui::Event::PointerMoved(table.get().center()));
        input.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -1.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        run(input);
        for _ in 0..30 {
            run(idle());
        }
        let inside = (first.get().top() - table.get().top()) - (row_before - table_before);
        // how far the scroll area round the table scrolled it up
        let around = table_before - table.get().top();
        if off {
            assert!(inside.abs() < 0.01, "disabled: the table scrolled {inside}");
            assert!(around > 0.0, "disabled: the scroll area round it stayed");
        } else {
            assert!(inside < 0.0, "enabled: the table stayed");
            assert!(
                around.abs() < 0.01,
                "enabled: the scroll area scrolled {around}"
            );
        }
    }
    Ok(())
}

/// R1 (kde-more.md K303, K348): rows inserted above the current row before the wait ends, told
/// so that it leaves the view, scroll nothing when told and are followed by the scroll at the
/// wait's end, to the row's new place; the same told after the wait scroll nothing.
#[test]
fn rows_inserted_before_the_waits_end_are_followed_by_its_scroll() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.click_cell(2, 0, false)?;
        window.change(true, 0, 8);
        assert!(
            window.in_view(0)?,
            "lazy {lazy}: the insert scrolls nothing"
        );
        assert!(
            !window.in_view(10).unwrap_or(false),
            "lazy {lazy}: row 10 out of view"
        );
        window.rest();
        assert!(
            window.in_view(10)?,
            "lazy {lazy}: the wait's end shows row 10"
        );
        // the same after the wait: no scroll
        window.wheel(-30.0 * 24.0);
        assert!(window.in_view(0)?, "lazy {lazy}: scrolled back");
        window.change(true, 0, 8);
        window.rest();
        assert!(
            window.in_view(0)?,
            "lazy {lazy}: an insert after the wait scrolls nothing"
        );
    }
    Ok(())
}

/// R1 as kde-more.md K362 amends it: a key that moves the current item during the wait
/// (Down, from row 2 to row 3, both in view) ends it, so rows inserted above after it, which
/// take the current row out of view, are followed by no scroll at the wait's end; where no key
/// came they are
/// ([`rows_inserted_before_the_waits_end_are_followed_by_its_scroll`]).
#[test]
fn a_key_during_the_wait_ends_it_with_no_scroll() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.click_cell(2, 0, false)?;
        window.key(egui::Key::ArrowDown);
        assert_eq!(
            window.selected(),
            Some(3),
            "lazy {lazy}: Down chooses row 3"
        );
        assert!(window.in_view(0)?, "lazy {lazy}: Down scrolls nothing");
        window.change(true, 0, 8);
        window.rest();
        assert!(
            window.in_view(0)?,
            "lazy {lazy}: no scroll at the wait's end"
        );
        assert!(
            !window.in_view(11).unwrap_or(false),
            "lazy {lazy}: row 11 left out of view"
        );
    }
    Ok(())
}

/// R1 as K362 amends it: a scroll of the body during the wait (a wheel, one row down) ends it,
/// so the current row that rows inserted above took out of view before it is not scrolled to
/// at the wait's end; the insert alone would be followed by that scroll.
#[test]
fn a_scroll_during_the_wait_ends_it_with_no_scroll() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.click_cell(2, 0, false)?;
        window.change(true, 0, 8);
        assert!(
            !window.in_view(10).unwrap_or(false),
            "lazy {lazy}: row 10 out of view"
        );
        window.wheel(24.0);
        assert!(
            !window.in_view(0).unwrap_or(false),
            "lazy {lazy}: the wheel scrolled"
        );
        assert!(
            !window.in_view(10).unwrap_or(false),
            "lazy {lazy}: no scroll at the wait's end"
        );
    }
    Ok(())
}

/// kde-more.md K363: a key the view receives during the wait that changes nothing (F5, a
/// lone Shift) ends it too, so rows inserted above after it are followed by no scroll; the
/// focus leaving the view (the application moving it) does not end it, the insert then
/// followed by the scroll at the wait's end. Caps Lock, the menu key, Print and Super are keys
/// of egui's too (`Key::CapsLock`, `Menu`, `PrintScreen`, `SuperLeft`), which egui-winit 0.38.0
/// sends as any other (`key_from_named_key`, the physical key where the logical one has none),
/// so they end it as well (review T, should 7).
#[test]
fn any_key_ends_the_wait_and_the_focus_leaving_does_not() -> TestResult {
    use egui::Key;
    let shift = egui::Event::ModifiersChanged(egui::Modifiers::SHIFT);
    let keys = [
        Key::F5,
        Key::CapsLock,
        Key::Menu,
        Key::PrintScreen,
        Key::SuperLeft,
    ];
    for lazy in [false, true] {
        for key in keys.into_iter().map(Some).chain([None]) {
            let mut window = Window::of(16, lazy);
            window.height.set(166.0);
            window.settle(idle());
            window.click_cell(2, 0, false)?;
            match key {
                Some(key) => window.key(key),
                None => {
                    let mut input = idle();
                    input.events.push(shift.clone());
                    window.pass(input);
                    let mut input = idle();
                    input
                        .events
                        .push(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
                    window.pass(input);
                }
            }
            assert_eq!(
                window.selected(),
                Some(2),
                "lazy {lazy}, {key:?}: nothing chosen"
            );
            window.change(true, 0, 8);
            window.rest();
            assert!(
                window.in_view(0)?,
                "lazy {lazy}, {key:?}: no scroll at the wait's end"
            );
        }
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.click_cell(2, 0, false)?;
        window
            .ctx
            .memory_mut(|m| m.request_focus(egui::Id::unique("elsewhere")));
        window.pass(idle());
        assert!(!window.table_focused(), "lazy {lazy}: the focus left");
        window.change(true, 0, 8);
        window.rest();
        assert!(
            window.in_view(10)?,
            "lazy {lazy}: the focus gone, the wait's end shows row 10"
        );
    }
    Ok(())
}

/// Review S, should 7: a body that lays fewer rows than `Table::row_count` tells (an application
/// laying a filtered part of its data), and a key past its last row: egui_extras does not lay
/// that row and reaches it at an infinite place, which an edge's alignment would make a NaN
/// offset; the body scrolls to its end and the rows stay laid where they are.
#[test]
fn a_key_past_the_rows_a_body_lays_scrolls_to_its_end() -> TestResult {
    let mut window = Window::of(30, false);
    window.shown.set(Some(20));
    window.settle(idle());
    window.click_cell(5, 0, false)?;
    window.rest();
    window.key_with(egui::Modifiers::CTRL, egui::Key::End);
    let laid = window.cell(19, 0)?;
    assert!(laid.is_finite(), "the last row laid at a place: {laid:?}");
    assert!(
        window.in_view(19)?,
        "the body at its end: {laid:?} in {:?}",
        window.view.borrow()
    );
    window.key_with(egui::Modifiers::CTRL, egui::Key::Home);
    assert!(window.in_view(0)?, "the body back at its start");
    Ok(())
}

/// Review T, question (c): the key of [`a_key_past_the_rows_a_body_lays_scrolls_to_its_end`]
/// with egui's scroll animation on, the passes after it at one time, as two passes of one frame:
/// egui's first step towards an infinite target, at no time gone, would make the offset NaN.
#[test]
fn an_animated_scroll_past_the_rows_a_body_lays_stays_finite() -> TestResult {
    use native_theme_egui::native_theme::MotionPreference;
    let mut window = Window::made(|ctx| ctx.with_motion(MotionPreference::Full), 30, false);
    window.shown.set(Some(20));
    window.settle(at(1.0));
    window.click_cell(5, 0, false)?;
    window.rest();
    let mut input = pressed(egui::Key::End);
    if let Some(egui::Event::Key { modifiers, .. }) = input.events.first_mut() {
        *modifiers = egui::Modifiers::CTRL;
    }
    input.time = Some(10.0);
    window.pass(input);
    for _ in 0..3 {
        window.pass(at(10.0));
    }
    for step in 1..=60 {
        window.pass(at(10.0 + f64::from(step) / 60.0));
    }
    let laid = window.cell(19, 0)?;
    assert!(laid.is_finite(), "the last row laid at a place: {laid:?}");
    assert!(
        window.in_view(19)?,
        "the body at its end: {laid:?} in {:?}",
        window.view.borrow()
    );
    Ok(())
}

/// Round U, question (c): a body that lays its rows in view alone, scrolled to its end, then
/// laying none of the rows `Table::row_count` tells (an application filtering them all out)
/// in the pass of a key to a row above the rows it laid: egui_extras reaches the row at an
/// infinite place, which an edge's alignment, or a step of egui's animation at no time gone,
/// would make a NaN offset; the rows laid again lie at places, the body at its start.
#[test]
fn a_key_to_a_row_a_body_lays_no_more_stays_finite() -> TestResult {
    use native_theme_egui::native_theme::MotionPreference;
    for full in [false, true] {
        let motion = if full {
            MotionPreference::Full
        } else {
            MotionPreference::Reduced
        };
        let mut window = Window::made(|ctx| ctx.with_motion(motion), 30, true);
        window.settle(at(1.0));
        window.click_cell(5, 0, false)?;
        window.rest();
        window.key_with(egui::Modifiers::CTRL, egui::Key::End);
        window.rest();
        assert!(window.in_view(29)?, "full {full}: the body at its end");
        window.shown.set(Some(0));
        let mut input = pressed(egui::Key::Home);
        if let Some(egui::Event::Key { modifiers, .. }) = input.events.first_mut() {
            *modifiers = egui::Modifiers::CTRL;
        }
        input.time = Some(10.0);
        window.pass(input);
        for _ in 0..3 {
            window.pass(at(10.0));
        }
        window.shown.set(None);
        for step in 1..=60 {
            window.pass(at(10.0 + f64::from(step) / 60.0));
        }
        let laid = window.cell(0, 0)?;
        assert!(
            laid.is_finite(),
            "full {full}: row 0 laid at a place: {laid:?}"
        );
        assert!(
            window.in_view(0)?,
            "full {full}: the body at its start: {laid:?} in {:?}",
            window.view.borrow()
        );
    }
    Ok(())
}

/// Review U, should 5: a body that lays fewer rows than `Table::row_count` tells, rows told
/// inserted past those it lays in the pass of a Down from its last row: the rows the table
/// counts then reach past the row the key goes to, which egui_extras, not laying it, reaches at an
/// infinite place, which an edge's alignment would make a NaN offset; the body scrolls to its
/// end and its rows stay laid where they are.
#[test]
fn a_key_past_the_rows_laid_with_rows_inserted_after_them_stays_finite() -> TestResult {
    let mut window = Window::of(30, false);
    window.shown.set(Some(20));
    window.settle(idle());
    window.click_cell(5, 0, false)?;
    window.rest();
    for _ in 5..19 {
        window.key(egui::Key::ArrowDown);
    }
    window.rest();
    assert!(window.in_view(19)?, "row 19 current and shown");
    let (rows, key) = window.data.get();
    window.data.set((rows + 5, key));
    window.changes.borrow_mut().push((true, 25, 5));
    window.key(egui::Key::ArrowDown);
    window.rest();
    let laid = window.cell(19, 0)?;
    assert!(laid.is_finite(), "the last row laid at a place: {laid:?}");
    assert!(
        window.in_view(19)?,
        "the body at its end: {laid:?} in {:?}",
        window.view.borrow()
    );
    Ok(())
}

/// Review S, question (a): a scroll still moving at the press, egui smoothing one notch of a
/// mouse wheel over a tenth of a second, ends no wait: rows inserted above are followed by the
/// scroll at the wait's end; a notch of the user's after the press, while it still moves, ends
/// it.
#[test]
fn a_scroll_moving_at_the_press_ends_no_wait() -> TestResult {
    let notch = |at: egui::Pos2| {
        let mut input = idle();
        input.events.push(egui::Event::PointerMoved(at));
        input.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -1.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        input
    };
    for (lazy, again) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut window = Window::of(24, lazy);
        window.height.set(166.0);
        window.settle(idle());
        let centre = window.table.borrow().center();
        window.pass(notch(centre));
        let before = window.cell(4, 0)?.top();
        window.pass(idle());
        window.pass(idle());
        let moving = window.cell(4, 0)?.top();
        assert!(
            moving < before,
            "lazy {lazy}: still moving: {before} {moving}"
        );
        let row = 4;
        let at = window.cell(row, 1)?.center();
        for pressed in [true, false] {
            window.pass(pointer(at, pressed));
        }
        assert!(
            window.cell(row, 0)?.top() < moving,
            "lazy {lazy}: moving after the press"
        );
        if again {
            window.pass(notch(centre));
        }
        window.change(true, 0, 8);
        window.rest();
        assert_eq!(
            window.in_view(row + 8).unwrap_or(false),
            !again,
            "lazy {lazy}, again {again}: the wait kept, its end scrolling to the row's new \
             place, unless the user scrolled again"
        );
    }
    Ok(())
}

/// The R1 rule as measured: a key's release ends no wait (K444): letting go of Ctrl after a
/// Ctrl+click, and of Ctrl with Shift still held, which egui tells as
/// the modifiers held changing; rows inserted above are followed by the scroll at the wait's end.
#[test]
fn letting_go_of_a_modifier_ends_no_wait() -> TestResult {
    use egui::Modifiers;
    for (held, left) in [
        (Modifiers::CTRL, Modifiers::NONE),
        (Modifiers::CTRL | Modifiers::SHIFT, Modifiers::SHIFT),
    ] {
        let mut window = Window::of(16, false);
        window.height.set(166.0);
        window.multi.set(true);
        window.settle(idle());
        let at = window.cell(2, 1)?.center();
        for pressed in [true, false] {
            let mut input = pointer(at, pressed);
            for event in &mut input.events {
                if let egui::Event::PointerButton { modifiers, .. } = event {
                    *modifiers = held;
                }
            }
            if pressed {
                input.events.insert(0, egui::Event::ModifiersChanged(held));
            }
            window.pass(input);
        }
        let mut input = idle();
        input.events.push(egui::Event::ModifiersChanged(left));
        window.pass(input);
        window.change(true, 0, 8);
        window.rest();
        assert!(
            window.in_view(10)?,
            "{held:?} to {left:?}: the wait kept, its end scrolling to the row's new place"
        );
    }
    Ok(())
}

/// kde-more.md K381: Escape on the focused view leaves it the focus, the current item and the
/// selection, a second Escape the same, where egui would take the focus away; and it ends the
/// wait a press started as any key the view receives (K363): rows inserted above then are
/// followed by no scroll.
#[test]
fn escape_keeps_the_focus_and_ends_the_wait() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.click_cell(2, 1, false)?;
        assert!(window.table_focused(), "lazy {lazy}: the press focused it");
        for second in [false, true] {
            window.key(egui::Key::Escape);
            assert!(
                window.table_focused(),
                "lazy {lazy}, second {second}: the focus kept"
            );
            assert_eq!(
                window.selected(),
                Some(2),
                "lazy {lazy}: the selection kept"
            );
            assert_eq!(
                window.current()?,
                [(2, 1)],
                "lazy {lazy}: the current cell kept"
            );
        }
        window.change(true, 0, 8);
        window.rest();
        assert!(
            window.in_view(0)?,
            "lazy {lazy}: no scroll at the wait's end"
        );
    }
    Ok(())
}

/// Review T, should 3: Escape while a press on a row is held keeps the view's focus as well
/// (K381), though the row asks egui for the focus in every pass the button is down, which egui
/// would answer with its default filter; and it still ends the wait the press started (K363).
#[test]
fn escape_during_a_held_press_keeps_the_focus_and_ends_the_wait() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.click_cell(5, 1, false)?;
        let at = window.cell(2, 1)?.center();
        window.pass(pointer(at, true));
        window.settle(idle());
        assert!(window.table_focused(), "lazy {lazy}: the press focused it");
        window.key(egui::Key::Escape);
        assert!(window.table_focused(), "lazy {lazy}: the focus kept");
        window.pass(pointer(at, false));
        window.settle(idle());
        assert!(
            window.table_focused(),
            "lazy {lazy}: the focus kept after the release"
        );
        assert_eq!(window.current()?, [(2, 1)], "lazy {lazy}");
        window.change(true, 0, 8);
        window.rest();
        assert!(
            window.in_view(0)?,
            "lazy {lazy}: no scroll at the wait's end"
        );
    }
    Ok(())
}

/// K446, K447, a row-selecting `QTableWidget` in `ExtendedSelection` with rows selected and an
/// application that selects at the press and the release (`Look::chosen_by_press`,
/// `Look::chosen_by_release`): a left press on a selected row keeps the selection and its
/// release selects the row alone; the second press of a double click changes nothing more; a
/// Ctrl press on a selected row deselects it at the press, and a Ctrl double click turns a row
/// over once.
#[test]
fn a_press_on_a_selected_row_among_several_selects_it_alone_at_the_release() -> TestResult {
    let mut window = Window::new();
    window.multi.set(true);
    window.at_press.set(true);
    window.settle(idle());
    let at = window.cell(2, 1)?.center();
    let button = |window: &mut Window, pressed: bool, ctrl: bool| {
        let mut input = pointer(at, pressed);
        if ctrl {
            let held = egui::Event::ModifiersChanged(egui::Modifiers::CTRL);
            input.events.insert(0, held);
            for event in &mut input.events {
                if let egui::Event::PointerButton { modifiers, .. } = event {
                    *modifiers = egui::Modifiers::CTRL;
                }
            }
        }
        window.pass(input);
        window.several.borrow().iter().copied().collect::<Vec<_>>()
    };
    let three = || std::collections::BTreeSet::from([1, 2, 3]);
    window.several.replace(three());
    assert_eq!(
        button(&mut window, true, false),
        [1, 2, 3],
        "the press keeps them"
    );
    assert_eq!(
        button(&mut window, false, false),
        [2],
        "the release, row 2 alone"
    );
    window.rest();
    window.several.replace(three());
    for (pressed, want, what) in [
        (true, vec![1, 2, 3], "first press"),
        (false, vec![2], "first release"),
        (true, vec![2], "second press"),
        (false, vec![2], "second release"),
    ] {
        assert_eq!(
            button(&mut window, pressed, false),
            want,
            "double click, {what}"
        );
    }
    window.rest();
    window.several.replace(three());
    assert_eq!(
        button(&mut window, true, true),
        [1, 3],
        "Ctrl press deselects"
    );
    assert_eq!(button(&mut window, false, true), [1, 3], "its release");
    window.rest();
    window.several.replace(three());
    for (pressed, what) in [
        (true, "first press"),
        (false, "first release"),
        (true, "second press"),
        (false, "second release"),
    ] {
        assert_eq!(
            button(&mut window, pressed, true),
            [1, 3],
            "Ctrl double click, {what}"
        );
    }
    Ok(())
}

/// Review U, should 4 and minor 3: a left press with Shift on a row selected among several
/// chooses it at the press, as KDE's view selects the range there (K473); a
/// second press on a row the theme's double-click interval after the first is a click of its
/// own (K460: presses 400 ms apart are two clicks), one sooner the second of a double click,
/// which chooses nothing.
#[test]
fn a_shift_press_and_a_press_an_interval_later_choose_at_the_press() -> TestResult {
    let r = light(&NtTheme::preset(Preset::KdeBreeze));
    let interval = f64::from(r.timings.double_click_ms.ok_or("an interval")?) / 1000.0;
    // the first press early, where its time and the interval add up exactly
    let first = 0.25;
    assert_eq!((first + interval) - first, interval, "exactly the interval");
    let mut window = Window::new();
    window.multi.set(true);
    let press = |window: &mut Window, row: usize, time: f64, modifiers: egui::Modifiers| {
        let at = window.cell(row, 1)?.center();
        let mut chosen = None;
        for pressed in [true, false] {
            let mut input = pointer(at, pressed);
            input.time = Some(time + if pressed { 0.0 } else { 0.05 });
            input
                .events
                .insert(0, egui::Event::ModifiersChanged(modifiers));
            for event in &mut input.events {
                if let egui::Event::PointerButton { modifiers: m, .. } = event {
                    *m = modifiers;
                }
            }
            window.pass(input);
            if pressed {
                chosen = window.by_press.get().0;
            }
        }
        Ok::<_, String>(chosen)
    };
    // with Ctrl, which a selected row leaves to no release
    let ctrl = egui::Modifiers::CTRL;
    assert_eq!(
        press(&mut window, 4, first, ctrl)?,
        Some(4),
        "a first press"
    );
    assert_eq!(
        press(&mut window, 4, first + interval, ctrl)?,
        Some(4),
        "a press the interval later"
    );
    window.several.replace([1, 2, 3].into());
    assert_eq!(
        press(&mut window, 2, 10.0, egui::Modifiers::SHIFT)?,
        Some(2),
        "a Shift press on a selected row"
    );
    assert_eq!(press(&mut window, 0, 30.0, ctrl)?, Some(0), "a first press");
    assert_eq!(
        press(&mut window, 0, 30.0 + interval - 0.05, ctrl)?,
        None,
        "a press sooner"
    );
    Ok(())
}

/// Review T, should 4: an application that selects at the press as `Look::chosen_by_press`
/// says, taking a row's click only where it is not the pointer's
/// (`Response::clicked_by(PointerButton::Primary)`), selects a row a press chose once, and still
/// selects one an assistive technology clicks (AccessKit's `Click`), which egui reports as a
/// click by no button.
#[test]
fn selecting_at_the_press_keeps_an_assistive_click() -> TestResult {
    use egui::accesskit::{Action, ActionRequest, TreeId};
    let mut window = Window::new();
    window.at_press.set(true);
    window.settle(idle());
    window.click_cell(1, 1, false)?;
    assert_eq!(window.selected(), Some(1), "the press chose it");
    let row = window.row_ids.borrow().get(&3).copied().ok_or("row 3")?;
    window.settle(egui::RawInput {
        events: vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: row.accesskit_id(),
            data: None,
        })],
        ..idle()
    });
    assert_eq!(window.selected(), Some(3), "the assistive click chose it");
    Ok(())
}

/// kde-more.md K363 (1): a key pressed while another widget holds the focus ("after", F5) is not the view's
/// and ends no wait: rows inserted above then are followed by the scroll at the wait's end.
#[test]
fn a_key_to_another_widget_leaves_the_wait() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.click_cell(2, 0, false)?;
        window.focus_button(1)?;
        window.key(egui::Key::F5);
        window.change(true, 0, 8);
        window.rest();
        assert!(
            window.in_view(10)?,
            "lazy {lazy}: the wait's end shows row 10"
        );
    }
    Ok(())
}

/// The handle of the body's scroll bar in the last pass: the narrow filled rectangle at the
/// table's right edge, in the body's view and shorter than it.
fn bar_handle(window: &Window) -> Result<egui::Rect, String> {
    let view = *window.view.borrow();
    let right = window.table.borrow().right();
    rects(&window.out)
        .into_iter()
        .filter(|s| s.fill.a() > 0)
        .map(|s| s.rect)
        .find(|rect| {
            rect.width() < 20.0
                && rect.right() > right - 20.0
                && rect.right() <= right + 1.0
                && rect.height() > 10.0
                && rect.height() < view.height() - 1.0
                && view.y_range().contains(rect.center().y)
        })
        .ok_or_else(|| format!("no handle in {view:?}"))
}

/// kde-more.md K363 (3): a press on the scroll bar's handle that moves nothing ends no wait, in a body the
/// wheel scrolled first to a place a press's own reckoning of it does not keep to the bit (17.3
/// points): rows inserted above are followed by the scroll at the wait's end.
#[test]
fn a_press_on_the_handle_that_moves_nothing_leaves_the_wait() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(24, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.wheel(17.3);
        let row = (0..24)
            .find(|&row| window.in_view(row).unwrap_or(false))
            .ok_or("no row in view")?;
        window.click_cell(row, 0, false)?;
        window.change(true, 0, 8);
        let moved = row + 8;
        assert!(
            !window.in_view(moved).unwrap_or(false),
            "lazy {lazy}: row {moved} out of view"
        );
        let handle = bar_handle(&window)?.center();
        let top = window.cell(row.saturating_sub(1), 0).ok();
        let chosen = window.selected();
        window.pass(pointer(handle, true));
        window.pass(pointer(handle, false));
        assert_eq!(
            window.cell(row.saturating_sub(1), 0).ok(),
            top,
            "lazy {lazy}: the press moved nothing"
        );
        assert_eq!(window.selected(), chosen, "lazy {lazy}: no row pressed");
        window.rest();
        assert!(
            window.in_view(moved)?,
            "lazy {lazy}: the wait's end shows row {moved}"
        );
    }
    Ok(())
}

/// kde-more.md K363: a right press on a row shown in part starts the wait as a left one does: one
/// double-click interval later the row is shown whole.
#[test]
fn a_right_press_starts_the_wait() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        let (row, at) = part_shown(&window)?;
        for pressed in [true, false] {
            window.pass(egui::RawInput {
                events: vec![
                    egui::Event::PointerMoved(at),
                    egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Secondary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                focused: true,
                ..Default::default()
            });
        }
        assert!(window.in_view(0)?, "lazy {lazy}: the press scrolls nothing");
        window.rest();
        assert!(
            window.in_view(row)?,
            "lazy {lazy}: row {row} whole after the interval"
        );
    }
    Ok(())
}

/// R1: under a theme that states no double-click interval (material-3) a press starts no wait,
/// and a row pressed in part stays in part.
#[test]
fn a_press_scrolls_nothing_where_no_interval_is_stated() -> TestResult {
    let r = NtTheme::preset(Preset::Material3).resolve(&ThemeContext::dark());
    assert_eq!(r.timings.double_click_ms, None, "material-3 states none");
    let mut window = Window::made_in(Preset::Material3, |ctx| ctx, 16, false);
    let mut part = Err("not laid".to_owned());
    // one of the two heights cuts a row, whatever whole number of rows the other holds
    for height in [166.0, 173.0] {
        window.height.set(height);
        window.settle(idle());
        part = part_shown(&window);
        if part.is_ok() {
            break;
        }
    }
    let (row, at) = part?;
    window.click_at(at, false);
    window.rest();
    window.rest();
    assert_eq!(window.selected(), Some(row), "the click chooses");
    assert!(window.in_view(0)?, "no scroll");
    assert!(!window.in_view(row)?, "row {row} still in part");
    Ok(())
}

/// N1 (`list.interaction`): ios-13 states none, so its table is press-only: a click chooses
/// its row, Down chooses nothing, and a double click is egui's, told at the second click's
/// release; with `QtItemView` stated by a patch, Down chooses the next row and the double click
/// is told at the second press, as Qt pairs presses (K549, K552). Under Qt alone a Ctrl+click
/// on the chosen row turns it over, a right or a middle press chooses a row, and a press outside
/// the view counts toward pairing.
#[test]
fn a_tables_keys_and_pairing_are_qts_where_the_theme_states_the_interaction() -> TestResult {
    let own = NtTheme::preset(Preset::Ios13);
    assert_eq!(light(&own).list.interaction, None, "ios-13 states none");
    let qt = patched_theme(
        Preset::Ios13,
        "[widgets.list]\ninteraction = \"qt_item_view\"\n",
    );
    for (theme, stated) in [(&own, false), (&qt, true)] {
        let mut window = Window::made_of(theme, |ctx| ctx, ROWS, false);
        // room for every row, high ones too
        window.height.set(400.0);
        window.settle(idle());
        window.click_cell(1, 0, false)?;
        assert_eq!(window.selected(), Some(1), "{stated}: the click chooses");
        window.key(egui::Key::ArrowDown);
        let down = if stated { Some(2) } else { Some(1) };
        assert_eq!(window.selected(), down, "{stated}: Down");
        // a second past the first click, which egui would count a third with
        window.rest();
        window.doubled.borrow_mut().clear();
        let at = window.cell(0, 0)?.center();
        window.pass(pointer(at, true));
        window.pass(pointer(at, false));
        window.pass(pointer(at, true));
        let at_press = window.doubled.borrow().clone();
        window.pass(pointer(at, false));
        let at_release = window.doubled.borrow().clone();
        let one = vec![(0, egui::PointerButton::Primary)];
        // the pairing and Qt's three press rules, each checked and the cases that miss told
        // together
        let mut wrong = Vec::new();
        if stated && at_press != one {
            wrong.push(format!("Qt's pairing, at the second press: {at_press:?}"));
        }
        if !stated && (!at_press.is_empty() || at_release != one) {
            wrong.push(format!(
                "egui's double click, at its release: {at_press:?} {at_release:?}"
            ));
        }
        // a Ctrl+click on the chosen row turns its selection over under Qt alone (K447)
        window.rest();
        window.click_cell(1, 0, false)?;
        window.rest();
        window.click_cell(1, 0, true)?;
        let ctrl = if stated { None } else { Some(1) };
        if window.selected() != ctrl {
            wrong.push(format!("a Ctrl+click: {:?}", window.selected()));
        }
        // a right and a middle press choose a row under Qt alone (K300, K564)
        let none = egui::Modifiers::NONE;
        for (button, row) in [
            (egui::PointerButton::Secondary, 3),
            (egui::PointerButton::Middle, 4),
        ] {
            window.rest();
            let before = window.selected();
            let at = window.cell(row, 0)?.center();
            tap(&mut window, button, at, none);
            window.settle(idle());
            let after = if stated { Some(row) } else { before };
            if window.selected() != after {
                wrong.push(format!("{button:?}: {:?}", window.selected()));
            }
        }
        // a press on the header, just outside the view, dragged away (no click), then a double
        // click on the first row below it: Qt pairs the first press on the row with the one
        // outside, so the second pairs with none and no double click is told (K549, K550);
        // egui counts clicks alone, and tells the double click
        window.rest();
        window.doubled.borrow_mut().clear();
        let view = *window.view.borrow();
        let cell = window.cell(0, 0)?;
        let on = egui::pos2(cell.center().x, cell.top() + 2.0);
        let outside = on - egui::vec2(0.0, 5.0);
        assert!(
            !view.contains(outside) && cell.contains(on),
            "{view:?} {cell:?}"
        );
        let away = outside + egui::vec2(60.0, 0.0);
        window.pass(pointer(outside, true));
        window.pass(egui::RawInput {
            events: vec![egui::Event::PointerMoved(away)],
            focused: true,
            ..Default::default()
        });
        window.pass(pointer(away, false));
        tap(&mut window, egui::PointerButton::Primary, on, none);
        tap(&mut window, egui::PointerButton::Primary, on, none);
        window.settle(idle());
        assert_eq!(window.selected(), Some(0), "{stated}: the row's clicks");
        let told = if stated { Vec::new() } else { one };
        if doubled(&window) != told {
            wrong.push(format!("a press outside: {:?}", doubled(&window)));
        }
        assert!(wrong.is_empty(), "{stated}: {wrong:?}");
    }
    Ok(())
}

/// The row `row` made current by a click with the view at `offset` points from the table's top
/// first, the press's wait over, and the view then at `back` points from the top (by the wheel),
/// in a table of `rows` rows, `disabled` laid disabled, its body's view 166 high.
fn current_at(
    (rows, disabled, lazy): (usize, &[usize], bool),
    row: usize,
    (offset, back): (f32, f32),
) -> Result<Window, Box<dyn std::error::Error>> {
    let mut window = Window::of(rows, lazy);
    window.height.set(166.0);
    *window.disabled.borrow_mut() = disabled.to_vec();
    window.settle(idle());
    window.wheel(offset);
    window.click_cell(row, 1, false)?;
    window.rest();
    window.wheel(back - offset);
    assert_eq!(window.selected(), Some(row), "row {row} chosen");
    Ok(window)
}

/// The design ruling on probes P1 to P8, P7 (kde-more.md K298, K354): where the
/// place the new current row held before the removal lies past the new last row, the view ends
/// at the rows' new end, the last row's bottom at the view's, and no scroll is left pending: a
/// wheel scroll after it stays. K298's third case (row 9 current of 12, row 10 disabled, the view
/// at the top, row 9 removed: the old row 11, now the last, chosen), and K354's blocks of 40 rows:
/// rows 20 to 29 removed with row 25 current (the old row 30 chosen, four rows above the view)
/// and rows 5 to 22 with row 10 current (the old row 23 chosen, above the view); in both bodies.
#[test]
fn a_removal_whose_place_lies_past_the_new_last_row_ends_at_the_new_end() -> TestResult {
    for lazy in [false, true] {
        let probe = current_at((12, &[], lazy), 0, (0.0, 0.0))?;
        let stride = probe.cell(1, 0)?.top() - probe.cell(0, 0)?.top();
        // the view's top, in rows, at the click and at the removal
        for (rows, disabled, current, (at, count), (offset, back), chosen, shown) in [
            (12, &[10][..], 9, (9, 1), (6.0, 0.0), 10, true),
            (40, &[][..], 25, (20, 10), (24.0, 24.0), 20, false),
            (40, &[][..], 10, (5, 18), (8.0, 8.0), 5, false),
        ] {
            let case = format!("lazy {lazy}, {rows} rows, row {current}, {count} from {at}");
            let (offset, back) = (offset * stride, back * stride);
            let mut window = current_at((rows, disabled, lazy), current, (offset, back))?;
            *window.disabled.borrow_mut() = disabled
                .iter()
                .filter(|&&row| row < at || row >= at + count)
                .map(|&row| if row >= at + count { row - count } else { row })
                .collect();
            window.change(false, at, count);
            window.rest();
            assert_eq!(window.selected(), Some(chosen), "{case}: chosen");
            let last = rows - count - 1;
            let view = *window.view.borrow();
            let bottom = window.cell(last, 0)?.bottom();
            assert!(
                (bottom - view.bottom()).abs() < 0.5,
                "{case}: the last row {last} ends at {bottom}, not at the view's {view:?}"
            );
            assert_eq!(
                window.in_view(chosen).unwrap_or(false),
                shown,
                "{case}: row {chosen} in view"
            );
            // nothing pending: a scroll up stays
            window.wheel(-3.0 * stride);
            window.rest();
            assert!(
                !window.in_view(last).unwrap_or(false),
                "{case}: the wheel's scroll kept"
            );
        }
    }
    Ok(())
}

/// P7 per pixel (kde-more.md K298, K354), the view 2.5 rows down: the current row
/// removed whose successor's place is cut at the view's top brings that place to the top; one
/// whose place is whole in view scrolls nothing; one whose place is cut at the bottom brings its
/// bottom to the view's; in both bodies.
#[test]
fn a_removal_in_a_view_at_part_of_a_row_scrolls_by_pixels() -> TestResult {
    #[derive(Debug)]
    enum Place {
        Top,
        Whole,
        Bottom,
    }
    for lazy in [false, true] {
        let probe = current_at((40, &[], lazy), 0, (0.0, 0.0))?;
        let stride = probe.cell(1, 0)?.top() - probe.cell(0, 0)?.top();
        let offset = 2.5 * stride;
        let probe = current_at((40, &[], lazy), 3, (offset, offset))?;
        let view = *probe.view.borrow();
        let cut = (3..40)
            .find(|&row| {
                probe
                    .cell(row, 0)
                    .is_ok_and(|cell| cell.bottom() > view.bottom() + 0.5)
            })
            .ok_or("a row cut at the bottom")?;
        for (current, clicked_at, kind) in [
            (1, 0.0, Place::Top),
            (3, offset, Place::Whole),
            (cut - 1, offset, Place::Bottom),
        ] {
            let case = format!("lazy {lazy}, the place {kind:?}, row {current} removed");
            let mut window = current_at((40, &[], lazy), current, (clicked_at, offset))?;
            let before = *window.view.borrow();
            let place = window.cell(current + 1, 0)?;
            let cut_at_top = place.top() < before.top() - 0.5;
            let cut_at_bottom = place.bottom() > before.bottom() + 0.5;
            let found = match (cut_at_top, cut_at_bottom) {
                (true, false) => matches!(kind, Place::Top),
                (false, false) => matches!(kind, Place::Whole),
                (false, true) => matches!(kind, Place::Bottom),
                (true, true) => false,
            };
            assert!(found, "{case}: the place {place:?} in {before:?}");
            window.change(false, current, 1);
            window.rest();
            assert_eq!(window.selected(), Some(current), "{case}: chosen");
            let view = *window.view.borrow();
            let at = window.cell(current + 1, 0)?;
            let (got, want) = match kind {
                Place::Top => (at.top(), view.top()),
                Place::Whole => (at.top(), place.top()),
                Place::Bottom => (at.bottom(), view.bottom()),
            };
            assert!(
                (got - want).abs() < 0.5,
                "{case}: the place {at:?} in {view:?}, at {got}, not {want}"
            );
        }
    }
    Ok(())
}

/// The design ruling on probes P1 to P8, P8 (kde-more.md K355): rows replaced keep the body's
/// scroll offset, the view one row down; the focus coming back by Tab with none current makes
/// the first row current, unselected, and scrolls nothing, row 0 left above the view; Down then
/// chooses row 1, wholly in view, with no scroll; rows replaced by fewer leave the view at their
/// end; in both bodies.
#[test]
fn rows_replaced_keep_the_offset_and_the_focus_back_scrolls_nothing() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(12, lazy);
        window.height.set(166.0);
        window.settle(idle());
        let stride = window.cell(1, 0)?.top() - window.cell(0, 0)?.top();
        window.focus_button(0)?;
        window.key(egui::Key::Tab);
        window.key(egui::Key::ArrowDown);
        assert_eq!(window.selected(), Some(1), "lazy {lazy}: Down");
        window.wheel(stride);
        let top = |window: &Window| -> Result<f32, String> {
            Ok(window.cell(1, 0)?.top() - window.view.borrow().top())
        };
        assert!(
            top(&window)?.abs() < 0.5,
            "lazy {lazy}: the view from row 1"
        );
        window.selected.replace(None);
        window.replace(12);
        assert!(top(&window)?.abs() < 0.5, "lazy {lazy}: the offset kept");
        window.focus_button(0)?;
        window.key(egui::Key::Tab);
        window.rest();
        assert!(window.table_focused(), "lazy {lazy}: the focus back");
        assert_eq!(window.selected(), None, "lazy {lazy}: nothing chosen");
        assert!(
            top(&window)?.abs() < 0.5,
            "lazy {lazy}: the focus back scrolls nothing"
        );
        assert!(
            !window.in_view(0).unwrap_or(false),
            "lazy {lazy}: row 0 above"
        );
        window.key(egui::Key::ArrowDown);
        window.rest();
        assert_eq!(window.selected(), Some(1), "lazy {lazy}: Down after");
        assert!(
            top(&window)?.abs() < 0.5,
            "lazy {lazy}: Down scrolls nothing"
        );
        // fewer rows: the view at their end
        let mut window = Window::of(40, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.wheel(30.0 * stride);
        window.replace(20);
        window.rest();
        let view = *window.view.borrow();
        let bottom = window.cell(19, 0)?.bottom();
        assert!(
            (bottom - view.bottom()).abs() < 0.5,
            "lazy {lazy}: 20 rows left, the last ending at {bottom} in {view:?}"
        );
    }
    Ok(())
}

/// The design triage's M14 (kde-more.md K289): rows reordered move the current item with its row,
/// choose nothing and scroll nothing, the view keeping the focus, and Down then goes on from the
/// item's new row; a reorder told before a press's wait ends is followed by the wait's scroll to
/// the item's new place (K303, K348); in both bodies. The rows are reversed.
#[test]
fn rows_reordered_move_the_current_item_and_scroll_nothing() -> TestResult {
    let reversed: Vec<usize> = (0..16).rev().collect();
    for lazy in [false, true] {
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.click_cell(2, 1, false)?;
        window.rest();
        window.selected.replace(None);
        window.reorder.replace(Some(reversed.clone()));
        window.settle(idle());
        window.rest();
        assert_eq!(window.selected(), None, "lazy {lazy}: nothing chosen");
        assert!(window.in_view(0)?, "lazy {lazy}: no scroll");
        assert!(window.table_focused(), "lazy {lazy}: the focus kept");
        window.key(egui::Key::ArrowDown);
        window.rest();
        assert_eq!(window.selected(), Some(14), "lazy {lazy}: Down from row 13");
        // before the wait's end
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        window.click_cell(2, 1, false)?;
        window.reorder.replace(Some(reversed.clone()));
        window.pass(idle());
        assert!(
            window.in_view(0)?,
            "lazy {lazy}: the reorder scrolls nothing"
        );
        window.rest();
        assert!(
            window.in_view(13)?,
            "lazy {lazy}: the wait's end shows row 13"
        );
    }
    Ok(())
}

/// kde-more.md K288 (the design triage's M13): in a disabled view the current row removed makes
/// the next row current and chosen at once, and the view scrolls to the place it held before the
/// removal, as in an enabled one: row 5 current at the view's bottom, the view disabled, row 5
/// removed: the old row 6 chosen, the view scrolled one row, to the place it held.
#[test]
fn a_removal_in_a_disabled_view_chooses_and_scrolls() -> TestResult {
    for lazy in [false, true] {
        let mut window = Window::of(12, lazy);
        window.height.set(166.0);
        window.settle(idle());
        let stride = window.cell(1, 0)?.top() - window.cell(0, 0)?.top();
        window.click_cell(4, 0, false)?;
        window.key(egui::Key::ArrowDown);
        window.rest();
        assert_eq!(window.selected(), Some(5), "lazy {lazy}: Down");
        let top = window.cell(3, 0)?.top();
        window.off.set(true);
        window.settle(idle());
        window.change(false, 5, 1);
        assert_eq!(
            window.selected(),
            Some(5),
            "lazy {lazy}: the old row 6 chosen"
        );
        window.rest();
        let moved = top - window.cell(3, 0)?.top();
        // half a point, as in [`a_removal_scrolls_to_the_new_rows_place_before_it`]
        assert!(
            (moved - stride).abs() < 0.5,
            "lazy {lazy}: scrolled {moved}, one row of {stride}"
        );
    }
    Ok(())
}

/// kde-more.md K298 (the current row below the view removed: the view scrolled down until the
/// place the new current row held stands at its bottom, no part of a row past it in view): a
/// key's move below the view, Down onto the row under the last in view, scrolls until that row's
/// bottom stands at the view's own bottom edge, though egui keeps the cells' `item_spacing.y`
/// between a row it scrolls to and the view's edge; then, the view scrolled back to its top, that
/// row removed, the view scrolls down until the place the new current row held before the
/// removal, the next row's, ends at its bottom alike; in a body that lays every row and in one
/// that lays the rows in view alone.
#[test]
fn a_scroll_to_a_row_ends_at_the_views_edge() -> TestResult {
    use egui::Key;
    for lazy in [false, true] {
        let mut window = Window::of(16, lazy);
        window.height.set(166.0);
        window.settle(idle());
        let margin = window.ctx.global_style().spacing.item_spacing.y;
        assert!(margin > 0.5, "a spacing to keep out: {margin}");
        let below = (0..16).find(|&row| !window.in_view(row).unwrap_or(false));
        let Some(below) = below.filter(|&row| row > 1) else {
            return Err(format!("lazy {lazy}: no row below the view").into());
        };
        // the last row wholly in view current, Down onto the one under it
        window.click_cell(below - 1, 0, false)?;
        window.key(Key::ArrowDown);
        window.rest();
        assert_eq!(window.selected(), Some(below), "lazy {lazy}: Down");
        let view = *window.view.borrow();
        let bottom = window.cell(below, 0)?.bottom();
        assert!(
            (bottom - view.bottom()).abs() < 0.5,
            "lazy {lazy}: Down: row {below} ends at {bottom} in {view:?}"
        );
        let next = window.cell(below + 1, 0).map(|cell| cell.top());
        assert!(
            next.is_err() || next.is_ok_and(|top| top >= view.bottom() - 0.5),
            "lazy {lazy}: Down: no part of row {} in view",
            below + 1
        );
        // the view scrolled back to its top, the current row below it, removed, the next one
        // current: the view scrolls down as far as shows its place, the next row's, at its
        // bottom
        let stride = window.cell(1, 0)?.top() - window.cell(0, 0)?.top();
        window.wheel(-16.0 * stride);
        assert!(window.in_view(0)?, "lazy {lazy}: scrolled back to row 0");
        assert!(
            !window.in_view(below).unwrap_or(false),
            "lazy {lazy}: row {below} below the view"
        );
        window.change(false, below, 1);
        window.rest();
        assert_eq!(
            window.selected(),
            Some(below),
            "lazy {lazy}: the old row {} chosen",
            below + 1
        );
        let view = *window.view.borrow();
        let bottom = window.cell(below + 1, 0)?.bottom();
        assert!(
            (bottom - view.bottom()).abs() < 0.5,
            "lazy {lazy}: removed: row {} ends at {bottom} in {view:?}",
            below + 1
        );
        let next = window.cell(below + 2, 0).map(|cell| cell.top());
        assert!(
            next.is_err() || next.is_ok_and(|top| top >= view.bottom() - 0.5),
            "lazy {lazy}: removed: no part of row {} in view",
            below + 2
        );
    }
    Ok(())
}

/// Review P, must 2, K274 (1): a page is the rows wholly in view up and down also where the
/// columns are wider than the view: PageDown from the first cell chooses (5, 0).
#[test]
fn a_table_wider_than_its_view_pages_by_its_rows() -> TestResult {
    use egui::Key;
    let mut window = Window::of(12, false);
    window.height.set(166.0);
    window.width.set(5000.0);
    window.settle(idle());
    let view = *window.view.borrow();
    let row = window.cell(0, COLUMNS - 1)?;
    assert!(row.right() > view.right(), "wider: {row:?} {view:?}");
    window.focus_button(0)?;
    window.key(Key::Tab);
    window.key(Key::PageDown);
    window.rest();
    assert_eq!(window.selected(), Some(5), "PageDown");
    Ok(())
}

/// Review P, should 1 and minor 3, K275 (2), K277: where the wrap would reach a disabled row, Tab
/// and Shift+Tab leave the table for the widget after and before it, with Ctrl held too, the
/// current cell and the selection kept.
#[test]
fn tab_and_ctrl_tab_leave_both_ways_at_a_disabled_end() -> TestResult {
    use egui::{Key, Modifiers};
    let ctrl_shift = Modifiers::CTRL | Modifiers::SHIFT;
    for (disabled, from, modifiers, button) in [
        (0, (11, 2), Modifiers::NONE, 1),
        (0, (11, 2), Modifiers::CTRL, 1),
        (11, (0, 0), Modifiers::SHIFT, 0),
        (11, (0, 0), ctrl_shift, 0),
    ] {
        let mut window = Window::of(12, false);
        window.height.set(400.0);
        window.disabled.replace(vec![disabled]);
        window.settle(idle());
        window.click_cell(from.0, from.1, false)?;
        window.key_with(modifiers, Key::Tab);
        let case = format!("row {disabled} disabled, {modifiers:?}");
        let want = window.buttons.borrow().get(button).map(|b| b.id);
        assert_eq!(window.ctx.memory(|m| m.focused()), want, "{case}: left");
        assert_eq!(
            window.selected(),
            Some(from.0),
            "{case}: the selection kept"
        );
        window.focus_button(0)?;
        window.key(Key::Tab);
        assert_eq!(window.current()?, [from], "{case}: the current cell kept");
    }
    Ok(())
}

impl Window {
    /// A table of 12 rows, its body laying those in view alone, its view tall enough to show
    /// them all with room under them (480 points: the harness's choice).
    fn tall() -> Self {
        let window = Self::of(12, true);
        window.height.set(480.0);
        window
    }

    /// The rows and the columns the table keeps selected ([`Table::selection`]), as the last pass
    /// read them.
    fn rows_picked(&self) -> Vec<usize> {
        self.picked.borrow().0.clone()
    }

    fn columns_picked(&self) -> Vec<usize> {
        self.picked.borrow().1.clone()
    }

    /// The current cell, as the table's ring shows it where no line is selected, read without
    /// changing the selection.
    fn ring(&self) -> Result<Vec<(usize, usize)>, String> {
        self.ringed()
    }
}

/// kde-more.md K1172, K1173 (a row-selecting view, `ExtendedSelection`), the table keeping its
/// selection: Shift with Down and Up extends and shrinks from the anchor; Shift with End and
/// Right moves along the row and keeps it; a Ctrl+click keeps the earlier rows and the range then
/// runs from it; Ctrl+Down moves without selecting, and Shift+Down then replaces the range,
/// keeping the rows before the Ctrl+click (K1275); Ctrl+A selects every row, a plain move
/// then its row alone; a Shift+click selects from the anchor; Ctrl+Space turns the current row
/// over, Space on it then adds it again (K1260); Ctrl+Shift+Home leaves the selection
/// (K1173, K1275); the application's own `selected` is not read.
#[test]
fn several_rows_extend_and_turn_over_by_the_keys() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Rows));
    window.settle(idle());
    window.click_cell(2, 0, false)?;
    assert_eq!(window.rows_picked(), [2], "a click");
    window.key_with(M::SHIFT, Key::ArrowDown);
    window.key_with(M::SHIFT, Key::ArrowDown);
    assert_eq!(window.rows_picked(), [2, 3, 4], "Shift+Down twice");
    window.key_with(M::SHIFT, Key::ArrowUp);
    assert_eq!(window.rows_picked(), [2, 3], "Shift+Up");
    window.key_with(M::SHIFT, Key::End);
    window.key_with(M::SHIFT, Key::ArrowLeft);
    assert_eq!(
        window.rows_picked(),
        [2, 3],
        "Shift+End and Shift+Left along the row"
    );
    let at = window.cell(7, 1)?.center();
    window.click_with(at, M::CTRL);
    assert_eq!(window.rows_picked(), [2, 3, 7], "a Ctrl+click");
    window.key_with(M::SHIFT, Key::ArrowDown);
    assert_eq!(
        window.rows_picked(),
        [2, 3, 7, 8],
        "the range from the Ctrl+click"
    );
    window.key_with(M::CTRL, Key::ArrowDown);
    assert_eq!(window.rows_picked(), [2, 3, 7, 8], "Ctrl+Down moves alone");
    window.key_with(M::SHIFT, Key::ArrowDown);
    assert_eq!(
        window.rows_picked(),
        [2, 3, 9, 10],
        "Shift+Down after Ctrl+Down: the range replaced, what the Ctrl+click left kept (K1275)"
    );
    window.key_with(M::CTRL, Key::A);
    assert_eq!(window.rows_picked(), (0..12).collect::<Vec<_>>(), "Ctrl+A");
    window.key(Key::ArrowDown);
    assert_eq!(window.rows_picked(), [11], "Down after Ctrl+A");
    let at = window.cell(8, 0)?.center();
    window.click_with(at, M::SHIFT);
    assert_eq!(window.rows_picked(), [8, 9, 10, 11], "a Shift+click");
    window.key_with(M::CTRL, Key::Space);
    assert_eq!(window.rows_picked(), [9, 10, 11], "Ctrl+Space");
    window.key(Key::Space);
    assert_eq!(window.rows_picked(), [8, 9, 10, 11], "Space adds (K1260)");
    window.key_with(M::SHIFT, Key::PageDown);
    let paged = window.rows_picked();
    let last = *paged.last().ok_or("none selected")?;
    assert!(last > 9, "Shift+PageDown a page: {paged:?}");
    assert_eq!(paged, (8..=last).collect::<Vec<_>>(), "from the anchor");
    window.key_with(M::CTRL | M::SHIFT, Key::Home);
    assert_eq!(window.rows_picked(), paged, "Ctrl+Shift+Home");
    // the harness's own choice, row 0 by the last key's click, is not what the table draws
    assert_eq!(window.selected(), Some(0), "the application's own choice");
    assert!(!paged.contains(&0), "the application's selection not read");
    Ok(())
}

/// kde-more.md K274 (1), K277, K282: one row at a time, the table keeping it: a Ctrl move inside
/// the selected row deselects it, one to another row selects that alone; Shift with Down acts as
/// Down; Ctrl+A changes nothing. Rows inserted and removed move it with its row (K275 (7)).
#[test]
fn one_row_at_a_time_turns_over_at_ctrl() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Row));
    window.settle(idle());
    window.click_cell(5, 0, false)?;
    assert_eq!(window.rows_picked(), [5], "a click");
    window.key_with(M::CTRL, Key::ArrowRight);
    assert_eq!(
        window.rows_picked(),
        [] as [usize; 0],
        "Ctrl+Right in the row"
    );
    window.key_with(M::CTRL, Key::ArrowDown);
    assert_eq!(window.rows_picked(), [6], "Ctrl+Down");
    window.key_with(M::SHIFT, Key::ArrowDown);
    assert_eq!(window.rows_picked(), [7], "Shift+Down as Down");
    window.key_with(M::CTRL, Key::A);
    assert_eq!(window.rows_picked(), [7], "Ctrl+A");
    window.change(true, 0, 2);
    assert_eq!(window.rows_picked(), [9], "two rows inserted above");
    window.change(false, 0, 1);
    assert_eq!(window.rows_picked(), [8], "one removed above");
    Ok(())
}

/// The cases no measurement states, the selection as it was: a middle press with Ctrl or
/// Shift; in a column-selecting table a middle press; a click with Ctrl and Shift together.
#[test]
fn what_no_measurement_states_leaves_the_selection_as_it_was() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Rows));
    window.settle(idle());
    window.click_cell(2, 0, false)?;
    let at = window.cell(4, 0)?.center();
    window.click_with(at, M::CTRL);
    assert_eq!(window.rows_picked(), [2, 4], "a Ctrl+click");
    let at = window.cell(6, 0)?.center();
    for held in [M::CTRL, M::SHIFT, M::CTRL | M::SHIFT] {
        window.click_by(at, B::Middle, held);
        assert_eq!(window.rows_picked(), [2, 4], "a middle press with {held:?}");
    }
    window.click_with(at, M::CTRL | M::SHIFT);
    assert_eq!(window.rows_picked(), [2, 4], "a click with Ctrl and Shift");
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Columns));
    window.settle(idle());
    window.click_cell(5, 1, false)?;
    assert_eq!(window.columns_picked(), [1], "a click on (5, 1)");
    let at = window.cell(5, 2)?.center();
    window.click_by(at, B::Middle, M::NONE);
    assert_eq!(window.columns_picked(), [1], "a middle press on (5, 2)");
    Ok(())
}

/// K1276: a right press in a column-selecting table makes the pressed cell current and
/// tells the right click; several columns, plain: on a selected column the selection kept, on
/// an unselected one that column alone; with Shift or Ctrl nothing; one column at a time the
/// pressed column alone, Shift and Ctrl held too. Down then selects the current column alone.
#[test]
fn a_right_press_in_a_column_table() -> TestResult {
    use egui::{Key, Modifiers as M, PointerButton as B};
    let two = |mode| -> Result<Window, Box<dyn std::error::Error>> {
        let mut window = Window::tall();
        window.mode.set(Some(mode));
        window.settle(idle());
        window.click_cell(5, 0, false)?;
        let at = window.cell(5, 1)?.center();
        window.click_with(at, M::CTRL);
        Ok(window)
    };
    let mut window = two(tables::Selection::Columns)?;
    assert_eq!(window.columns_picked(), [0, 1]);
    let at = window.cell(8, 0)?.center();
    window.click_by(at, B::Secondary, M::NONE);
    assert_eq!(window.columns_picked(), [0, 1], "plain on column 0: kept");
    assert_eq!(window.secondary.get(), Some(8), "the right click told");
    for held in [M::SHIFT, M::CTRL] {
        let at = window.cell(8, 2)?.center();
        window.click_by(at, B::Secondary, held);
        assert_eq!(
            window.columns_picked(),
            [0, 1],
            "{held:?} on column 2: kept"
        );
    }
    window.key(Key::ArrowDown);
    assert_eq!(window.columns_picked(), [2], "Down: (9, 2), column 2 alone");
    let mut window = two(tables::Selection::Columns)?;
    let at = window.cell(8, 2)?.center();
    window.click_by(at, B::Secondary, M::NONE);
    assert_eq!(window.columns_picked(), [2], "plain on column 2: alone");
    for held in [M::NONE, M::SHIFT, M::CTRL] {
        let mut window = Window::tall();
        window.mode.set(Some(tables::Selection::Column));
        window.settle(idle());
        window.click_cell(5, 1, false)?;
        assert_eq!(window.columns_picked(), [1]);
        let at = window.cell(8, 2)?.center();
        window.click_by(at, B::Secondary, held);
        assert_eq!(window.columns_picked(), [2], "one at a time, {held:?}");
        let at = window.cell(8, 0)?.center();
        window.click_by(at, B::Secondary, held);
        assert_eq!(window.columns_picked(), [0], "one at a time, {held:?} on 0");
    }
    Ok(())
}

/// K1276's set-up (review AV, S1): one column at a time, after a click on (5, 0), a
/// Ctrl+click or a Shift+click on (5, 1) selects column 1 alone; then on (7, 1), the selected
/// column, a Ctrl+click turns it off at the press and a Shift+click keeps it (review AW, S2;
/// both not measured, a row's Ctrl press waiting for its release, K447).
#[test]
fn one_column_at_a_time_a_modified_click_selects_its_column_alone() -> TestResult {
    use egui::Modifiers as M;
    for held in [M::CTRL, M::SHIFT] {
        let mut window = Window::tall();
        window.mode.set(Some(tables::Selection::Column));
        window.settle(idle());
        window.click_cell(5, 0, false)?;
        assert_eq!(window.columns_picked(), [0], "{held:?}: a click on (5, 0)");
        let at = window.cell(5, 1)?.center();
        window.click_with(at, held);
        assert_eq!(window.columns_picked(), [1], "{held:?} on (5, 1)");
        let at = window.cell(7, 1)?.center();
        window.click_with(at, held);
        let want: &[usize] = if held == M::CTRL { &[] } else { &[1] };
        assert_eq!(window.columns_picked(), want, "{held:?} on (7, 1)");
    }
    Ok(())
}

/// K447 (review AV, S3): one row at a time, the table keeping it, a Ctrl press on the selected
/// row leaves it selected and its release deselects it; the next Ctrl press on it, no double
/// click's second, selects it at the press. Press and release each in a pass of their own.
#[test]
fn one_row_at_a_time_a_ctrl_press_on_the_selected_row_waits_for_its_release() -> TestResult {
    let ctrl = egui::Modifiers::CTRL;
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Row));
    window.settle(idle());
    window.click_cell(3, 0, false)?;
    window.rest();
    assert_eq!(window.rows_picked(), [3], "row 3 selected");
    let at = window.cell(3, 0)?.center();
    let held = |pressed| egui::RawInput {
        events: vec![
            egui::Event::ModifiersChanged(ctrl),
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: ctrl,
            },
        ],
        focused: true,
        ..Default::default()
    };
    window.pass(held(true));
    assert_eq!(window.rows_picked(), [3], "kept at the press");
    window.pass(held(false));
    assert_eq!(
        window.rows_picked(),
        [] as [usize; 0],
        "deselected at the release"
    );
    window.rest();
    window.pass(held(true));
    assert_eq!(window.rows_picked(), [3], "the next press selects it");
    window.pass(held(false));
    window.rest();
    assert_eq!(window.rows_picked(), [3], "its release keeps it");
    Ok(())
}

/// K446, K447, K474 (review AW, S1; review AX, S2): the release a press on a selected row
/// waits for counts where egui counts no click: after a hold past egui's 0.8 s (K474 held 1 s),
/// under an atlas built with `Builder::keep_click_limit`, which keeps that limit for the mouse,
/// and after a move on the row past the click distance, the theme's drag distance the install
/// plugin sets (K544; not measured). One row at a time a Ctrl press on the selected row
/// deselects it at such a release; with several selected a plain press on one of them selects
/// it alone there. A release over another row changes nothing (not measured).
#[test]
fn a_press_left_to_its_release_counts_after_a_hold_or_a_move_on_the_row() -> TestResult {
    use egui::Modifiers as M;
    let r = light(&NtTheme::preset(Preset::KdeBreeze));
    let drag = r.timings.drag_threshold_px.ok_or("a drag distance")?;
    let button = |at, pressed, modifiers| {
        pointer_by(at, egui::PointerButton::Primary, pressed, modifiers, false)
    };
    for (mode, row, modifiers, kept) in [
        (tables::Selection::Row, 3, M::CTRL, vec![3]),
        (tables::Selection::Rows, 5, M::NONE, vec![3, 5]),
    ] {
        let mut window = Window::tall();
        window.mode.set(Some(mode));
        window.settle(idle());
        window.click_cell(3, 0, false)?;
        if mode == tables::Selection::Rows {
            let at = window.cell(5, 0)?.center();
            window.click_with(at, M::CTRL);
        }
        window.rest();
        let at = window.cell(row, 0)?.center();
        window.pass(button(at, true, modifiers));
        let mut input = idle();
        input.events.push(egui::Event::ModifiersChanged(modifiers));
        let to = window.cell(row + 2, 0)?.center();
        input.events.push(egui::Event::PointerMoved(to));
        window.pass(input);
        window.pass(button(to, false, modifiers));
        assert_eq!(
            window.rows_picked(),
            kept,
            "{mode:?}: released over row {}",
            row + 2
        );
    }
    for moved in [false, true] {
        for (mode, row, modifiers, kept, want) in [
            (tables::Selection::Row, 3, M::CTRL, vec![3], vec![]),
            (tables::Selection::Rows, 5, M::NONE, vec![3, 5], vec![5]),
        ] {
            let mut window = Window::tall();
            window.mode.set(Some(mode));
            window.keep_click_limit()?;
            window.click_cell(3, 0, false)?;
            if mode == tables::Selection::Rows {
                let at = window.cell(5, 0)?.center();
                window.click_with(at, M::CTRL);
            }
            window.rest();
            let what = format!("{mode:?}, moved {moved}");
            let at = window.cell(row, 0)?.center();
            window.pass(button(at, true, modifiers));
            let pressed = window.ctx.input(|i| i.time);
            let to = if moved {
                // past the click distance, egui's own and the theme's, on the row's first cell
                let own = window.ctx.options(|o| o.input_options.max_click_dist);
                let to = at + egui::vec2(drag.max(own) + 1.0, 0.0);
                assert!(window.cell(row, 0)?.contains(to), "{what}: on the cell");
                let mut input = idle();
                input.events.push(egui::Event::ModifiersChanged(modifiers));
                input.events.push(egui::Event::PointerMoved(to));
                window.pass(input);
                to
            } else {
                // a second of egui's clock with the button held, past egui's click duration
                window.rest();
                let held = window.ctx.input(|i| i.time) - pressed;
                let most = window.ctx.options(|o| o.input_options.max_click_duration);
                assert!(held > most, "{what}: held {held} s, past {most} s");
                at
            };
            assert_eq!(window.rows_picked(), kept, "{what}: kept until the release");
            window.pass(button(to, false, modifiers));
            let clicked = window
                .ctx
                .input(|i| i.pointer.button_clicked(egui::PointerButton::Primary));
            assert!(!clicked, "{what}: no click of egui's");
            assert_eq!(window.rows_picked(), want, "{what}: at the release");
        }
    }
    Ok(())
}

/// One pass's input: `by` pressed or released at `at` with `modifiers` held, the pointer moved
/// there first; where `touch`, a touch starting or ending there besides, as egui-winit sends
/// a touch's press and lift with the pointer's.
fn pointer_by(
    at: egui::Pos2,
    by: egui::PointerButton,
    pressed: bool,
    modifiers: egui::Modifiers,
    touch: bool,
) -> egui::RawInput {
    let mut events = vec![egui::Event::ModifiersChanged(modifiers)];
    if touch {
        events.push(egui::Event::Touch {
            device_id: egui::TouchDeviceId(0),
            id: egui::TouchId(0),
            phase: if pressed {
                egui::TouchPhase::Start
            } else {
                egui::TouchPhase::End
            },
            pos: at,
            force: None,
        });
    }
    events.push(egui::Event::PointerMoved(at));
    events.push(egui::Event::PointerButton {
        pos: at,
        button: by,
        pressed,
        modifiers,
    });
    egui::RawInput {
        events,
        focused: true,
        ..Default::default()
    }
}

impl Window {
    /// The atlas installed again, built with `Builder::keep_click_limit`, which keeps egui's
    /// click duration for the mouse too, as `Window::made` builds it otherwise.
    fn keep_click_limit(&mut self) -> TestResult {
        use native_theme_egui::native_theme::MotionPreference;
        let theme = NtTheme::preset(Preset::KdeBreeze);
        let [light, light_inactive, dark, dark_inactive] = [
            ThemeContext::light(),
            ThemeContext::light().with_window_active(false),
            ThemeContext::dark(),
            ThemeContext::dark().with_window_active(false),
        ]
        .map(|ctx| theme.resolve(&ctx.with_motion(MotionPreference::Reduced)));
        ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
            .keep_click_limit()
            .build()?
            .install(&self.ctx);
        self.settle(idle());
        Ok(())
    }

    /// Rows 3 and 5 selected, several at a time, the table keeping them.
    fn three_and_five(&mut self) -> TestResult {
        self.mode.set(Some(tables::Selection::Rows));
        self.settle(idle());
        self.click_cell(3, 0, false)?;
        let at = self.cell(5, 0)?.center();
        self.click_with(at, egui::Modifiers::CTRL);
        self.rest();
        assert_eq!(self.rows_picked(), [3, 5], "rows 3 and 5");
        Ok(())
    }

    /// A left press on the first column's title, dragged to row `row`'s first cell and released
    /// there.
    fn title_dragged_to(&mut self, row: usize) -> TestResult {
        use egui::PointerButton::Primary;
        let title = self.titles.borrow().first().copied().ok_or("no title")?;
        let none = egui::Modifiers::NONE;
        self.pass(pointer_by(title.center(), Primary, true, none, false));
        let to = self.cell(row, 0)?.center();
        let mut input = idle();
        input.events.push(egui::Event::PointerMoved(to));
        self.pass(input);
        self.pass(pointer_by(to, Primary, false, none, false));
        Ok(())
    }
}

/// Review AX, M1: a press no row left to its release ends the wait an earlier press on a row
/// left: after a middle click on row 5 (K1261: row 5 alone, its wait ended by the release)
/// and Ctrl+A, a left press on a title dragged to row 5 and released there keeps every row;
/// after a touch on row 5 that egui saw no release of (`PointerGone`, as egui-winit ends a
/// cancelled touch), the same drag keeps rows 3 and 5 (both not measured).
#[test]
fn a_press_off_the_rows_ends_a_row_s_wait_for_its_release() -> TestResult {
    use egui::{Key, Modifiers as M, PointerButton as B};
    let mut window = Window::tall();
    window.three_and_five()?;
    let at = window.cell(5, 0)?.center();
    window.click_by(at, B::Middle, M::NONE);
    assert_eq!(window.rows_picked(), [5], "the middle click: row 5 alone");
    window.rest();
    window.key_with(M::CTRL, Key::A);
    let every: Vec<usize> = (0..12).collect();
    assert_eq!(window.rows_picked(), every, "Ctrl+A");
    window.title_dragged_to(5)?;
    assert_eq!(window.rows_picked(), every, "the title dragged to row 5");
    let mut window = Window::tall();
    window.three_and_five()?;
    window.pass(pointer_by(at, B::Primary, true, M::NONE, true));
    let mut input = idle();
    input.events.push(egui::Event::Touch {
        device_id: egui::TouchDeviceId(0),
        id: egui::TouchId(0),
        phase: egui::TouchPhase::Cancel,
        pos: at,
        force: None,
    });
    input.events.push(egui::Event::PointerGone);
    window.settle(input);
    assert_eq!(window.rows_picked(), [3, 5], "the touch cancelled");
    window.rest();
    window.title_dragged_to(5)?;
    assert_eq!(window.rows_picked(), [3, 5], "the title dragged to row 5");
    Ok(())
}

/// Review AX, S1: a touch on a selected row among several held past egui's click duration
/// (`InputOptions::max_click_duration`, kept for a touch), and a press on one whose body a
/// scroll the user made while it waited moved (a wheel turned while the button is held; not one
/// still moving at the press), choose nothing at the release over the row (both not measured;
/// K362 measured a scroll ending the other wait, the one for the scroll to the current row).
#[test]
fn a_long_touch_or_a_scroll_ends_a_row_s_wait_for_its_release() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    let mut window = Window::tall();
    window.three_and_five()?;
    let at = window.cell(5, 0)?.center();
    window.pass(pointer_by(at, B::Primary, true, M::NONE, true));
    let pressed = window.ctx.input(|i| i.time);
    window.rest();
    let held = window.ctx.input(|i| i.time) - pressed;
    let most = window.ctx.options(|o| o.input_options.max_click_duration);
    assert!(held > most, "held {held} s, past {most} s");
    window.pass(pointer_by(at, B::Primary, false, M::NONE, true));
    let clicked = window.ctx.input(|i| i.pointer.button_clicked(B::Primary));
    assert!(!clicked, "no click of egui's");
    assert_eq!(window.rows_picked(), [3, 5], "the long touch: kept");
    let mut window = Window::of(16, false);
    window.height.set(166.0);
    window.three_and_five()?;
    let at = window.cell(5, 0)?.center();
    window.pass(pointer_by(at, B::Primary, true, M::NONE, false));
    let mut input = idle();
    input.events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -20.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: M::NONE,
    });
    window.pass(input);
    for _ in 0..10 {
        window.pass(idle());
    }
    let to = window.cell(5, 0)?.center();
    assert_ne!(to, at, "the body scrolled");
    window.pass(pointer_by(to, B::Primary, false, M::NONE, false));
    assert_eq!(window.rows_picked(), [3, 5], "the scroll: kept");
    Ok(())
}

/// What [`Window::held_through`] left: the rows selected and the current item.
type Held = (Vec<usize>, Option<(usize, usize)>);

impl Window {
    /// Where `kept`, rows 3 and 5 selected by the table ([`Window::three_and_five`]), else row 0
    /// clicked, the application selecting the row clicked; a left press on row 5 held, `change`
    /// made to the rows while it is held, and the release at the press's place, over the row
    /// numbered 5 then; the rows the table keeps selected after it, or the application's row,
    /// and the current item.
    fn held_through(
        &mut self,
        kept: bool,
        change: impl FnOnce(&mut Self),
    ) -> Result<Held, Box<dyn std::error::Error>> {
        use egui::{Modifiers as M, PointerButton as B};
        if kept {
            self.three_and_five()?;
        } else {
            self.click_cell(0, 0, false)?;
            self.rest();
        }
        let at = self.cell(5, 0)?.center();
        self.pass(pointer_by(at, B::Primary, true, M::NONE, false));
        change(self);
        assert!(self.cell(5, 0)?.contains(at), "the pointer over row 5");
        self.pass(pointer_by(at, B::Primary, false, M::NONE, false));
        self.settle(idle());
        let chosen = if kept {
            self.rows_picked()
        } else {
            self.selected().into_iter().collect()
        };
        Ok((chosen, self.current_item.get()))
    }

    /// The rows reordered by `to`, each row's new number at its old one, told the table in the
    /// next pass.
    fn reordered(&mut self, to: Vec<usize>) {
        *self.reorder.borrow_mut() = Some(to);
        self.settle(idle());
    }
}

/// Rows 5 and 6 of twelve swapped.
fn five_and_six_swapped() -> Vec<usize> {
    (0..12)
        .map(|row| match row {
            5 => 6,
            6 => 5,
            row => row,
        })
        .collect()
}

/// Review AY, M1; review AZ, M1 and MINOR 2: one row inserted at 0 during a press on row 5
/// moves the press with its row: the release over the place of row 5, which now holds the row
/// that was 4, never pressed, chooses nothing, the current item the pressed row's, (6, 0): the
/// table's selection of rows 3 and 5 moved to rows 4 and 6, the application's row 0 kept, as
/// egui's click on the row numbered 5 is told none (not measured).
#[test]
fn a_row_inserted_moves_a_row_s_wait_for_its_release() -> TestResult {
    for (kept, want) in [(true, vec![4, 6]), (false, vec![0])] {
        let mut window = Window::tall();
        let held = window.held_through(kept, |window| window.change(true, 0, 1))?;
        assert_eq!(
            held,
            (want, Some((6, 0))),
            "kept {kept}: one row inserted at 0"
        );
    }
    Ok(())
}

/// Review AZ, M1 and MINOR 2: rows 5 and 6 reordered during a press on row 5 move the press
/// with its row: the release over the place of row 5, which now holds the row that was 6,
/// chooses nothing, the current item (6, 0): the table's rows 3 and 6 kept, the application's
/// row 0 kept (not measured).
#[test]
fn rows_reordered_move_a_row_s_press_with_its_row() -> TestResult {
    for (kept, want) in [(true, vec![3, 6]), (false, vec![0])] {
        let mut window = Window::tall();
        let held = window.held_through(kept, |window| window.reordered(five_and_six_swapped()))?;
        assert_eq!(
            held,
            (want, Some((6, 0))),
            "kept {kept}: rows 5 and 6 swapped"
        );
    }
    Ok(())
}

/// Review AZ, M1 and MINOR 2: row 0 removed during a press on row 5 moves the press back with
/// its row: the release over the place of row 5, which now holds the row that was 6, chooses
/// nothing, the current item (4, 0): the table's rows 2 and 4 kept, the application's row 0,
/// as it holds it, kept (not measured).
#[test]
fn a_row_removed_above_moves_a_row_s_press_with_its_row() -> TestResult {
    for (kept, want) in [(true, vec![2, 4]), (false, vec![0])] {
        let mut window = Window::tall();
        let held = window.held_through(kept, |window| window.change(false, 0, 1))?;
        assert_eq!(held, (want, Some((4, 0))), "kept {kept}: row 0 removed");
    }
    Ok(())
}

/// Review AY, M1; review AZ, MINOR 2: the pressed row removed while its press waits for its
/// release ends the wait: the release over the row numbered 5 then, the one that was 6, keeps
/// row 3, and the row above the removed one is current, (4, 0), as K1262 has it (the hold
/// not measured).
#[test]
fn a_row_removed_ends_its_wait_for_its_release() -> TestResult {
    let mut window = Window::tall();
    let held = window.held_through(true, |window| window.change(false, 5, 1))?;
    assert_eq!(held, (vec![3], Some((4, 0))), "row 5 removed");
    Ok(())
}

/// Review AY, M1; review AZ, M1 and MINOR 2: the rows replaced ([`Table::rows_key`]) during a
/// press on row 5 end the press: the release over row 5 of the new rows chooses nothing and
/// leaves none current (K273 (5)): the table selects nothing, the application keeps row 0 (the
/// hold not measured).
#[test]
fn rows_replaced_end_a_row_s_wait_for_its_release() -> TestResult {
    for (kept, want) in [(true, vec![]), (false, vec![0])] {
        let mut window = Window::tall();
        let held = window.held_through(kept, |window| window.replace(12))?;
        assert_eq!(held, (want, None), "kept {kept}: the rows replaced");
    }
    Ok(())
}

/// Review AZ, M1: egui tracks a press by the row's number. Row 0 clicked, the application
/// selecting at the click, a press on row 5 held and one row inserted at 0: the row numbered 5
/// under the still pointer, the one that was 4, is drawn hovered, not pressed, as before the
/// press (not measured).
#[test]
fn a_row_inserted_during_a_hold_is_not_drawn_pressed() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    let mut window = Window::tall();
    window.click_cell(0, 0, false)?;
    window.rest();
    let cell = window.cell(5, 0)?;
    let (at, spot) = (
        cell.center(),
        egui::pos2(cell.right() - 6.0, cell.bottom() - 4.0),
    );
    let colour = |window: &Window| {
        let picture = Picture::of(&window.ctx, window.out.shapes.clone());
        picture.at(egui::Color32::BLACK, spot)
    };
    let mut input = idle();
    input.events.push(egui::Event::PointerMoved(at));
    window.settle(input);
    let hovered = colour(&window);
    window.pass(pointer_by(at, B::Primary, true, M::NONE, false));
    for _ in 0..3 {
        window.pass(idle());
    }
    let pressed = |window: &Window| window.pressed_look.borrow().clone();
    assert_eq!(pressed(&window), [5], "row 5 drawn pressed");
    window.change(true, 0, 1);
    assert_eq!(pressed(&window), [6], "the row pressed, at its new place");
    assert_eq!(
        colour(&window),
        hovered,
        "the row now numbered 5 drawn hovered"
    );
    Ok(())
}

/// Review AZ, M1: a key during a press's hold moves the current item on and the hold does not
/// put it back: row 5 pressed and held, Down: the current item is (6, 0) while the button is
/// held and after its release (not measured).
#[test]
fn a_key_during_a_hold_moves_the_current_item_for_good() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    let mut window = Window::tall();
    let at = window.cell(5, 0)?.center();
    window.pass(pointer_by(at, B::Primary, true, M::NONE, false));
    window.pass(idle());
    assert_eq!(window.current_item.get(), Some((5, 0)), "the press");
    window.pass(pressed(egui::Key::ArrowDown));
    for _ in 0..3 {
        window.pass(idle());
    }
    assert_eq!(window.current_item.get(), Some((6, 0)), "Down, held");
    window.pass(pointer_by(at, B::Primary, false, M::NONE, false));
    window.settle(idle());
    assert_eq!(window.current_item.get(), Some((6, 0)), "Down, released");
    Ok(())
}

/// Review AZ, MINOR 1: the release of a press on row 5, among rows 3 and 5 selected, and the
/// next press in one slow frame are read in their order: the release chooses row 5 alone, as
/// K446 measured the release, where the next press is on a title, or is the second of a fast
/// double click on row 5 (one frame holding both not measured).
#[test]
fn a_release_before_a_press_in_one_pass_chooses_its_row() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    for title in [true, false] {
        let mut window = Window::tall();
        window.three_and_five()?;
        let at = window.cell(5, 0)?.center();
        let next = if title {
            window
                .titles
                .borrow()
                .first()
                .copied()
                .ok_or("no title")?
                .center()
        } else {
            at
        };
        window.pass(pointer_by(at, B::Primary, true, M::NONE, false));
        let mut input = pointer_by(at, B::Primary, false, M::NONE, false);
        input
            .events
            .extend(pointer_by(next, B::Primary, true, M::NONE, false).events);
        window.pass(input);
        assert_eq!(window.rows_picked(), [5], "title {title}: the slow frame");
        window.pass(pointer_by(next, B::Primary, false, M::NONE, false));
        window.settle(idle());
        assert_eq!(window.rows_picked(), [5], "title {title}: the next release");
    }
    Ok(())
}

/// Review AZ, S1: a wheel the user turns while a press on row 5, among rows 3 and 5 selected,
/// waits for its release ends the wait though the table asks for its own scroll in the pass
/// the wheel's scroll first shows in (the wait the press started ending there, K503) or in the
/// pass before: the release over row 5 chooses nothing (not measured). The wheel turned in the
/// pass just before the wait's end, which moves the body first at that end; and turned in a
/// pass of no time after the one before, which egui's smoothing moves no part of, so that the
/// body moves first in the pass after the end, while egui still smooths the wheel.
#[test]
fn a_wheel_just_before_the_wait_s_end_ends_a_row_s_wait_for_its_release() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    for no_time in [false, true] {
        let mut window = Window::of(16, false);
        window.height.set(166.0);
        window.three_and_five()?;
        let here = window.cell(5, 0)?.center();
        let start = window.ctx.input(|i| i.time) + 0.02;
        let mut press = pointer_by(here, B::Primary, true, M::NONE, false);
        press.time = Some(start);
        window.pass(press);
        for k in 1..=4 {
            window.pass(at(start + 0.1 * f64::from(k)));
        }
        let mut wheel = at(start + if no_time { 0.4 } else { 0.48 });
        if no_time {
            wheel.predicted_dt = 0.0;
        }
        wheel.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -20.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: M::NONE,
        });
        let before = window.cell(5, 0)?.top();
        window.pass(wheel);
        window.pass(at(start + 0.52));
        for k in 1..=20 {
            window.pass(at(start + 0.52 + 0.02 * f64::from(k)));
        }
        assert_ne!(
            window.cell(5, 0)?.top(),
            before,
            "no time {no_time}: scrolled"
        );
        let to = window.cell(5, 0)?.center();
        window.pass(pointer_by(to, B::Primary, false, M::NONE, false));
        assert_eq!(window.rows_picked(), [3, 5], "no time {no_time}: kept");
    }
    Ok(())
}

/// Review AY, S1: the table's own scroll ends no press's wait for its release: rows 3 and the
/// first row the view shows in part selected, a left press on that row's part in view held
/// past the wait the press starts (K503), whose end scrolls the row whole under the still
/// pointer, and released there: the row is selected alone (a part-shown row held past the
/// wait not measured).
#[test]
fn the_table_s_own_scroll_ends_no_wait_for_a_release() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    let mut window = Window::of(16, false);
    window.height.set(166.0);
    window.mode.set(Some(tables::Selection::Rows));
    window.settle(idle());
    let (row, at) = part_shown(&window)?;
    window.click_cell(3, 0, false)?;
    window.click_with(at, M::CTRL);
    window.rest();
    window.wheel(-200.0);
    assert_eq!(part_shown(&window)?, (row, at), "row {row} in part again");
    assert_eq!(window.rows_picked(), [3, row], "rows 3 and {row}");
    window.pass(pointer_by(at, B::Primary, true, M::NONE, false));
    window.rest();
    assert!(window.in_view(row)?, "row {row} whole after the wait");
    assert!(
        window.cell(row, 1)?.contains(at),
        "the pointer still over row {row}"
    );
    window.pass(pointer_by(at, B::Primary, false, M::NONE, false));
    assert_eq!(window.rows_picked(), [row], "row {row} alone");
    Ok(())
}

/// Review AY, MINOR 4: a wheel's notch egui still smooths at a left press on row 3, among rows
/// 3 and 5 selected, moves the body after the press and ends no wait for its release: held
/// until the body stands still and released over the row, row 3 is selected alone (not
/// measured).
#[test]
fn a_scroll_still_moving_at_the_press_ends_no_wait_for_its_release() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    let mut window = Window::of(16, false);
    window.height.set(166.0);
    window.three_and_five()?;
    let at = window.cell(3, 0)?.center();
    let mut input = idle();
    input.events.push(egui::Event::PointerMoved(at));
    input.events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -10.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: M::NONE,
    });
    window.pass(input);
    window.pass(pointer_by(at, B::Primary, true, M::NONE, false));
    let pressed = window.cell(3, 0)?;
    window.rest();
    let rested = window.cell(3, 0)?;
    assert_ne!(
        rested.top(),
        pressed.top(),
        "the body moved after the press"
    );
    assert!(rested.contains(at), "the pointer still over row 3");
    window.pass(pointer_by(at, B::Primary, false, M::NONE, false));
    assert_eq!(window.rows_picked(), [3], "row 3 alone");
    Ok(())
}

/// Review AY, MINOR 2 (a): after a touch on row 5, among rows 3 and 5 selected, that egui saw
/// no release of (`PointerGone`, as egui-winit ends a cancelled touch), one slow frame holding
/// a left press on a title, a move to row 5 and the release there keeps rows 3 and 5: the
/// press in that pass ends the touch's wait before its release is read (not measured).
#[test]
fn a_press_and_a_release_in_one_pass_end_an_older_wait() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    let mut window = Window::tall();
    window.three_and_five()?;
    let at = window.cell(5, 0)?.center();
    window.pass(pointer_by(at, B::Primary, true, M::NONE, true));
    let mut input = idle();
    input.events.push(egui::Event::Touch {
        device_id: egui::TouchDeviceId(0),
        id: egui::TouchId(0),
        phase: egui::TouchPhase::Cancel,
        pos: at,
        force: None,
    });
    input.events.push(egui::Event::PointerGone);
    window.settle(input);
    assert_eq!(window.rows_picked(), [3, 5], "the touch cancelled");
    let title = window.titles.borrow().first().copied().ok_or("no title")?;
    let mut input = pointer_by(title.center(), B::Primary, true, M::NONE, false);
    let release = pointer_by(at, B::Primary, false, M::NONE, false);
    input.events.extend(release.events);
    window.pass(input);
    assert_eq!(window.rows_picked(), [3, 5], "the slow frame");
    Ok(())
}

/// Review AY, MINOR 2 (b): a left press on row 5, among rows 3 and 5 selected, released in a
/// pass that did not show the table, a press there too, and that press's release over row 5
/// once the table is shown again keep rows 3 and 5 (not measured).
#[test]
fn a_pass_without_the_table_ends_a_row_s_wait_for_its_release() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    let mut window = Window::tall();
    window.three_and_five()?;
    let at = window.cell(5, 0)?.center();
    window.pass(pointer_by(at, B::Primary, true, M::NONE, false));
    for pressed in [false, true] {
        let input = pointer_by(at, B::Primary, pressed, M::NONE, false);
        let _ = pass(&window.ctx, input, |_| {});
    }
    window.pass(idle());
    window.pass(pointer_by(at, B::Primary, false, M::NONE, false));
    assert_eq!(
        window.rows_picked(),
        [3, 5],
        "the release after the hidden passes"
    );
    Ok(())
}

/// Review AY, MINOR 4: the right button pressed in the pass of a left press on row 5, among
/// rows 3 and 5 selected, and released before it: the left release over row 5 keeps rows 3
/// and 5, another button's release ending the wait (not measured).
#[test]
fn another_button_s_release_ends_a_row_s_wait_for_its_release() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    let mut window = Window::tall();
    window.three_and_five()?;
    let at = window.cell(5, 0)?.center();
    let mut input = pointer_by(at, B::Primary, true, M::NONE, false);
    input.events.push(egui::Event::PointerButton {
        pos: at,
        button: B::Secondary,
        pressed: true,
        modifiers: M::NONE,
    });
    window.pass(input);
    window.pass(pointer_by(at, B::Secondary, false, M::NONE, false));
    window.pass(pointer_by(at, B::Primary, false, M::NONE, false));
    assert_eq!(window.rows_picked(), [3, 5], "the right release first");
    Ok(())
}

/// K1274: Ctrl+Tab and Ctrl+Shift+Tab move as Tab and Shift+Tab, wrapping inside the table,
/// the focus kept; several rows keep their selection; one row at a time a move inside the
/// current row turns it over and one to another row selects that alone.
#[test]
fn ctrl_tab_moves_as_tab_and_selects_as_a_control_move() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Rows));
    window.settle(idle());
    window.click_cell(5, 1, false)?;
    let at = window.cell(8, 0)?.center();
    window.click_with(at, M::CTRL);
    assert_eq!(window.rows_picked(), [5, 8]);
    window.key_with(M::CTRL, Key::Tab);
    window.key_with(M::CTRL, Key::Tab);
    window.key_with(M::CTRL, Key::Tab);
    assert_eq!(window.rows_picked(), [5, 8], "Ctrl+Tab three times: kept");
    assert!(window.table_focused(), "the focus kept");
    window.click_cell(11, 2, false)?;
    window.key_with(M::CTRL, Key::Tab);
    assert_eq!(window.rows_picked(), [11], "the wrap to (0, 0): kept");
    assert!(window.table_focused(), "the focus kept at the wrap");
    window.key(Key::ArrowDown);
    assert_eq!(window.rows_picked(), [1], "(0, 0) current: Down to row 1");
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Row));
    window.settle(idle());
    window.click_cell(5, 1, false)?;
    window.key_with(M::CTRL, Key::Tab);
    assert_eq!(window.rows_picked(), [] as [usize; 0], "inside row 5: off");
    window.key_with(M::CTRL | M::SHIFT, Key::Tab);
    assert_eq!(window.rows_picked(), [5], "Ctrl+Shift+Tab: on again");
    window.key_with(M::CTRL | M::SHIFT, Key::Tab);
    window.key_with(M::CTRL | M::SHIFT, Key::Tab);
    assert_eq!(window.rows_picked(), [4], "to (4, 2): row 4 alone");
    Ok(())
}

/// K1275: Ctrl+Shift+Home and Ctrl+Shift+End select no range and move the anchor: after a
/// click on row 3 and a Ctrl+click on row 5, Ctrl+Shift+Home then a Shift+click on row 2
/// selects rows 0 to 3; Ctrl+Shift+End then a Shift+click on row 8 rows 3 and 8 to 11.
#[test]
fn ctrl_shift_home_and_end_move_the_anchor() -> TestResult {
    use egui::{Key, Modifiers as M};
    for (key, row, want) in [
        (Key::Home, 2, vec![0, 1, 2, 3]),
        (Key::End, 8, vec![3, 8, 9, 10, 11]),
    ] {
        let mut window = Window::tall();
        window.mode.set(Some(tables::Selection::Rows));
        window.settle(idle());
        window.click_cell(3, 1, false)?;
        let at = window.cell(5, 1)?.center();
        window.click_with(at, M::CTRL);
        window.key_with(M::CTRL | M::SHIFT, key);
        assert_eq!(window.rows_picked(), [3, 5], "{key:?}: no range");
        let at = window.cell(row, 1)?.center();
        window.click_with(at, M::SHIFT);
        assert_eq!(window.rows_picked(), want, "{key:?}, Shift+click {row}");
    }
    Ok(())
}

/// A press of `by` at `at` with `modifiers` held, in its own pass, not released.
fn press_by(at: egui::Pos2, by: egui::PointerButton, modifiers: egui::Modifiers) -> egui::RawInput {
    let mut input = pointer(at, true);
    for event in &mut input.events {
        if let egui::Event::PointerButton {
            modifiers: m,
            button,
            ..
        } = event
        {
            *m = modifiers;
            *button = by;
        }
    }
    input
        .events
        .insert(0, egui::Event::ModifiersChanged(modifiers));
    input
}

/// K1262 (review AU, M1): several rows selected, the current row removed, the row above is
/// current and unselected, the other rows kept as they move; a following Down selects its row
/// alone. One row at a time the row after it is current and selected (K275 (7)).
#[test]
fn removing_the_current_row_among_several_makes_the_row_above_current() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Rows));
    window.settle(idle());
    window.click_cell(2, 0, false)?;
    for row in [8, 5] {
        let at = window.cell(row, 0)?.center();
        window.click_with(at, M::CTRL);
    }
    assert_eq!(window.rows_picked(), [2, 5, 8], "rows 2, 5, 8, 5 current");
    window.change(false, 5, 1);
    assert_eq!(window.rows_picked(), [2, 7], "rows 2 and 7 (the old 8)");
    assert_eq!(window.ring()?, [(4, 0)], "row 4 current, unselected");
    window.key(Key::ArrowDown);
    assert_eq!(window.rows_picked(), [5], "Down: its row alone");
    // the review's case: one row selected, the current one not
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Rows));
    window.settle(idle());
    window.click_cell(5, 0, false)?;
    window.key_with(M::CTRL, Key::ArrowDown);
    window.key_with(M::CTRL, Key::ArrowDown);
    window.change(false, 7, 1);
    assert_eq!(window.rows_picked(), [5], "row 5 kept");
    assert_eq!(window.ring()?, [(6, 0)], "row 6 current");
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Row));
    window.settle(idle());
    window.click_cell(5, 0, false)?;
    window.change(false, 5, 1);
    assert_eq!(
        window.rows_picked(),
        [5],
        "one at a time: the next row selected"
    );
    Ok(())
}

/// K274 (1) (review AU, S1): one row at a time, Space after the Tab in selects the current row.
#[test]
fn one_row_at_a_time_space_selects_the_current_row() -> TestResult {
    use egui::Key;
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Row));
    window.settle(idle());
    window.focus_button(0)?;
    window.key(Key::Tab);
    assert_eq!(window.ring()?, [(0, 0)], "the Tab in");
    assert_eq!(window.rows_picked(), [] as [usize; 0]);
    window.key(Key::Space);
    assert_eq!(window.rows_picked(), [0], "Space");
    Ok(())
}

/// K1261: the middle button as the left: on an unselected row its row alone; on a row of
/// several selected the press keeps them and its release leaves its row alone.
#[test]
fn a_middle_press_acts_as_a_left_one() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Rows));
    window.settle(idle());
    window.click_cell(3, 0, false)?;
    let at = window.cell(5, 0)?.center();
    window.click_with(at, M::CTRL);
    assert_eq!(window.rows_picked(), [3, 5]);
    let at = window.cell(8, 1)?.center();
    window.click_by(at, B::Middle, M::NONE);
    assert_eq!(window.rows_picked(), [8], "on row 8");
    window.click_cell(3, 0, false)?;
    let at = window.cell(5, 0)?.center();
    window.click_with(at, M::CTRL);
    let at = window.cell(3, 1)?.center();
    window.pass(press_by(at, B::Middle, M::NONE));
    assert_eq!(window.rows_picked(), [3, 5], "the press keeps them");
    let mut release = pointer(at, false);
    for event in &mut release.events {
        if let egui::Event::PointerButton { button, .. } = event {
            *button = B::Middle;
        }
    }
    window.settle(release);
    assert_eq!(window.rows_picked(), [3], "the release: row 3 alone");
    Ok(())
}

/// K1263, K1270, K1267: a right press with Ctrl or Shift moves the current row alone,
/// the selection kept and the right click told; without them it selects an unselected row
/// alone and keeps a selection it lands in, its row then the anchor a Shift+click's range runs
/// from, which replaces the selection. Where the application selects, no click is reported for
/// it with Ctrl.
#[test]
fn a_right_press_keeps_or_anchors_the_selection() -> TestResult {
    use egui::{Modifiers as M, PointerButton as B};
    let several = |window: &mut Window| -> TestResult {
        window.click_cell(3, 0, false)?;
        let at = window.cell(5, 0)?.center();
        window.click_with(at, M::CTRL);
        assert_eq!(window.rows_picked(), [3, 5]);
        Ok(())
    };
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Rows));
    window.settle(idle());
    several(&mut window)?;
    let at = window.cell(8, 1)?.center();
    window.click_by(at, B::Secondary, M::CTRL);
    assert_eq!(window.rows_picked(), [3, 5], "Ctrl+right on 8");
    assert_eq!(window.ring()?, [(8, 1)], "row 8 current, unselected");
    assert_eq!(window.secondary.get(), Some(8), "the right click told");
    let at = window.cell(3, 1)?.center();
    window.click_by(at, B::Secondary, M::SHIFT);
    assert_eq!(window.rows_picked(), [3, 5], "Shift+right on 3");
    let at = window.cell(8, 1)?.center();
    window.click_by(at, B::Secondary, M::NONE);
    assert_eq!(
        window.rows_picked(),
        [8],
        "a right press on 8: row 8 alone (K380)"
    );
    several(&mut window)?;
    let at = window.cell(3, 1)?.center();
    window.click_by(at, B::Secondary, M::NONE);
    assert_eq!(
        window.rows_picked(),
        [3, 5],
        "a right press on 3 keeps them"
    );
    let at = window.cell(1, 1)?.center();
    window.click_with(at, M::SHIFT);
    assert_eq!(window.rows_picked(), [1, 2, 3], "Shift+click 1: from row 3");
    let mut window = Window::tall();
    window.settle(idle());
    window.click_cell(3, 0, false)?;
    assert_eq!(window.selected(), Some(3));
    let at = window.cell(8, 1)?.center();
    window.click_by(at, B::Secondary, M::CTRL);
    assert_eq!(
        window.selected(),
        Some(3),
        "the application's: no click for Ctrl+right"
    );
    Ok(())
}

/// K1264, K1265, K1183 (review AU, S2 and MINOR 4): a title's press makes (0, column)
/// current, row 0 disabled too; where several columns are selected Shift selects the range
/// from the anchor column and Ctrl turns the column over; Down then moves down the column, the
/// column kept.
#[test]
fn a_titles_press_makes_the_columns_first_cell_current() -> TestResult {
    use egui::{Key, Modifiers as M};
    let titled = |mode| -> Result<Window, Box<dyn std::error::Error>> {
        let mut window = Window::tall();
        window.mode.set(Some(mode));
        window.settle(idle());
        window.click_cell(5, 1, false)?;
        Ok(window)
    };
    let mut window = titled(tables::Selection::Columns)?;
    let title = |window: &Window, column: usize| -> Result<egui::Pos2, String> {
        let titles = window.titles.borrow();
        Ok(titles.get(column).ok_or("no title")?.center())
    };
    let at = title(&window, 2)?;
    window.click_with(at, M::SHIFT);
    assert_eq!(window.columns_picked(), [1, 2], "Shift on title 2");
    let mut window = titled(tables::Selection::Columns)?;
    let at = title(&window, 2)?;
    window.click_with(at, M::CTRL);
    assert_eq!(window.columns_picked(), [1, 2], "Ctrl on title 2");
    let at = title(&window, 1)?;
    window.click_with(at, M::CTRL);
    assert_eq!(window.columns_picked(), [2], "Ctrl on title 1");
    let mut window = titled(tables::Selection::Columns)?;
    window.click_title(1)?;
    window.key(Key::ArrowDown);
    assert_eq!(window.columns_picked(), [1], "Down keeps column 1");
    window.key_with(M::CTRL, Key::Space);
    assert_eq!(window.ring()?, [(1, 1)], "(1, 1) current");
    for mode in [tables::Selection::Columns, tables::Selection::Nothing] {
        let mut window = Window::tall();
        window.mode.set(Some(mode));
        window.disabled.borrow_mut().push(0);
        window.settle(idle());
        window.click_title(2)?;
        window.key(Key::ArrowDown);
        if mode == tables::Selection::Columns {
            window.key_with(M::CTRL, Key::Space);
        }
        assert_eq!(
            window.ring()?,
            [(1, 2)],
            "{mode:?}: (0, 2) current, Down (1, 2)"
        );
    }
    Ok(())
}

/// A press 3 points above a title, within egui's reach of it (`interact_radius`, 5) but off the
/// header, is none of the title's, as it gives the table no focus: a column-selecting table
/// selects no column.
#[test]
fn a_press_beside_a_title_selects_no_column() -> TestResult {
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Columns));
    window.settle(idle());
    let title = window.titles.borrow().get(1).copied().ok_or("no title")?;
    window.click_at(egui::pos2(title.center().x, title.top() - 3.0), false);
    assert_eq!(
        window.columns_picked(),
        [] as [usize; 0],
        "beside the title"
    );
    assert!(!window.table_focused(), "no focus");
    window.click_at(egui::pos2(title.center().x, title.top() + 1.0), false);
    assert_eq!(window.columns_picked(), [1], "on the title");
    Ok(())
}

/// The pointer 3 points above a title, within egui's reach of it but off the header, neither
/// lights the title nor, pressed there, draws it pressed; on the title it does.
#[test]
fn the_pointer_beside_a_title_does_not_light_it() -> TestResult {
    let mut window = Window::tall();
    let title = window.titles.borrow().get(1).copied().ok_or("no title")?;
    let fills = |window: &Window| -> Vec<egui::Color32> {
        rects(&window.out)
            .into_iter()
            .filter(|s| title.contains(s.rect.center()))
            .map(|s| s.fill)
            .collect()
    };
    let beside = egui::pos2(title.center().x, title.top() - 3.0);
    let rest = fills(&window);
    window.settle(moved(beside));
    assert_eq!(fills(&window), rest, "beside");
    window.settle(pointer(beside, true));
    assert_eq!(fills(&window), rest, "pressed beside");
    window.settle(pointer(beside, false));
    window.settle(moved(title.center()));
    assert_ne!(fills(&window), rest, "on it");
    Ok(())
}

/// K276 (review AU, S4): a press on a column's resize handle, which egui_extras lays over the
/// titles' edges, neither selects a column nor makes a cell current.
#[test]
fn a_press_on_a_resize_handle_chooses_no_column() -> TestResult {
    let mut window = Window::tall();
    window.resizable.set(true);
    window.mode.set(Some(tables::Selection::Columns));
    window.settle(idle());
    let (first, second) = {
        let titles = window.titles.borrow();
        let first = *titles.first().ok_or("no title")?;
        let second = *titles.get(1).ok_or("no second title")?;
        (first, second)
    };
    let x = 0.5 * (first.right() + second.left());
    window.click_at(egui::pos2(x, first.center().y), false);
    assert_eq!(window.columns_picked(), [] as [usize; 0], "no column");
    assert_eq!(window.ring()?, [] as [(usize, usize); 0], "no current cell");
    // the title's middle still chooses
    window.click_title(1)?;
    assert_eq!(window.columns_picked(), [1], "title 1");
    // K1277: with a current cell and a selected column, nothing changes
    window.click_at(egui::pos2(x, first.center().y), false);
    assert_eq!(window.columns_picked(), [1], "column 1 kept");
    // K1279: from the button before, the press gives the table the focus, nothing current
    for mode in [tables::Selection::Columns, tables::Selection::Nothing] {
        let mut window = Window::tall();
        window.resizable.set(true);
        window.mode.set(Some(mode));
        window.settle(idle());
        window.focus_button(0)?;
        window.click_at(egui::pos2(x, first.center().y), false);
        assert!(window.table_focused(), "{mode:?}: the table focused");
        assert_eq!(
            window.ring()?,
            [] as [(usize, usize); 0],
            "{mode:?}: none current"
        );
        assert_eq!(
            window.columns_picked(),
            [] as [usize; 0],
            "{mode:?}: none selected"
        );
    }
    Ok(())
}

/// K1259: Tab acts as Right and Shift+Tab as Left, the target's line selected alone, from a
/// row's end to the next row's first cell.
#[test]
fn tab_selects_as_right_does() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Rows));
    window.settle(idle());
    window.click_cell(5, 0, false)?;
    let at = window.cell(8, 0)?.center();
    window.click_with(at, M::CTRL);
    assert_eq!(window.rows_picked(), [5, 8]);
    window.key(Key::Tab);
    assert_eq!(window.rows_picked(), [8], "Tab: row 8 alone");
    window.key(Key::Tab);
    window.key(Key::Tab);
    assert_eq!(window.rows_picked(), [9], "the wrap: row 9 alone");
    window.shift_tab();
    assert_eq!(window.rows_picked(), [8], "Shift+Tab back to row 8");
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Columns));
    window.settle(idle());
    window.click_cell(5, 1, false)?;
    window.key(Key::Tab);
    assert_eq!(window.columns_picked(), [2], "columns: Tab");
    window.key(Key::Tab);
    assert_eq!(window.columns_picked(), [0], "columns: the wrap");
    Ok(())
}

/// K1269, K1266, K1268: Ctrl+A with no current item selects every row and makes none
/// current, Down then (0, 0) alone; a Shift+click with no current item selects from the row at
/// the view's top; Ctrl with the page keys moves alone.
#[test]
fn ctrl_a_and_shift_with_no_current_item() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Rows));
    window.settle(idle());
    window.click_empty()?;
    window.key_with(M::CTRL, Key::A);
    assert_eq!(window.rows_picked(), (0..12).collect::<Vec<_>>(), "Ctrl+A");
    window.key_with(M::CTRL, Key::Space);
    assert_eq!(
        window.rows_picked(),
        (0..12).collect::<Vec<_>>(),
        "none current: Ctrl+Space turns nothing over"
    );
    window.key(Key::ArrowDown);
    assert_eq!(window.rows_picked(), [0], "Down: (0, 0) alone");
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Rows));
    window.settle(idle());
    let at = window.cell(6, 1)?.center();
    window.click_with(at, M::SHIFT);
    assert_eq!(
        window.rows_picked(),
        (0..=6).collect::<Vec<_>>(),
        "Shift+click on 6"
    );
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Rows));
    window.settle(idle());
    window.click_cell(3, 0, false)?;
    window.key_with(M::CTRL, Key::PageDown);
    assert_eq!(window.rows_picked(), [3], "Ctrl+PageDown");
    window.key_with(M::CTRL, Key::ArrowUp);
    assert_eq!(window.rows_picked(), [3], "Ctrl+Up");
    // review AU, MINOR 1: a column-selecting table takes Ctrl+A too (K1258)
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Columns));
    window.settle(idle());
    window.click_cell(3, 1, false)?;
    window.key_with(M::CTRL, Key::A);
    assert_eq!(
        window.columns_picked(),
        (0..COLUMNS).collect::<Vec<_>>(),
        "columns: Ctrl+A"
    );
    Ok(())
}

/// kde-more.md K1182, K1183: a column-selecting table, one column at a time
/// and several: the Tab in makes (0, 0) current with nothing selected; Down selects the current
/// column, Right the next alone; from a click on (5, 1) Down keeps column 1; Ctrl+End selects
/// column 2 alone one at a time, keeps column 1 where several are; Ctrl+Home inside the selected
/// column deselects it one at a time; a click on title 1 makes (0, 1) current and selects column
/// 1; the selected column's cells are filled #3daee9, its title #2d4655, the others #292c30.
#[test]
fn a_column_selecting_table_trades_rows_and_columns() -> TestResult {
    use egui::{Key, Modifiers as M};
    let hex = |s: &str| egui::Color32::from_hex(s).map_err(|e| format!("{s}: {e:?}"));
    for several in [false, true] {
        let mode = if several {
            tables::Selection::Columns
        } else {
            tables::Selection::Column
        };
        let case = format!("{mode:?}");
        let mut window = Window::tall();
        window.mode.set(Some(mode));
        window.settle(idle());
        window.focus_button(0)?;
        window.key(Key::Tab);
        assert_eq!(window.ring()?, [(0, 0)], "{case}: the Tab in");
        assert_eq!(window.columns_picked(), [] as [usize; 0], "{case}: none");
        assert_eq!(window.rows_picked(), [] as [usize; 0], "{case}: no rows");
        window.key(Key::ArrowDown);
        assert_eq!(window.columns_picked(), [0], "{case}: Down");
        window.key(Key::ArrowRight);
        assert_eq!(window.columns_picked(), [1], "{case}: Right");
        window.click_cell(5, 1, false)?;
        window.key(Key::ArrowDown);
        assert_eq!(window.columns_picked(), [1], "{case}: Down keeps column 1");
        window.click_cell(5, 1, false)?;
        window.key_with(M::CTRL, Key::End);
        let want: &[usize] = if several { &[1] } else { &[2] };
        assert_eq!(window.columns_picked(), want, "{case}: Ctrl+End");
        window.click_cell(5, 0, false)?;
        window.key_with(M::CTRL, Key::Home);
        let want: &[usize] = if several { &[0] } else { &[] };
        assert_eq!(
            window.columns_picked(),
            want,
            "{case}: Ctrl+Home in the column"
        );
        let mut window = Window::tall();
        window.mode.set(Some(mode));
        window.settle(idle());
        window.click_title(1)?;
        assert_eq!(window.columns_picked(), [1], "{case}: title 1");
        assert_eq!(window.ring()?, [] as [(usize, usize); 0], "{case}: no ring");
        // Ctrl+Space turns the column over, one at a time too (K1258, K1273)
        window.key_with(M::CTRL, Key::Space);
        assert_eq!(
            window.columns_picked(),
            [] as [usize; 0],
            "{case}: Ctrl+Space"
        );
        window.key_with(M::CTRL, Key::Space);
        assert_eq!(window.columns_picked(), [1], "{case}: Ctrl+Space again");
        assert_eq!(window.ring()?, [] as [(usize, usize); 0], "{case}: no ring");
        let mut away = idle();
        away.events.push(egui::Event::PointerGone);
        window.settle(away);
        let picture = Picture::of(&window.ctx, window.out.shapes.clone());
        let spot = |cell: egui::Rect| egui::pos2(cell.right() - 6.0, cell.center().y);
        let at = |row: usize, column: usize| -> Result<egui::Color32, String> {
            Ok(picture.at(egui::Color32::BLACK, spot(window.cell(row, column)?)))
        };
        let selected = hex("#3daee9")?;
        for row in [0, 3] {
            assert_eq!(at(row, 1)?, selected, "{case}: ({row}, 1) filled");
            assert_ne!(at(row, 0)?, selected, "{case}: ({row}, 0) not");
            assert_ne!(at(row, 2)?, selected, "{case}: ({row}, 2) not");
        }
        let titles = window.titles.borrow().clone();
        let section = |column: usize| -> Result<egui::Color32, String> {
            let title = titles.get(column).ok_or("no title")?;
            let at = egui::pos2(title.left() + 8.0, title.center().y);
            Ok(picture.at(egui::Color32::BLACK, at))
        };
        assert_eq!(section(1)?, hex("#2d4655")?, "{case}: title 1 tinted");
        assert_eq!(section(0)?, hex("#292c30")?, "{case}: title 0");
    }
    Ok(())
}

/// kde-more.md K1184: a table that selects nothing selects no row and no column, and
/// rings its current cell whenever it has the focus, a selected one too; a click on title 2 makes
/// (0, 2) current.
#[test]
fn a_table_that_selects_nothing_rings_its_current_cell() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::tall();
    window.mode.set(Some(tables::Selection::Nothing));
    window.settle(idle());
    window.click_cell(2, 1, false)?;
    assert_eq!(window.ring()?, [(2, 1)], "a click");
    window.key(Key::Space);
    window.key_with(M::CTRL, Key::A);
    assert_eq!(window.ring()?, [(2, 1)], "Space and Ctrl+A");
    assert_eq!(window.rows_picked(), [] as [usize; 0]);
    assert_eq!(window.columns_picked(), [] as [usize; 0]);
    window.click_title(2)?;
    assert_eq!(window.ring()?, [(0, 2)], "title 2");
    Ok(())
}

// ---- review BA: a row's press and release, case by case ------------------------------------

/// Where an event of a [`Case`] comes, read from the table as the pass before laid it.
#[derive(Clone, Copy, Debug)]
enum Spot {
    /// The centre of row `.0`'s first cell.
    Row(usize),
    /// One point above the bottom of row `.0`'s first cell, at its middle across.
    Low(usize),
    /// One point below that bottom: on the row under it.
    Below(usize),
    /// One point inside the right edge of row `.0`'s last cell, at its middle down.
    Edge(usize),
    /// One point right of that edge: off the table.
    Off(usize),
    /// The centre of row `.0`'s first cell moved right past the click distance, egui's and the
    /// theme's drag distance, on the cell.
    Far(usize),
    /// The middle of the part of row `.0`'s first cell the view shows.
    Part(usize),
    /// The first column's title.
    Title,
    /// Where the case's last press came.
    Same,
    /// That place, one point higher.
    Nudged,
    /// The bottom edge of row `.0`'s first cell, at its middle across: the line it shares with
    /// the row under it.
    Line(usize),
    /// The centre of the cell of row `.0` and column `.1`.
    Cell(usize, usize),
    /// The centre of the widget row `.0` holds in its second cell ([`Window::inner`]).
    Inner(usize),
    /// Two points left of that widget, at its middle down: on the row, off the widget.
    BesideInner(usize),
    /// One point inside that widget's left edge, at its middle down.
    InnerEdge(usize),
    /// The centre of row `.0`'s first cell in the second table ([`Window::twin`]).
    Twin(usize),
    /// Two points above the bottom of the body's view, under the last row laid, across the
    /// first column.
    Under,
    /// The middle of the vertical scroll bar's room beside the body, half way down the view.
    Groove,
    /// The centre of the button laid before the table.
    Before,
}

/// An event of a pass of a [`Case`].
#[derive(Clone, Copy, Debug)]
enum Ev {
    /// A button pressed (`down`) or released at a spot with `held` held, the pointer moved
    /// there first; a touch's where `touch`, as egui-winit sends it ([`pointer_by`]).
    Button {
        by: egui::PointerButton,
        at: Spot,
        down: bool,
        held: egui::Modifiers,
        touch: bool,
    },
    /// The pointer moved.
    Move(Spot),
    /// A touch cancelled, as egui-winit ends one: the touch's cancel and the pointer gone.
    Cancel,
    /// The pointer left the window.
    Gone,
    /// A wheel turned by `.0` points down, the pointer where it is.
    Wheel(f32),
}

/// A left press (`down`) or release at `at`.
const fn left(at: Spot, down: bool) -> Ev {
    Ev::Button {
        by: egui::PointerButton::Primary,
        at,
        down,
        held: egui::Modifiers::NONE,
        touch: false,
    }
}

/// A right press (`down`) or release at `at`.
const fn right(at: Spot, down: bool) -> Ev {
    Ev::Button {
        by: egui::PointerButton::Secondary,
        at,
        down,
        held: egui::Modifiers::NONE,
        touch: false,
    }
}

/// A left press (`down`) or release at `at` with Ctrl held.
const fn ctrl(at: Spot, down: bool) -> Ev {
    Ev::Button {
        by: egui::PointerButton::Primary,
        at,
        down,
        held: egui::Modifiers::CTRL,
        touch: false,
    }
}

/// A touch's start (`down`) or end at `at`.
const fn touch(at: Spot, down: bool) -> Ev {
    Ev::Button {
        by: egui::PointerButton::Primary,
        at,
        down,
        held: egui::Modifiers::NONE,
        touch: true,
    }
}

/// A pass, or passes, of a [`Case`].
#[derive(Clone, Copy, Debug)]
enum Step {
    /// One pass with these events.
    In(&'static [Ev]),
    /// One pass with these events, `.0` seconds of egui's clock after the pass before the case's
    /// first such step.
    At(f64, &'static [Ev]),
    /// One pass the table is not shown in, with these events.
    Hidden(&'static [Ev]),
    /// One pass with these events whose first run asks egui to discard it, egui running it
    /// again at once with no events ([`Window::discard`]).
    Discarded(&'static [Ev]),
    /// `.0` idle passes.
    Idle(usize),
    /// One second of idle passes ([`Window::rest`]).
    Rest,
    /// One row inserted at `.0`, or removed there, told the table ([`Window::change`]).
    Insert(usize),
    Remove(usize),
    /// Rows 5 and 6 swapped ([`five_and_six_swapped`]).
    Swap,
    /// The rows replaced ([`Window::replace`]).
    Replace,
    /// Down pressed, in one pass.
    KeyDown,
    /// The body scrolled by `.0` points down by the wheel, to rest ([`Window::wheel`]).
    Scrolled(f32),
    /// One idle pass, whose rows drawn pressed the case states.
    Look,
    /// The rows replaced by none ([`Window::replace`]).
    Empty,
}

/// The table a [`Case`] begins with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Setup {
    /// Twelve rows in a view that shows them all, rows 3 and 5 selected by the table, several
    /// at a time ([`Window::three_and_five`]).
    Kept,
    /// The same, sixteen rows in a view 166 points high.
    Short,
    /// Twelve rows, the application selecting one row, the one clicked, row 0 clicked.
    App,
    /// Twelve rows, one row at a time kept by the table, row 3 selected.
    One,
    /// Twelve rows that sense hover alone (egui_extras' own sense), several kept by the table,
    /// none selected, row 9 disabled.
    Hover,
    /// [`Setup::App`] and a second table after it ([`Window::twin`]).
    AppTwin,
    /// [`Setup::App`] in sixteen rows in a view 166 points high, which scrolls.
    AppShort,
    /// [`Setup::App`] with a button in each row's second cell and row 9 disabled.
    AppParts,
    /// [`Setup::Kept`] with a text edit in each row's second cell.
    Edit,
    /// [`Setup::Kept`] with a button in each row's second cell.
    Button,
    /// [`Setup::Kept`] and a second table after it ([`Window::twin`]), none of its rows
    /// selected.
    Twin,
    /// Twelve rows, several columns kept by the table, none selected.
    Columns,
}

/// What a [`Case`] states beyond every case's: each `None` not asserted.
#[derive(Clone, Copy, Debug)]
struct More {
    /// The rows whose second cell's widget reported a click ([`Window::inner`]).
    inner: Option<&'static [usize]>,
    /// What holds egui's focus at the end.
    focus: Option<Focus>,
    /// The rows [`Rows::clicked_by_double`] held for.
    by_double: Option<&'static [usize]>,
    /// The rows whose response reported a secondary click.
    menus: Option<&'static [usize]>,
    /// The rows the second table selects at the end ([`Window::twin`]).
    twin: Option<&'static [usize]>,
}

/// Nothing more asserted.
const NO: More = More {
    inner: None,
    focus: None,
    by_double: None,
    menus: None,
    twin: None,
};

/// What holds egui's focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Focus {
    /// A cell of the row of the first table.
    Row(usize),
    /// A cell of the row of the second table.
    Twin(usize),
    /// The widget the row holds in its second cell.
    Inner(usize),
    /// A widget of the table that is none of those: the view's own stop.
    View,
    /// Nothing, or a button beside the table.
    Other,
}

/// One row of the case matrix of review BA: a table, the passes scripted on it, and what they
/// leave.
struct Case {
    what: &'static str,
    setup: Setup,
    steps: &'static [Step],
    /// The rows selected at the end: the table's where it keeps them, else the application's.
    chosen: &'static [usize],
    /// The rows whose response reported a click (`Response::clicked`), in the order of the
    /// passes.
    clicks: &'static [usize],
    /// The current item at the end.
    current: Option<(usize, usize)>,
    /// The rows drawn pressed in the case's [`Step::Look`] pass.
    look: &'static [usize],
    /// The row a left double click was told on (`Look::double_clicked`).
    double: Option<usize>,
    more: More,
}

/// The case matrix of review BA, kde-breeze under Qt's model, each case's what as the review
/// names it; "not measured" where the review says NM.
const CASES: &[Case] = &[
    // K446 (M): the press on a selected row among several leaves it to its release
    Case {
        what: "nothing between, the release on the row (K446)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[5],
        clicks: &[5],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "a tap in one pass (K446)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true), left(Spot::Row(5), false)]),
            Step::Look,
        ],
        chosen: &[5],
        clicks: &[5],
        current: Some((5, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    // K474 (M): kde-breeze's long press clicks, so egui's click comes too
    Case {
        what: "held a second (K474)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Rest,
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[5],
        clicks: &[5],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "moved on the row past the click distance (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::In(&[Ev::Move(Spot::Far(5))]),
            Step::Look,
            Step::In(&[left(Spot::Far(5), false)]),
        ],
        chosen: &[5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "the release over another row (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::In(&[Ev::Move(Spot::Row(7))]),
            Step::Look,
            Step::In(&[left(Spot::Row(7), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "the release on the row below, within the click distance (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Low(5), true)]),
            Step::Look,
            Step::In(&[left(Spot::Below(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "the release off the table, within the click distance (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Edge(5), true)]),
            Step::Look,
            Step::In(&[left(Spot::Off(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 2)),
        look: &[5],
        double: None,
        more: NO,
    },
    // review N, should 2: a press on a row not selected chooses it, and its release off every
    // row is its click
    Case {
        what: "a row not selected, the release off the table (K300; not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Edge(7), true)]),
            Step::Look,
            Step::In(&[left(Spot::Off(7), false)]),
        ],
        chosen: &[7],
        clicks: &[7],
        current: Some((7, 2)),
        look: &[7],
        double: None,
        more: NO,
    },
    Case {
        what: "a row not selected, the release on the row below (K300; not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Low(7), true)]),
            Step::Look,
            Step::In(&[left(Spot::Below(7), false)]),
        ],
        chosen: &[7],
        clicks: &[],
        current: Some((7, 0)),
        look: &[7],
        double: None,
        more: NO,
    },
    Case {
        what: "the release on the row, then a move off it, in one pass (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false), Ev::Move(Spot::Row(7))]),
        ],
        chosen: &[5],
        clicks: &[5],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "a wheel while it waits (not measured)",
        setup: Setup::Short,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::In(&[Ev::Wheel(20.0)]),
            Step::Idle(10),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "a scroll still moving at the press (not measured)",
        setup: Setup::Short,
        steps: &[
            Step::In(&[Ev::Move(Spot::Row(3)), Ev::Wheel(10.0)]),
            Step::In(&[left(Spot::Row(3), true)]),
            Step::Rest,
            Step::Look,
            Step::In(&[left(Spot::Same, false)]),
        ],
        chosen: &[3],
        clicks: &[3],
        current: Some((3, 0)),
        look: &[3],
        double: None,
        more: NO,
    },
    // K503 (M) scrolls the row shown in part whole at the wait's end
    Case {
        what: "the table's reveal of a row shown in part past the wait (not measured)",
        setup: Setup::Short,
        steps: &[
            Step::Scrolled(-200.0),
            Step::In(&[left(Spot::Part(5), true)]),
            Step::Rest,
            Step::Look,
            Step::In(&[left(Spot::Same, false)]),
        ],
        chosen: &[5],
        clicks: &[5],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    // review BA, minor 1: the table asks for its scroll in the first pass at or past the wait's
    // end 0.5 s after the press (K503: kde-breeze's 400 ms and 100), and the body shows it two
    // passes later, where the touch moves; a move of a point, short of egui's drag, that
    // scrolls nothing itself
    Case {
        what: "a touch's move in the pass that shows the table's scroll (not measured)",
        setup: Setup::Short,
        steps: &[
            Step::Scrolled(-200.0),
            Step::At(0.02, &[touch(Spot::Part(5), true)]),
            Step::At(0.12, &[]),
            Step::At(0.22, &[]),
            Step::At(0.32, &[]),
            Step::At(0.42, &[]),
            Step::At(0.53, &[]),
            Step::At(0.55, &[]),
            Step::At(0.57, &[Ev::Move(Spot::Nudged)]),
            Step::At(0.59, &[]),
            Step::At(0.61, &[]),
            Step::Look,
            Step::In(&[touch(Spot::Same, false)]),
        ],
        chosen: &[3, 5],
        clicks: &[5],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    // review BA, "the `kept.revealing` change": a Point wheel under 8 points turned 0.19 s
    // before the pass the wait ends in, no pass between: in that pass egui smooths no wheel,
    // the user does nothing, the body moves and the table asks for its scroll
    Case {
        what: "a wheel shown in the pass of the table's ask (not measured)",
        setup: Setup::Short,
        steps: &[
            Step::Scrolled(-200.0),
            Step::At(0.02, &[left(Spot::Part(5), true)]),
            Step::At(0.12, &[]),
            Step::At(0.22, &[]),
            Step::At(0.34, &[Ev::Wheel(5.0)]),
            Step::At(0.53, &[]),
            Step::Idle(10),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[5],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "a key during the hold (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::KeyDown,
            Step::Idle(3),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[5],
        clicks: &[6, 5],
        current: Some((6, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "a touch held past egui's click duration (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[touch(Spot::Row(5), true)]),
            Step::Rest,
            Step::Look,
            Step::In(&[touch(Spot::Row(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "a touch cancelled, a press on a title dragged to the row (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[touch(Spot::Row(5), true)]),
            Step::In(&[Ev::Cancel]),
            Step::Look,
            Step::Rest,
            Step::In(&[left(Spot::Title, true)]),
            Step::In(&[Ev::Move(Spot::Row(5))]),
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    Case {
        what: "a touch cancelled, a press on a title and the release on the row in one pass \
               (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[touch(Spot::Row(5), true)]),
            Step::In(&[Ev::Cancel]),
            Step::Look,
            Step::In(&[left(Spot::Title, true), left(Spot::Row(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    Case {
        what: "the release, then a press on a title, in one slow frame (K446; one frame not \
               measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::In(&[left(Spot::Row(5), false), left(Spot::Title, true)]),
            Step::Look,
            Step::In(&[left(Spot::Title, false)]),
        ],
        chosen: &[5],
        clicks: &[5],
        current: Some((5, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    // review BA, M1
    Case {
        what: "the release, then a press on a row not selected, in one slow frame (K446, K300; \
               one frame not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::In(&[left(Spot::Row(5), false), left(Spot::Row(7), true)]),
            Step::Look,
            Step::In(&[left(Spot::Row(7), false)]),
        ],
        chosen: &[7],
        clicks: &[5, 7],
        current: Some((7, 0)),
        look: &[7],
        double: None,
        more: NO,
    },
    // the rows are laid from the top, the steps read in their order
    Case {
        what: "the release, then a press on a row above it not selected, in one slow frame \
               (K446, K300; one frame not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::In(&[left(Spot::Row(5), false), left(Spot::Row(2), true)]),
            Step::Look,
            Step::In(&[left(Spot::Row(2), false)]),
        ],
        chosen: &[2],
        clicks: &[5, 2],
        current: Some((2, 0)),
        look: &[2],
        double: None,
        more: NO,
    },
    Case {
        what: "a click on a row not selected, then a press on a row above it, in one slow \
               frame (K300; one frame not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[
                left(Spot::Row(7), true),
                left(Spot::Row(7), false),
                left(Spot::Row(2), true),
            ]),
            Step::Look,
            Step::In(&[left(Spot::Row(2), false)]),
        ],
        chosen: &[2],
        clicks: &[7, 2],
        current: Some((2, 0)),
        look: &[2],
        double: None,
        more: NO,
    },
    Case {
        what: "a click on a row, then a press close by on the row below, in one slow frame \
               (K502, K550; one frame not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Low(5), true)]),
            Step::In(&[left(Spot::Low(5), false), left(Spot::Below(5), true)]),
            Step::Look,
            Step::In(&[left(Spot::Below(5), false)]),
        ],
        chosen: &[6],
        clicks: &[5, 6],
        current: Some((6, 0)),
        look: &[6],
        double: None,
        more: NO,
    },
    Case {
        what: "a fast double click in one slow frame (K446, K552; one frame not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::In(&[left(Spot::Row(5), false), left(Spot::Row(5), true)]),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[5],
        clicks: &[5, 5],
        current: Some((5, 0)),
        look: &[5],
        double: Some(5),
        more: More {
            by_double: Some(&[5]),
            ..NO
        },
    },
    Case {
        what: "a right release, then a left press on a row not selected, in one slow frame \
               (K380, K300; one frame not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[right(Spot::Row(5), true)]),
            Step::In(&[right(Spot::Row(5), false), left(Spot::Row(7), true)]),
            Step::Look,
            Step::In(&[left(Spot::Row(7), false)]),
        ],
        chosen: &[7],
        clicks: &[7],
        current: Some((7, 0)),
        look: &[7],
        double: None,
        more: NO,
    },
    Case {
        what: "another button released in an earlier pass (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true), right(Spot::Row(5), true)]),
            Step::In(&[right(Spot::Row(5), false)]),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    Case {
        what: "a right press on a title during the hold (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::In(&[right(Spot::Title, true)]),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    Case {
        what: "a right press on a title and the left release on the row in one slow frame (not \
               measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Look,
            Step::In(&[right(Spot::Title, true), left(Spot::Row(5), false)]),
            Step::In(&[right(Spot::Title, false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "the pointer gone and back, released on the row in one slow frame (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Look,
            Step::In(&[Ev::Gone, left(Spot::Row(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "the pointer gone during the hold (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::In(&[Ev::Gone]),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    // review BA, minor 4
    Case {
        what: "another button released earlier in the same pass (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[right(Spot::Row(5), true), left(Spot::Row(5), true)]),
            Step::Look,
            Step::In(&[right(Spot::Row(5), false), left(Spot::Row(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    Case {
        what: "a row inserted, the pointer still (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Insert(0),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[4, 6],
        clicks: &[],
        current: Some((6, 0)),
        look: &[6],
        double: None,
        more: NO,
    },
    Case {
        what: "a row inserted, the pointer still, the application selecting (not measured)",
        setup: Setup::App,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Insert(0),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[0],
        clicks: &[],
        current: Some((6, 0)),
        look: &[6],
        double: None,
        more: NO,
    },
    Case {
        what: "rows reordered, the pointer still (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Swap,
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[3, 6],
        clicks: &[],
        current: Some((6, 0)),
        look: &[6],
        double: None,
        more: NO,
    },
    Case {
        what: "rows reordered, the pointer still, the application selecting (not measured)",
        setup: Setup::App,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Swap,
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[0],
        clicks: &[],
        current: Some((6, 0)),
        look: &[6],
        double: None,
        more: NO,
    },
    Case {
        what: "a row removed above, the pointer still (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Remove(0),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[2, 4],
        clicks: &[],
        current: Some((4, 0)),
        look: &[4],
        double: None,
        more: NO,
    },
    Case {
        what: "a row removed above, the pointer still, the application selecting (not measured)",
        setup: Setup::App,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Remove(0),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[0],
        clicks: &[],
        current: Some((4, 0)),
        look: &[4],
        double: None,
        more: NO,
    },
    // review BA, S1
    Case {
        what: "a row inserted, the release on the pressed row's new place (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Low(5), true)]),
            Step::Insert(0),
            Step::Look,
            Step::In(&[left(Spot::Below(5), false)]),
        ],
        chosen: &[6],
        clicks: &[6],
        current: Some((6, 0)),
        look: &[6],
        double: None,
        more: NO,
    },
    Case {
        what: "a row inserted, the release on the pressed row's new place, the application \
               selecting (not measured)",
        setup: Setup::App,
        steps: &[
            Step::In(&[left(Spot::Low(5), true)]),
            Step::Insert(0),
            Step::Look,
            Step::In(&[left(Spot::Below(5), false)]),
        ],
        chosen: &[6],
        clicks: &[6],
        current: Some((6, 0)),
        look: &[6],
        double: None,
        more: NO,
    },
    // K1262 (M) makes the row above current
    Case {
        what: "the pressed row removed (K1262; the hold not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Remove(5),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[3],
        clicks: &[],
        current: Some((4, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    // review BA, minor 2: one row at a time, K277 makes the next row current, which the
    // application selects (`Look::chosen_by_removal`)
    Case {
        what: "the pressed row removed, the application selecting (K277; the hold not \
               measured)",
        setup: Setup::App,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Remove(5),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    // K273 (5) (M) leaves none current
    Case {
        what: "the rows replaced (K273; the hold not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Replace,
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[],
        clicks: &[],
        current: None,
        look: &[],
        double: None,
        more: NO,
    },
    Case {
        what: "the rows replaced, the application selecting (K273; the hold not measured)",
        setup: Setup::App,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Replace,
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[0],
        clicks: &[],
        current: None,
        look: &[],
        double: None,
        more: NO,
    },
    Case {
        what: "a pass without the table (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Hidden(&[left(Spot::Row(5), false), left(Spot::Row(5), true)]),
            Step::Idle(1),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    // K447 (M)
    Case {
        what: "one row at a time, a Ctrl press on the selected row (K447)",
        setup: Setup::One,
        steps: &[
            Step::In(&[ctrl(Spot::Row(3), true)]),
            Step::Look,
            Step::In(&[ctrl(Spot::Row(3), false)]),
        ],
        chosen: &[],
        clicks: &[3],
        current: Some((3, 0)),
        look: &[3],
        double: None,
        more: NO,
    },
    // review BB, M1: egui's hit test gives a press to the widget it lands on, a row that
    // senses no click none, as egui did before the table read the steps
    Case {
        what: "a table whose rows sense hover alone, a press and its release on a row",
        setup: Setup::Hover,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::Look,
            Step::In(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[],
        clicks: &[],
        current: None,
        look: &[],
        double: None,
        more: More {
            focus: Some(Focus::Other),
            ..NO
        },
    },
    Case {
        what: "a click on a text edit in a row's cell",
        setup: Setup::Edit,
        steps: &[
            Step::In(&[left(Spot::Inner(7), true)]),
            Step::Look,
            Step::In(&[left(Spot::Inner(7), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[],
        double: None,
        more: More {
            inner: Some(&[7]),
            focus: Some(Focus::Inner(7)),
            ..NO
        },
    },
    // egui gives a button no focus at its click, and the press elsewhere surrenders the
    // row's (`InputOptions::surrender_focus_on`)
    Case {
        what: "a click on a button in a row's cell",
        setup: Setup::Button,
        steps: &[
            Step::In(&[left(Spot::Inner(7), true)]),
            Step::Look,
            Step::In(&[left(Spot::Inner(7), false)]),
        ],
        chosen: &[3, 5],
        clicks: &[],
        current: Some((5, 0)),
        look: &[],
        double: None,
        more: More {
            inner: Some(&[7]),
            focus: Some(Focus::Other),
            ..NO
        },
    },
    // review BB, M2: the line two rows share is the lower row's (not measured)
    Case {
        what: "a press and its release on the line two rows share (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Line(5), true)]),
            Step::Look,
            Step::In(&[left(Spot::Line(5), false)]),
        ],
        chosen: &[6],
        clicks: &[6],
        current: Some((6, 0)),
        look: &[6],
        double: None,
        more: NO,
    },
    Case {
        what: "a tap in one pass on the line two rows share (not measured)",
        setup: Setup::Kept,
        steps: &[Step::In(&[
            left(Spot::Line(5), true),
            left(Spot::Line(5), false),
        ])],
        chosen: &[6],
        clicks: &[6],
        current: Some((6, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    // review BB, M3: a double click pairs two presses on one item (K502, K550), its rows moved
    // with their items, forgotten where the rows are replaced or the table was not shown
    Case {
        what: "a click, a row inserted above, a press at the same place within the interval \
               (K502, K550; the insert not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true), left(Spot::Row(5), false)]),
            Step::Insert(0),
            Step::In(&[left(Spot::Same, true)]),
            Step::Look,
            Step::In(&[left(Spot::Same, false)]),
        ],
        chosen: &[5],
        clicks: &[5, 5],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: More {
            by_double: Some(&[]),
            ..NO
        },
    },
    Case {
        what: "a click, the rows replaced, a press at the same place within the interval \
               (K502, K550; the replacement not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true), left(Spot::Row(5), false)]),
            Step::Replace,
            Step::In(&[left(Spot::Same, true)]),
            Step::Look,
            Step::In(&[left(Spot::Same, false)]),
        ],
        chosen: &[5],
        clicks: &[5, 5],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: More {
            by_double: Some(&[]),
            ..NO
        },
    },
    Case {
        what: "a click, a pass without the table, a press at the same place within the \
               interval (K502, K550; the pass not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true), left(Spot::Row(5), false)]),
            Step::Hidden(&[]),
            Step::Idle(1),
            Step::In(&[left(Spot::Same, true)]),
            Step::Look,
            Step::In(&[left(Spot::Same, false)]),
        ],
        chosen: &[5],
        clicks: &[5, 5],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: More {
            by_double: Some(&[]),
            ..NO
        },
    },
    // review BB, S1: egui's long touch is a secondary click, which on a row not selected
    // chooses it as a left one (K300; a touch not measured)
    Case {
        what: "a long touch on a row not selected, the application selecting (K300; not \
               measured)",
        setup: Setup::App,
        steps: &[
            Step::In(&[touch(Spot::Row(7), true)]),
            Step::Rest,
            Step::Look,
            Step::In(&[touch(Spot::Same, false)]),
        ],
        chosen: &[7],
        clicks: &[7],
        current: Some((7, 0)),
        look: &[7],
        double: None,
        more: More {
            menus: Some(&[7]),
            ..NO
        },
    },
    // review BB, S2: of several clicks in one pass the row of the last tells it
    Case {
        what: "a right click on a row not selected, then a left click on another, in one \
               slow frame (K300; one frame not measured)",
        setup: Setup::Kept,
        steps: &[Step::In(&[
            right(Spot::Row(6), true),
            right(Spot::Row(6), false),
            left(Spot::Row(7), true),
            left(Spot::Row(7), false),
        ])],
        chosen: &[7],
        clicks: &[7],
        current: Some((7, 0)),
        look: &[],
        double: None,
        more: More {
            menus: Some(&[]),
            ..NO
        },
    },
    Case {
        what: "the same, the application selecting (K300; one frame not measured)",
        setup: Setup::App,
        steps: &[Step::In(&[
            right(Spot::Row(6), true),
            right(Spot::Row(6), false),
            left(Spot::Row(7), true),
            left(Spot::Row(7), false),
        ])],
        chosen: &[7],
        clicks: &[7],
        current: Some((7, 0)),
        look: &[],
        double: None,
        more: More {
            menus: Some(&[]),
            ..NO
        },
    },
    Case {
        what: "a left click, then a right click on another row not selected, in one slow \
               frame, the application selecting (K300; one frame not measured)",
        setup: Setup::App,
        steps: &[Step::In(&[
            left(Spot::Row(7), true),
            left(Spot::Row(7), false),
            right(Spot::Row(6), true),
            right(Spot::Row(6), false),
        ])],
        chosen: &[6],
        clicks: &[6],
        current: Some((6, 0)),
        look: &[],
        double: None,
        // review BC, S-2: the last right click keeps its menu
        more: More {
            menus: Some(&[6]),
            ..NO
        },
    },
    Case {
        what: "a left click on a row, then one on a row above it, in one slow frame, the \
               application selecting (one frame not measured)",
        setup: Setup::App,
        steps: &[Step::In(&[
            left(Spot::Row(7), true),
            left(Spot::Row(7), false),
            left(Spot::Row(5), true),
            left(Spot::Row(5), false),
        ])],
        chosen: &[5],
        clicks: &[5],
        current: Some((5, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    // review BB, minor 1: egui's focus follows the steps' order, not the rows'
    Case {
        what: "a key during the hold, then the release and a tap on a row above in one slow \
               frame (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::KeyDown,
            Step::Idle(3),
            Step::In(&[
                left(Spot::Row(5), false),
                left(Spot::Row(2), true),
                left(Spot::Row(2), false),
            ]),
        ],
        chosen: &[2],
        clicks: &[6, 2],
        current: Some((2, 0)),
        look: &[],
        double: None,
        more: More {
            focus: Some(Focus::Row(2)),
            ..NO
        },
    },
    Case {
        what: "two tables: a tap in the second, then one in the first, in one slow frame (not \
               measured)",
        setup: Setup::Twin,
        steps: &[Step::In(&[
            left(Spot::Twin(3), true),
            left(Spot::Twin(3), false),
            left(Spot::Row(2), true),
            left(Spot::Row(2), false),
        ])],
        chosen: &[2],
        clicks: &[2],
        current: Some((2, 0)),
        look: &[],
        double: None,
        more: More {
            focus: Some(Focus::Row(2)),
            twin: Some(&[3]),
            ..NO
        },
    },
    Case {
        what: "a key during the hold, then the release and a press on a row above in one \
               slow frame (not measured)",
        setup: Setup::Kept,
        steps: &[
            Step::In(&[left(Spot::Row(5), true)]),
            Step::KeyDown,
            Step::Idle(3),
            Step::In(&[left(Spot::Row(5), false), left(Spot::Row(2), true)]),
            Step::Look,
            Step::In(&[left(Spot::Row(2), false)]),
        ],
        chosen: &[2],
        clicks: &[6, 5, 2],
        current: Some((2, 0)),
        look: &[2],
        double: None,
        more: More {
            focus: Some(Focus::Row(2)),
            ..NO
        },
    },
    Case {
        what: "two tables: the release in the second and a press in the first in one slow \
               frame (not measured)",
        setup: Setup::Twin,
        steps: &[
            Step::In(&[left(Spot::Twin(3), true)]),
            Step::In(&[left(Spot::Twin(3), false), left(Spot::Row(2), true)]),
            Step::Look,
            Step::In(&[left(Spot::Row(2), false)]),
        ],
        chosen: &[2],
        clicks: &[2],
        current: Some((2, 0)),
        look: &[2],
        double: None,
        more: More {
            focus: Some(Focus::Row(2)),
            twin: Some(&[3]),
            ..NO
        },
    },
    // review BB, minor 2: each press acts at the cell it went down on
    Case {
        what: "two Ctrl clicks on two columns of a row in one slow frame (K1182, K1264; one \
               frame not measured)",
        setup: Setup::Columns,
        steps: &[Step::In(&[
            ctrl(Spot::Cell(5, 0), true),
            ctrl(Spot::Cell(5, 0), false),
            ctrl(Spot::Cell(5, 2), true),
            ctrl(Spot::Cell(5, 2), false),
        ])],
        chosen: &[0, 2],
        clicks: &[5],
        current: Some((5, 2)),
        look: &[],
        double: None,
        more: NO,
    },
    // review BB, minor 5: a pass egui runs again after its first run asked to discard it
    Case {
        what: "the press and the release each in a pass discarded and run again (K446)",
        setup: Setup::Kept,
        steps: &[
            Step::Discarded(&[left(Spot::Row(5), true)]),
            Step::Look,
            Step::Discarded(&[left(Spot::Row(5), false)]),
        ],
        chosen: &[5],
        clicks: &[5],
        current: Some((5, 0)),
        look: &[5],
        double: None,
        more: NO,
    },
    // review BC, S-1: egui gives the release to the widget pressed, whatever lies under it
    Case {
        what: "a press on a selected row beside a button in its cell, the release on the \
               button (K446; the button not measured)",
        setup: Setup::Button,
        steps: &[
            Step::In(&[left(Spot::BesideInner(5), true)]),
            Step::Look,
            Step::In(&[left(Spot::InnerEdge(5), false)]),
        ],
        chosen: &[5],
        clicks: &[5],
        current: Some((5, 1)),
        look: &[5],
        double: None,
        more: More {
            inner: Some(&[]),
            ..NO
        },
    },
    // review BC, S-2: a click off the body is another widget's
    Case {
        what: "two tables, the application selecting in the first: a click on a row, then one \
               in the second table, in one slow frame (not measured)",
        setup: Setup::AppTwin,
        steps: &[Step::In(&[
            left(Spot::Row(7), true),
            left(Spot::Row(7), false),
            left(Spot::Twin(3), true),
            left(Spot::Twin(3), false),
        ])],
        chosen: &[7],
        clicks: &[7],
        current: Some((7, 0)),
        look: &[],
        double: None,
        more: More {
            focus: Some(Focus::Twin(3)),
            twin: Some(&[3]),
            ..NO
        },
    },
    // review BC, minor 1: the line under the held row is the next row's for a release too
    Case {
        what: "a press just above a row's bottom line, the release on it, nothing waiting \
               (not measured)",
        setup: Setup::App,
        steps: &[
            Step::In(&[left(Spot::Low(7), true)]),
            Step::In(&[left(Spot::Line(7), false)]),
        ],
        chosen: &[0],
        clicks: &[],
        current: Some((7, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    // review BC, minor 2: the held row takes egui's long touch where rows changed during the
    // hold
    Case {
        what: "a touch held on a row not selected, a row inserted above, held long, the \
               application selecting (K300; not measured)",
        setup: Setup::App,
        steps: &[
            Step::In(&[touch(Spot::Row(7), true)]),
            Step::Insert(0),
            Step::Rest,
            Step::Look,
            Step::In(&[touch(Spot::Same, false)]),
        ],
        chosen: &[8],
        clicks: &[8],
        current: Some((8, 0)),
        look: &[8],
        double: None,
        more: More {
            menus: Some(&[8]),
            ..NO
        },
    },
    // review BC, minor 3: rows that sense the hover alone leave every press to egui
    Case {
        what: "a table whose rows sense hover alone, a click on a disabled row (not measured)",
        setup: Setup::Hover,
        steps: &[Step::In(&[
            left(Spot::Row(9), true),
            left(Spot::Row(9), false),
        ])],
        chosen: &[],
        clicks: &[],
        current: None,
        look: &[],
        double: None,
        more: More {
            focus: Some(Focus::Other),
            ..NO
        },
    },
    Case {
        what: "a table whose rows sense hover alone, a click on a title (not measured)",
        setup: Setup::Hover,
        steps: &[Step::In(&[
            left(Spot::Title, true),
            left(Spot::Title, false),
        ])],
        chosen: &[],
        clicks: &[],
        current: None,
        look: &[],
        double: None,
        more: More {
            focus: Some(Focus::Other),
            ..NO
        },
    },
    // review BD, SHOULD-1: a click pressed on the body off every row is another widget's
    Case {
        what: "the application selecting: a click on a row, then one under the rows, in one \
               slow frame (not measured)",
        setup: Setup::App,
        steps: &[Step::In(&[
            left(Spot::Row(7), true),
            left(Spot::Row(7), false),
            left(Spot::Under, true),
            left(Spot::Under, false),
        ])],
        chosen: &[7],
        clicks: &[7],
        current: Some((7, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    Case {
        what: "the application selecting: a click on a row, then one right of the rows, in one \
               slow frame (not measured)",
        setup: Setup::App,
        steps: &[Step::In(&[
            left(Spot::Row(7), true),
            left(Spot::Row(7), false),
            left(Spot::Off(7), true),
            left(Spot::Off(7), false),
        ])],
        chosen: &[7],
        clicks: &[7],
        current: Some((7, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    Case {
        what: "the application selecting: a click on a row, then one on the scroll bar's \
               groove, in one slow frame (not measured)",
        setup: Setup::AppShort,
        steps: &[Step::In(&[
            left(Spot::Row(3), true),
            left(Spot::Row(3), false),
            left(Spot::Groove, true),
            left(Spot::Groove, false),
        ])],
        chosen: &[3],
        clicks: &[3],
        current: Some((3, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    Case {
        what: "the application selecting: a click on a row, then one on a disabled row, in one \
               slow frame (K276 (3); not measured)",
        setup: Setup::AppParts,
        steps: &[Step::In(&[
            left(Spot::Row(7), true),
            left(Spot::Row(7), false),
            left(Spot::Row(9), true),
            left(Spot::Row(9), false),
        ])],
        chosen: &[7],
        clicks: &[7],
        current: Some((7, 0)),
        look: &[],
        double: None,
        more: NO,
    },
    Case {
        what: "the application selecting: a click on a row, then one on a button in another \
               row's cell, in one slow frame (not measured)",
        setup: Setup::AppParts,
        steps: &[Step::In(&[
            left(Spot::Row(7), true),
            left(Spot::Row(7), false),
            left(Spot::Inner(5), true),
            left(Spot::Inner(5), false),
        ])],
        chosen: &[7],
        clicks: &[7],
        current: Some((7, 0)),
        look: &[],
        double: None,
        more: More {
            inner: Some(&[5]),
            ..NO
        },
    },
    // review BD, MINOR-1: a lone right click on the rows keeps its menu beside another click
    Case {
        what: "the application selecting: a click on the button before the table, then a \
               right click on a row not selected, in one slow frame (K300; not measured)",
        setup: Setup::App,
        steps: &[Step::In(&[
            left(Spot::Before, true),
            left(Spot::Before, false),
            right(Spot::Row(6), true),
            right(Spot::Row(6), false),
        ])],
        chosen: &[6],
        clicks: &[6],
        current: Some((6, 0)),
        look: &[],
        double: None,
        more: More {
            menus: Some(&[6]),
            ..NO
        },
    },
    // review BD, MINOR-2: rows that sensed the hover alone, a pass that lays none
    Case {
        what: "a table whose rows sense hover alone, its rows replaced by none, a click on a \
               title (not measured)",
        setup: Setup::Hover,
        steps: &[
            Step::Empty,
            Step::In(&[left(Spot::Title, true), left(Spot::Title, false)]),
        ],
        chosen: &[],
        clicks: &[],
        current: None,
        look: &[],
        double: None,
        more: More {
            focus: Some(Focus::Other),
            ..NO
        },
    },
];

impl Window {
    /// The table `setup` begins a [`Case`] with.
    fn of_setup(setup: Setup) -> Result<Self, Box<dyn std::error::Error>> {
        let mut window = if matches!(setup, Setup::Short | Setup::AppShort) {
            let window = Self::of(16, false);
            window.height.set(166.0);
            window
        } else {
            Self::tall()
        };
        match setup {
            Setup::Kept | Setup::Short => window.three_and_five()?,
            Setup::Edit | Setup::Button | Setup::Twin => {
                window.inner.set(match setup {
                    Setup::Edit => Inner::Edit,
                    Setup::Button => Inner::Button,
                    _ => Inner::Label,
                });
                window.twin.set(setup == Setup::Twin);
                window.settle(idle());
                window.three_and_five()?;
            }
            Setup::Hover | Setup::Columns => {
                if setup == Setup::Hover {
                    window.sense.set(egui::Sense::hover());
                    window.mode.set(Some(tables::Selection::Rows));
                    window.disabled.borrow_mut().push(9);
                } else {
                    window.mode.set(Some(tables::Selection::Columns));
                }
                window.settle(idle());
            }
            Setup::App | Setup::AppTwin | Setup::AppShort | Setup::AppParts => {
                if setup == Setup::AppTwin {
                    window.twin.set(true);
                    window.settle(idle());
                }
                if setup == Setup::AppParts {
                    window.inner.set(Inner::Button);
                    window.disabled.borrow_mut().push(9);
                    window.settle(idle());
                }
                window.click_cell(0, 0, false)?;
                window.rest();
            }
            Setup::One => {
                window.mode.set(Some(tables::Selection::Row));
                window.settle(idle());
                window.click_cell(3, 0, false)?;
                window.rest();
            }
        }
        window.clicks.borrow_mut().clear();
        window.doubled.borrow_mut().clear();
        window.menus.borrow_mut().clear();
        window.by_double.borrow_mut().clear();
        window.inner_clicks.borrow_mut().clear();
        Ok(window)
    }

    /// What holds egui's focus ([`Focus`]).
    fn focus(&self) -> Focus {
        let Some(held) = self.ctx.memory(|m| m.focused()) else {
            return Focus::Other;
        };
        let row_of = |cells: &BTreeMap<usize, Vec<egui::Response>>| {
            cells
                .iter()
                .find(|(_, cells)| cells.iter().any(|cell| cell.id == held))
                .map(|(&row, _)| row)
        };
        if let Some(row) = row_of(&self.cells.borrow()) {
            return Focus::Row(row);
        }
        if let Some(row) = row_of(&self.twin_cells.borrow()) {
            return Focus::Twin(row);
        }
        let inner = self.inner_laid.borrow();
        if let Some((&row, _)) = inner.iter().find(|(_, (_, id))| *id == held) {
            return Focus::Inner(row);
        }
        if self.buttons.borrow().iter().any(|button| button.id == held) {
            Focus::Other
        } else {
            Focus::View
        }
    }

    /// Where `at` lies now, `last` where the case's last press came, `far` past the click
    /// distance.
    fn spot(
        &self,
        at: Spot,
        last: Option<egui::Pos2>,
        far: f32,
    ) -> Result<egui::Pos2, Box<dyn std::error::Error>> {
        let first = |row| self.cell(row, 0);
        Ok(match at {
            Spot::Row(row) => first(row)?.center(),
            Spot::Low(row) => {
                let cell = first(row)?;
                egui::pos2(cell.center().x, cell.bottom() - 1.0)
            }
            Spot::Below(row) => {
                let cell = first(row)?;
                egui::pos2(cell.center().x, cell.bottom() + 1.0)
            }
            Spot::Edge(row) => {
                let cell = self.cell(row, COLUMNS - 1)?;
                egui::pos2(cell.right() - 1.0, cell.center().y)
            }
            Spot::Off(row) => {
                let cell = self.cell(row, COLUMNS - 1)?;
                egui::pos2(cell.right() + 1.0, cell.center().y)
            }
            Spot::Far(row) => first(row)?.center() + egui::vec2(far, 0.0),
            Spot::Part(row) => {
                let cell = first(row)?;
                let view = *self.view.borrow();
                if cell.top() >= view.bottom() - 0.5 || cell.bottom() <= view.bottom() {
                    return Err(format!("row {row} not shown in part").into());
                }
                egui::pos2(cell.center().x, 0.5 * (cell.top() + view.bottom()))
            }
            Spot::Title => {
                let title = self.titles.borrow().first().copied();
                title.ok_or("no title")?.center()
            }
            Spot::Same => last.ok_or("no press before")?,
            Spot::Nudged => last.ok_or("no press before")? - egui::vec2(0.0, 1.0),
            Spot::Line(row) => {
                let cell = first(row)?;
                egui::pos2(cell.center().x, cell.bottom())
            }
            Spot::Cell(row, column) => self.cell(row, column)?.center(),
            Spot::Inner(row) | Spot::BesideInner(row) | Spot::InnerEdge(row) => {
                let laid = self.inner_laid.borrow().get(&row).copied();
                let rect = laid.ok_or(format!("no widget in row {row}"))?.0;
                match at {
                    Spot::BesideInner(_) => egui::pos2(rect.left() - 2.0, rect.center().y),
                    Spot::InnerEdge(_) => egui::pos2(rect.left() + 1.0, rect.center().y),
                    _ => rect.center(),
                }
            }
            Spot::Under => {
                let view = *self.view.borrow();
                let last = self.last_laid().ok_or("no row laid")?;
                let at = egui::pos2(first(0)?.center().x, view.bottom() - 2.0);
                if first(last)?.bottom() >= at.y - 2.0 {
                    return Err("no room under the rows".into());
                }
                at
            }
            Spot::Groove => {
                let view = *self.view.borrow();
                let table = *self.table.borrow();
                if table.right() < view.right() + 4.0 {
                    return Err("no scroll bar beside the body".into());
                }
                egui::pos2(0.5 * (view.right() + table.right()), view.center().y)
            }
            Spot::Before => {
                let buttons = self.buttons.borrow();
                buttons.first().ok_or("no button before")?.rect.center()
            }
            Spot::Twin(row) => {
                let cells = self.twin_cells.borrow();
                let cell = cells.get(&row).and_then(|cells| cells.first());
                cell.ok_or(format!("no row {row} in the second table"))?
                    .rect
                    .center()
            }
        })
    }

    /// The input of one pass holding `events`, the last press's place kept in `last`.
    fn input_of(
        &self,
        events: &[Ev],
        last: &mut Option<egui::Pos2>,
        far: f32,
    ) -> Result<egui::RawInput, Box<dyn std::error::Error>> {
        let mut input = idle();
        for &event in events {
            match event {
                Ev::Button {
                    by,
                    at,
                    down,
                    held,
                    touch,
                } => {
                    let pos = self.spot(at, *last, far)?;
                    if down {
                        *last = Some(pos);
                    }
                    input
                        .events
                        .extend(pointer_by(pos, by, down, held, touch).events);
                }
                Ev::Move(at) => {
                    let pos = self.spot(at, *last, far)?;
                    input.events.push(egui::Event::PointerMoved(pos));
                }
                Ev::Cancel => {
                    input.events.push(egui::Event::Touch {
                        device_id: egui::TouchDeviceId(0),
                        id: egui::TouchId(0),
                        phase: egui::TouchPhase::Cancel,
                        pos: last.ok_or("no touch before")?,
                        force: None,
                    });
                    input.events.push(egui::Event::PointerGone);
                }
                Ev::Gone => input.events.push(egui::Event::PointerGone),
                Ev::Wheel(by) => input.events.push(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -by),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: egui::Modifiers::NONE,
                }),
            }
        }
        Ok(input)
    }

    /// `case` run: its steps, then a pass and three idle ones; the rows selected, the rows
    /// that reported a click, the current item, the rows its look pass drew pressed and the
    /// rows a left double click was told on.
    fn run(&mut self, case: &Case, far: f32) -> Result<Ran, Box<dyn std::error::Error>> {
        let mut start = None;
        let mut last = None;
        let mut look = Vec::new();
        for &step in case.steps {
            match step {
                Step::In(events) => {
                    let input = self.input_of(events, &mut last, far)?;
                    self.pass(input);
                }
                Step::At(after, events) => {
                    let mut input = self.input_of(events, &mut last, far)?;
                    let start = *start.get_or_insert_with(|| self.ctx.input(|i| i.time));
                    input.time = Some(start + after);
                    self.pass(input);
                }
                Step::Hidden(events) => {
                    let input = self.input_of(events, &mut last, far)?;
                    let _ = pass(&self.ctx, input, |_| {});
                }
                Step::Discarded(events) => {
                    let input = self.input_of(events, &mut last, far)?;
                    self.discard.set(true);
                    self.pass(input);
                }
                Step::Idle(count) => {
                    for _ in 0..count {
                        self.pass(idle());
                    }
                }
                Step::Rest => self.rest(),
                Step::Insert(at) => self.change(true, at, 1),
                Step::Remove(at) => self.change(false, at, 1),
                Step::Swap => self.reordered(five_and_six_swapped()),
                Step::Replace => self.replace(12),
                Step::KeyDown => self.pass(pressed(egui::Key::ArrowDown)),
                Step::Scrolled(by) => self.wheel(by),
                Step::Look => {
                    self.pass(idle());
                    look = self.pressed_look.borrow().clone();
                }
                Step::Empty => self.replace(0),
            }
        }
        self.settle(idle());
        let chosen = match self.mode.get() {
            Some(mode) if mode.columns() => self.picked.borrow().1.clone(),
            Some(_) => self.rows_picked(),
            None => self.selected().into_iter().collect(),
        };
        let doubled = self.doubled.borrow();
        let left = doubled
            .iter()
            .filter(|(_, by)| *by == egui::PointerButton::Primary);
        let more = case.more;
        Ok(Ran {
            chosen,
            clicks: self.clicks.borrow().clone(),
            current: self.current_item.get(),
            look,
            double: left.map(|&(row, _)| row).collect(),
            inner: more.inner.map(|_| self.inner_clicks.borrow().clone()),
            focus: more.focus.map(|_| self.focus()),
            by_double: more.by_double.map(|_| self.by_double.borrow().clone()),
            menus: more.menus.map(|_| self.menus.borrow().clone()),
            twin: more.twin.map(|_| self.twin_picked.borrow().clone()),
        })
    }
}

/// What a [`Case`] left ([`Window::run`]), each of [`More`] where the case states it.
#[derive(Debug, PartialEq, Eq)]
struct Ran {
    chosen: Vec<usize>,
    clicks: Vec<usize>,
    current: Option<(usize, usize)>,
    look: Vec<usize>,
    double: Vec<usize>,
    inner: Option<Vec<usize>>,
    focus: Option<Focus>,
    by_double: Option<Vec<usize>>,
    menus: Option<Vec<usize>>,
    twin: Option<Vec<usize>>,
}

/// Review BA: the case matrix of a row's press and release under Qt's model, each case a
/// script of passes and what it leaves ([`CASES`]): the rows selected, the rows that reported a
/// click, the current item, the rows drawn pressed during the hold, and the left double click
/// told. The press, the hold, the release, the tap and the double click are the table's one
/// model of the pass's pointer events, read in their order (`table.rs`, `PointerStep`).
#[test]
fn a_row_s_press_and_release_case_by_case() -> TestResult {
    let r = light(&NtTheme::preset(Preset::KdeBreeze));
    let drag = r.timings.drag_threshold_px.ok_or("a drag distance")?;
    let mut wrong = Vec::new();
    for case in CASES {
        let mut window = Window::of_setup(case.setup)?;
        let own = window.ctx.options(|o| o.input_options.max_click_dist);
        let ran = window.run(case, drag.max(own) + 1.0)?;
        let want = Ran {
            chosen: case.chosen.to_vec(),
            clicks: case.clicks.to_vec(),
            current: case.current,
            look: case.look.to_vec(),
            double: case.double.into_iter().collect(),
            inner: case.more.inner.map(<[usize]>::to_vec),
            focus: case.more.focus,
            by_double: case.more.by_double.map(<[usize]>::to_vec),
            menus: case.more.menus.map(<[usize]>::to_vec),
            twin: case.more.twin.map(<[usize]>::to_vec),
        };
        if ran != want {
            wrong.push(format!("{}:\n  got  {ran:?}\n  want {want:?}", case.what));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}
