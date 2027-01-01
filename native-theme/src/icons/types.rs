// Icon type definitions: IconRole, IconData, IconSet
//
// These are the core icon types for the native-theme icon system.

use std::borrow::Cow;

use crate::roles::StatusKind;

/// Semantic icon roles for cross-platform icon resolution.
///
/// Each variant represents a conceptual icon role (not a specific icon image).
/// Platform-specific icon identifiers are resolved via
/// [`icon_name()`](crate::icons::icon_name) using an [`IconSet`].
///
/// # Categories
///
/// Variants are grouped by prefix into 8 categories:
/// - **Dialog** (6): Alerts and dialog indicators
/// - **Window** (4): Window control buttons
/// - **Action** (14): Common user actions
/// - **Navigation** (6): Directional and structural navigation
/// - **Files** (5): File and folder representations
/// - **Status** (3): State indicators
/// - **System** (4): System-level UI elements
/// - **Message** (4): An inline message's icon of its status kind
///   ([`IconRole::for_message`])
///
/// # Examples
///
/// ```
/// use native_theme::icons::IconRole;
///
/// let role = IconRole::ActionSave;
/// match role {
///     IconRole::ActionSave => println!("save icon"),
///     _ => println!("other icon"),
/// }
///
/// // Iterate all roles
/// assert!(IconRole::ALL.iter().any(|role| role.name() == "action-save"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IconRole {
    // Dialog / Alert (6)
    /// Warning indicator for dialogs
    DialogWarning,
    /// Error indicator for dialogs
    DialogError,
    /// Informational indicator for dialogs
    DialogInfo,
    /// Question indicator for dialogs
    DialogQuestion,
    /// Success/confirmation indicator for dialogs
    DialogSuccess,
    /// Security/shield indicator
    Shield,

    // Window Controls (4)
    /// Close window button
    WindowClose,
    /// Minimize window button
    WindowMinimize,
    /// Maximize window button
    WindowMaximize,
    /// Restore window button (from maximized state)
    WindowRestore,

    // Common Actions (14)
    /// Save action
    ActionSave,
    /// Delete action
    ActionDelete,
    /// Copy to clipboard
    ActionCopy,
    /// Paste from clipboard
    ActionPaste,
    /// Cut to clipboard
    ActionCut,
    /// Undo last action
    ActionUndo,
    /// Redo last undone action
    ActionRedo,
    /// Search / find
    ActionSearch,
    /// Settings / preferences
    ActionSettings,
    /// Edit / modify
    ActionEdit,
    /// Add / create new item
    ActionAdd,
    /// Remove item
    ActionRemove,
    /// Refresh / reload
    ActionRefresh,
    /// Print
    ActionPrint,

    // Navigation (8)
    /// Navigate backward
    NavBack,
    /// Navigate forward
    NavForward,
    /// Navigate up in hierarchy
    NavUp,
    /// Navigate down in hierarchy
    NavDown,
    /// Navigate to home / root
    NavHome,
    /// Open menu / hamburger
    NavMenu,
    /// Chevron toward the start of the line: a strip's scroll button, a
    /// collapsed part
    ChevronStart,
    /// Chevron toward the end of the line: a strip's scroll button, a
    /// submenu
    ChevronEnd,

    // Files / Places (5)
    /// Generic file icon
    FileGeneric,
    /// Closed folder
    FolderClosed,
    /// Open folder
    FolderOpen,
    /// Empty trash / recycle bin
    TrashEmpty,
    /// Full trash / recycle bin
    TrashFull,

    // Status (3)
    /// Busy / working state indicator
    StatusBusy,
    /// Check / success indicator
    StatusCheck,
    /// Error state indicator
    StatusError,

    // System (4)
    /// User account / profile
    UserAccount,
    /// Notification / bell
    Notification,
    /// Help / question mark
    Help,
    /// Lock / security
    Lock,

    // Message (4)
    /// An informational inline message
    MessageInfo,
    /// A warning inline message
    MessageWarning,
    /// An error inline message
    MessageError,
    /// A success inline message
    MessageSuccess,
}

impl std::fmt::Display for IconRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl IconRole {
    /// The kebab-case string identifier for this icon role.
    ///
    /// Returns a stable string suitable for logs, serialization, and
    /// display. Category prefix and variant name are joined with hyphens
    /// in lowercase (e.g., `DialogWarning` -> `"dialog-warning"`).
    ///
    /// # Examples
    ///
    /// ```
    /// use native_theme::icons::IconRole;
    ///
    /// assert_eq!(IconRole::ActionSave.name(), "action-save");
    /// assert_eq!(IconRole::DialogWarning.name(), "dialog-warning");
    /// ```
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            // Dialog (6)
            Self::DialogWarning => "dialog-warning",
            Self::DialogError => "dialog-error",
            Self::DialogInfo => "dialog-info",
            Self::DialogQuestion => "dialog-question",
            Self::DialogSuccess => "dialog-success",
            Self::Shield => "shield",
            // Window (4)
            Self::WindowClose => "window-close",
            Self::WindowMinimize => "window-minimize",
            Self::WindowMaximize => "window-maximize",
            Self::WindowRestore => "window-restore",
            // Action (14)
            Self::ActionSave => "action-save",
            Self::ActionDelete => "action-delete",
            Self::ActionCopy => "action-copy",
            Self::ActionPaste => "action-paste",
            Self::ActionCut => "action-cut",
            Self::ActionUndo => "action-undo",
            Self::ActionRedo => "action-redo",
            Self::ActionSearch => "action-search",
            Self::ActionSettings => "action-settings",
            Self::ActionEdit => "action-edit",
            Self::ActionAdd => "action-add",
            Self::ActionRemove => "action-remove",
            Self::ActionRefresh => "action-refresh",
            Self::ActionPrint => "action-print",
            // Navigation (8)
            Self::NavBack => "nav-back",
            Self::NavForward => "nav-forward",
            Self::NavUp => "nav-up",
            Self::NavDown => "nav-down",
            Self::NavHome => "nav-home",
            Self::NavMenu => "nav-menu",
            Self::ChevronStart => "chevron-start",
            Self::ChevronEnd => "chevron-end",
            // Files (5)
            Self::FileGeneric => "file-generic",
            Self::FolderClosed => "folder-closed",
            Self::FolderOpen => "folder-open",
            Self::TrashEmpty => "trash-empty",
            Self::TrashFull => "trash-full",
            // Status (3)
            Self::StatusBusy => "status-busy",
            Self::StatusCheck => "status-check",
            Self::StatusError => "status-error",
            // System (4)
            Self::UserAccount => "user-account",
            Self::Notification => "notification",
            Self::Help => "help",
            Self::Lock => "lock",
            // Message (4)
            Self::MessageInfo => "message-info",
            Self::MessageWarning => "message-warning",
            Self::MessageError => "message-error",
            Self::MessageSuccess => "message-success",
        }
    }

    /// The icon role of an inline message of `kind` (KDE spec §2.7).
    ///
    /// ```
    /// use native_theme::StatusKind;
    /// use native_theme::icons::IconRole;
    ///
    /// assert_eq!(IconRole::for_message(StatusKind::Warning), IconRole::MessageWarning);
    /// ```
    #[must_use]
    pub const fn for_message(kind: StatusKind) -> IconRole {
        match kind {
            StatusKind::Error => Self::MessageError,
            StatusKind::Warning => Self::MessageWarning,
            StatusKind::Success => Self::MessageSuccess,
            StatusKind::Information => Self::MessageInfo,
        }
    }

    /// The role whose icon this role takes in an icon set that has no icon
    /// of its own read for it: a message role the dialog role of its kind
    /// (no icon of its own read for a message yet outside freedesktop and
    /// Segoe, backlog 4148), every other role itself.
    const fn in_other_sets(self) -> IconRole {
        match self {
            Self::MessageInfo => Self::DialogInfo,
            Self::MessageWarning => Self::DialogWarning,
            Self::MessageError => Self::DialogError,
            Self::MessageSuccess => Self::DialogSuccess,
            other => other,
        }
    }

    /// Whether the role's icon is mirrored in a right-to-left layout.
    ///
    /// `true` for the roles a platform source says flip:
    /// - `NavBack` and `NavForward`: Apple's HIG *Right to left* ("Flip an
    ///   interface icon that shows forward or backward motion", read
    ///   2026-11-22); Google Fonts' *Material Icons Guide*, "Which icons
    ///   should be mirrored for RTL?" (`arrow back`, `arrow forward`, read
    ///   2026-11-22); KDE's `KStandardAction` swaps Back's and Forward's
    ///   icons under right to left (`kconfigwidgets@939320a3
    ///   src/kstandardaction.cpp`);
    /// - `ChevronStart` and `ChevronEnd`: AppKit draws `chevron.forward`
    ///   mirrored in a right-to-left view (macos-rows.md MAC-RTL-4.1);
    /// - `ActionUndo` and `ActionRedo`: the same Google list (`undo`,
    ///   `redo`).
    ///
    /// `StatusCheck` is `false` by the HIG ("universal symbols and marks
    /// like the checkmark … avoid flipping them"). No source classifies the
    /// other roles, which return `false` unclassified: `Help` is not one
    /// answer by direction (Google: icons with a question mark "need to be
    /// mirrored in Arabic and Farsi, but not in Hebrew"), and the HIG's rule
    /// for real-world objects holds only "in general".
    #[must_use]
    pub const fn mirrors_in_rtl(self) -> bool {
        matches!(
            self,
            Self::NavBack
                | Self::NavForward
                | Self::ChevronStart
                | Self::ChevronEnd
                | Self::ActionUndo
                | Self::ActionRedo
        )
    }

    /// All icon role variants, useful for iteration and exhaustive testing.
    ///
    /// Contains every variant, one for each role, in declaration order.
    pub const ALL: &'static [IconRole] = &[
        // Dialog (6)
        Self::DialogWarning,
        Self::DialogError,
        Self::DialogInfo,
        Self::DialogQuestion,
        Self::DialogSuccess,
        Self::Shield,
        // Window (4)
        Self::WindowClose,
        Self::WindowMinimize,
        Self::WindowMaximize,
        Self::WindowRestore,
        // Action (14)
        Self::ActionSave,
        Self::ActionDelete,
        Self::ActionCopy,
        Self::ActionPaste,
        Self::ActionCut,
        Self::ActionUndo,
        Self::ActionRedo,
        Self::ActionSearch,
        Self::ActionSettings,
        Self::ActionEdit,
        Self::ActionAdd,
        Self::ActionRemove,
        Self::ActionRefresh,
        Self::ActionPrint,
        // Navigation (8)
        Self::NavBack,
        Self::NavForward,
        Self::NavUp,
        Self::NavDown,
        Self::NavHome,
        Self::NavMenu,
        Self::ChevronStart,
        Self::ChevronEnd,
        // Files (5)
        Self::FileGeneric,
        Self::FolderClosed,
        Self::FolderOpen,
        Self::TrashEmpty,
        Self::TrashFull,
        // Status (3)
        Self::StatusBusy,
        Self::StatusCheck,
        Self::StatusError,
        // System (4)
        Self::UserAccount,
        Self::Notification,
        Self::Help,
        Self::Lock,
        // Message (4)
        Self::MessageInfo,
        Self::MessageWarning,
        Self::MessageError,
        Self::MessageSuccess,
    ];
}

