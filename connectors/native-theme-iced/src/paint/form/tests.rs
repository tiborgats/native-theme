//! What the painter draws of a gradient, of sides of their own and of the
//! continuous curve, pixel for pixel.

use std::sync::Arc;

use iced_core::Background;
use native_theme::{
    Color as Model, Corners, GradientStop, Paint, PaintLayer, Preset, StrokeAlign, StrokeSide,
    ThemeContext, WidgetState,
};

use super::*;
use crate::Unmapped;
use crate::paint::paint_part;
use crate::paint::tests::{Recorder, both_renderers, painted};
use crate::scale::with_scale;
use crate::to_color;
use crate::toolkit::styles::composite_over;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const BOUNDS: Rectangle = Rectangle {
    x: 10.0,
    y: 10.0,
    width: 40.0,
    height: 24.0,
};
/// The side of the square canvas [`Picture`] holds.
const SIDE: usize = 60;
const FILL: Model = Model::new(0.9, 0.95, 1.0, 1.0);
const LINE: Model = Model::new(0.0, 0.0, 0.0, 0.1);
const EDGE: Model = Model::new(0.0, 0.0, 0.0, 0.5);

/// A part filled in [`FILL`] with corners of `radius`.
fn part(radius: f32) -> PartStyle {
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(FILL);
    part.corners = Corners::uniform(radius);
    part.stated = PartStated::FILL | PartStated::CORNERS;
    part
}

/// [`part`], its corners of 4, with a line of `widths` in `colors`, top,
/// right, bottom, left.
fn lined(widths: [f32; 4], colors: [Model; 4], align: StrokeAlign) -> PartStyle {
    let [top, right, bottom, left] = [0, 1, 2, 3].map(|k: usize| StrokeSide {
        width: widths[k],
        paint: Paint::Solid(colors[k]),
    });
    let mut part = part(4.0);
    part.stroke = Stroke::sides(top, right, bottom, left, align);
    part.stated |= PartStated::STROKE;
    part
}

/// The quads `look` paints on [`BOUNDS`] at scale 1.
fn quads(look: &Look) -> Vec<(iced_core::renderer::Quad, Background)> {
    let mut recorder = Recorder::default();
    with_scale(Some(1.0), || paint_part(&mut recorder, BOUNDS, look));
    recorder.0
}

/// What a look laid as cells paints at scale 1 on a clear canvas.
struct Picture(Vec<Color>);

impl Picture {
    fn of(part: &PartStyle) -> Result<Self, Box<dyn std::error::Error>> {
        Self::of_look(&Look::of(part, "test", None)?)
    }

    fn of_look(look: &Look) -> Result<Self, Box<dyn std::error::Error>> {
        let mut canvas = vec![Color::TRANSPARENT; SIDE * SIDE];
        for (quad, fill) in quads(look) {
            let Background::Color(color) = fill else {
                return Err("a gradient quad".into());
            };
            if quad.border != Border::default() {
                return Err("a quad with a border, no cell".into());
            }
            let b = quad.bounds;
            for y in b.y as usize..(b.y + b.height) as usize {
                for x in b.x as usize..(b.x + b.width) as usize {
                    let under = &mut canvas[y * SIDE + x];
                    *under = composite_over(color, *under);
                }
            }
        }
        Ok(Self(canvas))
    }

    /// The pixel `(x, y)` from the box's corner.
    fn at(&self, (x, y): (usize, usize)) -> Color {
        self.0[(BOUNDS.y as usize + y) * SIDE + BOUNDS.x as usize + x]
    }

    fn alpha(&self, x: usize, y: usize) -> f32 {
        self.at((x, y)).a
    }

    /// Asserts that the pixel at `at` is `want` within a step of 255.
    fn is(&self, at: (usize, usize), want: Color) {
        let got = self.at(at);
        let apart = [
            got.r - want.r,
            got.g - want.g,
            got.b - want.b,
            got.a - want.a,
        ];
        // A colour of little alpha keeps fewer steps of its channels.
        let step = 1.5 / 255.0 / want.a.max(0.1);
        assert!(
            apart.iter().all(|d| d.abs() < step),
            "{at:?}: {got:?}, not {want:?}"
        );
    }
}

