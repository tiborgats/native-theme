//! A tab's label on Qt's baseline row (`tab::label_on_row`, kde-more.md K259).

use super::*;

use native_theme_egui::native_theme::WidgetState;

use super::rows::{breeze, row_of};
use crate::tab::label_on_row;

/// The scales K259 measured at.
const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];

/// The tab's tops in the window K259 measured at, in logical pixels.
const TOPS: [f32; 5] = [0.0, 37.0, 38.0, 39.0, 40.0];

/// K259's device rows of a `QTabBar`'s first tab's baseline, "First", at each of its sizes in
/// points, by scale ([`SCALES`]) and the tab's top ([`TOPS`]): `kde-measure/tab-label-rows/`
/// (Breeze 6.8.4, Qt 6.12.1, offscreen, light; 540 readings of 540, the bar's three tabs alike).
const ROWS: [(f32, [[f32; 5]; 4]); 9] = [
    (
        7.0,
        [
            [18.0, 55.0, 56.0, 57.0, 58.0],
            [23.0, 69.0, 71.0, 72.0, 73.0],
            [28.0, 83.0, 85.0, 86.0, 88.0],
            [37.0, 111.0, 113.0, 115.0, 117.0],
        ],
    ),
    (
        8.0,
        [
            [19.0, 56.0, 57.0, 58.0, 59.0],
            [24.0, 70.0, 72.0, 73.0, 74.0],
            [29.0, 84.0, 86.0, 87.0, 89.0],
            [39.0, 113.0, 115.0, 117.0, 119.0],
        ],
    ),
    (
        9.0,
        [
            [20.0, 57.0, 58.0, 59.0, 60.0],
            [25.0, 71.0, 72.0, 73.0, 75.0],
            [29.0, 85.0, 86.0, 88.0, 89.0],
            [39.0, 113.0, 115.0, 117.0, 119.0],
        ],
    ),
    (
        10.0,
        [
            [20.0, 57.0, 58.0, 59.0, 60.0],
            [25.0, 71.0, 73.0, 74.0, 75.0],
            [30.0, 86.0, 87.0, 89.0, 90.0],
            [40.0, 114.0, 116.0, 118.0, 120.0],
        ],
    ),
    (
        10.5,
        [
            [20.0, 57.0, 58.0, 59.0, 60.0],
            [26.0, 72.0, 73.0, 74.0, 76.0],
            [31.0, 86.0, 88.0, 89.0, 91.0],
            [41.0, 115.0, 117.0, 119.0, 121.0],
        ],
    ),
    (
        11.0,
        [
            [21.0, 58.0, 59.0, 60.0, 61.0],
            [26.0, 72.0, 74.0, 75.0, 76.0],
            [31.0, 87.0, 88.0, 90.0, 91.0],
            [42.0, 116.0, 118.0, 120.0, 122.0],
        ],
    ),
    (
        12.0,
        [
            [21.0, 58.0, 59.0, 60.0, 61.0],
            [27.0, 73.0, 74.0, 75.0, 77.0],
            [32.0, 87.0, 89.0, 90.0, 92.0],
            [42.0, 116.0, 118.0, 120.0, 122.0],
        ],
    ),
    (
        13.5,
        [
            [23.0, 60.0, 61.0, 62.0, 63.0],
            [29.0, 75.0, 76.0, 77.0, 79.0],
            [34.0, 90.0, 91.0, 93.0, 94.0],
            [46.0, 120.0, 122.0, 124.0, 126.0],
        ],
    ),
    (
        14.0,
        [
            [24.0, 61.0, 62.0, 63.0, 64.0],
            [30.0, 77.0, 78.0, 79.0, 80.0],
            [37.0, 92.0, 94.0, 95.0, 97.0],
            [49.0, 123.0, 125.0, 127.0, 129.0],
        ],
    ),
];

/// A tab, egui's `Button` in the `Role::Tab` scope, laid with its top `top` down the window, its
/// label on its row by [`label_on_row`], selected or not, after three passes at `ppp`.
fn tab(theme: &NtTheme, ppp: f32, top: f32, selected: bool) -> (egui::FullOutput, egui::Response) {
    rows::settled(theme, ppp, |ui| {
        egui::Area::new(egui::Id::unique("tab"))
            .fixed_pos(egui::pos2(0.0, top))
            .show(ui.ctx(), |ui| {
                ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
                    label_on_row(ui, selected, |ui| {
                        ui.add(egui::Button::new("First").selected(selected))
                    })
                })
                .inner
            })
            .inner
    })
}

/// A tab's label has its baseline on K259's device row at 7 to 14 pt, scales 1, 1.25, 1.5 and 2,
/// with the tab's top 0, 37, 38, 39 and 40 down the window, selected or not: Qt centres the label
/// on the font's ascent and descent, floor(D × (y + H / 2 + `centre_baseline`) + ½), where egui
/// centres its text line, a device row off in some of them. egui lays an area on its own grid
/// (37 at 1.25 at 36.8125), so where the tab does not stand at the measured top, its label is on
/// the row the rule gives where it stands.
#[test]
fn a_tabs_label_stands_on_qts_row() -> TestResult {
    let mut wrong = Vec::new();
    let (mut moved, mut measured) = (0, 0);
    for (points, by_scale) in ROWS {
        let theme = breeze(points);
        let r = light(&theme);
        let (part, label) = (r.tab.tab(WidgetState::NONE), r.tab.label(WidgetState::NONE));
        let least = part.min_size[1].ok_or("no least height")?;
        let high = (part.padding.top + label.line_height + part.padding.bottom).max(least);
        let below = label.centre_baseline.ok_or("no baseline offset")?;
        for (ppp, rows) in SCALES.into_iter().zip(by_scale) {
            for (top, table) in TOPS.into_iter().zip(rows) {
                for selected in [false, true] {
                    let (out, tab) = tab(&theme, ppp, top, selected);
                    let (laid, tall) = (tab.rect.top(), tab.rect.height());
                    if tall != high || (laid - top).abs() * ppp >= 1.0 {
                        wrong.push(format!(
                            "{points} pt at {ppp}, top {top}: the tab at {laid}, {tall} tall, \
                             not {high}"
                        ));
                        continue;
                    }
                    let want = if laid == top {
                        measured += 1;
                        table
                    } else {
                        (ppp * (laid + 0.5 * high + below) + 0.5).floor()
                    };
                    let text = painted_text(&out, "First")?;
                    let row = row_of(&text, ppp);
                    if (row - want).abs() > 0.01 {
                        wrong.push(format!(
                            "{points} pt at {ppp}, top {top}, selected {selected}: on row {row}, \
                             not {want}"
                        ));
                    }
                    let own = tab.rect.center().y - 0.5 * text.galley.size().y;
                    moved += usize::from((text.pos.y - own).abs() * ppp > 0.51);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(moved > 0, "egui's own rows all along");
    assert!(
        measured > ROWS.len() * TOPS.len(),
        "too few of K259's tops checked: {measured}"
    );
    Ok(())
}
