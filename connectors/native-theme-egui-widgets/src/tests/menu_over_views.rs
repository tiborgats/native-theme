//! The keys while a menu is open over a table or a side bar that has the focus: the menu's alone,
//! and the view's again once the menu is closed (kde-more.md K643, K1300; GN-27, GN-84.8).

use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::egui::containers::menu::{MenuConfig, SubMenuButton};
use native_theme_egui::egui::{Event, Key, Modifiers};

use super::mnemonics::typed;
use crate::menu::{BarTitle, ContextMenu, Item, SubMenu};
use crate::sidebar::{Sidebar, SidebarItem};
use crate::table::{Column, Selection, Table};

/// How many rows the table has and how many items the side bar.
const ROWS: usize = 6;

/// The menu's rows.
const WORDS: [&str; 3] = ["&Open", "&Copy", "&Paste"];

/// A place in the window with no widget on it.
const EMPTY: egui::Pos2 = egui::pos2(900.0, 700.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    Table,
    SideBar,
}

/// A button, a view, a label whose context menu a key asks for, and a button.
struct Window {
    ctx: egui::Context,
    view: View,
    /// The rows selected, which the table keeps itself and the side bar's application.
    selected: RefCell<Vec<usize>>,
    /// The view's rows, as the last pass laid them.
    rows: RefCell<Vec<egui::Rect>>,
    /// Whether the next pass asks for the menu.
    asks: Cell<bool>,
    /// Whether the window has a menu bar.
    barred: Cell<bool>,
    /// Whether the rows of the bar's menus are egui's own buttons.
    buttons: Cell<bool>,
    /// The bar's first title, in the last pass.
    title: Cell<egui::Rect>,
    /// The widgets beside the view, in the last pass.
    beside: RefCell<Vec<egui::Id>>,
    /// The menu's rows in the last pass.
    menu: RefCell<Vec<(&'static str, egui::Response)>>,
    ran: RefCell<Vec<&'static str>>,
    /// The presses the application found in its passes' input.
    heard: RefCell<Vec<Key>>,
}

impl Window {
    fn new(preset: Preset, view: View) -> Self {
        let window = Self {
            ctx: installed_still(&NtTheme::preset(preset)),
            view,
            selected: RefCell::default(),
            rows: RefCell::default(),
            asks: Cell::new(false),
            barred: Cell::new(false),
            buttons: Cell::new(false),
            title: Cell::new(egui::Rect::NOTHING),
            beside: RefCell::default(),
            menu: RefCell::default(),
            ran: RefCell::default(),
            heard: RefCell::default(),
        };
        window.settle(vec![]);
        window
    }

    fn table(&self, ui: &mut egui::Ui) {
        let table = Table::new(ui).row_count(ROWS).selection(Selection::Rows);
        table.show(|builder, look| {
            let builder = builder.sense(egui::Sense::click());
            look.columns(builder, [Column::exact(120.0)])
                .body(|mut body| {
                    let rows = look.body(&mut body);
                    for i in 0..ROWS {
                        body.row(look.row_height(), |row| {
                            let laid = rows.row(row, false, |row| {
                                look.each_col(row, 1, |row, _| {
                                    row.col(|ui| {
                                        ui.label(format!("Row {i}"));
                                    });
                                });
                            });
                            self.rows.borrow_mut().push(laid.rect);
                        });
                    }
                });
            self.selected.replace(look.selected_rows());
        });
    }

    fn side_bar(&self, ui: &mut egui::Ui) {
        let selected = self.selected.borrow().first().copied();
        let mut side = Sidebar::new("pages");
        for i in 0..ROWS {
            side = side.item(SidebarItem::new(format!("Group {i}")).selected(selected == Some(i)));
        }
        let shown = side.show(ui);
        if let Some(chosen) = shown.chosen {
            self.selected.replace(vec![chosen]);
        }
        let id = ui.make_persistent_id(egui::IdSalt::new("pages"));
        let laid = (0..ROWS).filter_map(|i| ui.ctx().read_response(id.with(i)));
        self.rows.borrow_mut().extend(laid.map(|row| row.rect));
    }

