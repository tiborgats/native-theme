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
    /// `menu.scroll_step_ms`; the page's part alone states none.
    a_menu_scroller_s_time_is_read_back:
    menu.scroll_step_ms = 50;
    ThemePatch::new().widget_rules(WidgetPatchMap::new().menu(MenuPatch::new().scroll_step_ms(50)));
    "[widgets.menu]\nscroll_step_ms = 50\n";
    "[widgets.menu]\npage_scroll = 0.9\n"
}

a_field_is_read_back! {
    /// `menu.page_scroll`; the scroller's time alone states none.
    a_page_key_s_part_of_a_menu_is_read_back:
    menu.page_scroll = 0.9;
    ThemePatch::new().widget_rules(WidgetPatchMap::new().menu(MenuPatch::new().page_scroll(0.9)));
    "[widgets.menu]\npage_scroll = 0.9\n";
    "[widgets.menu]\nscroll_step_ms = 50\n"
}

a_field_is_read_back! {
    /// `timings.menu_linger_ms`; a tooltip's stay alone states none.
    a_menu_s_stay_is_read_back:
    timings.menu_linger_ms = 118;
    ThemePatch::new().timings(TimingsPatch::new().menu_linger_ms(118));
    "[timings]\nmenu_linger_ms = 118\n";
    "[timings]\ntooltip_linger_ms = 118\n"
}

a_field_is_read_back! {
    /// `dialog.scrim_transition`; the fade of the panel alone states none.
    a_dialog_s_dimming_is_read_back:
    dialog.scrim_transition = Transition {
        duration_ms: 241,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    ThemePatch::new().widget_rules(WidgetPatchMap::new().dialog(
        DialogPatch::new().scrim_transition(Transition {
            duration_ms: 241,
            delay_ms: 0,
            timing: Timing::Linear,
        }),
    ));
    "[widgets.dialog]\nscrim_transition = { duration_ms = 241, delay_ms = 0, timing = \"linear\" }\n";
    "[widgets.dialog]\nentrance_fade_transition = { duration_ms = 241, delay_ms = 0, timing = \"linear\" }\n"
}

/// The numbers a theme file is refused for, each by its path.
#[test]
fn numbers_out_of_their_range_are_refused() -> TestResult {
    for (file, path) in [
        (
            "[widgets.menu]\nscroll_step_ms = 0\n",
            "menu.scroll_step_ms",
        ),
        ("[widgets.menu]\npage_scroll = 1.5\n", "menu.page_scroll"),
    ] {
        let refused = invalid(ThemePatch::from_toml(file))?;
        assert_eq!(refused, format!("widgets.{path}"), "{file}");
    }
    Ok(())
}

a_field_is_read_back! {
    /// `button.takes_tab`, a stated `false` included; the interaction alone states none.
    whether_tab_reaches_the_buttons_is_read_back:
    button.takes_tab = false;
    ThemePatch::new().widget_rules(WidgetPatchMap::new().button(ButtonPatch::new().takes_tab(false)));
    "[widgets.button]\ntakes_tab = false\n";
    "[widgets.button]\ninteraction = \"ns_button\"\n"
}
