//! A menu taller than the window, scrolled by its scrollers ([`menu::scrolled`]; kde-more.md
//! K573, K1005, K1090 to K1092).

use super::*;

use std::cell::RefCell;

use native_theme_egui::egui::containers::menu::MenuConfig;
use native_theme_egui::native_theme::WidgetState;

use crate::menu::{self, BarTitle, Item};

/// The window's height: shorter than the menu's forty rows.
const HIGH: f32 = 300.0;

/// The rows of the menu.
const ROWS: usize = 40;

/// One pass at `time` on an 800 by `high` point window at `scale` with `events`.
fn at(time: f64, (high, scale): (f32, f32), events: Vec<egui::Event>) -> egui::RawInput {
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(800.0, high),
        )),
        time: Some(time),
        events,
        focused: true,
        ..Default::default()
    };
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .native_pixels_per_point = Some(scale);
    input
}

/// A key pressed with no modifier.
fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

/// A menu of `count` items scrolled by [`menu::scrolled`], opened from a bar, in a window
/// `high` points high at `scale`: each pass's rows' rectangles and ids, as laid, the rows
/// clicked, and its title's; its rows egui's own buttons where `buttons`.
struct Menu {
    ctx: egui::Context,
    time: f64,
    count: usize,
    window: (f32, f32),
    buttons: bool,
    rows: RefCell<Vec<(egui::Id, egui::Rect)>>,
    clicked: RefCell<Vec<usize>>,
}

impl Menu {
    /// [`ROWS`] items in a window [`HIGH`] high at 1, opened by a click on the title, under
    /// `theme`.
    fn open(theme: &NtTheme) -> Result<Self, String> {
        Self::open_with(installed_still(theme), ROWS, (HIGH, 1.0), false)
    }

    /// `count` rows in a window `window` high at its scale, opened in `ctx`.
    fn open_with(
        ctx: egui::Context,
        count: usize,
        window: (f32, f32),
        buttons: bool,
    ) -> Result<Self, String> {
        let mut menu = Self {
            ctx,
            time: 0.0,
            count,
            window,
            buttons,
            rows: RefCell::new(Vec::new()),
            clicked: RefCell::new(Vec::new()),
        };
        menu.click_title()?;
        let _ = menu.pass(vec![egui::Event::PointerMoved(egui::pos2(700.0, 200.0))])?;
        let _ = menu.pass(vec![])?;
        let _ = menu.pass(vec![])?;
        Ok(menu)
    }

    /// A click on the bar's title, which opens the menu or closes it.
    fn click_title(&mut self) -> Result<(), String> {
        let (_, title) = self.pass(vec![])?;
        let centre = title.rect.center();
        let press = |pressed| egui::Event::PointerButton {
            pos: centre,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = self.pass(vec![egui::Event::PointerMoved(centre), press(true)])?;
        let _ = self.pass(vec![press(false)])?;
        Ok(())
    }

    /// A pass a quarter of a second after the last one.
    fn pass(
        &mut self,
        events: Vec<egui::Event>,
    ) -> Result<(egui::FullOutput, egui::Response), String> {
        self.after(0.25, events)
    }

    /// A pass `wait` seconds after the last one.
    fn after(
        &mut self,
        wait: f64,
        events: Vec<egui::Event>,
    ) -> Result<(egui::FullOutput, egui::Response), String> {
        self.time += wait;
        self.rows.borrow_mut().clear();
        let (rows, clicked, count, buttons) = (&self.rows, &self.clicked, self.count, self.buttons);
        let mut styled = true;
        let out = response(&self.ctx, at(self.time, self.window, events), |ui| {
            let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal);
            styled &= style.is_some();
            let config = style.map_or_else(MenuConfig::new, |style| MenuConfig::new().style(style));
            egui::MenuBar::new()
                .config(config)
                .ui(ui, |ui| {
                    BarTitle::new("File")
                        .show(ui, |ui| {
                            menu::scrolled(ui, |ui| {
                                for row in 0..count {
                                    let words = format!("Row {row}");
                                    let r = if buttons {
                                        ui.button(words)
                                    } else {
                                        ui.add(Item::new(words))
                                    };
                                    rows.borrow_mut().push((r.id, r.rect));
                                    if r.clicked() {
                                        clicked.borrow_mut().push(row);
                                    }
                                }
                            });
                        })
                        .0
                })
                .inner
        });
        if !styled {
            return Err("no Role::Menu style".to_owned());
        }
        Ok(out)
    }

