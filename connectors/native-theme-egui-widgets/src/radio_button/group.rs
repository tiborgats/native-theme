//! The arrows of a group of radio buttons under GTK's model (gnome-rows.md GN-89.26) and WinUI's
//! (windows.md E144): they move the focus to the next button or the one before and choose it, under WinUI's
//! with Ctrl move it alone. Under WinUI's the group is one Tab stop, at the chosen button, where
//! none is at the first, which no row reads. egui moves the focus alone, and knows no group.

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
    /// The chosen one of this pass, and of the pass before.
    on: Option<Id>,
    was_on: Option<Id>,
    /// The button whose arrows egui leaves alone.
    held: Option<Id>,
    /// The button an arrow went to, to be chosen as it is laid, and the pass of the key.
    chosen: Option<(Id, u64)>,
}

/// What a group makes of one of its buttons in a pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Walked {
    /// An arrow chose it.
    pub(super) chosen: bool,
    /// Tab goes past it.
    pub(super) past: bool,
}

/// Goes through the `group` by this pass's arrows where the focus is on its button `id`, chosen
/// where `checked`, asked as the button is laid. An end of the group holds the focus, which WinUI
/// has so and no row reads of GTK, and a disabled button is passed over.
pub(super) fn walk(
    ui: &egui::Ui,
    id: Id,
    (group, checked): (Id, bool),
    r: &ResolvedTheme,
) -> Walked {
    let win_ui = match r.button.interaction {
        Some(ButtonInteraction::GtkButton) => false,
        Some(ButtonInteraction::WinUiButton) => true,
        _ => return Walked::default(),
    };
    if !ui.is_enabled() {
        return Walked::default();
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
            on: None,
            was_on: kept.on.filter(|_| goes_on),
            held: kept.held.filter(|_| goes_on),
            chosen: kept.chosen.filter(|(_, at)| at.saturating_add(1) == now),
        };
    }
    kept.laid.push(id);
    if checked {
        kept.on = Some(id);
    }
    let (focused, had) = ctx.memory(|m| (m.has_focus(id), m.had_focus_last_frame(id)));
    let past = win_ui && !focused && !kept.stops_at(ctx, id);
    let chosen = focused && kept.chosen.is_some_and(|(to, _)| to == id);
    if chosen {
        kept.chosen = None;
    }
    if focused && had {
        let (to, chooses) = if kept.held == Some(id) {
            target(ctx, id, &kept.before, (r.context.direction, win_ui))
        } else {
            (id, false)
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
            kept.chosen = Some((to, now)).filter(|_| chooses);
            // one before this button is laid in the next pass
            ctx.request_repaint();
        }
    } else if kept.held == Some(id) {
        kept.held = None;
    }
    ctx.data_mut(|d| d.insert_temp(key, kept));
    Walked { chosen, past }
}

impl Group {
    /// Whether Tab stops at the button `id`, which has the focus not: at the chosen one of the
    /// last pass, where none was at the first, while the focus is on no other button of the group,
    /// which Tab then leaves as a whole. At each where the last pass laid none.
    fn stops_at(&self, ctx: &egui::Context, id: Id) -> bool {
        let stop = self.was_on.or_else(|| self.before.first().copied());
        let inside = ctx.memory(|m| {
            self.before
                .iter()
                .filter(|other| **other != id)
                .any(|other| m.has_focus(*other) || m.had_focus_last_frame(*other))
        });
        !inside && stop.is_none_or(|stop| stop == id)
    }
}

/// Where this pass's arrows, which are used, take the focus from `id` among `buttons`, and whether
/// the last of them chooses there: Right and Down to the next, Left and Up to the one before, Right
/// and Left turned about from right to left; plain ones, and under WinUI's model (`win_ui`) those
/// with Ctrl, which do not choose.
fn target(
    ctx: &egui::Context,
    id: Id,
    buttons: &[Id],
    (direction, win_ui): (Direction, bool),
) -> (Id, bool) {
    let Some(mut at) = buttons.iter().position(|button| *button == id) else {
        return (id, false);
    };
    let mut chooses = false;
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
            let alone = win_ui && modifiers.ctrl && !modifiers.alt && !modifiers.shift;
            if modifiers.any() && !alone {
                return true;
            }
            chooses = !alone;
            at = if on {
                at.saturating_add(1).min(buttons.len().saturating_sub(1))
            } else {
                at.saturating_sub(1)
            };
            false
        });
    });
    (buttons.get(at).copied().unwrap_or(id), chooses)
}
