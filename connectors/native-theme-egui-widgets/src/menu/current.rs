//! The one highlighted row of a menu, which the pointer and the keys share ([`state`]), and the
//! way of the keys from a menu of a bar to the next ([`Bar`]), as `QMenu` and `QMenuBar` have
//! them (qtbase v6.12.1, qmenu.cpp and qmenubar.cpp). egui highlights a row for the pointer and
//! one for the focus, and its Left and Right leave no menu of a bar
//! (egui-0.38.0 `src/containers/menu.rs`, `MenuState::handle_keyboard`).

use native_theme_egui::egui::containers::menu::{MenuState, find_menu_root};
use native_theme_egui::egui::{self, Id, Key};
use native_theme_egui::native_theme::WidgetState;

/// The row that has the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Focused {
    row: Id,
    /// The menu it is in, by its popup's id.
    menu: Id,
    /// Whether it opens a submenu.
    submenu: bool,
}

fn focused_key() -> Id {
    Id::unique("native_theme_egui_widgets::menu::focused")
}

/// The pass in which the focus left a row of the menu `menu` for the pointer.
fn left_key(menu: Id) -> Id {
    menu.with("native_theme_egui_widgets::menu::focus_left")
}

/// The menu whose first row takes the focus as it shows, and the pass that asked for it.
fn first_key() -> Id {
    Id::unique("native_theme_egui_widgets::menu::first")
}

/// How many passes a menu is waited for to show.
const PATIENCE: u64 = 8;

/// The state the row `id` of the menu of `ui`, of a `submenu` or not, is drawn in this pass,
/// where its own is `state`. While a row of the menu has the focus the pointer highlights none
/// before it moves; moving, it takes the focus to the row it comes to, and away where it is on
/// no row or has left the menu. A menu none of whose rows has the focus leaves it where it is: a
/// text field keeps it while the pointer is in a menu that acts on it.
pub(super) fn state(ui: &egui::Ui, id: Id, submenu: bool, state: WidgetState) -> WidgetState {
    let ctx = ui.ctx();
    let menu = find_menu_root(ui).unique_id;
    let now = ctx.cumulative_pass_nr();
    let focus = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    if state.contains(WidgetState::DISABLED) {
        return state;
    }
    if !ui.is_sizing_pass() && first(ctx, menu, now) {
        ctx.memory_mut(|m| m.request_focus(id));
    }
    let hovered = state.contains(WidgetState::HOVER);
    let moved = ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
    if state.intersects(focus) {
        if moved && !hovered && pointer_in(ui) {
            ctx.memory_mut(|m| m.surrender_focus(id));
            ui.data_mut(|d| d.insert_temp(left_key(menu), now));
            return state.difference(focus);
        }
        let row = Focused {
            row: id,
            menu,
            submenu,
        };
        ui.data_mut(|d| d.insert_temp(focused_key(), row));
        return state;
    }
    if !hovered {
        return state;
    }
    let left = ui.data(|d| d.get_temp::<u64>(left_key(menu))) == Some(now);
    if !left && !focused_row(ui).is_some_and(|row| row.menu == menu) {
        return state;
    }
    if moved {
        ctx.memory_mut(|m| m.request_focus(id));
        return state;
    }
    state.difference(WidgetState::HOVER)
}

/// Whether the first row of `menu` is to take the focus in the pass `now`; asked once.
fn first(ctx: &egui::Context, menu: Id, now: u64) -> bool {
    ctx.data_mut(|d| {
        let wanted = d.get_temp::<(Id, u64)>(first_key());
        let wanted = wanted.filter(|(id, _)| *id == menu);
        if wanted.is_some() {
            d.remove::<(Id, u64)>(first_key());
        }
        wanted.is_some_and(|(_, pass)| now <= pass.saturating_add(PATIENCE))
    })
}

/// The row of a menu that has the focus.
fn focused_row(ui: &egui::Ui) -> Option<Focused> {
    let focused = ui.memory(|m| m.focused())?;
    ui.data(|d| d.get_temp::<Focused>(focused_key()))
        .filter(|row| row.row == focused)
}

/// Whether the pointer, which has moved in this pass, is or was in the menu of `ui`.
fn pointer_in(ui: &egui::Ui) -> bool {
    let (at, delta) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.delta()));
    at.is_some_and(|at| {
        [at, egui::pos2(at.x - delta.x, at.y - delta.y)]
            .into_iter()
            .any(|at| ui.ctx().layer_id_at(at) == Some(ui.layer_id()))
    })
}

