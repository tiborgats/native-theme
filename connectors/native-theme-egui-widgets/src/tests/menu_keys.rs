//! The keys of the menus of a bar and the one highlighted row they share with the pointer
//! (kde-more.md K225, K573, K171, K575; the sharing itself K1058).

use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::egui::Key;

use crate::menu::{self, BarTitle, Item, SubMenu};

mod models;

/// Three menus in a bar, drawn pass by pass: "File" with a plain row, a submenu of two and a
/// plain row after a separator; "Edit" of a disabled row and two plain ones; "View" of one.
struct Bar {
    ctx: egui::Context,
    t: Cell<f64>,
    titles: RefCell<Vec<egui::Response>>,
    /// The rows a pass shows, by their words.
    rows: RefCell<Vec<(&'static str, egui::Response)>>,
    /// The rows clicked so far.
    ran: RefCell<Vec<&'static str>>,
    /// The words of the text field under the bar.
    words: RefCell<String>,
    /// Whether the bar ends in "Help", a menu of one disabled row.
    help: bool,
    /// Whether the bar is left out of a pass.
    hidden: Cell<bool>,
}

const FIELD: &str = "field";

impl Bar {
    fn new(theme: &NtTheme) -> Self {
        Self::on(installed(theme), false)
    }

    /// The bar drawn in `ctx`, with "Help" at its end where `help`.
    fn on(ctx: egui::Context, help: bool) -> Self {
        let bar = Self {
            ctx,
            t: Cell::new(0.0),
            titles: RefCell::default(),
            rows: RefCell::default(),
            ran: RefCell::default(),
            words: RefCell::default(),
            help,
            hidden: Cell::new(false),
        };
        let _ = bar.step(vec![]);
        bar
    }

    fn row(&self, ui: &mut egui::Ui, words: &'static str, enabled: bool) {
        let row = ui.add(Item::new(words).enabled(enabled));
        if row.clicked() {
            self.ran.borrow_mut().push(words);
        }
        self.rows.borrow_mut().push((words, row));
    }

    fn step(&self, events: Vec<egui::Event>) -> egui::FullOutput {
        self.t.set(self.t.get() + 0.05);
        self.titles.borrow_mut().clear();
        let input = egui::RawInput {
            time: Some(self.t.get()),
            events,
            focused: true,
            ..Default::default()
        };
        self.rows.borrow_mut().clear();
        pass(&self.ctx, input, |ui| {
            if self.hidden.get() {
                return;
            }
            let _ = egui::MenuBar::new().ui(ui, |ui| {
                let (file, _) = BarTitle::new("File").show(ui, |ui| {
                    self.row(ui, "Open", true);
                    let (recent, _) = SubMenu::new("Recent").show(ui, |ui| {
                        self.row(ui, "One", true);
                        self.row(ui, "Two", true);
                    });
                    self.rows.borrow_mut().push(("Recent", recent));
                    let line = menu::separator(ui);
                    self.rows.borrow_mut().push(("line", line));
                    self.row(ui, "Quit", true);
                });
                let (edit, _) = BarTitle::new("Edit").show(ui, |ui| {
                    self.row(ui, "Undo", false);
                    self.row(ui, "Cut", true);
                    self.row(ui, "Paste", true);
                });
                let (view, _) = BarTitle::new("View").show(ui, |ui| self.row(ui, "Zoom", true));
                let mut titles = vec![file, edit, view];
                if self.help {
                    let (help, _) =
                        BarTitle::new("Help").show(ui, |ui| self.row(ui, "About", false));
                    titles.push(help);
                }
                self.titles.replace(titles);
            });
            let mut words = self.words.borrow_mut();
            ui.add(egui::TextEdit::singleline(&mut *words).id(egui::Id::unique(FIELD)));
        })
    }

    /// A press of `key`, and the passes after it.
    fn key(&self, key: Key) -> egui::FullOutput {
        let _ = self.step(pressed(key).events);
        for _ in 0..3 {
            let _ = self.step(vec![]);
        }
        self.step(vec![])
    }

