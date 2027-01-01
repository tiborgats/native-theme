//! The checkable list row ([`crate::list::CheckRow`]; kde-more.md K822, K1007).

use super::*;

use crate::list::CheckRow;

/// The row's width in every case.
const WIDE: f32 = 300.0;

/// One pass of a row of "Row" in `ctx`, its box `checked`, selected where `selected`, enabled
/// where `enabled`.
fn row(
    ctx: &egui::Context,
    input: egui::RawInput,
    checked: &mut bool,
    (selected, enabled): (bool, bool),
) -> (egui::FullOutput, egui::Response) {
    response(ctx, input, |ui| {
        ui.set_max_width(WIDE);
        ui.add_enabled(enabled, CheckRow::new(checked, "Row").selected(selected))
    })
}

/// The pointer moved to `at`.
fn hover(at: egui::Pos2) -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::PointerMoved(at)],
        focused: true,
        ..Default::default()
    }
}

/// The box a pass drew: the drawn box 16 points large, within the line's reach.
fn drawn_box(out: &egui::FullOutput) -> Result<egui::epaint::RectShape, String> {
    boxes(out)
        .into_iter()
        .find(|shape| (shape.rect.width() - 16.0).abs() <= 1.0 && shape.rect.is_positive())
        .ok_or_else(|| "no box 16 points large".to_owned())
}

/// The pen's start of the text a pass drew.
fn text_at(out: &egui::FullOutput) -> Option<egui::Pos2> {
    flat(&out.shapes).into_iter().find_map(|shape| match shape {
        egui::Shape::Text(text) => Some(text.pos),
        _ => None,
    })
}

/// kde-more.md K822 under kde-breeze at 1: a checkable row 26 high (a plain one 24), its box 16
/// by 16 at x 7, centred across the row (rows 5..20), its text starting at 32, 9 after the box's
/// end (K822's amendment from K1016's text rect).
#[test]
fn a_checkable_rows_box_and_text_stand_where_kdes_do() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut checked = false;
    let _ = row(&ctx, idle(), &mut checked, (false, true));
    let (out, response) = row(&ctx, idle(), &mut checked, (false, true));
    let rect = response.rect;
    assert_eq!(rect.height(), 26.0, "the row's height: {rect:?}");
    let shape = drawn_box(&out)?;
    let centre = shape.rect.center();
    assert_eq!(
        (centre.x - rect.left(), centre.y - rect.top()),
        (15.0, 13.0),
        "the box 7..23 and 5..21: {:?} in {rect:?}",
        shape.rect
    );
    let pen = text_at(&out).ok_or("no text drawn")?;
    assert_eq!(pen.x - rect.left(), 32.0, "the text's start");
    Ok(())
}

/// kde-more.md K1007 under kde-breeze, light, at 1: an unchecked box's line #c6c8c9 and fill
/// #fcfcfc at rest, its line #3daee9 with the pointer on the row's text; checked, the line
/// #3daee9 and the fill #c2e4f6; in a selected row unchanged; a disabled row's unchecked box
/// #d6d7d9 on #f0f0f0, unchanged with the pointer on it.
#[test]
fn a_checkable_rows_box_takes_kdes_look_in_each_state() -> TestResult {
    let hex = |rgb: u32| {
        let [_, r, g, b] = rgb.to_be_bytes();
        egui::Color32::from_rgb(r, g, b)
    };
    let look = |out: &egui::FullOutput| -> Result<(egui::Color32, egui::Color32), String> {
        let shape = drawn_box(out)?;
        Ok((shape.stroke.color, shape.fill))
    };
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let away = egui::pos2(600.0, 400.0);
    let mut off = false;
    let _ = row(&ctx, hover(away), &mut off, (false, true));
    let (out, response) = row(&ctx, hover(away), &mut off, (false, true));
    assert_eq!(look(&out)?, (hex(0xc6c8c9), hex(0xfcfcfc)), "at rest");
    let on_text = egui::pos2(response.rect.left() + 120.0, response.rect.center().y);
    let _ = row(&ctx, hover(on_text), &mut off, (false, true));
    let (out, _) = row(&ctx, hover(on_text), &mut off, (false, true));
    assert_eq!(look(&out)?.0, hex(0x3daee9), "the pointer on the text");
    let mut on = true;
    let _ = row(&ctx, hover(away), &mut on, (false, true));
    let (out, _) = row(&ctx, hover(away), &mut on, (false, true));
    assert_eq!(look(&out)?, (hex(0x3daee9), hex(0xc2e4f6)), "checked");
    let (out, _) = row(&ctx, hover(away), &mut off, (true, true));
    assert_eq!(
        look(&out)?,
        (hex(0xc6c8c9), hex(0xfcfcfc)),
        "in a selected row"
    );
    let _ = row(&ctx, hover(away), &mut off, (false, false));
    let (out, _) = row(&ctx, hover(away), &mut off, (false, false));
    let disabled = look(&out)?;
    assert_eq!(disabled, (hex(0xd6d7d9), hex(0xf0f0f0)), "disabled");
    let _ = row(&ctx, hover(on_text), &mut off, (false, false));
    let (out, _) = row(&ctx, hover(on_text), &mut off, (false, false));
    assert_eq!(look(&out)?, disabled, "disabled, the pointer on it");
    Ok(())
}

