//! The arrow between a popover and what it belongs to (`popover.arrow`).

use iced_core::svg::{self, Svg};
use iced_core::{Color, Point, Rectangle, Size, Vector};
use iced_widget::tooltip::Position;
use native_theme::{PartStated, ResolvedTheme};

use crate::Mapped;
use crate::opacity::ink;
use crate::paint::Look;

/// The theme's arrow: a triangle whose foot is on the panel's edge and whose
/// tip points away from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Arrow {
    /// Along the panel's edge.
    width: f32,
    /// From the panel's edge to the tip.
    height: f32,
    color: Color,
    /// How far under the panel's edge the foot goes: the panel's line, which
    /// does not cross it.
    foot: f32,
    /// The panel's largest corner radius, which the foot keeps clear of.
    corner: f32,
}

impl Arrow {
    /// `r`'s arrow, in its own fill or else its panel's; `None` where the
    /// theme states no least width or no least height for it, or no fill.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where a fill or the panel's line cannot be drawn.
    pub(super) fn of(r: &ResolvedTheme) -> Mapped<Option<Self>> {
        let part = &r.popover.arrow;
        let [width, height] =
            (part.min_size).map(|side| side.filter(|side| side.is_finite() && *side > 0.0));
        let Some((width, height)) = width.zip(height) else {
            return Ok(None);
        };
        let panel = Look::of(&r.popover.panel, "popover.panel", None)?;
        let fill = if part.stated.contains(PartStated::FILL) {
            crate::fill_of(part, "popover.arrow")?
        } else {
            panel.fill()
        };
        Ok(fill.map(|color| Self {
            width,
            height,
            color,
            foot: panel.line_width(),
            corner: panel.radii().into_iter().fold(0.0, f32::max),
        }))
    }

    /// The arrow's room beside a panel that stands on the side `position` of
    /// its anchor.
    pub(super) fn room(self, position: Position) -> Size {
        match position {
            Position::Top | Position::Bottom => Size::new(0.0, self.height),
            Position::Left | Position::Right => Size::new(self.height, 0.0),
            Position::FollowCursor => Size::ZERO,
        }
    }

    /// How far the arrow's room moves the panel.
    pub(super) fn shift(self, position: Position) -> Vector {
        match position {
            Position::Bottom => Vector::new(0.0, self.height),
            Position::Right => Vector::new(self.height, 0.0),
            Position::Top | Position::Left | Position::FollowCursor => Vector::ZERO,
        }
    }

    /// How far under the panel's edge the foot goes at `scale`: the panel's
    /// line, and a pixel under an opaque arrow too, so that no seam shows. By
    /// the arrow's own colour, so that the foot stays where it is while the
    /// popover fades.
    fn depth(self, scale: f32) -> f32 {
        let under = if self.color.a < 1.0 { 0.0 } else { 1.0 / scale };
        self.foot.max(under)
    }

    /// Draws the arrow of `panel`, which stands on the side `position` of its
    /// anchor: its tip `along` the panel's edge from the panel's left or top,
    /// in its middle where `None`, as near to it as the round corners leave
    /// room for the foot.
    pub(super) fn draw<Renderer: svg::Renderer>(
        self,
        renderer: &mut Renderer,
        panel: Rectangle,
        (position, along): (Position, Option<f32>),
        clip: &Rectangle,
    ) {
        let color = ink(self.color);
        if color.a <= 0.0 {
            return;
        }
        let scale = crate::scale::current();
        let foot = self.depth(scale);
        let middle = |long: f32| {
            let half = self.width / 2.0;
            let (first, last) = (self.corner + half, long - self.corner - half);
            match along.filter(|at| at.is_finite() && first <= last) {
                Some(at) => at.clamp(first, last),
                None => long / 2.0,
            }
        };
        // A point `a` along the edge from the tip's place, `out` of the panel.
        let point = |a: f32, out: f32| match position {
            Position::Bottom => Point::new(panel.x + middle(panel.width) + a, panel.y - out),
            Position::Right => Point::new(panel.x - out, panel.y + middle(panel.height) + a),
            Position::Left => Point::new(
                panel.x + panel.width + out,
                panel.y + middle(panel.height) + a,
            ),
            Position::Top | Position::FollowCursor => Point::new(
                panel.x + middle(panel.width) + a,
                panel.y + panel.height + out,
            ),
        };
        let half = self.width / 2.0;
        let corners = [
            point(-half, -foot),
            point(-half, 0.0),
            point(0.0, self.height),
            point(half, 0.0),
            point(half, -foot),
        ];
        let Some((svg, bounds)) = polygon(&corners, scale) else {
            return;
        };
        let svg = Svg::new(svg)
            .color(Color { a: 1.0, ..color })
            .opacity(color.a.min(1.0));
        // Over the panel, whose parts may lie in a layer of their own.
        if let Some(clip) = clip.intersection(&bounds) {
            renderer.with_layer(clip, |renderer| renderer.draw_svg(svg, bounds, clip));
        }
    }
}

/// The filled polygon of `corners` at `scale`, and the whole physical pixels
/// it lies on, which both renderers draw it in as it is written.
fn polygon(corners: &[Point], scale: f32) -> Option<(svg::Handle, Rectangle)> {
    let edge = |of: fn(&Point) -> f32, pick: fn(f32, f32) -> f32| {
        corners.iter().map(of).reduce(pick).map(|at| at * scale)
    };
    let (left, top) = (
        edge(|p| p.x, f32::min)?.floor(),
        edge(|p| p.y, f32::min)?.floor(),
    );
    let (right, bottom) = (
        edge(|p| p.x, f32::max)?.ceil(),
        edge(|p| p.y, f32::max)?.ceil(),
    );
    let (width, height) = (right - left, bottom - top);
    if !(width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0) {
        return None;
    }
    let points: Vec<String> = corners
        .iter()
        .map(|p| format!("{},{}", p.x * scale - left, p.y * scale - top))
        .collect();
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\">\
         <polygon fill=\"#000\" points=\"{}\"/></svg>",
        points.join(" ")
    );
    let bounds = Rectangle {
        x: left / scale,
        y: top / scale,
        width: width / scale,
        height: height / scale,
    };
    Some((svg::Handle::from_memory(svg.into_bytes()), bounds))
}

#[cfg(test)]
mod tests;
