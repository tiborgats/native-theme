//! Where the line and the fill of the parts this crate paints itself lie: the line inside the
//! part's box at every alignment, the fill, a shape of its own, ending under it where
//! `StrokeAlign` says (the 0.8.3 spec, "Where a part's fill ends under its line").

use super::motion::Scene;
use super::pixels::{Picture, apart};
use super::*;

use crate::indicator::Outline;
use crate::reads;

const FILL: egui::Color32 = egui::Color32::from_rgb(0xff, 0x00, 0xff);
const GROUND: egui::Color32 = egui::Color32::WHITE;

/// Each alignment, and the share of a line's width its fill ends in from the part's edge.
const ALIGNED: [(&str, f32); 3] = [("inside", 0.0), ("center", 0.5), ("outside", 1.0)];

fn line() -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(0x00, 0xff, 0x00, 0x80)
}

/// A rule of `widget` at rest: `part` filled, with a see-through line 2 px wide.
fn rule(widget: &str, part: &str, align: &str) -> String {
    format!(
        "[[widgets.{widget}.rules]]\nstates = []\n{part}.fill = \"#ff00ff\"\n\
         {part}.stroke = {{ width = 2.0, color = \"#00ff0080\", align = \"{align}\" }}\n"
    )
}

/// The pixels down from the middle of a part's upper edge: none above it, then the line over as
/// much of the fill as lies under it, then the fill.
#[test]
fn every_line_lies_inside_its_part_over_the_fill_its_align_says() -> TestResult {
    type Add = fn(&mut egui::Ui) -> egui::Response;
    let cases: [(&str, &str, &str, Add); 3] = [
        ("switch", "track", "track", |ui| {
            ui.add(Switch::new(&mut false))
        }),
        ("switch", "thumb", "thumb", |ui| {
            ui.add(Switch::new(&mut false))
        }),
        ("slider", "thumb", "thumb", |ui| {
            ui.add(Slider::new(&mut 50.0, 0.0..=100.0))
        }),
    ];
    for (widget, part, place, add) in cases {
        for (align, end) in ALIGNED {
            let at = format!("{widget}.{part}, {align}");
            let theme = patched_theme(Preset::KdeBreeze, &rule(widget, part, align));
            let mut scene = Scene::new(&theme, add);
            let (out, response) = scene.at(0.0, vec![]);
            let place = Parts::of(&response)
                .and_then(|parts| parts.get(place))
                .ok_or(format!("{at}: no place"))?;
            // the thumb's shadow lies round it
            let shapes = out
                .shapes
                .into_iter()
                .filter(|s| !matches!(s.shape, egui::Shape::Mesh(_)))
                .collect();
            let picture = Picture::of(&scene.ctx, shapes);
            let pixel = |down: f32| {
                let top = egui::pos2(place.center().x.floor() + 0.5, place.top().round());
                picture.at(GROUND, top + egui::vec2(0.0, down))
            };
            // the thumb lies on the track
            let under = if (widget, part) == ("switch", "thumb") {
                pixel(-0.5)
            } else {
                // but a trace of the tessellator's soft edge
                assert!(apart(pixel(-0.5), GROUND) <= 1, "{at}: above the box");
                GROUND
            };
            for (down, filled) in [(0.5, end < 0.5), (1.5, end < 1.0)] {
                let ground = if filled { FILL } else { under };
                let (got, want) = (pixel(down), ground.blend(line()));
                assert!(apart(got, want) <= 8, "{at}, {down}: {got:?}, not {want:?}");
            }
            assert!(apart(pixel(3.5), FILL) <= 1, "{at}: {:?}", pixel(3.5));
        }
    }
    Ok(())
}

