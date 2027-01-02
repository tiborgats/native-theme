//! The theme's panels as boxes round any content: [`status_bar`],
//! [`tool_bar`], [`card`] and [`dialog`], each the part's
//! [`part_box`] (its shadows, fill, stroke and corners) with the content
//! padded inside its stroke and in its text colour; [`tool_item`], an item
//! of a tool bar's row, and [`tool_separator`], the line between two
//! groups of them; [`dialog_middle`] and [`dialog_header`], a dialog
//! panel's place and its title's; and [`close_button`], a flat button with
//! the theme's close icon.

use iced_core::{Element, Padding, Theme, image, svg};
use iced_widget::container;
use native_theme::{PartStyle, ResolvedTheme, TextStyle, WidgetState};

use super::{Button, ButtonKind, Icon};
use crate::mapping::{dialog_content_padding, padding_inside, padding_with};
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

/// `content` on the bar `bar` as the theme states it, its lines and
/// corners too, the content inside each side's line and the padding, in
/// `text`'s colour.
///
/// # Errors
///
/// [`crate::Unmapped`] at `home`'s stroke where a side's width is not a
/// length of 0 or more, and as [`part_box`].
fn barred<'a, Message, Renderer>(
    bar: &PartStyle,
    home: (&'static str, &'static str),
    text: &TextStyle,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let (home, stroke) = home;
    let [top, right, bottom, left] = super::tab_bar::stroke_sides(bar, stroke)?;
    let beside = Padding {
        top,
        right,
        bottom,
        left,
    };
    let padded = container(content).padding(padding_with(bar, 0.0, Padding::ZERO));
    part_box(bar, home, Some(text), container(padded).padding(beside))
}

/// `content` in the theme's status bar: `status_bar.bar`'s box as the
/// theme states it (kde-breeze: its line along the top edge alone, B19),
/// in `status_bar.label`'s colour.
///
/// # Errors
///
/// [`crate::Unmapped`] where `status_bar.bar` states a value the painter
/// cannot draw ([`part_box`]) or a stroke side that is not a length of 0
/// or more.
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
        ("status_bar.bar", "status_bar.bar.stroke.width"),
        &r.status_bar.label,
        content,
    )
}

/// `content` in the theme's tool bar: `toolbar.bar(NONE)`'s box as the
/// theme states it (kde-breeze: its line along the bottom edge alone,
/// B21), in `toolbar.button_label(NONE)`'s colour.
///
/// Tool buttons ([`super::ButtonKind::Toolbar`]), each wrapped in a
/// [`tool_item`], stand as in KDE's tool bar, in one row or in rows nested
/// in it (a group at each end with a space between): the bar's row is as
/// high as its highest tool item, and every tool item is that high, as
/// Qt's tool bar gives its items one rect, its button at its own height
/// half the room left below the row's top; where the theme states
/// `toolbar.item_centring` `OddPixelBelow`, in whole pixels, the odd one
/// below it (K266: a text-only button 30 high at 8 down beside a 22 px icon
/// button 34 high at 6 down at 10 pt under kde-breeze, the bar 46; text
/// buttons alone 42; at 9 pt 29 at 8 down), else at the exact half, as
/// iced's row centres. An item not wrapped in a
/// [`tool_item`] does not count to the row's height and stands where its
/// row puts it. A line between the items ([`tool_separator`], or a
/// `rule::vertical`, whose height is `Fill` too) may stand in any of the rows, at the bar's row height,
/// so long as no row round it has its height set to `Length::Shrink`: a
/// row so set lays what fills its height, the rule or a row holding it, at
/// the height of its other items, none where it holds nothing else, so a
/// row holding the rule needs that height set too.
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
        ("toolbar.bar(NONE)", "toolbar.bar(NONE).stroke.width"),
        &r.toolbar.button_label(WidgetState::NONE),
        Element::new(tool::Exact(
            content.into(),
            matches!(
                r.toolbar.item_centring,
                Some(native_theme::WholePixelCentring::OddPixelBelow)
            ),
        )),
    )
}

/// `item` as an item of a [`tool_bar`]'s row: inside a [`tool_bar`], as
/// high as the bar's row, the height of its highest tool item, whatever row
/// in the bar holds it, `item` at its own height in it, half the room left
/// below the row's top; where the bar's theme states
/// `toolbar.item_centring` `OddPixelBelow`, in whole logical pixels and
/// the odd one below `item`, as Qt places a tool button in its tool bar's
/// row (K266: at 9 pt a text-only button 29 high at 8 down in the row of
/// 34, not 8.5; at 13.5 pt the 22 px icon button 34 high at 7 down in the
/// row of 37), else at the exact half. Its
/// height is `Length::Shrink`: the rows holding it need no height of their
/// own. Outside a [`tool_bar`] it is `item` as it is, at its own height,
/// where its row puts it. The room above and below `item` is no part of
/// it: a press there presses nothing. Every event, the pointer's look, the
/// operations and the overlays are `item`'s.
pub fn tool_item<'a, Message, Renderer>(
    item: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(tool::ToolItem(item.into()))
}

