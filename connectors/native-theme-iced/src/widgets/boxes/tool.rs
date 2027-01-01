//! What [`super::tool_bar`] lays its items with: [`ToolItem`], an item at
//! its own height in the bar's one row, Qt's way, [`ToolLine`], the line
//! between two groups of them, and [`Exact`], which finds that row's
//! height, its highest item's, and lays the items in it.

use std::cell::Cell;

use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Length, Padding, Rectangle, Shell, Size, Theme, Vector,
    Widget, mouse, overlay, renderer,
};
use native_theme::{ResolvedTheme, WidgetState};

use crate::Mapped;
use crate::opacity::ink;
use crate::paint::{PenAt, pen_drawn, snapped_as_iced};
use crate::scale::with;
use crate::widgets::baseline::NOISE;
use crate::widgets::button::margin_of;

/// What the [`Exact`] laying out the [`ToolItem`]s now asks of them.
#[derive(Clone, Copy, Debug)]
enum Pass {
    /// No [`Exact`] lays them: each is its item.
    Outside,
    /// Each is its item and adds its height to the highest so far, none
    /// before the first.
    Measuring(Option<f32>),
    /// Each is the row's height, its item in it.
    Laying(f32),
}

thread_local! {
    /// The pass of the innermost [`Exact`] laying out now.
    static PASS: Cell<Pass> = const { Cell::new(Pass::Outside) };
    /// The innermost [`Exact`] laying out now centres on whole pixels
    /// (`toolbar.item_centring` `OddPixelBelow`).
    static WHOLE: Cell<bool> = const { Cell::new(false) };
}

/// How far down a row `room` high an item `height` high stands: half the
/// room left; where `whole` (`toolbar.item_centring` `OddPixelBelow`), in
/// whole logical pixels, the odd one below it, as KDE places a tool button
/// in its tool bar's row (an integer division; kde-more.md K266), else the exact half, as iced's
/// row centres. [`NOISE`] keeps a rounding error of `f32` from taking a
/// pixel off.
pub(super) fn down(room: f32, height: f32, whole: bool) -> f32 {
    let half = (room - height) / 2.0;
    if whole {
        (half + NOISE).floor().max(0.0)
    } else {
        half.max(0.0)
    }
}

/// An item of a tool bar's row: inside an [`Exact`], as high as the bar's
/// one row, its highest item's, whatever row holds it, its child at the
/// child's own height [`down`] in it, as Qt's `QToolBarLayout` gives every
/// item one rect; elsewhere its child as it is. Its height is `Shrink`, so
/// that the rows holding it keep theirs. It takes no event of its own: each
/// goes to the child, so the room above and below the child presses
/// nothing. Its tree is the child's own.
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
        // The child at its own height; measured whatever height its row
        // has reached so far, as a row lays what fills its height last.
        let tallest = match PASS.try_with(Cell::get) {
            Ok(Pass::Measuring(_)) => f32::INFINITY,
            _ => limits.max().height,
        };
        let own = layout::Limits::with_compression(
            Size::ZERO,
            Size::new(limits.max().width, tallest),
            Size::new(limits.compression().width, true),
        );
        let child = self.0.as_widget_mut().layout(tree, renderer, &own);
        let size = child.size();
        let room = match PASS.try_with(Cell::get) {
            Ok(Pass::Measuring(highest)) => {
                let highest = highest.map_or(size.height, |h| h.max(size.height));
                let _ = PASS.try_with(|pass| pass.set(Pass::Measuring(Some(highest))));
                size.height
            }
            Ok(Pass::Laying(room)) => room.max(size.height),
            Ok(Pass::Outside) | Err(_) => size.height,
        };
        let whole = WHOLE.try_with(Cell::get).unwrap_or(false);
        let at = Vector::new(0.0, down(room, size.height, whole));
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

/// The line of a [`super::tool_separator`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ToolLine {
    color: Color,
    width: f32,
    /// The room round the line.
    margin: Padding,
}

