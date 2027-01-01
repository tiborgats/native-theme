//! The shadow trial of GNOME's, Windows' and macOS's layers.

use native_theme::{Color, ShadowLayer};

use super::{Case, assert_within_one_step, black, layer};

/// A layer of the 8-bit colour `rgba`, `down` below the part.
fn tinted(rgba: [u8; 4], blur: f32, spread: f32, down: f32) -> ShadowLayer {
    let [r, g, b, a] = rgba;
    layer(0.0, down, blur, spread, Color::from_srgb8(r, g, b, a))
}

/// The layers of `docs/todo_v0.8.3_correct-values-facts/fits.md`, S1 to S23,
/// each geometry once, at its strongest: what the fits leave of each
/// capture stands in their rows. The boxes and the corners are the trial's
/// own.
fn cases() -> Vec<Case> {
    let case = |name, [width, height]: [f32; 2], radius, layers| Case {
        name,
        width,
        height,
        radius,
        layers,
    };
    // macOS's line round a panel: a layer of no blur, 1 wide.
    let lined = |line: f32, blur, down, alpha| {
        vec![
            black(0.0, 0.0, 0.0, 1.0, line),
            black(0.0, down, blur, 0.0, alpha),
        ]
    };
    vec![
        case(
            "S1 GNOME window, active",
            [300.0, 200.0],
            12.0,
            vec![
                tinted([0, 0, 0, 0x26], 14.0, 5.0, 0.0),
                tinted([0, 0, 0, 0x1a], 5.0, 2.0, 0.0),
                tinted([0, 0, 0, 0x0d], 0.0, 1.0, 0.0),
            ],
        ),
        case(
            "S1 GNOME window, inactive",
            [300.0, 200.0],
            12.0,
            vec![
                tinted([0, 0, 0, 0x14], 10.0, 5.0, 0.0),
                tinted([0, 0, 0, 0x0d], 0.0, 1.0, 0.0),
            ],
        ),
        case(
            "S2 GNOME dialog",
            [300.0, 200.0],
            12.0,
            vec![
                tinted([0, 0, 0x06, 0x08], 14.0, 2.0, 0.0),
                tinted([0, 0, 0x06, 0x1a], 5.0, 2.0, 0.0),
                tinted([0, 0, 0, 0x0d], 0.0, 1.0, 0.0),
            ],
        ),
        case(
            "S3 GNOME menu",
            [200.0, 150.0],
            12.0,
            vec![
                tinted([0, 0, 0, 0x0d], 0.0, 1.0, 0.0),
                tinted([0, 0, 0, 0x17], 5.0, 1.0, 1.0),
                tinted([0, 0, 0, 0x0d], 14.0, 3.0, 2.0),
            ],
        ),
        case(
            "S4 GNOME card",
            [200.0, 100.0],
            12.0,
            vec![
                tinted([0, 0, 0x06, 0x08], 0.0, 1.0, 0.0),
                tinted([0, 0, 0x06, 0x12], 3.0, 1.0, 1.0),
                tinted([0, 0, 0x06, 0x08], 6.0, 2.0, 2.0),
            ],
        ),
        case(
            "S5 Windows tooltip",
            [120.0, 32.0],
            4.0,
            vec![black(0.0, 3.8, 6.0, -0.6, 0.24)],
        ),
        case(
            "S6 Windows menu",
            [200.0, 150.0],
            8.0,
            vec![black(0.0, 8.7, 12.0, -1.8, 0.27)],
        ),
        case(
            "S7 Windows flyout",
            [200.0, 150.0],
            8.0,
            vec![black(0.0, 7.8, 11.4, -1.1, 0.26)],
        ),
        case(
            "S8 Windows dialog, light",
            [300.0, 200.0],
            8.0,
            vec![
                black(0.0, 3.0, 12.0, 1.8, 0.093),
                black(0.0, 37.0, 39.0, -1.4, 0.13),
            ],
        ),
        case(
            "S8 Windows dialog, dark",
            [300.0, 200.0],
            8.0,
            vec![
                black(0.0, 2.3, 12.0, 2.0, 0.22),
                black(0.0, 36.0, 38.0, -1.4, 0.27),
            ],
        ),
        case(
            "S9, S11, S15, S17 macOS window in front, sheet",
            [300.0, 200.0],
            10.0,
            lined(0.94, 40.0, 18.0, 0.7),
        ),
        case(
            "S10, S16 macOS window not in front",
            [300.0, 200.0],
            10.0,
            lined(0.85, 24.0, 8.0, 0.45),
        ),
        case(
            "S12, S13, S18, S19 macOS menu, popover",
            [200.0, 150.0],
            6.0,
            lined(0.85, 16.0, 4.0, 0.31),
        ),
        case(
            "S14, S20 macOS tooltip",
            [120.0, 24.0],
            0.0,
            lined(0.45, 8.0, 2.0, 0.25),
        ),
        case(
            "S21 macOS 15 push button, light",
            [80.0, 20.0],
            5.0,
            vec![
                black(0.0, -0.56, 2.95, -2.44, 0.96),
                black(0.0, 2.8, 2.15, -3.16, 1.0),
            ],
        ),
        case(
            "S21 macOS 15 push button, dark",
            [80.0, 20.0],
            5.0,
            vec![
                black(0.0, -0.86, 2.54, -2.48, 1.0),
                black(0.0, 1.94, 2.08, -2.56, 1.0),
            ],
        ),
        case(
            "S22 macOS 15 check box, dark",
            [14.0, 14.0],
            3.0,
            vec![
                black(0.0, 0.05, 0.88, 0.16, 0.26),
                black(0.0, 1.04, 0.77, 0.04, 0.1),
            ],
        ),
        case(
            "S23 macOS 15 selected segment, light",
            [80.0, 20.0],
            5.0,
            vec![
                black(0.0, 0.0, 0.0, 1.0, 0.15),
                black(0.0, 1.04, 2.05, -1.46, 1.0),
            ],
        ),
    ]
}

/// The three desktops' layers, spreads of either sign and lines of no blur
/// among them, within one step of 255 of the formula, as KDE's are. gpui's
/// own shadow rounds a spread layer's corners otherwise and lies under the
/// part too.
#[test]
fn the_desktops_shadows_within_one_step_of_the_formula() {
    assert_within_one_step(cases());
}
