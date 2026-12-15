//! The notes a bundled preset gives from its own values, each taken off by the unit of the 0.8.3
//! spec's egui part that draws its value: a test that asks a bundled preset for no note asks for
//! none outside its preset's list here.

use native_theme::Preset;

use crate::Note;

/// kde-breeze's, in the atlas's order: the radio's own focus ring (N4), which egui has no role
/// for (E11 draws it), and the window's, the menu's, the drop-down list's and the tool tip's
/// shadows spread inward (K1 to K6), which the `u8` spread of `egui::Shadow` cannot hold (E10
/// draws them).
const KDE_BREEZE: &[Note] = &[
    Note::Unmapped {
        path: "radio.indicator(FOCUSED).focus",
    },
    Note::Unmapped {
        path: "radio.indicator(FOCUS_VISIBLE).focus",
    },
    Note::ValueSaturated {
        path: "window.frame(normal).shadows",
    },
    Note::ValueSaturated {
        path: "menu.panel(NONE).shadows",
    },
    Note::ValueSaturated {
        path: "combo_box.list(NONE).shadows",
    },
    Note::ValueSaturated {
        path: "tooltip.panel.shadows",
    },
];

/// The notes of `preset`'s own values.
pub(crate) fn of(preset: Preset) -> &'static [Note] {
    match preset {
        Preset::KdeBreeze => KDE_BREEZE,
        _ => &[],
    }
}

/// The notes in `notes` that `preset`'s own values do not give.
pub(crate) fn unknown(preset: Preset, notes: &[Note]) -> Vec<&Note> {
    notes
        .iter()
        .filter(|note| !of(preset).contains(note))
        .collect()
}
