//! Icon conversion helpers for iced.
//!
//! Converts [`native_theme::icons::IconData`] variants into iced-compatible handles.
//! Since iced separates raster images (`iced::widget::Image`) from SVG
//! images (`iced::widget::Svg`), this module provides separate conversion
//! functions for each variant.
//!
//! An icon by its role, in the theme's icon set and text colour: an
//! `IconRole` is an `IconProvider`, so [`custom_icon_to_svg_handle`] and
//! [`custom_icon_to_image_handle`] load it from the set the theme names and
//! colour it:
//!
//! ```no_run
//! # #[cfg(feature = "widgets")]
//! # {
//! use iced::Element;
//! use iced::widget::image;
//! use native_theme_iced::icons::{custom_icon_to_image_handle, custom_icon_to_svg_handle};
//! use native_theme_iced::native_theme::ResolvedTheme;
//! use native_theme_iced::native_theme::icons::IconRole;
//! use native_theme_iced::widgets::own_colors_icon;
//! use native_theme_iced::{icon_sizes, to_color};
//!
//! # fn f(resolved: &ResolvedTheme) {
//! let (set, icon_theme) = (resolved.icons.set, resolved.icons.theme.as_deref());
//! let (Some(fg), Some(size)) = (resolved.colors.window.foreground, icon_sizes(resolved).toolbar)
//! else {
//!     return;
//! };
//! let colour = Some(to_color(fg));
//! let role = IconRole::ActionCopy;
//! let icon: Option<Element<'_, ()>> =
//!     match custom_icon_to_svg_handle(&role, set, icon_theme, colour, None) {
//!         Some(h) => Some(own_colors_icon(h, Some(size))),
//!         None => custom_icon_to_image_handle(&role, set, icon_theme, colour, None)
//!             .map(|h| image(h).width(size).height(size).into()),
//!     };
//! # }
//! # }
//! ```

use std::borrow::Cow;

use native_theme::ResolvedTheme;
#[cfg(feature = "widgets")]
use native_theme::icons::FreedesktopLoader;
use native_theme::icons::IconSet;
use native_theme::icons::{
    AnimatedIcon, IconColors, IconData, IconProvider, IconRole, RgbaData, colorize_monochrome_svg,
    fill_current_color, load_custom_icon_in, load_custom_icon_with_scheme,
};

/// Converted animation frames with timing metadata.
///
/// Returned by [`animated_frames_to_svg_handles`] and
/// [`animated_frames_to_svg_handles_for`]. Contains the
/// SVG handles and the per-frame duration needed to drive playback.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct AnimatedSvgHandles {
    /// SVG handles ready for iced rendering.
    pub handles: Vec<iced_core::svg::Handle>,
    /// Duration of each frame in milliseconds, non-zero as the icon data's
    /// is ([`AnimatedIcon::frame_duration_ms`]).
    pub frame_duration_ms: std::num::NonZeroU32,
}

/// Converts RGBA [`IconData`] to an iced [`iced_core::image::Handle`].
///
/// Returns `Some(Handle)` for [`IconData::Rgba`] data, or `None` for
/// [`IconData::Svg`]. SVG icons should use [`to_svg_handle()`] and
/// `iced::widget::Svg` instead.
#[must_use]
pub fn to_image_handle(data: &IconData) -> Option<iced_core::image::Handle> {
    match data {
        IconData::Rgba(rgba) => Some(image_handle(rgba.clone())),
        _ => None,
    }
}

/// Converts SVG [`IconData`] to an iced [`iced_core::svg::Handle`].
///
/// Returns `Some(Handle)` for [`IconData::Svg`] data, or `None` for
/// [`IconData::Rgba`]. When `color` is `Some`, colorizes the SVG for
/// monochrome icon sets (Material, Lucide) through
/// [`colorize_monochrome_svg`], a translucent colour's alpha with it: draw
/// the handle as it is (`widgets::own_colors_icon`), not tinted or faded by
/// that alpha again. Pass `None` for multi-color system icons to
/// preserve their native palette.
#[must_use]
pub fn to_svg_handle(
    data: &IconData,
    color: Option<iced_core::Color>,
) -> Option<iced_core::svg::Handle> {
    match data {
        IconData::Svg(svg) => Some(svg_handle(Cow::Borrowed(svg), color)),
        _ => None,
    }
}

/// Load a custom RGBA icon from an [`IconProvider`] and convert to an iced image handle.
///
/// Returns `None` if the provider has no icon for the given set, or if the loaded
/// icon is SVG (use [`custom_icon_to_svg_handle()`] for SVG icons). The icon is
/// loaded through [`load_custom_icon_in`] in `color`: an SF Symbol or a Segoe glyph
/// arrives as RGBA in that colour instead of its fixed black or white.
///
/// A freedesktop icon is looked up in `icon_theme`, the system's icon theme
/// where it is `None`: pass the resolved theme's `icons.theme`,
/// so the icon comes from the icon theme the role icons and the `Spinner`
/// beside it come from. `size` is the size the
/// system set's loader draws or looks the icon up at, clamped to
/// `1..=`[`MAX_ICON_SIZE`](native_theme::icons::MAX_ICON_SIZE); `None` keeps
/// each loader's default (see [`load_custom_icon_in`]).
#[must_use]
pub fn custom_icon_to_image_handle(
    provider: &(impl IconProvider + ?Sized),
    icon_set: native_theme::icons::IconSet,
    icon_theme: Option<&str>,
    color: Option<iced_core::Color>,
    size: Option<u32>,
) -> Option<iced_core::image::Handle> {
    into_image_handle(load_custom_icon_in(
        provider,
        icon_set,
        icon_theme,
        color.map(to_rgba),
        size,
    )?)
}

/// Load a custom SVG icon from an [`IconProvider`] and convert to an iced SVG handle.
///
/// Returns `None` if the provider has no icon for the given set, or if the loaded
/// icon is RGBA. The icon is loaded through [`load_custom_icon_in`], which colours
/// each set its own way: a Material or Lucide icon, or the provider's own SVG,
/// through the monochrome colouriser, a freedesktop icon only where its
/// foreground is left to the caller (a symbolic icon's placeholders, a
/// `currentColor` the icon sets no `color` for), so a full-colour one keeps
/// its own palette and one whose stylesheet sets its colour keeps that.
///
/// `icon_theme` and `size` are [`custom_icon_to_image_handle()`]'s: the icon
/// theme a freedesktop icon is looked up in, and the size it is looked up at,
/// at most [`MAX_ICON_SIZE`](native_theme::icons::MAX_ICON_SIZE).
#[must_use]
pub fn custom_icon_to_svg_handle(
    provider: &(impl IconProvider + ?Sized),
    icon_set: native_theme::icons::IconSet,
    icon_theme: Option<&str>,
    color: Option<iced_core::Color>,
    size: Option<u32>,
) -> Option<iced_core::svg::Handle> {
    into_svg_handle(
        load_custom_icon_in(provider, icon_set, icon_theme, color.map(to_rgba), size)?,
        None,
    )
}

