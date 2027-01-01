//! The first row of a drop-down's open list, `combo_box.first_row_padding`
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K982).

use super::*;

use native_theme_egui::native_theme::{
    ComboBoxRule, Direction, Edges, MotionPreference, PartPatch, ThemePatch, WidgetState,
};

use crate::combo_box;

/// The rows of a list in the style an open one is laid in, the first chosen, `input` the last of
/// four passes: what is drawn and each row's response.
pub(super) fn rows_of(
    theme: &NtTheme,
    input: egui::RawInput,
) -> Result<(egui::FullOutput, [egui::Response; 3]), String> {
    rows_in(theme, Direction::Ltr, input)
}

/// [`rows_of`] in the reading direction `direction`.
pub(super) fn rows_in(
    theme: &NtTheme,
    direction: Direction,
    input: egui::RawInput,
) -> Result<(egui::FullOutput, [egui::Response; 3]), String> {
    let ctx = installed_atlas(&atlas_of(theme, |c| {
        c.with_motion(MotionPreference::Reduced)
            .with_direction(direction)
    }));
    let mut drawn = Vec::new();
    let mut add = |ui: &mut egui::Ui| {
        let list = native_theme_egui::role_modifier(ui, Role::ComboBoxList, RoleVariant::Normal);
        if let Some(list) = list {
            let mut style = (**ui.style()).clone();
            list.apply(&mut style);
            ui.set_style(style);
        }
        drawn = ["Alpha", "Bravo", "Charlie"]
            .into_iter()
            .map(|name| combo_box::row(ui, name == "Alpha", name))
            .collect();
    };
    for _ in 0..3 {
        let _ = pass(&ctx, idle(), &mut add);
    }
    let out = pass(&ctx, input, &mut add);
    let rows = <[egui::Response; 3]>::try_from(drawn).map_err(|_| "three rows")?;
    Ok((out, rows))
}

/// kde-breeze's first row is a pixel higher than the others, under its text, which lies the same
/// distance below each row's top; the rows below it lie that pixel lower and its highlight covers
/// it. With every row in the one padding all three would be equally high.
#[test]
fn the_first_rows_room_is_under_its_text() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let (own, every) = r
        .combo_box
        .first_row_padding
        .zip(r.combo_box.row_padding)
        .ok_or("kde-breeze states both")?;
    let more = own.top + own.bottom - every.top - every.bottom;
    assert!(more > 0.0 && own.top == every.top, "the case: {own:?}");
    let (out, rows) = rows_of(&theme, idle())?;
    let [first, second, third] = rows.each_ref().map(|row| row.rect);
    let near = |a: f32, b: f32| (a - b).abs() < 0.05;
    assert!(near(second.height(), third.height()), "{second:?}");
    assert!(near(first.height(), second.height() + more), "{first:?}");
    assert!(near(second.top(), first.bottom()), "{second:?}");
    let below =
        |text: &str, row: egui::Rect| painted_text(&out, text).map(|text| text.pos.y - row.top());
    assert!(near(below("Alpha", first)?, below("Bravo", second)?));
    let fill = native_theme_egui::fill_of(
        &r.combo_box.item(WidgetState::HOVER),
        "combo_box.item(HOVER).fill",
    )
    .map_err(|e| format!("{e:?}"))?
    .ok_or("no fill")?;
    let lit = rects(&out)
        .into_iter()
        .find(|s| s.fill == fill)
        .ok_or("the chosen row's highlight")?;
    assert!(near(lit.rect.bottom(), first.bottom()), "{:?}", lit.rect);
    Ok(())
}

/// The pointer on the first row's own pixel is on the first row: with the room only laid out it
/// would be on none.
#[test]
fn the_first_rows_room_is_the_rows() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let (_, rows) = rows_of(&theme, idle())?;
    let rect = rows[0].rect;
    let at = egui::pos2(rect.center().x, rect.bottom() - 0.5);
    let (_, rows) = rows_of(&theme, moved(at))?;
    assert!(rows[0].contains_pointer(), "{at:?} in {rect:?}");
    Ok(())
}

/// A theme that states the list and no padding of its first row has every row equally high.
#[test]
fn without_a_padding_of_its_own_the_first_row_is_as_the_others() -> TestResult {
    let list = ComboBoxRule::new().list(PartPatch::new().padding(Edges::all(2.0)));
    let theme = NtTheme::preset(Preset::Adwaita).with_patch(ThemePatch::new().combo_box(list));
    assert_eq!(light(&theme).combo_box.first_row_padding, None, "the case");
    let (_, rows) = rows_of(&theme, idle())?;
    let [first, second, _] = rows.each_ref().map(|row| row.rect.height());
    assert!((first - second).abs() < 0.05, "{first}, {second}");
    Ok(())
}
