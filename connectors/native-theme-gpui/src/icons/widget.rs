//! The handle that serves gpui-component's widgets their own icons in the
//! theme's icon set, [`WidgetIcons`], with its asset source and its report
//! (feature `svg-rasterize`).

use super::{GpuiIcon, IconUse, load_gpui_icon_with_scheme as load_gpui_icon_with};
use gpui::{
    App, AssetSource, Global, Hsla, ImageSource, IntoElement, Pixels, RenderImage, RenderOnce,
    SharedString, Styled, Window, div, img, svg,
};
use gpui_component::theme::Theme as GpuiTheme;
use gpui_component::{IconName, IconNamed};
use native_theme::Scheme;
use native_theme::icons::{IconColors, IconData, IconSet, IconThemeStamp, freedesktop_theme_stamp};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

/// The glyphs nearly every application's windows, dialogs and forms draw: the
/// window controls, the close button of a dialog, a sheet and a notification,
/// the caret of a select and a combo box, the check mark of a check box, a
/// chosen row and a menu item, and a number input's minus and plus (the minus
/// is a mixed check box's dash too). An icon set that lacks one of them, in the
/// icons of either colour mode, is not served (see [`WidgetIcons`]); an
/// application replaces the list with [`WidgetIcons::set_essentials`].
pub const ESSENTIAL_ICONS: [IconName; 9] = [
    IconName::WindowClose,
    IconName::WindowMinimize,
    IconName::WindowMaximize,
    IconName::WindowRestore,
    IconName::Close,
    IconName::ChevronDown,
    IconName::Check,
    IconName::Minus,
    IconName::Plus,
];

/// Every gpui-component [`IconName`] this crate knows, the 108 of
/// gpui-component 1.2.0, in the order of the icon tests' list (a test holds
/// the two equal). The handle loads each of them; gpui-component has no list
/// of its own.
pub(crate) const GPUI_ICON_NAMES: &[IconName] = &[
    IconName::ALargeSmall,
    IconName::ArrowDown,
    IconName::ArrowLeft,
    IconName::ArrowRight,
    IconName::ArrowUp,
    IconName::Asterisk,
    IconName::Ban,
    IconName::Battery,
    IconName::BatteryCharging,
    IconName::BatteryFull,
    IconName::BatteryLow,
    IconName::BatteryMedium,
    IconName::BatteryWarning,
    IconName::Bell,
    IconName::BookOpen,
    IconName::Bot,
    IconName::Building2,
    IconName::Calendar,
    IconName::CaseSensitive,
    IconName::ChartPie,
    IconName::Check,
    IconName::ChevronDown,
    IconName::ChevronLeft,
    IconName::ChevronRight,
    IconName::ChevronsUpDown,
    IconName::ChevronUp,
    IconName::CircleAlert,
    IconName::CircleCheck,
    IconName::CircleUser,
    IconName::CircleX,
    IconName::Close,
    IconName::Copy,
    IconName::Cpu,
    IconName::Dash,
    IconName::Delete,
    IconName::Ellipsis,
    IconName::EllipsisVertical,
    IconName::ExternalLink,
    IconName::Eye,
    IconName::EyeOff,
    IconName::File,
    IconName::FileText,
    IconName::Folder,
    IconName::FolderClosed,
    IconName::FolderOpen,
    IconName::Frame,
    IconName::GalleryVerticalEnd,
    IconName::Github,
    IconName::Globe,
    IconName::HardDrive,
    IconName::Heart,
    IconName::HeartOff,
    IconName::Inbox,
    IconName::Info,
    IconName::Inspector,
    IconName::LayoutDashboard,
    IconName::Loader,
    IconName::LoaderCircle,
    IconName::Map,
    IconName::Maximize,
    IconName::MemoryStick,
    IconName::Menu,
    IconName::Mic,
    IconName::Minimize,
    IconName::Minus,
    IconName::Moon,
    IconName::Network,
    IconName::Palette,
    IconName::PanelBottom,
    IconName::PanelBottomOpen,
    IconName::PanelLeft,
    IconName::PanelLeftClose,
    IconName::PanelLeftOpen,
    IconName::PanelRight,
    IconName::PanelRightClose,
    IconName::PanelRightOpen,
    IconName::Pause,
    IconName::Play,
    IconName::Plus,
    IconName::Redo,
    IconName::Redo2,
    IconName::RefreshCw,
    IconName::Regex,
    IconName::Replace,
    IconName::ResizeCorner,
    IconName::RotateCw,
    IconName::Search,
    IconName::Settings,
    IconName::Settings2,
    IconName::SortAscending,
    IconName::SortDescending,
    IconName::Square,
    IconName::SquareTerminal,
    IconName::Star,
    IconName::StarFill,
    IconName::StarOff,
    IconName::Sun,
    IconName::ThumbsDown,
    IconName::ThumbsUp,
    IconName::TriangleAlert,
    IconName::Undo,
    IconName::Undo2,
    IconName::User,
    IconName::WindowClose,
    IconName::WindowMaximize,
    IconName::WindowMinimize,
    IconName::WindowRestore,
    IconName::WholeWord,
];

/// The size a system's icons are looked up at for the
/// widgets, the size [`mask_drawable`](super::mask_drawable) judges an icon
/// at: gpui-component 1.2.0 draws its icons at 12 to 24, but for `Inbox`.
const WIDGET_ICON_SIZE: u32 = 16;

/// The size gpui-component draws `Inbox` at in an empty list and an empty
/// table (gpui-component 1.2.0 src/list/delegate.rs, src/table/delegate.rs,
/// `size_12`, of a rem of 16), the larger of its two: an empty select's is 28
/// (src/select.rs, src/combobox.rs).
const INBOX_SIZE: u32 = 48;

/// The sizes `icon` is looked up at in `set`, the first that has one a mask
/// carries taken: a name drawn at no size near [`WIDGET_ICON_SIZE`] at its
/// own first. gpui-component's resolver and gpui's asset source are asked for
/// a path, never told the size it is drawn at, so a name has one size.
fn lookup_sizes(set: IconSet, icon: &IconName) -> &'static [u32] {
    match (set, icon) {
        (IconSet::Freedesktop | IconSet::SfSymbols | IconSet::SegoeFluent, IconName::Inbox) => {
            &[INBOX_SIZE, WIDGET_ICON_SIZE]
        }
        _ => &[WIDGET_ICON_SIZE],
    }
}

/// The size `set`'s loader is asked for an icon drawn `logical` pixels,
/// `device` device pixels, across; `None` for a bundled set, which has one
/// drawing for every size. A freedesktop theme's directories are of logical
/// sizes. A symbol and a glyph are pixels, and gpui draws a mask at twice the
/// device pixels it is shown at (gpui `src/svg_renderer.rs`,
/// `SMOOTH_SVG_SCALE_FACTOR`), so they are asked for as many: a symbol in
/// points, which the system draws at the screen's scale, a glyph in pixels.
fn loader_size(set: IconSet, logical: u32, device: u32) -> Option<u32> {
    match set {
        IconSet::Freedesktop => Some(logical),
        IconSet::SfSymbols => Some(logical.saturating_mul(2)),
        IconSet::SegoeFluent => Some(device.saturating_mul(2)),
        _ => None,
    }
}

/// The empty icon's path: the asset source answers it with [`EMPTY_SVG`], so
/// an icon drawn by it paints nothing.
const EMPTY_PATH: &str = "native-theme-gpui/empty.svg";

/// The empty icon: an SVG with nothing in it, which gpui rasterizes
/// transparent (gpui-pre 0.3.15 src/svg_renderer.rs, `render_alpha_mask` and
/// `rasterize_tree`). Answering the empty path with these bytes, not with
/// nothing, keeps gpui-component's debug-build warning for an icon its asset
/// source does not load (gpui-component 0.12.0 src/icon.rs,
/// `warn_missing_icon`) from firing for an icon the set lacks.
const EMPTY_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"/>"#;

/// An icon set and the freedesktop icon theme of each colour mode, as the
/// handle is told them. A 0.8.0 `ResolvedTheme`
/// carries one mode's icon theme: told one mode, the handle keeps the other mode's while the set stays
/// the same, and takes the told one for both when the set changes, until it is
/// told the other. An icon theme of `None` is the system's, detected when the
/// handle makes a choice from it (it is told it while following, fixed to it,
/// or set following again). The icon themes matter for the freedesktop set
/// only. Told by a theme (`ThemeIcons::from(&resolved)`), a mode carries the colours of its `current-color-scheme` style sheets
/// too ([`IconColors::from_theme`]), which a freedesktop theme that follows
/// the colour scheme draws its icons in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeIcons {
    set: IconSet,
    /// The light mode's icon theme: `None` where nothing was told for it,
    /// `Some` with a theme of `None` for the system's.
    light: Option<Told>,
    /// The dark mode's, as the light mode's.
    dark: Option<Told>,
}

/// What a colour mode was told: its icon theme (`None`: the system's), and
/// the colours of its icons' style sheets (`None`: the files' own).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Told {
    theme: Option<String>,
    colors: Option<IconColors>,
}

impl Told {
    /// `theme`, in the files' own colours.
    fn theme(theme: Option<&str>) -> Self {
        Self {
            theme: theme.map(str::to_string),
            colors: None,
        }
    }
}

impl ThemeIcons {
    /// `set`, with the icon theme of each colour mode (`None`: the system's).
    #[must_use]
    pub fn new(set: IconSet, light: Option<&str>, dark: Option<&str>) -> Self {
        Self {
            set,
            light: Some(Told::theme(light)),
            dark: Some(Told::theme(dark)),
        }
    }

    /// `set`, with the icon theme of one colour mode (`None`: the system's);
    /// nothing is told for the other.
    #[must_use]
    pub fn for_mode(set: IconSet, mode: Scheme, icon_theme: Option<&str>) -> Self {
        Self::told(set, mode, Told::theme(icon_theme))
    }

    /// `set`, with `told` for `mode`; nothing is told for the other.
    fn told(set: IconSet, mode: Scheme, told: Told) -> Self {
        let told = Some(told);
        if mode == Scheme::Dark {
            Self {
                set,
                light: None,
                dark: told,
            }
        } else {
            Self {
                set,
                light: told,
                dark: None,
            }
        }
    }

    /// These icons with a mode nothing was told for taking the other mode's.
    fn filled(&self) -> ThemeIcons {
        ThemeIcons {
            set: self.set,
            light: self.light.clone().or_else(|| self.dark.clone()),
            dark: self.dark.clone().or_else(|| self.light.clone()),
        }
    }

    /// These icons, as last told, after `told`: a mode `told` gives replaces
    /// this one's; a mode it does not give keeps this one's while the set
    /// stays the same, and takes the mode `told` gives where the set changes.
    fn merged(&self, told: &ThemeIcons) -> ThemeIcons {
        if told.set != self.set {
            return told.filled();
        }
        ThemeIcons {
            set: told.set,
            light: told.light.clone().or_else(|| self.light.clone()),
            dark: told.dark.clone().or_else(|| self.dark.clone()),
        }
        .filled()
    }
}

/// A 0.8.0 theme's icons: the set and the icon theme of `icons`
/// (`icons.set`, `icons.theme`) for the mode of its scheme
/// (`context.scheme`), with the colours of its roles for the icons' style
/// sheets ([`IconColors::from_theme`], shared spec §3.4).
impl From<&native_theme::ResolvedTheme> for ThemeIcons {
    fn from(r: &native_theme::ResolvedTheme) -> Self {
        Self::told(
            r.icons.set,
            r.context.scheme,
            Told {
                theme: r.icons.theme.as_deref().map(str::to_string),
                colors: Some(IconColors::from_theme(r)),
            },
        )
    }
}

/// What [`WidgetIcons::lookup`] answers for an icon's asset path, the answer
/// the handle's icon resolver gives gpui-component.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum IconAnswer {
    /// The served set's icon for this name: the path the handle's asset
    /// source serves it at.
    Draw(SharedString),
    /// The served set has no icon for this name: the empty icon's path, which
    /// paints nothing.
    Empty(SharedString),
    /// Not the handle's to answer: gpui-component draws its own glyph.
    NotMine,
}

/// What the handle serves, from [`WidgetIcons::report`], in the order it is
/// checked.
// `Loaded` holds the set's findings by value: a report is built when it is
// asked for, never kept in a collection, so its size costs nothing a box
// would save.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum WidgetIconsReport {
    /// [`WidgetIcons::install`] never ran for this handle, so no resolver asks
    /// it.
    NotInstalled,
    /// Switched off ([`WidgetIcons::switch_off`]).
    Off,
    /// Installed, but this handle's [`WidgetIcons::assets`] was never called,
    /// so no path it served could load; it serves nothing.
    NoAssetSource,
    /// Following the theme's icons, and told none yet.
    NotTold,
    /// A set this connector does not serve: one it does not know.
    NotServed {
        /// The set.
        set: IconSet,
        /// Whether the application fixed it ([`WidgetIcons::fix`]), else the
        /// theme's.
        fixed: bool,
    },
    /// The set's icons, loaded and judged, whether served or not
    /// ([`LoadedSet::served`]).
    Loaded(LoadedSet),
}

/// A set the handle loaded, and what it found in it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LoadedSet {
    /// The set.
    pub set: IconSet,
    /// Whether the application fixed it ([`WidgetIcons::fix`]), else the
    /// theme's.
    pub fixed: bool,
    /// The light mode's icons.
    pub light: ModeIcons,
    /// The dark mode's icons.
    pub dark: ModeIcons,
    /// The asset paths of the essential icons outside the 108 names the
    /// tables know: an `IconName` newer than this crate, not judged.
    pub unknown_essentials: Vec<SharedString>,
}