/// WinUI's elevation border: a line alike on three sides and darker at the
/// bottom is drawn with that bottom, its fill under it; without [`Look`]'s
/// sides the bottom was in the three sides' colour.
#[test]
fn a_bottom_edge_of_another_colour_is_drawn_in_it() -> TestResult {
    let sides = [LINE, LINE, EDGE, LINE];
    let drawn = Picture::of(&lined([1.0; 4], sides, StrokeAlign::Inside))?;
    let over = |color| composite_over(to_color(color), to_color(FILL));
    drawn.is((20, 0), over(LINE));
    drawn.is((0, 12), over(LINE));
    drawn.is((39, 12), over(LINE));
    drawn.is((20, 23), over(EDGE));
    drawn.is((20, 12), to_color(FILL));
    drawn.is((20, 22), to_color(FILL));
    // The round corner crosses this pixel.
    let corner = drawn.alpha(1, 23);
    assert!(corner > 0.0 && corner < 1.0, "{corner}");
    Ok(())
}

/// The fill ends at the line's inner edge where the line lies outside it:
/// the line alone over what is under the part, each side in its own colour.
#[test]
fn a_line_outside_the_fill_has_none_under_it() -> TestResult {
    let sides = [LINE, LINE, EDGE, LINE];
    let drawn = Picture::of(&lined([1.0; 4], sides, StrokeAlign::Outside))?;
    drawn.is((20, 23), to_color(EDGE));
    drawn.is((20, 0), to_color(LINE));
    drawn.is((20, 1), to_color(FILL));
    Ok(())
}

/// WinUI's focused field, 1, 1, 2, 1 with an accent bottom, and its selected
/// tab, 1, 1, 0, 1, open at the bottom, keep their sides round their
/// corners; both drew no line.
#[test]
fn sides_of_their_own_widths_run_round_the_corners() -> TestResult {
    let accent = Model::new(0.0, 0.4, 0.8, 1.0);
    let side = composite_over(to_color(LINE), to_color(FILL));
    let drawn = Picture::of(&lined(
        [1.0, 1.0, 2.0, 1.0],
        [LINE, LINE, accent, LINE],
        StrokeAlign::Inside,
    ))?;
    drawn.is((20, 22), to_color(accent));
    drawn.is((20, 23), to_color(accent));
    drawn.is((20, 21), to_color(FILL));
    drawn.is((0, 12), side);

    let open = [1.0, 1.0, 0.0, 1.0];
    let drawn = Picture::of(&lined(open, [LINE; 4], StrokeAlign::Inside))?;
    drawn.is((20, 0), side);
    drawn.is((20, 23), to_color(FILL));
    Ok(())
}

/// macOS 15's default button (fits-accents.md G1): each row the mix of its
/// two colours at the row's middle, alike along the row, on wgpu as on
/// tiny-skia; iced's own gradient shader dithers on wgpu.
#[test]
fn a_gradient_is_each_rows_own_colour_on_both_renderers() -> TestResult {
    let (top, foot) = (
        Model::from_srgb8(0x2c, 0x93, 0xff, 255),
        Model::from_srgb8(0x00, 0x79, 0xff, 255),
    );
    let mut part = part(4.0);
    part.fill = Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg: 180.0,
        stops: Arc::from(
            [(0.0, top), (1.0, foot)].map(|(offset, color)| GradientStop { offset, color }),
        ),
        blend: Default::default(),
    }]);
    let look = Look::of(&part, "button.body", None)?;
    for backend in both_renderers() {
        let drawn = painted(backend, 1.0, BOUNDS, |renderer| {
            with_scale(Some(1.0), || paint_part(renderer, BOUNDS, &look));
        })?;
        for row in 0..24_usize {
            let t = (row as f32 + 0.5) / 24.0;
            let want = [(top.r, foot.r), (top.g, foot.g), (top.b, foot.b)]
                .map(|(a, b)| ((a + (b - a) * t) * 255.0).round() as u8);
            let got = drawn.column[10 + row];
            let alike = got.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 1);
            assert!(alike, "{backend}, row {row}: {got:?}, {want:?}");
        }
        let row = &drawn.row[10..50];
        assert!(row.windows(2).all(|two| two[0] == two[1]), "{backend}");
    }
    Ok(())
}

