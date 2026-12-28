//! Mnemonics, slice 1: the labels [`Item::mnemonic`], [`SubMenu::mnemonic`] and
//! [`BarTitle::mnemonic`] take, the text they show, their line and their keys (kde-more.md K171,
//! K580, K590 to K646).

use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::egui::containers::menu::MenuConfig;
use native_theme_egui::native_theme::fonts::{MnemonicLineHost, QtMnemonicLine};
use native_theme_egui::native_theme::{FontHinting, WidgetState};

use crate::menu::{BarTitle, Item, SubMenu};

/// A key press typing `ch`, with Alt and Shift as told: its key where egui names one and its
/// text, the modifiers held, as egui-winit hands them on.
pub(super) fn typed(ch: char, alt: bool, shift: bool) -> (egui::Modifiers, Vec<egui::Event>) {
    let modifiers = egui::Modifiers {
        alt,
        shift,
        ..egui::Modifiers::NONE
    };
    let mut events = Vec::new();
    if let Some(key) = egui::Key::from_name(&ch.to_uppercase().to_string()) {
        events.push(egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        });
    }
    events.push(egui::Event::Text(ch.to_string()));
    (modifiers, events)
}

/// A key press of `key` with no modifier.
fn key(key: egui::Key) -> (egui::Modifiers, Vec<egui::Event>) {
    let events = vec![egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }];
    (egui::Modifiers::NONE, events)
}

/// What a window of [`Window::new`] did in a pass: the rows each menu showed, by its title, the
/// rows clicked, and the titles' places.
#[derive(Default)]
struct Seen {
    shown: Vec<(&'static str, &'static str, egui::Id)>,
    clicked: Vec<&'static str>,
    titles: Vec<egui::Rect>,
}

/// A window whose menu bar holds the titles `&File` [`&New`, `&Save`, `&Send`, `&Print`
/// (disabled), `&Delete` (disabled), `&Duplicate`, `&Recent` ▸ [`&Alpha`, `&Beta`, `&Bravo`],
/// `&Open`], `&Edit` [`&Undo`] and `&Tools` (disabled) [`&Options`], each label opted in, under a
/// theme; its clock, its passes and what they saw.
struct Window {
    ctx: egui::Context,
    clock: Cell<f64>,
    seen: RefCell<Seen>,
    /// The modifiers held in the next pass.
    modifiers: Cell<egui::Modifiers>,
    /// The modifiers egui was told of last.
    sent: Cell<egui::Modifiers>,
}

impl Window {
    fn new(theme: &NtTheme) -> Self {
        Self::with_ctx(installed(theme))
    }

    fn with_ctx(ctx: egui::Context) -> Self {
        Self {
            ctx,
            clock: Cell::new(0.0),
            seen: RefCell::new(Seen::default()),
            modifiers: Cell::new(egui::Modifiers::NONE),
            sent: Cell::new(egui::Modifiers::NONE),
        }
    }

    /// One pass with `events`, the modifiers held as the last [`Window::step`] left them.
    fn pass(&self, events: Vec<egui::Event>) -> egui::FullOutput {
        self.clock.set(self.clock.get() + 0.25);
        let mut events = events;
        if self.modifiers.get() != self.sent.get() {
            self.sent.set(self.modifiers.get());
            events.insert(0, egui::Event::ModifiersChanged(self.modifiers.get()));
        }
        let input = egui::RawInput {
            time: Some(self.clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        let seen = &self.seen;
        pass(&self.ctx, input, |ui| {
            {
                let mut seen = seen.borrow_mut();
                seen.shown.clear();
                seen.clicked.clear();
            }
            let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal)
                .unwrap_or_default();
            let row = |ui: &mut egui::Ui, title: &'static str, label: &'static str, on: bool| {
                let response = ui.add(Item::mnemonic(label).enabled(on));
                let mut seen = seen.borrow_mut();
                seen.shown.push((title, label, response.id));
                if response.clicked() {
                    seen.clicked.push(label);
                }
            };
            egui::MenuBar::new()
                .config(MenuConfig::new().style(style))
                .ui(ui, |ui| {
                    let file = BarTitle::mnemonic("&File").show(ui, |ui| {
                        for (label, on) in [
                            ("&New", true),
                            ("&Save", true),
                            ("&Send", true),
                            ("&Print", false),
                            ("&Delete", false),
                            ("&Duplicate", true),
                            ("&Bold", true),
                        ] {
                            row(ui, "File", label, on);
                        }
                        let (recent, _) = SubMenu::mnemonic("&Recent").show(ui, |ui| {
                            for label in ["&Alpha", "&Beta", "&Bravo"] {
                                row(ui, "Recent", label, true);
                            }
                        });
                        seen.borrow_mut().shown.push(("File", "&Recent", recent.id));
                        row(ui, "File", "&Open", true);
                    });
                    let edit = BarTitle::mnemonic("&Edit").show(ui, |ui| {
                        row(ui, "Edit", "&Undo", true);
                    });
                    let tools = ui
                        .add_enabled_ui(false, |ui| {
                            BarTitle::mnemonic("&Tools").show(ui, |ui| {
                                row(ui, "Tools", "&Options", true);
                            })
                        })
                        .inner;
                    seen.borrow_mut().titles = vec![file.0.rect, edit.0.rect, tools.0.rect];
                });
            ui.add_space(200.0);
        })
    }

    /// The key press `press` and two quiet passes after it, Alt and Shift released after it.
    fn step(&self, (modifiers, events): (egui::Modifiers, Vec<egui::Event>)) -> egui::FullOutput {
        self.modifiers.set(modifiers);
        let _ = self.pass(events);
        self.modifiers.set(egui::Modifiers::NONE);
        let _ = self.pass(Vec::new());
        self.pass(Vec::new())
    }

    /// A click on the title `at` of the bar.
    fn click_title(&self, at: usize) -> Result<(), String> {
        let rect = *self.seen.borrow().titles.get(at).ok_or("no such title")?;
        let _ = self.pass(button_events(rect.center(), true));
        let _ = self.pass(button_events(rect.center(), false));
        let _ = self.pass(Vec::new());
        let _ = self.pass(Vec::new());
        Ok(())
    }

    /// The titles of the menus shown in the last pass, each once, in order.
    fn menus(&self) -> Vec<&'static str> {
        let mut menus = Vec::new();
        for (title, _, _) in &self.seen.borrow().shown {
            if !menus.contains(title) {
                menus.push(*title);
            }
        }
        menus
    }

    /// The label of the row in focus, where one shown in the last pass is.
    fn focused(&self) -> Option<&'static str> {
        let focus = self.ctx.memory(|m| m.focused())?;
        let seen = self.seen.borrow();
        seen.shown
            .iter()
            .find(|(_, _, id)| *id == focus)
            .map(|(_, label, _)| *label)
    }

    /// The rows clicked in the passes since `since`, which this one saw.
    fn clicked(&self) -> Vec<&'static str> {
        self.seen.borrow().clicked.clone()
    }
}

fn button_events(pos: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

/// The window of [`Window::new`] under Breeze, two quiet passes in.
fn breeze() -> Window {
    let window = Window::new(&kde_hinted());
    let _ = window.pass(Vec::new());
    let _ = window.pass(Vec::new());
    window
}

/// The text of every text shape in a pass.
pub(super) fn texts(out: &egui::FullOutput) -> Vec<String> {
    flat(&out.shapes)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

/// The text shape showing `text` in a pass.
pub(super) fn text_shape(out: &egui::FullOutput, text: &str) -> Option<egui::epaint::TextShape> {
    flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t),
        _ => None,
    })
}

/// The rectangles filled in a pass that lie inside `rect` and are at most two pixels tall: the
/// mnemonics' lines.
pub(super) fn lines_in(out: &egui::FullOutput, rect: egui::Rect) -> Vec<egui::epaint::RectShape> {
    rects(out)
        .into_iter()
        .filter(|s| s.fill != egui::Color32::TRANSPARENT)
        .filter(|s| s.rect.height() <= 2.0 && rect.contains_rect(s.rect))
        .collect()
}

/// K590, K599 (K171): Alt and a title's letter on a closed bar opens its menu with its first
/// entry active, its letter in either case; Alt alone changes nothing but the line; a letter
/// without Alt on a closed bar opens nothing; Alt and a letter no title marks opens nothing.
#[test]
fn alt_and_a_titles_letter_opens_its_menu_with_its_first_entry_active() {
    let window = breeze();
    let _ = window.step((egui::Modifiers::ALT, Vec::new()));
    assert!(window.menus().is_empty(), "Alt alone opens nothing");
    let _ = window.step(typed('f', false, false));
    assert!(window.menus().is_empty(), "f alone opens nothing");
    let _ = window.step(typed('q', true, false));
    assert!(window.menus().is_empty(), "Alt+Q opens nothing");
    let _ = window.step(typed('f', true, false));
    assert_eq!(window.menus(), ["File"]);
    assert_eq!(window.focused(), Some("&New"));
    let _ = window.step(key(egui::Key::Escape));
    assert!(window.menus().is_empty());
    // K645: Alt+Shift and a letter goes on, opening nothing
    let _ = window.step(typed('E', true, true));
    assert!(window.menus().is_empty(), "Alt+Shift+E");
    let _ = window.step(typed('E', true, false));
    assert_eq!(window.menus(), ["Edit"], "Alt+E, its capital");
    assert_eq!(window.focused(), Some("&Undo"));
}

/// K609: Alt and a disabled title's letter opens no menu.
#[test]
fn alt_and_a_disabled_titles_letter_opens_nothing() {
    let window = breeze();
    let _ = window.step(typed('t', true, false));
    assert!(window.menus().is_empty());
}

