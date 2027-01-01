//! Where a bar title's menu opens, `menu_bar.menu_offset` (kde-more.md K810).

use super::*;

use native_theme_egui::egui::containers::menu::MenuConfig;
use native_theme_egui::native_theme::Direction;

use crate::menu::{BarTitle, Item};

/// A bar of two titles driven pass by pass, its first at the reading direction's start.
struct TwoTitles {
    ctx: egui::Context,
    time: f64,
    titles: Vec<egui::Response>,
    /// The two stand in no `egui::MenuBar`.
    loose: bool,
}

impl TwoTitles {
    fn of(theme: &NtTheme, direction: Direction) -> Self {
        let atlas = atlas_of(theme, |c| c.with_direction(direction));
        let mut bar = Self {
            ctx: installed_atlas(&atlas),
            time: 0.0,
            titles: Vec::new(),
            loose: false,
        };
        bar.pass(vec![], direction);
        bar
    }

    fn pass(&mut self, events: Vec<egui::Event>, direction: Direction) {
        self.time += 0.25;
        let mut titles = Vec::new();
        let input = egui::RawInput {
            events,
            ..at(self.time)
        };
        let layout = match direction {
            Direction::Rtl => egui::Layout::right_to_left(egui::Align::Center),
            _ => egui::Layout::left_to_right(egui::Align::Center),
        };
        let _ = pass(&self.ctx, input, |ui| {
            titles.clear();
            let style =
                native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
            let mut row = |ui: &mut egui::Ui| {
                ui.with_layout(layout, |ui| {
                    for name in ["File", "Edit"] {
                        let (title, _) = BarTitle::new(name).show(ui, |ui| {
                            ui.add(Item::new("A longer row than its title"));
                        });
                        titles.push(title);
                    }
                });
            };
            if self.loose {
                row(ui);
                return;
            }
            egui::MenuBar::new()
                .config(MenuConfig::new().style(style))
                .ui(ui, row);
        });
        self.titles = titles;
    }

    /// Opens the first title's menu by a click.
    fn open(&mut self, direction: Direction) {
        self.open_at(0, direction);
    }

    /// Opens the menu of the title `at` by a click.
    fn open_at(&mut self, at: usize, direction: Direction) {
        let pos = self.titles[at].rect.center();
        for pressed in [true, false] {
            let button = egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.pass(vec![egui::Event::PointerMoved(pos), button], direction);
        }
        for _ in 0..3 {
            self.pass(vec![], direction);
        }
    }

    /// The title `at` and its menu, where that is open.
    fn menu(&self, at: usize) -> Option<(egui::Rect, egui::Rect)> {
        let title = &self.titles[at];
        let id = egui::Popup::default_response_id(title);
        let open = egui::Popup::is_id_open(&self.ctx, id);
        let menu = self.ctx.memory(|m| m.area_rect(id));
        Some(title.rect).zip(menu).filter(|_| open)
    }
}

fn offset(offset: &str) -> NtTheme {
    patched_theme(
        Preset::KdeBreeze,
        &format!("[widgets.menu_bar]\nmenu_offset = {offset}\n"),
    )
}

/// Without its reader the menu would stand under the title's left edge in every case; from right
/// to left it is mirrored, K810's menu with its right edge on the title's. The second title's: the
/// first stands at the screen's edge, past which egui opens no menu.
#[test]
fn a_titles_menu_stands_at_the_stated_offset() -> TestResult {
    for (theme, x, y) in [
        (offset("[5.0, 3.0]"), 5.0, 3.0),
        (offset("[-2.0, -1.0]"), -2.0, -1.0),
        (NtTheme::preset(Preset::KdeBreeze), 0.0, 0.0),
    ] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let mut bar = TwoTitles::of(&theme, direction);
            bar.open_at(1, direction);
            let (title, menu) = bar.menu(1).ok_or("no menu")?;
            let across = if direction == Direction::Rtl {
                title.right() - menu.right()
            } else {
                menu.left() - title.left()
            };
            let case = format!("{direction:?} [{x}, {y}]: {title:?} {menu:?}");
            assert!((across - x).abs() < 0.5, "{case}");
            assert!((menu.top() - title.bottom() - y).abs() < 0.5, "{case}");
        }
    }
    Ok(())
}

/// A theme that states no offset keeps egui's place, under the title from its left edge.
#[test]
fn an_unstated_offset_is_eguis_place() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    assert_eq!(light(&theme).menu_bar.menu_offset, None, "the premise");
    let mut bar = TwoTitles::of(&theme, Direction::Ltr);
    bar.open(Direction::Ltr);
    let (title, menu) = bar.menu(0).ok_or("no menu")?;
    assert!(
        (menu.left_top() - title.left_bottom()).length() < 0.5,
        "{title:?} {menu:?}"
    );
    Ok(())
}

/// Two titles in no bar open at a click alone, as egui's menu buttons; taken for a bar's, the
/// second would open under the pointer while the first one's menu is open.
#[test]
fn titles_in_no_bar_do_not_open_at_the_pointer() {
    for offset in ["[5.0, 3.0]", "[0.0, 0.0]"] {
        let theme = patched_theme(
            Preset::Adwaita,
            &format!("[widgets.menu_bar]\nmenu_offset = {offset}\n"),
        );
        let mut bar = TwoTitles::of(&theme, Direction::Ltr);
        bar.loose = true;
        bar.pass(vec![], Direction::Ltr);
        bar.open(Direction::Ltr);
        assert!(bar.menu(0).is_some() && bar.menu(1).is_none(), "{offset}");
        let next = bar.titles[1].rect.center();
        bar.pass(vec![egui::Event::PointerMoved(next)], Direction::Ltr);
        for _ in 0..3 {
            bar.pass(vec![], Direction::Ltr);
        }
        assert!(bar.menu(0).is_some() && bar.menu(1).is_none(), "{offset}");
    }
}

/// A menu at a stated offset is still one of its bar: without the bar's record of its open menu
/// the pointer on the other title would open nothing.
#[test]
fn the_pointer_goes_on_to_the_next_title() {
    for theme in [offset("[5.0, 3.0]"), NtTheme::preset(Preset::KdeBreeze)] {
        let mut bar = TwoTitles::of(&theme, Direction::Ltr);
        bar.open(Direction::Ltr);
        assert!(bar.menu(0).is_some() && bar.menu(1).is_none());
        let next = bar.titles[1].rect.center();
        bar.pass(vec![egui::Event::PointerMoved(next)], Direction::Ltr);
        for _ in 0..3 {
            bar.pass(vec![], Direction::Ltr);
        }
        assert!(bar.menu(0).is_none() && bar.menu(1).is_some());
    }
}
