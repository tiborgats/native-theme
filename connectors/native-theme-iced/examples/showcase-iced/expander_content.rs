//! The box of an open expander's content (`expander.content`): the crate has
//! no expander, so the application draws it under the header.

use iced::border::Radius;
use iced::widget::{container, text};
use iced::{Background, Border, Element, Fill, Padding};
use native_theme::{ResolvedTheme, WidgetState};
use native_theme_iced::{Unmapped, fill_of, padding_of, styles};

/// Whether the theme states anything of the box; else nothing is drawn there.
pub fn is_stated(r: &ResolvedTheme) -> bool {
    !r.expander.content(WidgetState::NONE).stated.is_empty()
}

/// `body` in the box, from the header's foot to the frame's inside: its
/// fill, with the frame's lower corners less its line, and its padding,
/// `indent` at the left and none at the other sides where unstated. A line
/// naming the value the crate does not map in its place where there is one.
pub fn view<'a, Message: 'a>(
    r: &ResolvedTheme,
    body: Element<'a, Message>,
    indent: f32,
) -> Element<'a, Message> {
    let content = r.expander.content(WidgetState::NONE);
    let [top, right, bottom, left] = padding_of(&content);
    let padding = Padding {
        top: top.unwrap_or_default(),
        right: right.unwrap_or_default(),
        bottom: bottom.unwrap_or_default(),
        left: left.unwrap_or(indent),
    };
    let drawn = || -> Result<_, Unmapped> {
        let fill = fill_of(&content, "expander.content(NONE).fill")?;
        Ok((fill, styles::expander_frame(r)?))
    };
    let (fill, frame) = match drawn() {
        Ok(drawn) => drawn,
        Err(unmapped) => return text(format!("Expander: {unmapped}")).into(),
    };
    let style = move |theme: &iced::Theme| {
        let frame = frame(theme).border;
        let inside = |radius: f32| (radius - frame.width).max(0.0);
        container::Style {
            background: fill.map(Background::Color),
            border: Border {
                radius: Radius {
                    bottom_right: inside(frame.radius.bottom_right),
                    bottom_left: inside(frame.radius.bottom_left),
                    ..Radius::default()
                },
                ..Border::default()
            },
            ..container::Style::default()
        }
    };
    container(body)
        .padding(padding)
        .width(Fill)
        .style(style)
        .into()
}
