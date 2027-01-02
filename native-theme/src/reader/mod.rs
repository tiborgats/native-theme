//! What the live OS readers carry: the system's settings as read, each
//! optional, for the platform builders to lay over a preset.
//!
//! `SystemOverrides` holds everything the four platform readers read (KDE, the
//! XDG portal for GNOME, macOS, Windows); per-widget derivation from those
//! readings is handled by the active preset's builder. Slots shared by
//! multiple platforms are named generically (`alternate_row_background`,
//! `title_bar`, `button`, `menu_font`, `icon_sizes`, `disabled_text`,
//! `scrollbar_width_px`); KDE-specific fields are prefixed `kde_`.

use std::sync::Arc;

use super::color::Color;
use super::icons::IconSizes;
use super::preset::Preset;
use super::query::{Contrast, Scheme, ThemeContext};
use super::roles::SurfaceColors;
use super::style::{FontSize, FontStyle, FontWidth};
use super::typography::{FontHinting, MnemonicUnderline, TextRendering};
use super::window::CaptionLayout;

/// Returned by a reader: the detected preset, the initial live
/// [`ThemeContext`] and the [`SystemOverrides`]. Keeping `context` outside
/// `SystemOverrides` keeps `Theme::context()` the single source of truth.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SystemSnapshot {
    /// The preset the system's settings belong to.
    pub preset: Preset,
    /// The context the system was in when read.
    pub context: ThemeContext,
    /// The system's settings.
    pub overrides: SystemOverrides,
}

impl SystemSnapshot {
    /// A snapshot of these fields.
    #[must_use]
    pub fn new(preset: Preset, context: ThemeContext, overrides: SystemOverrides) -> Self {
        Self {
            preset,
            context,
            overrides,
        }
    }
}

