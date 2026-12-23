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
    CornerRadius, DevicePixels, IndicatorFill, IndicatorPass, Paint, PartStated, PartStyle,
    QtBoxPath, QtPath, QtPenJoin, ShadowLayer, Stroke, TextStyle, WidgetState, qt_pen_path,
    qt_raster_composite, qt_raster_source8,
};

use crate::fade::{looks, mix_colors};
use crate::mapping::borders::{corner_radii, line_align};
use crate::opacity::ink;
use crate::scale::{device_scale, on_pixels, span};
use crate::shadow::{self, Cells, Over, Shape};
use crate::toolkit::styles::{composite_over, faded_as_one};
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
    /// colour iced is handed holds the fill already where it is translucent,
    /// and the fill ends at its inner edge; under an opaque one, which is
    /// the line as stated, the fill ends where the line's alignment says.
    fn fill_insets(&self) -> [f32; 4] {
        match &self.line {
            Some(Lines::Uniform {
                width,
                color,
                align,
            }) if self.given => {
                [if color.a < 1.0 {
                    *width
                } else {
                    under_line(*width, *align)
                }; 4]
            }
            Some(Lines::Uniform { align, .. } | Lines::Sides { align, .. }) => {
                self.line_sides().map(|width| under_line(width, *align))
            }
            None => [0.0; 4],
        }
    }

    /// The look of a style function's answer: its fill `background`, its
    /// `border` as iced draws it, inside the bounds in the colour iced is
    /// handed, laid `align` as the theme's part at that state lays its line
    /// (`Inside` for a style function with no part behind it), and
    /// `shadows` under it (none where empty). A gradient fill, which no
    /// style function of the crate gives, is drawn as none.
    pub(crate) fn of_style(
        background: Option<Background>,
        border: Border,
        shadows: Arc<[ShadowLayer]>,
        align: LineAlign,
    ) -> Self {
        let r = border.radius;
        let line = (border.width.is_finite() && border.width > 0.0).then_some(Lines::Uniform {
            width: border.width,
            color: border.color,
            align,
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

    /// This look with `fill` in place of its own: a busy bar's second
    /// stripes (K56).
    pub(crate) fn with_fill(self, fill: Color) -> Self {
        Self {
            fill: Some(fill),
            ..self
        }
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

    /// This look with no shadow: its fill and line alone.
    #[cfg(test)]
    pub(crate) fn without_shadows(self) -> Self {
        Self {
            shadows: Arc::from([]),
            ..self
        }
    }

    /// Whether a shadow is drawn.
    #[cfg(test)]
    pub(crate) fn draws_shadow(&self) -> bool {
        !self.shadows.is_empty()
    }

    /// This look without its bottom line, and that line's width and colour,
    /// where it states one inside its edge on a side of its own; else the
    /// look as it is and none.
    pub(crate) fn without_bottom_line(self) -> (Self, Option<(f32, Color)>) {
        let Some(Lines::Sides {
            widths,
            colors,
            align: LineAlign::Inside,
        }) = &self.line
        else {
            return (self, None);
        };
        let ([top, right, bottom, left], [over, beside, under, before]) = (*widths, *colors);
        let (Some(color), true) = (under, bottom > 0.0) else {
            return (self, None);
        };
        let line = Lines::Sides {
            widths: [top, right, 0.0, left],
            colors: [over, beside, None, before],
            align: LineAlign::Inside,
        };
        (
            Self {
                line: Some(line),
                ..self
            },
            Some((bottom, color)),
        )
    }

    /// The width of the bottom line [`Self::without_bottom_line`] takes off,
    /// where the look has one.
    pub(crate) fn bottom_line_width(&self) -> Option<f32> {
        match &self.line {
            Some(Lines::Sides {
                widths: [_, _, bottom, _],
                colors: [_, _, Some(_), _],
                align: LineAlign::Inside,
            }) if *bottom > 0.0 => Some(*bottom),
            _ => None,
        }
    }

    /// Whether the look holds a shadow.
    pub(crate) fn has_shadows(&self) -> bool {
        !self.shadows.is_empty()
    }

    /// The look's shadows, shared.
    #[cfg(feature = "iced_aw")]
    pub(crate) fn shadows(&self) -> Arc<[ShadowLayer]> {
        Arc::clone(&self.shadows)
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
/// That shape stops short of the physical pixel a side without a line
/// crosses, the lines it meets running on through it, so that pixel is the
/// fill alone.
/// Below an opacity of 1, where its sides share one width, it is one quad
/// of fill and border, its band along a side with no line laid over in the
/// fill, so the line does not show through the fill. A line all round
/// whose fill runs under the whole of it, over an opaque fill, with an
/// outer shadow and no inner one, is drawn the same way: the box in the
/// line over the fill, the fill inside the line, so that the pixels the
/// box's edge crosses hold one opaque shape over the shadow (the ruling on
/// the shadow under an inside line, 2026-12-23).
///
/// Where the window's scale is stated, a part with square corners and no
/// inner shadow lays its fill and its line as cells on whole physical
/// pixels instead, at rest and fading alike ([`own_part`]).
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
    let _ = paint_part_in(renderer, bounds, look, None);
}

/// [`paint_part`] for a caller that draws what lies over the part in a
/// layer of its own where this says so. Below an opacity of 1, a line on
/// some sides that runs round its corners and shares one width is one quad
/// of fill and line in layers cut to the part less its band along each side
/// with no line, and that band in the fill alone in a layer cut to it, so
/// that band is laid over what is under the part once too; each layer is
/// cut to `clip` as well, as iced cuts a layer to its own bounds alone, and
/// below scale 1 to the device span of the widget the painter states
/// ([`crate::scale::with_widget`]), as a fill is (rule CHILD).
/// `true` where it drew so: iced draws a later layer over all of an earlier
/// one's primitives, so what is drawn over the part after it in the layer
/// it was given would lie under it.
pub(crate) fn paint_part_layered<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    look: &Look,
    clip: Rectangle,
) -> bool {
    paint_part_in(renderer, on_pixels(bounds), look, Some(clip))
}

/// [`paint_part_at`], in layers cut to the `layers` given where
/// [`paint_part_layered`] says so; whether it drew in them.
fn paint_part_in<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    look: &Look,
    layers: Option<Rectangle>,
) -> bool {
    // Each radius as iced draws it, held to half the shorter side, so the
    // shadows' cut-out follows the drawn fill.
    let half = bounds.width.min(bounds.height).max(0.0) / 2.0;
    let radii = look.radii.map(|r| r.min(half).max(0.0));
    let fill = look.fill.filter(|fill| fill.a > 0.0);
    let (inner, outer): (Vec<ShadowLayer>, Vec<ShadowLayer>) =
        look.shadows.iter().partition(|layer| layer.inset);
    // An inner shadow lies between the fill and the line.
    let one_shape = inner.is_empty() && look.line_is_fill();
    let scale = crate::scale::current();
    // Below scale 1 a line Qt's 1 px pen draws ([`pen_ring`]), not one of
    // Qt Quick's scene graph ([`crate::scale::with_scene_graph`]), and a fill
    // that ends at or inside the pen's centre are the path Qt fills and
    // strokes: fill and pen as one colour on each pixel the pen's band
    // crosses (probe G7, K448; P21c's emulation, K388: K162's right edge
    // at 0.5 under kde-breeze dark, #25526a, has the window's colour under a
    // quarter of the pixel). An outer shadow without blur, spread or
    // sideways offset is drawn first as a ring of the same pen round the
    // box grown down by its offset (probe G2, K442: the plain combo box's
    // shadow, an outline 1 lower at the bottom in #20000000).
    if let Some(Lines::Uniform {
        width,
        color,
        align,
    }) = &look.line
        && scale > 0.0
        && scale < 1.0
        && !one_shape
        && inner.is_empty()
        && !crate::scale::scene_graph()
        && let Some(inset) = pen_inset(*width, *align)
        && look.fill_insets().iter().all(|under| *under <= inset)
        && outer.iter().all(|layer| {
            layer.blur == 0.0
                && layer.spread == 0.0
                && layer.offset_x == 0.0
                && layer.offset_y >= 0.0
        })
    {
        for layer in &outer {
            let ring = Rectangle {
                height: bounds.height + layer.offset_y,
                ..bounds
            };
            let shade = (to_color(layer.color), None);
            pen_ring(renderer, ring, radii, (*width, *align), shade, scale);
        }
        pen_ring(
            renderer,
            bounds,
            radii,
            (*width, *align),
            (*color, fill),
            scale,
        );
        return false;
    }
    // A line all round over the whole of an opaque fill, with an outer
    // shadow and no inner one: the box in the line over the fill and the
    // fill inside the line, as a per-side line round its corners is drawn,
    // so one opaque shape lies on the pixels the box's edge crosses and the
    // shadow's cells there are never asked to be more than opaque. An opaque
    // line of a part Qt Quick's scene graph draws is laid so too, wherever
    // its fill ends under it: the line's area over a pixel is the line's,
    // over the shadow (K269 (3): #e7e8ea where the border covers half of the
    // pixel and the fill the rest, at 0.75).
    let laid_as_one = match &look.line {
        Some(Lines::Uniform { width, color, .. })
            if !one_shape
                && inner.is_empty()
                && !outer.is_empty()
                && *width > 0.0
                && (look.fill_insets() == [0.0; 4]
                    || (crate::scale::scene_graph() && color.a >= 1.0)) =>
        {
            fill.filter(|fill| fill.a >= 1.0)
                .map(|fill| ([*width; 4], [Some(*color); 4], *color, fill))
        }
        _ => None,
    };
    let over = if laid_as_one.is_some() {
        Over {
            fill: Some((1.0, 0.0)),
            line: None,
        }
    } else {
        laid_over(look, fill, one_shape, scale)
    };
    shadows(renderer, bounds, radii, &outer, over);
    if radii == [0.0; 4] && inner.is_empty() && crate::scale::stated().is_some() {
        let insets = if one_shape || laid_as_one.is_some() {
            [0.0; 4]
        } else {
            look.fill_insets()
        };
        let line = look.line.as_ref().filter(|_| !one_shape);
        own_part(
            renderer,
            bounds,
            fill.map(|fill| (fill, insets)),
            line,
            scale,
        );
        return false;
    }
    let round = match &look.line {
        Some(Lines::Sides { widths, colors, .. }) => match round_sides(*widths, *colors, radii) {
            RoundSides::Round(color) => fill.map(|fill| (*widths, *colors, color, fill)),
            _ => None,
        },
        _ => laid_as_one,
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
            let whole = quad(bounds, border);
            let depths = depths(bounds, width, drawn, scale);
            let Some(clip) = layers else {
                renderer.fill_quad(whole, ink(fill));
                for strip in open_strips(bounds, depths, drawn) {
                    renderer.fill_quad(quad(strip, Border::default()), ink(fill));
                }
                shadows(renderer, bounds, radii, &inner, Over::default());
                return false;
            };
            // The quad cut to the part less the open sides' bands, and each
            // band in the fill alone: no pixel has the line under its fill.
            // Each layer takes the whole pixels the part's sides cross, and
            // below scale 1 no more than the device span of the widget its
            // painter states, as `body` cuts a fill (rule CHILD).
            let clip = match crate::scale::widget().filter(|_| scale < 1.0) {
                Some(widget) => match clip.intersection(&crate::scale::on_span(widget, scale)) {
                    Some(clip) => clip,
                    None => return true,
                },
                None => clip,
            };
            let out = |cut: Rectangle| out_to_pixels(cut, bounds, scale).intersection(&clip);
            for cut in lined_cuts(bounds, depths, drawn) {
                if let Some(cut) = out(cut) {
                    renderer.with_layer(cut, |renderer| renderer.fill_quad(whole, ink(fill)));
                }
            }
            for strip in open_strips(bounds, depths, drawn) {
                if let Some(cut) = out(strip) {
                    renderer.with_layer(cut, |renderer| {
                        renderer.fill_quad(quad(strip, Border::default()), ink(fill));
                    });
                }
            }
            if !inner.is_empty()
                && let Some(cut) = out(bounds)
            {
                renderer.with_layer(cut, |renderer| {
                    shadows(renderer, bounds, radii, &inner, Over::default());
                });
            }
            return true;
        }
        // The line's shape under the fill, short of the pixel each side
        // without a line crosses, the lines it meets run on through it, so
        // that pixel is the fill alone.
        let open = open_edges(bounds, drawn, scale);
        let widths = bands.map(|(width, _)| width);
        body(renderer, bounds, radii, open, line);
        for end in line_ends(bounds, open, widths, drawn) {
            renderer.fill_quad(quad(end, Border::default()), ink(line));
        }
        let mut insets = widths;
        for (inset, drawn) in insets.iter_mut().zip(drawn) {
            if !drawn {
                *inset = 0.0;
            }
        }
        body(renderer, bounds, radii, insets, fill);
        shadows(renderer, bounds, radii, &inner, Over::default());
        return false;
    }
    if let Some(fill) = fill {
        let insets = if one_shape {
            [0.0; 4]
        } else {
            look.fill_insets()
        };
        body(renderer, bounds, radii, insets, fill);
    }
    // An inner layer leaves the edge's pixels clear, whatever lies over it.
    shadows(renderer, bounds, radii, &inner, Over::default());
    if let Some(line) = look.line.as_ref().filter(|_| !one_shape) {
        stroke(renderer, bounds, radii, line, 1.0);
    }
    false
}

/// The fill `fill` of a part on `bounds` with corners of `radii`, a shape
/// of its own that ends `insets` in from the part's edge (top, right,
/// bottom, left), each corner's radius less by the wider of the two sides
/// it joins; nothing where they leave no room. Below scale 1 it is cut to
/// the device span ([`crate::scale::on_span`]) of the widget its painter
/// states ([`crate::scale::with_widget`]), as KDE's painting is clipped to
/// the widget there (rule CHILD; K217: a cell's top on device 22.5 at 0.75
/// leaves row 22 bare), and in an item's ([`crate::scale::with_item`]) a
/// side on the item's own fills the span to its end: each device row the
/// span holds is wholly the fill's, never a blend (probe Q6, K508: two
/// rows' stripes at 0.75 and 0.6).
fn body<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radii: [f32; 4],
    insets: [f32; 4],
    fill: Color,
) {
    let shape = grown(bounds, insets.map(|inset| -inset));
    let scale = crate::scale::current();
    let shape = match crate::scale::widget().filter(|_| scale < 1.0) {
        Some(widget) => {
            let span = crate::scale::on_span(widget, scale);
            let item = crate::scale::item();
            let on = |side: f32, of_widget: f32, of_span: f32| {
                if item && (side - of_widget).abs() < 1e-3 {
                    of_span
                } else {
                    side
                }
            };
            let top = on(shape.y, widget.y, span.y);
            let left = on(shape.x, widget.x, span.x);
            let bottom = on(
                shape.y + shape.height,
                widget.y + widget.height,
                span.y + span.height,
            );
            let right = on(
                shape.x + shape.width,
                widget.x + widget.width,
                span.x + span.width,
            );
            let filled = Rectangle {
                x: left,
                y: top,
                width: right - left,
                height: bottom - top,
            };
            match filled.intersection(&span) {
                Some(shape) => shape,
                None => return,
            }
        }
        None => shape,
    };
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
/// ([`open_strips`]). `None` otherwise.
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

/// How far in from each side of `bounds` (top, right, bottom, left) the
/// band of a quad's border `width` wide reaches: `width` along a side
/// `drawn` says has a line; along one with none, on to the next whole
/// physical pixel at `scale`, so that the pixel the border's inner edge
/// crosses lies whole in that band ([`open_strips`]) and none of it in
/// what [`lined_cuts`] cuts, as iced rounds a layer's bounds to whole
/// physical pixels.
fn depths(bounds: Rectangle, width: f32, drawn: [bool; 4], scale: f32) -> [f32; 4] {
    let moved = crate::scale::scrolled();
    let on_pixel = |at: f32, moved: f32, down: bool| on_pixel(at, moved, down, scale);
    let [top, right, bottom, left] = drawn;
    let (far_x, far_y) = (bounds.x + bounds.width, bounds.y + bounds.height);
    let depth = |drawn: bool, open: f32| if drawn { width } else { open };
    [
        depth(top, on_pixel(bounds.y + width, moved, false) - bounds.y),
        depth(right, far_x - on_pixel(far_x - width, 0.0, true)),
        depth(bottom, far_y - on_pixel(far_y - width, moved, true)),
        depth(left, on_pixel(bounds.x + width, 0.0, false) - bounds.x),
    ]
}

/// How far in from each side of `bounds` (top, right, bottom, left) that
/// `drawn` says has no line the first whole physical pixel at `scale` lies,
/// the scroll areas' move taken off y as [`depths`] does: nothing where the
/// side lies on one, and nothing along a side with a line.
fn open_edges(bounds: Rectangle, drawn: [bool; 4], scale: f32) -> [f32; 4] {
    let moved = crate::scale::scrolled();
    let on_pixel = |at: f32, moved: f32, down: bool| on_pixel(at, moved, down, scale);
    let [top, right, bottom, left] = drawn;
    let (far_x, far_y) = (bounds.x + bounds.width, bounds.y + bounds.height);
    let open = |drawn: bool, depth: f32| if drawn { 0.0 } else { depth.max(0.0) };
    [
        open(top, on_pixel(bounds.y, moved, false) - bounds.y),
        open(right, far_x - on_pixel(far_x, 0.0, true)),
        open(bottom, far_y - on_pixel(far_y, moved, true)),
        open(left, on_pixel(bounds.x, 0.0, false) - bounds.x),
    ]
}

/// The ends of the lines of `widths` on the sides `drawn` (top, right,
/// bottom, left) of `bounds` through the band `open` deep ([`open_edges`])
/// along each side without one, where the two meet. Each such corner is
/// square: [`round_sides`] runs a line round no corner where it meets a
/// side without one (`RoundSides::Cut`), so it never comes here.
fn line_ends(
    bounds: Rectangle,
    open: [f32; 4],
    widths: [f32; 4],
    drawn: [bool; 4],
) -> Vec<Rectangle> {
    let [to_top, to_right, to_bottom, to_left] = open;
    let [top, right, bottom, left] = widths;
    let (far_x, far_y) = (bounds.x + bounds.width, bounds.y + bounds.height);
    // Each side's band and its two ends: the line it meets at each, as wide
    // as that line and as deep as the band.
    let ends = [
        (
            to_top,
            [
                (
                    3,
                    Rectangle::new(Point::new(bounds.x, bounds.y), Size::new(left, to_top)),
                ),
                (
                    1,
                    Rectangle::new(
                        Point::new(far_x - right, bounds.y),
                        Size::new(right, to_top),
                    ),
                ),
            ],
        ),
        (
            to_right,
            [
                (
                    0,
                    Rectangle::new(
                        Point::new(far_x - to_right, bounds.y),
                        Size::new(to_right, top),
                    ),
                ),
                (
                    2,
                    Rectangle::new(
                        Point::new(far_x - to_right, far_y - bottom),
                        Size::new(to_right, bottom),
                    ),
                ),
            ],
        ),
        (
            to_bottom,
            [
                (
                    3,
                    Rectangle::new(
                        Point::new(bounds.x, far_y - to_bottom),
                        Size::new(left, to_bottom),
                    ),
                ),
                (
                    1,
                    Rectangle::new(
                        Point::new(far_x - right, far_y - to_bottom),
                        Size::new(right, to_bottom),
                    ),
                ),
            ],
        ),
        (
            to_left,
            [
                (
                    0,
                    Rectangle::new(Point::new(bounds.x, bounds.y), Size::new(to_left, top)),
                ),
                (
                    2,
                    Rectangle::new(
                        Point::new(bounds.x, far_y - bottom),
                        Size::new(to_left, bottom),
                    ),
                ),
            ],
        ),
    ];
    ends.into_iter()
        .filter(|(depth, _)| *depth > 0.0)
        .flat_map(|(_, ends)| ends)
        .filter(|(side, end)| {
            drawn.get(*side).copied().unwrap_or(false) && end.width > 0.0 && end.height > 0.0
        })
        .map(|(_, end)| end)
        .collect()
}

/// `at`, `moved` up from where it lies on the window, on a whole physical
/// pixel at `scale`: the one before it where `down`, else the one after it,
/// unless it lies on one but for the rounding of its sums.
fn on_pixel(at: f32, moved: f32, down: bool, scale: f32) -> f32 {
    let pixels = (at - moved) * scale;
    let whole = if (pixels - pixels.round()).abs() < crate::scale::WHOLE {
        pixels.round()
    } else if down {
        pixels.floor()
    } else {
        pixels.ceil()
    };
    whole / scale + moved
}

/// `cut` with each of its sides that lies on that side of `bounds` out to
/// the whole physical pixel at `scale` that side's pixel ends on, the scroll
/// areas' move ([`crate::scale::scrolled`]) taken off y as [`depths`] does:
/// iced rounds a layer's bounds to whole physical pixels, so a layer cut to
/// `bounds` itself would lose or keep whole the pixels its sides cross.
fn out_to_pixels(cut: Rectangle, bounds: Rectangle, scale: f32) -> Rectangle {
    let moved = crate::scale::scrolled();
    let on = |a: f32, b: f32| (a - b).abs() < crate::scale::WHOLE;
    let out = |at: f32, side: f32, moved: f32, down: bool| {
        if on(at, side) {
            on_pixel(at, moved, down, scale)
        } else {
            at
        }
    };
    let (far_x, far_y) = (cut.x + cut.width, cut.y + cut.height);
    let left = out(cut.x, bounds.x, 0.0, true);
    let top = out(cut.y, bounds.y, moved, true);
    let right = out(far_x, bounds.x + bounds.width, 0.0, false);
    let bottom = out(far_y, bounds.y + bounds.height, moved, false);
    Rectangle {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}

/// The band `depths` deep ([`depths`]) along each side of `bounds` that
/// `drawn` (top, right, bottom, left) says has no line, laid in the fill
/// over a quad's border all round: the top and bottom bands between the
/// sides that have a line, the left and right between the top and bottom
/// bands, so no two overlap and no line's own band is covered.
fn open_strips(bounds: Rectangle, depths: [f32; 4], drawn: [bool; 4]) -> Vec<Rectangle> {
    let [top, right, bottom, left] = drawn;
    let [to_top, to_right, to_bottom, to_left] = depths;
    let along = |drawn: bool, depth: f32| if drawn { depth } else { 0.0 };
    let across = Rectangle {
        x: bounds.x + along(left, to_left),
        width: bounds.width - along(left, to_left) - along(right, to_right),
        ..bounds
    };
    let down = Rectangle {
        y: bounds.y + to_top,
        height: bounds.height - to_top - to_bottom,
        ..bounds
    };
    let strips = [
        (
            top,
            Rectangle {
                height: to_top,
                ..across
            },
        ),
        (
            right,
            Rectangle {
                x: bounds.x + bounds.width - to_right,
                width: to_right,
                ..down
            },
        ),
        (
            bottom,
            Rectangle {
                y: bounds.y + bounds.height - to_bottom,
                height: to_bottom,
                ..across
            },
        ),
        (
            left,
            Rectangle {
                width: to_left,
                ..down
            },
        ),
    ];
    strips
        .into_iter()
        .filter(|(drawn, strip)| !drawn && strip.width > 0.0 && strip.height > 0.0)
        .map(|(_, strip)| strip)
        .collect()
}

/// The rectangles that cover `bounds` less its [`open_strips`]: `bounds`
/// in by its `depths` ([`depths`]) from each side `drawn` (top, right,
/// bottom, left) says has no line, and the corner as deep as the two sides'
/// bands at each end of such a side where the side it meets has a line,
/// whose line runs on through it.
fn lined_cuts(bounds: Rectangle, depths: [f32; 4], drawn: [bool; 4]) -> Vec<Rectangle> {
    let [top, right, bottom, left] = drawn;
    let [to_top, to_right, to_bottom, to_left] = depths;
    let open = |drawn: bool, depth: f32| if drawn { 0.0 } else { depth };
    let inside = Rectangle {
        x: bounds.x + open(left, to_left),
        y: bounds.y + open(top, to_top),
        width: bounds.width - open(left, to_left) - open(right, to_right),
        height: bounds.height - open(top, to_top) - open(bottom, to_bottom),
    };
    let (near_x, far_x) = (bounds.x, bounds.x + bounds.width - to_right);
    let (near_y, far_y) = (bounds.y, bounds.y + bounds.height - to_bottom);
    // Each corner, top left first, its two sides and their bands' depths.
    let corners = [
        (near_x, near_y, (top, to_top), (left, to_left)),
        (far_x, near_y, (top, to_top), (right, to_right)),
        (far_x, far_y, (bottom, to_bottom), (right, to_right)),
        (near_x, far_y, (bottom, to_bottom), (left, to_left)),
    ];
    let ends = corners
        .into_iter()
        .filter(|(_, _, (across, _), (down, _))| across != down)
        .map(|(x, y, (_, high), (_, wide))| {
            Rectangle::new(Point::new(x, y), Size::new(wide, high))
        });
    std::iter::once(inside)
        .chain(ends)
        .filter(|cut| cut.width > 0.0 && cut.height > 0.0)
        .collect()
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
        Lines::Uniform {
            width,
            color,
            align,
        } if pen_ring(
            renderer,
            bounds,
            radii,
            (*width, *align),
            (color.scale_alpha(opacity), None),
            scale,
        ) => {}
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
        Lines::Sides { widths, colors, .. } => {
            for (side, color) in side_lines(bounds, radii, *widths, *colors, scale) {
                let color = ink(color.scale_alpha(opacity));
                renderer.fill_quad(quad(side, Border::default()), color);
            }
        }
    }
}

/// Draws `fill`, the fill and how far in it ends on each side (top, right,
/// bottom, left), and over it `line`, of a part on `bounds` with square
/// corners, where the window's scale is stated, as cells on whole physical
/// pixels ([`shadow::draw_own`]; the ruling on B2 below scale 1, section
/// 3.3): each pixel once, in one colour, the fill and the line laid as
/// [`body`] and [`stroke`] lay them at rest (a line as its [`band`]; below
/// scale 1 a line Qt's 1 px pen draws as [`pen_ring`]'s band, a per-side
/// line's as [`side_lines`] gives them), by the exact
/// share of the pixel each covers, the colour multiplied by
/// [`crate::opacity::current`] once as it is handed to the renderer: a part
/// that fades is the part at rest at that opacity, with no line under its
/// fill. Below scale 1 a cell outside the device span ([`span`]) of the
/// widget its painter states ([`crate::scale::with_widget`]) is not drawn
/// (rule CHILD), the shapes staying at the scale times their logical
/// places, and in an item's ([`crate::scale::with_item`]) a side of the
/// fill on the item's own reaches the span's end, as [`body`] says.
fn own_part<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    fill: Option<(Color, [f32; 4])>,
    line: Option<&Lines>,
    scale: f32,
) {
    let below = scale > 0.0 && scale < 1.0;
    let s = device_scale(scale);
    let moved = crate::scale::scrolled();
    let rgba = |color: Color| [color.r, color.g, color.b, color.a].map(f64::from);
    let physical = |r: Rectangle| Shape {
        left: f64::from(r.x) * s,
        top: f64::from(r.y - moved) * s,
        right: (f64::from(r.x) + f64::from(r.width)) * s,
        bottom: (f64::from(r.y - moved) + f64::from(r.height)) * s,
        radii: [0.0; 4],
    };
    let widget = crate::scale::widget().filter(|_| below);
    let device = widget.map(|widget| {
        let (left, right) = span(widget.x, widget.width, scale);
        let (top, bottom) = span(widget.y - moved, widget.height, scale);
        (widget, [left, top, right, bottom])
    });
    let mut passes = Vec::with_capacity(5);
    if let Some((color, insets)) = fill {
        let filled = grown(bounds, insets.map(|inset| -inset));
        let mut shape = physical(filled);
        if let Some((widget, [left, top, right, bottom])) = device
            && crate::scale::item()
        {
            let on = |side: f32, of_widget: f32| (side - of_widget).abs() < 1e-3;
            if on(filled.x, widget.x) {
                shape.left = left;
            }
            if on(filled.y, widget.y) {
                shape.top = top;
            }
            if on(filled.x + filled.width, widget.x + widget.width) {
                shape.right = right;
            }
            if on(filled.y + filled.height, widget.y + widget.height) {
                shape.bottom = bottom;
            }
        }
        passes.push(shadow::Pass {
            shape,
            hole: None,
            rgba: rgba(color),
        });
    }
    match line {
        Some(Lines::Uniform {
            width,
            color,
            align,
        }) => {
            let (outer, inner, share) = match pen_inset(*width, *align).filter(|_| below) {
                Some(inset) => {
                    let centre = physical(grown(bounds, [-inset; 4]));
                    let by = |shape: Shape, d: f64| Shape {
                        left: shape.left - d,
                        top: shape.top - d,
                        right: shape.right + d,
                        bottom: shape.bottom + d,
                        ..shape
                    };
                    (by(centre, 0.5), by(centre, -0.5), scale)
                }
                None => {
                    let (width, share) = band(*width, scale);
                    (
                        physical(bounds),
                        physical(grown(bounds, [-width; 4])),
                        share,
                    )
                }
            };
            passes.push(shadow::Pass {
                shape: outer,
                hole: Some(inner),
                rgba: rgba(color.scale_alpha(share)),
            });
        }
        Some(Lines::Sides { widths, colors, .. }) => {
            let lines = side_lines(bounds, [0.0; 4], *widths, *colors, scale);
            passes.extend(lines.into_iter().map(|(side, color)| shadow::Pass {
                shape: physical(side),
                hole: None,
                rgba: rgba(color),
            }));
        }
        None => {}
    }
    let logical = |v: i32| (f64::from(v) / s) as f32;
    let _not_drawn = shadow::draw_own(&passes, |cells: &Cells| {
        let mut edges = [
            cells.x,
            cells.y,
            cells.x.saturating_add(cells.width),
            cells.y.saturating_add(cells.height),
        ];
        if let Some((_, span)) = device {
            // `as` saturates a span that far out, which holds no cell.
            let [left, top, right, bottom] = span.map(|v| v as i32);
            edges = [
                edges[0].max(left),
                edges[1].max(top),
                edges[2].min(right),
                edges[3].min(bottom),
            ];
        }
        let [x0, y0, x1, y1] = edges;
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let [r, g, b, a] = cells.rgba;
        let cell = Rectangle {
            x: logical(x0),
            y: logical(y0) + moved,
            width: logical(x1) - logical(x0),
            height: logical(y1) - logical(y0),
        };
        renderer.fill_quad(
            quad(cell, Border::default()),
            ink(Color::from_rgba8(r, g, b, f32::from(a) / 255.0)),
        );
    });
}

