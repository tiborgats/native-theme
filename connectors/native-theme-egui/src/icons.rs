//! native-theme icon payloads → egui image sources.

/// Re-exported **here and not at the crate root**, because `egui::IconData`
/// (`egui/src/viewport.rs:183`, the window/taskbar icon) already occupies that name and this
/// crate re-exports `egui`.
pub use native_theme::icons::IconData;

use std::any::Any;
use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};
use std::hash::{DefaultHasher, Hasher};
use std::sync::Arc;
use std::time::Duration;

use crate::convert::Rgba;
use native_theme::icons::IconSet;
use native_theme::icons::{AnimatedIcon, IconColors, IconProvider, IconRole, TransformAnimation};

use crate::ThemeAtlas;

/// Which of native-theme's five per-context icon sizes to use
/// ([`icon_size`](crate::icon_size), the theme's `icons.sizes`). egui has no
/// icon-size vocabulary of its own (spec §9.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IconContext {
    /// Small icon size for inline use: `icons.sizes.small`.
    Small,
    /// Icon size for toolbar buttons: `icons.sizes.toolbar`.
    Toolbar,
    /// Icon size for panel headers: `icons.sizes.panel`.
    Panel,
    /// Icon size for dialog buttons: `icons.sizes.dialog`.
    Dialog,
    /// Large icon size for menus and lists: `icons.sizes.large`.
    Large,
}

const URI_PREFIX: &str = "bytes://native-theme/";

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum KeyId {
    Role(IconRole),
    Name(String),
}

/// The inputs an icon is looked up and coloured by: the role or name, the set, the icon
/// theme, the size, the tint and whether it is selected. With the colours of the installed
/// theme they decide the bytes, whose hash alone makes the URI
/// (spec §9.2), and the role or name gives [`to_image`] its alt text. Constructed through the builder below: private
/// fields, because a
/// `#[non_exhaustive]` struct with no constructor cannot be built outside its defining crate
/// at all (`E0639`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IconKey {
    id: KeyId,
    set: IconSet,
    icon_theme: Option<String>,
    size: Option<u32>,
    tint: Option<egui::Color32>,
    selected: bool,
}

impl IconKey {
    /// Start a key for a role in a set.
    #[must_use]
    pub fn role(role: IconRole, set: IconSet) -> Self {
        Self {
            id: KeyId::Role(role),
            set,
            icon_theme: None,
            size: None,
            tint: None,
            selected: false,
        }
    }

    /// Start a key for a named icon.
    #[must_use]
    pub fn name(name: &str, set: IconSet) -> Self {
        Self {
            id: KeyId::Name(name.to_owned()),
            set,
            icon_theme: None,
            size: None,
            tint: None,
            selected: false,
        }
    }

    /// The freedesktop icon-theme name the icon was looked up in; given only when there is
    /// one — `if let Some(name) = atlas.icon_theme(ctx.theme()) { key = key.icon_theme(name) }`
    /// ([`crate::ThemeAtlas::icon_theme`], spec §9.2). [`custom_icon_to_image_source`] looks a
    /// freedesktop icon up in it, and without it in the system's icon theme.
    #[must_use]
    pub fn icon_theme(mut self, icon_theme: &str) -> Self {
        self.icon_theme = Some(icon_theme.to_owned());
        self
    }

    /// The requested edge length in logical pixels, which [`custom_icon_to_image_source`]
    /// hands every system set's loader as that loader takes it: the pixel size a freedesktop
    /// icon is looked up at
    /// ([`FreedesktopLoader::size`](native_theme::icons::FreedesktopLoader::size), which picks
    /// the theme's directory nearest it), an SF Symbol's point size
    /// ([`SfSymbolsLoader::size`](native_theme::icons::SfSymbolsLoader::size)) and a Segoe
    /// glyph's pixel size
    /// ([`SegoeFluentLoader::size`](native_theme::icons::SegoeFluentLoader::size)), clamped to
    /// `1..=`[`MAX_ICON_SIZE`](native_theme::icons::MAX_ICON_SIZE) (512) by native-theme's
    /// `load_custom_icon_in`, as the gpui connector's custom icons are. A loader that cannot
    /// draw the icon at that size gives `None`, and so does a raster with a side above
    /// `max_texture_side`: egui refuses an oversized raster rather than resampling it
    /// (spec §9.3). A Material or Lucide icon is scalable and loads the same at every size.
    /// Stored as a private `u32` — the type the three loaders take — computed as
    /// `(if points > 0.0 { points.round() } else { 0.0 }) as u32`, which is total over every
    /// `f32`: `NaN`, `-0.0` and every negative fold to the single key `0`, and the
    /// float-to-int `as` cast saturates at `u32::MAX` (spec §7.1). An integer, not an `f32`,
    /// is what lets `IconKey` derive `Eq` and `Hash`. Without this call the key has no size,
    /// and each loader takes its own default: 24 pixels, 24 points and 32 pixels.
    #[must_use]
    pub fn size(mut self, points: f32) -> Self {
        let rounded = if points > 0.0 { points.round() } else { 0.0 };
        // The float-to-int `as` cast saturates and folds NaN to 0 (§7.1).
        self.size = Some(rounded as u32);
        self
    }

    /// The colour a monochrome icon is drawn in. [`to_image_source`] bakes it into the
    /// `IconData::Svg` bytes an application loaded — through
    /// `native_theme::icons::colorize_monochrome_svg` for a bundled set, through
    /// `native_theme::icons::fill_current_color` for a freedesktop icon — and
    /// [`custom_icon_to_image_source`] loads the icon in it, so the pixels, and through their
    /// hash the URI, carry it (spec §9.2). Not `egui::Image::tint`, a draw-time multiply that
    /// leaves black black. Unset, a bundled set's bytes are used as they are, which is right
    /// for a full-colour icon, and a freedesktop icon, an SF Symbol and a Segoe glyph take the
    /// atlas's text colour. A freedesktop icon whose own stylesheet sets its `color`, as
    /// nearly every Breeze `currentColor` icon does, takes no tint: [`custom_icon_to_image_source`]
    /// loads it in the installed theme's colours where its icon theme follows the colour scheme
    /// (`FollowsColorScheme` in its `index.theme`, as Breeze's), and it keeps its own
    /// otherwise, as a full-colour one keeps its palette; the tint colours bundled monochrome
    /// sets, the freedesktop icons that set none and a system set's glyphs (spec §9.2).
    #[must_use]
    pub fn tint(mut self, tint: egui::Color32) -> Self {
        self.tint = Some(tint);
        self
    }

    /// Whether the icon stands on a selected row or item. [`custom_icon_to_image_source`] then
    /// gives an icon that follows the colour scheme the colours KDE's icon loader swaps for a
    /// selected one ([`IconColors::selected`]: its text in
    /// `colors.selection.foreground`); every other icon is the same, selected or not.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// The alt text `to_image` gives: the role's `IconRole::name()`, or the key's name.
    fn alt_text(&self) -> &str {
        match &self.id {
            KeyId::Role(role) => role.name(),
            KeyId::Name(name) => name,
        }
    }

    /// The key's tint as native-theme's colour type, unmultiplied sRGBA
    /// (`Color32::to_srgba_unmultiplied`, `ecolor/src/color32.rs:248`).
    fn tint_rgba(&self) -> Option<Rgba> {
        self.tint.map(|tint| {
            let [r, g, b, a] = tint.to_srgba_unmultiplied();
            Rgba::new(r, g, b, a)
        })
    }
}

/// The 64-bit hash of the final bytes, their length and, for a raster icon, its size, as
/// `bytes://native-theme/<16 hex digits>`, with `.svg` for an SVG (spec §9.2). `DefaultHasher::new`
/// is keyed the same each time (std's `hash/random.rs`, lines 97–107), unlike a `RandomState`.
fn hashed_uri(bytes: &[u8], raster_size: Option<(u32, u32)>, svg: bool) -> String {
    let mut hasher = DefaultHasher::new();
    hasher.write(bytes);
    hasher.write_usize(bytes.len());
    if let Some((width, height)) = raster_size {
        hasher.write_u32(width);
        hasher.write_u32(height);
    }
    let hash = hasher.finish();
    if svg {
        format!("{URI_PREFIX}{hash:016x}.svg")
    } else {
        format!("{URI_PREFIX}{hash:016x}")
    }
}

/// The URI of these bytes: `bytes://native-theme/` and the 16 lower-case hex digits of a
/// 64-bit hash of `icon`'s bytes and, for `IconData::Rgba`, its width and height, ending in
/// `.svg` for `IconData::Svg` (spec §9.2). Pass the final bytes; [`to_image_source`] calls it with
/// the bytes after colouring.
// An `IconData` variant this crate does not know hashes its bytes with no extension
// (`to_image_source` returns `None` for it before any URI is used).
#[must_use]
pub fn uri(icon: &IconData) -> String {
    match icon {
        IconData::Svg(bytes) => hashed_uri(bytes, None, true),
        IconData::Rgba(rgba) => hashed_uri(rgba.data(), Some((rgba.width(), rgba.height())), false),
        _ => hashed_uri(icon.bytes(), None, false),
    }
}

/// The colour a freedesktop icon, or a system set's monochrome glyph, is loaded in: the key's
/// tint, else `colors.window.foreground` of the installed atlas's theme for `ctx.theme()`;
/// `None` with neither (spec §9.2). Two
/// `Context` accessors, one after the other, never nested (spec §10.3).
fn load_color(ctx: &egui::Context, key: &IconKey) -> Option<Rgba> {
    if let Some(tint) = key.tint_rgba() {
        return Some(tint);
    }
    ThemeAtlas::from_ctx(ctx)?.text_color(ctx.theme())
}

/// The colours a freedesktop icon of a theme that follows the colour scheme is loaded in
/// ([`IconColors::from_theme`]): the installed atlas's theme for `ctx.theme()`, whether the
/// window is active or not, as KDE's icon loader takes the application's palette; a selected
/// key's swapped ([`IconKey::selected`]). `None` for another set, or with no atlas.
fn scheme_colors(ctx: &egui::Context, key: &IconKey) -> Option<IconColors> {
    if key.set != IconSet::Freedesktop {
        return None;
    }
    let atlas = ThemeAtlas::from_ctx(ctx)?;
    let colors = IconColors::from_theme(atlas.resolved_for(ctx.theme())?);
    Some(if key.selected {
        colors.selected()
    } else {
        colors
    })
}

/// The final bytes of an SVG the application loaded (spec §9.2): a freedesktop icon's
/// `currentColor` filled in with [`load_color`]'s colour where the document sets no `color` of
/// its own (`native_theme::icons::fill_current_color`); another set's coloured with the key's
/// tint through `native_theme::icons::colorize_monochrome_svg`; the bytes as they are without
/// a colour.
fn final_svg_bytes(ctx: &egui::Context, key: &IconKey, bytes: &[u8]) -> Vec<u8> {
    match key.set {
        IconSet::Freedesktop => match load_color(ctx, key) {
            Some(color) => {
                native_theme::icons::fill_current_color(bytes, color.into()).into_owned()
            }
            None => bytes.to_vec(),
        },
        _ => match key.tint_rgba() {
            Some(tint) => native_theme::icons::colorize_monochrome_svg(bytes, tint.into()),
            None => bytes.to_vec(),
        },
    }
}

/// The URIs this crate registered in a `Context`, for `forget_icons`; stored under
/// `handles_key()`.
#[derive(Clone, Default)]
pub(crate) struct IconRegistry {
    uris: BTreeSet<String>,
}

/// The `Context` data key of the registry, `Id::unique("native-theme-egui/icon-handles")`.
pub(crate) fn handles_key() -> egui::Id {
    egui::Id::unique("native-theme-egui/icon-handles")
}

/// A named icon [`custom_icon_to_image_source`] loaded, with what its set's loader was given.
#[derive(Clone)]
struct LoadedIcon {
    set: IconSet,
    icon_theme: Option<String>,
    size: Option<u32>,
    color: Option<Rgba>,
    colors: Option<IconColors>,
    filtered: Option<Filtered>,
    icon: Arc<IconData>,
}

/// The named icons [`custom_icon_to_image_source`] loaded, by the provider's name; stored
/// under `loaded_key()`, dropped by `forget_icons`. It grows by one entry per distinct name,
/// set, icon theme, size, colour, colours of the scheme and filter until then, as the URI registry
/// does: a colour that changes every frame adds an entry every frame.
#[derive(Clone, Default)]
pub(crate) struct LoadedIcons {
    by_name: HashMap<String, Vec<LoadedIcon>>,
}

