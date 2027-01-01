//! [`radio_group`]: radio buttons whose focus the arrow keys move.

use std::any::Any;

use iced_core::layout::{self, Layout};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Rectangle, Shell, Size, Theme, Vector, Widget, keyboard,
    mouse, overlay, renderer,
};
use native_theme::{Direction, ResolvedTheme};

use super::checkbox::RadioSpot;

/// `content`, whose [`Radio`](super::Radio) buttons are one group for the
/// arrow keys, where the theme states `button.interaction` `GtkButton`: Down
/// and Right move the focus from the focused button to the next one in the
/// order they stand in and choose it, Up and Left to the one before, Right
/// and Left the other way round from right to left (gnome-rows.md GN-89.26;
/// from right to left not measured). A disabled button is passed over. At
/// the group's end, with Ctrl, Alt, Shift or Super held, and while no button
/// of the group holds the focus, the key goes on. Under any other
/// interaction, and under none, `content` as it is.
///
/// ```rust,no_run
/// use native_theme_iced::native_theme::ResolvedTheme;
/// use native_theme_iced::widgets::{Radio, radio_group};
///
/// # #[derive(Clone, Copy, PartialEq)] enum Size { Small, Large }
/// # fn f(r: &ResolvedTheme, size: Size) -> native_theme_iced::Mapped<iced::Element<'static, Size>> {
/// let small = Radio::new(r, "Small", size == Size::Small)?.on_press_maybe(Some(Size::Small));
/// let large = Radio::new(r, "Large", size == Size::Large)?.on_press_maybe(Some(Size::Large));
/// Ok(radio_group(r, iced::widget::column![small, large]))
/// # }
/// ```
#[must_use]
pub fn radio_group<'a, Message, Renderer>(
    r: &ResolvedTheme,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(RadioGroup {
        content: content.into(),
        arrows: super::button::states_gtk_buttons(r),
        rtl: r.context.direction == Direction::Rtl,
    })
}

/// The wrapper [`radio_group`] makes: it takes the arrows, and hands all
/// else to its content.
struct RadioGroup<'a, Message, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    /// Whether the arrows move the focus.
    arrows: bool,
    rtl: bool,
}

/// Whether the key press `event` goes to the next radio button, or to the one
/// before; `None` where it is no arrow alone.
fn moves_on(event: &Event, rtl: bool) -> Option<bool> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(named),
        modifiers,
        ..
    }) = event
    else {
        return None;
    };
    if !modifiers.is_empty() {
        return None;
    }
    match named {
        keyboard::key::Named::ArrowDown => Some(true),
        keyboard::key::Named::ArrowUp => Some(false),
        keyboard::key::Named::ArrowRight => Some(!rtl),
        keyboard::key::Named::ArrowLeft => Some(rtl),
        _ => None,
    }
}

/// The operation that counts the group's enabled radio buttons and finds the
/// focused one.
#[derive(Default)]
struct Find {
    focused: Option<usize>,
    count: usize,
}

impl Operation for Find {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(spot) = state.downcast_mut::<RadioSpot>() {
            if spot.focused {
                self.focused = Some(self.count);
            }
            self.count = self.count.saturating_add(1);
        }
    }
}

/// The operation that gives the focus to the enabled radio button at `to`.
struct Go {
    to: usize,
    met: usize,
}

impl Operation for Go {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(spot) = state.downcast_mut::<RadioSpot>() {
            spot.goes_here = self.met == self.to;
            spot.focused = spot.goes_here;
            self.met = self.met.saturating_add(1);
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for RadioGroup<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn state(&self) -> tree::State {
        tree::State::None
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        self.content.as_widget_mut().layout(child, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = tree.children.first_mut() {
            self.content
                .as_widget_mut()
                .operate(child, layout, renderer, operation);
        }
    }

    /// An arrow moves the focus before the content is handed the key press,
    /// which the button it goes to takes and is chosen by.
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
        if self.arrows
            && !shell.is_event_captured()
            && let Some(next) = moves_on(event, self.rtl)
        {
            let content = self.content.as_widget_mut();
            let mut find = Find::default();
            crate::scale::operate_on(&mut *content, child, layout, renderer, &mut find);
            let to = find.focused.and_then(|at| {
                if next {
                    at.checked_add(1)
                } else {
                    at.checked_sub(1)
                }
            });
            if let Some(to) = to.filter(|to| *to < find.count) {
                let mut go = Go { to, met: 0 };
                crate::scale::operate_on(content, child, layout, renderer, &mut go);
            }
        }
        self.content.as_widget_mut().update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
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
        if let Some(child) = tree.children.first() {
            self.content
                .as_widget()
                .draw(child, renderer, theme, style, layout, cursor, viewport);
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
        tree.children
            .first()
            .map_or(mouse::Interaction::None, |child| {
                self.content
                    .as_widget()
                    .mouse_interaction(child, layout, cursor, viewport, renderer)
            })
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let child = tree.children.first_mut()?;
        self.content
            .as_widget_mut()
            .overlay(child, layout, renderer, viewport, translation)
    }
}
