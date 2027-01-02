//! The inner layers of a table's header (`list.header`'s shadows).

use super::*;

/// The row above the line under the titles is in the colour of the header's inner layer one pixel
/// up, across the whole header: macOS 27's line of two rows under Increase Contrast (MAC-57.31,
/// MAC-58.52). Without the code the header has its line alone; counted from the header's outline
/// the layer lies in the line's own row.
#[test]
fn an_inner_layer_of_the_header_is_a_second_row_above_its_line() -> TestResult {
    let magenta = egui::Color32::from_rgb(255, 0, 255);
    let theme = patched_theme(
        Preset::Adwaita,
        "[[widgets.list.rules]]\nstates = []\n\
         header.stroke = { top = { width = 0.0, paint = \"none\" }, \
         right = { width = 0.0, paint = \"none\" }, \
         bottom = { width = 1.0, paint = \"#00ff00\" }, \
         left = { width = 0.0, paint = \"none\" } }\n\
         header.shadows = [{ offset_y = -1.0, color = \"#ff00ff\", inset = true }]\n",
    );
    let (out, drawn) = drawn_at(&installed_still(&theme), idle(), false, None);
    let shapes = flat(&out.shapes);
    let line = shapes
        .iter()
        .find_map(|shape| match shape {
            egui::Shape::LineSegment { points, stroke } if stroke.color == egui::Color32::GREEN => {
                Some(points[0].y - 0.5 * stroke.width)
            }
            _ => None,
        })
        .ok_or("no line under the titles")?;
    let mut shade = egui::Rect::NOTHING;
    for shape in &shapes {
        if let egui::Shape::Mesh(mesh) = shape {
            for vertex in mesh.vertices.iter().filter(|v| v.color == magenta) {
                shade.extend_with(vertex.pos);
            }
        }
    }
    // either can be laid on whole pixels
    assert!(
        (shade.bottom() - line).abs() <= 0.5,
        "{shade:?} over {line}"
    );
    assert!((shade.height() - 1.0).abs() <= 0.01, "{shade:?}");
    for title in &drawn.titles {
        let middle = title.rect.center().x;
        assert!(shade.x_range().contains(middle), "{shade:?} at {middle}");
    }
    Ok(())
}
