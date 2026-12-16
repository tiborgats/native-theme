//! [`group_box`]: content under a title in the theme's group box,
//! `group_box.*`.

use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree};
use iced_core::{
    Clipboard, Element, Event, Length, Padding, Point, Rectangle, Shell, Size, Theme, Vector,
    Widget, mouse, overlay, renderer, text,
};
use native_theme::{Direction, GroupBoxWidget, ResolvedTheme, TitleAlign, WidgetState};
#[cfg(feature = "iced_aw")]
use native_theme::{PartStated, TextStated};

use super::drop_down::text_size;
use crate::mapping::{line_width, padding_inside};
use crate::paint::part_box;
use crate::{Mapped, Unmapped, text_color_of};

/// `content` in the theme's group box: `group_box.container(NONE)`'s box,
/// the `title` on one line inside it at its top, in `group_box.title(NONE)`'s
/// font, size, line and colour, at the side `group_box.title_align` names,
/// `group_box.title_padding` in from the line; the content
/// `title_padding.bottom` under the title, in the container's padding at its
/// other sides. Without a title the container's padding goes round all four
/// sides. From right to left the title stands mirrored.
///
/// Where the theme states no side the title stands where reading starts;
/// where it states no padding for it, it is the first line inside the
/// container's padding, the content directly under it.
///
/// A theme that states nothing of a group box gives, with the `iced_aw`
/// feature, `iced_aw`'s `LabeledFrame`, whose line the title stands in;
/// without it, the title over the content and no box.
///
/// The title's font is the theme's with the `system-fonts` feature, the
/// renderer's own without it.
///
/// ```rust,no_run
/// use native_theme_iced::native_theme::ResolvedTheme;
/// use native_theme_iced::widgets::group_box;
///
/// # fn f(resolved: &ResolvedTheme) -> native_theme_iced::Mapped<iced::Element<'static, ()>> {
/// group_box(resolved, Some("Appearance"), iced::widget::text("…"))
/// # }
/// ```
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a box the painter cannot draw
/// ([`part_box`]) or a side of the title this version does not know.
pub fn group_box<'a, Message, Renderer>(
    r: &ResolvedTheme,
    title: Option<&'a str>,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: text::Renderer<Font = iced_core::Font> + 'a,
{
    let g = &r.group_box;
    let part = g.container(WidgetState::NONE);
    let label = title.map(|title| title_text(r, title));
    #[cfg(feature = "iced_aw")]
    if is_unstated(g) {
        let label = label.unwrap_or_else(|| iced_widget::text("").into());
        let frame = iced_aw::widget::LabeledFrame::new(label, content);
        return Ok(super::labeled_frame(r, frame)?.into());
    }
    let line = line_width(&part);
    let padding = padding_inside(&part, Padding::new(line));
    let title = match label {
        Some(label) => Some(Title {
            label,
            align: align_of(g, r.context.direction)?,
            padding: match g.title_padding {
                Some(own) => {
                    let (left, right) = match r.context.direction {
                        Direction::Rtl => (own.right, own.left),
                        _ => (own.left, own.right),
                    };
                    Padding {
                        top: own.top + line,
                        right: right + line,
                        bottom: own.bottom,
                        left: left + line,
                    }
                }
                None => Padding {
                    bottom: 0.0,
                    ..padding
                },
            },
        }),
        None => None,
    };
    let laid = Element::new(Titled {
        title,
        content: content.into(),
        padding,
    });
    part_box(&part, "group_box.container(NONE)", None, laid)
}

/// Whether the theme states nothing of its group box.
#[cfg(feature = "iced_aw")]
fn is_unstated(g: &GroupBoxWidget) -> bool {
    g.container(WidgetState::NONE).stated == PartStated::default()
        && g.title(WidgetState::NONE).stated == TextStated::default()
        && g.title_align.is_none()
        && g.title_padding.is_none()
}

/// Where the title stands on the screen: left, middle or right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Left,
    Middle,
    Right,
}

/// The side `group_box.title_align` names, read in `direction`.
fn align_of(g: &GroupBoxWidget, direction: Direction) -> Mapped<Side> {
    let rtl = direction == Direction::Rtl;
    match g.title_align {
        None | Some(TitleAlign::Start) => Ok(if rtl { Side::Right } else { Side::Left }),
        Some(TitleAlign::Center) => Ok(Side::Middle),
        Some(TitleAlign::End) => Ok(if rtl { Side::Left } else { Side::Right }),
        Some(_) => Err(Unmapped("group_box.title_align")),
    }
}

