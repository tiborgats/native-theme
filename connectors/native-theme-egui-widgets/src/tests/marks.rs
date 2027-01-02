//! E12: the theme's marks and arrows (`marks::shape`), the check box that draws them, the
//! drop-down's chevron and the expander's arrow.

use super::*;

use std::f32::consts::{FRAC_PI_2, PI, SQRT_2};
use std::sync::Arc;

use egui::epaint::{Mesh, TessellationOptions, Tessellator};
use native_theme_egui::Note;
use native_theme_egui::native_theme::MarkShape;

use crate::check_box::CheckBox;
use crate::marks;

/// K42's arrow, pointing down, in its square of 10 (kde-more.md K42).
const K42: [[f32; 2]; 3] = [[0.5, 3.5], [5.0, 8.0], [9.5, 3.5]];
/// K36's check mark in its box of 16 (kde-more.md K36).
const K36: [[f32; 2]; 3] = [[4.0, 8.0], [7.0, 11.0], [12.5, 5.5]];
/// K37's half-checked mark in its box of 16, `[left, top, width, height]`: three squares of 2
/// (kde-more.md K37).
const K37: [[f32; 4]; 3] = [
    [3.0, 7.0, 2.0, 2.0],
    [7.0, 7.0, 2.0, 2.0],
    [11.0, 7.0, 2.0, 2.0],
];

/// kde-breeze resolved light: its marks are K36, K37 and K42 (`presets/kde.rs`, `marks`).
fn kde() -> Resolved {
    light(&NtTheme::preset(Preset::KdeBreeze))
}

/// The square of `side` at (10, 10), where the tests draw a mark.
fn square(side: f32) -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::Vec2::splat(side))
}

/// `points`, a mark's in its square of `side` at (10, 10).
fn in_square(points: &[[f32; 2]]) -> Vec<egui::Pos2> {
    points
        .iter()
        .map(|&[x, y]| egui::pos2(10.0 + x, 10.0 + y))
        .collect()
}

/// The points of `mark`'s first line placed in `rect`, turned by `turn` (`marks::placed`).
fn placed(mark: &MarkShape, rect: egui::Rect, turn: f32) -> Vec<egui::Pos2> {
    let MarkShape::Lines { lines, .. } = mark else {
        panic!("a mark of lines: {mark:?}");
    };
    let unit = lines[0].iter().map(|&[x, y]| egui::pos2(x, y));
    marks::placed(rect, unit, turn).expect("two finite points or more")
}

/// The bounds of the one mesh `shape` holds: a line mark drawn by `marks::shape`.
fn mesh_bounds(shape: egui::Shape) -> egui::Rect {
    let meshes: Vec<egui::Rect> = flat_shape(shape)
        .iter()
        .filter_map(|s| match s {
            egui::Shape::Mesh(m) => Some(m.calc_bounds()),
            _ => None,
        })
        .collect();
    let [one] = meshes.as_slice() else {
        panic!("one mesh: {meshes:?}");
    };
    *one
}

fn close(a: egui::Pos2, b: egui::Pos2) -> bool {
    (a - b).length() < 1e-4
}

/// K36 at 16 px, pen 2, square ends: one stroke through K36's points, the first and the last
/// moved half the pen out along their segments, the ends' offsets their segments' unit normals
/// and the corner's the mitre of a right angle, √2 long.
#[test]
fn the_check_mark_has_k36s_points_at_16_px() {
    let r = kde();
    let check = r
        .marks
        .check
        .as_ref()
        .expect("kde-breeze states its check mark");
    let points = placed(check, square(16.0), 0.0);
    let want = in_square(&K36);
    assert_eq!(points.len(), 3);
    for (p, w) in points.iter().zip(&want) {
        assert!(close(*p, *w), "{points:?} != {want:?}");
    }
    let strips = marks::strokes(&points, 2.0, true);
    let [strip] = strips.as_slice() else {
        panic!("one stroke: {strips:?}");
    };
    let [(first, n_first), (corner, mitre), (last, n_last)] = strip.as_slice() else {
        panic!("three points: {strip:?}");
    };
    let out_first = (want[0] - want[1]).normalized();
    let out_last = (want[2] - want[1]).normalized();
    assert!(close(*first, want[0] + out_first), "{first:?}");
    assert!(close(*last, want[2] + out_last), "{last:?}");
    assert!(close(*corner, want[1]), "{corner:?}");
    assert!((n_first.length() - 1.0).abs() < 1e-5 && n_first.dot(out_first).abs() < 1e-5);
    assert!((n_last.length() - 1.0).abs() < 1e-5 && n_last.dot(out_last).abs() < 1e-5);
    assert!((mitre.length() - SQRT_2).abs() < 1e-4, "{mitre:?}");
}

/// O7's answer: K42 at pen 1 and K36 at pen 2 turned 0..360° in steps of a degree, each corner
/// is one point whose offset is the mitre of a right angle, √2 for a pen of one: its outer tip
/// half the pen times √2 from the corner, at every turn, where `Shape::line` cuts some.
#[test]
fn the_corner_is_mitred_at_every_turn() {
    let r = kde();
    for (name, mark, side, pen) in [
        ("K42", r.marks.arrow.as_ref(), 10.0, 1.0),
        ("K36", r.marks.check.as_ref(), 16.0, 2.0),
    ] {
        let mark = mark.expect("kde-breeze states the mark");
        for degrees in 0..360 {
            let turn = (degrees as f32).to_radians();
            let points = placed(mark, square(side), turn);
            let strips = marks::strokes(&points, pen, true);
            let [strip] = strips.as_slice() else {
                panic!("{name} at {degrees}°: one stroke: {strips:?}");
            };
            let [_, (corner, mitre), _] = strip.as_slice() else {
                panic!("{name} at {degrees}°: three points: {strip:?}");
            };
            let tip = *corner + *mitre * (0.5 * pen);
            assert!(
                ((tip - *corner).length() - 0.5 * pen * SQRT_2).abs() < 1e-4,
                "{name} at {degrees}°: the tip {tip:?} of {corner:?}"
            );
        }
    }
}

