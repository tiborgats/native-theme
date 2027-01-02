//! The line of a tool button that shows a text (`toolbar.text_button_stroke`).

use super::*;

use super::button::{Drive, driven, painted};
use native_theme_egui::egui::IntoAtoms as _;
use native_theme_egui::native_theme::{
    Color, PartPatch, Stroke, ThemePatch, ToolbarRule, WidgetState,
};

/// The bar's own tool button on macos-monterey, which states no line of it at rest, a green line 1 wide under the pointer and, stated as
/// none, no line while pressed, with the line `text` for a button that shows a text.
fn lined(text: Option<Stroke>) -> NtTheme {
    let line = |state, stroke| {
        let button = PartPatch::new().stroke(stroke);
        ThemePatch::new().toolbar(ToolbarRule::new().states(state).button(button))
    };
    let green = Stroke::uniform(1.0, Color::new(0.0, 1.0, 0.0, 1.0));
    NtTheme::preset(Preset::MacosMonterey)
        .with_patch(line(WidgetState::HOVER, green))
        .with_patch(line(WidgetState::PRESSED, Stroke::None))
        .with_transform(move |r| {
            r.toolbar.text_button_as_push_button = Some(false);
            r.toolbar.text_button_stroke = text.clone();
        })
}

/// The line round a tool button of `atoms` in `drive`'s state, where one shows, `enabled` or not,
/// with a red line 2 wide stated for a text, and the button's size.
fn line_of(
    drive: Drive,
    enabled: bool,
    atoms: impl Fn() -> egui::Atoms<'static>,
) -> (Option<egui::Stroke>, egui::Vec2) {
    let red = Stroke::uniform(2.0, Color::new(1.0, 0.0, 0.0, 1.0));
    let ctx = installed_still(&lined(Some(red)));
    let (out, shown) = driven(&ctx, drive, |ui| {
        ui.add(Button::new(atoms()).kind(ButtonKind::Tool).enabled(enabled))
    });
    let (frame, _) = painted(&out, shown.rect, "Bold");
    let line = frame
        .map(|(_, line)| line)
        .filter(|line| line.width > 0.0 && line.color.a() > 0);
    (line, shown.rect.size())
}

/// A tool button that shows a text has the line at rest, disabled too, where `toolbar.button`
/// states none, and is as large with it as without; under the pointer it has the line stated for
/// that state, and pressed none, where one is stated as none. One with an image alone has no line
/// at rest. Without the field none has one at rest.
#[test]
fn a_tool_button_with_a_text_has_its_line() {
    let image = || {
        let sized = egui::load::SizedTexture::new(egui::TextureId::User(1), [16.0, 16.0]);
        egui::Image::from_texture(sized).alt_text("Bold")
    };
    let text = || "Bold".into_atoms();
    let red = Some(egui::Stroke::new(2.0, egui::Color32::RED));
    let (rest, size) = line_of(Drive::Rest, true, text);
    assert_eq!(rest, red);
    let (both, _) = line_of(Drive::Rest, true, || (image(), "Bold").into_atoms());
    assert_eq!(both, red, "an image and a text");
    let (off, _) = line_of(Drive::Rest, false, text);
    assert_eq!(off.map(|line| line.width), Some(2.0), "disabled");
    let (alone, _) = line_of(Drive::Rest, true, || image().into_atoms());
    assert_eq!(alone, None, "an image alone");
    let (hovered, _) = line_of(Drive::Hovered, true, text);
    let green = egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 255, 0));
    assert_eq!(hovered, Some(green), "hovered");
    let (pressed, _) = line_of(Drive::Pressed, true, text);
    assert_eq!(pressed, None, "pressed");

    let ctx = installed_still(&lined(None));
    let (out, plain) = driven(&ctx, Drive::Rest, |ui| {
        ui.add(Button::new("Bold").kind(ButtonKind::Tool))
    });
    assert_eq!(painted(&out, plain.rect, "Bold").0, None, "no line stated");
    assert_eq!(size, plain.rect.size());
}

/// The month's and the year's names over the calendar stand in no tool bar and have no such
/// line. Drawn as a bar's buttons they would.
#[test]
fn a_button_in_no_bar_has_no_line() {
    let red = Stroke::uniform(2.0, Color::new(1.0, 0.0, 0.0, 1.0));
    let ctx = installed_still(&lined(Some(red)));
    let (out, shown) = driven(&ctx, Drive::Rest, |ui| {
        ui.add(Button::new("May").kind(ButtonKind::Tool).unlined())
    });
    assert_eq!(painted(&out, shown.rect, "May").0, None);
}