    /// A menu bar of File, with "New" and the submenu "More", and Help; its titles.
    fn bar(&self, ui: &mut egui::Ui) -> Vec<egui::Id> {
        let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal)
            .unwrap_or_default();
        let row = |ui: &mut egui::Ui, words: &'static str| {
            let row = if self.buttons.get() {
                ui.button(words)
            } else {
                ui.add(Item::new(words))
            };
            self.menu.borrow_mut().push((words, row));
        };
        let bar = egui::MenuBar::new().config(MenuConfig::new().style(style));
        let titles = bar.ui(ui, |ui| {
            let (file, _) = BarTitle::new("File").show(ui, |ui| {
                row(ui, "New");
                let (more, _) = if self.buttons.get() {
                    SubMenuButton::new("More").ui(ui, |ui| row(ui, "Recent"))
                } else {
                    SubMenu::new("More").show(ui, |ui| row(ui, "Recent"))
                };
                self.menu.borrow_mut().push(("More", more));
            });
            let (help, _) = BarTitle::new("Help").show(ui, |ui| row(ui, "Handbook"));
            self.title.set(file.rect);
            vec![file.id, help.id]
        });
        titles.inner
    }

    fn step(&self, events: Vec<Event>) {
        let input = egui::RawInput { events, ..idle() };
        let asks = self.asks.take().then_some(egui::pos2(400.0, 300.0));
        let _ = pass(&self.ctx, input, |ui| {
            self.rows.borrow_mut().clear();
            self.menu.borrow_mut().clear();
            ui.input(|i| {
                let keys = i.events.iter().filter_map(|event| match event {
                    Event::Key {
                        key, pressed: true, ..
                    } => Some(*key),
                    _ => None,
                });
                self.heard.borrow_mut().extend(keys);
            });
            ui.set_max_width(200.0);
            let mut beside = if self.barred.get() {
                self.bar(ui)
            } else {
                Vec::new()
            };
            let before = ui.button("before").id;
            match self.view {
                View::Table => self.table(ui),
                View::SideBar => self.side_bar(ui),
            }
            let label = ui.add(egui::Label::new("a label").sense(egui::Sense::click()));
            let _ = ContextMenu::new(&label).by_key(asks).show(|ui| {
                for words in WORDS {
                    let row = ui.add(Item::mnemonic(words));
                    if row.clicked() {
                        self.ran.borrow_mut().push(words);
                    }
                    self.menu.borrow_mut().push((words, row));
                }
            });
            let after = ui.button("after").id;
            beside.extend([before, label.id, after]);
            self.beside.replace(beside);
        });
    }

    /// A pass with `events` and three after it.
    fn settle(&self, events: Vec<Event>) {
        self.step(events);
        for _ in 0..3 {
            self.step(vec![]);
        }
    }

    fn key_with(&self, modifiers: Modifiers, key: Key) {
        let event = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        self.settle(vec![Event::ModifiersChanged(modifiers), event(true)]);
        let none = Event::ModifiersChanged(Modifiers::NONE);
        self.settle(vec![event(false), none]);
    }

    fn key(&self, key: Key) {
        self.key_with(Modifiers::NONE, key);
    }

    /// A letter with its text.
    fn letter(&self, letter: char) {
        self.settle(typed(letter, false, false).1);
    }

    /// A left click on the view's row `row`, the pointer then away.
    fn click(&self, row: usize) -> TestResult {
        let at = self.rows.borrow().get(row).ok_or("no row")?.center();
        for down in [true, false] {
            self.settle(pointer(at, down).events);
        }
        self.settle(vec![Event::PointerMoved(EMPTY), Event::PointerGone]);
        Ok(())
    }

    fn open_menu(&self) {
        self.asks.set(true);
        self.settle(vec![]);
    }

    /// The pointer onto the menu's row `row`.
    fn point_at(&self, row: usize) -> TestResult {
        let at = self.menu.borrow().get(row).ok_or("no row")?.1.rect.center();
        self.settle(vec![Event::PointerMoved(at - egui::vec2(2.0, 0.0))]);
        self.settle(vec![Event::PointerMoved(at)]);
        Ok(())
    }

    fn is_open(&self) -> bool {
        egui::Popup::is_any_open(&self.ctx)
    }

    fn selected(&self) -> Vec<usize> {
        self.selected.borrow().clone()
    }

    /// Whether the view has the focus: a widget that is none beside it and no row of the menu.
    fn in_view(&self) -> bool {
        let focused = self.ctx.memory(|m| m.focused());
        focused.is_some_and(|id| !self.beside.borrow().contains(&id)) && self.on().is_none()
    }

    /// The menu's row with the focus.
    fn on(&self) -> Option<&'static str> {
        let menu = self.menu.borrow();
        let row = menu.iter().find(|(_, row)| row.has_focus());
        row.map(|(words, _)| *words)
    }

    /// The window with row 1 selected, the view focused, and its menu open.
    fn opened(preset: Preset, view: View) -> Result<Self, Box<dyn std::error::Error>> {
        let window = Self::new(preset, view);
        window.click(1)?;
        assert_eq!(window.selected(), [1], "{preset:?}, {view:?}: the click");
        assert!(window.in_view(), "{preset:?}, {view:?}: the click");
        window.open_menu();
        assert!(window.is_open(), "{preset:?}, {view:?}: open");
        Ok(window)
    }
}

