//! Each widget's own text on the row of pixels Qt lays it on: [`rows::on_the_row`] per widget, and
//! the two texts whose place is not their box's middle, a field's and the calendar's.

use super::*;

use native_theme_egui::native_theme::WidgetState;

use crate::check_box::CheckBox;
use crate::combo_box;
use crate::group_box::group_box;
use crate::menu;

const REST: WidgetState = WidgetState::NONE;

fn centre(_: &Resolved, r: &egui::Response) -> f32 {
    r.rect.center().y
}

/// The middle of `r` inside the paddings `top` and `bottom`.
fn within(r: &egui::Response, top: Option<f32>, bottom: Option<f32>) -> f32 {
    r.rect.center().y + 0.5 * (top.unwrap_or_default() - bottom.unwrap_or_default())
}

#[test]
fn a_push_buttons_label_is_on_its_row() -> TestResult {
    let add = |ui: &mut egui::Ui| ui.add(Button::new("Open"));
    rows::on_the_row(|r| r.button.label(REST), "Open", add, centre)
}

#[test]
fn a_tool_buttons_label_is_on_its_row() -> TestResult {
    let add = |ui: &mut egui::Ui| ui.add(Button::new("Open").kind(ButtonKind::Tool));
    rows::on_the_row(|r| r.toolbar.button_label(REST), "Open", add, centre)
}

#[test]
fn a_switchs_label_is_on_its_row() -> TestResult {
    let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut true).label("Wi-Fi"));
    rows::on_the_row(
        |r| r.switch.label(WidgetState::CHECKED),
        "Wi-Fi",
        add,
        centre,
    )
}

#[test]
fn a_check_boxs_label_is_on_its_row() -> TestResult {
    let add = |ui: &mut egui::Ui| ui.add(CheckBox::new(&mut true, "Wi-Fi"));
    rows::on_the_row(|r| r.checkbox.label(REST), "Wi-Fi", add, centre)
}

/// kde-more.md K718: Qt keeps a check box 22 logical high at every scale from 1 to 0.5, where
/// egui lays its label's row on whole device pixels (22.66 at 0.75): the label is laid in its
/// stated line, so the control stays as high as the line and the paddings.
#[test]
fn below_one_a_check_box_keeps_its_height() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let label = light(&theme).checkbox.label(REST);
    let stated = native_theme_egui::native_theme::TextStated::LINE_HEIGHT;
    assert!(label.stated.contains(stated), "kde-breeze states the line");
    for ppp in [1.0, 0.9, 0.8, 0.75, 0.7, 0.6, 0.5] {
        let add = |ui: &mut egui::Ui| ui.add(CheckBox::new(&mut true, "Check"));
        let (out, response) = rows::settled(&theme, ppp, add);
        assert_eq!(response.rect.height(), 22.0, "{ppp}");
        let text = painted_text(&out, "Check")?;
        assert_eq!(text.galley.size().y, label.line_height, "{ppp}");
    }
    Ok(())
}

#[test]
fn a_radio_buttons_label_is_on_its_row() -> TestResult {
    let add = |ui: &mut egui::Ui| ui.add(RadioButton::new(true, "Radio"));
    rows::on_the_row(|r| r.radio.label(REST), "Radio", add, centre)
}

#[test]
fn an_expanders_title_is_on_its_row() -> TestResult {
    let add = |ui: &mut egui::Ui| Expander::new("Details").show(ui, |_| ()).header_response;
    rows::on_the_row(|r| r.expander.header_label(REST), "Details", add, centre)
}

#[test]
fn a_sliders_label_is_on_its_row() -> TestResult {
    let add = |ui: &mut egui::Ui| ui.add(Slider::new(&mut 2.0, 0.0..=9.0).label("Volume"));
    rows::on_the_row(|r| r.typography.body.clone(), "Volume", add, centre)
}

#[test]
fn a_links_text_is_on_its_row() -> TestResult {
    let add = |ui: &mut egui::Ui| ui.add(crate::links::link(ui, "Help"));
    rows::on_the_row(|r| r.link.label(REST), "Help", add, centre)?;
    let add = |ui: &mut egui::Ui| ui.add(crate::links::hyperlink(ui, "Site", "https://egui.rs"));
    rows::on_the_row(|r| r.link.label(REST), "Site", add, centre)
}

