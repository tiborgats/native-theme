//! Controls Tab does not reach (`button.takes_tab` `false`, macOS without its full keyboard
//! access: F2F-1.2). One whose sense the crate chooses senses no focus ([`sense`]); one of egui's,
//! whose sense is egui's own, hands the focus on ([`passing_by`]). Either keeps one the program
//! gives it, which Tab and Shift+Tab then take on from it.

use native_theme_egui::egui::{self, FocusDirection, Id};
use native_theme_egui::native_theme::ResolvedTheme;

/// Whether the theme has Tab go past the controls its `button.interaction` speaks of, the slider
/// and the drop-down that is no text field.
pub(crate) fn passed_by(r: &ResolvedTheme) -> bool {
    r.button.takes_tab == Some(false)
}

/// What the control `id` that is clicked senses, one of those Tab goes past where `past`, asked as
/// it is laid: no focus then, so that Tab gives it none, but while it has one, which the program
/// gave it and egui would take from a widget that senses none.
pub(crate) fn sense(ui: &egui::Ui, id: Id, past: bool) -> egui::Sense {
    if no_stop(ui, id, past) {
        egui::Sense::CLICK
    } else {
        egui::Sense::click()
    }
}

/// Whether the control `id`, one of those Tab goes past where `past`, is to sense no focus in this
/// pass ([`sense`]).
pub(crate) fn no_stop(ui: &egui::Ui, id: Id, past: bool) -> bool {
    past && !ui.memory(|m| m.has_focus(id))
}

/// The controls Tab went past one after another, and the last pass it went past one in.
#[derive(Clone, Debug, Default)]
struct GonePast {
    pass: u64,
    ids: Vec<Id>,
}

/// Lays one control of egui's, `id`, by `add`, and where `past` has the Tab, and the Shift+Tab,
/// that egui gives it the focus by go past it, to the one egui would go to from it, and no arrow
/// reach it. The focus an open list or the program gave it stays.
///
/// egui moves the focus to the next control in the pass of the key, as that one is laid, and back
/// to the one before in the next pass (egui 0.38.1 `src/memory/mod.rs`,
/// `Focus::interested_in_focus`), so a control in the way is asked again as if Tab were pressed
/// on it.
pub(crate) fn passing_by<R>(
    ui: &mut egui::Ui,
    past: bool,
    id: Id,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    if !past {
        return add(ui);
    }
    hand_on(ui, id, FocusDirection::Previous);
    let out = add(ui);
    hand_on(ui, id, FocusDirection::Next);
    // egui's arrows go to the controls it remembers
    ui.memory_mut(|m| {
        if !m.has_focus(id) {
            m.ignore_focus(id);
        }
    });
    out
}

/// Hands the focus on that the control `id` has by Tab, or by Shift+Tab, `way`. Where every
/// control of the window is gone past the focus ends with none, once round.
fn hand_on(ui: &egui::Ui, id: Id, way: FocusDirection) {
    let ctx = ui.ctx();
    if !ctx.memory(|m| m.has_focus(id) && m.focused_via() == Some(way)) {
        return;
    }
    let now = ctx.cumulative_pass_nr();
    let key = Id::unique((
        "native_theme_egui_widgets::keys::gone_past",
        ctx.viewport_id(),
    ));
    let round = ctx.data_mut(|d| {
        let gone: &mut GonePast = d.get_temp_mut_or_default(key);
        if gone.pass.saturating_add(1) < now {
            gone.ids.clear();
        }
        gone.pass = now;
        let round = gone.ids.contains(&id);
        if round {
            gone.ids.clear();
        } else {
            gone.ids.push(id);
        }
        round
    });
    let layer = ui.layer_id();
    ctx.memory_mut(|m| {
        if !round {
            m.move_focus(way);
            m.interested_in_focus(id, layer);
        }
        m.surrender_focus(id);
    });
    if !round {
        ctx.request_repaint();
    }
}
