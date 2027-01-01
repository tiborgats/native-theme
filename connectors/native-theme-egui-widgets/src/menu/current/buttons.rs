//! The keys of a menu of egui's own buttons (`egui::Popup::menu`, `egui::Response::context_menu`)
//! open over a list, a table or a side bar that keeps the focus, as a `QMenu`'s (kde-more.md K573,
//! K574 to K578, K580, K1058, K1300). egui moves its focus into a menu from the widget it opened
//! from or from none (egui-0.38.1 `src/containers/menu.rs`, `MenuState::handle_keyboard`), not from a
//! view it lies over. Its buttons tell this crate nothing: they are found among the widgets the
//! menu's layer held, in two plugins' hooks, as no code of this crate runs in such a menu. So none of
//! its keys is in the input; egui is told where they move its focus (`egui::Memory::move_focus`).

use native_theme_egui::egui::containers::menu::{MenuState, SubMenu as EguiSubMenu};
use native_theme_egui::egui::{self, Event, FocusDirection, Id, Key, LayerId, Order};

use super::{Drawn, Opened, behind};
use crate::{keyboard, popups};

/// The keys its bar reads, as it lays the title of the menu ([`super::Bar::way`]).
const BAR_KEYS: &[Key] = &[Key::ArrowLeft, Key::ArrowRight];

/// Which pass the menu is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pass {
    This,
    Before,
}

/// The open menu of egui's own buttons the keys are in.
#[derive(Clone, Debug, PartialEq)]
struct Menu {
    /// Its popup's id.
    id: Id,
    /// For a submenu the menu it opened from and its button there.
    opener: Option<(Id, Id)>,
    /// Its buttons that can be chosen, in their order.
    buttons: Vec<Id>,
    /// The active one: the one with the focus, else the one under the pointer (K1058).
    active: Option<usize>,
    /// Whether the view behind it has the focus.
    from_view: bool,
    /// Whether it is the menu of a title of a bar, or one opened from that.
    in_a_bar: bool,
    /// The menu of its chain that egui's memory holds open.
    held: Option<Id>,
}

impl Menu {
    /// The menu under Qt's model with the focus on a view behind it or on one of its buttons; `None`
    /// where a row of this crate is in it, which reads the keys ([`super::menu_keys`]), and where a
    /// popup holds a widget that is dragged, a field or a slider, which has keys of its own.
    fn of(ctx: &egui::Context, pass: Pass) -> Option<Self> {
        let view = of_buttons(ctx)?;
        let menus = laid(ctx, pass)?;
        let focused = ctx.memory(|m| m.focused())?;
        let of_focus = menus
            .iter()
            .find(|(_, buttons)| buttons.contains(&focused))
            .cloned();
        if of_focus.is_none() && focused != view {
            return None;
        }
        let under_pointer = |button: &Id| ctx.read_response(*button).is_some_and(|r| r.hovered());
        let mut ids = menus.iter().map(|(id, _)| *id);
        let held = ids.find(|id| egui::Popup::is_id_open(ctx, *id));
        let (id, buttons) = of_focus
            .or_else(|| {
                let mut menus = menus.iter();
                menus
                    .find(|(_, buttons)| buttons.iter().any(under_pointer))
                    .cloned()
            })
            .or_else(|| menus.iter().find(|(id, _)| held == Some(*id)).cloned())?;
        let active = buttons
            .iter()
            .position(|button| *button == focused)
            .or_else(|| buttons.iter().position(under_pointer));
        let opener = menus.iter().find_map(|(menu, buttons)| {
            let mut buttons = buttons.iter();
            let button = buttons.find(|button| EguiSubMenu::id_from_widget_id(**button) == id)?;
            Some((*menu, *button))
        });
        let in_a_bar = held.is_some_and(|held| Drawn::of(ctx).in_a_bar(held));
        Some(Self {
            id,
            opener,
            buttons,
            active,
            from_view: focused == view,
            in_a_bar,
            held,
        })
    }

    /// Its active button.
    fn lit(&self) -> Option<Id> {
        let at = self.active?;
        self.buttons.get(at).copied()
    }

