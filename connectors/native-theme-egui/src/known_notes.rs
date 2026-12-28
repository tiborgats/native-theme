//! The notes a bundled preset gives from its own values, each taken off by the unit of the 0.8.3
//! spec's egui part that draws its value: a test that asks a bundled preset for no note asks for
//! none outside its preset's list here. The integration test `tests/every_theme_maps.rs` reads
//! this file too, so that the crate keeps one list.

use native_theme::Preset;

use crate::Note;

/// kde-breeze's, in the atlas's order, as `(kind, path)` the note names them: the hinting, which
/// the bundled preset reads of no system, under its mnemonic lines laid as Qt does
/// (`fonts::mnemonic_line` lays them by the light functions); the scroll bar handle's curve of
/// ten steps, which egui's `Easing` lacks, in a `ScrollArea` the application shows itself
/// (`native_scroll` draws it).
const KDE_BREEZE: &[(&str, &str)] = &[
    ("Unread", "typography.rendering.hinting"),
    ("Unmapped", "scrollbar.thumb(NONE).transition"),
];

/// Every other preset's: its menu bar's titles, whose colours at rest and disabled it states
/// none of (`widgets::menu_bar_title_unmapped`), drawn in the menu rows' resting text.
const UNSTATED_TITLES: &[(&str, &str)] = &[
    ("Unread", "menu_bar.item_label(NONE).color"),
    ("Unread", "menu_bar.item_label(DISABLED).color"),
];

/// The notes of `preset`'s own values, as `(kind, path)`.
pub(crate) fn of(preset: Preset) -> &'static [(&'static str, &'static str)] {
    match preset {
        Preset::KdeBreeze => KDE_BREEZE,
        _ => UNSTATED_TITLES,
    }
}

/// `note` as `(kind, path)`, for a kind a preset's list holds.
pub(crate) fn named(note: &Note) -> Option<(&'static str, &'static str)> {
    match note {
        Note::Unmapped { path, .. } => Some(("Unmapped", *path)),
        Note::ValueSaturated { path, .. } => Some(("ValueSaturated", *path)),
        Note::Unread { path, .. } => Some(("Unread", *path)),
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
