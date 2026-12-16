//! The part painter (spec I1): a part's shadows, fill, stroke and corners as
//! the theme states them, drawn with plain quads, and [`part_box`], which
//! draws them under its content.

use std::sync::Arc;

use iced_core::border::Radius;
use iced_core::layout::{self, Layout};
use iced_core::renderer::Quad;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Background, Border, Clipboard, Color, Element, Event, Length, Point, Rectangle, Shell, Size,
    Theme, Vector, mouse, overlay, renderer,
};
use native_theme::{
    CornerRadius, IndicatorFill, IndicatorPass, Paint, PartStated, PartStyle, ShadowLayer, Stroke,
    TextStyle, WidgetState,
};

use crate::fade::{looks, mix_colors};
use crate::mapping::borders::{corner_radii, line_align};
use crate::shadow::{self, Cells, Shape};
use crate::toolkit::styles::{Line, faded_as_one};
use crate::{LineAlign, Mapped, Unmapped, fill_of, text_color_of, to_color};

/// What [`paint_part`] draws of a part, read from its style
/// ([`Look::of`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Look {
    /// The fill; `None` where the part states none.
    fill: Option<Color>,
    /// The corners' radii, top left, top right, bottom right, bottom left.
    radii: [f32; 4],
    /// The stroke; `None` where there is none to draw.
    line: Option<Lines>,
    /// The shadows, front to back.
    shadows: Arc<[ShadowLayer]>,
    /// The colour of the content's text; `None` where the part states none.
    text: Option<Color>,
    /// The stroke's colour is the one iced is handed, already laid over the
    /// fill ([`Look::of_style`]), so it is not laid over it again.
    given: bool,
    fill_end: FillEnd,
}

/// Where a look's fill ends under a line of one width all round.
#[derive(Clone, Copy, Debug, PartialEq)]
enum FillEnd {
    /// Under the whole of an opaque line; at a translucent one's inner
    /// edge, the line drawn in the colour it shows over the fill.
    Line,
    /// At a translucent line's middle, the line laid over what is drawn
    /// ([`Look::filled_from_line_middle`]).
    Middle,
    /// This far in from the part's edge, the line laid over what is drawn
    /// ([`Look::of_indicator`]).
    Within(f32),
}

/// A part's stroke as the painter draws it.
#[derive(Clone, Debug, PartialEq)]
enum Lines {
    /// One width and one colour all round.
    Uniform {
        width: f32,
        color: Color,
        align: LineAlign,
    },
    /// Each side its own: top, right, bottom, left; a side of no width or
    /// no colour is not drawn.
    Sides {
        widths: [f32; 4],
        colors: [Option<Color>; 4],
        align: LineAlign,
    },
}

impl Look {
    /// The look of `part`, the part at `home`, whose content's text is
    /// `text`. No line fails it (spec I1, I2, C10): a per-side stroke that
    /// [`Stroke::prevailing`] does not reduce and whose drawn side meets a
    /// rounded corner is drawn as no line, the fill, the corners and the
    /// shadows kept, as `styles::*` draw one their border cannot hold.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] at `home` where the part states a value the painter
    /// cannot draw: a fill of gradients alone, a stroke whose side is
    /// painted in layers, a radius of a kind iced has no form for, a shadow
    /// whose numbers are not finite, a negative blur, or an opacity other
    /// than 1, which iced cannot lay over a group of quads.
    pub(crate) fn of(
        part: &PartStyle,
        home: &'static str,
        text: Option<&TextStyle>,
    ) -> Mapped<Self> {
        if part.stated.contains(PartStated::OPACITY) && part.opacity != 1.0 {
            return Err(Unmapped(home));
        }
        let radii = if part.stated.contains(PartStated::CORNERS) {
            let r = corner_radii(&part.corners, home)?;
            [r.top_left, r.top_right, r.bottom_right, r.bottom_left]
        } else {
            [0.0; 4]
        };
        let line = if part.stated.contains(PartStated::STROKE) {
            lines(&part.stroke.prevailing(), radii, home)?
        } else {
            None
        };
        Ok(Self {
            fill: fill_of(part, home)?,
            radii,
            line,
            shadows: shadows_of(part, home)?,
            text: text.and_then(text_color_of),
            given: false,
            fill_end: FillEnd::Line,
        })
    }

