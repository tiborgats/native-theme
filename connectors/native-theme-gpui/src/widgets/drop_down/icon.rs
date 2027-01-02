//! The leading icon of a row of an open drop-down's list: its look, from
//! `combo_box.item_icon` and, for what that leaves unstated, the list's.

use gpui::{
    AnyElement, App, Hsla, InteractiveElement as _, IntoElement as _, ParentElement as _, Pixels,
    Rems, Styled as _, Window, div, prelude::FluentBuilder as _, px, rems,
};
use native_theme::{IconStated, IconStyle, ListQuery, ResolvedTheme, TextStyle, WidgetState};

use super::super::dim::Dim;
use super::super::{
    BUTTON_ICON_SIZE, ButtonIcon, at_opacity, item_icon_opacity, item_own_colours, length,
};

/// The space between an icon and a row's text where the theme states none:
/// gpui-component's row's, `gap_x_1` (`searchable_list/item.rs`).
const GAP: Rems = rems(0.25);

/// Whether `r` states anything of a row's icon for the drop-down itself:
/// its style in a row's states, the room it adds or its distance from the
/// text. Where it does not, the icon is a list row's.
pub(super) fn stated(r: &ResolvedTheme) -> bool {
    let c = &r.combo_box;
    c.item_icon_text_gap.is_some()
        || c.item_icon_room.is_some()
        || [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::SELECTED,
            WidgetState::DISABLED,
        ]
        .into_iter()
        .any(|state| !c.item_icon(state).stated.is_empty())
}

/// The icon's style at a row's `state`: `combo_box.item_icon`'s, each
/// property it does not state `list.item_icon`'s at the same flags, the size
/// `list.icon_size`.
pub(super) fn style(r: &ResolvedTheme, state: WidgetState) -> IconStyle {
    let own = r.combo_box.item_icon(state);
    let mut icon = r.list.item_icon(ListQuery::new(state));
    if let Some(size) = r.list.icon_size {
        icon.size = size;
        icon.stated |= IconStated::SIZE;
    }
    let has = |bit| own.stated.contains(bit);
    if has(IconStated::SIZE) {
        icon.size = own.size;
    }
    if has(IconStated::COLOR) {
        icon.color = own.color;
    }
    if has(IconStated::OPACITY) {
        icon.opacity = own.opacity;
    }
    if has(IconStated::WEIGHT) {
        icon.weight = own.weight;
    }
    if has(IconStated::RENDERING_MODE) {
        icon.rendering_mode = own.rendering_mode;
    }
    if has(IconStated::STROKE_WIDTH) {
        icon.stroke_width = own.stroke_width;
    }
    if has(IconStated::BLEND_MODE) {
        icon.blend_mode = own.blend_mode;
    }
    if has(IconStated::FADES) {
        icon.fades = own.fades;
    }
    icon.stated |= own.stated;
    icon.from_state = icon.from_state.difference(own.stated) | own.from_state;
    icon
}

/// The icon's side, `rem` the window's: the theme's, else gpui-component's
/// medium icon's.
fn side(r: &ResolvedTheme, rem: Pixels) -> Pixels {
    let icon = style(r, WidgetState::NONE);
    icon.stated
        .contains(IconStated::SIZE)
        .then(|| length(icon.size))
        .flatten()
        .unwrap_or_else(|| BUTTON_ICON_SIZE.to_pixels(rem))
}

/// The height of the content of a row with an icon whose text's line is
/// `line` high: the larger of the two and `combo_box.item_icon_room`.
pub(super) fn content_height(r: &ResolvedTheme, line: Pixels, rem: Pixels) -> Pixels {
    let room = r.combo_box.item_icon_room.and_then(length);
    px(f32::from(line.max(side(r, rem))) + f32::from(room.unwrap_or_default()))
}

/// What the row's icon stands in.
pub(super) struct Place<F> {
    /// The row's state.
    pub(super) state: WidgetState,
    /// What dims what stands on the row.
    pub(super) dim: Dim,
    /// The row's text style in a state.
    pub(super) label: F,
    /// The opacity the row's text is dimmed by ([`super::item_opacity`]).
    pub(super) opacity: Option<f32>,
    /// The row's text colour.
    pub(super) text: Hsla,
    /// The height of the text's line.
    pub(super) line: Pixels,
}

/// `icon` before the text of a row, its box as high as the row's content
/// ([`content_height`]) and the icon in its middle, the theme's gap between
/// it and the text. One of a single colour that the theme gives none is
/// drawn in the row's text colour.
pub(super) fn element(
    icon: ButtonIcon,
    r: &ResolvedTheme,
    place: Place<impl Fn(WidgetState) -> TextStyle>,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let Place {
        state,
        dim,
        label,
        opacity,
        text,
        line,
    } = place;
    let rem = window.rem_size();
    let look = dim.mark(state, |s| style(r, s), &label);
    let faded = item_icon_opacity(opacity, |s| style(r, s));
    let own = item_own_colours(r, opacity, state, |s| style(r, s));
    let painted = if look.stated.contains(IconStated::COLOR) {
        crate::icon_color(&look)
    } else {
        crate::at_icon_opacity(&look, text)
    };
    let enabled = crate::text_color_of(&label(state.difference(WidgetState::DISABLED)));
    let ink = icon.ink(
        (own, dim),
        dim.inside(faded, painted),
        &look,
        enabled.unwrap_or(text),
    );
    let gap = r
        .combo_box
        .item_icon_text_gap
        .or(r.list.icon_text_gap)
        .and_then(length)
        .unwrap_or_else(|| GAP.to_pixels(rem));
    let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
    let chosen = state.contains(WidgetState::SELECTED) && !state.contains(WidgetState::DISABLED);
    at_opacity(div(), faded)
        .debug_selector(|| "native-drop-row-icon".into())
        .flex()
        .flex_none()
        .items_center()
        .h(content_height(r, line, rem))
        .map(|icon| if rtl { icon.ml(gap) } else { icon.mr(gap) })
        .text_color(ink)
        .child(icon.drawn_as(side(r, rem), own, chosen))
        .into_any_element()
}
