//! What a menu of GTK's (`menu.interaction` `GtkPopoverMenu`, GN-89.15 to GN-89.20) does that
//! neither egui's nor the other models' does: the keys beside the arrows, the highlight that goes
//! with the pointer, the buttons that run a row and the press that closes the menu on what opened
//! it.

use native_theme_egui::egui::response::Flags;
use native_theme_egui::egui::{self, Event, FocusDirection, Id, Key, PointerButton};
use native_theme_egui::native_theme::WidgetState;

use super::walked::Model;

/// Where the last of `keys` that moves the current row moves it beside Down and Up, which are
/// egui's: Ctrl with one of them as the arrow alone, Tab down and Shift+Tab up.
pub(super) fn step(keys: &[Event]) -> Option<FocusDirection> {
    keys.iter().rev().find_map(|event| {
        let Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } = event
        else {
            return None;
        };
        let ctrl = modifiers.ctrl || modifiers.command;
        match key {
            _ if modifiers.alt => None,
            Key::ArrowDown if ctrl && !modifiers.shift => Some(FocusDirection::Down),
            Key::ArrowUp if ctrl && !modifiers.shift => Some(FocusDirection::Up),
            Key::Tab if !ctrl && modifiers.shift => Some(FocusDirection::Up),
            Key::Tab if !ctrl => Some(FocusDirection::Down),
            _ => None,
        }
    })
}

/// Where the current row the pointer has left is kept, for the window of `ctx`.
fn left_key(ctx: &egui::Context) -> Id {
    Id::unique((
        "native_theme_egui_widgets::menu::left by the pointer",
        ctx.viewport_id(),
    ))
}

/// Forgets the row the pointer has left: a menu opens with its current row lit.
pub(super) fn forget_left(ctx: &egui::Context) {
    let key = left_key(ctx);
    ctx.data_mut(|d| d.remove::<Id>(key));
}

/// The state the focused row `id` of the menu of `ui` is drawn in, its own `state`: without the
/// highlight once the pointer has moved in the menu or out of it and is not on the row, as on a
/// disabled item, until it is back on it or another row has been current. The row keeps the
/// focus, and the keys go on from it (GN-89.19).
pub(super) fn look(ui: &egui::Ui, id: Id, state: WidgetState) -> WidgetState {
    let ctx = ui.ctx();
    let key = left_key(ctx);
    let hovered = state.contains(WidgetState::HOVER);
    let left = ctx.data(|d| d.get_temp::<Id>(key)) == Some(id);
    let moved = ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
    let leaves = moved && super::pointer_in(ui);
    if hovered || !(left || leaves) {
        forget_left(ctx);
        return state;
    }
    ctx.data_mut(|d| d.insert_temp(key, id));
    state.difference(WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE)
}

/// Has the row of `response` clicked as by the primary button where the secondary or the middle
/// one clicks it, and where any button is let go on it however long it was held and wherever it
/// went between, if its press began on the row (GN-89.20). egui's click is the primary button's,
/// short and in its place.
pub(in crate::menu) fn let_go(response: &mut egui::Response) {
    let ctx = response.ctx.clone();
    if Model::in_ctx(&ctx) != Some(Model::Gtk) {
        return;
    }
    let key = response
        .id
        .with("native_theme_egui_widgets::menu::pressed on");
    let (pressed, released) = ctx.input(|i| (i.pointer.any_pressed(), i.pointer.any_released()));
    if pressed {
        let began = response.enabled() && response.is_pointer_button_down_on();
        ctx.data_mut(|d| d.insert_temp(key, began));
    }
    if !released {
        return;
    }
    let began = ctx.data_mut(|d| d.remove_temp::<bool>(key)) == Some(true);
    let other = [PointerButton::Secondary, PointerButton::Middle]
        .into_iter()
        .any(|button| response.clicked_by(button));
    if !response.clicked() && (other || began && response.contains_pointer()) {
        response.flags.set(Flags::FAKE_PRIMARY_CLICKED, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use native_theme_egui::egui::Modifiers;

    /// GN-89.15, GN-89.16: Ctrl+Down is Down, Shift+Down nothing; Tab and Shift+Tab are Down and
    /// Up; no other key moves.
    #[test]
    fn each_key_moves_as_gtk_measured() {
        let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
        let (down, up) = (Some(FocusDirection::Down), Some(FocusDirection::Up));
        for (key, modifiers, to) in [
            (Key::ArrowDown, ctrl, down),
            (Key::ArrowUp, ctrl, up),
            (Key::ArrowDown, shift, None),
            (Key::ArrowUp, shift, None),
            (Key::ArrowDown, Modifiers::ALT, None),
            (Key::Tab, none, down),
            (Key::Tab, shift, up),
            (Key::Tab, ctrl, None),
            (Key::Home, none, None),
            (Key::End, none, None),
            (Key::PageDown, none, None),
            (Key::K, none, None),
        ] {
            let press = Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            assert_eq!(step(&[press]), to, "{key:?} with {modifiers:?}");
        }
    }
}
