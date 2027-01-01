//! A side bar's panel at the theme's width (`sidebar.width`), which egui takes from the
//! application alone (`egui::Panel::default_size`).

use egui::{AsIdSalt, PanelState};
use native_theme::SidebarWidth;

use crate::convert::clamp_length;

/// How far a panel's width may lie from the one it was given and still be it: egui lays it on
/// fractions of a point (`egui::emath::GuiRounding::round_ui`).
const SAME: f32 = 0.1;

/// `panel`, a left or right panel holding a side bar, as wide as the theme states a side bar
/// (`stated`, its `sidebar.width`) in the window `ui` is in; unchanged where it states none.
/// `beside` is the room the panel keeps in its outer margin beside the side bar, as a separator
/// line's, 0 for none.
///
/// A width that is the same in every window is the one the panel opens at, and the user resizes
/// it from there. One that is a part of the window's (`SidebarWidth::Fraction`) is taken again
/// each time it changes with the window, whatever the user made of it, as the panel would else
/// keep the width of the window it opened in, one that changed while the panel was hidden when
/// it is shown again; while it stays, the user resizes the panel as before. egui's panel is as
/// wide as its contents, which take its whole width with `Ui::take_available_width`. `id_salt`
/// is the one the panel was made with, and `ui` the one it is shown in: egui keeps the panel's
/// width under the two. Call it each pass:
///
/// ```rust,no_run
/// # use native_theme_egui::{egui, native_theme::ResolvedTheme};
/// # fn show(ui: &mut egui::Ui, theme: &ResolvedTheme) {
/// let panel = egui::Panel::left("places").resizable(true);
/// let panel = native_theme_egui::sidebar_panel(ui, panel, ("places", 0.0), theme.sidebar.width);
/// panel.show(ui, |ui| {
///     ui.take_available_width();
///     ui.label("Home");
/// });
/// # }
/// ```
#[must_use]
pub fn sidebar_panel(
    ui: &egui::Ui,
    panel: egui::Panel,
    (id_salt, beside): (impl AsIdSalt, f32),
    stated: Option<SidebarWidth>,
) -> egui::Panel {
    let Some(stated) = stated else {
        return panel;
    };
    let width = stated.in_window(ui.ctx().content_rect().width()) + beside;
    if !width.is_finite() {
        return panel;
    }
    let width = clamp_length(width);
    if !matches!(stated, SidebarWidth::Fraction { .. }) {
        return panel.default_size(width);
    }
    // as `egui::Panel` makes its own (`egui-0.38.1/src/containers/panel.rs`, `Panel::id`)
    let id = ui.scope_id().with(id_salt);
    let key = id.with("native-theme-egui/sidebar width");
    // the width egui laid the panel out at last, kept over a collapse and a restart; it keeps
    // none of a pass the panel slides in
    let laid = PanelState::load(ui.ctx(), id).map(|state| state.size().x);
    let given = ui.data_mut(|data| data.get_persisted::<f32>(key));
    if let Some(laid) = laid
        && given != Some(width)
    {
        let room = ui.available_rect_before_wrap().width();
        if (laid - width.min(room)).abs() > SAME {
            return panel.exact_size(width);
        }
    }
    ui.data_mut(|data| data.insert_persisted(key, width));
    panel.default_size(width)
}
