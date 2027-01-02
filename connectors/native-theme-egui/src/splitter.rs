//! The mark in the middle of a splitter's handle (`splitter.grip`), which egui's panel has none
//! of: it paints its separator as a line alone.

use egui::AsIdSalt;
use native_theme::WidgetState;

use crate::atlas::ThemeAtlas;
use crate::convert::{clamp_length, to_corner_radius};
use crate::mapping::{fill_of, radius_of};
use crate::roles::PanelSide;

/// Draws the mark that shows where to take hold of a panel's edge, `splitter.grip`, in the middle
/// of its separator line: in its fill, as wide across the split and as long along it as its
/// least size, with its corners, each asked with what the pointer does to the edge, `HOVER` over
/// it and `PRESSED` while it is held, at once. Nothing is drawn where the theme states no fill or
/// no size, or where no atlas is installed.
///
/// `panel` is what `egui::Panel::show` answered for the panel, shown under
/// [`Role::Splitter`](crate::Role::Splitter), `side` the side of the window it is at, and
/// `id_salt` the one it was made with, the expanded panel's under `egui::Panel::show_switched`;
/// `ui` is the one it was shown in. The mark may be wider than the line: call it after what lies
/// beside the panel is shown, which would else cover it. egui does not tell where the line is in
/// a panel whose frame has an outer margin of its own on that edge; the mark then stands off it
/// by that margin.
///
/// ```rust,no_run
/// # use native_theme_egui::{egui, NativeThemeUiExt as _, PanelSide, Role, RoleVariant};
/// # fn show(ui: &mut egui::Ui) {
/// ui.native_scope(Role::Splitter, RoleVariant::Normal, |ui| {
///     let panel = egui::Panel::left("places").resizable(true);
///     let places = panel.show(ui, |ui| ui.label("Home")).response;
///     egui::CentralPanel::default().show(ui, |ui| ui.label("Files"));
///     native_theme_egui::splitter_grip(ui, (&places, PanelSide::Left), "places");
/// });
/// # }
/// ```
pub fn splitter_grip(
    ui: &egui::Ui,
    (panel, side): (&egui::Response, PanelSide),
    id_salt: impl AsIdSalt,
) {
    let Some(atlas) = ThemeAtlas::from_ctx(ui.ctx()) else {
        return;
    };
    let Some(r) = atlas.resolved(ui.ctx()) else {
        return;
    };
    // as `egui::Panel` makes its own (`egui-0.38.1/src/containers/panel.rs`, `Panel::id`,
    // `resize_widget_id`)
    let edge = ui.scope_id().with(id_salt).with("__resize");
    let state = match ui.ctx().read_response(edge) {
        Some(edge) if edge.is_pointer_button_down_on() => WidgetState::PRESSED,
        Some(edge) if edge.hovered() => WidgetState::HOVER,
        _ => WidgetState::NONE,
    };
    let grip = r.splitter.grip(state);
    let Ok(Some(fill)) = fill_of(&grip, "splitter.grip.fill") else {
        return;
    };
    let [Some(across), Some(along)] = grip.min_size else {
        return;
    };
    let line = r.splitter.divider_width;
    if ![across, along, line].iter().all(|v| v.is_finite()) {
        return;
    }
    // the line lies just inside the panel's edge, in the whole points its frame keeps for it
    // (`Panel::resolve_frame`)
    let line = clamp_length(line);
    let inside = line.round() - 0.5 * line;
    let (rect, size) = (panel.rect, [across, along].map(clamp_length));
    let (centre, size) = match side {
        PanelSide::Left => (
            egui::pos2(rect.right() - inside, rect.center().y),
            egui::Vec2::from(size),
        ),
        PanelSide::Right => (
            egui::pos2(rect.left() + inside, rect.center().y),
            egui::Vec2::from(size),
        ),
        PanelSide::Top => (
            egui::pos2(rect.center().x, rect.bottom() - inside),
            egui::Vec2::from(size).yx(),
        ),
        PanelSide::Bottom => (
            egui::pos2(rect.center().x, rect.top() + inside),
            egui::Vec2::from(size).yx(),
        ),
    };
    let corners = match radius_of(&grip) {
        Some(radius) => to_corner_radius(egui::CornerRadius::ZERO, radius),
        None => egui::CornerRadius::ZERO,
    };
    let mark = egui::Rect::from_center_size(centre, size);
    ui.painter().rect_filled(mark, corners, fill);
}
