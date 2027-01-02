//! The two query levels: the resolve-time [`ThemeContext`] and the draw-loop
//! [`StyleQuery`] with its widget state and variant axes.

use crate::roles::StatusKind;

/// The runtime environment a [`Theme`](crate::Theme) is resolved for: colour
/// scheme, contrast, motion, accessibility flags, window activation, text
/// scale, and reading direction.
///
/// Pass a `ThemeContext` to [`Theme::resolve`](crate::Theme::resolve), or let
/// [`Theme::resolve_current`](crate::Theme::resolve_current) use the context
/// stored on the theme (populated from the OS by
/// [`Theme::from_system`](crate::Theme::from_system)). `Default` returns
/// [`ThemeContext::light`] (`window_active: true`, `text_scale: 1.0`).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct ThemeContext {
    /// Light or dark.
    pub scheme: Scheme,
    /// The contrast level.
    pub contrast: Contrast,
    /// The motion preference.
    pub motion: MotionPreference,
    /// The reduce-transparency setting. The macOS presets follow it where
    /// [`backdrop_blur`](Self::backdrop_blur) is on, and no other preset
    /// follows it.
    pub reduced_transparency: bool,
    /// Whether the application itself blurs what lies behind a panel or a
    /// title bar (`false` by default). No reader sets it, since only the
    /// application knows.
    ///
    /// On, with [`reduced_transparency`](Self::reduced_transparency) off, the
    /// macOS presets state the translucent look of the menu, the popover, the
    /// dialog and the title bar; otherwise the opaque one, which Reduce
    /// Transparency gives. The translucent look is right over such a blur
    /// alone: without it the content behind a panel is read through it. No
    /// other preset follows this.
    #[cfg_attr(feature = "serde", serde(default))]
    pub backdrop_blur: bool,
    /// The bold-text setting. No reader sets it and no preset follows it:
    /// macOS has no such setting (measured/macos-rows.md MAC-55.1, MAC-56.5).
    pub bold_text: bool,
    /// The button-shapes setting: macOS' "Show toolbar button shapes", up to
    /// macOS 26, which outlines the toolbar's buttons of `macos-monterey`,
    /// and its "Show borders" from macOS 27 on, which gives every control of
    /// `macos-golden-gate` a line. No other preset follows it.
    pub button_shapes: bool,
    /// The differentiate-without-colour setting (macOS): the macOS presets
    /// show the marks of a switch's states
    /// ([`show_state_glyphs`](crate::SwitchWidget::show_state_glyphs)), and
    /// no other preset follows it.
    pub differentiate_without_color: bool,
    /// Whether the window is active (`true` by default).
    pub window_active: bool,
    /// Text scale multiplier (default `1.0`; [`with_text_scale`](Self::with_text_scale)
    /// and resolution clamp it to `0.5..=4.0` and treat a non-finite value as
    /// `1.0`).
    pub text_scale: f32,
    /// The text scale the X11 session's font size (`Xft.dpi`) holds already;
    /// `None` (the default) where it holds none or this is not known. A
    /// toolkit whose window stands on X11 takes its scale from that font
    /// size, so resolution then divides [`text_scale`](Self::text_scale) by
    /// this one, and the text is not scaled twice: where
    /// [`display_backend`](Self::display_backend) is
    /// [`X11`](DisplayBackend::X11), and where no backend is told and the
    /// session's type (`$XDG_SESSION_TYPE`) is `x11`. A value that is not
    /// finite and above 0 is none.
    ///
    /// For a reader to set beside the system's scale. An application that
    /// multiplies `text_scale` by a zoom of its own leaves this as it is:
    /// the system's 1.5 with a zoom of 1.2 is 1.8, of which 1.2 is left on
    /// X11. A resolved theme's context has `None` here where resolution took
    /// it out of `text_scale`.
    #[cfg_attr(feature = "serde", serde(default))]
    pub x11_font_text_scale: Option<f32>,
    /// What draws the window on Linux; `None` (the default) where the
    /// program does not tell it, and on the other systems. It decides only
    /// whether [`x11_font_text_scale`](Self::x11_font_text_scale) counts.
    /// Tell it in a program that runs on X11 in a Wayland session, as
    /// nothing else says so.
    #[cfg_attr(feature = "serde", serde(default))]
    pub display_backend: Option<DisplayBackend>,
    /// The reading direction.
    pub direction: Direction,
    /// The scale of the display the window stands on, physical pixels per
    /// logical pixel; `None` (the default) where the program does not tell
    /// it. `kde-breeze` lays its lines by it: where the system hints its
    /// fonts with the style medium or full
    /// ([`TextRendering::hinting`](crate::TextRendering::hinting)), Qt takes a
    /// font's ascent and descent in whole pixels at the scale 1 and at no
    /// other, so the lines are some a pixel lower or higher there.
    #[cfg_attr(feature = "serde", serde(default))]
    pub display_scale: Option<f32>,
    /// The direction of a title bar that the window manager draws by its own
    /// locale, not by the application's: KWin's (kde-more.md K972: a KWin in
    /// a right-to-left locale mirrors the whole bar, whatever the
    /// application's direction; the application's direction mirrors
    /// nothing).
    ///
    /// `None` (the default): the application's [`direction`](Self::direction).
    /// That is right where the application and the window manager run in the
    /// session's locale; this is assumed, not measured. Set it where the
    /// application's direction is not its session's (an in-app language
    /// choice).
    ///
    /// No reader fills it: which of KWin's language, its translations or
    /// LANG turns the direction is not settled (K972), and the window
    /// manager's environment is not the application's. Presets whose title
    /// bar the application draws in its own direction need it only where an
    /// application imitates such a window manager.
    /// [`title_bar_direction`](Self::title_bar_direction) gives the direction
    /// in use.
    #[cfg_attr(feature = "serde", serde(default))]
    pub decoration_direction: Option<Direction>,
}