/// K680, K681: Alt and a disabled title's letter is used up and takes its turn, opening nothing:
/// with a field holding the focus, Alt+T (`&Tools`, disabled, alone with T) and Alt+G leave the
/// field empty; `&Go` (disabled, with entries) before `&Gear` take G in turn, wrapping: Alt+G
/// opens nothing (`&Go`'s turn), Alt+G again `&Gear`'s menu, and after Escape the same again.
#[test]
fn alt_and_a_disabled_titles_letter_is_used_up_and_takes_its_turn() -> TestResult {
    let ctx = installed(&kde_hinted());
    let field = RefCell::new(String::new());
    let shown: RefCell<Vec<&str>> = RefCell::new(Vec::new());
    let focus_field = Cell::new(false);
    let clock = Cell::new(0.0);
    let step = |modifiers: egui::Modifiers, events: Vec<egui::Event>| {
        clock.set(clock.get() + 0.25);
        let mut events = events;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let input = egui::RawInput {
            time: Some(clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        pass(&ctx, input, |ui| {
            shown.borrow_mut().clear();
            let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal)
                .unwrap_or_default();
            let title = |ui: &mut egui::Ui, title: &'static str, entry: &'static str| {
                BarTitle::mnemonic(title).show(ui, |ui| {
                    let _ = ui.add(Item::mnemonic(entry));
                    shown.borrow_mut().push(entry);
                });
            };
            egui::MenuBar::new()
                .config(MenuConfig::new().style(style))
                .ui(ui, |ui| {
                    ui.add_enabled_ui(false, |ui| title(ui, "&Go", "&Back"));
                    title(ui, "&Gear", "&Settings");
                    ui.add_enabled_ui(false, |ui| title(ui, "&Tools", "&Options"));
                });
            let edit = ui.add(egui::TextEdit::singleline(&mut *field.borrow_mut()));
            if focus_field.replace(false) {
                edit.request_focus();
            }
        })
    };
    let quiet = || {
        let _ = step(egui::Modifiers::NONE, Vec::new());
    };
    let press = |ch: char| {
        let (modifiers, events) = typed(ch, true, false);
        let _ = step(modifiers, events);
        quiet();
        quiet();
    };
    quiet();
    quiet();
    focus_field.set(true);
    quiet();
    quiet();
    press('t');
    assert!(shown.borrow().is_empty(), "Alt+T: no menu");
    assert_eq!(field.borrow().as_str(), "", "Alt+T: typed into no field");
    for round in 0..2 {
        press('g');
        assert!(shown.borrow().is_empty(), "round {round}: Alt+G is &Go's");
        assert_eq!(field.borrow().as_str(), "", "round {round}: Alt+G typed");
        press('g');
        assert_eq!(
            *shown.borrow(),
            ["&Settings"],
            "round {round}: &Gear's turn"
        );
        let (modifiers, events) = key(egui::Key::Escape);
        let _ = step(modifiers, events);
        quiet();
        quiet();
        assert!(shown.borrow().is_empty(), "round {round}: Escape");
    }
    Ok(())
}

/// K591, K580, K607: a letter in an open menu triggers the entry it marks and closes the menu,
/// with Alt or not, in a menu a click opened and in one Alt+F opened; a letter no entry marks
/// does nothing; another title's letter with Alt does nothing, the menu staying.
#[test]
fn a_letter_in_an_open_menu_triggers_its_entry_and_closes_the_menu() -> TestResult {
    for (alt, by_click) in [(false, true), (true, true), (false, false)] {
        let what = format!("alt {alt}, by click {by_click}");
        let window = breeze();
        if by_click {
            window.click_title(0)?;
        } else {
            let _ = window.step(typed('f', true, false));
        }
        assert_eq!(window.menus(), ["File"], "{what}");
        let _ = window.step(typed('x', false, false));
        assert_eq!(window.menus(), ["File"], "{what}: x");
        let _ = window.step(typed('e', true, false));
        assert_eq!(window.menus(), ["File"], "{what}: Alt+E");
        window.modifiers.set(egui::Modifiers {
            alt,
            ..egui::Modifiers::NONE
        });
        let (_, events) = typed('o', alt, false);
        let _ = window.pass(events);
        window.modifiers.set(egui::Modifiers::NONE);
        assert_eq!(window.clicked(), ["&Open"], "{what}");
        let _ = window.pass(Vec::new());
        let _ = window.pass(Vec::new());
        assert!(window.menus().is_empty(), "{what}: the menu closed");
    }
    Ok(())
}

/// K606: entries sharing a letter take it in turn, wrapping, nothing triggered, the menu
/// staying; Return then triggers the active one.
#[test]
fn entries_sharing_a_letter_take_it_in_turn() -> TestResult {
    let window = breeze();
    window.click_title(0)?;
    for want in ["&Save", "&Send", "&Save", "&Send"] {
        let _ = window.step(typed('s', false, false));
        assert_eq!(window.focused(), Some(want));
        assert_eq!(window.menus(), ["File"]);
    }
    let _ = window.pass(key(egui::Key::Enter).1);
    assert_eq!(window.clicked(), ["&Send"]);
    Ok(())
}

/// K608: a disabled entry's letter does nothing; a disabled and an enabled entry sharing a
/// letter, the letter triggers the enabled one at once.
#[test]
fn a_disabled_entrys_letter_does_nothing() -> TestResult {
    let window = breeze();
    window.click_title(0)?;
    let _ = window.step(typed('p', false, false));
    assert_eq!(window.menus(), ["File"]);
    assert_eq!(window.focused(), None);
    let _ = window.pass(typed('d', false, false).1);
    assert_eq!(window.clicked(), ["&Duplicate"]);
    Ok(())
}

/// K642: a submenu entry's letter opens its submenu with its first entry active, nothing
/// triggered; inside it a letter triggers its entry and every menu closes, and a parent entry's
/// letter does nothing. (K642's b stepping `&Beta`, `&Bravo` from `&Alpha` active is a case
/// `fonts::mnemonic_in_open_menu` answers `None`, the active entry not sharing the letter.)
#[test]
fn a_submenu_entrys_letter_opens_its_submenu_with_its_first_entry_active() -> TestResult {
    let window = breeze();
    window.click_title(0)?;
    let _ = window.step(typed('r', false, false));
    let _ = window.pass(Vec::new());
    assert_eq!(window.menus(), ["File", "Recent"]);
    assert_eq!(window.focused(), Some("&Alpha"));
    assert!(window.clicked().is_empty());
    let _ = window.step(typed('o', false, false));
    assert_eq!(
        window.menus(),
        ["File", "Recent"],
        "o, a parent entry's letter"
    );
    assert_eq!(window.focused(), Some("&Alpha"), "o");
    let _ = window.pass(typed('a', false, false).1);
    assert_eq!(window.clicked(), ["&Alpha"]);
    let _ = window.pass(Vec::new());
    let _ = window.pass(Vec::new());
    assert!(window.menus().is_empty(), "every menu closed");
    Ok(())
}

/// K645: Shift with a capital letter, and a non-ASCII one, triggers the entry it marks.
#[test]
fn shift_and_a_capital_triggers_its_entry() -> TestResult {
    let window = breeze();
    window.click_title(0)?;
    let _ = window.pass(typed('N', false, true).1);
    assert_eq!(window.clicked(), ["&New"]);
    let ctx = installed(&kde_hinted());
    let clicked = RefCell::new(Vec::new());
    let titles = RefCell::new(None);
    let clock = Cell::new(0.0);
    let step = |modifiers: egui::Modifiers, events: Vec<egui::Event>| {
        clock.set(clock.get() + 0.25);
        let mut events = events;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let input = egui::RawInput {
            time: Some(clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        pass(&ctx, input, |ui| {
            let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal)
                .unwrap_or_default();
            egui::MenuBar::new()
                .config(MenuConfig::new().style(style))
                .ui(ui, |ui| {
                    let (title, _) = BarTitle::mnemonic("&Édition").show(ui, |ui| {
                        for label in ["&Öffnen", "&файл", "&Écrire"] {
                            if ui.add(Item::mnemonic(label)).clicked() {
                                clicked.borrow_mut().push(label);
                            }
                        }
                    });
                    *titles.borrow_mut() = Some(title.rect);
                });
        })
    };
    let _ = step(egui::Modifiers::NONE, Vec::new());
    let _ = step(egui::Modifiers::NONE, Vec::new());
    for (ch, want) in [('Ö', "&Öffnen"), ('Ф', "&файл"), ('É', "&Écrire")] {
        let title = titles.borrow().ok_or("no title")?;
        let _ = step(egui::Modifiers::NONE, button_events(title.center(), true));
        let _ = step(egui::Modifiers::NONE, button_events(title.center(), false));
        let _ = step(egui::Modifiers::NONE, vec![egui::Event::PointerGone]);
        let _ = step(egui::Modifiers::NONE, Vec::new());
        clicked.borrow_mut().clear();
        let (modifiers, events) = typed(ch, false, true);
        let _ = step(modifiers, events);
        assert_eq!(*clicked.borrow(), [want], "Shift+{ch}");
        let _ = step(egui::Modifiers::NONE, Vec::new());
    }
    Ok(())
}

/// K595, K646: under `never` no line shows, Alt held or not, and every key works; K593: under
/// the default mode the line shows only while Alt is held; K594: under `always` it shows at
/// rest.
#[test]
fn the_line_shows_by_the_mode_and_the_keys_work_under_every_mode() -> TestResult {
    for (mode, rest, held) in [
        (None, false, true),
        (Some("never"), false, false),
        (Some("always"), true, true),
    ] {
        let theme = match mode {
            Some(mode) => hinted(patched_theme(
                Preset::KdeBreeze,
                &format!("[typography]\nmnemonic_underline = \"{mode}\"\n"),
            )),
            None => kde_hinted(),
        };
        let window = Window::new(&theme);
        let _ = window.pass(Vec::new());
        let out = window.pass(Vec::new());
        let bar = *window.seen.borrow().titles.first().ok_or("no title")?;
        let bar = bar.expand2(egui::vec2(0.0, 8.0));
        assert_eq!(
            !lines_in(&out, bar).is_empty(),
            rest,
            "{mode:?}: the line at rest"
        );
        window.modifiers.set(egui::Modifiers::ALT);
        let _ = window.pass(Vec::new());
        let out = window.pass(Vec::new());
        window.modifiers.set(egui::Modifiers::NONE);
        assert_eq!(
            !lines_in(&out, bar).is_empty(),
            held,
            "{mode:?}: the line with Alt held"
        );
        let _ = window.pass(Vec::new());
        let _ = window.step(typed('f', true, false));
        assert_eq!(window.menus(), ["File"], "{mode:?}: Alt+F");
        let _ = window.pass(typed('o', false, false).1);
        assert_eq!(window.clicked(), ["&Open"], "{mode:?}: o");
    }
    Ok(())
}

/// Where the theme states no mode: the marks stripped, no line, no key (the mnemonics ruling).
#[test]
fn with_no_mode_stated_a_label_is_stripped_and_takes_no_key() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    assert_eq!(light(&theme).typography.mnemonic_underline, None);
    let window = Window::new(&theme);
    let _ = window.pass(Vec::new());
    window.modifiers.set(egui::Modifiers::ALT);
    let out = window.pass(Vec::new());
    window.modifiers.set(egui::Modifiers::NONE);
    let shown = texts(&out);
    assert!(shown.iter().any(|t| t == "File"), "{shown:?}");
    assert!(!shown.iter().any(|t| t.contains('&')), "{shown:?}");
    let bar = *window.seen.borrow().titles.first().ok_or("no title")?;
    assert!(lines_in(&out, bar.expand2(egui::vec2(0.0, 8.0))).is_empty());
    let _ = window.step(typed('f', true, false));
    assert!(window.menus().is_empty(), "Alt+F opens nothing");
    Ok(())
}

/// With no atlas installed a marked label is egui's own, its marks stripped: the bar's titles
/// and, File's menu open, its entries.
#[test]
fn with_no_atlas_a_marked_label_is_stripped() -> TestResult {
    let window = Window::with_ctx(bare());
    let out = window.pass(Vec::new());
    let shown = texts(&out);
    assert!(shown.iter().any(|t| t == "File"), "{shown:?}");
    assert!(shown.iter().any(|t| t == "Edit"), "{shown:?}");
    // the open menu's entries and its submenu's title too
    window.click_title(0)?;
    assert_eq!(window.menus(), ["File"]);
    let out = window.pass(Vec::new());
    let shown = texts(&out);
    for entry in ["New", "Open", "Recent"] {
        assert!(shown.iter().any(|t| t == entry), "{entry}: {shown:?}");
    }
    Ok(())
}

/// K612, K669, K671: a title's line with Alt held, at scale 1 and 2: the band the core's
/// `qt_mnemonic_line` gives for the face egui draws the title in (egui's Ubuntu-Light here: the
/// repository holds no Noto Sans, whose figures, K612's rows 22 and 23, the core's own tests
/// check), from the integer part of the F's pen to that of its pen and advance (K669),
/// antialiased: painted at its edges' fractions, spread over the rows it cuts (K612), in the
/// title's text colour. It proves the wiring: [`qt_line`] takes the pen and the baseline as the
/// code does, so a rule wrong in both would pass; K612's rows are the core's tests'.
#[test]
fn a_titles_line_is_qts() -> TestResult {
    for ppp in [1.0, 2.0] {
        let window = breeze();
        window.ctx.set_pixels_per_point(ppp);
        let _ = window.pass(Vec::new());
        window.modifiers.set(egui::Modifiers::ALT);
        let _ = window.pass(Vec::new());
        let out = window.pass(Vec::new());
        let title = *window.seen.borrow().titles.first().ok_or("no title")?;
        let lines = lines_in(&out, title.expand2(egui::vec2(0.0, 8.0)));
        let [line] = <[_; 1]>::try_from(lines).map_err(|l| format!("{ppp}: {l:?}"))?;
        let text = text_shape(&out, "File").ok_or("no text")?;
        let qt = qt_line(&window.ctx, &text, MnemonicLineHost::MenuBarTitle)?;
        assert!(qt.antialiased, "{ppp}: K671");
        let band = egui::Rect::from_min_max(
            egui::pos2(qt.left, qt.top),
            egui::pos2(qt.right, qt.top + qt.height),
        );
        assert_eq!(line.rect, band / ppp, "{ppp}: the core's band");
        assert_eq!(line.round_to_pixels, Some(false), "{ppp}");
        // K612: spread over the rows its edges cut, not snapped to them
        assert_ne!(qt.top.fract(), 0.0, "{ppp}: the case this covers");
        let own = text.galley.job.sections.first().map(|s| s.format.color);
        let words = text.override_text_color.unwrap_or_else(|| {
            own.filter(|c| *c != egui::Color32::PLACEHOLDER)
                .unwrap_or(text.fallback_color)
        });
        assert_eq!(line.fill, words, "{ppp}: the text's colour");
    }
    Ok(())
}

/// Qt's band is the theme's `typography.mnemonic_line`, not a mode's alone: adwaita with the
/// line shown (`mnemonic_underline` `always`, by a patch) and no placement stated draws egui's
/// own underline under `&File`'s F, the 1-point line epaint lays under a glyph of an underlined
/// section (`epaint::text::text_layout`, `add_row_hline`: from the glyph's place to its advance,
/// at its face's bottom, its centre on a device pixel's), in the text's colour, and no band;
/// with `qt_band` stated too, the core's band ([`qt_line`]) and no egui line; at scales 1 and 2.
#[test]
fn the_mnemonic_line_is_qts_where_the_theme_states_it() -> TestResult {
    for stated in [false, true] {
        let band = if stated {
            "mnemonic_line = \"qt_band\"\n"
        } else {
            ""
        };
        let theme = hinted(patched_theme(
            Preset::Adwaita,
            &format!("[typography]\nmnemonic_underline = \"always\"\n{band}"),
        ));
        for ppp in [1.0, 2.0] {
            let window = Window::new(&theme);
            window.ctx.set_pixels_per_point(ppp);
            let _ = window.pass(Vec::new());
            let out = window.pass(Vec::new());
            let case = format!("{stated} at {ppp}");
            let text = text_shape(&out, "File").ok_or("no text")?;
            let title = *window
                .seen
                .borrow()
                .titles
                .iter()
                .find(|t| t.contains(text.pos))
                .ok_or("no File title")?;
            let around = title.expand2(egui::vec2(0.0, 8.0));
            let bands = lines_in(&out, around);
            let own_lines: Vec<[egui::Pos2; 2]> = flat(&out.shapes)
                .into_iter()
                .filter_map(|s| match s {
                    egui::Shape::LineSegment { points, .. }
                        if around.contains(points[0]) && points[0].y == points[1].y =>
                    {
                        Some(points)
                    }
                    _ => None,
                })
                .collect();
            if stated {
                let qt = qt_line(&window.ctx, &text, MnemonicLineHost::MenuBarTitle)?;
                let [line] = <[_; 1]>::try_from(bands).map_err(|l| format!("{case}: {l:?}"))?;
                let want = egui::Rect::from_min_max(
                    egui::pos2(qt.left, qt.top),
                    egui::pos2(qt.right, qt.top + qt.height),
                );
                assert_eq!(line.rect, want / ppp, "{case}: the core's band");
                assert!(own_lines.is_empty(), "{case}: {own_lines:?}");
                continue;
            }
            assert!(bands.is_empty(), "{case}: no band, {bands:?}");
            let row = text.galley.rows.first().ok_or("no row")?;
            let glyph = row.row.glyphs.first().ok_or("no glyph")?;
            let corner = (text.pos.to_vec2() * ppp).round() / ppp;
            let mut y = corner.y + row.pos.y + glyph.font_rect().bottom();
            egui::Stroke::new(1.0, egui::Color32::BLACK).round_center_to_pixel(ppp, &mut y);
            let x = corner.x + row.pos.x;
            let want = [
                egui::pos2(x + glyph.pos.x, y),
                egui::pos2(x + glyph.max_x(), y),
            ];
            assert_eq!(own_lines, [want], "{case}: egui's own underline");
        }
    }
    Ok(())
}

/// K640: in a bar laid from right to left `&File`'s line lies under its F, at the title's left
/// end, the F's advance wide, as in a bar laid from left to right: the core's band.
#[test]
fn a_titles_line_from_right_to_left_lies_under_its_letter() -> TestResult {
    let theme = kde_hinted()
        .with_transform(|r| r.context.direction = native_theme_egui::native_theme::Direction::Rtl);
    let window = Window::new(&theme);
    let _ = window.pass(Vec::new());
    window.modifiers.set(egui::Modifiers::ALT);
    let _ = window.pass(Vec::new());
    let out = window.pass(Vec::new());
    let text = text_shape(&out, "File").ok_or("no text")?;
    let qt = qt_line(&window.ctx, &text, MnemonicLineHost::MenuBarTitle)?;
    let title = *window
        .seen
        .borrow()
        .titles
        .iter()
        .find(|t| t.contains(text.pos))
        .ok_or("no File title")?;
    let lines = lines_in(&out, title.expand2(egui::vec2(0.0, 8.0)));
    let [line] = <[_; 1]>::try_from(lines).map_err(|l| format!("{l:?}"))?;
    assert_eq!(line.rect.left(), qt.left, "under the F");
    assert_eq!(line.rect.right(), qt.right);
    let ink = text.galley.rect.translate(text.pos.to_vec2());
    assert!(line.rect.center().x < ink.center().x, "{line:?} {ink:?}");
    Ok(())
}

/// The band the core gives a label `text` of `host` whose first character is marked: the face
/// and size it is drawn in, Qt's baseline the face's ascent below the top of the row the galley
/// is laid at (K672, K673), the pen from the row's start and leading space (K638) to its first
/// advance.
pub(super) fn qt_line(
    ctx: &egui::Context,
    text: &egui::epaint::TextShape,
    host: MnemonicLineHost,
) -> Result<QtMnemonicLine, String> {
    // the tests' kde-breeze as a session that read slight hinting gives it ([`kde_hinted`])
    qt_line_hinted(ctx, text, host, Some(FontHinting::Slight))
}

/// [`qt_line`] under the system's font hinting `hinting` (K783).
fn qt_line_hinted(
    ctx: &egui::Context,
    text: &egui::epaint::TextShape,
    host: MnemonicLineHost,
    hinting: Option<FontHinting>,
) -> Result<QtMnemonicLine, String> {
    let ppp = ctx.pixels_per_point();
    let row = text.galley.rows.first().ok_or("no row")?;
    let glyph = row.row.glyphs.first().ok_or("no glyph")?;
    let section = text.galley.job.sections.first().ok_or("no section")?;
    let font = &section.format.font_id;
    let ascent = ctx
        .fonts(|f| native_theme_egui::fonts::line_ascent(f.definitions(), font, ppp, hinting))
        .ok_or("the core's ascent reaches egui's face")?;
    let base = text.pos.y + row.pos.y + ascent;
    let start = (text.pos.x * ppp).round() / ppp + row.pos.x + section.leading_space;
    ctx.fonts(|f| {
        native_theme_egui::fonts::mnemonic_line(
            f.definitions(),
            font,
            glyph.chr,
            ppp,
            hinting,
            host,
            base,
            start..start + glyph.advance_width,
        )
    })
    .ok_or_else(|| "the core's rule reaches egui's face".to_owned())
}

/// K783: under hinting medium or full at scale 1 a title's line lies under Qt's hinted
/// baseline, the face's ascent and descent each whole; the theme's
/// `typography.rendering.hinting` reaches the band. Slight keeps light's band, as does a hinting
/// not read, which the atlas reports.
#[test]
fn a_titles_line_follows_the_systems_hinting() -> TestResult {
    let band_under = |hinting: Option<FontHinting>| -> Result<_, Box<dyn std::error::Error>> {
        let [light, light_inactive, dark, dark_inactive] = [
            ThemeContext::light(),
            ThemeContext::light().with_window_active(false),
            ThemeContext::dark(),
            ThemeContext::dark().with_window_active(false),
        ]
        .map(|ctx| {
            let mut r = NtTheme::preset(Preset::KdeBreeze).resolve(&ctx);
            r.typography.rendering.hinting = hinting;
            r
        });
        let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive).build()?;
        let unread = atlas.notes().iter().any(|note| {
            matches!(note, native_theme_egui::Note::Unread { path, .. }
                if *path == "typography.rendering.hinting")
        });
        assert_eq!(
            unread,
            hinting.is_none(),
            "{hinting:?}: the hinting not read is reported"
        );
        assert_eq!(
            native_theme_egui::widgets::mnemonic_line_unmapped(&light)
                .iter()
                .map(native_theme_egui::Unmapped::home)
                .collect::<Vec<_>>(),
            if hinting.is_none() {
                vec!["typography.rendering.hinting"]
            } else {
                Vec::new()
            },
            "{hinting:?}: the line's homes"
        );
        if hinting.is_none() {
            let mut no_band = light.clone();
            no_band.typography.mnemonic_line = None;
            assert!(
                native_theme_egui::widgets::mnemonic_line_unmapped(&no_band).is_empty(),
                "no band"
            );
        }
        let window = Window::with_ctx(installed_atlas(&atlas));
        let _ = window.pass(Vec::new());
        let _ = window.pass(Vec::new());
        window.modifiers.set(egui::Modifiers::ALT);
        let _ = window.pass(Vec::new());
        let out = window.pass(Vec::new());
        let title = *window.seen.borrow().titles.first().ok_or("no title")?;
        let lines = lines_in(&out, title.expand2(egui::vec2(0.0, 8.0)));
        let [line] = <[_; 1]>::try_from(lines).map_err(|l| format!("{hinting:?}: {l:?}"))?;
        let text = text_shape(&out, "File").ok_or("no text")?;
        let qt = qt_line_hinted(&window.ctx, &text, MnemonicLineHost::MenuBarTitle, hinting)?;
        let band = egui::Rect::from_min_max(
            egui::pos2(qt.left, qt.top),
            egui::pos2(qt.right, qt.top + qt.height),
        );
        assert_eq!(line.rect, band, "{hinting:?}: the core's hinted band");
        Ok(line.rect)
    };
    // a hinting not read is laid by the light functions (the ruling of 2026-12-27), slight's
    let light = band_under(Some(FontHinting::Slight))?;
    assert_eq!(
        band_under(None)?,
        light,
        "an unread hinting lays light's line"
    );
    let full = band_under(Some(FontHinting::Full))?;
    assert_ne!(
        full, light,
        "the case this covers: the hinted baseline moves the band"
    );
    assert_eq!(band_under(Some(FontHinting::Medium))?, full);
    Ok(())
}

