//! The rows of dates under the calendar of a date field's popup (`calendar.popup_date_actions`;
//! `docs/todo_v0.8.3_correct-values-facts/kde-more.md` K859, K978).

use jiff::civil::Date;

use native_theme_egui::NativeThemeUiExt as _;
use native_theme_egui::egui;
use native_theme_egui::native_theme::ResolvedTheme;

use super::grid::{WEEK, days_on, months_on};
use super::{DatePickerButton, MONTHS};
use crate::menu;

/// The rows, a year, a month, a week and a day on, today, and as far back.
pub(super) const ROWS: usize = 9;

/// The date of each row, top to bottom, counted from `today`; `None` where jiff holds no such
/// date.
fn dates(today: Date) -> [Option<Date>; ROWS] {
    let year = MONTHS as i64;
    [
        months_on(today, year),
        months_on(today, 1),
        days_on(today, WEEK),
        days_on(today, 1),
        Some(today),
        days_on(today, -1),
        days_on(today, -WEEK),
        months_on(today, -1),
        months_on(today, year.saturating_neg()),
    ]
}

/// The rows under the calendar laid in `ui`, as wide as it, `gaps` a menu's own between its
/// rows, where the theme `r` states them: a menu's separator and a menu's rows, without those
/// of a date that cannot be chosen; the date of the one chosen. Where the window leaves the
/// rows no room under the calendar, `edges` the popup's own padding and line above and below
/// it, they scroll in what is left, in one row's height at least.
pub(super) fn show(
    ui: &mut egui::Ui,
    r: Option<&ResolvedTheme>,
    picker: &DatePickerButton<'_>,
    today: Option<Date>,
    (gaps, edges): (egui::Vec2, f32),
) -> Option<Date> {
    if r?.calendar.popup_date_actions != Some(true) {
        return None;
    }
    let dates = dates(today?);
    let top = ui.min_rect().top();
    let window = ui.ctx().content_rect().height() - edges;
    let size = egui::vec2(ui.min_rect().width(), 0.0);
    let layout = egui::Layout::top_down_justified(egui::Align::Min);
    let rows = ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.spacing_mut().item_spacing = gaps;
        let _ = menu::separator(ui);
        let key = ui.scope_id().with("date actions");
        // the rows' height and the highest one's, in the pass before
        let kept = ui.ctx().data(|d| d.get_temp::<(f32, f32)>(key));
        let left = window - (ui.cursor().top() - top);
        let fits = kept.is_some_and(|(natural, _)| natural <= left + egui::emath::GUI_ROUNDING);
        let rows = |ui: &mut egui::Ui| {
            let (mut taken, mut highest) = (None, 0.0_f32);
            for (name, date) in picker.labels.date_actions.iter().zip(dates) {
                let Some(date) = date.filter(|date| (picker.choosable)(*date)) else {
                    continue;
                };
                let row = ui.add(menu::Item::new(name.as_str()));
                highest = highest.max(row.rect.height());
                if !fits && row.gained_focus() {
                    row.scroll_to_me(None);
                }
                if row.clicked() {
                    taken = Some(date);
                }
            }
            (taken, highest)
        };
        let (natural, (taken, highest)) = if fits {
            let rows = ui.scope(rows);
            (rows.response.rect.height(), rows.inner)
        } else {
            let left = match kept {
                Some((_, highest)) => left.max(highest),
                None => left.max(0.0),
            };
            let area = egui::ScrollArea::vertical()
                .id_salt("date actions")
                .auto_shrink([false, true])
                .max_height(left)
                // egui sizes a new popup in a room of its own, which the area would keep to
                .min_scrolled_height(left);
            let rows = ui.native_scroll(area, false, rows);
            (rows.content_size.y, rows.inner)
        };
        if kept != Some((natural, highest)) {
            ui.ctx()
                .data_mut(|d| d.insert_temp(key, (natural, highest)));
            ui.ctx().request_repaint();
        }
        taken
    });
    rows.inner
}
