//! Colour (spec §10.4's palette table): the eight colour-edit buttons, in the base style —
//! native-theme models no colour picker; and the companion crate's drop-down of colours
//! (`combo_box.swatch`).

use native_theme_egui::{Role, RoleVariant, ThemeAtlas};
use native_theme_egui_widgets::combo_box::{ComboBox, Item};

use super::{DemoState, caption};
use crate::demo::{self, Registry};

/// The colours of the drop-down, after the row of the colour edited above: data of the page.
const COLOURS: [egui::Color32; 15] = [
    egui::Color32::BLACK,
    egui::Color32::DARK_GRAY,
    egui::Color32::GRAY,
    egui::Color32::LIGHT_GRAY,
    egui::Color32::WHITE,
    egui::Color32::DARK_RED,
    egui::Color32::RED,
    egui::Color32::ORANGE,
    egui::Color32::YELLOW,
    egui::Color32::DARK_GREEN,
    egui::Color32::GREEN,
    egui::Color32::CYAN,
    egui::Color32::DARK_BLUE,
    egui::Color32::BLUE,
    egui::Color32::PURPLE,
];

pub(crate) fn show(
    reg: &mut Registry,
    state: &mut DemoState,
    _atlas: &ThemeAtlas,
    ui: &mut egui::Ui,
) {
    caption(reg, ui, "Colour-edit buttons (the base style)");
    egui::Grid::new("colour/buttons").show(ui, |ui| {
        demo::base(reg, ui, "caption", |ui| ui.label("srgba"));
        demo::base(reg, ui, "ui.color_edit_button_srgba", |ui| {
            ui.color_edit_button_srgba(&mut state.colour)
        });
        ui.end_row();
        demo::base(reg, ui, "caption", |ui| ui.label("hsva"));
        demo::base(reg, ui, "ui.color_edit_button_hsva", |ui| {
            ui.color_edit_button_hsva(&mut state.hsva)
        });
        ui.end_row();
        demo::base(reg, ui, "caption", |ui| ui.label("srgb"));
        demo::base(reg, ui, "ui.color_edit_button_srgb", |ui| {
            ui.color_edit_button_srgb(&mut state.srgb)
        });
        ui.end_row();
        demo::base(reg, ui, "caption", |ui| ui.label("rgb"));
        demo::base(reg, ui, "ui.color_edit_button_rgb", |ui| {
            ui.color_edit_button_rgb(&mut state.rgb)
        });
        ui.end_row();
        demo::base(reg, ui, "caption", |ui| ui.label("srgba, premultiplied"));
        demo::base(reg, ui, "ui.color_edit_button_srgba_premultiplied", |ui| {
            ui.color_edit_button_srgba_premultiplied(&mut state.srgba_premultiplied)
        });
        ui.end_row();
        demo::base(reg, ui, "caption", |ui| ui.label("srgba, unmultiplied"));
        demo::base(reg, ui, "ui.color_edit_button_srgba_unmultiplied", |ui| {
            ui.color_edit_button_srgba_unmultiplied(&mut state.srgba_unmultiplied)
        });
        ui.end_row();
        demo::base(reg, ui, "caption", |ui| ui.label("rgba, premultiplied"));
        demo::base(reg, ui, "ui.color_edit_button_rgba_premultiplied", |ui| {
            ui.color_edit_button_rgba_premultiplied(&mut state.rgba_premultiplied)
        });
        ui.end_row();
        demo::base(reg, ui, "caption", |ui| ui.label("rgba, unmultiplied"));
        demo::base(reg, ui, "ui.color_edit_button_rgba_unmultiplied", |ui| {
            ui.color_edit_button_rgba_unmultiplied(&mut state.rgba_unmultiplied)
        });
        ui.end_row();
    });

    caption(
        reg,
        ui,
        "ComboBox of native-theme-egui-widgets with colours (Role::ComboBox), which egui does not \
         have; its first row is the srgba colour above",
    );
    ui.horizontal_wrapped(|ui| {
        let custom = state.colour;
        let item = |row: usize| match row.checked_sub(1).and_then(|row| COLOURS.get(row)) {
            Some(colour) => Item::from(*colour),
            None => Item::new("Custom").color(custom),
        };
        let rows = COLOURS.len().saturating_add(1);
        for (enabled, variant, name) in [
            (true, RoleVariant::Normal, "themed ComboBox (colours)"),
            (
                false,
                RoleVariant::Disabled,
                "themed ComboBox (colours, disabled)",
            ),
        ] {
            demo::widget(reg, ui, Role::ComboBox, variant, name, |ui| {
                ComboBox::from_id_salt(("colour/combo", enabled))
                    .enabled(enabled)
                    .show_index(ui, &mut state.listed_colour, rows, item)
                    .accessible_name(name)
            });
        }
    });
}