/// K613, K668, K669: an entry's line with Alt held: the core's band for the face egui draws the
/// entry in, painted solid on the device rows and columns whose centre it holds (one row at
/// scale 1, two at scale 2, as K613's; its rel 21 of an entry 29 tall is Noto Sans', which the
/// repository does not hold: the core's tests check it). It proves the wiring, as
/// [`a_titles_line_is_qts`] does.
#[test]
fn an_entrys_line_is_qts() -> TestResult {
    for ppp in [1.0, 2.0] {
        let window = breeze();
        window.ctx.set_pixels_per_point(ppp);
        let _ = window.step(typed('f', true, false));
        window.modifiers.set(egui::Modifiers::ALT);
        let _ = window.pass(Vec::new());
        let out = window.pass(Vec::new());
        let (_, _, open) = *window
            .seen
            .borrow()
            .shown
            .iter()
            .find(|(_, label, _)| *label == "&Open")
            .ok_or("no Open")?;
        let rect = window.ctx.read_response(open).ok_or("no response")?.rect;
        let lines = lines_in(&out, rect);
        let [line] = <[_; 1]>::try_from(lines).map_err(|l| format!("{ppp}: {l:?}"))?;
        assert_eq!(rect.height(), 29.0, "{ppp}");
        assert_eq!(line.rect.height(), 1.0, "{ppp}: one row at 1, two at 2");
        let text = text_shape(&out, "Open").ok_or("no text")?;
        let qt = qt_line(&window.ctx, &text, MnemonicLineHost::MenuEntry)?;
        assert!(!qt.antialiased, "{ppp}: K671");
        let (rows, columns) = (qt.aliased_rows(), qt.aliased_columns());
        let (rows, columns) = rows.zip(columns).ok_or("the rows and columns")?;
        let whole = |v: i64| f32::from(i16::try_from(v).unwrap_or(i16::MAX)) / ppp;
        let solid = egui::Rect::from_min_max(
            egui::pos2(whole(columns.start), whole(rows.start)),
            egui::pos2(whole(columns.end), whole(rows.end)),
        );
        assert_eq!(line.rect, solid, "{ppp}: the core's rows and columns");
    }
    Ok(())
}

