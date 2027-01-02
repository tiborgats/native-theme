//! The rows of dates under the calendar, `calendar.popup_date_actions` (kde-more.md K859, K978),
//! and the panel both stand in, `calendar.popup`.

use super::*;

/// The names of the rows and the date each chooses, 2026-12-15 being today.
const ROWS: [(&str, Date); 9] = [
    ("Next Year", date(2027, 12, 15)),
    ("Next Month", date(2027, 1, 15)),
    ("Next Week", date(2026, 12, 22)),
    ("Tomorrow", date(2026, 12, 16)),
    ("Today", TODAY),
    ("Yesterday", date(2026, 12, 14)),
    ("Last Week", date(2026, 12, 8)),
    ("Last Month", date(2026, 11, 15)),
    ("Last Year", date(2025, 12, 15)),
];

/// Without them the popup would end under the field and the weeks. K859: a separator 5 high and
/// rows 29 high, one under the other, as wide as the calendar.
#[test]
fn the_rows_of_dates_stand_under_the_calendar() -> TestResult {
    let picker = Picker::open(&breeze(), egui::Theme::Light, date(2021, 1, 6));
    let under = picker.named("Date")?;
    let rows = ROWS
        .iter()
        .map(|(name, _)| picker.named(name))
        .collect::<Result<Vec<_>, _>>()?;
    assert!(rows[0].top() > under.bottom());
    for pair in rows.windows(2) {
        assert!((pair[1].top() - pair[0].bottom()).abs() < 0.05, "{rows:?}");
    }
    let (day, _) = picker.day(date(2021, 1, 6))?;
    for row in &rows {
        assert!((row.height() - 29.0).abs() < 0.05, "{row:?}");
        assert!(row.width() >= COLUMNS * day.width() - 0.05, "{row:?}");
    }
    Ok(())
}

/// A date counted from the day shown would be one of 2021.
#[test]
fn a_row_chooses_its_date_from_today_and_closes_the_calendar() -> TestResult {
    for (name, want) in ROWS {
        let mut picker = Picker::open(&breeze(), egui::Theme::Light, date(2021, 1, 6));
        picker.click_named(name)?;
        assert_eq!((picker.date, picker.changed), (want, true), "{name}");
        assert!(!picker.is_open(), "{name}");
    }
    Ok(())
}

/// K978: disabled, or drawn and doing nothing, it would still have its name.
#[test]
fn a_date_that_cannot_be_chosen_has_no_row() -> TestResult {
    let only: Change = |picker| picker.choosable(|day| day.year() == 2026);
    let picker = Picker::of(installed_still(&breeze()), TODAY, only);
    for (name, day) in ROWS {
        assert_eq!(picker.named(name).is_ok(), day.year() == 2026, "{name}");
    }
    assert!(picker.is_open());
    Ok(())
}

/// In a window too low for the rows they scroll under the calendar; without their scroll the
/// last ones would lie past the window's end, out of the pointer's reach, and a row Tab moves to
/// would stay there.
#[test]
fn in_a_low_window_every_row_can_be_reached() -> TestResult {
    use std::cell::Cell;
    let high = 360.0;
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, high));
    let ctx = installed_still(&breeze());
    let day = Cell::new(date(2021, 1, 6));
    let time = Cell::new(0.0);
    let pass = |events: Vec<egui::Event>| {
        time.set(time.get() + 0.25);
        let input = egui::RawInput {
            screen_rect: Some(window),
            time: Some(time.get()),
            events,
            ..idle()
        };
        let mut chosen = day.get();
        let (out, opener) = response(&ctx, input, |ui| {
            ui.add(DatePickerButton::new(&mut chosen).today(TODAY))
        });
        day.set(chosen);
        (out, opener.rect)
    };
    // the row's place as AccessKit tells it
    let row = |out: &egui::FullOutput, name: &str| {
        let update = out.platform_output.accesskit_update.as_ref()?;
        let mut nodes = update.nodes.iter();
        let (_, node) = nodes.find(|(_, node)| node.label() == Some(name))?;
        let b = node.bounds()?;
        let min = egui::pos2(b.x0 as f32, b.y0 as f32);
        let max = egui::pos2(b.x1 as f32, b.y1 as f32);
        Some(egui::Rect::from_min_max(min, max))
    };
    let click = |at: egui::Pos2| {
        let _ = pass(vec![egui::Event::PointerMoved(at)]);
        for pressed in [true, false] {
            let _ = pass(pointer(at, pressed).events);
        }
    };
    let (_, opener) = pass(vec![]);
    click(opener.center());
    for _ in 0..4 {
        let _ = pass(vec![]);
    }
    let (out, _) = pass(vec![]);
    let first = row(&out, "Next Year").ok_or("no first row")?;
    assert!(window.contains_rect(first), "the first row: {first:?}");
    let _ = pass(vec![egui::Event::PointerMoved(first.center())]);
    let _ = pass(vec![egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -1000.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    }]);
    for _ in 0..40 {
        let _ = pass(vec![]);
    }
    let (out, _) = pass(vec![]);
    let last = row(&out, "Last Year").ok_or("no last row")?;
    assert!(window.contains_rect(last), "the last row: {last:?}");
    click(last.center());
    assert_eq!(day.get(), date(2025, 12, 15));
    Ok(())
}

