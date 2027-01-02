//! What the Theme Map's rows report about themselves (showcase-app spec §3.4).
//!
//! A swatch is one ThemeColor field as the installed theme holds it. Where
//! a 0.8.0 theme is installed for the mode, the connector wrote it: the
//! value's claim cites the connector line that writes the field, and the
//! notes name the homes of the 0.8.0 model that line's value is read from
//! -- the globals, and each widget's part, state and property, as the
//! connector reads them (native-theme-gpui native-theme-gpui/mapping.rs, slice_colors and
//! widget_colors) -- and how it is made from them. Where the making branches
//! on the mode, the note says how in both; where it branches on what the
//! theme states, the swatch's "branch" note says which way it went.

use gpui_component::theme::Theme;
use native_theme::{PartStated, ResolvedTheme as NtTheme, WidgetState};
use native_theme_gpui::state_fill_of;

use super::{ColorClaim, WidgetInfo, as_rgba, claim, percent_text, px_text};
use crate::demo::ThemeToken;

/// Where the five series colours come from in the model: nowhere.
const CHART_MODEL: &str = "none: no platform states a chart's series colours";

/// Where the connector takes the five series colours from.
const CHART_SOURCE: &str = "gpui-component's own, what Theme::apply_config gives a theme config that leaves the five chart keys out: its base blue lightened and darkened by 0.2 and 0.4 (gpui-component/theme/schema.rs, ThemeColor::apply_config); the connector takes them from it (native-theme-gpui/colors.rs, assign_charts) and leaves the keys out of the config it stores";

/// `hover_color`, which makes the field from the model's colour.
fn hover(info: WidgetInfo) -> WidgetInfo {
    info.config(
        "hover_color",
        "the colour faded to 90% of its alpha and blended over window.frame(normal).fill (native-theme-gpui/derive.rs, hover_color): gpui-component's own for a theme that states no hover (gpui-component/theme/schema.rs, ThemeColor::apply_config, hover_opacity)",
    )
}

/// The text on a solid status fill, which the field holds as the theme
/// states it, or else the crate's default (1005).
fn status_text(info: WidgetInfo) -> WidgetInfo {
    info.config(
        "unstated",
        "where the theme states no text on the fill (kde-breeze, kde-more.md K121), the crate's default, libadwaita's, which the field holds (RequiredValue::DEFAULT_*); gpui-component's own text pairs with its own fills",
    )
}

/// `active_color`, which makes the field from the model's colour.
fn active(info: WidgetInfo) -> WidgetInfo {
    info.config(
        "active_color",
        "the colour's lightness × 0.9 in light mode and × 0.8 in dark (native-theme-gpui/derive.rs, active_color): gpui-component's own for a theme that states no pressed fill (gpui-component/theme/schema.rs, ThemeColor::apply_config, active_darken)",
    )
}

/// `light_variant`, which makes the field from the model's colour.
fn light(info: WidgetInfo) -> WidgetInfo {
    info.config(
        "light_variant",
        "the colour faded to 80% of its alpha and blended over window.frame(normal).fill, in either mode (native-theme-gpui/derive.rs, light_variant): gpui-component's own (gpui-component/theme/schema.rs, ThemeColor::apply_config, the _light fallbacks)",
    )
}

/// How list_active_border is made, which table_active_border copies.
fn list_active_border(info: WidgetInfo) -> WidgetInfo {
    info.config(
        "derived",
        "button.body(NONE; variant=Primary).fill faded to 60% of its alpha and blended over window.frame(normal).fill (native-theme-gpui/colors.rs, assign_list_table): gpui-component's own, as the model states no selected row's line (gpui-component/theme/schema.rs, ThemeColor::apply_config, list_active_border)",
    )
}

/// One row of the swatch table: the installed value of its field, claimed
/// at the connector line that writes it, and the notes naming the 0.8.0
/// homes the connector reads for it (native-theme-gpui native-theme-gpui/mapping.rs,
/// slice_colors and widget_colors) and how it makes the value from them,
/// where it is not the home's value as it is.
pub struct Row {
    pub value: ColorClaim,
    notes: fn(WidgetInfo) -> WidgetInfo,
}