/// K637, K638: with the line shown a label is shaped in pieces split at its mark, one section a
/// piece, as wide as the unsplit text; with it hidden one piece. A centred title is drawn left
/// by half what the split adds, in whole device pixels.
#[test]
fn a_shown_line_splits_the_label_and_keeps_its_width() -> TestResult {
    let window = breeze();
    let out = window.pass(Vec::new());
    let rest = text_shape(&out, "File").ok_or("no text")?;
    assert_eq!(rest.galley.job.sections.len(), 1);
    window.modifiers.set(egui::Modifiers::ALT);
    let _ = window.pass(Vec::new());
    let out = window.pass(Vec::new());
    let held = text_shape(&out, "File").ok_or("no text")?;
    assert_eq!(held.galley.job.sections.len(), 2, "F | ile");
    assert_eq!(held.galley.rect.width(), rest.galley.rect.width());
    let (held_span, rest_span) = (glyph_span(&held)?, glyph_span(&rest)?);
    assert!(
        (held_span.0 + held_span.1 - rest_span.0 - rest_span.1).abs() < 1e-3,
        "centred on the drawn width: {held_span:?} at rest {rest_span:?}"
    );
    Ok(())
}

/// K637: the split is Qt's drawing, which `MnemonicLinePlacement::QtBand` states; a theme that
/// states the mode and no such line lays a label whose line shows whole, one piece.
#[test]
fn a_shown_line_under_no_qt_band_keeps_the_label_whole() -> TestResult {
    let window = Window::new(&kde_hinted().with_transform(|r| r.typography.mnemonic_line = None));
    let _ = window.pass(Vec::new());
    let _ = window.pass(Vec::new());
    window.modifiers.set(egui::Modifiers::ALT);
    let _ = window.pass(Vec::new());
    let out = window.pass(Vec::new());
    let held = text_shape(&out, "File").ok_or("no text")?;
    assert_eq!(held.galley.job.sections.len(), 1, "File laid whole");
    Ok(())
}

/// Where a text's glyphs start and end in its galley, the row's place included.
fn glyph_span(text: &egui::epaint::TextShape) -> Result<(f32, f32), String> {
    let row = text.galley.rows.first().ok_or("no row")?;
    let first = row.row.glyphs.first().ok_or("no glyph")?;
    let last = row.row.glyphs.last().ok_or("no glyph")?;
    Ok((
        row.pos.x + first.pos.x,
        row.pos.x + last.pos.x + last.advance_width,
    ))
}

/// K638: a label whose split adds width, as `T&o` and `&AV` (a kerning pair across the mark):
/// a bar's title is centred on the width it is drawn in, its glyphs left by half what the split
/// adds, at their fraction of a pixel; a menu entry keeps its start; both as wide as at rest.
#[test]
fn a_split_title_is_centred_on_its_drawn_width_and_an_entry_keeps_its_start() -> TestResult {
    for ppp in [1.0, 2.0] {
        for label in ["T&o", "&AV", "A&V"] {
            let shown: String = label.chars().filter(|c| *c != '&').collect();
            let ctx = installed(&kde_hinted());
            ctx.set_pixels_per_point(ppp);
            let window = TitleBar::new(ctx, vec![(label, vec![label])]);
            let _ = window.pass(Vec::new());
            let rest = window.pass(Vec::new());
            let _ = window.step(typed('x', false, false));
            window.click_title(0)?;
            let rest_open = window.pass(Vec::new());
            window.modifiers.set(egui::Modifiers::ALT);
            let _ = window.pass(Vec::new());
            let held = window.pass(Vec::new());
            let texts_of = |out: &egui::FullOutput| -> Vec<egui::epaint::TextShape> {
                flat(&out.shapes)
                    .into_iter()
                    .filter_map(|s| match s {
                        egui::Shape::Text(t) if t.galley.text() == shown => Some(t),
                        _ => None,
                    })
                    .collect()
            };
            let what = format!("{label} at {ppp}");
            let [title_rest] = <[_; 1]>::try_from(texts_of(&rest)).map_err(|_| what.clone())?;
            let [_, entry_rest] =
                <[_; 2]>::try_from(texts_of(&rest_open)).map_err(|_| what.clone())?;
            let [title, entry] = <[_; 2]>::try_from(texts_of(&held)).map_err(|_| what.clone())?;
            // egui lays a glyph on a whole device pixel and draws its fraction in its picture,
            // so the move is read from the row's place and its leading space
            let advance = |t: &egui::epaint::TextShape| -> f32 {
                t.galley
                    .rows
                    .iter()
                    .flat_map(|row| row.row.glyphs.iter().map(|g| g.advance_width))
                    .sum()
            };
            let row = title.galley.rows.first().ok_or("no row")?;
            let rest_row = title_rest.galley.rows.first().ok_or("no row")?;
            let lead = title
                .galley
                .job
                .sections
                .first()
                .map_or(0.0, |s| s.leading_space);
            let want = -0.5 * (advance(&title) - advance(&title_rest));
            let moved = row.pos.x - rest_row.pos.x + lead;
            assert!(
                (moved - want).abs() < 1e-3,
                "{what}: the title moved {moved}, want {want}"
            );
            assert!((0.0..1.0 / ppp).contains(&lead), "{what}: lead {lead}");
            assert_eq!(title.galley.rect.width(), title_rest.galley.rect.width());
            let (e0, _) = glyph_span(&entry_rest)?;
            let (f0, _) = glyph_span(&entry)?;
            assert!((f0 - e0).abs() < 1e-4, "{what}: the entry's start");
            assert_eq!(entry.galley.rect.width(), entry_rest.galley.rect.width());
        }
    }
    Ok(())
}