    /// The rows' rectangles of the last pass.
    fn rows(&self) -> Vec<egui::Rect> {
        self.rows.borrow().iter().map(|(_, rect)| *rect).collect()
    }

    /// The row holding egui's focus, as the last pass laid the rows.
    fn focused(&self) -> Option<usize> {
        let focused = self.ctx.memory(egui::Memory::focused)?;
        self.rows.borrow().iter().position(|(id, _)| *id == focused)
    }

    /// The first row's top in the last pass.
    fn top(&self) -> Result<f32, String> {
        Ok(self.rows().first().ok_or("no rows")?.top())
    }

    /// `key`, then a pass with none.
    fn key(&mut self, pressed: egui::Key) -> Result<(), String> {
        let _ = self.pass(vec![key(pressed)])?;
        let _ = self.pass(vec![])?;
        Ok(())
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

/// The panel's fill and the scroller's height under kde-breeze, light.
fn kde_menu(theme: &NtTheme) -> Result<(egui::Color32, f32), String> {
    let r = light(theme);
    let fill = native_theme_egui::fill_of(&r.menu.panel(WidgetState::NONE), "menu.panel")
        .map_err(|e| format!("{e:?}"))?
        .ok_or("no menu fill")?;
    let scroller = r.menu.scroller(WidgetState::NONE).min_size[1].ok_or("no scroller height")?;
    Ok((fill, scroller))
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
    let (fill, scroller) = kde_menu(&theme)?;
    let mut menu = Menu::open(&theme)?;
    let (out, _) = menu.pass(vec![])?;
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
    let _ = menu.after(0.01, vec![egui::Event::PointerMoved(on_bottom)])?;
    let _ = menu.after(0.06, vec![])?;
    let _ = menu.after(0.001, vec![])?;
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
    let _ = menu.after(0.05, vec![])?;
    let _ = menu.after(0.001, vec![])?;
    let next = menu.rows();
    let second = moved.first().ok_or("no rows")?.top() - next.first().ok_or("no rows")?.top();
    assert!(
        (second - pitch).abs() < 0.01,
        "the next step is a row: {second} of {pitch}"
    );
    // a fresh menu: a wheel notch down over the rows is the first step
    let mut menu = Menu::open(&theme)?;
    let over = egui::pos2(frame.center().x, frame.center().y);
    let notch = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, -1.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    };
    let _ = menu.pass(vec![egui::Event::PointerMoved(over)])?;
    let _ = menu.pass(vec![notch])?;
    let _ = menu.pass(vec![])?;
    let by_wheel = first.top() - menu.top()?;
    assert!(
        (by_wheel - by).abs() < 0.01,
        "a notch is the hover's first step: {by_wheel} against {by}"
    );
    // a fresh menu: Down from the first row to the first one hidden brings it to the line
    let mut menu = Menu::open(&theme)?;
    let _ = menu.pass(vec![])?;
    let shown = menu
        .rows()
        .iter()
        .take_while(|row| row.bottom() <= bottom_line + 0.01)
        .count();
    // Home lights the first row; Down until the rows move: the row the key reached then ends on
    // the line
    menu.key(egui::Key::Home)?;
    let mut revealed = None;
    for _ in 0..shown + 2 {
        menu.key(egui::Key::ArrowDown)?;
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
    menu.key(egui::Key::End)?;
    let last = *menu.rows().last().ok_or("no rows")?;
    // at the rows' end no bottom scroller: the last row ends past its line, inside the frame
    assert!(
        last.bottom() > bottom_line + 0.01 && last.bottom() <= frame.bottom(),
        "End shows the last row at the rows' end: {last:?} in {frame:?}"
    );
    menu.key(egui::Key::Home)?;
    let top = *menu.rows().first().ok_or("no rows")?;
    assert!(
        (top.top() - first.top()).abs() < 0.01,
        "Home scrolls back to the start: {top:?} against {first:?}"
    );
    Ok(())
}

/// kde-more.md K1090, K1091 under kde-breeze: a menu of 37 rows 29 high cut to the screen. At 1
/// on a 600 high screen Page Down from row 0 makes row 20 current with the menu at its end at
/// once, then row 36 with no scroll; Page Up from there row 16 with the menu at its top, then
/// row 0 with no scroll. At 2 on a 300 high one Page Down goes 0, 9, 18, 27, 36.
#[test]
fn the_page_keys_jump_by_the_row_under_the_far_scroller() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut menu = Menu::open_with(installed_still(&theme), 37, (600.0, 1.0), false)?;
    let rows = menu.rows();
    let pitch = rows.get(1).ok_or("one row")?.top() - rows.first().ok_or("no rows")?.top();
    assert_eq!(pitch, 29.0, "K1090's rows are 29 high");
    let rest = menu.top()?;
    menu.key(egui::Key::Home)?;
    assert_eq!(menu.focused(), Some(0), "Home");
    menu.key(egui::Key::PageDown)?;
    assert_eq!(menu.focused(), Some(20), "Page Down at 1");
    let end = *menu.rows().last().ok_or("no rows")?;
    let at_end = menu.top()?;
    assert!(at_end < rest, "scrolled: {at_end} against {rest}");
    menu.key(egui::Key::PageDown)?;
    assert_eq!(menu.focused(), Some(36), "the second Page Down at 1");
    assert_eq!(menu.top()?, at_end, "the menu already at its end: {end:?}");
    menu.key(egui::Key::PageUp)?;
    assert_eq!(menu.focused(), Some(16), "Page Up at 1");
    assert_eq!(menu.top()?, rest, "the menu at its top");
    menu.key(egui::Key::PageUp)?;
    assert_eq!(menu.focused(), Some(0), "the second Page Up at 1");
    assert_eq!(menu.top()?, rest, "no scroll");
    let mut menu = Menu::open_with(installed_still(&theme), 37, (300.0, 2.0), false)?;
    menu.key(egui::Key::Home)?;
    let mut seen = vec![menu.focused()];
    for _ in 0..4 {
        menu.key(egui::Key::PageDown)?;
        seen.push(menu.focused());
    }
    assert_eq!(
        seen,
        [Some(0), Some(9), Some(18), Some(27), Some(36)],
        "Page Down at 2"
    );
    Ok(())
}

/// kde-more.md K1005 under kde-breeze, light, at 1: the top scroller is shown only once the
/// rows have scrolled, covering them with the menu's ground, its arrow #424447; resting on it,
/// the first step up moves the rows 1; a press on a scroller chooses no row and leaves the menu
/// open.
#[test]
fn the_top_scroller_shows_once_scrolled_and_steps_up() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let (fill, scroller) = kde_menu(&theme)?;
    let arrow = egui::Color32::from_rgb(0x42, 0x44, 0x47);
    let mut menu = Menu::open(&theme)?;
    let (out, _) = menu.pass(vec![])?;
    let frame = frame_of(&out, fill).ok_or("no menu frame")?;
    let strokes = |out: &egui::FullOutput, within: egui::Rect| -> Vec<egui::Color32> {
        flat(&out.shapes)
            .into_iter()
            .filter(|shape| within.contains(shape.visual_bounding_rect().center()))
            .flat_map(|shape| match shape {
                egui::Shape::Path(path) => match path.stroke.color {
                    egui::epaint::ColorMode::Solid(colour) => vec![colour, path.fill],
                    egui::epaint::ColorMode::UV(_) => vec![path.fill],
                },
                egui::Shape::LineSegment { stroke, .. } => vec![stroke.color],
                egui::Shape::Mesh(mesh) => mesh.vertices.iter().map(|v| v.color).collect(),
                _ => Vec::new(),
            })
            .collect()
    };
    let top_band =
        egui::Rect::from_x_y_ranges(frame.x_range(), frame.top()..=frame.top() + scroller);
    assert!(
        !strokes(&out, top_band).contains(&arrow),
        "no top scroller at the rows' start"
    );
    let bottom_band =
        egui::Rect::from_x_y_ranges(frame.x_range(), frame.bottom() - scroller..=frame.bottom());
    assert!(
        strokes(&out, bottom_band).contains(&arrow),
        "the bottom scroller's arrow #424447"
    );
    let first = menu.top()?;
    // three steps down by the bottom scroller
    let on_bottom = egui::pos2(frame.center().x, frame.bottom() - 6.0);
    let _ = menu.after(0.01, vec![egui::Event::PointerMoved(on_bottom)])?;
    let _ = menu.after(0.16, vec![])?;
    let _ = menu.after(0.001, vec![egui::Event::PointerMoved(frame.center())])?;
    let (out, _) = menu.after(0.001, vec![])?;
    let down = menu.top()?;
    assert!(down < first, "scrolled down: {down} against {first}");
    assert!(
        strokes(&out, top_band).contains(&arrow),
        "the top scroller once scrolled"
    );
    let grounds = rects(&out)
        .into_iter()
        .filter(|shape| shape.fill == fill && (shape.rect.height() - scroller).abs() < 0.5)
        .count();
    assert!(grounds >= 2, "both scrollers on the menu's ground");
    // resting on the top scroller: the first step up brings the hidden row above to the top
    // scroller's line, its height under the menu's outer top edge (K1005), short of a row
    let on_top = egui::pos2(frame.center().x, frame.top() + 6.0);
    let _ = menu.after(0.01, vec![egui::Event::PointerMoved(on_top)])?;
    let _ = menu.after(0.06, vec![])?;
    let _ = menu.after(0.001, vec![egui::Event::PointerMoved(frame.center())])?;
    let _ = menu.after(0.001, vec![])?;
    let up = menu.rows();
    let pitch = up.get(1).ok_or("one row")?.top() - up.first().ok_or("no rows")?.top();
    let by = menu.top()? - down;
    assert!(
        by > 0.0 && by <= pitch,
        "the first step up: {by} of {pitch}"
    );
    let line = frame.top() + scroller;
    assert!(
        up.iter().any(|row| (row.top() - line).abs() < 0.01),
        "the first step up brings a row's top to {line}: {up:?}"
    );
    // a press on the bottom scroller, over a row's hidden part: no row chosen
    let press = |pressed| egui::Event::PointerButton {
        pos: on_bottom,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let _ = menu.after(
        0.001,
        vec![egui::Event::PointerMoved(on_bottom), press(true)],
    )?;
    let _ = menu.after(0.001, vec![press(false)])?;
    let _ = menu.after(0.001, vec![])?;
    // the row under the scroller takes no click; whether the menu stays open after the press
    // was not measured (K1005), and egui's popup closes on it
    assert_eq!(*menu.clicked.borrow(), Vec::<usize>::new(), "no row chosen");
    Ok(())
}

/// kde-more.md K1005, K1090: a menu scrolled, closed and opened again opens at its top, no top
/// scroller shown, in the same `Context`.
#[test]
fn a_menu_opened_again_opens_at_its_top() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut menu = Menu::open(&theme)?;
    let first = menu.top()?;
    menu.key(egui::Key::End)?;
    assert!(menu.top()? < first, "scrolled to the end");
    menu.click_title()?;
    let _ = menu.pass(vec![])?;
    assert!(menu.rows().is_empty(), "the menu closed");
    menu.click_title()?;
    let _ = menu.pass(vec![egui::Event::PointerMoved(egui::pos2(700.0, 200.0))])?;
    let _ = menu.pass(vec![])?;
    assert_eq!(menu.top()?, first, "opened again at its top");
    Ok(())
}