impl LoadedIcons {
    /// The icon `name` loaded from `set` in this icon theme, at this size, in this colour and
    /// these colours of the scheme, or in its greys or lightened.
    fn get(
        &self,
        name: &str,
        set: IconSet,
        icon_theme: Option<&str>,
        size: Option<u32>,
        (color, colors, filtered): (Option<Rgba>, Option<IconColors>, Option<Filtered>),
    ) -> Option<Arc<IconData>> {
        self.by_name
            .get(name)?
            .iter()
            .find(|kept| {
                kept.set == set
                    && kept.icon_theme.as_deref() == icon_theme
                    && kept.size == size
                    && kept.color == color
                    && kept.colors == colors
                    && kept.filtered == filtered
            })
            .map(|kept| Arc::clone(&kept.icon))
    }
}

/// A provider of one name and no SVG of its own: the name's load alone.
#[derive(Debug)]
struct NameOnly<'a>(&'a str);

impl IconProvider for NameOnly<'_> {
    fn icon_name(&self, _: IconSet) -> Option<&str> {
        Some(self.0)
    }

    fn icon_svg(&self, _: IconSet) -> Option<Cow<'static, [u8]>> {
        None
    }
}

/// A provider's own SVG alone, without its name.
#[derive(Debug)]
struct SvgOnly<'a>(&'a dyn IconProvider);

impl IconProvider for SvgOnly<'_> {
    fn icon_name(&self, _: IconSet) -> Option<&str> {
        None
    }

    fn icon_svg(&self, set: IconSet) -> Option<Cow<'static, [u8]>> {
        self.0.icon_svg(set)
    }
}

/// The `Context` data key of the loaded icons, `Id::unique("native-theme-egui/loaded-icons")`.
pub(crate) fn loaded_key() -> egui::Id {
    egui::Id::unique("native-theme-egui/loaded-icons")
}

/// What [`keep`] holds, by its id; stored under `kept_key()`, dropped by `forget_icons`.
#[derive(Clone, Default)]
struct Kept {
    by_id: HashMap<egui::Id, Arc<dyn Any + Send + Sync>>,
}

/// The `Context` data key of what [`keep`] holds, `Id::unique("native-theme-egui/kept")`.
fn kept_key() -> egui::Id {
    egui::Id::unique("native-theme-egui/kept")
}

/// Keep `value` in `ctx`'s data under `id` until [`forget_icons`], in the place of what `id`
/// kept: for a widget that loads an icon itself and draws it in every pass, as
/// `native-theme-egui-widgets`' spinner does. What it was loaded for belongs in `value`, under
/// an id of its use: an id per theme, colour or size would keep one value for each there was.
pub fn keep<T: Any + Send + Sync>(ctx: &egui::Context, id: egui::Id, value: Arc<T>) {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Kept>(kept_key())
            .by_id
            .insert(id, value);
    });
}

/// What [`keep`] holds under `id`; `None` where it holds nothing there, or something else than
/// a `T`.
#[must_use]
pub fn kept<T: Any + Send + Sync>(ctx: &egui::Context, id: egui::Id) -> Option<Arc<T>> {
    let found = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Kept>(kept_key())
            .by_id
            .get(&id)
            .cloned()
    })?;
    found.downcast().ok()
}

/// The `Context` data key of the stored `TextureHandle` of a raster icon's URI.
pub(crate) fn texture_id(uri: &str) -> egui::Id {
    egui::Id::unique(("native-theme-egui/icon-texture", uri))
}

fn remember_uri(ctx: &egui::Context, uri: &str) {
    ctx.data_mut(|d| {
        // Called on every draw of an icon: the `String` is allocated only for a new URI.
        let uris = &mut d
            .get_temp_mut_or_default::<IconRegistry>(handles_key())
            .uris;
        if !uris.contains(uri) {
            uris.insert(uri.to_owned());
        }
    });
}

/// Convert a decoded RGBA icon into an `egui::ColorImage`.
///
/// Returns `None` (never panics) for a zero side, an overflowing
/// `width * height * 4` or mismatched buffer length, an unknown
/// `#[non_exhaustive]` `IconData` variant, or `IconData::Svg` (which this
/// crate does not decode). Oversize texture checks require an `egui::Context`
/// and live in [`to_image_source`] and [`to_image`].
#[must_use]
pub fn to_color_image(icon: &IconData) -> Option<egui::ColorImage> {
    let IconData::Rgba(rgba) = icon else {
        return None;
    };
    let data = rgba.data();
    let w = usize::try_from(rgba.width()).ok()?;
    let h = usize::try_from(rgba.height()).ok()?;
    if w == 0 || h == 0 {
        return None;
    }
    let expected = w.checked_mul(h)?.checked_mul(4)?;
    if expected != data.len() {
        return None;
    }
    Some(egui::ColorImage::from_rgba_unmultiplied([w, h], data))
}

/// Build an `egui::ImageSource` for an icon and register its URI for [`forget_icons`]:
/// `IconData::Svg` → `ImageSource::Bytes` under the `.svg` URI of its final bytes — for a
/// bundled set, coloured with the key's tint when it has one ([`IconKey::tint`]); for an
/// `IconSet::Freedesktop` key, any `currentColor` without an explicit `color` filled in with
/// the `#rrggbb` of the tint, else `colors.window.foreground` of the installed atlas's
/// `ResolvedTheme` for `ctx.theme()` (`native_theme::icons::fill_current_color`; unchanged
/// where no atlas is installed); full-colour icons and stylesheet-coloured icons are untouched.
/// A freedesktop icon loaded directly is best loaded with `FreedesktopLoader::color` in the
/// same colour so symbolic placeholders take it too, and with
/// `FreedesktopLoader::scheme_colors` so Breeze's take the theme's
/// ([`IconColors::from_theme`]); [`custom_icon_to_image_source`] loads a
/// provider's icon that way. `IconData::Rgba` → `ImageSource::Texture`, uploaded once via
/// `Context::load_texture` under the same URI and reused afterwards. `None` for an image with
/// a side above `max_texture_side` — rejected, never resampled — and for
/// an `IconData` variant this crate does not know.
///
/// **Texture ownership is part of the contract.** `egui::TextureHandle` frees its texture on
/// drop (`epaint/src/texture_handle.rs:25-29`) while `ImageSource::Texture(SizedTexture)`
/// owns nothing (`egui/src/widgets/image.rs:586`), so this **stores** the handle in
/// `ctx.data_mut()` keyed by the URI — it is `Clone` (`epaint/src/texture_handle.rs:31-39`)
/// and `Send + Sync`, as `IdTypeMap::insert_temp` requires
/// (`egui/src/util/id_type_map.rs:425`) — and returns
/// `ImageSource::Texture(SizedTexture::from_handle(&handle))` (`egui/src/load.rs:473`). The
/// cache is read in one `ctx.data_mut`, the texture uploaded outside it, and inserted in a
/// second one, because `load_texture` itself takes the `Context` lock (spec §10.3).
///
/// **The texture is freed at the next install of another atlas**, and by
/// [`crate::ThemeAtlas::clear`]: both call [`forget_icons`], which removes the stored handle, so
/// a kept `ImageSource::Texture` names a freed texture afterwards, and a kept
/// `ImageSource::Bytes` keeps the previous colour. Call this, or [`to_image`], in each pass
/// rather than keeping its result: the stored handle is reused, so a pass uploads nothing new.
#[must_use]
pub fn to_image_source(
    ctx: &egui::Context,
    key: &IconKey,
    icon: &IconData,
) -> Option<egui::ImageSource<'static>> {
    match icon {
        IconData::Svg(bytes) => Some(svg_source(ctx, final_svg_bytes(ctx, key, bytes))),
        _ => raster_source(ctx, icon),
    }
}

/// `ImageSource::Bytes` of these final SVG bytes under their `.svg` URI, registered for
/// [`forget_icons`].
fn svg_source(ctx: &egui::Context, bytes: Vec<u8>) -> egui::ImageSource<'static> {
    let uri = hashed_uri(&bytes, None, true);
    remember_uri(ctx, &uri);
    egui::ImageSource::Bytes {
        uri: Cow::Owned(uri),
        bytes: egui::load::Bytes::from(bytes),
    }
}

/// `ImageSource::Texture` of an `IconData::Rgba`, uploaded once under its URI and registered
/// for [`forget_icons`] ([`to_image_source`]'s contract); `None` for a side above
/// `max_texture_side` and for every other variant.
fn raster_source(ctx: &egui::Context, icon: &IconData) -> Option<egui::ImageSource<'static>> {
    let IconData::Rgba(rgba) = icon else {
        return None;
    };
    let max = ctx.input(|i| i.max_texture_side);
    let too_big = |side: u32| usize::try_from(side).map_or(true, |s| s > max);
    if too_big(rgba.width()) || too_big(rgba.height()) {
        return None;
    }
    let uri = uri(icon);
    let handle_id = texture_id(&uri);
    let stored = ctx.data(|d| d.get_temp::<egui::TextureHandle>(handle_id));
    let handle = match stored {
        Some(handle) => handle,
        None => {
            let image = to_color_image(icon)?;
            // Outside every accessor closure: `load_texture` takes the lock itself (§10.3).
            let handle = ctx.load_texture(uri.clone(), image, egui::TextureOptions::LINEAR);
            ctx.data_mut(|d| d.insert_temp(handle_id, handle.clone()));
            handle
        }
    };
    remember_uri(ctx, &uri);
    Some(egui::ImageSource::Texture(
        egui::load::SizedTexture::from_handle(&handle),
    ))
}

/// [`to_image_source`], with its colouring and URI, wrapped in an `egui::Image`
/// with `alt_text` from the key's role (`IconRole::name()`) or key name, which
/// feeds egui's `WidgetInfo` label and is shown when the image fails to load.
/// Returns `None` whenever [`to_image_source`] returns `None`.
#[must_use]
pub fn to_image(
    ctx: &egui::Context,
    key: &IconKey,
    icon: &IconData,
) -> Option<egui::Image<'static>> {
    let source = to_image_source(ctx, key, icon)?;
    Some(egui::Image::new(source).alt_text(key.alt_text()))
}

/// [`to_image_source`] for an [`IconProvider`] (either a custom enum or an
/// [`IconRole`]), loading from the key's icon set and theme at its requested
/// size ([`custom_icon_to_image`] wraps it in an `egui::Image` with alt text).
///
/// Loads via [`native_theme::icons::load_custom_icon_with_scheme`], trying
/// `provider.icon_name(set)` through the set's loader, then
/// `provider.icon_svg(set)`, with no cross-set fallback. Freedesktop, SF
/// Symbols, and Segoe glyphs use the key's tint, or `colors.window.foreground`
/// from the installed atlas for `ctx.theme()` when untinted. A freedesktop icon
/// coloured by its own stylesheet (Breeze's `current-color-scheme`) is drawn in
/// the installed theme's colours ([`IconColors::from_theme`], a selected key's
/// swapped, [`IconKey::selected`]) where the icon theme it is looked up in follows
/// the colour scheme (`FollowsColorScheme`), and keeps its own elsewhere, as a
/// full-colour one does. The provider's
/// own SVG for a system set, freedesktop included, is coloured the same way as a
/// monochrome icon (`native_theme::icons::colorize_monochrome_svg`), on every
/// platform, so give a system set a monochrome SVG. Returns `None`
/// for an unsupported size or a raster exceeding `max_texture_side`, never a
/// resampled raster (spec §9.3; [`IconKey::size`]). A Material or Lucide icon, and the
/// provider's own SVG for one, take the tint alone and are untouched without one
/// ([`IconKey::tint`]). The loaded bytes are keyed as [`to_image_source`] keys an icon, with
/// no second colouring pass, so the provider's bytes are what the URI's hash covers. `None`
/// where the provider has none. For an `IconRole`, build the key with
/// `IconKey::role(role, set)`; for another provider, with `IconKey::name(n, set)`, `n` its
/// `icon_name(set)` where it has one; where it has none, a name that describes it, which
/// becomes its alt text — the URI is the hash of the bytes alone (spec §9.2).
///
/// **What a call costs.** The icon a provider's name loads is loaded once per name, set,
/// icon theme, size, colour and colours of the theme — for a freedesktop icon a lookup in the icon theme and a read
/// of its file from disk (native-theme's `freedesktop.rs` performance note), for an SF Symbol
/// or a Segoe glyph a raster the OS draws — and kept in `ctx`'s data until [`forget_icons`],
/// which the next install of another atlas and [`crate::ThemeAtlas::clear`] call; an icon
/// file changed on disk is seen after that. The icon theme is the key's, else the system's as
/// native-theme's detection cache names it (`native_theme::detect::system_icon_theme`), so
/// after `native_theme::detect::invalidate_caches` a changed system icon theme is loaded
/// from. A later call copies, hashes and registers the kept bytes; another colour — another
/// tint, or the other scheme's text colour — loads the icon once more, and each distinct
/// colour stays kept until [`forget_icons`], as each URI does: a colour that changes every
/// frame keeps one more icon every frame. A name the set's loader does not find is looked up
/// again on every call, and the provider's own SVG is coloured again on every call.
#[must_use]
pub fn custom_icon_to_image_source(
    ctx: &egui::Context,
    provider: &dyn IconProvider,
    key: &IconKey,
) -> Option<egui::ImageSource<'static>> {
    custom_icon_source(ctx, provider, key, None)
}