/// K42 at 10 px pointing down, and turned: −π/2 points right, π up, π/2 left (positive turns
/// clockwise on the screen).
#[test]
fn the_arrow_has_k42s_points_at_10_px_in_each_direction() {
    let r = kde();
    let arrow = r.marks.arrow.as_ref().expect("kde-breeze states its arrow");
    let right = [[3.5, 9.5], [8.0, 5.0], [3.5, 0.5]];
    let up = [[9.5, 6.5], [5.0, 2.0], [0.5, 6.5]];
    let left = [[6.5, 0.5], [2.0, 5.0], [6.5, 9.5]];
    for (turn, want) in [(0.0, K42), (-FRAC_PI_2, right), (PI, up), (FRAC_PI_2, left)] {
        let points = placed(arrow, square(10.0), turn);
        let want = in_square(&want);
        assert!(
            points.iter().zip(&want).all(|(p, w)| close(*p, *w)) && points.len() == want.len(),
            "turn {turn}: {points:?} != {want:?}"
        );
    }
}

/// K37 at 16 px: three filled squares at K37's places, in the stroke's colour, not rounded to
/// pixels, square.
#[test]
fn the_mixed_mark_is_k37s_three_squares() {
    let r = kde();
    let mixed = r
        .marks
        .mixed
        .as_ref()
        .expect("kde-breeze states its mixed mark");
    let colour = egui::Color32::from_rgb(10, 20, 30);
    let ctx = egui::Context::default();
    let shape = marks::shape(
        &ctx,
        square(16.0),
        mixed,
        0.0,
        egui::Stroke::new(2.0, colour),
    )
    .expect("a mark this version draws");
    let rects: Vec<egui::epaint::RectShape> = flat_shape(shape)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Rect(r) => Some(r),
            _ => None,
        })
        .collect();
    assert_eq!(rects.len(), 3, "{rects:?}");
    for (rect, [x, y, w, h]) in rects.iter().zip(K37) {
        let want = egui::Rect::from_min_size(egui::pos2(10.0 + x, 10.0 + y), egui::vec2(w, h));
        assert!(
            close(rect.rect.min, want.min) && close(rect.rect.max, want.max),
            "{rect:?} != {want:?}"
        );
        assert_eq!(rect.fill, colour);
        assert_eq!(rect.round_to_pixels, Some(false));
        assert_eq!(rect.corner_radius, egui::CornerRadius::ZERO);
    }
}

/// A sharp turn is cut short past a mitre limit of twice the pen (`marks::MITRE_LIMIT`, Qt's
/// documented default, how Breeze's pens cut it not yet measured): a V of 100 whose tip turns
/// about 174° at pen 2 reaches 4 past its corner, each outer edge carried on by twice the pen,
/// where the whole mitre would reach about 20; a right angle keeps its whole mitre, √2 times
/// half the pen.
#[test]
fn a_sharp_turn_is_cut_at_twice_the_pen() {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    ctx.tessellation_options_mut(|o| o.feathering = false);
    let pen = 2.0;
    let stroke = egui::Stroke::new(pen, egui::Color32::WHITE);
    let mark = MarkShape::Lines {
        lines: Arc::from([Arc::from(&[[0.0, 0.0], [1.0, 0.05], [0.0, 0.1]][..])]),
        round: false,
    };
    let shape = marks::shape(&ctx, square(100.0), &mark, 0.0, stroke).expect("a known mark");
    let bounds = mesh_bounds(shape);
    let corner = egui::pos2(110.0, 15.0);
    let d0 = egui::vec2(100.0, 5.0).normalized();
    let n0 = d0.rot90();
    // the cut's outer end on the first segment's edge, the farther of the edge's two sides
    let cut = [1.0_f32, -1.0]
        .map(|side| corner + n0 * (side * 0.5 * pen) + d0 * (2.0 * pen))
        .into_iter()
        .map(|p| p.x)
        .fold(f32::MIN, f32::max);
    assert!(
        (bounds.right() - cut).abs() < 1e-3,
        "the stroke ends at {}, the cut at {cut}",
        bounds.right()
    );
    // a right angle: the whole mitre
    let points = [
        egui::pos2(0.0, 0.0),
        egui::pos2(10.0, 0.0),
        egui::pos2(10.0, 10.0),
    ];
    let strips = marks::strokes(&points, pen, true);
    let [strip] = strips.as_slice() else {
        panic!("one stroke: {strips:?}");
    };
    let [_, (_, mitre), _] = strip.as_slice() else {
        panic!("three points: {strip:?}");
    };
    assert!((mitre.length() - SQRT_2).abs() < 1e-4, "{mitre:?}");
}

/// Qt's mitre limit is the theme's `layout.raster_rule`: under adwaita, which states none, the V
/// of [`a_sharp_turn_is_cut_at_twice_the_pen`] keeps its whole mitre, as epaint mitres it,
/// reaching about 20 past its corner; with `qt_raster` stated by a patch, cut 4 past it.
#[test]
fn a_sharp_turn_is_cut_where_the_theme_states_the_raster_rule() {
    let pen = 2.0;
    let stroke = egui::Stroke::new(pen, egui::Color32::WHITE);
    let mark = MarkShape::Lines {
        lines: Arc::from([Arc::from(&[[0.0, 0.0], [1.0, 0.05], [0.0, 0.1]][..])]),
        round: false,
    };
    let corner = egui::pos2(110.0, 15.0);
    let mut reach = Vec::new();
    for stated in [false, true] {
        let theme = if stated {
            patched_theme(Preset::Adwaita, "[layout]\nraster_rule = \"qt_raster\"\n")
        } else {
            NtTheme::preset(Preset::Adwaita)
        };
        let ctx = installed(&theme);
        ctx.tessellation_options_mut(|o| o.feathering = false);
        let shape = marks::shape(&ctx, square(100.0), &mark, 0.0, stroke).expect("a known mark");
        reach.push(mesh_bounds(shape).right() - corner.x);
    }
    let [own, cut] = reach[..] else {
        panic!("two reaches: {reach:?}");
    };
    assert!(own > 15.0, "egui's mitre reaches {own}");
    // the limit's twice the pen along the segment, and at most half the pen across it
    assert!(cut < 2.5 * pen, "Qt's cut reaches {cut}");
}