/// Icon data returned by loading functions.
///
/// Represents the actual pixel or vector data for an icon. This type is
/// produced by platform icon loaders and bundled icon accessors.
///
/// # Examples
///
/// ```
/// use native_theme::icons::IconData;
/// use std::borrow::Cow;
///
/// let svg = IconData::Svg(Cow::Borrowed(b"<svg></svg>"));
/// assert_eq!(svg.bytes(), b"<svg></svg>");
///
/// let rgba = IconData::rgba(16, 16, vec![0; 16 * 16 * 4]).unwrap();
/// assert_eq!(rgba.bytes().len(), 16 * 16 * 4);
///
/// // A buffer that is not `width × height × 4` bytes is refused.
/// assert_eq!(IconData::rgba(16, 16, vec![]), None);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
#[must_use]
pub enum IconData {
    /// SVG content as raw bytes (from freedesktop themes, bundled icon sets).
    ///
    /// Bundled icons use `Cow::Borrowed` for zero-copy access to compile-time
    /// embedded data. Runtime-loaded icons (freedesktop, custom providers)
    /// use `Cow::Owned`.
    Svg(Cow<'static, [u8]>),

    /// Rasterized RGBA pixels (from macOS/Windows system APIs).
    ///
    /// Built with [`IconData::rgba`], which checks the buffer's length.
    Rgba(RgbaData),
}

impl IconData {
    /// Build an [`IconData::Rgba`] from `width × height` RGBA pixels.
    ///
    /// Returns `None` unless `data` holds exactly `width × height × 4` bytes
    /// (4 bytes per pixel, row-major), or when that product overflows `usize`.
    #[must_use]
    pub fn rgba(width: u32, height: u32, data: Vec<u8>) -> Option<Self> {
        RgbaData::new(width, height, data).map(IconData::Rgba)
    }

    /// Borrow the underlying bytes regardless of variant or ownership.
    ///
    /// For `Svg`, returns the SVG content bytes.
    /// For `Rgba`, returns the raw pixel data.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        match self {
            IconData::Svg(cow) => cow,
            IconData::Rgba(rgba) => rgba.data(),
        }
    }
}

/// Rasterized RGBA pixels whose buffer holds exactly `width × height × 4` bytes.
///
/// The payload of [`IconData::Rgba`]. The fields are private, so every value
/// went through [`IconData::rgba`]'s length check; deserializing checks it too.
///
/// # Examples
///
/// ```
/// use native_theme::icons::IconData;
///
/// let icon = IconData::rgba(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 255]).unwrap();
/// if let IconData::Rgba(rgba) = &icon {
///     assert_eq!((rgba.width(), rgba.height()), (2, 1));
///     assert_eq!(rgba.data().len(), 2 * 4);
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(try_from = "RawRgbaData")
)]
pub struct RgbaData {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

impl RgbaData {
    fn new(width: u32, height: u32, data: Vec<u8>) -> Option<Self> {
        let len = usize::try_from(width)
            .ok()?
            .checked_mul(usize::try_from(height).ok()?)?
            .checked_mul(4)?;
        (data.len() == len).then_some(Self {
            width,
            height,
            data,
        })
    }

    /// Image width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Image height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Raw RGBA pixel data (4 bytes per pixel, row-major), `width × height × 4` bytes.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Take the raw RGBA pixel data.
    #[must_use]
    pub fn into_data(self) -> Vec<u8> {
        self.data
    }
}

/// [`RgbaData`]'s serialized shape, checked by [`RgbaData::try_from`].
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct RawRgbaData {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

#[cfg(feature = "serde")]
impl TryFrom<RawRgbaData> for RgbaData {
    type Error = String;

    fn try_from(raw: RawRgbaData) -> Result<Self, Self::Error> {
        let (width, height, len) = (raw.width, raw.height, raw.data.len());
        Self::new(width, height, raw.data).ok_or_else(|| {
            format!("RGBA data of {len} bytes does not match {width} x {height} x 4 bytes")
        })
    }
}

/// Known icon sets that provide platform-specific icon identifiers.
///
/// Each variant corresponds to a well-known icon naming system.
/// Use [`from_name`](IconSet::from_name) to parse from TOML strings
/// and [`name`](IconSet::name) to serialize back to kebab-case.
///
/// # Examples
///
/// ```
/// use native_theme::icons::IconSet;
///
/// let set = IconSet::from_name("sf-symbols").unwrap();
/// assert_eq!(set, IconSet::SfSymbols);
/// assert_eq!(set.name(), "sf-symbols");
///
/// // Round-trip
/// let name = IconSet::Material.name();
/// assert_eq!(IconSet::from_name(name), Some(IconSet::Material));
///
/// // Unknown names return None
/// assert_eq!(IconSet::from_name("unknown"), None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "kebab-case")
)]
#[non_exhaustive]
pub enum IconSet {
    /// Apple SF Symbols (macOS, iOS).
    SfSymbols,
    /// Microsoft Segoe Fluent Icons (Windows): the font's glyphs (Segoe MDL2
    /// Assets on Windows 10, same code points) and the shell's stock icons
    /// (`SHGetStockIconInfo`, `LoadIconW`).
    SegoeFluent,
    /// freedesktop Icon Naming Specification (Linux).
    Freedesktop,
    /// Google Material Symbols.
    Material,
    /// Lucide Icons (fork of Feather).
    Lucide,
}

impl std::fmt::Display for IconSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl IconSet {
    /// Parse an icon set from its kebab-case string identifier.
    ///
    /// Accepts the names used in TOML configuration:
    /// `"sf-symbols"`, `"segoe-fluent"`, `"freedesktop"`, `"material"`, `"lucide"`.
    ///
    /// Returns `None` for unrecognized names.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "sf-symbols" => Some(Self::SfSymbols),
            "segoe-fluent" => Some(Self::SegoeFluent),
            "freedesktop" => Some(Self::Freedesktop),
            "material" => Some(Self::Material),
            "lucide" => Some(Self::Lucide),
            _ => None,
        }
    }

    /// The kebab-case string identifier for this icon set, as used in TOML.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::SfSymbols => "sf-symbols",
            Self::SegoeFluent => "segoe-fluent",
            Self::Freedesktop => "freedesktop",
            Self::Material => "material",
            Self::Lucide => "lucide",
        }
    }
}

/// Trait for types that map icon identifiers to platform-specific names and SVG data.
///
/// Implement this trait on an enum to make its variants loadable via
/// the typed per-set loaders in [`crate::icons`]. The typical pattern is
/// for each enum variant to represent an icon role, with `icon_name()` returning
/// the platform-specific identifier and `icon_svg()` returning embedded SVG bytes.
///
/// The `native-theme-build` crate can auto-generate implementations from TOML
/// definitions at build time, so manual implementation is only needed for
/// special cases.
///
/// [`IconRole`] implements this trait, delegating to the built-in icon mappings.
///
/// # Object Safety
///
/// This trait is object-safe (only requires [`Debug`] as a supertrait).
/// `Box<dyn IconProvider>` works for dynamic dispatch.
///
/// # Examples
///
/// ```
/// use native_theme::icons::IconProvider;
/// use native_theme::icons::IconSet;
/// use std::borrow::Cow;
///
/// #[derive(Debug)]
/// enum MyIcon { Play, Pause }
///
/// impl IconProvider for MyIcon {
///     fn icon_name(&self, set: IconSet) -> Option<&str> {
///         match (self, set) {
///             (MyIcon::Play, IconSet::SfSymbols) => Some("play.fill"),
///             (MyIcon::Play, IconSet::Material) => Some("play_arrow"),
///             (MyIcon::Pause, IconSet::SfSymbols) => Some("pause.fill"),
///             (MyIcon::Pause, IconSet::Material) => Some("pause"),
///             _ => None,
///         }
///     }
///     fn icon_svg(&self, _set: IconSet) -> Option<Cow<'static, [u8]>> {
///         None // No bundled SVGs in this example
///     }
/// }
/// ```
pub trait IconProvider: std::fmt::Debug {
    /// Return the platform/theme-specific icon name for this icon in the given set.
    fn icon_name(&self, set: IconSet) -> Option<&str>;

