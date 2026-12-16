//! [`number_arrows`]: `iced_aw`'s number input with `marks.arrow` at its
//! step buttons (feature `iced_aw`).

use std::fmt::Display;
use std::rc::Rc;
use std::str::FromStr;

use iced_aw::style::Status;
use iced_aw::style::number_input::Style;
use iced_aw::widget::NumberInput;
use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    alignment, mouse, overlay, renderer, svg, text, window,
};
use iced_widget::text_input;
use native_theme::{Direction, IconStated, IconStyle, ResolvedTheme, WidgetState};
use num_traits::{Bounded, Num, NumAssignOps};

use super::super::text_field::{FieldFades, field_state, field_status, state_mut, state_of};
use super::{MarkPaint, Turn, Written, faded_paint};
use crate::fade::{Fades, FlagRuns};
use crate::opacity::ink;
use crate::text_color_of;

/// The step buttons' arrows' colours: `input.step_arrow`'s in each state,
/// and where the theme leaves that unstated the field's text colour, at rest
/// `input.text(NONE).color`, disabled `input.text(DISABLED).color` faded by
/// `input.disabled_opacity` where stated; each `None` where the theme
/// leaves both unstated.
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
                text_color_of(&i.text(WidgetState::DISABLED)).map(|mut c| {
                    if let Some(opacity) = i.disabled_opacity {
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

/// The step buttons' style where their letters stay: no fill of their own
/// and the letters in the arrows' colour at rest and disabled, where the
/// theme states it, else iced_aw's own (`primary`).
pub(crate) fn number_steps(colors: StepColors) -> impl Fn(&Theme, Status) -> Style + Clone + use<> {
    let own = move |status| match status {
        Status::Disabled => colors.disabled,
        _ => colors.enabled,
    };
    move |theme, status| match own(status) {
        Some(icon_color) => Style {
            button_background: None,
            icon_color,
        },
        None => iced_aw::style::number_input::primary(theme, status),
    }
}

/// The fades of a number input's arrows, `input.step_arrow(NONE)`'s.
pub(crate) fn step_arrow_fades(r: &ResolvedTheme) -> Option<FlagRuns<IconStated>> {
    FlagRuns::of(
        r,
        r.input.step_arrow(WidgetState::NONE).stated_fades(),
        "input.step_arrow(NONE).fades",
    )
}

/// The arrows `marks.arrow` gives a number input, up and down, at
/// `input.step_arrow(NONE)`'s size and stroke width, each
/// `combo_box.chevron(NONE)`'s where unstated; `None` where the theme states
/// no arrow, or no size or stroke for it, or the arrow is a shape
/// [`super::mark`] cannot draw.
pub(crate) fn step_arrows(r: &ResolvedTheme) -> Option<[Written; 2]> {
    let shape = r.marks.arrow.as_ref()?;
    let parts = [
        r.input.step_arrow(WidgetState::NONE),
        r.combo_box.chevron(WidgetState::NONE),
    ];
    let size = parts
        .iter()
        .find(|part| part.stated.contains(IconStated::SIZE))
        .map(|part: &IconStyle| part.size)?;
    let stroke = parts
        .iter()
        .find(|part| part.stated.contains(IconStated::STROKE_WIDTH))
        .and_then(|part| part.stroke_width);
    Some([
        Written::at(shape, size, stroke, Turn::Up).ok()?,
        Written::at(shape, size, stroke, Turn::Down).ok()?,
    ])
}

/// Where `input.step_column` places the two step buttons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StepColumn {
    /// The column's distance from the field's trailing edge.
    gap: f32,
    size: Size,
    /// The context's direction is right to left: the trailing edge is the
    /// left one.
    rtl: bool,
}

impl StepColumn {
    /// The column of `r`; `None` where it states none.
    pub(crate) fn of(r: &ResolvedTheme) -> Option<Self> {
        let [gap, width, height] = r.input.step_column?;
        Some(Self {
            gap,
            size: Size::new(width, height),
            rtl: r.context.direction == Direction::Rtl,
        })
    }

    /// `field`, a text input's node, its text cut where this column starts.
    fn clear_of(self, field: &layout::Node) -> layout::Node {
        let Some((text, icon)) = field.children().split_first() else {
            return field.clone();
        };
        let taken = self.gap + self.size.width;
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

    /// `input`, a number input's node of its field and its two step
    /// buttons, with the buttons in this column: centred in the field's
    /// height, the increase button's half above the decrease button's.
    fn applied(self, input: layout::Node) -> layout::Node {
        let [field, steps] = input.children() else {
            return input;
        };
        let [up, down] = steps.children() else {
            return input;
        };
        let bounds = field.bounds();
        let half = Size::new(self.size.width, self.size.height / 2.0);
        let x = if self.rtl {
            bounds.x + self.gap
        } else {
            bounds.x + bounds.width - self.gap - half.width
        };
        let y = bounds.center_y() - half.height;
        // iced_aw's operations go on into each button's letter.
        let button = |own: &layout::Node| layout::Node::with_children(half, own.children().into());
        let buttons = layout::Node::with_children(
            self.size,
            vec![
                button(up),
                button(down).move_to(Point::new(0.0, half.height)),
            ],
        );
        layout::Node::with_children(
            input.size(),
            vec![self.clear_of(field), buttons.move_to(Point::new(x, y))],
        )
    }
}

/// A style function of the input's field.
type FieldStyle = Rc<dyn Fn(&Theme, text_input::Status) -> text_input::Style>;

/// A number input whose field's line fades, with arrows painted at its step
/// buttons.
struct NumberArrows<'a, Message, Renderer> {
    input: Element<'a, Message, Theme, Renderer>,
    /// Up and down; `None` where iced_aw's letters stay.
    arrows: Option<[Written; 2]>,
    /// The step buttons' column; `None` where iced_aw's own layout stays.
    column: Option<StepColumn>,
    colors: StepColors,
    arrow_fades: Option<FlagRuns<IconStated>>,
    style: FieldStyle,
    fades: FieldFades,
}

/// The state the field and the step buttons, the increase button first, are
/// in.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shown {
    field: WidgetState,
    buttons: [WidgetState; 2],
}

/// What [`NumberArrows`] keeps; the input's own state is its child's.
#[derive(Default)]
struct State {
    /// The button pressed and not yet let go of, the increase button's
    /// index first: iced_aw keeps one pressed that is let go of elsewhere
    /// (iced_aw 0.14.1 `src/widget/number_input.rs`, `update`).
    held: Option<usize>,
    /// What the last redraw request showed.
    shown: Option<Shown>,
    line: Fades,
    arrows: [Fades; 2],
}

impl<Message, Renderer> NumberArrows<'_, Message, Renderer>
where
    Renderer: text::Renderer + svg::Renderer,
{
    /// The bounds of the step buttons, the increase button's first.
    fn buttons(layout: Layout<'_>) -> Option<[Rectangle; 2]> {
        let mut buttons = layout.children().nth(1)?.children();
        Some([buttons.next()?.bounds(), buttons.next()?.bounds()])
    }

    /// Whether the input can step further by the button at `button`: iced_aw
    /// answers with a pointer over one it can press (iced_aw 0.14.1
    /// `src/widget/number_input.rs`, `mouse_interaction`).
    fn steps(
        &self,
        child: &Tree,
        button: Rectangle,
        layout: Layout<'_>,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> bool {
        self.input.as_widget().mouse_interaction(
            child,
            layout,
            mouse::Cursor::Available(button.center()),
            viewport,
            renderer,
        ) == mouse::Interaction::Pointer
    }

    /// What the input shows with the pointer at `cursor` and the button
    /// `held` pressed. An input neither of whose buttons steps is disabled,
    /// as iced_aw passes its field no event then.
    fn shown(
        &self,
        tree: &Tree,
        held: Option<usize>,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> Option<Shown> {
        let child = tree.children.first()?;
        let field = layout.children().next()?.bounds();
        let [up, down] = Self::buttons(layout)?;
        let steps = [up, down].map(|b| self.steps(child, b, layout, viewport, renderer));
        let button = |index: usize, bounds: Rectangle, steps: bool| {
            let mut state = WidgetState::NONE;
            if !steps {
                return WidgetState::DISABLED;
            }
            if cursor.is_over(bounds) {
                state |= WidgetState::HOVER;
            }
            if held == Some(index) {
                state |= WidgetState::PRESSED;
            }
            state
        };
        let [up_steps, down_steps] = steps;
        let focused = child
            .children
            .first()
            .and_then(state_of::<text_input::State<Renderer::Paragraph>>)
            .is_some_and(text_input::State::is_focused);
        Some(Shown {
            field: field_state(up_steps || down_steps, focused, cursor.is_over(field)),
            buttons: [button(0, up, up_steps), button(1, down, down_steps)],
        })
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for NumberArrows<'_, Message, Renderer>
where
    Renderer: text::Renderer + svg::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.input)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.input));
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
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        let node = self.input.as_widget_mut().layout(child, renderer, limits);
        match self.column {
            Some(column) => column.applied(node),
            None => node,
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = tree.children.first_mut() {
            self.input
                .as_widget_mut()
                .operate(child, layout, renderer, operation);
        }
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
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        self.input.as_widget_mut().update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        let mut held = state_of::<State>(tree).and_then(|state| state.held);
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                held = Self::buttons(layout)
                    .and_then(|buttons| buttons.iter().position(|b| cursor.is_over(*b)));
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => held = None,
            _ => {}
        }
        let shown = self.shown(tree, held, layout, cursor, viewport, renderer);
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        state.held = held;
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            if state.shown.is_some() && state.shown != shown {
                shell.request_redraw();
            }
            return;
        };
        state.shown = shown;
        let Some(shown) = shown else {
            return;
        };
        self.fades.frame(&mut state.line, shown.field, *now, shell);
        if let Some(runs) = &self.arrow_fades {
            for (fades, button) in state.arrows.iter_mut().zip(shown.buttons) {
                if fades.frame(runs, button, *now).1 {
                    shell.request_redraw();
                }
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match tree.children.first() {
            Some(child) => self
                .input
                .as_widget()
                .mouse_interaction(child, layout, cursor, viewport, renderer),
            None => mouse::Interaction::None,
        }
    }

    /// The input, its field's line by the field's fades and its letters
    /// transparent, then an arrow centred in each step button: up in the
    /// increase button, the modifiers' first, and down in the decrease
    /// button, each in its own state's colour by its own fades.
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
        let (Some(child), Some(state)) = (tree.children.first(), state_of::<State>(tree)) else {
            return;
        };
        let shown = state.shown.or_else(|| {
            self.shown(
                tree,
                None,
                layout,
                mouse::Cursor::Unavailable,
                viewport,
                renderer,
            )
        });
        let Some(shown) = shown else {
            return;
        };
        self.fades.draw(&state.line, shown.field, |x| {
            let own = (self.style)(theme, field_status(x));
            (own.background, own.border)
        });
        self.input
            .as_widget()
            .draw(child, renderer, theme, style, layout, cursor, viewport);
        let (Some(arrows), Some(buttons)) = (&self.arrows, Self::buttons(layout)) else {
            return;
        };
        for (((arrow, button), shown), fades) in arrows
            .iter()
            .zip(buttons)
            .zip(shown.buttons)
            .zip(&state.arrows)
        {
            let paint = faded_paint(
                self.arrow_fades.as_ref(),
                fades,
                shown,
                style.text_color,
                |x| MarkPaint {
                    color: self.colors.at(x).map(ink),
                    ..MarkPaint::default()
                },
            );
            let color = paint.color.unwrap_or(style.text_color);
            arrow.draw(renderer, button.center(), color, paint.opacity, *viewport);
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
        self.input.as_widget_mut().overlay(
            tree.children.first_mut()?,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

/// `input`, `iced_aw`'s number input, its field in the theme `r`'s
/// ([`crate::styles::text_input`], in place of a style of its own), the
/// field's line fading as `input.field`'s fades state, with `marks.arrow`
/// up and down at its two step buttons, in place of the letters of its icon
/// font, which it draws transparent: at `input.step_arrow(NONE)`'s size and
/// stroke width (`combo_box.chevron(NONE)`'s where unstated), centred in
/// each button's place read from the input's layout, in
/// `input.step_arrow`'s colour at rest, with the pointer on the button,
/// pressed and for a button that cannot step further, by the arrow's own
/// fades. Where the theme leaves that colour unstated an arrow is in the
/// field's text colour, `input.text(NONE).color`, and one that cannot step
/// further in `input.text(DISABLED).color` faded by `input.disabled_opacity`
/// where stated; the text colour handed down where the theme states none.
/// The buttons have no fill of their own. They stand in `input.step_column`
/// where the theme states one, a long number cut where it starts, else in
/// iced_aw's own places; from right to left that column stands at the
/// field's left and the number at its right, in place of an alignment of its
/// own.
///
/// Where the theme states no arrow, or no size or stroke width for it, or
/// the arrow is a shape this version cannot draw, iced_aw's letters stay,
/// in the arrows' colours at rest and disabled where the theme states them,
/// else in iced_aw's own style. Do not call `ignore_buttons(true)` on an input drawn with
/// this: iced_aw 0.14.1's setter is public but the field private, so the
/// arrows are painted at the step buttons' places whether they show or
/// not.
///
/// Requires the `iced_aw` feature and a renderer that draws svgs (iced's
/// `svg` feature).
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states the field or a fade in a form
/// iced cannot draw; a value the arrows cannot be drawn in leaves iced_aw's
/// letters.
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
    let arrows = step_arrows(r);
    let column = StepColumn::of(r);
    let input = if column.is_some_and(|column| column.rtl) {
        input.align_x(alignment::Horizontal::Right)
    } else {
        input
    };
    let style: FieldStyle = Rc::new(crate::styles::text_input(r)?);
    let fades = FieldFades::input(r);
    let faded = fades.faded();
    let inner = Rc::clone(&style);
    let input = input.input_style(move |theme, status| {
        let own = inner(theme, status);
        let (background, border) = faded((own.background, own.border));
        text_input::Style {
            background,
            border,
            ..own
        }
    });
    let input = if arrows.is_some() {
        input.style(|_, _| Style {
            button_background: None,
            icon_color: Color::TRANSPARENT,
        })
    } else {
        input.style(number_steps(colors))
    };
    Ok(Element::new(NumberArrows {
        input: input.into(),
        arrows,
        column,
        colors,
        arrow_fades: step_arrow_fades(r),
        style,
        fades,
    }))
}
