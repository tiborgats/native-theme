//! [`Footer`], the buttons under a dialog's content.

use iced_core::layout::{self, Layout, flex};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Alignment, Clipboard, Element, Event, Length, Padding, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, mouse, overlay, renderer, touch,
};

use crate::widgets::text_field::state_mut;

/// The footer's own focus, which a Kirigami dialog opened again gives it
/// where its footer is one Close button (kde-more.md K939): a Tab stop
/// while it holds the focus alone, Tab going on from it to its first
/// button, as from the dialog itself; it draws no ring and takes no key,
/// and a press anywhere takes it away, as one does iced's `text_input`'s.
/// It hands an operation itself (`Operation::custom`) before its focus, so
/// that the dialog can give it the focus ([`super::focus::focus_footer`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct FooterFocus {
    pub(super) focused: bool,
}

impl Focusable for FooterFocus {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

/// Buttons in a row, as iced's `Row` lays them, and where they do not fit
/// in one, in as many as they need, each row at the right end: the dialog
/// mirrors them from right to left. iced's own `Row::wrap` gives a widget
/// that fills (a space that parts the buttons) a row of its own also where
/// all fit.
pub(super) struct Footer<'a, Message, Renderer> {
    buttons: Vec<Element<'a, Message, Theme, Renderer>>,
    /// The room between two buttons and between two rows.
    gap: f32,
    narrow: Narrow,
}

/// How the buttons stand where they do not fit in one row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Narrow {
    /// In as many rows as they need.
    Rows,
    /// Each in a row of its own (`dialog.button_row_stacks` `true`).
    Stacked,
    /// In the one row, each at most an equal share of it in whole pixels
    /// (`dialog.button_row_shares` `EqualUpToNatural`, kde-more.md K1070),
    /// where all fit too: at the dialog's own width, measured with each as
    /// wide as it is, a wider one is cut beside a narrower. What a narrower
    /// one leaves goes to no other, and none has a least width.
    Shares,
}

impl<'a, Message, Renderer> Footer<'a, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    pub(super) fn new(
        buttons: impl Iterator<Item = Element<'a, Message, Theme, Renderer>>,
        gap: f32,
        narrow: Narrow,
    ) -> Self {
        Self {
            buttons: buttons
                .filter(|button| !button.as_widget().size_hint().is_void())
                .collect(),
            gap,
            narrow,
        }
    }

    /// The buttons in rows no wider than the room of `limits`, as
    /// [`Narrow`] says.
    fn rows(
        &mut self,
        trees: &mut [Tree],
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Size {
            width: room,
            height,
        } = limits.max();
        let widest = if self.narrow == Narrow::Shares {
            let count = self.buttons.len() as f32;
            let gaps = self.gap * (count - 1.0);
            ((room - gaps) / count).floor().max(0.0)
        } else {
            room
        };
        let most = Size::new(widest, height);
        let within = |least: f32, most: Size| {
            let least = Size::new(least, 0.0);
            layout::Limits::with_compression(least, most, Size::new(true, true))
        };
        let mut rows: Vec<(Vec<layout::Node>, Size)> = vec![(Vec::new(), Size::ZERO)];
        for (button, tree) in self.buttons.iter_mut().zip(trees) {
            // A button cut to its share fills it, though its label with the
            // "…" is narrower.
            let least = if self.narrow == Narrow::Shares {
                let whole = Size::new(f32::INFINITY, height);
                let whole = (button.as_widget_mut()).layout(tree, renderer, &within(0.0, whole));
                whole.size().width.min(widest)
            } else {
                0.0
            };
            let node = (button.as_widget_mut()).layout(tree, renderer, &within(least, most));
            let size = node.size();
            // What only parts the buttons takes no room here.
            let is_first = |row: Size| row.width <= 0.0 || size.width <= 0.0;
            let is_over = |row: Size| match self.narrow {
                Narrow::Rows => row.width + self.gap + size.width > room,
                Narrow::Stacked => true,
                Narrow::Shares => false,
            };
            if (rows.last()).is_some_and(|(_, row)| !is_first(*row) && is_over(*row)) {
                rows.push((Vec::new(), Size::ZERO));
            }
            let Some((nodes, row)) = rows.last_mut() else {
                continue;
            };
            let before = if is_first(*row) { 0.0 } else { self.gap };
            nodes.push(node.move_to(Point::new(row.width + before, 0.0)));
            row.width += before + size.width;
            row.height = row.height.max(size.height);
        }
        let width = (rows.iter()).fold(0.0, |width: f32, (_, row)| width.max(row.width));
        let mut placed = Vec::with_capacity(self.buttons.len());
        let mut top = 0.0;
        for (i, (nodes, row)) in rows.into_iter().enumerate() {
            if i > 0 {
                top += self.gap;
            }
            for node in nodes {
                let low = (row.height - node.size().height) / 2.0;
                placed.push(node.translate(Vector::new(width - row.width, top + low)));
            }
            top += row.height;
        }
        layout::Node::with_children(Size::new(width, top), placed)
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Footer<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<FooterFocus>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(FooterFocus::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.buttons.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.buttons);
    }

    fn size(&self) -> Size<Length> {
        let shrink = Size::new(Length::Shrink, Length::Shrink);
        self.buttons.iter().fold(shrink, |size, button| {
            let own = button.as_widget().size_hint();
            Size::new(
                size.width.enclose(own.width),
                size.height.enclose(own.height),
            )
        })
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // Without bounds while the dialog measures its own width.
        if self.narrow == Narrow::Shares && limits.max().width.is_finite() {
            return self.rows(&mut tree.children, renderer, limits);
        }
        let size = self.size();
        let mut row = |limits: &layout::Limits| {
            flex::resolve(
                flex::Axis::Horizontal,
                renderer,
                limits,
                size.width,
                size.height,
                Padding::ZERO,
                self.gap,
                Alignment::Center,
                &mut self.buttons,
                &mut tree.children,
            )
        };
        let room = limits.max();
        let natural = layout::Limits::with_compression(
            Size::ZERO,
            Size::new(f32::INFINITY, room.height),
            Size::new(true, true),
        );
        // The dialog's width less its paddings may fall short of the row's
        // own it was made from by the rounding of the numbers.
        const ROUNDING: f32 = 0.01;
        if row(&natural).size().width <= room.width + ROUNDING {
            return row(limits);
        }
        self.rows(&mut tree.children, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        if let Some(focus) = state_mut::<FooterFocus>(tree) {
            operation.custom(None, bounds, focus);
            if focus.focused {
                operation.focusable(None, bounds, focus);
            }
        }
        operation.container(None, bounds);
        operation.traverse(&mut |operation| {
            super::visit(
                &mut self.buttons,
                &mut tree.children,
                layout,
                renderer,
                operation,
            );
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
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) && let Some(focus) = state_mut::<FooterFocus>(tree)
        {
            focus.focused = false;
        }
        for ((button, tree), layout) in
            (self.buttons.iter_mut().zip(&mut tree.children)).zip(layout.children())
        {
            button.as_widget_mut().update(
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
        for ((button, tree), layout) in
            (self.buttons.iter().zip(&tree.children)).zip(layout.children())
        {
            button
                .as_widget()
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
        (self.buttons.iter().zip(&tree.children))
            .zip(layout.children())
            .map(|((button, tree), layout)| {
                button
                    .as_widget()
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
            &mut self.buttons,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
