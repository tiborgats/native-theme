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
    CornerRadius, Corners, IndicatorFill, IndicatorPass, Paint, PartStated, PartStyle, ShadowLayer,
    Stroke, StrokeAlign, TextStyle, WidgetState,
};

use crate::fade::{looks, mix_colors};
use crate::mapping::borders::{corner_radii, line_align};
use crate::mapping::ramp::Ramp;
use crate::opacity::ink;
use crate::scale::{device_scale, on_pixels, span};
use crate::shadow::{self, Cells, Over, Shape};
use crate::toolkit::styles::{composite_over, faded_as_one};
use crate::{LineAlign, Mapped, Unmapped, fill_of, text_color_of, to_color};

pub(crate) mod bar;
pub(crate) mod form;
pub(crate) mod pixels;

use self::pixels::whole_length;

/// How far off each other, in logical pixels, a layout's sums leave two
/// lengths that are the same ([`Look::circle_in`]).
const CIRCLE_TOLERANCE: f32 = 0.01;

/// What [`paint_part`] draws of a part, read from its style
/// ([`Look::of`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Look {
    /// The fill; `None` where the part states none. A gradient's colour
    /// halfway along, where one colour stands for it.
    fill: Option<Color>,
    /// The gradient the fill is, where it is one.
    ramp: Option<Ramp>,
    /// Whether the corners follow the continuous curve
    /// (`CornerCurve::Continuous`).
    continuous: bool,
    /// The corners' radii, top left, top right, bottom right, bottom left.
    radii: [f32; 4],
    /// The stroke; `None` where there is none to draw.
    line: Option<Lines>,
    /// The stroke as stated where `line` is not all of it: each side its
    /// own, or a translucent one over a gradient, `line` the one iced's
    /// border draws for it, or none ([`form`]).
    sides: Option<Lines>,
    /// The opacity a gradient and the line of `sides` over it are faded by
    /// as one, each colour's alpha times it: the line hides as much of the
    /// fill as its alpha as stated. `None` where each has its own colour.
    as_one: Option<f32>,
    /// How far inside the edge the stroke's centre line lies
    /// (`PartStyle::stroke_inset`); `None`: half its width.
    inset: Option<f32>,
    /// Whether the fill and the stroke are cut to the part's box on whole
    /// device pixels (`PartStyle::clip`, `PartClip::DevicePixelBox`).
    clip: bool,
    /// The shadows, front to back.
    shadows: Arc<[ShadowLayer]>,
    /// The colour of the content's text; `None` where the part states none.
    pub(crate) text: Option<Color>,
    /// The stroke's colour is the one iced is handed, already laid over the
    /// fill ([`Look::of_style`]). Under Qt's raster rule a translucent one
    /// lies on no fill; under none the fill and the stroke are iced's one
    /// quad ([`paint_part`]).
    given: bool,
    /// The opacity the whole part is drawn at ([`Look::at_opacity`]): 1 but
    /// for a disabled part its theme dims.
    opacity: f32,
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
    /// Whether the part states its fill and stroke cut to its box on whole
    /// device pixels (`PartStyle::clip`, `PartClip::DevicePixelBox`).
    pub(crate) fn clips(&self) -> bool {
        self.clip
    }

    /// The look of `part`, the part at `home`, whose content's text is
    /// `text`. No line fails it (spec I1, I2, C10): a per-side stroke, a
    /// gradient and the continuous curve are drawn as stated where the
    /// window's scale is ([`form`]). Where it is not, the stroke is as
    /// [`Stroke::prevailing`] reduces it, and one that does not reduce and
    /// that ends in a rounded corner, or runs round one of a part with no
    /// opaque fill, is drawn as no line, the fill, the corners and the
    /// shadows kept, as `styles::*` draw one their border cannot hold.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] at `home` where the part states a value the painter
    /// cannot draw: a fill of gradients alone that come to no one linear
    /// gradient, a stroke whose side is painted in layers, a radius of a
    /// kind iced has no form for, a shadow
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
        let (line, sides) = form::stated_lines(part, home)?;
        let fill = fill_of(part, home)?;
        Ok(Self {
            fill,
            ramp: fill.and_then(|_| Ramp::of(&part.fill)),
            continuous: form::is_continuous(part),
            radii,
            line,
            sides,
            as_one: None,
            inset: stroke_inset_of(part, home)?,
            clip: clip_of(part, home)?,
            shadows: shadows_of(part, home)?,
            text: text.and_then(text_color_of),
            given: false,
            opacity: 1.0,
        }
        .held())
    }

    /// This look drawn at `opacity`, its fill, its stroke and its shadows as
    /// one part ([`paint_part`], [`crate::opacity::with_opacity`]); its
    /// content is not dimmed by it.
    pub(crate) fn at_opacity(self, opacity: f32) -> Self {
        Self { opacity, ..self }
    }

    /// The opacity the part is drawn at.
    pub(crate) fn opacity(&self) -> f32 {
        self.opacity
    }

    /// This look with a per-side line its corners cannot hold as quads kept
    /// apart ([`Self::sides`]): one that would end in a rounded corner or
    /// change there, and one round a corner of a part with no opaque fill,
    /// under which it is drawn ([`paint_part`]).
    fn held(mut self) -> Self {
        let held = match &self.line {
            Some(Lines::Sides { widths, colors, .. }) => {
                match round_sides(*widths, *colors, self.radii) {
                    RoundSides::Apart => true,
                    RoundSides::Round(_) => {
                        self.ramp.is_none() && self.fill.is_some_and(|fill| fill.a == 1.0)
                    }
                    RoundSides::Cut => false,
                }
            }
            _ => true,
        };
        if !held {
            self.sides = self.line.take();
        }
        self
    }

    /// Whether the line runs all round, opaque, in the fill's own colour, as
    /// a selected row's: fill and line are then one shape on the part's box.
    /// Drawn apart, the pixels of a round corner that both cover in part
    /// would let what is under the part through.
    fn line_is_fill(&self) -> bool {
        self.ramp.is_none()
            && self.sides.is_none()
            && matches!(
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
    /// Under no raster rule such a line over no inner shadow is one quad with
    /// its fill, which ends where iced ends it: at the line's inner edge on
    /// `wgpu`, under the whole line on `tiny-skia`.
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
                    under_line(*width, *align, self.inset)
                }; 4]
            }
            Some(Lines::Uniform { align, .. } | Lines::Sides { align, .. }) => self
                .line_sides()
                .map(|width| under_line(width, *align, self.inset)),
            None => [0.0; 4],
        }
    }

    /// This look with its line, where it is one all round, a whole number of
    /// physical pixels wide ([`whole_length`]), as a line with sides of its
    /// own is drawn; `None` where it is as it stands.
    fn on_whole_pixels(&self) -> Option<Self> {
        let Some(Lines::Uniform {
            width,
            color,
            align,
        }) = &self.line
        else {
            return None;
        };
        let whole = whole_length(*width);
        (whole != *width).then(|| Self {
            line: Some(Lines::Uniform {
                width: whole,
                color: *color,
                align: *align,
            }),
            ..self.clone()
        })
    }

    /// The look of a style function's answer: its fill `background`, its
    /// `border` as iced draws it, inside the bounds in the colour iced is
    /// handed, laid `align` as the theme's part at that state lays its line
    /// (`Inside` for a style function with no part behind it), and
    /// `shadows` under it (none where empty).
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
        let (fill, ramp) = match background {
            Some(Background::Color(color)) => (Some(color), None),
            Some(Background::Gradient(gradient)) => {
                let ramp = Ramp::of_iced(&gradient);
                (Some(ramp.middle()), Some(ramp))
            }
            None => (None, None),
        };
        Self {
            fill,
            ramp,
            continuous: false,
            radii: [r.top_left, r.top_right, r.bottom_right, r.bottom_left],
            line,
            sides: None,
            as_one: None,
            inset: None,
            clip: false,
            shadows,
            text: None,
            given: true,
            opacity: 1.0,
        }
    }

    /// This look with its stroke's centre line `inset` inside the edge
    /// (`PartStyle::stroke_inset`; `None`: half its width): a style
    /// function's answer drawn for the part that states it.
    pub(crate) fn with_inset(self, inset: Option<f32>) -> Self {
        Self { inset, ..self }
    }

    /// The fill; `None` where the part states none.
    pub(crate) fn fill(&self) -> Option<Color> {
        self.fill
    }

    /// The fill as iced's own widgets take it, a gradient as iced's.
    pub(crate) fn background(&self) -> Option<Background> {
        (self.ramp.as_ref().map(Ramp::background)).or(self.fill.map(Background::Color))
    }

    /// This look with `fill` in place of its own: a busy bar's second
    /// stripes (K56).
    pub(crate) fn with_fill(self, fill: Color) -> Self {
        Self {
            fill: Some(fill),
            ramp: None,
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
        let smaller = |line: Lines| match line {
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
        };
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
            ramp: (self.ramp).map(|ramp| ramp.mapped(|color| color.scale_alpha(share))),
            radii: self.radii.map(|radius| radius * share),
            line: self.line.map(smaller),
            sides: self.sides.map(smaller),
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
        let ramp = Self::mixed_ramp(fill);
        let fill = mix_colors(&fills);
        let sides = self.mixed_sides(line);
        let as_one = if line.iter().all(|(look, _)| look.as_one == self.as_one) {
            self.as_one
        } else {
            // One in its own colour is at its full strength.
            let each = line.iter().map(|(look, w)| (look.as_one, *w));
            Some(each.map(|(o, w)| o.map_or(w, |o| o * w)).sum())
        };
        let line = mix_lines(line, |look| look.line.as_ref()).unwrap_or_else(|| self.line.clone());
        Self {
            fill,
            ramp,
            line,
            sides,
            as_one,
            ..self
        }
    }

    /// This look with nothing drawn: its corners alone.
    pub(crate) fn cleared(self) -> Self {
        Self {
            fill: None,
            ramp: None,
            line: None,
            sides: None,
            as_one: None,
            shadows: Arc::from([]),
            ..self
        }
    }

    /// This look with the corners and their curve, the way its line lies and
    /// the cut at its box of `shape`.
    pub(crate) fn in_shape_of(self, shape: &Self) -> Self {
        Self {
            continuous: shape.continuous,
            radii: shape.radii,
            inset: shape.inset,
            clip: shape.clip,
            ..self
        }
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

    /// The bottom line [`Self::without_bottom_line`] takes off, a look of its
    /// own that draws nothing else; `None` where the look has none.
    pub(crate) fn bottom_line_alone(&self) -> Option<Self> {
        let (_, line) = self.clone().without_bottom_line();
        let (width, color) = line?;
        Some(Self {
            fill: None,
            ramp: None,
            sides: None,
            radii: [0.0; 4],
            line: Some(Lines::Sides {
                widths: [0.0, 0.0, width, 0.0],
                colors: [None, None, Some(color), None],
                align: LineAlign::Inside,
            }),
            shadows: Arc::from([]),
            ..self.clone()
        })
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
    #[cfg(any(test, feature = "iced_aw"))]
    pub(crate) fn shadows(&self) -> Arc<[ShadowLayer]> {
        Arc::clone(&self.shadows)
    }

    /// Whether a line is drawn: none where the part states none or one of no
    /// width.
    pub(crate) fn draws_line(&self) -> bool {
        self.whole_line().is_some()
    }

    /// Whether the part's line would end in one of its round corners, or
    /// change there, so that no quad draws it ([`Self::held`]).
    pub(crate) fn line_ends_round(&self) -> bool {
        self.sides.is_some() && self.line.is_none()
    }

    /// The fill as it is drawn: none where it is clear.
    fn drawn_fill(&self) -> Option<Color> {
        self.fill.filter(|fill| fill.a > 0.0)
    }

    /// Whether any of the fill is drawn: a gradient may be clear halfway.
    fn draws_fill(&self) -> bool {
        match &self.ramp {
            Some(ramp) => ramp.stops().iter().any(|(_, color)| color.a > 0.0),
            None => self.drawn_fill().is_some(),
        }
    }

    /// Whether anything is drawn: a fill, a line or a shadow that is not
    /// clear, the macOS presets' hovered row's fill being one that is; the
    /// painter draws nothing where this says so ([`paint_part`]). A layer
    /// opened for a look that draws nothing stays empty, and iced's wgpu
    /// renderer (iced_graphics 0.14.0 `src/layer.rs`, `Stack::merge`) takes
    /// an empty layer that lies among layers of one clip for one of them and
    /// draws what they hold cut to the empty one's clip: no layer is made
    /// for it.
    pub(crate) fn draws(&self) -> bool {
        let line = match self.whole_line() {
            Some(Lines::Uniform { width, color, .. }) => *width > 0.0 && color.a > 0.0,
            Some(Lines::Sides { widths, colors, .. }) => (widths.iter().zip(colors))
                .any(|(width, color)| *width > 0.0 && color.is_some_and(|color| color.a > 0.0)),
            None => false,
        };
        self.draws_fill() || line || self.shadows.iter().any(|layer| layer.color.a > 0.0)
    }

    /// The widest side of the line drawn; 0 where none is.
    pub(crate) fn line_width(&self) -> f32 {
        match self.whole_line() {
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

    /// How far in from the part's edge its line reaches on each side, top,
    /// right, bottom, left; 0 on a side none is drawn on.
    fn line_reach(&self) -> [f32; 4] {
        self.line_sides().map(|width| {
            if width > 0.0 {
                under_line(width, LineAlign::Outside, self.inset)
            } else {
                0.0
            }
        })
    }

    /// The width of the line drawn on each side, top, right, bottom, left;
    /// 0 on a side none is drawn on.
    pub(crate) fn line_sides(&self) -> [f32; 4] {
        match self.whole_line() {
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

    /// The width and the colour of the line drawn on `side`, counted top,
    /// right, bottom, left; `None` where none is drawn there.
    pub(crate) fn line_on(&self, side: usize) -> Option<(f32, Color)> {
        let (width, color) = match self.whole_line()? {
            Lines::Uniform { width, color, .. } => (*width, *color),
            Lines::Sides { widths, colors, .. } => {
                (*widths.get(side)?, colors.get(side).copied().flatten()?)
            }
        };
        (width > 0.0).then_some((width, color))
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

    /// This look as it fills a box of `size`: where that is as wide as high
    /// and every corner reaches half its side, a circle, its corners
    /// circular whatever curve they state; the continuous curve, cut at half
    /// the height, is none in a square.
    pub(crate) fn circle_in(self, size: Size) -> Self {
        let half = size.height / 2.0;
        let square = (size.width - size.height).abs() < CIRCLE_TOLERANCE;
        let is_circle = square
            && (self.radii)
                .iter()
                .all(|radius| *radius > half - CIRCLE_TOLERANCE);
        Self {
            continuous: self.continuous && !is_circle,
            ..self
        }
    }

    /// This look with its fill, where it has one, composited over `under`,
    /// the opaque colour it lies on.
    pub(crate) fn filled_over(self, under: Color) -> Self {
        Self {
            fill: self.fill.map(|fill| composite_over(fill, under)),
            ramp: (self.ramp).map(|ramp| ramp.mapped(|color| composite_over(color, under))),
            ..self
        }
    }

    /// This look, a disabled part's, [`Self::faded_over`] `backdrop` where
    /// the part at rest is drawn as `rest`, the same; another is the look
    /// the theme states for the disabled part, which no opacity dims.
    pub(crate) fn dimmed_over(self, rest: &Self, backdrop: Color, opacity: f32) -> Self {
        if self == *rest {
            self.faded_over(backdrop, opacity)
        } else {
            self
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
        let ramp = (self.ramp).map(|ramp| ramp.mapped(|color| fade(backdrop, color)));
        let under = fill.unwrap_or(backdrop);
        let stroke = |color: Color| Color {
            a: color.a,
            ..fade(backdrop, Color { a: 1.0, ..color })
        };
        let faded = |line: Lines| match line {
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
        };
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
            ramp,
            line: self.line.map(faded),
            sides: self.sides.map(faded),
            shadows,
            text: self.text.map(|text| fade(under, text)),
            ..self
        }
    }
}

/// `part` with its corners rounded by `radius` where it states none: a
/// toolkit's own in the theme's silence.
pub(crate) fn rounded_or(mut part: PartStyle, radius: f32) -> PartStyle {
    if !part.stated.contains(PartStated::CORNERS) {
        part.corners = Corners::uniform(radius);
        part.stated |= PartStated::CORNERS;
    }
    part
}

/// The width and the grey of the line `iced_aw` draws round each tab of its
/// `TabBar` (iced_aw 0.14.1 `src/style/tab_bar.rs`, `Style::default`),
/// which `widgets::TabBar` draws without its feature too.
pub(crate) const AW_TAB_LINE: (f32, native_theme::Color) =
    (1.0, native_theme::Color::new(0.7, 0.7, 0.7, 1.0));

/// `part`, a tab, with [`AW_TAB_LINE`] inside its edge in place of its
/// stroke.
pub(crate) fn aw_lined(mut part: PartStyle) -> PartStyle {
    let (width, color) = AW_TAB_LINE;
    part.stroke = Stroke::Uniform {
        width,
        color,
        align: StrokeAlign::Inside,
    };
    part.stated |= PartStated::STROKE;
    part
}

/// Whether the theme states no stroke for a tab in any of `states`, `part`
/// its style by state: one it states for some state alone is its word that
/// the others have none.
pub(crate) fn lineless(
    states: impl IntoIterator<Item = WidgetState>,
    part: impl Fn(WidgetState) -> PartStyle,
) -> bool {
    (states.into_iter()).all(|state| !part(state).stated.contains(PartStated::STROKE))
}

/// How far inside its edge `part` states its stroke's centre line lies
/// (`PartStyle::stroke_inset`); `None` where it states none, the line's
/// centre then half its width in.
///
/// # Errors
///
/// [`Unmapped`] at `home` where the stated inset is not finite or is below
/// 0, which core refuses.
pub(crate) fn stroke_inset_of(part: &PartStyle, home: &'static str) -> Mapped<Option<f32>> {
    let inset = part
        .stated
        .contains(PartStated::STROKE_INSET)
        .then_some(part.stroke_inset)
        .flatten();
    if inset.is_some_and(|inset| !(inset.is_finite() && inset >= 0.0)) {
        return Err(Unmapped(home));
    }
    Ok(inset)
}

/// Whether `part` states its fill and stroke cut to its box on whole device
/// pixels (`PartStyle::clip`, `PartClip::DevicePixelBox`).
///
/// # Errors
///
/// [`Unmapped`] at `home` where it states a clip of another kind, which the
/// painter has no form for.
fn clip_of(part: &PartStyle, home: &'static str) -> Mapped<bool> {
    match part
        .stated
        .contains(PartStated::CLIP)
        .then_some(part.clip)
        .flatten()
    {
        None => Ok(false),
        Some(native_theme::PartClip::DevicePixelBox) => Ok(true),
        Some(_) => Err(Unmapped(home)),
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

/// The lines `of` the looks `looks` summed side by side, each by its weight
/// ([`Look::mixed`]): `Some(None)` where no look draws a line, `None` where
/// two drawn lines differ in alignment.
fn mix_lines(looks: &[(Look, f32)], of: impl Fn(&Look) -> Option<&Lines>) -> Option<Option<Lines>> {
    let lines: Vec<(Option<_>, f32)> = looks
        .iter()
        .map(|(look, w)| (of(look).map(sides_of), *w))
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
/// number not finite, a negative blur, an alpha outside 0 to 1;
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
/// negative and its colour's alpha within 0 to 1; a colour beyond sRGB is
/// drawn as [`crate::to_color`] holds it.
fn drawable(layer: &ShadowLayer) -> bool {
    let c = layer.color;
    [layer.offset_x, layer.offset_y, layer.blur, layer.spread]
        .iter()
        .chain(&[c.r, c.g, c.b])
        .all(|v| v.is_finite())
        && layer.blur >= 0.0
        && (0.0..=1.0).contains(&c.a)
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
/// at `Outside`; its centre line `inset` inside the edge where the part
/// states it (`PartStyle::stroke_inset`), else half its width in.
fn under_line(width: f32, align: LineAlign, inset: Option<f32>) -> f32 {
    let centre = inset.unwrap_or(width / 2.0);
    match align {
        LineAlign::Inside => 0.0,
        LineAlign::Center => centre,
        LineAlign::Outside => centre + width / 2.0,
    }
}

/// The box a part's inner shadows lie in and count from, inside a line that
/// reaches `line` in from the part's edges (top, right, bottom, left;
/// `ShadowLayer::inset`), and its corners, each of `radii` less by the wider
/// of the two sides it joins, as [`body`] rounds a fill's.
fn inside_line(bounds: Rectangle, radii: [f32; 4], line: [f32; 4]) -> (Rectangle, [f32; 4]) {
    let [top, right, bottom, left] = line;
    let [top_left, top_right, bottom_right, bottom_left] = radii;
    let less = |radius: f32, a: f32, b: f32| (radius - a.max(b)).max(0.0);
    (
        grown(bounds, line.map(|width| -width)),
        [
            less(top_left, left, top),
            less(top_right, top, right),
            less(bottom_right, right, bottom),
            less(bottom_left, bottom, left),
        ],
    )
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

/// A quad of `bounds` with `border`, snapped as iced snaps its own
/// ([`snapped_as_iced`]).
fn quad(bounds: Rectangle, border: Border) -> Quad {
    Quad {
        bounds,
        border,
        snap: snapped_as_iced(),
        ..Quad::default()
    }
}

/// Whether the renderer is told to snap a part's quad: where the theme
/// states no `layout.raster_rule`, as iced snaps its own
/// (`Quad::default().snap`, its `crisp` feature, on in iced 0.14's default
/// features; iced_wgpu 0.14.0 `src/shader/quad/solid.wgsl`,
/// `solid_vs_main`, at the window's real scale), the toolkit's own
/// behaviour; under `QtRaster` not, so that the part lies on the cells
/// laid for Qt's raster and where the shadows were computed
/// ([`crate::scale::on_pixels`]).
pub(crate) fn snapped_as_iced() -> bool {
    !crate::scale::qt_raster() && Quad::default().snap
}

/// Draws `look` on `bounds`, each side of it on the physical pixels
/// ([`on_pixels`]), at the scale [`crate::scale::current`] gives:
/// the outer shadows, the fill, the inner shadows, which lie in the line and
/// count from its inner edge, the stroke. Each colour
/// is multiplied by [`crate::opacity::current`] only as it is handed to the
/// renderer: the shapes, the way the line is drawn and the shadow's key in
/// the cache are the whole look's, so a fade computes no cells anew. A part
/// with an inner shadow laid as cells fades its fill, its shadow and its
/// line as one picture ([`faded_as_one_picture`]), so its fill does not
/// show under its line. iced has no group opacity, so elsewhere such a part
/// fades each of the three on its own, the fill showing under the line and
/// through the shadow: where the window's scale is not stated with Qt's
/// raster rule, under Qt Quick's scene graph, with a line whose sides
/// differ, where the part's passes cannot be laid (a box too small for its
/// pen's path, a fill whose insets leave no box, cells past the shadows'
/// cache bound), and where the picture would take more parts than that
/// bound (a large rounded part at a high scale).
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
/// Where the window's scale is stated with Qt's raster rule
/// ([`crate::scale::qt_raster`]), a part lays its fill and its line as
/// Qt's raster engine paints them ([`qt_part`]), or, with square corners
/// and no inner shadow, as cells on whole physical pixels, at rest and
/// fading alike ([`own_part`]); a line on some sides that runs round its
/// corners, and one laid as one with its fill, are cells of their exact
/// cover too ([`round_cells`]). Under no raster rule iced draws the part's
/// fill and its line as quads: a style function's ([`Look::of_style`]) with
/// a line all round as one, iced's own of a fill and a border.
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
/// layer of its own where this says so. Below an opacity of 1, under no
/// raster rule (else it is cells, [`round_cells`]), a line on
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
/// [`paint_part_layered`] says so; whether it drew in them. A look whose
/// part states its clip (`PartClip::DevicePixelBox`) has its fill and its
/// stroke cut to the mask of `bounds` on whole device pixels at every scale
/// ([`crate::scale::with_clip`]), each pixel in the mask keeping its own
/// coverage, the band beyond the box's exact edge too where the edge rounds
/// outward: of a pen laid as cells ([`lay`]) and of a fill only the pixels
/// in the mask are kept ([`body`]), and a line iced draws as a quad's
/// border is drawn whole in a layer cut to the mask ([`stroke`]); the
/// shadows are not cut (K217, K449, K734 to K738: a table cell's pen of 1 on
/// its edge leaves its inner half). A look with an opacity of its own
/// ([`Look::at_opacity`]) is drawn at it.
fn paint_part_in<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    look: &Look,
    layers: Option<Rectangle>,
) -> bool {
    crate::opacity::with_opacity(look.opacity, || {
        crate::scale::with_clip(look.clip.then_some(bounds), || {
            paint_part_cut(renderer, bounds, look, layers)
        })
    })
}

/// [`paint_part_in`] with the part's clip, where it states one, stated.
fn paint_part_cut<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    look: &Look,
    layers: Option<Rectangle>,
) -> bool {
    if !look.draws() {
        return false;
    }
    // Each radius as iced draws it, held to half the shorter side, so the
    // shadows' cut-out follows the drawn fill.
    let half = bounds.width.min(bounds.height).max(0.0) / 2.0;
    let radii = look.radii.map(|r| r.min(half).max(0.0));
    // Each radius of the path Qt draws, which Qt cuts on each axis to half
    // the side it rounds ([`shadow::Qt`]; `CornerRadius`'s doc: Breeze's
    // scroll bar thumb 4.5005 on its 8 wide box); one past half of both
    // sides is a pill's, its ends round.
    let longer = bounds.width.max(bounds.height).max(0.0) / 2.0;
    let path_radii = look
        .radii
        .map(|r| if r >= longer { half } else { r.max(0.0) });
    let fill = look.drawn_fill();
    let (inner, outer): (Vec<ShadowLayer>, Vec<ShadowLayer>) =
        look.shadows.iter().partition(|layer| layer.inset);
    if look.is_formed(radii)
        && form::paint_formed(
            renderer,
            bounds,
            radii,
            look,
            (&inner, &outer),
            crate::scale::current(),
        )
    {
        return false;
    }
    // iced's shader puts the box on whole pixels, its border as wide as it
    // is handed.
    let whole = look.on_whole_pixels();
    let look = whole.as_ref().unwrap_or(look);
    // An inner shadow lies between the fill and the line, in the line.
    let one_shape = inner.is_empty() && look.line_is_fill();
    let (within, corners) = inside_line(bounds, radii, look.line_reach());
    // A style function's fill and line, under no raster rule of the theme,
    // are iced's own quad: snapped once, the line where the fill is not.
    // As two quads iced rounds each to whole pixels by itself, and the fill
    // reaches under a translucent line on one side and not on another.
    let iced_quad = match &look.line {
        Some(Lines::Uniform { width, color, .. })
            if look.given
                && !one_shape
                && inner.is_empty()
                && look.inset.is_none()
                && !look.clip
                && !crate::scale::qt_raster() =>
        {
            fill.map(|fill| (fill, *width, *color))
        }
        _ => None,
    };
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
        && crate::scale::qt_raster()
        && !crate::scale::scene_graph()
        && let Some(inset) = pen_inset(*width, look.inset)
        && look.fill_insets().iter().all(|under| *under <= inset)
        && outer.iter().all(|layer| {
            layer.blur == 0.0
                && layer.spread == 0.0
                && layer.offset_x == 0.0
                && layer.offset_y >= 0.0
        })
    {
        let mut passes = Vec::with_capacity(outer.len().saturating_add(2));
        let mut whole = true;
        for layer in &outer {
            let ring = Rectangle {
                height: bounds.height + layer.offset_y,
                ..bounds
            };
            let shade = to_color(layer.color);
            match qt_line(ring, path_radii, (*width, *align, look.inset), shade, scale) {
                Some(ring) => passes.push(ring.pen),
                None => whole = false,
            }
        }
        match qt_line(
            bounds,
            path_radii,
            (*width, *align, look.inset),
            *color,
            scale,
        ) {
            Some(line) => {
                if let Some(fill) = fill {
                    passes.push(qt_fill(line.centre, fill, scale));
                }
                passes.push(line.pen);
            }
            None => whole = false,
        }
        if whole && lay(renderer, &passes, scale) {
            return false;
        }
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
                && iced_quad.is_none()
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
    // Below 1 Qt's pen over a fill that ends at its centre (probe G7, K448;
    // [`qt_part`]) is opaque here, as the line laid as one is, from the
    // box's edge in: the two cover the box's area to its edge, which the
    // shadows are cut by.
    let over = if laid_as_one.is_some() {
        Over {
            fill: Some((1.0, 0.0)),
            line: None,
        }
    } else if let Some((fill, width, color)) = iced_quad {
        Over {
            fill: Some((f64::from(fill.a), f64::from(width * scale))),
            line: Some(f64::from(color.a)),
        }
    } else {
        laid_over(look, fill, one_shape, scale)
    };
    shadows(renderer, bounds, radii, &outer, over);
    if let Some((fill, width, color)) = iced_quad {
        let [top_left, top_right, bottom_right, bottom_left] = radii;
        let border = Border {
            width,
            color: ink(color),
            radius: Radius {
                top_left,
                top_right,
                bottom_right,
                bottom_left,
            },
        };
        renderer.fill_quad(quad(bounds, border), ink(fill));
        return false;
    }
    let insets = if one_shape || laid_as_one.is_some() {
        [0.0; 4]
    } else {
        look.fill_insets()
    };
    let stated = inner.is_empty() && crate::scale::stated().is_some() && crate::scale::qt_raster();
    let below = scale > 0.0 && scale < 1.0;
    // A line laid as one with its fill keeps at 1 and above the shadows'
    // cut-out the area of the box's pixels (the ruling on the shadow under
    // an inside line, 2026-12-23, test A), which Qt's pen over its brush on
    // a pixel both cover in part is not. Below 1 a line Qt's pen draws is
    // the pen, the fill's colour too, as Qt strokes the path it fills.
    let pen_below = |width: f32| below && pen_inset(width, look.inset).is_some();
    if stated && (laid_as_one.is_none() || below) && !crate::scale::scene_graph() {
        let line = match &look.line {
            Some(Lines::Uniform {
                width,
                color,
                align,
            }) if one_shape && pen_below(*width) => Some(Some((*width, *color, *align))),
            _ if one_shape => Some(None),
            None => Some(None),
            Some(Lines::Uniform {
                width,
                color,
                align,
            }) => Some(Some((*width, *color, *align))),
            Some(Lines::Sides { .. }) => None,
        };
        if let Some(line) = line
            && qt_part(
                renderer,
                bounds,
                path_radii,
                fill.map(|fill| (fill, insets)),
                (line, look.inset),
                QtLaid::All,
                scale,
            )
        {
            return false;
        }
    }
    // An inner shadow lies between the fill and the line: the ground and the
    // fill as cells, the fill ending where the plain path's does (below 1 at
    // its pen's centre, K448), the shadow on the same device pixels
    // ([`inner_shadow_cells`]), then the pen alone as cells over it, each cut
    // to the device span of the widget its painter states; a fade lays the
    // three as one picture at its opacity ([`faded_as_one_picture`]).
    let line = match &look.line {
        None => Some(None),
        Some(Lines::Uniform {
            width,
            color,
            align,
        }) => Some(Some((*width, *color, *align))),
        Some(Lines::Sides { .. }) => None,
    };
    if !inner.is_empty()
        && crate::scale::stated().is_some()
        && crate::scale::qt_raster()
        && !crate::scale::scene_graph()
        && let Some(line) = line
    {
        let fill = fill.map(|fill| (fill, insets));
        let passes = |laid| qt_passes(bounds, path_radii, fill, (line, look.inset), laid, scale);
        if crate::opacity::current() < 1.0
            && let Some(under) = passes(QtLaid::Under)
            && let Some(pen) = passes(QtLaid::Pen)
            && faded_as_one_picture(renderer, (within, corners), [&under, &pen], &inner, scale)
        {
            return false;
        }
        if qt_part(
            renderer,
            bounds,
            path_radii,
            fill,
            (line, look.inset),
            QtLaid::Under,
            scale,
        ) {
            let (s, moved) = (device_scale(scale), crate::scale::scrolled());
            inner_shadow_cells((within, corners), &inner, scale, |edges, color| {
                renderer.fill_quad(
                    quad(on_device(edges, s, moved), Border::default()),
                    ink(color),
                );
            });
            if let Some((width, color, align)) = line
                && !qt_part(
                    renderer,
                    bounds,
                    path_radii,
                    None,
                    (Some((width, color, align)), look.inset),
                    QtLaid::Pen,
                    scale,
                )
                && let Some(line) = &look.line
            {
                stroke(renderer, bounds, radii, (line, look.inset), 1.0);
            }
            return false;
        }
    }
    // A per-side line that does not run round the part's rounded corners
    // over its fill is laid as cells too, its fill's corners round.
    let cut_sides = !crate::scale::scene_graph()
        && match &look.line {
            Some(Lines::Sides { widths, colors, .. }) => {
                fill.is_none()
                    || !matches!(round_sides(*widths, *colors, radii), RoundSides::Round(_))
            }
            _ => false,
        };
    if (radii == [0.0; 4] || cut_sides) && stated {
        let line = look.line.as_ref().filter(|_| !one_shape);
        if own_part(
            renderer,
            bounds,
            radii,
            fill.map(|fill| (fill, insets)),
            (line, look.inset),
            scale,
        ) {
            return false;
        }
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
        // Where the scale is stated with Qt's raster rule, the same shapes
        // as cells of their exact cover, each pixel one colour, at rest and
        // fading alike: no quad's cover in quarters on tiny-skia, and no
        // line through a fading fill.
        if crate::scale::stated().is_some()
            && crate::scale::qt_raster()
            && !crate::scale::scene_graph()
            && round_cells(
                renderer,
                bounds,
                radii,
                bands.map(|(width, _)| width),
                drawn,
                (line, fill),
                scale,
            )
        {
            shadows(renderer, within, corners, &inner, Over::default());
            return false;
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
                shadows(renderer, within, corners, &inner, Over::default());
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
                    shadows(renderer, within, corners, &inner, Over::default());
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
        shadows(renderer, within, corners, &inner, Over::default());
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
    shadows(renderer, within, corners, &inner, Over::default());
    if let Some(line) = look.line.as_ref().filter(|_| !one_shape) {
        stroke(renderer, bounds, radii, (line, look.inset), 1.0);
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
/// rows' stripes at 0.75 and 0.6). Under a part's clip
/// ([`crate::scale::clip`]) it is cut to the part's box on whole device
/// pixels at every scale.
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
    let shape = match crate::scale::clip() {
        Some(clip) => match shape.intersection(&crate::scale::on_device_pixels(clip, scale)) {
            Some(shape) => shape,
            None => return,
        },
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

/// A line of `widths` on the sides `drawn` (top, right, bottom, left) of
/// `bounds` that runs round its corners of `radii`, in `line`, over `fill`,
/// as cells of their exact cover ([`lay`]): the shapes the quads of
/// [`body`] and [`line_ends`] take, the line's short of the pixel each side
/// without a line crosses, the lines it meets running on through it, the
/// fill in by the line's width on the sides that have one; below scale 1
/// cut to the device span of the widget the painter states, and under a
/// part's clip to its box on whole device pixels, as [`body`] cuts them.
/// `false`, drawing nothing, where [`lay`] draws nothing.
fn round_cells<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radii: [f32; 4],
    widths: [f32; 4],
    drawn: [bool; 4],
    (line, fill): (Color, Color),
    scale: f32,
) -> bool {
    let shape = |insets: [f32; 4]| {
        let filled = grown(bounds, insets.map(|inset| -inset));
        let [top, right, bottom, left] = insets;
        let [top_left, top_right, bottom_right, bottom_left] = radii;
        let less = |radius: f32, a: f32, b: f32| (radius - a.max(b)).max(0.0);
        let radii = [
            less(top_left, left, top),
            less(top_right, top, right),
            less(bottom_right, right, bottom),
            less(bottom_left, bottom, left),
        ];
        (filled.width > 0.0 && filled.height > 0.0)
            .then(|| on_item(filled, physical(filled, radii, scale), scale))
    };
    let pass = |shape: Shape, color: Color| shadow::Pass {
        shape,
        hole: None,
        rgba: rgba(color),
        qt: None,
    };
    let open = open_edges(bounds, drawn, scale);
    let mut insets = widths;
    for (inset, drawn) in insets.iter_mut().zip(drawn) {
        if !drawn {
            *inset = 0.0;
        }
    }
    let ends = line_ends(bounds, open, widths, drawn);
    let mut passes = Vec::with_capacity(ends.len().saturating_add(2));
    passes.extend(shape(open).map(|shape| pass(shape, line)));
    passes.extend(
        ends.into_iter()
            .map(|end| pass(physical(end, [0.0; 4], scale), line)),
    );
    passes.extend(shape(insets).map(|shape| pass(shape, fill)));
    lay(renderer, &passes, scale)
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

/// The box, its radii and the layer a border band `band` wide (the line's
/// band at the scale, [`band`]) is drawn on, of a part on `bounds` with
/// corners of `radii` whose line's centre lies `inset` inside its edge:
/// under the part's clip ([`crate::scale::clip`]) a band that reaches
/// outside the box is drawn whole, its centre `inset` inside the edge, as
/// the border of the box grown to the band's outer edge, in a layer cut to
/// the clip's box on whole device pixels at `scale`, so that the mask, not
/// the box's edge, cuts it where that edge is off the device pixels; else
/// `bounds` and `radii` themselves, in no layer of their own.
fn clipped_band(
    bounds: Rectangle,
    radii: [f32; 4],
    band: f32,
    inset: Option<f32>,
    scale: f32,
) -> (Rectangle, [f32; 4], Option<Rectangle>) {
    match (inset, crate::scale::clip()) {
        (Some(inset), Some(clip)) if inset < band / 2.0 => {
            let out = band / 2.0 - inset;
            let radii = radii.map(|r| if r > 0.0 { r + out } else { 0.0 });
            let layer = crate::scale::on_device_pixels(clip, scale);
            (grown(bounds, [out; 4]), radii, Some(layer))
        }
        _ => (bounds, radii, None),
    }
}

/// The stroke `line` of a part on `bounds` with corners of `radii`, its
/// centre line `inset` inside the edge where the part states it, over
/// what is drawn, its alphas times `opacity`: a band of its width along the
/// inside of the edge, whatever its alignment ([`under_line`]).
fn stroke<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radii: [f32; 4],
    (line, inset): (&Lines, Option<f32>),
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
            (*width, *align, inset),
            (color.scale_alpha(opacity), None),
            scale,
        ) => {}
        Lines::Uniform { width, color, .. } => {
            let (width, share) = band(*width, scale);
            let (bounds, radii, layer) = clipped_band(bounds, radii, width, inset, scale);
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
            match layer {
                Some(layer) => renderer.with_layer(layer, |renderer| {
                    renderer.fill_quad(quad(bounds, border), Color::TRANSPARENT);
                }),
                None => renderer.fill_quad(quad(bounds, border), Color::TRANSPARENT),
            }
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
/// bottom, left), and over it `line`, of a part on `bounds` with corners of
/// `radii`, square where `line` runs all round, where the window's scale
/// is stated, as cells on whole physical pixels ([`shadow::draw_own`]; the
/// ruling on B2 below scale 1, section 3.3): each pixel once, in one
/// colour, the fill, its corners each less by the wider of the two sides it
/// joins as [`body`]'s, and the line laid as
/// [`body`] and [`stroke`] lay them at rest (a line Qt Quick's scene graph
/// draws as its [`band`]; any other as [`qt_line`] lays it, a per-side
/// line's as
/// [`side_lines`] gives them), the colour multiplied by
/// [`crate::opacity::current`] once as it is handed to the renderer: a part
/// that fades is the part at rest at that opacity, with no line under its
/// fill. Below scale 1 a cell outside the device span ([`span`]) of the
/// widget its painter states ([`crate::scale::with_widget`]) is not drawn
/// (rule CHILD), the shapes staying at the scale times their logical
/// places, and in an item's ([`crate::scale::with_item`]) a side of the
/// fill on the item's own reaches the span's end, as [`body`] says.
/// `false`, drawing nothing, where the cells cannot be laid
/// ([`shadow::TooLarge`]).
fn own_part<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radii: [f32; 4],
    fill: Option<(Color, [f32; 4])>,
    (line, inset): (Option<&Lines>, Option<f32>),
    scale: f32,
) -> bool {
    let mut passes = Vec::with_capacity(5);
    if let Some((color, insets)) = fill {
        let filled = grown(bounds, insets.map(|inset| -inset));
        let [top, right, bottom, left] = insets;
        let [top_left, top_right, bottom_right, bottom_left] = radii;
        let less = |radius: f32, a: f32, b: f32| (radius - a.max(b)).max(0.0);
        let corners = [
            less(top_left, left, top),
            less(top_right, top, right),
            less(bottom_right, right, bottom),
            less(bottom_left, bottom, left),
        ];
        passes.push(shadow::Pass {
            shape: on_item(filled, physical(filled, corners, scale), scale),
            hole: None,
            rgba: rgba(color),
            qt: None,
        });
    }
    match line {
        Some(Lines::Uniform {
            width,
            color,
            align,
        }) => {
            if crate::scale::scene_graph() {
                let (width, share) = band(*width, scale);
                passes.push(shadow::Pass {
                    shape: physical(bounds, [0.0; 4], scale),
                    hole: Some(physical(grown(bounds, [-width; 4]), [0.0; 4], scale)),
                    rgba: rgba(color.scale_alpha(share)),
                    qt: None,
                });
            } else {
                let Some(line) = qt_line(bounds, [0.0; 4], (*width, *align, inset), *color, scale)
                else {
                    return false;
                };
                passes.push(line.pen);
            }
        }
        Some(Lines::Sides { widths, colors, .. }) => {
            let lines = side_lines(bounds, radii, *widths, *colors, scale);
            passes.extend(lines.into_iter().map(|(side, color)| shadow::Pass {
                shape: physical(side, [0.0; 4], scale),
                hole: None,
                rgba: rgba(color),
                qt: None,
            }));
        }
        None => {}
    }
    lay(renderer, &passes, scale)
}

/// A colour's channels and its alpha, as [`shadow::Pass`] holds them.
fn rgba(color: Color) -> [f64; 4] {
    [color.r, color.g, color.b, color.a].map(f64::from)
}

/// The box `r` with corners of `radii` in physical pixels at `scale`, the
/// scroll ([`crate::scale::scrolled`]) taken off.
fn physical(r: Rectangle, radii: [f32; 4], scale: f32) -> Shape {
    let s = device_scale(scale);
    let moved = crate::scale::scrolled();
    Shape {
        left: f64::from(r.x) * s,
        top: f64::from(r.y - moved) * s,
        right: (f64::from(r.x) + f64::from(r.width)) * s,
        bottom: (f64::from(r.y - moved) + f64::from(r.height)) * s,
        radii: radii.map(|radius| f64::from(radius) * s),
        continuous: false,
    }
}

/// `shape`, the physical box of the fill `filled`, with each side of it on
/// the side of the item its painter states ([`crate::scale::with_item`])
/// taken to the end of that item's device span below scale 1, as [`body`]
/// says.
fn on_item(filled: Rectangle, mut shape: Shape, scale: f32) -> Shape {
    let Some(widget) = crate::scale::widget().filter(|_| scale > 0.0 && scale < 1.0) else {
        return shape;
    };
    if !crate::scale::item() {
        return shape;
    }
    let moved = crate::scale::scrolled();
    let (left, right) = span(widget.x, widget.width, scale);
    let (top, bottom) = span(widget.y - moved, widget.height, scale);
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
    shape
}

/// The pass of Qt's brush `color` on the path of the physical box `path`
/// at `scale`.
fn qt_fill(path: Shape, color: Color, scale: f32) -> shadow::Pass {
    shadow::Pass {
        shape: reach(&path, 0.0, 1.0),
        hole: None,
        rgba: rgba(color),
        qt: Some(shadow::Qt::Fill {
            path,
            scale: device_scale(scale),
        }),
    }
}

/// The physical box a drawing along `path` lays on, grown by `by` beyond
/// it, each corner's run `margin` pixels longer than the grown path's (a
/// brush's square corner none: it lays no pixel the box does not cross),
/// so that the cells that change with a corner are the corner's
/// ([`shadow::draw_own`]): a pen's thin drawer lays a pixel where a
/// corner's pieces meet the sides twice.
fn reach(path: &Shape, by: f64, margin: f64) -> Shape {
    let half = (path.right - path.left)
        .min(path.bottom - path.top)
        .max(0.0)
        / 2.0;
    Shape {
        left: path.left - by,
        top: path.top - by,
        right: path.right + by,
        bottom: path.bottom + by,
        radii: path.radii.map(|radius| radius.min(half)).map(|radius| {
            if radius + by > 0.0 {
                radius + by + margin
            } else {
                0.0
            }
        }),
        continuous: false,
    }
}

/// A line Qt's pen draws: its pen's pass, the pen's centre line, and how
/// far inside the part's edge that lies where it is the pen [`pen_inset`]
/// gives.
struct QtLine {
    pen: shadow::Pass,
    centre: Shape,
    inset: Option<f32>,
}

/// The line `width` wide in `color`, aligned `align`, its centre line
/// `stated` inside the edge where the part states it
/// (`PartStyle::stroke_inset`), along the inside of the edge of `bounds`,
/// its corners of `radii`, at `scale`, as Qt's pen draws it
/// ([`native_theme::qt_pen_path`]): below scale 1, a line [`pen_inset`]
/// has a pen for is Qt's 1 px pen with its centre that far inside the edge,
/// its radii less by as much, `QPen`'s bevel join (probe P21c, K388 and
/// K390: kde.md D42, kde-more.md K162, K266, K328, K172; K217; probe G1);
/// at every scale a line of Breeze's frame pen ([`FRAME_PEN`]) so too
/// (probe P22: K215's button, the pen on its centre line; probe FP); every
/// other line a pen its own width wide along the band's centre line,
/// mitred, so that its square corners are the band's. `None` where the box
/// is too small for the pen's path.
fn qt_line(
    bounds: Rectangle,
    radii: [f32; 4],
    (width, _, stated): (f32, LineAlign, Option<f32>),
    color: Color,
    scale: f32,
) -> Option<QtLine> {
    let below = scale > 0.0 && scale < 1.0;
    let qt_pen = pen_inset(width, stated).filter(|inset| *inset > 0.0 || below);
    let (inset, pen, mitre) = match qt_pen {
        Some(inset) => (inset, width, false),
        None => (stated.unwrap_or(width / 2.0), width, true),
    };
    if !(width > 0.0 && bounds.width >= inset + inset && bounds.height >= inset + inset) {
        return None;
    }
    let (band_width, share) = band(width, scale);
    if qt_pen.is_none() && share < 1.0 {
        // A line narrower than a pixel that is no pen Qt is measured to
        // draw: one pixel at its share (design run 13), by its area.
        let less = radii.map(|radius| (radius - band_width).max(0.0));
        let shape = physical(bounds, radii, scale);
        return Some(QtLine {
            pen: shadow::Pass {
                shape,
                hole: Some(physical(grown(bounds, [-band_width; 4]), less, scale)),
                rgba: rgba(color.scale_alpha(share)),
                qt: None,
            },
            centre: shape,
            inset: None,
        });
    }
    // The pen's path half its line inside the box where the box lies: an
    // item's fill takes the device span of its rows (K508, [`on_item`]),
    // no reading moves its pen.
    let s = device_scale(scale);
    let edge = physical(bounds, radii, scale);
    // The pen's path and its corners `inset` inside the edge: a recorded
    // path's radius the part's less its stated inset (probe FP: K215's
    // button 5.0015 − 0.5015 = 4.5, probe P22), each cut to half the side it
    // rounds on its own axis where the path is drawn ([`shadow::Qt`]).
    let by = f64::from(inset) * s;
    let (left, top, right, bottom) = (
        edge.left + by,
        edge.top + by,
        edge.right - by,
        edge.bottom - by,
    );
    let centre = Shape {
        left,
        top,
        right,
        bottom,
        radii: edge.radii.map(|radius| (radius - by).max(0.0)),
        continuous: false,
    };
    let width = f64::from(pen) * s;
    Some(QtLine {
        pen: shadow::Pass {
            shape: reach(&centre, width / 2.0 + 1.0, 1.0),
            hole: None,
            rgba: rgba(color),
            qt: Some(shadow::Qt::Pen {
                path: centre,
                scale: s,
                width: f64::from(pen),
                mitre,
            }),
        },
        centre,
        inset: qt_pen,
    })
}

/// Lays `passes` as cells ([`shadow::draw_own`]) at `scale`, each colour
/// times [`crate::opacity::current`]; below scale 1 a cell outside the
/// device span ([`span`]) of the widget the painter states
/// ([`crate::scale::with_widget`]) is not drawn, nor at any scale one
/// outside the device pixels of the box of a part's clip
/// ([`crate::scale::with_clip`]). `false`, drawing nothing, where the cells
/// cannot be laid ([`shadow::TooLarge`]).
fn lay<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    passes: &[shadow::Pass],
    scale: f32,
) -> bool {
    let s = device_scale(scale);
    let moved = crate::scale::scrolled();
    lay_with(passes, scale, |edges, color| {
        renderer.fill_quad(
            quad(on_device(edges, s, moved), Border::default()),
            ink(color),
        );
    })
}

/// The device pixels `edges` (left, top, right, bottom, the scroll taken
/// off) at `s` device pixels per logical one, in the logical coordinates a
/// part draws in under a scroll of `moved`.
fn on_device([x0, y0, x1, y1]: [i32; 4], s: f64, moved: f32) -> Rectangle {
    let logical = |v: i32| (f64::from(v) / s) as f32;
    Rectangle {
        x: logical(x0),
        y: logical(y0) + moved,
        width: logical(x1) - logical(x0),
        height: logical(y1) - logical(y0),
    }
}

/// The cells [`lay`] lays of `passes` at `scale`, each handed to `cell` as
/// its device pixels (left, top, right, bottom, the scroll taken off) and
/// its colour at full strength. `false`, handing none, where the cells
/// cannot be laid ([`shadow::TooLarge`]).
fn lay_with(passes: &[shadow::Pass], scale: f32, mut cell: impl FnMut([i32; 4], Color)) -> bool {
    #[cfg(test)]
    tests::LAID.with_borrow_mut(|laid| {
        if let Some(laid) = laid {
            laid.extend_from_slice(passes);
        }
    });
    let cut = cut_cells(scale);
    shadow::draw_own(passes, |cells: &Cells| {
        if let Some((edges, color)) = cut(cells) {
            cell(edges, color);
        }
    })
    .is_ok()
}

/// A rectangle of cells at `scale` as its device pixels (left, top, right,
/// bottom, the scroll taken off) and its colour at full strength: below
/// scale 1 what of it lies in the device span of the widget the painter
/// states, and at any scale in the device pixels of a part's clip; `None`
/// where none of it does.
fn cut_cells(scale: f32) -> impl Fn(&Cells) -> Option<([i32; 4], Color)> {
    let moved = crate::scale::scrolled();
    let device_of = |of: Rectangle| {
        let (left, right) = span(of.x, of.width, scale);
        let (top, bottom) = span(of.y - moved, of.height, scale);
        [left, top, right, bottom]
    };
    let widget = crate::scale::widget()
        .filter(|_| scale > 0.0 && scale < 1.0)
        .map(device_of);
    let clip = crate::scale::clip()
        .filter(|_| scale.is_finite() && scale > 0.0)
        .map(device_of);
    move |cells: &Cells| {
        let mut edges = [
            cells.x,
            cells.y,
            cells.x.saturating_add(cells.width),
            cells.y.saturating_add(cells.height),
        ];
        for span in [widget, clip].into_iter().flatten() {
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
            return None;
        }
        let [r, g, b, a] = cells.rgba;
        Some((edges, Color::from_rgba8(r, g, b, f32::from(a) / 255.0)))
    }
}

/// Draws `lines`, each its points in logical pixels from `origin`, in
/// `color` as Qt's raster engine lays an antialiased pen `width` logical
/// pixels wide along a polyline at the scale [`crate::scale::current`]
/// gives: the passes of core's [`native_theme::qt_pen_path`], its ends
/// square and its corners mitred at `QPen`'s limit 2, as Breeze's
/// `renderArrow` draws an arrow (kde-more.md K42; K160), each physical
/// pixel's passes laid over what is there in turn, cut to `clip`. `false`,
/// drawing nothing, where core lays nothing for it, or where no
/// [`crate::scale::qt_raster`] holds.
pub(crate) fn qt_polylines<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    origin: Point,
    lines: &[Vec<[f32; 2]>],
    width: f32,
    color: Color,
    clip: Rectangle,
) -> bool {
    if !crate::scale::qt_raster() {
        return false;
    }
    let s = device_scale(crate::scale::current());
    let moved = crate::scale::scrolled();
    let mut path = native_theme::QtPath::default();
    let (mut low, mut high) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for line in lines.iter().filter(|line| line.len() > 1) {
        for (i, [x, y]) in line.iter().enumerate() {
            let point = [
                f64::from(origin.x) + f64::from(*x),
                f64::from(origin.y - moved) + f64::from(*y),
            ];
            for ((low, high), v) in low.iter_mut().zip(high.iter_mut()).zip(point) {
                *low = low.min(v * s);
                *high = high.max(v * s);
            }
            if i == 0 {
                path.move_to(point);
            } else {
                path.line_to(point);
            }
        }
    }
    let reach = (f64::from(width) * s).ceil() + 2.0;
    let [left, top] = low.map(|v| (v - reach).floor());
    let [right, bottom] = high.map(|v| (v + reach).ceil());
    if ![left, top, right, bottom].iter().all(|v| v.is_finite()) {
        return false;
    }
    // The pixels round the polyline counted from its box's corner, where
    // the offset puts it, each a whole number of device pixels.
    let (wide, high) = ((right - left) as i64, (bottom - top) as i64);
    let pixels = native_theme::DevicePixels::new(0, 0, wide, high);
    let Some(laid) = native_theme::qt_pen_path(
        &path,
        s,
        [-left, -top],
        f64::from(width),
        native_theme::QtPenJoin::Miter(2.0),
        pixels,
        pixels,
    ) else {
        return false;
    };
    let logical = |v: f64| (v / s) as f32;
    for y in 0..=high {
        for x in 0..=wide {
            let (at_x, at_y) = (left + x as f64, top + y as f64);
            let cell = Rectangle {
                x: logical(at_x),
                y: logical(at_y) + moved,
                width: logical(at_x + 1.0) - logical(at_x),
                height: logical(at_y + 1.0) - logical(at_y),
            };
            let Some(cell) = cell.intersection(&clip) else {
                continue;
            };
            for coverage in laid.at(x, y).iter().filter(|c| **c > 0) {
                renderer.fill_quad(
                    quad(cell, Border::default()),
                    color.scale_alpha(f32::from(*coverage) / 255.0),
                );
            }
        }
    }
    true
}

/// Draws a part on `bounds` with corners of `radii`, its fill `fill` and
/// how far in it ends on each side (top, right, bottom, left), and over it
/// its line `line` of one width and colour all round, its centre line the
/// stated inset inside the edge where the part states one, where the
/// window's scale is stated, as Qt's raster engine paints them: the brush on its
/// path ([`native_theme::qt_fill_path`]), on the pen's centre line where
/// the fill ends there as a Breeze frame's brush does (P22, K215's button),
/// below scale 1 where it ends at or inside it (probe G7, K448), and the
/// pen over it ([`qt_line`]), as cells
/// ([`lay`]): each pixel once, the pen over an opaque brush that covers the
/// whole pixel in Qt's 8-bit arithmetic; of a part with an inner shadow,
/// whose line is laid over the shadow, the ground and the fill alone
/// ([`QtLaid::Under`]) and then the pen alone ([`QtLaid::Pen`]). `false`,
/// drawing nothing, where it cannot be laid so.
fn qt_part<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radii: [f32; 4],
    fill: Option<(Color, [f32; 4])>,
    line: (Option<(f32, Color, LineAlign)>, Option<f32>),
    laid: QtLaid,
    scale: f32,
) -> bool {
    qt_passes(bounds, radii, fill, line, laid, scale)
        .is_some_and(|passes| lay(renderer, &passes, scale))
}

/// Which of a part's passes [`qt_passes`] gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum QtLaid {
    /// The ground its painter states, the fill and the pen.
    All,
    /// The ground and the fill, and the line only where the fill ends.
    Under,
    /// The pen alone, laid over what is under it.
    Pen,
}

/// The passes [`qt_part`] lays, those `laid` names; `None` where it cannot
/// lay them.
fn qt_passes(
    bounds: Rectangle,
    radii: [f32; 4],
    fill: Option<(Color, [f32; 4])>,
    (line, inset): (Option<(f32, Color, LineAlign)>, Option<f32>),
    laid: QtLaid,
    scale: f32,
) -> Option<Vec<shadow::Pass>> {
    let mut passes = Vec::with_capacity(3);
    // Over the ground its painter states, the box's every pixel that
    // colour first, so that the brush and the pen are laid on it in Qt's
    // 8 bits where they cover a pixel in part ([`crate::scale::with_ground`]);
    // never under a pen laid over a fill and a shadow already drawn.
    if let Some(ground) = crate::scale::ground().filter(|_| laid != QtLaid::Pen) {
        passes.push(qt_fill(physical(bounds, [0.0; 4], scale), ground, scale));
    }
    let line = match line {
        Some((width, color, align)) => {
            Some(qt_line(bounds, radii, (width, align, inset), color, scale)?)
        }
        None => None,
    };
    if let Some((color, insets)) = fill.filter(|_| laid != QtLaid::Pen) {
        let below = scale > 0.0 && scale < 1.0;
        let to_centre = line.as_ref().and_then(|line| {
            line.inset
                .filter(|inset| {
                    insets
                        .iter()
                        .all(|under| under == inset || (below && under <= inset))
                })
                .map(|_| line.centre)
        });
        let path = match to_centre {
            Some(centre) => centre,
            None => {
                let [top, right, bottom, left] = insets;
                let [top_left, top_right, bottom_right, bottom_left] = radii;
                let less = |radius: f32, a: f32, b: f32| (radius - a.max(b)).max(0.0);
                let filled = grown(bounds, insets.map(|inset| -inset));
                if !(filled.width > 0.0 && filled.height > 0.0) {
                    return None;
                }
                let shape = physical(
                    filled,
                    [
                        less(top_left, left, top),
                        less(top_right, top, right),
                        less(bottom_right, right, bottom),
                        less(bottom_left, bottom, left),
                    ],
                    scale,
                );
                on_item(filled, shape, scale)
            }
        };
        passes.push(qt_fill(path, color, scale));
    }
    if let Some(line) = line.filter(|_| laid != QtLaid::Under) {
        passes.push(line.pen);
    }
    Some(passes)
}

/// Draws a part's fill passes `under`, its inner shadows `inner` and its
/// pen's passes `pen` over them ([`qt_passes`]) as one picture faded once:
/// the three laid as cells at full strength, each device pixel of the
/// three composited source over in their order, and each part of the
/// picture one colour handed to the renderer at
/// [`crate::opacity::current`], so that no layer shows through the one
/// over it, as Qt fades the widget's one picture. The shadow's cells are
/// the ones the part at rest lays ([`inner_shadow_cells`]). `false`,
/// drawing nothing, where the passes' cells cannot be laid, or where the
/// picture's parts would take more than the shadows' cache bound
/// ([`shadow::fits_cells`]).
fn faded_as_one_picture<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    (bounds, radii): (Rectangle, [f32; 4]),
    [under, pen]: [&[shadow::Pass]; 2],
    inner: &[ShadowLayer],
    scale: f32,
) -> bool {
    let mut cells: Vec<([i32; 4], Color)> = Vec::new();
    let mut push = |edges: [i32; 4], color: Color| cells.push((edges, color));
    if !lay_with(under, scale, &mut push) {
        return false;
    }
    inner_shadow_cells((bounds, radii), inner, scale, &mut push);
    if !lay_with(pen, scale, &mut push) {
        return false;
    }
    let Some(picture) = composited(&cells) else {
        return false;
    };
    let (s, moved) = (device_scale(scale), crate::scale::scrolled());
    for (edges, color) in picture {
        renderer.fill_quad(
            quad(on_device(edges, s, moved), Border::default()),
            ink(color),
        );
    }
    true
}

/// The cells of the inner shadows `inner` of the box `bounds`, its corners
/// of `radii` as iced draws them, at `scale`, each handed to `cell` as its
/// device pixels (left, top, right, bottom, the scroll taken off) and its
/// colour: on the device pixels [`lay_with`] lays the part's fill and pen
/// on, at rest and fading alike ([`faded_as_one_picture`]). No cell where
/// the shadow's cells would take more than the cache's bound
/// ([`shadow::TooLarge`]).
fn inner_shadow_cells(
    (bounds, radii): (Rectangle, [f32; 4]),
    inner: &[ShadowLayer],
    scale: f32,
    mut cell: impl FnMut([i32; 4], Color),
) {
    let s = device_scale(scale);
    let moved = crate::scale::scrolled();
    let part = Shape {
        left: f64::from(bounds.x) * s,
        top: f64::from(bounds.y - moved) * s,
        right: (f64::from(bounds.x) + f64::from(bounds.width)) * s,
        bottom: (f64::from(bounds.y - moved) + f64::from(bounds.height)) * s,
        radii: radii.map(|radius| f64::from(radius) * s),
        continuous: false,
    };
    let layers = physical_layers(inner, s);
    let _not_drawn = shadow::draw(&part, &layers, Over::default(), |shade: &Cells| {
        let [r, g, b, a] = shade.rgba;
        cell(
            [
                shade.x,
                shade.y,
                shade.x.saturating_add(shade.width),
                shade.y.saturating_add(shade.height),
            ],
            Color::from_rgba8(r, g, b, f32::from(a) / 255.0),
        );
    });
}

/// `cells`, each its device pixels (left, top, right, bottom) and its
/// colour, laid source over in their order as one picture: its parts, each
/// a run of pixels along a row that every cell covers whole or not at all,
/// with the colour composited there, those of no colour left out. `None`
/// where the parts would take more than the shadows' cache bound
/// ([`shadow::fits_cells`]).
fn composited(cells: &[([i32; 4], Color)]) -> Option<Vec<([i32; 4], Color)>> {
    let mut xs: Vec<i32> = cells
        .iter()
        .flat_map(|([x0, _, x1, _], _)| [*x0, *x1])
        .collect();
    let mut ys: Vec<i32> = cells
        .iter()
        .flat_map(|([_, y0, _, y1], _)| [*y0, *y1])
        .collect();
    for edges in [&mut xs, &mut ys] {
        edges.sort_unstable();
        edges.dedup();
    }
    let (wide, high) = (xs.len().saturating_sub(1), ys.len().saturating_sub(1));
    let parts = wide.saturating_mul(high);
    if !shadow::fits_cells(parts.saturating_mul(std::mem::size_of::<[f32; 4]>())) {
        return None;
    }
    // Premultiplied, each part's colour so far.
    let mut picture = vec![[0.0_f32; 4]; parts];
    for ([x0, y0, x1, y1], color) in cells {
        let (Ok(left), Ok(right), Ok(top), Ok(bottom)) = (
            xs.binary_search(x0),
            xs.binary_search(x1),
            ys.binary_search(y0),
            ys.binary_search(y1),
        ) else {
            continue;
        };
        let a = color.a;
        let source = [color.r * a, color.g * a, color.b * a, a];
        for row in top..bottom {
            for column in left..right {
                let Some(under) = picture.get_mut(row.saturating_mul(wide).saturating_add(column))
                else {
                    continue;
                };
                for (under, over) in under.iter_mut().zip(source) {
                    *under = over + *under * (1.0 - a);
                }
            }
        }
    }
    let mut out = Vec::new();
    for (row, (top, bottom)) in ys.iter().zip(ys.iter().skip(1)).enumerate() {
        let mut run: Option<([i32; 4], [f32; 4])> = None;
        for (column, (left, right)) in xs.iter().zip(xs.iter().skip(1)).enumerate() {
            let Some(&here) = picture.get(row.saturating_mul(wide).saturating_add(column)) else {
                continue;
            };
            match &mut run {
                Some((edges, colour)) if *colour == here => edges[2] = *right,
                _ => {
                    out.extend(run.take());
                    run = Some(([*left, *top, *right, *bottom], here));
                }
            }
        }
        out.extend(run);
    }
    Some(
        out.into_iter()
            .filter(|(_, [.., a])| *a > 0.0)
            .map(|(edges, [r, g, b, a])| {
                let a = a.min(1.0);
                let straight = |c: f32| (c / a).clamp(0.0, 1.0);
                (
                    edges,
                    Color::from_rgba(straight(r), straight(g), straight(b), a),
                )
            })
            .collect(),
    )
}

/// How wide a line of `width` is drawn at `scale` physical pixels per
/// logical one, and the share of its alpha it is drawn at: one narrower
/// than a physical pixel as one pixel at its share of it where
/// [`crate::scale::qt_raster`] holds, every other, every line of a part Qt
/// Quick's scene graph draws ([`crate::scale::with_scene_graph`]) and every
/// line under no raster rule, as it is.
fn band(width: f32, scale: f32) -> (f32, f32) {
    let share = width * scale;
    if share > 0.0 && share < 1.0 && crate::scale::qt_raster() && !crate::scale::scene_graph() {
        (1.0 / scale, share)
    } else {
        (width, 1.0)
    }
}

/// The widest pen Qt draws as its 1 px pen that a preset states: Breeze's
/// frame pen, 1.001 (kde-breeze's `scrollbar.thumb` stroke, Breeze's
/// `PenWidth::Frame`), which model T fits as the 1 px one (probe G7,
/// K448: K172's thumb, 22 of 22 rows within 2 steps; probe G2, K442:
/// the combo box's frame and shadow).
const FRAME_PEN: f32 = 1.001;

/// How far inside a part's edge the centre of Qt's 1 px pen lies that draws
/// its line `width` wide, where model T is measured for it:
/// for a line 1 wide up to Breeze's frame pen ([`FRAME_PEN`]) where the
/// part states it (`PartStyle::stroke_inset`: probe FP's recorded paths,
/// 0.5005 for a frame of 1, 0.5015 for a button's 1.001), else half the
/// line (probe P21c, K388: a frame; probe G7, K448: the thumb's path at
/// 7.5005 on a thumb from 7); on the edge where the part states the inset
/// 0, the pen's outer half then cut by the part's clip (K217, K449: a
/// hovered table cell, #9bd5f3 at 0.75 and #a9dbf5 at 0.5 on a whole edge;
/// probe FP2: the pen of 1 centred on the cell's edge, clipped to the
/// cell). `None` for any other line.
fn pen_inset(width: f32, inset: Option<f32>) -> Option<f32> {
    (1.0 - f32::EPSILON..=FRAME_PEN + f32::EPSILON)
        .contains(&width)
        .then(|| inset.unwrap_or(width / 2.0))
}

/// Draws the line `width` wide in `color`, aligned `align`, along the
/// inside of the edge of `bounds`, its corners of `radii`, below scale 1 as
/// Qt's antialiased 1 px pen draws it there (probe P21c, K388 and K390:
/// kde.md D42, kde-more.md K162, K266, K328, K172; K217; probe G1): the
/// passes core's `qt_pen_path` gives for the pen along the box whose edge
/// is the pen's centre ([`qt_line`]), laid as cells ([`lay`]), all of it
/// cut to the device span ([`span`]) of the widget its painter states
/// ([`crate::scale::with_widget`]; rule CHILD: K413, the combo box's rows;
/// K217). With a `fill`, Qt's brush on the same path is laid under it
/// ([`native_theme::qt_fill_path`]), each pixel the pen and the fill in one
/// colour, as Qt fills and strokes one path; over the whole of an opaque
/// fill the pen's passes are laid in Qt's 8-bit arithmetic.
/// `false`, drawing nothing, at scale 1 and above, for a line
/// [`pen_inset`] has no pen for, where no [`crate::scale::qt_raster`]
/// holds, or where the pen cannot be laid (a box too small for its path,
/// [`shadow::TooLarge`]).
fn pen_ring<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radii: [f32; 4],
    (width, align, inset): (f32, LineAlign, Option<f32>),
    (color, fill): (Color, Option<Color>),
    scale: f32,
) -> bool {
    if pen_inset(width, inset).is_none()
        || !(scale.is_finite() && scale > 0.0 && scale < 1.0)
        || !crate::scale::qt_raster()
    {
        return false;
    }
    match qt_line(bounds, radii, (width, align, inset), color, scale) {
        Some(line) => {
            let mut passes = Vec::with_capacity(2);
            if let Some(fill) = fill {
                passes.push(qt_fill(line.centre, fill, scale));
            }
            passes.push(line.pen);
            lay(renderer, &passes, scale)
        }
        None => false,
    }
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
/// pixel wide or wider, the scale or `at` not finite, or where no
/// [`crate::scale::qt_raster`] holds (iced's own line then).
pub(crate) fn thin_pen(width: f32, at: f32, scale: f32) -> Option<(f64, f32)> {
    let share = width * scale;
    (crate::scale::qt_raster()
        && scale.is_finite()
        && scale > 0.0
        && at.is_finite()
        && share > 0.0
        && share < 1.0)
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
/// colour. Without Qt's raster rule a line so narrow has a pixel of its own
/// ([`on_its_pixel`]).
pub(crate) fn pen_drawn(
    line: Rectangle,
    upright: bool,
    at: PenAt,
    color: Color,
) -> (Rectangle, Color) {
    let scale = crate::scale::current();
    match pen_line(line, upright, at, scale) {
        Some((thin, share)) => (thin, color.scale_alpha(share)),
        None => (on_its_pixel(line, upright, false), color),
    }
}

/// `line`, a straight line in the window, upright or not, where it is drawn
/// on a pixel of its own although it is narrower than one; any other line,
/// and every line under Qt's raster rule, as it is.
///
/// iced snaps each side of a quad to the nearest pixel edge (iced_wgpu
/// 0.14.0 `shader/quad/solid.wgsl`, `solid_vs_main`), so that a line half a
/// pixel wide (the macOS presets' `separator.thickness`) whose two sides
/// snap to one edge is drawn on no pixel. Such a line is moved to the pixel
/// before that edge, the last of the part it ends, or, `leading`, to the
/// one after it, the first of the part it begins; one iced gives a pixel
/// keeps it. Where a [`window_scale`](crate::widgets::window_scale) states
/// the scale the line fills its pixel. Where none does the scale may be any,
/// so the line keeps its width, and one half a pixel wide or wider lies
/// where it has one pixel at 1 and at 2.
pub(crate) fn on_its_pixel(line: Rectangle, upright: bool, leading: bool) -> Rectangle {
    let scale = crate::scale::current();
    let moved = crate::scale::scrolled();
    let (at, width) = if upright {
        (line.x, line.width)
    } else {
        (line.y - moved, line.height)
    };
    if !(width > 0.0 && width * scale < 1.0) || crate::scale::qt_raster() {
        return line;
    }
    // The shader's rounding, which takes a side 0.001 below a half as on it.
    let edge = |v: f32| (v * scale + 0.501).floor();
    let first = edge(at);
    let kept = edge(at + width) > first;
    let (at, width) = match (kept, crate::scale::stated().is_some()) {
        (true, false) => return line,
        (false, false) if leading => (first / scale, width.max(0.5 / scale)),
        // The start rounds to the pixel before, the end to the edge; 33/64,
        // which an `f32` holds beside a scroll of 100 000 pixels too.
        (false, false) => ((first - 0.515_625) / scale, width),
        (_, true) if kept || leading => (first / scale, 1.0 / scale),
        (_, true) => ((first - 1.0) / scale, 1.0 / scale),
    };
    if upright {
        Rectangle {
            x: at,
            width,
            ..line
        }
    } else {
        Rectangle {
            y: at + moved,
            height: width,
            ..line
        }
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
        // The line as wide as the first pass's.
        let drawn = mixed(pass);
        let drawn = drawn.on_whole_pixels().unwrap_or(drawn);
        let in_line_color = matches!(&pass.fill, Some(IndicatorFill::LineColor { .. }));
        if !in_line_color
            && drawn.is_formed(radii)
            && crate::opacity::with_opacity(pass.opacity, || {
                let scale = crate::scale::current();
                form::paint_formed(renderer, bounds, radii, &drawn, (&[], &[]), scale)
            })
        {
            continue;
        }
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
        let fill = fill.map(|fill| fill.scale_alpha(pass.opacity));
        let qt_line = match &drawn.line {
            None => Some(None),
            Some(Lines::Uniform {
                width,
                color,
                align,
            }) => Some(Some((*width, color.scale_alpha(pass.opacity), *align))),
            Some(Lines::Sides { .. }) => None,
        };
        // Each further pass as Qt's raster engine lays it, where the first
        // is ([`paint_part_in`]), so that its line covers each pixel as the
        // first one's does (K211).
        if crate::scale::stated().is_some()
            && crate::scale::qt_raster()
            && !crate::scale::scene_graph()
            && let Some(line) = qt_line
            && qt_part(
                renderer,
                bounds,
                radii,
                fill.map(|fill| (fill, drawn.fill_insets())),
                (line, drawn.inset),
                QtLaid::All,
                crate::scale::current(),
            )
        {
            continue;
        }
        if let Some(fill) = fill {
            body(renderer, bounds, radii, drawn.fill_insets(), fill);
        }
        if let Some(line) = &drawn.line {
            stroke(renderer, bounds, radii, (line, drawn.inset), pass.opacity);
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
/// lays the sides' bands ([`band`]), as also where no
/// [`crate::scale::qt_raster`] holds.
fn side_lines(
    bounds: Rectangle,
    radii: [f32; 4],
    widths: [f32; 4],
    colors: [Option<Color>; 4],
    scale: f32,
) -> Vec<(Rectangle, Color)> {
    let pens = if !crate::scale::qt_raster() {
        None
    } else if crate::scale::frame_column() {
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
            .any(|(width, _)| pen_inset(*width, None) != Some(0.5))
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
/// width, the left and right between them, so no two overlap; one narrower
/// than a pixel on one of its own ([`on_its_pixel`]), where it may cross
/// another at a corner.
fn sides(
    outer: Rectangle,
    bands: [(f32, f32); 4],
    colors: [Option<Color>; 4],
) -> Vec<(Rectangle, Color)> {
    let [top, right, bottom, left] = bands.map(|(width, _)| width);
    let inner = grown(outer, [-top, -right, -bottom, -left]);
    let top = Rectangle {
        x: outer.x,
        y: outer.y,
        width: outer.width,
        height: top,
    };
    let right = Rectangle {
        x: inner.x + inner.width,
        y: inner.y,
        width: right,
        height: inner.height,
    };
    let bottom = Rectangle {
        x: outer.x,
        y: inner.y + inner.height,
        width: outer.width,
        height: bottom,
    };
    let left = Rectangle {
        x: outer.x,
        y: inner.y,
        width: left,
        height: inner.height,
    };
    let quads = [
        on_its_pixel(top, false, true),
        on_its_pixel(right, true, false),
        on_its_pixel(bottom, false, false),
        on_its_pixel(left, true, true),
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
            color: rgba(crate::to_color(layer.color)),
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

/// `shadow`, a toolkit style's own, as iced draws it round a quad of the
/// part on `bounds`, its corners of `radius`: for a part [`paint_part`]
/// draws over it, whose theme states no shadow.
#[cfg(feature = "iced_aw")]
pub(crate) fn paint_iced_shadow<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radius: Radius,
    shadow: iced_core::Shadow,
) {
    let corners = Border {
        radius,
        ..Border::default()
    };
    let shadow = iced_core::Shadow {
        color: ink(shadow.color),
        ..shadow
    };
    renderer.fill_quad(
        Quad {
            shadow,
            ..quad(on_pixels(bounds), corners)
        },
        Color::TRANSPARENT,
    );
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
    shadows_on(renderer, bounds, (radii, false), layers, over);
}

/// [`shadows`] of a box whose corners, of `radii`, follow the continuous
/// curve where `continuous`.
fn shadows_on<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    (radii, continuous): ([f32; 4], bool),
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
        continuous,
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
/// painter's cache of 8 MiB is not drawn. So are a fill's linear gradient,
/// each side's own colour and width and the continuous corner: in a tree
/// not wrapped the gradient is its colour halfway along, the corner a
/// circle's, the stroke as [`Stroke::prevailing`] reduces it, and one it
/// does not reduce that ends in a rounded corner, or runs round one of a
/// part with no opaque fill, draws no line; the fill, the corners and the
/// shadows stay.
///
/// # Errors
///
/// [`Unmapped`] at `home` where the part states a value the painter cannot
/// draw: a fill of gradients alone that come to no one linear gradient, a
/// stroke whose side is painted in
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
        over: false,
    }))
}

/// `content` with a part looking as `look` drawn over it, where
/// [`look_box`] draws it under: for a widget that paints its own ground,
/// which would cover a line drawn under it (`iced_aw`'s menu bar, which
/// draws its fill alone).
#[cfg(feature = "iced_aw")]
pub(crate) fn look_over<'a, Message, Renderer>(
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
        over: true,
    })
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
        over: false,
    })
}

/// The widget [`part_box`] and `look_over` (feature `iced_aw`) return.
struct PartBox<'a, Message, Renderer> {
    look: Look,
    content: Element<'a, Message, Theme, Renderer>,
    /// Whether the part is drawn over `content` (`look_over`), else under
    /// it.
    over: bool,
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
        let shown = viewport.intersects(&painted_bounds(bounds, &self.look));
        let paint = |renderer: &mut Renderer| {
            if shown {
                crate::scale::with_widget(bounds, || paint_part(renderer, bounds, &self.look));
            }
        };
        if !self.over {
            paint(renderer);
        }
        let style = renderer::Style {
            text_color: self.look.text.map_or(style.text_color, ink),
        };
        self.content
            .as_widget()
            .draw(tree, renderer, theme, &style, layout, cursor, viewport);
        if self.over {
            paint(renderer);
        }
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