/// The system's settings as a reader gives them, or as an application with
/// its own source of system settings states them.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct SystemOverrides {
    /// The colours per `(Scheme, Contrast)`, 0 to 4 entries, each applied
    /// only where the effective scheme and contrast match it. KDE fills the
    /// scheme it read at `Normal`, and with `[KDE] AutomaticLookAndFeel` on,
    /// the other scheme from the other global theme; macOS populates both
    /// schemes at the contrast level they were read at, `Increased` while the
    /// user has Increase Contrast on, else `Normal`; Windows populates `(scheme, High)` under high
    /// contrast, and the title bar of `(Light, Normal)` and `(Dark, Normal)`
    /// where the user has the accent on title bars; the XDG portal reader
    /// leaves this empty.
    pub color_schemes: Vec<((Scheme, Contrast), OsColors)>,
    // Scheme-independent OS overrides
    /// The scheme the system was in when read; every reader sets it.
    pub scheme: Option<Scheme>,
    /// The theme's name, e.g. the KDE colour scheme's display name.
    pub theme_name: Option<Arc<str>>,
    /// The accent setting that is one value for every scheme (the XDG
    /// portal's `accent-color`, Windows' `UIColorType::Accent`); the fallback
    /// where the active [`OsColors::accent`] is `None`.
    pub accent: Option<Color>,
    /// Windows' accent shades, `AccentLight1..3` and `AccentDark1..3`, each
    /// shade `None` where its read failed.
    pub windows_accent_ramp: Option<WindowsAccentRamp>,
    /// The user interface font.
    pub ui_font: Option<OsFont>,
    /// The monospace font.
    pub monospace_font: Option<OsFont>,
    /// The caption font (KDE `[General] smallestReadableFont`): its size and
    /// weight become `typography.caption`'s.
    pub caption_font: Option<OsFont>,
    /// The menu font (KDE `[General] menuFont`, macOS
    /// `NSFont.menuFontOfSize`).
    pub menu_font: Option<OsFont>, // KDE `[General] menuFont`, macOS `NSFont.menuFontOfSize`
    /// The toolbar font (KDE `[General] toolBarFont`).
    pub toolbar_font: Option<OsFont>, // KDE `[General] toolBarFont`
    /// The title bar font (KDE `[WM] activeFont`, macOS
    /// `NSFont.titleBarFontOfSize`); GNOME's reader states none, since
    /// libadwaita's title is the UI font, bold.
    pub title_bar_font: Option<OsFont>, // KDE `[WM] activeFont`, macOS `NSFont.titleBarFontOfSize`
    /// The status bar font. No reader states it.
    pub status_bar_font: Option<OsFont>,
    /// The tooltip font (macOS `NSFont.toolTipsFontOfSize`).
    pub tooltip_font: Option<OsFont>, // macOS `NSFont.toolTipsFontOfSize`
    /// The font DPI.
    pub font_dpi: Option<f32>,
    /// How text is rendered (KDE `[General] XftAntialias`, `XftHintStyle`,
    /// `XftSubPixel`; GNOME `font-hinting` where `font-rendering` is
    /// 'manual'; macOS `AppleFontSmoothing`, its `smoothing` alone);
    /// `typography.rendering`.
    pub text_rendering: Option<TextRendering>,
    /// The icon theme.
    pub icon_theme: Option<Arc<str>>,
    /// The icon sizes the system states; `None` where none was read. KDE:
    /// the default sizes of `icon_theme` (its `index.theme`, with
    /// KIconTheme's own default for a key the file lacks), used and dropped
    /// together with `icon_theme`. Windows: `SM_CXSMICON` and `SM_CXICON` as
    /// `small` and `large`, with no `icon_theme`: they hold in every scheme.
    pub icon_sizes: Option<IconSizes>, // the icon sizes the system states; `None` where none was read. KDE: the default sizes of `icon_theme` (its `index.theme`, with KIconTheme's own default for a key the file lacks), used and dropped together with `icon_theme`. Windows: `SM_CXSMICON` and `SM_CXICON` as `small` and `large`, with no `icon_theme`: they hold in every scheme
    /// The icon theme of the scheme other than [`scheme`](Self::scheme), where the system names
    /// one. KDE: with `[KDE] AutomaticLookAndFeel` on, the other global theme's
    /// `[kdeglobals][Icons] Theme` (kde-more.md K103).
    pub other_scheme_icon_theme: Option<Arc<str>>,
    /// The default sizes of [`other_scheme_icon_theme`](Self::other_scheme_icon_theme), used and
    /// dropped together with it, as [`icon_sizes`](Self::icon_sizes) with `icon_theme`.
    pub other_scheme_icon_sizes: Option<IconSizes>,
    /// KDE: the colour scheme files of the schemes, where found: the one `[General] ColorScheme`
    /// names for the scheme read, and with `[KDE] AutomaticLookAndFeel` on, the other global
    /// theme's. An explicit accent is laid into a file's colours as Plasma lays it
    /// (kde-more.md K156 to K158); `kdeglobals` holds them with the system's accent laid in
    /// already.
    pub kde_scheme_files: Vec<(Scheme, KdeSchemeFile)>,
    /// KDE: whether kdeglobals' `[Icons] Theme` is written empty, which
    /// names no theme and hides a name in the files below it ([`icon_theme`]
    /// is then `None`): Qt reports the theme `hicolor` and draws the icons of
    /// its fallback, `breeze`, in their files' own colours (kde-more.md K548,
    /// K726, measured).
    ///
    /// [`icon_theme`]: Self::icon_theme
    pub kde_icon_theme_empty: bool,
    /// The pointer cursor theme.
    pub cursor_theme: Option<Arc<str>>,
    /// The pointer cursor's size, in logical pixels.
    pub cursor_size_px: Option<f32>,
    /// The animation speed factor (KDE `AnimationDurationFactor`).
    pub animation_scale: Option<f32>, // KDE AnimationDurationFactor
    /// KDE `breezerc` `[Style] AnimationsEnabled`, as written; `None` where
    /// absent. `false` ends Breeze's animations of its Qt Widgets controls
    /// at once.
    pub kde_style_animations_enabled: Option<bool>,
    /// KDE `breezerc` `[Style] AnimationsDuration`, in milliseconds, the
    /// duration of Breeze's animations of its Qt Widgets controls (0 none, a
    /// negative value as the 250 ms Breeze takes for it); `None` where
    /// absent, and where kdeglobals states `[KDE] AnimationDurationFactor`
    /// as a number, which then sets them alone.
    pub kde_style_animations_duration_ms: Option<u32>,
    /// KDE `breezerc` `[Style] AnimationSteps`, as written: the steps
    /// Breeze shows its digitized control animations in (not a tab bar's),
    /// 0 where Breeze does not digitize them, a linear fade (a negative value
    /// as 0, as Breeze shows it); `None` where absent.
    pub kde_style_animation_steps: Option<u16>,
    /// When the line under a label's mnemonic shows
    /// (`typography.mnemonic_underline`). KDE: `breezerc` `[Style]
    /// MnemonicsMode`, `MN_ALWAYS` as always, `MN_NEVER` as never, `MN_AUTO`
    /// and a value Breeze does not know as while Alt is held, as Breeze
    /// shows them (kde-more.md K593 to K595); `None` where absent.
    pub mnemonic_underline: Option<MnemonicUnderline>,
    /// KDE `breezerc` `[Style] ProgressBarAnimated`, as written; `None`
    /// where absent. `false` stands a busy bar's stripes still.
    pub kde_progress_bar_animated: Option<bool>,
    /// KDE `breezerc` `[Style] ProgressBarBusyStepDuration`, in
    /// milliseconds, the time a busy bar's stripes take to move one period
    /// (0 standing still; a negative value as the 250 ms Breeze takes for
    /// it); `None` where absent. Below 32 ms Breeze's frames fold the motion
    /// seen (`kde-breeze`'s `progress_bar.indeterminate_period_ms` and
    /// `indeterminate_reversed`).
    pub kde_progress_bar_busy_step_ms: Option<u32>,
    /// How long the caret shows in a blink, in milliseconds.
    pub caret_blink_on_ms: Option<u32>,
    /// How long the caret hides in a blink, in milliseconds.
    pub caret_blink_off_ms: Option<u32>,
    /// After how long the caret stops blinking, in milliseconds.
    pub caret_blink_timeout_ms: Option<u32>,
    /// The double-click interval, in milliseconds.
    pub double_click_ms: Option<u32>,
    /// The distance a press must move to start a drag, in logical pixels
    /// (KDE `[KDE] StartDragDist`, GNOME `drag-threshold`, Windows
    /// `SM_CXDRAG`).
    pub drag_threshold_px: Option<f32>,
    /// How far the pointer may move between the two presses of a double
    /// click, on each axis, in logical pixels (Qt's `QT_DBL_CLICK_DIST`
    /// under KDE, 0 where it is negative, as Qt acts on it; half of Windows'
    /// `SM_CXDOUBLECLK`, the width of the rectangle round the first press).
    pub double_click_distance_px: Option<f32>,
    /// The delay before a tooltip shows, in milliseconds (Windows); laid
    /// over `windows-11`'s
    /// [`tooltip_show_ms`](crate::UiTimings::tooltip_show_ms).
    pub tooltip_show_ms: Option<u32>,
    /// The delay before a further tooltip shows soon after another, in
    /// milliseconds (Windows); laid over `windows-11`'s
    /// [`tooltip_reshow_delay_ms`](crate::UiTimings::tooltip_reshow_delay_ms).
    pub tooltip_reshow_delay_ms: Option<u32>,
    /// Whether a switch shows glyphs for its states (GNOME); laid over
    /// `adwaita`'s
    /// [`show_state_glyphs`](crate::SwitchWidget::show_state_glyphs).
    pub switch_state_glyphs: Option<bool>,
    /// How long the pointer rests on a menu's row before its submenu opens,
    /// in milliseconds (Windows `MenuShowDelay`).
    pub menu_hover_open_ms: Option<u32>,
    /// Whether every control takes the keyboard focus (macOS' full keyboard
    /// access, the user default `AppleKeyboardUIMode`); laid over the macOS
    /// presets' [`button_focus`](crate::ToolbarWidget::button_focus) and
    /// [`takes_tab`](crate::ButtonWidget::takes_tab).
    pub full_keyboard_access: Option<bool>,
    /// The title bar's buttons (GNOME's `button-layout`, KDE's `kwinrc`).
    pub caption_layout: Option<CaptionLayout>, // GNOME button-layout / KDE kwinrc
    /// Whether the system states a title bar layout the reader could not
    /// read, which it reports (KDE: a `kwinrc` layout the model cannot lay):
    /// the preset then states no [`caption_layout`](crate::WindowChrome::caption_layout)
    /// of its own, since the system's differs from it.
    pub caption_layout_unread: bool,
    /// KDE `kwinrc` `[org.kde.kdecoration2] BorderSizeAuto`, as written;
    /// `None` where absent.
    pub kde_decoration_border_size_auto: Option<bool>,
    /// KDE `kwinrc` `[org.kde.kdecoration2] BorderSize`, as written (KWin's
    /// size names, such as `Normal`, `None`, `NoSides`); `None` where absent.
    pub kde_decoration_border_size: Option<Arc<str>>,
    /// KDE `breezerc` `[Windeco] ButtonSize`, as written (trimmed), the
    /// Breeze decoration's button size (such as `ButtonLarge`); `None` where
    /// absent.
    pub kde_decoration_button_size: Option<Arc<str>>,
    /// KDE: whether kdeglobals writes a `[WM] activeFont` the reader could not
    /// read (a font string it refuses, which it reports), so that
    /// [`title_bar_font`](Self::title_bar_font) is `None` though the system
    /// states a title font: the preset then states nothing that holds under
    /// KWin's default title font alone.
    pub kde_title_bar_font_unread: bool,
    /// KDE: the height in whole pixels of the title bar font's (`[WM]
    /// activeFont`'s) tight box round "M" as KDE's Qt hints it at a scale of
    /// 1, `QFontMetrics(font).tightBoundingRect("M").height()`, the input KWin
    /// lays its title bar by (kde-more.md K1107, K1119 to K1123): the KDE
    /// reader computes it with `system-fonts` from the face the system font
    /// database finds, only for a face of the class the measured rule holds
    /// for (TrueType outlines, its "M" on the baseline and as high as its "H",
    /// no variation axes, not emboldened); `None` from every other reader,
    /// for every other face and where no face is found.
    pub kde_title_font_m_height: Option<u32>,
    /// KDE: the hint style of the title bar font's family (`[WM]
    /// activeFont`'s, KWin's default Noto Sans where unset), fontconfig's for
    /// that family over kdeglobals' `XftHintStyle`, merged as the UI font's
    /// is into [`text_rendering`](Self::text_rendering); `None` where neither
    /// states one, and from every other reader.
    pub kde_title_font_hinting: Option<FontHinting>,
    /// KDE `kcmfonts` `[General] forceFontDPI`, as written (trimmed): the
    /// DPI Plasma 6.7's font settings force on X11 (0 meaning unset,
    /// docs/platform-facts.md §1.3.7); `None` where absent.
    pub kde_forced_font_dpi: Option<Arc<str>>,
    /// KDE: whether the session is an X11 one (`$XDG_SESSION_TYPE` `x11`),
    /// `Some(false)` on a Wayland one (`wayland`); `None` where unset or
    /// another. X11 and KWin Wayland place a submenu differently
    /// (`menu.submenu_offset`).
    pub kde_x11_session: Option<bool>,
    /// The user's scroller style (macOS `NSScroller.preferredScrollerStyle`,
    /// GNOME's overlay-scrolling setting, Windows
    /// `UISettings.AutoHideScrollBars`); overrides the preset's
    /// `scrollbar.overlay_mode`.
    pub overlay_scrollbars: Option<bool>,
    /// The scroll bar's thickness as the system states it (macOS regular
    /// scroller width at the preferred style); sets the groove's exact
    /// thickness.
    pub scrollbar_width_px: Option<f32>,
    /// The scroll bar handle's least length; `scrollbar.min_thumb_length`.
    /// No reader states it.
    pub scrollbar_min_thumb_length_px: Option<f32>,
    /// The system's line width (Windows `SM_CXBORDER`); `layout.border_width`.
    pub border_width_px: Option<f32>, // the system's line width (Windows `SM_CXBORDER`); `layout.border_width`
    /// Non-fatal partial fallbacks of the read.
    pub diagnostics: Vec<DiagnosticEntry>, // non-fatal partial fallbacks
}

