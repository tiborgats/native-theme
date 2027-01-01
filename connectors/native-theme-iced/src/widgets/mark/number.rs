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
    Clipboard, Color, Element, Event, Length, Pixels, Point, Rectangle, Shell, Size, Theme, Vector,
    Widget, keyboard, mouse, overlay, renderer, svg, text, window,
};
use iced_widget::text_input;
use native_theme::{Direction, ResolvedTheme, WidgetState};
use num_traits::{Bounded, Num, NumAssignOps};

use super::super::row::over_the_parts;
use super::super::steps::{StepArrows, StepColumn, StepPaints, is_row, letter_color};
use super::super::text_field::{FieldFades, field_state, field_status, state_mut, state_of};
use crate::fade::Fades;

/// The step buttons' style where their letters stay: no fill of their own
/// and the letters in the arrows' colour at rest and disabled, of a disabled
/// input while `off` says so, where the theme states it, else iced_aw's own
/// (`primary`).
pub(crate) fn number_steps(
    paints: StepPaints,
    off: Rc<Cell<bool>>,
) -> impl Fn(&Theme, Status) -> Style + Clone + use<> {
    move |theme, status| {
        let state = match status {
            Status::Disabled => WidgetState::DISABLED,
            _ => WidgetState::NONE,
        };
        let paint = paints.at(state, off.get());
        match paint.color {
            Some(color) => Style {
                button_background: None,
                icon_color: letter_color(paint, color),
            },
            None => iced_aw::style::number_input::primary(theme, status),
        }
    }
}

/// `input`, a number input's node of its field and its two step buttons,
/// with the buttons in `column`.
fn in_column(column: StepColumn, input: layout::Node) -> layout::Node {
    let [field, steps] = input.children() else {
        return input;
    };
    let [up, down] = steps.children() else {
        return input;
    };
    let [up_box, down_box] = column.buttons(field.bounds());
    let both = up_box.union(&down_box);
    // iced_aw's operations go on into each button's letter.
    let button = |own: &layout::Node, bounds: Rectangle| {
        layout::Node::with_children(bounds.size(), own.children().into())
            .move_to(Point::new(bounds.x - both.x, bounds.y - both.y))
    };
    let buttons = layout::Node::with_children(
        both.size(),
        vec![button(up, up_box), button(down, down_box)],
    );
    layout::Node::with_children(
        input.size(),
        vec![column.clear_of(field), buttons.move_to(both.position())],
    )
}

/// A style function of the input's field.
type FieldStyle = Rc<dyn Fn(&Theme, text_input::Status) -> text_input::Style>;