/// The mesh `mark` is drawn as in the square of 16 at pen `pen`, feathered as egui does or not at
/// all, and nothing beside it: a disc laid over a line would be a shape of its own.
fn line_mesh(mark: &MarkShape, pen: f32, feathering: bool) -> Mesh {
    let ctx = egui::Context::default();
    ctx.tessellation_options_mut(|o| o.feathering = feathering);
    let stroke = egui::Stroke::new(pen, egui::Color32::from_white_alpha(128));
    let shape = marks::shape(&ctx, square(16.0), mark, 0.0, stroke).expect("a known mark");
    let shapes = flat_shape(shape);
    let [egui::Shape::Mesh(mesh)] = shapes.as_slice() else {
        panic!("one mesh: {shapes:?}");
    };
    (**mesh).clone()
}

/// How many of `mesh`'s triangles lie over `at`.
fn layers(mesh: &Mesh, at: egui::Pos2) -> usize {
    let wide = |p: egui::Pos2| [f64::from(p.x), f64::from(p.y)];
    let [x, y] = wide(at);
    mesh.triangles()
        .filter(|corners| {
            let [a, b, c] = corners.map(|i| wide(mesh.vertices[i as usize].pos));
            let sides = [(a, b), (b, c), (c, a)]
                .map(|([ax, ay], [bx, by])| (bx - ax) * (y - ay) - (by - ay) * (x - ax));
            sides.iter().all(|s| *s > 0.0) || sides.iter().all(|s| *s < 0.0)
        })
        .count()
}

/// The distance from `at` to the line through `points`.
fn distance(points: &[egui::Pos2], at: egui::Pos2) -> f32 {
    points
        .windows(2)
        .map(|pair| {
            let way = pair[1] - pair[0];
            let share = ((at - pair[0]).dot(way) / way.length_sq()).clamp(0.0, 1.0);
            (at - (pair[0] + way * share)).length()
        })
        .fold(f32::INFINITY, f32::min)
}

/// Points a quarter apart over the square of 16 and 3 round it, off the whole and half places the
/// marks' own points and edges lie on.
fn places() -> impl Iterator<Item = egui::Pos2> {
    let along = || (0..88).map(|i| 7.0 + 0.25 * i as f32);
    along().flat_map(move |y| along().map(move |x| egui::pos2(x + 0.037, y + 0.072)))
}

/// A line that is `round` covers every place nearer to it than half its pen and none farther, at
/// its ends, along it and at its corners, K36's right angle and a sharper one turning either way,
/// and covers each once, so that a translucent colour is laid once: with a mitred corner places
/// past the corner would be covered, with discs over the stroke some twice. Feathered, the
/// stroke ends half a feather's width farther out, its opaque part as much farther in.
#[test]
fn a_round_line_is_laid_once_and_round_at_its_corners() {
    let lines = [
        ("K36", K36.map(|[x, y]| [x / 16.0, y / 16.0])),
        ("down", [[0.25, 0.25], [0.5, 0.75], [0.75, 0.25]]),
        ("up", [[0.25, 0.75], [0.5, 0.25], [0.75, 0.75]]),
    ];
    for (name, line) in lines {
        let mark = MarkShape::Lines {
            lines: Arc::from([Arc::from(&line[..])]),
            round: true,
        };
        let points = placed(&mark, square(16.0), 0.0);
        for feathering in [false, true] {
            let mesh = line_mesh(&mark, 2.0, feathering);
            let feather = if feathering { 1.0 } else { 0.0 };
            let (inner, outer) = (0.5 * (2.0 - feather), 0.5 * (2.0 + feather));
            let mut covered = 0;
            for at in places() {
                let (over, away) = (layers(&mesh, at), distance(&points, at));
                let context = format!("{name}, feathering {feathering}: {at:?}, {away} away");
                assert!(over <= 1, "{context}: laid {over} times");
                if away > outer + 0.05 {
                    assert_eq!(over, 0, "{context}: painted past half the pen");
                } else if away < outer - 0.05 && (away - inner).abs() > 0.05 {
                    assert_eq!(over, 1, "{context}: left out");
                    covered += 1;
                }
            }
            assert!(covered > 0, "{name}: no place lies in the line");
        }
    }
}

/// A `round` line whose corner has no room for its inner edge, one that turns back on itself or
/// one with a leg shorter than its pen, covers what it should: every place nearer to it than half
/// its pen and none farther.
#[test]
fn a_round_line_that_laps_over_itself_is_whole() {
    for line in [
        [[0.2, 0.5], [0.8, 0.5], [0.2, 0.5]],
        [[0.2, 0.5], [0.8, 0.5], [0.77, 0.55]],
    ] {
        let mark = MarkShape::Lines {
            lines: Arc::from([Arc::from(&line[..])]),
            round: true,
        };
        let points = placed(&mark, square(16.0), 0.0);
        let mesh = line_mesh(&mark, 4.0, false);
        for at in places() {
            let away = distance(&points, at);
            if (away - 2.0).abs() > 0.05 {
                assert_eq!(
                    layers(&mesh, at) > 0,
                    away < 2.0,
                    "{line:?}: {at:?}, {away} away"
                );
            }
        }
    }
}

/// K36 as the preset states it, not `round`, at 16 px and pen 2: its stroke's edges are drawn
/// through its square ends, half the pen past the points, and the tips of its corner's mitre, √2
/// above and below the point.
#[test]
fn a_square_line_keeps_its_square_ends_and_its_mitre() {
    let r = kde();
    let check = r
        .marks
        .check
        .as_ref()
        .expect("kde-breeze states its check mark");
    let mesh = line_mesh(check, 2.0, false);
    let want = in_square(&[
        [4.0, 8.0 - SQRT_2],
        [4.0 - SQRT_2, 8.0],
        [7.0, 11.0 - SQRT_2],
        [7.0, 11.0 + SQRT_2],
        [12.5, 5.5 - SQRT_2],
        [12.5 + SQRT_2, 5.5],
    ]);
    let got: Vec<egui::Pos2> = mesh.vertices.iter().map(|v| v.pos).collect();
    assert!(
        got.len() == want.len() && got.iter().zip(&want).all(|(g, w)| close(*g, *w)),
        "{got:?} != {want:?}"
    );
}

