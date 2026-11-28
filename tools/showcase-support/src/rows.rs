//! The side panel's pickers' rows: the preset picker's, which the command
//! palette lists too, and the icon-theme picker's. A table row's height
//! under the text scale is [`crate::next::rows`]'s.

use native_theme::icons::{IconSet, IconSetChoice, default_icon_choice};
use native_theme::next::Preset;
use native_theme::theme::Theme;

/// The name the preset picker, the command palette and the status bar give
/// `default`, the desktop's own theme, built on the platform preset
/// `default_preset`: `default (<preset>)`.
#[must_use]
pub fn default_label(default_preset: &str) -> String {
    format!("default ({default_preset})")
}

/// One row of the preset picker: a theme, by the key `--theme` takes and the
/// name the row shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetRow {
    /// The key `--theme` takes: `default`, or the preset's key.
    pub key: String,
    /// The name the row shows.
    pub display_name: String,
}

/// The presets a showcase offers, in the order it offers them: the
/// desktop's own theme, keyed `default` and labelled with `default_preset`,
/// the preset it builds on ([`default_label`]), then the presets meant for
/// this platform (`Theme::list_presets_for_platform`) the 0.8.0 model has a
/// [`Preset`] of, by [`Preset::as_str`] and [`Preset::display_name`], which
/// are what `--theme` takes ([`crate::cli::next_theme_key`]). The community
/// presets of the 0.7.2 model are not offered: their colours are palettes in
/// the 0.8.0 model ([`crate::cli::palette_key`]).
#[must_use]
pub fn preset_rows(default_preset: &str) -> Vec<PresetRow> {
    let default = PresetRow {
        key: "default".to_string(),
        display_name: default_label(default_preset),
    };
    std::iter::once(default)
        .chain(
            Theme::list_presets_for_platform()
                .iter()
                .filter_map(|info| Preset::from_name(info.key))
                .map(|preset| PresetRow {
                    key: preset.as_str().to_string(),
                    display_name: preset.display_name().to_string(),
                }),
        )
        .collect()
}

/// The icon-theme picker's rows for a theme of `icon_set` naming
/// `icon_theme`: its `default` row, where the theme names an icon theme that
/// is available (`default_icon_choice` returns `Default`), then `system`,
/// each of the `installed` freedesktop themes, Lucide and Material. A
/// showcase with a row of its own adds it (gpui inserts its built-in icons
/// after the installed themes).
#[must_use]
pub fn icon_rows(
    icon_set: IconSet,
    icon_theme: Option<&str>,
    installed: &[String],
) -> Vec<IconSetChoice> {
    let default = match default_icon_choice(icon_set, icon_theme) {
        choice @ IconSetChoice::Default(_) => Some(choice),
        _ => None,
    };
    default
        .into_iter()
        .chain([IconSetChoice::System])
        .chain(
            installed
                .iter()
                .map(|name| IconSetChoice::Freedesktop(name.clone())),
        )
        .chain([IconSetChoice::Lucide, IconSetChoice::Material])
        .collect()
}

/// Why the system icon theme is unavailable, `error` being why its
/// detection (`native_theme::detect::system_icon_theme`) failed:
/// `System icon theme: unavailable (<reason>)`. The icon-theme picker's
/// `system` row then reads `system (unavailable)` (`IconSetChoice`'s
/// `Display`): a control's label is short, and the reason, which can run to
/// a reader's whole error, is shown where there is room for it: the
/// picker's hover text and a line on the Icons page in each showcase, and
/// the gpui showcase's Widget Info for the picker.
#[must_use]
pub fn icon_theme_unavailable(error: &native_theme::Error) -> String {
    format!("System icon theme: unavailable ({error})")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    /// `default` first, labelled with the preset it builds on, then this
    /// platform's presets the 0.8.0 model has, in their order, by the keys
    /// and display names the platform's list gives them, each a key
    /// `--theme` takes.
    #[test]
    fn the_preset_rows_start_with_the_desktops_own() {
        let rows = preset_rows("kde-breeze");
        let Some((first, presets)) = rows.split_first() else {
            panic!("no preset row");
        };
        assert_eq!(
            first,
            &PresetRow {
                key: "default".into(),
                display_name: "default (kde-breeze)".into(),
            }
        );
        let offered: Vec<(&str, &str)> = Theme::list_presets_for_platform()
            .iter()
            .filter(|info| Preset::from_name(info.key).is_some())
            .map(|info| (info.key, info.display_name))
            .collect();
        assert!(!offered.is_empty(), "this platform offers no preset");
        let listed: Vec<(&str, &str)> = presets
            .iter()
            .map(|row| (row.key.as_str(), row.display_name.as_str()))
            .collect();
        assert_eq!(listed, offered);
        for row in &rows {
            assert!(crate::cli::next_theme_key(&row.key).is_ok(), "{}", row.key);
        }
    }

    /// A failed detection's reason, in whole.
    #[test]
    fn a_failed_detection_gives_its_reason_in_whole() {
        let failed = native_theme::Error::PlatformUnsupported {
            platform: "the test's failing detection",
        };
        assert_eq!(
            icon_theme_unavailable(&failed),
            "System icon theme: unavailable (platform not supported: the test's failing detection)"
        );
    }

    /// The bundled sets' rows close the list, after `system` and the
    /// installed themes; a `default` row leads it only where the theme names
    /// an available icon theme.
    #[test]
    fn the_icon_rows_are_in_the_pickers_order() {
        let installed = vec!["breeze".to_string(), "Adwaita".to_string()];
        let rows = icon_rows(IconSet::Material, None, &installed);
        assert_eq!(
            rows,
            [
                IconSetChoice::System,
                IconSetChoice::Freedesktop("breeze".into()),
                IconSetChoice::Freedesktop("Adwaita".into()),
                IconSetChoice::Lucide,
                IconSetChoice::Material,
            ]
        );
        // A bundled set is always available, so its `default` row leads.
        let rows = icon_rows(IconSet::Material, Some("material"), &[]);
        assert_eq!(
            rows.first(),
            Some(&IconSetChoice::Default("material".into()))
        );
        assert_eq!(
            rows.iter().rev().take(2).collect::<Vec<_>>(),
            [&IconSetChoice::Material, &IconSetChoice::Lucide]
        );
    }
}
