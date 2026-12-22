//! The theme's panels as boxes round any content: [`status_bar`],
//! [`tool_bar`], [`card`] and [`dialog`], each the part's
//! [`part_box`] (its shadows, fill, stroke and corners) with the content
//! padded inside its stroke and in its text colour; and [`close_button`],
//! a flat button with the theme's close icon.

use iced_core::{Element, Padding, Theme, image, svg};
use iced_widget::container;
use native_theme::{
    Corners, Paint, PartStyle, ResolvedTheme, Stroke, StrokeSide, TextStyle, WidgetState,
};

use super::{Button, ButtonKind, Icon};
use crate::mapping::{bottom_side, padding_inside, padding_with, top_side};
use crate::paint::part_box;
use crate::{IconRole, Mapped};

/// `content` on `part`'s box, padded by the part's padding inside its
/// stroke (none on a side the part states none), in `text`'s colour.
pub(super) fn boxed<'a, Message, Renderer>(
    part: &PartStyle,
    home: &'static str,
    text: Option<&TextStyle>,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let padded = container(content).padding(padding_inside(part, Padding::ZERO));
    part_box(part, home, text, padded)
}

/// The edge a bar across its window has a line on.
#[derive(Clone, Copy, Debug)]
enum Edge {
    Top,
    Bottom,
}

/// `bar` with the line it states on `edge` alone, across its whole width in
/// square corners, and that line's width: a frame round a bar is no
/// platform's (`styles::toolbar`).
fn with_edge(bar: &PartStyle, edge: Edge) -> (PartStyle, f32) {
    let stated = match edge {
        Edge::Top => top_side(&bar.stroke),
        Edge::Bottom => bottom_side(&bar.stroke),
    };
    let mut part = bar.clone();
    part.corners = Corners::default();
    let Stroke::Uniform {
        width,
        color,
        align,
    } = stated
    else {
        part.stroke = Stroke::None;
        return (part, 0.0);
    };
    let line = StrokeSide {
        width,
        paint: Paint::Solid(color),
    };
    let none = StrokeSide::default;
    part.stroke = match edge {
        Edge::Top => Stroke::sides(line, none(), none(), none(), align),
        Edge::Bottom => Stroke::sides(none(), none(), line, none(), align),
    };
    (part, width)
}

/// `content` on the bar `bar`, its line on `edge` alone and the content
/// beside that line, in `text`'s colour.
fn barred<'a, Message, Renderer>(
    bar: &PartStyle,
    edge: Edge,
    home: &'static str,
    text: &TextStyle,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let (part, line) = with_edge(bar, edge);
    let beside = match edge {
        Edge::Top => Padding::ZERO.top(line),
        Edge::Bottom => Padding::ZERO.bottom(line),
    };
    let padded = container(content).padding(padding_with(&part, 0.0, Padding::ZERO));
    part_box(&part, home, Some(text), container(padded).padding(beside))
}

/// `content` in the theme's status bar: `status_bar.bar`'s box with its
/// line along the top edge alone (KDE's, B19; a frame the theme states is
/// its top side), in `status_bar.label`'s colour.
///
/// # Errors
///
/// [`crate::Unmapped`] where `status_bar.bar` states a value the painter
/// cannot draw ([`part_box`]).
pub fn status_bar<'a, Message, Renderer>(
    r: &ResolvedTheme,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    barred(
        &r.status_bar.bar,
        Edge::Top,
        "status_bar.bar",
        &r.status_bar.label,
        content,
    )
}

/// `content` in the theme's tool bar: `toolbar.bar(NONE)`'s box with its
/// line along the bottom edge alone (KDE's, B21; a frame the theme states
/// is its bottom side), in `toolbar.button_label(NONE)`'s colour, as
/// `styles::toolbar` and `styles::toolbar_rule` draw the bar.
///
/// A row of tool buttons ([`super::ButtonKind::Toolbar`]) whose items are
/// centred down it (`Row::align_y(Center)`) stands as KDE's tool bar: a
/// text-only button beside a 22 px icon button keeps its own height,
/// centred, and the row is the higher one's (K266: 30 at 8 down beside 34
/// at 6 down at 10 pt under kde-breeze, the bar 46; text buttons alone 42).
/// Where the room left beside the lower one is odd, KDE puts the extra
/// pixel below it, where iced's row centres it half a pixel lower.
///
/// # Errors
///
/// [`crate::Unmapped`] where `toolbar.bar(NONE)` states a value the
/// painter cannot draw ([`part_box`]).
pub fn tool_bar<'a, Message, Renderer>(
    r: &ResolvedTheme,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    barred(
        &r.toolbar.bar(WidgetState::NONE),
        Edge::Bottom,
        "toolbar.bar(NONE)",
        &r.toolbar.button_label(WidgetState::NONE),
        content,
    )
}

