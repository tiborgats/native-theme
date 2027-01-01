//! The small parts a theme lays on a widget's own box: the bar at the start of a selected row
//! (`list.`, `combo_box.` and `sidebar.selection_indicator`), the dot in a slider's handle, the
//! box behind a pop-up button's chevron and round an expander's arrow, and the lines at a tab and
//! a segment. Each is drawn where the theme states a fill or a line of it, and not at all where
//! it is silent.

use native_theme_egui::native_theme::{PartStated, PartStyle, ResolvedTheme, WidgetState};
use native_theme_egui::{Note, egui};

use crate::indicator::{Outline, line_inset, under_line};
use crate::{reads, scope};

/// The width and the height `part` states (`min_size`), each where it is a length above 0.
pub(crate) fn size(part: &PartStyle) -> [Option<f32>; 2] {
    part.min_size.map(|length| {
        length
            .and_then(scope::length)
            .filter(|length| *length > 0.0)
    })
}

/// The margin `part` states on each side, `[top, right, bottom, left]`: each where stated and
/// finite, below 0 too.
pub(crate) fn margin(part: &PartStyle) -> [Option<f32>; 4] {
    let side = |flag: PartStated, length: f32| {
        (part.stated.contains(flag) && length.is_finite()).then_some(length)
    };
    [
        side(PartStated::MARGIN_TOP, part.margin.top),
        side(PartStated::MARGIN_RIGHT, part.margin.right),
        side(PartStated::MARGIN_BOTTOM, part.margin.bottom),
        side(PartStated::MARGIN_LEFT, part.margin.left),
    ]
}

/// Whether `part` states anything that shows: a fill or a line.
pub(crate) fn shows(part: &PartStyle) -> bool {
    let (fill, line) = look(part);
    fill.is_some() || !line.is_empty()
}

/// `part`'s fill where it states one that shows; one egui cannot draw is none ([`noted`]).
pub(crate) fn fill(part: &PartStyle) -> Option<egui::Color32> {
    let fill = reads::fill_of(part, "fill").ok().flatten();
    fill.filter(|fill| fill.a() > 0)
}

/// `part`'s fill ([`fill`]) and its line.
fn look(part: &PartStyle) -> (Option<egui::Color32>, egui::Stroke) {
    let fill = fill(part);
    let line = reads::stroke_width_of(part)
        .and_then(scope::length)
        .zip(reads::stroke_color_of(part))
        .map(|(width, color)| {
            let over = native_theme_egui::stroke_color_over(part, color, fill);
            egui::Stroke::new(width, over)
        });
    (fill, line.unwrap_or(egui::Stroke::NONE))
}

/// `part`'s own box in `rect`, its fill, its line and its corners; nothing where it states
/// neither fill nor line.
pub(crate) fn shapes(
    painter: &egui::Painter,
    rect: egui::Rect,
    part: &PartStyle,
) -> Vec<egui::Shape> {
    shapes_shown(painter, rect, part, |color| color)
}

/// [`shapes`] in the colours `shown` gives the part's own, as a control faded as one shows them.
pub(crate) fn shapes_shown(
    painter: &egui::Painter,
    rect: egui::Rect,
    part: &PartStyle,
    shown: impl Fn(egui::Color32) -> egui::Color32,
) -> Vec<egui::Shape> {
    let (fill, mut line) = look(part);
    let fill = fill.map(&shown);
    line.color = shown(line.color);
    if (fill.is_none() && line.is_empty()) || !rect.is_positive() {
        return Vec::new();
    }
    let rect = on_pixels(painter, rect);
    let outline = Outline::stated_box(rect, part, egui::CornerRadius::ZERO);
    match outline.part_shape(painter, part, fill, line) {
        Some(shape) => vec![shape],
        None => outline.shapes_at(painter, fill, line, (under_line(part), line_inset(part))),
    }
}

/// `rect` on whole device pixels, as wide and as high wherever it stands
/// ([`native_theme_egui::pixels::whole_rect`]), where egui lays its boxes on them
/// ([`Outline::snapped`]).
fn on_pixels(painter: &egui::Painter, rect: egui::Rect) -> egui::Rect {
    let rounded = painter
        .ctx()
        .tessellation_options(|o| o.round_rects_to_pixels);
    if rounded && !Outline::at_logical_place(painter) {
        native_theme_egui::pixels::whole_rect(rect, painter.pixels_per_point())
    } else {
        rect
    }
}

