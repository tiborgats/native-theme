//! Audit 152 end to end (`reviews/design-audit-152.md`, section 5, tests 3 and 4): below scale
//! 1, under kde-breeze's `layout.raster_rule` `QtRaster`, the line of each frame egui's own
//! widgets and containers draw lies on its part's stated path after the install plugin's
//! `output_hook`, the line `pixels::line_on` lays on the part's stated stroke inset and corners;
//! under a theme that states no raster rule (adwaita) the plugin leaves every such frame as egui
//! drew it.
//!
//! A recorder registered before the install keeps each pass's shapes as egui drew them, one after
//! it as the plugin left them (egui runs the plugins' output hooks in the order they were added,
//! `egui/src/plugin.rs`, `PluginsOrdered::on_output`).

use std::sync::{Arc, Mutex};

use egui::epaint::{ClippedShape, RectShape};
use native_theme::{PartStyle, Preset, ResolvedTheme, WidgetState};

use super::{Outputs, TestResult, at_time, bare_context, pass, preset_atlas};
use crate::pixels::{FramePath, line_on};
use crate::{NativeThemeUiExt as _, Role, RoleVariant, Surface};

/// The scales the frames are drawn at: below one, where Qt's thin pen lays a 1 px line; at 0.5
/// every box of the paths audit 152b parts lays other pixels (`reviews/design-audit-152b.md`,
/// section 3).
const SCALES: [f32; 2] = [0.75, 0.5];

/// The passes each case runs, a second apart, so every fade has ended (as the carrier tests run
/// them).
const PASSES: u32 = 12;

/// Every output a pass hands the plugins before the install plugin's, kept in order.
#[derive(Clone, Default)]
struct Before(Arc<Mutex<Vec<Vec<ClippedShape>>>>);

impl egui::Plugin for Before {
    fn debug_name(&self) -> &'static str {
        "the audit 152 tests' recorder before the install"
    }

    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        if let Ok(mut kept) = self.0.lock() {
            kept.push(output.shapes.clone());
        }
    }
}

impl Before {
    /// The outputs kept since the last call.
    fn take(&self) -> Vec<Vec<ClippedShape>> {
        self.0
            .lock()
            .map(|mut kept| std::mem::take(&mut *kept))
            .unwrap_or_default()
    }
}

/// The part a frame is drawn for, as the resolved theme states it.
type PartOf = fn(&ResolvedTheme) -> PartStyle;

/// A frame a case shows: its name, the rectangle of the response that holds it, the part it is
/// drawn for, and whether the next pass moves the pointer onto it.
struct Shown {
    name: &'static str,
    rect: egui::Rect,
    part: PartOf,
    hover: bool,
}

impl Shown {
    fn new(name: &'static str, rect: egui::Rect, part: PartOf) -> Self {
        Self {
            name,
            rect,
            part,
            hover: false,
        }
    }
}

/// One case: what it shows in a pass.
type Case = fn(&mut egui::Ui) -> Vec<Shown>;

/// A `Button` on the root `Ui`, at rest: the base style's `button.body` entries.
fn button(ui: &mut egui::Ui) -> Vec<Shown> {
    let rect = ui.button("button").rect;
    vec![Shown::new("button", rect, |r| {
        r.button.body(WidgetState::NONE)
    })]
}

/// [`text_edit`] without the focus.
fn resting_text_edit(ui: &mut egui::Ui) -> Vec<Shown> {
    text_edit(ui, false)
}

/// [`text_edit`] with the focus.
fn focused_text_edit(ui: &mut egui::Ui) -> Vec<Shown> {
    text_edit(ui, true)
}

/// [`text_edit`] without the focus, the pointer on it: its line is the hovered combo row's
/// under kde-breeze, its fill not (audit 152b, collision 2).
fn hovered_text_edit(ui: &mut egui::Ui) -> Vec<Shown> {
    text_edit(ui, false)
        .into_iter()
        .map(|shown| Shown {
            name: "hovered text edit",
            part: |r| r.input.field(WidgetState::HOVER),
            hover: true,
            ..shown
        })
        .collect()
}