/// K670: a menu entry `T&o` or `aL&T`, whose mark ends the label: its line is the core's band
/// under the mark, cut at the entry label's rect where the pieces are drawn wider than the
/// unsplit text (the mark kerns), the rect ending at the label's start plus the unsplit text's
/// advance rounded up to a whole logical pixel, not at egui's 1/32 rounding of it; whole where it
/// is not wider. Whether it is wider is the core's answer in the face the mark is drawn in
/// (`native_theme_egui::fonts::mark_kerns`). In egui's own face at its menu size both kern
/// (measured by this test: `To` drawn 14.690, laid out 14.118; `aLT` drawn 20.267, laid out
/// 18.941): `To`'s band ends inside its rect of 15, `aLT`'s past its rect of 19 at 1, 1.25 and
/// 2, so the cut moves its line's right end, which the test asserts happens at least once.
/// It proves the wiring: the core's tests check Noto Sans' figures (24 + ⌈14.1719⌉ = 39).
#[test]
fn an_entry_whose_mark_ends_it_is_cut_at_its_whole_pixel_rect() -> TestResult {
    let mut cuts = 0_u32;
    for ((label, shown), ppp) in [("T&o", "To"), ("aL&T", "aLT")]
        .into_iter()
        .flat_map(|label| [1.0, 1.25, 2.0].map(|ppp| (label, ppp)))
    {
        let ctx = installed(&kde_hinted());
        ctx.set_pixels_per_point(ppp);
        let window = TitleBar::new(ctx, vec![("&Go", vec![label])]);
        let _ = window.pass(Vec::new());
        let _ = window.pass(Vec::new());
        window.click_title(0)?;
        window.modifiers.set(egui::Modifiers::ALT);
        let _ = window.pass(Vec::new());
        let out = window.pass(Vec::new());
        let (_, _, id) = *window.seen.borrow().shown.first().ok_or("no entry")?;
        let entry = window.ctx.read_response(id).ok_or("no response")?.rect;
        let text = text_shape(&out, shown).ok_or("no text")?;
        let row = text.galley.rows.first().ok_or("no row")?;
        let (o, rest) = row.row.glyphs.split_last().ok_or("no glyph")?;
        let before: f32 = rest.iter().map(|g| g.advance_width).sum();
        let section = text.galley.job.sections.first().ok_or("no section")?;
        let font = &section.format.font_id;
        let grid = |v: f32| (v * 1024.0).round() / 1024.0;
        let whole = window.ctx.fonts_mut(|f| {
            let job = egui::text::LayoutJob::simple_singleline(
                shown.to_owned(),
                font.clone(),
                egui::Color32::WHITE,
            );
            let laid = f.layout_job(job);
            laid.rows
                .iter()
                .flat_map(|r| r.row.glyphs.iter().map(|g| g.advance_width))
                .sum::<f32>()
        });
        let kerns = window.ctx.fonts(|f| {
            native_theme_egui::fonts::mark_kerns(
                f.definitions(),
                font,
                o.chr,
                (before + o.advance_width, whole),
            )
        });
        let (drawn, whole) = (grid(before + o.advance_width), grid(whole));
        let left = (text.pos.x * ppp).round() / ppp;
        let start = left + text.galley.rect.left();
        let pen = left + row.pos.x + section.leading_space + before;
        let slight = Some(FontHinting::Slight);
        let ascent = window
            .ctx
            .fonts(|f| native_theme_egui::fonts::line_ascent(f.definitions(), font, ppp, slight))
            .ok_or("the core's ascent reaches egui's face")?;
        let base = text.pos.y + row.pos.y + ascent;
        let band = window
            .ctx
            .fonts(|f| {
                native_theme_egui::fonts::mnemonic_line(
                    f.definitions(),
                    font,
                    o.chr,
                    ppp,
                    slight,
                    MnemonicLineHost::MenuEntry,
                    base,
                    pen..pen + o.advance_width,
                )
            })
            .ok_or("the core's rule reaches egui's face")?;
        let what = format!("{label} at {ppp}: drawn {drawn}, laid out {whole}, kerns {kerns:?}");
        let band = match (
            kerns,
            band.cut_to_label(start * ppp, (start + whole.ceil()) * ppp),
        ) {
            (Some(true), Some(cut)) => {
                if cut.aliased_columns().map(|c| c.end) < band.aliased_columns().map(|c| c.end) {
                    cuts = cuts.saturating_add(1);
                }
                cut
            }
            _ => band,
        };
        let (rows, columns) = band
            .aliased_rows()
            .zip(band.aliased_columns())
            .ok_or(format!("{what}: the rows and columns"))?;
        let at = |v: i64| f32::from(i16::try_from(v).unwrap_or(i16::MAX)) / ppp;
        let want = egui::Rect::from_min_max(
            egui::pos2(at(columns.start), at(rows.start)),
            egui::pos2(at(columns.end), at(rows.end)),
        );
        let lines = lines_in(&out, entry);
        let [line] = <[_; 1]>::try_from(lines).map_err(|l| format!("{what}: {l:?}"))?;
        assert_eq!(line.rect, want, "{what}");
        // the band's last device pixel has its centre inside the rect (`cut_to_label`)
        assert!(
            line.rect.right() - 0.5 / ppp <= start + whole.ceil(),
            "{what}: {line:?} past the label's rect"
        );
    }
    assert!(cuts > 0, "no label's line was cut: the test reaches no cut");
    Ok(())
}

/// A window whose bar holds the titles `titles`, each with its entries (none: a title with no
/// entries, [`BarTitle::empty`]), every label opted in, inside a scope of its own salt, so that a
/// new salt is a new bar, as in a new window of the same application.
struct TitleBar {
    ctx: egui::Context,
    clock: Cell<f64>,
    titles: Vec<(&'static str, Vec<&'static str>)>,
    salt: Cell<u32>,
    seen: RefCell<Seen>,
    modifiers: Cell<egui::Modifiers>,
    sent: Cell<egui::Modifiers>,
    /// The bar not laid at all.
    hidden: Cell<bool>,
    /// The bar laid in a disabled `Ui`, disabled whole.
    disabled: Cell<bool>,
    /// The text of the pass's typing the bar left for the window.
    left: RefCell<Vec<String>>,
}

impl TitleBar {
    fn new(ctx: egui::Context, titles: Vec<(&'static str, Vec<&'static str>)>) -> Self {
        Self {
            ctx,
            clock: Cell::new(0.0),
            titles,
            salt: Cell::new(0),
            seen: RefCell::new(Seen::default()),
            modifiers: Cell::new(egui::Modifiers::NONE),
            sent: Cell::new(egui::Modifiers::NONE),
            hidden: Cell::new(false),
            disabled: Cell::new(false),
            left: RefCell::new(Vec::new()),
        }
    }

    fn pass(&self, events: Vec<egui::Event>) -> egui::FullOutput {
        self.clock.set(self.clock.get() + 0.25);
        let mut events = events;
        if self.modifiers.get() != self.sent.get() {
            self.sent.set(self.modifiers.get());
            events.insert(0, egui::Event::ModifiersChanged(self.modifiers.get()));
        }
        let input = egui::RawInput {
            time: Some(self.clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        let seen = &self.seen;
        pass(&self.ctx, input, |ui| {
            {
                let mut seen = seen.borrow_mut();
                seen.shown.clear();
                seen.clicked.clear();
                seen.titles.clear();
            }
            let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal)
                .unwrap_or_default();
            let (hidden, enabled) = (self.hidden.get(), !self.disabled.get());
            ui.push_id(self.salt.get(), |ui| {
                if hidden {
                    return;
                }
                ui.add_enabled_ui(enabled, |ui| {
                    egui::MenuBar::new()
                        .config(MenuConfig::new().style(style))
                        .ui(ui, |ui| {
                            for (title, entries) in &self.titles {
                                let rect = if entries.is_empty() {
                                    BarTitle::mnemonic(*title).empty(ui).rect
                                } else {
                                    BarTitle::mnemonic(*title)
                                        .show(ui, |ui| {
                                            for label in entries {
                                                let response = ui.add(Item::mnemonic(*label));
                                                let mut seen = seen.borrow_mut();
                                                seen.shown.push((title, label, response.id));
                                                if response.clicked() {
                                                    seen.clicked.push(label);
                                                }
                                            }
                                        })
                                        .0
                                        .rect
                                };
                                seen.borrow_mut().titles.push(rect);
                            }
                        });
                });
            });
            ui.add_space(200.0);
            let typed = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Text(t) => Some(t.clone()),
                        _ => None,
                    })
                    .collect()
            });
            self.left.replace(typed);
        })
    }

    fn step(&self, (modifiers, events): (egui::Modifiers, Vec<egui::Event>)) -> egui::FullOutput {
        self.modifiers.set(modifiers);
        let _ = self.pass(events);
        self.modifiers.set(egui::Modifiers::NONE);
        let _ = self.pass(Vec::new());
        self.pass(Vec::new())
    }

    fn click_title(&self, at: usize) -> Result<(), String> {
        let rect = *self.seen.borrow().titles.get(at).ok_or("no such title")?;
        let _ = self.pass(button_events(rect.center(), true));
        let _ = self.pass(button_events(rect.center(), false));
        let _ = self.pass(vec![egui::Event::PointerGone]);
        let _ = self.pass(Vec::new());
        Ok(())
    }

    /// The titles whose menus showed in the last pass.
    fn menus(&self) -> Vec<&'static str> {
        let mut menus = Vec::new();
        for (title, _, _) in &self.seen.borrow().shown {
            if !menus.contains(title) {
                menus.push(*title);
            }
        }
        menus
    }

    fn focused(&self) -> Option<&'static str> {
        let focus = self.ctx.memory(|m| m.focused())?;
        let seen = self.seen.borrow();
        seen.shown
            .iter()
            .find(|(_, _, id)| *id == focus)
            .map(|(_, label, _)| *label)
    }

    /// Whether the title `at` is drawn in the open look in `out`, its menu shown or not.
    fn lit(&self, out: &egui::FullOutput, at: usize) -> Result<bool, String> {
        let r = light(&kde_hinted());
        let open = native_theme_egui::fill_of(&r.menu_bar.item(WidgetState::OPEN), "open")
            .map_err(|e| format!("{e:?}"))?
            .ok_or("no open fill")?;
        let rect = *self.seen.borrow().titles.get(at).ok_or("no such title")?;
        Ok(rects(out).iter().any(|s| s.rect == rect && s.fill == open))
    }
}

