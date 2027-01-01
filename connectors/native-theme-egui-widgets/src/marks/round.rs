//! A line with round ends and round corners (`MarkShape::Lines { round: true }`), which epaint's
//! own stroker cannot draw: it has no round cap and no round join, and discs laid over its stroke
//! paint a translucent colour twice. [`paint`] lays the whole line once.

use std::f32::consts::FRAC_PI_2;

use native_theme_egui::egui;
use native_theme_egui::egui::epaint::Mesh;

use super::{between, moved, scaled};

/// One cut across a stroke: the line's point it passes, and the way to the stroke's edge on each
/// side for a stroke that reaches 1 from its line. Two cuts one after the other bound a piece of
/// the stroke.
#[derive(Clone, Copy, Debug)]
struct Cut {
    at: egui::Pos2,
    left: egui::Vec2,
    right: egui::Vec2,
}

impl Cut {
    /// The cut square across a segment of unit normal `normal` at its point `at`.
    fn across(at: egui::Pos2, normal: egui::Vec2) -> Self {
        Self {
            at,
            left: normal,
            right: scaled(normal, -1.0),
        }
    }

    /// Whether neither edge of a stroke that reaches `radius` runs backward from this cut to
    /// `next` along a segment whose direction is `way`: where one does, the piece between them
    /// laps over itself.
    fn leads_to(&self, next: &Self, way: egui::Vec2, radius: f32) -> bool {
        [(self.left, next.left), (self.right, next.right)]
            .into_iter()
            .all(|(from, to)| {
                let from = moved(self.at, scaled(from, radius));
                let to = moved(next.at, scaled(to, radius));
                between(from, to).dot(way) >= 0.0
            })
    }
}

/// `a` times `x` and `b` times `y`, added up.
fn blend(a: egui::Vec2, x: f32, b: egui::Vec2, y: f32) -> egui::Vec2 {
    egui::vec2(a.x * x + b.x * y, a.y * x + b.y * y)
}

/// The angles from 0 to `angle`, both included, an arc of `radius` is drawn through: a step is
/// at most half a physical pixel long, and an arc has no more than 128, the corners of epaint's
/// finest circle.
fn angles(angle: f32, radius: f32, pixels_per_point: f32) -> impl DoubleEndedIterator<Item = f32> {
    let steps = (angle * radius * pixels_per_point / 0.5).ceil() as usize;
    let steps = steps.clamp(1, 128);
    (0..=steps).map(move |step| angle * step as f32 / steps as f32)
}