impl SystemOverrides {
    /// The colours of the entry of `color_schemes` for `scheme` and
    /// `contrast`, the first such entry where there are several; `None`
    /// where there is none.
    #[must_use]
    pub fn colors_for(&self, scheme: Scheme, contrast: Contrast) -> Option<&OsColors> {
        self.color_schemes
            .iter()
            .find(|(key, _)| *key == (scheme, contrast))
            .map(|(_, colors)| colors)
    }

    /// The entry of `kde_scheme_files` for `scheme`, the first where there are several.
    #[must_use]
    pub fn kde_scheme_file(&self, scheme: Scheme) -> Option<&KdeSchemeFile> {
        self.kde_scheme_files
            .iter()
            .find(|(key, _)| *key == scheme)
            .map(|(_, file)| file)
    }
}

/// The colours a system states for one `(Scheme, Contrast)`.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct OsColors {
    /// Per-surface optional overrides (`window`..`osd`, both title bars, the button's face and text).
    pub surfaces: Option<OsSurfaceOverrides>,
    /// The selection in a view.
    pub selection: Option<OsSelectionColors>,
    /// The selection of text.
    pub text_selection: Option<OsSelectionColors>,
    /// The accent for this scheme and contrast (e.g. macOS under Increase
    /// Contrast).
    pub accent: Option<Color>, // per-(Scheme, Contrast) OS accent (e.g., macOS Increase Contrast)
    /// The focus ring's colour.
    pub focus_ring: Option<Color>,
    /// A link's colour.
    pub link: Option<Color>,
    /// A visited link's colour.
    pub link_visited: Option<Color>,
    /// The status colours, `[error, warning, success, info]` (KDE
    /// `[Colors:Window]` ForegroundNegative, ForegroundNeutral,
    /// ForegroundPositive and ForegroundActive).
    pub status: Option<[Option<Color>; 4]>, // [error, warning, success, info]
    /// Disabled text (macOS `disabledControlTextColor`; Windows
    /// `COLOR_GRAYTEXT` under high contrast); KDE leaves it `None`: the
    /// `kde-breeze` builder derives its disabled text, the Window set's text
    /// through `[ColorEffects:Disabled]`.
    pub disabled_text: Option<Color>, // disabled text (macOS `disabledControlTextColor`; Windows `COLOR_GRAYTEXT` under high contrast); KDE leaves it `None`: the builder derives it from the Window set and `[ColorEffects:Disabled]`
    /// A text field's placeholder (macOS `placeholderTextColor`).
    pub placeholder: Option<Color>, // a text field's placeholder (macOS `placeholderTextColor`)
    /// The text caret (macOS `textInsertionPointColor`, from macOS 14).
    pub caret: Option<Color>, // the text caret (macOS `textInsertionPointColor`, from macOS 14)
    /// A table view's column header text (macOS `headerTextColor`).
    pub list_header_foreground: Option<Color>, // a table view's column header text (macOS `headerTextColor`)
    /// A table view's grid lines; `list.grid_color`. No reader states it:
    /// macOS' table draws another colour than `gridColor`.
    pub grid: Option<Color>,
    /// A view's alternate row (KDE `[Colors:View] BackgroundAlternate`,
    /// macOS `alternatingContentBackgroundColors[1]`).
    pub alternate_row_background: Option<Color>, // a view's alternate row (KDE `[Colors:View] BackgroundAlternate`, macOS `alternatingContentBackgroundColors[1]`)
    /// KDE `[Colors:View] DecorationFocus`.
    pub kde_decoration_focus: Option<Color>, // KDE `[Colors:View] DecorationFocus`
    /// KDE `[Colors:View] DecorationHover`.
    pub kde_decoration_hover: Option<Color>, // KDE `[Colors:View] DecorationHover`
    /// KDE `[KDE] frameContrast` clamped to `0.0..=1.0`; `None` (unset or
    /// unparseable) falls back to KColorScheme's default `0.2`.
    pub kde_frame_contrast: Option<f64>, // KDE `[KDE] frameContrast` clamped to 0.0..=1.0, a `qreal` as 0.7.2 reads it; `None` (unset or not a number): KColorScheme's default 0.2
    /// KDE `[KDE] contrast`; `None` (unset or not an integer):
    /// KColorScheme's default 7.
    pub kde_contrast: Option<i32>, // KDE `[KDE] contrast`; `None` (unset or not an integer): KColorScheme's default 7
    /// KDE `[ColorEffects:Inactive]` and `[ColorEffects:Disabled]`.
    pub kde_effects: Option<KdeColorEffects>, // KDE `[ColorEffects:Inactive]` & `[ColorEffects:Disabled]`
    /// KDE `[Colors:Button] DecorationHover`.
    pub kde_button_decoration_hover: Option<Color>,
    /// KDE `[Colors:Window] BackgroundAlternate`.
    pub kde_window_alternate_background: Option<Color>,
    /// KDE `[Colors:Window] DecorationFocus`.
    pub kde_window_decoration_focus: Option<Color>,
    /// KDE `[Colors:Window] DecorationHover`.
    pub kde_window_decoration_hover: Option<Color>,
    /// KDE: whether the title bars are `[WM]`'s legacy colours, a scheme
    /// with no `[Colors:Header]` group but a `[WM]` one; KWin takes those
    /// through no inactive effect.
    pub kde_title_bars_from_wm: bool,
    /// KDE: whether the file states a colour scheme, a `[Colors:*]` group
    /// with a key, without the `[Colors:Header]` group, KConfig counting a
    /// group with no key in it or its subgroups as none. KWin then takes the
    /// title bars from `[WM]` or the Window set, and a monochrome window
    /// icon's colour is not measured there (kde-more.md K970); the client's
    /// Header set is the Window set's, an inactive window's the active one
    /// through the inactive effects (measured, probe Q73, its
    /// `analysis/client.txt`; [`Self::kde_header_inactive_background_unread`]).
    /// A file that states no scheme reads `false`: its Header set is the
    /// preset's.
    pub kde_no_header_group: bool,
    /// KDE `[WM] frame`: the window frame's colour KWin's legacy palette
    /// gives the decoration where the title bars are `[WM]`'s.
    pub kde_wm_frame: Option<Color>,
    /// KDE `[WM] inactiveFrame`: that colour for an inactive window.
    pub kde_wm_inactive_frame: Option<Color>,
    /// KDE `[Colors:Header][Inactive] ForegroundNegative` as KColorScheme
    /// reads it: the colour KWin's Breeze close button is lit from, in an
    /// active window too (kde-more.md K1150). Without the `[Inactive]`
    /// subgroup the Header group's (K1213 to K1215); the Window set's where
    /// the group read lacks the key (K1168, K1169; K1233, the inactive
    /// effects on). Without both Header groups KWin reads
    /// the Window set instead: with `[WM]` the `[Colors:Window]` key, an
    /// `[Inactive]` subgroup changing nothing (K1152, K1191); without `[WM]`
    /// the `[Colors:Window][Inactive]` key where the file has that subgroup,
    /// else the `[Colors:Window]` one (K1167, K1187, K1189), light and dark.
    /// A Window key missing, the subgroup's included, is the built-in
    /// 218,68,83 KWin lights the button from (K1189, K1225 to K1227, probes
    /// Q66 and Q70, light and dark: no colour of the file near it moving
    /// it), the inactive effects on or off (K1232, probe Q73), under both
    /// Header groups too (K1237, measured with Breeze's `[WM]` in the file,
    /// without it extrapolated), under the Header group alone, the effects
    /// on or off, `[WM]` there or not (K1233; K1238, probe Q74), without a
    /// Window group too (K1239, K1240); under `[WM]` 237,21,2 (K1236,
    /// K1240). For a scheme file without a Header group and without `[WM]`,
    /// for which Plasma writes a `[WM]` group from the Window set and no
    /// negative, the `[Colors:Window]` key as written, 237,21,2 where it is
    /// missing (K1245); for one with the Header group alone as kdeglobals
    /// (K1257, probe Q76). A value with a comma in one of the forms measured
    /// counts as missing, in the Header groups too where the file has both
    /// (K1234, K1241); an empty value or a word that names no colour is an
    /// invalid colour, which lights no close fill (K1235, K1242): `None`; a
    /// value of a form not measured `None`, the Window set's not standing
    /// in for a Header one. `None` with the inactive effects on where the
    /// inactive title bar's background is unknown
    /// ([`Self::kde_title_bar_unread`]), as the close is taken through them
    /// against it (K1254, probe Q76: over a bar of four numbers the close
    /// translucent, not measured on the screen). `None` where the file
    /// states no colour set (not read).
    pub kde_title_bar_inactive_negative: Option<Color>,
    /// KDE: whether the active and the inactive title text is an invalid
    /// `ForegroundNormal` (an empty value or a word that names no colour) of
    /// the set the title bars are read from: `[Colors:Window]`, or the Header
    /// group for the active title and `[Colors:Header][Inactive]` for the
    /// inactive one where the file has both; the inactive effects on or off.
    /// KWin draws the minimize, maximize and restore glyphs and the resting
    /// close glyph not at all, hovering minimize, maximize or restore
    /// lighting nothing, and, with the effects off, the title black, which
    /// the title bar's foreground then states as #000000 (kde-more.md K1235,
    /// measured, probe Q73, the Window set without its `[Inactive]`
    /// subgroup; K1242, probe Q74, the Header groups; light and dark; their
    /// press not measured; under the Window set with the effects on not
    /// measured, the title's colour not stated). Under the Header set the
    /// active title is black with the effects on too, and the inactive one,
    /// with them on, is no invalid colour: KWin draws the black taken
    /// through the effects, glyphs and fills included, so `false` there
    /// (K1251 to K1253, probe Q76, the lone Header group and both, light and
    /// dark). Under the Window set the inactive title is
    /// `[Colors:Window][Inactive]`'s where the file has it, whose values are
    /// never read as invalid (not measured), so `false` there.
    pub kde_title_text_invalid: [bool; 2],
    /// KDE: whether the Header set's `BackgroundNormal` and `ForegroundNormal`
    /// in the Active group, as the client reads them, are a colour the
    /// reader does not know where the file states a scheme: the Header
    /// group's, a missing one the Window group's, written as an invalid
    /// colour (kde-more.md K1242) or in a form the reader does not read (not
    /// measured); a background the Header group and the Window group both
    /// lack, which no row measured with the Header group there and which
    /// without it is Breeze Light's Header colour, not the Window set's the
    /// preset lays (K1240). The Header colours, the tools area, the tool
    /// bar's separators and the menu bar's titles then state none of it, the
    /// preset's not standing in.
    pub kde_header_unread: [bool; 2],
    /// KDE: whether the active and the inactive title bar's background is a
    /// colour the reader does not know where KWin reads it from a colour
    /// set, the Header set or the Window set: a value the reader does not
    /// read, an invalid colour with the inactive effects on (not measured),
    /// or four numbers, which KWin's window capture held at another alpha
    /// than the key's, what the screen shows not measured (kde-more.md
    /// K1254, probe Q76); the inactive one also where the Header group,
    /// without its `[Inactive]` subgroup, lacks the key, the file has
    /// `[Colors:Window][Inactive]` and the inactive effects are off (not
    /// measured), as [`Self::kde_header_inactive_background_unread`]. The
    /// title bar's fill and the lit glyphs drawn in it are then not stated,
    /// the preset's not standing in.
    pub kde_title_bar_unread: [bool; 2],
    /// KDE: whether the active and the inactive title text is a colour the
    /// reader does not know where KWin reads it from a colour set, as
    /// [`Self::kde_title_bar_unread`] (the inactive one in the same case of a
    /// key the Header group lacks), the inactive one also where the
    /// inactive effects are on and the inactive bar, which they take it
    /// against, is unknown: the title's colour, the minimize,
    /// maximize and restore fills and glyphs and a monochrome window icon's
    /// ink are then not stated, as under an invalid title text whose colour
    /// is not stated ([`Self::kde_title_text_invalid`]).
    pub kde_title_text_unread: [bool; 2],
    /// KDE: whether the Header set's background in the Inactive group, which
    /// the tools area and the Header colours of an inactive window take, is
    /// a colour the client does not have as read: with the Header group the
    /// `[Colors:Header][Inactive]` subgroup's where the file has it, else
    /// the Header group's, a missing one the Window group's, as
    /// [`Self::kde_header_unread`], but, without that subgroup, unknown where
    /// the Header group lacks it, the file has `[Colors:Window][Inactive]` and
    /// the inactive effects are off (which Window group the client reads then
    /// not measured); without the Header group the active
    /// one's, through the inactive effects where they are on (measured, probe
    /// Q73, its `analysis/client.txt`: under `[WM]` the client's inactive
    /// Header background the Window set's, #eff0f1 in K1236's
    /// `wmnn_raw_nosub_light`, not `[WM]`'s; `[Colors:Window][Inactive]` not
    /// read with the effects on), and unknown where the file has that
    /// subgroup and the effects are off, not measured. Where the file states
    /// no scheme and `[WM]` states `inactiveBackground`, which the inactive
    /// Header set takes there, the client not reading `[WM]` for it (probe
    /// Q73), unknown too, the client's not measured; there with the inactive
    /// effects on in any case, which those colours under `[WM]` do not
    /// take. Those colours are
    /// then not stated, the preset's not standing in.
    pub kde_header_inactive_background_unread: bool,
    /// KDE: whether the Header set's text in the Inactive group is a colour
    /// the client does not have as read, from the same group as
    /// [`Self::kde_header_inactive_background_unread`] (without a scheme,
    /// where `[WM]` states `inactiveForeground` or the inactive effects are
    /// on); with the inactive
    /// effects on also where that background is unknown, as the effects take
    /// the text against it.
    pub kde_header_inactive_foreground_unread: bool,
    /// KDE: whether `[Colors:View] ForegroundNormal` is a colour the reader
    /// does not know where the file states a scheme: written in a form the
    /// reader does not read, or missing, KColorScheme's default View text not
    /// measured. The window's outline, which KWin's Breeze mixes from the
    /// View set's text (kde.md B16), is then not stated.
    pub kde_view_foreground_unread: bool,
}

