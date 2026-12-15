//! The look of a pass: the state a prepared widget is drawn in, read where egui reads it.

use native_theme_egui::egui;
use native_theme_egui::native_theme::WidgetState;

/// The state widget `id`, about to be added to `ui`, is drawn in this pass: its response of the
/// previous pass (`Context::read_response`), the one egui's own `Ui::widget_style` styles it
/// from (`egui-0.38.0/src/theme/mod.rs`). `DISABLED` where `ui` is disabled; else `HOVER` under
/// the pointer, `PRESSED` while a pointer button is down on it, and its focus:
/// `FOCUS_VISIBLE` where the focus followed a key ([`native_theme_egui::focus_by_key`], the
/// answer the focus ring is drawn by), else `FOCUSED`. Pressed and focused stay apart, where
/// egui's `Response::widget_state` gives `Active` for both. In the widget's first pass there is
/// no response, and it is at rest, as egui styles it then.
pub(crate) fn pass_state(ui: &egui::Ui, id: egui::Id) -> WidgetState {
    if !ui.is_enabled() {
        return WidgetState::DISABLED;
    }
    let Some(response) = ui.ctx().read_response(id) else {
        return WidgetState::NONE;
    };
    let mut state = WidgetState::NONE;
    if response.hovered() {
        state = state.union(WidgetState::HOVER);
    }
    if response.is_pointer_button_down_on() {
        state = state.union(WidgetState::PRESSED);
    }
    if response.has_focus() {
        state = state.union(if native_theme_egui::focus_by_key(ui.ctx(), id) {
            WidgetState::FOCUS_VISIBLE
        } else {
            WidgetState::FOCUSED
        });
    }
    state
}