/// The smallest text scale (spec §3, `ThemeContext::text_scale`).
pub(crate) const TEXT_SCALE_MIN: f32 = 0.5;
/// The largest text scale (spec §3, `ThemeContext::text_scale`).
pub(crate) const TEXT_SCALE_MAX: f32 = 4.0;
/// The default text scale (spec §3, `ThemeContext::text_scale`).
pub(crate) const TEXT_SCALE_DEFAULT: f32 = 1.0;

/// `scale` clamped to `0.5..=4.0`, or the default 1.0 where it is not finite
/// (spec §3, `ThemeContext::text_scale`; §6, resolution step 1).
pub(crate) fn sanitized_text_scale(scale: f32) -> f32 {
    if scale.is_finite() {
        scale.clamp(TEXT_SCALE_MIN, TEXT_SCALE_MAX)
    } else {
        TEXT_SCALE_DEFAULT
    }
}

impl Default for ThemeContext {
    fn default() -> Self {
        Self {
            scheme: Scheme::Light,
            contrast: Contrast::Normal,
            motion: MotionPreference::Full,
            reduced_transparency: false,
            backdrop_blur: false,
            bold_text: false,
            button_shapes: false,
            differentiate_without_color: false,
            window_active: true,
            text_scale: TEXT_SCALE_DEFAULT,
            x11_font_text_scale: None,
            display_backend: None,
            direction: Direction::Ltr,
            display_scale: None,
            decoration_direction: None,
        }
    }
}

impl ThemeContext {
    /// The default context: light, normal contrast, full motion, active
    /// window, text scale 1.0, left to right.
    #[must_use]
    pub fn light() -> Self {
        Self::default()
    }

    /// The default context with the dark scheme.
    #[must_use]
    pub fn dark() -> Self {
        Self::default().with_scheme(Scheme::Dark)
    }

    /// This context with `scheme`.
    #[must_use]
    pub fn with_scheme(mut self, scheme: Scheme) -> Self {
        self.scheme = scheme;
        self
    }

    /// This context with `contrast`.
    #[must_use]
    pub fn with_contrast(mut self, contrast: Contrast) -> Self {
        self.contrast = contrast;
        self
    }

    /// This context with `motion`.
    #[must_use]
    pub fn with_motion(mut self, motion: MotionPreference) -> Self {
        self.motion = motion;
        self
    }

    /// This context with the reduce-transparency setting.
    #[must_use]
    pub fn with_reduced_transparency(mut self, on: bool) -> Self {
        self.reduced_transparency = on;
        self
    }

    /// This context with the application's own blur behind its panels and its
    /// title bar, [`backdrop_blur`](Self::backdrop_blur).
    #[must_use]
    pub fn with_backdrop_blur(mut self, on: bool) -> Self {
        self.backdrop_blur = on;
        self
    }

    /// This context with the bold-text setting.
    #[must_use]
    pub fn with_bold_text(mut self, on: bool) -> Self {
        self.bold_text = on;
        self
    }

    /// This context with the button-shapes setting.
    #[must_use]
    pub fn with_button_shapes(mut self, on: bool) -> Self {
        self.button_shapes = on;
        self
    }

    /// This context with the differentiate-without-colour setting.
    #[must_use]
    pub fn with_differentiate_without_color(mut self, on: bool) -> Self {
        self.differentiate_without_color = on;
        self
    }

    /// This context with the window's active state.
    #[must_use]
    pub fn with_window_active(mut self, active: bool) -> Self {
        self.window_active = active;
        self
    }

    /// This context with the text scale `scale`, clamped to `0.5..=4.0`; a
    /// value that is not finite gives the default, 1.0.
    /// [`x11_font_text_scale`](Self::x11_font_text_scale) stays.
    #[must_use]
    pub fn with_text_scale(mut self, scale: f32) -> Self {
        self.text_scale = sanitized_text_scale(scale);
        self
    }

    /// This context with what draws the window,
    /// [`display_backend`](Self::display_backend).
    #[must_use]
    pub fn with_display_backend(mut self, backend: DisplayBackend) -> Self {
        self.display_backend = Some(backend);
        self
    }

    /// The text scale a theme applies: [`text_scale`](Self::text_scale)
    /// sanitized, divided by the one the window's X11 font size holds
    /// already ([`x11_font_text_scale`](Self::x11_font_text_scale)).
    /// `session_type` gives `$XDG_SESSION_TYPE`, asked only where it decides.
    pub(crate) fn applied_text_scale(&self, session_type: impl FnOnce() -> Option<String>) -> f32 {
        let scale = sanitized_text_scale(self.text_scale);
        match self.held_text_scale(session_type) {
            Some(held) => sanitized_text_scale(scale / held),
            None => scale,
        }
    }

