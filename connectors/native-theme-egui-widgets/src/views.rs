//! The pointer's rules of KDE's item views that the table and the side bar share, read under
//! real input (probe Q6, `kde-measure/batch/q6-rows.md`).

use native_theme_egui::egui;

/// How long after the double-click interval the wait a press on a row starts ends: Qt's coarse
/// timer of the interval and 100 ms, started at the press (KQ-6.4: 333 to 371 ms at 250, 475
/// to 527 at 400, 950 to 1052 at 900).
const REVEAL_AFTER_INTERVAL: f64 = 0.1;

/// How far, in points, a second press may lie from the first and still make a double click
/// (KQ-6.6: `QStyle`'s `mouseDoubleClickDistance` 5; 4 and 5 px to the right a double click,
/// 6 px and more none).
const DOUBLE_CLICK_DISTANCE: f32 = 5.0;

/// When the wait a press at `press` starts ends, the double-click interval `interval` seconds
/// long: interval + 100 ms after the press (KQ-6.4).
pub(crate) fn reveal_at(press: f64, interval: f64) -> f64 {
    press + interval + REVEAL_AFTER_INTERVAL
}

/// A left press of a double click's first: the row it went down on, when and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Press {
    pub(crate) row: usize,
    pub(crate) time: f64,
    pub(crate) at: egui::Pos2,
}

impl Press {
    /// Whether a left press on `row` at `time` and `at` is the second of a double click after
    /// this one: on the same row (KQ-6.3: on a row beside it, however near, none), less than
    /// `interval` seconds after it (KQ-6.1: exactly the interval none, the release playing no
    /// part) and within [`DOUBLE_CLICK_DISTANCE`] of it (KQ-6.6; only moves across measured,
    /// the distance taken as a straight line).
    pub(crate) fn second(&self, row: usize, time: f64, at: egui::Pos2, interval: f64) -> bool {
        row == self.row
            && time - self.time < interval
            && at.distance(self.at) <= DOUBLE_CLICK_DISTANCE
    }
}
