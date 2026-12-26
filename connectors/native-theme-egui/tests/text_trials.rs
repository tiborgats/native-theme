//! The trial O6 of 0.8.3 (spec, the egui part, E20): where egui rounds a text's rows and a
//! widget's edges, how it draws a ring one pixel wide, and where a centred text's baseline falls.
//! Each trial prints what it found (`--nocapture` shows it) and asserts the limit an exception
//! names, so an egui that lifts it fails here.

#![allow(clippy::print_stdout)]

use std::sync::Arc;

use native_theme_egui::egui::{
    self, Align, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, FontTweak, Pos2,
    Rect, Shape, Stroke, TextFormat, Vec2,
    epaint::text::{HintingTarget, SmoothHinting},
    epaint::{CircleShape, ClippedShape, Mesh, RectShape, TessellationOptions, Tessellator},
    text::{Galley, LayoutJob},
};
use skrifa::MetadataProvider as _;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// A context of one face at `ppp` pixels per point, its fonts in place.
fn context(face: &'static [u8], tweak: FontTweak, ppp: f32) -> Context {
    let ctx = Context::default();
    let mut data = FontData::from_static(face);
    data.tweak = tweak;
    let mut fonts = FontDefinitions::empty();
    fonts.font_data.insert("face".into(), Arc::new(data));
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.insert(family, vec!["face".into()]);
    }
    ctx.set_fonts(fonts);
    ctx.set_zoom_factor(ppp);
    for _ in 0..2 {
        let _ = run(&ctx, |_| {});
    }
    ctx
}

/// The shapes of one pass of `ctx`.
fn run(ctx: &Context, ui: impl FnMut(&mut egui::Ui)) -> Vec<ClippedShape> {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, ui);
    out.textures_delta.clear();
    out.shapes
}

/// `shape` as triangles at `ppp` pixels per point.
fn mesh(ctx: &Context, shape: Shape, options: TessellationOptions, ppp: f32) -> Mesh {
    let size = ctx.fonts(|fonts| fonts.font_image_resolution());
    let mut out = Mesh::default();
    Tessellator::new(ppp, options, size, Vec::new()).tessellate_shape(shape, &mut out);
    out
}

/// `text` at `size` in lines `line` high.
fn job(text: &str, size: f32, line: f32, valign: Align) -> LayoutJob {
    LayoutJob::single_section(
        text.to_owned(),
        TextFormat {
            font_id: FontId::proportional(size),
            line_height: Some(line),
            valign,
            ..Default::default()
        },
    )
}

fn is_whole(value: f32) -> bool {
    (value - value.round()).abs() < 1e-3
}

// ---- whole-pixel rows: exceptions 267, 615 and 723 -----------------------------------------------

/// A line height with a fraction of a pixel at every scale of the trial.
const LINE: f32 = 17.68;
const SCALES: [f32; 3] = [1.0, 1.25, 2.0];

#[test]
fn o6_text_rows_are_rounded_to_pixels() {
    for ppp in SCALES {
        let ctx = context(
            epaint_default_fonts::UBUNTU_LIGHT,
            FontTweak::default(),
            ppp,
        );
        let galley =
            ctx.fonts_mut(|fonts| fonts.layout_job(job("H\nH\nH", 13.0, LINE, Align::BOTTOM)));
        let rows: Vec<(f32, f32)> = galley
            .rows
            .iter()
            .map(|row| (row.pos.y * ppp, row.size.y * ppp))
            .collect();
        println!(
            "267, 615, 723: lines of {LINE} ({} px) at scale {ppp}: rows at and high, in px: {rows:?}",
            LINE * ppp
        );
        assert_eq!(rows.len(), 3);
        for (at, high) in rows {
            assert!(is_whole(at), "a row at {at} px at scale {ppp}");
            // the row's own size is told on egui's grid of 1/32 point
            assert!(
                (high - (LINE * ppp).round()).abs() <= ppp / 64.0 + 1e-3,
                "a row {high} px high at scale {ppp}"
            );
        }
    }
}