    /// The look filled under a translucent line from the line's middle on,
    /// as Breeze fills a scroll bar's handle on the rectangle its pen
    /// strokes, half a pen in (`strokedRect`): the line's outer half lies
    /// over what is under the part, its inner half over the fill, and at a
    /// scale where the middle falls inside a device pixel that pixel holds
    /// the fill by its share (kde-more.md K172: #b8baba at scale 1, light).
    pub(crate) fn filled_from_line_middle(mut self) -> Self {
        self.fill_end = FillEnd::Middle;
        self
    }

    /// The look as an indicator's pass draws it
    /// ([`native_theme::indicator_passes`]): the line inside the part's
    /// edge whatever its alignment, which says where the fill ends: under
    /// the whole line at `Inside`, at its centre line at `Center`, at its
    /// inner edge at `Outside`. A line whose sides differ, which no preset
    /// gives an indicator, lies on the fill whole.
    fn of_indicator(mut self) -> Self {
        let inset = match &mut self.line {
            Some(Lines::Uniform { width, align, .. }) => {
                outward(*width, std::mem::replace(align, LineAlign::Inside))
            }
            Some(Lines::Sides { align, .. }) => {
                *align = LineAlign::Inside;
                0.0
            }
            None => 0.0,
        };
        self.fill_end = FillEnd::Within(inset);
        self
    }

    /// The look of a style function's answer: its fill `background`, its
    /// `border` as iced draws it, inside the bounds in the colour iced is
    /// handed, and `shadows` under it (none where empty). A gradient fill,
    /// which no style function of the crate gives, is drawn as none.
    pub(crate) fn of_style(
        background: Option<Background>,
        border: Border,
        shadows: Arc<[ShadowLayer]>,
    ) -> Self {
        let r = border.radius;
        let line = (border.width.is_finite() && border.width > 0.0).then_some(Lines::Uniform {
            width: border.width,
            color: border.color,
            align: LineAlign::Inside,
        });
        Self {
            fill: match background {
                Some(Background::Color(color)) => Some(color),
                Some(Background::Gradient(_)) | None => None,
            },
            radii: [r.top_left, r.top_right, r.bottom_right, r.bottom_left],
            line,
            shadows,
            text: None,
            given: true,
            fill_end: FillEnd::Line,
        }
    }

    /// The fill; `None` where the part states none.
    pub(crate) fn fill(&self) -> Option<Color> {
        self.fill
    }

    /// The look's line and corners as iced's border: a line of one width
    /// and colour all round, as [`Self::of_style`]'s is; none for another.
    pub(crate) fn border(&self) -> Border {
        let (width, color) = match &self.line {
            Some(Lines::Uniform { width, color, .. }) => (*width, *color),
            Some(Lines::Sides { .. }) | None => (0.0, Color::TRANSPARENT),
        };
        let [top_left, top_right, bottom_right, bottom_left] = self.radii;
        Border {
            color,
            width,
            radius: Radius {
                top_left,
                top_right,
                bottom_right,
                bottom_left,
            },
        }
    }

    /// This look, the part's at the state it is in, with its fill the sum
    /// of `fill`'s looks' fills and its line the sum of `line`'s looks'
    /// lines, each by its weight (the shared specification's §2.5, R13; the
    /// states and weights [`native_theme::fade_states`] gives): a colour by
    /// the premultiplied colour mix, a width linearly, a line side by side;
    /// a look with no fill, or no line on a side, counts as the others' at
    /// alpha 0, a line at their width. Lines of different alignments are
    /// this look's at once. Everything else is this look's.
    pub(crate) fn mixed(self, fill: &[(Self, f32)], line: &[(Self, f32)]) -> Self {
        let fills: Vec<(Option<Color>, f32)> =
            fill.iter().map(|(look, w)| (look.fill, *w)).collect();
        let fill = mix_colors(&fills);
        let line = mix_lines(line).unwrap_or_else(|| self.line.clone());
        Self { fill, line, ..self }
    }

    /// Whether a shadow is drawn.
    #[cfg(test)]
    pub(crate) fn draws_shadow(&self) -> bool {
        !self.shadows.is_empty()
    }

    /// Whether the look holds a shadow.
    #[cfg(feature = "iced_aw")]
    pub(crate) fn has_shadows(&self) -> bool {
        !self.shadows.is_empty()
    }

    /// Whether a line is drawn: none where the part states none, one of no
    /// width, or one [`Look::of`] draws as none.
    pub(crate) fn draws_line(&self) -> bool {
        self.line.is_some()
    }