impl ToolLine {
    /// `toolbar.separator`'s in a bar `enabled` or not; `separator.color`
    /// and `separator.thickness` where it states no fill or no width.
    ///
    /// # Errors
    ///
    /// As [`super::tool_separator`].
    pub(crate) fn of(r: &ResolvedTheme, enabled: bool) -> Mapped<Self> {
        let state = if enabled {
            WidgetState::NONE
        } else {
            WidgetState::DISABLED
        };
        let part = r.toolbar.separator(state);
        Ok(Self {
            color: crate::fill_of(&part, "toolbar.separator(..).fill")?
                .unwrap_or(crate::to_color(r.separator.color)),
            width: part.min_size[0]
                .filter(|width| width.is_finite() && *width >= 0.0)
                .unwrap_or(r.separator.thickness),
            margin: margin_of(
                &part,
                [
                    "toolbar.separator(..).margin.top",
                    "toolbar.separator(..).margin.right",
                    "toolbar.separator(..).margin.bottom",
                    "toolbar.separator(..).margin.left",
                ],
            )?,
        })
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for ToolLine
where
    Renderer: iced_core::Renderer,
{
    fn size(&self) -> Size<Length> {
        let room = self.width + self.margin.left + self.margin.right;
        Size::new(Length::Fixed(room), Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = Widget::<Message, Theme, Renderer>::size(self);
        layout::atomic(limits, size.width, size.height)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let room = layout.bounds();
        let line = Rectangle {
            x: room.x + self.margin.left,
            y: room.y + self.margin.top,
            width: self.width,
            height: (room.height - self.margin.top - self.margin.bottom).max(0.0),
        };
        let (bounds, color) = pen_drawn(line, true, PenAt::Drawn, self.color);
        if bounds.width > 0.0 && bounds.height > 0.0 {
            let quad = renderer::Quad {
                bounds,
                snap: snapped_as_iced(),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, ink(color));
        }
    }
}

/// [`Exact`]'s layout of `content`.
fn exact_layout<Message, Renderer: iced_core::Renderer>(
    content: &mut dyn Widget<Message, Theme, Renderer>,
    tree: &mut Tree,
    renderer: &Renderer,
    limits: &layout::Limits,
) -> layout::Node {
    let limits = limits.height(Length::Shrink);
    let (first, pass) = with(&PASS, Pass::Measuring(None), || {
        let first = content.layout(tree, renderer, &limits);
        (first, PASS.try_with(Cell::get))
    });
    let highest = match pass {
        Ok(Pass::Measuring(highest)) => highest,
        _ => None,
    };
    let fills = content.size().height.fill_factor() != 0;
    let again = match highest {
        Some(room) => Pass::Laying(room),
        None if fills => Pass::Outside,
        None => return first,
    };
    let limits = if fills {
        let height = highest.map_or(first.size().height, |room| {
            room.max(first.size().height).min(limits.max().height)
        });
        layout::Limits::with_compression(
            Size::new(limits.min().width, height),
            Size::new(limits.max().width, height),
            Size::new(limits.compression().width, false),
        )
    } else {
        limits
    };
    with(&PASS, again, || content.layout(tree, renderer, &limits))
}

/// Its content, laid out once to find the height of its highest
/// [`ToolItem`], each measured at its own height whatever its row has
/// reached, then, where it holds one, once more with every [`ToolItem`]
/// that high, nested rows and all; where the content's height fills its
/// room, that second time at exactly the higher of the height the first
/// took and the highest [`ToolItem`]'s, as a row in a room that shrinks to
/// its content lays what fills its height after the rest, as high as the
/// rest, so that a row round a vertical rule, which fills its height, is
/// laid the first time no higher than its siblings before it. It is as
/// high as its content takes, never filling its own room: a container round
/// it takes the height of what it holds. Its tree, events and drawing are
/// the content's. Its [`ToolItem`]s centre on whole pixels where its
/// second field says so (`toolbar.item_centring` `OddPixelBelow`, [`down`]).
pub(super) struct Exact<'a, Message, Renderer>(
    pub(super) Element<'a, Message, Theme, Renderer>,
    pub(super) bool,
);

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
        let whole = self.1;
        let content = self.0.as_widget_mut();
        with(&WHOLE, whole, || {
            exact_layout(content, tree, renderer, limits)
        })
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
