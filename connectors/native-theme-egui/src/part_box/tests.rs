//! A part's box against the theme: each colour read at pixel centres of the tessellated shapes.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use egui::CornerRadius as Radius;
use native_theme::{CornerRadius, Corners, Stroke as Line, StrokeAlign, StrokeSide};

use super::*;

/// One pixel a point, epaint's own options.
fn on() -> PixelGrid {
    PixelGrid {
        pixels_per_point: 1.0,
        options: TessellationOptions::default(),
    }
}

/// The colour `shape` leaves on white at the centre of the pixel `(x, y)`, red, green and blue
/// out of 255: its triangles laid in order, each corner's colour spread between them, as a GPU
/// samples them (a hair off the centre, so that no centre lies on a shared edge).
fn seen(shape: &Shape, x: f32, y: f32) -> [f32; 3] {
    let at = pos2(x + 0.5003, y + 0.5007);
    let mut mesh = Mesh::default();
    Tessellator::new(1.0, on().options, [1, 1], Vec::new())
        .tessellate_shape(shape.clone(), &mut mesh);
    let mut out = [255.0_f32; 3];
    for three in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [three[0], three[1], three[2]].map(|i| mesh.vertices[i as usize]);
        let cross = |o: Pos2, p: Pos2, q: Pos2| (p - o).x * (q - o).y - (p - o).y * (q - o).x;
        let whole = cross(a.pos, b.pos, c.pos);
        if whole == 0.0 {
            continue;
        }
        let parts = [
            cross(at, b.pos, c.pos) / whole,
            cross(a.pos, at, c.pos) / whole,
            cross(a.pos, b.pos, at) / whole,
        ];
        if parts.iter().any(|p| *p < 0.0) {
            continue;
        }
        let color: [f32; 4] = std::array::from_fn(|i| {
            [a, b, c]
                .iter()
                .zip(parts)
                .map(|(v, p)| f32::from(v.color.to_array()[i]) * p)
                .sum()
        });
        for (out, over) in out.iter_mut().zip(color) {
            *out = over + *out * (1.0 - color[3] / 255.0);
        }
    }
    out
}

fn assert_seen(shape: &Shape, (x, y): (f32, f32), want: [f32; 3], what: &str) {
    let got = seen(shape, x, y);
    let near = got.iter().zip(want).all(|(a, b)| (a - b).abs() <= 2.0);
    assert!(near, "{what} at {x}, {y}: {got:?}, want {want:?}");
}

/// A part of `fill`, `line` and `corners`, all stated.
fn part(fill: Paint, line: Line, corners: Corners) -> PartStyle {
    let mut part = PartStyle::default();
    part.fill = fill;
    part.stroke = line;
    part.corners = corners;
    part.stated = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
    part
}

fn round(radius: f32, curve: CornerCurve) -> Corners {
    Corners {
        radius: CornerRadius::Uniform(radius),
        curve,
    }
}

fn side(width: f32, color: Color) -> StrokeSide {
    StrokeSide {
        width,
        paint: Paint::Solid(color),
    }
}

const BLACK: Color = Color::BLACK;
const RED: Color = Color::rgb(1.0, 0.0, 0.0);
const GREEN: Color = Color::rgb(0.0, 1.0, 0.0);
const BLUE: Color = Color::rgb(0.0, 0.0, 1.0);

fn linear(angle_deg: f32, stops: &[(f32, Color)]) -> Paint {
    Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg,
        stops: stops
            .iter()
            .map(|&(offset, color)| GradientStop { offset, color })
            .collect(),
        blend: BlendMode::Normal,
    }])
}

/// The rectangle egui would paint: 20 by 20 from the origin.
fn painted(radius: u8, fill: Color32, line: Stroke) -> RectShape {
    let rect = Rect::from_min_size(Pos2::ZERO, Vec2::splat(20.0));
    RectShape::new(rect, Radius::same(radius), fill, line, StrokeKind::Inside)
}