    /// Return bundled SVG bytes for this icon in the given set.
    ///
    /// Bundled providers should return `Cow::Borrowed` for zero-copy access.
    /// Runtime providers (e.g. loading from disk) should return `Cow::Owned`.
    fn icon_svg(&self, set: IconSet) -> Option<Cow<'static, [u8]>>;

    /// Return the names to try for this icon in the given set, in order,
    /// for an icon the set's themes name differently; `None` tries the one
    /// [`icon_name`](Self::icon_name) gives.
    ///
    /// The loaders take the first name found: a freedesktop icon theme and
    /// the themes it inherits from are searched as
    /// [`FreedesktopLoader::any`](crate::icons::FreedesktopLoader::any)
    /// searches them, theme by theme, every name in each; another set tries
    /// the names one after the other. Where none is found the provider's
    /// [`icon_svg`](Self::icon_svg) is used, as where
    /// [`icon_name`](Self::icon_name) finds nothing. `Some` of an empty
    /// list tries no name.
    ///
    /// The default is `None`. [`IconRole`] gives its freedesktop names
    /// where a role has several: `StatusCheck` is Breeze's `dialog-ok`, then
    /// `object-select-symbolic`, which Adwaita has.
    #[allow(unused_variables)]
    fn icon_names(&self, set: IconSet) -> Option<&[&str]> {
        None
    }
}

impl IconProvider for IconRole {
    fn icon_name(&self, set: IconSet) -> Option<&str> {
        icon_name(*self, set)
    }

    fn icon_svg(&self, set: IconSet) -> Option<Cow<'static, [u8]>> {
        super::bundled::bundled_icon_svg(*self, set).map(Cow::Borrowed)
    }

    fn icon_names(&self, set: IconSet) -> Option<&[&str]> {
        match set {
            IconSet::Freedesktop => freedesktop_names(*self),
            _ => None,
        }
    }
}

/// Look up the platform-specific icon identifier for a given icon set and role.
///
/// Returns `Some(name)` if the icon set has a standard icon for the role,
/// or `None` if no standard icon exists (e.g., SF Symbols has no open-folder
/// variant).
///
/// # Examples
///
/// ```
/// use native_theme::icons::{IconRole, icon_name};
/// use native_theme::icons::IconSet;
///
/// assert_eq!(icon_name(IconRole::ActionCopy, IconSet::SfSymbols), Some("doc.on.doc"));
/// assert_eq!(icon_name(IconRole::ActionCopy, IconSet::Freedesktop), Some("edit-copy"));
/// assert_eq!(icon_name(IconRole::FolderOpen, IconSet::SfSymbols), None);
/// ```
#[must_use]
#[allow(unreachable_patterns)] // wildcard arm kept for #[non_exhaustive] forward compat
pub fn icon_name(role: IconRole, set: IconSet) -> Option<&'static str> {
    match set {
        IconSet::SfSymbols => sf_symbols_name(role.in_other_sets()),
        IconSet::SegoeFluent => segoe_name(role),
        IconSet::Freedesktop => freedesktop_name(role),
        IconSet::Material => material_name(role.in_other_sets()),
        IconSet::Lucide => lucide_name(role.in_other_sets()),
        _ => None,
    }
}

/// The name in `set` of the picture that lies on an inline message's icon,
/// where the platform draws that icon of two: in the Segoe set the symbol of
/// `kind` that WinUI's `InfoBar` lays on its disc, which
/// [`icon_name`] gives for the kind's
/// [`IconRole::for_message`] (windows.md E140; the glyphs in
/// InfoBar_themeresources.xaml at microsoft-ui-xaml 2.7.2); `None` in every
/// other set, whose icon is one picture. Loaded by name as any icon is, and
/// drawn as [`MessageWidget::symbol`](crate::MessageWidget::symbol) says.
///
/// ```
/// use native_theme::StatusKind;
/// use native_theme::icons::{IconSet, message_symbol_name};
///
/// let symbol = message_symbol_name(StatusKind::Error, IconSet::SegoeFluent);
/// assert_eq!(symbol, Some("0xF13D"));
/// assert_eq!(message_symbol_name(StatusKind::Error, IconSet::Freedesktop), None);
/// ```
#[must_use]
pub fn message_symbol_name(kind: StatusKind, set: IconSet) -> Option<&'static str> {
    match set {
        IconSet::SegoeFluent => Some(match kind {
            StatusKind::Error => "0xF13D",
            StatusKind::Warning => "0xF13C",
            StatusKind::Success => "0xF13E",
            StatusKind::Information => "0xF13F",
        }),
        _ => None,
    }
}

// --- Private mapping functions ---

#[allow(unreachable_patterns)]
fn sf_symbols_name(role: IconRole) -> Option<&'static str> {
    Some(match role {
        // Dialog / Alert
        IconRole::DialogWarning => "exclamationmark.triangle.fill",
        IconRole::DialogError => "xmark.circle.fill",
        IconRole::DialogInfo => "info.circle.fill",
        IconRole::DialogQuestion => "questionmark.circle.fill",
        IconRole::DialogSuccess => "checkmark.circle.fill",
        IconRole::Shield => "shield.fill",

        // Window Controls
        IconRole::WindowClose => "xmark",
        IconRole::WindowMinimize => "minus",
        IconRole::WindowMaximize => "arrow.up.left.and.arrow.down.right",
        IconRole::WindowRestore => "arrow.down.right.and.arrow.up.left",

        // Common Actions
        IconRole::ActionSave => "square.and.arrow.down",
        IconRole::ActionDelete => "trash",
        IconRole::ActionCopy => "doc.on.doc",
        IconRole::ActionPaste => "doc.on.clipboard",
        IconRole::ActionCut => "scissors",
        IconRole::ActionUndo => "arrow.uturn.backward",
        IconRole::ActionRedo => "arrow.uturn.forward",
        IconRole::ActionSearch => "magnifyingglass",
        IconRole::ActionSettings => "gearshape",
        IconRole::ActionEdit => "pencil",
        IconRole::ActionAdd => "plus",
        IconRole::ActionRemove => "minus",
        IconRole::ActionRefresh => "arrow.clockwise",
        IconRole::ActionPrint => "printer",

        // Navigation
        IconRole::NavBack => "chevron.backward",
        IconRole::NavForward => "chevron.forward",
        IconRole::NavUp => "chevron.up",
        IconRole::NavDown => "chevron.down",
        IconRole::NavHome => "house",
        IconRole::NavMenu => "line.horizontal.3",
        // The set's back and forward are chevrons: the same names.
        IconRole::ChevronStart => "chevron.backward",
        IconRole::ChevronEnd => "chevron.forward",

        // Files / Places
        IconRole::FileGeneric => "doc",
        IconRole::FolderClosed => "folder",
        // FolderOpen: no SF Symbol equivalent
        IconRole::FolderOpen => return None,
        IconRole::TrashEmpty => "trash",
        IconRole::TrashFull => "trash.fill",

        // Status
        // StatusBusy: no static SF Symbol (no static busy equivalent)
        IconRole::StatusBusy => return None,
        IconRole::StatusCheck => "checkmark",
        IconRole::StatusError => "xmark.circle.fill",

        // System
        IconRole::UserAccount => "person.fill",
        IconRole::Notification => "bell.fill",
        IconRole::Help => "questionmark.circle",
        IconRole::Lock => "lock.fill",

        _ => return None,
    })
}

