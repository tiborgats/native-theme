//! [`Placed`], what [`super::dialog_middle`] and [`super::dialog_header`]
//! return: parts at Kirigami's places for a dialog's panel and its title.

use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree};
use iced_core::{
    Clipboard, Element, Event, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay, renderer,
};

use crate::widgets::dialog::{kirigami_middle, title_down as down};

/// Where [`Placed`] puts its parts.
#[derive(Clone, Copy, Debug)]
pub(super) enum Rule {
    /// One part in the middle of all the room: as Kirigami's dialog panel
    /// stands in its window where `kirigami`, the half rounded up to a
    /// whole pixel; else at the exact half, as iced centres.
    Middle {
        /// Whether the theme states Kirigami's overlay placement.
        kirigami: bool,
    },
    /// A title at the leading end and a close button at the trailing one,
    /// `gap` apart at least, each centred down the higher of the two: where
    /// `half_up`, that height rounded up to a whole pixel and each part in
    /// whole pixels, the title with the odd pixel above it, the button with
    /// it below; else at the exact half, as iced centres.
    Header {
        /// Whether the leading end is the right one.
        rtl: bool,
        /// The least room between the title and the button.
        gap: f32,
        /// Whether the theme states Kirigami's title placement
        /// (`dialog.title_placement`, `RoundedHalfUp`).
        half_up: bool,
    },
}

/// Its parts at the places its [`Rule`] gives them. It takes no event of its
/// own: each goes to the parts.
pub(super) struct Placed<'a, Message, Renderer> {
    pub(super) parts: Vec<Element<'a, Message, Theme, Renderer>>,
    pub(super) rule: Rule,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Placed<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        match self.rule {
            Rule::Middle { .. } => Size::new(Length::Fill, Length::Fill),
            Rule::Header { .. } => Size::new(Length::Fill, Length::Shrink),
        }
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let own = self.size();
        let loose = limits.loose();
        let mut parts = self.parts.iter_mut().zip(&mut tree.children);
        match self.rule {
            Rule::Middle { kirigami } => {
                let Some((part, part_tree)) = parts.next() else {
                    return layout::Node::new(limits.resolve(own.width, own.height, Size::ZERO));
                };
                let part = part.as_widget_mut().layout(part_tree, renderer, &loose);
                let inside = part.size();
                let size = limits.resolve(own.width, own.height, inside);
                let middle = |room: f32| {
                    if kirigami {
                        kirigami_middle(room)
                    } else {
                        (room / 2.0).max(0.0)
                    }
                };
                let at = Point::new(
                    middle(size.width - inside.width),
                    middle(size.height - inside.height),
                );
                layout::Node::with_children(size, vec![part.move_to(at)])
            }
            Rule::Header { rtl, gap, half_up } => {
                let (Some((title, title_tree)), Some((close, close_tree))) =
                    (parts.next(), parts.next())
                else {
                    return layout::Node::new(limits.resolve(own.width, own.height, Size::ZERO));
                };
                let close = close.as_widget_mut().layout(close_tree, renderer, &loose);
                let beside = close.size().width + gap;
                let room = loose.max_width((loose.max().width - beside).max(0.0));
                let title = title.as_widget_mut().layout(title_tree, renderer, &room);
                let (t, c) = (title.size(), close.size());
                let higher = t.height.max(c.height);
                let height = if half_up { higher.ceil() } else { higher };
                let size =
                    limits.resolve(own.width, own.height, Size::new(t.width + beside, height));
                let (title_x, close_x) = if rtl {
                    (size.width - t.width, 0.0)
                } else {
                    (0.0, size.width - c.width)
                };
                layout::Node::with_children(
                    size,
                    vec![
                        title.move_to(Point::new(title_x, down(height - t.height, true, half_up))),
                        close.move_to(Point::new(close_x, down(height - c.height, false, half_up))),
                    ],
                )
            }
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for ((part, tree), layout) in
                (self.parts.iter_mut().zip(&mut tree.children)).zip(layout.children())
            {
                (part.as_widget_mut()).operate(tree, layout, renderer, operation);
            }
        });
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
        for ((part, tree), layout) in
            (self.parts.iter_mut().zip(&mut tree.children)).zip(layout.children())
        {
            part.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        for ((part, tree), layout) in (self.parts.iter().zip(&tree.children)).zip(layout.children())
        {
            part.as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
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
        (self.parts.iter().zip(&tree.children))
            .zip(layout.children())
            .map(|((part, tree), layout)| {
                part.as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        overlay::from_children(
            &mut self.parts,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