    /// Does what `key` does in it. An arrow from a button is egui's move of the focus, which closes
    /// the submenu of a button it leaves.
    fn press(&mut self, ctx: &egui::Context, key: Key) {
        let way = match key {
            Key::ArrowDown if !self.from_view => FocusDirection::Down,
            Key::ArrowUp if !self.from_view => FocusDirection::Up,
            Key::ArrowRight if self.active.is_some() => FocusDirection::Right,
            // from a button of the menu itself egui gives the focus to what the menu opened from, and
            // a `QMenu` no bar has does nothing (K576)
            Key::ArrowLeft if !self.from_view && self.opener.is_some() => FocusDirection::Left,
            _ => FocusDirection::None,
        };
        if way != FocusDirection::None {
            ctx.memory_mut(|m| m.move_focus(way));
        } else if let Some(to) = moved(key, self.active, self.buttons.len()) {
            self.active = Some(to);
        } else if let Some(button) = self.lit().filter(|_| key == Key::Enter) {
            ctx.input_mut(|i| i.events.push(keyboard::click_on(button)));
        } else {
            return;
        }
        if let Some(button) = self.lit() {
            ctx.memory_mut(|m| m.request_focus(button));
        }
    }

    /// Closes it at `escape`, a press of Escape: a submenu alone, the button it opened from taking the
    /// focus (K578), but where the pointer lies on that button, at which egui would open it again,
    /// with the menus it is opened from, as egui does. A menu the application itself holds open closes
    /// by egui's own reading of the key alone.
    fn close(&self, ctx: &egui::Context, escape: Event) {
        let at = ctx.input(|i| i.pointer.hover_pos());
        let pointed = |button: Id| {
            let laid = ctx.read_response(button);
            laid.zip(at)
                .is_some_and(|(laid, at)| laid.rect.contains(at))
        };
        if let Some((menu, button)) = self.opener.filter(|(_, button)| !pointed(*button)) {
            MenuState::from_id(ctx, menu, |state| state.open_item = None);
            ctx.memory_mut(|m| m.request_focus(button));
            return;
        }
        if let Some(button) = self.lit() {
            ctx.memory_mut(|m| m.surrender_focus(button));
        }
        match self.held {
            Some(menu) => egui::Popup::close_id(ctx, menu),
            None => ctx.input_mut(|i| i.events.push(escape)),
        }
    }
}

/// The view behind the open menus of egui's own buttons, where Qt's model is theirs and no row of this
/// crate is in one.
fn of_buttons(ctx: &egui::Context) -> Option<Id> {
    let view = behind::view(ctx)?;
    let of_rows = Drawn::of(ctx).shown(ctx);
    (popups::any_open(ctx) && !of_rows && crate::menu::q_menu_in(ctx)).then_some(view)
}

/// The open popups of the pass `pass` that may be menus ([`popups::no_menu`]) and hold a widget that
/// could take the focus, each with those of them that can be chosen; `None` where one of them is
/// dragged.
fn laid(ctx: &egui::Context, pass: Pass) -> Option<Vec<(Id, Vec<Id>)>> {
    let popups = ctx.viewport(|viewport| {
        let pass = match pass {
            Pass::This => &viewport.this_pass,
            Pass::Before => &viewport.prev_pass,
        };
        let mut popups = Vec::new();
        for id in pass.layers.values().flat_map(|layer| &layer.open_popups) {
            let layer = LayerId::new(Order::Foreground, *id);
            let widgets = pass.widgets.get_layer(layer);
            let widgets = widgets.filter(|widget| widget.sense.is_focusable());
            let widgets = widgets.map(|w| (w.id, w.enabled, w.sense.senses_drag()));
            popups.push((*id, widgets.collect::<Vec<_>>()));
        }
        popups
    });
    let mut menus = Vec::new();
    for (id, widgets) in popups {
        if widgets.is_empty() || !popups::may_be_a_menu(ctx, id) {
            continue;
        }
        if widgets.iter().any(|(_, _, dragged)| *dragged) {
            return None;
        }
        let chosen = widgets.iter().filter(|(_, enabled, _)| *enabled);
        menus.push((id, chosen.map(|(id, ..)| *id).collect()));
    }
    Some(menus)
}

/// Where `key` moves the active button of a menu of `count`, `active` now: Down and Up round the
/// ends, from none to the first and the last (K573), Home and End to them, and so the page keys, from
/// a button alone (K574); Return with none active to the first, running nothing (K577). `None` where
/// it moves none.
fn moved(key: Key, active: Option<usize>, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match (key, active) {
        (Key::ArrowDown, Some(at)) if at < last => Some(at.saturating_add(1)),
        (Key::ArrowDown | Key::Home, _) | (Key::Enter, None) => Some(0),
        (Key::ArrowUp, Some(at)) if at > 0 => Some(at.saturating_sub(1)),
        (Key::ArrowUp | Key::End, _) => Some(last),
        (Key::PageUp, Some(_)) => Some(0),
        (Key::PageDown, Some(_)) => Some(last),
        _ => None,
    }
}

