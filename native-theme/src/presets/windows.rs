//! The `windows-11` preset's builder (spec §6): Windows 11's Fluent Design
//! (WinUI 3), light and dark.
//!
//! The builder runs in three steps: the preset's constants, one table per
//! scheme for the colours and plain constants for the rest; the colour roles
//! and the globals made from them; the widgets derived from the roles, the
//! globals and the colours. A widget's colour that is a role's colour, the
//! same WinUI brush, is taken from the roles, not from a second copy of the
//! constant. The system's settings ([`ResolveInputs::system`]) are laid over
//! the constants as the 0.7.2 reader writes them (spec §8, "The Windows
//! part", *Derived by the `windows-11` builder*; see [`resolve`]).
//!
//! The active palette ([`ResolveInputs::palette`]) and then an explicit
//! accent ([`ResolveInputs::accent`]) are laid over the system's settings
//! (spec §6, resolution step 2, layer 3), over the high-contrast colours too
//! where they are kept there. A palette states the roles its slots name
//! (spec §7, "The roles a palette states"), and each slot whose WinUI colour
//! has the slot's name replaces that colour and every widget colour the
//! preset takes from it ([`lay_palette_over`]): `window_bg` is the window's
//! background, so also the title bar's, the list's header and the dialog's
//! panel; `view_bg` is the view's (`CardBackgroundFillColorDefault`, 0.7.2's
//! `defaults.surface_color`); `sidebar_bg` is the sidebar's; `foreground` is
//! the window's text, in which the preset letters its widgets, and the text
//! of the eight surfaces (§7: one text colour); `foreground_muted` is the
//! window's and the view's, the text below a field and the fainter text of a
//! pressed tab or breadcrumb (`TextFillColorTertiary`); `border` is the
//! window's, so every outline drawn in the default border,
//! the popups' and the neutral elevation borders' colour (the push
//! button's, the combo box's and the text field's outline at rest, hovered
//! and disabled), their edge too, so one uniform stroke; `link` is the link,
//! whose hovered and pressed colours, shades of another colour, are then not
//! stated (spec §6, step 2); `error`,
//! `warning`, `success` and `info` are the status fills; `accent` is the
//! accent, written as given as an explicit accent is (below), and `accent_fg`
//! the text on it; `selection_bg` and `selection_fg` are the selection's,
//! which the text selection takes; `divider` is the separators'
//! (`DividerStrokeColorDefault`). A slot with no WinUI colour of its name
//! states its role alone, and a widget that draws that role takes it:
//! `header_bg` and `caret` state their roles; `tooltip_bg` the
//! tooltip's, so its panel (the preset's `AcrylicInAppFillColorDefault` is
//! the popover's too); `surface_bg` the card's, the dialog's and the
//! popover's, so their panels. Outside high contrast no grey of WinUI stays a
//! ground under the palette's text, nor its black or white a layer over the
//! palette's ground: the menu, the drop-down list, the scroll bar's groove
//! and the selected tab take `surface_bg`, the focused text
//! field and the calendar `view_bg`; an inactive window's title is
//! `foreground_muted`; a neutral fill or stroke (`ControlFillColor*`,
//! `ControlAltFillColor*`, `SubtleFillColor*`, `ControlStrongFillColor*`,
//! `ControlStrongStrokeColor*`, the segmented control's outline) is
//! `foreground` where it takes the ground towards the scheme's text and
//! `surface_bg` where it takes it the other way, and the text on a pressed
//! accent fill (`TextOnAccentFillColorSecondary`) `accent_fg`, each at
//! WinUI's alpha; the message's error, warning and success grounds are
//! `window_bg`, as far towards the status colour as WinUI's are
//! ([`lay_palette_layers_over`]).
//! Every other colour keeps the value of the layers below: the accent
//! elevation border of the primary and the checked buttons
//! (`ControlStrokeColorOnAccentDefault` and its edge), the disabled accent
//! fill and the disabled texts, the focus ring, and the status colours' text
//! where it is readable on the palette's colour ([`Palette::text_on`]).
//!
//! An explicit accent, or else a palette's `accent`, is written as given;
//! no colour is computed from it (spec §6, step 2;
//! `.superpowers/sdd/v0.8.0-plan/M2/units/accent-decision.md`): it is the
//! accent, the accent's fill of the resolved scheme (WinUI's
//! `AccentFillColorDefault`: the primary and checked fills, the slider's,
//! the progress bar's and the spinner's fill and, outside high contrast, the
//! focused text field's outline), the informational fill and the selection,
//! and `SystemOverrides::windows_accent_ramp` is not read for them. Under an
//! explicit accent the text on the accent's fill is the resolved scheme's
//! `TextOnAccentFillColorPrimary` where its contrast ratio on the accent is
//! at least 3, else the other scheme's ([`text_on_accent`]); the link and its
//! hovered and pressed colours, WinUI's text shades, keep the value of the
//! layers below. An explicit accent over a palette replaces its `accent`,
//! `accent_fg`, `info`, `selection_bg` and `selection_fg`; the selection's
//! text and the one on a pressed accent fill are then those of the layers
//! below the palette.
//!
//! The colours are what WinUI 3 draws (the header of 0.7.2's
//! `windows-11.toml`): a brush with alpha as the resource gives it (ARGB
//! `#E4000000` is `0x0000_00e4` here), a hovered and a pressed fill too; an
//! outline of an opaque control stated as the brush over the ground it lies
//! on, where a constant says so.
//!
//! Defined by the preset (spec §1, "Axis values without data"): the variants
//! `ButtonVariant::Primary` (0.7.2's `primary_*` fields) and
//! `ButtonVariant::Flat` (WinUI's subtle button), the two orientations of the
//! scroll bar and of the slider's groove, a message's kinds, no control size,
//! no alternate list row (WinUI has none), and the contrast level `Normal`
//! alone. A query for anything else returns the part's base style. A
//! maximized or full-screen window's frame and title bar have square corners
//! (windows.md E99); the height of its title bar is not stated, not read.
//!
//! A part's exclusive state group names only the flags that part has a rule
//! for: a state without data of its own returns what the query returns
//! without that state, so a flag the part does not style removes no other.
//! The groups: the button's body and the link's label `PRESSED, HOVER`;
//! every other part none.
//!
//! Where two rules can both match, the later one wins (spec §3, "State
//! combinations a source does not state"); the precedences, each with its
//! source:
//! - the button's body: the pressed fill over the hovered fill (0.7.2's
//!   pressed colours win over its hover colours), both over the checked fill,
//!   for which no source the builder reads states a hovered or a pressed look;
//!   the primary fills over all of them, its own hovered, pressed and
//!   disabled ones last (WinUI's `AccentButtonBackground*`; windows.md X11);
//!   the disabled fill over every other of its kind. Its
//!   label, in the same order: the checked text, the pressed one over it, the
//!   primary one, the disabled one over all (`mapping.md`,
//!   `button.disabled_text_color`);
//! - the check box's and the radio button's indicator: the checked fill and
//!   outline over the hovered fill, as 0.7.2's egui connector draws a checked
//!   box ("`checkbox.hover_background` is the unchecked box's hover fill, so
//!   the hovered entry holds the checked fill too":
//!   `connectors/native-theme-egui/src/style/variants.rs`), and the mixed
//!   box's over the hovered and the pressed unchecked looks, as the checked
//!   one's (WinUI states the same brushes for both,
//!   `CheckBox_themeresources.xaml`); the disabled fill over all of them,
//!   checked or not (0.7.2's `checkbox.disabled_background`, which the table
//!   of homes compares at `DISABLED | CHECKED` too);
//! - the switch's track: the hovered on track (`HOVER | CHECKED`), whose
//!   colour 0.7.2 states apart (`switch.hover_checked_background`), over the
//!   hovered and the checked track; the disabled off track over the hovered
//!   one and the disabled on track (`DISABLED | CHECKED`) over every other,
//!   as WinUI swaps a disabled control to its `*Disabled` brushes
//!   (platform-facts.md (§2.1.6), `disabled_opacity`);
//! - the link's label: the pressed colour over the hovered one, the disabled
//!   colour over both (WinUI's `*Disabled` brushes, as above);
//! - the list's row highlight, the combo box's and the sidebar's item: the
//!   selected one hovered and pressed has fills of its own, which stand over
//!   every other (WinUI's `*SelectedPointerOver` and `*SelectedPressed`);
//! - the tab and the segmented control's segment: the selected fill over the
//!   hovered fill, as 0.7.2's egui connector puts the selection's colour in the selection's fill and
//!   the hover colour in the hovered widgets' fill
//!   (`connectors/native-theme-egui/src/mapping.md`) and egui fills a
//!   selected item with the selection's fill over its hovered look (egui
//!   0.37.0 `src/style.rs`, `Style::interact_selectable`). The tab's label:
//!   the selected colour over the hovered one, for the same reason;
//! - the toolbar's button: the checked fills, hovered and pressed too
//!   (WinUI's `AppBarToggleButtonBackgroundChecked*`), over the unchecked
//!   ones, and the pressed fill over the hovered one.
//!
//! The fill under an outline (spec §2, "Fill and stroke";
//! `.superpowers/sdd/v0.8.0-plan/M2/fill-stroke-decision.md`): WinUI's
//! `DefaultButtonStyle` and `DefaultTextBoxStyle` set
//! `BackgroundSizing="InnerBorderEdge"`, the fill ending at the outline's
//! inner edge, and `AccentButtonStyle` `"OuterBorderEdge"`, the fill under
//! the whole outline (microsoft-ui-xaml 8463f45,
//! `controls/dev/CommonStyles/Button_themeresources.xaml`,
//! `TextBox_themeresources.xaml`): the push button's and the text field's
//! outlines are `StrokeAlign::Outside`, the primary button's `Inside`; a
//! checked push button's outline, except disabled, and a checked toolbar
//! button's are `Inside` too (`ToggleButtonCheckedStateBackgroundSizing`
//! and `AppBarToggleButtonInnerBorder.BackgroundSizing`, `OuterBorderEdge`:
//! `docs/facts/windows/button.toml` on `v0.8.0-rc1`, rows W1-022, W1-100).
//! The combo box's drawing border, `Background`, states no
//! `BackgroundSizing` and no style or state sets it
//! (`controls/dev/ComboBox/ComboBox_themeresources.xaml`, from :359, :571 at
//! microsoft-ui-xaml 8463f45), so it is `Border`'s default, `InnerBorderEdge`
//! ([Border.BackgroundSizing](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.border.backgroundsizing)):
//! its outline is `StrokeAlign::Outside` too. So is the segmented control's
//! track: the Windows Community Toolkit's `Segmented` draws its group in a
//! template `Border` that states no `BackgroundSizing` (`Segmented.xaml`,
//! :69-73 at v8.2.251219), `Border`'s default `InnerBorderEdge` again, as
//! `docs/platform-facts.md` §2.25 (`disabled_opacity`) composes the group's
//! edge over the window. No source the builder reads gives another
//! control's `BackgroundSizing`: their outlines stay `Inside`.
//!
//! WinUI's elevation borders are gradients whose one edge
//! (`ControlStrokeColorSecondary`, `ControlStrokeColorOnAccentSecondary`,
//! the text field's `ControlStrongStrokeColorDefault`) differs from the
//! three other sides: the preset states each as a per-side stroke
//! ([`elevation_stroke`]), the edge side in the edge's colour and the three
//! others in theirs, the edge on the bottom except the neutral brush's in
//! dark, which is not flipped, on the top. At width 1 the edge's colour
//! covers the edge side's band (the gradient's blend falls inside the
//! corners). A toolkit of one border colour draws the three sides' colour
//! (`Stroke::prevailing`; spec §10, rule 2). The flat outlines (pressed,
//! disabled) and the high-contrast ones are uniform: wherever
//! `Contrast::High` is resolved ([`HighContrast::active`]), no outline has
//! an edge.
//!
//! An inactive window (`ThemeContext::window_active` false) has the inactive
//! title bar (`window.inactive_title_bar_background`) and the inactive title
//! colour (`window.inactive_title_bar_text_color`).
//!
//! Of the context it acts on the scheme and on the direction: a layout from
//! right to left places every per-side value on the mirrored side through the
//! shared helper ([`physical_edges`]); the one per-corner radius, the
//! selected tab's, is alike on both sides. The text scale is WinUI's (windows.md V11, W-43): every font
//! size, converted at the font DPI, grows by WinUI's formula
//! (`platform::winui_text_scale`), a large one less than a small one, not
//! rounded, and every line is the font's multiple of the size so scaled; each
//! `defined_size` stays the unscaled size. The motion preference:
//! `MotionPreference::None` collapses every transition, and so does
//! `MotionPreference::Reduced`, which is how the reader gives *Animation
//! effects* off: every change between states then ends at once, while what
//! runs for ever goes on (windows.md E101), and so does the fade of a scroll
//! bar that hides (W-99), which `MotionPreference::None` alone ends. The contrast changes the theme only where the
//! system's settings make `Contrast::High` available (their high-contrast
//! colours, spec §6, resolution step 1): the high-contrast mapping of
//! [`HighContrast`]. The accessibility flags change nothing here.
//!
//! Sources: each constant's citation names its own, a row of the fact files
//! (`windows.md`, `windows-rows.md`), `docs/platform-facts.md` by section or
//! the upstream file; a value the 0.7.2 TOML (`src/presets/windows-11.toml`)
//! marks ❓ has no source. The short names its citations use: an upstream file named
//! without a repository (`Button_themeresources.xaml:36`,
//! `Common_themeresources_any.xaml:125`) is microsoft-ui-xaml's at 8463f45
//! (`controls/dev/`), the commit the TOML's header names: a `winui3/main`
//! commit, not release 2.5.1, whose tag `winui3/release/2.5.1` is ba3a8d59
//! (`src/controls/dev/`; the files compared at both are byte-identical), and
//! the same files in WinAppSDK 1.8.12 as that header says, unless the
//! citation names microsoft-ui-xaml 2.5.1 (that tag) or the Windows
//! Community Toolkit (`Segmented.xaml` at
//! v8.2.251219); "OS probe" and `probe.toml` are the OS-reported values on
//! Windows 11 25H2 (26200) and Windows Server 2025 (26100),
//! `docs/evidence/os-probe/2026-10-11-run-38129819806`; `M2b-21` is that
//! finding of `docs/archive/todo_v0.7.0_code-review-findings.md`;
//! `soft_option` marks a field 0.7.2 lets stay unset
//! (`docs/archive/todo_v0.8.0_model-completeness-rationale.md`). 0.7.2's inheritance
//! rules (`src/resolve/inheritance.rs`, `src/resolve/validate.rs`,
//! `src/resolve/validate_helpers.rs`; `docs/inheritance-rules.toml`) where
//! 0.7.2 fills a value the TOML does not state.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::IconSet;
use crate::color::Color;
use crate::geometry::{
    CornerCurve, CornerRadius, Corners, Edges, ShadowLayer, Stroke, StrokeAlign, StrokeSide,
};
use crate::icons::{IconSizes, IconThemeSpec};
use crate::layout::{
    ArrowSide, ContextMenuDismissal, DialogAreaLinePlacement, DialogButtonOrder,
    DialogButtonShares, DialogPlacement, DialogTextAlign, LabelSide, LayoutMetrics, MenuCheckStyle,
    TitleAlign,
};
use crate::marks::{MarkShape, Marks};
use crate::motion::{
    CaretShape, CaretSpec, DragRule, MotionTokens, PanelSlide, PanelUnroll, Timing,
    TooltipReshowFrom, Transition, UiTimings,
};
use crate::paint::Paint;
use crate::palette::Palette;
use crate::platform::winui_text_scale::winui_font_px;
use crate::preset::{Preset, ResolveInputs};
use crate::presets::helpers::{
    Motion, from_the_edge, from_the_ends, motion, motion_tokens, physical_edges, rest_color_rules,
    room_at_the_ends, transition,
};
use crate::query::{
    ButtonVariant, CalendarDay, Contrast, Direction, GroupPosition, MotionPreference, Orientation,
    Scheme, StyleQuery, ThemeContext, WidgetState,
};
use crate::reader::{OsFont, SystemOverrides};
use crate::required::Unstated;
use crate::roles::{
    AccentColors, ColorRoles, RoleOrigin, SelectionColors, StatusColors, StatusKind, SurfaceColors,
};
use crate::rules::{
    ButtonMatcher, IconProp, PartProp, Patched, RuleBuilder, RuleSelector, RuleSet, TextProp,
};
use crate::style::{
    DecorationKind, FadeDrawn, FlagFade, FocusIndicator, FocusKind, FocusTrigger, FontSize,
    FontStyle, IconRenderingMode, IconStyle, PartStated, PartStyle, TextDecoration, TextStated,
    TextStyle,
};
use crate::typography::{Antialiasing, MnemonicUnderline, TextCoverage, TextRendering, Typography};
use crate::widgets::{
    ArcMotion, ArcTurns, BadgeWidget, BreadcrumbWidget, CalendarWidget, DayStrike, GroupBoxWidget,
    IndeterminateMotion, IndeterminateSegment, MessageWidget, RichTextWidget, TagWidget,
};
use crate::widgets::{
    ButtonInteraction, ComboBoxInteraction, InputInteraction, ListInteraction, MarkReveal,
    MenuInteraction, ScrollbarReveal, SidebarInteraction, SliderInteraction, TooltipDismissal,
};
use crate::widgets::{
    ButtonWidget, CardWidget, CheckboxWidget, ComboBoxWidget, DialogWidget, ExpanderWidget,
    InputWidget, LinkWidget, ListWidget, MenuBarWidget, MenuWidget, PopoverWidget,
    ProgressBarWidget, RadioWidget, ResolvedTheme, ScrollbarWidget, SegmentedControlWidget,
    SeparatorWidget, SidebarWidget, SidebarWidth, SliderWidget, SpinnerWidget, SplitterWidget,
    StatusBarWidget, SwitchWidget, TabWidget, ToolbarButtonFocus, ToolbarWidget, TooltipWidget,
    TreeWidget, WidgetOrigin,
};
use crate::window::{EdgeFlags, WindowChrome};

// ---------------------------------------------------------------------------
// The constants
// ---------------------------------------------------------------------------

/// The colours of one scheme the builder works from: the constants
/// `windows-11.toml` states, each colour from its 8-bit sRGB channels
/// ([`srgb8`]). A key 0.7.2 states with the same colour in both schemes as
/// another key's, for the same WinUI brush, shares that key's field; each
/// key's citation stands at the field.
#[derive(Clone, Copy)]
struct SchemeColors {
    window_background: Color,
    window_foreground: Color,
    window_foreground_muted: Color,
    window_border: Color,
    disabled_text: Color,
    view_background: Color,
    /// An expander's open content.
    card_fill_secondary: Color,
    accent: Color,
    accent_foreground: Color,
    accent_fill: Color,
    accent_fill_disabled: Color,
    selection_foreground: Color,
    focus_ring: Color,
    focus_ring_inner: Color,
    link: Color,
    link_hover: Color,
    link_disabled: Color,
    shadow: Color,
    error: Color,
    warning: Color,
    success: Color,
    info: Color,
    status_foreground: Color,
    control_fill: Color,
    control_fill_hover: Color,
    control_fill_pressed: Color,
    control_fill_disabled: Color,
    control_alt_fill: Color,
    control_stroke: Color,
    /// The neutral elevation borders' colour, the three sides of their
    /// gradients; a palette's `border` replaces it.
    elevation_stroke: Color,
    /// The push button's and the combo box's elevation border's edge, the
    /// fourth side of its gradient, on `elevation_edge_side`; a palette's
    /// `border` replaces it.
    elevation_edge: Color,
    /// The side `elevation_edge` lies on.
    elevation_edge_side: ElevationEdge,
    /// The text field's elevation border's edge, the bottom side of its
    /// gradient; a palette's `border` replaces it.
    text_elevation_edge: Color,
    /// The accent elevation border's colour, the three sides of its gradient;
    /// no palette replaces it.
    on_accent_stroke: Color,
    /// The accent elevation border's edge, the bottom side of its gradient;
    /// no palette replaces it.
    on_accent_edge: Color,
    strong_stroke: Color,
    strong_stroke_disabled: Color,
    strong_fill: Color,
    strong_fill_disabled: Color,
    subtle_fill: Color,
    subtle_fill_pressed: Color,
    alt_fill_tertiary: Color,
    alt_fill_quarternary: Color,
    alt_fill_disabled: Color,
    accent_text_secondary: Color,
    accent_text_disabled: Color,
    text_tertiary: Color,
    /// A combo box's arrow, pressed with the keyboard's focus.
    arrow_focused_pressed: Color,
    /// The text below a field.
    description_text: Color,
    list_disabled_text: Color,
    tab_pressed: Color,
    tab_hover: Color,
    tab_selected: Color,
    input_disabled_text: Color,
    input_active_fill: Color,
    acrylic_fill: Color,
    menu_background: Color,
    dialog_fill: Color,
    /// The flyouts' outline; a palette's `border` replaces it.
    flyout_stroke: Color,
    /// The dialog's outline; a palette's `border` replaces it.
    surface_stroke: Color,
    /// The separators' colour; a palette's `divider` replaces it.
    divider_stroke: Color,
    slider_thumb: Color,
    sidebar_background: Color,
    /// The active window's title; a palette's `foreground` replaces it.
    title: Color,
    /// An inactive window's title; a palette's `foreground_muted` replaces it
    /// outside high contrast.
    inactive_title: Color,
    error_background: Color,
    warning_background: Color,
    success_background: Color,
    info_background: Color,
    tooltip_shadow: [ShadowLayer; 1],
    /// The menu's and the combo box's open list's.
    menu_shadow: [ShadowLayer; 1],
    /// The popover's and the calendar's popup's, both a flyout's presenter
    /// (windows.md E88).
    flyout_shadow: [ShadowLayer; 1],
    dialog_shadow: [ShadowLayer; 2],
}

/// The light scheme's constants.
const LIGHT: SchemeColors = SchemeColors {
    // `defaults.background_color`: platform-facts.md (§2.1.3): Mica's solid fallback,
    // SolidBackgroundFillColorBase #F3F3F3
    // `list.header_background`: platform-facts.md (§2.15): ≈ defaults.background_color
    // `window.title_bar_background`: platform-facts.md (§2.2): the title bar's default background is
    // Mica, the TitleBar control transparent over it; Mica's solid fallback
    // SolidBackgroundFillColorBase #F3F3F3 (background_color)
    // `window.inactive_title_bar_background`: platform-facts.md (§2.2): Mica shows that fallback when
    // the window deactivates
    window_background: srgb8(0xf3f3_f3ff),
    // `defaults.text_color`: platform-facts.md: TextFillColorPrimary #E4000000; over
    // background_color #1a1a1a
    // `button.font.color`: platform-facts.md (§2.3): ButtonForeground = TextFillColorPrimary
    // #E4000000
    // `button.hover_text_color`: ButtonForegroundPointerOver = TextFillColorPrimary #E4000000
    // (Button_themeresources.xaml:133 at microsoft-ui-xaml 8463f45)
    // `combo_box.font.color`: platform-facts.md (§2.24): ComboBoxForeground = TextFillColorPrimary
    // #E4000000
    // `input.font.color`: platform-facts.md (§2.4): TextControlForeground = TextFillColorPrimary
    // #E4000000
    // `list.hover_text_color`: ListViewItemForegroundPointerOver = TextFillColorPrimary #E4000000
    // (ListViewItem_themeresources.xaml:176 at microsoft-ui-xaml 8463f45)
    // `list.selection_text_color`: windows.md U1
    // `menu.font.color`: platform-facts.md (§2.6): MenuFlyoutItemForeground = TextFillColorPrimary
    // #E4000000
    // `menu.hover_text_color`: MenuFlyoutItemForegroundPointerOver = TextFillColorPrimary
    // #E4000000; disabled TextFillColorDisabled (MenuFlyout_themeresources.xaml:178, :180 at
    // microsoft-ui-xaml 8463f45)
    // `popover.font.color`: platform-facts.md (§2.16): ← defaults.font.color
    // `segmented_control.active_text_color`: windows.md U2: the window's text
    // `sidebar.font.color`: NavigationViewItemForeground = TextFillColorPrimary #E4000000
    // (NavigationView_themeresources.xaml:87 at microsoft-ui-xaml 8463f45)
    // `sidebar.selection_text_color`: windows.md U3: the window's text
    // `tab.active_text_color`: TabViewItemHeaderForegroundSelected = TextFillColorPrimary
    // #E4000000 (TabView_themeresources.xaml:14 at microsoft-ui-xaml 8463f45)
    // `tooltip.font.color`: platform-facts.md (§2.7): ToolTipForegroundBrush = TextFillColorPrimary
    // #E4000000
    // `expander.arrow_color`: ExpanderChevronForeground = TextFillColorPrimary #E4000000
    // (Expander_themeresources.xaml:42 at microsoft-ui-xaml 8463f45)
    window_foreground: srgb8(0x0000_00e4),
    // `defaults.muted_color`: platform-facts.md: TextFillColorSecondary #9E000000; over
    // background_color #5c5c5c
    // `button.active_text_color`: ButtonForegroundPressed = TextFillColorSecondary #9E000000
    // (Button_themeresources.xaml:134)
    // `input.placeholder_color`: platform-facts.md (§2.4): TextControlPlaceholderForeground =
    // TextFillColorSecondary #9E000000
    // `tab.font.color`: platform-facts.md (§2.11): an unselected tab's label,
    // TabViewItemHeaderForeground = TextFillColorSecondary #9E000000, which the header
    // ContentPresenter takes as a ThemeResource (TabView.xaml:575; TabView_themeresources.xaml:12)
    // `tab.hover_text_color`: TabViewItemHeaderForegroundPointerOver = TextFillColorSecondary
    // #9E000000 (TabView_themeresources.xaml:15)
    // `switch.unchecked_thumb_background`: platform-facts.md (§2.21): ToggleSwitchKnobFillOff =
    // TextFillColorSecondary #9E000000
    window_foreground_muted: srgb8(0x0000_009e),
    // `defaults.border.color`: platform-facts.md (§2.1.3, §2.1.6): CardStrokeColorDefault
    // #0F000000, its alpha 15/255 the opacity below; over background_color #e5e5e5
    // `card.border.color`: platform-facts.md (§2.26): CardStrokeColorDefault #0F000000
    // (Common_themeresources_any.xaml:250 at microsoft-ui-xaml 8463f45)
    // `tab.border.color`: platform-facts.md (§2.11): the selected tab's CardStrokeColorDefault
    // #0F000000 (Common_themeresources_any.xaml:250 at microsoft-ui-xaml 8463f45), top and sides
    // `input.hover_border_color`: TextControlBorderBrushPointerOver is the rest brush,
    // TextControlElevationBorderBrush (TextBox_themeresources.xaml:135, :134 at microsoft-ui-xaml
    // 8463f45), so the input's rest border, defaults.border.color
    window_border: srgb8(0x0000_000f),
    // `defaults.disabled_text_color`: platform-facts.md: TextFillColorDisabled #5C000000; over
    // background_color #9b9b9b
    // `button.disabled_text_color`: ButtonForegroundDisabled = TextFillColorDisabled #5C000000
    // (Button_themeresources.xaml:135)
    // `checkbox.disabled_text_color`: Interactive state colors (platform-facts.md section 2.5
    // Windows) CheckBoxForegroundUncheckedDisabled = TextFillColorDisabled #5C000000
    // (CheckBox_themeresources.xaml:184 at microsoft-ui-xaml 8463f45)
    // `combo_box.disabled_text_color`: Interactive state colors (platform-facts.md section 2.24
    // Windows) ComboBoxForegroundDisabled = TextFillColorDisabled #5C000000
    // (ComboBox_themeresources.xaml:253 at microsoft-ui-xaml 8463f45)
    // `menu.disabled_text_color`: windows.md U4
    disabled_text: srgb8(0x0000_005c),
    // `defaults.surface_color`: platform-facts.md: CardBackgroundFillColorDefault #B3FFFFFF; over
    // background_color #fbfbfb
    view_background: srgb8(0xffff_ffb3),
    // `expander.content.fill`: windows.md E141: CardBackgroundFillColorSecondary #80F6F6F6
    card_fill_secondary: srgb8(0xf6f6_f680),
    // `defaults.accent_color`: SystemAccentColor, UISettings' Accent (SystemThemingInterop.cpp:262,
    // :295 at microsoft-ui-xaml 2.5.1), #0078d4 on Windows 11 25H2 (OS probe,
    // `docs/evidence/os-probe/2026-10-26-run-40348854007`, probe.toml
    // [windows.ui_settings.GetColorValue])
    accent: srgb8(0x0078_d4ff),
    // `defaults.accent_text_color`, `button.checked_text_color`: TextOnAccentFillColorPrimary
    // #FFFFFF (Common_themeresources_any.xaml:302, :216 at microsoft-ui-xaml 2.5.1), which
    // ToggleButtonForegroundChecked names (ToggleButton_themeresources.xaml:139)
    // `switch.thumb_background`: platform-facts.md (§2.21): ToggleSwitchKnobFillOn =
    // TextOnAccentFillColorPrimary #FFFFFF
    accent_foreground: srgb8(0xffff_ffff),
    // `button.primary_background`: platform-facts.md (§2.3): AccentButtonBackground =
    // AccentFillColorDefault = SystemAccentColorDark1 (Button_themeresources.xaml:103,
    // Common_themeresources_any.xaml:329 at microsoft-ui-xaml 8463f45), UISettings AccentDark1
    // #0067c0 for the accent above (OS probe, Windows 11 25H2, probe.toml); primary_text_color
    // stays ← accent_text_color
    // `button.checked_background`: platform-facts.md (§2.3): ToggleButtonBackgroundChecked =
    // AccentFillColorDefault = SystemAccentColorDark1, UISettings AccentDark1 #0067c0 for the
    // accent above (OS probe, Windows 11 25H2); ToggleButtonForegroundChecked =
    // TextOnAccentFillColorPrimary #FFFFFF
    // `checkbox.checked_background`: platform-facts.md (§2.5): CheckBoxCheckBackgroundFillChecked =
    // AccentFillColorDefault = SystemAccentColorDark1 (CheckBox_themeresources.xaml:233,
    // Common_themeresources_any.xaml:329 at microsoft-ui-xaml 8463f45), UISettings AccentDark1
    // #0067c0 for the accent above (OS probe, Windows 11 25H2, probe.toml); the radio's
    // RadioButtonOuterEllipseCheckedFill is the same brush (RadioButton_themeresources.xaml:146)
    // `progress_bar.fill_color`: platform-facts.md (§2.10): ProgressBarForeground =
    // AccentFillColorDefault = SystemAccentColorDark1 (ProgressBar_themeresources.xaml:22,
    // Common_themeresources_any.xaml:329 at microsoft-ui-xaml 8463f45), UISettings AccentDark1
    // #0067c0 for the accent above (OS probe, Windows 11 25H2, probe.toml)
    // `slider.fill_color`: platform-facts.md (§2.9): SliderTrackValueFill = AccentFillColorDefault =
    // SystemAccentColorDark1 (Slider_themeresources.xaml:128, Common_themeresources_any.xaml:329 at
    // microsoft-ui-xaml 8463f45), UISettings AccentDark1 #0067c0 for the accent above (OS probe,
    // Windows 11 25H2, probe.toml)
    // `spinner.fill_color`: platform-facts.md (§2.23): ProgressRingForegroundThemeBrush =
    // AccentFillColorDefault, UISettings AccentDark1 #0067c0 for the accent above (OS probe, Windows
    // 11 25H2, probe.toml)
    // `switch.checked_background`: platform-facts.md (§2.21): ToggleSwitchFillOn =
    // AccentFillColorDefault = SystemAccentColorDark1 (ToggleSwitch_themeresources.xaml:143,
    // Common_themeresources_any.xaml:329 at microsoft-ui-xaml 8463f45), UISettings AccentDark1
    // #0067c0 for the accent above (OS probe, Windows 11 25H2, probe.toml)
    // `toolbar.button_checked_background`: platform-facts.md (§2.13):
    // AppBarToggleButtonBackgroundChecked = AccentFillColorDefault = SystemAccentColorDark1,
    // #0067c0 for the accent above (AppBarToggleButton_themeresources.xaml:9)
    // `input.focus_border_color`: TextControlBorderBrushFocused =
    // TextControlElevationBorderFocusedBrush, a 2px bottom line in SystemAccentColorDark1 over
    // ControlStrokeColorDefault (TextBox_themeresources.xaml:136, :164-173 at microsoft-ui-xaml
    // 8463f45), UISettings AccentDark1 for the accent above (OS probe, Windows 11 25H2)
    // `link.active_text_color`: windows.md U5
    accent_fill: srgb8(0x0067_c0ff),
    // `slider.disabled_fill_color`: SliderTrackValueFillDisabled = AccentFillColorDisabled
    // #37000000 (Slider_themeresources.xaml:131; Common_themeresources_any.xaml:242 at
    // microsoft-ui-xaml 8463f45)
    // `switch.disabled_checked_background`: ToggleSwitchFillOnDisabled = AccentFillColorDisabled
    // #37000000 (ToggleSwitch_themeresources.xaml:146; Common_themeresources_any.xaml:242 at
    // microsoft-ui-xaml 8463f45)
    // a disabled checked or mixed box's fill and a disabled checked radio's circle, fill and
    // stroke: CheckBoxCheckBackgroundFillCheckedDisabled, …FillIndeterminateDisabled,
    // RadioButtonOuterEllipseCheckedFillDisabled, …CheckedStrokeDisabled =
    // AccentFillColorDisabledBrush (CheckBox_themeresources.xaml:236, :240;
    // RadioButton_themeresources.xaml:149, :145 at microsoft-ui-xaml 8463f45)
    accent_fill_disabled: srgb8(0x0000_0037),
    // `defaults.selection_text_color`: selection_background ← accent_color: platform-facts.md
    // (§2.1.3), a text box's TextControlSelectionHighlightColor =
    // AccentFillColorSelectedTextBackground = SystemAccentColor platform-facts.md:
    // COLOR_HIGHLIGHTTEXT, #ffffff on Windows 11 25H2 (OS probe); WinUI states no selected-text
    // foreground
    selection_foreground: srgb8(0xffff_ffff),
    // `defaults.focus_ring_color`: platform-facts.md (§2.1.5): SystemControlFocusVisualPrimaryBrush
    // = FocusStrokeColorOuter #E4000000
    focus_ring: srgb8(0x0000_00e4),
    // platform-facts.md (§2.1.5): focus_ring_color: the 1px inner ring FocusStrokeColorInner
    // #B3FFFFFF
    focus_ring_inner: srgb8(0xffff_ffb3),
    // `defaults.link_color`: platform-facts.md: HyperlinkForeground = SystemAccentColorDark2,
    // UISettings AccentDark2 for the accent above (OS probe, Windows 11 25H2)
    link: srgb8(0x003e_92ff),
    // `link.hover_text_color`: Interactive state colors (platform-facts.md section 2.28 Windows)
    // HyperlinkForegroundPointerOver = SystemAccentColorDark3, HyperlinkForegroundPressed =
    // SystemAccentColorDark1 (Hyperlink_themeresources.xaml:16-17,
    // Common_themeresources_any.xaml:298-299 at microsoft-ui-xaml 8463f45), UISettings AccentDark3
    // / AccentDark1 (OS probe, Windows 11 25H2)
    link_hover: srgb8(0x001a_68ff),
    // `link.disabled_text_color`: HyperlinkButtonForegroundDisabled = AccentTextFillColorDisabled
    // #5C000000 (HyperlinkButton_themeresources.xaml:23)
    link_disabled: srgb8(0x0000_005c),
    // `defaults.shadow_color`: the menu's layer (windows.md D17, fits.md S6); a popup that states
    // its layers does not read it
    shadow: srgb8(0x0000_0024),
    // `defaults.danger_color`: SystemFillColorCritical #C42B1C (Common_themeresources_any.xaml:372,
    // :282 at microsoft-ui-xaml 2.5.1)
    error: srgb8(0xc42b_1cff),
    // `defaults.warning_color`: SystemFillColorCaution #9D5D00 (Common_themeresources_any.xaml:371,
    // :281 at microsoft-ui-xaml 2.5.1)
    warning: srgb8(0x9d5d_00ff),
    // `defaults.success_color`: SystemFillColorSuccess #0F7B0F (Common_themeresources_any.xaml:370,
    // :280 at microsoft-ui-xaml 2.5.1)
    success: srgb8(0x0f7b_0fff),
    // `defaults.info_color`: SystemFillColorAttention = SystemAccentColor
    // (Common_themeresources_any.xaml:369 at microsoft-ui-xaml 2.5.1), the accent above, #0078d4
    info: srgb8(0x0078_d4ff),
    // `defaults.danger_text_color`: platform-facts.md (§2.1.4): InfoBar *SeverityIconForeground =
    // TextFillColorInverse #FFFFFF
    // `defaults.warning_text_color`, `defaults.success_text_color`, `defaults.info_text_color`:
    // InfoBar{Warning,Success,Informational}SeverityIconForeground = TextFillColorInverseBrush
    // (InfoBar_themeresources.xaml:14-16, :33-35), TextFillColorInverse #FFFFFF
    // (Common_themeresources_any.xaml:296, :213 at microsoft-ui-xaml 2.5.1)
    status_foreground: srgb8(0xffff_ffff),
    // `button.background_color`: platform-facts.md (§2.3): ButtonBackground =
    // ControlFillColorDefault #B3FFFFFF
    // `combo_box.background_color`: platform-facts.md (§2.24): ComboBoxBackground =
    // ControlFillColorDefault #B3FFFFFF
    // `input.background_color`: platform-facts.md (§2.4): TextControlBackground =
    // ControlFillColorDefault #B3FFFFFF
    // `segmented_control.active_background`: platform-facts.md (§2.25): the selected item,
    // ControlFillColorDefault lettered TextFillColorPrimary #B3FFFFFF and #E4000000
    // (SegmentedItem.xaml:130-131, :154-155; Common_themeresources_any.xaml:219, :209); its accent
    // pill has no field
    control_fill: srgb8(0xffff_ffb3),
    // `button.hover_background`: Interactive state colors (platform-facts.md section 2.3 Windows)
    // platform-facts.md (§2.3): ButtonBackgroundPointerOver = ControlFillColorSecondary #80F9F9F9
    // replaces the rest fill, the brush as it is drawn (windows.md E4)
    // `combo_box.hover_background`: ComboBoxBackgroundPointerOver = ControlFillColorSecondary
    // #80F9F9F9 (ComboBox_themeresources.xaml:243; Common_themeresources_any.xaml:220 at
    // microsoft-ui-xaml 8463f45) replaces the rest fill
    // a hovered text field: TextControlBackgroundPointerOver, the same brush (windows.md E4)
    control_fill_hover: srgb8(0xf9f9_f980),
    // `button.active_background`: platform-facts.md (§2.3): ButtonBackgroundPressed =
    // ControlFillColorTertiary #4DF9F9F9, the brush as it is drawn (windows.md E4);
    // ComboBoxBackgroundPressed the same one
    control_fill_pressed: srgb8(0xf9f9_f94d),
    // `button.disabled_background`, `combo_box.disabled_background`, `input.disabled_background`:
    // ButtonBackgroundDisabled, ComboBoxBackgroundDisabled and TextControlBackgroundDisabled =
    // ControlFillColorDisabled #4DF9F9F9 (windows.md D5, D6)
    control_fill_disabled: srgb8(0xf9f9_f94d),
    // `checkbox.unchecked_background`: platform-facts.md (§2.5):
    // CheckBoxCheckBackgroundFillUnchecked = ControlAltFillColorSecondary #06000000
    // `switch.unchecked_background`: platform-facts.md (§2.21): ToggleSwitchFillOff =
    // ControlAltFillColorSecondary #06000000, inside ToggleSwitchStrokeOff
    // (unchecked_track_border_color)
    // `segmented_control.background_color`: platform-facts.md (§2.25): the Windows Community Toolkit
    // Segmented's group, ControlAltFillColorSecondary #06000000 (Segmented.xaml:19-20 at
    // v8.2.251219; Common_themeresources_any.xaml:234 at microsoft-ui-xaml 8463f45)
    control_alt_fill: srgb8(0x0000_0006),
    // `segmented_control.border.color`: platform-facts.md (§2.25): ControlStrokeColorDefault
    // (#0F000000, Segmented.xaml:21-22; Common_themeresources_any.xaml:243); its width and radius,
    // 1 and 4, are the defaults' (platform-facts.md)
    control_stroke: srgb8(0x0000_000f),
    // the push button's, the combo box's and the text field's outline at rest, hovered and
    // disabled: ButtonBorderBrush, …PointerOver, ComboBoxBorderBrush, …PointerOver =
    // ControlElevationBorderBrush and TextControlBorderBrush, …PointerOver =
    // TextControlElevationBorderBrush, gradients whose three sides are ControlStrokeColorDefault
    // #0F000000 (the fourth, ControlStrokeColorSecondary or the text field's
    // ControlStrongStrokeColorDefault, `elevation_edge` and `text_elevation_edge`); disabled,
    // ButtonBorderBrushDisabled, ComboBoxBorderBrushDisabled, TextControlBorderBrushDisabled =
    // ControlStrokeColorDefaultBrush, flat (Button_themeresources.xaml:136-137, :139,
    // ComboBox_themeresources.xaml:264-265, :267, TextBox_themeresources.xaml:134-135, :137,
    // Common_themeresources_any.xaml:382-390, :243 at microsoft-ui-xaml 8463f45; platform-facts.md
    // (§2.4); `docs/todo_v0.7.1_model-completeness-spike-w-coverage.md` on `v0.8.0-rc1`, appendix;
    // `docs/facts/windows/roles.toml` there, row W3-15); CardStrokeColorDefault, the default
    // border, is the same #0F000000 (Common_themeresources_any.xaml:250)
    elevation_stroke: srgb8(0x0000_000f),
    // `button.body`, `combo_box.field` the outline's edge: windows.md D50:
    // ControlElevationBorderBrush's edge, ControlStrokeColorSecondary #29000000, the stop at 0.33
    // of its 0 to 3 px extent, on the bottom: the light brush is flipped (ScaleTransform
    // ScaleY="-1" CenterY="0.5") (Common_themeresources_any.xaml:382-390, :244 at microsoft-ui-xaml
    // 8463f45; `docs/facts/windows/roles.toml` on `v0.8.0-rc1`, row W3-15)
    elevation_edge: srgb8(0x0000_0029),
    elevation_edge_side: ElevationEdge::Bottom,
    // TextControlElevationBorderBrush's edge, ControlStrongStrokeColorDefault #72000000, the stop
    // at 0.5 of its 0 to 2 px extent, on the bottom: the brush is flipped (ScaleTransform
    // ScaleY="-1" CenterY="0.5") (TextBox_themeresources.xaml:155-163;
    // Common_themeresources_any.xaml:252 at microsoft-ui-xaml 8463f45; platform-facts.md (§2.4))
    text_elevation_edge: srgb8(0x0000_0072),
    // `button.body`, `toolbar.button` stroke, the primary one's and a checked one's, at rest and
    // hovered: windows.md D50; windows-rows.md W-25: AccentButtonBorderBrush, …PointerOver,
    // ToggleButtonBorderBrushChecked, …CheckedPointerOver, AppBarToggleButtonBorderBrushChecked,
    // …CheckedPointerOver = AccentControlElevationBorderBrush, a gradient whose three sides are
    // ControlStrokeColorOnAccentDefault #14FFFFFF (the fourth, `on_accent_edge`)
    // (Button_themeresources.xaml:111-112, ToggleButton_themeresources.xaml:151-152,
    // AppBarToggleButton_themeresources.xaml:160-161; Common_themeresources_any.xaml:397-405, :245
    // at microsoft-ui-xaml 8463f45; `docs/facts/windows/button.toml` and `roles.toml` on
    // `v0.8.0-rc1`, rows W1-020, W1-022, W1-100, W3-15)
    on_accent_stroke: srgb8(0xffff_ff14),
    // `button.body`, `toolbar.button` the accent outline's edge: windows.md D50:
    // AccentControlElevationBorderBrush's edge, ControlStrokeColorOnAccentSecondary #66000000, the
    // stop at 0.33 of its 0 to 3 px extent, on the bottom: the brush is flipped (ScaleTransform
    // ScaleY="-1" CenterY="0.5") (Common_themeresources_any.xaml:397-405, :398-400, :246 at
    // microsoft-ui-xaml 8463f45; `docs/facts/windows/roles.toml` on `v0.8.0-rc1`, row W3-15)
    on_accent_edge: srgb8(0x0000_0066),
    // `checkbox.unchecked_border_color`: platform-facts.md (§2.5):
    // CheckBoxCheckBackgroundStrokeUnchecked = ControlStrongStrokeColorDefault #72000000
    // `progress_bar.track_color`: platform-facts.md (§2.10): ProgressBarBackground =
    // ControlStrongStrokeColorDefault #72000000
    // `switch.unchecked_track_border_color`: platform-facts.md (§2.21): ToggleSwitchStrokeOff =
    // ControlStrongStrokeColorDefault #72000000 (ToggleSwitch_themeresources.xaml:139;
    // Common_themeresources_any.xaml:252), the off track's OuterBorder stroke; its hover and
    // pressed strokes are the same (platform-facts.md)
    strong_stroke: srgb8(0x0000_0072),
    // `switch.disabled_unchecked_track_border_color`: platform-facts.md (§2.21):
    // ToggleSwitchStrokeOffDisabled = ControlStrongStrokeColorDisabled #37000000
    // (ToggleSwitch_themeresources.xaml:142; Common_themeresources_any.xaml:253)
    // a disabled checked or mixed box's stroke: CheckBoxCheckBackgroundStrokeCheckedDisabled,
    // …StrokeIndeterminateDisabled = ControlStrongStrokeColorDisabledBrush
    // (CheckBox_themeresources.xaml:224, :228, set at :465, :578 at microsoft-ui-xaml 8463f45)
    strong_stroke_disabled: srgb8(0x0000_0037),
    // `slider.track_color`: platform-facts.md (§2.9): SliderTrackFill =
    // ControlStrongFillColorDefault #72000000; the outer thumb, SliderOuterThumbBackground =
    // ControlSolidFillColorDefault #FFFFFF
    strong_fill: srgb8(0x0000_0072),
    // `slider.disabled_track_color`: SliderTrackFillDisabled = ControlStrongFillColorDisabled
    // #51000000 (Slider_themeresources.xaml:127; Common_themeresources_any.xaml:227 at
    // microsoft-ui-xaml 8463f45)
    strong_fill_disabled: srgb8(0x0000_0051),
    // `list.hover_background`: Interactive state colors (platform-facts.md section 2.15 Windows)
    // platform-facts.md (§2.15): ListViewItemBackgroundPointerOver = SubtleFillColorSecondary
    // #09000000
    // `list.selection_background`: platform-facts.md (§2.15): ListViewItemBackgroundSelected =
    // SubtleFillColorSecondary #09000000; ListViewItemForegroundSelected = TextFillColorPrimary
    // #E4000000
    // `menu.hover_background`: Interactive state colors (platform-facts.md section 2.6 Windows)
    // platform-facts.md (§2.6): MenuFlyoutItemBackgroundPointerOver = SubtleFillColorSecondary
    // #09000000
    // `sidebar.hover_background`: Interactive state colors (platform-facts.md section 2.12 Windows)
    // platform-facts.md (§2.12): NavigationViewItemBackgroundPointerOver = SubtleFillColorSecondary
    // #09000000
    // `sidebar.selection_background`: platform-facts.md (§2.12): NavigationViewItemBackgroundSelected
    // = SubtleFillColorSecondary #09000000; NavigationViewItemForegroundSelected =
    // TextFillColorPrimary #E4000000
    // `segmented_control.hover_background`: platform-facts.md (§2.25): SubtleFillColorSecondary laid
    // over the group's fill, the item's rest fill being transparent: a layer, as the list's and the
    // sidebar's hovers (#09000000, SegmentedItem.xaml:128-129; Common_themeresources_any.xaml:230)
    // `toolbar.button_hover_background`: platform-facts.md (§2.13): AppBarButtonBackgroundPointerOver
    // = SubtleFillColorSecondary (AppBarButton_themeresources.xaml:6 at microsoft-ui-xaml 8463f45)
    subtle_fill: srgb8(0x0000_0009),
    // `toolbar.button_active_background`: platform-facts.md (§2.13): AppBarButtonBackgroundPressed
    // = SubtleFillColorTertiary (AppBarButton_themeresources.xaml:7)
    subtle_fill_pressed: srgb8(0x0000_0006),
    // a pressed unchecked check box's fill, CheckBoxCheckBackgroundFillUncheckedPressed
    // (CheckBox_themeresources.xaml:231), and a pressed off switch's track, ToggleSwitchFillOffPressed
    // (ToggleSwitch_themeresources.xaml:137): ControlAltFillColorQuarternary #18000000
    // (Common_themeresources_any.xaml:236 at microsoft-ui-xaml 8463f45)
    // a pressed splitter: the same brush (windows.md D23)
    alt_fill_quarternary: srgb8(0x0000_0018),
    // `switch.disabled_unchecked_background`: ToggleSwitchFillOffDisabled =
    // ControlAltFillColorDisabled #00FFFFFF (ToggleSwitch_themeresources.xaml:138;
    // Common_themeresources_any.xaml:237)
    // `checkbox.disabled_background`: a disabled empty check box's and radio button's fill, the
    // same brush (windows.md D7, E31)
    alt_fill_disabled: srgb8(0xffff_ff00),
    // `checkbox.checkmark`, `toolbar.button_label` CHECKED and PRESSED: windows-rows.md W-7, W-25:
    // CheckBoxCheckGlyphForegroundCheckedPressed = TextOnAccentFillColorSecondary #B3FFFFFF
    // (CheckBox_themeresources.xaml:247; Common_themeresources_any.xaml:217)
    accent_text_secondary: srgb8(0xffff_ffb3),
    // a disabled checked or mixed box's mark, CheckBoxCheckGlyphForegroundCheckedDisabled and
    // …IndeterminateDisabled = TextOnAccentFillColorDisabledBrush (CheckBox_themeresources.xaml:248,
    // :252, set at :471, :587 at microsoft-ui-xaml 8463f45): TextOnAccentFillColorDisabled #FFFFFF
    // (Common_themeresources_any.xaml:218)
    // a disabled on switch's thumb (windows.md E2) and a disabled primary button's label (X11)
    accent_text_disabled: srgb8(0xffff_ffff),
    // a pressed tab's and a pressed breadcrumb item's label: TabViewItemHeaderForegroundPressed,
    // BreadcrumbBarPressedForegroundBrush = TextFillColorTertiary #72000000 (windows.md W-3, W-21)
    text_tertiary: srgb8(0x0000_0072),
    // ComboBoxDropDownGlyphForegroundFocusedPressed: SystemControlHighlightAltBaseMediumHighBrush =
    // SystemBaseMediumHighColor #CC000000 (windows.md E137)
    arrow_focused_pressed: srgb8(0x0000_00cc),
    // `input.helper_text`, `text_area.helper_text`: SystemControlDescriptionTextForegroundBrush =
    // SystemBaseMediumColor #99000000 (windows.md E136)
    description_text: srgb8(0x0000_0099),
    // `list.disabled_text_color`: a disabled item fades to ListViewItemDisabledThemeOpacity 0.3,
    // its text #E4000000 with it: 228 × 0.3 = 68.4 (windows.md D8, D9)
    list_disabled_text: srgb8(0x0000_0044),
    // `tab.tab` PRESSED: windows-rows.md W-13; windows.md E140:
    // TabViewItemHeaderBackgroundPressed = LayerOnMicaBaseAltFillColorDefault #B3FFFFFF
    // (TabView_themeresources.xaml:10; TabView.xaml:327; Common_themeresources_any.xaml:268)
    tab_pressed: srgb8(0xffff_ffb3),
    // `checkbox.hover_background`: CheckBoxCheckBackgroundFillUncheckedPointerOver =
    // ControlAltFillColorTertiaryBrush (CheckBox_themeresources.xaml:230), and the radio button's
    // RadioButtonOuterEllipseFillPointerOver the same brush (RadioButton_themeresources.xaml:139):
    // ControlAltFillColorTertiary #0F000000 (Common_themeresources_any.xaml:321, :235 at
    // microsoft-ui-xaml 8463f45), the whole hovered fill in place of the rest one (spec §6, step 2)
    // `switch.hover_unchecked_background`: ToggleSwitchFillOffPointerOver, the same brush
    // (ToggleSwitch_themeresources.xaml:136), as it is drawn (windows.md E4)
    // a hovered splitter: the same brush (windows.md D23)
    alt_fill_tertiary: srgb8(0x0000_000f),
    // `tab.hover_background`: soft_option: TabViewItemHeaderBackgroundPointerOver =
    // LayerOnMicaBaseAltFillColorSecondary #0A000000 (TabView_themeresources.xaml:9;
    // Common_themeresources_any.xaml:269), over a transparent rest fill
    tab_hover: srgb8(0x0000_000a),
    // `tab.active_background`: Interactive state colors (platform-facts.md section 2.11 Windows)
    // platform-facts.md (§2.11): TabViewItemHeaderBackgroundSelected =
    // SolidBackgroundFillColorTertiary #F9F9F9 (TabView_themeresources.xaml:7;
    // Common_themeresources_any.xaml:274 at microsoft-ui-xaml 8463f45)
    tab_selected: srgb8(0xf9f9_f9ff),
    // `input.disabled_text_color`: Interactive state colors (platform-facts.md section 2.4 Windows)
    // TextControlForegroundDisabled = TemporaryTextFillColorDisabled #5C010101
    // (TextBox_themeresources.xaml:141, :129 at microsoft-ui-xaml 8463f45)
    input_disabled_text: srgb8(0x0101_015c),
    // a focused text field, TextControlBackgroundFocused (windows.md D22), and the calendar's
    // panel, CalendarViewBackground (W-27): ControlFillColorInputActive #FFFFFF
    input_active_fill: srgb8(0xffff_ffff),
    // `tooltip.background_color`: platform-facts.md (§2.7): ToolTipBackgroundBrush =
    // AcrylicInAppFillColorDefault, its FallbackColor #F9F9F9
    // `popover.background_color`: platform-facts.md (§2.16): AcrylicInAppFillColorDefault's
    // FallbackColor #F9F9F9
    // the scroll bar's track under the pointer, ScrollBarTrackFillPointerOver (windows.md E3,
    // measured/windows.md R8), and the open list of a combo box, ComboBoxDropDownBackground (W-58):
    // the same brush
    acrylic_fill: srgb8(0xf9f9_f9ff),
    // `menu.background_color`: platform-facts.md (§2.6): MenuFlyoutPresenterBackground is
    // transparent over the presenter's DesktopAcrylicBackdrop,
    // AcrylicBackgroundFillColorDefaultBackdrop; the brush of that name falls back to #F9F9F9
    // (windows.md D21; measured/windows.md A32)
    menu_background: srgb8(0xf9f9_f9ff),
    // `dialog.background_color`: the title and content area, LayerFillColorAlt #FFFFFF, the larger
    // part of the panel (windows.md X2)
    dialog_fill: srgb8(0xffff_ffff),
    // `popover.border.color`: platform-facts.md (§2.16): FlyoutBorderThemeBrush =
    // SurfaceStrokeColorFlyout #0F000000 (FlyoutPresenter_themeresources.xaml:16, :6, :27;
    // Common_themeresources_any.xaml:255)
    // the tooltip's, the menu's and the open combo box's outline: the same brush (windows.md X3,
    // W-45, W-58)
    flyout_stroke: srgb8(0x0000_000f),
    // `dialog.border.color`: ContentDialogBorderBrush = SurfaceStrokeColorDefault #66757575
    // (windows.md X1)
    surface_stroke: srgb8(0x7575_7566),
    // `separator.line_color`, `menu.separator_color`: DividerStrokeColorDefault #0F000000
    // (windows.md X4)
    divider_stroke: srgb8(0x0000_000f),
    // `slider.thumb_color`: windows.md U6
    slider_thumb: srgb8(0xffff_ffff),
    // `sidebar.background_color`: platform-facts.md (§2.12): the docked pane,
    // NavigationViewExpandedPaneBackground = SolidBackgroundFillColorTransparent #00F3F3F3, so the
    // window shows through
    sidebar_background: srgb8(0xf3f3_f300),
    // `window.title_bar_font.color`, `window.inactive_title_bar_text_color`: the system's own title
    // bar, as it is drawn (windows.md E8)
    title: srgb8(0x0000_00ff),
    inactive_title: srgb8(0x9191_91ff),
    // the message's fills: SystemFillColorCriticalBackground, …CautionBackground,
    // …SuccessBackground and …AttentionBackground (windows.md W-19, W-64)
    error_background: srgb8(0xfde7_e9ff),
    warning_background: srgb8(0xfff4_ceff),
    success_background: srgb8(0xdff6_ddff),
    info_background: srgb8(0xf6f6_f680),
    // fitted to the captures (fits.md S5, S6, S7, S8); WinUI casts them from its elevations, whose
    // layers no source states
    tooltip_shadow: [shadow(3.8, 6.0, -0.6, srgb8(0x0000_0021))],
    menu_shadow: [shadow(8.7, 12.0, -1.8, srgb8(0x0000_0024))],
    flyout_shadow: [shadow(7.8, 11.4, -1.1, srgb8(0x0000_0024))],
    dialog_shadow: [
        shadow(3.0, 12.0, 1.8, srgb8(0x0000_0018)),
        shadow(37.0, 39.0, -1.4, srgb8(0x0000_0021)),
    ],
};

/// The dark scheme's constants.
const DARK: SchemeColors = SchemeColors {
    // `defaults.background_color`: platform-facts.md (§2.1.3): Mica's solid fallback,
    // SolidBackgroundFillColorBase #202020
    // `list.header_background`: platform-facts.md (§2.15): ≈ defaults.background_color
    // `window.title_bar_background`: platform-facts.md (§2.2): the title bar's default background is
    // Mica, the TitleBar control transparent over it; Mica's solid fallback
    // SolidBackgroundFillColorBase #202020 (background_color)
    // `window.inactive_title_bar_background`: platform-facts.md (§2.2): Mica shows that fallback when
    // the window deactivates
    window_background: srgb8(0x2020_20ff),
    // `defaults.text_color`: platform-facts.md: TextFillColorPrimary #FFFFFF
    // `button.font.color`: platform-facts.md (§2.3): ButtonForeground = TextFillColorPrimary #FFFFFF
    // `button.hover_text_color`: ButtonForegroundPointerOver = TextFillColorPrimary #FFFFFF
    // (Button_themeresources.xaml:35 at microsoft-ui-xaml 8463f45)
    // `combo_box.font.color`: platform-facts.md (§2.24): ComboBoxForeground = TextFillColorPrimary
    // #FFFFFF
    // `input.font.color`: platform-facts.md (§2.4): TextControlForeground = TextFillColorPrimary
    // #FFFFFF
    // `list.hover_text_color`: ListViewItemForegroundPointerOver = TextFillColorPrimary #FFFFFF
    // (ListViewItem_themeresources.xaml:24 at microsoft-ui-xaml 8463f45)
    // `list.selection_text_color`: windows.md U1
    // `menu.font.color`: platform-facts.md (§2.6): MenuFlyoutItemForeground = TextFillColorPrimary
    // #FFFFFF
    // `menu.hover_text_color`: MenuFlyoutItemForegroundPointerOver = TextFillColorPrimary #FFFFFF;
    // disabled TextFillColorDisabled (MenuFlyout_themeresources.xaml:12, :14 at microsoft-ui-xaml
    // 8463f45)
    // `popover.font.color`, `segmented_control.active_text_color`, `sidebar.selection_text_color`:
    // windows.md U7, U2, U3: the window's text
    // `sidebar.font.color`: NavigationViewItemForeground = TextFillColorPrimary #FFFFFF
    // (NavigationView_themeresources.xaml:21 at microsoft-ui-xaml 8463f45)
    // `tab.active_text_color`: TabViewItemHeaderForegroundSelected = TextFillColorPrimary #FFFFFF
    // (TabView_themeresources.xaml:92 at microsoft-ui-xaml 8463f45)
    // `tooltip.font.color`: platform-facts.md (§2.7): ToolTipForegroundBrush = TextFillColorPrimary
    // #FFFFFF
    // `expander.arrow_color`: ExpanderChevronForeground = TextFillColorPrimary #FFFFFF
    // (Expander_themeresources.xaml:18 at microsoft-ui-xaml 8463f45)
    window_foreground: srgb8(0xffff_ffff),
    // `defaults.muted_color`: platform-facts.md: TextFillColorSecondary #C5FFFFFF; over
    // background_color #cccccc
    // `button.active_text_color`: ButtonForegroundPressed = TextFillColorSecondary #C5FFFFFF
    // (Button_themeresources.xaml:36)
    // `input.placeholder_color`: platform-facts.md (§2.4): TextControlPlaceholderForeground =
    // TextFillColorSecondary #C5FFFFFF
    // `tab.font.color`: platform-facts.md (§2.11): an unselected tab's label,
    // TabViewItemHeaderForeground = TextFillColorSecondary #C5FFFFFF, which the header
    // ContentPresenter takes as a ThemeResource (TabView.xaml:575; TabView_themeresources.xaml:90)
    // `tab.hover_text_color`: TabViewItemHeaderForegroundPointerOver = TextFillColorSecondary
    // #C5FFFFFF (TabView_themeresources.xaml:93)
    // `switch.unchecked_thumb_background`: platform-facts.md (§2.21): ToggleSwitchKnobFillOff =
    // TextFillColorSecondary #C5FFFFFF
    window_foreground_muted: srgb8(0xffff_ffc5),
    // `defaults.border.color`: platform-facts.md (§2.1.3, §2.1.6): CardStrokeColorDefault
    // #19000000, its alpha 25/255 the opacity below; over background_color #1d1d1d
    // `card.border.color`: platform-facts.md (§2.26): CardStrokeColorDefault #19000000
    // (Common_themeresources_any.xaml:46 at microsoft-ui-xaml 8463f45)
    // `tab.border.color`: platform-facts.md (§2.11): the selected tab's CardStrokeColorDefault
    // #19000000 (Common_themeresources_any.xaml:46 at microsoft-ui-xaml 8463f45), top and sides
    // `input.hover_border_color`: TextControlBorderBrushPointerOver is the rest brush,
    // TextControlElevationBorderBrush (TextBox_themeresources.xaml:28, :27 at microsoft-ui-xaml
    // 8463f45), so the input's rest border, defaults.border.color
    window_border: srgb8(0x0000_0019),
    // `defaults.disabled_text_color`: platform-facts.md: TextFillColorDisabled #5DFFFFFF; over
    // background_color #717171
    // `button.disabled_text_color`: ButtonForegroundDisabled = TextFillColorDisabled #5DFFFFFF
    // (Button_themeresources.xaml:37)
    // `checkbox.disabled_text_color`: Interactive state colors (platform-facts.md section 2.5
    // Windows) CheckBoxForegroundUncheckedDisabled = TextFillColorDisabled #5DFFFFFF
    // (CheckBox_themeresources.xaml:8 at microsoft-ui-xaml 8463f45)
    // `combo_box.disabled_text_color`: Interactive state colors (platform-facts.md section 2.24
    // Windows) ComboBoxForegroundDisabled = TextFillColorDisabled #5DFFFFFF
    // (ComboBox_themeresources.xaml:43 at microsoft-ui-xaml 8463f45)
    // `menu.disabled_text_color`: windows.md U4
    disabled_text: srgb8(0xffff_ff5d),
    // `defaults.surface_color`: platform-facts.md: CardBackgroundFillColorDefault #0DFFFFFF; over
    // background_color #2b2b2b
    view_background: srgb8(0xffff_ff0d),
    // `expander.content.fill`: windows.md E141: CardBackgroundFillColorSecondary #08FFFFFF
    card_fill_secondary: srgb8(0xffff_ff08),
    // `defaults.accent_color`: SystemAccentColor, UISettings' Accent (SystemThemingInterop.cpp:262,
    // :295 at microsoft-ui-xaml 2.5.1), #0078d4 on Windows 11 25H2 (OS probe,
    // `docs/evidence/os-probe/2026-10-26-run-40348854007`, probe.toml
    // [windows.ui_settings.GetColorValue])
    accent: srgb8(0x0078_d4ff),
    // `defaults.accent_text_color`, `button.checked_text_color`: TextOnAccentFillColorPrimary
    // #000000 (Common_themeresources_any.xaml:98, :12 at microsoft-ui-xaml 2.5.1), which
    // ToggleButtonForegroundChecked names (ToggleButton_themeresources.xaml:23)
    // `switch.thumb_background`: platform-facts.md (§2.21): ToggleSwitchKnobFillOn =
    // TextOnAccentFillColorPrimary #000000
    accent_foreground: srgb8(0x0000_00ff),
    // `button.primary_background`: platform-facts.md (§2.3): AccentButtonBackground =
    // AccentFillColorDefault = SystemAccentColorLight2 (Button_themeresources.xaml:5,
    // Common_themeresources_any.xaml:125 at microsoft-ui-xaml 8463f45), UISettings AccentLight2
    // #4cc2ff for the accent above (OS probe, Windows 11 25H2, probe.toml); primary_text_color
    // stays ← accent_text_color
    // `button.checked_background`: platform-facts.md (§2.3): ToggleButtonBackgroundChecked =
    // AccentFillColorDefault = SystemAccentColorLight2, UISettings AccentLight2 #4cc2ff for the
    // accent above (OS probe, Windows 11 25H2); ToggleButtonForegroundChecked =
    // TextOnAccentFillColorPrimary #000000
    // `checkbox.checked_background`: platform-facts.md (§2.5): CheckBoxCheckBackgroundFillChecked =
    // AccentFillColorDefault = SystemAccentColorLight2 (CheckBox_themeresources.xaml:57,
    // Common_themeresources_any.xaml:125 at microsoft-ui-xaml 8463f45), UISettings AccentLight2
    // #4cc2ff for the accent above (OS probe, Windows 11 25H2, probe.toml); the radio's
    // RadioButtonOuterEllipseCheckedFill is the same brush (RadioButton_themeresources.xaml:30)
    // `progress_bar.fill_color`: platform-facts.md (§2.10): ProgressBarForeground =
    // AccentFillColorDefault = SystemAccentColorLight2 (ProgressBar_themeresources.xaml:6,
    // Common_themeresources_any.xaml:125 at microsoft-ui-xaml 8463f45), UISettings AccentLight2
    // #4cc2ff for the accent above (OS probe, Windows 11 25H2, probe.toml)
    // `slider.fill_color`: platform-facts.md (§2.9): SliderTrackValueFill = AccentFillColorDefault =
    // SystemAccentColorLight2 (Slider_themeresources.xaml:24, Common_themeresources_any.xaml:125 at
    // microsoft-ui-xaml 8463f45), UISettings AccentLight2 #4cc2ff for the accent above (OS probe,
    // Windows 11 25H2, probe.toml)
    // `spinner.fill_color`: platform-facts.md (§2.23): ProgressRingForegroundThemeBrush =
    // AccentFillColorDefault, UISettings AccentLight2 #4cc2ff for the accent above (OS probe,
    // Windows 11 25H2, probe.toml)
    // `switch.checked_background`: platform-facts.md (§2.21): ToggleSwitchFillOn =
    // AccentFillColorDefault = SystemAccentColorLight2 (ToggleSwitch_themeresources.xaml:23,
    // Common_themeresources_any.xaml:125 at microsoft-ui-xaml 8463f45), UISettings AccentLight2
    // #4cc2ff for the accent above (OS probe, Windows 11 25H2, probe.toml)
    // `toolbar.button_checked_background`: platform-facts.md (§2.13):
    // AppBarToggleButtonBackgroundChecked = AccentFillColorDefault = SystemAccentColorLight2,
    // #4cc2ff for the accent above (AppBarToggleButton_themeresources.xaml:9)
    // `input.focus_border_color`: TextControlBorderBrushFocused =
    // TextControlElevationBorderFocusedBrush, a 2px bottom line in SystemAccentColorLight2 over
    // ControlStrokeColorDefault (TextBox_themeresources.xaml:29, :57-66 at microsoft-ui-xaml
    // 8463f45), UISettings AccentLight2 for the accent above (OS probe, Windows 11 25H2)
    // `link.active_text_color`: windows.md U5
    accent_fill: srgb8(0x4cc2_ffff),
    // `slider.disabled_fill_color`: SliderTrackValueFillDisabled = AccentFillColorDisabled
    // #28FFFFFF (Slider_themeresources.xaml:27; Common_themeresources_any.xaml:38 at
    // microsoft-ui-xaml 8463f45)
    // `switch.disabled_checked_background`: ToggleSwitchFillOnDisabled = AccentFillColorDisabled
    // #28FFFFFF (ToggleSwitch_themeresources.xaml:26; Common_themeresources_any.xaml:38 at
    // microsoft-ui-xaml 8463f45)
    // a disabled checked or mixed box's fill and a disabled checked radio's circle, fill and
    // stroke: CheckBoxCheckBackgroundFillCheckedDisabled, …FillIndeterminateDisabled,
    // RadioButtonOuterEllipseCheckedFillDisabled, …CheckedStrokeDisabled =
    // AccentFillColorDisabledBrush (CheckBox_themeresources.xaml:60, :64;
    // RadioButton_themeresources.xaml:33, :29 at microsoft-ui-xaml 8463f45)
    accent_fill_disabled: srgb8(0xffff_ff28),
    // `defaults.selection_text_color`: selection_background ← accent_color: platform-facts.md
    // (§2.1.3), a text box's TextControlSelectionHighlightColor =
    // AccentFillColorSelectedTextBackground = SystemAccentColor no source ❓: platform-facts.md's
    // COLOR_HIGHLIGHTTEXT was read in light mode only (OS probe); WinUI states no selected-text
    // foreground; the light value stays
    selection_foreground: srgb8(0xffff_ffff),
    // `defaults.focus_ring_color`: platform-facts.md (§2.1.5): SystemControlFocusVisualPrimaryBrush
    // = FocusStrokeColorOuter #FFFFFF
    focus_ring: srgb8(0xffff_ffff),
    // platform-facts.md (§2.1.5): focus_ring_color: the 1px inner ring FocusStrokeColorInner
    // #B3000000
    focus_ring_inner: srgb8(0x0000_00b3),
    // `defaults.link_color`: platform-facts.md: HyperlinkForeground = SystemAccentColorLight3,
    // UISettings AccentLight3 for the accent above (OS probe, Windows 11 25H2)
    link: srgb8(0x99eb_ffff),
    // `link.hover_text_color`: Interactive state colors (platform-facts.md section 2.28 Windows)
    // HyperlinkForegroundPointerOver = SystemAccentColorLight3, HyperlinkForegroundPressed =
    // SystemAccentColorLight2 (Hyperlink_themeresources.xaml:6-7,
    // Common_themeresources_any.xaml:94-95 at microsoft-ui-xaml 8463f45), UISettings AccentLight3 /
    // AccentLight2 (OS probe, Windows 11 25H2)
    link_hover: srgb8(0x99eb_ffff),
    // `link.disabled_text_color`: HyperlinkButtonForegroundDisabled = AccentTextFillColorDisabled
    // #5DFFFFFF (HyperlinkButton_themeresources.xaml:8)
    link_disabled: srgb8(0xffff_ff5d),
    // `defaults.shadow_color`: the menu's layer, as the light variant: black at 27 %, #00000045
    shadow: srgb8(0x0000_0045),
    // `defaults.danger_color`: SystemFillColorCritical #FF99A4 (Common_themeresources_any.xaml:168,
    // :78 at microsoft-ui-xaml 2.5.1)
    error: srgb8(0xff99_a4ff),
    // `defaults.warning_color`: SystemFillColorCaution #FCE100 (Common_themeresources_any.xaml:167,
    // :77 at microsoft-ui-xaml 2.5.1)
    warning: srgb8(0xfce1_00ff),
    // `defaults.success_color`: SystemFillColorSuccess #6CCB5F (Common_themeresources_any.xaml:166,
    // :76 at microsoft-ui-xaml 2.5.1)
    success: srgb8(0x6ccb_5fff),
    // `defaults.info_color`: platform-facts.md: SystemFillColorAttention = SystemAccentColorLight2,
    // UISettings AccentLight2 for the accent above (OS probe, Windows 11 25H2)
    info: srgb8(0x4cc2_ffff),
    // `defaults.danger_text_color`: platform-facts.md (§2.1.4): InfoBar *SeverityIconForeground =
    // TextFillColorInverse #E4000000
    // `defaults.warning_text_color`, `defaults.success_text_color`, `defaults.info_text_color`:
    // InfoBar{Warning,Success,Informational}SeverityIconForeground = TextFillColorInverseBrush
    // (InfoBar_themeresources.xaml:14-16, :33-35), TextFillColorInverse #E4000000
    // (Common_themeresources_any.xaml:92, :9 at microsoft-ui-xaml 2.5.1)
    status_foreground: srgb8(0x0000_00e4),
    // `button.background_color`: platform-facts.md (§2.3): ButtonBackground =
    // ControlFillColorDefault #0FFFFFFF
    // `combo_box.background_color`: platform-facts.md (§2.24): ComboBoxBackground =
    // ControlFillColorDefault #0FFFFFFF
    // `input.background_color`: platform-facts.md (§2.4): TextControlBackground =
    // ControlFillColorDefault #0FFFFFFF
    // `segmented_control.active_background`: platform-facts.md (§2.25): the selected item,
    // ControlFillColorDefault lettered TextFillColorPrimary #0FFFFFFF and #FFFFFF
    // (SegmentedItem.xaml:13-14, :36-37; Common_themeresources_any.xaml:15, :5); its accent pill
    // has no field
    control_fill: srgb8(0xffff_ff0f),
    // `button.hover_background`: Interactive state colors (platform-facts.md section 2.3 Windows)
    // platform-facts.md (§2.3): ButtonBackgroundPointerOver = ControlFillColorSecondary #15FFFFFF
    // replaces the rest fill, the brush as it is drawn (windows.md E4)
    // `combo_box.hover_background`: ComboBoxBackgroundPointerOver = ControlFillColorSecondary
    // #15FFFFFF (ComboBox_themeresources.xaml:33; Common_themeresources_any.xaml:16 at
    // microsoft-ui-xaml 8463f45) replaces the rest fill
    // a hovered text field: TextControlBackgroundPointerOver, the same brush (windows.md E4)
    control_fill_hover: srgb8(0xffff_ff15),
    // `button.active_background`: platform-facts.md (§2.3): ButtonBackgroundPressed =
    // ControlFillColorTertiary #08FFFFFF, the brush as it is drawn (windows.md E4);
    // ComboBoxBackgroundPressed the same one
    control_fill_pressed: srgb8(0xffff_ff08),
    // `button.disabled_background`, `combo_box.disabled_background`, `input.disabled_background`:
    // ButtonBackgroundDisabled, ComboBoxBackgroundDisabled and TextControlBackgroundDisabled =
    // ControlFillColorDisabled #0BFFFFFF (windows.md D5, D6)
    control_fill_disabled: srgb8(0xffff_ff0b),
    // `checkbox.unchecked_background`: platform-facts.md (§2.5):
    // CheckBoxCheckBackgroundFillUnchecked = ControlAltFillColorSecondary #19000000
    // `switch.unchecked_background`: platform-facts.md (§2.21): ToggleSwitchFillOff =
    // ControlAltFillColorSecondary #19000000, inside ToggleSwitchStrokeOff
    // (unchecked_track_border_color)
    // `segmented_control.background_color`: platform-facts.md (§2.25): the Windows Community Toolkit
    // Segmented's group, ControlAltFillColorSecondary #19000000 (Segmented.xaml:12-13 at
    // v8.2.251219; Common_themeresources_any.xaml:30 at microsoft-ui-xaml 8463f45)
    control_alt_fill: srgb8(0x0000_0019),
    // `segmented_control.border.color`: platform-facts.md (§2.25): ControlStrokeColorDefault
    // (#12FFFFFF, Segmented.xaml:14-15; Common_themeresources_any.xaml:39); its width and radius,
    // 1 and 4, are the defaults' (platform-facts.md)
    control_stroke: srgb8(0xffff_ff12),
    // the push button's, the combo box's and the text field's outline at rest, hovered and
    // disabled: ButtonBorderBrush, …PointerOver, ComboBoxBorderBrush, …PointerOver =
    // ControlElevationBorderBrush and TextControlBorderBrush, …PointerOver =
    // TextControlElevationBorderBrush, gradients whose three sides are ControlStrokeColorDefault
    // #12FFFFFF (the fourth, ControlStrokeColorSecondary or the text field's
    // ControlStrongStrokeColorDefault, `elevation_edge` and `text_elevation_edge`); disabled,
    // ButtonBorderBrushDisabled, ComboBoxBorderBrushDisabled, TextControlBorderBrushDisabled =
    // ControlStrokeColorDefaultBrush, flat (Button_themeresources.xaml:38-39, :41,
    // ComboBox_themeresources.xaml:54-55, :57, TextBox_themeresources.xaml:27-28, :30,
    // Common_themeresources_any.xaml:186-191, :39 at microsoft-ui-xaml 8463f45; platform-facts.md
    // (§2.4); `docs/todo_v0.7.1_model-completeness-spike-w-coverage.md` on `v0.8.0-rc1`, appendix;
    // `docs/facts/windows/roles.toml` there, row W3-15); not CardStrokeColorDefault #19000000, the
    // default border, which 0.7.2's `button.border.color` took
    elevation_stroke: srgb8(0xffff_ff12),
    // `button.body`, `combo_box.field` the outline's edge: windows.md D50:
    // ControlElevationBorderBrush's edge, ControlStrokeColorSecondary #18FFFFFF, the stop at 0.33
    // of its 0 to 3 px extent, on the top: the dark brush has no RelativeTransform, it is not
    // flipped (Common_themeresources_any.xaml:186-191, :40 at microsoft-ui-xaml 8463f45;
    // `docs/facts/windows/roles.toml` on `v0.8.0-rc1`, row W3-15)
    elevation_edge: srgb8(0xffff_ff18),
    elevation_edge_side: ElevationEdge::Top,
    // TextControlElevationBorderBrush's edge, ControlStrongStrokeColorDefault #8BFFFFFF, the stop
    // at 0.5 of its 0 to 2 px extent, on the bottom: the brush is flipped (ScaleTransform
    // ScaleY="-1" CenterY="0.5") (TextBox_themeresources.xaml:48-56;
    // Common_themeresources_any.xaml:48 at microsoft-ui-xaml 8463f45; platform-facts.md (§2.4))
    text_elevation_edge: srgb8(0xffff_ff8b),
    // `button.body`, `toolbar.button` stroke, the primary one's and a checked one's, at rest and
    // hovered: windows.md D50; windows-rows.md W-25: AccentButtonBorderBrush, …PointerOver,
    // ToggleButtonBorderBrushChecked, …CheckedPointerOver, AppBarToggleButtonBorderBrushChecked,
    // …CheckedPointerOver = AccentControlElevationBorderBrush, a gradient whose three sides are
    // ControlStrokeColorOnAccentDefault #14FFFFFF (the fourth, `on_accent_edge`)
    // (Button_themeresources.xaml:13-14, ToggleButton_themeresources.xaml:35-36,
    // AppBarToggleButton_themeresources.xaml:30-31; Common_themeresources_any.xaml:198-206, :41 at
    // microsoft-ui-xaml 8463f45; `docs/facts/windows/button.toml` and `roles.toml` on
    // `v0.8.0-rc1`, rows W1-020, W1-022, W1-100, W3-15)
    on_accent_stroke: srgb8(0xffff_ff14),
    // `button.body`, `toolbar.button` the accent outline's edge: windows.md D50:
    // AccentControlElevationBorderBrush's edge, ControlStrokeColorOnAccentSecondary #23000000, the
    // stop at 0.33 of its 0 to 3 px extent, on the bottom: the brush is flipped (ScaleTransform
    // ScaleY="-1" CenterY="0.5") (Common_themeresources_any.xaml:198-206, :199-201, :42 at
    // microsoft-ui-xaml 8463f45; `docs/facts/windows/roles.toml` on `v0.8.0-rc1`, row W3-15)
    on_accent_edge: srgb8(0x0000_0023),
    // `checkbox.unchecked_border_color`: platform-facts.md (§2.5):
    // CheckBoxCheckBackgroundStrokeUnchecked = ControlStrongStrokeColorDefault #8BFFFFFF
    // `progress_bar.track_color`: platform-facts.md (§2.10): ProgressBarBackground =
    // ControlStrongStrokeColorDefault #8BFFFFFF
    // `switch.unchecked_track_border_color`: platform-facts.md (§2.21): ToggleSwitchStrokeOff =
    // ControlStrongStrokeColorDefault #8BFFFFFF (ToggleSwitch_themeresources.xaml:19;
    // Common_themeresources_any.xaml:48), the off track's OuterBorder stroke; its hover and pressed
    // strokes are the same (platform-facts.md)
    strong_stroke: srgb8(0xffff_ff8b),
    // `switch.disabled_unchecked_track_border_color`: platform-facts.md (§2.21):
    // ToggleSwitchStrokeOffDisabled = ControlStrongStrokeColorDisabled #28FFFFFF
    // (ToggleSwitch_themeresources.xaml:22; Common_themeresources_any.xaml:49)
    // a disabled checked or mixed box's stroke: CheckBoxCheckBackgroundStrokeCheckedDisabled,
    // …StrokeIndeterminateDisabled = ControlStrongStrokeColorDisabledBrush
    // (CheckBox_themeresources.xaml:48, :52, set at :465, :578 at microsoft-ui-xaml 8463f45)
    strong_stroke_disabled: srgb8(0xffff_ff28),
    // `slider.track_color`: platform-facts.md (§2.9): SliderTrackFill =
    // ControlStrongFillColorDefault #8BFFFFFF; the outer thumb, SliderOuterThumbBackground =
    // ControlSolidFillColorDefault #454545
    strong_fill: srgb8(0xffff_ff8b),
    // `slider.disabled_track_color`: SliderTrackFillDisabled = ControlStrongFillColorDisabled
    // #3FFFFFFF (Slider_themeresources.xaml:23; Common_themeresources_any.xaml:23 at
    // microsoft-ui-xaml 8463f45)
    strong_fill_disabled: srgb8(0xffff_ff3f),
    // `list.hover_background`: Interactive state colors (platform-facts.md section 2.15 Windows)
    // platform-facts.md (§2.15): ListViewItemBackgroundPointerOver = SubtleFillColorSecondary
    // #0FFFFFFF
    // `list.selection_background`: platform-facts.md (§2.15): ListViewItemBackgroundSelected =
    // SubtleFillColorSecondary #0FFFFFFF; ListViewItemForegroundSelected = TextFillColorPrimary
    // #FFFFFF
    // `menu.hover_background`: Interactive state colors (platform-facts.md section 2.6 Windows)
    // platform-facts.md (§2.6): MenuFlyoutItemBackgroundPointerOver = SubtleFillColorSecondary
    // #0FFFFFFF
    // `sidebar.hover_background`: Interactive state colors (platform-facts.md section 2.12 Windows)
    // platform-facts.md (§2.12): NavigationViewItemBackgroundPointerOver = SubtleFillColorSecondary
    // #0FFFFFFF
    // `sidebar.selection_background`: platform-facts.md (§2.12): NavigationViewItemBackgroundSelected
    // = SubtleFillColorSecondary #0FFFFFFF; NavigationViewItemForegroundSelected =
    // TextFillColorPrimary #FFFFFF
    // `segmented_control.hover_background`: platform-facts.md (§2.25): SubtleFillColorSecondary laid
    // over the group's fill, the item's rest fill being transparent: a layer, as the list's and the
    // sidebar's hovers (#0FFFFFFF, SegmentedItem.xaml:11-12; Common_themeresources_any.xaml:26)
    // `toolbar.button_hover_background`: platform-facts.md (§2.13): AppBarButtonBackgroundPointerOver
    // = SubtleFillColorSecondary (AppBarButton_themeresources.xaml:6 at microsoft-ui-xaml 8463f45)
    subtle_fill: srgb8(0xffff_ff0f),
    // `toolbar.button_active_background`: platform-facts.md (§2.13): AppBarButtonBackgroundPressed
    // = SubtleFillColorTertiary (AppBarButton_themeresources.xaml:7)
    subtle_fill_pressed: srgb8(0xffff_ff0a),
    // a pressed unchecked check box's fill, CheckBoxCheckBackgroundFillUncheckedPressed
    // (CheckBox_themeresources.xaml:55), and a pressed off switch's track, ToggleSwitchFillOffPressed
    // (ToggleSwitch_themeresources.xaml:17): ControlAltFillColorQuarternary #12FFFFFF
    // (Common_themeresources_any.xaml:32 at microsoft-ui-xaml 8463f45)
    // a pressed splitter: the same brush (windows.md D23)
    alt_fill_quarternary: srgb8(0xffff_ff12),
    // `switch.disabled_unchecked_background`: ToggleSwitchFillOffDisabled =
    // ControlAltFillColorDisabled #00FFFFFF (ToggleSwitch_themeresources.xaml:18;
    // Common_themeresources_any.xaml:33)
    // `checkbox.disabled_background`: a disabled empty check box's and radio button's fill, the
    // same brush (windows.md D7, E31)
    alt_fill_disabled: srgb8(0xffff_ff00),
    // `checkbox.checkmark`, `toolbar.button_label` CHECKED and PRESSED: windows-rows.md W-7, W-25:
    // CheckBoxCheckGlyphForegroundCheckedPressed = TextOnAccentFillColorSecondary #80000000
    // (CheckBox_themeresources.xaml:71; Common_themeresources_any.xaml:13)
    accent_text_secondary: srgb8(0x0000_0080),
    // a disabled checked or mixed box's mark, CheckBoxCheckGlyphForegroundCheckedDisabled and
    // …IndeterminateDisabled = TextOnAccentFillColorDisabledBrush (CheckBox_themeresources.xaml:72,
    // :76, set at :471, :587 at microsoft-ui-xaml 8463f45): TextOnAccentFillColorDisabled
    // #87FFFFFF (Common_themeresources_any.xaml:14)
    // a disabled on switch's thumb (windows.md E2) and a disabled primary button's label (X11)
    accent_text_disabled: srgb8(0xffff_ff87),
    // a pressed tab's and a pressed breadcrumb item's label: TabViewItemHeaderForegroundPressed,
    // BreadcrumbBarPressedForegroundBrush = TextFillColorTertiary #87FFFFFF (windows.md W-3, W-21)
    text_tertiary: srgb8(0xffff_ff87),
    // ComboBoxDropDownGlyphForegroundFocusedPressed: SystemControlHighlightAltBaseMediumHighBrush =
    // SystemBaseMediumHighColor #CCFFFFFF (windows.md E137)
    arrow_focused_pressed: srgb8(0xffff_ffcc),
    // `input.helper_text`, `text_area.helper_text`: SystemControlDescriptionTextForegroundBrush =
    // SystemBaseMediumColor #99FFFFFF (windows.md E136)
    description_text: srgb8(0xffff_ff99),
    // `list.disabled_text_color`: a disabled item fades to ListViewItemDisabledThemeOpacity 0.3,
    // its text #FFFFFF with it: 255 × 0.3 = 76.5 (windows.md D8, D9)
    list_disabled_text: srgb8(0xffff_ff4d),
    // `tab.tab` PRESSED: windows-rows.md W-13; windows.md E140:
    // TabViewItemHeaderBackgroundPressed = LayerOnMicaBaseAltFillColorDefault #733A3A3A
    // (TabView_themeresources.xaml:88; TabView.xaml:327; Common_themeresources_any.xaml:64)
    tab_pressed: srgb8(0x3a3a_3a73),
    // `checkbox.hover_background`: CheckBoxCheckBackgroundFillUncheckedPointerOver =
    // ControlAltFillColorTertiaryBrush (CheckBox_themeresources.xaml:54), and the radio button's
    // RadioButtonOuterEllipseFillPointerOver the same brush (RadioButton_themeresources.xaml:23):
    // ControlAltFillColorTertiary #0BFFFFFF (Common_themeresources_any.xaml:117, :31 at
    // microsoft-ui-xaml 8463f45), the whole hovered fill in place of the rest one (spec §6, step 2)
    // `switch.hover_unchecked_background`: ToggleSwitchFillOffPointerOver, the same brush
    // (ToggleSwitch_themeresources.xaml:16), as it is drawn (windows.md E4)
    // a hovered splitter: the same brush (windows.md D23)
    alt_fill_tertiary: srgb8(0xffff_ff0b),
    // `tab.hover_background`: soft_option: TabViewItemHeaderBackgroundPointerOver =
    // LayerOnMicaBaseAltFillColorSecondary #0FFFFFFF (TabView_themeresources.xaml:87;
    // Common_themeresources_any.xaml:65), over a transparent rest fill
    tab_hover: srgb8(0xffff_ff0f),
    // `tab.active_background`: Interactive state colors (platform-facts.md section 2.11 Windows)
    // platform-facts.md (§2.11): TabViewItemHeaderBackgroundSelected =
    // SolidBackgroundFillColorTertiary #282828 (TabView_themeresources.xaml:85;
    // Common_themeresources_any.xaml:70 at microsoft-ui-xaml 8463f45)
    tab_selected: srgb8(0x2828_28ff),
    // `input.disabled_text_color`: Interactive state colors (platform-facts.md section 2.4 Windows)
    // TextControlForegroundDisabled = TemporaryTextFillColorDisabled #5DFEFEFE
    // (TextBox_themeresources.xaml:34, :22 at microsoft-ui-xaml 8463f45)
    input_disabled_text: srgb8(0xfefe_fe5d),
    // a focused text field, TextControlBackgroundFocused (windows.md D22), and the calendar's
    // panel, CalendarViewBackground (W-27): ControlFillColorInputActive #B31E1E1E
    input_active_fill: srgb8(0x1e1e_1eb3),
    // `tooltip.background_color`: platform-facts.md (§2.7): ToolTipBackgroundBrush =
    // AcrylicInAppFillColorDefault, its FallbackColor #2C2C2C
    // `popover.background_color`: platform-facts.md (§2.16): AcrylicInAppFillColorDefault's
    // FallbackColor #2C2C2C
    // the scroll bar's track under the pointer, ScrollBarTrackFillPointerOver (windows.md E3,
    // measured/windows.md R8), and the open list of a combo box, ComboBoxDropDownBackground (W-58):
    // the same brush
    acrylic_fill: srgb8(0x2c2c_2cff),
    // `menu.background_color`: platform-facts.md (§2.6): MenuFlyoutPresenterBackground is
    // transparent over the presenter's DesktopAcrylicBackdrop,
    // AcrylicBackgroundFillColorDefaultBackdrop; the brush of that name falls back to #2C2C2C
    // (windows.md D21; measured/windows.md A32)
    menu_background: srgb8(0x2c2c_2cff),
    // `dialog.background_color`: the title and content area, LayerFillColorAlt #0DFFFFFF over the
    // panel's #202020: 255 × 13/255 + 32 × 242/255 = 43.4 → #2b2b2b (windows.md X2)
    dialog_fill: srgb8(0x2b2b_2bff),
    // `popover.border.color`: platform-facts.md (§2.16): FlyoutBorderThemeBrush =
    // SurfaceStrokeColorFlyout #33000000 (FlyoutPresenter_themeresources.xaml:16, :6, :27;
    // Common_themeresources_any.xaml:51)
    // the tooltip's, the menu's and the open combo box's outline: the same brush (windows.md X3,
    // W-45, W-58)
    flyout_stroke: srgb8(0x0000_0033),
    // `dialog.border.color`: ContentDialogBorderBrush = SurfaceStrokeColorDefault #66757575
    // (windows.md X1)
    surface_stroke: srgb8(0x7575_7566),
    // `separator.line_color`, `menu.separator_color`: DividerStrokeColorDefault #15FFFFFF
    // (windows.md X4)
    divider_stroke: srgb8(0xffff_ff15),
    // `slider.thumb_color`: windows.md U6
    slider_thumb: srgb8(0x4545_45ff),
    // `sidebar.background_color`: platform-facts.md (§2.12): the docked pane,
    // NavigationViewExpandedPaneBackground = SolidBackgroundFillColorTransparent #00202020, so the
    // window shows through
    sidebar_background: srgb8(0x2020_2000),
    // `window.title_bar_font.color`, `window.inactive_title_bar_text_color`: the system's own title
    // bar, as it is drawn (windows.md E8)
    title: srgb8(0xffff_ffff),
    inactive_title: srgb8(0x7979_79ff),
    // the message's fills: SystemFillColorCriticalBackground, …CautionBackground,
    // …SuccessBackground and …AttentionBackground (windows.md W-19, W-64)
    error_background: srgb8(0x4427_26ff),
    warning_background: srgb8(0x4335_19ff),
    success_background: srgb8(0x393d_1bff),
    info_background: srgb8(0xffff_ff08),
    // as the light variant (fits.md S5, S6, S7, S8)
    tooltip_shadow: [shadow(3.8, 6.0, -0.6, srgb8(0x0000_003d))],
    menu_shadow: [shadow(8.7, 12.0, -1.8, srgb8(0x0000_0045))],
    flyout_shadow: [shadow(7.8, 11.4, -1.1, srgb8(0x0000_0042))],
    dialog_shadow: [
        shadow(2.3, 12.0, 2.0, srgb8(0x0000_0038)),
        shadow(36.0, 38.0, -1.4, srgb8(0x0000_0045)),
    ],
};

// SubtleFillColorTransparent, #00FFFFFF (Common_themeresources_any.xaml:229, :25 at
// microsoft-ui-xaml 8463f45): `scrollbar.track_color`, platform-facts.md (§2.8):
// ScrollBarBackground = SubtleFillColorTransparent #00FFFFFF; the subtle (flat) button's fill at
// rest and disabled, SubtleButtonBackground and SubtleButtonBackgroundDisabled =
// SubtleFillColorTransparentBrush (Button_themeresources.xaml:17, :20 at microsoft-ui-xaml
// 8463f45; `docs/facts/windows/button.toml` on `v0.8.0-rc1` at `78ee0efd`, row W1-021)
const SUBTLE_FILL_TRANSPARENT: Color = srgb8(0xffff_ff00);
// `link.background_color`: windows.md U8
// `link.hover_background`: platform-facts.md (§2.28): an inline Hyperlink has no background and
// changes only its foreground
const LINK_BACKGROUND: Color = srgb8(0x0000_0000);

// `defaults.font.family`: WinUI's own where "Segoe UI Variable" is not its family (windows.md V1);
// the reader states the family WinUI takes (windows.md D1)
const FONT_FAMILY: &str = "Segoe UI";
// `defaults.font.size`, `defaults.font.defined_size`: platform-facts.md (§2.1.1): WinUI3
// ControlContentThemeFontSize 14px
const FONT_SIZE_PT: f32 = 10.5;
// `defaults.font.weight`: BodyTextBlockStyle's FontWeight Normal (TextBlock_themeresources.xaml:24
// at microsoft-ui-xaml 2.5.1), 400 (microsoft.ui.text/fontweights_normal.md:14 at
// winapps-winrt-api 554b7e3a)
const FONT_WEIGHT: u16 = 400;
// `defaults.mono_font.family`: windows.md U9: Windows has no monospace setting; a family of its
// Windows 11 font list, Windows Terminal's default
const MONO_FAMILY: &str = "Cascadia Mono";
// `defaults.mono_font.size`, `defaults.mono_font.defined_size`: the body's size, no monospace size
// of Windows' own existing (windows.md U9)
const MONO_SIZE_PT: f32 = FONT_SIZE_PT;
// `defaults.mono_font.weight`: windows.md U9: no weight of Windows' own, so the body's, 400
const MONO_WEIGHT: u16 = 400;
// the monospace line over the size (windows.md W-61)
const MONO_LINE_HEIGHT: f32 = 1.162;
// `defaults.line_height`: the line WinUI draws, the font's own: 18.6211 px at 14 px, the same factor
// at 12, 14, 20, 28 and 68 px (windows.md D2, W-41); so `text_scale.caption.line_height` and the
// other entries' too (measured/windows.md R12), at a text scale of 150 % as well (W-43)
const LINE_HEIGHT: f32 = 1.3301;
// how far below its line's middle the baseline of the Segoe UI faces stands, over the size: an
// ascent of 2210 and a descent of 514 in 2048 units, so (2210 - 514) / 2 / 2048 (windows-rows.md
// W-122)
const SEGOE_CENTRE_BASELINE: f32 = 0.414_062_5;
// the same of Cascadia Mono's: an ascent of 1900 and a descent of 480 in 2048 units
// (windows-rows.md W-122)
const MONO_CENTRE_BASELINE: f32 = 0.346_679_7;
// the families of Segoe UI whose faces all have that ascent and descent (windows-rows.md W-94)
const SEGOE_FAMILIES: [&str; 5] = [
    "Segoe UI",
    "Segoe UI Variable",
    "Segoe UI Variable Text",
    "Segoe UI Variable Display",
    "Segoe UI Variable Small",
];
// two lines are twice one: nothing between them (windows-rows.md W-61, W-122)
const LINE_GAP: f32 = 0.0;
// `text_scale.caption.size`: CaptionTextBlockFontSize 12px, 9pt at 96 DPI
// (TextBlock_themeresources.xaml:3, :20 at microsoft-ui-xaml 2.5.1)
const CAPTION_SIZE_PT: f32 = 9.0;
// `text_scale.section_heading.size`: SubtitleTextBlockFontSize 20px, 15pt at 96 DPI
// (TextBlock_themeresources.xaml:6, :37 at microsoft-ui-xaml 2.5.1)
const HEADLINE_SIZE_PT: f32 = 15.0;
// `text_scale.section_heading.weight`: SubtitleTextBlockStyle's FontWeight SemiBold, from
// BaseTextBlockStyle (TextBlock_themeresources.xaml:36, :13 at microsoft-ui-xaml 2.5.1), 600
// (microsoft.ui.text/fontweights_semibold.md:14 at winapps-winrt-api 554b7e3a)
const HEADLINE_WEIGHT: u16 = 600;
// `text_scale.dialog_title.size`: TitleTextBlockFontSize 28px, 21pt at 96 DPI
// (TextBlock_themeresources.xaml:7, :41 at microsoft-ui-xaml 2.5.1)
const TITLE1_SIZE_PT: f32 = 21.0;
// `text_scale.dialog_title.weight`: TitleTextBlockStyle's FontWeight SemiBold, from
// BaseTextBlockStyle (TextBlock_themeresources.xaml:40, :13 at microsoft-ui-xaml 2.5.1), 600
// (microsoft.ui.text/fontweights_semibold.md:14 at winapps-winrt-api 554b7e3a)
const TITLE1_WEIGHT: u16 = 600;
// `text_scale.display.size`: DisplayTextBlockFontSize 68px, 51pt at 96 DPI
// (TextBlock_themeresources.xaml:9, :49 at microsoft-ui-xaml 2.5.1)
const DISPLAY_SIZE_PT: f32 = 51.0;
// `text_scale.display.weight`: DisplayTextBlockStyle's FontWeight SemiBold, from
// BaseTextBlockStyle (TextBlock_themeresources.xaml:48, :13 at microsoft-ui-xaml 2.5.1), 600
// (microsoft.ui.text/fontweights_semibold.md:14 at winapps-winrt-api 554b7e3a)
const DISPLAY_WEIGHT: u16 = 600;

// `defaults.border.corner_radius`: ControlCornerRadius 4,4,4,4 (CornerRadius_themeresources.xaml:5,
// :9, :13 at microsoft-ui-xaml 2.5.1)
const CORNER_RADIUS: f32 = 4.0;
// `defaults.border.corner_radius_lg`: OverlayCornerRadius 8,8,8,8
// (CornerRadius_themeresources.xaml:6, :10, :14 at microsoft-ui-xaml 2.5.1)
const CORNER_RADIUS_LG: f32 = 8.0;
// `defaults.border.line_width`: windows.md U10
const BORDER_WIDTH: f32 = 1.0;
// `defaults.border.opacity`: CardStrokeColorDefault #0F000000's alpha, 15/255, 0.059 to three
// places (Common_themeresources_any.xaml:250, :340 at microsoft-ui-xaml 2.5.1)
const BORDER_OPACITY_LIGHT: f32 = 0.059;
// `defaults.border.opacity`: CardStrokeColorDefault #19000000's alpha, 25/255, 0.098 to three
// places (Common_themeresources_any.xaml:46, :136 at microsoft-ui-xaml 2.5.1)
const BORDER_OPACITY_DARK: f32 = 0.098;
// `defaults.border.shadow_enabled`: windows.md U11
const SHADOW_ENABLED: bool = true;
// `defaults.disabled_opacity`: platform-facts.md (§2.1.6): 1.0, WinUI 3 dims a disabled control by
// its *Disabled brushes alone
const DISABLED_OPACITY: f32 = 1.0;
// `button.body` `variant=Primary` HOVER: windows.md X11: the accent fill at 0.9,
// AccentFillColorSecondaryBrush's opacity over AccentFillColorDefault's colour,
// SystemAccentColorDark1 in light and SystemAccentColorLight2 in dark
// (Common_themeresources_any.xaml:330, :329 and :126, :125 at microsoft-ui-xaml 8463f45)
const ACCENT_FILL_SECONDARY_OPACITY: f32 = 0.9;
// `button.body` `variant=Primary` PRESSED: windows.md X11: at 0.8, AccentFillColorTertiaryBrush's
// opacity over the same colour (Common_themeresources_any.xaml:331, :127 at microsoft-ui-xaml
// 8463f45)
const ACCENT_FILL_TERTIARY_OPACITY: f32 = 0.8;
// `defaults.focus_ring_width`: platform-facts.md (§2.1.5): focus_ring_width: the Fluent focus
// visual's 2px outer (primary) ring
const FOCUS_RING_WIDTH: f32 = 2.0;
// platform-facts.md (§2.1.5): focus_ring_offset: the 1px inner (secondary) ring inside the outer
// one; ListViewItem's FocusVisualSecondaryThickness 1 (ListViewItem_themeresources.xaml:252 at
// microsoft-ui-xaml 8463f45)
const FOCUS_RING_INNER_WIDTH: f32 = 1.0;
// The list row's ring: ListViewItem's FocusVisualMargin 1 (platform-facts.md (§2.1.5):
// focus_ring_offset; ListViewItem_themeresources.xaml:248 at microsoft-ui-xaml 8463f45) puts the
// outer ring's outer edge 1 px inside the row, and its FocusVisualPrimaryThickness 2 (:250) its
// inner edge 3 px inside
const LIST_ROW_FOCUS_RING_OFFSET: f32 = -3.0;
// `defaults.focus_ring_offset`: platform-facts.md (§2.1.5): Button FocusVisualMargin -3 around a
// 2px outer and a 1px inner ring
const FOCUS_RING_OFFSET: f32 = 1.0;
// the ring round a whole check box or radio button, FocusVisualMargin -7,-3,-7,-3, and round a
// slider, -7,0,-7,0: its outer edge 7 px out at the sides (windows.md E6, W-8)
const CONTROL_FOCUS_RING_OFFSET_SIDES: f32 = 5.0;
const SLIDER_FOCUS_RING_OFFSET: f32 = -2.0;
// its corners where its two lines meet, round the check box and the radio button and round the
// slider (windows-rows.md W-119)
const CHECK_FOCUS_RING_CORNER_RADIUS: f32 = 8.0;
const SLIDER_FOCUS_RING_CORNER_RADIUS: f32 = 6.5;
// the switch's ring, FocusVisualMargin -7,-3,-7,-3 round SwitchAreaGrid, which reaches 5 above and
// below the track: 8 out there at its outer edge; the corners as the check box's (windows.md E134)
const SWITCH_FOCUS_RING_OFFSET: f32 = 6.0;
// the ring of a sidebar's item, FocusVisualMargin 0 round the item with its margin of 4,2: its
// outer edge 2 above and below the item's box and 4 at its sides, its corners 4 in the middle of
// the line, 3 at its inner edge (windows.md E139)
const SIDEBAR_ITEM_FOCUS_RING_OFFSET: f32 = 0.0;
const SIDEBAR_ITEM_FOCUS_RING_OFFSET_SIDES: f32 = 2.0;
const SIDEBAR_ITEM_FOCUS_RING_CORNER_RADIUS: f32 = 3.0;
// `defaults.focus_ring_keyboard_only`: platform-facts.md (§2.1.5): focus_ring_keyboard_only: the
// focus visual is drawn only in the Keyboard focus state (focusmgr.cpp:2731-2733,
// microsoft-ui-xaml 2.5.1)
const FOCUS_RING_KEYBOARD_ONLY: bool = true;
// a ring by Tab is there again as its window comes back to the front (windows-rows.md W-147)
const FOCUS_RING_RETURNS: bool = true;
// a press gives the focus as the pointer's, whose ring does not show (windows-rows.md W-167, W-51;
// windows.md E144)
const FOCUS_RING_KEPT_AT_PRESS: bool = false;

// `Resolved.icon_set`: SymbolThemeFontFamily "Segoe Fluent Icons,Segoe MDL2 Assets"
// (dxaml/xcp/dxaml/themes/generic.xaml:20 at microsoft-ui-xaml 2.5.1)
const ICON_SET: IconSet = IconSet::SegoeFluent;
// `Resolved.icon_theme`: windows.md U12: this project's own name for the set
const ICON_THEME: &str = "segoe-fluent";
// `defaults.icon_sizes.toolbar`: platform-facts.md (§2.1.8): AppBarButtonContentHeight = 16
const ICON_TOOLBAR: f32 = 16.0;
// `defaults.icon_sizes.small`: windows.md U13
const ICON_SMALL: f32 = 16.0;
// `defaults.icon_sizes.large`: windows.md U14
const ICON_LARGE: f32 = 32.0;

// `layout.widget_gap`: windows.md D25: 8 epx between controls
const WIDGET_GAP: f32 = 8.0;
// `layout.container_margin`: windows.md D26: 16 epx between a surface's edge and its text
const CONTAINER_MARGIN: f32 = 16.0;
// `layout.window_margin`: windows.md D27: 24, the content margin of a usual window; 12 in one up
// to 640 px wide, which the model does not tell apart
const WINDOW_MARGIN: f32 = 24.0;
// `layout.section_gap`: windows.md D28: 12 epx between content areas
const SECTION_GAP: f32 = 12.0;
// a ScrollViewer at its end keeps the wheel (windows.md W-30)
const SCROLL_CHAINING: bool = false;
// no template fades a scrolled view's edge (windows.md E81)
const SCROLL_EDGE_FADE: bool = false;
// the wheel and the touch pad go no further than the end; by touch the content springs back, which
// the one field cannot tell from them (windows.md E80)
const OVERSCROLL: bool = false;
// `colors.scrim`: SmokeFillColorDefault #4D000000, in both schemes (windows.md E19)
const SCRIM: Color = srgb8(0x0000_004d);
// Alt shows key tips and underlines no letter (windows.md E24, W-62)
const MNEMONIC_UNDERLINE: MnemonicUnderline = MnemonicUnderline::Never;
// `typography.rendering.antialiasing`: WinUI's text has no coloured pixel though ClearType is on
// (measured, windows-rows.md W-42; the setting: W-31), so the reader reads no such setting;
// ClearType switched off is not measured
const TEXT_ANTIALIASING: Antialiasing = Antialiasing::Grayscale;
// `typography.rendering.coverage`: DirectWrite's default gamma 1.8, 1800 in thousandths, and
// greyscale enhanced contrast 1, 100 in hundredths (measured, windows-rows.md W-42)
const TEXT_COVERAGE: TextCoverage = TextCoverage::DirectWrite {
    gamma_level: 1800,
    contrast_level: 100,
};

// `tooltip.show_delay`: platform-facts.md (§2.7): 2 × SPI_GETMOUSEHOVERTIME, 400 on the OS probe's
// Windows images (ToolTipService_Partial.cpp:1731-1783)
const TOOLTIP_SHOW_MS: u32 = 800;
// the time after a tooltip within which the next one counts as a reshow: BETWEEN_SHOW_DELAY_MS 200
// (windows.md W-17)
const TOOLTIP_RESHOW_MS: u32 = 200;
// a reshow's delay: 1 × SPI_GETMOUSEHOVERTIME, the cast of 1.5 to an integer (windows.md W-17)
const TOOLTIP_RESHOW_DELAY_MS: u32 = 400;
// how long a tooltip stays once the pointer left: its fade is seen to begin 98 to 114 ms after, about
// 105 (windows-rows.md W-139); the control's state says closed later, 201 to 225 ms after (W-60)
const TOOLTIP_LINGER_MS: u32 = 105;
// GetDoubleClickTime, its default (windows.md W-70)
const DOUBLE_CLICK_MS: u32 = 500;
// half of SM_CXDOUBLECLK 4, the width of the rectangle round the first press (windows.md E131)
const DOUBLE_CLICK_DISTANCE: f32 = 2.0;
// SM_CXDRAG 4 (windows.md W-31)
const DRAG_THRESHOLD: f32 = 4.0;
// SM_CXDRAG and SM_CYDRAG each alone (windows.md E87)
const DRAG_RULE: DragRule = DragRule::PerAxis;
// a scroll bar leaves 2 s, 2000 ms, after the pointer (windows.md E20; windows-rows.md W-99)
const SCROLLBAR_AUTO_HIDE_MS: u32 = 2000;
// a submenu's wait: MenuShowDelay 400 (windows.md W-31, W-85)
const MENU_HOVER_MS: u32 = 400;
// the number field's RepeatButton: Delay 500, Interval 33 (windows.md E21, W-35)
const SPIN_REPEAT_DELAY_MS: u32 = 500;
const SPIN_REPEAT_INTERVAL_MS: u32 = 33;
// SPI_GETCARETWIDTH 1 (windows.md W-31)
const CARET_WIDTH: f32 = 1.0;
// an upright bar of that width as high as the line (windows.md E136)
const CARET_SHAPE: CaretShape = CaretShape::Bar;
// SM_CXCURSOR at 96 dpi (windows.md E143)
const CURSOR_SIZE: f32 = 32.0;
// a size between two whole pixels is drawn as it is (windows.md E143; windows-rows.md W-43)
const FONT_WHOLE_PIXELS: bool = false;
// SelectionHighlightColorWhenNotFocused, transparent in every scheme (windows.md E136)
const TEXT_SELECTION_UNFOCUSED: Color = srgb8(0x0000_0000);
// `input.caret_blink_on`: platform-facts.md (§2.4): GetCaretBlinkTime 530 on the WinUI host's
// Windows 11 image; WinUI shows the caret one blink time (TextBoxHelpers.cpp:55-89 at
// microsoft-ui-xaml 2.5.1)
const CARET_BLINK_ON_MS: u32 = 530;
// `input.caret_blink_off`: platform-facts.md (§2.4): and hides it one blink time
const CARET_BLINK_OFF_MS: u32 = 530;
// the whole blink periods of 2 × 530 ms that fit in 5 s, four (windows.md D37)
const CARET_BLINK_TIMEOUT_MS: u32 = 4240;

// `button.min_height`: a button as it is measured (windows.md D4, W-33)
const BUTTON_MIN_HEIGHT: f32 = 32.0;
// `button.icon_text_gap`: windows.md U15
const BUTTON_ICON_TEXT_GAP: f32 = 8.0;
// `button.border.padding.top`: ButtonPadding 11,5,11,6 (Button_themeresources.xaml:152, :160 at
// microsoft-ui-xaml 2.5.1), inside the border's 1px, which Border.cpp:349-350 deflates first
// and the body strokes outside
const BUTTON_PADDING_TOP: f32 = 5.0;
// `button.border.padding.left`, `button.border.padding.right`: platform-facts.md (§2.3): WinUI3
// ButtonPadding=11,5,11,6
const BUTTON_PADDING_HORIZONTAL: f32 = 11.0;
// `button.border.padding.bottom`: ButtonPadding 11,5,11,6 (Button_themeresources.xaml:152, :160
// at microsoft-ui-xaml 2.5.1), inside the border's 1px as the top
const BUTTON_PADDING_BOTTOM: f32 = 6.0;

// `checkbox.indicator_width`: windows.md U16
const CHECKBOX_INDICATOR_SIZE: f32 = 20.0;
// `marks`: the glyphs E73E, E9AE and E70D fitted to the captures as lines with round ends and
// corners and as a box, each in its square of 12 (fits.md M5, M7, M8)
const CHECK_MARK_SIZE: f32 = 12.0;
const CHECK_MARK_STROKE_WIDTH: f32 = 1.23;
const CHECK_MARK_LINE: [[f32; 2]; 3] = [[0.12, 0.557], [0.376, 0.803], [0.885, 0.3]];
const MIXED_MARK_BOX: [f32; 4] = [0.156, 0.448, 0.692, 0.104];
const MIXED_MARK_CORNER_RADIUS: f32 = 0.052;
const ARROW_MARK_LINE: [[f32; 2]; 3] = [[0.213, 0.359], [0.5, 0.644], [0.787, 0.359]];
const ARROW_MARK_STROKE_WIDTH: f32 = 1.0;
// `checkbox.radio_dot_diameter`: platform-facts.md (§2.5): RadioButtonCheckGlyphSize = 12
const RADIO_DOT_SIZE: f32 = 12.0;
// the dot hovered or disabled, and pressed (windows.md E1, W-50)
const RADIO_DOT_SIZE_HOVER: f32 = 14.0;
const RADIO_DOT_SIZE_PRESSED: f32 = 10.0;
// a check box's and a radio button's whole control: CheckBoxMinWidth 120, CheckBoxHeight 32
// (windows.md W-8)
const CHECKBOX_MIN_SIZE: [Option<f32>; 2] = [Some(120.0), Some(32.0)];
// `checkbox.label_gap`: windows.md U17
const CHECKBOX_LABEL_GAP: f32 = 8.0;

// `list.row_height`: windows.md U18
const LIST_ROW_HEIGHT: f32 = 40.0;
// `list.border.padding.top`, `list.border.padding.bottom`: windows.md U18
const LIST_ROW_PADDING_VERTICAL: f32 = 0.0;
// `list.border.padding.right`: windows.md U18
const LIST_ROW_PADDING_RIGHT: f32 = 12.0;
// `list.border.padding.left`: platform-facts.md (§2.15): WinUI3 DefaultListViewItemStyle
// Padding=16,0,12,0
const LIST_ROW_PADDING_LEFT: f32 = 16.0;
// the highlight in its row: 4 in at the sides, 2 above and below (windows.md E13, W-65)
const LIST_HIGHLIGHT_MARGIN: Edges = Edges::symmetric(2.0, 4.0);
// a tree's row, TreeViewItemMinHeight 28 in a margin of 2 above and below, its content padded 3
// above and 5 below in them (windows.md E150): 28 + 2 + 2 = 32 high, 2 + 3 = 5 over the content and
// 5 + 2 = 7 under it
const TREE_ROW_HEIGHT: f32 = 32.0;
const TREE_ROW_PADDING: Edges = Edges::new(5.0, 0.0, 7.0, 0.0);
// how much further in the row's content stands on every side under high contrast: the outline of 1
// of the row's grid, the margin of 1 of the multiple selection's grid in it and that one's outline
// of 1, so the row is 38 high, 8 over the content and 10 under it, and the arrow's box stands 7 in;
// the bar of a chosen row stands within the first of the three (windows-rows.md W-150)
const HIGH_CONTRAST_TREE_INSET: f32 = 3.0;
// how much further in each level of a tree stands, and the arrow's box, 4 from the row's edge with
// the text right after it, which takes the press in the height of the row's content, 20 and no less
// than its text's line (windows.md E150, E153)
const TREE_INDENT: f32 = 16.0;
const TREE_ARROW_BUTTON_WIDTH: f32 = 40.0;
const TREE_CONTENT_HEIGHT: f32 = 20.0;
const TREE_ARROW_BUTTON_INSET: f32 = 4.0;
const TREE_ARROW_GAP: f32 = 0.0;
// the glyph E70D at 8 (windows.md E151) by the font's own outline: the line through its middle,
// 0.15625, 0.34375; 0.5, 0.6875; 0.84375, 0.34375 of its em, and 0.0625 of it wide, so 0.5 at 8
// (windows-rows.md W-140); the closed row's E76C was not read
const TREE_ARROW_SIZE: f32 = 8.0;
const TREE_ARROW_MARK_LINE: [[f32; 2]; 3] = [[0.15625, 0.34375], [0.5, 0.6875], [0.84375, 0.34375]];
const TREE_ARROW_STROKE_WIDTH: f32 = 0.5;
// the bar at a selected tree row's start, as large as a list's, 3 x 16, its radius 2 (windows.md
// E150)
const TREE_SELECTION_BAR_CORNER_RADIUS: f32 = 2.0;
// the bar at a selected item's start: a list row's, a sidebar item's
// (NavigationViewSelectionIndicatorWidth, …Height) and a combo box row's (ComboBoxItemPillWidth,
// …Height; pressed at ComboBoxItemPillMinScale 0.625, 16 x 0.625 = 10) (windows.md E13 to E15,
// W-11, W-23, W-65)
const SELECTION_BAR_WIDTH: f32 = 3.0;
const SELECTION_BAR_HEIGHT: f32 = 16.0;
const SELECTION_BAR_CORNER_RADIUS: f32 = 1.5;
const SIDEBAR_SELECTION_BAR_CORNER_RADIUS: f32 = 2.0;
const COMBO_BOX_PRESSED_BAR_HEIGHT: f32 = 10.0;

// `scrollbar.groove_width`: ScrollBarSize 12 (windows.md U19)
const SCROLLBAR_GROOVE_WIDTH: f32 = 12.0;
// `scrollbar.min_thumb_length`: ScrollBarVerticalThumbMinHeight 30, 24 of it drawn (windows.md
// D14, windows-rows.md W-133)
const SCROLLBAR_MIN_THUMB_LENGTH: f32 = 30.0;
// `scrollbar.thumb_width`: the thumb with the pointer on the bar, and the indicator it is
// otherwise (windows.md D15, E32, W-55)
const SCROLLBAR_THUMB_WIDTH: f32 = 6.0;
const SCROLLBAR_INDICATOR_WIDTH: f32 = 2.0;
// the thumb's corners (windows.md E29)
const SCROLLBAR_CORNER_RADIUS: f32 = 3.0;
// `scrollbar.track.corners`: ScrollBarCornerRadius 3 twice, by
// ScrollBarCornerRadiusDoubleValueConverter2x on HorizontalTrackRect and VerticalTrackRect
// (ScrollBar_themeresources.xaml at microsoft-ui-xaml 2.7.2), 6: the ends of the groove of 12 are
// round
const SCROLLBAR_GROOVE_CORNER_RADIUS: f32 = 6.0;
// `scrollbar.thumb.margin`: 3 from the groove's outer edge, the indicator and the thumb (measured,
// windows-rows.md W-55)
const SCROLLBAR_THUMB_MARGIN: f32 = 3.0;
// `scrollbar.track.margin`, at the bar's ends and on its side at the view's edge: 1, the bar's own
// from its view's edges (ScrollViewerScrollBarMargin; windows-rows.md W-158, measured); the groove
// reaches both ends of the bar, HorizontalTrackRect and VerticalTrackRect span its five cells with
// a Margin of 0 (W-133)
const SCROLLBAR_GROOVE_MARGIN: f32 = 1.0;
// `scrollbar.track.padding` at the bar's ends: an arrow's button as long as ScrollBarSize, 12,
// which keeps its room at rest too (windows-rows.md W-133)
const SCROLLBAR_ARROW_LENGTH: f32 = 12.0;
// `scrollbar.thumb.margin` at the bar's ends: 3, where the thumb's transparent stroke lies outside
// its fill (ScrollBarThumbStrokeThickness 6, half of it over the fill); the thumb's own, so a press
// there is the thumb's (windows-rows.md W-133)
const SCROLLBAR_THUMB_END_MARGIN: f32 = 3.0;
// `scrollbar.overlay_mode`: AutoHideScrollBars, on by default: the bars lie over the content and
// hide (windows.md D16; measured/windows.md A8)
const SCROLLBAR_OVERLAY: bool = true;
// the groove comes 400 ms after the pointer is on the bar and goes 500 ms after it has left, its
// opacity as fast throughout; the thumb widens and narrows with it, on WinUI's easing (windows.md
// E132; windows-rows.md W-55 measured both waits)
const SCROLLBAR_GROOVE_COMES: Transition = Transition {
    duration_ms: 83,
    delay_ms: 400,
    timing: Timing::Linear,
};
const SCROLLBAR_GROOVE_LEAVES: Transition = Transition {
    duration_ms: 83,
    delay_ms: 500,
    timing: Timing::Linear,
};
const SCROLLBAR_WIDENS: Transition = Transition {
    duration_ms: 167,
    delay_ms: 400,
    timing: CONTROL_EASING,
};
const SCROLLBAR_NARROWS: Transition = Transition {
    duration_ms: 167,
    delay_ms: 500,
    timing: CONTROL_EASING,
};
// `scrollbar.hide_transition`: windows-rows.md W-99 (measured): the thumb's opacity from 1 to 0 in
// 110 to 136 ms, with the animations off too, unlike every other change between states; here the
// middle, 123, linear and at once, 0
const SCROLLBAR_HIDES: Transition = Transition {
    duration_ms: 123,
    delay_ms: 0,
    timing: Timing::Linear,
};

// `tooltip.font.size`, `tooltip.font.defined_size`: platform-facts.md (§2.7):
// ToolTipContentThemeFontSize 12 (9pt at 96 DPI); lfStatusFont -12 (OS probe)
const TOOLTIP_FONT_SIZE_PT: f32 = 9.0;
// `tooltip.border.padding.top`: windows.md U20
const TOOLTIP_PADDING_TOP: f32 = 6.0;
// `tooltip.border.padding.left`, `tooltip.border.padding.right`: platform-facts.md (§2.7): WinUI3
// ToolTipBorderPadding=9,6,9,8
const TOOLTIP_PADDING_HORIZONTAL: f32 = 9.0;
// `tooltip.border.padding.bottom`: windows.md U20
const TOOLTIP_PADDING_BOTTOM: f32 = 8.0;
// `tooltip.max_width`: windows.md U20
const TOOLTIP_MAX_WIDTH: f32 = 320.0;
// the open tooltip closes and the next one opens (windows.md E94, W-17)
const TOOLTIP_GLIDES: bool = false;

// the window title: 12 px, 9 pt at 96 dpi, caption style (windows.md X7)
const WINDOW_TITLE_SIZE_PT: f32 = 9.0;
// the title bar at scale 1 (windows-rows.md W-105, W-124, measured)
const WINDOW_TITLE_BAR_HEIGHT: f32 = 31.0;
// a maximized window's, 23 at scale 1 (windows-rows.md W-135, measured)
const WINDOW_TITLE_BAR_MAXIMIZED_HEIGHT: f32 = 23.0;

// `input.min_height`: windows.md U21
const INPUT_MIN_HEIGHT: f32 = 32.0;
// the focused field's lower line (windows.md D22)
const INPUT_FOCUSED_LINE_WIDTH: f32 = 2.0;
// `input.border.padding.top`: windows.md U21
const INPUT_PADDING_TOP: f32 = 5.0;
// `input.border.padding.right`: platform-facts.md (§2.4): WinUI3 TextControlThemePadding=10,5,6,6
const INPUT_PADDING_RIGHT: f32 = 6.0;
// `input.border.padding.bottom`: windows.md U21
const INPUT_PADDING_BOTTOM: f32 = 6.0;
// `input.border.padding.left`: windows.md U21
const INPUT_PADDING_LEFT: f32 = 10.0;
// `text_area.border.padding.top`: windows.md U22
const TEXT_AREA_PADDING_TOP: f32 = 5.0;
// `text_area.border.padding.right`: platform-facts.md (§2.29): the same TextBox,
// TextControlThemePadding=10,5,6,6
const TEXT_AREA_PADDING_RIGHT: f32 = 6.0;
// `text_area.border.padding.bottom`: windows.md U22
const TEXT_AREA_PADDING_BOTTOM: f32 = 6.0;
// `text_area.border.padding.left`: windows.md U22
const TEXT_AREA_PADDING_LEFT: f32 = 10.0;

// `link.underline_enabled`: platform-facts.md (§2.28): an inline Hyperlink is underlined at rest
const LINK_DECORATION: DecorationKind = DecorationKind::Underline;

// `slider.track_height`: windows.md U23
const SLIDER_TRACK_HEIGHT: f32 = 4.0;
// SliderTrackCornerRadius (windows.md E29, W-10)
const SLIDER_TRACK_CORNER_RADIUS: f32 = 2.0;
// `slider.thumb_diameter`: the outer thumb 22, its 1 px edge included (windows.md U24, W-10)
const SLIDER_THUMB_DIAMETER: f32 = 22.0;
const SLIDER_THUMB_BORDER_WIDTH: f32 = 1.0;
// SliderInnerThumbWidth 12 at the scales 0.86, 1.167 and 0.71 of its states, disabled as hovered
// (windows.md X10)
const SLIDER_DOT_DIAMETER: f32 = 10.3;
const SLIDER_DOT_DIAMETER_HOVER: f32 = 14.0;
const SLIDER_DOT_DIAMETER_PRESSED: f32 = 8.5;
// SliderHorizontalHeight, SliderVerticalWidth: the whole control's least size across its groove
// (windows.md W-10)
const SLIDER_MIN_THICKNESS: f32 = 32.0;
// `slider.tick_mark_length`: windows.md U25
const SLIDER_TICK_LENGTH: f32 = 4.0;
// a tick mark's width, one device pixel, 1 at scale 1, and the room between it and the groove
// (windows.md E135)
const SLIDER_TICK_WIDTH: f32 = 1.0;
const SLIDER_TICK_MARGIN: f32 = 4.0;
// the handle's corners, SliderThumbCornerRadius 10 (windows.md E135)
const SLIDER_THUMB_CORNER_RADIUS: f32 = 10.0;

// `progress_bar.track_height`: windows.md U26
const PROGRESS_BAR_TRACK_HEIGHT: f32 = 1.0;
// the fill's thickness, ProgressBarMinHeight, and its corners, ProgressBarCornerRadius; the
// groove's, ProgressBarTrackCornerRadius (windows.md X8)
const PROGRESS_BAR_FILL_HEIGHT: f32 = 3.0;
const PROGRESS_BAR_CORNER_RADIUS: f32 = 1.5;
const PROGRESS_BAR_TRACK_CORNER_RADIUS: f32 = 0.5;
// a busy bar's motion is a state's own, which the animations setting does not end
// (windows.md E101)
const PROGRESS_BAR_IGNORES_MOTION: bool = true;
// the cycle of a busy bar and its two segments: 0.4 of the bar from -0.4 to 1.2 of it in 0 to
// 1500 ms, 0.6 of it from -0.9 to 0.996 in 750 to 2000 ms, each on (0.4, 0, 0.6, 1)
// (windows.md E69)
const PROGRESS_BAR_BUSY_PERIOD_MS: u32 = 2000;
const PROGRESS_BAR_INDETERMINATE_SEGMENTS: [IndeterminateSegment; 2] = [
    IndeterminateSegment {
        length: 0.4,
        from: -0.4,
        to: 1.2,
        start_ms: 0,
        end_ms: 1500,
        timing: Timing::CubicBezier(0.4, 0.0, 0.6, 1.0),
    },
    IndeterminateSegment {
        length: 0.6,
        from: -0.9,
        to: 0.996,
        start_ms: 750,
        end_ms: 2000,
        timing: Timing::CubicBezier(0.4, 0.0, 0.6, 1.0),
    },
];
// `progress_bar.border.line_width`: platform-facts.md (§2.10): ProgressBarBorderThemeThickness = 0
// (1 in high contrast)
const PROGRESS_BAR_BORDER_WIDTH: f32 = 0.0;
// `progress_bar.border.padding.left`, `progress_bar.border.padding.right`: platform-facts.md
// (§2.10): 0; 0, ProgressBarRoot pads by the control's Padding, which the style leaves at
// Control.Padding's default 0 (ProgressBar.xaml:155, :3-12)
const PROGRESS_BAR_PADDING_HORIZONTAL: f32 = 0.0;
// `progress_bar.border.padding.top`, `progress_bar.border.padding.bottom`: windows.md U27
const PROGRESS_BAR_PADDING_VERTICAL: f32 = 0.0;

// `splitter.divider_width`: windows.md U28
const SPLITTER_DIVIDER_WIDTH: f32 = 1.0;
// the Toolkit's sizer: the strip that takes the pointer, and in its middle the grip, across the
// split and along it (windows.md E84)
const SPLITTER_GRAB_WIDTH: f32 = 12.0;
const SPLITTER_GRIP_SIZE: [Option<f32>; 2] = [Some(4.0), Some(24.0)];
const SPLITTER_GRIP_CORNER_RADIUS: f32 = 2.0;
const SPLITTER_GRIP_DISABLED_OPACITY: f32 = 0.45;

// `spinner.diameter`: windows.md U29
const SPINNER_DIAMETER: f32 = 32.0;
// `spinner.min_diameter`: windows.md U30
const SPINNER_MIN_DIAMETER: f32 = 16.0;
// `spinner.stroke_width`: 1.5/16 of the side, 3 at 32 (windows.md U31, E72)
const SPINNER_STROKE_WIDTH: f32 = 3.0;
// the ring's box (windows.md E72)
const SPINNER_ROOM: f32 = 32.0;
// the arc grows from 0 to 180 degrees in 1000 ms and shrinks to 0 in 1000, its trailing end 450
// degrees further, then 630: its middle turns 540 in each, once round in 2000 / 3 ms
// (windows.md E71)
const SPINNER_PERIOD_MS: f32 = 2000.0 / 3.0;
const SPINNER_ARC_MOTION: ArcMotion = ArcMotion {
    min_degrees: 0.0,
    max_degrees: 180.0,
    grow_ms: 1000,
    shrink_ms: 1000,
    rest_ms: 0,
    turns: ArcTurns::Middle,
};

// the panel: MenuFlyoutPresenterThemePadding 0,2,0,2 (windows.md W-1, W-45), in OverlayCornerRadius
const MENU_PANEL_PADDING: Edges = Edges::symmetric(2.0, 0.0);
// an item's box: MenuFlyoutItemMargin 4,2,4,2, at least 28 high inside it, in ControlCornerRadius
// (windows.md D32; measured/windows.md R9, W-45)
const MENU_ITEM_MARGIN: Edges = Edges::symmetric(2.0, 4.0);
const MENU_ITEM_MIN_HEIGHT: f32 = 28.0;
// a separator: a 1 px line, 1 above and below it (windows.md W-45)
const MENU_SEPARATOR_HEIGHT: f32 = 1.0;
const MENU_SEPARATOR_MARGIN: Edges = Edges::symmetric(1.0, 0.0);
// a shortcut: CaptionTextBlockStyle's 12 px, 9 pt at 96 dpi, 24 after the label (windows.md W-2)
const MENU_SHORTCUT_SIZE_PT: f32 = 9.0;
const MENU_SHORTCUT_GAP: f32 = 24.0;
// the submenu's chevron, 12 at the item's trailing padding (windows.md W-3); the submenu opens 4
// over its menu, its top at the item's (W-45)
const MENU_ARROW_SIZE: f32 = 12.0;
const MENU_ARROW_COLUMN: [f32; 2] = [MENU_ITEM_PADDING_HORIZONTAL, MENU_ARROW_SIZE];
const MENU_SUBMENU_OFFSET: [f32; 2] = [-4.0, 0.0];
// a checkable item's mark and its column: MenuFlyoutItemPlaceholderThemeThickness 28, the 12 px
// glyph at the item's padding (windows.md W-4)
const MENU_CHECK_STYLE: MenuCheckStyle = MenuCheckStyle::Mark;
const MENU_CHECK_COLUMN: [f32; 2] = [MENU_ITEM_PADDING_HORIZONTAL, 28.0];
// the mark itself, the glyph E73E at 12 as a menu draws it (fits.md M6)
const MENU_CHECK_MARK_SIZE: f32 = 12.0;
const MENU_CHECK_MARK_STROKE_WIDTH: f32 = 0.85;
const MENU_CHECK_MARK_LINE: [[f32; 2]; 3] = [[0.155, 0.53], [0.375, 0.75], [0.845, 0.28]];
// the submenu's chevron, the glyph E974 at 12, turned to point down (fits.md M18)
const MENU_ARROW_MARK_STROKE_WIDTH: f32 = 0.87;
const MENU_ARROW_MARK_LINE: [[f32; 2]; 3] = [[0.207, 0.374], [0.5, 0.667], [0.793, 0.374]];
// WinUI's easing, ControlFastOutSlowInKeySpline 0,0,0,1 (windows.md E132)
const CONTROL_EASING: Timing = Timing::CubicBezier(0.0, 0.0, 0.0, 1.0);
// a part that takes its next look in one frame: its states set their values with
// DiscreteObjectKeyFrame at 0 (windows.md E132)
const AT_ONCE: Transition = Transition {
    duration_ms: 0,
    delay_ms: 0,
    timing: Timing::Linear,
};
// a fill that fades to its next colour: BrushTransition 0:0:0.083, as fast throughout (windows.md
// E132)
const BRUSH_TRANSITION: Transition = Transition {
    duration_ms: 83,
    delay_ms: 0,
    timing: Timing::Linear,
};
// `motion_tokens.fast`: ControlFastAnimationDuration, 167 ms (windows.md E132)
const MOTION_FAST: Transition = Transition {
    duration_ms: 167,
    delay_ms: 0,
    timing: CONTROL_EASING,
};
// `motion_tokens.standard`: ControlNormalAnimationDuration, 250 ms (windows.md E132)
const MOTION_STANDARD: Transition = Transition {
    duration_ms: 250,
    delay_ms: 0,
    timing: CONTROL_EASING,
};
// a move of the system's theme (`TAS_REPOSITION`, `TAS_SHOWPOPUP`): 367 ms on (0.1, 0.9, 0.2, 1)
// (windows-rows.md W-136), a progress bar's fill and a flyout's way in (W-137, W-138)
const THEME_MOVE: Transition = Transition {
    duration_ms: 367,
    delay_ms: 0,
    timing: Timing::CubicBezier(0.1, 0.9, 0.2, 1.0),
};
// a flyout comes in by its opacity over 83 ms after 83 and goes by it over 83 (windows-rows.md
// W-136, W-138); it starts 50 from its place
const FLYOUT_ENTRANCE: Transition = Transition {
    duration_ms: 83,
    delay_ms: 83,
    timing: Timing::Linear,
};
const FLYOUT_EXIT: Transition = Transition {
    duration_ms: 83,
    delay_ms: 0,
    timing: Timing::Linear,
};
const FLYOUT_SLIDE_DISTANCE: f32 = 50.0;
// a tooltip comes and goes by its opacity over 167 ms (windows-rows.md W-136, W-139)
const TOOLTIP_FADE: Transition = Transition {
    duration_ms: 167,
    delay_ms: 0,
    timing: Timing::Linear,
};
// `checkbox.check_reveal_transition`: windows.md E146: TrimEnd 0 to 1 in 317 ms on (0.55, 0, 0, 1)
const CHECK_MARK_DRAWN: Transition = Transition {
    duration_ms: 317,
    delay_ms: 0,
    timing: Timing::CubicBezier(0.55, 0.0, 0.0, 1.0),
};
// the menu leaves by its opacity alone (windows.md E74)
const MENU_EXIT: Transition = Transition {
    duration_ms: 83,
    delay_ms: 0,
    timing: Timing::Linear,
};
// `menu.icon_text_gap`: windows.md U32
const MENU_ICON_TEXT_GAP: f32 = 12.0;
// `menu.icon_size`: platform-facts.md (§2.6): SM_CXSMICON 16
const MENU_ICON_SIZE: f32 = 16.0;
// `menu.border.padding.top`: windows.md U32
const MENU_ITEM_PADDING_TOP: f32 = 4.0;
// `menu.border.padding.left`, `menu.border.padding.right`: platform-facts.md (§2.6): WinUI3 11;
// mouse context 4 top / 5 bottom
const MENU_ITEM_PADDING_HORIZONTAL: f32 = 11.0;
// `menu.border.padding.bottom`: windows.md U32
const MENU_ITEM_PADDING_BOTTOM: f32 = 5.0;

// the bar 40 high, its titles 32, 4 from its edges and 8 apart, padded 10,4 (windows.md E11, W-48)
const MENU_BAR_HEIGHT: f32 = 40.0;
const MENU_BAR_PADDING: Edges = Edges::all(4.0);
const MENU_BAR_ITEM_HEIGHT: f32 = 32.0;
const MENU_BAR_ITEM_PADDING: Edges = Edges::symmetric(4.0, 10.0);
const MENU_BAR_ITEM_GAP: f32 = 8.0;

// the tab's text, TabViewItemHeaderFontSize 12, 9 pt at 96 dpi (windows.md X7)
const TAB_TEXT_SIZE_PT: f32 = 9.0;
// TabViewItemMaxWidth (windows.md W-13)
const TAB_MAX_WIDTH: f32 = 240.0;
// the close button: 32 by 24, 4 after the label, its glyph 12 (windows.md E25, W-13)
const TAB_CLOSE_BUTTON_SIZE: [Option<f32>; 2] = [Some(32.0), Some(24.0)];
const TAB_CLOSE_BUTTON_GAP: f32 = 4.0;
const TAB_CLOSE_ICON_SIZE: f32 = 12.0;
// the close button's corners, ControlCornerRadius (windows.md E140)
const TAB_CLOSE_BUTTON_CORNER_RADIUS: f32 = 4.0;
// the strip's room above its tabs and before the first one (windows-rows.md W-124)
const TAB_BAR_PADDING: f32 = 8.0;
// `tab.min_width`: platform-facts.md (§2.11): TabWidthMode Equal clamps a tab to
// TabViewItemMinWidth 100
const TAB_MIN_WIDTH: f32 = 100.0;
// `tab.min_height`: windows.md U33
const TAB_MIN_HEIGHT: f32 = 32.0;
// `tab.item_gap`: platform-facts.md (§2.11): TabView stacks its items with no margin
// (TabView.xaml:76-82, :292-300)
const TAB_ITEM_GAP: f32 = 0.0;
// `tab.separator`: TabViewItem's TabSeparator 1 wide, TabViewItemSeparatorMargin 0,8,0,8
// (TabView_themeresources.xaml at microsoft-ui-xaml 2.7.2; backlog 118)
const TAB_SEPARATOR_WIDTH: f32 = 1.0;
const TAB_SEPARATOR_MARGIN: f32 = 8.0;
// `tab.active_outward_corner_radius`: platform-facts.md (§2.11): the selected tab's bottom corners
// curve out by 4 (TabViewItem.cpp:106 at microsoft-ui-xaml 8463f45)
const TAB_OUTWARD_CORNER_RADIUS: f32 = 4.0;
// `tab.border.corner_radius`: OverlayCornerRadius (windows.md U33)
const TAB_CORNER_RADIUS: f32 = 8.0;
// `tab.border.line_width`: platform-facts.md (§2.11): 1, OverlayCornerRadius 8 on the top corners,
// no shadow
const TAB_BORDER_WIDTH: f32 = 1.0;
// the selected tab's box reaches 1 over its neighbours at each side (windows.md E5, W-68, W-89)
const TAB_SELECTED_MARGIN: f32 = -1.0;
// `tab.border.padding.top`, `tab.border.padding.bottom`: windows.md U33
const TAB_PADDING_VERTICAL: f32 = 3.0;
// `tab.border.padding.left`, `tab.border.padding.right`: platform-facts.md (§2.11): WinUI3
// without-close-button context, TabViewItemHeaderPaddingWithoutCloseButton=8,3,8,3
const TAB_PADDING_HORIZONTAL: f32 = 8.0;

// an item's box: NavigationViewItemButtonMargin 4,2 in the pane's whole width, at least
// NavigationViewItemOnLeftMinHeight 36 high, no space between the items (windows.md E14, W-23,
// W-66)
const SIDEBAR_ITEM_MARGIN: Edges = Edges::symmetric(2.0, 4.0);
// the pane's room round its content: NavigationViewBorderThickness 1, which shows no line, with
// NavigationViewPaneContentGridMargin -1,3: 4 above and below, none at the sides (windows.md E139)
const SIDEBAR_PADDING: Edges = Edges::symmetric(4.0, 0.0);
// NavigationView's OpenPaneLength (windows-rows.md W-23)
const SIDEBAR_WIDTH: SidebarWidth = SidebarWidth::Fixed(320.0);
const SIDEBAR_ITEM_HEIGHT: f32 = 36.0;
const SIDEBAR_ITEM_GAP: f32 = 0.0;
// an item's icon, 16 at 16 from the pane, 12 in its box, its label at 48 (windows.md W-66)
const SIDEBAR_ICON_SIZE: f32 = 16.0;
const SIDEBAR_ICON_INSET: f32 = 12.0;
const SIDEBAR_ICON_TEXT_GAP: f32 = 16.0;
// where the label of an item without an icon begins, and the room kept after every label
// (windows.md E139; the 22 is windows-rows.md W-124's too)
const SIDEBAR_ITEM_PADDING: Edges = Edges::new(0.0, 22.0, 0.0, 12.0);
// a section's header: 14 SemiBold (windows.md W-23)
const SIDEBAR_HEADER_WEIGHT: u16 = 600;
// its height and its text's distance from the pane's side (windows.md E14, windows-rows.md W-66); it
// was read after a separator alone, so no room above it
const SIDEBAR_HEADER_HEIGHT: f32 = 40.0;
const SIDEBAR_HEADER_INSET: f32 = 16.0;

// `toolbar.bar_height`: platform-facts.md (§2.13): WinUI3 CommandBar compact (default) mode,
// AppBarThemeCompactHeight = 48
const TOOLBAR_BAR_HEIGHT: f32 = 48.0;
// `toolbar.item_gap`: platform-facts.md (§2.13): WinUI3 0
const TOOLBAR_ITEM_GAP: f32 = 0.0;
// the line between two groups, AppBarSeparator: its width, its margin and its corners (windows.md
// E140)
const TOOLBAR_SEPARATOR_WIDTH: f32 = 1.0;
const TOOLBAR_SEPARATOR_MARGIN: Edges = Edges::symmetric(8.0, 2.0);
const TOOLBAR_SEPARATOR_CORNER_RADIUS: f32 = 0.5;
// an app bar button is a Tab stop and leaves the focus where it is on a press (windows-rows.md W-67)
const TOOLBAR_BUTTON_FOCUS: ToolbarButtonFocus = ToolbarButtonFocus::Tab;
// `toolbar.border.corner_radius`: windows.md U35
const TOOLBAR_CORNER_RADIUS: f32 = 0.0;
// `toolbar.border.line_width`: platform-facts.md §2.13 border.line_width, border.corner_radius: 0
// at rest, a closed CommandBar's ContentRoot has no border and its OpenBorder is collapsed;
// ControlCornerRadius reaches ContentRoot only open (CommandBar_themeresources.xaml:795, :842,
// :559-560)
const TOOLBAR_BORDER_WIDTH: f32 = 0.0;
// `toolbar.button` stroke width CHECKED: windows-rows.md W-40 (measured): toggle outline 1,
// AppBarToggleButtonBorderThemeThickness, the style's BorderThickness
// (AppBarToggleButton_themeresources.xaml:200, :216 at microsoft-ui-xaml 2.5.1;
// `docs/facts/windows/button.toml` on `v0.8.0-rc1` at `78ee0efd`)
const TOOLBAR_TOGGLE_BORDER_WIDTH: f32 = 1.0;
// `toolbar.border.padding.top`, `toolbar.border.padding.bottom`: windows.md U35
const TOOLBAR_PADDING_VERTICAL: f32 = 0.0;
// `toolbar.border.padding.right`: platform-facts.md (§2.13): WinUI3 CommandBar Padding=4,0,0,0
const TOOLBAR_PADDING_RIGHT: f32 = 0.0;
// `toolbar.border.padding.left`: windows.md U35
const TOOLBAR_PADDING_LEFT: f32 = 4.0;

// a button with its label at the icon's side: 48 high, its box the inner border, 2 in at the sides
// and 6 above and below (AppBarButtonInnerBorderMargin 2,6,2,6), so 48 - 2 x 6 = 36 high, 10 from
// its content: the icon and AppBarButtonTextLabelOnRightMargin each leave 12
// (AppBarButton_themeresources.xaml at microsoft-ui-xaml 2.7.2; windows.md E28, W-40). With the
// label below, 68 by 64, the model has no part; the label 12 px, 9 pt at 96 dpi (E7)
const TOOLBAR_BUTTON_MARGIN: Edges = Edges::symmetric(6.0, 2.0);
const TOOLBAR_BUTTON_HEIGHT: f32 = 36.0;
const TOOLBAR_BUTTON_PADDING: Edges = Edges::symmetric(0.0, 10.0);
const TOOLBAR_TEXT_SIZE_PT: f32 = 9.0;

// `popover.border.padding.top`: windows.md U36
const POPOVER_PADDING_TOP: f32 = 15.0;
// `popover.border.padding.left`, `popover.border.padding.right`: platform-facts.md (§2.16): WinUI3
// FlyoutContentPadding=16,15,16,17
const POPOVER_PADDING_HORIZONTAL: f32 = 16.0;
// `popover.border.padding.bottom`: windows.md U36
const POPOVER_PADDING_BOTTOM: f32 = 17.0;

// `switch.track_width`: windows.md U37
const SWITCH_TRACK_WIDTH: f32 = 40.0;
// `switch.track_height`: windows.md U37
const SWITCH_TRACK_HEIGHT: f32 = 20.0;
// `switch.track_radius`: windows.md U37
const SWITCH_TRACK_RADIUS: f32 = 10.0;
// `switch.thumb_diameter`: windows.md U37
const SWITCH_THUMB_DIAMETER: f32 = 12.0;
// the thumb hovered, and pressed (windows.md E34, E17, W-28, W-54)
const SWITCH_THUMB_DIAMETER_HOVER: f32 = 14.0;
const SWITCH_THUMB_SIZE_PRESSED: [f32; 2] = [17.0, 14.0];
// the knob between those sizes, ControlFasterAnimationDuration on WinUI's easing (windows.md E132)
const SWITCH_THUMB_GROWS: Transition = Transition {
    duration_ms: 83,
    delay_ms: 0,
    timing: CONTROL_EASING,
};
// `switch.track_border_line_width`: platform-facts.md (§2.21): ToggleSwitchOuterBorderStrokeThickness
// 1; the on track's stroke is drawn at ToggleSwitchOnStrokeThickness 0, so
// checked_track_border_color stays unset (platform-facts.md)
const SWITCH_TRACK_BORDER_WIDTH: f32 = 1.0;
// `switch.label_gap`: the template's columns, the switch in column 0, then
// `<ColumnDefinition Width="12" MaxWidth="12" />`, the On and Off content in column 2
// (ToggleSwitch_themeresources.xaml:499-503, :505-507 at microsoft-ui-xaml 8463f45)
const SWITCH_LABEL_GAP: f32 = 12.0;

// `dialog.min_width`: windows.md U38
const DIALOG_MIN_WIDTH: f32 = 320.0;
// `dialog.max_width`: windows.md U38
const DIALOG_MAX_WIDTH: f32 = 548.0;
// `dialog.min_height`: windows.md U38
const DIALOG_MIN_HEIGHT: f32 = 184.0;
// `dialog.max_height`: windows.md U38
const DIALOG_MAX_HEIGHT: f32 = 756.0;
// `dialog.button_gap`: windows.md U38
const DIALOG_BUTTON_GAP: f32 = 8.0;
// `dialog.button_order`: Windows uses primary-leftmost per MS Common Buttons guideline (Win7) and
// modern WinUI 3 ContentDialog. See docs/platform-facts.md.
const DIALOG_BUTTON_ORDER: DialogButtonOrder = DialogButtonOrder::PrimaryLeft;
// the closing dialog grows for ControlFastAnimationDuration on ControlFastOutSlowInKeySpline
// (windows.md E18, W-16)
const DIALOG_EXIT: Transition = Transition {
    duration_ms: 167,
    delay_ms: 0,
    timing: Timing::CubicBezier(0.0, 0.0, 0.0, 1.0),
};
// `dialog.title_font.size`, `dialog.title_font.defined_size`: windows.md U39
const DIALOG_TITLE_SIZE_PT: f32 = 15.0;
// `dialog.title_font.weight`: windows.md U39
const DIALOG_TITLE_WEIGHT: u16 = 600;
// `dialog.border.padding.left`, `dialog.border.padding.right`: platform-facts.md (§2.22): WinUI3
// ContentDialogPadding=24, round the title and the content and round the button row (windows.md
// W-16, W-39)
const DIALOG_PADDING: f32 = 24.0;
// ContentDialogTitleMargin 0,0,0,12 (windows.md W-16)
const DIALOG_TITLE_GAP: f32 = 12.0;
// ContentDialogSeparatorThickness 0,0,0,1, above the button row (windows.md X2)
const DIALOG_AREA_LINE_WIDTH: f32 = 1.0;

// `combo_box.min_height`: windows.md U41
const COMBO_BOX_MIN_HEIGHT: f32 = 32.0;
// `combo_box.min_width`: windows.md U41
const COMBO_BOX_MIN_WIDTH: f32 = 64.0;
// the open list: ComboBoxPopupThemeMinWidth 80, ComboBoxDropdownContentMargin 0,4 (windows.md W-11)
const COMBO_BOX_LIST_MIN_WIDTH: f32 = 80.0;
const COMBO_BOX_LIST_PADDING: Edges = Edges::symmetric(4.0, 0.0);
// MaxDropDownHeight 504 (windows.md E137)
const COMBO_BOX_LIST_MAX_HEIGHT: f32 = 504.0;
// the focused field's ring, and the room between it and the field: 2 of HighlightBackground's
// margin of 4 each (windows.md E137)
const COMBO_BOX_FOCUS_RING_WIDTH: f32 = 2.0;
// its rows: ComboBoxItemThemePadding 11,5,11,7 inside a line of 1 in the fill's own colour, so
// 12,6,12,8 (windows-rows.md W-118), ComboBoxItemCornerRadius 3 (windows.md W-11)
const COMBO_BOX_ITEM_PADDING: Edges = Edges::new(6.0, 12.0, 8.0, 12.0);
const COMBO_BOX_ITEM_CORNER_RADIUS: f32 = 3.0;
// ComboBoxItem's LayoutRoot margin 5,2,5,2 (windows-rows.md W-116)
const COMBO_BOX_ITEM_MARGIN: Edges = Edges::symmetric(2.0, 5.0);
// the chosen row's bar, inside the row's line (windows-rows.md W-118)
const COMBO_BOX_SELECTION_BAR_MARGIN: Edges = Edges::new(0.0, 0.0, 0.0, 1.0);
// the list leaves: its opacity in the last 83 ms of 167 (windows.md E75)
const COMBO_BOX_LIST_EXIT: Transition = Transition {
    duration_ms: 83,
    delay_ms: 84,
    timing: Timing::Linear,
};
// the part of its height a menu begins hidden by: half, 0.5, and a submenu 0.67 (windows.md E73)
const MENU_HIDDEN: f32 = 0.5;
const SUBMENU_HIDDEN: f32 = 0.67;
// the part of its height the list begins hidden by, half, 0.5, and ends hidden by, 0.85, as its clip
// shrinks to 0.15 (windows.md E75)
const COMBO_BOX_LIST_HIDDEN: f32 = 0.5;
const COMBO_BOX_LIST_ROLLED_UP: f32 = 0.85;
// `combo_box.arrow_icon_size`: windows.md U41
const COMBO_BOX_ARROW_SIZE: f32 = 12.0;
// `combo_box.arrow_area_width`: windows.md U41
const COMBO_BOX_ARROW_AREA_WIDTH: f32 = 38.0;
// `combo_box.edit_arrow_button`: DropDownOverlay's Width, its CornerRadius
// (ComboBoxDropDownButtonBackgroundCornerRadius) and its Margin (windows-rows.md W-129)
const COMBO_BOX_EDIT_ARROW_BUTTON_WIDTH: f32 = 30.0;
const COMBO_BOX_EDIT_ARROW_BUTTON_CORNER_RADIUS: f32 = 4.0;
const COMBO_BOX_EDIT_ARROW_BUTTON_MARGIN: Edges = Edges::all(4.0);
// `combo_box.border.padding.top`: windows.md U41
const COMBO_BOX_PADDING_TOP: f32 = 5.0;
// `combo_box.border.padding.right`: windows.md U41
const COMBO_BOX_PADDING_RIGHT: f32 = 0.0;
// `combo_box.border.padding.bottom`: windows.md U41
const COMBO_BOX_PADDING_BOTTOM: f32 = 7.0;
// `combo_box.border.padding.left`: platform-facts.md (§2.24): WinUI3 ComboBoxPadding=12,5,0,7; 0
// right, where the text column meets the 38px arrow column
const COMBO_BOX_PADDING_LEFT: f32 = 12.0;

// `segmented_control.segment_height`: an item and the whole control are 32 high, the track's line
// inside the same 32, the items 1 px apart (measured/windows.md R7, W-53)
const SEGMENT_HEIGHT: f32 = 32.0;
const SEGMENT_GAP: f32 = 1.0;
// PART_Hover's margins, 1,3,1,3, and 3 at the group's outer ends, inside the item's line of 1
// (windows.md E16; W-14, W-53), for a left-to-right layout
const SEGMENT_HOVER_MARGIN: Edges = Edges::new(4.0, 2.0, 4.0, 2.0);
const SEGMENT_HOVER_MARGIN_FIRST: Edges = Edges::new(4.0, 2.0, 4.0, 4.0);
const SEGMENT_HOVER_MARGIN_LAST: Edges = Edges::new(4.0, 4.0, 4.0, 2.0);
// PART_Pill, 4 x 3 at the scales 4 and, pressed, 2, inside the item's line of 1 (windows.md E16;
// W-14)
const SEGMENT_PILL_WIDTH: f32 = 16.0;
const SEGMENT_PILL_WIDTH_PRESSED: f32 = 8.0;
const SEGMENT_PILL_HEIGHT: f32 = 3.0;
const SEGMENT_PILL_CORNER_RADIUS: f32 = 1.0;
const SEGMENT_PILL_MARGIN_BOTTOM: f32 = 1.0;
// `segmented_control.separator_width`: platform-facts.md (§2.25): no separator line, the items 1
// apart on the group's fill
const SEGMENT_SEPARATOR_WIDTH: f32 = 0.0;
// `segmented_control.disabled_opacity`: platform-facts.md (§2.25): a disabled item fades to
// SegmentedItemDisabledOpacity
const SEGMENT_DISABLED_OPACITY: f32 = 0.55;
// `segmented_control.border.padding.top`: windows.md U42
const SEGMENT_PADDING_TOP: f32 = 5.0;
// `segmented_control.border.padding.left`, `segmented_control.border.padding.right`:
// platform-facts.md (§2.25): an item's content margin, 11 across, 5 above and 6 below
// (SegmentedItem.xaml:629, :649)
const SEGMENT_PADDING_HORIZONTAL: f32 = 11.0;
// `segmented_control.border.padding.bottom`: windows.md U42
const SEGMENT_PADDING_BOTTOM: f32 = 6.0;

// the Toolkit's SettingsCard: ControlCornerRadius 4, a 1 px line, 16 round its content, at least
// 148 by 68 (windows.md U43, U44, E85)
const CARD_CORNER_RADIUS: f32 = 4.0;
const CARD_BORDER_WIDTH: f32 = 1.0;
const CARD_PADDING: f32 = 16.0;
const CARD_MIN_SIZE: [Option<f32>; 2] = [Some(148.0), Some(68.0)];

// `expander.header_height`: windows.md U45
const EXPANDER_HEADER_HEIGHT: f32 = 48.0;
// `expander.arrow_icon_size`: windows.md U45
const EXPANDER_ARROW_SIZE: f32 = 12.0;
// `expander.arrow_side`: platform-facts.md (§2.27): the chevron at the row's end, its 12px glyph 20
// + (32 - 12) / 2 from the content, the content padded 16, header and content framed
const EXPANDER_ARROW_SIDE: ArrowSide = ArrowSide::Trailing;
// `expander.arrow_gap`: ExpanderChevronMargin 20,0,8,0, from the text to the arrow's box
// (windows.md E26)
const EXPANDER_ARROW_GAP: f32 = 20.0;
// ExpanderChevronButtonSize, and ExpanderChevronMargin's right side from the box to the header's
// edge (windows.md E26, W-22)
const EXPANDER_ARROW_BUTTON_SIZE: [Option<f32>; 2] = [Some(32.0); 2];
const EXPANDER_ARROW_BUTTON_INSET: f32 = 8.0;
// `expander.content_indent`: windows.md U45
const EXPANDER_CONTENT_INDENT: f32 = 16.0;
// `expander.content.padding`: windows.md E26: 16
const EXPANDER_CONTENT_PADDING: Edges = Edges::all(16.0);
// `expander.frame_enabled`: windows.md U45
const EXPANDER_FRAME_ENABLED: bool = true;
// `expander.border.padding.top`, `expander.border.padding.bottom`: windows.md U45
const EXPANDER_PADDING_VERTICAL: f32 = 0.0;
// `expander.border.padding.right`: platform-facts.md (§2.27): the 12 px glyph centred in a 32 px
// box 8 from the header's edge, 18 from it to the glyph
const EXPANDER_PADDING_RIGHT: f32 = 18.0;
// `expander.border.padding.left`: windows.md U45
const EXPANDER_PADDING_LEFT: f32 = 16.0;

// the InfoBar: InfoBarMinHeight 48, its content 16 from the start, the icon 16, 14 before the text
// (windows.md W-19, W-64)
const MESSAGE_MIN_HEIGHT: f32 = 48.0;
const MESSAGE_PADDING_LEFT: f32 = 16.0;
const MESSAGE_ICON_SIZE: f32 = 16.0;
const MESSAGE_ICON_TEXT_GAP: f32 = 14.0;

// the InfoBadge with a number: 16 high, InfoBadgeValueFontSize 11 px, 8.25 pt at 96 dpi, its
// text's margin 4,0,4,2 (windows.md W-20, W-64)
const BADGE_HEIGHT: f32 = 16.0;
const BADGE_PADDING: Edges = Edges::new(0.0, 4.0, 2.0, 4.0);
const BADGE_TEXT_SIZE_PT: f32 = 8.25;

// a breadcrumb's item button padded 1 across and 3 down; the chevron's box 12 and 2 at each side
// (windows.md W-21, W-63)
const BREADCRUMB_ITEM_PADDING: Edges = Edges::symmetric(3.0, 1.0);
const BREADCRUMB_ARROW_ROOM: f32 = 16.0;

// a day 40 by 40 with 1 round it, so 42 high; the month's text 14 SemiBold, 600 (windows.md W-27)
const CALENDAR_DAY_SIZE: f32 = 40.0;
const CALENDAR_CELL_HEIGHT: f32 = 42.0;
const CALENDAR_DAY_MARGIN: Edges = Edges::all(1.0);
const CALENDAR_TITLE_WEIGHT: u16 = 600;
// the weekdays' names SemiBold, 600 (windows-rows.md W-27)
const CALENDAR_NAMES_WEIGHT: u16 = 600;
// `calendar.refused_day_strike`: windows.md E147: 1 wide, over a square of 1.25 font sizes
const CALENDAR_STRIKE_WIDTH: f32 = 1.0;
const CALENDAR_STRIKE_SIDE: f32 = 1.25;
// a chosen today's second line: 1 wide, 1 inside the day's edge (windows.md E130)
const CALENDAR_TODAY_LINE_INSET: f32 = 1.5;

/// The state precedence of a part with rules for pressed and hover: pressed
/// over hover.
const PRESSED_HOVER: &[&[WidgetState]] = &[&[WidgetState::PRESSED, WidgetState::HOVER]];

/// The font DPI a point size converts at: 0.7.2's on every desktop but
/// macOS (`ResolutionContext::from_system`, `src/resolve/context.rs`; spec
/// §4, `Typography::font_dpi`).
// `typography.font_dpi`: windows-rows.md W-41 (measured): window DPI 96 at scale 1
const FONT_DPI: f32 = 96.0;

/// The default border's opacity under high contrast: 1, the border being
/// `CardStrokeColorDefaultBrush` = `SystemColorWindowTextColor`, the text
/// colour itself (`Common_themeresources_any.xaml:464`; platform-facts.md
/// (§2.1.3), `border.color`; 0.7.2's `windows::apply_sys_colors`).
const HIGH_CONTRAST_BORDER_OPACITY: f32 = 1.0;

/// The progress bar's outline under high contrast:
/// `ProgressBarBorderThemeThickness` is 1 in `HighContrast`
/// (`ProgressBar_themeresources.xaml:13`; platform-facts.md (§2.10),
/// `border.line_width`; 0.7.2's `windows::apply_sys_colors`).
const HIGH_CONTRAST_PROGRESS_BAR_BORDER_WIDTH: f32 = 1.0;

/// The scrim's opacity over the window's colour under high contrast:
/// `ContentDialogSmokeFill`'s in `HighContrast`.
// `colors.scrim` under high contrast: `ContentDialogSmokeFill`, SystemColorWindowColor at Opacity
// 0.8 (ContentDialog_themeresources.xaml at microsoft-ui-xaml 8463f45)
const HIGH_CONTRAST_SCRIM_OPACITY: f32 = 0.8;

/// The outline of a menu, a popover, a dialog, a message and an expander's
/// header under high contrast: `MenuFlyoutPresenterBorderThemeThickness`,
/// `FlyoutBorderThemeThickness`, `ContentDialogBorderWidth`,
/// `InfoBarBorderThickness` and `ExpanderHeaderBorderThickness` are 2 in
/// `HighContrast` (windows.md E9, W-45, *High contrast*).
const HIGH_CONTRAST_THICK_BORDER_WIDTH: f32 = 2.0;

/// The outline of the scroll bar's groove under high contrast:
/// `ScrollBarTrackBorderThemeThickness` is 1 in `HighContrast`, 0 else
/// (windows-rows.md W-123).
const HIGH_CONTRAST_SCROLLBAR_GROOVE_BORDER_WIDTH: f32 = 1.0;

/// The outline of a tree's row under high contrast:
/// `TreeViewItemBorderThemeThickness` is 1 in `HighContrast`, 0 else
/// (windows.md E152).
const HIGH_CONTRAST_TREE_BORDER_WIDTH: f32 = 1.0;

/// The slider's groove under high contrast: `SliderTrackThemeHeight` is 2 in
/// `HighContrast` (windows.md, *High contrast*).
// `slider.track` height under high contrast: windows.md's table "High contrast", slider track: 2 px
// high; `SliderTrackThemeHeight` 2, 4 else (Slider_themeresources.xaml at microsoft-ui-xaml
// 8463f45)
const HIGH_CONTRAST_SLIDER_TRACK_HEIGHT: f32 = 2.0;

/// The colour of `rgba`, 8-bit sRGB `0xRRGGBBAA`, each channel over 255 as
/// [`Color::from_srgb8`] takes it.
const fn srgb8(rgba: u32) -> Color {
    const SCALE: f32 = u8::MAX as f32;
    let [r, g, b, a] = rgba.to_be_bytes();
    Color::new(
        r as f32 / SCALE,
        g as f32 / SCALE,
        b as f32 / SCALE,
        a as f32 / SCALE,
    )
}

/// A shadow's layer in `color`, `down` below its part, right under it.
const fn shadow(down: f32, blur: f32, spread: f32, color: Color) -> ShadowLayer {
    ShadowLayer {
        offset_x: 0.0,
        offset_y: down,
        blur,
        spread,
        color,
        inset: false,
    }
}

// ---------------------------------------------------------------------------
// The builder
// ---------------------------------------------------------------------------

/// The contrast levels the preset defines (spec §1, "Axis values without
/// data"): `Normal` alone, as the module documentation says.
pub(crate) const CONTRAST_LEVELS: &[Contrast] = &[Contrast::Normal];

/// The least contrast ratio of the text on an explicit accent's fill in the
/// scheme's own `TextOnAccentFillColorPrimary` ([`text_on_accent`]): the
/// minimum of spec §11, item 5 (WCAG 2.2's for large text and user-interface
/// components, SC 1.4.3 and 1.4.11).
// No platform value: the crate's own least contrast, WCAG 2.2's 3:1.
const MIN_TEXT_ON_ACCENT_CONTRAST: f32 = 3.0;

/// The theme of `windows-11` for `ctx.scheme`, from the preset's constants
/// with the system's settings `inputs.system` laid over them, as the 0.7.2
/// reader writes them over the preset (spec §8, "The Windows part"; 0.7.2's
/// `windows::build_theme` and `apply_sys_colors`): each setting applies in
/// whichever scheme is resolved (spec §8, "Every reader"); the accent's
/// values of [`lay_accent_over`]; the fonts, the tooltip's `tooltip_font`,
/// else `status_bar_font`; the scroll bar's sizes and whether it overlays the
/// content, the border's width, the icons' small and large sizes, the
/// pointer's, a tooltip's and a submenu's times and distance, the caret's
/// times and the active title bar's colours; and, where `Contrast::High` is
/// resolved, the high-contrast mapping of
/// [`HighContrast`] in place of the accent's values; then the active palette
/// ([`lay_palette_over`]) and the explicit accent ([`lay_explicit_accent_over`]),
/// each over the layer below it (spec §6, resolution step 2).
pub(crate) fn resolve(ctx: &ThemeContext, inputs: &ResolveInputs<'_>) -> ResolvedTheme {
    let system = inputs.system;
    let (preset_colors, preset_border_opacity) = match ctx.scheme {
        Scheme::Light => (LIGHT, BORDER_OPACITY_LIGHT),
        Scheme::Dark => (DARK, BORDER_OPACITY_DARK),
    };
    let high_contrast = HighContrast::of(system, ctx);
    let mut hc = high_contrast.unwrap_or_default();
    let mut scheme_colors = preset_colors;
    let mut link_pressed = preset_colors.accent_fill;
    if let Some(system) = system {
        link_pressed = lay_accent_over(
            &mut scheme_colors,
            system,
            ctx.scheme,
            high_contrast.is_some(),
        );
    }
    hc.lay_over(&mut scheme_colors);
    hc.focused_outline = high_contrast.map(|_| scheme_colors.accent_fill);
    let explicit_accent = inputs.accent.is_some();
    if let Some(p) = inputs.palette {
        lay_palette_over(&mut scheme_colors, p, explicit_accent);
        if high_contrast.is_none() {
            lay_palette_layers_over(&mut scheme_colors, &preset_colors, p, explicit_accent);
        }
    }
    if let Some(accent) = inputs.accent {
        lay_explicit_accent_over(&mut scheme_colors, accent, ctx.scheme);
    }
    let c = &scheme_colors;
    let colors = roles(c, &hc, inputs.palette, explicit_accent);
    // A palette's link has no hovered or pressed colour of its own; under high contrast a link is
    // the window's text hovered and the highlight pressed (windows.md D34).
    let link_states = inputs.palette.is_none().then_some((
        hc.window_text.unwrap_or(c.link_hover),
        hc.highlight.unwrap_or(link_pressed),
    ));
    let text = colors.window.foreground.unwrap_or(c.window_foreground);
    let typography = typography(text, system, ctx.text_scale);
    let units = FontUnits {
        dpi: typography.font_dpi,
        text_scale: ctx.text_scale,
    };
    // With *Animation effects* off, which the reader gives as `Reduced`, every change between
    // states ends at once (windows.md E101): `Reduced` is `None`.
    let preference = match ctx.motion {
        MotionPreference::Reduced => MotionPreference::None,
        preference => preference,
    };
    // What moves with *Animation effects* off too, and stops where the application asks for none.
    let despite_effects_off = motion(ctx.motion, None);
    let motion = motion(preference, None);
    let layout = LayoutMetrics {
        widget_gap: Some(WIDGET_GAP),
        container_margin: Some(CONTAINER_MARGIN),
        window_margin: Some(WINDOW_MARGIN),
        section_gap: Some(SECTION_GAP),
        corner_radius: CORNER_RADIUS,
        corner_radius_lg: CORNER_RADIUS_LG,
        border_width: system
            .and_then(|s| s.border_width_px)
            .unwrap_or(BORDER_WIDTH),
        border_opacity: if hc.window_text.is_some() {
            HIGH_CONTRAST_BORDER_OPACITY
        } else {
            preset_border_opacity
        },
        shadow_enabled: SHADOW_ENABLED,
        scroll_edge_fade: Some(SCROLL_EDGE_FADE),
        scroll_chaining: Some(SCROLL_CHAINING),
        overscroll: Some(OVERSCROLL),
        cursor_size_px: Some(CURSOR_SIZE),
        cursor_theme: None,
        popup_placement: None,
        // `layout.context_menu_dismissal`: windows-rows.md W-148
        context_menu_dismissal: Some(ContextMenuDismissal::LeftPressConsumed),
        overlay_dialog_placement: None,
        raster_rule: None,
    };
    let fonts = SystemFonts::of(system);
    let menu_hover_ms = system
        .and_then(|s| s.menu_hover_open_ms)
        .or(Some(MENU_HOVER_MS));
    let direction = ctx.direction;
    let mut theme = ResolvedTheme {
        name: Arc::from(Preset::Windows11.display_name()),
        preset: Preset::Windows11,
        context: ctx.clone(),
        icons: IconThemeSpec {
            set: ICON_SET,
            theme: Some(Arc::from(ICON_THEME)),
            // 0.7.2's `Resolved::icon_theme_explicit`: the TOML states the theme
            // (`src/model/resolved.rs`).
            theme_explicit: true,
            // The sizes the system states, each in place of the preset's (Windows:
            // `SM_CXSMICON` and `SM_CXICON`, 0.7.2's `defaults.icon_sizes.small` and
            // `large`), in every scheme.
            sizes: {
                let os = system.and_then(|s| s.icon_sizes);
                let size = |pick: fn(&IconSizes) -> Option<f32>, preset| {
                    Some(os.as_ref().and_then(pick).unwrap_or(preset))
                };
                IconSizes::new(
                    size(|s| s.toolbar, ICON_TOOLBAR),
                    size(|s| s.small, ICON_SMALL),
                    size(|s| s.large, ICON_LARGE),
                    // WinUI has no size of its own for either (windows.md D29).
                    os.as_ref().and_then(|s| s.dialog),
                    os.as_ref().and_then(|s| s.panel),
                )
            },
            follows_scheme: None,
        },
        timings: UiTimings {
            tooltip_show_ms: system
                .and_then(|s| s.tooltip_show_ms)
                .or(Some(TOOLTIP_SHOW_MS)),
            tooltip_hide_ms: None,
            tooltip_hide_per_char: None,
            tooltip_reshow_ms: Some(TOOLTIP_RESHOW_MS),
            // `s_lastToolTipOpenedTime`, set as a tooltip closes (windows.md W-17)
            tooltip_reshow_from: Some(TooltipReshowFrom::Closed),
            tooltip_reshow_delay_ms: system
                .and_then(|s| s.tooltip_reshow_delay_ms)
                .or(Some(TOOLTIP_RESHOW_DELAY_MS)),
            tooltip_linger_ms: Some(TOOLTIP_LINGER_MS),
            menu_linger_ms: None,
            double_click_ms: system
                .and_then(|s| s.double_click_ms)
                .or(Some(DOUBLE_CLICK_MS)),
            drag_threshold_px: system
                .and_then(|s| s.drag_threshold_px)
                .or(Some(DRAG_THRESHOLD)),
            drag_rule: Some(DRAG_RULE),
            double_click_distance_px: system
                .and_then(|s| s.double_click_distance_px)
                .or(Some(DOUBLE_CLICK_DISTANCE)),
            scrollbar_auto_hide_ms: Some(SCROLLBAR_AUTO_HIDE_MS),
            menu_hover_open_ms: menu_hover_ms,
            // WinUI waits MenuShowDelay before it closes one too (windows.md W-5)
            menu_hover_close_ms: menu_hover_ms,
            key_repeat_delay_ms: None,
            key_repeat_interval_ms: None,
            spin_repeat_delay_ms: Some(SPIN_REPEAT_DELAY_MS),
            spin_repeat_interval_ms: Some(SPIN_REPEAT_INTERVAL_MS),
            row_reveal_extra_ms: None,
            long_press_clicks: None,
            tab_slide: None,
        },
        motion_tokens: motion_tokens(
            MotionTokens {
                fast: Some(MOTION_FAST),
                standard: Some(MOTION_STANDARD),
                emphasized: None,
                spring_spatial: None,
                spring_effects: None,
                theme_change: None,
            },
            motion,
        ),
        // 0.7.2's `defaults.focus_ring_*`: a ring, the Button's; 0.7.2 has no colour for its inner
        // ring (platform-facts.md (§2.1.5), `focus_ring_offset`), 0.8.0 states it.
        focus_ring: focus_ring(c, &colors, FOCUS_RING_OFFSET),
        caret: CaretSpec {
            width: Some(CARET_WIDTH),
            blink_on_ms: system
                .and_then(|s| s.caret_blink_on_ms)
                .or(Some(CARET_BLINK_ON_MS)),
            blink_off_ms: system
                .and_then(|s| s.caret_blink_off_ms)
                .or(Some(CARET_BLINK_OFF_MS)),
            // the time-out the system's blink gives, none where the caret does not blink
            blink_timeout_ms: match system {
                Some(s) if s.caret_blink_off_ms.is_some() => s.caret_blink_timeout_ms,
                _ => Some(CARET_BLINK_TIMEOUT_MS),
            },
            fade_ms: None,
            shape: Some(CARET_SHAPE),
            shown_in_read_only: None,
            direction_mark: None,
        },
        elevations: Arc::from([]),
        marks: marks(),
        unstated: Unstated::default(),
        button: button(
            c,
            &hc,
            &colors,
            inputs.palette,
            &typography,
            &layout,
            motion,
        ),
        checkbox: checkbox(c, &hc, &colors, &typography, &layout, motion),
        radio: radio(c, &hc, &colors, &typography, &layout, motion),
        scrollbar: ScrollbarWidget {
            // `scrollbar.hide_transition`: windows-rows.md W-99 (measured): with *Animation
            // effects* off the bar fades as with them on, so `Reduced` keeps it; an application's
            // own `None` takes it away
            hide_transition: Some(transition(SCROLLBAR_HIDES, despite_effects_off)),
            ..scrollbar(
                c,
                &hc,
                system
                    .and_then(|s| s.scrollbar_width_px)
                    .unwrap_or(SCROLLBAR_GROOVE_WIDTH),
                system
                    .and_then(|s| s.scrollbar_min_thumb_length_px)
                    .unwrap_or(SCROLLBAR_MIN_THUMB_LENGTH),
                system
                    .and_then(|s| s.overlay_scrollbars)
                    .unwrap_or(SCROLLBAR_OVERLAY),
                motion,
                direction,
            )
        },
        list: list(c, &hc, &colors, &typography, &layout, direction),
        tree: tree(c, &hc, &typography, direction),
        tab: tab(c, &hc, &colors, &typography, units, direction),
        menu: menu(c, &hc, &typography, units, &layout, motion, fonts.menu),
        menu_bar: menu_bar(c, &hc, &colors, &typography, &layout),
        sidebar: sidebar(c, &hc, &colors, &typography, &layout, direction),
        toolbar: toolbar(
            c,
            &hc,
            &colors,
            &typography,
            units,
            &layout,
            direction,
            motion,
        ),
        status_bar: status_bar(&colors, &typography, units, fonts.status_bar),
        tooltip: tooltip(
            c,
            &hc,
            &colors,
            &layout,
            motion,
            tooltip_text(&colors, &typography, units, fonts.tooltip),
        ),
        window: window(
            c,
            &colors,
            laid_over(
                sized(
                    label(&typography.body, None),
                    FontSize::Pt(WINDOW_TITLE_SIZE_PT),
                    units,
                ),
                fonts.title_bar,
                units,
            ),
            &layout,
            ctx.window_active,
            system
                .filter(|_| inputs.palette.is_none())
                .and_then(|s| s.colors_for(ctx.scheme, ctx.contrast))
                .and_then(|colors| colors.surfaces.as_ref())
                .and_then(|surfaces| surfaces.title_bar),
        ),
        input: input(
            c,
            &hc,
            &colors,
            inputs.palette,
            &typography,
            &layout,
            physical_edges(
                Edges::new(
                    INPUT_PADDING_TOP,
                    INPUT_PADDING_RIGHT,
                    INPUT_PADDING_BOTTOM,
                    INPUT_PADDING_LEFT,
                ),
                direction,
            ),
            Some(INPUT_MIN_HEIGHT),
        ),
        text_area: input(
            c,
            &hc,
            &colors,
            inputs.palette,
            &typography,
            &layout,
            physical_edges(
                Edges::new(
                    TEXT_AREA_PADDING_TOP,
                    TEXT_AREA_PADDING_RIGHT,
                    TEXT_AREA_PADDING_BOTTOM,
                    TEXT_AREA_PADDING_LEFT,
                ),
                direction,
            ),
            None,
        ),
        link: link(c, &colors, &typography, link_states),
        slider: slider(c, &hc, &colors, motion),
        progress_bar: progress_bar(c, &hc, &colors, motion),
        splitter: splitter(c, &hc, &colors),
        separator: separator(c, &layout),
        spinner: spinner(c),
        popover: popover(c, &hc, &colors, &typography, &layout, motion),
        switch: switch(c, &hc, &colors, &typography, motion),
        dialog: dialog(c, &hc, &colors, &typography, units, &layout, motion),
        combo_box: combo_box(
            c,
            &hc,
            &colors,
            inputs.palette,
            &typography,
            &layout,
            direction,
            motion,
        ),
        segmented_control: segmented_control(c, &hc, &typography, &layout, direction, motion),
        card: card(c, &hc, &colors, inputs.palette),
        expander: expander(c, &hc, &colors, &typography, &layout, direction),
        group_box: group_box(&typography),
        message: message(c, &hc, &colors, &typography, &layout, direction),
        // WinUI and the Toolkit read have no tag (windows.md E96).
        tag: TagWidget::unstated(WidgetOrigin::Native),
        badge: badge(c, &colors, &typography, units),
        breadcrumb: breadcrumb(c, &hc, &typography, &layout),
        calendar: calendar(c, &hc, inputs.palette, &typography, &layout, motion),
        // Backlog 5481: not read for this platform yet.
        rich_text: RichTextWidget::unstated(WidgetOrigin::Native),
        custom_colors: BTreeMap::new(),
        custom_metrics: BTreeMap::new(),
        colors,
        typography,
        layout,
    };
    if let Some(plated) = Plated::of(&hc, &theme.colors) {
        plated.lay_over(&mut theme);
    }
    theme
}

/// What WinUI draws a text in under a contrast theme, whatever its brush is:
/// the window's text colour, disabled the grey text, on a plate of the
/// window's colour behind it, at rest, hovered, pressed, chosen and disabled
/// alike (windows-rows.md W-154; windows.md E156; `GetAlternativeForegroundBrush`
/// of D2DTextDrawingContext.cpp and `RenderBackplateIfRequired` of
/// TextBlock.cpp at microsoft-ui-xaml 8463f45, which draws a disabled text's
/// plate too).
struct Plated {
    /// The window's text colour.
    text: Color,
    /// The grey text.
    disabled: Color,
    /// The window's colour.
    plate: Color,
}

impl Plated {
    /// The colours where the system states the window's two for a contrast
    /// theme, a palette's in their place; else the texts keep their brushes'
    /// and have no plate.
    fn of(hc: &HighContrast, colors: &ColorRoles) -> Option<Self> {
        hc.window.zip(hc.window_text)?;
        Some(Self {
            text: colors.window.foreground?,
            disabled: colors.disabled_text,
            plate: colors.window.background?,
        })
    }

    /// Lays the colours and the plate over every text the preset states and
    /// every stated icon that is a glyph of the font, each in all its states.
    /// The preset states no look of a rich text, a tag's label, a field's step
    /// arrows, a list's sort arrow and its rows' icons, a menu's scroll arrows
    /// and a tool bar's extension arrow: what stands in for it has no plate.
    ///
    /// Not over what WinUI draws in its brush: a tab's text, icon, close and
    /// scroll buttons, whose template turns the plate off (TabView.xaml), and
    /// the check box's mark and the arrows of a combo box and an expander,
    /// which are animated pictures (`AnimatedIcon`; W-154). Nor over the
    /// window's title, which the system draws. A link's text stays the
    /// hotlight's in every state but the disabled
    /// (`GetSystemColorHotlightBrush`, read and not seen).
    ///
    /// The two glyphs of a message's icon, one over the other, are two texts
    /// of one size at one place in a template that turns no plate off
    /// (InfoBar.xaml, read and not seen), so the symbol's plate hides the disc
    /// under it.
    fn lay_over(&self, theme: &mut ResolvedTheme) {
        let link = theme.colors.link;
        self.text(&mut theme.button.label);
        self.icon(&mut theme.button.icon);
        self.text(&mut theme.checkbox.label);
        self.text(&mut theme.radio.label);
        self.text(&mut theme.switch.label);
        self.text(&mut theme.input.text);
        self.text(&mut theme.input.placeholder);
        self.text(&mut theme.input.helper_text);
        self.text(&mut theme.text_area.text);
        self.text(&mut theme.text_area.placeholder);
        self.text(&mut theme.text_area.helper_text);
        self.text(&mut theme.combo_box.label);
        self.text(&mut theme.combo_box.placeholder);
        self.text(&mut theme.combo_box.item_label);
        self.text(&mut theme.segmented_control.label);
        self.text(&mut theme.list.item_label);
        self.text(&mut theme.list.header_label);
        self.text(&mut theme.tree.item_label);
        self.icon(&mut theme.tree.arrow);
        self.text(&mut theme.sidebar.item_label);
        self.icon(&mut theme.sidebar.item_icon);
        self.text(&mut theme.sidebar.section_header);
        self.text(&mut theme.menu.item_label);
        self.text(&mut theme.menu.shortcut);
        self.icon(&mut theme.menu.icon);
        self.icon(&mut theme.menu.check);
        self.icon(&mut theme.menu.submenu_arrow);
        self.style(&mut theme.menu.section_label);
        self.text(&mut theme.menu_bar.item_label);
        self.text(&mut theme.toolbar.button_label);
        self.icon(&mut theme.toolbar.button_icon);
        self.text(&mut theme.breadcrumb.item_label);
        self.text(&mut theme.expander.header_label);
        self.text(&mut theme.group_box.title);
        self.text(&mut theme.message.label);
        self.icon(&mut theme.message.icon);
        self.icon(&mut theme.message.symbol);
        self.text(&mut theme.badge.label);
        self.style(&mut theme.calendar.title);
        self.style(&mut theme.calendar.weekday_label);
        self.text(&mut theme.calendar.day_label);
        self.style(&mut theme.dialog.title);
        self.style(&mut theme.dialog.body);
        self.style(&mut theme.popover.text);
        self.style(&mut theme.tooltip.text);
        self.style(&mut theme.status_bar.label);
        self.text_in(&mut theme.link.label, link);
    }

    /// A text's.
    fn text<M: Clone + Default>(&self, label: &mut RuleSet<TextStyle, TextProp, M>) {
        self.text_in(label, self.text);
    }

    /// A text's, in `color` where it is not disabled.
    fn text_in<M: Clone + Default>(
        &self,
        label: &mut RuleSet<TextStyle, TextProp, M>,
        color: Color,
    ) {
        label.append([
            (
                RuleSelector::on(WidgetState::NONE),
                vec![TextProp::Color(color), TextProp::Plate(Some(self.plate))],
            ),
            (
                RuleSelector::on(WidgetState::DISABLED),
                vec![TextProp::Color(self.disabled)],
            ),
        ]);
    }

    /// An icon's.
    fn icon<M: Clone + Default>(&self, icon: &mut RuleSet<IconStyle, IconProp, M>) {
        icon.append([
            (
                RuleSelector::on(WidgetState::NONE),
                vec![
                    IconProp::Color(self.text),
                    IconProp::Plate(Some(self.plate)),
                ],
            ),
            (
                RuleSelector::on(WidgetState::DISABLED),
                vec![IconProp::Color(self.disabled)],
            ),
        ]);
    }

    /// A text's that has no states.
    fn style(&self, text: &mut TextStyle) {
        text.apply(&TextProp::Color(self.text));
        text.apply(&TextProp::Plate(Some(self.plate)));
    }
}

/// The system colours WinUI 3's `HighContrast` theme dictionary draws with,
/// as the system's settings state them for the resolved scheme at
/// `Contrast::High` (spec §8, "The Windows part", *High contrast*): the
/// window's (`COLOR_WINDOW`, `COLOR_WINDOWTEXT`), the button's
/// (`COLOR_BTNFACE`, `COLOR_BTNTEXT`) and the selection's
/// (`COLOR_HIGHLIGHT`, `COLOR_HIGHLIGHTTEXT`) colours, the link
/// (`COLOR_HOTLIGHT`) and the disabled text (`COLOR_GRAYTEXT`), each `None`
/// where not stated: that key keeps what it has without high contrast.
///
/// Each field a widget draws takes the system colour the dictionary gives its
/// brush, as 0.7.2's `windows::apply_sys_colors` writes it (each key's
/// brush cited there, microsoft-ui-xaml 8463f45): `COLOR_WINDOW` the
/// window's, the view's, the menu's, the tooltip's and the title bar's
/// backgrounds and the progress bar's groove; `COLOR_WINDOWTEXT` the text,
/// the muted text, the focus ring, the border (at an opacity of 1,
/// [`HIGH_CONTRAST_BORDER_OPACITY`]), the placeholder, the tooltip's text and
/// the progress bar's outline (1 px wide,
/// [`HIGH_CONTRAST_PROGRESS_BAR_BORDER_WIDTH`]); `COLOR_BTNFACE` the push
/// button's, the text field's and the segmented control's fills and the
/// hovered on switch; `COLOR_BTNTEXT` the push button's, the text field's,
/// the menu's, the title's and the segmented control's text, the push
/// button's, the text field's and the combo box's outline and a checked
/// hovered button's fill and outline; `COLOR_HIGHLIGHT` the selection, the
/// accent and every accent fill, the list's selected row, the segmented
/// control's outline and selected segment, the focused text field's outline,
/// the primary button's outline, the hovered push button's, text field's
/// and combo box's outline, the pressed combo box's and a checked toolbar
/// button's, and the status fills; `COLOR_HIGHLIGHTTEXT` the text on them, the hovered unchecked
/// box and circle, the hovered and pressed push button's fill, its pressed
/// outline and a checked button's outline; `COLOR_HOTLIGHT` the link;
/// `COLOR_GRAYTEXT` the disabled text, the inactive title, the disabled push
/// button's, primary button's, checked button's and combo box's outline and a
/// disabled checked or mixed box's fill and outline, a disabled checked
/// circle's outline and its dot; `COLOR_WINDOW` also a disabled checked or
/// mixed box's mark and a disabled checked circle's fill ([`checkbox`],
/// [`radio`]). The list's and the menus' items, the side bar, the switch, the
/// slider, the scroll bar, the tabs, the expander, the combo box's list, the
/// link and the tool bar's buttons follow the table of windows.md, D33 and
/// D34, cell by cell. The texts' and the glyphs' colours among them are their
/// brushes': where the system states both colours of the window, WinUI draws
/// them in the window's text colour on a plate instead ([`Plated`]).
#[derive(Clone, Copy, Default)]
struct HighContrast {
    /// `COLOR_WINDOW`.
    window: Option<Color>,
    /// `COLOR_WINDOWTEXT`.
    window_text: Option<Color>,
    /// `COLOR_BTNFACE`.
    button_face: Option<Color>,
    /// `COLOR_BTNTEXT`.
    button_text: Option<Color>,
    /// `COLOR_HIGHLIGHT`.
    highlight: Option<Color>,
    /// `COLOR_HIGHLIGHTTEXT`.
    highlight_text: Option<Color>,
    /// `COLOR_HOTLIGHT`.
    hotlight: Option<Color>,
    /// `COLOR_GRAYTEXT`.
    gray_text: Option<Color>,
    /// The focused text field's outline: under high contrast the accent's
    /// fill as the mapping leaves it, which a palette's or an explicit
    /// accent does not replace (the accent's fill is that outline outside
    /// high contrast alone, spec §6, step 2).
    focused_outline: Option<Color>,
}

impl HighContrast {
    /// The high-contrast colours of `system` for `ctx`: `None` unless
    /// `Contrast::High` is resolved, which the preset defines only through
    /// the system's colours for it ([`CONTRAST_LEVELS`]; spec §6, resolution
    /// step 1), and the system states colours for the scheme at that level.
    fn of(system: Option<&SystemOverrides>, ctx: &ThemeContext) -> Option<Self> {
        if ctx.contrast != Contrast::High {
            return None;
        }
        let colors = system?.colors_for(ctx.scheme, Contrast::High)?;
        let surfaces = colors.surfaces.as_ref();
        let window = surfaces.and_then(|s| s.window);
        let button = surfaces.and_then(|s| s.button);
        Some(Self {
            window: window.and_then(|s| s.background),
            window_text: window.and_then(|s| s.foreground),
            button_face: button.and_then(|s| s.background),
            button_text: button.and_then(|s| s.foreground),
            highlight: colors.selection.and_then(|s| s.background),
            highlight_text: colors.selection.and_then(|s| s.foreground),
            hotlight: colors.link,
            gray_text: colors.disabled_text,
            focused_outline: None,
        })
    }

    /// Whether high contrast is active: any colour is set, as
    /// [`focused_outline`](Self::focused_outline) is wherever
    /// `Contrast::High` is resolved ([`resolve`]). Its outlines are uniform
    /// (the module documentation).
    fn active(&self) -> bool {
        let Self {
            window,
            window_text,
            button_face,
            button_text,
            highlight,
            highlight_text,
            hotlight,
            gray_text,
            focused_outline,
        } = self;
        [
            window,
            window_text,
            button_face,
            button_text,
            highlight,
            highlight_text,
            hotlight,
            gray_text,
            focused_outline,
        ]
        .iter()
        .any(|color| color.is_some())
    }

    /// Lay the colours over each of `c`'s fields whose every key takes the
    /// same system colour: the window's background, text, muted and fainter
    /// text and border (`COLOR_WINDOW` and `COLOR_WINDOWTEXT`;
    /// windows-rows.md W-106); the view's background, the menu's and the focus
    /// visual's inner ring (`COLOR_WINDOW`: `FocusStrokeColorInnerBrush` =
    /// `SystemColorWindowColor`, Common_themeresources_any.xaml:473 at
    /// microsoft-ui-xaml 8463f45); the accent, the accent's fill and the segmented
    /// control's outline (`COLOR_HIGHLIGHT`); the selection's text and the
    /// hovered unchecked box and circle (`COLOR_HIGHLIGHTTEXT`:
    /// `CheckBoxCheckBackgroundFillUncheckedPointerOver`,
    /// `RadioButtonOuterEllipseFillPointerOver` =
    /// `SystemColorHighlightTextColorBrush`, CheckBox_themeresources.xaml:142,
    /// RadioButton_themeresources.xaml:81 at microsoft-ui-xaml 8463f45); the
    /// focus ring (`COLOR_WINDOWTEXT`); the four status fills
    /// (`COLOR_HIGHLIGHT`: the InfoBar's icon, windows-rows.md W-108); the
    /// link (`COLOR_HOTLIGHT`); the inactive title
    /// and every disabled text,
    /// the disabled slider's and scroll bar's fill (`COLOR_GRAYTEXT`); the
    /// slider's groove and handle, the scroll bar's handle and the title
    /// (`COLOR_BTNTEXT`); the focused text field's and the calendar's fill
    /// (`COLOR_BTNFACE`); the tooltip's, the dialog's and the messages'
    /// fills (`COLOR_WINDOW`); the flyouts', the dialog's and the separators'
    /// lines (`COLOR_WINDOWTEXT`) (windows.md, *High contrast*; the
    /// `HighContrast` dictionaries at microsoft-ui-xaml 2.7.2). A
    /// field whose keys take different colours, or some none, the widgets
    /// and [`roles`] pick key by key.
    fn lay_over(&self, c: &mut SchemeColors) {
        let lay = |field: &mut Color, color: Option<Color>| {
            if let Some(color) = color {
                *field = color;
            }
        };
        lay(&mut c.window_background, self.window);
        lay(&mut c.window_foreground, self.window_text);
        lay(&mut c.window_foreground_muted, self.window_text);
        lay(&mut c.text_tertiary, self.window_text);
        lay(&mut c.description_text, self.window_text);
        lay(&mut c.window_border, self.window_text);
        lay(&mut c.view_background, self.window);
        lay(&mut c.menu_background, self.window);
        lay(&mut c.focus_ring_inner, self.window);
        lay(&mut c.accent, self.highlight);
        lay(&mut c.accent_fill, self.highlight);
        lay(&mut c.control_stroke, self.highlight);
        lay(&mut c.selection_foreground, self.highlight_text);
        lay(&mut c.alt_fill_tertiary, self.highlight_text);
        lay(&mut c.focus_ring, self.window_text);
        lay(&mut c.error, self.highlight);
        lay(&mut c.warning, self.highlight);
        lay(&mut c.success, self.highlight);
        lay(&mut c.info, self.highlight);
        lay(&mut c.link, self.hotlight);
        lay(&mut c.inactive_title, self.gray_text);
        lay(&mut c.disabled_text, self.gray_text);
        lay(&mut c.list_disabled_text, self.gray_text);
        lay(&mut c.input_disabled_text, self.gray_text);
        lay(&mut c.link_disabled, self.gray_text);
        lay(&mut c.strong_fill_disabled, self.gray_text);
        lay(&mut c.strong_stroke_disabled, self.gray_text);
        lay(&mut c.strong_fill, self.button_text);
        lay(&mut c.slider_thumb, self.button_text);
        lay(&mut c.title, self.button_text);
        lay(&mut c.input_active_fill, self.button_face);
        lay(&mut c.acrylic_fill, self.window);
        lay(&mut c.dialog_fill, self.window);
        lay(&mut c.error_background, self.window);
        lay(&mut c.warning_background, self.window);
        lay(&mut c.success_background, self.window);
        lay(&mut c.info_background, self.window);
        lay(&mut c.flyout_stroke, self.window_text);
        lay(&mut c.surface_stroke, self.window_text);
        lay(&mut c.divider_stroke, self.window_text);
    }
}

/// Lay the system's accent settings over `c` for `scheme`, as 0.7.2's
/// `windows::build_theme` writes them (spec §8, "The Windows part",
/// *Derived by the `windows-11` builder*; the WinUI resources cited there):
/// the accent (`UIColorType::Accent`); the accent's fill
/// (`AccentFillColorDefault`), `AccentLight2` in dark and `AccentDark1` in
/// light, the accent where that shade is not stated; the link
/// (`AccentTextFillColorPrimary`), `AccentLight3` in dark and `AccentDark2`
/// in light; the informational fill (`SystemFillColorAttention`),
/// `AccentLight2` in dark and the accent in light; and, outside high
/// contrast, the link's hovered colour, `AccentLight3` in dark and
/// `AccentDark3` in light. A value whose setting is not stated keeps `c`'s.
/// Returns the link's pressed colour: outside high contrast `AccentLight2` in
/// dark and `AccentDark1` in light, where stated; else the preset's (`c`'s
/// accent fill before the accent is laid over it, the key's value in
/// `windows-11.toml`).
fn lay_accent_over(
    c: &mut SchemeColors,
    system: &SystemOverrides,
    scheme: Scheme,
    high_contrast: bool,
) -> Color {
    let preset_pressed = c.accent_fill;
    let accent = system.accent;
    let ramp = system.windows_accent_ramp;
    let [_, light2, light3] = ramp.map_or([None; 3], |r| r.light);
    let [dark1, dark2, dark3] = ramp.map_or([None; 3], |r| r.dark);
    let dark = scheme == Scheme::Dark;
    let pick = |in_dark: Option<Color>, in_light: Option<Color>| {
        if dark { in_dark } else { in_light }
    };
    if let Some(accent) = accent {
        c.accent = accent;
    }
    if let Some(fill) = pick(light2, dark1).or(accent) {
        c.accent_fill = fill;
    }
    if let Some(link) = pick(light3, dark2) {
        c.link = link;
    }
    if let Some(info) = pick(light2, accent) {
        c.info = info;
    }
    if high_contrast {
        return preset_pressed;
    }
    if let Some(hover) = pick(light3, dark3) {
        c.link_hover = hover;
    }
    pick(light2, dark1).unwrap_or(preset_pressed)
}

/// Lay the palette `p` over `c`: each slot whose WinUI colour has its name
/// replaces that colour, as the module documentation lists, and the accent's
/// slots are written as given ([`lay_explicit_accent_over`]'s roles), unless
/// an explicit accent (`explicit_accent`) replaces them; the slots that state
/// only their roles are read by [`roles`] and the widgets.
fn lay_palette_over(c: &mut SchemeColors, p: &Palette, explicit_accent: bool) {
    c.window_background = p.window_bg;
    c.view_background = p.view_bg;
    c.sidebar_background = p.sidebar_bg;
    c.window_foreground = p.foreground;
    c.window_foreground_muted = p.foreground_muted;
    c.description_text = p.foreground_muted;
    c.text_tertiary = p.foreground_muted;
    c.arrow_focused_pressed = p.foreground_muted;
    c.window_border = p.border;
    c.elevation_stroke = p.border;
    c.elevation_edge = p.border;
    c.text_elevation_edge = p.border;
    c.flyout_stroke = p.border;
    c.surface_stroke = p.border;
    c.divider_stroke = p.divider;
    c.title = p.foreground;
    c.link = p.link;
    c.error = p.error;
    c.warning = p.warning;
    c.success = p.success;
    if explicit_accent {
        return;
    }
    c.accent = p.accent;
    c.accent_fill = p.accent;
    c.accent_foreground = p.accent_fg;
    c.info = p.info;
    c.selection_foreground = p.selection_fg;
}

/// Lay the palette `p` over `c`'s grounds, layers and fainter texts that no
/// slot names: the flyouts' and the selected and the pressed tab's ground on
/// `surface_bg`, the focused text field's and the calendar's on `view_bg`, the
/// title of an inactive window in `foreground_muted`, the neutral fills and
/// strokes by one rule ([`in_palette`]), the text on a pressed accent fill in
/// `accent_fg` unless an explicit accent (`explicit_accent`) replaces it, each
/// at WinUI's alpha; the message's error, warning and success grounds are the
/// palette's window, tinted as WinUI's ([`tint`]). `own` are the preset's
/// constants of the scheme. Under high contrast they stay the system's.
fn lay_palette_layers_over(
    c: &mut SchemeColors,
    own: &SchemeColors,
    p: &Palette,
    explicit_accent: bool,
) {
    c.acrylic_fill = p.surface_bg;
    c.menu_background = p.surface_bg;
    c.tab_selected = p.surface_bg;
    c.input_active_fill = p.view_bg.mul_alpha(c.input_active_fill.a);
    c.inactive_title = p.foreground_muted;
    for neutral in [
        &mut c.control_fill,
        &mut c.control_fill_hover,
        &mut c.control_fill_pressed,
        &mut c.control_fill_disabled,
        &mut c.control_alt_fill,
        &mut c.control_stroke,
        &mut c.strong_stroke,
        &mut c.strong_stroke_disabled,
        &mut c.strong_fill,
        &mut c.strong_fill_disabled,
        &mut c.subtle_fill,
        &mut c.subtle_fill_pressed,
        &mut c.alt_fill_tertiary,
        &mut c.alt_fill_quarternary,
        &mut c.tab_hover,
        &mut c.tab_pressed,
        &mut c.slider_thumb,
        &mut c.info_background,
        &mut c.card_fill_secondary,
    ] {
        *neutral = in_palette(*neutral, own, p);
    }
    let window = own.window_background;
    for (ground, own_ground, own_status, status) in [
        (
            &mut c.error_background,
            own.error_background,
            own.error,
            p.error,
        ),
        (
            &mut c.warning_background,
            own.warning_background,
            own.warning,
            p.warning,
        ),
        (
            &mut c.success_background,
            own.success_background,
            own.success,
            p.success,
        ),
    ] {
        *ground = p
            .window_bg
            .mix_srgb(status, tint(window, own_ground, own_status));
    }
    if !explicit_accent {
        c.accent_text_secondary = p.accent_fg.mul_alpha(c.accent_text_secondary.a);
    }
}

/// A neutral fill or stroke of WinUI in the colours of the palette `p`, at
/// its own alpha. Where it takes the ground towards the scheme's text (`own`'s
/// `window_foreground`), black in light and white in dark, it is `foreground`;
/// where it takes it the other way, `surface_bg`.
fn in_palette(neutral: Color, own: &SchemeColors, p: &Palette) -> Color {
    let dark = |color: Color| color.r < 0.5;
    if dark(neutral) == dark(own.window_foreground) {
        p.foreground.mul_alpha(neutral.a)
    } else {
        p.surface_bg.mul_alpha(neutral.a)
    }
}

/// How far WinUI tints its `window` with a kind's colour `status` for the
/// message's `ground`: the part of the way from the one to the other at which
/// the line between them passes the ground the closest, in gamma-encoded sRGB.
/// It is worked out from WinUI's own colours, no value of it is set here.
fn tint(window: Color, ground: Color, status: Color) -> f32 {
    let from_window = |to: Color| [to.r - window.r, to.g - window.g, to.b - window.b];
    let way = from_window(status);
    let along = |to: [f32; 3]| -> f32 { to.into_iter().zip(way).map(|(a, b)| a * b).sum() };
    along(from_window(ground)) / along(way)
}

/// Lay the explicit accent `accent` over `c` for `scheme`, as given (spec
/// §6, step 2): the accent, the accent's fill and the informational fill,
/// whatever the system's shades; the text on the accent's fill
/// [`text_on_accent`].
fn lay_explicit_accent_over(c: &mut SchemeColors, accent: Color, scheme: Scheme) {
    c.accent = accent;
    c.accent_fill = accent;
    c.info = accent;
    c.accent_foreground = text_on_accent(accent, scheme);
}

/// The text on the fill `accent` in `scheme`: the scheme's
/// `TextOnAccentFillColorPrimary` (the preset's `accent_foreground`,
/// platform-facts.md (§2.21)) where its contrast ratio on `accent` is at
/// least [`MIN_TEXT_ON_ACCENT_CONTRAST`], else the other scheme's.
fn text_on_accent(accent: Color, scheme: Scheme) -> Color {
    let (own, other) = match scheme {
        Scheme::Light => (LIGHT.accent_foreground, DARK.accent_foreground),
        Scheme::Dark => (DARK.accent_foreground, LIGHT.accent_foreground),
    };
    if own.contrast_ratio(accent) >= MIN_TEXT_ON_ACCENT_CONTRAST {
        own
    } else {
        other
    }
}

/// The system's fonts the widgets take: the menu's (`menu_font`), the
/// title's (`title_bar_font`), the status bar's (`status_bar_font`) and the
/// tooltip's (`tooltip_font`, else `status_bar_font`: `lfStatusFont` is "the
/// font used in status bars and tooltips", `NONCLIENTMETRICSW`, as 0.7.2's
/// reader copies it).
#[derive(Clone, Copy, Default)]
struct SystemFonts<'a> {
    /// The menu's.
    menu: Option<&'a OsFont>,
    /// The window title's.
    title_bar: Option<&'a OsFont>,
    /// The status bar's.
    status_bar: Option<&'a OsFont>,
    /// The tooltip's.
    tooltip: Option<&'a OsFont>,
}

impl<'a> SystemFonts<'a> {
    /// The fonts `system` states.
    fn of(system: Option<&'a SystemOverrides>) -> Self {
        let Some(s) = system else {
            return Self::default();
        };
        Self {
            menu: s.menu_font.as_ref(),
            title_bar: s.title_bar_font.as_ref(),
            status_bar: s.status_bar_font.as_ref(),
            tooltip: s.tooltip_font.as_ref().or(s.status_bar_font.as_ref()),
        }
    }
}

/// `base` with the system's font `os` laid over it, where given: each of
/// its family, size, weight and style that `os` states replaces `base`'s,
/// as 0.7.2 merges a reader's font over the preset's (`Theme::merge`), and the
/// text stands on the baseline of the face it then has ([`on_its_baseline`]).
fn laid_over(base: TextStyle, os: Option<&OsFont>, units: FontUnits) -> TextStyle {
    let mut font = base;
    let Some(os) = os else {
        return font;
    };
    if let Some(family) = &os.family {
        font.family = family.clone();
    }
    if let Some(size) = os.size {
        font.size_px = font_px(size, units);
        font.defined_size = Some(size);
    }
    if let Some(weight) = os.weight {
        font.weight = weight;
    }
    if let Some(style) = os.style {
        font.style = style;
    }
    let family = font.family.clone();
    on_its_baseline(font, &family)
}

/// The marks: the check box's check, its mixed bar and the arrow of a
/// drop-down field and an expander. A menu's check and a submenu's arrow are
/// other glyphs, which the menu states ([`MENU_CHECK_MARK_LINE`],
/// [`MENU_ARROW_MARK_LINE`]).
fn marks() -> Marks {
    Marks {
        check: Some(mark_line(CHECK_MARK_LINE)),
        mixed: Some(MarkShape::Boxes {
            boxes: Arc::from([MIXED_MARK_BOX]),
            corner_radius: MIXED_MARK_CORNER_RADIUS,
        }),
        arrow: Some(mark_line(ARROW_MARK_LINE)),
    }
}

/// A mark of one line through `points`, its ends and its corner round.
fn mark_line(points: [[f32; 2]; 3]) -> MarkShape {
    let points: Arc<[[f32; 2]]> = Arc::from(points);
    MarkShape::Lines {
        lines: Arc::from([points]),
        round: true,
    }
}

/// The colour roles of one scheme from its colours `c`. The window's surface
/// is WinUI's window colours, the view's its card background
/// (`defaults.surface_color`), the tooltip's the tooltip's own colours; the
/// selection is the accent, lettered in the selection's text (0.7.2:
/// `selection_background` is `defaults.accent_color` where unstated,
/// `selection_inactive_background` and `selection_inactive_text_color` the
/// selection's, and the text selection's colours the selection's,
/// `src/resolve/inheritance.rs`, `resolve_defaults_internal`); the caret is
/// the window's text (`input.caret_color`, `resolve_safety_nets`). Under high
/// contrast `hc` gives the roles 0.7.2's `defaults.*` keys whose colours its
/// reader writes there ([`HighContrast`]): the window's background
/// (`background_color`), text (`text_color`) and border (`border.color`),
/// the view's background (`surface_color`), the tooltip's colours, the
/// accent's text (`accent_text_color`), the disabled text and the caret.
///
/// The active palette `palette`, whose colours `c` holds already, states the
/// roles its slots name (spec §7, "The roles a palette states"), over the
/// high-contrast colours too: the eight surfaces with its one text colour,
/// the window's muted text, border and divider, the caret, the four status
/// colours' origin, and, unless an explicit accent (`explicit_accent`)
/// replaces them, the selection's background. The accent's text is `c`'s
/// wherever a palette or an explicit accent states it.
fn roles(
    c: &SchemeColors,
    hc: &HighContrast,
    palette: Option<&Palette>,
    explicit_accent: bool,
) -> ColorRoles {
    let origin = if palette.is_some() {
        RoleOrigin::Custom
    } else {
        RoleOrigin::Native
    };
    // A colour the palette states stands over the high-contrast one.
    let system = |color: Option<Color>| color.filter(|_| palette.is_none());
    // Under high contrast each status is the highlight with the highlight's text on it, the pair of
    // the InfoBar's icon (windows-rows.md W-108). On a palette's colour the crate chooses the text
    // ([`Palette::text_on`]).
    let status = |fill| StatusColors {
        fill,
        foreground: palette.map_or(hc.highlight_text.unwrap_or(c.status_foreground), |p| {
            p.text_on(fill, c.status_foreground)
        }),
        standalone: None,
        origin,
    };
    let unstated = SurfaceColors::default();
    let text = system(hc.window_text).unwrap_or(c.window_foreground);
    let surface = |background: fn(&Palette) -> Color| {
        palette.map_or(unstated, |p| {
            SurfaceColors::new(Some(background(p)), Some(p.foreground), None, None, None)
        })
    };
    let selection_background = palette
        .filter(|_| !explicit_accent)
        .map_or(c.accent, |p| p.selection_bg);
    let accent_foreground = if palette.is_some() || explicit_accent {
        c.accent_foreground
    } else {
        hc.highlight_text.unwrap_or(c.accent_foreground)
    };
    ColorRoles {
        window: SurfaceColors::new(
            Some(system(hc.window).unwrap_or(c.window_background)),
            Some(text),
            Some(c.window_foreground_muted),
            Some(system(hc.window_text).unwrap_or(c.window_border)),
            palette.map(|p| p.divider),
        ),
        view: SurfaceColors::new(
            Some(c.view_background),
            // WinUI's text brushes are the same on every layer (windows.md E143).
            Some(text),
            Some(c.window_foreground_muted),
            None,
            None,
        ),
        header: surface(|p| p.header_bg),
        sidebar: surface(|p| p.sidebar_bg),
        card: surface(|p| p.surface_bg),
        dialog: surface(|p| p.surface_bg),
        popover: surface(|p| p.surface_bg),
        tooltip: SurfaceColors::new(
            Some(palette.map_or(hc.window.unwrap_or(c.acrylic_fill), |p| p.tooltip_bg)),
            Some(text),
            None,
            None,
            None,
        ),
        osd: unstated,
        selection: SelectionColors::new(
            selection_background,
            c.selection_foreground,
            Some(selection_background),
            Some(c.selection_foreground),
        ),
        // A field that has lost the focus shows no selection: SelectionHighlightColorWhenNotFocused
        // is transparent and the text is the field's own (windows.md E136).
        text_selection: SelectionColors::new(
            selection_background,
            c.selection_foreground,
            Some(TEXT_SELECTION_UNFOCUSED),
            Some(system(hc.button_text).unwrap_or(text)),
        ),
        find_highlight: None,
        // Under high contrast ContentDialogSmokeFill is SystemColorWindowColor at an opacity of 0.8
        // (ContentDialog_themeresources.xaml at microsoft-ui-xaml 2.7.2; windows.md W-80).
        scrim: Some(
            hc.window
                .map_or(SCRIM, |w| w.mul_alpha(HIGH_CONTRAST_SCRIM_OPACITY)),
        ),
        spelling_error: None,
        accent: AccentColors {
            fill: c.accent,
            foreground: accent_foreground,
            standalone: None,
        },
        focus_ring: c.focus_ring,
        caret: palette.map_or(text, |p| p.caret),
        link: c.link,
        // 0.7.2: `link.visited_text_color` is `defaults.link_color` where unstated.
        link_visited: None,
        disabled_text: hc.gray_text.unwrap_or(c.disabled_text),
        shadow: c.shadow,
        disabled_opacity: DISABLED_OPACITY,
        error: status(c.error),
        warning: status(c.warning),
        success: status(c.success),
        // An explicit accent is the informational fill ([`lay_explicit_accent_over`]); over a
        // palette its text is chosen as on the palette's own.
        info: if explicit_accent && palette.is_none() {
            StatusColors {
                foreground: c.status_foreground,
                origin: RoleOrigin::Custom,
                ..status(c.info)
            }
        } else {
            status(c.info)
        },
    }
}

/// How a font size becomes logical pixels: the font DPI and the text scale
/// (spec §6, resolution step 2).
#[derive(Clone, Copy)]
struct FontUnits {
    /// The font DPI.
    dpi: f32,
    /// The text scale, `effective.text_scale`.
    text_scale: f32,
}

/// A font size in logical pixels: converted at the font DPI, scaled by
/// WinUI's formula (windows.md V11, W-43), not rounded.
fn font_px(size: FontSize, units: FontUnits) -> f32 {
    winui_font_px(size.to_logical_px(units.dpi), units.text_scale)
}

/// `text` with where its line's baseline stands below the line's middle and
/// with what lies between two lines, both of the face of `family`, which an
/// entry of the text scale does not hold itself. Neither is known, and so
/// neither stated, for a family whose ascent and descent no row gives.
fn on_its_baseline(mut text: TextStyle, family: &str) -> TextStyle {
    let share = if SEGOE_FAMILIES.contains(&family) {
        Some(SEGOE_CENTRE_BASELINE)
    } else if family == MONO_FAMILY {
        Some(MONO_CENTRE_BASELINE)
    } else {
        None
    };
    text.centre_baseline = share.map(|share| share * text.size_px);
    text.line_gap = share.map(|_| LINE_GAP);
    text
}

/// A font as 0.7.2 resolves it: its family, size, weight and normal style
/// stated (`src/resolve/validate_helpers.rs`, `require_font`), in `color`,
/// on its face's baseline ([`on_its_baseline`]).
fn font(family: &str, size: FontSize, weight: u16, color: Color, units: FontUnits) -> TextStyle {
    let text = TextStyle {
        family: Arc::from(family),
        size_px: font_px(size, units),
        defined_size: Some(size),
        weight,
        style: FontStyle::Normal,
        color,
        stated: TextStated::FAMILY
            | TextStated::SIZE_PX
            | TextStated::WEIGHT
            | TextStated::STYLE
            | TextStated::COLOR,
        ..TextStyle::default()
    };
    on_its_baseline(text, family)
}

/// A text-scale entry as 0.7.2 resolves it: its size, weight and line height
/// stated, nothing else (0.7.2's `TextScaleEntry`); the line is
/// [`LINE_HEIGHT`] times the size as scaled, on the baseline of the face of
/// `family`, the UI font's, in which the entry is drawn
/// ([`on_its_baseline`]).
fn text_scale_entry(size: FontSize, weight: u16, family: &str, units: FontUnits) -> TextStyle {
    let size_px = font_px(size, units);
    let text = TextStyle {
        size_px,
        defined_size: Some(size),
        weight,
        line_height: LINE_HEIGHT * size_px,
        stated: TextStated::SIZE_PX | TextStated::WEIGHT | TextStated::LINE_HEIGHT,
        ..TextStyle::default()
    };
    on_its_baseline(text, family)
}

/// The text styles. The fonts' colour is the window's foreground (0.7.2:
/// `defaults.font.color` is `defaults.text_color`, and
/// `defaults.mono_font`'s is `defaults.font`'s, where unstated:
/// `resolve_defaults_internal`). The caption takes the UI font's weight,
/// which the TOML does not state for it (0.7.2's `resolve_text_scale_entry`);
/// the section heading is `headline`, the dialog title `title1` and the
/// display style `display` (spec §4). A line height is the font's multiplier
/// times the size as scaled. Sizes convert at the system's font DPI, else
/// [`FONT_DPI`], and scale by `text_scale` ([`font_px`]); each keeps its
/// unscaled size as its `defined_size`. The system's UI font (`ui_font`, of
/// which Windows' reader states the family) is laid over the body, and so its
/// weight is the caption's and its size gives the body's line height. The
/// window's foreground is `text`, the window's role ([`roles`]; under high
/// contrast the window text, 0.7.2's `defaults.text_color`).
fn typography(text: Color, system: Option<&SystemOverrides>, text_scale: f32) -> Typography {
    let units = FontUnits {
        dpi: system.and_then(|s| s.font_dpi).unwrap_or(FONT_DPI),
        text_scale,
    };
    let ui = system.and_then(|s| s.ui_font.as_ref());
    let mut body = laid_over(
        font(
            FONT_FAMILY,
            FontSize::Pt(FONT_SIZE_PT),
            FONT_WEIGHT,
            text,
            units,
        ),
        ui,
        units,
    );
    body.line_height = LINE_HEIGHT * body.size_px;
    body.stated |= TextStated::LINE_HEIGHT;
    let mut monospace = font(
        MONO_FAMILY,
        FontSize::Pt(MONO_SIZE_PT),
        MONO_WEIGHT,
        text,
        units,
    );
    monospace.line_height = MONO_LINE_HEIGHT * monospace.size_px;
    monospace.stated |= TextStated::LINE_HEIGHT;
    let caption_weight = body.weight;
    let family = body.family.clone();
    Typography {
        display: Some(text_scale_entry(
            FontSize::Pt(DISPLAY_SIZE_PT),
            DISPLAY_WEIGHT,
            &family,
            units,
        )),
        title1: Some(text_scale_entry(
            FontSize::Pt(TITLE1_SIZE_PT),
            TITLE1_WEIGHT,
            &family,
            units,
        )),
        title2: None,
        title3: None,
        title4: None,
        headline: Some(text_scale_entry(
            FontSize::Pt(HEADLINE_SIZE_PT),
            HEADLINE_WEIGHT,
            &family,
            units,
        )),
        body,
        callout: None,
        subheadline: None,
        caption: Some(text_scale_entry(
            FontSize::Pt(CAPTION_SIZE_PT),
            caption_weight,
            &family,
            units,
        )),
        monospace,
        line_height_multiplier: LINE_HEIGHT,
        fallbacks: Arc::from([]),
        emoji_family: None,
        rendering: TextRendering::new(
            Some(TEXT_ANTIALIASING),
            None,
            None,
            None,
            Some(TEXT_COVERAGE),
        ),
        composition_underline: None,
        mnemonic_underline: Some(MNEMONIC_UNDERLINE),
        font_dpi: units.dpi,
        font_whole_pixels: Some(FONT_WHOLE_PIXELS),
        text_metrics: None,
        mnemonic_line: None,
        mnemonic_delay_ms: None,
    }
}

// ---------------------------------------------------------------------------
// The widgets
// ---------------------------------------------------------------------------

/// A part's fill of one colour.
fn fill(color: Color) -> PartProp {
    PartProp::Fill(Paint::Solid(color))
}

/// A part's outline in `color`, inside its edge, `width` wide, the fill under
/// the whole of it.
fn stroke(width: f32, color: Color) -> PartProp {
    PartProp::Stroke(Stroke::uniform(width, color))
}

/// A part's outline in `color`, `width` wide, the fill ending at its inner
/// edge (WinUI's `InnerBorderEdge`; the module documentation).
fn outside_stroke(width: f32, color: Color) -> PartProp {
    PartProp::Stroke(Stroke::uniform_aligned(width, color, StrokeAlign::Outside))
}

/// The fades of a button's fill, whose line and text change at once: one each
/// for the pointer, the press, `chosen` (checked or selected) and disabled.
/// Each is layered over the others, so that a release that checks the button
/// starts at the pressed fill.
// windows.md E132 (measured): the brush transition, 83 ms, from each state's fill to the next's
fn fill_fades(chosen: WidgetState, motion: Motion) -> PartProp {
    let fade = |flag: WidgetState| {
        FlagFade::new(
            flag,
            WidgetState::NONE,
            PartStated::FILL,
            FadeDrawn::Both,
            transition(BRUSH_TRANSITION, motion),
        )
        .layered()
    };
    PartProp::Fades(Some(Arc::new([
        fade(WidgetState::HOVER),
        fade(WidgetState::PRESSED),
        fade(chosen),
        fade(WidgetState::DISABLED),
    ])))
}

/// The focused text field's outline (`TextControlElevationBorderFocusedBrush`
/// in `TextControlBorderThemeThicknessFocused` 1,1,1,2; windows.md D22, X12):
/// `color` on three sides, `width` wide, and `accent` below,
/// [`INPUT_FOCUSED_LINE_WIDTH`] wide, the fill ending at its inner edge.
fn focused_stroke(width: f32, color: Color, accent: Color) -> PartProp {
    let side = StrokeSide {
        width,
        paint: Paint::Solid(color),
    };
    let bottom = StrokeSide {
        width: INPUT_FOCUSED_LINE_WIDTH,
        paint: Paint::Solid(accent),
    };
    PartProp::Stroke(Stroke::sides(
        side.clone(),
        side.clone(),
        bottom,
        side,
        StrokeAlign::Outside,
    ))
}

/// The side of a control a WinUI elevation brush's edge colour lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ElevationEdge {
    /// The top side: the brush is not flipped.
    Top,
    /// The bottom side: the brush is flipped (`ScaleY="-1"`).
    Bottom,
}

/// A part's outline as a WinUI elevation brush draws it, `width` wide,
/// aligned `align` (the module documentation): `color` on three sides and
/// `edge_color` on the `edge` side, one per-side stroke; one uniform stroke
/// where the two colours are one (a palette's `border` on both).
fn elevation_stroke(
    width: f32,
    color: Color,
    edge: ElevationEdge,
    edge_color: Color,
    align: StrokeAlign,
) -> PartProp {
    if edge_color == color {
        return PartProp::Stroke(Stroke::uniform_aligned(width, color, align));
    }
    let side = |color| StrokeSide {
        width,
        paint: Paint::Solid(color),
    };
    let (top, bottom) = match edge {
        ElevationEdge::Top => (side(edge_color), side(color)),
        ElevationEdge::Bottom => (side(color), side(edge_color)),
    };
    PartProp::Stroke(Stroke::sides(top, side(color), bottom, side(color), align))
}

/// The neutral elevation border of the push button and the combo box with
/// its edge, `ControlElevationBorderBrush`, `width` wide, outside the fill
/// ([`neutral_elevation`]).
fn control_elevation(c: &SchemeColors, hc: &HighContrast, width: f32) -> Option<PartProp> {
    neutral_elevation(c, hc, width, c.elevation_edge_side, c.elevation_edge)
}

/// A neutral elevation border with its edge `edge_color` on the `edge` side,
/// `width` wide, outside the fill; `None` under high contrast
/// ([`HighContrast::active`]), where the outline is uniform
/// ([`elevation_border`]).
fn neutral_elevation(
    c: &SchemeColors,
    hc: &HighContrast,
    width: f32,
    edge: ElevationEdge,
    edge_color: Color,
) -> Option<PartProp> {
    (!hc.active()).then(|| {
        elevation_stroke(
            width,
            c.elevation_stroke,
            edge,
            edge_color,
            StrokeAlign::Outside,
        )
    })
}

/// The accent elevation border with its edge,
/// `AccentControlElevationBorderBrush`, `width` wide, inside the edge
/// (`OuterBorderEdge`); under high contrast ([`HighContrast::active`]) its
/// three sides' colour on every side.
fn accent_elevation(c: &SchemeColors, hc: &HighContrast, width: f32) -> PartProp {
    if hc.active() {
        return stroke(width, c.on_accent_stroke);
    }
    elevation_stroke(
        width,
        c.on_accent_stroke,
        ElevationEdge::Bottom,
        c.on_accent_edge,
        StrokeAlign::Inside,
    )
}

/// A part's outline in the default border colour at `width` (0.7.2: a
/// widget's `border.color` is `defaults.border.color` where unstated,
/// `resolve_border_inheritance`).
fn border(roles: &ColorRoles, width: f32) -> Option<PartProp> {
    // `defaults.border.color`: platform-facts.md (§2.1.3), the `border.color` of each part it draws
    roles.window.border.map(|color| stroke(width, color))
}

/// The neutral elevation border's colour of a control: under high contrast
/// the default border (`roles`' window border, the window text where no
/// palette states it: no source the builder reads states the high-contrast
/// elevation brushes' colour), else the elevation border's three sides
/// (`elevation_stroke`), which a palette's `border` replaces
/// ([`lay_palette_over`]).
fn elevation_border(c: &SchemeColors, hc: &HighContrast, roles: &ColorRoles) -> Option<Color> {
    match hc.window_text {
        // `defaults.border.color`: platform-facts.md (§2.1.3), under high contrast the window text
        Some(_) => roles.window.border,
        None => Some(c.elevation_stroke),
    }
}

/// The high-contrast colour `color` where no palette `palette` is kept under
/// high contrast (spec §6, resolution step 1,
/// `preserve_palette_in_high_contrast`): a colour the palette states stands
/// over the high-contrast one, as in [`roles`].
fn unless_palette(color: Option<Color>, palette: Option<&Palette>) -> Option<Color> {
    color.filter(|_| palette.is_none())
}

/// A part's corners at `radius`.
fn corners(radius: f32) -> PartProp {
    PartProp::Corners(Corners::uniform(radius))
}

/// A widget's label: the UI font (0.7.2: a widget's font is `defaults.font`
/// where unstated, `resolve_font_inheritance`) without its line height, which
/// no 0.7.2 widget font has, in `color` where given, else in the UI font's.
fn label(body: &TextStyle, color: Option<Color>) -> TextStyle {
    let mut label = body.clone();
    label.line_height = TextStyle::default().line_height;
    label.stated = label.stated.difference(TextStated::LINE_HEIGHT);
    if let Some(color) = color {
        label.color = color;
        label.stated |= TextStated::COLOR;
    }
    label
}

/// `label` at the size `size`, which it keeps as its `defined_size`, on its
/// baseline there ([`on_its_baseline`]).
fn sized(mut label: TextStyle, size: FontSize, units: FontUnits) -> TextStyle {
    label.size_px = font_px(size, units);
    label.defined_size = Some(size);
    let family = label.family.clone();
    on_its_baseline(label, &family)
}

/// The icon beside `text`, `size` high, drawn in one colour at full strength:
/// the colour `text` has at rest and in each of `states`, which are given from
/// the least to the most specific; one without `DISABLED` leaves a disabled
/// icon to the rules of the states with it.
fn icon_beside(
    text: &RuleSet<TextStyle, TextProp>,
    size: f32,
    states: &[WidgetState],
) -> RuleSet<IconStyle, IconProp> {
    let colored = |state| IconProp::Color(text.eval(&StyleQuery::new(state)).color);
    let rest = RuleBuilder::new(IconStyle::default()).base([
        IconProp::Size(size),
        colored(WidgetState::NONE),
        IconProp::Opacity(1.0),
        IconProp::RenderingMode(IconRenderingMode::Monochrome),
    ]);
    states
        .iter()
        .fold(rest, |icon, &state| {
            icon.rule(
                RuleSelector::on(state).except(WidgetState::DISABLED.difference(state)),
                [colored(state)],
            )
        })
        .build()
}

/// The push button: `ControlFillColorDefault` in the elevation border's
/// colour ([`elevation_border`]) at the default radius and width (0.7.2's
/// `resolve_border_inheritance`; the default shadow, which is on), outside
/// the fill (`InnerBorderEdge`), padded, of least sizes; its hovered, pressed
/// and disabled fills, checked the accent's fill in the accent elevation
/// border's colour inside its edge, checked and hovered or pressed the
/// accent's secondary and tertiary fills, checked and pressed or disabled in
/// no outline; the primary variant filled with the accent's fill in the
/// accent elevation border's colour inside its edge (`OuterBorderEdge`), in
/// no outline pressed or disabled, lettered in the accent's text (0.7.2:
/// `primary_text_color` is `defaults.accent_text_color` where unstated). Its
/// label is the window's text, pressed the muted text, checked the accent's
/// text, checked and pressed the accent's secondary text, disabled the
/// disabled text. Under high contrast the fill is the button face and the
/// label the button text ([`HighContrast`]), hovered and pressed the
/// highlight text behind the highlight; the outline the button text, hovered
/// the highlight, pressed the highlight text and disabled the grey text, each
/// where no palette `palette` is kept under high contrast
/// ([`unless_palette`]), and the primary button's the highlight, which no
/// palette slot restates; checked, the outline the highlight text, hovered
/// the button text. The flat variant is WinUI's
/// subtle button, whose fill fades as the push button's
/// ([`BRUSH_TRANSITION`]) and which has no checked form:
/// `SubtleButtonStyle` styles a `Button` (`TargetType="Button"`,
/// `Button_themeresources.xaml:297` at microsoft-ui-xaml 8463f45), which
/// cannot be checked, and `ToggleButton_themeresources.xaml` there defines
/// `DefaultToggleButtonStyle` alone (:180), no subtle toggle. So no rule
/// states a checked flat button, which draws the flat look of its other
/// states.
fn button(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    palette: Option<&Palette>,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: Motion,
) -> ButtonWidget {
    let primary = |state: WidgetState| {
        RuleSelector::on(state).matcher(ButtonMatcher {
            variant: Some(ButtonVariant::Primary),
            shape: None,
        })
    };
    let flat = |state: WidgetState| {
        RuleSelector::on(state).matcher(ButtonMatcher {
            variant: Some(ButtonVariant::Flat),
            shape: None,
        })
    };
    // Under high contrast the outline is ButtonBorderBrush = SystemControlForegroundTransparentBrush
    // (Button_themeresources.xaml:86 at microsoft-ui-xaml 8463f45), there SystemColorButtonTextColor
    // (generic.xaml:2054 at 8463f45), the button text, not the window text the default border is.
    // Outside high contrast ButtonBorderBrush = ControlElevationBorderBrush, its three sides
    // (`elevation_stroke`), as disabled ButtonBorderBrushDisabled = ControlStrokeColorDefaultBrush.
    let neutral = elevation_border(c, hc, roles);
    // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
    let elevated = control_elevation(c, hc, layout.border_width);
    let primary_outline = hc.highlight;
    // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
    let primary_stroke = primary_outline.map_or_else(
        || accent_elevation(c, hc, layout.border_width),
        |color| stroke(layout.border_width, color),
    );
    let [
        rest_outline,
        hover_outline,
        pressed_outline,
        disabled_outline,
    ] = [
        hc.button_text,
        hc.highlight,
        hc.highlight_text,
        hc.gray_text,
    ]
    .map(|color| unless_palette(color, palette));
    let body = RuleBuilder::with_exclusive(PartStyle::default(), PRESSED_HOVER)
        .base([fill(hc.button_face.unwrap_or(c.control_fill))])
        .base(
            // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
            rest_outline
                .or(neutral)
                .map(|color| outside_stroke(layout.border_width, color)),
        )
        .base([
            // `button.border.corner_radius`: platform-facts.md (§2.3, §2.1.6)
            corners(layout.corner_radius),
            PartProp::Padding(Edges::new(
                BUTTON_PADDING_TOP,
                BUTTON_PADDING_HORIZONTAL,
                BUTTON_PADDING_BOTTOM,
                BUTTON_PADDING_HORIZONTAL,
            )),
            // No least width: a button is as wide as its content (windows.md D3); no shadow (X9).
            PartProp::MinSize([None, Some(BUTTON_MIN_HEIGHT)]),
            PartProp::Shadows(None),
            // No room round it, and its fill alone fades to the next state's; its outline and its
            // text change at once (windows.md E132, E133).
            PartProp::Margin(Edges::ZERO),
            fill_fades(WidgetState::CHECKED, motion),
        ])
        // At rest and in every state but disabled, ButtonBorderBrush's edge
        // (ControlElevationBorderBrush, `elevation_edge`); disabled, ButtonBorderBrushDisabled is
        // flat, the base's outline (Button_themeresources.xaml:136, :139 / :38, :41 at
        // microsoft-ui-xaml 8463f45). The pressed, checked, primary and flat rules below state
        // their own.
        .rules(
            elevated
                .as_ref()
                .map(|_| RuleSelector::on(WidgetState::NONE).except(WidgetState::DISABLED)),
            elevated.clone(),
        )
        // Checked, ToggleButtonBorderBrushChecked = AccentControlElevationBorderBrush, its three
        // sides (`on_accent_stroke`) and its edge (`on_accent_edge`), inside its edge: the checked
        // states' BackgroundSizing is ToggleButtonCheckedStateBackgroundSizing = OuterBorderEdge
        // (ToggleButton_themeresources.xaml:6, :122, :64, :255-256 at microsoft-ui-xaml 2.5.1;
        // `docs/facts/windows/button.toml` on `v0.8.0-rc1` at `78ee0efd`, row W1-022); under high
        // contrast SystemControlHighlightAltTransparentBrush (:93), SystemColorHighlightTextColor
        // (generic.xaml:2068; `docs/todo_v0.7.1_model-completeness-spike-w-coverage.md` there,
        // appendix).
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [
                fill(c.accent_fill),
                // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
                hc.highlight_text.map_or_else(
                    || accent_elevation(c, hc, layout.border_width),
                    |color| stroke(layout.border_width, color),
                ),
            ],
        )
        // Hovered and pressed under high contrast, ButtonBackgroundPointerOver / …Pressed =
        // SystemColorHighlightTextColorBrush (Button_themeresources.xaml:79-80 at
        // microsoft-ui-xaml 8463f45), behind the highlight label (:83-84).
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(hc.highlight_text.unwrap_or(c.control_fill_hover))],
        )
        // Pressed, the outline flat ControlStrokeColorDefault: ButtonBorderBrushPressed =
        // ControlStrokeColorDefaultBrush (Button_themeresources.xaml:138, :40, Pressed state
        // :200-201; Common_themeresources_any.xaml:243, :39 at microsoft-ui-xaml 8463f45;
        // `docs/todo_v0.7.1_model-completeness-spike-w-coverage.md` on `v0.8.0-rc1`, row
        // ButtonBorderBrushPressed), the colour of the elevation border's three sides, which a
        // palette's `border` replaces as at rest, as the combo box's pressed outline; under high
        // contrast SystemColorHighlightTextColorBrush (Button_themeresources.xaml:88).
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            std::iter::once(fill(hc.highlight_text.unwrap_or(c.control_fill_pressed))).chain(
                // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
                pressed_outline
                    .or(neutral)
                    .map(|color| outside_stroke(layout.border_width, color)),
            ),
        )
        // Hovered, the outline as at rest: ButtonBorderBrushPointerOver is the rest brush
        // (Button_themeresources.xaml:137, :136 at microsoft-ui-xaml 8463f45); under high contrast
        // SystemColorHighlightColorBrush (:87).
        .rules(
            hover_outline
                .or(neutral)
                .map(|_| RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED)),
            // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
            hover_outline
                .or(neutral)
                .map(|color| outside_stroke(layout.border_width, color)),
        )
        // Hovered and not disabled, the rest brush's edge (`elevation_edge`).
        .rules(
            elevated
                .as_ref()
                .map(|_| RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED)),
            elevated,
        )
        // The push button checked is WinUI's ToggleButton checked, after the HOVER and PRESSED
        // rules so that its own win (ToggleButton_themeresources.xaml at microsoft-ui-xaml 2.5.1;
        // `docs/facts/windows/button.toml` on `v0.8.0-rc1` at `78ee0efd`, row W1-022). Hovered,
        // ToggleButtonBackgroundCheckedPointerOver = AccentFillColorSecondaryBrush, the accent's
        // fill at ACCENT_FILL_SECONDARY_OPACITY (:12, :128); under high contrast
        // SystemColorButtonTextColorBrush (:70) in the same outline (:94). Pressed,
        // ToggleButtonBackgroundCheckedPressed = AccentFillColorTertiaryBrush, at
        // ACCENT_FILL_TERTIARY_OPACITY (:13, :129), in ToggleButtonBorderBrushCheckedPressed =
        // ControlFillColorTransparentBrush, no outline (:37, :153), not the unchecked pressed one;
        // under high contrast SystemColorHighlightTextColorBrush filling it and its outline (:71,
        // :95). Hovered, the outline the checked one, ToggleButtonBorderBrushCheckedPointerOver =
        // AccentControlElevationBorderBrush (:152, :36), restated over the HOVER rule's. Each
        // inside its edge, as the checked one.
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::HOVER)
                .except(WidgetState::DISABLED),
            [
                fill(
                    hc.button_text
                        .unwrap_or(c.accent_fill.mul_alpha(ACCENT_FILL_SECONDARY_OPACITY)),
                ),
                // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
                hc.button_text.map_or_else(
                    || accent_elevation(c, hc, layout.border_width),
                    |color| stroke(layout.border_width, color),
                ),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::PRESSED)
                .except(WidgetState::DISABLED),
            [
                fill(
                    hc.highlight_text
                        .unwrap_or(c.accent_fill.mul_alpha(ACCENT_FILL_TERTIARY_OPACITY)),
                ),
                hc.highlight_text
                    .map_or(PartProp::Stroke(Stroke::None), |color| {
                        // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
                        stroke(layout.border_width, color)
                    }),
            ],
        )
        // The primary button, AccentButtonStyle: AccentButtonBorderBrush, …PointerOver =
        // AccentControlElevationBorderBrush, its three sides (`on_accent_stroke`) and its edge
        // (`on_accent_edge`), inside its edge (OuterBorderEdge, the module documentation); pressed,
        // AccentButtonBorderBrushPressed =
        // ControlFillColorTransparentBrush, no outline (Button_themeresources.xaml:111-113, :13-15
        // at microsoft-ui-xaml 8463f45; `docs/facts/windows/button.toml` on `v0.8.0-rc1` at
        // `78ee0efd`, row W1-020). Under high contrast all three SystemColorHighlightColor
        // (:62-64; generic.xaml:2055, :2073, :2082;
        // `docs/todo_v0.7.1_model-completeness-spike-w-coverage.md` there, appendix).
        .rule(
            primary(WidgetState::NONE),
            [fill(c.accent_fill), primary_stroke.clone()],
        )
        // Hovered and pressed, AccentButtonBackgroundPointerOver = AccentFillColorSecondaryBrush and
        // AccentButtonBackgroundPressed = AccentFillColorTertiaryBrush, the accent's fill at
        // ACCENT_FILL_SECONDARY_OPACITY and ACCENT_FILL_TERTIARY_OPACITY (windows.md X11); under
        // high contrast SystemColorButtonTextColor and SystemColorButtonFaceColor (the
        // `HighContrast` dictionary of Button_themeresources.xaml at microsoft-ui-xaml 2.7.2).
        // Hovered, the outline at rest, AccentButtonBorderBrushPointerOver (above), stated for the
        // state (spec §2, `from_state`).
        .rule(
            primary(WidgetState::HOVER).except(WidgetState::DISABLED),
            [
                fill(
                    hc.button_text
                        .unwrap_or(c.accent_fill.mul_alpha(ACCENT_FILL_SECONDARY_OPACITY)),
                ),
                primary_stroke,
            ],
        )
        .rule(
            primary(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [
                fill(
                    hc.button_face
                        .unwrap_or(c.accent_fill.mul_alpha(ACCENT_FILL_TERTIARY_OPACITY)),
                ),
                primary_outline.map_or(PartProp::Stroke(Stroke::None), |color| {
                    // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
                    stroke(layout.border_width, color)
                }),
            ],
        )
        // Disabled, ButtonBackgroundDisabled = ControlFillColorDisabledBrush
        // (Button_themeresources.xaml:131, :33 at microsoft-ui-xaml 8463f45); under high contrast
        // ButtonBackgroundDisabled and AccentButtonBackgroundDisabled =
        // SystemControlBackgroundBaseLowBrush (:81, :57), the button face (generic.xaml:2010).
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(hc.button_face.unwrap_or(c.control_fill_disabled))],
        )
        // Disabled under high contrast, the outline the grey text: ButtonBorderBrushDisabled and
        // AccentButtonBorderBrushDisabled = SystemControlDisabledTransparentBrush
        // (Button_themeresources.xaml:89, :65 at microsoft-ui-xaml 8463f45), there
        // SystemColorGrayTextColor (generic.xaml:2032 at 8463f45).
        .rules(
            disabled_outline.map(|_| RuleSelector::on(WidgetState::DISABLED)),
            // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
            disabled_outline.map(|color| outside_stroke(layout.border_width, color)),
        )
        // Checked and disabled, ToggleButtonBackgroundCheckedDisabled = AccentFillColorDisabledBrush,
        // under high contrast SystemControlBackgroundBaseLowBrush, the button face;
        // ToggleButtonBorderBrushCheckedDisabled =
        // ControlFillColorTransparentBrush, no outline (ToggleButton_themeresources.xaml:154, :38 at
        // microsoft-ui-xaml 2.5.1); under high contrast SystemColorGrayTextColor (:96), outside the
        // fill: CheckedDisabled sets no BackgroundSizing, so the style's InnerBorderEdge
        // (`docs/facts/windows/button.toml` on `v0.8.0-rc1` at `78ee0efd`, row W1-022).
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::DISABLED),
            [
                fill(hc.button_face.unwrap_or(c.accent_fill_disabled)),
                hc.gray_text
                    .map_or(PartProp::Stroke(Stroke::None), |color| {
                        // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
                        outside_stroke(layout.border_width, color)
                    }),
            ],
        )
        // The primary button disabled, AccentButtonBackgroundDisabled =
        // AccentFillColorDisabledBrush (windows.md X11), under high contrast the button face, and
        // AccentButtonBorderBrushDisabled = ControlFillColorTransparentBrush, no outline; under high
        // contrast SystemColorGrayTextColor, inside its edge (Button_themeresources.xaml:114, :16,
        // :65 at microsoft-ui-xaml 8463f45; generic.xaml:2032).
        .rule(
            primary(WidgetState::DISABLED),
            [
                fill(hc.button_face.unwrap_or(c.accent_fill_disabled)),
                hc.gray_text
                    .map_or(PartProp::Stroke(Stroke::None), |color| {
                        // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
                        stroke(layout.border_width, color)
                    }),
            ],
        )
        // The flat button, WinUI's subtle button (SubtleButtonStyle), after the push button's
        // rules so that its own win, each from its resources (Button_themeresources.xaml:17-28,
        // high contrast :66-69 and :74-77 at microsoft-ui-xaml 8463f45; `docs/facts/windows/
        // button.toml` on `v0.8.0-rc1` at `78ee0efd`, row W1-021). At rest, SubtleFillColor-
        // Transparent in a transparent outline; under high contrast SystemControlBackground-
        // BaseLowBrush, the button face (generic.xaml:2010), in SystemControlForeground-
        // TransparentBrush, which high contrast makes the button text (generic.xaml:2054).
        .rule(
            flat(WidgetState::NONE),
            [
                fill(hc.button_face.unwrap_or(SUBTLE_FILL_TRANSPARENT)),
                hc.button_text
                    .map_or(PartProp::Stroke(Stroke::None), |color| {
                        // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
                        outside_stroke(layout.border_width, color)
                    }),
            ],
        )
        // Hovered, SubtleFillColorSecondary filling it and its outline; under high contrast
        // SystemColorHighlightTextColor in SystemColorHighlightColor.
        .rule(
            flat(WidgetState::HOVER).except(WidgetState::DISABLED),
            [
                fill(hc.highlight_text.unwrap_or(c.subtle_fill)),
                // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
                outside_stroke(layout.border_width, hc.highlight.unwrap_or(c.subtle_fill)),
            ],
        )
        // Pressed, SubtleFillColorTertiary filling it and its outline; under high contrast
        // SystemColorHighlightTextColor in both.
        .rule(
            flat(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [
                fill(hc.highlight_text.unwrap_or(c.subtle_fill_pressed)),
                outside_stroke(
                    // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
                    layout.border_width,
                    hc.highlight_text.unwrap_or(c.subtle_fill_pressed),
                ),
            ],
        )
        // Disabled, as at rest; under high contrast the button face in
        // SystemControlDisabledTransparentBrush, which high contrast makes the grey text
        // (generic.xaml:2032).
        .rule(
            flat(WidgetState::DISABLED),
            [
                fill(hc.button_face.unwrap_or(SUBTLE_FILL_TRANSPARENT)),
                hc.gray_text
                    .map_or(PartProp::Stroke(Stroke::None), |color| {
                        // `button.border.line_width`: platform-facts.md (§2.3, §2.1.6)
                        outside_stroke(layout.border_width, color)
                    }),
            ],
        )
        .build();
    // `button.hover_text_color`: ButtonForegroundPointerOver = TextFillColorPrimary
    // (Button_themeresources.xaml:133 at microsoft-ui-xaml 8463f45), the window's text, stated for
    // `HOVER` (spec §2, `from_state`); pressed, ButtonForegroundPressed = TextFillColorSecondary
    // (:134). Under high contrast both are SystemControlHighlightBaseHighBrush (:83-84),
    // SystemColorHighlightColor (generic.xaml:2069 at microsoft-ui-xaml 8463f45).
    let label = RuleBuilder::new(label(
        &typography.body,
        Some(hc.button_text.unwrap_or(c.window_foreground)),
    ))
    .rule(
        RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
        [TextProp::Color(hc.highlight.unwrap_or(c.window_foreground))],
    )
    .rule(
        RuleSelector::on(WidgetState::CHECKED),
        // `defaults.accent_text_color`: platform-facts.md (§2.1.3), ToggleButtonForegroundChecked's
        // TextOnAccentFillColorPrimary
        [TextProp::Color(roles.accent.foreground)],
    )
    .rule(
        RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
        [TextProp::Color(
            hc.highlight.unwrap_or(c.window_foreground_muted),
        )],
    )
    // Checked and pressed, ToggleButtonForegroundCheckedPressed = TextOnAccentFillColorSecondary
    // (ToggleButton_themeresources.xaml:25, :141 at microsoft-ui-xaml 2.5.1; `docs/facts/windows/
    // button.toml` on `v0.8.0-rc1` at `78ee0efd`, row W1-022), after the PRESSED rule so that it
    // wins; under high contrast SystemColorHighlightColorBrush (:83). Checked and hovered, the
    // checked label, TextOnAccentFillColorPrimary (:24), which the CHECKED rule after HOVER keeps;
    // under high contrast SystemColorButtonFaceColorBrush (:82).
    .rule(
        RuleSelector::on(WidgetState::CHECKED | WidgetState::PRESSED).except(WidgetState::DISABLED),
        [TextProp::Color(
            hc.highlight.unwrap_or(c.accent_text_secondary),
        )],
    )
    .rules(
        hc.button_face.map(|_| {
            RuleSelector::on(WidgetState::CHECKED | WidgetState::HOVER)
                .except(WidgetState::DISABLED)
        }),
        hc.button_face.map(TextProp::Color),
    )
    .rule(
        primary(WidgetState::NONE),
        // `button.primary_text_color`: platform-facts.md (§2.3)
        [TextProp::Color(roles.accent.foreground)],
    )
    // Hovered, AccentButtonForegroundPointerOver is the rest's, under high contrast
    // SystemColorButtonFaceColor; pressed, AccentButtonForegroundPressed =
    // TextOnAccentFillColorSecondary, under high contrast SystemColorHighlightColor
    // (Button_themeresources.xaml at microsoft-ui-xaml 2.7.2; windows.md X11).
    .rule(
        primary(WidgetState::HOVER).except(WidgetState::DISABLED),
        [TextProp::Color(
            // `button.primary_text_color`: platform-facts.md (§2.3), the rest's
            hc.button_face.unwrap_or(roles.accent.foreground),
        )],
    )
    .rule(
        primary(WidgetState::PRESSED).except(WidgetState::DISABLED),
        [TextProp::Color(
            hc.highlight.unwrap_or(c.accent_text_secondary),
        )],
    )
    // Disabled, ButtonForegroundDisabled = TextFillColorDisabled (Button_themeresources.xaml:135 at
    // microsoft-ui-xaml 8463f45); under high contrast SystemControlDisabledBaseMediumLowBrush
    // (:85), SystemColorGrayTextColor (generic.xaml:2026), as AccentButtonForegroundDisabled
    // (:61) gives the primary button and ToggleButtonForegroundCheckedDisabled the checked one,
    // outside it both TextOnAccentFillColorDisabled (windows.md X11).
    .rule(
        RuleSelector::on(WidgetState::DISABLED),
        [TextProp::Color(c.disabled_text)],
    )
    .rules(
        [
            RuleSelector::on(WidgetState::CHECKED | WidgetState::DISABLED),
            primary(WidgetState::DISABLED),
        ],
        [TextProp::Color(
            hc.gray_text.unwrap_or(c.accent_text_disabled),
        )],
    )
    // The flat (subtle) button's label: SubtleButtonForeground… = TextFillColorPrimary at rest and
    // hovered, TextFillColorSecondary pressed, TextFillColorDisabled disabled, the push button's;
    // under high contrast SystemColorHighlightColor hovered and pressed
    // (SystemControlHighlightBaseHighBrush, generic.xaml:2069) and SystemColorGrayTextColor
    // disabled (SystemControlDisabledBaseMediumLowBrush, generic.xaml:2026)
    // (Button_themeresources.xaml:21-24, :70-73 at microsoft-ui-xaml 8463f45;
    // `docs/facts/windows/button.toml` on `v0.8.0-rc1` at `78ee0efd`, row W1-021). At rest
    // SubtleButtonForeground, under high contrast SystemColorButtonTextColor, stated with no state
    // so that a checked flat button, which WinUI has not (the doc comment above), keeps it.
    .rule(
        flat(WidgetState::NONE),
        [TextProp::Color(
            hc.button_text.unwrap_or(c.window_foreground),
        )],
    )
    .rule(
        flat(WidgetState::HOVER).except(WidgetState::DISABLED),
        [TextProp::Color(hc.highlight.unwrap_or(c.window_foreground))],
    )
    .rule(
        flat(WidgetState::PRESSED).except(WidgetState::DISABLED),
        [TextProp::Color(
            hc.highlight.unwrap_or(c.window_foreground_muted),
        )],
    )
    .rule(
        flat(WidgetState::DISABLED),
        [TextProp::Color(c.disabled_text)],
    )
    .build();
    let mut button = ButtonWidget::new(
        WidgetOrigin::Native,
        body,
        label,
        RuleBuilder::new(IconStyle::default()).build(),
        BUTTON_ICON_TEXT_GAP,
        // `button.disabled_opacity`: platform-facts.md (§2.3, §2.1.6)
        Some(roles.disabled_opacity),
    );
    // `button.interaction`, `button.takes_tab`: windows.md E144 (WinUI's buttons, their keys and
    // presses); windows-rows.md W-51, W-92 (measured): a check box, a radio button and a slider take
    // the focus by Tab
    button.interaction = Some(ButtonInteraction::WinUiButton);
    button.takes_tab = Some(true);
    button
}

/// The box of a check box or the circle of a radio button, which 0.7.2's
/// `checkbox.*` serves both: its unchecked fill in its unchecked outline at
/// the default border width (0.7.2: `checkbox.border.line_width` is
/// `defaults.border.line_width` where unstated), no shadow, under high
/// contrast `COLOR_BTNFACE` in `COLOR_BTNTEXT`; under the pointer the hover
/// fill; checked, filled and outlined in the accent's fill; disabled, the
/// disabled fill, under high contrast `COLOR_WINDOW`, which a checked check
/// box and radio ([`checkbox`], [`radio`]) replace with their own.
fn indicator(
    c: &SchemeColors,
    hc: &HighContrast,
    layout: &LayoutMetrics,
) -> RuleBuilder<PartStyle, PartProp> {
    RuleBuilder::new(PartStyle::default())
        // Under high contrast, CheckBoxCheckBackgroundFillUnchecked = SystemColorButtonFaceColor in
        // CheckBoxCheckBackgroundStrokeUnchecked = SystemColorButtonTextColor
        // (CheckBox_themeresources.xaml:141, :129 at microsoft-ui-xaml 8463f45);
        // RadioButtonOuterEllipseFill and …Stroke the same (RadioButton_themeresources.xaml:80, :76).
        .base([
            fill(hc.button_face.unwrap_or(c.control_alt_fill)),
            stroke(
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                layout.border_width,
                hc.button_text.unwrap_or(c.strong_stroke),
            ),
            // `checkbox.border.shadow_enabled`: platform-facts.md (§2.5): no shadow
            PartProp::Shadows(None),
            PartProp::MinSize([Some(CHECKBOX_INDICATOR_SIZE); 2]),
            PartProp::MaxSize([Some(CHECKBOX_INDICATOR_SIZE); 2]),
            // No room in it, no ring of its own, the ring being the whole control's
            // ([`check_row`]), and every state's look at once (windows.md E132, E134).
            PartProp::Padding(Edges::ZERO),
            PartProp::Focus(None),
            PartProp::Transition(Some(AT_ONCE)),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(c.alt_fill_tertiary)],
        )
        // Checked: CheckBoxCheckBackgroundFillChecked and …StrokeChecked = AccentFillColorDefaultBrush
        // (CheckBox_themeresources.xaml:233, :221; :57, :45 at microsoft-ui-xaml 8463f45), under
        // high contrast both SystemColorHighlightColor (:145, :133), the accent's fill there
        // ([`HighContrast::lay_over`]); RadioButtonOuterEllipseCheckedStroke the same, and outside
        // high contrast …CheckedFill (RadioButton_themeresources.xaml:142, :146; :26, :30), where
        // 0.7.2 outlined both in the default border colour.
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [
                fill(c.accent_fill),
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                stroke(layout.border_width, c.accent_fill),
            ],
        )
        // Disabled, under high contrast CheckBoxCheckBackgroundFillUncheckedDisabled =
        // SystemColorWindowColorBrush (CheckBox_themeresources.xaml:144 at microsoft-ui-xaml
        // 8463f45); RadioButtonOuterEllipseFillDisabled the same (RadioButton_themeresources.xaml:83).
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(hc.window.unwrap_or(c.alt_fill_disabled))],
        )
}

/// The label of a check box or a radio button: the UI font in its colour;
/// disabled, the disabled text's colour. Under high contrast the button text
/// (`CheckBoxForegroundUnchecked`, CheckBox_themeresources.xaml at
/// microsoft-ui-xaml 2.7.2).
fn check_label(
    c: &SchemeColors,
    hc: &HighContrast,
    typography: &Typography,
) -> RuleSet<TextStyle, TextProp> {
    RuleBuilder::new(label(&typography.body, hc.button_text))
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.disabled_text)],
        )
        .build()
}

/// The whole control of a check box or a radio button: its least size, its
/// corners, of which only a fill an application gives it would show anything,
/// and its focus ring, which lies round the box and the label together; no
/// room at its edges, the label's own being the gap (windows.md E134).
fn check_row(
    c: &SchemeColors,
    roles: &ColorRoles,
    layout: &LayoutMetrics,
) -> RuleSet<PartStyle, PartProp> {
    RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize(CHECKBOX_MIN_SIZE),
            // `defaults.border.corner_radius`: platform-facts.md (§2.1.6), ControlCornerRadius
            corners(layout.corner_radius),
            PartProp::Padding(Edges::ZERO),
            control_focus(c, roles, FOCUS_RING_OFFSET, CHECK_FOCUS_RING_CORNER_RADIUS),
        ])
        .build()
}

/// The check box: [`indicator`] with the default corners (0.7.2's
/// `checkbox.border.corner_radius`, `resolve_border_inheritance`), a check
/// mark in the accent's text colour (0.7.2: `checkbox.indicator_color` is
/// `defaults.accent_text_color` where unstated), [`check_label`]. Mixed, the
/// box filled and outlined in the accent's fill. Checked or mixed, hovered
/// and pressed, the accent's secondary and tertiary fills. Disabled, the box
/// is outlined in `ControlStrongStrokeColorDisabled`. Under high contrast a
/// disabled box is outlined in `COLOR_GRAYTEXT`, a disabled checked or mixed
/// box is `COLOR_GRAYTEXT` with its mark
/// in `COLOR_WINDOW` ([`HighContrast`]), and the hovered and pressed boxes
/// and marks take WinUI's high-contrast brushes.
fn checkbox(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: Motion,
) -> CheckboxWidget {
    // Hovered, the mark as at rest: CheckBoxCheckGlyphForegroundCheckedPointerOver =
    // TextOnAccentFillColorPrimary, the rest brush (CheckBox_themeresources.xaml:246, :245 at
    // microsoft-ui-xaml 8463f45); pressed, TextOnAccentFillColorSecondary (:247). Under high
    // contrast the checked mark is SystemColorHighlightTextColor at rest (:157, the accent's text
    // there, [`roles`]), SystemColorButtonFaceColor hovered and SystemColorButtonTextColor pressed
    // (:158, :159); the mixed bar SystemColorHighlightColor hovered and
    // SystemColorHighlightTextColor pressed (:162, :163), outside it as the checked mark (:250,
    // :251).
    let checkmark = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(CHECK_MARK_SIZE),
            IconProp::StrokeWidth(Some(CHECK_MARK_STROKE_WIDTH)),
            // `checkbox.indicator_color`: platform-facts.md (§2.5)
            IconProp::Color(roles.accent.foreground),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            // `checkbox.indicator_color`: platform-facts.md (§2.5)
            [IconProp::Color(roles.accent.foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [IconProp::Color(
                hc.highlight_text.unwrap_or(c.accent_text_secondary),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER | WidgetState::CHECKED)
                .except(WidgetState::DISABLED),
            [IconProp::Color(
                // `checkbox.indicator_color`: platform-facts.md (§2.5)
                hc.button_face.unwrap_or(roles.accent.foreground),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED | WidgetState::CHECKED)
                .except(WidgetState::DISABLED),
            [IconProp::Color(
                hc.button_text.unwrap_or(c.accent_text_secondary),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER | WidgetState::INDETERMINATE)
                .except(WidgetState::DISABLED),
            [IconProp::Color(
                // `checkbox.indicator_color`: platform-facts.md (§2.5)
                hc.highlight.unwrap_or(roles.accent.foreground),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED | WidgetState::INDETERMINATE)
                .except(WidgetState::DISABLED),
            [IconProp::Color(
                hc.highlight_text.unwrap_or(c.accent_text_secondary),
            )],
        )
        // Disabled, checked or mixed: TextOnAccentFillColorDisabled (CheckBox_themeresources.xaml:248,
        // :252, set by the CheckedDisabled and IndeterminateDisabled states, :471, :587); under high
        // contrast SystemColorWindowColor (:160, :164).
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(hc.window.unwrap_or(c.accent_text_disabled))],
        )
        .build();
    let disabled_checked = hc.gray_text.unwrap_or(c.accent_fill_disabled);
    let disabled_edge = hc.gray_text.unwrap_or(c.strong_stroke_disabled);
    // An unchecked box pressed: CheckBoxCheckBackgroundFillUncheckedPressed =
    // ControlAltFillColorQuarternary (CheckBox_themeresources.xaml:231 at microsoft-ui-xaml
    // 8463f45) in CheckBoxCheckBackgroundStrokeUncheckedPressed = ControlStrongStrokeColorDisabled
    // (:219). A disabled box keeps its own look. An unchecked box hovered keeps its outline:
    // CheckBoxCheckBackgroundStrokeUncheckedPointerOver = ControlStrongStrokeColorDefault, the rest
    // brush (CheckBox_themeresources.xaml:218, :42; rest :217, :41). A mixed box at rest:
    // CheckBoxCheckBackgroundFillIndeterminate and …StrokeIndeterminate =
    // AccentFillColorDefaultBrush (CheckBox_themeresources.xaml:237, :225; :61, :49), the checked
    // box's brushes (:233, :221); its mark TextOnAccentFillColorPrimary (:249), the checked mark's
    // (:245). Checked or mixed, hovered: …FillCheckedPointerOver, …StrokeCheckedPointerOver,
    // …IndeterminatePointerOver = AccentFillColorSecondaryBrush (:234, :222, :238, :226; :58, :46,
    // :62, :50), the accent's fill at ACCENT_FILL_SECONDARY_OPACITY; pressed, the …Pressed ones =
    // AccentFillColorTertiaryBrush (:235, :223, :239, :227), at ACCENT_FILL_TERTIARY_OPACITY. Under
    // high contrast: checked and hovered SystemColorButtonTextColor (:146, :134), pressed
    // SystemColorButtonFaceColor (:147, :135); mixed and hovered filled SystemColorHighlightTextColor
    // in SystemColorHighlightColor (:150, :138), pressed SystemColorHighlightColor (:151, :139);
    // unchecked, hovered outlined and pressed filled and outlined SystemColorHighlightColor (:130,
    // :143, :131).
    let checked_or_mixed = WidgetState::CHECKED | WidgetState::INDETERMINATE;
    let secondary = c.accent_fill.mul_alpha(ACCENT_FILL_SECONDARY_OPACITY);
    let tertiary = c.accent_fill.mul_alpha(ACCENT_FILL_TERTIARY_OPACITY);
    let checked_hover = hc.button_text.unwrap_or(secondary);
    let checked_pressed = hc.button_face.unwrap_or(tertiary);
    let mixed_pressed = hc.highlight.unwrap_or(tertiary);
    let indicator = indicator(c, hc, layout)
        // `checkbox.border.corner_radius`: platform-facts.md (§2.5, §2.1.6), windows.md D38
        .base([corners(layout.corner_radius)])
        .rule(
            RuleSelector::on(WidgetState::INDETERMINATE),
            [
                fill(c.accent_fill),
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                stroke(layout.border_width, c.accent_fill),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER)
                .except(WidgetState::DISABLED)
                .except(checked_or_mixed),
            [stroke(
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                layout.border_width,
                hc.highlight.unwrap_or(c.strong_stroke),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(checked_or_mixed | WidgetState::DISABLED),
            [
                fill(hc.highlight.unwrap_or(c.alt_fill_quarternary)),
                stroke(
                    // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                    layout.border_width,
                    hc.highlight.unwrap_or(c.strong_stroke_disabled),
                ),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER | WidgetState::CHECKED)
                .except(WidgetState::DISABLED),
            [
                fill(checked_hover),
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                stroke(layout.border_width, checked_hover),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED | WidgetState::CHECKED)
                .except(WidgetState::DISABLED),
            [
                fill(checked_pressed),
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                stroke(layout.border_width, checked_pressed),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER | WidgetState::INDETERMINATE)
                .except(WidgetState::DISABLED),
            [
                fill(hc.highlight_text.unwrap_or(secondary)),
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                stroke(layout.border_width, hc.highlight.unwrap_or(secondary)),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED | WidgetState::INDETERMINATE)
                .except(WidgetState::DISABLED),
            [
                fill(mixed_pressed),
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                stroke(layout.border_width, mixed_pressed),
            ],
        )
        // Disabled, the box outlined in CheckBoxCheckBackgroundStrokeUncheckedDisabled =
        // ControlStrongStrokeColorDisabledBrush (CheckBox_themeresources.xaml:220, :44 at
        // microsoft-ui-xaml 8463f45), under high contrast SystemColorGrayTextColorBrush (:132).
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
            [stroke(layout.border_width, disabled_edge)],
        )
        // Disabled and checked or mixed: AccentFillColorDisabled in ControlStrongStrokeColorDisabled
        // (CheckBoxCheckBackgroundFillCheckedDisabled, …StrokeCheckedDisabled, set at
        // CheckBox_themeresources.xaml:465-468; …IndeterminateDisabled at :578-581); under high
        // contrast both SystemColorGrayTextColor (:148, :136; :152, :140).
        .rules(
            [
                RuleSelector::on(WidgetState::DISABLED | WidgetState::CHECKED),
                RuleSelector::on(WidgetState::DISABLED | WidgetState::INDETERMINATE),
            ],
            [
                fill(disabled_checked),
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                stroke(layout.border_width, disabled_edge),
            ],
        )
        .build();
    let mut checkbox = CheckboxWidget::new(
        WidgetOrigin::Native,
        indicator,
        checkmark,
        check_label(c, hc, typography),
        check_row(c, roles, layout),
        CHECKBOX_LABEL_GAP,
        // `checkbox.disabled_opacity`: platform-facts.md (§2.5, §2.1.6)
        Some(roles.disabled_opacity),
    );
    // `checkbox.check_reveal`: windows.md E146: AnimatedAcceptVisualSource's line is drawn from its
    // start to its end
    checkbox.check_reveal = Some(MarkReveal::DrawnAlong);
    checkbox.check_reveal_transition = Some(transition(CHECK_MARK_DRAWN, motion));
    checkbox
}

/// The radio button: [`indicator`] (0.7.2 states no corners for it), a dot
/// in the accent's text colour (`checkbox.indicator_color`), [`check_label`].
/// Unselected, pressed and disabled, the circle as the check box's; selected,
/// hovered and pressed, the accent's secondary and tertiary fills. Under high
/// contrast a checked circle is `COLOR_HIGHLIGHTTEXT` in the highlight's
/// outline, its dot `COLOR_HIGHLIGHT`, and the hovered, pressed and disabled
/// circles and dots take WinUI's high-contrast brushes.
fn radio(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: Motion,
) -> RadioWidget {
    // Disabled, the dot in RadioButtonCheckGlyphFillDisabled =
    // TextOnAccentFillColorPrimary, the rest's colour (RadioButton_themeresources.xaml:153, :37,
    // set at :333; the rest's RadioButtonCheckGlyphFill, :150, :34, at microsoft-ui-xaml 8463f45),
    // drawn so, #ffffff and #000000 (windows.md W-50). Under high contrast SystemColorGrayTextColor
    // (:95); enabled, RadioButtonCheckGlyphFill = SystemColorHighlightColorBrush (:92).
    // Its size: 12 at rest, 14 hovered and disabled, 10 pressed (windows.md E1, W-50). It grows
    // and shrinks to the state's size, and is at once at the rest's again (windows.md E132).
    // Hovered and pressed, checked: RadioButtonCheckGlyphFillPointerOver and …Pressed =
    // TextOnAccentFillColorPrimaryBrush, the rest's (:151, :152; :35, :36), under high contrast
    // SystemColorButtonTextColorBrush (:93, :94).
    let dot_size = |size: f32| {
        [
            PartProp::MinSize([Some(size); 2]),
            PartProp::MaxSize([Some(size); 2]),
        ]
    };
    let grows = |along: Transition| PartProp::Transition(Some(transition(along, motion)));
    let dot = RuleBuilder::new(PartStyle::default())
        // `checkbox.indicator_color`: platform-facts.md (§2.5), a radio button's dot
        .base([fill(hc.highlight.unwrap_or(roles.accent.foreground))])
        .base(dot_size(RADIO_DOT_SIZE))
        .base([grows(AT_ONCE)])
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER | WidgetState::CHECKED)
                    .except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED | WidgetState::CHECKED)
                    .except(WidgetState::DISABLED),
            ],
            // `checkbox.indicator_color`: platform-facts.md (§2.5), a radio button's dot
            [fill(hc.button_text.unwrap_or(roles.accent.foreground))],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            dot_size(RADIO_DOT_SIZE_HOVER)
                .into_iter()
                .chain([grows(MOTION_STANDARD)]),
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            dot_size(RADIO_DOT_SIZE_PRESSED)
                .into_iter()
                .chain([grows(MOTION_STANDARD)]),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `checkbox.indicator_color`: platform-facts.md (§2.5), a radio button's dot
            [fill(hc.gray_text.unwrap_or(roles.accent.foreground))]
                .into_iter()
                .chain(dot_size(RADIO_DOT_SIZE_HOVER))
                .chain([grows(MOTION_FAST)]),
        )
        .build();
    // An unselected circle hovered keeps its outline, RadioButtonOuterEllipseStrokePointerOver =
    // ControlStrongStrokeColorDefaultBrush, the rest's (RadioButton_themeresources.xaml:135, :19;
    // rest :134, :18), under high contrast SystemColorHighlightColorBrush (:77); pressed, filled in
    // RadioButtonOuterEllipseFillPressed = ControlAltFillColorQuarternaryBrush (:140, :24) inside
    // …StrokePressed = ControlStrongStrokeColorDisabledBrush (:136, :20), under high contrast both
    // SystemColorHighlightTextColorBrush (:82, :78); disabled, outlined in …StrokeDisabled =
    // ControlStrongStrokeColorDisabledBrush (:137, :21), under high contrast SystemColorGrayTextColor
    // (:79). A selected circle hovered and pressed, filled and outlined in
    // …CheckedFillPointerOver, …CheckedStrokePointerOver = AccentFillColorSecondaryBrush (:147,
    // :143; :31, :27) and the …Pressed ones = AccentFillColorTertiaryBrush (:148, :144; :32, :28);
    // under high contrast hovered SystemColorButtonFaceColorBrush in SystemColorButtonTextColorBrush
    // (:89, :85), pressed SystemColorButtonFaceColorBrush in the same (:90, :86).
    // Disabled and checked, the circle filled and stroked in AccentFillColorDisabled
    // (RadioButtonOuterEllipseCheckedFillDisabled, …CheckedStrokeDisabled, set at
    // RadioButton_themeresources.xaml:326-330); under high contrast filled in
    // SystemColorWindowColor and stroked in SystemColorGrayTextColor (:91, :87). Checked under high
    // contrast, the circle is filled in RadioButtonOuterEllipseCheckedFill =
    // SystemColorHighlightTextColorBrush (:88) inside the highlight's outline (:84).
    let secondary = c.accent_fill.mul_alpha(ACCENT_FILL_SECONDARY_OPACITY);
    let tertiary = c.accent_fill.mul_alpha(ACCENT_FILL_TERTIARY_OPACITY);
    let unchecked_pressed = hc.highlight_text.unwrap_or(c.alt_fill_quarternary);
    let checked_pressed = hc.button_face.unwrap_or(tertiary);
    let indicator = indicator(c, hc, layout)
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [fill(hc.highlight_text.unwrap_or(c.accent_fill))],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER)
                .except(WidgetState::DISABLED)
                .except(WidgetState::CHECKED),
            [stroke(
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                layout.border_width,
                hc.highlight.unwrap_or(c.strong_stroke),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED)
                .except(WidgetState::CHECKED | WidgetState::DISABLED),
            [
                fill(unchecked_pressed),
                stroke(
                    // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                    layout.border_width,
                    hc.highlight_text.unwrap_or(c.strong_stroke_disabled),
                ),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER | WidgetState::CHECKED)
                .except(WidgetState::DISABLED),
            [
                fill(hc.button_face.unwrap_or(secondary)),
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                stroke(layout.border_width, hc.button_text.unwrap_or(secondary)),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED | WidgetState::CHECKED)
                .except(WidgetState::DISABLED),
            [
                fill(checked_pressed),
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                stroke(layout.border_width, checked_pressed),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [stroke(
                // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                layout.border_width,
                hc.gray_text.unwrap_or(c.strong_stroke_disabled),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::CHECKED),
            [
                fill(hc.window.unwrap_or(c.accent_fill_disabled)),
                stroke(
                    // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
                    layout.border_width,
                    hc.gray_text.unwrap_or(c.accent_fill_disabled),
                ),
            ],
        )
        .build();
    RadioWidget::new(
        WidgetOrigin::Native,
        indicator,
        dot,
        check_label(c, hc, typography),
        check_row(c, roles, layout),
        CHECKBOX_LABEL_GAP,
        // `checkbox.disabled_opacity`: platform-facts.md (§2.5, §2.1.6)
        Some(roles.disabled_opacity),
    )
}

/// The focus visual at `offset`: the 2px outer ring in the focus ring's
/// colour around the 1px inner one in `FocusStrokeColorInner`, under high
/// contrast `COLOR_WINDOWTEXT` around `COLOR_WINDOW` ([`HighContrast`]),
/// shown on keyboard focus only, again with its window, gone at a press.
fn focus_ring(c: &SchemeColors, roles: &ColorRoles, offset: f32) -> FocusIndicator {
    FocusIndicator {
        returns_with_window: Some(FOCUS_RING_RETURNS),
        kept_at_press: Some(FOCUS_RING_KEPT_AT_PRESS),
        ..FocusIndicator::new(
            FocusKind::Ring,
            // `defaults.focus_ring_color`: platform-facts.md (§2.1.5)
            Stroke::uniform(FOCUS_RING_WIDTH, roles.focus_ring),
            Stroke::uniform(FOCUS_RING_INNER_WIDTH, c.focus_ring_inner),
            offset,
            None,
            Some(if FOCUS_RING_KEYBOARD_ONLY {
                FocusTrigger::KeyboardOnly
            } else {
                FocusTrigger::Always
            }),
        )
    }
}

/// The focus visual round a whole control, `offset` above and below it and
/// [`CONTROL_FOCUS_RING_OFFSET_SIDES`] at its sides, its corners of `radius`.
fn control_focus(c: &SchemeColors, roles: &ColorRoles, offset: f32, radius: f32) -> PartProp {
    let mut ring = focus_ring(c, roles, offset);
    ring.offset_sides = Some(CONTROL_FOCUS_RING_OFFSET_SIDES);
    ring.corners = Some(Corners::uniform(radius));
    PartProp::Focus(Some(Arc::new(ring)))
}

/// The fills of an item in `builder`, a list row's, a sidebar item's and a
/// combo box row's: hovered and selected `SubtleFillColorSecondary`, pressed,
/// and selected under the pointer, `SubtleFillColorTertiary`, selected and
/// pressed the first again (windows.md E10, E14, W-24, W-56); under high
/// contrast the highlight in each (windows.md, *High contrast*).
fn item_fills<M: Default>(
    builder: RuleBuilder<PartStyle, PartProp, M>,
    c: &SchemeColors,
    hc: &HighContrast,
) -> RuleBuilder<PartStyle, PartProp, M> {
    let secondary = hc.highlight.unwrap_or(c.subtle_fill);
    let tertiary = hc.highlight.unwrap_or(c.subtle_fill_pressed);
    let on = |states: WidgetState| RuleSelector::on(states).except(WidgetState::DISABLED);
    builder
        .rule(on(WidgetState::HOVER), [fill(secondary)])
        .rule(on(WidgetState::PRESSED), [fill(tertiary)])
        .rule(RuleSelector::on(WidgetState::SELECTED), [fill(secondary)])
        .rule(
            on(WidgetState::SELECTED | WidgetState::HOVER),
            [fill(tertiary)],
        )
        .rule(
            on(WidgetState::SELECTED | WidgetState::PRESSED),
            [fill(secondary)],
        )
}

/// The bar at the start of a selected item, in `color`, at the edge of the
/// item's fill (windows.md E13 to E15).
fn selection_bar<M: Default>(
    corner_radius: f32,
    color: Color,
) -> RuleBuilder<PartStyle, PartProp, M> {
    RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([Some(SELECTION_BAR_WIDTH), Some(SELECTION_BAR_HEIGHT)]),
            corners(corner_radius),
        ])
        .rule(RuleSelector::on(WidgetState::SELECTED), [fill(color)])
}

/// The text of an item [`item_fills`] fills: `text` hovered and selected,
/// `pressed` pressed, `disabled` disabled; under high contrast the button text
/// at rest and the highlight's text on the highlight (windows.md, *High
/// contrast*).
fn item_texts<M: Default>(
    body: &TextStyle,
    hc: &HighContrast,
    text: Color,
    pressed: Color,
    disabled: Color,
) -> RuleBuilder<TextStyle, TextProp, M> {
    let on = |states: WidgetState| RuleSelector::on(states).except(WidgetState::DISABLED);
    let marked = TextProp::Color(hc.highlight_text.unwrap_or(text));
    RuleBuilder::new(label(body, Some(hc.button_text.unwrap_or(text))))
        .rule(on(WidgetState::HOVER), [marked.clone()])
        .rule(RuleSelector::on(WidgetState::SELECTED), [marked])
        .rule(
            on(WidgetState::PRESSED),
            [TextProp::Color(hc.highlight_text.unwrap_or(pressed))],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(disabled)],
        )
}

/// The list or table view: the window's background (0.7.2's
/// `list.background_color` where unstated, `resolve_safety_nets`), without an
/// outline, corners or a shadow (windows.md D10, X9); rows of a least height,
/// padded (spec §5, `L4`: WinUI's `ListViewItem` pads its content), alternate
/// ones as the others (D18); the highlight of [`item_fills`]; the window's
/// text, which a hovered and a selected row keep (`list.hover_text_color`,
/// `list.selection_text_color`), the faded text on a disabled row; headers in
/// the window's background; the grid in the default border colour (0.7.2:
/// `list.grid_color` is `defaults.border.color` where unstated). 0.7.2
/// states no header height and no header separator. A row's focus ring is
/// `ListViewItem`'s, inside the row ([`focus_ring`]).
fn list(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    direction: Direction,
) -> ListWidget {
    let container = RuleBuilder::new(PartStyle::default())
        // `list.background_color`: platform-facts.md (§2.15, §2.1.3)
        .base(roles.window.background.map(fill))
        .base([
            PartProp::Stroke(Stroke::None),
            PartProp::Corners(Corners::NONE),
            PartProp::Shadows(None),
            // No room at its edges, no ring, the focus being shown on the row, and no look of
            // its own to change (windows.md E139).
            PartProp::Padding(Edges::ZERO),
            PartProp::Focus(None),
            PartProp::Transition(Some(AT_ONCE)),
        ])
        .build();
    let row = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Padding(physical_edges(
                Edges::new(
                    LIST_ROW_PADDING_VERTICAL,
                    LIST_ROW_PADDING_RIGHT,
                    LIST_ROW_PADDING_VERTICAL,
                    LIST_ROW_PADDING_LEFT,
                ),
                direction,
            )),
            PartProp::MinSize([None, Some(LIST_ROW_HEIGHT)]),
            // ListViewItem's focus visual: FocusVisualPrimaryBrush = FocusStrokeColorOuterBrush,
            // FocusVisualSecondaryBrush = FocusStrokeColorInnerBrush (ListViewItem_themeresources.xaml:181,
            // :182; :29, :30 at microsoft-ui-xaml 8463f45), under high contrast
            // SystemColorWindowTextColor and SystemColorWindowColor (:94, :95), the global ring's.
            PartProp::Focus(Some(Arc::new(focus_ring(
                c,
                roles,
                LIST_ROW_FOCUS_RING_OFFSET,
            )))),
        ])
        .build();
    // ListViewItem's presenter: ControlCornerRadius, 4 in at the sides, 2 above and below
    // (windows.md E13, W-65).
    let highlight = item_fills(
        RuleBuilder::new(PartStyle::default()).base([
            // `defaults.border.corner_radius`: platform-facts.md (§2.1.6), ControlCornerRadius as
            // `ListViewItemCornerRadius` (windows-rows.md W-24)
            corners(layout.corner_radius),
            PartProp::Margin(LIST_HIGHLIGHT_MARGIN),
            // No outline in any state, and each state's fill at once (windows.md E132, E139).
            PartProp::Stroke(Stroke::None),
            PartProp::Transition(Some(AT_ONCE)),
        ]),
        c,
        hc,
    )
    .build();
    // `list.hover_text_color`: ListViewItemForegroundPointerOver = TextFillColorPrimary
    // (ListViewItem_themeresources.xaml:176 at microsoft-ui-xaml 8463f45), the window's text;
    // `selection_text_color`: platform-facts.md (§2.15), ListViewItemForegroundSelected =
    // TextFillColorPrimary, the window's text; each stated for its state (spec §2, `from_state`).
    // Under high contrast the button text at rest, the highlight's text in these states
    // (windows.md, *High contrast*).
    let text = typography.body.color;
    let item_label = item_texts(&typography.body, hc, text, text, c.list_disabled_text).build();
    let header = RuleBuilder::new(PartStyle::default())
        .base([fill(c.window_background)])
        .build();
    let mut list = ListWidget::new(
        WidgetOrigin::Native,
        container,
        row,
        highlight,
        item_label,
        header,
        RuleBuilder::new(label(&typography.body, None)).build(),
        RuleBuilder::new(PartStyle::default()).build(),
        // `list.grid_color`: platform-facts.md (§2.15, §2.1.3)
        roles.window.border.unwrap_or(c.window_border),
    );
    // ListViewItemSelectionIndicatorBrush, the same hovered and pressed, and …DisabledBrush
    // (ListViewItem_themeresources.xaml at microsoft-ui-xaml 2.7.2).
    list.selection_indicator = selection_bar(
        SELECTION_BAR_CORNER_RADIUS,
        hc.highlight_text.unwrap_or(c.accent_fill),
    )
    .rule(
        RuleSelector::on(WidgetState::SELECTED | WidgetState::DISABLED),
        [fill(hc.gray_text.unwrap_or(c.accent_fill_disabled))],
    )
    .build();
    // windows.md E35 to E44
    list.interaction = Some(ListInteraction::WinUiListView);
    list
}

/// The tree view: `TreeViewItem`'s rows, lower than a list's, its text in the
/// window's secondary text pressed and the disabled text disabled (windows.md
/// E150, E151); the arrow in the row's text's colour in every state, in its
/// box, which takes the press of any button and lies inside the row's
/// highlight; no branch lines, and everything at once (E152 to E154).
///
/// The row's fills are a list's ([`item_fills`]) but for a selected row's in
/// a disabled tree, which has none, and the bar at a selected row's start is
/// in the disabled text's colour there (`TreeViewItemBackgroundSelectedDisabled`,
/// `TreeViewItemSelectionIndicatorForegroundDisabled`,
/// TreeView_themeresources.xaml at microsoft-ui-xaml 2.7.2; E150, E152).
///
/// Under high contrast no fill marks a row but its outline and its text: it
/// is filled with the window's colour, selected and hovered or pressed with
/// the button's face, in an outline of the highlight hovered or selected, of
/// the button text selected and hovered, and of the fill else, a disabled
/// selected one's the grey text; its text and its arrow are the highlight
/// hovered, pressed or selected and the button text at rest and selected and
/// hovered or pressed; the bar is the highlight, hovered and pressed the
/// button text (`TreeViewItemBackground…`, `…BorderBrush…`, `…Foreground…`,
/// `…SelectionIndicatorForeground…`, the same file; E151).
fn tree(
    c: &SchemeColors,
    hc: &HighContrast,
    typography: &Typography,
    direction: Direction,
) -> TreeWidget {
    let on = |states: WidgetState| RuleSelector::on(states).except(WidgetState::DISABLED);
    let disabled = RuleSelector::on(WidgetState::DISABLED);
    let selected_disabled = RuleSelector::on(WidgetState::SELECTED | WidgetState::DISABLED);
    let [selected_hover, selected_pressed] =
        [WidgetState::HOVER, WidgetState::PRESSED].map(|state| on(WidgetState::SELECTED | state));
    // The colour of the row's text and of its arrow.
    let text = hc.button_text.unwrap_or(c.window_foreground);
    let marked = hc.highlight.unwrap_or(c.window_foreground);
    let inks = [
        (on(WidgetState::HOVER), marked),
        (on(WidgetState::SELECTED), marked),
        (
            on(WidgetState::PRESSED),
            hc.highlight.unwrap_or(c.window_foreground_muted),
        ),
        (selected_hover, text),
        (
            selected_pressed,
            hc.button_text.unwrap_or(c.window_foreground_muted),
        ),
        (disabled, c.disabled_text),
    ];
    let arrow = RuleBuilder::new(IconStyle::default()).base([
        IconProp::Size(TREE_ARROW_SIZE),
        IconProp::StrokeWidth(Some(TREE_ARROW_STROKE_WIDTH)),
        IconProp::Color(text),
    ]);
    let arrow = inks
        .iter()
        .fold(arrow, |arrow, &(states, ink)| {
            arrow.rule(states, [IconProp::Color(ink)])
        })
        .build();
    let inset = if hc.active() {
        HIGH_CONTRAST_TREE_INSET
    } else {
        0.0
    };
    let arrow_button = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([
                Some(TREE_ARROW_BUTTON_WIDTH),
                Some(TREE_CONTENT_HEIGHT.max(typography.body.line_height)),
            ]),
            PartProp::Margin(physical_edges(
                Edges::new(0.0, 0.0, 0.0, TREE_ARROW_BUTTON_INSET + inset),
                direction,
            )),
        ])
        .build();
    let mut tree = TreeWidget::new(WidgetOrigin::Native, arrow, arrow_button);
    tree.row = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([None, Some(TREE_ROW_HEIGHT + 2.0 * inset)]),
            PartProp::PaddingSides(
                Edges::new(
                    TREE_ROW_PADDING.top + inset,
                    0.0,
                    TREE_ROW_PADDING.bottom + inset,
                    0.0,
                ),
                EdgeFlags::TOP | EdgeFlags::BOTTOM,
            ),
        ])
        .build();
    let highlight = RuleBuilder::new(PartStyle::default());
    tree.highlight = if hc.active() {
        let ground = hc.window.unwrap_or(c.window_background);
        let face = hc.button_face.unwrap_or(ground);
        let outline = |color| stroke(HIGH_CONTRAST_TREE_BORDER_WIDTH, color);
        highlight
            .base([fill(ground), outline(ground)])
            .rule(on(WidgetState::HOVER), [outline(marked)])
            .rule(on(WidgetState::PRESSED), [outline(ground)])
            .rule(on(WidgetState::SELECTED), [outline(marked)])
            .rule(selected_hover, [fill(face), outline(text)])
            .rule(selected_pressed, [fill(face), outline(face)])
            .rule(selected_disabled, [outline(c.disabled_text)])
    } else {
        highlight.rule(selected_disabled, [PartProp::Fill(Paint::None)])
    }
    .build();
    tree.selection_indicator = selection_bar(
        TREE_SELECTION_BAR_CORNER_RADIUS,
        hc.highlight.unwrap_or(c.accent_fill),
    )
    .base(hc.active().then(|| {
        let beside = physical_edges(
            Edges::new(0.0, 0.0, 0.0, HIGH_CONTRAST_TREE_BORDER_WIDTH),
            direction,
        );
        PartProp::MarginSides(
            beside,
            match direction {
                Direction::Ltr => EdgeFlags::LEFT,
                Direction::Rtl => EdgeFlags::RIGHT,
            },
        )
    }))
    .rules(
        hc.button_text
            .map(|_| [selected_hover, selected_pressed])
            .into_iter()
            .flatten(),
        [fill(text)],
    )
    .rule(selected_disabled, [fill(c.disabled_text)])
    .build();
    let item_label = RuleBuilder::new(TextStyle::default()).base([TextProp::Color(text)]);
    tree.item_label = inks
        .iter()
        .fold(item_label, |label, &(states, ink)| {
            label.rule(states, [TextProp::Color(ink)])
        })
        .build();
    tree.indent = Some(TREE_INDENT);
    tree.arrow_gap = Some(TREE_ARROW_GAP);
    tree.arrow_shape = Some(mark_line(TREE_ARROW_MARK_LINE));
    // `tree.arrow_mirrored`: windows-rows.md W-152: the closed arrow keeps its direction
    tree.arrow_mirrored = Some(false);
    // `tree.toggles_at_press`: windows.md E153
    tree.toggles_at_press = Some(true);
    // `tree.highlight_after_arrow`: windows.md E150 to E152
    tree.highlight_after_arrow = Some(false);
    // `tree.rows_transition`: windows.md E154
    tree.rows_transition = Some(AT_ONCE);
    tree
}

/// The parts `builder` sizes across their orientation: `thickness` wide on a
/// vertical bar and tall on a horizontal one.
fn across(
    builder: RuleBuilder<PartStyle, PartProp>,
    thickness: f32,
) -> RuleBuilder<PartStyle, PartProp> {
    across_in(builder, WidgetState::NONE, thickness)
}

/// [`across`] in `states` alone.
fn across_in(
    builder: RuleBuilder<PartStyle, PartProp>,
    states: WidgetState,
    thickness: f32,
) -> RuleBuilder<PartStyle, PartProp> {
    builder
        .rule(
            RuleSelector::on(states).orientation(Orientation::Vertical),
            [
                PartProp::MinSize([Some(thickness), None]),
                PartProp::MaxSize([Some(thickness), None]),
            ],
        )
        .rule(
            RuleSelector::on(states).orientation(Orientation::Horizontal),
            [
                PartProp::MinSize([None, Some(thickness)]),
                PartProp::MaxSize([None, Some(thickness)]),
            ],
        )
}

/// The scroll bar: a handle in `ControlStrongFillColorDefault`, the same
/// hovered and pressed, and `…Disabled` disabled (windows.md D11 to D13), a
/// 2 px indicator while the pointer is not on the bar and 6 px wide with it
/// there (`HOVER_WITHIN`; E32); a transparent groove, filled while the pointer
/// is on the bar (E3, R8). Each of an exact thickness across the bar. Under
/// high contrast the handle is the button text, hovered and pressed too, as
/// the thumb's templates have no state for either, disabled the grey text, and
/// the filled groove the window's colour (`ScrollBarTrackFillPointerOver`,
/// ScrollBar_themeresources.xaml at microsoft-ui-xaml 2.7.2; windows.md, *High
/// contrast*), in the button text's outline (windows-rows.md W-123), which
/// the groove has under high contrast alone. The handle has no outline and no
/// shadow. The bar waits before it widens and before it narrows again
/// (windows.md E132, E135). The groove stands 1 in from its view's edge and
/// ends 1 before its view's ends (windows-rows.md W-158) and keeps at each
/// the room of the bar's arrow, which the model does not hold; the handle's
/// transparent stroke is the handle's own (W-133).
/// It overlays the content where `overlay`.
fn scrollbar(
    c: &SchemeColors,
    hc: &HighContrast,
    groove_width: f32,
    min_thumb_length: f32,
    overlay: bool,
    motion: Motion,
    direction: Direction,
) -> ScrollbarWidget {
    let along = |change: Transition| PartProp::Transition(Some(transition(change, motion)));
    let pointer = || RuleSelector::on(WidgetState::HOVER_WITHIN).except(WidgetState::DISABLED);
    let track = across(
        RuleBuilder::new(PartStyle::default()).base([
            fill(SUBTLE_FILL_TRANSPARENT),
            corners(SCROLLBAR_GROOVE_CORNER_RADIUS),
            PartProp::Stroke(Stroke::None),
            along(SCROLLBAR_GROOVE_LEAVES),
        ]),
        groove_width,
    )
    .rule(
        pointer(),
        [fill(c.acrylic_fill), along(SCROLLBAR_GROOVE_COMES)],
    )
    .rules(
        hc.button_text.map(|_| pointer()),
        hc.button_text
            .map(|color| stroke(HIGH_CONTRAST_SCROLLBAR_GROOVE_BORDER_WIDTH, color)),
    );
    let track = from_the_ends(track, SCROLLBAR_GROOVE_MARGIN);
    let track = from_the_edge(
        track,
        RuleSelector::on(WidgetState::NONE),
        SCROLLBAR_GROOVE_MARGIN,
        direction,
    );
    let track = room_at_the_ends(track, SCROLLBAR_ARROW_LENGTH).build();
    let thumb = across(
        RuleBuilder::new(PartStyle::default()).base([
            fill(c.strong_fill),
            corners(SCROLLBAR_CORNER_RADIUS),
            PartProp::Stroke(Stroke::None),
            PartProp::Shadows(None),
            along(SCROLLBAR_NARROWS),
        ]),
        SCROLLBAR_INDICATOR_WIDTH,
    );
    let thumb = from_the_edge(
        thumb,
        RuleSelector::on(WidgetState::NONE),
        SCROLLBAR_THUMB_MARGIN,
        direction,
    );
    let thumb = from_the_ends(thumb, SCROLLBAR_THUMB_END_MARGIN);
    let thumb = across_in(thumb, WidgetState::HOVER_WITHIN, SCROLLBAR_THUMB_WIDTH)
        .rule(pointer(), [along(SCROLLBAR_WIDENS)])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(c.strong_fill_disabled)],
        )
        .build();
    let mut scrollbar = ScrollbarWidget::new(
        WidgetOrigin::Native,
        track,
        thumb,
        min_thumb_length,
        overlay,
    );
    // `scrollbar.reveal`: windows.md E93; windows-rows.md W-55, W-99 (measured): a move of the
    // pointer in the view and a scroll each show the bar
    scrollbar.reveal = Some(ScrollbarReveal::ScrollOrPointer);
    scrollbar
}

/// The tooltip: the tooltip's colours in the flyout's outline (windows.md X3)
/// at the default radius and width (`resolve_border_inheritance`), with its
/// shadow, under high contrast none, padded and of a greatest width, fading in
/// and out; its text [`tooltip_text`]'s.
fn tooltip(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    layout: &LayoutMetrics,
    motion: Motion,
    text: TextStyle,
) -> TooltipWidget {
    let mut panel = PartStyle::default();
    // `tooltip.background_color`, `tooltip.border.corner_radius`: platform-facts.md (§2.7, §2.1.6)
    for prop in roles.tooltip.background.map(fill).into_iter().chain([
        corners(layout.corner_radius),
        PartProp::Padding(Edges::new(
            TOOLTIP_PADDING_TOP,
            TOOLTIP_PADDING_HORIZONTAL,
            TOOLTIP_PADDING_BOTTOM,
            TOOLTIP_PADDING_HORIZONTAL,
        )),
        PartProp::MaxSize([Some(TOOLTIP_MAX_WIDTH), None]),
        // `tooltip.border.line_width`: platform-facts.md (§2.7, §2.1.6)
        stroke(layout.border_width, c.flyout_stroke),
        popup_shadows(hc, &c.tooltip_shadow),
        PartProp::Transition(Some(transition(TOOLTIP_FADE, motion))),
    ]) {
        panel.apply(&prop);
    }
    let mut tooltip = TooltipWidget::new(WidgetOrigin::Native, panel, text);
    tooltip.exit_transition = Some(transition(TOOLTIP_FADE, motion));
    tooltip.glides = Some(TOOLTIP_GLIDES);
    // `tooltip.dismissal`: windows-rows.md W-125, W-126: the service closes it at the press that
    // captures the pointer, at Ctrl alone, as the control moves and as the focus leaves it
    tooltip.dismissal = Some(TooltipDismissal::WinUiToolTip);
    tooltip
}

/// The tooltip's text: the UI font at its own size, with the system's tooltip
/// font `os` laid over it (0.7.2's `tooltip.font`), in the tooltip's text (the
/// window's text, under high contrast the window text, [`roles`]).
fn tooltip_text(
    roles: &ColorRoles,
    typography: &Typography,
    units: FontUnits,
    os: Option<&OsFont>,
) -> TextStyle {
    laid_over(
        sized(
            // `tooltip.font.color`: platform-facts.md (§2.7)
            label(&typography.body, roles.tooltip.foreground),
            FontSize::Pt(TOOLTIP_FONT_SIZE_PT),
            units,
        ),
        os,
        units,
    )
}

/// The window: its frame in the window's background (0.7.2:
/// `window.background_color` is `defaults.background_color` where unstated)
/// with the default border, its colour and width, the large corners
/// (`resolve_border_inheritance`; the default shadow, which is on), none where
/// it is maximized (windows.md E99; of a snapped one, whose corners are square
/// too, no source read says whether its shadow stays, so `tiled` is unstated);
/// the title bar, active or not, in the window's background, Mica's solid
/// fallback; the title in `title_font` (the UI font at its own size with the
/// system's title font laid over it, 0.7.2's `window.title_bar_font`), in its
/// own colour, active or not (E8). Under high contrast the title bar is the
/// window colour and the title the button text ([`HighContrast`]). An active
/// window's title bar takes what `title_bar`, the system's own colours of it,
/// states: the accent under white text where the user has the accent on title
/// bars; an inactive one does not change (windows.md V13, W-86, W-97).
fn window(
    c: &SchemeColors,
    roles: &ColorRoles,
    title_font: TextStyle,
    layout: &LayoutMetrics,
    active: bool,
    title_bar: Option<SurfaceColors>,
) -> WindowChrome {
    let mut frame = PartStyle::default();
    // `window.background_color`, `window.border.line_width`, `window.border.corner_radius`:
    // platform-facts.md (§2.2, §2.1.6)
    for prop in roles
        .window
        .background
        .map(fill)
        .into_iter()
        .chain(border(roles, layout.border_width))
        .chain([corners(layout.corner_radius_lg)])
    {
        frame.apply(&prop);
    }
    let system = title_bar.filter(|_| active);
    let mut title_bar = PartStyle::default();
    // `window.background_color`: platform-facts.md (§2.2), behind the title where the system names
    // no title bar's colour
    if let Some(prop) = system
        .and_then(|s| s.background)
        .or(roles.window.background)
        .map(fill)
    {
        title_bar.apply(&prop);
    }
    let title_color = match system.and_then(|s| s.foreground) {
        Some(color) => color,
        None if active => c.title,
        None => c.inactive_title,
    };
    let mut frame_maximized = frame.clone();
    frame_maximized.apply(&PartProp::Corners(Corners::NONE));
    // No line between the bar and the page, maximized neither (windows-rows.md W-124, W-135,
    // measured).
    title_bar.apply(&PartProp::Stroke(Stroke::None));
    // A maximized window's bar has the frame's square corners (windows.md E99).
    let mut title_bar_maximized = title_bar.clone();
    title_bar_maximized.apply(&PartProp::Corners(Corners::NONE));
    title_bar_maximized.apply(&PartProp::MinSize([
        None,
        Some(WINDOW_TITLE_BAR_MAXIMIZED_HEIGHT),
    ]));
    title_bar.apply(&PartProp::MinSize([None, Some(WINDOW_TITLE_BAR_HEIGHT)]));
    let mut window = WindowChrome::new(
        WidgetOrigin::Native,
        None,
        frame,
        frame_maximized,
        title_bar,
        title_bar_maximized,
        PartStyle::default(),
        label(&title_font, Some(title_color)),
        RuleBuilder::new(PartStyle::default()).build(),
        RuleBuilder::new(IconStyle::default()).build(),
    );
    // After the window's icon (windows-rows.md W-124, measured).
    window.title_align = Some(TitleAlign::Start);
    window
}

/// The text field, and with `padding` and no least height the text area
/// (0.7.2's `text_area.border` takes the field's colour, radius, width and
/// shadow where unstated, `resolve_widget_to_widget`):
/// `ControlFillColorDefault` in the elevation border's colour
/// ([`elevation_border`]) at the default radius and width
/// (`resolve_border_inheritance`), outside the fill (`InnerBorderEdge`), no
/// shadow and no focus ring; hovered, the same outline
/// (`input.hover_border_color`) round its own fill; focused,
/// `ControlFillColorInputActive` over a line below in the accent's fill
/// ([`focused_stroke`]); disabled, the disabled fill; the
/// window's text, its own disabled colour; the placeholder in the muted
/// text. Under high contrast the fill is the button face, the text the
/// button text, the outline the button text and hovered the highlight where
/// no palette `palette` is kept under high contrast ([`unless_palette`]), the
/// placeholder the window text and the focused outline the mapping's accent
/// fill ([`HighContrast::focused_outline`]).
#[allow(
    clippy::too_many_arguments,
    reason = "the colours, the high-contrast ones and the palette over them, the typography, the layout, and the text field's or the text area's own padding and height"
)]
fn input(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    palette: Option<&Palette>,
    typography: &Typography,
    layout: &LayoutMetrics,
    padding: Edges,
    min_height: Option<f32>,
) -> InputWidget {
    // TextControlBorderBrush = TextControlElevationBorderBrush, its three sides
    // (`elevation_stroke`), as disabled TextControlBorderBrushDisabled =
    // ControlStrokeColorDefaultBrush (TextBox_themeresources.xaml:134, :137 / :27, :30 at
    // microsoft-ui-xaml 8463f45); under high contrast SystemColorButtonTextColor, the button
    // text (TextBox_themeresources.xaml:87 > generic.xaml:2041 at microsoft-ui-xaml 2.5.1;
    // `docs/todo_v0.7.1_model-completeness-spike-w-coverage.md` on `v0.8.0-rc1`, row
    // TextControlBorderBrush), not the window text the default border is.
    let rest_border = unless_palette(hc.button_text, palette).or(elevation_border(c, hc, roles));
    // Its edge, at rest and in every state but disabled, the bottom side
    // (`text_elevation_edge`): TextControlBorderBrushDisabled is flat, the base's outline.
    let elevated = neutral_elevation(
        c,
        hc,
        // `input.border.line_width`: platform-facts.md (§2.4, §2.1.6)
        layout.border_width,
        ElevationEdge::Bottom,
        c.text_elevation_edge,
    );
    let field = RuleBuilder::new(PartStyle::default())
        .base([fill(hc.button_face.unwrap_or(c.control_fill))])
        // `input.border.line_width`: platform-facts.md (§2.4, §2.1.6)
        .base(rest_border.map(|color| outside_stroke(layout.border_width, color)))
        .base([
            // `input.border.corner_radius`: platform-facts.md (§2.4, §2.1.6)
            corners(layout.corner_radius),
            // `input.border.shadow_enabled`: platform-facts.md (§2.4): no shadow
            PartProp::Shadows(None),
            // A text box never shows the system's focus ring (windows.md E91, W-51).
            PartProp::Focus(None),
            PartProp::Padding(padding),
            // each state's look at once (windows.md E132)
            PartProp::Transition(Some(AT_ONCE)),
        ])
        .base(min_height.map(|height| PartProp::MinSize([None, Some(height)])))
        .rules(
            elevated
                .as_ref()
                .map(|_| RuleSelector::on(WidgetState::NONE).except(WidgetState::DISABLED)),
            elevated.clone(),
        );
    // `input.hover_border_color`: TextControlBorderBrushPointerOver is the rest brush,
    // TextControlElevationBorderBrush (TextBox_themeresources.xaml:135, :134 at microsoft-ui-xaml
    // 8463f45), its three sides (`elevation_stroke`); under high contrast
    // SystemColorHighlightColor (TextBox_themeresources.xaml:88 > generic.xaml:2072 at
    // microsoft-ui-xaml 2.5.1; `docs/todo_v0.7.1_model-completeness-spike-w-coverage.md` on
    // `v0.8.0-rc1`, row TextControlBorderBrushPointerOver); stated for `HOVER` (spec §2,
    // `from_state`). Pressed, the same: the TextBox has no Pressed state (:255, :256, :275, :291),
    // so under the pressing pointer it is PointerOver; the click focuses it (FOCUSED). The source
    // gives the hovered outline under high contrast as the highlight alone; where the system states
    // none, or a palette is kept, it is the rest outline, as PointerOver is outside high contrast.
    let hover_border = unless_palette(hc.highlight, palette).or(rest_border);
    let field = field
        .rules(
            hover_border.into_iter().flat_map(|_| {
                [
                    RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                    RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                ]
            }),
            // `input.border.line_width`: platform-facts.md (§2.4, §2.1.6)
            hover_border.map(|color| outside_stroke(layout.border_width, color)),
        )
        // TextControlBackgroundPointerOver = ControlFillColorSecondary (windows.md X12), under
        // high contrast the button face, as at rest.
        .rules(
            [WidgetState::HOVER, WidgetState::PRESSED]
                .map(|state| RuleSelector::on(state).except(WidgetState::DISABLED)),
            [fill(hc.button_face.unwrap_or(c.control_fill_hover))],
        )
        .rules(
            elevated.iter().flat_map(|_| {
                [WidgetState::HOVER, WidgetState::PRESSED]
                    .map(|state| RuleSelector::on(state).except(WidgetState::DISABLED))
            }),
            elevated.clone(),
        )
        .rule(
            RuleSelector::on(WidgetState::FOCUSED),
            [
                fill(c.input_active_fill),
                // `input.border.line_width`: platform-facts.md (§2.4, §2.1.6)
                hc.focused_outline.map_or_else(
                    || focused_stroke(layout.border_width, c.elevation_stroke, c.accent_fill),
                    |color| outside_stroke(layout.border_width, color),
                ),
            ],
        )
        // Disabled, under high contrast TextControlBorderBrushDisabled = SystemColorGrayTextColor
        // (windows.md D35).
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            std::iter::once(fill(hc.button_face.unwrap_or(c.control_fill_disabled))).chain(
                // `input.border.line_width`: platform-facts.md (§2.4, §2.1.6)
                unless_palette(hc.gray_text, palette)
                    .map(|color| outside_stroke(layout.border_width, color)),
            ),
        )
        .build();
    // Hovered and pressed, the text as at rest: TextControlForegroundPointerOver =
    // TextFillColorPrimary, the rest brush (TextBox_themeresources.xaml:139, :138 at
    // microsoft-ui-xaml 8463f45), and the TextBox has no Pressed state (:255-291).
    let text_color = hc.button_text.unwrap_or(c.window_foreground);
    let text = RuleBuilder::new(label(&typography.body, Some(text_color)))
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [TextProp::Color(text_color)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.input_disabled_text)],
        )
        .build();
    let placeholder = RuleBuilder::new(TextStyle::default())
        .base([TextProp::Color(
            hc.window_text.unwrap_or(c.window_foreground_muted),
        )])
        // It is drawn in the box's own font, so on the text's baseline and with nothing between two
        // lines (windows-rows.md W-122).
        .base(
            typography
                .body
                .centre_baseline
                .map(TextProp::CentreBaseline),
        )
        .base(typography.body.line_gap.map(TextProp::LineGap))
        .build();
    let mut input = InputWidget::new(
        WidgetOrigin::Native,
        field,
        text,
        placeholder,
        // DescriptionPresenter, in the box's own font and one colour in every state (windows.md
        // E136).
        RuleBuilder::new(label(&typography.body, Some(c.description_text))).build(),
        // `input.disabled_opacity`: platform-facts.md (§2.4, §2.1.6)
        Some(roles.disabled_opacity),
    );
    // `input.interaction`, `text_area.interaction`: windows.md E62 to E65, E67
    input.interaction = Some(InputInteraction::WinUiTextBox);
    input
}

/// The link: a transparent background, at rest and under the pointer; the
/// link colour (0.7.2: `link.font.color` and `visited_text_color` are
/// `defaults.link_color` where unstated), underlined; its hovered and
/// pressed colours `states`, the pressed one of [`lay_accent_over`],
/// where given (a palette's link has none: spec §6, step 2); its disabled
/// colour.
fn link(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    states: Option<(Color, Color)>,
) -> LinkWidget {
    let container = RuleBuilder::new(PartStyle::default())
        .base([fill(LINK_BACKGROUND)])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(LINK_BACKGROUND)],
        )
        .build();
    let mut label =
        // `link.font.color`: platform-facts.md (§2.28)
        RuleBuilder::with_exclusive(label(&typography.body, Some(roles.link)), PRESSED_HOVER).base(
            [TextProp::Decoration(TextDecoration {
                kind: LINK_DECORATION,
                color: None,
                thickness: None,
            })],
        );
    if let Some((hover, pressed)) = states {
        label = label
            .rule(
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                [TextProp::Color(hover)],
            )
            .rule(
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                [TextProp::Color(pressed)],
            );
    }
    let label = label
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.link_disabled)],
        )
        .build();
    LinkWidget::new(WidgetOrigin::Native, container, label)
}

/// The slider: a groove in `ControlStrongFillColorDefault` of an exact
/// thickness, its filled part in the accent's fill, each with its disabled
/// colour; the handle in its own colour and the elevation border, of an exact
/// diameter; the dot in it in the accent's fills, larger hovered and smaller
/// pressed (X10), which grows and shrinks to each state's size; the focus ring
/// round the whole control (E6); tick marks in the groove's colour, the button
/// text under high contrast, apart from the groove (E135).
fn slider(c: &SchemeColors, hc: &HighContrast, roles: &ColorRoles, motion: Motion) -> SliderWidget {
    let track_height = if hc.active() {
        HIGH_CONTRAST_SLIDER_TRACK_HEIGHT
    } else {
        SLIDER_TRACK_HEIGHT
    };
    let track = across(
        RuleBuilder::new(PartStyle::default()).base([
            fill(c.strong_fill),
            corners(SLIDER_TRACK_CORNER_RADIUS),
            PartProp::Stroke(Stroke::None),
        ]),
        track_height,
    )
    .rule(
        RuleSelector::on(WidgetState::DISABLED),
        [fill(c.strong_fill_disabled)],
    )
    .build();
    // The filled part is a rectangle like the whole groove's, of the same corners; neither has a
    // line (windows.md E135).
    let active_track = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.accent_fill),
            corners(SLIDER_TRACK_CORNER_RADIUS),
            PartProp::Stroke(Stroke::None),
        ])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(hc.gray_text.unwrap_or(c.accent_fill_disabled))],
        )
        .build();
    // Hovered and pressed, the outer thumb as at rest: SliderOuterThumbBackground has no
    // PointerOver or Pressed variant (Slider_themeresources.xaml:123, Border :198 at
    // microsoft-ui-xaml 8463f45); what changes is the inner ellipse (:119-120). Its edge,
    // SliderThumbBorderBrush = ControlElevationBorderBrush, under high contrast the button text
    // (Slider_themeresources.xaml at microsoft-ui-xaml 2.7.2; windows.md W-10).
    let edge = hc
        .button_text
        .map(|color| outside_stroke(SLIDER_THUMB_BORDER_WIDTH, color))
        .or(control_elevation(c, hc, SLIDER_THUMB_BORDER_WIDTH));
    let thumb = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.slider_thumb),
            PartProp::MinSize([Some(SLIDER_THUMB_DIAMETER); 2]),
            PartProp::MaxSize([Some(SLIDER_THUMB_DIAMETER); 2]),
            // No shadow; no ring of its own, the ring being the whole control's; the same look in
            // every state (windows.md E132, E135).
            corners(SLIDER_THUMB_CORNER_RADIUS),
            PartProp::Shadows(None),
            PartProp::Focus(None),
            PartProp::Transition(Some(AT_ONCE)),
        ])
        .base(edge)
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [fill(c.slider_thumb)],
        )
        .build();
    // SliderThumbBackground, …PointerOver, …Pressed and …Disabled: the accent's fills, under high
    // contrast the button text, the highlight, the link's colour and the grey text
    // (Slider_themeresources.xaml at microsoft-ui-xaml 2.7.2).
    let dot = |diameter: f32, color: Color, along: Transition| {
        [
            fill(color),
            PartProp::MinSize([Some(diameter); 2]),
            PartProp::MaxSize([Some(diameter); 2]),
            PartProp::Transition(Some(transition(along, motion))),
        ]
    };
    let thumb_dot = RuleBuilder::new(PartStyle::default())
        .base(dot(
            SLIDER_DOT_DIAMETER,
            hc.button_text.unwrap_or(c.accent_fill),
            MOTION_FAST,
        ))
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            dot(
                SLIDER_DOT_DIAMETER_HOVER,
                hc.highlight
                    .unwrap_or(c.accent_fill.mul_alpha(ACCENT_FILL_SECONDARY_OPACITY)),
                MOTION_STANDARD,
            ),
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            dot(
                SLIDER_DOT_DIAMETER_PRESSED,
                hc.hotlight
                    .unwrap_or(c.accent_fill.mul_alpha(ACCENT_FILL_TERTIARY_OPACITY)),
                MOTION_STANDARD,
            ),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            dot(
                SLIDER_DOT_DIAMETER_HOVER,
                hc.gray_text.unwrap_or(c.accent_fill_disabled),
                MOTION_FAST,
            ),
        )
        .build();
    // SliderTickBarFill = ControlStrongFillColorDefault, under high contrast the button text;
    // disabled …FillDisabled, there the grey text (windows.md E135).
    let tick = RuleBuilder::new(PartStyle::default())
        .base([fill(hc.button_text.unwrap_or(c.strong_fill))])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(hc.gray_text.unwrap_or(c.strong_fill_disabled))],
        )
        .rule(
            RuleSelector::on(WidgetState::NONE).orientation(Orientation::Horizontal),
            [
                PartProp::Margin(Edges::new(SLIDER_TICK_MARGIN, 0.0, 0.0, 0.0)),
                PartProp::MinSize([Some(SLIDER_TICK_WIDTH), None]),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::NONE).orientation(Orientation::Vertical),
            [
                PartProp::Margin(Edges::new(0.0, 0.0, 0.0, SLIDER_TICK_MARGIN)),
                PartProp::MinSize([None, Some(SLIDER_TICK_WIDTH)]),
            ],
        )
        .build();
    let container = RuleBuilder::new(PartStyle::default())
        .base([control_focus(
            c,
            roles,
            SLIDER_FOCUS_RING_OFFSET,
            SLIDER_FOCUS_RING_CORNER_RADIUS,
        )])
        .rule(
            RuleSelector::on(WidgetState::NONE).orientation(Orientation::Vertical),
            [PartProp::MinSize([Some(SLIDER_MIN_THICKNESS), None])],
        )
        .rule(
            RuleSelector::on(WidgetState::NONE).orientation(Orientation::Horizontal),
            [PartProp::MinSize([None, Some(SLIDER_MIN_THICKNESS)])],
        )
        .build();
    let mut slider = SliderWidget::new(
        WidgetOrigin::Native,
        track,
        active_track,
        thumb,
        tick,
        SLIDER_TICK_LENGTH,
        // `slider.disabled_opacity`: platform-facts.md (§2.9, §2.1.6)
        Some(roles.disabled_opacity),
    );
    slider.thumb_dot = thumb_dot;
    slider.container = container;
    // `slider.interaction`: windows.md E145 (WinUI's slider); windows-rows.md W-51, W-92 (measured:
    // its ring by the keyboard alone)
    slider.interaction = Some(SliderInteraction::WinUiSlider);
    slider
}

/// The progress bar: a groove in `ControlStrongStrokeColorDefault` with no
/// outline, in the default border colour, its own corners, no shadow,
/// unpadded, of an exact height and any length (windows.md D24); the progress
/// in the accent's fill, thicker than the groove (X8); a busy bar's motion,
/// two segments over no groove (E69), which runs whatever the motion
/// preference is (E101). It has no disabled
/// look: WinUI's template holds no such state (backlog 586). Under high
/// contrast the groove is the window colour in a 1 px outline
/// ([`HighContrast`]).
fn progress_bar(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    motion: Motion,
) -> ProgressBarWidget {
    let border_width = if hc.window_text.is_some() {
        HIGH_CONTRAST_PROGRESS_BAR_BORDER_WIDTH
    } else {
        PROGRESS_BAR_BORDER_WIDTH
    };
    let track = RuleBuilder::new(PartStyle::default())
        .base([fill(hc.window.unwrap_or(c.strong_stroke))])
        .base(border(roles, border_width))
        .base([
            corners(PROGRESS_BAR_TRACK_CORNER_RADIUS),
            // `progress_bar.border.shadow_enabled`: platform-facts.md (§2.10): no shadow
            PartProp::Shadows(None),
            PartProp::Padding(Edges::symmetric(
                PROGRESS_BAR_PADDING_VERTICAL,
                PROGRESS_BAR_PADDING_HORIZONTAL,
            )),
            PartProp::MinSize([None, Some(PROGRESS_BAR_TRACK_HEIGHT)]),
            PartProp::MaxSize([None, Some(PROGRESS_BAR_TRACK_HEIGHT)]),
        ])
        // The groove is not drawn under a busy bar's segments (windows.md E69); the outline, the
        // root's own, stays (ProgressBar.xaml, `ProgressBarTrack.Opacity`, at microsoft-ui-xaml
        // 2.7.2).
        .rule(
            RuleSelector::on(WidgetState::INDETERMINATE),
            [PartProp::Fill(Paint::None)],
        )
        .build();
    let progress = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.accent_fill),
            // A rectangle without a line (windows.md E135).
            PartProp::Stroke(Stroke::None),
            corners(PROGRESS_BAR_CORNER_RADIUS),
            // No least length: the value's share of the track, 0 at 0 (windows-rows.md W-157).
            PartProp::MinSize([Some(0.0), Some(PROGRESS_BAR_FILL_HEIGHT)]),
            PartProp::MaxSize([None, Some(PROGRESS_BAR_FILL_HEIGHT)]),
            // It moves to a new value (windows-rows.md W-137).
            PartProp::Transition(Some(transition(THEME_MOVE, motion))),
        ])
        .build();
    let mut bar = ProgressBarWidget::new(WidgetOrigin::Native, track, progress, None);
    bar.indeterminate_ignores_motion = Some(PROGRESS_BAR_IGNORES_MOTION);
    bar.indeterminate_period_ms = Some(PROGRESS_BAR_BUSY_PERIOD_MS);
    bar.indeterminate_motion = Some(IndeterminateMotion::Segments(Arc::from(
        PROGRESS_BAR_INDETERMINATE_SEGMENTS,
    )));
    bar
}

/// The separator: `DividerStrokeColorDefault` (windows.md X4) at the default
/// border width (0.7.2: `separator.line_width` is `defaults.border.line_width`
/// where unstated).
fn separator(c: &SchemeColors, layout: &LayoutMetrics) -> SeparatorWidget {
    SeparatorWidget::new(
        WidgetOrigin::Native,
        c.divider_stroke,
        // `separator.line_width`: platform-facts.md (§2.18, §2.1.6)
        layout.border_width,
        None,
        None,
    )
}

/// The splitter: its handle in the default border colour (0.7.2:
/// `splitter.divider_color` is `defaults.border.color` where unstated),
/// hovered `ControlAltFillColorTertiary` and pressed `…Quarternary`, under
/// high contrast the highlight's text and the highlight (the Toolkit's sizer,
/// windows.md D23, E84).
fn splitter(c: &SchemeColors, hc: &HighContrast, roles: &ColorRoles) -> SplitterWidget {
    let handle = RuleBuilder::new(PartStyle::default())
        // `splitter.divider_color`: platform-facts.md (§2.17, §2.1.3)
        .base(roles.window.border.map(fill))
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(c.alt_fill_tertiary)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(hc.highlight.unwrap_or(c.alt_fill_quarternary))],
        )
        .build();
    let mut splitter = SplitterWidget::new(WidgetOrigin::Native, handle, SPLITTER_DIVIDER_WIDTH);
    splitter.grab_width = Some(SPLITTER_GRAB_WIDTH);
    // ControlStrongFillColorDefault, the same hovered and pressed, under high contrast the button
    // text; the disabled sizer's grip is translucent.
    splitter.grip = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.strong_fill),
            corners(SPLITTER_GRIP_CORNER_RADIUS),
            PartProp::MinSize(SPLITTER_GRIP_SIZE),
            PartProp::MaxSize(SPLITTER_GRIP_SIZE),
        ])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(
                c.strong_fill.mul_alpha(SPLITTER_GRIP_DISABLED_OPACITY),
            )],
        )
        .build();
    splitter
}

/// The spinner (ProgressRing; windows.md E71, E72), in the accent's fill: its
/// box, and its arc's motion.
fn spinner(c: &SchemeColors) -> SpinnerWidget {
    let mut spinner = SpinnerWidget::new(
        WidgetOrigin::Native,
        c.accent_fill,
        SPINNER_DIAMETER,
        SPINNER_MIN_DIAMETER,
        SPINNER_STROKE_WIDTH,
        None,
    );
    spinner.room = Some(SPINNER_ROOM);
    // `spinner.stroke_scales`: windows.md E72: the line's width scales with the side
    spinner.stroke_scales = Some(true);
    spinner.period_ms = Some(SPINNER_PERIOD_MS);
    spinner.arc_motion = Some(SPINNER_ARC_MOTION);
    spinner
}

/// The menu (MenuFlyout; windows.md W-1, W-3, W-4, W-45): its panel in its
/// own background and the flyout's outline, the large corners; items padded,
/// in a margin and of a least height, their hovered, pressed and open fills;
/// the window's text, which a hovered item keeps (`menu.hover_text_color`),
/// the disabled text's colour when disabled; the shortcut and the submenu's
/// arrow in the muted text; icons at their own size; separators in the
/// divider's colour; no heading, WinUI having none (E79). The system's menu
/// font `os` is laid over the items' (0.7.2's `menu.font`). Under high
/// contrast the panel has a thicker outline and no shadow, an item's text is
/// the button text, and the hovered and pressed item the highlight
/// (windows.md D33).
fn menu(
    c: &SchemeColors,
    hc: &HighContrast,
    typography: &Typography,
    units: FontUnits,
    layout: &LayoutMetrics,
    motion: Motion,
    os: Option<&OsFont>,
) -> MenuWidget {
    let on = |states: WidgetState| RuleSelector::on(states).except(WidgetState::DISABLED);
    let panel = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.menu_background),
            stroke(popup_border_width(hc, layout), c.flyout_stroke),
            // `defaults.border.corner_radius_lg`: platform-facts.md (§2.1.6), OverlayCornerRadius
            // (windows.md X5, D32)
            corners(layout.corner_radius_lg),
            PartProp::Padding(MENU_PANEL_PADDING),
            popup_shadows(hc, &c.menu_shadow),
            // It does not fade in: `menu.unroll` brings it (windows.md E73, E138).
            PartProp::Transition(Some(AT_ONCE)),
        ])
        .build();
    // Pressed, MenuFlyoutItemBackgroundPressed = SubtleFillColorTertiary (windows.md X5); with its
    // submenu open, MenuFlyoutSubItemBackgroundSubMenuOpened = SubtleFillColorSecondary, under high
    // contrast transparent (D33, W-3).
    let item = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Padding(Edges::new(
                MENU_ITEM_PADDING_TOP,
                MENU_ITEM_PADDING_HORIZONTAL,
                MENU_ITEM_PADDING_BOTTOM,
                MENU_ITEM_PADDING_HORIZONTAL,
            )),
            PartProp::Margin(MENU_ITEM_MARGIN),
            PartProp::MinSize([None, Some(MENU_ITEM_MIN_HEIGHT)]),
            // `menu.border.corner_radius`: platform-facts.md (§2.6, §2.1.6), windows.md D32
            corners(layout.corner_radius),
            // No fill of its own at rest, disabled neither (windows-rows.md W-157).
            PartProp::Fill(Paint::None),
            // No outline, MenuFlyoutItem's BorderThickness 0 under high contrast too, and each
            // state's look at once (windows.md E132, E138).
            PartProp::Stroke(Stroke::None),
            PartProp::Transition(Some(AT_ONCE)),
        ])
        .rule(
            on(WidgetState::HOVER),
            [fill(hc.highlight.unwrap_or(c.subtle_fill))],
        )
        .rule(
            on(WidgetState::PRESSED),
            [fill(hc.highlight.unwrap_or(c.subtle_fill_pressed))],
        )
        .rule(
            on(WidgetState::OPEN),
            [no_fill_in_high_contrast(hc, c.subtle_fill)],
        )
        .build();
    let item_text = laid_over(
        label(
            &typography.body,
            Some(hc.button_text.unwrap_or(c.window_foreground)),
        ),
        os,
        units,
    );
    // `menu.hover_text_color`: MenuFlyoutItemForegroundPointerOver = TextFillColorPrimary
    // (MenuFlyout_themeresources.xaml:178 at microsoft-ui-xaml 8463f45), the window's text, stated
    // for `HOVER` (spec §2, `from_state`), pressed the same; under high contrast the highlight's
    // text, and with the submenu open the highlight (windows.md D33).
    let text = item_text.color;
    let item_label = RuleBuilder::new(item_text.clone())
        .rules(
            [on(WidgetState::HOVER), on(WidgetState::PRESSED)],
            [TextProp::Color(hc.highlight_text.unwrap_or(text))],
        )
        .rules(
            hc.highlight.map(|_| on(WidgetState::OPEN)),
            hc.highlight.map(TextProp::Color),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.disabled_text)],
        )
        .build();
    // MenuFlyoutItemKeyboardAcceleratorTextForeground (windows.md W-2).
    let shortcut = RuleBuilder::new(label(
        &sized(item_text, FontSize::Pt(MENU_SHORTCUT_SIZE_PT), units),
        Some(hc.window_text.unwrap_or(c.window_foreground_muted)),
    ))
    .rules(
        hc.highlight_text
            .into_iter()
            .flat_map(|_| [on(WidgetState::HOVER), on(WidgetState::PRESSED)]),
        hc.highlight_text.map(TextProp::Color),
    )
    .rule(
        RuleSelector::on(WidgetState::DISABLED),
        [TextProp::Color(c.disabled_text)],
    )
    .build();
    // IconContent in the item's foreground in each state: MenuFlyoutItemForeground,
    // …PointerOver, …Pressed and …Disabled, and of an open item with a submenu
    // MenuFlyoutSubItemForegroundSubMenuOpened (windows.md E138).
    let icon = icon_beside(
        &item_label,
        MENU_ICON_SIZE,
        &[
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::OPEN,
            WidgetState::DISABLED,
        ],
    );
    // MenuFlyoutSubItemChevron, drawn hovered and pressed as at rest (windows-rows.md W-76).
    let submenu_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(MENU_ARROW_SIZE),
            IconProp::StrokeWidth(Some(MENU_ARROW_MARK_STROKE_WIDTH)),
            IconProp::Color(hc.button_text.unwrap_or(c.window_foreground_muted)),
        ])
        .rules(
            hc.highlight_text
                .into_iter()
                .flat_map(|_| [on(WidgetState::HOVER), on(WidgetState::PRESSED)]),
            hc.highlight_text.map(IconProp::Color),
        )
        .rule(
            on(WidgetState::OPEN),
            [IconProp::Color(
                hc.highlight.unwrap_or(c.window_foreground_muted),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.disabled_text)],
        )
        .build();
    let separator = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.divider_stroke),
            PartProp::MinSize([None, Some(MENU_SEPARATOR_HEIGHT)]),
            PartProp::MaxSize([None, Some(MENU_SEPARATOR_HEIGHT)]),
            PartProp::Margin(MENU_SEPARATOR_MARGIN),
        ])
        .build();
    let mut menu = MenuWidget::new(
        WidgetOrigin::Native,
        panel,
        item,
        item_label,
        shortcut,
        icon,
        submenu_arrow,
        separator,
        MENU_ICON_TEXT_GAP,
    );
    menu.check_style = Some(MENU_CHECK_STYLE);
    menu.check_column = Some(MENU_CHECK_COLUMN);
    menu.check_shape = Some(mark_line(MENU_CHECK_MARK_LINE));
    // `menu.check`: windows-rows.md W-121 (measured): in the secondary text, the chevron's brush;
    // hovered under high contrast and disabled, where it was not read, in the item's text
    menu.check = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(MENU_CHECK_MARK_SIZE),
            IconProp::StrokeWidth(Some(MENU_CHECK_MARK_STROKE_WIDTH)),
            IconProp::Color(hc.button_text.unwrap_or(c.window_foreground_muted)),
        ])
        .rules(
            hc.highlight_text
                .into_iter()
                .flat_map(|_| [on(WidgetState::HOVER), on(WidgetState::PRESSED)]),
            hc.highlight_text.map(IconProp::Color),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.disabled_text)],
        )
        .build();
    menu.submenu_arrow_shape = Some(mark_line(MENU_ARROW_MARK_LINE));
    menu.submenu_offset = Some(MENU_SUBMENU_OFFSET);
    menu.arrow_column = Some(MENU_ARROW_COLUMN);
    menu.shortcut_gap = Some(MENU_SHORTCUT_GAP);
    menu.exit_transition = Some(transition(MENU_EXIT, motion));
    // `menu.unroll`, `menu.submenu_unroll`: windows.md E73: the panel slides out of its opening
    // edge
    let slides = |hidden| PanelUnroll::new(hidden, true, transition(MOTION_STANDARD, motion));
    menu.unroll = Some(slides(MENU_HIDDEN));
    menu.submenu_unroll = Some(slides(SUBMENU_HIDDEN));
    // windows.md E50 to E55, the menu bar's too
    menu.interaction = Some(MenuInteraction::WinUiMenuFlyout);
    menu
}

/// The outline's width of a popup, a dialog, a message and an expander's
/// header: the default border's, under high contrast
/// [`HIGH_CONTRAST_THICK_BORDER_WIDTH`].
fn popup_border_width(hc: &HighContrast, layout: &LayoutMetrics) -> f32 {
    if hc.active() {
        HIGH_CONTRAST_THICK_BORDER_WIDTH
    } else {
        // `popover.border.line_width`: platform-facts.md (§2.16, §2.1.6),
        // FlyoutBorderThemeThickness, as the menu's (windows.md X5)
        layout.border_width
    }
}

/// The fill `color`, transparent under high contrast.
fn no_fill_in_high_contrast(hc: &HighContrast, color: Color) -> PartProp {
    fill(if hc.active() {
        SUBTLE_FILL_TRANSPARENT
    } else {
        color
    })
}

/// A popup's shadow of `layers`, under high contrast none (windows.md E9,
/// W-57).
fn popup_shadows(hc: &HighContrast, layers: &[ShadowLayer]) -> PartProp {
    PartProp::Shadows((!hc.active()).then(|| Arc::from(layers)))
}

/// The menu bar (MenuBar; windows.md E11, W-6, W-48, W-76): the toolbar's
/// background (0.7.2's `toolbar.background_color`,
/// `defaults.background_color` where unstated), of a least height, padded;
/// its titles of a least height, padded, in the default corners, with their
/// hovered, pressed and open fills, the pointer's over the open one; the
/// window's text, the muted one pressed. Under high contrast a title is
/// outlined in the button text, under the pointer and open outlined and
/// lettered in the highlight, and has no fill (W-80, W-113).
fn menu_bar(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
) -> MenuBarWidget {
    let on = |states: WidgetState| RuleSelector::on(states).except(WidgetState::DISABLED);
    let bar = RuleBuilder::new(PartStyle::default())
        // `toolbar.background_color`: platform-facts.md (§2.13, §2.1.3), the menu bar's
        // transparent MenuBarBackground over it (windows-rows.md W-6)
        .base(roles.window.background.map(fill))
        .base([
            PartProp::MinSize([None, Some(MENU_BAR_HEIGHT)]),
            PartProp::Padding(MENU_BAR_PADDING),
            // MenuBar has no outline (windows.md E138).
            PartProp::Stroke(Stroke::None),
        ])
        .build();
    let hovered = no_fill_in_high_contrast(hc, c.subtle_fill);
    let pressed = no_fill_in_high_contrast(hc, c.subtle_fill_pressed);
    // MenuBarItemBorderThickness, 0 outside high contrast; MenuBarItemBorderBrush, …PointerOver,
    // …Pressed and …Selected (windows-rows.md W-113).
    let outline = |color: Color| stroke(popup_border_width(hc, layout), color);
    let item = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([None, Some(MENU_BAR_ITEM_HEIGHT)]),
            PartProp::Padding(MENU_BAR_ITEM_PADDING),
            // `defaults.border.corner_radius`: platform-facts.md (§2.1.6), a title's (windows.md
            // E11)
            corners(layout.corner_radius),
            // each state's look at once (windows.md E132)
            PartProp::Transition(Some(AT_ONCE)),
            PartProp::Stroke(Stroke::None),
        ])
        .base(hc.button_text.map(outline))
        .rule(on(WidgetState::OPEN), [pressed.clone()])
        .rule(on(WidgetState::HOVER), [hovered])
        .rule(on(WidgetState::PRESSED), [pressed])
        .rules(
            hc.highlight.into_iter().flat_map(|_| {
                [
                    on(WidgetState::OPEN),
                    on(WidgetState::HOVER),
                    on(WidgetState::PRESSED),
                ]
            }),
            hc.highlight.map(outline),
        )
        .build();
    let text = hc.button_text.unwrap_or(c.window_foreground);
    let item_label = RuleBuilder::new(label(&typography.body, Some(text)))
        .rule(on(WidgetState::OPEN), [TextProp::Color(text)])
        .rule(
            on(WidgetState::HOVER),
            [TextProp::Color(hc.highlight.unwrap_or(text))],
        )
        .rule(
            on(WidgetState::PRESSED),
            [TextProp::Color(
                hc.highlight.unwrap_or(c.window_foreground_muted),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.disabled_text)],
        )
        .build();
    MenuBarWidget::new(
        WidgetOrigin::Native,
        bar,
        item,
        item_label,
        Some(MENU_BAR_ITEM_GAP),
    )
}

/// The tab bar: the bar and the tabs in the window's background (0.7.2:
/// `tab.bar_background` and `tab.background_color` are
/// `defaults.background_color` where unstated), a tab of least sizes, padded,
/// no shadow, no outline, its hover layer, and the bar a line below
/// (windows.md E5); every tab's upper corners round; the selected tab's own
/// fill, in the default border colour at its own width, open to the page; the muted
/// text at its own size, which a hovered tab keeps (`tab.hover_text_color`),
/// the window's text on the selected tab; the close button's box, fills and
/// glyph (E25). 0.7.2 states no indicator. Under high contrast the bar and the
/// tabs are the button face, the hovered tab the highlight, the selected one
/// the window colour in the highlight, the bar's line the highlight
/// (windows.md D33).
fn tab(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    typography: &Typography,
    units: FontUnits,
    direction: Direction,
) -> TabWidget {
    let on = |states: WidgetState| RuleSelector::on(states).except(WidgetState::DISABLED);
    let line = StrokeSide {
        width: TAB_BORDER_WIDTH,
        paint: Paint::Solid(hc.highlight.unwrap_or(c.window_border)),
    };
    let no_line = StrokeSide {
        width: 0.0,
        paint: Paint::None,
    };
    // `tab.bar_background`, `tab.background_color`: platform-facts.md (§2.11, §2.1.3)
    let ground = hc.button_face.or(roles.window.background);
    let bar = RuleBuilder::new(PartStyle::default())
        .base(ground.map(fill))
        .base([PartProp::Stroke(Stroke::sides(
            no_line.clone(),
            no_line.clone(),
            line.clone(),
            no_line.clone(),
            StrokeAlign::Inside,
        ))])
        // TabViewHeaderPadding 0,8,0,0, and the first tab 8 from the strip's start (windows.md
        // E140; windows-rows.md W-124, measured).
        .base([PartProp::Padding(physical_edges(
            Edges::new(TAB_BAR_PADDING, 0.0, 0.0, TAB_BAR_PADDING),
            direction,
        ))])
        .build();
    let tab = RuleBuilder::new(PartStyle::default())
        .base(ground.map(fill))
        .base([
            // `tab.border.shadow_enabled`: windows.md U34
            PartProp::Shadows(None),
            // `tab.border.color`, `border.line_width`: platform-facts.md (§2.11): an unselected
            // tab's outline is transparent, the selected tab's alone is drawn
            PartProp::Stroke(Stroke::None),
            PartProp::MinSize([Some(TAB_MIN_WIDTH), Some(TAB_MIN_HEIGHT)]),
            PartProp::MaxSize([Some(TAB_MAX_WIDTH), None]),
            PartProp::Padding(Edges::symmetric(
                TAB_PADDING_VERTICAL,
                TAB_PADDING_HORIZONTAL,
            )),
            // In every state: TabContainer's CornerRadius is the item's OverlayCornerRadius through
            // TopCornerRadiusFilterConverter (TabView.xaml at microsoft-ui-xaml 2.7.2;
            // windows-rows.md W-116).
            PartProp::Corners(Corners {
                radius: CornerRadius::PerCorner {
                    top_left: TAB_CORNER_RADIUS,
                    top_right: TAB_CORNER_RADIUS,
                    bottom_right: 0.0,
                    bottom_left: 0.0,
                },
                curve: CornerCurve::Circular,
            }),
            // TabContainer has a margin in the selected states alone (windows.md E140).
            PartProp::Margin(Edges::ZERO),
            // each state's look at once (windows.md E132)
            PartProp::Transition(Some(AT_ONCE)),
        ])
        // Hovered and pressed, no outline, as at rest: PointerOver and Pressed set TabContainer's
        // Background and the foregrounds only (TabView.xaml:315-334 at microsoft-ui-xaml 8463f45);
        // the selected states set TabViewSelectedItemBorderBrush (:344, :363).
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [
                fill(hc.highlight.unwrap_or(c.tab_hover)),
                PartProp::Stroke(Stroke::None),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [
                fill(hc.highlight.unwrap_or(c.tab_pressed)),
                PartProp::Stroke(Stroke::None),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            [
                fill(hc.window.unwrap_or(c.tab_selected)),
                PartProp::Stroke(Stroke::sides(
                    line.clone(),
                    line.clone(),
                    no_line,
                    line,
                    StrokeAlign::Inside,
                )),
                // windows.md E5; windows-rows.md W-89 (measured): TabContainer's margin is -1 at
                // both sides, the line beside the tab's box
                PartProp::Margin(Edges::symmetric(0.0, TAB_SELECTED_MARGIN)),
            ],
        )
        .build();
    // `tab.hover_text_color`: TabViewItemHeaderForegroundPointerOver = TextFillColorSecondary
    // (TabView_themeresources.xaml:15 at microsoft-ui-xaml 8463f45), the rest colour, stated for
    // `HOVER` (spec §2, `from_state`), before the selected rule.
    let label = RuleBuilder::new(sized(
        label(
            &typography.body,
            Some(hc.window_text.unwrap_or(c.window_foreground_muted)),
        ),
        FontSize::Pt(TAB_TEXT_SIZE_PT),
        units,
    ))
    .rule(
        on(WidgetState::HOVER),
        [TextProp::Color(
            hc.highlight_text.unwrap_or(c.window_foreground_muted),
        )],
    )
    // TabViewItemHeaderForegroundPressed = TextFillColorTertiary (TabView_themeresources.xaml:13;
    // TabView.xaml:328; Common_themeresources_any.xaml:211).
    .rule(
        on(WidgetState::PRESSED),
        [TextProp::Color(
            hc.highlight_text.unwrap_or(c.text_tertiary),
        )],
    )
    .rule(
        RuleSelector::on(WidgetState::SELECTED),
        [TextProp::Color(hc.highlight.unwrap_or(c.window_foreground))],
    )
    // TabViewItemHeaderForegroundDisabled = TextFillColorDisabled, under high contrast the grey
    // text (TabView_themeresources.xaml at microsoft-ui-xaml 2.7.2).
    .rule(
        RuleSelector::on(WidgetState::DISABLED),
        [TextProp::Color(c.disabled_text)],
    )
    .build();
    // TabViewItemHeaderCloseButton…: under high contrast the button face at every time, outlined in
    // the button text under the pointer (TabView_themeresources.xaml at microsoft-ui-xaml 2.7.2).
    let close_fill = |color: Color| fill(hc.button_face.unwrap_or(color));
    let close_line = hc.button_text.map(|color| stroke(TAB_BORDER_WIDTH, color));
    let close_button = RuleBuilder::new(PartStyle::default())
        .base([
            close_fill(SUBTLE_FILL_TRANSPARENT),
            // `tab.close_button` stroke, shadows, focus: none: TabViewCloseButtonStyle draws no line
            // but under high contrast, and no shadow; no key reaches the button (IsTabStop False on
            // CloseButton), so no ring is drawn (windows-rows.md W-134)
            PartProp::Stroke(Stroke::None),
            PartProp::Shadows(None),
            PartProp::Focus(None),
            corners(TAB_CLOSE_BUTTON_CORNER_RADIUS),
            PartProp::MinSize(TAB_CLOSE_BUTTON_SIZE),
            PartProp::MaxSize(TAB_CLOSE_BUTTON_SIZE),
            PartProp::Margin(physical_edges(
                Edges::new(0.0, 0.0, 0.0, TAB_CLOSE_BUTTON_GAP),
                direction,
            )),
        ])
        .rule(
            on(WidgetState::HOVER),
            std::iter::once(close_fill(c.subtle_fill)).chain(close_line.clone()),
        )
        .rule(
            on(WidgetState::PRESSED),
            std::iter::once(close_fill(c.subtle_fill_pressed)).chain(close_line),
        )
        .build();
    let close_icon = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(TAB_CLOSE_ICON_SIZE),
            IconProp::Color(hc.button_text.unwrap_or(c.window_foreground)),
        ])
        .rule(
            on(WidgetState::PRESSED),
            [IconProp::Color(
                hc.button_text.unwrap_or(c.window_foreground_muted),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.disabled_text)],
        )
        .build();
    let mut tabs = TabWidget::new(
        WidgetOrigin::Native,
        bar,
        tab,
        label,
        RuleBuilder::new(PartStyle::default()).build(),
        close_button,
        close_icon,
        Some(TAB_ITEM_GAP),
        None,
        Some(TAB_OUTWARD_CORNER_RADIUS),
    );
    // TabViewItemSeparator, hidden on both sides of the selected tab and of the hovered one
    // (TabView_themeresources.xaml at microsoft-ui-xaml 2.7.2).
    tabs.separator = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.divider_stroke),
            PartProp::MinSize([Some(TAB_SEPARATOR_WIDTH), None]),
            PartProp::Margin(Edges::symmetric(TAB_SEPARATOR_MARGIN, 0.0)),
        ])
        .rules(
            [
                RuleSelector::on(WidgetState::SELECTED),
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            ],
            [fill(SUBTLE_FILL_TRANSPARENT)],
        )
        .build();
    tabs
}

/// The toolbar: the window's background (0.7.2: `toolbar.background_color`
/// is `defaults.background_color` where unstated) with no outline, in the
/// default border colour, its own corners, no shadow, padded, of a least
/// height; its buttons' box, their hovered and pressed layers (under high
/// contrast `hc`'s highlight) and checked fills, their labels' size (E7),
/// hovered (under high
/// contrast alone), pressed and disabled colours (under high contrast `hc`'s
/// highlight text, and its grey text for the disabled one); a checked
/// button's label in the accent's text, pressed and disabled in its pressed
/// and disabled forms, its fill disabled the accent's disabled fill, and
/// under high contrast its fill and label hovered, pressed and disabled, as
/// WinUI's checked toggle pairs them; icons at
/// the toolbar's size (0.7.2: `toolbar.icon_size` is
/// `defaults.icon_sizes.toolbar` where unstated); the line between two groups
/// (E140).
#[allow(
    clippy::too_many_arguments,
    reason = "the colours, the high-contrast ones and the palette over them, the typography and its units, the layout, and the direction and the motion its padding and its buttons' fills follow"
)]
fn toolbar(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    typography: &Typography,
    units: FontUnits,
    layout: &LayoutMetrics,
    direction: Direction,
    motion: Motion,
) -> ToolbarWidget {
    let bar = RuleBuilder::new(PartStyle::default())
        // `toolbar.background_color`: platform-facts.md (§2.13, §2.1.3)
        .base(roles.window.background.map(fill))
        .base(border(roles, TOOLBAR_BORDER_WIDTH))
        .base([
            corners(TOOLBAR_CORNER_RADIUS),
            // `toolbar.border.shadow_enabled`: platform-facts.md §2.13 border.shadow_enabled: none,
            // the template's only shadow wraps the overflow menu (:863-864)
            PartProp::Shadows(None),
            PartProp::Padding(physical_edges(
                Edges::new(
                    TOOLBAR_PADDING_VERTICAL,
                    TOOLBAR_PADDING_RIGHT,
                    TOOLBAR_PADDING_VERTICAL,
                    TOOLBAR_PADDING_LEFT,
                ),
                direction,
            )),
            PartProp::MinSize([None, Some(TOOLBAR_BAR_HEIGHT)]),
        ])
        .build();
    // Hovered and pressed, AppBarButtonBackgroundPointerOver / …Pressed = SubtleFillColorSecondary /
    // …Tertiary (AppBarButton_themeresources.xaml:6-7 at microsoft-ui-xaml 8463f45); under high
    // contrast SystemControlHighlightListLowBrush / …ListMediumBrush (:41-42), both
    // SystemColorHighlightColor (generic.xaml:2079-2080), behind the highlight-text label. Its
    // box is the inner border, in its margin in the bar's 48.
    let button = RuleBuilder::new(PartStyle::default())
        .base([
            // `defaults.border.corner_radius`: platform-facts.md (§2.1.6), the button's (windows.md
            // E28)
            corners(layout.corner_radius),
            PartProp::Margin(TOOLBAR_BUTTON_MARGIN),
            PartProp::MinSize([None, Some(TOOLBAR_BUTTON_HEIGHT)]),
            PartProp::Padding(TOOLBAR_BUTTON_PADDING),
            // At rest neither a fill nor an outline: AppBarButtonBackground and
            // AppBarButtonBorderBrush are transparent in every scheme (windows.md E140).
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            fill_fades(WidgetState::CHECKED, motion),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(hc.highlight.unwrap_or(c.subtle_fill))],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(hc.highlight.unwrap_or(c.subtle_fill_pressed))],
        )
        // Checked and checked hovered, AppBarToggleButtonBorderBrushChecked, …CheckedPointerOver =
        // AccentControlElevationBorderBrush, its three sides (`on_accent_stroke`) and its edge
        // (`on_accent_edge`), inside its edge
        // (AppBarToggleButtonInnerBorder.BackgroundSizing = OuterBorderEdge in the checked
        // states); pressed and disabled, …CheckedPressed, …CheckedDisabled =
        // ControlFillColorTransparentBrush, no outline (AppBarToggleButton_themeresources.xaml
        // :160-163, :30-33, :343 at microsoft-ui-xaml 2.5.1; `docs/facts/windows/button.toml` on
        // `v0.8.0-rc1` at `78ee0efd`, row W1-100). Under high contrast checked, hovered and pressed
        // SystemColorHighlightColor, disabled SystemColorGrayTextColor (:95-98;
        // `docs/todo_v0.7.1_model-completeness-spike-w-coverage.md` there, appendix).
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [
                fill(c.accent_fill),
                hc.highlight.map_or_else(
                    || accent_elevation(c, hc, TOOLBAR_TOGGLE_BORDER_WIDTH),
                    |color| stroke(TOOLBAR_TOGGLE_BORDER_WIDTH, color),
                ),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::PRESSED)
                .except(WidgetState::DISABLED),
            [hc.highlight
                .map_or(PartProp::Stroke(Stroke::None), |color| {
                    stroke(TOOLBAR_TOGGLE_BORDER_WIDTH, color)
                })],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::DISABLED),
            [hc.gray_text
                .map_or(PartProp::Stroke(Stroke::None), |color| {
                    stroke(TOOLBAR_TOGGLE_BORDER_WIDTH, color)
                })],
        )
        // Checked under high contrast, AppBarToggleButtonBackgroundChecked =
        // SystemColorHighlightColorBrush (AppBarToggleButton_themeresources.xaml:74 at
        // microsoft-ui-xaml 8463f45), the accent's fill above; hovered and pressed
        // …CheckedPointerOver / …CheckedPressed = SystemColorHighlightTextColorBrush (:75-76),
        // outside high contrast AccentFillColorSecondaryBrush and …TertiaryBrush (the same file at
        // 2.7.2); disabled …CheckedDisabled = SystemColorGrayTextColorBrush (:77), outside high
        // contrast AccentFillColorDisabledBrush (:12).
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::HOVER)
                .except(WidgetState::DISABLED),
            [fill(hc.highlight_text.unwrap_or(
                c.accent_fill.mul_alpha(ACCENT_FILL_SECONDARY_OPACITY),
            ))],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::PRESSED)
                .except(WidgetState::DISABLED),
            [fill(hc.highlight_text.unwrap_or(
                c.accent_fill.mul_alpha(ACCENT_FILL_TERTIARY_OPACITY),
            ))],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::DISABLED),
            [fill(hc.gray_text.unwrap_or(c.accent_fill_disabled))],
        )
        .build();
    // Hovered, the label as at rest: AppBarButtonForegroundPointerOver = TextFillColorPrimary
    // (AppBarButton_themeresources.xaml:80, :79 at microsoft-ui-xaml 8463f45), under high contrast
    // SystemControlHighlightAltBaseHighBrush (:45), SystemColorHighlightTextColor; pressed,
    // AppBarButtonForegroundPressed = TextFillColorSecondary (:81, set :257-259), under high
    // contrast SystemControlHighlightAltBaseHighBrush (:46), SystemColorHighlightTextColor
    // (generic.xaml:2058 at microsoft-ui-xaml 8463f45); disabled,
    // AppBarButtonForegroundDisabled = TextFillColorDisabled (:82, :12, set :268-270), under high
    // contrast SystemControlDisabledBaseMediumLowBrush (:47), SystemColorGrayTextColor
    // (generic.xaml:2026 at microsoft-ui-xaml 8463f45): the button's disabled opacity,
    // `DISABLED_OPACITY`, is 1, so no fade draws it.
    let button_label = sized(
        label(&typography.body, hc.button_text),
        FontSize::Pt(TOOLBAR_TEXT_SIZE_PT),
        units,
    );
    let (selectors, color) = rest_color_rules(&button_label, [WidgetState::HOVER]);
    let button_label = RuleBuilder::new(button_label)
        .rules(selectors, color)
        .rules(
            hc.highlight_text
                .map(|_| RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED)),
            hc.highlight_text.map(TextProp::Color),
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [TextProp::Color(
                hc.highlight_text.unwrap_or(c.window_foreground_muted),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(hc.gray_text.unwrap_or(c.disabled_text))],
        )
        // Checked, AppBarToggleButtonForegroundChecked = TextOnAccentFillColorPrimaryBrush
        // (AppBarToggleButton_themeresources.xaml:22, :152 at microsoft-ui-xaml 8463f45), the
        // accent's text, hovered the same (:23, :153), pressed TextOnAccentFillColorSecondaryBrush
        // (:24, :154; light / dark #B3FFFFFF / #80000000, Common_themeresources_any.xaml:217, :13),
        // disabled TextOnAccentFillColorDisabled (:25, :155; #FFFFFF / #87FFFFFF, :218, :14). Under high
        // contrast SystemColorHighlightTextColorBrush (AppBarToggleButton_themeresources.xaml:87), on
        // the highlight; hovered and pressed …CheckedPointerOver / …CheckedPressed =
        // SystemColorHighlightColorBrush (:88-89), on the highlight text; disabled
        // …CheckedDisabled = SystemColorWindowColorBrush (:90), on the grey text.
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [TextProp::Color(
                // `defaults.accent_text_color`: platform-facts.md (§2.1.3)
                hc.highlight_text.unwrap_or(roles.accent.foreground),
            )],
        )
        .rules(
            hc.highlight.map(|_| {
                RuleSelector::on(WidgetState::CHECKED | WidgetState::HOVER)
                    .except(WidgetState::DISABLED)
            }),
            hc.highlight.map(TextProp::Color),
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::PRESSED)
                .except(WidgetState::DISABLED),
            [TextProp::Color(
                hc.highlight.unwrap_or(c.accent_text_secondary),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::DISABLED),
            [TextProp::Color(hc.window.unwrap_or(c.accent_text_disabled))],
        )
        .build();
    // The button's states set the icon's and the label's foreground alike (windows.md E140).
    let button_icon = icon_beside(
        &button_label,
        ICON_TOOLBAR,
        &[
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::CHECKED,
            WidgetState::CHECKED | WidgetState::HOVER,
            WidgetState::CHECKED | WidgetState::PRESSED,
            WidgetState::DISABLED,
            WidgetState::CHECKED | WidgetState::DISABLED,
        ],
    );
    // AppBarSeparatorForeground = DividerStrokeColorDefault, under high contrast the button text
    // (windows.md E140).
    let separator = RuleBuilder::new(PartStyle::default())
        .base([
            fill(hc.button_text.unwrap_or(c.divider_stroke)),
            corners(TOOLBAR_SEPARATOR_CORNER_RADIUS),
            PartProp::MinSize([Some(TOOLBAR_SEPARATOR_WIDTH), None]),
            PartProp::MaxSize([Some(TOOLBAR_SEPARATOR_WIDTH), None]),
            PartProp::Margin(TOOLBAR_SEPARATOR_MARGIN),
        ])
        .build();
    let mut toolbar = ToolbarWidget::new(
        WidgetOrigin::Native,
        bar,
        button,
        button_label,
        button_icon,
        separator,
        Some(TOOLBAR_ITEM_GAP),
    );
    toolbar.button_focus = Some(TOOLBAR_BUTTON_FOCUS);
    toolbar
}

/// The status bar: the window's background (0.7.2:
/// `status_bar.background_color` is `defaults.background_color` where
/// unstated) with no line stated. 0.7.2 states no padding. Its text is
/// the UI font with the system's status bar font `os` laid over it (0.7.2's
/// `status_bar.font`).
fn status_bar(
    roles: &ColorRoles,
    typography: &Typography,
    units: FontUnits,
    os: Option<&OsFont>,
) -> StatusBarWidget {
    let mut bar = PartStyle::default();
    // `status_bar.bar` stroke unstated: platform-facts.md (§2.14) `border.padding_horizontal`:
    // WinUI 3 has no status-bar control (and windows.md V4), so `← defaults.border` is no source
    // for its line, where 0.7.2's partial border inheritance drew it all round
    if let Some(prop) = roles.window.background.map(fill) {
        bar.apply(&prop);
    }
    StatusBarWidget::new(
        WidgetOrigin::Native,
        bar,
        laid_over(label(&typography.body, None), os, units),
        PartStyle::default(),
    )
}

/// The sidebar (NavigationView; windows.md E14, W-23, W-66): its transparent
/// pane without an outline (X6); an item's box in its margin, of a least
/// height, in the default corners, with the fills of [`item_fills`]; its icon
/// and its label's place; the window's text, which a selected item keeps
/// (`sidebar.selection_text_color`), the muted one pressed; a section's
/// header, semibold in the muted text.
fn sidebar(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    direction: Direction,
) -> SidebarWidget {
    let container = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.sidebar_background),
            PartProp::Stroke(Stroke::None),
            PartProp::Padding(SIDEBAR_PADDING),
            // The ring is the focused item's (windows.md E139).
            PartProp::Focus(None),
        ])
        .build();
    let mut item_ring = focus_ring(c, roles, SIDEBAR_ITEM_FOCUS_RING_OFFSET);
    item_ring.offset_sides = Some(SIDEBAR_ITEM_FOCUS_RING_OFFSET_SIDES);
    item_ring.corners = Some(Corners::uniform(SIDEBAR_ITEM_FOCUS_RING_CORNER_RADIUS));
    // NavigationViewItemBackground…: PointerOver, Pressed, Selected, SelectedPointerOver and
    // SelectedPressed are an item's (NavigationView_themeresources.xaml at microsoft-ui-xaml
    // 2.7.2).
    let item = item_fills(
        RuleBuilder::new(PartStyle::default()).base([
            PartProp::Margin(SIDEBAR_ITEM_MARGIN),
            PartProp::MinSize([None, Some(SIDEBAR_ITEM_HEIGHT)]),
            // `defaults.border.corner_radius`: platform-facts.md (§2.1.6), a control's; no row
            // reads the corners of an item's box
            corners(layout.corner_radius),
            PartProp::Padding(physical_edges(SIDEBAR_ITEM_PADDING, direction)),
            PartProp::Focus(Some(Arc::new(item_ring))),
            // LayoutRoot binds no border, and each state's look comes at once (windows.md E132,
            // E139).
            PartProp::Stroke(Stroke::None),
            PartProp::Transition(Some(AT_ONCE)),
        ]),
        c,
        hc,
    )
    .build();
    // `sidebar.selection_text_color`: platform-facts.md (§2.12),
    // NavigationViewItemForegroundSelected = TextFillColorPrimary, the window's text, stated for
    // `SELECTED` (spec §2, `from_state`); hovered the same,
    // NavigationViewItemForegroundPointerOver (NavigationView_themeresources.xaml:88), pressed
    // NavigationViewItemForegroundPressed = TextFillColorSecondary (:89).
    let item_label = item_texts(
        &typography.body,
        hc,
        c.window_foreground,
        c.window_foreground_muted,
        c.disabled_text,
    )
    .build();
    // The icon has the item's foreground in each state (windows.md E139).
    let item_icon = icon_beside(
        &item_label,
        SIDEBAR_ICON_SIZE,
        &[
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::SELECTED,
            WidgetState::SELECTED | WidgetState::HOVER,
            WidgetState::SELECTED | WidgetState::PRESSED,
            WidgetState::DISABLED,
        ],
    );
    let mut section_header = label(
        &typography.body,
        Some(hc.button_text.unwrap_or(c.window_foreground_muted)),
    );
    section_header.weight = SIDEBAR_HEADER_WEIGHT;
    let mut sidebar = SidebarWidget::new(
        WidgetOrigin::Native,
        container,
        item,
        item_label,
        item_icon,
        RuleBuilder::new(section_header).build(),
        Some(SIDEBAR_ITEM_GAP),
    );
    sidebar.width = Some(SIDEBAR_WIDTH);
    sidebar.section_header_height = Some(SIDEBAR_HEADER_HEIGHT);
    sidebar.section_header_inset = Some(SIDEBAR_HEADER_INSET);
    sidebar.icon_inset = Some(SIDEBAR_ICON_INSET);
    sidebar.icon_text_gap = Some(SIDEBAR_ICON_TEXT_GAP);
    // NavigationViewSelectionIndicatorForeground (NavigationView_themeresources.xaml at
    // microsoft-ui-xaml 2.7.2).
    sidebar.selection_indicator = selection_bar(
        SIDEBAR_SELECTION_BAR_CORNER_RADIUS,
        hc.highlight_text.unwrap_or(c.accent_fill),
    )
    .build();
    // windows.md E45 to E49
    sidebar.interaction = Some(SidebarInteraction::WinUiNavigationView);
    sidebar
}

/// The popover: the in-app acrylic's fallback colour in the flyout's
/// outline at the default border width, the large corners (0.7.2:
/// `popover.border.corner_radius` is `defaults.border.corner_radius_lg`
/// where unstated, `resolve_border_inheritance`), its shadow, padded; its text
/// in the window's. A palette's popover background
/// (`surface_bg`) stands in place of the acrylic's colour. Under high contrast
/// its outline is thicker and it has no shadow (windows.md, *High contrast*).
/// It slides in at its full size while it fades, and fades away in its place.
fn popover(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: Motion,
) -> PopoverWidget {
    let mut panel = PartStyle::default();
    for prop in [
        // `popover.background_color`: platform-facts.md (§2.16)
        fill(roles.popover.background.unwrap_or(c.acrylic_fill)),
        stroke(popup_border_width(hc, layout), c.flyout_stroke),
        // `popover.border.corner_radius`: platform-facts.md (§2.16, §2.1.6)
        corners(layout.corner_radius_lg),
        PartProp::Padding(Edges::new(
            POPOVER_PADDING_TOP,
            POPOVER_PADDING_HORIZONTAL,
            POPOVER_PADDING_BOTTOM,
            POPOVER_PADDING_HORIZONTAL,
        )),
        popup_shadows(hc, &c.flyout_shadow),
        PartProp::Transition(Some(transition(FLYOUT_ENTRANCE, motion))),
    ] {
        panel.apply(&prop);
    }
    let mut popover = PopoverWidget::new(
        WidgetOrigin::Native,
        panel,
        PartStyle::default(),
        label(&typography.body, None),
    );
    // `popover.entrance_scale`: windows-rows.md W-138: its size does not change, so 1
    popover.entrance_scale = Some(1.0);
    popover.entrance_slide = flyout_slide(motion);
    popover.exit_transition = Some(transition(FLYOUT_EXIT, motion));
    popover
}

/// A flyout's way to its place ([`FLYOUT_SLIDE_DISTANCE`], [`THEME_MOVE`]);
/// none where nothing moves.
fn flyout_slide(motion: Motion) -> Option<PanelSlide> {
    (motion != Motion::Collapsed)
        .then(|| PanelSlide::new(FLYOUT_SLIDE_DISTANCE, transition(THEME_MOVE, motion)))
}

/// The switch: a track of exact sizes and corners, off in its fill and
/// outline, on in the accent's fill with no outline (0.7.2's
/// `checked_track_border_color` unset: "`None` draws no outline"), with
/// their hovered and pressed fills, and disabled, off and on; a thumb of an
/// exact diameter, larger hovered and wider pressed, off in the muted text, on
/// in the accent's text, disabled in their disabled forms, with no outline
/// (0.7.2 states none for it); its On and Off content [`switch_label`], after
/// the track at [`SWITCH_LABEL_GAP`], keeping to it; no marks in the track.
/// Under high contrast each state has its own colours, the on track an
/// outline too (windows.md, *High contrast*).
fn switch(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    typography: &Typography,
    motion: Motion,
) -> SwitchWidget {
    let on = |states: WidgetState| RuleSelector::on(states).except(WidgetState::DISABLED);
    let outline = |color: Color| stroke(SWITCH_TRACK_BORDER_WIDTH, color);
    // The on track's outline, ToggleSwitchOnStrokeThickness 0, under high contrast 1.
    let on_outline = |color: Option<Color>| color.map_or(PartProp::Stroke(Stroke::None), outline);
    let size = [Some(SWITCH_TRACK_WIDTH), Some(SWITCH_TRACK_HEIGHT)];
    let track = RuleBuilder::new(PartStyle::default())
        .base([
            fill(hc.button_face.unwrap_or(c.control_alt_fill)),
            outline(hc.button_text.unwrap_or(c.strong_stroke)),
            corners(SWITCH_TRACK_RADIUS),
            PartProp::MinSize(size),
            PartProp::MaxSize(size),
            // No ring of its own, the ring being the whole control's (`container` below).
            PartProp::Focus(None),
            // Each state's fill and outline fade over the other's. WinUI goes back to rest at once;
            // a part has one transition, which is at rest the fade from on to off (windows.md
            // E132).
            PartProp::Transition(Some(transition(BRUSH_TRANSITION, motion))),
        ])
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [fill(c.accent_fill), on_outline(hc.highlight)],
        )
        // ToggleSwitchFillOffPointerOver = ControlAltFillColorTertiary, ToggleSwitchFillOffPressed =
        // ControlAltFillColorQuarternary (ToggleSwitch_themeresources.xaml:137, the Pressed state
        // :294 at microsoft-ui-xaml 8463f45).
        .rule(
            on(WidgetState::HOVER).except(WidgetState::CHECKED),
            std::iter::once(fill(c.alt_fill_tertiary)).chain(hc.highlight.map(outline)),
        )
        .rule(
            on(WidgetState::PRESSED).except(WidgetState::CHECKED),
            std::iter::once(fill(hc.highlight_text.unwrap_or(c.alt_fill_quarternary)))
                .chain(hc.highlight.map(outline)),
        )
        // ToggleSwitchFillOnPointerOver, …Pressed = AccentFillColorSecondary, …Tertiary: the accent's
        // fill at ACCENT_FILL_SECONDARY_OPACITY and ACCENT_FILL_TERTIARY_OPACITY, so they follow
        // whichever accent is laid over the preset's; under high contrast the button face.
        .rule(
            on(WidgetState::HOVER | WidgetState::CHECKED),
            [
                fill(
                    hc.button_face
                        .unwrap_or(c.accent_fill.mul_alpha(ACCENT_FILL_SECONDARY_OPACITY)),
                ),
                on_outline(hc.button_text),
            ],
        )
        .rule(
            on(WidgetState::PRESSED | WidgetState::CHECKED),
            [
                fill(
                    hc.button_face
                        .unwrap_or(c.accent_fill.mul_alpha(ACCENT_FILL_TERTIARY_OPACITY)),
                ),
                on_outline(hc.button_text),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                fill(hc.window.unwrap_or(c.alt_fill_disabled)),
                outline(c.strong_stroke_disabled),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::CHECKED),
            [
                fill(hc.window.unwrap_or(c.accent_fill_disabled)),
                on_outline(hc.gray_text),
            ],
        )
        .build();
    let sized_to = |size: [f32; 2]| {
        [
            PartProp::MinSize(size.map(Some)),
            PartProp::MaxSize(size.map(Some)),
        ]
    };
    let thumb = RuleBuilder::new(PartStyle::default())
        .base([
            fill(hc.button_text.unwrap_or(c.window_foreground_muted)),
            PartProp::Stroke(Stroke::None),
            // No shadow under the knob, which grows and shrinks on the easing (windows.md E132,
            // E134).
            PartProp::Shadows(None),
            PartProp::Transition(Some(transition(SWITCH_THUMB_GROWS, motion))),
        ])
        .base(sized_to([SWITCH_THUMB_DIAMETER; 2]))
        // The on thumb's diameter, `switch.thumb_diameter` (the constant's citation), stated for
        // `CHECKED` (spec §2, `from_state`).
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            std::iter::once(fill(hc.highlight_text.unwrap_or(c.accent_foreground)))
                .chain(sized_to([SWITCH_THUMB_DIAMETER; 2])),
        )
        .rule(
            on(WidgetState::HOVER),
            sized_to([SWITCH_THUMB_DIAMETER_HOVER; 2]),
        )
        .rule(
            on(WidgetState::PRESSED),
            sized_to(SWITCH_THUMB_SIZE_PRESSED),
        )
        // ToggleSwitchKnobFillOffPointerOver, …Pressed are the rest's, and so are the on ones
        // (ToggleSwitch_themeresources.xaml at microsoft-ui-xaml 2.7.2); under high contrast not.
        .rules(
            hc.highlight.into_iter().flat_map(|_| {
                [WidgetState::HOVER, WidgetState::PRESSED]
                    .map(|state| on(state).except(WidgetState::CHECKED))
            }),
            hc.highlight.map(fill),
        )
        .rules(
            hc.button_text.into_iter().flat_map(|_| {
                [WidgetState::HOVER, WidgetState::PRESSED]
                    .map(|state| on(state | WidgetState::CHECKED))
            }),
            hc.button_text.map(fill),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                fill(c.disabled_text),
                PartProp::Transition(Some(transition(MOTION_STANDARD, motion))),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::CHECKED),
            [fill(hc.gray_text.unwrap_or(c.accent_text_disabled))],
        )
        .build();
    let mut switch = SwitchWidget::new(
        WidgetOrigin::Native,
        track,
        thumb,
        switch_label(c, hc, typography),
        // `label_side`, `label_gap_stretches`: the template's inner grid is
        // `HorizontalAlignment="Left"`, its columns `Auto`, 12, `Auto`, the content after the
        // switch (ToggleSwitch_themeresources.xaml:493-503, :505-506 at microsoft-ui-xaml
        // 8463f45), so the label keeps to the track.
        Some(LabelSide::Trailing),
        Some(SWITCH_LABEL_GAP),
        Some(false),
        // The template holds track, line and knob alone (windows.md E97).
        Some(false),
        // 0.7.2: `switch.disabled_opacity` is `defaults.disabled_opacity` where unstated.
        Some(DISABLED_OPACITY),
    );
    // `switch.container`: windows.md E134: the system's focus ring goes round the track and the
    // content alike, at the ring's distances from the track
    switch.container = RuleBuilder::new(PartStyle::default())
        .base([control_focus(
            c,
            roles,
            SWITCH_FOCUS_RING_OFFSET,
            CHECK_FOCUS_RING_CORNER_RADIUS,
        )])
        .build();
    switch
}

/// The switch's On and Off content: the content presenters'
/// `Foreground` is the style's, `ToggleSwitchContentForeground` =
/// `TextFillColorPrimaryBrush` (ToggleSwitch_themeresources.xaml:505-506,
/// :191, :127 and :7 at microsoft-ui-xaml 8463f45), the body's colour, in
/// `ContentControlThemeFontFamily` at `ControlContentThemeFontSize` 14
/// (:195-196; generic.xaml:3939, :3961), the body font, Normal weight (the
/// style sets none, :190-202); the PointerOver, Pressed and On states animate
/// no presenter's `Foreground` (:245-324, :461-487), and `Disabled` sets both
/// to `ToggleSwitchContentForegroundDisabled` = `TextFillColorDisabledBrush`
/// (:325-336, :128 and :8), on or off; under high contrast
/// `SystemColorGrayTextColorBrush` (:68), `hc`'s grey text.
fn switch_label(
    c: &SchemeColors,
    hc: &HighContrast,
    typography: &Typography,
) -> RuleSet<TextStyle, TextProp> {
    let same = [
        RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
        RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
        RuleSelector::on(WidgetState::CHECKED),
    ];
    RuleBuilder::new(label(&typography.body, None))
        .rules(same, [TextProp::Color(typography.body.color)])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(hc.gray_text.unwrap_or(c.disabled_text))],
        )
        .build()
}

/// The dialog (ContentDialog; windows.md X1, X2, W-16, W-39, W-59): its panel
/// in the dialog's background where a palette states it (`surface_bg`), else
/// the content area's, in the surface's outline at the default width, the
/// large corners (`resolve_border_inheritance`), its shadow, under high
/// contrast none in a thicker outline, its size limits; the
/// title's, the content's and the button row's padding, and the line above the
/// row; centred; its title in the UI font at its own size and weight, its body
/// in the UI font (0.7.2: `dialog.title_font` and `body_font` are
/// `defaults.font` where unstated); no icon (D30), none on its buttons (E89).
/// It opens without a motion (R10) and leaves by one (E18).
fn dialog(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    typography: &Typography,
    units: FontUnits,
    layout: &LayoutMetrics,
    motion: Motion,
) -> DialogWidget {
    let mut panel = PartStyle::default();
    for prop in [
        // `dialog.background_color`: platform-facts.md (§2.22)
        fill(roles.dialog.background.unwrap_or(c.dialog_fill)),
        stroke(popup_border_width(hc, layout), c.surface_stroke),
        // `dialog.border.corner_radius`: platform-facts.md (§2.22, §2.1.6)
        corners(layout.corner_radius_lg),
        // The title's padding holds the room above the content; below it ContentDialogPadding's 24
        // stand over the line (windows-rows.md W-16, W-39).
        PartProp::Padding(Edges::new(
            0.0,
            DIALOG_PADDING,
            DIALOG_PADDING,
            DIALOG_PADDING,
        )),
        PartProp::MinSize([Some(DIALOG_MIN_WIDTH), Some(DIALOG_MIN_HEIGHT)]),
        PartProp::MaxSize([Some(DIALOG_MAX_WIDTH), Some(DIALOG_MAX_HEIGHT)]),
        popup_shadows(hc, &c.dialog_shadow),
    ] {
        panel.apply(&prop);
    }
    let mut title = sized(
        label(&typography.body, None),
        FontSize::Pt(DIALOG_TITLE_SIZE_PT),
        units,
    );
    title.weight = DIALOG_TITLE_WEIGHT;
    let mut dialog = DialogWidget::new(
        WidgetOrigin::Native,
        panel,
        title,
        label(&typography.body, None),
        IconStyle::default(),
        DIALOG_BUTTON_GAP,
        Some(DIALOG_BUTTON_ORDER),
        None,
    );
    dialog.header_padding = Some(Edges::new(
        DIALOG_PADDING,
        DIALOG_PADDING,
        DIALOG_TITLE_GAP,
        DIALOG_PADDING,
    ));
    dialog.footer_padding = Some(Edges::all(DIALOG_PADDING));
    dialog.area_line = Some(Stroke::uniform(
        DIALOG_AREA_LINE_WIDTH,
        hc.window_text.unwrap_or(c.window_border),
    ));
    // `dialog.area_line_placement`: windows-rows.md W-16, W-39 (measured in a dialog that does not
    // scroll): the line is the bottom edge of the content's area (`ContentDialogSeparatorThickness`
    // 0,0,0,1, ContentDialog_themeresources.xaml at microsoft-ui-xaml 2.7.2), so it stands always
    dialog.area_line_placement = Some(DialogAreaLinePlacement::FooterAlways);
    // ContentDialog's CommandSpace in ContentDialogBackground, the window's background
    // (ContentDialog_themeresources.xaml at microsoft-ui-xaml 2.7.2; windows.md X2).
    dialog.button_row.apply(&fill(
        // `defaults.background_color`: platform-facts.md (§2.1.3)
        roles.window.background.unwrap_or(c.window_background),
    ));
    dialog.placement = Some(DialogPlacement::Centered);
    dialog.button_icons = Some(false);
    // ContentDialog has no close button in its title, and no margin keeps it off the window's edge
    // (windows.md E141).
    dialog.close_button = Some(false);
    dialog.window_margin = Some(0.0);
    // `dialog.button_row_shares`, `dialog.text_align`: windows-rows.md W-16, W-39;
    // ContentDialog_themeresources.xaml at microsoft-ui-xaml 2.7.2: the columns of the buttons `*`
    // and 8 apart, a lone button in the last of two (`PrimaryVisible`, `SecondaryVisible`,
    // `CloseVisible`); the title's `HorizontalAlignment` Left
    // so the shares are of 2 columns at least
    dialog.button_row_shares = Some(DialogButtonShares::Equal { min_shares: 2 });
    dialog.text_align = Some(DialogTextAlign::Start);
    dialog.exit_transition = Some(transition(DIALOG_EXIT, motion));
    dialog
}

/// The combo box: `ControlFillColorDefault` in the elevation border's colour
/// ([`elevation_border`]) and its edge ([`control_elevation`]) at the default
/// radius and width (`resolve_border_inheritance`), outside the fill (the
/// module documentation), no shadow, padded, of least sizes, its
/// hover and disabled fills, its outline under high contrast the button text,
/// the highlight hovered and pressed and the grey text disabled where no
/// palette `palette` is kept under high contrast ([`unless_palette`]); the
/// window's text, the disabled text's colour when disabled; its arrow's size
/// and column. Its open list (windows.md W-11, W-58): the acrylic's
/// fallback colour in the flyout's outline, the large corners, padded above
/// and below, of a least width, its rows padded in a margin, in their own corners and the
/// fills of [`item_fills`]; it leaves by its opacity (E75). Under high contrast
/// the field is the button face, hovered the window colour, and the list the
/// button face in the button text (windows.md D33).
#[allow(
    clippy::too_many_arguments,
    reason = "the colours, the high-contrast ones and the palette over them, the typography, the layout, and the direction and the motion its padding and its list's exit follow"
)]
fn combo_box(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    palette: Option<&Palette>,
    typography: &Typography,
    layout: &LayoutMetrics,
    direction: Direction,
    motion: Motion,
) -> ComboBoxWidget {
    // ComboBoxBorderBrush = ControlElevationBorderBrush, its three sides (`elevation_stroke`), as
    // disabled ComboBoxBorderBrushDisabled = ControlStrokeColorDefaultBrush
    // (ComboBox_themeresources.xaml:264, :267 / :54, :57 at microsoft-ui-xaml 8463f45); under high
    // contrast SystemColorButtonTextColor, the button text, and disabled SystemColorGrayTextColor
    // (ComboBox_themeresources.xaml:159 > generic.xaml:2041, :162 > generic.xaml:2025 at
    // microsoft-ui-xaml 2.5.1; `docs/todo_v0.7.1_model-completeness-spike-w-coverage.md` on
    // `v0.8.0-rc1`, rows ComboBoxBorderBrush and ComboBoxBorderBrushDisabled).
    let rest_border = unless_palette(hc.button_text, palette).or(elevation_border(c, hc, roles));
    // `combo_box.border.line_width`: platform-facts.md (§2.24, §2.1.6)
    let outline = rest_border.map(|color| outside_stroke(layout.border_width, color));
    let highlight = unless_palette(hc.highlight, palette);
    // Its edge, at rest and hovered, not disabled (`elevation_edge`): ComboBoxBorderBrushPressed
    // and …Disabled are flat (ComboBox_themeresources.xaml:266-267 / :56-57 at microsoft-ui-xaml
    // 8463f45), the pressed rule's and the base's outline.
    // `combo_box.border.line_width`: platform-facts.md (§2.24, §2.1.6)
    let elevated = control_elevation(c, hc, layout.border_width);
    let field = RuleBuilder::new(PartStyle::default())
        .base([fill(hc.button_face.unwrap_or(c.control_fill))])
        .base(outline.clone())
        .base([
            // `combo_box.border.corner_radius`: platform-facts.md (§2.24, §2.1.6)
            corners(layout.corner_radius),
            // `combo_box.border.shadow_enabled`: platform-facts.md (§2.24): no shadow
            PartProp::Shadows(None),
            PartProp::Padding(physical_edges(
                Edges::new(
                    COMBO_BOX_PADDING_TOP,
                    COMBO_BOX_PADDING_RIGHT,
                    COMBO_BOX_PADDING_BOTTOM,
                    COMBO_BOX_PADDING_LEFT,
                ),
                direction,
            )),
            PartProp::MinSize([Some(COMBO_BOX_MIN_WIDTH), Some(COMBO_BOX_MIN_HEIGHT)]),
            PartProp::Margin(Edges::ZERO),
            // HighlightBackground, 2 wide and 2 off the field, its own fill in between: the
            // system's ring is off. Its CornerRadius 7 is that of the middle of its line: 6 at the
            // inner edge and 8 at the outer, the field's 4 kept concentric, so no corners are
            // stated. Each state's look comes at once (windows.md E132, E137).
            PartProp::Focus(Some(Arc::new(FocusIndicator {
                returns_with_window: Some(FOCUS_RING_RETURNS),
                kept_at_press: Some(FOCUS_RING_KEPT_AT_PRESS),
                ..FocusIndicator::new(
                    FocusKind::Ring,
                    Stroke::uniform(
                        COMBO_BOX_FOCUS_RING_WIDTH,
                        // `defaults.focus_ring_color`: platform-facts.md (§2.1.5),
                        // FocusStrokeColorOuter
                        hc.highlight.unwrap_or(roles.focus_ring),
                    ),
                    Stroke::uniform(
                        COMBO_BOX_FOCUS_RING_WIDTH,
                        hc.highlight.unwrap_or(c.control_fill),
                    ),
                    COMBO_BOX_FOCUS_RING_WIDTH,
                    None,
                    Some(FocusTrigger::KeyboardOnly),
                )
            }))),
            PartProp::Transition(Some(AT_ONCE)),
        ])
        .rules(
            elevated
                .as_ref()
                .map(|_| RuleSelector::on(WidgetState::NONE).except(WidgetState::DISABLED)),
            elevated.clone(),
        )
        // Hovered, the edge as at rest: ComboBoxBorderBrushPointerOver = ControlElevationBorderBrush,
        // the rest brush (ComboBox_themeresources.xaml:265 / :55, rest :264 / :54, PointerOver
        // :416-417 at microsoft-ui-xaml 8463f45); under high contrast SystemColorHighlightColor
        // (ComboBox_themeresources.xaml:160 > generic.xaml:2072 at microsoft-ui-xaml 2.5.1;
        // `docs/todo_v0.7.1_model-completeness-spike-w-coverage.md` on `v0.8.0-rc1`, row
        // ComboBoxBorderBrushPointerOver).
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            std::iter::once(fill(hc.window.unwrap_or(c.control_fill_hover))).chain(
                // `combo_box.border.line_width`: platform-facts.md (§2.24, §2.1.6)
                highlight
                    .map(|color| outside_stroke(layout.border_width, color))
                    .or(outline),
            ),
        )
        .rules(
            elevated
                .as_ref()
                .filter(|_| highlight.is_none())
                .map(|_| RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED)),
            elevated.filter(|_| highlight.is_none()),
        )
        // ComboBoxBackgroundPressed = ControlFillColorTertiary (ComboBox_themeresources.xaml:244,
        // Pressed state :433 at microsoft-ui-xaml 8463f45); ComboBoxBorderBrushPressed = ControlStrokeColorDefaultBrush, flat (:266 / :56, Pressed
        // :435-436; Common_themeresources_any.xaml:333 / :129 → :243 / :39), the colour of the
        // elevation border's three sides, which a palette's `border` replaces as at rest; under
        // high contrast SystemColorHighlightColor (ComboBox_themeresources.xaml:161 >
        // generic.xaml:2071 at microsoft-ui-xaml 2.5.1;
        // `docs/todo_v0.7.1_model-completeness-spike-w-coverage.md` on `v0.8.0-rc1`, row
        // ComboBoxBorderBrushPressed).
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            std::iter::once(fill(hc.button_face.unwrap_or(c.control_fill_pressed))).chain(
                // `combo_box.border.line_width`: platform-facts.md (§2.24, §2.1.6)
                highlight
                    .or(rest_border)
                    .map(|color| outside_stroke(layout.border_width, color)),
            ),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            std::iter::once(fill(hc.button_face.unwrap_or(c.control_fill_disabled))).chain(
                // `combo_box.border.line_width`: platform-facts.md (§2.24, §2.1.6)
                unless_palette(hc.gray_text, palette)
                    .map(|color| outside_stroke(layout.border_width, color)),
            ),
        )
        .build();
    // Hovered, the label as at rest: ComboBoxForegroundPointerOver = TextFillColorPrimary
    // (ComboBox_themeresources.xaml:251, :250); pressed, ComboBoxForegroundPressed =
    // TextFillColorSecondary (:252, Pressed state :439), with the keyboard's focus
    // ComboBoxForegroundFocusedPressed = TextFillColorPrimary (windows.md E137); under high contrast
    // the button text in each (the same file at 2.7.2).
    let text = hc.button_text.unwrap_or(c.window_foreground);
    let muted = hc.button_text.unwrap_or(c.window_foreground_muted);
    let focused_pressed = || {
        RuleSelector::on(WidgetState::FOCUS_VISIBLE | WidgetState::PRESSED)
            .except(WidgetState::DISABLED)
    };
    let label = RuleBuilder::new(label(&typography.body, Some(text)))
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [TextProp::Color(text)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [TextProp::Color(muted)],
        )
        .rule(focused_pressed(), [TextProp::Color(text)])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.disabled_text)],
        )
        .build();
    // ComboBoxPlaceHolderForeground, …PointerOver and …FocusedPressed = TextFillColorSecondary,
    // …Pressed = TextFillColorTertiary, …Disabled = TextFillColorDisabled, in the field's own font
    // (windows.md E137); so on the label's baseline.
    let placeholder = RuleBuilder::new(TextStyle::default())
        .base([TextProp::Color(c.window_foreground_muted)])
        .base(
            typography
                .body
                .centre_baseline
                .map(TextProp::CentreBaseline),
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [TextProp::Color(c.text_tertiary)],
        )
        .rule(
            focused_pressed(),
            [TextProp::Color(c.window_foreground_muted)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.disabled_text)],
        )
        .build();
    // ComboBoxDropDownGlyphForeground = TextFillColorSecondary (windows.md W-11), …FocusedPressed a
    // colour of its own (windows.md E137). An editable box's glyph is the same one in the same
    // brush, ComboBoxEditableDropDownGlyphForeground, pressed with the focus in its text too: it
    // has no FocusedPressed (windows-rows.md W-128).
    let glyph = || {
        RuleBuilder::new(IconStyle::default())
            .base([
                IconProp::Size(COMBO_BOX_ARROW_SIZE),
                IconProp::StrokeWidth(Some(ARROW_MARK_STROKE_WIDTH)),
                IconProp::Color(muted),
            ])
            .rule(
                RuleSelector::on(WidgetState::DISABLED),
                [IconProp::Color(c.disabled_text)],
            )
    };
    let edit_chevron = glyph().build();
    let chevron = glyph()
        .rule(
            focused_pressed(),
            [IconProp::Color(
                hc.button_text.unwrap_or(c.arrow_focused_pressed),
            )],
        )
        .build();
    // DropDownOverlay, an editable box's alone: clear at rest, ComboBoxDropDownBackgroundPointerOver
    // = SubtleFillColorSecondary hovered, …PointerPressed = SubtleFillColorTertiary pressed and, with
    // the focus in the text, ComboBoxFocusedDropDownBackgroundPointerPressed =
    // ControlAltFillColorQuarternary, each set without a fade; under high contrast the window's
    // colour hovered and the button face pressed (windows-rows.md W-129).
    let overlay = |states| RuleSelector::on(states).except(WidgetState::DISABLED);
    let edit_arrow_button = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            corners(COMBO_BOX_EDIT_ARROW_BUTTON_CORNER_RADIUS),
            PartProp::Margin(COMBO_BOX_EDIT_ARROW_BUTTON_MARGIN),
            PartProp::MinSize([Some(COMBO_BOX_EDIT_ARROW_BUTTON_WIDTH), None]),
            PartProp::MaxSize([Some(COMBO_BOX_EDIT_ARROW_BUTTON_WIDTH), None]),
            PartProp::Transition(Some(AT_ONCE)),
        ])
        .rule(
            overlay(WidgetState::HOVER),
            [fill(hc.window.unwrap_or(c.subtle_fill))],
        )
        .rule(
            overlay(WidgetState::PRESSED),
            [fill(hc.button_face.unwrap_or(c.subtle_fill_pressed))],
        )
        .rule(
            overlay(WidgetState::FOCUSED | WidgetState::PRESSED),
            [fill(hc.button_face.unwrap_or(c.alt_fill_quarternary))],
        )
        .build();
    let list = RuleBuilder::new(PartStyle::default())
        .base([
            fill(hc.button_face.unwrap_or(c.acrylic_fill)),
            stroke(
                // `defaults.border.line_width`: platform-facts.md (§2.1.6), the list's line
                // (windows.md E78)
                layout.border_width,
                hc.button_text.unwrap_or(c.flyout_stroke),
            ),
            // `defaults.border.corner_radius_lg`: platform-facts.md (§2.1.6), OverlayCornerRadius
            // (windows.md E78)
            corners(layout.corner_radius_lg),
            PartProp::Padding(COMBO_BOX_LIST_PADDING),
            PartProp::MinSize([Some(COMBO_BOX_LIST_MIN_WIDTH), None]),
            PartProp::MaxSize([None, Some(COMBO_BOX_LIST_MAX_HEIGHT)]),
            // As wide as the field (windows-rows.md W-58).
            PartProp::Margin(Edges::ZERO),
            popup_shadows(hc, &c.menu_shadow),
            // It does not fade in: `combo_box.list_unroll` brings it (windows.md E75, E137).
            PartProp::Transition(Some(AT_ONCE)),
        ])
        .build();
    let item = item_fills(
        RuleBuilder::new(PartStyle::default()).base([
            PartProp::Padding(COMBO_BOX_ITEM_PADDING),
            PartProp::Margin(COMBO_BOX_ITEM_MARGIN),
            corners(COMBO_BOX_ITEM_CORNER_RADIUS),
            // Nothing drawn at rest, and a line in the fill's own brush in the other states, which
            // is the fill (windows.md E137; windows-rows.md W-118).
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Shadows(None),
            PartProp::Transition(Some(AT_ONCE)),
        ]),
        c,
        hc,
    )
    .build();
    let item_label = item_texts(
        &typography.body,
        hc,
        c.window_foreground,
        c.window_foreground_muted,
        c.disabled_text,
    )
    .build();
    let mut combo_box = ComboBoxWidget::new(
        WidgetOrigin::Native,
        field,
        label,
        chevron,
        Some(COMBO_BOX_ARROW_AREA_WIDTH),
        // `combo_box.disabled_opacity`: platform-facts.md (§2.24, §2.1.6)
        Some(roles.disabled_opacity),
    );
    combo_box.edit_chevron = edit_chevron;
    combo_box.edit_arrow_button = edit_arrow_button;
    combo_box.placeholder = placeholder;
    combo_box.list = list;
    combo_box.item = item;
    combo_box.item_label = item_label;
    // ComboBoxItemPillFillBrush, under high contrast SystemControlHighlightListAccentLowBrush, the
    // highlight (ComboBox_themeresources.xaml at microsoft-ui-xaml 2.7.2).
    combo_box.selection_indicator = selection_bar(
        SELECTION_BAR_CORNER_RADIUS,
        hc.highlight.unwrap_or(c.accent_fill),
    )
    .base([PartProp::Margin(physical_edges(
        COMBO_BOX_SELECTION_BAR_MARGIN,
        direction,
    ))])
    .rule(
        RuleSelector::on(WidgetState::SELECTED | WidgetState::PRESSED)
            .except(WidgetState::DISABLED),
        [PartProp::MinSize([
            Some(SELECTION_BAR_WIDTH),
            Some(COMBO_BOX_PRESSED_BAR_HEIGHT),
        ])],
    )
    .build();
    combo_box.list_exit_transition = Some(transition(COMBO_BOX_LIST_EXIT, motion));
    // `combo_box.list_unroll`, `combo_box.list_exit_unroll`: windows.md E75: the list stands
    // still and its clip moves. WinUI's clips it about the field it lies over; beside the field
    // its far end alone moves
    combo_box.list_unroll = Some(PanelUnroll::new(
        COMBO_BOX_LIST_HIDDEN,
        false,
        transition(MOTION_STANDARD, motion),
    ));
    combo_box.list_exit_unroll = Some(PanelUnroll::new(
        COMBO_BOX_LIST_ROLLED_UP,
        false,
        transition(MOTION_FAST, motion),
    ));
    // windows.md E56 to E61
    combo_box.interaction = Some(ComboBoxInteraction::WinUiComboBox);
    combo_box
}

/// The segmented control: a track of `ControlAltFillColorSecondary` in its
/// own outline at the default width and corners
/// (`resolve_border_inheritance`), no shadow; segments of a least height,
/// padded, their hover layer and the selected one's own fill; the UI font's
/// colour, which the selected segment keeps
/// (`segmented_control.active_text_color`). Under high contrast the track is
/// the button face in the highlight, the selected segment the highlight, the
/// text the button text and the selected one the highlight's text
/// ([`HighContrast`]).
fn segmented_control(
    c: &SchemeColors,
    hc: &HighContrast,
    typography: &Typography,
    layout: &LayoutMetrics,
    direction: Direction,
    motion: Motion,
) -> SegmentedControlWidget {
    let hover_layer = |position| {
        RuleSelector::on(WidgetState::NONE)
            .except(WidgetState::SELECTED)
            .position(position)
    };
    let track = RuleBuilder::new(PartStyle::default())
        .base([
            fill(hc.button_face.unwrap_or(c.control_alt_fill)),
            // The fill ends at the outline's inner edge: the group's template border states no
            // `BackgroundSizing` (Segmented.xaml:69-73 at Windows Community Toolkit
            // v8.2.251219), so it is `Border`'s default, `InnerBorderEdge` (the module
            // documentation), and platform-facts.md (§2.25) disabled_opacity composes the edge
            // over the window, not over the group's fill.
            // `segmented_control.border.line_width`: platform-facts.md (§2.25, §2.1.6)
            outside_stroke(layout.border_width, c.control_stroke),
            // `segmented_control.border.corner_radius`: platform-facts.md (§2.25, §2.1.6)
            corners(layout.corner_radius),
            // `segmented_control.border.shadow_enabled`: platform-facts.md (§2.25): no shadow
            PartProp::Shadows(None),
            // Segmented's Padding 0 (windows.md E133).
            PartProp::Padding(Edges::ZERO),
        ])
        .build();
    let segment = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([None, Some(SEGMENT_HEIGHT)]),
            PartProp::Padding(Edges::new(
                SEGMENT_PADDING_TOP,
                SEGMENT_PADDING_HORIZONTAL,
                SEGMENT_PADDING_BOTTOM,
                SEGMENT_PADDING_HORIZONTAL,
            )),
            // `segmented_control.border.corner_radius`: platform-facts.md (§2.25, §2.1.6), on each
            // item too
            corners(layout.corner_radius),
            // At rest neither a fill nor an outline, under high contrast both in the track's
            // button face; no shadow in any state (windows.md E132, E133).
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Shadows(None),
            // An item has no margin; the 1 between two is SEGMENT_GAP (windows.md E133).
            PartProp::Margin(Edges::ZERO),
            fill_fades(WidgetState::SELECTED, motion),
        ])
        // PART_Hover, which the pointer fills, inside an item that is not selected (windows.md
        // E16; windows-rows.md W-14, W-53, measured: 55 x 24 at 2, 4 in 59 x 32).
        .rule(
            hover_layer(GroupPosition::First),
            [PartProp::Margin(physical_edges(
                SEGMENT_HOVER_MARGIN_FIRST,
                direction,
            ))],
        )
        .rule(
            hover_layer(GroupPosition::Middle),
            [PartProp::Margin(SEGMENT_HOVER_MARGIN)],
        )
        .rule(
            hover_layer(GroupPosition::Last),
            [PartProp::Margin(physical_edges(
                SEGMENT_HOVER_MARGIN_LAST,
                direction,
            ))],
        )
        // Hovered and pressed, no outline, as at rest: the item's BorderBrush is
        // SegmentedItemBorderBrush = ControlFillColorTransparent (SegmentedItem.xaml:384,
        // :138-139 / :21-22 at Windows Community Toolkit v8.2.251219; Common_themeresources_any.xaml
        // :310 / :106 at microsoft-ui-xaml 8463f45); PointerOver and Pressed set PART_Hover's
        // Background and the foregrounds only (SegmentedItem.xaml:427-476).
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER)
                    .except(WidgetState::DISABLED)
                    .except(WidgetState::SELECTED),
                RuleSelector::on(WidgetState::PRESSED)
                    .except(WidgetState::DISABLED)
                    .except(WidgetState::SELECTED),
            ],
            [PartProp::Stroke(Stroke::None)],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(hc.highlight.unwrap_or(c.subtle_fill))],
        )
        // SegmentedItemBackgroundPressed = SubtleFillColorTertiary (SegmentedItem.xaml:132 at
        // Windows Community Toolkit v8.2.251219).
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(hc.highlight.unwrap_or(c.subtle_fill_pressed))],
        )
        // SegmentedItemBorderBrushSelected = ControlElevationBorderBrush (windows.md E16, W-14),
        // under high contrast the window text (Common_themeresources_any.xaml at microsoft-ui-xaml
        // 2.7.2).
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            std::iter::once(fill(hc.highlight.unwrap_or(c.control_fill))).chain(
                // `defaults.border.line_width`: platform-facts.md (§2.1.6), the item's own,
                // `SegmentedItemBorderThickness` 1 (windows-rows.md W-14)
                hc.window_text
                    .map(|color| outside_stroke(layout.border_width, color))
                    .or(control_elevation(c, hc, layout.border_width)),
            ),
        )
        .build();
    // `segmented_control.active_text_color`: platform-facts.md (§2.25), the selected item lettered
    // TextFillColorPrimary, the rest colour, under high contrast the highlight's text; stated for
    // `SELECTED` (spec §2, `from_state`).
    // Hovered, the rest colour: SegmentedItemForegroundPointerOver = TextFillColorPrimary
    // (SegmentedItem.xaml:152, :150); pressed, SegmentedItemForegroundPressed =
    // TextFillColorSecondary (:156).
    let segment_text = label(&typography.body, hc.button_text);
    let selected_text = hc.highlight_text.unwrap_or(segment_text.color);
    let (selectors, color) = rest_color_rules(&segment_text, [WidgetState::HOVER]);
    let segment_label = RuleBuilder::new(segment_text)
        .rules(selectors, color)
        // Under high contrast SegmentedItemForegroundPointerOver is the highlight's text too
        // (backlog 1636).
        .rules(
            hc.highlight_text
                .map(|_| RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED)),
            hc.highlight_text.map(TextProp::Color),
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [TextProp::Color(
                hc.highlight_text.unwrap_or(c.window_foreground_muted),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            [TextProp::Color(selected_text)],
        )
        .rules(
            hc.gray_text
                .map(|_| RuleSelector::on(WidgetState::DISABLED)),
            hc.gray_text.map(TextProp::Color),
        )
        .build();
    let mut segmented = SegmentedControlWidget::new(
        WidgetOrigin::Native,
        track,
        segment,
        segment_label,
        // Nothing is drawn between two items, in any state (windows-rows.md W-53, measured).
        RuleBuilder::new(PartStyle::default())
            .base([PartProp::Fill(Paint::None), PartProp::Stroke(Stroke::None)])
            .build(),
        SEGMENT_SEPARATOR_WIDTH,
        Some(SEGMENT_DISABLED_OPACITY),
    );
    segmented.segment_gap = Some(SEGMENT_GAP);
    // SegmentedPillBackground, …PointerOver, …Pressed and …Disabled: the accent's fills, under
    // high contrast the window colour in each (SegmentedItem.xaml at Windows Community Toolkit
    // v8.2.251219; Common_themeresources_any.xaml at microsoft-ui-xaml 2.7.2).
    let pill = |color: Color| fill(hc.window.unwrap_or(color));
    segmented.indicator = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([Some(SEGMENT_PILL_WIDTH), Some(SEGMENT_PILL_HEIGHT)]),
            corners(SEGMENT_PILL_CORNER_RADIUS),
            PartProp::Margin(Edges::new(0.0, 0.0, SEGMENT_PILL_MARGIN_BOTTOM, 0.0)),
        ])
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            [pill(c.accent_fill)],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED | WidgetState::HOVER),
            [pill(c.accent_fill.mul_alpha(ACCENT_FILL_SECONDARY_OPACITY))],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED | WidgetState::PRESSED)
                .except(WidgetState::DISABLED),
            [
                pill(c.accent_fill.mul_alpha(ACCENT_FILL_TERTIARY_OPACITY)),
                PartProp::MinSize([Some(SEGMENT_PILL_WIDTH_PRESSED), Some(SEGMENT_PILL_HEIGHT)]),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED | WidgetState::DISABLED),
            [pill(c.accent_fill_disabled)],
        )
        .build();
    segmented
}

/// The card (the Toolkit's SettingsCard; windows.md E85, U43, U44, U46): the
/// card's background where a palette states it (`surface_bg`), else the
/// view's (0.7.2: `card.background_color` is `defaults.surface_color` where
/// unstated) in its outline, of its own width and corners, no shadow, padded,
/// of least sizes. Under high contrast the button face in the button text
/// where no palette `palette` is kept (windows-rows.md W-107).
fn card(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    palette: Option<&Palette>,
) -> CardWidget {
    // `card.background_color`: platform-facts.md (§2.26, §2.1.3)
    let ground = unless_palette(hc.button_face, palette)
        .or(roles.card.background)
        .or(roles.view.background);
    let line = unless_palette(hc.button_text, palette).unwrap_or(c.window_border);
    let container = RuleBuilder::new(PartStyle::default())
        .base(ground.map(fill))
        .base([
            stroke(CARD_BORDER_WIDTH, line),
            corners(CARD_CORNER_RADIUS),
            // `card.border.shadow_enabled`: windows.md U46, D40
            PartProp::Shadows(None),
            PartProp::Padding(Edges::all(CARD_PADDING)),
            PartProp::MinSize(CARD_MIN_SIZE),
            // A card that is no button takes no focus (windows.md E141).
            PartProp::Focus(None),
        ])
        .build();
    CardWidget::new(WidgetOrigin::Native, container)
}

/// The expander: the default border, its colour, radius and width
/// (`resolve_border_inheritance`), no shadow; a header of a least height,
/// padded; the arrow's size and colour (the window's text), side and gap; the
/// content indented; the frame drawn. Under high contrast the header is the
/// button face in the button text, the highlight under the pointer and the
/// grey text disabled, its outline thicker (windows.md D33).
fn expander(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    direction: Direction,
) -> ExpanderWidget {
    let on = |states: WidgetState| RuleSelector::on(states).except(WidgetState::DISABLED);
    let outline = |color: Color| stroke(popup_border_width(hc, layout), color);
    // Under high contrast ExpanderHeaderBorderBrush is the button text, …PointerOverBrush and
    // …PressedBrush the highlight and ExpanderHeaderDisabledBorderBrush the grey text
    // (Expander_themeresources.xaml at microsoft-ui-xaml 2.7.2).
    let container = RuleBuilder::new(PartStyle::default())
        // `expander.border.color`: platform-facts.md (§2.27, §2.1.3)
        .base(hc.button_text.or(roles.window.border).map(outline))
        .base([
            // `expander.border.corner_radius`: platform-facts.md (§2.27, §2.1.6)
            corners(layout.corner_radius),
            // `expander.border.shadow_enabled`: platform-facts.md (§2.27): no shadow
            PartProp::Shadows(None),
            // The frame has no fill of its own: the header and the content each have one (windows.md
            // E26, E141).
            PartProp::Fill(Paint::None),
        ])
        .rules(
            hc.highlight
                .into_iter()
                .flat_map(|_| [on(WidgetState::HOVER), on(WidgetState::PRESSED)]),
            hc.highlight.map(outline),
        )
        .rules(
            hc.gray_text
                .map(|_| RuleSelector::on(WidgetState::DISABLED)),
            hc.gray_text.map(outline),
        )
        .build();
    let ground = fill(hc.button_face.unwrap_or(c.view_background));
    let header = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([None, Some(EXPANDER_HEADER_HEIGHT)]),
            PartProp::Padding(physical_edges(
                Edges::new(
                    EXPANDER_PADDING_VERTICAL,
                    EXPANDER_PADDING_RIGHT,
                    EXPANDER_PADDING_VERTICAL,
                    EXPANDER_PADDING_LEFT,
                ),
                direction,
            )),
            // `expander.hover_background`: platform-facts.md (§2.27), the header's Background is
            // ExpanderHeaderBackground = CardBackgroundFillColorDefault (Expander.xaml:111;
            // Expander_themeresources.xaml:29; Common_themeresources_any.xaml:260 at
            // microsoft-ui-xaml 8463f45), which neither the PointerOver nor the Pressed state
            // sets (Expander_themeresources.xaml:122-165)
            ground.clone(),
        ])
        .rules([on(WidgetState::HOVER), on(WidgetState::PRESSED)], [ground])
        .build();
    // The arrow and the title: hovered and pressed as at rest, ExpanderHeaderForegroundPointerOver
    // and ExpanderHeaderForegroundPressed = TextFillColorPrimary (Expander_themeresources.xaml
    // :31-32, :30), under high contrast the highlight; disabled,
    // ExpanderHeaderDisabledForeground = TextFillColorDisabled.
    let arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(EXPANDER_ARROW_SIZE),
            IconProp::StrokeWidth(Some(ARROW_MARK_STROKE_WIDTH)),
            IconProp::Color(hc.button_text.unwrap_or(c.window_foreground)),
        ])
        .rules(
            hc.highlight
                .into_iter()
                .flat_map(|_| [on(WidgetState::HOVER), on(WidgetState::PRESSED)]),
            hc.highlight.map(IconProp::Color),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.disabled_text)],
        )
        .build();
    let title = label(&typography.body, hc.button_text);
    let marked = TextProp::Color(hc.highlight.unwrap_or(title.color));
    let title = RuleBuilder::new(title)
        .rules([on(WidgetState::HOVER), on(WidgetState::PRESSED)], [marked])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.disabled_text)],
        )
        .build();
    // ExpanderChevronBackground, …PointerOverBackground and …PressedBackground, no line; under high
    // contrast the button face, hovered and pressed clear, in the outline of the header's colours
    // (Expander_themeresources.xaml at microsoft-ui-xaml 2.7.2).
    let arrow_button = RuleBuilder::new(PartStyle::default())
        .base(hc.button_text.map(outline))
        .base([
            fill(hc.button_face.unwrap_or(SUBTLE_FILL_TRANSPARENT)),
            PartProp::MinSize(EXPANDER_ARROW_BUTTON_SIZE),
            PartProp::MaxSize(EXPANDER_ARROW_BUTTON_SIZE),
            // `expander.border.corner_radius`: platform-facts.md (§2.27, §2.1.6), the chevron's box
            // too
            corners(layout.corner_radius),
            // ExpanderChevronMargin 20,0,8,0, whose 20 is `arrow_gap` (windows.md W-22)
            PartProp::Margin(physical_edges(
                Edges::new(0.0, EXPANDER_ARROW_BUTTON_INSET, 0.0, 0.0),
                direction,
            )),
        ])
        .rule(
            on(WidgetState::HOVER),
            std::iter::once(no_fill_in_high_contrast(hc, c.subtle_fill))
                .chain(hc.highlight.map(outline)),
        )
        .rule(
            on(WidgetState::PRESSED),
            std::iter::once(no_fill_in_high_contrast(hc, c.subtle_fill_pressed))
                .chain(hc.highlight.map(outline)),
        )
        .build();
    let mut expander = ExpanderWidget::new(
        WidgetOrigin::Native,
        container,
        header,
        title,
        arrow,
        Some(EXPANDER_ARROW_SIDE),
        Some(EXPANDER_ARROW_GAP),
        Some(EXPANDER_CONTENT_INDENT),
        Some(EXPANDER_FRAME_ENABLED),
    );
    expander.arrow_button = arrow_button;
    expander.content = RuleBuilder::new(PartStyle::default())
        .base([
            // `expander.content.fill`: windows.md E141, under high contrast the window's colour
            fill(hc.window.unwrap_or(c.card_fill_secondary)),
            PartProp::Padding(EXPANDER_CONTENT_PADDING),
        ])
        .build();
    expander
}

/// The kinds a message and a badge come in.
const STATUS_KINDS: [StatusKind; 4] = [
    StatusKind::Error,
    StatusKind::Warning,
    StatusKind::Success,
    StatusKind::Information,
];

/// The message (InfoBar; windows.md W-19, W-64): each kind's own fill in the
/// card's outline, the default corners, of a least height, padded before its
/// icon; the icon a disc in the kind's colour with the kind's symbol on it; the
/// window's text. Under high contrast the window colour in a thicker outline of
/// the button text, its icon the highlight and its text, over which
/// [`Plated`] lays what WinUI draws.
fn message(
    c: &SchemeColors,
    hc: &HighContrast,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    direction: Direction,
) -> MessageWidget {
    let kind_colors = |kind| match kind {
        StatusKind::Error => (c.error_background, c.error),
        StatusKind::Warning => (c.warning_background, c.warning),
        StatusKind::Success => (c.success_background, c.success),
        StatusKind::Information => (c.info_background, c.info),
    };
    let on = |kind| RuleSelector::on(WidgetState::NONE).matcher(Some(kind));
    let container = STATUS_KINDS.into_iter().fold(
        RuleBuilder::new(PartStyle::default()).base([
            stroke(
                popup_border_width(hc, layout),
                hc.button_text.unwrap_or(c.window_border),
            ),
            // `defaults.border.corner_radius`: platform-facts.md (§2.1.6), the bar's
            // (windows-rows.md W-64)
            corners(layout.corner_radius),
            // InfoBarMinHeight 48, InfoBarContentRootPadding 16,0,0,0 (windows.md W-19)
            PartProp::MinSize([None, Some(MESSAGE_MIN_HEIGHT)]),
            PartProp::Padding(physical_edges(
                Edges::new(0.0, 0.0, 0.0, MESSAGE_PADDING_LEFT),
                direction,
            )),
            // InfoBar's Severity is Informational where nothing sets it (windows.md E140).
            fill(kind_colors(StatusKind::Information).0),
        ]),
        |builder, kind| builder.rule(on(kind), [fill(kind_colors(kind).0)]),
    );
    // Two glyphs, one on the other, each in one colour: IconBackground, the disc, in the kind's
    // colour, and StandardIcon, the symbol, in TextFillColorInverse, under high contrast in the
    // highlight's text (windows.md E140; windows-rows.md W-108).
    let icon = STATUS_KINDS.into_iter().fold(
        RuleBuilder::new(IconStyle::default()).base([
            IconProp::Size(MESSAGE_ICON_SIZE),
            IconProp::Opacity(1.0),
            IconProp::RenderingMode(IconRenderingMode::Monochrome),
        ]),
        |builder, kind| {
            builder.rule(
                on(kind),
                [IconProp::Color(hc.highlight.unwrap_or(kind_colors(kind).1))],
            )
        },
    );
    // `message.symbol.color`: windows.md E140: TextFillColorInverse, which the status roles carry
    let ColorRoles {
        error,
        warning,
        success,
        info,
        ..
    } = roles;
    let on_status = |kind| {
        let role = match kind {
            StatusKind::Error => error,
            StatusKind::Warning => warning,
            StatusKind::Success => success,
            StatusKind::Information => info,
        };
        role.foreground
    };
    let symbol = STATUS_KINDS.into_iter().fold(
        RuleBuilder::new(IconStyle::default()).base([
            IconProp::Size(MESSAGE_ICON_SIZE),
            IconProp::Opacity(1.0),
            IconProp::RenderingMode(IconRenderingMode::Monochrome),
        ]),
        |builder, kind| {
            builder.rule(
                on(kind),
                [IconProp::Color(
                    hc.highlight_text.unwrap_or(on_status(kind)),
                )],
            )
        },
    );
    let mut message = MessageWidget::new(
        WidgetOrigin::Native,
        container.build(),
        RuleBuilder::new(label(&typography.body, None)).build(),
        icon.build(),
        Some(MESSAGE_ICON_TEXT_GAP),
    );
    message.symbol = symbol.build();
    message
}

/// The badge (InfoBadge with a number; windows.md W-20, W-64): round, of an
/// exact height, in the accent's fill whatever its kind, its small text in the
/// accent's text.
fn badge(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    units: FontUnits,
) -> BadgeWidget {
    let container = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.accent_fill),
            PartProp::Corners(Corners::pill()),
            PartProp::MinSize([Some(BADGE_HEIGHT); 2]),
            PartProp::MaxSize([None, Some(BADGE_HEIGHT)]),
            PartProp::Padding(BADGE_PADDING),
            // InfoBadge has no outline (windows.md E140).
            PartProp::Stroke(Stroke::None),
        ])
        .build();
    let text = sized(
        // `defaults.accent_text_color`: platform-facts.md (§2.1.3), the InfoBadge's Foreground
        // (windows-rows.md W-20)
        label(&typography.body, Some(roles.accent.foreground)),
        FontSize::Pt(BADGE_TEXT_SIZE_PT),
        units,
    );
    BadgeWidget::new(
        WidgetOrigin::Native,
        container,
        RuleBuilder::new(text).build(),
    )
}

/// The breadcrumb (BreadcrumbBar; windows.md W-21, W-63): items padded, in the
/// default corners, without a fill, their text the window's, the muted one
/// hovered and a fainter one pressed; the chevron's room. Under high contrast
/// the button text, the highlight hovered and pressed.
fn breadcrumb(
    c: &SchemeColors,
    hc: &HighContrast,
    typography: &Typography,
    layout: &LayoutMetrics,
) -> BreadcrumbWidget {
    let on = |states: WidgetState| RuleSelector::on(states).except(WidgetState::DISABLED);
    let item = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Padding(BREADCRUMB_ITEM_PADDING),
            // `defaults.border.corner_radius`: platform-facts.md (§2.1.6), an item's button
            // (windows-rows.md W-21)
            corners(layout.corner_radius),
            // BreadcrumbBarBackgroundBrush and BreadcrumbBarBorderBrush, transparent in every
            // scheme (windows.md E140).
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
        ])
        .build();
    // BreadcrumbBar's template is the row of its items alone (windows.md E140).
    let container = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Shadows(None),
            PartProp::Padding(Edges::ZERO),
            PartProp::Focus(None),
        ])
        .build();
    let item_label = RuleBuilder::new(label(
        &typography.body,
        Some(hc.button_text.unwrap_or(c.window_foreground)),
    ))
    .rule(
        on(WidgetState::HOVER),
        [TextProp::Color(
            hc.highlight.unwrap_or(c.window_foreground_muted),
        )],
    )
    .rule(
        on(WidgetState::PRESSED),
        [TextProp::Color(hc.highlight.unwrap_or(c.text_tertiary))],
    )
    .rule(
        RuleSelector::on(WidgetState::DISABLED),
        [TextProp::Color(c.disabled_text)],
    )
    .build();
    BreadcrumbWidget::new(
        WidgetOrigin::Native,
        container,
        item,
        item_label,
        Some(BREADCRUMB_ARROW_ROOM),
    )
}

/// The calendar (CalendarView; windows.md W-27, E88): the month's text
/// semibold, a day's height with the room round it, and the popup a date field
/// opens it in: the calendar's own fill and line in the large corners; the
/// weekdays' names semibold, and a line over a refused day. Under high
/// contrast the popup is the button face in the button text and has no shadow.
/// The popup comes as a popover does and is gone at once (windows-rows.md
/// W-138).
fn calendar(
    c: &SchemeColors,
    hc: &HighContrast,
    palette: Option<&Palette>,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: Motion,
) -> CalendarWidget {
    let mut title = label(&typography.body, hc.button_text);
    title.weight = CALENDAR_TITLE_WEIGHT;
    let mut calendar = CalendarWidget::new(
        WidgetOrigin::Native,
        None,
        title,
        Some(CALENDAR_CELL_HEIGHT),
        None,
        Some(CALENDAR_DAY_MARGIN),
    );
    for prop in [
        fill(c.input_active_fill),
        stroke(
            // `defaults.border.line_width`: platform-facts.md (§2.1.6) (windows-rows.md W-27)
            layout.border_width,
            hc.button_text.unwrap_or(c.elevation_stroke),
        ),
        // `popover.border.corner_radius`: platform-facts.md (§2.16, §2.1.6), the flyout the
        // calendar opens in (windows.md E88)
        corners(layout.corner_radius_lg),
        PartProp::Padding(Edges::ZERO),
        popup_shadows(hc, &c.flyout_shadow),
        PartProp::Transition(Some(transition(FLYOUT_ENTRANCE, motion))),
    ] {
        calendar.popup.apply(&prop);
    }
    calendar.popup_entrance_slide = flyout_slide(motion);
    calendar.popup_exit_transition = Some(AT_ONCE);
    // on a page the same box in the small corners (windows-rows.md W-27)
    for prop in [
        fill(c.input_active_fill),
        stroke(
            // `defaults.border.line_width`: platform-facts.md (§2.1.6) (windows-rows.md W-27)
            layout.border_width,
            hc.button_text.unwrap_or(c.elevation_stroke),
        ),
        // `defaults.border.corner_radius`: platform-facts.md (§2.1.6), the panel's corner 4
        // (windows-rows.md W-27)
        corners(layout.corner_radius),
    ] {
        calendar.container.apply(&prop);
    }
    // `calendar.weekday_label`: windows-rows.md W-27: the day's text SemiBold, 600. Its colour is the
    // day's number's, CalendarItemForeground (the template of CalendarView_themeresources_21h1.xaml
    // at microsoft-ui-xaml v2.7.2): TextFillColorPrimary, under high contrast the button text
    // (windows.md E130)
    calendar.weekday_label = label(&typography.body, hc.button_text);
    calendar.weekday_label.weight = CALENDAR_NAMES_WEIGHT;
    // `calendar.refused_day_strike`: windows.md E147; windows-rows.md W-27:
    // ControlStrongStrokeColorDefault, under high contrast the button text
    calendar.refused_day_strike = Some(DayStrike::new(
        hc.button_text.unwrap_or(c.strong_stroke),
        CALENDAR_STRIKE_WIDTH,
        CALENDAR_STRIKE_SIDE,
    ));
    calendar.day = calendar_day(c, hc, layout);
    calendar.day_label = calendar_day_label(c, hc, palette, typography);
    calendar
}

/// A day's box (windows-rows.md W-27; windows.md E130, which holds the keys,
/// the high contrast and the order): a circle, filled and outlined alike under the
/// pointer; the chosen day outlined in the accent; today filled with it and
/// without an outline, chosen or not, a chosen today with a second line inside
/// its edge in the text's colour.
fn calendar_day(
    c: &SchemeColors,
    hc: &HighContrast,
    layout: &LayoutMetrics,
) -> RuleSet<PartStyle, PartProp, Option<CalendarDay>> {
    let on = |states: WidgetState| RuleSelector::on(states).except(WidgetState::DISABLED);
    let today = Some(CalendarDay::Today);
    // `defaults.border.line_width`: platform-facts.md (§2.1.6), a day's (windows-rows.md W-27)
    let outline = |color: Color| outside_stroke(layout.border_width, color);
    let secondary = hc
        .highlight
        .unwrap_or(c.accent_fill.mul_alpha(ACCENT_FILL_SECONDARY_OPACITY));
    let tertiary = hc
        .highlight
        .unwrap_or(c.accent_fill.mul_alpha(ACCENT_FILL_TERTIARY_OPACITY));
    RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Corners(Corners::pill()),
            PartProp::MinSize([Some(CALENDAR_DAY_SIZE); 2]),
        ])
        // CalendarViewOutOfScopeBackground is transparent outside high contrast
        .rules(
            hc.button_face
                .map(|_| on(WidgetState::NONE).matcher(Some(CalendarDay::OtherMonth))),
            hc.button_face.map(fill),
        )
        .rule(
            on(WidgetState::HOVER),
            [
                fill(hc.window.unwrap_or(c.subtle_fill)),
                outline(hc.highlight.unwrap_or(c.subtle_fill)),
            ],
        )
        .rule(
            on(WidgetState::PRESSED),
            [
                fill(hc.window.unwrap_or(c.subtle_fill_pressed)),
                outline(hc.highlight.unwrap_or(c.subtle_fill_pressed)),
            ],
        )
        .rule(on(WidgetState::SELECTED), [outline(c.accent_fill)])
        .rule(
            on(WidgetState::SELECTED | WidgetState::HOVER),
            [outline(secondary)],
        )
        .rule(
            on(WidgetState::SELECTED | WidgetState::PRESSED),
            [outline(hc.highlight.unwrap_or(c.subtle_fill_pressed))],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED | WidgetState::DISABLED),
            [outline(hc.gray_text.unwrap_or(c.accent_fill_disabled))],
        )
        .rule(
            on(WidgetState::NONE).matcher(today),
            [fill(c.accent_fill), PartProp::Stroke(Stroke::None)],
        )
        .rule(
            on(WidgetState::HOVER).matcher(today),
            [fill(secondary), PartProp::Stroke(Stroke::None)],
        )
        .rule(
            on(WidgetState::PRESSED).matcher(today),
            [fill(tertiary), PartProp::Stroke(Stroke::None)],
        )
        .rule(
            on(WidgetState::SELECTED).matcher(today),
            [
                stroke(
                    // `defaults.border.line_width`: platform-facts.md (§2.1.6) (windows-rows.md
                    // W-27)
                    layout.border_width,
                    hc.highlight_text.unwrap_or(c.accent_foreground),
                ),
                PartProp::StrokeInset(CALENDAR_TODAY_LINE_INSET),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED).matcher(today),
            [
                fill(hc.highlight.unwrap_or(c.accent_fill_disabled)),
                outline(hc.gray_text.unwrap_or(c.accent_fill_disabled)),
            ],
        )
        .build()
}

/// A day's number, its brushes from the same rows ([`calendar_day`]). The
/// chosen day's under a press is AccentTextFillColorTertiary, the accent's
/// fill; a palette's accent is no text, so outside high contrast it stays the
/// palette's `link` there.
fn calendar_day_label(
    c: &SchemeColors,
    hc: &HighContrast,
    palette: Option<&Palette>,
    typography: &Typography,
) -> RuleSet<TextStyle, TextProp, Option<CalendarDay>> {
    let on = |states: WidgetState| RuleSelector::on(states).except(WidgetState::DISABLED);
    let chosen_pressed = if palette.is_some() && !hc.active() {
        c.link
    } else {
        c.accent_fill
    };
    let text = hc.button_text.unwrap_or(c.window_foreground);
    let other = Some(CalendarDay::OtherMonth);
    RuleBuilder::new(label(&typography.body, Some(text)))
        .rule(
            on(WidgetState::PRESSED),
            [TextProp::Color(
                hc.highlight.unwrap_or(c.window_foreground_muted),
            )],
        )
        .rule(
            on(WidgetState::NONE).matcher(other),
            [TextProp::Color(
                hc.hotlight.unwrap_or(c.window_foreground_muted),
            )],
        )
        .rule(
            on(WidgetState::HOVER).matcher(other),
            [TextProp::Color(hc.hotlight.unwrap_or(c.window_foreground))],
        )
        .rule(
            on(WidgetState::PRESSED).matcher(other),
            [TextProp::Color(hc.highlight.unwrap_or(c.text_tertiary))],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.disabled_text)],
        )
        .rule(
            on(WidgetState::SELECTED),
            [TextProp::Color(hc.highlight.unwrap_or(c.link))],
        )
        .rule(
            on(WidgetState::SELECTED | WidgetState::PRESSED),
            [TextProp::Color(chosen_pressed)],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED | WidgetState::DISABLED),
            [TextProp::Color(c.link_disabled)],
        )
        .rule(
            RuleSelector::on(WidgetState::NONE).matcher(Some(CalendarDay::Today)),
            [TextProp::Color(
                hc.highlight_text.unwrap_or(c.accent_foreground),
            )],
        )
        .build()
}

/// The group box (the Toolkit's HeaderedContentControl; windows.md E86): a
/// label in the body's own style right above its content, without a line, a
/// fill or a padding.
fn group_box(typography: &Typography) -> GroupBoxWidget {
    let container = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Padding(Edges::ZERO),
            PartProp::Shadows(None),
        ])
        .build();
    GroupBoxWidget::new(
        WidgetOrigin::Native,
        container,
        RuleBuilder::new(label(&typography.body, None)).build(),
        Some(TitleAlign::Start),
        Some(Edges::ZERO),
    )
}

#[cfg(all(test, feature = "serde"))]
mod snapshots;
#[cfg(test)]
mod tests;
