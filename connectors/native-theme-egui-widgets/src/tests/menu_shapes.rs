//! The marks a menu draws in shapes of its own, `menu.check_shape` and
//! `menu.submenu_arrow_shape`, in place of the theme's `marks.check` and `marks.arrow`.

use super::menu::opened;
use super::*;

use std::cell::Cell;
use std::f32::consts::FRAC_PI_2;

use native_theme_egui::native_theme::{Direction, MarkShape, WidgetState};

use crate::menu::{Item, SubMenu};

/// One box, `high` of its square's side high and a quarter of it wide, at its top left.
fn mark(high: f32) -> MarkShape {
    MarkShape::Boxes {
        boxes: [[0.0, 0.0, 0.25, high]].into(),
        corner_radius: 0.0,
    }
}

/// kde-breeze with `marks.check` and `marks.arrow` marks half a side high and, where `own`, the
/// menu's own marks a whole one.
fn theme(own: bool) -> NtTheme {
    NtTheme::preset(Preset::KdeBreeze).with_transform(move |r| {
        r.marks.check = Some(mark(0.5));
        r.marks.arrow = Some(mark(0.5));
        if own {
            r.menu.check_shape = Some(mark(1.0));
            r.menu.submenu_arrow_shape = Some(mark(1.0));
        }
    })
}

/// The marks [`mark`] draws in a square `side` wide that lie in `row`, each with its height's
/// share of the side and its turn.
fn marks_in(out: &egui::FullOutput, row: egui::Rect, side: f32) -> Vec<(f32, f32)> {
    rects(out)
        .into_iter()
        .filter(|shape| (shape.rect.width() - 0.25 * side).abs() < 0.01)
        .filter(|shape| row.expand(1.0).contains_rect(shape.rect))
        .map(|shape| (shape.rect.height() / side, shape.angle))
        .collect()
}

/// Without its reader a menu's checked item would keep the check box's mark, and the check box
/// outside a menu must keep it.
#[test]
fn a_menus_check_mark_has_its_own_shape_where_stated() -> TestResult {
    for (own, high) in [(false, 0.5), (true, 1.0)] {
        let theme = theme(own);
        let side = light(&theme).checkbox.checkmark(WidgetState::CHECKED).size;
        let ctx = installed_still(&theme);
        let row = Cell::new(egui::Rect::NOTHING);
        let mut content = |ui: &mut egui::Ui| {
            row.set(ui.add(Item::new("Wrap").checked(true)).rect);
        };
        let (out, _) = opened(&ctx, &Cell::new(0.0), &mut content);
        assert_eq!(marks_in(&out, row.get(), side), [(high, 0.0)], "own {own}");

        let ctx = installed_still(&theme);
        let (out, check) = response(&ctx, idle(), |ui| {
            ui.add(crate::check_box::CheckBox::new(&mut true, "Wrap"))
        });
        let drawn = marks_in(&out, check.rect, side);
        assert_eq!(drawn, [(0.5, 0.0)], "own {own}: the check box");
    }
    Ok(())
}

/// The mark of a checked item that is a mark alone (`menu.check_style` `mark`), its check box's
/// mark blue: in the item's text's colour and the check box's size where `menu.check` states
/// nothing, in its own colour and size where it states them, a disabled item's too, of full
/// colour where stated for it. Without its reader it is blue and 0.25 x the check box's size.
#[test]
fn a_mark_alone_has_the_items_text_colour_or_its_own() -> TestResult {
    const ALONE: &str = "[widgets.menu]\ncheck_style = \"mark\"\n\
        [[widgets.checkbox.rules]]\ncheckmark.color = \"#0000ff\"\n";
    const OWN: &str = "[[widgets.menu.rules]]\ncheck = { size = 8.0, color = \"#ff0000\" }\n\
        [[widgets.menu.rules]]\nstates = [\"disabled\"]\ncheck.color = \"#00ff00\"\n";
    for (own, enabled) in [(false, true), (true, true), (true, false)] {
        let patch = format!("{ALONE}{}", if own { OWN } else { "" });
        let theme = patched_theme(Preset::KdeBreeze, &patch)
            .with_transform(|r| r.marks.check = Some(mark(1.0)));
        let r = light(&theme);
        let text = crate::reads::text_color_of(&r.menu.item_label(WidgetState::NONE));
        let box_s = r.checkbox.checkmark(WidgetState::CHECKED).size;
        let (side, color) = match (own, enabled) {
            (false, _) => (box_s, text.ok_or("an item's text")?),
            (true, true) => (8.0, egui::Color32::RED),
            (true, false) => (8.0, egui::Color32::GREEN),
        };
        let ctx = installed_still(&theme);
        let row = Cell::new(egui::Rect::NOTHING);
        let mut content = |ui: &mut egui::Ui| {
            let item = Item::new("Wrap").checked(true).enabled(enabled);
            row.set(ui.add(item).rect);
        };
        let (out, _) = opened(&ctx, &Cell::new(0.0), &mut content);
        let drawn: Vec<(f32, egui::Color32)> = rects(&out)
            .into_iter()
            .filter(|s| row.get().contains_rect(s.rect) && (s.rect.height() - side).abs() < 0.01)
            .filter(|s| (s.rect.width() - 0.25 * side).abs() < 0.01)
            .map(|s| (s.rect.width() / side, s.fill))
            .collect();
        assert_eq!(drawn, [(0.25, color)], "own {own}, enabled {enabled}");
    }
    Ok(())
}

/// Without its reader a submenu would keep the drop-down's arrow; the shape points down and is
/// turned to the trailing side, as `marks.arrow` is.
#[test]
fn a_submenus_arrow_has_its_own_shape_where_stated() -> TestResult {
    for (own, high) in [(false, 0.5), (true, 1.0)] {
        for (direction, turn) in [(Direction::Ltr, -FRAC_PI_2), (Direction::Rtl, FRAC_PI_2)] {
            let theme = theme(own);
            let side = light(&theme).menu.submenu_arrow(WidgetState::NONE).size;
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            let row = Cell::new(egui::Rect::NOTHING);
            let mut content = |ui: &mut egui::Ui| {
                let (sub, _) = SubMenu::new("Recent").show(ui, |ui| ui.add(Item::new("One")));
                row.set(sub.rect);
            };
            let (out, _) = opened(&ctx, &Cell::new(0.0), &mut content);
            let drawn = marks_in(&out, row.get(), side);
            assert_eq!(drawn, [(high, turn)], "own {own}, {direction:?}");
        }
    }
    Ok(())
}