impl OsColors {
    /// System colours of these fields: the fields 0.8.2 had; a field added
    /// later is set on the value.
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "spec §1, \"Constructors\": `new` takes the fields 0.8.2 had; a field added later is set on the value"
    )]
    pub fn new(
        surfaces: Option<OsSurfaceOverrides>,
        selection: Option<OsSelectionColors>,
        text_selection: Option<OsSelectionColors>,
        accent: Option<Color>,
        focus_ring: Option<Color>,
        link: Option<Color>,
        link_visited: Option<Color>,
        status: Option<[Option<Color>; 4]>,
        disabled_text: Option<Color>,
        placeholder: Option<Color>,
        caret: Option<Color>,
        list_header_foreground: Option<Color>,
        grid: Option<Color>,
        alternate_row_background: Option<Color>,
        kde_decoration_focus: Option<Color>,
        kde_decoration_hover: Option<Color>,
        kde_frame_contrast: Option<f64>,
        kde_contrast: Option<i32>,
        kde_effects: Option<KdeColorEffects>,
    ) -> Self {
        Self {
            surfaces,
            selection,
            text_selection,
            accent,
            focus_ring,
            link,
            link_visited,
            status,
            disabled_text,
            placeholder,
            caret,
            list_header_foreground,
            grid,
            alternate_row_background,
            kde_decoration_focus,
            kde_decoration_hover,
            kde_frame_contrast,
            kde_contrast,
            kde_effects,
            kde_button_decoration_hover: None,
            kde_window_alternate_background: None,
            kde_window_decoration_focus: None,
            kde_window_decoration_hover: None,
            kde_title_bars_from_wm: false,
            kde_no_header_group: false,
            kde_wm_frame: None,
            kde_wm_inactive_frame: None,
            kde_title_bar_inactive_negative: None,
            kde_title_text_invalid: [false; 2],
            kde_header_unread: [false; 2],
            kde_title_bar_unread: [false; 2],
            kde_title_text_unread: [false; 2],
            kde_header_inactive_background_unread: false,
            kde_header_inactive_foreground_unread: false,
            kde_view_foreground_unread: false,
        }
    }

    /// Whether these colours state at least one colour: a colour field,
    /// nested ones included; the contrast scalars and the effects state none
    /// (spec §6, resolution step 1).
    pub(crate) fn states_a_colour(&self) -> bool {
        let Self {
            surfaces,
            selection,
            text_selection,
            accent,
            focus_ring,
            link,
            link_visited,
            status,
            disabled_text,
            placeholder,
            caret,
            list_header_foreground,
            grid,
            alternate_row_background,
            kde_decoration_focus,
            kde_decoration_hover,
            kde_frame_contrast: _,
            kde_contrast: _,
            kde_effects: _,
            kde_button_decoration_hover,
            kde_window_alternate_background,
            kde_window_decoration_focus,
            kde_window_decoration_hover,
            kde_title_bars_from_wm: _,
            kde_no_header_group: _,
            kde_wm_frame,
            kde_wm_inactive_frame,
            kde_title_bar_inactive_negative,
            kde_title_text_invalid: _,
            kde_header_unread: _,
            kde_title_bar_unread: _,
            kde_title_text_unread: _,
            kde_header_inactive_background_unread: _,
            kde_header_inactive_foreground_unread: _,
            kde_view_foreground_unread: _,
        } = self;
        surfaces
            .as_ref()
            .is_some_and(OsSurfaceOverrides::states_a_colour)
            || [selection, text_selection]
                .into_iter()
                .any(|s| s.as_ref().is_some_and(OsSelectionColors::states_a_colour))
            || status.is_some_and(|status| status.iter().any(Option::is_some))
            || [
                accent,
                focus_ring,
                link,
                link_visited,
                disabled_text,
                placeholder,
                caret,
                list_header_foreground,
                grid,
                alternate_row_background,
                kde_decoration_focus,
                kde_decoration_hover,
                kde_button_decoration_hover,
                kde_window_alternate_background,
                kde_window_decoration_focus,
                kde_window_decoration_hover,
                kde_wm_frame,
                kde_wm_inactive_frame,
                kde_title_bar_inactive_negative,
            ]
            .into_iter()
            .any(Option::is_some)
    }
}

