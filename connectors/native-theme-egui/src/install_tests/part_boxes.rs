//! What the install plugin draws of a part's box in egui's rectangle's place
//! (`crate::part_box`): the frames egui's own widgets paint, by `style::frame_looks`, and the
//! surfaces', by their carriers.

use egui::{Rect, Shape, Ui, vec2};
use native_theme::{Preset, Theme};

use super::{TestResult, pass, patched, theme_atlas};
use crate::{NativeThemeUiExt as _, Role, RoleVariant, Surface};

/// The shapes of the third pass of `f` under `theme`, light, its window focused.
fn drawn(theme: &Theme, mut f: impl FnMut(&mut Ui)) -> Result<Vec<Shape>, crate::Unmapped> {
    let ctx = egui::Context::default();
    theme_atlas(theme)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    let mut shapes = Vec::new();
    for _ in 0..3 {
        let input = egui::RawInput {
            focused: true,
            ..Default::default()
        };
        let out = pass(&ctx, input, &mut f);
        shapes = out.shapes.into_iter().map(|c| c.shape).collect();
    }
    Ok(shapes)
}

/// How often a shape of `shapes` holds one that `is`, and how often one is a rectangle round
/// `rect`.
fn count(shapes: &[Shape], rect: Rect, is: fn(&Shape) -> bool) -> (usize, usize) {
    let mut found = (0, 0);
    for shape in shapes {
        if let Shape::Vec(inner) = shape {
            let (a, b) = count(inner, rect, is);
            found = (found.0 + a, found.1 + b);
        } else if shape.visual_bounding_rect().intersects(rect) {
            found.0 += usize::from(is(shape));
            let round_it =
                |r: &Rect| (r.min - rect.min).length() < 1.0 && (r.max - rect.max).length() < 1.0;
            found.1 += usize::from(matches!(shape, Shape::Rect(r) if round_it(&r.rect)));
        }
    }
    found
}

fn mesh(shape: &Shape) -> bool {
    matches!(shape, Shape::Mesh(_))
}

fn path(shape: &Shape) -> bool {
    matches!(shape, Shape::Path(_))
}

/// Whether a mesh has a vertex in `color`.
fn in_color(shape: &Shape, color: egui::Color32) -> bool {
    matches!(shape, Shape::Mesh(m) if m.vertices.iter().any(|v| v.color == color))
}

fn green(shape: &Shape) -> bool {
    in_color(shape, egui::Color32::from_rgb(0, 255, 0))
}

fn magenta(shape: &Shape) -> bool {
    in_color(shape, egui::Color32::from_rgb(255, 0, 255))
}

/// Draws an egui button in the button role's scope, disabled where `off`, and keeps its place.
fn button(place: &mut Rect, off: bool) -> impl FnMut(&mut Ui) + '_ {
    move |ui| {
        let variant = if off {
            RoleVariant::Disabled
        } else {
            RoleVariant::Normal
        };
        ui.native_scope(Role::Button, variant, |ui| {
            let add = |ui: &mut Ui| *place = ui.button("Button").rect;
            ui.add_enabled_ui(!off, add);
        });
    }
}

/// egui's own button under a theme that states a gradient for its body is the gradient, a mesh,
/// in the rectangle's place; continuous corners are a path; kde-breeze's own button, which
/// states neither, stays the one rectangle. Without the table of frames all three are it.
#[test]
fn eguis_button_is_drawn_as_its_part_states_it() -> TestResult {
    let rules = |body: &str| format!("[[widgets.button.rules]]\nstates = []\n{body}\n");
    let graded = patched(
        Preset::KdeBreeze,
        &rules(
            "body.fill = { kind = \"linear_gradient\", angle_deg = 180.0, stops = [{ offset = 0.0, color = \"#ff0000\" }, { offset = 1.0, color = \"#0000ff\" }] }",
        ),
    )?;
    let curved = patched(
        Preset::KdeBreeze,
        &rules("body.corners = { radius = 8.0, curve = \"continuous\" }"),
    )?;
    let mut rect = Rect::NOTHING;
    let shapes = drawn(&graded, button(&mut rect, false))?;
    let (meshes, boxes) = count(&shapes, rect, mesh);
    assert!(meshes > 0 && boxes == 0, "{meshes} meshes, {boxes} boxes");
    let shapes = drawn(&curved, button(&mut rect, false))?;
    let (paths, boxes) = count(&shapes, rect, path);
    assert!(paths > 0 && boxes == 0, "{paths} paths, {boxes} boxes");
    for off in [false, true] {
        let shapes = drawn(&Theme::preset(Preset::KdeBreeze), button(&mut rect, off))?;
        let (meshes, boxes) = count(&shapes, rect, mesh);
        assert_eq!((meshes, boxes), (0, 1), "off: {off}");
    }
    Ok(())
}

