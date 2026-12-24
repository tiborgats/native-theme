//! `iced_aw`'s date picker laid by the theme's direction: [`date_picker`].
//!
//! Requires the `iced_aw` feature.

use iced_aw::DatePicker;
use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay, renderer,
};
use iced_widget::Renderer;
use native_theme::{Direction, ResolvedTheme};

/// `picker` laid by the direction of `r`: from right to left its calendar
/// is its left-to-right self mirrored, every part at x' = W − x − w in the
/// calendar W wide, as KDE's date picker (kde-more.md K327 at 1 and 2,
/// K357 at 1.25 and 1.5: every part mirrored), the weekdays from the
/// right, the month's and the year's rows changing places, the OK and
/// Cancel buttons too. The arrow buttons keep their pictures and change
/// places with their meaning, as KDE's (K235, K327): the ◀ at the left end
/// of each row goes to the next month or year, the ▶ at the right end to
/// the previous. The arrow keys are not mirrored: Left is the day before,
/// as from left to right (K235). Left to right `picker` as it is.
///
/// Requires the `iced_aw` feature.
pub fn date_picker<'a, Message>(
    r: &ResolvedTheme,
    picker: DatePicker<'a, Message, Theme>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'static,
{
    Element::new(Directed {
        inner: picker.into(),
        rtl: r.context.direction == Direction::Rtl,
    })
}

/// A date picker and its direction.
struct Directed<'a, Message> {
    inner: Element<'a, Message, Theme, Renderer>,
    rtl: bool,
}

impl<Message> Widget<Message, Theme, Renderer> for Directed<'_, Message> {
    fn tag(&self) -> tree::Tag {
        self.inner.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.inner.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.inner.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.inner.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.inner.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.inner.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.inner.as_widget_mut().layout(tree, renderer, limits)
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
        self.inner
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.inner
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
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
        self.inner.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.inner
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
        let rtl = self.rtl;
        let inner =
            self.inner
                .as_widget_mut()
                .overlay(tree, layout, renderer, viewport, translation)?;
        if rtl {
            Some(overlay::Element::new(Box::new(Mirrored { inner })))
        } else {
            Some(inner)
        }
    }
}

/// The calendar of a date picker from right to left: `iced_aw`'s overlay,
/// which places, draws and hit-tests every part by its layout's children
/// (iced_aw 0.14.1 `src/widget/overlay/date_picker.rs`: `month_year`,
/// `day_table`, `on_event_month_year`, `on_event_days`, a day by its
/// child's place in the table), on its layout mirrored ([`mirrored`]); drawn
/// with the arrows back in their places ([`drawn`]), so that the arrow
/// drawn at the left end of a row acts as the one at its right end from
/// left to right.
struct Mirrored<'b, Message> {
    inner: overlay::Element<'b, Message, Theme, Renderer>,
}

impl<Message> overlay::Overlay<Message, Theme, Renderer> for Mirrored<'_, Message> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let node = self.inner.as_overlay_mut().layout(renderer, bounds);
        if is_calendar(&node) {
            mirrored(&node)
        } else {
            node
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
        let node = drawn(&node_of(layout, Point::ORIGIN));
        self.inner
            .as_overlay()
            .draw(renderer, theme, style, Layout::new(&node), cursor);
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let node = drawn(&node_of(layout, Point::ORIGIN));
        self.inner
            .as_overlay_mut()
            .operate(Layout::new(&node), renderer, operation);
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
        self.inner
            .as_overlay_mut()
            .update(event, layout, cursor, renderer, clipboard, shell);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.inner
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'a>(
        &'a mut self,
        layout: Layout<'a>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        self.inner.as_overlay_mut().overlay(layout, renderer)
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

/// Where the arrows of the month's and the year's rows lie in the layout of
/// `iced_aw`'s date picker: the calendar's column, its row of the two, and
/// in each of those the first and the last of its three children.
const ARROW_ROWS: [[usize; 3]; 2] = [[0, 0, 0], [0, 0, 1]];

/// Whether `node` is laid as `iced_aw`'s date picker lays its calendar:
/// the calendar's column (the month's and the year's rows, three children
/// each, and the days) and the two buttons. The picker's overlay is the
/// underlay's while the calendar is closed, which is left as it is.
fn is_calendar(node: &layout::Node) -> bool {
    let child = |node: &layout::Node, at: usize| node.children().get(at).cloned();
    let rows = |node: &layout::Node| {
        node.children().len() == 2 && node.children().iter().all(|row| row.children().len() == 3)
    };
    node.children().len() == 3
        && child(node, 0).is_some_and(|column| {
            column.children().len() == 2 && child(&column, 0).is_some_and(|row| rows(&row))
        })
}

/// `node` with its children, and theirs, mirrored in it: each at x' = W −
/// x − w in its parent W wide, `node` where it is.
fn mirrored(node: &layout::Node) -> layout::Node {
    let width = node.size().width;
    let children = node
        .children()
        .iter()
        .map(|child| {
            let bounds = child.bounds();
            mirrored(child).move_to(Point::new(width - bounds.x - bounds.width, bounds.y))
        })
        .collect();
    layout::Node::with_children(node.size(), children).move_to(node.bounds().position())
}

/// `layout` as a node, its place from `parent`'s.
fn node_of(layout: Layout<'_>, parent: Point) -> layout::Node {
    let bounds = layout.bounds();
    let children = layout
        .children()
        .map(|child| node_of(child, bounds.position()))
        .collect();
    layout::Node::with_children(bounds.size(), children)
        .move_to(Point::new(bounds.x - parent.x, bounds.y - parent.y))
}

/// The mirrored calendar `node` as it is drawn: each arrow back at its
/// side of its row ([`ARROW_ROWS`]), so that each row keeps its pictures,
/// ◀ at the left and ▶ at the right; any other node as it is.
fn drawn(node: &layout::Node) -> layout::Node {
    if !is_calendar(node) {
        return node.clone();
    }
    ARROW_ROWS
        .iter()
        .fold(node.clone(), |node, path| at_path(&node, path, &ends_back))
}

/// `node` with its descendant at `path`, child by child, turned by `turn`.
fn at_path(
    node: &layout::Node,
    path: &[usize],
    turn: &dyn Fn(&layout::Node) -> layout::Node,
) -> layout::Node {
    let Some((first, rest)) = path.split_first() else {
        return turn(node);
    };
    let children = node
        .children()
        .iter()
        .enumerate()
        .map(|(i, child)| {
            if i == *first {
                at_path(child, rest, turn)
            } else {
                child.clone()
            }
        })
        .collect();
    layout::Node::with_children(node.size(), children).move_to(node.bounds().position())
}

/// `row`, one of the month's and the year's, its first and last children
/// mirrored back in it.
fn ends_back(row: &layout::Node) -> layout::Node {
    let width = row.size().width;
    let last = row.children().len().saturating_sub(1);
    let children = row
        .children()
        .iter()
        .enumerate()
        .map(|(i, child)| {
            if i == 0 || i == last {
                let bounds = child.bounds();
                child
                    .clone()
                    .move_to(Point::new(width - bounds.x - bounds.width, bounds.y))
            } else {
                child.clone()
            }
        })
        .collect();
    layout::Node::with_children(row.size(), children).move_to(row.bounds().position())
}

#[cfg(test)]
mod tests;
