//! The theme's own days, `calendar.day` and `calendar.day_label`.

use super::*;

/// The chosen day, not today (2026-12-15), and one of another month.
const CHOSEN: Date = date(2026, 12, 10);
const PLAIN: Date = date(2026, 12, 16);
const OTHER: Date = date(2026, 11, 30);

const LOOK: &str = "[[widgets.calendar.rules]]\nday.min_size = [36.0, 30.0]\n\
    [[widgets.calendar.rules]]\nvariant = \"today\"\nday.fill = \"#ff0000\"\n\
    day_label.color = \"#ffff00\"\n\
    day.stroke = { top = { width = 0.0, paint = \"none\" }, \
    right = { width = 0.0, paint = \"none\" }, bottom = { width = 2.0, paint = \"#00ff00\" }, \
    left = { width = 0.0, paint = \"none\" }, align = \"inside\" }\n\
    [[widgets.calendar.rules]]\nvariant = \"other_month\"\nday_label.color = \"#00ffff\"\n\
    [[widgets.calendar.rules]]\nstates = [\"selected\"]\nday.fill = \"#0000ff\"\n\
    [[widgets.calendar.rules]]\nstates = [\"hover\"]\nday.fill = \"#ff00ff\"\n\
    [[widgets.calendar.rules]]\nstates = [\"disabled\"]\nday_label.color = \"#800000\"\n";

/// Today's box is red, 36 x 30 in the middle of its cell, with a green line 2 high along its
/// bottom and its number yellow; the chosen day's blue and as large; the day under the pointer's
/// magenta; another month's number is cyan, a refused day's dark red. Without its reader today
/// has no box and the chosen day's fills its cell.
#[test]
fn a_day_has_the_box_and_number_the_theme_states() -> TestResult {
    const REFUSED: Date = date(2026, 12, 18);
    let refusing: Change = |picker| picker.choosable(|day| day != REFUSED);
    let theme = patched_theme(Preset::Adwaita, LOOK);
    let mut picker = Picker::of(installed_still(&theme), CHOSEN, refusing);
    let over = picker.day(PLAIN)?.0;
    picker.frame(moved(over.center()), refusing);
    picker.frame(moved(over.center()), refusing);
    let boxes = |day: Date| -> Result<Vec<([f32; 4], egui::Color32)>, String> {
        let cell = picker.day(day)?.0;
        let from = |rect: egui::Rect| {
            let at = rect.center() - cell.center();
            [at.x, at.y, rect.width(), rect.height()].map(|v| (v * 2.0).round() / 2.0)
        };
        let lit = picker.lit_in(cell);
        Ok(lit.into_iter().map(|(at, fill)| (from(at), fill)).collect())
    };
    let whole = [0.0, 0.0, 36.0, 30.0];
    let near = |got: &[f32; 4], want: [f32; 4]| {
        // a cell's middle can lie between two pixels
        got.iter().zip(want).all(|(a, b)| (a - b).abs() <= 1.0)
    };
    let today = boxes(TODAY)?;
    let [(red, fill), (line, green)] = today[..] else {
        return Err(format!("today: {today:?}").into());
    };
    assert!(
        near(&red, whole) && near(&line, [0.0, 14.0, 36.0, 2.0]),
        "{today:?}"
    );
    assert_eq!((fill, green), (egui::Color32::RED, egui::Color32::GREEN));
    for (day, color) in [
        (CHOSEN, egui::Color32::BLUE),
        (PLAIN, egui::Color32::from_rgb(255, 0, 255)),
    ] {
        let lit = boxes(day)?;
        let [(place, fill)] = lit[..] else {
            return Err(format!("{day}: {lit:?}").into());
        };
        assert!(near(&place, whole), "{day}: {lit:?}");
        assert_eq!(fill, color, "{day}");
    }
    for (day, color) in [
        (TODAY, [255, 255, 0]),
        (OTHER, [0, 255, 255]),
        (REFUSED, [0x80, 0, 0]),
    ] {
        let [r, g, b] = color;
        let number = colour(&picker.text_in(picker.day(day)?.0)?);
        assert_eq!(number, egui::Color32::from_rgb(r, g, b), "{day}");
    }
    Ok(())
}

/// A day's size is its least: under 2 x 2 with a padding of 3 the chosen day's box is its number
/// and 6 more each way. Without the code it is 2 x 2, or the whole cell.
#[test]
fn a_day_is_no_smaller_than_its_number() -> TestResult {
    const LEAST: &str = "[widgets.calendar]\ncell_min_height = 60.0\n\
        [[widgets.calendar.rules]]\nday.min_size = [2.0, 2.0]\n\
        day.padding = { top = 3.0, right = 3.0, bottom = 3.0, left = 3.0 }\n\
        [[widgets.calendar.rules]]\nstates = [\"selected\"]\nday.fill = \"#0000ff\"\n";
    let theme = patched_theme(Preset::Adwaita, LEAST);
    let picker = Picker::open(&theme, egui::Theme::Light, CHOSEN);
    let cell = picker.day(CHOSEN)?.0;
    let number = picker.text_in(cell)?.galley.size();
    let lit = picker.lit_in(cell);
    let [(place, _)] = lit[..] else {
        return Err(format!("{lit:?}").into());
    };
    let more = place.size() - number;
    assert!((more - egui::vec2(6.0, 6.0)).length() <= 1.5, "{more:?}");
    Ok(())
}

/// Under `table_placement` today's and another month's numbers keep that placement's colours
/// (kde-breeze), the month's other days the stated one.
#[test]
fn a_date_tables_own_colours_stay() -> TestResult {
    let patch = "[[widgets.calendar.rules]]\nday_label.color = \"#00ffff\"\n";
    let stated = egui::Color32::from_rgb(0, 255, 255);
    let theme = patched_theme(Preset::KdeBreeze, patch);
    let picker = Picker::open(&theme, egui::Theme::Light, CHOSEN);
    for (day, own) in [(PLAIN, true), (TODAY, false), (OTHER, false)] {
        let number = colour(&picker.text_in(picker.day(day)?.0)?);
        assert_eq!(number == stated, own, "{day}: {number:?}");
    }
    Ok(())
}
