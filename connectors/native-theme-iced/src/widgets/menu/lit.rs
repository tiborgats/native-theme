//! A submenu's row under `menu.interaction` `GtkPopoverMenu` where the theme
//! states no `timings.menu_hover_open_ms`: the pointer only lights it, and a
//! press or a key opens its submenu (gnome-rows.md GN-27, GN-84.7).

use native_theme::MenuInteraction;

use super::*;

/// Whether the pointer opens no submenu in the menus of `look`, whose theme
/// states the wait `delay`.
pub(super) fn is_rule(look: &MenuLook, delay: Option<Duration>) -> bool {
    delay.is_none() && look.rule == Some(MenuInteraction::GtkPopoverMenu)
}

/// Whether `event` is a press that opens the submenu of the row under it.
pub(super) fn opens(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
    )
}

impl<Message, Renderer: iced_core::Renderer> Delayed<'_, Message, Renderer> {
    /// Where `iced_aw`, which opens a submenu at the pointer's first move on
    /// its row, is handed the pointer while the row is only lit
    /// ([`is_rule`]): beside the rows, where another row's submenu closes
    /// too. `None` off such a row, at a press on it and after, and on the
    /// row whose submenu is open.
    pub(super) fn lit_alone(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
    ) -> Option<mouse::Cursor> {
        if !is_rule(&self.look, self.delay) {
            return None;
        }
        let spot = cursor.position().and_then(|point| {
            let record = self.spots.borrow();
            let mut rows = record.rows.iter().rev();
            rows.find(|spot| spot.shown.contains(point)).copied()
        });
        if self.wait.opening != spot.map(|spot| spot.bounds) {
            self.wait.opening = None;
        }
        let spot = spot?;
        if !spot.submenu {
            return None;
        }
        // The press counts until its submenu is open: one that has closed
        // since opens by another press alone.
        let open = self.opener(spot.depth, layout, renderer, clipboard) == Some(spot.bounds);
        if open {
            self.wait.opening = None;
        } else if opens(event) {
            self.wait.opening = Some(spot.bounds);
        }
        if open || self.wait.opening.is_some() {
            return None;
        }
        let menu = open_menus(layout).get(spot.depth).copied().flatten()?;
        let y = self.beside(menu, spot.depth)?;
        let x = far_side(menu, !self.look.rtl);
        Some(mouse::Cursor::Available(Point::new(x, y)))
    }
}
