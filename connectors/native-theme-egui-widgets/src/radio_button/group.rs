//! The arrows of a group of radio buttons under GTK's model (gnome-rows.md GN-89.26) and WinUI's
//! (windows.md E144): they move the focus to the next button or the one before and choose it, under
//! WinUI's Right and Left to the one that lies there, and with Ctrl move it alone. Under WinUI's the
//! group is one Tab stop, at the chosen button, where none is at the first, which no row reads. egui
//! moves the focus alone, and knows no group.

use native_theme_egui::egui::{self, Id, Key, Rect};
use native_theme_egui::native_theme::{ButtonInteraction, Direction, ResolvedTheme};

use crate::popups;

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
    let (focused, had, via) = ctx.memory(|m| {
        let (focused, had) = (m.has_focus(id), m.had_focus_last_frame(id));
        (focused, had, m.focused_via())
    });
    // Shift+Tab gives a button the focus before it is laid: in this pass, it had it not in the last
    let came_back = focused && !had && via == Some(egui::FocusDirection::Previous);
    let past = win_ui && (!focused || came_back) && !kept.stops_at(ctx, id);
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
    /// Whether Tab, or Shift+Tab, stops at the button `id`, which had the focus not in the last
    /// pass: at the chosen one of that pass, where none was at the first, while the focus is on no
    /// other button of the group, which Tab then leaves as a whole. At each where the last pass laid none.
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
/// the last of them that goes anywhere chooses there: Down to the next and Up to the one before.
/// Right and Left go there too, turned about from right to left, but under WinUI's model (`win_ui`)
/// to the button that lies there ([`beside`]), and nowhere where none does. Plain ones, and under
/// WinUI's model those with Ctrl, which do not choose.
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
    let places: Vec<Option<Rect>> = buttons
        .iter()
        .filter(|_| win_ui)
        // `Context::read_response` takes the focus from the focused one at a click beside it
        .map(|button| popups::laid(ctx, *button).map(|laid| laid.rect))
        .collect();
    let next = |at: usize| at.saturating_add(1).min(buttons.len().saturating_sub(1));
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
            let to = match key {
                Key::ArrowDown => next(at),
                Key::ArrowUp => at.saturating_sub(1),
                Key::ArrowRight | Key::ArrowLeft if win_ui => {
                    beside(&places, at, *key == Key::ArrowRight).unwrap_or(at)
                }
                Key::ArrowRight | Key::ArrowLeft if (*key == Key::ArrowRight) != rtl => next(at),
                Key::ArrowRight | Key::ArrowLeft => at.saturating_sub(1),
                _ => return true,
            };
            let alone = win_ui && modifiers.ctrl && !modifiers.alt && !modifiers.shift;
            if modifiers.any() && !alone {
                return true;
            }
            if to != at {
                chooses = !alone;
                at = to;
            }
            false
        });
    });
    (buttons.get(at).copied().unwrap_or(id), chooses)
}

/// The nearest button to the right of the one at `at`, or to its left, among those at `places`:
/// one that lies whole on that side and beside it in height; `None` where none does. Which of two
/// WinUI takes at other heights no row reads.
fn beside(places: &[Option<Rect>], at: usize, right: bool) -> Option<usize> {
    let from = places.get(at).copied().flatten()?;
    let off = |to: &Rect| (to.center().y - from.center().y).abs();
    places
        .iter()
        .enumerate()
        .filter_map(|(index, place)| place.map(|place| (index, place)))
        .filter(|(_, to)| to.top() < from.bottom() && from.top() < to.bottom())
        .map(|(index, to)| {
            let gap = if right {
                to.left() - from.right()
            } else {
                from.left() - to.right()
            };
            (index, gap, off(&to))
        })
        .filter(|(index, gap, _)| *index != at && *gap >= 0.0)
        .min_by(|(_, gap, off), (_, gap_b, off_b)| gap.total_cmp(gap_b).then(off.total_cmp(off_b)))
        .map(|(index, ..)| index)
}
