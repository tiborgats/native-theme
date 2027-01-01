//! The shadows of GNOME, Windows and macOS as their rows of
//! `docs/todo_v0.8.3_correct-values-facts/fits.md` state them (S1 to S23):
//! several layers, negative spreads, lines without blur and blurs below a
//! pixel.

use super::*;

/// The fitted layers of one row, each `(blur, spread, down, alpha)`, black.
type Row = (&'static str, f64, &'static [(f64, f64, f64, f64)]);

/// `hex`, an alpha of 255 steps.
const fn of_255(hex: u8) -> f64 {
    hex as f64 / 255.0
}

/// Every row of fits.md that states a shadow, in its light values where the
/// dark ones differ in alpha alone. The corners are the radii C4, C6 and C7
/// fit where they fit one, else the test's own.
const ROWS: [Row; 24] = [
    (
        "S1 GNOME window",
        15.0,
        &[
            (14.0, 5.0, 0.0, of_255(0x26)),
            (5.0, 2.0, 0.0, of_255(0x1a)),
            (0.0, 1.0, 0.0, of_255(0x0d)),
        ],
    ),
    (
        "S1 GNOME window, inactive",
        15.0,
        &[
            (10.0, 5.0, 0.0, of_255(0x14)),
            (0.0, 1.0, 0.0, of_255(0x0d)),
        ],
    ),
    (
        "S3 GNOME menu",
        15.0,
        &[
            (0.0, 1.0, 0.0, of_255(0x0d)),
            (5.0, 1.0, 1.0, of_255(0x17)),
            (14.0, 3.0, 2.0, of_255(0x0d)),
        ],
    ),
    ("S5 Windows tooltip", 4.0, &[(6.0, -0.6, 3.8, 0.13)]),
    ("S6 Windows menu", 8.0, &[(12.0, -1.8, 8.7, 0.14)]),
    ("S7 Windows flyout", 8.0, &[(11.4, -1.1, 7.8, 0.14)]),
    (
        "S8 Windows dialog, light",
        8.0,
        &[(12.0, 1.8, 3.0, 0.093), (39.0, -1.4, 37.0, 0.13)],
    ),
    (
        "S8 Windows dialog, dark",
        8.0,
        &[(12.0, 2.0, 2.3, 0.22), (38.0, -1.4, 36.0, 0.27)],
    ),
    (
        "S9 macOS 15 window",
        10.0,
        &[(0.0, 1.0, 0.0, 0.13), (40.0, 0.0, 18.0, 0.4)],
    ),
    (
        "S10 macOS 15 window behind",
        10.0,
        &[(0.0, 1.0, 0.0, 0.12), (24.0, 0.0, 8.0, 0.25)],
    ),
    (
        "S11 macOS 15 sheet",
        10.0,
        &[(0.0, 1.0, 0.0, 0.13), (40.0, 0.0, 18.0, 0.26)],
    ),
    (
        "S12 macOS 15 menu",
        6.0,
        &[(0.0, 1.0, 0.0, 0.12), (16.0, 0.0, 4.0, 0.25)],
    ),
    (
        "S13 macOS 15 popover, dark",
        10.0,
        &[(0.0, 1.0, 0.0, 0.85), (16.0, 0.0, 4.0, 0.3)],
    ),
    (
        "S14 macOS 15 tooltip",
        0.0,
        &[(0.0, 1.0, 0.0, 0.08), (8.0, 0.0, 2.0, 0.2)],
    ),
    (
        "S15 macOS 26 window",
        16.0,
        &[(0.0, 1.0, 0.0, 0.15), (40.0, 0.0, 18.0, 0.4)],
    ),
    (
        "S16 macOS 26 window behind",
        16.0,
        &[(0.0, 1.0, 0.0, 0.14), (24.0, 0.0, 8.0, 0.25)],
    ),
    (
        "S17 macOS 26 sheet",
        26.0,
        &[(0.0, 1.0, 0.0, 0.15), (40.0, 0.0, 18.0, 0.26)],
    ),
    (
        "S18 macOS 26 menu",
        12.0,
        &[(0.0, 1.0, 0.0, 0.14), (16.0, 0.0, 4.0, 0.25)],
    ),
    (
        "S19 macOS 26 popover",
        21.0,
        &[(0.0, 1.0, 0.0, 0.27), (16.0, 0.0, 4.0, 0.25)],
    ),
    (
        "S20 macOS 26 tooltip",
        0.0,
        &[(0.0, 1.0, 0.0, 0.18), (8.0, 0.0, 2.0, 0.2)],
    ),
    (
        "S21 macOS 15 push button, light",
        5.0,
        &[(2.95, -2.44, -0.56, 0.96), (2.15, -3.16, 2.8, 1.0)],
    ),
    (
        "S21 macOS 15 push button, dark",
        5.0,
        &[(2.54, -2.48, -0.86, 1.0), (2.08, -2.56, 1.94, 1.0)],
    ),
    (
        "S22 macOS 15 check box, dark",
        3.5,
        &[(0.88, 0.16, 0.05, 0.26), (0.77, 0.04, 1.04, 0.1)],
    ),
    (
        "S23 macOS 15 segment, light",
        5.0,
        &[(0.0, 1.0, 0.0, 0.15), (2.05, -1.46, 1.04, 1.0)],
    ),
];

/// [`ROWS`] and GNOME's two whose colour is not black (S2, S4: #000006),
/// on a box of the test's own size.
pub(crate) fn platform_cases() -> Vec<Case> {
    let case = |name: &str, radius, layers| Case {
        name: name.to_owned(),
        width: 90.0,
        height: 60.0,
        radius,
        layers,
    };
    let blue = |layer: Layer| Layer {
        color: [0.0, 0.0, of_255(0x06), layer.color[3]],
        ..layer
    };
    let mut cases: Vec<Case> = ROWS
        .iter()
        .map(|(name, radius, layers)| {
            let layers = (layers.iter())
                .map(|(blur, spread, down, alpha)| black(0.0, *down, *blur, *spread, *alpha))
                .collect();
            case(name, *radius, layers)
        })
        .collect();
    cases.push(case(
        "S2 GNOME dialog",
        15.0,
        vec![
            blue(black(0.0, 0.0, 14.0, 2.0, of_255(0x08))),
            blue(black(0.0, 0.0, 5.0, 2.0, of_255(0x1a))),
            black(0.0, 0.0, 0.0, 1.0, of_255(0x0d)),
        ],
    ));
    cases.push(case(
        "S4 GNOME card",
        12.0,
        vec![
            blue(black(0.0, 0.0, 0.0, 1.0, of_255(0x08))),
            blue(black(0.0, 1.0, 3.0, 1.0, of_255(0x12))),
            blue(black(0.0, 2.0, 6.0, 2.0, of_255(0x08))),
        ],
    ));
    cases
}

/// The cells of every row equal the reference's at 1, 1.25, 1.5 and 2, a
/// box between the pixels among them. A layer left out, a negative spread
/// taken as none or a blur below a pixel rounded away would miss it.
#[test]
fn the_platforms_shadows_equal_the_reference() {
    let mut found = Found::default();
    for case in &platform_cases() {
        let at = margin(case);
        let size = (case.width, case.height);
        for scale in [1.0, 1.25, 1.5, 2.0] {
            compare(case, (at, at), size, scale, &mut found);
        }
        compare(case, (at + 0.3, at + 0.7), size, 1.0, &mut found);
    }
    assert!(found.compared > 0);
    assert!(found.misses.is_empty(), "{:#?}", found.misses);
}