/// A busy bar's bands end under the fill's line as a fill does, every band staying in its place:
/// the line's centre half its width in, as the patch states it over kde-breeze's 0.5.
#[test]
fn the_bands_of_a_busy_bar_end_under_their_line() -> TestResult {
    for (align, end) in ALIGNED {
        let patch = format!(
            "[[widgets.progress_bar.rules]]\nstates = []\n\
             fill.stroke = {{ width = 2.0, color = \"#00ff0080\", align = \"{align}\" }}\n\
             fill.stroke_inset = 1.0\n"
        );
        let theme = patched_theme(Preset::KdeBreeze, &patch);
        let stripes = light(&theme)
            .progress_bar
            .indeterminate_stripes
            .ok_or("kde-breeze's stripes")?;
        let ctx = installed_still(&theme);
        let (out, response) = response(&ctx, at(0.0), |ui| {
            ui.add(ProgressBar::busy().desired_width(200.0))
        });
        let drawn = rects(&out);
        let bands = drawn.iter().find(|s| s.brush.is_some()).ok_or("no bands")?;
        let inset = end + end;
        assert_eq!(bands.rect, response.rect.shrink(inset), "{align}");
        let uv = bands.brush.as_ref().ok_or("no brush")?.uv;
        let pair = stripes.width + stripes.width;
        assert!((uv.left() - inset / pair).abs() < 1e-4, "{align}: {uv:?}");
        let scale = uv.width() * pair / bands.rect.width();
        assert!((scale - 1.0).abs() < 1e-4, "{align}: the bands' width");
        let outline = drawn
            .iter()
            .rfind(|s| s.stroke.width > 0.0)
            .ok_or("no line")?;
        assert_eq!(outline.rect, response.rect, "{align}");
        assert_eq!(outline.stroke_kind, egui::StrokeKind::Inside, "{align}");
    }
    Ok(())
}

/// The colour `hex` writes.
fn colour(hex: &str) -> Result<egui::Color32, Box<dyn std::error::Error>> {
    Ok(egui::Color32::from_hex(hex).map_err(|e| format!("{hex}: {e:?}"))?)
}

/// The shapes of a pass over `ground` as pixels, the plugin's thin lines among them (meshes of
/// no texture), and its first `n` pixels in from the `edge` along `inwards`.
fn in_from(
    ctx: &egui::Context,
    out: egui::FullOutput,
    ground: egui::Color32,
    (edge, inwards): (egui::Pos2, egui::Vec2),
    n: u8,
) -> Vec<egui::Color32> {
    let shapes = out
        .shapes
        .into_iter()
        .filter(|s| match &s.shape {
            egui::Shape::Mesh(mesh) => mesh.texture_id == egui::TextureId::default(),
            _ => true,
        })
        .collect();
    let picture = Picture::of(ctx, shapes);
    let pixel = 1.0 / picture.pixels_per_point;
    (0..n)
        .map(|i| {
            let along = 0.5 * pixel * (egui::Vec2::splat(1.0) - inwards);
            picture.at(
                ground,
                edge + along + (f32::from(i) + 0.5) * pixel * inwards,
            )
        })
        .collect()
}

/// Each of `got` within a step of the pixel `want` writes, in order.
#[track_caller]
fn assert_pixels(name: &str, got: &[egui::Color32], want: &[&str]) -> TestResult {
    assert_eq!(got.len(), want.len(), "{name}");
    for (got, hex) in got.iter().zip(want) {
        assert!(
            apart(*got, colour(hex)?) <= 1,
            "{name}: {got:?}, not {hex} of {want:?}"
        );
    }
    Ok(())
}