/// egui's own group frame (`Ui::group`), unscoped: the base style's `noninteractive` line, the
/// group box's part (audit 152b, collision 1).
fn egui_group(ui: &mut egui::Ui) -> Vec<Shown> {
    let rect = ui.group(|ui| ui.label("in a group")).response.rect;
    vec![Shown::new("egui group", rect, |r| {
        r.group_box.container(WidgetState::NONE)
    })]
}

/// [`combo_box`] closed.
fn closed_combo_box(ui: &mut egui::Ui) -> Vec<Shown> {
    combo_box(ui, false)
}

/// [`combo_box`] open.
fn open_combo_box(ui: &mut egui::Ui) -> Vec<Shown> {
    combo_box(ui, true)
}

/// A single-line `TextEdit` in the `Role::Input` scope, focused or not.
fn text_edit(ui: &mut egui::Ui, focused: bool) -> Vec<Shown> {
    let id = egui::Id::unique("audit 152 text edit");
    let rect = ui
        .native_scope(Role::Input, RoleVariant::Normal, |ui| {
            let mut text = String::from("text");
            let response = ui.add(egui::TextEdit::singleline(&mut text).id(id));
            if focused {
                response.request_focus();
            }
            response.rect
        })
        .inner;
    if focused {
        vec![Shown::new("focused text edit", rect, |r| {
            r.input.field(WidgetState::FOCUSED)
        })]
    } else {
        vec![Shown::new("text edit", rect, |r| {
            r.input.field(WidgetState::NONE)
        })]
    }
}

/// A `ComboBox` in the `Role::ComboBox` scope, its list in `Role::ComboBoxList`'s cell
/// (`ComboBox::popup_style`), closed or held open with the pointer on its second row.
fn combo_box(ui: &mut egui::Ui, open: bool) -> Vec<Shown> {
    ui.native_scope(Role::ComboBox, RoleVariant::Normal, |ui| {
        let salt = "audit 152 combo box";
        // `ComboBox::show_ui`'s ids (`egui/src/containers/combo_box.rs`)
        let popup = ui.make_persistent_id(salt).with("popup");
        if open {
            egui::Popup::open_id(ui.ctx(), popup);
        }
        let mut combo = egui::ComboBox::from_id_salt(salt).selected_text("one");
        if let Some(modifier) = crate::role_modifier(ui, Role::ComboBoxList, RoleVariant::Normal) {
            combo = combo.popup_style(modifier);
        }
        let mut rows = Vec::new();
        let field = combo
            .show_ui(ui, |ui| {
                for name in ["one", "two", "three"] {
                    rows.push(ui.selectable_label(false, name).rect);
                }
            })
            .response
            .rect;
        if !open {
            return vec![Shown::new("closed combo box", field, |r| {
                r.combo_box.field(WidgetState::NONE)
            })];
        }
        let mut shown = vec![Shown::new("open combo box", field, |r| {
            r.combo_box.field(WidgetState::OPEN)
        })];
        if let Some(list) = ui.ctx().memory(|m| m.area_rect(popup)) {
            shown.push(Shown::new("combo box list", list, |r| {
                r.combo_box.list(WidgetState::NONE)
            }));
        }
        if let Some(&row) = rows.get(1) {
            shown.push(Shown {
                hover: true,
                ..Shown::new("hovered row", row, |r| r.combo_box.item(WidgetState::HOVER))
            });
        }
        shown
    })
    .inner
}

/// A popup frame in the `Role::Menu` cell: the menu's panel.
fn menu(ui: &mut egui::Ui) -> Vec<Shown> {
    let rect = ui
        .native_scope(Role::Menu, RoleVariant::Normal, |ui| {
            egui::Frame::popup(ui.style())
                .show(ui, |ui| ui.label("in a menu"))
                .response
                .rect
        })
        .inner;
    vec![Shown::new("menu", rect, |r| {
        r.menu.panel(WidgetState::NONE)
    })]
}

/// `native_frame(surface)` round a label.
fn framed(ui: &mut egui::Ui, surface: Surface) -> egui::Rect {
    ui.native_frame(surface)
        .show(ui, |ui| ui.label("in a frame"))
        .response
        .rect
}

/// A group box's frame.
fn group_box(ui: &mut egui::Ui) -> Vec<Shown> {
    let rect = framed(ui, Surface::GroupBox);
    vec![Shown::new("group box", rect, |r| {
        r.group_box.container(WidgetState::NONE)
    })]
}