#[allow(unreachable_patterns)]
fn segoe_name(role: IconRole) -> Option<&'static str> {
    Some(match role {
        // Dialog / Alert (SHSTOCKICONID constants)
        IconRole::DialogWarning => "SIID_WARNING",
        IconRole::DialogError => "SIID_ERROR",
        IconRole::DialogInfo => "SIID_INFO",
        IconRole::DialogQuestion => "IDI_QUESTION",
        IconRole::DialogSuccess => "CheckMark",
        IconRole::Shield => "SIID_SHIELD",

        // Window Controls (Segoe Fluent Icons glyphs)
        IconRole::WindowClose => "ChromeClose",
        IconRole::WindowMinimize => "ChromeMinimize",
        IconRole::WindowMaximize => "ChromeMaximize",
        IconRole::WindowRestore => "ChromeRestore",

        // Common Actions (Segoe Fluent Icons glyphs)
        IconRole::ActionSave => "Save",
        IconRole::ActionDelete => "Delete",
        IconRole::ActionCopy => "Copy",
        IconRole::ActionPaste => "Paste",
        IconRole::ActionCut => "Cut",
        IconRole::ActionUndo => "Undo",
        IconRole::ActionRedo => "Redo",
        IconRole::ActionSearch => "Search",
        IconRole::ActionSettings => "Settings",
        IconRole::ActionEdit => "Edit",
        IconRole::ActionAdd => "Add",
        IconRole::ActionRemove => "Remove",
        IconRole::ActionRefresh => "Refresh",
        IconRole::ActionPrint => "Print",

        // Navigation (Segoe Fluent Icons)
        IconRole::NavBack => "Back",
        IconRole::NavForward => "Forward",
        IconRole::NavUp => "Up",
        IconRole::NavDown => "Down",
        IconRole::NavHome => "Home",
        IconRole::NavMenu => "GlobalNavigationButton",
        IconRole::ChevronStart => "ChevronLeft",
        IconRole::ChevronEnd => "ChevronRight",

        // Files / Places (SHSTOCKICONID)
        IconRole::FileGeneric => "SIID_DOCNOASSOC",
        IconRole::FolderClosed => "SIID_FOLDER",
        IconRole::FolderOpen => "SIID_FOLDEROPEN",
        IconRole::TrashEmpty => "SIID_RECYCLER",
        IconRole::TrashFull => "SIID_RECYCLERFULL",

        // Status
        // StatusBusy: no static Windows icon (no static busy equivalent)
        IconRole::StatusBusy => return None,
        IconRole::StatusCheck => "CheckMark",
        IconRole::StatusError => "SIID_ERROR",

        // System
        IconRole::UserAccount => "SIID_USERS",
        IconRole::Notification => "Ringer",
        IconRole::Help => "SIID_HELP",
        IconRole::Lock => "SIID_LOCK",

        // Message: InfoBar's disc, InfoBarIconBackgroundGlyph (InfoBar_themeresources.xaml at
        // microsoft-ui-xaml 2.7.2), on which `message_symbol_name`'s picture lies
        IconRole::MessageInfo
        | IconRole::MessageWarning
        | IconRole::MessageError
        | IconRole::MessageSuccess => "0xF136",

        _ => return None,
    })
}

/// The freedesktop names a role is loaded by, in order, where it has more
/// than its [`icon_name`]: the first is that name, the later ones stand in
/// where a theme lacks it (KDE spec §2.2). `StatusCheck`: Breeze's
/// `dialog-ok`, then Adwaita's one-colour check `object-select-symbolic`
/// (GN-83.26, measured), then `emblem-default`; a chevron role: GTK's
/// `pan-start-symbolic` or `pan-end-symbolic` (gnome-rows.md GN-77), then the
/// Icon Naming Specification's name whose symbolic icon KDE's menus draw as
/// such an arrow (`go-next-symbolic`, kde-more.md K48); a message role: Kirigami's
/// `emblem-*` icon of its kind, then the dialog role's name of that kind
/// (kde-more.md K118: templates/InlineMessage.qml at kirigami v6.33.0).
/// `StatusBusy` has one name, Breeze's still cog: Adwaita has no busy icon,
/// libadwaita drawing its spinner itself (GN-83.26, GN-57). The animated
/// `process-working` is a separate path (`load_freedesktop_spinner`).
pub(crate) fn freedesktop_names(role: IconRole) -> Option<&'static [&'static str]> {
    match role {
        IconRole::StatusCheck => Some(&["dialog-ok", "object-select-symbolic", "emblem-default"]),
        IconRole::ChevronStart => Some(&["pan-start-symbolic", "go-previous-symbolic"]),
        IconRole::ChevronEnd => Some(&["pan-end-symbolic", "go-next-symbolic"]),
        IconRole::MessageInfo => Some(&["emblem-information", "dialog-information"]),
        IconRole::MessageWarning => Some(&["emblem-warning", "dialog-warning"]),
        IconRole::MessageError => Some(&["emblem-error", "dialog-error"]),
        IconRole::MessageSuccess => Some(&["emblem-success", "object-select-symbolic"]),
        _ => None,
    }
}

#[allow(unreachable_patterns)]
fn freedesktop_name(role: IconRole) -> Option<&'static str> {
    Some(match role {
        // Dialog / Alert
        IconRole::DialogWarning => "dialog-warning",
        IconRole::DialogError => "dialog-error",
        IconRole::DialogInfo => "dialog-information",
        IconRole::DialogQuestion => "dialog-question",
        // Icon Naming Spec 0.8.90 standard name; Adwaita + Breeze both ship
        // `object-select-symbolic`. "emblem-ok" (a legacy GNOME-only emblem,
        // not in the spec) was tried first but is absent from Adwaita.
        IconRole::DialogSuccess => "object-select-symbolic",
        IconRole::Shield => "security-high",

        // Window Controls
        IconRole::WindowClose => "window-close",
        IconRole::WindowMinimize => "window-minimize",
        IconRole::WindowMaximize => "window-maximize",
        IconRole::WindowRestore => "window-restore",

        // Common Actions
        IconRole::ActionSave => "document-save",
        IconRole::ActionDelete => "edit-delete",
        IconRole::ActionCopy => "edit-copy",
        IconRole::ActionPaste => "edit-paste",
        IconRole::ActionCut => "edit-cut",
        IconRole::ActionUndo => "edit-undo",
        IconRole::ActionRedo => "edit-redo",
        IconRole::ActionSearch => "edit-find",
        IconRole::ActionSettings => "preferences-system",
        IconRole::ActionEdit => "document-edit",
        IconRole::ActionAdd => "list-add",
        IconRole::ActionRemove => "list-remove",
        IconRole::ActionRefresh => "view-refresh",
        IconRole::ActionPrint => "document-print",

        // Navigation
        IconRole::NavBack => "go-previous",
        IconRole::NavForward => "go-next",
        IconRole::NavUp => "go-up",
        IconRole::NavDown => "go-down",
        IconRole::NavHome => "go-home",
        IconRole::NavMenu => "open-menu",
        // The first of `freedesktop_names`: GTK's own arrows (gnome-rows.md GN-77).
        IconRole::ChevronStart => "pan-start-symbolic",
        IconRole::ChevronEnd => "pan-end-symbolic",

        // Files / Places
        IconRole::FileGeneric => "text-x-generic",
        IconRole::FolderClosed => "folder",
        IconRole::FolderOpen => "folder-open",
        IconRole::TrashEmpty => "user-trash",
        IconRole::TrashFull => "user-trash-full",

        // Status
        // The first of `freedesktop_names`: Breeze's busy icon, a still cog
        // a spinner turns, and its thin check mark (KDE spec §2.2; K138).
        IconRole::StatusBusy => "process-working-symbolic",
        IconRole::StatusCheck => "dialog-ok",
        IconRole::StatusError => "dialog-error",

        // System
        IconRole::UserAccount => "system-users",
        // KDE convention (Breeze, Oxygen); GNOME themes return None from lookup
        IconRole::Notification => "notification-active",
        IconRole::Help => "help-browser",
        IconRole::Lock => "system-lock-screen",

        // Message: the first of `freedesktop_names`, Kirigami's emblem (K118).
        IconRole::MessageInfo => "emblem-information",
        IconRole::MessageWarning => "emblem-warning",
        IconRole::MessageError => "emblem-error",
        IconRole::MessageSuccess => "emblem-success",

        _ => return None,
    })
}

#[allow(unreachable_patterns)]
fn material_name(role: IconRole) -> Option<&'static str> {
    Some(match role {
        // Dialog / Alert
        IconRole::DialogWarning => "warning",
        IconRole::DialogError => "error",
        IconRole::DialogInfo => "info",
        IconRole::DialogQuestion => "help",
        IconRole::DialogSuccess => "check_circle",
        IconRole::Shield => "shield",

        // Window Controls
        IconRole::WindowClose => "close",
        IconRole::WindowMinimize => "minimize",
        IconRole::WindowMaximize => "crop_square",
        IconRole::WindowRestore => "filter_none",

        // Common Actions
        IconRole::ActionSave => "save",
        IconRole::ActionDelete => "delete",
        IconRole::ActionCopy => "content_copy",
        IconRole::ActionPaste => "content_paste",
        IconRole::ActionCut => "content_cut",
        IconRole::ActionUndo => "undo",
        IconRole::ActionRedo => "redo",
        IconRole::ActionSearch => "search",
        IconRole::ActionSettings => "settings",
        IconRole::ActionEdit => "edit",
        IconRole::ActionAdd => "add",
        IconRole::ActionRemove => "remove",
        IconRole::ActionRefresh => "refresh",
        IconRole::ActionPrint => "print",

        // Navigation
        IconRole::NavBack => "arrow_back",
        IconRole::NavForward => "arrow_forward",
        IconRole::NavUp => "arrow_upward",
        IconRole::NavDown => "arrow_downward",
        IconRole::NavHome => "home",
        IconRole::NavMenu => "menu",
        IconRole::ChevronStart => "chevron_left",
        IconRole::ChevronEnd => "chevron_right",

        // Files / Places
        IconRole::FileGeneric => "description",
        IconRole::FolderClosed => "folder",
        IconRole::FolderOpen => "folder_open",
        IconRole::TrashEmpty => "delete",
        // same as TrashEmpty -- Material has no full-trash variant
        IconRole::TrashFull => "delete",

        // Status
        IconRole::StatusBusy => "progress_activity",
        IconRole::StatusCheck => "check",
        IconRole::StatusError => "error",

        // System
        IconRole::UserAccount => "person",
        IconRole::Notification => "notifications",
        IconRole::Help => "help",
        IconRole::Lock => "lock",

        _ => return None,
    })
}