#[test]
fn a_segments_label_is_on_its_row() -> TestResult {
    let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, ["Day", "Week"]));
    rows::on_the_row(|r| r.segmented_control.label(REST), "Week", add, centre)
}

/// The control in one frame lets egui's `Button` paint its labels.
#[test]
fn a_framed_segments_label_is_on_its_row() -> TestResult {
    let patch = "[[widgets.segmented_control.rules]]\nstates = []\nlabel.centre_baseline = 3.0\n";
    let theme = patched_theme(Preset::Adwaita, patch);
    let drawn = light(&theme).segmented_control.label(REST);
    assert_eq!(drawn.centre_baseline, Some(3.0));
    for ppp in [1.0, 1.5] {
        let (out, r) = rows::settled(&theme, ppp, |ui| {
            ui.add(SegmentedControl::new(&mut 0, ["Day", "Week"]))
        });
        let row = rows::row_of(&painted_text(&out, "Week")?, ppp);
        let middle = within(&r, None, None);
        assert_eq!(row, ((middle + 3.0) * ppp + 0.5).floor(), "{ppp}");
    }
    Ok(())
}

#[test]
fn a_drop_downs_text_is_on_its_row() -> TestResult {
    let add = |ui: &mut egui::Ui| {
        ComboBox::from_id_salt("fruit")
            .selected_text("Apple")
            .show_ui(ui, |_| ())
            .response
    };
    rows::on_the_row(|r| r.combo_box.label(REST), "Apple", add, centre)
}

#[test]
fn a_list_rows_text_is_on_its_row() -> TestResult {
    // the second row: the first's text is not in its middle (K982)
    let add = |ui: &mut egui::Ui| {
        let _ = combo_box::row(ui, false, "Apple");
        combo_box::row(ui, false, "Banana")
    };
    rows::on_the_row(|r| combo_box::item_label(r, REST), "Banana", add, centre)
}

#[test]
fn a_colour_rows_text_is_on_its_row() -> TestResult {
    let red = Some(egui::Color32::RED);
    let add = |ui: &mut egui::Ui| combo_box::color_text_row(ui, false, "Banana", red);
    // its line `text_inset` below the box's top, not centred (K214)
    let middle = |r: &Resolved, response: &egui::Response| {
        let off = r.combo_box.swatch.map(|s| s.text_inset + s.text_inset);
        within(response, off, None)
    };
    rows::on_the_row(|r| r.list.item_label(REST), "Banana", add, middle)
}

#[cfg(feature = "tables")]
#[test]
fn a_column_title_is_on_its_row() -> TestResult {
    use egui_extras::{Column, TableBuilder};

    use crate::table::Table;

    let add = |ui: &mut egui::Ui| {
        let mut title = None;
        Table::new(ui).show(|builder: TableBuilder<'_>, look| {
            builder
                .column(Column::exact(80.0))
                .header(look.header_height(), |mut row| {
                    title = Some(look.title(&mut row, "Name", None));
                });
        });
        title.unwrap()
    };
    let middle = |r: &Resolved, response: &egui::Response| {
        let [top, _, bottom, _] = native_theme_egui::padding_of(&r.list.header(REST));
        within(response, top, bottom)
    };
    rows::on_the_row(|r| r.list.header_label(REST), "Name", add, middle)
}

#[test]
fn a_menu_items_label_is_on_its_row() -> TestResult {
    let add = |ui: &mut egui::Ui| ui.add(menu::Item::new("Open").shortcut("Ctrl+O"));
    // where the theme states it, the line's top on a whole point in the paddings (K181)
    let middle = |r: &Resolved, response: &egui::Response| {
        let [top, _, bottom, _] = native_theme_egui::padding_of(&r.menu.item(REST));
        let middle = within(response, top, bottom);
        let high = r.menu.item_label(REST).line_height;
        match r.menu.label_centring {
            Some(_) => (middle - 0.5 * high + 0.5).floor() + 0.5 * high,
            None => middle,
        }
    };
    rows::on_the_row(|r| r.menu.item_label(REST), "Open", add, middle)?;
    rows::on_the_row(|r| r.menu.item_label(REST), "Ctrl+O", add, middle)
}

