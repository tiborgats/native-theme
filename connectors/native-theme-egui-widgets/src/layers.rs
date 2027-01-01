//! A part's own shadows under the widget that draws it (the 0.8.3 spec, E10): its outer
//! layers ([`native_theme_egui::shadow_shape`]) in a slot taken in the painter before the
//! widget paints, filled once its box is known, so they lie under the widget; a handle's inner
//! layers painted over its knob.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{CornerCurve, PartStated, PartStyle, ShadowLayer};
use native_theme_egui::{Under, edge_cover, inside_line, shadow_corners, shadow_shape_on};

/// The box a widget draws: its rectangle and corners, the fill and stroke it draws over its own
/// edge, whether the tessellator puts its edges on whole pixels (a rectangle drawn with its
/// stroke inside, `TessellationOptions::round_rects_to_pixels`), as the layers then must, and
/// the opacity the widget is faded to by its own colours, which its layers take.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Drawn {
    rect: egui::Rect,
    corners: egui::CornerRadius,
    fill: egui::Color32,
    stroke: egui::Stroke,
    /// How far in from the edge the fill ends, in points: at the stroke's inner edge, as egui's
    /// tessellator ends one, unless [`Self::filled_to`] says otherwise.
    fill_end: f32,
    snapped: bool,
    /// Whether the box is a circle, whatever corners the part states.
    circle: bool,
    opacity: Option<f32>,
}

impl Drawn {
    /// A rectangle egui draws with its stroke inside (`RectShape`, `StrokeKind::Inside`), in
    /// the look `visuals` gives it: a button's frame (`egui::Button::atom_ui`).
    pub(crate) fn boxed(rect: egui::Rect, visuals: &egui::style::WidgetVisuals) -> Self {
        Self {
            rect,
            corners: visuals.corner_radius,
            fill: visuals.weak_bg_fill,
            stroke: visuals.bg_stroke,
            fill_end: visuals.bg_stroke.width,
            snapped: true,
            circle: false,
            opacity: None,
        }
    }

    /// A rectangle `rect` egui fills with no stroke (`Painter::rect_filled`).
    pub(crate) fn filled(
        rect: egui::Rect,
        corners: egui::CornerRadius,
        fill: egui::Color32,
    ) -> Self {
        Self {
            rect,
            corners,
            fill,
            stroke: egui::Stroke::NONE,
            fill_end: 0.0,
            snapped: true,
            circle: false,
            opacity: None,
        }
    }

    /// The box `frame` paints for its response's rectangle `rect` (`egui::Frame::paint`, its
    /// stroke inside).
    pub(crate) fn framed(rect: egui::Rect, frame: &egui::Frame) -> Self {
        Self {
            rect,
            corners: frame.corner_radius,
            fill: frame.fill,
            stroke: frame.stroke,
            fill_end: frame.stroke.width,
            snapped: true,
            circle: false,
            opacity: None,
        }
    }

    /// A round handle in `rect` (a `CircleShape`): each corner as round as a corner can be, which
    /// the layers' formula cuts to half the shorter side (CSS's overlapping radii).
    pub(crate) fn round(rect: egui::Rect, fill: egui::Color32, stroke: egui::Stroke) -> Self {
        Self {
            rect,
            corners: egui::CornerRadius::same(u8::MAX),
            fill,
            stroke,
            fill_end: stroke.width,
            snapped: false,
            circle: true,
            opacity: None,
        }
    }

    /// The box with its fill ending `under_line` of its line's width in from its edge
    /// ([`crate::indicator::under_line`]), moved by as much as the line's centre, `inset` in
    /// where the part states it ([`crate::indicator::line_inset`]; `None`: half the width, as
    /// egui lays a line inside its box), lies from half the width (K215, probe FP:
    /// [`crate::indicator::fill_end`]), where this crate paints the two.
    pub(crate) fn filled_to(self, under_line: f32, inset: Option<f32>) -> Self {
        let width = self.stroke.width;
        let half = 0.5 * width;
        let at = inset.unwrap_or(half);
        Self {
            fill_end: crate::indicator::fill_end(width, under_line, at),
            ..self
        }
    }

    /// How far in from the edge the fill ends, in points.
    #[cfg(test)]
    pub(crate) fn fill_end(&self) -> f32 {
        self.fill_end
    }

    /// The box faded to `opacity` by its own colours, where it is: its layers take that fade.
    pub(crate) fn faded(self, opacity: Option<f32>) -> Self {
        Self { opacity, ..self }
    }
}

/// A place in the painter under what the widget paints next.
pub(crate) struct Slot(egui::layers::ShapeIdx);