/// A KDE colour scheme file (`color-schemes/*.colors`, or a global theme's `contents/colors`) as
/// Plasma writes it into `kdeglobals` without an accent, with the two keys of its `[General]`
/// group an accent reads (kde-more.md K156 to K158).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct KdeSchemeFile {
    /// The colours, before any accent.
    pub colors: OsColors,
    /// `[General] TintFactor`: the factor by which an accent tints the other colours; `None`
    /// where the file has none (no tint).
    pub tint_factor: Option<f32>,
    /// `[General] TitlebarIsAccentColored`, else `accentActiveTitlebar`, else false: whether the
    /// title bar takes the accent.
    pub titlebar_is_accent_colored: bool,
}

impl KdeSchemeFile {
    /// A scheme file of these colours and keys.
    #[must_use]
    pub fn new(
        colors: OsColors,
        tint_factor: Option<f32>,
        titlebar_is_accent_colored: bool,
    ) -> Self {
        Self {
            colors,
            tint_factor,
            titlebar_is_accent_colored,
        }
    }
}

/// [`SelectionColors`](crate::SelectionColors) with every colour optional: a
/// system may state only a subset of the four colours.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct OsSelectionColors {
    /// The selection's background.
    pub background: Option<Color>,
    /// The selected text's colour.
    pub foreground: Option<Color>,
    /// The background where the view lacks the focus.
    pub unfocused_background: Option<Color>,
    /// The text colour where the view lacks the focus.
    pub unfocused_foreground: Option<Color>,
}

