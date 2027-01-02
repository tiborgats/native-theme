//! Icon conversion functions for the gpui connector.
//!
//! # Function Overview
//!
//! | Function | Purpose |
//! |----------|---------|
//! | [`icon_name`] | Map [`IconRole`] → [`IconName`] (Lucide, zero-I/O) |
//! | [`lucide_name_for_gpui_icon`] | Map [`IconName`] → Lucide name (`Option<&str>`) |
//! | [`material_name_for_gpui_icon`] | Map [`IconName`] → Material name (`Option<&str>`) |
//! | [`freedesktop_name_for_gpui_icon`] | Deprecated: map [`IconName`] → freedesktop name by desktop (`Option<&str>`, Linux only) |
//! | [`freedesktop_name_candidates`] | Map [`IconName`] → freedesktop names to try in one theme (`&[&str]`, Linux only) |
//! | [`sf_symbols_name_for_gpui_icon`] | Map [`IconName`] → SF Symbols name (`Option<&str>`) |
//! | [`segoe_fluent_name_for_gpui_icon`] | Map [`IconName`] → Segoe Fluent glyph (`Option<&str>`) |
//! | [`to_image_source`] | Convert [`IconData`] → [`ImageSource`] with optional color/size |
//! | [`into_image_source`] | Consuming variant of [`to_image_source`] (an RGBA icon's buffer is not copied) |
//! | [`custom_icon_to_image_source`] | Load + convert via [`IconProvider`] |
//! | [`themed_icon_to_image_source`] | Load + convert via [`IconProvider`] as a resolved theme draws it, its icons' style sheets in the theme's colours |
//! | [`themed_role_to_image_source`] | The same for an [`IconRole`], from a freedesktop theme the first it has of the role's names |
//! | [`bundled_icon_to_image_source`] | Convert [`IconName`] + [`native_theme::icons::IconSet`] → [`ImageSource`] in one call |
//! | [`bundled_svg_to_image_source`] | Convert raw SVG bytes → [`ImageSource`] with optional color/size |
//! | [`animated_frames_to_image_sources`] | Convert animation frames → [`AnimatedImageSources`] |
//! | [`animated_frames_to_image_sources_for`] | Convert an icon set's animation frames → [`AnimatedImageSources`], coloured as the set is |
//! | [`with_spin_animation`] | Wrap an SVG element with spin animation |
//! | [`load_gpui_icon`] | Look up gpui-component's [`IconName`] in an icon set by the connector's tables, as the widgets' own icons are served |
//! | [`load_gpui_icon_with_scheme`] | [`load_gpui_icon`], a freedesktop icon's style sheet in a theme's colours |
//! | [`mask_drawable`] | Whether gpui's one-colour mask carries an icon |
//! | `mask_svg` | The SVG a mask carries an icon by, a pixel icon's pixels in one (feature `svg-rasterize`) |
//! | `has_own_colour` | Whether an icon of one colour is in a scheme's colour other than the text's (feature `svg-rasterize`) |
//! | `WidgetIcons` | Serve gpui-component's widgets the theme's icons (feature `svg-rasterize`) |
//!
//! # Role icons
//!
//! An icon by its role, in the theme's icon set and colours: an `IconRole`
//! is an `IconProvider`, so [`themed_icon_to_image_source`] loads it from
//! the set the theme names (a freedesktop icon from that scheme's icon
//! theme), writes the theme's colours into a freedesktop icon's
//! `current-color-scheme` style sheet (Breeze's icons in the user's colour
//! scheme), and colours an icon in the theme's text colour only where its
//! foreground is left to the caller (a symbolic icon, a `currentColor` the
//! icon sets no colour for), so a full-colour one keeps its own palette. An
//! icon the set does not have is `None`; nothing is substituted.
//! [`icon_name`] is another thing: the [`IconName`] of gpui-component's
//! bundled Lucide glyph, drawn in the theme's set instead where an
//! installed `WidgetIcons` handle serves it.
//!
//! ```no_run
//! use gpui_kit::{Styled, img, px};
//! use native_theme_gpui::icons::themed_icon_to_image_source;
//! use native_theme_gpui::native_theme::ResolvedTheme;
//! use native_theme_gpui::native_theme::icons::IconRole;
//!
//! # fn f(window: &gpui_kit::Window, resolved: &ResolvedTheme) {
//! let Some(logical) = resolved.icons.sizes.toolbar else {
//!     return;
//! };
//! let physical = (logical * window.scale_factor()).round() as u32;
//! if let Some(source) =
//!     themed_icon_to_image_source(resolved, &IconRole::ActionCopy, Some(physical))
//! {
//!     let icon = img(source).size(px(logical));
//! }
//! # }
//! ```
//!
//! An icon on a selected row is loaded with the selection's colours, as
//! KDE's own loader loads it:
//!
//! ```no_run
//! use native_theme_gpui::icons::into_image_source;
//! use native_theme_gpui::native_theme::ResolvedTheme;
//! use native_theme_gpui::native_theme::icons::{IconColors, IconRole, load_custom_icon_with_scheme};
//!
//! # fn f(resolved: &ResolvedTheme, physical: u32) {
//! let colors = IconColors::from_theme(resolved).selected();
//! let icon = load_custom_icon_with_scheme(
//!     &IconRole::ActionCopy,
//!     resolved.icons.set,
//!     resolved.icons.theme.as_deref(),
//!     Some(colors),
//!     Some(resolved.colors.selection.foreground),
//!     Some(physical),
//! );
//! let source = icon.and_then(|data| into_image_source(data, None, Some(physical)));
//! # }
//! ```
//!
//! An SVG icon is rasterized at the size given; a raster one comes at the
//! size its loader looked it up at.
//!
//! Every [`ImageSource`] this module builds is an `ImageSource::Render`: an
//! image gpui draws from as it stands, in the frame that asks for it. The
//! alternative, `ImageSource::Image`, hands gpui encoded bytes and is decoded
//! in the background, so an element holding one paints nothing the first time
//! it comes up (gpui `src/elements/img.rs:537-556`) -- an animation
//! flickers its way through its first pass, one blank frame at a time. On
//! official GPUI 0.3.0 and GPUI Fast 0.1.23 gpui frees a [`gpui::RenderImage`]'s
//! tiles in the window's sprite atlas once its last handle is dropped and no
//! frame paints it (`src/window.rs`, `WindowImageAtlasCache`); one the caller
//! keeps holds them until it is handed to `App::drop_image`, or until gpui
//! evicts them once the window's tiles that no frame paints pass 64 MiB
//! (`MAX_INACTIVE_IMAGE_ATLAS_BYTES`); see
//! [`to_image_source`] for what that asks of an application that rebuilds its
//! icons.
//!
//! That holds with the `svg-rasterize` feature (on by default), which
//! rasterizes SVG icons here. Without it, an SVG icon becomes an
//! `ImageSource::Image` holding the (colorized) SVG bytes, which gpui decodes
//! itself: it paints nothing the first time it comes up, and gpui chooses the
//! raster size. RGBA icons are decoded images either way.
//!
//! # The icons gpui-component's widgets draw
//!
//! gpui-component's widgets draw their own icons, the check box's mark, a
//! select's caret, the window controls and the rest, by the asset paths of
//! its [`IconName`], in its bundled Lucide glyphs. A `WidgetIcons` handle
//! (feature `svg-rasterize`), installed with the application's asset source
//! wrapped in it, serves them from the theme's icon set instead, following the
//! theme's icons and its colour mode, or the icons the application fixes. A
//! set that lacks one of the essential icons and a set that gives nothing, as SF
//! Symbols off macOS and Segoe Fluent off Windows, are not served, so the
//! widgets keep
//! gpui-component's glyphs, and an icon a served set lacks is drawn empty. The
//! handle's documentation and the README's *Widget icons* say how
//! to install it and what its report tells.

use gpui::{
    Animation, AnimationExt, Hsla, ImageSource, RenderImage, Svg, Transformation, percentage,
};
use gpui_component::IconName;
use native_theme::icons::IconSet;
use native_theme::icons::{
    AnimatedIcon, FreedesktopLoader, IconColors, IconData, IconProvider, IconRole,
    colorize_monochrome_svg, fill_current_color, load_custom_icon_in, load_custom_icon_with_scheme,
    load_icon,
};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

#[cfg(feature = "svg-rasterize")]
mod mask;
mod platform;
#[cfg(feature = "svg-rasterize")]
mod widget;
#[cfg(feature = "svg-rasterize")]
pub use mask::{has_own_colour, mask_svg};
pub use platform::{segoe_fluent_name_for_gpui_icon, sf_symbols_name_for_gpui_icon};
#[cfg(feature = "widgets")]
pub(crate) use widget::OwnColours;
#[cfg(feature = "svg-rasterize")]
pub(crate) use widget::tell_installed;
#[cfg(feature = "svg-rasterize")]
pub use widget::{
    ESSENTIAL_ICONS, IconAnswer, LoadedSet, ModeIcons, ThemeIcons, WidgetIcon, WidgetIconAssets,
    WidgetIcons, WidgetIconsReport,
};

/// Converted animation frames with timing metadata.
///
/// Returned by [`animated_frames_to_image_sources`] and
/// [`animated_frames_to_image_sources_for`]. Contains the
/// rasterized frames and the per-frame duration needed to drive playback.
#[derive(Clone)]
#[non_exhaustive]
pub struct AnimatedImageSources {
    /// Rasterized frames ready for gpui rendering.
    pub sources: Vec<ImageSource>,
    /// Duration of each frame in milliseconds (non-zero, as the icon data's).
    pub frame_duration_ms: NonZeroU32,
}

impl std::fmt::Debug for AnimatedImageSources {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AnimatedImageSources")
            .field("frame_count", &self.sources.len())
            .field("frame_duration_ms", &self.frame_duration_ms)
            .finish()
    }
}

/// Map an [`IconRole`] to a gpui-component [`IconName`] for the Lucide icon set.
///
/// Returns `Some(IconName)` for roles that have a direct Lucide equivalent in
/// gpui-component's bundled icon set. Returns `None` for roles where
/// gpui-component doesn't ship the corresponding Lucide icon.
///
/// This is a zero-I/O operation -- no icon files are loaded. The returned
/// `IconName` can be rendered directly via gpui-component's `Icon::new()`.
///
/// # Coverage
///
/// Maps 35 of the 46 `IconRole` variants to `IconName`. The 11 unmapped roles
/// (Shield, ActionSave, ActionPaste, ActionCut, ActionEdit, ActionPrint,
/// NavHome, TrashFull, DialogQuestion, Help, Lock) have no corresponding icon
/// in gpui-component 1.0.0.
///
/// # Examples
///
/// `IconName` has no `PartialEq`, so a variant is told by `matches!`:
///
/// ```
/// use gpui_kit::component::IconName;
/// use native_theme_gpui::IconRole;
/// use native_theme_gpui::icons::icon_name;
///
/// assert!(matches!(icon_name(IconRole::DialogWarning), Some(IconName::TriangleAlert)));
/// assert!(icon_name(IconRole::Shield).is_none());
/// ```
#[must_use]
pub fn icon_name(role: IconRole) -> Option<IconName> {
    Some(match role {
        // Dialog / Alert
        IconRole::DialogWarning => IconName::TriangleAlert,
        IconRole::DialogError => IconName::CircleX,
        IconRole::DialogInfo => IconName::Info,
        IconRole::DialogSuccess => IconName::CircleCheck,

        // Message: what `Alert` draws for each kind
        IconRole::MessageInfo => IconName::Info,
        IconRole::MessageWarning => IconName::TriangleAlert,
        IconRole::MessageError => IconName::CircleX,
        IconRole::MessageSuccess => IconName::CircleCheck,

        // Window Controls
        IconRole::WindowClose => IconName::WindowClose,
        IconRole::WindowMinimize => IconName::WindowMinimize,
        IconRole::WindowMaximize => IconName::WindowMaximize,
        IconRole::WindowRestore => IconName::WindowRestore,

        // Common Actions
        // Issue 33: both ActionDelete and TrashEmpty map to IconName::Delete.
        // gpui-component's Delete icon is a backspace/erase glyph, not a
        // trash can. This is the closest available match for both roles.
        IconRole::ActionDelete => IconName::Delete,
        IconRole::ActionCopy => IconName::Copy,
        IconRole::ActionUndo => IconName::Undo2,
        IconRole::ActionRedo => IconName::Redo2,
        IconRole::ActionSearch => IconName::Search,
        IconRole::ActionSettings => IconName::Settings,
        IconRole::ActionAdd => IconName::Plus,
        IconRole::ActionRemove => IconName::Minus,
        IconRole::ActionRefresh => IconName::RefreshCw,

        // Navigation
        IconRole::NavBack => IconName::ChevronLeft,
        IconRole::NavForward => IconName::ChevronRight,
        IconRole::NavUp => IconName::ChevronUp,
        IconRole::NavDown => IconName::ChevronDown,
        IconRole::NavMenu => IconName::Menu,

        // Files / Places
        IconRole::FileGeneric => IconName::File,
        IconRole::FolderClosed => IconName::FolderClosed,
        IconRole::FolderOpen => IconName::FolderOpen,
        IconRole::TrashEmpty => IconName::Delete,

        // Status
        IconRole::StatusBusy => IconName::Loader,
        IconRole::StatusCheck => IconName::Check,
        // Issue 46: StatusError maps to the same CircleX as DialogError.
        // Both roles use the same visual glyph; the semantic distinction
        // (inline status vs dialog header) is handled by size/placement.
        IconRole::StatusError => IconName::CircleX,

        // System
        IconRole::UserAccount => IconName::User,
        IconRole::Notification => IconName::Bell,

        // No Lucide equivalent in gpui-component 0.7
        _ => return None,
    })
}

/// Map a gpui-component [`IconName`] to its canonical Lucide icon name.
///
/// Returns the kebab-case Lucide name for use with
/// [`native_theme::icons::LucideLoader::new`].
///
/// Covers all 108 gpui-component 1.2.0 `IconName` variants; a newer variant
/// returns `None`. Returns `None` where Lucide has no equivalent (today only
/// `StarFill`, `docs/archive/todo_v0.5.8_gpui-component-0.6-spec.md`
/// §10.2); every `Some` is Lucide's own file name (`LucideLoader::new(name)`
/// resolves it).
#[must_use]
pub fn lucide_name_for_gpui_icon(icon: IconName) -> Option<&'static str> {
    Some(match icon {
        IconName::ALargeSmall => "a-large-small",
        IconName::ArrowDown => "arrow-down",
        IconName::ArrowLeft => "arrow-left",
        IconName::ArrowRight => "arrow-right",
        IconName::ArrowUp => "arrow-up",
        IconName::Asterisk => "asterisk",
        IconName::Ban => "ban",
        IconName::Battery => "battery",
        IconName::BatteryCharging => "battery-charging",
        IconName::BatteryFull => "battery-full",
        IconName::BatteryLow => "battery-low",
        IconName::BatteryMedium => "battery-medium",
        IconName::BatteryWarning => "battery-warning",
        IconName::Bell => "bell",
        IconName::BookOpen => "book-open",
        IconName::Bot => "bot",
        IconName::Building2 => "building-2",
        IconName::Calendar => "calendar",
        IconName::CaseSensitive => "case-sensitive",
        IconName::ChartPie => "chart-pie",
        IconName::Check => "check",
        IconName::ChevronDown => "chevron-down",
        IconName::ChevronLeft => "chevron-left",
        IconName::ChevronRight => "chevron-right",
        IconName::ChevronsUpDown => "chevrons-up-down",
        IconName::ChevronUp => "chevron-up",
        IconName::CircleAlert => "circle-alert",
        IconName::CircleCheck => "circle-check",
        IconName::CircleUser => "circle-user",
        IconName::CircleX => "circle-x",
        IconName::Close => "x",
        IconName::Copy => "copy",
        IconName::Cpu => "cpu",
        IconName::Dash => "minus",
        IconName::Delete => "delete",
        IconName::Ellipsis => "ellipsis",
        IconName::EllipsisVertical => "ellipsis-vertical",
        IconName::ExternalLink => "external-link",
        IconName::Eye => "eye",
        IconName::EyeOff => "eye-off",
        IconName::File => "file",
        IconName::FileText => "file-text",
        IconName::Folder => "folder",
        IconName::FolderClosed => "folder-closed",
        IconName::FolderOpen => "folder-open",
        IconName::Frame => "frame",
        IconName::GalleryVerticalEnd => "gallery-vertical-end",
        IconName::Github => "github",
        IconName::Globe => "globe",
        IconName::HardDrive => "hard-drive",
        IconName::Heart => "heart",
        IconName::HeartOff => "heart-off",
        IconName::Inbox => "inbox",
        IconName::Info => "info",
        IconName::Inspector => "scan",
        IconName::LayoutDashboard => "layout-dashboard",
        IconName::Loader => "loader",
        IconName::LoaderCircle => "loader-circle",
        IconName::Map => "map",
        IconName::Maximize => "maximize",
        IconName::MemoryStick => "memory-stick",
        IconName::Menu => "menu",
        IconName::Mic => "mic",
        IconName::Minimize => "minimize",
        IconName::Minus => "minus",
        IconName::Moon => "moon",
        IconName::Network => "network",
        IconName::Palette => "palette",
        IconName::PanelBottom => "panel-bottom",
        IconName::PanelBottomOpen => "panel-bottom-open",
        IconName::PanelLeft => "panel-left",
        IconName::PanelLeftClose => "panel-left-close",
        IconName::PanelLeftOpen => "panel-left-open",
        IconName::PanelRight => "panel-right",
        IconName::PanelRightClose => "panel-right-close",
        IconName::PanelRightOpen => "panel-right-open",
        IconName::Pause => "pause",
        IconName::Play => "play",
        IconName::Plus => "plus",
        IconName::Redo => "redo",
        IconName::Redo2 => "redo-2",
        IconName::RefreshCw => "refresh-cw",
        IconName::Regex => "regex",
        IconName::Replace => "replace",
        IconName::ResizeCorner => "grip",
        IconName::RotateCw => "rotate-cw",
        IconName::Search => "search",
        IconName::Settings => "settings",
        IconName::Settings2 => "settings-2",
        IconName::SortAscending => "arrow-up-narrow-wide",
        IconName::SortDescending => "arrow-down-wide-narrow",
        IconName::Square => "square",
        IconName::SquareTerminal => "square-terminal",
        IconName::Star => "star",
        // Lucide ships no filled star (star-fill / star-filled absent at 1.41.0);
        // gpui-kit's star-fill.svg is Lucide's `star` with fill="currentColor"
        // added, which a bundled Lucide file cannot express, and the hollow
        // `star` would make Star and StarFill indistinguishable (v0.5.8 spec §10.2).
        IconName::StarFill => return None,
        IconName::StarOff => "star-off",
        IconName::Sun => "sun",
        IconName::ThumbsDown => "thumbs-down",
        IconName::ThumbsUp => "thumbs-up",
        IconName::TriangleAlert => "triangle-alert",
        IconName::Undo => "undo",
        IconName::Undo2 => "undo-2",
        IconName::User => "user",
        IconName::WindowClose => "x",
        IconName::WindowMaximize => "square",
        IconName::WindowMinimize => "minus",
        IconName::WindowRestore => "copy",
        IconName::WholeWord => "whole-word",
        // An `IconName` newer than this table (upstream adds icons in patch
        // releases) draws nothing from this set rather than another set's
        // glyph. The dependency canary, the test module's
        // `all_icon_names_are_the_icons_gpui_kit_assets_ships`, reports the
        // newcomer.
        #[allow(unreachable_patterns)]
        _ => return None,
    })
}

/// Map a gpui-component [`IconName`] to its canonical Material icon name.
///
/// Returns the snake_case Material Symbols name for use with
/// [`native_theme::icons::MaterialLoader`].
///
/// Covers all 108 gpui-component 1.2.0 `IconName` variants; a newer variant
/// returns `None`. Returns `None` where Material Symbols has no equivalent
/// (today only `StarOff`); every `Some` is a bundled Material Symbols Outlined
/// 24px file.
///
/// Material icon name collisions (multiple IconName variants -> same name):
/// - ArrowUp, SortAscending -> "arrow_upward"
/// - ArrowDown, SortDescending -> "arrow_downward"
/// - Close, WindowClose -> "close"
/// - Dash, Minus -> "remove"
/// - File, FileText -> "description"
/// - Folder, FolderClosed -> "folder"
/// - Minimize, WindowMinimize -> "minimize"
/// - PanelRight, PanelRightClose -> "right_panel_close"
/// - Redo, Redo2 -> "redo"
/// - Undo, Undo2 -> "undo"
#[must_use]
pub fn material_name_for_gpui_icon(icon: IconName) -> Option<&'static str> {
    Some(match icon {
        IconName::ALargeSmall => "format_size",
        IconName::ArrowDown => "arrow_downward",
        IconName::ArrowLeft => "arrow_back",
        IconName::ArrowRight => "arrow_forward",
        IconName::ArrowUp => "arrow_upward",
        IconName::Asterisk => "emergency",
        IconName::Ban => "block",                             // exact
        IconName::Battery => "battery_0_bar",                 // close
        IconName::BatteryCharging => "battery_charging_full", // exact
        IconName::BatteryFull => "battery_full",              // exact
        IconName::BatteryLow => "battery_2_bar", // close: one of three bars <-> two of six
        IconName::BatteryMedium => "battery_4_bar", // close: two of three <-> four of six
        IconName::BatteryWarning => "battery_alert", // exact
        IconName::Bell => "notifications",
        IconName::BookOpen => "menu_book",
        IconName::Bot => "smart_toy",
        IconName::Building2 => "apartment",
        IconName::Calendar => "calendar_today",
        IconName::CaseSensitive => "match_case",
        IconName::ChartPie => "pie_chart",
        IconName::Check => "check",
        IconName::ChevronDown => "expand_more",
        IconName::ChevronLeft => "chevron_left",
        IconName::ChevronRight => "chevron_right",
        IconName::ChevronsUpDown => "unfold_more",
        IconName::ChevronUp => "expand_less",
        IconName::CircleAlert => "error", // exact
        IconName::CircleCheck => "check_circle",
        IconName::CircleUser => "account_circle",
        IconName::CircleX => "cancel",
        IconName::Close => "close",
        IconName::Copy => "content_copy",
        IconName::Cpu => "memory", // close
        IconName::Dash => "remove",
        IconName::Delete => "delete",
        IconName::Ellipsis => "more_horiz",
        IconName::EllipsisVertical => "more_vert",
        IconName::ExternalLink => "open_in_new",
        IconName::Eye => "visibility",
        IconName::EyeOff => "visibility_off",
        IconName::File => "description",
        IconName::FileText => "description", // exact
        IconName::Folder => "folder",
        IconName::FolderClosed => "folder",
        IconName::FolderOpen => "folder_open",
        IconName::Frame => "crop_free",
        IconName::GalleryVerticalEnd => "view_carousel",
        IconName::Github => "code",
        IconName::Globe => "language",
        IconName::HardDrive => "hard_drive", // exact
        IconName::Heart => "favorite",
        IconName::HeartOff => "heart_broken",
        IconName::Inbox => "inbox",
        IconName::Info => "info",
        IconName::Inspector => "developer_mode",
        IconName::LayoutDashboard => "dashboard",
        IconName::Loader => "progress_activity",
        IconName::LoaderCircle => "autorenew",
        IconName::Map => "map",
        IconName::Maximize => "open_in_full",
        IconName::MemoryStick => "memory_alt", // close: a RAM module with pins, like Lucide's
        IconName::Menu => "menu",
        IconName::Mic => "mic", // exact
        IconName::Minimize => "minimize",
        IconName::Minus => "remove",
        IconName::Moon => "dark_mode",
        IconName::Network => "lan", // close
        IconName::Palette => "palette",
        IconName::PanelBottom => "dock_to_bottom",
        IconName::PanelBottomOpen => "web_asset",
        IconName::PanelLeft => "side_navigation",
        IconName::PanelLeftClose => "left_panel_close",
        IconName::PanelLeftOpen => "left_panel_open",
        IconName::PanelRight => "right_panel_close",
        IconName::PanelRightClose => "right_panel_close",
        IconName::PanelRightOpen => "right_panel_open",
        IconName::Pause => "pause",     // exact
        IconName::Play => "play_arrow", // exact
        IconName::Plus => "add",
        IconName::Redo => "redo",
        IconName::Redo2 => "redo",
        IconName::RefreshCw => "refresh", // close: one circular arrow, Lucide's has two
        IconName::Regex => "regular_expression", // exact
        IconName::Replace => "find_replace",
        IconName::ResizeCorner => "drag_indicator",
        IconName::RotateCw => "rotate_right", // exact
        IconName::Search => "search",
        IconName::Settings => "settings",
        IconName::Settings2 => "tune",
        IconName::SortAscending => "arrow_upward",
        IconName::SortDescending => "arrow_downward",
        IconName::Square => "square", // exact
        IconName::SquareTerminal => "terminal",
        IconName::Star => "star",
        IconName::StarFill => "star_fill1", // exact
        // Material Symbols has no star-off glyph; the duplicate hollow star that
        // used to back this variant was removed (v0.5.8 spec §10.3). None, no substitute.
        IconName::StarOff => return None,
        IconName::Sun => "light_mode",
        IconName::ThumbsDown => "thumb_down",
        IconName::ThumbsUp => "thumb_up",
        IconName::TriangleAlert => "warning",
        IconName::Undo => "undo",
        IconName::Undo2 => "undo",
        IconName::User => "person",
        IconName::WindowClose => "close",
        IconName::WindowMaximize => "crop_square",
        IconName::WindowMinimize => "minimize",
        IconName::WindowRestore => "filter_none",
        IconName::WholeWord => "match_word",
        // An `IconName` newer than this table (upstream adds icons in patch
        // releases) draws nothing from this set rather than another set's
        // glyph. The dependency canary, the test module's
        // `all_icon_names_are_the_icons_gpui_kit_assets_ships`, reports the
        // newcomer.
        #[allow(unreachable_patterns)]
        _ => return None,
    })
}

