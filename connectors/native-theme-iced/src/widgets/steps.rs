//! A number field's two step buttons: where the theme puts them and the
//! arrows drawn in them, for [`super::NumberField`] and `number_arrows`.

use iced_core::layout;
use iced_core::{Color, Point, Rectangle, Shell, Size, svg, time::Instant};
use native_theme::{Direction, IconStated, IconStyle, ResolvedTheme, WidgetState};

use super::mark::{MarkPaint, Turn, Written, faded_paint};
use crate::fade::{Fades, FlagRuns};
use crate::opacity::ink;
use crate::text_color_of;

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

/// The two step buttons' arrows, the increase button's first, each in its
/// own state's colour by its own fades.
pub(crate) struct StepArrows {
    /// Up and down; `None` where the theme gives none that can be drawn.
    pub(crate) marks: Option<[Written; 2]>,
    pub(crate) colors: StepColors,
    fades: Option<FlagRuns<IconStated>>,
}

impl StepArrows {
    /// `r`'s.
    pub(crate) fn of(r: &ResolvedTheme) -> Self {
        Self {
            marks: step_arrows(r),
            colors: StepColors::of(r),
            fades: step_arrow_fades(r),
        }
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

    /// The theme's arrows, each centred in its button of `buttons`.
    pub(crate) fn draw<Renderer: svg::Renderer>(
        &self,
        renderer: &mut Renderer,
        buttons: [Rectangle; 2],
        fades: &[Fades; 2],
        states: [WidgetState; 2],
        text: Color,
        clip: Rectangle,
    ) {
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

/// Where the two step buttons stand: `input.step_column`'s place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StepColumn {
    /// The column's distance from the field's trailing edge.
    gap: f32,
    width: f32,
    /// The column's height; the field's where `None`.
    height: Option<f32>,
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
            rtl,
        }
    }

    /// What the column takes of the field's width: its own and its gap.
    pub(crate) fn taken(self) -> f32 {
        self.gap + self.width
    }

    /// The two step buttons of a field at `field`, the increase button's
    /// first: the column centred in the field's height, the increase
    /// button's half above the decrease button's.
    pub(crate) fn buttons(self, field: Rectangle) -> [Rectangle; 2] {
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