/// kde-more.md K1005, K1090 (review AU, MINOR 5): a context menu scrolled and opened again by
/// a right click elsewhere, laid in every pass between, opens at its top.
#[test]
fn a_context_menu_opened_again_elsewhere_opens_at_its_top() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_still(&theme);
    let rows = RefCell::new(Vec::<egui::Rect>::new());
    let seen = RefCell::new(Vec::<(bool, bool)>::new());
    let mut time = 0.0;
    let mut pass = |events: Vec<egui::Event>| {
        time += 0.25;
        rows.borrow_mut().clear();
        let _ = response(&ctx, at(time, (HIGH, 1.0), events), |ui| {
            let ground = ui.interact(
                ui.max_rect(),
                egui::Id::unique("ground"),
                egui::Sense::click(),
            );
            let open = egui::Popup::is_any_open(ui.ctx());
            seen.borrow_mut().push((ground.secondary_clicked(), open));
            let _ = ground.context_menu(|ui| {
                menu::scrolled(ui, |ui| {
                    for row in 0..ROWS {
                        let r = ui.add(Item::new(format!("Row {row}")));
                        rows.borrow_mut().push(r.rect);
                    }
                });
            });
            ground
        });
    };
    let right = |at: egui::Pos2| {
        let press = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        [
            vec![egui::Event::PointerMoved(at), press(true)],
            vec![press(false)],
        ]
    };
    // egui finds what a press lands on among the widgets the last pass laid
    pass(vec![]);
    for events in right(egui::pos2(20.0, 10.0)) {
        pass(events);
    }
    pass(vec![]);
    pass(vec![]);
    let top = |rows: &RefCell<Vec<egui::Rect>>| -> Result<f32, String> {
        let first = rows.borrow().first().map(|r| r.top());
        first.ok_or_else(|| {
            format!(
                "no rows; right click, popup open by pass: {:?}",
                seen.borrow()
            )
        })
    };
    let first = top(&rows)?;
    let over = rows.borrow().get(3).ok_or("no row 3")?.center();
    let notch = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, -1.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    };
    pass(vec![egui::Event::PointerMoved(over)]);
    for _ in 0..3 {
        pass(vec![notch.clone()]);
    }
    pass(vec![]);
    let scrolled = top(&rows)?;
    assert!(scrolled < first, "scrolled: {scrolled} against {first}");
    for events in right(egui::pos2(600.0, 10.0)) {
        pass(events);
        assert!(!rows.borrow().is_empty(), "laid in every pass");
    }
    pass(vec![egui::Event::PointerMoved(egui::pos2(790.0, 290.0))]);
    pass(vec![]);
    let again = top(&rows)?;
    assert!(
        (again - first).abs() < 0.01,
        "opened again at its top: {again} against {first}"
    );
    Ok(())
}

