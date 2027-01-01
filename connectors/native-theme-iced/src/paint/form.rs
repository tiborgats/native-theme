//! What a part states of its fill, its line and its corners that iced's quad
//! has no form for: a gradient, sides of their own round its corners, the
//! continuous curve. Where the window's scale is stated they are drawn as
//! cells of their exact cover ([`shadow::draw_formed`]), the same on `wgpu`
//! and on `tiny-skia`; where it is not, as their stand-ins: the gradient's
//! middle colour, the line [`Stroke::prevailing`] gives, the circular corner.

use std::sync::Arc;

use iced_core::border::Radius;
use iced_core::{Border, Color, Rectangle};
use native_theme::{CornerCurve, PartStated, PartStyle, ShadowLayer, Stroke};

use super::pixels::{whole_box, whole_length};
use super::{
    Lines, Look, band, cut_cells, grown, inside_line, laid_over, lines, mix_lines, on_device,
    on_item, physical, quad, rgba, shadows_on, sides_of, under_line,
};
use crate::mapping::fill_color;
use crate::mapping::ramp::Ramp;
use crate::opacity::ink;
use crate::scale::device_scale;
use crate::shadow::{self, Cells, Formed, Over, Shade, Shape};
use crate::toolkit::styles::{Line, composite_over, faded, faded_as_one};
use crate::{LineAlign, Mapped};

/// The form of a part's line and corners ([`Form::of`]), for a look a style
/// function gives, whose border holds neither.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Form {
    /// The line as stated, each side its own, where it is not one line all
    /// round.
    sides: Option<Lines>,
    /// The line iced's border draws for it, and its width; `None` where it
    /// draws none.
    stand_in: Option<(Line, f32)>,
    /// Whether the corners follow the continuous curve.
    continuous: bool,
    /// The fill as stated; `None` where the part states none.
    fill: Option<Color>,
    /// How the style function fades it, a disabled part's.
    dim: Option<Dimmed>,
}

/// How a style function fades a disabled part.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dimmed {
    opacity: f32,
    /// Whether the line is the one at rest, which fades; another is drawn
    /// as stated.
    line: bool,
    /// The colour under the widget where the style fades it as one over
    /// that; `None` where it lets the ground through.
    ground: Option<Color>,
}

impl Dimmed {
    /// A `side` of the line as the style fades it on a part it fills in
    /// `fill`, the fill as stated or faded with the line: with a faded
    /// fill, the two as one (`old::disabled_border`), the fill ending at
    /// the line's inner edge as it does under iced's border.
    fn side(&self, side: Line, fill: Color, as_stated: bool) -> Line {
        let opacity = self.opacity;
        if let Some(ground) = self.ground {
            let opaque = Color {
                a: 1.0,
                ..side.color
            };
            let color = Color {
                a: side.color.a,
                ..faded_as_one(ground, ground, opaque, opacity)
            };
            return Line { color, ..side };
        }
        if as_stated || opacity <= 0.0 {
            return Line {
                color: faded(side.color, opacity),
                ..side
            };
        }
        let whole = Color {
            a: (fill.a / opacity).min(1.0),
            ..fill
        };
        Line {
            color: faded(side.over(whole), opacity),
            align: LineAlign::Outside,
            ..side
        }
    }
}

/// Whether `a` and `b` are one colour to the nearest step of 255 a pixel
/// holds.
fn same(a: Color, b: Color) -> bool {
    [a.r - b.r, a.g - b.g, a.b - b.b, a.a - b.a]
        .iter()
        .all(|apart| apart.abs() < 0.5 / 255.0)
}

impl Form {
    /// The form `part` states; a line the painter cannot draw ([`Look::of`])
    /// is the style function's own.
    pub(crate) fn of(part: &PartStyle) -> Self {
        let (line, sides) = stated_lines(part, "").unwrap_or_default();
        let (stand_in, sides) = match line {
            Some(Lines::Uniform {
                width,
                color,
                align,
            }) => {
                let line = Line {
                    color,
                    align,
                    drawn: true,
                };
                (Some((line, width)), sides)
            }
            per_side => (None, per_side),
        };
        Self {
            sides,
            stand_in,
            continuous: is_continuous(part),
            fill: fill_color(part),
            dim: None,
        }
    }

