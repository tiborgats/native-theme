//! The two step buttons beside each other, `input.step_buttons` `Row`, and their boxes,
//! `input.step_button`.

use super::*;

const LINE: egui::Color32 = egui::Color32::from_rgb(0x70, 0x80, 0x90);
const REST: egui::Color32 = egui::Color32::from_rgb(0x10, 0x20, 0x30);
const HOVER: egui::Color32 = egui::Color32::from_rgb(0x40, 0x50, 0x60);

/// Breeze with its step buttons in a row, 2 from the field's end, each 30 x 20 with a line on
/// its start side.
fn in_a_row() -> NtTheme {
    patched_theme(
        Preset::KdeBreeze,
        "[widgets.input]\nstep_buttons = { row = { inset = 2.0, button_width = 30.0, \
         button_height = 20.0 } }\n\n\
         [[widgets.input.rules]]\nstep_button.fill = \"#102030\"\n\
         step_button.stroke = { top = { width = 0.0, paint = \"none\" }, \
         right = { width = 0.0, paint = \"none\" }, bottom = { width = 0.0, paint = \"none\" }, \
         left = { width = 1.0, paint = \"#708090\" }, align = \"inside\" }\n\n\
         [[widgets.input.rules]]\nstates = [\"hover\"]\nstep_button.fill = \"#405060\"\n",
    )
}

impl Number {
    /// The rectangles of the colour `fill` in `button`.
    fn boxes(&self, button: egui::Rect, fill: egui::Color32) -> Vec<egui::Rect> {
        rects(&self.out)
            .into_iter()
            .filter(|shape| shape.fill == fill && button.contains(shape.rect.center()))
            .map(|shape| shape.rect)
            .collect()
    }

    /// The middle of the ink of the one painted sign that is among `signs`, and its colour.
    fn sign(&self, signs: [&str; 2]) -> Result<(egui::Pos2, egui::Color32), String> {
        let [one, other] = signs.map(|sign| painted_text(&self.out, sign));
        let text = one.or(other)?;
        let ink = text.galley.mesh_bounds.translate(text.pos.to_vec2());
        let section = text.galley.job.sections.first().ok_or("no section")?;
        Ok((ink.center(), section.format.color))
    }
}

const MINUS: [&str; 2] = ["\u{2212}", "-"];
const PLUS: [&str; 2] = ["+", "+"];

/// Without the row the two would stand one above the other, the one up at the top, with arrows.
#[test]
fn the_two_buttons_stand_beside_each_other_the_minus_first() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let atlas = atlas_of(&in_a_row(), |c| c.with_direction(direction));
        let number = Number::of(installed_atlas(&atlas), 5.0);
        let (up, down) = (number.arrow("up")?, number.arrow("down")?);
        assert_eq!(
            (up.size(), down.size()),
            (egui::vec2(30.0, 20.0), up.size())
        );
        assert_eq!((up.top() - number.field.top(), up.top()), (6.0, down.top()));
        if direction == Direction::Ltr {
            assert_eq!(number.field.right() - up.right(), 2.0);
            assert_eq!(down.right(), up.left(), "they touch");
        } else {
            assert_eq!(up.left() - number.field.left(), 2.0);
            assert_eq!(up.right(), down.left(), "they touch");
        }
        for (signs, button) in [(MINUS, down), (PLUS, up)] {
            let off = number.sign(signs)?.0 - button.center();
            assert!(off.abs().max_elem() <= 0.6, "{signs:?} {off:?}");
        }
        assert!(number.mesh(up).is_err() && number.mesh(down).is_err());
    }
    Ok(())
}

/// Without the boxes the signs would stand on the field alone.
#[test]
fn each_button_is_the_themes_box_in_its_own_state() -> TestResult {
    let theme = in_a_row();
    let mut number = Number::of(installed_still(&theme), 100.0);
    let (up, down) = (number.arrow("up")?, number.arrow("down")?);
    assert_eq!(number.boxes(up, REST), [up]);
    assert_eq!(number.boxes(down, REST), [down]);
    for _ in 0..2 {
        number.frame(moved(down.center()));
    }
    assert_eq!(number.boxes(down, HOVER), [down]);
    assert_eq!(number.boxes(up, REST), [up], "the other one stays at rest");
    for button in [up, down] {
        let edge = egui::Rect::from_min_size(button.min, egui::vec2(1.0, 20.0));
        assert_eq!(number.boxes(button, LINE), [edge]);
    }
    let arrow = |state| reads::icon(&light(&theme).input.step_arrow(state));
    assert_eq!(
        Some(number.sign(PLUS)?.1),
        arrow(WidgetState::DISABLED),
        "at the range's end"
    );
    assert_eq!(Some(number.sign(MINUS)?.1), arrow(WidgetState::HOVER));
    Ok(())
}