/// Map a gpui-component [`IconName`] to one of its freedesktop names, chosen
/// by desktop environment.
///
/// The name has to exist in the icon theme the icon is loaded from, which the
/// desktop does not decide: the adwaita preset's `Adwaita` on KDE, or a
/// GTK-convention theme on Sway, Hyprland or COSMIC, lacks the Breeze name
/// this returns there for most icons the two conventions name apart (48 of
/// the 50 in Adwaita and the AdwaitaLegacy it inherits, which has
/// `emblem-favorite` and `applications-office` as rasters). Load through
/// [`freedesktop_name_candidates`] instead, with
/// [`FreedesktopLoader::any`](native_theme::icons::FreedesktopLoader::any) in
/// the one theme in use.
///
/// GTK-based DEs (GNOME, Budgie, Cinnamon, MATE, XFCE) get the GTK
/// (Adwaita) name, every other desktop the Breeze name; where the two
/// conventions agree the DE is ignored.
///
/// Returns `None` for `Regex` and for an `IconName` newer than
/// gpui-component 1.2.0, as [`freedesktop_name_candidates`] returns no name
/// for them.
#[cfg(target_os = "linux")]
#[deprecated(
    since = "0.7.0",
    note = "the icon theme in use decides which name exists: use freedesktop_name_candidates and FreedesktopLoader::any"
)]
#[must_use]
pub fn freedesktop_name_for_gpui_icon(
    icon: IconName,
    de: native_theme::detect::LinuxDesktop,
) -> Option<&'static str> {
    use native_theme::detect::LinuxDesktop;

    // GTK-based DEs follow GNOME/Adwaita naming; Qt-based follow KDE/Breeze
    let is_gtk = matches!(
        de,
        LinuxDesktop::Gnome
            | LinuxDesktop::Budgie
            | LinuxDesktop::Cinnamon
            | LinuxDesktop::Mate
            | LinuxDesktop::Xfce
    );
    // The dots' names are GTK's, which stand first.
    let gtk_first = matches!(icon, IconName::Ellipsis | IconName::EllipsisVertical);
    let candidates = freedesktop_name_candidates(icon);
    if is_gtk != gtk_first {
        candidates.last()
    } else {
        candidates.first()
    }
    .copied()
}

/// The freedesktop names a gpui-component [`IconName`] may have, for
/// [`FreedesktopLoader::any`](native_theme::icons::FreedesktopLoader::any) in
/// the one icon theme the icon is loaded from.
///
/// One name where the GTK (Adwaita) and Breeze conventions agree, else two:
/// Breeze's, then GTK's (GTK's first for the two ellipses, whose Breeze name
/// is a menu's; `PanelRightClose` has a second Breeze name between, as the
/// first has no icon of one colour there). Which one exists is the icon
/// theme's convention, not the desktop's. `FreedesktopLoader::any` searches
/// the theme for every name before the theme it inherits from, so the
/// theme's own icon wins: loaded
/// name by name, Adwaita's `Heart` would be AdwaitaLegacy's raster
/// `emblem-favorite`, not Adwaita's own `starred`. Every name is looked up in
/// that one theme, so no icon comes from another set; a theme that has none
/// of them has no icon for it.
///
/// ```ignore
/// use native_theme_gpui::icons::freedesktop_name_candidates;
/// use native_theme_gpui::native_theme::icons::FreedesktopLoader;
///
/// let data = FreedesktopLoader::any(freedesktop_name_candidates(gpui_kit::component::IconName::Eye))
///     .theme("Adwaita")
///     .load();
/// ```
///
/// ## Confidence levels
///
/// Each mapping is annotated with a confidence level:
/// - `exact`: the freedesktop icon is semantically identical
/// - `close`: same concept, minor visual difference
/// - `approximate`: best available match, different metaphor
///
/// Covers all 108 gpui-component 1.2.0 `IconName` variants; a newer variant
/// returns an empty slice. `Regex` returns one too: no freedesktop name for
/// a regular expression is known. Every other variant has a name, some only
/// as a labelled `close` or `approximate` substitute: `StarOff` and
/// `HeartOff` both take `non-starred`, the "not starred / not favourite"
/// state.
#[cfg(target_os = "linux")]
#[must_use]
pub fn freedesktop_name_candidates(icon: IconName) -> &'static [&'static str] {
    match icon {
        // --- Icons with freedesktop standard names (all DEs) ---
        IconName::Ban => &["action-unavailable"], // exact: circle with a slash (Adwaita, Breeze)
        IconName::Battery => &["battery"],        // exact
        IconName::BookOpen => &["help-contents"], // close
        IconName::Bot => &["face-smile"],         // approximate
        IconName::ChevronDown => &["go-down"],    // close: full nav arrow, not disclosure chevron
        IconName::ChevronLeft => &["go-previous"], // close
        IconName::ChevronRight => &["go-next"],   // close
        IconName::ChevronUp => &["go-up"],        // close
        IconName::CircleAlert => &["emblem-important"], // close: Adwaita a circle with "!", Breeze a bare "!"
        IconName::CircleX => &["dialog-error"],         // close
        IconName::Copy => &["edit-copy"],               // exact
        IconName::Delete => &["edit-delete"],           // exact
        IconName::File => &["text-x-generic"],          // exact
        IconName::FileText => &["text-x-generic"],      // exact
        IconName::Folder => &["folder"],                // exact
        IconName::FolderClosed => &["folder"],          // exact
        IconName::FolderOpen => &["folder-open"],       // exact
        IconName::HardDrive => &["drive-harddisk"],     // exact
        IconName::HeartOff => &["non-starred"], // approximate: un-favourite semantics, star metaphor
        IconName::Info => &["dialog-information"], // exact
        IconName::LayoutDashboard => &["view-grid"], // close
        IconName::Map => &["find-location"],    // close
        IconName::Maximize => &["view-fullscreen"], // exact
        IconName::Menu => &["open-menu"],       // exact
        IconName::Mic => &["audio-input-microphone"], // exact (Icon Naming Spec, Devices)
        IconName::Minimize => &["window-minimize"], // exact
        IconName::Moon => &["weather-clear-night"], // close: dark mode toggle
        IconName::Network => &["network-workgroup"], // close
        IconName::Pause => &["media-playback-pause"], // exact
        IconName::Play => &["media-playback-start"], // exact
        IconName::Plus => &["list-add"],        // exact
        IconName::Redo => &["edit-redo"],       // exact
        IconName::Redo2 => &["edit-redo"],      // exact
        IconName::RefreshCw => &["view-refresh"], // exact
        IconName::Replace => &["edit-find-replace"], // exact
        IconName::RotateCw => &["object-rotate-right"], // exact
        IconName::Search => &["edit-find"],     // exact
        IconName::Settings => &["preferences-system"], // exact
        IconName::SortAscending => &["view-sort-ascending"], // exact
        IconName::SortDescending => &["view-sort-descending"], // exact
        IconName::Square => &["media-playback-stop"], // close: upstream draws it as SpeechButton's stop glyph (gpui-component speech/button.rs:135) and as SpeechIndicator's under the pointer (gpui-component speech/indicator.rs:130); Breeze and Adwaita fill the square
        IconName::SquareTerminal => &["utilities-terminal"], // close
        IconName::Star => &["non-starred"], // close: the hollow star, the "not starred" state; `starred` is StarFill's
        IconName::StarFill => &["starred"], // exact: the filled "starred" state
        IconName::StarOff => &["non-starred"], // approximate: freedesktop has no slashed star; the "not starred" state
        IconName::Sun => &["weather-clear"],   // close: light mode toggle
        IconName::TriangleAlert => &["dialog-warning"], // exact
        IconName::Undo => &["edit-undo"],      // exact
        IconName::Undo2 => &["edit-undo"],     // exact
        IconName::User => &["system-users"],   // exact
        IconName::WindowClose => &["window-close"], // exact
        IconName::WindowMaximize => &["window-maximize"], // exact
        IconName::WindowMinimize => &["window-minimize"], // exact
        IconName::WindowRestore => &["window-restore"], // exact
        // approximate: no whole-word icon in Breeze or Adwaita; letters over a line, as Lucide's and Material's glyphs draw letters over a bracket
        IconName::WholeWord => &["format-text-underline"],

        // --- Icons where KDE and GNOME both have names but they differ:
        // Breeze's first, then GTK's ---
        IconName::ArrowDown => &["go-down-skip", "go-bottom"], // close
        IconName::ArrowLeft => &["go-previous-skip", "go-first"], // close
        IconName::ArrowRight => &["go-next-skip", "go-last"],  // close
        IconName::ArrowUp => &["go-up-skip", "go-top"],        // close
        IconName::BatteryCharging => &["battery-100-charging", "battery-full-charging"], // close
        IconName::BatteryFull => &["battery-100", "battery-full"], // exact
        IconName::BatteryLow => &["battery-020", "battery-low"], // close
        IconName::BatteryMedium => &["battery-050", "battery-good"], // close
        IconName::BatteryWarning => &["battery-010", "battery-caution"], // close (GNOME) / approximate (KDE: near-empty level, no alert icon)
        IconName::Calendar => &["view-calendar", "x-office-calendar"],   // exact
        IconName::Check => &["dialog-ok", "object-select"],              // close
        IconName::CircleCheck => &["emblem-ok-symbolic", "object-select"], // close
        IconName::CircleUser => &["user-identity", "avatar-default"],    // close
        IconName::Close => &["tab-close", "window-close"],               // close
        IconName::Cpu => &["cpu", "computer"], // approximate (GNOME) / exact (KDE)
        // Breeze's list-remove is a cross, not a minus.
        IconName::Dash => &["value-decrease", "list-remove"], // exact
        IconName::Minus => &["value-decrease", "list-remove"], // exact
        // The dots first, whichever theme has them: Breeze's overflow-menu is
        // the menu's three lines.
        IconName::Ellipsis => &["view-more-horizontal", "overflow-menu"], // exact
        IconName::EllipsisVertical => &["view-more", "overflow-menu"],    // exact
        IconName::Eye => &["view-visible", "view-reveal"],                // exact
        IconName::EyeOff => &["view-hidden", "view-conceal"],             // exact
        IconName::Frame => &["select-rectangular", "selection-mode"],     // close
        IconName::Heart => &["emblem-favorite", "starred"],               // close
        IconName::Loader => &["process-working-symbolic", "content-loading"], // exact: the symbolic name outright, so Breeze's strip of frames under the plain name is never found
        IconName::LoaderCircle => &["process-working-symbolic", "content-loading"], // exact: as Loader
        IconName::MemoryStick => &["memory", "media-flash"], // approximate (GNOME) / exact (KDE: devices/64/memory.svg is a RAM module)
        IconName::Palette => &["palette", "color-select"],   // close
        IconName::PanelLeft => &["sidebar-expand-left", "sidebar-show"], // close
        IconName::PanelLeftClose => &["view-left-close", "sidebar-show"], // close
        IconName::PanelLeftOpen => &["view-left-new", "sidebar-show"], // close
        IconName::PanelRight => &["sidebar-expand-right", "sidebar-show-right"], // Breeze's pair of PanelLeft's sidebar-expand-left
        // close; the second is Breeze's twin of the sidebar-show PanelLeftClose
        // takes there where an icon of one colour is asked for
        IconName::PanelRightClose => &[
            "view-right-close",
            "sidebar-expand-right",
            "sidebar-show-right",
        ],
        IconName::PanelRightOpen => &["view-right-new", "sidebar-show-right"], // close
        IconName::ResizeCorner => &["drag-handle", "list-drag-handle"],        // close
        IconName::Settings2 => &["configure", "preferences-other"],            // close

        // --- Icons where GNOME uses a different (approximate) alternative ---
        IconName::ALargeSmall => &["format-font-size-more", "zoom-in"], // approximate
        IconName::Asterisk => &["rating", "starred"],                   // approximate
        IconName::Bell => &["notification-active", "alarm"],            // close
        IconName::Building2 => &["applications-office", "network-workgroup"], // approximate
        IconName::CaseSensitive => &["format-text-uppercase", "format-text-rich"], // approximate
        IconName::ChartPie => &["office-chart-pie", "x-office-spreadsheet"], // approximate
        IconName::ChevronsUpDown => &["handle-sort", "list-drag-handle"], // close
        IconName::ExternalLink => &["external-link", "insert-link"],    // close
        IconName::GalleryVerticalEnd => &["view-list-icons", "view-paged"], // approximate
        IconName::Github => &["vcs-branch", "applications-engineering"], // approximate
        IconName::Globe => &["globe", "web-browser"],                   // close
        IconName::Inbox => &["mail-folder-inbox", "mail-send-receive"], // close
        IconName::Inspector => &["code-context", "preferences-system-details"], // approximate
        IconName::PanelBottom => &["view-split-top-bottom", "view-dual"], // close
        IconName::PanelBottomOpen => &["view-split-top-bottom", "view-dual"], // close
        IconName::ThumbsDown => &["rating-unrated", "process-stop"],    // approximate
        IconName::ThumbsUp => &["approved", "checkbox-checked"],        // approximate

        // --- Icons with no freedesktop name ---
        // The Icon Naming Specification has no regular expression icon, and
        // none is known of Breeze or Adwaita.
        IconName::Regex => &[],
        // An `IconName` newer than this table (upstream adds icons in patch
        // releases) draws nothing from this set rather than another set's
        // glyph. The dependency canary, the test module's
        // `all_icon_names_are_the_icons_gpui_kit_assets_ships`, reports the
        // newcomer.
        #[allow(unreachable_patterns)]
        _ => &[],
    }
}

/// Default rasterization size for SVG icons.
///
/// SVGs are rasterized at 2x the typical display size (24px) to look sharp
/// on HiDPI screens. gpui uses the same 2x scale factor internally.
const SVG_RASTERIZE_SIZE: u32 = 48;

/// Convert [`IconData`] to a gpui [`ImageSource`] for rendering.
///
/// Returns `None` if the icon data cannot be converted (corrupt SVG,
/// unknown variant).
///
/// # Parameters
///
/// - `color`: If `Some`, colorizes monochrome SVGs with the given color
///   through [`colorize_monochrome_svg`] (replaces `currentColor`, explicit
///   black fills/strokes, or injects a fill attribute). Best for bundled icon
///   sets (Material, Lucide). Pass `None`
///   for system/OS icons to preserve their native palette.
///   RGBA icons are passed through unchanged regardless of this parameter.
///   The color's alpha is laid over the whole drawing once, in the picture:
///   draw it as it is, with no opacity for that alpha again. For an SVG gpui
///   tints itself (`gpui::svg`, a gpui-component `Icon`), take the bytes
///   uncolored: the tint carries the alpha.
/// - `size`: Rasterize size in pixels for SVG icons. `None` defaults to 48px
///   (2x HiDPI at 24px logical), clamped to `1..=`
///   [`MAX_ICON_SIZE`](native_theme::icons::MAX_ICON_SIZE) (512) by
///   native-theme's rasterizer. Pass
///   `logical_size * scale_factor` for DPI-correct rendering. Not used
///   without `svg-rasterize` (below).
///
/// # Without `svg-rasterize`
///
/// The `svg-rasterize` feature (on by default) rasterizes SVG icons in this
/// crate. Without it an SVG icon is still converted, never `None` for want
/// of the feature: the source is an
/// `ImageSource::Image(Image::from_bytes(ImageFormat::Svg, bytes))` holding
/// the SVG bytes, colorized first when `color` is `Some`, and gpui decodes it
/// with its own resvg (gpui `src/platform.rs:3761-3764`). That costs two
/// things. gpui decodes it in the background, so an element holding it paints
/// nothing the first time it comes up (gpui `src/elements/img.rs:537-556`).
/// And gpui chooses the raster size, twice the SVG's own size
/// (`src/svg_renderer.rs:84, 258-264`), so `size` has no effect. The bytes are
/// not parsed here, so a corrupt SVG yields `Some` and paints nothing. RGBA
/// icons are unaffected.
///
/// # Memory
///
/// With `svg-rasterize`, and for RGBA icons always, the returned source
/// carries a decoded [`gpui::RenderImage`], which takes a tile in each
/// window's sprite atlas from the first frame that draws it. On official GPUI
/// 0.3.0 and GPUI Fast 0.1.23 gpui frees an image's tiles once its last
/// handle is dropped and no frame paints it (`src/window.rs`,
/// `WindowImageAtlasCache`). Where a handle is kept, `App::drop_image` /
/// `Window::drop_image` frees them: at once where no frame paints the image,
/// else once frames stop painting it. An application that rebuilds its icons
/// -- on an icon-theme change, or a colour change that re-colorizes them --
/// and keeps a replaced source should hand it to `drop_image`. Without
/// `svg-rasterize`, an SVG icon's source is an `ImageSource::Image`, which
/// gpui decodes through its own asset cache
/// (`window.use_asset`, gpui `src/elements/img.rs:553`): the caller holds
/// no `RenderImage` to hand to `drop_image`.
///
/// # Examples
///
/// ```no_run
/// use native_theme_gpui::IconData;
/// use native_theme_gpui::icons::to_image_source;
/// use std::borrow::Cow;
///
/// # let color = gpui_kit::black();
/// let svg = IconData::Svg(Cow::Borrowed(b"<svg></svg>"));
/// let source = to_image_source(&svg, None, None);         // uncolorized, 48px
/// let colored = to_image_source(&svg, Some(color), None);  // colorized, 48px
/// let sized = to_image_source(&svg, None, Some(96));       // uncolorized, 96px
/// ```
#[must_use]
pub fn to_image_source(
    data: &IconData,
    color: Option<Hsla>,
    size: Option<u32>,
) -> Option<ImageSource> {
    match data {
        IconData::Svg(bytes) => svg_bytes_to_image_source(bytes, color, size),
        IconData::Rgba(rgba) => {
            rgba_to_render_source(rgba.width(), rgba.height(), rgba.data().to_vec())
        }
        _ => None,
    }
}

/// Convert [`IconData`] to a gpui [`ImageSource`], consuming the data.
///
/// This is the consuming variant of [`to_image_source()`]. It takes ownership
/// of the `IconData` so the caller doesn't need to keep it alive. An RGBA
/// icon's pixel buffer is converted in place and handed to gpui, not copied;
/// an SVG is converted as [`to_image_source()`] converts it, since
/// rasterization produces a new buffer.
///
/// Returns `None` if the icon data cannot be converted (corrupt SVG,
/// unknown variant).
///
/// See [`to_image_source()`] for details on the `color` and `size` parameters,
/// and for what an SVG becomes without the `svg-rasterize` feature.
#[must_use]
pub fn into_image_source(
    data: IconData,
    color: Option<Hsla>,
    size: Option<u32>,
) -> Option<ImageSource> {
    match data {
        IconData::Rgba(rgba) => {
            let (width, height) = (rgba.width(), rgba.height());
            rgba_to_render_source(width, height, rgba.into_data())
        }
        other => to_image_source(&other, color, size),
    }
}

/// Load a custom icon from an [`IconProvider`] and convert to a gpui [`ImageSource`].
///
/// Loads the provider's icon for `icon_set` through [`load_custom_icon_in`] in
/// `color` at `size`, then converts it with [`into_image_source()`] with no
/// colour of its own. [`load_custom_icon_in`] colours each set its own way: an
/// SF Symbol or a Segoe glyph is drawn in `color`, a Material or Lucide icon,
/// or the provider's own SVG, goes through the monochrome colouriser, and a
/// freedesktop icon is coloured where its foreground is left to the caller (a
/// symbolic icon's placeholders, a `currentColor` the document sets no
/// `color` for), so one whose stylesheet sets its colour (a Breeze
/// `current-color-scheme`) keeps that colour and a full-colour one its own
/// palette. `size`, clamped to `1..=`
/// [`MAX_ICON_SIZE`](native_theme::icons::MAX_ICON_SIZE) (512) by
/// [`load_custom_icon_in`] as for an SVG, reaches the system sets' loaders too: a
/// freedesktop icon is looked up at it, so a PNG one comes back from the
/// theme's directory nearest it, an SF Symbol is configured at it in points
/// and a Segoe glyph drawn at it in pixels, and the RGBA they return is
/// handed to gpui at its own size.
///
/// A freedesktop icon is looked up in `icon_theme`, the system's icon theme
/// where it is `None`: pass the resolved theme's
/// [`icons.theme`](native_theme::IconThemeSpec::theme), so the icon comes from the icon theme the role icons and the `Spinner`
/// beside it come from.
///
/// Returns `None` if the provider has no icon for the given set or if
/// conversion fails.
///
/// See [`to_image_source()`] for details on the `size` parameter, and for
/// what an SVG becomes without the `svg-rasterize` feature.
#[must_use]
pub fn custom_icon_to_image_source(
    provider: &(impl IconProvider + ?Sized),
    icon_set: native_theme::icons::IconSet,
    icon_theme: Option<&str>,
    color: Option<Hsla>,
    size: Option<u32>,
) -> Option<ImageSource> {
    let data = load_custom_icon_in(provider, icon_set, icon_theme, color.map(to_rgba), size)?;
    into_image_source(data, None, size)
}

/// Load a provider's icon (a role's, an application's own) as the theme `r`
/// draws it, and convert it to a gpui [`ImageSource`]: from `r`'s icon set
/// and icon theme (`icons.set`, `icons.theme`), a freedesktop icon's
/// `current-color-scheme` style sheet in `r`'s colours
/// ([`IconColors::from_theme`], shared spec §3.4: Breeze's icons in the
/// user's colour scheme, as KDE's own loader draws them), and an icon that
/// leaves its foreground to the caller in `r`'s text colour
/// (`colors.window.foreground`), at `size` as
/// [`custom_icon_to_image_source`] takes it. [`custom_icon_to_image_source`]
/// stays, and cannot know the theme.
///
/// An icon on a selected row takes the colours of
/// [`IconColors::selected`]: load it through the core's
/// [`load_custom_icon_with_scheme`] with
/// `Some(IconColors::from_theme(r).selected())`, then convert it with
/// [`into_image_source`].
///
/// An [`IconRole`] is a provider too, which gives the first of its
/// freedesktop names alone; [`themed_role_to_image_source`] goes on to the
/// others.
///
/// Returns `None` where the set has no icon for the provider, or the
/// conversion fails.
#[must_use]
pub fn themed_icon_to_image_source(
    r: &native_theme::ResolvedTheme,
    provider: &(impl IconProvider + ?Sized),
    size: Option<u32>,
) -> Option<ImageSource> {
    into_image_source(themed_icon_data(r, provider, size)?, None, size)
}

/// `role`'s icon as a resolved theme draws it, as
/// [`themed_icon_to_image_source`] draws a provider's, and from a
/// freedesktop icon theme the first it has of the role's names
/// ([`IconRole`]'s freedesktop names, in the core's order): an information
/// message's `emblem-information`, else `dialog-information`.
///
/// Returns `None` where the set has no icon for the role, or the conversion
/// fails.
#[must_use]
pub fn themed_role_to_image_source(
    r: &native_theme::ResolvedTheme,
    role: IconRole,
    size: Option<u32>,
) -> Option<ImageSource> {
    into_image_source(themed_role_data(r, role, size)?, None, size)
}

/// [`themed_icon_to_image_source`]'s icon before its conversion.
pub(crate) fn themed_icon_data(
    r: &native_theme::ResolvedTheme,
    provider: &(impl IconProvider + ?Sized),
    size: Option<u32>,
) -> Option<IconData> {
    themed_icon_data_in(r, provider, size, r.colors.window.foreground)
}

/// [`themed_icon_data`], an icon that leaves its foreground to the caller in
/// `color`.
pub(crate) fn themed_icon_data_in(
    r: &native_theme::ResolvedTheme,
    provider: &(impl IconProvider + ?Sized),
    size: Option<u32>,
    color: Option<native_theme::Color>,
) -> Option<IconData> {
    load_custom_icon_with_scheme(
        provider,
        r.icons.set,
        r.icons.theme.as_deref(),
        Some(IconColors::from_theme(r)),
        color,
        size,
    )
}

/// [`themed_role_to_image_source`]'s icon before its conversion.
pub(crate) fn themed_role_data(
    r: &native_theme::ResolvedTheme,
    role: IconRole,
    size: Option<u32>,
) -> Option<IconData> {
    themed_role_data_in(r, role, size, r.colors.window.foreground)
}

/// [`themed_role_data`], an icon that leaves its foreground to the caller in
/// `color`.
pub(crate) fn themed_role_data_in(
    r: &native_theme::ResolvedTheme,
    role: IconRole,
    size: Option<u32>,
    color: Option<native_theme::Color>,
) -> Option<IconData> {
    if r.icons.set != IconSet::Freedesktop {
        return load_custom_icon_with_scheme(
            &role,
            r.icons.set,
            r.icons.theme.as_deref(),
            Some(IconColors::from_theme(r)),
            color,
            size,
        );
    }
    let loader = FreedesktopLoader::new(role)
        .color_opt(color)
        .scheme_colors(IconColors::from_theme(r));
    let loader = match size {
        Some(size) => loader.size(size),
        None => loader,
    };
    let data = match r.icons.theme.as_deref() {
        Some(theme) => loader.theme(theme),
        None => loader,
    }
    .load()?;
    Some(match (data, color) {
        (IconData::Svg(svg), Some(color)) => {
            let filled = match fill_current_color(&svg, color) {
                Cow::Owned(filled) => Some(filled),
                Cow::Borrowed(_) => None,
            };
            IconData::Svg(filled.map_or(svg, Cow::Owned))
        }
        (data, _) => data,
    })
}

