//! A part's box where its theme states of it what egui's one rectangle cannot hold: a linear
//! gradient, a side with a line of its own, a continuous corner (the connector's
//! [`native_theme_egui::part_box()`]). The boxes this crate paints are drawn so as they are
//! painted ([`crate::indicator::Outline::paint_part`]), those egui paints for it in their place
//! once they are ([`restate`]).

use std::borrow::Cow;

use native_theme_egui::egui;
use native_theme_egui::egui::epaint::RectShape;
use native_theme_egui::native_theme::{
    Color, CornerCurve, Paint, PartStated, PartStyle, Stroke, StrokeSide,
};
use native_theme_egui::{PixelGrid, needs_part_box, part_box, stroke_color_over};

use crate::reads;
use crate::vectors::between;

/// How far apart two lines' widths, in points, are one.
const SAME_WIDTH: f32 = 0.001;

/// The fade that takes `stated` to `painted`, 1 where they are one; `None` where no fade does,
/// and the colour is another's.
fn fade_of(stated: egui::Color32, painted: egui::Color32) -> Option<f32> {
    let near = |color: egui::Color32| {
        color
            .to_array()
            .iter()
            .zip(painted.to_array())
            .all(|(a, b)| a.abs_diff(b) <= 1)
    };
    if near(stated) {
        return Some(1.0);
    }
    let fade = f32::from(painted.a()) / f32::from(stated.a());
    (fade > 0.0 && fade < 1.0 && near(stated.gamma_multiply(fade))).then_some(fade)
}

/// `stroke`, whose sides but one have one line ([`Stroke::prevailing`]), with that line in the
/// colour `painted`, which has taken the fade `fade`, and the one side as it is stated; `None`
/// where every side has one line.
fn recoloured(stroke: &Stroke, painted: egui::Color32, fade: f32) -> Option<Stroke> {
    let (Stroke::Complex(sides), Stroke::Uniform { color, .. }) = (stroke, stroke.prevailing())
    else {
        return None;
    };
    let shared = Paint::Solid(color);
    let all = [&sides.top, &sides.right, &sides.bottom, &sides.left];
    if fade <= 0.0 || all.iter().all(|side| side.paint == shared) {
        return None;
    }
    let [r, g, b, a] = painted.to_srgba_unmultiplied();
    let painted = Paint::Solid(Color::from_srgb8(r, g, b, a).mul_alpha(1.0 / fade));
    let [top, right, bottom, left] = all.map(|side| StrokeSide {
        width: side.width,
        paint: if side.paint == shared {
            painted.clone()
        } else {
            side.paint.clone()
        },
    });
    Some(Stroke::sides(top, right, bottom, left, sides.align))
}

/// `painted`, the rectangle of `part`'s box with its stroke inside, as `part` states it; `None`
/// where it states no more than the rectangle holds. A fill or a line in other colours than the
/// part's, the application's, a mix of two states on the way from the one to the other, or a
/// disabled look mixed with the ground, is kept as painted, on the part's corners; a side the
/// part states in a colour of its own keeps that beside such a line of the stated width. The
/// stated colours fade as the painted ones have, by `opacity` where neither is the part's.
pub(crate) fn shape(
    painted: &RectShape,
    part: &PartStyle,
    on: PixelGrid,
    opacity: f32,
) -> Option<egui::Shape> {
    if !needs_part_box(part) {
        return None;
    }
    let fill = reads::fill_of(part, "fill").ok().flatten();
    let filled = fill.and_then(|fill| fade_of(fill, painted.fill));
    // the line as the theme states it, and as it shows over the part's fill
    let stated = reads::stroke_color_of(part).zip(reads::stroke_width_of(part));
    let over = stated.map(|(color, _)| stroke_color_over(part, color, fill));
    let lined = stated
        .filter(|(_, width)| (width - painted.stroke.width).abs() < SAME_WIDTH)
        .and_then(|(color, _)| {
            [Some(color), over]
                .into_iter()
                .flatten()
                .find_map(|color| fade_of(color, painted.stroke.color))
        });
    let fade = filled.or(lined).unwrap_or(opacity);
    // a stroke on some sides, which no colour of egui's one line stands for
    let sided = part.stated.contains(PartStated::STROKE)
        && matches!(part.stroke.prevailing(), Stroke::Complex(_));
    let mut part = part.clone();
    let mut kept = PartStated::default();
    if filled.is_none() {
        kept |= PartStated::FILL;
    }
    if lined.is_none() && !sided {
        // the sides of one line in the colour painted, a side of its own in its own
        let as_wide = stated.filter(|(_, width)| (width - painted.stroke.width).abs() < SAME_WIDTH);
        match as_wide.and_then(|_| recoloured(&part.stroke, painted.stroke.color, fade)) {
            Some(stroke) => part.stroke = stroke,
            None => kept |= PartStated::STROKE,
        }
    }
    part.stated = part.stated.difference(kept);
    let mut painted = painted.clone();
    if let Some(over) = over.filter(|_| lined.is_some()) {
        painted.stroke.color = over.gamma_multiply(fade);
    }
    part_box(&painted, &part, on, fade)
}

/// How far apart two places, in points, are one: below a pixel at any scale.
const PLACE: f32 = 0.1;

/// `part` as a tool button's box `rect` draws it: a square whose radius is half its side is a
/// circle, where the theme states the continuous curve too (`ToolbarWidget::button`).
pub(crate) fn tool_box(part: &PartStyle, rect: egui::Rect) -> Cow<'_, PartStyle> {
    let square = (rect.width() - rect.height()).abs() < PLACE;
    let half = 0.5 * rect.width().min(rect.height());
    let round = native_theme_egui::corners_of(part)
        .is_some_and(|radii| radii.iter().all(|radius| *radius > half - PLACE));
    if !(square && round) || part.corners.curve == CornerCurve::Circular {
        return Cow::Borrowed(part);
    }
    let mut part = part.clone();
    part.corners.curve = CornerCurve::Circular;
    Cow::Owned(part)
}

/// Draws the rectangle egui painted round `rect` in `ui`'s layer since `first` was the next
/// shape as `part`, whose box it is, states it ([`shape`]); nothing changes where it states no
/// more than the rectangle holds.
pub(crate) fn restate(
    ui: &egui::Ui,
    first: egui::layers::ShapeIdx,
    rect: egui::Rect,
    part: &PartStyle,
) {
    if !needs_part_box(part) {
        return;
    }
    let (on, opacity) = (PixelGrid::of(ui.ctx()), ui.painter().opacity());
    let mut done = false;
    crate::text::each_shape(ui, first, |painted| {
        let egui::Shape::Rect(frame) = &*painted else {
            return;
        };
        let round_it = between(rect.min, frame.rect.min).length() < PLACE
            && between(rect.max, frame.rect.max).length() < PLACE;
        if done || !round_it {
            return;
        }
        if let Some(stated) = shape(frame, part, on, opacity) {
            *painted = stated;
            done = true;
        }
    });
}
