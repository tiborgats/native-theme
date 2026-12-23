//! Mnemonics, slice 1: the labels [`Item::mnemonic`], [`SubMenu::mnemonic`] and
//! [`BarTitle::mnemonic`] take, the text they show, their line and their keys (kde-more.md K171,
//! K580, K590 to K646).

use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::egui::containers::menu::MenuConfig;

use crate::menu::{BarTitle, Item, SubMenu};

/// A key press typing `ch`, with Alt and Shift as told: its key where egui names one and its
/// text, the modifiers held, as egui-winit hands them on.
fn typed(ch: char, alt: bool, shift: bool) -> (egui::Modifiers, Vec<egui::Event>) {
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
    let window = Window::new(&NtTheme::preset(Preset::KdeBreeze));
    let _ = window.pass(Vec::new());
    let _ = window.pass(Vec::new());
    window
}

/// The text of every text shape in a pass.
fn texts(out: &egui::FullOutput) -> Vec<String> {
    flat(&out.shapes)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

/// The text shape showing `text` in a pass.
fn text_shape(out: &egui::FullOutput, text: &str) -> Option<egui::epaint::TextShape> {
    flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t),
        _ => None,
    })
}

/// The rectangles filled in a pass that lie inside `rect` and are at most two pixels tall: the
/// mnemonics' lines.
fn lines_in(out: &egui::FullOutput, rect: egui::Rect) -> Vec<egui::epaint::RectShape> {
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
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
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
            Some(mode) => patched_theme(
                Preset::KdeBreeze,
                &format!("[typography]\nmnemonic_underline = \"{mode}\"\n"),
            ),
            None => NtTheme::preset(Preset::KdeBreeze),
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

/// With no atlas installed a marked label is egui's own, its marks stripped.
#[test]
fn with_no_atlas_a_marked_label_is_stripped() {
    let window = Window::with_ctx(bare());
    let out = window.pass(Vec::new());
    let shown = texts(&out);
    assert!(shown.iter().any(|t| t == "File"), "{shown:?}");
    assert!(shown.iter().any(|t| t == "Edit"), "{shown:?}");
}

/// K612, K639: a title's line with Alt held, at scale 1 and 2: one line a pen 1.0 wide, its middle
/// 2.5 under Qt's baseline, 0.0469 past the row the glyphs stand on, antialiased (two rows at
/// scale 1, three at 2: K612's rows 22 and 23, 44 to 46 of a title 30 tall), from the column the
/// F starts in to the one it ends in, in the title's text colour.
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
        let row = text.galley.rows.first().ok_or("no row")?;
        let glyph = row.row.glyphs.first().ok_or("no glyph")?;
        let base = ((text.pos.y * ppp).round() + (row.pos.y + glyph.pos.y) * ppp).round() / ppp;
        let middle = base + 0.0469 + 2.5;
        assert!(
            (line.rect.center().y - middle).abs() < 1e-4,
            "{ppp}: {line:?}, baseline {base}"
        );
        assert!((line.rect.height() - 1.0).abs() < 1e-4, "{ppp}: {line:?}");
        let start = (text.pos.x * ppp).round() / ppp + row.pos.x + glyph.pos.x;
        assert_eq!(line.rect.left(), start.floor(), "{ppp}");
        assert_eq!(
            line.rect.right(),
            (start + glyph.advance_width).floor() + 1.0,
            "{ppp}"
        );
        assert_eq!(line.rect.top() - title.top(), middle - 0.5 - title.top());
        assert_eq!(line.round_to_pixels, Some(false), "{ppp}");
        let own = text.galley.job.sections.first().map(|s| s.format.color);
        let words = text.override_text_color.unwrap_or_else(|| {
            own.filter(|c| *c != egui::Color32::PLACEHOLDER)
                .unwrap_or(text.fallback_color)
        });
        assert_eq!(line.fill, words, "{ppp}: the text's colour");
        // K612: rows 22 and 23 of a title whose baseline is 20.0469 (44 to 46 at scale 2)
        let top = line.rect.top() - base;
        assert!((top - 2.0469).abs() < 1e-3, "{ppp}: {top}");
    }
    Ok(())
}

/// K613, K639: an entry's line with Alt held: one solid row at scale 1 (rel 21 of an entry 29
/// tall), two at scale 2 (rel 42 and 43); the highlighted entry's the same; a disabled entry's
/// in the disabled text colour (K608).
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
        assert_eq!(line.rect.top() - rect.top(), 21.0, "{ppp}: K613's row");
        assert_eq!(line.rect.height(), 1.0, "{ppp}: one row at 1, two at 2");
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
    let (row, at_rest) = (
        held.galley.rows.first().ok_or("no row")?,
        rest.galley.rows.first().ok_or("no row")?,
    );
    let last = row.row.glyphs.last().ok_or("no glyph")?;
    let drawn = last.pos.x + last.advance_width;
    let shift = (0.5 * (drawn - rest.galley.rect.width())).round();
    assert_eq!(
        row.pos.x,
        at_rest.pos.x - shift,
        "centred on the drawn width"
    );
    Ok(())
}