/// The tops of the glyphs of `galley` painted at `at`, in pixels.
fn glyph_tops(
    ctx: &Context,
    galley: &Arc<Galley>,
    at: Pos2,
    round_text_to_pixels: bool,
    ppp: f32,
) -> Vec<f32> {
    let options = TessellationOptions {
        round_text_to_pixels,
        ..Default::default()
    };
    let shape = Shape::galley(at, Arc::clone(galley), Color32::WHITE);
    mesh(ctx, shape, options, ppp)
        .vertices
        .as_chunks::<4>()
        .0
        .iter()
        .map(|glyph| glyph.iter().fold(f32::INFINITY, |top, v| top.min(v.pos.y)) * ppp)
        .collect()
}

#[test]
fn o6_round_text_to_pixels_moves_only_the_galley() {
    let at = Pos2::new(10.0, 10.3);
    for ppp in SCALES {
        let ctx = context(
            epaint_default_fonts::UBUNTU_LIGHT,
            FontTweak::default(),
            ppp,
        );
        let galley =
            ctx.fonts_mut(|fonts| fonts.layout_job(job("H\nH\nH", 13.0, LINE, Align::BOTTOM)));
        let rounded = glyph_tops(&ctx, &galley, at, true, ppp);
        let free = glyph_tops(&ctx, &galley, at, false, ppp);
        println!(
            "267, 615, 723: a galley at y {} px at scale {ppp}: glyph tops {rounded:?} px rounded, \
             {free:?} px not",
            at.y * ppp
        );
        assert_eq!(rounded.len(), 3);
        assert_eq!(free.len(), 3);
        let moved = (at.y * ppp).round() - at.y * ppp;
        for (rounded, free) in rounded.iter().zip(&free) {
            assert!((rounded - free - moved).abs() < 1e-2);
        }
        for pair in free.windows(2) {
            let [a, b] = pair else { continue };
            assert!(is_whole(b - a), "rows {} px apart, not rounded", b - a);
        }
    }
}

// ---- column edges: exception 548 (as 537) --------------------------------------------------------

/// The left and right edges of `rect` as drawn, in pixels.
fn drawn_edges(ctx: &Context, rect: Rect, round_rects_to_pixels: bool, ppp: f32) -> (f32, f32) {
    let options = TessellationOptions {
        feathering: false,
        round_rects_to_pixels,
        ..Default::default()
    };
    let shape = RectShape::filled(rect, 0.0, Color32::WHITE);
    let drawn = mesh(ctx, shape.into(), options, ppp);
    drawn
        .vertices
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(left, right), v| {
            (left.min(v.pos.x * ppp), right.max(v.pos.x * ppp))
        })
}

#[test]
fn o6_where_column_edges_round() {
    const WIDTH: f32 = 50.3;
    let ctx = context(
        epaint_default_fonts::UBUNTU_LIGHT,
        FontTweak::default(),
        1.0,
    );
    let mut widths = Vec::new();
    for tenth in 0_u8..10 {
        let start = 10.0 + f32::from(tenth) / 10.0;
        let mut columns = Vec::new();
        let _ = run(&ctx, |ui| {
            columns.clear();
            let room = Rect::from_min_size(Pos2::new(start, 10.0), Vec2::new(300.0, 40.0));
            let builder = egui::UiBuilder::new()
                .max_rect(room)
                .layout(egui::Layout::left_to_right(Align::Min));
            ui.scope_builder(builder, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                for _ in 0..2 {
                    let button = egui::Button::new("").min_size(Vec2::new(WIDTH, 20.0));
                    columns.push(ui.add(button).rect);
                }
            });
        });
        for (n, rect) in columns.iter().enumerate() {
            let (left, right) = drawn_edges(&ctx, *rect, true, 1.0);
            let free = drawn_edges(&ctx, *rect, false, 1.0);
            println!(
                "548: from x {start}, widget {n} of {WIDTH}: placed {} to {}, drawn {left} to \
                 {right} ({} px), {free:?} with round_rects_to_pixels off",
                rect.left(),
                rect.right(),
                right - left
            );
            for edge in [rect.left(), rect.right()] {
                assert!(is_whole(edge * 32.0), "placed on {edge}");
            }
            assert!(is_whole(left) && is_whole(right), "{left} to {right}");
            assert!((free.0 - rect.left()).abs() < 1e-3 && (free.1 - rect.right()).abs() < 1e-3);
            widths.push((right - left).round() as i32);
        }
    }
    widths.sort_unstable();
    widths.dedup();
    assert_eq!(widths, [50, 51], "one width, drawn at two");
}