/// [`custom_icon_to_image_source`], the icon in the greys of its colours or lightened where
/// `filtered` asks for it.
fn custom_icon_source(
    ctx: &egui::Context,
    provider: &dyn IconProvider,
    key: &IconKey,
    filtered: Option<Filtered>,
) -> Option<egui::ImageSource<'static>> {
    let color = match key.set {
        IconSet::Freedesktop | IconSet::SfSymbols | IconSet::SegoeFluent => load_color(ctx, key),
        _ => key.tint_rgba(),
    };
    // The icon theme a freedesktop load searches: the key's, else the system's from
    // native-theme's detection cache (`detect::system_icon_theme`, what `FreedesktopLoader`
    // reads without one), so a kept icon is keyed by the theme it came from and a system
    // theme detected anew after `detect::invalidate_caches` is loaded from, not the kept one.
    let resolved_theme = match (&key.icon_theme, key.set) {
        (None, IconSet::Freedesktop) => native_theme::detect::system_icon_theme().ok(),
        _ => None,
    };
    let icon_theme = key.icon_theme.as_deref().or(resolved_theme.as_deref());
    let colors = scheme_colors(ctx, key);
    let load = |provider: &dyn IconProvider| {
        let icon = native_theme::icons::load_custom_icon_with_scheme(
            provider,
            key.set,
            icon_theme,
            colors,
            color.map(Into::into),
            key.size,
        )?;
        match filtered {
            Some(filtered) => in_filter(&icon, filtered),
            None => Some(icon),
        }
    };
    let named = provider.icon_name(key.set).and_then(|name| {
        let kept = ctx.data_mut(|d| {
            d.get_temp_mut_or_default::<LoadedIcons>(loaded_key()).get(
                name,
                key.set,
                icon_theme,
                key.size,
                (color, colors, filtered),
            )
        });
        kept.or_else(|| {
            let icon = Arc::new(load(&NameOnly(name))?);
            let loaded = LoadedIcon {
                set: key.set,
                icon_theme: icon_theme.map(str::to_owned),
                size: key.size,
                color,
                colors,
                filtered,
                icon: Arc::clone(&icon),
            };
            ctx.data_mut(|d| {
                d.get_temp_mut_or_default::<LoadedIcons>(loaded_key())
                    .by_name
                    .entry(name.to_owned())
                    .or_default()
                    .push(loaded);
            });
            Some(icon)
        })
    });
    let own;
    let icon: &IconData = match &named {
        Some(icon) => icon,
        None => {
            own = load(&SvgOnly(provider))?;
            &own
        }
    };
    // Loaded in its colour: keyed as it is, with no second colouring pass.
    match icon {
        IconData::Svg(bytes) => Some(svg_source(ctx, bytes.to_vec())),
        icon => raster_source(ctx, icon),
    }
}

/// [`custom_icon_to_image_source`], wrapped in an `egui::Image` with `alt_text` from the key,
/// as [`to_image`] wraps [`to_image_source`]: the role's `IconRole::name()` or the key's name.
/// `None` where [`custom_icon_to_image_source`] gives `None`.
///
/// A role's icon as the installed theme states it, its set, its icon theme for the scheme
/// egui draws and a size from the theme, drawn in a tint:
///
/// ```no_run
/// use native_theme_egui::egui;
/// use native_theme_egui::icons::{IconContext, IconKey, custom_icon_to_image};
/// use native_theme_egui::{IconRole, ThemeAtlas, icon_size};
///
/// fn warning_icon(ui: &mut egui::Ui) {
///     let Some(atlas) = ThemeAtlas::from_ctx(ui.ctx()) else {
///         return;
///     };
///     let scheme = ui.ctx().theme();
///     let Some(theme) = atlas.resolved_for(scheme) else {
///         return;
///     };
///     let role = IconRole::DialogWarning;
///     // The theme may leave the toolbar's icon size unstated.
///     let Ok(side) = icon_size(theme, IconContext::Toolbar) else {
///         return;
///     };
///     let mut key = IconKey::role(role, atlas.icon_set())
///         .size(side)
///         .tint(ui.visuals().warn_fg_color);
///     if let Some(name) = atlas.icon_theme(scheme) {
///         key = key.icon_theme(name);
///     }
///     if let Some(image) = custom_icon_to_image(ui.ctx(), &role, &key) {
///         ui.add(image.fit_to_exact_size(egui::Vec2::splat(side)));
///     }
/// }
/// ```
#[must_use]
pub fn custom_icon_to_image(
    ctx: &egui::Context,
    provider: &dyn IconProvider,
    key: &IconKey,
) -> Option<egui::Image<'static>> {
    let source = custom_icon_to_image_source(ctx, provider, key)?;
    Some(egui::Image::new(source).alt_text(key.alt_text()))
}

/// [`custom_icon_to_image`] in the greys of the icon's colours (`native_theme::icons::gray_icon`),
/// each pixel as opaque as it was: the picture of a disabled control where the theme draws its
/// icon so (`IconRenderingMode::Grayscale`, as KDE does), for the widgets crate's
/// `Item::icon_disabled` and `Button::image_disabled`, which add the opacity the theme states.
/// Kept as that function keeps an icon.
///
/// An SVG that has no grey as an SVG (`gray_icon`'s errors) is rasterised at the key's size in
/// this window's pixels and those are greyed, with this crate's `svg-rasterize` feature. `None`
/// without it or without a size ([`IconKey::size`]), and where [`custom_icon_to_image`] gives
/// `None`: never the icon in its colours.
#[must_use]
pub fn custom_icon_to_gray_image(
    ctx: &egui::Context,
    provider: &dyn IconProvider,
    key: &IconKey,
) -> Option<egui::Image<'static>> {
    filtered_image(ctx, provider, key, Filter::Gray)
}

/// [`custom_icon_to_image`] with every colour of the icon lightened
/// (`native_theme::icons::lightened_icon`), each pixel as opaque as it was: the picture of a
/// hovered or pressed tool button where the theme draws its icon so
/// (`IconRenderingMode::Lightened`, as KDE does on an auto-raised tool button, kde-more.md K268),
/// for the widgets crate's `Button::image_lightened`, which adds the opacity the theme states.
/// For an icon in its own colours: an icon of one colour takes the colour the theme states,
/// which is lightened already. Kept as that function keeps an icon.
///
/// An SVG that has no lightened form as an SVG (`lightened_icon`'s errors) is rasterised at the
/// key's size in this window's pixels and those are lightened, with this crate's `svg-rasterize`
/// feature. `None` without it or without a size ([`IconKey::size`]), and where
/// [`custom_icon_to_image`] gives `None`: never the icon in its own colours.
#[must_use]
pub fn custom_icon_to_lightened_image(
    ctx: &egui::Context,
    provider: &dyn IconProvider,
    key: &IconKey,
) -> Option<egui::Image<'static>> {
    filtered_image(ctx, provider, key, Filter::Lightened)
}

/// [`custom_icon_to_image`] of an icon drawn in one colour, in `color` alone: for a picture a
/// draw-time tint colours, loaded white (`Color32::WHITE`), as the widgets crate's
/// `Button::image_tint_follows_icon_color` wants it, which a key's tint alone does not give an
/// icon whose own stylesheet sets its colour (Breeze's `current-color-scheme`). An SVG's
/// `currentColor`, its black fills and strokes, or its implicit fill are made `color`
/// (`native_theme::icons::colorize_monochrome_svg`); a system set's glyph is drawn by the OS in
/// the colour as the key's tint asks. `None` where the icon is not so drawn in one colour, so
/// that the caller draws it in its own colours with no tint ([`custom_icon_to_image`]): an SVG
/// that after the colouring still paints a fill, a stroke or a gradient stop in another colour
/// (a grey or a colour written in it, as an attribute or in a style; a gradient), one whose
/// elements take two of Breeze's
/// colour-scheme classes (`ColorScheme-Text` and `ColorScheme-Highlight`, say), and a raster of
/// a freedesktop theme; and where [`custom_icon_to_image`] gives `None`. Not told apart: an
/// element with no fill of its own in an SVG that colours others, which stays black.
///
/// Loaded as [`custom_icon_to_image`] loads the icon in the tint `color`, made opaque: the alpha
/// of `color` is the image's `egui::Image::tint`, so that a translucent colour dims the picture
/// once. The colouring is done once per icon and colour and kept until [`forget_icons`].
#[must_use]
pub fn custom_icon_to_image_in(
    ctx: &egui::Context,
    provider: &dyn IconProvider,
    key: &IconKey,
    color: egui::Color32,
) -> Option<egui::Image<'static>> {
    let [r, g, b, alpha] = color.to_srgba_unmultiplied();
    let opaque = egui::Color32::from_rgb(r, g, b);
    let key = key.clone().tint(opaque);
    let source = match custom_icon_source(ctx, provider, &key, None)? {
        egui::ImageSource::Bytes { uri, bytes } if uri.ends_with(".svg") => {
            let made = in_one_color_kept(ctx, &uri, &bytes, opaque)?;
            svg_source(ctx, made.to_vec())
        }
        source => {
            let drawn_by_os = matches!(key.set, IconSet::SfSymbols | IconSet::SegoeFluent);
            drawn_by_os.then_some(source)?
        }
    };
    Some(
        egui::Image::new(source)
            .alt_text(key.alt_text())
            .tint(egui::Color32::from_white_alpha(alpha)),
    )
}

/// The SVGs [`custom_icon_to_image_in`] coloured, by the URI of the bytes it was given and the
/// colour, each `None` where it is not drawn in one colour; stored under `one_color_key()`,
/// dropped by [`forget_icons`].
#[derive(Clone, Default)]
struct InOneColor {
    by_source: HashMap<SourceInColor, Option<Arc<[u8]>>>,
}

/// The URI of the bytes [`custom_icon_to_image_in`] was given, and the colour's sRGBA.
type SourceInColor = (String, [u8; 4]);

/// The `Context` data key of [`InOneColor`], `Id::unique("native-theme-egui/in-one-color")`.
fn one_color_key() -> egui::Id {
    egui::Id::unique("native-theme-egui/in-one-color")
}

/// [`in_one_color`] of the SVG `bytes` under `uri`, kept in `ctx`'s data.
fn in_one_color_kept(
    ctx: &egui::Context,
    uri: &str,
    bytes: &egui::load::Bytes,
    color: egui::Color32,
) -> Option<Arc<[u8]>> {
    let key = (uri.to_owned(), color.to_array());
    let kept = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<InOneColor>(one_color_key())
            .by_source
            .get(&key)
            .cloned()
    });
    if let Some(kept) = kept {
        return kept;
    }
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let made = in_one_color(bytes, native_theme::Color::from_srgb8(r, g, b, a)).map(Arc::from);
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<InOneColor>(one_color_key())
            .by_source
            .insert(key, made.clone());
    });
    made
}

/// `svg` coloured in `color` (`native_theme::icons::colorize_monochrome_svg`), where it then
/// paints in that colour alone ([`custom_icon_to_image_in`]); `None` otherwise, and for bytes
/// that are not UTF-8.
fn in_one_color(svg: &[u8], color: native_theme::Color) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(svg).ok()?;
    let mut classes = BTreeSet::new();
    for value in values_of(text, "class") {
        classes.extend(
            value
                .split_whitespace()
                .filter(|class| class.starts_with("ColorScheme-")),
        );
    }
    if classes.len() > 1 {
        return None;
    }
    let made = native_theme::icons::colorize_monochrome_svg(svg, color);
    let made_text = std::str::from_utf8(&made).ok()?;
    let [r, g, b, _] = color.to_srgb8();
    let painted = [
        "fill",
        "stroke",
        "stop-color",
        "flood-color",
        "lighting-color",
    ];
    let all_in_color = painted.iter().all(|name| {
        values_of(made_text, name).all(|value| {
            let value = value.trim();
            ["none", "transparent", "inherit"]
                .iter()
                .any(|word| value.eq_ignore_ascii_case(word))
                || rgb_of(value) == Some([r, g, b])
        })
    });
    all_in_color.then_some(made)
}

