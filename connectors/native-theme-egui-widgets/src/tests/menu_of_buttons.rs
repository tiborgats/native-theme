//! A menu of egui's own buttons open over a table or a side bar that has the focus, under
//! kde-breeze: its keys are a `QMenu`'s, no other key reaches the view or the application, and the
//! view keeps its focused look (kde-more.md K573, K574, K577, K580, K1058, K1300).

use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::egui::{Event, Key, Modifiers};

use super::mnemonics::typed;
use crate::menu::{ContextMenu, Item};
use crate::sidebar::{Sidebar, SidebarItem};
use crate::table::{Column, Selection, Table};

/// How many rows the table has and how many items the side bar.
const ROWS: usize = 4;

/// The menu's buttons.
const WORDS: [&str; 3] = ["Open", "Copy", "Paste"];

/// A place in the window with no widget on it.
const EMPTY: egui::Pos2 = egui::pos2(900.0, 700.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    Table,
    SideBar,
}

/// What a row is drawn with: the fills on it and the colours of its text.
type Look = (Vec<egui::Color32>, Vec<egui::Color32>);

/// A button, a view, and a label with a menu.
struct Window {
    ctx: egui::Context,
    view: View,
    /// Whether the menu's rows are this crate's own and not egui's buttons.
    own_rows: bool,
    selected: RefCell<Vec<usize>>,
    rows: RefCell<Vec<egui::Rect>>,
    asks: Cell<bool>,
    before: Cell<Option<egui::Id>>,
    menu: RefCell<Vec<(&'static str, egui::Response)>>,
    ran: RefCell<Vec<&'static str>>,
    /// The presses the application found in its passes' input.
    heard: RefCell<Vec<Key>>,
    drawn: RefCell<Vec<egui::epaint::ClippedShape>>,
}

impl Window {
    fn new(view: View, own_rows: bool) -> Self {
        let window = Self {
            ctx: installed_still(&NtTheme::preset(Preset::KdeBreeze)),
            view,
            own_rows,
            selected: RefCell::default(),
            rows: RefCell::default(),
            asks: Cell::new(false),
            before: Cell::new(None),
            menu: RefCell::default(),
            ran: RefCell::default(),
            heard: RefCell::default(),
            drawn: RefCell::default(),
        };
        window.settle(vec![]);
        window
    }

    /// The window with row 1 selected, the view focused, and its menu open.
    fn opened(view: View, own_rows: bool) -> Result<Self, Box<dyn std::error::Error>> {
        let window = Self::new(view, own_rows);
        let at = window.rows.borrow().get(1).ok_or("no row")?.center();
        for down in [true, false] {
            window.settle(pointer(at, down).events);
        }
        window.settle(vec![Event::PointerMoved(EMPTY), Event::PointerGone]);
        assert_eq!(window.selected(), [1], "{view:?}: the click");
        assert!(window.in_view(), "{view:?}: the click");
        window.asks.set(true);
        window.settle(vec![]);
        assert!(window.is_open(), "{view:?}: open");
        Ok(window)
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
            side = side.item(SidebarItem::new(format!("Row {i}")).selected(selected == Some(i)));
        }
        let shown = side.show(ui);
        if let Some(chosen) = shown.chosen {
            self.selected.replace(vec![chosen]);
        }
        let id = ui.make_persistent_id(egui::IdSalt::new("pages"));
        let laid = (0..ROWS).filter_map(|i| ui.ctx().read_response(id.with(i)));
        self.rows.borrow_mut().extend(laid.map(|row| row.rect));
    }