/// A number input whose field's line fades, with arrows painted at its step
/// buttons.
struct NumberArrows<'a, Message, Renderer> {
    input: Element<'a, Message, Theme, Renderer>,
    /// The arrows; iced_aw's letters stay where they hold no marks.
    arrows: StepArrows,
    /// Whether the input being drawn is disabled, for those letters
    /// ([`number_steps`]).
    off: Rc<Cell<bool>>,
    /// The step buttons' column, where the theme states one.
    column: Option<StepColumn>,
    /// The field's padding at its trailing edge, where the theme states
    /// that the buttons stand beside each other and not where.
    row_end: Option<f32>,
    /// The context's direction is right to left.
    rtl: bool,
    style: FieldStyle,
    fades: FieldFades,
    /// `input.interaction` `QLineEdit`: Escape is left to what is round
    /// the input (K270); else iced_aw's input takes it.
    qt_escape: bool,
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
    /// Where the step buttons stand: in the theme's column, else beside each
    /// other at the field's padding, each as wide as its sign's size, where
    /// it states that arrangement; `None` where iced_aw's own layout stays.
    fn column(&self, renderer: &Renderer) -> Option<StepColumn> {
        self.column.or_else(|| {
            let after = self.row_end?;
            let Pixels(width) = self.arrows.sign_size_in(renderer);
            Some(StepColumn::in_field(after, width, self.rtl).beside(true))
        })
    }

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
        match self.column(renderer) {
            Some(column) => in_column(column, node),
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
        // iced_aw's input takes Escape where it carries its text ("\u{1b}",
        // as winit gives it), and keeps the key from a dialog; Qt's spin box
        // ignores it, which then closes the dialog (kde-more.md K270).
        let escape = keyboard::Key::Named(keyboard::key::Named::Escape);
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event
            && self.qt_escape
            && *key == escape
        {
            return;
        }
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
        self.arrows
            .frame(&mut state.arrows, shown.buttons, *now, shell);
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
        let off = shown.field.contains(WidgetState::DISABLED);
        self.off.set(off);
        self.input
            .as_widget()
            .draw(child, renderer, theme, style, layout, cursor, viewport);
        if let Some(buttons) = Self::buttons(layout) {
            let states = shown.buttons;
            let bounds = layout.bounds();
            let cornered =
                (self.arrows).draw_boxes(renderer, buttons, states, off, bounds, *viewport);
            over_the_parts(renderer, cornered, *viewport, |renderer| {
                self.arrows.draw(
                    renderer,
                    buttons,
                    &state.arrows,
                    states,
                    off,
                    style.text_color,
                    *viewport,
                );
            });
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
/// further in `input.text(DISABLED).color`; the text colour handed down
/// where the theme states none. An arrow is at `input.step_arrow`'s opacity;
/// where its disabled colour is the one at rest, `input.disabled_opacity`
/// comes over that in a disabled input, and stands alone where the theme
/// states no opacity (gnome-rows.md GN-89.31).
/// The buttons have the fill and the line of `input.step_button` where the
/// theme states them, a disabled one faded as its arrow, else none of their
/// own. They stand in `input.step_column`
/// where the theme states one, a long number cut where it starts, else in
/// iced_aw's own places; from right to left that column stands at the
/// field's left. Where the theme states `input.step_buttons` `Row` they
/// stand beside each other in that place, where it states none at the
/// field's padding ([`crate::input_padding`]), a minus and a plus on them,
/// as [`crate::widgets::NumberField`]'s.
///
/// [`crate::widgets::NumberField`] is the platform's number field whole.
/// This is for an application that has iced_aw's: it steps by its own
/// rules whatever the theme states, so a held arrow steps once, every event
/// of the wheel is a step and neither it nor an arrow gives the focus, a
/// step does not select the number, Page Up and Page Down do nothing, a
/// text that is no number of the range on the way to one cannot be typed,
/// and its number may stand a pixel above Breeze's row (README, "Where a
/// text's baseline falls").
///
/// Where the theme states `input.interaction` `QLineEdit`, Escape is left
/// to what is round the input, as Qt's spin box leaves it (kde-more.md
/// K270): the text, the number and the focus stay, and a
/// [`crate::widgets::Dialog`] round it closes at the first press; else
/// iced_aw's input takes it.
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
/// [`crate::Unmapped`] where the theme states the field, a fade or a step
/// button's box in a form iced cannot draw; a value the arrows cannot be drawn in leaves iced_aw's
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
    let arrows = StepArrows::of(r)?;
    let column = StepColumn::of(r);
    let rtl = r.context.direction == Direction::Rtl;
    let row_end = if column.is_none() && is_row(r) {
        let padding = crate::input_padding(r)?;
        Some(if rtl { padding.left } else { padding.right })
    } else {
        None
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
    let off = Rc::new(Cell::new(false));
    let input = if arrows.has_glyphs() {
        input.style(|_, _| Style {
            button_background: None,
            icon_color: Color::TRANSPARENT,
        })
    } else {
        input.style(number_steps(arrows.paints, Rc::clone(&off)))
    };
    Ok(Element::new(NumberArrows {
        input: input.into(),
        arrows,
        off,
        column,
        row_end,
        rtl,
        style,
        fades,
        qt_escape: matches!(
            r.input.interaction,
            Some(native_theme::InputInteraction::QLineEdit)
        ),
    }))
}
