//! Where a centred label starts across its box (kde-more.md K325, K350): where the theme states
//! `typography.text_metrics` `QtFontMetrics`, where KDE's Qt starts the pen of a text it
//! centres, on the text's advance (`native_theme::fonts::qt_centred_pen_x`); else where egui
//! centres its own width.

use super::*;

use crate::button::Button;
use crate::tab::label_on_row;

/// The context, the output and the response of the third pass of `add` under `theme` at `ppp`
/// pixels per point.
fn shown(
    theme: &NtTheme,
    ppp: f32,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> (egui::Context, egui::FullOutput, egui::Response) {
    let ctx = installed_still(theme);
    ctx.set_pixels_per_point(ppp);
    let _ = response(&ctx, at(1.0), &mut add);
    let _ = response(&ctx, at(1.1), &mut add);
    let (out, r) = response(&ctx, at(1.2), &mut add);
    (ctx, out, r)
}

/// Where KDE's Qt starts the pen of the text `shown` paints, centred across `room`: the core's
/// `qt_centred_pen_x` on its advance in its font as the core gives it.
fn qt_pen(
    ctx: &egui::Context,
    shown: &egui::epaint::TextShape,
    room: egui::Rect,
) -> Result<f32, String> {
    let section = shown.galley.job.sections.first().ok_or("no section")?;
    let font = &section.format.font_id;
    let defs = native_theme_egui::fonts::family_definitions(ctx, &font.family)
        .ok_or("no face for the label's family")?;
    let advance = native_theme_egui::fonts::advance_units(&defs, font, shown.galley.text())
        .ok_or("the core reaches the face")?;
    Ok(native_theme_egui::native_theme::fonts::qt_centred_pen_x(
        room.left(),
        room.width(),
        advance,
    ))
}

/// A push button's label without an icon and a tab's start where KDE's Qt starts the pen of a
/// text it centres across the widget's box, on its advance (K325, K350), where the theme states
/// `typography.text_metrics` `qt_font_metrics` (adwaita patched to state it); under adwaita,
/// which states none, their middle is the box's, as egui centres its own width. At scales 1 and
/// 1.25; somewhere the two places differ, so that the old place fails.
#[test]
fn a_centred_label_starts_at_qts_pen() -> TestResult {
    let mut moved = 0;
    for stated in [false, true] {
        let metrics = if stated {
            "[typography]\ntext_metrics = \"qt_font_metrics\"\n"
        } else {
            "[typography]\n"
        };
        let theme = patched_theme(Preset::Adwaita, metrics);
        for ppp in [1.0, 1.25] {
            for words in ["Apply", "Ok", "Settings"] {
                let button = |ui: &mut egui::Ui| ui.add(Button::new(words));
                let tab = |ui: &mut egui::Ui| {
                    ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
                        label_on_row(ui, false, |ui| {
                            ui.add(egui::Button::new(words).min_size(egui::vec2(120.0, 0.0)))
                        })
                    })
                    .inner
                };
                let drawn = [
                    ("button", shown(&theme, ppp, button)),
                    ("tab", shown(&theme, ppp, tab)),
                ];
                for (kind, (ctx, out, r)) in drawn {
                    let case = format!("{kind} {words:?}, stated {stated}, at {ppp}");
                    let text = painted_text(&out, words)?;
                    let room = r.rect;
                    let own = room.center().x - 0.5 * text.galley.size().x;
                    let qt = qt_pen(&ctx, &text, room).map_err(|e| format!("{case}: {e}"))?;
                    let want = if stated { qt } else { own };
                    assert!(
                        (text.pos.x - want).abs() <= 1.0 / 64.0,
                        "{case}: at {}, want {want} (egui's {own}, Qt's {qt})",
                        text.pos.x
                    );
                    moved += usize::from(stated && (qt - own).abs() > 1.0 / 64.0);
                }
            }
        }
    }
    assert!(
        moved > 0,
        "Qt's pen and egui's centring agree everywhere: this proves nothing"
    );
    Ok(())
}