    /// What the window's X11 font size holds of the text scale
    /// ([`x11_font_text_scale`](Self::x11_font_text_scale)): `None` where it
    /// holds none and where the window does not stand on X11.
    /// `session_type` as in [`applied_text_scale`](Self::applied_text_scale).
    pub(crate) fn held_text_scale(
        &self,
        session_type: impl FnOnce() -> Option<String>,
    ) -> Option<f32> {
        let on_x11 = || match self.display_backend {
            Some(backend) => backend == DisplayBackend::X11,
            None => session_type().as_deref() == Some("x11"),
        };
        self.x11_font_text_scale
            .filter(|held| held.is_finite() && *held > 0.0 && on_x11())
    }

    /// This context with `direction`.
    #[must_use]
    pub fn with_direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// This context with the scale of the window's display, physical pixels
    /// per logical pixel; a value that is not finite and above 0 is no scale
    /// and tells none.
    #[must_use]
    pub fn with_display_scale(mut self, scale: f32) -> Self {
        self.display_scale = (scale.is_finite() && scale > 0.0).then_some(scale);
        self
    }

    /// This context with the window manager's title bar direction,
    /// [`decoration_direction`](Self::decoration_direction).
    #[must_use]
    pub fn with_decoration_direction(mut self, direction: Direction) -> Self {
        self.decoration_direction = Some(direction);
        self
    }

    /// The direction a window manager's title bar is laid out in:
    /// [`decoration_direction`](Self::decoration_direction), or else the
    /// application's [`direction`](Self::direction) (kde-more.md K972).
    #[must_use]
    pub fn title_bar_direction(&self) -> Direction {
        self.decoration_direction.unwrap_or(self.direction)
    }
}

/// What draws a window on Linux ([`ThemeContext::display_backend`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DisplayBackend {
    /// An X server, Xwayland in a Wayland session too.
    X11,
    /// A Wayland compositor.
    Wayland,
}

/// Light or dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Scheme {
    /// Light.
    #[default]
    Light,
    /// Dark.
    Dark,
}

/// A contrast level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Contrast {
    /// The platform's normal contrast.
    #[default]
    Normal,
    /// Increased contrast.
    Increased,
    /// High contrast.
    High,
}

/// A motion preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum MotionPreference {
    /// Full motion.
    #[default]
    Full,
    /// Reduced motion.
    Reduced,
    /// No motion.
    None,
}

/// A reading direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Direction {
    /// Left to right.
    #[default]
    Ltr,
    /// Right to left.
    Rtl,
}

/// Bitflags of per-widget interaction and semantic state.
///
/// Combine flags with `|`, `&`, and `!`, or pass directly into widget part
/// getters via `Into<StyleQuery>` (e.g. `resolved.button.body(WidgetState::HOVER)`).
///
/// `FOCUS_VISIBLE` implies `FOCUSED`: rule evaluation adds `FOCUSED` to a
/// query that sets `FOCUS_VISIBLE`, so a rule on `FOCUSED` matches both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WidgetState(u32);