    /// The widest side of the line drawn; 0 where none is.
    pub(crate) fn line_width(&self) -> f32 {
        match &self.line {
            Some(Lines::Uniform { width, .. }) => *width,
            Some(Lines::Sides { widths, colors, .. }) => widths
                .iter()
                .zip(colors)
                .filter(|(_, color)| color.is_some())
                .map(|(width, _)| *width)
                .fold(0.0, f32::max),
            None => 0.0,
        }
    }

    /// The width of the line drawn on each side, top, right, bottom, left;
    /// 0 on a side none is drawn on.
    pub(crate) fn line_sides(&self) -> [f32; 4] {
        match &self.line {
            Some(Lines::Uniform { width, .. }) => [*width; 4],
            Some(Lines::Sides { widths, colors, .. }) => {
                let mut sides = *widths;
                for (side, color) in sides.iter_mut().zip(colors) {
                    if color.is_none() {
                        *side = 0.0;
                    }
                }
                sides
            }
            None => [0.0; 4],
        }
    }

    /// This look on corners of `radii`, top left, top right, bottom right,
    /// bottom left, in place of the part's; a line of one side that meets a
    /// corner rounded so is drawn as none, as [`Look::of`] draws it.
    pub(crate) fn with_radii(self, radii: [f32; 4]) -> Self {
        let line = match self.line {
            Some(Lines::Sides {
                widths,
                colors,
                align,
            }) => {
                let drawn = |i: usize| {
                    widths.get(i).is_some_and(|w| *w > 0.0)
                        && colors.get(i).is_some_and(Option::is_some)
                };
                let meets = [(3, 0), (0, 1), (1, 2), (2, 3)];
                let cut = radii.iter().zip(meets).any(|(radius, (before, after))| {
                    *radius > 0.0 && (drawn(before) || drawn(after))
                });
                (!cut).then_some(Lines::Sides {
                    widths,
                    colors,
                    align,
                })
            }
            line => line,
        };
        Self {
            radii,
            line,
            ..self
        }
    }

    /// The corners' radii, top left, top right, bottom right, bottom left.
    pub(crate) fn radii(&self) -> [f32; 4] {
        self.radii
    }

    /// The top left corner's radius.
    pub(crate) fn radius(&self) -> f32 {
        let [top_left, ..] = self.radii;
        top_left
    }

    /// This look faded by `opacity` as one with the widget it is part of
    /// over `backdrop`, the opaque colour under the widget: the fill mixed
    /// towards the backdrop, the stroke over that fill and then mixed, each
    /// shadow's alpha multiplied (`faded_as_one`). Where `opacity` is 1 or
    /// not a number, the look as it is.
    pub(crate) fn faded_over(self, backdrop: Color, opacity: f32) -> Self {
        if !(opacity.is_finite() && opacity < 1.0) {
            return self;
        }
        let fade = |under: Color, color: Color| faded_as_one(backdrop, under, color, opacity);
        let fill = self.fill.map(|fill| fade(backdrop, fill));
        let under = fill.unwrap_or(backdrop);
        let line = self.line.map(|line| match line {
            Lines::Uniform {
                width,
                color,
                align,
            } => Lines::Uniform {
                width,
                color: fade(under, color),
                align,
            },
            Lines::Sides {
                widths,
                colors,
                align,
            } => Lines::Sides {
                widths,
                colors: colors.map(|color| color.map(|color| fade(under, color))),
                align,
            },
        });
        let shadows = self
            .shadows
            .iter()
            .map(|layer| {
                let mut layer = *layer;
                layer.color.a *= opacity;
                layer
            })
            .collect();
        Self {
            fill,
            line,
            shadows,
            text: self.text.map(|text| fade(under, text)),
            given: true,
            ..self
        }
    }
}

/// A line's width and colour on each side, top, right, bottom, left (a side
/// drawn where both hold), and its alignment.
fn sides_of(line: &Lines) -> ([f32; 4], [Option<Color>; 4], LineAlign) {
    match line {
        Lines::Uniform {
            width,
            color,
            align,
        } => ([*width; 4], [Some(*color); 4], *align),
        Lines::Sides {
            widths,
            colors,
            align,
        } => (*widths, *colors, *align),
    }
}

