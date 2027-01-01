//! The rows of dates under the calendar of a date field's popup (`calendar.popup_date_actions`;
//! `docs/todo_v0.8.3_correct-values-facts/kde-more.md` K859, K978).

use jiff::civil::Date;

use native_theme_egui::egui;
use native_theme_egui::native_theme::ResolvedTheme;

use super::DatePickerButton;
use super::grid::{days_on, months_on};
use crate::menu;

/// The rows, a year, a month, a week and a day on, today, and as far back.
pub(super) const ROWS: usize = 9;

/// The date of each row, top to bottom, counted from `today`; `None` where jiff holds no such
/// date.
fn dates(today: Date) -> [Option<Date>; ROWS] {
    [
        months_on(today, 12),
        months_on(today, 1),
        days_on(today, 7),
        days_on(today, 1),
        Some(today),
        days_on(today, -1),
        days_on(today, -7),
        months_on(today, -1),
        months_on(today, -12),
    ]
}

/// The rows under the calendar laid in `ui`, as wide as it, `gaps` a menu's own between its
/// rows, where the theme `r` states them: a menu's separator and a menu's rows, without those
/// of a date that cannot be chosen; the date of the one chosen.
pub(super) fn show(
    ui: &mut egui::Ui,
    r: Option<&ResolvedTheme>,
    picker: &DatePickerButton<'_>,
    today: Option<Date>,
    gaps: egui::Vec2,
) -> Option<Date> {
    if r?.calendar.popup_date_actions != Some(true) {
        return None;
    }
    let dates = dates(today?);
    let size = egui::vec2(ui.min_rect().width(), 0.0);
    let layout = egui::Layout::top_down_justified(egui::Align::Min);
    let rows = ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.spacing_mut().item_spacing = gaps;
        let _ = menu::separator(ui);
        let mut taken = None;
        for (name, date) in picker.labels.date_actions.iter().zip(dates) {
            let Some(date) = date.filter(|date| (picker.choosable)(*date)) else {
                continue;
            };
            if ui.add(menu::Item::new(name.as_str())).clicked() {
                taken = Some(date);
            }
        }
        taken
    });
    rows.inner
}
