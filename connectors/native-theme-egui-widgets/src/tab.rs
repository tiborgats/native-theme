//! [`label_on_row`]: a tab's label on the pixel row the theme's text stands on;
//! [`least_width`]: the width a text-only tab takes; [`label`]: its label, at its natural width;
//! [`separators`]: the lines between a row's tabs; [`bar_line`]: the bar's line, open under the
//! selected tab; [`drawn_box`]: where a tab's box is drawn.

use std::sync::Arc;

use native_theme_egui::ThemeAtlas;
use native_theme_egui::egui::{self, AtomExt as _};
use native_theme_egui::native_theme::WidgetState;

use crate::{fade, reads, scope, text};

mod drawn;
mod lines;

pub use drawn::drawn_box;
pub use lines::{bar_line, separators};

/// The least width of a text-only tab showing `label`, an `egui::Button` in the connector's
/// `Role::Tab` scope, to give it as `Button::min_size`, which egui's `Button` never reads from the
/// style: the larger of `tab.tab(NONE).min_size[0]` and the label's natural width as Qt sizes a
/// label (`native_theme_egui::fonts::natural_width`, where the theme states
/// `typography.text_metrics`; as egui lays it where it states none or that rule does not reach
/// its face or text) in the scope's padding, egui's frame margin of the button
/// (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K257: max(80, W + 16) under kde-breeze).
/// Call it in the tab's scope, whose padding and font it reads; egui lays `label` in the
/// button's font unless it states its own. Every `&` of the label counts as egui draws it, not as
/// a Qt mnemonic. Show the label through [`label`], so that the tab is no wider where egui lays
/// the text a fraction of a pixel wider than its natural width. `None` where no 0.8.0 theme is
/// installed: the tab is egui's own.
pub fn least_width(ui: &egui::Ui, label: impl Into<egui::WidgetText>) -> Option<f32> {
    let atlas = ThemeAtlas::from_ctx(ui.ctx())?;
    let r = atlas.resolved(ui.ctx())?;
    let least = (r.tab.tab(WidgetState::NONE).min_size[0]).and_then(scope::length);
    let (galley, natural) = natural(ui, label.into());
    let margin = scope::button_margin(ui.style(), &ui.visuals().widgets.inactive);
    let wide = natural.unwrap_or(galley.size().x) + margin.sum().x;
    Some(least.map_or(wide, |least| least.max(wide)))
}

/// A text-only tab's label, `label` as the atom of an `egui::Button` in the connector's
/// `Role::Tab` scope, given its natural width as Qt sizes a label
/// (`native_theme_egui::fonts::natural_width`, `docs/todo_v0.8.3_correct-values-facts/kde-more.md`
/// K257), so that the tab is [`least_width`] wide: egui lays some texts a fraction of a pixel
/// wider than that, which would widen the tab and move every tab after it off the pixel grid; the
/// text stands in the middle of the atom and runs that fraction into the padding. Call it in the
/// tab's scope, as [`least_width`]. `label` as it is, egui's own width, where no 0.8.0 theme is
/// installed, it states no `typography.text_metrics` or the rule does not reach the label's face
/// or text.
pub fn label(ui: &egui::Ui, label: impl Into<egui::WidgetText>) -> egui::Atom<'static> {
    let label = label.into();
    let themed =
        ThemeAtlas::from_ctx(ui.ctx()).is_some_and(|atlas| atlas.resolved(ui.ctx()).is_some());
    if !themed {
        return label.into();
    }
    match natural(ui, label.clone()) {
        (galley, Some(natural)) => label.atom_size(egui::vec2(natural, galley.size().y)),
        (_, None) => label.into(),
    }
}

/// `label` laid in one line as an `egui::Button` lays it in `ui`, and its natural width as Qt
/// sizes a label (`text::natural_width`), `None` where that rule does not reach its face or text.
fn natural(ui: &egui::Ui, label: egui::WidgetText) -> (Arc<egui::Galley>, Option<f32>) {
    let galley = label.into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        text::button_font(ui.style()),
    );
    let natural = text::natural_width(ui.ctx(), &galley);
    (galley, natural)
}