#[allow(unreachable_patterns)]
fn lucide_name(role: IconRole) -> Option<&'static str> {
    Some(match role {
        // Dialog / Alert
        IconRole::DialogWarning => "triangle-alert",
        IconRole::DialogError => "circle-x",
        IconRole::DialogInfo => "info",
        IconRole::DialogQuestion => "circle-question-mark",
        IconRole::DialogSuccess => "circle-check",
        IconRole::Shield => "shield",

        // Window Controls
        IconRole::WindowClose => "x",
        IconRole::WindowMinimize => "minimize",
        IconRole::WindowMaximize => "square",
        IconRole::WindowRestore => "copy",

        // Common Actions
        IconRole::ActionSave => "save",
        IconRole::ActionDelete => "trash",
        IconRole::ActionCopy => "copy",
        IconRole::ActionPaste => "clipboard-paste",
        IconRole::ActionCut => "scissors",
        IconRole::ActionUndo => "undo-2",
        IconRole::ActionRedo => "redo-2",
        IconRole::ActionSearch => "search",
        IconRole::ActionSettings => "settings",
        IconRole::ActionEdit => "pencil",
        IconRole::ActionAdd => "plus",
        IconRole::ActionRemove => "minus",
        IconRole::ActionRefresh => "refresh-cw",
        IconRole::ActionPrint => "printer",

        // Navigation
        IconRole::NavBack => "chevron-left",
        IconRole::NavForward => "chevron-right",
        IconRole::NavUp => "chevron-up",
        IconRole::NavDown => "chevron-down",
        IconRole::NavHome => "house",
        IconRole::NavMenu => "menu",
        IconRole::ChevronStart => "chevron-left",
        IconRole::ChevronEnd => "chevron-right",

        // Files / Places
        IconRole::FileGeneric => "file",
        IconRole::FolderClosed => "folder-closed",
        IconRole::FolderOpen => "folder-open",
        IconRole::TrashEmpty => "trash",
        // same as TrashEmpty -- Lucide has no full-trash variant
        IconRole::TrashFull => "trash",

        // Status
        IconRole::StatusBusy => "loader",
        IconRole::StatusCheck => "check",
        IconRole::StatusError => "circle-x",

        // System
        IconRole::UserAccount => "user",
        IconRole::Notification => "bell",
        IconRole::Help => "circle-question-mark",
        IconRole::Lock => "lock",

        _ => return None,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    // === IconRole tests ===

    #[test]
    fn icon_role_all_has_48_variants() {
        assert_eq!(IconRole::ALL.len(), 48);
    }

    /// The chevrons' names in every set, GTK's arrows first (gnome-rows.md GN-77); the back and
    /// forward roles keep their arrows.
    #[test]
    fn a_chevron_has_an_icon_in_every_set() {
        for (set, start, end) in [
            (IconSet::SfSymbols, "chevron.backward", "chevron.forward"),
            (IconSet::SegoeFluent, "ChevronLeft", "ChevronRight"),
            (
                IconSet::Freedesktop,
                "pan-start-symbolic",
                "pan-end-symbolic",
            ),
            (IconSet::Material, "chevron_left", "chevron_right"),
            (IconSet::Lucide, "chevron-left", "chevron-right"),
        ] {
            assert_eq!(icon_name(IconRole::ChevronStart, set), Some(start));
            assert_eq!(icon_name(IconRole::ChevronEnd, set), Some(end));
        }
        assert_eq!(
            [IconRole::ChevronStart, IconRole::ChevronEnd].map(freedesktop_names),
            [
                Some(&["pan-start-symbolic", "go-previous-symbolic"][..]),
                Some(&["pan-end-symbolic", "go-next-symbolic"][..]),
            ]
        );
        for (role, arrow) in [
            (IconRole::NavBack, ["Back", "go-previous", "arrow_back"]),
            (
                IconRole::NavForward,
                ["Forward", "go-next", "arrow_forward"],
            ),
        ] {
            let sets = [
                IconSet::SegoeFluent,
                IconSet::Freedesktop,
                IconSet::Material,
            ];
            assert_eq!(sets.map(|set| icon_name(role, set)), arrow.map(Some));
        }
    }

    /// Lucide draws the maximize button as one square and the restore button
    /// as two (backlog 5295); copying keeps its two squares too.
    #[test]
    fn lucide_draws_a_square_and_two_squares_for_the_window_buttons() {
        assert_eq!(
            icon_name(IconRole::WindowMaximize, IconSet::Lucide),
            Some("square")
        );
        assert_eq!(
            icon_name(IconRole::WindowRestore, IconSet::Lucide),
            Some("copy")
        );
        assert_eq!(
            icon_name(IconRole::ActionCopy, IconSet::Lucide),
            Some("copy")
        );
    }

    /// Material draws the two buttons as Lucide does (backlog 5295), with its
    /// own glyphs of one outline and of two; `open_in_full` and
    /// `close_fullscreen` are the arrows of a full screen.
    #[test]
    fn material_draws_a_square_and_two_squares_for_the_window_buttons() {
        assert_eq!(
            icon_name(IconRole::WindowMaximize, IconSet::Material),
            Some("crop_square")
        );
        assert_eq!(
            icon_name(IconRole::WindowRestore, IconSet::Material),
            Some("filter_none")
        );
    }

    /// Windows' InfoBar draws its icon of two glyphs of Segoe Fluent Icons, one
    /// disc for every kind and a symbol of the kind on it (windows.md E140); no
    /// other set has a second picture, and an alert keeps the system's icon.
    #[test]
    fn an_info_bar_s_icon_is_a_disc_and_a_symbol() {
        for (kind, symbol) in [
            (StatusKind::Information, "0xF13F"),
            (StatusKind::Error, "0xF13D"),
            (StatusKind::Warning, "0xF13C"),
            (StatusKind::Success, "0xF13E"),
        ] {
            let disc = icon_name(IconRole::for_message(kind), IconSet::SegoeFluent);
            assert_eq!(disc, Some("0xF136"), "{kind:?}");
            for set in [
                IconSet::SfSymbols,
                IconSet::SegoeFluent,
                IconSet::Freedesktop,
                IconSet::Material,
                IconSet::Lucide,
            ] {
                let want = (set == IconSet::SegoeFluent).then_some(symbol);
                assert_eq!(message_symbol_name(kind, set), want, "{kind:?} {set:?}");
            }
        }
        assert_eq!(
            icon_name(IconRole::DialogError, IconSet::SegoeFluent),
            Some("SIID_ERROR")
        );
    }

    /// KDE spec §2.7: a message's icon is its kind's message role; from a
    /// freedesktop theme Kirigami's emblem, then the dialog role's name of
    /// that kind; in every other set but Segoe the dialog role's icon of that
    /// kind.
    #[test]
    fn a_message_role_is_kirigami_s_emblem_or_the_dialog_role_s_icon() {
        let roles = [
            (
                StatusKind::Information,
                IconRole::MessageInfo,
                IconRole::DialogInfo,
                "emblem-information",
            ),
            (
                StatusKind::Warning,
                IconRole::MessageWarning,
                IconRole::DialogWarning,
                "emblem-warning",
            ),
            (
                StatusKind::Error,
                IconRole::MessageError,
                IconRole::DialogError,
                "emblem-error",
            ),
            (
                StatusKind::Success,
                IconRole::MessageSuccess,
                IconRole::DialogSuccess,
                "emblem-success",
            ),
        ];
        for (kind, message, dialog, emblem) in roles {
            assert_eq!(IconRole::for_message(kind), message);
            assert_eq!(icon_name(message, IconSet::Freedesktop), Some(emblem));
            assert_eq!(
                freedesktop_names(message),
                Some(&[emblem, icon_name(dialog, IconSet::Freedesktop).unwrap()][..])
            );
            for set in [IconSet::SfSymbols, IconSet::Material, IconSet::Lucide] {
                assert_eq!(icon_name(message, set), icon_name(dialog, set), "{set:?}");
            }
            assert_eq!(
                message.name().strip_prefix("message-"),
                dialog.name().strip_prefix("dialog-")
            );
        }
    }

    #[test]
    fn only_the_sourced_roles_mirror_in_rtl() {
        let mirrored: Vec<IconRole> = IconRole::ALL
            .iter()
            .copied()
            .filter(|role| role.mirrors_in_rtl())
            .collect();
        assert_eq!(
            mirrored,
            [
                IconRole::ActionUndo,
                IconRole::ActionRedo,
                IconRole::NavBack,
                IconRole::NavForward,
                IconRole::ChevronStart,
                IconRole::ChevronEnd,
            ]
        );
        assert!(!IconRole::StatusCheck.mirrors_in_rtl());
    }

    #[test]
    fn icon_role_all_contains_every_variant() {
        // Exhaustive match — adding a new IconRole variant without adding it
        // here will cause a compile error (missing match arm). This is valid
        // within the defining crate despite #[non_exhaustive].
        use std::collections::HashSet;
        let all_set: HashSet<IconRole> = IconRole::ALL.iter().copied().collect();
        let check = |role: IconRole| {
            assert!(
                all_set.contains(&role),
                "IconRole::{role:?} missing from ALL array"
            );
        };

        // Exhaustive match forces compiler to catch new variants:
        #[deny(unreachable_patterns)]
        match IconRole::DialogWarning {
            IconRole::DialogWarning
            | IconRole::DialogError
            | IconRole::DialogInfo
            | IconRole::DialogQuestion
            | IconRole::DialogSuccess
            | IconRole::Shield
            | IconRole::WindowClose
            | IconRole::WindowMinimize
            | IconRole::WindowMaximize
            | IconRole::WindowRestore
            | IconRole::ActionSave
            | IconRole::ActionDelete
            | IconRole::ActionCopy
            | IconRole::ActionPaste
            | IconRole::ActionCut
            | IconRole::ActionUndo
            | IconRole::ActionRedo
            | IconRole::ActionSearch
            | IconRole::ActionSettings
            | IconRole::ActionEdit
            | IconRole::ActionAdd
            | IconRole::ActionRemove
            | IconRole::ActionRefresh
            | IconRole::ActionPrint
            | IconRole::NavBack
            | IconRole::NavForward
            | IconRole::NavUp
            | IconRole::NavDown
            | IconRole::NavHome
            | IconRole::NavMenu
            | IconRole::ChevronStart
            | IconRole::ChevronEnd
            | IconRole::FileGeneric
            | IconRole::FolderClosed
            | IconRole::FolderOpen
            | IconRole::TrashEmpty
            | IconRole::TrashFull
            | IconRole::StatusBusy
            | IconRole::StatusCheck
            | IconRole::StatusError
            | IconRole::UserAccount
            | IconRole::Notification
            | IconRole::Help
            | IconRole::Lock
            | IconRole::MessageInfo
            | IconRole::MessageWarning
            | IconRole::MessageError
            | IconRole::MessageSuccess => {}
        }

        // Verify each variant is in ALL:
        check(IconRole::DialogWarning);
        check(IconRole::DialogError);
        check(IconRole::DialogInfo);
        check(IconRole::DialogQuestion);
        check(IconRole::DialogSuccess);
        check(IconRole::Shield);
        check(IconRole::WindowClose);
        check(IconRole::WindowMinimize);
        check(IconRole::WindowMaximize);
        check(IconRole::WindowRestore);
        check(IconRole::ActionSave);
        check(IconRole::ActionDelete);
        check(IconRole::ActionCopy);
        check(IconRole::ActionPaste);
        check(IconRole::ActionCut);
        check(IconRole::ActionUndo);
        check(IconRole::ActionRedo);
        check(IconRole::ActionSearch);
        check(IconRole::ActionSettings);
        check(IconRole::ActionEdit);
        check(IconRole::ActionAdd);
        check(IconRole::ActionRemove);
        check(IconRole::ActionRefresh);
        check(IconRole::ActionPrint);
        check(IconRole::NavBack);
        check(IconRole::NavForward);
        check(IconRole::NavUp);
        check(IconRole::NavDown);
        check(IconRole::NavHome);
        check(IconRole::NavMenu);
        check(IconRole::ChevronStart);
        check(IconRole::ChevronEnd);
        check(IconRole::FileGeneric);
        check(IconRole::FolderClosed);
        check(IconRole::FolderOpen);
        check(IconRole::TrashEmpty);
        check(IconRole::TrashFull);
        check(IconRole::StatusBusy);
        check(IconRole::StatusCheck);
        check(IconRole::StatusError);
        check(IconRole::UserAccount);
        check(IconRole::Notification);
        check(IconRole::Help);
        check(IconRole::Lock);
        check(IconRole::MessageInfo);
        check(IconRole::MessageWarning);
        check(IconRole::MessageError);
        check(IconRole::MessageSuccess);
    }

    #[test]
    fn icon_role_all_no_duplicates() {
        let all = IconRole::ALL;
        for (i, role) in all.iter().enumerate() {
            for (j, other) in all.iter().enumerate() {
                if i != j {
                    assert_ne!(role, other, "Duplicate at index {i} and {j}");
                }
            }
        }
    }

    #[test]
    fn icon_role_derives_copy_clone() {
        let role = IconRole::ActionCopy;
        let copied1 = role;
        let copied2 = role;
        assert_eq!(role, copied1);
        assert_eq!(role, copied2);
    }

    #[test]
    fn icon_role_derives_debug() {
        let s = format!("{:?}", IconRole::DialogWarning);
        assert!(s.contains("DialogWarning"));
    }

    #[test]
    fn icon_role_derives_hash() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(IconRole::ActionSave);
        set.insert(IconRole::ActionDelete);
        assert_eq!(set.len(), 2);
        assert!(set.contains(&IconRole::ActionSave));
    }

    // === IconData tests ===

    #[test]
    fn icon_data_svg_construct_and_match() {
        let data = IconData::Svg(Cow::Borrowed(b"<svg></svg>"));
        assert_eq!(data.bytes(), b"<svg></svg>");
        match data {
            IconData::Svg(ref cow) => assert_eq!(cow.as_ref(), b"<svg></svg>"),
            _ => panic!("Expected Svg variant"),
        }
    }

    #[test]
    fn icon_data_rgba_construct_and_match() {
        let pixels = vec![255, 0, 0, 255]; // 1 red pixel
        let data = IconData::rgba(1, 1, pixels.clone()).unwrap();
        match data {
            IconData::Rgba(rgba) => {
                assert_eq!(rgba.width(), 1);
                assert_eq!(rgba.height(), 1);
                assert_eq!(rgba.data(), pixels.as_slice());
                assert_eq!(rgba.into_data(), pixels);
            }
            _ => panic!("Expected Rgba variant"),
        }
    }

    #[test]
    fn icon_data_rgba_rejects_a_buffer_of_the_wrong_length() {
        assert_eq!(IconData::rgba(16, 16, vec![]), None);
        assert_eq!(IconData::rgba(1, 1, vec![0; 3]), None);
        assert_eq!(IconData::rgba(1, 1, vec![0; 5]), None);
        assert_eq!(IconData::rgba(2, 3, vec![0; 2 * 3 * 4 - 1]), None);
        assert!(IconData::rgba(2, 3, vec![0; 2 * 3 * 4]).is_some());
        assert!(IconData::rgba(0, 0, vec![]).is_some());
    }

    #[test]
    fn icon_data_rgba_rejects_an_overflowing_size() {
        assert_eq!(IconData::rgba(u32::MAX, u32::MAX, vec![]), None);
    }

    #[cfg(feature = "toml")]
    #[test]
    fn icon_data_rgba_serializes_as_before() {
        let icon = IconData::rgba(1, 1, vec![255, 0, 0, 255]).unwrap();
        let json = serde_json::to_string(&icon).unwrap();
        assert_eq!(
            json,
            r#"{"Rgba":{"width":1,"height":1,"data":[255,0,0,255]}}"#
        );
        let back: IconData = serde_json::from_str(&json).unwrap();
        assert_eq!(back, icon);

        let toml_text = toml::to_string(&icon).unwrap();
        let back: IconData = toml::from_str(&toml_text).unwrap();
        assert_eq!(back, icon);
    }

    #[cfg(feature = "toml")]
    #[test]
    fn icon_data_rgba_deserialize_rejects_a_short_buffer() {
        let json = r#"{"Rgba":{"width":16,"height":16,"data":[0,0,0,0]}}"#;
        let err = serde_json::from_str::<IconData>(json).unwrap_err();
        assert!(
            err.to_string().contains("16 x 16 x 4"),
            "unexpected error: {err}"
        );

        let toml_text = "[Rgba]\nwidth = 16\nheight = 16\ndata = [0, 0, 0, 0]\n";
        let err = toml::from_str::<IconData>(toml_text).unwrap_err();
        assert!(
            err.to_string().contains("16 x 16 x 4"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn icon_data_derives_debug() {
        let data = IconData::Svg(Cow::Borrowed(b""));
        let s = format!("{:?}", data);
        assert!(s.contains("Svg"));
    }

    #[test]
    fn icon_data_derives_clone() {
        let data = IconData::rgba(16, 16, vec![0; 16 * 16 * 4]).unwrap();
        let cloned = data.clone();
        assert_eq!(data, cloned);
    }

    #[test]
    fn icon_data_derives_eq() {
        let a = IconData::Svg(Cow::Borrowed(b"<svg/>"));
        let b = IconData::Svg(Cow::Owned(b"<svg/>".to_vec()));
        assert_eq!(a, b);

        let c = IconData::Svg(Cow::Borrowed(b"<other/>"));
        assert_ne!(a, c);
    }

    // === IconSet tests ===

    #[test]
    fn icon_set_from_name_sf_symbols() {
        assert_eq!(IconSet::from_name("sf-symbols"), Some(IconSet::SfSymbols));
    }

    #[test]
    fn icon_set_from_name_segoe_fluent() {
        assert_eq!(
            IconSet::from_name("segoe-fluent"),
            Some(IconSet::SegoeFluent)
        );
    }

    #[test]
    fn icon_set_from_name_freedesktop() {
        assert_eq!(
            IconSet::from_name("freedesktop"),
            Some(IconSet::Freedesktop)
        );
    }

    #[test]
    fn icon_set_from_name_material() {
        assert_eq!(IconSet::from_name("material"), Some(IconSet::Material));
    }

    #[test]
    fn icon_set_from_name_lucide() {
        assert_eq!(IconSet::from_name("lucide"), Some(IconSet::Lucide));
    }

    #[test]
    fn icon_set_from_name_unknown() {
        assert_eq!(IconSet::from_name("unknown"), None);
    }

    #[test]
    fn icon_set_name_sf_symbols() {
        assert_eq!(IconSet::SfSymbols.name(), "sf-symbols");
    }

    #[test]
    fn icon_set_name_segoe_fluent() {
        assert_eq!(IconSet::SegoeFluent.name(), "segoe-fluent");
    }

    #[test]
    fn icon_set_name_freedesktop() {
        assert_eq!(IconSet::Freedesktop.name(), "freedesktop");
    }

    #[test]
    fn icon_set_name_material() {
        assert_eq!(IconSet::Material.name(), "material");
    }

    #[test]
    fn icon_set_name_lucide() {
        assert_eq!(IconSet::Lucide.name(), "lucide");
    }

    #[test]
    fn icon_set_from_name_name_round_trip() {
        let sets = [
            IconSet::SfSymbols,
            IconSet::SegoeFluent,
            IconSet::Freedesktop,
            IconSet::Material,
            IconSet::Lucide,
        ];
        for set in &sets {
            let name = set.name();
            let parsed = IconSet::from_name(name);
            assert_eq!(parsed, Some(*set), "Round-trip failed for {:?}", set);
        }
    }

    #[test]
    fn icon_set_derives_copy_clone() {
        let set = IconSet::Material;
        let copied1 = set;
        let copied2 = set;
        assert_eq!(set, copied1);
        assert_eq!(set, copied2);
    }

    #[test]
    fn icon_set_derives_hash() {
        use std::collections::HashSet;
        let mut map = HashSet::new();
        map.insert(IconSet::SfSymbols);
        map.insert(IconSet::Lucide);
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn icon_set_derives_debug() {
        let s = format!("{:?}", IconSet::Freedesktop);
        assert!(s.contains("Freedesktop"));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn icon_set_serde_round_trip() {
        let set = IconSet::SfSymbols;
        let json = serde_json::to_string(&set).unwrap();
        let deserialized: IconSet = serde_json::from_str(&json).unwrap();
        assert_eq!(set, deserialized);
    }

    // === icon_name() tests ===

    #[test]
    fn icon_name_sf_symbols_action_copy() {
        assert_eq!(
            icon_name(IconRole::ActionCopy, IconSet::SfSymbols),
            Some("doc.on.doc")
        );
    }

    #[test]
    fn icon_name_segoe_action_copy() {
        assert_eq!(
            icon_name(IconRole::ActionCopy, IconSet::SegoeFluent),
            Some("Copy")
        );
    }

    #[test]
    fn icon_name_freedesktop_action_copy() {
        assert_eq!(
            icon_name(IconRole::ActionCopy, IconSet::Freedesktop),
            Some("edit-copy")
        );
    }

    #[test]
    fn icon_name_material_action_copy() {
        assert_eq!(
            icon_name(IconRole::ActionCopy, IconSet::Material),
            Some("content_copy")
        );
    }

    #[test]
    fn icon_name_lucide_action_copy() {
        assert_eq!(
            icon_name(IconRole::ActionCopy, IconSet::Lucide),
            Some("copy")
        );
    }

    #[test]
    fn icon_name_sf_symbols_dialog_warning() {
        assert_eq!(
            icon_name(IconRole::DialogWarning, IconSet::SfSymbols),
            Some("exclamationmark.triangle.fill")
        );
    }

    // None cases for known gaps
    #[test]
    fn icon_name_sf_symbols_folder_open_is_none() {
        assert_eq!(icon_name(IconRole::FolderOpen, IconSet::SfSymbols), None);
    }

    #[test]
    fn icon_name_sf_symbols_trash_full() {
        assert_eq!(
            icon_name(IconRole::TrashFull, IconSet::SfSymbols),
            Some("trash.fill")
        );
    }

    #[test]
    fn icon_name_sf_symbols_status_busy_is_none() {
        assert_eq!(icon_name(IconRole::StatusBusy, IconSet::SfSymbols), None);
    }

    #[test]
    fn icon_name_sf_symbols_window_restore() {
        assert_eq!(
            icon_name(IconRole::WindowRestore, IconSet::SfSymbols),
            Some("arrow.down.right.and.arrow.up.left")
        );
    }

    #[test]
    fn icon_name_segoe_dialog_success() {
        assert_eq!(
            icon_name(IconRole::DialogSuccess, IconSet::SegoeFluent),
            Some("CheckMark")
        );
    }

    #[test]
    fn icon_name_segoe_status_busy_is_none() {
        assert_eq!(icon_name(IconRole::StatusBusy, IconSet::SegoeFluent), None);
    }

    #[test]
    fn icon_name_freedesktop_notification() {
        assert_eq!(
            icon_name(IconRole::Notification, IconSet::Freedesktop),
            Some("notification-active")
        );
    }

    #[test]
    fn icon_name_freedesktop_dialog_success() {
        // Must be the Icon Naming Spec 0.8.90 standard name "object-select"
        // (Adwaita ships it; "emblem-ok" is a legacy GNOME emblem that
        // Adwaita does not ship and is not in the spec).
        assert_eq!(
            icon_name(IconRole::DialogSuccess, IconSet::Freedesktop),
            Some("object-select-symbolic")
        );
    }

    #[test]
    fn icon_name_freedesktop_status_busy() {
        // Breeze's still cog alone: Adwaita has no busy icon (GN-83.26), its
        // three still dots `content-loading-symbolic` not standing in for one.
        assert_eq!(
            icon_name(IconRole::StatusBusy, IconSet::Freedesktop),
            Some("process-working-symbolic")
        );
        assert_eq!(freedesktop_names(IconRole::StatusBusy), None);
    }

    #[test]
    fn a_role_s_names_start_with_its_name() {
        for &role in IconRole::ALL {
            if let Some(names) = freedesktop_names(role) {
                assert_eq!(
                    names.first().copied(),
                    icon_name(role, IconSet::Freedesktop),
                    "{role:?}"
                );
            }
        }
        assert_eq!(
            freedesktop_names(IconRole::StatusCheck),
            Some(&["dialog-ok", "object-select-symbolic", "emblem-default"][..])
        );
    }

    #[test]
    fn icon_name_material_trash_full() {
        assert_eq!(
            icon_name(IconRole::TrashFull, IconSet::Material),
            Some("delete")
        );
    }

    #[test]
    fn icon_name_lucide_trash_full() {
        assert_eq!(
            icon_name(IconRole::TrashFull, IconSet::Lucide),
            Some("trash")
        );
    }

    // Spot-check across all 5 icon sets for multiple roles
    #[test]
    fn icon_name_spot_check_dialog_error() {
        assert_eq!(
            icon_name(IconRole::DialogError, IconSet::SfSymbols),
            Some("xmark.circle.fill")
        );
        assert_eq!(
            icon_name(IconRole::DialogError, IconSet::SegoeFluent),
            Some("SIID_ERROR")
        );
        assert_eq!(
            icon_name(IconRole::DialogError, IconSet::Freedesktop),
            Some("dialog-error")
        );
        assert_eq!(
            icon_name(IconRole::DialogError, IconSet::Material),
            Some("error")
        );
        assert_eq!(
            icon_name(IconRole::DialogError, IconSet::Lucide),
            Some("circle-x")
        );
    }

    #[test]
    fn icon_name_spot_check_nav_home() {
        assert_eq!(
            icon_name(IconRole::NavHome, IconSet::SfSymbols),
            Some("house")
        );
        assert_eq!(
            icon_name(IconRole::NavHome, IconSet::SegoeFluent),
            Some("Home")
        );
        assert_eq!(
            icon_name(IconRole::NavHome, IconSet::Freedesktop),
            Some("go-home")
        );
        assert_eq!(
            icon_name(IconRole::NavHome, IconSet::Material),
            Some("home")
        );
        assert_eq!(icon_name(IconRole::NavHome, IconSet::Lucide), Some("house"));
    }

    // Count test: verify expected Some/None count for each icon set
    #[test]
    fn icon_name_sf_symbols_expected_count() {
        // SF Symbols: 48 - 2 None (FolderOpen, StatusBusy) = 46 Some
        let some_count = IconRole::ALL
            .iter()
            .filter(|r| icon_name(**r, IconSet::SfSymbols).is_some())
            .count();
        assert_eq!(some_count, 46, "SF Symbols should have 46 mappings");
    }

    #[test]
    fn icon_name_segoe_expected_count() {
        // Segoe: 48 - 1 None (StatusBusy) = 47 Some
        let some_count = IconRole::ALL
            .iter()
            .filter(|r| icon_name(**r, IconSet::SegoeFluent).is_some())
            .count();
        assert_eq!(some_count, 47, "Segoe Fluent should have 47 mappings");
    }

    #[test]
    fn icon_name_freedesktop_expected_count() {
        // Freedesktop: all 48 roles mapped
        let some_count = IconRole::ALL
            .iter()
            .filter(|r| icon_name(**r, IconSet::Freedesktop).is_some())
            .count();
        assert_eq!(some_count, 48, "Freedesktop should have 48 mappings");
    }

    #[test]
    fn icon_name_material_expected_count() {
        // Material: all 48 roles mapped
        let some_count = IconRole::ALL
            .iter()
            .filter(|r| icon_name(**r, IconSet::Material).is_some())
            .count();
        assert_eq!(some_count, 48, "Material should have 48 mappings");
    }

    #[test]
    fn icon_name_lucide_expected_count() {
        // Lucide: all 48 roles mapped
        let some_count = IconRole::ALL
            .iter()
            .filter(|r| icon_name(**r, IconSet::Lucide).is_some())
            .count();
        assert_eq!(some_count, 48, "Lucide should have 48 mappings");
    }

    // === IconProvider trait tests ===

    #[test]
    fn icon_provider_is_object_safe() {
        // Box<dyn IconProvider> must compile and be usable
        let provider: Box<dyn IconProvider> = Box::new(IconRole::ActionCopy);
        let debug_str = format!("{:?}", provider);
        assert!(
            debug_str.contains("ActionCopy"),
            "Debug should print variant name"
        );
    }

    #[test]
    fn icon_role_provider_icon_name() {
        // IconRole::ActionCopy should return "content_copy" for Material via IconProvider
        let role = IconRole::ActionCopy;
        let name = IconProvider::icon_name(&role, IconSet::Material);
        assert_eq!(name, Some("content_copy"));
    }

    #[test]
    fn icon_role_provider_icon_name_sf_symbols() {
        let role = IconRole::ActionCopy;
        let name = IconProvider::icon_name(&role, IconSet::SfSymbols);
        assert_eq!(name, Some("doc.on.doc"));
    }

    #[test]
    #[cfg(feature = "material-icons")]
    fn icon_role_provider_icon_svg_material() {
        let role = IconRole::ActionCopy;
        let svg = IconProvider::icon_svg(&role, IconSet::Material);
        assert!(svg.is_some(), "Material SVG should be Some");
        let cow = svg.unwrap();
        let content = std::str::from_utf8(&cow).expect("valid UTF-8");
        assert!(content.contains("<svg"), "should contain <svg tag");
    }

    #[test]
    fn icon_role_provider_icon_svg_non_bundled() {
        // SfSymbols is not a bundled set, so icon_svg should return None
        let role = IconRole::ActionCopy;
        let svg = IconProvider::icon_svg(&role, IconSet::SfSymbols);
        assert!(svg.is_none(), "SfSymbols should not have bundled SVGs");
    }

    #[test]
    fn icon_role_provider_all_roles() {
        // All 48 IconRole variants implement IconProvider -- iterate and call icon_name
        for role in IconRole::ALL {
            // All 48 roles are mapped for Material
            let _name = IconProvider::icon_name(role, IconSet::Material);
            // Just verifying it doesn't panic
        }
    }

    #[test]
    fn icon_provider_dyn_dispatch() {
        // Call icon_name and icon_svg through &dyn IconProvider
        let role = IconRole::ActionCopy;
        let provider: &dyn IconProvider = &role;
        let name = provider.icon_name(IconSet::Material);
        assert_eq!(name, Some("content_copy"));
        let svg = provider.icon_svg(IconSet::SfSymbols);
        assert!(svg.is_none(), "SfSymbols should not have bundled SVGs");
    }

    // === Coverage tests ===

    fn known_gaps() -> &'static [(IconSet, IconRole)] {
        &[
            (IconSet::SfSymbols, IconRole::FolderOpen),
            (IconSet::SfSymbols, IconRole::StatusBusy),
            (IconSet::SegoeFluent, IconRole::StatusBusy),
        ]
    }

    #[test]
    fn no_unexpected_icon_gaps() {
        let gaps = known_gaps();
        let system_sets = [
            IconSet::SfSymbols,
            IconSet::SegoeFluent,
            IconSet::Freedesktop,
        ];
        for &set in &system_sets {
            for role in IconRole::ALL.iter().copied() {
                let is_known_gap = gaps.contains(&(set, role));
                let is_mapped = icon_name(role, set).is_some();
                if !is_known_gap {
                    assert!(
                        is_mapped,
                        "{role:?} has no mapping for {set:?} and is not in known_gaps()"
                    );
                }
            }
        }
    }

    #[test]
    #[cfg(all(feature = "material-icons", feature = "lucide-icons"))]
    fn all_roles_have_bundled_svg() {
        use crate::bundled_icon_svg;
        for set in [IconSet::Material, IconSet::Lucide] {
            for role in IconRole::ALL.iter().copied() {
                assert!(
                    bundled_icon_svg(role, set).is_some(),
                    "{role:?} has no bundled SVG for {set:?}"
                );
            }
        }
    }

    /// Exhaustive icon_name() coverage: Material, Lucide, and Freedesktop map ALL 48,
    /// Segoe maps at least 41, SF Symbols maps at least 40.
    #[test]
    fn icon_name_exhaustive_all_sets() {
        // Material: all 48
        for role in IconRole::ALL.iter().copied() {
            assert!(
                icon_name(role, IconSet::Material).is_some(),
                "Material must map {role:?} to Some"
            );
        }
        // Lucide: all 48
        for role in IconRole::ALL.iter().copied() {
            assert!(
                icon_name(role, IconSet::Lucide).is_some(),
                "Lucide must map {role:?} to Some"
            );
        }
        // Freedesktop: all 48
        for role in IconRole::ALL.iter().copied() {
            assert!(
                icon_name(role, IconSet::Freedesktop).is_some(),
                "Freedesktop must map {role:?} to Some"
            );
        }
        // Segoe: at least 41 (StatusBusy is None)
        let segoe_count = IconRole::ALL
            .iter()
            .filter(|r| icon_name(**r, IconSet::SegoeFluent).is_some())
            .count();
        assert!(
            segoe_count >= 41,
            "Segoe should map at least 41 roles, got {segoe_count}"
        );
        // SF Symbols: at least 40 (FolderOpen and StatusBusy are None)
        let sf_count = IconRole::ALL
            .iter()
            .filter(|r| icon_name(**r, IconSet::SfSymbols).is_some())
            .count();
        assert!(
            sf_count >= 40,
            "SfSymbols should map at least 40 roles, got {sf_count}"
        );
    }

    /// Verify icon_name returns non-empty strings for all mapped roles.
    #[test]
    fn icon_name_returns_nonempty_strings() {
        let all_sets = [
            IconSet::SfSymbols,
            IconSet::SegoeFluent,
            IconSet::Freedesktop,
            IconSet::Material,
            IconSet::Lucide,
        ];
        for set in all_sets {
            for role in IconRole::ALL.iter().copied() {
                if let Some(name) = icon_name(role, set) {
                    assert!(
                        !name.is_empty(),
                        "icon_name({role:?}, {set:?}) returned empty string"
                    );
                }
            }
        }
    }

    // === IconSet drift-guard test (ICON-06) ===

    #[test]
    fn icon_set_name_round_trip() {
        // Drift-guard: if a new IconSet variant is added without updating
        // from_name(), this test fails.
        let all_sets = [
            IconSet::SfSymbols,
            IconSet::SegoeFluent,
            IconSet::Freedesktop,
            IconSet::Material,
            IconSet::Lucide,
        ];
        for set in all_sets {
            assert_eq!(
                IconSet::from_name(set.name()),
                Some(set),
                "IconSet::{:?}.name() = {:?} did not round-trip through from_name()",
                set,
                set.name()
            );
        }
    }

    // === IconRole::name() tests (ICON-07) ===

    #[test]
    fn icon_role_name_returns_kebab_case() {
        assert_eq!(IconRole::ActionSave.name(), "action-save");
        assert_eq!(IconRole::DialogWarning.name(), "dialog-warning");
        assert_eq!(IconRole::WindowClose.name(), "window-close");
        assert_eq!(IconRole::NavBack.name(), "nav-back");
        assert_eq!(IconRole::FileGeneric.name(), "file-generic");
        assert_eq!(IconRole::StatusBusy.name(), "status-busy");
        assert_eq!(IconRole::UserAccount.name(), "user-account");
        assert_eq!(IconRole::Shield.name(), "shield");
        assert_eq!(IconRole::Notification.name(), "notification");
        assert_eq!(IconRole::Help.name(), "help");
        assert_eq!(IconRole::Lock.name(), "lock");
    }

    #[test]
    fn icon_role_display_delegates_to_name() {
        for role in IconRole::ALL {
            assert_eq!(
                format!("{role}"),
                role.name(),
                "Display for IconRole::{:?} should delegate to name()",
                role
            );
        }
    }

    // === IconSet serde-vs-name cross-check (GAP-5) ===

    #[cfg(feature = "serde")]
    #[test]
    fn icon_set_serde_matches_name() {
        let all_sets = [
            IconSet::SfSymbols,
            IconSet::SegoeFluent,
            IconSet::Freedesktop,
            IconSet::Material,
            IconSet::Lucide,
        ];
        for set in all_sets {
            let serialized = serde_json::to_string(&set)
                .unwrap_or_else(|e| panic!("failed to serialize {set:?}: {e}"));
            let trimmed = serialized.trim_matches('"');
            assert_eq!(
                trimmed,
                set.name(),
                "serde serialization of {set:?} ({trimmed:?}) does not match name() ({:?})",
                set.name()
            );
        }
    }

    // === IconData::bytes() accessor test ===

    #[test]
    fn icon_data_bytes_accessor() {
        let svg = IconData::Svg(Cow::Borrowed(b"<svg/>"));
        assert_eq!(svg.bytes(), b"<svg/>");

        let rgba = IconData::rgba(1, 1, vec![1, 2, 3, 4]).unwrap();
        assert_eq!(rgba.bytes(), &[1, 2, 3, 4]);
    }
}