    fn to(&self, at: egui::Pos2) -> egui::FullOutput {
        let _ = self.step(vec![egui::Event::PointerMoved(at)]);
        self.step(vec![])
    }

    /// A click on the title `n`.
    fn open(&self, n: usize) {
        let at = self.titles.borrow()[n].rect.center();
        let _ = self.to(at);
        for pressed in [true, false] {
            let _ = self.step(vec![egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
        let _ = self.step(vec![]);
        let _ = self.step(vec![]);
    }

    /// The rows that show.
    fn shown(&self) -> Vec<&'static str> {
        self.rows.borrow().iter().map(|(words, _)| *words).collect()
    }

    /// The rows that are filled, in the pass `out`.
    fn lit(&self, out: &egui::FullOutput) -> Vec<&'static str> {
        let filled = |rect: egui::Rect| {
            rects(out)
                .iter()
                .any(|s| s.rect == rect && s.fill != egui::Color32::TRANSPARENT)
        };
        let rows = self.rows.borrow();
        let lit = rows.iter().filter(|(_, row)| filled(row.rect));
        lit.map(|(words, _)| *words).collect()
    }

    fn centre(&self, words: &str) -> Result<egui::Pos2, Box<dyn std::error::Error>> {
        let rows = self.rows.borrow();
        let row = rows.iter().find(|(own, _)| *own == words);
        Ok(row.ok_or("not shown")?.1.rect.center())
    }
}

const FILE: [&str; 4] = ["Open", "Recent", "line", "Quit"];
const EDIT: [&str; 3] = ["Undo", "Cut", "Paste"];

/// `preset` with `QMenu`'s model stated by a patch (`menu.interaction` `QMenu`), which
/// kde-breeze states itself.
fn q_menu(preset: Preset) -> NtTheme {
    patched_theme(preset, "[widgets.menu]\ninteraction = \"q_menu\"\n")
}

/// N3 (`menu.interaction`): adwaita states none, so its menus are egui's in their keys: in a
/// menu a click opened, End and Right bind nothing (`QMenu`'s End goes to the last row and Right
/// on a plain row to the next title's menu, as under kde-breeze and adwaita with the model
/// stated), and Escape closes it.
#[test]
fn without_qmenus_model_stated_the_menus_keys_are_eguis() -> TestResult {
    let adwaita = NtTheme::preset(Preset::Adwaita);
    assert_eq!(
        light(&adwaita).menu.interaction,
        None,
        "adwaita states none"
    );
    for (name, theme, qt) in [
        ("kde-breeze", NtTheme::preset(Preset::KdeBreeze), true),
        ("adwaita, stated", q_menu(Preset::Adwaita), true),
        ("adwaita", adwaita, false),
    ] {
        let bar = Bar::new(&theme);
        bar.open(0);
        let out = bar.key(Key::End);
        let last: &[&str] = if qt { &["Quit"] } else { &[] };
        assert_eq!(
            (bar.shown(), bar.lit(&out)),
            (FILE.to_vec(), last.to_vec()),
            "{name}: End"
        );
        let _ = bar.key(Key::ArrowRight);
        let after: &[&str] = if qt { &EDIT } else { &FILE };
        assert_eq!(bar.shown(), after, "{name}: Right");
        let _ = bar.key(Key::Escape);
        assert_eq!(bar.shown(), Vec::<&str>::new(), "{name}: Escape");
    }
    Ok(())
}

/// Right on a plain row, at any depth, opens the next menu of the bar with its first row that
/// can be chosen highlighted, Left on a row of the menu itself the one before, round the ends;
/// on the row of a submenu Right goes into it, and Left in it back to its row. The pointer rests
/// on the first title all along and opens nothing again before it moves.
#[test]
fn right_and_left_go_from_menu_to_menu() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let bar = Bar::new(&q_menu(preset));
        bar.open(0);
        assert_eq!(bar.shown(), FILE, "{preset:?}");
        let out = bar.key(Key::ArrowDown);
        assert_eq!(bar.lit(&out), ["Open"]);
        let out = bar.key(Key::ArrowRight);
        assert_eq!(bar.shown(), EDIT, "{preset:?}: Right on a plain row");
        assert_eq!(bar.lit(&out), ["Cut"]);
        let out = bar.key(Key::ArrowLeft);
        assert_eq!((bar.shown(), bar.lit(&out)), (FILE.to_vec(), vec!["Open"]));
        let out = bar.key(Key::ArrowLeft);
        assert_eq!((bar.shown(), bar.lit(&out)), (vec!["Zoom"], vec!["Zoom"]));
        let out = bar.key(Key::ArrowRight);
        assert_eq!((bar.shown(), bar.lit(&out)), (FILE.to_vec(), vec!["Open"]));