/// A part whose corners are circular, whose sides are alike and whose fill is one colour keeps
/// egui's rectangle: without the check every frame of every theme would become a mesh.
#[test]
fn a_part_that_states_no_more_keeps_eguis_rectangle() {
    let plain = part(
        Paint::Solid(RED),
        Line::Uniform {
            width: 1.0,
            color: BLACK,
            align: StrokeAlign::Inside,
        },
        round(4.0, CornerCurve::Circular),
    );
    let frame = painted(4, Color32::RED, Stroke::new(1.0, Color32::BLACK));
    assert!(!needs_part_box(&plain));
    assert!(part_box(&frame, &plain, on(), 1.0).is_none());
    assert!(part_box(&frame, &PartStyle::default(), on(), 1.0).is_none());
}

/// The continuous corner runs through the ends of fits.md C1's three cubics at the radius the
/// part states, in every corner; in a box whose side is shorter than it reaches, from the
/// side's middle. With egui's circle the first point would lie at the radius, not at 1.52866 of
/// it.
#[test]
fn a_continuous_corner_lies_on_the_fitted_curve() {
    let ends = |size: Vec2, radius: f32| -> Vec<Pos2> {
        let rect = Rect::from_min_size(Pos2::ZERO, size);
        let stated = part(
            Paint::Solid(RED),
            Line::None,
            round(radius, CornerCurve::Continuous),
        );
        let frame = RectShape::filled(rect, Radius::same(radius as u8), Color32::RED);
        let frame = RectShape {
            stroke_kind: StrokeKind::Inside,
            ..frame
        };
        match part_box(&frame, &stated, on(), 1.0) {
            Some(Shape::Path(path)) => {
                assert!(path.closed && path.fill == Color32::RED);
                path.points
            }
            other => panic!("not one path: {other:?}"),
        }
    };
    let holds = |points: &[Pos2], want: Pos2| {
        assert!(
            points.iter().any(|p| p.distance(want) < 1.0e-3),
            "{want:?} is not among {points:?}"
        );
    };
    let (w, h, r) = (200.0, 100.0, 16.0);
    let points = ends(vec2(w, h), r);
    for (x, y) in [
        (0.0, 1.52866 * r),
        (0.07491 * r, 0.63149 * r),
        (0.63149 * r, 0.07491 * r),
        (1.52866 * r, 0.0),
    ] {
        holds(&points, pos2(x, y));
        holds(&points, pos2(w - x, y));
        holds(&points, pos2(w - x, h - y));
        holds(&points, pos2(x, h - y));
    }
    // 24 high: the left side's two corners meet in its middle, 12 from either end, in one place,
    // a hundredth of a radius at most from the side
    let points = ends(vec2(w, 24.0), 12.0);
    let in_the_middle = |p: &&Pos2| p.x < 1.0 && (p.y - 12.0).abs() < 1.0e-3;
    let met: Vec<_> = points.iter().filter(in_the_middle).collect();
    assert!(met.len() == 1 && met[0].x < 0.12, "{met:?}");
    let highest = points.iter().map(|p| p.y).fold(0.0, f32::max);
    assert!((highest - 24.0).abs() < 1.0e-3, "{highest}");
}

