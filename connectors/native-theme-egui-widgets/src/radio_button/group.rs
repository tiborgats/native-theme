//! The arrows of a group of radio buttons under GTK's model (gnome-rows.md GN-89.26): they move
//! the focus to the next button or the one before and choose it. egui moves the focus alone, and
//! knows no group.

use native_theme_egui::egui::{self, Id, Key};
use native_theme_egui::native_theme::{ButtonInteraction, Direction, ResolvedTheme};

/// What a group keeps from one pass to the next.
#[derive(Clone, Debug, Default)]
struct Group {
    /// The pass its buttons are laid in, and those laid in it so far, the enabled ones in order.
    pass: u64,
    laid: Vec<Id>,
    /// Those of the pass before.
    before: Vec<Id>,
    /// The button whose arrows egui leaves alone.
    held: Option<Id>,
    /// The button an arrow went to, to be chosen as it is laid, and the pass of the key.
    chosen: Option<(Id, u64)>,
}

/// Goes through the `group` by this pass's arrows where the focus is on its button `id`, asked
/// as the button is laid; whether an arrow chose `id`. An end of the group holds the focus, no
/// row reading it, and a disabled button is passed over.
pub(super) fn walk(ui: &egui::Ui, id: Id, group: Id, r: &ResolvedTheme) -> bool {
    if r.button.interaction != Some(ButtonInteraction::GtkButton) || !ui.is_enabled() {
        return false;
    }
    let ctx = ui.ctx();
    let key = group.with("native_theme_egui_widgets::radio_button::group");
    let now = ctx.cumulative_pass_nr();
    let mut kept: Group = ctx.data(|d| d.get_temp(key)).unwrap_or_default();
    if kept.pass != now {
        let goes_on = kept.pass.saturating_add(1) == now;
        kept = Group {
            pass: now,
            laid: Vec::new(),
            before: if goes_on { kept.laid } else { Vec::new() },
            held: kept.held.filter(|_| goes_on),
            chosen: kept.chosen.filter(|(_, at)| at.saturating_add(1) == now),
        };
    }
    kept.laid.push(id);
    let (focused, had) = ctx.memory(|m| (m.has_focus(id), m.had_focus_last_frame(id)));
    let chosen = focused && kept.chosen.is_some_and(|(to, _)| to == id);
    if chosen {
        kept.chosen = None;
    }
    if focused && had {
        let to = if kept.held == Some(id) {
            target(ctx, id, &kept.before, r.context.direction)
        } else {
            id
        };
        // egui reads the filter at the next pass's start
        ctx.memory_mut(|m| {
            m.set_focus_lock_filter(
                id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            );
            if to != id {
                m.request_focus(to);
            }
        });
        kept.held = Some(id).filter(|_| to == id);
        if to != id {
            kept.chosen = Some((to, now));
            // one before this button is laid in the next pass
            ctx.request_repaint();
        }
    } else if kept.held == Some(id) {
        kept.held = None;
    }
    ctx.data_mut(|d| d.insert_temp(key, kept));
    chosen
}

/// Where this pass's plain arrows, which are used, take the focus from `id` among `buttons`:
/// Right and Down to the next, Left and Up to the one before, Right and Left turned about from
/// right to left.
fn target(ctx: &egui::Context, id: Id, buttons: &[Id], direction: Direction) -> Id {
    let Some(mut at) = buttons.iter().position(|button| *button == id) else {
        return id;
    };
    let rtl = direction == Direction::Rtl;
    ctx.input_mut(|i| {
        i.events.retain(|event| {
            let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            let on = match key {
                Key::ArrowDown => true,
                Key::ArrowUp => false,
                Key::ArrowRight => !rtl,
                Key::ArrowLeft => rtl,
                _ => return true,
            };
            if modifiers.any() {
                return true;
            }
            at = if on {
                at.saturating_add(1).min(buttons.len().saturating_sub(1))
            } else {
                at.saturating_sub(1)
            };
            false
        });
    });
    buttons.get(at).copied().unwrap_or(id)
}
