//! The theme's panels as boxes round any content: [`popover`],
//! [`status_bar`], [`tool_bar`], [`card`] and [`dialog`], each the part's
//! [`part_box`] (its shadows, fill, stroke and corners) with the content
//! padded inside its stroke and in its text colour; and [`close_button`],
//! a flat button with the theme's close icon.

use iced_core::{Element, Padding, Theme, svg};
use iced_widget::container;
use native_theme::{IconStated, PartStyle, ResolvedTheme, TextStyle, WidgetState};

use super::{Button, ButtonKind, Icon};
use crate::mapping::padding_inside;
use crate::paint::part_box;
use crate::styles::flat;
use crate::{IconRole, Mapped};

/// `content` on `part`'s box, padded by the part's padding inside its
/// stroke (none on a side the part states none), in `text`'s colour.
fn boxed<'a, Message, Renderer>(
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

/// `content` in the theme's popover: `popover.panel`'s box (KDE's panel
/// shadow K11) in `popover.text`'s colour.
///
/// # Errors
///
/// [`crate::Unmapped`] where `popover.panel` states a value the painter
/// cannot draw ([`part_box`]).
pub fn popover<'a, Message, Renderer>(
    r: &ResolvedTheme,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    boxed(
        &r.popover.panel,
        "popover.panel",
        Some(&r.popover.text),
        content,
    )
}

/// `content` in the theme's status bar: `status_bar.bar`'s box, KDE's
/// line along its top edge alone (B19), in `status_bar.label`'s colour.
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
    boxed(
        &r.status_bar.bar,
        "status_bar.bar",
        Some(&r.status_bar.label),
        content,
    )
}

/// `content` in the theme's tool bar: `toolbar.bar(NONE)`'s box in
/// `toolbar.button_label(NONE)`'s colour, as `styles::toolbar` draws the
/// bar.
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
    boxed(
        &r.toolbar.bar(WidgetState::NONE),
        "toolbar.bar(NONE)",
        Some(&r.toolbar.button_label(WidgetState::NONE)),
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

/// A flat button ([`ButtonKind::Flat`]) showing the theme's close icon
/// (`IconRole::WindowClose`) in its label's colour for each state, sending
/// `on_press`: for a card's or a dialog's head. The icon is asked at
/// `button.icon(NONE; variant=Flat).size` where the theme states it, else
/// at the icon's own size. `None` where the theme's icon set has no close
/// icon: another set's is never put in its place.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states the flat button in a form it
/// cannot draw ([`Button::icon_only`]).
pub fn close_button<'a, Message, Renderer>(
    r: &ResolvedTheme,
    on_press: Message,
) -> Mapped<Option<Element<'a, Message, Theme, Renderer>>>
where
    Message: Clone + 'a,
    Renderer: svg::Renderer + 'a,
{
    let icon = r.button.icon(flat(WidgetState::NONE));
    let size = icon
        .stated
        .contains(IconStated::SIZE)
        .then(|| icon.size.round())
        .filter(|size| size.is_finite() && *size >= 1.0 && *size <= f32::from(u16::MAX))
        .map(|size| size as u32);
    let Some(handle) = crate::icons::role_icon_to_svg_handle(r, IconRole::WindowClose, size) else {
        return Ok(None);
    };
    let button = Button::icon_only(r, ButtonKind::Flat, Icon::in_text_color(handle))?
        .on_press_maybe(Some(on_press));
    Ok(Some(button.into()))
}

#[cfg(test)]
mod tests;
