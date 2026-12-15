//! A mark as the theme shapes it (0.8.3 spec, the gpui part, G1, Marks):
//! the check mark, the half-checked mark and the arrows of
//! [`native_theme::Marks`], drawn in a square.

use std::sync::Arc;

use gpui::{
    App, Bounds, Hsla, IntoElement, LineCap, LineJoin, ParentElement as _, PathBuilder, PathStyle,
    Pixels, RenderOnce, StrokeOptions, Styled as _, Window, canvas, div, point, px,
};
use gpui_base::{LayoutDirection, Placement};
use native_theme::MarkShape;

/// A [`MarkShape`] in a square of `size`, its strokes `stroke` wide, in
/// `colour`.
///
/// `Lines` are drawn by gpui's `PathBuilder::stroke` through the points
/// scaled to `size`: round ends are discs as wide as the line on every
/// point; square ends reach half the line's width beyond the last point,
/// and corners are mitred. `Boxes` are quads, their corner radius scaled
/// with them. An arrow is stated pointing down; [`Mark::pointing`] turns
/// it, the one to the right mirrored from the one to the left, and in a
/// right-to-left layout (`LayoutDirection::global`) an arrow to one side
/// points to the other. A shape this crate does not know draws nothing.
/// The caller keeps the toolkit's own glyph where the theme has no shape.
#[derive(Clone, Debug)]
pub struct Mark {
    shape: MarkShape,
    size: Pixels,
    stroke: Pixels,
    colour: Hsla,
    to: Placement,
}

impl Mark {
    /// `shape` in a square of `size`, its strokes `stroke` wide, in
    /// `colour`, as it is stated.
    pub fn new(shape: &MarkShape, size: Pixels, stroke: Pixels, colour: Hsla) -> Self {
        Self {
            shape: shape.clone(),
            size,
            stroke,
            colour,
            to: Placement::Bottom,
        }
    }

    /// An arrow pointing `to`; as stated it points down
    /// ([`Placement::Bottom`]).
    #[must_use]
    pub fn pointing(mut self, to: Placement) -> Self {
        self.to = to;
        self
    }

    /// The way it points in a layout `rtl` (right to left) or not.
    pub(super) fn way(&self, rtl: bool) -> Placement {
        match (self.to, rtl) {
            (Placement::Left, true) => Placement::Right,
            (Placement::Right, true) => Placement::Left,
            (to, _) => to,
        }
    }
}

/// A point `[x, y]` of the square of one by one, turned from an arrow
/// pointing down to one pointing `to`: up is turned half round, left a
/// quarter clockwise, which points the arrow's tip at the left side, and
/// right is left mirrored.
fn turned([x, y]: [f32; 2], to: Placement) -> [f32; 2] {
    match to {
        Placement::Bottom => [x, y],
        Placement::Top => [1.0 - x, 1.0 - y],
        Placement::Left => [1.0 - y, x],
        Placement::Right => [y, x],
    }
}

/// A box `[left, top, width, height]` of the square of one by one, turned
/// as [`turned`] turns its corners.
fn turned_box([left, top, width, height]: [f32; 4], to: Placement) -> [f32; 4] {
    let [x0, y0] = turned([left, top], to);
    let [x1, y1] = turned([left + width, top + height], to);
    [x0.min(x1), y0.min(y1), (x1 - x0).abs(), (y1 - y0).abs()]
}

/// The lines of `shape` turned to `to`, in the square of one by one.
pub(crate) fn lines_pointing(lines: &[Arc<[[f32; 2]]>], to: Placement) -> Vec<Vec<[f32; 2]>> {
    lines
        .iter()
        .map(|line| line.iter().map(|&p| turned(p, to)).collect())
        .collect()
}

impl RenderOnce for Mark {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let to = self.way(LayoutDirection::global(cx).is_rtl());
        let Self {
            shape,
            size,
            stroke,
            colour,
            ..
        } = self;
        div().flex_none().size(size).child(
            canvas(
                |_, _, _| {},
                move |bounds: Bounds<Pixels>, (), window, _| {
                    paint(&shape, bounds, size, stroke, colour, to, window);
                },
            )
            .size_full(),
        )
    }
}

/// Paints `shape` turned to `to` in the square of `size` at `bounds`'
/// origin.
fn paint(
    shape: &MarkShape,
    bounds: Bounds<Pixels>,
    size: Pixels,
    stroke: Pixels,
    colour: Hsla,
    to: Placement,
    window: &mut Window,
) {
    let side = f32::from(size);
    let (x0, y0) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let at = |[x, y]: [f32; 2]| point(px(x0 + x * side), px(y0 + y * side));
    match shape {
        MarkShape::Lines { lines, round_ends } => {
            let width = f32::from(stroke);
            for line in lines_pointing(lines, to) {
                let style = if *round_ends {
                    StrokeOptions {
                        line_width: width,
                        ..StrokeOptions::default()
                    }
                } else {
                    StrokeOptions {
                        line_width: width,
                        line_cap: LineCap::Square,
                        line_join: LineJoin::Miter,
                        ..StrokeOptions::default()
                    }
                };
                let mut path = PathBuilder::stroke(stroke).with_style(PathStyle::Stroke(style));
                if let [first, rest @ ..] = line.as_slice() {
                    path.move_to(at(*first));
                    for p in rest {
                        path.line_to(at(*p));
                    }
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, colour);
                }
                if *round_ends {
                    let r = width / 2.0;
                    for p in &line {
                        let c = at(*p);
                        window.paint_quad(
                            gpui::fill(
                                Bounds::new(
                                    point(px(f32::from(c.x) - r), px(f32::from(c.y) - r)),
                                    gpui::size(stroke, stroke),
                                ),
                                colour,
                            )
                            .corner_radii(px(r)),
                        );
                    }
                }
            }
        }
        MarkShape::Boxes {
            boxes,
            corner_radius,
        } => {
            for &b in boxes.iter() {
                let [left, top, width, height] = turned_box(b, to);
                window.paint_quad(
                    gpui::fill(
                        Bounds::new(
                            at([left, top]),
                            gpui::size(px(width * side), px(height * side)),
                        ),
                        colour,
                    )
                    .corner_radii(px(corner_radius * side)),
                );
            }
        }
        _ => {}
    }
}