/// `content` in the theme's card: `card.container(NONE)`'s box (KDE's
/// shadows K13, K14), its text the colour it inherits, as
/// `styles::container_card`. A `container(..).style(..)` keeps
/// `styles::container_card`, which has one shadow and one border.
///
/// # Errors
///
/// [`crate::Unmapped`] where `card.container(NONE)` states a value the
/// painter cannot draw ([`part_box`]).
pub fn card<'a, Message, Renderer>(
    r: &ResolvedTheme,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    boxed(
        &r.card.container(WidgetState::NONE),
        "card.container(NONE)",
        None,
        content,
    )
}

/// `content` in the theme's dialog panel: `dialog.panel`'s box (KDE's
/// shadow K12) in `dialog.body`'s colour. The panel alone: where it stands
/// and what holds it are the application's.
///
/// # Errors
///
/// [`crate::Unmapped`] where `dialog.panel` states a value the painter
/// cannot draw ([`part_box`]).
pub fn dialog<'a, Message, Renderer>(
    r: &ResolvedTheme,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    boxed(
        &r.dialog.panel,
        "dialog.panel",
        Some(&r.dialog.body),
        content,
    )
}

/// A flat button ([`ButtonKind::Flat`]) showing the theme's close icon,
/// sending `on_press`: for a card's or a dialog's head. Where the theme's
/// icon set is a freedesktop theme that has both, the icon is
/// `window-close-symbolic` in the label's colour at rest and `window-close`
/// in its own colours under the pointer and pressed, as Kirigami's dialog
/// shows it (kde-more.md K191); else `IconRole::WindowClose` in the label's
/// colour for each state. The icon is asked at
/// `button.icon(NONE; variant=Flat).size` where the theme states it, in the
/// display's pixels (that size times `r.context.display_scale`, which the
/// application sets as [`crate::window_scale_changes`] shows; times 1 where
/// it is unset), else at the icon's own size. `None` where the theme's icon set has no close
/// icon: another set's is never put in its place.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states the flat button in a form it
/// cannot draw ([`Button::icon_only`]), and
/// [`crate::Unmapped`]`("context.display_scale")` where the display's scale
/// takes the icon size out of the whole pixels 1 to 65535 an icon is looked
/// up at.
pub fn close_button<'a, Message, Renderer>(
    r: &ResolvedTheme,
    on_press: Message,
) -> Mapped<Option<Element<'a, Message, Theme, Renderer>>>
where
    Message: Clone + 'a,
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + 'a,
{
    let button = close_icon_button(r, ButtonKind::Flat)?;
    Ok(button.map(|button| button.on_press_maybe(Some(on_press)).into()))
}

/// The button of [`close_button`] as one of `kind`, still without its
/// message.
pub(super) fn close_icon_button<'a, Message, Renderer>(
    r: &ResolvedTheme,
    kind: ButtonKind,
) -> Mapped<Option<Button<'a, Message, Renderer>>>
where
    Message: Clone + 'a,
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + 'a,
{
    let size = crate::icons::on_display(r, kind.icon_size(r))?;
    let named = |name| crate::icons::named_icon_to_svg_handle(r, name, size);
    let (handle, over) = match (named("window-close-symbolic"), named("window-close")) {
        (Some(at_rest), Some(over)) => (at_rest, Some(Icon::in_own_colors(over))),
        _ => match crate::icons::role_icon_to_svg_handle(r, IconRole::WindowClose, size) {
            Some(handle) => (handle, None),
            None => return Ok(None),
        },
    };
    let button = Button::icon_only(r, kind, Icon::in_text_color(handle))?;
    Ok(Some(button.over_icon(over)))
}

#[cfg(test)]
mod tests;
