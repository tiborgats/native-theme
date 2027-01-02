//! An icon by its freedesktop name (design run 6, R10): the pictures a
//! platform names for a part of its own (a dialog's OK and Cancel, its close
//! button, a date picker's arrows) and native-theme has no
//! [`IconRole`] for.

use std::borrow::Cow;

use gpui::{
    AnyElement, App, ElementId, ImageSource, InteractiveElement as _, IntoElement as _, Pixels,
    Styled as _, Window, img, prelude::FluentBuilder as _,
};
use native_theme::icons::{IconProvider, IconRole, IconSet, message_symbol_name};
use native_theme::{ButtonQuery, Color, IconRenderingMode, IconStated, IconStyle, StatusKind};

use super::{BUTTON_ICON_SIZE, ButtonLook, ThemeSource};
use crate::ActiveNativeTheme as _;
use crate::icons::{OwnColours, into_image_source, themed_icon_data_in, themed_role_data_in};

/// The icon file a freedesktop theme calls by this name; no other set has
/// it, and no other icon is taken in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ByName(pub(super) &'static str);

impl IconProvider for ByName {
    fn icon_name(&self, set: IconSet) -> Option<&str> {
        (set == IconSet::Freedesktop).then_some(self.0)
    }

    fn icon_svg(&self, _: IconSet) -> Option<Cow<'static, [u8]>> {
        None
    }
}

/// The picture that lies on a message's icon of this kind, in the sets that
/// draw the icon of two ([`message_symbol_name`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SymbolOf(pub(super) StatusKind);

impl IconProvider for SymbolOf {
    fn icon_name(&self, set: IconSet) -> Option<&str> {
        message_symbol_name(self.0, set)
    }

    fn icon_svg(&self, _: IconSet) -> Option<Cow<'static, [u8]>> {
        None
    }
}

/// What [`named_icon`] draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Named {
    /// The file of this name.
    File(ByName),
    /// The role's icon of the theme's set.
    Role(IconRole),
    /// What lies on the icon of a message's kind.
    Symbol(SymbolOf),
}

/// A drawing kept from one frame to the next, and what it was loaded for:
/// the theme shown, the logical and the device size, and whether in its
/// greys and lightened.
#[derive(Default)]
struct Kept(Option<(Wanted, Option<ImageSource>)>);

#[derive(Clone, Copy, PartialEq)]
struct Wanted {
    icon: Named,
    theme: (u64, bool),
    logical: u32,
    device: u32,
    gray: bool,
    lightened: bool,
    colour: Option<Color>,
}

/// `icon` at `size` as the installed theme's set draws it, in the theme's
/// own colours ([`IconColors::from_theme`](native_theme::icons::IconColors::from_theme)),
/// a role by the first of its names the theme has: looked up at the logical size
/// and rasterized at the window's scale, once per theme and size. Those
/// colours are drawn as the part's icon states (`own`): in their greys, at
/// its opacity (kde-more.md K224). `None` without a theme and where the set
/// has no such icon.
pub(super) fn named_icon(
    icon: Named,
    size: Pixels,
    own: OwnColours,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    named_icon_in(icon, size, (own, None), window, cx)
}

/// The one colour the part's `icon` is drawn in, where it states that
/// (`IconRenderingMode::Monochrome`).
pub(super) fn one_colour(icon: &IconStyle) -> Option<Color> {
    let one = IconStated::RENDERING_MODE | IconStated::COLOR;
    (icon.stated.contains(one) && icon.rendering_mode == IconRenderingMode::Monochrome)
        .then_some(icon.color)
}

/// What a test lets stand in for the set's drawings, as Windows alone has
/// Segoe's: each icon asked for, its size, and how and in what colour it is
/// drawn, an empty box of that size in its place.
#[cfg(test)]
#[derive(Default)]
pub(super) struct StandIn(pub(super) Vec<(Named, Pixels, OwnColours, Option<Color>)>);

#[cfg(test)]
impl gpui::Global for StandIn {}

/// [`named_icon`], an icon that leaves its colour to the caller in `colour`,
/// else in the window's text's.
pub(super) fn named_icon_in(
    icon: Named,
    size: Pixels,
    (own, colour): (OwnColours, Option<Color>),
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let theme = cx.native_theme()?.shown(cx);
    let whole = |v: f32| v.ceil().max(1.0) as u32;
    let wanted = Wanted {
        icon,
        theme,
        logical: whole(f32::from(size)),
        device: whole(f32::from(size) * window.scale_factor()),
        gray: own.gray,
        lightened: own.lightened,
        colour,
    };
    let name = match icon {
        Named::File(file) => file.0,
        Named::Role(role) => role.name(),
        Named::Symbol(SymbolOf(_)) => "message-symbol",
    };
    #[cfg(test)]
    if cx.has_global::<StandIn>() {
        let asked = &mut cx.global_mut::<StandIn>().0;
        asked.push((icon, size, own, colour));
        let stand_in = gpui::div()
            .debug_selector(move || format!("native-icon-{name}"))
            .size(size);
        return Some(stand_in.into_any_element());
    }
    // One drawing kept for each way of drawing it, so a button's drawings at
    // rest, under the pointer and pressed are not loaded anew each frame.
    let drawn = u64::from(own.gray) | u64::from(own.lightened) << 1;
    let key = ElementId::from((ElementId::from(("native-named-icon", drawn)), name));
    let kept = window.use_keyed_state(key, cx, |_, _| Kept::default());
    let held = match &kept.read(cx).0 {
        Some((was, source)) if *was == wanted => Some(source.clone()),
        _ => None,
    };
    let source = match held {
        Some(source) => source,
        None => {
            let ThemeSource::Next(r) = ThemeSource::of(cx)?;
            let (at, colour) = (Some(wanted.logical), colour.or(r.colors.window.foreground));
            let source = match icon {
                Named::File(file) => themed_icon_data_in(r, &file, at, colour),
                Named::Role(role) => themed_role_data_in(r, role, at, colour),
                Named::Symbol(symbol) => themed_icon_data_in(r, &symbol, at, colour),
            }
            .and_then(|data| own.recoloured(data, wanted.device))
            .and_then(|data| into_image_source(data, None, Some(wanted.device)));
            kept.update(cx, |kept, _| kept.0 = Some((wanted, source.clone())));
            source
        }
    };
    source.map(|source| {
        img(source)
            .debug_selector(move || format!("native-icon-{name}"))
            .size(size)
            .when_some(own.opacity, |icon, opacity| icon.opacity(opacity))
            .into_any_element()
    })
}

/// The size of a button's icon, a toolbar's or another's.
pub(super) fn icon_size(toolbar: bool, window: &Window, cx: &App) -> Pixels {
    ThemeSource::of(cx)
        .and_then(|t| t.look(|r| ButtonLook::of(r, ButtonQuery::default(), toolbar)))
        .and_then(|look| look.icon_size)
        .unwrap_or_else(|| BUTTON_ICON_SIZE.to_pixels(window.rem_size()))
}

/// Whether a named icon on a button of `query`, a toolbar's or another's, is
/// drawn in its greys or lightened: the opacity the [`Button`](super::Button)
/// gives what it shows itself.
pub(super) fn on_a_button(query: ButtonQuery, toolbar: bool, cx: &App) -> OwnColours {
    let Some(ThemeSource::Next(r)) = ThemeSource::of(cx) else {
        return OwnColours::default();
    };
    let icon = if toolbar {
        r.toolbar.button_icon(query.state)
    } else {
        r.button.icon(query)
    };
    OwnColours {
        opacity: None,
        ..OwnColours::of(&icon)
    }
}