/// How wide a line of `width` is drawn at `scale` physical pixels per
/// logical one, and the share of its alpha it is drawn at: one narrower
/// than a physical pixel as one pixel at its share of it, every other, and
/// every line of a part Qt Quick's scene graph draws
/// ([`crate::scale::with_scene_graph`]), as it is.
fn band(width: f32, scale: f32) -> (f32, f32) {
    let share = width * scale;
    if share > 0.0 && share < 1.0 && !crate::scale::scene_graph() {
        (1.0 / scale, share)
    } else {
        (width, 1.0)
    }
}

/// A shape in physical pixels: its left, top, right and bottom edges and
/// its corners' radii, top left first.
#[derive(Clone, Copy, Debug)]
struct Round {
    edges: [f64; 4],
    radii: [f64; 4],
}

impl Round {
    /// Whether the point (`x`, `y`) lies in the shape.
    fn holds(&self, x: f64, y: f64) -> bool {
        let [left, top, right, bottom] = self.edges;
        if !(x >= left && x < right && y >= top && y < bottom) {
            return false;
        }
        let [top_left, top_right, bottom_right, bottom_left] = self.radii;
        let on = |cx: f64, cy: f64, radius: f64| (x - cx).hypot(y - cy) <= radius;
        if x < left + top_left && y < top + top_left {
            on(left + top_left, top + top_left, top_left)
        } else if x > right - top_right && y < top + top_right {
            on(right - top_right, top + top_right, top_right)
        } else if x > right - bottom_right && y > bottom - bottom_right {
            on(right - bottom_right, bottom - bottom_right, bottom_right)
        } else if x < left + bottom_left && y > bottom - bottom_left {
            on(left + bottom_left, bottom - bottom_left, bottom_left)
        } else {
            true
        }
    }