        let _ = bar.key(Key::ArrowDown);
        let _ = bar.key(Key::ArrowRight);
        assert!(bar.shown().contains(&"One"), "Right opens the submenu");
        let first = bar.rows.borrow()[1].1.has_focus();
        assert!(first, "{preset:?}: its first row has the focus");
        let _ = bar.key(Key::ArrowLeft);
        assert!(bar.shown().contains(&"Quit"), "Left is back in the menu");
        let _ = bar.key(Key::ArrowRight);
        let _ = bar.key(Key::ArrowDown);
        let _ = bar.key(Key::ArrowRight);
        assert_eq!(bar.shown(), EDIT, "{preset:?}: from a submenu's plain row");

        let title = bar.titles.borrow()[0].rect.center();
        let _ = bar.to(title + egui::vec2(1.0, 0.0));
        let _ = bar.step(vec![]);
        assert_eq!(
            bar.shown(),
            FILE,
            "{preset:?}: the pointer moves on a title"
        );
    }
    Ok(())
}

/// A menu a key opened whose bar is gone before it shows gives its first row no focus when a
/// click opens it again a few passes later: the key's wish ends with the menu. Kept for a count of
/// passes, it put "Open" in focus under the click.
#[test]
fn a_keys_wish_for_the_first_row_ends_with_its_menu() {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let bar = Bar::new(&q_menu(preset));
        let title = bar.titles.borrow()[0].rect.center();
        bar.open(1);
        assert_eq!(bar.shown(), EDIT, "{preset:?}");
        let _ = bar.step(pressed(Key::ArrowLeft).events);
        assert!(!bar.shown().contains(&"Open"), "{preset:?}: not drawn yet");
        bar.hidden.set(true);
        let _ = bar.step(vec![]);
        let _ = bar.step(vec![]);
        bar.hidden.set(false);
        let _ = bar.step(vec![egui::Event::PointerMoved(title)]);
        for pressed in [true, false] {
            let _ = bar.step(vec![egui::Event::PointerButton {
                pos: title,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
        let _ = bar.step(vec![]);
        let out = bar.step(vec![]);
        let none: Vec<&str> = Vec::new();
        assert_eq!((bar.shown(), bar.lit(&out)), (FILE.to_vec(), none));
    }
}

/// A menu has one highlighted row, the pointer's or the keys', whichever moved last; where the
/// keys were in the menu, Enter runs the one the pointer has come to, and nothing once it is on
/// a separator or has left the menu.
#[test]
fn the_pointer_and_the_keys_share_one_highlight() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let bar = Bar::new(&q_menu(preset));
        bar.open(1);
        let out = bar.key(Key::ArrowDown);
        assert_eq!(bar.lit(&out), ["Cut"]);
        let out = bar.to(bar.centre("Paste")?);
        assert_eq!(bar.lit(&out), ["Paste"], "{preset:?}: the pointer moved");
        let out = bar.key(Key::ArrowUp);
        assert_eq!(bar.lit(&out), ["Cut"], "{preset:?}: the pointer rests");
        let _ = bar.to(bar.centre("Paste")? + egui::vec2(1.0, 0.0));
        let _ = bar.key(Key::Enter);
        assert_eq!(bar.ran.take(), ["Paste"], "{preset:?}");

        for leaves in ["line", "out"] {
            let bar = Bar::new(&q_menu(preset));
            bar.open(0);
            let _ = bar.key(Key::ArrowDown);
            let _ = bar.to(bar.centre("Quit")?);
            let at = match leaves {
                "line" => bar.centre("line")?,
                _ => egui::pos2(700.0, 500.0),
            };
            let out = bar.to(at);
            assert_eq!(bar.lit(&out), [""; 0], "{preset:?}: {leaves}");
            let _ = bar.key(Key::Enter);
            assert_eq!(bar.ran.take(), [""; 0], "{preset:?}: {leaves}");
        }
    }
    Ok(())
}

/// The pointer in a menu leaves the focus to the text field that has it, so that a row can act
/// on the field.
#[test]
fn the_pointer_in_a_menu_takes_no_focus() -> TestResult {
    let bar = Bar::new(&NtTheme::preset(Preset::KdeBreeze));
    let field = egui::Id::unique(FIELD);
    bar.open(1);
    bar.ctx.memory_mut(|m| m.request_focus(field));
    let _ = bar.step(vec![]);
    assert_eq!(bar.ctx.memory(|m| m.focused()), Some(field));
    let out = bar.to(bar.centre("Cut")?);
    assert_eq!(bar.lit(&out), ["Cut"]);
    let out = bar.to(bar.centre("Paste")?);
    assert_eq!(bar.lit(&out), ["Paste"]);
    assert_eq!(bar.ctx.memory(|m| m.focused()), Some(field));
    Ok(())
}

/// The row the moving pointer lights has the keys wherever no other widget has the focus: after
/// the keys and a separator, in a menu a click opened, and in a submenu the pointer enters from
/// its focused row; Enter runs it and the arrows go on from it (QMenu's one current action).
#[test]
fn the_pointers_row_has_the_keys() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let theme = q_menu(preset);
        let bar = Bar::new(&theme);
        bar.open(0);
        let _ = bar.key(Key::ArrowDown);
        let _ = bar.to(bar.centre("line")?);
        let out = bar.to(bar.centre("Quit")?);
        assert_eq!(bar.lit(&out), ["Quit"], "{preset:?}");
        let _ = bar.key(Key::Enter);
        assert_eq!(bar.ran.take(), ["Quit"], "{preset:?}: after a separator");

        let bar = Bar::new(&theme);
        bar.open(0);
        let _ = bar.to(bar.centre("Quit")?);
        let out = bar.key(Key::ArrowUp);
        assert_eq!(
            bar.lit(&out),
            ["Recent"],
            "{preset:?}: Up from the pointer's row"
        );
        let _ = bar.to(bar.centre("Quit")? + egui::vec2(1.0, 0.0));
        let _ = bar.key(Key::Enter);
        assert_eq!(
            bar.ran.take(),
            ["Quit"],
            "{preset:?}: in a menu a click opened"
        );

        let bar = Bar::new(&theme);
        bar.open(0);
        let _ = bar.key(Key::ArrowDown);
        let _ = bar.key(Key::ArrowDown);
        let _ = bar.to(bar.centre("Recent")?);
        for _ in 0..40 {
            let _ = bar.step(vec![]);
        }
        let out = bar.to(bar.centre("One")?);
        assert!(
            bar.lit(&out).contains(&"One"),
            "{preset:?}: {:?}",
            bar.lit(&out)
        );
        let _ = bar.key(Key::Enter);
        assert_eq!(bar.ran.take(), ["One"], "{preset:?}: in the submenu");
    }
    Ok(())
}

