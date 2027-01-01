//! Which popups are open. egui's memory holds the one popup it opened itself
//! (egui-0.38.0 `src/memory/mod.rs`, `Memory::any_popup_open`); the popups a widget of this crate
//! keeps open on its own, the date picker's calendar and what opens over it, are entered here.

use native_theme_egui::egui;

/// `f` with this crate's open popups of the viewport, each with the pass that last showed it,
/// less those no longer shown, and this pass.
fn with<R>(ctx: &egui::Context, f: impl FnOnce(&mut Vec<(egui::Id, u64)>, u64) -> R) -> R {
    let key = egui::Id::unique(("native-theme-popups", ctx.viewport_id()));
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        let open = d.get_temp_mut_or_default::<Vec<(egui::Id, u64)>>(key);
        open.retain(|(_, shown)| shown.saturating_add(1) >= pass);
        f(open, pass)
    })
}

/// Whether a popup is open, egui's or one of this crate's. Asked before the widgets that may
/// close it are shown, it tells whether this pass's keys and presses are a popup's.
pub(crate) fn any_open(ctx: &egui::Context) -> bool {
    egui::Popup::is_any_open(ctx) || with(ctx, |open, _| !open.is_empty())
}

/// Whether a popup is open over what stands in `ui`, which then lies in none itself: this pass's
/// keys are the popup's.
pub(crate) fn open_over(ui: &egui::Ui) -> bool {
    let popup = [Some(egui::UiKind::Popup), Some(egui::UiKind::Menu)];
    any_open(ui.ctx()) && !ui.stack().iter().any(|stack| popup.contains(&stack.kind()))
}

/// The popup `id` is `open` after this pass, or closed in it.
#[cfg(feature = "datepicker")]
pub(crate) fn set(ctx: &egui::Context, id: egui::Id, is_open: bool) {
    with(ctx, |open, pass| {
        open.retain(|(popup, _)| *popup != id);
        if is_open {
            open.push((id, pass));
        }
    });
}