/// The lines of `looks` summed side by side, each by its weight
/// ([`Look::mixed`]): `Some(None)` where no look draws a line, `None` where
/// two drawn lines differ in alignment.
fn mix_lines(looks: &[(Look, f32)]) -> Option<Option<Lines>> {
    let lines: Vec<(Option<_>, f32)> = looks
        .iter()
        .map(|(look, w)| (look.line.as_ref().map(sides_of), *w))
        .collect();
    let mut aligns = lines
        .iter()
        .filter_map(|(sides, _)| sides.as_ref().map(|(_, _, align)| *align));
    let Some(align) = aligns.next() else {
        return Some(None);
    };
    if aligns.any(|other| other != align) {
        return None;
    }
    let mut widths = [0.0; 4];
    let mut colors = [None; 4];
    for (k, (width_k, color_k)) in widths.iter_mut().zip(colors.iter_mut()).enumerate() {
        let side: Vec<(Option<(f32, Color)>, f32)> = lines
            .iter()
            .map(|(sides, w)| {
                let drawn = sides.as_ref().and_then(|(widths, colors, _)| {
                    let width = widths.get(k).filter(|width| **width > 0.0)?;
                    Some((*width, colors.get(k).copied().flatten()?))
                });
                (drawn, *w)
            })
            .collect();
        let (sum, weight) = side
            .iter()
            .filter_map(|(drawn, w)| drawn.map(|(width, _)| (width * w, *w)))
            .fold((0.0, 0.0), |(sum, all), (width, w)| (sum + width, all + w));
        if weight > 0.0 {
            *width_k = sum / weight;
            let side: Vec<_> = side
                .iter()
                .map(|(drawn, w)| (drawn.map(|(_, color)| color), *w))
                .collect();
            *color_k = mix_colors(&side);
        }
    }
    let [first, ..] = widths;
    let [color, ..] = colors;
    let uniform =
        widths.iter().all(|width| *width == first) && colors.iter().all(|other| *other == color);
    Some(match color {
        Some(color) if uniform && first > 0.0 => Some(Lines::Uniform {
            width: first,
            color,
            align,
        }),
        _ if colors.iter().all(Option::is_none) => None,
        _ => Some(Lines::Sides {
            widths,
            colors,
            align,
        }),
    })
}

/// The shadows `part` states, front to back; none where it states none.
///
/// # Errors
///
/// [`Unmapped`] at `home` where a layer is not one the painter draws: a
/// number not finite, a negative blur, a colour channel outside 0 to 1;
/// or where the layers' cells, with the tables of the corners the part
/// states, would take more than the shadow cache's bound (8 MiB) at scale
/// 1 at some size of the box ([`shadow::fits`]); a radius of a kind iced
/// has no form for.
pub(crate) fn shadows_of(part: &PartStyle, home: &'static str) -> Mapped<Arc<[ShadowLayer]>> {
    match &part.shadows {
        Some(layers) if part.stated.contains(PartStated::SHADOWS) => {
            let radii = if !part.stated.contains(PartStated::CORNERS) {
                [0.0; 4]
            } else if part.corners.radius == CornerRadius::Pill {
                [f64::INFINITY; 4]
            } else {
                let r = corner_radii(&part.corners, home)?;
                [r.top_left, r.top_right, r.bottom_right, r.bottom_left]
                    .map(|r| f64::from(r.max(0.0)))
            };
            if layers.iter().all(drawable) && shadow::fits(&physical_layers(layers, 1.0), radii) {
                Ok(Arc::clone(layers))
            } else {
                Err(Unmapped(home))
            }
        }
        _ => Ok(Arc::from([])),
    }
}

/// Whether the painter draws `layer`: its numbers finite, its blur not
/// negative and its colour's channels within 0 to 1.
fn drawable(layer: &ShadowLayer) -> bool {
    let c = layer.color;
    [layer.offset_x, layer.offset_y, layer.blur, layer.spread]
        .iter()
        .all(|v| v.is_finite())
        && layer.blur >= 0.0
        && [c.r, c.g, c.b, c.a]
            .iter()
            .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
}