/// What Breeze and Kirigami draw at the edge of kde-breeze's parts with a see-through line, from
/// the box inwards, as the one painter of this crate's parts draws them: a side bar's hovered row
/// (K167), a pressed tag (K216) and a table's hovered cell (K217, its scale row), the cell's
/// whole pen on its edge laid under its clip ([`crate::indicator::clip_box`]), the device pixel
/// outside the edge left as the ground.
#[test]
fn see_through_lines_show_the_measured_edge_pixels() -> TestResult {
    use native_theme_egui::native_theme::{ListKind, ListQuery, ListVariant, WidgetState as S};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let dark = theme.resolve(&ThemeContext::dark());
    let light = light(&theme);
    // on whole device pixels at every scale below
    let place = egui::Rect::from_min_size(egui::pos2(4.0, 4.0), egui::vec2(60.0, 24.0));
    let away = S::HOVER | S::UNFOCUSED_VIEW;
    let cell = ListQuery::new(S::HOVER).variant(ListKind {
        variant: ListVariant::Table,
        alternate: false,
    });
    let (base, black) = ("#ffffff", "#141618");
    let window = "#eff0f1";
    let cases = [
        ("row", light.sidebar.item(S::HOVER), base, 1.0, "#5ebbec"),
        ("row", dark.sidebar.item(S::HOVER), black, 1.0, "#3694c5"),
        ("row, view", light.sidebar.item(away), base, 1.0, "#cce5f7"),
        ("row, view", dark.sidebar.item(away), black, 1.0, "#1a3a4b"),
        (
            "tag",
            light.tag.container(S::PRESSED),
            window,
            1.0,
            "#72c2eb",
        ),
        (
            "tag",
            light.tag.container(S::PRESSED),
            window,
            2.0,
            "#72c2eb",
        ),
        ("cell", light.list.highlight(cell), base, 1.0, "#8fd0f2"),
        ("cell", light.list.highlight(cell), base, 2.0, "#58b9ec"),
        ("cell", light.list.highlight(cell), base, 0.75, "#9bd5f3"),
        ("cell", light.list.highlight(cell), base, 0.5, "#a9dbf5"),
    ];
    for (name, part, ground, scale, want) in cases {
        // the plugin lays a line thinner than a device pixel
        let ctx = installed(&theme);
        ctx.set_pixels_per_point(scale);
        let fill = reads::fill_of(&part, name)?.ok_or("a fill")?;
        let width = reads::stroke_width_of(&part).ok_or("a line's width")?;
        let line = reads::stroke_color_of(&part).ok_or("a line's colour")?;
        assert!(line.a() < u8::MAX, "{name}: an opaque line proves nothing");
        let corners = reads::radius_of(&part).map_or(egui::CornerRadius::ZERO, Into::into);
        let clip = crate::indicator::clip_box(&part, place, scale);
        assert_eq!(clip.is_some(), name == "cell", "{name}: a clip stated");
        let mut add = |ui: &mut egui::Ui| {
            let line = egui::Stroke::new(width, line);
            let end = crate::indicator::under_line(&part);
            let outline = Outline::stated_box(place, &part, corners);
            let painter = clip.map_or_else(|| ui.painter().clone(), |c| ui.painter_at(c));
            let inset = crate::indicator::line_inset(&part);
            outline.paint_at(&painter, Some(fill), line, (end, inset));
        };
        let _ = pass(&ctx, at(0.0), &mut add);
        let out = pass(&ctx, at(0.0), &mut add);
        let outside = in_from(
            &ctx,
            out.clone(),
            colour(ground)?,
            (
                place.center_top() - egui::vec2(0.0, 1.0 / scale),
                egui::Vec2::DOWN,
            ),
            1,
        );
        let pixels = if name == "tag" { scale as u8 } else { 1 };
        let top = (place.center_top(), egui::Vec2::DOWN);
        let drawn = in_from(&ctx, out, colour(ground)?, top, pixels);
        let want = vec![want; pixels.into()];
        assert_pixels(&format!("{name} at {scale} on {ground}"), &drawn, &want)?;
        if clip.is_some() {
            let name = format!("{name} at {scale}: outside the edge");
            assert_pixels(&name, &outside, &[ground])?;
        }
    }
    Ok(())
}