/// A box with too little room for its continuous corner, macOS 26's large push button, 28 high with
/// corners of 14, and a square that is all corner: in one colour, with a line, with a gradient and
/// with lines that differ, every vertex epaint makes of it is a place, and the pixels at the middle
/// of the left and the right side hold the line and the fill, the outermost but for what the curve
/// leaves of it there. Where the curve ran over the middle and back, two opposite edges met there
/// and epaint's vertices were no number.
#[test]
fn a_small_box_with_a_continuous_corner_is_whole() {
    use crate::shadow::curve::{across_at, reach};
    let corners = |radius| round(radius, CornerCurve::Continuous);
    let uniform = Line::Uniform {
        width: 2.0,
        color: BLUE,
        align: StrokeAlign::Inside,
    };
    let sides = Line::sides(
        side(1.0, BLACK),
        side(2.0, BLUE),
        side(1.0, BLACK),
        side(2.0, BLUE),
        StrokeAlign::Inside,
    );
    let flat = Paint::Solid(RED);
    let graded = linear(180.0, &[(0.0, RED), (1.0, RED)]);
    let (none, blue) = (Stroke::NONE, Stroke::new(2.0, Color32::BLUE));
    let looks = [
        ("one colour", &flat, Line::None, none),
        ("a line", &flat, uniform.clone(), blue),
        ("a gradient", &graded, Line::None, none),
        ("a gradient and a line", &graded, uniform, blue),
        ("sides", &flat, sides.clone(), none),
        ("a gradient and sides", &graded, sides, none),
    ];
    let boxes = [
        (80.0, 24.0, 12),
        (80.0, 28.0, 14),
        (80.0, 30.0, 14),
        (50.0, 50.0, 25),
        (18.0, 18.0, 9),
    ];
    for (w, h, radius) in boxes {
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(w, h));
        for (look, fill, line, stroke) in &looks {
            let stated = part((*fill).clone(), line.clone(), corners(f32::from(radius)));
            let own = Radius::same(radius);
            let frame = RectShape::new(rect, own, Color32::RED, *stroke, StrokeKind::Inside);
            for pixels_per_point in [1.0, 1.25, 1.5, 2.0] {
                let what = format!("{look}, {w} by {h}, at {pixels_per_point}");
                let on = PixelGrid {
                    pixels_per_point,
                    ..on()
                };
                let shape = part_box(&frame, &stated, on, 1.0).expect("a curve");
                let mut mesh = Mesh::default();
                Tessellator::new(pixels_per_point, on.options, [1, 1], Vec::new())
                    .tessellate_shape(shape, &mut mesh);
                let around = rect.expand(2.0);
                let held = mesh.vertices.iter().all(|v| around.contains(v.pos));
                assert!(held && !mesh.vertices.is_empty(), "{what}");
            }
            let shape = part_box(&frame, &stated, on(), 1.0).expect("a curve");
            let lined = !matches!(line, Line::None);
            // what the curve leaves of the outermost pixel at its centre, half a pixel below the
            // middle, and the hundredth of a pixel its chords may lie inside it, in steps of 255
            let (radius, half) = (f64::from(radius), 0.5 * f64::from(h));
            let reaches = [reach(radius, 0.5 * f64::from(w)), reach(radius, half)];
            let left = 255.0 * (across_at(radius, reaches, half - 0.5) + 0.01) + 1.0;
            for (from_side, blue, left) in [
                (0.0, lined, left as f32),
                (1.0, lined, 20.0),
                (3.0, false, 20.0),
            ] {
                for x in [from_side, w - 1.0 - from_side] {
                    let y = (0.5 * h).floor();
                    let [red, green, of_blue] = seen(&shape, x, y);
                    let (most, least) = if blue { (of_blue, red) } else { (red, of_blue) };
                    assert!(
                        most > 255.0 - left && least < left && green < left,
                        "{look}, {w} by {h}, at {x}, {y}: {red}, {green}, {of_blue}"
                    );
                }
            }
        }
    }
}

/// The line beside a continuous corner is whole pixels wide at a fractional scale, one at 1.25 and
/// two at 1.5. At its exact width it covered a quarter of the next pixel too.
#[test]
fn a_continuous_corners_line_is_whole_pixels() {
    let line = Line::Uniform {
        width: 1.0,
        color: BLACK,
        align: StrokeAlign::Inside,
    };
    let stated = part(
        Paint::Solid(RED),
        line,
        round(10.4, CornerCurve::Continuous),
    );
    let frame = painted(10, Color32::RED, Stroke::new(1.0, Color32::BLACK));
    for (pixels_per_point, pixels) in [(1.0, 1.0), (1.25, 1.0), (1.5, 2.0)] {
        let on = PixelGrid {
            pixels_per_point,
            ..on()
        };
        let Some(Shape::Path(path)) = part_box(&frame, &stated, on, 1.0) else {
            panic!("one path on the curve at {pixels_per_point}");
        };
        let wide = path.stroke.width * pixels_per_point;
        assert!((wide - pixels).abs() < 1e-3, "{pixels_per_point}: {wide}");
    }
}

