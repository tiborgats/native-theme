//! A pane grid whose panes start a drag where KDE starts one: once the
//! pointer lies more than the theme's `timings.drag_threshold_px` from the
//! press, counted as |dx| + |dy| (kde-more.md K565, K566).

use iced_core::layout::{self, Layout};
use iced_core::widget::{Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay, renderer,
};

use super::text_field::{state_mut, state_of};

/// `content`, a pane grid, its pane drags held back until the pointer lies
/// more than `threshold` from the press, |dx| + |dy| (K565, K566). iced's
/// `PaneGrid` drags a pane only past its own 10 in a straight line
/// (iced_widget 0.14.2 `src/pane_grid.rs`, `DRAG_DEADBAND_DISTANCE`), which
/// it keeps private: while a press that picked a pane waits, the grid is
/// handed no move and sees the pointer at the press, and a release then
/// drops nothing. A threshold above 10 × √2 (14.14) is then KDE's, every
/// point past it lying more than 10 away; below it iced's own 10 still
/// holds back a drag KDE starts (K566's (6, 6) at 10 lies 8.49 away). Once
/// started, the drag is iced's: the pointer brought back within 10 of the
/// press shows and drops none.
pub(crate) struct DragAfter<'a, Message, Renderer> {
    pub(crate) content: Element<'a, Message, Theme, Renderer>,
    pub(crate) threshold: f32,
}

/// Where the press that picked a pane went down, while its drag waits.
#[derive(Debug, Default)]
struct Held(Option<Point>);

impl<Message, Renderer: iced_core::Renderer> DragAfter<'_, Message, Renderer> {
    /// The pointer as the grid sees it: at the press while a drag waits.
    fn seen(tree: &Tree, cursor: mouse::Cursor) -> mouse::Cursor {
        match state_of::<Held>(tree).and_then(|held| held.0) {
            Some(origin) => mouse::Cursor::Available(origin),
            None => cursor,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for DragAfter<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Held>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Held::default())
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
        match tree.children.first_mut() {
            Some(child) => self.content.as_widget_mut().layout(child, renderer, limits),
            None => layout::Node::new(Size::ZERO),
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
        let seen = Self::seen(tree, cursor);
        if let Some(child) = tree.children.first() {
            self.content
                .as_widget()
                .draw(child, renderer, theme, style, layout, seen, viewport);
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
        let origin = state_of::<Held>(tree).and_then(|held| held.0);
        let mut seen = Self::seen(tree, cursor);
        match (event, origin) {
            (Event::Mouse(mouse::Event::CursorMoved { position }), Some(origin)) => {
                let moved = (position.x - origin.x).abs() + (position.y - origin.y).abs();
                if moved <= self.threshold {
                    return;
                }
                if let Some(held) = state_mut::<Held>(tree) {
                    held.0 = None;
                }
                seen = cursor;
            }
            (Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)), Some(_)) => {
                if let Some(held) = state_mut::<Held>(tree) {
                    held.0 = None;
                }
            }
            (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)), _) => {
                // A press on a pane's title off its controls picks the pane,
                // where the grid shows the grab pointer there (iced_widget
                // 0.14.2 `src/pane_grid.rs`, `mouse_interaction`; `Content`,
                // `grid_interaction`). A press while a drag still waits, its
                // release never delivered (the window lost it), starts anew
                // where it goes down.
                if let Some(held) = state_mut::<Held>(tree) {
                    held.0 = None;
                }
                seen = cursor;
                let picks = tree.children.first().is_some_and(|child| {
                    self.content
                        .as_widget()
                        .mouse_interaction(child, layout, cursor, viewport, renderer)
                        == mouse::Interaction::Grab
                });
                if picks && let Some(held) = state_mut::<Held>(tree) {
                    held.0 = cursor.position();
                }
            }
            _ => {}
        }
        if let Some(child) = tree.children.first_mut() {
            self.content.as_widget_mut().update(
                child, event, layout, seen, renderer, clipboard, shell, viewport,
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
        let seen = Self::seen(tree, cursor);
        tree.children
            .first()
            .map_or_else(mouse::Interaction::default, |child| {
                self.content
                    .as_widget()
                    .mouse_interaction(child, layout, seen, viewport, renderer)
            })
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        if let Some(child) = tree.children.first_mut() {
            self.content
                .as_widget_mut()
                .operate(child, layout, renderer, operation);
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
        self.content
            .as_widget_mut()
            .overlay(child, layout, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests;