/// The icon of `role` in the theme `r`, as an iced SVG handle: from the
/// icon set and the icon theme it names (`icons.set`, `icons.theme`), in its
/// window text colour (`colors.window.foreground`), as
/// [`themed_icon_to_svg_handle`] loads it.
/// `None` where the set has no SVG icon for the role, as
/// [`custom_icon_to_svg_handle`] gives it.
///
/// `size` is the size a system set's loader looks the icon up or draws it
/// at, clamped to `1..=`[`MAX_ICON_SIZE`](native_theme::icons::MAX_ICON_SIZE);
/// `None` keeps each loader's default.
#[must_use]
pub fn role_icon_to_svg_handle(
    r: &ResolvedTheme,
    role: IconRole,
    size: Option<u32>,
) -> Option<iced_core::svg::Handle> {
    themed_icon_to_svg_handle(r, &role, size)
}

/// [`role_icon_to_svg_handle`] for any [`IconProvider`]: its icon in the
/// theme `r`'s icon set and icon theme, in its window text colour, as
/// [`custom_icon_to_svg_handle`] loads it for them. The handle is made from
/// the icon's bytes, which iced's cache keys it by, so an icon in other
/// colours is another handle.
///
/// The theme's colours for the classes of a freedesktop icon's
/// `current-color-scheme` style sheet ([`IconColors::from_theme`]), with
/// which KDE recolours Breeze's icons in the user's colour scheme, are
/// handed to the one place the icon is loaded (`ThemedLoad::load`), where
/// they colour an icon of a theme that follows the colour scheme.
#[must_use]
pub fn themed_icon_to_svg_handle(
    r: &ResolvedTheme,
    provider: &(impl IconProvider + ?Sized),
    size: Option<u32>,
) -> Option<iced_core::svg::Handle> {
    into_svg_handle(ThemedLoad::of(r, size).load(provider)?, None)
}

/// The icon `name` of a freedesktop theme, for which no [`IconRole`]
/// stands, as [`themed_icon_to_svg_handle`] loads one; `None` in every other
/// icon set, and where the theme has no such icon. A name alone is the plain
/// icon's, which the loader comes to after the symbolic one.
#[cfg(feature = "widgets")]
pub(crate) fn named_icon_to_svg_handle(
    r: &ResolvedTheme,
    name: &str,
    size: Option<u32>,
) -> Option<iced_core::svg::Handle> {
    named_handle(&ThemedLoad::of(r, size), name)
}

/// [`named_icon_to_svg_handle`] for an icon drawn in one colour
/// ([`crate::widgets::Icon::in_text_color`]): made opaque, as that colour
/// brings its own alpha.
#[cfg(feature = "widgets")]
pub(crate) fn named_icon_to_tint(
    r: &ResolvedTheme,
    name: &str,
    size: Option<u32>,
) -> Option<iced_core::svg::Handle> {
    named_handle(&ThemedLoad::of(r, size).opaque(), name)
}

/// [`role_icon_to_svg_handle`] for an icon drawn in one colour, made opaque
/// as [`named_icon_to_tint`]'s.
#[cfg(feature = "widgets")]
pub(crate) fn role_icon_to_tint(
    r: &ResolvedTheme,
    role: IconRole,
    size: Option<u32>,
) -> Option<iced_core::svg::Handle> {
    into_svg_handle(ThemedLoad::of(r, size).opaque().load(&role)?, None)
}

/// `provider`'s icon as [`themed_icon_to_svg_handle`] loads it for the theme
/// `r`, pixels as well as an SVG, for a part that draws it in `color` alone:
/// what its loader colours is in that, opaque, as the part draws it at the
/// colour's alpha.
#[cfg(feature = "widgets")]
pub(crate) fn icon_painted(
    r: &ResolvedTheme,
    provider: &(impl IconProvider + ?Sized),
    color: Option<iced_core::Color>,
    size: Option<u32>,
) -> Option<IconData> {
    let load = ThemedLoad::of(r, size);
    let load = match color {
        Some(color) => ThemedLoad {
            color: Some(to_rgba(color)),
            ..load
        }
        .opaque(),
        None => load,
    };
    load.load(provider)
}

/// The handle of the freedesktop icon `name` of `load`, for
/// [`named_icon_to_svg_handle`] and [`named_icon_to_tint`].
#[cfg(feature = "widgets")]
fn named_handle(load: &ThemedLoad<'_>, name: &str) -> Option<iced_core::svg::Handle> {
    if load.set != IconSet::Freedesktop {
        return None;
    }
    let symbolic = if name.ends_with("-symbolic") {
        None
    } else {
        load.freedesktop(&format!("{name}-symbolic")).load()
    };
    let icon = (load.freedesktop(name)).load_where(|icon| Some(icon) != symbolic.as_ref())?;
    let icon = match (icon, load.color) {
        (IconData::Svg(svg), Some(color)) => {
            IconData::Svg(Cow::Owned(fill_current_color(&svg, color).into_owned()))
        }
        (icon, _) => icon,
    };
    into_svg_handle(icon, None)
}

/// The size an icon is asked at on a part that states `icon`, its own where
/// the part states none a loader takes.
#[cfg(feature = "widgets")]
pub(crate) fn asked_size(icon: &native_theme::IconStyle) -> Option<u32> {
    icon.stated
        .contains(native_theme::IconStated::SIZE)
        .then(|| icon.size.round())
        .filter(|size| size.is_finite() && *size >= 1.0 && *size <= f32::from(u16::MAX))
        .map(|size| size as u32)
}

/// The size an icon `size` logical pixels large is looked up at in the
/// theme `r`: its physical pixels on the display `r` is resolved for
/// (`context.display_scale`), so that a system set's drawing for them is
/// shown, not another one scaled; where `r` tells no scale, at scale 1, as
/// [`crate::window_scale`] draws a window without one. `None`, the loader's
/// own, where `size` is.
///
/// # Errors
///
/// [`crate::Unmapped`]`("context.display_scale")` where the scale takes
/// `size` out of the whole pixels 1 to 65535 an icon is looked up at.
#[cfg(feature = "widgets")]
pub(crate) fn on_display(r: &ResolvedTheme, size: Option<u32>) -> crate::Mapped<Option<u32>> {
    let (Some(scale), Some(size)) = (r.context.display_scale, size) else {
        return Ok(size);
    };
    let scaled = (f64::from(size) * f64::from(scale)).round();
    if scaled.is_finite() && (1.0..=f64::from(u16::MAX)).contains(&scaled) {
        Ok(Some(scaled as u32))
    } else {
        Err(crate::Unmapped("context.display_scale"))
    }
}

/// The icon of `role` as [`role_icon_to_svg_handle`] loads it in the theme
/// `r`, from the icon set `set` and the icon theme `icon_theme` in place of
/// the theme's own, as the loader gives it.
#[cfg(feature = "spinner")]
pub(crate) fn role_icon_in(
    r: &ResolvedTheme,
    set: IconSet,
    icon_theme: Option<&str>,
    role: IconRole,
    size: Option<u32>,
) -> Option<IconData> {
    ThemedLoad {
        set,
        icon_theme,
        ..ThemedLoad::of(r, size)
    }
    .load(&role)
}

