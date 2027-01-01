//! The focus a menu takes from what lies behind it and gives back, and when the pointer alone
//! opens a submenu, under the models of GTK, AppKit and WinUI (`menu.interaction`; GN-27, GN-84.7,
//! windows.md E50 to E55, E116, E126).

use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::egui::{Event, Id, Key, Modifiers, PointerButton, Pos2};
use native_theme_egui::native_theme::Direction;

use crate::menu::{BarTitle, ContextMenu, Item, SubMenu};
use crate::sidebar::{Sidebar, SidebarItem};

const GTK: &str = "gtk_popover_menu";
const APP_KIT: &str = "ns_menu";
const WIN_UI: &str = "win_ui_menu_flyout";
const MODELS: [&str; 3] = [GTK, APP_KIT, WIN_UI];

/// A place in the window with no widget on it.
const EMPTY: Pos2 = egui::pos2(900.0, 700.0);

/// A widget that may have the focus behind the menus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Behind {
    Field,
    Slider,
    Side,
}

const BEHIND: [Behind; 3] = [Behind::Field, Behind::Slider, Behind::Side];

/// A bar of "File" (a row, a submenu of two and a row), "Help" with no entries and "Edit" (one
/// row); a button whose egui popup menu has two rows; a text field, a slider and a side bar; and a
/// label whose context menu a key asks for.
struct Window {
    ctx: egui::Context,
    t: Cell<f64>,
    titles: RefCell<Vec<egui::Response>>,
    rows: RefCell<Vec<(&'static str, egui::Response)>>,
    ran: RefCell<Vec<&'static str>>,
    button: RefCell<Option<egui::Response>>,
    behind: Cell<[Option<Id>; 3]>,
    label: Cell<egui::Rect>,
    /// A label whose context menu is egui's own, of one row.
    plain: Cell<egui::Rect>,
    /// The point a key asks the label's menu at in the next pass alone.
    asked: Cell<Option<Pos2>>,
    words: RefCell<String>,
    /// The row whose action gives the field the focus.
    asks: Cell<Option<&'static str>>,
    /// The keys whose press is still in the input at the end of a pass, of the last step.
    left: RefCell<Vec<Key>>,
}

/// adwaita with the model `name`, and the waits of the pointer `opens` and `closes`.
fn model(name: &str, (opens, closes): (Option<u32>, Option<u32>)) -> NtTheme {
    let patch = format!("[widgets.menu]\ninteraction = \"{name}\"\n");
    patched_theme(Preset::Adwaita, &patch).with_transform(move |r| {
        r.timings.menu_hover_open_ms = opens;
        r.timings.menu_hover_close_ms = closes;
    })
}

fn release(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

impl Window {
    fn new(name: &str) -> Self {
        Self::of(installed_still(&model(name, (None, None))))
    }

    fn of(ctx: egui::Context) -> Self {
        let window = Self {
            ctx,
            t: Cell::new(0.0),
            titles: RefCell::default(),
            rows: RefCell::default(),
            ran: RefCell::default(),
            button: RefCell::default(),
            behind: Cell::default(),
            label: Cell::new(egui::Rect::NOTHING),
            plain: Cell::new(egui::Rect::NOTHING),
            asked: Cell::default(),
            words: RefCell::default(),
            asks: Cell::default(),
            left: RefCell::default(),
        };
        window.settle(vec![]);
        window
    }

    fn row(&self, ui: &mut egui::Ui, words: &'static str) {
        let row = ui.add(Item::new(words));
        if row.clicked() {
            self.ran.borrow_mut().push(words);
            let field = self.id(Behind::Field);
            if let Some(field) = field.filter(|_| self.asks.get() == Some(words)) {
                ui.memory_mut(|m| m.request_focus(field));
            }
        }
        self.rows.borrow_mut().push((words, row));
    }

    fn step(&self, events: Vec<Event>) -> egui::FullOutput {
        self.t.set(self.t.get() + 0.05);
        let input = egui::RawInput {
            time: Some(self.t.get()),
            events,
            focused: true,
            ..Default::default()
        };
        let asked = self.asked.take();
        self.left.borrow_mut().clear();
        pass(&self.ctx, input, |ui| {
            self.titles.borrow_mut().clear();
            self.rows.borrow_mut().clear();
            let _ = egui::MenuBar::new().ui(ui, |ui| {
                let (file, _) = BarTitle::new("File").show(ui, |ui| {
                    self.row(ui, "Open");
                    let (recent, _) = SubMenu::new("Recent").show(ui, |ui| {
                        self.row(ui, "One");
                        self.row(ui, "Two");
                    });
                    self.rows.borrow_mut().push(("Recent", recent));
                    self.row(ui, "Quit");
                });
                let help = BarTitle::new("Help").empty(ui);
                let (edit, _) = BarTitle::new("Edit").show(ui, |ui| self.row(ui, "Cut"));
                self.titles.replace(vec![file, help, edit]);
            });
            let button = ui.button("More");
            let _ = egui::Popup::menu(&button).show(|ui| {
                self.row(ui, "Copy");
                self.row(ui, "Paste");
            });
            *self.button.borrow_mut() = Some(button);
            let mut words = self.words.borrow_mut();
            let field = ui.add(egui::TextEdit::singleline(&mut *words));
            let slider = ui.add(egui::Slider::new(&mut 0.5, 0.0..=1.0));
            ui.set_max_width(200.0);
            let side = Sidebar::new("pages")
                .item(SidebarItem::new("General").selected(true))
                .item(SidebarItem::new("Network"))
                .show(ui);
            let ids = [field.id, slider.id, side.response.id];
            self.behind.set(ids.map(Some));
            let label = ui.add(egui::Label::new("a label").sense(egui::Sense::click()));
            self.label.set(label.rect);
            let _ = ContextMenu::new(&label).by_key(asked).show(|ui| {
                self.row(ui, "Undo");
                self.row(ui, "Redo");
            });
            let plain = ui.add(egui::Label::new("another").sense(egui::Sense::click()));
            self.plain.set(plain.rect);
            let _ = plain.context_menu(|ui| self.row(ui, "Inspect"));
            // in each pass: egui runs a second one, without events, where a popup opens
            let pressed = |event: &Event| match event {
                Event::Key {
                    key, pressed: true, ..
                } => Some(*key),
                _ => None,
            };
            let left: Vec<Key> = ui.input(|i| i.events.iter().filter_map(pressed).collect());
            self.left.borrow_mut().extend(left);
        })
    }

    /// A pass with `events` and the three after it.
    fn settle(&self, events: Vec<Event>) -> egui::FullOutput {
        for events in [events, vec![], vec![]] {
            let _ = self.step(events);
        }
        self.step(vec![])
    }

    /// A press of `key` and its release, each settled.
    fn key(&self, key: Key) -> egui::FullOutput {
        let _ = self.settle(pressed(key).events);
        self.settle(vec![release(key)])
    }

    fn click(&self, at: Pos2, button: PointerButton) {
        let _ = self.settle(vec![Event::PointerMoved(at)]);
        for pressed in [true, false] {
            let _ = self.settle(vec![Event::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
    }

    /// Gives `behind` the focus, and opens the menu of the title `n` by a click.
    fn open_over(&self, behind: Option<Behind>, n: usize) {
        self.focus(behind);
        let at = self.title(n).rect.center();
        self.click(at, PointerButton::Primary);
    }

    fn focus(&self, behind: Option<Behind>) {
        if let Some(id) = behind.and_then(|behind| self.id(behind)) {
            self.ctx.memory_mut(|m| m.request_focus(id));
        }
        let _ = self.settle(vec![]);
    }

    fn id(&self, behind: Behind) -> Option<Id> {
        let [field, slider, side] = self.behind.get();
        match behind {
            Behind::Field => field,
            Behind::Slider => slider,
            Behind::Side => side,
        }
    }

    fn title(&self, n: usize) -> egui::Response {
        self.titles.borrow()[n].clone()
    }

    fn at(&self, words: &str) -> Result<Pos2, String> {
        let rows = self.rows.borrow();
        let row = rows.iter().find(|(own, _)| *own == words);
        row.map(|(_, row)| row.rect.center())
            .ok_or_else(|| format!("{words} does not show"))
    }

    fn shown(&self) -> Vec<&'static str> {
        self.rows.borrow().iter().map(|(words, _)| *words).collect()
    }

    fn focused(&self) -> Option<Id> {
        self.ctx.memory(|m| m.focused())
    }

    /// The row with the focus.
    fn on(&self) -> Option<&'static str> {
        let rows = self.rows.borrow();
        let row = rows.iter().find(|(_, row)| row.has_focus());
        row.map(|(words, _)| *words)
    }

    /// The rows filled in the pass `out`.
    fn lit(&self, out: &egui::FullOutput) -> Vec<&'static str> {
        let rows = self.rows.borrow();
        let filled = |rect: egui::Rect| {
            rects(out)
                .iter()
                .any(|s| s.rect == rect && s.fill != egui::Color32::TRANSPARENT)
        };
        let lit = rows.iter().filter(|(_, row)| filled(row.rect));
        lit.map(|(words, _)| *words).collect()
    }
}

/// However a menu closes, by a row the pointer clicks, a row a key runs, a press outside it or
/// Escape, the widget that had the focus before the click that opened it has it again; under GTK's
/// model the title of the bar the menu is of has it (GN-89.24). egui takes
/// it from the widget at that click, and from the row at each of these: given back at the keys
/// alone, a click on a row and a press outside leave it on nothing.
#[test]
fn a_menu_gives_the_focus_back_however_it_closes() -> TestResult {
    for name in MODELS {
        for behind in BEHIND {
            for close in ["a row", "a key", "outside", "escape"] {
                let window = Window::new(name);
                let case = format!("{name}, {behind:?}, {close}");
                window.open_over(Some(behind), 0);
                assert!(window.shown().contains(&"Quit"), "{case}: open");
                assert_ne!(window.focused(), window.id(behind), "{case}: open");
                let ran = match close {
                    "a row" => {
                        window.click(window.at("Quit")?, PointerButton::Primary);
                        vec!["Quit"]
                    }
                    "a key" => {
                        let _ = window.key(Key::ArrowDown);
                        let _ = window.key(Key::ArrowDown);
                        if name != APP_KIT {
                            // from the row it opened at, past the submenu's
                            assert_eq!(window.on(), Some("Quit"), "{case}");
                        } else {
                            let _ = window.key(Key::ArrowDown);
                        }
                        let _ = window.key(Key::Enter);
                        vec!["Quit"]
                    }
                    "outside" => {
                        window.click(EMPTY, PointerButton::Primary);
                        vec![]
                    }
                    _ => {
                        let _ = window.key(Key::Escape);
                        vec![]
                    }
                };
                assert_eq!(*window.ran.borrow(), ran, "{case}");
                assert_eq!(window.shown(), Vec::<&str>::new(), "{case}: closed");
                let back = if name == GTK {
                    Some(window.title(0).id)
                } else {
                    window.id(behind)
                };
                assert_eq!(window.focused(), back, "{case}");
            }
        }
    }
    Ok(())
}

/// A row whose action gives the focus to a field laid after the menu, as "Find" does, leaves it
/// there, run by a click as by a key. egui takes it from the field again at that click: were the
/// field not noted as the row ran, the slider, and GTK's title, would have it after the click.
#[test]
fn a_rows_action_gives_the_focus_to_a_field() -> TestResult {
    for name in MODELS {
        for by_key in [false, true] {
            let window = Window::new(name);
            let case = format!("{name}, by a key: {by_key}");
            window.asks.set(Some("Cut"));
            window.open_over(Some(Behind::Slider), 2);
            if by_key {
                let _ = window.key(Key::ArrowDown);
                let _ = window.key(Key::Enter);
            } else {
                window.click(window.at("Cut")?, PointerButton::Primary);
            }
            assert_eq!(*window.ran.borrow(), ["Cut"], "{case}");
            assert_eq!(window.shown(), Vec::<&str>::new(), "{case}: closed");
            assert_eq!(window.focused(), window.id(Behind::Field), "{case}");
            // and the next menu's row, which asks for nothing, gives it back as ever
            window.asks.set(None);
            window.open_over(Some(Behind::Slider), 2);
            window.click(window.at("Cut")?, PointerButton::Primary);
            let back = if name == GTK {
                Some(window.title(2).id)
            } else {
                window.id(Behind::Slider)
            };
            assert_eq!(window.focused(), back, "{case}, the next menu");
        }
    }
    Ok(())
}

/// A press outside that gives the focus to another widget leaves it there: the slider behind the
/// menu does not take it back from the field clicked.
#[test]
fn a_press_on_another_widget_keeps_the_focus_it_gives() -> TestResult {
    for name in MODELS {
        let window = Window::new(name);
        window.open_over(Some(Behind::Slider), 0);
        let field = window.id(Behind::Field).ok_or("no field")?;
        let field = window.ctx.read_response(field).ok_or("no field")?;
        // right of the menu, which lies over the field's start
        let at = field.rect.right_center() - egui::vec2(4.0, 0.0);
        window.click(at, PointerButton::Primary);
        assert_eq!(window.shown(), Vec::<&str>::new(), "{name}: closed");
        assert_eq!(window.focused(), Some(field.id), "{name}");
    }
    Ok(())
}

/// A menu a key opens while a list, a side bar or a slider has the focus opens at its first row
/// under GTK's and WinUI's models (GN-27, E53), and a text field alone keeps it: its rows act on
/// the field. Escape gives it back to each. Only a widget that is clicked and not dragged gave it
/// before.
#[test]
fn a_menu_opens_at_its_first_row_over_all_but_a_field() {
    for name in [GTK, WIN_UI] {
        for behind in BEHIND {
            let window = Window::new(name);
            window.focus(Some(behind));
            assert_eq!(window.focused(), window.id(behind), "{name}, {behind:?}");
            window.asked.set(Some(window.label.get().center()));
            let _ = window.settle(vec![]);
            assert_eq!(window.shown(), ["Undo", "Redo"], "{name}, {behind:?}");
            let first = Some("Undo").filter(|_| behind != Behind::Field);
            assert_eq!(window.on(), first, "{name}, {behind:?}");
            let _ = window.key(Key::Escape);
            assert_eq!(window.shown(), Vec::<&str>::new(), "{name}, {behind:?}");
            assert_eq!(window.focused(), window.id(behind), "{name}, {behind:?}");
        }
    }
}

/// A button that opens an egui popup menu has the focus after it, where no widget had it (GN-27:
/// the toggle that opened it), opened by a click and closed by Escape or by a click on a row; an
/// AppKit menu gives it to none, and a context menu, egui's own too, not to what it is of. Only a
/// bar's title was found before; were egui's told by its id alone, its label would have the focus.
#[test]
fn a_menu_gives_the_focus_to_the_button_that_opened_it() -> TestResult {
    for name in MODELS {
        for by_key in [true, false] {
            let window = Window::new(name);
            let button = window.button.borrow().clone().ok_or("no button")?;
            window.click(button.rect.center(), PointerButton::Primary);
            assert_eq!(window.shown(), ["Copy", "Paste"], "{name}");
            if by_key {
                let _ = window.key(Key::Escape);
            } else {
                window.click(window.at("Paste")?, PointerButton::Primary);
            }
            assert_eq!(window.shown(), Vec::<&str>::new(), "{name}");
            let want = Some(button.id).filter(|_| name != APP_KIT);
            assert_eq!(window.focused(), want, "{name}, by a key: {by_key}");
        }
        let window = Window::new(name);
        window.click(window.label.get().center(), PointerButton::Secondary);
        assert_eq!(window.shown(), ["Undo", "Redo"], "{name}");
        window.click(window.at("Redo")?, PointerButton::Primary);
        assert_eq!(window.focused(), None, "{name}: a context menu");

        for by_key in [true, false] {
            let window = Window::new(name);
            window.click(window.plain.get().center(), PointerButton::Secondary);
            assert_eq!(window.shown(), ["Inspect"], "{name}");
            if by_key {
                let _ = window.key(Key::Escape);
            } else {
                window.click(window.at("Inspect")?, PointerButton::Primary);
            }
            assert_eq!(window.shown(), Vec::<&str>::new(), "{name}");
            assert_eq!(window.focused(), None, "{name}: egui's, a key: {by_key}");
        }
    }
    Ok(())
}

/// A press that opened a popup whose button is not laid in the pass of its release is forgotten by
/// the next press. Were it kept, the click on the button of a popup opened since would leave that
/// one open.
#[test]
fn a_press_whose_release_its_button_missed_is_forgotten() -> TestResult {
    let ctx = installed_still(&NtTheme::preset(Preset::Adwaita));
    let shown = |input: egui::RawInput, laid: bool| {
        let mut button = None;
        let _ = pass(&ctx, input, |ui| {
            if !laid {
                return;
            }
            if let Some(last) = ui.ctx().read_response(ui.next_auto_id()) {
                let popup = egui::Popup::default_response_id(&last);
                crate::popups::open_at_press(ui.ctx(), popup, &last);
            }
            let response = ui.button("More");
            let _ = egui::Popup::menu(&response).show(|ui| ui.label("menu"));
            button = Some(response);
        });
        button
    };
    let button = shown(idle(), true).ok_or("no button")?;
    let popup = egui::Popup::default_response_id(&button);
    let at = button.rect.center();
    let _ = shown(moved(at), true);
    let _ = shown(pointer(at, true), true);
    assert!(egui::Popup::is_id_open(&ctx, popup), "the press");
    let _ = shown(pointer(at, false), false);
    egui::Popup::close_id(&ctx, popup);
    let _ = shown(idle(), true);
    assert!(!egui::Popup::is_id_open(&ctx, popup), "closed");
    egui::Popup::open_id(&ctx, popup);
    let _ = shown(idle(), true);
    assert!(egui::Popup::is_id_open(&ctx, popup), "opened otherwise");
    for input in [pointer(at, true), pointer(at, false), idle()] {
        let _ = shown(input, true);
    }
    assert!(!egui::Popup::is_id_open(&ctx, popup), "the click");
    Ok(())
}

/// GN-89.20: GTK's button opens its menu at the release, a press on it closes the open menu, and
/// that press's release opens it no more; the next click opens it again. Under the other models the
/// menu stays until the release. Were the click left to egui, it would open the menu anew.
#[test]
fn a_press_on_gtks_button_closes_its_menu() -> TestResult {
    for name in MODELS {
        let window = Window::new(name);
        let button = window.button.borrow().clone().ok_or("no button")?;
        let at = button.rect.center();
        let _ = window.settle(vec![Event::PointerMoved(at)]);
        let (none, rows): (Vec<&str>, _) = (vec![], vec!["Copy", "Paste"]);
        let pressed = if name == GTK { &none } else { &rows };
        for (down, shown) in [
            (true, &none),
            (false, &rows),
            (true, pressed),
            (false, &none),
            (true, &none),
            (false, &rows),
        ] {
            let _ = window.settle(vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed: down,
                modifiers: Modifiers::NONE,
            }]);
            assert_eq!(window.shown(), *shown, "{name}: down {down}");
        }
    }
    Ok(())
}

