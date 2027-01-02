//! A side bar's keys and presses under the models of GTK, AppKit and WinUI (`sidebar.interaction`
//! `GtkListBox`, GN-83.19, `NsOutlineView`, F2I-3, and `WinUiNavigationView`, windows.md E45 to
//! E49).

use super::*;

use crate::sidebar::{Sidebar, SidebarItem};
use std::cell::{Cell, RefCell};

mod item_ring;

/// The items of the side bar.
const PAGES: [&str; 8] = [
    "General",
    "Network",
    "Display",
    "Sound",
    "Notifications",
    "Nearby",
    "Power",
    "Users",
];

const GTK: &str = "[widgets.sidebar]\ninteraction = \"gtk_list_box\"\n";
const APP_KIT: &str = "[widgets.sidebar]\ninteraction = \"ns_outline_view\"\n";
const WIN_UI: &str = "[widgets.sidebar]\ninteraction = \"win_ui_navigation_view\"\n";

/// A side bar of [`PAGES`] in a view `high`, whose application shows the page it tells chosen,
/// and a button after it.
struct Window {
    ctx: egui::Context,
    page: Cell<usize>,
    /// Whether the application stays on its page whatever is chosen.
    stays: Cell<bool>,
    high: f32,
    /// The items' rectangles and the view's, as the last pass laid them.
    rows: RefCell<Vec<egui::Rect>>,
    view: Cell<egui::Rect>,
    bar: Cell<Option<egui::Id>>,
    button: Cell<Option<egui::Id>>,
    /// Whether a button stands before the side bar, and that button.
    led: Cell<bool>,
    before: Cell<Option<egui::Id>>,
    /// The items activated so far, and those whose menu was asked for, with the point.
    activated: RefCell<Vec<usize>>,
    menus: RefCell<Vec<(usize, egui::Pos2)>>,
}

impl Window {
    /// Under kde-breeze's look with the model `patch` states.
    fn new(patch: &str, high: f32) -> Self {
        Self::of(&patched_theme(Preset::KdeBreeze, patch), high)
    }

    fn of(theme: &NtTheme, high: f32) -> Self {
        let window = Self {
            ctx: installed_still(theme),
            page: Cell::new(3),
            stays: Cell::new(false),
            high,
            rows: RefCell::new(Vec::new()),
            view: Cell::new(egui::Rect::NOTHING),
            bar: Cell::new(None),
            button: Cell::new(None),
            led: Cell::new(false),
            before: Cell::new(None),
            activated: RefCell::default(),
            menus: RefCell::default(),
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
            ui.set_max_width(200.0);
            if self.led.get() {
                self.before.set(Some(ui.button("Before").id));
            }
            let id = ui.make_persistent_id(egui::IdSalt::new("pages"));
            let area = egui::ScrollArea::vertical()
                .max_height(self.high)
                .min_scrolled_height(self.high);
            let mut side = Sidebar::new("pages").view(area);
            for (index, page) in PAGES.into_iter().enumerate() {
                let shown = self.page.get() == index;
                side = side.item(SidebarItem::new(page).selected(shown));
            }
            let top = ui.cursor().min;
            let shown = side.show(ui);
            if let Some(chosen) = shown.chosen.filter(|_| !self.stays.get()) {
                self.page.set(chosen);
            }
            self.activated.borrow_mut().extend(shown.activated);
            self.menus.borrow_mut().extend(shown.menu_item);
            let size = egui::vec2(200.0, self.high);
            self.view.set(egui::Rect::from_min_size(top, size));
            *self.rows.borrow_mut() = (0..PAGES.len())
                .filter_map(|index| ui.ctx().read_response(id.with(index)).map(|r| r.rect))
                .collect();
            self.bar.set(Some(shown.response.id));
            self.button.set(Some(ui.button("After").id));
        })
    }

    /// A pass with `input`, then three idle ones.
    fn settle(&self, input: egui::RawInput) {
        self.pass(input);
        for _ in 0..3 {
            self.pass(idle());
        }
    }

    fn key(&self, key: egui::Key, held: egui::Modifiers) {
        let mut input = pressed(key);
        for event in &mut input.events {
            if let egui::Event::Key { modifiers, .. } = event {
                *modifiers = held;
            }
        }
        self.settle(input);
    }

    /// Lets go `key`, whose next press egui reads as a repeat before.
    fn release(&self, key: egui::Key) {
        let mut input = pressed(key);
        for event in &mut input.events {
            if let egui::Event::Key { pressed, .. } = event {
                *pressed = false;
            }
        }
        self.settle(input);
    }

    fn row(&self, row: usize) -> Result<egui::Rect, String> {
        let rows = self.rows.borrow();
        rows.get(row)
            .copied()
            .ok_or_else(|| format!("item {row} not laid"))
    }

    /// Gives the side bar the focus.
    fn focus(&self) {
        if let Some(bar) = self.bar.get() {
            self.ctx.memory_mut(|memory| memory.request_focus(bar));
        }
        self.settle(idle());
    }

    fn focused(&self) -> Option<egui::Id> {
        self.ctx.memory(egui::Memory::focused)
    }
}

