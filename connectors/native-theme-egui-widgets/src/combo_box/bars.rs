//! The scroll bar of the list egui's `ComboBox` shows.

use std::sync::Arc;

use native_theme_egui::{ScrollBars, egui};

/// [`ScrollBars`] round the `ScrollArea` egui's `ComboBox` puts a list's rows in: begun by the
/// rows, which egui paints before the bar, and drawn once the list is shown.
pub(super) struct ListBars {
    bars: ScrollBars,
    layer: egui::LayerId,
    style: Arc<egui::Style>,
    opacity: f32,
    /// The rows' view: as high as its `ScrollArea` clips it, which clips nothing across.
    view: egui::Rect,
}

impl ListBars {
    /// In the list's `ui`, before its rows.
    pub(super) fn begin(ui: &egui::Ui) -> Self {
        Self {
            bars: ScrollBars::begin(ui),
            layer: ui.layer_id(),
            style: Arc::clone(ui.style()),
            opacity: ui.opacity(),
            view: egui::Rect::from_x_y_ranges(ui.max_rect().x_range(), ui.clip_rect().y_range()),
        }
    }

    /// Draws the bar of the list of the drop-down `id`, the focused view's: an open list has the
    /// keyboard (kde-more.md K233: while a `QComboBox`'s list is open the focus stays in it).
    pub(super) fn paint(self, ctx: &egui::Context, id: egui::Id) {
        let place = egui::UiBuilder::new()
            .layer_id(self.layer)
            .style(self.style);
        let mut ui = egui::Ui::new(ctx.clone(), id.with("list bars"), place);
        ui.set_opacity(self.opacity);
        let _ = self.bars.paint(&ui, self.view, true);
    }
}
