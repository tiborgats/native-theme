//! A number field's two step buttons: their places, one above the other or beside each other
//! (`input.step_buttons`), and where they stand beside each other their boxes
//! (`input.step_button`) and signs.

use std::sync::Arc;

use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    Direction, IconStated, PartStated, PartStyle, ResolvedTheme, StepButtons, Stroke, WidgetState,
};
use native_theme_egui::{Note, edge_strokes_of, stroke_width_of};

use crate::indicator::{Outline, line_inset, under_line};
use crate::{fade, motion, reads, scope};

const FILL_HOME: &str = "input.step_button(NONE).fill";

/// The minus sign, drawn as a hyphen in a font without it.
const MINUS: char = '−';

/// Whether the buttons stand beside each other.
pub(super) fn in_a_row(r: &ResolvedTheme) -> bool {
    matches!(r.input.step_buttons, Some(StepButtons::Row { .. }))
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

/// The box of a button in `place` with the corners `own`, kept inside the line of the field in
/// `field`: cut to it, and each corner at least as round as leaves the field's own uncovered.
fn inside(
    ui: &egui::Ui,
    r: &ResolvedTheme,
    field: egui::Rect,
    (place, own): (egui::Rect, egui::CornerRadius),
) -> (egui::Rect, egui::CornerRadius) {
    let part = r.input.field(WidgetState::NONE);
    let line = stroke_width_of(&part)
        .and_then(scope::length)
        .unwrap_or_default();
    let (width, height) = (Some(field.width()), Some(field.height()));
    let outer = match reads::radius(&part, width, height) {
        Some(radius) => radius,
        None => f32::from(ui.visuals().widgets.inactive.corner_radius.nw),
    };
    let (field, radius) = (field.shrink(line), outer - line);
    let place = place.intersect(field);
    let (left, right) = (place.left() - field.left(), field.right() - place.right());
    let (top, bottom) = (place.top() - field.top(), field.bottom() - place.bottom());
    // as far from the field's corner on one axis as `radius`, a square corner covers nothing of it
    let least =
        |own: u8, across: f32, along: f32| own.max(u8_ceil((radius - across.max(along)).max(0.0)));
    let corners = egui::CornerRadius {
        nw: least(own.nw, left, top),
        ne: least(own.ne, right, top),
        sw: least(own.sw, left, bottom),
        se: least(own.se, right, bottom),
    };
    (place, corners)
}

/// `radius` in whole points, rounded up.
fn u8_ceil(radius: f32) -> u8 {
    to_corner_radius(egui::CornerRadius::ZERO, radius.ceil()).nw
}

/// Paints the button `id` of a row in `place` at `state`, in the field in `field`:
/// `input.step_button`'s fill and line there, changing as the part states, at the opacity it
/// states, inside the field's line and corners, and over them its sign in `color`, a plus where
/// `up`, else a minus, in the text's font at `input.step_arrow`'s size, in the middle of the
/// button.
pub(super) fn paint(
    ui: &egui::Ui,
    r: &ResolvedTheme,
    (id, place, field): (egui::Id, egui::Rect, egui::Rect),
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
    let square = egui::CornerRadius::ZERO;
    let own = reads::radius_of(&part).map_or(square, |own| to_corner_radius(square, own));
    let (bed, corners) = inside(ui, r, field, (place, own));
    let mut painter = ui.painter().clone();
    if part.stated.contains(PartStated::OPACITY) {
        painter.multiply_opacity(part.opacity);
    }
    if fill != egui::Color32::TRANSPARENT || line != egui::Stroke::NONE {
        let under = (under_line(&part), line_inset(&part));
        Outline::Box(bed, corners).paint_at(&painter, Some(fill), line, under);
    }
    if line == egui::Stroke::NONE {
        native_theme_egui::paint_edges(&painter, bed, &part);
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
        let at = crate::vectors::between(drawn.center(), place.center());
        ui.painter().galley(at.to_pos2(), galley, color);
    }
}

/// The fill and the line `r` gives a disabled button's box of its own
/// ([`fade::own_disabled`]), which a disabled field's fade leaves as they are; none where the
/// theme states an opacity for it, which is the button's own fade and lies under the field's
/// (gnome-rows.md GN-89.31).
pub(super) fn own_disabled(r: &ResolvedTheme) -> [Option<egui::Color32>; 2] {
    let part = |q| r.input.step_button(q);
    let off = WidgetState::DISABLED;
    if !in_a_row(r) || part(off).stated.contains(PartStated::OPACITY) {
        return [None; 2];
    }
    let line = |q| edge_strokes_of(&part(q)).into_iter().flatten().next();
    [
        fade::own_disabled(off, |q| reads::fill_of(&part(q), FILL_HOME).ok().flatten()),
        fade::own_disabled(off, |q| line(q).map(|line| line.color)),
    ]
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