    /// This form, a disabled part's, as the style functions of iced's
    /// button and fields fade it by `opacity`: its line where it is
    /// `rest`'s, the enabled part's.
    pub(crate) fn dimmed(self, rest: &Self, opacity: Option<f32>) -> Self {
        let line = self.sides == rest.sides && self.stand_in == rest.stand_in;
        self.dimmed_by(opacity, line, None)
    }

    /// This form faded by `opacity` as one with its part over `ground`, as
    /// the segmented control's style fades its track.
    pub(crate) fn dimmed_over(self, ground: Option<Color>, opacity: Option<f32>) -> Self {
        match ground {
            Some(_) => self.dimmed_by(opacity, true, ground),
            None => self,
        }
    }

    fn dimmed_by(self, opacity: Option<f32>, line: bool, ground: Option<Color>) -> Self {
        let opacity = opacity.filter(|opacity| opacity.is_finite() && *opacity < 1.0);
        Self {
            dim: opacity.map(|opacity| Dimmed {
                opacity,
                line,
                ground,
            }),
            ..self
        }
    }

    /// The opacity the style fades the line by as one with the gradient the
    /// part is filled in, halfway along `fill` as the style fades it; `None`
    /// where the part is filled in none (not `ramped`) or the line has its
    /// own colour over it.
    fn fades_as_one(&self, fill: Color, ramped: bool) -> Option<f32> {
        let dim = self.dim.filter(|dim| dim.line && dim.ground.is_none())?;
        (ramped && dim.opacity > 0.0 && self.fill != Some(fill)).then_some(dim.opacity)
    }

    /// The line as stated, each side as the style fades it on a part it
    /// fills in `fill`, or in a gradient whose colour halfway along that is
    /// where `ramped`; `None` where the line iced's border draws is all of
    /// it. A translucent one over a gradient is not: the style composites it
    /// over the one colour.
    fn sides_on(&self, fill: Color, ramped: bool) -> Option<Lines> {
        let sides = match (&self.sides, self.stand_in) {
            (Some(sides), _) => sides.clone(),
            (None, Some((line, width))) if ramped && line.color.a < 1.0 => Lines::Uniform {
                width,
                color: line.color,
                align: line.align,
            },
            _ => return None,
        };
        let Some(dim) = self.dim.filter(|dim| dim.line) else {
            return Some(sides);
        };
        let as_stated = self.fill == Some(fill) || self.fades_as_one(fill, ramped).is_some();
        let (widths, colors, align) = sides_of(&sides);
        let side = |color: Color| {
            let side = Line {
                color,
                align,
                drawn: true,
            };
            dim.side(side, fill, as_stated)
        };
        let laid = side(Color::BLACK).align;
        Some(Lines::Sides {
            widths,
            colors: colors.map(|color| color.map(|color| side(color).color)),
            align: laid,
        })
    }

    /// Whether iced's border, of `width` in `color` on a part its style
    /// fills in `fill`, is the line that stands for the sides, as stated or
    /// faded.
    fn stands_for(
        &self,
        (line, stated): (Line, f32),
        (width, color): (f32, Color),
        fill: Color,
    ) -> bool {
        let over = |color: Color| match self.dim.and_then(|dim| dim.ground) {
            Some(ground) => composite_over(color, ground),
            None => color,
        };
        let drawn = |line: Line| same(over(line.over(fill)), over(color));
        line.width(stated) == width
            && (drawn(line)
                || (self.dim)
                    .is_some_and(|dim| drawn(dim.side(line, fill, self.fill == Some(fill)))))
    }

    /// Whether iced's border holds it: one line all round, or none, and
    /// circular corners.
    pub(crate) fn is_plain(&self) -> bool {
        self.sides.is_none() && !self.continuous
    }
}

/// Whether `part` states its corners on the continuous curve.
pub(super) fn is_continuous(part: &PartStyle) -> bool {
    part.stated.contains(PartStated::CORNERS) && part.corners.curve == CornerCurve::Continuous
}

