//! The marks of GNOME, Windows and macOS as their captures were fitted
//! (`docs/todo_v0.8.3_correct-values-facts/fits.md`, M1 to M14), stated by a patch and drawn.

use super::pixels::Picture;
use super::*;

use native_theme_egui::native_theme::MarkShape;

use crate::check_box::CheckBox;
use crate::marks;
use crate::parts::Parts;

/// A line mark: its row, its points, whether it is round, the side of its square and its pen.
type Line = (&'static str, [[f32; 2]; 3], bool, f32, f32);

const CHECKS: [Line; 4] = [
    (
        "M1",
        [[0.25, 0.503], [0.451, 0.693], [0.752, 0.301]],
        true,
        20.0,
        2.0,
    ),
    (
        "M5",
        [[0.118, 0.559], [0.376, 0.8], [0.886, 0.301]],
        true,
        12.0,
        1.23,
    ),
    (
        "M9",
        [[0.233, 0.56], [0.429, 0.787], [0.76, 0.291]],
        true,
        14.0,
        2.0,
    ),
    (
        "M12",
        [[0.245, 0.548], [0.431, 0.742], [0.741, 0.295]],
        true,
        16.0,
        2.0,
    ),
];

const ARROWS: [Line; 3] = [
    (
        "M3",
        [[0.187, 0.377], [0.5, 0.682], [0.813, 0.377]],
        true,
        16.0,
        2.0,
    ),
    (
        "M8",
        [[0.218, 0.366], [0.5, 0.642], [0.782, 0.366]],
        false,
        12.0,
        1.0,
    ),
    (
        "M14",
        [[0.316, 0.412], [0.5, 0.588], [0.684, 0.412]],
        true,
        16.0,
        1.5,
    ),
];

/// A half-checked mark: its row, its box, its corner radius and the side of its square.
const MIXED: [(&str, [f32; 4], f32, f32); 4] = [
    ("M2", [0.201, 0.4, 0.597, 0.2], 0.1, 20.0),
    ("M7", [0.156, 0.448, 0.692, 0.104], 0.052, 12.0),
    ("M10", [0.157, 0.411, 0.695, 0.179], 0.089, 14.0),
    ("M13", [0.298, 0.438, 0.404, 0.125], 0.062, 16.0),
];

/// Adwaita's theme with `marks` in place of its own and a check `side` high in a pen of `pen`, in
/// a box as large.
fn stated(marks: &str, side: f32, pen: f32) -> NtTheme {
    let patch = format!(
        "[marks]\n{marks}\n\n[[widgets.checkbox.rules]]\nstates = []\n\
         indicator.min_size = [{side:?}, {side:?}]\ncheckmark.size = {side:?}\n\
         checkmark.stroke_width = {pen:?}\n"
    );
    patched_theme(Preset::Adwaita, &patch)
}

/// The mark `line` is, as a theme file states it.
fn lines_of(points: [[f32; 2]; 3], round: bool) -> String {
    format!("{{ lines = [{points:?}], round = {round} }}")
}

/// The shapes of a check box `checked` or `mixed` under `theme`, and the square of its mark.
fn check_box(
    theme: &NtTheme,
    checked: bool,
    mixed: bool,
) -> Result<(Vec<egui::Shape>, egui::Rect), String> {
    let ctx = installed_still(theme);
    let add = |ui: &mut egui::Ui| {
        let mut value = checked;
        ui.add(CheckBox::new(&mut value, "Check").indeterminate(mixed))
    };
    let _ = response(&ctx, at(1.0), add);
    let (out, r) = response(&ctx, at(2.0), add);
    let mark = Parts::of(&r).and_then(|parts| parts.get("mark"));
    Ok((flat(&out.shapes), mark.ok_or("no mark's square")?))
}

/// The bounds of the meshes among `shapes`: a mark of lines is one.
fn meshes(shapes: &[egui::Shape]) -> Vec<egui::Rect> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            egui::Shape::Mesh(mesh) => Some(mesh.calc_bounds()),
            _ => None,
        })
        .collect()
}