/// The pointer resting on a submenu's row opens it after the wait the theme states, and not
/// before, under each model. Where the theme states none GTK's lights the row alone (GN-27,
/// GN-84.7), and a click opens it; AppKit's and WinUI's open at once, as egui's. Were the wait not
/// asked under GTK's, the submenu would open in the first pass.
#[test]
fn the_pointer_opens_a_submenu_as_its_theme_states() -> TestResult {
    for name in MODELS {
        let window = Window::of(installed_still(&model(name, (Some(400), None))));
        window.open_over(None, 0);
        let at = window.at("Recent")?;
        let _ = window.step(vec![Event::PointerMoved(at)]);
        for _ in 0..5 {
            let _ = window.step(vec![]);
        }
        assert!(!window.shown().contains(&"One"), "{name}: after 250 ms");
        for _ in 0..5 {
            let _ = window.step(vec![]);
        }
        assert!(window.shown().contains(&"One"), "{name}: after 500 ms");

        let window = Window::new(name);
        window.open_over(None, 0);
        let _ = window.step(vec![Event::PointerMoved(at)]);
        for _ in 0..40 {
            let _ = window.step(vec![]);
        }
        let out = window.step(vec![]);
        let opened = window.shown().contains(&"One");
        assert_eq!(opened, name != GTK, "{name}: no wait stated, 2 s");
        assert!(window.lit(&out).contains(&"Recent"), "{name}: lit");
        if name == GTK {
            window.click(at, PointerButton::Primary);
            assert!(window.shown().contains(&"One"), "{name}: a click");
        }
    }
    Ok(())
}

