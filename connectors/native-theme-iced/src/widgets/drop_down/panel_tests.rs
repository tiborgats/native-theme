//! The corners of the open list's panel and those of its rows, apart.

use iced_core::keyboard::{self, key};
use native_theme::{
    ComboBoxRule, Corners, MenuRule, Paint, PartPatch, Preset, Theme, ThemeContext, ThemePatch,
};

use super::tests::{SIZE, field, framed, key_event, list, press, px, send, shot};
use super::*;
use crate::widgets::text_field::tests::Window;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// `preset`, light, with `menu` laid over its menu.
fn with_menu(preset: Preset, menu: MenuRule) -> ResolvedTheme {
    Theme::preset(preset)
        .with_patch(ThemePatch::new().menu(menu))
        .resolve(&ThemeContext::light())
}

/// A menu that states no corners opens the list in the popover's, whose line
/// it takes, and its rows keep none of their own: they are rounded where
/// they meet the panel's. Without the popover's corners the list was square
/// inside a popover's line.
#[test]
fn a_list_without_corners_takes_the_popovers() -> TestResult {
    let r = Theme::preset(Preset::Ios13).resolve(&ThemeContext::light());
    let menu = r.menu.panel(WidgetState::NONE);
    assert!(!menu.stated.contains(PartStated::CORNERS));
    let popover = crate::radius_of(&r.popover.panel).ok_or("no popover corners")?;
    assert!(popover > 0.0);
    let list = drop_down_look(&r)?.list;
    assert_eq!(list.panel.radii(), [popover; 4]);
    assert_eq!(list.inner_radius, popover - list.line);
    assert!(list.rows.iter().all(|row| !row.corners));
    Ok(())
}

/// A menu that states its panel's corners opens the list in them, and one
/// that states a row's has the rows in those: two radii. Without the two
/// apart one of them would be drawn in both places.
#[test]
fn a_lists_row_and_its_panel_are_rounded_apart() -> TestResult {
    let menu = MenuRule::new()
        .panel(PartPatch::new().corners(Corners::uniform(9.0)))
        .item(PartPatch::new().corners(Corners::uniform(4.0)));
    let r = with_menu(Preset::Ios13, menu);
    let list = drop_down_look(&r)?.list;
    assert_eq!(list.panel.radii(), [9.0; 4]);
    let item = r.menu.item(WidgetState::HOVER);
    let row = RowLook::of(
        &item,
        "menu.item(HOVER)",
        Some(&r.menu.item_label(WidgetState::HOVER)),
    )?;
    assert_eq!(crate::radius_of(&item), Some(4.0));
    assert_eq!(list.rows.get(1), Some(&row));
    Ok(())
}

/// The panel a menu is drawn by, the open list's and the menu's own, has the
/// popover's line, corners and shadows where the menu states none, and its
/// own where it does. Taken from the menu's part alone it had none of them.
#[test]
fn a_menus_panel_takes_what_it_leaves_unstated() {
    let r = Theme::preset(Preset::Ios13).resolve(&ThemeContext::light());
    let (own, taken) = (r.menu.panel(WidgetState::NONE), menu_panel(&r));
    let popover = &r.popover.panel;
    assert!(!own.stated.contains(PartStated::CORNERS));
    assert_eq!(taken.corners, popover.corners);
    assert_eq!(taken.fill, own.fill);
    let menu = MenuRule::new().panel(PartPatch::new().corners(Corners::uniform(9.0)));
    let r = with_menu(Preset::Ios13, menu);
    assert_eq!(menu_panel(&r).corners, Corners::uniform(9.0));
}