    fn step(&self, events: Vec<Event>) {
        let input = egui::RawInput { events, ..idle() };
        let asks = self.asks.take();
        let out = pass(&self.ctx, input, |ui| {
            self.rows.borrow_mut().clear();
            self.menu.borrow_mut().clear();
            ui.set_max_width(200.0);
            let heard = ui.input(|i| {
                let keys = i.events.iter().filter_map(|event| match event {
                    Event::Key {
                        key, pressed: true, ..
                    } => Some(*key),
                    _ => None,
                });
                keys.collect::<Vec<_>>()
            });
            self.heard.borrow_mut().extend(heard);
            self.before.set(Some(ui.button("before").id));
            match self.view {
                View::Table => self.table(ui),
                View::SideBar => self.side_bar(ui),
            }
            let label = ui.add(egui::Label::new("a label").sense(egui::Sense::click()));
            let rows = |ui: &mut egui::Ui| {
                for words in WORDS {
                    let row = if self.own_rows {
                        ui.add(Item::new(words))
                    } else {
                        ui.button(words)
                    };
                    if row.clicked() {
                        self.ran.borrow_mut().push(words);
                        ui.close();
                    }
                    self.menu.borrow_mut().push((words, row));
                }
            };
            if self.own_rows {
                let at = asks.then_some(egui::pos2(400.0, 300.0));
                let _ = ContextMenu::new(&label).by_key(at).show(rows);
            } else {
                let opens = asks.then_some(egui::SetOpenCommand::Bool(true));
                let _ = egui::Popup::menu(&label).open_memory(opens).show(rows);
            }
        });
        *self.drawn.borrow_mut() = out.shapes;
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

    fn is_open(&self) -> bool {
        egui::Popup::is_any_open(&self.ctx)
    }

    fn selected(&self) -> Vec<usize> {
        self.selected.borrow().clone()
    }

    /// Whether the view has the focus: a widget that is neither the button nor in the menu.
    fn in_view(&self) -> bool {
        let focused = self.ctx.memory(|m| m.focused());
        focused.is_some() && focused != self.before.get() && self.on().is_none()
    }

    /// The menu's row with the focus.
    fn on(&self) -> Option<&'static str> {
        let menu = self.menu.borrow();
        let row = menu.iter().find(|(_, row)| row.has_focus());
        row.map(|(words, _)| *words)
    }

    /// What the view's selected row was drawn with in the last pass.
    fn look(&self) -> Result<Look, String> {
        let row = *self.rows.borrow().get(1).ok_or("no row")?;
        let shapes = flat(&self.drawn.borrow());
        let fills = shapes.iter().filter_map(as_rect).filter(|shape| {
            let on_row = shape.rect.contains(row.center());
            on_row && shape.rect.height() <= row.height() + 1.0 && shape.fill.a() > 0
        });
        let colours = shapes.iter().filter_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.text() == "Row 1" => {
                let sections = text.galley.job.sections.iter();
                let own = sections.map(|section| section.format.color);
                let over = text.override_text_color;
                Some(over.into_iter().chain([text.fallback_color]).chain(own))
            }
            _ => None,
        });
        Ok((fills.map(|s| s.fill).collect(), colours.flatten().collect()))
    }
}

/// K573, K574, K577: Down goes to the first button, on and round the end, Up to the last, Home and
/// End to the ends; Return with none active goes to the first and runs nothing, and runs the active
/// one. The view keeps its selection, and has the focus once the menu is closed. Without the keys
/// read for egui's own buttons the focus stayed on the view, and no button was reached.
#[test]
fn the_keys_act_in_a_menu_of_buttons_over_a_view() -> TestResult {
    let runs: [(&[Key], &str); 9] = [
        (&[Key::ArrowDown], "Open"),
        (&[Key::ArrowDown, Key::ArrowDown], "Copy"),
        (&[Key::ArrowUp, Key::ArrowDown], "Open"),
        (&[Key::ArrowUp], "Paste"),
        (&[Key::ArrowDown, Key::ArrowUp], "Paste"),
        (&[Key::Home], "Open"),
        (&[Key::End], "Paste"),
        (&[Key::End, Key::Home], "Open"),
        (&[Key::Enter], "Open"),
    ];
    for view in [View::Table, View::SideBar] {
        for (keys, on) in runs {
            let case = format!("{view:?}, {keys:?}");
            let window = Window::opened(view, false)?;
            for key in keys {
                window.key(*key);
            }
            assert_eq!(window.on(), Some(on), "{case}");
            assert!(window.ran.borrow().is_empty(), "{case}");
            window.key(Key::Enter);
            assert_eq!(*window.ran.borrow(), [on], "{case}");
            assert!(!window.is_open(), "{case}: closed");
            assert!(window.in_view(), "{case}: the view again");
            assert_eq!(window.selected(), [1], "{case}");
        }
    }
    Ok(())
}