/// A card's frame.
fn card(ui: &mut egui::Ui) -> Vec<Shown> {
    let rect = framed(ui, Surface::Card);
    vec![Shown::new("card", rect, |r| {
        r.card.container(WidgetState::NONE)
    })]
}

/// A tool tip held open.
fn tooltip(ui: &mut egui::Ui) -> Vec<Shown> {
    let shown = egui::Tooltip::always_open(
        ui.ctx().clone(),
        egui::LayerId::background(),
        egui::Id::unique("audit 152 tooltip owner"),
        egui::PopupAnchor::Position(egui::pos2(300.0, 300.0)),
    )
    .show(|ui| ui.label("in a tooltip"));
    shown
        .map(|inner| {
            vec![Shown::new("tooltip", inner.response.rect, |r| {
                r.tooltip.panel.clone()
            })]
        })
        .unwrap_or_default()
}

/// Every case of tests 3 and 4, by name.
const CASES: [(&str, Case); 11] = [
    ("button", button),
    ("text edit", resting_text_edit),
    ("focused text edit", focused_text_edit),
    ("hovered text edit", hovered_text_edit),
    ("egui group", egui_group),
    ("closed combo box", closed_combo_box),
    ("open combo box", open_combo_box),
    ("menu", menu),
    ("group box", group_box),
    ("card", card),
    ("tooltip", tooltip),
];

/// What one case left: the frames it showed in the last pass, and that pass's shapes before and
/// after the install plugin.
struct Ran {
    shown: Vec<Shown>,
    before: Vec<ClippedShape>,
    after: Vec<ClippedShape>,
}

/// `case` run [`PASSES`] times at `scale` on a bare context with `preset` installed between two
/// recorders, the pointer on the frame the last pass marked `hover`.
fn run(
    preset: Preset,
    case: Case,
    scale: f32,
) -> Result<(egui::Context, Ran), Box<dyn std::error::Error>> {
    let ctx = bare_context();
    let before = Before::default();
    ctx.add_plugin(before.clone());
    preset_atlas(preset)?.install(&ctx);
    let after = Outputs::default();
    ctx.add_plugin(after.clone());
    let mut shown = Vec::new();
    let mut pointer: Option<egui::Pos2> = None;
    for step in 0..PASSES {
        let mut input = at_time(f64::from(step));
        if let Some(viewport) = input.viewports.get_mut(&egui::ViewportId::ROOT) {
            viewport.native_pixels_per_point = Some(scale);
        }
        if let Some(at) = pointer {
            input.events.push(egui::Event::PointerMoved(at));
        }
        let _ = pass(&ctx, input, |ui| shown = case(ui));
        pointer = shown.iter().find(|s| s.hover).map(|s| s.rect.center());
    }
    let before = before.take().pop().ok_or("a pass before the plugin")?;
    let after = after.take().pop().ok_or("a pass after the plugin")?;
    Ok((
        ctx,
        Ran {
            shown,
            before,
            after,
        },
    ))
}