// ---- a ring of one pixel: exception 698 ----------------------------------------------------------

const SIDE: usize = 20;
const CENTRE: f64 = 10.0;

/// What the triangles of `mesh` cover of each pixel, read at its centre as egui's renderers do.
fn covered(mesh: &Mesh) -> Vec<f64> {
    let mut out = vec![0.0; SIDE * SIDE];
    for tri in mesh.indices.as_chunks::<3>().0 {
        let corner = |k: usize| {
            let v = mesh.vertices.get(*tri.get(k)? as usize)?;
            let (x, y) = (f64::from(v.pos.x), f64::from(v.pos.y));
            Some((x, y, f64::from(v.color.a())))
        };
        let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else {
            continue;
        };
        let area = (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1);
        if area.abs() < 1e-12 {
            continue;
        }
        for (n, slot) in out.iter_mut().enumerate() {
            let (x, y) = ((n % SIDE) as f64 + 0.5, (n / SIDE) as f64 + 0.5);
            let wa = ((b.0 - x) * (c.1 - y) - (c.0 - x) * (b.1 - y)) / area;
            let wb = ((c.0 - x) * (a.1 - y) - (a.0 - x) * (c.1 - y)) / area;
            let wc = 1.0 - wa - wb;
            if wa >= 0.0 && wb >= 0.0 && wc >= 0.0 {
                let value: f64 = wa * a.2 + wb * b.2 + wc * c.2;
                *slot = value.round().max(*slot);
            }
        }
    }
    out
}

/// The area of the ring from 8 to 9 in each pixel, of 255, from 64 by 64 points.
fn exact() -> Vec<f64> {
    (0..SIDE * SIDE)
        .map(|n| {
            let inside = (0..64 * 64)
                .filter(|k| {
                    let x = (n % SIDE) as f64 + (f64::from(k % 64) + 0.5) / 64.0 - CENTRE;
                    let y = (n / SIDE) as f64 + (f64::from(k / 64) + 0.5) / 64.0 - CENTRE;
                    (8.0..9.0).contains(&x.hypot(y))
                })
                .count();
            255.0 * inside as f64 / 4096.0
        })
        .collect()
}

#[test]
fn o6_a_one_pixel_ring_s_coverage_per_feathering() {
    let ctx = context(
        epaint_default_fonts::UBUNTU_LIGHT,
        FontTweak::default(),
        1.0,
    );
    let exact = exact();
    for feathering in [
        None,
        Some(0.25),
        Some(0.5),
        Some(0.75),
        Some(1.0),
        Some(1.5),
    ] {
        let mut options = TessellationOptions {
            feathering: feathering.is_some(),
            ..Default::default()
        };
        if let Some(size) = feathering {
            options.feathering_size_in_pixels = size;
        }
        // a circle's line lies outside its radius
        let ring =
            CircleShape::stroke(Pos2::new(10.0, 10.0), 8.0, Stroke::new(1.0, Color32::WHITE));
        let drawn = covered(&mesh(&ctx, ring.into(), options, 1.0));
        let apart: Vec<f64> = drawn
            .iter()
            .zip(&exact)
            .map(|(drawn, exact)| (drawn - exact).abs())
            .collect();
        let most = apart.iter().copied().fold(0.0, f64::max);
        let off = apart.iter().filter(|apart| **apart > 1.0).count();
        println!(
            "698: a ring 1 px wide from 8 to 9, feathering {feathering:?}: up to {most:.1} of 255 \
             from the covered area, {off} of {} pixels more than 1 away",
            SIDE * SIDE
        );
        assert!(most > 1.0, "feathering {feathering:?} draws the area");
    }
}

