//! Buttons (spec §10.4's palette table): `Role::Button`, the base style's selectables,
//! `WidgetAtom`, and the companion crate's segmented control and switch.

use egui::Button;
use native_theme::WidgetState;
use native_theme::icons::IconRole;
use native_theme::icons::IconSet;
use native_theme_egui::icon_size;
use native_theme_egui::icons::IconContext;
use native_theme_egui::{Role, RoleVariant};
use native_theme_egui_widgets::button::{Button as ThemedButton, ButtonKind};
use native_theme_egui_widgets::segmented_control::SegmentedControl;
use native_theme_egui_widgets::switch::Switch;

use super::{DemoState, button_min_size, caption};
use crate::app::OldAtlas;
use crate::demo::{self, Registry};

pub(crate) fn show(
    reg: &mut Registry,
    state: &mut DemoState,
    atlas: &OldAtlas,
    ui: &mut egui::Ui,
    chosen: &(IconSet, Option<String>),
) {
    let r = atlas.shown(ui.ctx());
    let (set, icon_theme) = chosen;
    // `icons.sizes.small`; where the theme states none, the icon is not drawn and its button
    // says so.
    let size = r.and_then(|r| icon_size(r, IconContext::Small).ok());
    let normal = RoleVariant::Normal;
    let min = button_min_size(r);

    caption(reg, ui, "Button (Role::Button)");
    ui.horizontal_wrapped(|ui| {
        demo::scoped(reg, ui, Role::Button, normal, "button (enabled)", |ui| {
            ui.add(Button::new("Button").min_size(min))
        });
        let image = size.map(|size| {
            demo::role_image(ui, IconRole::ActionSave, *set, icon_theme.as_deref(), size)
        });
        demo::scoped(
            reg,
            ui,
            Role::Button,
            normal,
            "button (icon and text)",
            |ui| match image {
                Some(Some(image)) => ui.add(Button::new((image, "Save")).min_size(min)),
                Some(None) => ui.add(Button::new("Save (icon not in this set)").min_size(min)),
                None => ui.add(Button::new("Save (no icons.sizes.small stated)").min_size(min)),
            },
        );
        demo::scoped(reg, ui, Role::Button, normal, "button (small)", |ui| {
            ui.add(Button::new("Small").small())
        });
        // egui's own small size, as the gpui showcase's small button keeps gpui-component's.
        reg.note_last(
            "Button::small",
            "egui's own size, its label's with the button padding at the sides \
             (button.body(NONE).padding's left and right, egui's own 8 where the theme states \
             neither, egui-0.37.0 src/style.rs:1568) and none above and below \
             (src/theme/default_style.rs:56-60, :98-102); button.body(NONE).min_size is not \
             applied",
        );
        // A flat button: unframed at rest, in the flat button's states (`demo::flat`).
        let mut flat = Vec::new();
        demo::scoped(reg, ui, Role::Button, normal, "button (frameless)", |ui| {
            flat = demo::flat(ui);
            ui.add(
                Button::new("Frameless")
                    .frame_when_inactive(false)
                    .min_size(min),
            )
        });
        reg.flat_last(&flat);
        let shortcut = ui.ctx().format_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::COMMAND,
            egui::Key::S,
        ));
        demo::scoped(
            reg,
            ui,
            Role::Button,
            normal,
            "button (shortcut text)",
            |ui| ui.add(Button::new("Save").shortcut_text(shortcut).min_size(min)),
        );
        // The companion crate's button of the primary kind.
        demo::widget(
            reg,
            ui,
            Role::Button,
            normal,
            "button (suggested action)",
            |ui| {
                ui.add(
                    ThemedButton::new("Suggested")
                        .kind(ButtonKind::Primary)
                        .min_size(min),
                )
            },
        );
        demo::scoped(
            reg,
            ui,
            Role::Button,
            RoleVariant::Disabled,
            "button (disabled)",
            |ui| ui.add_enabled(false, Button::new("Button").min_size(min)),
        );
        // The companion crate's, its icon's greys where the theme draws a disabled one so, else an
        // icon of one colour in the disabled icon's colour or the label's.
        let image = size.and_then(|size| {
            demo::role_image(ui, IconRole::ActionSave, *set, icon_theme.as_deref(), size)
        });
        if let (Some(image), Some(size)) = (image, size) {
            let greyed = r.is_some_and(|r| demo::is_greyed(&r.button.icon(WidgetState::DISABLED)));
            let grey =
                demo::gray_image(ui, IconRole::ActionSave, *set, icon_theme.as_deref(), size)
                    .filter(|_| greyed);
            let white =
                demo::white_image(ui, IconRole::ActionSave, *set, icon_theme.as_deref(), size)
                    .filter(|_| !greyed);
            let tinted = white.is_some();
            let image = white.unwrap_or(image);
            demo::widget(
                reg,
                ui,
                Role::Button,
                RoleVariant::Disabled,
                "button (disabled, icon and text)",
                |ui| {
                    let mut button = ThemedButton::new((image, "Save"))
                        .enabled(false)
                        .image_tint_follows_icon_color(tinted)
                        .min_size(min);
                    if let Some(grey) = grey {
                        button = button.image_disabled(grey);
                    }
                    ui.add(button)
                },
            );
        }
    });
    ui.horizontal_wrapped(|ui| {
        // egui's own kinds, at egui's own size: `Ui::button`, `Ui::small_button` and
        // `Ui::toggle_value` take no `min_size` (egui 0.36.2 src/ui.rs:1848-1850, :1858-1860,
        // :1875-1882).
        demo::scoped(reg, ui, Role::Button, normal, "ui.button", |ui| {
            ui.button("ui.button")
        });
        reg.note_last(
            "ui.button",
            "egui's own width, its label's and padding; button.body(NONE).min_size[0] is not applied",
        );
        demo::scoped(reg, ui, Role::Button, normal, "ui.small_button", |ui| {
            ui.small_button("ui.small_button")
        });
        reg.note_last(
            "ui.small_button",
            "egui's own size, its label's with the button padding at the sides \
             (button.body(NONE).padding's left and right, egui's own 8 where the theme states \
             neither) and none above and below; button.body(NONE).min_size is not applied",
        );
        demo::scoped(reg, ui, Role::Button, normal, "ui.toggle_value", |ui| {
            ui.toggle_value(&mut state.toggle, "ui.toggle_value")
        });
        reg.note_last(
            "ui.toggle_value",
            "egui's own width, its label's and padding; button.body(NONE).min_size[0] is not applied",
        );
        // The companion crate's, of two lines, whose box the theme can ask to be even
        // (`button.even_label_box`).
        demo::widget(reg, ui, Role::Button, normal, "button (two lines)", |ui| {
            ui.add(ThemedButton::new("Two\nlines").min_size(min))
        });
    });

    // The companion crate's tool buttons in two groups, the line between them the theme's.
    caption(reg, ui, "Tool bar (Role::Toolbar)");
    demo::scoped_container(
        reg,
        ui,
        Role::Toolbar,
        normal,
        "tool bar",
        |ui, bar, reg| {
            ui.horizontal(|ui| {
                let tool = |ui: &mut egui::Ui, reg: &mut Registry, label| {
                    bar.add(reg, ui, "tool button", |ui| {
                        ui.add(ThemedButton::new(label).kind(ButtonKind::Tool))
                    })
                };
                tool(ui, reg, "Cut");
                let last = tool(ui, reg, "Copy");
                bar.add(reg, ui, "tool bar separator", |ui| {
                    demo::tool_separator(ui, last.rect.y_range())
                });
                tool(ui, reg, "Find");
            })
            .response
        },
    );

    // egui's own buttons in the two scopes, each with its own flag for the chosen one.
    caption(
        reg,
        ui,
        "Disabled tabs (Role::Tab) and a disabled tool button that is on (Role::Toolbar)",
    );
    ui.horizontal_wrapped(|ui| {
        let off = RoleVariant::Disabled;
        for (on, label) in [(false, "Disabled tab"), (true, "Disabled tab, chosen")] {
            demo::scoped(reg, ui, Role::Tab, off, "tab (disabled)", |ui| {
                ui.add_enabled(false, Button::new(label).selected(on))
            });
        }
        demo::scoped(
            reg,
            ui,
            Role::Toolbar,
            RoleVariant::SelectedDisabled,
            "tool button (disabled, on)",
            |ui| ui.add_enabled(false, Button::new("Disabled, on").selected(true)),
        );
    });

    caption(reg, ui, "Selectable (the base style)");
    ui.horizontal_wrapped(|ui| {
        let selected = state.selectable == 0;
        let r = demo::base(reg, ui, "Button::selectable", |ui| {
            ui.add(Button::selectable(selected, "Button::selectable"))
        });
        if r.clicked() {
            state.selectable = 0;
        }
        let selected = state.selectable == 1;
        let r = demo::base(reg, ui, "ui.selectable_label", |ui| {
            ui.selectable_label(selected, "ui.selectable_label")
        });
        if r.clicked() {
            state.selectable = 1;
        }
        demo::base(reg, ui, "ui.selectable_value", |ui| {
            ui.selectable_value(&mut state.selectable, 2, "ui.selectable_value")
        });
    });

    // The companion crate's segmented control (docs/archive/todo_egui-widgets-spec.md §4.4).
    caption(reg, ui, "Segmented control (Role::SegmentedControl)");
    demo::widget(
        reg,
        ui,
        Role::SegmentedControl,
        normal,
        "segmented control",
        |ui| {
            ui.add(SegmentedControl::new(
                &mut state.segment,
                ["Day", "Week", "Month"],
            ))
        },
    );

    caption(reg, ui, "WidgetAtom (the base style)");
    demo::base(reg, ui, "WidgetAtom", |ui| {
        ui.add(egui::WidgetAtom::new(("WidgetAtom", "of two atoms")))
    });

    // The companion crate's switch (docs/archive/todo_egui-widgets-spec.md §4.1).
    caption(reg, ui, "Switch (Role::Switch)");
    ui.horizontal_wrapped(|ui| {
        // Held off, as the disabled one is held on: each shows one state; the next one toggles.
        demo::widget(reg, ui, Role::Switch, normal, "switch (off)", |ui| {
            ui.add(Switch::new(&mut false).label("Off"))
        });
        super::basic::note_switch(reg, r);
        demo::widget(reg, ui, Role::Switch, normal, "switch", |ui| {
            ui.add(Switch::new(&mut state.switch).label("Switch"))
        });
        super::basic::note_switch(reg, r);
        demo::widget(
            reg,
            ui,
            Role::Switch,
            RoleVariant::Disabled,
            "switch (disabled)",
            |ui| ui.add(Switch::new(&mut true).label("Disabled").enabled(false)),
        );
        super::basic::note_switch(reg, r);
    });
}