/// An opacity the theme states for a disabled button is the button's own: its box is drawn at it
/// at the range's end, and in a disabled field at the field's opacity over it (GN-89.31); left
/// out, the line would be at full strength and at the field's 0.5 alone. A disabled colour of the
/// box's own is final; faded as the others, it would be at half in the disabled field.
#[test]
fn a_disabled_buttons_opacity_is_its_own_under_the_fields() -> TestResult {
    let sides = "step_button.stroke = { top = { width = 0.0, paint = \"none\" }, \
                 right = { width = 0.0, paint = \"none\" }, \
                 bottom = { width = 0.0, paint = \"none\" }, \
                 left = { width = 1.0, paint = \"";
    let end = "\" }, align = \"inside\" }\n";
    for (stated, at_the_bound, in_a_disabled_field) in [
        (
            "step_button.opacity = 0.3\n".to_owned(),
            [REST, LINE].map(|color| color.gamma_multiply(0.3)),
            [REST, LINE].map(|color| color.gamma_multiply(0.5 * 0.3)),
        ),
        (
            format!("step_button.fill = \"#405060\"\n{sides}#405060{end}"),
            [HOVER; 2],
            [HOVER; 2],
        ),
    ] {
        let theme = patched_theme(
            Preset::KdeBreeze,
            &format!(
                "[widgets.input]\ndisabled_opacity = 0.5\n\
                 step_buttons = {{ row = {{ inset = 2.0, button_width = 30.0, \
                 button_height = 20.0 }} }}\n\n\
                 [[widgets.input.rules]]\nstep_button.fill = \"#102030\"\n{sides}#708090{end}\n\
                 [[widgets.input.rules]]\nstates = [\"disabled\"]\n{stated}"
            ),
        );
        let mut number = Number::of(installed_still(&theme), 100.0);
        let up = number.arrow("up")?;
        let edge = egui::Rect::from_min_size(up.min, egui::vec2(1.0, 20.0));
        let drawn = |number: &Number, [fill, line]: [egui::Color32; 2]| {
            number.boxes(up, fill).contains(&up) && number.boxes(up, line).contains(&edge)
        };
        assert!(drawn(&number, at_the_bound), "{stated}: at the bound");
        for _ in 0..2 {
            let Number { ctx, value, .. } = &mut number;
            let (out, _) = response(ctx, idle(), |ui| {
                ui.add(SpinBox::new(value, 0.0..=100.0).width(84.0).enabled(false))
            });
            number.out = out;
        }
        assert!(drawn(&number, in_a_disabled_field), "{stated}: disabled");
    }
    Ok(())
}

/// Square there, the outer button's fill would cover the field's rounded corners and, laid on
/// the whole of its place, the field's line.
#[test]
fn a_button_at_the_fields_end_keeps_inside_its_line_and_corners() -> TestResult {
    let theme = patched_theme(
        Preset::Adwaita,
        "[widgets.input]\nstep_buttons = { row = { inset = 0.0, button_width = 33.0, \
         button_height = 60.0 } }\n\n\
         [[widgets.input.rules]]\nstates = []\nfield.corners = { radius = 9.0 }\n\
         field.stroke = { width = 1.0, color = \"#708090\", align = \"inside\" }\n\
         step_button.fill = \"#102030\"\n",
    );
    for direction in [Direction::Ltr, Direction::Rtl] {
        let atlas = atlas_of(&theme, |c| c.with_direction(direction));
        let number = Number::of(installed_atlas(&atlas), 5.0);
        let boxes: Vec<_> = rects(&number.out)
            .into_iter()
            .filter(|shape| shape.fill == REST)
            .collect();
        assert_eq!(boxes.len(), 2);
        for shape in boxes {
            let (left, right) = (
                shape.rect.left() - number.field.left(),
                number.field.right() - shape.rect.right(),
            );
            let round = |distance: f32| if distance < 2.0 { 8 } else { 0 };
            let corners = egui::CornerRadius {
                nw: round(left),
                sw: round(left),
                ne: round(right),
                se: round(right),
            };
            assert_eq!(shape.corner_radius, corners, "{direction:?} {left} {right}");
            assert_eq!(
                shape.rect.y_range(),
                number.field.shrink(1.0).y_range(),
                "inside the line"
            );
            assert!(left >= 1.0 && right >= 1.0, "{direction:?} {left} {right}");
        }
        let ends = [number.arrow("up")?, number.arrow("down")?];
        assert_eq!(ends.map(|end| end.width()), [33.0; 2]);
    }
    Ok(())
}

/// Unmirrored, the line between the two would stand at the row's outer end.
#[test]
fn from_right_to_left_a_buttons_start_line_is_the_right_one() -> TestResult {
    let atlas = atlas_of(&in_a_row(), |c| c.with_direction(Direction::Rtl));
    let number = Number::of(installed_atlas(&atlas), 5.0);
    let up = number.arrow("up")?;
    let edge = egui::Rect::from_min_max(egui::pos2(up.right() - 1.0, up.top()), up.max);
    assert_eq!(number.boxes(up, LINE), [edge]);
    Ok(())
}

/// With the places of the column's halves kept, a press on the minus would step up.
#[test]
fn a_press_steps_by_the_button_under_it() -> TestResult {
    let mut number = Number::of(installed_still(&in_a_row()), 5.0);
    for (name, value) in [("down", 4.0), ("up", 5.0), ("up", 6.0)] {
        let at = number.arrow(name)?.center();
        number.frame(moved(at));
        number.frame(pointer(at, true));
        number.frame(pointer(at, false));
        assert_eq!(number.value, value, "{name}");
    }
    Ok(())
}

/// The box is the row's alone: drawn in the column too, Breeze's arrows would stand on it.
#[test]
fn a_column_has_no_boxes() {
    let stated = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.input.rules]]\nstep_button.fill = \"#102030\"\n",
    );
    let shapes = |theme: &NtTheme| flat(&Number::of(installed_still(theme), 5.0).out.shapes);
    assert!(shapes(&stated) == shapes(&NtTheme::preset(Preset::KdeBreeze)));
}