/// While a key has opened a submenu, the row the pointer rests on in the menu below is not lit
/// beside the open submenu's row (one highlighted row, K225).
#[test]
fn a_resting_pointer_lights_nothing_beside_a_submenu_a_key_opened() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let bar = Bar::new(&q_menu(preset));
        bar.open(0);
        let _ = bar.to(bar.centre("Quit")?);
        let out = bar.key(Key::ArrowUp);
        assert_eq!(bar.lit(&out), ["Recent"], "{preset:?}");
        let out = bar.key(Key::ArrowRight);
        assert!(
            bar.shown().contains(&"One"),
            "{preset:?}: Right opens the submenu"
        );
        let lit = bar.lit(&out);
        assert!(!lit.contains(&"Quit"), "{preset:?}: {lit:?}");
    }
    Ok(())
}

/// Down moves the one highlight in the pass it comes in: no pass lights the row the pointer rests
/// on beside the one the focus has come to.
#[test]
fn down_moves_the_one_highlight_at_once() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let bar = Bar::new(&q_menu(preset));
        bar.open(0);
        let out = bar.to(bar.centre("Open")?);
        assert_eq!(bar.lit(&out), ["Open"], "{preset:?}");
        let mut seen = vec![bar.lit(&bar.step(pressed(Key::ArrowDown).events))];
        for _ in 0..4 {
            seen.push(bar.lit(&bar.step(vec![])));
        }
        assert!(
            seen.iter().all(|lit| lit.len() <= 1),
            "{preset:?}: {seen:?}"
        );
        assert_eq!(seen.last().map(Vec::as_slice), Some(&["Recent"][..]));
    }
    Ok(())
}

