//! The label of a text-only tool button where the theme states the room
//! beside it (`toolbar.button_label_spaces`).

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay,
};

use crate::widgets::drop_down::bounding::{Advance, NaturalWidths, label_paragraph};

/// A label in the middle of a box as wide as its text and `spaces`
/// advances of its font's space, as Qt's `QToolButton::sizeHint` sizes a
/// tool button's text (kde-more.md K258): where `qt` (the theme measures as
/// `QFontMetrics` does) the text's natural width (K257) where it is read
/// so, else its own width, rounded up to a whole pixel where
/// `whole_pixels`; the space's advance in the face the text is asked in,
/// whatever the text, as Qt gives it where `qt` and the face is read so,
/// else the face's own, rounded to a whole pixel, halves up, where
/// `whole_pixels` ([`crate::widgets::drop_down::bounding::space_advance`]).
/// The box is no wider than its limits leave, the text no wider than the
/// box. A label that is no [`crate::widgets::TextLine`] or iced `text`, or
/// shows no glyph, keeps its own box.
pub(super) struct Spaced<'a, Message, Renderer> {
    pub(super) label: Element<'a, Message, Theme, Renderer>,
    pub(super) spaces: f32,
    pub(super) whole_pixels: bool,
    pub(super) qt: bool,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Spaced<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<NaturalWidths>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(NaturalWidths::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.label)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.label));
    }

    fn size(&self) -> Size<Length> {
        self.label.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.label.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Tree {
            state, children, ..
        } = tree;
        let Some(child) = children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        let label = self.label.as_widget_mut().layout(child, renderer, limits);
        let kept = match state {
            tree::State::Some(state) => state.downcast_mut::<NaturalWidths>(),
            tree::State::None => None,
        };
        let scale = crate::scale::current();
        let measured = label_paragraph(child)
            .zip(kept)
            .and_then(|(paragraph, kept)| {
                let space = kept.space(0, paragraph, scale, self.qt)?;
                let natural = if self.qt {
                    kept.width(0, paragraph, scale)
                } else {
                    None
                };
                Some((space, natural))
            });
        let Some((space, natural)) = measured else {
            return layout::Node::with_children(label.size(), vec![label]);
        };
        let space = match space {
            Advance::Own(space) if self.whole_pixels => (space + 0.5).floor(),
            Advance::Qt(space) | Advance::Own(space) => space,
        };
        let Size { width, height } = label.size();
        let text = match natural {
            Some(natural) => natural,
            None if self.whole_pixels => width.ceil(),
            None => width,
        };
        let lengths = self.label.as_widget().size();
        let size = limits.resolve(
            lengths.width,
            lengths.height,
            Size::new(text + self.spaces * space, height),
        );
        let text = text.min(size.width);
        let label = layout::Node::with_children(Size::new(text, height), label.children().to_vec());
        let middle = Vector::new((size.width - text) / 2.0, 0.0);
        layout::Node::with_children(size, vec![label.translate(middle)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let (Some(child), Some(label)) = (tree.children.first_mut(), layout.children().next()) {
            (self.label.as_widget_mut()).operate(child, label, renderer, operation);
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
        if let (Some(child), Some(label)) = (tree.children.first_mut(), layout.children().next()) {
            self.label.as_widget_mut().update(
                child, event, label, cursor, renderer, clipboard, shell, viewport,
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
        if let (Some(child), Some(label)) = (tree.children.first(), layout.children().next()) {
            self.label
                .as_widget()
                .draw(child, renderer, theme, style, label, cursor, viewport);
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
        match (tree.children.first(), layout.children().next()) {
            (Some(child), Some(label)) => self
                .label
                .as_widget()
                .mouse_interaction(child, label, cursor, viewport, renderer),
            _ => mouse::Interaction::None,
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
        let child = tree.children.first_mut()?;
        let label = layout.children().next()?;
        (self.label.as_widget_mut()).overlay(child, label, renderer, viewport, translation)
    }
}