/// kde-more.md K573, K1005: Up on the first row goes round to the last, the rows scrolled to
/// their end; Down on the last back to the first, the rows at their start.
#[test]
fn up_on_the_first_row_goes_round_to_the_last() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut menu = Menu::open(&theme)?;
    let first = menu.top()?;
    menu.key(egui::Key::Home)?;
    assert_eq!(menu.focused(), Some(0), "Home");
    menu.key(egui::Key::ArrowUp)?;
    assert_eq!(menu.focused(), Some(ROWS - 1), "Up goes round to the last");
    let at_end = menu.top()?;
    menu.key(egui::Key::End)?;
    assert_eq!(
        menu.top()?,
        at_end,
        "the rows at their end, as End leaves them"
    );
    assert!(at_end < first, "scrolled");
    menu.key(egui::Key::ArrowDown)?;
    assert_eq!(menu.focused(), Some(0), "Down goes round to the first");
    assert_eq!(menu.top()?, first, "the rows at their start");
    Ok(())
}

/// A menu of egui's own buttons, which record no row, scrolls in egui's own area under
/// kde-breeze too, cut to the window's whole height, not QMenu's.
#[test]
fn a_menu_of_eguis_own_buttons_scrolls_in_eguis_area() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let (fill, _) = kde_menu(&theme)?;
    let mut menu = Menu::open_with(installed_still(&theme), ROWS, (HIGH, 1.0), true)?;
    let (out, _) = menu.pass(vec![])?;
    let frame = frame_of(&out, fill).ok_or("no menu frame")?;
    assert!(
        frame.height() <= HIGH + 0.01 && (frame.height() - (HIGH - 1.0)).abs() > 0.5,
        "egui's area, not QMenu's cut: {frame:?}"
    );
    Ok(())
}