    /// How much of the column of physical pixels `i` lies between the
    /// shape's left and right edges, and of the row `j` between its top and
    /// bottom.
    fn overlaps(&self, i: i32, j: i32) -> (f64, f64) {
        let [left, top, right, bottom] = self.edges;
        let overlap = |at: i32, from: f64, to: f64| {
            let at = f64::from(at);
            ((at + 1.0).min(to) - at.max(from)).max(0.0)
        };
        (overlap(i, left, right), overlap(j, top, bottom))
    }
}

/// How many points across and down a physical pixel in a corner of
/// [`pen_ring`]'s fill is sampled at.
const CORNER_SAMPLES: i32 = 16;

/// The widest pen Qt draws as its 1 px pen that a preset states: Breeze's
/// frame pen, 1.001 (kde-breeze's `scrollbar.thumb` stroke, Breeze's
/// `PenWidth::Frame`), which model T fits as the 1 px one (probe G7,
/// K448: K172's thumb, 22 of 22 rows within 2 steps; probe G2, K442:
/// the combo box's frame and shadow).
const FRAME_PEN: f32 = 1.001;

/// How far inside a part's edge the centre of Qt's 1 px pen lies that draws
/// its line `width` wide aligned `align`, where model T is measured for it:
/// half the line for a line 1 wide up to Breeze's frame pen ([`FRAME_PEN`])
/// (probe P21c, K388: a frame; probe G7, K448: the thumb's path at 7.5005
/// on a thumb from 7), on the edge for a line 0.5 wide inside it, half the
/// pen, the other half clipped away (K217: a hovered cell, #9bd5f3 at 0.75
/// and #a9dbf5 at 0.5 on a whole edge, s / 2 of the pen). `None` for any
/// other line.
fn pen_inset(width: f32, align: LineAlign) -> Option<f32> {
    if (1.0 - f32::EPSILON..=FRAME_PEN + f32::EPSILON).contains(&width) {
        Some(width / 2.0)
    } else if (width - 0.5).abs() < f32::EPSILON && align == LineAlign::Inside {
        Some(0.0)
    } else {
        None
    }
}

