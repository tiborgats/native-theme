//! The pointer's rules of KDE's item views that the table and the side bar share, read under
//! real input (probe Q6, `kde-measure/batch/q6-rows.md`).

use native_theme_egui::egui;
use native_theme_egui::native_theme::UiTimings;

/// How far, in points, a second press may lie from the first and still make a double click
/// (KQ-6.6: `QStyle`'s `mouseDoubleClickDistance` 5; 4 and 5 px to the right a double click,
/// 6 px and more none).
const DOUBLE_CLICK_DISTANCE: f32 = 5.0;

/// How long, in seconds, the wait a press on a row starts lasts: the theme's
/// [`UiTimings::row_reveal_wait_ms`], the double-click interval and 100 ms (KQ-6.4); none where
/// the theme states no interval.
pub(crate) fn reveal_wait(timings: &UiTimings) -> Option<f64> {
    timings
        .row_reveal_wait_ms()
        .map(|ms| std::time::Duration::from_millis(ms.into()).as_secs_f64())
}

/// When the wait a press at `press` starts ends, `wait` seconds long ([`reveal_wait`]).
pub(crate) fn reveal_at(press: f64, wait: f64) -> f64 {
    press + wait
}

/// Where the last left press of this pass went down: egui forgets a press's origin at its
/// release, so a press released in the same pass (a tap, a click on a slow frame) is found
/// among the pass's events.
pub(crate) fn left_press_at(input: &egui::InputState) -> Option<egui::Pos2> {
    input.events.iter().rev().find_map(|event| match event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            ..
        } => Some(*pos),
        _ => None,
    })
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
