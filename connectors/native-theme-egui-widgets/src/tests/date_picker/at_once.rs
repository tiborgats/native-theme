//! How a date field's calendar comes: as the theme's menus do (`menu.panel.transition`).

use super::*;

/// GNOME's calendar, whose menus take 0 ms, is whole in its first frame, to the steps egui's fade
/// rounds its colours by. Without the code the chosen day comes in by egui's own fade.
#[test]
fn gnomes_calendar_is_whole_in_its_first_frame() -> TestResult {
    let ctx = installed_atlas(&atlas_of(&NtTheme::preset(Preset::Adwaita), |ctx| ctx));
    let same: Change = |picker| picker;
    let mut picker = Picker {
        ctx,
        date: TODAY,
        out: egui::FullOutput::default(),
        opener: egui::Rect::NOTHING,
        changed: false,
    };
    picker.frame(idle(), same);
    let opener = picker.opener.center();
    picker.click(opener, same);
    let fills = |picker: &Picker| -> Result<Vec<egui::Color32>, String> {
        let (cell, _) = picker.day(TODAY)?;
        let lit = picker.lit_in(cell);
        Ok(lit.into_iter().map(|(_, fill)| fill).collect())
    };
    // the pass of the click measures the calendar, and may lay it too
    let mut first = fills(&picker).unwrap_or_default();
    if first.is_empty() {
        picker.frame(idle(), same);
        first = fills(&picker)?;
    }
    for _ in 0..60 {
        picker.frame(idle(), same);
    }
    let rest = fills(&picker)?;
    assert!(!rest.is_empty(), "the chosen day's fill");
    assert_eq!(first.len(), rest.len(), "{first:?}, {rest:?}");
    for (first, rest) in first.into_iter().zip(rest) {
        let near = first
            .to_array()
            .into_iter()
            .zip(rest.to_array())
            .all(|(first, rest)| first.abs_diff(rest) <= 12);
        assert!(near, "{first:?}, at rest {rest:?}");
    }
    Ok(())
}