/// The row of `token`.
pub fn row(t: &Theme, token: ThemeToken) -> Row {
    let (value, notes): (ColorClaim, fn(WidgetInfo) -> WidgetInfo) = match token {
        ThemeToken::Background => (
            claim(
                "value",
                "background",
                t.background,
                "native-theme-gpui/colors.rs:369",
            ),
            |i| i.config("model", "window.frame(normal).fill"),
        ),
        ThemeToken::Foreground => (
            claim(
                "value",
                "foreground",
                t.foreground,
                "native-theme-gpui/colors.rs:362",
            ),
            |i| i.config("model", "colors.window.foreground"),
        ),
        ThemeToken::Accent => (
            claim(
                "value",
                "accent",
                t.accent,
                "native-theme-gpui/colors.rs:376",
            ),
            |i| {
                i.config("model", "menu.item(HOVER).fill").config("derived", "none: the model field as it is. gpui-component's accent is its item highlight, not the platform's accent colour, so it takes the menu's hover (native-theme-gpui/colors.rs, assign_core)")
            },
        ),
        ThemeToken::AccentForeground => (
            claim(
                "value",
                "accent_foreground",
                t.accent_foreground,
                "native-theme-gpui/colors.rs:377",
            ),
            |i| i.config("model", "menu.item_label(HOVER).color"),
        ),
        ThemeToken::Border => (
            claim(
                "value",
                "border",
                t.border,
                "native-theme-gpui/colors.rs:363",
            ),
            |i| i.config("model", "colors.window.border"),
        ),
        ThemeToken::Muted => (
            claim("value", "muted", t.muted, "native-theme-gpui/colors.rs:378"),
            |i| {
                i.config("model", "none: no platform states a fill for a code block, a key cap or a chat bubble").config("source", "window.frame(normal).fill moved toward colors.window.foreground by gpui-component's own step, the share of the way at which its muted lies between its background and its foreground (gpui-component/theme/default-theme.json, muted.background); an unselected InputToken takes tag.container(NONE)'s fill instead (geometry::input_token)")
            },
        ),
        ThemeToken::MutedForeground => (
            claim(
                "value",
                "muted_foreground",
                t.muted_foreground,
                "native-theme-gpui/colors.rs:364",
            ),
            |i| i.config("model", "colors.window.foreground_muted"),
        ),
        ThemeToken::Input => (
            claim("value", "input", t.input, "native-theme-gpui/colors.rs:379"),
            |i| {
                i.config(
                    "model",
                    "input.field(NONE).stroke.color, else colors.window.border",
                )
            },
        ),
        ThemeToken::Ring => (
            claim("value", "ring", t.ring, "native-theme-gpui/colors.rs:365"),
            |i| {
                i.config("model", "colors.focus_ring, focus_ring.stroke.width, focus_ring.trigger").config("derived", "the colour as stated where gpui-component's band is on for any focus; made opaque where the theme says keyboard only or its ring width is not above 0: there ring colours a focused control's border or line and a Tab's keyboard ring, and the band after a key press takes it with its alpha set to 0.5 (native-theme-gpui/colors.rs, ring_colour). gpui-component's own Button, Toggle, Checkbox, Radio and Switch draw their focus look, band or line, only while the last input was the keyboard, so after a key press and until the next pointer move or press, whatever the band's flag (gpui-component/styled.rs, is_focus_visible)")
            },
        ),
        ThemeToken::Selection => (
            claim(
                "value",
                "selection",
                t.selection,
                "native-theme-gpui/colors.rs:380",
            ),
            |i| {
                i.config("model", "colors.text_selection.background").not_themeable(
                    "unfocused",
                    "not mapped: colors.text_selection.unfocused_background and unfocused_foreground, a text selection's colours while its window is not active: an Input hands its editor this one global selection at every render, whatever the window's state, and no text colour for the selected text (gpui-component/input/input.rs, Input::render, set_editor_style), so a selection in an inactive window cannot take others",
                )
            },
        ),
        ThemeToken::Caret => (
            claim("value", "caret", t.caret, "native-theme-gpui/colors.rs:676"),
            |i| i.config("model", "colors.caret"),
        ),
        ThemeToken::Link => (
            claim("value", "link", t.link, "native-theme-gpui/colors.rs:381"),
            |i| i.config("model", "link.label(NONE).color"),
        ),
        ThemeToken::LinkHover => (
            claim(
                "value",
                "link_hover",
                t.link_hover,
                "native-theme-gpui/colors.rs:388",
            ),
            |i| i.config("model", "link.label(HOVER).color"),
        ),
        ThemeToken::LinkActive => (
            claim(
                "value",
                "link_active",
                t.link_active,
                "native-theme-gpui/colors.rs:389",
            ),
            |i| i.config("model", "link.label(PRESSED).color"),
        ),
        ThemeToken::Overlay => (
            claim(
                "value",
                "overlay",
                t.overlay,
                "native-theme-gpui/colors.rs:623",
            ),
            |i| {
                i.config("model", "colors.scrim").config("derived", "transparent black where reduced transparency is asked for: upstream's own colour for no overlay (dialog/dialog.rs:414-416), so no scrim is drawn; else colors.scrim where the theme states it (kde-breeze: kde-more.md K63), and gpui-component's own overlay where not (gpui-component/theme/default-theme.json, overlay; native-theme-gpui/colors.rs, assign_misc_slice)")
            },
        ),
        ThemeToken::Primary => (
            claim(
                "value",
                "primary",
                t.primary,
                "native-theme-gpui/colors.rs:393",
            ),
            |i| i.config("model", "button.body(NONE; variant=Primary).fill"),
        ),
        ThemeToken::PrimaryForeground => (
            claim(
                "value",
                "primary_foreground",
                t.primary_foreground,
                "native-theme-gpui/colors.rs:394",
            ),
            |i| i.config("model", "button.label(NONE; variant=Primary).color"),
        ),
        ThemeToken::PrimaryHover => (
            claim(
                "value",
                "primary_hover",
                t.primary_hover,
                "native-theme-gpui/colors.rs:405",
            ),
            |i| {
                hover(i.config(
                    "model",
                    "button.body(NONE; variant=Primary).fill, window.frame(normal).fill",
                ))
            },
        ),
        ThemeToken::PrimaryActive => (
            claim(
                "value",
                "primary_active",
                t.primary_active,
                "native-theme-gpui/colors.rs:395",
            ),
            |i| active(i.config("model", "button.body(NONE; variant=Primary).fill")),
        ),
        ThemeToken::Secondary => (
            claim(
                "value",
                "secondary",
                t.secondary,
                "native-theme-gpui/colors.rs:426",
            ),
            |i| i.config("model", "button.body(NONE).fill"),
        ),
        ThemeToken::SecondaryForeground => (
            claim(
                "value",
                "secondary_foreground",
                t.secondary_foreground,
                "native-theme-gpui/colors.rs:427",
            ),
            |i| i.config("model", "button.label(NONE).color"),
        ),
        ThemeToken::SecondaryHover => (
            claim(
                "value",
                "secondary_hover",
                t.secondary_hover,
                "native-theme-gpui/mapping.rs:1088",
            ),
            |i| {
                i.config("model", "button.body(HOVER; variant=Flat).fill, else gpui-component's own").config("derived", "the flat button's hovered fill: button.body(HOVER; variant=Flat).fill where a rule states it for HOVER, a rule that names no variant included; where none does, gpui-component's own secondary_hover (native-theme-gpui/mapping.rs, flat_button_states; native-theme-gpui/mapping.rs, theme_color)")
            },
        ),
        ThemeToken::SecondaryActive => (
            claim(
                "value",
                "secondary_active",
                t.secondary_active,
                "native-theme-gpui/mapping.rs:1089",
            ),
            |i| {
                i.config("model", "button.body(PRESSED; variant=Flat).fill, else gpui-component's own").config("derived", "the flat button's pressed fill: button.body(PRESSED; variant=Flat).fill where a rule states it for PRESSED, a rule that names no variant included; where none does, gpui-component's own secondary_active (native-theme-gpui/mapping.rs, flat_button_states; native-theme-gpui/mapping.rs, theme_color)")
            },
        ),
        ThemeToken::Button => (
            claim(
                "value",
                "button",
                t.button,
                "native-theme-gpui/colors.rs:474",
            ),
            |i| {
                i.config("model", "button.body(NONE).fill").config(
                    "copied",
                    "secondary's value (native-theme-gpui/colors.rs, assign_buttons)",
                )
            },
        ),
        ThemeToken::ButtonHover => (
            claim(
                "value",
                "button_hover",
                t.button_hover,
                "native-theme-gpui/mapping.rs:1135",
            ),
            |i| {
                i.config("model", "button.body(HOVER).fill, else button.body(NONE).fill").config("derived", "the push button's own hovered fill, painted in place of the rest fill: button.body(HOVER).fill where a rule states it for HOVER; where none does, gpui-component's own secondary_hover where its theme turns a button on hover, else button.body(NONE).fill (native-theme-gpui/mapping.rs, button_hover_fill; native-theme-gpui/mapping.rs, button_states)")
            },
        ),
        ThemeToken::ButtonActive => (
            claim(
                "value",
                "button_active",
                t.button_active,
                "native-theme-gpui/mapping.rs:1136",
            ),
            |i| {
                i.config("model", "button.body(PRESSED).fill, else button.body(NONE).fill").config("derived", "the push button's own pressed fill, painted in place of the rest fill: button.body(PRESSED).fill where a rule states it for PRESSED; where none does, gpui-component's own secondary_active where its theme turns a button pressed, else button.body(NONE).fill (native-theme-gpui/mapping.rs, button_pressed_fill; native-theme-gpui/mapping.rs, button_states)")
            },
        ),
        ThemeToken::ButtonForeground => {
            (
                claim(
                    "value",
                    "button_foreground",
                    t.button_foreground,
                    "native-theme-gpui/colors.rs:475",
                ),
                |i| {
                    i.config("model", "button.label(NONE).color").config("copied", "secondary_foreground's value (native-theme-gpui/colors.rs, assign_buttons)")
                },
            )
        }
        ThemeToken::ButtonSecondary => (
            claim(
                "value",
                "button_secondary",
                t.button_secondary,
                "native-theme-gpui/colors.rs:476",
            ),
            |i| {
                i.config("model", "button.body(NONE).fill").config(
                    "copied",
                    "secondary's value (native-theme-gpui/colors.rs, assign_buttons)",
                )
            },
        ),
        ThemeToken::ButtonSecondaryHover => (
            claim(
                "value",
                "button_secondary_hover",
                t.button_secondary_hover,
                "native-theme-gpui/mapping.rs:1137",
            ),
            |i| {
                i.config("model", "button.body(HOVER).fill, else button.body(NONE).fill").config("derived", "button_hover's value, the push button's own hovered fill: button.body(HOVER).fill where a rule states it for HOVER; where none does, gpui-component's own secondary_hover where its theme turns a button on hover, else button.body(NONE).fill (native-theme-gpui/mapping.rs, button_hover_fill; native-theme-gpui/mapping.rs, button_states)")
            },
        ),
        ThemeToken::ButtonSecondaryActive => (
            claim(
                "value",
                "button_secondary_active",
                t.button_secondary_active,
                "native-theme-gpui/mapping.rs:1138",
            ),
            |i| {
                i.config("model", "button.body(PRESSED).fill, else button.body(NONE).fill").config("derived", "button_active's value, the push button's own pressed fill: button.body(PRESSED).fill where a rule states it for PRESSED; where none does, gpui-component's own secondary_active where its theme turns a button pressed, else button.body(NONE).fill (native-theme-gpui/mapping.rs, button_pressed_fill; native-theme-gpui/mapping.rs, button_states)")
            },
        ),
        ThemeToken::ButtonSecondaryForeground => {
            (
                claim(
                    "value",
                    "button_secondary_foreground",
                    t.button_secondary_foreground,
                    "native-theme-gpui/colors.rs:477",
                ),
                |i| {
                    i.config("model", "button.label(NONE).color").config("copied", "secondary_foreground's value (native-theme-gpui/colors.rs, assign_buttons)")
                },
            )
        }
        ThemeToken::ButtonPrimary => (
            claim(
                "value",
                "button_primary",
                t.button_primary,
                "native-theme-gpui/colors.rs:479",
            ),
            |i| {
                i.config("model", "button.body(NONE; variant=Primary).fill")
                    .config(
                        "copied",
                        "primary's value (native-theme-gpui/colors.rs, assign_buttons)",
                    )
            },
        ),
        ThemeToken::ButtonPrimaryHover => (
            claim(
                "value",
                "button_primary_hover",
                t.button_primary_hover,
                "native-theme-gpui/colors.rs:416",
            ),
            |i| {
                hover(
                    i.config(
                        "model",
                        "button.body(HOVER; variant=Primary).fill where a rule states it, else button.body(NONE; variant=Primary).fill, window.frame(normal).fill",
                    )
                    .config(
                        "copied",
                        "where no rule states it, primary_hover's value (native-theme-gpui/colors.rs, assign_hovers)",
                    ),
                )
            },
        ),
        ThemeToken::ButtonPrimaryActive => (
            claim(
                "value",
                "button_primary_active",
                t.button_primary_active,
                "native-theme-gpui/colors.rs:417",
            ),
            |i| {
                active(i.config("model", "button.body(PRESSED; variant=Primary).fill where a rule states it, else button.body(NONE; variant=Primary).fill").config(
                    "copied",
                    "where no rule states it, primary_active's value (native-theme-gpui/colors.rs, assign_hovers)",
                ))
            },
        ),
        ThemeToken::ButtonPrimaryForeground => (
            claim(
                "value",
                "button_primary_foreground",
                t.button_primary_foreground,
                "native-theme-gpui/colors.rs:480",
            ),
            |i| {
                i.config("model", "button.label(NONE; variant=Primary).color")
                    .config(
                        "copied",
                        "primary_foreground's value (native-theme-gpui/colors.rs, assign_buttons)",
                    )
            },
        ),
        ThemeToken::ButtonDanger => (
            claim(
                "value",
                "button_danger",
                t.button_danger,
                "native-theme-gpui/colors.rs:482",
            ),
            |i| {
                i.config("model", "colors.error.fill").config(
                    "copied",
                    "danger's value (native-theme-gpui/colors.rs, assign_buttons)",
                )
            },
        ),
        ThemeToken::ButtonDangerHover => {
            (
                claim(
                    "value",
                    "button_danger_hover",
                    t.button_danger_hover,
                    "native-theme-gpui/colors.rs:418",
                ),
                |i| {
                    hover(i.config("model", "colors.error.fill, window.frame(normal).fill").config("copied", "danger_hover's value (native-theme-gpui/colors.rs, assign_buttons)"))
                },
            )
        }
        ThemeToken::ButtonDangerActive => (
            claim(
                "value",
                "button_danger_active",
                t.button_danger_active,
                "native-theme-gpui/colors.rs:483",
            ),
            |i| {
                active(i.config("model", "colors.error.fill").config(
                    "copied",
                    "danger_active's value (native-theme-gpui/colors.rs, assign_buttons)",
                ))
            },
        ),
        ThemeToken::ButtonDangerForeground => (
            claim(
                "value",
                "button_danger_foreground",
                t.button_danger_foreground,
                "native-theme-gpui/colors.rs:484",
            ),
            |i| {
                status_text(i.config("model", "colors.error.foreground").config(
                    "copied",
                    "danger_foreground's value (native-theme-gpui/colors.rs, assign_buttons)",
                ))
            },
        ),
        ThemeToken::ButtonInfo => (
            claim(
                "value",
                "button_info",
                t.button_info,
                "native-theme-gpui/colors.rs:486",
            ),
            |i| {
                i.config("model", "colors.info.fill").config(
                    "copied",
                    "info's value (native-theme-gpui/colors.rs, assign_buttons)",
                )
            },
        ),
        ThemeToken::ButtonInfoHover => (
            claim(
                "value",
                "button_info_hover",
                t.button_info_hover,
                "native-theme-gpui/colors.rs:419",
            ),
            |i| {
                hover(
                    i.config("model", "colors.info.fill, window.frame(normal).fill")
                        .config(
                            "copied",
                            "info_hover's value (native-theme-gpui/colors.rs, assign_buttons)",
                        ),
                )
            },
        ),
        ThemeToken::ButtonInfoActive => (
            claim(
                "value",
                "button_info_active",
                t.button_info_active,
                "native-theme-gpui/colors.rs:487",
            ),
            |i| {
                active(i.config("model", "colors.info.fill").config(
                    "copied",
                    "info_active's value (native-theme-gpui/colors.rs, assign_buttons)",
                ))
            },
        ),
        ThemeToken::ButtonInfoForeground => (
            claim(
                "value",
                "button_info_foreground",
                t.button_info_foreground,
                "native-theme-gpui/colors.rs:488",
            ),
            |i| {
                status_text(i.config("model", "colors.info.foreground").config(
                    "copied",
                    "info_foreground's value (native-theme-gpui/colors.rs, assign_buttons)",
                ))
            },
        ),
        ThemeToken::ButtonSuccess => (
            claim(
                "value",
                "button_success",
                t.button_success,
                "native-theme-gpui/colors.rs:490",
            ),
            |i| {
                i.config("model", "colors.success.fill").config(
                    "copied",
                    "success's value (native-theme-gpui/colors.rs, assign_buttons)",
                )
            },
        ),
        ThemeToken::ButtonSuccessHover => {
            (
                claim(
                    "value",
                    "button_success_hover",
                    t.button_success_hover,
                    "native-theme-gpui/colors.rs:420",
                ),
                |i| {
                    hover(i.config("model", "colors.success.fill, window.frame(normal).fill").config("copied", "success_hover's value (native-theme-gpui/colors.rs, assign_buttons)"))
                },
            )
        }
        ThemeToken::ButtonSuccessActive => (
            claim(
                "value",
                "button_success_active",
                t.button_success_active,
                "native-theme-gpui/colors.rs:491",
            ),
            |i| {
                active(i.config("model", "colors.success.fill").config(
                    "copied",
                    "success_active's value (native-theme-gpui/colors.rs, assign_buttons)",
                ))
            },
        ),
        ThemeToken::ButtonSuccessForeground => (
            claim(
                "value",
                "button_success_foreground",
                t.button_success_foreground,
                "native-theme-gpui/colors.rs:492",
            ),
            |i| {
                status_text(i.config("model", "colors.success.foreground").config(
                    "copied",
                    "success_foreground's value (native-theme-gpui/colors.rs, assign_buttons)",
                ))
            },
        ),
        ThemeToken::ButtonWarning => (
            claim(
                "value",
                "button_warning",
                t.button_warning,
                "native-theme-gpui/colors.rs:494",
            ),
            |i| {
                i.config("model", "colors.warning.fill").config(
                    "copied",
                    "warning's value (native-theme-gpui/colors.rs, assign_buttons)",
                )
            },
        ),
        ThemeToken::ButtonWarningHover => {
            (
                claim(
                    "value",
                    "button_warning_hover",
                    t.button_warning_hover,
                    "native-theme-gpui/colors.rs:421",
                ),
                |i| {
                    hover(i.config("model", "colors.warning.fill, window.frame(normal).fill").config("copied", "warning_hover's value (native-theme-gpui/colors.rs, assign_buttons)"))
                },
            )
        }
        ThemeToken::ButtonWarningActive => {
            (
                claim(
                    "value",
                    "button_warning_active",
                    t.button_warning_active,
                    "native-theme-gpui/colors.rs:422",
                ),
                |i| {
                    active(i.config("model", "colors.warning.fill, window.frame(normal).fill").config(
                    "copied",
                    "warning_active's value (native-theme-gpui/colors.rs, assign_hovers)",
                ))
                },
            )
        }
        ThemeToken::ButtonWarningForeground => (
            claim(
                "value",
                "button_warning_foreground",
                t.button_warning_foreground,
                "native-theme-gpui/colors.rs:495",
            ),
            |i| {
                status_text(i.config("model", "colors.warning.foreground").config(
                    "copied",
                    "warning_foreground's value (native-theme-gpui/colors.rs, assign_buttons)",
                ))
            },
        ),
        ThemeToken::Danger => (
            claim(
                "value",
                "danger",
                t.danger,
                "native-theme-gpui/colors.rs:443",
            ),
            |i| i.config("model", "colors.error.fill"),
        ),
        ThemeToken::DangerForeground => (
            claim(
                "value",
                "danger_foreground",
                t.danger_foreground,
                "native-theme-gpui/colors.rs:444",
            ),
            |i| status_text(i.config("model", "colors.error.foreground")),
        ),
        ThemeToken::DangerHover => (
            claim(
                "value",
                "danger_hover",
                t.danger_hover,
                "native-theme-gpui/colors.rs:406",
            ),
            |i| hover(i.config("model", "colors.error.fill, window.frame(normal).fill")),
        ),
        ThemeToken::DangerActive => (
            claim(
                "value",
                "danger_active",
                t.danger_active,
                "native-theme-gpui/colors.rs:445",
            ),
            |i| active(i.config("model", "colors.error.fill")),
        ),
        ThemeToken::Red => (
            claim("value", "red", t.red, "native-theme-gpui/colors.rs:741"),
            |i| i.config("model", "colors.error.fill"),
        ),
        ThemeToken::RedLight => (
            claim(
                "value",
                "red_light",
                t.red_light,
                "native-theme-gpui/colors.rs:752",
            ),
            |i| light(i.config("model", "colors.error.fill, window.frame(normal).fill")),
        ),
        ThemeToken::Success => (
            claim(
                "value",
                "success",
                t.success,
                "native-theme-gpui/colors.rs:447",
            ),
            |i| i.config("model", "colors.success.fill"),
        ),
        ThemeToken::SuccessForeground => (
            claim(
                "value",
                "success_foreground",
                t.success_foreground,
                "native-theme-gpui/colors.rs:448",
            ),
            |i| status_text(i.config("model", "colors.success.foreground")),
        ),
        ThemeToken::SuccessHover => (
            claim(
                "value",
                "success_hover",
                t.success_hover,
                "native-theme-gpui/colors.rs:407",
            ),
            |i| hover(i.config("model", "colors.success.fill, window.frame(normal).fill")),
        ),
        ThemeToken::SuccessActive => (
            claim(
                "value",
                "success_active",
                t.success_active,
                "native-theme-gpui/colors.rs:449",
            ),
            |i| active(i.config("model", "colors.success.fill")),
        ),
        ThemeToken::Green => (
            claim("value", "green", t.green, "native-theme-gpui/colors.rs:742"),
            |i| i.config("model", "colors.success.fill"),
        ),
        ThemeToken::GreenLight => (
            claim(
                "value",
                "green_light",
                t.green_light,
                "native-theme-gpui/colors.rs:753",
            ),
            |i| light(i.config("model", "colors.success.fill, window.frame(normal).fill")),
        ),
        ThemeToken::Warning => (
            claim(
                "value",
                "warning",
                t.warning,
                "native-theme-gpui/colors.rs:451",
            ),
            |i| i.config("model", "colors.warning.fill"),
        ),
        ThemeToken::WarningForeground => (
            claim(
                "value",
                "warning_foreground",
                t.warning_foreground,
                "native-theme-gpui/colors.rs:452",
            ),
            |i| status_text(i.config("model", "colors.warning.foreground")),
        ),
        ThemeToken::WarningHover => (
            claim(
                "value",
                "warning_hover",
                t.warning_hover,
                "native-theme-gpui/colors.rs:408",
            ),
            |i| hover(i.config("model", "colors.warning.fill, window.frame(normal).fill")),
        ),
        ThemeToken::WarningActive => (
            claim(
                "value",
                "warning_active",
                t.warning_active,
                "native-theme-gpui/colors.rs:414",
            ),
            |i| {
                active(i.config("model", "colors.warning.fill, window.frame(normal).fill").config(
                    "over",
                    "laid over window.frame(normal).fill, as gpui-component lays its own (gpui-component/theme/schema.rs, ThemeColor::apply_config, warning_active)",
                ))
            },
        ),
        ThemeToken::Yellow => (
            claim(
                "value",
                "yellow",
                t.yellow,
                "native-theme-gpui/colors.rs:744",
            ),
            |i| i.config("model", "colors.warning.fill"),
        ),
        ThemeToken::YellowLight => (
            claim(
                "value",
                "yellow_light",
                t.yellow_light,
                "native-theme-gpui/colors.rs:755",
            ),
            |i| light(i.config("model", "colors.warning.fill, window.frame(normal).fill")),
        ),
        ThemeToken::Info => (
            claim("value", "info", t.info, "native-theme-gpui/colors.rs:454"),
            |i| i.config("model", "colors.info.fill"),
        ),
        ThemeToken::InfoForeground => (
            claim(
                "value",
                "info_foreground",
                t.info_foreground,
                "native-theme-gpui/colors.rs:455",
            ),
            |i| status_text(i.config("model", "colors.info.foreground")),
        ),
        ThemeToken::InfoHover => (
            claim(
                "value",
                "info_hover",
                t.info_hover,
                "native-theme-gpui/colors.rs:409",
            ),
            |i| hover(i.config("model", "colors.info.fill, window.frame(normal).fill")),
        ),
        ThemeToken::InfoActive => (
            claim(
                "value",
                "info_active",
                t.info_active,
                "native-theme-gpui/colors.rs:456",
            ),
            |i| active(i.config("model", "colors.info.fill")),
        ),
        ThemeToken::Blue => (
            claim("value", "blue", t.blue, "native-theme-gpui/colors.rs:743"),
            |i| i.config("model", "colors.info.fill"),
        ),
        ThemeToken::BlueLight => (
            claim(
                "value",
                "blue_light",
                t.blue_light,
                "native-theme-gpui/colors.rs:754",
            ),
            |i| light(i.config("model", "colors.info.fill, window.frame(normal).fill")),
        ),
        ThemeToken::List => (
            claim(
                "value",
                "list",
                t.colors.list,
                "native-theme-gpui/colors.rs:499",
            ),
            |i| i.config("model", "list.container(NONE).fill"),
        ),
        ThemeToken::ListActive => (
            claim(
                "value",
                "list_active",
                t.list_active,
                "native-theme-gpui/colors.rs:501",
            ),
            |i| i.config("model", "list.highlight(SELECTED).fill"),
        ),
        ThemeToken::ListActiveBorder => (
            claim(
                "value",
                "list_active_border",
                t.list_active_border,
                "native-theme-gpui/colors.rs:538",
            ),
            |i| {
                list_active_border(i.config(
                    "model",
                    "button.body(NONE; variant=Primary).fill, window.frame(normal).fill",
                ))
            },
        ),
        ThemeToken::ListEven => (
            claim(
                "value",
                "list_even",
                t.list_even,
                "native-theme-gpui/colors.rs:502",
            ),
            |i| i.config("model", "list.row(NONE; alternate=true).fill"),
        ),
        ThemeToken::ListHead => (
            claim(
                "value",
                "list_head",
                t.list_head,
                "native-theme-gpui/colors.rs:508",
            ),
            |i| i.config("model", "list.header(NONE).fill"),
        ),
        ThemeToken::ListHover => (
            claim(
                "value",
                "list_hover",
                t.list_hover,
                "native-theme-gpui/colors.rs:500",
            ),
            |i| {
                i.config("model", "list.highlight(HOVER).fill, else menu.item(HOVER).fill").config("derived", "list.highlight(HOVER).fill where the theme states it; where it does not, gpui-component's own hovered row, its accent at 60% of its alpha, the accent the connector writes being menu.item(HOVER).fill (native-theme-gpui native-theme-gpui/mapping.rs, list_row_hover)")
            },
        ),
        ThemeToken::ListHighlightForeground => (
            claim(
                "value",
                "list_highlight_foreground",
                t.list_highlight_foreground,
                "native-theme-gpui/colors.rs:514",
            ),
            |i| {
                i.config("model", "colors.window.foreground").config("derived", "the model states no colour for the part of a row that matches a search, so the row's resting text colour, foreground's value (native-theme-gpui/colors.rs, assign_list_table)")
            },
        ),
        ThemeToken::Table => (
            claim("value", "table", t.table, "native-theme-gpui/colors.rs:516"),
            |i| i.config("model", "list.container(NONE).fill"),
        ),
        ThemeToken::TableActive => (
            claim(
                "value",
                "table_active",
                t.table_active,
                "native-theme-gpui/colors.rs:518",
            ),
            |i| {
                i.config("model", "list.highlight(SELECTED).fill").config(
                    "copied",
                    "list_active's value (native-theme-gpui/colors.rs, assign_list_table)",
                )
            },
        ),
        ThemeToken::TableActiveBorder => (
            claim(
                "value",
                "table_active_border",
                t.table_active_border,
                "native-theme-gpui/colors.rs:539",
            ),
            |i| {
                list_active_border(i.config("model", "button.body(NONE; variant=Primary).fill, window.frame(normal).fill").config("copied", "list_active_border's value (native-theme-gpui/colors.rs, assign_list_table)"))
            },
        ),
        ThemeToken::TableEven => (
            claim(
                "value",
                "table_even",
                t.table_even,
                "native-theme-gpui/colors.rs:519",
            ),
            |i| {
                i.config("model", "list.row(NONE; alternate=true).fill")
                    .config(
                        "copied",
                        "list_even's value (native-theme-gpui/colors.rs, assign_list_table)",
                    )
            },
        ),
        ThemeToken::TableHead => (
            claim(
                "value",
                "table_head",
                t.table_head,
                "native-theme-gpui/colors.rs:520",
            ),
            |i| i.config("model", "list.header(NONE).fill"),
        ),
        ThemeToken::TableHeadForeground => (
            claim(
                "value",
                "table_head_foreground",
                t.table_head_foreground,
                "native-theme-gpui/colors.rs:524",
            ),
            |i| i.config("model", "list.header_label(NONE).color"),
        ),
        ThemeToken::TableFoot => (
            claim(
                "value",
                "table_foot",
                t.table_foot,
                "native-theme-gpui/colors.rs:550",
            ),
            |i| {
                i.config("model", "window.frame(normal).fill").config("derived", "the model states no footer colour of any kind, so the window's own background (native-theme-gpui/colors.rs, assign_list_table)")
            },
        ),
        ThemeToken::TableFootForeground => (
            claim(
                "value",
                "table_foot_foreground",
                t.table_foot_foreground,
                "native-theme-gpui/colors.rs:529",
            ),
            |i| {
                i.config("model", "colors.window.foreground_muted").config("derived", "the model states no footer colour of any kind, so the muted text colour (native-theme-gpui/colors.rs, assign_list_table)")
            },
        ),
        ThemeToken::TableHover => (
            claim(
                "value",
                "table_hover",
                t.table_hover,
                "native-theme-gpui/colors.rs:517",
            ),
            |i| {
                i.config(
                    "model",
                    "list.highlight(HOVER).fill, else menu.item(HOVER).fill",
                )
                .config(
                    "copied",
                    "list_hover's value (native-theme-gpui/colors.rs, assign_list_table)",
                )
            },
        ),
        ThemeToken::TableRowBorder => (
            claim(
                "value",
                "table_row_border",
                t.table_row_border,
                "native-theme-gpui/colors.rs:527",
            ),
            |i| i.config("model", "list.grid_color"),
        ),
        ThemeToken::Tab => (
            claim("value", "tab", t.tab, "native-theme-gpui/colors.rs:555"),
            |i| i.config("model", "tab.tab(NONE).fill"),
        ),
        ThemeToken::TabActive => (
            claim(
                "value",
                "tab_active",
                t.tab_active,
                "native-theme-gpui/colors.rs:556",
            ),
            |i| i.config("model", "tab.tab(SELECTED).fill"),
        ),
        ThemeToken::TabActiveForeground => (
            claim(
                "value",
                "tab_active_foreground",
                t.tab_active_foreground,
                "native-theme-gpui/colors.rs:557",
            ),
            |i| i.config("model", "tab.label(SELECTED).color"),
        ),
        ThemeToken::TabBar => (
            claim(
                "value",
                "tab_bar",
                t.tab_bar,
                "native-theme-gpui/colors.rs:558",
            ),
            |i| i.config("model", "tab.bar(NONE).fill"),
        ),
        ThemeToken::TabBarSegmented => (
            claim(
                "value",
                "tab_bar_segmented",
                t.tab_bar_segmented,
                "native-theme-gpui/colors.rs:565",
            ),
            |i| i.config("model", "segmented_control.track(NONE).fill"),
        ),
        ThemeToken::TabForeground => (
            claim(
                "value",
                "tab_foreground",
                t.tab_foreground,
                "native-theme-gpui/colors.rs:566",
            ),
            |i| i.config("model", "tab.label(NONE).color"),
        ),
        ThemeToken::Sidebar => (
            claim(
                "value",
                "sidebar",
                t.sidebar,
                "native-theme-gpui/colors.rs:568",
            ),
            |i| i.config("model", "sidebar.container(NONE).fill"),
        ),
        ThemeToken::SidebarForeground => (
            claim(
                "value",
                "sidebar_foreground",
                t.sidebar_foreground,
                "native-theme-gpui/colors.rs:569",
            ),
            |i| i.config("model", "sidebar.item_label(NONE).color"),
        ),
        ThemeToken::SidebarAccent => (
            claim(
                "value",
                "sidebar_accent",
                t.sidebar_accent,
                "native-theme-gpui/colors.rs:570",
            ),
            |i| i.config("model", "sidebar.item(SELECTED).fill"),
        ),
        ThemeToken::SidebarAccentForeground => (
            claim(
                "value",
                "sidebar_accent_foreground",
                t.sidebar_accent_foreground,
                "native-theme-gpui/colors.rs:571",
            ),
            |i| i.config("model", "sidebar.item_label(SELECTED).color"),
        ),
        ThemeToken::SidebarBorder => (
            claim(
                "value",
                "sidebar_border",
                t.sidebar_border,
                "native-theme-gpui/colors.rs:572",
            ),
            |i| {
                i.config(
                    "model",
                    "sidebar.container(NONE).stroke.color, else colors.window.border",
                )
            },
        ),
        ThemeToken::SidebarPrimary => (
            claim(
                "value",
                "sidebar_primary",
                t.sidebar_primary,
                "native-theme-gpui/colors.rs:396",
            ),
            |i| i.config("model", "button.body(NONE; variant=Primary).fill"),
        ),
        ThemeToken::SidebarPrimaryForeground => (
            claim(
                "value",
                "sidebar_primary_foreground",
                t.sidebar_primary_foreground,
                "native-theme-gpui/colors.rs:397",
            ),
            |i| i.config("model", "button.label(NONE; variant=Primary).color"),
        ),
        ThemeToken::Scrollbar => (
            claim(
                "value",
                "scrollbar",
                t.scrollbar,
                "native-theme-gpui/colors.rs:630",
            ),
            |i| i.config("model", "scrollbar.track(NONE).fill"),
        ),
        ThemeToken::ScrollbarThumb => (
            claim(
                "value",
                "scrollbar_thumb",
                t.scrollbar_thumb,
                "native-theme-gpui/colors.rs:631",
            ),
            |i| {
                i.config("model", "scrollbar.thumb(UNFOCUSED_VIEW).fill").config("derived", "scrollbar.thumb(UNFOCUSED_VIEW).fill where the theme states it; where it does not, gpui-component's own scrollbar_thumb (native-theme-gpui native-theme-gpui/mapping.rs, thumb_at_rest)")
            },
        ),
        ThemeToken::ScrollbarThumbHover => (
            claim(
                "value",
                "scrollbar_thumb_hover",
                t.scrollbar_thumb_hover,
                "native-theme-gpui/colors.rs:632",
            ),
            |i| i.config("model", "scrollbar.thumb(HOVER).fill"),
        ),
        ThemeToken::Accordion => (
            claim(
                "value",
                "accordion",
                t.accordion,
                "native-theme-gpui/colors.rs:648",
            ),
            |i| i.config("model", "window.frame(normal).fill"),
        ),
        ThemeToken::GroupBox => (
            claim(
                "value",
                "group_box",
                t.group_box,
                "native-theme-gpui/colors.rs:655",
            ),
            |i| {
                i.config("model", "button.body(NONE).fill, window.frame(normal).fill").config("derived", "button.body(NONE).fill faded to 40% of its alpha in light mode and to 30% in dark, blended over window.frame(normal).fill (native-theme-gpui/colors.rs, assign_misc): gpui-component's own, as the model states no group box fill (gpui-component/theme/schema.rs, ThemeColor::apply_config, group_box.background)")
            },
        ),
        ThemeToken::GroupBoxForeground => (
            claim(
                "value",
                "group_box_foreground",
                t.group_box_foreground,
                "native-theme-gpui/colors.rs:613",
            ),
            |i| i.config("model", "colors.window.foreground"),
        ),
        ThemeToken::Chart1 => (
            claim(
                "value",
                "chart_1",
                t.chart_1,
                "native-theme-gpui/colors.rs:605",
            ),
            |i| {
                i.config("model", CHART_MODEL)
                    .config("source", CHART_SOURCE)
            },
        ),
        ThemeToken::Chart2 => (
            claim(
                "value",
                "chart_2",
                t.chart_2,
                "native-theme-gpui/colors.rs:606",
            ),
            |i| {
                i.config("model", CHART_MODEL)
                    .config("source", CHART_SOURCE)
            },
        ),
        ThemeToken::Chart3 => (
            claim(
                "value",
                "chart_3",
                t.chart_3,
                "native-theme-gpui/colors.rs:607",
            ),
            |i| {
                i.config("model", CHART_MODEL)
                    .config("source", CHART_SOURCE)
            },
        ),
        ThemeToken::Chart4 => (
            claim(
                "value",
                "chart_4",
                t.chart_4,
                "native-theme-gpui/colors.rs:608",
            ),
            |i| {
                i.config("model", CHART_MODEL)
                    .config("source", CHART_SOURCE)
            },
        ),
        ThemeToken::Chart5 => (
            claim(
                "value",
                "chart_5",
                t.chart_5,
                "native-theme-gpui/colors.rs:609",
            ),
            |i| {
                i.config("model", CHART_MODEL)
                    .config("source", CHART_SOURCE)
            },
        ),
        ThemeToken::ChartBullish => (
            claim(
                "value",
                "chart_bullish",
                t.chart_bullish,
                "native-theme-gpui/colors.rs:458",
            ),
            |i| i.config("model", "colors.success.fill"),
        ),
        ThemeToken::ChartBearish => (
            claim(
                "value",
                "chart_bearish",
                t.chart_bearish,
                "native-theme-gpui/colors.rs:459",
            ),
            |i| i.config("model", "colors.error.fill"),
        ),
        ThemeToken::ChartGrid => (
            claim(
                "value",
                "chart_grid",
                t.chart_grid,
                "native-theme-gpui/colors.rs:545",
            ),
            |i| i.config("model", "separator.color"),
        ),
        ThemeToken::DescriptionListLabel => (
            claim(
                "value",
                "description_list_label",
                t.description_list_label,
                "native-theme-gpui/colors.rs:657",
            ),
            |i| {
                i.config("model", "colors.window.border, window.frame(normal).fill").config("derived", "colors.window.border faded to 20% of its alpha and blended over window.frame(normal).fill (native-theme-gpui/colors.rs, assign_misc): gpui-component's own, as the model states no label cell fill (gpui-component/theme/schema.rs, ThemeColor::apply_config, description_list.label.background)")
            },
        ),
        ThemeToken::DescriptionListLabelForeground => (
            claim(
                "value",
                "description_list_label_foreground",
                t.description_list_label_foreground,
                "native-theme-gpui/colors.rs:614",
            ),
            |i| i.config("model", "colors.window.foreground_muted"),
        ),
        ThemeToken::DragBorder => (
            claim(
                "value",
                "drag_border",
                t.drag_border,
                "native-theme-gpui/colors.rs:640",
            ),
            |i| {
                i.config("model", "button.body(NONE; variant=Primary).fill").config("derived", "button.body(NONE; variant=Primary).fill faded to 65% of its alpha, so translucent (native-theme-gpui/colors.rs, assign_misc_slice): gpui-component's own, as the model states no drag line (gpui-component/theme/schema.rs, ThemeColor::apply_config, drag_border)")
            },
        ),
        ThemeToken::DropTarget => (
            claim(
                "value",
                "drop_target",
                t.drop_target,
                "native-theme-gpui/colors.rs:641",
            ),
            |i| {
                i.config("model", "button.body(NONE; variant=Primary).fill").config("derived", "button.body(NONE; variant=Primary).fill faded to 20% of its alpha, so translucent (native-theme-gpui/colors.rs, assign_misc_slice): gpui-component's own, as the model states no drop target (gpui-component/theme/schema.rs, ThemeColor::apply_config, drop_target.background)")
            },
        ),
        ThemeToken::Popover => (
            claim(
                "value",
                "popover",
                t.popover,
                "native-theme-gpui/colors.rs:645",
            ),
            |i| i.config("model", "popover.panel.fill"),
        ),
        ThemeToken::PopoverForeground => (
            claim(
                "value",
                "popover_foreground",
                t.popover_foreground,
                "native-theme-gpui/colors.rs:646",
            ),
            |i| i.config("model", "popover.text.color"),
        ),
        ThemeToken::ProgressBar => (
            claim(
                "value",
                "progress_bar",
                t.progress_bar,
                "native-theme-gpui/colors.rs:673",
            ),
            |i| i.config("model", "progress_bar.fill(NONE).fill"),
        ),
        ThemeToken::Skeleton => (
            claim(
                "value",
                "skeleton",
                t.skeleton,
                "native-theme-gpui/colors.rs:634",
            ),
            |i| i.config("model", "button.body(NONE).fill"),
        ),
        ThemeToken::SliderBar => (
            claim(
                "value",
                "slider_bar",
                t.slider_bar,
                "native-theme-gpui/colors.rs:660",
            ),
            |i| i.config("model", "slider.active_track(NONE).fill"),
        ),
        ThemeToken::SliderThumb => (
            claim(
                "value",
                "slider_thumb",
                t.slider_thumb,
                "native-theme-gpui/colors.rs:661",
            ),
            |i| i.config("model", "slider.thumb(NONE).fill"),
        ),
        ThemeToken::Switch => (
            claim(
                "value",
                "switch",
                t.switch,
                "native-theme-gpui/colors.rs:664",
            ),
            |i| {
                i.config("model", "switch.track(NONE).fill").config("derived", "none: the model field as it is. ThemeColor has no field for a checked switch, so the connector maps switch.track(CHECKED).fill nowhere (native-theme-gpui/colors.rs, assign_misc)")
            },
        ),
        ThemeToken::SwitchThumb => (
            claim(
                "value",
                "switch_thumb",
                t.switch_thumb,
                "native-theme-gpui/colors.rs:670",
            ),
            |i| i.config("model", "switch.thumb(CHECKED).fill"),
        ),
        ThemeToken::StatusBar => (
            claim(
                "value",
                "status_bar",
                t.status_bar,
                "native-theme-gpui/colors.rs:679",
            ),
            |i| i.config("model", "status_bar.bar.fill"),
        ),
        ThemeToken::StatusBarBorder => (
            claim(
                "value",
                "status_bar_border",
                t.status_bar_border,
                "native-theme-gpui/colors.rs:680",
            ),
            |i| {
                i.config(
                    "model",
                    "status_bar.bar.stroke.color, else colors.window.border",
                )
            },
        ),
        ThemeToken::TitleBar => (
            claim(
                "value",
                "title_bar",
                t.title_bar,
                "native-theme-gpui/colors.rs:575",
            ),
            |i| {
                i.config(
                    "model",
                    "window.title_bar(normal).fill, else gpui-component's own",
                )
            },
        ),
        ThemeToken::TitleBarBorder => (
            claim(
                "value",
                "title_bar_border",
                t.title_bar_border,
                "native-theme-gpui/colors.rs:576",
            ),
            |i| {
                i.config(
                    "model",
                    "window.title_bar(normal)'s bottom line, none where it states none (native-theme-gpui/mapping.rs, title_bar_foot), else window.frame(normal).stroke.color, else gpui-component's own",
                )
            },
        ),
        ThemeToken::WindowBorder => (
            claim(
                "value",
                "window_border",
                t.window_border,
                "native-theme-gpui/colors.rs:577",
            ),
            |i| {
                i.config(
                    "model",
                    "window.frame(normal).stroke.color, else gpui-component's own",
                )
            },
        ),
        ThemeToken::Magenta => (
            claim(
                "value",
                "magenta",
                t.magenta,
                "native-theme-gpui/colors.rs:745",
            ),
            |i| {
                i.config("model", "none: the model states no magenta").config("source", "gpui-component's own, which ThemeColor::apply_config gives every theme (gpui-component/theme/theme_color.rs, ThemeColor::light and ThemeColor::dark; gpui-component/theme/schema.rs, apply_color!(magenta))")
            },
        ),
        ThemeToken::MagentaLight => (
            claim(
                "value",
                "magenta_light",
                t.magenta_light,
                "native-theme-gpui/colors.rs:756",
            ),
            |i| {
                light(i.config("model", "window.frame(normal).fill").config("derived", "magenta as its own swatch states it, through light_variant (native-theme-gpui/colors.rs, assign_base_lights)"))
            },
        ),
        ThemeToken::Cyan => (
            claim("value", "cyan", t.cyan, "native-theme-gpui/colors.rs:746"),
            |i| {
                i.config("model", "none: the model states no cyan").config("source", "gpui-component's own, which ThemeColor::apply_config gives every theme (gpui-component/theme/theme_color.rs, ThemeColor::light and ThemeColor::dark; gpui-component/theme/schema.rs, apply_color!(cyan))")
            },
        ),
        ThemeToken::CyanLight => (
            claim(
                "value",
                "cyan_light",
                t.cyan_light,
                "native-theme-gpui/colors.rs:757",
            ),
            |i| {
                light(i.config("model", "window.frame(normal).fill").config("derived", "cyan as its own swatch states it, through light_variant (native-theme-gpui/colors.rs, assign_base_lights)"))
            },
        ),
    };
    Row { value, notes }
}

