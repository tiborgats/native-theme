//! The frames of egui's own widgets whose parts state of their boxes what egui's one rectangle
//! cannot hold ([`crate::part_box()`]): the table `style::frame_paths::frame_looks` fills when a
//! theme is compiled, and what the install plugin's output hook draws by it.

use egui::epaint::{ClippedShape, RectShape};
use egui::{Color32, CornerRadius, Rect, Shape, Stroke};
use native_theme::PartStyle;

use crate::part_box::near;

/// How far a frame's rectangle may stand off its widget's, in points: the float error of the
/// margins `Frame::paint` takes off it and adds again.
const PLACE: f32 = 0.01;

/// One frame by the line, the corners and the fill egui draws it with, and its part.
#[derive(Clone, Debug)]
pub(crate) struct Look {
    pub(super) stroke: Stroke,
    pub(super) radius: CornerRadius,
    pub(super) fill: Color32,
    /// Whether it is a `TextEdit`'s frame.
    pub(super) text_field: bool,
    pub(super) part: PartStyle,
}

/// One compiled theme's frames: empty where no part states more than egui's rectangle holds.
#[derive(Clone, Debug, Default)]
pub(crate) struct FrameLooks(Vec<Look>);

impl FrameLooks {
    /// Adds the frame `look`, once.
    pub(super) fn add(&mut self, look: Look) {
        let drawn = |l: &Look| (l.stroke, l.radius, l.fill, l.text_field);
        if !self.0.iter().any(|held| drawn(held) == drawn(&look)) {
            self.0.push(look);
        }
    }

    /// Whether the table names no frame.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The part whose frame `rect` is, a `TextEdit`'s where `field`, with the fade its colours
    /// took: exactly as written, else at one share of its fill's and its line's alpha (a disabled
    /// widget's, `Visuals::disabled_alpha`, or an area's fading in).
    fn of(&self, rect: &RectShape, field: bool) -> Option<(&PartStyle, f32)> {
        let shaped = || {
            self.0.iter().filter(|look| {
                look.text_field == field
                    && look.stroke.width == rect.stroke.width
                    && look.radius == rect.corner_radius
            })
        };
        let exact =
            shaped().find(|look| look.stroke.color == rect.stroke.color && look.fill == rect.fill);
        if let Some(look) = exact {
            return Some((&look.part, 1.0));
        }
        shaped().find_map(|look| {
            let (fill, line) = (look.fill, look.stroke.color);
            let (was, now) = if fill.a() > 0 {
                (fill.a(), rect.fill.a())
            } else {
                (line.a(), rect.stroke.color.a())
            };
            if was == 0 || now == 0 || now >= was {
                return None;
            }
            let fade = f32::from(now) / f32::from(was);
            let faded = near(fill.gamma_multiply(fade), rect.fill)
                && near(line.gamma_multiply(fade), rect.stroke.color);
            faded.then_some((&look.part, fade))
        })
    }

    /// Draws every frame of `shapes` the first of `tables` to name it holds as its part states
    /// it, one on a rectangle of `fields` by a text field's look ([`field_rects`]). A frame of
    /// egui's own widget casts no shadow, so `Frame::paint` puts it in the list as one rectangle
    /// of its own (egui-0.38.0 `src/containers/frame.rs`); one in a group of shapes is another's.
    pub(crate) fn redraw(
        tables: &[&Self],
        shapes: &mut [ClippedShape],
        fields: &[Rect],
        on: crate::Pixels,
    ) {
        if tables.iter().all(|table| table.is_empty()) {
            return;
        }
        for clipped in shapes {
            let Shape::Rect(rect) = &clipped.shape else {
                continue;
            };
            let placed = |field: &Rect| {
                (field.min - rect.rect.min).length() < PLACE
                    && (field.max - rect.rect.max).length() < PLACE
            };
            let field = fields.iter().any(placed);
            let drawn = tables
                .iter()
                .find_map(|table| table.of(rect, field))
                .and_then(|(part, fade)| crate::part_box(rect, part, on, fade));
            if let Some(drawn) = drawn {
                clipped.shape = drawn;
            }
        }
    }
}

/// The rectangles of the text fields of `viewport`'s pass just ended, where its shapes are put
/// out: egui paints a `TextEdit`'s frame on the whole rectangle of its widget (egui 0.38.1
/// `src/atomics/container_atom.rs`), the one sign that parts it from a button's with the same
/// line, corners and fill.
pub(crate) fn field_rects(ctx: &egui::Context, viewport: egui::ViewportId) -> Vec<Rect> {
    let widgets: Vec<egui::WidgetRect> = ctx.viewport_for(viewport, |viewport| {
        let layers = viewport.prev_pass.widgets.layers();
        layers.flat_map(|(_, widgets)| widgets).copied().collect()
    });
    widgets
        .into_iter()
        .filter(|widget| egui::TextEdit::load_state(ctx, widget.id).is_some())
        .map(|widget| {
            let to_global = ctx.layer_transform_to_global(widget.layer_id);
            to_global.map_or(widget.rect, |to_global| to_global * widget.rect)
        })
        .collect()
}