/// Each key from the page 3 with the page it leaves shown (GN-83.19, GN-89.13; F2I-3.1, F2I-3.2;
/// E45 to E47). Were the keys not bound, each would leave the page 3; were WinUI's Down GTK's, it
/// would show the page 4.
#[test]
fn each_key_selects_as_its_model_measured() {
    use egui::{Key, Modifiers};
    let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
    type Case<'a> = (&'a str, &'a [(Key, Modifiers)], usize);
    let cases: [Case<'_>; 25] = [
        (GTK, &[(Key::ArrowDown, none)], 4),
        (GTK, &[(Key::ArrowUp, none)], 2),
        (GTK, &[(Key::ArrowDown, shift)], 4),
        (GTK, &[(Key::Home, none)], 0),
        (GTK, &[(Key::End, none)], 7),
        (GTK, &[(Key::ArrowDown, ctrl)], 3),
        (GTK, &[(Key::Home, ctrl), (Key::Space, none)], 0),
        (GTK, &[(Key::End, ctrl), (Key::Space, none)], 7),
        (GTK, &[(Key::ArrowDown, ctrl), (Key::Space, shift)], 3),
        (GTK, &[(Key::ArrowDown, ctrl), (Key::Space, none)], 4),
        (GTK, &[(Key::ArrowDown, ctrl), (Key::Space, ctrl)], 4),
        (GTK, &[(Key::ArrowDown, ctrl), (Key::Enter, none)], 4),
        (APP_KIT, &[(Key::ArrowDown, none)], 4),
        (APP_KIT, &[(Key::ArrowUp, none)], 2),
        (APP_KIT, &[(Key::End, none)], 3),
        (WIN_UI, &[(Key::ArrowDown, none)], 3),
        (WIN_UI, &[(Key::ArrowUp, none)], 3),
        (WIN_UI, &[(Key::Home, none)], 3),
        (WIN_UI, &[(Key::End, none)], 3),
        (WIN_UI, &[(Key::ArrowDown, none), (Key::Enter, none)], 4),
        (WIN_UI, &[(Key::ArrowUp, none), (Key::Space, none)], 2),
        (WIN_UI, &[(Key::Home, none), (Key::Enter, none)], 0),
        (WIN_UI, &[(Key::End, none), (Key::Enter, none)], 7),
        (
            WIN_UI,
            &[(Key::End, none), (Key::ArrowDown, none), (Key::Enter, none)],
            7,
        ),
        (WIN_UI, &[(Key::PageDown, none), (Key::Enter, none)], 3),
    ];
    for (model, keys, want) in cases {
        let window = Window::new(model, 400.0);
        window.focus();
        for &(key, held) in keys {
            window.key(key, held);
        }
        assert_eq!(window.page.get(), want, "{model}: {keys:?}");
        assert_eq!(window.focused(), window.bar.get(), "{model}: {keys:?}");
        // one stop (GN-83.19, F2F-1.1, E49)
        window.key(Key::Tab, none);
        assert_eq!(window.focused(), window.button.get(), "{model}: Tab");
    }
}