/// E126: a WinUI submenu the pointer opens takes the focus to its first row, which no key has lit;
/// Down goes on from there. As the pointer's leaving closes it, at once or after the wait the
/// theme states, the focus is back on the row that opened it, whichever had it before; the row the
/// pointer is on lights and takes none. Without it the focus goes with the submenu's row, and the
/// keys start at the menu's first again.
#[test]
fn a_win_ui_submenu_has_the_focus_while_it_is_open() -> TestResult {
    for closes in [None, Some(300)] {
        let window = Window::of(installed_still(&model(WIN_UI, (None, closes))));
        window.open_over(None, 0);
        assert_eq!(window.on(), Some("Open"), "{closes:?}: as the menu opens");
        let _ = window.step(vec![Event::PointerMoved(window.at("Recent")?)]);
        let out = window.settle(vec![]);
        assert_eq!(window.on(), Some("One"), "{closes:?}: as it opens");
        assert_eq!(window.lit(&out), ["Recent"], "{closes:?}: as it opens");
        let _ = window.key(Key::ArrowDown);
        assert_eq!(window.on(), Some("Two"), "{closes:?}: Down");

        let quit = window.at("Quit")?;
        let _ = window.step(vec![Event::PointerMoved(quit)]);
        for _ in 0..10 {
            let _ = window.step(vec![]);
        }
        let out = window.step(vec![]);
        assert!(!window.shown().contains(&"One"), "{closes:?}: closed");
        assert_eq!(window.on(), Some("Recent"), "{closes:?}: closed");
        assert_eq!(window.lit(&out), ["Quit"], "{closes:?}: closed");
    }
    Ok(())
}