/// Load a gpui-component icon from a bundled icon set and convert to an [`ImageSource`].
///
/// Combines the icon-name mapping and loading steps into a single call for
/// bundled icon sets. Supports [`native_theme::icons::IconSet::Lucide`] and [`native_theme::icons::IconSet::Material`].
/// Returns `None` for other icon sets (use [`to_image_source`] with
/// [`native_theme::icons::FreedesktopLoader`] for freedesktop system icons).
///
/// See [`to_image_source()`] for details on the `color` and `size` parameters,
/// and for what an SVG becomes without the `svg-rasterize` feature.
///
/// # Examples
///
/// ```no_run
/// use gpui_kit::component::IconName;
/// use native_theme_gpui::IconSet;
/// use native_theme_gpui::icons::bundled_icon_to_image_source;
///
/// let source = bundled_icon_to_image_source(IconName::Search, IconSet::Lucide, None, None);
/// ```
#[must_use]
pub fn bundled_icon_to_image_source(
    icon: IconName,
    icon_set: native_theme::icons::IconSet,
    color: Option<Hsla>,
    size: Option<u32>,
) -> Option<ImageSource> {
    let name = match icon_set {
        native_theme::icons::IconSet::Lucide => lucide_name_for_gpui_icon(icon)?,
        native_theme::icons::IconSet::Material => material_name_for_gpui_icon(icon)?,
        _ => return None,
    };
    // G3 (Phase 93-03): per-set loader replaces the demoted bundled_icon_by_name.
    // Bundled icon sets always return IconData::Svg with Cow::Borrowed to static bytes,
    // so cow.as_ref() is a zero-copy borrow back to &'static [u8].
    let data = load_icon(name, icon_set)?;
    let IconData::Svg(cow) = data else {
        return None;
    };
    // Issue 27: pass &[u8] directly without copying to IconData::Svg
    svg_bytes_to_image_source(cow.as_ref(), color, size)
}

/// Convert raw SVG bytes to an [`ImageSource`].
///
/// This is a convenience wrapper for callers that already have SVG bytes
/// (e.g. from a typed per-set loader in [`native_theme::icons`]) and want to skip
/// the `IconData` intermediate.
///
/// See [`to_image_source()`] for details on the `color` and `size` parameters,
/// and for what an SVG becomes without the `svg-rasterize` feature.
#[must_use]
pub fn bundled_svg_to_image_source(
    svg_bytes: &[u8],
    color: Option<Hsla>,
    size: Option<u32>,
) -> Option<ImageSource> {
    // Issue 27: pass &[u8] directly without copying to IconData::Svg
    svg_bytes_to_image_source(svg_bytes, color, size)
}

/// Internal: rasterize SVG bytes to an [`ImageSource`] without copying to [`IconData`],
/// coloured through [`colorize_monochrome_svg`] where `color` is given: the
/// SVG path of [`to_image_source()`] and [`bundled_svg_to_image_source()`].
///
/// Issue 27: avoids the heap copy that wrapping in `IconData::Svg(bytes.to_vec())`
/// would incur. Issue 28: native-theme's rasterizer clamps the size to
/// `1..=`[`MAX_ICON_SIZE`](native_theme::icons::MAX_ICON_SIZE).
fn svg_bytes_to_image_source(
    svg_bytes: &[u8],
    color: Option<Hsla>,
    size: Option<u32>,
) -> Option<ImageSource> {
    let raster_size = size.unwrap_or(SVG_RASTERIZE_SIZE);
    if let Some(c) = color {
        let colored = colorize_monochrome_svg(svg_bytes, to_rgba(c));
        svg_to_render_source(&colored, raster_size)
    } else {
        svg_to_render_source(svg_bytes, raster_size)
    }
}

/// Convert all frames of an [`AnimatedIcon::Frames`] to gpui [`ImageSource`]s.
///
/// Returns `Some(AnimatedImageSources)` when the icon is the `Frames` variant,
/// with one `ImageSource` per frame. Returns `None` for `Transform` variants
/// or if any frame fails to convert.
///
/// When `color` is `Some`, every SVG frame goes through the monochrome
/// colouriser, as in [`to_image_source()`]: the colour is for a monochrome
/// bundled set's frames (Material, Lucide). Pass `None` for a system set's
/// frames, which this colouriser would repaint over the theme's own colours,
/// or colour them per set with [`animated_frames_to_image_sources_for()`].
///
/// **All-or-nothing semantics:** if any single frame fails to rasterize, the
/// entire animation returns `None`. This prevents timing glitches where a
/// dropped frame would cause the animation to play faster than intended.
///
/// **Call this once and cache the result.** Do not call on every frame tick --
/// SVG rasterization is expensive. Index into the cached `Vec` using a
/// timer-driven frame counter.
///
/// Without the `svg-rasterize` feature each SVG frame is an undecoded
/// `ImageSource::Image` that gpui decodes in the background (see
/// [`to_image_source()`]), so each frame is blank the first time it is shown
/// and the animation flickers through its first pass.
///
/// Callers should check [`native_theme::detect::prefers_reduced_motion()`] and fall
/// back to [`AnimatedIcon::first_frame()`] for a static display when the user
/// has requested reduced motion.
///
/// # Examples
///
/// ```no_run
/// use native_theme_gpui::IconSet;
/// use native_theme_gpui::icons::{animated_frames_to_image_sources, AnimatedImageSources};
/// use native_theme_gpui::native_theme::icons::load_icon_indicator;
///
/// if let Some(AnimatedImageSources { sources, frame_duration_ms, .. }) =
///     load_icon_indicator(IconSet::Lucide, None)
///         .and_then(|anim| animated_frames_to_image_sources(&anim, None, None))
/// {
///     // Cache `sources`, then on each timer tick (every `frame_duration_ms` ms):
///     // frame_index = (frame_index + 1) % sources.len();
///     // gpui_kit::img(sources[frame_index].clone())
/// }
/// ```
#[must_use]
pub fn animated_frames_to_image_sources(
    anim: &AnimatedIcon,
    color: Option<Hsla>,
    size: Option<u32>,
) -> Option<AnimatedImageSources> {
    frames_to_image_sources(anim, |frame| to_image_source(frame, color, size))
}

/// Convert all frames of an [`AnimatedIcon::Frames`] of `set` to gpui
/// [`ImageSource`]s, each SVG frame coloured as `set` colours it.
///
/// With `color` given, a Material or Lucide frame goes through
/// [`colorize_monochrome_svg`], as in [`to_image_source()`]; a freedesktop
/// frame has its `currentColor` filled in `color` only where the document
/// sets no `color` of its own ([`fill_current_color`]), so a theme whose
/// stylesheet sets one (Breeze's `process-working`, under
/// `.ColorScheme-Text { color:#232629 }`) keeps it, and a symbolic frame
/// whose `currentColor` nothing resolves is drawn in `color`, not black; an
/// SF Symbols or Segoe Fluent frame, and any RGBA frame, is drawn as it is.
/// With `color` `None` every frame is drawn as it is.
///
/// Otherwise as [`animated_frames_to_image_sources()`]: `None` for a
/// `Transform` animation or if any frame fails to convert, and the result is
/// for caching, not for every frame tick.
///
/// The frames are converted, not loaded: a freedesktop indicator the
/// application loads itself comes from the icon theme it passes to
/// [`load_icon_indicator(set, theme)`](native_theme::icons::load_icon_indicator),
/// the resolved theme's [`icons.theme`](native_theme::IconThemeSpec::theme)
/// for the one the role
/// icons and the `Spinner` come from.
///
/// # Examples
///
/// ```no_run
/// use native_theme_gpui::icons::animated_frames_to_image_sources_for;
/// use native_theme_gpui::native_theme::icons::load_icon_indicator;
///
/// # let text_color = gpui_kit::black();
/// let resolved = native_theme_gpui::native_theme::Theme::from_system_or_default().resolve_current();
/// let set = resolved.icons.set;
/// let frames = load_icon_indicator(set, resolved.icons.theme.as_deref())
///     .and_then(|anim| animated_frames_to_image_sources_for(set, &anim, Some(text_color), None));
/// ```
#[must_use]
pub fn animated_frames_to_image_sources_for(
    set: IconSet,
    anim: &AnimatedIcon,
    color: Option<Hsla>,
    size: Option<u32>,
) -> Option<AnimatedImageSources> {
    let color = color.map(to_rgba);
    frames_to_image_sources(anim, |frame| match frame {
        IconData::Svg(bytes) => {
            let svg = match (set, color) {
                (IconSet::Material | IconSet::Lucide, Some(c)) => {
                    Cow::Owned(colorize_monochrome_svg(bytes, c))
                }
                (IconSet::Freedesktop, Some(c)) => fill_current_color(bytes, c),
                _ => Cow::Borrowed(bytes.as_ref()),
            };
            svg_bytes_to_image_source(&svg, None, size)
        }
        other => to_image_source(other, None, size),
    })
}

/// Each frame of an [`AnimatedIcon::Frames`] through `convert`, all or
/// nothing: `None` for a `Transform` animation or if any frame fails, so a
/// dropped frame never makes the animation play faster.
fn frames_to_image_sources(
    anim: &AnimatedIcon,
    convert: impl Fn(&IconData) -> Option<ImageSource>,
) -> Option<AnimatedImageSources> {
    match anim {
        AnimatedIcon::Frames(data) => {
            let sources: Option<Vec<ImageSource>> = data.frames().iter().map(convert).collect();
            sources.map(|s| AnimatedImageSources {
                sources: s,
                frame_duration_ms: data.frame_duration_ms(),
            })
        }
        _ => None,
    }
}

/// Wrap a gpui [`Svg`] element with continuous rotation animation.
///
/// Returns an animated element that spins 360 degrees over `duration_ms`
/// milliseconds, repeating infinitely. Uses linear easing for constant-speed
/// rotation suitable for loading spinners.
///
/// `duration_ms` comes from [`native_theme::icons::TransformAnimation::Spin`].
/// `animation_id` must be unique among sibling animated elements (accepts
/// `&'static str`, integer IDs, or any `impl Into<ElementId>`).
///
/// This is pure data construction -- no gpui render context is needed to call
/// this function. Only `paint()` on the resulting element requires a window.
///
/// Callers should check [`native_theme::detect::prefers_reduced_motion()`] and fall
/// back to a static icon when the user has requested reduced motion.
///
/// The period is a [`NonZeroU32`], as the icon data's is: gpui divides the
/// elapsed time by it, and a zero period would make the rotation NaN, which
/// a debug build asserts against (gpui `src/elements/animation.rs`,
/// `AnimationElement::request_layout`). A zero does not compile:
///
/// ```compile_fail,E0308
/// use native_theme_gpui::icons::with_spin_animation;
///
/// let _ = with_spin_animation(gpui_kit::svg(), "spin", 0);
/// ```
///
/// # Examples
///
/// ```no_run
/// use gpui_kit::Styled;
/// use native_theme_gpui::icons::with_spin_animation;
/// use native_theme_gpui::native_theme::icons::load_icon_indicator;
/// use native_theme_gpui::{IconData, IconSet, TransformAnimation};
///
/// if let Some(anim) = load_icon_indicator(IconSet::Material, None)
///     && let (Some(IconData::Svg(bytes)), Some(TransformAnimation::Spin { duration_ms })) =
///         (anim.icon(), anim.animation())
/// {
///     let spinner = gpui_kit::svg().data(bytes).size_6();
///     let animated = with_spin_animation(spinner, "my-spinner", *duration_ms);
///     // Use `animated` as a child element in your gpui view
/// }
/// ```
#[must_use]
pub fn with_spin_animation(
    element: Svg,
    animation_id: impl Into<gpui::ElementId>,
    duration_ms: NonZeroU32,
) -> impl gpui::IntoElement {
    element.with_animation(
        animation_id,
        Animation::new(Duration::from_millis(u64::from(duration_ms.get()))).repeat(),
        |el, delta| el.with_transformation(Transformation::rotate(percentage(delta))),
    )
}

/// Rasterize SVG bytes and return them as a decoded [`ImageSource`].
///
/// Returns `None` if rasterization fails (corrupt SVG, empty data).
#[cfg(feature = "svg-rasterize")]
fn svg_to_render_source(svg_bytes: &[u8], size: u32) -> Option<ImageSource> {
    let Ok(IconData::Rgba(rgba)) = native_theme::rasterize::rasterize_svg(svg_bytes, size) else {
        return None;
    };
    let (width, height) = (rgba.width(), rgba.height());
    rgba_to_render_source(width, height, rgba.into_data())
}

/// Hand SVG bytes to gpui as an undecoded [`ImageSource::Image`].
///
/// Without `svg-rasterize` this crate has no rasterizer of its own; gpui
/// decodes `ImageFormat::Svg` itself (gpui `src/platform.rs:3761-3764`),
/// in the background and at twice the SVG's own size
/// (`src/svg_renderer.rs:84, 258-264`), so `size` is not used. The bytes are
/// not parsed here: this returns `Some` for any input, and an SVG gpui cannot
/// parse paints nothing.
#[cfg(not(feature = "svg-rasterize"))]
fn svg_to_render_source(svg_bytes: &[u8], _size: u32) -> Option<ImageSource> {
    Some(ImageSource::Image(Arc::new(gpui::Image::from_bytes(
        gpui::ImageFormat::Svg,
        svg_bytes.to_vec(),
    ))))
}

/// Wrap RGBA pixels in a [`RenderImage`], which is what gpui draws from,
/// converting the buffer in place.
///
/// `ImageSource::Render` is answered from the value itself, in the frame that
/// asks for it; `ImageSource::Image` goes through `window.use_asset`, which
/// returns nothing until a background decode finishes, so an element holding
/// one paints nothing the first time it comes up (gpui
/// `src/elements/img.rs:537-556`). An icon this connector has already
/// rasterized has no reason to be encoded only for gpui to decode it again.
///
/// The pixels are converted the way gpui's own decoder converts them: it turns
/// the decoded image into RGBA8 and then swaps each pixel's first and third
/// byte, leaving a BGRA buffer, and premultiplies nothing (gpui
/// `src/platform.rs:3603-3617`, the `RenderImage` it builds at `:3769`).
///
/// Returns `None` for zero dimensions, for a buffer whose length is not
/// `width × height × 4`, and for dimensions whose product overflows.
///
/// A [`RenderImage`] takes a tile in each window's sprite atlas from the first
/// frame that draws it. On official GPUI 0.3.0 and GPUI Fast 0.1.23 gpui frees
/// an image's tiles once its last handle is dropped and no frame paints it
/// (`src/window.rs`, `WindowImageAtlasCache`). Where a handle is kept,
/// `App::drop_image` / `Window::drop_image` frees them, as gpui's own image
/// cache does when it evicts an entry (gpui-pre 0.3.16 and GPUI Fast 0.1.22
/// `src/elements/image_cache.rs:233, 262, 273`): at once where no frame paints the image, else once frames stop
/// painting it. An application that rebuilds its icons -- on an icon-theme
/// change, or a colour change that re-colorizes them -- and keeps a replaced
/// source should hand it to `App::drop_image`.
fn rgba_to_render_source(width: u32, height: u32, mut pixels: Vec<u8>) -> Option<ImageSource> {
    if width == 0 || height == 0 {
        return None;
    }
    let expected = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)?;
    if pixels.len() != expected {
        return None;
    }
    // `as_chunks_mut::<4>()` yields `[u8; 4]` pixels, so the destructuring is
    // irrefutable and needs no indexing.
    for [r, _g, b, _a] in pixels.as_chunks_mut::<4>().0 {
        std::mem::swap(r, b);
    }
    let buffer = image::RgbaImage::from_raw(width, height, pixels)?;
    Some(ImageSource::Render(Arc::new(RenderImage::new([
        image::Frame::new(buffer),
    ]))))
}

/// An `Hsla` colour as a [`native_theme::Color`] of 8-bit channels, each
/// clamped to `0.0..=1.0`, its alpha with them: the pictures made in it are
/// drawn as they are, so nothing else lays the alpha.
fn to_rgba(color: Hsla) -> native_theme::Color {
    let rgba: gpui::Rgba = color.into();
    native_theme::Color::from_srgb8(
        (rgba.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba.a.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

/// What a caller of [`load_gpui_icon`] can draw. `Mask`: only an icon a mask
/// of one colour carries as it is, which is how gpui draws an SVG by its path
/// (gpui `src/svg_renderer.rs`, `render_alpha_mask`), so the lookup passes
/// over an icon in several colours and a raster for the next one the set's
/// order comes to. `Any`: any icon the set has, for a caller that draws an
/// image in its own colours too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum IconUse {
    /// Only an icon a mask of one colour carries as it is.
    Mask,
    /// Any icon the set has.
    Any,
}

/// An icon [`load_gpui_icon`] found, with whether a mask carries it
/// ([`mask_drawable`]): `Some(true)` an SVG that paints one colour,
/// `Some(false)` an icon a mask cannot carry (pixels, several colours, nothing
/// painted, an embedded image), `None` an SVG not judged, without the
/// `svg-rasterize` feature.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct GpuiIcon {
    /// The icon as its loader gave it.
    pub data: IconData,
    /// Whether a mask of one colour carries it ([`mask_drawable`]).
    pub mask: Option<bool>,
}

/// The icon of `set` for gpui-component's `icon`: under Lucide and Material
/// the bundled icon of the table's name ([`lucide_name_for_gpui_icon`],
/// [`material_name_for_gpui_icon`]; `StarFill` has no Lucide name, `StarOff`
/// no Material one); under Freedesktop, on Linux, the first of the entry's
/// names ([`freedesktop_name_candidates`]) that `icon_theme` (else the
/// system's icon theme) has, through
/// [`FreedesktopLoader::any`](native_theme::icons::FreedesktopLoader::any), at
/// `size` (else the loader's default) and with `color` given to a symbolic
/// icon; under SF Symbols, on macOS, and Segoe Fluent, on Windows, the symbol
/// or glyph of the table's name ([`sf_symbols_name_for_gpui_icon`],
/// [`segoe_fluent_name_for_gpui_icon`]) at `size` (else the loader's default)
/// and in `color`, or as the loader draws it without one. `None` where the
/// set has no such icon, and for a system's set on another system. A
/// set's own feature off (`lucide-icons`, `material-icons`, `system-icons`),
/// its loader finds nothing, so neither does the lookup. `size` and `color`
/// reach the system sets' loaders only: the bundled sets are scalable and
/// coloured where they are drawn.
///
/// Under [`IconUse::Mask`] a freedesktop icon that [`mask_drawable`] does not
/// judge `Some(true)` is passed over for the next one the loader's order comes
/// to ([`FreedesktopLoader::load_where`](native_theme::icons::FreedesktopLoader::load_where)),
/// a bundled one gives `None`, and a symbol or a glyph, which is pixels, comes
/// as the SVG `mask_svg` makes of them, a symbol in the square the set's own
/// `square` fills, so a chevron keeps its size beside it; gpui draws a mask at
/// twice the device pixels it is shown at, so ask for as many. Under
/// [`IconUse::Any`] the first icon found
/// is served. The result's [`GpuiIcon::mask`] is the judgement.
///
/// This is the lookup the `WidgetIcons` handle serves gpui-component's widgets
/// from, with `Some(16)`, no colour and `IconUse::Mask`, a freedesktop icon's
/// style sheet in the told theme's colours (`IconColors::from_theme`), and
/// `WidgetIcons::icon` at the size it draws at; an application's own icons
/// for the same names take their size and colour. Without `svg-rasterize` no
/// SVG is judged, and `IconUse::Mask` finds none.
#[must_use]
pub fn load_gpui_icon(
    icon: IconName,
    set: IconSet,
    icon_theme: Option<&str>,
    size: Option<u32>,
    color: Option<native_theme::Color>,
    usage: IconUse,
) -> Option<GpuiIcon> {
    load_gpui_icon_with_scheme(icon, set, icon_theme, size, color, None, usage)
}

/// [`load_gpui_icon`], with `scheme_colors` written into a freedesktop
/// icon's `current-color-scheme` style sheet where they are `Some`
/// ([`FreedesktopLoader::scheme_colors`](native_theme::icons::FreedesktopLoader::scheme_colors),
/// shared spec §3.4); the bundled sets have no style sheets. Give it
/// `Some(IconColors::from_theme(r))` to draw a name as the theme `r` draws
/// its icons, in its scheme's colours whichever of a theme's light and dark
/// icon themes the files come from, as [`themed_icon_to_image_source`] and
/// the `WidgetIcons` handle load theirs.
#[must_use]
pub fn load_gpui_icon_with_scheme(
    icon: IconName,
    set: IconSet,
    icon_theme: Option<&str>,
    size: Option<u32>,
    color: Option<native_theme::Color>,
    scheme_colors: Option<IconColors>,
    usage: IconUse,
) -> Option<GpuiIcon> {
    #[cfg(not(target_os = "linux"))]
    let _ = (icon_theme, scheme_colors);
    // A symbol or a glyph is pixels: for a mask, an SVG with them in it, in a
    // square at least `side` across.
    let pixels = |data: IconData, side: Option<u32>| match usage {
        IconUse::Any => {
            let mask = mask_drawable(&data);
            Some(GpuiIcon { data, mask })
        }
        #[cfg(feature = "svg-rasterize")]
        IconUse::Mask => {
            let data = mask::framed_icon(&data, side)?;
            let mask = mask_drawable(&data);
            Some(GpuiIcon { data, mask })
        }
        #[cfg(not(feature = "svg-rasterize"))]
        IconUse::Mask => {
            let _ = side;
            None
        }
    };
    let bundled = |data: Option<IconData>| {
        let data = data?;
        let mask = mask_drawable(&data);
        (usage == IconUse::Any || mask == Some(true)).then_some(GpuiIcon { data, mask })
    };
    match set {
        IconSet::Lucide => {
            bundled(native_theme::icons::LucideLoader::new(lucide_name_for_gpui_icon(icon)?).load())
        }
        IconSet::Material => bundled(
            native_theme::icons::MaterialLoader::new(material_name_for_gpui_icon(icon)?).load(),
        ),
        IconSet::SfSymbols => {
            let symbol = |name: &'static str| {
                let mut loader = native_theme::icons::SfSymbolsLoader::new(name).color_opt(color);
                if let Some(size) = size {
                    loader = loader.size(size);
                }
                loader.load()
            };
            let data = symbol(sf_symbols_name_for_gpui_icon(icon)?)?;
            // A symbol's pixels end where its drawing does, so a chevron or a
            // cross alone would fill its box: the set's own square is the box.
            static SIDES: Mutex<BTreeMap<Option<u32>, u32>> = Mutex::new(BTreeMap::new());
            let side = match usage {
                IconUse::Mask => square_side(&SIDES, size, || symbol("square")),
                IconUse::Any => None,
            };
            pixels(data, side)
        }
        IconSet::SegoeFluent => {
            let name = segoe_fluent_name_for_gpui_icon(icon)?;
            let mut loader = native_theme::icons::SegoeFluentLoader::new(name).color_opt(color);
            if let Some(size) = size {
                loader = loader.size(size);
            }
            pixels(loader.load()?, None)
        }
        #[cfg(target_os = "linux")]
        IconSet::Freedesktop => {
            let mut loader =
                native_theme::icons::FreedesktopLoader::any(freedesktop_name_candidates(icon))
                    .color_opt(color);
            if let Some(size) = size {
                loader = loader.size(size);
            }
            if let Some(theme) = icon_theme {
                loader = loader.theme(theme);
            }
            if let Some(colors) = scheme_colors {
                loader = loader.scheme_colors(colors);
            }
            match usage {
                IconUse::Any => {
                    let data = loader.load()?;
                    let mask = mask_drawable(&data);
                    Some(GpuiIcon { data, mask })
                }
                IconUse::Mask => {
                    let mut mask = None;
                    let data = loader.load_where(|data| {
                        mask = mask_drawable(data);
                        mask == Some(true)
                    })?;
                    Some(GpuiIcon { data, mask })
                }
            }
        }
        _ => None,
    }
}

/// How many pixels across the SF Symbols' own `square` is at `size`, as
/// `draw` draws it: drawn once for a size and kept in `sides`. `None` where
/// it is not drawn, and each symbol then stands in a square of its own longer
/// side.
fn square_side(
    sides: &Mutex<BTreeMap<Option<u32>, u32>>,
    size: Option<u32>,
    draw: impl FnOnce() -> Option<IconData>,
) -> Option<u32> {
    let sides = || sides.lock().unwrap_or_else(PoisonError::into_inner);
    let known = sides().get(&size).copied();
    if known.is_some() {
        return known;
    }
    let Some(IconData::Rgba(square)) = draw() else {
        return None;
    };
    let side = square.width().max(square.height());
    sides().insert(size, side);
    Some(side)
}

