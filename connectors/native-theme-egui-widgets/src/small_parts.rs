//! The small parts a theme lays on a widget's own box: the bar at the start of a selected row
//! (`list.`, `combo_box.` and `sidebar.selection_indicator`), the dot in a slider's handle, the
//! box behind a pop-up button's chevron and round an expander's arrow, and the lines at a tab and
//! a segment. Each is drawn where the theme states a fill or a line of it, and not at all where
//! it is silent.

use native_theme_egui::native_theme::{
    Color, Paint, PartStated, PartStyle, ResolvedTheme, Stroke, StrokeSide, WidgetState,
};
use native_theme_egui::{Note, egui};

use crate::indicator::{Outline, line_inset, under_line};
use crate::{fade, reads, scope};

/// A part's width and its height.
const SIZES: usize = 2;

/// The sides of a box: top, right, bottom, left.
const SIDES: usize = 4;

/// The width and the height `part` states (`min_size`), each where it is a length above 0.
pub(crate) fn size(part: &PartStyle) -> [Option<f32>; SIZES] {
    part.min_size.map(|length| {
        length
            .and_then(scope::length)
            .filter(|length| *length > 0.0)
    })
}

/// The margin `part` states on each side, `[top, right, bottom, left]`: each where stated and
/// finite, below 0 too.
pub(crate) fn margin(part: &PartStyle) -> [Option<f32>; SIDES] {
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

/// Whether `part` states anything that shows: a fill, or a line, on some of its sides alone too.
pub(crate) fn shows(part: &PartStyle) -> bool {
    let (fill, line) = look(part);
    fill.is_some() || !line.is_empty() || sided(part)
}

/// Whether `part` states lines on its sides that are no one line of egui's ([`look`]).
fn sided(part: &PartStyle) -> bool {
    reads::stroke_width_of(part).is_none()
        && native_theme_egui::edge_strokes_of(part)
            .iter()
            .any(Option::is_some)
}

/// `part` with the line of each of its sides in the colour `shown` gives it.
fn with_sides_shown(part: &PartStyle, shown: impl Fn(egui::Color32) -> egui::Color32) -> PartStyle {
    let mut part = part.clone();
    if let Stroke::Complex(sides) = &part.stroke {
        let side = |side: &StrokeSide| {
            let color = side.paint.fallback_color().map(|color| {
                let [r, g, b, a] =
                    shown(native_theme_egui::to_color32(color)).to_srgba_unmultiplied();
                Paint::Solid(Color::from_srgb8(r, g, b, a))
            });
            StrokeSide {
                width: side.width,
                paint: color.unwrap_or_else(|| side.paint.clone()),
            }
        };
        part.stroke = Stroke::sides(
            side(&sides.top),
            side(&sides.right),
            side(&sides.bottom),
            side(&sides.left),
            sides.align,
        );
    }
    part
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

/// Which of a disabled part's fill and line the theme gives a colour of its own
/// ([`fade::own_disabled`]): that colour is final, no fade over it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Own {
    pub(crate) fill: bool,
    pub(crate) line: bool,
}

/// Which colours of `part` at `state` are a disabled one's own ([`Own`]).
pub(crate) fn own(state: WidgetState, part: impl Fn(WidgetState) -> PartStyle) -> Own {
    Own {
        fill: fade::own_disabled(state, |q| fill(&part(q))).is_some(),
        line: fade::own_disabled(state, |q| reads::stroke_color_of(&part(q))).is_some(),
    }
}

/// The painter of a part of a widget whose painter may have taken a disabled `Ui`'s fade: at the
/// opacity before it, each colour but a disabled one's own ([`Own`]) then faded by itself.
pub(crate) struct Unfaded {
    pub(crate) painter: egui::Painter,
    share: f32,
}

impl Unfaded {
    /// `painter` without the fade `taken` ([`fade::outer_fade`]); `painter` itself where that is
    /// none.
    pub(crate) fn of(painter: &egui::Painter, taken: Option<(f32, f32)>) -> Self {
        let mut painter = painter.clone();
        let mut share = 1.0;
        if let Some((_, before)) = taken.filter(|(_, before)| *before > 0.0) {
            share = painter.opacity() / before;
            painter.set_opacity(before);
        }
        Self { painter, share }
    }

    /// `part`'s own box in `rect`, its fill, its line and its corners, for [`Self::painter`] to
    /// paint; nothing where it states neither fill nor line.
    pub(crate) fn shapes(&self, rect: egui::Rect, part: &PartStyle, own: Own) -> Vec<egui::Shape> {
        shapes_shown(&self.painter, rect, part, own, |color| {
            if self.share < 1.0 {
                color.gamma_multiply(self.share)
            } else {
                color
            }
        })
    }
}

/// `part`'s own box in `rect`, its fill, its line and its corners, in the colours `shown` gives
/// the part's, as a control faded as one shows them, but those of `own`, which are as stated;
/// nothing where it states neither fill nor line.
pub(crate) fn shapes_shown(
    painter: &egui::Painter,
    rect: egui::Rect,
    part: &PartStyle,
    own: Own,
    shown: impl Fn(egui::Color32) -> egui::Color32,
) -> Vec<egui::Shape> {
    let (fill, mut line) = look(part);
    let fill = fill.map(|fill| if own.fill { fill } else { shown(fill) });
    if !own.line {
        line.color = shown(line.color);
    }
    let sided = sided(part);
    if (fill.is_none() && line.is_empty() && !sided) || !rect.is_positive() {
        return Vec::new();
    }
    // the lines of sides that differ fade as the fill has; beside one that has not, by themselves
    let faded = (sided && !own.line && (fill.is_none() || own.fill))
        .then(|| with_sides_shown(part, &shown));
    let part = faded.as_ref().unwrap_or(part);
    let rect = on_pixels(painter, rect);
    // corners that differ are none of `Outline::stated_box`'s one radius
    let outline = Outline::stated_box(
        rect,
        part,
        reads::corner_radii(part).unwrap_or(egui::CornerRadius::ZERO),
    );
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

/// Paints `part`, asked at `state`, in `rect` in `ui`, whose painter may have taken a disabled
/// `Ui`'s fade ([`Unfaded`]).
pub(crate) fn paint(
    ui: &egui::Ui,
    rect: egui::Rect,
    state: WidgetState,
    part: impl Fn(WidgetState) -> PartStyle,
) {
    let on = Unfaded::of(ui.painter(), fade::outer_fade(ui));
    let shapes = on.shapes(rect, &part(state), own(state, &part));
    on.painter.extend(shapes);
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

/// The bar `part`, asked at the row's `state`, states at the start of the selected row's box `row`
/// ([`bar_place`]), for `on` to paint.
pub(crate) fn bar(
    on: &Unfaded,
    row: egui::Rect,
    (state, rtl): (WidgetState, bool),
    part: impl Fn(WidgetState) -> PartStyle,
) -> Vec<egui::Shape> {
    let stated = part(state);
    if !shows(&stated) {
        return Vec::new();
    }
    bar_place(row, &stated, rtl)
        .map(|place| on.shapes(place, &stated, own(state, &part)))
        .unwrap_or_default()
}

/// Paints [`bar`] in `ui`, whose painter has taken the fade `taken`.
pub(crate) fn paint_bar(
    ui: &egui::Ui,
    taken: Option<(f32, f32)>,
    row: egui::Rect,
    of: (WidgetState, bool),
    part: impl Fn(WidgetState) -> PartStyle,
) {
    let on = Unfaded::of(ui.painter(), taken);
    on.painter.extend(bar(&on, row, of, part));
}

/// The place of the box `combo_box.arrow_button` states behind the chevron of `field`, whose arrow
/// stands in `column`: of its stated size, as wide as the room where it states no width and as
/// high as the field where no height, in the middle of the field's height and of what its margins
/// at the two sides leave of the column, the two exchanged where `exchanged`. `None` where it
/// states neither a size, a fill nor a line.
pub(crate) fn arrow_button(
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

/// The place of the box `combo_box.edit_arrow_button` states behind the arrow of an editable
/// drop-down in its whole `frame`: `part`'s margins from the frame's edges, its stated width at
/// the trailing edge, the left one from right to left (`rtl`), and its stated height in the middle
/// of what the margins leave, else all of that. `None` where it states no width.
pub(crate) fn end_area(part: &PartStyle, frame: egui::Rect, rtl: bool) -> Option<egui::Rect> {
    let [width, height] = size(part);
    let width = width?;
    let [top, right, bottom, left] = margin(part).map(Option::unwrap_or_default);
    let x = if rtl {
        frame.left() + left
    } else {
        frame.right() - right - width
    };
    let room = egui::Rangef::new(frame.top() + top, frame.bottom() - bottom);
    let high = height.unwrap_or(room.span());
    let place = egui::Rect::from_min_size(
        egui::pos2(x, room.center() - 0.5 * high),
        egui::vec2(width, high),
    );
    place.is_positive().then_some(place)
}

/// Whether `part`'s fill is a linear gradient.
fn graded(part: &PartStyle) -> bool {
    let mut filled = PartStyle::default();
    filled.fill = part.fill.clone();
    filled.stated = PartStated::FILL;
    part.stated.contains(PartStated::FILL) && native_theme_egui::needs_part_box(&filled)
}

/// A [`Note::Unmapped`] in `unmapped` at the home of each of the theme `r`'s small parts whose
/// fill egui cannot draw, as layers that are all gradients: at rest, and a selected row's bar;
/// and of a linear gradient in a dialog's button row, which is filled in the colour halfway along
/// it.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    if graded(&r.dialog.button_row) {
        unmapped.push(Note::unmapped("dialog.button_row.fill"));
    }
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
            r.combo_box.arrow_button(rest),
            "combo_box.arrow_button(NONE).fill",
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
