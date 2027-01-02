//! The weekdays' names (`calendar.weekday_label`) and the line over a day that cannot be chosen
//! (`calendar.refused_day_strike`).

use super::*;

const CHOSEN: Date = date(2026, 12, 10);
const REFUSED: Date = date(2026, 12, 18);

const NAMES: &str = "[[widgets.calendar.rules]]\nday_label.color = \"#00ff00\"\n\
    day_label.size_px = 15.0\n\
    [widgets.calendar.weekday_label]\ncolor = \"#ff0000\"\n";

const STRIKE: &str = "[widgets.calendar]\n\
    refused_day_strike = { color = \"#ff00ff\", width = 2.0, side_em = 1.0 }\n\
    [[widgets.calendar.rules]]\nday.min_size = [36.0, 30.0]\n";

/// The names are red, as `calendar.weekday_label` states them, and as large as the days' number,
/// whose size they do not state; the numbers stay green. Without the code the names are in the
/// list's label.
#[test]
fn the_weekdays_names_are_the_days_text_but_for_what_they_state() -> TestResult {
    let theme = patched_theme(Preset::Adwaita, NAMES);
    let picker = Picker::open(&theme, egui::Theme::Light, CHOSEN);
    let style = |text: &egui::epaint::TextShape| {
        let format = &text.galley.job.sections[0].format;
        (format.color, format.font_id.size)
    };
    let texts: Vec<_> = flat(&picker.out.shapes)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) => Some(style(&text)),
            _ => None,
        })
        .filter(|(color, _)| *color == egui::Color32::RED)
        .collect();
    assert_eq!(texts, vec![(egui::Color32::RED, 15.0); 7]);
    let number = style(&picker.text_in(picker.day(REFUSED)?.0)?);
    assert_eq!(number, (egui::Color32::GREEN, 15.0));
    Ok(())
}

/// Over the one day that cannot be chosen goes one line from the top left to the bottom right, in
/// the theme's colour and width, its ends where `DayStrike::line` has them in the day's box. A
/// theme that states none draws none.
#[test]
fn a_refused_day_is_struck_through() -> TestResult {
    let refusing: Change = |picker| picker.choosable(|day| day != REFUSED);
    let strokes = |toml: &str| -> Result<(Picker, Vec<[egui::Pos2; 2]>), String> {
        let theme = patched_theme(Preset::Adwaita, toml);
        let picker = Picker::of(installed_still(&theme), CHOSEN, refusing);
        let magenta = egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 0, 255));
        let lines = flat(&picker.out.shapes)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::LineSegment { points, stroke } if stroke == magenta => Some(points),
                _ => None,
            })
            .collect();
        Ok((picker, lines))
    };
    let (picker, lines) = strokes(STRIKE)?;
    let [[near, far]] = lines[..] else {
        return Err(format!("one line: {lines:?}").into());
    };
    let cell = picker.day(REFUSED)?.0;
    let font = (picker.text_in(cell)?.galley.job.sections[0].format.font_id).size;
    let theme = patched_theme(Preset::Adwaita, STRIKE);
    let strike = (resolved(&theme, egui::Theme::Light)
        .calendar
        .refused_day_strike)
        .ok_or("no line stated")?;
    let wanted = strike.line([36.0, 30.0], font);
    let corner = cell.center() - egui::vec2(18.0, 15.0);
    for (got, want) in [near, far].into_iter().zip(wanted) {
        let want = corner + egui::Vec2::from(want);
        // a cell's middle can lie between two pixels
        assert!((got - want).length() <= 1.0, "{got:?} for {want:?}");
    }
    assert!(strokes("")?.1.is_empty());
    Ok(())
}

/// Over today the line is in the colour the theme states for today's number in its state, over any
/// other day in its own (windows.md E147). Without the code both are in its own, which on
/// Windows' filled today is not the number's.
#[test]
fn the_line_over_today_is_in_its_numbers_colour() -> TestResult {
    let toml = format!(
        "{STRIKE}[[widgets.calendar.rules]]\nvariant = \"today\"\nstates = [\"disabled\"]\n\
         day_label.color = \"#00ff00\"\n"
    );
    let theme = patched_theme(Preset::Adwaita, &toml);
    let stated = (resolved(&theme, egui::Theme::Light).calendar)
        .day_label(CalendarQuery::new(WidgetState::DISABLED).variant(CalendarDay::Today));
    assert_eq!(
        crate::reads::text_color_of(&stated),
        Some(egui::Color32::GREEN)
    );
    let refusing: Change = |picker| picker.choosable(|day| day != TODAY && day != REFUSED);
    let picker = Picker::of(installed_still(&theme), CHOSEN, refusing);
    let lines: Vec<_> = flat(&picker.out.shapes)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, stroke } if stroke.width == 2.0 => {
                Some((points[0].lerp(points[1], 0.5), stroke.color))
            }
            _ => None,
        })
        .collect();
    let over = |date: Date| -> Result<egui::Color32, String> {
        let cell = picker.day(date)?.0;
        let on = lines.iter().find(|(middle, _)| cell.contains(*middle));
        on.map(|(_, color)| *color)
            .ok_or(format!("no line over {date}: {lines:?}"))
    };
    assert_eq!(over(TODAY)?, egui::Color32::GREEN);
    assert_eq!(over(REFUSED)?, egui::Color32::from_rgb(255, 0, 255));
    Ok(())
}