/// The shadows lie on the corners the box is drawn with: at the stated 10.4, on the continuous
/// curve and on the circle, where [`part_box`] draws it, and at egui's whole 10 where egui does. A
/// gradient's box and its shadow stood on corners of their own.
#[test]
fn a_shadow_has_its_boxs_corners() {
    let (circular, continuous) = (CornerCurve::Circular, CornerCurve::Continuous);
    let graded = || linear(180.0, &[(0.0, RED), (1.0, BLUE)]);
    let lower = || {
        Line::sides(
            StrokeSide::default(),
            StrokeSide::default(),
            side(1.0, BLACK),
            StrokeSide::default(),
            StrokeAlign::Inside,
        )
    };
    for (fill, line, curve, radius) in [
        (Paint::Solid(RED), Line::None, continuous, 10.4),
        (graded(), Line::None, circular, 10.4),
        (Paint::Solid(RED), lower(), circular, 10.4),
        (Paint::Solid(RED), Line::None, circular, 10.0),
    ] {
        let stated = part(fill, line, round(10.4, curve));
        let corners = shadow_corners(Radius::same(10), &stated);
        assert_eq!(corners, ([radius; 4], curve), "{stated:?}");
    }
}

/// The line on a continuous corner is the frame's, along the inside of the curve, and a corner
/// egui draws square stays square.
#[test]
fn a_continuous_corner_keeps_the_frames_line_and_its_square_corners() {
    let stated = part(
        Paint::Solid(RED),
        Line::None,
        round(6.0, CornerCurve::Continuous),
    );
    let mut frame = painted(6, Color32::RED, Stroke::new(2.0, Color32::BLUE));
    frame.corner_radius.sw = 0;
    let shape = part_box(&frame, &stated, on(), 1.0).expect("a curve");
    assert_seen(&shape, (10.0, 0.0), [0.0, 0.0, 255.0], "the line");
    assert_seen(&shape, (10.0, 1.0), [0.0, 0.0, 255.0], "the line");
    assert_seen(&shape, (10.0, 2.0), [255.0, 0.0, 0.0], "the fill");
    assert_seen(&shape, (0.0, 19.0), [0.0, 0.0, 255.0], "the square corner");
    assert_seen(&shape, (0.0, 0.0), [255.0; 3], "outside the curve");
}

/// A linear gradient runs from the one end of the box to the other at its angle, 180 degrees
/// from the top down, 0 up and 90 to the right, and turns at its stops: as one flat colour every
/// pixel would be alike.
#[test]
fn a_linear_gradient_runs_through_its_stops() {
    let stops = [(0.0, RED), (0.5, GREEN), (1.0, BLUE)];
    // the colour `t` of the way
    let want = |t: f32| {
        let t = 2.0 * t;
        if t < 1.0 {
            [255.0 * (1.0 - t), 255.0 * t, 0.0]
        } else {
            [0.0, 255.0 * (2.0 - t), 255.0 * (t - 1.0)]
        }
    };
    for (angle, along) in [
        (180.0, [(10.0, 2.0), (10.0, 9.0), (10.0, 17.0)]),
        (0.0, [(10.0, 17.0), (10.0, 10.0), (10.0, 2.0)]),
        (90.0, [(2.0, 10.0), (9.0, 10.0), (17.0, 10.0)]),
    ] {
        let stated = part(linear(angle, &stops), Line::None, Corners::NONE);
        let frame = painted(0, Color32::GRAY, Stroke::NONE);
        let shape = part_box(&frame, &stated, on(), 1.0).expect("a gradient");
        for ((x, y), t) in along.into_iter().zip([2.5, 9.5, 17.5]) {
            assert_seen(&shape, (x, y), want(t / 20.0), &format!("{angle} degrees"));
        }
    }
}