/// What a style function hands a part with a translucent line of 1 aligned
/// `align` on a gradient from [`FILL`] down to black: the part, its gradient,
/// its line and the border, the line composited over the colour halfway
/// along.
fn lined_on_a_gradient(
    align: StrokeAlign,
) -> Result<(PartStyle, Ramp, Line, Border), Box<dyn std::error::Error>> {
    let mut part = lined([1.0; 4], [EDGE; 4], align);
    let stops = [(0.0, FILL), (1.0, Model::BLACK)];
    part.fill = Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg: 180.0,
        stops: Arc::from(stops.map(|(offset, color)| GradientStop { offset, color })),
        blend: Default::default(),
    }]);
    let ramp = Ramp::of(&part.fill).ok_or("no gradient")?;
    let line = Line {
        color: to_color(EDGE),
        align: match align {
            StrokeAlign::Outside => LineAlign::Outside,
            _ => LineAlign::Inside,
        },
        drawn: true,
    };
    let border = Border {
        color: line.over(ramp.middle()),
        width: 1.0,
        radius: 4.0.into(),
    };
    Ok((part, ramp, line, border))
}

/// A translucent line over a gradient lies over each row's own colour, and
/// one outside the fill over none, whether the style's line is the part's or
/// the focus's. It was drawn composited over the gradient's middle colour, in
/// the top and in the bottom row alike.
#[test]
fn a_translucent_line_lies_over_the_gradients_own_colours() -> TestResult {
    for align in [StrokeAlign::Inside, StrokeAlign::Outside] {
        let (part, ramp, line, border) = lined_on_a_gradient(align)?;
        let middle = ramp.middle();
        let look = || Look::of_style(Some(ramp.background()), border, Arc::from([]), line.align);
        let inside = align == StrokeAlign::Inside;
        for look in [
            look().with_form(&Form::of(&part), middle),
            look().with_line_over_ramp(line, 1.0),
        ] {
            let drawn = Picture::of_look(&look)?;
            for row in [0, 23] {
                let want = if inside {
                    composite_over(line.color, ramp.at((row as f32 + 0.5) / 24.0))
                } else {
                    line.color
                };
                drawn.is((20, row), want);
            }
            // The fill's row 12 of 24, or its row 11 of the 22 inside the
            // line.
            let t = if inside { 12.5 / 24.0 } else { 11.5 / 22.0 };
            drawn.is((20, 12), ramp.at(t));
        }
    }
    Ok(())
}

/// A disabled part whose style fades the gradient and the line as the ones at
/// rest shows, at the opacity, what the part at rest shows: the line over
/// each row's own colour. It was the line over the middle colour, faded.
#[test]
fn a_faded_translucent_line_lies_over_the_gradients_own_colours() -> TestResult {
    let opacity = 0.5;
    let (part, ramp, line, border) = lined_on_a_gradient(StrokeAlign::Inside)?;
    let shown = ramp.mapped(|color| faded(color, opacity));
    let border = Border {
        color: faded(border.color, opacity),
        ..border
    };
    let rest = Form::of(&part);
    let look = Look::of_style(Some(shown.background()), border, Arc::from([]), line.align)
        .with_form(&rest.clone().dimmed(&rest, Some(opacity)), shown.middle());
    let drawn = Picture::of_look(&look)?;
    for row in [0, 12, 23] {
        let fill = ramp.at((row as f32 + 0.5) / 24.0);
        let whole = match row {
            12 => fill,
            _ => composite_over(line.color, fill),
        };
        let want = Color {
            a: opacity,
            ..whole
        };
        drawn.is((20, row), want);
    }
    Ok(())
}

/// A slanting gradient is iced's own, in one quad under the line, whose
/// cells are laid over it. Laid as cells, most of its pixels were a quad
/// each.
#[test]
fn a_slanting_gradient_is_iceds() -> TestResult {
    let mut part = lined([1.0; 4], [EDGE, EDGE, LINE, EDGE], StrokeAlign::Inside);
    part.fill = Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg: 45.0,
        stops: Arc::from(
            [(0.0, FILL), (1.0, EDGE)].map(|(offset, color)| GradientStop { offset, color }),
        ),
        blend: Default::default(),
    }]);
    let drawn = quads(&Look::of(&part, "card.container", None)?);
    let Some(((first, fill), line)) = drawn.split_first() else {
        return Err("nothing drawn".into());
    };
    assert!(matches!(fill, Background::Gradient(_)), "{fill:?}");
    assert_eq!(first.bounds, BOUNDS);
    assert_eq!(first.border.radius, 4.0.into());
    assert!(!line.is_empty(), "no line");
    for (_, color) in line {
        assert!(matches!(color, Background::Color(_)), "{color:?}");
    }
    Ok(())
}

