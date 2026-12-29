//! A single-line field's height at every font size (kde-more.md K253, K174).

use super::*;

use native_theme_egui::native_theme::WidgetState;

use super::rows::{breeze, settled};

/// The general font's sizes K253 and K174 measured, in points.
const POINTS: [f32; 9] = [7.0, 8.0, 9.0, 10.0, 10.5, 11.0, 12.0, 13.5, 14.0];

/// A `QLineEdit`'s and a `QSpinBox`'s height at each of [`POINTS`], max(font height, 14) + 14
/// (kde-more.md K253's table, every scale the same).
const FIELD: [f32; 9] = [28.0, 29.0, 31.0, 32.0, 33.0, 34.0, 36.0, 38.0, 40.0];

/// A `QComboBox`'s height at each of [`POINTS`], editable or not, max(ceil(float font height) +
/// 2, 20) + 12 (kde-more.md K254's table, every scale the same; K174's figures at 9 pt and up).
const COMBO_WIDGET: [f32; 9] = [32.0, 32.0, 32.0, 32.0, 34.0, 35.0, 36.0, 39.0, 40.0];

/// A plain `QComboBox`'s drawn frame at each of [`POINTS`]: the widget less the row Breeze leaves
/// round it on each side, h - 2 (kde-more.md K254; kde.md U80's 30 at 32), which the theme's
/// combo box is.
const COMBO: [f32; 9] = [30.0, 30.0, 30.0, 30.0, 32.0, 33.0, 34.0, 37.0, 38.0];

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

