//! Where a tab's box is drawn, `tab.tab`'s margin from the place it takes.

use native_theme_egui::ThemeAtlas;
use native_theme_egui::egui::{self, layers::ShapeIdx};
use native_theme_egui::native_theme::{ResolvedTheme, WidgetState};

use crate::{drawn_box, reads};

/// The rectangle the box of the tab answering with `response` is drawn in, its fill, line and
/// corners: `tab.tab`'s margin inside the place the tab takes, in the tab's state, outside it on a
/// side whose margin is below zero, where the box reaches over its neighbour. What an application
/// paints on the tab's box itself, a line along one of its edges, belongs there. The tab's place
/// where no 0.8.0 theme is installed or it states no margin.
pub fn drawn_box(ui: &egui::Ui, selected: bool, response: &egui::Response) -> egui::Rect {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())) else {
        return response.rect;
    };
    drawn_box::of(&r.tab.tab(state_of(r, selected, response)), response.rect)
}

/// The state the tab answering with `response` is drawn in.
fn state_of(r: &ResolvedTheme, selected: bool, response: &egui::Response) -> WidgetState {
    let mut state = WidgetState::NONE;
    if selected {
        state |= WidgetState::SELECTED;
    }
    if !response.enabled() {
        state |= WidgetState::DISABLED;
        // egui hovers no disabled widget, and the theme may state its look (K223)
        if response.contains_pointer() && reads::disabled_control_lights(r) {
            state |= WidgetState::HOVER;
        }
        return state;
    }
    if response.hovered() {
        state |= WidgetState::HOVER;
    }
    if response.is_pointer_button_down_on() {
        state |= WidgetState::PRESSED;
    }
    state
}

/// The selected tab of a row whose box reaches over its neighbours, kept for the tab laid next,
/// whose box lies under it.
#[derive(Clone, Copy)]
struct Reaching {
    pass: u64,
    layer: egui::LayerId,
    /// The place under the box ([`drawn_box::under`]).
    below: ShapeIdx,
    rect: egui::Rect,
}

/// Where [`Reaching`] is kept.
fn kept() -> egui::Id {
    egui::Id::unique("native-theme-egui-widgets::tab::reaching")
}

/// A place under the tab about to be laid where it is the selected one and its box reaches over
/// its neighbours.
pub(super) fn under(ui: &egui::Ui, r: &ResolvedTheme, state: WidgetState) -> Option<ShapeIdx> {
    state
        .contains(WidgetState::SELECTED)
        .then(|| drawn_box::under(ui, &r.tab.tab(state)))
        .flatten()
}

/// Lays the box of the tab answering with `response`, painted since `first` was the layer's next
/// shape, where the theme draws it ([`drawn_box::of`]), under a selected neighbour laid just before it
/// whose box reaches over it; `own` the place under the tab itself ([`under`]).
pub(super) fn lay(
    ui: &egui::Ui,
    r: &ResolvedTheme,
    selected: bool,
    (first, own): (ShapeIdx, Option<ShapeIdx>),
    response: &egui::Response,
) {
    let (pass, layer) = (ui.ctx().cumulative_pass_nr(), ui.layer_id());
    let part = r.tab.tab(state_of(r, selected, response));
    let before = ui.ctx().data_mut(|d| {
        let before = d.get_temp::<Reaching>(kept());
        d.remove::<Reaching>(kept());
        before
    });
    let below = before
        .filter(|tab| tab.pass == pass && tab.layer == layer)
        .filter(|tab| tab.rect.intersects(response.rect))
        .map(|tab| tab.below);
    drawn_box::lay(ui, (first, below), response.rect, &part);
    if let Some(below) = own {
        let rect = drawn_box::of(&part, response.rect);
        let reaching = Reaching {
            pass,
            layer,
            below,
            rect,
        };
        ui.ctx().data_mut(|d| d.insert_temp(kept(), reaching));
    }
}