impl LoadedSet {
    /// Whether the set is served: neither mode gave nothing nor lacks an
    /// essential icon.
    #[must_use]
    pub fn served(&self) -> bool {
        served(&self.light, &self.dark)
    }
}

/// What one colour mode's icons of a [`LoadedSet`] hold. Every name is the
/// `IconName`'s asset path (`icons/check.svg`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ModeIcons {
    /// The freedesktop icon theme loaded, the detected one where none was
    /// told; `None` for the bundled sets, or where detection failed.
    pub icon_theme: Option<String>,
    /// Whether the mode gave no icon at all.
    pub gave_nothing: bool,
    /// The essential icons the mode lacks.
    pub missing_essentials: Vec<SharedString>,
    /// Every name the mode has no icon for: drawn empty while the set is
    /// served, and, where it is not, the names it lacks.
    pub missing: Vec<SharedString>,
    /// The names that keep gpui-component's glyph: `StarFill` under Lucide.
    pub kept: Vec<SharedString>,
    /// The names among [`missing`](Self::missing) the mode has in several
    /// colours only, no form of one colour reaching the lookup (it tries a
    /// name's `-symbolic` form first): gpui draws an icon by its path as a
    /// mask of one colour, so gpui-component's own widgets draw them empty
    /// (`[toolkit]`), and [`WidgetIcons::icon`] draws them in their colours.
    pub several_colours: Vec<SharedString>,
}

/// Whether a set whose modes hold `light` and `dark` is served.
fn served(light: &ModeIcons, dark: &ModeIcons) -> bool {
    [light, dark]
        .iter()
        .all(|mode| !mode.gave_nothing && mode.missing_essentials.is_empty())
}

/// Serves gpui-component's widgets their own icons from the theme's icon set:
/// the check box's mark, a select's caret, the window controls, and every
/// other icon a widget draws by an [`IconName`], in place of gpui-component's
/// bundled Lucide glyphs (feature `svg-rasterize`).
///
/// A handle is three things: an asset source around the application's
/// ([`assets`](Self::assets)), which serves the icons it loaded; the icon
/// resolver gpui-component asks for the path of each icon it draws
/// ([`install`](Self::install)); and the theme's icons, as it is told them. It
/// is in one of three states: following the theme's icons (a new handle's
/// state, and [`follow_theme`](Self::follow_theme)'s), fixed to icons the
/// application chose ([`fix`](Self::fix)), or off
/// ([`switch_off`](Self::switch_off)).
///
/// An application wraps its asset source and installs the same handle:
///
/// ```rust,no_run
/// use gpui_kit::{AppContext as _, WindowOptions};
/// use native_theme_gpui::icons::WidgetIcons;
/// use native_theme_gpui::apply;
/// use native_theme_gpui::native_theme::{Scheme, Theme};
/// # use gpui_kit::{Context, IntoElement, Render, Window, div};
/// # struct MyView;
/// # impl Render for MyView {
/// #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
/// #         div()
/// #     }
/// # }
///
/// let icons = WidgetIcons::new();
/// gpui_kit::application()
///     .with_assets(icons.assets(gpui_kit::assets::Assets))
///     .run(move |cx| {
///         gpui_kit::init(cx);
///         icons.install(cx);
///         // `apply` tells the installed handle each scheme's icons.
///         let theme = Theme::from_system_or_default();
///         let os = theme.context().clone();
///         for scheme in [Scheme::Light, Scheme::Dark] {
///             if let Err(error) = apply(&theme.resolve(&os.clone().with_scheme(scheme)), cx) {
///                 eprintln!("the theme was not installed: {error}");
///             }
///         }
///         let opening = gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| MyView));
///         cx.spawn(async move |_| {
///             if let Err(error) = opening.await {
///                 eprintln!("could not open the window: {error}");
///             }
///         })
///         .detach();
///     });
/// ```
///
/// The handle installed must be the one whose `assets()` went to
/// `Application::with_assets`: otherwise [`report`](Self::report) says
/// [`WidgetIconsReport::NoAssetSource`] and the widgets keep gpui-component's
/// glyphs. [`install`](Self::install) comes before [`apply`](crate::apply),
/// else the report says [`WidgetIconsReport::NotTold`] until the next theme
/// change. [`apply`](crate::apply) tells an installed handle the
/// theme's icons. The handle follows the colour mode: it answers from the
/// icons of the mode gpui-component's theme is in.
///
/// It answers the 108 asset paths of gpui-component's [`IconName`], whoever
/// draws them, an application's own artwork under those paths included. A set
/// that lacks one of the [essential icons](ESSENTIAL_ICONS) in either mode,
/// and a set that gives nothing, as SF Symbols off macOS and Segoe Fluent off
/// Windows, are not served: the widgets keep gpui-component's glyphs. A
/// symbol and a glyph are served as an SVG with their pixels in it
/// ([`mask_svg`](super::mask_svg)). Under Lucide `StarFill` keeps
/// gpui-component's glyph, a filled star Lucide lacks. An icon a served set
/// lacks is drawn empty, and [`report`](Self::report) says which.
#[derive(Clone)]
pub struct WidgetIcons {
    shared: SharedState,
}

/// The state a handle, its clones and its asset source share.
type SharedState = Arc<Shared>;

/// What a handle shares: the state, replaced whole by each method, and beside
/// it whether the handle was installed and wrapped, and its count of loaded
/// tables.
struct Shared {
    state: RwLock<Arc<State>>,
    installed: AtomicBool,
    wrapped: AtomicBool,
    loads: AtomicUsize,
    /// The drawings [`WidgetIcons::icon`] loaded.
    drawn: Mutex<Drawn>,
}

/// The drawings [`WidgetIcons::icon`] loaded on first use, and the bytes of
/// those drawn as masks, by the path the asset source serves them at.
#[derive(Default)]
struct Drawn {
    drawings: HashMap<DrawnKey, Drawing>,
    bytes: HashMap<SharedString, Cow<'static, [u8]>>,
}

/// What a drawing is loaded for: the name's asset path, its logical and its
/// device size, the table it comes from (its load number, which names the
/// set, the icon theme, the colours and the load), and whether it is on a
/// selected row, in its greys, lightened and on a coloured fill.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct DrawnKey {
    name: SharedString,
    size: u32,
    device: u32,
    table: usize,
    selected: bool,
    gray: bool,
    lightened: bool,
    on_fill: bool,
}

/// How a part's icon is drawn where it keeps colours of its own (kde-more.md
/// K224, K268); one of a single colour is painted in the part's
/// (`mapping::icon_color`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct OwnColours {
    /// In the grey of each of its colours
    /// (`IconRenderingMode::Grayscale`).
    pub(crate) gray: bool,
    /// Each of its colours lightened (`IconRenderingMode::Lightened`).
    pub(crate) lightened: bool,
    /// At this opacity, where stated.
    pub(crate) opacity: Option<f32>,
    /// On a coloured fill, where a name's one colour gives way to the text's
    /// ([`WidgetIcon::on_fill`]).
    pub(crate) on_fill: bool,
}

impl OwnColours {
    /// What `icon` states.
    #[cfg(feature = "widgets")]
    pub(crate) fn of(icon: &native_theme::IconStyle) -> Self {
        use native_theme::{IconRenderingMode, IconStated};
        let mode = icon
            .stated
            .contains(IconStated::RENDERING_MODE)
            .then_some(icon.rendering_mode);
        Self {
            gray: mode == Some(IconRenderingMode::Grayscale),
            lightened: mode == Some(IconRenderingMode::Lightened),
            opacity: (icon.stated.contains(IconStated::OPACITY) && icon.opacity.is_finite())
                .then_some(icon.opacity),
            on_fill: false,
        }
    }

    /// `data` in the colours these say, drawn `side` device pixels wide:
    /// in its greys ([`greyed`]), lightened ([`lightened`]) or as it is.
    /// `None` where the file cannot be read so.
    pub(crate) fn recoloured(self, data: IconData, side: u32) -> Option<IconData> {
        if self.gray {
            greyed(&data, side)
        } else if self.lightened {
            lightened(&data, side)
        } else {
            Some(data)
        }
    }
}

/// `data` in its greys, drawn `side` device pixels wide: the same document
/// behind a filter (`icons::gray_icon`), or, where that refuses an SVG, its
/// pixels at that size, each turned to its grey. `None` where the file
/// cannot be read, of which nothing is drawn in colour either.
pub(crate) fn greyed(data: &IconData, side: u32) -> Option<IconData> {
    use native_theme::icons::gray_icon;
    if let Ok(gray) = gray_icon(data) {
        return Some(gray);
    }
    let IconData::Svg(svg) = data else {
        return None;
    };
    gray_icon(&native_theme::rasterize::rasterize_svg(svg, side).ok()?).ok()
}

/// `data` lightened, drawn `side` device pixels wide: the same document
/// behind a filter (`icons::lightened_icon`), or, where that refuses an
/// SVG, its pixels at that size, each lightened. `None` where the file
/// cannot be read, of which nothing is drawn in colour either.
pub(crate) fn lightened(data: &IconData, side: u32) -> Option<IconData> {
    use native_theme::icons::lightened_icon;
    if let Ok(lightened) = lightened_icon(data) {
        return Some(lightened);
    }
    let IconData::Svg(svg) = data else {
        return None;
    };
    lightened_icon(&native_theme::rasterize::rasterize_svg(svg, side).ok()?).ok()
}

/// How [`WidgetIcon`] draws a name.
#[derive(Clone)]
enum Drawing {
    /// A mask of one colour, at this served path.
    Mask(SharedString),
    /// An image in its own colours.
    Image(Arc<RenderImage>),
    /// Nothing: the set has no icon for the name.
    Nothing,
}

impl Shared {
    /// The drawings, read through a poisoned lock: each write replaces whole
    /// entries.
    fn drawn(&self) -> std::sync::MutexGuard<'_, Drawn> {
        self.drawn.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Shared {
    /// The state as it stands. A poisoned lock is read through: its one write
    /// is an assignment, which leaves no half-written value.
    fn current(&self) -> Arc<State> {
        Arc::clone(&self.state.read().unwrap_or_else(PoisonError::into_inner))
    }

    /// Replaces the state.
    fn replace(&self, state: State) {
        *self.state.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(state);
    }
}

/// What the handle chooses its icons from.
#[derive(Clone, Debug)]
enum Choosing {
    /// The theme's icons, as last told.
    Following,
    /// The application's choice.
    Fixed(Box<ThemeIcons>),
    /// Nothing: switched off.
    Off,
}

/// The handle's state, immutable once built.
struct State {
    /// The theme's icons as last told, each mode told.
    told: Option<ThemeIcons>,
    choosing: Choosing,
    /// The essential icons' asset paths.
    floor: Vec<SharedString>,
    /// The key of the choice the state makes, resolved when the method made
    /// it; `None` while off, or following with nothing told.
    choice: Option<IconsKey>,
    cache: Cache,
    /// The last choice served.
    serving: Option<Serving>,
}

/// A choice of icons as the handle loads it: the set, and each mode's icon
/// theme, detected where none was told, with the colours of its style
/// sheets (`None` for a bundled set, which has none).
#[derive(Clone, Debug, PartialEq, Eq)]
struct IconsKey {
    set: IconSet,
    light: ModeKey,
    dark: ModeKey,
    light_colors: Option<IconColors>,
    dark_colors: Option<IconColors>,
}

/// One mode's icon theme in an [`IconsKey`].
#[derive(Clone, Debug, PartialEq, Eq)]
enum ModeKey {
    /// A set other than freedesktop's, which has no icon themes.
    NoIconTheme,
    /// The freedesktop icon theme, told or detected.
    Theme(String),
    /// Told the system's freedesktop icon theme, which could not be detected.
    DetectionFailed,
}

/// The tables loaded since the set last changed.
#[derive(Clone, Default)]
struct Cache {
    /// The set the tables belong to.
    set: Option<IconSet>,
    /// The tables by icon theme and colours: `(None, None)` for the one table
    /// of a set without icon themes.
    tables: HashMap<(Option<String>, Option<IconColors>), Arc<Table>>,
}

/// One icon theme's (or bundled set's) answers for the 108 names, and the
/// bytes of the icons it draws.
#[derive(Default)]
struct Table {
    /// The load's number, unique to the handle: part of every path the
    /// table serves, so gpui, which keeps a drawing by its path, draws a
    /// table loaded again or in other colours anew.
    id: usize,
    /// The set, the icon theme and the colours it was loaded from.
    set: Option<IconSet>,
    icon_theme: Option<String>,
    colors: Option<IconColors>,
    /// The icon theme's files when it was loaded
    /// ([`freedesktop_theme_stamp`]); empty for a bundled set.
    stamp: IconThemeStamp,
    /// By the `IconName`'s asset path.
    answers: HashMap<SharedString, Answer>,
    /// By the served path.
    bytes: HashMap<SharedString, Cow<'static, [u8]>>,
    /// The names the set has in several colours only: the resolver's
    /// answer is `Empty`, [`WidgetIcons::icon`] draws them as images.
    several: Vec<SharedString>,
}

/// A table's answer for a name.
enum Answer {
    /// The set's icon, at this served path.
    Draw(SharedString),
    /// The set has none: the empty icon.
    Empty,
    /// gpui-component's glyph is kept.
    NotMine,
}

/// A served choice: its key, and its tables with their findings, or `None`
/// for a set this connector does not serve.
#[derive(Clone)]
struct Serving {
    key: IconsKey,
    tables: Option<ServedTables>,
}

impl Serving {
    /// This serving with its tables judged again under `floor`, nothing
    /// loaded.
    fn judged(&self, floor: &[SharedString]) -> Serving {
        Serving {
            key: self.key.clone(),
            tables: self.tables.as_ref().map(|tables| {
                judge(
                    &self.key,
                    Arc::clone(&tables.light),
                    Arc::clone(&tables.dark),
                    floor,
                )
            }),
        }
    }

