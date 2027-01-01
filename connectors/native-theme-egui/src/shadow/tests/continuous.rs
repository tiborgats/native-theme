//! A continuous corner's layers on its curve.

use native_theme::Color;

use super::*;

/// A box of continuous corners of 40 pixels, 180 by 90 pixels: its curve starts at the middle of
/// its shorter sides, and with room along the longer ones.
fn shape() -> Shape {
    Shape {
        left: 20.0,
        top: 20.0,
        right: 200.0,
        bottom: 110.0,
        radii: [40.0; 4],
        continuous: true,
    }
}

/// A black layer `spread` out of its part.
fn black(blur: f32, spread: f32) -> ShadowLayer {
    ShadowLayer {
        offset_x: 0.0,
        offset_y: 0.0,
        blur,
        spread,
        color: Color::new(0.0, 0.0, 0.0, 1.0),
        inset: false,
    }
}

/// What the layer's box covers of a pixel is its curve's share, crisp and blurred, read from the
/// corner's table and summed on its rows: the box summed on rows a 500th of a pixel apart, each
/// from the curve on the left to the right side, as the curve's place goes by the cube root of the
/// depth beside its upper end. On circular corners the pixels beside the curve's ends are off by
/// up to half a pixel's share.
#[test]
fn a_continuous_corners_field_follows_the_curve() -> Result<(), String> {
    let cast = shape();
    let [corner, ..] = cast.corners();
    let long = cast.bottom - cast.top;
    let mut faults = Vec::new();
    for (sigma, cuts) in [
        (0.0, Cuts::Direct),
        (1.0, Cuts::Direct),
        (4.0, Cuts::Direct),
        (4.0, Cuts::Tabulated),
    ] {
        let field = Field::new(cast, sigma, cuts);
        for (px, py) in [(25, 40), (20, 60), (31, 31), (60, 20), (74, 20), (48, 24)] {
            let (x, y) = (f64::from(px) + 0.5, f64::from(py) + 0.5);
            let want: f64 = (0..45000_u32)
                .map(|i| {
                    let depth = (f64::from(i) + 0.5) * long / 45000.0;
                    // the rows at the bottom corner as those at the top
                    let from = curve::across_at(40.0, corner.reaches, depth.min(long - depth));
                    let row = vertical_density(sigma, y - cast.top - depth) * long / 45000.0;
                    row * pixel_share(sigma, x, cast.left + from, cast.right - from)
                })
                .sum();
            let found = field.coverage(x, y);
            if (found - want).abs() > 0.5 / 255.0 {
                faults.push(format!(
                    "sigma {sigma}, {cuts:?}, at {px}, {py}: {found}, not {want}"
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// The line macOS lays round a panel, a layer without a blur a point wide, closes on the panel's
/// continuous corner: every pixel from the part's soft edge, its own pixels among them, to just
/// before the line's outer edge is the line's, and none inside the part is drawn. On circular
/// corners, whose layers begin up to 0.0138 of the radius farther out, two thirds of a pixel here,
/// some of the soft edge's pixels have no line under them.
#[test]
fn a_line_round_a_continuous_corner_leaves_no_gap() -> Result<(), String> {
    let (ppp, radius) = (2.0_f32, 26.0_f32);
    let rect = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(120.0, 90.0));
    let k = f64::from(ppp);
    let part = Shape {
        left: f64::from(rect.left()) * k,
        top: f64::from(rect.top()) * k,
        right: f64::from(rect.right()) * k,
        bottom: f64::from(rect.bottom()) * k,
        radii: [f64::from(radius) * k; 4],
        continuous: true,
    };
    let curves = part.curves();
    for layers in [
        vec![black(0.0, 1.0)],
        vec![black(0.0, 1.0), black(24.0, 0.0)],
    ] {
        let gaps = |curve: CornerCurve| -> Result<usize, String> {
            let corners = ([radius; 4], curve);
            let shape = shadow_shape_on(rect, corners, &layers, false, under_all(ppp));
            let egui::Shape::Mesh(mesh) = shape else {
                return Err(format!("no mesh: {shape:?}"));
            };
            let mut canvas = Canvas::new(0, 0, 300, 240);
            canvas.draw(&mesh, ppp);
            let mut gaps = 0;
            for py in 0..240 {
                for px in 0..300 {
                    let (x, y) = (f64::from(px) + 0.5, f64::from(py) + 0.5);
                    let d = part.distance_by(curves.as_ref(), x, y);
                    let (rgb, touched) = canvas.at(px, py).ok_or("outside the canvas")?;
                    let on_line = d > -0.4 && d < 1.2;
                    gaps += usize::from(on_line && rgb.iter().any(|c| *c > 1.0));
                    gaps += usize::from(d < -0.6 && touched);
                }
            }
            Ok(gaps)
        };
        assert_eq!(gaps(CornerCurve::Continuous)?, 0);
        assert!(gaps(CornerCurve::Circular)? > 0, "the curve is the circle");
    }
    Ok(())
}