/// A polygon out of the box is in the gradient's colours at its places: under a box 20 high whose
/// gradient runs down, its last colour; under one whose gradient runs to the right, the colour over
/// each place, and beside it the nearest end's. A part of one colour has none. Filled in one colour
/// each place would be alike.
#[test]
fn a_polygon_beside_the_box_goes_on_in_its_gradient() {
    let below = || {
        vec![
            pos2(-10.0, 20.0),
            pos2(30.0, 20.0),
            pos2(30.0, 30.0),
            pos2(-10.0, 30.0),
        ]
    };
    let rect = Rect::from_min_size(Pos2::ZERO, Vec2::splat(20.0));
    let filled = |fill: Paint, rect: Rect| {
        let stated = part(fill, Line::None, Corners::NONE);
        part_fill(below(), rect, &stated, on())
    };
    let stops = [(0.0, RED), (1.0, BLUE)];
    let down = filled(linear(180.0, &stops), rect).expect("a gradient");
    for x in [-5.0, 2.0, 17.0] {
        assert_seen(&down, (x, 25.0), [0.0, 0.0, 255.0], "down");
    }
    let right = filled(linear(90.0, &stops), rect).expect("a gradient");
    for (x, t) in [
        (-5.0, 0.0),
        (4.0, 4.5 / 20.0),
        (15.0, 15.5 / 20.0),
        (25.0, 1.0),
    ] {
        let want = [255.0 * (1.0 - t), 0.0, 255.0 * t];
        assert_seen(&right, (x, 25.0), want, "to the right");
    }
    assert!(filled(Paint::Solid(RED), rect).is_none(), "one colour");
    let sizeless = Rect::from_min_size(Pos2::ZERO, Vec2::ZERO);
    assert!(filled(linear(90.0, &stops), sizeless).is_none(), "no box");
}

/// The stated line lies over the gradient, whose fill a faded frame fades with, and a frame egui
/// paints no fill for gets none.
#[test]
fn a_gradient_keeps_the_line_and_the_fade() {
    let stated = part(
        linear(180.0, &[(0.0, BLACK), (1.0, BLACK)]),
        Line::Uniform {
            width: 1.0,
            color: RED,
            align: StrokeAlign::Inside,
        },
        Corners::NONE,
    );
    let frame = painted(0, Color32::BLACK, Stroke::new(1.0, Color32::RED));
    let shape = part_box(&frame, &stated, on(), 1.0).expect("a gradient");
    assert_seen(&shape, (10.0, 0.0), [255.0, 0.0, 0.0], "the line");
    assert_seen(&shape, (10.0, 1.0), [0.0; 3], "the fill");
    let half = part_box(&frame, &stated, on(), 0.5).expect("a gradient");
    assert_seen(&half, (10.0, 10.0), [127.5; 3], "half shown");
    let bare = painted(0, Color32::TRANSPARENT, Stroke::NONE);
    assert!(
        part_box(&bare, &stated, on(), 1.0)
            .is_none_or(|shape| { seen(&shape, 10.0, 10.0) == [255.0; 3] })
    );
}

/// A radial gradient and a gradient laid by another blend are not drawn, and have no one colour
/// either; a linear one's is the colour halfway along it.
#[test]
fn only_a_linear_gradient_laid_plainly_is_drawn() {
    let stops: std::sync::Arc<[GradientStop]> = vec![GradientStop {
        offset: 0.0,
        color: RED,
    }]
    .into();
    let multiplied = Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg: 0.0,
        stops,
        blend: BlendMode::Multiply,
    }]);
    assert_eq!(halfway(&multiplied), None);
    assert!(!needs_part_box(&part(
        multiplied,
        Line::None,
        Corners::NONE
    )));
    let grey = halfway(&linear(0.0, &[(0.0, BLACK), (1.0, Color::WHITE)])).expect("a colour");
    assert_eq!(to_color32(grey), Color32::from_gray(128));
}