impl OsSelectionColors {
    /// Selection colours of these fields.
    #[must_use]
    pub fn new(
        background: Option<Color>,
        foreground: Option<Color>,
        unfocused_background: Option<Color>,
        unfocused_foreground: Option<Color>,
    ) -> Self {
        Self {
            background,
            foreground,
            unfocused_background,
            unfocused_foreground,
        }
    }

    /// Whether any of the four colours is stated.
    fn states_a_colour(&self) -> bool {
        let Self {
            background,
            foreground,
            unfocused_background,
            unfocused_foreground,
        } = self;
        [
            background,
            foreground,
            unfocused_background,
            unfocused_foreground,
        ]
        .into_iter()
        .any(Option::is_some)
    }
}

/// The surfaces' colours a system states, each optional.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct OsSurfaceOverrides {
    /// A window's background surface.
    pub window: Option<SurfaceColors>,
    /// A content view.
    pub view: Option<SurfaceColors>,
    /// A header bar.
    pub header: Option<SurfaceColors>,
    /// A sidebar.
    pub sidebar: Option<SurfaceColors>,
    /// A card.
    pub card: Option<SurfaceColors>,
    /// A dialog.
    pub dialog: Option<SurfaceColors>,
    /// A popover.
    pub popover: Option<SurfaceColors>,
    /// A tooltip.
    pub tooltip: Option<SurfaceColors>,
    /// An on-screen display.
    pub osd: Option<SurfaceColors>,
    /// The active window's title bar: `background`, `foreground` (KDE `[WM]
    /// activeBackground`, `activeForeground`; macOS `windowFrameTextColor`
    /// as `foreground` alone; Windows the accent and white where the user has
    /// the accent on title bars).
    pub title_bar: Option<SurfaceColors>,
    /// An inactive window's title bar (KDE `[WM] inactiveBackground`,
    /// `inactiveForeground`).
    pub title_bar_inactive: Option<SurfaceColors>, // an inactive window's (KDE `[WM] inactiveBackground`, `inactiveForeground`)
    /// A button's face and text: KDE's seventh colour set
    /// (`[Colors:Button]`), Windows `COLOR_BTNFACE` and `COLOR_BTNTEXT` under
    /// high contrast.
    pub button: Option<SurfaceColors>, // a button's face and text: KDE's 7th colour set (`[Colors:Button]`), Windows `COLOR_BTNFACE` and `COLOR_BTNTEXT` under high contrast
}

impl OsSurfaceOverrides {
    /// Surface overrides of these fields.
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "spec §1, \"Constructors\": `new` takes every present field"
    )]
    pub fn new(
        window: Option<SurfaceColors>,
        view: Option<SurfaceColors>,
        header: Option<SurfaceColors>,
        sidebar: Option<SurfaceColors>,
        card: Option<SurfaceColors>,
        dialog: Option<SurfaceColors>,
        popover: Option<SurfaceColors>,
        tooltip: Option<SurfaceColors>,
        osd: Option<SurfaceColors>,
        title_bar: Option<SurfaceColors>,
        title_bar_inactive: Option<SurfaceColors>,
        button: Option<SurfaceColors>,
    ) -> Self {
        Self {
            window,
            view,
            header,
            sidebar,
            card,
            dialog,
            popover,
            tooltip,
            osd,
            title_bar,
            title_bar_inactive,
            button,
        }
    }

    /// Whether any surface states a colour.
    fn states_a_colour(&self) -> bool {
        let Self {
            window,
            view,
            header,
            sidebar,
            card,
            dialog,
            popover,
            tooltip,
            osd,
            title_bar,
            title_bar_inactive,
            button,
        } = self;
        [
            window,
            view,
            header,
            sidebar,
            card,
            dialog,
            popover,
            tooltip,
            osd,
            title_bar,
            title_bar_inactive,
            button,
        ]
        .into_iter()
        .flatten()
        .any(|s| {
            let SurfaceColors {
                background,
                foreground,
                foreground_muted,
                border,
                divider,
            } = s;
            [background, foreground, foreground_muted, border, divider]
                .into_iter()
                .any(Option::is_some)
        })
    }
}

/// KDE's colour effects for inactive and disabled widgets.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct KdeColorEffects {
    /// The effects of `[ColorEffects:Inactive]`; `None` where the group was
    /// not read (the KDE reader: where the file has no such group): no
    /// effect is applied.
    pub inactive: Option<KdeStateEffects>,
    /// The effects of `[ColorEffects:Disabled]`; `None` where the group was
    /// not read (the KDE reader: where the file has no such group).
    pub disabled: Option<KdeStateEffects>,
    /// `[ColorEffects:Inactive] ChangeSelectionColor`, falling back to the
    /// group's `Enable` key and then `true` (matching `KColorScheme`).
    pub change_selection_color: bool,
}

impl KdeColorEffects {
    /// Colour effects of these fields.
    #[must_use]
    pub fn new(
        inactive: Option<KdeStateEffects>,
        disabled: Option<KdeStateEffects>,
        change_selection_color: bool,
    ) -> Self {
        Self {
            inactive,
            disabled,
            change_selection_color,
        }
    }
}