/// A line of one point, of none, or with a point that is not finite draws nothing, and does
/// not panic; `fills_unmapped` notes the mark at its home.
#[test]
fn a_list_of_one_point_draws_nothing() {
    let ctx = egui::Context::default();
    let stroke = egui::Stroke::new(2.0, egui::Color32::WHITE);
    let lines = |points: &[[f32; 2]]| MarkShape::Lines {
        lines: Arc::from([Arc::from(points)]),
        round: false,
    };
    for (name, mark) in [
        ("one point", lines(&[[0.5, 0.5]])),
        ("none", lines(&[])),
        ("the same point twice", lines(&[[0.5, 0.5], [0.5, 0.5]])),
        ("not finite", lines(&[[0.5, 0.5], [f32::NAN, 0.5]])),
    ] {
        let shape = marks::shape(&ctx, square(16.0), &mark, 0.0, stroke);
        assert!(
            matches!(shape, Some(egui::Shape::Noop)),
            "{name}: {shape:?}"
        );
        let mut r = kde();
        r.marks.check = Some(mark);
        let notes = crate::fills_unmapped(&r);
        assert!(
            notes.contains(&Note::unmapped("marks.check")),
            "{name}: {notes:?}"
        );
    }
    assert!(
        !crate::fills_unmapped(&kde()).contains(&Note::unmapped("marks.check")),
        "kde-breeze's own check mark is drawn as stated"
    );
}

/// The drawn shapes of a check box `checked` or `indeterminate`, at rest, in a pass on `ctx`
/// after one that laid it out, with its response.
fn drawn_check_box(
    ctx: &egui::Context,
    checked: bool,
    indeterminate: bool,
) -> (Vec<egui::Shape>, egui::Response) {
    let add = |ui: &mut egui::Ui| {
        let mut value = checked;
        ui.add(CheckBox::new(&mut value, "Check").indeterminate(indeterminate))
    };
    let _ = response(ctx, idle(), add);
    let (out, r) = response(ctx, idle(), add);
    (flat(&out.shapes), r)
}

/// How many boxes of a mark `shapes` hold in `mark`'s square: the check box's own box, which
/// lies in it too, fills more than half of it.
pub(super) fn squares(shapes: &[egui::Shape], mark: egui::Rect) -> usize {
    shapes
        .iter()
        .filter(|s| {
            matches!(s, egui::Shape::Rect(r) if r.round_to_pixels == Some(false)
                && mark.contains_rect(r.rect)
                && r.rect.width() < 0.5 * mark.width())
        })
        .count()
}

