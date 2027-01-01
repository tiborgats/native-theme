//! The gpui_component::theme::ThemeConfig parts of the mapping.
//!
//! Maps native-theme's resolved font and geometry settings to gpui-component's
//! `ThemeConfig`, which controls per-theme font family, font size, radius,
//! shadow settings, and the colours as hex strings: 123 of `ThemeColor`'s 140
//! fields (see [`theme_color_to_config_colors`]).
//!
//! Upstream citations in this module are verified against gpui-component 1.2.0,
//! gpui-base 1.2.0 and gpui 0.3.0, but where one names its version.

use gpui::SharedString;
use gpui_component::highlighter::{HighlightTheme, HighlightThemeStyle, StatusColors};
use gpui_component::theme::{ThemeConfig, ThemeConfigColors, ThemeMode as GpuiThemeMode};

use crate::colors::{hsla_to_hex, over};
use crate::{Mapped, Unmapped, hsla, stated};

/// Write the values `s` onto `config`: its fonts, its radii rounded to whole
/// pixels, `shadow`, and the highlighter style.
pub(crate) fn apply_config_scalars(config: &mut ThemeConfig, s: &crate::ThemeScalars) {
    // Font sizes are in logical pixels (pt-to-px conversion handled during
    // resolution). Scaled (§3.4, §5.3) so Theme::change reproduces the
    // scaled sizes.
    config.font_family = Some(s.font_family.clone());
    config.font_size = Some(s.font_size);
    config.mono_font_family = s.mono_font_family.clone();
    config.mono_font_size = Some(s.mono_font_size);

    config.radius = Some(s.radius.round() as usize);
    config.radius_lg = Some(s.radius_lg.round() as usize);
    config.shadow = Some(s.shadow);
    // Stated, not left None: Theme::change keeps the previous theme's window
    // radius for a config without one (gpui-component
    // src/theme/schema.rs:1127-1129).
    config.window_radius = Some(s.window_radius.round() as usize);

    // D41: the highlighter style for this mode. Theme::change installs a
    // config's highlight as highlight_theme only when it is Some
    // (gpui-component src/theme/schema.rs:1093-1101) and otherwise
    // upstream's default for the mode; to_theme installs this same style
    // directly, so both paths agree.
    config.highlight = Some(s.highlight.clone());
}

/// The highlighter style for `mode` that [`crate::to_theme`] installs
/// and the `ThemeConfig` it stores carries: upstream's default for the mode,
/// with the code editor's fill and its gutter's taken from the theme, the
/// field fill `fill` over the window's `background`.
///
/// A code editor is an `Input` in code mode, whose root upstream fills with
/// `Theme::editor_background` (gpui-component `src/input/input.rs:864-868`):
/// the highlight theme's `editor_background`, a fixed `#ffffff` or `#0a0a0a`
/// in the defaults, else `input_background()`, which is not the platform's
/// field fill (`src/theme/mod.rs:547-561`). The fill is the field's,
/// `input.field(NONE).fill`, as
/// [`geometry::input_fill`](crate::geometry::input_fill) gives a text field.
/// gpui-base paints the gutter as an overlay above text that scrolls under
/// it, in `editor_gutter_background` or else the editor's fill, which it
/// halves in a disabled editor as upstream halves the root's
/// (gpui-base `src/input/base/element.rs:5433-5437`, `:5669-5675`;
/// gpui-component `src/input/input.rs:870-877`). A translucent field fill,
/// as windows-11 states, would show the text through, so there the gutter is
/// that fill composited over `window.frame(normal).fill`; an opaque one is
/// left unset, and the gutter is the editor's fill, halved with it.
///
/// The current line, the line numbers, the invisibles and the syntax colours
/// stay upstream's scheme: the model states none of them. The status
/// colours are `status`, [`status_colors_of`]'s.
pub(crate) fn highlight_style_of(
    fill: gpui::Hsla,
    background: gpui::Hsla,
    mode: GpuiThemeMode,
    status: StatusColors,
) -> HighlightThemeStyle {
    let default = if mode.is_dark() {
        HighlightTheme::default_dark()
    } else {
        HighlightTheme::default_light()
    };
    let mut style = default.style.clone();
    style.editor_background = Some(fill);
    style.editor_gutter_background = (fill.a < 1.0).then(|| over(background, fill));
    style.status = status;
    style
}

