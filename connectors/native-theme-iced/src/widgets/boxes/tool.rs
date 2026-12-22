//! What [`super::tool_bar`] lays its items with: [`ToolItem`], an item at
//! its own height in the row's, Qt's way, and [`Exact`], which gives a
//! row whose height fills it the height of its highest item.

use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay, renderer,
};

use crate::widgets::baseline::NOISE;

/// How far down a row `room` high an item `height` high stands: half the
/// room left, in whole logical pixels, the odd one below it, as Qt's
/// `QWidgetItem::setGeometry` places a tool button in its tool bar's row
/// (an integer division; kde-more.md K266). [`NOISE`] keeps a rounding
/// error of `f32` from taking a pixel off.
pub(super) fn down(room: f32, height: f32) -> f32 {
    ((room - height) / 2.0 + NOISE).floor().max(0.0)
}

/// An item of a tool bar's row: as high as the row, where the row's height
/// fills it, its child at the child's own height [`down`] in it. It takes
/// no event of its own: each goes to the child, so the room above and below
/// the child presses nothing. Its tree is the child's own.
pub(super) struct ToolItem<'a, Message, Renderer>(pub(super) Element<'a, Message, Theme, Renderer>);

impl<Message, Renderer> Widget<Message, Theme, Renderer> for ToolItem<'_, Message, Renderer>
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
        Size::new(self.0.as_widget().size().width, Length::Fill)
    }

    fn size_hint(&self) -> Size<Length> {
        Size::new(self.0.as_widget().size_hint().width, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // The child at its own height, whatever room the row has yet.
        let own = layout::Limits::with_compression(
            Size::ZERO,
            Size::new(limits.max().width, f32::INFINITY),
            Size::new(limits.compression().width, true),
        );
        let child = self.0.as_widget_mut().layout(tree, renderer, &own);
        let size = child.size();
        let room = limits.resolve(Length::Shrink, Length::Fill, size).height;
        let room = room.max(size.height);
        let at = Vector::new(0.0, down(room, size.height));
        layout::Node::with_children(Size::new(size.width, room), vec![child.translate(at)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = layout.children().next() {
            (self.0.as_widget_mut()).operate(tree, child, renderer, operation);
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
        if let Some(child) = layout.children().next() {
            self.0.as_widget_mut().update(
                tree, event, child, cursor, renderer, clipboard, shell, viewport,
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
        if let Some(child) = layout.children().next() {
            self.0
                .as_widget()
                .draw(tree, renderer, theme, style, child, cursor, viewport);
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
        (layout.children().next()).map_or(mouse::Interaction::None, |child| {
            self.0
                .as_widget()
                .mouse_interaction(tree, child, cursor, viewport, renderer)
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
        let child = layout.children().next()?;
        (self.0.as_widget_mut()).overlay(tree, child, renderer, viewport, translation)
    }
}

/// Its content, laid out as it is, then, where the content's height fills
/// its room, once more at exactly the height it took: a row that fills its
/// room lays the items that fill theirs at the row's whole height, where a
/// row in a room that shrinks to its content lays them one after another,
/// each as high as the items before it. It is as high as its content
/// takes, never filling its own room: a container round it takes the
/// height of what it holds. Its tree, events and drawing are the content's.
pub(super) struct Exact<'a, Message, Renderer>(pub(super) Element<'a, Message, Theme, Renderer>);

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Exact<'_, Message, Renderer>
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
        Size::new(self.0.as_widget().size().width, Length::Shrink)
    }

    fn size_hint(&self) -> Size<Length> {
        Size::new(self.0.as_widget().size_hint().width, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = limits.height(Length::Shrink);
        let content = self.0.as_widget_mut();
        let first = content.layout(tree, renderer, &limits);
        if content.size().height.fill_factor() == 0 {
            return first;
        }
        let height = first.size().height;
        let exact = layout::Limits::with_compression(
            Size::new(limits.min().width, height),
            Size::new(limits.max().width, height),
            Size::new(limits.compression().width, false),
        );
        content.layout(tree, renderer, &exact)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        (self.0.as_widget_mut()).operate(tree, layout, renderer, operation);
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
        self.0.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        self.0
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.0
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
        (self.0.as_widget_mut()).overlay(tree, layout, renderer, viewport, translation)
    }
}
