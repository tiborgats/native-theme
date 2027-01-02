//! The window under the showcase's own dialogs (the command palette,
//! Preferences, About): one widget whether a dialog is there or not, so the
//! diff keeps the window's tree, and with it where each page is scrolled, as
//! a dialog comes and goes. A tree of another shape would lose both.
//!
//! The connector's `widgets::Dialog`, which keeps its base the same way and
//! which the dialog of roles is, does not fit these three: where the theme
//! states no other width it is as wide as its content, and its content ends
//! at the theme's padding, none where that is unstated, while these are as
//! wide as `dialog.panel.max_size` lets them be, padded as gpui's where the
//! theme states nothing (`dialog_padding`); it has a close button only where
//! the theme states `dialog.close_button`; and it hides an open menu of its
//! base without closing it, so the menu stands there again after the dialog,
//! which a key opens over an open menu here.

use iced::advanced::layout::{Limits, Node};
use iced::advanced::widget::operation::{Focusable, Scrollable, TextInput};
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Theme, Vector, keyboard, touch, window};

/// `content`, the window, under a dialog while `covered`: its open menus and
/// drop-downs close, and the control that holds the keyboard focus gives it
/// up, and has it back once the dialog is gone: the control of its id, else,
/// on the same `page`, the one in its place among as many. Meanwhile it takes
/// no key and no pointer, shows no overlay, and no operation finds a control
/// in it that takes the focus or a letter ([`Covered`]).
pub fn under_dialog<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    covered: bool,
    page: usize,
) -> Element<'a, Message> {
    Element::new(UnderDialog {
        content: content.into(),
        covered,
        page,
    })
}

struct UnderDialog<'a, Message> {
    content: Element<'a, Message>,
    covered: bool,
    page: usize,
}

/// What [`UnderDialog`] keeps from one view to the next.
#[derive(Default)]
struct State {
    /// Whether the focus was taken for the dialog that is there.
    taken: bool,
    /// Whether what was open was closed for it.
    closed: bool,
    /// The control the focus goes back to.
    owed: Option<Owed>,
}

/// A control that held the focus, and the page it stood on.
struct Owed {
    id: Option<Id>,
    /// Its place among the controls that take the focus, in Tab's order.
    at: usize,
    /// How many there were.
    of: usize,
    page: usize,
}

/// Takes the focus from the control that holds it, counting the controls.
#[derive(Default)]
struct Take {
    held: Option<(usize, Option<Id>)>,
    of: usize,
}

impl Operation for Take {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.held = Some((self.of, id.cloned()));
            state.unfocus();
        }
        self.of = self.of.saturating_add(1);
    }
}

/// Counts the controls that take the focus.
#[derive(Default)]
struct Count(usize);

impl Operation for Count {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, _state: &mut dyn Focusable) {
        self.0 = self.0.saturating_add(1);
    }
}

/// An operation on the content while it is covered: it reaches everything but
/// the focus of the controls and what they say of themselves beside it
/// (`Operation::custom`), by which the connector's hand their letters to the
/// window (`widgets::MnemonicLine`), as its own `Dialog` keeps them from its
/// base. A letter of the page would else take the focus from the dialog.
struct Covered<'o>(&'o mut dyn Operation);

impl Operation for Covered<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        self.0
            .traverse(&mut |operation| operate(&mut Covered(operation)));
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        self.0.container(id, bounds);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        self.0
            .scrollable(id, bounds, content_bounds, translation, state);
    }

    fn text_input(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn TextInput) {
        self.0.text_input(id, bounds, state);
    }

    fn text(&mut self, id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.0.text(id, bounds, text);
    }
}

/// Gives the focus to the control of the id, or to the one at the place, and
/// takes it from any other.
struct Give {
    id: Option<Id>,
    at: usize,
    seen: usize,
}

impl Operation for Give {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        let is_it = match &self.id {
            Some(owed) => id == Some(owed),
            None => self.seen == self.at,
        };
        if is_it {
            state.focus();
        } else if state.is_focused() {
            state.unfocus();
        }
        self.seen = self.seen.saturating_add(1);
    }
}

/// The widget's state and its content's tree; `None` for a tree of another
/// widget.
fn split(tree: &mut Tree) -> Option<(&mut State, &mut Tree)> {
    let tree::State::Some(any) = &mut tree.state else {
        return None;
    };
    Some((any.downcast_mut::<State>()?, tree.children.first_mut()?))
}