/// The values `name` takes in `text`, as an attribute (`name="v"`, `name='v'`) or a declaration
/// (`name: v`, ending at `;`, `}` or a quote): the name not preceded by a letter, digit, `-` or
/// `_`, nor followed by one.
fn values_of<'t>(text: &'t str, name: &'t str) -> impl Iterator<Item = &'t str> + 't {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    text.match_indices(name).filter_map(move |(at, _)| {
        let before = text.get(..at)?.chars().next_back();
        if before.is_some_and(part) {
            return None;
        }
        let rest = text.get(at.saturating_add(name.len())..)?;
        if rest.chars().next().is_some_and(part) {
            return None;
        }
        let rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix('=') {
            let after = after.trim_start();
            let quote = after.chars().next().filter(|c| *c == '"' || *c == '\'')?;
            let value = after.get(1..)?;
            return value.split(quote).next();
        }
        let after = rest.strip_prefix(':')?;
        after.split([';', '}', '"', '\'']).next()
    })
}

/// The red, green and blue of a colour written as `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`,
/// `black` or `white`.
fn rgb_of(value: &str) -> Option<[u8; 3]> {
    if value.eq_ignore_ascii_case("black") {
        return Some([0, 0, 0]);
    }
    if value.eq_ignore_ascii_case("white") {
        return Some([255, 255, 255]);
    }
    let digits = value.strip_prefix('#')?;
    let channel = |at: usize, len: usize| {
        let text = digits.get(at..at.saturating_add(len))?;
        let v = u8::from_str_radix(text, 16).ok()?;
        Some(if len == 1 { v.saturating_mul(17) } else { v })
    };
    match digits.len() {
        3 | 4 => Some([channel(0, 1)?, channel(1, 1)?, channel(2, 1)?]),
        6 | 8 => Some([channel(0, 2)?, channel(2, 2)?, channel(4, 2)?]),
        _ => None,
    }
}

/// [`custom_icon_to_image`] through `filter`, an SVG the filter has no SVG form for rasterised at
/// the key's size in this window's pixels.
fn filtered_image(
    ctx: &egui::Context,
    provider: &dyn IconProvider,
    key: &IconKey,
    filter: Filter,
) -> Option<egui::Image<'static>> {
    let ppp = f64::from(ctx.pixels_per_point());
    // The float-to-int `as` cast saturates (§7.1).
    let side = key
        .size
        .map(|points| (f64::from(points) * ppp).round() as u32);
    let source = custom_icon_source(ctx, provider, key, Some(Filtered { filter, side }))?;
    Some(egui::Image::new(source).alt_text(key.alt_text()))
}

/// What an icon's colours are made into.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Filter {
    /// Their greys (`native_theme::icons::gray_icon`).
    Gray,
    /// Each lightened (`native_theme::icons::lightened_icon`).
    Lightened,
}

/// An icon is wanted with its colours made into others.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Filtered {
    filter: Filter,
    /// The physical side an SVG that has no filtered form as an SVG is rasterised at.
    side: Option<u32>,
}

/// `icon` through its filter; an SVG that has no filtered form as an SVG rasterised first, where
/// this crate is built to and the side is told.
fn in_filter(icon: &IconData, filtered: Filtered) -> Option<IconData> {
    let apply = |icon: &IconData| match filtered.filter {
        Filter::Gray => native_theme::icons::gray_icon(icon).ok(),
        Filter::Lightened => native_theme::icons::lightened_icon(icon).ok(),
    };
    let made = apply(icon);
    #[cfg(feature = "svg-rasterize")]
    let made = made.or_else(|| {
        let IconData::Svg(svg) = icon else {
            return None;
        };
        let raster = native_theme::rasterize::rasterize_svg(svg, filtered.side?).ok()?;
        apply(&raster)
    });
    #[cfg(not(feature = "svg-rasterize"))]
    let Filtered { .. } = filtered;
    made
}

/// Drop every icon this crate cached in `ctx`, leaving unrelated application images alone;
/// [`crate::ThemeAtlas::install`] of an atlas other than the installed one calls it, and
/// [`crate::ThemeAtlas::clear`]. Two stores, both required: the `bytes://` URIs
/// are released with `Context::forget_image` (`egui/src/context.rs:3764`), which reaches only
/// the loader caches (`:3771-3780`), and the stored `TextureHandle`s are removed from
/// `ctx.data_mut()`, which is what frees their textures — `forget_image` never reaches a
/// handle this crate stored. The icons [`custom_icon_to_image_source`] loaded go too, so its
/// next call for each loads it again, and so does what [`keep`] holds.
pub fn forget_icons(ctx: &egui::Context) {
    let registry = ctx.data_mut(|d| {
        d.remove::<LoadedIcons>(loaded_key());
        d.remove::<Kept>(kept_key());
        d.remove::<InOneColor>(one_color_key());
        d.remove_temp::<IconRegistry>(handles_key())
    });
    let Some(registry) = registry else { return };
    for uri in &registry.uris {
        ctx.forget_image(uri);
    }
    ctx.data_mut(|d| {
        for uri in &registry.uris {
            d.remove::<egui::TextureHandle>(texture_id(uri));
        }
    });
}

/// egui's clock in whole milliseconds; `0` where it is not a duration (spec §9.4's arithmetic is on
/// `u128`).
fn now_ms(ctx: &egui::Context) -> u128 {
    let seconds = ctx.input(|i| i.time);
    Duration::try_from_secs_f64(seconds)
        .map(|d| d.as_millis())
        .unwrap_or_default()
}

/// The frame index to draw for a frame-animated icon, scheduling one wake-up at the next frame
/// boundary (spec §9.4). The caller hands that frame's `IconData`, `frames[i]`, to
/// [`to_image_source`] under the icon's one key, and the URI follows the frame's bytes (spec §9.2).
/// `None`, scheduling nothing, when the icon is not `AnimatedIcon::Frames` or
/// `reduced_motion` is `true` (pass `atlas.accessibility().reduce_motion`) — draw
/// `AnimatedIcon::first_frame()` then.
#[must_use]
pub fn animated_frame_index(
    ctx: &egui::Context,
    icon: &AnimatedIcon,
    reduced_motion: bool,
) -> Option<usize> {
    if reduced_motion {
        return None;
    }
    let frames = icon.frame_list()?;
    let per_frame = u128::from(icon.frame_duration_ms()?.get());
    let count = u128::try_from(frames.len()).ok()?;
    let cycle = count.checked_mul(per_frame)?;
    let position = now_ms(ctx).checked_rem(cycle)?;
    let index = position.checked_div(per_frame)?;
    let into_frame = position.checked_rem(per_frame)?;
    let until_next = per_frame.checked_sub(into_frame)?;
    ctx.request_repaint_after(Duration::from_millis(u64::try_from(until_next).ok()?));
    usize::try_from(index).ok()
}