/// Drawn by default the rows would stand under a theme that states none.
#[test]
fn a_theme_without_the_rows_has_the_calendar_alone() {
    let without = "[widgets.calendar]\npopup_date_actions = false\n";
    for theme in [
        NtTheme::preset(Preset::Adwaita),
        patched_theme(Preset::KdeBreeze, without),
    ] {
        let picker = Picker::open(&theme, egui::Theme::Light, TODAY);
        assert!(picker.is_open());
        assert!(ROWS.iter().all(|(name, _)| picker.named(name).is_err()));
    }
}

/// The largest rectangle of `fill` round the calendar's day of today.
fn panel(
    picker: &Picker,
    fill: egui::Color32,
) -> Result<native_theme_egui::egui::epaint::RectShape, String> {
    let (cell, _) = picker.day(TODAY)?;
    rects(&picker.out)
        .into_iter()
        .filter(|shape| shape.fill == fill && shape.rect.contains_rect(cell))
        .max_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
        .ok_or_else(|| format!("no panel of {fill:?}"))
}

/// Read by its width and colour alone, a line stated as none would leave the menu's, and a
/// translucent one would show what is behind the panel, not its fill.
#[test]
fn the_calendars_panel_has_its_own_line_or_none() -> TestResult {
    let fill = egui::Color32::from_rgb(0x10, 0x20, 0x30);
    let green = egui::Color32::from_rgb(0, 0xff, 0);
    let half = egui::Color32::from_rgba_unmultiplied(0xff, 0, 0, 0x80);
    for (own, want) in [
        ("", egui::Stroke::new(2.0, green)),
        (", stroke = \"none\"", egui::Stroke::NONE),
        (
            ", stroke = { width = 3.0, color = \"#ff000080\", align = \"inside\" }",
            egui::Stroke::new(3.0, fill.blend(half)),
        ),
    ] {
        // ios-13 states no line of the calendar's own
        let theme = patched_theme(
            Preset::Ios13,
            &format!(
                "[widgets.calendar]\npopup = {{ fill = \"#102030\"{own} }}\n\n\
                 [[widgets.menu.rules]]\nstates = []\n\
                 panel.stroke = {{ width = 2.0, color = \"#00ff00\", align = \"inside\" }}\n"
            ),
        );
        let picker = Picker::open(&theme, egui::Theme::Light, TODAY);
        let line = panel(&picker, fill)?.stroke;
        assert!(
            line == want || line.is_empty() && want.is_empty(),
            "{own}: {line:?}"
        );
    }
    Ok(())
}

/// Without its reader the panel would keep the menu's fill and its room of 3 at the side.
#[test]
fn the_calendars_panel_is_its_own_where_stated() -> TestResult {
    let fill = egui::Color32::from_rgb(0x10, 0x20, 0x30);
    let stated = |sides: f32| -> Result<f32, String> {
        let theme = patched_theme(
            Preset::KdeBreeze,
            &format!(
                "[widgets.calendar]\npopup = {{ fill = \"#102030\", padding = {{ top = 3.0, \
                 right = {sides:?}, bottom = 3.0, left = {sides:?} }} }}\n"
            ),
        );
        let picker = Picker::open(&theme, egui::Theme::Light, TODAY);
        Ok(picker.day(date(2026, 12, 14))?.0.left() - panel(&picker, fill)?.rect.left())
    };
    let (narrow, wide) = (stated(3.0)?, stated(13.0)?);
    assert!((wide - narrow - 10.0).abs() < 0.05, "{narrow} {wide}");
    Ok(())
}