/// The continuous curve begins 1.52866 radii from the corner (fits.md C1):
/// the top row is cut past the radius, where the circle's, iced's own quad,
/// is not.
#[test]
fn a_continuous_corner_starts_before_the_circles() -> TestResult {
    let mut part = part(8.0);
    let circle = quads(&Look::of(&part, "popover.panel", None)?);
    let radii: Vec<_> = circle.iter().map(|(quad, _)| quad.border.radius).collect();
    assert_eq!(radii, [iced_core::border::Radius::from(8.0)]);
    part.corners.curve = CornerCurve::Continuous;
    let drawn = Picture::of(&part)?;
    // 8 × 1.52866 = 12.2: the row's pixel 8 is cut, pixel 13 is whole.
    assert!(drawn.alpha(8, 0) < 1.0, "{}", drawn.alpha(8, 0));
    assert_eq!(drawn.alpha(13, 0), 1.0);
    // The mirror image about the diagonal.
    for (x, y) in [(3, 1), (4, 0)] {
        let apart = (drawn.alpha(x, y) - drawn.alpha(y, x)).abs();
        assert!(apart < 1.5 / 255.0, "{x}, {y}: {apart}");
    }
    Ok(())
}

/// Where the outline `points`, from the left edge to the top one, crosses
/// `depth` below the top edge: 0 past its start, its end above that.
fn outline_at(points: &[[f32; 2]], depth: f32) -> f32 {
    if points.first().is_none_or(|[_, start]| depth >= *start) {
        return 0.0;
    }
    points
        .windows(2)
        .find_map(|two| match two {
            [[x0, y0], [x1, y1]] if *y1 <= depth && depth < *y0 => {
                Some(x0 + (x1 - x0) * (y0 - depth) / (y0 - y1))
            }
            _ => None,
        })
        .or(points.last().map(|[end, _]| *end))
        .unwrap_or_default()
}

/// The corner is the core's: every pixel of it covered as far as the
/// outline through [`native_theme::continuous_corner`]'s points covers it,
/// at a small, a middle and a pill's radius and at one the box has no room
/// for. Without it a curve of iced's own could part from the other
/// connectors'.
#[test]
fn a_continuous_corner_is_the_cores() -> TestResult {
    const ROWS: u8 = 64;
    for radius in [4.0, 8.0, 12.0, 30.0] {
        let mut part = part(radius);
        part.corners.curve = CornerCurve::Continuous;
        let drawn = Picture::of(&part)?;
        let corner = native_theme::continuous_corner(radius, [BOUNDS.width, BOUNDS.height])
            .ok_or("the core draws no corner")?;
        let points: Vec<[f32; 2]> = corner
            .iter()
            .flat_map(|[a, b, c, d]| {
                (0..=u8::MAX).map(move |i| {
                    let t = f32::from(i) / f32::from(u8::MAX);
                    let u = 1.0 - t;
                    [0, 1].map(|k| {
                        u * u * u * a[k]
                            + 3.0 * u * u * t * b[k]
                            + 3.0 * u * t * t * c[k]
                            + t * t * t * d[k]
                    })
                })
            })
            .collect();
        for y in 0..12_usize {
            let edges: Vec<f32> = (0..ROWS)
                .map(|i| y as f32 + (f32::from(i) + 0.5) / f32::from(ROWS))
                .map(|depth| outline_at(&points, depth))
                .collect();
            for x in 0..20_usize {
                let open = edges.iter().map(|edge| (edge - x as f32).clamp(0.0, 1.0));
                let covered = 1.0 - open.sum::<f32>() / f32::from(ROWS);
                let apart = (drawn.alpha(x, y) - covered).abs();
                assert!(
                    apart < 2.0 / 255.0,
                    "{radius}, [{x}, {y}]: {} against {covered}",
                    drawn.alpha(x, y)
                );
            }
        }
    }
    Ok(())
}