/// Whether gpui's mask carries `data` as it is: an SVG counts as one colour
/// where every pixel it paints, rasterised at 16 px by native-theme, has the
/// same red, green and blue, whatever its alpha, within the rounding of
/// antialiased edges; a symbolic icon with half-transparent parts is one
/// colour, and so is one of a colour that is not grey, which gpui paints in
/// the widget's colour, as it paints every icon. `Some(false)` for an SVG in
/// several colours, one that paints nothing, one that embeds an image
/// (native-theme's rasteriser does not draw it and gpui's does) but for the
/// SVG `mask_svg` makes of an icon's pixels, and for pixels, which `mask_svg`
/// makes an SVG of where they are of one colour; `None` for an SVG without the
/// `svg-rasterize` feature, which has no rasteriser to judge it. The test is by what the icon paints, not by its
/// text: an icon may set its colours through a stylesheet, as Breeze's do. For
/// an application that draws an icon it loaded itself (by role, through
/// [`native_theme::icons::load_custom_icon_in`], or by a loader) as an
/// `Icon`, a mask in the widget's text colour: where this is `Some(false)`,
/// draw it with `gpui::img` instead, in its own colours (see
/// [`to_image_source`]), or not at all where the widget takes an `Icon`
/// alone. [`load_gpui_icon`] gives the same answer in [`GpuiIcon::mask`].
#[must_use]
pub fn mask_drawable(data: &IconData) -> Option<bool> {
    match data {
        IconData::Svg(bytes) => {
            #[cfg(feature = "svg-rasterize")]
            {
                if mask::is_framed(bytes) {
                    return Some(true);
                }
                if embeds_image(bytes) {
                    return Some(false);
                }
                let Ok(IconData::Rgba(rgba)) =
                    native_theme::rasterize::rasterize_svg(bytes, ONE_COLOUR_TEST_SIZE)
                else {
                    return Some(false);
                };
                Some(one_colour_deviation(&rgba).is_some_and(|d| d <= ONE_COLOUR_TOLERANCE))
            }
            #[cfg(not(feature = "svg-rasterize"))]
            {
                let _ = bytes;
                None
            }
        }
        _ => Some(false),
    }
}

/// The size [`mask_drawable`] rasterises an SVG at: the widget icons' lookup
/// size.
#[cfg(feature = "svg-rasterize")]
const ONE_COLOUR_TEST_SIZE: u32 = 16;

/// The boundary between the rounding of antialiased edges, which a one-colour
/// icon gives, and a second colour ([`one_colour_deviation`] at
/// [`ONE_COLOUR_TEST_SIZE`]): the geometric mean, rounded down, of the two
/// sides measured on 2026-11-19 with resvg 0.48.1 over the bundled Lucide and
/// Material sets and the installed Breeze, Breeze Dark and Adwaita themes
/// (`docs/evidence/widget-icons/2026-11-19/`): the largest deviation of a
/// one-colour icon, 570 (Breeze's `weather-clear-night-symbolic`; the bundled
/// sets' largest is 492), and the smallest of an icon in several colours,
/// 25500 (Breeze's `cpu`). No deviation lay between them; the mean leaves the
/// same margin, a factor of 6.7, to each side.
#[cfg(feature = "svg-rasterize")]
const ONE_COLOUR_TOLERANCE: u32 = 3812;

/// Whether `svg` holds an element named `image` or `feImage`, with or without
/// a namespace prefix: an image native-theme's rasteriser does not draw (it is
/// built without resvg's `raster-images`), so only the text shows it. A
/// mention inside a comment counts too.
#[cfg(feature = "svg-rasterize")]
fn embeds_image(svg: &[u8]) -> bool {
    let is_name = |name: &[u8]| match name.split_first() {
        Some((first, rest)) => {
            let start = |b: u8| b.is_ascii_alphabetic() || b == b'_' || b >= 0x80;
            start(*first)
                && rest
                    .iter()
                    .all(|&b| start(b) || b.is_ascii_digit() || b == b'-' || b == b'.')
        }
        None => false,
    };
    svg.split(|&b| b == b'<').skip(1).any(|tag| {
        let Some(end) = tag
            .iter()
            .position(|&b| b.is_ascii_whitespace() || b == b'/' || b == b'>')
        else {
            return false;
        };
        let Some((name, _)) = tag.split_at_checked(end) else {
            return false;
        };
        let local = match name.iter().position(|&b| b == b':') {
            Some(colon) => match name.split_at_checked(colon) {
                Some((prefix, rest)) if is_name(prefix) => rest.strip_prefix(b":").unwrap_or(rest),
                _ => return false,
            },
            None => name,
        };
        local == b"image" || local == b"feImage"
    })
}

/// How far the pixels `rgba` paints stray from one colour: each painted pixel
/// (alpha above 0) is compared with the reference, the first painted pixel of
/// the greatest alpha `A`, by the largest over its red, green and blue of its
/// alpha times the channel's difference, less the reference's rounding
/// allowance `ρ` (`0` where `A` is 255, else `⌈255 / A⌉`: the rasteriser's
/// division back from premultiplied values rounds a channel by up to that).
/// The largest of these; `None` where no pixel is painted.
#[cfg(feature = "svg-rasterize")]
fn one_colour_deviation(rgba: &native_theme::icons::RgbaData) -> Option<u32> {
    let [rr, rg, rb, ra] = densest_pixel(rgba)?;
    let allowance = if ra == 255 {
        0
    } else {
        254u32
            .saturating_add(u32::from(ra))
            .checked_div(u32::from(ra))?
    };
    painted_pixels(rgba)
        .map(|&[r, g, b, a]| {
            [(r, rr), (g, rg), (b, rb)]
                .into_iter()
                .map(|(c, reference)| {
                    u32::from(a)
                        .saturating_mul(u32::from(c.abs_diff(reference)).saturating_sub(allowance))
                })
                .fold(0, u32::max)
        })
        .max()
}

/// The pixels `rgba` paints: those of an alpha above 0.
#[cfg(feature = "svg-rasterize")]
fn painted_pixels(rgba: &native_theme::icons::RgbaData) -> impl Iterator<Item = &[u8; 4]> {
    rgba.data()
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|&&[_, _, _, a]| a > 0)
}

/// The first painted pixel of the greatest alpha: an icon of one colour's
/// colour. `None` where no pixel is painted.
#[cfg(feature = "svg-rasterize")]
fn densest_pixel(rgba: &native_theme::icons::RgbaData) -> Option<[u8; 4]> {
    painted_pixels(rgba)
        .fold(None, |best: Option<&[u8; 4]>, pixel| {
            let [_, _, _, a] = *pixel;
            match best {
                Some(&[_, _, _, best_a]) if best_a >= a => best,
                _ => Some(pixel),
            }
        })
        .copied()
}

/// The freedesktop icon a title bar under
/// [`WindowIconRule::KWinDecoration`](native_theme::WindowIconRule::KWinDecoration)
/// shows for a window with no icon of its own (kde-more.md K953).
#[cfg(target_os = "linux")]
const WINDOW_ICON_FALLBACK: &str = "wayland";

/// Whether `r` places the window's icon first at the title bar's leading
/// end: its `window.window_icon_rule` is `KWinDecoration` and its
/// `caption_layout`'s leading end starts with
/// [`CaptionButtonKind::WindowIcon`](native_theme::CaptionButtonKind::WindowIcon).
pub(crate) fn window_icon_leads(r: &native_theme::ResolvedTheme) -> bool {
    r.window.window_icon_rule == Some(native_theme::WindowIconRule::KWinDecoration)
        && r.window.caption_layout.as_ref().is_some_and(|layout| {
            layout.leading.first() == Some(&native_theme::CaptionButtonKind::WindowIcon)
        })
}

/// The title bar's refinement before its font ([`crate::geometry::title_bar`]):
/// where the window icon's rule ([`window_icon_leads`]) places its box, the
/// box and the icon's size stated, the bar's leading padding is none, the
/// box ([`window_icon`]) standing at its own margin from the bar's corner
/// (kde-more.md K952); otherwise nothing, the bar's own padding kept. From
/// right to left in the title bar's direction
/// ([`ThemeContext::title_bar_direction`](native_theme::ThemeContext::title_bar_direction))
/// the right padding is none and the left one the bar's own: the leading
/// end is the right one, where gpui-component's bar has no padding on Linux
/// (`title_bar.rs`, `pl` alone) and, off Linux and macOS, its start padding
/// under a right-to-left layout direction (`ps`), and the box stands at its
/// margin from the right corner (K972).
pub(crate) fn title_bar_lead(r: &native_theme::ResolvedTheme) -> gpui::StyleRefinement {
    let mut bar = gpui::StyleRefinement::default();
    if !matches!(window_icon_place(r), Ok(Some(_))) {
        return bar;
    }
    let none = Some(gpui::DefiniteLength::Absolute(
        gpui::AbsoluteLength::Pixels(gpui::Pixels::ZERO),
    ));
    match r.context.title_bar_direction() {
        native_theme::Direction::Rtl => bar.padding.right = none,
        _ => bar.padding.left = none,
    }
    bar
}

/// A window's icon for [`window_icon`], converted once: keep it while the
/// icon, the theme's `window.caption_icon(WindowIcon).size`, the icon set
/// and the icon theme stay, since a source made again at each frame is
/// uploaded again.
#[derive(Clone)]
pub struct WindowIcon {
    source: ImageSource,
    /// The icon's own pixels, for one of pixels; `None` for a vector icon.
    pixels: Option<[f32; 2]>,
}

impl std::fmt::Debug for WindowIcon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WindowIcon")
            .field("pixels", &self.pixels)
            .finish_non_exhaustive()
    }
}

impl WindowIcon {
    /// `data`, the application's icon, an SVG rasterised at `r`'s
    /// `window.caption_icon(WindowIcon).size`; `None` where `r` places no
    /// icon in the title bar or leaves its box or size unstated
    /// ([`window_icon`] reports which), or `data` cannot be converted.
    #[must_use]
    pub fn new(r: &native_theme::ResolvedTheme, data: &IconData) -> Option<Self> {
        let size = window_icon_place(r).ok()??.size;
        let pixels = match data {
            IconData::Rgba(rgba) => {
                let own = |pixels: u32| u16::try_from(pixels).ok().map(f32::from);
                Some([own(rgba.width())?, own(rgba.height())?])
            }
            _ => None,
        };
        Some(Self {
            source: to_image_source(data, None, raster_size(size))?,
            pixels,
        })
    }

    /// The icon `r`'s rule gives a window with none of its own: the
    /// freedesktop icon `wayland` at the box's size from `icon_theme` where
    /// `set` is [`IconSet::Freedesktop`] (kde-more.md K953), none under any
    /// other set (never another set's), nor where `r` places no icon or
    /// leaves its box or size unstated.
    #[must_use]
    pub fn fallback(
        r: &native_theme::ResolvedTheme,
        set: IconSet,
        icon_theme: Option<&str>,
    ) -> Option<Self> {
        let place = window_icon_place(r).ok()??;
        let side = place.box_size[0].max(place.box_size[1]);
        let data = window_icon_fallback(set, icon_theme, side)?;
        Self::new(r, &data)
    }

    /// The application's icon as a theme icon, `name` from `icon_theme`
    /// (the system's where `None`) at the box's size, under the freedesktop
    /// set alone, as a window manager draws a window whose icon is a theme
    /// icon. Where `r` states the icon's colour,
    /// `window.caption_icon(WindowIcon).color`, it is written as the
    /// `ColorScheme-Text` colour of the icon's `current-color-scheme` style
    /// sheet, where the icon theme follows the colour scheme
    /// ([`FreedesktopLoader::scheme_colors`]), so a monochrome theme icon,
    /// one ink as Breeze's action icons, is drawn in it: kde-breeze states
    /// the Header set's text colour, its Inactive group's in an inactive
    /// window (kde-more.md K970), so the inactive bar takes one made from the
    /// theme resolved for an inactive window (`ThemeContext::window_active`
    /// false). A colour icon, an icon with no such sheet, one from an icon
    /// theme that does not follow the colour scheme, and any icon where `r`
    /// states no colour keep their own colours (K953).
    ///
    /// `None` under any other set, where `r` places no icon or leaves its box
    /// or size unstated, or where the icon theme has no such icon.
    #[must_use]
    pub fn named(
        r: &native_theme::ResolvedTheme,
        set: IconSet,
        name: &str,
        icon_theme: Option<&str>,
    ) -> Option<Self> {
        use native_theme::{CaptionButtonKind, IconStated, WidgetState};
        let place = window_icon_place(r).ok()??;
        let side = place.box_size[0].max(place.box_size[1]);
        let icon = r
            .window
            .caption_icon(CaptionButtonKind::WindowIcon, WidgetState::NONE);
        let ink = icon
            .stated
            .contains(IconStated::COLOR)
            .then_some(icon.color);
        let data = window_icon_named(set, name, icon_theme, side, ink)?;
        Self::new(r, &data)
    }
}

/// Where `r` places the window's icon ([`window_icon_leads`]): the box's
/// size and margin, `window.caption_button(WindowIcon)`'s `min_size` and
/// `margin`, and the icon's size, `window.caption_icon(WindowIcon).size`.
struct WindowIconPlace {
    box_size: [f32; 2],
    margin: native_theme::Edges,
    size: f32,
}

/// [`WindowIconPlace`] of `r`; `None` where it places no icon, and
/// [`Unmapped`](crate::Unmapped) where it places one but leaves the box's
/// size or the icon's unstated.
fn window_icon_place(r: &native_theme::ResolvedTheme) -> crate::Mapped<Option<WindowIconPlace>> {
    use native_theme::{CaptionButtonKind, WidgetState};
    if !window_icon_leads(r) {
        return Ok(None);
    }
    let part = r
        .window
        .caption_button(CaptionButtonKind::WindowIcon, WidgetState::NONE);
    let icon = r
        .window
        .caption_icon(CaptionButtonKind::WindowIcon, WidgetState::NONE);
    let rtl = r.context.title_bar_direction() == native_theme::Direction::Rtl;
    window_icon_place_of(&part, &icon, rtl).map(Some)
}

/// [`WindowIconPlace`] of the icon's box `part` and the icon `icon`, laid
/// from the right where `rtl`; [`Unmapped`](crate::Unmapped) where the
/// box's size or the icon's is unstated, or the box's margin on the top or
/// on the side it is laid from.
fn window_icon_place_of(
    part: &native_theme::PartStyle,
    icon: &native_theme::IconStyle,
    rtl: bool,
) -> crate::Mapped<WindowIconPlace> {
    use native_theme::PartStated;
    let [Some(width), Some(height)] = part.min_size else {
        return Err(crate::Unmapped(
            "window.caption_button(WindowIcon, NONE).min_size",
        ));
    };
    let side = if rtl {
        PartStated::MARGIN_RIGHT
    } else {
        PartStated::MARGIN_LEFT
    };
    if !part.stated.contains(PartStated::MARGIN_TOP | side) {
        return Err(crate::Unmapped(
            "window.caption_button(WindowIcon, NONE).margin",
        ));
    }
    if !icon.stated.contains(native_theme::IconStated::SIZE) {
        return Err(crate::Unmapped(
            "window.caption_icon(WindowIcon, NONE).size",
        ));
    }
    Ok(WindowIconPlace {
        box_size: [width, height],
        margin: part.margin,
        size: icon.size,
    })
}

/// The window's icon for the leading end of gpui-component's `TitleBar`,
/// where the theme `r` places one there (its `window.window_icon_rule` is
/// `KWinDecoration` and its `caption_layout`'s leading end starts with
/// `WindowIcon`): give it in one child with the title, as high as the bar
/// (which spreads its children), before the title, or after it from right to left in the title
/// bar's direction
/// ([`ThemeContext::title_bar_direction`](native_theme::ThemeContext::title_bar_direction),
/// K972). The box is `window.caption_button(WindowIcon)`'s
/// size (its `min_size`), at its margin's top and left from the bar's top
/// left corner, the bar's own leading padding being none under the rule
/// ([`geometry::title_bar`](crate::geometry::title_bar)); from right to
/// left at its margin's top and right from the top right corner of the
/// bar's children, pushed to their end, the icon itself not mirrored.
/// The connector's `widgets::TitleBar` lays the caption buttons out as the
/// theme's `caption_layout` states them, close the leftmost from right to
/// left; gpui-component's own `TitleBar` lays its window controls out by the
/// platform's button layout (`title_bar.rs`, `window_button_layout`), which
/// the connector cannot set. `icon` is the
/// application's ([`WindowIcon::new`]), or the rule's for a window with
/// none ([`WindowIcon::fallback`]). An icon of pixels smaller than the box
/// on a side is drawn at its own size, centred, not scaled up; any other is
/// drawn at `window.caption_icon(WindowIcon).size` (kde-more.md K952, K953).
/// With no icon (`None`) the box is laid empty, so the title stands where
/// it stands beside an icon, the bar's leading padding being none.
///
/// `Ok(None)` where the theme places no icon there (gpui-component's own
/// bar, which has none, and its leading padding); [`Unmapped`](crate::Unmapped)
/// where it places one but states no box size or no icon size, the bar then
/// keeping its leading padding. A press on the box opens nothing (KWin
/// opens the window menu at its release, K969), and the place of an icon
/// the layout puts at the trailing end is not measured, so none is placed
/// there.
pub fn window_icon(
    r: &native_theme::ResolvedTheme,
    icon: Option<&WindowIcon>,
) -> crate::Mapped<Option<gpui::Div>> {
    use gpui::{InteractiveElement as _, ParentElement as _, Styled as _};
    let Some(place) = window_icon_place(r)? else {
        return Ok(None);
    };
    let [box_w, box_h] = place.box_size;
    let image = icon.map(|icon| {
        let drawn = match icon.pixels {
            Some([w, h]) if w < box_w || h < box_h => [w, h],
            _ => [place.size, place.size],
        };
        gpui::img(icon.source.clone())
            .flex_none()
            .w(gpui::px(drawn[0]))
            .h(gpui::px(drawn[1]))
            .debug_selector(|| "native-window-icon-image".into())
    });
    let rtl = r.context.title_bar_direction() == native_theme::Direction::Rtl;
    let frame = gpui::div()
        .flex_none()
        .self_start()
        .mt(gpui::px(place.margin.top));
    let frame = if rtl {
        frame.ml_auto().mr(gpui::px(place.margin.right))
    } else {
        frame.ml(gpui::px(place.margin.left))
    };
    Ok(Some(
        frame
            .w(gpui::px(box_w))
            .h(gpui::px(box_h))
            .flex()
            .items_center()
            .justify_center()
            .debug_selector(|| "native-window-icon".into())
            .children(image),
    ))
}

/// `size` logical pixels rounded to the whole pixels an SVG is rasterised
/// at; `None` where that is not from 1 to `u16::MAX`.
fn raster_size(size: f32) -> Option<u32> {
    let whole = size.round();
    (whole >= 1.0 && whole <= f32::from(u16::MAX)).then_some(whole as u32)
}