/// At the start of a pass, before the menu is laid: what the keys taken out of its input
/// ([`own_keyboard`]) do in the menu. The button they come to takes the focus; Return over the lit
/// button runs it, and Right opens the submenu it opens. No letter does anything, as a `QMenu`'s whose
/// entries have no mnemonic (K580), and Space neither (K577).
pub(super) fn keys(ctx: &egui::Context) {
    let Some(mut menu) = Menu::of(ctx, Pass::Before) else {
        return;
    };
    for event in keyboard::dropped(ctx) {
        let Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } = event
        else {
            continue;
        };
        if modifiers.any() {
            continue;
        }
        if key == Key::Escape {
            menu.close(ctx, event);
            return;
        }
        menu.press(ctx, key);
    }
    // the sides go to the bar, which goes from the button with the focus (K575)
    let sides = |i: &egui::InputState| BAR_KEYS.iter().any(|key| i.key_pressed(*key));
    if let Some(button) = menu.lit().filter(|_| menu.from_view && menu.in_a_bar)
        && keyboard::given(ctx, || ctx.input(sides))
    {
        ctx.memory_mut(|m| m.request_focus(button));
    }
}

/// At the end of a pass: the open menu has the keyboard of the next one, and neither the view nor the
/// application gets a key (K1300). The first button of a menu a key opened from another title of its
/// bar takes the focus (K171, K575).
pub(super) fn own_keyboard(ctx: &egui::Context) {
    let key = Opened::key(ctx);
    let waited = ctx.data(|d| d.get_temp::<Opened>(key));
    if let Some(opened) = waited.filter(|_| of_buttons(ctx).is_some()) {
        let first = laid(ctx, Pass::This).and_then(|menus| {
            let (_, buttons) = menus.iter().find(|(id, _)| *id == opened.menu())?;
            buttons.first().copied()
        });
        if let Some(first) = first.filter(|_| super::first(ctx, opened.menu())) {
            ctx.memory_mut(|m| m.request_focus(first));
            ctx.request_repaint();
        }
    }
    if let Some(menu) = Menu::of(ctx, Pass::This) {
        let layer = LayerId::new(Order::Foreground, menu.id);
        let keys = if menu.in_a_bar { BAR_KEYS } else { &[] };
        keyboard::own_all(ctx, layer, keys);
    }
}

/// The button with the focus in an open menu of egui's own buttons over a view, and that menu.
pub(in crate::menu) fn on_button(ctx: &egui::Context) -> Option<(Id, Id)> {
    let menu = Menu::of(ctx, Pass::Before).filter(|menu| !menu.from_view)?;
    Some((menu.id, menu.lit()?))
}

/// Whether the submenu of `button` in `menu` is open, as where the Right of this pass has opened it.
pub(in crate::menu) fn is_entered(ctx: &egui::Context, (menu, button): (Id, Id)) -> bool {
    let open = MenuState::from_id(ctx, menu, |state| state.open_item);
    open == Some(EguiSubMenu::id_from_widget_id(button))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// K573, K574, K577: the keys' ways in a menu of three, from none active, from each end and
    /// from the middle.
    #[test]
    fn the_keys_move_as_a_qmenus() {
        for (key, none, first, middle, last) in [
            (Key::ArrowDown, Some(0), Some(1), Some(2), Some(0)),
            (Key::ArrowUp, Some(2), Some(2), Some(0), Some(1)),
            (Key::Home, Some(0), Some(0), Some(0), Some(0)),
            (Key::End, Some(2), Some(2), Some(2), Some(2)),
            (Key::PageUp, None, Some(0), Some(0), Some(0)),
            (Key::PageDown, None, Some(2), Some(2), Some(2)),
            (Key::Enter, Some(0), None, None, None),
            (Key::Space, None, None, None, None),
            (Key::A, None, None, None, None),
        ] {
            let ways = [None, Some(0), Some(1), Some(2)].map(|active| moved(key, active, 3));
            assert_eq!(ways, [none, first, middle, last], "{key:?}");
        }
        assert_eq!(moved(Key::ArrowDown, None, 0), None, "no button");
    }
}