/// `stroke`, as [`Stroke::prevailing`] reduces it, as the painter draws it
/// on corners of `radii`; none where a drawn side of a per-side stroke
/// meets a rounded corner.
fn lines(stroke: &Stroke, radii: [f32; 4], home: &'static str) -> Mapped<Option<Lines>> {
    match stroke {
        Stroke::None => Ok(None),
        Stroke::Uniform {
            width,
            color,
            align,
        } => {
            if !width.is_finite() || *width < 0.0 {
                return Err(Unmapped(home));
            }
            if *width == 0.0 {
                return Ok(None);
            }
            Ok(Some(Lines::Uniform {
                width: *width,
                color: to_color(*color),
                align: line_align(*align, home)?,
            }))
        }
        Stroke::Complex(sides) => {
            let sides_in_order = [&sides.top, &sides.right, &sides.bottom, &sides.left];
            let mut widths = [0.0_f32; 4];
            let mut colors = [None; 4];
            for ((width, color), side) in widths.iter_mut().zip(&mut colors).zip(sides_in_order) {
                if !side.width.is_finite() || side.width < 0.0 {
                    return Err(Unmapped(home));
                }
                if side.width == 0.0 {
                    continue;
                }
                match side.paint {
                    Paint::Solid(c) => *color = Some(to_color(c)),
                    Paint::None => {}
                    _ => return Err(Unmapped(home)),
                }
                *width = side.width;
            }
            // Each corner, top left clockwise, meets the side before it and
            // the side after it: a drawn side ends square, so it meets no
            // rounded corner.
            let drawn = |i: usize| {
                widths.get(i).is_some_and(|w| *w > 0.0)
                    && colors.get(i).is_some_and(Option::is_some)
            };
            let meets = [(3, 0), (0, 1), (1, 2), (2, 3)];
            for (radius, (before, after)) in radii.iter().zip(meets) {
                if *radius > 0.0 && (drawn(before) || drawn(after)) {
                    return Ok(None);
                }
            }
            Ok(Some(Lines::Sides {
                widths,
                colors,
                align: line_align(sides.align, home)?,
            }))
        }
    }
}

/// How far a stroke of `width` aligned `align` lies outside the part's
/// edge.
fn outward(width: f32, align: LineAlign) -> f32 {
    match align {
        LineAlign::Inside => 0.0,
        LineAlign::Center => width / 2.0,
        LineAlign::Outside => width,
    }
}

/// `bounds` grown by `top`, `right`, `bottom` and `left` (shrunk where
/// negative).
fn grown(bounds: Rectangle, [top, right, bottom, left]: [f32; 4]) -> Rectangle {
    Rectangle {
        x: bounds.x - left,
        y: bounds.y - top,
        width: (bounds.width + left + right).max(0.0),
        height: (bounds.height + top + bottom).max(0.0),
    }
}

/// `radii` grown by `by` (shrunk where negative), a radius of 0 kept
/// square and none below 0.
fn radii_grown(radii: [f32; 4], by: f32) -> Radius {
    let [top_left, top_right, bottom_right, bottom_left] =
        radii.map(|r| if r > 0.0 { (r + by).max(0.0) } else { 0.0 });
    Radius {
        top_left,
        top_right,
        bottom_right,
        bottom_left,
    }
}

/// A quad of `bounds` with `border`, not snapped, so it lies where the
/// shadows were computed.
fn quad(bounds: Rectangle, border: Border) -> Quad {
    Quad {
        bounds,
        border,
        snap: false,
        ..Quad::default()
    }
}

