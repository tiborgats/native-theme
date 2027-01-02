//! A list's keys and presses under GTK's and AppKit's models (`list.interaction` `GtkListBox`,
//! GN-29, GN-89's in `gtk`, and `NsTableView`, F2I-3; WinUI's in `win_ui`) and the focus a press
//! on a row takes (`list.takes_focus_at_press`).

mod gtk;
mod row_ring;
mod rows;
mod win_ui;

use super::*;

use crate::list::{List, ListOutput};
use crate::table::Selection;
use std::cell::{Cell, RefCell};

/// The rows of the list, by their texts.
const ROWS: [&str; 12] = [
    "Banana", "Apple", "Apricot", "Pear", "Cherry", "Date", "Elder", "Fig", "Grape", "Hazel",
    "Ivy", "Juniper",
];

const GTK: &str = "[widgets.list]\ninteraction = \"gtk_list_box\"\n";
const APP_KIT: &str = "[widgets.list]\ninteraction = \"ns_table_view\"\n";

fn text(row: usize) -> &'static str {
    ROWS.get(row).copied().unwrap_or_default()
}

/// A button "before", a list of [`ROWS`] and a button "after".
struct Window {
    ctx: egui::Context,
    mode: Option<Selection>,
    /// The row the application shows selected where the list keeps no selection.
    shown: Cell<Option<usize>>,
    /// The list's view's height.
    high: f32,
    out: RefCell<ListOutput>,
    /// The rows activated so far.
    activated: RefCell<Vec<usize>>,
    before: Cell<Option<egui::Id>>,
    after: Cell<Option<egui::Id>>,
    /// Whether a popup is open over the list.
    menu: Cell<bool>,
}

impl Window {
    /// Under `patch`, a case that states no model over a preset that states none.
    fn new(patch: &str, mode: Option<Selection>, high: f32) -> Self {
        let preset = if patch.contains("interaction") {
            Preset::Adwaita
        } else {
            Preset::Ios13
        };
        Self::of(&patched_theme(preset, patch), mode, high)
    }

    fn of(theme: &NtTheme, mode: Option<Selection>, high: f32) -> Self {
        let window = Self {
            ctx: installed_still(theme),
            mode,
            shown: Cell::new(None),
            high,
            out: RefCell::new(ListOutput::default()),
            activated: RefCell::default(),
            before: Cell::new(None),
            after: Cell::new(None),
            menu: Cell::new(false),
        };
        window.settle(idle());
        window
    }

    fn pass(&self, input: egui::RawInput) {
        let _ = self.drawn(input);
    }

    /// What a pass with `input` draws.
    fn drawn(&self, input: egui::RawInput) -> egui::FullOutput {
        pass(&self.ctx, input, |ui| {
            let before = ui.button("before");
            self.before.set(Some(before.id));
            if self.menu.get() {
                let open = Some(egui::SetOpenCommand::Bool(true));
                let _ = egui::Popup::from_response(&before)
                    .open_memory(open)
                    .show(|ui| ui.label("menu"));
            }
            let selected: Vec<usize> = self.shown.get().into_iter().collect();
            let mut list = List::new(ui)
                .height(self.high)
                .selected(&selected)
                .row_text(|row| text(row).to_owned());
            if let Some(mode) = self.mode {
                list = list.selection(mode);
            }
            let out = list.show(ROWS.len(), |ui, row| {
                ui.label(text(row));
            });
            if let Some((row, _)) = out.clicked {
                self.shown.set(Some(row));
            }
            self.activated.borrow_mut().extend(out.activated);
            *self.out.borrow_mut() = out;
            self.after.set(Some(ui.button("after").id));
        })
    }

    /// A pass with `input`, then three idle ones.
    fn settle(&self, input: egui::RawInput) {
        self.pass(input);
        for _ in 0..3 {
            self.pass(idle());
        }
    }

    /// `input` with `held`, which the next pass lets go.
    fn with(&self, held: egui::Modifiers, mut input: egui::RawInput) {
        for event in &mut input.events {
            if let egui::Event::Key { modifiers, .. }
            | egui::Event::PointerButton { modifiers, .. } = event
            {
                *modifiers = held;
            }
        }
        let changed = egui::Event::ModifiersChanged;
        input.events.insert(0, changed(held));
        self.pass(input);
        let mut input = idle();
        input.events.push(changed(egui::Modifiers::NONE));
        self.settle(input);
    }

    fn row(&self, row: usize) -> Result<egui::Rect, String> {
        let out = self.out.borrow();
        let laid = out.rows.iter().find(|(index, _)| *index == row);
        laid.map(|(_, response)| response.rect)
            .ok_or_else(|| format!("row {row} not laid"))
    }