/// E116: a WinUI title with no entries takes the focus by Tab and by Left and Right as every
/// title; Down, Enter, Space and a press open nothing. Left and Right in an open menu close it and
/// leave the focus there, and go on from it to the next title, whose menu stays shut; where the
/// next title has entries its menu opens, and Escape leaves the focus on it, not on the widget
/// that had it before the first menu. Passed over, the title would never have it.
#[test]
fn a_win_ui_title_with_no_entries_takes_the_focus() {
    let window = Window::new(WIN_UI);
    let on = |n: usize| window.focused() == Some(window.title(n).id);
    let _ = window.key(Key::Tab);
    assert!(on(0), "the first title");
    let _ = window.key(Key::ArrowRight);
    assert!(on(1), "Right");
    for key in [Key::ArrowDown, Key::Enter, Key::Space] {
        let _ = window.key(key);
        assert_eq!(window.shown(), Vec::<&str>::new(), "{key:?}");
        assert!(on(1), "{key:?}");
    }
    let _ = window.key(Key::Tab);
    assert!(on(2), "Tab");
    let _ = window.key(Key::ArrowLeft);
    assert!(on(1), "Left");
    window.click(window.title(1).rect.center(), PointerButton::Primary);
    assert_eq!(window.shown(), Vec::<&str>::new(), "a press");

    window.open_over(Some(Behind::Slider), 0);
    let _ = window.key(Key::ArrowRight);
    assert_eq!(window.shown(), Vec::<&str>::new(), "Right in the menu");
    assert!(on(1), "Right in the menu");
    let _ = window.key(Key::ArrowRight);
    assert_eq!(window.shown(), Vec::<&str>::new(), "and on");
    assert!(on(2), "and on");
    let _ = window.key(Key::ArrowDown);
    assert_eq!(window.on(), Some("Cut"), "Down");
    let _ = window.key(Key::ArrowLeft);
    assert!(on(1), "Left in the menu");

    window.open_over(Some(Behind::Slider), 2);
    let _ = window.key(Key::ArrowRight);
    assert_eq!(window.on(), Some("Open"), "round the end, with entries");
    let _ = window.key(Key::Escape);
    assert!(on(0), "Escape");
}