/// [`WindowIcon::fallback`]'s icon data: [`WINDOW_ICON_FALLBACK`] at `size`
/// from `icon_theme`, under the freedesktop set alone.
fn window_icon_fallback(set: IconSet, icon_theme: Option<&str>, size: f32) -> Option<IconData> {
    #[cfg(target_os = "linux")]
    if set == IconSet::Freedesktop {
        let mut loader = FreedesktopLoader::new(WINDOW_ICON_FALLBACK).size(raster_size(size)?);
        if let Some(theme) = icon_theme {
            loader = loader.theme(theme);
        }
        return loader.load();
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (set, icon_theme, size);
    None
}

/// [`WindowIcon::named`]'s icon data: `name` at `size` from `icon_theme`,
/// under the freedesktop set alone, `ink` written as its style sheet's
/// `ColorScheme-Text` where given.
fn window_icon_named(
    set: IconSet,
    name: &str,
    icon_theme: Option<&str>,
    size: f32,
    ink: Option<native_theme::Color>,
) -> Option<IconData> {
    #[cfg(target_os = "linux")]
    if set == IconSet::Freedesktop {
        let mut loader = FreedesktopLoader::new(name).size(raster_size(size)?);
        if let Some(ink) = ink {
            let mut colors = IconColors::default();
            colors.text = Some(ink);
            loader = loader.scheme_colors(colors);
        }
        if let Some(theme) = icon_theme {
            loader = loader.theme(theme);
        }
        return loader.load();
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (set, name, icon_theme, size, ink);
    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    use crate::icon_fixture::Child;

    /// Every `IconName`, once. The macro writes the list and, from the same
    /// identifiers, `variant_name`, whose `match` needs a wildcard arm, as
    /// `IconName` is `#[non_exhaustive]`; so a variant upstream adds is
    /// reported by the dependency canary,
    /// `all_icon_names_are_the_icons_gpui_kit_assets_ships`, while the
    /// library's tables, which end in a wildcard, keep building for
    /// applications. A variant listed twice is an unreachable pattern, which
    /// `clippy -D warnings` rejects.
    macro_rules! all_icon_names {
        ($($variant:ident),* $(,)?) => {
            pub(super) const ALL_ICON_NAMES: &[IconName] = &[$(IconName::$variant),*];

            /// The variant's identifier, for failure messages (`IconName`
            /// has no `Debug`).
            pub(super) fn variant_name(icon: &IconName) -> &'static str {
                match icon {
                    $(IconName::$variant => stringify!($variant),)*
                    _ => "a variant this list lacks",
                }
            }
        };
    }
    all_icon_names!(
        ALargeSmall,
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        ArrowUp,
        Asterisk,
        Ban,
        Battery,
        BatteryCharging,
        BatteryFull,
        BatteryLow,
        BatteryMedium,
        BatteryWarning,
        Bell,
        BookOpen,
        Bot,
        Building2,
        Calendar,
        CaseSensitive,
        ChartPie,
        Check,
        ChevronDown,
        ChevronLeft,
        ChevronRight,
        ChevronsUpDown,
        ChevronUp,
        CircleAlert,
        CircleCheck,
        CircleUser,
        CircleX,
        Close,
        Copy,
        Cpu,
        Dash,
        Delete,
        Ellipsis,
        EllipsisVertical,
        ExternalLink,
        Eye,
        EyeOff,
        File,
        FileText,
        Folder,
        FolderClosed,
        FolderOpen,
        Frame,
        GalleryVerticalEnd,
        Github,
        Globe,
        HardDrive,
        Heart,
        HeartOff,
        Inbox,
        Info,
        Inspector,
        LayoutDashboard,
        Loader,
        LoaderCircle,
        Map,
        Maximize,
        MemoryStick,
        Menu,
        Mic,
        Minimize,
        Minus,
        Moon,
        Network,
        Palette,
        PanelBottom,
        PanelBottomOpen,
        PanelLeft,
        PanelLeftClose,
        PanelLeftOpen,
        PanelRight,
        PanelRightClose,
        PanelRightOpen,
        Pause,
        Play,
        Plus,
        Redo,
        Redo2,
        RefreshCw,
        Regex,
        Replace,
        ResizeCorner,
        RotateCw,
        Search,
        Settings,
        Settings2,
        SortAscending,
        SortDescending,
        Square,
        SquareTerminal,
        Star,
        StarFill,
        StarOff,
        Sun,
        ThumbsDown,
        ThumbsUp,
        TriangleAlert,
        Undo,
        Undo2,
        User,
        WindowClose,
        WindowMaximize,
        WindowMinimize,
        WindowRestore,
        WholeWord,
    );

    pub(super) fn same_variant(a: &IconName, b: &IconName) -> bool {
        // IconName derives neither PartialEq nor Debug (icon_named! emits Clone only).
        std::mem::discriminant(a) == std::mem::discriminant(b)
    }

    /// Variants a set legitimately lacks (v0.5.8 spec §10.1). Every `None` a table
    /// returns must be listed here with its reason; a missing mapping cannot
    /// hide as an intentional one.
    const LUCIDE_NONE_ALLOWED: &[(IconName, &str)] = &[(
        IconName::StarFill,
        "Lucide has no filled star; gpui-kit's star-fill.svg is Lucide's star with fill added",
    )];
    const MATERIAL_NONE_ALLOWED: &[(IconName, &str)] =
        &[(IconName::StarOff, "Material Symbols has no star-off glyph")];
    #[cfg(target_os = "linux")]
    pub(super) const FREEDESKTOP_NONE_ALLOWED: &[(IconName, &str)] = &[(
        IconName::Regex,
        "no freedesktop name for a regular expression is known",
    )];

    /// Whether the freedesktop table may have no name for `icon`.
    #[cfg(target_os = "linux")]
    pub(super) fn freedesktop_gap(icon: &IconName) -> bool {
        FREEDESKTOP_NONE_ALLOWED
            .iter()
            .any(|(gap, _)| same_variant(gap, icon))
    }

    /// Without `Regex` in the tables the find bar's regular expression button
    /// draws gpui-component's Lucide glyph under every set, or, under a served
    /// one, nothing.
    #[test]
    fn regex_maps_in_every_table_that_has_one() {
        assert_eq!(lucide_name_for_gpui_icon(IconName::Regex), Some("regex"));
        assert_eq!(
            material_name_for_gpui_icon(IconName::Regex),
            Some("regular_expression")
        );
        #[cfg(target_os = "linux")]
        assert_eq!(
            freedesktop_name_candidates(IconName::Regex),
            &[] as &[&str],
            "a name found for it is an icon to check, and its gap to drop"
        );
    }

    #[test]
    fn whole_word_maps_in_every_table() {
        assert_eq!(
            lucide_name_for_gpui_icon(IconName::WholeWord),
            Some("whole-word")
        );
        assert_eq!(
            material_name_for_gpui_icon(IconName::WholeWord),
            Some("match_word")
        );
        #[cfg(target_os = "linux")]
        assert_eq!(
            freedesktop_name_candidates(IconName::WholeWord),
            &["format-text-underline"]
        );
    }

    /// The window's maximize and restore glyphs are the core's for the two
    /// roles in both bundled sets, not the arrows of a full screen
    /// (`Maximize`, a panel's zoom, keeps those).
    #[test]
    fn the_window_glyphs_are_the_roles() {
        use native_theme::icons::icon_name as role_name;
        for (icon, role) in [
            (IconName::WindowMaximize, IconRole::WindowMaximize),
            (IconName::WindowRestore, IconRole::WindowRestore),
        ] {
            assert_eq!(
                material_name_for_gpui_icon(icon.clone()),
                role_name(role, IconSet::Material),
                "{role:?}"
            );
            assert_eq!(
                lucide_name_for_gpui_icon(icon),
                role_name(role, IconSet::Lucide),
                "{role:?}"
            );
        }
        assert_eq!(
            material_name_for_gpui_icon(IconName::Maximize),
            Some("open_in_full")
        );
    }

    #[test]
    fn mic_and_square_map_to_the_sets_own_glyphs() {
        assert_eq!(lucide_name_for_gpui_icon(IconName::Mic), Some("mic"));
        assert_eq!(lucide_name_for_gpui_icon(IconName::Square), Some("square"));
        assert_eq!(material_name_for_gpui_icon(IconName::Mic), Some("mic"));
        assert_eq!(
            material_name_for_gpui_icon(IconName::Square),
            Some("square")
        );
    }

    /// The SF Symbols' square is drawn once for a size, its longer side
    /// kept; one that is not drawn leaves each symbol its own square, and is
    /// asked for again. Drawn for each symbol it doubled a table's loading,
    /// and a failure of it emptied the whole set.
    #[test]
    fn the_symbols_square_is_drawn_once_for_a_size() {
        let sides = Mutex::new(BTreeMap::new());
        let drawn = std::cell::Cell::new(0);
        let square = |width: u32, height: u32| {
            drawn.set(drawn.get() + 1);
            IconData::rgba(width, height, vec![255; (width * height * 4) as usize])
        };
        assert_eq!(square_side(&sides, Some(16), || None), None);
        assert_eq!(square_side(&sides, Some(16), || square(14, 13)), Some(14));
        assert_eq!(square_side(&sides, Some(16), || square(14, 13)), Some(14));
        assert_eq!(drawn.get(), 1, "one drawing for a size");
        assert_eq!(square_side(&sides, None, || square(27, 28)), Some(28));
        assert_eq!(drawn.get(), 2);
    }

    #[test]
    fn every_none_is_an_allowed_gap() {
        for icon in ALL_ICON_NAMES {
            if lucide_name_for_gpui_icon(icon.clone()).is_none() {
                assert!(
                    LUCIDE_NONE_ALLOWED
                        .iter()
                        .any(|(a, _)| same_variant(a, icon)),
                    "{} has no Lucide mapping and is not in LUCIDE_NONE_ALLOWED",
                    variant_name(icon)
                );
            }
            if material_name_for_gpui_icon(icon.clone()).is_none() {
                assert!(
                    MATERIAL_NONE_ALLOWED
                        .iter()
                        .any(|(a, _)| same_variant(a, icon)),
                    "{} has no Material mapping and is not in MATERIAL_NONE_ALLOWED",
                    variant_name(icon)
                );
            }
        }
    }

    /// §10.1: a table may only name a file that is actually bundled.
    #[cfg(all(feature = "lucide-icons", feature = "material-icons"))]
    #[test]
    fn every_some_resolves_in_its_bundle() {
        use native_theme::icons::IconSet;
        for icon in ALL_ICON_NAMES {
            if let Some(name) = lucide_name_for_gpui_icon(icon.clone()) {
                assert!(
                    bundled_icon_to_image_source(icon.clone(), IconSet::Lucide, None, None)
                        .is_some(),
                    "Lucide name {name} is not bundled"
                );
            }
            if let Some(name) = material_name_for_gpui_icon(icon.clone()) {
                assert!(
                    bundled_icon_to_image_source(icon.clone(), IconSet::Material, None, None)
                        .is_some(),
                    "Material name {name} is not bundled"
                );
            }
        }
    }

    #[test]
    fn lucide_table_returns_lucide_names_for_the_former_gpui_names() {
        assert_eq!(lucide_name_for_gpui_icon(IconName::Close), Some("x"));
        assert_eq!(lucide_name_for_gpui_icon(IconName::WindowClose), Some("x"));
        assert_eq!(lucide_name_for_gpui_icon(IconName::Dash), Some("minus"));
        assert_eq!(
            lucide_name_for_gpui_icon(IconName::WindowMinimize),
            Some("minus")
        );
        assert_eq!(lucide_name_for_gpui_icon(IconName::Inspector), Some("scan"));
        assert_eq!(
            lucide_name_for_gpui_icon(IconName::ResizeCorner),
            Some("grip")
        );
        assert_eq!(
            lucide_name_for_gpui_icon(IconName::SortAscending),
            Some("arrow-up-narrow-wide")
        );
        assert_eq!(
            lucide_name_for_gpui_icon(IconName::SortDescending),
            Some("arrow-down-wide-narrow")
        );
        assert_eq!(
            lucide_name_for_gpui_icon(IconName::WindowMaximize),
            Some("square")
        );
        assert_eq!(
            lucide_name_for_gpui_icon(IconName::WindowRestore),
            Some("copy")
        );
        assert_eq!(lucide_name_for_gpui_icon(IconName::StarFill), None);
        assert_eq!(material_name_for_gpui_icon(IconName::StarOff), None);
    }

    // --- icon_name tests ---

    #[test]
    fn icon_name_dialog_warning_maps_to_triangle_alert() {
        assert!(matches!(
            icon_name(IconRole::DialogWarning),
            Some(IconName::TriangleAlert)
        ));
    }

    #[test]
    fn icon_name_dialog_error_maps_to_circle_x() {
        assert!(matches!(
            icon_name(IconRole::DialogError),
            Some(IconName::CircleX)
        ));
    }

    #[test]
    fn icon_name_dialog_info_maps_to_info() {
        assert!(matches!(
            icon_name(IconRole::DialogInfo),
            Some(IconName::Info)
        ));
    }

    #[test]
    fn icon_name_dialog_success_maps_to_circle_check() {
        assert!(matches!(
            icon_name(IconRole::DialogSuccess),
            Some(IconName::CircleCheck)
        ));
    }

    #[test]
    fn icon_name_window_close_maps() {
        assert!(matches!(
            icon_name(IconRole::WindowClose),
            Some(IconName::WindowClose)
        ));
    }

    #[test]
    fn icon_name_action_copy_maps_to_copy() {
        assert!(matches!(
            icon_name(IconRole::ActionCopy),
            Some(IconName::Copy)
        ));
    }

    #[test]
    fn icon_name_nav_back_maps_to_chevron_left() {
        assert!(matches!(
            icon_name(IconRole::NavBack),
            Some(IconName::ChevronLeft)
        ));
    }

    #[test]
    fn icon_name_file_generic_maps_to_file() {
        assert!(matches!(
            icon_name(IconRole::FileGeneric),
            Some(IconName::File)
        ));
    }

    #[test]
    fn icon_name_status_check_maps_to_check() {
        assert!(matches!(
            icon_name(IconRole::StatusCheck),
            Some(IconName::Check)
        ));
    }

    #[test]
    fn icon_name_user_account_maps_to_user() {
        assert!(matches!(
            icon_name(IconRole::UserAccount),
            Some(IconName::User)
        ));
    }

    #[test]
    fn icon_name_notification_maps_to_bell() {
        assert!(matches!(
            icon_name(IconRole::Notification),
            Some(IconName::Bell)
        ));
    }

    // None cases
    #[test]
    fn icon_name_shield_returns_none() {
        assert!(icon_name(IconRole::Shield).is_none());
    }

    #[test]
    fn icon_name_lock_returns_none() {
        assert!(icon_name(IconRole::Lock).is_none());
    }

    #[test]
    fn icon_name_action_save_returns_none() {
        assert!(icon_name(IconRole::ActionSave).is_none());
    }

    #[test]
    fn icon_name_help_returns_none() {
        assert!(icon_name(IconRole::Help).is_none());
    }

    #[test]
    fn icon_name_dialog_question_returns_none() {
        assert!(icon_name(IconRole::DialogQuestion).is_none());
    }

    // Count test: at least 28 roles map to Some
    #[test]
    fn icon_name_maps_at_least_28_roles() {
        let some_count = IconRole::ALL
            .iter()
            .filter(|r| icon_name(**r).is_some())
            .count();
        assert!(
            some_count >= 28,
            "Expected at least 28 mappings, got {}",
            some_count
        );
    }

    #[test]
    fn icon_name_maps_exactly_35_roles() {
        let some_count = IconRole::ALL
            .iter()
            .filter(|r| icon_name(**r).is_some())
            .count();
        assert_eq!(
            some_count, 35,
            "Expected exactly 35 mappings, got {some_count}"
        );
    }

    // The count the README, the table docs and the showcase's gallery state.
    // `all_icon_names_are_the_icons_gpui_kit_assets_ships` reports a variant
    // upstream adds; this fails when the list changes, as the reminder to
    // update those counts.
    #[test]
    fn all_icon_names_count_matches_gpui_component() {
        assert_eq!(
            ALL_ICON_NAMES.len(),
            108,
            "ALL_ICON_NAMES count changed (got {}) -- update the list",
            ALL_ICON_NAMES.len()
        );
    }

    /// The dependency canary: `ALL_ICON_NAMES` is the icon list gpui-kit-assets
    /// ships, its `default-icons.txt`, from which gpui-component makes
    /// `IconName` and each variant's path (gpui-component 1.0.0 `src/icon.rs`,
    /// `component_icon_names`). The list is read from the package `cargo
    /// metadata` resolves, so a compatibility run on a newer release fails
    /// here, naming each icon of the list no entry has and each entry the list
    /// lacks.
    #[test]
    fn all_icon_names_are_the_icons_gpui_kit_assets_ships() {
        use gpui_component::IconNamed as _;
        let out = std::process::Command::new(env!("CARGO"))
            .args(["metadata", "--format-version", "1"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("cargo metadata runs");
        assert!(
            out.status.success(),
            "cargo metadata failed: {:?}",
            out.status
        );
        let meta: serde_json::Value =
            serde_json::from_slice(&out.stdout).expect("metadata is JSON");
        let manifests: Vec<&str> = meta["packages"]
            .as_array()
            .expect("cargo metadata lists packages")
            .iter()
            .filter(|p| p["name"] == "gpui-kit-assets")
            .filter_map(|p| p["manifest_path"].as_str())
            .collect();
        let [manifest] = manifests.as_slice() else {
            panic!("not one gpui-kit-assets in the cargo metadata: {manifests:?}");
        };
        let list = std::path::Path::new(manifest).with_file_name("default-icons.txt");
        let text = std::fs::read_to_string(&list)
            .unwrap_or_else(|e| panic!("{} does not read: {e}", list.display()));
        let shipped: std::collections::BTreeSet<&str> =
            text.lines().filter(|line| !line.is_empty()).collect();
        assert!(!shipped.is_empty(), "{} lists no icon", list.display());
        let ours: Vec<(String, &str)> = ALL_ICON_NAMES
            .iter()
            .map(|icon| (icon.clone().path().to_string(), variant_name(icon)))
            .collect();
        let without_entry: Vec<&str> = shipped
            .iter()
            .copied()
            .filter(|path| !ours.iter().any(|(ours, _)| ours == path))
            .collect();
        let not_shipped: Vec<String> = ours
            .iter()
            .filter(|(path, _)| !shipped.contains(path.as_str()))
            .map(|(path, variant)| format!("{variant} ({path})"))
            .collect();
        assert!(
            without_entry.is_empty() && not_shipped.is_empty(),
            "ALL_ICON_NAMES is not {}: icons of the list with no entry {without_entry:?}; \
             entries the list lacks {not_shipped:?}",
            list.display()
        );
    }

    // Issue 45: data-driven icon mapping regression tests covering all 35 Some() mappings.
    // Uses matches!() since IconName doesn't implement PartialEq.
    #[test]
    fn icon_name_data_driven() {
        // 0.7.0 added IconName::RefreshCw, native-theme's ActionRefresh glyph.
        assert!(matches!(
            icon_name(IconRole::ActionRefresh),
            Some(IconName::RefreshCw)
        ));
        // Dialog / Alert
        assert!(matches!(
            icon_name(IconRole::DialogWarning),
            Some(IconName::TriangleAlert)
        ));
        assert!(matches!(
            icon_name(IconRole::DialogError),
            Some(IconName::CircleX)
        ));
        assert!(matches!(
            icon_name(IconRole::DialogInfo),
            Some(IconName::Info)
        ));
        assert!(matches!(
            icon_name(IconRole::DialogSuccess),
            Some(IconName::CircleCheck)
        ));
        // Message: `Alert`'s icon of each kind
        assert!(matches!(
            icon_name(IconRole::MessageInfo),
            Some(IconName::Info)
        ));
        assert!(matches!(
            icon_name(IconRole::MessageWarning),
            Some(IconName::TriangleAlert)
        ));
        assert!(matches!(
            icon_name(IconRole::MessageError),
            Some(IconName::CircleX)
        ));
        assert!(matches!(
            icon_name(IconRole::MessageSuccess),
            Some(IconName::CircleCheck)
        ));
        // Window Controls
        assert!(matches!(
            icon_name(IconRole::WindowClose),
            Some(IconName::WindowClose)
        ));
        assert!(matches!(
            icon_name(IconRole::WindowMinimize),
            Some(IconName::WindowMinimize)
        ));
        assert!(matches!(
            icon_name(IconRole::WindowMaximize),
            Some(IconName::WindowMaximize)
        ));
        assert!(matches!(
            icon_name(IconRole::WindowRestore),
            Some(IconName::WindowRestore)
        ));
        // Common Actions
        assert!(matches!(
            icon_name(IconRole::ActionDelete),
            Some(IconName::Delete)
        ));
        assert!(matches!(
            icon_name(IconRole::ActionCopy),
            Some(IconName::Copy)
        ));
        assert!(matches!(
            icon_name(IconRole::ActionUndo),
            Some(IconName::Undo2)
        ));
        assert!(matches!(
            icon_name(IconRole::ActionRedo),
            Some(IconName::Redo2)
        ));
        assert!(matches!(
            icon_name(IconRole::ActionSearch),
            Some(IconName::Search)
        ));
        assert!(matches!(
            icon_name(IconRole::ActionSettings),
            Some(IconName::Settings)
        ));
        assert!(matches!(
            icon_name(IconRole::ActionAdd),
            Some(IconName::Plus)
        ));
        assert!(matches!(
            icon_name(IconRole::ActionRemove),
            Some(IconName::Minus)
        ));
        // Navigation
        assert!(matches!(
            icon_name(IconRole::NavBack),
            Some(IconName::ChevronLeft)
        ));
        assert!(matches!(
            icon_name(IconRole::NavForward),
            Some(IconName::ChevronRight)
        ));
        assert!(matches!(
            icon_name(IconRole::NavUp),
            Some(IconName::ChevronUp)
        ));
        assert!(matches!(
            icon_name(IconRole::NavDown),
            Some(IconName::ChevronDown)
        ));
        assert!(matches!(icon_name(IconRole::NavMenu), Some(IconName::Menu)));
        // Files / Places
        assert!(matches!(
            icon_name(IconRole::FileGeneric),
            Some(IconName::File)
        ));
        assert!(matches!(
            icon_name(IconRole::FolderClosed),
            Some(IconName::FolderClosed)
        ));
        assert!(matches!(
            icon_name(IconRole::FolderOpen),
            Some(IconName::FolderOpen)
        ));
        assert!(matches!(
            icon_name(IconRole::TrashEmpty),
            Some(IconName::Delete)
        ));
        // Status
        assert!(matches!(
            icon_name(IconRole::StatusBusy),
            Some(IconName::Loader)
        ));
        assert!(matches!(
            icon_name(IconRole::StatusCheck),
            Some(IconName::Check)
        ));
        assert!(matches!(
            icon_name(IconRole::StatusError),
            Some(IconName::CircleX)
        ));
        // System
        assert!(matches!(
            icon_name(IconRole::UserAccount),
            Some(IconName::User)
        ));
        assert!(matches!(
            icon_name(IconRole::Notification),
            Some(IconName::Bell)
        ));
        // None cases
        assert!(icon_name(IconRole::Shield).is_none());
        assert!(icon_name(IconRole::Lock).is_none());
        assert!(icon_name(IconRole::Help).is_none());
    }

    // --- to_image_source tests ---

    /// The decoded image behind a source, or a failure naming the variant that
    /// came instead. `ImageSource::Image` is the one that blinks: gpui decodes
    /// it through `window.use_asset` and the element paints nothing until that
    /// finishes (gpui `src/elements/img.rs:537-556`).
    fn rendered(source: ImageSource) -> std::sync::Arc<gpui::RenderImage> {
        match source {
            ImageSource::Render(image) => image,
            ImageSource::Image(_) => panic!("an icon was handed to gpui undecoded, as bytes"),
            _ => panic!("an icon was handed to gpui as something other than a decoded image"),
        }
    }

    #[cfg(feature = "svg-rasterize")]
    #[test]
    fn to_image_source_svg_returns_a_decoded_image() {
        // Valid SVG that resvg can parse
        let svg = IconData::Svg(
            std::borrow::Cow::Borrowed(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><circle cx='12' cy='12' r='10' fill='red'/></svg>"),
        );
        let source = to_image_source(&svg, None, Some(8)).expect("valid SVG should convert");
        let image = rendered(source);
        assert_eq!(image.frame_count(), 1);
        assert_eq!(
            image.size(0),
            gpui::size(gpui::DevicePixels(8), gpui::DevicePixels(8))
        );
    }

    #[test]
    fn to_image_source_rgba_returns_a_decoded_image_in_gpuis_channel_order() {
        let rgba = IconData::rgba(
            2,
            2,
            vec![
                255, 0, 0, 255, // red
                0, 255, 0, 255, // green
                0, 0, 255, 255, // blue
                255, 255, 0, 255, // yellow
            ],
        )
        .expect("a 2 x 2 buffer");
        let source = to_image_source(&rgba, None, None).expect("RGBA should convert");
        let image = rendered(source);
        assert_eq!(image.frame_count(), 1);
        // A `RenderImage` holds BGRA, which is what gpui's own decoder leaves
        // behind: it converts to RGBA8 and then swaps each pixel's first and
        // third byte (gpui `src/platform.rs:3612-3615`).
        assert_eq!(
            image.as_bytes(0),
            Some(
                [
                    0, 0, 255, 255, // red
                    0, 255, 0, 255, // green
                    255, 0, 0, 255, // blue
                    0, 255, 255, 255, // yellow
                ]
                .as_slice()
            )
        );
    }

    #[test]
    fn to_image_source_with_color() {
        let svg = IconData::Svg(
            std::borrow::Cow::Borrowed(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><path d='M0 0' stroke='currentColor'/></svg>"),
        );
        let color = gpui::hsla(0.0, 1.0, 0.5, 1.0);
        let result = to_image_source(&svg, Some(color), None);
        assert!(result.is_some(), "colorized SVG should convert");
    }

    #[cfg(feature = "svg-rasterize")]
    #[test]
    fn to_image_source_with_custom_size() {
        let svg = IconData::Svg(
            std::borrow::Cow::Borrowed(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><circle cx='12' cy='12' r='10' fill='red'/></svg>"),
        );
        let result = to_image_source(&svg, None, Some(32));
        assert!(result.is_some(), "custom size SVG should convert");
    }

    // Issue 28: size clamping
    #[cfg(feature = "svg-rasterize")]
    #[test]
    fn to_image_source_clamps_oversized() {
        let svg = IconData::Svg(
            std::borrow::Cow::Borrowed(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><circle cx='12' cy='12' r='10' fill='red'/></svg>"),
        );
        // Should not panic or OOM with a huge size -- gets clamped to 512
        let result = to_image_source(&svg, None, Some(99999));
        assert!(result.is_some(), "oversized should clamp and still convert");
    }

    #[cfg(feature = "svg-rasterize")]
    #[test]
    fn to_image_source_clamps_zero_size() {
        let svg = IconData::Svg(
            std::borrow::Cow::Borrowed(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><circle cx='12' cy='12' r='10' fill='red'/></svg>"),
        );
        // Size 0 should clamp to 1
        let result = to_image_source(&svg, None, Some(0));
        assert!(result.is_some(), "zero size should clamp to 1 and convert");
    }

    /// Without `svg-rasterize` an SVG is still an icon: gpui gets the
    /// (colorized) SVG bytes and decodes them itself.
    #[cfg(not(feature = "svg-rasterize"))]
    #[test]
    fn to_image_source_svg_without_rasterize_hands_gpui_the_svg() {
        let svg = IconData::Svg(
            std::borrow::Cow::Borrowed(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><path d='M0 0' stroke='currentColor'/></svg>"),
        );
        let Some(ImageSource::Image(image)) = to_image_source(&svg, None, None) else {
            panic!("an SVG without svg-rasterize should become an undecoded SVG image");
        };
        assert_eq!(image.format, gpui::ImageFormat::Svg);
        assert_eq!(image.bytes.as_slice(), svg_bytes(&svg));

        let color = gpui::hsla(0.0, 1.0, 0.5, 1.0);
        let Some(ImageSource::Image(colored)) = to_image_source(&svg, Some(color), None) else {
            panic!("a colorized SVG without svg-rasterize should become an undecoded SVG image");
        };
        assert_eq!(colored.format, gpui::ImageFormat::Svg);
        assert_ne!(colored.bytes.as_slice(), svg_bytes(&svg));
        assert_eq!(
            colored.bytes,
            colorize_monochrome_svg(svg_bytes(&svg), to_rgba(color))
        );
    }

    #[cfg(not(feature = "svg-rasterize"))]
    fn svg_bytes(data: &IconData) -> &[u8] {
        match data {
            IconData::Svg(bytes) => bytes,
            _ => panic!("not an SVG"),
        }
    }

    // --- decoded-image tests ---

    #[test]
    fn rgba_to_render_source_keeps_the_pixels_and_the_size() {
        let rgba = vec![0u8; 4 * 4 * 4]; // 4x4 image
        let image = rendered(rgba_to_render_source(4, 4, rgba.clone()).expect("valid input"));
        assert_eq!(
            image.size(0),
            gpui::size(gpui::DevicePixels(4), gpui::DevicePixels(4))
        );
        assert_eq!(image.as_bytes(0).map(<[u8]>::len), Some(rgba.len()));
    }

    #[test]
    fn rgba_to_render_source_pixel_order_is_bgra() {
        // Input RGBA: R=0xAA, G=0xBB, B=0xCC, A=0xDD
        let rgba = vec![0xAA, 0xBB, 0xCC, 0xDD];
        let image = rendered(rgba_to_render_source(1, 1, rgba).expect("valid input"));
        assert_eq!(image.as_bytes(0), Some([0xCC, 0xBB, 0xAA, 0xDD].as_slice()));
    }

    #[test]
    fn rgba_to_render_source_zero_width_returns_none() {
        let rgba = vec![0u8; 4];
        assert!(rgba_to_render_source(0, 1, rgba).is_none());
    }

    #[test]
    fn rgba_to_render_source_zero_height_returns_none() {
        let rgba = vec![0u8; 4];
        assert!(rgba_to_render_source(1, 0, rgba).is_none());
    }

    #[test]
    fn rgba_to_render_source_mismatched_length_returns_none() {
        // 2x2 image expects 16 bytes, provide 12
        let rgba = vec![0u8; 12];
        assert!(rgba_to_render_source(2, 2, rgba).is_none());
    }

    #[test]
    fn rgba_to_render_source_oversized_length_returns_none() {
        // 2x2 image expects 16 bytes, provide 20
        let rgba = vec![0u8; 20];
        assert!(rgba_to_render_source(2, 2, rgba).is_none());
    }

    /// The HSL conversion official GPUI does (`src/color.rs:194-221`), by hand:
    /// h 0, s 1, l 0.5 has chroma 1 and m 0, so (1, 0, 0); h 0.5 (sector 3,
    /// `(m, x + m, c + m)`), s 1, l 0.25 has chroma 0.5, x 0.5 and m 0, so
    /// (0, 0.5, 0.5), and 0.5 × 255 = 127.5 rounds to 128. The alpha is kept:
    /// 0.4 × 255 = 102.
    #[test]
    fn to_rgba_is_the_rgba_of_the_hsla() {
        assert_eq!(
            to_rgba(gpui::hsla(0.0, 1.0, 0.5, 1.0)),
            native_theme::Color::from_srgb8(255, 0, 0, 255)
        );
        assert_eq!(
            to_rgba(gpui::hsla(0.5, 1.0, 0.25, 0.4)),
            native_theme::Color::from_srgb8(0, 128, 128, 102)
        );
    }

    /// A picture made in a translucent colour holds the alpha, and once: a
    /// black SVG in red at 0.4 is 102 of 255 at each pixel, where the colour
    /// made opaque gave 255 (D1).
    #[cfg(feature = "svg-rasterize")]
    #[test]
    fn a_picture_keeps_the_alpha_of_its_colour() {
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="black" d="M0 0h24v24H0z"/></svg>"#;
        let red = gpui::hsla(0.0, 1.0, 0.5, 0.4);
        let image = rendered(
            bundled_svg_to_image_source(svg, Some(red), Some(24)).expect("the SVG converts"),
        );
        let alphas: Vec<u8> = image
            .as_bytes(0)
            .expect("the image has a frame")
            .as_chunks()
            .0
            .iter()
            .map(|[_, _, _, alpha]| *alpha)
            .collect();
        assert!(
            alphas.len() == 24 * 24 && alphas.iter().all(|alpha| alpha.abs_diff(102) <= 1),
            "the picture's alphas are {alphas:?}"
        );
    }

    // --- into_image_source tests ---

    #[test]
    fn into_image_source_svg_returns_some() {
        let svg = IconData::Svg(
            std::borrow::Cow::Borrowed(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><circle cx='12' cy='12' r='10' fill='red'/></svg>"),
        );
        let result = into_image_source(svg, None, None);
        assert!(result.is_some(), "valid SVG should convert");
    }

    #[test]
    fn into_image_source_rgba_is_the_buffer_in_bgra_order() {
        let rgba = IconData::rgba(
            2,
            2,
            vec![
                255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255,
            ],
        )
        .expect("a 2 x 2 buffer");
        let image = rendered(into_image_source(rgba, None, None).expect("RGBA should convert"));
        assert_eq!(
            image.size(0),
            gpui::size(gpui::DevicePixels(2), gpui::DevicePixels(2))
        );
        assert_eq!(
            image.as_bytes(0),
            Some(
                [
                    0, 0, 255, 255, 0, 255, 0, 255, 255, 0, 0, 255, 0, 255, 255, 255
                ]
                .as_slice()
            )
        );
    }

    #[test]
    fn into_image_source_with_color() {
        let svg = IconData::Svg(
            std::borrow::Cow::Borrowed(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><path d='M0 0' stroke='currentColor'/></svg>"),
        );
        let color = gpui::hsla(0.0, 1.0, 0.5, 1.0);
        let result = into_image_source(svg, Some(color), None);
        assert!(result.is_some(), "colorized SVG should convert");
    }

    // --- custom_icon tests ---

    // Test helper: minimal IconProvider that returns a bundled SVG
    #[derive(Debug)]
    struct TestCustomIcon;

    impl native_theme::icons::IconProvider for TestCustomIcon {
        fn icon_name(&self, _set: native_theme::icons::IconSet) -> Option<&str> {
            None // No system name -- forces bundled SVG path
        }
        fn icon_svg(
            &self,
            _set: native_theme::icons::IconSet,
        ) -> Option<std::borrow::Cow<'static, [u8]>> {
            Some(std::borrow::Cow::Borrowed(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><circle cx='12' cy='12' r='10'/></svg>"))
        }
    }

    // Provider with no mappings at all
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
    fn custom_icon_to_image_source_with_svg_provider_returns_some() {
        let result = custom_icon_to_image_source(
            &TestCustomIcon,
            native_theme::icons::IconSet::Material,
            None,
            None,
            None,
        );
        assert!(result.is_some());
    }

    #[test]
    fn custom_icon_to_image_source_with_empty_provider_returns_none() {
        let result = custom_icon_to_image_source(
            &EmptyProvider,
            native_theme::icons::IconSet::Material,
            None,
            None,
            None,
        );
        assert!(result.is_none());
    }

    #[test]
    fn custom_icon_to_image_source_with_color() {
        let color = Hsla {
            h: 0.0,
            s: 1.0,
            l: 0.5,
            a: 1.0,
        };
        let result = custom_icon_to_image_source(
            &TestCustomIcon,
            native_theme::icons::IconSet::Material,
            None,
            Some(color),
            None,
        );
        assert!(result.is_some());
    }

    #[test]
    fn custom_icon_to_image_source_accepts_dyn_provider() {
        let boxed: Box<dyn native_theme::icons::IconProvider> = Box::new(TestCustomIcon);
        let result = custom_icon_to_image_source(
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
    #[cfg(all(
        target_os = "linux",
        feature = "system-icons",
        feature = "svg-rasterize"
    ))]
    const FULL_COLOUR_FOLDER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><style>.ColorScheme-Accent { color: #3daee9 }</style><path style="fill:currentColor" class="ColorScheme-Accent" d="M2 3h12l2 2h14v24H1V10h1z"/><path style="fill:#ffffff;fill-opacity:0.2" d="M14 3l1 3h15V5H16z"/></svg>"##;

    /// A full-colour freedesktop icon loaded for a colour comes back as the
    /// theme has it: the colour is for a symbolic icon, and a second pass
    /// through the monochrome colouriser repainted the folder's body in it.
    /// The theme is a fixture in a child process ([`crate::icon_fixture`]).
    #[cfg(all(
        target_os = "linux",
        feature = "system-icons",
        feature = "svg-rasterize"
    ))]
    #[test]
    fn custom_icon_to_image_source_leaves_a_full_colour_freedesktop_icon_as_it_is()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::tests::custom_icon_to_image_source_leaves_a_full_colour_freedesktop_icon_as_it_is";
        if crate::icon_fixture::in_child() {
            let red = gpui::hsla(0.0, 1.0, 0.5, 1.0);
            let loaded = custom_icon_to_image_source(
                &FolderProvider,
                native_theme::icons::IconSet::Freedesktop,
                None,
                Some(red),
                Some(32),
            )
            .ok_or("the fixture theme has no folder")?;
            let own = to_image_source(
                &IconData::Svg(std::borrow::Cow::Borrowed(FULL_COLOUR_FOLDER.as_bytes())),
                None,
                Some(32),
            )
            .ok_or("the folder does not rasterize")?;
            assert!(
                rendered(loaded).as_bytes(0) == rendered(own).as_bytes(0),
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
        })?;
        Ok(())
    }

    /// A freedesktop icon whose `currentColor` nothing in it resolves is
    /// drawn in the colour asked for, not in the black a rasteriser gives an
    /// unset `currentColor` (M5-04's rule). The theme is a fixture in a child
    /// process ([`crate::icon_fixture`]).
    #[cfg(all(
        target_os = "linux",
        feature = "system-icons",
        feature = "svg-rasterize"
    ))]
    #[test]
    fn custom_icon_to_image_source_draws_a_bare_current_color_in_the_colour()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str =
            "icons::tests::custom_icon_to_image_source_draws_a_bare_current_color_in_the_colour";
        const BARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12v12H2z"/></svg>"#;
        if crate::icon_fixture::in_child() {
            let red = gpui::hsla(0.0, 1.0, 0.5, 1.0);
            let loaded = custom_icon_to_image_source(
                &FolderProvider,
                native_theme::icons::IconSet::Freedesktop,
                None,
                Some(red),
                Some(16),
            )
            .ok_or("the fixture theme has no folder")?;
            let in_red = BARE.replace("currentColor", "#ff0000");
            let expected = to_image_source(
                &IconData::Svg(std::borrow::Cow::Owned(in_red.into_bytes())),
                None,
                Some(16),
            )
            .ok_or("the folder does not rasterize")?;
            assert!(
                rendered(loaded).as_bytes(0) == rendered(expected).as_bytes(0),
                "the bare currentColor was not drawn in the colour"
            );
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("bare-current-color"), |icons| {
            crate::icon_fixture::write_scalable_theme(
                icons,
                "bare-current-color",
                &[("folder", BARE)],
            )
        })?;
        Ok(())
    }

    /// A monochrome theme icon in Breeze's form: its one ink the
    /// `ColorScheme-Text` class of its `current-color-scheme` sheet, the
    /// light Breeze icon's #232629.
    #[cfg(all(
        target_os = "linux",
        feature = "system-icons",
        feature = "svg-rasterize"
    ))]
    const MONOCHROME_EDIT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><style type="text/css" id="current-color-scheme">.ColorScheme-Text { color:#232629; }</style><path class="ColorScheme-Text" style="fill:currentColor" d="M2 2h12v12H2z"/></svg>"##;

    /// kde-more.md K970: under kde-breeze a monochrome theme icon in the
    /// title bar is drawn in `window.caption_icon(WindowIcon).color`, the
    /// Header set's text, #fcfcfc in the dark scheme, the file's #232629
    /// gone; under a scheme with no Header group and no `[WM]` group too, in
    /// the colour then stated (K1144); from an icon theme that does not
    /// follow the colour scheme it keeps its own ink; under adwaita, which places no icon, there is
    /// none. The themes are fixtures in a child process
    /// ([`crate::icon_fixture`]).
    #[cfg(all(
        target_os = "linux",
        feature = "system-icons",
        feature = "svg-rasterize"
    ))]
    #[test]
    fn a_monochrome_theme_icon_takes_the_caption_icons_colour()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::tests::a_monochrome_theme_icon_takes_the_caption_icons_colour";
        if crate::icon_fixture::in_child() {
            use native_theme::{CaptionButtonKind, Preset, Theme, ThemeContext, WidgetState};
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
            let ink = r
                .window
                .caption_icon(CaptionButtonKind::WindowIcon, WidgetState::NONE)
                .color;
            let [red, green, blue, _] = ink.to_srgb8();
            assert_eq!([red, green, blue], [0xfc, 0xfc, 0xfc], "K970: dark");
            let size = window_icon_place(&r)
                .ok()
                .flatten()
                .map(|place| place.size)
                .ok_or("kde-breeze places no icon")?;
            let drawn = |theme: &str| {
                WindowIcon::named(&r, IconSet::Freedesktop, "document-edit", Some(theme))
                    .map(|icon| icon.source)
            };
            let as_drawn = |svg: String| {
                to_image_source(
                    &IconData::Svg(Cow::Owned(svg.into_bytes())),
                    None,
                    raster_size(size),
                )
            };
            let inked =
                MONOCHROME_EDIT.replace("#232629", &format!("#{red:02x}{green:02x}{blue:02x}"));
            let followed = drawn("follows").ok_or("no icon from the theme that follows")?;
            let expected = as_drawn(inked).ok_or("the inked icon does not rasterize")?;
            assert!(
                rendered(followed).as_bytes(0) == rendered(expected).as_bytes(0),
                "the icon is not drawn in the caption icon's colour"
            );
            let own = drawn("own").ok_or("no icon from the theme that keeps its ink")?;
            let as_is =
                as_drawn(MONOCHROME_EDIT.to_string()).ok_or("the icon does not rasterize")?;
            assert!(
                rendered(own).as_bytes(0) == rendered(as_is).as_bytes(0),
                "an icon theme that does not follow the scheme keeps the icon's ink"
            );
            let mut headless = native_theme::OsColors::default();
            headless.kde_no_header_group = true;
            let mut system = native_theme::SystemOverrides::default();
            system.color_schemes = vec![(
                (native_theme::Scheme::Dark, native_theme::Contrast::Normal),
                headless,
            )];
            let headless = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(system)
                .resolve(&ThemeContext::dark());
            let headless_icon = headless
                .window
                .caption_icon(CaptionButtonKind::WindowIcon, WidgetState::NONE);
            assert!(
                headless_icon
                    .stated
                    .contains(native_theme::IconStated::COLOR),
                "K1144: with no Header group and no [WM] one, a colour is stated"
            );
            let [red, green, blue, _] = headless_icon.color.to_srgb8();
            assert_ne!(
                [red, green, blue],
                [0x23, 0x26, 0x29],
                "precondition: the stated ink is not the file's"
            );
            let headless_drawn = WindowIcon::named(
                &headless,
                IconSet::Freedesktop,
                "document-edit",
                Some("follows"),
            )
            .map(|icon| icon.source)
            .ok_or("no icon under a scheme with no Header group")?;
            let headless_inked =
                MONOCHROME_EDIT.replace("#232629", &format!("#{red:02x}{green:02x}{blue:02x}"));
            let expected = as_drawn(headless_inked).ok_or("the inked icon does not rasterize")?;
            assert!(
                rendered(headless_drawn).as_bytes(0) == rendered(expected).as_bytes(0),
                "K1144: with no Header group the icon is drawn in the stated ink"
            );
            let adwaita = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::dark());
            assert!(
                WindowIcon::named(
                    &adwaita,
                    IconSet::Freedesktop,
                    "document-edit",
                    Some("follows")
                )
                .is_none(),
                "adwaita places no icon"
            );
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("follows"), |icons| {
            crate::icon_fixture::write_scalable_theme(
                icons,
                "follows",
                &[("document-edit", MONOCHROME_EDIT)],
            )?;
            crate::icon_fixture::follow_color_scheme(icons, "follows")?;
            crate::icon_fixture::write_scalable_theme(
                icons,
                "own",
                &[("document-edit", MONOCHROME_EDIT)],
            )
        })?;
        Ok(())
    }

    /// A freedesktop theme's sprite-sheet indicator keeps the colour its own
    /// stylesheet gives `currentColor` (Breeze's `process-working`, under
    /// `.ColorScheme-Text { color:#232629 }`), and one whose `currentColor`
    /// nothing in it resolves takes the colour asked for (M5-04's rule). The
    /// themes are fixtures in a child process ([`crate::icon_fixture`]).
    #[cfg(all(
        target_os = "linux",
        feature = "system-icons",
        feature = "svg-rasterize"
    ))]
    #[test]
    fn a_freedesktop_indicator_is_coloured_where_it_sets_no_colour()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str =
            "icons::tests::a_freedesktop_indicator_is_coloured_where_it_sets_no_colour";
        const STYLED: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 44"><style id="current-color-scheme">.ColorScheme-Text { color:#232629; }</style><g fill="currentColor"><path class="ColorScheme-Text" d="M2 2h18v18H2z"/><path class="ColorScheme-Text" d="M6 28h10v10H6z"/></g></svg>"#;
        const BARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 44"><g fill="currentColor"><path d="M2 2h18v18H2z"/><path d="M6 28h10v10H6z"/></g></svg>"#;
        if crate::icon_fixture::in_child() {
            let red = gpui::hsla(0.0, 1.0, 0.5, 1.0);
            let frames = |theme: &str, color: Option<Hsla>| {
                let anim = native_theme::icons::FreedesktopLoader::load_indicator(Some(theme))
                    .ok_or_else(|| format!("{theme} has no indicator"))?;
                let AnimatedIcon::Frames(data) = &anim else {
                    return Err(format!("{theme}'s indicator is not a sprite sheet"));
                };
                let raw: Vec<Vec<u8>> = data
                    .frames()
                    .iter()
                    .map(|frame| match frame {
                        IconData::Svg(svg) => svg.to_vec(),
                        _ => Vec::new(),
                    })
                    .collect();
                let drawn = animated_frames_to_image_sources_for(
                    IconSet::Freedesktop,
                    &anim,
                    color,
                    Some(22),
                )
                .ok_or_else(|| format!("{theme}'s frames do not rasterize"))?;
                Ok::<_, String>((raw, drawn.sources))
            };
            let pixels = |svg: Vec<u8>| {
                to_image_source(&IconData::Svg(std::borrow::Cow::Owned(svg)), None, Some(22))
                    .map(|source| rendered(source).as_bytes(0).map(<[u8]>::to_vec))
            };

            let (raw, drawn) = frames("styled", Some(red))?;
            assert_eq!(drawn.len(), 2, "the styled sheet has two frames");
            let first = drawn.first().cloned().ok_or("no first frame")?;
            for (svg, source) in raw.into_iter().zip(drawn) {
                assert!(
                    rendered(source).as_bytes(0).map(<[u8]>::to_vec) == pixels(svg).flatten(),
                    "the styled frame was not drawn in its own colour"
                );
            }
            // The rect's centre, BGRA (`rgba_to_render_source`): #232629.
            let centre = (11 * 22 + 11) * 4;
            assert_eq!(
                rendered(first)
                    .as_bytes(0)
                    .and_then(|b| b.get(centre..centre + 4)),
                Some(&[0x29, 0x26, 0x23, 0xff][..])
            );

            let (raw, drawn) = frames("bare", Some(red))?;
            assert_eq!(drawn.len(), 2, "the bare sheet has two frames");
            for (svg, source) in raw.into_iter().zip(drawn) {
                let in_red = String::from_utf8_lossy(&svg).replace("currentColor", "#ff0000");
                assert!(
                    rendered(source).as_bytes(0).map(<[u8]>::to_vec)
                        == pixels(in_red.into_bytes()).flatten(),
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

    /// A raster freedesktop icon comes back at the size asked for: the size
    /// reaches the theme lookup, which picks the theme's directory of that
    /// size. It was looked up at the loader's default 24, which took the
    /// 16-pixel folder whatever the size. The theme is a fixture in a child
    /// process ([`crate::icon_fixture`]) with a PNG folder at 16 and at 48.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn custom_icon_to_image_source_loads_a_raster_freedesktop_icon_at_the_size_asked_for()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::tests::custom_icon_to_image_source_loads_a_raster_freedesktop_icon_at_the_size_asked_for";
        if crate::icon_fixture::in_child() {
            // 0 is clamped to 1 and 99999 to 512, whose nearest
            // directories are the 16 and the 48.
            for (size, side) in [(16, 16), (48, 48), (0, 16), (99_999, 48)] {
                let image = custom_icon_to_image_source(
                    &FolderProvider,
                    native_theme::icons::IconSet::Freedesktop,
                    None,
                    None,
                    Some(size),
                )
                .ok_or("the fixture theme has no folder")?;
                let side = gpui::DevicePixels(side);
                assert_eq!(
                    rendered(image).size(0),
                    gpui::size(side, side),
                    "asked for {size}"
                );
            }
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("raster-only"), |icons| {
            let theme = icons.join("raster-only");
            std::fs::create_dir_all(&theme)?;
            std::fs::write(
                theme.join("index.theme"),
                "[Icon Theme]\nName=raster-only\nDirectories=16/places,48/places\n\n\
                 [16/places]\nSize=16\nType=Fixed\n\n\
                 [48/places]\nSize=48\nType=Fixed\n",
            )?;
            for size in [16, 48] {
                let dir = theme.join(format!("{size}/places"));
                std::fs::create_dir_all(&dir)?;
                let mut png = std::io::Cursor::new(Vec::new());
                image::RgbaImage::from_pixel(size, size, image::Rgba([61, 174, 233, 255]))
                    .write_to(&mut png, image::ImageFormat::Png)
                    .map_err(std::io::Error::other)?;
                std::fs::write(dir.join("folder.png"), png.into_inner())?;
            }
            Ok(())
        })?;
        Ok(())
    }

    /// A custom icon's size is clamped to `1..=MAX_ICON_SIZE` by native-theme's
    /// loader: a freedesktop lookup at 99 999 is made at 512, so it takes the
    /// theme's 512 directory, not its 1024 one. The theme is a fixture in a
    /// child process ([`crate::icon_fixture`]) with a PNG folder of each size.
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn custom_icon_to_image_source_looks_a_huge_size_up_at_the_bound()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str =
            "icons::tests::custom_icon_to_image_source_looks_a_huge_size_up_at_the_bound";
        if crate::icon_fixture::in_child() {
            let image = custom_icon_to_image_source(
                &FolderProvider,
                native_theme::icons::IconSet::Freedesktop,
                None,
                None,
                Some(99_999),
            )
            .ok_or("the fixture theme has no folder")?;
            let side = gpui::DevicePixels(512);
            assert_eq!(rendered(image).size(0), gpui::size(side, side));
            return Ok(());
        }
        let png = |size: u32| -> std::io::Result<Vec<u8>> {
            let mut png = std::io::Cursor::new(Vec::new());
            image::RgbaImage::from_pixel(size, size, image::Rgba([61, 174, 233, 255]))
                .write_to(&mut png, image::ImageFormat::Png)
                .map_err(std::io::Error::other)?;
            Ok(png.into_inner())
        };
        let (at_512, at_1024) = (png(512)?, png(1024)?);
        crate::icon_fixture::run(NAME, Child::kde("sized"), |icons| {
            crate::icon_fixture::write_fixed_theme(
                icons,
                "sized",
                &[(512, "folder.png", &at_512), (1024, "folder.png", &at_1024)],
            )
        })?;
        Ok(())
    }

    /// A freedesktop icon is looked up in the icon theme given, not the
    /// system's: the child's `kdeglobals` names `Other`, which has a folder
    /// of its own, and the provider's `folder` loaded with
    /// `icon_theme = Some("Fixture")` is `Fixture`'s raster. The themes are
    /// fixtures in a child process ([`crate::icon_fixture`]).
    #[cfg(all(
        target_os = "linux",
        feature = "system-icons",
        feature = "svg-rasterize"
    ))]
    #[test]
    fn custom_icon_to_image_source_looks_a_freedesktop_icon_up_in_the_icon_theme_given()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::tests::custom_icon_to_image_source_looks_a_freedesktop_icon_up_in_the_icon_theme_given";
        const FIXTURE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#ff0000" d="M1 1h14v14H1z"/></svg>"##;
        const OTHER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#0000ff" d="M2 2h12v12H2z"/></svg>"##;
        if crate::icon_fixture::in_child() {
            let raster = |svg: &'static str| {
                to_image_source(
                    &IconData::Svg(std::borrow::Cow::Borrowed(svg.as_bytes())),
                    None,
                    Some(16),
                )
                .map(rendered)
                .ok_or("the SVG does not rasterize")
            };
            let loaded = custom_icon_to_image_source(
                &FolderProvider,
                native_theme::icons::IconSet::Freedesktop,
                Some("Fixture"),
                None,
                Some(16),
            )
            .map(rendered)
            .ok_or("the fixture theme has no folder")?;
            let (fixture, other) = (raster(FIXTURE)?, raster(OTHER)?);
            assert!(
                fixture.as_bytes(0) != other.as_bytes(0),
                "the two folders draw alike"
            );
            assert!(
                loaded.as_bytes(0) == fixture.as_bytes(0),
                "the folder is not Fixture's"
            );
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("Other"), |icons| {
            crate::icon_fixture::write_fixed_theme(
                icons,
                "Fixture",
                &[(16, "folder.svg", FIXTURE.as_bytes())],
            )?;
            crate::icon_fixture::write_fixed_theme(
                icons,
                "Other",
                &[(16, "folder.svg", OTHER.as_bytes())],
            )
        })?;
        Ok(())
    }

    // --- bundled_icon_to_image_source tests ---

    #[cfg(feature = "lucide-icons")]
    #[test]
    fn bundled_icon_lucide_returns_some() {
        let result = bundled_icon_to_image_source(
            IconName::Search,
            native_theme::icons::IconSet::Lucide,
            None,
            None,
        );
        assert!(result.is_some(), "Lucide search icon should convert");
    }

    #[cfg(feature = "material-icons")]
    #[test]
    fn bundled_icon_material_returns_some() {
        let result = bundled_icon_to_image_source(
            IconName::Search,
            native_theme::icons::IconSet::Material,
            None,
            None,
        );
        assert!(result.is_some(), "Material search icon should convert");
    }

    #[test]
    fn bundled_icon_freedesktop_returns_none() {
        let result = bundled_icon_to_image_source(
            IconName::Search,
            native_theme::icons::IconSet::Freedesktop,
            None,
            None,
        );
        assert!(
            result.is_none(),
            "Freedesktop is not bundled -- should return None"
        );
    }

    #[cfg(feature = "lucide-icons")]
    #[test]
    fn bundled_icon_with_color() {
        let color = Hsla {
            h: 0.0,
            s: 1.0,
            l: 0.5,
            a: 1.0,
        };
        let result = bundled_icon_to_image_source(
            IconName::Check,
            native_theme::icons::IconSet::Lucide,
            Some(color),
            None,
        );
        assert!(result.is_some(), "colorized bundled icon should convert");
    }

    // --- animated icon tests ---

    /// Every frame arrives decoded. An undecoded one would be blank on the
    /// first pass through the animation, which is what made an animated icon
    /// flicker for its first few seconds.
    #[cfg(feature = "svg-rasterize")]
    #[test]
    fn animated_frames_returns_decoded_sources() {
        let anim = AnimatedIcon::frames(
            vec![
                IconData::Svg(std::borrow::Cow::Borrowed(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><circle cx='12' cy='12' r='10' fill='red'/></svg>")),
                IconData::Svg(std::borrow::Cow::Borrowed(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><circle cx='12' cy='12' r='8' fill='blue'/></svg>")),
                IconData::Svg(std::borrow::Cow::Borrowed(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><circle cx='12' cy='12' r='6' fill='green'/></svg>")),
            ],
            std::num::NonZeroU32::new(80).expect("test constant"),
        )
        .expect("non-empty frames");
        let result = animated_frames_to_image_sources(&anim, None, None);
        let ais = result.expect("Frames variant should return Some");
        assert_eq!(ais.sources.len(), 3);
        assert_eq!(ais.frame_duration_ms.get(), 80);
        for source in ais.sources {
            assert_eq!(rendered(source).frame_count(), 1);
        }
    }

    /// A Material or Lucide frame is coloured as `colorize_monochrome_svg`
    /// colours it, byte for byte once drawn: its `currentColor`, its explicit
    /// black and its implicit black fill. A freedesktop frame of the same
    /// bytes is not: only its `currentColor` takes the colour.
    #[cfg(feature = "svg-rasterize")]
    #[test]
    fn a_monochrome_set_s_frames_are_coloured_by_the_monochrome_colouriser() {
        let frames: [&[u8]; 3] = [
            b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><path fill='currentColor' d='M2 2h20v20H2z'/></svg>",
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="black" d="M2 2h20v20H2z"/></svg>"#,
            b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><path d='M2 2h20v20H2z'/></svg>",
        ];
        let anim = AnimatedIcon::frames(
            frames
                .iter()
                .map(|f| IconData::Svg(std::borrow::Cow::Borrowed(*f)))
                .collect(),
            std::num::NonZeroU32::new(80).expect("test constant"),
        )
        .expect("non-empty frames");
        let colour = gpui::hsla(0.6, 0.7, 0.4, 1.0);
        let pixels = |source: ImageSource| rendered(source).as_bytes(0).map(<[u8]>::to_vec);
        let expected: Vec<_> = frames
            .iter()
            .map(|f| {
                let coloured = colorize_monochrome_svg(f, to_rgba(colour));
                svg_bytes_to_image_source(&coloured, None, Some(24)).and_then(pixels)
            })
            .collect();
        for set in [IconSet::Material, IconSet::Lucide] {
            let drawn = animated_frames_to_image_sources_for(set, &anim, Some(colour), Some(24))
                .expect("the frames convert");
            let drawn: Vec<_> = drawn.sources.into_iter().map(pixels).collect();
            assert!(
                drawn == expected,
                "{set:?}'s frames are not the colouriser's"
            );
        }
        let freedesktop = animated_frames_to_image_sources_for(
            IconSet::Freedesktop,
            &anim,
            Some(colour),
            Some(24),
        )
        .expect("the frames convert");
        let freedesktop: Vec<_> = freedesktop.sources.into_iter().map(pixels).collect();
        assert!(
            freedesktop.first() == expected.first(),
            "a bare currentColor takes the colour"
        );
        assert!(
            freedesktop.get(1) != expected.get(1),
            "an explicit black stays black"
        );
        assert!(
            freedesktop.get(2) != expected.get(2),
            "an implicit black stays black"
        );
    }

    #[test]
    fn animated_frames_transform_returns_none() {
        let anim = AnimatedIcon::transform(
            IconData::Svg(std::borrow::Cow::Borrowed(
                b"<svg xmlns='http://www.w3.org/2000/svg'><circle cx='12' cy='12' r='10'/></svg>",
            )),
            native_theme::icons::TransformAnimation::Spin {
                duration_ms: std::num::NonZeroU32::new(1000).expect("test constant"),
            },
        );
        let result = animated_frames_to_image_sources(&anim, None, None);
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
    fn spin_animation_constructs_without_context() {
        let svg_element = gpui::svg();
        // with_spin_animation wraps an Svg element with continuous rotation.
        // This is pure construction -- no gpui render context needed.
        let _animated = with_spin_animation(
            svg_element,
            "test-spin",
            std::num::NonZeroU32::new(1000).expect("test constant"),
        );
    }

    /// A colour of the 0.8.0 model as an icon colour, its channels rounded to
    /// eight bits.
    #[cfg(any(
        feature = "svg-rasterize",
        all(target_os = "linux", feature = "system-icons")
    ))]
    fn icon_colour(c: native_theme::Color) -> native_theme::Color {
        let [r, g, b, a] = c.to_srgb8();
        native_theme::Color::from_srgb8(r, g, b, a)
    }

    /// The text colour, `colors.window.foreground`, of every bundled preset
    /// and of kde-breeze under every bundled palette, each resolved light and
    /// dark.
    #[cfg(feature = "svg-rasterize")]
    fn text_colours() -> crate::Mapped<Vec<(String, native_theme::Color)>> {
        use native_theme::{Palette, Preset, Theme, ThemeContext};
        let ctx = |dark: bool| {
            if dark {
                ThemeContext::dark()
            } else {
                ThemeContext::light()
            }
        };
        let mut themes = Vec::new();
        let mut unknown = Vec::new();
        for dark in [false, true] {
            for &preset in Preset::ALL {
                themes.push((
                    format!("{preset:?} dark={dark}"),
                    Theme::preset(preset).resolve(&ctx(dark)),
                ));
            }
            for &name in Palette::BUNDLED_NAMES {
                let Some(palette) = Palette::from_name(name) else {
                    unknown.push(name);
                    continue;
                };
                themes.push((
                    format!("kde-breeze under {name} dark={dark}"),
                    Theme::preset(Preset::KdeBreeze)
                        .with_palette(palette)
                        .resolve(&ctx(dark)),
                ));
            }
        }
        assert!(
            unknown.is_empty(),
            "bundled palettes not found: {unknown:?}"
        );
        themes
            .into_iter()
            .map(|(name, r)| {
                let text = crate::stated(r.colors.window.foreground, "colors.window.foreground")?;
                Ok((name, icon_colour(text)))
            })
            .collect()
    }

    /// A colour as an SVG paint, `#rrggbb`.
    #[cfg(any(
        feature = "svg-rasterize",
        all(target_os = "linux", feature = "system-icons")
    ))]
    pub(super) fn paint(color: native_theme::Color) -> String {
        let [r, g, b, _] = color.to_srgb8();
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    /// [`one_colour_deviation`] of `svg` rasterised at
    /// [`ONE_COLOUR_TEST_SIZE`]; `None` where it does not rasterise to pixels
    /// or paints none.
    #[cfg(feature = "svg-rasterize")]
    fn deviation_of(svg: &[u8]) -> Option<u32> {
        match native_theme::rasterize::rasterize_svg(svg, ONE_COLOUR_TEST_SIZE) {
            Ok(IconData::Rgba(rgba)) => one_colour_deviation(&rgba),
            _ => None,
        }
    }

    /// An SVG of two equal rectangles side by side, in `left` and `right`.
    #[cfg(any(
        all(
            feature = "svg-rasterize",
            feature = "lucide-icons",
            feature = "material-icons"
        ),
        all(target_os = "linux", feature = "system-icons")
    ))]
    pub(super) fn two_colours(left: native_theme::Color, right: native_theme::Color) -> String {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect x="0" y="0" width="8" height="16" fill="{}"/><rect x="8" y="0" width="8" height="16" fill="{}"/></svg>"#,
            paint(left),
            paint(right)
        )
    }

    /// kde-breeze's resolved light text and accent colours,
    /// `colors.window.foreground` and `colors.accent.fill`.
    #[cfg(any(
        feature = "svg-rasterize",
        all(target_os = "linux", feature = "system-icons")
    ))]
    pub(super) fn breeze_light_text_and_accent()
    -> crate::Mapped<(native_theme::Color, native_theme::Color)> {
        use native_theme::{Preset, Theme, ThemeContext};
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let text = crate::stated(r.colors.window.foreground, "colors.window.foreground")?;
        Ok((icon_colour(text), icon_colour(r.colors.accent.fill)))
    }

    /// `ONE_COLOUR_TOLERANCE` lies above the largest deviation of the bundled
    /// Lucide and Material icons, as loaded and in every preset's text colour,
    /// and below a fixture of two colours; every bundled icon is judged one
    /// colour (W6).
    #[cfg(all(
        feature = "svg-rasterize",
        feature = "lucide-icons",
        feature = "material-icons"
    ))]
    #[test]
    fn the_one_colour_tolerance_separates_the_bundled_sets_from_two_colours() -> crate::Mapped<()> {
        use native_theme::icons::{LucideLoader, MaterialLoader, colorize_monochrome_svg};
        let colours: Vec<native_theme::Color> =
            text_colours()?.into_iter().map(|(_, text)| text).collect();
        let mut largest = 0;
        let mut not_one_colour = Vec::new();
        for icon in ALL_ICON_NAMES {
            let bundled = [
                (
                    "Lucide",
                    lucide_name_for_gpui_icon(icon.clone())
                        .and_then(|name| LucideLoader::new(name).load()),
                ),
                (
                    "Material",
                    material_name_for_gpui_icon(icon.clone())
                        .and_then(|name| MaterialLoader::new(name).load()),
                ),
            ];
            for (set, data) in bundled {
                let Some(data) = data else {
                    continue;
                };
                let IconData::Svg(svg) = &data else {
                    not_one_colour.push(format!("{set} {}: not an SVG", variant_name(icon)));
                    continue;
                };
                let mut forms = vec![("as loaded".to_string(), svg.to_vec())];
                for colour in &colours {
                    forms.push((paint(*colour), colorize_monochrome_svg(svg, *colour)));
                }
                for (form, svg) in forms {
                    if let Some(deviation) = deviation_of(&svg) {
                        largest = largest.max(deviation);
                    }
                    let judged = mask_drawable(&IconData::Svg(Cow::Owned(svg)));
                    if judged != Some(true) {
                        not_one_colour
                            .push(format!("{set} {} {form}: {judged:?}", variant_name(icon)));
                    }
                }
            }
        }
        let (text, accent) = breeze_light_text_and_accent()?;
        let two = deviation_of(two_colours(text, accent).as_bytes())
            .expect("the two-colour fixture paints");
        eprintln!(
            "M = {largest} (the bundled sets' largest deviation), F = {two} (the two-colour fixture's)"
        );
        assert!(
            largest <= ONE_COLOUR_TOLERANCE,
            "the bundled sets' largest deviation is {largest}, above ONE_COLOUR_TOLERANCE ({ONE_COLOUR_TOLERANCE}): \
             a resvg or tiny-skia upgrade changes the rasteriser's rounding: re-derive \
             ONE_COLOUR_TOLERANCE as its doc says, from a new run of the widget icons' measurement (docs/evidence/README.md, widget-icons, names the commit that holds its tool)"
        );
        assert!(
            ONE_COLOUR_TOLERANCE < two,
            "ONE_COLOUR_TOLERANCE ({ONE_COLOUR_TOLERANCE}) does not separate the bundled sets from \
             the two-colour fixture, whose deviation is {two}"
        );
        assert!(
            not_one_colour.is_empty(),
            "{} bundled icons are not judged one colour:\n  {}",
            not_one_colour.len(),
            not_one_colour.join("\n  ")
        );
        Ok(())
    }

    #[cfg(feature = "svg-rasterize")]
    #[test]
    fn a_half_transparent_part_keeps_an_icon_one_colour() -> crate::Mapped<()> {
        let (text, _) = breeze_light_text_and_accent()?;
        let colour = paint(text);
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect x="1" y="1" width="6" height="14" fill="{colour}" fill-opacity="0.5"/><rect x="9" y="1" width="6" height="14" fill="{colour}"/></svg>"#
        );
        assert_eq!(
            mask_drawable(&IconData::Svg(Cow::Owned(svg.into_bytes()))),
            Some(true)
        );
        Ok(())
    }

    /// Where no pixel is opaque, the reference pixel comes back through the
    /// rasteriser's division too, which the allowance covers.
    #[cfg(feature = "svg-rasterize")]
    #[test]
    fn an_icon_with_no_opaque_part_is_one_colour() -> crate::Mapped<()> {
        let mut wrong = Vec::new();
        for (preset, text) in text_colours()? {
            let colour = paint(text);
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><circle cx="5" cy="5" r="3.5" fill="{colour}" opacity="0.5"/><line x1="8" y1="15" x2="15" y2="8" stroke="{colour}" stroke-width="1.5" opacity="0.5"/></svg>"#
            );
            let deviation = deviation_of(svg.as_bytes());
            eprintln!("{preset} ({colour}): deviation {deviation:?}");
            let judged = mask_drawable(&IconData::Svg(Cow::Owned(svg.into_bytes())));
            if judged != Some(true) {
                wrong.push(format!(
                    "{preset} ({colour}): {judged:?}, deviation {deviation:?}"
                ));
            }
        }
        assert!(
            wrong.is_empty(),
            "an icon with no opaque part is not judged one colour (ONE_COLOUR_TOLERANCE {ONE_COLOUR_TOLERANCE}):\n  {}",
            wrong.join("\n  ")
        );
        Ok(())
    }

    #[cfg(feature = "svg-rasterize")]
    #[test]
    fn an_svg_that_paints_nothing_is_not_drawable() {
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"></svg>"#;
        assert_eq!(
            mask_drawable(&IconData::Svg(Cow::Borrowed(svg))),
            Some(false)
        );
    }

    #[cfg(feature = "svg-rasterize")]
    #[test]
    fn an_svg_that_embeds_an_image_is_not_drawable() {
        const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgYGD4DwABBAEAX+XDSwAAAABJRU5ErkJggg==";
        let image = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect width="8" height="8"/><image href="{PNG}" width="16" height="16"/></svg>"#
        );
        let prefixed = format!(
            r#"<svg:svg xmlns:svg="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><svg:rect width="8" height="8"/><svg:image href="{PNG}" width="16" height="16"/></svg:svg>"#
        );
        let filtered = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><filter id="f"><feImage href="{PNG}"/></filter><rect width="16" height="16" filter="url(#f)"/></svg>"#
        );
        for svg in [image, prefixed, filtered] {
            assert!(embeds_image(svg.as_bytes()), "{svg}");
            assert_eq!(
                mask_drawable(&IconData::Svg(Cow::Owned(svg.clone().into_bytes()))),
                Some(false),
                "{svg}"
            );
        }
        let imagery = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><g id="imagery"><rect width="16" height="16"/></g></svg>"#;
        assert!(!embeds_image(imagery));
    }

    #[test]
    fn pixels_are_not_drawable() {
        let pixels = IconData::rgba(1, 1, vec![0, 0, 0, 255]).expect("one pixel");
        assert_eq!(mask_drawable(&pixels), Some(false));
    }

    #[cfg(feature = "svg-rasterize")]
    #[test]
    fn an_unparseable_svg_is_not_drawable() {
        assert_eq!(
            mask_drawable(&IconData::Svg(Cow::Borrowed(b"not svg"))),
            Some(false)
        );
    }

    #[cfg(all(feature = "svg-rasterize", feature = "lucide-icons"))]
    #[test]
    fn the_lookups_judgement_is_mask_drawables() {
        for icon in ALL_ICON_NAMES {
            if lucide_name_for_gpui_icon(icon.clone()).is_none() {
                continue;
            }
            let found = load_gpui_icon(
                icon.clone(),
                IconSet::Lucide,
                None,
                None,
                None,
                IconUse::Any,
            )
            .expect("a Lucide name loads");
            assert_eq!(
                found.mask,
                mask_drawable(&found.data),
                "{}",
                variant_name(icon)
            );
        }
    }

    #[cfg(not(feature = "svg-rasterize"))]
    #[test]
    fn without_the_rasteriser_no_svg_is_judged() {
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect width="16" height="16"/></svg>"#;
        assert_eq!(mask_drawable(&IconData::Svg(Cow::Borrowed(svg))), None);
        #[cfg(feature = "lucide-icons")]
        assert_eq!(
            load_gpui_icon(
                IconName::Check,
                IconSet::Lucide,
                None,
                None,
                None,
                IconUse::Mask
            ),
            None
        );
    }

    #[cfg(all(feature = "lucide-icons", feature = "material-icons"))]
    #[test]
    fn the_lookup_takes_the_tables_name_in_lucide_and_material() {
        use native_theme::icons::{LucideLoader, MaterialLoader};
        for icon in ALL_ICON_NAMES {
            assert_eq!(
                load_gpui_icon(
                    icon.clone(),
                    IconSet::Lucide,
                    None,
                    None,
                    None,
                    IconUse::Any
                )
                .map(|found| found.data),
                lucide_name_for_gpui_icon(icon.clone())
                    .and_then(|name| LucideLoader::new(name).load()),
                "Lucide {}",
                variant_name(icon)
            );
            assert_eq!(
                load_gpui_icon(
                    icon.clone(),
                    IconSet::Material,
                    None,
                    None,
                    None,
                    IconUse::Any
                )
                .map(|found| found.data),
                material_name_for_gpui_icon(icon.clone())
                    .and_then(|name| MaterialLoader::new(name).load()),
                "Material {}",
                variant_name(icon)
            );
        }
        assert_eq!(
            load_gpui_icon(
                IconName::StarFill,
                IconSet::Lucide,
                None,
                None,
                None,
                IconUse::Any
            ),
            None
        );
        assert_eq!(
            load_gpui_icon(
                IconName::StarOff,
                IconSet::Material,
                None,
                None,
                None,
                IconUse::Any
            ),
            None
        );
    }

    /// A system's own set has no icon on another system, and none of
    /// another set stands in.
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    #[test]
    fn sf_symbols_and_segoe_fluent_have_no_icon_on_another_system() {
        for icon in ALL_ICON_NAMES {
            for set in [IconSet::SfSymbols, IconSet::SegoeFluent] {
                for usage in [IconUse::Any, IconUse::Mask] {
                    assert_eq!(
                        load_gpui_icon(icon.clone(), set, None, None, None, usage),
                        None,
                        "{set:?} {}",
                        variant_name(icon)
                    );
                }
            }
        }
    }

    /// The window icon's place (review 29 S1, review 30 minor 4): a box or
    /// an icon size the theme leaves unstated, or the box's margin on the
    /// top or the leading side, is reported at its home, never a box or an
    /// icon of no size, nor a margin of 0.
    #[test]
    fn an_unstated_window_icon_size_is_reported() {
        use native_theme::{
            CaptionButtonKind, PartStated, Preset, Theme, ThemeContext, WidgetState,
        };
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let part = r
            .window
            .caption_button(CaptionButtonKind::WindowIcon, WidgetState::NONE);
        let icon = r
            .window
            .caption_icon(CaptionButtonKind::WindowIcon, WidgetState::NONE);
        let place = window_icon_place_of(&part, &icon, false).expect("kde-breeze states both");
        // kde-more.md K952, as corrected 2026-12-25: the 20 box, the icon at
        // 20, 4 from the top and the leading side (K972).
        assert_eq!((place.box_size, place.size), ([20.0, 20.0], 20.0));
        assert_eq!((place.margin.top, place.margin.left), (4.0, 4.0));
        let mut sizeless = icon.clone();
        sizeless.stated = native_theme::IconStated::default();
        let home = |placed: crate::Mapped<WindowIconPlace>| placed.err().map(|u| u.home());
        assert_eq!(
            home(window_icon_place_of(&part, &sizeless, false)),
            Some("window.caption_icon(WindowIcon, NONE).size")
        );
        let mut boxless = part.clone();
        boxless.min_size = [None, None];
        assert_eq!(
            home(window_icon_place_of(&boxless, &icon, false)),
            Some("window.caption_button(WindowIcon, NONE).min_size")
        );
        let margin = "window.caption_button(WindowIcon, NONE).margin";
        for (unstated, rtl) in [
            (PartStated::MARGIN_TOP, false),
            (PartStated::MARGIN_LEFT, false),
            (PartStated::MARGIN_TOP, true),
            (PartStated::MARGIN_RIGHT, true),
        ] {
            let mut sideless = part.clone();
            sideless.stated = part
                .stated
                .union(PartStated::MARGIN_RIGHT)
                .difference(unstated);
            assert_eq!(
                home(window_icon_place_of(&sideless, &icon, rtl)),
                Some(margin),
                "{unstated:?} {rtl}"
            );
        }
    }

    /// Review 29 S2, review 30 M1 and S1: under kde-breeze's rule the bar's
    /// leading padding is none and the box is laid with no icon too, empty:
    /// left to right the left padding, right to left the right one, the
    /// left kept; where the theme places no icon (adwaita) the padding is
    /// kept and nothing is laid.
    #[test]
    fn the_window_icons_box_stands_without_an_icon() {
        use native_theme::{Direction, Preset, Theme, ThemeContext};
        let kde = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let lead = title_bar_lead(&kde);
        assert!(lead.padding.left.is_some(), "kde: none");
        assert!(lead.padding.right.is_none(), "kde: the bar's own");
        assert!(matches!(window_icon(&kde, None), Ok(Some(_))), "kde: a box");
        let rtl = Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
        let lead = title_bar_lead(&rtl);
        assert!(
            lead.padding.left.is_none(),
            "kde, right to left: the bar's own"
        );
        assert!(lead.padding.right.is_some(), "kde, right to left: none");
        assert!(
            matches!(window_icon(&rtl, None), Ok(Some(_))),
            "kde rtl: a box"
        );
        let adwaita = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        let lead = title_bar_lead(&adwaita);
        assert!(
            lead.padding.left.is_none() && lead.padding.right.is_none(),
            "adwaita"
        );
        assert!(matches!(window_icon(&adwaita, None), Ok(None)), "adwaita");
    }
}

