//! GNOME's, Windows' and macOS's layers against the formula.

use native_theme::{Color, ShadowLayer};

use super::layers_against_formula;

/// A layer of the 8-bit colour `rgba`, `down` below the part.
fn tinted(rgba: [u8; 4], blur: f32, spread: f32, down: f32) -> ShadowLayer {
    let [r, g, b, a] = rgba;
    ShadowLayer {
        offset_x: 0.0,
        offset_y: down,
        blur,
        spread,
        color: Color::from_srgb8(r, g, b, a),
        inset: false,
    }
}

/// A black layer at `alpha`.
fn black(alpha: f32, blur: f32, spread: f32, down: f32) -> ShadowLayer {
    ShadowLayer {
        color: Color::new(0.0, 0.0, 0.0, alpha),
        ..tinted([0; 4], blur, spread, down)
    }
}

/// macOS's line round a panel, a layer of no blur 1 wide, over its soft layer.
fn lined(line: f32, alpha: f32, blur: f32, down: f32) -> Vec<ShadowLayer> {
    vec![black(line, 0.0, 1.0, 0.0), black(alpha, blur, 0.0, down)]
}

/// A part's name, its box's size and corner radius, and its layers.
type Case = (&'static str, [f32; 2], f32, Vec<ShadowLayer>);

/// The layers of `docs/todo_v0.8.3_correct-values-facts/fits.md`, S1 to S23, each geometry once,
/// at its strongest. The boxes and the corners are test data's, a check box's 14 and a button's
/// 20 high, no smaller than the negative spreads leave something of.
fn cases() -> Vec<Case> {
    vec![
        (
            "S1 GNOME window, active",
            [300.0, 200.0],
            12.0,
            vec![
                tinted([0, 0, 0, 0x26], 14.0, 5.0, 0.0),
                tinted([0, 0, 0, 0x1a], 5.0, 2.0, 0.0),
                tinted([0, 0, 0, 0x0d], 0.0, 1.0, 0.0),
            ],
        ),
        (
            "S1 GNOME window, inactive",
            [300.0, 200.0],
            12.0,
            vec![
                tinted([0, 0, 0, 0x14], 10.0, 5.0, 0.0),
                tinted([0, 0, 0, 0x0d], 0.0, 1.0, 0.0),
            ],
        ),
        (
            "S2 GNOME dialog",
            [300.0, 200.0],
            12.0,
            vec![
                tinted([0, 0, 6, 0x08], 14.0, 2.0, 0.0),
                tinted([0, 0, 6, 0x1a], 5.0, 2.0, 0.0),
                tinted([0, 0, 0, 0x0d], 0.0, 1.0, 0.0),
            ],
        ),
        (
            "S3 GNOME menu",
            [200.0, 150.0],
            12.0,
            vec![
                tinted([0, 0, 0, 0x0d], 0.0, 1.0, 0.0),
                tinted([0, 0, 0, 0x17], 5.0, 1.0, 1.0),
                tinted([0, 0, 0, 0x0d], 14.0, 3.0, 2.0),
            ],
        ),
        (
            "S4 GNOME card",
            [200.0, 100.0],
            12.0,
            vec![
                tinted([0, 0, 6, 0x08], 0.0, 1.0, 0.0),
                tinted([0, 0, 6, 0x12], 3.0, 1.0, 1.0),
                tinted([0, 0, 6, 0x08], 6.0, 2.0, 2.0),
            ],
        ),
        (
            "S5 Windows tooltip",
            [120.0, 32.0],
            4.0,
            vec![black(0.24, 6.0, -0.6, 3.8)],
        ),
        (
            "S6 Windows menu",
            [200.0, 150.0],
            8.0,
            vec![black(0.27, 12.0, -1.8, 8.7)],
        ),
        (
            "S7 Windows flyout",
            [200.0, 150.0],
            8.0,
            vec![black(0.26, 11.4, -1.1, 7.8)],
        ),
        (
            "S8 Windows dialog, light",
            [300.0, 200.0],
            8.0,
            vec![black(0.093, 12.0, 1.8, 3.0), black(0.13, 39.0, -1.4, 37.0)],
        ),
        (
            "S8 Windows dialog, dark",
            [300.0, 200.0],
            8.0,
            vec![black(0.22, 12.0, 2.0, 2.3), black(0.27, 38.0, -1.4, 36.0)],
        ),
        (
            "S9, S11, S15, S17 macOS window in front, sheet",
            [300.0, 200.0],
            10.0,
            lined(0.94, 0.7, 40.0, 18.0),
        ),
        (
            "S10, S16 macOS window not in front",
            [300.0, 200.0],
            10.0,
            lined(0.85, 0.45, 24.0, 8.0),
        ),
        (
            "S12, S13, S18, S19 macOS menu, popover",
            [200.0, 150.0],
            6.0,
            lined(0.85, 0.31, 16.0, 4.0),
        ),
        (
            "S14, S20 macOS tooltip",
            [120.0, 24.0],
            0.0,
            lined(0.45, 0.25, 8.0, 2.0),
        ),
        (
            "S21 macOS 15 push button, light",
            [80.0, 20.0],
            5.0,
            vec![
                black(0.96, 2.95, -2.44, -0.56),
                black(1.0, 2.15, -3.16, 2.8),
            ],
        ),
        (
            "S21 macOS 15 push button, dark",
            [80.0, 20.0],
            5.0,
            vec![
                black(1.0, 2.54, -2.48, -0.86),
                black(1.0, 2.08, -2.56, 1.94),
            ],
        ),
        (
            "S22 macOS 15 check box, dark",
            [14.0, 14.0],
            3.0,
            vec![black(0.26, 0.88, 0.16, 0.05), black(0.1, 0.77, 0.04, 1.04)],
        ),
        (
            "S23 macOS 15 selected segment, light",
            [80.0, 20.0],
            5.0,
            vec![black(0.15, 0.0, 1.0, 0.0), black(1.0, 2.05, -1.46, 1.04)],
        ),
    ]
}

/// The most steps of 255 rounding to 8 bits puts `layers` off the formula, half a step for each
/// rounding. A pixel is covered by one triangle, which holds all the layers laid over each other:
/// its alpha is rounded (`laid_premultiplied`), and what it gives over the ground is (the
/// renderer's target, `Canvas::draw`). Its premultiplied colour is rounded too, but black's is 0,
/// which every number of bits holds, so only a tinted layer adds that third rounding.
fn rounding_steps(layers: &[ShadowLayer]) -> f64 {
    let tinted = layers
        .iter()
        .any(|l| [l.color.r, l.color.g, l.color.b].iter().any(|c| *c > 0.0));
    let roundings = if tinted { 3.0 } else { 2.0 };
    0.5 * roundings
}

/// The three desktops' layers, spreads of either sign and lines of no blur among them, are no
/// further from the formula than their roundings to 8 bits at every pixel outside their part (one
/// step of 255 for black layers, as kde-breeze's are, one and a half for GNOME's tinted ones), and
/// no pixel inside it is drawn, at 1, 1.25 and 2 pixels per point. egui's own shadow holds one
/// layer, of whole points and no negative spread.
#[test]
fn the_desktops_layers_are_within_their_roundings_of_the_formula() -> Result<(), String> {
    let mut faults = Vec::new();
    for (name, [width, height], radius, layers) in cases() {
        let rect = egui::Rect::from_min_size(egui::pos2(37.0, 41.0), egui::vec2(width, height));
        let most = rounding_steps(&layers);
        for ppp in [1.0, 1.25, 2.0] {
            let m = layers_against_formula(&layers, [radius; 4], rect, ppp)
                .map_err(|e| format!("{name}: {e}"))?;
            if m.worst > most || m.inside_drawn > 0 {
                faults.push(format!("{name} at {ppp}, {most} at most: {m:?}"));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}