/// Draws `look` on `bounds` at the scale [`crate::scale::current`] gives:
/// the outer shadows, the fill, the inner shadows, the stroke.
pub(crate) fn paint_part<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    look: &Look,
) {
    // Each radius as iced draws it, held to half the shorter side, so the
    // shadows' cut-out follows the drawn fill.
    let half = bounds.width.min(bounds.height).max(0.0) / 2.0;
    let radii = look.radii.map(|r| r.min(half).max(0.0));
    let fill = look.fill.filter(|fill| fill.a > 0.0);
    let scale = crate::scale::current();
    let under = Under {
        radii,
        scale,
        fill: fill.map(|fill| fill.a),
    };
    let (inner, outer): (Vec<ShadowLayer>, Vec<ShadowLayer>) =
        look.shadows.iter().partition(|layer| layer.inset);
    let over_edge = Under {
        fill: edge_cover(look, fill, scale),
        ..under
    };
    shadows(renderer, bounds, &outer, over_edge);
    let background = |fill: Option<Color>| Background::Color(fill.unwrap_or(Color::TRANSPARENT));
    match &look.line {
        Some(Lines::Uniform {
            width,
            color,
            align,
        }) => {
            let out = outward(*width, *align);
            let band = Border {
                width: *width,
                color: *color,
                radius: radii_grown(radii, out),
            };
            let opaque = color.a >= 1.0 || fill.is_none();
            // How far in from the edge a fill ends that the line is laid over.
            let laid = match look.fill_end {
                FillEnd::Middle if !opaque => Some(width / 2.0 - out),
                FillEnd::Within(inset) if inset > 0.0 && fill.is_some() => Some(inset),
                _ => None,
            };
            if opaque && inner.is_empty() && laid.is_none() {
                renderer.fill_quad(quad(grown(bounds, [out; 4]), band), background(fill));
                return;
            }
            if let Some(fill) = fill {
                // A translucent line lies on no fill: the fill ends at the
                // band's inner edge and the line is drawn in the colour it
                // shows over the fill ([`Line::over`]), unless it is laid
                // over what is drawn.
                let inset = laid.unwrap_or(if opaque { 0.0 } else { width - out });
                let body = grown(bounds, [-inset; 4]);
                let border = Border {
                    radius: radii_grown(radii, -inset),
                    ..Border::default()
                };
                renderer.fill_quad(quad(body, border), fill);
            }
            shadows(renderer, bounds, &inner, under);
            let color = match fill {
                Some(fill) if !opaque && !look.given && laid.is_none() => Line {
                    color: *color,
                    align: *align,
                    drawn: true,
                }
                .over(fill),
                _ => *color,
            };
            renderer.fill_quad(
                quad(grown(bounds, [out; 4]), Border { color, ..band }),
                Color::TRANSPARENT,
            );
        }
        Some(Lines::Sides {
            widths,
            colors,
            align,
        }) => {
            if let Some(fill) = fill {
                let border = Border {
                    radius: radii_grown(radii, 0.0),
                    ..Border::default()
                };
                renderer.fill_quad(quad(bounds, border), fill);
            }
            shadows(renderer, bounds, &inner, under);
            sides(renderer, bounds, *widths, *colors, *align);
        }
        None => {
            if let Some(fill) = fill {
                let border = Border {
                    radius: radii_grown(radii, 0.0),
                    ..Border::default()
                };
                renderer.fill_quad(quad(bounds, border), fill);
            }
            shadows(renderer, bounds, &inner, under);
        }
    }
}

/// Draws the fill and the line of a check box's or a radio button's
/// indicator on `bounds` by `passes` ([`native_theme::indicator_passes`]),
/// `look` giving its look at any of their states and `now` the look of the
/// state it is in, whose corners and shadows it has: the first pass as a
/// part of its own ([`paint_part`]), each further one over what is drawn,
/// its fill and then its line, their alphas times its opacity. Every line
/// lies inside `bounds`, and the line's alignment says where the fills end
/// ([`Look::of_indicator`]).
pub(crate) fn paint_indicator<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    now: &Look,
    passes: &[IndicatorPass],
    look: impl Fn(WidgetState) -> Look,
) {
    let fill = |pass: &IndicatorPass| match &pass.fill {
        Some(IndicatorFill::Looks(states)) => looks(states, &look),
        _ => Vec::new(),
    };
    let mixed = |pass: &IndicatorPass| {
        now.clone()
            .mixed(&fill(pass), &looks(&pass.line, &look))
            .of_indicator()
    };
    let Some((first, over)) = passes.split_first() else {
        paint_part(renderer, bounds, &now.clone().of_indicator());
        return;
    };
    paint_part(renderer, bounds, &mixed(first));
    let half = bounds.width.min(bounds.height).max(0.0) / 2.0;
    let radii = now.radii.map(|r| r.min(half).max(0.0));
    for pass in over {
        let Look {
            fill,
            line,
            fill_end,
            ..
        } = mixed(pass);
        let inset = match fill_end {
            FillEnd::Within(inset) => inset,
            FillEnd::Line | FillEnd::Middle => 0.0,
        };
        let fill = match &pass.fill {
            Some(IndicatorFill::LineColor { states, alpha }) => {
                // A line whose sides differ has no one colour to lay.
                let colors: Vec<_> = looks(states, &look)
                    .into_iter()
                    .map(|(look, w)| match look.line {
                        Some(Lines::Uniform { color, .. }) => (Some(color), w),
                        Some(Lines::Sides { .. }) | None => (None, w),
                    })
                    .collect();
                mix_colors(&colors).map(|color| color.scale_alpha(*alpha))
            }
            _ => fill,
        };
        if let Some(fill) = fill {
            let border = Border {
                radius: radii_grown(radii, -inset),
                ..Border::default()
            };
            renderer.fill_quad(
                quad(grown(bounds, [-inset; 4]), border),
                fill.scale_alpha(pass.opacity),
            );
        }
        match line {
            Some(Lines::Uniform { width, color, .. }) => {
                let border = Border {
                    width,
                    color: color.scale_alpha(pass.opacity),
                    radius: radii_grown(radii, 0.0),
                };
                renderer.fill_quad(quad(bounds, border), Color::TRANSPARENT);
            }
            Some(Lines::Sides {
                widths,
                colors,
                align,
            }) => {
                let colors = colors.map(|color| color.map(|c| c.scale_alpha(pass.opacity)));
                sides(renderer, bounds, widths, colors, align);
            }
            None => {}
        }
    }
}