impl Slot {
    /// The place under what `ui` paints next.
    pub(crate) fn take(ui: &egui::Ui) -> Self {
        Self(ui.painter().add(egui::Shape::Noop))
    }

    /// `part`'s outer layers under the box `drawn`; nothing where the part states no layers.
    pub(crate) fn fill(self, ui: &egui::Ui, part: &PartStyle, drawn: Drawn) {
        if let Some(shape) = shape(ui, part, drawn, false) {
            ui.painter().set(self.0, shape);
        }
    }

    /// `part`'s inner layers over the box `drawn`, the slot taken after the box and before
    /// what lies on it.
    pub(crate) fn fill_inner(self, ui: &egui::Ui, part: &PartStyle, drawn: Drawn) {
        if let Some(shape) = shape(ui, part, drawn, true) {
            ui.painter().set(self.0, shape);
        }
    }
}

/// `part`'s outer layers under the box `drawn`, which the widget paints next: painted now.
pub(crate) fn paint_outer(ui: &egui::Ui, part: &PartStyle, drawn: Drawn) {
    if let Some(shape) = shape(ui, part, drawn, false) {
        ui.painter().add(shape);
    }
}

/// `part`'s outer layers round the box `drawn` once more, cut to each of `clips` (a table's
/// corners, laid over in what lies behind it): painted now; nothing where the part states no
/// layers.
#[cfg(feature = "tables")]
pub(crate) fn paint_outer_in(ui: &egui::Ui, part: &PartStyle, drawn: Drawn, clips: &[egui::Rect]) {
    if clips.is_empty() {
        return;
    }
    if let Some(shape) = shape(ui, part, drawn, false) {
        for clip in clips {
            let clip = clip.intersect(ui.clip_rect());
            ui.painter().with_clip_rect(clip).add(shape.clone());
        }
    }
}

/// `part`'s inner layers over the box `drawn`, which the widget has painted: painted now, over
/// it.
pub(crate) fn paint_inner(ui: &egui::Ui, part: &PartStyle, drawn: Drawn) {
    if let Some(shape) = shape(ui, part, drawn, true) {
        ui.painter().add(shape);
    }
}

/// The layers of `part` of one kind under or over `drawn`.
fn shape(ui: &egui::Ui, part: &PartStyle, drawn: Drawn, inset: bool) -> Option<egui::Shape> {
    use egui::emath::GuiRounding as _;
    let layers = layers_of(part)?;
    // the layers on the curve the box is drawn on; a handle is a circle
    let (radii, curve) = shadow_corners(drawn.corners, part);
    let corners = if drawn.circle {
        (radii.map(|_| f32::INFINITY), CornerCurve::Circular)
    } else {
        (radii, curve)
    };
    let snapped = drawn.snapped && ui.ctx().tessellation_options(|o| o.round_rects_to_pixels);
    let rect = if snapped {
        drawn.rect.round_to_pixels(ui.pixels_per_point())
    } else {
        drawn.rect
    };
    let (rect, corners) = if inset {
        inside_line(rect, corners, part)
    } else {
        (rect, corners)
    };
    let mut shape = shadow_shape_on(rect, corners, layers, inset, under(ui, drawn));
    if matches!(shape, egui::Shape::Noop) {
        return None;
    }
    if let Some(opacity) = drawn.opacity {
        egui::epaint::shape_transform::adjust_colors(&mut shape, move |c| {
            *c = c.gamma_multiply(opacity);
        });
    }
    Some(shape)
}

/// Whether `part` states layers of its own.
pub(crate) fn stated(part: &PartStyle) -> bool {
    layers_of(part).is_some()
}

/// `part`'s layers where it states its shadows and some.
fn layers_of(part: &PartStyle) -> Option<&[ShadowLayer]> {
    if !part.stated.contains(PartStated::SHADOWS) {
        return None;
    }
    part.shadows.as_deref().filter(|layers| !layers.is_empty())
}

/// What a widget's layers are drawn with ([`Under`]): `ui`'s pixels per point, the context's
/// soft edge, and what the widget draws over its own edge ([`edge_cover`]).
fn under(ui: &egui::Ui, drawn: Drawn) -> Under {
    let feather = ui.ctx().tessellation_options(|o| {
        if o.feathering {
            o.feathering_size_in_pixels
        } else {
            0.0
        }
    });
    let pixels_per_point = ui.pixels_per_point();
    Under {
        pixels_per_point,
        feather,
        cover: edge_cover(drawn.fill, drawn.fill_end, drawn.stroke, pixels_per_point),
        clip: ui.clip_rect(),
    }
}
