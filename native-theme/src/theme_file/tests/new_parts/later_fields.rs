//! The fields 0.8.4 adds last, each patched, written to a theme file and read back as
//! `new_parts` has it.

use super::*;

use crate::patch::{ButtonPatch, SliderPatch, SwitchRule};
use crate::{ButtonInteraction, SliderInteraction};

/// WinUI's, AppKit's and GTK's variant of a button's and a slider's interaction, by its name in a
/// theme file.
#[test]
fn a_platform_s_button_and_slider_are_read_back() -> TestResult {
    use ButtonInteraction::{NsButton, WinUiButton};
    for (interaction, name) in [(WinUiButton, "win_ui_button"), (NsButton, "ns_button")] {
        let patch = ThemePatch::new().widget_rules(
            WidgetPatchMap::new().button(ButtonPatch::new().interaction(interaction)),
        );
        let file = format!("[widgets.button]\ninteraction = \"{name}\"\n");
        let theme = read_back(&patch, &file)?;
        assert_eq!(theme.button.interaction, Some(interaction));
    }
    for (interaction, name) in [
        (SliderInteraction::WinUiSlider, "win_ui_slider"),
        (SliderInteraction::NsSlider, "ns_slider"),
        (SliderInteraction::GtkScale, "gtk_scale"),
    ] {
        let patch = ThemePatch::new().widget_rules(
            WidgetPatchMap::new().slider(SliderPatch::new().interaction(interaction)),
        );
        let file = format!("[widgets.slider]\ninteraction = \"{name}\"\n");
        let theme = read_back(&patch, &file)?;
        assert_eq!(theme.slider.interaction, Some(interaction));
    }
    Ok(())
}

parts_are_read_back! {
    /// `switch.container`.
    a_switch_s_container_is_read_back: switch.container, SwitchRule;
    /// `switch.on_mark`.
    a_switch_s_mark_for_on_is_read_back: switch.on_mark, SwitchRule;
    /// `switch.off_mark`.
    a_switch_s_mark_for_off_is_read_back: switch.off_mark, SwitchRule;
}

a_field_is_read_back! {
    /// `button.takes_tab`, a stated `false` included; the interaction alone states none.
    whether_tab_reaches_the_buttons_is_read_back:
    button.takes_tab = false;
    ThemePatch::new().widget_rules(WidgetPatchMap::new().button(ButtonPatch::new().takes_tab(false)));
    "[widgets.button]\ntakes_tab = false\n";
    "[widgets.button]\ninteraction = \"ns_button\"\n"
}