/// Under a preset that states no place for the box the row is the crate's check box: in a list's
/// scope too its box is filled as `checkbox.indicator` states it, unchecked and checked, and not
/// as the list's style would fill it. A box of layers (macOS's checked one) is no rectangle of
/// one colour: [`super::part_boxes`] reads those.
#[test]
fn a_checkable_row_of_no_stated_place_has_the_themes_box() -> TestResult {
    use native_theme_egui::native_theme::{ListQuery, Paint, WidgetState};
    use native_theme_egui::{NativeThemeUiExt as _, Role, RoleVariant};
    let mut told = 0;
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        let placed = r.list.item_check(ListQuery::new(WidgetState::NONE));
        if placed.min_size[0].is_some() {
            continue;
        }
        // the box's first look is faded in where its theme states a transition (adwaita)
        let ctx = installed_still(&theme);
        for (checked, state) in [(false, WidgetState::NONE), (true, WidgetState::CHECKED)] {
            let part = r.checkbox.indicator(state);
            if matches!(part.fill, Paint::Complex(_)) {
                continue;
            }
            let Ok(Some(fill)) = crate::reads::fill_of(&part, "checkbox.indicator") else {
                continue;
            };
            let mut on = checked;
            let mut pass = || {
                response(&ctx, idle(), |ui| {
                    ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
                        ui.add(CheckRow::new(&mut on, "Row"))
                    })
                    .inner
                })
                .0
            };
            let _ = pass();
            let drawn: Vec<_> = boxes(&pass()).into_iter().map(|b| b.fill).collect();
            assert!(
                drawn.contains(&fill),
                "{preset:?}, checked {checked}: no box in {fill:?}: {drawn:?}"
            );
            told += 1;
        }
    }
    assert!(told > 0, "a preset states no place and the box's fill");
    Ok(())
}

/// One pass of [`row`]'s row in a list that holds the focus where `view_focused`.
fn row_in(
    ctx: &egui::Context,
    input: egui::RawInput,
    checked: &mut bool,
    (selected, enabled, view_focused): (bool, bool, bool),
) -> egui::FullOutput {
    let row = |ui: &mut egui::Ui| {
        ui.set_max_width(WIDE);
        let row = CheckRow::new(checked, "Row")
            .selected(selected)
            .view_focused(view_focused);
        ui.add_enabled(enabled, row)
    };
    response(ctx, input, row).0
}

/// The fills of the boxes a pass drew wider than the check box: the row's highlight.
fn highlights(out: &egui::FullOutput) -> Vec<egui::Color32> {
    boxes(out)
        .into_iter()
        .filter(|shape| shape.rect.width() > 100.0)
        .map(|shape| shape.fill)
        .collect()
}