// ---- the hinting targets: E15 ---------------------------------------------------------------------

/// The font's image after `WORD` at `size` in `face` fitted to `target`, and the word's width.
fn hinted(face: &'static [u8], target: HintingTarget, size: f32) -> (egui::ColorImage, f32) {
    let tweak = FontTweak {
        hinting_target: target,
        ..Default::default()
    };
    let ctx = context(face, tweak, 1.0);
    let galley =
        ctx.fonts_mut(|fonts| fonts.layout_job(job(WORD, size, 2.0 * size, Align::BOTTOM)));
    (ctx.fonts(|fonts| fonts.image()), galley.rect.width())
}

/// `WORD`'s width at `size` where each letter stands as far from the next as its outline fitted
/// by skrifa says, a whole pixel. `None` where a letter has no outline.
fn fitted_width(face: &[u8], target: HintingTarget, size: f32) -> Option<f32> {
    use skrifa::outline::{DrawSettings, HintingInstance, pen::NullPen};
    let font = skrifa::FontRef::new(face).ok()?;
    let (outlines, size) = (font.outline_glyphs(), skrifa::instance::Size::new(size));
    let location = skrifa::instance::LocationRef::default();
    let target = skrifa::outline::Target::from(target);
    let fitting = HintingInstance::new(&outlines, size, location, target).ok()?;
    WORD.chars()
        .map(|c| {
            let outline = outlines.get(font.charmap().map(c)?)?;
            let drawn = outline.draw(DrawSettings::hinted(&fitting, false), &mut NullPen);
            drawn.ok()?.advance_width
        })
        .sum()
}

const WORD: &str = "Hamburgefonstiv";

#[test]
fn e15_what_the_hinting_targets_draw() {
    let smooth = |light, symmetric_rendering, preserve_linear_metrics| {
        HintingTarget::Smooth(SmoothHinting {
            light,
            symmetric_rendering,
            preserve_linear_metrics,
        })
    };
    let mut targets = vec![("mono".to_owned(), HintingTarget::Mono)];
    for light in [true, false] {
        for symmetric in [true, false] {
            for linear in [true, false] {
                let name = format!("light {light}, symmetric {symmetric}, linear {linear}");
                targets.push((name, smooth(light, symmetric, linear)));
            }
        }
    }
    for (name, face) in FACES {
        for pt in [9.0, 10.0, 13.5] {
            let size = pt * 96.0 / 72.0;
            let (own, width) = hinted(face, HintingTarget::default(), size);
            for (what, target) in &targets {
                let (image, as_wide) = hinted(face, *target, size);
                let off = own
                    .pixels()
                    .iter()
                    .zip(image.pixels())
                    .filter(|(a, b)| a != b)
                    .count();
                // skrifa's light mode, which `Slight` would ask for, and the linear metrics
                // change nothing in a face of either kind, fitted by its own program or not.
                if what.contains("symmetric true") {
                    assert_eq!(off, 0, "{name} {pt} pt, {what}");
                }
                assert_eq!(as_wide, width, "letters stand by unfitted advances");
                println!(
                    "E15: {name} {pt} pt, {what}: {off} of the image's pixels are others than \
                     egui's own; {as_wide} wide (egui {width}), fitted {:?}",
                    fitted_width(face, *target, size)
                );
            }
        }
    }
}

// ---- a centred text's baseline: K188 --------------------------------------------------------------

/// A face's ascent and descent at `size`, each cut to 1/64 px as Qt does (kde-more.md K173).
fn ascent_descent(face: &[u8], size: f32) -> Result<(f64, f64), Box<dyn std::error::Error>> {
    let metrics = skrifa::FontRef::new(face)?.metrics(
        skrifa::instance::Size::unscaled(),
        skrifa::instance::LocationRef::default(),
    );
    let cut = |units: f32| {
        let px = f64::from(units) * f64::from(size) / f64::from(metrics.units_per_em);
        (px * 64.0).trunc() / 64.0
    };
    Ok((cut(metrics.ascent), cut(-metrics.descent)))
}

