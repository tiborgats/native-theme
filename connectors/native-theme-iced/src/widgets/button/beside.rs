//! A button's icon and the label after it, laid where KDE's Qt lays them
//! where the theme measures text as Qt does.

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::widget::{Operation, Tree};
use iced_core::{
    Alignment, Clipboard, Element, Event, Length, Padding, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, mouse, overlay,
};

use crate::widgets::text_line;

/// An icon and the label after it, `gap` apart and centred on each other,
/// laid as iced's row lays them. Drawn in the box the button centres its
/// content across ([`text_line::with_centring`]), the label starts where
/// KDE's Qt starts its pen and the icon lies where Qt lays it
/// ([`text_line::beside_icon`]): a push button's, or a tool button's where
/// `tool` (K325, K350). Elsewhere each is drawn where it is laid.
pub(super) struct BesideIcon<'a, Message, Renderer> {
    /// The icon, a leaf, and the label.
    children: [Element<'a, Message, Theme, Renderer>; 2],
    gap: f32,
    tool: bool,
}

impl<'a, Message, Renderer> BesideIcon<'a, Message, Renderer> {
    /// `icon` and `label` after it, `gap` apart, a tool button's where
    /// `tool`.
    pub(super) fn new(
        icon: Element<'a, Message, Theme, Renderer>,
        label: Element<'a, Message, Theme, Renderer>,
        gap: f32,
        tool: bool,
    ) -> Self {
        Self {
            children: [icon, label],
            gap,
            tool,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for BesideIcon<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::flex::resolve(
            layout::flex::Axis::Horizontal,
            renderer,
            limits,
            Length::Shrink,
            Length::Shrink,
            Padding::ZERO,
            self.gap,
            Alignment::Center,
            &mut self.children,
            &mut tree.children,
        )
    }

    /// The icon and the label in the boxes iced's row laid them in, as a
    /// `Row` reports them: where `draw` moves them to Qt's places, an
    /// operation still reads the laid boxes, not the drawn ones.
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for ((child, tree), layout) in (self.children.iter_mut())
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                (child.as_widget_mut()).operate(tree, layout, renderer, operation);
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
        for ((child, tree), layout) in (self.children.iter_mut())
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            child.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        (self.children.iter())
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((child, tree), layout)| {
                (child.as_widget()).mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        let [icon, label] = &self.children;
        let mut laid = layout.children();
        let (Some(icon_tree), Some(label_tree), Some(icon_laid), Some(label_laid)) = (
            tree.children.first(),
            tree.children.get(1),
            laid.next(),
            laid.next(),
        ) else {
            return;
        };
        let at = icon_laid.bounds();
        // The label first: where it starts says where the icon lies.
        let draw_label = |renderer: &mut Renderer| {
            (label.as_widget()).draw(
                label_tree, renderer, theme, style, label_laid, cursor, viewport,
            );
        };
        let icon_x = match text_line::centring_room() {
            Some(room) => text_line::beside_icon(room, at.width, self.gap, self.tool, || {
                draw_label(renderer);
            }),
            None => {
                draw_label(renderer);
                None
            }
        };
        match icon_x {
            Some(x) => {
                let node = layout::Node::new(at.size()).move_to(Point::new(x, at.y));
                (icon.as_widget()).draw(
                    icon_tree,
                    renderer,
                    theme,
                    style,
                    Layout::new(&node),
                    cursor,
                    viewport,
                );
            }
            None => (icon.as_widget()).draw(
                icon_tree, renderer, theme, style, icon_laid, cursor, viewport,
            ),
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
        overlay::from_children(
            &mut self.children,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