/// The colour egui's own checked check box strokes its mark in,in the checked check box's
/// scope on `ctx`, at rest: `CheckboxStyle::check_stroke`'s.
fn egui_mark_colour(ctx: &egui::Context) -> egui::Color32 {
    let add = |ui: &mut egui::Ui| {
        let mut value = true;
        ui.native_scope(Role::Checkbox, RoleVariant::Selected, |ui| {
            ui.add(egui::Checkbox::new(&mut value, "Check"))
        })
        .inner
    };
    let _ = response(ctx, idle(), add);
    let (out, _) = response(ctx, idle(), add);
    let pens: Vec<egui::Color32> = flat(&out.shapes)
        .iter()
        .filter_map(|s| match s {
            egui::Shape::Path(p) => match p.stroke.color {
                egui::epaint::ColorMode::Solid(c) if p.stroke.width > 0.0 => Some(c),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let [pen] = pens.as_slice() else {
        panic!("one mark of egui's: {pens:?}");
    };
    *pen
}

/// Under kde-breeze the check box paints K36 while checked and K37 while half checked, in a
/// square of `checkbox.checkmark`'s size (16) centred on the box, at its pen (2.002) in the colour
/// egui would have drawn its own mark in, and egui's own mark is transparent; the label keeps
/// egui's colour. Under a preset that states no mark the check box is egui's own, its mark
/// drawn.
#[test]
fn the_check_box_paints_the_themes_mark() {
    use native_theme_egui::native_theme::{IconStated, WidgetState};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let checkmark = r.checkbox.checkmark(WidgetState::CHECKED);
    assert!(
        checkmark.stated.contains(IconStated::SIZE),
        "kde-breeze states the mark's size"
    );
    assert_eq!(
        (checkmark.size, checkmark.stroke_width),
        (16.0, Some(2.002))
    );
    let ctx = installed(&theme);
    let visible_line = |shapes: &[egui::Shape]| {
        shapes.iter().any(|s| match s {
            // a closed path is the box
            egui::Shape::Path(p) => {
                !p.closed
                    && p.stroke.width > 0.0
                    && p.stroke.color != egui::epaint::ColorMode::Solid(egui::Color32::TRANSPARENT)
            }
            egui::Shape::LineSegment { stroke, .. } => stroke.color.a() > 0,
            _ => false,
        })
    };
    // checked: K36
    let (shapes, response) = drawn_check_box(&ctx, true, false);
    let parts = Parts::of(&response).expect("parts");
    let indicator = parts.get("indicator").expect("the box");
    let mark = parts.get("mark").expect("the mark's square");
    assert!(
        close(mark.center(), indicator.center()),
        "{mark:?} {indicator:?}"
    );
    assert_eq!(mark.size(), egui::Vec2::splat(16.0));
    assert!(
        !visible_line(&shapes),
        "egui's own mark is transparent: {shapes:?}"
    );
    let meshes: Vec<&Mesh> = shapes
        .iter()
        .filter_map(|s| match s {
            egui::Shape::Mesh(m) => Some(&**m),
            _ => None,
        })
        .collect();
    let [mesh] = meshes.as_slice() else {
        panic!("one mark: {meshes:?}");
    };
    let check = r.marks.check.as_ref().expect("K36");
    let own = marks::shape(
        &ctx,
        mark,
        check,
        0.0,
        egui::Stroke::new(2.002, egui::Color32::RED),
    )
    .expect("drawn");
    let (got, want) = (mesh.calc_bounds(), mesh_bounds(own));
    assert!(
        close(got.min, want.min) && close(got.max, want.max),
        "{got:?} != {want:?}"
    );
    // in `CheckboxStyle::check_stroke`'s colour: the one egui's own check box in the same scope
    // strokes its mark in (`egui/src/widgets/checkbox.rs`), the edge feathered to transparent
    let pen = egui_mark_colour(&ctx);
    assert!(
        mesh.vertices.iter().any(|v| v.color == pen)
            && mesh
                .vertices
                .iter()
                .all(|v| v.color == pen || v.color == egui::Color32::TRANSPARENT),
        "the mark is not in {pen:?}: {:?}",
        mesh.vertices.iter().map(|v| v.color).collect::<Vec<_>>()
    );
    // half checked: K37's squares
    let (shapes, response) = drawn_check_box(&ctx, false, true);
    let mark = Parts::of(&response)
        .and_then(|p| p.get("mark"))
        .expect("the mark's square");
    assert!(
        !visible_line(&shapes),
        "egui's own dash is transparent: {shapes:?}"
    );
    assert_eq!(squares(&shapes, mark), 3, "{shapes:?}");
    // no mark stated: egui's own
    let silent = NtTheme::preset(Preset::Material3);
    assert!(
        light(&silent).marks.check.is_none(),
        "material-3 states no check mark"
    );
    let (shapes, _) = drawn_check_box(&installed(&silent), true, false);
    assert!(visible_line(&shapes), "egui's own mark: {shapes:?}");
}

/// Between half checked and checked Breeze starts no animation (`drawIndicatorCheckBoxPrimitive`
/// animates only from unchecked; measured 2026-12-15, `prep/all-lanes-keys-and-marks.md` item 2):
/// under kde-breeze, in the first pass after the box goes from half checked to checked, K36 is
/// drawn whole and at full strength, as at rest; and back, K37's three squares at once.
#[test]
fn between_half_checked_and_checked_the_mark_changes_at_once() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let pass = |time: f64, indeterminate: bool| {
        let add = |ui: &mut egui::Ui| {
            let mut value = true;
            ui.add(CheckBox::new(&mut value, "Check").indeterminate(indeterminate))
        };
        let (out, r) = response(&ctx, at(time), add);
        (flat(&out.shapes), r)
    };
    let _ = pass(0.0, false);
    let (rest, _) = pass(0.5, false);
    let mesh_of = |shapes: &[egui::Shape]| {
        shapes.iter().find_map(|s| match s {
            egui::Shape::Mesh(m) => Some((**m).clone()),
            _ => None,
        })
    };
    let whole = mesh_of(&rest).expect("K36 at rest");
    let (half, response) = pass(1.0, true);
    let mark = Parts::of(&response)
        .and_then(|p| p.get("mark"))
        .expect("the mark's square");
    assert_eq!(squares(&half, mark), 3, "K37 at once: {half:?}");
    assert!(mesh_of(&half).is_none(), "no check beside the squares");
    let (checked, _) = pass(1.001, false);
    let first = mesh_of(&checked).expect("K36 in the first pass");
    assert_eq!(
        first.calc_bounds(),
        whole.calc_bounds(),
        "K36 whole at once"
    );
    assert_eq!(
        first.vertices.iter().map(|v| v.color).collect::<Vec<_>>(),
        whole.vertices.iter().map(|v| v.color).collect::<Vec<_>>(),
        "K36 at full strength at once"
    );
    assert_eq!(squares(&checked, mark), 0, "no squares beside the check");
    let (back, _) = pass(1.002, true);
    assert_eq!(squares(&back, mark), 3, "K37 at once again: {back:?}");
}

/// On unchecking Breeze draws no mark from the first frame (`renderCheckBox`'s `CheckAnimated` to
/// `CheckOff`; measured 2026-12-15, `prep/all-lanes-keys-and-marks.md` item 3): under
/// kde-breeze, in the first pass after a checked box and after a half-checked one is unchecked,
/// neither K36 nor K37's squares are drawn.
#[test]
fn on_unchecking_the_mark_is_gone_at_once() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let pass = |time: f64, checked: bool, indeterminate: bool| {
        let add = |ui: &mut egui::Ui| {
            let mut value = checked;
            ui.add(CheckBox::new(&mut value, "Check").indeterminate(indeterminate))
        };
        let (out, r) = response(&ctx, at(time), add);
        (flat(&out.shapes), r)
    };
    let marks = |shapes: &[egui::Shape], mark: egui::Rect| {
        let meshes = shapes.iter().filter(|s| matches!(s, egui::Shape::Mesh(_)));
        meshes.count() + squares(shapes, mark)
    };
    for (from_checked, from_half) in [(true, false), (false, true)] {
        let _ = pass(0.0, from_checked, from_half);
        let (before, response) = pass(0.5, from_checked, from_half);
        let mark = Parts::of(&response)
            .and_then(|p| p.get("mark"))
            .expect("the mark's square");
        assert!(marks(&before, mark) > 0, "a mark before: {before:?}");
        let (after, _) = pass(0.501, false, false);
        assert_eq!(marks(&after, mark), 0, "no mark at once: {after:?}");
        let _ = pass(2.0, false, false);
    }
}

/// In a centred, justified layout egui centres the check box's contents in its row
/// (`egui/src/atomics/container_atom.rs`, the block aligned by `align2`): the theme's mark is
/// drawn in the box egui paints there, K36 in a square of 16 centred on it.
#[test]
fn the_mark_lies_in_the_box_egui_paints_in_a_centred_justified_layout() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| {
        ui.set_width(400.0);
        ui.vertical_centered_justified(|ui| {
            let mut value = true;
            ui.add(CheckBox::new(&mut value, "Check"))
        })
        .inner
    };
    let _ = response(&ctx, idle(), add);
    let (out, row) = response(&ctx, idle(), add);
    let shapes = flat(&out.shapes);
    // egui's box in the check box's pen, kde-breeze's 1.001 (the frame pen's K215)
    let pen = native_theme_egui::stroke_width_of(
        &r.checkbox
            .indicator(native_theme_egui::native_theme::WidgetState::NONE),
    );
    let boxes: Vec<egui::Rect> = shapes
        .iter()
        .filter_map(|s| match s {
            egui::Shape::Rect(b)
                if b.round_to_pixels.is_none()
                    && Some(b.stroke.width) == pen
                    && b.stroke.color == egui::Color32::TRANSPARENT
                    && (b.rect.width() - b.rect.height()).abs() < 0.01 =>
            {
                Some(b.rect)
            }
            _ => None,
        })
        .collect();
    let [painted] = boxes.as_slice() else {
        panic!("one box of egui's: {boxes:?}");
    };
    assert!(
        painted.center().x > row.rect.left() + 100.0,
        "egui centres the box in a row 400 wide: {painted:?} in {:?}",
        row.rect
    );
    let meshes: Vec<egui::Rect> = shapes
        .iter()
        .filter_map(|s| match s {
            egui::Shape::Mesh(m) => Some(m.calc_bounds()),
            _ => None,
        })
        .collect();
    let [got] = meshes.as_slice() else {
        panic!("one mark: {meshes:?}");
    };
    let square = egui::Rect::from_center_size(painted.center(), egui::Vec2::splat(16.0));
    let check = r.marks.check.as_ref().expect("K36");
    let want = mesh_bounds(
        marks::shape(
            &ctx,
            square,
            check,
            0.0,
            egui::Stroke::new(2.002, egui::Color32::RED),
        )
        .expect("drawn"),
    );
    assert!(
        close(got.min, want.min) && close(got.max, want.max),
        "{got:?} != {want:?}"
    );
}