/// The status colours of the code editor and the diff: the theme's error,
/// warning, information and success (`colors.<role>.standalone`, the text
/// colour on the window, where stated, else the role's fill); `deleted`,
/// `modified` and `created` the error's, the warning's and the success's;
/// `hint` the window's muted text, `colors.window.foreground_muted`, as no
/// platform has a colour for a hint.
///
/// All ten tints and borders are left unset, so upstream derives each from
/// these colours (gpui-component `src/highlighter/registry.rs`,
/// `StatusColors`: the window's background blended with the colour, the
/// border the colour), also those upstream's dark scheme states as fixed
/// colours. The fields are private, so the value is built from its
/// serialised form, eight keys of `#rrggbbaa` colours; where that fails the
/// error is `colors.error.fill`'s.
pub(crate) fn status_colors_of(r: &native_theme::ResolvedTheme) -> Mapped<StatusColors> {
    let c = &r.colors;
    let role = |s: &native_theme::StatusColors| hsla_to_hex(hsla(s.standalone.unwrap_or(s.fill)));
    let (error, warning, success) = (role(&c.error), role(&c.warning), role(&c.success));
    let hint = hsla_to_hex(hsla(stated(
        c.window.foreground_muted,
        "colors.window.foreground_muted",
    )?));
    let keys = serde_json::json!({
        "error": error,
        "warning": warning,
        "info": role(&c.info),
        "success": success,
        "hint": hint,
        "deleted": error,
        "modified": warning,
        "created": success,
    });
    serde_json::from_value(keys).map_err(|_| Unmapped("colors.error.fill"))
}

