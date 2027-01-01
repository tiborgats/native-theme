//! E19: the date picker (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K133, K187).

use super::*;

use jiff::civil::{Date, date};

use native_theme_egui::native_theme::{CalendarDay, CalendarQuery, Direction, WidgetState};
use native_theme_egui::to_color32;

use crate::date_picker::{
    DatePickerButton, Ink, Layer, names_below_one, names_last_from_one, row_height, weeks_of,
};
use crate::reads;

mod actions;
mod at_once;
mod days;
mod names_and_strike;

/// A week's days, the calendar's columns.
const COLUMNS: f32 = 7.0;

const SCHEMES: [egui::Theme; 2] = [egui::Theme::Light, egui::Theme::Dark];

/// A picker driven pass by pass, today 2026-12-15, a Tuesday.
struct Picker {
    ctx: egui::Context,
    date: Date,
    out: egui::FullOutput,
    opener: egui::Rect,
    changed: bool,
}

type Change = fn(DatePickerButton<'_>) -> DatePickerButton<'_>;

const TODAY: Date = date(2026, 12, 15);

impl Picker {
    fn of(ctx: egui::Context, date: Date, change: Change) -> Self {
        let mut picker = Self {
            ctx,
            date,
            out: egui::FullOutput::default(),
            opener: egui::Rect::NOTHING,
            changed: false,
        };
        picker.frame(idle(), change);
        let opener = picker.opener.center();
        picker.click(opener, change);
        picker.rest(change);
        picker
    }

    fn open(theme: &NtTheme, scheme: egui::Theme, date: Date) -> Self {
        let ctx = installed_still(theme);
        ctx.set_theme(scheme);
        Self::of(ctx, date, |picker| picker)
    }

    fn frame(&mut self, input: egui::RawInput, change: Change) {
        let Self { ctx, date, .. } = self;
        let (out, response) = response(ctx, input, |ui| {
            ui.add(change(DatePickerButton::new(date).today(TODAY)))
        });
        self.out = out;
        self.opener = response.rect;
        self.changed |= response.changed();
    }

    fn rest(&mut self, change: Change) {
        for _ in 0..3 {
            self.frame(idle(), change);
        }
    }

    fn click(&mut self, at: egui::Pos2, change: Change) {
        self.frame(moved(at), change);
        self.frame(pointer(at, true), change);
        self.frame(pointer(at, false), change);
    }

    fn press(&mut self, key: egui::Key) {
        self.frame(pressed(key), |picker| picker);
        self.rest(|picker| picker);
    }

    fn click_named(&mut self, name: &str) -> TestResult {
        let at = self.named(name)?.center();
        self.click(at, |picker| picker);
        self.rest(|picker| picker);
        Ok(())
    }

    fn type_text(&mut self, text: &str) {
        let events = vec![egui::Event::Text(text.to_owned())];
        let typed = egui::RawInput { events, ..idle() };
        self.frame(typed, |picker| picker);
    }

    /// The nodes of this pass below the opener, each with its place.
    fn nodes(&self) -> Vec<(egui::accesskit::Node, egui::Rect)> {
        let update = self.out.platform_output.accesskit_update.as_ref().unwrap();
        let below = self.opener.bottom();
        let place = |node: &egui::accesskit::Node| {
            let b = node.bounds()?;
            let min = egui::pos2(b.x0 as f32, b.y0 as f32);
            Some(egui::Rect::from_min_max(
                min,
                egui::pos2(b.x1 as f32, b.y1 as f32),
            ))
        };
        update
            .nodes
            .iter()
            .filter_map(|(_, node)| Some((node.clone(), place(node)?)))
            .filter(|(_, rect)| rect.center().y > below)
            .collect()
    }

    fn named(&self, name: &str) -> Result<egui::Rect, String> {
        let nodes = self.nodes();
        let found = nodes.iter().find(|(node, _)| node.label() == Some(name));
        found
            .map(|(_, rect)| *rect)
            .ok_or_else(|| format!("no {name:?} in {:?}", labels(&nodes)))
    }

    /// The cell of `date`, and whether it is the chosen one.
    fn day(&self, date: Date) -> Result<(egui::Rect, bool), String> {
        use egui::accesskit::{Role as AkRole, Toggled};
        let words = date.to_string();
        self.nodes()
            .iter()
            .find(|(node, _)| {
                node.role() == AkRole::Button
                    && node.label() == Some(words.as_str())
                    && node.toggled().is_some()
            })
            .map(|(node, rect)| (*rect, node.toggled() == Some(Toggled::True)))
            .ok_or_else(|| format!("no day {words}"))
    }

    fn chosen(&self) -> Option<String> {
        self.nodes()
            .iter()
            .find(|(node, _)| node.role() == egui::accesskit::Role::Grid)
            .and_then(|(node, _)| node.label().map(str::to_owned))
    }

    fn is_open(&self) -> bool {
        self.chosen().is_some()
    }

    /// The text whose centre lies in `rect`.
    fn text_in(&self, rect: egui::Rect) -> Result<egui::epaint::TextShape, String> {
        flat(&self.out.shapes)
            .into_iter()
            .find_map(|shape| match shape {
                egui::Shape::Text(text) if rect.contains(text.visual_bounding_rect().center()) => {
                    Some(text)
                }
                _ => None,
            })
            .ok_or_else(|| format!("no text in {rect:?}"))
    }

    /// The fills of the rectangles whose centre lies in `rect`.
    fn lit_in(&self, rect: egui::Rect) -> Vec<(egui::Rect, egui::Color32)> {
        flat(&self.out.shapes)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(shape)
                    if shape.fill != egui::Color32::TRANSPARENT
                        && rect.contains_rect(shape.rect) =>
                {
                    Some((shape.rect, shape.fill))
                }
                _ => None,
            })
            .collect()
    }
}

fn moved(at: egui::Pos2) -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::PointerMoved(at)],
        ..idle()
    }
}

fn labels(nodes: &[(egui::accesskit::Node, egui::Rect)]) -> Vec<String> {
    nodes
        .iter()
        .filter_map(|(node, _)| node.label().map(str::to_owned))
        .collect()
}

fn colour(text: &egui::epaint::TextShape) -> egui::Color32 {
    text.galley.job.sections[0].format.color
}

fn family(text: &egui::epaint::TextShape) -> egui::FontFamily {
    text.galley.job.sections[0].format.font_id.family.clone()
}

fn breeze() -> NtTheme {
    NtTheme::preset(Preset::KdeBreeze)
}

fn resolved(theme: &NtTheme, scheme: egui::Theme) -> Resolved {
    theme.resolve(&match scheme {
        egui::Theme::Light => ThemeContext::light(),
        egui::Theme::Dark => ThemeContext::dark(),
    })
}

#[test]
fn a_month_starting_on_sunday_and_a_february() -> TestResult {
    // February 2026 starts on a Sunday, the last column: its first row holds six days of January
    let picker = Picker::open(&breeze(), egui::Theme::Light, date(2026, 2, 10));
    let (first, _) = picker.day(date(2026, 1, 26))?;
    let (sunday, _) = picker.day(date(2026, 2, 1))?;
    assert_eq!(first.top(), sunday.top());
    assert!((sunday.left() - first.left() - 6.0 * first.width()).abs() < 0.1);
    // a leap February starting on a Tuesday, its 29 days, then March
    let picker = Picker::open(&breeze(), egui::Theme::Light, date(2028, 2, 10));
    for day in [date(2028, 1, 31), date(2028, 2, 29), date(2028, 3, 12)] {
        picker.day(day)?;
    }
    assert!(picker.day(date(2028, 3, 13)).is_err(), "42 days");
    // June 2026 starts on a Monday, the first column: a whole week of May stands above it
    let picker = Picker::open(&breeze(), egui::Theme::Light, date(2026, 6, 10));
    picker.day(date(2026, 5, 25))?;
    Ok(())
}

/// The table's week rows are `DateTablePlacement::KDateTable`'s only where the theme states the
/// placement (K926); with it taken away they are egui_extras' picker's: the weeks
/// the month spans from the week of its first day, a month on the first column starting in the
/// first row.
#[test]
fn the_tables_rows_are_kdes_only_under_its_placement() -> TestResult {
    let theme = breeze().with_transform(|r| r.calendar.table_placement = None);
    let r = light(&theme);
    assert_eq!(r.calendar.table_placement, None, "the case");
    // June 2026 starts on a Monday, the first column: no week of May above it, and its 30 days
    // end in the fifth row, on 5 July
    let june = Picker::open(&theme, egui::Theme::Light, date(2026, 6, 10));
    assert!(june.day(date(2026, 5, 31)).is_err(), "no week of May");
    let (first, _) = june.day(date(2026, 6, 1))?;
    let (last, _) = june.day(date(2026, 7, 5))?;
    assert!(june.day(date(2026, 7, 6)).is_err(), "five weeks");
    assert!(
        (last.top() - first.top() - 4.0 * first.height()).abs() < 0.1,
        "{first:?} {last:?}"
    );
    // December 2026 starts on a Tuesday: 30 November to 3 January, five weeks
    let december = Picker::open(&theme, egui::Theme::Light, date(2026, 12, 10));
    december.day(date(2026, 11, 30))?;
    december.day(date(2027, 1, 3))?;
    assert!(december.day(date(2027, 1, 4)).is_err(), "five weeks");
    // the names' and today's weights are not read here: the tests' atlas installs no face with a
    // bold of its own, so a bold and a regular label take one family
    Ok(())
}

#[test]
fn the_keys_move_the_chosen_day() -> TestResult {
    use egui::Key;
    for (key, to) in [
        (Key::ArrowUp, "2026-12-08"),
        (Key::ArrowDown, "2026-12-22"),
        (Key::ArrowLeft, "2026-12-14"),
        (Key::Minus, "2026-12-14"),
        (Key::ArrowRight, "2026-12-16"),
        (Key::Plus, "2026-12-16"),
    ] {
        let mut picker = Picker::open(&breeze(), egui::Theme::Light, TODAY);
        picker.press(key);
        assert_eq!(picker.chosen().as_deref(), Some(to), "{key:?}");
        assert_eq!(picker.date, TODAY, "{key:?}: not taken yet");
        picker.press(Key::Enter);
        assert!(!picker.is_open(), "{key:?}");
        assert_eq!(picker.date.to_string(), to);
        assert!(picker.changed);
    }
    let mut picker = Picker::open(&breeze(), egui::Theme::Light, date(2020, 2, 2));
    picker.press(Key::N);
    assert_eq!(picker.chosen().as_deref(), Some("2026-12-15"));
    picker.press(Key::Escape);
    assert!(!picker.is_open());
    assert_eq!(picker.date, date(2020, 2, 2), "left as it was");
    assert!(!picker.changed);
    Ok(())
}

/// K925: under `KDatePicker` (kde-breeze) Plus, Minus, N and the arrows act with Ctrl, Shift or
/// Alt as without;
/// under no `calendar.interaction` (adwaita) the picker is egui_extras': no key moves the day and
/// the days take no focus at the open, which the press gave the button (GN-89.25), and Escape
/// closes it.
#[test]
fn the_day_tables_keys_are_kdes_only_under_its_rule() -> TestResult {
    use egui::Key;
    let with = |key: Key, modifiers: egui::Modifiers| egui::RawInput {
        events: vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }],
        focused: true,
        ..Default::default()
    };
    let mut picker = Picker::open(&breeze(), egui::Theme::Light, TODAY);
    picker.frame(with(Key::Plus, egui::Modifiers::CTRL), |picker| picker);
    picker.rest(|picker| picker);
    assert_eq!(picker.chosen().as_deref(), Some("2026-12-16"), "Ctrl+Plus");
    picker.frame(with(Key::Minus, egui::Modifiers::SHIFT), |picker| picker);
    picker.rest(|picker| picker);
    assert_eq!(
        picker.chosen().as_deref(),
        Some("2026-12-15"),
        "Shift+Minus"
    );
    picker.frame(with(Key::ArrowRight, egui::Modifiers::CTRL), |picker| {
        picker
    });
    picker.rest(|picker| picker);
    assert_eq!(picker.chosen().as_deref(), Some("2026-12-16"), "Ctrl+Right");
    picker.frame(with(Key::ArrowUp, egui::Modifiers::ALT), |picker| picker);
    picker.rest(|picker| picker);
    assert_eq!(picker.chosen().as_deref(), Some("2026-12-09"), "Alt+Up");
    let adwaita = NtTheme::preset(Preset::Adwaita);
    let mut picker = Picker::open(&adwaita, egui::Theme::Light, TODAY);
    assert!(picker.is_open());
    let focused = picker.ctx.memory(|m| m.focused()).ok_or("no focus")?;
    let focused = picker.ctx.read_response(focused).ok_or("not laid")?.rect;
    assert!(picker.opener.contains(focused.center()), "{focused:?}");
    for key in [Key::ArrowRight, Key::Plus, Key::ArrowDown, Key::N] {
        picker.press(key);
        assert_eq!(picker.chosen().as_deref(), Some("2026-12-15"), "{key:?}");
    }
    picker.press(Key::Escape);
    assert!(!picker.is_open());
    assert_eq!(picker.date, TODAY);
    Ok(())
}

/// The node of this pass labelled `name` whose role is not `not`, its id and place, and the
/// node the focus is on.
fn node_and_focus(
    picker: &Picker,
    name: &str,
    not: egui::accesskit::Role,
) -> Result<
    (
        (egui::accesskit::NodeId, egui::Rect),
        egui::accesskit::NodeId,
    ),
    String,
> {
    let update = picker
        .out
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("no AccessKit tree")?;
    let found = update
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some(name) && node.role() != not)
        .find_map(|(id, node)| {
            let b = node.bounds()?;
            let rect = egui::Rect::from_min_max(
                egui::pos2(b.x0 as f32, b.y0 as f32),
                egui::pos2(b.x1 as f32, b.y1 as f32),
            );
            Some((*id, rect))
        })
        .ok_or_else(|| format!("no {name:?}"))?;
    Ok((found, update.focus))
}

/// K927, K945: under `KDatePicker` (kde-breeze) the month's menu opens with its left edge at the
/// button's, from right to left too, the current month's row centred down the button and
/// focused; under no `calendar.interaction` nor `menu.interaction` (ios-13) it opens at egui's
/// place below the button, no row focused, as egui_extras' picker.
#[test]
fn the_month_menu_stands_over_its_button_only_under_kdes_rule() -> TestResult {
    use egui::accesskit::Role as AkRole;
    for (theme, rtl, kde) in [
        (breeze(), false, true),
        (breeze(), true, true),
        (NtTheme::preset(Preset::Ios13), false, false),
    ] {
        let atlas = atlas_of(&theme, |c| {
            if rtl {
                c.with_direction(Direction::Rtl)
            } else {
                c
            }
        });
        let ctx = installed_atlas(&atlas);
        // January: its row first, so the menu over the button lies on the screen
        let mut picker = Picker::of(ctx, date(2027, 1, 15), |picker| picker);
        let button = picker.named("January")?;
        picker.click_named("January")?;
        let ((row_id, row), focus) = node_and_focus(&picker, "January", AkRole::Button)?;
        let at = format!("kde {kde}, rtl {rtl}: the row {row:?}, the button {button:?}");
        if kde {
            // the menu's panel: the filled box round the row, taller than a few rows
            let panel = flat(&picker.out.shapes)
                .into_iter()
                .filter_map(|shape| match shape {
                    egui::Shape::Rect(shape)
                        if shape.fill.a() > 0
                            && shape.rect.contains_rect(row)
                            && shape.rect.height() > 4.0 * row.height() =>
                    {
                        Some(shape.rect)
                    }
                    _ => None,
                })
                .min_by(|a, b| a.area().total_cmp(&b.area()))
                .ok_or_else(|| format!("{at}: no menu panel"))?;
            assert!(
                (panel.left() - button.left()).abs() <= 1.0,
                "{at}: the panel {panel:?}"
            );
            assert!((row.center().y - button.center().y).abs() <= 1.0, "{at}");
            assert_eq!(focus, row_id, "{at}: the current month focused");
        } else {
            assert!(row.top() >= button.bottom(), "{at}: below the button");
            assert_ne!(focus, row_id, "{at}: no row focused");
        }
    }
    Ok(())
}

/// The label of the node with the focus, and whether it is the day table.
fn focused(picker: &Picker) -> Result<(Option<String>, bool), String> {
    let update = picker
        .out
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("no AccessKit tree")?;
    let node = update
        .nodes
        .iter()
        .find(|(id, _)| *id == update.focus)
        .map(|(_, node)| node);
    Ok((
        node.and_then(|node| node.label().map(str::to_owned)),
        node.is_some_and(|node| node.role() == egui::accesskit::Role::Grid),
    ))
}

/// K947: under `KDatePicker` (kde-breeze) the open month menu's keys: Down and Up one row, going
/// round; Home and PageUp January, End and PageDown December; Tab one row down; Left, Right, a
/// letter, a digit and Space nothing, the menu open; Return and keypad Enter choose the active
/// month, the day kept, and close it; Escape closes it, the date as it was; after a close the
/// focus on the day table.
#[test]
fn the_open_month_menus_keys_are_kdes() -> TestResult {
    use egui::Key as K;
    let open = |date: Date| -> Result<Picker, Box<dyn std::error::Error>> {
        let mut picker = Picker::open(&breeze(), egui::Theme::Light, date);
        let name = picker.named(&month_name(date))?;
        picker.click(name.center(), |picker| picker);
        picker.rest(|picker| picker);
        Ok(picker)
    };
    let mut picker = open(date(2026, 11, 12))?;
    assert_eq!(focused(&picker)?.0.as_deref(), Some("November"));
    for (key, then) in [
        (K::ArrowDown, "December"),
        (K::ArrowDown, "January"),
        (K::ArrowUp, "December"),
        (K::Home, "January"),
        (K::End, "December"),
        (K::PageUp, "January"),
        (K::PageDown, "December"),
        (K::Tab, "January"),
        (K::ArrowLeft, "January"),
        (K::ArrowRight, "January"),
        (K::M, "January"),
        (K::Num5, "January"),
        (K::Space, "January"),
    ] {
        picker.press(key);
        assert_eq!(focused(&picker)?.0.as_deref(), Some(then), "{key:?}");
    }
    picker.type_text("5");
    picker.rest(|picker| picker);
    assert_eq!(focused(&picker)?.0.as_deref(), Some("January"), "typed");
    assert_eq!(
        picker.chosen().as_deref(),
        Some("2026-11-12"),
        "nothing yet"
    );
    picker.press(K::Enter);
    assert_eq!(
        picker.chosen().as_deref(),
        Some("2026-01-12"),
        "Return chooses, the day kept"
    );
    assert!(focused(&picker)?.1, "the day table focused after Return");
    assert!(picker.named("February").is_err(), "the menu closed");

    let mut picker = open(date(2026, 11, 12))?;
    picker.press(K::ArrowDown);
    picker.press(K::Escape);
    assert_eq!(
        picker.chosen().as_deref(),
        Some("2026-11-12"),
        "Escape chooses nothing"
    );
    assert!(picker.is_open(), "the calendar stays");
    assert!(picker.named("February").is_err(), "the menu closed");
    assert!(focused(&picker)?.1, "the day table focused after Escape");
    Ok(())
}

/// The month's name the picker shows for `date`, in English.
fn month_name(date: Date) -> String {
    const NAMES: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let at = usize::try_from(date.month().saturating_sub(1)).unwrap_or_default();
    NAMES
        .get(at)
        .map_or_else(String::new, |name| (*name).to_owned())
}