/// `title` on one line as `group_box.title(NONE)` states it, each value it
/// leaves unstated iced's own.
fn title_text<'a, Message, Renderer>(
    r: &ResolvedTheme,
    title: &'a str,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer<Font = iced_core::Font> + 'a,
{
    let style = r.group_box.title(WidgetState::NONE);
    let line = match crate::stated_line(&style) {
        Some(line) => text::LineHeight::Absolute(line.into()),
        None => text::LineHeight::Relative(r.typography.line_height_multiplier),
    };
    let label = iced_widget::text(title)
        .wrapping(text::Wrapping::None)
        .line_height(line)
        .color_maybe(text_color_of(&style));
    let label = match text_size(&style) {
        Some(size) => label.size(size),
        None => label,
    };
    #[cfg(feature = "system-fonts")]
    let label = match crate::font(&style) {
        Ok(font) => label.font(font),
        Err(_) => label,
    };
    label.into()
}

/// A group box's title, where it stands and how far from the box's edges
/// (`bottom`: from the content).
struct Title<'a, Message, Renderer> {
    label: Element<'a, Message, Theme, Renderer>,
    align: Side,
    padding: Padding,
}

/// The content, under the title where there is one, `padding` in from the
/// box's edges.
struct Titled<'a, Message, Renderer> {
    title: Option<Title<'a, Message, Renderer>>,
    content: Element<'a, Message, Theme, Renderer>,
    padding: Padding,
}

impl<'a, Message, Renderer> Titled<'a, Message, Renderer> {
    /// The content, then the title.
    fn elements(&self) -> impl Iterator<Item = &Element<'a, Message, Theme, Renderer>> {
        std::iter::once(&self.content).chain(self.title.iter().map(|title| &title.label))
    }

    fn elements_mut(&mut self) -> impl Iterator<Item = &mut Element<'a, Message, Theme, Renderer>> {
        std::iter::once(&mut self.content)
            .chain(self.title.iter_mut().map(|title| &mut title.label))
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Titled<'_, Message, Renderer>
where
    Renderer: renderer::Renderer,
{
    fn children(&self) -> Vec<Tree> {
        self.elements().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let elements: Vec<_> = self.elements().collect();
        tree.diff_children(&elements);
    }

    fn size(&self) -> Size<Length> {
        let own = self.content.as_widget().size();
        Size::new(own.width.fluid(), own.height.fluid())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let own = Widget::size(self);
        let limits = limits.width(own.width).height(own.height);
        let mut trees = tree.children.iter_mut();
        let (Some(below), above) = (trees.next(), trees.next()) else {
            return layout::Node::new(Size::ZERO);
        };
        let title = self.title.as_mut().zip(above).map(|(title, tree)| {
            let room = limits.loose().shrink(title.padding);
            let node = title.label.as_widget_mut().layout(tree, renderer, &room);
            (node, title.align, title.padding)
        });
        let top = match &title {
            Some((node, _, padding)) => padding.top + node.size().height + padding.bottom,
            None => self.padding.top,
        };
        let inner = Padding {
            top,
            ..self.padding
        };
        let content = self
            .content
            .as_widget_mut()
            .layout(below, renderer, &limits.shrink(inner))
            .move_to(Point::new(inner.left, inner.top));
        let least = title
            .as_ref()
            .map(|(node, _, padding)| node.size().width + padding.left + padding.right);
        let wanted = Size::new(
            (content.size().width + inner.left + inner.right).max(least.unwrap_or_default()),
            content.size().height + inner.top + inner.bottom,
        );
        let size = limits.resolve(own.width, own.height, wanted);
        let mut nodes = vec![content];
        nodes.extend(title.map(|(node, align, padding)| {
            let free = size.width - padding.left - padding.right - node.size().width;
            let x = padding.left
                + match align {
                    Side::Left => 0.0,
                    Side::Middle => free / 2.0,
                    Side::Right => free,
                };
            node.move_to(Point::new(x, padding.top))
        }));
        layout::Node::with_children(size, nodes)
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
            for ((element, tree), layout) in self
                .elements_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                element
                    .as_widget_mut()
                    .operate(tree, layout, renderer, operation);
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
        if let (Some(tree), Some(layout)) = (tree.children.first_mut(), layout.children().next()) {
            self.content.as_widget_mut().update(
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
        match (tree.children.first(), layout.children().next()) {
            (Some(tree), Some(layout)) => self
                .content
                .as_widget()
                .mouse_interaction(tree, layout, cursor, viewport, renderer),
            _ => mouse::Interaction::default(),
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
        for ((element, tree), layout) in self.elements().zip(&tree.children).zip(layout.children())
        {
            element
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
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
        self.content.as_widget_mut().overlay(
            tree.children.first_mut()?,
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests;
