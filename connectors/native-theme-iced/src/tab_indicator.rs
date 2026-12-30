//! The line that marks the open tab: cut from the tab's rounded outline
//! where it runs along the top.

use iced_core::alignment::Vertical;
use iced_core::border::Radius;
use iced_core::layout::{self, Layout};
use iced_core::renderer::{self, Quad};
use iced_core::widget::Tree;
use iced_core::{Border, Color, Element, Length, Rectangle, Size, Theme, Widget, mouse};

use crate::opacity::ink;
use crate::paint::{PenAt, pen_line};
use crate::scale;

/// The line [`crate::tab_indicator_line()`] draws: its colour, its
/// thickness, the edge it runs along and its corners, its own top ones
/// where it runs along the top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct IndicatorLook {
    pub(crate) color: Color,
    pub(crate) width: f32,
    pub(crate) align: Vertical,
    pub(crate) radius: Radius,
}

impl IndicatorLook {
    /// Draws the line on `tab`, what of it `view` shows.
    ///
    /// A corner rounder than half the line is the tab's outline cut off at
    /// the line's thickness, as Breeze fills its strip from the tab's frame:
    /// the tab's whole shape, shown by whole rows of physical pixels alone,
    /// the row the line ends in at its share of it. iced holds the radius of
    /// a quad as thin as the line to half of that. A line narrower than a
    /// physical pixel is the one row [`pen_line`] puts it on, at its share.
    pub(crate) fn draw<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        tab: Rectangle,
        view: &Rectangle,
    ) {
        let tab = scale::on_pixels(tab);
        let Radius {
            top_left,
            top_right,
            ..
        } = self.radius;
        let border = Border {
            radius: self.radius,
            ..Border::default()
        };
        let y = match self.align {
            Vertical::Bottom => tab.y + tab.height - self.width,
            _ => tab.y,
        };
        let straight = Rectangle {
            y,
            height: self.width,
            ..tab
        };
        let scale = scale::current();
        let thin = pen_line(straight, false, PenAt::Drawn, scale);
        if self.align == Vertical::Bottom || 2.0 * top_left.max(top_right) <= self.width {
            let (bounds, color) = match thin {
                Some((bounds, share)) => (bounds, self.color.scale_alpha(share)),
                None => (
                    crate::paint::on_its_pixel(straight, false, scale),
                    self.color,
                ),
            };
            let line = Quad {
                bounds,
                border,
                ..Quad::default()
            };
            renderer.fill_quad(line, ink(color));
            return;
        }
        let shape = Quad {
            bounds: tab,
            border,
            snap: crate::paint::snapped_as_iced(),
            ..Quad::default()
        };
        if let Some((band, share)) = thin {
            if let Some(band) = band.intersection(view) {
                renderer.with_layer(band, |renderer| {
                    renderer.fill_quad(shape, ink(self.color.scale_alpha(share)));
                });
            }
            return;
        }
        let thick = self.width * scale;
        let rows = thick.floor();
        let mut cut = |y: f32, height: f32, share: f32| {
            let band = Rectangle {
                y: tab.y + y / scale,
                height: height / scale,
                ..tab
            };
            if let Some(band) = band.intersection(view).filter(|_| share > 0.0) {
                renderer.with_layer(band, |renderer| {
                    renderer.fill_quad(shape, ink(self.color.scale_alpha(share)));
                });
            }
        };
        if rows > 0.0 {
            cut(0.0, rows, 1.0);
        }
        cut(rows, 1.0, thick - rows);
    }
}

/// The corners of a line along the top that is rounded by the top corners
/// of `radius`.
pub(crate) fn top_corners(radius: Radius) -> Radius {
    Radius {
        bottom_right: 0.0,
        bottom_left: 0.0,
        ..radius
    }
}

/// [`crate::tab_indicator()`] of the line `look` draws, none where `None`.
pub(crate) fn tab_indicator_with<'a, Message, Renderer>(
    look: Option<IndicatorLook>,
    tab: impl Into<Element<'a, Message, Theme, Renderer>>,
    active: bool,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let tab = tab.into();
    match look {
        Some(look) if active => iced_widget::Stack::new()
            .push(tab)
            .push(indicator_line(look))
            .into(),
        _ => tab,
    }
}

/// The line `look` draws, on the space it is given as on a tab.
pub(crate) fn indicator_line<'a, Message, Renderer>(
    look: IndicatorLook,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(Strip(look))
}

/// The line of an [`IndicatorLook`] over a tab's place.
struct Strip(IndicatorLook);

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer> for Strip {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(Length::Fill, Length::Fill, Size::ZERO))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.0.draw(renderer, layout.bounds(), viewport);
    }
}
