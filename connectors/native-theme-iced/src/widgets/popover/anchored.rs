//! [`AnchoredPopover`]: a popover that stands beside its trigger, on the side
//! with the room for it.

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::widget::{Operation, Tree};
use iced_core::{
    Clipboard, Element, Event, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    keyboard, mouse, overlay, svg, touch,
};
use iced_widget::tooltip::Position;
use native_theme::ResolvedTheme;

use super::Popover;
use super::arrow::Arrow;
use crate::Mapped;
use crate::widgets::appear::overlay_index;
use crate::widgets::drop_down::moved;
use crate::widgets::tooltip::{place, whole};

#[cfg(test)]
mod tests;

/// A widget, the trigger, with a [`Popover`] over the window beside it while
/// it is [`Self::open`], drawn and faded as that one is.
///
/// The popover stands on the side of the trigger it is told, its middle at
/// the trigger's and moved as far as it takes to stay in the window. Where
/// the window has no room there for its panel and the theme's arrow
/// (`popover.arrow`), it stands on the other side; where that has none
/// either, on one of the two sides across, right before left and below
/// before above. The side depends on the trigger, the panel's size and the
/// window alone, so it is the same in every frame while they are. The arrow
/// points at the trigger's middle, as near to it as the panel's round
/// corners let it.
///
/// Where no side has the room, the popover stands at the one of the first two
/// with more of it, moved into the window and so over the trigger as far as
/// it must, and has no arrow.
///
/// A press outside the popover and its trigger, and Escape where nothing in
/// the popover takes it, send [`Self::on_dismiss`]'s message. Such a press
/// reaches what lies under it too; a press on the trigger is the trigger's
/// alone, whose message opens and closes the popover. The popover changes
/// nothing by itself: the application closes it by [`Self::open`]. Keep it in
/// the view while it is closed: iced draws nothing the view no longer holds,
/// so it would have no way out.
///
/// Requires the `widgets` feature (on by default).
pub struct AnchoredPopover<'a, Message, Renderer> {
    trigger: Element<'a, Message, Theme, Renderer>,
    popover: Popover<'a, Message, Renderer>,
    position: Position,
    on_dismiss: Option<Message>,
}

impl<'a, Message, Renderer> AnchoredPopover<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + 'a,
{
    /// `trigger` with `content` in the popover of `r` on its side `position`,
    /// open. [`Position::FollowCursor`], which names no side, is
    /// [`Position::Bottom`].
    ///
    /// # Errors
    ///
    /// As [`Popover::new`].
    pub fn new(
        r: &ResolvedTheme,
        trigger: impl Into<Element<'a, Message, Theme, Renderer>>,
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        position: Position,
    ) -> Mapped<Self> {
        Ok(Self {
            trigger: trigger.into(),
            popover: Popover::new(r, content)?,
            position: match position {
                Position::FollowCursor => Position::Bottom,
                side => side,
            },
            on_dismiss: None,
        })
    }

    /// Whether the popover is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.popover = self.popover.open(open);
        self
    }

    /// The message a press outside the popover and its trigger sends, and
    /// Escape; without it they send none.
    #[must_use]
    pub fn on_dismiss(mut self, message: Message) -> Self {
        self.on_dismiss = Some(message);
        self
    }

    /// The popover as the widget it is.
    fn panel(&self) -> &(dyn Widget<Message, Theme, Renderer> + 'a) {
        &self.popover
    }
}

/// The side of `trigger` in `window` a panel stands on, asked for the side
/// `asked`, and whether it has the room there, its `arrow`'s with it.
fn side_of(
    trigger: Rectangle,
    panel: Size,
    arrow: Option<Arrow>,
    window: Size,
    asked: Position,
) -> (Position, bool) {
    use Position::{Bottom, FollowCursor, Left, Right, Top};
    let room = |side| match side {
        Top => trigger.y,
        Left => trigger.x,
        Right => window.width - trigger.x - trigger.width,
        Bottom | FollowCursor => window.height - trigger.y - trigger.height,
    };
    let needs = |side| {
        let size = with_arrow(panel, arrow, side);
        match side {
            Left | Right => size.width,
            Top | Bottom | FollowCursor => size.height,
        }
    };
    let [first, second, third, fourth] = match asked {
        Top => [Top, Bottom, Right, Left],
        Bottom | FollowCursor => [Bottom, Top, Right, Left],
        Left => [Left, Right, Bottom, Top],
        Right => [Right, Left, Bottom, Top],
    };
    let fitting = [first, second, third, fourth]
        .into_iter()
        .find(|side| needs(*side) <= room(*side));
    match fitting {
        Some(side) => (side, true),
        None if room(second) > room(first) => (second, false),
        None => (first, false),
    }
}

