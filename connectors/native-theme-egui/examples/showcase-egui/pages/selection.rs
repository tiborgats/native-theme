//! Selection (spec §10.4's palette table): `Role::Checkbox` for check boxes, `Role::Radio` for
//! radio buttons, `Role::ComboBox` with its popup through `ComboBox::popup_style`.

use native_theme_egui::{Role, RoleVariant, ThemeAtlas};
use native_theme_egui_widgets::check_box::CheckBox;
use native_theme_egui_widgets::combo_box::ComboBox;

use super::{DemoState, caption};
use crate::demo::{self, Registry};

const FRUITS: [&str; 3] = ["Apple", "Banana", "Cherry"];

pub(crate) fn show(
    reg: &mut Registry,
    state: &mut DemoState,
    _atlas: &ThemeAtlas,
    ui: &mut egui::Ui,
) {
    let normal = RoleVariant::Normal;

    caption(reg, ui, "Checkbox (Role::Checkbox)");
    ui.horizontal_wrapped(|ui| {
        // The first four each show one state and are held in it: a click on them changes a
        // copy made for the pass. `ui.checkbox`, last, is the one that toggles.
        let mut unchecked = false;
        demo::scoped(
            reg,
            ui,
            Role::Checkbox,
            normal,
            "checkbox (unchecked)",
            |ui| ui.add(egui::Checkbox::new(&mut unchecked, "Unchecked")),
        );
        let mut checked = true;
        demo::scoped(
            reg,
            ui,
            Role::Checkbox,
            RoleVariant::Selected,
            "checkbox (checked)",
            |ui| ui.add(egui::Checkbox::new(&mut checked, "Checked")),
        );
        // The mixed box: the unchecked box with what the theme states for the mixed state
        // (`mixed_look`), not the checked look.
        let mut notes = Vec::new();
        demo::scoped(
            reg,
            ui,
            Role::Checkbox,
            normal,
            "checkbox (indeterminate)",
            |ui| {
                notes = mixed_look(ui);
                ui.add(
                    egui::Checkbox::new(&mut state.indeterminate, "Indeterminate")
                        .indeterminate(true),
                )
            },
        );
        reg.note_last("mixed state", MIXED_NOTE);
        reg.notes_last("mixed state", &notes);
        // The companion crate's mixed box (the 0.8.3 spec's E12): the same box with the theme's
        // `marks.mixed` over it where stated, egui's dash where not.
        let mut mixed = false;
        demo::widget(
            reg,
            ui,
            Role::Checkbox,
            normal,
            "CheckBox (indeterminate)",
            |ui| ui.add(CheckBox::new(&mut mixed, "CheckBox").indeterminate(true)),
        );
        // Unchecked and disabled, the `Disabled` cell; the Basic page draws a checked one in
        // `SelectedDisabled`.
        let mut disabled = false;
        demo::scoped(
            reg,
            ui,
            Role::Checkbox,
            RoleVariant::Disabled,
            "checkbox (disabled)",
            |ui| ui.add_enabled(false, egui::Checkbox::new(&mut disabled, "Disabled")),
        );
        let variant = if state.checked {
            RoleVariant::Selected
        } else {
            normal
        };
        demo::scoped(reg, ui, Role::Checkbox, variant, "ui.checkbox", |ui| {
            ui.checkbox(&mut state.checked, "ui.checkbox")
        });
    });

    // A radio button takes no selected flag of its own either: the selected one is drawn in
    // `RoleVariant::Selected` (§4.4), picked from its state as `ui.checkbox`'s is.
    let variant = |selected: bool| {
        if selected {
            RoleVariant::Selected
        } else {
            normal
        }
    };
    caption(reg, ui, "Radio button (Role::Radio)");
    ui.horizontal_wrapped(|ui| {
        let selected = state.radio == 0;
        let r = demo::scoped(
            reg,
            ui,
            Role::Radio,
            variant(selected),
            "RadioButton",
            |ui| ui.add(egui::RadioButton::new(selected, "RadioButton")),
        );
        if r.clicked() {
            state.radio = 0;
        }
        let selected = state.radio == 1;
        let r = demo::scoped(reg, ui, Role::Radio, variant(selected), "ui.radio", |ui| {
            ui.radio(selected, "ui.radio")
        });
        if r.clicked() {
            state.radio = 1;
        }
        demo::scoped(
            reg,
            ui,
            Role::Radio,
            variant(state.radio == 2),
            "ui.radio_value",
            |ui| ui.radio_value(&mut state.radio, 2, "ui.radio_value"),
        );
        for (on, variant, label) in [
            (false, RoleVariant::Disabled, "Disabled, off"),
            (true, RoleVariant::SelectedDisabled, "Disabled, on"),
        ] {
            demo::scoped(reg, ui, Role::Radio, variant, "ui.radio (disabled)", |ui| {
                ui.add_enabled(false, egui::RadioButton::new(on, label))
            });
        }
    });

    caption(reg, ui, "ComboBox (Role::ComboBox)");
    ui.horizontal_wrapped(|ui| {
        let current = FRUITS.get(state.combo).copied().unwrap_or_default();
        let list_role = demo::combo_list_role(ui);
        demo::scoped_popup(
            reg,
            ui,
            (Role::ComboBox, list_role),
            normal,
            "ComboBox",
            |ui, modifier, row, reg| {
                let mut combo =
                    egui::ComboBox::from_id_salt("selection/combo").selected_text(current);
                if let Some(modifier) = modifier {
                    combo = combo.popup_style(modifier);
                }
                combo
                    .show_ui(ui, |ui| {
                        for (i, fruit) in FRUITS.into_iter().enumerate() {
                            row.add(reg, ui, "ComboBox row", |ui| {
                                ui.selectable_value(&mut state.combo, i, fruit)
                            });
                        }
                    })
                    .response
                    .accessible_name("ComboBox")
            },
        );
        demo::scoped_popup(
            reg,
            ui,
            (Role::ComboBox, list_role),
            RoleVariant::Disabled,
            "ComboBox (disabled)",
            |ui, modifier, _, _| {
                let mut combo =
                    egui::ComboBox::from_id_salt("selection/combo-disabled").selected_text(current);
                if let Some(modifier) = modifier {
                    combo = combo.popup_style(modifier);
                }
                ui.add_enabled_ui(false, |ui| combo.show_ui(ui, |_| {}).response)
                    .inner
                    .accessible_name("ComboBox (disabled)")
            },
        );
    });

    caption(
        reg,
        ui,
        "ComboBox of native-theme-egui-widgets, with the platform's keys (Role::ComboBox), and \
         its editable form (Role::Input), which egui does not have",
    );
    ui.horizontal_wrapped(|ui| {
        demo::widget(reg, ui, Role::ComboBox, normal, "themed ComboBox", |ui| {
            ComboBox::from_id_salt("selection/themed-combo")
                .show_index(ui, &mut state.combo, FRUITS.len(), fruit)
                .accessible_name("themed ComboBox")
        });
        demo::widget(
            reg,
            ui,
            Role::Input,
            normal,
            "themed ComboBox (editable)",
            |ui| {
                ComboBox::from_id_salt("selection/editable-combo")
                    .show_editable(ui, &mut state.fruit, FRUITS.len(), fruit)
                    .response
                    .accessible_name("themed ComboBox (editable)")
            },
        );
    });
}

