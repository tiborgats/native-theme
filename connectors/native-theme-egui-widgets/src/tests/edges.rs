//! Where the line and the fill of the parts this crate paints itself lie: the line inside the
//! part's box at every alignment, the fill, a shape of its own, ending under it where
//! `StrokeAlign` says (the 0.8.3 spec, "Where a part's fill ends under its line").

use super::motion::Scene;
use super::pixels::{Picture, apart};
use super::*;

use crate::indicator::Outline;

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

/// A busy bar's bands end under the fill's line as a fill does, every band staying in its place.
#[test]
fn the_bands_of_a_busy_bar_end_under_their_line() -> TestResult {
    for (align, end) in ALIGNED {
        let patch = format!(
            "[[widgets.progress_bar.rules]]\nstates = []\n\
             fill.stroke = {{ width = 2.0, color = \"#00ff0080\", align = \"{align}\" }}\n"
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

/// A line narrower than a physical pixel is one pixel wide at its share of the alpha, the fill
/// ending under the width stated.
#[test]
fn a_line_narrower_than_a_pixel_is_one_pixel_at_its_share() {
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
                egui::Stroke::new(1.0, colour.gamma_multiply(0.5))
            ),
        ]
    );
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
