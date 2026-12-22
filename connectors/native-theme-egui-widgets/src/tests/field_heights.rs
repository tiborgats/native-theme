//! A single-line field's height at every font size (kde-more.md K253, K174).

use super::*;

use native_theme_egui::native_theme::WidgetState;

use super::rows::{breeze, settled};

/// The general font's sizes K253 and K174 measured, in points.
const POINTS: [f32; 9] = [7.0, 8.0, 9.0, 10.0, 10.5, 11.0, 12.0, 13.5, 14.0];

/// A `QLineEdit`'s and a `QSpinBox`'s height at each of [`POINTS`], max(font height, 14) + 14
/// (kde-more.md K253's table, every scale the same).
const FIELD: [f32; 9] = [28.0, 29.0, 31.0, 32.0, 33.0, 34.0, 36.0, 38.0, 40.0];

/// A `QComboBox`'s height at 9 pt and up (kde-more.md K174; 7 and 8 pt not measured), less the
/// row Breeze leaves round its frame on each side (`combo_box.min_height`, kde.md U80: the frame
/// drawn 1 inside the widget), which the theme's combo box is.
const COMBO: [(f32, f32); 7] = [
    (9.0, 30.0),
    (10.0, 30.0),
    (10.5, 32.0),
    (11.0, 33.0),
    (12.0, 34.0),
    (13.5, 37.0),
    (14.0, 38.0),
];

/// The scales checked; Qt's rows are whole logical pixels at every scale (K176).
const SCALES: [f32; 2] = [1.0, 1.25];

/// `got` is `want` at a scale of 1; at another scale within a device pixel of it, as egui lays a
/// text row on whole device pixels where Qt's whole logical row falls between two.
fn near(got: f32, want: f32, ppp: f32) -> bool {
    if ppp == 1.0 {
        got == want
    } else {
        (got - want).abs() * ppp < 1.0
    }
}

/// egui's `TextEdit` in a `Role::Input` scope in `input_frame`, at least
/// `input.field(NONE).min_size[1]` tall, as an application shows a field: the cell lays its
/// text at the field's line, the font height, not the body's text line, so the field is
/// K253's height at 7 to 14 pt, where it was a row taller at 10.5, 11 and 13.5 pt.
#[test]
fn a_text_field_is_qts_height_at_every_size() -> TestResult {
    let mut wrong = Vec::new();
    for (points, want) in POINTS.into_iter().zip(FIELD) {
        let theme = breeze(points);
        let r = light(&theme);
        let least = r.input.field(WidgetState::NONE).min_size[1].ok_or("no least height")?;
        for ppp in SCALES {
            let (_, field) = settled(&theme, ppp, |ui| {
                let mut text = String::from("Hxg");
                let id = egui::Id::unique("field");
                ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                    let edit = egui::TextEdit::singleline(&mut text)
                        .id(id)
                        .min_size(egui::vec2(0.0, least));
                    match native_theme_egui::input_frame(ui, id, &r) {
                        Ok(frame) => ui.add(edit.frame(frame)),
                        Err(_) => ui.label("no frame"),
                    }
                })
                .inner
            });
            let got = field.rect.height();
            if !near(got, want, ppp) {
                wrong.push(format!("{points} pt at {ppp}: {got}, want {want}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// The spin box is K253's `QSpinBox` height at 7 to 14 pt.
#[test]
fn a_spin_box_is_qts_height_at_every_size() -> TestResult {
    let mut wrong = Vec::new();
    for (points, want) in POINTS.into_iter().zip(FIELD) {
        let theme = breeze(points);
        for ppp in SCALES {
            let (_, spin) = settled(&theme, ppp, |ui| {
                ui.add(SpinBox::new(&mut 42.0, 0.0..=99.0))
            });
            let got = spin.rect.height();
            if !near(got, want, ppp) {
                wrong.push(format!("{points} pt at {ppp}: {got}, want {want}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// The combo box is K174's `QComboBox` less the row round its frame at 9 to 14 pt.
#[test]
fn a_combo_box_is_qts_height_at_every_size() -> TestResult {
    let mut wrong = Vec::new();
    for (points, want) in COMBO {
        let theme = breeze(points);
        for ppp in SCALES {
            let (_, combo) = settled(&theme, ppp, |ui| {
                ComboBox::from_id_salt("fruit")
                    .selected_text("Apple")
                    .show_ui(ui, |ui| ui.label("Banana"))
                    .response
            });
            let got = combo.rect.height();
            if !near(got, want, ppp) {
                wrong.push(format!("{points} pt at {ppp}: {got}, want {want}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}
