//! What a dialog puts round its content: [`Measured`], which tells the
//! width the content would take, and [`Within`], which tells a press on an
//! open list from one on the dialog.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay, renderer, touch, window,
};

/// Its content, which it lays out once more for the width it takes where
/// nothing bounds it and it fills nothing: iced's `Scrollable` hands its
/// content the whole width.
pub(super) struct Measured<'a, Message, Renderer> {
    pub(super) content: Element<'a, Message, Theme, Renderer>,
    pub(super) width: Rc<Cell<f32>>,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Measured<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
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
        let natural =
            layout::Limits::with_compression(Size::ZERO, Size::INFINITE, Size::new(true, true));
        let content = self.content.as_widget_mut();
        let width = content.layout(tree, renderer, &natural).size().width;
        self.width.set(width);
        content.layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        (self.content.as_widget_mut()).operate(tree, layout, renderer, operation);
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
        self.content.as_widget_mut().update(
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
        self.content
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
        self.content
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
        (self.content.as_widget_mut()).overlay(tree, layout, renderer, viewport, translation)
    }
}

/// Whether `cursor` is on a panel of the overlays laid out at `layout`: an
/// overlay may be as large as the `window`, with its panel in it, as a
/// tooltip's and a group's is.
fn is_on_one(layout: Layout<'_>, window: Size, cursor: mouse::Cursor) -> bool {
    let bounds = layout.bounds();
    if bounds.size() == window && layout.children().next().is_some() {
        (layout.children()).any(|panel| is_on_one(panel, window, cursor))
    } else {
        cursor.is_over(bounds)
    }
}

/// The open lists, menus and the like of a dialog's content, a group of
/// them: sets `taken` at a press that is theirs, one on them or one that
/// made them do something, as a list closes at a press outside it, and that
/// they leave to go on to the dialog.
pub(super) struct Within<'a, Message, Renderer> {
    group: overlay::Element<'a, Message, Theme, Renderer>,
    taken: Rc<Cell<bool>>,
}

impl<'a, Message, Renderer> Within<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    /// `group` as an overlay that sets `taken`.
    pub(super) fn over(
        group: overlay::Element<'a, Message, Theme, Renderer>,
        taken: Rc<Cell<bool>>,
    ) -> overlay::Element<'a, Message, Theme, Renderer> {
        overlay::Element::new(Box::new(Self { group, taken }))
    }
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer> for Within<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        self.group.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        (self.group.as_overlay()).draw(renderer, theme, style, layout, cursor);
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        (self.group.as_overlay_mut()).operate(layout, renderer, operation);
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
        let group = self.group.as_overlay_mut();
        if !matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) {
            group.update(event, layout, cursor, renderer, clipboard, shell);
            return;
        }
        let mut messages = Vec::new();
        let mut own = Shell::new(&mut messages);
        group.update(event, layout, cursor, renderer, clipboard, &mut own);
        let did = own.is_layout_invalid()
            || own.redraw_request() != window::RedrawRequest::Wait
            || !own.is_empty();
        if own.is_event_captured() {
            // The dialog never hears of this press.
            self.taken.set(false);
        } else if did || is_on_one(layout, layout.bounds().size(), cursor) {
            self.taken.set(true);
        }
        shell.merge(own, |message| message);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        (self.group.as_overlay()).mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        layout: Layout<'b>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let taken = Rc::clone(&self.taken);
        (self.group.as_overlay_mut())
            .overlay(layout, renderer)
            .map(|group| Within::over(group, taken))
    }

    fn index(&self) -> f32 {
        self.group.as_overlay().index()
    }
}