/// The rotation angle in radians for a spin-animated icon, repainting every frame (spec §9.4);
/// `None`, scheduling nothing, when the icon is not `AnimatedIcon::Transform` with
/// `TransformAnimation::Spin`, or `reduced_motion` is `true`. Feed to
/// `Image::rotate(angle, Vec2::splat(0.5))` (`egui/src/widgets/image.rs:239-243`), which
/// forces `corner_radius = ZERO` (`:241`).
#[must_use]
pub fn spin_angle(ctx: &egui::Context, icon: &AnimatedIcon, reduced_motion: bool) -> Option<f32> {
    if reduced_motion {
        return None;
    }
    let duration_ms = match icon.animation()? {
        TransformAnimation::Spin { duration_ms, .. } => u128::from(duration_ms.get()),
        _ => return None,
    };
    let position = now_ms(ctx).checked_rem(duration_ms)?;
    ctx.request_repaint();
    // Both values are below 2^32, so the casts lose nothing an angle can show.
    Some(position as f32 / duration_ms as f32 * std::f32::consts::TAU)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use std::borrow::Cow;

    use egui::load::{LoadError, SizeHint};

    // `IconRole`, `IconSet`, `AnimatedIcon`, `TransformAnimation`, `ThemeAtlas` and `IconData`
    // come with the glob: `icons.rs` imports or re-exports each.
    use super::*;
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    use crate::icon_fixture::Child;

    /// A `currentColor` icon that sets no `color` of its own (§9.2).
    const PLAIN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12v12H2z"/></svg>"#;
    /// Breeze's convention: a stylesheet sets `color` per class. Only the `material-icons`
    /// tests use it.
    #[cfg(feature = "material-icons")]
    const BREEZE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><style id="current-color-scheme">.ColorScheme-Text { color:#232629; }</style><path class="ColorScheme-Text" fill="currentColor" d="M2 2h12v12H2z"/></svg>"#;
    /// A full-colour icon: no `currentColor`, no placeholder. Only the `material-icons` tests
    /// use it.
    #[cfg(feature = "material-icons")]
    const FULL_COLOUR: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#e01b24" d="M2 2h12v12H2z"/></svg>"##;

    /// `#rrggbb` of a colour, its alpha left out, as an icon's colour-scheme sheet is written and
    /// `native_theme::icons::fill_current_color` writes an opaque one. Only the `material-icons`
    /// tests and the freedesktop fixture tests use it.
    #[cfg(any(
        feature = "material-icons",
        all(target_os = "linux", feature = "system-icons")
    ))]
    fn hex_rgb(c: Rgba) -> String {
        format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
    }

    fn svg(bytes: &'static [u8]) -> IconData {
        IconData::Svg(Cow::Borrowed(bytes))
    }

    fn rgba(side: u32) -> IconData {
        let n = usize::try_from(side).unwrap() * usize::try_from(side).unwrap() * 4;
        IconData::rgba(side, side, vec![0; n]).unwrap()
    }

    fn bytes_of(source: &egui::ImageSource<'_>) -> (String, Vec<u8>) {
        match source {
            egui::ImageSource::Bytes { uri, bytes } => (uri.to_string(), bytes.to_vec()),
            _ => panic!("expected ImageSource::Bytes"),
        }
    }

    /// adwaita's two variants, whose text colours differ (asserted). Only the
    /// `material-icons` test uses it, so it is compiled with that feature alone.
    #[cfg(feature = "material-icons")]
    fn two_variant_atlas() -> Result<ThemeAtlas, crate::Unmapped> {
        let atlas = crate::install_tests::preset_atlas(native_theme::Preset::Adwaita)?;
        assert_ne!(
            atlas.text_color(egui::Theme::Light),
            atlas.text_color(egui::Theme::Dark)
        );
        Ok(atlas)
    }

    #[derive(Debug)]
    struct Provider {
        name: Option<&'static str>,
        svg: Option<&'static [u8]>,
    }

    impl IconProvider for Provider {
        fn icon_name(&self, _: IconSet) -> Option<&str> {
            self.name
        }
        fn icon_svg(&self, _: IconSet) -> Option<Cow<'static, [u8]>> {
            self.svg.map(Cow::Borrowed)
        }
    }

    /// T9: the URI this crate produces is one the installed SVG loader accepts. The check goes
    /// through `Context::try_load_image`, which swallows each loader's `NotSupported` and falls
    /// through to `NoMatchingImageLoader` (`egui/src/context.rs:3873-3885`); `include_bytes` is
    /// what `ImageSource::Bytes` does when an `Image` loads it (`egui/src/widgets/image.rs:642`).
    #[test]
    fn a_produced_svg_uri_is_one_the_svg_loader_accepts() {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let key = IconKey::role(IconRole::DialogWarning, IconSet::Lucide);
        let (uri, bytes) = bytes_of(&to_image_source(&ctx, &key, &svg(PLAIN)).unwrap());
        assert!(
            uri.starts_with("bytes://native-theme/") && uri.ends_with(".svg"),
            "{uri}"
        );
        assert!(egui::load::has_extension(&uri, "svg"));
        assert!(!uri.contains('#'));
        ctx.include_bytes(uri.clone(), bytes);
        let result = ctx.try_load_image(&uri, SizeHint::Width(16));
        assert!(
            !matches!(result, Err(LoadError::NoMatchingImageLoader { .. })),
            "no loader accepted {uri}"
        );
        assert!(!matches!(result, Err(LoadError::NoImageLoaders)));
        // A raster icon's URI has no extension: it names a texture, and no loader reads it.
        // `super::uri`: the local `uri` above shadows the function.
        assert!(!super::uri(&rgba(2)).contains('.'));
    }

    /// T9, per-scheme icon theme: kde-breeze names `breeze` for light and `breeze-dark` for
    /// dark (its 0.8.0 builder, `icons.theme`).
    #[test]
    fn the_icon_theme_is_per_scheme() -> Result<(), crate::Unmapped> {
        let atlas = crate::install_tests::preset_atlas(native_theme::Preset::KdeBreeze)?;
        assert_eq!(atlas.icon_theme(egui::Theme::Light), Some("breeze"));
        assert_eq!(atlas.icon_theme(egui::Theme::Dark), Some("breeze-dark"));
        Ok(())
    }

    /// T9, tint: baked into a bundled `currentColor` icon's bytes; absent, the bytes are the payload's.
    #[cfg(feature = "lucide-icons")]
    #[test]
    fn a_tint_is_baked_into_a_bundled_icons_bytes() {
        let ctx = egui::Context::default();
        let icon = native_theme::icons::LucideLoader::new(IconRole::DialogWarning)
            .load()
            .unwrap();
        assert!(
            std::str::from_utf8(icon.bytes())
                .unwrap()
                .contains("currentColor")
        );
        let tinted = IconKey::role(IconRole::DialogWarning, IconSet::Lucide)
            .tint(egui::Color32::from_rgb(0x12, 0x34, 0x56));
        let (tinted_uri, bytes) = bytes_of(&to_image_source(&ctx, &tinted, &icon).unwrap());
        let text = String::from_utf8(bytes).unwrap();
        assert!(
            text.contains("#123456") && !text.contains("currentColor"),
            "{text}"
        );
        let plain = IconKey::role(IconRole::DialogWarning, IconSet::Lucide);
        let (plain_uri, bytes) = bytes_of(&to_image_source(&ctx, &plain, &icon).unwrap());
        assert_eq!(bytes, icon.bytes());
        assert_ne!(tinted_uri, plain_uri);
    }

    /// An icon loaded in a translucent colour is dimmed by its alpha once: the picture is made
    /// in the colour opaque and the alpha is its tint. With the alpha in the bytes too it was
    /// laid by the load and by the colouring, 0.3 drawn as 0.09.
    #[cfg(feature = "material-icons")]
    #[test]
    fn a_translucent_colour_dims_an_icon_once() -> Result<(), Box<dyn std::error::Error>> {
        let ctx = egui::Context::default();
        let provider = Provider {
            name: None,
            svg: Some(PLAIN),
        };
        let key = IconKey::name("brand-mark", IconSet::Material);
        // channels the premultiplied colour gives back unrounded
        let opaque = egui::Color32::from_rgb(0xff, 0, 0xff);
        let faint = egui::Color32::from_rgba_unmultiplied(0xff, 0, 0xff, 0x4d);
        let in_color =
            |color| custom_icon_to_image_in(&ctx, &provider, &key, color).ok_or("the icon");
        let (plain, dimmed) = (in_color(opaque)?, in_color(faint)?);
        assert_eq!(
            bytes_of(&dimmed.source(&ctx)),
            bytes_of(&plain.source(&ctx)),
            "the alpha is in the picture"
        );
        assert_eq!(plain.image_options().tint, egui::Color32::WHITE);
        assert_eq!(
            dimmed.image_options().tint,
            egui::Color32::from_white_alpha(0x4d)
        );
        Ok(())
    }

    /// T9, the URI follows the bytes: frames, the load colour per scheme, a full-colour icon,
    /// a Breeze-style icon, a provider's differing bytes.
    #[cfg(feature = "material-icons")]
    #[test]
    fn the_uri_follows_the_bytes() -> Result<(), crate::Unmapped> {
        let ctx = egui::Context::default();

        // Two frames of the Material indicator, `material_spinner` (`native-theme/src/spinners.rs:145-148`),
        // an `AnimatedIcon::Frames` (`material_spinner_is_frames`, `:198-208`), under one key.
        let indicator = native_theme::icons::load_icon_indicator(IconSet::Material, None).unwrap();
        let frames = indicator
            .frame_list()
            .expect("the Material indicator is frame-animated");
        let key = IconKey::role(IconRole::DialogInfo, IconSet::Material);
        let (frame_0, _) = bytes_of(&to_image_source(&ctx, &key, frames.first()).unwrap());
        let (frame_1, _) = bytes_of(&to_image_source(&ctx, &key, frames.get(1).unwrap()).unwrap());
        assert_ne!(frame_0, frame_1);

        // The same freedesktop key under both schemes of a two-variant atlas.
        let atlas = two_variant_atlas()?;
        atlas.install(&ctx);
        let key = IconKey::name("edit-copy", IconSet::Freedesktop);
        ctx.set_theme(egui::Theme::Light);
        let (light_uri, light_bytes) = bytes_of(&to_image_source(&ctx, &key, &svg(PLAIN)).unwrap());
        ctx.set_theme(egui::Theme::Dark);
        let (dark_uri, dark_bytes) = bytes_of(&to_image_source(&ctx, &key, &svg(PLAIN)).unwrap());
        assert_ne!(light_uri, dark_uri);
        for (theme, bytes) in [
            (egui::Theme::Light, light_bytes),
            (egui::Theme::Dark, dark_bytes),
        ] {
            let hex = atlas.text_color(theme).map(hex_rgb);
            let text = String::from_utf8(bytes).unwrap();
            assert!(
                hex.is_some_and(|hex| text.contains(&hex)) && !text.contains("currentColor"),
                "{theme:?}: {text}"
            );
        }

        // A full-colour icon: one URI, bytes untouched.
        ctx.set_theme(egui::Theme::Light);
        let (full_light, bytes) =
            bytes_of(&to_image_source(&ctx, &key, &svg(FULL_COLOUR)).unwrap());
        assert_eq!(bytes, FULL_COLOUR);
        ctx.set_theme(egui::Theme::Dark);
        let (full_dark, _) = bytes_of(&to_image_source(&ctx, &key, &svg(FULL_COLOUR)).unwrap());
        assert_eq!(full_light, full_dark);

        // A Breeze-style icon whose stylesheet sets `color`: handed on unchanged, one URI.
        let (breeze_dark, bytes) = bytes_of(&to_image_source(&ctx, &key, &svg(BREEZE)).unwrap());
        assert_eq!(bytes, BREEZE);
        ctx.set_theme(egui::Theme::Light);
        let (breeze_light, _) = bytes_of(&to_image_source(&ctx, &key, &svg(BREEZE)).unwrap());
        assert_eq!(breeze_light, breeze_dark);
        assert_eq!(breeze_light, uri(&svg(BREEZE)));

        // A provider returning different bytes for the same name yields different URIs.
        let key = IconKey::name("brand-mark", IconSet::Material);
        let first = Provider {
            name: None,
            svg: Some(FULL_COLOUR),
        };
        let second = Provider {
            name: None,
            svg: Some(PLAIN),
        };
        let (u1, _) = bytes_of(&custom_icon_to_image_source(&ctx, &first, &key).unwrap());
        let (u2, _) = bytes_of(&custom_icon_to_image_source(&ctx, &second, &key).unwrap());
        assert_ne!(u1, u2);
        Ok(())
    }

    /// T9, provider: the provider's bytes are what the URI hashes.
    #[cfg(feature = "material-icons")]
    #[test]
    fn a_providers_bytes_are_what_the_uri_hashes() {
        let ctx = egui::Context::default();
        let provider = Provider {
            name: None,
            svg: Some(FULL_COLOUR),
        };
        let key = IconKey::name("brand-mark", IconSet::Material);
        let (u, bytes) = bytes_of(&custom_icon_to_image_source(&ctx, &provider, &key).unwrap());
        assert_eq!(u, uri(&svg(FULL_COLOUR)));
        assert_eq!(bytes, FULL_COLOUR);
    }

    /// T9, converters: `None` wherever epaint would assert (§9.3).
    #[test]
    fn to_color_image_refuses_what_epaint_would_assert_on() {
        assert!(to_color_image(&IconData::rgba(0, 4, vec![]).unwrap()).is_none());
        assert!(to_color_image(&IconData::rgba(4, 0, vec![]).unwrap()).is_none());
        // An overflowing size and a buffer of another length are refused by the core.
        assert!(IconData::rgba(u32::MAX, u32::MAX, vec![]).is_none());
        assert!(IconData::rgba(2, 2, vec![0; 15]).is_none());
        assert!(to_color_image(&svg(PLAIN)).is_none());
        assert!(to_color_image(&rgba(2)).is_some());
    }

    /// §13 T8 (c) — §9.3: a side above `max_texture_side` (2048 on a bare `Context`,
    /// `egui/src/input_state/mod.rs:268`, `:349`) is a deliberate `None`, from `to_image_source`
    /// and `to_image` alike, not `load_texture`'s `debug_assert!` (`egui/src/context.rs:2399-2405`).
    #[test]
    fn t8c_an_oversized_raster_icon_is_none() {
        let ctx = egui::Context::default();
        let max = ctx.input(|i| i.max_texture_side);
        let side = u32::try_from(max).unwrap() + 1;
        let icon = IconData::rgba(side, 1, vec![0; usize::try_from(side).unwrap() * 4]).unwrap();
        let key = IconKey::name("raster", IconSet::Freedesktop);
        assert!(to_image_source(&ctx, &key, &icon).is_none());
        assert!(to_image(&ctx, &key, &icon).is_none());
    }

    /// T9, animation: `None` under reduced motion and for the other variant, else in range.
    #[cfg(feature = "material-icons")]
    #[test]
    fn animation_helpers_answer_none_under_reduced_motion_and_for_the_other_variant() {
        // No pass is needed: `ctx.input(|i| i.time)` reads the bare `Context`'s input state.
        let ctx = egui::Context::default();
        let frames = native_theme::icons::load_icon_indicator(IconSet::Material, None).unwrap();
        let spin = AnimatedIcon::transform(
            svg(PLAIN),
            TransformAnimation::Spin {
                duration_ms: std::num::NonZeroU32::new(800).unwrap(),
            },
        );
        assert!(animated_frame_index(&ctx, &frames, true).is_none());
        assert!(animated_frame_index(&ctx, &spin, false).is_none());
        let index = animated_frame_index(&ctx, &frames, false).unwrap();
        assert!(index < frames.frame_list().unwrap().len());
        assert!(spin_angle(&ctx, &spin, true).is_none());
        assert!(spin_angle(&ctx, &frames, false).is_none());
        assert!(spin_angle(&ctx, &spin, false).unwrap().is_finite());
    }

    /// What [`keep`] holds is one value an id, of the type asked for, until [`forget_icons`].
    #[test]
    fn kept_values_go_with_the_icons() {
        let ctx = egui::Context::default();
        let id = egui::Id::unique("a widget's");
        assert!(kept::<u32>(&ctx, id).is_none());
        let first = Arc::new(1_u32);
        keep(&ctx, id, Arc::clone(&first));
        assert!(Arc::ptr_eq(&kept::<u32>(&ctx, id).unwrap(), &first));
        assert!(kept::<String>(&ctx, id).is_none(), "another type");
        keep(&ctx, id, Arc::new(2_u32));
        assert_eq!(Arc::strong_count(&first), 1, "replaced");
        let second = Arc::downgrade(&kept::<u32>(&ctx, id).unwrap());
        forget_icons(&ctx);
        assert!(second.upgrade().is_none() && kept::<u32>(&ctx, id).is_none());
    }

    /// T9's `forget_icons` clause: the icons' textures and SVG bytes go, the application's stay.
    #[test]
    fn forget_icons_frees_only_this_crates_textures() {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let before = ctx.tex_manager().read().num_allocated();
        let app_texture = ctx.load_texture(
            "app-own",
            egui::ColorImage::example(),
            egui::TextureOptions::LINEAR,
        );
        ctx.include_bytes("bytes://app/own.svg", PLAIN);
        let key = IconKey::name("raster", IconSet::Freedesktop);
        let source = to_image_source(&ctx, &key, &rgba(4)).unwrap();
        assert!(matches!(source, egui::ImageSource::Texture(_)));
        assert_eq!(ctx.tex_manager().read().num_allocated(), before + 2);
        // A second call reuses the stored handle: no second upload.
        let _again = to_image_source(&ctx, &key, &rgba(4)).unwrap();
        assert_eq!(ctx.tex_manager().read().num_allocated(), before + 2);
        // An SVG icon's bytes reach the loaders as an `Image` hands them over
        // (`egui/src/widgets/image.rs:642`).
        let svg_key = IconKey::role(IconRole::DialogWarning, IconSet::Lucide);
        let (svg_uri, svg_bytes) = bytes_of(&to_image_source(&ctx, &svg_key, &svg(PLAIN)).unwrap());
        ctx.include_bytes(svg_uri.clone(), svg_bytes);
        assert!(ctx.try_load_bytes(&svg_uri).is_ok());
        forget_icons(&ctx);
        assert!(
            ctx.try_load_bytes(&svg_uri).is_err(),
            "the icon's SVG bytes went"
        );
        assert_eq!(
            ctx.tex_manager().read().num_allocated(),
            before + 1,
            "the icon went, the app's stayed"
        );
        assert!(
            ctx.try_load_bytes("bytes://app/own.svg").is_ok(),
            "the app's bytes stayed"
        );
        assert!(ctx.data(|d| d.get_temp::<IconRegistry>(handles_key()).is_none()));
        drop(app_texture);
        assert_eq!(ctx.tex_manager().read().num_allocated(), before);
    }

    /// An icon no theme holds is `None`; nothing is substituted.
    #[test]
    fn an_icon_no_theme_holds_is_none_and_nothing_is_substituted() {
        let ctx = egui::Context::default();
        let provider = Provider {
            name: Some("native-theme-egui-no-such-icon"),
            svg: None,
        };
        let unknown_theme = IconKey::name("native-theme-egui-no-such-icon", IconSet::Freedesktop)
            .icon_theme("native-theme-egui-no-such-theme");
        assert!(custom_icon_to_image_source(&ctx, &provider, &unknown_theme).is_none());
        let system_theme = IconKey::name("native-theme-egui-no-such-icon", IconSet::Freedesktop);
        assert!(custom_icon_to_image_source(&ctx, &provider, &system_theme).is_none());
        let bundled = IconKey::name("native-theme-egui-no-such-icon", IconSet::Material);
        assert!(custom_icon_to_image_source(&ctx, &provider, &bundled).is_none());
    }

    /// A provider's own SVG for a system set it names no icon in, or that the platform cannot
    /// load, is the icon, coloured as a monochrome icon (`colorize_monochrome_svg`, which fills
    /// this SVG's implicit black) in the colour [`custom_icon_to_image_source`] loads a system
    /// set in: the tint, else the text colour of the installed atlas. That holds for a
    /// freedesktop key too: the whole SVG is coloured, not only a `currentColor` it sets no
    /// colour for. A bundled set's is untouched without a tint, as [`IconKey::tint`] says, and
    /// coloured with one.
    #[test]
    fn a_providers_own_svg_takes_the_colour_its_set_loads_in() -> Result<(), crate::Unmapped> {
        const MONOCHROME: &[u8] =
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M2 2h12v12H2z"/></svg>"#;
        let ctx = egui::Context::default();
        let atlas = crate::install_tests::preset_atlas(native_theme::Preset::Adwaita)?;
        atlas.install(&ctx);
        ctx.set_theme(egui::Theme::Light);
        let text = atlas.text_color(egui::Theme::Light);
        let tint = egui::Color32::from_rgb(0x12, 0x34, 0x56);
        let provider = Provider {
            name: None,
            svg: Some(MONOCHROME),
        };
        let loaded = |key: &IconKey| {
            let source = custom_icon_to_image_source(&ctx, &provider, key)
                .unwrap_or_else(|| panic!("{key:?} loaded nothing"));
            bytes_of(&source).1
        };
        // The provider names no icon in any set (`name: None`), so no set's loader is asked and
        // its own SVG is the icon on every platform, macOS and Windows included.
        for set in [
            IconSet::Freedesktop,
            IconSet::SfSymbols,
            IconSet::SegoeFluent,
        ] {
            let key = IconKey::name("brand-mark", set);
            assert_eq!(
                Some(loaded(&key)),
                text.map(|text| {
                    native_theme::icons::colorize_monochrome_svg(MONOCHROME, text.into())
                }),
                "{set:?}"
            );
            assert_eq!(
                loaded(&key.tint(tint)),
                native_theme::icons::colorize_monochrome_svg(
                    MONOCHROME,
                    Rgba::new(0x12, 0x34, 0x56, 0xff).into()
                ),
                "{set:?}"
            );
        }
        for set in [IconSet::Material, IconSet::Lucide] {
            let key = IconKey::name("brand-mark", set);
            assert_eq!(loaded(&key), MONOCHROME, "{set:?}");
            assert_eq!(
                loaded(&key.tint(tint)),
                native_theme::icons::colorize_monochrome_svg(
                    MONOCHROME,
                    Rgba::new(0x12, 0x34, 0x56, 0xff).into()
                ),
                "{set:?}"
            );
        }
        Ok(())
    }

    /// Names one freedesktop icon for every set, as [`Provider`] does, and has no SVG.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    fn named(name: &'static str) -> Provider {
        Provider {
            name: Some(name),
            svg: None,
        }
    }

    /// An icon in Breeze's form, two classes of whose `current-color-scheme` sheet it is drawn
    /// in: the text and the highlight.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    const TWO_CLASSES: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><style id="current-color-scheme">.ColorScheme-Text { color:#232629; } .ColorScheme-Highlight { color:#3daee9; }</style><path class="ColorScheme-Text" style="fill:currentColor" d="M2 2h12v6H2z"/><path class="ColorScheme-Highlight" style="fill:currentColor" d="M2 8h12v6H2z"/></svg>"#;

    /// Whether `svg` is `want` with more rules at the end of its sheet, as native-theme writes one
    /// for each class the sheet has none of.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    fn is_with_more_classes(svg: &str, want: &str) -> bool {
        want.split_once("</style>").is_some_and(|(sheet, shapes)| {
            svg.starts_with(sheet) && svg.ends_with(&format!("</style>{shapes}"))
        })
    }

    /// A disabled control's picture is the icon in the greys of its colours, under a URI of its
    /// own; one that has no grey as an SVG (a rule for `*`) is its greyed pixels at the
    /// size it is drawn at, or nothing without the rasteriser, never in its colours.
    #[test]
    fn a_gray_image_is_the_icons_greys() -> Result<(), Box<dyn std::error::Error>> {
        const RED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#d42235" d="M0 0h16v16H0z"/></svg>"##;
        const STYLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><style>* { opacity: 1 }</style><path fill="#d42235" d="M0 0h16v16H0z"/></svg>"##;
        let ctx = egui::Context::default();
        ctx.set_zoom_factor(1.5);
        let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
        out.textures_delta.clear();
        let own = |svg| Provider {
            name: None,
            svg: Some(svg),
        };
        let key = IconKey::name("red", IconSet::Material).size(16.0);
        let plain = custom_icon_to_image_source(&ctx, &own(RED), &key).ok_or("the icon")?;
        let gray = custom_icon_to_gray_image(&ctx, &own(RED), &key).ok_or("its greys")?;
        let (uri, bytes) = bytes_of(&gray.source(&ctx));
        let want = native_theme::icons::gray_icon(&svg(RED))?;
        assert_eq!(bytes, want.bytes());
        assert_ne!(uri, bytes_of(&plain).0);

        assert!(
            native_theme::icons::gray_icon(&svg(STYLED)).is_err(),
            "the premise"
        );
        let gray = custom_icon_to_gray_image(&ctx, &own(STYLED), &key);
        #[cfg(feature = "svg-rasterize")]
        {
            let gray = gray.ok_or("its greyed pixels")?;
            let egui::ImageSource::Texture(texture) = gray.source(&ctx) else {
                return Err("not a raster".into());
            };
            assert_eq!(texture.size, egui::vec2(24.0, 24.0), "16 points at 1.5");
            let grays = Filtered {
                filter: Filter::Gray,
                side: Some(24),
            };
            let raster = in_filter(&svg(STYLED), grays).ok_or("a raster")?;
            let pixel = raster.bytes().get(..4).ok_or("a pixel")?;
            assert_eq!(pixel, [98, 98, 98, 255], "the grey of #d42235");
        }
        #[cfg(not(feature = "svg-rasterize"))]
        assert!(gray.is_none());
        Ok(())
    }

    /// A hovered tool button's picture where the theme draws its icon lightened (K268) is the
    /// icon with its colours lightened, under a URI of its own, neither the plain nor the grey
    /// one; one that has no lightened form as an SVG (a rule for `*`) is its lightened pixels at
    /// the size it is drawn at, each `icons::lightened` of the icon's colour, or nothing without
    /// the rasteriser, never in its colours.
    #[test]
    fn a_lightened_image_is_the_icons_colours_lightened() -> Result<(), Box<dyn std::error::Error>>
    {
        const RED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#d42235" d="M0 0h16v16H0z"/></svg>"##;
        const STYLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><style>* { opacity: 1 }</style><path fill="#d42235" d="M0 0h16v16H0z"/></svg>"##;
        let ctx = egui::Context::default();
        ctx.set_zoom_factor(1.5);
        let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
        out.textures_delta.clear();
        let own = |svg| Provider {
            name: None,
            svg: Some(svg),
        };
        let key = IconKey::name("red", IconSet::Material).size(16.0);
        let plain = custom_icon_to_image_source(&ctx, &own(RED), &key).ok_or("the icon")?;
        let gray = custom_icon_to_gray_image(&ctx, &own(RED), &key).ok_or("its greys")?;
        let light =
            custom_icon_to_lightened_image(&ctx, &own(RED), &key).ok_or("its lightened colours")?;
        let (uri, bytes) = bytes_of(&light.source(&ctx));
        let want = native_theme::icons::lightened_icon(&svg(RED))?;
        assert_eq!(bytes, want.bytes());
        assert_ne!(uri, bytes_of(&plain).0);
        assert_ne!(uri, bytes_of(&gray.source(&ctx)).0);

        assert!(
            native_theme::icons::lightened_icon(&svg(STYLED)).is_err(),
            "the premise"
        );
        let light = custom_icon_to_lightened_image(&ctx, &own(STYLED), &key);
        #[cfg(feature = "svg-rasterize")]
        {
            let light = light.ok_or("its lightened pixels")?;
            let egui::ImageSource::Texture(texture) = light.source(&ctx) else {
                return Err("not a raster".into());
            };
            assert_eq!(texture.size, egui::vec2(24.0, 24.0), "16 points at 1.5");
            let lit = Filtered {
                filter: Filter::Lightened,
                side: Some(24),
            };
            let raster = in_filter(&svg(STYLED), lit).ok_or("a raster")?;
            let pixel = raster.bytes().get(..4).ok_or("a pixel")?;
            let red = native_theme::Color::from_srgb8(0xd4, 0x22, 0x35, 0xff);
            let want = native_theme::icons::lightened(red).to_srgb8();
            assert_eq!(pixel, want, "#d42235 lightened");
            assert_ne!(want, red.to_srgb8(), "the premise");
        }
        #[cfg(not(feature = "svg-rasterize"))]
        assert!(light.is_none());
        Ok(())
    }

    /// E17: an icon of a theme that follows the colour scheme (`FollowsColorScheme`, as Breeze)
    /// is drawn in the colours of the theme egui draws, two URIs for the two schemes; a selected
    /// one in the colours KDE's icon loader swaps for it. The same icon of a theme that does not
    /// follow it keeps its own, and is one URI, selected or not. The themes are fixtures in a
    /// child process ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn a_breeze_icon_takes_the_schemes_colours() -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::tests::a_breeze_icon_takes_the_schemes_colours";
        if crate::icon_fixture::in_child() {
            let ctx = egui::Context::default();
            let hex = |c: native_theme::Color| {
                let [r, g, b, _] = c.to_srgb8();
                format!("#{r:02x}{g:02x}{b:02x}")
            };
            // Colours no theme and no icon file has, so that each case shows where its came from.
            let breeze = native_theme::Theme::preset(native_theme::Preset::KdeBreeze);
            let [mut light, light_inactive, mut dark, dark_inactive] =
                crate::install_tests::schemes(&breeze);
            for (r, red) in [(&mut light, 0x10), (&mut dark, 0x20)] {
                let of = |blue| native_theme::Color::from_srgb8(red, 0x77, blue, 0xff);
                r.colors.window.foreground = Some(of(1));
                r.colors.selection.background = of(2);
                r.colors.selection.foreground = of(3);
            }
            let atlas = crate::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
            atlas.install(&ctx);
            let loaded = |key: &IconKey| {
                custom_icon_to_image_source(&ctx, &named("edit-copy"), key)
                    .map(|source| bytes_of(&source))
                    .ok_or("the fixture theme has the icon")
            };
            let mut uris = BTreeSet::new();
            for scheme in [egui::Theme::Light, egui::Theme::Dark] {
                ctx.set_theme(scheme);
                let colors = &atlas.resolved_for(scheme).ok_or("a theme")?.colors;
                let text = colors.window.foreground.ok_or("the window's text")?;
                let (highlight, over) = (colors.selection.background, colors.selection.foreground);
                let key = IconKey::name("edit-copy", IconSet::Freedesktop);
                for (selected, text, highlight) in [(false, text, highlight), (true, over, over)] {
                    let (uri, bytes) = loaded(&key.clone().selected(selected))?;
                    let want = TWO_CLASSES
                        .replace("#232629", &hex(text))
                        .replace("#3daee9", &hex(highlight));
                    let svg_text = String::from_utf8(bytes)?;
                    assert!(
                        is_with_more_classes(&svg_text, &want),
                        "{scheme:?} {selected}: {svg_text}"
                    );
                    uris.insert(uri);
                    let plain = key.clone().icon_theme("plain").selected(selected);
                    let (uri, bytes) = loaded(&plain)?;
                    assert_eq!(String::from_utf8(bytes)?, TWO_CLASSES);
                    assert_eq!(uri, super::uri(&svg(TWO_CLASSES.as_bytes())));
                }
            }
            assert_eq!(
                uris.len(),
                4,
                "each scheme its own, the selected another: {uris:?}"
            );
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("schemed"), |icons| {
            for name in ["schemed", "plain"] {
                let files = [("edit-copy", TWO_CLASSES)];
                crate::icon_fixture::write_scalable_theme(icons, name, &files)?;
            }
            crate::icon_fixture::follow_color_scheme(icons, "schemed")
        })?;
        Ok(())
    }

    /// E17: an icon without a `current-color-scheme` sheet has the bytes and the URI it had
    /// before the colours were asked for: its `currentColor` in the atlas's text colour, selected
    /// or not, also in a theme that follows the colour scheme.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn an_icon_without_the_sheet_keeps_its_uri() -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::tests::an_icon_without_the_sheet_keeps_its_uri";
        const BARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12v12H2z"/></svg>"#;
        if crate::icon_fixture::in_child() {
            let ctx = egui::Context::default();
            let atlas = crate::install_tests::preset_atlas(native_theme::Preset::KdeBreeze)?;
            atlas.install(&ctx);
            for scheme in [egui::Theme::Light, egui::Theme::Dark] {
                ctx.set_theme(scheme);
                let text = atlas.text_color(scheme).ok_or("the text colour")?;
                let want = BARE.replace("currentColor", &hex_rgb(text));
                let want = uri(&IconData::Svg(Cow::Owned(want.into_bytes())));
                let key = IconKey::name("bare", IconSet::Freedesktop);
                for key in [key.clone(), key.selected(true)] {
                    let source = custom_icon_to_image_source(&ctx, &named("bare"), &key)
                        .ok_or("the fixture theme has the icon")?;
                    assert_eq!(bytes_of(&source).0, want, "{key:?}");
                }
            }
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("schemed"), |icons| {
            crate::icon_fixture::write_scalable_theme(icons, "schemed", &[("bare", BARE)])?;
            crate::icon_fixture::follow_color_scheme(icons, "schemed")
        })?;
        Ok(())
    }

    /// In an icon theme that follows the colour scheme, an icon with Breeze's
    /// `current-color-scheme` sheet takes the theme's colours, not the tint, and a full-colour
    /// one keeps its palette; one whose `currentColor` nothing in it resolves takes the tint,
    /// else the atlas's text colour. The theme is a fixture in a child process
    /// ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn a_freedesktop_custom_icon_is_coloured_where_it_sets_no_colour()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str =
            "icons::tests::a_freedesktop_custom_icon_is_coloured_where_it_sets_no_colour";
        const STYLED: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><style id="current-color-scheme">.ColorScheme-Text { color:#232629; }</style><path class="ColorScheme-Text" style="fill:currentColor" d="M2 2h12v12H2z"/></svg>"#;
        // Breeze's `places/32/folder.svg` in shape: its body `fill:currentColor`, the accent
        // its stylesheet states, under a fill of its own.
        const FULL_COLOUR: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><style>.ColorScheme-Accent { color: #3daee9 }</style><path style="fill:currentColor" class="ColorScheme-Accent" d="M2 3h12l2 2h14v24H1V10h1z"/><path style="fill:#ffffff;fill-opacity:0.2" d="M14 3l1 3h15V5H16z"/></svg>"##;
        const BARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12v12H2z"/></svg>"#;
        if crate::icon_fixture::in_child() {
            let ctx = egui::Context::default();
            let atlas = crate::install_tests::preset_atlas(native_theme::Preset::Adwaita)?;
            atlas.install(&ctx);
            ctx.set_theme(egui::Theme::Light);
            let text = atlas
                .text_color(egui::Theme::Light)
                .ok_or("the atlas states no text colour")?;
            assert!(text.a < u8::MAX, "the case: a translucent text");
            // a style sheet is written without the alpha, as KDE's icon loader writes one
            let sheet = hex_rgb(text);
            let text = format!("{sheet}{:02x}", text.a);
            let tint = egui::Color32::from_rgb(0x12, 0x34, 0x56);
            let loaded = |icon: &'static str, key: &IconKey| {
                custom_icon_to_image_source(&ctx, &named(icon), key)
                    .map(|source| String::from_utf8_lossy(&bytes_of(&source).1).into_owned())
                    .ok_or_else(|| format!("the fixture theme has no {icon}"))
            };
            let styled = STYLED.replace("#232629", &sheet);
            assert_ne!(styled, STYLED, "the premise");
            let key = IconKey::name("styled", IconSet::Freedesktop);
            for key in [key.clone(), key.tint(tint)] {
                let drawn = loaded("styled", &key)?;
                assert!(is_with_more_classes(&drawn, &styled), "{drawn}");
            }
            let key = IconKey::name("full-colour", IconSet::Freedesktop);
            for key in [key.clone(), key.tint(tint)] {
                assert_eq!(loaded("full-colour", &key)?, FULL_COLOUR);
            }
            let key = IconKey::name("bare", IconSet::Freedesktop);
            assert_eq!(loaded("bare", &key)?, BARE.replace("currentColor", &text));
            assert_eq!(
                loaded("bare", &key.tint(tint))?,
                BARE.replace("currentColor", "#123456")
            );
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("colours"), |icons| {
            crate::icon_fixture::write_scalable_theme(
                icons,
                "colours",
                &[
                    ("styled", STYLED),
                    ("full-colour", FULL_COLOUR),
                    ("bare", BARE),
                ],
            )?;
            crate::icon_fixture::follow_color_scheme(icons, "colours")
        })?;
        Ok(())
    }

    /// A custom freedesktop icon comes from the icon theme its key names
    /// ([`IconKey::icon_theme`]), not from the system's. The themes are fixtures in a child
    /// process ([`crate::icon_fixture`]), the system's `system`.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn a_custom_icon_comes_from_the_icon_theme_its_key_names()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::tests::a_custom_icon_comes_from_the_icon_theme_its_key_names";
        const SYSTEM: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#3daee9" d="M2 2h12v12H2z"/></svg>"##;
        const CHOSEN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#e01b24" d="M2 2h12v12H2z"/></svg>"##;
        if crate::icon_fixture::in_child() {
            let ctx = egui::Context::default();
            let loaded = |key: &IconKey| {
                custom_icon_to_image_source(&ctx, &named("folder"), key)
                    .map(|source| String::from_utf8_lossy(&bytes_of(&source).1).into_owned())
                    .ok_or("no folder")
            };
            let key = IconKey::name("folder", IconSet::Freedesktop);
            assert_eq!(loaded(&key.clone().icon_theme("chosen"))?, CHOSEN);
            assert_eq!(loaded(&key)?, SYSTEM);
            let only_chosen = IconKey::name("only-chosen", IconSet::Freedesktop);
            assert!(
                custom_icon_to_image_source(&ctx, &named("only-chosen"), &only_chosen).is_none(),
                "an icon the system's theme lacks is not taken from another"
            );
            assert_eq!(
                custom_icon_to_image_source(
                    &ctx,
                    &named("only-chosen"),
                    &only_chosen.icon_theme("chosen")
                )
                .map(|source| bytes_of(&source).1),
                Some(CHOSEN.as_bytes().to_vec())
            );
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("system"), |icons| {
            crate::icon_fixture::write_scalable_theme(icons, "system", &[("folder", SYSTEM)])?;
            crate::icon_fixture::write_scalable_theme(
                icons,
                "chosen",
                &[("folder", CHOSEN), ("only-chosen", CHOSEN)],
            )
        })?;
        Ok(())
    }

    /// M7-13: a provider's named icon is loaded once per icon theme, size and colour and kept
    /// until [`forget_icons`]: the fixture's file, rewritten after the first load, is read
    /// again only in another colour and after `forget_icons`. The theme is a fixture in a
    /// child process ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn a_named_custom_icon_is_loaded_once_until_forget_icons()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::tests::a_named_custom_icon_is_loaded_once_until_forget_icons";
        const FIRST: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#3daee9" d="M2 2h12v12H2z"/></svg>"##;
        const SECOND: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#e01b24" d="M2 2h12v12H2z"/></svg>"##;
        if let Some(icons) = crate::icon_fixture::icons_dir() {
            let ctx = egui::Context::default();
            let loaded = |key: &IconKey| {
                custom_icon_to_image_source(&ctx, &named("folder"), key)
                    .map(|source| String::from_utf8_lossy(&bytes_of(&source).1).into_owned())
                    .ok_or("no folder")
            };
            let key = IconKey::name("folder", IconSet::Freedesktop);
            assert_eq!(loaded(&key)?, FIRST);
            std::fs::write(icons.join("kept/scalable/folder.svg"), SECOND)?;
            assert_eq!(loaded(&key)?, FIRST, "the loaded icon is kept");
            let tinted = key.clone().tint(egui::Color32::from_rgb(0x12, 0x34, 0x56));
            assert_eq!(loaded(&tinted)?, SECOND, "another colour is loaded");
            forget_icons(&ctx);
            assert_eq!(loaded(&key)?, SECOND, "forget_icons drops the loaded icons");
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("kept"), |icons| {
            crate::icon_fixture::write_scalable_theme(icons, "kept", &[("folder", FIRST)])
        })?;
        Ok(())
    }

    /// M7-13: a key without an icon theme keeps the icon of the system's icon theme it was
    /// loaded from: once the system names another and native-theme's detection caches are
    /// invalidated, the next call loads that theme's icon. The themes are fixtures in a child
    /// process ([`crate::icon_fixture`]), the system's `before` and then `after`.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn a_kept_icon_follows_a_change_of_the_system_icon_theme()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::tests::a_kept_icon_follows_a_change_of_the_system_icon_theme";
        const BEFORE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#3daee9" d="M2 2h12v12H2z"/></svg>"##;
        const AFTER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#e01b24" d="M2 2h12v12H2z"/></svg>"##;
        if let Some(kdeglobals) = crate::icon_fixture::kdeglobals() {
            let ctx = egui::Context::default();
            let loaded = || {
                let key = IconKey::name("folder", IconSet::Freedesktop);
                custom_icon_to_image_source(&ctx, &named("folder"), &key)
                    .map(|source| String::from_utf8_lossy(&bytes_of(&source).1).into_owned())
                    .ok_or("no folder")
            };
            assert_eq!(loaded()?, BEFORE);
            std::fs::write(kdeglobals, "[Icons]\nTheme=after\n")?;
            native_theme::detect::invalidate_caches();
            assert_eq!(loaded()?, AFTER, "the system's new icon theme");
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("before"), |icons| {
            crate::icon_fixture::write_scalable_theme(icons, "before", &[("folder", BEFORE)])?;
            crate::icon_fixture::write_scalable_theme(icons, "after", &[("folder", AFTER)])
        })?;
        Ok(())
    }

    /// M7-13: two providers whose names differ, under one key, each get their own icon: the
    /// kept icons are the names', not the key's. The theme is a fixture in a child process
    /// ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn two_provider_names_under_one_key_each_get_their_own_icon()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::tests::two_provider_names_under_one_key_each_get_their_own_icon";
        const FIRST: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#3daee9" d="M2 2h12v12H2z"/></svg>"##;
        const SECOND: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#e01b24" d="M2 2h12v12H2z"/></svg>"##;
        if crate::icon_fixture::in_child() {
            let ctx = egui::Context::default();
            let key = IconKey::name("brand-mark", IconSet::Freedesktop);
            let loaded = |name: &'static str| {
                custom_icon_to_image_source(&ctx, &named(name), &key)
                    .map(|source| String::from_utf8_lossy(&bytes_of(&source).1).into_owned())
                    .ok_or("no icon")
            };
            for _ in 0..2 {
                assert_eq!(loaded("first")?, FIRST);
                assert_eq!(loaded("second")?, SECOND);
            }
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("names"), |icons| {
            crate::icon_fixture::write_scalable_theme(
                icons,
                "names",
                &[("first", FIRST), ("second", SECOND)],
            )
        })?;
        Ok(())
    }

    /// A custom freedesktop icon is looked up at the key's size ([`IconKey::size`]): the
    /// theme's directory of that size is the one it comes from, and a key's 0 is looked up
    /// at 1. The theme is a fixture in a child process ([`crate::icon_fixture`]) with a
    /// `folder` in a 16 and in a 64 directory, in a 0 directory, which a lookup at 0 matches,
    /// and in a scalable directory from 1 to 8, which a lookup at 1 matches, each its own.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn a_custom_icon_is_looked_up_at_the_keys_size() -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::tests::a_custom_icon_is_looked_up_at_the_keys_size";
        let svg = |size: u32| {
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}"><path fill="#3daee9" d="M0 0h{size}v{size}H0z"/></svg>"##
            )
        };
        if crate::icon_fixture::in_child() {
            let ctx = egui::Context::default();
            for size in [16, 64] {
                let points = f32::from(u8::try_from(size)?);
                let key = IconKey::name("folder", IconSet::Freedesktop).size(points);
                let source = custom_icon_to_image_source(&ctx, &named("folder"), &key)
                    .ok_or("the fixture theme has no folder")?;
                assert_eq!(
                    String::from_utf8_lossy(&bytes_of(&source).1),
                    svg(size),
                    "asked for {size}"
                );
            }
            for points in [0.0, -3.0, f32::NAN] {
                let key = IconKey::name("folder", IconSet::Freedesktop).size(points);
                let source = custom_icon_to_image_source(&ctx, &named("folder"), &key)
                    .ok_or("the fixture theme has no folder")?;
                assert_eq!(
                    String::from_utf8_lossy(&bytes_of(&source).1),
                    svg(1),
                    "asked for {points}"
                );
            }
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("sized"), |icons| {
            let theme = icons.join("sized");
            std::fs::create_dir_all(&theme)?;
            std::fs::write(
                theme.join("index.theme"),
                "[Icon Theme]\nName=sized\nDirectories=0/places,scalable/places,16/places,64/places\n\n\
                 [0/places]\nSize=0\nType=Fixed\n\n\
                 [scalable/places]\nSize=1\nType=Scalable\nMinSize=1\nMaxSize=8\n\n\
                 [16/places]\nSize=16\nType=Fixed\n\n\
                 [64/places]\nSize=64\nType=Fixed\n",
            )?;
            for (dir, size) in [("0", 0), ("scalable", 1), ("16", 16), ("64", 64)] {
                let dir = theme.join(format!("{dir}/places"));
                std::fs::create_dir_all(&dir)?;
                std::fs::write(dir.join("folder.svg"), svg(size))?;
            }
            Ok(())
        })?;
        Ok(())
    }

    /// A key's size is clamped to `1..=MAX_ICON_SIZE` by native-theme's loader: a freedesktop
    /// lookup at 99 999 points is made at 512, so it takes the theme's 512 directory, not its
    /// 1024 one. The theme is a fixture in a child process ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn a_custom_icon_at_a_huge_size_is_looked_up_at_the_bound()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::tests::a_custom_icon_at_a_huge_size_is_looked_up_at_the_bound";
        let svg = |size: u32| {
            format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}"/>"#)
        };
        if crate::icon_fixture::in_child() {
            let ctx = egui::Context::default();
            let key = IconKey::name("folder", IconSet::Freedesktop).size(99_999.0);
            let source = custom_icon_to_image_source(&ctx, &named("folder"), &key)
                .ok_or("the fixture theme has no folder")?;
            assert_eq!(String::from_utf8_lossy(&bytes_of(&source).1), svg(512));
            return Ok(());
        }
        let (at_512, at_1024) = (svg(512), svg(1024));
        crate::icon_fixture::run(NAME, Child::kde("sized"), |icons| {
            crate::icon_fixture::write_fixed_theme(
                icons,
                "sized",
                &[
                    (512, "folder.svg", at_512.as_bytes()),
                    (1024, "folder.svg", at_1024.as_bytes()),
                ],
            )
        })?;
        Ok(())
    }

    /// An SF Symbol is configured at the key's size in points ([`IconKey::size`]): the raster
    /// is the one `SfSymbolsLoader` draws at that size, taller than at its default 24. Runs on
    /// the macOS CI leg.
    #[cfg(all(target_os = "macos", feature = "system-icons"))]
    #[test]
    fn an_sf_symbol_is_drawn_at_the_keys_size() {
        let name =
            native_theme::icons::icon_name(IconRole::ActionCopy, IconSet::SfSymbols).unwrap();
        let provider = Provider {
            name: Some(name),
            svg: None,
        };
        let ctx = egui::Context::default();
        let key = IconKey::name(name, IconSet::SfSymbols).size(64.0);
        let Some(egui::ImageSource::Texture(texture)) =
            custom_icon_to_image_source(&ctx, &provider, &key)
        else {
            panic!("{name} should load as a texture");
        };
        let raster = |loader: native_theme::icons::SfSymbolsLoader<'_>| match loader.load() {
            Some(IconData::Rgba(rgba)) => (rgba.width(), rgba.height()),
            _ => panic!("{name} should load as RGBA"),
        };
        let (width, height) = raster(native_theme::icons::SfSymbolsLoader::new(name).size(64));
        let (_, default_height) = raster(native_theme::icons::SfSymbolsLoader::new(name));
        assert_eq!(texture.size, egui::vec2(width as f32, height as f32));
        assert!(
            height > default_height,
            "{height} at 64 pt, {default_height} at 24"
        );
    }

    /// A Segoe glyph is drawn at the key's size in pixels ([`IconKey::size`]): 64 × 64, where
    /// `SegoeFluentLoader`'s default is 32. Runs on the Windows CI leg.
    #[cfg(all(target_os = "windows", feature = "system-icons"))]
    #[test]
    fn a_segoe_glyph_is_drawn_at_the_keys_size() {
        let name =
            native_theme::icons::icon_name(IconRole::ActionCopy, IconSet::SegoeFluent).unwrap();
        let provider = Provider {
            name: Some(name),
            svg: None,
        };
        let ctx = egui::Context::default();
        let key = IconKey::name(name, IconSet::SegoeFluent).size(64.0);
        let Some(egui::ImageSource::Texture(texture)) =
            custom_icon_to_image_source(&ctx, &provider, &key)
        else {
            panic!("{name} should load as a texture");
        };
        assert_eq!(texture.size, egui::vec2(64.0, 64.0));
    }

    /// `to_image` carries the alt text: the role's name, or the key's name.
    #[test]
    fn to_image_names_the_icon() {
        let ctx = egui::Context::default();
        let by_role = IconKey::role(IconRole::DialogWarning, IconSet::Lucide);
        assert_eq!(by_role.alt_text(), IconRole::DialogWarning.name());
        let by_name = IconKey::name("brand-mark", IconSet::Material);
        assert_eq!(by_name.alt_text(), "brand-mark");
        assert!(to_image(&ctx, &by_name, &svg(PLAIN)).is_some());
    }

    /// An `IconRole` is a provider: `custom_icon_to_image` loads a role's icon from the key's
    /// set in one call, and a role the set lacks gives `None`, from no other set.
    #[cfg(feature = "lucide-icons")]
    #[test]
    fn custom_icon_to_image_loads_a_role() {
        let ctx = egui::Context::default();
        let role = IconRole::DialogWarning;
        let key = IconKey::role(role, IconSet::Lucide).size(16.0);
        assert!(custom_icon_to_image(&ctx, &role, &key).is_some());
        // The alt text is the role's name: the image's `WidgetInfo.label`
        // (`egui/src/widgets/image.rs:408`), which AccessKit reports.
        use egui_kittest::kittest::Queryable as _;
        let harness = egui_kittest::Harness::new_ui(|ui| {
            egui_extras::install_image_loaders(ui.ctx());
            if let Some(image) = custom_icon_to_image(ui.ctx(), &role, &key) {
                ui.add(image);
            }
        });
        let _ = harness.get_by_label(role.name());
        // SF Symbols has no open folder (`native-theme/src/model/icons.rs:571`) and the role
        // has no bundled SVG for it, so this is `None` on every platform, macOS included: no
        // name reaches the SF Symbols loader and no SVG of the provider's own is left.
        let lacking = IconRole::FolderOpen;
        let key = IconKey::role(lacking, IconSet::SfSymbols);
        assert!(custom_icon_to_image(&ctx, &lacking, &key).is_none());
    }

    /// `IconKey::size` is total over every `f32` (§4.10).
    #[test]
    fn a_size_folds_every_float_to_one_u32() {
        for bad in [f32::NAN, -0.0, -3.0, f32::NEG_INFINITY] {
            assert_eq!(
                IconKey::name("x", IconSet::Material).size(bad).size,
                Some(0)
            );
        }
        assert_eq!(
            IconKey::name("x", IconSet::Material).size(23.6).size,
            Some(24)
        );
        assert_eq!(
            IconKey::name("x", IconSet::Material)
                .size(f32::INFINITY)
                .size,
            Some(u32::MAX)
        );
        assert_eq!(IconKey::name("x", IconSet::Material).size, None);
    }

    /// A colour written with an alpha has the red, green and blue it has without, in the short and
    /// in the long form; any other count of digits is no colour.
    #[test]
    fn a_hex_colour_is_read_without_its_alpha() {
        for written in ["#1af", "#1af8", "#11aaff", "#11aaff80"] {
            assert_eq!(rgb_of(written), Some([0x11, 0xaa, 0xff]), "{written}");
        }
        for written in ["11aaff", "#1a", "#1af80", "#11aaff8", "#11aaff800"] {
            assert_eq!(rgb_of(written), None, "{written}");
        }
    }

    /// Review O, minor 2: an icon is made white for a tint only where it then paints in white
    /// alone: Breeze's one-class icon, an implicit fill, a black stroke and a black fill in a
    /// `style` attribute are; a grey, as an attribute or in a style, a second colour, a gradient
    /// and two colour-scheme classes are not.
    #[test]
    fn an_icon_of_one_colour_alone_is_made_white() {
        let white = native_theme::Color::from_srgb8(255, 255, 255, 255);
        let one = |svg: &[u8]| in_one_color(svg, white).is_some();
        let breeze = br#"<svg viewBox="0 0 16 16"><style id="current-color-scheme">.ColorScheme-Text { color:#232629; }</style><path class="ColorScheme-Text" style="fill:currentColor;fill-opacity:1;stroke:none" d="M2 2h12v12H2z"/></svg>"#;
        assert!(one(breeze), "Breeze's one class");
        let made = in_one_color(breeze, white).unwrap_or_default();
        assert!(String::from_utf8_lossy(&made).contains("fill:#ffffff"));
        assert!(one(PLAIN), "currentColor");
        assert!(one(
            br#"<svg viewBox="0 0 16 16"><path d="M2 2h12"/></svg>"#
        ));
        assert!(one(
            br##"<svg viewBox="0 0 16 16"><path fill="none" stroke="#000" d="M2 2h12"/></svg>"##
        ));
        assert!(one(
            br##"<svg viewBox="0 0 16 16"><path style="fill:#000000" d="M2 2h12"/></svg>"##
        ));
        for (svg, what) in [
            (
                &br##"<svg viewBox="0 0 16 16"><path style="fill:#444444" d="M2 2h12"/></svg>"##[..],
                "a grey in a style attribute",
            ),
            (
                br##"<svg viewBox="0 0 16 16"><path fill="#444444" d="M2 2h12"/></svg>"##,
                "a grey",
            ),
            (
                br##"<svg viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12"/><path fill="#e01b24" d="M2 8h12"/></svg>"##,
                "a second colour",
            ),
            (
                br##"<svg viewBox="0 0 16 16"><linearGradient id="g"><stop stop-color="#3daee9"/></linearGradient><path fill="url(#g)" d="M2 2h12"/></svg>"##,
                "a gradient",
            ),
            (
                br#"<svg viewBox="0 0 16 16"><style id="current-color-scheme">.ColorScheme-Text { color:#232629; } .ColorScheme-Highlight { color:#3daee9; }</style><path class="ColorScheme-Text" fill="currentColor" d="M2 2h12"/><path class="ColorScheme-Highlight" fill="currentColor" d="M2 8h12"/></svg>"#,
                "two colour-scheme classes",
            ),
        ] {
            assert!(!one(svg), "{what}");
        }
    }
}
