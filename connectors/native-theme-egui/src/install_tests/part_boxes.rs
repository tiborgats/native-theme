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

/// The text field with the focus is drawn with the focused field's box in an immediate viewport
/// too, where the two states' frames differ in nothing but it, a gradient of one middle here:
/// after such a viewport's pass egui's memory, asked before for the focus, is its parent's again,
/// and the field got the resting box. Without the focus it keeps that one.
#[test]
fn an_immediate_viewports_focused_field_is_drawn_as_focused() -> TestResult {
    let rule = |states: &str, end: &str| {
        let stop = |at: f32, color: &str| format!("{{ offset = {at:.1}, color = \"{color}\" }}");
        // flat at both ends, so that the corners inside the line are in `end` itself
        let ends = [stop(0.0, end), stop(0.3, end)];
        let back = [stop(0.7, end), stop(1.0, end)];
        let stops = [ends.join(", "), stop(0.5, "#c0c0c0"), back.join(", ")].join(", ");
        format!(
            "[[widgets.input.rules]]\nstates = [{states}]\n\
             field.corners = {{ radius = 6.0, curve = \"circular\" }}\n\
             field.stroke = {{ width = 1.0, color = \"#808080\" }}\n\
             field.fill = {{ kind = \"linear_gradient\", angle_deg = 180.0, stops = [{stops}] }}\n"
        )
    };
    let rules = [rule("", "#00ff00"), rule("\"focused\"", "#ff00ff")].concat();
    let theme = patched(Preset::KdeBreeze, &rules)?;
    let r = theme.resolve(&native_theme::ThemeContext::light());
    let painted = egui::Id::unique("the child's shapes");
    egui::Context::set_immediate_viewport_renderer(move |ctx, viewport| {
        let this = viewport.ids.this;
        let mut input = egui::RawInput {
            viewport_id: this,
            focused: true,
            ..Default::default()
        };
        input.viewports.insert(this, egui::ViewportInfo::default());
        let mut show = viewport.viewport_ui_cb;
        let out = pass(ctx, input, |ui| show(ui));
        let shapes: Vec<Shape> = out.shapes.into_iter().map(|c| c.shape).collect();
        ctx.data_mut(|d| d.insert_temp(painted, shapes));
    });
    for (focus, wanted) in [(false, (1, 0)), (true, (0, 1))] {
        let ctx = egui::Context::default();
        ctx.set_embed_viewports(false);
        theme_atlas(&theme)?.install(&ctx);
        ctx.set_theme(egui::Theme::Light);
        let id = egui::Id::unique("the child's field");
        let child = egui::ViewportId::from_hash_of("the child");
        let (mut rect, mut text) = (Rect::NOTHING, String::from("Field"));
        for _ in 0..4 {
            let input = egui::RawInput {
                focused: true,
                ..Default::default()
            };
            let _ = pass(&ctx, input, |ui| {
                let builder = egui::ViewportBuilder::default();
                ui.ctx().show_viewport_immediate(child, builder, |ui, _| {
                    if focus {
                        ui.memory_mut(|m| m.request_focus(id));
                    }
                    ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                        let frame = crate::input_frame(ui, id, &r).expect("the field's frame");
                        let field = egui::TextEdit::singleline(&mut text).id(id).frame(frame);
                        rect = ui.add(field).rect;
                    });
                });
            });
        }
        let shapes: Option<Vec<Shape>> = ctx.data(|d| d.get_temp(painted));
        let shapes = shapes.ok_or("the child painted nothing")?;
        let (rest, _) = count(&shapes, rect, green);
        let (focused, _) = count(&shapes, rect, magenta);
        assert_eq!((rest, focused), wanted, "with the focus: {focus}");
    }
    Ok(())
}