/// Draws the line `width` wide in `color`, aligned `align`, along the
/// inside of the edge of `bounds`, its corners of `radii`, below scale 1 as
/// Qt's antialiased 1 px pen draws it there (probe P21c, K388 and K390:
/// kde.md D42, kde-more.md K162, K266, K328, K172; K217; probe G1): the
/// passes core's `qt_pen_path` gives for the pen along the box whose edge
/// is the pen's centre ([`pen_inset`]; `QtPath::rounded_box` in
/// `drawRoundedRect`'s order), each physical pixel the pen's colour at
/// their coverage; all of it cut to the device span ([`span`]) of the
/// widget its painter states ([`crate::scale::with_widget`]; rule CHILD:
/// K413, the combo box's rows; K217). With a `fill`, the part's fill up to
/// the pen's centre is drawn too, by the part of a pixel it covers (in a
/// rounded corner from [`CORNER_SAMPLES`]² points of a pixel its edge
/// crosses), each pixel the pen and the fill in one colour, the pen over
/// the fill, as Qt fills and strokes one path; over the whole of an opaque
/// fill the pen's passes are laid in Qt's 8-bit arithmetic.
/// `false`, drawing nothing, at scale 1 and above, or for a line
/// [`pen_inset`] has no pen for.
fn pen_ring<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radii: [f32; 4],
    (width, align): (f32, LineAlign),
    (color, fill): (Color, Option<Color>),
    scale: f32,
) -> bool {
    let Some(inset) = pen_inset(width, align) else {
        return false;
    };
    if !(scale.is_finite() && scale > 0.0 && scale < 1.0) {
        return false;
    }
    // The half pen on the edge (K217) is half of the pen Qt draws.
    let pen_width = if inset > 0.0 { width } else { width + width };
    let s = device_scale(scale);
    let moved = f64::from(crate::scale::scrolled());
    let half = f64::from(inset);
    let (x, y) = (f64::from(bounds.x), f64::from(bounds.y) - moved);
    let (w, h) = (f64::from(bounds.width), f64::from(bounds.height));
    let logical = radii.map(|radius| (f64::from(radius) - half).max(0.0));
    let Some(line) = QtPath::rounded_box(
        [x + half, y + half, w - half - half, h - half - half],
        logical.map(|radius| [radius; 2]),
        QtBoxPath::TopClockwise,
    ) else {
        return false;
    };
    let [left, top, right, bottom] =
        [x + half, y + half, x + w - half, y + h - half].map(|v| v * s);
    let centre = logical.map(|radius| radius * s);
    // Qt's pen below a pixel is a line two device pixels thick across its
    // centre line: it lays nothing beyond one pixel either side of it.
    let outer = [left - 1.0, top - 1.0, right + 1.0, bottom + 1.0];
    let inner = [left + 1.0, top + 1.0, right - 1.0, bottom - 1.0];
    let path = Round {
        edges: [left, top, right, bottom],
        radii: centre,
    };
    let floor = |v: f64| v.floor() as i32;
    let ceil = |v: f64| v.ceil() as i32;
    let [outer_left, outer_top, outer_right, outer_bottom] = outer;
    let (mut columns, mut rows) = (
        (floor(outer_left), ceil(outer_right)),
        (floor(outer_top), ceil(outer_bottom)),
    );
    if let Some(widget) = crate::scale::widget() {
        let (first, end) = span(widget.x, widget.width, scale);
        let (upper, lower) = span(widget.y - crate::scale::scrolled(), widget.height, scale);
        columns = (columns.0.max(first as i32), columns.1.min(end as i32));
        rows = (rows.0.max(upper as i32), rows.1.min(lower as i32));
    }
    if columns.0 >= columns.1 || rows.0 >= rows.1 {
        return true;
    }
    let wide = |v: i32| i64::from(v);
    let clip = DevicePixels::new(
        wide(columns.0),
        wide(rows.0),
        wide(columns.1).saturating_sub(1),
        wide(rows.1).saturating_sub(1),
    );
    // A device round the pen wider than its reach, so that no line of it
    // is cut where the window's edge would not cut it.
    let device = DevicePixels::new(
        wide(floor(outer_left)).saturating_sub(2),
        wide(floor(outer_top)).saturating_sub(2),
        wide(ceil(outer_right)).saturating_add(2),
        wide(ceil(outer_bottom)).saturating_add(2),
    );
    let Some(pen) = qt_pen_path(
        &line,
        s,
        [0.0, 0.0],
        f64::from(pen_width),
        QtPenJoin::Bevel,
        device,
        clip,
    ) else {
        return false;
    };
    let [top_left, top_right, bottom_right, bottom_left] = centre;
    // Each corner: its pen's radius; the pixels it may cross (first column,
    // first row, end column, end row); its circles' centre; the side of the
    // centre it lies on along x and along y.
    let corners = [
        (
            top_left,
            [
                floor(outer_left),
                floor(outer_top),
                ceil(left + top_left),
                ceil(top + top_left),
            ],
            (left + top_left, top + top_left),
            (-1.0, -1.0),
        ),
        (
            top_right,
            [
                floor(right - top_right),
                floor(outer_top),
                ceil(outer_right),
                ceil(top + top_right),
            ],
            (right - top_right, top + top_right),
            (1.0, -1.0),
        ),
        (
            bottom_right,
            [
                floor(right - bottom_right),
                floor(bottom - bottom_right),
                ceil(outer_right),
                ceil(outer_bottom),
            ],
            (right - bottom_right, bottom - bottom_right),
            (1.0, 1.0),
        ),
        (
            bottom_left,
            [
                floor(outer_left),
                floor(bottom - bottom_left),
                ceil(left + bottom_left),
                ceil(outer_bottom),
            ],
            (left + bottom_left, bottom - bottom_left),
            (-1.0, 1.0),
        ),
    ];
    let cuts = |pick: fn([i32; 4]) -> [i32; 2], from: i32| {
        corners.map(|(radius, square, ..)| {
            if radius > 0.0 {
                pick(square)
            } else {
                [from; 2]
            }
        })
    };
    let breaks = |edges: [f64; 6], cuts: [[i32; 2]; 4], (from, to): (i32, i32)| {
        let mut at = [from; 22];
        let values = edges
            .iter()
            .flat_map(|edge| [floor(*edge), floor(*edge).saturating_add(1)])
            .chain(cuts.into_iter().flatten())
            .chain([from, to]);
        for (slot, value) in at.iter_mut().zip(values) {
            *slot = value.clamp(from, to);
        }
        at.sort_unstable();
        at
    };
    // Every device column (row) the pen may lay on a run of its own.
    let across = breaks(
        [outer_left, outer_right, left, right, inner[0], inner[2]],
        cuts(|[a, _, c, _]| [a, c], columns.0),
        columns,
    );
    let down = breaks(
        [outer_top, outer_bottom, top, bottom, inner[1], inner[3]],
        cuts(|[_, b, _, d]| [b, d], rows.0),
        rows,
    );
    // The pen's passes over a pixel, and the part of it the fill covers
    // (none without a fill).
    let filling = fill.is_some();
    let laid = |i: i32, j: i32| pen.at(wide(i), wide(j));
    let under = |i: i32, j: i32| {
        let (path_x, path_y) = path.overlaps(i, j);
        if filling { path_x * path_y } else { 0.0 }
    };
    // A pixel of a corner wholly on the corner's side of its circle's
    // centre that the fill's edge does not cross is wholly in the fill or
    // out of it; only one it crosses is sampled.
    let sampled = |i: i32, j: i32, radius: f64, (cx, cy): (f64, f64), (sx, sy): (f64, f64)| {
        if !filling {
            return 0.0;
        }
        let (x0, y0) = (f64::from(i), f64::from(j));
        let (x1, y1) = (x0 + 1.0, y0 + 1.0);
        let beside = |low: f64, high: f64, c: f64, side: f64| {
            if side < 0.0 { high <= c } else { low >= c }
        };
        if beside(x0, x1, cx, sx) && beside(y0, y1, cy, sy) {
            let near = |low: f64, high: f64, c: f64| (low - c).abs().min((high - c).abs());
            let far = |low: f64, high: f64, c: f64| (low - c).abs().max((high - c).abs());
            if near(x0, x1, cx).hypot(near(y0, y1, cy)) >= radius {
                return 0.0;
            }
            if far(x0, x1, cx).hypot(far(y0, y1, cy)) <= radius {
                return 1.0;
            }
        }
        let n = f64::from(CORNER_SAMPLES);
        let at = |pixel: i32, k: i32| f64::from(pixel) + (f64::from(k) + 0.5) / n;
        let mut inside = 0_u32;
        for (a, b) in (0..CORNER_SAMPLES).flat_map(|a| (0..CORNER_SAMPLES).map(move |b| (a, b))) {
            inside = inside.saturating_add(u32::from(path.holds(at(i, a), at(j, b))));
        }
        f64::from(inside) / (n * n)
    };
    // The fill's colour under the pen; `under` is none without a fill.
    let below = fill.unwrap_or(color);
    let model = |c: Color| native_theme::Color::new(c.r, c.g, c.b, c.a);
    // The cells of `(i0, i1)` by `(j0, j1)`, each pixel of them with the
    // pen's passes over the first and `under` of it in the fill.
    let mut paint = |(i0, i1): (i32, i32), (j0, j1): (i32, i32), under: f64| {
        let (first, top) = (wide(i0), wide(j0));
        let passes = pen.at(first, top);
        // Over the whole of an opaque fill the pixel's ground is known: the
        // pen's passes over it in Qt's 8-bit arithmetic give its colour.
        let laid_over = (filling && under >= 1.0 && below.a >= 1.0 && !passes.is_empty())
            .then(|| {
                let ground =
                    qt_raster_composite([0; 3], qt_raster_source8(model(below), 1.0)?, &[255])?;
                qt_raster_composite(ground, qt_raster_source8(model(color), 1.0)?, passes)
            })
            .flatten();
        let pen = f64::from(color.a) * f64::from(pen.coverage(first, top)) / 255.0;
        let ground = f64::from(below.a) * under;
        let alpha = 1.0 - (1.0 - ground) * (1.0 - pen);
        if alpha <= 0.0 {
            return;
        }
        // The pen over the fill, as one colour.
        let mix = |under: f32, line: f32| {
            ((f64::from(under) * ground * (1.0 - pen) + f64::from(line) * pen) / alpha) as f32
        };
        let cell_color = match laid_over {
            Some([r, g, b]) => Color::from_rgb8(r, g, b),
            None => Color::from_rgba(
                mix(below.r, color.r),
                mix(below.g, color.g),
                mix(below.b, color.b),
                alpha as f32,
            ),
        };
        let logical = |v: i32| (f64::from(v) / s) as f32;
        let cell = Rectangle {
            x: logical(i0),
            y: (f64::from(j0) / s + moved) as f32,
            width: logical(i1) - logical(i0),
            height: logical(j1) - logical(j0),
        };
        renderer.fill_quad(quad(cell, Border::default()), ink(cell_color));
    };
    for x in across.windows(2) {
        let &[i0, i1] = x else { continue };
        if i0 >= i1 {
            continue;
        }
        for y in down.windows(2) {
            let &[j0, j1] = y else { continue };
            if j0 >= j1 {
                continue;
            }
            let cornered = corners.iter().find(|(radius, [a, b, c, d], ..)| {
                *radius > 0.0 && i0 >= *a && i0 < *c && j0 >= *b && j0 < *d
            });
            if let Some((radius, _, centre, side)) = cornered {
                for i in i0..i1 {
                    for j in j0..j1 {
                        let (next, below) = (i.saturating_add(1), j.saturating_add(1));
                        paint(
                            (i, next),
                            (j, below),
                            sampled(i, j, *radius, *centre, *side),
                        );
                    }
                }
            } else if i0.saturating_add(1) == i1 || j0.saturating_add(1) == j1 {
                // A run one pixel across, where the pen may lay: its pixels
                // in runs of one colour along it.
                let along_x = i1.saturating_sub(i0) >= j1.saturating_sub(j0);
                let ((from, to), (first, end)) = if along_x {
                    ((i0, i1), (j0, j1))
                } else {
                    ((j0, j1), (i0, i1))
                };
                for k in first..end {
                    let place = |m: i32| if along_x { (m, k) } else { (k, m) };
                    let cover_at = |m: i32| {
                        let (i, j) = place(m);
                        (laid(i, j), under(i, j))
                    };
                    let (mut start, mut last) = (from, cover_at(from));
                    for m in from.saturating_add(1)..=to {
                        let now = (m < to).then(|| cover_at(m));
                        if now != Some(last) {
                            let (a, b) = (place(start), place(m));
                            let (i, j) = (a.0, a.1);
                            let (cells_x, cells_y) = if along_x {
                                ((i, b.0), (j, j.saturating_add(1)))
                            } else {
                                ((i, i.saturating_add(1)), (j, b.1))
                            };
                            paint(cells_x, cells_y, last.1);
                            if let Some(now) = now {
                                (start, last) = (m, now);
                            }
                        }
                    }
                }
            } else {
                // Wider runs lie beyond the pen's reach.
                paint((i0, i1), (j0, j1), under(i0, j0));
            }
        }
    }
    true
}

