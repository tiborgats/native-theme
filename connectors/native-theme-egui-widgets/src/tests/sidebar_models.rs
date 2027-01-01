//! A side bar's keys and presses under the models of GTK, AppKit and WinUI (`sidebar.interaction`
//! `GtkListBox`, GN-83.19, `NsOutlineView`, F2I-3, and `WinUiNavigationView`, windows.md E45 to
//! E49).

use super::*;

use crate::sidebar::{Sidebar, SidebarItem};
use std::cell::{Cell, RefCell};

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
    high: f32,
    /// The items' rectangles and the view's, as the last pass laid them.
    rows: RefCell<Vec<egui::Rect>>,
    view: Cell<egui::Rect>,
    bar: Cell<Option<egui::Id>>,
    button: Cell<Option<egui::Id>>,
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
            high,
            rows: RefCell::new(Vec::new()),
            view: Cell::new(egui::Rect::NOTHING),
            bar: Cell::new(None),
            button: Cell::new(None),
        };
        window.settle(idle());
        window
    }

    fn pass(&self, input: egui::RawInput) {
        let _ = pass(&self.ctx, input, |ui| {
            ui.set_max_width(200.0);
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
            if let Some(chosen) = shown.chosen {
                self.page.set(chosen);
            }
            let size = egui::vec2(200.0, self.high);
            self.view.set(egui::Rect::from_min_size(top, size));
            *self.rows.borrow_mut() = (0..PAGES.len())
                .filter_map(|index| ui.ctx().read_response(id.with(index)).map(|r| r.rect))
                .collect();
            self.bar.set(Some(shown.response.id));
            self.button.set(Some(ui.button("After").id));
        });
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

/// Each key from the page 3 with the page it leaves shown (GN-83.19; F2I-3.1, F2I-3.2; E45 to
/// E47). Were the keys not bound, each would leave the page 3; were GTK's Space a list's,
/// Ctrl+Down and Space would show the page 4; were WinUI's Down GTK's, it would show the page 4.
#[test]
fn each_key_selects_as_its_model_measured() {
    use egui::{Key, Modifiers};
    let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
    let cases: [(&str, &[(Key, Modifiers)], usize); 22] = [
        (GTK, &[(Key::ArrowDown, none)], 4),
        (GTK, &[(Key::ArrowUp, none)], 2),
        (GTK, &[(Key::ArrowDown, shift)], 4),
        (GTK, &[(Key::Home, none)], 0),
        (GTK, &[(Key::End, none)], 7),
        (GTK, &[(Key::ArrowDown, ctrl)], 3),
        (GTK, &[(Key::ArrowDown, ctrl), (Key::Space, none)], 3),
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