/// GN-89.13: a moving key past an end gives the focus to the control after GTK's side bar or
/// before it and leaves the page, from where Tab comes back to the selected item. KDE's page list
/// stays. Without the arm the side bar would keep the focus.
#[test]
fn a_key_past_an_end_leaves_gtks_side_bar() {
    use egui::{Key, Modifiers};
    const KDE: &str = "[widgets.sidebar]\ninteraction = \"k_page_view\"\n";
    for (key, page, back) in [
        (Key::ArrowDown, 7, false),
        (Key::PageDown, 7, false),
        (Key::ArrowUp, 0, true),
        (Key::PageUp, 0, true),
    ] {
        for model in [GTK, KDE] {
            let window = Window::new(model, 400.0);
            window.led.set(true);
            window.page.set(page);
            window.settle(idle());
            window.focus();
            window.key(key, Modifiers::NONE);
            let beside = if back {
                window.before.get()
            } else {
                window.button.get()
            };
            let want = if model == GTK {
                beside
            } else {
                window.bar.get()
            };
            assert_eq!(window.focused(), want, "{model}: {key:?}");
            assert_eq!(window.page.get(), page, "{model}: {key:?}");
        }
    }
    let window = Window::new(GTK, 400.0);
    window.focus();
    window.key(Key::ArrowDown, Modifiers::CTRL);
    window.key(Key::Tab, Modifiers::NONE);
    window.key(Key::Tab, Modifiers::SHIFT);
    assert_eq!(window.focused(), window.bar.get(), "Shift+Tab comes back");
    window.key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(window.page.get(), 4, "from the selected item");
}

/// GN-89.13, GN-89.14: Space, Ctrl+Space and Enter activate an unselected item they select and
/// nothing on the selected one, and a click activates its item, the selected one again. Without
/// the arm none is told. Held, the key activates once, for an application too that stays on its
/// page; were each repeat a press, it would be told four times.
#[test]
fn what_selects_an_item_of_gtks_side_bar_activates_it() -> TestResult {
    use egui::{Key, Modifiers};
    let (none, ctrl) = (Modifiers::NONE, Modifiers::CTRL);
    for (key, held) in [(Key::Space, none), (Key::Space, ctrl), (Key::Enter, none)] {
        let window = Window::new(GTK, 400.0);
        window.focus();
        window.key(key, held);
        assert!(window.activated.borrow().is_empty(), "{key:?}, {held:?}");
        window.release(key);
        window.key(Key::ArrowDown, ctrl);
        window.key(key, held);
        assert_eq!(*window.activated.borrow(), [4], "{key:?}, {held:?}");

        let window = Window::new(GTK, 400.0);
        window.stays.set(true);
        window.focus();
        window.key(Key::ArrowDown, ctrl);
        for _ in 0..4 {
            window.key(key, held);
        }
        assert_eq!(*window.activated.borrow(), [4], "{key:?}, {held:?}, held");
    }
    let window = Window::new(GTK, 400.0);
    let at = window.row(1)?.center();
    for _ in 0..2 {
        window.settle(pointer(at, true));
        window.settle(pointer(at, false));
    }
    assert_eq!(*window.activated.borrow(), [1, 1]);
    Ok(())
}

/// GN-89.14: the secondary button asks for the pressed item's menu at its press, at the pointer,
/// and the Menu key and Shift+F10 for the selected item's, the focus being on another; none of
/// them selects, and the secondary button gives no focus. Were the keys' item the focused one, it
/// would be the page 4's.
#[test]
fn gtks_side_bar_asks_for_an_items_menu() -> TestResult {
    use egui::{Key, Modifiers};
    let window = Window::new(GTK, 400.0);
    let at = window.row(5)?.center();
    let mut input = pointer(at, true);
    for event in &mut input.events {
        if let egui::Event::PointerButton { button, .. } = event {
            *button = egui::PointerButton::Secondary;
        }
    }
    window.pass(input);
    assert_eq!(*window.menus.borrow(), [(5, at)], "the press");
    window.settle(idle());
    assert_ne!(window.focused(), window.bar.get(), "no focus");
    window.focus();
    window.key(Key::ArrowDown, Modifiers::CTRL);
    for (key, held) in [(Key::Menu, Modifiers::NONE), (Key::F10, Modifiers::SHIFT)] {
        window.menus.borrow_mut().clear();
        window.key(key, held);
        let menus = window.menus.borrow();
        let (item, point) = menus.first().copied().ok_or("no menu")?;
        assert!(item == 3 && window.row(3)?.contains(point), "{key:?}");
    }
    assert_eq!(window.page.get(), 3);
    Ok(())
}

/// F2I-3.2: End shows the last item and leaves the page; without the arm it stays out of view.
#[test]
fn end_scrolls_an_app_kit_side_bar() -> TestResult {
    let window = Window::new(APP_KIT, 100.0);
    window.focus();
    let in_view = |window: &Window| -> Result<bool, String> {
        Ok(window.row(7)?.bottom() <= window.view.get().bottom() + 1.0)
    };
    assert!(!in_view(&window)?, "the last item is out of view");
    window.key(egui::Key::End, egui::Modifiers::NONE);
    assert!(in_view(&window)?, "the last item is in view");
    assert_eq!(window.page.get(), 3);
    Ok(())
}

