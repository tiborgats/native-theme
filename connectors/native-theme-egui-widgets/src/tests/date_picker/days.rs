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

/// A cell is no smaller than its day's box: a number of 30 in a line of 36 with 9 round it makes
/// the rows and the columns that much larger. Without the code each cell is as large as the list's
/// label needs, and the boxes of two days overlap.
#[test]
fn a_cell_grows_with_its_day() -> TestResult {
    const LARGE: &str = "[widgets.calendar]\ncell_min_height = 10.0\n\
        [[widgets.calendar.rules]]\nday.min_size = [2.0, 2.0]\n\
        day.padding = { top = 9.0, right = 9.0, bottom = 9.0, left = 9.0 }\n\
        day_label.size_px = 30.0\nday_label.line_height = 36.0\n\
        [[widgets.calendar.rules]]\nstates = [\"selected\"]\nday.fill = \"#0000ff\"\n";
    let theme = patched_theme(Preset::Adwaita, LARGE);
    let picker = Picker::open(&theme, egui::Theme::Light, CHOSEN);
    let cell = picker.day(CHOSEN)?.0;
    let number = picker.text_in(cell)?.galley.size();
    let lit = picker.lit_in(cell.expand(60.0));
    let lit = lit
        .into_iter()
        .find(|(_, fill)| *fill == egui::Color32::BLUE);
    let (place, _) = lit.ok_or("no box")?;
    let more = place.size() - number;
    assert!((more - egui::vec2(18.0, 18.0)).length() <= 1.5, "{more:?}");
    assert!((place.height() - 54.0).abs() <= 1.0, "{place:?}");
    // the box's edges on whole pixels
    assert!(
        cell.expand(1.0).contains_rect(place),
        "{place:?} in {cell:?}"
    );
    Ok(())
}

/// A day that cannot be chosen, for which the theme states no colour of its own, has the days'
/// colour dimmed by `colors.disabled_opacity`; the chosen day is not dimmed where it cannot be
/// chosen. Without the code the refused day looks like any other. kde-breeze without its fill of
/// the refused days, over which their text is as it would be.
#[test]
fn a_refused_days_number_is_dimmed() -> TestResult {
    const REFUSED: Date = date(2026, 12, 18);
    let refusing: Change = |picker| picker.choosable(|day| day != REFUSED && day != CHOSEN);
    let patch = "[colors]\ndisabled_opacity = 0.5\n\
        [[widgets.calendar.rules]]\nday_label.color = \"#ff0000\"\n";
    let theme = patched_theme(Preset::KdeBreeze, patch)
        .with_transform(|r| r.calendar.refused_day_fill = None);
    let picker = Picker::of(installed_still(&theme), CHOSEN, refusing);
    let red = egui::Color32::RED;
    for (day, color) in [
        (PLAIN, red),
        (REFUSED, red.gamma_multiply(0.5)),
        (CHOSEN, red),
    ] {
        let number = colour(&picker.text_in(picker.day(day)?.0)?);
        assert_eq!(number, color, "{day}");
    }
    Ok(())
}

/// A day's line lies as far inside its box as the theme states: 1 wide with its middle 1.5 in, a
/// pixel of the fill before it. Without the code the line is the box's edge.
#[test]
fn a_days_line_lies_where_the_theme_states_it() -> TestResult {
    use super::super::pixels::Picture;

    const LINED: &str = "[widgets.calendar]\ncell_min_height = 50.0\n\
        [[widgets.calendar.rules]]\nday.min_size = [40.0, 40.0]\nday.corners.radius = 0.0\n\
        [[widgets.calendar.rules]]\nstates = [\"selected\"]\nday.fill = \"#ff0000\"\n\
        day.stroke = { width = 1.0, color = \"#00ff00\", align = \"inside\" }\n\
        day.stroke_inset = 1.5\n";
    let theme = patched_theme(Preset::Adwaita, LINED);
    let mut picker = Picker::open(&theme, egui::Theme::Light, CHOSEN);
    let cell = picker.day(CHOSEN)?.0;
    let out = std::mem::take(&mut picker.out);
    let picture = Picture::of(&picker.ctx, out.shapes);
    // the pixels of a row through the box, from the cell's leading edge on
    let y = cell.center().y.floor() + 10.5;
    let row: Vec<_> = (0_u8..20)
        .map(|n| cell.left().floor() + 0.5 + f32::from(n))
        .map(|x| picture.at(egui::Color32::WHITE, egui::pos2(x, y)))
        // a pixel at an edge can be a step or two off
        .filter_map(|color| match [color.r(), color.g(), color.b()] {
            [200..=255, ..=55, ..=55] => Some("fill"),
            [..=55, 200..=255, ..=55] => Some("line"),
            _ => None,
        })
        .take(4)
        .collect();
    assert_eq!(row, ["fill", "line", "fill", "fill"]);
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