/// From right to left Left and Right go to the title at that side of the bar as it is laid (E55),
/// and the keys of a submenu do not turn round: Right opens it and Left closes it (E52), where
/// QMenu's do (K246). Turned, Right on the submenu's row would open nothing.
#[test]
fn a_win_ui_bar_from_right_to_left() {
    let theme = model(WIN_UI, (None, None));
    let atlas = atlas_of(&theme, |ctx| ctx.with_direction(Direction::Rtl));
    let window = Window::of(installed_atlas(&atlas));
    // the titles as the bar lays them: the one next to the first at its left or at its right
    let left = window.title(1).rect.center().x < window.title(0).rect.center().x;
    let (next, back) = if left {
        (Key::ArrowLeft, Key::ArrowRight)
    } else {
        (Key::ArrowRight, Key::ArrowLeft)
    };
    let on = |n: usize| window.focused() == Some(window.title(n).id);
    let _ = window.key(Key::Tab);
    let _ = window.key(next);
    assert!(on(1), "{next:?}");
    let _ = window.key(back);
    assert!(on(0), "{back:?}");
    let _ = window.key(Key::ArrowDown);
    let _ = window.key(Key::ArrowDown);
    assert_eq!(window.on(), Some("Recent"));
    let _ = window.key(Key::ArrowRight);
    assert_eq!(window.on(), Some("One"), "Right opens the submenu");
    let _ = window.key(Key::ArrowLeft);
    assert_eq!(window.on(), Some("Recent"), "Left closes it");
    assert!(!window.shown().contains(&"One"), "Left closes it");
}