/// The line `part` states as [`Stroke::prevailing`] reduces it, and, where
/// that changes a side, the line as stated.
pub(super) fn stated_lines(
    part: &PartStyle,
    home: &'static str,
) -> Mapped<(Option<Lines>, Option<Lines>)> {
    if !part.stated.contains(PartStated::STROKE) {
        return Ok((None, None));
    }
    let line = lines(&part.stroke.prevailing(), home)?;
    let sides = match (&part.stroke, &line) {
        (Stroke::Complex(_), Some(Lines::Uniform { color, .. })) => {
            let stated = lines(&part.stroke, home)?;
            let one = Some(*color);
            stated.filter(|stated| sides_of(stated).1.iter().any(|side| *side != one))
        }
        _ => None,
    };
    Ok((line, sides))
}

impl Look {
    /// This look, a style function's answer, in the `form` of the part it is
    /// drawn for: its sides where the style's line is the one `form` has
    /// iced's border draw for them, over `fill`, the colour the style
    /// composited it over, each faded as the style fades a disabled part's
    /// line, and a translucent line over a gradient as the theme states it;
    /// another line, a class's, stays the style's own.
    pub(crate) fn with_form(self, form: &Form, fill: Color) -> Self {
        let own = match (form.stand_in, &self.line) {
            (Some(line), Some(Lines::Uniform { width, color, .. })) => {
                form.stands_for(line, (*width, *color), fill)
            }
            (None, None) => true,
            _ => false,
        };
        let ramped = self.ramp.is_some();
        Self {
            sides: form.sides_on(fill, ramped).filter(|_| own),
            as_one: form.fades_as_one(fill, ramped).filter(|_| own),
            continuous: form.continuous,
            ..self
        }
    }

    /// This look, a style function's answer handed `line`, `width` wide,
    /// composited over its fill, with that line as stated where the fill is
    /// a gradient and the line lets it through.
    pub(crate) fn with_line_over_ramp(self, line: Line, width: f32) -> Self {
        if self.ramp.is_none() || self.line.is_none() || line.color.a >= 1.0 {
            return self;
        }
        Self {
            sides: Some(Lines::Uniform {
                width: line.width(width),
                color: line.color,
                align: line.align,
            }),
            as_one: None,
            ..self
        }
    }

    /// This look, a style function's answer whose border holds no line, with
    /// the line, the curve of the corners and the shadows of `part`, the
    /// look of the part it is drawn for.
    pub(crate) fn with_edge_of(self, part: &Self) -> Self {
        let lined = part.line.is_some() || part.sides.is_some();
        Self {
            line: part.line.clone(),
            sides: part.sides.clone(),
            inset: part.inset,
            continuous: part.continuous,
            shadows: Arc::clone(&part.shadows),
            given: self.given && !lined,
            ..self
        }
        .held()
    }

    /// This look, drawn over other parts of the same widget, faded by
    /// `opacity` as one with them over `backdrop`, the opaque colour under
    /// them all: each colour mixed towards the backdrop, its alpha kept, so
    /// that what is faded so under it shows through it as it does through
    /// the part at full strength. Where `opacity` is not below 1, the look
    /// as it is.
    pub(crate) fn faded_in_group(self, backdrop: Color, opacity: f32) -> Self {
        if !(opacity.is_finite() && opacity < 1.0) {
            return self;
        }
        let mixed = |color: Color| Color {
            a: color.a,
            ..faded_as_one(backdrop, backdrop, Color { a: 1.0, ..color }, opacity)
        };
        let (fill, ramp) = (self.fill, self.ramp.clone());
        let faded = self.faded_over(backdrop, opacity);
        Self {
            fill: fill.map(mixed),
            ramp: ramp.map(|ramp| ramp.mapped(mixed)),
            ..faded
        }
    }

    /// The line as stated, where the line iced's border draws is its
    /// stand-in.
    pub(super) fn whole_line(&self) -> Option<&Lines> {
        self.sides.as_ref().or(self.line.as_ref())
    }

    /// The sides of this look with its line mixed of `line`'s looks' lines,
    /// where one of them has sides of its own ([`Look::mixed`]).
    pub(super) fn mixed_sides(&self, line: &[(Self, f32)]) -> Option<Lines> {
        if line.iter().all(|(look, _)| look.sides.is_none()) {
            return None;
        }
        mix_lines(line, Look::whole_line).unwrap_or_else(|| self.sides.clone())
    }

