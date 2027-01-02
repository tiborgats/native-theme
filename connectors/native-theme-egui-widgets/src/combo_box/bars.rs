//! The scroll bar of the list egui's `ComboBox` shows.

use std::sync::Arc;

use native_theme_egui::{ScrollBars, egui};

/// [`ScrollBars`] round the `ScrollArea` egui's `ComboBox` puts a list's rows in: begun by the
/// rows, which egui paints before the bar, and drawn once the list is shown. The list's popup is
/// in [`ScrollBars::popup_style`], its rows in [`Self::own`].
pub(super) struct ListBars {
    bars: ScrollBars,
    /// The list's own scroll style, its popup's before [`ScrollBars::popup_style`].
    pub(super) own: Option<egui::style::ScrollStyle>,
    layer: egui::LayerId,
    style: Arc<egui::Style>,
    opacity: f32,
    /// The rows' view: as high as its `ScrollArea` clips it, which clips nothing across.
    view: egui::Rect,
}

impl ListBars {
    /// In the list's `ui`, before its rows, `own` the popup's style before
    /// [`ScrollBars::popup_style`].
    pub(super) fn begin(ui: &mut egui::Ui, own: Option<&egui::style::StyleModifier>) -> Self {
        Self {
            bars: ScrollBars::begin(ui),
            own: own.map(|modifier| {
                let mut style = (*ui.ctx().global_style()).clone();
                modifier.apply(&mut style);
                style.spacing.scroll
            }),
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
        let _ = self.bars.paint(&mut ui, self.view, true);
    }
}