/// The keys a menu uses are out of the pass's input once it is drawn: the Enter that opens it or
/// a submenu, the arrow that moves in it. Left there, a widget laid after the menu and the
/// application act on them too. The menu in an egui popup of the application's uses them as well,
/// which no end of it could take them at.
#[test]
fn a_menu_uses_up_its_keys() -> TestResult {
    for name in MODELS {
        let window = Window::new(name);
        let button = window.button.borrow().clone().ok_or("no button")?;
        for last in [Key::Enter, Key::Space, Key::Escape] {
            window.click(button.rect.center(), PointerButton::Primary);
            for key in [Key::ArrowDown, Key::ArrowUp, Key::ArrowRight, last] {
                assert_eq!(window.shown(), ["Copy", "Paste"], "{name}: {key:?}");
                let _ = window.step(pressed(key).events);
                assert!(window.left.borrow().is_empty(), "{name}: popup, {key:?}");
                let _ = window.settle(vec![release(key)]);
            }
            assert_eq!(window.shown(), Vec::<&str>::new(), "{name}: {last:?}");
        }

        let window = Window::new(name);
        window
            .ctx
            .memory_mut(|m| m.request_focus(window.title(0).id));
        let _ = window.settle(vec![]);
        for key in [Key::Enter, Key::ArrowDown, Key::ArrowDown] {
            let _ = window.step(pressed(key).events);
            assert!(window.left.borrow().is_empty(), "{name}: {key:?}");
            let _ = window.settle(vec![]);
        }
        assert!(window.shown().contains(&"Recent"), "{name}: open");
        let _ = window.step(pressed(Key::ArrowRight).events);
        assert!(window.left.borrow().is_empty(), "{name}: Right");
    }
    Ok(())
}
