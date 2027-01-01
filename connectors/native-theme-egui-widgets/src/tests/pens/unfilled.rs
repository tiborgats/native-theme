//! A tool button whose resting fill the theme states as none is no filled one.

use super::*;

/// kde-breeze with its tool button's resting fill patched to `fill`.
fn tool_filled(fill: &str) -> NtTheme {
    let patch = format!("[[widgets.toolbar.rules]]\nstates = []\nbutton.fill = {fill:?}\n");
    patched_theme(Preset::KdeBreeze, &patch)
}

/// A tool button of an icon and a text lies with a fill of none, and with one of no opacity, as
/// with none stated: at egui's places, not at those K350 measured on a raised button, where a
/// fill that shows puts it. Were a fill stated as none read as a fill, the icon and the text of
/// both would stand at the filled button's places.
#[test]
fn a_tool_button_filled_with_none_is_not_raised() -> TestResult {
    let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [16.0, 16.0]);
    let places = |theme: &NtTheme, width: f32| -> Result<[f32; 2], Box<dyn std::error::Error>> {
        let (_, out, r) = shown(theme, 1.0, |ui| {
            let icon = egui::Image::from_texture(sized).alt_text("Open");
            let button = Button::new((icon, "Settings")).kind(ButtonKind::Tool);
            ui.add(button.min_size(egui::vec2(width, 0.0)))
        });
        let image = painted_image(&out)?;
        let text = painted_text(&out, "Settings")?;
        Ok([image.left() - r.rect.left(), text.pos.x - r.rect.left()])
    };
    let unstated = NtTheme::preset(Preset::KdeBreeze);
    let filled = tool_filled("#3070b0");
    let mut apart = 0;
    for width in [100.0, 101.0, 102.0, 103.0, 120.0] {
        let own = places(&unstated, width)?;
        for fill in ["none", "#3070b000"] {
            assert_eq!(places(&tool_filled(fill), width)?, own, "{fill} in {width}");
        }
        apart += usize::from(places(&filled, width)? != own);
    }
    assert!(
        apart > 0,
        "Qt's places and egui's agree at every width: this proves nothing"
    );
    Ok(())
}
