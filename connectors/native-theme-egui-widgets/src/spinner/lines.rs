//! The spinners a theme states in lines: the turning arc ([`arc`]) and the wheel of spokes
//! ([`spokes`]), their lines' ends round, as the model has them.

use std::f32::consts::TAU;
use std::sync::Arc;

use native_theme_egui::egui;
use native_theme_egui::native_theme::{MarkShape, ResolvedTheme, SpinnerKind, SpinnerSpokes};

use super::MAX_POINTS;
use crate::{indicator, marks};

/// The wheel `r` states where its spinner is one (`spinner.kind` `Spokes`); `None` where it
/// states none, or one that cannot be drawn: a length not above 0 or past the middle, a width
/// not above 0, no spoke, a number that is not finite.
pub(super) fn wheel_of(r: &ResolvedTheme) -> Option<SpinnerSpokes> {
    if r.spinner.kind != Some(SpinnerKind::Spokes) {
        return None;
    }
    r.spinner.spokes.clone().filter(|wheel| {
        (wheel.length > 0.0 && wheel.length <= 0.5)
            && (wheel.width > 0.0 && wheel.width <= 1.0)
            && !wheel.opacities.is_empty()
            && wheel.opacities.iter().all(|opacity| opacity.is_finite())
    })
}

/// The point `radius` from `centre` at `angle` radians clockwise from the top.
fn on_circle(centre: egui::Pos2, radius: f32, angle: f32) -> egui::Pos2 {
    let (sin, cos) = angle.sin_cos();
    egui::pos2(centre.x + radius * sin, centre.y - radius * cos)
}

/// The line through `points` in `pen`, its ends round ([`marks::shape`]), `rect` the square it
/// lies in; the dot of its two ends where it has no length to speak of.
fn round_line(
    ctx: &egui::Context,
    rect: egui::Rect,
    points: &[egui::Pos2],
    pen: egui::Stroke,
) -> egui::Shape {
    let Some(&first) = points.first() else {
        return egui::Shape::Noop;
    };
    let reach = points.iter().map(|p| first.distance(*p));
    if reach.fold(0.0, f32::max) * indicator::GRID < 1.0 {
        return egui::Shape::circle_filled(first, 0.5 * pen.width, pen.color);
    }
    let unit = |p: &egui::Pos2| {
        [
            (p.x - rect.min.x) / rect.width(),
            (p.y - rect.min.y) / rect.height(),
        ]
    };
    let line: Arc<[[f32; 2]]> = points.iter().map(unit).collect();
    let mark = MarkShape::Lines {
        lines: Arc::from([line]),
        round: true,
    };
    marks::shape(ctx, rect, &mark, 0.0, pen).unwrap_or(egui::Shape::Noop)
}

/// The radius of the circle the middle of a line `width` wide runs on, its outer edge on the
/// circle in the square `rect`.
fn radius(rect: egui::Rect, width: f32) -> f32 {
    (0.5 * (rect.width() - width)).max(0.0)
}

/// The arc in the square `rect` from `from` to `to`, in degrees clockwise from the top, in
/// `pen`, whose outer edge touches the square; its round ends reach half the pen past the two.
pub(super) fn arc(
    ctx: &egui::Context,
    rect: egui::Rect,
    [from, to]: [f32; 2],
    pen: egui::Stroke,
) -> egui::Shape {
    let (start, sweep) = (from.to_radians(), (to - from).to_radians());
    let steps = (sweep.abs() / TAU * f32::from(MAX_POINTS)).ceil().max(1.0);
    let points: Vec<egui::Pos2> = (0..=steps as usize)
        .map(|step| {
            let angle = start + sweep * step as f32 / steps;
            on_circle(rect.center(), radius(rect, pen.width), angle)
        })
        .collect();
    round_line(ctx, rect, &points, pen)
}

/// The full ring under an arc of the same `pen` in the square `rect`. egui lays a circle's line
/// outside its radius, which is the ring's inner edge then.
pub(super) fn ring(rect: egui::Rect, pen: egui::Stroke) -> egui::Shape {
    let inner = (0.5 * rect.width() - pen.width).max(0.0);
    egui::Shape::circle_stroke(rect.center(), inner, pen)
}

/// The `wheel` in the square `rect`, turned by `turned` radians clockwise, each spoke at its
/// opacity of `color`: the first at the top, each next one further counter-clockwise.
pub(super) fn spokes(
    ctx: &egui::Context,
    rect: egui::Rect,
    wheel: &SpinnerSpokes,
    turned: f32,
    color: egui::Color32,
) -> egui::Shape {
    let diameter = rect.width();
    let width = wheel.width * diameter;
    // the round ends are a part of the spoke's length
    let outer = radius(rect, width);
    let inner = (0.5 * diameter - wheel.length * diameter + 0.5 * width).min(outer);
    let apart = TAU / wheel.opacities.len() as f32;
    let shapes = wheel.opacities.iter().enumerate().map(|(at, opacity)| {
        let angle = turned - apart * at as f32;
        let ends = [outer, inner].map(|radius| on_circle(rect.center(), radius, angle));
        let color = color.gamma_multiply(opacity.clamp(0.0, 1.0));
        round_line(ctx, rect, &ends, egui::Stroke::new(width, color))
    });
    egui::Shape::Vec(shapes.collect())
}