/// From right to left Left opens a submenu and Right closes it, back on its row (K246; QMenu
/// swaps the two keys where the layout is mirrored).
#[test]
fn right_to_left_left_opens_a_submenu_and_right_closes_it() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let rtl = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
    let bar = Bar::on(rtl, false);
    bar.open(0);
    let _ = bar.key(Key::ArrowDown);
    let _ = bar.key(Key::ArrowDown);
    let _ = bar.key(Key::ArrowLeft);
    assert!(
        bar.shown().contains(&"One"),
        "Left opens: {:?}",
        bar.shown()
    );
    let first = bar.rows.borrow()[1].1.has_focus();
    assert!(first, "its first row has the focus");
    let out = bar.key(Key::ArrowRight);
    assert_eq!(bar.shown(), FILE, "Right closes it");
    assert_eq!(bar.lit(&out), ["Recent"], "back on its row");
    Ok(())
}

/// From right to left the bar's keys go by the titles' places on a plain row: Left opens the menu
/// whose title stands to the left, Right the one to the right, round the ends; Right on the row of
/// a submenu, the way back from right to left, does not go into it but to the menu to the right
/// (K246). egui's bar lays its titles from the left here: File, Edit, View.
#[test]
fn right_to_left_the_bar_s_keys_go_by_the_titles_places() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let rtl = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
    let bar = Bar::on(rtl, false);
    bar.open(0);
    let lefts: Vec<f32> = bar.titles.borrow().iter().map(|t| t.rect.left()).collect();
    assert!(
        lefts[0] < lefts[1] && lefts[1] < lefts[2],
        "the premise: File, Edit, View from the left, {lefts:?}"
    );
    let out = bar.key(Key::ArrowDown);
    assert_eq!(bar.lit(&out), ["Open"]);
    let out = bar.key(Key::ArrowRight);
    assert_eq!(bar.shown(), EDIT, "Right on a plain row");
    assert_eq!(bar.lit(&out), ["Cut"]);
    let out = bar.key(Key::ArrowLeft);
    assert_eq!(
        (bar.shown(), bar.lit(&out)),
        (FILE.to_vec(), vec!["Open"]),
        "Left on a plain row"
    );
    let out = bar.key(Key::ArrowLeft);
    assert_eq!(
        (bar.shown(), bar.lit(&out)),
        (vec!["Zoom"], vec!["Zoom"]),
        "Left round the end"
    );
    let out = bar.key(Key::ArrowRight);
    assert_eq!((bar.shown(), bar.lit(&out)), (FILE.to_vec(), vec!["Open"]));
    let out = bar.key(Key::ArrowDown);
    assert_eq!(bar.lit(&out), ["Recent"]);
    let out = bar.key(Key::ArrowRight);
    assert_eq!(
        (bar.shown(), bar.lit(&out)),
        (EDIT.to_vec(), vec!["Cut"]),
        "Right on the submenu's row"
    );
    Ok(())
}