/// The cuts of a stroke that reaches `radius` from the line through `points` (at least two, each
/// unlike the one before), one list for each run of pieces that lie side by side.
///
/// An end is half a circle about its point, cut across the line. At a corner the outer edge is an
/// arc about the point and the inner edge the one point where the two segments' inner edges
/// meet, so that no two pieces lie over each other. Where that point lies past a segment's other
/// end (a segment shorter than the corner's inner edge, or a line that turns back on itself) a
/// run ends round at the corner and the next starts there, and the two lie over each other.
fn cuts(points: &[egui::Pos2], radius: f32, pixels_per_point: f32) -> Vec<Vec<Cut>> {
    let Some((&first, after_first)) = points.split_first() else {
        return Vec::new();
    };
    // each segment's direction, from a point to the next
    let ways: Vec<egui::Vec2> = points
        .iter()
        .zip(after_first)
        .map(|(a, b)| between(*a, *b).normalized())
        .collect();
    let (Some(&last), Some((&first_way, ways_after_first)), Some(&last_way)) =
        (points.last(), ways.split_first(), ways.last())
    else {
        return Vec::new();
    };
    // the round end at `at` of a segment of unit normal `normal` which it ends toward `out`, from
    // its tip to the cut across the segment
    let end = |at: egui::Pos2, out: egui::Vec2, normal: egui::Vec2| {
        angles(FRAC_PI_2, radius, pixels_per_point).map(move |angle| {
            let (sin, cos) = angle.sin_cos();
            Cut {
                at,
                left: blend(out, cos, normal, sin),
                right: blend(out, cos, normal, -sin),
            }
        })
    };
    let mut runs = Vec::new();
    let mut run: Vec<Cut> = end(first, scaled(first_way, -1.0), first_way.rot90()).collect();
    // each corner, a point between two segments, with the point after it and the two directions
    let corners = after_first
        .iter()
        .zip(after_first.iter().skip(1))
        .zip(ways.iter().zip(ways_after_first));
    for ((&at, &next), (&way0, &way1)) in corners {
        let (n0, n1) = (way0.rot90(), way1.rot90());
        // the outer side is the one whose normal turns forward
        let ahead = n1.dot(way0);
        let side = if ahead > 0.0 { 1.0 } else { -1.0 };
        let mean = blend(n0, 0.5, n1, 0.5);
        let inner = scaled(mean, -side / mean.length_sq());
        let corner: Vec<Cut> = angles(ahead.abs().atan2(n0.dot(n1)), radius, pixels_per_point)
            .map(|angle| {
                let (sin, cos) = angle.sin_cos();
                let outer = blend(n0, side * cos, way0, sin);
                let (left, right) = if side > 0.0 {
                    (outer, inner)
                } else {
                    (inner, outer)
                };
                Cut { at, left, right }
            })
            .collect();
        let fits = inner.is_finite()
            && run
                .last()
                .zip(corner.first())
                .is_some_and(|(from, to)| from.leads_to(to, way0, radius))
            && corner
                .last()
                .is_some_and(|from| from.leads_to(&Cut::across(next, n1), way1, radius));
        if fits {
            run.extend(corner);
        } else {
            run.extend(end(at, way0, n0).rev());
            runs.push(std::mem::take(&mut run));
            run.push(Cut::across(at, n1));
        }
    }
    run.extend(end(last, last_way, last_way.rot90()).rev());
    runs.push(run);
    runs
}

/// A vertex of `mesh` at `pos` in `color`, its index; `None` where the mesh holds as many as an
/// index can count.
fn vertex(mesh: &mut Mesh, pos: egui::Pos2, color: egui::Color32) -> Option<u32> {
    let index = u32::try_from(mesh.vertices.len()).ok()?;
    mesh.colored_vertex(pos, color);
    Some(index)
}

/// Lays the line through `points` ([`cuts`]) in `mesh`, its ends and its corners round, `stroke`
/// wide and in its colour. Its edge fades out over `feathering` points, half of them inside the
/// stroke, and a stroke thinner than that is as wide and fainter in proportion, both as epaint
/// strokes a line.
pub(super) fn paint(
    points: &[egui::Pos2],
    stroke: egui::Stroke,
    feathering: f32,
    pixels_per_point: f32,
    mesh: &mut Mesh,
) {
    if !stroke.width.is_finite() || stroke.is_empty() {
        return;
    }
    let pen = stroke.width.max(feathering);
    let color = stroke.color.gamma_multiply(stroke.width / pen);
    let clear = egui::Color32::TRANSPARENT;
    let (inner, outer) = (0.5 * (pen - feathering), 0.5 * (pen + feathering));
    for run in cuts(points, outer, pixels_per_point) {
        let mut before: Option<Vec<u32>> = None;
        for Cut { at, left, right } in run {
            let across: Vec<u32> = [
                (left, outer, clear),
                (left, inner, color),
                (right, inner, color),
                (right, outer, clear),
            ]
            .into_iter()
            .filter_map(|(way, radius, color)| vertex(mesh, moved(at, scaled(way, radius)), color))
            .collect();
            if let Some(before) = &before {
                let edges = before.iter().zip(&across);
                for ((&a, &b), (&c, &d)) in edges.clone().zip(edges.skip(1)) {
                    mesh.add_triangle(a, b, c);
                    mesh.add_triangle(b, c, d);
                }
            }
            before = Some(across);
        }
    }
}