/// Whether the connector writes `field` as one of the 12 base-palette
/// colours, which a `ThemeConfig` cannot carry.
fn base_palette(field: &str) -> bool {
    matches!(
        field,
        "red"
            | "red_light"
            | "green"
            | "green_light"
            | "blue"
            | "blue_light"
            | "yellow"
            | "yellow_light"
            | "magenta"
            | "magenta_light"
            | "cyan"
            | "cyan_light"
    )
}

/// Whether `token` is made from secondary_active, which the connector takes
/// from `button.body(PRESSED).fill` where a rule states it for `PRESSED`
/// and makes through `active_color` where none does
/// (native-theme-gpui/colors.rs, assign_secondary; native-theme-gpui
/// native-theme-gpui/mapping.rs, slice_colors).
fn reads_secondary_active(token: ThemeToken) -> bool {
    matches!(
        token,
        ThemeToken::SecondaryActive | ThemeToken::ButtonActive | ThemeToken::ButtonSecondaryActive
    )
}

/// Whether `token` is made from list_hover, which the connector takes from
/// `list.highlight(HOVER).fill` where the theme states it and leaves
/// gpui-component's own hovered row where it does not (native-theme-gpui
/// native-theme-gpui/mapping.rs, list_row_hover).
fn reads_list_hover(token: ThemeToken) -> bool {
    matches!(token, ThemeToken::ListHover | ThemeToken::TableHover)
}