/// Left into a menu whose rows are all disabled, which keeps the focus on a title, still goes on
/// to the next menu with the next key.
#[test]
fn a_menu_of_disabled_rows_is_passed_through() -> TestResult {
    let bar = Bar::on(installed(&NtTheme::preset(Preset::KdeBreeze)), true);
    bar.open(0);
    let _ = bar.key(Key::ArrowDown);
    let _ = bar.key(Key::ArrowLeft);
    assert_eq!(bar.shown(), ["About"]);
    let _ = bar.key(Key::ArrowLeft);
    assert_eq!(bar.shown(), ["Zoom"]);
    let _ = bar.key(Key::ArrowRight);
    assert_eq!(bar.shown(), ["About"]);
    let _ = bar.key(Key::ArrowRight);
    assert_eq!(bar.shown(), FILE);
    Ok(())
}

/// File's menu with its submenu open.
const FILE_RECENT: [&str; 6] = ["Open", "One", "Two", "Recent", "line", "Quit"];

/// Probe Q15, the keys in a menu a click opened (K573 to K578, K580), each run from File's
/// menu just opened with no row in focus, each key followed by the menu shown, its highlighted
/// rows and the row the key ran: Down and Up go to the first and the last row, round the ends,
/// past the separator and the disabled row, and leave a submenu closed (K573); Home and End go
/// to the first and the last row, Page Up and Page Down only from a row (K574); Right and Left
/// with no row in focus go to the next menu (K575); Right and Return on a submenu's row open it
/// with its first row in focus, Space does not, Left in it closes it alone (K576); Return runs
/// the row and closes every menu, with no row in focus it puts the focus on the first, Space
/// runs nothing (K577); Escape closes one menu at a time (K578); Alt alone (`ModifiersChanged`
/// and its press in one pass, its release and `ModifiersChanged` in the next) keeps the menus and the row in
/// focus, and the next Down moves on, in the menu and in a submenu (K579); a letter does nothing
/// (K580).
#[test]
fn the_keys_of_a_menu_a_click_opened_are_qmenu_s() -> TestResult {
    use Key::{
        AltLeft as Alt, ArrowDown as D, ArrowLeft as L, ArrowRight as R, ArrowUp as U, End, Enter,
        Escape, Home, PageDown, PageUp, Space,
    };
    type Step = (
        Key,
        &'static [&'static str],
        &'static [&'static str],
        &'static [&'static str],
    );
    const F: &[&str] = &FILE;
    const S: &[&str] = &FILE_RECENT;
    const E: &[&str] = &EDIT;
    const NONE: &[&str] = &[];
    let runs: [(&str, &[Step]); 19] = [
        (
            "Down",
            &[
                (D, F, &["Open"], NONE),
                (D, F, &["Recent"], NONE),
                (D, F, &["Quit"], NONE),
                (D, F, &["Open"], NONE),
            ],
        ),
        (
            "Up",
            &[
                (U, F, &["Quit"], NONE),
                (U, F, &["Recent"], NONE),
                (U, F, &["Open"], NONE),
                (U, F, &["Quit"], NONE),
            ],
        ),
        (
            "disabled",
            &[
                (R, E, &["Cut"], NONE),
                (D, E, &["Paste"], NONE),
                (D, E, &["Cut"], NONE),
                (U, E, &["Paste"], NONE),
                (U, E, &["Cut"], NONE),
            ],
        ),
        ("Left", &[(L, &["Zoom"], &["Zoom"], NONE)]),
        (
            "Home and End",
            &[(End, F, &["Quit"], NONE), (Home, F, &["Open"], NONE)],
        ),
        (
            "pages",
            &[(PageDown, F, NONE, NONE), (PageUp, F, NONE, NONE)],
        ),
        (
            "from a row",
            &[
                (D, F, &["Open"], NONE),
                (D, F, &["Recent"], NONE),
                (Home, F, &["Open"], NONE),
                (End, F, &["Quit"], NONE),
                (PageUp, F, &["Open"], NONE),
                (PageDown, F, &["Quit"], NONE),
            ],
        ),
        (
            "submenu",
            &[
                (D, F, &["Open"], NONE),
                (D, F, &["Recent"], NONE),
                (R, S, &["One", "Recent"], NONE),
                (D, S, &["Two", "Recent"], NONE),
                (D, S, &["One", "Recent"], NONE),
                (End, S, &["Two", "Recent"], NONE),
                (PageUp, S, &["One", "Recent"], NONE),
                (L, F, &["Recent"], NONE),
            ],
        ),
        (
            "out of a submenu",
            &[
                (D, F, &["Open"], NONE),
                (D, F, &["Recent"], NONE),
                (R, S, &["One", "Recent"], NONE),
                (R, E, &["Cut"], NONE),
            ],
        ),
        (
            "Return on a submenu",
            &[
                (D, F, &["Open"], NONE),
                (D, F, &["Recent"], NONE),
                (Space, F, &["Recent"], NONE),
                (Enter, S, &["One", "Recent"], NONE),
                (Space, S, &["One", "Recent"], NONE),
                (Enter, NONE, NONE, &["One"]),
                (R, NONE, NONE, NONE),
            ],
        ),
        (
            "Return",
            &[
                (D, F, &["Open"], NONE),
                (Space, F, &["Open"], NONE),
                (Enter, NONE, NONE, &["Open"]),
                (D, NONE, NONE, NONE),
            ],
        ),
        (
            "Return on none",
            &[(Enter, F, &["Open"], NONE), (Enter, NONE, NONE, &["Open"])],
        ),
        (
            "Escape",
            &[(Escape, NONE, NONE, NONE), (R, NONE, NONE, NONE)],
        ),
        (
            "Escape on a row",
            &[(D, F, &["Open"], NONE), (Escape, NONE, NONE, NONE)],
        ),
        (
            "Escape in a submenu",
            &[
                (D, F, &["Open"], NONE),
                (D, F, &["Recent"], NONE),
                (R, S, &["One", "Recent"], NONE),
                (Escape, F, &["Recent"], NONE),
                (D, F, &["Quit"], NONE),
                (Escape, NONE, NONE, NONE),
                (R, NONE, NONE, NONE),
            ],
        ),
        ("Alt", &[(Alt, F, NONE, NONE), (D, F, &["Open"], NONE)]),
        (
            "Alt on a row",
            &[
                (D, F, &["Open"], NONE),
                (Alt, F, &["Open"], NONE),
                (D, F, &["Recent"], NONE),
            ],
        ),
        (
            "Alt in a submenu",
            &[
                (D, F, &["Open"], NONE),
                (D, F, &["Recent"], NONE),
                (R, S, &["One", "Recent"], NONE),
                (Alt, S, &["One", "Recent"], NONE),
                (D, S, &["Two", "Recent"], NONE),
            ],
        ),
        (
            "letters",
            &[
                (Key::O, F, NONE, NONE),
                (D, F, &["Open"], NONE),
                (Key::Q, F, &["Open"], NONE),
                (Key::R, F, &["Open"], NONE),
            ],
        ),
    ];
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        for (run, steps) in runs {
            let bar = Bar::new(&q_menu(preset));
            bar.open(0);
            for (n, &(key, shown, lit, ran)) in steps.iter().enumerate() {
                let alt = |pressed, modifiers| egui::Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed,
                    repeat: false,
                    modifiers,
                };
                let (held, free) = (egui::Modifiers::ALT, egui::Modifiers::NONE);
                if key == Alt {
                    let changed = egui::Event::ModifiersChanged(held);
                    let _ = bar.step(vec![changed, alt(true, held)]);
                }
                let mut events = if key == Alt {
                    vec![alt(false, free), egui::Event::ModifiersChanged(free)]
                } else {
                    pressed(key).events
                };
                if matches!(key, Key::O | Key::Q | Key::R) {
                    events.push(egui::Event::Text(format!("{key:?}").to_lowercase()));
                }
                let _ = bar.step(events);
                for _ in 0..3 {
                    let _ = bar.step(vec![]);
                }
                let out = bar.step(vec![]);
                let what = format!("{preset:?}, {run}, step {n}: {key:?}");
                assert_eq!(bar.shown(), shown, "{what}: shown");
                assert_eq!(bar.lit(&out), lit, "{what}: lit");
                assert_eq!(bar.ran.take(), ran, "{what}: ran");
            }
        }
    }
    Ok(())
}