/// One `[ColorEffects:*]` group of KDE's colour scheme.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct KdeStateEffects {
    /// `[ColorEffects:*] Enable`.
    pub enabled: bool, // `[ColorEffects:*] Enable`
    /// The intensity effect.
    pub intensity: KdeIntensityEffect,
    /// The intensity effect's amount.
    pub intensity_amount: f32,
    /// The colour effect.
    pub color: KdeColorEffect,
    /// The colour effect's amount.
    pub color_amount: f32,
    /// The colour effect's colour.
    pub color_color: Color,
    /// The contrast effect.
    pub contrast: KdeContrastEffect,
    /// The contrast effect's amount.
    pub contrast_amount: f32,
}

impl KdeStateEffects {
    /// State effects of these fields.
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "spec §1, \"Constructors\": `new` takes every present field"
    )]
    pub fn new(
        enabled: bool,
        intensity: KdeIntensityEffect,
        intensity_amount: f32,
        color: KdeColorEffect,
        color_amount: f32,
        color_color: Color,
        contrast: KdeContrastEffect,
        contrast_amount: f32,
    ) -> Self {
        Self {
            enabled,
            intensity,
            intensity_amount,
            color,
            color_amount,
            color_color,
            contrast,
            contrast_amount,
        }
    }
}

/// KDE's intensity effect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KdeIntensityEffect {
    /// None.
    #[default]
    None,
    /// Shade.
    Shade,
    /// Darken.
    Darken,
    /// Lighten.
    Lighten,
}

/// KDE's colour effect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KdeColorEffect {
    /// None.
    #[default]
    None,
    /// Desaturate.
    Desaturate,
    /// Fade.
    Fade,
    /// Tint.
    Tint,
}

/// KDE's contrast effect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KdeContrastEffect {
    /// None.
    #[default]
    None,
    /// Fade.
    Fade,
    /// Tint.
    Tint,
}

/// A font as reported by the operating system. Each field is `None` when the
/// OS setting omits it, leaving the preset's value intact.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct OsFont {
    /// The family.
    pub family: Option<Arc<str>>,
    /// The size in the unit the system states, unscaled (KDE: a `QFont`
    /// string's pixel size where positive, else its point size). The builder
    /// converts it via `font_dpi`, rounds it when `font_whole_pixels` is set,
    /// applies `ctx.text_scale`, and preserves this value as `defined_size`;
    /// proportional headings and line heights derive from the unrounded value.
    pub size: Option<FontSize>,
    /// The weight, CSS `100..=900`.
    pub weight: Option<u16>,
    /// The slant.
    pub style: Option<FontStyle>,
    /// The font width class, if reported by the OS: the KDE reader reports
    /// the width of the face a font string's style name names, with
    /// `system-fonts`; no other reader reports one.
    pub width: Option<FontWidth>,
    /// The line metrics of the face the font is drawn in: the KDE reader
    /// reports them with `system-fonts`, from the face the system font
    /// database finds for the family, weight and style, as Qt takes them;
    /// `None` from every other reader and where the face cannot be read, which
    /// the KDE reader reports in `SystemOverrides::diagnostics`. The
    /// KDE preset lays a line of text by them; where `None`, by its own face's.
    pub line_metrics: Option<FaceLineMetrics>,
    /// The line metrics of the face the font's bold is drawn in, its family
    /// and style at `QFont::Bold`, 700: the KDE reader reports them for the
    /// UI and the menu font with `system-fonts`, found and read as
    /// `line_metrics` are; `None` from every other reader, for every other
    /// font and where the face cannot be read. The KDE preset centres a bold
    /// label of that font by them (a breadcrumb's last part, a badge, a
    /// menu's section) and lays a badge's and a menu section's line by them;
    /// where `None`, by the regular face's.
    pub bold_line_metrics: Option<FaceLineMetrics>,
}

impl OsFont {
    /// A system font of these fields, without line metrics.
    #[must_use]
    pub fn new(
        family: Option<Arc<str>>,
        size: Option<FontSize>,
        weight: Option<u16>,
        style: Option<FontStyle>,
        width: Option<FontWidth>,
    ) -> Self {
        Self {
            family,
            size,
            weight,
            style,
            width,
            line_metrics: None,
            bold_line_metrics: None,
        }
    }

    /// This font with the line metrics `line_metrics`.
    #[must_use]
    pub fn with_line_metrics(mut self, line_metrics: FaceLineMetrics) -> Self {
        self.line_metrics = Some(line_metrics);
        self
    }
}

/// A face's vertical metrics in font units, as Qt takes them to lay a line
/// of text: the `hhea` table's ascender and descender, replaced by the OS/2
/// table's typo values where its `fsSelection` has `USE_TYPO_METRICS` and by
/// its win values where it has not (`QFontEngine::processHheaTable`,
/// `processOS2Table` at qtbase v6.12.1); and the line gap that comes with the
/// pair taken.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct FaceLineMetrics {
    /// The face's units per em, `head`'s `unitsPerEm`.
    pub units_per_em: u16,
    /// The ascent above the baseline, in font units.
    pub ascent: i32,
    /// The descent below the baseline, in font units, positive below it.
    pub descent: i32,
    /// What is added between two lines, in font units: `hhea`'s `lineGap`, or
    /// `sTypoLineGap` with the typo pair; 0 with the win pair.
    pub line_gap: i32,
    /// `Some` where the face has embedded bitmaps: Qt keeps FreeType's own
    /// metrics there, `hhea`'s values each rounded up to whole pixels
    /// (`QFontEngineFT::initializeHeightMetrics` at qtbase v6.12.1), and a
    /// strike's at its size. The strikes may be none. `None` where Qt takes
    /// the tables' values.
    pub freetype_strikes: Option<Arc<[StrikeLineMetrics]>>,
    /// `Some` where the face's bitmaps are in colour (a `CBLC` table): Qt
    /// keeps FreeType's metrics there, the ascent and the descent of the
    /// strike of the smallest size that is at least the asked one, else of
    /// the largest, each scaled by `floor(64 × px / (ascent + descent)) / 64`,
    /// and no leading (kde-more.md K321 and K352, measured on six faces at 9
    /// to 24 px, strikes with gaps between their sizes among them). Taken only
    /// where the strikes' sizes rise strictly, each ascent and descent summing
    /// above 0; two strikes of one size were not measured, nor a table listing
    /// its strikes out of order, a strike of two sizes or one whose ascender
    /// is not above 0 or whose descender is above 0, which the reader refuses
    /// with the cause. A real colour face
    /// of several strikes, and strikes held as PNG in one, were not measured
    /// either and are read by the same rule (Noto Color Emoji, one PNG strike,
    /// follows it). `None` for every other face.
    pub color_strikes: Option<Arc<[StrikeLineMetrics]>>,
}

/// The vertical metrics of an embedded bitmap strike, in whole pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct StrikeLineMetrics {
    /// The strike's size, pixels per em in both directions.
    pub ppem: u8,
    /// The ascent above the baseline.
    pub ascent: i32,
    /// The descent below the baseline, positive below it.
    pub descent: i32,
}

impl StrikeLineMetrics {
    /// The strike metrics of these fields.
    #[must_use]
    pub const fn new(ppem: u8, ascent: i32, descent: i32) -> Self {
        Self {
            ppem,
            ascent,
            descent,
        }
    }
}