/// Windows' push button (docs/todo_v0.8.3_correct-values-facts/limits.md L60): one width on
/// every side and a darker colour on the lower one alone, each translucent line laid once over
/// the fill, round corners 4. As egui's one stroke the lower side was the upper one's.
#[test]
fn a_side_of_another_colour_has_it() {
    let (light, dark) = (
        Color::new(0.0, 0.0, 0.0, 0.2),
        Color::new(0.0, 0.0, 0.0, 0.6),
    );
    let stated = part(
        Paint::Solid(Color::WHITE),
        Line::sides(
            side(1.0, light),
            side(1.0, light),
            side(1.0, dark),
            side(1.0, light),
            StrokeAlign::Inside,
        ),
        round(4.0, CornerCurve::Circular),
    );
    let frame = painted(4, Color32::WHITE, Stroke::new(1.0, to_color32(light)));
    let shape = part_box(&frame, &stated, on(), 1.0).expect("sides of their own");
    assert_seen(&shape, (10.0, 0.0), [204.0; 3], "the top");
    assert_seen(&shape, (0.0, 10.0), [204.0; 3], "the left");
    assert_seen(&shape, (19.0, 10.0), [204.0; 3], "the right");
    assert_seen(&shape, (10.0, 19.0), [102.0; 3], "the bottom");
    assert_seen(&shape, (10.0, 18.0), [255.0; 3], "the fill");
}

/// No ground shows between a fill and the opaque lines `Outside` it round a corner: a black box
/// of black lines, the lower one wider, is black on white from half a pixel within its edge. With
/// the two soft edges on one curve the ground showed through by up to a quarter, 63 of 255.
#[test]
fn no_ground_shows_between_a_fill_and_its_sides() {
    let stated = part(
        Paint::Solid(BLACK),
        Line::sides(
            side(1.0, BLACK),
            side(1.0, BLACK),
            side(2.0, BLACK),
            side(1.0, BLACK),
            StrokeAlign::Outside,
        ),
        round(6.0, CornerCurve::Circular),
    );
    let frame = painted(6, Color32::BLACK, Stroke::new(1.0, Color32::BLACK));
    let shape = part_box(&frame, &stated, on(), 1.0).expect("sides of their own");
    for (x, y) in (0_u8..6).flat_map(|x| (0_u8..6).map(move |y| (x, y))) {
        // the two corners at the left, by the distance from the middle of their circles
        for top in [true, false] {
            let (x, y) = (f32::from(x), f32::from(y));
            let within = 6.0 - vec2(5.5 - x, 5.5 - y).length();
            let y = if top { y } else { 19.0 - y };
            let [red, ..] = seen(&shape, x, y);
            assert!(within < 0.5 || red <= 20.0, "{red} at {x}, {y}");
        }
    }
}

/// A line on the lower side alone round corners of 4 (Windows' focused field, windows.md D22):
/// 2 high along the bottom, none at the top and the sides, run out round the corners and nowhere
/// past the box's corner. Straight rectangles would paint the corner pixels.
#[test]
fn a_line_on_one_side_runs_out_round_the_corners() {
    let stated = part(
        Paint::Solid(Color::WHITE),
        Line::sides(
            StrokeSide::default(),
            StrokeSide::default(),
            side(2.0, BLUE),
            StrokeSide::default(),
            StrokeAlign::Inside,
        ),
        round(4.0, CornerCurve::Circular),
    );
    let blue = [0.0, 0.0, 255.0];
    let frame = painted(4, Color32::WHITE, Stroke::NONE);
    let rect = frame.rect;
    for shape in [
        part_box(&frame, &stated, on(), 1.0).expect("the box"),
        round_sides(rect, &stated, on()).expect("the lines alone"),
    ] {
        assert_seen(&shape, (10.0, 19.0), blue, "the line");
        assert_seen(&shape, (10.0, 18.0), blue, "the line");
        for at in [
            (10.0, 17.0),
            (10.0, 0.0),
            (0.0, 10.0),
            (0.0, 19.0),
            (19.0, 19.0),
        ] {
            assert_seen(&shape, at, [255.0; 3], "no line");
        }
    }
    let mut square = stated;
    square.corners = Corners::NONE;
    assert!(round_sides(rect, &square, on()).is_none());
}