/// What `add` adds to `ui`, a tab, an `egui::Button` in the connector's `Role::Tab` scope as an
/// application lays a row of tabs, with each line of text it paints in `tab.label`'s size moved
/// by whole pixels so that its baseline lies on the pixel row `tab.label`'s `centre_baseline`
/// below the tab's middle falls on, the nearest, a half the lower one:
/// floor(D × (y + H / 2 + `centre_baseline`) + ½), D the pixels per point, y the tab's top as its
/// frame is painted, on the nearest whole pixel, and H its height (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K259: Qt centres a tab's label
/// on the font's ascent and descent, not on its text line, where egui centres the line). The
/// label is the selected tab's where `selected`, a disabled one's in a disabled `Ui`. Where the
/// theme states `typography.text_metrics` `QtFontMetrics`, a label egui centres in the tab starts
/// across it where KDE's Qt starts the pen of a text it centres, on the text's advance as Qt gives
/// it, not egui's width (`native_theme::fonts::qt_centred_pen_x`, kde-more.md K325, K350).
/// In a disabled `Ui` faded by an opacity (`Visuals::disabled_alpha`) the label of a tab with an
/// opaque fill, a frame the button draws at rest, is faded with that fill as one, as the
/// platform fades the finished tab, not over the faded fill as egui fades it. The button's frame
/// is drawn `tab.tab`'s margin from the place the tab takes ([`drawn_box`]), the selected tab's
/// over the two beside it where the margin is below zero; the place and the label stay.
///
/// **Tier W.** egui's `Button` lays its label in the middle of its text row by the `Ui`'s
/// alignment and pads it alike above and below (`AtomLayout`, `Margin` from `button_padding`),
/// so no style places a baseline; in a row aligned to its top or bottom it lays the label at the
/// tab's top or bottom. The label is moved from wherever egui painted it, so it stands on its row
/// in every layout. Where no 0.8.0 theme is installed or `tab.label` states no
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
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
    let label = r
        .map(|r| r.tab.label(state))
        .filter(|label| label.centre_baseline.is_some());
    // as the scope states them: an application may leave the fill out of what it adds, to paint
    // it itself
    let v = ui.visuals();
    let (fill, ink) = if selected {
        (v.selection.bg_fill, v.selection.stroke.color)
    } else {
        let rest = &v.widgets.inactive;
        (rest.weak_bg_fill, rest.text_color())
    };
    let below = r.and_then(|r| drawn::under(ui, r, state));
    let first = text::next_shape(ui);
    let response = text::pens_centred(ui, add);
    if let Some(((alpha, before), r)) = fade::outer_fade(ui).zip(r) {
        let of = |q| {
            let fill = reads::fill_of(&r.tab.tab(q), "tab.tab(NONE).fill");
            fill.ok().flatten()
        };
        let own = fade::own_disabled(state, of).is_some()
            || fade::own_disabled_label(state, |q| r.tab.label(q)).is_some();
        let ground = fade::ground_of(r, ui.stack().bg_color());
        let whole = fade::on_fill(ground, fill, ink, alpha).filter(|_| !own);
        fade::lift(ui.painter(), first, (ui.opacity(), before), whole, &[]);
    }
    if let Some(label) = label {
        let ppp = ui.ctx().pixels_per_point();
        // from the top the frame is painted at, the whole pixel nearest to where egui keeps it
        // (an area's place is on a grid of 1/32 point: 37 at 1.25 is 36.8125)
        let top = (response.rect.top() * ppp).round() / ppp;
        let middle = top + 0.5 * response.rect.height();
        text::each_shape(ui, first, |shape| {
            if let egui::Shape::Text(line) = shape
                && let Some(to) = text::on_row(ppp, &line.galley, line.pos.y, middle, &label)
            {
                line.pos.y = to;
            }
        });
    }
    if let Some(r) = r {
        drawn::lay(ui, r, selected, (first, below), &response);
    }
    response
}