    fn click(&self, row: usize, held: egui::Modifiers) -> TestResult {
        let at = self.row(row)?.center();
        self.with(held, pointer(at, true));
        self.with(held, pointer(at, false));
        Ok(())
    }

    fn typed(&self, text: &str, time: f64) {
        let mut input = at(time);
        input.events.push(egui::Event::Text(text.to_owned()));
        self.pass(input);
    }

    fn selected(&self) -> Vec<usize> {
        self.out.borrow().selected.clone()
    }

    fn focused(&self) -> Option<egui::Id> {
        self.ctx.memory(egui::Memory::focused)
    }

    /// Whether a row of the list holds the focus.
    fn in_list(&self) -> bool {
        let out = self.out.borrow();
        out.rows.iter().any(|(_, response)| response.has_focus())
    }
}

/// A press of `key` with `held`, and its release in a pass after it.
fn tapped(window: &Window, held: egui::Modifiers, key: egui::Key) {
    window.with(held, pressed(key));
    let mut input = pressed(key);
    for event in &mut input.events {
        if let egui::Event::Key { pressed, .. } = event {
            *pressed = false;
        }
    }
    window.settle(input);
}

/// Each key from the row 4, clicked before, with the row it leaves selected (GN-29; F2I-3.1,
/// F2I-3.2). Without the models' arms every key leaves the row 4, or none, selected.
#[test]
fn each_key_selects_as_its_model_measured() -> TestResult {
    use egui::{Key, Modifiers};
    let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
    for (model, key, held, want) in [
        (GTK, Key::ArrowDown, none, 5),
        (GTK, Key::ArrowUp, none, 3),
        (GTK, Key::ArrowDown, shift, 5),
        (GTK, Key::ArrowDown, ctrl, 4),
        (GTK, Key::Home, none, 0),
        (GTK, Key::End, none, 11),
        (GTK, Key::ArrowLeft, none, 4),
        (GTK, Key::ArrowRight, none, 4),
        (APP_KIT, Key::ArrowDown, none, 5),
        (APP_KIT, Key::ArrowUp, none, 3),
        (APP_KIT, Key::End, none, 4),
    ] {
        let window = Window::new(model, Some(Selection::Row), 480.0);
        window.click(4, none)?;
        assert_eq!(window.selected(), [4], "{model}: the click");
        window.with(held, pressed(key));
        assert_eq!(window.selected(), [want], "{model}: {key:?} with {held:?}");
    }
    Ok(())
}

/// GN-29: Ctrl+Down moves the focus alone, and Space selects the row it went to. Were Ctrl's
/// move not kept, Space would select the row 4 again.
#[test]
fn space_selects_the_row_ctrl_moved_the_focus_to() -> TestResult {
    let window = Window::new(GTK, Some(Selection::Row), 480.0);
    window.click(4, egui::Modifiers::NONE)?;
    window.with(egui::Modifiers::CTRL, pressed(egui::Key::ArrowDown));
    assert_eq!(window.selected(), [4]);
    window.settle(pressed(egui::Key::Space));
    assert_eq!(window.selected(), [5]);
    Ok(())
}

/// GN-29: a page down goes on, selecting, and a page up back. Without the arm the page keys
/// leave the row 0 selected.
#[test]
fn a_page_moves_and_selects_under_gtk() -> TestResult {
    let window = Window::new(GTK, Some(Selection::Row), 200.0);
    window.click(0, egui::Modifiers::NONE)?;
    window.settle(pressed(egui::Key::PageDown));
    let down = window.selected();
    assert!(
        down.first().is_some_and(|row| *row > 1),
        "a page down: {down:?}"
    );
    window.settle(pressed(egui::Key::PageUp));
    assert_eq!(window.selected(), [0], "a page up");
    Ok(())
}

/// F2I-3.2: End shows the last row and leaves the selection. Without the arm the last row stays
/// out of view.
#[test]
fn end_scrolls_an_app_kit_list_and_leaves_its_selection() -> TestResult {
    let window = Window::new(APP_KIT, Some(Selection::Row), 120.0);
    window.click(0, egui::Modifiers::NONE)?;
    assert!(window.row(11).is_err(), "the last row is out of view");
    window.settle(pressed(egui::Key::End));
    assert!(window.row(11).is_ok(), "the last row is in view");
    assert_eq!(window.selected(), [0]);
    Ok(())
}

