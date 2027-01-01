//! The marks of GNOME, Windows and macOS as they were fitted to the
//! platforms' pictures (docs/todo_v0.8.3_correct-values-facts/fits.md, §3, M1
//! to M16), drawn.

use super::*;

/// A mark of round lines, or of one box with the radius of its corners.
enum Fitted {
    Lines(&'static [&'static [[f32; 2]]], f32),
    Box([f32; 4], f32),
}

/// The rows, each with the side of its square in logical pixels; those of
/// lines with the points that fit a line with round corners too, and the
/// line's width.
const ROWS: [(&str, f32, Fitted); 14] = [
    (
        "M1, GNOME's check",
        20.0,
        Fitted::Lines(&[&[[0.25, 0.501], [0.451, 0.699], [0.75, 0.301]]], 2.0),
    ),
    (
        "M2, GNOME's mixed",
        20.0,
        Fitted::Box([0.201, 0.4, 0.597, 0.2], 0.1),
    ),
    (
        "M3, GNOME's arrow",
        16.0,
        Fitted::Lines(&[&[[0.188, 0.376], [0.5, 0.687], [0.811, 0.376]]], 2.0),
    ),
    (
        "M4, GNOME's expander",
        16.0,
        Fitted::Lines(&[&[[0.251, 0.376], [0.5, 0.625], [0.749, 0.376]]], 2.0),
    ),
    (
        "M5, Windows' check",
        12.0,
        Fitted::Lines(&[&[[0.12, 0.557], [0.376, 0.803], [0.885, 0.3]]], 1.23),
    ),
    (
        "M6, Windows' menu check",
        12.0,
        Fitted::Lines(&[&[[0.152, 0.523], [0.373, 0.753], [0.848, 0.276]]], 0.84),
    ),
    (
        "M7, Windows' mixed",
        12.0,
        Fitted::Box([0.156, 0.448, 0.692, 0.104], 0.052),
    ),
    (
        "M8, Windows' arrow",
        12.0,
        Fitted::Lines(&[&[[0.213, 0.359], [0.5, 0.644], [0.787, 0.359]]], 1.0),
    ),
    (
        "M9, macOS 15's check",
        14.0,
        Fitted::Lines(&[&[[0.233, 0.56], [0.429, 0.787], [0.76, 0.291]]], 2.0),
    ),
    (
        "M10, macOS 15's mixed",
        14.0,
        Fitted::Box([0.157, 0.411, 0.695, 0.179], 0.089),
    ),
    (
        "M12, macOS 26's check",
        16.0,
        Fitted::Lines(&[&[[0.25, 0.545], [0.432, 0.755], [0.736, 0.293]]], 2.0),
    ),
    (
        "M13, macOS 26's mixed",
        16.0,
        Fitted::Box([0.298, 0.438, 0.404, 0.125], 0.062),
    ),
    (
        "M14, macOS 26's combo box",
        16.0,
        Fitted::Lines(&[&[[0.316, 0.412], [0.5, 0.588], [0.684, 0.412]]], 1.5),
    ),
    (
        "M16, macOS 26's pop-up button",
        16.0,
        Fitted::Lines(
            &[
                &[[0.298, 0.441], [0.478, 0.268], [0.658, 0.441]],
                &[[0.298, 0.656], [0.478, 0.828], [0.658, 0.656]],
            ],
            1.44,
        ),
    ),
];

impl Fitted {
    /// The shape as a theme states it, and its line's width.
    fn stated(&self) -> (MarkShape, f32) {
        match self {
            Self::Lines(lines, stroke) => {
                let lines: Vec<Arc<[[f32; 2]]>> = lines.iter().map(|l| Arc::from(*l)).collect();
                let shape = MarkShape::Lines {
                    lines: lines.into(),
                    round: true,
                };
                (shape, *stroke)
            }
            Self::Box(b, corner_radius) => {
                let shape = MarkShape::Boxes {
                    boxes: Arc::from([*b]),
                    corner_radius: *corner_radius,
                };
                // A box has no line; the style's width is read for none.
                (shape, 2.0)
            }
        }
    }

    /// Whether `p`, in logical pixels from the corner of a square `side`
    /// wide, lies in the shape.
    fn holds(&self, p: [f32; 2], side: f32) -> bool {
        match self {
            Self::Lines(lines, stroke) => lines.iter().any(|line| {
                line.windows(2).any(|pair| match pair {
                    [a, b] => {
                        to_segment(p, a.map(|v| v * side), b.map(|v| v * side)) <= stroke / 2.0
                    }
                    _ => false,
                })
            }),
            Self::Box(b, radius) => {
                let [left, top, width, height] = b.map(|v| v * side);
                // No corner is rounder than half the box, as in an SVG.
                let radius = (radius * side).min(width / 2.0).min(height / 2.0);
                let beyond = |at: f32, start: f32, long: f32| {
                    (start + radius - at)
                        .max(at - (start + long - radius))
                        .max(0.0)
                };
                let [x, y] = p;
                beyond(x, left, width).hypot(beyond(y, top, height)) <= radius
            }
        }
    }
}

/// How finely a pixel is measured, each way.
const PARTS: u16 = 16;

/// Each fitted mark is drawn where its points and its line's width put it,
/// at scale 1 and 2: no pixel off its exact cover by more than one of the
/// four rows tiny-skia samples a pixel in, and the mark's ink as much as its
/// shape holds. Without the theme's points in the picture, or with flat ends
/// or sharp corners, one of them is.
#[test]
fn the_fitted_marks_are_drawn_where_their_points_are() -> TestResult {
    for scale in [1.0_f32, 2.0] {
        for (name, side, fitted) in &ROWS {
            let (shape, stroke) = fitted.stated();
            // tiny-skia draws a line up to a pixel wide as a hairline made
            // fainter, not as its outline.
            if stroke * scale <= 1.0 {
                continue;
            }
            let (shot, window) = super::drawn(&shape, &black(*side, stroke), Turn::Down, scale)?;
            let pixels = ((side + 2.0 * PAD) * scale) as u32;
            let (mut ink, mut held) = (0.0_f32, 0.0_f32);
            for y in 0..pixels {
                for x in 0..pixels {
                    let [got, ..] = window.pixel(&shot, scale, x, y).ok_or("no pixel")?;
                    let got = f32::from(255 - got) / 255.0;
                    let at = |pixel: u32, part: u16| {
                        let part = (f32::from(part) + 0.5) / f32::from(PARTS);
                        (pixel as f32 + part) / scale - PAD
                    };
                    let inside = (0..PARTS)
                        .flat_map(|down| (0..PARTS).map(move |across| (across, down)))
                        .filter(|&(across, down)| fitted.holds([at(x, across), at(y, down)], *side))
                        .count();
                    let want = inside as f32 / f32::from(PARTS * PARTS);
                    assert!(
                        (got - want).abs() <= 0.25,
                        "{name} at {scale}: {got} of ({x}, {y}), expected {want}"
                    );
                    ink += got;
                    held += want;
                }
            }
            assert!(held > 1.0, "{name} at {scale}: {held}");
            // An upright box little more than a pixel high holds four or five
            // of the rows sampled, a fifth of its ink.
            let few_rows = scale <= 1.0 && matches!(fitted, Fitted::Box(..));
            assert!(
                few_rows || (ink / held - 1.0).abs() < 0.06,
                "{name} at {scale}: {ink} drawn of {held}"
            );
        }
    }
    Ok(())
}