    /// The report of this serving, the set `fixed` or the theme's.
    fn report(&self, fixed: bool) -> WidgetIconsReport {
        match &self.tables {
            Some(tables) => WidgetIconsReport::Loaded(LoadedSet {
                set: self.key.set,
                fixed,
                light: tables.light_icons.clone(),
                dark: tables.dark_icons.clone(),
                unknown_essentials: tables.unknown_essentials.clone(),
            }),
            None => WidgetIconsReport::NotServed {
                set: self.key.set,
                fixed,
            },
        }
    }
}

/// The two tables of a served choice, and what [`judge`] found in them.
#[derive(Clone)]
struct ServedTables {
    light: Arc<Table>,
    dark: Arc<Table>,
    light_icons: ModeIcons,
    dark_icons: ModeIcons,
    unknown_essentials: Vec<SharedString>,
}

/// What [`serve`] gives: the new cache, the new serving, and the number of
/// tables it loaded.
struct Served {
    cache: Cache,
    serving: Serving,
    loaded: usize,
}

impl Table {
    /// The table of `set`, the freedesktop icon theme `icon_theme` under
    /// Freedesktop, its style sheets in `colors`, loaded as the handle's
    /// load `id`: each name's icon a mask carries, at its [`lookup_sizes`],
    /// a glyph for a display of two device pixels to one; `StarFill` under
    /// Lucide keeps gpui-component's glyph. A name the mask lookup finds nothing for is looked up again
    /// for any icon: found, the set has it in several colours only.
    fn load(
        set: IconSet,
        icon_theme: Option<&str>,
        colors: Option<IconColors>,
        id: usize,
    ) -> Table {
        let mut table = Table {
            id,
            set: Some(set),
            icon_theme: icon_theme.map(str::to_string),
            colors,
            stamp: if set == IconSet::Freedesktop {
                freedesktop_theme_stamp(icon_theme)
            } else {
                IconThemeStamp::default()
            },
            ..Table::default()
        };
        for icon in GPUI_ICON_NAMES {
            let path = icon.clone().path();
            let answer = if set == IconSet::Lucide && matches!(icon, IconName::StarFill) {
                Answer::NotMine
            } else {
                let look = |size: u32, usage| {
                    let size = loader_size(set, size, size.saturating_mul(2));
                    load_gpui_icon_with(icon.clone(), set, icon_theme, size, None, colors, usage)
                };
                let found = lookup_sizes(set, icon).iter().find_map(|&size| {
                    match look(size, IconUse::Mask)?.data {
                        IconData::Svg(bytes) => Some((size, bytes)),
                        _ => None,
                    }
                });
                match found {
                    Some((size, bytes)) => {
                        let served = served_path(id, set, icon_theme, size, &path);
                        table.bytes.insert(served.clone(), bytes);
                        Answer::Draw(served)
                    }
                    None => {
                        if look(WIDGET_ICON_SIZE, IconUse::Any).is_some() {
                            table.several.push(path.clone());
                        }
                        Answer::Empty
                    }
                }
            };
            table.answers.insert(path, answer);
        }
        table
    }

    /// A table that has no icon: every name `Empty`.
    fn empty() -> Table {
        Table {
            answers: GPUI_ICON_NAMES
                .iter()
                .map(|icon| (icon.clone().path(), Answer::Empty))
                .collect(),
            ..Table::default()
        }
    }
}

/// The path the asset source serves the icon of `set` (and of the freedesktop
/// icon theme `icon_theme`) for the `IconName` at `path`, as the handle's
/// load `id` looked it up at `size`: one path per load, set, icon theme,
/// size and name, all under `native-theme-gpui/`, which no upstream path
/// begins with.
fn served_path(
    id: usize,
    set: IconSet,
    icon_theme: Option<&str>,
    size: u32,
    path: &str,
) -> SharedString {
    served_path_at(id, set, icon_theme, &size.to_string(), path)
}

/// [`served_path`], its size named `at` (a size, or a size and the
/// selection's colours).
fn served_path_at(
    id: usize,
    set: IconSet,
    icon_theme: Option<&str>,
    at: &str,
    path: &str,
) -> SharedString {
    let file = path.strip_prefix("icons/").unwrap_or(path);
    match icon_theme {
        Some(theme) => format!("native-theme-gpui/{id}/{}/{theme}/{at}/{file}", set.name()),
        None => format!("native-theme-gpui/{id}/{}/{at}/{file}", set.name()),
    }
    .into()
}

/// An image source this crate made as a drawing: an image where it is one
/// gpui draws as it stands, else nothing.
fn image_of(source: Option<ImageSource>) -> Drawing {
    match source {
        Some(ImageSource::Render(image)) => Drawing::Image(image),
        _ => Drawing::Nothing,
    }
}

/// Whether `path` is the asset path of one of [`GPUI_ICON_NAMES`].
fn is_known(path: &SharedString) -> bool {
    GPUI_ICON_NAMES
        .iter()
        .any(|icon| icon.clone().path() == *path)
}

/// What `table` holds for the mode whose key is `mode`, under `floor`.
fn mode_icons(table: &Table, mode: &ModeKey, floor: &[SharedString]) -> ModeIcons {
    let mut icons = ModeIcons {
        icon_theme: match mode {
            ModeKey::Theme(theme) => Some(theme.clone()),
            ModeKey::NoIconTheme | ModeKey::DetectionFailed => None,
        },
        gave_nothing: true,
        missing_essentials: Vec::new(),
        missing: Vec::new(),
        kept: Vec::new(),
        several_colours: table.several.clone(),
    };
    for icon in GPUI_ICON_NAMES {
        let path = icon.clone().path();
        match table.answers.get(&path) {
            Some(Answer::Draw(_)) => icons.gave_nothing = false,
            Some(Answer::Empty) => icons.missing.push(path),
            Some(Answer::NotMine) => icons.kept.push(path),
            None => {}
        }
    }
    icons.missing_essentials = floor
        .iter()
        .filter(|path| matches!(table.answers.get(*path), Some(Answer::Empty)))
        .cloned()
        .collect();
    icons
}

/// The tables `light` and `dark` of `key`, judged under `floor`.
fn judge(
    key: &IconsKey,
    light: Arc<Table>,
    dark: Arc<Table>,
    floor: &[SharedString],
) -> ServedTables {
    ServedTables {
        light_icons: mode_icons(&light, &key.light, floor),
        dark_icons: mode_icons(&dark, &key.dark, floor),
        unknown_essentials: floor
            .iter()
            .filter(|path| !is_known(path))
            .cloned()
            .collect(),
        light,
        dark,
    }
}

/// Loads and judges the tables of `key`, reusing those `cache` holds for the
/// same set: a set other than `cache`'s empties it, and a set this connector
/// does not serve loads nothing. A freedesktop mode whose icon theme could not
/// be detected gets a table with no icon, and counts no load. The tables it
/// loads are the handle's loads `first`, `first + 1`.
fn serve(key: &IconsKey, floor: &[SharedString], cache: &Cache, first: usize) -> Served {
    let mut tables = if cache.set == Some(key.set) {
        cache.tables.clone()
    } else {
        HashMap::new()
    };
    let themed = key.set == IconSet::Freedesktop;
    let single = matches!(
        key.set,
        IconSet::Lucide | IconSet::Material | IconSet::SfSymbols | IconSet::SegoeFluent
    );
    if !themed && !single {
        return Served {
            cache: Cache {
                set: Some(key.set),
                tables,
            },
            serving: Serving {
                key: key.clone(),
                tables: None,
            },
            loaded: 0,
        };
    }
    let mut loaded: usize = 0;
    let mut table_of = |mode: &ModeKey, colors: Option<IconColors>| -> Arc<Table> {
        let icon_theme = match mode {
            _ if single => None,
            ModeKey::Theme(theme) => Some(theme.clone()),
            ModeKey::NoIconTheme | ModeKey::DetectionFailed => return Arc::new(Table::empty()),
        };
        let at = (icon_theme, colors);
        if let Some(table) = tables.get(&at) {
            return Arc::clone(table);
        }
        let id = first.saturating_add(loaded);
        let table = Arc::new(Table::load(key.set, at.0.as_deref(), colors, id));
        loaded = loaded.saturating_add(1);
        tables.insert(at, Arc::clone(&table));
        table
    };
    let light = table_of(&key.light, key.light_colors);
    let dark = table_of(&key.dark, key.dark_colors);
    Served {
        serving: Serving {
            key: key.clone(),
            tables: Some(judge(key, light, dark, floor)),
        },
        cache: Cache {
            set: Some(key.set),
            tables,
        },
        loaded,
    }
}

/// The tables `state` answers from: those of the choice, where serving holds
/// its key and the set is served; `None` while the handle answers nothing.
fn answering(state: &State) -> Option<&ServedTables> {
    if matches!(state.choosing, Choosing::Off) {
        return None;
    }
    let choice = state.choice.as_ref()?;
    let serving = state.serving.as_ref()?;
    if serving.key != *choice {
        return None;
    }
    serving
        .tables
        .as_ref()
        .filter(|tables| served(&tables.light_icons, &tables.dark_icons))
}

/// The answer of `state` for `path` in the dark mode or the light: the part
/// of [`WidgetIcons::lookup`] that reads the state.
fn answer(state: &State, path: &str, dark: bool) -> IconAnswer {
    let Some(tables) = answering(state) else {
        return IconAnswer::NotMine;
    };
    let table = if dark { &tables.dark } else { &tables.light };
    match table.answers.get(path) {
        Some(Answer::Draw(served)) => IconAnswer::Draw(served.clone()),
        Some(Answer::Empty) => IconAnswer::Empty(SharedString::new_static(EMPTY_PATH)),
        Some(Answer::NotMine) | None => IconAnswer::NotMine,
    }
}

/// Whether `before` and `after` answer every path alike: the same tables, or
/// none.
fn same_answers(before: &State, after: &State) -> bool {
    match (answering(before), answering(after)) {
        (None, None) => true,
        (Some(before), Some(after)) => {
            Arc::ptr_eq(&before.light, &after.light) && Arc::ptr_eq(&before.dark, &after.dark)
        }
        _ => false,
    }
}

/// The key of `icons`: a freedesktop mode told no icon theme takes the
/// system's, detected once here.
fn key_of(icons: &ThemeIcons) -> IconsKey {
    if icons.set != IconSet::Freedesktop {
        return IconsKey {
            set: icons.set,
            light: ModeKey::NoIconTheme,
            dark: ModeKey::NoIconTheme,
            light_colors: None,
            dark_colors: None,
        };
    }
    let mut detected: Option<ModeKey> = None;
    let mut mode = |told: &Option<Told>| match told.as_ref().and_then(|t| t.theme.as_ref()) {
        Some(theme) => ModeKey::Theme(theme.clone()),
        None => detected
            .get_or_insert_with(|| match native_theme::detect::system_icon_theme() {
                Ok(theme) => ModeKey::Theme(theme),
                Err(_) => ModeKey::DetectionFailed,
            })
            .clone(),
    };
    let colors = |told: &Option<Told>| told.as_ref().and_then(|t| t.colors);
    IconsKey {
        set: icons.set,
        light: mode(&icons.light),
        dark: mode(&icons.dark),
        light_colors: colors(&icons.light),
        dark_colors: colors(&icons.dark),
    }
}

/// Whether the colour mode the widgets are drawn in is dark: the connector's
/// mode where a `NativeTheme` is installed, else gpui-component's theme's;
/// `None` with neither.
fn is_dark(cx: &App) -> Option<bool> {
    match cx.try_global::<crate::NativeTheme>() {
        Some(native) => Some(native.is_dark(cx)),
        None => cx.try_global::<GpuiTheme>().map(GpuiTheme::is_dark),
    }
}

impl WidgetIcons {
    /// A handle following the theme's icons, told nothing yet, with
    /// [`ESSENTIAL_ICONS`] as its essentials; it loads nothing.
    #[must_use]
    pub fn new() -> Self {
        let state = State {
            told: None,
            choosing: Choosing::Following,
            floor: ESSENTIAL_ICONS.into_iter().map(IconNamed::path).collect(),
            choice: None,
            cache: Cache::default(),
            serving: None,
        };
        Self {
            shared: Arc::new(Shared {
                state: RwLock::new(Arc::new(state)),
                installed: AtomicBool::new(false),
                wrapped: AtomicBool::new(false),
                loads: AtomicUsize::new(0),
                drawn: Mutex::new(Drawn::default()),
            }),
        }
    }

    /// The application's asset source `inner`, wrapped so that it serves the
    /// handle's icons too, for `Application::with_assets`. Every other path
    /// goes to `inner`.
    #[must_use]
    pub fn assets<A: AssetSource>(&self, inner: A) -> WidgetIconAssets<A> {
        self.shared.wrapped.store(true, Ordering::SeqCst);
        WidgetIconAssets {
            inner,
            shared: Arc::clone(&self.shared),
        }
    }

