//! A side bar's panel at the theme's width (`sidebar.width`), which egui takes from the
//! application alone (`egui::Panel::default_size`).

use egui::Id;
use native_theme::SidebarWidth;

use crate::convert::clamp_length;

/// The width a side panel was last given, kept under the panel's key.
#[derive(Clone, Copy)]
struct Given(f32);

/// `panel`, a left or right panel holding a side bar, as wide as the theme states a side bar
/// (`stated`, its `sidebar.width`) in the window `ui` is in; unchanged where it states none.
/// `beside` is the room the panel keeps in its outer margin beside the side bar, as a separator
/// line's, 0 for none.
///
/// A width that is the same in every window is the one the panel opens at, and the user resizes
/// it from there. One that is a part of the window's (`SidebarWidth::Fraction`) is taken again
/// each time it changes with the window, whatever the user made of it, as the panel would else
/// keep the width of the window it opened in; while it stays, the user resizes the panel as
/// before. egui's panel is as wide as its contents, which take its whole width with
/// `Ui::take_available_width`. `key` names the panel, the same in every pass. Call it each pass
/// the panel is shown:
///
/// ```rust,no_run
/// # use native_theme_egui::{egui, native_theme::ResolvedTheme};
/// # fn show(ui: &mut egui::Ui, theme: &ResolvedTheme) {
/// let panel = egui::Panel::left("places").resizable(true);
/// let key = egui::Id::unique("places");
/// let panel = native_theme_egui::sidebar_panel(ui, panel, (key, 0.0), theme.sidebar.width);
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
    (key, beside): (Id, f32),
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
    let key = key.with(("native-theme-egui/side panel", ui.ctx().viewport_id()));
    let given = ui.data_mut(|data| {
        let given = data.get_temp::<Given>(key);
        data.insert_temp(key, Given(width));
        given
    });
    let follows = matches!(stated, SidebarWidth::Fraction { .. });
    if follows && given.is_some_and(|Given(before)| before != width) {
        panel.exact_size(width)
    } else {
        panel.default_size(width)
    }
}