/// Convert the [`gpui_component::theme::ThemeColor`] fields to hex strings in a
/// [`ThemeConfigColors`].
///
/// This enables lossless round-tripping through gpui-component's JSON theme
/// serialization format. Each Hsla field is converted to `#rrggbb`, or to
/// `#rrggbbaa` when its alpha is below 1 (D36), so translucent colours such as
/// `overlay`, `drag_border` and `drop_target` survive `Theme::change`.
///
/// `ThemeColor` has 140 fields (gpui-component 0.10.0
/// `src/theme/theme_color.rs:61-347`) and `ThemeConfigColors` 141: the same
/// 140 plus `group_box_title_foreground` (`src/theme/schema.rs:375`), which no
/// `ThemeColor` field feeds. 123 are exported. The 12 base colours (`red`,
/// `blue`, `green`, `yellow`, `magenta`, `cyan` and their `_light` variants)
/// are private in `ThemeConfigColors` (`schema.rs:663-697`) and stay `None`,
/// as do `group_box_title_foreground` and `chart_1` to `chart_5`, which the
/// model does not state.
pub(crate) fn theme_color_to_config_colors(
    tc: &gpui_component::theme::ThemeColor,
) -> ThemeConfigColors {
    let h = |c: gpui::Hsla| -> Option<SharedString> { Some(SharedString::from(hsla_to_hex(c))) };

    // ThemeConfigColors keeps the 12 base-palette fields (red, blue, green,
    // yellow, magenta, cyan and their _light variants) private (gpui-component
    // src/theme/schema.rs:660-694), so this config cannot carry them and
    // Theme::apply_config resets them to ThemeColor::dark()/light() on every
    // rebuild (:708-716, :1103-1107). `apply`'s observer restores them (D43).
    let mut colors = ThemeConfigColors::default();
    colors.accent = h(tc.accent);
    colors.accent_foreground = h(tc.accent_foreground);
    colors.accordion = h(tc.accordion);
    colors.background = h(tc.background);
    colors.border = h(tc.border);
    colors.group_box = h(tc.group_box);
    // group_box_title_foreground: left None; declared at schema.rs:375 but read
    // nowhere in gpui-component (no apply_color! arm, no consumer).
    colors.group_box_foreground = h(tc.group_box_foreground);
    colors.caret = h(tc.caret);
    // chart_1 to chart_5: left None, as the model states no chart colour;
    // `Theme::apply_config` derives them from its own base blue
    // (gpui-component 1.0.0 `theme/schema.rs`, `ThemeColor::apply_config`),
    // the colours `colors::assign_charts` takes from it.
    colors.danger = h(tc.danger);
    colors.danger_active = h(tc.danger_active);
    colors.danger_foreground = h(tc.danger_foreground);
    colors.danger_hover = h(tc.danger_hover);
    colors.description_list_label = h(tc.description_list_label);
    colors.description_list_label_foreground = h(tc.description_list_label_foreground);
    colors.drag_border = h(tc.drag_border);
    colors.drop_target = h(tc.drop_target);
    colors.foreground = h(tc.foreground);
    colors.info = h(tc.info);
    colors.info_active = h(tc.info_active);
    colors.info_foreground = h(tc.info_foreground);
    colors.info_hover = h(tc.info_hover);
    colors.input = h(tc.input);
    colors.link = h(tc.link);
    colors.link_active = h(tc.link_active);
    colors.link_hover = h(tc.link_hover);
    colors.list = h(tc.list);
    colors.list_active = h(tc.list_active);
    colors.list_active_border = h(tc.list_active_border);
    colors.list_even = h(tc.list_even);
    colors.list_head = h(tc.list_head);
    colors.list_hover = h(tc.list_hover);
    colors.list_highlight_foreground = h(tc.list_highlight_foreground);
    colors.muted = h(tc.muted);
    colors.muted_foreground = h(tc.muted_foreground);
    colors.popover = h(tc.popover);
    colors.popover_foreground = h(tc.popover_foreground);
    colors.primary = h(tc.primary);
    colors.primary_active = h(tc.primary_active);
    colors.primary_foreground = h(tc.primary_foreground);
    colors.primary_hover = h(tc.primary_hover);
    colors.progress_bar = h(tc.progress_bar);
    colors.ring = h(tc.ring);
    colors.scrollbar = h(tc.scrollbar);
    colors.scrollbar_thumb = h(tc.scrollbar_thumb);
    colors.scrollbar_thumb_hover = h(tc.scrollbar_thumb_hover);
    colors.secondary = h(tc.secondary);
    colors.secondary_active = h(tc.secondary_active);
    colors.secondary_foreground = h(tc.secondary_foreground);
    colors.secondary_hover = h(tc.secondary_hover);
    colors.selection = h(tc.selection);
    colors.sidebar = h(tc.sidebar);
    colors.sidebar_accent = h(tc.sidebar_accent);
    colors.sidebar_accent_foreground = h(tc.sidebar_accent_foreground);
    colors.sidebar_border = h(tc.sidebar_border);
    colors.sidebar_foreground = h(tc.sidebar_foreground);
    colors.sidebar_primary = h(tc.sidebar_primary);
    colors.sidebar_primary_foreground = h(tc.sidebar_primary_foreground);
    colors.skeleton = h(tc.skeleton);
    colors.slider_bar = h(tc.slider_bar);
    colors.slider_thumb = h(tc.slider_thumb);
    colors.success = h(tc.success);
    colors.success_foreground = h(tc.success_foreground);
    colors.success_hover = h(tc.success_hover);
    colors.success_active = h(tc.success_active);
    colors.chart_bullish = h(tc.chart_bullish);
    colors.chart_bearish = h(tc.chart_bearish);
    colors.chart_grid = h(tc.chart_grid);
    colors.switch = h(tc.switch);
    colors.switch_thumb = h(tc.switch_thumb);
    colors.tab = h(tc.tab);
    colors.tab_active = h(tc.tab_active);
    colors.tab_active_foreground = h(tc.tab_active_foreground);
    colors.tab_bar = h(tc.tab_bar);
    colors.tab_bar_segmented = h(tc.tab_bar_segmented);
    colors.tab_foreground = h(tc.tab_foreground);
    colors.table = h(tc.table);
    colors.table_active = h(tc.table_active);
    colors.table_active_border = h(tc.table_active_border);
    colors.table_even = h(tc.table_even);
    colors.table_head = h(tc.table_head);
    colors.table_head_foreground = h(tc.table_head_foreground);
    colors.table_hover = h(tc.table_hover);
    colors.table_row_border = h(tc.table_row_border);
    colors.title_bar = h(tc.title_bar);
    colors.title_bar_border = h(tc.title_bar_border);
    colors.warning = h(tc.warning);
    colors.warning_active = h(tc.warning_active);
    colors.warning_hover = h(tc.warning_hover);
    colors.warning_foreground = h(tc.warning_foreground);
    colors.overlay = h(tc.overlay);
    colors.window_border = h(tc.window_border);
    colors.button = h(tc.button);
    colors.button_hover = h(tc.button_hover);
    colors.button_active = h(tc.button_active);
    colors.button_foreground = h(tc.button_foreground);
    colors.button_secondary = h(tc.button_secondary);
    colors.button_secondary_hover = h(tc.button_secondary_hover);
    colors.button_secondary_active = h(tc.button_secondary_active);
    colors.button_secondary_foreground = h(tc.button_secondary_foreground);
    colors.button_primary = h(tc.button_primary);
    colors.button_primary_hover = h(tc.button_primary_hover);
    colors.button_primary_active = h(tc.button_primary_active);
    colors.button_primary_foreground = h(tc.button_primary_foreground);
    colors.button_danger = h(tc.button_danger);
    colors.button_danger_hover = h(tc.button_danger_hover);
    colors.button_danger_active = h(tc.button_danger_active);
    colors.button_danger_foreground = h(tc.button_danger_foreground);
    colors.button_info = h(tc.button_info);
    colors.button_info_hover = h(tc.button_info_hover);
    colors.button_info_active = h(tc.button_info_active);
    colors.button_info_foreground = h(tc.button_info_foreground);
    colors.button_success = h(tc.button_success);
    colors.button_success_hover = h(tc.button_success_hover);
    colors.button_success_active = h(tc.button_success_active);
    colors.button_success_foreground = h(tc.button_success_foreground);
    colors.button_warning = h(tc.button_warning);
    colors.button_warning_hover = h(tc.button_warning_hover);
    colors.button_warning_active = h(tc.button_warning_active);
    colors.button_warning_foreground = h(tc.button_warning_foreground);
    colors.status_bar = h(tc.status_bar);
    colors.status_bar_border = h(tc.status_bar_border);
    colors.table_foot = h(tc.table_foot);
    colors.table_foot_foreground = h(tc.table_foot_foreground);
    colors
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::{Mapped, stated};
    use gpui_component::theme::Theme as GpuiTheme;
    use native_theme::{Palette, Preset, ResolvedTheme, Theme, ThemeContext, WindowState};

    /// `preset` resolved for the light or the dark scheme.
    fn resolved(preset: Preset, dark: bool) -> ResolvedTheme {
        let ctx = if dark {
            ThemeContext::dark()
        } else {
            ThemeContext::light()
        };
        Theme::preset(preset).resolve(&ctx)
    }

    /// kde-breeze under the catppuccin-mocha palette, dark.
    fn mocha() -> ResolvedTheme {
        Theme::preset(Preset::KdeBreeze)
            .with_palette(Palette::catppuccin_mocha())
            .resolve(&ThemeContext::dark())
    }

    /// The styled theme of `r` and the `ThemeConfig` it stores in the slot
    /// of its mode.
    fn config_of(r: &ResolvedTheme) -> Mapped<(GpuiTheme, ThemeConfig)> {
        let theme = crate::to_theme(r)?;
        let config = if r.is_dark() {
            (*theme.dark_theme).clone()
        } else {
            (*theme.light_theme).clone()
        };
        Ok((theme, config))
    }

    /// D41: the config carries the highlighter style `to_theme` installs for
    /// its mode, so `Theme::change` to this mode switches code highlighting
    /// and the editor's fill too; the style is upstream's default for the
    /// mode but for the editor's two fills.
    #[test]
    fn the_config_carries_the_installed_highlight_style_for_its_mode() -> Mapped<()> {
        for (dark, default) in [
            (true, HighlightTheme::default_dark()),
            (false, HighlightTheme::default_light()),
        ] {
            let (theme, config) = config_of(&resolved(Preset::KdeBreeze, dark))?;
            let style = &theme.highlight_theme.style;
            assert_eq!(config.highlight.as_ref(), Some(style), "dark {dark}");
            let mut rest = style.clone();
            rest.editor_background = default.style.editor_background;
            rest.editor_gutter_background = default.style.editor_gutter_background;
            rest.status = default.style.status.clone();
            assert_eq!(
                rest, default.style,
                "dark {dark}: more than the editor's fills and the status colours"
            );
        }
        Ok(())
    }

    /// 5194: the code editor's status colours that `apply` installs are the
    /// theme's, compared as 8-bit hex (the serialised route quantises):
    /// error, warning, information and success their standalone text where
    /// stated, else the fill; deleted, modified and created the error's, the
    /// warning's and the success's; the hint the window's muted text. Only
    /// these eight are set, so upstream derives all ten tints and borders
    /// from them.
    #[gpui::test]
    fn the_editor_status_colours_are_the_themes(cx: &mut gpui::TestAppContext) {
        use gpui_component::ActiveTheme as _;
        for dark in [false, true] {
            let r = resolved(Preset::KdeBreeze, dark);
            let applied = cx.update(|cx| {
                gpui_component::init(cx);
                crate::apply(&r, cx)
            });
            assert_eq!(applied, Ok(()), "dark {dark}: the theme maps");
            let c = &r.colors;
            let role = |s: &native_theme::StatusColors| {
                hsla_to_hex(crate::hsla(s.standalone.unwrap_or(s.fill)))
            };
            let muted = c.window.foreground_muted.map(crate::hsla).map(hsla_to_hex);
            cx.update(|cx| {
                let status = cx.theme().highlight_theme.style.status.clone();
                let got = [
                    status.error(cx),
                    status.warning(cx),
                    status.info(cx),
                    status.success(cx),
                    status.deleted(cx),
                    status.modified(cx),
                    status.created(cx),
                ]
                .map(hsla_to_hex);
                let want = [
                    role(&c.error),
                    role(&c.warning),
                    role(&c.info),
                    role(&c.success),
                    role(&c.error),
                    role(&c.warning),
                    role(&c.success),
                ];
                assert_eq!(got, want, "dark {dark}");
                assert_eq!(
                    Some(hsla_to_hex(status.hint(cx))),
                    muted,
                    "dark {dark}: hint"
                );
                let set: Vec<String> = serde_json::to_value(&status)
                    .ok()
                    .and_then(|v| v.as_object().cloned())
                    .map(|o| {
                        o.into_iter()
                            .filter(|(_, v)| !v.is_null())
                            .map(|(k, _)| k)
                            .collect()
                    })
                    .unwrap_or_default();
                let mut set = set;
                set.sort();
                assert_eq!(
                    set,
                    [
                        "created", "deleted", "error", "hint", "info", "modified", "success",
                        "warning"
                    ],
                    "dark {dark}: the tints and borders are upstream's derivation"
                );
            });
        }
    }

    /// The config carries the theme's name and mode, its families, its sizes
    /// in logical pixels (not converted from points again), its radii rounded
    /// to whole pixels (Issue 14: clamped to non-negative), the window's
    /// radius and the shadow.
    #[test]
    fn the_config_carries_the_themes_fonts_and_geometry() -> Mapped<()> {
        let r = mocha();
        let (theme, config) = config_of(&r)?;
        assert_eq!(config.name.to_string(), r.name.to_string());
        assert_eq!(config.mode, GpuiThemeMode::Dark);
        assert_eq!(config.font_family.as_ref(), Some(&theme.font_family));
        assert_eq!(
            config.mono_font_family.as_ref(),
            Some(&theme.mono_font_family)
        );
        let (body, mono) = (&r.typography.body, &r.typography.monospace);
        assert_eq!(config.font_size, Some(body.size_px));
        assert_eq!(config.mono_font_size, Some(mono.size_px));
        assert_ne!(
            config.font_size,
            Some(body.size_px * (96.0 / 72.0)),
            "font size should NOT be pt-to-px converted"
        );
        assert_eq!(
            config.radius,
            Some(r.layout.corner_radius.max(0.0).round() as usize)
        );
        assert_eq!(
            config.radius_lg,
            Some(r.layout.corner_radius_lg.max(0.0).round() as usize)
        );
        let window = stated(
            crate::radius_of(&r.window.frame(WindowState::default())),
            "window.frame(normal).corners",
        )?;
        assert_eq!(config.window_radius, Some(window.round() as usize));
        assert_eq!(config.shadow, Some(r.layout.shadow_enabled));
        Ok(())
    }

    /// K4: `Theme::change` reinstalls this config, so it must carry the
    /// native grid colour, or upstream's `border × 0.6` fallback
    /// (`theme/schema.rs:945`) replaces it.
    #[test]
    fn the_config_carries_the_native_chart_grid() -> Mapped<()> {
        let (theme, config) = config_of(&mocha())?;
        assert_eq!(
            config.colors.chart_grid,
            Some(SharedString::from(hsla_to_hex(theme.colors.chart_grid)))
        );
        Ok(())
    }

    /// §5.3, K5: the config copy carries every colour the direct path sets, so
    /// `Theme::change` reproduces the native palette instead of upstream's.
    /// The check names the keys left unset rather than counting the others,
    /// so a key upstream adds and the connector forgets fails by name.
    #[test]
    fn theme_config_colors_export_every_key() -> Result<(), Box<dyn std::error::Error>> {
        let (_, config) = config_of(&mocha())?;
        let c = &config.colors;
        // D36: drag_border is primary at alpha 0.65, so its export carries alpha.
        assert_eq!(
            c.drag_border.as_deref().map(str::len),
            Some(9),
            "translucent colours are exported as #rrggbbaa"
        );
        // Issue 5: ThemeConfigColors is populated.
        for (key, value) in [
            ("background", &c.background),
            ("foreground", &c.foreground),
            ("primary", &c.primary),
            ("danger", &c.danger),
            ("accent", &c.accent),
        ] {
            assert!(value.is_some(), "colors.{key} should be populated");
        }
        let value = serde_json::to_value(c)?;
        let object = value
            .as_object()
            .ok_or("ThemeConfigColors serialises as an object")?;
        let unset: Vec<&str> = object
            .iter()
            .filter(|(_, v)| v.is_null())
            .map(|(k, _)| k.as_str())
            .collect();
        // D43: the 12 private base-palette colours are not exported;
        // group_box_title_foreground has no ThemeColor source; and the five
        // series colours are left to gpui-component's derivation.
        let expected_unset = |key: &str| {
            key.starts_with("base.")
                || key == "group_box.title.foreground"
                || ["chart.1", "chart.2", "chart.3", "chart.4", "chart.5"].contains(&key)
        };
        let charts = unset.iter().filter(|k| k.starts_with("chart.")).count();
        assert_eq!(charts, 5, "the five series colours are unset: {unset:?}");
        let base = unset.iter().filter(|k| k.starts_with("base.")).count();
        assert_eq!(base, 12, "the base palette has 12 keys: {unset:?}");
        let forgotten: Vec<&&str> = unset.iter().filter(|k| !expected_unset(k)).collect();
        assert!(
            forgotten.is_empty(),
            "ThemeConfigColors keys not exported: {forgotten:?}"
        );
        Ok(())
    }

    /// Issue 70: the radius against a known preset value (non-tautological):
    /// adwaita states a corner radius of 9 (`presets/adwaita.rs`,
    /// `CORNER_RADIUS`).
    #[test]
    fn radius_matches_known_preset_value() -> Mapped<()> {
        let (_, config) = config_of(&resolved(Preset::Adwaita, false))?;
        assert_eq!(config.radius, Some(9), "adwaita radius should be 9");
        Ok(())
    }

    /// Issue 50: the config of each theme has its mode and its colours.
    #[test]
    fn multi_preset_config() -> Mapped<()> {
        let breeze = |palette: Palette, ctx: &ThemeContext| {
            Theme::preset(Preset::KdeBreeze)
                .with_palette(palette)
                .resolve(ctx)
        };
        let themes = [
            ("catppuccin-mocha", mocha(), GpuiThemeMode::Dark),
            (
                "catppuccin-latte",
                breeze(Palette::catppuccin_latte(), &ThemeContext::light()),
                GpuiThemeMode::Light,
            ),
            (
                "dracula",
                breeze(Palette::dracula(), &ThemeContext::dark()),
                GpuiThemeMode::Dark,
            ),
            (
                "adwaita",
                resolved(Preset::Adwaita, false),
                GpuiThemeMode::Light,
            ),
        ];
        for (name, r, mode) in &themes {
            let (_, config) = config_of(r)?;
            assert_eq!(config.mode, *mode, "mode mismatch for {name}");
            assert!(
                config.colors.background.is_some(),
                "colors.background missing for {name}"
            );
        }
        Ok(())
    }
}