impl WidgetState {
    /// No state.
    pub const NONE: Self = Self(0);
    /// The pointer is over the part.
    pub const HOVER: Self = Self(1 << 0);
    /// The part is pressed.
    pub const PRESSED: Self = Self(1 << 1);
    /// The part has the focus.
    pub const FOCUSED: Self = Self(1 << 2);
    /// A descendant of the part has the focus.
    pub const FOCUS_WITHIN: Self = Self(1 << 3);
    /// The part has the focus and the platform shows it (keyboard focus).
    pub const FOCUS_VISIBLE: Self = Self(1 << 4);
    /// The view holding the part (an item view, a text field) lacks the
    /// keyboard focus; every view of an inactive window is such a view.
    pub const UNFOCUSED_VIEW: Self = Self(1 << 5);
    /// The part is disabled: the control it belongs to, the view or the bar
    /// that control is, or one row of a view.
    ///
    /// A disabled control asks every part it draws with `DISABLED`, in
    /// addition to the flags it would pass enabled; only
    /// [`PRESSED`](Self::PRESSED) and the focus flags cannot occur.
    /// [`HOVER`](Self::HOVER) is passed with it wherever the pointer is over
    /// the part: the theme's rules say whether anything shows.
    ///
    /// - A disabled view (a list, a table, a sidebar) asks so its container,
    ///   rows, highlight, labels, row icons, the headers' sections, labels,
    ///   separators and rest, the sort arrow and the parts of its scroll
    ///   bars; its grid is
    ///   [`grid_color_disabled`](crate::ListWidget::grid_color_disabled).
    /// - A disabled tab bar asks so its bar, every tab, label, indicator and
    ///   close button, and a disabled menu bar every title.
    /// - A disabled group box asks so its frame and its title; each control
    ///   in it is disabled itself and asks its own parts so.
    ///
    /// There are two kinds of disabled rows. A row of a disabled view is
    /// asked with `DISABLED`, and with [`SELECTED`](Self::SELECTED) where it
    /// is selected. A disabled row of an enabled view is asked with
    /// `DISABLED`, its icon, its label, its highlight and the row itself, and
    /// never with `SELECTED` or `PRESSED`: it cannot be chosen, and the keys
    /// pass over it. So `DISABLED | SELECTED` always means the selected row
    /// of a disabled view, while `DISABLED` alone and `DISABLED | HOVER` mean
    /// either kind, which look the same. The current item's frame
    /// ([`ListWidget::item_focus`](crate::ListWidget::item_focus)) is asked
    /// with `DISABLED` and [`FOCUSED`](Self::FOCUSED) where that row is
    /// current in a focused view (kde-more.md K275 (5)); the focus flags that
    /// cannot occur are a disabled control's own.
    pub const DISABLED: Self = Self(1 << 6);
    /// The part is checked.
    pub const CHECKED: Self = Self(1 << 7);
    /// The part is selected.
    pub const SELECTED: Self = Self(1 << 8);
    /// The part is in its indeterminate state.
    pub const INDETERMINATE: Self = Self(1 << 9);
    /// The part is open (a menu, a combo box's popup).
    pub const OPEN: Self = Self(1 << 10);
    /// The part is its group's default (a dialog's default button).
    pub const DEFAULT: Self = Self(1 << 11);
    /// The part's value is invalid.
    pub const INVALID: Self = Self(1 << 12);
    /// The part is read-only.
    pub const READ_ONLY: Self = Self(1 << 13);
    /// The part (a link) has been visited.
    pub const VISITED: Self = Self(1 << 14);
    /// The part is being dragged.
    pub const DRAGGED: Self = Self(1 << 15);
    /// The part is a drop target under a drag.
    pub const DROP_TARGET: Self = Self(1 << 16);
    /// The part's content is scrolled.
    pub const SCROLLED: Self = Self(1 << 17);
    /// The pointer is over the part's container, the part itself included
    /// (e.g. anywhere on the scroll bar, its handle too): a connector sets it
    /// together with `HOVER` on the part.
    pub const HOVER_WITHIN: Self = Self(1 << 18);

    /// Every state.
    pub const ALL: Self = Self((1 << 19) - 1);
}

bit_set!(WidgetState, u32);

/// The size of a control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ControlSize {
    /// Mini.
    Mini,
    /// Small.
    Small,
    /// Regular.
    #[default]
    Regular,
    /// Large.
    Large,
    /// Extra large.
    ExtraLarge,
}

/// The surface a part is drawn on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Surface {
    /// A window's background.
    #[default]
    Window,
    /// A content view.
    View,
    /// A header bar.
    HeaderBar,
    /// A sidebar.
    Sidebar,
    /// A card.
    Card,
    /// A dialog.
    Dialog,
    /// A popover.
    Popover,
    /// A tooltip.
    Tooltip,
    /// An on-screen display.
    Osd,
}

/// A part's position in a group of joined parts, in reading order.
///
/// Under [`Direction::Rtl`] the resolved corners and strokes of `First` are
/// the right-hand ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum GroupPosition {
    /// Not in a group.
    #[default]
    Single,
    /// The first.
    First,
    /// Between the first and the last.
    Middle,
    /// The last.
    Last,
}

/// An orientation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Orientation {
    /// Horizontal.
    #[default]
    Horizontal,
    /// Vertical.
    Vertical,
}

/// Draw-loop query passed to widget part getters such as
/// `resolved.button.body(...)` or `resolved.checkbox.indicator(...)`.
///
/// Simple state-only queries convert directly from [`WidgetState`] via `From`.
/// For widgets with variant axes, use the type aliases [`ButtonQuery`],
/// [`InputQuery`], [`TabQuery`], [`ListQuery`], [`CalendarQuery`], and
/// [`StatusQuery`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct StyleQuery<V = ()> {
    /// The widget's interaction and semantic state.
    pub state: WidgetState,
    /// Optional state flags to isolate in [`PartStyle::from_state`](crate::PartStyle::from_state)
    /// (set via [`asking`](Self::asking)).
    ///
    /// When empty (the default), every matching rule that requires a state
    /// sets the `from_state` bits of what it writes. When non-empty, only a
    /// rule whose required states contain all of `asked` sets them, a rule
    /// that requires other states leaves them, and either way a rule without
    /// required states clears them; `FOCUS_VISIBLE` counts as `FOCUSED`, here
    /// and in a rule's required states.
    pub asked: WidgetState,
    /// The control size.
    pub size: ControlSize,
    /// The surface it is drawn on.
    pub surface: Surface,
    /// Its position in a group.
    pub position: GroupPosition,
    /// Its orientation.
    pub orientation: Orientation,
    /// The widget's variant.
    pub variant: V,
}

impl<V: Default> StyleQuery<V> {
    /// A query of `state`, every other field at its default.
    #[must_use]
    pub fn new(state: WidgetState) -> Self {
        Self {
            state,
            asked: WidgetState::NONE,
            size: ControlSize::default(),
            surface: Surface::default(),
            position: GroupPosition::default(),
            orientation: Orientation::default(),
            variant: V::default(),
        }
    }
}