/// Every rectangle in `shapes`, nested ones included, that egui strokes inside its box with a
/// line that draws something, unblurred: a `Frame`'s (`Frame::paint`), with its shape's clip.
fn frames_in(shapes: &[ClippedShape]) -> Vec<(egui::Rect, RectShape)> {
    fn walk(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(egui::Rect, RectShape)>) {
        match shape {
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    walk(shape, clip, out);
                }
            }
            egui::Shape::Rect(rect)
                if rect.stroke_kind == egui::StrokeKind::Inside
                    && !rect.stroke.is_empty()
                    && rect.blur_width == 0.0 =>
            {
                out.push((clip, rect.clone()));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in shapes {
        walk(&clipped.shape, clipped.clip_rect, &mut out);
    }
    out
}

/// Whether `shapes`, nested ones included, hold `wanted`.
fn holds(shapes: &[ClippedShape], wanted: &egui::Shape) -> bool {
    fn walk(shape: &egui::Shape, wanted: &egui::Shape) -> bool {
        shape == wanted
            || matches!(shape, egui::Shape::Vec(shapes) if shapes.iter().any(|s| walk(s, wanted)))
    }
    shapes.iter().any(|clipped| walk(&clipped.shape, wanted))
}

/// How far two rectangles lie apart: the sum of their corners' distances along each axis.
fn apart(a: egui::Rect, b: egui::Rect) -> f32 {
    (a.min.x - b.min.x).abs()
        + (a.min.y - b.min.y).abs()
        + (a.max.x - b.max.x).abs()
        + (a.max.y - b.max.y).abs()
}

/// The frame egui drew for `shown`: of every frame in `before`, the one nearest its response's
/// rectangle.
fn frame_of(before: &[(egui::Rect, RectShape)], shown: &Shown) -> Option<(egui::Rect, RectShape)> {
    before
        .iter()
        .min_by(|a, b| apart(a.1.rect, shown.rect).total_cmp(&apart(b.1.rect, shown.rect)))
        .cloned()
}

/// Audit 152, test 3 (with audit 152b's cases): at 0.75 and 0.5 under kde-breeze, a `Button`, a
/// `TextEdit` unfocused, focused and hovered, egui's own group frame, a closed `ComboBox`, an
/// open one with its list and a hovered row, a menu's panel, a group box's and a card's frame and
/// a tool tip: after the install plugin each frame's thin line is the line on its part's stated
/// path (its `stroke_inset`, else half the pen, and its stated corners; egui's own where it states
/// no corners), at the frame's width and colour as egui drew them; and where that line differs
/// from egui's, egui's is gone. This catches a colour the atlas writes otherwise than the table
/// reads and a frame no entry and no carrier names (break check: an empty table, or
/// `draw_carried` returning nothing, fails it).
#[test]
fn below_one_kde_breezes_frames_lie_on_their_parts_stated_paths() -> TestResult {
    let runs = CASES
        .iter()
        .flat_map(|&(name, case)| SCALES.map(|scale| (name, case, scale)));
    for (case_name, case, scale) in runs {
        let name = format!("{case_name} at {scale}");
        let (ctx, ran) = run(Preset::KdeBreeze, case, scale)?;
        assert!(
            (ctx.pixels_per_point() - scale).abs() < f32::EPSILON,
            "{name}: drawn at {scale}"
        );
        let atlas = crate::ThemeAtlas::from_ctx(&ctx).ok_or("the installed atlas")?;
        let r = atlas.resolved(&ctx).ok_or("the resolved theme")?;
        let window = ctx.viewport_rect();
        let drawn = frames_in(&ran.before);
        assert!(!ran.shown.is_empty(), "{name}: the case shows its frames");
        for shown in &ran.shown {
            let at = format!("{name}: {}", shown.name);
            let (clip, frame) = frame_of(&drawn, shown).ok_or(format!("{at}: a frame"))?;
            let width = frame.stroke.width;
            let part = (shown.part)(r);
            let path = match FramePath::of(&part, width) {
                Some(path) => path,
                None => FramePath::egui(width, frame.corner_radius),
            };
            let on = (scale, window, clip);
            let stated = line_on(frame.rect, path, frame.stroke, on)
                .ok_or(format!("{at}: a thin line on {path:?}"))?;
            assert!(
                holds(&ran.after, &stated),
                "{at}: the line on {path:?} for {frame:?}"
            );
            let own = FramePath::egui(width, frame.corner_radius);
            if let Some(egui_line) = line_on(frame.rect, own, frame.stroke, on)
                && egui_line != stated
            {
                assert!(!holds(&ran.after, &egui_line), "{at}: egui's line is gone");
            }
        }
    }
    Ok(())
}

/// Audit 152, test 4: the same cases at 0.75 and 0.5 under adwaita, which states no raster rule:
/// every frame egui drew is in the output after the install plugin as egui drew it, its line not
/// hidden and not moved (no `thin_strokes`, no table).
#[test]
fn without_qts_raster_rule_the_plugin_leaves_the_frames_as_egui_drew_them() -> TestResult {
    let mut checked = 0_u32;
    for (name, case) in CASES {
        for scale in SCALES {
            let (_, ran) = run(Preset::Adwaita, case, scale)?;
            for (_, frame) in frames_in(&ran.before) {
                assert!(
                    holds(&ran.after, &egui::Shape::Rect(frame.clone())),
                    "{name} at {scale}: {frame:?} as egui drew it"
                );
                checked += 1;
            }
        }
    }
    println!("adwaita: {checked} frames as egui drew them");
    Ok(())
}