/// The arrows are the day table's under `KDatePicker` alone: with the focus on the days
/// (reached by Tab) Down keeps it there under kde-breeze, where under adwaita egui moves the
/// focus on, as it does from any widget.
#[test]
fn the_days_hold_the_arrows_only_under_kdes_rule() -> TestResult {
    use egui::accesskit::Role as AkRole;
    for (theme, kde) in [(breeze(), true), (NtTheme::preset(Preset::Adwaita), false)] {
        let mut picker = Picker::open(&theme, egui::Theme::Light, TODAY);
        let grid = |picker: &Picker| -> Result<_, String> {
            let update = picker
                .out
                .platform_output
                .accesskit_update
                .as_ref()
                .ok_or("no AccessKit tree")?;
            let id = update
                .nodes
                .iter()
                .find(|(_, node)| node.role() == AkRole::Grid)
                .map(|(id, _)| *id)
                .ok_or("no grid")?;
            Ok((id, update.focus))
        };
        let mut tabs = 0;
        while {
            let (id, focus) = grid(&picker)?;
            id != focus
        } {
            tabs += 1;
            assert!(tabs < 40, "kde {kde}: Tab never reached the days");
            picker.press(egui::Key::Tab);
        }
        picker.press(egui::Key::ArrowDown);
        let (id, focus) = grid(&picker)?;
        assert_eq!(id == focus, kde, "kde {kde}: the focus after Down");
    }
    Ok(())
}

/// From right to left the columns run from the right, and Left is still a day back.
#[test]
fn right_to_left_mirrors_the_columns_and_not_the_keys() -> TestResult {
    let atlas = atlas_of(&breeze(), |c| c.with_direction(Direction::Rtl));
    let mut picker = Picker::of(installed_atlas(&atlas), TODAY, |picker| picker);
    let (monday, _) = picker.day(date(2026, 12, 14))?;
    let (tuesday, _) = picker.day(TODAY)?;
    assert!(tuesday.right() <= monday.left() + 0.1);
    let back = picker.named("Previous month")?;
    assert!(back.left() > picker.named("Next month")?.right());
    picker.press(egui::Key::ArrowLeft);
    assert_eq!(picker.chosen().as_deref(), Some("2026-12-14"));
    Ok(())
}

