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
use crate::opacity::ink;
use crate::scale::on_pixels;
use crate::shadow::{self, Cells, Shape};
use crate::toolkit::styles::{Line, composite_over, faded_as_one};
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
    pub(crate) text: Option<Color>,
    /// The stroke's colour is the one iced is handed, already laid over the
    /// fill ([`Look::of_style`]): a translucent one lies on no fill.
    given: bool,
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
    /// [`Stroke::prevailing`] does not reduce and that ends in a rounded
    /// corner, or runs round one of a part with no opaque fill, is drawn as
    /// no line, the fill, the corners and the shadows kept, as `styles::*`
    /// draw one their border cannot hold.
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
            lines(&part.stroke.prevailing(), home)?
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
        }
        .held())
    }

    /// This look without a per-side line its corners cannot hold: one that
    /// would end in a rounded corner or change there, and one round a corner
    /// of a part with no opaque fill, under which it is drawn
    /// ([`paint_part`]).
    fn held(self) -> Self {
        let held = match &self.line {
            Some(Lines::Sides { widths, colors, .. }) => {
                match round_sides(*widths, *colors, self.radii) {
                    RoundSides::Apart => true,
                    RoundSides::Round(_) => self.fill.is_some_and(|fill| fill.a == 1.0),
                    RoundSides::Cut => false,
                }
            }
            _ => true,
        };
        if held {
            self
        } else {
            Self { line: None, ..self }
        }
    }

    /// Whether the line runs all round, opaque, in the fill's own colour, as
    /// a selected row's: fill and line are then one shape on the part's box.
    /// Drawn apart, the pixels of a round corner that both cover in part
    /// would let what is under the part through.
    fn line_is_fill(&self) -> bool {
        matches!(
            &self.line,
            Some(Lines::Uniform { color, .. }) if color.a == 1.0 && self.fill == Some(*color)
        )
    }

    /// How far in from the part's edge its fill ends on each side, top,
    /// right, bottom, left: on a side with a line by the line's width and
    /// alignment ([`under_line`]), on the others at the edge. A line in the
    /// colour iced is handed holds the fill already: the fill runs under an
    /// opaque one and ends at a translucent one's inner edge.
    fn fill_insets(&self) -> [f32; 4] {
        match &self.line {
            Some(Lines::Uniform { width, color, .. }) if self.given => {
                [if color.a < 1.0 { *width } else { 0.0 }; 4]
            }
            Some(Lines::Uniform { align, .. } | Lines::Sides { align, .. }) => {
                self.line_sides().map(|width| under_line(width, *align))
            }
            None => [0.0; 4],
        }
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

    /// This look `share` of its size, for bounds as much smaller, the alpha
    /// of everything it draws times `share`: a radio button's dot while its
    /// check fades (K179).
    pub(crate) fn grown_to(self, share: f32) -> Self {
        let line = self.line.map(|line| match line {
            Lines::Uniform {
                width,
                color,
                align,
            } => Lines::Uniform {
                width: width * share,
                color: color.scale_alpha(share),
                align,
            },
            Lines::Sides {
                widths,
                colors,
                align,
            } => Lines::Sides {
                widths: widths.map(|width| width * share),
                colors: colors.map(|color| color.map(|color| color.scale_alpha(share))),
                align,
            },
        });
        let shadows = self
            .shadows
            .iter()
            .map(|layer| {
                let mut layer = *layer;
                layer.color.a *= share;
                layer
            })
            .collect();
        Self {
            fill: self.fill.map(|fill| fill.scale_alpha(share)),
            radii: self.radii.map(|radius| radius * share),
            line,
            shadows,
            ..self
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
    /// bottom left, in place of the part's; a per-side line they cannot hold
    /// is drawn as none, as [`Look::of`] draws it.
    pub(crate) fn with_radii(self, radii: [f32; 4]) -> Self {
        Self { radii, ..self }.held()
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

    /// This look with its fill, where it has one, composited over `under`,
    /// the opaque colour it lies on.
    pub(crate) fn filled_over(self, under: Color) -> Self {
        Self {
            fill: self.fill.map(|fill| composite_over(fill, under)),
            ..self
        }
    }

    /// This look faded by `opacity` as one with the widget it is part of
    /// over `backdrop`, the opaque colour under the widget: the fill mixed
    /// towards the backdrop, the stroke's colour too, its alpha kept, which
    /// over the faded fill and over the backdrop alike shows the stroke
    /// over what is under it, then mixed; each shadow's alpha multiplied
    /// (`faded_as_one`). Where `opacity` is 1 or not a number, the look as
    /// it is.
    pub(crate) fn faded_over(self, backdrop: Color, opacity: f32) -> Self {
        if !(opacity.is_finite() && opacity < 1.0) {
            return self;
        }
        let fade = |under: Color, color: Color| faded_as_one(backdrop, under, color, opacity);
        let fill = self.fill.map(|fill| fade(backdrop, fill));
        let under = fill.unwrap_or(backdrop);
        let stroke = |color: Color| Color {
            a: color.a,
            ..fade(backdrop, Color { a: 1.0, ..color })
        };
        let line = self.line.map(|line| match line {
            Lines::Uniform {
                width,
                color,
                align,
            } => Lines::Uniform {
                width,
                color: stroke(color),
                align,
            },
            Lines::Sides {
                widths,
                colors,
                align,
            } => Lines::Sides {
                widths,
                colors: colors.map(|color| color.map(stroke)),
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

/// The colour of every side `line` draws; `None` where two differ.
fn one_color(line: &Lines) -> Option<Color> {
    let (_, colors, _) = sides_of(line);
    let mut drawn = colors.into_iter().flatten();
    let first = drawn.next()?;
    drawn.all(|color| color == first).then_some(first)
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

/// How a per-side line runs at the rounded corners of its part
/// ([`round_sides`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum RoundSides {
    /// It meets none.
    Apart,
    /// Round each it meets, from one side on to the next, in one colour.
    Round(Color),
    /// It would have to end in one, or to change there.
    Cut,
}

/// How a line of `widths` and `colors` on each side, top, right, bottom,
/// left, runs at corners of `radii`, top left first. Each corner meets the
/// side before it and the side after it.
fn round_sides(widths: [f32; 4], colors: [Option<Color>; 4], radii: [f32; 4]) -> RoundSides {
    let [top, right, bottom, left] = widths;
    let [top_color, right_color, bottom_color, left_color] = colors;
    let side = |width: f32, color: Option<Color>| color.filter(|_| width > 0.0).map(|c| (width, c));
    let (top, right) = (side(top, top_color), side(right, right_color));
    let (bottom, left) = (side(bottom, bottom_color), side(left, left_color));
    let corners = [(left, top), (top, right), (right, bottom), (bottom, left)];
    let mut round = radii
        .into_iter()
        .zip(corners)
        .filter(|(radius, _)| *radius > 0.0)
        .map(|(_, sides)| sides)
        .filter(|sides| *sides != (None, None))
        .peekable();
    let Some((Some((_, color)), _)) = round.peek().copied() else {
        return if round.peek().is_none() {
            RoundSides::Apart
        } else {
            RoundSides::Cut
        };
    };
    let whole = round.all(|(before, after)| before.is_some() && before == after);
    let one = [top, right, bottom, left]
        .into_iter()
        .flatten()
        .all(|(_, other)| other == color);
    if whole && one {
        RoundSides::Round(color)
    } else {
        RoundSides::Cut
    }
}

/// `stroke`, as [`Stroke::prevailing`] reduces it, as the painter draws it.
fn lines(stroke: &Stroke, home: &'static str) -> Mapped<Option<Lines>> {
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
            Ok(Some(Lines::Sides {
                widths,
                colors,
                align: line_align(sides.align, home)?,
            }))
        }
    }
}

/// How far in from the part's edge a fill ends under a stroke of `width`
/// aligned `align`. The stroke itself lies inside the edge at every
/// alignment, which says how far the fill runs under it
/// (`docs/archive/v0.8.0-spec.md` §2, "Fill and stroke"): under the whole
/// stroke at `Inside`, to its centre line at `Center`, to its inner edge
/// at `Outside`.
fn under_line(width: f32, align: LineAlign) -> f32 {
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

/// Draws `look` on `bounds`, each side of it on the physical pixels
/// ([`on_pixels`]), at the scale [`crate::scale::current`] gives:
/// the outer shadows, the fill, the inner shadows, the stroke. Each colour
/// is multiplied by [`crate::opacity::current`] only as it is handed to the
/// renderer: the shapes, the way the line is drawn and the shadow's key in
/// the cache are the whole look's, so a fade computes no cells anew.
///
/// A line on some sides alone that runs round a corner is the part's whole
/// shape in the line's colour under the fill, the fill in by the line's
/// width on the sides that have one: iced's border runs round all four.
/// Below an opacity of 1, where its sides share one width, it is one quad
/// of fill and border, its band along a side with no line laid over in the
/// fill, so the line does not show through the fill.
pub(crate) fn paint_part<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    look: &Look,
) {
    paint_part_at(renderer, on_pixels(bounds), look);
}

/// [`paint_part`] on `bounds` wherever its sides lie: a part that grows or
/// shrinks from frame to frame.
pub(crate) fn paint_part_at<Renderer: iced_core::Renderer>(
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
    // An inner shadow lies between the fill and the line.
    let one_shape = inner.is_empty() && look.line_is_fill();
    let round = match &look.line {
        Some(Lines::Sides { widths, colors, .. }) => match round_sides(*widths, *colors, radii) {
            RoundSides::Round(color) => fill.map(|fill| (*widths, *colors, color, fill)),
            _ => None,
        },
        _ => None,
    };
    if let Some((widths, colors, color, fill)) = round {
        let bands = widths.map(|width| band(width, scale));
        let share = bands.iter().map(|(_, share)| *share).fold(1.0, f32::min);
        let line = composite_over(color.scale_alpha(share), fill);
        let mut drawn = [false; 4];
        for ((drawn, width), color) in drawn.iter_mut().zip(widths).zip(colors) {
            *drawn = width > 0.0 && color.is_some();
        }
        let fading = crate::opacity::current() < 1.0;
        if let Some(width) = one_quad(bands, drawn, radii).filter(|_| fading) {
            // Fill and line one quad while a fade draws them: each pixel is
            // laid over what is under the part once, so the line never shows
            // through the fill; only the band along a side without a line
            // has the line under its fill. Whole, the line's shape under the
            // fill gives the corners' measured pixels.
            let [top_left, top_right, bottom_right, bottom_left] = radii;
            let border = Border {
                width,
                color: ink(line),
                radius: Radius {
                    top_left,
                    top_right,
                    bottom_right,
                    bottom_left,
                },
            };
            renderer.fill_quad(quad(bounds, border), ink(fill));
            open_sides(renderer, bounds, width, drawn, fill);
            shadows(renderer, bounds, &inner, under);
            return;
        }
        body(renderer, bounds, radii, [0.0; 4], line);
        body(renderer, bounds, radii, bands.map(|(width, _)| width), fill);
        shadows(renderer, bounds, &inner, under);
        return;
    }
    if let Some(fill) = fill {
        let insets = if one_shape {
            [0.0; 4]
        } else {
            look.fill_insets()
        };
        body(renderer, bounds, radii, insets, fill);
    }
    shadows(renderer, bounds, &inner, under);
    if let Some(line) = look.line.as_ref().filter(|_| !one_shape) {
        stroke(renderer, bounds, radii, line, 1.0);
    }
}

/// The fill `fill` of a part on `bounds` with corners of `radii`, a shape
/// of its own that ends `insets` in from the part's edge (top, right,
/// bottom, left), each corner's radius less by the wider of the two sides
/// it joins; nothing where they leave no room.
fn body<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radii: [f32; 4],
    insets: [f32; 4],
    fill: Color,
) {
    let shape = grown(bounds, insets.map(|inset| -inset));
    if !(shape.width > 0.0 && shape.height > 0.0) {
        return;
    }
    let [top, right, bottom, left] = insets;
    let [top_left, top_right, bottom_right, bottom_left] = radii;
    let less = |radius: f32, a: f32, b: f32| (radius - a.max(b)).max(0.0);
    let border = Border {
        radius: Radius {
            top_left: less(top_left, left, top),
            top_right: less(top_right, top, right),
            bottom_right: less(bottom_right, right, bottom),
            bottom_left: less(bottom_left, bottom, left),
        },
        ..Border::default()
    };
    renderer.fill_quad(quad(shape, border), ink(fill));
}

/// The one width of the sides `drawn` of `bands` (top, right, bottom,
/// left), where they share it and every rounded corner of `radii` (top left
/// first) lies between two of them: the line is then a quad's own border
/// all round, its band along a side without a line laid over in the fill
/// ([`open_sides`]). `None` otherwise.
fn one_quad(bands: [(f32, f32); 4], drawn: [bool; 4], radii: [f32; 4]) -> Option<f32> {
    let mut widths = bands
        .iter()
        .zip(drawn)
        .filter(|(_, drawn)| *drawn)
        .map(|((width, _), _)| *width);
    let width = widths.next()?;
    let [top, right, bottom, left] = drawn;
    let meets = [left && top, top && right, right && bottom, bottom && left];
    let held = radii
        .iter()
        .zip(meets)
        .all(|(radius, meets)| *radius <= 0.0 || meets);
    (held && widths.all(|other| other == width)).then_some(width)
}

/// The band `width` wide along each side of `bounds` that `drawn` (top,
/// right, bottom, left) says has no line, in `fill`, over a quad's border
/// all round: the top and bottom bands between the sides that have a line,
/// the left and right between the top and bottom bands, so no two overlap
/// and no line's own band is covered.
fn open_sides<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    width: f32,
    drawn: [bool; 4],
    fill: Color,
) {
    let [top, right, bottom, left] = drawn;
    let along = |drawn: bool| if drawn { width } else { 0.0 };
    let across = Rectangle {
        x: bounds.x + along(left),
        width: bounds.width - along(left) - along(right),
        ..bounds
    };
    let down = Rectangle {
        y: bounds.y + width,
        height: bounds.height - 2.0 * width,
        ..bounds
    };
    let strips = [
        (
            top,
            Rectangle {
                height: width,
                ..across
            },
        ),
        (
            right,
            Rectangle {
                x: bounds.x + bounds.width - width,
                width,
                ..down
            },
        ),
        (
            bottom,
            Rectangle {
                y: bounds.y + bounds.height - width,
                height: width,
                ..across
            },
        ),
        (left, Rectangle { width, ..down }),
    ];
    for (drawn, strip) in strips {
        if !drawn && strip.width > 0.0 && strip.height > 0.0 {
            renderer.fill_quad(quad(strip, Border::default()), ink(fill));
        }
    }
}

/// The stroke `line` of a part on `bounds` with corners of `radii`, over
/// what is drawn, its alphas times `opacity`: a band of its width along the
/// inside of the edge, whatever its alignment ([`under_line`]).
fn stroke<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radii: [f32; 4],
    line: &Lines,
    opacity: f32,
) {
    let scale = crate::scale::current();
    match line {
        Lines::Uniform { width, color, .. } => {
            let (width, share) = band(*width, scale);
            let [top_left, top_right, bottom_right, bottom_left] = radii;
            let border = Border {
                width,
                color: ink(color.scale_alpha(opacity * share)),
                radius: Radius {
                    top_left,
                    top_right,
                    bottom_right,
                    bottom_left,
                },
            };
            renderer.fill_quad(quad(bounds, border), Color::TRANSPARENT);
        }
        Lines::Sides { widths, colors, .. } => sides(
            renderer,
            bounds,
            widths.map(|width| band(width, scale)),
            colors.map(|color| color.map(|color| color.scale_alpha(opacity))),
        ),
    }
}

/// How wide a line of `width` is drawn at `scale` physical pixels per
/// logical one, and the share of its alpha it is drawn at: one narrower
/// than a physical pixel as one pixel at its share of it, every other as
/// it is.
fn band(width: f32, scale: f32) -> (f32, f32) {
    let share = width * scale;
    if share > 0.0 && share < 1.0 {
        (1.0 / scale, share)
    } else {
        (width, 1.0)
    }
}

/// Draws the fill and the line of a check box's or a radio button's
/// indicator on `bounds` by `passes` ([`native_theme::indicator_passes`]),
/// `look` giving its look at any of their states and `now` the look of the
/// state it is in, whose corners and shadows it has: the first pass as a
/// part of its own ([`paint_part`]), each further one over what is drawn,
/// its fill, ending where its line's alignment says, and then its line,
/// their alphas times its opacity.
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
    let mixed = |pass: &IndicatorPass| now.clone().mixed(&fill(pass), &looks(&pass.line, &look));
    let bounds = on_pixels(bounds);
    let Some((first, over)) = passes.split_first() else {
        paint_part(renderer, bounds, now);
        return;
    };
    paint_part(renderer, bounds, &mixed(first));
    let half = bounds.width.min(bounds.height).max(0.0) / 2.0;
    let radii = now.radii.map(|r| r.min(half).max(0.0));
    for pass in over {
        let drawn = mixed(pass);
        let fill = match &pass.fill {
            Some(IndicatorFill::LineColor { states, alpha }) => {
                let colors: Vec<_> = looks(states, &look)
                    .into_iter()
                    .map(|(look, w)| (look.line.as_ref().and_then(one_color), w))
                    .collect();
                mix_colors(&colors).map(|color| color.scale_alpha(*alpha))
            }
            _ => drawn.fill,
        };
        if let Some(fill) = fill {
            let fill = fill.scale_alpha(pass.opacity);
            body(renderer, bounds, radii, drawn.fill_insets(), fill);
        }
        if let Some(line) = &drawn.line {
            stroke(renderer, bounds, radii, line, pass.opacity);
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
    let inside = (width - under_line(*width, *align)) * scale;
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

/// One quad for each side of `bands`, its width and the share of its alpha
/// it is drawn at ([`band`]), drawn in `colors`, top, right, bottom, left,
/// inside `outer`: the top and bottom bands across the whole width, the
/// left and right between them, so no two overlap.
fn sides<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    outer: Rectangle,
    bands: [(f32, f32); 4],
    colors: [Option<Color>; 4],
) {
    let [top, right, bottom, left] = bands.map(|(width, _)| width);
    let inner = grown(outer, [-top, -right, -bottom, -left]);
    let quads = [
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
    for ((side, (width, share)), color) in quads.into_iter().zip(bands).zip(colors) {
        if let Some(color) = color.filter(|_| width > 0.0) {
            let color = ink(color.scale_alpha(share));
            renderer.fill_quad(quad(side, Border::default()), color);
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

/// Where [`paint_part`] may draw `look` on `bounds`: the box, grown by each
/// outer shadow's offset, spread and blur's reach, and a pixel more for the
/// cells' rounding.
fn painted_bounds(bounds: Rectangle, look: &Look) -> Rectangle {
    let shadow = look
        .shadows
        .iter()
        .filter(|layer| !layer.inset)
        .map(|layer| {
            let blur = (shadow::REACH * f64::from(layer.blur) / 2.0) as f32;
            layer.offset_x.abs().max(layer.offset_y.abs()) + layer.spread.max(0.0) + blur + 1.0
        })
        .fold(0.0, f32::max);
    grown(bounds, [shadow; 4])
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
/// rectangle of cells one quad on whole physical pixels. iced_wgpu is told
/// to snap the quads only where no scale is stated: there the cells lie
/// between its pixels at any scale but 1, and where one is, only a scroll
/// puts them there, whose half pixel a snap would turn into a whole one,
/// the row the box's edge cuts over the row beside it. A shadow whose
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
    let snap = crate::scale::stated().is_none();
    let _not_drawn = shadow::draw(&part, &layers, fill, |cells: &Cells| {
        let [r, g, b, a] = cells.rgba;
        renderer.fill_quad(
            Quad {
                bounds: Rectangle::new(
                    Point::new(logical(cells.x), logical(cells.y)),
                    Size::new(logical(cells.width), logical(cells.height)),
                ),
                snap,
                ..Quad::default()
            },
            ink(Color::from_rgba8(r, g, b, f32::from(a) / 255.0)),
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
/// [`Stroke::prevailing`] does not reduce and that ends in a rounded
/// corner, or runs round one of a part with no opaque fill, draws no line;
/// the fill, the corners and the shadows stay.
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
            text_color: self.look.text.map_or(style.text_color, ink),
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
