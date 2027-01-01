//! A number field's two step buttons: where the theme puts them, their boxes
//! and the arrows, or the plus and minus, drawn in them, for [`super::NumberField`]
//! and `number_arrows`.

use iced_core::{
    Color, Pixels, Point, Rectangle, Shell, Size, alignment, layout, svg, text, time::Instant,
};
use native_theme::{Direction, IconStated, IconStyle, ResolvedTheme, StepButtons, WidgetState};

use self::boxes::StepBoxes;
use super::mark::{MarkPaint, Turn, Written, faded_paint};
use crate::fade::{Fades, FlagRuns};
use crate::opacity::ink;
use crate::{Mapped, text_color_of};

mod boxes;

/// The step buttons' arrows' colours: `input.step_arrow`'s in each state,
/// and where the theme leaves that unstated the field's text colour, at rest
/// `input.text(NONE).color`, disabled `input.text(DISABLED).color`, faded by
/// `input.disabled_opacity` where that is the one at rest; each `None` where
/// the theme leaves both unstated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StepColors {
    pub(crate) enabled: Option<Color>,
    pub(crate) hovered: Option<Color>,
    pub(crate) pressed: Option<Color>,
    pub(crate) disabled: Option<Color>,
}

impl StepColors {
    pub(crate) fn of(r: &ResolvedTheme) -> Self {
        let i = &r.input;
        let arrow = |state| MarkPaint::of(&i.step_arrow(state)).color;
        let text = text_color_of(&i.text(WidgetState::NONE));
        Self {
            enabled: arrow(WidgetState::NONE).or(text),
            hovered: arrow(WidgetState::HOVER).or(text),
            pressed: arrow(WidgetState::HOVER | WidgetState::PRESSED).or(text),
            disabled: arrow(WidgetState::DISABLED).or_else(|| {
                let disabled = text_color_of(&i.text(WidgetState::DISABLED));
                disabled.map(|mut c| {
                    if let Some(opacity) = i.disabled_opacity
                        && disabled == text
                    {
                        c.a *= opacity;
                    }
                    c
                })
            }),
        }
    }

    /// The colour of the arrow of a button at `state`.
    fn at(self, state: WidgetState) -> Option<Color> {
        if state.contains(WidgetState::DISABLED) {
            self.disabled
        } else if state.contains(WidgetState::PRESSED) {
            self.pressed
        } else if state.contains(WidgetState::HOVER) {
            self.hovered
        } else {
            self.enabled
        }
    }
}

/// The fades of a number field's arrows, `input.step_arrow(NONE)`'s.
pub(crate) fn step_arrow_fades(r: &ResolvedTheme) -> Option<FlagRuns<IconStated>> {
    FlagRuns::of(
        r,
        r.input.step_arrow(WidgetState::NONE).stated_fades(),
        "input.step_arrow(NONE).fades",
        IconStated::COLOR.union(IconStated::OPACITY),
    )
}

/// The arrows `marks.arrow` gives a number field, up and down, at
/// `input.step_arrow(NONE)`'s size and stroke width; `None` where the theme
/// states no arrow, or no size for it, or the arrow is a shape
/// [`super::mark()`] cannot draw: the renderer's chevrons stand there, not
/// another widget's arrow.
pub(crate) fn step_arrows(r: &ResolvedTheme) -> Option<[Written; 2]> {
    let shape = r.marks.arrow.as_ref()?;
    let part: IconStyle = r.input.step_arrow(WidgetState::NONE);
    let size = part
        .stated
        .contains(IconStated::SIZE)
        .then_some(part.size)?;
    let stroke = part
        .stroke_width
        .filter(|_| part.stated.contains(IconStated::STROKE_WIDTH));
    Some([
        Written::at(shape, size, stroke, Turn::Up).ok()?,
        Written::at(shape, size, stroke, Turn::Down).ok()?,
    ])
}

/// The increase and the decrease button's signs where the buttons stand
/// beside each other (`input.step_buttons` `Row`).
const SIGNS: [&str; 2] = ["+", "\u{2212}"];