    /// The gradient mixed of `fill`'s looks' fills ([`Look::mixed`]).
    pub(super) fn mixed_ramp(fill: &[(Self, f32)]) -> Option<Ramp> {
        let fills: Vec<_> = (fill.iter())
            .map(|(look, w)| (look.ramp.as_ref(), look.fill, *w))
            .collect();
        Ramp::mixed(&fills)
    }

    /// Whether the part, its corners of `radii`, is drawn as cells
    /// ([`paint_formed`]): its scale is stated and iced's quad has no form
    /// for it. A line of its own on each side that has a stand-in keeps it
    /// under Qt's raster rule, whose pen [`super::qt_line`] draws.
    pub(super) fn is_formed(&self, radii: [f32; 4]) -> bool {
        crate::scale::stated().is_some()
            && (self.ramp.is_some()
                || (self.continuous && radii.iter().any(|radius| *radius > 0.0))
                || (self.sides.is_some() && (self.line.is_none() || !crate::scale::qt_raster())))
    }
}

/// `filled` in physical pixels at `scale`, its corners `radii` less by the
/// wider of the two `insets` (top, right, bottom, left) each joins.
fn shape_in(
    filled: Rectangle,
    radii: [f32; 4],
    insets: [f32; 4],
    continuous: bool,
    scale: f32,
) -> Shape {
    let [top, right, bottom, left] = insets;
    let [top_left, top_right, bottom_right, bottom_left] = radii;
    let less = |radius: f32, a: f32, b: f32| (radius - a.max(b)).max(0.0);
    let corners = [
        less(top_left, left, top),
        less(top_right, top, right),
        less(bottom_right, right, bottom),
        less(bottom_left, bottom, left),
    ];
    Shape {
        continuous,
        ..physical(filled, corners, scale)
    }
}

/// `ramp` along its line through the middle of the box `of`, as long as
/// CSS's for its angle (CSS Images Module Level 3, §3.1.1).
fn shade(ramp: &Ramp, of: &Shape) -> Shade {
    let (width, height) = (of.right - of.left, of.bottom - of.top);
    let (sin, cos) = f64::from(ramp.angle()).to_radians().sin_cos();
    let half = ((width * sin).abs() + (height * cos).abs()) / 2.0;
    let middle = [(of.left + of.right) / 2.0, (of.top + of.bottom) / 2.0];
    Shade::Ramp {
        from: [middle[0] - sin * half, middle[1] + cos * half],
        to: [middle[0] + sin * half, middle[1] - cos * half],
        stops: (ramp.stops().iter())
            .map(|(offset, color)| (f64::from(*offset), rgba(*color)))
            .collect(),
    }
}