/// Where the text "H" of `shapes` stands, in pixels: its baseline as egui lays it, and the end of
/// its ink in the font's image.
fn baseline(ctx: &Context, shapes: &[ClippedShape], ppp: f32) -> Option<(f32, f32)> {
    let text = shapes.iter().find_map(|clipped| match &clipped.shape {
        Shape::Text(text) if text.galley.text() == "H" => Some(text),
        _ => None,
    })?;
    let row = text.galley.rows.first()?;
    let glyph = row.glyphs.first()?;
    let top = (text.pos.y * ppp).round();
    let line = top + (row.pos.y + glyph.pos.y) * ppp;
    let image = ctx.fonts(|fonts| fonts.image());
    let uv = glyph.uv_rect;
    let columns = usize::from(uv.min[0])..usize::from(uv.max[0]);
    let last = (usize::from(uv.min[1])..usize::from(uv.max[1])).rfind(|y| {
        columns.clone().any(|x| {
            let pixel = image.pixels().get(y * image.width() + x);
            pixel.is_some_and(|pixel| pixel.a() >= 128)
        })
    })?;
    let rows = u16::try_from(last).ok()? + 1 - uv.min[1];
    Some((line, line + uv.offset.y * ppp + f32::from(rows)))
}

/// The baseline of "H" at `size` in lines `line` high, in a box `height` high from the top: in
/// egui's `Button`, in a `Label` of a row, and in a galley painted at the box's centre.
fn placed(
    ctx: &Context,
    (size, line, height): (f32, f32, f32),
    valign: Align,
    ppp: f32,
) -> Result<[(f32, f32); 3], Box<dyn std::error::Error>> {
    let text = || job("H", size, line, valign);
    let room = Rect::from_min_size(Pos2::ZERO, Vec2::new(200.0, height));
    let row = || {
        egui::UiBuilder::new()
            .max_rect(room)
            .layout(egui::Layout::left_to_right(Align::Center))
    };
    let button = run(ctx, |ui| {
        ui.scope_builder(row(), |ui| {
            ui.spacing_mut().button_padding.y = 0.0;
            ui.add(egui::Button::new(text()).min_size(Vec2::new(80.0, height)))
        });
    });
    let label = run(ctx, |ui| {
        ui.scope_builder(row(), |ui| ui.label(text()));
    });
    let painted = run(ctx, |ui| {
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(text()));
        let at = egui::Align2::CENTER_CENTER.align_size_within_rect(galley.size(), room);
        ui.painter().galley(at.min, galley, Color32::WHITE);
    });
    let found = |shapes: &[ClippedShape]| baseline(ctx, shapes, ppp).ok_or("no H");
    Ok([found(&button)?, found(&label)?, found(&painted)?])
}

const FACES: [(&str, &[u8]); 2] = [
    ("Hack", epaint_default_fonts::HACK_REGULAR),
    ("Ubuntu Light", epaint_default_fonts::UBUNTU_LIGHT),
];

/// 7, 9, 10 and 13.5 pt at 96 dots per inch, in whole pixels as KDE lays them.
const SIZES: [(f32, f32); 4] = [(7.0, 9.0), (9.0, 12.0), (10.0, 13.0), (13.5, 18.0)];
const HEIGHTS: [f32; 3] = [30.0, 32.0, 34.0];

