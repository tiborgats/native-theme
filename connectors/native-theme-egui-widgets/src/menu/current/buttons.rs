//! The keys of a menu of egui's own buttons (`egui::Popup::menu`, `egui::Response::context_menu`)
//! open over a list, a table or a side bar that keeps the focus, as a `QMenu`'s (kde-more.md K573,
//! K574, K576, K577, K580, K1058, K1300). egui moves its focus into a menu from the widget it opened
//! from or from none (egui-0.38.1 `src/containers/menu.rs`, `MenuState::handle_keyboard`), not from a
//! view it lies over. Its buttons tell this crate nothing: they are found among the widgets the
//! menu's layer held, in two plugins' hooks, as no code of this crate runs in such a menu.

use native_theme_egui::egui::{self, Event, FocusDirection, Id, Key, LayerId, Order};

use super::{Drawn, behind, enter};
use crate::{keyboard, popups};

/// The keys left to egui's input while the focus is on a button of a submenu, which egui reads
/// itself.
const SUBMENU_KEYS: &[Key] = &[
    Key::ArrowDown,
    Key::ArrowUp,
    Key::ArrowRight,
    Key::Enter,
    Key::Escape,
    Key::ArrowLeft,
];

/// The same on a button of the menu itself: Left gives the focus to what the menu opened from in
/// egui's, and does nothing in a `QMenu` no bar has (K576).
const MENU_KEYS: &[Key] = &[
    Key::ArrowDown,
    Key::ArrowUp,
    Key::ArrowRight,
    Key::Enter,
    Key::Escape,
];

/// The keys left while the view has the focus: none but the one that closes the menu.
const VIEW_KEYS: &[Key] = &[Key::Escape];

/// The same in the menu of a bar's title, which goes to the next one by the sides
/// ([`super::Bar::way`]).
const BAR_KEYS: &[Key] = &[Key::Escape, Key::ArrowLeft, Key::ArrowRight];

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
    /// Whether egui's memory holds it open: a submenu is held by the menu it is in.
    first: bool,
    /// Its buttons that can be chosen, in their order.
    buttons: Vec<Id>,
    /// The active one: the one with the focus, else the one under the pointer (K1058).
    active: Option<usize>,
    /// Whether the view behind it has the focus.
    from_view: bool,
}

impl Menu {
    /// The menu under Qt's model with the focus on a view behind it or on one of its buttons; `None`
    /// where a row of this crate is in it, which reads the keys ([`super::menu_keys`]), and where a
    /// popup holds a widget that is dragged, a field or a slider, which has keys of its own.
    fn of(ctx: &egui::Context, pass: Pass) -> Option<Self> {
        let view = behind::view(ctx)?;
        if !popups::any_open(ctx) || Drawn::of(ctx).shown(ctx) || !crate::menu::q_menu_in(ctx) {
            return None;
        }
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
        let is_first = |id: Id| egui::Popup::is_id_open(ctx, id);
        let (id, buttons) = of_focus
            .or_else(|| {
                let mut menus = menus.iter();
                menus
                    .find(|(_, buttons)| buttons.iter().any(under_pointer))
                    .cloned()
            })
            .or_else(|| menus.iter().find(|(id, _)| is_first(*id)).cloned())?;
        let active = buttons
            .iter()
            .position(|button| *button == focused)
            .or_else(|| buttons.iter().position(under_pointer));
        Some(Self {
            id,
            first: is_first(id),
            buttons,
            active,
            from_view: focused == view,
        })
    }

    /// Whether it is the menu of a title of a bar.
    fn in_a_bar(&self, ctx: &egui::Context) -> bool {
        let drawn = Drawn::of(ctx);
        let mut titles = drawn.titles.iter().chain(&drawn.last_titles);
        titles.any(|title| title.with("popup") == self.id)
    }

    /// The keys it leaves to egui's input.
    fn keys(&self, ctx: &egui::Context) -> &'static [Key] {
        match (self.from_view, self.first) {
            (true, _) if self.in_a_bar(ctx) => BAR_KEYS,
            (true, _) => VIEW_KEYS,
            (false, true) => MENU_KEYS,
            (false, false) => SUBMENU_KEYS,
        }
    }
}

/// The open popups of the pass `pass` that hold a widget that can take the focus, each with those
/// widgets; `None` where one of them is dragged.
fn laid(ctx: &egui::Context, pass: Pass) -> Option<Vec<(Id, Vec<Id>)>> {
    ctx.viewport(|viewport| {
        let pass = match pass {
            Pass::This => &viewport.this_pass,
            Pass::Before => &viewport.prev_pass,
        };
        let mut menus = Vec::new();
        for id in pass.layers.values().flat_map(|layer| &layer.open_popups) {
            let mut buttons = Vec::new();
            for widget in pass.widgets.get_layer(LayerId::new(Order::Foreground, *id)) {
                if !widget.enabled || !widget.sense.is_focusable() {
                    continue;
                }
                if widget.sense.senses_drag() {
                    return None;
                }
                buttons.push(widget.id);
            }
            if !buttons.is_empty() {
                menus.push((*id, buttons));
            }
        }
        Some(menus)
    })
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
/// ([`own_keyboard`]) do in the menu. The button they come to takes the focus, and from there egui
/// moves it; Return over the lit button runs it, and Right opens the submenu it opens, as egui does
/// on the focused one. No letter does anything, as a `QMenu`'s whose entries have no mnemonic (K580),
/// and Space neither (K577).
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
        let lit = menu.active;
        if let Some(to) = moved(key, lit, menu.buttons.len()) {
            menu.active = Some(to);
        } else if lit.is_some() && key == Key::Enter {
            // egui clicks the focused button at it
            ctx.input_mut(|i| i.events.push(enter()));
        } else if lit.is_some() && key == Key::ArrowRight {
            ctx.memory_mut(|m| m.move_focus(FocusDirection::Right));
        } else {
            continue;
        }
        if let Some(button) = menu.active.and_then(|at| menu.buttons.get(at)) {
            ctx.memory_mut(|m| m.request_focus(*button));
        }
    }
}

/// At the end of a pass: the open menu has the keyboard of the next one, and neither the view nor the
/// application gets a key (K1300).
pub(super) fn own_keyboard(ctx: &egui::Context) {
    if let Some(menu) = Menu::of(ctx, Pass::This) {
        let layer = LayerId::new(Order::Foreground, menu.id);
        keyboard::own_all(ctx, layer, menu.keys(ctx));
    }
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