/// kde-more.md K357 (probe P11, repeated by Q2, K477): at 1.25 and 1.5 every part of KDE's
/// calendar mirrors from right to left, at x' = W − x − w in logical points, the arrows
/// swapped; so do the calendar's days and arrows here, at 1 and 2 too (K327).
#[test]
fn right_to_left_every_part_mirrors_at_every_scale() -> TestResult {
    let days: Vec<Date> = (1..=31).map(|day| date(2026, 12, day)).collect();
    for ppp in [1.0_f32, 1.25, 1.5, 2.0] {
        let parts = |direction: Direction| -> Result<Vec<egui::Rect>, String> {
            let atlas = atlas_of(&breeze(), |c| c.with_direction(direction));
            let ctx = installed_atlas(&atlas);
            ctx.set_pixels_per_point(ppp);
            let picker = Picker::of(ctx, TODAY, |picker| picker);
            let mut all = vec![picker.named("Previous month")?, picker.named("Next month")?];
            for day in &days {
                all.push(picker.day(*day)?.0);
            }
            Ok(all)
        };
        let (ltr, rtl) = (parts(Direction::Ltr)?, parts(Direction::Rtl)?);
        let within = |all: &[egui::Rect]| all.iter().fold(egui::Rect::NOTHING, |a, b| a.union(*b));
        let (left, right) = (within(&ltr), within(&rtl));
        for (i, (l, r)) in ltr.iter().zip(&rtl).enumerate() {
            let mirrored = right.left() + (left.right() - l.right());
            assert!(
                (r.left() - mirrored).abs() < 0.01
                    && (r.width() - l.width()).abs() < 0.01
                    && (r.top() - right.top() - (l.top() - left.top())).abs() < 0.01,
                "{ppp}: part {i} at {r:?}, from left to right {l:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn no_value_where_the_date_does_not_exist() {
    let mut picker = Picker::open(&breeze(), egui::Theme::Light, Date::MAX);
    assert!(picker.day(Date::MAX).is_ok());
    let days = |picker: &Picker| {
        let nodes = picker.nodes();
        nodes.iter().filter(|(n, _)| n.toggled().is_some()).count()
    };
    assert!(days(&picker) < 42, "cells past the last date are empty");
    picker.press(egui::Key::ArrowRight);
    assert_eq!(picker.chosen(), Some(Date::MAX.to_string()));
    let first = Picker::open(&breeze(), egui::Theme::Light, Date::MIN);
    assert!(first.day(Date::MIN).is_ok());
}

/// Over every preset, light and dark: a day of another month and a day that cannot be chosen, where
/// the theme states no fill for such a day, stand out from the calendar's ground less than a day of
/// the month; the chosen day keeps its colour where it cannot be chosen.
#[test]
fn a_day_out_of_reach_is_dimmed() -> TestResult {
    const REFUSED: Date = date(2026, 12, 10);
    let refusing: Change = |picker| picker.choosable(|day| day != REFUSED && day != TODAY);
    let (mut wrong, mut dimmed) = (Vec::new(), 0);
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset);
        for scheme in SCHEMES {
            let case = format!("{preset:?} {scheme:?}");
            let ctx = installed_still(&theme);
            ctx.set_theme(scheme);
            let picker = Picker::of(ctx, TODAY, refusing);
            let r = resolved(&theme, scheme);
            let menu = native_theme_egui::fill_of(&r.menu.panel(WidgetState::NONE), "test")?;
            let fill = menu.or(native_theme_egui::fill_of(&r.popover.panel, "test")?);
            let window = reads::window_background(&r).ok_or("no window")?;
            let ground = window.blend(fill.ok_or("no panel fill")?);
            let shown = |day: Date| -> Result<egui::Color32, String> {
                Ok(colour(&picker.text_in(picker.day(day)?.0)?))
            };
            let apart = |color: egui::Color32| -> u32 {
                let [r, g, b, _] = ground.blend(color).to_array();
                let [x, y, z, _] = ground.to_array();
                [(r, x), (g, y), (b, z)]
                    .map(|(a, b)| u32::from(a.abs_diff(b)))
                    .iter()
                    .sum()
            };
            let day = shown(date(2026, 12, 16))?;
            let mut off = vec![("another month's", date(2026, 11, 30))];
            if r.calendar.refused_day_fill.is_none() {
                off.push(("a refused", REFUSED));
            }
            for (what, at) in off {
                dimmed += 1;
                let off = shown(at)?;
                if apart(off) >= apart(day) {
                    wrong.push(format!("{case}: {what} day {off:?}, the month's {day:?}"));
                }
            }
            // its own, `calendar.day_label`'s, where the theme states the calendar's days
            let q = CalendarQuery::new(WidgetState::SELECTED | WidgetState::DISABLED);
            let own = r.calendar.day_label(q.variant(CalendarDay::Today));
            let chosen = reads::text_color_of(&own)
                .filter(|_| r.calendar.table_placement.is_none())
                .or_else(|| reads::text_color_of(&r.list.item_label(WidgetState::SELECTED)));
            if Some(shown(TODAY)?) != chosen {
                wrong.push(format!("{case}: the chosen day {:?}", shown(TODAY)));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(dimmed > 0, "no case");
    Ok(())
}

/// Over every preset, in both directions: the controls of the calendar's two rows stand
/// `layout.widget_gap` apart, egui's own spacing where the theme states none, the rows of controls
/// at least that far from the days, and the whole date is seen in its field; under KDE's date
/// table the controls adjoin but for the gap between the upper row's groups (kde-more.md K187).
#[test]
fn the_calendars_controls_stand_a_gap_apart() -> TestResult {
    use native_theme_egui::native_theme::icons::IconSet;
    let mut wrong = Vec::new();
    for &preset in Preset::ALL {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let case = format!("{preset:?} {direction:?}");
            let theme = NtTheme::preset(preset).with_transform(|r| r.icons.set = IconSet::Material);
            let atlas = atlas_of(&theme, |c| {
                c.with_direction(direction)
                    .with_motion(native_theme_egui::native_theme::MotionPreference::Reduced)
            });
            let ctx = installed_atlas(&atlas);
            let picker = Picker::of(ctx, TODAY, |picker| picker);
            let r = light(&theme);
            let table = r.calendar.table_placement;
            let own = egui::Style::default().spacing.item_spacing;
            let gap = r.layout.widget_gap.map_or(own, egui::Vec2::splat);
            let named = |name: &str| picker.named(name);
            let upper = [
                named("Previous year")?,
                named("Previous month")?,
                named("December")?,
                named("2026")?,
                named("Next month")?,
                named("Next year")?,
            ];
            let nodes = picker.nodes();
            let week = nodes
                .iter()
                .find(|(node, _)| node.label().is_some_and(|l| l.starts_with("Select a week")))
                .map(|(_, rect)| *rect)
                .ok_or("no weeks")?;
            let field = named("Date")?;
            let between = |a: egui::Rect, b: egui::Rect| match direction {
                Direction::Rtl => a.left() - b.right(),
                _ => b.left() - a.right(),
            };
            let wants = match table {
                Some(table) => [0.0, table.group_gap(), 0.0, table.group_gap(), 0.0],
                None => [gap.x; 5],
            };
            // a tool button's own margins stand round its frame
            let margin = r.toolbar.button(WidgetState::NONE).margin;
            let margins = margin.left + margin.right;
            for ((a, b), want) in upper.iter().zip(upper.iter().skip(1)).zip(wants) {
                let room = between(*a, *b) - margins;
                if (room - want).abs() > 1.0 {
                    wrong.push(format!("{case}: the upper row's {room} apart, not {want}"));
                }
            }
            let want = if table.is_some() { 0.0 } else { gap.x };
            let room = between(field, week);
            if (room - want).abs() > 1.0 {
                wrong.push(format!("{case}: date and week {room} apart, not {want}"));
            }
            if table.is_none() {
                let days = nodes
                    .iter()
                    .find(|(node, _)| node.role() == egui::accesskit::Role::Grid)
                    .map(|(_, rect)| *rect)
                    .ok_or("no days")?;
                let foot = upper.iter().map(|r| r.bottom()).fold(0.0, f32::max);
                let rooms = [
                    days.top() - foot,
                    field.top().min(week.top()) - days.bottom(),
                ];
                if rooms.iter().any(|room| *room < gap.y - 1.0) {
                    wrong.push(format!("{case}: {rooms:?} from the days, not {}", gap.y));
                }
            }
            let text = picker.text_in(field)?;
            let clip = picker
                .out
                .shapes
                .iter()
                .find(|s| matches!(&s.shape, egui::Shape::Text(t) if t.pos == text.pos))
                .map_or(field, |s| s.clip_rect);
            let seen = text.visual_bounding_rect();
            if text.galley.text() != TODAY.to_string()
                || !clip.intersect(field).expand(0.5).contains_rect(seen)
            {
                let words = text.galley.text();
                wrong.push(format!("{case}: {words:?} at {seen:?} cut by {field:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Over every preset, where the icon set has no arrows: the steps' text is as large as the month
/// and the year beside it, but where the theme states a size of its own for the two
/// (`calendar.title`): there it is a tool button's.
#[test]
fn the_steps_are_lettered_in_the_months_size() -> TestResult {
    use native_theme_egui::native_theme::{TextStated, icons::IconSet};
    let mut wrong = Vec::new();
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset).with_transform(|r| r.icons.set = IconSet::Material);
        let picker = Picker::open(&theme, egui::Theme::Light, TODAY);
        let r = light(&theme);
        let font = |name: &str| -> Result<(egui::FontId, Option<f32>), String> {
            let text = picker.text_in(picker.named(name)?)?;
            let format = text.galley.job.sections.first().map(|s| &s.format);
            let format = format.ok_or("no text")?;
            Ok((format.font_id.clone(), format.line_height))
        };
        let month = font("December")?;
        assert_eq!(font("2026")?, month, "{preset:?}");
        let stated = r.calendar.title.stated.contains(TextStated::SIZE_PX);
        for name in ["Previous year", "Previous month", "Next month", "Next year"] {
            let step = font(name)?;
            let right = if stated {
                step.0.size == r.toolbar.button_label(WidgetState::NONE).size_px
            } else {
                step == month
            };
            if !right {
                wrong.push(format!("{preset:?}: {name} {step:?}, the month {month:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Over every preset, light and dark, the calendar's rows, where the theme states not their
/// height, are a list row's: their text in its padding, its least height at least, or where it
/// states neither that nor its upper and lower padding, egui's own (`Spacing::interact_size`);
/// and no part of the calendar touches the panel's sides: the field and the weeks stand a padding
/// stated by the theme from them, else egui's own menu margin.
#[test]
fn the_calendar_is_not_squeezed() -> TestResult {
    use native_theme_egui::padding_of;
    let own = egui::Style::default().spacing;
    let (mut wrong, mut bare, mut stated) = (Vec::new(), Vec::new(), Vec::new());
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset);
        for scheme in SCHEMES {
            let case = format!("{preset:?} {scheme:?}");
            let picker = Picker::open(&theme, scheme, TODAY);
            let r = resolved(&theme, scheme);
            let (cell, _) = picker.day(TODAY)?;
            let [top, _, bottom, _] = padding_of(&r.list.row(WidgetState::NONE));
            let least = r.list.row(WidgetState::NONE).min_size[1];
            if r.calendar.cell_min_height.is_none() {
                let padding = top.unwrap_or_default() + bottom.unwrap_or_default();
                let mut want = picker.text_in(cell)?.galley.size().y + padding;
                if let Some(least) = least {
                    stated.push(preset);
                    want = want.max(least);
                } else if top.and(bottom).is_none() {
                    bare.push(preset);
                    want = want.max(own.interact_size.y);
                }
                // and a day's box stands in it, where the theme states one (adwaita)
                let day = r.calendar.day(WidgetState::NONE).min_size[1];
                let want = want.max(day.unwrap_or_default());
                if (cell.height() - want).abs() > 0.01 {
                    wrong.push(format!("{case}: a row {}, not {want} high", cell.height()));
                }
            }
            // the calendar's own panel, where the theme states one, before a menu's
            let own_panel = &r.calendar.popup;
            let menu = r.menu.panel(WidgetState::NONE);
            let fill = native_theme_egui::fill_of(own_panel, "test")?;
            let fill = fill.or(native_theme_egui::fill_of(&menu, "test")?);
            let fill = fill.or(native_theme_egui::fill_of(&r.popover.panel, "test")?);
            let fill = fill.ok_or("no panel fill")?;
            let panel = rects(&picker.out)
                .into_iter()
                .filter(|s| s.fill == fill && s.rect.contains(cell.center()))
                .map(|s| s.rect)
                .max_by(|a, b| a.area().total_cmp(&b.area()))
                .ok_or_else(|| format!("{case}: no panel"))?;
            let [_, own_right, _, own_left] = padding_of(own_panel);
            let [_, right, _, left] = padding_of(&menu);
            let (left, right) = (own_left.or(left), own_right.or(right));
            let least = |side: Option<f32>| side.unwrap_or(f32::from(own.menu_margin.left));
            for (node, rect) in picker.nodes() {
                let within = rect.is_positive() && panel.expand(1.0).contains_rect(rect);
                if !within || rect.width() > panel.width() - 1.0 {
                    continue;
                }
                let gaps = [rect.left() - panel.left(), panel.right() - rect.right()];
                let short = gaps[0] < least(left) - 1.0 || gaps[1] < least(right) - 1.0;
                if short {
                    wrong.push(format!("{case}: {:?} {gaps:?}", node.label()));
                }
            }
        }
    }
    wrong.sort();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(bare.contains(&Preset::Material3), "the case: {bare:?}");
    // windows-11 states the calendar's own row (windows-rows.md W-27)
    assert!(stated.contains(&Preset::MacosTahoe), "the case: {stated:?}");
    Ok(())
}

#[test]
fn the_cell_does_not_grow_hovered_or_chosen() -> TestResult {
    let mut picker = Picker::open(&breeze(), egui::Theme::Light, TODAY);
    let wednesday = date(2026, 12, 16);
    let (rest, chosen) = picker.day(wednesday)?;
    assert!(!chosen);
    picker.frame(moved(rest.center()), |picker| picker);
    assert_eq!(picker.day(wednesday)?.0, rest);
    picker.press(egui::Key::ArrowRight);
    assert_eq!(picker.day(wednesday)?, (rest, true));
    Ok(())
}

#[test]
fn the_cell_follows_the_calendars_fields() -> TestResult {
    let picker = Picker::open(&breeze(), egui::Theme::Light, TODAY);
    let r = light(&breeze());
    let (cell, _) = picker.day(TODAY)?;
    assert_eq!(Some(cell.height()), r.calendar.cell_min_height);
    let (monday, _) = picker.day(date(2026, 12, 14))?;
    let (sunday, _) = picker.day(date(2026, 12, 20))?;
    assert!(
        (monday.width() - sunday.width()).abs() < 0.01,
        "equal columns"
    );
    let taller = patched_theme(
        Preset::KdeBreeze,
        "[widgets.calendar]\ncell_min_height = 40.0\ncell_extra_width = 60.0\n",
    );
    let wide = Picker::open(&taller, egui::Theme::Light, TODAY);
    let (cell, _) = wide.day(TODAY)?;
    assert_eq!(cell.height(), 40.0);
    assert!(cell.width() > 60.0, "{cell:?}");
    Ok(())
}

#[test]
fn the_names_row_is_the_windows_and_bold_over_a_line() -> TestResult {
    for scheme in SCHEMES {
        let theme = breeze();
        let picker = Picker::open(&theme, scheme, TODAY);
        let r = resolved(&theme, scheme);
        let (monday, _) = picker.day(date(2026, 11, 30))?;
        let above = monday.translate(egui::vec2(0.0, -monday.height()));
        let name = picker.text_in(above)?;
        assert_eq!(name.galley.text(), "Mo");
        let window = &r.colors.window;
        assert_eq!(Some(colour(&name)), window.foreground.map(to_color32));
        let day = picker.text_in(monday)?;
        let label = r.list.item_label(WidgetState::NONE);
        let mut bold = label.clone();
        bold.weight = 700;
        let atlas = ThemeAtlas::from_ctx(&picker.ctx).ok_or("no atlas")?;
        assert_eq!(family(&name), atlas.font_family(&bold));
        assert_eq!(family(&day), atlas.font_family(&label));
        let fills = flat(&picker.out.shapes);
        let row = |fill: Option<egui::Color32>, height: f32, bottom: f32| {
            fills.iter().any(|shape| {
                matches!(shape, egui::Shape::Rect(s)
                    if Some(s.fill) == fill
                        && (s.rect.height() - height).abs() < 0.01
                        && (s.rect.bottom() - bottom).abs() < 0.01
                        && s.rect.left() <= monday.left() + 0.1)
            })
        };
        let ground = window.background.map(to_color32);
        let view = &r.colors.view;
        assert!(row(ground, monday.height(), monday.top()), "the ground");
        let line = view.foreground.map(to_color32);
        // K242: the pen's middle on the row's last-but-one line, its lower edge a pixel's middle
        assert!(row(line, 1.0, monday.top()), "the line");
        let days = view.background.map(to_color32);
        let bottom = monday.top() + 6.0 * monday.height();
        assert!(row(days, 6.0 * monday.height(), bottom), "the days' ground");
    }
    Ok(())
}

#[test]
fn sundays_and_free_day_names_take_the_holiday_colour() -> TestResult {
    for scheme in SCHEMES {
        let theme = breeze();
        let r = resolved(&theme, scheme);
        let holiday = r.calendar.holiday.map(to_color32).ok_or("no holiday")?;
        let label = |q| native_theme_egui::text_color_of(&r.list.item_label(q));
        let sunday = date(2026, 12, 13);
        let picker = Picker::open(&theme, scheme, sunday);
        let at = |day: Date| -> Result<egui::Color32, String> {
            Ok(colour(&picker.text_in(picker.day(day)?.0)?))
        };
        assert_eq!(at(sunday)?, holiday, "the chosen Sunday");
        assert_eq!(at(date(2026, 12, 20))?, holiday);
        assert_eq!(
            Some(at(date(2027, 1, 3))?),
            label(WidgetState::DISABLED),
            "another month's Sunday"
        );
        let saturday = date(2026, 12, 19);
        assert_eq!(Some(at(saturday)?), label(WidgetState::NONE));
        assert_eq!(
            Some(at(TODAY)?),
            native_theme_egui::text_color_of(&r.link.label(WidgetState::VISITED)),
            "today"
        );
        // December's first row is 30 November to 6 December
        let (cell, _) = picker.day(date(2026, 12, 5))?;
        let name = picker.text_in(cell.translate(egui::vec2(0.0, -cell.height())))?;
        assert_eq!((name.galley.text(), colour(&name)), ("Sa", holiday));
    }
    Ok(())
}

/// The design triage's M48 (kde-more.md K326): a Sunday that is today keeps the holiday colour
/// (#800000 under kde-breeze), chosen or not; today on a Wednesday is in the visited link's
/// colour. Its bold face is today's whatever its colour (`grid.rs` lays today in `Look::today`),
/// which this test cannot tell where no bold face is loaded.
#[test]
fn a_sunday_that_is_today_keeps_the_holiday_colour() -> TestResult {
    const SUNDAY: Date = date(2026, 12, 27);
    for scheme in SCHEMES {
        let theme = breeze();
        let r = resolved(&theme, scheme);
        let holiday = r.calendar.holiday.map(to_color32).ok_or("no holiday")?;
        assert_eq!(
            holiday,
            egui::Color32::from_rgb(0x80, 0, 0),
            "{scheme:?}: K326"
        );
        for shown in [date(2026, 12, 23), SUNDAY] {
            let ctx = installed_still(&theme);
            ctx.set_theme(scheme);
            let picker = Picker::of(ctx, shown, |picker| picker.today(SUNDAY));
            let text = |day: Date| picker.text_in(picker.day(day)?.0);
            let (today, plain) = (text(SUNDAY)?, text(date(2026, 12, 20))?);
            assert_eq!(
                colour(&today),
                holiday,
                "{scheme:?}, {shown}: today's colour"
            );
            assert_eq!(colour(&plain), holiday, "{scheme:?}, {shown}: a Sunday");
        }
        // the control: today on a Wednesday in the visited link's colour
        let ctx = installed_still(&theme);
        ctx.set_theme(scheme);
        let wednesday = date(2026, 12, 23);
        let picker = Picker::of(ctx, SUNDAY, move |picker| picker.today(date(2026, 12, 23)));
        let today = picker.text_in(picker.day(wednesday)?.0)?;
        assert_eq!(
            Some(colour(&today)),
            native_theme_egui::text_color_of(&r.link.label(WidgetState::VISITED)),
            "{scheme:?}: today on a Wednesday"
        );
    }
    Ok(())
}

/// The design triage's M52 (kde-more.md K330): a click on an arrow leaves the keyboard in the
/// days: Right then steps the shown day, from right to left too as the screen shows it.
#[test]
fn a_click_on_an_arrow_leaves_the_focus_in_the_days() -> TestResult {
    let theme = breeze();
    for name in ["Next month", "Previous month", "Next year", "Previous year"] {
        let mut picker = Picker::open(&theme, egui::Theme::Light, TODAY);
        picker.click_named(name)?;
        let shown = match name {
            "Next month" => date(2027, 1, 15),
            "Previous month" => date(2026, 11, 15),
            "Next year" => date(2027, 12, 15),
            _ => date(2025, 12, 15),
        };
        assert!(picker.day(shown)?.1, "{name}: {shown} shown");
        picker.press(egui::Key::ArrowRight);
        let next = shown.tomorrow()?;
        assert!(
            picker.day(next)?.1,
            "{name}: Right steps the days to {next}"
        );
    }
    Ok(())
}

/// Under kde-breeze, which states `layout.popup_placement` `GlobalRounded`, the calendar lands
/// where KDE's Qt puts a popup on X11 (K558): below its opener, from the opener's bottom left
/// corner, `r(s × (r(W / s) + o)) − W` from the window's device place W.
#[test]
fn the_calendar_lands_where_kdes_qt_puts_a_popup_on_x11() -> TestResult {
    let mut apart = 0_u32;
    for (scale, window) in X11_WINDOWS {
        let x11 = |input| on_x11(input, (scale, window));
        let mut picker = Picker {
            ctx: installed_still(&breeze()),
            date: TODAY,
            out: egui::FullOutput::default(),
            opener: egui::Rect::NOTHING,
            changed: false,
        };
        let keep: Change = |picker| picker;
        picker.frame(x11(idle()), keep);
        let at = picker.opener.center();
        picker.frame(x11(moved(at)), keep);
        picker.frame(x11(pointer(at, true)), keep);
        picker.frame(x11(pointer(at, false)), keep);
        for _ in 0..3 {
            picker.frame(x11(idle()), keep);
        }
        assert!(picker.is_open(), "{scale} {window:?}: the calendar opened");
        let calendar = picker
            .ctx
            .memory(|m| m.areas().visible_layer_ids())
            .into_iter()
            .find(|layer| layer.order == egui::Order::Foreground)
            .ok_or("no calendar's layer")?;
        let drawn = drawn_at(&picker.ctx, calendar.id, scale).ok_or("no calendar")?;
        let o = picker.opener.left_bottom();
        let want = kde_place(scale, window, o);
        assert_eq!(drawn, want, "{scale} {window:?}: o {o:?}");
        apart += u32::from(want != egui::pos2((scale * o.x).round(), (scale * o.y).round()));
    }
    assert!(apart > 0, "KDE's place and egui's agree in every case");
    Ok(())
}

/// kde-more.md K408, K410 (the ruling on popups below 1): below scale 1 under kde-breeze, which
/// states `layout.popup_placement` `GlobalRounded`, Qt lays a popup `r(s × L)` device pixels on
/// each axis (`PopupPlacement::device_size`), `L` its natural size. The calendar, opened in a
/// window on X11 at a whole device pixel, is drawn that size at 0.5, 0.6, 0.7 and 0.75: its
/// frame, the largest lined rectangle in its area. `L` is taken apart from the code it tests:
/// the size egui lays the same calendar's area at under kde-breeze with
/// `layout.popup_placement` unstated, where egui's own frame stands.
#[test]
fn below_one_the_calendars_frame_is_qts_rounding_of_its_size() -> TestResult {
    use native_theme_egui::native_theme::{MotionPreference, PopupPlacement};
    let window = egui::pos2(77.0, 51.0);
    // kde-breeze, `layout.popup_placement` as stated or taken away, motion reduced
    let installed = |placement: bool| -> Result<egui::Context, String> {
        let [light, light_inactive, dark, dark_inactive] = [
            ThemeContext::light(),
            ThemeContext::light().with_window_active(false),
            ThemeContext::dark(),
            ThemeContext::dark().with_window_active(false),
        ]
        .map(|ctx| {
            let mut r = breeze().resolve(&ctx.with_motion(MotionPreference::Reduced));
            if !placement {
                r.layout.popup_placement = None;
            }
            r
        });
        let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(installed_atlas(&atlas))
    };
    // the calendar opened at `scale` on `date`: its area where it is drawn, and its frame
    let open = |scale: f32, date: Date, placement: bool| -> Result<_, String> {
        let x11 = |input| on_x11(input, (scale, window));
        let mut picker = Picker {
            ctx: installed(placement)?,
            date,
            out: egui::FullOutput::default(),
            opener: egui::Rect::NOTHING,
            changed: false,
        };
        let keep: Change = |picker| picker;
        picker.frame(x11(idle()), keep);
        let at = picker.opener.center();
        picker.frame(x11(moved(at)), keep);
        picker.frame(x11(pointer(at, true)), keep);
        picker.frame(x11(pointer(at, false)), keep);
        for _ in 0..3 {
            picker.frame(x11(idle()), keep);
        }
        let case = format!("{scale} {date} {placement}");
        let calendar = picker
            .ctx
            .memory(|m| m.areas().visible_layer_ids())
            .into_iter()
            .find(|layer| layer.order == egui::Order::Foreground)
            .ok_or(format!("{case}: no calendar's layer"))?;
        let area = picker
            .ctx
            .memory(|m| m.area_rect(calendar.id))
            .ok_or(format!("{case}: no calendar's area"))?;
        // where it is drawn: the layer moved onto Qt's place (K558)
        let moved = picker.ctx.layer_transform_to_global(calendar);
        let area = moved.map_or(area, |moved| moved * area);
        let frame = rects(&picker.out)
            .into_iter()
            .filter(|s| s.stroke.width > 0.0 && area.expand(1.0).contains_rect(s.rect))
            .max_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
            .ok_or(format!("{case}: no frame"))?;
        Ok((area, frame.rect))
    };
    let mut wrong = Vec::new();
    for scale in [0.5_f32, 0.6, 0.7, 0.75] {
        for date in [TODAY, date(2027, 2, 1), date(2026, 8, 31)] {
            let case = format!("{scale} {date}");
            let (natural, _) = open(scale, date, false)?;
            let (_, frame) = open(scale, date, true)?;
            let device = |a: f32, b: f32| (b * scale).round() - (a * scale).round();
            let drawn = egui::vec2(
                device(frame.left(), frame.right()),
                device(frame.top(), frame.bottom()),
            );
            let size = |v| PopupPlacement::GlobalRounded.device_size(scale, v);
            let want = size(natural.width())
                .zip(size(natural.height()))
                .map(|(x, y)| egui::vec2(x, y))
                .ok_or(format!("{case}: no device size"))?;
            if drawn != want {
                wrong.push(format!(
                    "{case}: drawn {drawn:?}, want {want:?} (L {:?}, frame {frame:?})",
                    natural.size(),
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// The names, the days and the two titles on the row of pixels Qt lays them on (K188), at
/// 9, 10 and 13.5 pt: a name's or a day's in its cell less 1 in height and width (K242).
#[test]
fn the_calendars_texts_are_on_their_rows() -> TestResult {
    for points in [9.0, 10.0, 13.5] {
        let theme = rows::breeze(points);
        let r = light(&theme);
        for ppp in [1.0, 1.25, 1.5, 2.0] {
            let ctx = installed_still(&theme);
            ctx.set_pixels_per_point(ppp);
            let chosen = date(2026, 12, 8);
            let picker = Picker::of(ctx, chosen, |picker| picker);
            let day = r.list.item_label(WidgetState::NONE);
            let title = r.calendar.title.clone();
            let monday = picker.day(date(2026, 11, 30))?.0;
            let name = monday.translate(egui::vec2(0.0, -monday.height()));
            for (cell, style, less) in [
                (name, &day, 1.0),
                (picker.day(chosen)?.0, &day, 1.0),
                (picker.day(date(2026, 12, 16))?.0, &day, 1.0),
                (picker.named("December")?, &title, 0.0),
                (picker.named("2026")?, &title, 0.0),
            ] {
                let text = picker.text_in(cell)?;
                let below = style.centre_baseline.ok_or("no baseline stated")?;
                let middle = cell.center() - egui::Vec2::splat(0.5 * less);
                let want = ((middle.y + below) * ppp + 0.5).floor();
                let row = rows::row_of(&text, ppp);
                let words = text.galley.text();
                assert!((row - want).abs() < 0.01, "{words}, {points} pt at {ppp}");
                if less > 0.0 {
                    let x = text.pos.x + 0.5 * text.galley.size().x;
                    assert!((x - middle.x).abs() < 0.04, "{words}: {x}, not {middle:?}");
                }
            }
        }
    }
    Ok(())
}

/// K242: the line under the names at each scale, its rows of pixels from the table's top: those
/// whose middle lies in (22.5 s, 23.5 s] of the names' 24.
#[test]
fn the_line_under_the_names_is_on_its_rows() -> TestResult {
    let line = light(&breeze()).colors.view.foreground.map(to_color32);
    for (ppp, above) in [(1.0, 1.0), (1.25, 2.0), (1.5, 2.0), (2.0, 3.0)] {
        let ctx = installed_still(&breeze());
        ctx.set_pixels_per_point(ppp);
        let picker = Picker::of(ctx, TODAY, |picker| picker);
        let (monday, _) = picker.day(date(2026, 11, 30))?;
        assert!((monday.height() - 24.0).abs() < 0.04, "{monday:?}");
        let found = rects(&picker.out).into_iter().find(|shape| {
            Some(shape.fill) == line
                && shape.rect.width() > 5.0 * monday.width()
                && (shape.rect.bottom() - monday.top()).abs() < 2.0
        });
        let found = found.ok_or("no line")?.rect;
        let top = (monday.top() - 24.0) * ppp;
        let (from, to) = (found.top() * ppp, found.bottom() * ppp);
        for edge in [from, to] {
            assert!((edge - edge.round()).abs() < 0.01, "{edge} at {ppp}");
        }
        let in_line = |row: f32| {
            let middle = row + 0.5 - top;
            middle > 22.5 * ppp + 0.01 && middle <= 23.5 * ppp + 0.01
        };
        for step in 0..=u8::try_from(8)? {
            let row = (monday.top() * ppp).round() - 6.0 + f32::from(step);
            let lit = row >= from - 0.01 && row + 1.0 <= to + 0.01;
            assert_eq!(lit, in_line(row), "row {row} of {from}..{to} at {ppp}");
        }
        assert!((monday.top() * ppp - from - above).abs() < 0.8, "at {ppp}");
    }
    Ok(())
}

/// The names' row of a calendar drawn by `theme`, its table, the panel round it, and the
/// names' line, ground and the view's ground under them.
struct Names {
    row: egui::Rect,
    table: egui::Rect,
    panel: egui::Rect,
    line: egui::Rect,
    ground: egui::Rect,
    under: egui::Rect,
}

impl Names {
    fn of(theme: &NtTheme, rtl: bool, ppp: f32) -> Result<Self, String> {
        use native_theme_egui::native_theme::MotionPreference;
        let r = light(theme);
        let line = r.colors.view.foreground.map(to_color32);
        let ground = r.colors.window.background.map(to_color32);
        let view = r.colors.view.background.map(to_color32);
        let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
        let atlas = atlas_of(theme, |c| {
            c.with_direction(direction)
                .with_motion(MotionPreference::Reduced)
        });
        let ctx = installed_atlas(&atlas);
        ctx.set_pixels_per_point(ppp);
        let picker = Picker::of(ctx, TODAY, |picker| picker);
        let (monday, _) = picker.day(date(2026, 11, 30))?;
        let (sunday, _) = picker.day(date(2026, 12, 6))?;
        let table = monday.union(sunday);
        let row = egui::Rect::from_min_max(
            egui::pos2(table.left(), monday.top() - 24.0),
            egui::pos2(table.right(), monday.top()),
        );
        let shapes = rects(&picker.out);
        let find = |fill: Option<egui::Color32>, name: &str| {
            shapes
                .iter()
                .find(|shape| {
                    Some(shape.fill) == fill
                        && shape.rect.width() > 5.0 * monday.width()
                        && shape.rect.top() >= row.top() - 0.01
                        && shape.rect.bottom() <= row.bottom() + 0.01
                })
                .map(|shape| shape.rect)
                .ok_or(format!("no {name} at {ppp}, {rtl}"))
        };
        // the panel: the least filled box round the names and the days
        let panel = shapes
            .iter()
            .map(|shape| shape.rect)
            .filter(|rect| rect.contains_rect(row.union(table)) && *rect != row.union(table))
            .min_by(|a, b| a.area().total_cmp(&b.area()))
            .ok_or(format!("no panel at {ppp}, {rtl}"))?;
        Ok(Self {
            row,
            table,
            panel,
            line: find(line, "line")?,
            ground: find(ground, "ground")?,
            under: find(view, "view")?,
        })
    }

    /// Where the line and the names' ground end at `ppp`, 1 or more, by KDE's rule
    /// ([`names_last_from_one`]), in logical pixels.
    fn end_from_one(&self, rtl: bool, ppp: f32) -> f32 {
        let (left, right) = (self.table.left().round(), self.table.right().round());
        let panel = self.panel.left().round();
        let last = names_last_from_one(
            f64::from(ppp),
            f64::from(right - left),
            f64::from(left - panel),
            rtl,
        );
        ((f64::from(self.panel.left() * ppp).round() + last + 1.0) / f64::from(ppp)) as f32
    }
}

/// K265 and K269's scale-1 rows against K334's rule at 1 ([`names_last_from_one`]): the
/// table's width, its left edge inside the popup, its direction and whether the ends stop one
/// device pixel short of the table's right edge.
#[test]
fn kdes_scale_one_ends_follow_the_rule() {
    let rows = [
        // K265
        (283.0, 0.0, false, false),
        (284.0, 0.0, false, true),
        (287.0, 0.0, false, false),
        (290.0, 0.0, false, false),
        (283.0, 1.0, true, false),
        (284.0, 0.0, true, false),
        (287.0, 0.0, true, false),
        (290.0, 0.0, true, false),
        // K269
        (285.0, 0.0, false, false),
        (286.0, 0.0, false, false),
        (291.0, 0.0, false, true),
        (298.0, 0.0, false, true),
        (300.0, 0.0, false, true),
        (286.0, 0.0, true, true),
        (293.0, 0.0, true, true),
        (285.0, 0.0, true, false),
        (284.0, 240.0, false, false),
        (286.0, 10.0, false, false),
        (286.0, 11.0, false, true),
        (289.0, 8.0, false, false),
        (289.0, 9.0, false, true),
    ];
    let wrong: Vec<_> = rows
        .iter()
        .filter(|&&(width, left, rtl, short)| {
            (names_last_from_one(1.0, width, left, rtl) < left + width - 1.0) != short
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// KDE's names' row as the probes read it (`date_picker/names.txt`, whose head says how).
const READINGS: &str = include_str!("date_picker/names.txt");

/// The kinds of reading in [`READINGS`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A names' row below 1.
    Below,
    /// The line's row below 0.5 alone.
    Line,
    /// The end at 1 and above.
    Above,
}

/// The readings of [`READINGS`] of `kind`, each split into its words.
fn readings(kind: Kind) -> impl Iterator<Item = (&'static str, Vec<&'static str>)> {
    READINGS
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| (line, line.split_whitespace().collect::<Vec<_>>()))
        .filter(move |(_, words)| {
            let is = if words.get(4).is_some_and(|w| w.starts_with('e')) {
                Kind::Above
            } else if words.last().is_some_and(|w| w.starts_with('n')) {
                Kind::Line
            } else {
                Kind::Below
            };
            is == kind
        })
}

/// The draft rows K424 and K425 (F2): below 0.5 the line under the names lies on the row
/// ceil(s × c) − 1, c = top + 23, in every reading at 0.4, 0.3 and 0.2 with the table at tops
/// 37 to 40, both ways, in the table 167 high the probes read, its line at the cell's 22.857.
#[test]
fn below_half_the_line_lies_on_kdes_row() {
    let mut wrong = Vec::new();
    let mut read = 0;
    for (line, words) in readings(Kind::Line) {
        let [s, dir, width, left, top, height, row] = words[..] else {
            panic!("{line}");
        };
        let want = number(&row[1..]);
        let height = number(height) / COLUMNS as f64;
        let layers = names_below_one(
            number(s),
            number(width),
            number(left),
            number(top),
            height,
            dir == "r",
        );
        let rows: Vec<f64> = layers
            .iter()
            .filter(|layer| layer.ink == Ink::Line)
            .map(|layer| layer.top)
            .collect();
        if rows.is_empty() || rows.iter().any(|&at| at != want) {
            wrong.push(format!("{line}, cells {height} high: the line on {rows:?}"));
        }
        read += 1;
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(read, 72);
}

/// The number `word` holds.
fn number(word: &str) -> f64 {
    word.parse()
        .unwrap_or_else(|_| panic!("not a number: {word:?}"))
}

/// K334: the last device column the names' ground holds at 1, 1.25, 1.5 and 2, both ways, in
/// every reading of K269's cases and P10's controls, 160 tables.
#[test]
fn from_one_up_the_names_end_on_kdes_last_column() {
    let mut wrong = Vec::new();
    let mut read = 0;
    for (line, words) in readings(Kind::Above) {
        let [s, dir, width, left, end] = words[..] else {
            panic!("{line}");
        };
        let rtl = dir == "r";
        let last = names_last_from_one(number(s), number(width), number(left), rtl);
        if last != number(&end[1..]) {
            wrong.push(format!("{line}: {last}"));
        }
        read += 1;
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(read, 160);
}

/// The shares of the view's ground, the names' ground and the line at device pixel `x`, `y`
/// after `layers`, each laid over what is under it.
fn laid(layers: &[Layer], x: f64, y: f64) -> [f64; 3] {
    let mut shares = [1.0, 0.0, 0.0];
    for layer in layers {
        if layer.left <= x && x <= layer.right && layer.top <= y && y <= layer.bottom {
            for share in &mut shares {
                *share *= 1.0 - layer.alpha;
            }
            let ink = match layer.ink {
                Ink::Ground => 1,
                Ink::Line => 2,
            };
            shares[ink] += layer.alpha;
        }
    }
    shares
}

/// `from-to`, both numbers.
fn from_to(word: &str) -> (f64, f64) {
    let (from, to) = word
        .split_once('-')
        .unwrap_or_else(|| panic!("no range: {word:?}"));
    (number(from), number(to))
}

/// Numbers parted by `/`.
fn numbers(word: &str) -> Vec<f64> {
    word.split('/').map(number).collect()
}

/// A row of a reading below 1: the row, its first and last column holding what it reads, the
/// value of the columns not listed, and the columns listed, `None` where the reading is not
/// the layers' (`?`).
struct Read {
    row: f64,
    first: f64,
    last: f64,
    value: Vec<f64>,
    listed: Vec<(f64, Option<Vec<f64>>)>,
}

impl Read {
    /// The value the reading gives column `x`, `None` where it gives none the layers can give;
    /// `outside` round the first and last column.
    fn at(&self, x: f64, outside: &[f64]) -> Option<Vec<f64>> {
        match self.listed.iter().find(|(column, _)| *column == x) {
            Some((_, value)) => value.clone(),
            None if self.first <= x && x <= self.last => Some(self.value.clone()),
            None => Some(outside.to_vec()),
        }
    }
}

/// A reading below 1 (the head of `date_picker/names.txt`).
struct Reading {
    scale: f64,
    rtl: bool,
    width: f64,
    left: f64,
    top: f64,
    height: f64,
    ground: Read,
    line: Option<Read>,
    /// The column the rows were read at, the first and last row wholly ground there, and the
    /// ground's share under the line.
    rows: Option<(f64, f64, f64, f64)>,
}

impl Reading {
    fn of(line: &str) -> Self {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [s, dir, width, left, top, height, rest @ ..] = &words[..] else {
            panic!("{line}");
        };
        let mut reads: Vec<(char, Read)> = Vec::new();
        let mut rows = None;
        for word in rest {
            if let Some((column, value)) = word.split_once('=') {
                let value = (value != "?").then(|| numbers(value));
                let (_, read) = reads.last_mut().unwrap_or_else(|| panic!("{line}"));
                read.listed.push((number(column), value));
                continue;
            }
            let (kind, head) = word.split_at(1);
            let parts: Vec<&str> = head.split(':').collect();
            if kind == "r" {
                let (column, range) = parts[0].split_once('@').unwrap();
                let (top, bottom) = from_to(range);
                rows = Some((number(column), top, bottom, number(parts[1])));
                continue;
            }
            let (first, last) = from_to(parts[1]);
            let value = parts
                .get(2)
                .map_or_else(|| vec![1.0], |value| numbers(value));
            let read = Read {
                row: number(parts[0]),
                first,
                last,
                value,
                listed: Vec::new(),
            };
            reads.push((kind.chars().next().unwrap(), read));
        }
        let mut take = |kind: char| {
            let at = reads.iter().position(|(k, _)| *k == kind)?;
            Some(reads.remove(at).1)
        };
        Self {
            scale: number(s),
            rtl: *dir == "r",
            width: number(width),
            left: number(left),
            top: number(top),
            height: number(height) / COLUMNS as f64,
            ground: take('g').unwrap_or_else(|| panic!("no ground row: {line}")),
            line: take('l'),
            rows,
        }
    }
}

/// Below scale 1 the names' row is laid as Qt lays KDE's cells ([`names_below_one`]): every
/// column of the ground row each probe read (P10, P18, P21a, P21b's check, P21d: 0.9, 0.8,
/// 0.75, 0.7, 0.6, 0.5, 0.4, 0.3 and 0.2, both ways, light and dark, tables 283 to 330 wide at
/// 0 to 11 and 240 from the panel's left, at tops 37 to 40), the ground's share over the view's
/// to 0.02, the ground and the line ending on KDE's column, the line's row, its alpha and the
/// ground under it in every column, and the rows wholly ground; the columns on a tie of Qt's
/// doubles too (K386, K422, K387, P21d), where the fill is Qt's (`native_theme::qt_aliased_rect`); but the
/// line's columns at 0.2 the head of `date_picker/names.txt` names `?`, the names' ink. The
/// rows are as high as the calendar lays them under kde-breeze in the probes' window
/// ([`row_height`], [`PROBES_WINDOW`]), which is KDE's table's seventh in every reading.
#[test]
fn below_one_the_names_row_lays_kdes_cells() -> TestResult {
    let row = breeze_row()?;
    let mut wrong = Vec::new();
    let (mut read, mut columns) = (0, 0);
    for (line, _) in readings(Kind::Below) {
        let r = Reading::of(line);
        let height = row_height(r.scale, row, PROBES_WINDOW);
        if height != r.height {
            wrong.push(format!("{line}: rows {height} high, not {}", r.height));
        }
        let layers = names_below_one(r.scale, r.width, r.left, r.top, height, r.rtl);
        let g = &r.ground;
        for x in (g.first as i64 - 2)..=(g.last as i64 + 2) {
            let x = x as f64;
            let Some(want) = g.at(x, &[0.0]) else {
                continue;
            };
            let got = laid(&layers, x, g.row)[1];
            columns += 1;
            if (got - want[0]).abs() > 0.02 {
                wrong.push(format!(
                    "{line}: ground column {x} {got:.3}, not {}",
                    want[0]
                ));
            }
        }
        if let Some(l) = &r.line {
            for x in (l.first as i64 - 2)..=(l.last as i64 + 2) {
                let x = x as f64;
                let Some(want) = l.at(x, &[0.0, 0.0]) else {
                    continue;
                };
                let [view, ground, ink] = laid(&layers, x, l.row);
                let under = ground / (view + ground).max(f64::EPSILON);
                columns += 1;
                if (ink - want[0]).abs() > 0.02
                    || (1.0 - ink > 0.05 && want[0] > 0.0 && (under - want[1]).abs() > 0.03)
                {
                    wrong.push(format!(
                        "{line}: line column {x} {ink:.3} over {under:.3}, not {want:?}"
                    ));
                }
            }
        }
        if let Some((x, top, bottom, share)) = r.rows {
            let row = |y: f64| laid(&layers, x, y);
            let whole = |y: f64| {
                let [_, ground, ink] = row(y);
                ground > 0.98 && ink == 0.0
            };
            let line_row = r.line.as_ref().map_or(bottom + 1.0, |l| l.row);
            let [view, ground, _] = row(line_row);
            let under = ground / (view + ground).max(f64::EPSILON);
            if !(whole(top) && whole(bottom) && !whole(top - 1.0))
                || line_row != bottom + 1.0
                || (under - share).abs() > 0.03
            {
                wrong.push(format!(
                    "{line}: rows at column {x}, under the line {under:.3}"
                ));
            }
        }
        read += 1;
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
    assert_eq!(read, 692, "the readings below 1");
    assert_eq!(columns, 260_326, "the columns compared");
    Ok(())
}

/// The logical height of the window the probes read KDE's table in, a picker over a button
/// (`batch_a7a12_a7.py`'s host; K488): every reading's table is [`row_height`]'s in it.
const PROBES_WINDOW: f64 = 291.0;

/// Below scale 1 KDE's table is seven rows of h + 6 and what its window gains or loses by its
/// round trip to whole device pixels ([`row_height`]): the eleven readings of the 10 pt table
/// in the probes' window (K488: 167 at 0.2, 0.3 and 0.4, 169 at 0.5 and 0.6, 168 at 0.7,
/// 0.75, 0.8, 0.9, 1, 1.25 and 1.5), the picker as a window of its own, 237 high, at the 16
/// scales read below 1, and the 8, 9, 11, 12 and 14 pt tables in the probes' windows of
/// their fonts at 0.5, 0.75, 1 and 2 (`q4-rows.md`, K484 to K488).
#[test]
fn kdes_table_takes_its_windows_rounding() {
    let table = |scale: f64, row: f32, window: f64| 7.0 * row_height(scale, row, window);
    let mut wrong = Vec::new();
    let mut check = |case: &str, scale: f64, row: f32, window: f64, want: f64| {
        let got = table(scale, row, window);
        if (got - want).abs() > 1e-9 {
            wrong.push(format!("{case} at {scale}: {got}, not {want}"));
        }
    };
    for (scale, want) in [
        (0.2, 167.0),
        (0.3, 167.0),
        (0.4, 167.0),
        (0.5, 169.0),
        (0.6, 169.0),
        (0.7, 168.0),
        (0.75, 168.0),
        (0.8, 168.0),
        (0.9, 168.0),
        (1.0, 168.0),
        (1.25, 168.0),
        (1.5, 168.0),
    ] {
        check(
            "10 pt, the probes' window",
            scale,
            24.0,
            PROBES_WINDOW,
            want,
        );
    }
    for (scale, want) in [
        (0.2, 166.0),
        (0.25, 167.0),
        (0.3, 168.0),
        (0.35, 168.0),
        (0.4, 169.0),
        (0.45, 169.0),
        (0.5, 169.0),
        (0.55, 167.0),
        (0.6, 168.0),
        (0.65, 168.0),
        (0.7, 168.0),
        (0.75, 168.0),
        (0.8, 169.0),
        (0.85, 167.0),
        (0.9, 168.0),
        (0.95, 168.0),
    ] {
        check("10 pt, the picker alone", scale, 24.0, 237.0, want);
    }
    for (points, row, window, wants) in [
        ("8 pt", 21.0, 264.0, [147.0, 147.0, 147.0, 147.0]),
        ("9 pt", 22.0, 274.0, [154.0, 155.0, 154.0, 154.0]),
        ("11 pt", 26.0, 313.0, [183.0, 182.0, 182.0, 182.0]),
        ("12 pt", 28.0, 330.0, [196.0, 197.0, 196.0, 196.0]),
        ("14 pt", 32.0, 370.0, [224.0, 225.0, 224.0, 224.0]),
    ] {
        for (scale, want) in [0.5, 0.75, 1.0, 2.0].into_iter().zip(wants) {
            check(points, scale, row, window, want);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The height of the rows the calendar lays its days in at scale 1 under kde-breeze.
fn breeze_row() -> Result<f32, String> {
    let picker = Picker::of(installed_still(&breeze()), TODAY, |picker| picker);
    let (monday, _) = picker.day(date(2026, 11, 30))?;
    Ok(monday.height())
}

/// The sixteen columns of the review of round 2 (`reviews/egui-cal-2-review.md`, item 1) that
/// Qt's fill decides by the rows' height: at the height a `KDatePicker` alone lays below 1 under
/// kde-breeze in the probes' window ([`row_height`], [`PROBES_WINDOW`]) each holds what KDE's holds in every reading of it, and at the
/// calendar's own rows of 1 none does: 0.5 W 294 at x0 0, 2, 4, 6 and 8, columns 20 to 24,
/// both ways; 0.3 W 296 at 0, column 88, the ground and the line, both ways; 0.5 right to left
/// W 286 at 0, column 142, and W 292 at 0, column 145.
#[test]
fn the_rows_height_decides_kdes_tie_columns() -> TestResult {
    let row = breeze_row()?;
    // the scale, right to left, the table's width and left edge, the line, the column
    let mut cases = Vec::new();
    for rtl in [false, true] {
        for (left, column) in [
            (0.0, 20.0),
            (2.0, 21.0),
            (4.0, 22.0),
            (6.0, 23.0),
            (8.0, 24.0),
        ] {
            cases.push((0.5, rtl, 294.0, left, false, column));
        }
        for line in [false, true] {
            cases.push((0.3, rtl, 296.0, 0.0, line, 88.0));
        }
    }
    cases.push((0.5, true, 286.0, 0.0, false, 142.0));
    cases.push((0.5, true, 292.0, 0.0, false, 145.0));
    assert_eq!(cases.len(), 16);
    let mut wrong = Vec::new();
    for (scale, rtl, width, left, line, column) in cases {
        let case = format!("{scale} {rtl} {width}@{left}, the line {line}, column {column}");
        let found: Vec<Reading> = readings(Kind::Below)
            .map(|(text, _)| Reading::of(text))
            .filter(|r| r.scale == scale && r.rtl == rtl && r.width == width && r.left == left)
            .collect();
        if found.is_empty() {
            wrong.push(format!("{case}: no reading"));
        }
        for r in found {
            let (read, outside) = if line {
                (
                    r.line.as_ref().ok_or(format!("{case}: no line"))?,
                    &[0.0, 0.0][..],
                )
            } else {
                (&r.ground, &[0.0][..])
            };
            let want = read.at(column, outside).ok_or(format!("{case}: `?`"))?;
            let share = |height: f64| {
                let layers = names_below_one(scale, width, left, r.top, height, rtl);
                laid(&layers, column, read.row)[if line { 2 } else { 1 }]
            };
            let (kdes, own) = (
                share(row_height(scale, row, PROBES_WINDOW)),
                share(f64::from(row)),
            );
            if (kdes - want[0]).abs() > 0.02 || (own - want[0]).abs() <= 0.02 {
                wrong.push(format!(
                    "{case}: {kdes:.3} at KDE's height, {own:.3} at {row}, KDE {want:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// Below scale 1 the calendar paints its names' row as the layers of [`names_below_one`] say,
/// in their order, each on its whole device pixels from the popup panel's corner, in the names'
/// ground or the line at the layer's alpha, for the table it lays out, its rows at their own
/// height, as a `KDateComboBox`'s popup lays them (K778), both ways, at scales from 0.9 to 0.3;
/// and what the layers leave of the row is the view's ground.
#[test]
fn below_one_the_calendar_paints_the_names_layers() -> TestResult {
    use native_theme_egui::native_theme::MotionPreference;
    let at_one = breeze_row()?;
    let r = light(&breeze());
    let ink = |color: Option<native_theme_egui::native_theme::Color>| {
        color.map(to_color32).ok_or("no colour")
    };
    let (ground, line, view) = (
        ink(r.colors.window.background)?,
        ink(r.colors.view.foreground)?,
        ink(r.colors.view.background)?,
    );
    let mut wrong = Vec::new();
    for rtl in [false, true] {
        for ppp in [0.9_f32, 0.8, 0.75, 0.7, 0.6, 0.5, 0.4, 0.3] {
            let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
            let atlas = atlas_of(&breeze(), |c| {
                c.with_direction(direction)
                    .with_motion(MotionPreference::Reduced)
            });
            let ctx = installed_atlas(&atlas);
            ctx.set_pixels_per_point(ppp);
            let picker = Picker::of(ctx, TODAY, |picker| picker);
            let (monday, _) = picker.day(date(2026, 11, 30))?;
            let (sunday, _) = picker.day(date(2026, 12, 6))?;
            let table = monday.union(sunday);
            let row = egui::Rect::from_min_max(
                egui::pos2(table.left(), monday.top() - monday.height()),
                egui::pos2(table.right(), monday.top()),
            );
            let shapes = rects(&picker.out);
            // the popup's panel as egui lays it: its area (a popup's frame has no outer margin),
            // where the drawn box of a frame whose line the plugin lays apart lies on the device
            // grid as epaint rounds it
            let panel = picker
                .ctx
                .memory(|m| {
                    m.layer_ids()
                        .filter_map(|layer| m.area_rect(layer.id))
                        .filter(|rect| rect.contains_rect(row.union(table)))
                        .min_by(|a, b| a.area().total_cmp(&b.area()))
                })
                .ok_or(format!("no panel at {ppp}, {rtl}"))?;
            let scale: f64 = ppp.to_string().parse()?;
            let height = f64::from(at_one);
            if (f64::from(monday.height()) - height).abs() > 1e-4 {
                wrong.push(format!(
                    "{rtl} at {ppp}: rows {monday:?}, not {height} high"
                ));
            }
            let layers = names_below_one(
                scale,
                f64::from(row.right().round() - row.left().round()),
                f64::from(row.left().round() - panel.left().round()),
                f64::from(row.top().round() - panel.top().round()),
                height,
                rtl,
            );
            let origin = (
                (f64::from(panel.left()) * scale).round(),
                (f64::from(panel.top()) * scale).round(),
            );
            let want: Vec<(egui::Rect, egui::Color32)> = layers
                .iter()
                .map(|layer| {
                    let at = |x: f64, y: f64| egui::pos2((x / scale) as f32, (y / scale) as f32);
                    let place = egui::Rect::from_min_max(
                        at(origin.0 + layer.left, origin.1 + layer.top),
                        at(origin.0 + layer.right + 1.0, origin.1 + layer.bottom + 1.0),
                    );
                    let color = match layer.ink {
                        Ink::Ground => ground,
                        Ink::Line => line,
                    };
                    (place, color.gamma_multiply(layer.alpha as f32))
                })
                .collect();
            let near = row.expand(2.0 / ppp);
            let painted: Vec<(egui::Rect, egui::Color32)> = shapes
                .iter()
                .filter(|shape| {
                    near.contains_rect(shape.rect)
                        && want.iter().any(|(_, color)| *color == shape.fill)
                })
                .map(|shape| (shape.rect, shape.fill))
                .collect();
            let case = format!("{rtl} at {ppp}");
            let same = painted.len() == want.len()
                && painted.iter().zip(&want).all(|((a, c), (b, d))| {
                    c == d && (a.min - b.min).length() < 1e-3 && (a.max - b.max).length() < 1e-3
                });
            if !same {
                wrong.push(format!("{case}: painted {painted:?}, not {want:?}"));
            }
            let at_row = |rect: egui::Rect| {
                (rect.min - row.min).length() < 1e-3 && (rect.max - row.max).length() < 1e-3
            };
            if !shapes
                .iter()
                .any(|shape| shape.fill == view && at_row(shape.rect))
            {
                wrong.push(format!("{case}: no view's ground under the row {row:?}"));
            }
            let last = want
                .iter()
                .map(|(place, _)| place.right())
                .fold(f32::MIN, f32::max);
            if !(last <= row.right() + 1.0 / ppp && last > row.right() - 2.0 / ppp) {
                wrong.push(format!(
                    "{case}: the row ends at {last}, the table at {}",
                    row.right()
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// Qt's raster engine's blend of a channel `p` of the pen over `d` at the coverage `c` of 255:
/// m(p, c) + m(d, 255 − m(255, c)), m(a, b) = (t + t div 256 + 128) div 256 with t = a × b (the
/// clean room's description of Qt's aliased rectangle, §5).
fn qt_blend(p: u8, d: u8, c: u8) -> u8 {
    let m = |a: u8, b: u8| {
        let t = u32::from(a) * u32::from(b);
        u8::try_from((t + t / 256 + 128) / 256).unwrap_or(u8::MAX)
    };
    m(p, c) + m(d, u8::MAX - m(u8::MAX, c))
}

/// egui's blend of `color` at `alpha` (`Color32::gamma_multiply`, premultiplied) over the opaque
/// `under`, source over, each channel rounded.
fn egui_blend(color: egui::Color32, alpha: f64, under: [u8; 3]) -> [u8; 3] {
    let source = color.gamma_multiply(alpha as f32).to_array();
    let keep = f64::from(u8::MAX - source[3]) / f64::from(u8::MAX);
    [0, 1, 2].map(|i| (f64::from(source[i]) + f64::from(under[i]) * keep).round() as u8)
}

/// Below scale 1 the pen round each names' cell and the line under them are laid at the
/// coverage Qt blends them at, c / 255 with c = trunc(255 × trunc(256 s) / 256) (the pen's
/// `QtPen::coverage`), so that egui's blend gives Qt's channels: the pen over the view's and
/// over the names' ground, and the line over each, at 0.9 to 0.2, light and dark. Breeze
/// light's pen over the view at 0.5 is (247, 248, 248); at alpha s it was (247, 247, 248).
#[test]
fn below_one_the_pen_and_line_blend_as_qts() -> TestResult {
    let rgb = |color: egui::Color32| {
        let [r, g, b, _] = color.to_array();
        [r, g, b]
    };
    let mut wrong = Vec::new();
    for scheme in SCHEMES {
        let r = resolved(&breeze(), scheme);
        let ink = |color: Option<native_theme_egui::native_theme::Color>| {
            color.map(to_color32).ok_or("no colour")
        };
        let (ground, line, view) = (
            ink(r.colors.window.background)?,
            ink(r.colors.view.foreground)?,
            ink(r.colors.view.background)?,
        );
        for scale in [0.9, 0.8, 0.75, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2] {
            let layers = names_below_one(scale, 294.0, 0.0, 37.0, 24.0, false);
            let alpha = |ink: Ink| {
                layers
                    .iter()
                    .find(|layer| layer.ink == ink && layer.alpha < 1.0)
                    .map(|layer| layer.alpha)
                    .ok_or(format!("no {} layer at {scale}", ink == Ink::Line))
            };
            let (pen, under_line) = (alpha(Ink::Ground)?, alpha(Ink::Line)?);
            let c = u8::try_from((256.0 * scale).trunc() as u32 * 255 / 256)?;
            if pen != f64::from(c) / 255.0 || under_line != pen {
                wrong.push(format!(
                    "{scheme:?} {scale}: pen {pen}, line {under_line}, c {c}"
                ));
            }
            let qt = |p: [u8; 3], d: [u8; 3]| [0, 1, 2].map(|i| qt_blend(p[i], d[i], c));
            for under in [view, ground] {
                let qt_pen = qt(rgb(ground), rgb(under));
                let egui_pen = egui_blend(ground, pen, rgb(under));
                let qt_line = qt(rgb(line), qt_pen);
                let egui_line = egui_blend(line, under_line, egui_pen);
                if (qt_pen, qt_line) != (egui_pen, egui_line) {
                    wrong.push(format!(
                        "{scheme:?} {scale} over {under:?}: Qt {qt_pen:?} {qt_line:?}, \
                         egui {egui_pen:?} {egui_line:?}"
                    ));
                }
                if scheme == egui::Theme::Light && scale == 0.5 && under == view {
                    assert_eq!(egui_pen, [247, 248, 248], "light at 0.5 over the view");
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// At scale 1 the names' ground and line end where KDE's rule says for the width the calendar
/// is drawn and its left edge inside the panel (K265, K269), both ways, at tables 283 to 300
/// wide, among which the rule ends some short and some not. The widths are asked of a calendar
/// in Noto Sans: in another face the table need not take them (DejaVu Sans, CI's runner: 298
/// wide for each of 283 to 300), so the test is skipped where the system's Noto Sans is not
/// static Noto Sans Regular ([`not_static_noto_sans`]).
#[test]
fn at_scale_one_the_names_end_by_kdes_rule() -> TestResult {
    #[cfg(feature = "system-fonts")]
    if let Some(reason) = not_static_noto_sans() {
        println!("skipped: {reason}");
        return Ok(());
    }
    let (wide, _) = Names::of(&calendar_extra(30.0), false, 1.0).map(|n| (n.table, n.row))?;
    let widest = wide.width() / COLUMNS - 30.0;
    let mut wrong = Vec::new();
    let mut seen = (false, false);
    for rtl in [false, true] {
        for width in 283..=300 {
            let width = width as f32;
            let theme = calendar_extra(width / COLUMNS - widest);
            let names = Names::of(&theme, rtl, 1.0)?;
            let case = format!("{width} {rtl}: {:?} in {:?}", names.table, names.panel);
            if (names.table.width() - width).abs() > 0.01 {
                wrong.push(format!("{case}: not {width} wide"));
                continue;
            }
            let end = names.end_from_one(rtl, 1.0);
            if end < names.table.right() {
                seen.0 = true;
            } else {
                seen.1 = true;
            }
            for (name, rect) in [("line", names.line), ("ground", names.ground)] {
                if (rect.left() - names.table.left()).abs() > 0.01
                    || (rect.right() - end).abs() > 0.01
                {
                    wrong.push(format!("{case}: {name} {rect:?}, not to {end}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(seen, (true, true), "the rule ends some short and some not");
    Ok(())
}

/// Why kde-breeze's body face from the system, which the calendar's names are drawn in, is not
/// static Noto Sans Regular: the system has no Noto Sans at weight 400, gives another face for
/// it, or one with variation axes (an `fvar` table); `None` where it is.
#[cfg(feature = "system-fonts")]
fn not_static_noto_sans() -> Option<String> {
    use native_theme_egui::native_theme::{FontStyle, fonts::system_face};
    let Some(face) = system_face("Noto Sans", 400, FontStyle::Normal) else {
        return Some("the system has no Noto Sans, not static Noto Sans Regular".to_owned());
    };
    let axes = has_table(&face.data, face.index, *b"fvar");
    let fits = &*face.family == "Noto Sans"
        && face.weight == 400
        && face.style == FontStyle::Normal
        && axes == Some(false);
    (!fits).then(|| {
        format!(
            "the body face is {:?} {} {:?}, its variation axes {axes:?}, not static Noto Sans \
             Regular",
            face.family, face.weight, face.style
        )
    })
}

/// Whether the face `index` of the font file `data` has the table `tag`, read from its table
/// directory (OpenType's, in a collection the face's own); `None` where the file is too short
/// for it.
#[cfg(feature = "system-fonts")]
fn has_table(data: &[u8], index: u32, tag: [u8; 4]) -> Option<bool> {
    let be32 = |at: usize| -> Option<usize> {
        let bytes: [u8; 4] = data.get(at..at.checked_add(4)?)?.try_into().ok()?;
        usize::try_from(u32::from_be_bytes(bytes)).ok()
    };
    let start = if data.get(..4)? == b"ttcf" {
        be32(12 + 4 * usize::try_from(index).ok()?)?
    } else {
        0
    };
    let count: [u8; 2] = data.get(start + 4..start + 6)?.try_into().ok()?;
    let mut tags = (0..usize::from(u16::from_be_bytes(count)))
        .map(|i| data.get(start + 12 + 16 * i..start + 16 + 16 * i));
    tags.try_fold(false, |found, record| Some(found || record? == tag))
}

/// Where the theme states no `calendar.table_placement` (adwaita), the table takes egui_extras'
/// picker's colours, not `KDateTable`'s (K133, K187): no names' ground in the window's colour
/// and no ground under the days in the view's, the names in the label's own colour, the line
/// under them egui_extras' header line; stated by a patch, both grounds are the theme's.
#[test]
fn the_tables_colours_are_kdes_only_under_its_placement() -> TestResult {
    // the days' ground in a colour adwaita's own panel, white, has not
    let colours = "[colors.view]\nforeground = \"#202020\"\nbackground = \"#d0e0ff\"\n\
                   [colors.window]\nbackground = \"#e0e0e0\"\n";
    for stated in [false, true] {
        let end = if stated {
            "[widgets.calendar]\ntable_placement = \"k_date_table\"\n"
        } else {
            ""
        };
        let theme = patched_theme(Preset::Adwaita, &format!("{colours}{end}"));
        let picker = Picker::of(installed_still(&theme), TODAY, |picker| picker);
        let (monday, _) = picker.day(date(2026, 11, 30))?;
        let (sunday, _) = picker.day(date(2026, 12, 6))?;
        let table = monday.union(sunday);
        let wide = |fill: egui::Color32| {
            rects(&picker.out)
                .iter()
                .any(|shape| shape.fill == fill && shape.rect.width() > 5.0 * monday.width())
        };
        let names = egui::Color32::from_rgb(0xe0, 0xe0, 0xe0);
        let days = egui::Color32::from_rgb(0xd0, 0xe0, 0xff);
        assert_eq!(wide(names), stated, "{stated}: the names' ground");
        assert_eq!(
            wide(days),
            stated,
            "{stated}: the days' ground under {table:?}"
        );
    }
    Ok(())
}

/// KDE's end of the names' ground and line is the theme's `calendar.table_placement`, not a KDE
/// theme's alone: adwaita with `k_date_table` stated by a patch ends them on KDE's last column
/// from 1 up ([`names_last_from_one`]), which at some widths falls one device column short of
/// the table's edge; both ways, at 18 table widths from 2 points past the narrowest table, the
/// row above the days setting that width where it is the wider (egui_extras' own steps, drawn
/// where no arrow icon loads, made it 436.9 wide at 1 in a run under adwaita). Which column
/// KDE's rule picks is the
/// kde-breeze tests' (`the_names_ground_and_line_end_where_kdes_do`), as it counts from the
/// panel's corner. Under none egui_extras' layout and colours stand
/// (`the_tables_colours_are_kdes_only_under_its_placement`).
#[test]
fn the_names_end_where_the_theme_states_it() -> TestResult {
    let theme = |extra: f32, stated: bool| {
        let end = if stated {
            "table_placement = \"k_date_table\"\n"
        } else {
            ""
        };
        // the names' line, its ground and the view's ground stated apart, so each is found
        let colours = "[colors.view]\nforeground = \"#202020\"\nbackground = \"#ffffff\"\n\
                       [colors.window]\nbackground = \"#e0e0e0\"\n";
        patched_theme(
            Preset::Adwaita,
            &format!("{colours}[widgets.calendar]\ncell_extra_width = {extra}\n{end}"),
        )
    };
    // a cell's own width, read where the days, not the row above them, set the table's width
    let (wide, _) = Names::of(&theme(100.0, true), false, 1.0).map(|n| (n.table, n.row))?;
    let widest = wide.width() / COLUMNS - 100.0;
    // the narrowest table: the days with no extra width, or the row above them where wider
    let floor = Names::of(&theme(0.0, true), false, 1.0)?
        .table
        .width()
        .ceil();
    let mut wrong = Vec::new();
    let mut short = 0;
    for stated in [true] {
        for rtl in [false, true] {
            let widths = (2..=19_u8).map(|w| floor + f32::from(w));
            for (width, ppp) in widths.flat_map(|w| [(w, 1.0), (w, 1.25), (w, 2.0)]) {
                let names = Names::of(&theme(width / COLUMNS - widest, stated), rtl, ppp)?;
                let case = format!("{stated} {width} {rtl} at {ppp}: {:?}", names.table);
                let (edge, end) = (names.table.right(), names.line.right());
                let column = (end * ppp - (end * ppp).round()).abs() < 0.01;
                let ends = if stated {
                    column && end <= edge + 0.01 && end >= edge - 1.0 / ppp - 0.01
                } else {
                    (end - edge).abs() < 0.01
                };
                if !ends || (names.ground.right() - end).abs() > 0.01 {
                    wrong.push(format!("{case}: {:?} and {:?}", names.line, names.ground));
                }
                if end < edge - 0.01 {
                    short += 1;
                }
                if (names.line.left() - names.table.left()).abs() > 0.01 {
                    wrong.push(format!("{case}: the line from {:?}", names.line));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(short > 0, "the stated rule ends some tables short");
    Ok(())
}

/// The popup is a date field's, a `KDateComboBox`'s, whose table is its own height at every
/// scale (kde-more.md K778): adwaita with its rows' height stated (`cell_min_height` 24, by a
/// patch) lays each week 24 below the one before at every scale below 1, with `k_date_table`
/// stated as well or not.
#[test]
fn below_one_the_rows_are_the_themes_as_in_a_date_fields_popup() -> TestResult {
    for stated in [false, true] {
        let placement = if stated {
            "table_placement = \"k_date_table\"\n"
        } else {
            ""
        };
        let theme = patched_theme(
            Preset::Adwaita,
            &format!("[widgets.calendar]\ncell_min_height = 24\n{placement}"),
        );
        for ppp in [0.9, 0.8, 0.75, 0.7, 0.6, 0.5] {
            let ctx = installed_still(&theme);
            ctx.set_pixels_per_point(ppp);
            let picker = Picker::of(ctx, TODAY, |picker| picker);
            let (first, _) = picker.day(date(2026, 11, 30))?;
            let (next, _) = picker.day(date(2026, 12, 7))?;
            let step = next.top() - first.top();
            assert!(
                (step - 24.0).abs() < 0.001,
                "{stated} at {ppp}: a week {step} below"
            );
        }
    }
    Ok(())
}

/// kde-breeze with `extra` added to every cell's width.
fn calendar_extra(extra: f32) -> NtTheme {
    patched_theme(
        Preset::KdeBreeze,
        &format!("[widgets.calendar]\ncell_extra_width = {extra}\n"),
    )
}

/// K242, K265, K334: at scales of 1 and more the names' ground and the line under them end on
/// KDE's last column ([`names_last_from_one`]), never short of the table's left edge; the
/// names' ground ends at the line's lower edge, and what the two leave of the names' row is the
/// view's ground (at scale 2 the device row under the line and the table's last device column);
/// both ways, at scales 1, 1.25, 1.5 and 2.
#[test]
fn the_names_ground_and_line_end_where_kdes_do() -> TestResult {
    let mut wrong = Vec::new();
    for rtl in [false, true] {
        for ppp in [1.0, 1.25, 1.5, 2.0] {
            let all = Names::of(&breeze(), rtl, ppp)?;
            let end = all.end_from_one(rtl, ppp);
            let Names {
                row,
                table,
                line: found,
                ground: names,
                under,
                ..
            } = all;
            let case = format!("{rtl} at {ppp}");
            for (name, rect) in [("line", found), ("ground", names)] {
                let ends = (rect.left(), rect.right());
                if (ends.0 - table.left()).abs() > 0.01 || (ends.1 - end).abs() > 0.01 {
                    wrong.push(format!("{case}: {name} {ends:?} in {table:?}"));
                }
            }
            if (names.bottom() - found.bottom()).abs() > 0.01
                || (names.top() - row.top()).abs() > 0.01
            {
                wrong.push(format!("{case}: ground {names:?} over {found:?}"));
            }
            if (under.min - row.min).length() > 0.01 || (under.max - row.max).length() > 0.01 {
                wrong.push(format!("{case}: view's ground {under:?} in {row:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// K265: the chosen day's highlight stands 2 inside its cell's left and 1 inside its top, and is
/// the cell's width less 5 and its height less 3 made whole, a half up
/// (`calendar.highlight_margin` 1, 3, 2, 2), in a cell whose width ends in more than a half,
/// in less and in none, at scales 1, 1.25, 1.5 and 2, both ways.
#[test]
fn the_highlight_is_the_cell_less_five_made_whole() -> TestResult {
    use egui::emath::GuiRounding as _;
    use native_theme_egui::native_theme::MotionPreference;
    let margin = light(&breeze()).calendar.highlight_margin;
    let margin = margin.ok_or("no margin")?;
    assert_eq!(
        (margin.top, margin.right, margin.bottom, margin.left),
        (1.0, 3.0, 2.0, 2.0)
    );
    let cell_of = |extra: f32, rtl: bool, ppp: f32| -> Result<(Picker, egui::Rect), String> {
        let theme = patched_theme(
            Preset::KdeBreeze,
            &format!("[widgets.calendar]\ncell_extra_width = {extra}\n"),
        );
        let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
        let atlas = atlas_of(&theme, |c| {
            c.with_direction(direction)
                .with_motion(MotionPreference::Reduced)
        });
        let ctx = installed_atlas(&atlas);
        ctx.set_pixels_per_point(ppp);
        let picker = Picker::of(ctx, TODAY, |picker| picker);
        let (cell, _) = picker.day(TODAY)?;
        Ok((picker, cell))
    };
    let mut wrong = Vec::new();
    for rtl in [false, true] {
        for ppp in [1.0, 1.25, 1.5, 2.0] {
            // the widest name, from a cell that extra makes wider than the rest of the calendar
            let (_, wide) = cell_of(30.0, rtl, ppp)?;
            let widest = wide.width() - 30.0;
            for fraction in [0.571, 0.429, 0.0] {
                let (picker, cell) = cell_of(48.0 + fraction - widest, rtl, ppp)?;
                let case = format!("{rtl} at {ppp}, {cell:?}");
                if (cell.width() - 48.0 - fraction).abs() > 0.01 {
                    wrong.push(format!("{case}: not {fraction} past 48"));
                    continue;
                }
                let lit = picker.lit_in(cell);
                let Some((lit, _)) = lit.first() else {
                    wrong.push(format!("{case}: no highlight"));
                    continue;
                };
                let whole = |length: f32| (length + 0.5).floor();
                // made whole in logical pixels, then on the device's as every box
                let want = egui::Rect::from_min_size(
                    cell.min + egui::vec2(2.0, 1.0),
                    egui::vec2(whole(cell.width() - 5.0), whole(cell.height() - 3.0)),
                )
                .round_to_pixels(ppp);
                if (lit.min - want.min).length() > 0.01 || (lit.max - want.max).length() > 0.01 {
                    wrong.push(format!("{case}: {lit:?}, not {want:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// The year box's width is its characters' advance rounded to whole points as Qt's metrics give
/// it only where the theme states `typography.text_metrics` `qt_font_metrics`: under adwaita
/// patched to state a bevel and K241's 17 characters, it is egui's own advance of `x` in the
/// bevel's width on each side, and with Qt's metrics stated too the advance rounded.
#[test]
fn the_year_box_rounds_its_advance_only_under_qts_metrics() -> TestResult {
    let bevel = "[widgets.calendar]\nyear_bevel = { light = \"#ff0000\", mid = \"#00ff00\", \
                 dark = \"#0000ff\", line_width = 1.0, mid_width = 2.0 }\nyear_field_chars = 17.0\n";
    for stated in [false, true] {
        let patch = if stated {
            format!("{bevel}[typography]\ntext_metrics = \"qt_font_metrics\"\n")
        } else {
            bevel.to_owned()
        };
        let theme = patched_theme(Preset::Adwaita, &patch);
        let ctx = installed_still(&theme);
        ctx.set_theme(egui::Theme::Light);
        let mut picker = Picker::of(ctx.clone(), TODAY, |picker| picker);
        picker.click_named("2026")?;
        let field = picker.named("Select a year")?;
        let font = egui::TextStyle::Body.resolve(&ctx.style_of(egui::Theme::Light));
        let x = ctx.fonts_mut(|fonts| fonts.glyph_width(&font, 'x'));
        let sides = 2.0 * 4.0;
        let (own, rounded) = (17.0 * x + sides, 17.0 * x.round() + sides);
        assert!(
            (own - rounded).abs() > 1.0,
            "the advance {x} is too near a whole point"
        );
        let (want, not) = if stated {
            (rounded, own)
        } else {
            (own, rounded)
        };
        assert!(
            (field.width() - want).abs() <= 0.5,
            "{stated}: {field:?}, not {want}"
        );
        assert!((field.width() - not).abs() > 1.0, "{stated}: {field:?}");
    }
    Ok(())
}

/// K241: the year opens in a raised box of its own, the bare field in it, its lines on whole
/// pixels in the theme's three colours; and a theme without one keeps a menu's panel.
#[test]
fn the_year_opens_in_a_raised_box() -> TestResult {
    use pixels::{Picture, apart};
    let theme = breeze();
    for scheme in SCHEMES {
        for ppp in [1.0, 1.25, 2.0] {
            let ctx = installed_still(&theme);
            ctx.set_theme(scheme);
            ctx.set_pixels_per_point(ppp);
            let mut picker = Picker::of(ctx.clone(), TODAY, |picker| picker);
            let (month, year) = (picker.named("December")?, picker.named("2026")?);
            picker.click_named("2026")?;
            let field = picker.named("Select a year")?;
            assert!((field.left() - year.left()).abs() < 1.0, "{field:?}");
            let drop = field.top() - year.top();
            assert!((drop - month.height()).abs() < 1.0, "{drop} under {year:?}");
            let r = resolved(&theme, scheme);
            let font = egui::TextStyle::Body.resolve(&ctx.style_of(scheme));
            let x = ctx.fonts_mut(|fonts| fonts.glyph_width(&font, 'x')).round();
            assert!((field.width() - 17.0 * x - 12.0).abs() < 0.1, "{field:?}");
            let line = r.input.text_box_height.ok_or("no text box")?;
            // K241: 28 at every scale, egui's line box rounded down to a whole device pixel
            let over = field.height() - line - 10.0;
            assert!(over.abs() < 0.01, "{field:?} at {ppp}");

            let bevel = r.calendar.year_bevel.ok_or("no bevel")?;
            let [light, mid, dark] = [bevel.light, bevel.mid, bevel.dark].map(to_color32);
            let fill = r.colors.view.background.map(to_color32).ok_or("no view")?;
            let shapes = std::mem::take(&mut picker.out.shapes);
            let picture = Picture::of(&ctx, shapes);
            let edge = |at: f32| (at * ppp).round();
            let (left, top) = (edge(field.left()), edge(field.top()));
            let (right, bottom) = (edge(field.right()) - 1.0, edge(field.bottom()) - 1.0);
            let pixel = |x: f32, y: f32| {
                let at = egui::pos2((x + 0.5) / ppp, (y + 0.5) / ppp);
                picture.at(egui::Color32::TRANSPARENT, at)
            };
            let (half_x, half_y) = (
                ((left + right) / 2.0).floor(),
                ((top + bottom) / 2.0).floor(),
            );
            let [one, three, four] = [1.0_f32, 3.0, 4.0].map(|at| (at * ppp).round());
            let mut step = 0.0;
            while step < four {
                let (near, far) = if step < one {
                    (light, dark)
                } else if step < three {
                    (mid, mid)
                } else {
                    (dark, light)
                };
                for (what, at, want) in [
                    ("left", (left + step, half_y), near),
                    ("top", (half_x, top + step), near),
                    ("right", (right - step, half_y), far),
                    ("bottom", (half_x, bottom - step), far),
                ] {
                    let drawn = pixel(at.0, at.1);
                    assert!(
                        apart(drawn, want) <= 1,
                        "{what} {step} at {ppp}, {scheme:?}: {drawn:?}, not {want:?}"
                    );
                }
                step += 1.0;
            }
            for (at, want) in [
                ((left, top), light),
                ((right, top), light),
                ((left, bottom), light),
                ((right, bottom), dark),
                ((right - four, top + four), fill),
            ] {
                let drawn = pixel(at.0, at.1);
                assert!(
                    apart(drawn, want) <= 1,
                    "{at:?} of {field:?} at {ppp}, {scheme:?}: {drawn:?}, not {want:?}"
                );
            }
        }
    }

    let mut picker = Picker::open(&NtTheme::preset(Preset::Adwaita), SCHEMES[0], TODAY);
    let year = picker.named("2026")?;
    picker.click_named("2026")?;
    let field = picker.named("Select a year")?;
    assert!(field.top() >= year.bottom(), "{field:?} under {year:?}");
    Ok(())
}

#[test]
fn no_holiday_colour_where_unstated() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    let r = light(&theme);
    assert!(r.calendar.holiday.is_none(), "another theme for this test");
    let picker = Picker::open(&theme, egui::Theme::Light, TODAY);
    let of = |day: Date| -> Result<egui::Color32, String> {
        Ok(colour(&picker.text_in(picker.day(day)?.0)?))
    };
    assert_eq!(of(date(2026, 12, 20))?, of(date(2026, 12, 21))?);
    Ok(())
}

#[test]
fn chosen_and_hovered_are_the_focused_looks_without_focus() -> TestResult {
    for scheme in SCHEMES {
        let theme = breeze();
        let r = resolved(&theme, scheme);
        let mut picker = Picker::open(&theme, scheme, TODAY);
        let (hovered, _) = picker.day(date(2026, 12, 17))?;
        let (chosen, _) = picker.day(TODAY)?;
        let unfocused = egui::RawInput {
            focused: false,
            ..moved(hovered.center())
        };
        picker.frame(unfocused.clone(), |picker| picker);
        picker.frame(unfocused, |picker| picker);
        for (cell, q) in [
            (hovered, WidgetState::HOVER),
            (chosen, WidgetState::SELECTED),
        ] {
            let fill = native_theme_egui::fill_of(&r.list.highlight(q), "list.highlight.fill");
            let lit = picker.lit_in(cell);
            assert!(
                lit.iter().any(|(_, at)| Ok(Some(*at)) == fill),
                "{q:?}: {lit:?} without {fill:?}"
            );
        }
        let text = picker.text_in(chosen)?;
        let selected = r.list.item_label(WidgetState::SELECTED);
        assert_eq!(
            Some(colour(&text)),
            native_theme_egui::text_color_of(&selected),
            "the chosen day's colour wins over today's"
        );
    }
    Ok(())
}

/// An image loader for the tests, which have no SVG loader: every image a white square of the
/// size asked, so that the tint a button gives it is what is drawn.
struct Blank;

impl egui::load::ImageLoader for Blank {
    fn id(&self) -> &'static str {
        "native_theme_egui_widgets::tests::Blank"
    }

    fn load(
        &self,
        _ctx: &egui::Context,
        _uri: &str,
        _size_hint: egui::SizeHint,
    ) -> egui::load::ImageLoadResult {
        let image = egui::ColorImage::filled([16, 16], egui::Color32::WHITE);
        Ok(egui::load::ImagePoll::Ready {
            image: std::sync::Arc::new(image),
        })
    }

    fn forget(&self, _uri: &str) {}

    fn forget_all(&self) {}

    fn byte_size(&self) -> usize {
        0
    }
}

/// An icon of one colour as Breeze writes one: its stylesheet's `ColorScheme-Text` class, which
/// a theme that follows the colour scheme is loaded in the scheme's text colour by.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
const ONE_COLOUR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><style id="current-color-scheme">.ColorScheme-Text { color:#010203; }</style><path class="ColorScheme-Text" style="fill:currentColor" d="M10 3 5 8l5 5z"/></svg>"#;

/// An icon of two colours as Breeze's `go-jump-today` is: one part `ColorScheme-Text`, one
/// `ColorScheme-PositiveText`.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
const TWO_COLOURS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><style id="current-color-scheme">.ColorScheme-Text { color:#010203; } .ColorScheme-PositiveText { color:#040506; }</style><path class="ColorScheme-Text" style="fill:currentColor" d="M2 2h12v3H2z"/><path class="ColorScheme-PositiveText" style="fill:currentColor" d="M2 7h12v7H2z"/></svg>"#;

/// kde-breeze's icon themes, `breeze` (light) and `breeze-dark` (dark), as fixtures that follow
/// the colour scheme: the navigation's arrows in one colour and `go-jump-today` in two, each in
/// Breeze's stylesheet form, so no test reads the host's icons.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
fn breeze_icons(icons: &std::path::Path) -> std::io::Result<()> {
    use native_theme_test_fixtures::{follow_color_scheme, write_scalable_theme};
    let named = [
        ("arrow-left", ONE_COLOUR),
        ("arrow-left-double", ONE_COLOUR),
        ("arrow-right", ONE_COLOUR),
        ("arrow-right-double", ONE_COLOUR),
        ("go-jump-today", TWO_COLOURS),
    ];
    for name in ["breeze", "breeze-dark"] {
        write_scalable_theme(icons, name, &named)?;
        follow_color_scheme(icons, name)?;
    }
    Ok(())
}

/// K272: the six navigation buttons are auto-raised tool buttons, under kde-breeze light: at
/// rest no line and no fill, the arrows' icons #232629; under the pointer a 1 px line in the
/// selection colour, #3daee9, and the arrows' icons lightened, #595d61; pressed a fill too, the
/// icons still lightened; the month's and the year's text #232629 throughout. The icon themes
/// are fixtures in a child process ([`breeze_icons`]).
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_navigation_buttons_are_tool_buttons() -> TestResult {
    use native_theme_test_fixtures::{Child, in_child, run};
    const NAME: &str = "tests::date_picker::the_navigation_buttons_are_tool_buttons";
    if !in_child() {
        run(NAME, Child::kde("breeze"), breeze_icons)?;
        return Ok(());
    }
    navigation_buttons(true)
}

/// The year's and the month's steps and the button that goes to today lay their icon in the
/// square of the icon's side (`icons.sizes.small`), the picture in its own shape in the middle of
/// it: with every image served square, then wider than it is tall and taller than wide
/// ([`Shaped`]), each button is one size and its picture keeps the shape served. egui lays an
/// image in the size it fits to, so a button of an icon that is no square was as high and as
/// wide as that shape. Under kde-breeze light, the icon themes fixtures in a child process
/// ([`breeze_icons`]).
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_steps_and_todays_icons_keep_their_shape_in_their_square() -> TestResult {
    use native_theme_test_fixtures::{Child, in_child, run};
    const NAME: &str =
        "tests::date_picker::the_steps_and_todays_icons_keep_their_shape_in_their_square";
    if !in_child() {
        run(NAME, Child::kde("breeze"), breeze_icons)?;
        return Ok(());
    }
    let labels = crate::date_picker::Labels::default();
    let names = [
        labels.previous_year,
        labels.previous_month,
        labels.next_month,
        labels.next_year,
        labels.today,
    ];
    let mut misses = Vec::new();
    for name in names {
        let mut boxes = [egui::Rect::NOTHING; 3];
        let mut pictures: [Vec<egui::Rect>; 3] = Default::default();
        for (i, wide) in [None, Some(true), Some(false)].into_iter().enumerate() {
            let ctx = installed_still(&breeze());
            ctx.set_theme(egui::Theme::Light);
            ctx.add_image_loader(std::sync::Arc::new(Shaped { wide }));
            let picker = Picker::of(ctx, TODAY, |picker| picker);
            boxes[i] = picker.named(&name)?;
            pictures[i] = pictures_in(&picker.out, boxes[i].expand(1.0));
        }
        let [square, wide, tall] = &pictures;
        misses.extend(keeps_its_shape(&name, boxes, [square, wide, tall]));
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// [`the_navigation_buttons_are_tool_buttons`]'s lines, fills and text where no icon is loaded
/// and so no host's icon read: on Windows and macOS, and on Linux without `system-icons`; the
/// year's and the month's steps (egui_extras' own text), the month's name and the year.
#[cfg(not(all(target_os = "linux", feature = "system-icons")))]
#[test]
fn the_navigation_buttons_are_tool_buttons_without_icons() -> TestResult {
    navigation_buttons(false)
}

/// kde-more.md K328 (M50): a navigation button's hover line, #3daee9 under kde-breeze light,
/// comes at once as the pointer enters, and fades out in about 100 to 110 ms after it leaves:
/// drawn whole in the first pass under the pointer, part of the way 50 ms after the leave, and
/// gone 115 ms after it.
#[test]
fn a_navigation_buttons_hover_line_comes_at_once_and_fades_out() -> TestResult {
    let theme = breeze();
    let full = egui::Color32::from_rgb(0x3d, 0xae, 0xe9);
    let ctx = installed(&theme);
    ctx.set_theme(egui::Theme::Light);
    let mut picker = Picker::of(ctx, TODAY, |picker| picker);
    let place = picker.named("Previous month")?;
    let lines = |picker: &Picker| -> Vec<egui::Color32> {
        flat(&picker.out.shapes)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(shape)
                    if place.expand(1.0).contains_rect(shape.rect)
                        && shape.brush.is_none()
                        && !shape.stroke.is_empty() =>
                {
                    Some(shape.stroke.color)
                }
                _ => None,
            })
            .collect()
    };
    let at = |input: egui::RawInput, time: f64| egui::RawInput {
        time: Some(time),
        ..input
    };
    let start = 100.0;
    picker.frame(at(idle(), start), |p| p);
    picker.frame(at(moved(place.center()), start + 0.02), |p| p);
    assert_eq!(lines(&picker), [full], "at once");
    picker.frame(at(idle(), start + 0.5), |p| p);
    assert_eq!(lines(&picker), [full], "held");
    let away = place.right_bottom() + egui::vec2(0.0, 200.0);
    let left = start + 1.0;
    picker.frame(at(moved(away), left), |p| p);
    picker.frame(at(idle(), left + 0.05), |p| p);
    let fading = lines(&picker);
    assert!(
        fading.len() == 1 && fading.iter().all(|c| *c != full && c.a() > 0),
        "part of the way at 50 ms: {fading:?}"
    );
    picker.frame(at(idle(), left + 0.115), |p| p);
    let gone = lines(&picker);
    assert!(gone.iter().all(|c| c.a() == 0), "gone at 115 ms: {gone:?}");
    Ok(())
}

/// The six navigation buttons under kde-breeze light at rest, hovered and pressed, their arrows'
/// pictures and tints checked where `icons` are loaded ([`the_navigation_buttons_are_tool_buttons`]).
fn navigation_buttons(icons: bool) -> TestResult {
    let theme = breeze();
    let r = light(&theme);
    let hovered = r.toolbar.button(WidgetState::HOVER);
    let line = reads::stroke_color_of(&hovered).ok_or("a hovered tool button's line")?;
    assert_eq!(
        line,
        egui::Color32::from_rgb(0x3d, 0xae, 0xe9),
        "K272's line"
    );
    let (rest, lit) = (
        egui::Color32::from_rgb(0x23, 0x26, 0x29),
        egui::Color32::from_rgb(0x59, 0x5d, 0x61),
    );
    // the tints of the images, the lines and the fills of the rectangles in `rect`
    let drawn = |picker: &Picker, rect: egui::Rect| {
        let (mut tints, mut lines, mut fills) = (Vec::new(), Vec::new(), Vec::new());
        for shape in flat(&picker.out.shapes) {
            let egui::Shape::Rect(shape) = shape else {
                continue;
            };
            if !rect.expand(1.0).contains_rect(shape.rect) {
                continue;
            }
            if shape.brush.is_some() {
                tints.push(shape.fill);
            } else {
                if !shape.stroke.is_empty() {
                    lines.push(shape.stroke.color);
                }
                if shape.fill.a() > 0 {
                    fills.push(shape.fill);
                }
            }
        }
        (tints, lines, fills)
    };
    // the SVG documents of the images drawn in `rect`, read by the textures' names, the URIs
    // they were loaded from
    let documents = |picker: &Picker, rect: egui::Rect| -> Result<Vec<String>, String> {
        let mut documents = Vec::new();
        for shape in flat(&picker.out.shapes) {
            let egui::Shape::Rect(shape) = shape else {
                continue;
            };
            let Some(brush) = shape.brush.as_ref() else {
                continue;
            };
            if !rect.expand(1.0).contains_rect(shape.rect) {
                continue;
            }
            let texture = brush.fill_texture_id;
            let manager = picker.ctx.tex_manager();
            let uri = manager.read().meta(texture).map(|meta| meta.name.clone());
            let uri = uri.ok_or("the image's texture")?;
            let bytes = picker.ctx.try_load_bytes(&uri).map_err(|e| e.to_string())?;
            let egui::load::BytesPoll::Ready { bytes, .. } = bytes else {
                return Err(format!("{uri}: no bytes"));
            };
            documents.push(String::from_utf8_lossy(&bytes).into_owned());
        }
        Ok(documents)
    };
    let names = ["Previous year", "Previous month", "December", "2026"];
    let names = names.into_iter().chain(["Next month", "Next year"]);
    for name in names {
        let arrow = !name.starts_with(|c: char| c.is_ascii_digit()) && name != "December";
        let ctx = installed_still(&theme);
        ctx.set_theme(egui::Theme::Light);
        ctx.add_image_loader(std::sync::Arc::new(Blank));
        let mut picker = Picker::of(ctx, TODAY, |picker| picker);
        let place = picker.named(name)?;
        // the arrow's picture white, for the button to tint: Breeze's own stylesheet colour, a
        // `currentColor`, would be multiplied by the tint
        if icons && arrow {
            let documents = documents(&picker, place)?;
            assert_eq!(documents.len(), 1, "{name}: one picture");
            for svg in documents {
                assert!(!svg.contains("currentColor"), "{name}: {svg}");
                assert!(svg.contains("#ffffff"), "{name}: {svg}");
            }
            // K272: the six stand-alone tool buttons' icons are `icons.sizes.small`, 16 by 16,
            // not a tool bar's 22
            let size = r.icons.sizes.small;
            assert_eq!(size, Some(16.0), "K272, K812");
            let images = |picker: &Picker, place: egui::Rect| -> Vec<egui::Vec2> {
                flat(&picker.out.shapes)
                    .into_iter()
                    .filter_map(|shape| match shape {
                        egui::Shape::Rect(s)
                            if s.brush.is_some() && place.expand(1.0).contains_rect(s.rect) =>
                        {
                            Some(s.rect.size())
                        }
                        _ => None,
                    })
                    .collect()
            };
            let sizes = images(&picker, place);
            assert_eq!(
                sizes,
                [egui::Vec2::splat(size.unwrap_or_default())],
                "{name}: the icon's size"
            );
            // patched, the icon follows `icons.sizes.small`, not `button.icon`'s 16
            let patched = breeze().with_transform(|r| r.icons.sizes.small = Some(20.0));
            let ctx = installed_still(&patched);
            ctx.set_theme(egui::Theme::Light);
            ctx.add_image_loader(std::sync::Arc::new(Blank));
            let bigger = Picker::of(ctx, TODAY, |picker| picker);
            let at = bigger.named(name)?;
            let sizes = images(&bigger, at);
            assert_eq!(sizes, [egui::Vec2::splat(20.0)], "{name}: patched");
        }
        let text = |picker: &Picker| -> Result<Option<egui::Color32>, String> {
            (!arrow)
                .then(|| picker.text_in(place).map(|t| colour(&t)))
                .transpose()
        };
        let (tints, lines, fills) = drawn(&picker, place);
        assert!(
            lines.is_empty() && fills.is_empty(),
            "{name} at rest: {lines:?} {fills:?}"
        );
        if icons && arrow {
            assert_eq!(tints, [rest], "{name} at rest");
        }
        let resting = text(&picker)?;
        assert!(arrow || resting == Some(rest), "{name}: {resting:?}");
        picker.frame(moved(place.center()), |p| p);
        picker.rest(|p| p);
        let (tints, lines, fills) = drawn(&picker, place);
        assert_eq!(lines, [line], "{name} hovered");
        assert!(fills.is_empty(), "{name} hovered: {fills:?}");
        if icons && arrow {
            assert_eq!(tints, [lit], "{name} hovered");
        }
        assert_eq!(text(&picker)?, resting, "{name} hovered");
        picker.frame(pointer(place.center(), true), |p| p);
        picker.frame(idle(), |p| p);
        let (tints, lines, fills) = drawn(&picker, place);
        assert_eq!(lines, [line], "{name} pressed");
        assert_eq!(fills.len(), 1, "{name} pressed: a fill");
        if icons && arrow {
            assert_eq!(tints, [lit], "{name} pressed");
        }
        assert_eq!(text(&picker)?, resting, "{name} pressed");
    }
    Ok(())
}

/// The lines and the fills of the rectangles painted in `rect` that draw no picture.
fn frames_in(picker: &Picker, rect: egui::Rect) -> (Vec<egui::Color32>, Vec<egui::Color32>) {
    let (mut lines, mut fills) = (Vec::new(), Vec::new());
    for shape in flat(&picker.out.shapes) {
        let egui::Shape::Rect(shape) = shape else {
            continue;
        };
        if shape.brush.is_some() || !rect.expand(1.0).contains_rect(shape.rect) {
            continue;
        }
        if !shape.stroke.is_empty() {
            lines.push(shape.stroke.color);
        }
        if shape.fill.a() > 0 {
            fills.push(shape.fill);
        }
    }
    (lines, fills)
}

/// `fill`, premultiplied, laid over the opaque `ground`, each channel rounded.
fn over(fill: egui::Color32, ground: egui::Color32) -> egui::Color32 {
    let rest = 1.0 - f32::from(fill.a()) / 255.0;
    let channel = |own: u8, under: u8| {
        let laid = (f32::from(own) + f32::from(under) * rest).round();
        u8::try_from(laid as u32).unwrap_or(u8::MAX)
    };
    egui::Color32::from_rgb(
        channel(fill.r(), ground.r()),
        channel(fill.g(), ground.g()),
        channel(fill.b(), ground.b()),
    )
}

/// kde-more.md K328 (M50): the year button clicked is checked while its field is open, drawn
/// with a frame #d1d1d2 on the fill #d5d7d8 in light, #535659 on #3c3f41 in dark, the fills as
/// they lie on the window's ground K328 measured them on (#eff0f1 / #202326); the pointer gone
/// from it. Fails on a picker whose year button is not drawn checked while its field is open,
/// or is drawn in another look than a checked tool button's.
#[test]
fn the_open_years_button_is_drawn_checked() -> TestResult {
    let rgb = egui::Color32::from_rgb;
    let cases = [
        (
            egui::Theme::Light,
            rgb(0xef, 0xf0, 0xf1),
            rgb(0xd1, 0xd1, 0xd2),
            rgb(0xd5, 0xd7, 0xd8),
        ),
        (
            egui::Theme::Dark,
            rgb(0x20, 0x23, 0x26),
            rgb(0x53, 0x56, 0x59),
            rgb(0x3c, 0x3f, 0x41),
        ),
    ];
    for (scheme, ground, line, fill) in cases {
        let mut picker = Picker::open(&breeze(), scheme, TODAY);
        let place = picker.named("2026")?;
        let (lines, fills) = frames_in(&picker, place);
        assert!(lines.is_empty() && fills.is_empty(), "{scheme:?} at rest");
        picker.click_named("2026")?;
        let away = place.right_bottom() + egui::vec2(200.0, 0.0);
        picker.frame(moved(away), |p| p);
        picker.rest(|p| p);
        let place = picker.named("2026")?;
        let (lines, fills) = frames_in(&picker, place);
        assert_eq!(lines, [line], "{scheme:?}: the checked frame");
        // within 1 a channel: the theme's premultiplied fill passes through straight floats on
        // its way to egui's premultiplied bytes
        let near = |a: u8, b: u8| a.abs_diff(b) <= 1;
        let laid: Vec<_> = fills.iter().map(|f| over(*f, ground)).collect();
        assert!(
            matches!(laid.as_slice(), [one] if near(one.r(), fill.r())
                && near(one.g(), fill.g())
                && near(one.b(), fill.b())),
            "{scheme:?}: the checked fill on the ground {laid:?}, want {fill:?}"
        );
    }
    Ok(())
}

/// kde-more.md K328 (M50): the today button, not auto-raised: at rest a frame #d1d1d2 on
/// #fcfcfc in light, #535659 on #292c30 in dark; hovered the frame #3daee9; pressed the fill
/// #c3e5f6 / #2f5368 with the #3daee9 line. The icon themes are fixtures in a child process
/// ([`breeze_icons`]). Fails on a today button drawn as the auto-raised arrows (no frame or fill
/// at rest), K328's wrong case.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_today_button_takes_its_three_looks() -> TestResult {
    use native_theme_test_fixtures::{Child, in_child, run};
    const NAME: &str = "tests::date_picker::the_today_button_takes_its_three_looks";
    if !in_child() {
        run(NAME, Child::kde("breeze"), breeze_icons)?;
        return Ok(());
    }
    let rgb = egui::Color32::from_rgb;
    let highlight = rgb(0x3d, 0xae, 0xe9);
    let cases = [
        (
            egui::Theme::Light,
            rgb(0xd1, 0xd1, 0xd2),
            rgb(0xfc, 0xfc, 0xfc),
            rgb(0xc3, 0xe5, 0xf6),
        ),
        (
            egui::Theme::Dark,
            rgb(0x53, 0x56, 0x59),
            rgb(0x29, 0x2c, 0x30),
            rgb(0x2f, 0x53, 0x68),
        ),
    ];
    for (scheme, frame, rest, pressed) in cases {
        let ctx = installed_still(&breeze());
        ctx.set_theme(scheme);
        ctx.add_image_loader(std::sync::Arc::new(Blank));
        let mut picker = Picker::of(ctx, TODAY, |picker| picker);
        let place = picker.named("Select the current day")?;
        let (lines, fills) = frames_in(&picker, place);
        assert!(
            lines.contains(&frame) && fills.contains(&rest),
            "{scheme:?} at rest: {lines:?} {fills:?}"
        );
        picker.frame(moved(place.center()), |p| p);
        picker.rest(|p| p);
        let (lines, fills) = frames_in(&picker, place);
        assert!(
            lines.contains(&highlight) && !lines.contains(&frame) && fills.contains(&rest),
            "{scheme:?} hovered: {lines:?} {fills:?}"
        );
        picker.frame(pointer(place.center(), true), |p| p);
        picker.frame(idle(), |p| p);
        let (lines, fills) = frames_in(&picker, place);
        assert!(
            lines.contains(&highlight) && fills.contains(&pressed),
            "{scheme:?} pressed: {lines:?} {fills:?}"
        );
    }
    Ok(())
}

/// Review O, must 1, review P, should 3: no white picture is drawn untinted on the Today button,
/// where it would not show on kde-breeze light's button. Breeze's `go-jump-today` is drawn in
/// two colours (its `ColorScheme-Text` and its `ColorScheme-PositiveText` parts), so it keeps
/// its own colours, the scheme's (its text part #232629 in light, #fcfcfc in dark), and the
/// button does not tint it; in both schemes. The icon themes are fixtures in a child process
/// ([`breeze_icons`]).
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_today_button_draws_no_white_picture_untinted() -> TestResult {
    use native_theme_test_fixtures::{Child, in_child, run};
    const NAME: &str = "tests::date_picker::the_today_button_draws_no_white_picture_untinted";
    if !in_child() {
        run(NAME, Child::kde("breeze"), breeze_icons)?;
        return Ok(());
    }
    for scheme in SCHEMES {
        today_in(scheme)?;
    }
    Ok(())
}

/// [`the_today_button_draws_no_white_picture_untinted`] under kde-breeze in `scheme`.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
fn today_in(scheme: egui::Theme) -> TestResult {
    let theme = breeze();
    let text = resolved(&theme, scheme)
        .colors
        .window
        .foreground
        .ok_or("the text")?;
    let [r, g, b, _] = text.to_srgb8();
    let rule = format!(".ColorScheme-Text {{ color:#{r:02x}{g:02x}{b:02x}; }}");
    let ctx = installed_still(&theme);
    ctx.set_theme(scheme);
    ctx.add_image_loader(std::sync::Arc::new(Blank));
    let picker = Picker::of(ctx, TODAY, |picker| picker);
    let place = picker.named("Select the current day")?;
    let mut tints = Vec::new();
    for shape in flat(&picker.out.shapes) {
        let egui::Shape::Rect(shape) = shape else {
            continue;
        };
        let Some(brush) = shape.brush.as_ref() else {
            continue;
        };
        if !place.expand(1.0).contains_rect(shape.rect) {
            continue;
        }
        tints.push(shape.fill);
        let manager = picker.ctx.tex_manager();
        let uri = manager
            .read()
            .meta(brush.fill_texture_id)
            .map(|m| m.name.clone());
        let uri = uri.ok_or("the image's texture")?;
        let bytes = picker.ctx.try_load_bytes(&uri).map_err(|e| e.to_string())?;
        let egui::load::BytesPoll::Ready { bytes, .. } = bytes else {
            return Err(format!("{uri}: no bytes").into());
        };
        let svg = String::from_utf8_lossy(&bytes);
        assert!(!svg.contains("fill:#ffffff"), "{scheme:?}: {svg}");
        assert!(
            svg.contains("fill:currentColor"),
            "{scheme:?}: its own colours, {svg}"
        );
        assert!(
            svg.contains("ColorScheme-PositiveText"),
            "{scheme:?}: {svg}"
        );
        assert!(svg.contains(&rule), "{scheme:?}: {rule} in {svg}");
    }
    assert_eq!(tints, [egui::Color32::WHITE], "{scheme:?}: untinted");
    Ok(())
}

#[test]
fn the_month_and_year_take_calendar_title() -> TestResult {
    let theme = breeze();
    let picker = Picker::open(&theme, egui::Theme::Light, TODAY);
    let title = light(&theme).calendar.title;
    for name in ["December", "2026"] {
        let text = picker.text_in(picker.named(name)?)?;
        assert_eq!(text.galley.text(), name);
        let format = &text.galley.job.sections[0].format;
        assert_eq!(format.font_id.size, title.size_px, "{name}");
        assert_eq!(format.line_height, Some(title.line_height), "{name}");
    }
    Ok(())
}

#[test]
fn the_month_menu_and_the_year_field_set_the_date() -> TestResult {
    let mut picker = Picker::open(&breeze(), egui::Theme::Light, date(2027, 1, 31));
    picker.click_named("January")?;
    picker.click_named("February")?;
    assert_eq!(picker.chosen().as_deref(), Some("2027-02-28"));
    assert!(picker.named("June").is_err(), "the menu closed");

    picker.click_named("2027")?;
    assert!(picker.named("Select a year").is_ok(), "the field is open");
    picker.type_text("2028");
    picker.press(egui::Key::Enter);
    assert_eq!(picker.chosen().as_deref(), Some("2028-02-28"));

    // a year jiff does not hold leaves the field open; Escape leaves it alone
    picker.click_named("2028")?;
    picker.type_text("99999");
    picker.press(egui::Key::Enter);
    assert!(picker.named("Select a year").is_ok());
    picker.press(egui::Key::Escape);
    assert!(picker.named("Select a year").is_err());
    assert_eq!(picker.chosen().as_deref(), Some("2028-02-28"), "still open");

    // a second press on the button that opened them closes each
    for name in ["February", "2028"] {
        let at = picker.named(name)?.center();
        let before = picker.nodes().len();
        picker.click(at, |picker| picker);
        picker.rest(|picker| picker);
        assert!(picker.nodes().len() > before, "{name} opened");
        if name == "2028" {
            picker.click(at, |picker| picker);
            picker.rest(|picker| picker);
            assert_eq!(picker.nodes().len(), before, "{name} closed");
        } else {
            picker.press(egui::Key::Escape);
        }
    }
    assert!(picker.is_open());
    Ok(())
}

/// Escape with the focus in the calendar's date field closes the calendar, and in its year's
/// field the year's field, the date as it was: the field passes the key on (K264) to what it
/// stands in, which closes at it (K241 for the year's).
#[test]
fn escape_in_the_date_or_the_year_field_closes_what_it_stands_in() -> TestResult {
    let focused = |picker: &Picker| picker.ctx.memory(|m| m.focused().is_some());
    let mut picker = Picker::open(&breeze(), egui::Theme::Light, TODAY);
    picker.click_named("Date")?;
    picker.type_text("1");
    assert!(focused(&picker), "the date field has the focus");
    picker.press(egui::Key::Escape);
    assert!(!picker.is_open());
    assert_eq!(picker.date, TODAY);
    assert!(!picker.changed);

    let mut picker = Picker::open(&breeze(), egui::Theme::Light, TODAY);
    picker.click_named("2026")?;
    picker.type_text("2030");
    assert!(focused(&picker), "the year's field has the focus");
    picker.press(egui::Key::Escape);
    assert!(
        picker.named("Select a year").is_err(),
        "the year's field closed"
    );
    assert_eq!(picker.chosen().as_deref(), Some("2026-12-15"));
    assert!(!picker.changed);
    Ok(())
}

#[test]
fn a_second_press_and_a_press_outside_close_the_calendar() {
    let mut picker = Picker::open(&breeze(), egui::Theme::Light, TODAY);
    assert!(picker.is_open());
    let opener = picker.opener.center();
    picker.click(opener, |picker| picker);
    picker.rest(|picker| picker);
    assert!(!picker.is_open(), "the opener");
    picker.click(opener, |picker| picker);
    picker.rest(|picker| picker);
    assert!(picker.is_open());
    picker.click(egui::pos2(900.0, 700.0), |picker| picker);
    picker.rest(|picker| picker);
    assert!(!picker.is_open(), "outside");
}

/// KDE's week box (kde-more.md K1055): one entry an ISO week, from the week holding 1 January to
/// the one holding 31 December, each on the shown date's weekday; 53 in each year read, "Week 53*"
/// at the head of 2027 and "Week 1*" at the end of 2025.
#[test]
fn the_week_box_lists_the_iso_weeks_from_1_january_to_31_december() {
    let cases = [
        (date(2027, 6, 16), date(2026, 12, 30), date(2027, 12, 29)),
        (date(2025, 3, 3), date(2024, 12, 30), date(2025, 12, 29)),
        (date(2021, 1, 6), date(2020, 12, 30), date(2021, 12, 29)),
        (date(2020, 12, 31), date(2020, 1, 2), date(2020, 12, 31)),
    ];
    for (shown, first, last) in cases {
        let weeks = weeks_of(shown);
        assert_eq!(weeks.len(), 53, "{shown}");
        assert_eq!(weeks.first(), Some(&first), "{shown}");
        assert_eq!(weeks.last(), Some(&last), "{shown}");
        assert!(
            weeks.iter().all(|day| day.weekday() == shown.weekday()),
            "{shown}"
        );
        assert!(
            weeks.windows(2).all(|pair| match pair {
                [a, b] => a.iso_week_date().week() != b.iso_week_date().week(),
                _ => true,
            }),
            "{shown}: a week each"
        );
    }
    let ends = |shown: Date| {
        let weeks = weeks_of(shown);
        let year = |day: Option<&Date>| day.map(|day| day.iso_week_date().year());
        (year(weeks.first()), year(weeks.last()))
    };
    assert_eq!(
        ends(date(2027, 6, 16)),
        (Some(2026), Some(2027)),
        "Week 53*"
    );
    assert_eq!(ends(date(2025, 3, 3)), (Some(2025), Some(2026)), "Week 1*");
}

#[test]
fn the_bottom_row_sets_today_a_typed_date_and_a_week() -> TestResult {
    let mut picker = Picker::open(&breeze(), egui::Theme::Light, date(2021, 1, 6));
    // 1 January 2021 is in the 53rd week of 2020
    let week = picker.named("Select a week: Week 1")?;
    picker.click(week.center(), |picker| picker);
    picker.rest(|picker| picker);
    picker.click_named("Week 53*")?;
    assert_eq!(
        picker.chosen().as_deref(),
        Some("2020-12-30"),
        "its Wednesday"
    );
    let field = picker.named("Date")?;
    assert_eq!(picker.text_in(field)?.galley.text(), "2020-12-30");

    picker.click(field.center(), |picker| picker);
    picker.frame(
        egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            }],
            ..idle()
        },
        |picker| picker,
    );
    picker.type_text("no date");
    picker.press(egui::Key::Enter);
    assert!(
        picker.is_open(),
        "a text that does not read changes nothing"
    );
    assert_eq!(picker.date, date(2021, 1, 6));
    for _ in 0.."no date".len() {
        picker.press(egui::Key::Backspace);
    }
    picker.type_text("2022-03-04");
    picker.press(egui::Key::Enter);
    assert!(!picker.is_open());
    assert_eq!(picker.date, date(2022, 3, 4));
    Ok(())
}

/// Days that cannot be chosen: a press and Enter change nothing on them, and the calendar moves
/// over them.
#[test]
fn days_that_cannot_be_chosen_do_not_stop_the_calendar() -> TestResult {
    let only: Change = |picker| picker.choosable(|day| day.month() != 1);
    let ctx = installed_still(&breeze());
    let mut picker = Picker::of(ctx, TODAY, only);
    let next = picker.named("Next month")?.center();
    picker.click(next, only);
    picker.rest(only);
    assert_eq!(picker.chosen().as_deref(), Some("2027-01-15"));
    let (day, _) = picker.day(date(2027, 1, 20))?;
    picker.click(day.center(), only);
    picker.rest(only);
    picker.frame(pressed(egui::Key::Enter), only);
    picker.rest(only);
    assert!(picker.is_open());
    assert_eq!(picker.date, TODAY);
    let next = picker.named("Next month")?.center();
    picker.click(next, only);
    picker.rest(only);
    let (day, _) = picker.day(date(2027, 2, 2))?;
    picker.click(day.center(), only);
    assert_eq!(picker.date, date(2027, 2, 2));
    Ok(())
}

thread_local! {
    /// The context [`choosable_may_ask_the_context`]'s picker asks, a [`Change`] holding none.
    static ASKED: std::cell::RefCell<Option<egui::Context>> = const { std::cell::RefCell::new(None) };
}

/// The application's `choosable` may ask the context it draws in: Enter asks it for the day with
/// egui's input free. Asked from inside the input's closure, the key's pass never ended.
#[test]
fn choosable_may_ask_the_context() {
    let asks: Change = |picker| {
        picker.choosable(|day| {
            let asked = ASKED.with_borrow(|ctx| ctx.as_ref().map(|ctx| ctx.input(|i| i.time)));
            asked.is_some() && day != TODAY
        })
    };
    let ctx = installed_still(&breeze());
    ASKED.set(Some(ctx.clone()));
    let mut picker = Picker::of(ctx, TODAY, asks);
    picker.frame(pressed(egui::Key::Enter), asks);
    picker.rest(asks);
    assert!(picker.is_open(), "today cannot be chosen");
    picker.frame(pressed(egui::Key::ArrowDown), asks);
    picker.rest(asks);
    picker.frame(pressed(egui::Key::Enter), asks);
    picker.rest(asks);
    ASKED.set(None);
    assert!(!picker.is_open());
    assert_eq!(picker.date, date(2026, 12, 22));
}

/// A day that cannot be chosen keeps its text's colour, a Sunday's and another month's too, on
/// `calendar.refused_day_fill` in the chosen day's shape, under the pointer on the hovered one
/// (kde-more.md K236); a press leaves the calendar open and the date as it was. A theme that
/// states no such fill letters it as another month's day, on nothing.
#[test]
fn a_refused_day_keeps_its_text_on_the_stated_fill() -> TestResult {
    let only: Change = |picker| picker.choosable(|day| day.day() < 20);
    let home = native_theme_egui::to_color32;
    for scheme in SCHEMES {
        let theme = breeze();
        let r = resolved(&theme, scheme);
        let rest = home(r.calendar.refused_day_fill.ok_or("no fill")?);
        let over = home(r.calendar.refused_day_hover_fill.ok_or("no hovered fill")?);
        let holiday = home(r.calendar.holiday.ok_or("no holiday")?);
        let ctx = installed_still(&theme);
        ctx.set_theme(scheme);
        let mut picker = Picker::of(ctx, TODAY, only);
        let (chosen, _) = picker.day(TODAY)?;
        let (plain, _) = picker.day(date(2026, 12, 17))?;
        let (refused, _) = picker.day(date(2026, 12, 23))?;
        let (sunday, _) = picker.day(date(2026, 12, 20))?;
        let fills = |picker: &Picker, cell| -> Vec<_> {
            picker.lit_in(cell).into_iter().map(|(_, c)| c).collect()
        };
        assert_eq!(fills(&picker, refused), [rest], "{scheme:?}");
        assert_eq!(fills(&picker, plain), [], "{scheme:?}");
        assert_eq!(
            colour(&picker.text_in(refused)?),
            colour(&picker.text_in(plain)?)
        );
        assert_eq!(colour(&picker.text_in(sunday)?), holiday, "{scheme:?}");

        let shape = |picker: &Picker, cell: egui::Rect| {
            let lit = picker.lit_in(cell);
            lit.first().map(|(at, _)| at.translate(-cell.min.to_vec2()))
        };
        // a refused day in the chosen day's column, so that both cells stand at the same
        // fraction of a pixel across and their boxes, each laid on whole pixels
        // (`TessellationOptions::round_rects_to_pixels`), compare exactly across
        let (below, _) = picker.day(date(2026, 12, 29))?;
        assert_eq!(below.x_range(), chosen.x_range(), "the same column");
        let (want, is) = (shape(&picker, chosen), shape(&picker, below));
        let (want, is) = (want.ok_or("no highlight")?, is.ok_or("no fill")?);
        // both fills take the whole box: the refused one has no line, and kde-breeze's
        // highlight lays its line inside its fill; down the rows stand at different fractions
        // of a pixel, so an edge of one may lie a pixel from the other's there
        assert_eq!(is.x_range(), want.x_range(), "{scheme:?}");
        let pixel = 1.0 / picker.out.pixels_per_point;
        let down = |rect: egui::Rect, by: f32| rect.expand2(egui::vec2(0.0, by + pixel));
        assert!(down(is, 0.5).contains_rect(want), "{is:?} round {want:?}");
        assert!(down(want, 1.5).contains_rect(is), "{is:?} round {want:?}");

        picker.frame(moved(refused.center()), only);
        picker.rest(only);
        assert_eq!(fills(&picker, refused), [over], "{scheme:?}: hovered");
        picker.click(refused.center(), only);
        picker.rest(only);
        assert!(picker.is_open(), "{scheme:?}");
        assert_eq!(picker.date, TODAY, "{scheme:?}");
    }
    let bare = breeze().with_transform(|r| {
        r.calendar.refused_day_fill = None;
    });
    let r = light(&bare);
    let picker = Picker::of(installed_still(&bare), TODAY, only);
    let (refused, _) = picker.day(date(2026, 12, 23))?;
    assert_eq!(picker.lit_in(refused).len(), 0, "unstated");
    assert_eq!(
        Some(colour(&picker.text_in(refused)?)),
        native_theme_egui::text_color_of(&r.list.item_label(WidgetState::DISABLED))
    );
    Ok(())
}

/// Two pickers on one page, neither with a salt, open each a calendar of its own.
#[test]
fn two_pickers_on_one_page_keep_apart() {
    let ctx = installed_still(&breeze());
    let (mut a, mut b) = (date(2001, 1, 1), date(2002, 2, 2));
    let mut places = [egui::Rect::NOTHING; 2];
    let mut frame = |input: egui::RawInput| {
        let out = pass(&ctx, input, |ui| {
            ui.horizontal(|ui| {
                places[0] = ui.add(DatePickerButton::new(&mut a).today(TODAY)).rect;
                places[1] = ui.add(DatePickerButton::new(&mut b).today(TODAY)).rect;
            });
        });
        (out, places)
    };
    let (_, [_, second]) = frame(idle());
    let _ = frame(pointer(second.center(), true));
    let _ = frame(pointer(second.center(), false));
    let _ = frame(idle());
    let _ = frame(pressed(egui::Key::ArrowRight));
    let (out, _) = frame(idle());
    let update = out.platform_output.accesskit_update.unwrap();
    let grids: Vec<_> = update
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::accesskit::Role::Grid)
        .filter_map(|(_, node)| node.label().map(str::to_owned))
        .collect();
    assert_eq!(grids, ["2002-02-03"]);
}

/// With no atlas the calendar is drawn in egui's own style.
#[test]
fn without_an_atlas_the_calendar_still_works() -> TestResult {
    let mut picker = Picker::of(bare(), TODAY, |picker| picker);
    let (day, _) = picker.day(date(2026, 12, 24))?;
    picker.click(day.center(), |picker| picker);
    assert_eq!(picker.date, date(2026, 12, 24));
    Ok(())
}

/// The weeks' list opened with the pointer has the keys: they move its row and not the day behind
/// it, and Enter goes to its week.
#[test]
fn the_weeks_opened_by_the_pointer_have_the_keys() -> TestResult {
    let mut picker = Picker::open(&breeze(), egui::Theme::Light, TODAY);
    let week = picker.named("Select a week: Week 51")?;
    picker.click(week.center(), |picker| picker);
    picker.rest(|picker| picker);
    picker.press(egui::Key::ArrowDown);
    assert_eq!(picker.chosen().as_deref(), Some("2026-12-15"), "the list's");
    picker.press(egui::Key::Enter);
    assert!(picker.is_open());
    assert_eq!(picker.chosen().as_deref(), Some("2026-12-22"));
    picker.press(egui::Key::ArrowRight);
    assert_eq!(picker.chosen().as_deref(), Some("2026-12-23"), "the days'");
    Ok(())
}

/// A text half typed in the date's field is dropped as the focus leaves it.
#[test]
fn a_half_typed_date_is_dropped() -> TestResult {
    let mut picker = Picker::open(&breeze(), egui::Theme::Light, TODAY);
    let field = picker.named("Date")?;
    picker.click(field.center(), |picker| picker);
    picker.type_text("9");
    picker.rest(|picker| picker);
    assert_ne!(picker.text_in(field)?.galley.text(), "2026-12-15");
    picker.press(egui::Key::Tab);
    assert_eq!(picker.text_in(field)?.galley.text(), "2026-12-15");
    assert_eq!(picker.date, TODAY);
    Ok(())
}

/// A calendar left open with its page is closed when the page is shown again.
#[test]
fn a_calendar_does_not_outlive_its_page() {
    let mut picker = Picker::open(&breeze(), egui::Theme::Light, TODAY);
    assert!(picker.is_open());
    for _ in 0..2 {
        let _ = pass(&picker.ctx, idle(), |ui| {
            ui.label("Another page");
        });
    }
    picker.rest(|picker| picker);
    assert!(!picker.is_open());
}

/// kde-breeze with another font family: the core takes away the lengths it derived from Breeze's
/// faces (core round 8), the text field's text box and the calendar's least row; the calendar's
/// row is then its day's line and the list row's padding, the year field the text's line inside
/// the same frame, its text in the field, and a day is still taken.
#[test]
fn after_a_face_patch_the_calendar_keeps_its_own_lengths() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[typography]\nfont_family = \"Some Other Sans\"\n",
    );
    let r = light(&theme);
    assert_eq!(r.input.text_box_height, None, "the case");
    assert_eq!(r.calendar.cell_min_height, None, "the case");
    let mut picker = Picker::open(&theme, egui::Theme::Light, TODAY);
    let (cell, _) = picker.day(TODAY)?;
    let line = picker.text_in(cell)?.galley.size().y;
    let [top, _, bottom, _] = native_theme_egui::padding_of(&r.list.row(WidgetState::NONE));
    let row = line + top.ok_or("the row's top")? + bottom.ok_or("the row's bottom")?;
    assert!((cell.height() - row).abs() < 0.01, "{cell:?}, {row}");

    // the frame round the field's text box, as kde-breeze lays it unpatched
    let mut base = Picker::open(&breeze(), egui::Theme::Light, TODAY);
    base.click_named("2026")?;
    let boxed = light(&breeze())
        .input
        .text_box_height
        .ok_or("Breeze's text box")?;
    let frame = base.named("Select a year")?.height() - boxed;

    picker.click_named("2026")?;
    let field = picker.named("Select a year")?;
    let text = crate::text::line_height(&r.input.text(WidgetState::NONE)).ok_or("no line")?;
    assert!(
        (field.height() - text - frame).abs() < 0.01,
        "{field:?}: {text} and {frame}"
    );
    let shown = picker.text_in(field)?.visual_bounding_rect();
    assert!(field.contains_rect(shown), "{shown:?} in {field:?}");
    picker.press(egui::Key::Escape);

    let (day, _) = picker.day(date(2026, 12, 21))?;
    picker.click(day.center(), |picker| picker);
    assert_eq!(picker.date, date(2026, 12, 21));
    Ok(())
}

/// Under a theme that states no height of a calendar's rows it opens, moves and takes a day.
#[test]
fn under_adwaita_the_calendar_works() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    assert_eq!(light(&theme).calendar.cell_min_height, None, "the case");
    for scheme in SCHEMES {
        let mut picker = Picker::open(&theme, scheme, TODAY);
        picker.press(egui::Key::ArrowDown);
        picker.click_named("Next month")?;
        let (day, _) = picker.day(date(2027, 1, 20))?;
        assert!(day.is_finite() && day.width() > 0.0 && day.height() > 0.0);
        picker.click(day.center(), |picker| picker);
        assert_eq!(picker.date, date(2027, 1, 20));
    }
    Ok(())
}

/// The current day is the one in the zone `TZ` names, which jiff looks up in the system's
/// database: in Kiritimati (UTC+14) always a later one than in Pago Pago (UTC-11).
#[cfg(target_os = "linux")]
#[test]
fn today_is_the_day_in_the_systems_zone() -> TestResult {
    const CHILD: &str = "NATIVE_THEME_TEST_TODAY";
    const NAME: &str = "tests::date_picker::today_is_the_day_in_the_systems_zone";
    const SAID: &str = "today is ";
    if std::env::var_os(CHILD).is_some() {
        let today = crate::date_picker::today().ok_or("no day")?;
        println!("\n{SAID}{today}");
        return Ok(());
    }
    let day_in = |zone: &str| -> Result<Date, Box<dyn std::error::Error>> {
        let out = std::process::Command::new(std::env::current_exe()?)
            .args(["--exact", NAME, "--nocapture", "--test-threads=1"])
            .env(CHILD, "1")
            .env("TZ", zone)
            .output()?;
        let out = String::from_utf8(out.stdout)?;
        let said = out.lines().find_map(|line| line.strip_prefix(SAID));
        Ok(said.ok_or(out.as_str())?.parse()?)
    };
    let (east, west) = (day_in("Pacific/Kiritimati")?, day_in("Pacific/Pago_Pago")?);
    assert!(east > west, "{east} and {west}");
    Ok(())
}

/// The focus the keys gave the days: no ring on KDE, whose `KDateTable` draws none; elsewhere the
/// theme's, round the chosen day and not the month (windows-11 given `KDatePicker`'s keys, which it
/// does not state, and its ring at any focus: a press opened the calendar).
#[test]
fn the_focus_ring_goes_round_the_chosen_day() -> TestResult {
    use native_theme_egui::native_theme::Stroke;
    for (preset, ringed) in [(Preset::KdeBreeze, false), (Preset::Windows11, true)] {
        let theme = patched_theme(
            preset,
            "[widgets.calendar]\ninteraction = \"k_date_picker\"\n",
        )
        .with_transform(|r| r.focus_ring.trigger = None);
        let r = light(&theme);
        let Stroke::Uniform { width, .. } = r.focus_ring.stroke else {
            return Err(format!("{preset:?}: the ring is one line").into());
        };
        let line = egui::Stroke::new(width, native_theme_egui::focus_ring_color(&r));
        let mut picker = Picker::open(&theme, egui::Theme::Light, TODAY);
        picker.press(egui::Key::ArrowRight);
        assert_eq!(picker.chosen(), Some("2026-12-16".to_owned()), "{preset:?}");
        let (day, _) = picker.day(date(2026, 12, 16))?;
        let rings: Vec<_> = rects(&picker.out)
            .into_iter()
            .filter(|s| {
                s.stroke == line
                    && s.stroke_kind == egui::StrokeKind::Outside
                    && s.rect.center().y > picker.opener.bottom()
            })
            .map(|s| s.rect)
            .collect();
        if ringed {
            // the day's box in the middle of its cell where the theme states its size
            let [wide, high] = r.calendar.day(WidgetState::SELECTED).min_size;
            let size = egui::vec2(wide.unwrap_or(day.width()), high.unwrap_or(day.height()));
            let want = egui::Rect::from_center_size(day.center(), size);
            let want = want.expand(r.focus_ring.offset);
            let [ring] = rings[..] else {
                return Err(format!("{preset:?}: one ring, not {rings:?}").into());
            };
            let off = (ring.min - want.min).abs().max((ring.max - want.max).abs());
            assert!(off.max_elem() < 0.6, "{preset:?}: {ring:?}, not {want:?}");
        } else {
            assert_eq!(rings, [], "{preset:?}");
        }
    }
    Ok(())
}

/// Under kde-breeze, with every icon of the navigation and the button to today in the set, the
/// rows above and under the days are measured by the boxes their buttons and drop-down take,
/// each frame inside its margin (`toolbar.button(NONE).margin`, `button.body(NONE).margin`,
/// `combo_box.field(NONE).margin`): the row under the days runs from the days' one edge to the
/// other, the row above them stands in their middle, both ways. The icon theme is a fixture in a
/// child process.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_rows_are_measured_by_their_boxes() -> TestResult {
    use native_theme_egui::native_theme::icons::IconSet;
    use native_theme_test_fixtures::{Child, in_child, run, write_scalable_theme};
    const NAME: &str = "tests::date_picker::the_rows_are_measured_by_their_boxes";
    const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M0 0h16v16H0z"/></svg>"#;
    if in_child() {
        let theme = breeze().with_transform(|r| {
            r.icons.set = IconSet::Freedesktop;
            r.icons.theme = Some(std::sync::Arc::from("with-today"));
        });
        let r = light(&theme);
        let tool = crate::button::tool_margin(&r).map_err(|home| format!("{home} refused"))?;
        let push = crate::button::box_margin(&r, crate::button::ButtonKind::Push)
            .map_err(|home| format!("{home} refused"))?;
        let combo = crate::combo_box::field_margin(&r).map_err(|home| format!("{home} refused"))?;
        assert!(
            tool.sum().x > 0.0 && push.sum().x > 0.0 && combo.sum().x > 0.0,
            "the premise: margins {tool:?}, {push:?}, {combo:?}"
        );
        let widen = |rect: egui::Rect, margin: egui::Margin| {
            (
                rect.left() - f32::from(margin.left),
                rect.right() + f32::from(margin.right),
            )
        };
        let span = |a: (f32, f32), b: (f32, f32)| (a.0.min(b.0), a.1.max(b.1));
        let mut wrong = Vec::new();
        for rtl in [false, true] {
            let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
            let atlas = atlas_of(&theme, |c| {
                c.with_direction(direction)
                    .with_motion(native_theme_egui::native_theme::MotionPreference::Reduced)
            });
            let picker = Picker::of(installed_atlas(&atlas), TODAY, |picker| picker);
            let days = picker
                .nodes()
                .into_iter()
                .find(|(node, _)| node.role() == egui::accesskit::Role::Grid)
                .map(|(_, rect)| rect)
                .ok_or("no days")?;
            let weeks = picker
                .nodes()
                .into_iter()
                .find(|(node, _)| {
                    node.label()
                        .is_some_and(|label| label.starts_with("Select a week"))
                })
                .map(|(_, rect)| rect)
                .ok_or("no weeks")?;
            let bottom = span(
                widen(picker.named("Select the current day")?, push),
                widen(weeks, combo),
            );
            if (bottom.0 - days.left()).abs() > 0.01 || (bottom.1 - days.right()).abs() > 0.01 {
                wrong.push(format!(
                    "{rtl}: the row under the days {bottom:?}, the days {days:?}"
                ));
            }
            let top = span(
                widen(picker.named("Previous year")?, tool),
                widen(picker.named("Next year")?, tool),
            );
            let (before, after) = (top.0 - days.left(), days.right() - top.1);
            if (before - after).abs() > 0.01 || before < -0.01 {
                wrong.push(format!(
                    "{rtl}: the row above the days {top:?}, the days {days:?}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        return Ok(());
    }
    run(NAME, Child::kde("with-today"), |icons| {
        let named = [
            "arrow-left",
            "arrow-left-double",
            "arrow-right",
            "arrow-right-double",
            "go-jump-today",
        ]
        .map(|name| (name, ICON));
        write_scalable_theme(icons, "with-today", &named)
    })?;
    Ok(())
}

/// Under an icon set without the navigation's icons (Material names none of them), the steps
/// `back` and `on` named so are egui_extras' own text, `back` the text of the step back and `on`
/// of the step on from left to right, the two swapped from right to left; no theme value states
/// an arrow's size and pen for them, so nothing of another widget's is drawn there.
fn egui_extras_steps((back, on): (&str, &str), texts: (&str, &str)) -> TestResult {
    use native_theme_egui::native_theme::icons::IconSet;
    let theme = breeze().with_transform(|r| r.icons.set = IconSet::Material);
    for (direction, (to_back, to_on)) in [
        (Direction::Ltr, texts),
        (Direction::Rtl, (texts.1, texts.0)),
    ] {
        let atlas = atlas_of(&theme, |c| {
            c.with_direction(direction)
                .with_motion(native_theme_egui::native_theme::MotionPreference::Reduced)
        });
        let picker = Picker::of(installed_atlas(&atlas), TODAY, |picker| picker);
        for (name, want) in [(back, to_back), (on, to_on)] {
            let place = picker.named(name)?;
            let text = picker.text_in(place)?;
            assert_eq!(text.galley.text(), want, "{direction:?}: {name}");
            let drawn = flat(&picker.out.shapes).into_iter().any(|shape| {
                matches!(shape, egui::Shape::Path(_) | egui::Shape::Mesh(_))
                    && place.contains_rect(shape.visual_bounding_rect())
            });
            assert!(!drawn, "{direction:?}: {name} draws no arrow");
        }
    }
    Ok(())
}

/// Without the arrows' icons the month's steps are egui_extras' own, `<<` back and `>>` on
/// (egui_extras-0.38.0 `src/datepicker/popup.rs`), mirrored from right to left.
#[test]
fn without_the_arrows_icons_the_months_steps_are_egui_extras_own() -> TestResult {
    egui_extras_steps(("Previous month", "Next month"), ("<<", ">>"))
}

/// Without the arrows' icons the year's steps are egui_extras' own, `<<<` back and `>>>` on
/// (egui_extras-0.38.0 `src/datepicker/popup.rs`), mirrored from right to left.
#[test]
fn without_the_arrows_icons_the_years_steps_are_egui_extras_own() -> TestResult {
    egui_extras_steps(("Previous year", "Next year"), ("<<<", ">>>"))
}

/// The navigation's icons by name; a set without them leaves egui_extras' own steps for the
/// year and the month, and no button to today. The icon themes are fixtures in a child process.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn arrows_by_name_and_the_fallback_without_them() -> TestResult {
    use native_theme_egui::native_theme::icons::IconSet;
    use native_theme_test_fixtures::{Child, in_child, run, write_scalable_theme};
    const NAME: &str = "tests::date_picker::arrows_by_name_and_the_fallback_without_them";
    const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M0 0h16v16H0z"/></svg>"#;
    if in_child() {
        let has = |name: &str| -> Result<[bool; 3], Box<dyn std::error::Error>> {
            let name = std::sync::Arc::from(name);
            let theme = breeze().with_transform(move |r| {
                r.icons.set = IconSet::Freedesktop;
                r.icons.theme = Some(std::sync::Arc::clone(&name));
            });
            let picker = Picker::open(&theme, egui::Theme::Light, TODAY);
            picker.named("Previous month")?;
            picker.named("Next month")?;
            Ok([
                picker.named("Previous year").is_ok(),
                picker.named("Next year").is_ok(),
                picker.named("Select the current day").is_ok(),
            ])
        };
        assert_eq!(has("with-arrows")?, [true; 3]);
        assert_eq!(has("without-arrows")?, [true, true, false]);
        return Ok(());
    }
    run(NAME, Child::kde("with-arrows"), |icons| {
        let named = [
            "arrow-left",
            "arrow-left-double",
            "arrow-right",
            "arrow-right-double",
            "go-jump-today",
        ]
        .map(|name| (name, ICON));
        write_scalable_theme(icons, "with-arrows", &named)?;
        write_scalable_theme(icons, "without-arrows", &[("other", ICON)])
    })?;
    Ok(())
}
