//! [`message_icon`]: a message's icon, of one picture or of two.

use std::borrow::Cow;

use iced_core::layout::{self, Layout};
use iced_core::widget::Tree;
use iced_core::{
    Color, Element, Length, Rectangle, Size, Theme, Widget, image, mouse, renderer, svg,
};
use native_theme::icons::{
    IconData, IconProvider, IconRole, IconSet, gray_icon, lightened_icon, message_symbol_name,
};
use native_theme::{
    IconRenderingMode, IconStated, IconStyle, ResolvedTheme, StatusKind, StatusQuery, WidgetState,
};

use crate::Mapped;
use crate::icons::{asked_size, icon_painted, into_image_handle, into_svg_handle, on_display};
use crate::scale::on_pixels;
use crate::widgets::mark::MarkPaint;

/// The icon of a message of `kind` in `state` (`message.icon`): the theme's
/// icon set's for the kind (`IconRole::for_message`), in the stated size,
/// colour and opacity, and, where the theme states `message.symbol` and the
/// set draws the icon of two pictures (`icons::message_symbol_name`, WinUI's
/// InfoBar, windows.md E140), the second one centred on it, in its own. Each
/// is drawn in the one colour the theme states, or in its own colours where
/// the theme states none or a rendering mode of several. As large as the
/// first, which is at its own size where the theme states none; `None` where
/// the set has no such icon. The application lays it in its message,
/// `message.icon_text_gap` before the text.
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// svgs and images (iced's `svg` and `image` features). It reads the icon
/// from its set each time it is made.
///
/// # Errors
///
/// [`crate::Unmapped`]`("context.display_scale")` where the scale takes a
/// stated size out of the sizes an icon is looked up at.
pub fn message_icon<'a, Message, Renderer>(
    r: &ResolvedTheme,
    kind: StatusKind,
    state: WidgetState,
) -> Mapped<Option<Element<'a, Message, Theme, Renderer>>>
where
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + 'a,
{
    let [icon, symbol] = styles(r, kind, state);
    let Some(icon) = Picture::load(r, &IconRole::for_message(kind), &icon)? else {
        return Ok(None);
    };
    let symbol = if symbol.stated.is_empty() {
        None
    } else {
        Picture::load(r, &Symbol(kind), &symbol)?
    };
    Ok(Some(Element::new(MessageIcon { icon, symbol })))
}

/// `message.icon`'s and `message.symbol`'s style of `kind` in `state`.
fn styles(r: &ResolvedTheme, kind: StatusKind, state: WidgetState) -> [IconStyle; 2] {
    let query = StatusQuery::new(state).variant(kind);
    [r.message.icon(query), r.message.symbol(query)]
}

/// The paints [`message_icon`] draws its two pictures in.
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) fn message_icon_paints(
    r: &ResolvedTheme,
    kind: StatusKind,
    state: WidgetState,
) -> [MarkPaint; 2] {
    styles(r, kind, state).map(|style| MarkPaint::of(&style))
}

/// The second picture of a message's icon, as the icon loader takes one.
#[derive(Debug)]
struct Symbol(StatusKind);

impl IconProvider for Symbol {
    fn icon_name(&self, set: IconSet) -> Option<&str> {
        message_symbol_name(self.0, set)
    }

    fn icon_svg(&self, _set: IconSet) -> Option<Cow<'static, [u8]>> {
        None
    }
}

/// One picture of a message's icon.
pub(super) struct Picture {
    drawn: Drawn,
    /// Its side, where stated.
    side: Option<f32>,
    /// The one colour it is drawn in; its own colours where `None`.
    color: Option<Color>,
    paint: MarkPaint,
}

/// What a [`Picture`] draws.
enum Drawn {
    Svg(svg::Handle),
    /// Pixels of this size in the colours they are drawn in, the one
    /// colour's alpha not in them.
    Pixels(image::Handle, Size),
}

impl Picture {
    /// `provider`'s icon in `r`'s set, in `style`; `None` where the set has
    /// none.
    fn load(
        r: &ResolvedTheme,
        provider: &impl IconProvider,
        style: &IconStyle,
    ) -> Mapped<Option<Self>> {
        let size = on_display(r, asked_size(style))?;
        let data = icon_painted(r, provider, one_color(style), size);
        Ok(data.and_then(|data| Self::of(data, style)))
    }

    /// `data` in `style`.
    pub(super) fn of(data: IconData, style: &IconStyle) -> Option<Self> {
        let (color, paint) = (one_color(style), MarkPaint::of(style));
        let drawn = match &data {
            IconData::Rgba(pixels) => {
                let size = Size::new(pixels.width() as f32, pixels.height() as f32);
                let data = if color.is_some() {
                    data
                } else if paint.gray {
                    gray_icon(&data).ok()?
                } else if paint.lightened {
                    lightened_icon(&data).ok()?
                } else {
                    data
                };
                Drawn::Pixels(into_image_handle(data)?, size)
            }
            _ => Drawn::Svg(into_svg_handle(data, None)?),
        };
        Some(Self {
            drawn,
            side: (style.stated.contains(IconStated::SIZE)).then_some(style.size),
            color,
            paint,
        })
    }

    /// Its size: the stated one, else its own.
    fn size(&self, renderer: &impl svg::Renderer) -> Size {
        match (self.side, &self.drawn) {
            (Some(side), _) => Size::new(side, side),
            (None, Drawn::Pixels(_, size)) => *size,
            (None, Drawn::Svg(handle)) => {
                let own = renderer.measure_svg(handle);
                Size::new(own.width as f32, own.height as f32)
            }
        }
    }

    /// Draws it centred in `bounds`.
    fn draw<Renderer>(&self, renderer: &mut Renderer, bounds: Rectangle, viewport: &Rectangle)
    where
        Renderer: svg::Renderer + image::Renderer<Handle = image::Handle>,
    {
        let size = self.size(renderer);
        let centre = bounds.center();
        let at = Rectangle {
            x: centre.x - size.width / 2.0,
            y: centre.y - size.height / 2.0,
            width: size.width,
            height: size.height,
        };
        match &self.drawn {
            Drawn::Svg(handle) => {
                (self.paint).draw_icon(renderer, handle, self.color, at, *viewport);
            }
            Drawn::Pixels(handle, _) => {
                let image = image::Image::new(handle.clone()).snap(true);
                let mut opacity = self.paint.opacity.unwrap_or(image.opacity);
                if let Some(color) = self.color {
                    opacity *= color.a;
                }
                let image = image.opacity(opacity * crate::opacity::current());
                renderer.draw_image(image, on_pixels(at), *viewport);
            }
        }
    }
}

/// The one colour `style` has an icon drawn in, its grey already where it
/// states that: the stated one, where no rendering mode of several colours
/// is stated beside it.
fn one_color(style: &IconStyle) -> Option<Color> {
    let several = style.stated.contains(IconStated::RENDERING_MODE)
        && matches!(
            style.rendering_mode,
            IconRenderingMode::Hierarchical
                | IconRenderingMode::Palette
                | IconRenderingMode::Multicolor
        );
    MarkPaint::of(style).color.filter(|_| !several)
}

/// A message's icon: `symbol` centred on `icon`.
pub(super) struct MessageIcon {
    pub(super) icon: Picture,
    pub(super) symbol: Option<Picture>,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for MessageIcon
where
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle>,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = self.icon.size(renderer);
        layout::Node::new(limits.resolve(Length::Shrink, Length::Shrink, size))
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
        for picture in std::iter::once(&self.icon).chain(&self.symbol) {
            picture.draw(renderer, layout.bounds(), viewport);
        }
    }
}
