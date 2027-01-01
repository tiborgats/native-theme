//! Where the dialog stands in its window (`dialog.placement`).

use super::*;

use crate::dialog::Dialog;

/// The panel of a dialog over a window of `size` under `theme`, its way in over.
fn panel(theme: &NtTheme, size: egui::Vec2) -> Result<egui::Rect, &'static str> {
    let ctx = installed_still(theme);
    let mut panel = None;
    for time in [0.0, 1.0, 2.0] {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            ..at(time)
        };
        let _ = pass(&ctx, input, |ui| {
            egui::Panel::left("pane").show(ui, |ui| ui.label("Pane"));
            let shown = Dialog::new(egui::Id::unique("dialog")).title("Title").show(
                ui.ctx(),
                |ui| ui.allocate_exact_size(egui::vec2(200.0, 60.0), egui::Sense::hover()),
                |_| {},
            );
            panel = shown.map(|shown| shown.response.rect);
        });
    }
    panel.ok_or("no dialog")
}

/// A theme that states the dialog centred over its window has it there, over the side panel and
/// what is beside it alike, and one that states nothing, where egui's `Modal` stands, the same.
/// A dialog laid in the room a panel leaves would be off the middle by half the panel.
#[test]
fn the_dialog_is_centred_over_its_window() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::MacosTahoe] {
        let stated = patched_theme(preset, "[widgets.dialog]\nplacement = \"centered\"\n");
        assert!(light(&stated).dialog.placement.is_some(), "{preset:?}");
        for size in [egui::vec2(800.0, 600.0), egui::vec2(641.0, 481.0)] {
            let place = panel(&stated, size)?;
            let off = place.center() - (0.5 * size).to_pos2();
            assert!(
                off.x.abs() <= 1.0 && off.y.abs() <= 1.0,
                "{preset:?}, {size:?}: {place:?}"
            );
            let silent = panel(&NtTheme::preset(preset), size)?;
            assert_eq!(place, silent, "{preset:?}, {size:?}");
        }
    }
    Ok(())
}