/// A button and a text field whose parts state one line, one radius and one fill but another
/// lower line each, as windows-11's do, are each drawn with their own: the field's frame is told
/// by its widget's rectangle.
#[test]
fn a_button_and_a_field_alike_but_for_a_side_are_each_drawn_as_stated() -> TestResult {
    let sided = |widget: &str, part: &str, lower: &str| {
        let grey = "{ width = 1.0, paint = \"#808080\" }";
        let lower = format!("{{ width = 1.0, paint = \"{lower}\" }}");
        format!(
            "[[widgets.{widget}.rules]]\nstates = []\n\
             {part}.corners = {{ radius = 6.0, curve = \"circular\" }}\n\
             {part}.fill = \"#ffffff\"\n\
             {part}.stroke = {{ top = {grey}, right = {grey}, bottom = {lower}, left = {grey}, align = \"inside\" }}\n"
        )
    };
    let [button_line, field_line] = ["#00ff00", "#ff00ff"];
    let theme = patched(
        Preset::KdeBreeze,
        &format!(
            "{}{}",
            sided("button", "body", button_line),
            sided("input", "field", field_line)
        ),
    )?;
    let [mut at_button, mut at_field] = [Rect::NOTHING; 2];
    let shapes = drawn(&theme, |ui| {
        button(&mut at_button, false)(ui);
        ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
            at_field = ui
                .add(egui::TextEdit::singleline(&mut String::from("Field")))
                .rect;
        });
    })?;
    assert_eq!(count(&shapes, at_button, green), (1, 0));
    assert_eq!(count(&shapes, at_button, magenta), (0, 0));
    assert_eq!(count(&shapes, at_field, magenta), (1, 0));
    assert_eq!(count(&shapes, at_field, green), (0, 0));
    Ok(())
}

/// A card whose theme states a line on its lower side alone round corners of 6 draws it, its
/// frame stroking none, where egui's frame keeps its stock line and the atlas noted the
/// stroke unmapped; and a card with continuous corners is drawn on them.
#[test]
fn a_cards_box_is_drawn_as_its_part_states_it() -> TestResult {
    let none = "{ width = 0.0, paint = \"none\" }";
    let line = "{ width = 2.0, paint = \"#ff00ff\" }";
    let theme = |container: &str| {
        patched(
            Preset::KdeBreeze,
            &format!("[[widgets.card.rules]]\nstates = []\n{container}\n"),
        )
    };
    let sided = theme(&format!(
        "container.corners = {{ radius = 6.0, curve = \"circular\" }}\n\
         container.stroke = {{ top = {none}, right = {none}, bottom = {line}, left = {none}, align = \"inside\" }}"
    ))?;
    let curved = theme("container.corners = { radius = 6.0, curve = \"continuous\" }")?;
    let mut rect = Rect::NOTHING;
    let mut show =
        |theme: &Theme, is: fn(&Shape) -> bool| -> Result<(usize, usize), crate::Unmapped> {
            let shapes = drawn(theme, |ui| {
                let frame = ui.native_frame(Surface::Card);
                rect = frame
                    .show(ui, |ui| ui.allocate_space(vec2(80.0, 40.0)))
                    .response
                    .rect;
            })?;
            Ok(count(&shapes, rect, is))
        };
    assert_eq!(show(&sided, magenta)?, (1, 0));
    assert!(show(&curved, path)?.0 > 0);
    let atlas = theme_atlas(&sided)?;
    let home = crate::Note::unmapped("card.container(NONE).stroke.width");
    assert!(!atlas.notes().contains(&home), "{:?}", atlas.notes());
    Ok(())
}
