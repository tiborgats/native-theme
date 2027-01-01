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

/// adwaita's: its scroll bar handle's transition, as kde-breeze's.
const ADWAITA: &[(&str, &str)] = &[("Unmapped", "scrollbar.thumb(NONE).transition")];

/// windows-11's: a scroll area at its end keeps the wheel (`layout.scroll_chaining`), where egui
/// hands it to the one round it.
const WINDOWS_11: &[(&str, &str)] = &[("Unmapped", "layout.scroll_chaining")];

/// Those of a theme that states no colour of its menu bar's titles at rest and disabled
/// (`widgets::menu_bar_title_unmapped`), drawn in the menu rows' resting text: ios-13's and
/// material-3's.
const UNSTATED_TITLES: &[(&str, &str)] = &[
    ("Unread", "menu_bar.item_label(NONE).color"),
    ("Unread", "menu_bar.item_label(DISABLED).color"),
];

/// The macOS presets': windows-11's and the unstated titles', macOS drawing its own menu bar.
const MACOS_TAHOE: &[(&str, &str)] = &[
    ("Unmapped", "layout.scroll_chaining"),
    ("Unread", "menu_bar.item_label(NONE).color"),
    ("Unread", "menu_bar.item_label(DISABLED).color"),
];

/// macos-monterey's: those, and the lines its dark field and segmented control state side by side,
/// which no one `egui::Stroke` holds ([`crate::paint_edges`] draws them).
const MACOS_MONTEREY: &[(&str, &str)] = &[
    ("Unmapped", "layout.scroll_chaining"),
    ("Unread", "menu_bar.item_label(NONE).color"),
    ("Unread", "menu_bar.item_label(DISABLED).color"),
    ("Unmapped", "input.field(NONE).stroke.width"),
    ("Unmapped", "input.field(HOVER).stroke.width"),
    ("Unmapped", "input.field(PRESSED).stroke.width"),
    ("Unmapped", "input.field(DISABLED).stroke.width"),
    ("Unmapped", "segmented_control.track(NONE).stroke.width"),
    ("Unmapped", "segmented_control.segment(HOVER).stroke.width"),
];

/// macos-golden-gate's: macos-tahoe's, the lines its chosen tab and its tool button state at
/// their sides, which no one `egui::Stroke` holds ([`crate::paint_edges`] draws them), and those
/// of its dark menu's and open list's panels, where egui's own popups keep one outline
/// (`style::roles`, `popup_frame`).
const MACOS_GOLDEN_GATE: &[(&str, &str)] = &[
    ("Unmapped", "layout.scroll_chaining"),
    ("Unread", "menu_bar.item_label(NONE).color"),
    ("Unread", "menu_bar.item_label(DISABLED).color"),
    ("Unmapped", "tab.tab(SELECTED).stroke.width"),
    ("Unmapped", "toolbar.button(NONE).stroke.width"),
    ("Unmapped", "menu.panel(NONE).stroke.width"),
    ("Unmapped", "combo_box.list(NONE).stroke.width"),
];

/// The notes of `preset`'s own values, as `(kind, path)`.
pub(crate) fn of(preset: Preset) -> &'static [(&'static str, &'static str)] {
    match preset {
        Preset::KdeBreeze => KDE_BREEZE,
        Preset::Adwaita => ADWAITA,
        Preset::Windows11 => WINDOWS_11,
        Preset::MacosMonterey => MACOS_MONTEREY,
        Preset::MacosTahoe => MACOS_TAHOE,
        Preset::MacosGoldenGate => MACOS_GOLDEN_GATE,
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