/// K1058: with no button in focus the keys go on from the one under the pointer, and Return runs
/// it. Were the pointer's button not counted, Down would go to the first.
#[test]
fn the_keys_go_on_from_the_button_under_the_pointer() -> TestResult {
    for (key, on, ran) in [
        (Key::ArrowDown, Some("Paste"), None),
        (Key::ArrowUp, Some("Open"), None),
        (Key::Enter, None, Some("Copy")),
    ] {
        let window = Window::opened(View::Table, false)?;
        let at = window.menu.borrow().get(1).ok_or("no row")?.1.rect.center();
        window.settle(vec![Event::PointerMoved(at)]);
        window.key(key);
        assert_eq!(window.on(), on, "{key:?}");
        assert_eq!(window.ran.borrow().first().copied(), ran, "{key:?}");
    }
    Ok(())
}

/// K580, K1300: a letter does nothing in the menu and reaches neither the view, which would find a
/// row by it, nor the application, and neither do Ctrl with a letter and Space, with the focus
/// still on the view and on a button; once the menu is closed the application hears them again.
/// Without the keys taken from the input the application heard each.
#[test]
fn no_other_key_passes_an_open_menu() -> TestResult {
    for (view, own_rows) in [
        (View::Table, false),
        (View::SideBar, false),
        (View::Table, true),
    ] {
        for first in [None, Some(Key::ArrowDown)] {
            let case = format!("{view:?}, {first:?}, its own rows {own_rows}");
            let window = Window::opened(view, own_rows)?;
            if let Some(key) = first {
                window.key(key);
            }
            let on = window.on();
            assert_eq!(on, first.map(|_| "Open"), "{case}");
            window.heard.take();
            for letter in ['r', 'c', 'p'] {
                window.settle(typed(letter, false, false).1);
            }
            for key in [Key::S, Key::A] {
                window.key_with(Modifiers::CTRL, key);
            }
            window.key(Key::Space);
            assert!(window.heard.borrow().is_empty(), "{case}");
            assert!(window.ran.borrow().is_empty(), "{case}");
            assert!(window.is_open(), "{case}: open");
            assert_eq!(window.on(), on, "{case}: the focus");
            assert_eq!(window.selected(), [1], "{case}");
            window.key(Key::Escape);
            assert!(!window.is_open() && window.in_view(), "{case}: closed");
            window.heard.take();
            window.key_with(Modifiers::CTRL, Key::S);
            assert_eq!(*window.heard.borrow(), [Key::S], "{case}: closed");
        }
    }
    Ok(())
}

/// K1300: the view is drawn with the focus while the menu is open and a button of it has egui's,
/// and not once another widget has it. Without it the selected row went to a view's without the
/// focus at the first key.
#[test]
fn the_view_behind_keeps_its_focused_look() -> TestResult {
    for (view, own_rows) in [
        (View::Table, false),
        (View::SideBar, false),
        (View::Table, true),
        (View::SideBar, true),
    ] {
        let case = format!("{view:?}, its own rows {own_rows}");
        let window = Window::opened(view, own_rows)?;
        let focused = window.look()?;
        window.key(Key::ArrowDown);
        assert_eq!(window.on(), Some("Open"), "{case}");
        assert_eq!(window.look()?, focused, "{case}: on a button");
        window.key(Key::Escape);
        assert_eq!(window.look()?, focused, "{case}: closed");
        let before = window.before.get().ok_or("no button")?;
        window.ctx.memory_mut(|m| m.request_focus(before));
        window.settle(vec![]);
        assert_ne!(window.look()?, focused, "{case}: the focus elsewhere");
    }
    Ok(())
}