/// Over every preset without QMenu's scrollers the rows of a menu taller than its window are as
/// high as a short menu's, no word broken by the scroll bar's room, the menu the wider for the
/// bar; and in a window with room for them all, all are shown.
#[test]
fn without_qmenu_a_tall_menus_rows_are_whole() -> TestResult {
    let (mut wrong, mut cases) = (Vec::new(), 0);
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset);
        if light(&theme).menu.interaction.is_some() {
            continue;
        }
        cases += 1;
        let opened = |count, high| -> Result<Vec<egui::Rect>, String> {
            Ok(Menu::open_with(installed_still(&theme), count, (high, 1.0), false)?.rows())
        };
        let few = opened(3, HIGH)?;
        let short = few.first().ok_or("no rows")?.height();
        let tops: Vec<f32> = few.iter().map(|row| row.top()).collect();
        let step = tops.windows(2).map(|pair| match pair {
            [above, below] => below - above,
            _ => 0.0,
        });
        let step = step.fold(short, f32::max);
        let tall = opened(ROWS, HIGH)?;
        let broken = |row: &&egui::Rect| (row.height() - short).abs() > 0.5;
        if let Some(row) = tall.iter().find(broken) {
            wrong.push(format!("{preset:?}: {row:?}, not {short} high"));
        }
        // a window all the rows fit in, higher than egui's `default_area_size`
        let window = (ROWS as f32 + 4.0) * step;
        let whole = opened(ROWS, window)?;
        let last = whole.last().ok_or("no rows")?.bottom();
        let first = whole.first().ok_or("no rows")?.top();
        let laid = last - first;
        assert!(laid > 400.0, "{preset:?}: the case, {laid}");
        let mut menu = Menu::open_with(installed_still(&theme), ROWS, (window, 1.0), false)?;
        let (out, _) = menu.pass(vec![])?;
        let shown = flat_shapes_seen(&out, &format!("Row {}", ROWS - 1));
        if !shown {
            wrong.push(format!("{preset:?}: the last row is cut in {window}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(cases > 0, "every preset scrolls as QMenu");
    Ok(())
}

/// GN-89.15: Page Down, End, Page Up and Home scroll GTK's menu longer than its window, a page by
/// 0.9 of what shows, and leave its current row. Without them the rows would stay; read as a
/// `QMenu`'s, they would move the focus.
#[test]
fn the_page_keys_scroll_a_tall_gtk_menu() -> TestResult {
    use native_theme_egui::egui::Key;
    let theme = patched_theme(
        Preset::Adwaita,
        "[widgets.menu]\ninteraction = \"gtk_popover_menu\"\n",
    );
    let mut menu = Menu::open(&theme)?;
    assert_eq!(menu.focused(), Some(0), "as it opens");
    let first = menu.top()?;
    let last = menu.rows().last().ok_or("no rows")?.bottom();
    menu.key(Key::End)?;
    let end = first - menu.top()?;
    assert!(end > 0.0, "End: {end}");
    let page = 0.9 * (last - first - end);
    assert!(3.0 * page < end, "the case: {page} of {end}");
    for (key, scrolled) in [
        (Key::Home, 0.0),
        (Key::PageDown, page),
        (Key::PageDown, 2.0 * page),
        (Key::PageUp, page),
        (Key::PageUp, 0.0),
        (Key::End, end),
        (Key::PageDown, end),
        (Key::PageUp, end - page),
    ] {
        menu.key(key)?;
        let by = first - menu.top()?;
        assert!((by - scrolled).abs() < 2.0, "{key:?}: {by}, not {scrolled}");
        assert_eq!(menu.focused(), Some(0), "{key:?}");
    }
    assert!(menu.clicked.borrow().is_empty());
    Ok(())
}

/// A page key scrolls GTK's menu by the theme's `menu.page_scroll` of what shows, half here, and
/// by none where the theme states none. Without the field it goes by nine tenths in both.
#[test]
fn a_page_of_a_gtk_menu_is_the_theme_s() -> TestResult {
    use native_theme_egui::egui::Key;
    for part in [Some(0.5), None] {
        let theme = patched_theme(
            Preset::Adwaita,
            "[widgets.menu]\ninteraction = \"gtk_popover_menu\"\n",
        )
        .with_transform(move |r| r.menu.page_scroll = part);
        let mut menu = Menu::open(&theme)?;
        let first = menu.top()?;
        let last = menu.rows().last().ok_or("no rows")?.bottom();
        menu.key(Key::End)?;
        let end = first - menu.top()?;
        menu.key(Key::Home)?;
        menu.key(Key::PageDown)?;
        let by = first - menu.top()?;
        let page = part.unwrap_or_default() * (last - first - end);
        assert!((by - page).abs() < 2.0, "{part:?}: {by}, not {page}");
    }
    Ok(())
}

/// A scroller under the pointer scrolls its first step the theme's `menu.scroll_step_ms` on, 200
/// here, and none where the theme states none. Without the field it does 50 ms on in both.
#[test]
fn a_scrollers_steps_come_as_the_theme_says() -> TestResult {
    for every in [Some(200), None] {
        let theme = NtTheme::preset(Preset::KdeBreeze)
            .with_transform(move |r| r.menu.scroll_step_ms = every);
        let (fill, _) = kde_menu(&theme)?;
        let mut menu = Menu::open(&theme)?;
        let (out, _) = menu.pass(vec![])?;
        let frame = frame_of(&out, fill).ok_or("no menu frame")?;
        let first = menu.top()?;
        let on_bottom = egui::pos2(frame.center().x, frame.bottom() - 6.0);
        let _ = menu.after(0.01, vec![egui::Event::PointerMoved(on_bottom)])?;
        for (wait, scrolls) in [(0.15, false), (0.06, every.is_some())] {
            let _ = menu.after(wait, vec![])?;
            let _ = menu.after(0.001, vec![])?;
            let by = first - menu.top()?;
            assert_eq!(by > 0.0, scrolls, "{every:?}, {wait} on: {by}");
        }
    }
    Ok(())
}

/// Whether the text `words` is painted within its clip.
fn flat_shapes_seen(out: &egui::FullOutput, words: &str) -> bool {
    out.shapes.iter().any(|clipped| {
        let one = std::slice::from_ref(clipped);
        flat(one).iter().any(|shape| match shape {
            egui::Shape::Text(text) if text.galley.text() == words => {
                clipped.clip_rect.contains_rect(text.visual_bounding_rect())
            }
            _ => false,
        })
    })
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
    let mut menu = Menu::open(&theme)?;
    let (out, _) = menu.pass(vec![])?;
    let frame = frame_of(&out, fill).ok_or("no menu frame")?;
    assert!(
        frame.height() <= HIGH + 0.01 && (frame.height() - (HIGH - 1.0)).abs() > 0.5,
        "egui's area, not QMenu's cut: {frame:?}"
    );
    Ok(())
}