/// The letters of a word show the first page beginning with them (F2I-3.3), however long after
/// each other they come; one no page goes on with begins anew, and so does the first after a key
/// the side bar does not use, and after the focus has left it. Were each read alone, the o would
/// find none and Network stay shown; were the word not ended, the "a" would show Nearby.
#[test]
fn letters_show_the_page_they_begin() {
    let typed = |window: &Window, text: &str, time: f64| {
        let mut input = at(time);
        input.events.push(egui::Event::Text(text.to_owned()));
        window.pass(input);
    };
    let window = Window::new(APP_KIT, 400.0);
    window.focus();
    for (text, time, want) in [("n", 10.0, 1), ("o", 14.0, 4), ("u", 14.1, 7)] {
        typed(&window, text, time);
        assert_eq!(window.page.get(), want, "{text} at {time}");
    }
    for by_key in [true, false] {
        let window = Window::new(APP_KIT, 400.0);
        window.focus();
        typed(&window, "n", 10.0);
        typed(&window, "e", 10.1);
        assert_eq!(window.page.get(), 1);
        if by_key {
            window.key(egui::Key::F5, egui::Modifiers::NONE);
        } else {
            window.ctx.memory_mut(|m| {
                if let Some(button) = window.button.get() {
                    m.request_focus(button);
                }
            });
            window.settle(idle());
            window.focus();
        }
        typed(&window, "a", 10.2);
        assert_eq!(window.page.get(), 1, "by a key: {by_key}");
    }
}

/// The left button shows its page at the release under GTK's model (GN-29) and WinUI's (E48) and
/// at the press under AppKit's (MAC-57.22), and the side bar then has the focus; the right one
/// shows none.
#[test]
fn a_press_chooses_when_its_model_does() -> TestResult {
    for (model, at_press) in [(GTK, 3), (APP_KIT, 1), (WIN_UI, 3)] {
        let window = Window::new(model, 400.0);
        let at = window.row(1)?.center();
        window.settle(pointer(at, true));
        assert_eq!(window.page.get(), at_press, "{model}: the press");
        window.settle(pointer(at, false));
        assert_eq!(window.page.get(), 1, "{model}: the release");
        assert_eq!(window.focused(), window.bar.get(), "{model}: the focus");
        let at = window.row(5)?.center();
        for down in [true, false] {
            let mut input = pointer(at, down);
            for event in &mut input.events {
                if let egui::Event::PointerButton { button, .. } = event {
                    *button = egui::PointerButton::Secondary;
                }
            }
            window.settle(input);
        }
        assert_eq!(window.page.get(), 1, "{model}: the right button");
    }
    Ok(())
}

/// `sidebar.selects_at_press` beats the model's own moment both ways (MAC-57.22): `true` shows the
/// page at the press under GTK's model, `false` at the release under AppKit's and where no model
/// is stated, the page shown before kept while the button is held and where it is let go on
/// another item; macOS 27 states it and macOS 26 does not. Were the field not read, each model
/// would show it at its own moment.
#[test]
fn the_theme_states_when_a_press_chooses() -> TestResult {
    let patched = |model: &str, at_press: bool| {
        let model = if model.is_empty() {
            "[widgets.sidebar]\n"
        } else {
            model
        };
        let patch = format!("{model}selects_at_press = {at_press}\n");
        patched_theme(Preset::Ios13, &patch)
    };
    for (what, theme, at_press) in [
        ("GTK's, true", patched(GTK, true), true),
        ("GTK's, false", patched(GTK, false), false),
        ("AppKit's, true", patched(APP_KIT, true), true),
        ("AppKit's, false", patched(APP_KIT, false), false),
        ("none, false", patched("", false), false),
        ("macOS 26", NtTheme::preset(Preset::MacosTahoe), true),
        ("macOS 27", NtTheme::preset(Preset::MacosGoldenGate), false),
    ] {
        let window = Window::of(&theme, 400.0);
        let (at, other) = (window.row(1)?.center(), window.row(5)?.center());
        window.settle(pointer(at, true));
        let held = if at_press { 1 } else { 3 };
        assert_eq!(window.page.get(), held, "{what}: the press");
        window.settle(pointer(at, false));
        assert_eq!(window.page.get(), 1, "{what}: the release");
        window.settle(pointer(other, true));
        window.settle(pointer(at, false));
        let left = if at_press { 5 } else { 1 };
        assert_eq!(window.page.get(), left, "{what}: let go elsewhere");
    }
    Ok(())
}