impl<V> StyleQuery<V> {
    /// This query with the state `state`.
    #[must_use]
    pub fn state(mut self, state: WidgetState) -> Self {
        self.state = state;
        self
    }

    /// This query with `flag` added to its state.
    #[must_use]
    pub fn with_state(mut self, flag: WidgetState) -> Self {
        self.state |= flag;
        self
    }

    /// This query asking about `flags`: a property's `from_state` bit says
    /// that the theme states it for them in this query (a rule requiring all
    /// of them wrote it, and no later rule without required states did). It
    /// changes no value and no `stated` bit.
    #[must_use]
    pub fn asking(mut self, flags: WidgetState) -> Self {
        self.asked = flags;
        self
    }

    /// This query with `size`.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// This query with `surface`.
    #[must_use]
    pub fn surface(mut self, surface: Surface) -> Self {
        self.surface = surface;
        self
    }

    /// This query with `position`.
    #[must_use]
    pub fn position(mut self, position: GroupPosition) -> Self {
        self.position = position;
        self
    }

    /// This query with `orientation`.
    #[must_use]
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// This query with `variant`.
    #[must_use]
    pub fn variant(mut self, variant: V) -> Self {
        self.variant = variant;
        self
    }
}

impl<V: Default> From<WidgetState> for StyleQuery<V> {
    fn from(state: WidgetState) -> Self {
        Self::new(state)
    }
}

/// A button's variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ButtonVariant {
    /// The standard button.
    #[default]
    Standard,
    /// The primary (accent) button.
    Primary,
    /// A secondary button.
    Secondary,
    /// A destructive action's button.
    Destructive,
    /// An outlined button.
    Outlined,
    /// A flat (borderless) button.
    Flat,
    /// A glass button.
    Glass,
    /// A link-styled button.
    Link,
}

/// A button's shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ButtonShape {
    /// The platform's default shape.
    #[default]
    Default,
    /// Pill-shaped.
    Pill,
    /// A circle.
    Circle,
    /// A square.
    Square,
}

/// A button's variant axis: its variant and shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ButtonKind {
    /// The variant.
    pub variant: ButtonVariant,
    /// The shape.
    pub shape: ButtonShape,
}

/// The query of a button.
pub type ButtonQuery = StyleQuery<ButtonKind>;

impl ButtonQuery {
    /// A query of a primary button.
    #[must_use]
    pub fn primary() -> Self {
        Self::from(ButtonVariant::Primary)
    }

    /// A query of a secondary button.
    #[must_use]
    pub fn secondary() -> Self {
        Self::from(ButtonVariant::Secondary)
    }

    /// A query of a destructive button.
    #[must_use]
    pub fn destructive() -> Self {
        Self::from(ButtonVariant::Destructive)
    }

    /// A query of an outlined button.
    #[must_use]
    pub fn outlined() -> Self {
        Self::from(ButtonVariant::Outlined)
    }

    /// A query of a flat button.
    #[must_use]
    pub fn flat() -> Self {
        Self::from(ButtonVariant::Flat)
    }

    /// A query of a glass button.
    #[must_use]
    pub fn glass() -> Self {
        Self::from(ButtonVariant::Glass)
    }

    /// A query of a link-styled button.
    #[must_use]
    pub fn link() -> Self {
        Self::from(ButtonVariant::Link)
    }

    /// This query with the pill shape.
    #[must_use]
    pub fn pill(mut self) -> Self {
        self.variant.shape = ButtonShape::Pill;
        self
    }

    /// This query with the circle shape.
    #[must_use]
    pub fn circle(mut self) -> Self {
        self.variant.shape = ButtonShape::Circle;
        self
    }

    /// This query with the square shape.
    #[must_use]
    pub fn square(mut self) -> Self {
        self.variant.shape = ButtonShape::Square;
        self
    }
}

impl From<ButtonVariant> for ButtonQuery {
    fn from(variant: ButtonVariant) -> Self {
        Self::new(WidgetState::NONE).variant(ButtonKind {
            variant,
            shape: ButtonShape::default(),
        })
    }
}

/// A text input's variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum InputVariant {
    /// The standard field.
    #[default]
    Standard,
    /// An outlined field.
    Outlined,
    /// A filled field.
    Filled,
    /// A search field.
    Search,
    /// A borderless field.
    Borderless,
}

/// The query of a text input.
pub type InputQuery = StyleQuery<InputVariant>;

impl From<InputVariant> for InputQuery {
    fn from(variant: InputVariant) -> Self {
        Self::new(WidgetState::NONE).variant(variant)
    }
}

/// A tab's variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TabVariant {
    /// The standard tab.
    #[default]
    Standard,
    /// A document tab.
    Document,
    /// A pill tab.
    Pill,
    /// A segment of a segmented control.
    Segmented,
}

/// The query of a tab.
pub type TabQuery = StyleQuery<TabVariant>;

impl From<TabVariant> for TabQuery {
    fn from(variant: TabVariant) -> Self {
        Self::new(WidgetState::NONE).variant(variant)
    }
}

