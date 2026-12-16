//! The single-line text field inside a widget of this crate: egui's `TextEdit` in the theme's
//! field.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{ResolvedTheme, WidgetState};
use native_theme_egui::{
    Role, ThemeAtlas, edge_strokes_of, input_frame, paint_edges, stroke_width_of,
};

use crate::scope;

/// The field `id` in `Role::Input`'s scope: `text` in `input.field`'s frame, `width` wide with it
/// and as high as `input.field(NONE).min_size[1]`, the text centred in the height; a line the
/// theme states on some sides only is painted over the frame (`connector::paint_edges`). With it,
/// the width at which the text it shows fits.
pub(crate) fn single_line(
    ui: &mut egui::Ui,
    id: egui::Id,
    text: &mut String,
    width: f32,
) -> (egui::Response, f32) {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
    scope::open(ui, Role::Input, true, |ui| {
        let frame = r.and_then(|r| input_frame(ui, id, r).ok());
        let least = r
            .and_then(|r| r.input.field(WidgetState::NONE).min_size[1])
            .and_then(scope::length)
            .unwrap_or(ui.spacing().interact_size.y);
        let sides = frame.map_or_else(
            || egui::Margin::from(ui.spacing().button_padding).into(),
            |frame| frame.total_margin(),
        );
        let words = egui::WidgetText::from(text.as_str())
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Body,
            )
            .size()
            .x;
        let mut edit = egui::TextEdit::singleline(text)
            .id(id)
            .desired_width(width)
            .min_size(egui::vec2(width, least))
            .align(egui::Align2::LEFT_CENTER);
        if let Some(frame) = frame {
            edit = edit.frame(frame);
        }
        let response = ui.add(edit);
        if let Some(r) = r.filter(|_| frame.is_some()) {
            edges(ui, &response, r);
        }
        (response, words + sides.sum().x)
    })
}

/// The lines of a field lined on some sides only, in the state `field` is in.
fn edges(ui: &egui::Ui, field: &egui::Response, r: &ResolvedTheme) {
    let rest = r.input.field(WidgetState::NONE);
    let by_side =
        stroke_width_of(&rest).is_none() && edge_strokes_of(&rest).iter().any(Option::is_some);
    if !by_side {
        return;
    }
    let state = if !field.enabled() {
        WidgetState::DISABLED
    } else if field.has_focus() {
        WidgetState::FOCUSED
    } else if field.hovered() {
        WidgetState::HOVER
    } else {
        WidgetState::NONE
    };
    paint_edges(ui.painter(), field.rect, &r.input.field(state));
}

/// Puts the keyboard focus in the field `id` with all of `text` selected.
pub(crate) fn select_all(ctx: &egui::Context, id: egui::Id, text: &str) {
    let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
    let all = egui::text::CCursorRange::select_all_str(text);
    state.cursor.set_char_range(Some(all));
    state.store(ctx, id);
    ctx.memory_mut(|m| m.request_focus(id));
}

/// Whether Enter left the field of `response` in this pass; the key is used.
pub(crate) fn entered(ui: &egui::Ui, response: &egui::Response) -> bool {
    response.lost_focus()
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter))
}