/// Each platform's check mark, stated in the theme, is what the check box paints: its one mesh
/// reaches as far as the fitted points and the pen round them, in a square of the fitted side.
/// Without the theme's mark egui's own two lines are drawn, and no mesh.
#[test]
fn a_check_box_paints_each_platforms_check_mark() -> TestResult {
    for (row, points, round, side, pen) in CHECKS {
        let theme = stated(&format!("check = {}", lines_of(points, round)), side, pen);
        let (shapes, mark) = check_box(&theme, true, false)?;
        assert_eq!(mark.size(), egui::Vec2::splat(side), "{row}");
        let drawn = meshes(&shapes);
        let [drawn] = drawn.as_slice() else {
            return Err(format!("{row}: {} meshes, not one mark", drawn.len()).into());
        };
        let place = |[x, y]: [f32; 2]| mark.min + egui::vec2(x * side, y * side);
        // half the pen, and the half pixel of the soft edge
        let reach = 0.5 * pen + 0.5;
        let want = egui::Rect::from_points(&points.map(place)).expand(reach);
        let off = [
            drawn.left() - want.left(),
            drawn.right() - want.right(),
            drawn.top() - want.top(),
            drawn.bottom() - want.bottom(),
        ];
        assert!(off.iter().all(|off| off.abs() < 0.1), "{row}: {off:?}");
    }
    let silent = NtTheme::preset(Preset::Material3);
    assert_eq!(light(&silent).marks.check, None, "the case");
    let (shapes, _) = check_box(&silent, true, false)?;
    assert!(meshes(&shapes).is_empty(), "the silent theme's is egui's");
    Ok(())
}

/// Each platform's half-checked mark is one box at its fitted place in the square of its side.
/// Without the theme's mark egui's own dash is drawn.
#[test]
fn a_check_box_paints_each_platforms_mixed_mark() -> TestResult {
    for (row, [left, top, width, height], radius, side) in MIXED {
        let mixed = format!(
            "mixed = {{ boxes = [[{left:?}, {top:?}, {width:?}, {height:?}]], \
             corner_radius = {radius:?} }}"
        );
        let (shapes, mark) = check_box(&stated(&mixed, side, 2.0), false, true)?;
        let want = egui::Rect::from_min_size(
            mark.min + egui::vec2(left * side, top * side),
            egui::vec2(width * side, height * side),
        );
        let found = shapes.iter().any(|shape| {
            matches!(shape, egui::Shape::Rect(r)
                if (r.rect.min - want.min).length() < 1e-3
                    && (r.rect.max - want.max).length() < 1e-3
                    && r.corner_radius != egui::CornerRadius::ZERO)
        });
        assert!(found, "{row}: no box at {want:?}: {shapes:?}");
    }
    Ok(())
}

/// Each line mark at four pixels a point: whole at its points, reaching past its two ends, and
/// there round where the platform's is round and square where it is square (M8). With the ends
/// the other way the corner past each end would be covered, or bare.
#[test]
fn each_platforms_line_ends_as_it_was_fitted() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::Adwaita));
    ctx.set_pixels_per_point(4.0);
    let _ = pass(&ctx, at(1.0), |_| {});
    for (row, points, round, side, pen) in CHECKS.into_iter().chain(ARROWS) {
        let square = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::Vec2::splat(side));
        let mark = MarkShape::Lines {
            lines: [std::sync::Arc::from(points)].into(),
            round,
        };
        let stroke = egui::Stroke::new(pen, egui::Color32::BLACK);
        let shape = marks::shape(&ctx, square, &mark, 0.0, stroke).ok_or("a known mark")?;
        let clipped = egui::epaint::ClippedShape {
            clip_rect: egui::Rect::EVERYTHING,
            shape,
            transform_after_tessellation: egui::emath::TSTransform::IDENTITY,
        };
        let picture = Picture::of(&ctx, vec![clipped]);
        let covered = |at: egui::Pos2| picture.at(egui::Color32::WHITE, at).r() < 128;
        let [first, corner, last] =
            points.map(|[x, y]| square.min + egui::vec2(x * side, y * side));
        for at in [first, corner, last] {
            assert!(covered(at), "{row}: {at:?}");
        }
        for end in [first, last] {
            let out = (end - corner).normalized();
            assert!(covered(end + 0.3 * pen * out), "{row}: past {end:?}");
            assert!(!covered(end + 0.8 * pen * out), "{row}: far past {end:?}");
            for side in [-1.0, 1.0] {
                let past = end + 0.42 * pen * (out + side * out.rot90());
                assert_eq!(covered(past), !round, "{row}: the corner past {end:?}");
            }
        }
    }
    Ok(())
}
