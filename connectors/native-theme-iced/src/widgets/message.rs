//! [`message_label_align`]: where a message's text stands.

use iced_core::alignment::Horizontal;
use native_theme::{Direction, ResolvedTheme, TitleAlign};

use crate::{Mapped, Unmapped};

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
    use native_theme::{Preset, Theme, ThemeContext};

    use super::*;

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