/// K605, K654: titles sharing a letter take it in turn, the turn kept after the menu closes,
/// another letter pressed between, and in a new bar of the same application (a new window, K605:
/// the place survives it); Alt and the letter again with a sharing title's menu open does
/// nothing; an empty title sharing it takes its turn, lit with no menu (K653, K654).
#[test]
fn titles_sharing_a_letter_take_it_in_turn_across_closes_and_windows() -> TestResult {
    let window = TitleBar::new(
        installed(&kde_hinted()),
        vec![
            ("&File", vec!["&New"]),
            ("F&ormat", vec!["&Bold"]),
            ("&Favorites", vec!["&Add"]),
            ("&Help", vec!["&About"]),
            ("&Format", vec!["&Plain"]),
        ],
    );
    let _ = window.pass(Vec::new());
    let _ = window.pass(Vec::new());
    for (at, want) in [
        (0, "&File"),
        (1, "&Favorites"),
        (2, "&Format"),
        (3, "&File"),
        (4, "&Favorites"),
    ] {
        let what = format!("press {at}");
        if at == 2 {
            // another letter between leaves F's place
            let _ = window.step(typed('h', true, false));
            assert_eq!(window.menus(), ["&Help"], "{what}: Alt+H");
            let _ = window.step(key(egui::Key::Escape));
        }
        if at == 3 {
            // a new window of the same application keeps the place
            window.salt.set(1);
            let _ = window.pass(Vec::new());
            let _ = window.pass(Vec::new());
        }
        let _ = window.step(typed('f', true, false));
        assert_eq!(window.menus(), [want], "{what}");
        let _ = window.step(typed('f', true, false));
        assert_eq!(window.menus(), [want], "{what}: Alt+F again, the menu open");
        let _ = window.step(key(egui::Key::Escape));
        assert!(window.menus().is_empty(), "{what}: Escape");
    }
    let window = TitleBar::new(
        installed(&kde_hinted()),
        vec![
            ("&Edit", vec!["&Undo"]),
            ("&Empty", vec![]),
            ("&Help", vec!["&About"]),
        ],
    );
    let _ = window.pass(Vec::new());
    let _ = window.pass(Vec::new());
    // K654: Edit opens; Alt+E again with its menu open does nothing and leaves the turn; after
    // Escape, Empty is lit; then Edit again; Escape; Empty again
    for (at, (want, lit)) in [
        (Some("&Edit"), false),
        (None, true),
        (Some("&Edit"), false),
        (None, true),
    ]
    .into_iter()
    .enumerate()
    {
        let out = window.step(typed('e', true, false));
        assert_eq!(window.menus(), Vec::from_iter(want), "press {at}: Alt+E");
        assert_eq!(window.lit(&out, 1)?, lit, "press {at}: Empty lit");
        if want.is_some() {
            let _ = window.step(typed('e', true, false));
            assert_eq!(
                window.menus(),
                Vec::from_iter(want),
                "press {at}: Alt+E again"
            );
            let _ = window.step(key(egui::Key::Escape));
        }
    }
    Ok(())
}

/// K688 to K690, K692, K693: a hidden bar and a bar disabled whole take no letter, the key going
/// on to the window (its text left, not used up as a disabled title's is), and a bar shown or
/// enabled again takes its letters at once. No press moves a turn while the bar is away, so the
/// turns are kept through it as they stood, as Qt keeps a turn taken before the hide or the
/// disable (probe Q29, KQ-29.19): with `&File` and `&Format` sharing F, Alt+F opens `&File`;
/// hidden and back, Alt+F opens `&Format`, the next turn; disabled and back, `&File`.
#[test]
fn a_hidden_or_disabled_bar_leaves_its_letters_to_the_window() -> TestResult {
    let window = TitleBar::new(
        installed(&kde_hinted()),
        vec![("&File", vec!["&New"]), ("&Format", vec!["&Plain"])],
    );
    let quiet = || {
        let _ = window.pass(Vec::new());
        let _ = window.pass(Vec::new());
    };
    quiet();
    let _ = window.step(typed('f', true, false));
    assert_eq!(window.menus(), ["&File"], "Alt+F");
    let _ = window.step(key(egui::Key::Escape));
    for (what, away, want) in [
        ("hidden", &window.hidden, "&Format"),
        ("disabled", &window.disabled, "&File"),
    ] {
        away.set(true);
        quiet();
        let (modifiers, events) = typed('f', true, false);
        window.modifiers.set(modifiers);
        let _ = window.pass(events);
        assert_eq!(*window.left.borrow(), ["f"], "{what}: Alt+F goes on");
        window.modifiers.set(egui::Modifiers::NONE);
        quiet();
        assert!(window.menus().is_empty(), "{what}: no menu");
        away.set(false);
        quiet();
        let _ = window.step(typed('f', true, false));
        assert_eq!(window.menus(), [want], "{what}, back: Alt+F's next turn");
        let _ = window.step(key(egui::Key::Escape));
    }
    Ok(())
}

/// A letter's place kept from a bar whose sharers this bar does not reach does not kill the
/// letter: after Alt+F three times in a bar of `&File`, `&Format`, `&Favorites` (the place at the
/// third), a window of the same application whose bar holds `&File` and `&Format` alone opens
/// `&File` at Alt+F (the core answers the stale place `None`; asked again without it), then
/// `&Format`.
#[test]
fn a_stale_place_of_a_letter_starts_its_turn_again() -> TestResult {
    let ctx = installed(&kde_hinted());
    let three = TitleBar::new(
        ctx.clone(),
        vec![
            ("&File", vec!["&New"]),
            ("F&ormat", vec!["&Bold"]),
            ("&Format", vec!["&Plain"]),
            ("&Favorites", vec!["&Add"]),
        ],
    );
    let _ = three.pass(Vec::new());
    let _ = three.pass(Vec::new());
    for want in ["&File", "&Format", "&Favorites"] {
        let _ = three.step(typed('f', true, false));
        assert_eq!(three.menus(), [want]);
        let _ = three.step(key(egui::Key::Escape));
    }
    let two = TitleBar::new(
        ctx,
        vec![("&File", vec!["&New"]), ("&Format", vec!["&Plain"])],
    );
    two.salt.set(1);
    let _ = two.pass(Vec::new());
    let _ = two.pass(Vec::new());
    for want in ["&File", "&Format"] {
        let _ = two.step(typed('f', true, false));
        assert_eq!(two.menus(), [want], "the second window");
        let _ = two.step(key(egui::Key::Escape));
    }
    Ok(())
}

/// K653, K610 (6): Alt and an empty title's letter lights it as a click does, no menu, the focus
/// where it was; Alt and it again leaves it lit; from a title lit so, or lit by a click, Alt and
/// another title's letter opens that one's menu, its first entry active, as on a closed bar.
#[test]
fn an_empty_titles_letter_lights_it_and_a_lit_bar_takes_letters_as_a_closed_one() -> TestResult {
    for by_click in [false, true] {
        let window = TitleBar::new(
            installed(&kde_hinted()),
            vec![
                ("&File", vec!["&New", "&Open"]),
                ("E&mpty", vec![]),
                ("&Help", vec!["&About"]),
            ],
        );
        let _ = window.pass(Vec::new());
        let _ = window.pass(Vec::new());
        let out = if by_click {
            window.click_title(1)?;
            window.pass(Vec::new())
        } else {
            window.step(typed('m', true, false))
        };
        assert!(window.lit(&out, 1)?, "by click {by_click}: lit");
        assert!(window.menus().is_empty());
        assert_eq!(window.ctx.memory(|m| m.focused()), None, "the focus stays");
        if !by_click {
            let out = window.step(typed('m', true, false));
            assert!(window.lit(&out, 1)?, "Alt+M again: still lit");
        }
        let _ = window.step(typed('h', true, false));
        assert_eq!(window.menus(), ["&Help"], "by click {by_click}: Alt+H");
        assert_eq!(window.focused(), Some("&About"));
    }
    Ok(())
}

/// K593: the line shows as long as Alt is held, in every pass, and goes with Alt's release.
#[test]
fn the_line_shows_while_alt_is_held_across_passes() -> TestResult {
    let window = breeze();
    let bar = *window.seen.borrow().titles.first().ok_or("no title")?;
    let bar = bar.expand2(egui::vec2(0.0, 8.0));
    window.modifiers.set(egui::Modifiers::ALT);
    for at in 0..5 {
        let out = window.pass(Vec::new());
        assert!(!lines_in(&out, bar).is_empty(), "pass {at} with Alt held");
    }
    window.modifiers.set(egui::Modifiers::NONE);
    let _ = window.pass(Vec::new());
    let out = window.pass(Vec::new());
    assert!(lines_in(&out, bar).is_empty(), "Alt released");
    Ok(())
}