    /// Installs the handle: gpui-component's icon resolver asks it for the
    /// path of every icon drawn from now on. It replaces a resolver and a
    /// handle installed before, and refreshes the windows. A handle that a
    /// later `install` replaced still reports its own state; only the
    /// installed one's resolver is asked.
    pub fn install(&self, cx: &mut App) {
        self.shared.installed.store(true, Ordering::SeqCst);
        cx.set_global(InstalledWidgetIcons(self.clone()));
        let handle = self.clone();
        gpui_component::set_icon_resolver(cx, move |path, cx| match handle.lookup(path, cx) {
            IconAnswer::Draw(path) | IconAnswer::Empty(path) => Some(path),
            IconAnswer::NotMine => None,
        });
        cx.refresh_windows();
    }

    /// Tells the handle the theme's icons. While it follows them, it loads
    /// the icons of the choice where it has not yet.
    pub fn set_theme_icons(&self, icons: impl Into<ThemeIcons>, cx: &mut App) {
        let before = self.shared.current();
        let icons = icons.into();
        let told = match &before.told {
            Some(told) => told.merged(&icons),
            None => icons.filled(),
        };
        match &before.choosing {
            Choosing::Following => self.choose(&before, Some(told), Choosing::Following, cx),
            Choosing::Fixed(_) | Choosing::Off => self.commit(
                &before,
                State {
                    told: Some(told),
                    choosing: before.choosing.clone(),
                    floor: before.floor.clone(),
                    choice: before.choice.clone(),
                    cache: before.cache.clone(),
                    serving: before.serving.clone(),
                },
                cx,
            ),
        }
    }

    /// Follows the theme's icons, as last told.
    pub fn follow_theme(&self, cx: &mut App) {
        let before = self.shared.current();
        if !matches!(before.choosing, Choosing::Following) {
            self.choose(&before, before.told.clone(), Choosing::Following, cx);
        }
    }

    /// Fixes the icons to `icons`, whatever the theme's; a mode `icons` does
    /// not give takes the mode it gives.
    pub fn fix(&self, icons: impl Into<ThemeIcons>, cx: &mut App) {
        let before = self.shared.current();
        let fixed = Choosing::Fixed(Box::new(icons.into().filled()));
        self.choose(&before, before.told.clone(), fixed, cx);
    }

    /// Switches the handle off: every widget draws gpui-component's glyphs.
    /// The icons loaded are kept for a later choice.
    pub fn switch_off(&self, cx: &mut App) {
        let before = self.shared.current();
        if matches!(before.choosing, Choosing::Off) {
            return;
        }
        self.commit(
            &before,
            State {
                told: before.told.clone(),
                choosing: Choosing::Off,
                floor: before.floor.clone(),
                choice: None,
                cache: before.cache.clone(),
                serving: before.serving.clone(),
            },
            cx,
        );
    }

    /// Replaces the essential icons ([`ESSENTIAL_ICONS`]): a set that lacks
    /// one of `icons` is not served. Nothing is loaded again.
    pub fn set_essentials(&self, icons: impl IntoIterator<Item = IconName>, cx: &mut App) {
        let before = self.shared.current();
        let floor: Vec<SharedString> = icons.into_iter().map(IconNamed::path).collect();
        let serving = before
            .serving
            .as_ref()
            .map(|serving| serving.judged(&floor));
        self.commit(
            &before,
            State {
                told: before.told.clone(),
                choosing: before.choosing.clone(),
                floor,
                choice: before.choice.clone(),
                cache: before.cache.clone(),
                serving,
            },
            cx,
        );
    }

    /// What the handle answers for the icon at `path`: the answer its
    /// resolver gives gpui-component. `NotMine` unless the handle is
    /// installed, its [`assets`](Self::assets) were called, it is not off, its
    /// choice is loaded and served, `path` is one of gpui-component's
    /// [`IconName`]s, and the colour mode is known.
    #[must_use]
    pub fn lookup(&self, path: &str, cx: &App) -> IconAnswer {
        if !self.shared.installed.load(Ordering::SeqCst)
            || !self.shared.wrapped.load(Ordering::SeqCst)
        {
            return IconAnswer::NotMine;
        }
        let Some(dark) = is_dark(cx) else {
            return IconAnswer::NotMine;
        };
        answer(&self.shared.current(), path, dark)
    }

    /// What the handle serves, and why it serves nothing where it does not.
    #[must_use]
    pub fn report(&self) -> WidgetIconsReport {
        if !self.shared.installed.load(Ordering::SeqCst) {
            return WidgetIconsReport::NotInstalled;
        }
        let state = self.shared.current();
        if matches!(state.choosing, Choosing::Off) {
            return WidgetIconsReport::Off;
        }
        if !self.shared.wrapped.load(Ordering::SeqCst) {
            return WidgetIconsReport::NoAssetSource;
        }
        let fixed = matches!(state.choosing, Choosing::Fixed(_));
        match (&state.choice, &state.serving) {
            (Some(_), Some(serving)) => serving.report(fixed),
            // A choice is always written together with a serving of its key,
            // so this arm covers only "not told".
            _ => WidgetIconsReport::NotTold,
        }
    }

    /// The drawing the theme has for `name` at `size`, an element of ours
    /// for an application's widgets (and the connector's): looked up at the
    /// logical size, an icon of several colours rasterized at the window's
    /// scale (`size` times the scale factor, rounded up), and a raster
    /// picture on a scaled display looked up once more at that device size.
    /// A name the theme draws in one colour is a mask in the element's
    /// [`text_color`](WidgetIcon::text_color), an SF Symbol or a Segoe Fluent
    /// glyph of the size's own pixels included; one whose one colour is its
    /// own ([`has_own_colour`](super::has_own_colour)), as Breeze's red trash
    /// can, which gpui-component's own widgets draw in theirs, and one it has
    /// in several colours only, which they draw empty, is an image in
    /// its own colours; one the set lacks draws nothing. Where no handle is
    /// installed, or the set is not served, it is gpui-component's own
    /// glyph. Each drawing is loaded on first use and kept until the handle
    /// loads its icons again.
    #[must_use]
    pub fn icon(name: IconName, size: Pixels) -> WidgetIcon {
        WidgetIcon {
            name,
            size,
            color: None,
            selected: false,
            own: OwnColours::default(),
        }
    }

    /// Loads the icons of the choice again, under the next load numbers, so
    /// that gpui, which keeps a drawing by its path and size, draws each
    /// anew, and refreshes the windows. [`apply`](crate::apply) calls it
    /// where the icon theme's files changed since its icons were loaded
    /// ([`freedesktop_theme_stamp`]).
    ///
    /// A reload sees the new bytes of an icon file the core's lookup knows;
    /// the core keeps the installed themes, the themes one inherits from,
    /// their icons and whether a theme follows the colour scheme for the
    /// process, so an icon added or removed, a changed `Inherits=` or
    /// `FollowsColorScheme` show only in a new process. The drawings of the
    /// earlier loads stay in gpui's atlas until gpui evicts them; the images
    /// [`icon`](Self::icon) made are handed to `App::drop_image`.
    pub fn reload(&self, cx: &mut App) {
        let before = self.shared.current();
        let Some(serving) = before.serving.as_ref() else {
            return;
        };
        let first = self.shared.loads.load(Ordering::SeqCst);
        let served = serve(&serving.key, &before.floor, &Cache::default(), first);
        self.shared.loads.fetch_add(served.loaded, Ordering::SeqCst);
        self.forget_drawings(cx);
        self.commit(
            &before,
            State {
                told: before.told.clone(),
                choosing: before.choosing.clone(),
                floor: before.floor.clone(),
                choice: before.choice.clone(),
                cache: served.cache,
                serving: Some(served.serving),
            },
            cx,
        );
    }

    /// Whether a freedesktop table served now was loaded from icon theme
    /// files that have changed since ([`freedesktop_theme_stamp`]).
    fn stale(&self) -> bool {
        let state = self.shared.current();
        let Some(tables) = state.serving.as_ref().and_then(|s| s.tables.as_ref()) else {
            return false;
        };
        [&tables.light, &tables.dark].iter().any(|table| {
            table.set == Some(IconSet::Freedesktop)
                && freedesktop_theme_stamp(table.icon_theme.as_deref()) != table.stamp
        })
    }

    /// Forgets the drawings [`icon`](Self::icon) loaded, handing its images
    /// to `App::drop_image`.
    fn forget_drawings(&self, cx: &mut App) {
        let images: Vec<Arc<RenderImage>> = {
            let mut drawn = self.shared.drawn();
            drawn.bytes.clear();
            drawn
                .drawings
                .drain()
                .filter_map(|(_, drawing)| match drawing {
                    Drawing::Image(image) => Some(image),
                    Drawing::Mask(_) | Drawing::Nothing => None,
                })
                .collect()
        };
        for image in images {
            cx.drop_image(image, None);
        }
    }

    /// How `icon` is drawn in `window`, loaded where it was not yet; `None`
    /// where the handle answers nothing for it (gpui-component's glyph).
    fn drawing(&self, icon: &WidgetIcon, window: &mut Window, cx: &mut App) -> Option<Drawing> {
        if !self.shared.installed.load(Ordering::SeqCst)
            || !self.shared.wrapped.load(Ordering::SeqCst)
        {
            return None;
        }
        let dark = is_dark(cx)?;
        let state = self.shared.current();
        let tables = answering(&state)?;
        let table = if dark { &tables.dark } else { &tables.light };
        let set = table.set?;
        let name = icon.name.clone().path();
        if matches!(table.answers.get(&name), Some(Answer::NotMine) | None) {
            return None;
        }
        let logical = f32::from(icon.size).ceil().max(1.0) as u32;
        let device = (f32::from(icon.size) * window.scale_factor())
            .ceil()
            .max(1.0) as u32;
        let key = DrawnKey {
            name: name.clone(),
            size: logical,
            device,
            table: table.id,
            selected: icon.selected,
            gray: icon.own.gray,
            lightened: icon.own.lightened,
            on_fill: icon.own.on_fill,
        };
        if let Some(drawing) = self.shared.drawn().drawings.get(&key) {
            return Some(drawing.clone());
        }
        let colors = table.colors.map(|colors| {
            if icon.selected {
                colors.selected()
            } else {
                colors
            }
        });
        let theme = table.icon_theme.as_deref();
        let look = |size: u32, usage| {
            let size = loader_size(set, size, device);
            load_gpui_icon_with(icon.name.clone(), set, theme, size, None, colors, usage)
        };
        let image = |data: IconData| {
            let data = icon.own.recoloured(data, device);
            image_of(data.and_then(|data| super::into_image_source(data, None, Some(device))))
        };
        let mut mask_bytes = None;
        let drawing = match look(logical, IconUse::Mask) {
            Some(GpuiIcon { data, .. }) if !icon.own.on_fill && super::has_own_colour(&data) => {
                image(data)
            }
            Some(GpuiIcon {
                data: IconData::Svg(bytes),
                ..
            }) => {
                // A glyph's pixels are of the window's scale.
                let size = match set {
                    IconSet::SegoeFluent => device,
                    _ => logical,
                };
                let at = if icon.selected {
                    format!("{size}-selected")
                } else {
                    size.to_string()
                };
                let served = served_path_at(table.id, set, theme, &at, &name);
                mask_bytes = Some((served.clone(), bytes));
                Drawing::Mask(served)
            }
            _ => match look(logical, IconUse::Any) {
                None => Drawing::Nothing,
                Some(GpuiIcon {
                    data: data @ IconData::Svg(_),
                    ..
                }) => image(data),
                Some(GpuiIcon { data, .. }) => {
                    let data = if device > logical {
                        match look(device, IconUse::Any) {
                            Some(found) => found.data,
                            None => data,
                        }
                    } else {
                        data
                    };
                    image(data)
                }
            },
        };
        // The drawings of tables no longer served go, with the bytes of
        // their masks; those of the served tables stay at every device size,
        // so windows at two scales keep each other's.
        let served = [tables.light.id, tables.dark.id];
        let replaced: Vec<Arc<RenderImage>> = {
            let mut guard = self.shared.drawn();
            let drawn = &mut *guard;
            let stale: Vec<DrawnKey> = drawn
                .drawings
                .keys()
                .filter(|other| !served.contains(&other.table))
                .cloned()
                .collect();
            let mut replaced = Vec::new();
            let mut freed = Vec::new();
            for other in &stale {
                match drawn.drawings.remove(other) {
                    Some(Drawing::Image(image)) => replaced.push(image),
                    Some(Drawing::Mask(path)) => freed.push(path),
                    Some(Drawing::Nothing) | None => {}
                }
            }
            let drawings = &drawn.drawings;
            drawn.bytes.retain(|path, _| {
                !freed.contains(path)
                    || drawings
                        .values()
                        .any(|drawing| matches!(drawing, Drawing::Mask(kept) if kept == path))
            });
            if let Some((served, bytes)) = mask_bytes {
                drawn.bytes.insert(served, bytes);
            }
            drawn.drawings.insert(key, drawing.clone());
            replaced
        };
        for image in replaced {
            cx.drop_image(image, Some(window));
        }
        Some(drawing)
    }