/// The way of the keys along the titles of a bar.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bar {
    id: Id,
}

/// A title of a bar: its menu's popup and where its middle is across.
type Place = (Id, f32);

/// The titles of a bar that can be opened, of a pass and of the one before.
#[derive(Clone, Debug, Default)]
struct Titles {
    pass: u64,
    this: Vec<Place>,
    last: Vec<Place>,
}

/// Where Left or Right goes from the open menu of a title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Left,
    Right,
}

impl Bar {
    /// The bar whose titles `ui` adds. After a key has opened a menu of it, a pointer that rests
    /// on another title opens none: egui opens the menu of the title under the pointer while
    /// another of the bar is open, which it knows by a value kept at the id
    /// `egui_menu_bar_open_menu` of the bar.
    pub(super) fn of(ui: &egui::Ui) -> Self {
        let id = find_menu_root(ui).unique_id;
        let bar = Self { id };
        let moved = ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO || i.pointer.any_click());
        ui.data_mut(|d| {
            if moved {
                d.remove::<bool>(bar.by_key());
            } else if d.get_temp::<bool>(bar.by_key()).is_some() {
                d.remove::<Id>(id.with("egui_menu_bar_open_menu"));
            }
        });
        bar
    }

    /// Where it is kept that a key has opened a menu.
    fn by_key(self) -> Id {
        self.id.with("native_theme_egui_widgets::menu::by_key")
    }

    /// Where a key of this pass goes from the menu `popup` of the title `title`, which is open
    /// and not yet drawn: Right unless the row of a submenu has the focus, Left from a row of the
    /// menu itself. With no row in focus both go where no submenu is open. `None` for any other
    /// focus, as a text field's in the menu.
    pub(super) fn way(ui: &egui::Ui, title: Id, popup: Id) -> Option<Way> {
        let ctx = ui.ctx();
        let pressed = |way| {
            ui.input(|i| {
                i.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::Key { key, pressed: true, modifiers, .. }
                            if *key == way && !modifiers.any()
                    )
                })
            })
        };
        let way = if pressed(Key::ArrowRight) {
            Way::Right
        } else if pressed(Key::ArrowLeft) {
            Way::Left
        } else {
            return None;
        };
        let submenu = |menu| MenuState::from_id(ctx, menu, |state| state.open_item);
        let focused = ui.memory(|m| m.focused());
        let goes = if focused.is_none_or(|id| id == title) {
            submenu(popup).is_none()
        } else {
            let row = focused_row(ui)?;
            let mut menu = Some(popup);
            while menu.is_some_and(|menu| menu != row.menu) && way == Way::Right {
                menu = menu.and_then(submenu);
            }
            menu == Some(row.menu) && !(row.submenu && way == Way::Right)
        };
        goes.then_some(way)
    }

    /// Says that the title whose menu is `popup` is at `rect` in this pass, and can be opened
    /// where `enabled`.
    pub(super) fn title(self, ui: &egui::Ui, popup: Id, rect: egui::Rect, enabled: bool) {
        let pass = ui.ctx().cumulative_pass_nr();
        ui.data_mut(|d| {
            let titles = d.get_temp_mut_or_default::<Titles>(self.id);
            if titles.pass != pass {
                titles.pass = pass;
                titles.last = std::mem::take(&mut titles.this);
            }
            if enabled {
                titles.this.push((popup, rect.center().x));
            }
        });
    }

    /// Opens the menu next to the open one `popup` on the side of `way`, round the end, its
    /// first row to take the focus.
    pub(super) fn go(self, ui: &egui::Ui, popup: Id, way: Way) {
        let ctx = ui.ctx();
        let mut titles = ui
            .data(|d| d.get_temp::<Titles>(self.id))
            .unwrap_or_default()
            .last;
        titles.sort_by(|(_, a), (_, b)| a.total_cmp(b));
        if way == Way::Left {
            titles.reverse();
        }
        let after = titles.iter().skip_while(|(id, _)| *id != popup).nth(1);
        let Some((next, _)) = after.or(titles.first()).filter(|(id, _)| *id != popup) else {
            return;
        };
        egui::Popup::open_id(ctx, *next);
        let pass = ctx.cumulative_pass_nr();
        ui.data_mut(|d| {
            d.insert_temp(self.by_key(), true);
            d.insert_temp(first_key(), (*next, pass));
        });
        ctx.request_repaint();
    }
}
