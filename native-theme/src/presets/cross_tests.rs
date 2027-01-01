//! What several presets state of one field, each against the row that gives it, and which presets
//! state none of it.

use crate::preset::{Preset, Theme};
use crate::query::ThemeContext;
use crate::reader::SystemOverrides;
use crate::widgets::{ButtonInteraction, ResolvedTheme, SliderInteraction};

/// The macOS presets, oldest first.
const MACOS: [Preset; 3] = [
    Preset::MacosMonterey,
    Preset::MacosTahoe,
    Preset::MacosGoldenGate,
];

/// Every preset, each in both schemes.
fn every_theme() -> Vec<(Preset, ResolvedTheme)> {
    Preset::ALL
        .iter()
        .flat_map(|&preset| {
            [ThemeContext::light(), ThemeContext::dark()]
                .map(|ctx| (preset, Theme::preset(preset).resolve(&ctx)))
        })
        .collect()
}

/// How a button and a slider answer the keys and the pointer: WinUI's (windows.md E144, E145),
/// AppKit's (macos-rows.md F2F-2.1, F2I-9.1, MAC-48.2), GTK's (gnome-rows.md GN-89.25, GN-89.26,
/// GN-92.6) and Qt's, each preset its own, the phones' none. Unstated, a connector ran its
/// toolkit's: the page keys moved a slider on Windows, and a click gave a button on macOS the focus.
#[test]
fn windows_and_macos_state_their_interactions() {
    for (preset, theme) in every_theme() {
        let want = match preset {
            Preset::Windows11 => Some((
                ButtonInteraction::WinUiButton,
                SliderInteraction::WinUiSlider,
            )),
            Preset::Adwaita => Some((ButtonInteraction::GtkButton, SliderInteraction::GtkScale)),
            Preset::KdeBreeze => Some((
                ButtonInteraction::QAbstractButton,
                SliderInteraction::QSlider,
            )),
            _ if MACOS.contains(&preset) => {
                Some((ButtonInteraction::NsButton, SliderInteraction::NsSlider))
            }
            _ => None,
        };
        let stated = theme.button.interaction.zip(theme.slider.interaction);
        assert_eq!(stated, want, "{preset:?}");
        let tab = match preset {
            Preset::Windows11 | Preset::Adwaita | Preset::KdeBreeze => Some(true),
            _ if MACOS.contains(&preset) => Some(false),
            _ => None,
        };
        assert_eq!(theme.button.takes_tab, tab, "{preset:?}");
    }
}

/// Tab reaches macOS' controls with Full Keyboard Access on alone (macos-rows.md F2F-1.1, F2F-1.2),
/// as it does the tool bar's buttons; off and not read are the same. Without the system's answer
/// laid over it every button stayed a Tab stop.
#[test]
fn full_keyboard_access_gives_macos_controls_the_tab() {
    for preset in MACOS {
        for (access, want) in [(Some(true), true), (Some(false), false), (None, false)] {
            let system = SystemOverrides {
                full_keyboard_access: access,
                ..SystemOverrides::default()
            };
            let theme = Theme::preset(preset)
                .with_system_overrides(system)
                .resolve(&ThemeContext::light());
            assert_eq!(theme.button.takes_tab, Some(want), "{preset:?} {access:?}");
        }
    }
}