/// K172: a scroll bar's handle at rest in a view without the focus, its line over the bar and,
/// from the line's middle, over the fill: one pixel at scale 1, two at scale 2, from the box
/// inwards.
#[test]
fn a_scroll_bars_handle_shows_the_measured_edge_pixels() -> TestResult {
    use native_theme_egui::native_theme::WidgetState;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for (scheme, context, scale, want) in [
        (
            egui::Theme::Light,
            ThemeContext::light(),
            1.0,
            &["#b8baba"][..],
        ),
        (egui::Theme::Dark, ThemeContext::dark(), 1.0, &["#5b5d60"]),
        (
            egui::Theme::Light,
            ThemeContext::light(),
            2.0,
            &["#c6c8c9", "#a9acac"],
        ),
        (
            egui::Theme::Dark,
            ThemeContext::dark(),
            2.0,
            &["#4c4e50", "#6a6c6e"],
        ),
    ] {
        let r = theme.resolve(&context);
        let part = r.scrollbar.thumb(WidgetState::UNFOCUSED_VIEW);
        let line = reads::stroke_color_of(&part).ok_or("the handle's line")?;
        let ground = reads::window_background(&r).ok_or("the window's fill")?;
        let ctx = installed(&theme);
        ctx.set_theme(scheme);
        ctx.set_pixels_per_point(scale);
        let mut add = |ui: &mut egui::Ui| {
            let area = egui::ScrollArea::vertical().max_height(100.0);
            ui.native_scroll(area, false, |ui| ui.allocate_space(egui::vec2(60.0, 400.0)));
        };
        for time in [0.0, 1.0] {
            let _ = pass(&ctx, at(time), &mut add);
        }
        let out = pass(&ctx, at(2.0), &mut add);
        let handle = rects(&out)
            .into_iter()
            .find(|s| s.stroke.width > 0.0 && s.stroke.color == line)
            .ok_or("no handle")?
            .rect;
        let count = want.len() as u8;
        // its ends are round
        let side = (handle.left_center(), egui::Vec2::RIGHT);
        let drawn = in_from(&ctx, out, ground, side, count);
        assert_pixels(&format!("{scheme:?} at {scale}"), &drawn, want)?;
    }
    Ok(())
}

/// A line narrower than a physical pixel keeps its width and its colour, for the connector's
/// install plugin to lay as Qt's thin drawer does (`an_outline_s_thin_line_is_the_core_s_passes`),
/// the fill ending under the width stated.
#[test]
fn a_line_narrower_than_a_pixel_keeps_its_width() {
    let ctx = bare();
    let place = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(40.0, 20.0));
    let colour = egui::Color32::from_rgb(0, 0, 200);
    let out = pass(&ctx, at(0.0), |ui| {
        let hairline = egui::Stroke::new(0.5, colour);
        let outline = Outline::Box(place, egui::CornerRadius::ZERO);
        outline.paint(ui.painter(), Some(FILL), hairline, 1.0);
    });
    let drawn = rects(&out);
    let shapes: Vec<_> = drawn.iter().map(|s| (s.rect, s.fill, s.stroke)).collect();
    assert_eq!(
        shapes,
        [
            (place.shrink(0.5), FILL, egui::Stroke::NONE),
            (
                place,
                egui::Color32::TRANSPARENT,
                egui::Stroke::new(0.5, colour)
            ),
        ]
    );
}

/// Review W, should 3, the route tried: below scale 1 a line egui draws, stated w = 1 point
/// (0.75 device pixels at 0.75) in black over white, and stated one device pixel wide
/// (1 / 0.75 points) at the alpha w × s (0.75), as KDE lays a pen thinner than a device pixel
/// (rule PEN: one device row at alpha w × s), read at the device pixels' centres down one
/// column. A `Separator`'s line segment, whose middle epaint puts on a pixel centre, is one row
/// at w × s (#404040) either way: the ridge's peak on the centre, its feet on the next centres.
/// A rectangle's line inside it (a `Frame`'s, a `Button`'s), its middle half a point inside the
/// rounded edge, is the ridge across two rows stated 1 point wide (#e7e7e7, #585858), one row
/// at w × s stated a device pixel wide: epaint's thick line one pixel wide, its middle on the
/// row's centre.
#[test]
fn below_scale_1_a_line_stated_a_device_pixel_wide_is_one_row() -> TestResult {
    let scale = 0.75;
    let ink = egui::Color32::BLACK;
    for (framed, width, alpha, want) in [
        (false, 1.0, 1.0, &["#404040"][..]),
        (false, 1.0 / scale, scale, &["#404040"][..]),
        (true, 1.0, 1.0, &["#e7e7e7", "#585858"][..]),
        (true, 1.0 / scale, scale, &["#404040"][..]),
    ] {
        let ctx = bare();
        ctx.set_pixels_per_point(scale);
        let mut add = |ui: &mut egui::Ui| {
            let stroke = egui::Stroke::new(width, ink.gamma_multiply(alpha));
            ui.visuals_mut().widgets.noninteractive.bg_stroke = stroke;
            ui.set_max_width(40.0);
            if framed {
                let rect = egui::Rect::from_min_size(egui::pos2(0.0, 12.0), egui::vec2(40.0, 8.0));
                ui.painter()
                    .rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);
            } else {
                ui.add_space(10.0);
                ui.separator();
            }
        };
        let _ = pass(&ctx, at(0.0), &mut add);
        let out = pass(&ctx, at(0.0), &mut add);
        let picture = Picture::of(&ctx, out.shapes);
        // one device column, x 20 to 21.33
        let column = egui::Rect::from_min_max(egui::pos2(20.0, 0.0), egui::pos2(21.0, 16.0));
        let drawn: Vec<egui::Color32> = picture
            .centres(column)
            .into_iter()
            .map(|at| picture.at(GROUND, at))
            .filter(|pixel| *pixel != GROUND)
            .collect();
        assert_pixels(&format!("framed {framed}, {width} points"), &drawn, want)?;
    }
    Ok(())
}