/// K181's whole-point line top is the theme's `menu.label_centring`: kde-breeze with the datum
/// taken away stands a menu item's label on its row from egui's own middle of the paddings, not
/// from the line's top made whole, which it is at some sizes and scales.
#[test]
fn a_menu_items_label_takes_k181s_top_where_the_theme_states_it() -> TestResult {
    let mut apart = 0;
    for points in [9.0, 10.0, 13.5] {
        let theme = rows::breeze(points).with_transform(|r| r.menu.label_centring = None);
        let r = light(&theme);
        let label = r.menu.item_label(REST);
        let below = label.centre_baseline.ok_or("no baseline stated")?;
        let [top, _, bottom, _] = native_theme_egui::padding_of(&r.menu.item(REST));
        for ppp in [1.0, 1.25, 1.5, 2.0] {
            let (out, response) = rows::settled(&theme, ppp, |ui| ui.add(menu::Item::new("Open")));
            let middle = within(&response, top, bottom);
            let row = rows::row_of(&painted_text(&out, "Open")?, ppp);
            let want = (ppp * (middle + below) + 0.5).floor();
            assert!(
                (row - want).abs() < 0.01,
                "{points} pt at {ppp}: {row}, not {want}"
            );
            let whole = (middle - 0.5 * label.line_height + 0.5).floor() + 0.5 * label.line_height;
            apart += usize::from(((ppp * (whole + below) + 0.5).floor() - want).abs() > 0.01);
        }
    }
    assert!(apart > 0, "K181's top and egui's middle part somewhere");
    Ok(())
}

/// K181's rule as core round 61 states it, with paddings other than kde-breeze's 4 above and 5
/// below (the rule's extension): with 4 above and 4 below, the line's top stands `padding.top +
/// floor((H - 2 * padding.top - L) / 2)` below the item's, `H` the item as laid, at every font
/// size, where rounding egui's middle of the paddings parts from it at some.
#[test]
fn a_menu_items_label_takes_k181s_room_with_even_paddings() -> TestResult {
    let even = "[[widgets.menu.rules]]\nstates = []\n\
                item.padding = { top = 4.0, right = 4.0, bottom = 4.0, left = 4.0 }\n";
    let patch = native_theme_egui::native_theme::ThemePatch::from_toml(even)?;
    let mut apart = 0;
    for points in [9.0, 10.0, 11.0, 13.5] {
        let theme = rows::breeze(points).with_patch(patch.clone());
        let r = light(&theme);
        let label = r.menu.item_label(REST);
        let below = label.centre_baseline.ok_or("no baseline stated")?;
        let high = label.line_height;
        let (out, response) = rows::settled(&theme, 1.0, |ui| ui.add(menu::Item::new("Open")));
        let rect = response.rect;
        let room = ((rect.height() - 8.0 - high) / 2.0).floor();
        let want = (rect.top() + 4.0 + room + 0.5 * high + below + 0.5).floor();
        let row = rows::row_of(&painted_text(&out, "Open")?, 1.0);
        assert!((row - want).abs() < 0.01, "{points} pt: {row}, not {want}");
        let middle = rect.top() + 4.0 + 0.5 * (rect.height() - 8.0);
        let rounded = (middle - 0.5 * high + 0.5).floor() + 0.5 * high;
        apart += usize::from(((rounded + below + 0.5).floor() - want).abs() > 0.01);
    }
    assert!(
        apart > 0,
        "the room's rule and egui's rounded middle part somewhere"
    );
    Ok(())
}

/// The rows measured in a `QMenu` (K181, `design-run-5/menu_x1.txt`): the baseline below the
/// item's top, Noto Sans at each size.
#[test]
fn a_menu_items_label_is_on_the_row_measured() -> TestResult {
    for (points, row) in [
        (7.0, 18.0),
        (8.0, 19.0),
        (9.0, 19.0),
        (10.0, 19.0),
        (10.5, 19.0),
        (11.0, 20.0),
        (12.0, 21.0),
        (13.5, 23.0),
        (14.0, 24.0),
    ] {
        let (out, r) = rows::settled(&rows::breeze(points), 1.0, |ui| {
            ui.add(menu::Item::new("Open"))
        });
        let drawn = rows::row_of(&painted_text(&out, "Open")?, 1.0);
        assert_eq!(drawn - r.rect.top(), row, "{points} pt");
    }
    Ok(())
}

