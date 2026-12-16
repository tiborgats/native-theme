//! The box of a push button's label where the theme makes it even
//! (`button.even_label_box`).

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay,
};

use crate::widgets::baseline::NOISE;

/// `length` rounded up to an even number of logical pixels: Qt lays a push
/// button's text round the middle of an empty box and takes the whole
/// pixels that hold it, the half of it rounded up on either side
/// (kde-more.md K180). [`NOISE`] keeps a rounding error of `f32` from adding
/// two pixels.
fn even(length: f32) -> f32 {
    let half = (length / 2.0 - NOISE).ceil();
    half + half
}

/// A label in the middle of a box an even number of logical pixels wide and
/// high, no larger than its room. Its tree is the label's own.
pub(super) struct EvenBox<'a, Message, Renderer>(pub(super) Element<'a, Message, Theme, Renderer>);

impl<Message, Renderer> Widget<Message, Theme, Renderer> for EvenBox<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        self.0.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.0.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.0.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.0.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.0.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.0.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let label = self.0.as_widget_mut().layout(tree, renderer, limits);
        let Size { width, height } = label.size();
        let room = limits.max();
        // A label wider or higher than its room keeps its own size.
        let size = Size::new(
            even(width).min(room.width).max(width),
            even(height).min(room.height).max(height),
        );
        let middle = Vector::new((size.width - width) / 2.0, (size.height - height) / 2.0);
        layout::Node::with_children(size, vec![label.translate(middle)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(label) = layout.children().next() {
            (self.0.as_widget_mut()).operate(tree, label, renderer, operation);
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
        if let Some(label) = layout.children().next() {
            self.0.as_widget_mut().update(
                tree, event, label, cursor, renderer, clipboard, shell, viewport,
            );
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
        if let Some(label) = layout.children().next() {
            self.0
                .as_widget()
                .draw(tree, renderer, theme, style, label, cursor, viewport);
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
        (layout.children().next()).map_or(mouse::Interaction::None, |label| {
            self.0
                .as_widget()
                .mouse_interaction(tree, label, cursor, viewport, renderer)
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
        let label = layout.children().next()?;
        (self.0.as_widget_mut()).overlay(tree, label, renderer, viewport, translation)
    }
}