/// Where a straight line a pen draws `width` wide at `at` across it
/// (logical, from the window's origin; [`PenAt`] says which coordinate of
/// the line) lies at `scale` physical pixels per logical one where it is
/// narrower than a physical pixel: on the physical pixel `floor(scale ×
/// at)`, computed in `f64` with the scale as stated ([`device_scale`]), at
/// the share `width × scale` of its alpha, as KDE draws such a line below
/// scale 1, without anti-aliasing, also where no pixel's centre lies within
/// the line (probes P18 and P21d: the tab's focus line, the grid, the
/// separators, the slider's marks, every scale 0.9 to 0.2; the ruling on
/// scales below 1, rule A, and its part 2, PEN). `None` where the line is a
/// pixel wide or wider, or the scale or `at` not finite.
pub(crate) fn thin_pen(width: f32, at: f32, scale: f32) -> Option<(f64, f32)> {
    let share = width * scale;
    (scale.is_finite() && scale > 0.0 && at.is_finite() && share > 0.0 && share < 1.0)
        .then(|| ((device_scale(scale) * f64::from(at)).floor(), share))
}

/// Which coordinate across a straight line [`thin_pen`] places it by, as
/// KDE's line of that kind is measured (the ruling on scales below 1, part
/// 2, section 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PenAt {
    /// Where the line is drawn, its row at scale 1: the tab's line (K164,
    /// K252), a separator (K239), a focus line, a slider's mark (K130), a
    /// header's separator between two sections and the line after the last
    /// section, the header's empty rest's own on its first column
    /// (`QHeaderView`, probe F5, K429: 28 of 28 readings; probe H2,
    /// K458).
    Drawn,
    /// Half its width on: a table's grid (K152).
    Middle,
}