/// The "branch" note of `token`'s swatch, where the connector's making of it
/// branches on what the installed 0.8.0 theme states: `pressed`, whether a
/// rule states `button.body(PRESSED).fill` (its `from_state`), and `hover`,
/// whether the theme states `list.highlight(HOVER).fill`; `None` for a
/// token made one way only.
pub fn branch_note(token: ThemeToken, pressed: bool, hover: bool) -> Option<&'static str> {
    if reads_secondary_active(token) {
        return Some(if pressed {
            "a rule states button.body(PRESSED).fill, so secondary_active is that colour as it is: active_color is not applied"
        } else {
            "no rule states button.body(PRESSED).fill, so secondary_active is button.body(NONE).fill through active_color"
        });
    }
    if reads_list_hover(token) {
        return Some(if hover {
            "the theme states list.highlight(HOVER).fill, so list_hover is that colour as it is"
        } else {
            "the theme states no list.highlight(HOVER).fill, so list_hover is gpui-component's own hovered row: menu.item(HOVER).fill, the accent the connector writes, at 60% of its alpha (native-theme-gpui native-theme-gpui/mapping.rs, list_row_hover; gpui-component theme/schema.rs, ThemeColor::apply_config)"
        });
    }
    None
}

/// The "branch" note of `token`'s swatch where it is one of the title bar's
/// and the window frame's colours, which the connector takes from the theme
/// where `r` states them and leaves gpui-component's own where it does not
/// (`native_theme_gpui::geometry::title_bar_unmapped` names those homes:
/// core's `OsColors::kde_title_bar_unread`); `None` for another token.
pub fn title_bar_note(token: ThemeToken, r: &NtTheme) -> Option<&'static str> {
    let bar = r.window.title_bar(native_theme::WindowState::default());
    let own_foot = bar.stated.contains(native_theme::PartStated::STROKE);
    let (home, stated, unstated) = match token {
        ThemeToken::TitleBarBorder if own_foot => (
            "window.title_bar(normal).stroke.color",
            "the theme states window.title_bar(normal).stroke, so the field is its bottom line's colour, transparent where it draws none, as it is",
            "the theme states window.title_bar(normal).stroke in gradients alone at the foot, which gpui does not draw there, so the field is gpui-component's own window_border, which no colour stands in for (native-theme-gpui/mapping.rs, title_bar_foot)",
        ),
        ThemeToken::TitleBar => (
            "window.title_bar(normal).fill",
            "the theme states window.title_bar(normal).fill, so title_bar is that colour as it is",
            "the theme states no window.title_bar(normal).fill, a scheme colour the reader could not read, so title_bar is gpui-component's own, which no colour stands in for (native-theme-gpui/mapping.rs, widget_colors; gpui-component/theme/theme_color.rs, ThemeColor::light and ThemeColor::dark)",
        ),
        ThemeToken::TitleBarBorder | ThemeToken::WindowBorder => (
            "window.frame(normal).stroke.color",
            "the theme states window.frame(normal).stroke as one line, so the field is its colour as it is",
            "the theme states no line of window.frame(normal).stroke gpui draws in one colour, a scheme colour the reader could not read among them, so the field is gpui-component's own, which no colour stands in for (native-theme-gpui/mapping.rs, widget_colors; gpui-component/theme/theme_color.rs, ThemeColor::light and ThemeColor::dark)",
        ),
        _ => return None,
    };
    let unread = native_theme_gpui::geometry::title_bar_unmapped(r)
        .iter()
        .any(|unmapped| unmapped.home() == home);
    Some(if unread { unstated } else { stated })
}