/// kde-more.md K1007 under kde-breeze, light, at 1: a selected row's ground #3daee9 in a
/// focused list, #44bfff selected and hovered, #c2e0f5 in a list without the focus and in a
/// window without the system's; a disabled row hovered takes the grey hover #f6f7f7.
#[test]
fn a_checkable_rows_highlight_takes_kdes_fills() -> TestResult {
    let hex = |rgb: u32| {
        let [_, r, g, b] = rgb.to_be_bytes();
        egui::Color32::from_rgb(r, g, b)
    };
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let away = egui::pos2(600.0, 400.0);
    let mut off = false;
    let twice = |input: &dyn Fn() -> egui::RawInput, how, off: &mut bool| {
        let _ = row_in(&ctx, input(), off, how);
        row_in(&ctx, input(), off, how)
    };
    let out = twice(&|| hover(away), (true, true, true), &mut off);
    assert_eq!(highlights(&out), [hex(0x3daee9)], "selected, focused");
    let out = twice(&|| hover(away), (true, true, false), &mut off);
    assert_eq!(
        highlights(&out),
        [hex(0xc2e0f5)],
        "selected, the list unfocused"
    );
    let inactive = || egui::RawInput {
        focused: false,
        ..hover(away)
    };
    let out = twice(&inactive, (true, true, true), &mut off);
    assert_eq!(
        highlights(&out),
        [hex(0xc2e0f5)],
        "selected, the window inactive"
    );
    let (_, response) = row(&ctx, hover(away), &mut off, (false, true));
    let on_text = egui::pos2(response.rect.left() + 120.0, response.rect.center().y);
    let out = twice(&|| hover(on_text), (true, true, true), &mut off);
    assert_eq!(highlights(&out), [hex(0x44bfff)], "selected and hovered");
    let out = twice(&|| hover(on_text), (false, false, true), &mut off);
    // the grey hover is translucent: K1007's colour is it over the view's ground, Breeze light's
    // Base #ffffff, egui's premultiplied colour composited
    let over_white = |c: egui::Color32| {
        let rest = 255 - u16::from(c.a());
        let mix = |v: u8| u8::try_from(u16::from(v) + rest).unwrap_or(u8::MAX);
        egui::Color32::from_rgb(mix(c.r()), mix(c.g()), mix(c.b()))
    };
    let shown: Vec<_> = highlights(&out).into_iter().map(over_white).collect();
    assert_eq!(shown, [hex(0xf6f7f7)], "disabled, hovered");
    Ok(())
}

/// kde-more.md K1007: a click on an enabled row's box toggles it and is no click of the row; a
/// click on its text is the row's and leaves the box; on a disabled row's box, nothing. Under
/// adwaita, which states no `list.item_check`, the crate's check box toggles it alike.
#[test]
fn a_click_on_the_box_toggles_it_and_does_not_choose_the_row() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut checked = false;
    let (_, response) = row(&ctx, idle(), &mut checked, (false, true));
    let rect = response.rect;
    let on_box = egui::pos2(rect.left() + 15.0, rect.center().y);
    let _ = row(&ctx, pointer(on_box, true), &mut checked, (false, true));
    let (_, response) = row(&ctx, pointer(on_box, false), &mut checked, (false, true));
    assert!(checked, "the box checked");
    assert!(response.changed(), "the change told");
    assert!(!response.clicked(), "no click of the row");
    let on_text = egui::pos2(rect.left() + 120.0, rect.center().y);
    let _ = row(&ctx, pointer(on_text, true), &mut checked, (false, true));
    let (_, response) = row(&ctx, pointer(on_text, false), &mut checked, (false, true));
    assert!(checked, "the box kept");
    assert!(response.clicked(), "the row's click");
    assert!(!response.changed(), "no change");
    let _ = row(&ctx, pointer(on_box, true), &mut checked, (false, false));
    let (_, response) = row(&ctx, pointer(on_box, false), &mut checked, (false, false));
    assert!(checked, "a disabled row's box kept");
    assert!(!response.changed(), "a disabled row: no change");
    let ctx = installed(&NtTheme::preset(Preset::Adwaita));
    let mut checked = false;
    let (_, response) = row(&ctx, idle(), &mut checked, (false, true));
    // the crate's check box, its box `icon_width` wide at the row's start
    let icon = ctx.global_style().spacing.icon_width;
    let check = egui::pos2(response.rect.left() + 0.5 * icon, response.rect.center().y);
    let _ = row(&ctx, pointer(check, true), &mut checked, (false, true));
    let _ = row(&ctx, pointer(check, false), &mut checked, (false, true));
    assert!(checked, "adwaita: the check box checked");
    Ok(())
}