/// The straight line on `line` (in the window, a scroll area's move taken
/// off y as [`depths`] does) as [`thin_pen`] draws it at `scale`, an
/// upright one across x, else across y, placed by `at`: the pixel it lies
/// on, as wide as `line` along it, and the share of its alpha. `None` where
/// the line is a pixel wide or wider.
pub(crate) fn pen_line(
    line: Rectangle,
    upright: bool,
    at: PenAt,
    scale: f32,
) -> Option<(Rectangle, f32)> {
    let moved = if upright {
        0.0
    } else {
        crate::scale::scrolled()
    };
    let (start, width) = if upright {
        (line.x, line.width)
    } else {
        (line.y - moved, line.height)
    };
    let place = match at {
        PenAt::Drawn => start,
        PenAt::Middle => start + width / 2.0,
    };
    let (pixel, share) = thin_pen(width, place, scale)?;
    let at = (pixel / device_scale(scale)) as f32;
    let thin = if upright {
        Rectangle {
            x: at,
            width: 1.0 / scale,
            ..line
        }
    } else {
        Rectangle {
            y: at + moved,
            height: 1.0 / scale,
            ..line
        }
    };
    Some((thin, share))
}

/// `line`, a straight line a pen draws in `color`, upright or not, as
/// [`pen_line`] draws it, placed by `at`, at the scale drawn at now where
/// it is narrower than a physical pixel, else as it is: its bounds and
/// colour.
pub(crate) fn pen_drawn(
    line: Rectangle,
    upright: bool,
    at: PenAt,
    color: Color,
) -> (Rectangle, Color) {
    match pen_line(line, upright, at, crate::scale::current()) {
        Some((thin, share)) => (thin, color.scale_alpha(share)),
        None => (line, color),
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

/// What [`paint_part`] lays over the pixels the edge of `look`'s box
/// crosses, which the outer shadows' cells there are cut by (S §4): its
/// fill `fill` from where it ends under the line, and a line of one width
/// and colour as [`stroke`] draws it at `scale`, none where the two are
/// `one_shape`. A line of its own on each side counts for nothing: the fill
/// is taken to reach the edge.
fn laid_over(look: &Look, fill: Option<Color>, one_shape: bool, scale: f32) -> Over {
    let line = match &look.line {
        Some(Lines::Uniform { width, color, .. }) if !one_shape => {
            let (_, share) = band(*width, scale);
            Some(f64::from(color.a * share))
        }
        _ => None,
    };
    let fill = fill.map(|fill| {
        let [inset, ..] = look.fill_insets();
        let inset = if line.is_some() { inset * scale } else { 0.0 };
        (f64::from(fill.a), f64::from(inset))
    });
    Over { fill, line }
}

/// The quads of a per-side line, `widths` and `colors` top, right, bottom,
/// left, along the inside of the edge of `bounds` with corners of `radii`,
/// at `scale`, each in its colour at the share of its alpha it is drawn at:
/// below scale 1 in a frame whose painter states it a column of its own,
/// with square corners, as [`pen_sides`] gives them; elsewhere below 1 as
/// [`pen_line_sides`] gives them; where neither gives them, as [`sides`]
/// lays the sides' bands ([`band`]).
fn side_lines(
    bounds: Rectangle,
    radii: [f32; 4],
    widths: [f32; 4],
    colors: [Option<Color>; 4],
    scale: f32,
) -> Vec<(Rectangle, Color)> {
    let pens = if crate::scale::frame_column() {
        (radii == [0.0; 4])
            .then(|| pen_sides(bounds, widths, colors, scale))
            .flatten()
    } else {
        pen_line_sides(bounds, radii, widths, colors, scale)
    };
    pens.unwrap_or_else(|| sides(bounds, widths.map(|width| band(width, scale)), colors))
}

/// The quads of each side of a per-side line 1 wide, `widths` and `colors`
/// top, right, bottom, left, along the inside of the edge of `bounds`,
/// below scale 1 as Qt's antialiased 1 px pen draws the line of a frame
/// whose painter states it a column of its own
/// ([`crate::scale::with_frame_column`]; probe G9, K452: K167's side line
/// at x 116.5 of a view 117 wide): a band one physical pixel wide centred
/// half a logical pixel inside the edge, each physical pixel at the share
/// `scale` of the alpha times the part of it the band covers, cut to the
/// device span ([`span`]) of the side's own logical pixel, the frame's,
/// which leaves no line where that pixel has no physical one (0.6), and
/// along the side to the span of `bounds`, within the widget's its painter
/// states ([`crate::scale::with_widget`]). `None` at scale 1 and above, or
/// where a side is drawn at another width.
fn pen_sides(
    bounds: Rectangle,
    widths: [f32; 4],
    colors: [Option<Color>; 4],
    scale: f32,
) -> Option<Vec<(Rectangle, Color)>> {
    let drawn = widths
        .iter()
        .zip(colors)
        .filter(|(width, color)| **width > 0.0 && color.is_some());
    if !(scale.is_finite() && scale > 0.0 && scale < 1.0)
        || drawn
            .clone()
            .any(|(width, _)| pen_inset(*width, LineAlign::Inside) != Some(0.5))
    {
        return None;
    }
    let mut quads = Vec::with_capacity(8);
    let s = device_scale(scale);
    let moved = crate::scale::scrolled();
    let widget = crate::scale::widget().unwrap_or(bounds);
    let (x, y) = (bounds.x, bounds.y - moved);
    let (right, bottom) = (x + bounds.width, y + bounds.height);
    let within = |(from, to): (f64, f64), (low, high): (f64, f64)| (from.max(low), to.min(high));
    let columns = within(
        span(bounds.x, bounds.width, scale),
        span(widget.x, widget.width, scale),
    );
    let rows = within(
        span(y, bounds.height, scale),
        span(widget.y - moved, widget.height, scale),
    );
    let [top_color, right_color, bottom_color, left_color] = colors;
    let [top_width, right_width, bottom_width, left_width] = widths;
    // Each side: its colour, its pixel (logical), whether it runs across
    // (along x) and the span along it.
    let lines = [
        (top_color.filter(|_| top_width > 0.0), y, false, columns),
        (
            right_color.filter(|_| right_width > 0.0),
            right - 1.0,
            true,
            rows,
        ),
        (
            bottom_color.filter(|_| bottom_width > 0.0),
            bottom - 1.0,
            false,
            columns,
        ),
        (left_color.filter(|_| left_width > 0.0), x, true, rows),
    ];
    for (color, at, upright, (from, to)) in lines {
        let Some(color) = color else { continue };
        let centre = s * (f64::from(at) + 0.5);
        let (first, end) = span(at, 1.0, scale);
        let mut pixel = first;
        while pixel < end {
            let cover = ((pixel + 1.0).min(centre + 0.5) - pixel.max(centre - 0.5)).max(0.0);
            if cover > 0.0 && to > from {
                let alpha = (f64::from(scale) * cover) as f32;
                let logical = |v: f64| (v / s) as f32;
                let cell = if upright {
                    Rectangle {
                        x: logical(pixel),
                        y: logical(from) + moved,
                        width: logical(pixel + 1.0) - logical(pixel),
                        height: logical(to) - logical(from),
                    }
                } else {
                    Rectangle {
                        x: logical(from),
                        y: logical(pixel) + moved,
                        width: logical(to) - logical(from),
                        height: logical(pixel + 1.0) - logical(pixel),
                    }
                };
                quads.push((cell, color.scale_alpha(alpha)));
            }
            pixel += 1.0;
        }
    }
    Some(quads)
}

/// The quads of each side of a per-side line, `widths` and `colors` top,
/// right, bottom, left, along the inside of the edge of `bounds`, below
/// scale 1 as KDE draws a frame's one-sided line narrower than a physical
/// pixel there: a pen line on its middle ([`pen_line`], [`PenAt::Middle`];
/// K404: a header's bottom line on floor(s × 189.5), 94 at 0.5, at alpha
/// about s), the top and bottom across the whole width, the left and right
/// between them, as [`sides`] lays them. `None` at scale 1 and above, where
/// a side is a physical pixel wide or wider, or where one ends at a rounded
/// corner of `radii`.
fn pen_line_sides(
    bounds: Rectangle,
    radii: [f32; 4],
    widths: [f32; 4],
    colors: [Option<Color>; 4],
    scale: f32,
) -> Option<Vec<(Rectangle, Color)>> {
    if !(scale.is_finite() && scale > 0.0 && scale < 1.0) {
        return None;
    }
    let [top_left, top_right, bottom_right, bottom_left] = radii.map(|radius| radius > 0.0);
    // Each side's two corners.
    let ends = [
        top_left || top_right,
        top_right || bottom_right,
        bottom_right || bottom_left,
        bottom_left || top_left,
    ];
    let [top, right, bottom, left] = widths.map(|width| if width > 0.0 { width } else { 0.0 });
    let inner = grown(bounds, [-top, -right, -bottom, -left]);
    let rects = [
        (
            Rectangle {
                height: top,
                ..bounds
            },
            false,
        ),
        (
            Rectangle {
                x: inner.x + inner.width,
                y: inner.y,
                width: right,
                height: inner.height,
            },
            true,
        ),
        (
            Rectangle {
                y: inner.y + inner.height,
                height: bottom,
                ..bounds
            },
            false,
        ),
        (
            Rectangle {
                x: bounds.x,
                y: inner.y,
                width: left,
                height: inner.height,
            },
            true,
        ),
    ];
    let mut lines = Vec::with_capacity(4);
    for (((rect, upright), color), cornered) in rects.into_iter().zip(colors).zip(ends) {
        let Some(color) = color.filter(|_| rect.width > 0.0 && rect.height > 0.0) else {
            continue;
        };
        if cornered {
            return None;
        }
        let (thin, share) = pen_line(rect, upright, PenAt::Middle, scale)?;
        lines.push((thin, color.scale_alpha(share)));
    }
    Some(lines)
}

/// One quad for each side of `bands`, its width and the share of its alpha
/// it is drawn at ([`band`]), in `colors` at that share, top, right,
/// bottom, left, inside `outer`: the top and bottom bands across the whole
/// width, the left and right between them, so no two overlap.
fn sides(
    outer: Rectangle,
    bands: [(f32, f32); 4],
    colors: [Option<Color>; 4],
) -> Vec<(Rectangle, Color)> {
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
    let mut lines = Vec::with_capacity(4);
    for ((side, (width, share)), color) in quads.into_iter().zip(bands).zip(colors) {
        if let Some(color) = color.filter(|_| width > 0.0) {
            lines.push((side, color.scale_alpha(share)));
        }
    }
    lines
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
pub(crate) fn painted_bounds(bounds: Rectangle, look: &Look) -> Rectangle {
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

/// The shadows `layers` of the box `bounds`, its corners of `radii` as iced
/// draws them, under what the part lays `over` them, each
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
    radii: [f32; 4],
    layers: &[ShadowLayer],
    over: Over,
) {
    if layers.is_empty() {
        return;
    }
    let scale = crate::scale::current();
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
    let snap = crate::scale::stated().is_none();
    let _not_drawn = shadow::draw(&part, &layers, over, |cells: &Cells| {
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

/// `content` on a box drawn as `look`, as [`part_box`] draws a part: a
/// ground the crate lays under its own widgets lies where the painter puts
/// a part, on the box's device span below scale 1 (rule CHILD).
pub(crate) fn look_box<'a, Message, Renderer>(
    look: Look,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(PartBox {
        look,
        content: content.into(),
    })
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
            crate::scale::with_widget(bounds, || paint_part(renderer, bounds, &self.look));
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
pub(crate) mod tests;