#[test]
fn o6_where_a_centred_text_s_baseline_falls() -> TestResult {
    let mut apart = 0;
    let mut asked = 0;
    for ppp in [1.0, 1.25, 1.5, 2.0] {
        for (name, face) in FACES {
            let ctx = context(face, FontTweak::default(), ppp);
            for (pt, size) in SIZES {
                let (ascent, descent) = ascent_descent(face, size)?;
                let line = (ascent + descent).ceil() as f32;
                for height in HEIGHTS {
                    let centre = f64::from(height) / 2.0 + (ascent - descent) / 2.0;
                    let rule = (centre * f64::from(ppp) + 0.5).floor() as f32;
                    let [button, label, painted] =
                        placed(&ctx, (size, line, height), Align::BOTTOM, ppp)?;
                    println!(
                        "K188: {name} {pt} pt, line {line}, in {height} at scale {ppp}: rule \
                         {rule}; Button {}, Label {}, painted {} px",
                        button.0, label.0, painted.0
                    );
                    for (line, ink) in [button, label, painted] {
                        assert!((line - ink).abs() < 0.51, "ink to {ink}, baseline {line}");
                    }
                    if ppp == 1.0 {
                        for (line, _) in [button, label, painted] {
                            asked += 1;
                            apart += i32::from((line - rule).abs() > 0.01);
                            assert!((line - rule).abs() < 1.01, "{line}, the rule {rule}");
                        }
                    }
                }
            }
        }
    }
    println!("K188: {apart} of {asked} baselines a pixel from the rule at scale 1");
    assert!(apart > 0, "egui's baselines follow the rule");
    Ok(())
}

/// What moves a row inside its line box: not `TextFormat::valign`; `FontTweak::y_offset` does, for
/// every text of the face at every size and in every box.
#[test]
fn o6_what_moves_a_centred_text_s_baseline() -> TestResult {
    let (size, height) = (13.0, 32.0);
    let face = epaint_default_fonts::HACK_REGULAR;
    let (ascent, descent) = ascent_descent(face, size)?;
    let case = (size, (ascent + descent).ceil() as f32, height);
    let ctx = context(face, FontTweak::default(), 1.0);
    let rest = placed(&ctx, case, Align::BOTTOM, 1.0)?;
    for valign in [Align::TOP, Align::Center] {
        assert_eq!(placed(&ctx, case, valign, 1.0)?, rest, "{valign:?}");
    }
    let tweak = FontTweak {
        y_offset: 1.0,
        ..Default::default()
    };
    let moved = placed(&context(face, tweak, 1.0), case, Align::BOTTOM, 1.0)?;
    println!("K188: Hack 10 pt in 32, baseline and ink: {rest:?}; with y_offset 1: {moved:?}");
    for ((_, ink), (_, down)) in rest.iter().zip(&moved) {
        assert!((down - ink - 1.0).abs() < 0.01, "{ink} to {down}");
    }
    Ok(())
}

/// The glyph a rasterizer of the trial O5 draws for `cluster`: 6 by 8 device pixels, two posts
/// and a bar, each pixel `ink` where it is inked and clear elsewhere.
fn o5_glyph(ink: Color32) -> egui::epaint::text::RasterizedGlyph {
    use egui::epaint::text::{GlyphBitmap, RasterizedGlyph};
    let pixels = (0..48)
        .map(|i| {
            let (x, y) = (i % 6, i / 6);
            if x == 0 || x == 5 || y == 4 {
                ink
            } else {
                Color32::TRANSPARENT
            }
        })
        .collect();
    RasterizedGlyph {
        bitmap: GlyphBitmap {
            image: egui::ColorImage::new([6, 8], pixels),
            offset_px: Vec2::new(0.0, -8.0),
            is_color: false,
        },
        advance_px: 7.0,
    }
}

