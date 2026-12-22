//! [`label_on_row`]: a tab's label on the pixel row the theme's text stands on.

use native_theme_egui::ThemeAtlas;
use native_theme_egui::egui;
use native_theme_egui::native_theme::WidgetState;

use crate::text;

/// What `add` adds to `ui`, a tab, an `egui::Button` in the connector's `Role::Tab` scope as an
/// application lays a row of tabs, with each line of text it paints in `tab.label`'s size moved
/// by whole pixels so that its baseline lies on the pixel row `tab.label`'s `centre_baseline`
/// below the tab's middle falls on, the nearest, a half the lower one:
/// floor(D × (y + H / 2 + `centre_baseline`) + ½), D the pixels per point, y the tab's top and H
/// its height (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K259: Qt centres a tab's label
/// on the font's ascent and descent, not on its text line, where egui centres the line). The
/// label is the selected tab's where `selected`, a disabled one's in a disabled `Ui`.
///
/// **Tier W.** egui's `Button` lays its label in the middle of its text row by the `Ui`'s
/// alignment and pads it alike above and below (`AtomLayout`, `Margin` from `button_padding`),
/// so no style places a baseline. Where no 0.8.0 theme is installed or `tab.label` states no
/// `centre_baseline`, the label is where egui paints it.
pub fn label_on_row(
    ui: &mut egui::Ui,
    selected: bool,
    add: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    let mut state = WidgetState::NONE;
    if selected {
        state |= WidgetState::SELECTED;
    }
    if !ui.is_enabled() {
        state |= WidgetState::DISABLED;
    }
    let label = ThemeAtlas::from_ctx(ui.ctx())
        .and_then(|atlas| atlas.resolved(ui.ctx()).map(|r| r.tab.label(state)))
        .filter(|label| label.centre_baseline.is_some());
    let first = text::next_shape(ui);
    let response = add(ui);
    if let Some(label) = label {
        let ppp = ui.ctx().pixels_per_point();
        let middle = response.rect.center().y;
        text::each_shape(ui, first, |shape| {
            if let egui::Shape::Text(line) = shape
                && let Some(to) = text::on_row(ppp, &line.galley, line.pos.y, middle, &label)
            {
                line.pos.y = to;
            }
        });
    }
    response
}