/// Only the chosen row of an open list has the theme's bar, and keeps it
/// while the keys are on another row; a theme that states none has none.
/// Drawn on the current row it would leave the chosen one with Down.
#[test]
fn the_chosen_row_has_the_bar() -> TestResult {
    let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
    let bar = PartPatch::new()
        .fill(Paint::solid(red))
        .corners(native_theme::Corners::uniform(0.0))
        .min_size([Some(3.0), Some(16.0)]);
    let rule = ComboBoxRule::new()
        .states(WidgetState::SELECTED)
        .selection_indicator(bar);
    let r = Theme::preset(Preset::Windows11)
        .with_patch(ThemePatch::new().combo_box(rule))
        .resolve(&ThemeContext::light());
    let all: Vec<String> = ["One", "Two", "Three"].map(str::to_owned).into();
    let ours = DropDown::new(&r, &all, all.get(1), |_| ())?;
    let page = crate::widgets::window_scale(Some(1.0), framed(ours, None));
    let mut window = Window::new(page, SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let _ = press(&mut window, at.center());
    for keys in 0..2 {
        if keys > 0 {
            let down = keyboard::Key::Named(key::Named::ArrowDown);
            let _ = send(
                &mut window,
                key_event(down, None, false),
                mouse::Cursor::Unavailable,
            );
        }
        let (_, rows) = list(&mut window).ok_or("no list")?;
        let pixels = shot(&mut window);
        let found: Vec<f32> = (rows.y as u32..(rows.y + rows.height) as u32)
            .map(|y| y as f32)
            .filter(|y| {
                let mut columns = (rows.x as u32..(rows.x + rows.width) as u32).map(|x| x as f32);
                columns.any(|x| px(&pixels, x, *y) == Some([255, 0, 0]))
            })
            .collect();
        assert_eq!(found.len(), 16, "{keys} keys: {found:?}");
        let third = rows.height / 3.0;
        let second = rows.y + third..rows.y + third + third;
        assert!(
            found.iter().all(|y| second.contains(y)),
            "{keys}: {found:?}"
        );
    }
    let silent = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    assert!(
        drop_down_look(&silent)?
            .list
            .bars
            .iter()
            .all(Option::is_none)
    );
    Ok(())
}

/// The chosen row is drawn in `combo_box.item(SELECTED)` and lettered in
/// `combo_box.item_label(SELECTED)`, the keys on it or on the next: windows-11
/// fills it apart, where it was a row at rest. Under Qt's combo box
/// `SELECTED` is the current row's, which is drawn so already, and the
/// chosen one the keys have left is at rest.
#[test]
fn the_chosen_row_has_its_own_fill() -> TestResult {
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = Theme::preset(Preset::Windows11).resolve(&context);
        let c = &r.combo_box;
        let list = drop_down_look(&r)?.list;
        let chosen = list.chosen.ok_or("no chosen row")?;
        for ((flags, home), (row, other)) in
            (ROW.into_iter().zip(CHOSEN_HOMES)).zip(chosen.iter().zip(&list.rows))
        {
            let asked = flags | WidgetState::SELECTED;
            let own = RowLook::of(&c.item(asked), home, Some(&c.item_label(asked)))?;
            assert_eq!(row, &own, "{home}");
            assert_ne!(row, other, "{home}");
        }
    }
    let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
    let rule = ComboBoxRule::new()
        .states(WidgetState::SELECTED)
        .item(PartPatch::new().fill(Paint::solid(red)));
    for (preset, is_filled) in [(Preset::Windows11, true), (Preset::KdeBreeze, false)] {
        let r = Theme::preset(preset)
            .with_patch(ThemePatch::new().combo_box(rule.clone()))
            .resolve(&ThemeContext::light());
        let all: Vec<String> = ["One", "Two", "Three"].map(str::to_owned).into();
        let ours = DropDown::new(&r, &all, all.get(1), |_| ())?;
        let page = crate::widgets::window_scale(Some(1.0), framed(ours, None));
        let mut window = Window::new(page, SIZE)?;
        let at = field(&window).ok_or("no field")?;
        let _ = press(&mut window, at.center());
        let down = keyboard::Key::Named(key::Named::ArrowDown);
        let _ = send(
            &mut window,
            key_event(down, None, false),
            mouse::Cursor::Unavailable,
        );
        let (_, rows) = list(&mut window).ok_or("no list")?;
        let pixels = shot(&mut window);
        let found: Vec<f32> = (rows.y as u32..(rows.y + rows.height) as u32)
            .map(|y| y as f32)
            .filter(|y| {
                let mut columns = (rows.x as u32..(rows.x + rows.width) as u32).map(|x| x as f32);
                columns.any(|x| px(&pixels, x, *y) == Some([255, 0, 0]))
            })
            .collect();
        assert_eq!(!found.is_empty(), is_filled, "{preset:?}");
        let third = rows.height / 3.0;
        let second = rows.y + third - 1.0..rows.y + third + third + 1.0;
        assert!(
            found.iter().all(|y| second.contains(y)),
            "{preset:?}: {found:?}"
        );
    }
    Ok(())
}

/// The rows of a colour combo box are rows of a combo box: the chosen one
/// has the bar over its colour's box, the other none.
#[test]
fn a_chosen_colour_has_the_bar() -> TestResult {
    let bar = PartPatch::new()
        .fill(Paint::solid(native_theme::Color::rgb(0.0, 0.0, 1.0)))
        .min_size([Some(6.0), Some(12.0)]);
    let rule = ComboBoxRule::new()
        .states(WidgetState::SELECTED)
        .selection_indicator(bar);
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().combo_box(rule))
        .resolve(&ThemeContext::light());
    let all: Vec<String> = ["One", "Two"].map(str::to_owned).into();
    let ours = DropDown::new(&r, &all, all.get(1), |_| ())?
        .swatches(|_| Some(Color::from_rgb8(255, 255, 0)));
    let mut window = Window::new(framed(ours, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let _ = press(&mut window, at.center());
    let (_, rows) = list(&mut window).ok_or("no list")?;
    let pixels = shot(&mut window);
    let half = rows.height / 2.0;
    let has_bar = |middle: f32| {
        (0..8).any(|x| px(&pixels, rows.x + x as f32, rows.y + middle) == Some([0, 0, 255]))
    };
    assert!(has_bar(half * 1.5), "the chosen row has no bar");
    assert!(!has_bar(half * 0.5), "a row not chosen has the bar");
    Ok(())
}

/// A theme that states the list, kde-breeze's, keeps it as stated: a
/// popover's corners do not reach it.
#[test]
fn a_stated_list_keeps_its_own_corners() -> TestResult {
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let stated = Look::of(
        &r.combo_box.list(WidgetState::NONE),
        "combo_box.list(NONE)",
        None,
    )?;
    assert_eq!(drop_down_look(&r)?.list.panel, stated);
    Ok(())
}