/// The size of a `panel` on the side `side` of its anchor with its `arrow`.
fn with_arrow(panel: Size, arrow: Option<Arrow>, side: Position) -> Size {
    match arrow {
        Some(arrow) => {
            let room = arrow.room(side);
            Size::new(panel.width + room.width, panel.height + room.height)
        }
        None => panel,
    }
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer>
    for AnchoredPopover<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: svg::Renderer + 'a,
{
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.trigger.as_widget()), Tree::new(self.panel())]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.trigger.as_widget(), self.panel()]);
    }

    fn size(&self) -> Size<Length> {
        self.trigger.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.trigger.as_widget().size_hint()
    }

    /// The trigger's. A popover that is gone forgets its content's state and
    /// its own, so that it comes in anew.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let [trigger, popover] = tree.children.as_mut_slice() else {
            return layout::Node::new(Size::ZERO);
        };
        if !self.popover.is_shown(popover) {
            *popover = Tree::new(self.panel());
        }
        self.trigger
            .as_widget_mut()
            .layout(trigger, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(trigger) = tree.children.first_mut() {
            self.trigger
                .as_widget_mut()
                .operate(trigger, layout, renderer, operation);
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
        if let Some(trigger) = tree.children.first_mut() {
            self.trigger.as_widget_mut().update(
                trigger, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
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
            Some(trigger) => self
                .trigger
                .as_widget()
                .mouse_interaction(trigger, layout, cursor, viewport, renderer),
            None => mouse::Interaction::default(),
        }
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
        if let Some(trigger) = tree.children.first() {
            self.trigger
                .as_widget()
                .draw(trigger, renderer, theme, style, layout, cursor, viewport);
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
        let [trigger, popover] = tree.children.as_mut_slice() else {
            return None;
        };
        let own =
            self.trigger
                .as_widget_mut()
                .overlay(trigger, layout, renderer, viewport, translation);
        if !self.popover.is_shown(popover) {
            return own;
        }
        let standing = overlay::Element::new(Box::new(Standing {
            popover: &mut self.popover,
            tree: popover,
            trigger: moved(layout.bounds(), translation),
            position: self.position,
            on_dismiss: self.on_dismiss.as_ref(),
        }));
        Some(match own {
            Some(own) => overlay::Group::with_children(vec![standing, own]).overlay(),
            None => standing,
        })
    }
}

/// The popover over the window: its layout the window's, so that nothing cuts
/// the panel's shadow, with the popover's in it.
struct Standing<'a, 'b, Message, Renderer> {
    popover: &'b mut Popover<'a, Message, Renderer>,
    tree: &'b mut Tree,
    /// The trigger's bounds in the window.
    trigger: Rectangle,
    position: Position,
    on_dismiss: Option<&'b Message>,
}

impl<'a, Message, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for Standing<'a, '_, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: svg::Renderer + 'a,
{
    /// The panel's size is taken without its arrow, whatever side it stood on
    /// in the frame before: with the arrow's room in it the side chosen would
    /// depend on that one, and could change in every frame.
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        self.popover.beside = None;
        let panel = whole(&mut *self.popover, self.tree, renderer, bounds);
        let arrow = self.popover.arrow;
        let (side, has_room) = side_of(self.trigger, panel.size(), arrow, bounds, self.position);
        let arrow = arrow.filter(|_| has_room);
        let size = with_arrow(panel.size(), arrow, side);
        let at = place(
            self.trigger,
            self.trigger.position(),
            size,
            side,
            0.0,
            Some(bounds),
        );
        let popover = if arrow.is_some() {
            let Point { x, y } = self.trigger.center();
            let along = match side {
                Position::Left | Position::Right => y - at.y,
                Position::Top | Position::Bottom | Position::FollowCursor => x - at.x,
            };
            self.popover.beside = Some((side, Some(along)));
            let limits = layout::Limits::new(size, size);
            self.popover.layout(self.tree, renderer, &limits)
        } else {
            panel
        };
        layout::Node::with_children(bounds, vec![popover.move_to(at)])
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(popover) = layout.children().next() {
            self.popover
                .operate(self.tree, popover, renderer, operation);
        }
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(popover) = layout.children().next() else {
            return;
        };
        self.popover.update(
            self.tree,
            event,
            popover,
            cursor,
            renderer,
            clipboard,
            shell,
            &layout.bounds(),
        );
        if !self.popover.open || shell.is_event_captured() {
            return;
        }
        let Some(message) = self.on_dismiss else {
            return;
        };
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let is_outside = cursor
                    .position()
                    .is_some_and(|at| !popover.bounds().contains(at) && !self.trigger.contains(at));
                if is_outside {
                    shell.publish(message.clone());
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                repeat,
                ..
            }) => {
                if !repeat {
                    shell.publish(message.clone());
                }
                shell.capture_event();
            }
            _ => {}
        }
    }

    /// The content's; over the rest of an open popover the plain pointer, so
    /// that nothing under it takes the pointer.
    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let Some(popover) = layout.children().next() else {
            return mouse::Interaction::default();
        };
        let window = layout.bounds();
        let own = self
            .popover
            .mouse_interaction(self.tree, popover, cursor, &window, renderer);
        if own == mouse::Interaction::None && self.popover.open && cursor.is_over(popover.bounds())
        {
            mouse::Interaction::Idle
        } else {
            own
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let window = layout.bounds();
        if let Some(popover) = layout.children().next() {
            renderer.with_layer(window, |renderer| {
                self.popover
                    .draw(self.tree, renderer, theme, style, popover, cursor, &window);
            });
        }
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'c, Message, Theme, Renderer>> {
        let window = layout.bounds();
        let popover = layout.children().next()?;
        self.popover
            .overlay(self.tree, popover, renderer, &window, Vector::ZERO)
    }

    fn index(&self) -> f32 {
        overlay_index(self.popover.open)
    }
}

impl<'a, Message, Renderer> From<AnchoredPopover<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: svg::Renderer + 'a,
{
    fn from(popover: AnchoredPopover<'a, Message, Renderer>) -> Self {
        Element::new(popover)
    }
}
