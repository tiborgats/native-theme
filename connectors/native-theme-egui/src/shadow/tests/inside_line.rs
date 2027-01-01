//! The box a part's inner layers lie in.

use native_theme::{Color, Paint, Stroke, StrokeAlign, StrokeSide};

use super::*;

/// A part with a line `width` wide under it alone.
fn underlined(width: f32) -> PartStyle {
    let none = StrokeSide::default();
    let line = StrokeSide {
        width,
        paint: Paint::solid(Color::new(0.0, 1.0, 0.0, 1.0)),
    };
    let align = StrokeAlign::Inside;
    let mut part = PartStyle::default();
    part.stroke = Stroke::sides(none.clone(), none.clone(), line, none, align);
    part.stated |= PartStated::STROKE;
    part
}

/// An inner layer one pixel up with no blur lies in the row above the part's line, one pixel high
/// (MAC-57.31). Counted from the part's outline it lies under the line, in the line's own row.
#[test]
fn an_inner_layers_offset_counts_from_inside_the_line() {
    let layer = ShadowLayer {
        offset_y: -1.0,
        color: Color::new(0.0, 0.0, 0.0, 1.0),
        inset: true,
        ..ShadowLayer::default()
    };
    let rect = egui::Rect::from_min_max(egui::pos2(10.0, 20.0), egui::pos2(50.0, 48.0));
    let square = ([0.0; 4], CornerCurve::Circular);
    let rows = |width: f32| -> Vec<i32> {
        let (rect, corners) = inside_line(rect, square, &underlined(width));
        let mut canvas = Canvas::new(0, 0, 60, 60);
        if let egui::Shape::Mesh(mesh) =
            shadow_shape_on(rect, corners, &[layer], true, under_all(1.0))
        {
            canvas.draw(&mesh, 1.0);
        }
        (0..60)
            .filter(|&y| canvas.at(30, y).is_some_and(|(rgb, _)| rgb == [0.0; 3]))
            .collect()
    };
    assert_eq!(rows(1.0), [46]);
    assert_eq!(rows(2.0), [45]);
    assert_eq!(rows(0.0), [47], "no line");
}

/// Every side is in by its own line, whatever it is painted in, and each corner's radius is less by
/// the wider of the two; a pill stays one.
#[test]
fn a_box_inside_its_line_has_smaller_corners() {
    let rect = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(40.0, 30.0));
    let corners = ([6.0, 6.0, 1.0, f32::INFINITY], CornerCurve::Circular);
    let (inside, (radii, _)) = inside_line(rect, corners, &underlined(2.0));
    assert_eq!(inside, rect.with_max_y(28.0));
    assert_eq!(radii, [6.0, 6.0, 0.0, f32::INFINITY]);
    let mut part = PartStyle::default();
    part.stroke = Stroke::Uniform {
        width: 3.0,
        color: Color::new(0.0, 0.0, 0.0, 1.0),
        align: StrokeAlign::Outside,
    };
    assert_eq!(inside_line(rect, corners, &part).0, rect, "not stated");
    part.stated |= PartStated::STROKE;
    let (inside, (radii, _)) = inside_line(rect, corners, &part);
    assert_eq!(inside, rect.shrink(3.0));
    assert_eq!(radii, [3.0, 3.0, 0.0, f32::INFINITY]);
}