/// AltGr reaches no mnemonic as the letter it sits on: egui-winit gives it as Ctrl and Alt on
/// Windows, which no mnemonic takes (core's rules name no such key), and as the character it
/// types elsewhere, which marks no entry here.
#[test]
fn altgr_is_not_the_plain_letter() -> TestResult {
    let window = breeze();
    window.click_title(0)?;
    let ctrl_alt = egui::Modifiers {
        alt: true,
        ctrl: true,
        command: true,
        ..egui::Modifiers::NONE
    };
    window.modifiers.set(ctrl_alt);
    let (_, events) = typed('o', true, false);
    let _ = window.pass(events);
    window.modifiers.set(egui::Modifiers::NONE);
    assert!(window.clicked().is_empty(), "Ctrl+Alt+O");
    let _ = window.pass(vec![
        egui::Event::Key {
            key: egui::Key::O,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::Text("ø".to_owned()),
    ]);
    assert!(window.clicked().is_empty(), "AltGr+O typing ø");
    let _ = window.pass(Vec::new());
    assert_eq!(window.menus(), ["File"]);
    Ok(())
}

/// K642: in `&Recent` with `&Alpha` active, b, which `&Beta` and `&Bravo` share and the active
/// entry does not, steps them from the top, `&Beta` then `&Bravo`, triggering neither, though
/// `&Bold` in the parent menu marks it too; and a key the submenu leaves unanswered does not
/// reach the menu it opened from: o, which only the parent's `&Open` marks, does nothing. Both
/// menus stay open.
#[test]
fn a_key_a_submenu_leaves_unanswered_does_not_reach_its_parent() -> TestResult {
    let window = breeze();
    window.click_title(0)?;
    let _ = window.step(typed('r', false, false));
    let _ = window.pass(Vec::new());
    assert_eq!(window.focused(), Some("&Alpha"));
    for want in ["&Beta", "&Bravo"] {
        let _ = window.pass(typed('b', false, false).1);
        assert!(window.clicked().is_empty(), "b");
        let _ = window.pass(Vec::new());
        let _ = window.pass(Vec::new());
        assert_eq!(window.menus(), ["File", "Recent"]);
        assert_eq!(window.focused(), Some(want));
    }
    let _ = window.pass(typed('o', false, false).1);
    assert!(window.clicked().is_empty(), "o");
    let _ = window.pass(Vec::new());
    let _ = window.pass(Vec::new());
    assert_eq!(window.menus(), ["File", "Recent"]);
    assert_eq!(window.focused(), Some("&Bravo"));
    Ok(())
}

/// K643: a context menu takes letters as a bar's menu does: p triggers `&Paste` and closes it,
/// with Alt too; d steps `&Delete`, `&Duplicate`; Alt and the window's bar title's letter does
/// nothing and is used up, the menu staying.
#[test]
fn a_context_menu_takes_letters() -> TestResult {
    let ctx = installed(&kde_hinted());
    let clicked = RefCell::new(Vec::new());
    let shown = RefCell::new(Vec::new());
    let place = Cell::new(egui::Rect::NOTHING);
    let clock = Cell::new(0.0);
    let left: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let step = |modifiers: egui::Modifiers, events: Vec<egui::Event>| {
        clock.set(clock.get() + 0.25);
        let mut events = events;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let input = egui::RawInput {
            time: Some(clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        pass(&ctx, input, |ui| {
            shown.borrow_mut().clear();
            let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal)
                .unwrap_or_default();
            egui::MenuBar::new()
                .config(MenuConfig::new().style(style))
                .ui(ui, |ui| {
                    BarTitle::mnemonic("&File").show(ui, |ui| {
                        let _ = ui.add(Item::mnemonic("&New"));
                    });
                });
            let area = ui.add(egui::Label::new("context").sense(egui::Sense::click()));
            place.set(area.rect);
            area.context_menu(|ui| {
                for label in ["Cu&t", "&Copy", "&Paste", "&Delete", "&Duplicate"] {
                    let row = ui.add(Item::mnemonic(label));
                    shown.borrow_mut().push((label, row.id));
                    if row.clicked() {
                        clicked.borrow_mut().push(label);
                    }
                }
            });
            // what of the pass's typing the menus left for the application
            let typed = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Text(t) => Some(t.clone()),
                        _ => None,
                    })
                    .collect()
            });
            left.replace(typed);
        })
    };
    let open = |step: &dyn Fn(egui::Modifiers, Vec<egui::Event>) -> egui::FullOutput| {
        let at = place.get().center();
        let press = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = step(
            egui::Modifiers::NONE,
            vec![egui::Event::PointerMoved(at), press(true)],
        );
        let _ = step(egui::Modifiers::NONE, vec![press(false)]);
        let _ = step(egui::Modifiers::NONE, vec![egui::Event::PointerGone]);
        let _ = step(egui::Modifiers::NONE, Vec::new());
    };
    let _ = step(egui::Modifiers::NONE, Vec::new());
    let _ = step(egui::Modifiers::NONE, Vec::new());
    for alt in [false, true] {
        open(&step);
        assert!(!shown.borrow().is_empty(), "alt {alt}: the menu open");
        let (modifiers, events) = typed('p', alt, false);
        let _ = step(modifiers, events);
        assert_eq!(*clicked.borrow(), ["&Paste"], "alt {alt}");
        clicked.borrow_mut().clear();
        let _ = step(egui::Modifiers::NONE, Vec::new());
        let _ = step(egui::Modifiers::NONE, Vec::new());
        assert!(shown.borrow().is_empty(), "alt {alt}: closed");
    }
    open(&step);
    let focused = || {
        let focus = ctx.memory(|m| m.focused());
        shown
            .borrow()
            .iter()
            .find(|(_, id)| Some(*id) == focus)
            .map(|(label, _)| *label)
    };
    for want in ["&Delete", "&Duplicate", "&Delete"] {
        let (modifiers, events) = typed('d', false, false);
        let _ = step(modifiers, events);
        let _ = step(egui::Modifiers::NONE, Vec::new());
        assert_eq!(focused(), Some(want));
    }
    // a letter no entry marks: used up by the context menu (K643)
    let (modifiers, events) = typed('x', false, false);
    let _ = step(modifiers, events);
    assert!(
        left.borrow().is_empty(),
        "x is used up, not handed on: {:?}",
        left.borrow()
    );
    let (modifiers, events) = typed('f', true, false);
    let _ = step(modifiers, events);
    assert!(
        left.borrow().is_empty(),
        "Alt+F is used up, not handed on: {:?}",
        left.borrow()
    );
    let _ = step(egui::Modifiers::NONE, Vec::new());
    let _ = step(egui::Modifiers::NONE, Vec::new());
    assert!(!shown.borrow().is_empty(), "Alt+F: the context menu stays");
    assert!(
        !shown.borrow().iter().any(|(label, _)| *label == "&New"),
        "Alt+F opens no bar menu"
    );
    Ok(())
}

/// K580, K605, K682, K683, K694: a key a bar's menu passes on reaches no shortcut and no focused
/// widget, and egui's input carries both, so it is used up: with `&File`'s menu open and a field
/// holding the focus, x (no entry marks it), Alt+E (`&Edit`'s letter, its menu holding an entry)
/// and Alt+F (the open title's own) leave `&File`'s menu open and open no other, the field
/// empty, and the application's input shows neither the press nor the text.
#[test]
fn a_key_a_bars_menu_passes_on_reaches_no_shortcut_and_no_field() -> TestResult {
    let ctx = installed(&kde_hinted());
    let field = RefCell::new(String::new());
    let shown: RefCell<Vec<&str>> = RefCell::new(Vec::new());
    let title = Cell::new(egui::Rect::NOTHING);
    let focus_field = Cell::new(false);
    let left: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let clock = Cell::new(0.0);
    let step = |modifiers: egui::Modifiers, events: Vec<egui::Event>| {
        clock.set(clock.get() + 0.25);
        let mut events = events;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let input = egui::RawInput {
            time: Some(clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        pass(&ctx, input, |ui| {
            shown.borrow_mut().clear();
            let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal)
                .unwrap_or_default();
            egui::MenuBar::new()
                .config(MenuConfig::new().style(style))
                .ui(ui, |ui| {
                    let file = BarTitle::mnemonic("&File").show(ui, |ui| {
                        for label in ["&New", "&Open"] {
                            let _ = ui.add(Item::mnemonic(label));
                            shown.borrow_mut().push(label);
                        }
                    });
                    title.set(file.0.rect);
                    BarTitle::mnemonic("&Edit").show(ui, |ui| {
                        let _ = ui.add(Item::mnemonic("&Undo"));
                        shown.borrow_mut().push("&Undo");
                    });
                });
            let edit = ui.add(egui::TextEdit::singleline(&mut *field.borrow_mut()));
            if focus_field.replace(false) {
                edit.request_focus();
            }
            // the presses and the text the pass left for the application
            let keys = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Key {
                            key, pressed: true, ..
                        } => Some(format!("{key:?}")),
                        egui::Event::Text(text) => Some(text.clone()),
                        _ => None,
                    })
                    .collect()
            });
            left.replace(keys);
        })
    };
    let quiet = || {
        let _ = step(egui::Modifiers::NONE, Vec::new());
    };
    quiet();
    quiet();
    for pressed in [true, false] {
        let _ = step(
            egui::Modifiers::NONE,
            button_events(title.get().center(), pressed),
        );
    }
    quiet();
    focus_field.set(true);
    quiet();
    quiet();
    assert_eq!(*shown.borrow(), ["&New", "&Open"], "File's menu open");
    for (ch, alt) in [('x', false), ('e', true), ('f', true)] {
        let (modifiers, events) = typed(ch, alt, false);
        let _ = step(modifiers, events);
        assert!(
            left.borrow().is_empty(),
            "{ch}: used up, the application's input shows {:?}",
            left.borrow()
        );
        quiet();
        quiet();
        assert_eq!(field.borrow().as_str(), "", "{ch}: typed into no field");
        assert_eq!(
            *shown.borrow(),
            ["&New", "&Open"],
            "{ch}: File's menu stays"
        );
    }
    Ok(())
}

/// K622, K625: a dialog over the window has no menu bar, and the window's bar under it takes no
/// letter: with a dialog open over a bar of `&File`, Alt+F opens no menu and goes on; once the
/// dialog is closed, Alt+F opens `&File`.
#[test]
fn a_bar_under_an_open_dialog_takes_no_letter() -> TestResult {
    let ctx = installed(&kde_hinted());
    let open = Cell::new(true);
    let shown = Cell::new(false);
    let left: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let clock = Cell::new(0.0);
    let step = |modifiers: egui::Modifiers, events: Vec<egui::Event>| {
        clock.set(clock.get() + 0.25);
        let mut events = events;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let input = egui::RawInput {
            time: Some(clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        let _ = pass(&ctx, input, |ui| {
            shown.set(false);
            let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal)
                .unwrap_or_default();
            egui::MenuBar::new()
                .config(MenuConfig::new().style(style))
                .ui(ui, |ui| {
                    let _ = BarTitle::mnemonic("&File").show(ui, |ui| {
                        let _ = ui.add(Item::mnemonic("&New"));
                        shown.set(true);
                    });
                });
            let _ = crate::dialog::Dialog::new(egui::Id::unique("over the bar"))
                .open(open.get())
                .show(ui.ctx(), |ui| ui.label("Body"), |_| {});
            let typed = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Text(t) => Some(t.clone()),
                        _ => None,
                    })
                    .collect()
            });
            left.replace(typed);
        });
    };
    let quiet = || {
        for _ in 0..4 {
            step(egui::Modifiers::NONE, Vec::new());
        }
    };
    quiet();
    let (modifiers, events) = typed('f', true, false);
    step(modifiers, events);
    assert_eq!(*left.borrow(), ["f"], "Alt+F goes on past the bar");
    quiet();
    assert!(!shown.get(), "no menu opens under the dialog");
    open.set(false);
    quiet();
    let (modifiers, events) = typed('f', true, false);
    step(modifiers, events);
    quiet();
    assert!(shown.get(), "the dialog closed, Alt+F opens File's menu");
    Ok(())
}

thread_local! {
    /// The events the next pass of [`in_a_window_shown_inside_another_its_own_modal_rules_its_letters`]'s
    /// inner window gets.
    static INNER_EVENTS: RefCell<Vec<egui::Event>> = const { RefCell::new(Vec::new()) };
}

