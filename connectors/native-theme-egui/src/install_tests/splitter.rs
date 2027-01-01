//! The strip the pointer takes hold of a panel's resizing edge in, under `Role::Splitter`
//! (`splitter.grab_width`).

use native_theme::{Preset, Theme};

use super::{TestResult, pass, patched, theme_atlas};
use crate::{NativeThemeUiExt as _, Note, Role, RoleVariant};

/// The strip egui takes hold of a left panel's right edge in, under `theme`: where it begins and
/// ends, each measured from that edge.
fn strip(theme: &Theme) -> Result<(f32, f32), Box<dyn std::error::Error>> {
    let ctx = egui::Context::default();
    theme_atlas(theme)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    let mut found = None;
    for _ in 0..2 {
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            let edge = ui
                .native_scope(Role::Splitter, RoleVariant::Normal, |ui| {
                    egui::Panel::left("pane")
                        .resizable(true)
                        .show(ui, |ui| ui.label("Pane"))
                        .response
                        .rect
                        .right()
                })
                .inner;
            found = ui.ctx().viewport(|v| {
                v.this_pass
                    .widgets
                    .get_layer(ui.layer_id())
                    .find(|w| w.sense.senses_drag() && w.rect.x_range().contains(edge))
                    .map(|w| (w.rect.left() - edge, w.rect.right() - edge))
            });
        });
    }
    found.ok_or_else(|| "the panel has a strip".into())
}

/// The strip is as wide as the theme states it, half of it to each side of the panel's edge, and
/// as wide as the divider where that is wider. Without the read it is egui's own, 3 to each side.
#[test]
fn the_splitter_is_taken_hold_of_in_the_stated_strip() -> TestResult {
    for (patch, half) in [
        ("grab_width = 13.0\n", 6.5),
        ("grab_width = 13.0\ndivider_width = 20.0\n", 10.0),
    ] {
        for preset in [Preset::KdeBreeze, Preset::Adwaita] {
            let theme = patched(preset, &format!("[widgets.splitter]\n{patch}"))?;
            let (from, to) = strip(&theme)?;
            assert!(
                (from + half).abs() < 0.01 && (to - half).abs() < 0.01,
                "{preset:?}, {patch:?}: {from}..{to}"
            );
        }
    }
    Ok(())
}

/// A theme that states no strip leaves egui's own, `Interaction::resize_grab_radius_side` to each
/// side, whatever the divider's width. Without the `None` arm the divider's width would be it.
#[test]
fn a_silent_theme_keeps_eguis_strip() -> TestResult {
    let own = egui::style::Interaction::default().resize_grab_radius_side;
    for preset in [Preset::KdeBreeze, Preset::Material3] {
        let theme = patched(preset, "[widgets.splitter]\ndivider_width = 1.0\n")?;
        let (from, to) = strip(&theme)?;
        assert!(
            (from + own).abs() < 0.01 && (to - own).abs() < 0.01,
            "{preset:?}: {from}..{to}"
        );
        let noted = theme_atlas(&theme)?.notes().iter().any(
            |n| matches!(n, Note::ValueSanitised { path, .. } if *path == "splitter.grab_width"),
        );
        assert!(!noted, "{preset:?}: nothing to report");
    }
    Ok(())
}