/// The alpha of what [`paint_part`] lays over the share of an edge pixel
/// that the box `look` covers, which the outer shadows' edge cells are cut
/// by (S §4: everything drawn there, composited): the fill's `f`, and,
/// where a uniform line's band inside the box is at least one physical
/// pixel wide at `scale` and so covers that share whole, the line's `σ`
/// over it, `1 − (1 − f)(1 − σ)`, the line's alone without a fill. A
/// translucent line on a fill lies on no fill ([`Line::over`]): there the
/// line's alone too. `None` where nothing is laid over the share.
fn edge_cover(look: &Look, fill: Option<Color>, scale: f32) -> Option<f32> {
    let Some(Lines::Uniform {
        width,
        color,
        align,
    }) = &look.line
    else {
        return fill.map(|fill| fill.a);
    };
    let inside = (width - outward(*width, *align)) * scale;
    if inside.is_nan() || inside < 1.0 {
        return fill.map(|fill| fill.a);
    }
    Some(match fill {
        Some(fill) if color.a < 1.0 && !look.given => {
            Line {
                color: *color,
                align: *align,
                drawn: true,
            }
            .over(fill)
            .a
        }
        Some(_) if color.a < 1.0 => color.a,
        Some(fill) => 1.0 - (1.0 - fill.a) * (1.0 - color.a),
        None => color.a,
    })
}

/// One quad for each side of `widths` drawn in `colors`, top, right,
/// bottom, left, aligned `align`: the top and bottom bands across the
/// whole width, the left and right between them, so no two overlap.
fn sides<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    widths: [f32; 4],
    colors: [Option<Color>; 4],
    align: LineAlign,
) {
    let outer = grown(bounds, widths.map(|w| outward(w, align)));
    let [top, right, bottom, left] = widths;
    let inner = grown(outer, [-top, -right, -bottom, -left]);
    let bands = [
        Rectangle {
            x: outer.x,
            y: outer.y,
            width: outer.width,
            height: top,
        },
        Rectangle {
            x: inner.x + inner.width,
            y: inner.y,
            width: right,
            height: inner.height,
        },
        Rectangle {
            x: outer.x,
            y: inner.y + inner.height,
            width: outer.width,
            height: bottom,
        },
        Rectangle {
            x: outer.x,
            y: inner.y,
            width: left,
            height: inner.height,
        },
    ];
    for ((band, width), color) in bands.into_iter().zip(widths).zip(colors) {
        if let Some(color) = color.filter(|_| width > 0.0) {
            renderer.fill_quad(quad(band, Border::default()), color);
        }
    }
}

/// `layers` in physical pixels at `scale`, as the shadow module takes them.
fn physical_layers(layers: &[ShadowLayer], scale: f64) -> Vec<shadow::Layer> {
    let physical = |v: f32| f64::from(v) * scale;
    layers
        .iter()
        .map(|layer| shadow::Layer {
            offset_x: physical(layer.offset_x),
            offset_y: physical(layer.offset_y),
            blur: physical(layer.blur),
            spread: physical(layer.spread),
            color: [layer.color.r, layer.color.g, layer.color.b, layer.color.a].map(f64::from),
            inset: layer.inset,
        })
        .collect()
}