/// The trial O5 of 0.8.3 (spec, the egui part): are text without antialiasing and LCD text
/// within egui's reach? A `GlyphRasterizer` of the highest priority stands in for the face:
/// "H" drawn with a coverage of 0 or 255 alone, "I" with a coverage of its own per channel.
/// Hard edges: the glyph's quad lies on whole device pixels, one atlas texel a device pixel, and
/// the atlas keeps 0 and 255 under egui's coverage transfer, so each pixel is inked wholly or
/// not at all; antialiasing off is reachable for an application that rasterizes the face's
/// outlines itself, unsmoothed. Per channel: the atlas makes a coverage glyph white with one
/// alpha (`FontColorTransferFunction`), its channels' coverages dropped, and egui's painters
/// blend a pixel with one alpha (`egui_glow-0.38.0/src/painter.rs`, `blend_func_separate(ONE,
/// ONE_MINUS_SRC_ALPHA, ..)`), so LCD text's blend of a coverage per channel is out of reach.
#[test]
fn o5_unsmoothed_glyphs_are_reachable_and_lcd_coverage_is_not() -> TestResult {
    use egui::epaint::text::{FontPriority, GlyphRasterizer, GlyphRasterizerRequest};
    let lcd = Color32::from_rgba_premultiplied(255, 128, 64, 255);
    for ppp in SCALES {
        let ctx = context(
            epaint_default_fonts::UBUNTU_LIGHT,
            FontTweak::default(),
            ppp,
        );
        let rasterizer = move |request: &GlyphRasterizerRequest<'_>| match request.cluster {
            "H" => Some(o5_glyph(Color32::WHITE)),
            "I" => Some(o5_glyph(lcd)),
            _ => None,
        };
        ctx.add_glyph_rasterizer(
            GlyphRasterizer::new("text_trials::o5", rasterizer)
                .with_priority(FontPriority::Highest),
        );
        for _ in 0..2 {
            let _ = run(&ctx, |_| {});
        }
        for (text, channels) in [("H", false), ("I", true)] {
            let galley =
                ctx.fonts_mut(|fonts| fonts.layout_job(job(text, 13.0, LINE, Align::BOTTOM)));
            let at = Pos2::new(10.0, 10.0);
            let shape = Shape::galley(at, Arc::clone(&galley), Color32::BLACK);
            let quad = mesh(&ctx, shape, TessellationOptions::default(), ppp);
            let atlas = ctx.fonts(|fonts| fonts.image());
            let [width, height] = atlas.resolution();
            let [first, .., last] = quad.vertices.as_slice() else {
                return Err(format!("{text} at {ppp}: no quad").into());
            };
            let corners = [first.pos, last.pos].map(|p| (p.x * ppp, p.y * ppp));
            let texels = [first.uv, last.uv].map(|uv| (uv.x * width as f32, uv.y * height as f32));
            println!(
                "O5: {text:?} at {ppp}: the quad from {:?} to {:?} device px, texels {:?} to {:?}",
                corners[0], corners[1], texels[0], texels[1]
            );
            for (x, y) in corners.iter().chain(&texels) {
                assert!(
                    is_whole(*x) && is_whole(*y),
                    "{text} at {ppp}: {corners:?} {texels:?}"
                );
            }
            // whole within `is_whole`'s tolerance, so counted rounded
            let span = |a: f32, b: f32| (b.round() - a.round()).abs();
            assert_eq!(
                (
                    span(corners[0].0, corners[1].0),
                    span(corners[0].1, corners[1].1)
                ),
                (
                    span(texels[0].0, texels[1].0),
                    span(texels[0].1, texels[1].1)
                ),
                "{text} at {ppp}: one texel a device pixel"
            );
            let (x0, y0) = (texels[0].0.min(texels[1].0), texels[0].1.min(texels[1].1));
            let mut inked = Vec::new();
            for y in 0..8 {
                for x in 0..6 {
                    let at = (x0 as usize + x) + (y0 as usize + y) * width;
                    let texel = atlas.pixels().get(at).copied().ok_or("off the atlas")?;
                    inked.push(texel);
                }
            }
            for texel in &inked {
                let [r, g, b, a] = texel.to_array();
                assert!(a == 0 || a == 255, "{text} at {ppp}: alpha {a}");
                if channels {
                    assert!(
                        r == g && g == b,
                        "{text} at {ppp}: {texel:?} keeps its channels"
                    );
                }
            }
            assert!(
                inked.iter().any(|t| t.a() == 255),
                "{text} at {ppp}: nothing inked"
            );
        }
    }
    Ok(())
}
