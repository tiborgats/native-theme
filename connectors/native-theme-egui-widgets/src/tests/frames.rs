//! Audit 152b (`reviews/design-audit-152b.md`, section 5): below scale 1 under kde-breeze's
//! `layout.raster_rule` `QtRaster`, the install plugin names the frames of the crate's own
//! widgets by their line and, where the line is shared, by their fill, with no change in the
//! widgets: a hovered [`LineField`]'s frame and the current row of the crate's open
//! [`ComboBox`] share their line (`input.field(HOVER)` and `combo_box.item(HOVER)`, one width,
//! corners and colour), not their fill, and each lies on its own part's stated path.
//!
//! A recorder added before the install keeps each pass's shapes as egui drew them; the pass's
//! output is what the plugin left (egui runs the plugins' output hooks in the order they were
//! added, `egui/src/plugin.rs`).

use std::sync::{Arc, Mutex};

use egui::epaint::{ClippedShape, CornerRadiusF32, RectShape};
use native_theme_egui::native_theme::{MotionPreference, PartStyle, WidgetState};
use native_theme_egui::pixels::qt_box_line;

use crate::combo_box::{self, ComboBox};
use crate::line_field::LineField;

use super::*;

/// The scale the frames are drawn at, where every box of the two paths lays other pixels
/// (`reviews/design-audit-152b.md`, section 3).
const SCALE: f32 = 0.5;

/// The shapes of the last pass as egui drew them, before the install plugin's hook.
#[derive(Clone, Default)]
struct Before(Arc<Mutex<Vec<ClippedShape>>>);

impl egui::Plugin for Before {
    fn debug_name(&self) -> &'static str {
        "audit 152b's recorder before the install"
    }

    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        if let Ok(mut kept) = self.0.lock() {
            *kept = output.shapes.clone();
        }
    }
}

impl Before {
    fn shapes(&self) -> Vec<ClippedShape> {
        self.0.lock().map(|kept| kept.clone()).unwrap_or_default()
    }
}

/// A light context with kde-breeze installed for a user who asked for less motion, `before`
/// recording ahead of the install.
fn recorded(before: &Before) -> egui::Context {
    let ctx = egui::Context::default();
    ctx.add_plugin(before.clone());
    atlas_of(&NtTheme::preset(Preset::KdeBreeze), |c| {
        c.with_motion(MotionPreference::Reduced)
    })
    .install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    ctx
}

/// `input` at [`SCALE`], at `time`.
fn scaled(mut input: egui::RawInput, time: f64) -> egui::RawInput {
    input.time = Some(time);
    if let Some(root) = input.viewports.get_mut(&egui::ViewportId::ROOT) {
        root.native_pixels_per_point = Some(SCALE);
    }
    input
}

/// Every rectangle in `shapes`, nested ones included, stroked inside its box with a line that
/// draws something, unblurred (a `Frame`'s), with its shape's clip.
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

/// The frame egui drew nearest `rect`: the sum of the corners' distances along each axis.
fn frame_near(before: &[ClippedShape], rect: egui::Rect) -> Option<(egui::Rect, RectShape)> {
    let apart = |a: egui::Rect| {
        (a.min.x - rect.min.x).abs()
            + (a.min.y - rect.min.y).abs()
            + (a.max.x - rect.max.x).abs()
            + (a.max.y - rect.max.y).abs()
    };
    frames_in(before)
        .into_iter()
        .min_by(|a, b| apart(a.1.rect).total_cmp(&apart(b.1.rect)))
}

/// The thin line of `frame` on `part`'s stated path, its stated corners and stroke inset
/// (`native_theme_egui::corners_of`, `stroke_inset`), and on egui's own path, half the line inside
/// with egui's whole radius, each as [`qt_box_line`] lays it in `ctx` within `clip`.
fn lines_of(
    ctx: &egui::Context,
    (clip, frame): &(egui::Rect, RectShape),
    part: &PartStyle,
) -> Result<(egui::Shape, egui::Shape), String> {
    let painter = egui::Painter::new(ctx.clone(), egui::LayerId::background(), *clip);
    let [nw, ne, se, sw] = native_theme_egui::corners_of(part).ok_or("stated corners")?;
    let width = frame.stroke.width;
    let inset = part.stroke_inset.unwrap_or(0.5 * width);
    let stated = qt_box_line(
        &painter,
        (frame.rect, CornerRadiusF32 { nw, ne, sw, se }),
        inset,
        frame.stroke,
    )
    .ok_or("a thin line on the stated path")?;
    let own = qt_box_line(
        &painter,
        (frame.rect, CornerRadiusF32::from(frame.corner_radius)),
        0.5 * width,
        frame.stroke,
    )
    .ok_or("a thin line on egui's path")?;
    Ok((stated, own))
}