impl<Message> UnderDialog<'_, Message> {
    /// The focus taken where a dialog came, and given back where it went,
    /// before anything else reaches the content.
    fn settle(
        &mut self,
        state: &mut State,
        content: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
    ) {
        if state.taken == self.covered {
            return;
        }
        state.taken = self.covered;
        let widget = self.content.as_widget_mut();
        if self.covered {
            let mut take = Take::default();
            widget.operate(content, layout, renderer, &mut take);
            state.owed = take.held.map(|(at, id)| Owed {
                id,
                at,
                of: take.of,
                page: self.page,
            });
        } else if let Some(owed) = state.owed.take() {
            if owed.id.is_none() {
                let mut count = Count::default();
                widget.operate(content, layout, renderer, &mut count);
                if owed.page != self.page || owed.of != count.0 {
                    return;
                }
            }
            let mut give = Give {
                id: owed.id,
                at: owed.at,
                seen: 0,
            };
            widget.operate(content, layout, renderer, &mut give);
        }
    }

    /// Tells the content's open menus the window was resized, which closes
    /// those of `iced_aw` and the connector's on them, whatever the pointer
    /// is over.
    fn close_menus(
        &mut self,
        content: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let Some(open) =
            self.content
                .as_widget_mut()
                .overlay(content, layout, renderer, viewport, Vector::ZERO)
        else {
            return;
        };
        let mut open = overlay::Nested::new(open);
        let node = open.layout(renderer, viewport.size());
        open.update(
            &Event::Window(window::Event::Resized(viewport.size())),
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            renderer,
            clipboard,
            shell,
        );
    }
}

/// Whether the content learns of `event` under a dialog: the window's own,
/// and the end of what was down or being composed before the dialog came.
fn reaches_under(event: &Event) -> bool {
    matches!(
        event,
        Event::Window(_)
            | Event::InputMethod(iced::advanced::input_method::Event::Closed)
            | Event::Keyboard(keyboard::Event::ModifiersChanged(_))
            | Event::Mouse(mouse::Event::ButtonReleased(_))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
    )
}

impl<Message> Widget<Message, Theme, iced::Renderer> for UnderDialog<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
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

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &Limits) -> Node {
        match tree.children.first_mut() {
            Some(content) => self
                .content
                .as_widget_mut()
                .layout(content, renderer, limits),
            None => Node::new(Size::ZERO),
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let Some((state, content)) = split(tree) else {
            return;
        };
        self.settle(state, content, layout, renderer);
        let widget = self.content.as_widget_mut();
        if self.covered {
            widget.operate(content, layout, renderer, &mut Covered(operation));
        } else {
            widget.operate(content, layout, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let Some((state, content)) = split(tree) else {
            return;
        };
        let closes = self.covered && !state.closed;
        state.closed = self.covered;
        if closes {
            // On a shell of its own: what closes may capture the event, and
            // the window's own event is none of these.
            let mut messages = Vec::new();
            let mut own = Shell::new(&mut messages);
            // The menus first: an operation goes wrong in an open context
            // menu of `iced_aw` (0.14.1 `src/widget/context_menu.rs`,
            // `operate`).
            self.close_menus(content, layout, renderer, clipboard, &mut own, viewport);
            self.settle(state, content, layout, renderer);
            // A press beside everything closes a `PickList`'s list.
            self.content.as_widget_mut().update(
                content,
                &Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                layout,
                mouse::Cursor::Unavailable,
                renderer,
                clipboard,
                &mut own,
                viewport,
            );
            if own.is_layout_invalid() {
                shell.invalidate_layout();
            }
            if own.are_widgets_invalid() {
                shell.invalidate_widgets();
            }
            for message in messages {
                shell.publish(message);
            }
            shell.request_redraw();
        } else {
            self.settle(state, content, layout, renderer);
        }
        let cursor = if self.covered {
            if !reaches_under(event) {
                return;
            }
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        self.content.as_widget_mut().update(
            content, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let cursor = if self.covered {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        if let Some(content) = tree.children.first() {
            self.content
                .as_widget()
                .draw(content, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        match tree.children.first() {
            Some(content) if !self.covered => self
                .content
                .as_widget()
                .mouse_interaction(content, layout, cursor, viewport, renderer),
            _ => mouse::Interaction::None,
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        if self.covered {
            return None;
        }
        let content = tree.children.first_mut()?;
        self.content
            .as_widget_mut()
            .overlay(content, layout, renderer, viewport, translation)
    }
}