/// The letters of a word select the first row that begins with them (F2I-3.3), however long after
/// each other they come, and a letter no row goes on with begins anew; so does the first after a
/// key the list does not use, after a press and after the focus has left the list. No row
/// measured what GNOME's do. Were the letters not looked up, the row 4 would stay; were the word
/// ended by the time, the "r" would leave the row 1, and were it not ended by the key, the press
/// or the focus, the last "p" would find Apple again.
#[test]
fn letters_select_the_row_they_begin() -> TestResult {
    let window = Window::new(APP_KIT, Some(Selection::Row), 480.0);
    window.click(4, egui::Modifiers::NONE)?;
    for (text, time, want) in [
        ("a", 10.0, 1),
        ("p", 10.2, 1),
        ("r", 15.0, 2),
        ("p", 15.1, 3),
    ] {
        window.typed(text, time);
        assert_eq!(window.selected(), [want], "{text} at {time}");
    }
    type End = fn(&Window) -> TestResult;
    let ends: [(&str, End); 3] = [
        ("F5", |window| {
            window.settle(pressed(egui::Key::F5));
            Ok(())
        }),
        ("a press", |window| window.click(0, egui::Modifiers::NONE)),
        ("the focus leaving", |window| {
            let before = window.before.get().ok_or("no button")?;
            window.ctx.memory_mut(|m| m.request_focus(before));
            window.settle(idle());
            window.settle(pressed(egui::Key::Tab));
            Ok(())
        }),
    ];
    for (what, end) in ends {
        let window = Window::new(APP_KIT, Some(Selection::Row), 480.0);
        window.click(4, egui::Modifiers::NONE)?;
        window.typed("a", 10.0);
        window.typed("p", 10.1);
        assert_eq!(window.selected(), [1], "{what}");
        end(&window)?;
        assert!(window.in_list(), "{what}");
        // after the passes `end` took, each a sixtieth of a second of egui's own
        window.typed("p", 11.0);
        assert_eq!(window.selected(), [3], "{what}");
    }
    let window = Window::new(GTK, Some(Selection::Row), 480.0);
    window.click(4, egui::Modifiers::NONE)?;
    window.typed("a", 10.0);
    assert_eq!(window.selected(), [4], "GTK's");
    Ok(())
}

/// A list whose selection the application keeps hears a key's choice as a click, and the keys
/// start from the row it shows selected. Were that row not known, the first Down would go to the
/// row 0.
#[test]
fn the_keys_start_from_the_row_the_application_selected() {
    for model in [GTK, APP_KIT] {
        let window = Window::new(model, None, 480.0);
        window.shown.set(Some(6));
        window.settle(idle());
        // Tab from the button before the list
        if let Some(before) = window.before.get() {
            window.ctx.memory_mut(|memory| memory.request_focus(before));
        }
        window.settle(idle());
        window.settle(pressed(egui::Key::Tab));
        assert!(window.in_list(), "{model}: Tab goes into the list");
        window.settle(pressed(egui::Key::ArrowDown));
        assert_eq!(window.shown.get(), Some(7), "{model}");
        // and out of it, in one step (F2F-1.1), on GNOME with Ctrl (GN-89.7)
        let held = if model == GTK {
            egui::Modifiers::CTRL
        } else {
            egui::Modifiers::NONE
        };
        window.with(held, pressed(egui::Key::Tab));
        assert_eq!(window.focused(), window.after.get(), "{model}: Tab leaves");
    }
}

/// The left button chooses at its release under GTK's model (GN-29), at the press under
/// AppKit's (MAC-57.22), and with Command and Shift where AppKit's list keeps several (F2I-3.4). Were GTK's
/// arm AppKit's, its row would be selected with the button down.
#[test]
fn a_press_chooses_when_its_model_does() -> TestResult {
    for (model, at_press) in [(GTK, vec![]), (APP_KIT, vec![4])] {
        let window = Window::new(model, Some(Selection::Row), 480.0);
        let at = window.row(4)?.center();
        window.settle(pointer(at, true));
        assert_eq!(window.selected(), at_press, "{model}: the press");
        window.settle(pointer(at, false));
        assert_eq!(window.selected(), [4], "{model}: the release");
        assert!(window.in_list(), "{model}: the focus");
    }
    for (held, want) in [
        (egui::Modifiers::COMMAND, vec![2, 5]),
        (egui::Modifiers::SHIFT, vec![2, 3, 4, 5]),
    ] {
        let window = Window::new(APP_KIT, Some(Selection::Rows), 480.0);
        window.click(2, egui::Modifiers::NONE)?;
        window.click(5, held)?;
        assert_eq!(window.selected(), want, "{held:?}");
    }
    Ok(())
}

