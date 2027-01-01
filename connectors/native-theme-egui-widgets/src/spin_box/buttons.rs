//! A number field's two step buttons: their places, one above the other or beside each other
//! (`input.step_buttons`), and where they stand beside each other their boxes
//! (`input.step_button`) and signs.

use std::sync::Arc;

use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    Direction, IconStated, PartStyle, ResolvedTheme, StepButtons, Stroke, WidgetState,
};
use native_theme_egui::{Note, stroke_width_of};

use crate::indicator::{Outline, line_inset, under_line};
use crate::{motion, reads, scope};

const FILL_HOME: &str = "input.step_button(NONE).fill";

/// The minus sign, drawn as a hyphen in a font without it.
const MINUS: char = '\u{2212}';

/// Whether the buttons stand beside each other.
pub(super) fn in_a_row(r: &ResolvedTheme) -> bool {
    r.input.step_buttons == Some(StepButtons::Row)
}

/// The places of the button that steps up and of the one that steps down in `place`, all the
/// room of the two: one above the other, the one up at the top; or beside each other, the one
/// down first in the reading direction.
pub(super) fn places(r: &ResolvedTheme, place: egui::Rect) -> [egui::Rect; 2] {
    let middle = place.center();
    if !in_a_row(r) {
        let (top, bottom) = place.split_top_bottom_at_y(middle.y);
        return [top, bottom];
    }
    let (left, right) = place.split_left_right_at_x(middle.x);
    if r.context.direction == Direction::Rtl {
        [left, right]
    } else {
        [right, left]
    }
}

/// Paints the button `id` of a row in `place` at `state`: `input.step_button`'s fill and line
/// there, changing as the part states, and over them its sign in `color`, a plus where `up`,
/// else a minus, in the text's font at `input.step_arrow`'s size, in the middle of the button.
pub(super) fn paint(
    ui: &egui::Ui,
    r: &ResolvedTheme,
    (id, place): (egui::Id, egui::Rect),
    state: WidgetState,
    (up, color): (bool, egui::Color32),
) {
    let part = mirrored(r, r.input.step_button(state));
    let look = |state: WidgetState| {
        let part = r.input.step_button(state);
        let fill = reads::fill(&part, FILL_HOME, &mut Vec::new());
        let line = stroke_width_of(&part)
            .and_then(scope::length)
            .zip(reads::stroke_color_of(&part))
            .map_or(egui::Stroke::NONE, |(width, color)| {
                egui::Stroke::new(width, color)
            });
        (fill.unwrap_or(egui::Color32::TRANSPARENT), line)
    };
    let rest = r.input.step_button(WidgetState::NONE);
    let key = (id.with("button"), None);
    let ((fill, line), _) = motion::shown(ui.ctx(), key, r, (&rest, &part), state, look);
    if fill != egui::Color32::TRANSPARENT || line != egui::Stroke::NONE {
        let square = egui::CornerRadius::ZERO;
        let corners = reads::radius_of(&part).map_or(square, |own| to_corner_radius(square, own));
        let bed = (under_line(&part), line_inset(&part));
        Outline::Box(place, corners).paint_at(ui.painter(), Some(fill), line, bed);
    }
    if line == egui::Stroke::NONE {
        native_theme_egui::paint_edges(ui.painter(), place, &part);
    }
    let mut font = egui::TextStyle::Body.resolve(ui.style());
    let icon = r.input.step_arrow(WidgetState::NONE);
    if icon.stated.contains(IconStated::SIZE)
        && let Some(size) = scope::length(icon.size)
    {
        font.size = size;
    }
    let sign = if up {
        "+"
    } else if ui.fonts_mut(|fonts| fonts.has_glyph(&font, MINUS)) {
        "\u{2212}"
    } else {
        "-"
    };
    let galley = ui.fonts_mut(|fonts| fonts.layout_no_wrap(sign.to_owned(), font, color));
    let drawn = galley.mesh_bounds;
    if drawn.is_positive() {
        let at = place.center() - drawn.center().to_vec2();
        ui.painter().galley(at, galley, color);
    }
}

/// `part` as it lies in the reading direction: its left and right lines changed over from right
/// to left.
fn mirrored(r: &ResolvedTheme, mut part: PartStyle) -> PartStyle {
    if r.context.direction == Direction::Rtl
        && let Stroke::Complex(sides) = &mut part.stroke
    {
        let sides = Arc::make_mut(sides);
        std::mem::swap(&mut sides.left, &mut sides.right);
    }
    part
}

/// A [`Note::Unmapped`] where the buttons stand beside each other and state a fill egui cannot
/// paint.
pub(super) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    if in_a_row(r) {
        let _ = reads::fill(&r.input.step_button(WidgetState::NONE), FILL_HOME, unmapped);
    }
}
