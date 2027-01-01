//! A click on a table's column title and one beside it.

use super::*;

use std::cell::Cell;

use egui_extras::Column;

use crate::table::Table;

/// A table of one title that senses clicks, under a room of 40 points: the title's rectangle and
/// whether it was clicked and right-clicked.
fn titled(ctx: &egui::Context, input: egui::RawInput) -> (egui::Rect, [bool; 2]) {
    let shown = Cell::new((egui::Rect::NOTHING, [false; 2]));
    let _ = pass(ctx, input, |ui| {
        ui.add_space(40.0);
        Table::new(ui).show(|builder, look| {
            builder
                .sense(egui::Sense::click())
                .column(Column::exact(140.0))
                .header(look.header_height(), |mut row| {
                    let title = look.title(&mut row, "Name", None);
                    shown.set((title.rect, [title.clicked(), title.secondary_clicked()]));
                });
        });
    });
    shown.get()
}

/// A click 3 points above a title, within egui's reach of it (`interact_radius`, 5) but off the
/// header, is none of the title's, as its look and its press are not; one on the title is.
/// Without the test of the place the first would sort the column with the title neither lit nor
/// pressed.
#[test]
fn a_click_beside_a_title_is_not_the_titles() {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let ctx = installed(&NtTheme::preset(preset));
        let time = Cell::new(0.0);
        let step = |events: Vec<egui::Event>| {
            time.set(time.get() + 0.1);
            let input = egui::RawInput {
                events,
                ..at(time.get())
            };
            titled(&ctx, input)
        };
        let _ = step(vec![]);
        let (rect, _) = step(vec![]);
        let button = |pos, button, pressed| {
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ]
        };
        let beside = egui::pos2(rect.center().x, rect.top() - 3.0);
        let on = egui::pos2(rect.center().x, rect.top() + 1.0);
        let (left, right) = (egui::PointerButton::Primary, egui::PointerButton::Secondary);
        for (pos, which, want) in [
            (beside, left, [false, false]),
            (beside, right, [false, false]),
            (on, left, [true, false]),
            (on, right, [false, true]),
        ] {
            let _ = step(button(pos, which, true));
            let (_, clicked) = step(button(pos, which, false));
            assert_eq!(clicked, want, "{preset:?}, {which:?} at {pos:?}, {rect:?}");
        }
    }
}