/// What an icon is loaded with in a theme: its icon set and icon theme, its
/// window text colour, and its colours for a style sheet's classes.
#[derive(Debug, PartialEq)]
struct ThemedLoad<'a> {
    set: IconSet,
    icon_theme: Option<&'a str>,
    color: Option<native_theme::Color>,
    colours: IconColors,
    size: Option<u32>,
}

impl<'a> ThemedLoad<'a> {
    /// The theme `r`'s: `icons.set`, `icons.theme`,
    /// `colors.window.foreground` and [`IconColors::from_theme`], at `size`.
    fn of(r: &'a ResolvedTheme, size: Option<u32>) -> Self {
        Self {
            set: r.icons.set,
            icon_theme: r.icons.theme.as_deref(),
            color: r.colors.window.foreground,
            colours: IconColors::from_theme(r),
            size,
        }
    }

    /// This load with its text colour opaque.
    #[cfg(feature = "widgets")]
    fn opaque(self) -> Self {
        Self {
            color: self.color.map(|c| native_theme::Color { a: 1.0, ..c }),
            ..self
        }
    }

    /// `provider`'s icon, loaded as [`load_custom_icon_with_scheme`] loads
    /// it: a freedesktop icon's style sheet in `colours`.
    fn load(&self, provider: &(impl IconProvider + ?Sized)) -> Option<IconData> {
        load_custom_icon_with_scheme(
            provider,
            self.set,
            self.icon_theme,
            Some(self.colours),
            self.color,
            self.size,
        )
    }

    /// The loader of the freedesktop icon `name`, its style sheet in
    /// `colours`.
    #[cfg(feature = "widgets")]
    fn freedesktop<'n>(&self, name: &'n str) -> FreedesktopLoader<'n>
    where
        'a: 'n,
    {
        let loader = FreedesktopLoader::new(name)
            .color_opt(self.color)
            .scheme_colors(self.colours);
        let loader = match self.size {
            Some(size) => loader.size(size),
            None => loader,
        };
        match self.icon_theme {
            Some(theme) => loader.theme(theme),
            None => loader,
        }
    }
}

/// Convert all frames of an [`AnimatedIcon::Frames`] to iced SVG handles.
///
/// Returns `Some(AnimatedSvgHandles)` when the icon is the `Frames` variant
/// and at least one frame is SVG. Returns `None` for `Transform` variants,
/// empty frame sets, or if all frames are RGBA.
///
/// Only SVG frames are included. RGBA frames are silently excluded because
/// iced's `Svg` widget cannot render raster data. The returned animation may
/// have fewer frames than the input, causing it to play faster. If all frames
/// are non-SVG, returns `None`.
///
/// When `color` is `Some`, every SVG frame goes through the monochrome
/// colouriser, as in [`to_svg_handle()`]: the colour is for a monochrome
/// bundled set's frames (Material, Lucide). Pass `None` for a system set's
/// frames, which this colouriser would repaint over the theme's own colours,
/// or colour them per set with [`animated_frames_to_svg_handles_for()`]: a
/// freedesktop indicator needs its set to be coloured as the theme colours
/// it.
///
/// **Call this once and cache the result.** Do not call on every frame tick.
/// Index into the cached `handles` using an `iced::time::every()` subscription
/// that increments a frame counter.
///
/// Callers should check [`native_theme::detect::prefers_reduced_motion()`] and fall
/// back to [`AnimatedIcon::first_frame()`] for a static display when the user
/// has requested reduced motion.
///
/// # Examples
///
/// ```no_run
/// use native_theme_iced::icons::animated_frames_to_svg_handles;
/// use native_theme_iced::native_theme::icons::MaterialLoader;
/// use native_theme_iced::native_theme::{Preset, Theme, ThemeContext};
///
/// let resolved = Theme::preset(Preset::Material3).resolve(&ThemeContext::dark());
/// // Material's frames are monochrome: tinted the theme's text colour, not
/// // drawn black on a dark theme.
/// let Some(fg) = resolved.colors.window.foreground else {
///     return;
/// };
/// let text_color = native_theme_iced::to_color(fg);
/// if let Some(anim) = MaterialLoader::load_indicator() {
///     if let Some(anim_handles) = animated_frames_to_svg_handles(&anim, Some(text_color)) {
///         // Cache `anim_handles`, then in subscription():
///         // iced::time::every(Duration::from_millis(u64::from(anim_handles.frame_duration_ms.get())))
///         //     .map(|_| Message::AnimationTick)
///         // In update(): frame_index = (frame_index + 1) % anim_handles.handles.len();
///         // In view(): Svg::new(anim_handles.handles[frame_index].clone())
///     }
/// }
/// ```
#[must_use]
pub fn animated_frames_to_svg_handles(
    anim: &AnimatedIcon,
    color: Option<iced_core::Color>,
) -> Option<AnimatedSvgHandles> {
    frames_to_svg_handles(anim, |frame| to_svg_handle(frame, color))
}

/// Convert all frames of an [`AnimatedIcon::Frames`] of `set` to iced SVG
/// handles, each SVG frame coloured as `set` colours it.
///
/// With `color` given, a Material or Lucide frame goes through
/// [`colorize_monochrome_svg`], as in [`to_svg_handle()`]; a freedesktop
/// frame has its `currentColor` filled in `color` only where the document
/// sets no `color` of its own ([`fill_current_color`]), so a theme whose
/// stylesheet sets one (Breeze's `process-working`, under
/// `.ColorScheme-Text { color:#232629 }`) keeps it, and a symbolic frame
/// whose `currentColor` nothing resolves is drawn in `color`, not black; an
/// SF Symbols or Segoe Fluent frame is drawn as it is. With `color` `None`
/// every frame is drawn as it is.
///
/// The frames are converted, not loaded: a freedesktop indicator an
/// application loads itself comes from
/// `load_icon_indicator(set, resolved.icons.theme.as_deref())`, the icon
/// theme the role icons and the `Spinner` come from.
///
/// Otherwise as [`animated_frames_to_svg_handles()`]: RGBA frames are left
/// out, `None` for a `Transform` animation or where no frame is SVG, and the
/// result is for caching, not for every frame tick.
///
/// # Examples
///
/// ```no_run
/// use native_theme_iced::icons::animated_frames_to_svg_handles_for;
/// use native_theme_iced::native_theme::icons::load_icon_indicator;
/// use native_theme_iced::native_theme::Theme;
///
/// let resolved = Theme::from_system_or_default().resolve_current();
/// let Some(fg) = resolved.colors.window.foreground else {
///     return;
/// };
/// let text_color = native_theme_iced::to_color(fg);
/// let set = resolved.icons.set;
/// let frames = load_icon_indicator(set, resolved.icons.theme.as_deref())
///     .and_then(|anim| animated_frames_to_svg_handles_for(set, &anim, Some(text_color)));
/// ```
#[must_use]
pub fn animated_frames_to_svg_handles_for(
    set: IconSet,
    anim: &AnimatedIcon,
    color: Option<iced_core::Color>,
) -> Option<AnimatedSvgHandles> {
    frames_to_svg_handles(anim, |frame| set_svg_handle(set, frame, color))
}

