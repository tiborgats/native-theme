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