/// The label of the check box that draws the theme's mark is lettered as egui's own check box
/// in the same scope letters it: its glyphs in the colour egui would give them, though the
/// text shape's fallback colour, `fg_stroke`'s, is transparent.
#[test]
fn the_check_box_keeps_its_labels_colour() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let label = |shapes: &[egui::Shape]| {
        shapes.iter().find_map(|s| match s {
            egui::Shape::Text(t) if t.galley.text() == "Check" => {
                let format = t.galley.job.sections.first()?.format.color;
                Some(if format == egui::Color32::PLACEHOLDER {
                    t.fallback_color
                } else {
                    format
                })
            }
            _ => None,
        })
    };
    let (ours, _) = drawn_check_box(&ctx, true, false);
    let add = |ui: &mut egui::Ui| {
        let mut value = true;
        ui.native_scope(Role::Checkbox, RoleVariant::Selected, |ui| {
            ui.add(egui::Checkbox::new(&mut value, "Check"))
        })
        .inner
    };
    let _ = response(&ctx, idle(), add);
    let (out, _) = response(&ctx, idle(), add);
    assert_eq!(label(&ours), label(&flat(&out.shapes)));
    assert!(label(&ours).is_some());
}

/// The expander's arrow turns: before the title from right (closed) to down (open), a quarter
/// turn, its closed arrow pointing left from right to left; after the title from down to up.
#[test]
fn the_expander_arrow_closed_half_open_open() {
    use crate::expander::turn;
    let cases = [
        (0.0, false, false, -FRAC_PI_2),
        (0.5, false, false, -0.5 * FRAC_PI_2),
        (1.0, false, false, 0.0),
        (0.0, false, true, FRAC_PI_2),
        (0.5, false, true, 0.5 * FRAC_PI_2),
        (1.0, false, true, 0.0),
        (0.0, true, false, 0.0),
        (0.5, true, false, FRAC_PI_2),
        (1.0, true, false, PI),
        (1.0, true, true, PI),
    ];
    for (open, trailing, rtl, want) in cases {
        let got = turn(open, trailing, rtl);
        assert!(
            (got - want).abs() < 1e-6,
            "open {open}, trailing {trailing}, rtl {rtl}: {got} != {want}"
        );
    }
    // K42 at the closed turn points right, from right to left left
    let r = kde();
    let arrow = r.marks.arrow.as_ref().expect("K42");
    let tip = |turn: f32| placed(arrow, square(10.0), turn)[1];
    assert!(close(tip(turn(0.0, false, false)), egui::pos2(18.0, 15.0)));
    assert!(close(tip(turn(0.0, false, true)), egui::pos2(12.0, 15.0)));
}

