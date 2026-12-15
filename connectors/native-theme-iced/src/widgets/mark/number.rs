//! [`number_arrows`]: `iced_aw`'s number input with `marks.arrow` at its
//! step buttons (feature `iced_aw`).

use std::cell::Cell;
use std::fmt::Display;
use std::rc::Rc;
use std::str::FromStr;

use iced_aw::style::Status;
use iced_aw::style::number_input::Style;
use iced_aw::widget::NumberInput;
use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Length, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay, renderer, svg, text,
};
use native_theme::{IconStated, ResolvedTheme, WidgetState};
use num_traits::{Bounded, Num, NumAssignOps};

use super::{Turn, Written};
use crate::text_color_of;

/// The step buttons' arrows in the field's text colour: at rest
/// `input.text(NONE).color`, disabled `input.text(DISABLED).color` faded by
/// `input.disabled_opacity` where stated; each `None` where the theme
/// leaves it unstated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StepColors {
    pub(crate) enabled: Option<Color>,
    pub(crate) disabled: Option<Color>,
}

impl StepColors {
    pub(crate) fn of(r: &ResolvedTheme) -> Self {
        let i = &r.input;
        Self {
            enabled: text_color_of(&i.text(WidgetState::NONE)),
            disabled: text_color_of(&i.text(WidgetState::DISABLED)).map(|mut c| {
                if let Some(opacity) = i.disabled_opacity {
                    c.a *= opacity;
                }
                c
            }),
        }
    }

    fn at(self, status: Status) -> Option<Color> {
        match status {
            Status::Disabled => self.disabled,
            _ => self.enabled,
        }
    }
}

/// The step buttons' style where their letters stay: no fill of their own
/// and the letters in the field's text colour by status; in a status whose
/// colour the theme leaves unstated, iced_aw's own (`primary`).
pub(crate) fn number_steps(colors: StepColors) -> impl Fn(&Theme, Status) -> Style + Clone + use<> {
    move |theme, status| match colors.at(status) {
        Some(icon_color) => Style {
            button_background: None,
            icon_color,
        },
        None => iced_aw::style::number_input::primary(theme, status),
    }
}

/// The arrows `marks.arrow` gives a number input, up and down, at
/// `combo_box.chevron(NONE)`'s size and stroke width; `None` where the
/// theme states no arrow, or the chevron no size or stroke, or the arrow is
/// a shape [`super::mark`] cannot draw.
pub(crate) fn step_arrows(r: &ResolvedTheme) -> Option<[Written; 2]> {
    let shape = r.marks.arrow.as_ref()?;
    let chevron = r.combo_box.chevron(WidgetState::NONE);
    let size = chevron
        .stated
        .contains(IconStated::SIZE)
        .then_some(chevron.size)?;
    let stroke = chevron
        .stated
        .contains(IconStated::STROKE_WIDTH)
        .then_some(chevron.stroke_width)
        .flatten();
    Some([
        Written::at(shape, size, stroke, Turn::Up).ok()?,
        Written::at(shape, size, stroke, Turn::Down).ok()?,
    ])
}

/// What the style function was asked while the input drew: whether each
/// button is disabled, the decrease button's first (iced_aw 0.14.1
/// `src/widget/number_input.rs`, `draw`).
#[derive(Clone, Copy, Default)]
struct Asked {
    disabled: [Option<bool>; 2],
    count: usize,
}

/// A number input with arrows painted at its step buttons.
struct NumberArrows<'a, Message, Renderer> {
    input: Element<'a, Message, Theme, Renderer>,
    arrows: [Written; 2],
    colors: StepColors,
    asked: Rc<Cell<Asked>>,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for NumberArrows<'_, Message, Renderer>
where
    Renderer: text::Renderer + svg::Renderer,
{
    fn tag(&self) -> tree::Tag {
        self.input.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.input.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.input.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.input.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.input.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.input.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.input.as_widget_mut().layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.input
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
        self.input.as_widget_mut().update(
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
        self.input
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    /// The input, its letters transparent, then an arrow centred in each
    /// step button: up in the increase button, the modifiers' first, and
    /// down in the decrease button, in the colour of the status the
    /// input's style was asked for each.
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
        self.asked.set(Asked::default());
        self.input
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
        let [decrease, increase] = self.asked.get().disabled;
        let Some(modifiers) = layout.children().nth(1) else {
            return;
        };
        let mut buttons = modifiers.children();
        let (Some(up), Some(down)) = (buttons.next(), buttons.next()) else {
            return;
        };
        let [up_arrow, down_arrow] = &self.arrows;
        for (button, arrow, disabled) in [(up, up_arrow, increase), (down, down_arrow, decrease)] {
            let status = if disabled == Some(true) {
                Status::Disabled
            } else {
                Status::Active
            };
            let color = self.colors.at(status).unwrap_or(style.text_color);
            arrow.draw(renderer, button.bounds().center(), color, None, *viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.input
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

/// `input`, `iced_aw`'s number input, with `marks.arrow` up and down at its
/// two step buttons, in place of the letters of its icon font, which it
/// draws transparent: at `combo_box.chevron(NONE)`'s size and stroke width
/// (as the sorted header's arrow; the model has no part for a spin box's
/// arrows), centred in each button's place read from the input's layout,
/// in the field's text colour, `input.text(NONE).color`, and a button that
/// cannot step further in `input.text(DISABLED).color` faded by
/// `input.disabled_opacity` where stated, as iced_aw asks its style for
/// each button; the text colour handed down where the theme states none.
/// The buttons have no fill of their own.
///
/// Where the theme states no arrow, or the chevron no size or stroke width,
/// or the arrow is a shape this version cannot draw, iced_aw's letters stay,
/// in the field's text colour where the theme states it, else in iced_aw's
/// own style. Do not call `ignore_buttons(true)` on an input drawn with
/// this: iced_aw 0.14.1's setter is public but the field private, so the
/// arrows are painted at the step buttons' places whether they show or
/// not.
///
/// Requires the `iced_aw` feature and a renderer that draws svgs (iced's
/// `svg` feature).
///
/// # Errors
///
/// None in this version: a value the arrows cannot be drawn in leaves
/// iced_aw's letters.
pub fn number_arrows<'a, T, Message, Renderer>(
    r: &ResolvedTheme,
    input: NumberInput<'a, T, Message, Theme, Renderer>,
) -> crate::Mapped<Element<'a, Message, Theme, Renderer>>
where
    T: 'a + Num + NumAssignOps + PartialOrd + Display + FromStr + ToString + Clone + Bounded,
    Message: 'a + Clone,
    Renderer: 'a + text::Renderer<Font = iced_core::Font> + svg::Renderer,
{
    let colors = StepColors::of(r);
    let Some(arrows) = step_arrows(r) else {
        return Ok(input.style(number_steps(colors)).into());
    };
    let asked = Rc::new(Cell::new(Asked::default()));
    let record = Rc::clone(&asked);
    let input = input.style(move |_theme, status| {
        let mut now = record.get();
        if let Some(slot) = now.disabled.get_mut(now.count) {
            *slot = Some(status == Status::Disabled);
        }
        now.count = now.count.saturating_add(1);
        record.set(now);
        Style {
            button_background: None,
            icon_color: Color::TRANSPARENT,
        }
    });
    Ok(Element::new(NumberArrows {
        input: input.into(),
        arrows,
        colors,
        asked,
    }))
}