impl FaceLineMetrics {
    /// The line metrics of these fields, with no line gap and no embedded
    /// bitmaps.
    #[must_use]
    pub const fn new(units_per_em: u16, ascent: i32, descent: i32) -> Self {
        Self {
            units_per_em,
            ascent,
            descent,
            line_gap: 0,
            freetype_strikes: None,
            color_strikes: None,
        }
    }

    /// These line metrics with the line gap `line_gap`, in font units.
    #[must_use]
    pub const fn with_line_gap(mut self, line_gap: i32) -> Self {
        self.line_gap = line_gap;
        self
    }

    /// These line metrics as those of a face with embedded bitmaps, whose
    /// strikes are `strikes`.
    #[must_use]
    pub fn with_freetype_strikes(mut self, strikes: impl Into<Arc<[StrikeLineMetrics]>>) -> Self {
        self.freetype_strikes = Some(strikes.into());
        self
    }

    /// These line metrics as those of a face with colour bitmaps, whose
    /// strikes are `strikes`, in order of size.
    #[must_use]
    pub fn with_color_strikes(mut self, strikes: impl Into<Arc<[StrikeLineMetrics]>>) -> Self {
        self.color_strikes = Some(strikes.into());
        self
    }
}

/// Whether `strikes` are some, their sizes rising strictly, each with an
/// ascent above 0 and a descent of 0 or more, as the KDE reader takes a
/// `CBLC` table's: the colour strikes whose line is known at every size
/// ([`FaceLineMetrics::color_strikes`]). Two strikes of one size were not
/// measured (kde-more.md K321, K352).
pub(crate) fn usable_color_strikes(strikes: &[StrikeLineMetrics]) -> bool {
    !strikes.is_empty()
        && strikes
            .iter()
            .all(|strike| strike.ascent > 0 && strike.descent >= 0)
        && strikes
            .windows(2)
            .all(|pair| matches!(pair, [low, high] if low.ppem < high.ppem))
}

/// Windows' accent shades.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowsAccentRamp {
    /// `AccentLight1..3`; a shade is `None` when its individual read failed.
    pub light: [Option<Color>; 3],
    /// `AccentDark1..3`; a shade is `None` when its individual read failed.
    pub dark: [Option<Color>; 3],
}

/// A non-fatal partial fallback of a read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DiagnosticEntry {
    /// What was being read.
    pub source: &'static str,
    /// What fell back, and why.
    pub message: String,
}

impl DiagnosticEntry {
    /// A diagnostic of these fields.
    #[must_use]
    pub fn new(source: &'static str, message: String) -> Self {
        Self { source, message }
    }
}

/// The diagnostic of a running OS version `version` that lies outside the
/// versions the generation of its preset `preset` was verified on
/// (`matched` is `PresetOlder` or `PresetNewer`: macOS 28 under
/// `macos-golden-gate`, Windows 10 under `windows-11`): source "OS version", the
/// message the version, the preset and the match, as 0.7.2's
/// `DiagnosticEntry::OsGeneration` showed them (spec §8, the comment above
/// the readers). `None` where the match is `Exact`.
#[cfg_attr(
    not(any(
        test,
        all(target_os = "macos", feature = "macos"),
        all(target_os = "windows", feature = "windows")
    )),
    allow(dead_code)
)]
pub(crate) fn os_version_diagnostic(
    version: crate::detect::OsVersion,
    preset: &str,
    matched: crate::detect::VersionMatch,
) -> Option<DiagnosticEntry> {
    (matched != crate::detect::VersionMatch::Exact).then(|| {
        DiagnosticEntry::new(
            OS_VERSION_SOURCE,
            format!("{version} ({preset}, {matched})"),
        )
    })
}

/// The source of [`os_version_diagnostic`]'s entry.
pub(crate) const OS_VERSION_SOURCE: &str = "OS version";

#[cfg(any(test, feature = "__reader-cases"))]
pub(crate) mod cases;
#[cfg(all(target_os = "linux", feature = "kde"))]
pub(super) mod kde;
/// Plasma's dark-or-light rule: the clean-room function of `v0.8.0-rc1`
/// (`src/cleanroom_readers/kde_color_scheme.rs`), carried with its vector
/// test, `tests/vectors/reader.kde_color_scheme.tsv`, a window colour written
/// `#rrggbb` or as a colour name read as the KDE reader reads its colours
/// since 0.8.3 (the table's rows for them recorded from Plasma); `detect`'s
/// dark mode on KDE decides by it too.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[allow(
    clippy::integer_division,
    reason = "the clean room's helper, placed unchanged: Qt's qGray truncates by its definition, and the divisor is the constant 32"
)]
pub(crate) mod kde_color_scheme;
/// Built on every target, as 0.7.2's `macos` module, so that reader parity
/// runs its pure entry on every host; only `read` calls AppKit.
#[cfg_attr(
    not(any(test, all(target_os = "macos", feature = "macos"))),
    allow(
        dead_code,
        reason = "called by the macOS reader's `read()` and the reader parity test"
    )
)]
pub(super) mod macos;
/// Pango's `pango_font_description_from_string`: the clean-room parser of
/// `v0.8.0-rc1` (`src/cleanroom_readers/pango_font_description.rs`), carried
/// with its vector test, `tests/vectors/reader.pango_font_description.tsv`;
/// its one change, a hexadecimal digit read with `let … else` in place of a
/// zero fallback, is on a branch no input reaches.
#[cfg(all(target_os = "linux", feature = "portal"))]
#[allow(
    dead_code,
    reason = "the clean room's parser, placed unchanged: the fields the reader does not keep are read by its vector test alone"
)]
#[allow(
    clippy::collapsible_if,
    clippy::manual_ignore_case_cmp,
    clippy::type_complexity,
    reason = "the clean room's parser, its style kept as written: style lints only"
)]
pub(super) mod pango_font_description;
#[cfg(all(target_os = "linux", feature = "portal"))]
pub(super) mod portal;
/// Qt's `QFont::fromString`: the clean-room parser of `v0.8.0-rc1`
/// (`src/cleanroom_readers/qfont_from_string.rs`), carried unchanged with its
/// vector test, `tests/vectors/reader.qfont_from_string.tsv`.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[allow(
    dead_code,
    reason = "the clean room's parser, placed unchanged: the fields the reader does not keep are read by its vector test alone"
)]
#[allow(
    clippy::collapsible_if,
    reason = "the clean room's parser, its style kept as written: a style lint only"
)]
mod qfont_from_string;
#[cfg(target_os = "linux")]
pub(crate) mod readerless;
#[cfg(test)]
mod tests;
/// Built on every target, as 0.7.2's `windows` module, so that reader parity
/// runs its pure entry on every host; only `read` calls Windows.
#[cfg_attr(
    not(any(test, all(target_os = "windows", feature = "windows"))),
    allow(
        dead_code,
        reason = "called by the Windows reader's `read()` and the reader parity test"
    )
)]
pub(super) mod windows;