/// A list's variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ListVariant {
    /// A plain list.
    #[default]
    Plain,
    /// An inset grouped list.
    InsetGrouped,
    /// A sidebar list.
    Sidebar,
    /// A table.
    Table,
}

/// A list row's variant axis: the list's variant and whether the row is an
/// alternate one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ListKind {
    /// The list's variant.
    pub variant: ListVariant,
    /// Whether the row is an alternate (striped) one.
    pub alternate: bool,
}

/// The query of a list row.
pub type ListQuery = StyleQuery<ListKind>;

impl ListQuery {
    /// This query with the row marked alternate or not.
    #[must_use]
    pub fn alternate(mut self, alternate: bool) -> Self {
        self.variant.alternate = alternate;
        self
    }
}

impl From<ListVariant> for ListQuery {
    fn from(variant: ListVariant) -> Self {
        Self::new(WidgetState::NONE).variant(ListKind {
            variant,
            alternate: false,
        })
    }
}

/// Which day of a month view a day is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum CalendarDay {
    /// A day of the shown month.
    #[default]
    InMonth,
    /// Today, whichever month is shown.
    Today,
    /// A day of the month before or after the shown one.
    OtherMonth,
}

/// The query of a calendar's day; the chosen day is asked with
/// [`WidgetState::SELECTED`].
pub type CalendarQuery = StyleQuery<CalendarDay>;

impl From<CalendarDay> for CalendarQuery {
    fn from(day: CalendarDay) -> Self {
        Self::new(WidgetState::NONE).variant(day)
    }
}

/// The query of a message or a badge: its status kind.
pub type StatusQuery = StyleQuery<StatusKind>;

impl From<StatusKind> for StatusQuery {
    fn from(kind: StatusKind) -> Self {
        Self::new(WidgetState::NONE).variant(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widget_state_bit_operators_and_not_masking() {
        let s = WidgetState::HOVER | WidgetState::CHECKED;
        assert!(s.contains(WidgetState::HOVER));
        assert!(!s.contains(WidgetState::HOVER | WidgetState::PRESSED));
        assert!(s.intersects(WidgetState::HOVER | WidgetState::PRESSED));
        assert!(!s.intersects(WidgetState::PRESSED));
        assert_eq!(s & WidgetState::CHECKED, WidgetState::CHECKED);
        assert_eq!(
            s.union(WidgetState::OPEN).bits(),
            (1 << 0) | (1 << 7) | (1 << 10)
        );
        assert_eq!(s.difference(WidgetState::HOVER), WidgetState::CHECKED);
        assert_eq!(!WidgetState::NONE, WidgetState::ALL);
        assert_eq!((!s).bits() >> 19, 0);
        assert_eq!(!s & s, WidgetState::NONE);
        assert_eq!((!s) | s, WidgetState::ALL);
        assert_eq!(WidgetState::from_bits_truncate(u32::MAX), WidgetState::ALL);
        assert_eq!(
            WidgetState::ALL.bits(),
            WidgetState::HOVER_WITHIN.bits() * 2 - 1
        );
        let mut m = WidgetState::NONE;
        m |= WidgetState::DISABLED;
        m |= WidgetState::FOCUSED;
        m &= !WidgetState::FOCUSED;
        assert_eq!(m, WidgetState::DISABLED);
        assert!(WidgetState::default().is_empty());
    }

    #[test]
    fn theme_context_defaults_and_builders() {
        let light = ThemeContext::light();
        assert_eq!(light, ThemeContext::default());
        assert!(light.window_active);
        assert_eq!(light.text_scale, 1.0);
        assert_eq!(ThemeContext::dark().scheme, Scheme::Dark);
        let c = ThemeContext::light()
            .with_contrast(Contrast::High)
            .with_motion(MotionPreference::Reduced)
            .with_reduced_transparency(true)
            .with_backdrop_blur(true)
            .with_bold_text(true)
            .with_button_shapes(true)
            .with_differentiate_without_color(true)
            .with_window_active(false)
            .with_direction(Direction::Rtl);
        assert_eq!(c.contrast, Contrast::High);
        assert_eq!(c.motion, MotionPreference::Reduced);
        assert!(c.reduced_transparency && c.bold_text && c.button_shapes);
        assert!(c.differentiate_without_color && !c.window_active);
        assert!(c.backdrop_blur && !light.backdrop_blur);
        assert_eq!(c.direction, Direction::Rtl);
        assert_eq!(light.clone().with_text_scale(9.0).text_scale, 4.0);
        assert_eq!(light.clone().with_text_scale(0.1).text_scale, 0.5);
        assert_eq!(light.clone().with_text_scale(2.0).text_scale, 2.0);
        assert_eq!(light.clone().with_text_scale(f32::NAN).text_scale, 1.0);
        assert_eq!(light.clone().with_text_scale(f32::INFINITY).text_scale, 1.0);
        assert_eq!(light.with_text_scale(f32::NEG_INFINITY).text_scale, 1.0);
    }

    #[test]
    fn a_display_scale_is_told_or_absent() {
        let light = ThemeContext::light();
        assert_eq!(light.display_scale, None);
        assert_eq!(
            light.clone().with_display_scale(1.25).display_scale,
            Some(1.25)
        );
        for none in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(light.clone().with_display_scale(none).display_scale, None);
        }
    }

    /// A context 0.8.2 wrote has no `display_scale`: it reads as one that tells none.
    #[cfg(feature = "serde")]
    #[test]
    fn a_context_without_a_display_scale_is_read() -> Result<(), serde_json::Error> {
        const WRITTEN_BY_0_8_2: &str = r#"{
            "scheme": "dark",
            "contrast": "normal",
            "motion": "full",
            "reduced_transparency": false,
            "bold_text": false,
            "button_shapes": false,
            "differentiate_without_color": false,
            "window_active": true,
            "text_scale": 1.0,
            "direction": "ltr"
        }"#;
        let read: ThemeContext = serde_json::from_str(WRITTEN_BY_0_8_2)?;
        assert_eq!(read, ThemeContext::dark());
        let told = ThemeContext::dark().with_display_scale(1.5);
        let read: ThemeContext = serde_json::from_str(&serde_json::to_string(&told)?)?;
        assert_eq!(read, told);
        Ok(())
    }