/// The line between two groups of items in a [`tool_bar`]'s row,
/// `toolbar.separator(NONE)`'s, `(DISABLED)`'s in a bar that is not
/// `enabled`: in its fill, its `min_size[0]` wide, in the room its margin
/// keeps on each side, the same side from right to left too (K342);
/// `separator.color` and `separator.thickness` where it states no fill or
/// no width, as a menu's separator. It fills its row's height, as
/// `rule::vertical` does, in a [`tool_bar`] that of the items beside it, and
/// takes no event. Narrower than a physical pixel it lies on one pixel, as
/// KDE draws it (K397).
///
/// # Errors
///
/// [`crate::Unmapped`] where `toolbar.separator` states a fill the painter
/// cannot draw (a layered fill with no fallback colour), or a margin that
/// is not a length of 0 or more.
pub fn tool_separator<'a, Message, Renderer>(
    r: &ResolvedTheme,
    enabled: bool,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Ok(Element::new(tool::ToolLine::of(r, enabled)?))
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
/// shadow K12) in `dialog.body`'s colour, padded as content with neither
/// header nor footer ([`crate::dialog_padding`]). The panel alone: where it stands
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
    let padding = dialog_content_padding(&r.dialog, [false, false], Padding::ZERO);
    part_box(
        &r.dialog.panel,
        "dialog.panel",
        Some(&r.dialog.body),
        container(content).padding(padding),
    )
}

/// `panel` in the middle of all the room it is given, half the room it
/// leaves in from each edge. Where `r` states Kirigami's placement of a
/// dialog in its window (`layout.overlay_dialog_placement`, kde-breeze's)
/// in whole logical pixels, the half rounded up (`Math.round((room − size)
/// / 2)`, kde-more.md K269, K412), where iced's centring stands it on the
/// half; else at the exact half, as iced centres. For a [`dialog`] panel of
/// the application's own over its window; [`super::Dialog`] places its
/// panel so itself.
pub fn dialog_middle<'a, Message, Renderer>(
    r: &ResolvedTheme,
    panel: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(placed::Placed {
        parts: vec![panel.into()],
        rule: placed::Rule::Middle {
            kirigami: matches!(
                r.layout.overlay_dialog_placement,
                Some(native_theme::OverlayDialogPlacement::RoundedHalfUp)
            ),
        },
    })
}

/// A dialog's header row across its width: `title` at its leading end and
/// `close` (a [`close_button`]) at its trailing one, from right to left
/// where `r`'s direction is, the title's room ending
/// `dialog.title_close_gap` (kde-breeze 4, K833), else `layout.widget_gap`,
/// before the button, as [`super::Dialog`] keeps them apart; as high as the
/// higher of the two, each centred down it. Where the theme states
/// Kirigami's title placement (`dialog.title_placement`, `RoundedHalfUp`)
/// the height is rounded up to a whole logical pixel and each part stands
/// on a whole one: the title with the odd pixel above it, as Kirigami's
/// beside its close button (kde-more.md K269: 25 high beside 34, 5 below
/// the row's top, not 4.5), the close button with it below; else each at
/// the exact half, as iced centres. [`super::Dialog`] lays its header so
/// itself.
pub fn dialog_header<'a, Message, Renderer>(
    r: &ResolvedTheme,
    title: impl Into<Element<'a, Message, Theme, Renderer>>,
    close: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(placed::Placed {
        parts: vec![title.into(), close.into()],
        rule: placed::Rule::Header {
            rtl: r.context.direction == native_theme::Direction::Rtl,
            gap: super::dialog::title_gap(r),
            half_up: super::dialog::title_half_up(r),
        },
    })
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
    let at_rest = crate::icons::named_icon_to_tint(r, "window-close-symbolic", size);
    let over = crate::icons::named_icon_to_svg_handle(r, "window-close", size);
    let (handle, over) = match (at_rest, over) {
        (Some(at_rest), Some(over)) => (at_rest, Some(Icon::in_own_colors(over))),
        _ => match crate::icons::role_icon_to_tint(r, IconRole::WindowClose, size) {
            Some(handle) => (handle, None),
            None => return Ok(None),
        },
    };
    let button = Button::icon_only(r, kind, Icon::in_text_color(handle))?;
    Ok(Some(button.over_icon(over)))
}

mod placed;
#[cfg(test)]
mod tests;
mod tool;

#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use tool::ToolLine;
