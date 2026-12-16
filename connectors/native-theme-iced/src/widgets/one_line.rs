//! A title on one line, shortened with "…" to the room it is given: a group
//! box's.

use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Color, Element, Length, Pixels, Point, Rectangle, Size, Theme, Widget, alignment, mouse,
    renderer, text,
};
use native_theme::{ResolvedTheme, TextStyle};

use super::baseline::{Baseline, line_top};
use super::drop_down::text_size;
use super::row::Label;
use super::state_of;
use crate::opacity::ink;
use crate::text_color_of;

/// `content` on one line in a text style's values, each the style leaves
/// unstated iced's own; "…" at its end where it is wider than its room.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OneLine<'a, Font> {
    content: std::borrow::Cow<'a, str>,
    size: Option<f32>,
    line: text::LineHeight,
    font: Option<Font>,
    color: Option<Color>,
    baseline: Option<Baseline>,
}

impl<'a> OneLine<'a, iced_core::Font> {
    /// `content` as `style` states it. The font is the theme's with the
    /// `system-fonts` feature, the renderer's own without it.
    pub(crate) fn new(
        r: &ResolvedTheme,
        style: &TextStyle,
        content: impl Into<std::borrow::Cow<'a, str>>,
    ) -> Self {
        Self {
            content: content.into(),
            size: text_size(style),
            line: match crate::stated_line(style) {
                Some(line) => text::LineHeight::Absolute(line.into()),
                None => text::LineHeight::Relative(r.typography.line_height_multiplier),
            },
            #[cfg(feature = "system-fonts")]
            font: crate::font(style).ok(),
            #[cfg(not(feature = "system-fonts"))]
            font: None,
            color: text_color_of(style),
            baseline: Baseline::of(style),
        }
    }

    /// `content` in the style of this one.
    pub(crate) fn with_content(&self, content: impl Into<std::borrow::Cow<'a, str>>) -> Self {
        Self {
            content: content.into(),
            ..*self
        }
    }
}

impl<Font: Copy> OneLine<'_, Font> {
    /// `content` as this line is laid.
    fn line_of<'b, Renderer: text::Renderer<Font = Font>>(
        &self,
        content: &'b str,
        renderer: &Renderer,
    ) -> text::Text<&'b str, Font> {
        text::Text {
            content,
            bounds: Size::INFINITE,
            size: match self.size {
                Some(size) => Pixels(size),
                None => renderer.default_size(),
            },
            line_height: self.line,
            font: self.font.unwrap_or_else(|| renderer.default_font()),
            align_x: text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
        }
    }

    /// How wide and high `content` is as this line is laid.
    pub(crate) fn size_of<Renderer: text::Renderer<Font = Font>>(
        &self,
        content: &str,
        renderer: &Renderer,
    ) -> Size {
        let line = self.line_of(content, renderer);
        text::Paragraph::min_bounds(&<Renderer::Paragraph as text::Paragraph>::with_text(line))
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for OneLine<'_, Renderer::Font>
where
    Renderer: text::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Label<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Label::<Renderer::Paragraph>::default())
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
        let Some(label) = super::state_mut::<Label<Renderer::Paragraph>>(tree) else {
            return layout::Node::new(Size::ZERO);
        };
        let room = limits.max().width;
        let _ = label.update(self.line_of(&self.content, renderer), room);
        let text = text::Paragraph::min_bounds(label.paragraph());
        layout::Node::new(limits.resolve(Length::Shrink, Length::Shrink, text))
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.text(None, layout.bounds(), &self.content);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(label) = state_of::<Label<Renderer::Paragraph>>(tree) else {
            return;
        };
        let bounds = layout.bounds();
        let paragraph = label.paragraph();
        // Where not even "…" fits its room, the room cuts it.
        let view = if text::Paragraph::min_width(paragraph) > bounds.width {
            bounds.intersection(viewport)
        } else {
            Some(*viewport)
        };
        if let Some(view) = view {
            let color = self.color.map_or(style.text_color, ink);
            let line = text::Paragraph::min_bounds(paragraph).height;
            let top = line_top(self.baseline, bounds.center_y(), line);
            renderer.fill_paragraph(paragraph, Point::new(bounds.x, top), color, view);
        }
    }
}

impl<'a, Message, Renderer> From<OneLine<'a, Renderer::Font>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer + 'a,
{
    fn from(line: OneLine<'a, Renderer::Font>) -> Self {
        Element::new(line)
    }
}

#[cfg(test)]
pub(crate) mod tests;