#[test]
fn a_menu_headings_text_is_on_its_row() -> TestResult {
    let add = |ui: &mut egui::Ui| menu::section(ui, "Files");
    let middle = |r: &Resolved, response: &egui::Response| {
        let room = r.menu.section.map(|s| s.padding);
        within(response, room.map(|p| p.top), room.map(|p| p.bottom))
    };
    rows::on_the_row(|r| r.menu.section_label.clone(), "Files", add, middle)
}

/// kde-breeze's menu bar titles stand 5.046875 below their middle (kde-more.md K1297), and one
/// stated here, at the size they are drawn in, is the row they stand on.
#[test]
fn a_menu_bars_title_is_on_its_row() -> TestResult {
    let mut add = |ui: &mut egui::Ui| {
        egui::MenuBar::new()
            .ui(ui, |ui| menu::BarTitle::new("File").show(ui, |_| ()).0)
            .inner
    };
    let plain = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(
        light(&plain).menu_bar.item_label(REST).centre_baseline,
        Some(5.046875)
    );
    let (out, r) = rows::settled(&plain, 1.0, &mut add);
    let row = rows::row_of(&painted_text(&out, "File")?, 1.0);
    let middle = r.rect.center().y;
    assert_eq!(row, (middle + 5.046875 + 0.5).floor(), "as stated");
    let own = row - middle;
    for below in [own - 2.0, own + 2.0] {
        let patch = format!(
            "[[widgets.menu_bar.rules]]\nstates = []\n\
             item_label = {{ size_px = {:?}, centre_baseline = {below:?} }}\n",
            light(&plain).typography.body.size_px,
        );
        let theme = patched_theme(Preset::KdeBreeze, &patch);
        let (out, r) = rows::settled(&theme, 1.0, &mut add);
        let row = rows::row_of(&painted_text(&out, "File")?, 1.0);
        let want = (r.rect.center().y + below + 0.5).floor();
        assert_eq!(row, want, "{below} below the middle");
    }
    Ok(())
}

/// A group box's title, whose box is its own line, the label a screen reader is told of.
#[test]
fn a_group_boxs_title_is_on_its_row() -> TestResult {
    titled(
        |r| r.group_box.title(REST).centre_baseline,
        |ui| group_box(ui, Some("Network"), |ui| ui.label("x")).response,
    )
}

/// A dialog's title, whose box is its own line, in the row the close button makes higher, and
/// without one.
#[test]
fn a_dialogs_title_is_on_its_row() -> TestResult {
    for closing in [false, true] {
        titled(
            |r| r.dialog.title.centre_baseline,
            |ui| {
                let dialog = crate::dialog::Dialog::new(egui::Id::unique("rows")).title("Network");
                let dialog = if closing {
                    dialog.on_close(|| ())
                } else {
                    dialog
                };
                let _ = dialog.show(ui.ctx(), |ui| ui.label("x"), |_| ());
                ui.label("y")
            },
        )?;
    }
    Ok(())
}