/// Draws `look` on `bounds`, its corners of `radii`, as cells on whole
/// physical pixels, its box and its line's widths whole pixels too where no
/// raster rule holds ([`super::pixels`]): its outer shadows `outer`, its
/// fill and its line as one picture, and between the two its inner shadows
/// `inner` where it has any. A fill in a gradient that runs neither straight
/// across nor straight down is iced's own quad under them, its corners
/// circular.
/// `false`, drawing nothing, where the cells cannot be laid
/// ([`shadow::TooLarge`]).
pub(super) fn paint_formed<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radii: [f32; 4],
    look: &Look,
    (inner, outer): (&[ShadowLayer], &[ShadowLayer]),
    scale: f32,
) -> bool {
    let continuous = look.continuous;
    let bounds = whole_box(bounds);
    let mut insets = match &look.sides {
        Some(sides) => {
            let (widths, colors, align) = sides_of(sides);
            let mut insets = widths.map(|width| under_line(width, align, look.inset));
            for (inset, color) in insets.iter_mut().zip(colors) {
                if color.is_none() {
                    *inset = 0.0;
                }
            }
            insets
        }
        None => look.fill_insets(),
    };
    if let Some(line) = look.whole_line() {
        // The fill ends where it does under the line as it is drawn.
        for (inset, width) in insets.iter_mut().zip(sides_of(line).0) {
            if width > 0.0 {
                *inset *= whole_length(width) / width;
            }
        }
    }
    let filled = grown(bounds, insets.map(|inset| -inset));
    let fill = look.fill.filter(|_| look.draws_fill()).map(|flat| {
        let shape = shape_in(filled, radii, insets, continuous, scale);
        let shade = match &look.ramp {
            Some(ramp) => shade(ramp, &shape),
            None => Shade::Flat(rgba(flat)),
        };
        (on_item(filled, shape, scale), shade)
    });
    // How far in from each edge the line as it is drawn reaches.
    let mut insets = [0.0; 4];
    let line = look.whole_line().map(|line| {
        let (widths, colors, _) = sides_of(line);
        let mut sides = [[0.0; 4]; 4];
        let each = sides.iter_mut().zip(&mut insets).zip(widths).zip(colors);
        for (((side, inset), width), color) in each {
            if let Some(color) = color.filter(|_| width > 0.0) {
                let (width, share) = band(width, scale);
                *inset = whole_length(width);
                *side = rgba(color.scale_alpha(share));
            }
        }
        let hole = grown(bounds, insets.map(|inset| -inset));
        (
            shape_in(bounds, radii, [0.0; 4], continuous, scale),
            shape_in(hole, radii, insets, continuous, scale),
            sides,
        )
    });
    let as_one = look.as_one.map(f64::from);
    let formed = |fill, line| Formed { fill, line, as_one };
    let whole = [formed(fill, line)];
    let apart;
    let parts: &[Formed] = match &whole {
        [Formed { fill, line, .. }] if !inner.is_empty() => {
            apart = [formed(fill.clone(), None), formed(None, line.clone())];
            &apart
        }
        whole => whole,
    };
    let (s, moved) = (device_scale(scale), crate::scale::scrolled());
    let mut pictures: [Vec<([i32; 4], Color)>; 2] = [Vec::new(), Vec::new()];
    let mut by_iced = None;
    for (part, picture) in parts.iter().zip(&mut pictures) {
        let cut = cut_cells(scale);
        let mut lay =
            |part: Formed| shadow::draw_formed(part, |cells: &Cells| picture.extend(cut(cells)));
        if lay(part.clone()).is_ok() {
            continue;
        }
        // A slanting gradient is iced's own.
        let (Some(ramp), Some((shape, _))) = (&look.ramp, &part.fill) else {
            return false;
        };
        by_iced = Some((ramp, shape.radii));
        if lay(formed(None, part.line.clone())).is_err() {
            return false;
        }
    }
    shadows_on(
        renderer,
        bounds,
        (radii, continuous),
        outer,
        over_shadows(look, scale),
    );
    if let Some((ramp, radii)) = by_iced {
        let [top_left, top_right, bottom_right, bottom_left] = radii.map(|r| (r / s) as f32);
        let border = Border {
            radius: Radius {
                top_left,
                top_right,
                bottom_right,
                bottom_left,
            },
            ..Border::default()
        };
        renderer.fill_quad(quad(filled, border), ramp.mapped(ink).background());
    }
    for (k, picture) in pictures.into_iter().enumerate() {
        for (edges, color) in picture {
            renderer.fill_quad(
                quad(on_device(edges, s, moved), Border::default()),
                ink(color),
            );
        }
        if k == 0 {
            // Between the fill and the line, where the part has any.
            let (within, corners) = inside_line(bounds, radii, insets);
            let over = Over::default();
            shadows_on(renderer, within, (corners, continuous), inner, over);
        }
    }
    true
}

/// What a part drawn by [`paint_formed`] lays over its outer shadows on the
/// pixels its edge crosses: its fill under its line, one colour on each
/// pixel, or the line alone where the fill ends inside it; of a line with
/// sides of its own the one that stands for them.
fn over_shadows(look: &Look, scale: f32) -> Over {
    let fill = look.fill.filter(|_| look.draws_fill());
    let laid = laid_over(look, fill, false, scale);
    match laid {
        Over {
            fill: Some((fill, inset)),
            line: Some(line),
        } if inset <= 0.0 => Over {
            fill: Some((line + fill * (1.0 - line), 0.0)),
            line: None,
        },
        laid => laid,
    }
}

#[cfg(test)]
mod tests;