/// Audit 152b's widgets test: at 0.5 under kde-breeze, a hovered [`LineField`] and the current
/// row of the crate's open [`ComboBox`] (its chosen row, K132): the two frames share their line
/// and differ in their fill, and after the install plugin each frame's thin line is the one
/// [`qt_box_line`] lays on its part's stated path, `input.field(HOVER)` and
/// `combo_box.item(HOVER)`; egui's own line on its half-pen path, which lays other pixels, is
/// gone. Break check: a lookup that names no shared line leaves both on egui's path.
#[test]
fn below_one_the_crates_frames_of_one_line_lie_on_their_own_parts_paths() -> TestResult {
    // the hovered line field
    let before = Before::default();
    let ctx = recorded(&before);
    let mut text = "text".to_owned();
    let mut field = egui::Rect::NOTHING;
    let mut time = 0.0;
    let mut draw = |input: egui::RawInput, field: &mut egui::Rect| {
        time += 1.0;
        pass(&ctx, scaled(input, time), |ui| {
            *field = ui.add(LineField::new(&mut text).id_salt("field")).rect;
        })
    };
    let _ = draw(idle(), &mut field);
    let mut out = draw(idle(), &mut field);
    for _ in 0..4 {
        let mut input = idle();
        input.events.push(egui::Event::PointerMoved(field.center()));
        out = draw(input, &mut field);
    }
    let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("the installed atlas")?;
    let r = atlas.resolved(&ctx).ok_or("the resolved theme")?;
    assert!((ctx.pixels_per_point() - SCALE).abs() < f32::EPSILON);
    let field_frame = frame_near(&before.shapes(), field).ok_or("the field's frame")?;
    let field_part = r.input.field(WidgetState::HOVER);
    let (stated, own) = lines_of(&ctx, &field_frame, &field_part)?;
    assert_ne!(stated, own, "the field: the two paths lay other pixels");
    assert!(
        holds(&out.shapes, &stated),
        "the field: the line on its stated path for {field_frame:?}"
    );
    assert!(!holds(&out.shapes, &own), "the field: egui's line is gone");

    // the open list's current row
    let before_list = Before::default();
    let ctx = recorded(&before_list);
    let mut rows: Vec<egui::Rect> = Vec::new();
    let mut time = 0.0;
    let mut list = |input: egui::RawInput, rows: &mut Vec<egui::Rect>| {
        time += 1.0;
        rows.clear();
        let mut combo = egui::Rect::NOTHING;
        let out = pass(&ctx, scaled(input, time), |ui| {
            combo = ComboBox::from_id_salt("list")
                .selected_text("Row 1")
                .show_ui(ui, |ui| {
                    for i in 0..3 {
                        rows.push(combo_box::row(ui, i == 1, format!("Row {i}")).rect);
                    }
                })
                .response
                .rect;
        });
        (out, combo)
    };
    let (_, combo) = list(idle(), &mut rows);
    let _ = list(pointer(combo.center(), true), &mut rows);
    let _ = list(pointer(combo.center(), false), &mut rows);
    let _ = list(idle(), &mut rows);
    let (out, _) = list(idle(), &mut rows);
    let row = rows.get(1).copied().ok_or("the list is open")?;
    let r = ThemeAtlas::from_ctx(&ctx)
        .and_then(|atlas| atlas.resolved(&ctx).cloned())
        .ok_or("the resolved theme")?;
    let row_frame = frame_near(&before_list.shapes(), row).ok_or("the row's frame")?;
    let row_part = r.combo_box.item(WidgetState::HOVER);
    let (stated, own) = lines_of(&ctx, &row_frame, &row_part)?;
    assert_ne!(stated, own, "the row: the two paths lay other pixels");
    assert!(
        holds(&out.shapes, &stated),
        "the row: the line on its stated path for {row_frame:?}"
    );
    assert!(!holds(&out.shapes, &own), "the row: egui's line is gone");

    // the premise: one line, two fills
    let line = |f: &RectShape| (f.stroke, f.corner_radius);
    assert_eq!(line(&field_frame.1), line(&row_frame.1), "one line");
    assert_ne!(field_frame.1.fill, row_frame.1.fill, "two fills");
    Ok(())
}