/// A window shown inside another's pass (`Context::show_viewport_immediate`, a native window of
/// its own) reads its own modal layer and popups for its mnemonics, not the outer window's,
/// whose memory egui takes back as the inner pass ends: with a dialog open in the outer window,
/// Alt+G in the inner one clicks its `&Go`.
#[test]
fn in_a_window_shown_inside_another_its_own_modal_rules_its_letters() -> TestResult {
    let ctx = installed(&kde_hinted());
    ctx.set_embed_viewports(false);
    let clock = std::rc::Rc::new(Cell::new(0.0));
    let inner_clock = std::rc::Rc::clone(&clock);
    egui::Context::set_immediate_viewport_renderer(move |ctx, mut viewport| {
        let events = INNER_EVENTS.with(|e| e.take());
        let input = egui::RawInput {
            viewport_id: viewport.ids.this,
            viewports: std::iter::once((viewport.ids.this, egui::ViewportInfo::default()))
                .collect(),
            time: Some(inner_clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui));
        out.textures_delta.clear();
    });
    let inner = egui::ViewportId::from_hash_of("inner window");
    let went = Cell::new(0_u32);
    let step = |modifiers: egui::Modifiers, events: Vec<egui::Event>| {
        clock.set(clock.get() + 0.25);
        let mut events = events;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        INNER_EVENTS.with(|e| e.replace(events));
        let input = egui::RawInput {
            time: Some(clock.get()),
            focused: true,
            ..Default::default()
        };
        let _ = pass(&ctx, input, |ui| {
            let _ = crate::dialog::Dialog::new(egui::Id::unique("over the outer window"))
                .open(true)
                .show(
                    ui.ctx(),
                    |ui| {
                        ui.label("Modal");
                    },
                    |_| {},
                );
            ui.ctx()
                .show_viewport_immediate(inner, egui::ViewportBuilder::default(), |ui, _| {
                    if ui.add(crate::button::Button::mnemonic("&Go")).clicked() {
                        went.set(went.get() + 1);
                    }
                });
        });
    };
    for _ in 0..4 {
        step(egui::Modifiers::NONE, Vec::new());
    }
    let (modifiers, events) = typed('g', true, false);
    step(modifiers, events);
    for _ in 0..4 {
        step(egui::Modifiers::NONE, Vec::new());
    }
    assert_eq!(went.get(), 1, "Alt+G in the inner window clicks Go");
    Ok(())
}

/// K622, K625: under an open dialog only the dialog's own controls take a letter. With `&Find`
/// and `&Go` under the dialog, the window's own shortcut on Alt+F handed in, and `&Fetch` in
/// the dialog, Alt+F clicks Fetch at each press, the focus never on Find (neither the control
/// under the dialog nor the window's shortcut shares the letter); Alt+G, a letter only Go under
/// the dialog marks, goes on as typed and clicks nothing.
#[test]
fn under_an_open_dialog_only_its_own_controls_take_a_letter() -> TestResult {
    let ctx = installed(&kde_hinted());
    let (fetched, found, went) = (Cell::new(0_u32), Cell::new(0_u32), Cell::new(0_u32));
    let find_id = Cell::new(egui::Id::NULL);
    let left: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let clock = Cell::new(0.0);
    let step = |modifiers: egui::Modifiers, events: Vec<egui::Event>| {
        clock.set(clock.get() + 0.25);
        let mut events = events;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let input = egui::RawInput {
            time: Some(clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        let _ = pass(&ctx, input, |ui| {
            let find = ui.add(crate::button::Button::mnemonic("&Find"));
            find_id.set(find.id);
            if find.clicked() {
                found.set(found.get() + 1);
            }
            if ui.add(crate::button::Button::mnemonic("&Go")).clicked() {
                went.set(went.get() + 1);
            }
            crate::menu::alt_shortcuts(ui.ctx(), &[crate::menu::AltShortcut::new('f', true)]);
            let _ = crate::dialog::Dialog::new(egui::Id::unique("over the controls"))
                .open(true)
                .show(
                    ui.ctx(),
                    |ui| {
                        if ui.add(crate::button::Button::mnemonic("&Fetch")).clicked() {
                            fetched.set(fetched.get() + 1);
                        }
                    },
                    |_| {},
                );
            let typed = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Text(t) => Some(t.clone()),
                        _ => None,
                    })
                    .collect()
            });
            left.replace(typed);
        });
    };
    let quiet = || {
        for _ in 0..4 {
            step(egui::Modifiers::NONE, Vec::new());
        }
    };
    quiet();
    for press in 1..=3 {
        let (modifiers, events) = typed('f', true, false);
        step(modifiers, events);
        quiet();
        assert_eq!(fetched.get(), press, "Alt+F clicks Fetch at press {press}");
        assert_eq!(found.get(), 0, "press {press}: Find");
        assert_ne!(
            ctx.memory(|m| m.focused()),
            Some(find_id.get()),
            "press {press}: the focus on Find"
        );
    }
    let (modifiers, events) = typed('g', true, false);
    step(modifiers, events);
    assert_eq!(*left.borrow(), ["g"], "Alt+G goes on as typed");
    quiet();
    assert_eq!(went.get(), 0, "Go under the dialog");
    Ok(())
}

/// One press of Alt and `ch` in a window of a bar `&File` [`&New`], `&Edit` [`&Undo`], `&Help`
/// [`&About`] whose own Alt shortcuts `shortcuts` are handed to the bar (`menu::alt_shortcuts`),
/// tested after it as an application tests a key, then passes until the bar settles: per press,
/// what the bar did with a shortcut (`menu::alt_shortcut_press`), the title whose menu is open,
/// and whether the application's own test of the key saw it.
struct ShortcutWindow {
    ctx: egui::Context,
    shortcuts: Vec<crate::menu::AltShortcut>,
    clock: Cell<f64>,
}

/// What one press did in a [`ShortcutWindow`].
#[derive(Debug, PartialEq)]
struct ShortcutStep {
    press: Option<crate::menu::ShortcutPress>,
    open: Option<&'static str>,
    seen: bool,
}

impl ShortcutWindow {
    fn new(shortcuts: Vec<crate::menu::AltShortcut>) -> Self {
        let window = Self {
            ctx: installed(&kde_hinted()),
            shortcuts,
            clock: Cell::new(0.0),
        };
        for _ in 0..3 {
            let _ = window.step(egui::Modifiers::NONE, Vec::new());
        }
        window
    }

    /// One pass of `events` under `modifiers`.
    fn step(&self, modifiers: egui::Modifiers, events: Vec<egui::Event>) -> ShortcutStep {
        self.clock.set(self.clock.get() + 0.25);
        let mut events = events;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let input = egui::RawInput {
            time: Some(self.clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        let mut step = ShortcutStep {
            press: None,
            open: None,
            seen: false,
        };
        let _ = pass(&self.ctx, input, |ui| {
            crate::menu::alt_shortcuts(ui.ctx(), &self.shortcuts);
            let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal)
                .unwrap_or_default();
            let mut open = None;
            egui::MenuBar::new()
                .config(MenuConfig::new().style(style))
                .ui(ui, |ui| {
                    for (title, entry) in
                        [("&File", "&New"), ("&Edit", "&Undo"), ("&Help", "&About")]
                    {
                        let _ = BarTitle::mnemonic(title).show(ui, |ui| {
                            let _ = ui.add(Item::mnemonic(entry));
                            open = Some(title);
                        });
                    }
                });
            step.press = crate::menu::alt_shortcut_press(ui.ctx());
            step.open = open;
            step.seen = self.shortcuts.iter().any(|shortcut| {
                let key = egui::Key::from_name(&shortcut.letter.to_uppercase().to_string());
                key.is_some_and(|key| ui.input(|i| i.key_pressed(key) && i.modifiers.alt))
            });
        });
        step
    }

    /// Alt and `ch` pressed, then two quiet passes: what the press did, the menu open after.
    fn press(&self, ch: char) -> ShortcutStep {
        let (modifiers, events) = typed(ch, true, false);
        let mut step = self.step(modifiers, events);
        for _ in 0..2 {
            step.open = self.step(egui::Modifiers::NONE, Vec::new()).open;
        }
        step
    }

    /// Escape, closing an open menu.
    fn escape(&self) {
        let (modifiers, events) = key(egui::Key::Escape);
        let _ = self.step(modifiers, events);
        for _ in 0..2 {
            let _ = self.step(egui::Modifiers::NONE, Vec::new());
        }
    }
}

/// A window's own Alt shortcuts handed to the bar (`menu::alt_shortcuts`) share their letters as
/// KDE's Qt shares them, the bar taking the press from the application's own test: a shortcut on
/// Edit's letter is told the key is ambiguous, then Edit's menu opens, then the shortcut again
/// (K691); two shortcuts on a letter no title marks take turns, each only told it is ambiguous
/// (K699); a shortcut alone on its letter is activated on every press (K688, K690).
#[test]
fn an_alt_shortcut_handed_to_the_bar_takes_its_turn_in_the_tie() -> TestResult {
    use crate::menu::{AltShortcut, ShortcutPress};
    let step = |press, open| ShortcutStep {
        press,
        open,
        seen: false,
    };
    let window = ShortcutWindow::new(vec![AltShortcut::new('e', true)]);
    assert_eq!(
        window.press('e'),
        step(Some(ShortcutPress::Ambiguous(0)), None),
        "K691, press 1"
    );
    assert_eq!(
        window.press('e'),
        step(None, Some("&Edit")),
        "K691, press 2"
    );
    window.escape();
    assert_eq!(
        window.press('e'),
        step(Some(ShortcutPress::Ambiguous(0)), None),
        "K691, press 3"
    );
    let window = ShortcutWindow::new(vec![
        AltShortcut::new('q', true),
        AltShortcut::new('q', true),
    ]);
    for (n, at) in [0, 1, 0, 1].into_iter().enumerate() {
        assert_eq!(
            window.press('q'),
            step(Some(ShortcutPress::Ambiguous(at)), None),
            "K699, press {n}"
        );
    }
    let window = ShortcutWindow::new(vec![AltShortcut::new('q', true)]);
    for n in 0..2 {
        assert_eq!(
            window.press('q'),
            step(Some(ShortcutPress::Activated(0)), None),
            "K688, press {n}"
        );
    }
    Ok(())
}

/// Without a shortcut handed in, an application's own Alt shortcut is no member of the bar's
/// tie: the press of a letter no title marks is left in the input for its own test, and the bar
/// says nothing of it.
#[test]
fn an_alt_shortcut_not_handed_in_is_left_to_the_application() -> TestResult {
    let window = ShortcutWindow::new(Vec::new());
    let (modifiers, events) = typed('q', true, false);
    let _ = window.step(modifiers, events);
    let left = window.ctx.input(|i| i.key_pressed(egui::Key::Q));
    assert!(left, "Alt+Q is left in the input");
    assert_eq!(crate::menu::alt_shortcut_press(&window.ctx), None);
    Ok(())
}