/// A held item is drawn as at rest where the theme states `selects_at_press` `false`, whatever it
/// states for a pressed one. Were the field not read, the held item would be red.
#[test]
fn a_held_item_is_drawn_as_at_rest_where_the_release_chooses() -> TestResult {
    for at_press in [true, false] {
        let patch = format!(
            "{APP_KIT}selects_at_press = {at_press}\n\
             [[widgets.sidebar.rules]]\nstates = [\"pressed\"]\nitem.fill = \"#ff0000\"\n"
        );
        let window = Window::of(&patched_theme(Preset::KdeBreeze, &patch), 400.0);
        let at = window.row(5)?.center();
        window.settle(pointer(at, true));
        let drawn: Vec<egui::Color32> = rects(&window.drawn(idle()))
            .into_iter()
            .map(|rect| rect.fill)
            .collect();
        let red = egui::Color32::from_rgb(255, 0, 0);
        assert_eq!(drawn.contains(&red), at_press, "{at_press}: {drawn:?}");
    }
    Ok(())
}

/// GN-83.22: an item shown in part is shown whole at once after its click under GTK's model.
/// Without the wait's start it stays in part.
#[test]
fn an_item_in_part_is_shown_whole_at_gtks_click() -> TestResult {
    let window = Window::new(GTK, 100.0);
    let view = window.view.get();
    let rows = window.rows.borrow().clone();
    let cut = rows
        .iter()
        .position(|row| row.top() < view.bottom() && row.bottom() > view.bottom() + 1.0)
        .ok_or("no item in part")?;
    let top = window.row(cut)?.top();
    let at = egui::pos2(window.row(cut)?.center().x, top + 1.0);
    window.settle(pointer(at, true));
    window.settle(pointer(at, false));
    // the scroll may be an animated one
    for _ in 0..30 {
        window.pass(idle());
    }
    assert_eq!(window.page.get(), cut, "the click");
    assert!(
        window.row(cut)?.bottom() <= view.bottom() + 1.0,
        "the item is shown whole"
    );
    Ok(())
}

/// E108: with no item selected Tab goes to the first item of WinUI's pane and Shift+Tab to the
/// last, whichever had the focus before, and shows none. Were the item before kept, the second
/// Enter would show the page 2.
#[test]
fn tab_into_a_win_ui_side_bar_of_none_selected() {
    use egui::{Key, Modifiers};
    const NONE: usize = usize::MAX;
    let window = Window::new(WIN_UI, 400.0);
    for (button_first, held, want) in [
        (false, Modifiers::NONE, 1),
        (true, Modifiers::SHIFT, PAGES.len() - 1),
    ] {
        window.page.set(NONE);
        let from = window.button.get().filter(|_| button_first);
        window.ctx.memory_mut(|m| match from {
            Some(button) => m.request_focus(button),
            None => m.stop_text_input(),
        });
        window.settle(idle());
        window.key(Key::Tab, held);
        assert_eq!(window.focused(), window.bar.get(), "{held:?}");
        assert_eq!(window.page.get(), NONE, "{held:?}");
        window.key(Key::ArrowDown, Modifiers::NONE);
        window.key(Key::Enter, Modifiers::NONE);
        assert_eq!(window.page.get(), want, "{held:?}");
        // held on, the next one would be a repeat, which selects nothing (E46)
        window.release(Key::Enter);
    }
}

/// A theme that states no model binds no key and gives no focus at a press, as before.
#[test]
fn a_silent_theme_binds_no_key() -> TestResult {
    let window = Window::of(&NtTheme::preset(Preset::Ios13), 400.0);
    for key in [egui::Key::ArrowDown, egui::Key::End, egui::Key::Home] {
        window.focus();
        window.key(key, egui::Modifiers::NONE);
        assert_eq!(window.page.get(), 3, "{key:?}");
    }
    if let Some(bar) = window.bar.get() {
        window.ctx.memory_mut(|memory| memory.surrender_focus(bar));
    }
    window.settle(idle());
    let at = window.row(1)?.center();
    window.settle(pointer(at, true));
    assert_eq!(window.page.get(), 1, "the press");
    window.settle(pointer(at, false));
    assert_ne!(window.focused(), window.bar.get(), "no focus");
    Ok(())
}