/// At 1.25 a line of 1 beside a continuous corner is one whole pixel, the
/// fill beside it whole: the box from 12.5 to 62.5 has the pixels 13 to 63.
/// Laid at its exact width the line covered a quarter of the next pixel
/// too, and the box's edge half of one.
#[test]
fn a_line_beside_a_continuous_corner_is_whole_pixels() -> TestResult {
    let black = Model::new(0.0, 0.0, 0.0, 1.0);
    for align in [StrokeAlign::Inside, StrokeAlign::Outside] {
        let mut part = lined([1.0; 4], [black; 4], align);
        part.corners.curve = CornerCurve::Continuous;
        let look = Look::of(&part, "test", None)?;
        for backend in both_renderers() {
            let drawn = painted(backend, 1.25, BOUNDS, |renderer| {
                with_scale(Some(1.25), || paint_part(renderer, BOUNDS, &look));
            })?;
            assert_eq!(drawn.xs, Some((13, 63)), "{backend}, {align:?}");
            assert_eq!([drawn.row[13], drawn.row[62]], [[0; 3]; 2], "{backend}");
            let middle = drawn.row[38];
            assert_ne!(middle, [0; 3], "{backend}");
            assert_eq!([drawn.row[14], drawn.row[61]], [middle; 2], "{backend}");
        }
    }
    Ok(())
}

/// Sides of 1 and a bottom of 2 in a colour of its own beside continuous
/// corners are whole pixels too, the box's edges on whole ones: at 1.25
/// one pixel and three, the box from 12.5 to 62.5 and 42.5 drawn on 13 to
/// 63 and 43; at 1.5 two and three, on 15 to 75 and 51. Laid at their
/// exact widths each covered a part of the next pixel.
#[test]
fn sides_of_their_own_beside_a_continuous_corner_are_whole_pixels() -> TestResult {
    let black = Model::new(0.0, 0.0, 0.0, 1.0);
    let blue = Model::new(0.0, 0.0, 1.0, 1.0);
    let mut part = lined(
        [1.0, 1.0, 2.0, 1.0],
        [black, black, blue, black],
        StrokeAlign::Inside,
    );
    part.corners.curve = CornerCurve::Continuous;
    let look = Look::of(&part, "test", None)?;
    assert!(look.sides.is_some());
    for (scale, xs, ys, [thin, thick]) in [
        (1.25, (13, 63), (13, 43), [1, 3]),
        (1.5, (15, 75), (15, 51), [2, 3]),
    ] {
        for backend in both_renderers() {
            let drawn = painted(backend, scale, BOUNDS, |renderer| {
                with_scale(Some(scale), || paint_part(renderer, BOUNDS, &look));
            })?;
            let at = format!("{backend} at {scale}");
            assert_eq!([drawn.xs, drawn.ys], [Some(xs), Some(ys)], "{at}");
            let fill = drawn.row[40];
            assert!(fill[2] > 250, "{at}: {fill:?}");
            let runs = [
                (&drawn.row, xs, [thin, thin], [0; 3]),
                (&drawn.column, ys, [thin, thick], [0, 0, 255]),
            ];
            for (pixels, (from, to), [near, far], last) in runs {
                let first = &pixels[from..from + near];
                assert!(first.iter().all(|p| *p == [0; 3]), "{at}: {first:?}");
                let inside = &pixels[from + near..to - far];
                assert!(inside.iter().all(|p| *p == fill), "{at}: {inside:?}");
                let end = &pixels[to - far..to];
                assert!(end.iter().all(|p| *p == last), "{at}: {end:?}");
            }
        }
    }
    Ok(())
}