    /// Makes the choice `choosing` makes from `told`: loads and judges
    /// its icons unless serving holds its key already.
    fn choose(&self, before: &State, told: Option<ThemeIcons>, choosing: Choosing, cx: &mut App) {
        let icons = match &choosing {
            Choosing::Following => told.as_ref(),
            Choosing::Fixed(icons) => Some(&**icons),
            Choosing::Off => None,
        };
        let choice = icons.map(key_of);
        let (cache, serving) = match &choice {
            Some(key)
                if before
                    .serving
                    .as_ref()
                    .is_none_or(|serving| serving.key != *key) =>
            {
                let first = self.shared.loads.load(Ordering::SeqCst);
                let served = serve(key, &before.floor, &before.cache, first);
                self.shared.loads.fetch_add(served.loaded, Ordering::SeqCst);
                (served.cache, Some(served.serving))
            }
            _ => (before.cache.clone(), before.serving.clone()),
        };
        self.commit(
            before,
            State {
                told,
                choosing,
                floor: before.floor.clone(),
                choice,
                cache,
                serving,
            },
            cx,
        );
    }

    /// Replaces the state `before` with `after`, and refreshes the windows
    /// where what [`lookup`](Self::lookup) answers changed.
    fn commit(&self, before: &State, after: State, cx: &mut App) {
        let changed = !same_answers(before, &after);
        self.shared.replace(after);
        if changed {
            cx.refresh_windows();
        }
    }
}

impl Default for WidgetIcons {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for WidgetIcons {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WidgetIcons").field(&self.report()).finish()
    }
}

/// The installed handle, kept per `App`.
struct InstalledWidgetIcons(WidgetIcons);

impl Global for InstalledWidgetIcons {}

/// Tells the installed handle, where one is installed, the theme's icons,
/// and has it load them again where the icon theme's files changed since
/// it loaded them ([`WidgetIcons::reload`]).
pub(crate) fn tell_installed(icons: impl Into<ThemeIcons>, cx: &mut App) {
    let Some(handle) = cx
        .try_global::<InstalledWidgetIcons>()
        .map(|installed| installed.0.clone())
    else {
        return;
    };
    handle.set_theme_icons(icons, cx);
    if handle.stale() {
        handle.reload(cx);
    }
}

/// A gpui-component [`IconName`] drawn as the theme draws it, from
/// [`WidgetIcons::icon`].
#[derive(IntoElement)]
pub struct WidgetIcon {
    name: IconName,
    size: Pixels,
    color: Option<Hsla>,
    selected: bool,
    own: OwnColours,
}

impl WidgetIcon {
    /// How an icon in its own colours is drawn: in its greys, at an
    /// opacity.
    #[cfg(feature = "widgets")]
    pub(crate) fn own_colours(mut self, own: OwnColours) -> Self {
        self.own = own;
        self
    }

    /// The colour a mask of one colour is drawn in; by default the window's
    /// text colour, as gpui-component's `Icon`. An icon of several colours,
    /// or of one that is its own, keeps its own, the second but
    /// [`on_fill`](Self::on_fill).
    #[must_use]
    pub fn text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Whether the icon stands on a coloured fill, as a destructive button's
    /// does: a name whose one colour is its own is then drawn in the
    /// element's [`text_color`](Self::text_color), which is that fill's, as
    /// its own may be the fill itself (Breeze's red trash can on a red
    /// button). One of several colours keeps them.
    #[must_use]
    pub fn on_fill(mut self, on_fill: bool) -> Self {
        self.own.on_fill = on_fill;
        self
    }

    /// Whether the icon stands on a selected row: an icon whose style sheet
    /// the theme colours is loaded with the selection's colours
    /// ([`IconColors::selected`]).
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl RenderOnce for WidgetIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = cx
            .try_global::<InstalledWidgetIcons>()
            .map(|installed| installed.0.clone());
        let drawing = handle.and_then(|handle| handle.drawing(&self, window, cx));
        let color = self.color.unwrap_or_else(|| window.text_style().color);
        match drawing {
            None => {
                let icon = gpui_component::Icon::new(self.name)
                    .size(self.size)
                    .flex_shrink_0();
                match self.color {
                    Some(color) => icon.text_color(color).into_any_element(),
                    None => icon.into_any_element(),
                }
            }
            Some(Drawing::Mask(path)) => svg()
                .path(path)
                .size(self.size)
                .flex_shrink_0()
                .text_color(color)
                .into_any_element(),
            Some(Drawing::Image(image)) => {
                let image = img(ImageSource::Render(image))
                    .size(self.size)
                    .flex_shrink_0();
                match self.own.opacity {
                    Some(opacity) => image.opacity(opacity).into_any_element(),
                    None => image.into_any_element(),
                }
            }
            Some(Drawing::Nothing) => div().size(self.size).flex_shrink_0().into_any_element(),
        }
    }
}

/// An application's asset source that serves a [`WidgetIcons`] handle's icons
/// too, from [`WidgetIcons::assets`].
pub struct WidgetIconAssets<A> {
    inner: A,
    shared: SharedState,
}

impl<A: AssetSource> AssetSource for WidgetIconAssets<A> {
    /// The empty icon's path: the empty SVG. A path of the current serving:
    /// its icon. Any other path: the application's asset source's answer.
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if path == EMPTY_PATH {
            return Ok(Some(Cow::Borrowed(EMPTY_SVG)));
        }
        let state = self.shared.current();
        let served = state
            .serving
            .as_ref()
            .and_then(|serving| serving.tables.as_ref())
            .and_then(|tables| {
                tables
                    .light
                    .bytes
                    .get(path)
                    .or_else(|| tables.dark.bytes.get(path))
            })
            .cloned()
            .or_else(|| self.shared.drawn().bytes.get(path).cloned());
        match served {
            Some(bytes) => Ok(Some(bytes)),
            None => self.inner.load(path),
        }
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        self.inner.list(path)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    #[cfg(any(feature = "lucide-icons", feature = "material-icons"))]
    use gpui::TestAppContext;

    /// The asset paths of `names`.
    fn paths(names: &[IconName]) -> Vec<SharedString> {
        names.iter().cloned().map(IconNamed::path).collect()
    }

    /// The handle's loads so far.
    #[cfg(feature = "lucide-icons")]
    fn loads(icons: &WidgetIcons) -> usize {
        icons.shared.loads.load(Ordering::SeqCst)
    }

    /// gpui-component initialised, and a handle wrapped and installed.
    #[cfg(any(feature = "lucide-icons", feature = "material-icons"))]
    fn installed(cx: &mut App) -> (WidgetIcons, WidgetIconAssets<()>) {
        gpui_kit::init(cx);
        let icons = WidgetIcons::new();
        let assets = icons.assets(());
        icons.install(cx);
        (icons, assets)
    }