/// The title "Network" of what `add` shows is, at 9, 10 and 13.5 pt and every scale, on the row
/// `below` states from the middle of its line.
fn titled(
    below: impl Fn(&Resolved) -> Option<f32>,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> TestResult {
    let mut moved = 0;
    for points in [9.0, 10.0, 13.5] {
        let theme = rows::breeze(points);
        let below = below(&light(&theme)).ok_or("no baseline stated")?;
        for ppp in [1.0, 1.25, 1.5, 2.0] {
            let (out, _) = rows::settled(&theme, ppp, &mut add);
            let update = out.platform_output.accesskit_update.as_ref();
            let bounds = update
                .ok_or("no nodes")?
                .nodes
                .iter()
                .find(|(_, node)| node.value() == Some("Network"))
                .and_then(|(_, node)| node.bounds())
                .ok_or("no title")?;
            let middle = 0.5 * (bounds.y0 + bounds.y1) as f32;
            let text = painted_text(&out, "Network")?;
            let want = (ppp * (middle + below) + 0.5).floor();
            let row = rows::row_of(&text, ppp);
            assert!((row - want).abs() < 0.01, "{points} pt at {ppp}: {row}");
            let own = middle - 0.5 * text.galley.size().y;
            moved += usize::from((text.pos.y - own).abs() * ppp > 0.51);
        }
    }
    assert!(moved > 0, "egui's own rows all along");
    Ok(())
}

/// A field's text stands in `input.text_box_height` with its top on a whole point (K240): the
/// baseline of Breeze's field, 31 high at 9 pt and 33 at 10.5 pt, is on rows 20 and 22, and at
/// every scale on the row that place falls on; its caret goes with it, also in an empty field.
#[test]
fn a_fields_text_is_on_its_row() -> TestResult {
    use crate::field::Field;
    let show = |ui: &mut egui::Ui, text: &mut String| {
        let field = Field {
            id: egui::Id::unique("field"),
            width: Some(120.0),
            enabled: true,
            trailing: 0.0,
            bare: None,
            least: None,
            corners: None,
            escape: false,
        };
        let (response, _) = field.show(ui, text, &[], |_, _, _| {});
        response.request_focus();
        response
    };
    for (points, at_one) in [
        (9.0, Some((31.0, 20.0))),
        (10.0, None),
        (10.5, Some((33.0, 22.0))),
        (13.5, None),
    ] {
        let theme = rows::breeze(points);
        let r = light(&theme);
        let style = r.input.text(REST);
        let below = style.centre_baseline.ok_or("no baseline stated")?;
        let high = r.input.text_box_height.ok_or("no text box stated")?;
        for ppp in [1.0, 1.25, 1.5, 2.0] {
            let (out, field) = rows::settled(&theme, ppp, |ui| show(ui, &mut "Hg".to_owned()));
            let text = painted_text(&out, "Hg")?;
            let top = field.rect.top() + (0.5 * (field.rect.height() - high)).ceil();
            let want = ((top + 0.5 * high + below) * ppp + 0.5).floor();
            let row = rows::row_of(&text, ppp);
            assert!((row - want).abs() < 0.01, "{points} pt at {ppp}: {row}");
            if let Some((height, row_in_it)) = at_one.filter(|_| ppp == 1.0) {
                assert_eq!(field.rect.height(), height, "{points} pt");
                assert_eq!(row - field.rect.top(), row_in_it, "{points} pt");
            }
            let caret = |out: &egui::FullOutput| {
                flat(&out.shapes).into_iter().find_map(|s| match s {
                    egui::Shape::LineSegment { points, .. } => Some(points.map(|p| p.y)),
                    _ => None,
                })
            };
            let with_text = caret(&out).ok_or("no caret")?;
            let line = text.pos.y + text.galley.rows[0].rect().center().y;
            let middle = 0.5 * (with_text[0] + with_text[1]);
            assert!((middle - line).abs() < 0.01, "{middle}, the line's {line}");
            let (out, _) = rows::settled(&theme, ppp, |ui| show(ui, &mut String::new()));
            assert_eq!(
                caret(&out),
                Some(with_text),
                "{points} pt at {ppp}: the caret moves at the first letter"
            );
        }
    }
    Ok(())
}

/// kde-more.md K1068 (`RasterRule::QtRaster`, its bullet on a text's row below scale 1): Qt keeps
/// the controls' logical heights and the font's logical metrics at every scale, and lays a check
/// box's and a radio button's label with its baseline on the device row `r(s × Lb)`,
/// `r(v) = floor(v + 1/2)`, Lb the logical baseline (the label's middle and its
/// `centre_baseline`), and a line edit's below 1 on `ceil(s × Lb − 1/2)`: K1068's grid, each
/// control at window y 50 to 53 and s 1 to 0.5, under kde-breeze. kde-breeze's stated baselines
/// leave the field's Lb 20.890625 below its top, so no exact half falls in the grid and the line
/// edit's own rounding of one is not reached here.
#[test]
fn below_one_a_controls_text_stands_on_k1068s_row() -> TestResult {
    use crate::line_field::LineField;
    use native_theme_egui::native_theme::RasterRule;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    assert_eq!(r.layout.raster_rule, Some(RasterRule::QtRaster));
    let high = r.input.text_box_height.ok_or("no text box stated")?;
    let field_below = r.input.text(REST).centre_baseline;
    let field_below = field_below.ok_or("no field baseline stated")?;
    let at = |ui: &mut egui::Ui, y: f32| ui.add_space(y - ui.cursor().top());
    for ppp in [1.0, 0.9, 0.8, 0.75, 0.7, 0.6, 0.5] {
        for y in [50.0, 51.0, 52.0, 53.0] {
            for words in ["Check", "Radio"] {
                let style = if words == "Check" {
                    r.checkbox.label(REST)
                } else {
                    r.radio.label(REST)
                };
                let below = style.centre_baseline.ok_or("no baseline stated")?;
                let (out, control) = rows::settled(&theme, ppp, |ui| {
                    at(ui, y);
                    if words == "Check" {
                        ui.add(CheckBox::new(&mut true, "Check"))
                    } else {
                        ui.add(RadioButton::new(true, "Radio"))
                    }
                });
                let text = painted_text(&out, words)?;
                let want = (ppp * (control.rect.center().y + below) + 0.5).floor();
                let row = rows::row_of(&text, ppp);
                assert!(
                    (row - want).abs() < 0.01,
                    "{words} at {ppp}, y {y}: on row {row}, not {want}"
                );
            }
            let (out, field) = rows::settled(&theme, ppp, |ui| {
                at(ui, y);
                let mut words = "Hg".to_owned();
                ui.add(LineField::new(&mut words).id_salt("field"))
            });
            let text = painted_text(&out, "Hg")?;
            let top = field.rect.top() + (0.5 * (field.rect.height() - high)).ceil();
            let exact = ppp * (top + 0.5 * high + field_below);
            let want = if ppp < 1.0 {
                (exact - 0.5).ceil()
            } else {
                (exact + 0.5).floor()
            };
            let row = rows::row_of(&text, ppp);
            assert!(
                (row - want).abs() < 0.01,
                "the line edit at {ppp}, y {y}: on row {row}, not {want} ({exact})"
            );
        }
    }
    Ok(())
}

/// K1068's tie (`RasterRule::QtRaster`, its bullet on a text's row below scale 1): a line edit's
/// baseline whose exact device row `s × Lb` is a half lies on the upper of the two rows below
/// scale 1, `ceil(s × Lb − 1/2)`, and on the lower at 1, `floor(s × Lb + 1/2)`. kde-breeze with
/// the field's `centre_baseline` patched so that `s × Lb` is a half at 0.5, 0.75 and 1.
#[test]
fn below_one_a_line_edits_half_row_goes_up_and_at_one_down() -> TestResult {
    use crate::line_field::LineField;
    let plain = NtTheme::preset(Preset::KdeBreeze);
    let high = light(&plain)
        .input
        .text_box_height
        .ok_or("no text box stated")?;
    let stated = light(&plain).input.text(REST).centre_baseline;
    let stated = stated.ok_or("no field baseline stated")?;
    let add = |ui: &mut egui::Ui| {
        ui.add_space(50.0 - ui.cursor().top());
        let mut words = "Hg".to_owned();
        ui.add(LineField::new(&mut words).id_salt("field"))
    };
    let middle = |field: &egui::Response| {
        let rect = field.rect;
        rect.top() + (0.5 * (rect.height() - high)).ceil() + 0.5 * high
    };
    // a baseline X with s × X a half: an odd whole at 0.5, a whole of 4k + 2 at 0.75, a half at 1
    for (ppp, step, offset) in [
        (0.5_f32, 2.0_f32, 1.0_f32),
        (0.75, 4.0, 2.0),
        (1.0, 1.0, 0.5),
    ] {
        let (_, field) = rows::settled(&plain, ppp, add);
        let near = middle(&field) + stated;
        let lb = ((near - offset) / step).round() * step + offset;
        let below = lb - middle(&field);
        let patch =
            format!("[[widgets.input.rules]]\nstates = []\ntext.centre_baseline = {below:?}\n");
        let theme = patched_theme(Preset::KdeBreeze, &patch);
        assert_eq!(light(&theme).input.text(REST).centre_baseline, Some(below));
        let (out, field) = rows::settled(&theme, ppp, add);
        let exact = ppp * (middle(&field) + below);
        assert_eq!(
            exact.fract(),
            0.5,
            "the premise at {ppp}: {exact} is a half"
        );
        let want = if ppp < 1.0 { exact - 0.5 } else { exact + 0.5 };
        let row = rows::row_of(&painted_text(&out, "Hg")?, ppp);
        assert!(
            (row - want).abs() < 0.01,
            "the line edit at {ppp}: on row {row}, not {want} ({exact})"
        );
    }
    Ok(())
}
