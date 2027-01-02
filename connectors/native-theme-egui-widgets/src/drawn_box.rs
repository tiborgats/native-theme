//! The box of a part whose margin is paint alone (`tab.tab`, `segmented_control.segment`): the
//! distance of its fill, line and corners from the sides of the place its widget takes, below
//! zero where it reaches over the neighbours. The place and the label do not move with it.

use native_theme_egui::egui::{self, layers::ShapeIdx};
use native_theme_egui::native_theme::{PartStated, PartStyle};

use crate::text;

/// How far inside its place a button's frame may be painted and still be it, in points: what
/// egui's rounding of a laid `Ui` leaves.
const NEAR: f32 = 0.5;

/// `part`'s margin, top, right, bottom, left, none on a side it states no finite one for.
fn margin(part: &PartStyle) -> [f32; 4] {
    let side = |bit: PartStated, length: f32| {
        if part.stated.contains(bit) && length.is_finite() {
            length
        } else {
            f32::default()
        }
    };
    let m = &part.margin;
    [
        side(PartStated::MARGIN_TOP, m.top),
        side(PartStated::MARGIN_RIGHT, m.right),
        side(PartStated::MARGIN_BOTTOM, m.bottom),
        side(PartStated::MARGIN_LEFT, m.left),
    ]
}

/// Where `part`'s box is drawn for a widget at `place`.
pub(crate) fn of(part: &PartStyle, place: egui::Rect) -> egui::Rect {
    let [top, right, bottom, left] = margin(part);
    let min = egui::pos2(place.min.x + left, place.min.y + top);
    let max = egui::pos2(place.max.x - right, place.max.y - bottom);
    egui::Rect::from_min_max(min, max.max(min))
}

/// A place in `ui`'s layer under what is painted next, for the box of the neighbour painted after
/// it ([`lay`]'s `below`), where `part`'s box reaches over its neighbours.
pub(crate) fn under(ui: &egui::Ui, part: &PartStyle) -> Option<ShapeIdx> {
    let reaches = margin(part).into_iter().any(|side| side < 0.0);
    reaches.then(|| ui.painter().add(egui::Shape::Noop))
}

/// Moves the frame of the button at `place`, the first rectangle painted over the whole of it in
/// `ui`'s layer since `first` was the next, and its shadow with it, to where `part`'s box is drawn
/// ([`of`]); and, where `below` is given, to that place ([`under`]).
pub(crate) fn lay(
    ui: &egui::Ui,
    (first, below): (ShapeIdx, Option<ShapeIdx>),
    place: egui::Rect,
    part: &PartStyle,
) {
    let moved = margin(part).into_iter().any(|side| side != 0.0);
    if !moved && below.is_none() {
        return;
    }
    let mut found = false;
    let mut lowered = None;
    text::each_shape(ui, first, |shape| {
        if found || !is_frame(shape, place) {
            return;
        }
        found = true;
        shift(shape, part);
        if below.is_some() {
            lowered = Some(std::mem::replace(shape, egui::Shape::Noop));
        }
    });
    if let Some((at, frame)) = below.zip(lowered) {
        ui.ctx().graphics_mut(|graphics| {
            let list = graphics.entry(ui.layer_id());
            list.mutate_shape(at, |clipped| clipped.shape = frame);
        });
    }
}

/// Whether `shape` is a rectangle over the whole of `place`, or a group that holds one.
fn is_frame(shape: &egui::Shape, place: egui::Rect) -> bool {
    match shape {
        egui::Shape::Rect(shape) => shape.rect.expand(NEAR).contains_rect(place),
        egui::Shape::Vec(shapes) => shapes.iter().any(|shape| is_frame(shape, place)),
        _ => false,
    }
}

/// Lays every rectangle of `shape` at `part`'s margin from where it lies.
fn shift(shape: &mut egui::Shape, part: &PartStyle) {
    match shape {
        egui::Shape::Rect(shape) => shape.rect = of(part, shape.rect),
        egui::Shape::Vec(shapes) => shapes.iter_mut().for_each(|shape| shift(shape, part)),
        _ => {}
    }
}