/// egui's own popups, a `Popup` in the style of the menu's cell and in the open list's, whose
/// panel states a line on its lower side alone round corners of 6, are drawn with it, egui
/// stroking no outline and the margin holding the line; a list that states no stroke, material-3's,
/// takes the menu's (the 0.8.3 spec's E3), one that states its own, windows-11's, that, whatever
/// the menu's. With egui's one outline kept, no popup holds either colour and the atlas notes the
/// stroke unmapped.
#[test]
fn eguis_popups_are_drawn_with_each_sides_line() -> TestResult {
    use native_theme::{PartStated, WidgetState};
    let lined = |widget: &str, part: &str, color: &str| {
        let none = "{ width = 0.0, paint = \"none\" }";
        let line = format!("{{ width = 2.0, paint = \"{color}\" }}");
        format!(
            "[[widgets.{widget}.rules]]\nstates = []\n\
             {part}.corners = {{ radius = 6.0, curve = \"circular\" }}\n\
             {part}.stroke = {{ top = {none}, right = {none}, bottom = {line}, left = {none}, align = \"inside\" }}\n"
        )
    };
    let menu = lined("menu", "panel", "#00ff00");
    let both = format!("{menu}{}", lined("combo_box", "list", "#ff00ff"));
    type Lined = fn(&Shape) -> bool;
    let cases: [(Preset, bool, &str, Lined); 2] = [
        (Preset::Material3, false, &menu, green),
        (Preset::Windows11, true, &both, magenta),
    ];
    for (preset, states, patch, in_list) in cases {
        let unpatched = Theme::preset(preset).resolve(&native_theme::ThemeContext::light());
        let own = unpatched.combo_box.list(WidgetState::NONE);
        assert_eq!(
            own.stated.contains(PartStated::STROKE),
            states,
            "{preset:?}: the case"
        );
        let theme = patched(preset, patch)?;
        let atlas = theme_atlas(&theme)?;
        let r = theme.resolve(&native_theme::ThemeContext::light());
        for home in [
            "menu.panel(NONE).stroke.width",
            "combo_box.list(NONE).stroke.width",
        ] {
            let note = crate::Note::unmapped(home);
            assert!(!atlas.notes().contains(&note), "{:?}", atlas.notes());
        }
        for (role, line) in [
            (Role::Menu, green as fn(&Shape) -> bool),
            (Role::ComboBoxList, in_list),
        ] {
            let ctx = egui::Context::default();
            atlas.install(&ctx);
            ctx.set_theme(egui::Theme::Light);
            let (mut rect, mut below) = (Rect::NOTHING, 0.0);
            let mut shapes = Vec::new();
            // a second apart, so that the popup's fade has ended
            for time in 0..12 {
                let input = egui::RawInput {
                    focused: true,
                    ..super::at_time(f64::from(time))
                };
                let out = pass(&ctx, input, |ui| {
                    let opener = ui.button("Open");
                    let popup = egui::Popup::from_response(&opener).open(true);
                    let Some(style) = crate::role_modifier(ui, role, RoleVariant::Normal) else {
                        return;
                    };
                    let shown = popup.style(style).show(|ui| {
                        assert_eq!(
                            ui.visuals().window_stroke,
                            egui::Stroke::NONE,
                            "{preset:?} {role:?}"
                        );
                        ui.allocate_space(vec2(80.0, 40.0)).1
                    });
                    if let Some(shown) = shown {
                        rect = shown.response.rect;
                        below = rect.bottom() - shown.inner.bottom();
                    }
                });
                shapes = out.shapes.into_iter().map(|c| c.shape).collect();
            }
            assert_eq!(count(&shapes, rect, line), (1, 0), "{preset:?} {role:?}");
            // the padding of the first panel that states one: the list's, the menu's, the popover's
            let list = (role == Role::ComboBoxList).then(|| r.combo_box.list(WidgetState::NONE));
            let menu = r.menu.panel(WidgetState::NONE);
            let padding = list
                .into_iter()
                .chain([menu, r.popover.panel.clone()])
                .find(|panel| panel.stated.contains(PartStated::PADDING_BOTTOM))
                .ok_or("no panel states a padding")?
                .padding
                .bottom;
            assert!(
                (below - (padding + 2.0)).abs() < 1.0,
                "{preset:?} {role:?}: {below}"
            );
        }
    }
    Ok(())
}

/// macos-golden-gate states the sides of its dark menu's and open list's panels apart: the atlas
/// notes neither, and both cells leave the outline to the plugin. With egui's one outline they
/// stroke it, noted.
#[test]
fn golden_gates_dark_popups_leave_their_sides_to_the_plugin() -> TestResult {
    let atlas = theme_atlas(&Theme::preset(Preset::MacosGoldenGate))?;
    for home in [
        "menu.panel(NONE).stroke.width",
        "combo_box.list(NONE).stroke.width",
    ] {
        let note = crate::Note::unmapped(home);
        assert!(!atlas.notes().contains(&note), "{home}");
    }
    let dark = atlas.scheme_in(egui::Theme::Dark, true);
    for role in [Role::Menu, Role::ComboBoxList] {
        let style = dark.cell(role, RoleVariant::Normal);
        assert_eq!(style.visuals.window_stroke, egui::Stroke::NONE, "{role:?}");
        let drawn = dark
            .carriers
            .entries()
            .iter()
            .find(|(carrier, _)| *carrier == style.visuals.popup_shadow)
            .and_then(|(_, entry)| entry.more.as_ref());
        assert!(drawn.is_some_and(crate::part_box::uneven), "{role:?}");
    }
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
