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
        let point = cursor.position()?;
        let spot = {
            let record = self.spots.borrow();
            let mut rows = record.rows.iter().rev();
            rows.find(|spot| spot.shown.contains(point)).copied()
        }?;
        if let Some((bounds, depth)) = self.wait.released
            && bounds != spot.bounds
            && spot.depth <= depth
        {
            self.wait.released = None;
        }
        if !spot.submenu {
            return None;
        }
        if opens(event) {
            self.wait.released = Some((spot.bounds, spot.depth));
        }
        let pressed = self.wait.released.map(|(bounds, _)| bounds) == Some(spot.bounds);
        if pressed || self.opener(spot.depth, layout, renderer, clipboard) == Some(spot.bounds) {
            return None;
        }
        let menu = open_menus(layout).get(spot.depth).copied().flatten()?;
        let y = self.beside(menu, spot.depth)?;
        let x = far_side(menu, !self.look.rtl);
        Some(mouse::Cursor::Available(Point::new(x, y)))
    }
}
