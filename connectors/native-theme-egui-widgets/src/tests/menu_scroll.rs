//! A menu taller than the window, scrolled by its scrollers ([`menu::scrolled`]; kde-more.md
//! K1005, K1090, K1092).

use super::*;

use std::cell::RefCell;

use native_theme_egui::egui::containers::menu::MenuConfig;
use native_theme_egui::native_theme::WidgetState;

use crate::menu::{self, BarTitle, Item};

/// The window's height: shorter than the menu's forty rows.
const HIGH: f32 = 300.0;

/// The rows of the menu.
const ROWS: usize = 40;

/// One pass at `time` on an 800 by [`HIGH`] point window with `events`.
fn at(time: f64, events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(800.0, HIGH),
        )),
        time: Some(time),
        events,
        focused: true,
        ..Default::default()
    }
}

/// A menu of [`ROWS`] items scrolled by [`menu::scrolled`], opened from a bar: each pass's rows'
/// rectangles, as laid, and its title's.
struct Menu {
    ctx: egui::Context,
    time: f64,
    rows: RefCell<Vec<egui::Rect>>,
}

impl Menu {
    /// Opened by a click on the title, under `theme`.
    fn open(theme: &NtTheme) -> Self {
        let menu = Self {
            ctx: installed_still(theme),
            time: 0.0,
            rows: RefCell::new(Vec::new()),
        };
        let mut menu = menu;
        let (_, title) = menu.pass(vec![]);
        let centre = title.rect.center();
        let press = |pressed| egui::Event::PointerButton {
            pos: centre,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = menu.pass(vec![egui::Event::PointerMoved(centre), press(true)]);
        let _ = menu.pass(vec![press(false)]);
        let _ = menu.pass(vec![egui::Event::PointerMoved(egui::pos2(700.0, 200.0))]);
        let _ = menu.pass(vec![]);
        let _ = menu.pass(vec![]);
        menu
    }

    /// A pass a quarter of a second after the last one.
    fn pass(&mut self, events: Vec<egui::Event>) -> (egui::FullOutput, egui::Response) {
        self.after(0.25, events)
    }

    /// A pass `wait` seconds after the last one.
    fn after(&mut self, wait: f64, events: Vec<egui::Event>) -> (egui::FullOutput, egui::Response) {
        self.time += wait;
        self.rows.borrow_mut().clear();
        let rows = &self.rows;
        response(&self.ctx, at(self.time, events), |ui| {
            let style =
                native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
            egui::MenuBar::new()
                .config(MenuConfig::new().style(style))
                .ui(ui, |ui| {
                    BarTitle::new("File")
                        .show(ui, |ui| {
                            menu::scrolled(ui, |ui| {
                                for row in 0..ROWS {
                                    let r = ui.add(Item::new(format!("Row {row}")));
                                    rows.borrow_mut().push(r.rect);
                                }
                            });
                        })
                        .0
                })
                .inner
        })
    }

    /// The rows' rectangles of the last pass.
    fn rows(&self) -> Vec<egui::Rect> {
        self.rows.borrow().clone()
    }
}

/// The menu's frame of a pass: the largest rectangle filled `fill`.
fn frame_of(out: &egui::FullOutput, fill: egui::Color32) -> Option<egui::Rect> {
    rects(out)
        .into_iter()
        .filter(|s| s.fill == fill)
        .map(|s| s.rect)
        .max_by(|a, b| a.area().total_cmp(&b.area()))
}

/// kde-more.md K1005, K1092 under kde-breeze at 1 (`menu.scroller` 10 high, the panel's margin
/// 4): a menu of forty rows in a window 300 high is cut to 299, the rows scroll with no bar; the
/// pointer resting on the bottom scroller scrolls a step 50 ms on, the first bringing the next
/// hidden row's bottom to 10 above the menu's bottom edge, the next one row on; a wheel notch
/// scrolls a step; Down past the last row shown brings it to that line; End to the last row at
/// the rows' end, Home back to the first at their start.
#[test]
fn a_menu_taller_than_its_window_scrolls_by_its_scrollers_as_qmenu() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let fill = native_theme_egui::fill_of(&r.menu.panel(WidgetState::NONE), "menu.panel")
        .map_err(|e| format!("{e:?}"))?
        .ok_or("no menu fill")?;
    let scroller = r.menu.scroller(WidgetState::NONE).min_size[1].ok_or("no scroller height")?;
    let mut menu = Menu::open(&theme);
    let (out, _) = menu.pass(vec![]);
    let frame = frame_of(&out, fill).ok_or("no menu frame")?;
    assert!(
        (frame.height() - (HIGH - 1.0)).abs() < 0.01,
        "the menu cut to the window, less one: {frame:?}"
    );
    let rows = menu.rows();
    let first = *rows.first().ok_or("no rows")?;
    let pitch = rows.get(1).ok_or("one row")?.top() - first.top();
    let bottom_line = frame.bottom() - scroller;
    // the pointer on the bottom scroller: nothing at once, a step 50 ms on
    let on_bottom = egui::pos2(frame.center().x, frame.bottom() - 6.0);
    let _ = menu.after(0.01, vec![egui::Event::PointerMoved(on_bottom)]);
    let _ = menu.after(0.06, vec![]);
    let _ = menu.after(0.001, vec![]);
    let moved = menu.rows();
    let by = first.top() - moved.first().ok_or("no rows")?.top();
    assert!(by > 0.0, "the hover scrolled nothing");
    assert!(
        moved
            .iter()
            .any(|row| (row.bottom() - bottom_line).abs() < 0.01),
        "the first step brings a row's bottom to {bottom_line}: {moved:?}"
    );
    assert!(
        by < pitch,
        "the first step is short of a row: {by} of {pitch}"
    );
    let _ = menu.after(0.05, vec![]);
    let _ = menu.after(0.001, vec![]);
    let next = menu.rows();
    let second = moved.first().ok_or("no rows")?.top() - next.first().ok_or("no rows")?.top();
    assert!(
        (second - pitch).abs() < 0.01,
        "the next step is a row: {second} of {pitch}"
    );
    // a fresh menu: a wheel notch down over the rows is the first step
    let mut menu = Menu::open(&theme);
    let over = egui::pos2(frame.center().x, frame.center().y);
    let notch = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, -1.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    };
    let _ = menu.pass(vec![egui::Event::PointerMoved(over)]);
    let _ = menu.pass(vec![notch]);
    let _ = menu.pass(vec![]);
    let wheeled = menu.rows();
    let by_wheel = first.top() - wheeled.first().ok_or("no rows")?.top();
    assert!(
        (by_wheel - by).abs() < 0.01,
        "a notch is the hover's first step: {by_wheel} against {by}"
    );
    // a fresh menu: Down from the first row to the first one hidden brings it to the line
    let mut menu = Menu::open(&theme);
    let _ = menu.pass(vec![]);
    let shown = menu
        .rows()
        .iter()
        .take_while(|row| row.bottom() <= bottom_line + 0.01)
        .count();
    let key = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    // Home lights the first row; Down until the rows move: the row the key reached then ends on
    // the line
    let _ = menu.pass(vec![key(egui::Key::Home)]);
    let _ = menu.pass(vec![]);
    let mut revealed = None;
    for _ in 0..shown + 2 {
        let _ = menu.pass(vec![key(egui::Key::ArrowDown)]);
        let _ = menu.pass(vec![]);
        let rows = menu.rows();
        if rows
            .first()
            .is_some_and(|row| (row.top() - first.top()).abs() > 0.01)
        {
            revealed = Some(rows);
            break;
        }
    }
    let revealed = revealed.ok_or("Down never scrolled the rows")?;
    assert!(
        revealed
            .iter()
            .any(|row| (row.bottom() - bottom_line).abs() < 0.01),
        "Down brings the row it reaches to {bottom_line}: {revealed:?}"
    );
    // End: the rows at their end; Home: at their start
    let _ = menu.pass(vec![key(egui::Key::End)]);
    let _ = menu.pass(vec![]);
    let last = *menu.rows().last().ok_or("no rows")?;
    // at the rows' end no bottom scroller: the last row ends past its line, inside the frame
    assert!(
        last.bottom() > bottom_line + 0.01 && last.bottom() <= frame.bottom(),
        "End shows the last row at the rows' end: {last:?} in {frame:?}"
    );
    let _ = menu.pass(vec![key(egui::Key::Home)]);
    let _ = menu.pass(vec![]);
    let top = *menu.rows().first().ok_or("no rows")?;
    assert!(
        (top.top() - first.top()).abs() < 0.01,
        "Home scrolls back to the start: {top:?} against {first:?}"
    );
    Ok(())
}

/// Where the theme states no `menu.interaction` `QMenu` (adwaita), a menu taller than its
/// window scrolls in egui's own area, cut to the window's whole height.
#[test]
fn without_qmenu_a_tall_menu_scrolls_in_eguis_area() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    let r = light(&theme);
    let fill = native_theme_egui::fill_of(&r.menu.panel(WidgetState::NONE), "menu.panel")
        .map_err(|e| format!("{e:?}"))?
        .ok_or("no menu fill")?;
    let mut menu = Menu::open(&theme);
    let (out, _) = menu.pass(vec![]);
    let frame = frame_of(&out, fill).ok_or("no menu frame")?;
    assert!(
        frame.height() <= HIGH + 0.01 && (frame.height() - (HIGH - 1.0)).abs() > 0.5,
        "egui's area, not QMenu's cut: {frame:?}"
    );
    Ok(())
}