/// A text area in a `Role::Input` scope, laid at its own line by
/// `native_theme_egui::text_area_line`, has its lines `text_area.text(NONE).line_height` apart,
/// the text line Qt lays a `QPlainTextEdit`'s blocks at (kde-more.md K174), not the single-line
/// field's font height the scope lays text at, a pixel less at 10.5, 11 and 13.5 pt.
#[test]
fn a_text_areas_lines_are_its_own_line_apart() -> TestResult {
    let mut wrong = Vec::new();
    for points in [10.5, 11.0, 13.5] {
        let theme = breeze(points);
        let r = light(&theme);
        let want = r.text_area.text(WidgetState::NONE).line_height;
        let field = r.input.text(WidgetState::NONE).line_height;
        assert!(
            want > field,
            "{points} pt: the text area's line {want} is no taller than the field's {field}, so \
             this proves nothing"
        );
        for ppp in SCALES {
            let words = "Hxg\nHxg";
            let (out, _) = settled(&theme, ppp, |ui| {
                let mut text = String::from(words);
                ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                    match native_theme_egui::text_area_line(ui, &r) {
                        Ok(()) => ui.add(egui::TextEdit::multiline(&mut text)),
                        Err(_) => ui.label("no line"),
                    }
                })
                .inner
            });
            let text = painted_text(&out, words)?;
            let rows = &text.galley.rows;
            let [first, second, ..] = rows.as_slice() else {
                return Err(format!("{points} pt at {ppp}: {} rows", rows.len()).into());
            };
            let got = second.pos.y - first.pos.y;
            if !near(got, want, ppp) {
                wrong.push(format!("{points} pt at {ppp}: {got}, want {want}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// After a patch that changes the face (`ThemePatch::font_family`), the lengths kde-breeze
/// derives from the face's own metrics are unstated (core round 7): the tab's padding above and
/// below its label, `input.text_box_height` and `calendar.cell_min_height`. The crate lays a
/// tab and a spin box by its fallbacks then: the tab at least `tab.tab(NONE).min_size[1]` high,
/// its label inside it, and the spin box at least `input.field(NONE).min_size[1]` high, its text
/// inside its field.
#[test]
fn a_face_patch_leaves_the_faces_lengths_to_the_fallbacks() -> TestResult {
    use native_theme_egui::native_theme::{PartStated, ThemePatch};
    let patch = ThemePatch::new().font_family("Some Other Sans");
    let theme = NtTheme::preset(Preset::KdeBreeze).with_patch(patch);
    let r = light(&theme);
    let tab = r.tab.tab(WidgetState::NONE);
    let sides = PartStated::PADDING_TOP | PartStated::PADDING_BOTTOM;
    assert!(!tab.stated.intersects(sides), "{:?}", tab.stated);
    assert_eq!(r.input.text_box_height, None);
    assert_eq!(r.calendar.cell_min_height, None);
    let least = tab.min_size[1].ok_or("no tab height")?;
    let field = r.input.field(WidgetState::NONE).min_size[1].ok_or("no field height")?;
    for ppp in SCALES {
        let (out, shown) = settled(&theme, ppp, |ui| {
            ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
                ui.add(egui::Button::new("First"))
            })
            .inner
        });
        let text = painted_text(&out, "First")?;
        let label = text.galley.rect.translate(text.pos.to_vec2());
        assert!(shown.rect.height() >= least, "{ppp}: {shown:?}");
        assert!(
            shown.rect.contains_rect(label),
            "{ppp}: {label:?} in {shown:?}"
        );
        let (out, spin) = settled(&theme, ppp, |ui| {
            ui.add(SpinBox::new(&mut 42.0, 0.0..=99.0))
        });
        let text = painted_text(&out, "42")?;
        let words = text.galley.rect.translate(text.pos.to_vec2());
        assert!(spin.rect.height() >= field, "{ppp}: {spin:?}");
        assert!(
            spin.rect.contains_rect(words),
            "{ppp}: {words:?} in {spin:?}"
        );
    }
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

/// The combo box is K254's plain `QComboBox` at 7 to 14 pt: its drawn frame the widget less the
/// row round it, h - 2, and its box, the room it takes, the widget, h, the frame 1 inside it on
/// every side (`combo_box.field(NONE).margin`, K250), where the box was the frame.
#[test]
fn a_combo_box_is_qts_height_at_every_size() -> TestResult {
    let mut wrong = Vec::new();
    for ((points, want), widget) in POINTS.into_iter().zip(COMBO).zip(COMBO_WIDGET) {
        assert_eq!(want, widget - 2.0, "{points} pt: K254's frame is h - 2");
        let theme = breeze(points);
        for ppp in SCALES {
            let frame = std::cell::Cell::new(egui::Rect::NOTHING);
            let (_, taken) = settled(&theme, ppp, |ui| {
                ui.scope(|ui| {
                    let combo = ComboBox::from_id_salt("fruit")
                        .selected_text("Apple")
                        .show_ui(ui, |ui| ui.label("Banana"));
                    frame.set(combo.response.rect);
                })
                .response
            });
            let (frame, taken) = (frame.get(), taken.rect);
            let got = frame.height();
            if !near(got, want, ppp) {
                wrong.push(format!("{points} pt at {ppp}: {got}, want {want}"));
            }
            let got = taken.height();
            if !near(got, widget, ppp) {
                wrong.push(format!(
                    "{points} pt at {ppp}: the box {got}, want {widget}"
                ));
            }
            let inside = [
                frame.top() - taken.top(),
                taken.right() - frame.right(),
                taken.bottom() - frame.bottom(),
                frame.left() - taken.left(),
            ];
            if inside.iter().any(|side| (side - 1.0).abs() > 0.01) {
                wrong.push(format!(
                    "{points} pt at {ppp}: the frame {inside:?} inside the box"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// K314: a plain `QComboBox` whose item shows an icon is 12 higher than the largest of
/// ceil(font height) + 2, 20 and icon + 2, measured at 9, 10, 10.5, 11, 12, 13.5 and 14 pt: with
/// a 22 px icon 36 up to 12 pt, then the font's 39 and 40; with a 16 px one, KDE's default,
/// K254's heights unchanged. The crate's drop-down given the icon (`ComboBox::selected_image`) is
/// that box, its frame 1 inside it, and its text starts past the icon. Fails on the old code,
/// whose drop-down shows text alone (no `selected_image`).
#[test]
fn a_combo_box_with_an_icon_is_qts_height() -> TestResult {
    const MEASURED: [(f32, f32, f32); 7] = [
        (9.0, 36.0, 32.0),
        (10.0, 36.0, 32.0),
        (10.5, 36.0, 34.0),
        (11.0, 36.0, 35.0),
        (12.0, 36.0, 36.0),
        (13.5, 39.0, 39.0),
        (14.0, 40.0, 40.0),
    ];
    let mut wrong = Vec::new();
    for (points, with_22, with_16) in MEASURED {
        let theme = breeze(points);
        for (side, want) in [(22.0, with_22), (16.0, with_16)] {
            for ppp in SCALES {
                let frame = std::cell::Cell::new(egui::Rect::NOTHING);
                let (out, taken) = settled(&theme, ppp, |ui| {
                    ui.scope(|ui| {
                        let icon =
                            egui::load::SizedTexture::new(egui::TextureId::User(1), [side, side]);
                        let combo = ComboBox::from_id_salt("fruit")
                            .selected_image(egui::Image::from_texture(icon), side)
                            .selected_text("Apple")
                            .show_ui(ui, |ui| ui.label("Banana"));
                        frame.set(combo.response.rect);
                    })
                    .response
                });
                let case = format!("{points} pt, {side} px icon at {ppp}");
                let (frame, taken) = (frame.get(), taken.rect);
                let got = taken.height();
                if !near(got, want, ppp) {
                    wrong.push(format!("{case}: the box {got}, want {want}"));
                }
                if !near(frame.height(), want - 2.0, ppp) {
                    wrong.push(format!("{case}: the frame {frame:?} in {taken:?}"));
                }
                let text = flat(&out.shapes).into_iter().find_map(|shape| match shape {
                    egui::Shape::Text(t) if t.galley.text() == "Apple" => {
                        Some(t.pos.x + t.galley.rect.left())
                    }
                    _ => None,
                });
                match text {
                    Some(left) if left >= frame.left() + side => {}
                    other => wrong.push(format!("{case}: the text at {other:?} in {frame:?}")),
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// The drop-down's icon (`ComboBox::selected_image`) stands in its `side` points square, the
/// picture in its own shape in the middle of it: with the image served square, then wider than it
/// is tall and taller than wide ([`Shaped`]), the drop-down is one size, its text starts at one
/// place and the picture keeps the shape served. egui lays an image in the size it fits to, so a
/// drop-down of an icon that is no square, an SF Symbol's raster, was as high as that shape and
/// its text started where that shape ended. Under kde-breeze with a 22 px icon (K314), and with
/// no atlas installed, egui's own drop-down.
#[test]
fn a_combo_boxs_icon_keeps_its_shape_in_its_square() -> TestResult {
    let side = 22.0;
    let mut misses = Vec::new();
    for themed in [true, false] {
        let mut boxes = [egui::Rect::NOTHING; 3];
        let mut pictures: [Vec<egui::Rect>; 3] = Default::default();
        let mut starts = [None; 3];
        for (i, wide) in [None, Some(true), Some(false)].into_iter().enumerate() {
            let ctx = if themed {
                installed_still(&breeze(10.0))
            } else {
                egui::Context::default()
            };
            ctx.add_image_loader(std::sync::Arc::new(Shaped { wide }));
            let mut add = |ui: &mut egui::Ui| {
                ComboBox::from_id_salt("fruit")
                    .selected_image(egui::Image::new("test://icon"), side)
                    .selected_text("Apple")
                    .show_ui(ui, |ui| ui.label("Banana"))
                    .response
            };
            let _ = response(&ctx, at(1.0), &mut add);
            let _ = response(&ctx, at(1.1), &mut add);
            let (out, combo) = response(&ctx, at(1.2), &mut add);
            boxes[i] = combo.rect;
            pictures[i] = pictures_in(&out, combo.rect);
            starts[i] = flat(&out.shapes).into_iter().find_map(|shape| match shape {
                egui::Shape::Text(t) if t.galley.text() == "Apple" => {
                    Some(t.pos.x + t.galley.rect.left())
                }
                _ => None,
            });
        }
        let name = if themed { "kde-breeze" } else { "no atlas" };
        for (wide, start) in [true, false].into_iter().zip(&starts[1..]) {
            match (start, starts[0]) {
                (Some(start), Some(square)) if (start - square).abs() < 0.01 => {}
                _ => misses.push(format!("{name}, wide {wide}: the text at {starts:?}")),
            }
        }
        let [square, wide, tall] = &pictures;
        misses.extend(keeps_its_shape(name, boxes, [square, wide, tall]));
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// A combo box given a width (`ComboBox::width`) in a `Ui` A wide under kde-breeze, whose frame
/// stands m / 2 inside its box on each side (`combo_box.field(NONE).margin`, K250; m = 2): a width
/// W that fits with the margin, W ≤ A - m, is the frame's, the box W + m; one that fits only
/// without it, A - m < W ≤ A, narrows the frame to A - m, the box the `Ui`'s width; one wider
/// than the `Ui` narrows the frame to W - m, the box W.
#[test]
fn a_combo_box_width_gives_up_the_margin_that_does_not_fit() -> TestResult {
    let theme = breeze(10.0);
    let margin = light(&theme).combo_box.field(WidgetState::NONE).margin;
    let m = margin.left + margin.right;
    assert_eq!(m, 2.0, "K250's margin");
    let room = 200.0;
    let mut wrong = Vec::new();
    for (width, frame_want, box_want) in [
        (150.0, 150.0, 152.0),
        (room - m, room - m, room),
        (room - 1.0, room - m, room),
        (room, room - m, room),
        (250.0, 248.0, 250.0),
    ] {
        let frame = std::cell::Cell::new(egui::Rect::NOTHING);
        let (_, taken) = settled(&theme, 1.0, |ui| {
            let size = egui::vec2(room, 100.0);
            ui.allocate_ui(size, |ui| {
                ui.scope(|ui| {
                    let combo = ComboBox::from_id_salt("fruit")
                        .selected_text("Apple")
                        .width(width)
                        .show_ui(ui, |ui| ui.label("Banana"));
                    frame.set(combo.response.rect);
                })
                .response
            })
            .inner
        });
        let got = (frame.get().width(), taken.rect.width());
        if got != (frame_want, box_want) {
            wrong.push(format!(
                "width {width}: the frame and the box {got:?}, want {:?}",
                (frame_want, box_want)
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// The editable combo box is K254's editable `QComboBox`, whose frame is the whole widget, at 7
/// to 14 pt: `combo_box.edit_height`, a pixel taller than the text field at 10.5, 11 and 13.5 pt
/// and the plain combo box's frame and its row on each side at every size.
#[test]
fn an_editable_combo_box_is_qts_height_at_every_size() -> TestResult {
    let mut wrong = Vec::new();
    for (points, want) in POINTS.into_iter().zip(COMBO_WIDGET) {
        let theme = breeze(points);
        for ppp in SCALES {
            let (_, combo) = settled(&theme, ppp, |ui| {
                let mut text = String::from("Apple");
                ComboBox::from_id_salt("fruit")
                    .show_editable(ui, &mut text, 2, |row| ["Apple", "Banana"][row % 2])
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

/// Under kde-breeze, which states Qt's raster (`layout.raster_rule` `QtRaster`), the editable
/// combo box, whose frame is the whole widget, paints inside its own device pixels, as Qt clips
/// a child widget (kde-more.md K254, K413: its strokes clipped to the widget's device rows;
/// K409, rule CHILD), at 0.75, 0.5 and 1.25, the box at a place on no device pixel.
#[test]
fn an_editable_combo_box_is_cut_to_its_device_pixels() -> TestResult {
    use native_theme_egui::pixels::DeviceBox;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for ppp in [0.75_f32, 0.5, 1.25] {
        let ctx = installed(&theme);
        ctx.set_pixels_per_point(ppp);
        let mut text = String::from("Apple");
        let mut add = |ui: &mut egui::Ui| {
            ui.add_space(10.3);
            ComboBox::from_id_salt("fruit")
                .show_editable(ui, &mut text, 2, |row| ["Apple", "Banana"][row % 2])
                .response
        };
        let _ = response(&ctx, at(0.0), &mut add);
        let (out, combo) = response(&ctx, at(0.0), &mut add);
        let device = DeviceBox::of_widget(combo.rect, ppp)
            .and_then(DeviceBox::to_rect)
            .ok_or("the box's device pixels")?;
        let clips: Vec<egui::Rect> = out
            .shapes
            .iter()
            .filter(|c| {
                combo
                    .rect
                    .expand(2.0)
                    .contains_rect(c.shape.visual_bounding_rect())
            })
            .map(|c| c.clip_rect)
            .collect();
        assert!(
            !clips.is_empty(),
            "{ppp}: nothing painted in {:?}",
            combo.rect
        );
        for clip in &clips {
            assert!(
                device.expand(1e-4).contains_rect(*clip),
                "{ppp}: a shape clipped to {clip:?}, the box's device pixels {device:?}"
            );
        }
    }
    Ok(())
}