/// No key moves, selects or finds anything in the view behind an open menu, and the focus goes to
/// no widget beside the menu; after Escape, with no click between, the view has the focus and
/// Down selects its next row. Were the view to take them, each would change its selection; were
/// its focus not given back, the last Down would do nothing.
#[test]
fn an_open_menu_has_every_key_of_the_view_behind_it() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        for view in [View::Table, View::SideBar] {
            let window = Window::opened(preset, view)?;
            let none = Modifiers::NONE;
            for (modifiers, key) in [
                (Modifiers::CTRL, Key::A),
                (none, Key::PageDown),
                (none, Key::End),
                (none, Key::ArrowDown),
                (none, Key::ArrowUp),
                (none, Key::PageUp),
                (none, Key::Home),
            ] {
                window.key_with(modifiers, key);
                let case = format!("{preset:?}, {view:?}, {key:?}");
                assert!(window.is_open(), "{case}: open");
                assert_eq!(window.selected(), [1], "{case}");
                let kept = window.in_view() || window.on().is_some();
                assert!(kept, "{case}: the focus");
            }
            // a letter no row of the menu marks and a row of the view begins with
            window.letter(if view == View::Table { 'r' } else { 'g' });
            let case = format!("{preset:?}, {view:?}");
            assert!(window.is_open(), "{case}: a letter");
            assert_eq!(window.selected(), [1], "{case}: a letter");
            window.key(Key::Escape);
            assert!(!window.is_open(), "{case}: closed");
            assert_eq!(window.selected(), [1], "{case}: not kept for later");
            assert!(window.in_view(), "{case}: the focus");
            window.key(Key::ArrowDown);
            assert_eq!(window.selected(), [2], "{case}: the view's again");
            assert!(window.ran.borrow().is_empty(), "{case}");
        }
    }
    Ok(())
}