/// `list.selects_at_press` beats the model's own moment both ways (MAC-57.22): `true` selects at
/// the press under GTK's model and WinUI's, `false` at the release under AppKit's, the focus
/// still coming at the press where the theme says so, the row selected before kept while the
/// button is held and where it is let go on another row; macOS 27 states it and macOS 26 does
/// not. Were the field not read, each model would select at its own moment.
#[test]
fn the_theme_states_when_a_press_selects() -> TestResult {
    let stated = |model: &str, at_press: bool| format!("{model}selects_at_press = {at_press}\n");
    let win_ui = "[widgets.list]\ninteraction = \"win_ui_list_view\"\n";
    let taken = format!("{APP_KIT}takes_focus_at_press = true\n");
    let of = |theme: &NtTheme| Window::of(theme, Some(Selection::Row), 480.0);
    let patched = |patch: &str| of(&patched_theme(Preset::Adwaita, patch));
    for (what, window, at_press) in [
        ("GTK's, at the press", patched(&stated(GTK, true)), true),
        ("GTK's, at the release", patched(&stated(GTK, false)), false),
        ("WinUI's", patched(&stated(win_ui, true)), true),
        ("AppKit's, true", patched(&stated(&taken, true)), true),
        ("AppKit's, false", patched(&stated(&taken, false)), false),
        ("macOS 26", of(&NtTheme::preset(Preset::MacosTahoe)), true),
        (
            "macOS 27",
            of(&NtTheme::preset(Preset::MacosGoldenGate)),
            false,
        ),
    ] {
        window.click(2, egui::Modifiers::NONE)?;
        assert_eq!(window.selected(), [2], "{what}: a click");
        let (at, other) = (window.row(4)?.center(), window.row(6)?.center());
        if let Some(before) = window.before.get() {
            window.ctx.memory_mut(|m| m.request_focus(before));
        }
        window.settle(idle());
        window.settle(pointer(at, true));
        let held = if at_press { 4 } else { 2 };
        assert_eq!(window.selected(), [held], "{what}: the press");
        if what.starts_with("AppKit's") || what.starts_with("macOS") {
            assert!(window.in_list(), "{what}: the focus at the press");
        }
        window.settle(pointer(at, false));
        assert_eq!(window.selected(), [4], "{what}: the release");
        window.settle(pointer(other, true));
        window.settle(pointer(at, false));
        let left = if at_press { 6 } else { 4 };
        assert_eq!(window.selected(), [left], "{what}: let go elsewhere");
    }
    Ok(())
}

/// `list.takes_focus_at_press`: a press on a row gives the list the focus where `true`, leaves
/// it with the widget that has it where `false`, laid before the list or after it, and is egui's
/// own where the theme states nothing, which takes it from that widget and gives it to none; it
/// selects in each. Without the field the first two read as the third.
#[test]
fn a_press_takes_the_focus_as_the_theme_states() -> TestResult {
    for stated in [Some(true), Some(false), None] {
        for first in [true, false] {
            let patch = stated.map_or_else(String::new, |takes| {
                format!("[widgets.list]\ntakes_focus_at_press = {takes}\n")
            });
            let window = Window::new(&patch, None, 480.0);
            let button = if first {
                window.before.get()
            } else {
                window.after.get()
            };
            if let Some(button) = button {
                window.ctx.memory_mut(|memory| memory.request_focus(button));
            }
            window.settle(idle());
            assert_eq!(window.focused(), button, "the button has the focus");
            window.click(4, egui::Modifiers::NONE)?;
            assert_eq!(window.shown.get(), Some(4), "{stated:?}: the row");
            match stated {
                Some(true) => assert!(window.in_list(), "true"),
                Some(false) => assert_eq!(window.focused(), button, "false, {first}"),
                None => assert_eq!(window.focused(), None, "unstated"),
            }
        }
    }
    Ok(())
}

/// GN-27, GN-84.8: a popup open over the list has the keys, and the list behind it none. Were the
/// list to take them, Down would select the row 5.
#[test]
fn an_open_popup_has_the_keys_of_the_list_behind_it() -> TestResult {
    for model in [GTK, APP_KIT] {
        let window = Window::new(model, Some(Selection::Row), 480.0);
        window.click(4, egui::Modifiers::NONE)?;
        window.menu.set(true);
        window.settle(idle());
        assert!(egui::Popup::is_any_open(&window.ctx) && window.in_list());
        window.settle(pressed(egui::Key::ArrowDown));
        assert_eq!(window.selected(), [4], "{model}");
    }
    Ok(())
}

/// A theme that states no model binds no key and keeps no selection, as before.
#[test]
fn a_silent_theme_binds_no_key() -> TestResult {
    let window = Window::new("", Some(Selection::Row), 480.0);
    window.click(4, egui::Modifiers::NONE)?;
    assert!(!window.out.borrow().keeps_selection);
    assert!(!window.in_list());
    for key in [egui::Key::ArrowDown, egui::Key::End, egui::Key::Home] {
        window.settle(pressed(key));
        assert_eq!(window.shown.get(), Some(4), "{key:?}");
    }
    Ok(())
}
