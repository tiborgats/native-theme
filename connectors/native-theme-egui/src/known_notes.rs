//! The notes a bundled preset gives from its own values, each taken off by the unit of the 0.8.3
//! spec's egui part that draws its value: a test that asks a bundled preset for no note asks for
//! none outside its preset's list here. The integration test `tests/every_theme_maps.rs` reads
//! this file too, so that the crate keeps one list.

use native_theme::Preset;

use crate::Note;

/// kde-breeze's, in the atlas's order, as `(kind, path)` the note names them: the radio's own
/// focus ring (N4), which egui has no role for (E11 draws it), and the window's, the menu's, the
/// drop-down list's and the tool tip's shadows spread inward (K1 to K6), which the `u8` spread of
/// `egui::Shadow` cannot hold (E10 draws them).
const KDE_BREEZE: &[(&str, &str)] = &[
    ("Unmapped", "radio.indicator(FOCUSED).focus"),
    ("Unmapped", "radio.indicator(FOCUS_VISIBLE).focus"),
    ("ValueSaturated", "window.frame(normal).shadows"),
    ("ValueSaturated", "menu.panel(NONE).shadows"),
    ("ValueSaturated", "combo_box.list(NONE).shadows"),
    ("ValueSaturated", "tooltip.panel.shadows"),
];

/// The notes of `preset`'s own values, as `(kind, path)`.
pub(crate) fn of(preset: Preset) -> &'static [(&'static str, &'static str)] {
    match preset {
        Preset::KdeBreeze => KDE_BREEZE,
        _ => &[],
    }
}

/// `note` as `(kind, path)`, for a kind a preset's list holds.
pub(crate) fn named(note: &Note) -> Option<(&'static str, &'static str)> {
    match note {
        Note::Unmapped { path, .. } => Some(("Unmapped", *path)),
        Note::ValueSaturated { path, .. } => Some(("ValueSaturated", *path)),
        _ => None,
    }
}

/// Whether `notes` are `preset`'s own, in its list's order.
pub(crate) fn are_own(preset: Preset, notes: &[Note]) -> bool {
    notes
        .iter()
        .map(named)
        .eq(of(preset).iter().copied().map(Some))
}

/// The notes in `notes` that `preset`'s own values do not give.
pub(crate) fn unknown(preset: Preset, notes: &[Note]) -> Vec<&Note> {
    notes
        .iter()
        .filter(|note| match named(note) {
            Some(named) => !of(preset).contains(&named),
            None => true,
        })
        .collect()
}