/// WinUI's button has a darker bottom edge at rest and one line all round
/// while pressed: a side of 1 is as many whole pixels in both, 1 at 1.25
/// and 2 at 1.5, the fill beside it. iced drew the line all round 1.25 and
/// 1.5 pixels wide.
#[test]
fn a_line_all_round_is_as_wide_as_one_with_sides() -> TestResult {
    let black = Model::new(0.0, 0.0, 0.0, 1.0);
    // Its edges on whole pixels: 15 to 65 at 1.25, 18 to 78 at 1.5.
    let bounds = Rectangle {
        x: 12.0,
        y: 12.0,
        ..BOUNDS
    };
    for (scale, from, to, wide) in [(1.25, 15, 65, 1), (1.5, 18, 78, 2)] {
        for foot in [black, EDGE] {
            let sides = [black, black, foot, black];
            let of_part = Look::of(&lined([1.0; 4], sides, StrokeAlign::Inside), "test", None)?;
            let border = Border {
                width: 1.0,
                color: Color::BLACK,
                radius: 4.0.into(),
            };
            let (fill, align) = (Some(to_color(FILL).into()), LineAlign::Inside);
            let of_style = Look::of_style(fill, border, Arc::from([]), align);
            let looks = [Some(of_part), (foot == black).then_some(of_style)];
            for (look, backend) in (looks.iter().flatten())
                .flat_map(|look| both_renderers().iter().map(move |b| (look, *b)))
            {
                let drawn = painted(backend, scale, bounds, |renderer| {
                    with_scale(Some(scale), || paint_part(renderer, bounds, look));
                })?;
                let at = format!("{backend} at {scale}, {foot:?}");
                let middle = drawn.row[40];
                assert!(middle[2] > 250, "{at}: {middle:?}");
                let all = |pixels: &[[u8; 3]], want: [u8; 3]| {
                    let alike = (pixels.iter().flatten())
                        .zip(want.iter().cycle())
                        .all(|(a, b)| a.abs_diff(*b) <= 2);
                    assert!(alike, "{at}: {pixels:?}, not {want:?}");
                };
                all(&drawn.row[from..from + wide], [0; 3]);
                all(&drawn.row[from + wide..to - wide], middle);
                all(&drawn.row[to - wide..to], [0; 3]);
            }
        }
    }
    Ok(())
}

/// A shadow round a continuous corner is cut by that curve: over an opaque
/// layer 2 wider all round, the pixels the curve crosses are opaque, which
/// a circle's cut-out would leave open.
#[test]
fn a_shadow_follows_the_continuous_corner() -> TestResult {
    let mut part = part(8.0);
    part.corners.curve = CornerCurve::Continuous;
    part.shadows = Some(Arc::from([ShadowLayer {
        offset_x: 0.0,
        offset_y: 0.0,
        blur: 0.0,
        spread: 2.0,
        color: Model::new(0.0, 0.0, 0.0, 1.0),
        inset: false,
    }]));
    part.stated |= PartStated::SHADOWS;
    let drawn = Picture::of(&part)?;
    for x in 3..14 {
        let alpha = drawn.alpha(x, 0);
        assert!(alpha > 0.98, "{x}: {alpha}");
    }
    Ok(())
}

/// Where no scale is stated each is its stand-in: the line in the three
/// sides' colour, the circle.
#[test]
fn without_a_scale_the_stand_ins_are_drawn() -> Result<(), Unmapped> {
    let unstated = |part: &PartStyle| -> Result<_, Unmapped> {
        let look = Look::of(part, "button.body", None)?;
        let mut recorder = Recorder::default();
        paint_part(&mut recorder, BOUNDS, &look);
        Ok(recorder.0)
    };
    let mut edged = lined([1.0; 4], [LINE, LINE, EDGE, LINE], StrokeAlign::Inside);
    let plain = lined([1.0; 4], [LINE; 4], StrokeAlign::Inside);
    assert_eq!(unstated(&edged)?, unstated(&plain)?);
    edged.corners.curve = CornerCurve::Continuous;
    assert_eq!(unstated(&edged)?, unstated(&plain)?);
    Ok(())
}

/// A theme that states none of the three draws as it did: no part of the
/// presets that state none is laid as cells here.
#[test]
fn a_silent_theme_is_drawn_as_before() -> Result<(), Unmapped> {
    let silent = [Preset::KdeBreeze, Preset::Adwaita, Preset::Material3];
    for preset in silent {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&context);
            for (home, part) in [
                ("button.body", r.button.body(WidgetState::NONE)),
                ("button.body", r.button.body(WidgetState::DEFAULT)),
                ("input.field", r.input.field(WidgetState::FOCUSED)),
                ("tab.tab", r.tab.tab(WidgetState::SELECTED)),
            ] {
                let look = Look::of(&part, home, None)?;
                let formed = with_scale(Some(1.0), || look.is_formed(look.radii));
                assert!(!formed, "{preset:?} {home}: {look:?}");
            }
        }
    }
    Ok(())
}