#[cfg(test)]
#[cfg(target_os = "linux")]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod freedesktop_mapping_tests {
    use super::tests::{ALL_ICON_NAMES, freedesktop_gap, variant_name};
    use super::*;
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    use crate::icon_fixture::Child;
    use native_theme::detect::LinuxDesktop;
    #[cfg(feature = "system-icons")]
    use native_theme::icons::FreedesktopLoader;

    /// Every `IconName` has a name of its own on `de`, but for the gaps
    /// listed with their reason.
    #[allow(deprecated)]
    fn every_icon_has_a_name(de: LinuxDesktop) {
        for name in ALL_ICON_NAMES {
            let fd_name = freedesktop_name_for_gpui_icon(name.clone(), de);
            assert_eq!(
                fd_name.is_some_and(|n| !n.is_empty()),
                !freedesktop_gap(name),
                "{} is {fd_name:?} on {de:?}: a name for every icon outside FREEDESKTOP_NONE_ALLOWED, none for those in it",
                variant_name(name)
            );
        }
    }

    #[test]
    fn every_gpui_icon_has_a_freedesktop_name_on_kde() {
        every_icon_has_a_name(LinuxDesktop::Kde);
    }

    #[test]
    #[allow(deprecated)]
    fn eye_differs_by_de() {
        assert_eq!(
            freedesktop_name_for_gpui_icon(IconName::Eye, LinuxDesktop::Kde),
            Some("view-visible"),
        );
        assert_eq!(
            freedesktop_name_for_gpui_icon(IconName::Eye, LinuxDesktop::Gnome),
            Some("view-reveal"),
        );
    }

    #[test]
    #[allow(deprecated)]
    fn mic_and_square_take_standard_names_on_every_desktop() {
        for de in [LinuxDesktop::Kde, LinuxDesktop::Gnome] {
            assert_eq!(
                freedesktop_name_for_gpui_icon(IconName::Mic, de),
                Some("audio-input-microphone"),
            );
            assert_eq!(
                freedesktop_name_for_gpui_icon(IconName::Square, de),
                Some("media-playback-stop"),
            );
        }
    }

    /// The status bar's two panel toggles are a matching pair on KDE: Breeze
    /// ships `sidebar-expand-left` and `sidebar-expand-right` side by side
    /// (`actions/22/`). The GTK arm stays Adwaita's `sidebar-show-right`.
    #[test]
    #[allow(deprecated)]
    fn panel_right_is_breezes_pair_of_panel_left() {
        assert_eq!(
            freedesktop_name_for_gpui_icon(IconName::PanelLeft, LinuxDesktop::Kde),
            Some("sidebar-expand-left"),
        );
        assert_eq!(
            freedesktop_name_for_gpui_icon(IconName::PanelRight, LinuxDesktop::Kde),
            Some("sidebar-expand-right"),
        );
        assert_eq!(
            freedesktop_name_for_gpui_icon(IconName::PanelRight, LinuxDesktop::Gnome),
            Some("sidebar-show-right"),
        );
    }

    #[test]
    #[allow(deprecated)]
    fn freedesktop_standard_ignores_de() {
        // edit-copy is freedesktop standard — same for all DEs
        assert_eq!(
            freedesktop_name_for_gpui_icon(IconName::Copy, LinuxDesktop::Kde),
            freedesktop_name_for_gpui_icon(IconName::Copy, LinuxDesktop::Gnome),
        );
    }

    #[test]
    fn every_gpui_icon_has_a_freedesktop_name_on_gnome() {
        every_icon_has_a_name(LinuxDesktop::Gnome);
    }

    /// §10.4: the two star states must not share a glyph.
    #[test]
    #[allow(deprecated)]
    fn star_states_have_distinct_freedesktop_names() {
        for de in [LinuxDesktop::Kde, LinuxDesktop::Gnome] {
            assert_eq!(
                freedesktop_name_for_gpui_icon(IconName::Star, de),
                Some("non-starred")
            );
            assert_eq!(
                freedesktop_name_for_gpui_icon(IconName::StarFill, de),
                Some("starred")
            );
        }
    }

    #[test]
    #[allow(deprecated)]
    fn xfce_uses_gnome_names() {
        // XFCE is GTK-based and should use GNOME naming convention
        assert_eq!(
            freedesktop_name_for_gpui_icon(IconName::Eye, LinuxDesktop::Xfce),
            Some("view-reveal"),
        );
        assert_eq!(
            freedesktop_name_for_gpui_icon(IconName::Bell, LinuxDesktop::Xfce),
            Some("alarm"),
        );
    }

    /// The installed Breeze has every icon under the name asked for first:
    /// KDE's own, and for the dots GTK's, which Breeze has too.
    #[cfg(feature = "system-icons")]
    #[test]
    fn all_kde_names_resolve_in_breeze() {
        let theme = match native_theme::detect::system_icon_theme() {
            Ok(theme) => theme,
            Err(e) => {
                eprintln!("Skipping: no system icon theme detected ({e})");
                return;
            }
        };
        // Only meaningful on a KDE system with Breeze installed
        if !theme.to_lowercase().contains("breeze") {
            eprintln!("Skipping: system theme is '{}', not Breeze", theme);
            return;
        }

        let mut missing = Vec::new();
        for name in ALL_ICON_NAMES {
            let Some(&fd_name) = freedesktop_name_candidates(name.clone()).first() else {
                continue;
            };
            if FreedesktopLoader::new(fd_name)
                .theme(&theme)
                .size(24)
                .load()
                .is_none()
            {
                missing.push(format!("{} (not found)", fd_name));
            }
        }
        assert!(
            missing.is_empty(),
            "These gpui icons did not resolve in Breeze:\n  {}",
            missing.join("\n  "),
        );
    }

    #[cfg(feature = "system-icons")]
    #[test]
    #[allow(deprecated)]
    fn gnome_names_resolve_in_adwaita() {
        // Verify GNOME mappings resolve against installed Adwaita theme.
        // Only runs when Adwaita is installed (it usually is on any Linux).
        let mut missing = Vec::new();
        for name in ALL_ICON_NAMES {
            let Some(fd_name) = freedesktop_name_for_gpui_icon(name.clone(), LinuxDesktop::Gnome)
            else {
                continue;
            };
            if FreedesktopLoader::new(fd_name)
                .theme("Adwaita")
                .size(24)
                .load()
                .is_none()
            {
                missing.push(format!("{} (not found)", fd_name));
            }
        }
        assert!(
            missing.is_empty(),
            "These GNOME mappings did not resolve in Adwaita:\n  {}",
            missing.join("\n  "),
        );
    }

    /// Every `IconName` that has one (`FREEDESKTOP_NONE_ALLOWED` lists the
    /// others) with its Breeze and its GTK (Adwaita) freedesktop name, the
    /// same name twice where the conventions agree: the fixture
    /// themes of [`the_theme_s_own_name_wins_in_each_convention_s_theme`] are
    /// written from this copy of the table, not from the functions under
    /// test.
    #[cfg(feature = "system-icons")]
    const CONVENTIONS: &[(IconName, &str, &str)] = &[
        (IconName::Ban, "action-unavailable", "action-unavailable"),
        (IconName::Battery, "battery", "battery"),
        (IconName::BookOpen, "help-contents", "help-contents"),
        (IconName::Bot, "face-smile", "face-smile"),
        (IconName::ChevronDown, "go-down", "go-down"),
        (IconName::ChevronLeft, "go-previous", "go-previous"),
        (IconName::ChevronRight, "go-next", "go-next"),
        (IconName::ChevronUp, "go-up", "go-up"),
        (
            IconName::CircleAlert,
            "emblem-important",
            "emblem-important",
        ),
        (IconName::CircleX, "dialog-error", "dialog-error"),
        (IconName::Copy, "edit-copy", "edit-copy"),
        (IconName::Dash, "value-decrease", "list-remove"),
        (IconName::Delete, "edit-delete", "edit-delete"),
        (IconName::File, "text-x-generic", "text-x-generic"),
        (IconName::FileText, "text-x-generic", "text-x-generic"),
        (IconName::Folder, "folder", "folder"),
        (IconName::FolderClosed, "folder", "folder"),
        (IconName::FolderOpen, "folder-open", "folder-open"),
        (IconName::HardDrive, "drive-harddisk", "drive-harddisk"),
        (IconName::HeartOff, "non-starred", "non-starred"),
        (IconName::Info, "dialog-information", "dialog-information"),
        (IconName::LayoutDashboard, "view-grid", "view-grid"),
        (IconName::Map, "find-location", "find-location"),
        (IconName::Maximize, "view-fullscreen", "view-fullscreen"),
        (IconName::Menu, "open-menu", "open-menu"),
        (
            IconName::Mic,
            "audio-input-microphone",
            "audio-input-microphone",
        ),
        (IconName::Minimize, "window-minimize", "window-minimize"),
        (IconName::Minus, "value-decrease", "list-remove"),
        (IconName::Moon, "weather-clear-night", "weather-clear-night"),
        (IconName::Network, "network-workgroup", "network-workgroup"),
        (
            IconName::Pause,
            "media-playback-pause",
            "media-playback-pause",
        ),
        (
            IconName::Play,
            "media-playback-start",
            "media-playback-start",
        ),
        (IconName::Plus, "list-add", "list-add"),
        (IconName::Redo, "edit-redo", "edit-redo"),
        (IconName::Redo2, "edit-redo", "edit-redo"),
        (IconName::RefreshCw, "view-refresh", "view-refresh"),
        (IconName::Replace, "edit-find-replace", "edit-find-replace"),
        (
            IconName::RotateCw,
            "object-rotate-right",
            "object-rotate-right",
        ),
        (IconName::Search, "edit-find", "edit-find"),
        (
            IconName::Settings,
            "preferences-system",
            "preferences-system",
        ),
        (
            IconName::SortAscending,
            "view-sort-ascending",
            "view-sort-ascending",
        ),
        (
            IconName::SortDescending,
            "view-sort-descending",
            "view-sort-descending",
        ),
        (
            IconName::Square,
            "media-playback-stop",
            "media-playback-stop",
        ),
        (
            IconName::SquareTerminal,
            "utilities-terminal",
            "utilities-terminal",
        ),
        (IconName::Star, "non-starred", "non-starred"),
        (IconName::StarFill, "starred", "starred"),
        (IconName::StarOff, "non-starred", "non-starred"),
        (IconName::Sun, "weather-clear", "weather-clear"),
        (IconName::TriangleAlert, "dialog-warning", "dialog-warning"),
        (IconName::Undo, "edit-undo", "edit-undo"),
        (IconName::Undo2, "edit-undo", "edit-undo"),
        (IconName::User, "system-users", "system-users"),
        (IconName::WindowClose, "window-close", "window-close"),
        (
            IconName::WindowMaximize,
            "window-maximize",
            "window-maximize",
        ),
        (
            IconName::WindowMinimize,
            "window-minimize",
            "window-minimize",
        ),
        (IconName::WindowRestore, "window-restore", "window-restore"),
        (IconName::ArrowDown, "go-down-skip", "go-bottom"),
        (IconName::ArrowLeft, "go-previous-skip", "go-first"),
        (IconName::ArrowRight, "go-next-skip", "go-last"),
        (IconName::ArrowUp, "go-up-skip", "go-top"),
        (
            IconName::BatteryCharging,
            "battery-100-charging",
            "battery-full-charging",
        ),
        (IconName::BatteryFull, "battery-100", "battery-full"),
        (IconName::BatteryLow, "battery-020", "battery-low"),
        (IconName::BatteryMedium, "battery-050", "battery-good"),
        (IconName::BatteryWarning, "battery-010", "battery-caution"),
        (IconName::Calendar, "view-calendar", "x-office-calendar"),
        (IconName::Check, "dialog-ok", "object-select"),
        (IconName::CircleCheck, "emblem-ok-symbolic", "object-select"),
        (IconName::CircleUser, "user-identity", "avatar-default"),
        (IconName::Close, "tab-close", "window-close"),
        (IconName::Cpu, "cpu", "computer"),
        (IconName::Ellipsis, "overflow-menu", "view-more-horizontal"),
        (IconName::EllipsisVertical, "overflow-menu", "view-more"),
        (IconName::Eye, "view-visible", "view-reveal"),
        (IconName::EyeOff, "view-hidden", "view-conceal"),
        (IconName::Frame, "select-rectangular", "selection-mode"),
        (IconName::Heart, "emblem-favorite", "starred"),
        (
            IconName::Loader,
            "process-working-symbolic",
            "content-loading",
        ),
        (
            IconName::LoaderCircle,
            "process-working-symbolic",
            "content-loading",
        ),
        (IconName::MemoryStick, "memory", "media-flash"),
        (IconName::Palette, "palette", "color-select"),
        (IconName::PanelLeft, "sidebar-expand-left", "sidebar-show"),
        (IconName::PanelLeftClose, "view-left-close", "sidebar-show"),
        (IconName::PanelLeftOpen, "view-left-new", "sidebar-show"),
        (
            IconName::PanelRight,
            "sidebar-expand-right",
            "sidebar-show-right",
        ),
        (
            IconName::PanelRightClose,
            "view-right-close",
            "sidebar-show-right",
        ),
        (
            IconName::PanelRightOpen,
            "view-right-new",
            "sidebar-show-right",
        ),
        (IconName::ResizeCorner, "drag-handle", "list-drag-handle"),
        (IconName::Settings2, "configure", "preferences-other"),
        (IconName::ALargeSmall, "format-font-size-more", "zoom-in"),
        (IconName::Asterisk, "rating", "starred"),
        (IconName::Bell, "notification-active", "alarm"),
        (
            IconName::Building2,
            "applications-office",
            "network-workgroup",
        ),
        (
            IconName::CaseSensitive,
            "format-text-uppercase",
            "format-text-rich",
        ),
        (
            IconName::ChartPie,
            "office-chart-pie",
            "x-office-spreadsheet",
        ),
        (IconName::ChevronsUpDown, "handle-sort", "list-drag-handle"),
        (IconName::ExternalLink, "external-link", "insert-link"),
        (
            IconName::GalleryVerticalEnd,
            "view-list-icons",
            "view-paged",
        ),
        (IconName::Github, "vcs-branch", "applications-engineering"),
        (IconName::Globe, "globe", "web-browser"),
        (IconName::Inbox, "mail-folder-inbox", "mail-send-receive"),
        (
            IconName::Inspector,
            "code-context",
            "preferences-system-details",
        ),
        (IconName::PanelBottom, "view-split-top-bottom", "view-dual"),
        (
            IconName::PanelBottomOpen,
            "view-split-top-bottom",
            "view-dual",
        ),
        (IconName::ThumbsDown, "rating-unrated", "process-stop"),
        (IconName::ThumbsUp, "approved", "checkbox-checked"),
        (
            IconName::WholeWord,
            "format-text-underline",
            "format-text-underline",
        ),
    ];

    /// The icons whose GTK name is asked for first: a theme that has both
    /// names shows the dots under it, and the menu's lines under Breeze's.
    #[cfg(feature = "system-icons")]
    const GTK_NAME_FIRST: [IconName; 2] = [IconName::Ellipsis, IconName::EllipsisVertical];

    /// Whether Breeze is installed, the theme the two tests below read.
    #[cfg(all(feature = "system-icons", feature = "svg-rasterize"))]
    fn breeze_installed() -> bool {
        let installed = native_theme::icons::is_freedesktop_theme_available("breeze");
        if !installed {
            eprintln!("Skipping: Breeze is not installed");
        }
        installed
    }

    /// How many pixels across and down the installed Breeze's `icon` inks,
    /// drawn 64 wide; `None` where it has none for a mask.
    #[cfg(all(feature = "system-icons", feature = "svg-rasterize"))]
    fn inked_in_breeze(icon: IconName) -> Option<(usize, usize)> {
        let set = IconSet::Freedesktop;
        let found = load_gpui_icon(icon, set, Some("breeze"), Some(16), None, IconUse::Mask)?;
        let IconData::Svg(svg) = found.data else {
            return None;
        };
        let Ok(IconData::Rgba(drawn)) = native_theme::rasterize::rasterize_svg(&svg, 64) else {
            return None;
        };
        let width = drawn.width() as usize;
        let inked: Vec<(usize, usize)> = drawn
            .data()
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, [_, _, _, alpha])| *alpha > 127)
            .map(|(at, _)| (at % width, at / width))
            .collect();
        let span = |of: fn(&(usize, usize)) -> usize| {
            let at = || inked.iter().map(of);
            Some(at().max()? - at().min()? + 1)
        };
        Some((span(|p| p.0)?, span(|p| p.1)?))
    }

    /// In the installed Breeze, a minus is a horizontal stroke: wider than
    /// twice its height. Asked for as `list-remove` alone it is a cross, as
    /// high as it is wide.
    #[cfg(all(feature = "system-icons", feature = "svg-rasterize"))]
    #[test]
    fn a_minus_is_a_stroke_in_breeze() {
        if !breeze_installed() {
            return;
        }
        for icon in [IconName::Minus, IconName::Dash] {
            let name = super::tests::variant_name(&icon);
            let inked = inked_in_breeze(icon);
            assert!(
                inked.is_some_and(|(across, down)| across > 2 * down),
                "Breeze's {name} inks {inked:?} across and down: not a minus"
            );
        }
    }

    /// The installed Breeze has an icon of one colour for each of the two
    /// panels' close buttons, the right one's from its second name: a
    /// Sidebar's toggle right to left was blank.
    #[cfg(all(feature = "system-icons", feature = "svg-rasterize"))]
    #[test]
    fn both_panels_close_buttons_have_an_icon_in_breeze() {
        if !breeze_installed() {
            return;
        }
        for icon in [IconName::PanelLeftClose, IconName::PanelRightClose] {
            let name = super::tests::variant_name(&icon);
            assert!(inked_in_breeze(icon).is_some(), "{name}: no icon");
        }
    }

    /// In the installed Breeze, an ellipsis is a row of dots and a vertical
    /// one a column: longer than twice its breadth. Asked for as
    /// `overflow-menu` first, both are the one menu icon.
    #[cfg(all(feature = "system-icons", feature = "svg-rasterize"))]
    #[test]
    fn an_ellipsis_is_a_row_of_dots_in_breeze() {
        if !breeze_installed() {
            return;
        }
        let row = inked_in_breeze(IconName::Ellipsis);
        assert!(
            row.is_some_and(|(across, down)| across > 2 * down),
            "Breeze's Ellipsis inks {row:?} across and down: not a row"
        );
        let column = inked_in_breeze(IconName::EllipsisVertical);
        assert!(
            column.is_some_and(|(across, down)| down > 2 * across),
            "Breeze's EllipsisVertical inks {column:?} across and down: not a column"
        );
    }

    /// The theme a fixture icon came from and the name it has there, as the
    /// fixture writes them into each SVG.
    #[cfg(feature = "system-icons")]
    fn fixture_svg(theme: &str, name: &str) -> String {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><title>{theme}/{name}</title><path d="M2 2h12v12H2z"/></svg>"#
        )
    }

    /// An icon loaded from a theme by its candidates is the one that theme
    /// has under its own convention's name: a GTK-only theme's GTK name, a
    /// Breeze-only theme's Breeze name, and, in a GTK-only theme that
    /// inherits a legacy theme carrying the Breeze names as PNGs (Adwaita
    /// inherits AdwaitaLegacy, which has `emblem-favorite` and
    /// `applications-office`), the theme's own GTK-named SVG, not its
    /// parent's raster. A theme holding both names, as some themes have both
    /// (Breeze ships `object-select-symbolic` beside `dialog-ok`), gives the
    /// first candidate, Breeze's but for `GTK_NAME_FIRST`, so the table's
    /// order is pinned too. The
    /// code under test never reads the desktop; the child process is for the
    /// fixture's icon dirs ([`crate::icon_fixture`]).
    #[cfg(feature = "system-icons")]
    #[test]
    fn the_theme_s_own_name_wins_in_each_convention_s_theme()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::freedesktop_mapping_tests::the_theme_s_own_name_wins_in_each_convention_s_theme";
        let mut listed: Vec<&str> = CONVENTIONS
            .iter()
            .map(|(icon, _, _)| super::tests::variant_name(icon))
            .collect();
        let mut all: Vec<&str> = ALL_ICON_NAMES
            .iter()
            .filter(|icon| !freedesktop_gap(icon))
            .map(super::tests::variant_name)
            .collect();
        listed.sort_unstable();
        all.sort_unstable();
        assert_eq!(
            listed, all,
            "CONVENTIONS lists every IconName that has a name, once"
        );
        if crate::icon_fixture::in_child() {
            let mut wrong = Vec::new();
            for &(ref icon, breeze, gtk) in CONVENTIONS {
                let gtk_first = GTK_NAME_FIRST
                    .iter()
                    .any(|first| super::tests::same_variant(first, icon));
                let first = if gtk_first { gtk } else { breeze };
                for (theme, expected) in [
                    ("gtk-only", format!("gtk-only/{gtk}")),
                    ("breeze-only", format!("breeze-only/{breeze}")),
                    ("gtk-over-legacy", format!("gtk-over-legacy/{gtk}")),
                    ("both-names", format!("both-names/{first}")),
                ] {
                    let candidates = freedesktop_name_candidates(icon.clone());
                    let loaded = FreedesktopLoader::any(candidates).theme(theme).load();
                    let found = match &loaded {
                        Some(IconData::Svg(svg)) => {
                            let svg = String::from_utf8_lossy(svg);
                            svg.split_once("<title>")
                                .and_then(|(_, rest)| rest.split_once("</title>"))
                                .map_or_else(
                                    || "an SVG without a title".to_string(),
                                    |(t, _)| t.to_string(),
                                )
                        }
                        Some(_) => "a raster".to_string(),
                        None => "nothing".to_string(),
                    };
                    if found != expected {
                        wrong.push(format!(
                            "{theme}: {} ({}) loaded {found}, not {expected}",
                            super::tests::variant_name(icon),
                            candidates.join(", ")
                        ));
                    }
                }
            }
            assert!(
                wrong.is_empty(),
                "{} icons loaded the wrong name:\n  {}",
                wrong.len(),
                wrong.join("\n  "),
            );
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("gtk-only"), |icons| {
            let theme = |name: &str,
                         inherits: &str,
                         section: &str|
             -> std::io::Result<std::path::PathBuf> {
                let dir = icons.join(name);
                std::fs::create_dir_all(dir.join("actions"))?;
                std::fs::write(
                    dir.join("index.theme"),
                    format!(
                        "[Icon Theme]\nName={name}\n{inherits}Directories=actions\n\n\
                         [actions]\n{section}\n"
                    ),
                )?;
                Ok(dir.join("actions"))
            };
            const SCALABLE: &str = "Size=16\nType=Scalable\nMinSize=8\nMaxSize=512";
            let gtk_only = theme("gtk-only", "", SCALABLE)?;
            let breeze_only = theme("breeze-only", "", SCALABLE)?;
            let over_legacy = theme("gtk-over-legacy", "Inherits=breeze-legacy\n", SCALABLE)?;
            let legacy = theme("breeze-legacy", "", "Size=24\nType=Fixed")?;
            let both = theme("both-names", "", SCALABLE)?;
            let mut png = std::io::Cursor::new(Vec::new());
            image::RgbaImage::from_pixel(24, 24, image::Rgba([61, 174, 233, 255]))
                .write_to(&mut png, image::ImageFormat::Png)
                .map_err(std::io::Error::other)?;
            let png = png.into_inner();
            for &(_, breeze, gtk) in CONVENTIONS {
                std::fs::write(
                    gtk_only.join(format!("{gtk}.svg")),
                    fixture_svg("gtk-only", gtk),
                )?;
                std::fs::write(
                    breeze_only.join(format!("{breeze}.svg")),
                    fixture_svg("breeze-only", breeze),
                )?;
                std::fs::write(
                    over_legacy.join(format!("{gtk}.svg")),
                    fixture_svg("gtk-over-legacy", gtk),
                )?;
                std::fs::write(legacy.join(format!("{breeze}.png")), &png)?;
                for name in [breeze, gtk] {
                    std::fs::write(
                        both.join(format!("{name}.svg")),
                        fixture_svg("both-names", name),
                    )?;
                }
            }
            Ok(())
        })?;
        Ok(())
    }

    /// The fixture's `tab-close` in kde-breeze's light text and accent
    /// colours, and its `window-close` in the text colour alone.
    #[cfg(feature = "system-icons")]
    fn close_fixtures() -> crate::Mapped<(String, String)> {
        let (text, accent) = super::tests::breeze_light_text_and_accent()?;
        let one = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect x="2" y="2" width="12" height="12" fill="{}"/></svg>"#,
            super::tests::paint(text)
        );
        Ok((super::tests::two_colours(text, accent), one))
    }

    /// `Close` is `tab-close`, then `window-close`. Under `IconUse::Any` the
    /// first is served whatever it paints; under `IconUse::Mask` an SVG in two
    /// colours and pixels are passed over for the next name's SVG of one
    /// colour.
    #[cfg(feature = "system-icons")]
    #[test]
    fn the_mask_lookup_passes_over_several_colours_and_pixels()
    -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str = "icons::freedesktop_mapping_tests::the_mask_lookup_passes_over_several_colours_and_pixels";
        let (two, one) = close_fixtures()?;
        if crate::icon_fixture::in_child() {
            let svg = |text: &str| IconData::Svg(Cow::Owned(text.as_bytes().to_vec()));
            let close = |theme: &str, usage: IconUse| {
                load_gpui_icon(
                    IconName::Close,
                    IconSet::Freedesktop,
                    Some(theme),
                    None,
                    None,
                    usage,
                )
            };
            assert_eq!(
                close("masks", IconUse::Any).map(|found| found.data),
                Some(svg(&two)),
                "Any serves tab-close"
            );
            assert!(
                matches!(
                    close("rasters", IconUse::Any).map(|found| found.data),
                    Some(IconData::Rgba(_))
                ),
                "Any serves tab-close's pixels, so the Mask lookup below passes over them"
            );
            #[cfg(feature = "svg-rasterize")]
            {
                assert_eq!(
                    close("masks", IconUse::Mask),
                    Some(GpuiIcon {
                        data: svg(&one),
                        mask: Some(true)
                    }),
                    "Mask passes over tab-close's two colours"
                );
                assert_eq!(
                    close("rasters", IconUse::Mask),
                    Some(GpuiIcon {
                        data: svg(&one),
                        mask: Some(true)
                    }),
                    "Mask passes over tab-close's pixels"
                );
            }
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("masks"), |icons| {
            crate::icon_fixture::write_scalable_theme(
                icons,
                "masks",
                &[("tab-close", &two), ("window-close", &one)],
            )?;
            let mut png = std::io::Cursor::new(Vec::new());
            // Any opaque colour serves: the file only has to be pixels.
            image::RgbaImage::from_pixel(16, 16, image::Rgba([61, 174, 233, 255]))
                .write_to(&mut png, image::ImageFormat::Png)
                .map_err(std::io::Error::other)?;
            crate::icon_fixture::write_fixed_theme(
                icons,
                "rasters",
                &[
                    (16, "tab-close.png", &png.into_inner()),
                    (16, "window-close.svg", one.as_bytes()),
                ],
            )
        })?;
        Ok(())
    }

    /// The lookup looks a name up at the size it is given, and at the
    /// loader's default, 24, where it is given none.
    #[cfg(feature = "system-icons")]
    #[test]
    fn the_lookup_looks_up_at_the_size_given() -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str =
            "icons::freedesktop_mapping_tests::the_lookup_looks_up_at_the_size_given";
        let sized = |size: u32| {
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><title>sized/{size}</title><path d="M2 2h12v12H2z"/></svg>"#
            )
        };
        if crate::icon_fixture::in_child() {
            let down = |size: Option<u32>| {
                load_gpui_icon(
                    IconName::ChevronDown,
                    IconSet::Freedesktop,
                    Some("sized"),
                    size,
                    None,
                    IconUse::Any,
                )
                .map(|found| found.data)
            };
            let svg = |size: u32| Some(IconData::Svg(Cow::Owned(sized(size).into_bytes())));
            assert_eq!(down(Some(16)), svg(16), "the 16 px file at 16");
            assert_eq!(down(None), svg(24), "the 24 px file by default");
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("sized"), |icons| {
            crate::icon_fixture::write_fixed_theme(
                icons,
                "sized",
                &[
                    (16, "go-down.svg", sized(16).as_bytes()),
                    (24, "go-down.svg", sized(24).as_bytes()),
                ],
            )
        })?;
        Ok(())
    }

    /// A name loaded with kde-breeze's colours, light and dark: the
    /// fixture's `go-down`, white in its style sheet as Breeze Dark's icons
    /// are, takes each scheme's text colour, as the role icons and the
    /// widget icons are loaded (the showcase's gallery drew it white on the
    /// light theme); with no colours it stays as the file is.
    #[cfg(feature = "system-icons")]
    #[test]
    fn a_name_loaded_with_the_scheme_takes_its_colours() -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str =
            "icons::freedesktop_mapping_tests::a_name_loaded_with_the_scheme_takes_its_colours";
        const SHEET: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><style id="current-color-scheme">.ColorScheme-Text { color:#fcfcfc; }</style><path class="ColorScheme-Text" fill="currentColor" d="M2 2h12v12H2z"/></svg>"#;
        if crate::icon_fixture::in_child() {
            use native_theme::icons::IconColors;
            use native_theme::{Preset, Theme, ThemeContext};
            let load = |colors: Option<IconColors>| {
                load_gpui_icon_with_scheme(
                    IconName::ChevronDown,
                    IconSet::Freedesktop,
                    Some("dark-sheet"),
                    Some(16),
                    None,
                    colors,
                    IconUse::Any,
                )
                .map(|found| found.data)
            };
            assert_eq!(
                load(None),
                Some(IconData::Svg(Cow::Borrowed(SHEET.as_bytes()))),
                "with no colours, as the file is"
            );
            for (scheme, ctx) in [
                ("light", ThemeContext::light()),
                ("dark", ThemeContext::dark()),
            ] {
                let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
                let colors = IconColors::from_theme(&r);
                let text = colors.text.ok_or("kde-breeze states the window's text")?;
                let [red, green, blue, _] = text.to_srgb8();
                let want =
                    format!(".ColorScheme-Text {{ color:#{red:02x}{green:02x}{blue:02x}; }}");
                let svg = match load(Some(colors)) {
                    Some(IconData::Svg(svg)) => String::from_utf8_lossy(&svg).into_owned(),
                    _ => String::new(),
                };
                assert!(svg.contains(&want), "{scheme}: {want} in {svg}");
            }
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("dark-sheet"), |icons| {
            // A theme that follows the colour scheme, as Breeze's
            // `index.theme` says (`FollowsColorScheme=true`).
            let theme = icons.join("dark-sheet");
            std::fs::create_dir_all(theme.join("scalable"))?;
            std::fs::write(
                theme.join("index.theme"),
                "[Icon Theme]\nName=dark-sheet\nFollowsColorScheme=true\nDirectories=scalable\n\n\
                 [scalable]\nSize=16\nType=Scalable\nMinSize=8\nMaxSize=512\n",
            )?;
            std::fs::write(theme.join("scalable/go-down.svg"), SHEET)
        })?;
        Ok(())
    }

    /// Review 29 M2, `window_icon_fallback`'s gate: a window with no icon
    /// of its own gets the freedesktop `wayland` icon under the freedesktop
    /// set alone, from the icon theme named; every other set gives none.
    /// The theme is a fixture in a child process ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[test]
    fn the_window_icons_fallback_is_freedesktops_alone() -> Result<(), Box<dyn std::error::Error>> {
        const NAME: &str =
            "icons::freedesktop_mapping_tests::the_window_icons_fallback_is_freedesktops_alone";
        const SQUARE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#da4453" d="M0 0h16v16H0z"/></svg>"##;
        if crate::icon_fixture::in_child() {
            assert!(
                window_icon_fallback(IconSet::Freedesktop, Some("fallback"), 24.0).is_some(),
                "freedesktop: wayland"
            );
            for set in [
                IconSet::Material,
                IconSet::Lucide,
                IconSet::SfSymbols,
                IconSet::SegoeFluent,
            ] {
                assert!(
                    window_icon_fallback(set, Some("fallback"), 24.0).is_none(),
                    "{set:?}"
                );
            }
            return Ok(());
        }
        crate::icon_fixture::run(NAME, Child::kde("fallback"), |icons| {
            crate::icon_fixture::write_scalable_theme(
                icons,
                "fallback",
                &[(WINDOW_ICON_FALLBACK, SQUARE)],
            )
        })?;
        Ok(())
    }
}