/// The route of [`below_scale_1_a_line_stated_a_device_pixel_wide_is_one_row`] through the
/// connector: with an atlas installed, a line egui draws stated w = 1 point, thinner than a
/// device pixel at 0.75, is a `Separator`'s one device row at Qt's whole pass (rule PEN:
/// #404040, black at ⌊255 × 192 / 256⌋ = 191 over white), and a rectangle's, which Qt draws
/// antialiased, its thin drawer's passes on the line's centre 12.5 points down, over two device
/// rows (the ruling on G1's pen, 2.3: black at each row's coverage, as the core
/// lays it, over white); at scale 1, where the line is a device pixel wide, it is drawn as
/// stated.
#[test]
fn with_an_atlas_a_line_thinner_than_a_device_pixel_is_one_row() -> TestResult {
    use native_theme_egui::native_theme::{self as nt, DevicePixels, QtBoxPath};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ink = egui::Color32::BLACK;
    let everywhere = DevicePixels::new(-100, -100, 1000, 1000);
    let pen = nt::qt_thin_pen_box(
        [0.5, 12.5, 39.0, 7.0],
        [[0.0; 2]; 4],
        QtBoxPath::TopClockwise,
        0.75,
        [0.0; 2],
        1.0,
        everywhere,
        everywhere,
    )
    .ok_or("the core's passes")?;
    // the column the test reads, 20.5 points in: device column 15, its top side's rows
    let rows: Vec<String> = (0..12)
        .map(|y| pen.coverage(15, y))
        .filter(|&c| c > 0)
        .map(|c| {
            let v = u8::MAX.saturating_sub(c);
            format!("#{v:02x}{v:02x}{v:02x}")
        })
        .collect();
    assert_eq!(rows.len(), 2, "the top side over two rows: {rows:?}");
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    for (framed, scale, want) in [
        (false, 0.75, &["#404040"][..]),
        (true, 0.75, &rows[..]),
        (false, 1.0, &["#000000"][..]),
        (true, 1.0, &["#000000"][..]),
    ] {
        let ctx = installed(&theme);
        ctx.set_pixels_per_point(scale);
        let mut add = |ui: &mut egui::Ui| {
            let stroke = egui::Stroke::new(1.0, ink);
            ui.visuals_mut().widgets.noninteractive.bg_stroke = stroke;
            ui.set_max_width(40.0);
            if framed {
                let rect = egui::Rect::from_min_size(egui::pos2(0.0, 12.0), egui::vec2(40.0, 8.0));
                ui.painter()
                    .rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);
            } else {
                ui.add_space(10.0);
                ui.separator();
            }
        };
        let _ = pass(&ctx, at(0.0), &mut add);
        let out = pass(&ctx, at(0.0), &mut add);
        let picture = Picture::of(&ctx, out.shapes);
        let column = egui::Rect::from_min_max(egui::pos2(20.0, 0.0), egui::pos2(21.0, 16.0));
        let drawn: Vec<egui::Color32> = picture
            .centres(column)
            .into_iter()
            .map(|at| picture.at(GROUND, at))
            // the sample's step off the centre (`Picture::at`) leaves a ridge's foot one step
            // off the ground
            .filter(|pixel| apart(*pixel, GROUND) > 1)
            .collect();
        assert_pixels(&format!("framed {framed} at {scale}"), &drawn, want)?;
    }
    Ok(())
}

