//! An icon by its freedesktop name (design run 6, R10): the pictures a
//! platform names for a part of its own (a dialog's OK and Cancel, its close
//! button, a date picker's arrows) and native-theme has no
//! [`IconRole`] for.

use std::borrow::Cow;

use gpui::{
    AnyElement, App, ElementId, ImageSource, InteractiveElement as _, IntoElement as _, Pixels,
    Styled as _, Window, img,
};
use native_theme::icons::{
    IconColors, IconProvider, IconRole, IconSet, load_custom_icon_with_scheme,
};
use native_theme::{ButtonQuery, ResolvedTheme};

use super::{BUTTON_ICON_SIZE, ButtonLook, ThemeSource};
use crate::ActiveNativeTheme as _;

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

/// What [`named_icon`] draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Named {
    /// The file of this name.
    File(ByName),
    /// The role's icon of the theme's set.
    Role(IconRole),
}

/// A drawing kept from one frame to the next, and what it was loaded for:
/// the theme shown, the logical and the device size.
#[derive(Default)]
struct Kept(Option<(Wanted, Option<ImageSource>)>);

#[derive(Clone, Copy, PartialEq)]
struct Wanted {
    icon: Named,
    theme: (u64, bool),
    logical: u32,
    device: u32,
}

/// `icon` at `size` as the installed theme's set draws it, in the theme's
/// own colours ([`IconColors::from_theme`]): looked up at the logical size
/// and rasterized at the window's scale, once per theme and size. `None`
/// without a theme and where the set has no such icon.
pub(super) fn named_icon(
    icon: Named,
    size: Pixels,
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
    };
    let name = match icon {
        Named::File(file) => file.0,
        Named::Role(role) => role.name(),
    };
    let key = ElementId::from((ElementId::from("native-named-icon"), name));
    let kept = window.use_keyed_state(key, cx, |_, _| Kept::default());
    let held = match &kept.read(cx).0 {
        Some((was, source)) if *was == wanted => Some(source.clone()),
        _ => None,
    };
    let source = match held {
        Some(source) => source,
        None => {
            let ThemeSource::Next(r) = ThemeSource::of(cx)?;
            let source = match icon {
                Named::File(file) => load(r, &file, &wanted),
                Named::Role(role) => load(r, &role, &wanted),
            };
            kept.update(cx, |kept, _| kept.0 = Some((wanted, source.clone())));
            source
        }
    };
    source.map(|source| {
        img(source)
            .debug_selector(move || format!("native-icon-{name}"))
            .size(size)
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

/// The drawing of `icon` in `r`'s icon set and theme.
fn load(r: &ResolvedTheme, icon: &impl IconProvider, wanted: &Wanted) -> Option<ImageSource> {
    let data = load_custom_icon_with_scheme(
        icon,
        r.icons.set,
        r.icons.theme.as_deref(),
        Some(IconColors::from_theme(r)),
        r.colors.window.foreground,
        Some(wanted.logical),
    )?;
    crate::icons::into_image_source(data, None, Some(wanted.device))
}