/// The SVG frames of an [`AnimatedIcon::Frames`], each through `convert`:
/// `None` for a `Transform` animation or where no frame converts.
fn frames_to_svg_handles(
    anim: &AnimatedIcon,
    convert: impl Fn(&IconData) -> Option<iced_core::svg::Handle>,
) -> Option<AnimatedSvgHandles> {
    match anim {
        AnimatedIcon::Frames(data) => {
            let handles: Vec<_> = data.frames().iter().filter_map(convert).collect();
            if handles.is_empty() {
                None
            } else {
                Some(AnimatedSvgHandles {
                    handles,
                    frame_duration_ms: data.frame_duration_ms(),
                })
            }
        }
        _ => None,
    }
}

/// Compute the current rotation angle for a spin animation.
///
/// Returns a [`Radians`](iced_core::Radians) value representing the current
/// rotation based on `elapsed` time and `duration_ms` (the full rotation
/// period from [`native_theme::icons::TransformAnimation::Spin`], passed as
/// it is: the model's period is non-zero, so is this one).
///
/// The angle wraps around via modulo, so values of `elapsed` greater than
/// `duration_ms` cycle correctly.
///
/// Use the result with `Image::rotation(Rotation::Floating(angle))` -- use
/// `Rotation::Floating` (not `Rotation::Solid`) to avoid layout jitter
/// during rotation. An SVG is rasterised first
/// (`native_theme::rasterize::rasterize_svg`, [`to_image_handle`]):
/// iced_tiny_skia 0.14.1 shrinks an `Svg` with a rotation instead of turning
/// it. [`crate::Spinner`] does all of it.
///
/// Callers should check [`native_theme::detect::prefers_reduced_motion()`] and
/// skip animation when the user has requested reduced motion.
///
/// # Examples
///
/// ```no_run
/// use native_theme_iced::TransformAnimation;
/// use native_theme_iced::icons::spin_rotation_radians;
///
/// # fn spin(anim: &native_theme_iced::AnimatedIcon) {
/// let elapsed = std::time::Duration::from_millis(500);
/// if let Some(&TransformAnimation::Spin { duration_ms }) = anim.animation() {
///     let angle = spin_rotation_radians(elapsed, duration_ms);
///     // Use with: Image::new(handle).rotation(Rotation::Floating(angle))
/// }
/// # }
/// ```
#[must_use]
pub fn spin_rotation_radians(
    elapsed: std::time::Duration,
    duration_ms: std::num::NonZeroU32,
) -> iced_core::Radians {
    // The remainder in integers: an f32 of the milliseconds steps by 128 ms
    // twelve days in.
    let period = duration_ms.get();
    let position = elapsed
        .as_millis()
        .checked_rem(u128::from(period))
        .unwrap_or(0);
    let progress = position as f32 / period as f32;
    iced_core::Radians(progress * std::f32::consts::TAU)
}

/// Consuming version of [`to_image_handle`] — moves the [`IconData`] instead of borrowing.
#[must_use]
pub fn into_image_handle(data: IconData) -> Option<iced_core::image::Handle> {
    match data {
        IconData::Rgba(rgba) => Some(image_handle(rgba)),
        _ => None,
    }
}

/// Consuming version of [`to_svg_handle`] — moves the [`IconData`] instead of borrowing.
#[must_use]
pub fn into_svg_handle(
    data: IconData,
    color: Option<iced_core::Color>,
) -> Option<iced_core::svg::Handle> {
    match data {
        IconData::Svg(svg) => Some(svg_handle(svg, color)),
        _ => None,
    }
}

/// The image handle of `rgba`'s pixels, for [`to_image_handle`] and
/// [`into_image_handle`].
fn image_handle(rgba: RgbaData) -> iced_core::image::Handle {
    let (width, height) = (rgba.width(), rgba.height());
    iced_core::image::Handle::from_rgba(width, height, rgba.into_data())
}

/// The SVG handle of `svg`, coloured in `color` where given, for
/// [`to_svg_handle`] and [`into_svg_handle`].
fn svg_handle(svg: Cow<'_, [u8]>, color: Option<iced_core::Color>) -> iced_core::svg::Handle {
    iced_core::svg::Handle::from_memory(match color {
        Some(c) => colorize_monochrome_svg(&svg, to_rgba(c)),
        None => svg.into_owned(),
    })
}

/// The SVG handle of `data`, an icon of `set`, coloured as `set` colours it
/// (see [`animated_frames_to_svg_handles_for`]); `None` where `data` is not
/// SVG.
pub(crate) fn set_svg_handle(
    set: IconSet,
    data: &IconData,
    color: Option<iced_core::Color>,
) -> Option<iced_core::svg::Handle> {
    let IconData::Svg(bytes) = data else {
        return None;
    };
    Some(iced_core::svg::Handle::from_memory(match (set, color) {
        (IconSet::Material | IconSet::Lucide, Some(c)) => {
            colorize_monochrome_svg(bytes, to_rgba(c))
        }
        (IconSet::Freedesktop, Some(c)) => fill_current_color(bytes, to_rgba(c)).into_owned(),
        _ => bytes.to_vec(),
    }))
}