/// The two step buttons' arrows, or their plus and minus, the increase
/// button's first, each in its own state's colour by its own fades.
pub(crate) struct StepArrows {
    /// Up and down; `None` where the theme gives none that can be drawn, and
    /// where the signs take their place.
    pub(crate) marks: Option<[Written; 2]>,
    /// Whether the buttons hold [`SIGNS`].
    signs: bool,
    /// `input.step_arrow(NONE)`'s size, else the field's text's, for the
    /// signs; the renderer's own text size where the theme states neither.
    sign_size: Option<f32>,
    pub(crate) colors: StepColors,
    fades: Option<FlagRuns<IconStated>>,
    /// `input.step_button`, where the theme states a box to draw.
    boxes: Option<StepBoxes>,
}

impl StepArrows {
    /// `r`'s.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the buttons' boxes in a
    /// form iced cannot draw.
    pub(crate) fn of(r: &ResolvedTheme) -> Mapped<Self> {
        let signs = is_row(r);
        let own = r.input.step_arrow(WidgetState::NONE);
        Ok(Self {
            boxes: StepBoxes::of(r)?,
            marks: if signs { None } else { step_arrows(r) },
            signs,
            sign_size: Some(own.size)
                .filter(|size| {
                    own.stated.contains(IconStated::SIZE) && size.is_finite() && *size > 0.0
                })
                .or_else(|| super::drop_down::text_size(&r.input.text(WidgetState::NONE))),
            colors: StepColors::of(r),
            fades: step_arrow_fades(r),
        })
    }

    /// Paints the boxes of `buttons` at `states` in the field at `field`.
    /// Whether their glyphs need a layer made after them
    /// ([`super::row::over_the_parts`]).
    pub(crate) fn draw_boxes<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        buttons: [Rectangle; 2],
        states: [WidgetState; 2],
        field: Rectangle,
        clip: Rectangle,
    ) -> bool {
        (self.boxes.as_ref())
            .is_some_and(|boxes| boxes.draw(renderer, buttons, states, field, clip))
    }

    /// The size `renderer` draws the signs at.
    pub(crate) fn sign_size_in<Renderer: text::Renderer>(&self, renderer: &Renderer) -> Pixels {
        self.sign_size
            .map_or_else(|| renderer.default_size(), Pixels)
    }

    /// Whether [`Self::draw`] draws the buttons' glyphs: the theme's arrows
    /// or the signs.
    pub(crate) fn has_glyphs(&self) -> bool {
        self.signs || self.marks.is_some()
    }

    /// The frame at `now` of buttons at `states`, their progress in `fades`,
    /// asking for the next one while a fade runs.
    pub(crate) fn frame<Message>(
        &self,
        fades: &mut [Fades; 2],
        states: [WidgetState; 2],
        now: Instant,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Some(runs) = &self.fades {
            for (fades, state) in fades.iter_mut().zip(states) {
                if fades.frame(runs, state, now).1 {
                    shell.request_redraw();
                }
            }
        }
    }

    /// The paint of the arrow of a button at `state`, its progress in
    /// `fades`, in `text` where the theme states no colour for it.
    pub(crate) fn paint(&self, fades: &Fades, state: WidgetState, text: Color) -> MarkPaint {
        faded_paint(self.fades.as_ref(), fades, state, text, |x| MarkPaint {
            color: self.colors.at(x).map(ink),
            ..MarkPaint::default()
        })
    }

    /// The theme's arrows, or the signs in the renderer's default font, each
    /// centred in its button of `buttons`.
    pub(crate) fn draw<Renderer: text::Renderer + svg::Renderer>(
        &self,
        renderer: &mut Renderer,
        buttons: [Rectangle; 2],
        fades: &[Fades; 2],
        states: [WidgetState; 2],
        text: Color,
        clip: Rectangle,
    ) {
        if self.signs {
            let size = self.sign_size_in(renderer);
            let font = renderer.default_font();
            for (((sign, button), state), fades) in SIGNS.iter().zip(buttons).zip(states).zip(fades)
            {
                let paint = self.paint(fades, state, text);
                renderer.fill_text(
                    text::Text {
                        content: (*sign).to_owned(),
                        bounds: button.size(),
                        size,
                        line_height: text::LineHeight::default(),
                        font,
                        align_x: text::Alignment::Center,
                        align_y: alignment::Vertical::Center,
                        shaping: text::Shaping::Advanced,
                        wrapping: text::Wrapping::None,
                    },
                    button.center(),
                    paint.color.unwrap_or(text),
                    clip,
                );
            }
            return;
        }
        let Some(marks) = &self.marks else {
            return;
        };
        for (((mark, button), state), fades) in marks.iter().zip(buttons).zip(states).zip(fades) {
            let paint = self.paint(fades, state, text);
            let color = paint.color.unwrap_or(text);
            mark.draw(renderer, button.center(), color, paint.opacity, clip);
        }
    }
}