    /// What gpui-component draws for `path`.
    #[cfg(any(
        feature = "lucide-icons",
        feature = "material-icons",
        all(target_os = "linux", feature = "system-icons")
    ))]
    fn resolved(path: &SharedString, cx: &App) -> SharedString {
        gpui_component::resolve_icon_path(path.clone(), cx)
    }

    /// The set the report says is served, and whether it was fixed.
    #[cfg(any(feature = "lucide-icons", feature = "material-icons"))]
    fn serving(icons: &WidgetIcons) -> Option<(IconSet, bool)> {
        match icons.report() {
            WidgetIconsReport::Loaded(set) if set.served() => Some((set.set, set.fixed)),
            _ => None,
        }
    }

    /// Whether every one of the 108 paths is `NotMine` and resolves to
    /// itself.
    #[cfg(any(feature = "lucide-icons", feature = "material-icons"))]
    fn nothing_served(icons: &WidgetIcons, cx: &App) -> bool {
        paths(GPUI_ICON_NAMES).iter().all(|path| {
            icons.lookup(path, cx) == IconAnswer::NotMine && resolved(path, cx) == *path
        })
    }

    #[test]
    fn the_library_list_is_every_icon_name() {
        assert_eq!(
            paths(GPUI_ICON_NAMES),
            paths(super::super::tests::ALL_ICON_NAMES)
        );
    }

    /// A name drawn at scale 1, at 2 and at 1 again keeps both drawings, as
    /// two windows at those scales do; a table no longer served gives up
    /// its drawings and its masks' bytes (the G11 G10 review, item 4).
    #[cfg(all(feature = "lucide-icons", feature = "material-icons"))]
    #[gpui::test]
    fn drawings_stay_per_scale_and_go_with_their_table(cx: &mut TestAppContext) {
        let (icons, _assets) = cx.update(installed);
        cx.update(|cx| icons.set_theme_icons(ThemeIcons::new(IconSet::Lucide, None, None), cx));
        let window = cx.add_empty_window();
        let draw = |window: &mut gpui::VisualTestContext, scale: f32| {
            window.simulate_scale_factor_change(scale);
            window.update(|window, cx| {
                icons.drawing(
                    &WidgetIcons::icon(IconName::Check, gpui::px(16.)),
                    window,
                    cx,
                )
            })
        };
        let first = draw(window, 1.0);
        assert!(matches!(first, Some(Drawing::Mask(_))), "Lucide's mask");
        assert!(draw(window, 2.0).is_some(), "at 2");
        let again = draw(window, 1.0);
        assert!(
            matches!((&first, &again), (Some(Drawing::Mask(a)), Some(Drawing::Mask(b))) if a == b),
            "the same drawing at 1"
        );
        assert_eq!(icons.shared.drawn().drawings.len(), 2, "both scales kept");
        window.update(|_, cx| {
            icons.set_theme_icons(ThemeIcons::new(IconSet::Material, None, None), cx)
        });
        assert!(draw(window, 1.0).is_some(), "Material's");
        let drawn = icons.shared.drawn();
        assert_eq!(drawn.drawings.len(), 1, "Lucide's drawings gone");
        assert!(
            drawn.bytes.keys().all(|path| !path.contains("/lucide/")),
            "Lucide's mask bytes freed: {:?}",
            drawn.bytes.keys().collect::<Vec<_>>()
        );
    }

    #[cfg(feature = "lucide-icons")]
    #[gpui::test]
    fn a_path_outside_the_108_is_not_mine(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let (icons, _assets) = installed(cx);
            icons.set_theme_icons(ThemeIcons::new(IconSet::Lucide, None, None), cx);
            assert_eq!(serving(&icons), Some((IconSet::Lucide, false)));
            let outside = SharedString::from("icons/no-such.svg");
            assert_eq!(resolved(&outside, cx), outside);
            assert_eq!(icons.lookup(&outside, cx), IconAnswer::NotMine);
        });
    }

    #[cfg(feature = "lucide-icons")]
    #[gpui::test]
    fn without_its_asset_source_the_handle_serves_nothing(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let icons = WidgetIcons::new();
            icons.install(cx);
            icons.set_theme_icons(ThemeIcons::new(IconSet::Lucide, None, None), cx);
            assert!(nothing_served(&icons, cx));
            assert_eq!(icons.report(), WidgetIconsReport::NoAssetSource);
            let _assets = icons.assets(());
            assert_eq!(serving(&icons), Some((IconSet::Lucide, false)));
            assert_eq!(
                icons.lookup("icons/check.svg", cx),
                IconAnswer::Draw("native-theme-gpui/0/lucide/16/check.svg".into())
            );
        });
    }

    #[cfg(feature = "lucide-icons")]
    #[gpui::test]
    fn lucide_is_served_and_star_fill_kept(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let (icons, assets) = installed(cx);
            icons.set_theme_icons(ThemeIcons::new(IconSet::Lucide, None, None), cx);
            let star_fill = IconName::StarFill.path();
            let mut drawn = 0;
            for icon in GPUI_ICON_NAMES {
                let path = icon.clone().path();
                if path == star_fill {
                    assert_eq!(resolved(&path, cx), path, "StarFill keeps upstream's");
                    continue;
                }
                let file = path.strip_prefix("icons/").unwrap();
                let served = SharedString::from(format!("native-theme-gpui/0/lucide/16/{file}"));
                assert_eq!(resolved(&path, cx), served, "{path}");
                let name = super::super::lucide_name_for_gpui_icon(icon.clone()).unwrap();
                let Some(IconData::Svg(bytes)) =
                    native_theme::icons::LucideLoader::new(name).load()
                else {
                    panic!("Lucide's {name} is an SVG");
                };
                assert_eq!(assets.load(&served).ok().flatten(), Some(bytes), "{path}");
                drawn += 1;
            }
            assert_eq!(drawn, 107);
            assert_eq!(
                assets.load(EMPTY_PATH).ok().flatten(),
                Some(Cow::Borrowed(EMPTY_SVG))
            );
            let WidgetIconsReport::Loaded(set) = icons.report() else {
                panic!("Lucide is loaded: {:?}", icons.report());
            };
            assert!(set.served());
            for mode in [&set.light, &set.dark] {
                assert_eq!(mode.kept, vec![star_fill.clone()]);
                assert!(mode.missing.is_empty(), "{:?}", mode.missing);
            }
        });
    }

    /// The wrapper around gpui-kit's `Assets`, which errs on a path it lacks
    /// where `()` answers `Ok(None)`: the empty path is the empty SVG, a served
    /// path the set's icon, and every other path and every list the inner
    /// source's.
    #[cfg(feature = "lucide-icons")]
    #[gpui::test]
    fn the_asset_source_answers_only_its_own_paths(cx: &mut TestAppContext) {
        use gpui_kit::assets::Assets;
        /// A load's answer, its error as text.
        fn text(
            loaded: gpui::Result<Option<Cow<'static, [u8]>>>,
        ) -> Result<Option<Cow<'static, [u8]>>, String> {
            loaded.map_err(|error| error.to_string())
        }
        cx.update(|cx| {
            gpui_kit::init(cx);
            let icons = WidgetIcons::new();
            let assets = icons.assets(Assets);
            icons.install(cx);
            icons.set_theme_icons(ThemeIcons::new(IconSet::Lucide, None, None), cx);
            assert_eq!(serving(&icons), Some((IconSet::Lucide, false)));
            assert_eq!(
                text(assets.load(EMPTY_PATH)),
                Ok(Some(Cow::Borrowed(EMPTY_SVG)))
            );
            let upstream = "icons/check.svg";
            let inner = text(Assets.load(upstream));
            assert!(matches!(inner, Ok(Some(_))), "{inner:?}");
            assert_eq!(text(assets.load(upstream)), inner);
            let lucide = native_theme::icons::LucideLoader::new("check").load();
            assert!(matches!(lucide, Some(IconData::Svg(_))), "{lucide:?}");
            assert_eq!(
                assets
                    .load("native-theme-gpui/0/lucide/16/check.svg")
                    .ok()
                    .flatten()
                    .map(IconData::Svg),
                lucide
            );
            let unserved = "native-theme-gpui/0/material/16/check.svg";
            let inner = text(Assets.load(unserved));
            assert!(inner.is_err(), "{inner:?}");
            assert_eq!(text(assets.load(unserved)), inner);
            let listed = assets.list("icons/").map_err(|error| error.to_string());
            assert_eq!(
                listed,
                Assets.list("icons/").map_err(|error| error.to_string())
            );
            assert!(listed.is_ok_and(|listed| !listed.is_empty()));
        });
    }

    #[cfg(feature = "material-icons")]
    #[gpui::test]
    fn material_draws_star_off_empty(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let (icons, _assets) = installed(cx);
            icons.set_theme_icons(ThemeIcons::new(IconSet::Material, None, None), cx);
            let star_off = SharedString::from("icons/star-off.svg");
            assert_eq!(
                icons.lookup(&star_off, cx),
                IconAnswer::Empty(EMPTY_PATH.into())
            );
            assert_eq!(resolved(&star_off, cx), EMPTY_PATH);
            let WidgetIconsReport::Loaded(set) = icons.report() else {
                panic!("Material is loaded: {:?}", icons.report());
            };
            assert!(set.served());
            for mode in [&set.light, &set.dark] {
                assert_eq!(mode.missing, vec![SharedString::from("icons/star-off.svg")]);
            }
        });
    }

    #[cfg(all(feature = "lucide-icons", feature = "material-icons"))]
    #[gpui::test]
    fn the_three_states(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let (icons, _assets) = installed(cx);
            let lucide = ThemeIcons::new(IconSet::Lucide, None, None);
            let material = ThemeIcons::new(IconSet::Material, None, None);
            let start = loads(&icons);
            icons.set_theme_icons(lucide.clone(), cx);
            assert_eq!(serving(&icons), Some((IconSet::Lucide, false)));
            assert_eq!(loads(&icons), start + 1, "told Lucide");
            icons.fix(material, cx);
            assert_eq!(serving(&icons), Some((IconSet::Material, true)));
            assert_eq!(loads(&icons), start + 2, "fixed to Material");
            icons.set_theme_icons(lucide, cx);
            assert_eq!(serving(&icons), Some((IconSet::Material, true)));
            assert_eq!(loads(&icons), start + 2, "told Lucide while fixed");
            icons.follow_theme(cx);
            assert_eq!(serving(&icons), Some((IconSet::Lucide, false)));
            assert_eq!(
                loads(&icons),
                start + 3,
                "following again: Material's choice dropped Lucide's table"
            );
            icons.switch_off(cx);
            assert!(nothing_served(&icons, cx));
            assert_eq!(icons.report(), WidgetIconsReport::Off);
            assert_eq!(loads(&icons), start + 3, "switched off");
            icons.follow_theme(cx);
            assert_eq!(serving(&icons), Some((IconSet::Lucide, false)));
            assert_eq!(loads(&icons), start + 3, "serving still held Lucide's key");
        });
    }

    #[cfg(feature = "material-icons")]
    #[gpui::test]
    fn a_choice_with_nothing_told_serves_nothing(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let (icons, _assets) = installed(cx);
            icons.fix(ThemeIcons::new(IconSet::Material, None, None), cx);
            assert_eq!(serving(&icons), Some((IconSet::Material, true)));
            icons.follow_theme(cx);
            assert!(nothing_served(&icons, cx));
            assert_eq!(icons.report(), WidgetIconsReport::NotTold);
        });
    }

    /// A system's own set gives nothing on another system: it is looked up,
    /// found empty and not served.
    #[cfg(all(
        feature = "lucide-icons",
        not(any(target_os = "macos", target_os = "windows"))
    ))]
    #[gpui::test]
    fn sf_symbols_and_segoe_fluent_give_nothing_on_another_system(cx: &mut TestAppContext) {
        let gave_nothing = |icons: &WidgetIcons, set: IconSet, fixed: bool| match icons.report() {
            WidgetIconsReport::Loaded(loaded) => {
                loaded.set == set
                    && loaded.fixed == fixed
                    && loaded.light.gave_nothing
                    && loaded.dark.gave_nothing
            }
            _ => false,
        };
        cx.update(|cx| {
            let (icons, _assets) = installed(cx);
            let lucide = ThemeIcons::new(IconSet::Lucide, None, None);
            icons.set_theme_icons(lucide.clone(), cx);
            assert_eq!(serving(&icons), Some((IconSet::Lucide, false)));
            icons.set_theme_icons(ThemeIcons::new(IconSet::SfSymbols, None, None), cx);
            assert!(nothing_served(&icons, cx));
            assert!(gave_nothing(&icons, IconSet::SfSymbols, false));
            let before = loads(&icons);
            icons.set_theme_icons(lucide.clone(), cx);
            assert_eq!(serving(&icons), Some((IconSet::Lucide, false)));
            assert_eq!(loads(&icons), before + 1, "SF Symbols emptied the cache");
            icons.fix(ThemeIcons::new(IconSet::SegoeFluent, None, None), cx);
            assert!(nothing_served(&icons, cx));
            assert!(gave_nothing(&icons, IconSet::SegoeFluent, true));
            let before = loads(&icons);
            icons.fix(lucide, cx);
            assert_eq!(serving(&icons), Some((IconSet::Lucide, true)));
            assert_eq!(loads(&icons), before + 1, "Segoe Fluent emptied the cache");
        });
    }

    /// The system's own set is served to gpui-component's widgets, each name
    /// but those its table leaves out drawn (backlog 4250, 4911, 5272):
    /// before, they kept gpui-component's Lucide glyphs on macOS and Windows.
    #[cfg(all(
        feature = "lucide-icons",
        feature = "system-icons",
        any(target_os = "macos", target_os = "windows")
    ))]
    #[gpui::test]
    fn the_systems_own_set_is_served(cx: &mut TestAppContext) {
        #[cfg(target_os = "macos")]
        let (set, name_of): (_, fn(IconName) -> Option<&'static str>) = (
            IconSet::SfSymbols,
            super::super::sf_symbols_name_for_gpui_icon,
        );
        #[cfg(target_os = "windows")]
        let (set, name_of): (_, fn(IconName) -> Option<&'static str>) = (
            IconSet::SegoeFluent,
            super::super::segoe_fluent_name_for_gpui_icon,
        );
        cx.update(|cx| {
            let (icons, assets) = installed(cx);
            icons.set_theme_icons(ThemeIcons::new(set, None, None), cx);
            assert_eq!(serving(&icons), Some((set, false)), "{:?}", icons.report());
            for icon in GPUI_ICON_NAMES {
                let path = icon.clone().path();
                match icons.lookup(&path, cx) {
                    IconAnswer::Draw(served) => {
                        assert!(name_of(icon.clone()).is_some(), "{path}");
                        assert!(
                            assets.load(&served).is_ok_and(|svg| svg.is_some()),
                            "{path}"
                        );
                    }
                    answer => {
                        assert_eq!(answer, IconAnswer::Empty(EMPTY_PATH.into()), "{path}");
                        assert!(name_of(icon.clone()).is_none(), "{path}");
                    }
                }
            }
        });
    }

    /// Pixels are asked for at the size gpui's mask is drawn at, twice the
    /// device pixels; a bundled drawing has no size.
    #[test]
    fn each_set_is_asked_for_its_own_measure() {
        assert_eq!(loader_size(IconSet::Freedesktop, 16, 24), Some(16));
        assert_eq!(loader_size(IconSet::SfSymbols, 16, 24), Some(32));
        assert_eq!(loader_size(IconSet::SegoeFluent, 16, 24), Some(48));
        assert_eq!(loader_size(IconSet::Lucide, 16, 24), None);
        assert_eq!(loader_size(IconSet::Material, 16, 24), None);
    }

    #[test]
    fn told_one_mode_keeps_the_other_while_the_set_stays() {
        let breeze = ThemeIcons::new(IconSet::Freedesktop, Some("breeze"), Some("breeze-dark"));
        let told = ThemeIcons::for_mode(IconSet::Freedesktop, Scheme::Light, Some("a"));
        assert_eq!(
            breeze.merged(&told),
            ThemeIcons::new(IconSet::Freedesktop, Some("a"), Some("breeze-dark"))
        );
        let lucide = ThemeIcons::for_mode(IconSet::Lucide, Scheme::Light, None);
        let told = ThemeIcons::for_mode(IconSet::Freedesktop, Scheme::Dark, Some("b"));
        assert_eq!(
            breeze.merged(&lucide).merged(&told),
            ThemeIcons::new(IconSet::Freedesktop, Some("b"), Some("b"))
        );
    }

    /// A 0.8.0 theme tells the handle its set and its scheme's icon theme, on
    /// the presets the connector parity covered, light and dark: KDE Breeze's
    /// `breeze` and `breeze-dark`, Adwaita's `Adwaita` and Windows 11's
    /// `segoe-fluent` in both.
    #[test]
    /// A theme tells its set, its scheme's icon theme and its roles'
    /// colours (493).
    fn a_next_theme_tells_its_set_and_its_schemes_icon_theme() {
        use native_theme::{Preset, Theme, ThemeContext};
        for (preset, set, light, dark) in [
            (
                Preset::KdeBreeze,
                IconSet::Freedesktop,
                "breeze",
                "breeze-dark",
            ),
            (Preset::Adwaita, IconSet::Freedesktop, "Adwaita", "Adwaita"),
            (
                Preset::Windows11,
                IconSet::SegoeFluent,
                "segoe-fluent",
                "segoe-fluent",
            ),
        ] {
            for (mode, ctx, theme) in [
                (Scheme::Light, ThemeContext::light(), light),
                (Scheme::Dark, ThemeContext::dark(), dark),
            ] {
                let r = Theme::preset(preset).resolve(&ctx);
                assert_eq!(
                    ThemeIcons::from(&r),
                    ThemeIcons::told(
                        set,
                        mode,
                        Told {
                            theme: Some(theme.to_string()),
                            colors: Some(IconColors::from_theme(&r)),
                        }
                    ),
                    "{preset:?} {mode:?}"
                );
            }
        }
    }

    #[cfg(feature = "lucide-icons")]
    #[gpui::test]
    fn the_same_set_loads_once(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let (icons, _assets) = installed(cx);
            let start = loads(&icons);
            icons.set_theme_icons(ThemeIcons::new(IconSet::Lucide, None, None), cx);
            icons.set_theme_icons(ThemeIcons::new(IconSet::Lucide, None, None), cx);
            assert_eq!(loads(&icons), start + 1);
        });
    }

    /// The floor's names outside the 108 are listed in `unknown_essentials`,
    /// not judged. No `IconName` outside the 108 exists to give the handle
    /// (gpui-component 1.2.0), so the handle is given all 108 and lists none;
    /// a variant upstream adds, given as an essential, shows there. The same
    /// rule, given a path outside the 108, lists it.
    #[cfg(feature = "lucide-icons")]
    #[gpui::test]
    fn a_floor_name_outside_the_tables_is_listed(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let (icons, _assets) = installed(cx);
            icons.set_theme_icons(ThemeIcons::new(IconSet::Lucide, None, None), cx);
            icons.set_essentials(GPUI_ICON_NAMES.iter().cloned(), cx);
            let WidgetIconsReport::Loaded(set) = icons.report() else {
                panic!("Lucide is loaded: {:?}", icons.report());
            };
            assert!(set.unknown_essentials.is_empty());
            assert!(set.served(), "every name judged, StarFill kept");
        });
        let key = IconsKey {
            set: IconSet::Lucide,
            light: ModeKey::NoIconTheme,
            dark: ModeKey::NoIconTheme,
            light_colors: None,
            dark_colors: None,
        };
        let newer = SharedString::from("icons/newer.svg");
        let served = serve(&key, std::slice::from_ref(&newer), &Cache::default(), 0);
        let tables = served.serving.tables.expect("Lucide is loaded");
        assert_eq!(tables.unknown_essentials, vec![newer]);
    }

    #[cfg(feature = "lucide-icons")]
    #[gpui::test]
    fn a_handle_never_installed_says_so(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let icons = WidgetIcons::new();
            let _assets = icons.assets(());
            icons.set_theme_icons(ThemeIcons::new(IconSet::Lucide, None, None), cx);
            assert_eq!(icons.report(), WidgetIconsReport::NotInstalled);
            assert_eq!(icons.lookup("icons/check.svg", cx), IconAnswer::NotMine);
        });
    }

    /// The tables and findings of a serving that loaded, under `served`.
    fn loaded(served: &Served) -> Result<&ServedTables, &'static str> {
        served
            .serving
            .tables
            .as_ref()
            .ok_or("the set was not loaded")
    }

    /// The essential icons' asset paths.
    fn essentials() -> Vec<SharedString> {
        paths(&ESSENTIAL_ICONS)
    }

    #[test]
    fn a_mode_whose_detection_failed_gives_nothing() -> Result<(), Box<dyn std::error::Error>> {
        let key = IconsKey {
            set: IconSet::Freedesktop,
            light: ModeKey::Theme("light-a".into()),
            dark: ModeKey::DetectionFailed,
            light_colors: None,
            dark_colors: None,
        };
        let served = serve(&key, &essentials(), &Cache::default(), 0);
        assert_eq!(served.loaded, 1, "light-a's table, not the failed mode's");
        let tables = loaded(&served)?;
        let all = paths(GPUI_ICON_NAMES);
        assert!(tables.light_icons.gave_nothing);
        assert_eq!(tables.light_icons.icon_theme.as_deref(), Some("light-a"));
        assert!(tables.dark_icons.gave_nothing);
        assert_eq!(tables.dark_icons.icon_theme, None);
        assert_eq!(tables.dark_icons.missing, all);
        assert_eq!(tables.dark_icons.missing_essentials, essentials());
        assert!(!served_tables(tables));
        let key = IconsKey {
            set: IconSet::Freedesktop,
            light: ModeKey::DetectionFailed,
            dark: ModeKey::DetectionFailed,
            light_colors: None,
            dark_colors: None,
        };
        let served = serve(&key, &essentials(), &Cache::default(), 0);
        assert_eq!(served.loaded, 0);
        let tables = loaded(&served)?;
        assert!(tables.light_icons.gave_nothing && tables.dark_icons.gave_nothing);
        assert_eq!(tables.dark_icons.missing, all);
        assert_eq!(tables.dark_icons.missing_essentials, essentials());
        assert!(!served_tables(tables));
        Ok(())
    }

    /// Whether `tables` are served.
    fn served_tables(tables: &ServedTables) -> bool {
        served(&tables.light_icons, &tables.dark_icons)
    }

    /// The freedesktop fixtures: icon themes in a child process
    /// ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    mod freedesktop {
        use super::*;
        use crate::icon_fixture::Child;
        use gpui::TestAppContext;
        use gpui_component::theme::ThemeMode as GpuiThemeMode;

        /// The first freedesktop name of each essential icon (`Close` is
        /// `tab-close`, then `window-close`).
        const ESSENTIAL_FILES: [&str; 8] = [
            "window-close",
            "window-minimize",
            "window-maximize",
            "window-restore",
            "go-down",
            "dialog-ok",
            "list-remove",
            "list-add",
        ];

        /// A one-colour icon that names its theme and file.
        fn svg(theme: &str, file: &str) -> String {
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><title>{theme}/{file}</title><path d="M2 2h12v12H2z"/></svg>"#
            )
        }

        /// Writes the theme `name` with the essential icons, `except` those
        /// left out.
        fn write_essentials(
            icons: &std::path::Path,
            name: &str,
            except: &[&str],
        ) -> std::io::Result<()> {
            let svgs: Vec<(&str, String)> = ESSENTIAL_FILES
                .iter()
                .filter(|file| !except.contains(file))
                .map(|&file| (file, svg(name, file)))
                .collect();
            let files: Vec<(&str, &str)> = svgs
                .iter()
                .map(|(file, svg)| (*file, svg.as_str()))
                .collect();
            crate::icon_fixture::write_scalable_theme(icons, name, &files)
        }

        /// A state that follows `key`'s icons and serves `served`.
        fn serving_state(key: &IconsKey, served: Served, floor: Vec<SharedString>) -> State {
            State {
                told: None,
                choosing: Choosing::Following,
                floor,
                choice: Some(key.clone()),
                cache: served.cache,
                serving: Some(served.serving),
            }
        }

        /// The key of the freedesktop icon themes `light` and `dark`.
        fn key(light: &str, dark: &str) -> IconsKey {
            IconsKey {
                set: IconSet::Freedesktop,
                light: ModeKey::Theme(light.into()),
                dark: ModeKey::Theme(dark.into()),
                light_colors: None,
                dark_colors: None,
            }
        }

        #[test]
        fn a_set_without_an_essential_is_not_served() -> Result<(), Box<dyn std::error::Error>> {
            const NAME: &str =
                "icons::widget::tests::freedesktop::a_set_without_an_essential_is_not_served";
            if crate::icon_fixture::in_child() {
                let key = key("no-plus", "no-plus");
                let served = serve(&key, &essentials(), &Cache::default(), 0);
                let plus = SharedString::from("icons/plus.svg");
                let tables = loaded(&served)?;
                for mode in [&tables.light_icons, &tables.dark_icons] {
                    assert_eq!(mode.missing_essentials, vec![plus.clone()]);
                    assert!(mode.missing.contains(&plus));
                }
                let state = serving_state(&key, served, essentials());
                for path in paths(GPUI_ICON_NAMES) {
                    for dark in [false, true] {
                        assert_eq!(answer(&state, &path, dark), IconAnswer::NotMine, "{path}");
                    }
                }
                return Ok(());
            }
            crate::icon_fixture::run(NAME, Child::kde("no-plus"), |icons| {
                write_essentials(icons, "no-plus", &["list-add"])
            })?;
            Ok(())
        }

        #[test]
        fn an_empty_floor_serves_what_the_set_gives() -> Result<(), Box<dyn std::error::Error>> {
            const NAME: &str =
                "icons::widget::tests::freedesktop::an_empty_floor_serves_what_the_set_gives";
            if crate::icon_fixture::in_child() {
                let key = key("no-plus", "no-plus");
                let mut served = serve(&key, &essentials(), &Cache::default(), 0);
                assert!(!served_tables(loaded(&served)?));
                served.serving = served.serving.judged(&[]);
                assert!(served_tables(loaded(&served)?));
                let state = serving_state(&key, served, Vec::new());
                assert_eq!(
                    answer(&state, "icons/plus.svg", false),
                    IconAnswer::Empty(EMPTY_PATH.into())
                );
                assert_eq!(
                    answer(&state, "icons/minus.svg", false),
                    IconAnswer::Draw("native-theme-gpui/0/freedesktop/no-plus/16/minus.svg".into())
                );
                return Ok(());
            }
            crate::icon_fixture::run(NAME, Child::kde("no-plus"), |icons| {
                write_essentials(icons, "no-plus", &["list-add"])
            })?;
            Ok(())
        }

        #[test]
        fn a_set_that_gives_nothing_is_not_served() -> Result<(), Box<dyn std::error::Error>> {
            const NAME: &str =
                "icons::widget::tests::freedesktop::a_set_that_gives_nothing_is_not_served";
            if crate::icon_fixture::in_child() {
                let served = serve(
                    &key("not-installed", "not-installed"),
                    &essentials(),
                    &Cache::default(),
                    0,
                );
                let tables = loaded(&served)?;
                assert!(tables.light_icons.gave_nothing && tables.dark_icons.gave_nothing);
                assert!(!served_tables(tables));
                return Ok(());
            }
            crate::icon_fixture::run(NAME, Child::kde("installed"), |icons| {
                write_essentials(icons, "installed", &[])
            })?;
            Ok(())
        }

        #[gpui::test]
        fn the_resolver_follows_the_mode(cx: &mut TestAppContext) {
            const NAME: &str = "icons::widget::tests::freedesktop::the_resolver_follows_the_mode";
            let close = SharedString::from("icons/window-close.svg");
            // light-a is the handle's first load, dark-a its second.
            let served = |theme: &str| {
                let load = usize::from(theme == "dark-a");
                SharedString::from(format!(
                    "native-theme-gpui/{load}/freedesktop/{theme}/16/window-close.svg"
                ))
            };
            if crate::icon_fixture::in_child() {
                let (icons, assets) = cx.update(|cx| {
                    gpui_kit::init(cx);
                    let icons = WidgetIcons::new();
                    let assets = icons.assets(());
                    icons.install(cx);
                    icons.set_theme_icons(
                        ThemeIcons::new(IconSet::Freedesktop, Some("light-a"), Some("dark-a")),
                        cx,
                    );
                    (icons, assets)
                });
                cx.update(|cx| {
                    GpuiTheme::change(GpuiThemeMode::Light, None, cx);
                    assert_eq!(resolved(&close, cx), served("light-a"));
                });
                cx.update(|cx| GpuiTheme::change(GpuiThemeMode::Dark, None, cx));
                cx.update(|cx| assert_eq!(resolved(&close, cx), served("dark-a")));
                for theme in ["light-a", "dark-a"] {
                    assert_eq!(
                        assets.load(&served(theme)).ok().flatten().as_deref(),
                        Some(svg(theme, "window-close").as_bytes())
                    );
                }
                drop(icons);
                return;
            }
            crate::icon_fixture::run(NAME, Child::kde("light-a"), |icons| {
                write_essentials(icons, "light-a", &[])?;
                write_essentials(icons, "dark-a", &[])
            })
            .unwrap();
        }

        /// Told the system's icon theme for both modes, the handle detects it
        /// once, loads its one table, and the report names it in both modes.
        #[gpui::test]
        fn the_systems_icon_theme_is_detected_and_reported(cx: &mut TestAppContext) {
            const NAME: &str = "icons::widget::tests::freedesktop::the_systems_icon_theme_is_detected_and_reported";
            if crate::icon_fixture::in_child() {
                cx.update(|cx| {
                    gpui_kit::init(cx);
                    let icons = WidgetIcons::new();
                    let _assets = icons.assets(());
                    icons.install(cx);
                    let start = icons.shared.loads.load(Ordering::SeqCst);
                    icons.set_theme_icons(ThemeIcons::new(IconSet::Freedesktop, None, None), cx);
                    assert_eq!(icons.shared.loads.load(Ordering::SeqCst), start + 1);
                    let report = icons.report();
                    assert!(
                        matches!(&report, WidgetIconsReport::Loaded(set) if set.served()),
                        "{report:?}"
                    );
                    if let WidgetIconsReport::Loaded(set) = &report {
                        for mode in [&set.light, &set.dark] {
                            assert_eq!(mode.icon_theme.as_deref(), Some("detected"));
                        }
                    }
                });
                return;
            }
            crate::icon_fixture::run(NAME, Child::kde("detected"), |icons| {
                write_essentials(icons, "detected", &[])
            })
            .unwrap();
        }

        #[test]
        fn a_freedesktop_path_names_its_theme() -> Result<(), Box<dyn std::error::Error>> {
            const NAME: &str =
                "icons::widget::tests::freedesktop::a_freedesktop_path_names_its_theme";
            if crate::icon_fixture::in_child() {
                let key = key("named", "named");
                let served = serve(&key, &essentials(), &Cache::default(), 0);
                let state = serving_state(&key, served, essentials());
                assert_eq!(
                    answer(&state, "icons/window-close.svg", false),
                    IconAnswer::Draw(
                        "native-theme-gpui/0/freedesktop/named/16/window-close.svg".into()
                    )
                );
                return Ok(());
            }
            crate::icon_fixture::run(NAME, Child::kde("named"), |icons| {
                write_essentials(icons, "named", &[])
            })?;
            Ok(())
        }

        /// An installed handle, its asset source, told `icons` with no
        /// essential icon, so a set that gives anything is served.
        fn served_handle(icons: ThemeIcons, cx: &mut App) -> (WidgetIcons, WidgetIconAssets<()>) {
            gpui_kit::init(cx);
            let handle = WidgetIcons::new();
            let assets = handle.assets(());
            handle.install(cx);
            handle.set_essentials(Vec::new(), cx);
            handle.set_theme_icons(icons, cx);
            (handle, assets)
        }

        /// The drawing `handle` gives `name` at `size` in a window of `cx`.
        fn drawing_of(
            handle: &WidgetIcons,
            name: IconName,
            size: f32,
            cx: &mut gpui::VisualTestContext,
        ) -> Option<Drawing> {
            cx.update(|window, cx| {
                handle.drawing(&WidgetIcons::icon(name, gpui::px(size)), window, cx)
            })
        }

        /// Two squares, of two colours (test data).
        const TWO_COLOURS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#ff0000" d="M1 1h6v14H1z"/><path fill="#0000ff" d="M9 1h6v14H9z"/></svg>"##;

        /// One square, of one colour (test data).
        const ONE_COLOUR: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#000000" d="M1 1h14v14H1z"/></svg>"##;

        /// One name looked up at 16, 22 and 32 in a theme of a fixed
        /// directory for each (L48): three served paths, each naming its
        /// size, each the bytes of its directory's file.
        #[gpui::test]
        fn one_name_is_served_at_16_22_and_32(cx: &mut TestAppContext) {
            const NAME: &str =
                "icons::widget::tests::freedesktop::one_name_is_served_at_16_22_and_32";
            let file = |size: u32| svg("sized", &format!("dialog-ok-{size}"));
            if crate::icon_fixture::in_child() {
                let (handle, assets) = cx.update(|cx| {
                    served_handle(
                        ThemeIcons::new(IconSet::Freedesktop, Some("sized"), Some("sized")),
                        cx,
                    )
                });
                let window = cx.add_empty_window();
                for size in [16, 22, 32] {
                    let drawing = drawing_of(&handle, IconName::Check, size as f32, window);
                    let Some(Drawing::Mask(path)) = drawing else {
                        panic!("{size}: a mask");
                    };
                    assert!(path.contains(&format!("/{size}/")), "{path}");
                    assert_eq!(
                        assets.load(&path).ok().flatten().as_deref(),
                        Some(file(size).as_bytes()),
                        "{size}"
                    );
                }
                return;
            }
            let files: Vec<(u32, String)> = [16, 22, 32]
                .into_iter()
                .map(|size| (size, file(size)))
                .collect();
            crate::icon_fixture::run(NAME, Child::kde("sized"), |icons| {
                let files: Vec<(u32, &str, &[u8])> = files
                    .iter()
                    .map(|(size, svg)| (*size, "dialog-ok.svg", svg.as_bytes()))
                    .collect();
                crate::icon_fixture::write_fixed_theme(icons, "sized", &files)
            })
            .unwrap();
        }

        /// A name the theme has in several colours only (L46): the
        /// resolver's answer is empty, the report names it, and
        /// [`WidgetIcons::icon`] draws it as an image.
        #[gpui::test]
        fn an_icon_of_several_colours_is_an_image(cx: &mut TestAppContext) {
            const NAME: &str =
                "icons::widget::tests::freedesktop::an_icon_of_several_colours_is_an_image";
            if crate::icon_fixture::in_child() {
                let (handle, _assets) = cx.update(|cx| {
                    served_handle(
                        ThemeIcons::new(IconSet::Freedesktop, Some("multi"), Some("multi")),
                        cx,
                    )
                });
                let circle_x = SharedString::from("icons/circle-x.svg");
                cx.update(|cx| {
                    assert_eq!(
                        handle.lookup(&circle_x, cx),
                        IconAnswer::Empty(EMPTY_PATH.into())
                    );
                });
                let WidgetIconsReport::Loaded(set) = handle.report() else {
                    panic!("loaded: {:?}", handle.report());
                };
                for mode in [&set.light, &set.dark] {
                    assert_eq!(mode.several_colours, vec![circle_x.clone()]);
                }
                let window = cx.add_empty_window();
                let drawing = drawing_of(&handle, IconName::CircleX, 16.0, window);
                assert!(matches!(drawing, Some(Drawing::Image(_))), "an image");
                return;
            }
            crate::icon_fixture::run(NAME, Child::kde("multi"), |icons| {
                crate::icon_fixture::write_scalable_theme(
                    icons,
                    "multi",
                    &[("dialog-error", TWO_COLOURS), ("dialog-ok", ONE_COLOUR)],
                )
            })
            .unwrap();
        }

        /// gpui-component draws `Inbox` at 48, so its drawing of that size
        /// is served (L48), not the one of 16 enlarged; a theme that has it
        /// at 48 in several colours only gives the one of 16; every other
        /// name is the one of 16.
        #[test]
        fn a_name_drawn_large_is_looked_up_large() -> Result<(), Box<dyn std::error::Error>> {
            const NAME: &str =
                "icons::widget::tests::freedesktop::a_name_drawn_large_is_looked_up_large";
            let file = |theme: &str, size: u32| svg(theme, &format!("at-{size}"));
            if crate::icon_fixture::in_child() {
                for (theme, size) in [("large", 48), ("large-colours", 16)] {
                    let key = key(theme, theme);
                    let served = serve(&key, &[], &Cache::default(), 0);
                    let state = serving_state(&key, served, Vec::new());
                    for (path, size) in [("icons/inbox.svg", size), ("icons/check.svg", 16)] {
                        let drawn = match answer(&state, path, false) {
                            IconAnswer::Draw(drawn) => drawn,
                            other => return Err(format!("{theme}, {path}: {other:?}").into()),
                        };
                        assert!(drawn.contains(&format!("/{size}/")), "{drawn}");
                        let bytes = answering(&state)
                            .and_then(|tables| tables.light.bytes.get(&drawn))
                            .map(|bytes| bytes.to_vec());
                        assert_eq!(bytes, Some(file(theme, size).into_bytes()), "{drawn}");
                    }
                }
                return Ok(());
            }
            crate::icon_fixture::run(NAME, Child::kde("large"), |icons| {
                for (theme, large) in [
                    ("large", file("large", 48)),
                    ("large-colours", TWO_COLOURS.to_string()),
                ] {
                    let small = file(theme, 16);
                    crate::icon_fixture::write_fixed_theme(
                        icons,
                        theme,
                        &[
                            (16, "mail-folder-inbox.svg", small.as_bytes()),
                            (48, "mail-folder-inbox.svg", large.as_bytes()),
                            (16, "dialog-ok.svg", small.as_bytes()),
                            (48, "dialog-ok.svg", large.as_bytes()),
                        ],
                    )?;
                }
                Ok(())
            })?;
            Ok(())
        }

        /// An icon of one colour that is not the text's, as Breeze's trash
        /// can in the scheme's negative text, is drawn in that colour
        /// (backlog 536), not as a mask in the text's; on a selected row,
        /// where the scheme's classes are all the selection's text, and on a
        /// coloured fill, which may be that red, it is a mask.
        /// gpui-component's own widgets get the mask, all they draw.
        #[gpui::test]
        fn an_icon_of_its_own_colour_is_an_image(cx: &mut TestAppContext) {
            const NAME: &str =
                "icons::widget::tests::freedesktop::an_icon_of_its_own_colour_is_an_image";
            const TRASH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><defs><style type="text/css" id="current-color-scheme">.ColorScheme-Text { color:#232629; }.ColorScheme-NegativeText { color:#da4453; }</style></defs><path style="fill:currentColor" d="M2 2h12v12H2z" class="ColorScheme-NegativeText"/></svg>"#;
            if crate::icon_fixture::in_child() {
                let mut r = native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
                    .resolve(&native_theme::ThemeContext::light());
                r.icons.set = IconSet::Freedesktop;
                r.icons.theme = Some("trash".into());
                let (handle, _assets) = cx.update(|cx| served_handle(ThemeIcons::from(&r), cx));
                cx.update(|cx| {
                    GpuiTheme::change(GpuiThemeMode::Light, None, cx);
                    assert!(matches!(
                        handle.lookup("icons/delete.svg", cx),
                        IconAnswer::Draw(_)
                    ));
                });
                let window = cx.add_empty_window();
                let drawing = drawing_of(&handle, IconName::Delete, 16.0, window);
                assert!(matches!(drawing, Some(Drawing::Image(_))), "in its red");
                let selected = window.update(|window, cx| {
                    handle.drawing(
                        &WidgetIcons::icon(IconName::Delete, gpui::px(16.)).selected(true),
                        window,
                        cx,
                    )
                });
                assert!(
                    matches!(selected, Some(Drawing::Mask(_))),
                    "on a selected row"
                );
                let filled = window.update(|window, cx| {
                    handle.drawing(
                        &WidgetIcons::icon(IconName::Delete, gpui::px(16.)).on_fill(true),
                        window,
                        cx,
                    )
                });
                assert!(
                    matches!(filled, Some(Drawing::Mask(_))),
                    "on a coloured fill"
                );
                return;
            }
            let child = crate::icon_fixture::run(NAME, Child::kde("trash"), |icons| {
                crate::icon_fixture::write_scalable_theme(
                    icons,
                    "trash",
                    &[("edit-delete", TRASH)],
                )?;
                crate::icon_fixture::follow_color_scheme(icons, "trash")
            });
            assert!(child.is_ok(), "{child:?}");
        }

        /// The mask route takes a name's `-symbolic` form, of one colour,
        /// where the theme has it beside one of several colours (L46).
        #[gpui::test]
        fn the_mask_answer_takes_the_symbolic_file(cx: &mut TestAppContext) {
            const NAME: &str =
                "icons::widget::tests::freedesktop::the_mask_answer_takes_the_symbolic_file";
            if crate::icon_fixture::in_child() {
                let (handle, assets) = cx.update(|cx| {
                    served_handle(
                        ThemeIcons::new(IconSet::Freedesktop, Some("both"), Some("both")),
                        cx,
                    )
                });
                let answer = cx.update(|cx| handle.lookup("icons/circle-x.svg", cx));
                let IconAnswer::Draw(path) = answer else {
                    panic!("drawn: {answer:?}");
                };
                assert_eq!(
                    assets.load(&path).ok().flatten().as_deref(),
                    Some(ONE_COLOUR.as_bytes())
                );
                return;
            }
            crate::icon_fixture::run(NAME, Child::kde("both"), |icons| {
                crate::icon_fixture::write_scalable_theme(
                    icons,
                    "both",
                    &[
                        ("dialog-error", TWO_COLOURS),
                        ("dialog-error-symbolic", ONE_COLOUR),
                    ],
                )
            })
            .unwrap();
        }

        /// A Breeze-like icon, in a theme that follows the colour scheme,
        /// is served in the theme's colours (493): told a theme whose text
        /// colour is #123456, its `ColorScheme-Text` rule says so.
        #[gpui::test]
        fn breeze_like_icon_takes_the_schemes_colours(cx: &mut TestAppContext) {
            const NAME: &str =
                "icons::widget::tests::freedesktop::breeze_like_icon_takes_the_schemes_colours";
            const BREEZE_LIKE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><defs><style type="text/css" id="current-color-scheme">.ColorScheme-Text { color:#232629; }</style></defs><path style="fill:currentColor" d="M2 2h12v12H2z" class="ColorScheme-Text"/></svg>"#;
            if crate::icon_fixture::in_child() {
                let mut r = native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
                    .resolve(&native_theme::ThemeContext::light());
                r.icons.set = IconSet::Freedesktop;
                r.icons.theme = Some("follows".into());
                r.colors.window.foreground =
                    Some(native_theme::Color::from_srgb8(0x12, 0x34, 0x56, 0xff));
                let (handle, assets) = cx.update(|cx| served_handle(ThemeIcons::from(&r), cx));
                let answer = cx.update(|cx| {
                    GpuiTheme::change(GpuiThemeMode::Light, None, cx);
                    handle.lookup("icons/check.svg", cx)
                });
                let IconAnswer::Draw(path) = answer else {
                    panic!("drawn: {answer:?}");
                };
                let bytes = assets.load(&path).ok().flatten().unwrap_or_default();
                let text = String::from_utf8_lossy(&bytes);
                assert!(text.contains("color:#123456"), "{text}");
                assert!(!text.contains("#232629"), "{text}");
                return;
            }
            crate::icon_fixture::run(NAME, Child::kde("follows"), |icons| {
                crate::icon_fixture::write_scalable_theme(
                    icons,
                    "follows",
                    &[("dialog-ok", BREEZE_LIKE)],
                )?;
                let index = icons.join("follows/index.theme");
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
            .unwrap();
        }

        /// A theme on disk whose icon changes, its `index.theme` touched,
        /// is drawn anew at the next theme told (4626, L50): the served
        /// path differs and the asset source serves the new bytes.
        #[gpui::test]
        fn a_changed_theme_is_drawn_anew_after_reload(cx: &mut TestAppContext) {
            const NAME: &str =
                "icons::widget::tests::freedesktop::a_changed_theme_is_drawn_anew_after_reload";
            let icons = ThemeIcons::new(IconSet::Freedesktop, Some("changing"), Some("changing"));
            if crate::icon_fixture::in_child() {
                let (handle, assets) = cx.update(|cx| served_handle(icons.clone(), cx));
                let answer = |cx: &mut TestAppContext| {
                    cx.update(|cx| match handle.lookup("icons/check.svg", cx) {
                        IconAnswer::Draw(path) => path,
                        other => panic!("drawn: {other:?}"),
                    })
                };
                let before = answer(cx);
                let Some(dir) = crate::icon_fixture::icons_dir() else {
                    panic!("the fixture's icons");
                };
                let theme = dir.join("changing");
                std::fs::write(theme.join("scalable/dialog-ok.svg"), ONE_COLOUR).unwrap();
                // A time apart from the load's, whatever the file system's
                // resolution.
                let later = std::time::SystemTime::now() + std::time::Duration::from_secs(10);
                std::fs::File::options()
                    .write(true)
                    .open(theme.join("index.theme"))
                    .and_then(|index| index.set_modified(later))
                    .unwrap();
                cx.update(|cx| tell_installed(icons.clone(), cx));
                let after = answer(cx);
                assert_ne!(before, after, "a new path");
                assert_eq!(
                    assets.load(&after).ok().flatten().as_deref(),
                    Some(ONE_COLOUR.as_bytes())
                );
                return;
            }
            crate::icon_fixture::run(NAME, Child::kde("changing"), |dir| {
                crate::icon_fixture::write_scalable_theme(
                    dir,
                    "changing",
                    &[("dialog-ok", &svg("changing", "dialog-ok"))],
                )
            })
            .unwrap();
        }

        #[test]
        fn a_mode_switch_loads_only_the_new_icon_theme() -> Result<(), Box<dyn std::error::Error>> {
            const NAME: &str =
                "icons::widget::tests::freedesktop::a_mode_switch_loads_only_the_new_icon_theme";
            if crate::icon_fixture::in_child() {
                let first = serve(
                    &key("light-a", "light-a"),
                    &essentials(),
                    &Cache::default(),
                    0,
                );
                assert_eq!(first.loaded, 1);
                let second = serve(&key("light-a", "dark-a"), &essentials(), &first.cache, 1);
                assert_eq!(second.loaded, 1);
                let third = serve(&key("light-a", "light-a"), &essentials(), &second.cache, 2);
                assert_eq!(third.loaded, 0);
                assert!(served_tables(loaded(&third)?));
                return Ok(());
            }
            crate::icon_fixture::run(NAME, Child::kde("light-a"), |icons| {
                write_essentials(icons, "light-a", &[])?;
                write_essentials(icons, "dark-a", &[])
            })?;
            Ok(())
        }
    }
}