    /// A context written before `backdrop_blur` was there reads as one of an application that
    /// blurs nothing; one with it reads back as written.
    #[cfg(feature = "serde")]
    #[test]
    fn a_context_without_a_backdrop_blur_is_read() -> Result<(), serde_json::Error> {
        const WITHOUT: &str = r#"{
            "scheme": "dark",
            "contrast": "normal",
            "motion": "full",
            "reduced_transparency": false,
            "bold_text": false,
            "button_shapes": false,
            "differentiate_without_color": false,
            "window_active": true,
            "text_scale": 1.0,
            "direction": "ltr"
        }"#;
        let read: ThemeContext = serde_json::from_str(WITHOUT)?;
        assert!(!read.backdrop_blur);
        let told = ThemeContext::dark().with_backdrop_blur(true);
        let written = serde_json::to_string(&told)?;
        assert!(written.contains(r#""backdrop_blur":true"#), "{written}");
        let read: ThemeContext = serde_json::from_str(&written)?;
        assert_eq!(read, told);
        Ok(())
    }

    /// Backlog 5500: what the X11 font size holds is not applied again on X11, the backend told
    /// before the session's type, which is asked only where it decides; an application's own zoom
    /// of 1.2 over the system's 1.5 stays, and without a held scale the whole is applied.
    #[test]
    fn a_text_scale_the_x11_font_holds_is_not_applied_on_x11() {
        let x11 = Some(DisplayBackend::X11);
        let wayland = Some(DisplayBackend::Wayland);
        for (holds, backend, session, applied) in [
            (true, x11, Some("x11"), 1.0),
            (true, x11, Some("wayland"), 1.0),
            (true, x11, Some("tty"), 1.0),
            (true, x11, None, 1.0),
            (true, wayland, Some("x11"), 1.5),
            (true, wayland, Some("wayland"), 1.5),
            (true, wayland, None, 1.5),
            (true, None, Some("x11"), 1.0),
            (true, None, Some("wayland"), 1.5),
            (true, None, Some("tty"), 1.5),
            (true, None, None, 1.5),
            (false, x11, Some("x11"), 1.5),
            (false, wayland, Some("x11"), 1.5),
            (false, None, Some("x11"), 1.5),
        ] {
            for zoom in [1.0, 1.2] {
                let mut ctx = ThemeContext::light().with_text_scale(1.5);
                let system = ctx.text_scale;
                let held = holds.then_some(system);
                ctx.x11_font_text_scale = held;
                if let Some(backend) = backend {
                    ctx = ctx.with_display_backend(backend);
                }
                assert_eq!(ctx.display_backend, backend);
                let ctx = ctx.with_text_scale(system * zoom);
                assert_eq!(ctx.x11_font_text_scale, held);
                let mut asked = false;
                let scale = ctx.applied_text_scale(|| {
                    asked = true;
                    session.map(str::to_owned)
                });
                let case = format!("{holds} {backend:?} {session:?} {zoom}");
                assert!((scale - applied * zoom).abs() < 1e-6, "{case}: {scale}");
                assert_eq!(asked, holds && backend.is_none(), "{case}");
            }
        }
    }

    /// A held scale that is no scale divides nothing; the quotient is clamped as every text
    /// scale.
    #[test]
    fn a_held_scale_that_is_no_scale_counts_for_nothing() {
        for (held, applied) in [
            (0.0, 1.5),
            (-2.0, 1.5),
            (f32::NAN, 1.5),
            (f32::INFINITY, 1.5),
            (0.1, TEXT_SCALE_MAX),
            (100.0, TEXT_SCALE_MIN),
        ] {
            let mut ctx = ThemeContext::light()
                .with_text_scale(1.5)
                .with_display_backend(DisplayBackend::X11);
            ctx.x11_font_text_scale = Some(held);
            assert_eq!(ctx.applied_text_scale(|| None), applied, "{held}");
        }
    }

    /// A context that names neither the backend nor the held scale reads as one that tells none;
    /// one with both reads back as written.
    #[cfg(feature = "serde")]
    #[test]
    fn a_context_s_backend_and_held_scale_are_read_back() -> Result<(), serde_json::Error> {
        const WITHOUT: &str = r#"{
            "scheme": "light",
            "contrast": "normal",
            "motion": "full",
            "reduced_transparency": false,
            "bold_text": false,
            "button_shapes": false,
            "differentiate_without_color": false,
            "window_active": true,
            "text_scale": 1.0,
            "direction": "ltr",
            "display_scale": null,
            "decoration_direction": null
        }"#;
        let read: ThemeContext = serde_json::from_str(WITHOUT)?;
        assert_eq!(read, ThemeContext::light());
        let mut told = ThemeContext::light()
            .with_text_scale(1.25)
            .with_display_backend(DisplayBackend::X11);
        told.x11_font_text_scale = Some(1.25);
        let written = serde_json::to_string(&told)?;
        assert!(written.contains(r#""display_backend":"x11""#), "{written}");
        let read: ThemeContext = serde_json::from_str(&written)?;
        assert_eq!(read, told);
        Ok(())
    }

    /// The title bar's direction is the window manager's where told, else the
    /// application's (kde-more.md K972; datums decision §16.7).
    #[test]
    fn the_title_bar_direction_is_the_decoration_s_or_else_the_application_s() {
        for (direction, decoration, expected) in [
            (Direction::Ltr, None, Direction::Ltr),
            (Direction::Rtl, None, Direction::Rtl),
            (Direction::Rtl, Some(Direction::Ltr), Direction::Ltr),
            (Direction::Ltr, Some(Direction::Rtl), Direction::Rtl),
        ] {
            let mut ctx = ThemeContext::light().with_direction(direction);
            assert_eq!(ctx.decoration_direction, None);
            if let Some(decoration) = decoration {
                ctx = ctx.with_decoration_direction(decoration);
            }
            assert_eq!(ctx.decoration_direction, decoration);
            assert_eq!(
                ctx.title_bar_direction(),
                expected,
                "{direction:?} {decoration:?}"
            );
        }
    }

    /// A context without `decoration_direction` reads as one that tells none;
    /// one with it reads back as written.
    #[cfg(feature = "serde")]
    #[test]
    fn a_context_without_a_decoration_direction_is_read() -> Result<(), serde_json::Error> {
        const WITHOUT: &str = r#"{
            "scheme": "light",
            "contrast": "normal",
            "motion": "full",
            "reduced_transparency": false,
            "bold_text": false,
            "button_shapes": false,
            "differentiate_without_color": false,
            "window_active": true,
            "text_scale": 1.0,
            "direction": "rtl",
            "display_scale": null
        }"#;
        let read: ThemeContext = serde_json::from_str(WITHOUT)?;
        assert_eq!(read.decoration_direction, None);
        assert_eq!(read, ThemeContext::light().with_direction(Direction::Rtl));
        let told = ThemeContext::light()
            .with_direction(Direction::Rtl)
            .with_decoration_direction(Direction::Ltr);
        let written = serde_json::to_string(&told)?;
        assert!(
            written.contains(r#""decoration_direction":"ltr""#),
            "{written}"
        );
        let read: ThemeContext = serde_json::from_str(&written)?;
        assert_eq!(read, told);
        Ok(())
    }

    #[test]
    fn style_query_builders_and_helpers() {
        let q = ButtonQuery::primary()
            .pill()
            .size(ControlSize::Large)
            .state(WidgetState::HOVER)
            .with_state(WidgetState::FOCUSED)
            .surface(Surface::Card)
            .position(GroupPosition::Last)
            .orientation(Orientation::Vertical);
        assert_eq!(q.variant.variant, ButtonVariant::Primary);
        assert_eq!(q.variant.shape, ButtonShape::Pill);
        assert_eq!(q.size, ControlSize::Large);
        assert_eq!(q.state, WidgetState::HOVER | WidgetState::FOCUSED);
        assert_eq!(q.surface, Surface::Card);
        assert_eq!(q.position, GroupPosition::Last);
        assert_eq!(q.orientation, Orientation::Vertical);
        assert_eq!(
            ButtonQuery::link().circle().variant.shape,
            ButtonShape::Circle
        );
        assert_eq!(
            ButtonQuery::flat().square().variant.shape,
            ButtonShape::Square
        );
        for (q, v) in [
            (ButtonQuery::secondary(), ButtonVariant::Secondary),
            (ButtonQuery::destructive(), ButtonVariant::Destructive),
            (ButtonQuery::outlined(), ButtonVariant::Outlined),
            (ButtonQuery::glass(), ButtonVariant::Glass),
        ] {
            assert_eq!(q.variant.variant, v);
        }
        let plain: StyleQuery = WidgetState::PRESSED.into();
        assert_eq!(plain, StyleQuery::new(WidgetState::PRESSED));
        assert_eq!(
            InputQuery::from(InputVariant::Search).variant,
            InputVariant::Search
        );
        assert_eq!(TabQuery::from(TabVariant::Pill).variant, TabVariant::Pill);
        let row = ListQuery::from(ListVariant::Sidebar).alternate(true);
        assert_eq!(row.variant.variant, ListVariant::Sidebar);
        assert!(row.variant.alternate);
    }
}