/// Whether `r`'s step buttons stand beside each other
/// (`input.step_buttons`), not one above the other.
pub(crate) fn is_row(r: &ResolvedTheme) -> bool {
    r.input.step_buttons == Some(StepButtons::Row)
}

/// Where the two step buttons stand: `input.step_column`'s place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StepColumn {
    /// The column's distance, or the row's, from the field's trailing edge.
    gap: f32,
    /// A button's width.
    width: f32,
    /// The column's or the row's height; the field's where `None`.
    height: Option<f32>,
    /// The buttons stand beside each other, the decrease button first in the
    /// reading direction.
    row: bool,
    /// The context's direction is right to left: the trailing edge is the
    /// left one.
    pub(crate) rtl: bool,
}

impl StepColumn {
    /// The column of `r`; `None` where it states none.
    pub(crate) fn of(r: &ResolvedTheme) -> Option<Self> {
        let [gap, width, height] = r.input.step_column?;
        Some(Self {
            gap,
            width,
            height: Some(height),
            row: is_row(r),
            rtl: r.context.direction == Direction::Rtl,
        })
    }

    /// A column `width` wide and as high as the field, `gap` from its
    /// trailing edge.
    pub(crate) fn in_field(gap: f32, width: f32, rtl: bool) -> Self {
        Self {
            gap,
            width,
            height: None,
            row: false,
            rtl,
        }
    }

    /// These buttons beside each other where `row`, each as wide as the
    /// column.
    pub(crate) fn beside(self, row: bool) -> Self {
        Self { row, ..self }
    }

    /// What the buttons take of the field's width: their own and their gap.
    pub(crate) fn taken(self) -> f32 {
        self.gap
            + if self.row {
                self.width + self.width
            } else {
                self.width
            }
    }

    /// The two step buttons of a field at `field`, the increase button's
    /// first, centred in the field's height: the increase button's half of
    /// the column above the decrease button's, or the increase button at the
    /// row's trailing end and the decrease button before it.
    pub(crate) fn buttons(self, field: Rectangle) -> [Rectangle; 2] {
        if self.row {
            let size = Size::new(self.width, self.height.unwrap_or(field.height));
            let y = field.center_y() - size.height / 2.0;
            let at = |from_end: f32| {
                let x = if self.rtl {
                    field.x + from_end
                } else {
                    field.x + field.width - from_end - size.width
                };
                Rectangle::new(Point::new(x, y), size)
            };
            return [at(self.gap), at(self.gap + self.width)];
        }
        let half = Size::new(self.width, self.height.unwrap_or(field.height) / 2.0);
        let x = if self.rtl {
            field.x + self.gap
        } else {
            field.x + field.width - self.gap - half.width
        };
        let y = field.center_y() - half.height;
        [
            Rectangle::new(Point::new(x, y), half),
            Rectangle::new(Point::new(x, y + half.height), half),
        ]
    }

    /// `field`, a text input's node, its text cut where this column starts.
    pub(crate) fn clear_of(self, field: &layout::Node) -> layout::Node {
        let Some((text, icon)) = field.children().split_first() else {
            return field.clone();
        };
        let taken = self.taken();
        let own = text.bounds();
        let (from, to) = if self.rtl {
            (own.x.max(taken), own.x + own.width)
        } else {
            (own.x, (own.x + own.width).min(field.size().width - taken))
        };
        let mut children = vec![
            layout::Node::new(Size::new((to - from).max(0.0), own.height))
                .move_to(Point::new(from, own.y)),
        ];
        children.extend_from_slice(icon);
        layout::Node::with_children(field.size(), children).move_to(field.bounds().position())
    }
}