/// A swatch's "translucent" note, where `value` is not opaque as its colour
/// text prints it (`as_rgba`: an alpha byte below 255): its alpha, and that
/// the page's background shows through.
pub fn translucent_note(value: gpui::Hsla) -> Option<String> {
    (as_rgba(value).to_srgb8()[3] < u8::MAX).then(|| {
        format!(
            "{} alpha: the swatch paints it over the page's background, which shows through",
            percent_text(value.a)
        )
    })
}

/// The Theme Map's swatch of `token`. `native` is the 0.8.0 theme installed
/// for the current mode, if one is, which is when the connector wrote the
/// value.
pub fn swatch(t: &Theme, token: ThemeToken, native: Option<&NtTheme>) -> WidgetInfo {
    let Row { value, notes } = row(t, token);
    let field = value.field;
    let hex = as_rgba(value.value);
    let translucent = translucent_note(value.value);
    let info = WidgetInfo::new("ThemeColor").variant(field);
    let info = if let Some(r) = native {
        let info = notes(info.color(value));
        let branch = branch_note(
            token,
            matches!(
                state_fill_of(
                    &r.button.body(WidgetState::PRESSED),
                    "button.body(PRESSED).fill"
                ),
                Ok(Some(_))
            ),
            r.list
                .highlight(WidgetState::HOVER)
                .stated
                .contains(PartStated::FILL),
        );
        let info = match branch.or_else(|| title_bar_note(token, r)) {
            Some(note) => info.config("branch", note),
            None => info,
        };
        if base_palette(field) {
            info.config("installed", "theme_color_of writes it, and a ThemeConfig cannot carry it, so the connector writes it again after every rebuild upstream makes (native-theme-gpui/lib.rs, repair_base_palette)")
        } else {
            info.config("installed", "native_theme_gpui::to_theme puts it on the Theme as theme_color_of wrote it, and the ThemeConfig stored for a light/dark switch carries it as hex, so after a switch it is rounded to 8 bits a channel (native-theme-gpui native-theme-gpui/mapping.rs, to_theme; native-theme-gpui/config.rs, theme_color_to_config_colors)")
        }
    } else {
        info.instance(
            "value",
            format!(
                "{hex}, gpui-component's own: no native theme is installed for this mode, so the connector wrote none of this page's values"
            ),
        )
    };
    let info = match translucent {
        Some(note) => info.instance("translucent", note),
        None => info,
    };
    info.color(claim("frame", "border", t.border, "showcase"))
        .color(claim(
            "label",
            "foreground",
            t.foreground,
            "gpui-component/label.rs:265",
        ))
        .not_themeable(
            "geometry",
            format!(
                "none: a {}px square, SWATCH_SIZE, the showcase's own choice rather than a platform's, as the theme states no swatch (unstated-sizes spec §3.1), in its frame, which reads Theme::border, Theme::radius and the platform's layout.border_width (showcase-gpui/support.rs, demo_frame)",
                px_text(crate::pages::SWATCH_SIZE.as_f32())
            ),
        )
        .not_themeable(
            "swatch gaps",
            format!(
                "{}px between two swatches of a row and {}px between the rows, SWATCH_GAP_X and SWATCH_GAP_Y, and {} between the square and its label, SWATCH_LABEL_GAP: the showcase's own choices rather than a platform's, as the theme states no swatch table (unstated-sizes spec §3.1)",
                px_text(crate::pages::SWATCH_GAP_X.as_f32()),
                px_text(crate::pages::SWATCH_GAP_Y.as_f32()),
                super::rems_text(crate::pages::SWATCH_LABEL_GAP, t)
            ),
        )
        .instance("label", format!("{field} {hex}"))
}