/// Paints [`shapes`].
pub(crate) fn paint(painter: &egui::Painter, rect: egui::Rect, part: &PartStyle) {
    painter.extend(shapes(painter, rect, part));
}

/// The place of the bar `part` states in the selected row's box `row`: its stated width, its
/// margin from the row's edge at the start, the right one from right to left (`rtl`), and its
/// stated height in the middle of what the margin leaves of the row's, or from the row's upper or
/// lower edge where the margin states that side alone; all the margin leaves where no height is
/// stated. `None` where it states no width.
pub(crate) fn bar_place(row: egui::Rect, part: &PartStyle, rtl: bool) -> Option<egui::Rect> {
    let [width, height] = size(part);
    let width = width?;
    let [top, right, bottom, left] = margin(part);
    let start = if rtl { right } else { left }.unwrap_or_default();
    let x = if rtl {
        row.right() - start - width
    } else {
        row.left() + start
    };
    let high = height
        .unwrap_or_else(|| row.height() - top.unwrap_or_default() - bottom.unwrap_or_default());
    let y = match (top, bottom) {
        (Some(top), None) => row.top() + top,
        (None, Some(bottom)) => row.bottom() - bottom - high,
        (Some(top), Some(bottom)) => row.center().y + 0.5 * (top - bottom - high),
        (None, None) => row.center().y - 0.5 * high,
    };
    let place = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(width, high));
    place.is_positive().then_some(place)
}

/// The bar `part` states at the start of the selected row's box `row` ([`bar_place`]).
pub(crate) fn bar(
    painter: &egui::Painter,
    row: egui::Rect,
    part: &PartStyle,
    rtl: bool,
) -> Vec<egui::Shape> {
    if !shows(part) {
        return Vec::new();
    }
    bar_place(row, part, rtl)
        .map(|place| shapes(painter, place, part))
        .unwrap_or_default()
}

/// The place of the box `combo_box.arrow_area` states behind the chevron of `field`, whose arrow
/// stands in `column`: of its stated size, as wide as the room where it states no width and as
/// high as the field where no height, in the middle of the field's height and of what its margins
/// at the two sides leave of the column, the two exchanged where `exchanged`. `None` where it
/// states neither a size, a fill nor a line.
pub(crate) fn arrow_area(
    part: &PartStyle,
    column: egui::Rangef,
    field: egui::Rect,
    exchanged: bool,
) -> Option<egui::Rect> {
    let [width, height] = size(part);
    if width.is_none() && height.is_none() && !shows(part) {
        return None;
    }
    let [_, right, _, left] = margin(part).map(Option::unwrap_or_default);
    let (left, right) = if exchanged {
        (right, left)
    } else {
        (left, right)
    };
    let room = egui::Rangef::new(column.min + left, column.max - right);
    let centre = egui::pos2(room.center(), field.center().y);
    let size = egui::vec2(
        width.unwrap_or(room.span()),
        height.unwrap_or(field.height()),
    );
    let place = egui::Rect::from_center_size(centre, size);
    place.is_positive().then_some(place)
}

/// A [`Note::Unmapped`] in `unmapped` at the home of each of the theme `r`'s small parts whose
/// fill egui cannot draw, as layers that are all gradients: at rest, and a selected row's bar.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    let (rest, chosen) = (WidgetState::NONE, WidgetState::SELECTED);
    for (part, home) in [
        (
            r.list.selection_indicator(chosen),
            "list.selection_indicator(SELECTED).fill",
        ),
        (
            r.combo_box.selection_indicator(chosen),
            "combo_box.selection_indicator(SELECTED).fill",
        ),
        (
            r.sidebar.selection_indicator(chosen),
            "sidebar.selection_indicator(SELECTED).fill",
        ),
        (
            r.combo_box.arrow_area(rest),
            "combo_box.arrow_area(NONE).fill",
        ),
        (r.slider.thumb_dot(rest), "slider.thumb_dot(NONE).fill"),
        (r.dialog.button_row.clone(), "dialog.button_row.fill"),
        (
            r.expander.arrow_button(rest),
            "expander.arrow_button(NONE).fill",
        ),
        (
            r.segmented_control.indicator(chosen),
            "segmented_control.indicator(SELECTED).fill",
        ),
        (r.tab.separator(rest), "tab.separator(NONE).fill"),
    ] {
        let _ = reads::fill(&part, home, unmapped);
    }
}
