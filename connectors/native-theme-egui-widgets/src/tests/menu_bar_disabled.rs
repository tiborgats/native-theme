//! The titles of a disabled menu bar under a theme that states no disabled title.

use super::*;

use native_theme_egui::native_theme::{StyleQuery, TextStated, WidgetState};

use crate::menu::BarTitle;

/// Under every preset a title of a disabled bar is drawn in another colour than an enabled one's:
/// its own where the theme states one, the theme's disabled text (`colors.disabled_text`) where it
/// states none and dims nothing by an opacity (macOS, Windows 11, Material 3), as a tab's. With
/// `menu_bar.item_label(DISABLED)` alone these titles looked enabled.
#[test]
fn a_disabled_bars_titles_never_look_enabled() -> TestResult {
    let (mut wrong, mut taken) = (Vec::new(), 0);
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        let drawn = |enabled: bool, empty: bool| -> Result<(egui::Color32, f32), String> {
            let ctx = installed(&theme);
            let mut alpha = 1.0;
            let mut add = |ui: &mut egui::Ui| {
                alpha = ui.visuals().disabled_alpha();
                ui.add_enabled_ui(enabled, |ui| {
                    let title = BarTitle::new("File");
                    if empty {
                        title.empty(ui)
                    } else {
                        title.show(ui, |_| ()).0
                    }
                })
                .inner
            };
            let _ = response(&ctx, at(0.0), &mut add);
            let (out, _) = response(&ctx, at(1.0), &mut add);
            let text = painted_text(&out, "File")?;
            let color = text.override_text_color.unwrap_or(text.fallback_color);
            Ok((color, alpha))
        };
        let asked = StyleQuery::new(WidgetState::DISABLED).asking(WidgetState::DISABLED);
        let ruled = r
            .menu_bar
            .item_label(asked)
            .from_state
            .contains(TextStated::COLOR);
        for empty in [false, true] {
            let (on, _) = drawn(true, empty)?;
            let (off, alpha) = drawn(false, empty)?;
            if on == off {
                wrong.push(format!("{preset:?}: {off:?} in both, empty {empty}"));
            }
            if !ruled && alpha >= 1.0 {
                taken += 1;
                let want = crate::reads::to_color32(r.colors.disabled_text);
                if off != want {
                    wrong.push(format!("{preset:?}: {off:?}, not {want:?}, empty {empty}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(taken > 0, "every preset states or dims its disabled title");
    Ok(())
}