/// Where [`paint_part`] may draw `look` on `bounds`: the box, grown by the
/// stroke beyond its edge and by each outer shadow's offset, spread and
/// blur's reach, and a pixel more for the cells' rounding.
fn painted_bounds(bounds: Rectangle, look: &Look) -> Rectangle {
    let stroke = match &look.line {
        Some(Lines::Uniform { width, align, .. }) => outward(*width, *align),
        Some(Lines::Sides { widths, align, .. }) => widths
            .iter()
            .map(|width| outward(*width, *align))
            .fold(0.0, f32::max),
        None => 0.0,
    };
    let shadow = look
        .shadows
        .iter()
        .filter(|layer| !layer.inset)
        .map(|layer| {
            let blur = (shadow::REACH * f64::from(layer.blur) / 2.0) as f32;
            layer.offset_x.abs().max(layer.offset_y.abs()) + layer.spread.max(0.0) + blur + 1.0
        })
        .fold(0.0, f32::max);
    grown(bounds, [stroke.max(shadow); 4])
}

/// What the shadows of a box are drawn with besides their layers.
#[derive(Clone, Copy, Debug)]
struct Under {
    /// The box's corners, as iced draws them.
    radii: [f32; 4],
    /// Physical pixels per logical pixel.
    scale: f32,
    /// The alpha of the box's fill; `None` where it has none.
    fill: Option<f32>,
}

/// The shadows `layers` of the box `bounds` as `under` gives it, each
/// rectangle of cells one quad on whole physical pixels. A shadow whose
/// cells would take more than the cache's bound is not drawn
/// ([`shadow::TooLarge`]); [`shadows_of`] refuses a theme's that does at
/// every size of the box at scale 1, so only a larger scale reaches it.
fn shadows<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    layers: &[ShadowLayer],
    under: Under,
) {
    if layers.is_empty() {
        return;
    }
    let Under { radii, scale, fill } = under;
    let s = f64::from(scale);
    let physical = |v: f32| f64::from(v) * s;
    let part = Shape {
        left: physical(bounds.x),
        top: physical(bounds.y),
        right: (f64::from(bounds.x) + f64::from(bounds.width)) * s,
        bottom: (f64::from(bounds.y) + f64::from(bounds.height)) * s,
        radii: radii.map(physical),
    };
    let layers = physical_layers(layers, s);
    let logical = |v: i32| v as f32 / scale;
    let fill = fill.map(f64::from);
    let _not_drawn = shadow::draw(&part, &layers, fill, |cells: &Cells| {
        let [r, g, b, a] = cells.rgba;
        renderer.fill_quad(
            Quad {
                bounds: Rectangle::new(
                    Point::new(logical(cells.x), logical(cells.y)),
                    Size::new(logical(cells.width), logical(cells.height)),
                ),
                snap: true,
                ..Quad::default()
            },
            Color::from_rgba8(r, g, b, f32::from(a) / 255.0),
        );
    });
}

/// `content` on `part`'s box: the part's shadows, fill, stroke and corners
/// drawn under it, as the theme states them, and its text in the colour
/// `text` states (iced's own where it states none). The box is
/// `content`'s: pad `content` by the part's padding
/// ([`crate::padding_of`]) to keep it off the stroke.
///
/// Shadows are drawn on the window's physical pixels, which the painter
/// learns from [`crate::widgets::window_scale`]: wrap each window's `view`
/// in it. A part whose theme states no shadows draws none, as iced's
/// container. A shadow whose cells a larger scale brings past the
/// painter's cache of 8 MiB is not drawn. A per-side stroke that
/// [`Stroke::prevailing`] does not reduce and whose drawn side meets a
/// rounded corner draws no line; the fill, the corners and the shadows
/// stay.
///
/// # Errors
///
/// [`Unmapped`] at `home` where the part states a value the painter cannot
/// draw: a fill of gradients alone, a stroke whose side is painted in
/// layers, a radius of a kind iced has no form for, a shadow whose numbers are not finite or whose
/// blur is negative, shadows whose cells take more than the painter's
/// cache of 8 MiB at scale 1, or an opacity other than 1.
pub fn part_box<'a, Message, Renderer>(
    part: &PartStyle,
    home: &'static str,
    text: Option<&TextStyle>,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Ok(Element::new(PartBox {
        look: Look::of(part, home, text)?,
        content: content.into(),
    }))
}

/// The widget [`part_box`] returns.
struct PartBox<'a, Message, Renderer> {
    look: Look,
    content: Element<'a, Message, Theme, Renderer>,
}

impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer>
    for PartBox<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if viewport.intersects(&painted_bounds(bounds, &self.look)) {
            paint_part(renderer, bounds, &self.look);
        }
        let style = renderer::Style {
            text_color: self.look.text.unwrap_or(style.text_color),
        };
        self.content
            .as_widget()
            .draw(tree, renderer, theme, &style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.content.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests;