/// The fruit of the row `row`; every row has one.
fn fruit(row: usize) -> &'static str {
    FRUITS.get(row).copied().unwrap_or_default()
}

/// The *Not themeable* line of the mixed box: what it draws where the theme states nothing for
/// the mixed state.
pub(crate) const MIXED_NOTE: &str = "egui draws a mixed box as its unchecked one with a dash in \
     the mark's stroke (egui 0.37.0 src/widgets/checkbox.rs:135-141); the fill, outline and mark \
     the theme states for INDETERMINATE are laid over it per call (native_theme_egui::mixed_checkbox, \
     pages::selection::mixed_look), each unstated one the unchecked box's, or where the theme \
     states nothing for INDETERMINATE the checked box's all (mixed_checkbox_state), and under the pointer \
     and pressed egui's own treatment of the hover or the press where the theme states none for \
     HOVER or PRESSED by either query (the flag alone, or the combined state asking it)";

/// Lay the installed 0.8.0 theme's mixed check box over the visuals of `ui`, the unchecked
/// box's scope (`native_theme_egui::mixed_checkbox`, in the scheme egui draws), and return the notes on the
/// values it wrote otherwise than stated; without a 0.8.0 theme, egui's own mixed box and no
/// note.
pub(crate) fn mixed_look(ui: &mut egui::Ui) -> Vec<native_theme_egui::Note> {
    let scheme = ui.ctx().theme();
    let mut visuals = ui.visuals().clone();
    let notes = demo::value(ui, |r| {
        native_theme_egui::mixed_checkbox(r, scheme, &mut visuals)
    });
    match notes {
        Some(notes) => {
            *ui.visuals_mut() = visuals;
            notes
        }
        None => Vec::new(),
    }
}
