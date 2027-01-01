//! The frames of egui's own widgets whose parts state of their boxes what egui's one rectangle
//! cannot hold ([`crate::part_box()`]): the table `style::frame_paths::frame_looks` fills when a
//! theme is compiled, and what the install plugin's output hook draws by it.

use egui::epaint::{ClippedShape, RectShape};
use egui::{Color32, CornerRadius, Shape, Stroke};
use native_theme::PartStyle;

use crate::part_box::near;

/// One compiled theme's frames by the line, the corners and the fill egui draws each with, and
/// its part: empty where no part states more than egui's rectangle holds.
#[derive(Clone, Debug, Default)]
pub(crate) struct FrameLooks(Vec<(Stroke, CornerRadius, Color32, PartStyle)>);

impl FrameLooks {
    /// Adds the frame drawn with `stroke`, `radius` and `fill`, once.
    pub(super) fn add(
        &mut self,
        stroke: Stroke,
        radius: CornerRadius,
        fill: Color32,
        part: PartStyle,
    ) {
        let held = self
            .0
            .iter()
            .any(|(s, r, f, _)| (*s, *r, *f) == (stroke, radius, fill));
        if !held {
            self.0.push((stroke, radius, fill, part));
        }
    }

    /// Whether the table names no frame.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The part whose frame `rect` is, with the fade its colours took: exactly as written, else
    /// at one share of its fill's and its line's alpha (a disabled widget's,
    /// `Visuals::disabled_alpha`, or an area's fading in).
    fn of(&self, rect: &RectShape) -> Option<(&PartStyle, f32)> {
        let shaped = || {
            self.0.iter().filter(|(stroke, radius, _, _)| {
                stroke.width == rect.stroke.width && *radius == rect.corner_radius
            })
        };
        let exact = shaped()
            .find(|(stroke, _, fill, _)| stroke.color == rect.stroke.color && *fill == rect.fill);
        if let Some((_, _, _, part)) = exact {
            return Some((part, 1.0));
        }
        shaped().find_map(|(stroke, _, fill, part)| {
            let (was, now) = if fill.a() > 0 {
                (fill.a(), rect.fill.a())
            } else {
                (stroke.color.a(), rect.stroke.color.a())
            };
            if was == 0 || now == 0 || now >= was {
                return None;
            }
            let fade = f32::from(now) / f32::from(was);
            let faded = near(fill.gamma_multiply(fade), rect.fill)
                && near(stroke.color.gamma_multiply(fade), rect.stroke.color);
            faded.then_some((part, fade))
        })
    }

    /// Draws every frame of `shapes` the first of `tables` to name it holds as its part states
    /// it. A frame of egui's own widget casts no shadow, so `Frame::paint` puts it in the list
    /// as one rectangle of its own (egui-0.38.0 `src/containers/frame.rs`); one in a group of
    /// shapes is another's.
    pub(crate) fn redraw(tables: &[&Self], shapes: &mut [ClippedShape], on: crate::Pixels) {
        if tables.iter().all(|table| table.is_empty()) {
            return;
        }
        for clipped in shapes {
            let Shape::Rect(rect) = &clipped.shape else {
                continue;
            };
            let drawn = tables
                .iter()
                .find_map(|table| table.of(rect))
                .and_then(|(part, fade)| crate::part_box(rect, part, on, fade));
            if let Some(drawn) = drawn {
                clipped.shape = drawn;
            }
        }
    }
}