/// An iced colour as a [`native_theme::Color`] of 8-bit channels, its alpha
/// with them, each clamped to `0.0..=1.0`.
fn to_rgba(color: iced_core::Color) -> native_theme::Color {
    let channel = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    native_theme::Color::from_srgb8(
        channel(color.r),
        channel(color.g),
        channel(color.b),
        channel(color.a),
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    use crate::icon_fixture::Child;
    use native_theme::icons::IconData;

    #[test]
    fn to_image_handle_with_rgba_returns_some() {
        let data = IconData::rgba(24, 24, vec![0u8; 24 * 24 * 4]).unwrap();
        assert!(to_image_handle(&data).is_some());
    }

    #[test]
    fn to_image_handle_with_svg_returns_none() {
        let data = IconData::Svg(std::borrow::Cow::Borrowed(b"<svg></svg>"));
        assert!(to_image_handle(&data).is_none());
    }

    #[test]
    fn to_svg_handle_with_svg_returns_some() {
        let data = IconData::Svg(std::borrow::Cow::Borrowed(b"<svg></svg>"));
        assert!(to_svg_handle(&data, None).is_some());
    }

    #[test]
    fn to_svg_handle_with_rgba_returns_none() {
        let data = IconData::rgba(16, 16, vec![255u8; 16 * 16 * 4]).unwrap();
        assert!(to_svg_handle(&data, None).is_none());
    }

    /// The text of an SVG handle made from bytes.
    fn svg_text(handle: &iced_core::svg::Handle) -> String {
        let iced_core::svg::Data::Bytes(bytes) = handle.data() else {
            panic!("the SVG is not in memory");
        };
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[test]
    fn to_svg_handle_colored_replaces_current_color() {
        let data = IconData::Svg(std::borrow::Cow::Borrowed(
            b"<svg><path stroke=\"currentColor\" fill=\"currentColor\"/></svg>",
        ));
        let color = iced_core::Color::from_rgb(1.0, 0.0, 0.0);

        let handle = to_svg_handle(&data, Some(color));
        assert!(handle.is_some());

        // Verify the colorization happened by checking the handle's SVG
        let result = svg_text(&handle.unwrap());
        assert!(result.contains("#ff0000"));
        assert!(!result.contains("currentColor"));
    }

    #[test]
    fn to_svg_handle_colored_injects_fill_for_material_style() {
        let data = IconData::Svg(std::borrow::Cow::Borrowed(
            b"<svg xmlns=\"http://www.w3.org/2000/svg\"><path d=\"M0 0\"/></svg>",
        ));
        let color = iced_core::Color::from_rgb(0.0, 0.5, 1.0);

        let result = svg_text(&to_svg_handle(&data, Some(color)).unwrap());
        assert!(result.contains("fill=\"#0080ff\""));
    }

    /// A translucent colour's alpha is the icon's opacity, 0x66 of 255 being
    /// 0.4; dropped, a faded text's icon would be drawn in full.
    #[test]
    fn to_svg_handle_keeps_the_colours_alpha() {
        let data = IconData::Svg(std::borrow::Cow::Borrowed(
            b"<svg xmlns=\"http://www.w3.org/2000/svg\"><path d=\"M0 0\"/></svg>",
        ));
        let color = iced_core::Color::from_rgba8(0, 0x80, 0xff, 0.4);

        let result = svg_text(&to_svg_handle(&data, Some(color)).unwrap());
        assert!(result.contains("#0080ff"), "{result}");
        assert!(result.contains("opacity=\"0.400\""), "{result}");
    }

    #[test]
    fn to_svg_handle_colored_with_rgba_returns_none() {
        let data = IconData::rgba(16, 16, vec![0u8; 16 * 16 * 4]).unwrap();
        let color = iced_core::Color::WHITE;
        assert!(to_svg_handle(&data, Some(color)).is_none());
    }

    // --- custom_icon tests ---

    #[derive(Debug)]
    struct TestSvgProvider;

    impl native_theme::icons::IconProvider for TestSvgProvider {
        fn icon_name(&self, _set: native_theme::icons::IconSet) -> Option<&str> {
            None
        }
        fn icon_svg(
            &self,
            _set: native_theme::icons::IconSet,
        ) -> Option<std::borrow::Cow<'static, [u8]>> {
            Some(std::borrow::Cow::Borrowed(
                b"<svg xmlns='http://www.w3.org/2000/svg'><circle cx='12' cy='12' r='10'/></svg>",
            ))
        }
    }

    #[derive(Debug)]
    struct EmptyProvider;

    impl native_theme::icons::IconProvider for EmptyProvider {
        fn icon_name(&self, _set: native_theme::icons::IconSet) -> Option<&str> {
            None
        }
        fn icon_svg(
            &self,
            _set: native_theme::icons::IconSet,
        ) -> Option<std::borrow::Cow<'static, [u8]>> {
            None
        }
    }

    #[test]
    fn custom_icon_to_image_handle_with_svg_provider_returns_none() {
        // SVG data is not RGBA, so to_image_handle returns None
        let result = custom_icon_to_image_handle(
            &TestSvgProvider,
            native_theme::icons::IconSet::Material,
            None,
            None,
            None,
        );
        assert!(result.is_none());
    }

    #[test]
    fn custom_icon_to_svg_handle_with_svg_provider_returns_some() {
        let result = custom_icon_to_svg_handle(
            &TestSvgProvider,
            native_theme::icons::IconSet::Material,
            None,
            None,
            None,
        );
        assert!(result.is_some());
    }

    #[test]
    fn custom_icon_to_svg_handle_with_color_returns_some() {
        let color = iced_core::Color::from_rgb(1.0, 0.0, 0.0);
        let result = custom_icon_to_svg_handle(
            &TestSvgProvider,
            native_theme::icons::IconSet::Material,
            None,
            Some(color),
            None,
        );
        assert!(result.is_some());
    }

    #[test]
    fn custom_icon_to_image_handle_with_empty_provider_returns_none() {
        let result = custom_icon_to_image_handle(
            &EmptyProvider,
            native_theme::icons::IconSet::Material,
            None,
            None,
            None,
        );
        assert!(result.is_none());
    }

    #[test]
    fn custom_icon_to_svg_handle_with_empty_provider_returns_none() {
        let result = custom_icon_to_svg_handle(
            &EmptyProvider,
            native_theme::icons::IconSet::Material,
            None,
            None,
            None,
        );
        assert!(result.is_none());
    }

    #[test]
    fn custom_icon_helpers_accept_dyn_provider() {
        let boxed: Box<dyn native_theme::icons::IconProvider> = Box::new(TestSvgProvider);
        let result = custom_icon_to_svg_handle(
            &*boxed,
            native_theme::icons::IconSet::Material,
            None,
            None,
            None,
        );
        assert!(result.is_some());
    }

    /// Names `folder` for the freedesktop set and has no SVG of its own.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[derive(Debug)]
    struct FolderProvider;

    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    impl native_theme::icons::IconProvider for FolderProvider {
        fn icon_name(&self, set: native_theme::icons::IconSet) -> Option<&str> {
            (set == native_theme::icons::IconSet::Freedesktop).then_some("folder")
        }
        fn icon_svg(
            &self,
            _set: native_theme::icons::IconSet,
        ) -> Option<std::borrow::Cow<'static, [u8]>> {
            None
        }
    }

    /// A full-colour folder in the shape of Breeze's `places/32/folder.svg`:
    /// its body `fill:currentColor`, the accent its stylesheet states, under
    /// a fill of its own.
    /// The fixture theme holds it in its one scalable directory
    /// ([`write_scalable_theme`](crate::icon_fixture::write_scalable_theme)),
    /// not in a `places/32` one.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    const FULL_COLOUR_FOLDER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><style>.ColorScheme-Accent { color: #3daee9 }</style><path style="fill:currentColor" class="ColorScheme-Accent" d="M2 3h12l2 2h14v24H1V10h1z"/><path style="fill:#ffffff;fill-opacity:0.2" d="M14 3l1 3h15V5H16z"/></svg>"##;

    /// A full-colour freedesktop icon loaded for a colour comes back as the
    /// theme has it: the colour is for a symbolic icon, and a second pass
    /// through the monochrome colouriser repainted the folder's body in it.
    /// The theme is a fixture in a child process ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn custom_icon_to_svg_handle_leaves_a_full_colour_freedesktop_icon_as_it_is()
    -> std::io::Result<()> {
        const NAME: &str = "icons::tests::custom_icon_to_svg_handle_leaves_a_full_colour_freedesktop_icon_as_it_is";
        if crate::icon_fixture::in_child() {
            let red = iced_core::Color::from_rgb(1.0, 0.0, 0.0);
            let handle = custom_icon_to_svg_handle(
                &FolderProvider,
                native_theme::icons::IconSet::Freedesktop,
                None,
                Some(red),
                None,
            )
            .expect("the fixture theme has the folder");
            let iced_core::svg::Data::Bytes(bytes) = handle.data() else {
                panic!("the icon is not in memory");
            };
            assert_eq!(
                std::str::from_utf8(bytes).unwrap(),
                FULL_COLOUR_FOLDER,
                "the full-colour icon was recoloured"
            );
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("full-colour"), |icons| {
            crate::icon_fixture::write_scalable_theme(
                icons,
                "full-colour",
                &[("folder", FULL_COLOUR_FOLDER)],
            )
        })
    }

    /// A freedesktop icon is looked up in the icon theme given, not the
    /// system's: the child's `kdeglobals` names `Other`, which has a folder
    /// of its own, and the provider's `folder` loaded with
    /// `icon_theme = Some("Fixture")` is `Fixture`'s. The themes are fixtures
    /// in a child process ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn custom_icon_to_svg_handle_looks_a_freedesktop_icon_up_in_the_icon_theme_given()
    -> std::io::Result<()> {
        const NAME: &str = "icons::tests::custom_icon_to_svg_handle_looks_a_freedesktop_icon_up_in_the_icon_theme_given";
        const FIXTURE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M1 1h14v14H1z"/></svg>"#;
        const OTHER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M2 2h12v12H2z"/></svg>"#;
        if crate::icon_fixture::in_child() {
            let handle = custom_icon_to_svg_handle(
                &FolderProvider,
                native_theme::icons::IconSet::Freedesktop,
                Some("Fixture"),
                None,
                None,
            )
            .expect("the fixture theme has the folder");
            assert_eq!(svg_text(&handle), FIXTURE);
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("Other"), |icons| {
            crate::icon_fixture::write_scalable_theme(icons, "Fixture", &[("folder", FIXTURE)])?;
            crate::icon_fixture::write_scalable_theme(icons, "Other", &[("folder", OTHER)])
        })
    }

    /// The size given reaches the freedesktop lookup, clamped to
    /// `1..=MAX_ICON_SIZE` by native-theme's loader: at 64 the icon comes
    /// from the theme's 64 directory, not the 16 one nearest the loader's
    /// default 24, and at 99 999 from its 512 one, not its 1024 one. The theme is a fixture in a child process
    /// ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn custom_icon_to_svg_handle_looks_a_freedesktop_icon_up_at_the_size_given()
    -> std::io::Result<()> {
        const NAME: &str =
            "icons::tests::custom_icon_to_svg_handle_looks_a_freedesktop_icon_up_at_the_size_given";
        let svg = |size: u32| {
            format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}"/>"#)
        };
        if crate::icon_fixture::in_child() {
            for (asked, found) in [(64, 64), (99_999, 512)] {
                let handle = custom_icon_to_svg_handle(
                    &FolderProvider,
                    native_theme::icons::IconSet::Freedesktop,
                    Some("sized"),
                    None,
                    Some(asked),
                )
                .expect("the fixture theme has the folder");
                assert_eq!(svg_text(&handle), svg(found), "asked for {asked}");
            }
            return Ok(());
        }
        let (at_16, at_64, at_512, at_1024) = (svg(16), svg(64), svg(512), svg(1024));
        crate::icon_fixture::run(NAME, Child::kde("sized"), |icons| {
            crate::icon_fixture::write_fixed_theme(
                icons,
                "sized",
                &[
                    (16, "folder.svg", at_16.as_bytes()),
                    (64, "folder.svg", at_64.as_bytes()),
                    (512, "folder.svg", at_512.as_bytes()),
                    (1024, "folder.svg", at_1024.as_bytes()),
                ],
            )
        })
    }

    // --- icons in the theme's colours ---

    /// kde-breeze, light, its window text red and its icons from `set` in
    /// the icon theme `icon_theme`.
    fn red_scheme(set: IconSet, icon_theme: Option<&str>) -> ResolvedTheme {
        let mut r = native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
            .resolve(&native_theme::ThemeContext::light());
        r.colors.window.foreground = Some(native_theme::Color::from_srgb8(255, 0, 0, 255));
        r.icons.set = set;
        r.icons.theme = icon_theme.map(std::sync::Arc::from);
        r
    }

    /// A role icon of a bundled set comes from the theme's set, in its window
    /// text colour: the icon `custom_icon_to_svg_handle` gives for that set
    /// and colour.
    #[test]
    fn a_role_icon_is_the_themes_set_in_its_text_colour() {
        let red = iced_core::Color::from_rgb(1.0, 0.0, 0.0);
        for set in [IconSet::Material, IconSet::Lucide] {
            let r = red_scheme(set, None);
            let role = IconRole::ActionCopy;
            let themed = role_icon_to_svg_handle(&r, role, None).expect("the set has the icon");
            let plain = custom_icon_to_svg_handle(&role, set, None, Some(red), None)
                .expect("the set has the icon");
            assert_eq!(svg_text(&themed), svg_text(&plain), "{set:?}");
            assert!(svg_text(&themed).contains("#ff0000"), "{set:?}");
        }
    }

    /// An icon is loaded with the theme's set, icon theme and window text
    /// colour, and its colours for a style sheet's classes,
    /// `IconColors::from_theme`, are handed over to the load.
    #[test]
    fn the_load_takes_the_themes_colours() {
        let r = red_scheme(IconSet::Freedesktop, Some("scheme"));
        let red = Some(native_theme::Color::from_srgb8(255, 0, 0, 255));
        let colours = IconColors::from_theme(&r);
        assert_eq!(colours.text, red);
        assert_eq!(
            ThemedLoad::of(&r, Some(32)),
            ThemedLoad {
                set: IconSet::Freedesktop,
                icon_theme: Some("scheme"),
                color: red,
                colours,
                size: Some(32),
            }
        );
    }

    /// A Breeze icon whose `current-color-scheme` style sheet colours its
    /// body `ColorScheme-Text`.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    const SCHEMED_FOLDER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><style id="current-color-scheme">.ColorScheme-Text { color:#232629; }</style><path style="fill:currentColor" class="ColorScheme-Text" d="M1 1h14v14H1z"/></svg>"#;

    /// A freedesktop role icon comes from the theme's own icon theme, not
    /// the system's: the child's `kdeglobals` names `Other`. The theme is a
    /// fixture in a child process ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn a_themed_icon_comes_from_the_themes_icon_theme() -> std::io::Result<()> {
        const NAME: &str = "icons::tests::a_themed_icon_comes_from_the_themes_icon_theme";
        const OTHER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M2 2h12v12H2z"/></svg>"#;
        if crate::icon_fixture::in_child() {
            let r = red_scheme(IconSet::Freedesktop, Some("scheme"));
            let handle =
                themed_icon_to_svg_handle(&r, &FolderProvider, None).expect("the fixture has it");
            assert_ne!(svg_text(&handle), OTHER);
            assert!(svg_text(&handle).contains("ColorScheme-Text"));
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("Other"), |icons| {
            crate::icon_fixture::write_scalable_theme(
                icons,
                "scheme",
                &[("folder", SCHEMED_FOLDER)],
            )?;
            crate::icon_fixture::write_scalable_theme(icons, "Other", &[("folder", OTHER)])
        })
    }

    /// Under a red scheme, a Breeze icon's `ColorScheme-Text` is the
    /// scheme's red, not Breeze's stock #232629, as KDE recolours it in an
    /// icon theme that follows the colour scheme (its `index.theme` sets
    /// `FollowsColorScheme`, as Breeze's does) (backlog 493). The theme is
    /// a fixture in a child process ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn a_fixture_icon_under_a_red_scheme_is_red() -> std::io::Result<()> {
        const NAME: &str = "icons::tests::a_fixture_icon_under_a_red_scheme_is_red";
        if crate::icon_fixture::in_child() {
            let r = red_scheme(IconSet::Freedesktop, Some("scheme"));
            let svg = svg_text(
                &themed_icon_to_svg_handle(&r, &FolderProvider, None).expect("the fixture has it"),
            );
            assert!(!svg.contains("#232629"), "the stock colour is kept: {svg}");
            assert!(svg.to_ascii_lowercase().contains("#ff0000"), "{svg}");
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("scheme"), |icons| {
            crate::icon_fixture::write_scalable_theme(
                icons,
                "scheme",
                &[("folder", SCHEMED_FOLDER)],
            )?;
            let index = icons.join("scheme").join("index.theme");
            let text = std::fs::read_to_string(&index)?;
            std::fs::write(
                &index,
                text.replacen(
                    "[Icon Theme]\n",
                    "[Icon Theme]\nFollowsColorScheme=true\n",
                    1,
                ),
            )
        })
    }

    // --- animated icon tests ---

    use std::num::NonZeroU32;
    use std::time::Duration;

    /// A spin period of `ms` milliseconds.
    fn period(ms: u32) -> NonZeroU32 {
        NonZeroU32::new(ms).unwrap()
    }

    #[test]
    fn animated_frames_returns_handles() {
        let anim = AnimatedIcon::frames(
            vec![
                IconData::Svg(std::borrow::Cow::Borrowed(b"<svg></svg>")),
                IconData::Svg(std::borrow::Cow::Borrowed(b"<svg></svg>")),
            ],
            std::num::NonZeroU32::new(80).expect("test constant"),
        )
        .expect("non-empty frames");
        let result = animated_frames_to_svg_handles(&anim, None);
        assert!(result.is_some());
        let anim_handles = result.unwrap();
        assert_eq!(anim_handles.handles.len(), 2);
        assert_eq!(anim_handles.frame_duration_ms, NonZeroU32::new(80).unwrap());
    }

    #[test]
    fn animated_frames_transform_returns_none() {
        let anim = AnimatedIcon::transform(
            IconData::Svg(std::borrow::Cow::Borrowed(b"<svg></svg>")),
            native_theme::icons::TransformAnimation::Spin {
                duration_ms: std::num::NonZeroU32::new(1000).expect("test constant"),
            },
        );
        let result = animated_frames_to_svg_handles(&anim, None);
        assert!(result.is_none());
    }

    #[test]
    fn animated_frames_empty_returns_none() {
        // Empty FrameList is rejected at construction, so this test verifies that.
        let result = AnimatedIcon::frames(
            vec![],
            std::num::NonZeroU32::new(80).expect("test constant"),
        );
        assert!(result.is_err());
    }

    #[test]
    fn animated_frames_rgba_only_returns_none() {
        let anim = AnimatedIcon::frames(
            vec![IconData::rgba(16, 16, vec![0u8; 16 * 16 * 4]).unwrap()],
            std::num::NonZeroU32::new(80).expect("test constant"),
        )
        .expect("non-empty frames");
        let result = animated_frames_to_svg_handles(&anim, None);
        assert!(result.is_none());
    }

    #[test]
    fn spin_rotation_zero_elapsed() {
        let radians = spin_rotation_radians(Duration::ZERO, period(1000));
        assert_eq!(radians, iced_core::Radians(0.0));
    }

    #[test]
    fn spin_rotation_half() {
        let radians = spin_rotation_radians(Duration::from_millis(500), period(1000));
        assert_eq!(radians, iced_core::Radians(std::f32::consts::PI));
    }

    #[test]
    fn spin_rotation_full_wraps() {
        let radians = spin_rotation_radians(Duration::from_millis(1000), period(1000));
        assert!(
            radians.0.abs() < 0.001,
            "Expected ~0.0 (wrapped), got {}",
            radians.0
        );
    }

    #[test]
    fn into_image_handle_with_rgba() {
        let data = IconData::rgba(24, 24, vec![0u8; 24 * 24 * 4]).unwrap();
        assert!(into_image_handle(data).is_some());
    }

    #[test]
    fn into_image_handle_with_svg_returns_none() {
        let data = IconData::Svg(std::borrow::Cow::Borrowed(b"<svg></svg>"));
        assert!(into_image_handle(data).is_none());
    }

    #[test]
    fn into_svg_handle_with_svg() {
        let data = IconData::Svg(std::borrow::Cow::Borrowed(b"<svg></svg>"));
        assert!(into_svg_handle(data, None).is_some());
    }

    #[test]
    fn into_svg_handle_with_rgba_returns_none() {
        let data = IconData::rgba(16, 16, vec![0u8; 16 * 16 * 4]).unwrap();
        assert!(into_svg_handle(data, None).is_none());
    }

    #[test]
    fn animated_frames_mixed_svg_rgba_filters_rgba() {
        let anim = AnimatedIcon::frames(
            vec![
                IconData::Svg(std::borrow::Cow::Borrowed(b"<svg></svg>")),
                IconData::rgba(16, 16, vec![0u8; 16 * 16 * 4]).unwrap(),
                IconData::Svg(std::borrow::Cow::Borrowed(b"<svg></svg>")),
            ],
            std::num::NonZeroU32::new(80).expect("test constant"),
        )
        .expect("non-empty frames");
        let result = animated_frames_to_svg_handles(&anim, None);
        assert!(result.is_some());
        let handles = result.unwrap();
        // RGBA frame should be filtered out, leaving 2 SVG frames
        assert_eq!(handles.handles.len(), 2);
    }

    #[test]
    fn animated_frames_with_color_colorizes_frames() {
        let anim = AnimatedIcon::frames(
            vec![IconData::Svg(std::borrow::Cow::Borrowed(
                b"<svg><path fill=\"currentColor\"/></svg>",
            ))],
            std::num::NonZeroU32::new(80).expect("test constant"),
        )
        .expect("non-empty frames");
        let color = iced_core::Color::from_rgb(1.0, 0.0, 0.0);
        let result = animated_frames_to_svg_handles(&anim, Some(color));
        assert!(result.is_some(), "should produce handles with color");
    }

    /// A freedesktop theme's sprite-sheet indicator keeps the colour its own
    /// stylesheet gives `currentColor` (Breeze's `process-working`, under
    /// `.ColorScheme-Text { color:#232629 }`), and one whose `currentColor`
    /// nothing in it resolves takes the colour asked for (M5-04's rule). The
    /// themes are fixtures in a child process ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn a_freedesktop_indicator_is_coloured_where_it_sets_no_colour()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str =
            "icons::tests::a_freedesktop_indicator_is_coloured_where_it_sets_no_colour";
        const STYLED: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 44"><style id="current-color-scheme">.ColorScheme-Text { color:#232629; }</style><g fill="currentColor"><path class="ColorScheme-Text" d="M2 2h18v18H2z"/><path class="ColorScheme-Text" d="M6 28h10v10H6z"/></g></svg>"#;
        const BARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 44"><g fill="currentColor"><path d="M2 2h18v18H2z"/><path d="M6 28h10v10H6z"/></g></svg>"#;
        if crate::icon_fixture::in_child() {
            let red = iced_core::Color::from_rgb(1.0, 0.0, 0.0);
            let frames = |theme: &str| {
                let anim = native_theme::icons::FreedesktopLoader::load_indicator(Some(theme))
                    .ok_or_else(|| format!("{theme} has no indicator"))?;
                let AnimatedIcon::Frames(data) = &anim else {
                    return Err(format!("{theme}'s indicator is not a sprite sheet"));
                };
                let raw: Vec<String> = data
                    .frames()
                    .iter()
                    .map(|frame| match frame {
                        IconData::Svg(svg) => String::from_utf8_lossy(svg).into_owned(),
                        _ => String::new(),
                    })
                    .collect();
                let drawn = animated_frames_to_svg_handles_for(
                    native_theme::icons::IconSet::Freedesktop,
                    &anim,
                    Some(red),
                )
                .ok_or_else(|| format!("{theme}'s frames are not SVG"))?;
                Ok::<_, String>((raw, drawn.handles))
            };

            let (raw, drawn) = frames("styled")?;
            assert_eq!(drawn.len(), 2, "the styled sheet has two frames");
            for (svg, handle) in raw.iter().zip(&drawn) {
                assert!(svg.contains("currentColor"), "{svg}");
                assert_eq!(
                    &svg_text(handle),
                    svg,
                    "the styled frame was not kept in its own colour"
                );
            }

            let (raw, drawn) = frames("bare")?;
            assert_eq!(drawn.len(), 2, "the bare sheet has two frames");
            for (svg, handle) in raw.iter().zip(&drawn) {
                assert!(svg.contains("currentColor"), "{svg}");
                assert_eq!(
                    svg_text(handle),
                    svg.replace("currentColor", "#ff0000"),
                    "the bare frame was not drawn in the colour"
                );
            }
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("styled"), |icons| {
            crate::icon_fixture::write_indicator_theme(icons, "styled", STYLED)?;
            crate::icon_fixture::write_indicator_theme(icons, "bare", BARE)
        })?;
        Ok(())
    }

    /// The frames of the given set, two of `svg`, with the colour given.
    fn frames_for(
        set: native_theme::icons::IconSet,
        svg: &'static [u8],
        color: Option<iced_core::Color>,
    ) -> AnimatedSvgHandles {
        let anim = AnimatedIcon::frames(
            vec![
                IconData::Svg(std::borrow::Cow::Borrowed(svg)),
                IconData::Svg(std::borrow::Cow::Borrowed(svg)),
            ],
            period(80),
        )
        .expect("non-empty frames");
        animated_frames_to_svg_handles_for(set, &anim, color).expect("SVG frames")
    }

    /// A Material or Lucide frame goes through the monochrome colouriser, as
    /// [`animated_frames_to_svg_handles`] colours it.
    #[test]
    fn material_and_lucide_frames_are_coloured_as_monochrome() {
        use native_theme::icons::IconSet;
        const SVG: &[u8] = br#"<svg viewBox="0 0 24 24"><path d="M2 2h20v20H2z"/></svg>"#;
        let red = iced_core::Color::from_rgb(1.0, 0.0, 0.0);
        let expected = String::from_utf8(colorize_monochrome_svg(SVG, to_rgba(red))).unwrap();
        assert_ne!(expected.as_bytes(), SVG, "the colouriser changes the frame");
        for set in [IconSet::Material, IconSet::Lucide] {
            let drawn = frames_for(set, SVG, Some(red));
            assert_eq!(drawn.handles.len(), 2, "{set:?}");
            assert_eq!(drawn.frame_duration_ms, period(80), "{set:?}");
            for handle in &drawn.handles {
                assert_eq!(svg_text(handle), expected, "{set:?}");
            }
        }
    }

    /// An SF Symbols or Segoe Fluent frame is drawn as it is, and so is any
    /// set's without a colour.
    #[test]
    fn other_sets_frames_and_frames_without_a_colour_are_as_they_are() {
        use native_theme::icons::IconSet;
        const SVG: &str =
            r#"<svg viewBox="0 0 24 24"><path fill="currentColor" d="M2 2h20v20H2z"/></svg>"#;
        let red = iced_core::Color::from_rgb(1.0, 0.0, 0.0);
        let as_is = [
            (IconSet::SfSymbols, Some(red)),
            (IconSet::SegoeFluent, Some(red)),
            (IconSet::Material, None),
            (IconSet::Lucide, None),
            (IconSet::Freedesktop, None),
            (IconSet::SfSymbols, None),
            (IconSet::SegoeFluent, None),
        ];
        for (set, color) in as_is {
            for handle in &frames_for(set, SVG.as_bytes(), color).handles {
                assert_eq!(svg_text(handle), SVG, "{set:?} {color:?}");
            }
        }
    }

    // Issue 14.3: spin_rotation_radians with very large elapsed (wraps correctly)
    #[test]
    fn spin_rotation_large_elapsed_wraps() {
        let duration_ms = period(1000);
        // 1_000_000 seconds = 1M full rotations. Result should be near 0.
        let elapsed = std::time::Duration::from_secs(1_000_000);
        let result = spin_rotation_radians(elapsed, duration_ms);
        // The progress should be (elapsed_ms % duration_ms) / duration_ms.
        // 1_000_000_000ms % 1000 = 0, so rotation should be ~0.
        assert!(
            result.0.abs() < 0.01,
            "very large elapsed should wrap to near-zero, got {}",
            result.0
        );
    }

    /// Fourteen days and 50 ms in, a 1000 ms turn is a twentieth of the way
    /// round: the remainder is taken before the cast to f32, whose step at
    /// 1.2e9 ms is 128 ms.
    #[test]
    fn spin_rotation_is_exact_two_weeks_in() {
        let result = spin_rotation_radians(
            std::time::Duration::from_millis(1_209_600_050),
            period(1000),
        );
        assert!(
            (result.0 - 0.1 * std::f32::consts::PI).abs() < 1e-4,
            "expected 0.1π, got {}",
            result.0
        );
    }
}