/// The crate's own outlines (`Outline`, the frame of the indicators, the slider's and the
/// progress bar's grooves, the table's frame, the row highlight) hand a line thinner than a
/// device pixel to the connector at its width, which lays it as the thin drawer's passes: a
/// box 20 points down, at its logical place and cut to its own device pixels (rule CHILD, K409;
/// D42, K162), its 1 point line's top side the core's passes in that clip (review AD M3: the
/// line was widened to one device pixel at w × s and never reached the passes; at 0.85
/// (1 / s) × s is 0.99999994 in `f32`).
#[test]
fn an_outline_s_thin_line_is_the_core_s_passes() -> TestResult {
    use native_theme_egui::native_theme::{self as nt, DevicePixels, QtBoxPath};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ink = egui::Color32::BLACK;
    let everywhere = DevicePixels::new(-100, -100, 1000, 1000);
    let rect = egui::Rect::from_min_size(egui::pos2(0.0, 20.0), egui::vec2(40.0, 12.0));
    // the rows read, above the bottom side
    let read = egui::Rect::from_min_max(egui::pos2(20.0, 0.0), egui::pos2(21.0, 24.0));
    for scale in [0.75_f32, 0.85] {
        let s = f64::from(scale);
        // the box at its logical place, its line's centre half a point in, cut to the box's
        // device pixels, both ends included
        let own = native_theme_egui::pixels::DeviceBox::of_widget(rect, scale).ok_or("a box")?;
        let clip = DevicePixels::new(
            own.x.0 as i64,
            own.y.0 as i64,
            own.x.1 as i64 - 1,
            own.y.1 as i64 - 1,
        );
        let pen = nt::qt_thin_pen_box(
            [0.5, 20.5, 39.0, 11.0],
            [[0.0; 2]; 4],
            QtBoxPath::TopClockwise,
            s,
            [0.0; 2],
            1.0,
            everywhere,
            clip,
        )
        .ok_or("the core's passes")?;
        // the device column the test reads, 20.5 points in
        let column = (20.5 * s).floor() as i64;
        let last = (24.0 * s).floor() as i64;
        let rows: Vec<String> = (0..last)
            .map(|y| pen.coverage(column, y))
            .filter(|&c| c > 0)
            .map(|c| {
                let v = u8::MAX.saturating_sub(c);
                format!("#{v:02x}{v:02x}{v:02x}")
            })
            .collect();
        assert!(!rows.is_empty(), "at {scale}: the top side drawn");
        let want: Vec<&str> = rows.iter().map(String::as_str).collect();
        let ctx = installed(&theme);
        ctx.set_pixels_per_point(scale);
        let mut add = |ui: &mut egui::Ui| {
            Outline::Box(rect, egui::CornerRadius::ZERO).paint(
                ui.painter(),
                None,
                egui::Stroke::new(1.0, ink),
                0.0,
            );
        };
        let _ = pass(&ctx, at(0.0), &mut add);
        let out = pass(&ctx, at(0.0), &mut add);
        let picture = Picture::of(&ctx, out.shapes);
        let drawn: Vec<egui::Color32> = picture
            .centres(read)
            .into_iter()
            .map(|at| picture.at(GROUND, at))
            .filter(|pixel| apart(*pixel, GROUND) > 1)
            .collect();
        assert_pixels(&format!("at {scale}"), &drawn, &want)?;
    }
    Ok(())
}

/// A line as wide as a circle's radius fills it, over the fill.
#[test]
fn a_line_as_wide_as_the_radius_fills_the_circle() {
    let ctx = bare();
    let centre = egui::pos2(20.0, 20.0);
    let out = pass(&ctx, at(0.0), |ui| {
        let stroke = egui::Stroke::new(8.0, line());
        Outline::Circle(centre, 8.0).paint(ui.painter(), Some(FILL), stroke, 0.0);
    });
    let drawn: Vec<_> = flat(&out.shapes)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Circle(c) => Some((c.radius, c.fill, c.stroke)),
            _ => None,
        })
        .collect();
    assert_eq!(
        drawn,
        [
            (8.0, FILL, egui::Stroke::NONE),
            (8.0, line(), egui::Stroke::NONE),
        ]
    );
}