/// The keys act in the menu though the view behind it had the focus as it opened. Under
/// kde-breeze Down goes to the first row, Up to the last, from the row the pointer lights to the
/// one beside it, and Return runs that one; under adwaita, whose menu opens at its first row, Down
/// goes to the second. The view has the focus once a row has run. Without the menu's own reading
/// of them over a view the arrows and Return did nothing in KDE's.
#[test]
fn the_keys_act_in_the_menu_over_a_view() -> TestResult {
    for view in [View::Table, View::SideBar] {
        let kde = Preset::KdeBreeze;
        for (key, row) in [
            (Key::ArrowDown, "&Open"),
            (Key::ArrowUp, "&Paste"),
            (Key::Home, "&Open"),
            (Key::End, "&Paste"),
            (Key::Enter, "&Open"),
        ] {
            let window = Window::opened(kde, view)?;
            window.key(key);
            assert_eq!(window.on(), Some(row), "{view:?}, {key:?}");
            assert!(window.ran.borrow().is_empty(), "{view:?}, {key:?}");
            window.key(Key::Enter);
            assert_eq!(*window.ran.borrow(), [row], "{view:?}, {key:?}");
            assert!(!window.is_open(), "{view:?}, {key:?}: closed");
            assert!(window.in_view(), "{view:?}, {key:?}");
            assert_eq!(window.selected(), [1], "{view:?}, {key:?}");
        }

        for (key, on, ran) in [
            (Key::ArrowDown, Some("&Paste"), None),
            (Key::ArrowUp, Some("&Open"), None),
            (Key::Enter, None, Some("&Copy")),
        ] {
            let window = Window::opened(kde, view)?;
            window.point_at(1)?;
            window.key(key);
            assert_eq!(window.on(), on, "{view:?}, {key:?} from the lit row");
            let first = window.ran.borrow().first().copied();
            assert_eq!(first, ran, "{view:?}, {key:?} from the lit row");
        }

        let window = Window::opened(Preset::Adwaita, view)?;
        window.key(Key::ArrowDown);
        assert_eq!(window.on(), Some("&Copy"), "{view:?}");
        window.key(Key::Enter);
        assert_eq!(*window.ran.borrow(), ["&Copy"], "{view:?}");
        assert!(window.in_view(), "{view:?}");
    }
    Ok(())
}

/// K575: Left and Right go from the open menu of a bar's title to the next title's, its first row
/// in focus, over a view that has kept the focus (`SurrenderFocusOn::Never`), with no row lit and
/// from the plain row the pointer lights; on a submenu's row Right opens that one. Before, neither
/// key left File's menu.
#[test]
fn left_and_right_leave_a_bars_menu_over_a_view() -> TestResult {
    for view in [View::Table, View::SideBar] {
        for (key, lit, to) in [
            (Key::ArrowRight, None, "Handbook"),
            (Key::ArrowLeft, None, "Handbook"),
            (Key::ArrowRight, Some(0), "Handbook"),
            (Key::ArrowLeft, Some(0), "Handbook"),
            (Key::ArrowRight, Some(1), "Recent"),
        ] {
            let case = format!("{view:?}, {key:?}, {lit:?}");
            let window = Window::new(Preset::KdeBreeze, view);
            let never = egui::SurrenderFocusOn::Never;
            (window.ctx).options_mut(|o| o.input_options.surrender_focus_on = never);
            window.barred.set(true);
            window.settle(vec![]);
            window.click(1)?;
            let file = window.title.get().center();
            for down in [true, false] {
                window.settle(pointer(file, down).events);
            }
            if let Some(row) = lit {
                window.point_at(row)?;
            }
            assert!(window.is_open() && window.in_view(), "{case}: open");
            window.key(key);
            let shown = |words| window.menu.borrow().iter().any(|(row, _)| *row == words);
            assert!(shown(to), "{case}: {to}");
            assert_eq!(shown("New"), to == "Recent", "{case}: File's menu");
            if to == "Handbook" {
                assert_eq!(window.on(), Some(to), "{case}");
                window.key(Key::Escape);
                assert!(!window.is_open() && window.in_view(), "{case}: closed");
            }
            assert_eq!(window.selected(), [1], "{case}");
        }
    }
    Ok(())
}

