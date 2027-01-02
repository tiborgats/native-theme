//! [`message_label_align`]: where a message's text stands; [`message_icon`]:
//! its icon.

use iced_core::alignment::Horizontal;
use native_theme::{Direction, ResolvedTheme, TitleAlign};

use crate::{Mapped, Unmapped};

mod icon;

pub use icon::message_icon;
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use icon::message_icon_paints;

/// Where a message's text stands along the message, between its icon and
/// its buttons (`message.label_align`), for `text(..).align_x(..)` of a text
/// as wide as its room and for a container's `align_x`: `None` where the
/// theme states none. The start is the right side under a right-to-left
/// theme. A message is a container of the application's
/// ([`crate::styles::container_status`]), which lays its text.
///
/// # Errors
///
/// [`Unmapped`] at a place this crate does not know.
pub fn message_label_align(r: &ResolvedTheme) -> Mapped<Option<Horizontal>> {
    let Some(align) = r.message.label_align else {
        return Ok(None);
    };
    let rtl = r.context.direction == Direction::Rtl;
    Ok(Some(match align {
        TitleAlign::Center => Horizontal::Center,
        TitleAlign::Start if rtl => Horizontal::Right,
        TitleAlign::End if !rtl => Horizontal::Right,
        TitleAlign::Start | TitleAlign::End => Horizontal::Left,
        _ => return Err(Unmapped("message.label_align")),
    }))
}

#[cfg(test)]
mod tests {
    use native_theme::icons::{IconData, IconSet, message_symbol_name};
    use native_theme::{
        Color, IconStated, IconStyle, Preset, StatusKind, Theme, ThemeContext, WidgetState,
    };

    use super::icon::{MessageIcon, Picture};
    use super::*;
    use crate::widgets::text_field::tests::{El, TestResult, Window};

    /// A black svg square.
    const SQUARE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8" fill="#000000"/></svg>"##;

    /// A style `size` large in `color`.
    fn style(size: f32, color: Color) -> IconStyle {
        let mut style = IconStyle::default();
        (style.size, style.color) = (size, color);
        style.stated = IconStated::SIZE | IconStated::COLOR;
        style
    }

    /// `icon` in the corner of a window of 24 by 24.
    fn window(icon: MessageIcon) -> Result<Window<'static>, String> {
        let icon: El<'static> = iced_core::Element::new(icon);
        Window::new(icon, iced_core::Size::new(24.0, 24.0))
    }

    /// E140: the second picture is centred on the first, each in its own
    /// size and colour, an svg's and a glyph's pixels alike; the icon is as
    /// large as the first. Without the second the middle is the first's.
    #[test]
    fn a_symbol_is_centred_on_its_disc() -> TestResult {
        let (red, green) = (Color::rgb(1.0, 0.0, 0.0), Color::rgb(0.0, 1.0, 0.0));
        let svg = || IconData::Svg(SQUARE.as_bytes().into());
        let pixels = IconData::rgba(8, 8, [0, 0xff, 0, 0xff].repeat(64)).ok_or("no pixels")?;
        for (symbol, middle) in [
            (None, [0xff, 0, 0]),
            (Some(svg()), [0, 0xff, 0]),
            (Some(pixels), [0, 0xff, 0]),
        ] {
            let icon = MessageIcon {
                icon: Picture::of(svg(), &style(16.0, red)).ok_or("no disc")?,
                symbol: symbol.and_then(|data| Picture::of(data, &style(8.0, green))),
            };
            let mut window = window(icon)?;
            assert_eq!(window.node.size(), iced_core::Size::new(16.0, 16.0));
            let shot = window.shot(1.0);
            let at = |x, y| window.pixel(&shot, 1.0, x, y);
            for (x, y) in [(2, 2), (13, 13)] {
                assert_eq!(at(x, y), Some([0xff, 0, 0]), "{x}, {y}");
            }
            for (x, y) in [(5, 5), (10, 10)] {
                assert_eq!(at(x, y), Some(middle), "{x}, {y}");
            }
        }
        Ok(())
    }

    /// A message's icon is the set's for its kind in its stated size, and in
    /// a set that draws it in one picture a stated symbol adds none.
    #[test]
    fn a_messages_icon_is_the_sets() -> TestResult {
        let mut r = Theme::preset(Preset::Material3).resolve(&ThemeContext::light());
        r.icons.set = IconSet::Material;
        assert_eq!(message_symbol_name(StatusKind::Error, r.icons.set), None);
        let icon: Option<El<'static>> = message_icon(&r, StatusKind::Error, WidgetState::NONE)?;
        let window = Window::new(icon.ok_or("no icon")?, iced_core::Size::new(64.0, 64.0))?;
        let style = r.message.icon(StatusKind::Error);
        let side = window.node.size();
        if style.stated.contains(IconStated::SIZE) {
            assert_eq!(side, iced_core::Size::new(style.size, style.size));
        } else {
            assert!(side.width > 0.0 && side.height > 0.0, "{side:?}");
        }
        Ok(())
    }

    /// Each place as the theme states it, the start and the end changing
    /// sides from right to left, and none where it states none. Without the
    /// reader a message's text has no place to ask for.
    #[test]
    fn a_messages_text_stands_as_the_theme_aligns_it() {
        let of = |align, direction| {
            let mut context = ThemeContext::light();
            context.direction = direction;
            let mut r = Theme::preset(Preset::KdeBreeze).resolve(&context);
            r.message.label_align = align;
            message_label_align(&r)
        };
        for (align, ltr, rtl) in [
            (None, None, None),
            (
                Some(TitleAlign::Start),
                Some(Horizontal::Left),
                Some(Horizontal::Right),
            ),
            (
                Some(TitleAlign::Center),
                Some(Horizontal::Center),
                Some(Horizontal::Center),
            ),
            (
                Some(TitleAlign::End),
                Some(Horizontal::Right),
                Some(Horizontal::Left),
            ),
        ] {
            assert_eq!(of(align, Direction::Ltr), Ok(ltr), "{align:?}");
            assert_eq!(of(align, Direction::Rtl), Ok(rtl), "{align:?}");
        }
    }
}