/// Over every preset, light and dark, the arrow of a drop-down and of an expander and the outline
/// of a slider's knobs are as thick under the pointer and pressed as at rest, where the theme
/// states no pen for them too: egui's own states' lines are 1, 1.5 and 2 wide.
#[test]
fn a_mark_keeps_its_pen_in_every_state() {
    type Add = fn(&mut egui::Ui) -> egui::Response;
    let widgets: [(&str, Add, Option<f32>); 4] = [
        (
            "drop-down",
            |ui| {
                crate::combo_box::ComboBox::from_id_salt("pens")
                    .selected_text("Row")
                    .show_ui(ui, |_| ())
                    .response
            },
            None,
        ),
        (
            "expander",
            |ui| {
                crate::expander::Expander::new("Details")
                    .show(ui, |_| ())
                    .header_response
            },
            None,
        ),
        (
            "slider",
            |ui| ui.add(Slider::new(&mut 50.0, 0.0..=100.0)),
            Some(0.5),
        ),
        (
            "range slider",
            |ui| {
                ui.add(crate::slider::RangeSlider::new(
                    &mut 50.0,
                    &mut 90.0,
                    0.0..=100.0,
                ))
            },
            Some(0.5),
        ),
    ];
    let (mut wrong, mut drawn) = (Vec::new(), std::collections::BTreeSet::new());
    for &preset in Preset::ALL {
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            for (name, add, knob) in widgets {
                let ctx = installed_still(&NtTheme::preset(preset));
                ctx.set_theme(scheme);
                let _ = response(&ctx, idle(), add);
                let (_, laid) = response(&ctx, idle(), add);
                let rect = laid.rect;
                let on = match knob {
                    // the knob in the middle
                    Some(along) => rect.lerp_inside(egui::vec2(along, 0.5)),
                    None => rect.center(),
                };
                let widths = |input: egui::RawInput| {
                    let _ = response(&ctx, input, add);
                    let (out, _) = response(&ctx, idle(), add);
                    let mut widths: Vec<f32> = flat(&out.shapes)
                        .iter()
                        .filter(|shape| rect.expand(4.0).intersects(shape.visual_bounding_rect()))
                        .filter_map(|shape| match shape {
                            egui::Shape::Path(p) if !p.closed => Some(p.stroke.width),
                            egui::Shape::Circle(c) if !c.stroke.is_empty() => Some(c.stroke.width),
                            _ => None,
                        })
                        .collect();
                    widths.sort_by(f32::total_cmp);
                    widths
                };
                let rest = widths(idle());
                if !rest.is_empty() {
                    drawn.insert(name);
                }
                let hovered = widths(moved(on));
                let pressed = widths(pointer(on, true));
                // a line of its knob's own colour is one shape with it (`Outline::shapes_at`):
                // adwaita's dark knob under the pointer
                let one = preset == Preset::Adwaita && scheme == egui::Theme::Dark;
                for (state, widths) in [("hovered", hovered), ("pressed", pressed)] {
                    let short = one && knob.is_some() && widths.len() < rest.len();
                    let kept = short && widths.iter().all(|width| rest.contains(width));
                    if widths != rest && !kept {
                        wrong.push(format!(
                            "{preset:?} {scheme:?} {name} {state}: {widths:?}, at rest {rest:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(drawn.len(), widgets.len(), "every kind drawn: {drawn:?}");
}

/// The expander draws the theme's arrow, not egui's triangle: under kde-breeze, on the painted
/// header, one mesh, K42 in `expander.arrow(NONE)`'s square (10) at its pen (1.001) on the arrow's
/// box: open pointing down, closed pointing right, and closed pointing left where the theme's
/// context runs from right to left; no filled triangle.
#[test]
fn the_expander_draws_the_themes_arrow() {
    use native_theme_egui::native_theme::{Direction, WidgetState};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let icon = r.expander.arrow(WidgetState::NONE);
    assert_eq!((icon.size, icon.stroke_width), (10.0, Some(1.001)));
    let arrow = r.marks.arrow.as_ref().expect("K42");
    for (open, rtl, turn) in [
        (true, false, 0.0),
        (false, false, -FRAC_PI_2),
        (false, true, FRAC_PI_2),
    ] {
        let atlas = atlas_of(&theme, |c| {
            c.with_direction(if rtl { Direction::Rtl } else { Direction::Ltr })
        });
        let ctx = installed_atlas(&atlas);
        let add = |ui: &mut egui::Ui| {
            crate::expander::Expander::new("Details")
                .default_open(open)
                .show(ui, |ui| ui.label("Body"))
                .header_response
        };
        let _ = response(&ctx, at(1.0), add);
        let (out, header) = response(&ctx, at(1.0), add);
        let shapes = flat(&out.shapes);
        assert!(
            !shapes
                .iter()
                .any(|s| matches!(s, egui::Shape::Path(p) if p.closed && p.points.len() == 3)),
            "no triangle: {shapes:?}"
        );
        let arrow_box = Parts::of(&header)
            .and_then(|p| p.get("arrow"))
            .expect("the arrow's box");
        let meshes: Vec<egui::Rect> = shapes
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Mesh(m) => Some(m.calc_bounds()),
                _ => None,
            })
            .collect();
        let [got] = meshes.as_slice() else {
            panic!("open {open}, rtl {rtl}: one arrow: {meshes:?}");
        };
        let square = egui::Rect::from_center_size(arrow_box.center(), egui::Vec2::splat(10.0));
        let own = marks::shape(
            &ctx,
            square,
            arrow,
            turn,
            egui::Stroke::new(1.001, egui::Color32::RED),
        )
        .expect("drawn");
        let want = mesh_bounds(own);
        assert!(
            close(got.min, want.min) && close(got.max, want.max),
            "open {open}, rtl {rtl}: {got:?} != {want:?}"
        );
    }
}

/// `points` (a square of `side` at whole coordinates) turned by `degrees` clockwise about the
/// square's centre.
fn turned(points: &[[f32; 2]], side: f32, degrees: f32) -> Vec<egui::Pos2> {
    let centre = egui::pos2(10.0 + side / 2.0, 10.0 + side / 2.0);
    let rot = egui::emath::Rot2::from_angle(degrees.to_radians());
    points
        .iter()
        .map(|&[x, y]| centre + rot * (egui::pos2(10.0 + x, 10.0 + y) - centre))
        .collect()
}

/// The vertices epaint's tessellator makes of `Shape::line` through `points` at pen `width`, at
/// one pixel per point with egui's own options.
fn line_vertices(points: Vec<egui::Pos2>, width: f32) -> usize {
    let mut tessellator = Tessellator::new(1.0, TessellationOptions::default(), [1, 1], vec![]);
    let mut mesh = Mesh::default();
    tessellator.tessellate_shape(
        egui::Shape::line(points, egui::Stroke::new(width, egui::Color32::WHITE)),
        &mut mesh,
    );
    mesh.vertices.len()
}

/// An icon the theme states as `Grayscale` is drawn in the grey of its stated colour, its opacity
/// laid on once, also as an arrow on its way between two states (`marks::color`).
#[test]
fn a_grayscale_icon_is_the_grey_of_its_colour() -> TestResult {
    use native_theme_egui::native_theme::WidgetState as S;
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.combo_box.rules]]\nstates = [\"disabled\"]\n\
         chevron = { color = \"#d42235\", opacity = 0.5, rendering_mode = \"grayscale\" }\n",
    );
    let r = light(&theme);
    let want = egui::Color32::from_gray(98).gamma_multiply(0.5);
    let chevron = |state: S| r.combo_box.chevron(state);
    assert_eq!(crate::reads::icon(&chevron(S::DISABLED)), Some(want));
    let ctx = installed(&theme);
    let mut drawn = None;
    let _ = pass(&ctx, idle(), |ui| {
        let (id, own) = (egui::Id::unique("arrow"), egui::Color32::RED);
        drawn = Some(marks::color(ui.ctx(), id, &r, S::DISABLED, chevron, own));
    });
    assert_eq!(drawn, Some(want));
    Ok(())
}

/// The colour a drop-down's arrow is painted in under `theme`, drawn `dark` or light: at rest,
/// with the focus and no pointer on it, and disabled.
fn drop_down_arrow(theme: &NtTheme, dark: bool) -> Result<[egui::Color32; 3], String> {
    let ctx = installed_still(theme);
    if dark {
        ctx.set_theme(egui::Theme::Dark);
    }
    let shown = |enabled: bool, focused: bool| {
        let mut arrow = None;
        for _ in 0..3 {
            let (out, combo) = response(&ctx, idle(), |ui| {
                crate::combo_box::ComboBox::from_id_salt(("fruit", enabled))
                    .selected_text("Apple")
                    .enabled(enabled)
                    .show_ui(ui, |ui| ui.label("Banana"))
                    .response
            });
            if focused {
                combo.request_focus();
            }
            let at = Parts::of(&combo).and_then(|parts| parts.get("arrow"));
            // the pen's ends and its feather reach a little out of the arrow's square
            arrow = at.map(|at| at.expand(2.0)).and_then(|at| {
                flat(&out.shapes).iter().find_map(|shape| match shape {
                    egui::Shape::Mesh(mesh) if at.contains_rect(mesh.calc_bounds()) => {
                        // the pen's core, the feather's edge being clear
                        let colors = mesh.vertices.iter().map(|vertex| vertex.color);
                        colors.max_by_key(|color| color.a())
                    }
                    // the crate's own chevron, where the theme states no arrow
                    egui::Shape::Path(path) if path.points.len() == 3 => match path.stroke.color {
                        egui::epaint::ColorMode::Solid(color) => Some(color),
                        _ => None,
                    },
                    _ => None,
                })
            });
        }
        arrow.ok_or_else(|| format!("no arrow, enabled {enabled}, focused {focused}"))
    };
    Ok([
        shown(true, false)?,
        shown(true, true)?,
        shown(false, false)?,
    ])
}

/// The drop-down's arrow is in the colour `combo_box.chevron` states for its state: kde-breeze's
/// ButtonText mixed 15 % towards Button at rest, WindowText with the focus and no pointer on it,
/// the Disabled group's mix disabled (kde-more.md K44); that last one takes no fade over it.
/// Where the theme states no colour it is the label's (material-3).
#[test]
fn the_drop_down_arrow_is_in_the_stated_colour() -> TestResult {
    use egui::Color32;
    use native_theme_egui::native_theme::WidgetState as S;
    let gray = |r, g, b| Color32::from_rgb(r, g, b);
    let faded = patched_theme(Preset::KdeBreeze, "[colors]\ndisabled_opacity = 0.5\n");
    for (theme, name) in [
        (NtTheme::preset(Preset::KdeBreeze), "kde-breeze"),
        (faded, "kde-breeze at a disabled opacity of 0.5"),
    ] {
        for (dark, rest, focused) in [
            (false, gray(0x44, 0x46, 0x49), gray(0x23, 0x26, 0x29)),
            (true, gray(0xdc, 0xdd, 0xdd), gray(0xfc, 0xfc, 0xfc)),
        ] {
            let context = if dark {
                ThemeContext::dark()
            } else {
                ThemeContext::light()
            };
            let off = theme.resolve(&context).combo_box.chevron(S::DISABLED);
            let off = crate::reads::icon(&off).ok_or("a stated disabled arrow")?;
            assert_ne!(off, rest);
            let drawn = drop_down_arrow(&theme, dark)?;
            assert_eq!(drawn, [rest, focused, off], "{name}, dark {dark}");
        }
    }
    let theme = NtTheme::preset(Preset::Material3);
    let r = light(&theme);
    assert_eq!(crate::reads::icon(&r.combo_box.chevron(S::NONE)), None);
    let label = crate::reads::text_color_of(&r.combo_box.label(S::NONE)).ok_or("a label")?;
    assert_eq!(drop_down_arrow(&theme, false)?[0], label);
    Ok(())
}

/// O7: whether epaint mitres K42's and K36's corners, both right angles, at every turn. epaint
/// cuts a corner whose mitre normal's squared length is below 0.5 (`tessellator.rs`,
/// `Path::add_open_points`, "sharper_than_a_right_angle"), a right angle's exactly, so the
/// rounding of the turned points decides: a cut corner is one more path point, so more
/// vertices than a mitred one. Counted over 360 turns of one degree, the arrow at pen 1 in its
/// square of 10 and the check at pen 2 in its box of 16. epaint cuts some, so `marks::shape`
/// strokes each line from points and mitre normals of its own; the counts are the reason.
#[test]
fn o7_epaint_cuts_a_right_angle_at_some_turns() {
    for (name, points, side, width) in [("K42", &K42, 10.0, 1.0), ("K36", &K36, 16.0, 2.0)] {
        let counts: Vec<usize> = (0..360)
            .map(|degrees| line_vertices(turned(points, side, degrees as f32), width))
            .collect();
        let mitred = counts.iter().copied().min().unwrap_or_default();
        let cut: Vec<usize> = (0..360).filter(|&d| counts[d] > mitred).collect();
        println!("O7 {name}: cut at {} of 360 turns: {cut:?}", cut.len());
        assert!(
            !cut.is_empty(),
            "{name}: epaint mitres every turn; marks::shape could be Shape::line"
        );
    }
}