/// K171, K575, K576: in a bar's menu of egui's own buttons over a focused view Left and Right go from
/// the button the keys have reached to the next title's menu, its first button in focus; Right on the
/// button of a submenu goes into it, from a plain button of that on to the next title, and Left
/// closes the submenu alone. Before, neither key left File's menu from a button.
#[test]
fn left_and_right_leave_a_bars_menu_of_buttons() -> TestResult {
    let runs: [(&[Key], &str, bool); 6] = [
        (&[Key::ArrowDown, Key::ArrowRight], "Handbook", false),
        (&[Key::ArrowDown, Key::ArrowLeft], "Handbook", false),
        (&[Key::End, Key::ArrowLeft], "Handbook", false),
        (&[Key::End, Key::ArrowRight], "Recent", true),
        (
            &[Key::End, Key::ArrowRight, Key::ArrowRight],
            "Handbook",
            false,
        ),
        (&[Key::End, Key::ArrowRight, Key::ArrowLeft], "More", true),
    ];
    for view in [View::Table, View::SideBar] {
        for (keys, on, files) in runs {
            let case = format!("{view:?}, {keys:?}");
            let window = Window::new(Preset::KdeBreeze, view);
            let never = egui::SurrenderFocusOn::Never;
            (window.ctx).options_mut(|o| o.input_options.surrender_focus_on = never);
            window.barred.set(true);
            window.buttons.set(true);
            window.settle(vec![]);
            window.click(1)?;
            let file = window.title.get().center();
            for down in [true, false] {
                window.settle(pointer(file, down).events);
            }
            assert!(window.is_open() && window.in_view(), "{case}: open");
            for key in keys {
                window.key(*key);
            }
            assert_eq!(window.on(), Some(on), "{case}");
            let shown = |words| window.menu.borrow().iter().any(|(row, _)| *row == words);
            assert_eq!(shown("New"), files, "{case}: File's menu");
            assert_eq!(window.selected(), [1], "{case}");
        }
    }
    Ok(())
}

/// K1300: no pass between two menus of a bar lets a key through, egui's own buttons in them: Ctrl+S in
/// each of the passes after Left and Right is not heard by the application. Without it the pass that
/// measures the next menu, whose buttons cannot be chosen in it yet, left the keyboard to no menu.
#[test]
fn no_key_passes_between_two_menus_of_a_bar() -> TestResult {
    for side in [Key::ArrowRight, Key::ArrowLeft] {
        let window = Window::new(Preset::KdeBreeze, View::Table);
        let never = egui::SurrenderFocusOn::Never;
        (window.ctx).options_mut(|o| o.input_options.surrender_focus_on = never);
        window.barred.set(true);
        window.buttons.set(true);
        window.settle(vec![]);
        window.click(1)?;
        let file = window.title.get().center();
        for down in [true, false] {
            window.settle(pointer(file, down).events);
        }
        window.key(Key::ArrowDown);
        assert_eq!(window.on(), Some("New"), "{side:?}");
        window.heard.take();
        let press = |key, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        window.step(vec![press(side, Modifiers::NONE)]);
        for _ in 0..4 {
            window.step(vec![press(Key::S, Modifiers::CTRL)]);
        }
        assert_eq!(window.on(), Some("Handbook"), "{side:?}");
        let heard = window.heard.borrow().clone();
        assert!(heard.is_empty(), "{side:?}: {heard:?}");
    }
    Ok(())
}

/// K643: a row's letter runs it in the menu over a focused view, which has the focus after it.
#[test]
fn a_letter_runs_its_row_over_a_view() -> TestResult {
    for view in [View::Table, View::SideBar] {
        let window = Window::opened(Preset::KdeBreeze, view)?;
        window.letter('p');
        assert_eq!(*window.ran.borrow(), ["&Paste"], "{view:?}");
        assert!(!window.is_open(), "{view:?}: closed");
        assert!(window.in_view(), "{view:?}");
        assert_eq!(window.selected(), [1], "{view:?}");
    }
    Ok(())
}
