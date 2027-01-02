//! The `kde-breeze` preset's builder (spec §6): KDE Plasma's Breeze, light
//! and dark.
//!
//! The builder runs in three steps: the preset's constants, one table per
//! scheme for the colours and plain constants for the rest, with the system's
//! settings ([`ResolveInputs::system`]) laid over them where given; the
//! colour roles and the globals made from them; the widgets derived from the
//! roles, the globals and the colours. A widget's colour that is a role's
//! colour is taken from the roles, not from a second copy of the constant.
//! The system's colours apply where `SystemOverrides` carries colours for the
//! scheme and contrast resolved for; what 0.7.2's KDE reader derives from
//! them, the builder derives (spec §8, "The KDE part"). The active palette
//! ([`ResolveInputs::palette`]) and an explicit accent
//! ([`ResolveInputs::accent`]) are laid over them in turn as two more
//! colour schemes (spec §8, *Palette* and *Explicit accent*): each replaces
//! the settings it names, the accent's through Plasma's `applyScheme()`
//! (`kde_accent`), and a derived colour that reads a replaced setting is
//! derived again from the settings in force; under either the system's
//! accent, focus ring and text selection are not applied.
//!
//! Defined by the preset (spec §1, "Axis values without data"): the variants
//! `ButtonVariant::Primary` (0.7.2's `primary_*` fields) and
//! `ButtonVariant::Flat` (Qt's flat push button), a list's alternate
//! rows (`ListKind::alternate`) and a table's row corners
//! (`ListVariant::Table`), the two orientations of the scroll bar and of the
//! slider's groove and tick marks, a segment's place in its row
//! (`GroupPosition`), no control size and the contrast level `Normal` only;
//! a query for anything else returns the part's base style. A maximized or
//! full-screen window's frame is square, without line or shadow
//! (kde-more.md K105); its title bar is the normal window's, square, and a
//! full-screen window has none (K107, `WindowChrome::fullscreen_title_bar`).
//!
//! A part's exclusive state group names only the flags that part has a rule
//! for: a state without data of its own returns what the query returns
//! without that state, so a flag the part does not style removes no other.
//! The groups: the button's body, the link's label and the slider's handle
//! `DISABLED, PRESSED, HOVER`; the check box's and the radio button's
//! indicator and the text field's frame `DISABLED, HOVER`; the list's header,
//! the scroll bar's handle and a tab's close button `PRESSED, HOVER`; the
//! combo box's field `DISABLED, OPEN, HOVER`, as the button's with the open
//! field, "a pressed button frame whatever the pointer does"
//! (`combo_box.open_background`: platform-facts.md (§2.24)), in the pressed
//! one's place; every other part none.
//!
//! Where two rules can both match, the later one wins (spec §3, "State
//! combinations a source does not state"); the precedences, each with its
//! source:
//! - the button's body: the primary fill over the pressed, checked and
//!   default fills, as 0.7.2's connectors keep `primary_background` in every
//!   state, and the disabled fill over it;
//! - the list's row: the hovered row of a view without the focus
//!   (`HOVER | UNFOCUSED_VIEW`) over the hovered row (`HOVER`), as such a
//!   view draws its rows from the Inactive group
//!   (`docs/issues/0004_kde-leftovers-rationale.md`, L2); the selection's fill
//!   over both, and neither hover outline on a selected row, as Breeze fills
//!   and outlines "a hovered, unselected row" (the rationale, E5), a
//!   selected row's outline being its own fill's colour (kde.md D38); the
//!   hovered selection's fill (`SELECTED | HOVER`, `L3`) over the selection's;
//!   the selection of a view without the focus (`SELECTED | UNFOCUSED_VIEW`)
//!   over both, and its hovered selection over that, as such a view draws its
//!   rows from the Inactive group (L2), whose Highlight is the inactive
//!   selection; a table's square corners and no margin over the highlight's
//!   radius and margins, the table's rule last (E5: "Breeze rounds a list's
//!   highlight 4.5 and draws a table's square", 4.5 the pen's centre line, 5
//!   the outline's radius, kde.md B11; spec §5: a `QTableView`'s
//!   highlight covers the full cell). The row's label: the text of a view without the focus's
//!   selection over the selection's, the disabled colour over both;
//! - the scroll bar's handle: the handle of the view that has the focus with
//!   the pointer on the bar but off the handle (`HOVER_WITHIN`, not in a view
//!   without the focus) first, over that view's handle at rest; the handle of
//!   a view without the focus with the pointer on the bar but off the handle
//!   (`HOVER_WITHIN | UNFOCUSED_VIEW`) over that view's handle
//!   (`UNFOCUSED_VIEW`), its rule after that one; the hovered and the pressed
//!   handle over all of them, their rules last, as the pointer on the handle
//!   is on the bar too and 0.7.2's hovered handle has one colour whatever the
//!   view's focus (`scrollbar.thumb_hover_color`: platform-facts.md (§2.8);
//!   measured, `docs/evidence/breeze-offscreen/2026-12-01/`). The
//!   handle's outline (`S2`) follows the same rules: DecorationFocus's pen at
//!   rest, WindowText's in a view without the focus, DecorationHover's on the
//!   hovered and the pressed handle, as `scrollBarHandleColor` picks the
//!   handle's colour (breezehelper.cpp:277-303 at breeze f0b1d75);
//! - the text field's frame: the focus outline over the hover outline, as
//!   Breeze's focus colour "takes precedence over hover" (`focus_border_color`:
//!   platform-facts.md (§2.4));
//! - the link's label: the pressed and the hovered colour over the visited
//!   one and the disabled colour over all, as 0.7.2's egui connector letters
//!   a link (disabled, then pressed, then hovered, then visited:
//!   `connectors/native-theme-egui-widgets/src/links.rs`);
//! - the slider's handle: the hover outline, which the pressed handle keeps,
//!   over the focus outline (`slider.thumb_border_color`'s citation: "with the
//!   focus, hover winning"); a tick mark: the disabled colour over the passed
//!   one (kde-more.md K129);
//! - the menu's item: the pressed fill over the hovered one, keeping the
//!   hovered item's outline, which 0.7.2 has no pressed field for; the
//!   label's disabled colour over its pressed one, as on the button's label;
//! - the menu bar's title: the open title's fill over the hovered title's
//!   (`menu.bar_hover_background`'s citation: "fills a hovered title with
//!   hoverColor …, an open one with focusColor");
//! - the tab: the selected tab's fill over the hovered tab's, as the hover
//!   fill replaces "an unselected tab's" (`tab.hover_background`:
//!   platform-facts.md (§2.11));
//! - the toolbar's button: the checked fill over the hovered fill, and the
//!   pressed fill over both, as Breeze's flat button tests `down` first, then
//!   `checked` (breezehelper.cpp `Helper::renderButtonFrame` at breeze
//!   v6.8.4); the hover outline, which the pressed button keeps, over the
//!   checked outline, as 0.7.2's `toolbar.button_checked_border_color`
//!   documents ("under the pointer and pressed `button_hover_border_color`
//!   applies");
//! - the sidebar's item: the selected item's fill over the hovered item's, as
//!   0.7.2's egui connector puts `sidebar.selection_background` in the
//!   selection's fill and `hover_background` in the hovered widgets' fill
//!   (`connectors/native-theme-egui/src/mapping.md`) and egui fills a
//!   selected item with the selection's fill over its hovered look (egui
//!   0.37.0 `src/style.rs`, `Style::interact_selectable`);
//! - the switch's track: the disabled on track (`DISABLED | CHECKED`), whose
//!   colours 0.7.2 states apart (`switch.disabled_checked_background`,
//!   `disabled_checked_track_border_color`), over the disabled and the
//!   checked track, its rule last;
//! - the segmented control's segment: the disabled colours over every
//!   other, the disabled selected segment's over the disabled one's, as
//!   `SegmentedButton` takes each colour of a disabled segment from the
//!   Disabled group (kde-more.md K32); the hover changes no fill (K22);
//! - the switch: the disabled outline of the track and of the handle over
//!   the hovered one (kde.md D39, D40), as the Disabled group gives every
//!   colour of a disabled control, the hovered outline of a disabled switch
//!   among them (kde-more.md K223);
//! - every other part with a disabled look: the disabled rules last, the
//!   looks a disabled part keeps beside it (checked, default, indeterminate,
//!   hovered) after the plain disabled one (kde-more.md K222, K223).
//!
//! An inactive window (`ThemeContext::window_active` false) has the Header
//! set's inactive title bar and title colours (kde.md D34, D35), the
//! inactive frame line (B16) and a window shadow of half the alphas
//! (kde-more.md K6); its tool bar and menu bar take the inactive Header
//! background (B17), as `colors.header.background` does (kde-more.md K916),
//! and its push buttons and combo boxes lose their shadow and the default
//! button its tint (D31, D41, K7).
//!
//! Issue #4's states (spec §5, "Issue #4's leftovers and their homes"):
//! - `L2`, a hovered row in a view without the focus, is derived: E5's hover
//!   alphas, 0.3 for the fill and 0.8 for the outline, applied to the
//!   Highlight of the Inactive colour group, the inactive selection (the
//!   rationale, L2: such a view's rows are "drawn … from the Inactive
//!   group"). Against the rationale's measurements the rule gives the
//!   outline's edge pixel exactly (#cce5f7 / #1a3a4b, under E5's
//!   half-covered pixel) and the row's fill exactly (#ecf5fb / #16232b over
//!   Base). The fill is the paint Qt's raster lays: Qt turns the Inactive
//!   Highlight as it holds it (16 bits) at 0.3 into an 8-bit premultiplied
//!   source, (58, 67, 73) / (8, 20, 26) at 77, and lays it as
//!   `s + bytemul(ground, 255 - 77)`; the preset states that source as a
//!   straight colour held unrounded (`raster_fill`), which a source-over
//!   composite in floating point over any opaque ground, rounded once, lays
//!   as Qt's pixel, Base or an alternate row's alike
//!   (`docs/evidence/breeze-offscreen/2026-12-01/`). Held in 8 bits it is not:
//!   the colour at alpha 77 / 255 gave #edf6fc. A focused view's hovered row,
//!   a side bar's and a disabled row's hover box are stated the same way.
//! - `L3`, a selected row under the pointer: `Highlight.lighter(110)`
//!   (breezestyle.cpp:4876 at breeze f0b1d75), through the clean-room
//!   `qt_lighter`, on Breeze's colours and on the system's; in a view without
//!   the focus, of the inactive selection (derived; measured since, kde-more.md
//!   K307: #d8efff / #1e485e, the Inactive Highlight `lighter(110)`).
//! - `L4`, a row's own box: its highlight margins in the highlight's base,
//!   and the highlight's corners, 5 (kde.md B11), on the rules that draw a highlight (the
//!   hovered rows and the selection), so a row at rest, an alternate row's
//!   stripe too, states no corners; the row's padding, 7 left and right and 3
//!   above and below, a text-only row's content inset under the unframed
//!   margins (Breeze's margins and `ItemView_ItemPadding*`, Qt's text margin).
//!   Breeze's shrinking of that inset for a long text, the first row's extra
//!   top margin, a framed view's narrower margins and a table's missing
//!   vertical padding are not carried.
//! - `S1`, the scroll bar's line along its inner edge, and `S2`, the
//!   handle's outline: their sources are on the builder's `scrollbar`.
//! - `S3`, the handle in the view that has the focus: Breeze's measured
//!   colour, #b1d9ef / #2a546b, which `focusColor()`, View's DecorationFocus,
//!   from 1.0, times 0.7 off the bar, overlaid at 0.5 over the window
//!   ([`scrollbar_focused_handle_alpha`]; platform-facts.md (§2.8)) gives to
//!   the byte; under the system's colours, a palette or an explicit accent it
//!   is derived so from the window's and the focus colour in force, and a
//!   system that does not state both keeps the plain handle in every view,
//!   as 0.7.2 draws it.
//! - `S4`, the handle with the pointer on the bar but off the handle: in a
//!   view without the focus the idle handle's overlay at the factor 1
//!   instead of 0.7 (platform-facts.md (§2.8)), from the window's colours
//!   where they are stated; in the view that has the focus the focus
//!   colour's at the factor 1, #96cfed / #2f6888 (measured), derived as
//!   `S3`'s.
//! - `Z2`, the dialog's size limits: unstated, as no source gives KDE's
//!   (spec §5); 0.7.2's are uncited, a listed difference of the parity tests.
//!
//! The system's scheme-independent settings apply wherever given: the UI,
//! monospace and caption fonts (with the headings derived from the UI font),
//! the font DPI, the icon theme and its sizes (in both schemes: KDE has one
//! icon theme setting), the cursor, the caret's blink and the double-click and
//! drag timings.
//!
//! Of the context it acts on the scheme, on the contrast only to pick the
//! system's colours, and on the direction: from right to left, a value the
//! preset states per side for a left-to-right layout has its left and right
//! sides swapped (the menu item's, the status bar's and the combo box's
//! padding, the sidebar's line, kde-more.md S2; the expander header's
//! padding, K742), as Qt lays a widget out
//! mirrored (`QStyle::visualRect`, qstyle.cpp at qtbase v6.11.0), the
//! scroll bar's line takes its side from Breeze's own rule (`S1`), and the
//! first segment's rounded corners are the leading ones (K26), and the
//! window's chrome is swapped by the title bar's direction
//! (`ThemeContext::title_bar_direction`), not by the application's, since
//! KWin mirrors it by its own locale (K972); every other
//! per-side value the preset states is the same on both sides, and the
//! segments' are its only per-corner radii. The
//! text scale is linear (spec §6, resolution step 2): every font size,
//! converted at the font DPI, times the text scale, then rounded as Qt rounds
//! it, and every line height is 1.36 times that whole-pixel size (kde.md
//! D37); each `defined_size` stays the
//! unscaled size. The motion preference and the system's animation scale:
//! `MotionPreference::None` or a scale of 0 sets the dialog's entrance to
//! `DialogEntranceStyle::None` and every transition and the motion token
//! `fast` to 0 ms, a scale above 0 multiplies every duration but a tree's
//! (kde-more.md K1309); KDE states no policy of its own for
//! `MotionPreference::Reduced`, which therefore changes nothing. The
//! accessibility flags change nothing here: no cited source states a rule
//! for them on KDE.
//!
//! Sources: the fact files of 0.8.3, `docs/todo_v0.8.3_correct-values-facts/`
//! `kde.md` and `kde-more.md`, each value with its row; `kde-breeze.toml` of
//! 0.7.2 (`src/presets/kde-breeze.toml`), each
//! constant with the citation the TOML gives it (`docs/platform-facts.md` by
//! section, the upstream file at its pinned version); 0.7.2's
//! inheritance rules (`src/resolve/inheritance.rs`, `src/resolve/validate.rs`,
//! `src/resolve/validate_helpers.rs`) where 0.7.2 fills a value the TOML does
//! not state; `docs/issues/0004_kde-leftovers-rationale.md` for issue #4's
//! states 0.7.2 has no field for (spec §5, "Issue #4's leftovers and their
//! homes": `L2`, `L3`, `L4`, `S3`, `S4`, `Z2`); Breeze's `kstyle/` at
//! f0b1d75 and qtbase at v6.11.0, each cited where used, for `L3`, `L4`'s
//! padding, `S1` to `S4` and the menu's shortcut.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::IconSet;
use crate::color::Color;
use crate::geometry::{
    CornerCurve, CornerRadius, Corners, Edges, ShadowLayer, Stroke, StrokeAlign, StrokeSide,
};
use crate::icons::{IconSizes, IconThemeSpec, gray, lightened};
use crate::layout::{
    ArrowSide, ContextMenuDismissal, DialogAreaLinePlacement, DialogButtonAlign, DialogButtonOrder,
    DialogButtonRole, DialogButtonShares, DialogDefaultButton, DialogPlacement, DialogTextAlign,
    DialogTitlePlacement, HeaderLinePlacement, LabelSide, LayoutMetrics, MenuCheckStyle,
    OverlayDialogPlacement, PopupPlacement, RasterRule, TabIndicatorSide, TitleAlign,
    WholePixelCentring,
};
use crate::marks::{MarkShape, Marks};
use crate::motion::{
    CaretDirectionMark, CaretShape, CaretSpec, DialogEntranceStyle, DragRule, MotionTokens, Timing,
    TooltipCharTime, TooltipReshowFrom, Transition, UiTimings,
};
use crate::paint::Paint;
use crate::palette::Palette;
use crate::platform::KdeRoleKind;
use crate::platform::kcu_mix::{kcu_mix_of_mix, kcu_mix_qreal};
use crate::platform::kcu_overlay::{alpha_in_steps, kcu_overlay, raster_over, raster_source};
use crate::platform::kde_accent::{
    AccentGroup, AccentKey, AccentKeys, AccentSet, AccentSetInput, AccentSets, KdeAccentInput,
    kde_accent, kde_accent_wm, kde_accent_written, kde_has_accent,
};
use crate::platform::kde_effects::{KdeGroup, kde_disabled_mix, kde_effects};
use crate::platform::kde_selection_inactive::kde_selection_inactive;
use crate::platform::kde_shade::{KdeShadeRole, kde_shade};
use crate::platform::kirigami_lerp::kirigami_lerp;
use crate::platform::qt_lighter::{
    qt_darker, qt_darker_held, qt_darker_stored, qt_lighter, qt_lighter_stored,
};
use crate::platform::qt_tint::{qt_tint, tint_stored, tint_stored_wide, to_8bit};
use crate::preset::{Preset, ResolveInputs};
use crate::presets::helpers::{
    Motion, bottom_line, dialog_entrance, linear_font_px, motion, motion_tokens, physical_edges,
    rest_color_rules, room_at_the_ends, transition,
};
use crate::query::{
    ButtonVariant, Contrast, Direction, GroupPosition, ListVariant, Orientation, Scheme,
    TabVariant, ThemeContext, WidgetState,
};
use crate::reader::{
    FaceLineMetrics, KdeColorEffect, KdeContrastEffect, KdeIntensityEffect, KdeSchemeFile,
    KdeStateEffects, OsColors, OsFont, OsSelectionColors, OsSurfaceOverrides, StrikeLineMetrics,
    SystemOverrides,
};
use crate::required::{RequiredValue, Unstated};
use crate::roles::{
    AccentColors, ColorRoles, RoleOrigin, SelectionColors, StatusColors, StatusKind, SurfaceColors,
};
use crate::rules::{
    ButtonMatcher, IconProp, ListMatcher, PartProp, Patched, RuleBuilder, RuleSelector, RuleSet,
    TextProp,
};
use crate::style::{
    DecorationKind, FadeDrawn, FlagFade, FocusIndicator, FocusKind, FocusTrigger, FontSize,
    FontStyle, IconRenderingMode, IconStated, IconStyle, PartClip, PartStated, PartStyle,
    TextDecoration, TextStated, TextStyle,
};
use crate::typography::{
    Antialiasing, FontHinting, MnemonicLinePlacement, MnemonicUnderline, TextCoverage, TextMetrics,
    Typography,
};
use crate::widgets::{
    BadgeWidget, BevelFrame, BreadcrumbWidget, CalendarWidget, DateTablePlacement, GroupBoxWidget,
    MessageWidget, RichTextLayout, RichTextWidget, TagWidget,
};
use crate::widgets::{
    ButtonInteraction, CalendarInteraction, DialogInteraction, DotReveal, ScrollbarInteraction,
    SlideFill, SliderInteraction, TabInteraction, TabLayout, ToolbarLayout, TooltipDismissal,
};
use crate::widgets::{
    ButtonWidget, CheckboxWidget, ListWidget, RadioWidget, ResolvedTheme, ScrollbarWidget,
    TooltipWidget, TreeWidget, WidgetOrigin,
};
use crate::widgets::{
    CardWidget, ComboBoxWidget, DialogWidget, ExpanderWidget, PopoverWidget,
    SegmentedControlWidget, SwitchWidget,
};
use crate::widgets::{
    CaretTyping, ComboBoxInteraction, InputInteraction, ListInteraction, MarkReveal,
    MenuInteraction, ProgressLabelLayout, ProgressShortFill, SidebarInteraction,
};
use crate::widgets::{
    ColorSwatch, MenuBarWidget, MenuSection, MenuWidget, SidebarWidget, StatusBarWidget, TabWidget,
    ToolbarWidget,
};
use crate::widgets::{
    InputWidget, LinkWidget, ProgressBarWidget, ProgressStripes, RowEdge, SelectedEdgeFill,
    SeparatorWidget, SliderWidget, SpinnerKind, SpinnerWidget, SplitterWidget,
};
use crate::widgets::{SidebarWidth, StepButtons, ToolbarButtonFocus};
use crate::window::{
    CaptionButtonKind, CaptionLayout, EdgeFlags, TiledFrame, ToolsAreaPlacement, WindowChrome,
    WindowIconRule,
};

// ---------------------------------------------------------------------------
// The constants
// ---------------------------------------------------------------------------

/// The colours of one scheme the builder works from, and its icon theme: the
/// constants `kde-breeze.toml` states, each colour from its 8-bit sRGB
/// channels ([`srgb8`]); where the system's colours apply, each replaced by
/// the system's setting where the system states it, and each colour 0.7.2's
/// KDE reader derives replaced by that derivation where the system states
/// every colour it reads ([`lay_system_over`]); then the palette's and the
/// explicit accent's settings laid over them in turn ([`lay_layer_3_over`]).
#[derive(Clone, Copy)]
struct SchemeColors {
    window_background: Color,
    window_foreground: Color,
    window_foreground_muted: Color,
    window_border: Color,
    view_background: Color,
    selection_background: Color,
    selection_foreground: Color,
    selection_unfocused_background: Color,
    accent: Color,
    focus_ring: Color,
    link: Color,
    disabled_text: Color,
    shadow: Color,
    error: Color,
    warning: Color,
    success: Color,
    info: Color,
    icon_theme: &'static str,
    button_background: Color,
    button_foreground: Color,
    button_frame: Color,
    button_checked: Color,
    button_pressed: Color,
    button_default: Color,
    button_default_frame: Color,
    button_disabled_background: Color,
    button_disabled_foreground: Color,
    checkbox_checked: Color,
    checkbox_pressed: Color,
    checkbox_checked_pressed: Color,
    checkbox_checked_inactive: Color,
    checkbox_checked_pressed_inactive: Color,
    checkbox_disabled_checked: Color,
    checkbox_frame: Color,
    view_foreground: Color,
    checkbox_disabled_foreground: Color,
    list_alternate_row: Color,
    list_header_hover: Color,
    list_header_pressed: Color,
    list_header_separator: Color,
    list_row_hover: Color,
    list_row_hover_frame: Color,
    /// A hovered row's fill in a view without the focus: the Inactive
    /// Highlight at 0.3 as Qt's raster lays it ([`raster_fill`]).
    list_row_unfocused_hover: Color,
    /// A hovered row's line in a view without the focus: the Inactive
    /// Highlight at 0.8 as Qt's raster lays it ([`raster_fill`]).
    list_row_unfocused_hover_frame: Color,
    /// A disabled row's hover box: the Disabled Highlight at 0.3 as Qt's
    /// raster lays it.
    list_row_disabled_hover: Color,
    /// A disabled row's hover box's line: the Disabled Highlight at 0.8 as
    /// Qt's raster lays it.
    list_row_disabled_hover_frame: Color,
    /// A disabled checked tag's fill and line: the Disabled Highlight at the
    /// checked tag's alphas as Qt's raster lays it.
    tag_disabled_checked: Color,
    tag_disabled_checked_frame: Color,
    /// A disabled progress bar's line: the Disabled Highlight at
    /// frameContrast as Qt's raster lays it.
    progress_disabled_frame: Color,
    /// A disabled flat default button's fill: the Disabled Highlight (16
    /// bits) at [`FLAT_DEFAULT_ALPHA`] as Qt's raster lays it.
    flat_default_disabled: Color,
    /// A disabled checked flat or tool button's fill: the Disabled ButtonText
    /// (16 bits) at [`FLAT_CHECKED_ALPHA`] as Qt's raster lays it.
    flat_checked_disabled: Color,
    /// A disabled list header's line beyond its last section: the Disabled
    /// ButtonText (16 bits) at [`LIST_HEADER_REST_LINE_ALPHA`] as Qt's raster
    /// lays it.
    list_header_rest_disabled_line: Color,
    view_disabled_foreground: Color,
    list_grid: Color,
    /// The light line of a raised frame, as `list_grid` its middle.
    window_light: Color,
    /// Its dark line.
    window_dark: Color,
    scrollbar_track: Color,
    scrollbar_thumb: Color,
    scrollbar_thumb_hover: Color,
    /// The handle with the pointer on it at the bar's factor 0.7, the end of
    /// the bar's fade a hovered handle fades from or to: the window overlaid
    /// with `[Colors:View]` DecorationHover at
    /// [`scrollbar_focused_handle_alpha`], derived as `scrollbar_thumb_hover` is.
    scrollbar_thumb_hover_bar_out: Color,
    tooltip_background: Color,
    tooltip_foreground: Color,
    selection_unfocused_foreground: Color,
    /// The handle in the view that has the focus with the pointer off the
    /// bar: Breeze's measured colour, which [`derive()`] reproduces from the
    /// window's colour and the focus colour
    /// ([`scrollbar_focused_handle_alpha`]); under the system's colours only
    /// where the system states both, else none (the plain handle).
    scrollbar_thumb_focused: Option<Color>,
    /// The handle in the view that has the focus with the pointer on the bar
    /// but off the handle: Breeze's measured colour, derived as
    /// `scrollbar_thumb_focused` is at [`SCROLLBAR_HANDLE_ALPHA`].
    scrollbar_thumb_focused_bar_hover: Option<Color>,
    /// The handle of a view without the focus with the pointer on the bar
    /// but off the handle: no constant; [`resolve`] computes it from the
    /// window's colours ([`bar_hover_handle`]), under the system's colours
    /// only where the system states both.
    scrollbar_thumb_bar_hover: Option<Color>,
    /// The caret's colour where a palette states it; unstated, the View set's
    /// text, in which QLineEdit draws its cursor (kde.md R4: qlineedit.cpp:1985
    /// at qtbase v6.12.0, qquicktextinput.cpp:2023 at qtdeclarative v6.11.0;
    /// measured).
    caret: Option<Color>,
    /// `[Colors:View]` ForegroundInactive: Breeze's, the system's where it
    /// states it.
    view_foreground_muted: Option<Color>,
    link_visited: Option<Color>,
    decoration_hover: Color,
    /// `[Colors:Button]` DecorationHover: Kirigami's hover colour on a
    /// control drawn in the Button set, the switch (kde.md D39).
    button_decoration_hover: Color,
    /// `[Colors:Window]` DecorationFocus and DecorationHover: Kirigami's
    /// focus and hover colours on a control drawn in the page's set, the
    /// segment's lines (kde-more.md K24, K32) and the tag's hovered line
    /// (K122).
    window_decoration_focus: Color,
    window_decoration_hover: Color,
    /// `[Colors:Header]` ForegroundNormal, the tools area's text.
    header_foreground: Color,
    placeholder: Color,
    view_disabled_background: Color,
    link_pressed: Color,
    /// The empty groove of a slider and a progress bar.
    groove: Color,
    groove_disabled: Color,
    button_disabled_frame: Color,
    /// A frame's outline from the Disabled group: a text field's, a check
    /// box's and a radio button's.
    disabled_frame: Color,
    tooltip_frame: Color,
    /// The window decoration's outline, active and inactive.
    title_bar_frame: Color,
    title_bar_inactive_frame: Color,
    combo_arrow: Color,
    combo_arrow_disabled: Color,
    /// The Window set's BackgroundAlternate.
    window_alternate: Color,
    /// The Disabled group's Highlight, which is its Window: the fill of a
    /// disabled view's selected row, of a disabled segment and tag, the line
    /// of a disabled checked box and switch.
    disabled_highlight: Color,
    /// A disabled segment's line and text, and its fill and line where it is
    /// selected: the Window set's from the Disabled group.
    segment_disabled_selected: Color,
    segment_disabled_frame: Color,
    segment_disabled_selected_frame: Color,
    segment_disabled_foreground: Color,
    find_highlight: Color,
    progress_fill: Color,
    menu_background: Color,
    menu_hover: Color,
    menu_hover_frame: Color,
    tab_background: Color,
    tab_selected_background: Color,
    tab_text: Color,
    tab_frame: Color,
    tab_hover: Color,
    title_bar_background: Color,
    title_bar_inactive_background: Color,
    title_bar_inactive_foreground: Color,
    /// The active window's title colour where the system states it, `[WM]
    /// activeForeground`; unstated, the UI font's colour (0.7.2:
    /// `window.title_bar_font.color` is `defaults.font.color` where unstated).
    title_bar_foreground: Option<Color>,
    toolbar_background: Color,
    toolbar_border: Color,
    toolbar_button_pressed: Color,
    toolbar_button_checked: Color,
    /// A disabled toolbar button's label: the tools area's Disabled
    /// WindowText, the Header set's.
    toolbar_button_disabled_foreground: Color,
    /// The separator of a disabled tool bar: `toolbar_border` from the
    /// Disabled group.
    toolbar_separator_disabled: Color,
    sidebar_hover: Color,
    sidebar_hover_frame: Color,
    popover_border: Color,
    switch_off: Color,
    switch_on: Color,
    switch_frame: Color,
    switch_disabled_off: Color,
    switch_disabled_on: Color,
    switch_disabled_frame: Color,
    card_border: Color,
    /// The card's second shadow: the card's own fill at 0.6, darker by 1.1.
    card_shade: Color,
    /// Breeze's arrow on the window, the expander's and the submenu's: the
    /// preset's colour, which 0.7.2's KDE reader does not replace.
    arrow: Color,
    /// That arrow from the Disabled group.
    arrow_disabled: Color,
    /// Breeze's arrow on the view, a spin box's: Text mixed towards Base.
    spin_arrow: Color,
    /// That arrow from the Disabled group.
    spin_arrow_disabled: Color,
    /// A tree's branch lines: the view's Base and a quarter of its Text.
    tree_line: Color,
    /// Those lines from the Disabled group.
    tree_line_disabled: Color,
    /// An alternate row of a disabled view: the View set's
    /// BackgroundAlternate from the Disabled group.
    list_alternate_row_disabled: Color,
    /// The selected row of a disabled view under the pointer: the Disabled
    /// group's Highlight, `lighter(110)`; also the focus rectangle on a
    /// disabled current item.
    list_selected_disabled_hover: Color,
    list_selected_unfocused_hover: Color,
    /// The grid of a disabled table: `list_grid` from the Disabled group.
    list_grid_disabled: Color,
    /// A day a calendar refuses, under the pointer: the Disabled group's
    /// Base, `lighter(110)`.
    refused_day_hover: Color,
    /// The handle of a disabled view with the pointer off the bar, and with it
    /// anywhere on the bar: `scrollbar_thumb`'s and `scrollbar_thumb_bar_hover`'s
    /// overlays from the Disabled group.
    scrollbar_thumb_disabled: Color,
    scrollbar_thumb_disabled_bar_hover: Color,
    /// A disabled, unselected tab: the Disabled group's Window,
    /// `darker(120)`.
    tab_disabled: Color,
    /// A disabled group box's fill: `menu_background`'s mix from the Disabled
    /// group.
    group_box_disabled: Color,
    /// A disabled default button's fill and line and a disabled checked one's
    /// fill: `button_default`'s, `button_default_frame`'s and
    /// `button_checked`'s mixes from the Disabled group.
    button_disabled_default: Color,
    button_disabled_default_frame: Color,
    button_disabled_checked: Color,
    /// DecorationHover of the Button, the Window and the View set from the
    /// Disabled group: the hovered line of a disabled switch, of a disabled
    /// tag and of a disabled breadcrumb.
    button_decoration_hover_disabled: Color,
    window_decoration_hover_disabled: Color,
    decoration_hover_disabled: Color,
    /// A disabled field's placeholder: the View set's ForegroundInactive from
    /// the Disabled group.
    placeholder_disabled: Color,
    /// A disabled progress bar's filled part: `progress_fill`'s overlay from
    /// the Disabled group.
    progress_fill_disabled: Color,
    /// A disabled card's line and second shadow: `card_border`'s and
    /// `card_shade`'s from the Disabled group.
    card_border_disabled: Color,
    card_shade_disabled: Color,
    /// `kdeglobals` `[KDE] frameContrast`: the system's where it states it,
    /// else KColorScheme's default ([`FRAME_CONTRAST_DEFAULT`]).
    frame_contrast: f64,
    /// `[KDE] contrast`: Breeze's own ([`BREEZE_CONTRAST`]) in the preset's
    /// settings; over a system's `kdeglobals`, the system's where it states
    /// it, else KColorScheme's default ([`CONTRAST_DEFAULT`]).
    contrast: i32,
    /// Whether an inactive window's selection is built from the Window set:
    /// the system's where its effects state it, else KColorScheme's default
    /// ([`CHANGE_SELECTION_COLOR_DEFAULT`]).
    change_selection_color: bool,
    /// `[ColorEffects:Disabled]`: the system's where it states the group,
    /// else Breeze's, which are KColorScheme's defaults
    /// ([`BREEZE_DISABLED_EFFECTS`]).
    disabled_effects: KdeStateEffects,
    /// Whether Breeze draws the tools area, which the tool bar and the menu
    /// bar take their fill from: by `kwinrc`'s window border size
    /// ([`tools_area_drawn`]; kde.md R9), true in the constants.
    tools_area_drawn: bool,
    /// The decoration's frame colour, active and inactive, which its outline
    /// mixes, where KWin takes the title bars from `[WM]`: `[WM] frame`, else
    /// the Window colour, and `inactiveFrame`, else the active one
    /// (decorationpalette.cpp at kwin v6.8.4); `None` where the title bars
    /// are the Header's or the Window set's, whose backgrounds it mixes then.
    wm_frames: Option<[Color; 2]>,
    /// `[WM] activeForeground` and `inactiveForeground`, each where stated,
    /// where KWin takes the title bars from `[WM]`, a monochrome window icon
    /// and a lit minimize, maximize or restore button taking them as written
    /// (kde-more.md K1143, K1191); `[None, None]` there under a palette, whose
    /// title text there was not read; `None` elsewhere.
    wm_title_foregrounds: Option<[Option<Color>; 2]>,
    /// Whether the scheme has a `[Colors:Header]` group: true in the
    /// constants, false where the system's scheme has none
    /// ([`OsColors::kde_no_header_group`], or its title bars `[WM]`'s), where
    /// a monochrome window icon takes `[WM]`'s title colours, or the Window
    /// set's text without `[WM]` (kde-more.md K970, K1143, K1144).
    header_group: bool,
    /// `[Colors:Header][Inactive] ForegroundNegative`, which KWin's Breeze
    /// close button is lit from, active and inactive (kde-more.md K1150):
    /// the scheme file's in the constants (K1125: #da4453 in every group but
    /// Selection of BreezeLight and BreezeDark), the system's where it states
    /// a scheme, as KColorScheme reads it there (K1152:
    /// [`OsColors::kde_title_bar_inactive_negative`]), `None` where the
    /// system states none.
    close_negative: Option<Color>,
    /// Whether the active and the inactive title text is an invalid Window
    /// `ForegroundNormal`, the inactive effects on or off, the minimize,
    /// maximize and restore fills and glyphs not drawn
    /// ([`OsColors::kde_title_text_invalid`]; kde-more.md K1235).
    title_text_invalid: [bool; 2],
    /// The active and the inactive title's colour where its text is invalid
    /// ([`Self::title_text_invalid`]), as the system states it: black with
    /// the inactive effects off (K1235), `None` with them on (not measured);
    /// `None` elsewhere.
    invalid_title_ink: [Option<Color>; 2],
    /// Whether the active and the inactive title bar's background is one the
    /// system's colours leave unknown ([`OsColors::kde_title_bar_unread`]):
    /// its fill and the lit glyphs drawn in it then not stated.
    title_bar_unread: [bool; 2],
    /// Whether the active and the inactive title text is one the system's
    /// colours leave unknown ([`OsColors::kde_title_text_unread`]): the
    /// title's colour, the minimize, maximize and restore fills and glyphs
    /// and the window icon's ink then not stated.
    title_text_unread: [bool; 2],
    /// Whether the Header set's background, in an active and an inactive
    /// window, is one the system's colours leave unknown to the client
    /// ([`OsColors::kde_header_unread`],
    /// [`OsColors::kde_header_inactive_background_unread`]): the tools
    /// area's fill and `colors.header`'s background then not stated.
    header_background_unread: [bool; 2],
    /// Whether the Header set's text, in an active and an inactive window,
    /// is one the system's colours leave unknown
    /// ([`OsColors::kde_header_unread`],
    /// [`OsColors::kde_header_inactive_foreground_unread`]):
    /// `colors.header`'s text then not stated.
    header_foreground_unread: [bool; 2],
    /// Whether the View set's text, which the window's outline mixes (kde.md
    /// B16), is one the system's colours leave unknown
    /// ([`OsColors::kde_view_foreground_unread`]): the outline then not
    /// stated.
    view_foreground_unread: bool,
    /// Whether the client's Header set is the Window set's, the system's
    /// scheme stated without a `[Colors:Header]` group
    /// ([`OsColors::kde_no_header_group`]): an inactive window's Header
    /// pair then the active one through the inactive effects
    /// ([`header_pair`]); false in the constants.
    header_from_window: bool,
}

/// The light scheme's constants.
const LIGHT: SchemeColors = SchemeColors {
    // `defaults.background_color`: platform-facts.md (§2.1.3): [Colors:Window] BackgroundNormal
    // 239,240,241 (BreezeLight.colors:129, breeze v6.7.5)
    window_background: srgb8(0xeff0_f1ff),
    // `defaults.text_color`: platform-facts.md (§2.1.3): [Colors:Window] ForegroundNormal
    // 35,38,41 (BreezeLight.colors:137, breeze v6.7.5)
    // `menu.font.color`: platform-facts.md (§2.6): [Colors:Window] ForegroundNormal 35,38,41
    // (BreezeLight.colors:137, breeze v6.7.5)
    // `menu.hover_text_color`: platform-facts.md (§2.6): [Colors:Window] ForegroundNormal
    // 35,38,41 (BreezeLight.colors:137, breeze v6.7.5): a hovered item keeps the window text;
    // only a pressed one is HighlightedText (breezestyle.cpp:6155 at breeze f0b1d75; measured)
    window_foreground: srgb8(0x2326_29ff),
    // `defaults.muted_color`: platform-facts.md (§2.1.3): [Colors:Window] ForegroundInactive
    // 112,125,138 (BreezeLight.colors:133, breeze v6.7.5)
    window_foreground_muted: srgb8(0x707d_8aff),
    // `defaults.border.color`: kde.md D1, U1: frameOutlineColor() and separatorColor(),
    // mix(Window #eff0f1, WindowText #232629, frameContrast 0.2) (breezehelper.cpp:144, :331 at
    // breeze v6.8.2; kcolorscheme.cpp:532 at v6.31.0; measured: line edit, list, text edit,
    // HLine and status bar line)
    window_border: srgb8(0xc6c8_c9ff),
    // `defaults.surface_color`: platform-facts.md (§2.1.3): [Colors:View] BackgroundNormal
    // 255,255,255 (BreezeLight.colors:115, breeze v6.7.5)
    // `input.background_color`: kde.md U4: `palette.color(QPalette::Base)`, [Colors:View]
    // BackgroundNormal 255,255,255 (breezestyle.cpp:4077, BreezeLight.colors:115 at breeze
    // v6.8.2; kcolorscheme.cpp:672 at v6.31.0; measured)
    // `sidebar.background_color`: platform-facts.md (§2.12): [Colors:View] BackgroundNormal
    // 255,255,255 (BreezeLight.colors:115, breeze v6.7.5): the KDE HIG's sidebar is the
    // non-modal GlobalDrawer, which Kirigami docks in the View set (GlobalDrawer.qml:337), and
    // System Settings' sidebar sets the View set too (CategoriesPage.qml:19-20)
    view_background: srgb8(0xffff_ffff),
    // `defaults.selection_background`: platform-facts.md (§2.1.3): [Colors:Selection]
    // BackgroundNormal 61,174,233 (BreezeLight.colors:87, breeze v6.7.5)
    // `button.hover_border_color`: platform-facts.md (§2.3): hover_border_color and
    // focus_border_color: a non-flat button's pen turns Highlight, [Colors:Selection]
    // BackgroundNormal 61,174,233 (BreezeLight.colors:87, breeze v6.7.5), while hovered, pressed
    // or keyboard-focused (breezehelper.cpp:710-712 at breeze f0b1d75)
    // `button.focus_border_color`: a keyboard-focused button's pen is Highlight, [Colors:Selection]
    // BackgroundNormal 61,174,233 (breezehelper.cpp:710-712, breeze v6.8.2; BreezeLight.colors:87,
    // breeze v6.8.2)
    // `checkbox.border.color`: platform-facts.md (§2.5): checked, palette.highlight(),
    // [Colors:Selection] BackgroundNormal
    // `tab.active_indicator_color`: platform-facts.md (§2.11): renderTabBarTab fills a
    // TabBar_ActiveEffectSize 3 strip of QPalette::Highlight along a North tab's top edge
    // (breezehelper.cpp:1471-1487, breezemetrics.h:137)
    // `toolbar.button_hover_border_color`: platform-facts.md (§2.13): [Colors:Selection]
    // BackgroundNormal 61,174,233 (BreezeLight.colors:87, breeze v6.7.5), the pen of a hovered,
    // focused or pressed flat button (breezehelper.cpp:710-712 at breeze f0b1d75)
    // `switch.checked_track_border_color`: platform-facts.md (§2.21): highlightColor,
    // [Colors:Selection] BackgroundNormal 61,174,233 (SwitchIndicator.qml:27; BreezeLight.colors:87)
    // `combo_box.hover_border_color`: platform-facts.md (§2.24): [Colors:Selection]
    // BackgroundNormal 61,174,233 (BreezeLight.colors:87, breeze v6.7.5), Highlight, the pen of a
    // hovered button frame (breezehelper.cpp:710-712 at breeze f0b1d75)
    // `combo_box.open_border_color`: kde.md U5: Highlight while the field is down
    // (breezehelper.cpp:710-711, breezestyle.cpp:7860 at breeze v6.8.2; measured,
    // `docs/evidence/breeze-offscreen/2026-11-18/`)
    // `slider.tick` CHECKED, a passed mark: kde-more.md K129: Highlight (breezestyle.cpp
    // `drawSliderComplexControl` at breeze v6.8.4)
    // the sidebar's line with the focus: kde-more.md S2: Highlight (breezehelper.cpp
    // `sidePanelOutlineColor` at breeze v6.8.4)
    selection_background: srgb8(0x3dae_e9ff),
    // `defaults.selection_text_color`, also `defaults.accent_text_color`: platform-facts.md
    // (§2.1.3): [Colors:Selection] ForegroundNormal 255,255,255 (BreezeLight.colors:95, breeze
    // v6.7.5)
    // `menu.active_text_color`: kde.md U6: HighlightedText on a pressed item (breezestyle.cpp:6155,
    // BreezeLight.colors:95 at breeze v6.8.2; measured, `docs/evidence/breeze-offscreen/2026-11-20/`)
    // `menu.bar_hover_text_color`: kde.md U7: HighlightedText on a hovered or open title
    // (breezestyle.cpp:5929 at breeze v6.8.2; measured 2026-11-20)
    // `menu.submenu_arrow` PRESSED: kde-more.md K43: HighlightedText, #ffffff, unmixed on a pressed
    // item (breezestyle.cpp `drawMenuItemControl` at breeze v6.8.4)
    selection_foreground: srgb8(0xffff_ffff),
    // `defaults.selection_inactive_background`: platform-facts.md (§2.1.3):
    // selection_inactive_background, KColorUtils::tint([Colors:Window] BackgroundNormal
    // 239,240,241, [Colors:Selection] BackgroundNormal 61,174,233, 0.4), as
    // [ColorEffects:Inactive] ChangeSelectionColor=true (BreezeLight.colors:19 at breeze
    // f0b1d75) has KColorScheme build an inactive window's selection from the Window set
    // (kcolorscheme.cpp:304-321 at kcolorscheme 27066d47; measured)
    selection_unfocused_background: srgb8(0xc2e0_f5ff),
    // `defaults.accent_color`: platform-facts.md (§2.1.3): BreezeLight.colors has no [General]
    // AccentColor, so [Colors:View] DecorationFocus 61,174,233 (BreezeLight.colors:116, breeze
    // v6.7.5)
    // `checkbox.hover_border_color`: platform-facts.md (§2.5): focusColor(), [Colors:View]
    // DecorationFocus 61,174,233 (BreezeLight.colors:116, breeze v6.7.5): under the pointer the
    // box's or radio's outline is stroked in it, checked or not (breezehelper.cpp:895-907,
    // :1041-1054 at breeze f0b1d75)
    // `input.focus_border_color`: platform-facts.md (§2.4): [Colors:View] DecorationFocus
    // 61,174,233 (BreezeLight.colors:116)
    // `slider.thumb_focus_border_color`: kde.md U8: focusColor(), [Colors:View] DecorationFocus
    // (breezehelper.cpp:269-270, :89, BreezeLight.colors:116 at breeze v6.8.2)
    // `menu.bar_open_background`: kde.md U9: focusColor() (breezestyle.cpp:5866-5867 at breeze
    // v6.8.2; measured 2026-11-20)
    // `menu.active_background`: platform-facts.md (§2.6): active_background, active_text_color, a
    // pressed item is the opaque focusColor(), [Colors:View] DecorationFocus 61,174,233
    // (BreezeLight.colors:116), outlined in it, lettered HighlightedText, [Colors:Selection]
    // ForegroundNormal 255,255,255 (BreezeLight.colors:95) (breezestyle.cpp:6021-6029, :6155 at
    // breeze f0b1d75; measured)
    accent: srgb8(0x3dae_e9ff),
    // `defaults.focus_ring_color`: platform-facts.md (§2.1.5): focus_ring_color: Breeze's
    // keyboard focus band, [Colors:Selection] BackgroundNormal 61,174,233
    // (BreezeLight.colors:87, breeze v6.7.5) at alpha Blend_Value 0.3 (breezemetrics.h:176), as
    // Qt's raster lays it: the premultiplied source (18, 52, 70) at 77 ([`raster_fill`]), over
    // Window #eff0f1 the measured #b9dcee (kde-more.md K139)
    focus_ring: premultiplied8(0x1234_464d),
    // `defaults.link_color`: platform-facts.md (§2.1.3): [Colors:View] ForegroundLink
    // 41,128,185 (BreezeLight.colors:120, breeze v6.7.5)
    link: srgb8(0x2980_b9ff),
    // `defaults.disabled_text_color`: platform-facts.md (§2.1.3): Disabled [Colors:Window]
    // ForegroundNormal, KColorScheme 6.31.0 [ColorEffects:Disabled]
    // `menu.disabled_text_color`: platform-facts.md (§2.1.6): Disabled [Colors:Window]
    // ForegroundNormal, KColorScheme 6.31.0
    disabled_text: srgb8(0xa0a1_a3ff),
    // `defaults.shadow_color`: kde-more.md K5: Breeze's `ShadowColor` 0,0,0 at the strongest
    // alpha of the menu's two layers, 0.22 (`[MENU_SHADOW]`), the same in both schemes
    // (breeze.kcfg `[Common]`, breezeshadowhelper.cpp `shadowTiles` at breeze v6.8.4)
    shadow: srgb8(0x0000_0038),
    // `defaults.danger_color`: platform-facts.md (§2.1.4): [Colors:Window] ForegroundNegative
    // 218,68,83 (BreezeLight.colors at breeze v6.8.4)
    error: srgb8(0xda44_53ff),
    // `defaults.warning_color`: platform-facts.md (§2.1.4): [Colors:Window] ForegroundNeutral
    // 246,116,0 (BreezeLight.colors at breeze v6.8.4)
    warning: srgb8(0xf674_00ff),
    // `defaults.success_color`: platform-facts.md (§2.1.4): [Colors:Window] ForegroundPositive
    // 39,174,96 (BreezeLight.colors at breeze v6.8.4)
    success: srgb8(0x27ae_60ff),
    // `defaults.info_color`: platform-facts.md (§2.1.4): [Colors:Window] ForegroundActive
    // 61,174,233 (BreezeLight.colors at breeze v6.8.4)
    info: srgb8(0x3dae_e9ff),
    // `light.defaults.icon_theme`: [Icons] Theme's default, breeze (khintssettings.cpp:92,
    // plasma-integration v6.8.2; kicontheme.cpp:686, kiconthemes v6.31.0)
    icon_theme: "breeze",
    // `checkbox.unchecked_background`: platform-facts.md (§2.5): [Colors:Button] BackgroundNormal
    // 252,252,252
    // `button.background_color`: [Colors:Button] BackgroundNormal 252,252,252, a push button's fill
    // (BreezeLight.colors:31, breeze v6.8.2)
    // `button.hover_background`: platform-facts.md (§2.3): ← background_color, #fcfcfc, no hover
    // fill: a non-flat button's fill is palette.button() unless it is down, checked or the default
    // button, and hover only sets the pen to Highlight (breezehelper.cpp:693-707, :710-712)
    // `list.header_background`: platform-facts.md (§2.15): [Colors:Button] BackgroundNormal
    // 252,252,252 (BreezeLight.colors:31, breeze v6.7.5): Breeze fills a QHeaderView section with
    // QPalette::Button and never reads the Header set for it (breezestyle.cpp:6827, :6838-6839 at
    // breeze f0b1d75; measured)
    // `slider.thumb_color`: platform-facts.md (§2.9): Breeze fills the handle with
    // QPalette::Button, [Colors:Button] BackgroundNormal #fcfcfc (breezestyle.cpp:8122,
    // breezehelper.cpp:1191-1195; BreezeLight.colors:31, breeze v6.7.5)
    // `switch.thumb_background`: platform-facts.md (§2.21): [Colors:Button] BackgroundNormal
    // 252,252,252 (BreezeLight.colors:31, breeze v6.7.5)
    // `combo_box.background_color`: platform-facts.md (§2.24): [Colors:Button] BackgroundNormal
    // 252,252,252 (BreezeLight.colors:31, breeze v6.7.5)
    button_background: srgb8(0xfcfc_fcff),
    // `button.font.color`: platform-facts.md (§2.3): [Colors:Button] ForegroundNormal 35,38,41
    // (BreezeLight.colors:39, breeze v6.7.5)
    // `button.hover_text_color`, `button.checked_text_color`: a push button's label is ButtonText
    // in every enabled state, [Colors:Button] ForegroundNormal 35,38,41 (breezestyle.cpp:5349-5362,
    // breeze v6.8.2; BreezeLight.colors:39, breeze v6.8.2)
    // `button.default_button_text_color`: platform-facts.md (§2.3): default_button_text_color,
    // [Colors:Button] ForegroundNormal 35,38,41 (BreezeLight.colors:39, breeze v6.7.5)
    // `list.header_font.color`: platform-facts.md (§2.15): [Colors:Button] ForegroundNormal
    // 35,38,41 (BreezeLight.colors:39, breeze v6.7.5): Qt letters a QHeaderView section in
    // QPalette::ButtonText (qcommonstyle.cpp:1659-1660; Breeze does not override CE_HeaderLabel;
    // measured)
    // `combo_box.font.color`: platform-facts.md (§2.24): [Colors:Button] ForegroundNormal
    // 35,38,41 (BreezeLight.colors:39, breeze v6.7.5)
    button_foreground: srgb8(0x2326_29ff),
    // `button.border.color`: platform-facts.md (§2.3): border.color, the plain button frame,
    // mix([Colors:Button] BackgroundNormal 252,252,252 (BreezeLight.colors:31), [Colors:Button]
    // ForegroundNormal 35,38,41 (BreezeLight.colors:39), frameContrast 0.2)
    // (breezehelper.cpp:697-699 at breeze f0b1d75; measured)
    // `slider.thumb_border_color`: platform-facts.md (§2.9): thumb_border_color,
    // thumb_border_line_width, thumb_hover_border_color, thumb_focus_border_color, the handle is
    // outlined PenWidth::Frame 1.001 wide in the plain frame at rest, mix([Colors:Button]
    // BackgroundNormal 252,252,252 (BreezeLight.colors:31), [Colors:Button] ForegroundNormal
    // 35,38,41 (BreezeLight.colors:39), frameContrast 0.2), in hoverColor(), [Colors:View]
    // DecorationHover 61,174,233 (BreezeLight.colors:117), under the pointer, and in
    // focusColor(), [Colors:View] DecorationFocus 61,174,233 (BreezeLight.colors:116), with the
    // focus, hover winning (breezestyle.cpp:8122-8128, breezehelper.cpp:248-275 at breeze
    // f0b1d75; measured)
    // `toolbar.button_checked_border_color`: platform-facts.md (§2.13):
    // button_checked_border_color, a checked flat button keeps the plain button pen,
    // mix([Colors:Button] BackgroundNormal 252,252,252 (BreezeLight.colors:31), [Colors:Button]
    // ForegroundNormal 35,38,41 (BreezeLight.colors:39), frameContrast 0.2)
    // (breezehelper.cpp:681-684, :697-699 at breeze f0b1d75; measured)
    button_frame: srgb8(0xd1d1_d2ff),
    // `button.checked_background`: platform-facts.md (§2.3): a checked button is
    // KColorUtils::mix(Button #fcfcfc, ButtonText #232629, 0.125), lettered ButtonText
    // (breezehelper.cpp:695-699, breezestyle.cpp:5350-5362)
    button_checked: srgb8(0xe1e1_e2ff),
    // `button.active_background`: platform-facts.md (§2.3): a pressed button is
    // KColorUtils::mix(Button, Highlight, Blend_Value 0.3) (breezehelper.cpp:694,
    // breezemetrics.h:176 at breeze f0b1d75); its text inherits font.color, ButtonText in every
    // state (platform-facts.md, breezestyle.cpp:5350-5362)
    // `combo_box.open_background`: platform-facts.md (§2.24): open_background,
    // open_border_color, an open combo box is a pressed button frame whatever the pointer does:
    // KColorUtils::mix([Colors:Button] BackgroundNormal 252,252,252 (BreezeLight.colors:31),
    // [Colors:Selection] BackgroundNormal 61,174,233 (BreezeLight.colors:87), 0.3), framed in
    // that Highlight (breezestyle.cpp:7823-7853, breezehelper.cpp:693-712 at breeze f0b1d75;
    // measured)
    button_pressed: srgb8(0xc3e5_f6ff),
    // `button.default_button_background`: platform-facts.md (§2.3): default_button_background,
    // KColorUtils::mix(Button #fcfcfc, Highlight #3daee9, 0.2), an active window's default
    // button (breezehelper.cpp:700-702 at breeze f0b1d75; measured)
    button_default: srgb8(0xd6ec_f8ff),
    // `button.default_button_border_color`: platform-facts.md (§2.3):
    // default_button_border_color, mix(Highlight #3daee9, mix(Button, ButtonText, frameContrast
    // 0.2) #d1d1d2, 0.5) (breezehelper.cpp:700-702 at breeze f0b1d75; measured)
    button_default_frame: srgb8(0x87c0_ddff),
    // `button.disabled_background`: platform-facts.md (§2.1.6): Disabled [Colors:Button]
    // BackgroundNormal / ForegroundNormal, KColorScheme 6.31.0
    // `checkbox.disabled_background`: platform-facts.md (§2.1.6): Disabled [Colors:Button]
    // BackgroundNormal (the box) / [Colors:Window] ForegroundNormal (the label), KColorScheme
    // 6.31.0
    // `switch.disabled_thumb_color`: platform-facts.md (§2.21): the handle in the Disabled group,
    // Disabled [Colors:Button] BackgroundNormal, KColorScheme 6.31.0
    // `combo_box.disabled_background`: platform-facts.md (§2.1.6): Disabled [Colors:Button]
    // BackgroundNormal / ForegroundNormal, KColorScheme 6.31.0
    button_disabled_background: srgb8(0xf0f0_f0ff),
    // `button.disabled_text_color`: platform-facts.md (§2.3): Disabled [Colors:Button]
    // ForegroundNormal, [ColorEffects:Disabled] ContrastEffect Fade 0.65 and IntensityEffect
    // Darken 0.1 (BreezeLight.colors:13-16, breeze v6.8.2; kcolorscheme.cpp:41-46, kcolorscheme
    // v6.31.0)
    // `combo_box.disabled_text_color`: kde.md U10: Disabled ButtonText, the button's (§2.3)
    // (breezestyle.cpp:5791 at breeze v6.8.2; kcolorscheme.cpp:675 at v6.31.0; measured)
    button_disabled_foreground: srgb8(0xa8a9_aaff),
    // `checkbox.checked_background`: platform-facts.md (§2.5): Button #fcfcfc under Selection
    // #3daee9 at alpha 0.3
    checkbox_checked: srgb8(0xc2e4_f6ff),
    // `checkbox.indicator`, `radio.indicator` PRESSED: kde-more.md K165, K166 (measured): #e5e5e5,
    // Button #fcfcfc `darker(110)`, renderCheckBoxBackground's radioCheckSunkenDarkeningFactor
    // (breezehelper.cpp:862, :42 at breeze f0b1d75); Breeze's default Button, which a system
    // colour scheme does not replace here
    checkbox_pressed: srgb8(0xe5e5_e5ff),
    // the pressed checked or partial box and the pressed checked radio: kde-more.md K165
    // (measured #b2d4e6): renderCheckBoxBackground's and renderRadioButtonBackground's Button
    // #fcfcfc `darker(110)` under Selection #3daee9 at Blend_Value 0.3, through Qt's 8-bit
    // premultiplied raster (breezehelper.cpp `renderCheckBoxBackground`,
    // `renderRadioButtonBackground` at breeze v6.8.4)
    checkbox_checked_pressed: srgb8(0xb2d4_e6ff),
    // the checked or partial box and the checked radio in a background window: kde-more.md K317
    // (measured #eaf3f9): the Inactive Highlight, which Qt holds in 16 bits, at Blend_Value over
    // Button #fcfcfc through Qt's 8-bit premultiplied raster (breezehelper.cpp `renderCheckBox`,
    // `renderRadioButton` at breeze v6.8.4)
    checkbox_checked_inactive: srgb8(0xeaf3_f9ff),
    // pressed there: kde-more.md K317, not measured: the same rule over Button `darker(110)`
    // #e5e5e5, computed
    checkbox_checked_pressed_inactive: srgb8(0xdae3_e9ff),
    // the disabled checked or partial box and the disabled checked radio: platform-facts.md
    // (§2.5) `disabled_background`, checked or partial: Disabled [Colors:Button] BackgroundNormal
    // #f0f0f0 under the Disabled Highlight #e3e5e7 at highlightBackgroundAlpha, Blend_Value 0.3
    // held as 77/255 (breezehelper.cpp:862, :865-869, :1012-1019, :40 at breeze f0b1d75;
    // breezemetrics.h:176); the Disabled Selection set reads [Colors:Window]
    // (kcolorscheme.cpp:317-320 at kcolorscheme 27066d4); computed as `checked_background`,
    // through Qt's 8-bit premultiplied raster: kde-more.md K37 measured #eceded
    checkbox_disabled_checked: srgb8(0xeced_edff),
    // `checkbox.unchecked_border_color`: platform-facts.md (§2.5): separatorColor(),
    // mix(Window, WindowText, 0.2)
    // `menu.separator_color`: platform-facts.md (§2.6): separatorColor(), mix(Window #eff0f1,
    // WindowText #232629, frameContrast 0.2) (breezestyle.cpp:5984, breezehelper.cpp:329-332 at
    // breeze f0b1d75; measured)
    checkbox_frame: srgb8(0xc6c8_c9ff),
    // `checkbox.indicator_color`: platform-facts.md (§2.5): palette.text(), [Colors:View]
    // ForegroundNormal
    // `list.item_font.color`: platform-facts.md (§2.15): [Colors:View] ForegroundNormal 35,38,41
    // (BreezeLight.colors:123, breeze v6.7.5)
    // `list.hover_text_color`: platform-facts.md (§2.15): hover_text_color ← item_font.color,
    // [Colors:View] ForegroundNormal 35,38,41 (BreezeLight.colors:123): a hovered row is lettered
    // QPalette::Text
    // `input.font.color`: kde.md U11: [Colors:View] ForegroundNormal (qlineedit.cpp:1985 at qtbase
    // v6.12.0; BreezeLight.colors:123, BreezeDark.colors:124 at breeze v6.8.2)
    // `sidebar.font.color`: platform-facts.md (§2.12): [Colors:View] ForegroundNormal 35,38,41
    // (BreezeLight.colors:123, breeze v6.7.5), as the Window set's (:137)
    view_foreground: srgb8(0x2326_29ff),
    // `checkbox.disabled_text_color`: platform-facts.md (§2.5), kde.md U12: Disabled WindowText
    // (breezestyle.cpp:5736 at breeze v6.8.2; measured)
    checkbox_disabled_foreground: srgb8(0xa0a1_a3ff),
    // `list.alternate_row_background`: platform-facts.md (§2.15): [Colors:View]
    // BackgroundAlternate 247,247,247 (BreezeLight.colors:114, breeze v6.7.5)
    list_alternate_row: srgb8(0xf7f7_f7ff),
    // `list.header_hover_background`: platform-facts.md (§2.15): header_hover_background,
    // KColorUtils::mix(Button #fcfcfc, [Colors:View] DecorationHover 61,174,233
    // (BreezeLight.colors:117), 0.2), a hovered header section (breezestyle.cpp:6828-6837 at
    // breeze f0b1d75)
    list_header_hover: srgb8(0xd6ec_f8ff),
    // `list.header_active_background`: platform-facts.md (§2.15): header_active_background,
    // KColorUtils::mix(Button #fcfcfc, [Colors:View] DecorationFocus 61,174,233
    // (BreezeLight.colors:116), 0.2), a pressed header section (breezestyle.cpp:6828-6837 at
    // breeze f0b1d75)
    list_header_pressed: srgb8(0xd6ec_f8ff),
    // `list.header_separator_color`: platform-facts.md (§2.15): header_separator_color,
    // [Colors:Window] ForegroundNormal 35,38,41 (BreezeLight.colors:137) at alpha frameContrast
    // 0.2, the line on a section's trailing edge and along the header's bottom, none after the
    // last or a lone section (breezestyle.cpp:6803-6893 at breeze f0b1d75; measured), as Qt's
    // raster lays it, #07080833
    // `progress_bar.border.color`: platform-facts.md (§2.10): WindowText #232629 at alpha
    // frameContrast 0.2; PenWidth::Frame 1.001;
    // as Qt's raster lays it: the premultiplied source (7, 8, 8) at 51 ([`raster_fill`])
    list_header_separator: premultiplied8(0x0708_0833),
    // `list.hover_background`: platform-facts.md (§2.15): [Colors:Selection] BackgroundNormal
    // 61,174,233 (BreezeLight.colors:87, breeze v6.7.5) at alpha Blend_Value 0.3, a focused
    // view's hovered row (breezestyle.cpp:4871-4875 at breeze f0b1d75; measured), as Qt's raster
    // lays it: the premultiplied source (18, 52, 70) at 77 ([`raster_fill`]), over Base #ffffff
    // the measured #c4e6f8 (kde.md U21)
    list_row_hover: premultiplied8(0x1234_464d),
    // `list.hover_border_color`: platform-facts.md (§2.15): hover_border_color,
    // [Colors:Selection] BackgroundNormal 61,174,233 (BreezeLight.colors:87) at alpha 0.8, the
    // 1 px outline of a hovered, unselected row (breezestyle.cpp:4880-4884 at breeze f0b1d75;
    // measured), as Qt's raster lays it: the premultiplied source (49, 139, 186) at 204
    // ([`raster_fill`]), over the row's fill on a colour combo box's panel the measured #57b8ea
    // (kde-more.md K213)
    list_row_hover_frame: premultiplied8(0x318b_bacc),
    // `list.highlight` HOVER in a view without the focus: issue #4's L2, E5: the Inactive
    // Highlight (16 bits) at 0.3 as Qt's raster lays it, the premultiplied source (58, 67, 73) at
    // 77 ([`raster_fill`]), over Base #ffffff the measured #ecf5fb
    // (docs/evidence/breeze-offscreen/2026-12-01/)
    list_row_unfocused_hover: premultiplied8(0x3a43_494d),
    // `list.hover_border_color` in a view without the focus: kde.md D38; kde-more.md K143: the
    // Inactive Highlight #c2e0f5 (16 bits) at 0.8 as Qt's raster lays it, the premultiplied source
    // (155, 179, 196) at 204, #9bb3c4cc ([`raster_fill`])
    list_row_unfocused_hover_frame: premultiplied8(0x9bb3_c4cc),
    // `list.highlight` on a disabled row, hovered: kde-more.md K219, K275: the Disabled
    // Highlight at 0.3 as Qt's raster lays it, the premultiplied source (68, 69, 69) at 77
    // ([`raster_fill`]), over Base #ffffff the measured #f6f7f7
    list_row_disabled_hover: premultiplied8(0x4445_454d),
    // `list.highlight` on a disabled row, hovered, its line: kde-more.md K219: the Disabled
    // Highlight (16 bits) at 0.8 as Qt's raster lays it, the premultiplied source (182, 183, 185)
    // at 204 ([`raster_fill`]), over a combo box's panel #f4f5f5 the measured #e7e8ea
    list_row_disabled_hover_frame: premultiplied8(0xb6b7_b9cc),
    // `tag.container` DISABLED | CHECKED: kde-more.md K223 (measured): the Disabled Highlight (16
    // bits) at the checked tag's 0.2 and 0.9 as Qt's raster lays it, the premultiplied sources
    // (45, 46, 46) at 51 and (204, 206, 208) at 230 ([`raster_fill`]), over Window #eff0f1 the
    // measured #eceeef and #e3e6e8
    tag_disabled_checked: premultiplied8(0x2d2e_2e33),
    tag_disabled_checked_frame: premultiplied8(0xccce_d0e6),
    // `progress_bar.fill` DISABLED line: kde-more.md K223 (measured): the Disabled Highlight (16
    // bits) at frameContrast 0.2 as Qt's raster lays it, the premultiplied source (45, 46, 46) at
    // 51 ([`raster_fill`])
    progress_disabled_frame: premultiplied8(0x2d2e_2e33),
    // `button.body` flat, DISABLED | DEFAULT hovered: kde-more.md K223: the Disabled Highlight (16
    // bits) at 0.125 as Qt's raster lays it, the premultiplied source (28, 29, 29) at 32
    // ([`raster_fill`])
    flat_default_disabled: premultiplied8(0x1c1d_1d20),
    // `button.body` flat and `toolbar.button`, DISABLED | CHECKED: kde-more.md K223: the Disabled
    // ButtonText (16 bits) at 0.125 as Qt's raster lays it, the premultiplied source (21, 21, 21)
    // at 32 ([`raster_fill`])
    flat_checked_disabled: premultiplied8(0x1515_1520),
    // `list.header_rest` DISABLED line: kde-more.md K227: the Disabled ButtonText (16 bits) at 0.1
    // as Qt's raster lays it, the premultiplied source (17, 17, 17) at 26 ([`raster_fill`])
    list_header_rest_disabled_line: premultiplied8(0x1111_111a),
    // `list.disabled_text_color`: platform-facts.md (§2.15, §2.1.6): Disabled [Colors:View]
    // ForegroundNormal, KColorScheme 6.31.0
    // `input.disabled_text_color`: platform-facts.md (§2.4), kde.md U13: Disabled Text
    // (qlineedit.cpp:1985 at qtbase v6.12.0; kcolorscheme.cpp:673 at v6.31.0; measured)
    // the disabled check box's mark and radio's dot: platform-facts.md (§2.1.6): Disabled
    // [Colors:View] ForegroundNormal, `palette.text()` (breezehelper.cpp:938, :1059 at breeze
    // f0b1d75)
    view_disabled_foreground: srgb8(0xaaab_acff),
    // `list.grid_color`: platform-facts.md (§2.15): QPalette::Mid, KColorScheme's MidShade of
    // [Colors:Window] BackgroundNormal 239,240,241 (BreezeLight.colors:129, breeze v6.7.5) at
    // [KDE] contrast 4 (BreezeLight.colors:195 at breeze f0b1d75), a QTableView's grid
    // (qcommonstyle.cpp:5126-5128 at qtbase v6.11.0; kcolorscheme.cpp:685 at 27066d47;
    // measured)
    list_grid: srgb8(0xc4c8_ccff),
    // `calendar.year_bevel.light`, `.dark`: kde-more.md K241 (measured): QPalette::Light and Dark,
    // KColorScheme's LightShade and DarkShade of the same colour at the same contrast
    // (kcolorscheme.cpp at kcolorscheme v6.33.0)
    window_light: srgb8(0xffff_ffff),
    window_dark: srgb8(0x888e_93ff),
    // `scrollbar.track_color`: platform-facts.md (§2.8): no fill: Breeze's page controls draw
    // nothing and the scroll area paints the bar's area in its viewport's own colour, Base by a
    // list, Window by a plain area (breezestyle.cpp:1490-1495, :1806-1822 at breeze f0b1d75;
    // measured)
    scrollbar_track: srgb8(0x0000_0000),
    // `scrollbar.thumb_color`: platform-facts.md (§2.8): at rest, the pointer off the bar:
    // WindowText #232629 at 0.5 × 0.7, filled at half of that over Window #eff0f1, so
    // WindowText at 0.175 over Window (breezehelper.cpp:279, :349-355, :1284;
    // breezestyle.cpp:6401-6405 at breeze f0b1d75; measured)
    scrollbar_thumb: srgb8(0xcbcd_cdff),
    // `scrollbar.thumb_hover_color`: platform-facts.md (§2.8): [Colors:View] DecorationHover at
    // half alpha over the window (breezehelper.cpp:292, :1284; breezestyle.cpp:6400-6405 at
    // breeze f0b1d75)
    // `scrollbar.thumb_active_color`: platform-facts.md (§2.8): no pressed colour of its own, the
    // hovered one
    scrollbar_thumb_hover: srgb8(0x96cf_edff),
    // `scrollbar.thumb` hovered at the bar's factor 0.7: kde-more.md K199, Window overlaid with
    // hoverColor(), `[Colors:View]` DecorationHover, at 0.5 x 0.7 (breezehelper.cpp
    // `scrollBarHandleColor`, `renderScrollBarHandle`; breezestyle.cpp
    // `drawScrollBarSliderControl` at breeze v6.8.4), #b1d9ef as the focused handle on Breeze's
    // colours; the View set's measured (core C8b `kde-measure/c8b/out_m3_sets.txt`: 549 of 551
    // readings against 497 for the Button set's)
    scrollbar_thumb_hover_bar_out: srgb8(0xb1d9_efff),
    // `tooltip.background_color`: kde.md U14: `palette.color(QPalette::ToolTipBase)`,
    // [Colors:Tooltip] BackgroundNormal 247,247,247 (breezestyle.cpp:4737, BreezeLight.colors:101
    // at breeze v6.8.2; measured)
    tooltip_background: srgb8(0xf7f7_f7ff),
    // `tooltip.font.color`: platform-facts.md (§2.7): [Colors:Tooltip] ForegroundNormal
    // 35,38,41 (BreezeLight.colors:109, breeze v6.7.5)
    tooltip_foreground: srgb8(0x2326_29ff),
    // `defaults.selection_inactive_text_color`: platform-facts.md (§2.1.3):
    // selection_inactive_text_color, [Colors:Window] ForegroundNormal 35,38,41
    // (BreezeLight.colors:137, breeze v6.7.5)
    selection_unfocused_foreground: srgb8(0x2326_29ff),
    // `scrollbar.thumb` in the view that has the focus: docs/issues/0004_kde-leftovers-rationale.md
    // (S3): measured #b1d9ef (docs/evidence/breeze-offscreen/2026-11-13/,
    // docs/evidence/breeze-offscreen/2026-12-01/)
    scrollbar_thumb_focused: Some(srgb8(0xb1d9_efff)),
    // `scrollbar.thumb` in the view that has the focus, the pointer on the bar but off the
    // handle: platform-facts.md (§2.8): measured #96cfed
    // (docs/evidence/breeze-offscreen/2026-12-01/)
    scrollbar_thumb_focused_bar_hover: Some(srgb8(0x96cf_edff)),
    scrollbar_thumb_bar_hover: None,
    caret: None,
    // `colors.view.foreground_muted`: [Colors:View] ForegroundInactive 112,125,138
    // (BreezeLight.colors `[Colors:View]` at breeze v6.8.4), which the reader states for Breeze;
    // kde-more.md K908 (measured, probe Q40): the palettes' PlaceholderText, the painted
    // placeholder and Kirigami's View set the same
    view_foreground_muted: Some(srgb8(0x707d_8aff)),
    // `link.visited_text_color`: platform-facts.md (§2.28): [Colors:View] ForegroundVisited
    // 155,89,182 (BreezeLight.colors:125, breeze v6.7.5)
    link_visited: Some(srgb8(0x9b59_b6ff)),
    // `input.hover_border_color`: platform-facts.md (§2.4): [Colors:View] DecorationHover
    // 61,174,233 (BreezeLight.colors:117)
    // `slider.thumb_hover_border_color`: kde.md U15: hoverColor(), [Colors:View] DecorationHover
    // (breezehelper.cpp:262-263, :90 at breeze v6.8.2; measured,
    // `docs/evidence/breeze-offscreen/2026-11-20/qt-fonts-widgets/out_widgets.txt`)
    // `expander.arrow` HOVER: kde.md D9: hoverColor() under the pointer (breezestyle.cpp:4420-4421
    // at breeze v6.8.2)
    // `menu.bar_hover_background`: platform-facts.md (§2.6): bar_hover_background,
    // bar_open_background, bar_hover_text_color, drawMenuBarItemControl fills a hovered title
    // with hoverColor, [Colors:View] DecorationHover 61,174,233 (BreezeLight.colors:117), an open
    // one with focusColor, [Colors:View] DecorationFocus 61,174,233 (BreezeLight.colors:116),
    // rounded as the menu highlight, and letters it HighlightedText, [Colors:Selection]
    // ForegroundNormal 255,255,255 (BreezeLight.colors:95); the bar takes
    // toolbar.background_color (breezestyle.cpp:5841-5945 at breeze f0b1d75; measured)
    decoration_hover: srgb8(0x3dae_e9ff),
    // `switch.track` off and `switch.thumb` stroke, HOVER and FOCUS_VISIBLE: kde.md D39:
    // Kirigami's hoverColor, [Colors:Button] DecorationHover 61,174,233
    // (SwitchIndicator.qml:30, :50, :78 at qqc2-desktop-style v6.31.0; BreezeLight.colors
    // `[Colors:Button]` at breeze v6.8.4)
    button_decoration_hover: srgb8(0x3dae_e9ff),
    // `segmented_control.segment` line HOVER, PRESSED, SELECTED, FOCUS_VISIBLE: kde-more.md K24:
    // the Window set's DecorationFocus 61,174,233 (`highlightBorder`, SegmentedButton.qml at
    // kirigami-addons v1.16.2; BreezeLight.colors `[Colors:Window]` at breeze v6.8.4)
    window_decoration_focus: srgb8(0x3dae_e9ff),
    // `tag.container` HOVER line: kde-more.md K122: `Platform.Theme.hoverColor` with no colour
    // set, the page's, [Colors:Window] DecorationHover 61,174,233
    // (private/DefaultChipBackground.qml at kirigami v6.33.0; BreezeLight.colors `[Colors:Window]`
    // at breeze v6.8.4)
    window_decoration_hover: srgb8(0x3dae_e9ff),
    // `window.title_bar_font.color`, and the tools area's text: kde-more.md K970 (measured):
    // [Colors:Header] ForegroundNormal 35,38,41 (BreezeLight.colors `[Colors:Header]` at breeze
    // v6.8.4)
    header_foreground: srgb8(0x2326_29ff),
    // `input.placeholder_color`: platform-facts.md (§2.4): [Colors:View] ForegroundInactive
    // 112,125,138 (BreezeLight.colors:119, breeze v6.7.5)
    placeholder: srgb8(0x707d_8aff),
    // `input.disabled_background`: platform-facts.md (§2.4, §2.1.6): Disabled [Colors:View]
    // BackgroundNormal / ForegroundNormal, KColorScheme 6.31.0
    view_disabled_background: srgb8(0xf3f3_f3ff),
    // `link.label` PRESSED: kde.md D11: Kirigami's LinkButton, `pressedColor:
    // Qt.darker(normalColor)` of the link #2980b9, QColor::darker(200) run in Qt 6.12.1
    // (templates/LinkButton.qml:66 at kirigami v6.31.0)
    link_pressed: srgb8(0x1440_5cff),
    // `slider.track`, `progress_bar.track`: kde.md D17, B1: WindowText at 0.2 times 0.7 overlaid
    // on Window (breezestyle.cpp:6302, :8069; breezehelper.cpp:1094, :1216 at breeze v6.8.2;
    // measured exactly)
    groove: srgb8(0xd2d3_d5ff),
    // `slider.track`, `slider.active_track` DISABLED: kde.md D2, D3, U2, U16: the whole groove in
    // the groove's colour from the Disabled group, Disabled WindowText at 0.2 times 0.7 over
    // Disabled Window (breezestyle.cpp:8069-8072; breezehelper.cpp:1094 at breeze v6.8.2;
    // kcolorscheme.cpp:381-391 at v6.31.0; measured exactly)
    groove_disabled: srgb8(0xd9dc_ddff),
    // `button.body`, `combo_box.field` and `slider.thumb` stroke, DISABLED: kde.md B13, B15: the
    // button's outline from the Disabled group (breezehelper.cpp:250, :705-706 at breeze v6.8.2;
    // measured)
    button_disabled_frame: srgb8(0xe2e2_e2ff),
    // `input.field`, `checkbox.indicator` and `radio.indicator` stroke, DISABLED: kde.md B14: the
    // frame's outline from the Disabled group, held in 16 bits by Qt (breezehelper.cpp:144, :856
    // at breeze v6.8.2; measured)
    // `slider.tick` DISABLED: kde-more.md K129: every mark in the Disabled group's separator
    // colour, B14's measured mix (breezestyle.cpp `drawSliderComplexControl` at breeze v6.8.4)
    disabled_frame: srgb8(0xd6d7_d9ff),
    // `tooltip.panel` stroke: kde.md B6: mix(ToolTipBase #f7f7f7, ToolTipText #232629, 0.2)
    // (breezestyle.cpp:4738 at breeze v6.8.2; measured)
    tooltip_frame: srgb8(0xcdcd_ceff),
    // `window.frame` stroke, active window: kde.md B16: mix(the Header background #dee0e2, the
    // text, frameContrast 0.2) (breezedecoration.cpp:478-481 at breeze v6.8.2; not measured on a
    // desktop)
    title_bar_frame: srgb8(0xb9bb_bdff),
    // `window.frame` stroke, inactive window: kde.md B16: the same mix of the Inactive Header
    // background #eff0f1 (breezedecoration.cpp:478-481 at breeze v6.8.2)
    title_bar_inactive_frame: srgb8(0xc6c8_c9ff),
    // `combo_box.chevron`: kde-more.md K44: ButtonText mixed 15 % towards Button, arrowColor()
    // (breezestyle.cpp `drawComboBoxComplexControl`, breezehelper.cpp `arrowColor`, `arrowShade`
    // at breeze v6.8.4; computed from 8-bit colours)
    combo_arrow: srgb8(0x4446_49ff),
    // `combo_box.chevron` DISABLED: kde-more.md K44: the Disabled group's mix(ButtonText, Button,
    // 0.15), computed in Qt's 16 bits (`kde_effects`, `kde_disabled_mix`): #b3b4b4, one step
    // below the row's 8-bit #b3b4b5, which it says "may be one step off" (breezehelper.cpp
    // `arrowColor`; BreezeLight.colors `[ColorEffects:Disabled]` at breeze v6.8.4)
    combo_arrow_disabled: srgb8(0xb3b4_b4ff),
    // `segmented_control.segment` PRESSED and SELECTED: kde-more.md K21: the Window set's
    // BackgroundAlternate 227,229,231 (`highlightBackground`, SegmentedButton.qml at
    // kirigami-addons v1.16.2; BreezeLight.colors `[Colors:Window]`)
    window_alternate: srgb8(0xe3e5_e7ff),
    // `segmented_control.segment`, `label` DISABLED: kde-more.md K32: every colour from the
    // Disabled group, the text its ForegroundInactive; computed in Qt's 16 bits (`kde_effects`),
    // the line by `kirigami_lerp` on the 16-bit results (DefaultContentItem.qml at
    // kirigami-addons v1.16.2; plasmadesktoptheme.cpp `syncColors` at kirigami v6.33.0)
    segment_disabled_selected: srgb8(0xd8da_ddff),
    segment_disabled_frame: srgb8(0xd6d7_d9ff),
    segment_disabled_selected_frame: srgb8(0x9cd1_ebff),
    segment_disabled_foreground: srgb8(0xb8bf_c5ff),
    // `colors.find_highlight`: kde-more.md K71: KTextEditor's `SearchHighlight`, behind the text
    // (breeze-light.theme at syntax-highlighting v6.33.0; katesearchbar.cpp
    // `updateHighlightColors` at ktexteditor v6.33.0)
    find_highlight: srgb8(0xffff_00ff),
    // `progress_bar.fill_color`: platform-facts.md (§2.10): Accent at alpha 0.7 over Window,
    // KColorUtils::overlayColors(#eff0f1, #3daee9b3)
    progress_fill: srgb8(0x72c2_ebff),
    // `menu.background_color`: platform-facts.md (§2.6): frameBackgroundColor(), mix(Window
    // #eff0f1, Base #ffffff, Blend_Value 0.3), a Qt Widgets menu's panel (breezestyle.cpp:4708,
    // breezehelper.cpp:200-203, breezemetrics.h:176 at breeze f0b1d75; measured)
    menu_background: srgb8(0xf4f5_f5ff),
    // `menu.hover_background`: platform-facts.md (§2.6): [Colors:View] DecorationFocus 61,174,233
    // (BreezeLight.colors:116, breeze v6.7.5) at alpha Blend_Value 0.3, a layer over the menu
    // (breezestyle.cpp:6021-6029, breezemetrics.h:176 at breeze f0b1d75; measured), as Qt's
    // raster lays it: the premultiplied source (18, 52, 70) at 77 ([`raster_fill`])
    menu_hover: premultiplied8(0x1234_464d),
    // `menu.hover_border_color`: platform-facts.md (§2.6): hover_border_color,
    // focusOutlineColor(), KColorUtils::mix([Colors:View] DecorationFocus 61,174,233,
    // [Colors:Window] ForegroundNormal 35,38,41, 0.15) (breezestyle.cpp:6021-6049,
    // breezehelper.cpp:172-175 at breeze f0b1d75; measured)
    menu_hover_frame: srgb8(0x399a_ccff),
    // `tab.background_color`: platform-facts.md (§2.11): an unselected tab is Window.darker(120),
    // #eff0f1 → #c7c8c9 (breezehelper.cpp:1495-1496)
    tab_background: srgb8(0xc7c8_c9ff),
    // `tab.active_background`: kde.md U18 (a): Window, the selected tab of a document-mode or
    // stand-alone tab bar, as the preset's tab bar stands on the window's fill
    // (breezehelper.cpp:1463-1467 at breeze v6.8.2; measured)
    tab_selected_background: srgb8(0xeff0_f1ff),
    // `tab.active_text_color`, `tab.hover_text_color`: kde.md U19, U20: WindowText, #232629
    // (breezestyle.cpp:7073-7079 at breeze v6.8.2)
    tab_text: srgb8(0x2326_29ff),
    // `tab.border.color`: platform-facts.md (§2.11): selected tab only, mix(Window #eff0f1,
    // WindowText #232629, frameContrast 0.2)
    tab_frame: srgb8(0xc6c8_c9ff),
    // `tab.hover_background`: platform-facts.md (§2.11): hovered, [Colors:View] DecorationHover
    // 61,174,233 (BreezeLight.colors:117) at alpha 0.2 replaces the fill
    // (breezehelper.cpp:1497-1502), as Qt's raster lays it: the premultiplied source
    // (12, 35, 47) at 51 ([`raster_fill`])
    tab_hover: premultiplied8(0x0c23_2f33),
    // `window.title_bar_background`: kde.md D33: [Colors:Header] BackgroundNormal 222,224,226,
    // what KWin hands the decoration where the scheme has a Header group; [WM] only for a scheme
    // without one (decorationpalette.cpp:131-134 at kwin v6.8.2; breezedecoration.cpp:166,
    // BreezeLight.colors:59 at breeze v6.8.2; not measured on a desktop)
    title_bar_background: srgb8(0xdee0_e2ff),
    // `window.inactive_title_bar_background`: kde.md D34: [Colors:Header][Inactive]
    // BackgroundNormal 239,240,241 (decorationpalette.cpp:133 at kwin v6.8.2; kcolorscheme.cpp:346-351
    // at v6.31.0; BreezeLight.colors:73)
    // `window.tools_area` in an inactive window, under the tool bar and the menu bar: kde.md B17:
    // the same Inactive Header colour (breezestyle.cpp:1341, BreezeLight.colors:73 at breeze
    // v6.8.2; measured)
    title_bar_inactive_background: srgb8(0xeff0_f1ff),
    // `window.inactive_title_bar_text_color`: kde.md D35: [Colors:Header][Inactive]
    // ForegroundNormal 35,38,41, the inactive effects being off (decorationpalette.cpp:109-110 at
    // kwin v6.8.2; breezedecoration.cpp:178, BreezeLight.colors:81 at breeze v6.8.2)
    title_bar_inactive_foreground: srgb8(0x2326_29ff),
    title_bar_foreground: None,
    // `toolbar.background_color`: platform-facts.md §2.13 background_color: Breeze fills a
    // QMainWindow's tools area with the Header set's Window colour, [Colors:Header]
    // BackgroundNormal #dee0e2 (BreezeLight.colors:59, breezestyle.cpp:1322, :1341-1347), where the
    // scheme has Header colours (both Breeze schemes, BreezeLight.colors:57) and the decoration's
    // border size is automatic, None or NoSides: the default, as BorderSizeAuto reads true when
    // kwinrc does not set it (breezehelper.cpp:1913)
    toolbar_background: srgb8(0xdee0_e2ff),
    // `toolbar.border.color`: platform-facts.md §2.13 border.color, border.line_width: no frame
    // round the toolbar (ToolBar_FrameWidth = 0), but a 1px line along the bottom of a
    // QMainWindow's tools area (breezestyle.cpp:1349-1350; qpainter.cpp:3647-3654), the edge the
    // connectors draw: the Header set's separatorColor(), KColorUtils::mix(Header bg, Header fg,
    // frameContrast 0.2), #b9bbbd
    toolbar_border: srgb8(0xb9bb_bdff),
    // `toolbar.button_active_background`: platform-facts.md (§2.13): Highlight at Blend_Value
    // 0.3, a layer (breezehelper.cpp:679-680, :40; breezemetrics.h:176 at breeze f0b1d75), as
    // Qt's raster lays it: the premultiplied source (18, 52, 70) at 77 ([`raster_fill`]), over
    // an inactive window's Header #eff0f1 the measured #b9dcee (kde-more.md K278)
    toolbar_button_pressed: premultiplied8(0x1234_464d),
    // `toolbar.button_checked_background`: platform-facts.md (§2.13): [Colors:Button]
    // ForegroundNormal 35,38,41 (BreezeLight.colors:39, breeze v6.7.5) at 0.125
    // (breezehelper.cpp:681-684 at breeze f0b1d75), as Qt's raster lays it: the premultiplied
    // source (4, 5, 5) at 32 ([`raster_fill`]), over the Header #dee0e2 the measured #c6c9cb,
    // over an inactive window's #eff0f1 #d5d7d8 (kde-more.md K268, K343)
    toolbar_button_checked: premultiplied8(0x0405_0520),
    // `toolbar.button_label`, `menu_bar.item_label` DISABLED: kde-more.md K222 (the menu bar's,
    // measured): the flat button's label role, WindowText (breezestyle.cpp:5665-5674 at breeze
    // 6.8.2), from the Disabled group of the palette Breeze gives a top tool bar, the Header set's
    // (breezetoolsareamanager.cpp:147-149, :201-216;
    // `docs/facts/kde/button.toml` on `v0.8.0-rc1` at `78ee0efd`, row K1.150): #95979a, not the
    // window's #a0a1a3 (measured, breeze 6.8.3 offscreen,
    // `docs/evidence/breeze-offscreen/2026-11-24/toolbar_disabled_light.txt`)
    toolbar_button_disabled_foreground: srgb8(0x9597_9aff),
    // `toolbar.separator` DISABLED: kde-more.md K239 (measured): the Header set's separatorColor()
    // from the Disabled group, in Qt's 16 bits (breezestyle.cpp
    // `drawIndicatorToolBarSeparatorPrimitive` at breeze v6.8.4)
    toolbar_separator_disabled: srgb8(0xc7c9_ccff),
    // `sidebar.hover_background`: kde.md U21: KDE's sidebars are item views, so a hovered row is
    // Highlight at 0.3 (kfileplacesview.cpp:161 at kio v6.31.0; DefaultListItemBackground.qml at
    // qqc2-desktop-style v6.31.0; breezestyle.cpp:4873-4874 at breeze v6.8.2; measured 2026-11-13,
    // 2026-11-20), as Qt's raster lays it: the premultiplied source (18, 52, 70) at 77
    // ([`raster_fill`])
    sidebar_hover: premultiplied8(0x1234_464d),
    // `sidebar.item` HOVER outline: kde.md U21: Highlight at 0.8 (breezestyle.cpp:4883 at breeze
    // v6.8.2), as Qt's raster lays it: the premultiplied source (49, 139, 186) at 204
    // ([`raster_fill`])
    sidebar_hover_frame: premultiplied8(0x318b_bacc),
    // `popover.border.color`: platform-facts.md §2.16 border.color: qqc2-desktop-style's Popup
    // strokes linearInterpolation(backgroundColor, textColor, frameContrast 0.2) of the Window set
    // (Popup.qml:50, colorutils.cpp:61-80), #c2c5c9
    popover_border: srgb8(0xc2c5_c9ff),
    // `switch.unchecked_background`: platform-facts.md (§2.21): qqc2-desktop-style's
    // SwitchIndicator, the off track Qt.tint(textColor, Qt.alpha(backgroundColor, 0.9)) of the
    // Button set (SwitchIndicator.qml:21, :32-35, :49), #e6e7e7
    // `switch.hover_unchecked_background`: platform-facts.md (§2.21): the same, the rest fill
    switch_off: srgb8(0xe6e7_e7ff),
    // `switch.checked_background`: platform-facts.md (§2.21): the off track with
    // Qt.alpha(highlightColor, 0.5) laid over it up to the handle (SwitchIndicator.qml:53-63),
    // #92cae8: an accent-derived blend, not the accent
    // `switch.hover_checked_background`: platform-facts.md (§2.21): no fill reads `hovered`
    // (SwitchIndicator.qml:49, :62, :77), so the rest fill
    switch_on: srgb8(0x92ca_e8ff),
    // `switch.unchecked_track_border_color`: platform-facts.md (§2.21): handleBorderColor,
    // linearInterpolation(backgroundColor, textColor, frameContrast 0.2) of the Button set
    // (SwitchIndicator.qml:21, :27, :30, :50), Button #fcfcfc / #232629
    // `switch.thumb_border_color`: platform-facts.md (§2.21): handleBorderColor, the off track's
    // (SwitchIndicator.qml:78)
    switch_frame: srgb8(0xcccf_d2ff),
    // `switch.disabled_unchecked_background`: platform-facts.md (§2.21): the off track's tint
    // from the Disabled group
    switch_disabled_off: srgb8(0xe9e9_e9ff),
    // `switch.disabled_checked_background`: platform-facts.md (§2.21): the checked track's
    // composition from the Disabled group (plasmadesktoptheme.cpp:267-274), Disabled Button and
    // Selection, KColorScheme 6.30.0
    switch_disabled_on: srgb8(0xe6e7_e8ff),
    // `switch.disabled_unchecked_track_border_color`: platform-facts.md (§2.21):
    // handleBorderColor in the Disabled group (plasmadesktoptheme.cpp:267-274)
    switch_disabled_frame: srgb8(0xe2e2_e2ff),
    // `switch.disabled_checked_track_border_color`: platform-facts.md (§2.21): highlightColor in
    // the Disabled group, Disabled Selection
    // the disabled checked or partial box's and the disabled checked radio's frame:
    // platform-facts.md (§2.5) `disabled_background`, the Disabled Highlight
    // `segmented_control.segment` DISABLED: kde-more.md K32: the Disabled Window, the same colour
    // `list.highlight`, `sidebar.item`, `tag.container`, `progress_bar.fill` DISABLED: kde-more.md
    // K222, K223 (measured): the Disabled Highlight
    disabled_highlight: srgb8(0xe3e5_e7ff),
    // `card.border.color`: platform-facts.md §2.26 border.color: linearInterpolation(backgroundColor,
    // textColor, frameContrast 0.2) of the View set (DefaultCardBackground.qml:70, :86-89;
    // colorutils.cpp:61-80), #ced1d4
    card_border: srgb8(0xced1_d4ff),
    // `card.container` second shadow: kde-more.md K14: `Qt.darker(Qt.rgba(…backgroundColor…, 0.6),
    // 1.1)` of the View set's #ffffff, computed (59577, 59577, 59577) in Qt's 16 bits at 0.6
    // (DefaultCardBackground.qml, the inner rectangle, at kirigami v6.33.0), as Qt's raster lays
    // it: the premultiplied source (139, 139, 139) at 153 ([`card_shade_of`])
    card_shade: premultiplied8(0x8b8b_8b99),
    // `expander.arrow_color`: kde.md D9, U23: arrowColor() of WindowText, mix(WindowText, Window,
    // arrowShade 0.15); the primitive is the group box's (breezestyle.cpp:4466; breezehelper.cpp:38,
    // :212 at breeze v6.8.2; kcollapsiblegroupbox.cpp:175 at kwidgetsaddons v6.31.0)
    // `menu.submenu_arrow`: kde-more.md K43: the same arrowColor() (breezestyle.cpp
    // `drawMenuItemControl` at breeze v6.8.4)
    arrow: srgb8(0x4244_47ff),
    // `menu.submenu_arrow` DISABLED: kde-more.md K43: arrowColor() from the Disabled group,
    // mix(Disabled WindowText, Disabled Window, 0.15) = #aaacad, in Qt's 16 bits (`kde_effects`,
    // `kde_disabled_mix`; breezehelper.cpp `arrowColor`, `arrowShade`; BreezeLight.colors
    // `[ColorEffects:Disabled]` at breeze v6.8.4)
    arrow_disabled: srgb8(0xaaac_adff),
    // `input.step_arrow`: kde-more.md K46: arrowColor() of the view, Text mixed 15 % towards Base
    // (breezestyle.cpp `renderSpinBoxArrow`, breezehelper.cpp `arrowColor`, `arrowShade` at
    // breeze v6.8.4); measured #444749 (kde-more.md K46's measured line)
    spin_arrow: srgb8(0x4447_49ff),
    // `input.step_arrow` DISABLED: kde-more.md K46's measured line: #b5b6b7 at the bound and in a
    // disabled spin box, the Disabled group's Text mixed 15 % towards its Base, computed in Qt's
    // 16 bits (`kde_effects`, `kde_disabled_mix`; BreezeLight.colors `[ColorEffects:Disabled]` at
    // breeze v6.8.4)
    spin_arrow_disabled: srgb8(0xb5b6_b7ff),
    // `tree.branch_line`, `tree.branch_line_disabled`: kde-more.md K1307 (measured): Base and a
    // quarter of Text, in a disabled view the Disabled group's two
    tree_line: srgb8(0xc8c9_caff),
    tree_line_disabled: srgb8(0xe1e1_e1ff),
    // `list.row` alternate, DISABLED: kde-more.md K222 (measured): the Disabled group's
    // AlternateBase, [Colors:View] BackgroundAlternate under `[ColorEffects:Disabled]`
    // (kcolorscheme.cpp `KColorSchemePrivate` at v6.31.0; BreezeLight.colors at breeze v6.8.4)
    list_alternate_row_disabled: srgb8(0xebeb_ebff),
    // `list.highlight` and `sidebar.item` DISABLED, selected and hovered: kde-more.md K222
    // (measured): the Disabled Highlight's `lighter(110)`, in Qt's 16 bits (breezestyle.cpp
    // `drawPanelItemViewItemPrimitive` at breeze v6.8.4); `list.item_focus` DISABLED: kde-more.md
    // K275 (1), (5) (measured)
    list_selected_disabled_hover: srgb8(0xfafc_feff),
    // `list.highlight` and `sidebar.item` selected and hovered in a view without the focus:
    // kde-more.md K307 (measured): the Inactive Highlight `lighter(110)`, in Qt's 16 bits
    // (breezestyle.cpp `drawPanelItemViewItemPrimitive` at breeze v6.8.4)
    list_selected_unfocused_hover: srgb8(0xd8ef_ffff),
    // `list.grid_color_disabled`: kde-more.md K222, K226 (measured): the Disabled group's
    // QPalette::Mid, `list.grid_color`'s MidShade of the Disabled Window (qtableview.cpp
    // `QTableView::paintEvent` at qtbase v6.12.1; kcolorscheme.cpp `KColorScheme::shade` at
    // kcolorscheme 27066d4)
    list_grid_disabled: srgb8(0xbbc0_c5ff),
    // `calendar.refused_day_hover_fill`: kde-more.md K236 (measured): the Disabled Base's
    // `lighter(110)`, in Qt's 16 bits (kdatetable.cpp `KDateTable::paintCell` at kwidgetsaddons
    // v6.33.0; breezestyle.cpp `drawPanelItemViewItemPrimitive` at breeze v6.8.4)
    refused_day_hover: srgb8(0xffff_ffff),
    // `scrollbar.thumb` DISABLED, the pointer off and on the bar: kde-more.md K222 (measured): the
    // Disabled WindowText at 0.175 and 0.25 over the Disabled Window, in Qt's 16 bits
    // (breezehelper.cpp `scrollBarHandleColor`, `renderScrollBarHandle`, breezestyle.cpp
    // `drawScrollBarSliderControl` at breeze v6.8.4)
    scrollbar_thumb_disabled: srgb8(0xd7d9_dbff),
    scrollbar_thumb_disabled_bar_hover: srgb8(0xd2d4_d6ff),
    // `tab.tab` DISABLED: kde-more.md K222 (measured): the Disabled Window's `darker(120)`, in Qt's
    // 16 bits (breezehelper.cpp `Helper::renderTabBarTab` at breeze v6.8.4)
    tab_disabled: srgb8(0xbdbf_c0ff),
    // `group_box.container` DISABLED: kde-more.md K222 (measured): the Disabled Window mixed 0.3
    // towards the Disabled Base, in Qt's 16 bits (breezehelper.cpp `frameBackgroundColor` at
    // breeze v6.8.4)
    group_box_disabled: srgb8(0xe8e9_eaff),
    // `button.body` DISABLED, the default and the checked button: kde-more.md K223 (measured): the
    // Disabled Button mixed 0.2 towards the Disabled Highlight, its line the Disabled Highlight
    // mixed 0.5 towards the button's disabled line; checked, the Disabled Button mixed 0.125
    // towards the Disabled ButtonText (breezehelper.cpp `Helper::renderButtonFrame` at breeze
    // v6.8.4)
    button_disabled_default: srgb8(0xeeee_eeff),
    button_disabled_default_frame: srgb8(0xe2e3_e4ff),
    button_disabled_checked: srgb8(0xe7e7_e7ff),
    // `switch.track` and `switch.thumb`, `tag.container` and `breadcrumb.container` lines DISABLED,
    // hovered: kde-more.md K223 (measured): DecorationHover of the Button, the Window and the View
    // set under `[ColorEffects:Disabled]` (BreezeLight.colors at breeze v6.8.4)
    button_decoration_hover_disabled: srgb8(0xa2d8_f3ff),
    window_decoration_hover_disabled: srgb8(0x9cd1_ebff),
    decoration_hover_disabled: srgb8(0xa3da_f5ff),
    // `input.placeholder` and `text_area.placeholder` DISABLED: kde-more.md K223 (measured): the
    // Disabled PlaceholderText, [Colors:View] ForegroundInactive under `[ColorEffects:Disabled]`
    // (BreezeLight.colors at breeze v6.8.4)
    placeholder_disabled: srgb8(0xc2c8_ceff),
    // `progress_bar.fill` DISABLED: kde-more.md K223 (measured): the Disabled Highlight at 0.7 over
    // the Disabled Window (breezehelper.cpp `Helper::renderProgressBarContents` at breeze v6.8.4)
    progress_fill_disabled: srgb8(0xe3e4_e6ff),
    // `card.container` DISABLED: kde-more.md K223: the line (measured) Kirigami's interpolation of
    // the Disabled Base and Text at 0.2, the second shadow K14's `Qt.darker` of the Disabled Base
    // at 0.6 in Qt's 16 bits, (56790, 56790, 56790), as Qt's raster lays it: the premultiplied
    // source (133, 133, 133) at 153 ([`card_shade_of`]), over Window #eff0f1 the measured #e5e5e5
    // (DefaultCardBackground.qml at kirigami v6.33.0)
    card_border_disabled: srgb8(0xe4e5_e5ff),
    card_shade_disabled: premultiplied8(0x8585_8599),
    frame_contrast: FRAME_CONTRAST_DEFAULT,
    contrast: BREEZE_CONTRAST,
    change_selection_color: CHANGE_SELECTION_COLOR_DEFAULT,
    disabled_effects: BREEZE_DISABLED_EFFECTS,
    tools_area_drawn: true,
    wm_frames: None,
    wm_title_foregrounds: None,
    header_group: true,
    // `close_negative`: kde-more.md K1150 (measured, probe Q60): `[Colors:Header][Inactive]
    // ForegroundNegative`; K1125: #da4453 in BreezeLight's groups but Selection
    close_negative: Some(srgb8(0xda44_53ff)),
    title_text_invalid: [false; 2],
    invalid_title_ink: [None; 2],
    title_bar_unread: [false; 2],
    title_text_unread: [false; 2],
    header_background_unread: [false; 2],
    header_foreground_unread: [false; 2],
    view_foreground_unread: false,
    header_from_window: false,
};

/// The dark scheme's constants.
const DARK: SchemeColors = SchemeColors {
    // `defaults.background_color`: platform-facts.md (§2.1.3): [Colors:Window] BackgroundNormal
    // 32,35,38 (BreezeDark.colors:130, breeze v6.7.5)
    window_background: srgb8(0x2023_26ff),
    // `defaults.text_color`: platform-facts.md (§2.1.3): [Colors:Window] ForegroundNormal
    // 252,252,252 (BreezeDark.colors:138, breeze v6.7.5)
    // `menu.font.color`: platform-facts.md (§2.6): [Colors:Window] ForegroundNormal 252,252,252
    // (BreezeDark.colors:138, breeze v6.7.5)
    // `menu.hover_text_color`: platform-facts.md (§2.6): [Colors:Window] ForegroundNormal
    // 252,252,252 (BreezeDark.colors:138, breeze v6.7.5): a hovered item keeps the window text;
    // only a pressed one is HighlightedText (breezestyle.cpp:6155 at breeze f0b1d75; measured)
    window_foreground: srgb8(0xfcfc_fcff),
    // `defaults.muted_color`: platform-facts.md (§2.1.3): [Colors:Window] ForegroundInactive
    // 161,169,177 (BreezeDark.colors:134, breeze v6.7.5)
    window_foreground_muted: srgb8(0xa1a9_b1ff),
    // `defaults.border.color`: kde.md D1, U1: frameOutlineColor() and separatorColor(),
    // mix(Window #202326, WindowText #fcfcfc, frameContrast 0.2) (breezehelper.cpp:144, :331 at
    // breeze v6.8.2; kcolorscheme.cpp:532 at v6.31.0; measured: line edit, list, text edit,
    // HLine and status bar line)
    window_border: srgb8(0x4c4e_51ff),
    // `defaults.surface_color`: platform-facts.md (§2.1.3): [Colors:View] BackgroundNormal
    // 20,22,24 (BreezeDark.colors:116, breeze v6.7.5)
    // `input.background_color`: platform-facts.md (§2.4): [Colors:View] BackgroundNormal 20,22,24
    // (BreezeDark.colors:116)
    // `sidebar.background_color`: platform-facts.md (§2.12): [Colors:View] BackgroundNormal
    // 20,22,24 (BreezeDark.colors:116, breeze v6.7.5): the KDE HIG's sidebar is the non-modal
    // GlobalDrawer, which Kirigami docks in the View set (GlobalDrawer.qml:337), and System
    // Settings' sidebar sets the View set too (CategoriesPage.qml:19-20)
    view_background: srgb8(0x1416_18ff),
    // `defaults.selection_background`: platform-facts.md (§2.1.3): [Colors:Selection]
    // BackgroundNormal 61,174,233 (BreezeDark.colors:88, breeze v6.7.5)
    // `button.hover_border_color`: platform-facts.md (§2.3): hover_border_color and
    // focus_border_color: a non-flat button's pen turns Highlight, [Colors:Selection]
    // BackgroundNormal 61,174,233 (BreezeDark.colors:88, breeze v6.7.5), while hovered, pressed
    // or keyboard-focused (breezehelper.cpp:710-712 at breeze f0b1d75)
    // `button.focus_border_color`: a keyboard-focused button's pen is Highlight, [Colors:Selection]
    // BackgroundNormal 61,174,233 (breezehelper.cpp:710-712, breeze v6.8.2; BreezeDark.colors:88,
    // breeze v6.8.2)
    // `checkbox.border.color`: platform-facts.md (§2.5): checked, palette.highlight(),
    // [Colors:Selection] BackgroundNormal
    // `tab.active_indicator_color`: platform-facts.md (§2.11): renderTabBarTab fills a
    // TabBar_ActiveEffectSize 3 strip of QPalette::Highlight along a North tab's top edge
    // (breezehelper.cpp:1471-1487, breezemetrics.h:137)
    // `toolbar.button_hover_border_color`: platform-facts.md (§2.13): [Colors:Selection]
    // BackgroundNormal 61,174,233 (BreezeDark.colors:88, breeze v6.7.5), the pen of a hovered,
    // focused or pressed flat button (breezehelper.cpp:710-712 at breeze f0b1d75)
    // `switch.checked_track_border_color`: platform-facts.md (§2.21): highlightColor,
    // [Colors:Selection] BackgroundNormal 61,174,233 (SwitchIndicator.qml:27; BreezeDark.colors:88)
    // `combo_box.hover_border_color`: platform-facts.md (§2.24): [Colors:Selection]
    // BackgroundNormal 61,174,233 (BreezeDark.colors:88, breeze v6.7.5), Highlight, the pen of a
    // hovered button frame (breezehelper.cpp:710-712 at breeze f0b1d75)
    // `combo_box.open_border_color`: kde.md U5: Highlight while the field is down
    // (breezehelper.cpp:710-711, breezestyle.cpp:7860 at breeze v6.8.2; measured,
    // `docs/evidence/breeze-offscreen/2026-11-18/`)
    // `slider.tick` CHECKED and the sidebar's line with the focus: as in the light scheme
    // (kde-more.md K129, S2)
    selection_background: srgb8(0x3dae_e9ff),
    // `defaults.selection_text_color`, also `defaults.accent_text_color`: platform-facts.md
    // (§2.1.3): [Colors:Selection] ForegroundNormal 252,252,252 (BreezeDark.colors:96, breeze
    // v6.7.5)
    // `menu.active_text_color`: kde.md U6: HighlightedText on a pressed item (breezestyle.cpp:6155,
    // BreezeDark.colors:96 at breeze v6.8.2; measured, `docs/evidence/breeze-offscreen/2026-11-20/`)
    // `menu.bar_hover_text_color`: kde.md U7: HighlightedText on a hovered or open title
    // (breezestyle.cpp:5929 at breeze v6.8.2; measured 2026-11-20)
    // `menu.submenu_arrow` PRESSED: as in the light scheme, HighlightedText, #fcfcfc (kde-more.md
    // K43)
    selection_foreground: srgb8(0xfcfc_fcff),
    // `defaults.selection_inactive_background`: platform-facts.md (§2.1.3):
    // selection_inactive_background, KColorUtils::tint([Colors:Window] BackgroundNormal
    // 32,35,38, [Colors:Selection] BackgroundNormal 61,174,233, 0.4), as
    // [ColorEffects:Inactive] ChangeSelectionColor=true (BreezeDark.colors:20 at breeze
    // f0b1d75) has KColorScheme build an inactive window's selection from the Window set
    // (kcolorscheme.cpp:304-321 at kcolorscheme 27066d47; measured)
    selection_unfocused_background: srgb8(0x1b41_55ff),
    // `defaults.accent_color`: platform-facts.md (§2.1.3): BreezeDark.colors has no [General]
    // AccentColor, so [Colors:View] DecorationFocus 61,174,233 (BreezeDark.colors:117, breeze
    // v6.7.5)
    // `checkbox.hover_border_color`: platform-facts.md (§2.5): focusColor(), [Colors:View]
    // DecorationFocus 61,174,233 (BreezeDark.colors:117, breeze v6.7.5): under the pointer the
    // box's or radio's outline is stroked in it, checked or not (breezehelper.cpp:895-907,
    // :1041-1054 at breeze f0b1d75)
    // `input.focus_border_color`: platform-facts.md (§2.4): [Colors:View] DecorationFocus
    // 61,174,233 (BreezeDark.colors:117)
    // `slider.thumb_focus_border_color`: kde.md U8: focusColor(), [Colors:View] DecorationFocus
    // (breezehelper.cpp:269-270, :89, BreezeDark.colors:117 at breeze v6.8.2)
    // `menu.bar_open_background`: kde.md U9: focusColor() (breezestyle.cpp:5866-5867 at breeze
    // v6.8.2; measured 2026-11-20)
    // `menu.active_background`: platform-facts.md (§2.6): active_background, active_text_color, a
    // pressed item is the opaque focusColor(), [Colors:View] DecorationFocus 61,174,233
    // (BreezeDark.colors:117), outlined in it, lettered HighlightedText, [Colors:Selection]
    // ForegroundNormal 252,252,252 (BreezeDark.colors:96) (breezestyle.cpp:6021-6029, :6155 at
    // breeze f0b1d75; measured)
    accent: srgb8(0x3dae_e9ff),
    // `defaults.focus_ring_color`: platform-facts.md (§2.1.5): focus_ring_color: Breeze's
    // keyboard focus band, [Colors:Selection] BackgroundNormal 61,174,233
    // (BreezeDark.colors:88, breeze v6.7.5) at alpha Blend_Value 0.3 (breezemetrics.h:176), as
    // Qt's raster lays it: the premultiplied source (18, 52, 70) at 77 ([`raster_fill`]), over
    // Window #202326 the measured #284c61 (kde-more.md K139)
    focus_ring: premultiplied8(0x1234_464d),
    // `defaults.link_color`: platform-facts.md (§2.1.3): [Colors:View] ForegroundLink
    // 29,153,243 (BreezeDark.colors:121, breeze v6.7.5)
    link: srgb8(0x1d99_f3ff),
    // `defaults.disabled_text_color`: platform-facts.md (§2.1.3): Disabled [Colors:Window]
    // ForegroundNormal, KColorScheme 6.31.0 [ColorEffects:Disabled]
    // `menu.disabled_text_color`: platform-facts.md (§2.1.6): Disabled [Colors:Window]
    // ForegroundNormal, KColorScheme 6.31.0
    disabled_text: srgb8(0x686a_6cff),
    // `defaults.shadow_color`: kde-more.md K5: as in the light scheme, 0,0,0 at 0.22, Breeze does
    // not darken the shadow in the dark one
    shadow: srgb8(0x0000_0038),
    // `defaults.danger_color`: platform-facts.md (§2.1.4): [Colors:Window] ForegroundNegative
    // 218,68,83 (BreezeDark.colors at breeze v6.8.4)
    error: srgb8(0xda44_53ff),
    // `defaults.warning_color`: platform-facts.md (§2.1.4): [Colors:Window] ForegroundNeutral
    // 246,116,0 (BreezeDark.colors at breeze v6.8.4)
    warning: srgb8(0xf674_00ff),
    // `defaults.success_color`: platform-facts.md (§2.1.4): [Colors:Window] ForegroundPositive
    // 39,174,96 (BreezeDark.colors at breeze v6.8.4)
    success: srgb8(0x27ae_60ff),
    // `defaults.info_color`: platform-facts.md (§2.1.4): [Colors:Window] ForegroundActive
    // 61,174,233 (BreezeDark.colors at breeze v6.8.4)
    info: srgb8(0x3dae_e9ff),
    // `dark.defaults.icon_theme`: kde.md D28, U24: what the Breeze Dark global theme writes,
    // `[kdeglobals][Icons] Theme=breeze-dark` (lookandfeel/org.kde.breezedark/contents/defaults:5-8,
    // plasma-workspace v6.8.2)
    icon_theme: "breeze-dark",
    // `checkbox.unchecked_background`: platform-facts.md (§2.5): [Colors:Button] BackgroundNormal
    // 41,44,48 (BreezeDark.colors:32)
    // `button.background_color`: [Colors:Button] BackgroundNormal 41,44,48, a push button's fill
    // (BreezeDark.colors:32, breeze v6.8.2)
    // `button.hover_background`: platform-facts.md (§2.3): ← background_color, #292c30, no hover
    // fill: a non-flat button's fill is palette.button() unless it is down, checked or the default
    // button, and hover only sets the pen to Highlight (breezehelper.cpp:693-707, :710-712)
    // `list.header_background`: platform-facts.md (§2.15): [Colors:Button] BackgroundNormal
    // 41,44,48 (BreezeDark.colors:32, breeze v6.7.5): Breeze fills a QHeaderView section with
    // QPalette::Button and never reads the Header set for it (breezestyle.cpp:6827, :6838-6839 at
    // breeze f0b1d75; measured)
    // `slider.thumb_color`: platform-facts.md (§2.9): Breeze fills the handle with
    // QPalette::Button, [Colors:Button] BackgroundNormal #292c30 (breezestyle.cpp:8122,
    // breezehelper.cpp:1191-1195; BreezeDark.colors:32, breeze v6.7.5)
    // `switch.thumb_background`: platform-facts.md (§2.21): [Colors:Button] BackgroundNormal
    // 41,44,48 (BreezeDark.colors:32, breeze v6.7.5)
    // `combo_box.background_color`: platform-facts.md (§2.24): [Colors:Button] BackgroundNormal
    // 41,44,48 (BreezeDark.colors:32, breeze v6.7.5)
    button_background: srgb8(0x292c_30ff),
    // `button.font.color`: platform-facts.md (§2.3): [Colors:Button] ForegroundNormal 252,252,252
    // (BreezeDark.colors:40, breeze v6.7.5)
    // `button.hover_text_color`, `button.checked_text_color`: a push button's label is ButtonText
    // in every enabled state, [Colors:Button] ForegroundNormal 252,252,252
    // (breezestyle.cpp:5349-5362, breeze v6.8.2; BreezeDark.colors:40, breeze v6.8.2)
    // `button.default_button_text_color`: platform-facts.md (§2.3): default_button_text_color,
    // [Colors:Button] ForegroundNormal 252,252,252 (BreezeDark.colors:40, breeze v6.7.5)
    // `list.header_font.color`: platform-facts.md (§2.15): [Colors:Button] ForegroundNormal
    // 252,252,252 (BreezeDark.colors:40, breeze v6.7.5): Qt letters a QHeaderView section in
    // QPalette::ButtonText (qcommonstyle.cpp:1659-1660; Breeze does not override CE_HeaderLabel;
    // measured)
    // `combo_box.font.color`: platform-facts.md (§2.24): [Colors:Button] ForegroundNormal
    // 252,252,252 (BreezeDark.colors:40, breeze v6.7.5)
    button_foreground: srgb8(0xfcfc_fcff),
    // `button.border.color`: platform-facts.md (§2.3): border.color, the plain button frame,
    // mix([Colors:Button] BackgroundNormal 41,44,48 (BreezeDark.colors:32), [Colors:Button]
    // ForegroundNormal 252,252,252 (BreezeDark.colors:40), frameContrast 0.2)
    // (breezehelper.cpp:697-699 at breeze f0b1d75; measured)
    // `slider.thumb_border_color`: platform-facts.md (§2.9): thumb_border_color,
    // thumb_border_line_width, thumb_hover_border_color, thumb_focus_border_color, the handle is
    // outlined PenWidth::Frame 1.001 wide in the plain frame at rest, mix([Colors:Button]
    // BackgroundNormal 41,44,48 (BreezeDark.colors:32), [Colors:Button] ForegroundNormal
    // 252,252,252 (BreezeDark.colors:40), frameContrast 0.2), in hoverColor(), [Colors:View]
    // DecorationHover 61,174,233 (BreezeDark.colors:118), under the pointer, and in
    // focusColor(), [Colors:View] DecorationFocus 61,174,233 (BreezeDark.colors:117), with the
    // focus, hover winning (breezestyle.cpp:8122-8128, breezehelper.cpp:248-275 at breeze
    // f0b1d75; measured)
    // `toolbar.button_checked_border_color`: platform-facts.md (§2.13):
    // button_checked_border_color, a checked flat button keeps the plain button pen,
    // mix([Colors:Button] BackgroundNormal 41,44,48 (BreezeDark.colors:32), [Colors:Button]
    // ForegroundNormal 252,252,252 (BreezeDark.colors:40), frameContrast 0.2)
    // (breezehelper.cpp:681-684, :697-699 at breeze f0b1d75; measured)
    button_frame: srgb8(0x5356_59ff),
    // `button.checked_background`: platform-facts.md (§2.3): a checked button is
    // KColorUtils::mix(Button #292c30, ButtonText #fcfcfc, 0.125), lettered ButtonText
    // (breezehelper.cpp:695-699, breezestyle.cpp:5350-5362)
    button_checked: srgb8(0x4346_4aff),
    // `button.active_background`: platform-facts.md (§2.3): a pressed button is
    // KColorUtils::mix(Button, Highlight, Blend_Value 0.3) (breezehelper.cpp:694,
    // breezemetrics.h:176 at breeze f0b1d75); its text inherits font.color, ButtonText in every
    // state (platform-facts.md, breezestyle.cpp:5350-5362)
    // `combo_box.open_background`: platform-facts.md (§2.24): open_background,
    // open_border_color, an open combo box is a pressed button frame whatever the pointer does:
    // KColorUtils::mix([Colors:Button] BackgroundNormal 41,44,48 (BreezeDark.colors:32),
    // [Colors:Selection] BackgroundNormal 61,174,233 (BreezeDark.colors:88), 0.3), framed in
    // that Highlight (breezestyle.cpp:7823-7853, breezehelper.cpp:693-712 at breeze f0b1d75;
    // measured)
    button_pressed: srgb8(0x2f53_68ff),
    // `button.default_button_background`: platform-facts.md (§2.3): default_button_background,
    // KColorUtils::mix(Button #292c30, Highlight #3daee9, 0.2), an active window's default
    // button (breezehelper.cpp:700-702 at breeze f0b1d75; measured)
    button_default: srgb8(0x2d46_55ff),
    // `button.default_button_border_color`: platform-facts.md (§2.3):
    // default_button_border_color, mix(Highlight #3daee9, mix(Button, ButtonText, frameContrast
    // 0.2) #535659, 0.5) (breezehelper.cpp:700-702 at breeze f0b1d75; measured)
    button_default_frame: srgb8(0x4882_a1ff),
    // `button.disabled_background`: platform-facts.md (§2.1.6): Disabled [Colors:Button]
    // BackgroundNormal / ForegroundNormal, KColorScheme 6.31.0
    // `checkbox.disabled_background`: platform-facts.md (§2.1.6): Disabled [Colors:Button]
    // BackgroundNormal (the box) / [Colors:Window] ForegroundNormal (the label), KColorScheme
    // 6.31.0
    // `switch.disabled_thumb_color`: platform-facts.md (§2.21): the handle in the Disabled group,
    // Disabled [Colors:Button] BackgroundNormal, KColorScheme 6.31.0
    // `combo_box.disabled_background`: platform-facts.md (§2.1.6): Disabled [Colors:Button]
    // BackgroundNormal / ForegroundNormal, KColorScheme 6.31.0
    button_disabled_background: srgb8(0x272a_2eff),
    // `button.disabled_text_color`: platform-facts.md (§2.3): Disabled [Colors:Button]
    // ForegroundNormal, [ColorEffects:Disabled] ContrastEffect Fade 0.65 and IntensityEffect
    // Darken 0.1 (BreezeDark.colors:14-17, breeze v6.8.2; kcolorscheme.cpp:41-46, kcolorscheme
    // v6.31.0)
    // `combo_box.disabled_text_color`: kde.md U10: Disabled ButtonText, the button's (§2.3)
    // (breezestyle.cpp:5791 at breeze v6.8.2; kcolorscheme.cpp:675 at v6.31.0; measured)
    button_disabled_foreground: srgb8(0x6d6f_72ff),
    // `checkbox.checked_background`: platform-facts.md (§2.5): Button #292c30 under Selection
    // #3daee9 at alpha 0.3
    checkbox_checked: srgb8(0x2f53_68ff),
    // `checkbox.indicator`, `radio.indicator` PRESSED: kde-more.md K165, K166 (measured): #25282c,
    // Button #292c30 `darker(110)`, renderCheckBoxBackground's radioCheckSunkenDarkeningFactor
    // (breezehelper.cpp:862, :42 at breeze f0b1d75); Breeze's default Button, which a system
    // colour scheme does not replace here
    checkbox_pressed: srgb8(0x2528_2cff),
    // the pressed checked or partial box and the pressed checked radio: kde-more.md K165
    // (measured #2c5065): renderCheckBoxBackground's and renderRadioButtonBackground's Button
    // #292c30 `darker(110)` under Selection #3daee9 at Blend_Value 0.3, through Qt's 8-bit
    // premultiplied raster (breezehelper.cpp `renderCheckBoxBackground`,
    // `renderRadioButtonBackground` at breeze v6.8.4)
    checkbox_checked_pressed: srgb8(0x2c50_65ff),
    // the checked or partial box and the checked radio in a background window: kde-more.md K317
    // (measured #25333c): the Inactive Highlight, which Qt holds in 16 bits, at Blend_Value over
    // Button #292c30 through Qt's 8-bit premultiplied raster (breezehelper.cpp `renderCheckBox`,
    // `renderRadioButton` at breeze v6.8.4)
    checkbox_checked_inactive: srgb8(0x2533_3cff),
    // pressed there: kde-more.md K317, not measured: the same rule over Button `darker(110)`
    // #25282c, computed
    checkbox_checked_pressed_inactive: srgb8(0x2230_39ff),
    // the disabled checked or partial box and the disabled checked radio: platform-facts.md
    // (§2.5) `disabled_background`, checked or partial: Disabled [Colors:Button] BackgroundNormal
    // #272a2e under the Disabled Highlight #1f2124 at highlightBackgroundAlpha, Blend_Value 0.3
    // held as 77/255 (breezehelper.cpp:862, :865-869, :1012-1019, :40 at breeze f0b1d75;
    // breezemetrics.h:176); the Disabled Selection set reads [Colors:Window]
    // (kcolorscheme.cpp:317-320 at kcolorscheme 27066d4); computed as `checked_background`,
    // through Qt's 8-bit premultiplied raster: kde-more.md K37 measured #24272b
    checkbox_disabled_checked: srgb8(0x2427_2bff),
    // `checkbox.unchecked_border_color`: platform-facts.md (§2.5): separatorColor(),
    // mix(Window, WindowText, 0.2)
    // `menu.separator_color`: platform-facts.md (§2.6): separatorColor(), mix(Window #202326,
    // WindowText #fcfcfc, frameContrast 0.2) (breezestyle.cpp:5984, breezehelper.cpp:329-332 at
    // breeze f0b1d75; measured)
    checkbox_frame: srgb8(0x4c4e_51ff),
    // `checkbox.indicator_color`: platform-facts.md (§2.5): palette.text(), [Colors:View]
    // ForegroundNormal
    // `list.item_font.color`: platform-facts.md (§2.15): [Colors:View] ForegroundNormal
    // 252,252,252 (BreezeDark.colors:124, breeze v6.7.5)
    // `list.hover_text_color`: platform-facts.md (§2.15): hover_text_color ← item_font.color,
    // [Colors:View] ForegroundNormal 252,252,252 (BreezeDark.colors:124): a hovered row is
    // lettered QPalette::Text
    // `input.font.color`: kde.md U11: [Colors:View] ForegroundNormal (qlineedit.cpp:1985 at qtbase
    // v6.12.0; BreezeLight.colors:123, BreezeDark.colors:124 at breeze v6.8.2)
    // `sidebar.font.color`: platform-facts.md (§2.12): [Colors:View] ForegroundNormal
    // 252,252,252 (BreezeDark.colors:124, breeze v6.7.5), as the Window set's (:138)
    view_foreground: srgb8(0xfcfc_fcff),
    // `checkbox.disabled_text_color`: platform-facts.md (§2.5), kde.md U12: Disabled WindowText
    // (breezestyle.cpp:5736 at breeze v6.8.2; measured)
    checkbox_disabled_foreground: srgb8(0x686a_6cff),
    // `list.alternate_row_background`: platform-facts.md (§2.15): [Colors:View]
    // BackgroundAlternate 29,31,34 (BreezeDark.colors:115, breeze v6.7.5)
    list_alternate_row: srgb8(0x1d1f_22ff),
    // `list.header_hover_background`: platform-facts.md (§2.15): header_hover_background,
    // KColorUtils::mix(Button #292c30, [Colors:View] DecorationHover 61,174,233
    // (BreezeDark.colors:118), 0.2), a hovered header section (breezestyle.cpp:6828-6837 at
    // breeze f0b1d75)
    list_header_hover: srgb8(0x2d46_55ff),
    // `list.header_active_background`: platform-facts.md (§2.15): header_active_background,
    // KColorUtils::mix(Button #292c30, [Colors:View] DecorationFocus 61,174,233
    // (BreezeDark.colors:117), 0.2), a pressed header section (breezestyle.cpp:6828-6837 at
    // breeze f0b1d75)
    list_header_pressed: srgb8(0x2d46_55ff),
    // `list.header_separator_color`: platform-facts.md (§2.15): header_separator_color,
    // [Colors:Window] ForegroundNormal 252,252,252 (BreezeDark.colors:138) at alpha
    // frameContrast 0.2, the line on a section's trailing edge and along the header's bottom,
    // none after the last or a lone section (breezestyle.cpp:6803-6893 at breeze f0b1d75;
    // measured), as Qt's raster lays it, #32323233
    // `progress_bar.border.color`: platform-facts.md (§2.10): WindowText #fcfcfc at alpha
    // frameContrast 0.2; PenWidth::Frame 1.001;
    // as Qt's raster lays it: the premultiplied source (50, 50, 50) at 51 ([`raster_fill`])
    list_header_separator: premultiplied8(0x3232_3233),
    // `list.hover_background`: platform-facts.md (§2.15): [Colors:Selection] BackgroundNormal
    // 61,174,233 (BreezeDark.colors:88, breeze v6.7.5) at alpha Blend_Value 0.3, a focused
    // view's hovered row (breezestyle.cpp:4871-4875 at breeze f0b1d75; measured), as Qt's raster
    // lays it: the premultiplied source (18, 52, 70) at 77 ([`raster_fill`]), over Base #141618
    // the measured #204357 (kde.md U21)
    list_row_hover: premultiplied8(0x1234_464d),
    // `list.hover_border_color`: platform-facts.md (§2.15): hover_border_color,
    // [Colors:Selection] BackgroundNormal 61,174,233 (BreezeDark.colors:88) at alpha 0.8, the 1
    // px outline of a hovered, unselected row (breezestyle.cpp:4880-4884 at breeze f0b1d75;
    // measured), as Qt's raster lays it: the premultiplied source (49, 139, 186) at 204
    // ([`raster_fill`]), over the row's fill on a colour combo box's panel the measured #399acd
    // (kde-more.md K213)
    list_row_hover_frame: premultiplied8(0x318b_bacc),
    // `list.highlight` HOVER in a view without the focus: issue #4's L2, E5: the Inactive
    // Highlight (16 bits) at 0.3 as Qt's raster lays it, the premultiplied source (8, 20, 26) at
    // 77 ([`raster_fill`]), over Base #141618 the measured #16232b
    // (docs/evidence/breeze-offscreen/2026-12-01/)
    list_row_unfocused_hover: premultiplied8(0x0814_1a4d),
    // `list.hover_border_color` in a view without the focus: kde.md D38; kde-more.md K143: the
    // Inactive Highlight #1b4155 (16 bits) at 0.8 as Qt's raster lays it, the premultiplied source
    // (22, 52, 68) at 204, #163444cc ([`raster_fill`])
    list_row_unfocused_hover_frame: premultiplied8(0x1634_44cc),
    // `list.highlight` on a disabled row, hovered: kde-more.md K219, K275: the Disabled
    // Highlight at 0.3 as Qt's raster lays it, the premultiplied source (9, 10, 11) at 77
    // ([`raster_fill`]), over Base #141618 the measured #17191c
    list_row_disabled_hover: premultiplied8(0x090a_0b4d),
    // `list.highlight` on a disabled row, hovered, its line: kde-more.md K219: the Disabled
    // Highlight (16 bits) at 0.8 as Qt's raster lays it, the premultiplied source (24, 27, 29) at
    // 204 ([`raster_fill`]), over a combo box's panel #1c1f22 the measured #1e2124
    list_row_disabled_hover_frame: premultiplied8(0x181b_1dcc),
    // `tag.container` DISABLED | CHECKED: kde-more.md K223 (measured): as in the light scheme, the
    // premultiplied sources (6, 7, 7) at 51 and (27, 30, 33) at 230, over Window #202326 the
    // measured #202325 and #1e2125
    tag_disabled_checked: premultiplied8(0x0607_0733),
    tag_disabled_checked_frame: premultiplied8(0x1b1e_21e6),
    // `progress_bar.fill` DISABLED line: kde-more.md K223 (measured): as in the light scheme, the
    // premultiplied source (6, 7, 7) at 51
    progress_disabled_frame: premultiplied8(0x0607_0733),
    // `button.body` flat, DISABLED | DEFAULT hovered: as in the light scheme, the premultiplied
    // source (4, 4, 5) at 32
    flat_default_disabled: premultiplied8(0x0404_0520),
    // `button.body` flat and `toolbar.button`, DISABLED | CHECKED: as in the light scheme, the
    // premultiplied source (14, 14, 14) at 32
    flat_checked_disabled: premultiplied8(0x0e0e_0e20),
    // `list.header_rest` DISABLED line: as in the light scheme, the premultiplied source (11, 11,
    // 11) at 26
    list_header_rest_disabled_line: premultiplied8(0x0b0b_0b1a),
    // `list.disabled_text_color`: platform-facts.md (§2.15, §2.1.6): Disabled [Colors:View]
    // ForegroundNormal, KColorScheme 6.31.0
    // `input.disabled_text_color`: platform-facts.md (§2.4), kde.md U13: Disabled Text
    // (qlineedit.cpp:1985 at qtbase v6.12.0; kcolorscheme.cpp:673 at v6.31.0; measured)
    // the disabled check box's mark and radio's dot: platform-facts.md (§2.1.6): Disabled
    // [Colors:View] ForegroundNormal, `palette.text()` (breezehelper.cpp:938, :1059 at breeze
    // f0b1d75)
    view_disabled_foreground: srgb8(0x6062_63ff),
    // `list.grid_color`: platform-facts.md (§2.15): QPalette::Mid, KColorScheme's MidShade of
    // [Colors:Window] BackgroundNormal 32,35,38 (BreezeDark.colors:130, breeze v6.7.5) at [KDE]
    // contrast 4 (BreezeDark.colors:202 at breeze f0b1d75), a QTableView's grid
    // (qcommonstyle.cpp:5126-5128 at qtbase v6.11.0; kcolorscheme.cpp:685 at 27066d47;
    // measured)
    list_grid: srgb8(0x1c1f_21ff),
    // `calendar.year_bevel.light`, `.dark`: kde-more.md K241 (measured): QPalette::Light and Dark,
    // KColorScheme's LightShade and DarkShade of the same colour at the same contrast
    // (kcolorscheme.cpp at kcolorscheme v6.33.0)
    window_light: srgb8(0x393e_43ff),
    window_dark: srgb8(0x1315_16ff),
    // `scrollbar.track_color`: platform-facts.md (§2.8): no fill: Breeze's page controls draw
    // nothing and the scroll area paints the bar's area in its viewport's own colour, Base by a
    // list, Window by a plain area (breezestyle.cpp:1490-1495, :1806-1822 at breeze f0b1d75;
    // measured)
    scrollbar_track: srgb8(0x0000_0000),
    // `scrollbar.thumb_color`: platform-facts.md (§2.8): at rest, the pointer off the bar:
    // WindowText #fcfcfc at 0.5 × 0.7, filled at half of that over Window #202326, so
    // WindowText at 0.175 over Window (breezehelper.cpp:279, :349-355, :1284;
    // breezestyle.cpp:6401-6405 at breeze f0b1d75; measured)
    scrollbar_thumb: srgb8(0x4649_4bff),
    // `scrollbar.thumb_hover_color`: platform-facts.md (§2.8): [Colors:View] DecorationHover at
    // half alpha over the window (breezehelper.cpp:292, :1284; breezestyle.cpp:6400-6405 at
    // breeze f0b1d75)
    // `scrollbar.thumb_active_color`: platform-facts.md (§2.8): no pressed colour of its own, the
    // hovered one
    scrollbar_thumb_hover: srgb8(0x2f68_88ff),
    // `scrollbar.thumb` hovered at the bar's factor 0.7: as in the light scheme, #2a546b as the
    // focused handle on Breeze Dark's colours (kde-more.md K199)
    scrollbar_thumb_hover_bar_out: srgb8(0x2a54_6bff),
    // `tooltip.background_color`: platform-facts.md (§2.7): [Colors:Tooltip] BackgroundNormal
    // 41,44,48 (BreezeDark.colors:102)
    tooltip_background: srgb8(0x292c_30ff),
    // `tooltip.font.color`: platform-facts.md (§2.7): [Colors:Tooltip] ForegroundNormal
    // 252,252,252 (BreezeDark.colors:110, breeze v6.7.5)
    tooltip_foreground: srgb8(0xfcfc_fcff),
    // `defaults.selection_inactive_text_color`: platform-facts.md (§2.1.3):
    // selection_inactive_text_color, [Colors:Window] ForegroundNormal 252,252,252
    // (BreezeDark.colors:138, breeze v6.7.5)
    selection_unfocused_foreground: srgb8(0xfcfc_fcff),
    // `scrollbar.thumb` in the view that has the focus: docs/issues/0004_kde-leftovers-rationale.md
    // (S3): measured #2a546b (docs/evidence/breeze-offscreen/2026-11-13/,
    // docs/evidence/breeze-offscreen/2026-12-01/)
    scrollbar_thumb_focused: Some(srgb8(0x2a54_6bff)),
    // `scrollbar.thumb` in the view that has the focus, the pointer on the bar but off the
    // handle: platform-facts.md (§2.8): measured #2f6888
    // (docs/evidence/breeze-offscreen/2026-12-01/)
    scrollbar_thumb_focused_bar_hover: Some(srgb8(0x2f68_88ff)),
    scrollbar_thumb_bar_hover: None,
    caret: None,
    // `colors.view.foreground_muted`: [Colors:View] ForegroundInactive 161,169,177
    // (BreezeDark.colors `[Colors:View]` at breeze v6.8.4), which the reader states for Breeze;
    // kde-more.md K908 (measured, probe Q40), as the light scheme's
    view_foreground_muted: Some(srgb8(0xa1a9_b1ff)),
    // `link.visited_text_color`: platform-facts.md (§2.28): [Colors:View] ForegroundVisited
    // 155,89,182 (BreezeDark.colors:126, breeze v6.7.5)
    link_visited: Some(srgb8(0x9b59_b6ff)),
    // `input.hover_border_color`: platform-facts.md (§2.4): [Colors:View] DecorationHover
    // 61,174,233 (BreezeDark.colors:118)
    // `slider.thumb_hover_border_color`: kde.md U15: hoverColor(), [Colors:View] DecorationHover
    // (breezehelper.cpp:262-263, :90 at breeze v6.8.2; measured,
    // `docs/evidence/breeze-offscreen/2026-11-20/qt-fonts-widgets/out_widgets.txt`)
    // `expander.arrow` HOVER: kde.md D9: hoverColor() under the pointer (breezestyle.cpp:4420-4421
    // at breeze v6.8.2)
    // `menu.bar_hover_background`: platform-facts.md (§2.6): bar_hover_background,
    // bar_open_background, bar_hover_text_color, drawMenuBarItemControl fills a hovered title
    // with hoverColor, [Colors:View] DecorationHover 61,174,233 (BreezeDark.colors:118), an open
    // one with focusColor, [Colors:View] DecorationFocus 61,174,233 (BreezeDark.colors:117),
    // rounded as the menu highlight, and letters it HighlightedText, [Colors:Selection]
    // ForegroundNormal 252,252,252 (BreezeDark.colors:96); the bar takes
    // toolbar.background_color (breezestyle.cpp:5841-5945 at breeze f0b1d75; measured)
    decoration_hover: srgb8(0x3dae_e9ff),
    // `switch.track` off and `switch.thumb` stroke, HOVER and FOCUS_VISIBLE: kde.md D39:
    // Kirigami's hoverColor, [Colors:Button] DecorationHover 61,174,233
    // (SwitchIndicator.qml:30, :50, :78 at qqc2-desktop-style v6.31.0; BreezeDark.colors
    // `[Colors:Button]` at breeze v6.8.4)
    button_decoration_hover: srgb8(0x3dae_e9ff),
    // `segmented_control.segment` line HOVER, PRESSED, SELECTED, FOCUS_VISIBLE: kde-more.md K24:
    // the Window set's DecorationFocus 61,174,233 (`highlightBorder`, SegmentedButton.qml at
    // kirigami-addons v1.16.2; BreezeDark.colors `[Colors:Window]` at breeze v6.8.4)
    window_decoration_focus: srgb8(0x3dae_e9ff),
    // `tag.container` HOVER line: kde-more.md K122: `Platform.Theme.hoverColor` with no colour
    // set, the page's, [Colors:Window] DecorationHover 61,174,233
    // (private/DefaultChipBackground.qml at kirigami v6.33.0; BreezeDark.colors `[Colors:Window]`
    // at breeze v6.8.4)
    window_decoration_hover: srgb8(0x3dae_e9ff),
    // `window.title_bar_font.color`, and the tools area's text: kde-more.md K970 (measured):
    // [Colors:Header] ForegroundNormal 252,252,252 (BreezeDark.colors `[Colors:Header]` at breeze
    // v6.8.4)
    header_foreground: srgb8(0xfcfc_fcff),
    // `input.placeholder_color`: platform-facts.md (§2.4): [Colors:View] ForegroundInactive
    // 161,169,177 (BreezeDark.colors:120, breeze v6.7.5)
    placeholder: srgb8(0xa1a9_b1ff),
    // `input.disabled_background`: platform-facts.md (§2.4, §2.1.6): Disabled [Colors:View]
    // BackgroundNormal / ForegroundNormal, KColorScheme 6.31.0
    view_disabled_background: srgb8(0x1315_17ff),
    // `link.label` PRESSED: kde.md D11: Kirigami's LinkButton, `Qt.darker(normalColor)` of the
    // link #1d99f3, QColor::darker(200) run in Qt 6.12.1 (templates/LinkButton.qml:66 at kirigami
    // v6.31.0)
    link_pressed: srgb8(0x0e4d_79ff),
    // `slider.track`, `progress_bar.track`: kde.md D17, B1: WindowText at 0.2 times 0.7 overlaid
    // on Window (breezestyle.cpp:6302, :8069; breezehelper.cpp:1094, :1216 at breeze v6.8.2;
    // measured exactly)
    groove: srgb8(0x3e41_44ff),
    // `slider.track`, `slider.active_track` DISABLED: kde.md D2, D3, U2, U16: the groove's colour
    // from the Disabled group (breezestyle.cpp:8069-8072; breezehelper.cpp:1094 at breeze v6.8.2;
    // measured exactly)
    groove_disabled: srgb8(0x2a2b_2eff),
    // `button.body`, `combo_box.field` and `slider.thumb` stroke, DISABLED: kde.md B13, B15: the
    // button's outline from the Disabled group (breezehelper.cpp:250, :705-706 at breeze v6.8.2;
    // measured)
    button_disabled_frame: srgb8(0x3538_3bff),
    // `input.field`, `checkbox.indicator` and `radio.indicator` stroke, DISABLED: kde.md B14, as
    // Qt painted it in 16 bits (kde.md section 7: 8-bit arithmetic gives #2e3032)
    // `slider.tick` DISABLED: kde-more.md K129: B14's measured mix
    disabled_frame: srgb8(0x2d30_33ff),
    // `tooltip.panel` stroke: kde.md B6: mix(ToolTipBase #292c30, ToolTipText #fcfcfc, 0.2)
    // (breezestyle.cpp:4738 at breeze v6.8.2; measured)
    tooltip_frame: srgb8(0x5356_59ff),
    // `window.frame` stroke, active window: kde.md B16: mix(the Header background #292c30, the
    // text, frameContrast 0.2) (breezedecoration.cpp:478-481 at breeze v6.8.2; not measured on a
    // desktop)
    title_bar_frame: srgb8(0x5356_59ff),
    // `window.frame` stroke, inactive window: kde.md B16: the same mix of the Inactive Header
    // background #202326 (breezedecoration.cpp:478-481 at breeze v6.8.2)
    title_bar_inactive_frame: srgb8(0x4c4e_51ff),
    // `combo_box.chevron`: kde-more.md K44: ButtonText mixed 15 % towards Button (computed from
    // 8-bit colours)
    combo_arrow: srgb8(0xdcdd_ddff),
    // `combo_box.chevron` DISABLED: kde-more.md K44: the Disabled group's mix, computed in Qt's
    // 16 bits as in the light scheme: the row's #636568
    combo_arrow_disabled: srgb8(0x6365_68ff),
    // `segmented_control.segment` PRESSED and SELECTED: kde-more.md K21: the Window set's
    // BackgroundAlternate 41,44,48 (BreezeDark.colors `[Colors:Window]`)
    window_alternate: srgb8(0x292c_30ff),
    // `segmented_control.segment`, `label` DISABLED: kde-more.md K32, computed in Qt's 16 bits as
    // in the light scheme: the row's values, the line too
    segment_disabled_selected: srgb8(0x272a_2eff),
    segment_disabled_frame: srgb8(0x2c2f_33ff),
    segment_disabled_selected_frame: srgb8(0x2850_65ff),
    segment_disabled_foreground: srgb8(0x4a4e_53ff),
    // `colors.find_highlight`: kde-more.md K71: KTextEditor's `SearchHighlight`
    // (breeze-dark.theme at syntax-highlighting v6.33.0)
    find_highlight: srgb8(0x4148_57ff),
    // `progress_bar.fill_color`: platform-facts.md (§2.10): Accent at alpha 0.7 over Window,
    // KColorUtils::overlayColors(#202326, #3daee9b3)
    progress_fill: srgb8(0x3584_aeff),
    // `menu.background_color`: platform-facts.md (§2.6): frameBackgroundColor(), mix(Window
    // #202326, Base #141618, Blend_Value 0.3), a Qt Widgets menu's panel (breezestyle.cpp:4708,
    // breezehelper.cpp:200-203, breezemetrics.h:176 at breeze f0b1d75; measured)
    menu_background: srgb8(0x1c1f_22ff),
    // `menu.hover_background`: platform-facts.md (§2.6): [Colors:View] DecorationFocus 61,174,233
    // (BreezeDark.colors:117, breeze v6.7.5) at alpha Blend_Value 0.3, a layer over the menu
    // (breezestyle.cpp:6021-6029, breezemetrics.h:176 at breeze f0b1d75; measured), as Qt's
    // raster lays it: the premultiplied source (18, 52, 70) at 77 ([`raster_fill`])
    menu_hover: premultiplied8(0x1234_464d),
    // `menu.hover_border_color`: platform-facts.md (§2.6): hover_border_color,
    // focusOutlineColor(), KColorUtils::mix([Colors:View] DecorationFocus 61,174,233
    // (BreezeDark.colors:117), [Colors:Window] ForegroundNormal 252,252,252
    // (BreezeDark.colors:138), 0.15) (breezestyle.cpp:6021-6049, breezehelper.cpp:172-175 at
    // breeze f0b1d75; measured)
    menu_hover_frame: srgb8(0x5aba_ecff),
    // `tab.background_color`: platform-facts.md (§2.11): an unselected tab is Window.darker(120),
    // #202326 → #1b1d20 (breezehelper.cpp:1495-1496)
    tab_background: srgb8(0x1b1d_20ff),
    // `tab.active_background`: platform-facts.md (§2.11): ← defaults.background_color,
    // [Colors:Window] BackgroundNormal 32,35,38 (BreezeDark.colors:130)
    tab_selected_background: srgb8(0x2023_26ff),
    // `tab.active_text_color`, `tab.hover_text_color`: kde.md U19, U20: WindowText, #fcfcfc
    // (breezestyle.cpp:7073-7079 at breeze v6.8.2)
    tab_text: srgb8(0xfcfc_fcff),
    // `tab.border.color`: platform-facts.md (§2.11): selected tab only, mix(Window #202326,
    // WindowText #fcfcfc, frameContrast 0.2)
    tab_frame: srgb8(0x4c4e_51ff),
    // `tab.hover_background`: platform-facts.md (§2.11): hovered, [Colors:View] DecorationHover
    // 61,174,233 (BreezeDark.colors:118) at alpha 0.2 replaces the fill
    // (breezehelper.cpp:1497-1502), as Qt's raster lays it: the premultiplied source
    // (12, 35, 47) at 51 ([`raster_fill`])
    tab_hover: premultiplied8(0x0c23_2f33),
    // `window.title_bar_background`: kde.md D33: [Colors:Header] BackgroundNormal 41,44,48
    // (decorationpalette.cpp:131-134 at kwin v6.8.2; breezedecoration.cpp:166, BreezeDark.colors:60
    // at breeze v6.8.2; not measured on a desktop)
    title_bar_background: srgb8(0x292c_30ff),
    // `window.inactive_title_bar_background`: kde.md D34: [Colors:Header][Inactive]
    // BackgroundNormal 32,35,38 (decorationpalette.cpp:133 at kwin v6.8.2; BreezeDark.colors:74)
    // `window.tools_area` in an inactive window, under the tool bar and the menu bar: kde.md B17
    // (BreezeDark.colors:74; measured)
    title_bar_inactive_background: srgb8(0x2023_26ff),
    // `window.inactive_title_bar_text_color`: kde.md D35: [Colors:Header][Inactive]
    // ForegroundNormal 252,252,252 (decorationpalette.cpp:109-110 at kwin v6.8.2;
    // breezedecoration.cpp:178, BreezeDark.colors:82 at breeze v6.8.2)
    title_bar_inactive_foreground: srgb8(0xfcfc_fcff),
    title_bar_foreground: None,
    // `toolbar.background_color`: platform-facts.md §2.13 background_color: Breeze fills a
    // QMainWindow's tools area with the Header set's Window colour, [Colors:Header]
    // BackgroundNormal #292c30 (BreezeDark.colors:60, breezestyle.cpp:1322, :1341-1347), where the
    // scheme has Header colours (both Breeze schemes, BreezeLight.colors:57) and the decoration's
    // border size is automatic, None or NoSides: the default, as BorderSizeAuto reads true when
    // kwinrc does not set it (breezehelper.cpp:1913)
    toolbar_background: srgb8(0x292c_30ff),
    // `toolbar.border.color`: platform-facts.md §2.13 border.color, border.line_width: no frame
    // round the toolbar (ToolBar_FrameWidth = 0), but a 1px line along the bottom of a
    // QMainWindow's tools area (breezestyle.cpp:1349-1350; qpainter.cpp:3647-3654), the edge the
    // connectors draw: the Header set's separatorColor(), KColorUtils::mix(Header bg, Header fg,
    // frameContrast 0.2), #535659
    toolbar_border: srgb8(0x5356_59ff),
    // `toolbar.button_active_background`: platform-facts.md (§2.13): Highlight at Blend_Value
    // 0.3, a layer (breezehelper.cpp:679-680, :40; breezemetrics.h:176 at breeze f0b1d75), as
    // Qt's raster lays it: the premultiplied source (18, 52, 70) at 77 ([`raster_fill`]), over
    // an inactive window's Header #202326 the measured #284c61 (kde-more.md K278)
    toolbar_button_pressed: premultiplied8(0x1234_464d),
    // `toolbar.button_checked_background`: platform-facts.md (§2.13): [Colors:Button]
    // ForegroundNormal 252,252,252 (BreezeDark.colors:40, breeze v6.7.5) at 0.125
    // (breezehelper.cpp:681-684 at breeze f0b1d75), as Qt's raster lays it: the premultiplied
    // source (32, 32, 32) at 32 ([`raster_fill`]), over the Header #292c30 the measured #44464a,
    // over an inactive window's #202326 #3c3f41 (kde-more.md K268, K343)
    toolbar_button_checked: premultiplied8(0x2020_2020),
    // `toolbar.button_label`, `menu_bar.item_label` DISABLED: kde-more.md K222 (the menu bar's,
    // measured): as in the light scheme, the top tool bar's Disabled WindowText, the Header set's:
    // #6d6f72, not the window's #686a6c (measured, breeze 6.8.3 offscreen,
    // `docs/evidence/breeze-offscreen/2026-11-24/toolbar_disabled_dark.txt`)
    toolbar_button_disabled_foreground: srgb8(0x6d6f_72ff),
    // `toolbar.separator` DISABLED: kde-more.md K239 (measured), as in the light scheme
    toolbar_separator_disabled: srgb8(0x3538_3bff),
    // `sidebar.hover_background`, `sidebar.item` HOVER outline: kde.md U21, as in the light
    // scheme: Highlight at 0.3, as Qt's raster lays it (the premultiplied source (18, 52, 70) at
    // 77, [`raster_fill`]), and at 0.8 so laid (the source (49, 139, 186) at 204)
    sidebar_hover: premultiplied8(0x1234_464d),
    sidebar_hover_frame: premultiplied8(0x318b_bacc),
    // `popover.border.color`: platform-facts.md §2.16 border.color: qqc2-desktop-style's Popup
    // strokes linearInterpolation(backgroundColor, textColor, frameContrast 0.2) of the Window set
    // (Popup.qml:50, colorutils.cpp:61-80), #474c51
    popover_border: srgb8(0x474c_51ff),
    // `switch.unchecked_background`: platform-facts.md (§2.21): qqc2-desktop-style's
    // SwitchIndicator, the off track Qt.tint(textColor, Qt.alpha(backgroundColor, 0.9)) of the
    // Button set (SwitchIndicator.qml:21, :32-35, :49), #3e4144
    // `switch.hover_unchecked_background`: platform-facts.md (§2.21): the same, the rest fill
    switch_off: srgb8(0x3e41_44ff),
    // `switch.checked_background`: platform-facts.md (§2.21): the off track with
    // Qt.alpha(highlightColor, 0.5) laid over it up to the handle (SwitchIndicator.qml:53-63),
    // #3e7797: an accent-derived blend, not the accent
    // `switch.hover_checked_background`: platform-facts.md (§2.21): no fill reads `hovered`
    // (SwitchIndicator.qml:49, :62, :77), so the rest fill
    switch_on: srgb8(0x3e77_97ff),
    // `switch.unchecked_track_border_color`: platform-facts.md (§2.21): handleBorderColor,
    // linearInterpolation(backgroundColor, textColor, frameContrast 0.2) of the Button set
    // (SwitchIndicator.qml:21, :27, :30, :50), Button #292c30 / #fcfcfc
    // `switch.thumb_border_color`: platform-facts.md (§2.21): handleBorderColor, the off track's
    // (SwitchIndicator.qml:78)
    switch_frame: srgb8(0x4e53_59ff),
    // `switch.disabled_unchecked_background`: platform-facts.md (§2.21): the off track's tint
    // from the Disabled group
    switch_disabled_off: srgb8(0x2e31_35ff),
    // `switch.disabled_checked_background`: platform-facts.md (§2.21): the checked track's
    // composition from the Disabled group (plasmadesktoptheme.cpp:267-274), Disabled Button and
    // Selection, KColorScheme 6.30.0
    switch_disabled_on: srgb8(0x2629_2cff),
    // `switch.disabled_unchecked_track_border_color`: platform-facts.md (§2.21):
    // handleBorderColor in the Disabled group (plasmadesktoptheme.cpp:267-274)
    switch_disabled_frame: srgb8(0x3437_3bff),
    // `switch.disabled_checked_track_border_color`: platform-facts.md (§2.21): highlightColor in
    // the Disabled group, Disabled Selection
    // the disabled checked or partial box's and the disabled checked radio's frame:
    // platform-facts.md (§2.5) `disabled_background`, the Disabled Highlight
    // `segmented_control.segment` DISABLED: kde-more.md K32: the Disabled Window, the same colour
    // `list.highlight`, `sidebar.item`, `tag.container`, `progress_bar.fill` DISABLED: kde-more.md
    // K222, K223 (measured): the Disabled Highlight
    disabled_highlight: srgb8(0x1f21_24ff),
    // `card.border.color`: platform-facts.md §2.26 border.color: linearInterpolation(backgroundColor,
    // textColor, frameContrast 0.2) of the View set (DefaultCardBackground.qml:70, :86-89;
    // colorutils.cpp:61-80), #3c4146
    card_border: srgb8(0x3c41_46ff),
    // `card.container` second shadow: kde-more.md K14: as in the light scheme, of the View set's
    // #141618, computed (4672, 5140, 5607) in Qt's 16 bits at 0.6, as Qt's raster lays it: the
    // premultiplied source (11, 12, 13) at 153 ([`card_shade_of`])
    card_shade: premultiplied8(0x0b0c_0d99),
    // `expander.arrow_color`, `menu.submenu_arrow`: kde.md D9, U23; kde-more.md K43: as in the
    // light scheme, mix(WindowText, Window, 0.15)
    arrow: srgb8(0xdbdb_dcff),
    // `menu.submenu_arrow` DISABLED: kde-more.md K43: as in the light scheme, computed in Qt's
    // 16 bits: #5d5f61
    arrow_disabled: srgb8(0x5d5f_61ff),
    // `input.step_arrow`: kde-more.md K46: as in the light scheme, mix(Text, Base, 0.15); measured
    // #d9dada
    spin_arrow: srgb8(0xd9da_daff),
    // `input.step_arrow` DISABLED: kde-more.md K46's measured line: #555658, as in the light
    // scheme, computed in Qt's 16 bits
    spin_arrow_disabled: srgb8(0x5556_58ff),
    // `tree.branch_line`, `tree.branch_line_disabled`: kde-more.md K1307 (measured): as in the
    // light scheme
    tree_line: srgb8(0x4e50_51ff),
    tree_line_disabled: srgb8(0x2628_2aff),
    // `list.row` alternate, DISABLED: kde-more.md K222 (measured): as in the light scheme, the
    // Disabled group's AlternateBase (BreezeDark.colors at breeze v6.8.4)
    list_alternate_row_disabled: srgb8(0x1c1e_20ff),
    // `list.highlight` and `sidebar.item` DISABLED, selected and hovered: kde-more.md K222
    // (measured), in Qt's 16 bits as in the light scheme: 8-bit arithmetic gives #222428;
    // `list.item_focus` DISABLED: kde-more.md K275 (1), (5) (measured)
    list_selected_disabled_hover: srgb8(0x2225_28ff),
    // `list.highlight` and `sidebar.item` selected and hovered in a view without the focus:
    // kde-more.md K307 (measured), in Qt's 16 bits as in the light scheme: 8-bit arithmetic gives
    // #1e475d
    list_selected_unfocused_hover: srgb8(0x1e48_5eff),
    // `list.grid_color_disabled`: kde-more.md K222, K226 (measured), as in the light scheme
    list_grid_disabled: srgb8(0x1b1d_20ff),
    // `calendar.refused_day_hover_fill`: kde-more.md K236 (measured), as in the light scheme
    refused_day_hover: srgb8(0x1517_19ff),
    // `scrollbar.thumb` DISABLED, the pointer off and on the bar: kde-more.md K222 (measured), as
    // in the light scheme
    scrollbar_thumb_disabled: srgb8(0x2c2e_31ff),
    scrollbar_thumb_disabled_bar_hover: srgb8(0x3133_36ff),
    // `tab.tab` DISABLED: kde-more.md K222 (measured), in Qt's 16 bits as in the light scheme: 8-bit
    // arithmetic gives #1a1c1e
    tab_disabled: srgb8(0x191c_1eff),
    // `group_box.container` DISABLED: kde-more.md K222 (measured), as in the light scheme
    group_box_disabled: srgb8(0x1b1e_20ff),
    // `button.body` DISABLED, the default and the checked button: kde-more.md K223 (measured), as in
    // the light scheme
    button_disabled_default: srgb8(0x2528_2cff),
    button_disabled_default_frame: srgb8(0x2a2d_30ff),
    button_disabled_checked: srgb8(0x3033_36ff),
    // `switch.track` and `switch.thumb`, `tag.container` and `breadcrumb.container` lines DISABLED,
    // hovered: kde-more.md K223 (measured), as in the light scheme (BreezeDark.colors at breeze
    // v6.8.4)
    button_decoration_hover_disabled: srgb8(0x2e55_6bff),
    window_decoration_hover_disabled: srgb8(0x2850_65ff),
    decoration_hover_disabled: srgb8(0x2148_5dff),
    // `input.placeholder` and `text_area.placeholder` DISABLED: kde-more.md K223 (measured), as in
    // the light scheme
    placeholder_disabled: srgb8(0x4246_4aff),
    // `progress_bar.fill` DISABLED: kde-more.md K223 (measured), as in the light scheme
    progress_fill_disabled: srgb8(0x1e21_24ff),
    // `card.container` DISABLED: kde-more.md K223: as in the light scheme, the line measured, the
    // second shadow computed, (4454, 4900, 5345) in Qt's 16 bits, the premultiplied source (10,
    // 11, 12) at 153, over Window #202326 the measured #17191b
    card_border_disabled: srgb8(0x2123_26ff),
    card_shade_disabled: premultiplied8(0x0a0b_0c99),
    frame_contrast: FRAME_CONTRAST_DEFAULT,
    contrast: BREEZE_CONTRAST,
    change_selection_color: CHANGE_SELECTION_COLOR_DEFAULT,
    disabled_effects: BREEZE_DISABLED_EFFECTS,
    tools_area_drawn: true,
    wm_frames: None,
    wm_title_foregrounds: None,
    header_group: true,
    // `close_negative`: kde-more.md K1150 (measured, probe Q60): `[Colors:Header][Inactive]
    // ForegroundNegative`; K1125: #da4453 in BreezeDark's groups but Selection
    close_negative: Some(srgb8(0xda44_53ff)),
    title_text_invalid: [false; 2],
    invalid_title_ink: [None; 2],
    title_bar_unread: [false; 2],
    title_text_unread: [false; 2],
    header_background_unread: [false; 2],
    header_foreground_unread: [false; 2],
    view_foreground_unread: false,
    header_from_window: false,
};

/// The UI font's family.
// `defaults.font.family`: platform-facts.md (§1.3.1): [General] font, Breeze default Noto Sans,
// 10pt, 400 (kfontsettingsdata.cpp)
pub(crate) const FONT_FAMILY: &str = "Noto Sans";

/// The UI font's size, in points.
// `defaults.font.size`: [General] font's default, 10pt (kfontsettingsdata.cpp:47,
// plasma-integration v6.8.2)
const FONT_SIZE_PT: f32 = 10.0;

/// The UI font's weight.
// `defaults.font.weight`: [General] font's default, QFont::Normal, 400 (kfontsettingsdata.cpp:47,
// plasma-integration v6.8.2; qfont.h:69, qtbase v6.12.0)
const FONT_WEIGHT: u16 = 400;

/// The monospace font's family.
// `defaults.mono_font.family`: platform-facts.md (§1.3.1): [General] fixed, Breeze default Hack,
// 10pt, 400 (kfontsettingsdata.cpp)
pub(crate) const MONO_FAMILY: &str = "Hack";

/// The monospace font's size, in points.
// `defaults.mono_font.size`: [General] fixed's default, 10pt (kfontsettingsdata.cpp:48,
// plasma-integration v6.8.2)
const MONO_SIZE_PT: f32 = 10.0;

/// The monospace font's weight.
// `defaults.mono_font.weight`: [General] fixed's default, QFont::Normal, 400
// (kfontsettingsdata.cpp:48, plasma-integration v6.8.2; qfont.h:69, qtbase v6.12.0)
const MONO_WEIGHT: u16 = 400;

/// The line height, a multiple of the font size, for text at a size no
/// style gives; every style states its own line ([`text_line_px`]).
// `defaults.line_height`: platform-facts.md (§2.1.1): Noto Sans sTypo metrics, (1069+293+0)/1000
const LINE_HEIGHT: f32 = 1.36;

/// The UI font's face's line metrics, Noto Sans': 1000 units per em, Qt's
/// ascent 1069 and descent 293.
// platform-facts.md (§2.1.1): Noto Sans sTypo 1069, 293, 1000 units per em; kde-more.md K175:
// Noto Sans 2.015 has `USE_TYPO_METRICS` set, so Qt takes the typo values
// (kde-measure/design-run-4/tables_x1.txt)
const FONT_FACE: FaceLineMetrics = FaceLineMetrics::new(1000, 1069, 293);

/// The monospace font's face's line metrics, Hack's: 2048 units per em, Qt's
/// ascent 1901 and descent 483.
// kde-more.md K175: Hack 3.003 has no `USE_TYPO_METRICS`, so Qt takes OS/2's win values 1901,
// 483, equal to its `hhea` (kde-measure/design-run-4/tables_x1.txt)
const MONO_FACE: FaceLineMetrics = FaceLineMetrics::new(2048, 1901, 483);

/// Whether a font's pixel size is rounded to a whole number.
// `defaults.font_whole_pixels`: platform-facts.md (§2.1.1): font_whole_pixels, Qt rounds a point
// size's pixel size to hundredths, then to a whole number, halves up, before the scale
// (qfontdatabase.cpp:2865-2869 at qtbase v6.12.0; measured)
const FONT_WHOLE_PIXELS: bool = true;

/// The caption's size, in points.
// `text_scale.caption.size`: platform-facts.md (§2.19): smallestReadableFont, default 8pt, 400
const CAPTION_SIZE_PT: f32 = 8.0;

/// The caption's weight.
// `text_scale.caption.weight`: [General] smallestReadableFont's default, QFont::Normal, 400
// (kfontsettingsdata.cpp:53, plasma-integration v6.8.2; qfont.h:69, qtbase v6.12.0)
const CAPTION_WEIGHT: u16 = 400;

/// A section heading's size, in points.
// `text_scale.section_heading.size`: platform-facts.md (§2.19): Kirigami Heading level 2, the 10pt
// body × 1.20 = 12, Font.Normal (kirigami 8319acc, controls/Heading.qml:20-21,35)
const HEADLINE_SIZE_PT: f32 = 12.0;

/// A section heading's weight.
// `text_scale.section_heading.weight`: Kirigami Heading's Font.Normal, 400, for its default
// Heading.Type.Normal (controls/Heading.qml:35, templates/Heading.qml:89, kirigami v6.31.0)
const HEADLINE_WEIGHT: u16 = 400;

/// A dialog title's size, in points.
// `text_scale.dialog_title.size`: platform-facts.md (§2.19): Kirigami Heading level 1, the 10pt
// body × 1.35 = 13.5, Font.Normal (kirigami 8319acc, controls/Heading.qml:17-18,35)
const TITLE1_SIZE_PT: f32 = 13.5;

/// A dialog title's weight.
// `text_scale.dialog_title.weight`: Kirigami Heading's Font.Normal, 400, for its default
// Heading.Type.Normal (controls/Heading.qml:35, templates/Heading.qml:89, kirigami v6.31.0)
const TITLE1_WEIGHT: u16 = 400;

/// Kirigami `Heading` level 1 (the default level): the body font's point size
/// times this (kirigami `8319acc`, `src/controls/Heading.qml:17-18,32`; 0.7.2's
/// `kde/fonts.rs`).
// `text_scale.dialog_title.size`: platform-facts.md (§2.19); kde-more.md K475 (measured): 1.35
const HEADING_LEVEL_1_FACTOR: f32 = 1.35;

/// Kirigami `Heading` level 2: the body font's point size times this
/// (kirigami `8319acc`, `src/controls/Heading.qml:20-21,32`; 0.7.2's
/// `kde/fonts.rs`).
// `text_scale.section_heading.size`: platform-facts.md (§2.19); kde-more.md K475 (measured): 1.2
const HEADING_LEVEL_2_FACTOR: f32 = 1.20;

/// Kirigami `Heading`'s weight for its default `type: Heading.Type.Normal`
/// (kirigami `8319acc`, `src/templates/Heading.qml:89`): `Font.Normal`, CSS
/// 400 (`src/controls/Heading.qml:35`; 0.7.2's `kde/fonts.rs`).
// `text_scale.section_heading.weight`, `text_scale.dialog_title.weight`: platform-facts.md (§2.19):
// `Font.Normal` (400)
const HEADING_WEIGHT: u16 = 400;

/// The default corner radius.
// `defaults.border.corner_radius`: kde.md U25: `Frame_FrameRadius = 5` (breezemetrics.h:42 at
// breeze v6.8.2); Kirigami's `cornerRadius(5)` (units.cpp:46 at kirigami v6.31.0)
const CORNER_RADIUS: f32 = 5.0;

/// The large corner radius.
// `defaults.border.corner_radius_lg`: kde.md U26: KDE has no larger radius; each surface the
// preset gives it is 5: the window's `Frame_FrameRadius` 2.5 times `smallSpacing` 2
// (breeze.h:29, breezedecoration.cpp:875 at breeze v6.8.2), the dialog's
// `Kirigami.Units.cornerRadius` (Dialog.qml:75 at kirigami v6.31.0), the menu's
// (breezehelper.cpp:568 at breeze v6.8.2)
const CORNER_RADIUS_LG: f32 = 5.0;

/// The default border width.
// `defaults.border.line_width`: kde.md U27; probe FP (kde-more.md K215's parts recorded,
// `kde-measure/batch/frame-pen-rows.md`, rules 1 and 2): of the K215 parts recorded, 12 are
// stroked with a pen of 1.0 (the line edit, the text area, K162's framed view, the combo box's
// list, the group box, the menu, the tooltip, the list's and side bar's rows, the menu's and the
// combo list's items) and 11 with `PenWidth::Frame` 1.001 ([`FRAME_PEN`]); the default follows
// the 1.0 frames, and Qt Quick's, Kirigami's and KWin's lines are 1 (K216)
const BORDER_WIDTH: f32 = 1.0;

/// The pen of the frames Breeze strokes with `PenWidth::Frame`: a push
/// button's, a tool button's, a combo box's field and a check box's box.
// `button.body`, `toolbar.button`, `combo_box.field`, `checkbox.indicator` stroke width: probe FP
// (`kde-measure/batch/frame-pen-rows.md`, rule 1: recorded at scales 1 and 0.75, the pen 1.001
// on the path, its path 1.5015 inside the widget, the check box's 2.5005 inside its 20 px cell);
// platform-facts.md (§2.3) "Frame/border width | `PenWidth::Frame` | 1.001px" (breezemetrics.h
// at breeze v6.8.4)
const FRAME_PEN: f32 = 1.001;

/// The radius of the path Breeze strokes a frame on, its rows' and its
/// menu items' too.
// `combo_box.field`, `tab.tab`, `menu.item`, `list.row` corners: kde.md B11; kde-more.md K442: 4.5
// is the pen's centre line; probe FP (`kde-measure/batch/frame-pen-rows.md`, rule 4): the path
// radius 4.5 recorded for every frame and row, at scales 1 and 0.75 (`Frame_FrameRadius` 5 less
// half a pixel)
const FRAME_PATH_RADIUS: f32 = 4.5;

/// How far inside its outline the path of a push button's, a tool
/// button's and a combo box field's frame lies: the 1.001 pen's centre
/// line ([`PartStyle::stroke_inset`](crate::PartStyle::stroke_inset)).
// `button.body`, `toolbar.button`, `combo_box.field` stroke_inset: probe FP (rule 3): the path
// 1.5015 inside the widget at scales 1 and 0.75, less the margin 1 ([`BUTTON_MARGIN`]): 0.5015;
// reviews/design-pen-inset.md §4.2
const FRAMED_CONTROL_PATH_INSET: f32 = 0.5015;

/// How far inside its outline the path of a frame stroked with a pen of 1
/// lies: a line edit's, a text area's, a view's, a combo box's list, a
/// group box's, a menu's and a tooltip's frame, a list's and a side bar's
/// row and a menu's item.
// `input.field`, `text_area.field`, `list.container`, `combo_box.list`, `group_box.container`,
// `menu.panel`, `tooltip.panel`, `list.highlight`, `sidebar.item`, `menu.item` stroke_inset: probe
// FP: the path 0.5005 inside the widget (the rows' 1.5005 inside the row less their margin 1, the
// menu item's 0.5005 inside the action's rectangle), at scales 1 and 0.75; design-pen-inset.md §4.2
const FRAME_PATH_INSET: f32 = 0.5005;

/// How far inside its box the path of a slider's and a progress bar's
/// groove and fill lies.
// `slider.track`, `slider.active_track`, `progress_bar.track`, `progress_bar.fill` stroke_inset:
// probe FP: the 1.001 pen's path 0.5 inside the groove's rectangle at scales 1 and 0.75 (kde.md
// B1 to B3's `adjust(0.5, …)`); design-pen-inset.md §4.2; kde-more.md K910 (measured, probe Q40):
// the filled part's line fits a stroke centred 0.5 inside the edge at 1 and 2
const GROOVE_PATH_INSET: f32 = 0.5;

/// How far inside its 16 px box the path of a radio button's circle lies.
// `radio.indicator` stroke_inset: probe FP: the 1.001 pen's path 2.5 inside the 20 px cell, the box
// 2 inside it, so 0.5 inside the box, radius 7.5; design-pen-inset.md §4.2
const RADIO_PATH_INSET: f32 = 0.5;

/// The radius of the outline of a push button's, a tool button's and a
/// combo box field's frame: the path's radius and its inset.
// `button.body`, `toolbar.button`, `combo_box.field` corners: [`FRAME_PATH_RADIUS`] +
// [`FRAMED_CONTROL_PATH_INSET`] (design-pen-inset.md §4.2)
const FRAME_OUTLINE_RADIUS: f32 = FRAME_PATH_RADIUS + FRAMED_CONTROL_PATH_INSET;

/// The radius of the outline of a frame stroked with a pen of 1, and of a
/// list's, a side bar's and a menu's row: the path's radius and its inset.
// the parts of [`FRAME_PATH_INSET`] corners: [`FRAME_PATH_RADIUS`] + [`FRAME_PATH_INSET`]
// (design-pen-inset.md §4.2)
const FRAME_RADIUS: f32 = FRAME_PATH_RADIUS + FRAME_PATH_INSET;

/// The default border opacity.
// `defaults.border.opacity`: kde.md U28: frameContrast's default 0.2 (kcolorscheme.cpp:532 at
// v6.31.0; breezehelper.cpp:105 at breeze v6.8.2)
const BORDER_OPACITY: f32 = 0.2;

/// Whether surfaces cast shadows.
// `defaults.border.shadow_enabled`: kde.md U29: Breeze gives menus, tooltips and windows a shadow
// (breezeshadowhelper.cpp:261, :267, :283; breezestyle.cpp:4732-4734 at breeze v6.8.2)
const SHADOW_ENABLED: bool = true;

/// The opacity of a disabled widget drawn as one group.
// `defaults.disabled_opacity`: platform-facts.md (§2.1.6): 1.0, Breeze dims a disabled control by
// its colours alone
const DISABLED_OPACITY: f32 = 1.0;

/// The focus ring's width.
// `defaults.focus_ring_width`: platform-facts.md (§2.1.5): focus_ring_width and focus_ring_offset:
// the band is PM_FocusFrameHMargin, 2, wide, and runs from 1 px inside the widget's rectangle to 1
// px outside it (breezestyle.cpp:737-739, :6642-6651 at breeze f0b1d75)
const FOCUS_RING_WIDTH: f32 = 2.0;

/// The focus ring's offset from the part's edge.
// `defaults.focus_ring_offset`: platform-facts.md (§2.1.5): focus_ring_offset: −1, the band from 1
// px inside the widget's rectangle to 1 px outside it (breezestyle.cpp:6642-6651 at breeze
// f0b1d75)
const FOCUS_RING_OFFSET: f32 = -1.0;

/// Whether the focus ring is shown only for keyboard focus.
// `defaults.focus_ring_keyboard_only`: platform-facts.md (§2.1.5): focus_ring_keyboard_only: drawn
// only after a focus change from the keyboard (breezestyle.cpp:1649-1652 at breeze f0b1d75)
const FOCUS_RING_KEYBOARD_ONLY: bool = true;
/// Whether a ring the keyboard showed is there again with its window.
// `focus_ring.returns_with_window`: kde-more.md K949, K1009, K1010 (measured): the focus the window's
// activation gives back has `ActiveWindowFocusReason`, and no ring
const FOCUS_RING_RETURNS: bool = false;
/// Whether a ring the keyboard showed stays when its control is pressed.
// `focus_ring.kept_at_press`: kde-more.md K949, K961 (measured, every widget that has the ring): kept
// when a click follows the Tab, as the press leaves the focus and its reason as they are
const FOCUS_RING_KEPT_AT_PRESS: bool = true;

/// The focus band's offset from a check box's box and a radio button's
/// circle: none, the band lies outside them.
// `checkbox.indicator`, `radio.indicator` focus: backlog 558, 5875; kde-more.md K139; S §2.3:
// `drawFocusFrame` takes
// `SE_CheckBoxIndicator` / `SE_RadioButtonIndicator`, the 20 px cell, `adjust(2, 2, -2, -2)` for
// its inner edge, the 16 px box, and `PM_FocusFrameHMargin` 2 outside it (breezestyle.cpp
// `Style::drawFocusFrame`, `pixelMetric` at breeze v6.8.4; qcommonstyle.cpp `subElementRect` at
// qtbase v6.12.1)
const INDICATOR_FOCUS_OFFSET: f32 = 0.0;

/// The radius of the focus band's inner edge round a check box's box.
// `checkbox.indicator` focus corners: kde-more.md K139: `drawFocusFrame`'s `innerRadius = Metrics::Frame_FrameRadius`
// 5, the outer edge 7 (breezestyle.cpp `Style::drawFocusFrame`, breezemetrics.h at breeze v6.8.4)
const CHECKBOX_FOCUS_RADIUS: f32 = 5.0;

/// The focus band's offset from a push button's and a combo box's visible
/// box: none, the band lies outside it.
// `button.body`, `combo_box.field` focus: kde-more.md K139 (the band `PM_FocusFrameHMargin` 2
// wide): `drawFocusFrame` takes a `QPushButton`'s and a `QComboBox`'s rectangle less 1 a side for
// the band's inner edge, and the box lies 1 inside it ([`BUTTON_MARGIN`]; the frame's 1.001 pen
// lies [`FRAMED_CONTROL_PATH_INSET`] inside the box) (breezestyle.cpp `Style::drawFocusFrame`,
// `drawComboBoxComplexControl` at breeze v6.8.4); kde-more.md K904, K905 (measured, probe Q40, a
// `QPushButton` and a plain `QComboBox` focused by Tab, light and dark, 1 and 2): the band 2 px
// from 1 outside the widget to the frame at x 1, so its inner edge on the box's edge, the box 1
// inside the widget, and nothing changed inside the frame (no inner line)
const BUTTON_FOCUS_OFFSET: f32 = 0.0;

/// The radius of the focus band's inner edge round a push button and a
/// combo box.
// `button.body`, `combo_box.field` focus corners: kde-more.md K139 (`Frame_FrameRadius` inside):
// `drawFocusFrame` rounds the inner edge of a `QPushButton`'s and a `QComboBox`'s band, the
// widget's rectangle less 1 a side, by `innerRadius = Metrics::Frame_FrameRadius` 5, the outer
// edge by 7 (breezestyle.cpp `Style::drawFocusFrame`, breezemetrics.h at breeze v6.8.4);
// kde-more.md K904, K905 (measured, probe Q40): the band's centre line radius 6 by fit,
// concentric with the frame's 4.5, so its inner edge 5; K948 (measured, probe Q42, the paint
// commands): the band's inner edge radius 5 and its outer 7 at every scale, for the plain and the
// editable combo box and the line edit alike
const BUTTON_FOCUS_RADIUS: f32 = 5.0;

/// The focus band's offset from a field that is the whole widget, an
/// editable combo box's and a line edit's: its inner edge 1 inside it.
// `combo_box.edit_focus`, `input.field` focus: kde-more.md K948 (measured, probe Q42, the
// `QFocusFrame`'s paint commands replayed against the grab, an editable and a plain `QComboBox`
// and a `QLineEdit` of one size, light 1, 1.25, 1.5 and 2, dark 1): one even-odd band from 1
// outside the widget's rectangle to 1 inside it, the same logical path for the three widgets at
// every scale; the field's frame line at x 0 lies under the band's inner column
const FIELD_FOCUS_OFFSET: f32 = -1.0;

/// The focus band's offset from a slider's 18 px handle: its inner edge on
/// the outline's centre line.
// `slider.thumb` focus: backlog 558, 5875; kde-more.md K139; S §2.3: `pathForSliderHandleFocusFrame` insets the 20 px
// handle cell by 1 and then by half `PenWidth::Frame` 1.001 for the inner circle, 16.999, and adds
// `PM_FocusFrameHMargin` 2 for the outer: -0.5005 from the 18 px handle, half the handle's pen
// ([`SLIDER_THUMB_BORDER_WIDTH`]) (breezehelper.cpp `Helper::pathForSliderHandleFocusFrame`,
// breezestyle.cpp `Style::drawFocusFrame` at breeze v6.8.4)
const SLIDER_THUMB_FOCUS_OFFSET: f32 = -SLIDER_THUMB_BORDER_WIDTH / 2.0;

/// The icon set.
// `icon_set`: Breeze Icons, a freedesktop.org icon theme (README.md:3, breeze-icons v6.31.0);
// kde-more.md K985 (measured, probe Q44): KDE's Qt loads kdeglobals' `[Icons] Theme` by name
// (`themeName` breeze, breeze-dark under Breeze Dark's kdeglobals, fallback breeze) from the XDG
// data folders' `icons`, a freedesktop.org theme lookup
const ICON_SET: IconSet = IconSet::Freedesktop;

/// The icon theme whose icons Qt draws where kdeglobals' `[Icons] Theme` is
/// written empty (`SystemOverrides::kde_icon_theme_empty`), in their files'
/// own colours.
// `icons.theme`, `icons.follows_scheme` under an empty `Theme=`: kde-more.md K548 (measured): Qt
// reports `hicolor` and its fallback `breeze` in every run; K726 (measured, probe Q29, dark): the
// monochrome icons drawn #232629 on the window's #202326, breeze's own glyphs, whose pixmaps
// differ from breeze-dark's, where `Theme=breeze`, `Theme=breeze-dark` and no line all draw the
// same #fcfcfc glyphs; the light scheme under an empty `Theme=` not measured
const EMPTY_ICON_THEME_FALLBACK: &str = "breeze";

/// The pointer's theme where the machine's files name none.
// `layout.cursor_theme`: kde-more.md K1291 (measured): Breeze's global themes, the light, the dark
// and the twilight one, all write `cursorTheme=breeze_cursors` into `kdedefaults/kcminputrc`; with
// no file at all KWin draws the theme named `default`, which is no theme of KDE's
const CURSOR_THEME: &str = "breeze_cursors";

/// The pointer's size where the machine's files name none.
// `layout.cursor_size_px`: kde-more.md K1291 (measured): KWin draws its pointer at 24, with no
// file and with `cursorTheme=breeze_cursors` alone, as Breeze's global themes write no size
const CURSOR_SIZE: f32 = 24.0;

/// A toolbar icon's size.
// `defaults.icon_sizes.toolbar`: platform-facts.md (§2.1.8): KIconLoader's MainToolbar 22, Small
// 16, Desktop 48, Dialog 32 and Panel 48, Breeze's sizes
const ICON_TOOLBAR: f32 = 22.0;

/// A small icon's size.
// `defaults.icon_sizes.small`: SmallDefault=16 (commonthemeinfo.theme.in:14, breeze-icons v6.31.0)
const ICON_SMALL: f32 = 16.0;

/// A large icon's size.
// `defaults.icon_sizes.large`: DesktopDefault=48 (commonthemeinfo.theme.in:8, breeze-icons v6.31.0)
const ICON_LARGE: f32 = 48.0;

/// A dialog icon's size.
// `defaults.icon_sizes.dialog`: DialogDefault=32 (commonthemeinfo.theme.in:18, breeze-icons
// v6.31.0)
const ICON_DIALOG: f32 = 32.0;

/// A panel icon's size.
// `defaults.icon_sizes.panel`: PanelDefault=48 (commonthemeinfo.theme.in:16, breeze-icons v6.31.0)
const ICON_PANEL: f32 = 48.0;

/// The space between widgets.
// `layout.widget_gap`: kde.md U30: `Layout_DefaultSpacing = 6` (breezemetrics.h:47,
// breezestyle.cpp:761-764 at breeze v6.8.2; measured)
const WIDGET_GAP: f32 = 6.0;

/// A container's margin.
// `layout.container_margin`: kde.md U31: `Layout_ChildMarginWidth = 6` (breezemetrics.h:46,
// breezestyle.cpp:757 at breeze v6.8.2; measured)
const CONTAINER_MARGIN: f32 = 6.0;

/// A window's margin.
// `layout.window_margin`: kde.md U32: `Layout_TopLevelMarginWidth = 10` (breezemetrics.h:45,
// breezestyle.cpp:751 at breeze v6.8.2; measured)
const WINDOW_MARGIN: f32 = 10.0;

/// The space between sections.
// `layout.section_gap`: kde.md U33, kde-more.md O7: `largeSpacing * 2` = 16 above a section's
// header (FormLayout.qml at kirigami v6.33.0)
const SECTION_GAP: f32 = 16.0;

/// The delay before a tooltip shows, in milliseconds.
// `tooltip.show_delay`: platform-facts.md (§2.7): Qt's m_toolTipWakeUpDelay{700} for
// SH_ToolTip_WakeUpDelay (qstylehints_p.h:45; qcommonstyle.cpp:5351-5356)
const TOOLTIP_SHOW_MS: u32 = 700;

/// The caret's visible half of a blink, in milliseconds.
// `input.caret_blink_on`: platform-facts.md (§2.4): half Qt's cursor flash time, 1000 where
// CursorBlinkRate is unset (khintssettings.cpp:79-80 at plasma-integration 6.8.2;
// qwidgetlinecontrol.cpp:1497-1509 at qtbase 6.12.0)
const CARET_BLINK_ON_MS: u32 = 500;

/// The caret's hidden half of a blink, in milliseconds.
// `input.caret_blink_off`: platform-facts.md (§2.4): the other half, hidden
const CARET_BLINK_OFF_MS: u32 = 500;

/// The caret's width, an upright bar.
// `caret.width`, `caret.shape`: kde-more.md K73: KDE sets no width, so Qt's 1 counts, an upright
// bar as high as the line; Qt Quick's is 1 as well (qplatformtheme.cpp `TextCursorWidth`,
// qcommonstyle.cpp `PM_TextCursorWidth` at qtbase v6.12.1; qquicktextinput.cpp
// `cursorRectangle` at qtdeclarative v6.12.1)
const CARET_WIDTH: f32 = 1.0;

/// Whether a focused read-only field draws the caret.
// `caret.shown_in_read_only`: kde-more.md K803 (measured, probe Q36, a read-only `QLineEdit` and
// `QTextEdit` focused by a click, xcb, light and dark, scales 1 and 2): no caret over 6 s, the
// field's inside equal to the field unfocused, 8 of 8 captures a widget
const CARET_SHOWN_IN_READ_ONLY: bool = false;

/// How long a tooltip stays, in milliseconds.
// `timings.tooltip_hide_ms`: kde-more.md K82: a Qt Widgets tooltip hides after 10,000 ms, 40 more
// for each character beyond 100 (qtooltip.cpp `restartExpireTimer` at qtbase v6.12.1)
const TOOLTIP_HIDE_MS: u32 = 10_000;

/// The time a tooltip stays longer for each character of a long text.
// `timings.tooltip_hide_per_char`: kde-more.md K82: 40 ms for each character beyond 100, the
// length the plain text's in UTF-16 code units (qtooltip.cpp `QTipLabel::restartExpireTimer`:
// `10000 + 40 * qMax(0, textLength - 100)`, `textLength` a `QString`'s size, at qtbase v6.12.1)
const TOOLTIP_HIDE_PER_CHAR: TooltipCharTime = TooltipCharTime {
    ms: 40,
    after_chars: 100,
};

/// The time within which a further tooltip shows at once, in milliseconds.
// `timings.tooltip_reshow_ms`: kde-more.md K82, K98: 2000 ms, counted from the moment the last
// tooltip was shown (qapplication.cpp, the wake-up branch of `timerEvent`; qtooltip.cpp
// `hideTip` at qtbase v6.12.1)
const TOOLTIP_RESHOW_MS: u32 = 2000;

/// The delay before a hovered submenu opens, in milliseconds.
// `timings.menu_hover_open_ms`: kde-more.md K83: `SH_Menu_SubMenuPopupDelay` 150 (breezestyle.cpp
// at breeze v6.8.4)
const MENU_HOVER_OPEN_MS: u32 = 150;

/// How long an open submenu stays after the pointer left its row for another
/// row, in milliseconds.
// `timings.menu_hover_close_ms`: kde-more.md K225 (measured):
// `SH_Menu_SubMenuSloppyCloseTimeout` 300 (kstyle.cpp `KStyle::styleHint` at frameworkintegration
// v6.33.0; qmenu_p.h `QMenuSloppyState` at qtbase v6.12.1)
const MENU_HOVER_CLOSE_MS: u32 = 300;

/// How long after the press a spin box's held arrow steps again, in
/// milliseconds.
// `timings.spin_repeat_delay_ms`: kde-more.md K243 (measured):
// `SH_SpinBox_ClickAutoRepeatThreshold` 500 (qcommonstyle.cpp `styleHint` at qtbase v6.12.1, which
// breezestyle.cpp `styleHint` leaves at breeze v6.8.4)
const SPIN_REPEAT_DELAY_MS: u32 = 500;

/// The interval of a held spin box arrow's further steps, in milliseconds.
// `timings.spin_repeat_interval_ms`: kde-more.md K243 (measured): `SH_SpinBox_ClickAutoRepeatRate`
// 150 (qcommonstyle.cpp `styleHint` at qtbase v6.12.1, which breezestyle.cpp `styleHint` leaves at
// breeze v6.8.4)
const SPIN_REPEAT_INTERVAL_MS: u32 = 150;

/// What a list or a table view waits beyond the double-click interval before
/// it scrolls a pressed, partly shown row whole, in milliseconds.
// `timings.row_reveal_extra_ms`: kde-more.md K503 (probe Q6, real input, measured): the scroll
// comes on a coarse Qt timer of the interval + 100 ms started at the press, at the intervals 250,
// 400 and 900 (333 to 371, 475 to 527 and 950 to 1052 ms after the press); K362 (counted from the
// press)
const ROW_REVEAL_EXTRA_MS: u32 = 100;

/// When a mnemonic's line shows where `breezerc` states no `[Style]
/// MnemonicsMode` the reader reads.
// `typography.mnemonic_underline`: kde-more.md K593 (probe M, measured): with breezerc absent,
// `MnemonicsMode=MN_AUTO` and an unknown value alike, the line shows on the menu bar's titles and
// an open menu's entries only while Alt is held
const MNEMONIC_UNDERLINE: MnemonicUnderline = MnemonicUnderline::WhileAltHeld;

/// The double-click interval where the desktop states none, in milliseconds.
// `timings.double_click_ms`: kde-more.md K83: 400 (khintssettings.cpp at plasma-integration
// v6.8.4)
const DOUBLE_CLICK_MS: u32 = 400;

/// The distance a press moves to start a drag where the desktop states none.
// `timings.drag_threshold_px`: kde-more.md K83: 10 px (khintssettings.cpp at plasma-integration
// v6.8.4); probe Q8 (K521, measured): `startDragDistance` 10 with no `[KDE] StartDragDist`;
// probe Q10 (K544, measured): a list's drag starts at a move greater than the distance, 11 px at 10
const DRAG_THRESHOLD_PX: f32 = 10.0;

/// How far the pointer may move between the presses of a double click, on
/// each axis, where `QT_DBL_CLICK_DIST` states none.
// `timings.double_click_distance_px`: probe Q8 (K522, K523, measured): Qt's
// `mouseDoubleClickDistance` reads 5 under Plasma's platform theme with no key and under each of
// `[KDE] DoubleClickDistance`, `DoubleClickDist`, `StartDragDist`, `StartDragDistance` and
// `DndBehavior` at 2, 5 and 12, and no Plasma `.kcfg` names a double-click distance; real presses
// on a list row 200 ms apart: a double click up to 5 px apart (25 of 25), none from 6 px (0 of 20);
// probe Q10 (K541 to K543, measured): a limit per axis ((4, 4) and (0, 5) a double click, (0, 6)
// and (6, 0) none), in logical pixels (10 device px at scale 2, 11 none), no `kcminputrc` key tried
// changes it, `QT_DBL_CLICK_DIST` does (the reader's)
const DOUBLE_CLICK_DISTANCE_PX: f32 = 5.0;

/// The steps Breeze shows its control animations in, where `breezerc` states
/// none ([`breeze_steps`]).
// kde-more.md K49: breeze.kcfg `AnimationSteps` 10, `AnimationData::digitize` (`floor(value *
// steps) / steps`) (breezeanimationdata.h at breeze v6.8.4; measured, design run 8 and 9: 0.1,
// 0.3, 0.5, 0.6, 0.8, 1 at Qt's 16.7 ms tick, and back the same); K516 (measured): the key
// sets them, 5, 10 and 20 on a check box's and a field's fades; K524, K525 (measured): on a
// push button's leaving fades too, the falling value rounded down, fitted to the recorded frames;
// K722 (measured, probe Q29): a scroll bar's handle, a header section and a spin box's arrow fade
// in multiples of 1 / steps, a tool button's hover comes at once and its leaving fade is stepped
const ANIMATION_STEPS: u16 = 10;

/// Breeze's animation of its Qt Widgets controls: 100 ms, linear, shown in
/// 10 steps, under the user's `AnimationDurationFactor`.
// `motion_tokens.fast`, the `transition` and the fades of the parts Breeze fades: kde-more.md K49,
// K50: breezerc `AnimationsDuration` 100, linear, shown in 10 steps; backwards the same
// (breeze.kcfg, breezeanimations.cpp `setupEngines`, breezeanimationdata.h `digitize` at breeze
// v6.8.4; qvariantanimation.cpp's default curve, linear, at qtbase v6.12.1)
const CONTROL_TRANSITION: Transition = Transition {
    duration_ms: 100,
    delay_ms: 0,
    timing: Timing::Steps(ANIMATION_STEPS),
};

/// Breeze's animation of a tab bar's tabs: 100 ms, linear, not stepped,
/// under the user's `AnimationDurationFactor`.
// `tab.tab` transition and fades: kde-more.md K198, K203: `TabBarData` runs its animations at
// `AnimationsDuration` 100 and does not digitize them (breezetabbardata.h, breezetabbardata.cpp at
// breeze v6.8.4; measured, design run 8 `out_m2_*` `tab_enter`: the hover fill at 0.18, 0.31,
// 0.51, 0.67, 0.85; design run 9 `out_q2b_*`: the focus line unstepped)
const TAB_BAR_TRANSITION: Transition = Transition {
    duration_ms: 100,
    delay_ms: 0,
    timing: Timing::Linear,
};

/// A part Breeze changes at once.
// `transition` of menu rows, menu bar titles, list rows, the progress bar's fill and a chosen
// tab: kde-more.md K51, K55, K57: no animation engine draws them (breezestyle.cpp
// `drawMenuItemControl`, `drawMenuBarItemControl`, `drawPanelItemViewItemPrimitive`,
// `progressBarContentsRect`, `drawTabBarTabShapeControl` at breeze v6.8.4)
const NO_TRANSITION: Transition = Transition {
    duration_ms: 0,
    delay_ms: 0,
    timing: Timing::Linear,
};

/// How a menu's and a tooltip's window appears: KWin's fading popups.
// `menu.panel`, `tooltip.panel` transition: kde-more.md K59: opacity 0 to 1 in 150 ms, linear
// (kwin fadingpopups/main.js at kwin v6.8.4, on by default)
const POPUP_TRANSITION: Transition = Transition {
    duration_ms: 150,
    delay_ms: 0,
    timing: Timing::Linear,
};

/// How a menu's, a tooltip's and a combo box list's window vanishes: KWin's
/// fading popups.
// `menu.exit_transition`, `tooltip.exit_transition`, `combo_box.list_exit_transition`:
// kde-more.md K59: opacity 1 to 0 in 600 ms, ease-out quart (`fadeOutDuration =
// animationTime(150) * 4`, `QEasingCurve.OutQuart`; kwin fadingpopups/main.js at kwin v6.8.4, on
// by default)
const POPUP_EXIT_TRANSITION: Transition = Transition {
    duration_ms: 600,
    delay_ms: 0,
    timing: Timing::QuartOut,
};

/// The busy indicator's fade as it starts and stops: 100 ms, ease-out cubic,
/// under the user's `AnimationDurationFactor` (the turn is not).
// `spinner.fade`: kde-more.md K68: `Behavior on opacity`, `Kirigami.Units.shortDuration`,
// Easing.OutCubic (BusyIndicator.qml at qqc2-desktop-style v6.33.0); ease-out cubic is exactly the
// Bézier curve (1/3, 1, 2/3, 1)
const SPINNER_FADE: Transition = Transition {
    duration_ms: 100,
    delay_ms: 0,
    timing: Timing::CubicBezier(1.0 / 3.0, 1.0, 2.0 / 3.0, 1.0),
};

/// A segment's change of fill and line: 100 ms, ease-out cubic.
// `segmented_control.segment` transition: kde-more.md K34: `shortDuration`, Easing.OutCubic (the
// two `Behavior`s of SegmentedButton.qml at kirigami-addons v1.16.2), and no delay, 0: the row's two
// `Behavior`s hold the duration and the easing; ease-out cubic is exactly the Bézier curve
// (1/3, 1, 2/3, 1)
const SEGMENT_TRANSITION: Transition = Transition {
    duration_ms: 100,
    delay_ms: 0,
    timing: Timing::CubicBezier(1.0 / 3.0, 1.0, 2.0 / 3.0, 1.0),
};

/// Kirigami's popover and dialog: 200 ms, ease-in-out quad, under the
/// user's `AnimationDurationFactor`.
// `motion_tokens.standard`, `popover.panel` transition, `dialog.entrance_transition`: kde-more.md
// K60, K62: `Kirigami.Units.longDuration` 200, Easing.InOutQuad, the same both ways (Popup.qml
// `enter`, `exit` at qqc2-desktop-style v6.33.0; Dialog.qml at kirigami v6.33.0; units.cpp at
// kirigami v6.33.0)
const KIRIGAMI_TRANSITION: Transition = Transition {
    duration_ms: 200,
    delay_ms: 0,
    timing: Timing::QuadInOut,
};

/// A switch's handle sliding: about 90 ms, speeding up to the half and
/// slowing down after it.
// `switch.thumb` transition: kde-more.md K54; S §2.5: at most 100 ms and at least 200 px a second
// over 18 px, so about 90 ms (computed in the row), ease-in-out quad (`QSmoothedAnimation::recalc`
// from rest) (SwitchIndicator.qml at qqc2-desktop-style v6.33.0; qquicksmoothedanimation.cpp at
// qtdeclarative v6.12.1)
const SWITCH_TRANSITION: Transition = Transition {
    duration_ms: 90,
    delay_ms: 0,
    timing: Timing::QuadInOut,
};

/// A movable tab bar's slide: about 250 ms, ease-in-out quad.
// `timings.tab_slide`: kde-more.md K1178 (measured, probe Q64, a movable `QTabBar`, light and
// dark, scale 1): the neighbour's slide fits InOutQuad alone, 36 of 36 within 1 px, the duration
// per case 241.7 to 258.3, 246.5 to 247.8 and 251.7 to 256.8 ms (run 1), 243.8 to 257.1, 247.4
// to 251.0 and 244.9 to 256.2 ms (run 2), 250 their round figure, the start within a 16 ms tick
// of the swap; K1179: the release slides hold 250 ms x distance / width in each of 9 groups
const TAB_SLIDE: Transition = Transition {
    duration_ms: 250,
    delay_ms: 0,
    timing: Timing::QuadInOut,
};

/// How far a dialog in the window rises as it enters.
// `dialog.entrance_distance`: kde-more.md K62: 36 px upwards, 2 x `gridUnit` 18 (Dialog.qml at
// kirigami v6.33.0)
const DIALOG_ENTRANCE_DISTANCE: f32 = 36.0;

/// The time within which the next tooltip shows quickly, and its delay then.
// `timings.tooltip_reshow_delay_ms`: kde-more.md K82, K98: within the 2000 ms window the next
// tooltip comes after 20 ms (qtooltip.cpp; qapplication.cpp `timerEvent`'s wake-up branch,
// `toolTipWakeUp` at qtbase v6.12.1)
const TOOLTIP_RESHOW_DELAY_MS: u32 = 20;

/// How long a tooltip stays after the pointer has left.
// `timings.tooltip_linger_ms`: kde-more.md K98: 300 ms (qtooltip.cpp `hideTip` at qtbase v6.12.1)
const TOOLTIP_LINGER_MS: u32 = 300;

/// The scrim behind a modal dialog drawn in the window.
// `colors.scrim`: kde-more.md K63: black at 0.3 over the window, Kirigami's and qqc2's dialog
// (Dialog.qml `QQC2.Overlay.modal` at kirigami v6.33.0 and qqc2-desktop-style v6.33.0)
const SCRIM: Color = Color::new(0.0, 0.0, 0.0, 0.3);

/// The colour of a misspelt word's wave.
// `colors.spelling_error`: kde-more.md K96; S §2.6: Sonnet in Qt Widgets, `Qt::red` #ff0000 unless
// the application sets one, in both schemes (sonnet highlighter.cpp)
const SPELLING_ERROR: Color = Color::new(1.0, 0.0, 0.0, 1.0);

/// One layer of black at `alpha`, `offset_y` down, `blur` wide, grown by
/// `spread`.
const fn black_layer(
    offset_x: f32,
    offset_y: f32,
    blur: f32,
    spread: f32,
    alpha: f32,
) -> ShadowLayer {
    layer(
        offset_x,
        offset_y,
        blur,
        spread,
        Color::new(0.0, 0.0, 0.0, alpha),
    )
}

/// One layer of `color`, `offset_x` across and `offset_y` down, `blur`
/// wide, grown by `spread`.
const fn layer(offset_x: f32, offset_y: f32, blur: f32, spread: f32, color: Color) -> ShadowLayer {
    ShadowLayer {
        offset_x,
        offset_y,
        blur,
        spread,
        color,
        inset: false,
    }
}

/// The line under a push button and a combo box.
// `button.body`, `combo_box.field` shadows: kde.md D31, kde-more.md K7: a ring 1 px wide in black
// at 0.125 the size of the visible box and one row taller, equal outside the box to a layer 1 px
// down without blur or spread (breezehelper.cpp:729, :1655 `renderRoundedRectShadow`;
// breezehelper.h:88 `shadowColor` opacity 0.125 at breeze v6.8.2; measured: the row under a
// combo box #d1d2d3 / #1c1f21, as under a button); probe FP (`kde-measure/batch/frame-pen-rows.md`):
// the shadow's 1.001 path 1.5015 inside the widget on three sides and 0.5005 at the bottom, 1.001
// below the frame's path (design-pen-inset.md §4.2); its path radius 4.4995 against the frame's 4.5
// is not stated (a shadow layer takes the part's radii)
const BUTTON_SHADOW: [ShadowLayer; 1] = [black_layer(0.0, 1.001, 0.0, 0.0, 0.125)];

/// The shade at a slider handle's lower right.
// `slider.thumb` shadows: kde-more.md K8: a ring 1 px wide in black at 0.125 moved 1 px towards
// the lower right at 45 degrees, blur 0: a layer 1 px along the diagonal, x and y 0.71
// (breezehelper.cpp `renderSliderHandle`, `renderEllipseShadow`; breezestyle.cpp
// `drawSliderComplexControl` at breeze v6.8.4)
const SLIDER_HANDLE_SHADOW: [ShadowLayer; 1] = [black_layer(
    std::f32::consts::FRAC_1_SQRT_2,
    std::f32::consts::FRAC_1_SQRT_2,
    0.0,
    0.0,
    0.125,
)];

/// The shadow of a menu, a tooltip and a combo box's list, which the window
/// manager draws round their windows.
// `menu.panel`, `tooltip.panel` shadows: kde-more.md K1, K2, K3: `ShadowLarge`, the default and the
// fallback: y 5, blur 20, black 0.22 and y 2, blur 10, black 0.12, each from a box 2 px inside the
// window's edge (`Shadow_Overlap` 2), the blur a CSS radius (breezeshadowhelper.cpp
// `s_shadowParams`, `lookupShadowParams`, `shadowTiles`; breezeboxshadowrenderer.cpp
// `calculateBlurStdDev`; breezemetrics.h `Shadow_Overlap`; breeze.kcfg `ShadowSize` at breeze
// v6.8.4); its strength 255 of 255 (K5)
const MENU_SHADOW: [ShadowLayer; 2] = [
    black_layer(0.0, 2.0, 10.0, -2.0, 0.12),
    black_layer(0.0, 5.0, 20.0, -2.0, 0.22),
];

/// The shadow KWin draws round an active decorated window.
// `window.frame` shadows: kde-more.md K6: `ShadowLarge`, y 12, blur 48, black 0.8 and y 6, blur
// 24, black 0.2, spread -3 (`Shadow_Overlap` 3), and x 0, the offsets of its table a y alone
// (kde-more.md "A window's shadow comes from the decoration") (breezedecoration.cpp `s_shadowParams`,
// `createShadowObject`, `updateShadow`; kdecoration/breeze.h `Shadow_Overlap`;
// breezesettingsdata.kcfg at breeze v6.8.4)
const WINDOW_SHADOW: [ShadowLayer; 2] = [
    black_layer(0.0, 6.0, 24.0, -3.0, 0.2),
    black_layer(0.0, 12.0, 48.0, -3.0, 0.8),
];

/// The same round an inactive window: both alphas halved.
// `window.frame` shadows, inactive window: kde-more.md K6: `updateShadow`'s strength 0.5, so 0.1
// and 0.4, the layers' places as the active window's, x 0 (breezedecoration.cpp at breeze v6.8.4)
const WINDOW_INACTIVE_SHADOW: [ShadowLayer; 2] = [
    black_layer(0.0, 6.0, 24.0, -3.0, 0.1),
    black_layer(0.0, 12.0, 48.0, -3.0, 0.4),
];

/// The side of the title bar's square box for the window's icon, and the
/// icon's size in it.
// `window.caption_button(WindowIcon)` least and most size, `window.caption_icon(WindowIcon)` size:
// kde-more.md K952 (measured, probe Q42, the private KWin 6.8.4's Breeze decoration, default
// kwinrc, light and dark, active and inactive, scale 1; as corrected 2026-12-25, KWin under
// Noto Sans 10, gridUnit 10): a 64 px pixmap drawn scaled to 20 x 20 at dev (4, 4) to (23, 23)
// of the 28-high title bar
const WINDOW_ICON_BOX: f32 = 20.0;

/// The room above and before the window's icon in the title bar.
// `window.caption_button(WindowIcon)` margin top and leading: kde-more.md K952 (measured, as
// corrected 2026-12-25): the box from dev (4, 4), left to right; K972 (measured, probe Q43, as
// corrected): the application's direction mirrors nothing, KWin's own locale the whole bar, the
// box then 4 from the right edge (x 616..635 of 640)
const WINDOW_ICON_MARGIN: f32 = 4.0;

/// The side of a minimize, maximize or close button's square in the title bar.
// `window.caption_button(Minimize | Maximize | Close)` least and most size: kde-more.md K1109
// (measured, probe Q52, KWin 6.8.4's Breeze decoration, default kwinrc and button layout, light,
// scale 1): each button 2g square, the maximize button's hover area stepped at 20 x 20 under
// Noto Sans 10 (g 10)
const CAPTION_BUTTON_SIDE: f32 = 20.0;

/// The room above a minimize, maximize or close button and after it, toward the trailing end.
// `window.caption_button(Minimize | Maximize | Close)` margin top and trailing: kde-more.md K1109
// (measured, probe Q52): the top 2s below the bar's top (the maximize button's hover area from
// y 4 under Noto Sans 10, s 2); the pitch between the three buttons' hover shapes 2g + 2s, 24,
// both gaps equal, so 4 after the minimize and the maximize button; the maximize button's right
// edge 2s + 2g + 2s (28) from the frame's right edge, so the close button's right edge 4 from it
// (derived from the stepped maximize button and the pitch, the close button not stepped itself)
const CAPTION_BUTTON_MARGIN: f32 = 4.0;

/// The title bar's height, normal and maximized.
// `window.title_bar` and `window.title_bar(maximized)` least height: kde-more.md K914, K988
// (measured, the private KWin 6.8.4, default kwinrc, light and dark, active and inactive, scale 1;
// as corrected 2026-12-25, KWin under Noto Sans 10, gridUnit 10): client top − frame top 28;
// K1036, K1050 (measured, the desktop pass on a real Plasma session): 28, normal and maximized;
// K1107 (measured, probe Q52): 2g + 4s, g 10 and s 2 under the default title font
const TITLE_BAR_HEIGHT: f32 = 28.0;

/// The bold title font's weight, which draws the default font's title bar.
// kde-more.md K1111 (measured, probe Q52): `[WM] activeFont=Noto Sans,10` at weight 700, which
// KWin reports as such, gives the bar, icon box and buttons of weight 400
const TITLE_FONT_BOLD_WEIGHT: u16 = 700;

/// The line under a segment.
// `segmented_control.segment` shadows: kde-more.md K31: a filled rectangle of the segment's size
// and corners, 1 px lower, black at 0.1, no blur; also under a selected segment, none while pressed
// or disabled (the inner `ShadowedRectangle` of SegmentedButton.qml at kirigami-addons v1.16.2)
const SEGMENT_SHADOW: [ShadowLayer; 1] = [black_layer(0.0, 1.0, 0.0, 0.0, 0.1)];

/// A popover's shadow: Kirigami's, fitted as one CSS layer.
// `popover.panel` shadows: kde-more.md K11: y 4, size 8, black 0.3 (Popup.qml `background` at
// qqc2-desktop-style v6.33.0), Kirigami's smooth step of width T 8.96 at 300 x 200 fitted by
// `docs/todo_v0.8.3_correct-values-facts/fit_shadows.py` (S §4): blur 4.21 at 1.56 steps of 255,
// stated 4.2 at 1.59; spread 0, as both curves are at half alpha on the edge
const POPOVER_SHADOW: [ShadowLayer; 1] = [black_layer(0.0, 4.0, 4.2, 0.0, 0.3)];

/// A dialog's shadow, drawn in the window: Kirigami's, fitted as one CSS
/// layer.
// `dialog.panel` shadows: kde-more.md K12: y 1, size 10, black 0.3 (Dialog.qml `background` at
// kirigami v6.33.0), T 10.88 at 400 x 250 fitted by
// `docs/todo_v0.8.3_correct-values-facts/fit_shadows.py` (S §4): blur 5.11 at 1.56 steps of 255,
// stated 5.1 at 1.59; spread 0
const DIALOG_SHADOW: [ShadowLayer; 1] = [black_layer(0.0, 1.0, 5.1, 0.0, 0.3)];

/// A card's own shadow, in front of its fill's shade: Kirigami's, fitted as
/// one CSS layer.
// `card.container` shadows, the first layer: kde-more.md K13: y 2, size 18 (`gridUnit`), black
// 0.05 (DefaultCardBackground.qml `shadow` at kirigami v6.33.0), T 22.80 at 300 x 150 fitted by
// `docs/todo_v0.8.3_correct-values-facts/fit_shadows.py` (S §4): blur 10.71 at 0.26 steps of 255,
// stated 10.7 at 0.26; spread 0. In front of K14's layer: the inner rectangle has `z: -1`, drawn
// under its parent's content, whose one shader pass draws the shadow, then the line and the fill
// (kde-more.md K141: DefaultCardBackground.qml, shadowedrectangle.frag at kirigami v6.33.0;
// qquickitem.cpp `Item::z` at qtdeclarative v6.12.1)
const CARD_SHADOW: ShadowLayer = black_layer(0.0, 2.0, 10.7, 0.0, 0.05);

/// A button's frame's least width, the box's less the margin, where the button shows text.
// `button.min_width`: platform-facts.md (§2.3): min_width, Button_MinWidth 80 plus the frame's 2 a
// side less the 1 px shadow inset a side, the visible box (breezestyle.cpp:3555-3564,
// breezehelper.cpp:670-671 at breeze f0b1d75); kde-more.md K262 (measured 2026-12-22 at 7 to 14
// pt, scales 1 and 2): a short label's box 84 wide at every size, its frame 82, 1 inside. It holds
// only where the button shows text: the least width stands under `hasText`, so a button with its
// icon alone takes none (breezestyle.cpp `Style::pushButtonSizeFromContents` at breeze v6.8.4);
// the widget's 84 less [`BUTTON_MARGIN`] a side
const BUTTON_MIN_WIDTH: f32 = 84.0 - 2.0 * BUTTON_MARGIN;

/// The room round a push button's frame, on every side, inside its box.
// `button.body` margin: kde-more.md K180: the frame 1 inside the `sizeHint` box at every font, the
// shadow's row below it (breezestyle.cpp `pushButtonSizeFromContents`, breezehelper.cpp
// `renderButtonFrame`, breezehelper.h `shadowedRect` at breeze v6.8.4; measured); K261 (measured
// 2026-12-22 at 7 to 14 pt, scales 1, 1.25 and 2): a dialog's footer buttons are that box, the
// footer's padding 8 and the gap 6 counted from the boxes (K255's image: Cancel's box x 404 to 487
// and rows 318 to 351, its line at x 405 and 486 and rows 319 and 350); K262 (measured 2026-12-22):
// the frame 1 inside at the left, the right and the top at every size, with and without an icon;
// probe FP (`kde-measure/batch/frame-pen-rows.md`, rule 3): the 1.001 pen's path 1.5015 inside
// the widget, the margin 1 and the path's inset [`FRAMED_CONTROL_PATH_INSET`]
// (design-pen-inset.md §4.2: the margins stay Breeze's integers)
const BUTTON_MARGIN: f32 = 1.0;

/// How far a push button's content lies inside its widget box.
// `button.border.padding`: platform-facts.md (§2.3): `Button_MarginWidth` 6 inside
// `Frame_FrameWidth` 2, both axes, 8 in all; kde.md U34: 6 from the line's inner edge with the 1 px
// shadow and line (breezestyle.cpp:3556, :3564; breezehelper.cpp:670-671 at breeze v6.8.2;
// measured)
const BUTTON_CONTENT_INSET: f32 = 8.0;

/// A button's padding left and right, from its line's inner edge: the
/// content's inset less the margin and the line.
// `button.border.padding.left`: [`BUTTON_CONTENT_INSET`] − [`BUTTON_MARGIN`] − [`FRAME_PEN`];
// kde.md D29: Breeze's integer less the stated width (design-pen-inset.md §4.2)
const BUTTON_PADDING_HORIZONTAL: f32 = BUTTON_CONTENT_INSET - BUTTON_MARGIN - FRAME_PEN;

/// A button's padding above and below, from its line's inner edge.
// `button.border.padding.top`: kde.md U34, as [`BUTTON_PADDING_HORIZONTAL`]
const BUTTON_PADDING_VERTICAL: f32 = BUTTON_CONTENT_INSET - BUTTON_MARGIN - FRAME_PEN;

/// The space between a button's icon and its label.
// `button.icon_text_gap`: Button_ItemSpacing 4 between a push button's icon and its text
// (breezemetrics.h:76, breezestyle.cpp:5404-5409, breeze v6.8.2); kde-more.md K907 (measured,
// probe Q40): the sizeHint with a 16 px icon 20 more than without, 16 + 4
const BUTTON_ICON_TEXT_GAP: f32 = 4.0;

/// The side of a check box's box and of a radio button's circle (0.7.2:
/// `radio_indicator_width` unset means `indicator_width`).
// `checkbox.indicator_width`: kde.md U35: `CheckBox_Size` 20 is the cell, the box and the radio's
// circle are drawn 2 inside it (breezehelper.cpp:843-845, :995-997; breezemetrics.h:87 at breeze
// v6.8.2; measured: x 2..17, 16 x 16)
const CHECKBOX_INDICATOR_SIZE: f32 = 16.0;

/// The radius of a check box's box: the outline's, where Breeze's
/// `CheckBox_Radius` 4 is the pen's centre line.
// `checkbox.indicator` corners: kde.md D27: `CheckBox_Radius = Frame_FrameRadius - 1`, the pen on
// `strokedRect` (breezemetrics.h:90; breezehelper.cpp:860-863 at breeze v6.8.2); probe FP
// (`kde-measure/batch/frame-pen-rows.md`, rule 4): the 1.001 pen's path radius 4.0, 2.5005
// inside the 20 px cell; the outline half the pen outside it: 4 + 1.001 / 2
const CHECKBOX_RADIUS: f32 = 4.0 + FRAME_PEN / 2.0;

/// The size of a check box's mark: it is drawn in the 16 px box.
// `checkbox.checkmark` size: spec §2.4 and kde-more.md K36, K37: the mark's points count in the
// box of 16 (breezehelper.cpp `renderCheckBox` at breeze v6.8.4)
const CHECK_MARK_SIZE: f32 = 16.0;

/// The diameter of a radio button's dot.
// `checkbox.radio_dot_diameter`: platform-facts.md (§2.5): Breeze's dot, radius (18 - 12) / 2 = 3
const RADIO_DOT_SIZE: f32 = 6.0;

/// The width of a check mark's pen.
// `checkbox.check_mark_stroke_width`: platform-facts.md (§2.5): Breeze's check pen, PenWidth::Frame
// * 2 = 2.002; kde-more.md K36: pen 2 (2 x 1.001)
const CHECK_MARK_STROKE_WIDTH: f32 = 2.002;

/// The space between a check box's or radio button's indicator and its label.
// `checkbox.label_gap`: kde.md U36: from the drawn box, the cell's `CheckBox_ItemSpacing` 4 and
// the 2 between the cell's edge and the box: `CheckBox_Size + CheckBox_ItemSpacing` = 24
// (breezestyle.cpp:2224; breezemetrics.h:89 at breeze v6.8.2; measured: the box ends at 18, the
// label starts at 24)
const CHECKBOX_LABEL_GAP: f32 = 6.0;

/// The room round a check box's or radio button's indicator and label, the
/// leading side's left to right, mirrored by [`physical_edges`].
// `checkbox.container`, `radio.container` padding: kde.md U35, kde-more.md K183: the 16 px box 2
// inside `CheckBox_Size` 20, and `CheckBox_FocusMarginWidth` 2 above and below the label
// (`checkBoxSizeFromContents` expands the text by it); nothing after the label (breezestyle.cpp,
// breezemetrics.h at breeze v6.8.4; qcheckbox.cpp `QCheckBox::sizeHint` at qtbase v6.12.1;
// measured, `kde-measure/design-run-5/`: the box at columns 2 to 17, the label's line 2 below the
// top and 2 above the bottom, the width the text's + 24)
const CHECKBOX_PADDING: Edges = Edges::new(2.0, 0.0, 2.0, 2.0);

/// The least size of a check box or radio button, with or without a label.
// `checkbox.container`, `radio.container` least size: kde-more.md K183: `CheckBox_Size` 20, the
// cell (breezemetrics.h, breezestyle.cpp `checkBoxSizeFromContents` at breeze v6.8.4; measured,
// `kde-measure/design-run-5/`: 20 x 20 without text, 20 high at a text line of 16 or less)
const CHECKBOX_MIN_SIZE: f32 = 20.0;

/// The thickness of the line under a focused check box's or radio button's
/// label.
// `checkbox.container`, `radio.container` focus stroke: kde-more.md K205 (measured, design run 9
// `out_q8_*`: one device row at scale 2): `renderFocusLine`'s 1 px pen, as under a tab's label
// (K164) (breezestyle.cpp `drawCheckBoxLabelControl`, breezehelper.cpp `Helper::renderFocusLine`
// at breeze v6.8.4)
const CHECK_FOCUS_LINE_WIDTH: f32 = 1.0;

/// The distance from the lower edge of a check box's or radio button's
/// label box to the focus line's centre line ([`FocusKind::Underline`]).
// `checkbox.container`, `radio.container` focus offset: kde-more.md K205 (measured, design run 9
// `out_q8_*`: at scale 2 logical y 21.5 to 22.0 under the text box y 2, 18 high):
// `renderFocusLine` translates by (0, 2), as under a tab's label (K164) (breezehelper.cpp
// `Helper::renderFocusLine` at breeze v6.8.4)
const CHECK_FOCUS_LINE_OFFSET: f32 = 2.0;

/// A row's highlight margin left and right in a framed view, counted from
/// the viewport inside the frame's blank pixel (spec §5, `L4`: kde-breeze's
/// `list.border.padding` holds Breeze's highlight margins).
// `list.border.padding.left`: kde-more.md K150: Breeze's item margin 2, 1 less in a framed view,
// 1 on every side; kde.md D42 (measured 2026-12-15, `kde-measure/lists-tables/`
// `views_{light,dark}_x{1,2}.txt`): the viewport starts at the frame's second pixel, row 1 x 2
// to 197, its highlight x 3 to 196 (breezehelper.cpp `Helper::itemViewItemMargins` at breeze
// v6.8.4)
const LIST_ROW_MARGIN_HORIZONTAL: f32 = 1.0;

/// A row's highlight margin above and below.
// `list.border.padding.top`: kde.md U37: 1 (breezemetrics.h:162-163 at breeze v6.8.2; measured
// 2026-11-20, a highlight of 22 in a row of 24)
const LIST_ROW_MARGIN_VERTICAL: f32 = 1.0;

/// The radius of a list's focused item's ring (the row's highlight is
/// [`FRAME_RADIUS`], spec §5, `L4`).
// `list.item_focus` corners: kde.md B11: 5 as the outline's radius, where the 4.5 of
// docs/issues/0004_kde-leftovers-rationale.md (E5, L4) is the pen's centre line on `strokedRect`
// (breezehelper.cpp:382-400 at breeze v6.8.2; `corner.py`: centre radius 4.5 covers a filled box
// of radius 5); the ring not recorded by probe FP (design-pen-inset.md §4.2: unrecorded parts keep
// what they state); a table's highlight stays square
const LIST_ROW_RADIUS: f32 = 5.0;

/// The current item's focus rectangle's margin left and right of its box.
// `list.item_focus` margin: kde-more.md K267 (measured 2026-12-22): 2 inside the cell's left and
// right in every view, framed or not; `ItemView_ItemMarginLeft`, `ItemView_ItemMarginRight` on an
// option with no widget and no index (breezehelper.cpp `itemViewItemMargins`, breezemetrics.h at
// breeze v6.8.4)
const LIST_ITEM_FOCUS_MARGIN_HORIZONTAL: f32 = 2.0;

/// The current item's focus rectangle's margin above and below its box.
// `list.item_focus` margin: kde-more.md K267 (measured 2026-12-22): 1 inside the cell's top and
// bottom in every view, on row 0 as on row 1; `ItemView_ItemMarginTop`, `ItemView_ItemMarginBottom`
// (breezehelper.cpp `itemViewItemMargins`, breezemetrics.h at breeze v6.8.4)
const LIST_ITEM_FOCUS_MARGIN_VERTICAL: f32 = 1.0;

/// The factor of `QColor::lighter` that turns the focus option's colour into
/// the current item's focus rectangle's, `Focus_LightenColorValue`.
// `list.item_focus` stroke: kde-more.md K267 (measured 2026-12-22: #23262a in dark from Window
// #202326); breezestyle.cpp `drawFrameFocusRectPrimitive`, breezemetrics.h
// `Focus_LightenColorValue` 110 at breeze v6.8.4; the option's colour Window, group Normal, on an
// unselected item (qcommonstyle.cpp `CE_ItemViewItem` at qtbase v6.12.1)
const LIST_ITEM_FOCUS_LIGHTER: i32 = 110;

/// Breeze's padding of an item-view row's content beyond the highlight's
/// margin, left and right: `ItemView_ItemPaddingWidth` (spec §5, `L4`).
// `list.row` padding: `ItemView_ItemPaddingWidth` 2 (breezemetrics.h:164, breezestyle.cpp:1060-1084
// at breeze f0b1d75)
const LIST_ITEM_PADDING_WIDTH: f32 = 2.0;

/// Breeze's padding of an item-view row's content beyond the highlight's
/// margin, above and below: `ItemView_ItemPaddingHeight` (spec §5, `L4`).
// `list.row` padding: `ItemView_ItemPaddingHeight` 2 (breezemetrics.h:165,
// breezestyle.cpp:3902-3916 at breeze f0b1d75)
const LIST_ITEM_PADDING_HEIGHT: f32 = 2.0;

/// Qt's margin of an item's text left and right inside its text rectangle:
/// `PM_FocusFrameHMargin` + 1, Breeze's `PM_FocusFrameHMargin` being 2
/// (spec §5, `L4`).
// `list.row` padding: 2 + 1 = 3 (qcommonstyle.cpp:1002-1007 at qtbase v6.11.0, `viewItemDrawText`;
// breezestyle.cpp:737-739 at breeze f0b1d75)
const LIST_TEXT_MARGIN: f32 = 3.0;

/// A row's leading icon from the row's side, counted as the row's padding:
/// 1 before the text of a text-only row.
// `list.icon_inset`: kde-more.md K153: Breeze moves QCommonStyle's icon, 3 from the cell's side, on by
// its item margin and `ItemView_ItemPaddingWidth`, less 1 in a framed view: 5 in a framed viewport,
// where a text-only row's text starts at 6, the row's padding (kde.md D42)
// (breezestyle.cpp `Style::subElementRect`, `SE_ItemViewItemDecoration`, at breeze v6.8.4; measured
// 2026-12-15, offscreen Breeze 6.8.4, `kde-measure/icon-rows/`: the icon at 5 framed, 7 unframed)
const LIST_ICON_INSET: f32 = 5.0;

/// The space between a row's leading icon and its text.
// `list.icon_text_gap`: kde-more.md K154: QCommonStyle's text box starts after the icon's box, the
// text 3 inside it, moved in by Breeze's inset, 3 in a framed view: 7 from the icon's end to the text
// (qcommonstyle.cpp `QCommonStylePrivate::viewItemLayout`, `viewItemDrawText` at qtbase v6.12.1;
// breezestyle.cpp `Style::subElementRect`, `SE_ItemViewItemText`, at breeze v6.8.4; measured
// 2026-12-15: 7 framed, 6 unframed)
const LIST_ICON_TEXT_GAP: f32 = 7.0;

/// The room a row's leading icon adds to its height.
// `list.icon_room`: kde-more.md K154: for an icon at the side QCommonStyle's size hint is the
// larger of the line and the icon plus 2 ("Prevent icons from overlapping": the icon's box is as
// high as the row there, so the 2 always apply), then Breeze's margins and padding: 26 with a 16
// px icon at the default font, a text-only row 24 (qcommonstyle.cpp
// `QCommonStyle::sizeFromContents`, `CT_ItemViewItem`, at qtbase v6.12.1; breezestyle.cpp
// `itemViewItemSizeFromContents` at breeze v6.8.4; computed, and measured since, kde-more.md K309:
// framed 25 / 26 / 29 at 9 / 10 / 11 pt against 23 / 24 / 27 text only)
const LIST_ICON_ROOM: f32 = 2.0;

/// The room between a framed view's line and its viewport: the frame's
/// blank second pixel, on every side.
// `list.container` padding: kde.md D42 (measured 2026-12-15, a framed `QListView`, `QTableView` and
// `QTreeView`, `kde-measure/lists-tables/` `views_{light,dark}_x{1,2}.txt`): the line is the outer
// pixel, the second is blank in Base, the viewport and a table's headers start at 2
// (breezehelper.cpp `itemViewItemMargins`: "Breeze frame has one extra white pixel", breezestyle.cpp
// `drawFramePrimitive` at breeze v6.8.4)
const LIST_FRAME_PADDING: f32 = 1.0;

/// The space between a sorted column header's title room and its arrow.
// `list.sort_arrow_gap`: kde-more.md K163 (measured 2026-12-15): the title moves 7 left beside the
// arrow of `PM_HeaderMarkSize` 10, (10 + 4) / 2, `Header_ItemSpacing` 4 (breezemetrics.h
// `Header_ItemSpacing`, breezestyle.cpp `headerLabelRect` at breeze v6.8.4)
const LIST_SORT_ARROW_GAP: f32 = 4.0;

/// A table header section's least width.
// `list.header_min_section_size`: kde-more.md K1117 (measured, probe Q56: `minimumSectionSize`
// 49, an empty label's section 49)
const HEADER_MIN_SECTION_SIZE: f32 = 49.0;

/// The header font's pixel size probe Q56 read [`HEADER_MIN_SECTION_SIZE`] at.
// kde-more.md K1117 (measured, probe Q56: the header font Noto Sans 10 pt, 13 px, weight 400)
const HEADER_MIN_SECTION_FONT_PX: f32 = 13.0;

/// The size of a sorted column header's arrow.
// `list.sort_arrow` size: kde-more.md K42: Breeze's arrow in its square of `ArrowSize` 10; K163
// (measured: ink 12 x 7 antialiased at x 83 to 94), K817 (measured, probe Q37: the pixel-exact
// fit at scale 2, the apex at (89, 12), the arms to 84.5 and 93.5)
const LIST_SORT_ARROW_SIZE: f32 = 10.0;

/// The width of a table's grid lines.
// `list.grid_width`: kde-more.md K818 (measured, probe Q37, `QTableView` 3 x 3 with `showGrid`,
// light and dark: 1 device px at 1, 2 at 2, 1 or 2 by place at 1.25), K75 (the grid's colour)
const LIST_GRID_WIDTH: f32 = 1.0;

/// The width and the height of a checkable row's box.
// `list.item_check`: kde-more.md K822 (measured, probe Q37): the box's ink 16 x 16
const LIST_ITEM_CHECK_SIZE: f32 = 16.0;

/// The room between a checkable row's leading edge and its box.
// `list.item_check` margin: kde-more.md K822 (measured): the box's ink at x 7
const LIST_ITEM_CHECK_MARGIN_LEADING: f32 = 7.0;

/// The room above and below a checkable row's box.
// `list.item_check` margin: kde-more.md K822 (measured): rows 26 high with a box of 16, so 5 above
// and below
const LIST_ITEM_CHECK_MARGIN_VERTICAL: f32 = 5.0;

/// The room between a checkable row's box and its text.
// `list.item_check` margin: kde-more.md K822 (amended 2026-12-25 in core round 72, from K1016's
// rects): `SE_ItemViewItemText` at x 29 on a checkable row and at 3 on a plain row, the same at 1,
// 1.25 and 2; a plain row's text starts at 6 (kde.md D42), 3 inside its rect, so a checkable row's
// starts at 32, and the box's ink 7..22 ends at 23: 9. The 10 of the first amendment is the room
// from the box's ink to the text's first ink, a faint pixel past where the text starts
const LIST_ITEM_CHECK_MARGIN_TEXT: f32 = 9.0;

/// The width of the drop indicator's line.
// `list.drop_indicator`: kde-more.md K822 (measured): a 1 px rectangle
const LIST_DROP_INDICATOR_WIDTH: f32 = 1.0;

/// The width of the line between two column headers.
// `list.header_separator` width: kde-more.md K818 (measured, probe Q37: a 1 px line at the
// section's end, 1 logical px at 1, 1.25 and 2)
const LIST_HEADER_SEPARATOR_WIDTH: f32 = 1.0;

/// A table cell's content inset above and below: Breeze's item margins
/// doubled, with no item padding.
// `list.row` in a table: kde-more.md K152: the padding above and below; a `QTableView` cell is its
// content and twice each item margin, 4 higher in all, 2 above and 2 below (breezestyle.cpp
// `itemViewItemSizeFromContents`, breezestyle.h `expandSize` at breeze v6.8.4)
const TABLE_CELL_PADDING_VERTICAL: f32 = 2.0;

/// A table cell's text from the cell's side.
// `list.row` in a table: kde-more.md K152: the padding at the sides, the text 6 from the cell's side
// in the default framed table (breezehelper.cpp `Helper::itemViewItemMargins`, breezestyle.cpp `subElementRect` at
// breeze v6.8.4; measured M2, `docs/evidence/breeze-offscreen/2026-12-01/table_light.txt`)
const TABLE_CELL_PADDING_HORIZONTAL: f32 = 6.0;

/// A table's row height: the vertical header's default section size.
// `list.row` in a table: kde-more.md K152: the least height, `PM_HeaderDefaultSectionSizeVertical` 30, the
// cell 29 and the grid line 1 (qcommonstyle.cpp `QCommonStyle::pixelMetric` at qtbase v6.12.1; measured
// `docs/evidence/breeze-offscreen/2026-12-01/table_light.txt`, `table_dark.txt`)
const TABLE_ROW_HEIGHT: f32 = 30.0;

/// A view's Base, AlternateBase and selection fills with the focus and without it, as `0xRRGGBBAA`.
type EdgePalette = [u32; 4];

/// A scale, the selected row's edge, the share of the device row the selected row covers, and the
/// colours of that device row there, with the view's focus and without it, as `0xRRGGBBAA`.
type EdgeReading = (f32, RowEdge, f32, u32, u32);

/// The colour of the device row holding a selected alternate row's edge in a table, at each
/// scale, edge and cover read where it shows a tint: the view's colours it was read under (Base,
/// AlternateBase, the selection's fill with the view's focus and without it), then the scale, the
/// edge, the cover and that device row's colour with the focus and without it; the light scheme,
/// then the dark.
// `list.selected_edge_fills`: kde-more.md K747 (measured, probe Q32, a `QTableWidget` with
// alternating colours, grid off, rows 1 to 4 selected in turn, moved by logical y 0 to 9 and
// scrolled by 0 to 9 pixels, rows 24, 30 and 36 high, light and dark, the view focused and not,
// scales 0.9, 0.8, 0.75, 0.7, 0.6, 1.25 and 1.5, each run twice, equal byte for byte): the device
// row an edge cuts goes to the row holding its centre; where it goes to a selected odd
// (AlternateBase) row it reads one colour per scale, edge and cover, the same at every row height,
// place and scroll offset, these colours; K748: the two edges differ by at most one step; K749:
// the same beside a selected neighbour; K750: the same beside a hovered one; K751: at 1.25 a tint
// at cover 0.75 alone (0.5 the plain fill), at 1.5 none; K752: at 0.7 a cover of 1/2 goes to
// either row, so no colour is stated for it; at 0.9 and 0.75 it goes to the upper row, where the
// bottom edge's colour is stated. Covers below 1/2, and 1/2 at a top edge, are the neighbour's.
// K716: with alternating colours off, always the plain fill. K717: with the grid, at 0.9 to 0.7
// the grid's line takes that device row, at 0.6 the top edges of odd rows read the tint; a
// `QListWidget` insets its selection, so its edge rows
// never hold the fill. The palettes: probe Q32's (`q32-rows.md`'s header), Q29's (K715).
// kde-more.md K766 (measured, probe Q35, the same set-up, each run twice, equal): the rule at
// 0.95, 0.85, 0.65, 0.55, 1.1, 1.2, 1.75 and 2.25, the rows after 1.25's; at 0.95 the cover 0.75
// read two colours a step apart and a cover of 1/2 either row, so neither is stated there; at 1.2
// the cover 0.6, and at 1.75 and 2.25 every cover, the plain fill; K767: the same beside a
// selected neighbour, K768 beside two, K770 right to left, K771 beside a hovered neighbour.
// kde-more.md K849, K850 (measured, probe Q38, the same set-up, each run twice, equal): the rule
// at 0.45, 0.4, 0.35, 0.3, 0.25, 1.3 and 1.4, the rows after 1.2's; at 0.35 the cover 0.75 read
// two colours a step apart and a cover of 1/2 either row, so neither is stated there; at 1.6 and
// 1.8 every cover the plain fill; K851: at 2.5 every cut edge a tie, the bottom one the plain
// fill, at 3 no edge cuts a device row; K852: the same beside a selected neighbour, K853 beside
// a hovered one; K854: the tint is keyed on the scale, no table holds at every scale.
// kde-more.md K998 (measured, probe Q44, Q35's set-up unchanged, each run twice, equal): the rule
// at 0.5, 1.05, 1.15, 1.35, 1.45, 1.55, 1.65, 1.7, 1.85, 1.9, 1.95, 2.05 to 2.95 in steps of 0.05
// but 2.25 and 2.5, cell by cell, no cell outside a tie showing two colours (`rows44/analysis/
// an_S.txt`, the colours from `an_B.txt`), the rows after 1.4's; the even rows the plain fill; from
// 1.85 on every cover the plain fill; at 0.5 every cut edge a tie, the bottom one's tint stated;
// at 1.15, 1.65, 1.7, 1.9, 2.05, 2.15, 2.3, 2.55 and 2.9 a cover of 1/2 goes to either row at an
// edge, so neither is stated there. The colours at the scales Q32 did not read: kde-more.md K1287,
// K1288 and K1289. The palettes' Base and AlternateBase, #ffffff and #f7f7f7, #141618 and #1d1f22
const SELECTED_EDGE_FILLS: [(EdgePalette, [EdgeReading; 245]); 2] = [
    (
        [0xffff_ffff, 0xf7f7_f7ff, 0x3dae_e9ff, 0xc2e0_f5ff],
        [
            (0.9, RowEdge::Top, 0.6, 0x46b1_e9ff, 0xc4e1_f5ff),
            (0.9, RowEdge::Top, 0.7, 0x48b2_eaff, 0xc5e1_f5ff),
            (0.9, RowEdge::Top, 0.8, 0x49b3_e9ff, 0xc5e2_f5ff),
            (0.9, RowEdge::Top, 0.9, 0x45b1_e9ff, 0xc4e0_f5ff),
            (0.9, RowEdge::Bottom, 0.5, 0x42b0_e9ff, 0xc3e0_f5ff),
            (0.9, RowEdge::Bottom, 0.6, 0x46b1_e9ff, 0xc4e1_f5ff),
            (0.9, RowEdge::Bottom, 0.7, 0x47b2_eaff, 0xc5e2_f5ff),
            (0.9, RowEdge::Bottom, 0.8, 0x48b2_eaff, 0xc5e2_f5ff),
            (0.9, RowEdge::Bottom, 0.9, 0x44b1_e9ff, 0xc5e1_f5ff),
            (0.8, RowEdge::Top, 0.6, 0x4ab3_e9ff, 0xc6e1_f5ff),
            (0.8, RowEdge::Top, 0.8, 0x4ab4_eaff, 0xc6e2_f5ff),
            (0.8, RowEdge::Bottom, 0.6, 0x49b3_eaff, 0xc6e2_f5ff),
            (0.8, RowEdge::Bottom, 0.8, 0x4bb3_eaff, 0xc6e2_f5ff),
            (0.75, RowEdge::Top, 0.75, 0x4cb3_ebff, 0xc7e1_f5ff),
            (0.75, RowEdge::Bottom, 0.5, 0x49b2_eaff, 0xc5e2_f5ff),
            (0.75, RowEdge::Bottom, 0.75, 0x4cb4_ebff, 0xc7e2_f5ff),
            (0.7, RowEdge::Top, 0.6, 0x4eb4_eaff, 0xc7e2_f5ff),
            (0.7, RowEdge::Top, 0.7, 0x4eb5_ebff, 0xc7e2_f5ff),
            (0.7, RowEdge::Top, 0.8, 0x4cb4_eaff, 0xc7e2_f5ff),
            (0.7, RowEdge::Top, 0.9, 0x47b1_eaff, 0xc5e1_f5ff),
            (0.7, RowEdge::Bottom, 0.6, 0x4eb5_eaff, 0xc6e2_f5ff),
            (0.7, RowEdge::Bottom, 0.7, 0x4eb4_ebff, 0xc7e1_f5ff),
            (0.7, RowEdge::Bottom, 0.8, 0x4db4_eaff, 0xc6e2_f5ff),
            (0.7, RowEdge::Bottom, 0.9, 0x47b2_eaff, 0xc5e1_f5ff),
            (0.6, RowEdge::Top, 0.6, 0x52b6_eaff, 0xc7e2_f5ff),
            (0.6, RowEdge::Top, 0.8, 0x4fb5_eaff, 0xc7e2_f5ff),
            (0.6, RowEdge::Bottom, 0.6, 0x51b6_eaff, 0xc8e3_f5ff),
            (0.6, RowEdge::Bottom, 0.8, 0x4fb5_eaff, 0xc7e2_f5ff),
            (1.25, RowEdge::Top, 0.75, 0x42b0_eaff, 0xc3e1_f5ff),
            (1.25, RowEdge::Bottom, 0.75, 0x42b0_eaff, 0xc3e1_f5ff),
            (0.95, RowEdge::Top, 0.55, 0x42b0_e9ff, 0xc4e0_f5ff),
            (0.95, RowEdge::Top, 0.6, 0x44b0_e9ff, 0xc4e1_f5ff),
            (0.95, RowEdge::Top, 0.65, 0x45b1_e9ff, 0xc4e1_f5ff),
            (0.95, RowEdge::Top, 0.7, 0x46b2_e9ff, 0xc5e1_f5ff),
            (0.95, RowEdge::Top, 0.8, 0x47b2_eaff, 0xc5e2_f5ff),
            (0.95, RowEdge::Top, 0.85, 0x46b2_eaff, 0xc5e1_f5ff),
            (0.95, RowEdge::Top, 0.9, 0x44b0_eaff, 0xc5e0_f5ff),
            (0.95, RowEdge::Top, 0.95, 0x42af_eaff, 0xc3e1_f6ff),
            (0.95, RowEdge::Bottom, 0.55, 0x41b0_e9ff, 0xc3e1_f5ff),
            (0.95, RowEdge::Bottom, 0.6, 0x43b0_e9ff, 0xc4e0_f5ff),
            (0.95, RowEdge::Bottom, 0.65, 0x45b1_e9ff, 0xc4e1_f5ff),
            (0.95, RowEdge::Bottom, 0.7, 0x46b2_eaff, 0xc4e1_f5ff),
            (0.95, RowEdge::Bottom, 0.8, 0x47b2_e9ff, 0xc5e1_f5ff),
            (0.95, RowEdge::Bottom, 0.85, 0x46b2_e9ff, 0xc4e1_f6ff),
            (0.95, RowEdge::Bottom, 0.9, 0x44b0_e9ff, 0xc4e1_f5ff),
            (0.95, RowEdge::Bottom, 0.95, 0x41af_e9ff, 0xc3e1_f6ff),
            (0.85, RowEdge::Top, 0.55, 0x47b2_e9ff, 0xc4e1_f5ff),
            (0.85, RowEdge::Top, 0.6, 0x48b2_e9ff, 0xc5e2_f5ff),
            (0.85, RowEdge::Top, 0.65, 0x49b3_eaff, 0xc5e2_f5ff),
            (0.85, RowEdge::Top, 0.7, 0x4ab3_eaff, 0xc6e1_f5ff),
            (0.85, RowEdge::Top, 0.75, 0x4ab3_eaff, 0xc5e1_f6ff),
            (0.85, RowEdge::Top, 0.8, 0x4ab3_eaff, 0xc5e2_f5ff),
            (0.85, RowEdge::Top, 0.85, 0x48b2_e9ff, 0xc5e1_f6ff),
            (0.85, RowEdge::Top, 0.9, 0x46b1_eaff, 0xc4e1_f5ff),
            (0.85, RowEdge::Top, 0.95, 0x42b0_eaff, 0xc3e1_f5ff),
            (0.85, RowEdge::Bottom, 0.5, 0x44b0_e9ff, 0xc4e1_f5ff),
            (0.85, RowEdge::Bottom, 0.55, 0x46b2_e9ff, 0xc5e1_f5ff),
            (0.85, RowEdge::Bottom, 0.6, 0x48b2_eaff, 0xc5e1_f5ff),
            (0.85, RowEdge::Bottom, 0.65, 0x48b2_eaff, 0xc6e2_f6ff),
            (0.85, RowEdge::Bottom, 0.7, 0x49b2_eaff, 0xc5e2_f5ff),
            (0.85, RowEdge::Bottom, 0.75, 0x4ab3_eaff, 0xc5e1_f6ff),
            (0.85, RowEdge::Bottom, 0.8, 0x4ab3_eaff, 0xc5e2_f5ff),
            (0.85, RowEdge::Bottom, 0.85, 0x48b2_eaff, 0xc5e1_f5ff),
            (0.85, RowEdge::Bottom, 0.9, 0x45b1_eaff, 0xc5e1_f5ff),
            (0.85, RowEdge::Bottom, 0.95, 0x42b0_eaff, 0xc3e0_f5ff),
            (0.65, RowEdge::Top, 0.55, 0x4fb6_ebff, 0xc8e2_f5ff),
            (0.65, RowEdge::Top, 0.6, 0x50b5_eaff, 0xc7e2_f5ff),
            (0.65, RowEdge::Top, 0.65, 0x4fb6_eaff, 0xc8e2_f6ff),
            (0.65, RowEdge::Top, 0.7, 0x50b5_ebff, 0xc7e2_f5ff),
            (0.65, RowEdge::Top, 0.75, 0x4fb5_eaff, 0xc7e2_f5ff),
            (0.65, RowEdge::Top, 0.8, 0x4db5_eaff, 0xc7e2_f5ff),
            (0.65, RowEdge::Top, 0.85, 0x4bb3_eaff, 0xc6e2_f6ff),
            (0.65, RowEdge::Top, 0.9, 0x47b2_eaff, 0xc6e1_f5ff),
            (0.65, RowEdge::Top, 0.95, 0x43b0_e9ff, 0xc3e1_f5ff),
            (0.65, RowEdge::Bottom, 0.5, 0x4db5_eaff, 0xc7e2_f5ff),
            (0.65, RowEdge::Bottom, 0.55, 0x4fb5_eaff, 0xc7e2_f6ff),
            (0.65, RowEdge::Bottom, 0.6, 0x50b6_eaff, 0xc7e3_f5ff),
            (0.65, RowEdge::Bottom, 0.65, 0x50b6_ebff, 0xc7e2_f5ff),
            (0.65, RowEdge::Bottom, 0.7, 0x4fb5_eaff, 0xc7e2_f5ff),
            (0.65, RowEdge::Bottom, 0.75, 0x4fb5_eaff, 0xc8e2_f5ff),
            (0.65, RowEdge::Bottom, 0.8, 0x4eb4_eaff, 0xc6e2_f5ff),
            (0.65, RowEdge::Bottom, 0.85, 0x4bb3_eaff, 0xc6e2_f6ff),
            (0.65, RowEdge::Bottom, 0.9, 0x47b1_e9ff, 0xc5e1_f5ff),
            (0.65, RowEdge::Bottom, 0.95, 0x43b0_eaff, 0xc3e1_f5ff),
            (0.55, RowEdge::Top, 0.55, 0x53b7_ebff, 0xc9e3_f6ff),
            (0.55, RowEdge::Top, 0.6, 0x54b7_eaff, 0xc8e3_f5ff),
            (0.55, RowEdge::Top, 0.65, 0x53b8_ebff, 0xc9e3_f5ff),
            (0.55, RowEdge::Top, 0.7, 0x53b7_eaff, 0xc8e3_f5ff),
            (0.55, RowEdge::Top, 0.75, 0x51b6_ebff, 0xc8e2_f6ff),
            (0.55, RowEdge::Top, 0.8, 0x50b6_ebff, 0xc7e2_f5ff),
            (0.55, RowEdge::Top, 0.85, 0x4cb4_e9ff, 0xc7e2_f6ff),
            (0.55, RowEdge::Top, 0.9, 0x49b2_eaff, 0xc5e1_f5ff),
            (0.55, RowEdge::Top, 0.95, 0x43b0_e9ff, 0xc4e1_f6ff),
            (0.55, RowEdge::Bottom, 0.5, 0x52b6_eaff, 0xc8e3_f5ff),
            (0.55, RowEdge::Bottom, 0.55, 0x54b7_ebff, 0xc8e3_f6ff),
            (0.55, RowEdge::Bottom, 0.6, 0x53b7_eaff, 0xc9e3_f5ff),
            (0.55, RowEdge::Bottom, 0.65, 0x53b7_ebff, 0xc9e3_f5ff),
            (0.55, RowEdge::Bottom, 0.7, 0x53b6_eaff, 0xc8e2_f5ff),
            (0.55, RowEdge::Bottom, 0.75, 0x52b6_ebff, 0xc8e2_f6ff),
            (0.55, RowEdge::Bottom, 0.8, 0x50b5_ebff, 0xc7e2_f5ff),
            (0.55, RowEdge::Bottom, 0.85, 0x4db4_e9ff, 0xc6e2_f5ff),
            (0.55, RowEdge::Bottom, 0.9, 0x48b2_eaff, 0xc5e2_f5ff),
            (0.55, RowEdge::Bottom, 0.95, 0x44b0_e9ff, 0xc3e1_f6ff),
            (1.1, RowEdge::Top, 0.6, 0x3fae_e9ff, 0xc3e0_f5ff),
            (1.1, RowEdge::Top, 0.7, 0x43b0_e9ff, 0xc3e1_f5ff),
            (1.1, RowEdge::Top, 0.8, 0x44b1_e9ff, 0xc4e1_f5ff),
            (1.1, RowEdge::Top, 0.9, 0x43b0_eaff, 0xc4e1_f5ff),
            (1.1, RowEdge::Bottom, 0.6, 0x3fae_e9ff, 0xc3e0_f5ff),
            (1.1, RowEdge::Bottom, 0.7, 0x43b0_e9ff, 0xc3e1_f5ff),
            (1.1, RowEdge::Bottom, 0.8, 0x45b1_e9ff, 0xc4e1_f5ff),
            (1.1, RowEdge::Bottom, 0.9, 0x43b0_eaff, 0xc4e1_f5ff),
            (1.2, RowEdge::Top, 0.8, 0x43b0_e9ff, 0xc3e1_f5ff),
            (1.2, RowEdge::Bottom, 0.8, 0x43b0_e9ff, 0xc3e1_f5ff),
            (0.45, RowEdge::Top, 0.55, 0x58b9_ecff, 0xcae3_f6ff),
            (0.45, RowEdge::Top, 0.6, 0x58b9_ebff, 0xcae3_f5ff),
            (0.45, RowEdge::Top, 0.65, 0x57b8_ebff, 0xcae3_f5ff),
            (0.45, RowEdge::Top, 0.7, 0x56b8_ebff, 0xc9e3_f5ff),
            (0.45, RowEdge::Top, 0.75, 0x55b7_ebff, 0xc8e3_f6ff),
            (0.45, RowEdge::Top, 0.8, 0x52b6_eaff, 0xc7e2_f5ff),
            (0.45, RowEdge::Top, 0.85, 0x4eb5_eaff, 0xc7e2_f6ff),
            (0.45, RowEdge::Top, 0.9, 0x49b2_eaff, 0xc6e2_f5ff),
            (0.45, RowEdge::Top, 0.95, 0x44b0_eaff, 0xc3e0_f6ff),
            (0.45, RowEdge::Bottom, 0.5, 0x56b8_eaff, 0xc9e3_f5ff),
            (0.45, RowEdge::Bottom, 0.55, 0x57b9_ecff, 0xcae4_f6ff),
            (0.45, RowEdge::Bottom, 0.6, 0x58b8_ebff, 0xc9e3_f5ff),
            (0.45, RowEdge::Bottom, 0.65, 0x56b9_ebff, 0xcae3_f5ff),
            (0.45, RowEdge::Bottom, 0.7, 0x56b8_ebff, 0xc9e3_f5ff),
            (0.45, RowEdge::Bottom, 0.75, 0x54b7_ebff, 0xc9e3_f6ff),
            (0.45, RowEdge::Bottom, 0.8, 0x52b7_eaff, 0xc8e2_f5ff),
            (0.45, RowEdge::Bottom, 0.85, 0x4eb4_eaff, 0xc7e2_f6ff),
            (0.45, RowEdge::Bottom, 0.9, 0x4ab2_eaff, 0xc5e2_f5ff),
            (0.45, RowEdge::Bottom, 0.95, 0x43b1_e9ff, 0xc4e1_f5ff),
            (0.4, RowEdge::Top, 0.6, 0x5bb9_ebff, 0xc9e3_f5ff),
            (0.4, RowEdge::Top, 0.8, 0x53b7_eaff, 0xc8e2_f5ff),
            (0.4, RowEdge::Bottom, 0.6, 0x59ba_ebff, 0xcae4_f5ff),
            (0.4, RowEdge::Bottom, 0.8, 0x53b6_ebff, 0xc8e3_f5ff),
            (0.35, RowEdge::Top, 0.55, 0x5cbb_ecff, 0xcbe4_f6ff),
            (0.35, RowEdge::Top, 0.6, 0x5cba_ebff, 0xcae3_f5ff),
            (0.35, RowEdge::Top, 0.65, 0x5bba_ecff, 0xcae4_f6ff),
            (0.35, RowEdge::Top, 0.7, 0x5ab9_ebff, 0xcae2_f5ff),
            (0.35, RowEdge::Top, 0.8, 0x54b8_ebff, 0xc8e3_f5ff),
            (0.35, RowEdge::Top, 0.85, 0x50b5_eaff, 0xc7e2_f6ff),
            (0.35, RowEdge::Top, 0.9, 0x4ab2_eaff, 0xc6e2_f5ff),
            (0.35, RowEdge::Top, 0.95, 0x44b1_eaff, 0xc4e1_f6ff),
            (0.35, RowEdge::Bottom, 0.55, 0x5cba_ecff, 0xcbe4_f6ff),
            (0.35, RowEdge::Bottom, 0.6, 0x5bbb_ebff, 0xcbe4_f5ff),
            (0.35, RowEdge::Bottom, 0.65, 0x5aba_ebff, 0xcbe4_f6ff),
            (0.35, RowEdge::Bottom, 0.7, 0x59b8_ebff, 0xcae3_f5ff),
            (0.35, RowEdge::Bottom, 0.8, 0x55b7_ebff, 0xc8e3_f5ff),
            (0.35, RowEdge::Bottom, 0.85, 0x50b5_eaff, 0xc7e2_f6ff),
            (0.35, RowEdge::Bottom, 0.9, 0x4bb3_e9ff, 0xc6e2_f5ff),
            (0.35, RowEdge::Bottom, 0.95, 0x45b0_eaff, 0xc3e1_f6ff),
            (0.3, RowEdge::Top, 0.6, 0x5ebb_ebff, 0xcbe4_f5ff),
            (0.3, RowEdge::Top, 0.7, 0x5aba_ebff, 0xcbe3_f5ff),
            (0.3, RowEdge::Top, 0.8, 0x54b7_ebff, 0xc9e4_f5ff),
            (0.3, RowEdge::Top, 0.9, 0x4bb3_eaff, 0xc6e2_f5ff),
            (0.3, RowEdge::Bottom, 0.5, 0x5ebb_ecff, 0xcbe4_f5ff),
            (0.3, RowEdge::Bottom, 0.6, 0x5dbb_ebff, 0xcce5_f5ff),
            (0.3, RowEdge::Bottom, 0.7, 0x5bba_ecff, 0xcae3_f5ff),
            (0.3, RowEdge::Bottom, 0.8, 0x56b7_eaff, 0xc8e4_f5ff),
            (0.3, RowEdge::Bottom, 0.9, 0x4bb3_eaff, 0xc6e1_f5ff),
            (0.25, RowEdge::Top, 0.75, 0x59b9_ecff, 0xcbe3_f6ff),
            (0.25, RowEdge::Bottom, 0.5, 0x60bc_ecff, 0xcce4_f5ff),
            (0.25, RowEdge::Bottom, 0.75, 0x59b9_ebff, 0xcae3_f6ff),
            (1.3, RowEdge::Top, 0.7, 0x3eae_e9ff, 0xc3e0_f5ff),
            (1.3, RowEdge::Top, 0.8, 0x42af_e9ff, 0xc3e1_f5ff),
            (1.3, RowEdge::Top, 0.9, 0x41af_e9ff, 0xc3e1_f5ff),
            (1.3, RowEdge::Bottom, 0.7, 0x3eae_e9ff, 0xc3e0_f5ff),
            (1.3, RowEdge::Bottom, 0.8, 0x42af_e9ff, 0xc3e1_f5ff),
            (1.3, RowEdge::Bottom, 0.9, 0x41af_e9ff, 0xc3e1_f5ff),
            (1.4, RowEdge::Top, 0.8, 0x3faf_e9ff, 0xc2e1_f5ff),
            (1.4, RowEdge::Bottom, 0.8, 0x3faf_e9ff, 0xc2e1_f5ff),
            (0.5, RowEdge::Bottom, 0.5, 0x54b7_eaff, 0xc9e3_f5ff),
            (1.05, RowEdge::Top, 0.55, 0x3eae_eaff, 0xc3e0_f5ff),
            (1.05, RowEdge::Top, 0.6, 0x40af_eaff, 0xc3e0_f5ff),
            (1.05, RowEdge::Top, 0.65, 0x43b0_eaff, 0xc3e1_f5ff),
            (1.05, RowEdge::Top, 0.7, 0x44b1_eaff, 0xc4e0_f5ff),
            (1.05, RowEdge::Top, 0.75, 0x45b0_eaff, 0xc4e1_f5ff),
            (1.05, RowEdge::Top, 0.8, 0x45b2_e9ff, 0xc4e1_f5ff),
            (1.05, RowEdge::Top, 0.85, 0x45b1_e9ff, 0xc4e1_f5ff),
            (1.05, RowEdge::Top, 0.9, 0x43b0_e9ff, 0xc4e1_f5ff),
            (1.05, RowEdge::Top, 0.95, 0x40af_e9ff, 0xc3e0_f5ff),
            (1.05, RowEdge::Bottom, 0.55, 0x3eae_eaff, 0xc3e0_f5ff),
            (1.05, RowEdge::Bottom, 0.6, 0x40af_eaff, 0xc3e0_f5ff),
            (1.05, RowEdge::Bottom, 0.65, 0x43b0_eaff, 0xc3e1_f5ff),
            (1.05, RowEdge::Bottom, 0.7, 0x44b1_eaff, 0xc4e0_f5ff),
            (1.05, RowEdge::Bottom, 0.75, 0x45b0_eaff, 0xc4e1_f5ff),
            (1.05, RowEdge::Bottom, 0.8, 0x46b2_e9ff, 0xc4e1_f5ff),
            (1.05, RowEdge::Bottom, 0.85, 0x45b1_e9ff, 0xc4e1_f5ff),
            (1.05, RowEdge::Bottom, 0.9, 0x43b0_e9ff, 0xc4e1_f5ff),
            (1.05, RowEdge::Bottom, 0.95, 0x40af_e9ff, 0xc3e0_f5ff),
            (1.15, RowEdge::Top, 0.6, 0x3eae_e9ff, 0xc3e0_f5ff),
            (1.15, RowEdge::Top, 0.65, 0x40af_eaff, 0xc3e0_f5ff),
            (1.15, RowEdge::Top, 0.7, 0x42b0_eaff, 0xc3e1_f5ff),
            (1.15, RowEdge::Top, 0.75, 0x43b1_eaff, 0xc3e0_f5ff),
            (1.15, RowEdge::Top, 0.8, 0x44b0_eaff, 0xc4e1_f5ff),
            (1.15, RowEdge::Top, 0.85, 0x44b1_e9ff, 0xc4e1_f5ff),
            (1.15, RowEdge::Top, 0.9, 0x42b0_e9ff, 0xc4e1_f5ff),
            (1.15, RowEdge::Top, 0.95, 0x40af_e9ff, 0xc3e1_f6ff),
            (1.15, RowEdge::Bottom, 0.6, 0x3eae_e9ff, 0xc3e0_f5ff),
            (1.15, RowEdge::Bottom, 0.65, 0x40af_eaff, 0xc3e0_f5ff),
            (1.15, RowEdge::Bottom, 0.7, 0x42b0_eaff, 0xc3e1_f5ff),
            (1.15, RowEdge::Bottom, 0.75, 0x43b1_eaff, 0xc3e0_f5ff),
            (1.15, RowEdge::Bottom, 0.8, 0x44b0_eaff, 0xc4e1_f5ff),
            (1.15, RowEdge::Bottom, 0.85, 0x44b1_e9ff, 0xc4e1_f5ff),
            (1.15, RowEdge::Bottom, 0.9, 0x42b0_e9ff, 0xc4e1_f5ff),
            (1.15, RowEdge::Bottom, 0.95, 0x40af_e9ff, 0xc3e1_f6ff),
            (1.35, RowEdge::Top, 0.7, 0x3eae_e9ff, 0xc3e0_f5ff),
            (1.35, RowEdge::Top, 0.75, 0x3faf_eaff, 0xc3e0_f5ff),
            (1.35, RowEdge::Top, 0.8, 0x41b0_eaff, 0xc3e1_f5ff),
            (1.35, RowEdge::Top, 0.85, 0x41b0_e9ff, 0xc3e0_f5ff),
            (1.35, RowEdge::Top, 0.9, 0x41af_e9ff, 0xc3e1_f5ff),
            (1.35, RowEdge::Top, 0.95, 0x3faf_e9ff, 0xc3e1_f5ff),
            (1.35, RowEdge::Bottom, 0.7, 0x3eae_e9ff, 0xc3e0_f5ff),
            (1.35, RowEdge::Bottom, 0.75, 0x3faf_eaff, 0xc3e0_f5ff),
            (1.35, RowEdge::Bottom, 0.8, 0x41b0_eaff, 0xc3e1_f5ff),
            (1.35, RowEdge::Bottom, 0.85, 0x41b0_e9ff, 0xc3e0_f5ff),
            (1.35, RowEdge::Bottom, 0.9, 0x41af_e9ff, 0xc3e1_f5ff),
            (1.35, RowEdge::Bottom, 0.95, 0x3faf_e9ff, 0xc3e1_f5ff),
            (1.45, RowEdge::Top, 0.75, 0x3eae_e9ff, 0xc3e0_f5ff),
            (1.45, RowEdge::Top, 0.8, 0x3faf_eaff, 0xc3e0_f5ff),
            (1.45, RowEdge::Top, 0.85, 0x40af_e9ff, 0xc2e1_f5ff),
            (1.45, RowEdge::Top, 0.9, 0x40af_e9ff, 0xc3e0_f5ff),
            (1.45, RowEdge::Top, 0.95, 0x3fae_e9ff, 0xc2e1_f5ff),
            (1.45, RowEdge::Bottom, 0.75, 0x3eae_e9ff, 0xc3e0_f5ff),
            (1.45, RowEdge::Bottom, 0.8, 0x3faf_eaff, 0xc3e0_f5ff),
            (1.45, RowEdge::Bottom, 0.85, 0x40af_e9ff, 0xc2e1_f5ff),
            (1.45, RowEdge::Bottom, 0.9, 0x40af_e9ff, 0xc3e0_f5ff),
            (1.45, RowEdge::Bottom, 0.95, 0x3fae_e9ff, 0xc2e1_f5ff),
            (1.55, RowEdge::Top, 0.8, 0x3dae_e9ff, 0xc3e0_f5ff),
            (1.55, RowEdge::Top, 0.85, 0x3eaf_e9ff, 0xc3e0_f5ff),
            (1.55, RowEdge::Top, 0.9, 0x3faf_e9ff, 0xc2e0_f5ff),
            (1.55, RowEdge::Top, 0.95, 0x3faf_e9ff, 0xc2e0_f5ff),
            (1.55, RowEdge::Bottom, 0.8, 0x3eae_e9ff, 0xc3e0_f5ff),
            (1.55, RowEdge::Bottom, 0.85, 0x3eaf_e9ff, 0xc3e0_f5ff),
            (1.55, RowEdge::Bottom, 0.9, 0x3faf_e9ff, 0xc2e0_f5ff),
            (1.55, RowEdge::Bottom, 0.95, 0x3faf_e9ff, 0xc2e0_f5ff),
            (1.65, RowEdge::Top, 0.85, 0x3dae_e9ff, 0xc3e0_f5ff),
            (1.65, RowEdge::Top, 0.9, 0x3eae_e9ff, 0xc3e0_f5ff),
            (1.65, RowEdge::Top, 0.95, 0x3faf_e9ff, 0xc2e0_f5ff),
            (1.65, RowEdge::Bottom, 0.85, 0x3dae_e9ff, 0xc3e0_f5ff),
            (1.65, RowEdge::Bottom, 0.9, 0x3eae_e9ff, 0xc3e0_f5ff),
            (1.65, RowEdge::Bottom, 0.95, 0x3faf_e9ff, 0xc2e0_f5ff),
            (1.7, RowEdge::Top, 0.9, 0x3dae_e9ff, 0xc3e0_f5ff),
            (1.7, RowEdge::Bottom, 0.9, 0x3dae_e9ff, 0xc3e0_f5ff),
        ],
    ),
    (
        [0x1416_18ff, 0x1d1f_22ff, 0x3dae_e9ff, 0x1b41_55ff],
        [
            (0.9, RowEdge::Top, 0.6, 0x3ca7_dfff, 0x1b3f_53ff),
            (0.9, RowEdge::Top, 0.7, 0x3ba6_ddff, 0x1b3f_52ff),
            (0.9, RowEdge::Top, 0.8, 0x3ba5_dcff, 0x1c3f_52ff),
            (0.9, RowEdge::Top, 0.9, 0x3ca8_e0ff, 0x1b40_52ff),
            (0.9, RowEdge::Bottom, 0.5, 0x3caa_e4ff, 0x1b40_53ff),
            (0.9, RowEdge::Bottom, 0.6, 0x3ca7_e0ff, 0x1b40_53ff),
            (0.9, RowEdge::Bottom, 0.7, 0x3ba6_ddff, 0x1b3f_52ff),
            (0.9, RowEdge::Bottom, 0.8, 0x3ba5_ddff, 0x1b3f_52ff),
            (0.9, RowEdge::Bottom, 0.9, 0x3ba8_e1ff, 0x1b3f_52ff),
            (0.8, RowEdge::Top, 0.6, 0x3aa5_dbff, 0x1b3f_51ff),
            (0.8, RowEdge::Top, 0.8, 0x3aa4_dbff, 0x1c3f_52ff),
            (0.8, RowEdge::Bottom, 0.6, 0x3ba5_dcff, 0x1b3f_51ff),
            (0.8, RowEdge::Bottom, 0.8, 0x3ba4_dbff, 0x1b3f_51ff),
            (0.75, RowEdge::Top, 0.75, 0x3aa2_d9ff, 0x1b3f_51ff),
            (0.75, RowEdge::Bottom, 0.5, 0x3ba5_ddff, 0x1b3f_52ff),
            (0.75, RowEdge::Bottom, 0.75, 0x3aa3_d9ff, 0x1b3e_51ff),
            (0.7, RowEdge::Top, 0.6, 0x3aa1_d7ff, 0x1b3e_50ff),
            (0.7, RowEdge::Top, 0.7, 0x3aa1_d7ff, 0x1b3e_50ff),
            (0.7, RowEdge::Top, 0.8, 0x3aa2_d8ff, 0x1b3e_51ff),
            (0.7, RowEdge::Top, 0.9, 0x3ba6_dfff, 0x1b3f_52ff),
            (0.7, RowEdge::Bottom, 0.6, 0x3ba2_d7ff, 0x1b3e_51ff),
            (0.7, RowEdge::Bottom, 0.7, 0x3aa1_d7ff, 0x1b3e_50ff),
            (0.7, RowEdge::Bottom, 0.8, 0x3ba2_d8ff, 0x1b3f_51ff),
            (0.7, RowEdge::Bottom, 0.9, 0x3ba7_dfff, 0x1b40_52ff),
            (0.6, RowEdge::Top, 0.6, 0x3a9e_d2ff, 0x1b3e_4fff),
            (0.6, RowEdge::Top, 0.8, 0x3aa1_d6ff, 0x1b3e_50ff),
            (0.6, RowEdge::Bottom, 0.6, 0x399e_d3ff, 0x1b3d_4fff),
            (0.6, RowEdge::Bottom, 0.8, 0x3aa0_d6ff, 0x1b3e_50ff),
            (1.25, RowEdge::Top, 0.75, 0x3dab_e5ff, 0x1b40_54ff),
            (1.25, RowEdge::Bottom, 0.75, 0x3dab_e5ff, 0x1b40_54ff),
            (0.95, RowEdge::Top, 0.55, 0x3caa_e3ff, 0x1b40_54ff),
            (0.95, RowEdge::Top, 0.6, 0x3ca8_e1ff, 0x1b40_53ff),
            (0.95, RowEdge::Top, 0.65, 0x3ba8_e0ff, 0x1b3f_52ff),
            (0.95, RowEdge::Top, 0.7, 0x3ba7_deff, 0x1b3f_52ff),
            (0.95, RowEdge::Top, 0.8, 0x3ba6_deff, 0x1c40_53ff),
            (0.95, RowEdge::Top, 0.85, 0x3ba7_dfff, 0x1b40_53ff),
            (0.95, RowEdge::Top, 0.9, 0x3ba8_e2ff, 0x1b40_53ff),
            (0.95, RowEdge::Top, 0.95, 0x3dab_e5ff, 0x1b41_54ff),
            (0.95, RowEdge::Bottom, 0.55, 0x3cab_e4ff, 0x1b41_54ff),
            (0.95, RowEdge::Bottom, 0.6, 0x3ba9_e2ff, 0x1b40_53ff),
            (0.95, RowEdge::Bottom, 0.65, 0x3ca8_e0ff, 0x1b40_53ff),
            (0.95, RowEdge::Bottom, 0.7, 0x3ba7_dfff, 0x1b3f_52ff),
            (0.95, RowEdge::Bottom, 0.8, 0x3ba6_ddff, 0x1b3f_52ff),
            (0.95, RowEdge::Bottom, 0.85, 0x3ca7_dfff, 0x1b3f_53ff),
            (0.95, RowEdge::Bottom, 0.9, 0x3ca8_e1ff, 0x1b3f_53ff),
            (0.95, RowEdge::Bottom, 0.95, 0x3cab_e4ff, 0x1b40_54ff),
            (0.85, RowEdge::Top, 0.55, 0x3ca7_dfff, 0x1b40_53ff),
            (0.85, RowEdge::Top, 0.6, 0x3ba6_ddff, 0x1b3f_52ff),
            (0.85, RowEdge::Top, 0.65, 0x3ba5_dcff, 0x1b3f_52ff),
            (0.85, RowEdge::Top, 0.7, 0x3ba4_dbff, 0x1b3f_51ff),
            (0.85, RowEdge::Top, 0.75, 0x3ba5_dbff, 0x1b3f_52ff),
            (0.85, RowEdge::Top, 0.8, 0x3ba5_dcff, 0x1c3f_52ff),
            (0.85, RowEdge::Top, 0.85, 0x3ba6_ddff, 0x1b3f_51ff),
            (0.85, RowEdge::Top, 0.9, 0x3ca7_e0ff, 0x1b40_53ff),
            (0.85, RowEdge::Top, 0.95, 0x3cab_e4ff, 0x1b40_54ff),
            (0.85, RowEdge::Bottom, 0.5, 0x3ca8_e1ff, 0x1b40_53ff),
            (0.85, RowEdge::Bottom, 0.55, 0x3ba7_dfff, 0x1b3f_52ff),
            (0.85, RowEdge::Bottom, 0.6, 0x3ba6_deff, 0x1b3f_52ff),
            (0.85, RowEdge::Bottom, 0.65, 0x3ba5_ddff, 0x1b3f_52ff),
            (0.85, RowEdge::Bottom, 0.7, 0x3ba4_dcff, 0x1b3f_51ff),
            (0.85, RowEdge::Bottom, 0.75, 0x3ba4_dbff, 0x1b3f_52ff),
            (0.85, RowEdge::Bottom, 0.8, 0x3ba5_dcff, 0x1b3e_51ff),
            (0.85, RowEdge::Bottom, 0.85, 0x3ba5_deff, 0x1b3f_52ff),
            (0.85, RowEdge::Bottom, 0.9, 0x3ba7_e1ff, 0x1b3f_53ff),
            (0.85, RowEdge::Bottom, 0.95, 0x3dab_e4ff, 0x1b41_54ff),
            (0.65, RowEdge::Top, 0.55, 0x3aa1_d6ff, 0x1b3e_51ff),
            (0.65, RowEdge::Top, 0.6, 0x399f_d4ff, 0x1b3d_50ff),
            (0.65, RowEdge::Top, 0.65, 0x39a0_d5ff, 0x1b3e_50ff),
            (0.65, RowEdge::Top, 0.7, 0x3a9f_d5ff, 0x1b3e_50ff),
            (0.65, RowEdge::Top, 0.75, 0x3aa1_d6ff, 0x1b3e_50ff),
            (0.65, RowEdge::Top, 0.8, 0x3aa1_d7ff, 0x1b3e_51ff),
            (0.65, RowEdge::Top, 0.85, 0x3aa3_daff, 0x1b3f_51ff),
            (0.65, RowEdge::Top, 0.9, 0x3ba6_deff, 0x1b3f_52ff),
            (0.65, RowEdge::Top, 0.95, 0x3da9_e2ff, 0x1b40_54ff),
            (0.65, RowEdge::Bottom, 0.5, 0x3aa2_d8ff, 0x1b3e_50ff),
            (0.65, RowEdge::Bottom, 0.55, 0x3aa0_d6ff, 0x1c3e_50ff),
            (0.65, RowEdge::Bottom, 0.6, 0x3aa0_d5ff, 0x1b3e_50ff),
            (0.65, RowEdge::Bottom, 0.65, 0x39a0_d5ff, 0x1b3d_4fff),
            (0.65, RowEdge::Bottom, 0.7, 0x3a9f_d5ff, 0x1b3e_50ff),
            (0.65, RowEdge::Bottom, 0.75, 0x39a0_d5ff, 0x1b3e_50ff),
            (0.65, RowEdge::Bottom, 0.8, 0x3ba1_d7ff, 0x1b3f_51ff),
            (0.65, RowEdge::Bottom, 0.85, 0x3ba3_daff, 0x1b3f_51ff),
            (0.65, RowEdge::Bottom, 0.9, 0x3ba6_deff, 0x1b3f_52ff),
            (0.65, RowEdge::Bottom, 0.95, 0x3caa_e3ff, 0x1b40_54ff),
            (0.55, RowEdge::Top, 0.55, 0x399d_d1ff, 0x1c3d_4fff),
            (0.55, RowEdge::Top, 0.6, 0x399d_d0ff, 0x1b3d_4fff),
            (0.55, RowEdge::Top, 0.65, 0x389d_d1ff, 0x1b3d_4eff),
            (0.55, RowEdge::Top, 0.7, 0x399d_d1ff, 0x1b3d_4fff),
            (0.55, RowEdge::Top, 0.75, 0x399e_d3ff, 0x1b3e_50ff),
            (0.55, RowEdge::Top, 0.8, 0x3aa0_d5ff, 0x1b3d_50ff),
            (0.55, RowEdge::Top, 0.85, 0x3aa2_d8ff, 0x1b3f_51ff),
            (0.55, RowEdge::Top, 0.9, 0x3ba6_ddff, 0x1b3f_52ff),
            (0.55, RowEdge::Top, 0.95, 0x3ca9_e2ff, 0x1b40_53ff),
            (0.55, RowEdge::Bottom, 0.5, 0x399e_d2ff, 0x1b3c_4fff),
            (0.55, RowEdge::Bottom, 0.55, 0x3a9d_d2ff, 0x1c3d_4fff),
            (0.55, RowEdge::Bottom, 0.6, 0x399d_d1ff, 0x1b3d_4fff),
            (0.55, RowEdge::Bottom, 0.65, 0x389d_d1ff, 0x1b3c_4fff),
            (0.55, RowEdge::Bottom, 0.7, 0x399d_d1ff, 0x1b3d_4fff),
            (0.55, RowEdge::Bottom, 0.75, 0x3a9e_d3ff, 0x1b3e_50ff),
            (0.55, RowEdge::Bottom, 0.8, 0x3aa0_d5ff, 0x1b3e_50ff),
            (0.55, RowEdge::Bottom, 0.85, 0x3ba2_d8ff, 0x1b3e_50ff),
            (0.55, RowEdge::Bottom, 0.9, 0x3ba5_ddff, 0x1b3f_52ff),
            (0.55, RowEdge::Bottom, 0.95, 0x3da9_e2ff, 0x1b40_54ff),
            (1.1, RowEdge::Top, 0.6, 0x3cac_e7ff, 0x1b40_54ff),
            (1.1, RowEdge::Top, 0.7, 0x3ca9_e2ff, 0x1b40_53ff),
            (1.1, RowEdge::Top, 0.8, 0x3ca8_e1ff, 0x1b40_53ff),
            (1.1, RowEdge::Top, 0.9, 0x3caa_e3ff, 0x1b40_53ff),
            (1.1, RowEdge::Bottom, 0.6, 0x3cac_e7ff, 0x1b40_54ff),
            (1.1, RowEdge::Bottom, 0.7, 0x3ca9_e2ff, 0x1b40_53ff),
            (1.1, RowEdge::Bottom, 0.8, 0x3ca8_e0ff, 0x1b40_53ff),
            (1.1, RowEdge::Bottom, 0.9, 0x3caa_e3ff, 0x1b40_53ff),
            (1.2, RowEdge::Top, 0.8, 0x3ca9_e2ff, 0x1c40_53ff),
            (1.2, RowEdge::Bottom, 0.8, 0x3ca9_e2ff, 0x1b40_53ff),
            (0.45, RowEdge::Top, 0.55, 0x399a_cdff, 0x1b3c_4eff),
            (0.45, RowEdge::Top, 0.6, 0x389a_ccff, 0x1b3c_4eff),
            (0.45, RowEdge::Top, 0.65, 0x389a_cdff, 0x1b3c_4dff),
            (0.45, RowEdge::Top, 0.7, 0x399b_ceff, 0x1b3c_4eff),
            (0.45, RowEdge::Top, 0.75, 0x399c_d1ff, 0x1b3d_4fff),
            (0.45, RowEdge::Top, 0.8, 0x3a9e_d3ff, 0x1b3d_4fff),
            (0.45, RowEdge::Top, 0.85, 0x3aa1_d7ff, 0x1b3f_50ff),
            (0.45, RowEdge::Top, 0.9, 0x3ba4_dcff, 0x1b3e_52ff),
            (0.45, RowEdge::Top, 0.95, 0x3ca8_e2ff, 0x1b40_54ff),
            (0.45, RowEdge::Bottom, 0.5, 0x389a_cdff, 0x1b3c_4eff),
            (0.45, RowEdge::Bottom, 0.55, 0x389a_cdff, 0x1c3d_4eff),
            (0.45, RowEdge::Bottom, 0.6, 0x3999_ccff, 0x1b3c_4eff),
            (0.45, RowEdge::Bottom, 0.65, 0x389a_ceff, 0x1b3c_4eff),
            (0.45, RowEdge::Bottom, 0.7, 0x399b_ceff, 0x1b3c_4eff),
            (0.45, RowEdge::Bottom, 0.75, 0x399c_d1ff, 0x1b3d_4fff),
            (0.45, RowEdge::Bottom, 0.8, 0x399f_d2ff, 0x1b3d_50ff),
            (0.45, RowEdge::Bottom, 0.85, 0x3aa0_d7ff, 0x1b3e_50ff),
            (0.45, RowEdge::Bottom, 0.9, 0x3ba4_dcff, 0x1b3f_51ff),
            (0.45, RowEdge::Bottom, 0.95, 0x3ca9_e1ff, 0x1b40_53ff),
            (0.4, RowEdge::Top, 0.6, 0x3898_caff, 0x1b3c_4dff),
            (0.4, RowEdge::Top, 0.8, 0x3a9e_d2ff, 0x1b3e_4fff),
            (0.4, RowEdge::Bottom, 0.6, 0x3898_caff, 0x1b3b_4eff),
            (0.4, RowEdge::Bottom, 0.8, 0x399d_d1ff, 0x1b3d_50ff),
            (0.35, RowEdge::Top, 0.55, 0x3897_c8ff, 0x1c3b_4dff),
            (0.35, RowEdge::Top, 0.6, 0x3897_c8ff, 0x1b3b_4cff),
            (0.35, RowEdge::Top, 0.65, 0x3797_caff, 0x1b3b_4dff),
            (0.35, RowEdge::Top, 0.7, 0x3898_cbff, 0x1b3c_4dff),
            (0.35, RowEdge::Top, 0.8, 0x3a9d_d1ff, 0x1b3e_4fff),
            (0.35, RowEdge::Top, 0.85, 0x3a9f_d5ff, 0x1b3e_50ff),
            (0.35, RowEdge::Top, 0.9, 0x3aa3_dbff, 0x1b3e_51ff),
            (0.35, RowEdge::Top, 0.95, 0x3ca9_e1ff, 0x1b40_53ff),
            (0.35, RowEdge::Bottom, 0.55, 0x3896_c8ff, 0x1c3b_4dff),
            (0.35, RowEdge::Bottom, 0.6, 0x3797_c8ff, 0x1b3b_4dff),
            (0.35, RowEdge::Bottom, 0.65, 0x3798_c9ff, 0x1b3b_4cff),
            (0.35, RowEdge::Bottom, 0.7, 0x3898_cbff, 0x1b3c_4dff),
            (0.35, RowEdge::Bottom, 0.8, 0x399c_d0ff, 0x1b3d_4fff),
            (0.35, RowEdge::Bottom, 0.85, 0x3aa0_d5ff, 0x1b3e_4fff),
            (0.35, RowEdge::Bottom, 0.9, 0x3ba4_daff, 0x1b3f_51ff),
            (0.35, RowEdge::Bottom, 0.95, 0x3ca8_e1ff, 0x1b40_53ff),
            (0.3, RowEdge::Top, 0.6, 0x3795_c5ff, 0x1b3b_4cff),
            (0.3, RowEdge::Top, 0.7, 0x3797_c9ff, 0x1b3b_4dff),
            (0.3, RowEdge::Top, 0.8, 0x399b_d0ff, 0x1c3d_4eff),
            (0.3, RowEdge::Top, 0.9, 0x3ba4_daff, 0x1b3e_51ff),
            (0.3, RowEdge::Bottom, 0.5, 0x3794_c6ff, 0x1b3b_4cff),
            (0.3, RowEdge::Bottom, 0.6, 0x3795_c6ff, 0x1b3b_4dff),
            (0.3, RowEdge::Bottom, 0.7, 0x3898_c9ff, 0x1b3c_4cff),
            (0.3, RowEdge::Bottom, 0.8, 0x399c_ceff, 0x1b3e_4fff),
            (0.3, RowEdge::Bottom, 0.9, 0x3ba3_daff, 0x1b3f_51ff),
            (0.25, RowEdge::Top, 0.75, 0x3898_cbff, 0x1b3c_4eff),
            (0.25, RowEdge::Bottom, 0.5, 0x3793_c4ff, 0x1b3a_4bff),
            (0.25, RowEdge::Bottom, 0.75, 0x3898_cbff, 0x1b3c_4eff),
            (1.3, RowEdge::Top, 0.7, 0x3cac_e7ff, 0x1b41_54ff),
            (1.3, RowEdge::Top, 0.8, 0x3daa_e4ff, 0x1b40_54ff),
            (1.3, RowEdge::Top, 0.9, 0x3cab_e4ff, 0x1b40_54ff),
            (1.3, RowEdge::Bottom, 0.7, 0x3cac_e7ff, 0x1b41_54ff),
            (1.3, RowEdge::Bottom, 0.8, 0x3daa_e4ff, 0x1b40_54ff),
            (1.3, RowEdge::Bottom, 0.9, 0x3cab_e4ff, 0x1b40_54ff),
            (1.4, RowEdge::Top, 0.8, 0x3cac_e6ff, 0x1c40_54ff),
            (1.4, RowEdge::Bottom, 0.8, 0x3cac_e6ff, 0x1b40_54ff),
            (0.5, RowEdge::Bottom, 0.5, 0x399c_d0ff, 0x1b3c_4eff),
            (1.05, RowEdge::Top, 0.55, 0x3cad_e8ff, 0x1b41_55ff),
            (1.05, RowEdge::Top, 0.6, 0x3cab_e6ff, 0x1b40_54ff),
            (1.05, RowEdge::Top, 0.65, 0x3caa_e4ff, 0x1b40_54ff),
            (1.05, RowEdge::Top, 0.7, 0x3ca9_e2ff, 0x1b40_53ff),
            (1.05, RowEdge::Top, 0.75, 0x3ca8_e1ff, 0x1b40_53ff),
            (1.05, RowEdge::Top, 0.8, 0x3ca8_e0ff, 0x1b40_52ff),
            (1.05, RowEdge::Top, 0.85, 0x3ca7_e0ff, 0x1b40_52ff),
            (1.05, RowEdge::Top, 0.9, 0x3ca9_e2ff, 0x1b40_53ff),
            (1.05, RowEdge::Top, 0.95, 0x3cab_e5ff, 0x1b41_54ff),
            (1.05, RowEdge::Bottom, 0.55, 0x3cad_e8ff, 0x1b41_55ff),
            (1.05, RowEdge::Bottom, 0.6, 0x3cab_e6ff, 0x1b40_54ff),
            (1.05, RowEdge::Bottom, 0.65, 0x3caa_e4ff, 0x1b40_54ff),
            (1.05, RowEdge::Bottom, 0.7, 0x3ca9_e2ff, 0x1b40_53ff),
            (1.05, RowEdge::Bottom, 0.75, 0x3ca8_e1ff, 0x1b40_53ff),
            (1.05, RowEdge::Bottom, 0.8, 0x3ca8_e0ff, 0x1b40_52ff),
            (1.05, RowEdge::Bottom, 0.85, 0x3ca7_e0ff, 0x1b40_52ff),
            (1.05, RowEdge::Bottom, 0.9, 0x3ca9_e2ff, 0x1b40_53ff),
            (1.05, RowEdge::Bottom, 0.95, 0x3cab_e5ff, 0x1b41_54ff),
            (1.15, RowEdge::Top, 0.6, 0x3cad_e8ff, 0x1b41_55ff),
            (1.15, RowEdge::Top, 0.65, 0x3cac_e6ff, 0x1b40_54ff),
            (1.15, RowEdge::Top, 0.7, 0x3dab_e4ff, 0x1b40_54ff),
            (1.15, RowEdge::Top, 0.75, 0x3caa_e3ff, 0x1b40_54ff),
            (1.15, RowEdge::Top, 0.8, 0x3ca9_e2ff, 0x1b40_54ff),
            (1.15, RowEdge::Top, 0.85, 0x3ca9_e2ff, 0x1b40_53ff),
            (1.15, RowEdge::Top, 0.9, 0x3ca9_e3ff, 0x1b40_53ff),
            (1.15, RowEdge::Top, 0.95, 0x3cab_e5ff, 0x1b41_54ff),
            (1.15, RowEdge::Bottom, 0.6, 0x3cad_e8ff, 0x1b41_55ff),
            (1.15, RowEdge::Bottom, 0.65, 0x3cac_e6ff, 0x1b40_54ff),
            (1.15, RowEdge::Bottom, 0.7, 0x3dab_e4ff, 0x1b40_54ff),
            (1.15, RowEdge::Bottom, 0.75, 0x3caa_e3ff, 0x1b40_54ff),
            (1.15, RowEdge::Bottom, 0.8, 0x3ca9_e2ff, 0x1b40_54ff),
            (1.15, RowEdge::Bottom, 0.85, 0x3ca9_e2ff, 0x1b40_53ff),
            (1.15, RowEdge::Bottom, 0.9, 0x3ca9_e3ff, 0x1b40_53ff),
            (1.15, RowEdge::Bottom, 0.95, 0x3cab_e5ff, 0x1b41_54ff),
            (1.35, RowEdge::Top, 0.7, 0x3cad_e8ff, 0x1b41_55ff),
            (1.35, RowEdge::Top, 0.75, 0x3cac_e7ff, 0x1b40_55ff),
            (1.35, RowEdge::Top, 0.8, 0x3dab_e5ff, 0x1b40_54ff),
            (1.35, RowEdge::Top, 0.85, 0x3dab_e5ff, 0x1b40_54ff),
            (1.35, RowEdge::Top, 0.9, 0x3dab_e5ff, 0x1b40_54ff),
            (1.35, RowEdge::Top, 0.95, 0x3dac_e6ff, 0x1b41_54ff),
            (1.35, RowEdge::Bottom, 0.7, 0x3cad_e8ff, 0x1b41_55ff),
            (1.35, RowEdge::Bottom, 0.75, 0x3cac_e7ff, 0x1b40_55ff),
            (1.35, RowEdge::Bottom, 0.8, 0x3dab_e5ff, 0x1b40_54ff),
            (1.35, RowEdge::Bottom, 0.85, 0x3dab_e5ff, 0x1b40_54ff),
            (1.35, RowEdge::Bottom, 0.9, 0x3dab_e5ff, 0x1b40_54ff),
            (1.35, RowEdge::Bottom, 0.95, 0x3dac_e6ff, 0x1b41_54ff),
            (1.45, RowEdge::Top, 0.75, 0x3dad_e8ff, 0x1b41_55ff),
            (1.45, RowEdge::Top, 0.8, 0x3cac_e7ff, 0x1b40_55ff),
            (1.45, RowEdge::Top, 0.85, 0x3dac_e6ff, 0x1b40_54ff),
            (1.45, RowEdge::Top, 0.9, 0x3dac_e6ff, 0x1b40_54ff),
            (1.45, RowEdge::Top, 0.95, 0x3dac_e7ff, 0x1b41_55ff),
            (1.45, RowEdge::Bottom, 0.75, 0x3dad_e8ff, 0x1b41_55ff),
            (1.45, RowEdge::Bottom, 0.8, 0x3cac_e7ff, 0x1b40_55ff),
            (1.45, RowEdge::Bottom, 0.85, 0x3dac_e6ff, 0x1b40_54ff),
            (1.45, RowEdge::Bottom, 0.9, 0x3dac_e6ff, 0x1b40_54ff),
            (1.45, RowEdge::Bottom, 0.95, 0x3dac_e7ff, 0x1b41_55ff),
            (1.55, RowEdge::Top, 0.8, 0x3dad_e9ff, 0x1b41_55ff),
            (1.55, RowEdge::Top, 0.85, 0x3cad_e7ff, 0x1b41_55ff),
            (1.55, RowEdge::Top, 0.9, 0x3dad_e7ff, 0x1b41_55ff),
            (1.55, RowEdge::Top, 0.95, 0x3dad_e8ff, 0x1b41_55ff),
            (1.55, RowEdge::Bottom, 0.8, 0x3dad_e8ff, 0x1b41_55ff),
            (1.55, RowEdge::Bottom, 0.85, 0x3cad_e7ff, 0x1b41_55ff),
            (1.55, RowEdge::Bottom, 0.9, 0x3dad_e7ff, 0x1b41_55ff),
            (1.55, RowEdge::Bottom, 0.95, 0x3dad_e8ff, 0x1b41_55ff),
            (1.65, RowEdge::Top, 0.85, 0x3dad_e9ff, 0x1b41_55ff),
            (1.65, RowEdge::Top, 0.9, 0x3cad_e8ff, 0x1b41_55ff),
            (1.65, RowEdge::Top, 0.95, 0x3dad_e8ff, 0x1b41_55ff),
            (1.65, RowEdge::Bottom, 0.85, 0x3dad_e9ff, 0x1b41_55ff),
            (1.65, RowEdge::Bottom, 0.9, 0x3cad_e8ff, 0x1b41_55ff),
            (1.65, RowEdge::Bottom, 0.95, 0x3dad_e8ff, 0x1b41_55ff),
            (1.7, RowEdge::Top, 0.9, 0x3dad_e8ff, 0x1b41_54ff),
            (1.7, RowEdge::Bottom, 0.9, 0x3dad_e8ff, 0x1b41_54ff),
        ],
    ),
];

/// The share of the alternate row's colour in the device row holding a selected alternate row's
/// edge, in 255ths: the scale, the selected row's cover of that device row, the share. The row's
/// colour is the selection's fill plus that share of the alternate row's colour less the fill,
/// rounded to the nearest 8-bit level; at a cover of 1/2 only at the bottom edge, above it at
/// either edge.
// `list.selected_edge_fills` under other colours: kde-more.md K1069 (measured, probe Q47, Q29's
// table with a pure palette, Base #000000, AlternateBase #0000ff, Highlight #ff0000, the edges
// moved by 1 to 3 px, rows 25 and 37 high, the view focused and not, scales 0.95 to 0.5 by 0.05,
// each run twice): every such device row is the fill and the alternate row's colour alone, its
// share the same at every row height, place, focus and edge within 1/255 and set by the scale
// and the cover only; the shares give K747 to K998's read colours under Breeze's own palettes
// within 1 per channel. The cells here are the (scale, cover) read with one share; (0.7, 0.5),
// (0.8, 0.6) and (0.85, 0.55) read two and are left out, as is every cell not read; at a cover of
// 1/2 only bottom edges were read
const SELECTED_EDGE_SHARES: [(f32, f32, u8); 43] = [
    (0.95, 0.6, 9),
    (0.95, 0.65, 11),
    (0.95, 0.7, 13),
    (0.95, 0.75, 14),
    (0.95, 0.8, 14),
    (0.95, 0.85, 13),
    (0.95, 0.9, 10),
    (0.95, 0.95, 6),
    (0.9, 0.5, 7),
    (0.9, 0.6, 11),
    (0.9, 0.7, 15),
    (0.9, 0.8, 15),
    (0.9, 0.9, 11),
    (0.85, 0.5, 10),
    (0.85, 0.6, 14),
    (0.85, 0.7, 17),
    (0.85, 0.8, 17),
    (0.85, 0.85, 15),
    (0.85, 0.95, 6),
    (0.8, 0.8, 18),
    (0.75, 0.5, 16),
    (0.75, 0.75, 21),
    (0.7, 0.6, 23),
    (0.7, 0.7, 24),
    (0.7, 0.8, 21),
    (0.7, 0.9, 13),
    (0.65, 0.5, 23),
    (0.65, 0.55, 25),
    (0.65, 0.6, 25),
    (0.65, 0.65, 26),
    (0.65, 0.8, 22),
    (0.65, 0.9, 14),
    (0.65, 0.95, 8),
    (0.6, 0.6, 28),
    (0.6, 0.8, 24),
    (0.55, 0.5, 29),
    (0.55, 0.55, 31),
    (0.55, 0.6, 31),
    (0.55, 0.65, 31),
    (0.55, 0.75, 28),
    (0.55, 0.8, 25),
    (0.55, 0.85, 21),
    (0.5, 0.5, 32),
];

/// The width of a table cell's pen, centred on the cell's edge and cut by
/// the cell's clip, which leaves its inner half.
// `list.highlight` in a table: kde-more.md K217, K449: 1: one antialiased `drawRect` of the cell's
// rect with a pen of width 1, centred on the cell's edge (breezehelper.cpp
// `Helper::renderViewItemPosition`, `Invalid`, at breeze v6.8.4), the painter clipped to the cell's
// device rect (qcommonstyle.cpp `QCommonStyle::drawControl`, `CE_ItemViewItem`, at qtbase v6.12.1;
// measured, probe G8: 1,024 of 1,024 edges within 2 steps)
const TABLE_CELL_PEN_WIDTH: f32 = 1.0;

/// The width of a column header's line, on its bottom edge alone.
// `list.header` stroke: kde.md B22: `drawLine(rect.bottomLeft(), rect.bottomRight())`, the
// section's own last row (breezestyle.cpp `Style::drawHeaderSectionControl` at breeze v6.8.4;
// measured 2026-12-15, `widgets_{light,dark}.png`: line row 333)
const LIST_HEADER_LINE_WIDTH: f32 = 1.0;

/// The weight of the title of a header section that holds a selected cell.
// `list.header_label` SELECTED: kde-more.md K248 (measured 2026-12-16): bold in a `QTableView`,
// in every state, disabled too (qcommonstyle.cpp `CE_HeaderLabel`, qheaderview.cpp
// `initStyleOptionForIndex` at qtbase v6.12.1)
const LIST_HEADER_SELECTED_WEIGHT: u16 = 700;

/// The alpha of the line under a header beyond its last section.
// `list.header_rest` stroke: kde-more.md K227: `alphaColor(ButtonText, 0.1)` (breezestyle.cpp
// `drawHeaderEmptyAreaControl` at breeze v6.8.4)
const LIST_HEADER_REST_LINE_ALPHA: f32 = 0.1;

/// A column header's padding above, left and right.
// `list.header` padding: kde.md B22: `Header_MarginWidth` 6 round the contents, the label 6 from
// each side (breezemetrics.h, breezestyle.cpp `Style::headerSectionSizeFromContents`,
// `headerLabelRect` at breeze v6.8.4)
const LIST_HEADER_PADDING: f32 = 6.0;

/// A column header's padding below, from its line's inner edge: the line
/// lies in the 6 px margin.
// `list.header` padding bottom: kde.md B22: 6 - 1, a header of 6 + 18 + 5 + 1 = 30 at Noto Sans 10
// (breezestyle.cpp `Style::headerSectionSizeFromContents`, `drawHeaderSectionControl` at breeze
// v6.8.4; measured 2026-12-15, `widgets_{light,dark}.png`: fill rows 304-332, line row 333)
const LIST_HEADER_PADDING_BOTTOM: f32 = 5.0;

/// The groove's thickness across the bar.
// `scrollbar.groove_width`: kde.md U38: 21 (breezemetrics.h:97, breezestyle.cpp:831 at breeze
// v6.8.2; measured 2026-11-13)
const SCROLLBAR_GROOVE_WIDTH: f32 = 21.0;

/// The handle's thickness across the bar.
// `scrollbar.thumb_width`: kde.md U39: 8 (breezemetrics.h:98, breezestyle.cpp:6380-6382 at breeze
// v6.8.2; measured 2026-11-13, columns 7..14)
const SCROLLBAR_THUMB_WIDTH: f32 = 8.0;

/// The handle's path radius, half the handle's width: one radius, over
/// half the path's width across the bar, so cut there to 3.4995 and kept
/// along it.
// `scrollbar.thumb` corners: probe FP2 (kde-measure/batch/frame-pen2-rows.md, row 6, scales 1 and
// 0.75): the 1.001 pen on a path 0.5005 inside the 8 px handle, 6.999 across, its corners quarter
// ellipses of 3.4995 across and 4.0 along the bar, as `drawRoundedRect` cuts a radius of 4.0 on each
// axis to half the side (probe H4 (a); `QtPath::rounded_rect`); the radius is half the handle's 8, not
// half the path's 6.999 (breezehelper.cpp:1274-1287 at breeze f0b1d75)
const SCROLLBAR_THUMB_PATH_RADIUS: f32 = SCROLLBAR_THUMB_WIDTH / 2.0;

/// The handle's corners: the path's radius and the unstated inset, half
/// the 1.001 pen.
const SCROLLBAR_THUMB_CORNERS: f32 = SCROLLBAR_THUMB_PATH_RADIUS + SCROLLBAR_HANDLE_PEN_WIDTH / 2.0;

/// The handle's least length along the bar.
// `scrollbar.min_thumb_length`: kde.md U40: 20 (breezemetrics.h:99, breezestyle.cpp:833 at breeze
// v6.8.2; measured 2026-11-13)
const SCROLLBAR_MIN_THUMB_LENGTH: f32 = 20.0;

/// The room at either end of the groove that the handle does not enter: the
/// bar's arrows, which Breeze does not draw there.
// `scrollbar.track.padding` at the bar's ends: kde-more.md K300 (the arrows are zones of 3 px at the
// ends), K172 (the handle at the bar's first place: y 3 to 22) (measured)
const SCROLLBAR_ARROW_LENGTH: f32 = 3.0;

/// Whether the bar overlays the content.
// `scrollbar.overlay_mode`: kde.md U41: `SH_ScrollBar_Transient` 0 (measured 2026-11-13)
const SCROLLBAR_OVERLAY: bool = false;

/// The width of the scroll bar's line along its inner edge (spec §5, `S1`):
/// `PenWidth::Frame`, 1.001, as the extent of an integer `QRect`, so 1 px.
// `scrollbar.track` stroke: the 1.001 as an integer's extent, 1 (breezestyle.cpp:8213-8232,
// breezemetrics.h:25 at breeze f0b1d75)
const SCROLLBAR_LINE_WIDTH: f32 = 1.0;

/// The width of the pen of the scroll bar handle's outline (spec §5, `S2`):
/// `PenWidth::Frame`.
// `scrollbar.thumb` stroke: `PenWidth::Frame` 1.001 (breezehelper.cpp:1274-1287,
// breezemetrics.h:25 at breeze f0b1d75)
const SCROLLBAR_HANDLE_PEN_WIDTH: f32 = 1.001;

/// A tooltip's padding left and right.
// `tooltip.border.padding.left`: kde.md B7: QTipLabel's margin 1 + `ToolTip_FrameWidth` 3, then
// its indent 1 on the left and `QSize extra(1, 0)` on the right, less the 1 px line
// (qtooltip.cpp:107-110, :148 at qtbase v6.11.0; breezemetrics.h:148 at breeze v6.8.2; measured:
// the text starts 5 from the outer edge)
const TOOLTIP_PADDING_HORIZONTAL: f32 = 4.0;

/// A tooltip's padding above and below.
// `tooltip.border.padding.top`: kde.md U42: margin 1 + `ToolTip_FrameWidth` 3 from the edge, less
// the 1 px line (qtooltip.cpp:107 at qtbase v6.11.0; breezemetrics.h:148 at breeze v6.8.2;
// measured: 26 px tall for an 18 px line)
const TOOLTIP_PADDING_VERTICAL: f32 = 3.0;

/// A tooltip's greatest width.
// `tooltip.max_width`: kde.md U43 (a), kde-more.md O8: Qt Quick's, the text wrapped at `gridUnit *
// 14` = 252 + its padding 6 a side, the only limit KDE publishes (ToolTip.qml:78, :33 at
// qqc2-desktop-style v6.31.0, unchanged at v6.33.0)
const TOOLTIP_MAX_WIDTH: f32 = 264.0;

/// A single-line text field's least height.
// `input.min_height`: kde.md U44: the floor, a line of at least 14 + 2 x 1 + 2 x 6
// (qlineedit.cpp:668 at qtbase v6.11.0; breezestyle.cpp:3347, breezemetrics.h:50 at breeze v6.8.2;
// measured: 32 at 10 pt, from the 18 px line)
const INPUT_MIN_HEIGHT: f32 = 28.0;

/// The character a password field shows for each of its characters.
// `input.password_mask`: kde-more.md K823 (measured, probe Q37): ● U+25CF
const PASSWORD_MASK: char = '\u{25cf}';

/// How long a character typed into a password field shows, in milliseconds.
// `input.password_reveal_ms`: kde-more.md K823 (measured, probe Q37): the mask's delay 0
const PASSWORD_REVEAL_MS: u32 = 0;

/// A single-line text field's padding left and right.
// `input.border.padding.left`: platform-facts.md (§2.4): inside the frame line,
// LineEdit_FrameWidth 6 + QLineEdit's margins 2 / 1 − the 1px line (measured 2026-09-28: 8 / 7
// from the outer edge)
const INPUT_PADDING_HORIZONTAL: f32 = 7.0;

/// A single-line text field's padding above and below.
// `input.border.padding.top`: kde.md U45: `LineEdit_FrameWidth` 6 + `verticalMargin` 1 - the
// line 1 (breezemetrics.h:50 at breeze v6.8.2; qlineedit_p.cpp:35 at qtbase v6.11.0; measured:
// 32 = 18 + 2 x (6 + 1))
const INPUT_PADDING_VERTICAL: f32 = 6.0;

/// A multi-line text field's padding left and right.
// `text_area.border.padding.left`: platform-facts.md (§2.29): inside the frame line,
// Frame_FrameWidth 2 + QTextDocument's documentMargin 4 − the 1px line (measured 2026-09-28: 6
// from the outer edge)
const TEXT_AREA_PADDING_HORIZONTAL: f32 = 5.0;

/// A multi-line text field's padding above and below.
// `text_area.border.padding.top`: kde.md U46, kde-more.md O10: the frame 2 + the document margin
// 4 - the line 1 (breezemetrics.h:41, breezestyle.cpp:712 at breeze v6.8.2; qtextdocument_p.cpp
// `documentMargin` at qtbase v6.12.1; measured 2026-09-28, platform-facts.md (§2.29))
const TEXT_AREA_PADDING_VERTICAL: f32 = 5.0;

/// A link's background, at rest and hovered.
// `link.background_color`: kde.md U47: none drawn, Kirigami's LinkButton is a `Label` without a
// background (templates/LinkButton.qml:27-140 at kirigami v6.31.0)
// `link.hover_background`: platform-facts.md (§2.28): KDE hover_background **(none)**,
// transparent as background_color
const LINK_BACKGROUND: Color = srgb8(0x0000_0000);

/// The line a link's text is drawn with while it is enabled.
// `link.underline_enabled`: kde.md U48, B18, the link widget alone: `font.underline: enabled`, no
// line on a disabled link (controls/LinkButton.qml:12 at kirigami v6.31.0). A link in a Markdown
// document draws no line (kde-more.md K837): `rich_text.link`
const LINK_DECORATION: DecorationKind = DecorationKind::Underline;

/// The thickness of a slider's groove across it.
// `slider.track_height`: kde.md U49: 6 (breezemetrics.h:125, breezestyle.cpp:3291 at breeze
// v6.8.2; measured)
const SLIDER_TRACK_HEIGHT: f32 = 6.0;

/// The radius of a slider's and a progress bar's groove, a pill of the
/// 6 px groove.
// `slider.track`, `slider.active_track`, `progress_bar.track`, `progress_bar.fill` corners: kde.md
// D18, B1, B3: `radius(0.5 * Metrics::ProgressBar_Thickness)`, the slider's groove drawn alike
// (breezehelper.cpp:1086-1095, :1211 at breeze v6.8.2)
const GROOVE_RADIUS: f32 = 3.0;

/// The width of the line round a slider's and a progress bar's groove.
// `slider.track`, `slider.active_track`, `progress_bar.track`, `progress_bar.fill` stroke: kde.md
// D17, B1, B2, B3: the `PenWidth::Frame` pen, 1.001 (breezemetrics.h), on the rectangle inset by
// 0.5, so inside the box (breezehelper.cpp `Helper::renderSliderGroove`,
// `Helper::renderProgressBarGroove` at breeze v6.8.4; measured)
const GROOVE_LINE_WIDTH: f32 = 1.001;

/// The diameter of a slider's handle.
// `slider.thumb_diameter`: kde.md U50: `Slider_ControlThickness` 20 is the cell, the handle is
// drawn 1 inside it (breezehelper.cpp:1176; breezemetrics.h:126 at breeze v6.8.2; measured
// 2026-11-20: 18 px from edge to edge)
const SLIDER_THUMB_DIAMETER: f32 = 18.0;

/// The room round a slider's handle inside its space.
// `slider.thumb` margin: kde.md U50: the handle is drawn 1 inside its `Slider_ControlThickness` 20
// (breezehelper.cpp `renderSliderHandle`, breezemetrics.h at breeze v6.8.4); kde-more.md K130's
// measured row (2026-12-15): `SC_SliderHandle` 20 x 20, the slider 20 across, 23 and 26 with
// marks on one and both sides, its end marks 10 inside
const SLIDER_THUMB_MARGIN: f32 = 1.0;

/// The length of a slider's tick marks.
// `slider.tick_length`: kde-more.md K130 (settled 2026-12-15), S §3.1: the painted length 9, a
// 1 px line between two points 8 apart (`Slider_TickLength` 8) with both ends painted
// (breezemetrics.h, breezestyle.cpp `drawSliderComplexControl` at breeze v6.8.4; measured,
// `widgets_*.png`: mark rows 400 to 408)
const SLIDER_TICK_LENGTH: f32 = 9.0;

/// The length of a slider's tick marks above (left of) the groove alone.
// `slider.tick_length_above_only`: kde-more.md K130's measured rows, S §3.1: with marks above or
// left alone Breeze lays the handle's space and the groove 1 px nearer them and the widget's edge
// cuts the marks to 8 rows (in 23 rows the marks at 0 to 7, the groove at 9 to 14, row 22 empty),
// light and dark, enabled and disabled; with marks on both sides each is 9 (breezestyle.cpp
// `drawSliderComplexControl`, `sliderTickMarksLength` at breeze v6.8.4; measured 2026-12-15,
// offscreen Breeze 6.8.4, Qt 6.12.1, `kde-measure/more-controls/`)
const SLIDER_TICK_LENGTH_ABOVE_ONLY: f32 = 8.0;

/// The width of a slider's tick mark.
// `slider.tick` least width: kde-more.md K130: a line 1 px wide (U51; breezestyle.cpp
// `drawSliderComplexControl` at breeze v6.8.4)
const SLIDER_TICK_WIDTH: f32 = 1.0;

/// The space between a tick mark and the groove, on the side facing it.
// `slider.tick` margin: kde-more.md K130 (settled 2026-12-15), S §3.1: one free row between the
// groove's last row and the mark (`Slider_TickMarginWidth` 2 from that row; breezemetrics.h,
// breezestyle.cpp `drawSliderComplexControl` at breeze v6.8.4; measured, `widgets_*.png`)
const SLIDER_TICK_MARGIN_TOWARD: f32 = 1.0;

/// The space beyond a tick mark, on the side away from the groove.
// `slider.tick` margin: kde-more.md K130 (settled 2026-12-15), S §3.1: the mark ends on the
// slider's last row (measured, `widgets_*.png`)
const SLIDER_TICK_MARGIN_AWAY: f32 = 0.0;

/// The width of a slider handle's outline.
// `slider.thumb_border_line_width`: kde.md U52: 1.001 (breezehelper.cpp:1185 at breeze v6.8.2;
// measured)
const SLIDER_THUMB_BORDER_WIDTH: f32 = 1.001;

/// The thickness of a progress bar's groove.
// `progress_bar.track_height`: kde.md U53: 6 (breezemetrics.h:116, breezestyle.cpp:2285 at breeze
// v6.8.2; measured)
const PROGRESS_BAR_TRACK_HEIGHT: f32 = 6.0;

/// A progress bar's least length.
// `progress_bar.min_width`: kde.md U54: `qMax(size.width(), int(Metrics::ProgressBar_Thickness))`
// (breezestyle.cpp:3731 at breeze v6.8.2)
const PROGRESS_BAR_MIN_WIDTH: f32 = 6.0;

/// The width of a progress bar groove's outline.
// `progress_bar.border.line_width`: kde.md U55: 1.001 (breezehelper.cpp:1215 at breeze v6.8.2)
const PROGRESS_BAR_BORDER_WIDTH: f32 = 1.001;

/// A progress bar's padding left and right.
// `progress_bar.border.padding.left`: platform-facts.md (§2.10): 0; 0, the contents rect is the
// groove's with only its length cut to the progress (breezestyle.cpp:2304, :2329-2338)
const PROGRESS_BAR_PADDING_HORIZONTAL: f32 = 0.0;

/// A progress bar's padding above and below.
// `progress_bar.border.padding.top`: kde.md U56: 0, the contents are the groove's `rect.height()`
// (breezestyle.cpp:2333 at breeze v6.8.2)
const PROGRESS_BAR_PADDING_VERTICAL: f32 = 0.0;

/// The time a busy bar's stripes take to move one pair, 28 px.
// `progress_bar.indeterminate_period_ms`: kde-more.md K56: 28 px in 800 ms, linear, endless, in
// reading direction, not changed by the speed setting (breeze.kcfg `ProgressBarBusyStepDuration`,
// breezebusyindicatorengine.cpp at breeze v6.8.4), so not scaled by `AnimationDurationFactor`;
// K489, K490 (measured): breezerc `[Style] ProgressBarBusyStepDuration`'s default, the time of
// one 28 px period
const PROGRESS_BUSY_PERIOD_MS: u32 = 800;

/// The time between two moves of a busy bar's stripes: Breeze moves them
/// once an animation tick.
// `progress_bar.fill` busy: kde-more.md K532 (measured, the offscreen platform): 178 to 196 paints
// in 3 s, every 15 to 17 ms, a mean of 15.98 to 16.00 ms, at every step duration, the stripes'
// place changing only at those ticks
const BUSY_FRAME_MS: u32 = 16;

/// The period a busy bar's stripes are seen to move in, and whether against
/// the reading direction ([`stripes_motion`]): `breezerc`'s
/// `[Style] ProgressBarBusyStepDuration` where the reader read it (K490:
/// 400, 800 and 1600 ms measured; below 0 250 ms, as the reader reads it,
/// K515), else [`PROGRESS_BUSY_PERIOD_MS`], seen at [`BUSY_FRAME_MS`]
/// ([`seen_stripes_motion`]); 0, the stripes standing still, where its
/// `ProgressBarAnimated` is false (K492), with a factor too (K517).
/// Neither `AnimationDurationFactor` nor `AnimationsEnabled` changes it
/// (K494, K495), in Qt Quick's busy bar either (K531).
fn stripes_motion(system: Option<&SystemOverrides>) -> (u32, bool) {
    if system.and_then(|s| s.kde_progress_bar_animated) == Some(false) {
        return (0, false);
    }
    seen_stripes_motion(
        system
            .and_then(|s| s.kde_progress_bar_busy_step_ms)
            .unwrap_or(PROGRESS_BUSY_PERIOD_MS),
    )
}

/// The period a busy bar's stripes are seen to move in, in milliseconds per
/// stripe pair, and whether against the reading direction, where Breeze
/// moves them one pair in `step_ms` and shows them once a frame of
/// [`BUSY_FRAME_MS`] (K532, measured: every step duration is taken as
/// written, and the stripes move 28 × 16 / `step_ms` px a frame, seen as the
/// nearer of the pairs, a move wrapped into (−14, 14] px; 0 a frame stands
/// them still). So from 32 ms up the period is `step_ms` itself; below it
/// the move a frame is folded: 1, 2, 4, 8 and 16 ms stand still, 5 ms is
/// seen as 80 ms, 15 as 240, 17 as 272 backwards, 30 as 34 backwards (half a
/// pair a frame, a flicker). 0 stands them still.
fn seen_stripes_motion(step_ms: u32) -> (u32, bool) {
    let frame = u64::from(BUSY_FRAME_MS);
    let step = u64::from(step_ms);
    let Some(ahead) = frame.checked_rem(step) else {
        return (0, false);
    };
    let behind = step.saturating_sub(ahead);
    let (moved, reversed) = if ahead.saturating_mul(2) <= step {
        (ahead, false)
    } else {
        (behind, true)
    };
    // `frame × step / moved` ms, rounded: at most 16 × 31 below 32 ms, `step_ms` from 32 up
    // (where `moved` is 16).
    let period = frame
        .saturating_mul(step)
        .saturating_mul(2)
        .saturating_add(moved)
        .checked_div(moved.saturating_mul(2))
        .and_then(|period| u32::try_from(period).ok());
    match period {
        Some(period) => (period, reversed),
        None => (0, false),
    }
}

/// Whether a busy bar's stripes move whatever the motion preference is.
// `progress_bar.indeterminate_ignores_motion`: kde-more.md K56: the speed setting does not change
// the stripes, only `ProgressBarAnimated` stops them; K110: they still move at
// `AnimationDurationFactor` 0, which the reader reads as `MotionPreference::None`
const PROGRESS_BUSY_IGNORES_MOTION: bool = true;

/// The width of each of a busy bar's stripes.
// `progress_bar.indeterminate_stripes` width: kde-more.md K56: `ProgressBar_BusyIndicatorSize` 14
// (breezemetrics.h, breezehelper.cpp `renderProgressBarBusyContents` at breeze v6.8.4)
const PROGRESS_BUSY_STRIPE_WIDTH: f32 = 14.0;

/// How far a busy bar's second stripe is mixed from the accent towards the
/// window.
// `progress_bar.indeterminate_stripes` colour: kde-more.md K56: the accent mixed 70 % towards the
// window, computed #badcef / #294d61 (breezehelper.cpp `renderProgressBarBusyContents` at breeze
// v6.8.4)
const PROGRESS_BUSY_STRIPE_MIX: f64 = 0.7;

/// Between a progress bar's groove and the box of its value's text.
// `progress_bar.label_gap`: kde-more.md K237 (measured): `ProgressBar_ItemSpacing` 4
// (breezemetrics.h, breezestyle.cpp `progressBarGrooveRect` at breeze v6.8.4)
const PROGRESS_LABEL_GAP: f32 = 4.0;

/// Between the box of a progress bar's text and the bar's edge.
// `progress_bar.label_end_inset`: kde-more.md K237 (measured): `Frame_FrameWidth` 2
// (breezemetrics.h, breezestyle.cpp `progressBarLabelRect` at breeze v6.8.4)
const PROGRESS_LABEL_END_INSET: f32 = 2.0;

/// The width of a splitter's divider.
// `splitter.divider_width`: kde.md U57: 1 (breezemetrics.h:169, breezestyle.cpp:874 at breeze
// v6.8.2; measured)
const SPLITTER_DIVIDER_WIDTH: f32 = 1.0;

/// A spinner's drawn diameter: the icon's.
// `spinner.diameter`: kde-more.md K69: the control is 36, the icon in it is drawn at 32, centred,
// as `Kirigami.Icon` rounds down to the next icon size (BusyIndicator.qml at qqc2-desktop-style
// v6.33.0; icon.cpp `updatePaintedGeometry`, `roundToIconSize`, units.cpp `roundedIconSize` at
// kirigami v6.33.0); S §2.2 "32 px"; supersedes kde.md U58's 36, the control's size
const SPINNER_DIAMETER: f32 = 32.0;

/// The square a spinner's icon stands in.
// `spinner.room`: kde-more.md K69, K134: 2 x gridUnit 18, the control's size, the 32 px icon
// centred in it (BusyIndicator.qml `implicitWidth`, `anchors.centerIn` at qqc2-desktop-style
// v6.33.0; units.cpp at kirigami v6.33.0)
const SPINNER_ROOM: f32 = 36.0;

/// The sizes a spinner's icon is rounded down to.
// `spinner.icon_sizes`: kde-more.md K69: `Kirigami.Icon` draws the icon at the control's size
// rounded down to an icon size: 16, 22, 32, 48 from 16 up to below 64, the size itself below 16
// and from 64 on (icon.cpp `updatePaintedGeometry`, `roundToIconSize` true by default, units.cpp
// `IconSizes::roundedIconSize` at kirigami v6.33.0)
const SPINNER_ICON_SIZES: [f32; 5] = [16.0, 22.0, 32.0, 48.0, 64.0];

/// A spinner's turn.
// `spinner.period_ms`: kde.md B10, kde-more.md K68: one turn in 2000 ms, linear, clockwise, not
// changed by the speed setting (BusyIndicator.qml:93 at qqc2-desktop-style v6.31.0)
const SPINNER_PERIOD_MS: f32 = 2000.0;

/// A menu item's least height.
// `menu.min_row_height`: platform-facts.md (§2.6): min_row_height, the larger of the text's
// height, the 20 px arrow and check box columns and the icon column, plus 1, plus
// MenuItem_MarginHeight 4 above and below: 29 wherever the text line and the icon are 20 px or
// less, the text + 9 above that (breezestyle.cpp:3663-3667, breezemetrics.h:57, :84, :87 at breeze
// f0b1d75; measured)
const MENU_ROW_MIN_HEIGHT: f32 = 29.0;

/// The gap between a menu item's icon and its text.
// `menu.icon_text_gap`: platform-facts.md (§2.6): icon_text_gap, Qt's icon column is the widest
// icon + 4, Breeze centres a 16 px icon in it and starts the text MenuItem_ItemSpacing 2 + 1 after
// the column's last pixel, (20 − 16) / 2 + 2 = 4 (breezestyle.cpp:6096-6099, breezemetrics.h:58
// at breeze f0b1d75; measured)
const MENU_ICON_TEXT_GAP: f32 = 4.0;

/// The size of a menu item's icon where the icon theme states no small size
/// (kde.md R8: the icon theme's `SmallDefault`).
// `menu.icon_size`: platform-facts.md (§2.6): KIconLoader's Small, 16
const MENU_ICON_SIZE: f32 = 16.0;

/// The radius of a menu item's highlight.
// `menu.border.corner_radius`: kde.md B11: 5 as the outline's radius; platform-facts.md (§2.6)'s
// frameRadius(PenWidth::Frame), Frame_FrameRadius 5 − 0.5 × int(PenWidth::Frame) = 4.5, is the
// pen's centre line on `strokedRect` (breezehelper.h:345-348, breezehelper.cpp:382-400 at breeze
// v6.8.2; `corner.py`); probe FP: the active item's path radius 4.5, [`FRAME_PATH_INSET`] inside
// the action's rectangle ([`FRAME_RADIUS`])
const MENU_ITEM_RADIUS: f32 = FRAME_RADIUS;

/// A menu item's padding above.
// `menu.border.padding.top`: platform-facts.md (§2.6): border.padding_vertical,
// MenuItem_MarginHeight = 4
const MENU_ITEM_PADDING_TOP: f32 = 4.0;

/// A menu item's padding below: `MenuItem_MarginHeight` and the one pixel
/// Breeze adds to the content's height, which its whole-number centring
/// leaves under the content.
// `menu.item` padding.bottom: kde-more.md K181: `MenuItem_MarginHeight` 4 and the 1 px
// `menuItemSizeFromContents` adds ("to follow QQC2 style more closely"); `drawMenuItemControl`
// places each piece by `centerRect`, `rect.top() + (rect.height() - height) / 2`, so the odd
// pixel stays under the content (breezestyle.cpp, breezemetrics.h at breeze v6.8.4; measured,
// `kde-measure/design-run-5/` `menu_x1.txt`: the text line 4 below the item's top and 5 above
// its bottom at every font whose line is 20 or more)
const MENU_ITEM_PADDING_BOTTOM: f32 = 5.0;

/// A menu item's padding on its leading side.
// `menu.border.padding.left`: platform-facts.md (§2.6): border.padding_horizontal, in a menu
// with icons and no checkable items, KDE's default: 14 left, MenuItem_MarginWidth 4 +
// MenuItem_TextLeftMargin 8 + (20 − 16) / 2 to a 16 px icon; 27 right, MenuItem_MarginWidth 4 +
// MenuButton_IndicatorWidth 20 + MenuItem_ItemSpacing 2 + 1; a menu without icons starts its
// text 16 in (breezestyle.cpp:6053-6065, :6091-6097 at breeze f0b1d75; measured)
const MENU_ITEM_PADDING_LEFT: f32 = 14.0;

/// A menu item's padding on its trailing side.
// `menu.border.padding.right`: kde.md U61: 27 = 4 + 20 + 2 + 1 (breezestyle.cpp:6053, :3659;
// breezemetrics.h:54, :58, :84 at breeze v6.8.2; measured 2026-11-20)
const MENU_ITEM_PADDING_RIGHT: f32 = 27.0;

/// A menu panel's padding left and right.
// `menu.panel_padding_horizontal`: platform-facts.md (§2.6): panel_padding_horizontal,
// panel_padding_vertical, PM_MenuHMargin and PM_MenuVMargin = MenuItem_HighlightGap 4 from the
// panel's outer edge, its 1 px outline included: 3 inside it (breezestyle.cpp:649-651,
// breezemetrics.h:55 at breeze f0b1d75; measured)
const MENU_PANEL_PADDING_HORIZONTAL: f32 = 3.0;

/// A menu panel's padding above and below.
// `menu.panel_padding_vertical`: kde.md U62, kde-more.md K88: 4 less the 1 px line
// (breezestyle.cpp:649-651; breezemetrics.h:55 at breeze v6.8.2; measured 2026-11-13)
const MENU_PANEL_PADDING_VERTICAL: f32 = 3.0;

/// The menu separator's room: its line inset from the items' ends, and the
/// space above and below it.
// `menu.separator` margin: kde-more.md K86, K87: the line runs from 4 px inside the items' width
// on each side, and the separator takes 5 px, 1 for the line and `MenuItem_MarginHeight` 4 once,
// the line in the middle (breezestyle.cpp `drawMenuItemControl`, `menuItemSizeFromContents`;
// breezehelper.cpp `renderSeparator` at breeze v6.8.4; measured 2026-11-13, `out_light.txt`: h=5,
// the line in the third row, from x 8 to 155 in items from x 4 to 159)
const MENU_SEPARATOR_MARGIN: Edges = Edges::new(2.0, 4.0, 2.0, 4.0);

/// The height of the menu separator's line.
// `menu.separator` least height: kde-more.md K87: the separator's 5 px are the 1 px line and its
// room of 2 above and 2 below (breezestyle.cpp `menuItemSizeFromContents`, breezehelper.cpp
// `renderSeparator` at breeze v6.8.4; measured 2026-11-13, h=5, the line in the third row)
const MENU_SEPARATOR_LINE_HEIGHT: f32 = 1.0;

/// The radius of a menu panel's corners.
// `menu.panel` corners: kde.md D30: `Frame_FrameRadius` 5 where the window has an alpha channel
// (breezestyle.cpp:4721; breezehelper.cpp:568 at breeze v6.8.2; measured); probe FP: the path
// radius 4.5, [`FRAME_PATH_INSET`] inside the outline, the combo box's list's too ([`FRAME_RADIUS`])
const MENU_PANEL_RADIUS: f32 = FRAME_RADIUS;

/// The size of a submenu's arrow.
// `menu.submenu_arrow` size: kde-more.md K43: the right arrow, 10, in a column of 20
// (breezestyle.cpp `drawMenuItemControl` at breeze v6.8.4)
const MENU_SUBMENU_ARROW_SIZE: f32 = 10.0;

/// The height of a scroller of a menu taller than the screen.
// `menu.scroller`: kde-more.md K823 (measured, probe Q37): `PM_MenuScrollerHeight` 10
const MENU_SCROLLER_HEIGHT: f32 = 10.0;

/// The square of a menu scroller's arrow.
// `menu.scroller_arrow`: kde-more.md K1005 (measured, probe Q45): the chevron 9 wide and 4.5 high
// of K42's arrow in its square of 10
const MENU_SCROLLER_ARROW_SIZE: f32 = 10.0;

/// The pen of every Breeze arrow.
// `menu.submenu_arrow`, `menu.scroller_arrow`, `combo_box.chevron`, `expander.arrow` stroke width:
// kde-more.md K42: pen 1 (1.001), square ends, mitred corner (breezehelper.cpp `renderArrow` at
// breeze v6.8.4)
const ARROW_STROKE_WIDTH: f32 = 1.001;

/// The check mark: one open line in the box of 16, normalised.
// `marks.check`: kde-more.md K36: one line through (4, 8), (7, 11), (12.5, 5.5) of 16, square
// ends, mitred, the pen 2 (breezehelper.cpp `renderCheckBox` at breeze v6.8.4; qpen.cpp's default
// cap)
const CHECK_MARK_LINE: [[f32; 2]; 3] = [
    [4.0 / 16.0, 8.0 / 16.0],
    [7.0 / 16.0, 11.0 / 16.0],
    [12.5 / 16.0, 5.5 / 16.0],
];

/// The half-checked mark: three squares of 2 in the box of 16, normalised.
// `marks.mixed`: kde-more.md K37: left edges at x 3, 7, 11, all from y 7 to 9 of 16, square
// (breezehelper.cpp `renderCheckBox`, `CheckPartial` at breeze v6.8.4)
const MIXED_MARK_BOXES: [[f32; 4]; 3] = [
    [3.0 / 16.0, 7.0 / 16.0, 2.0 / 16.0, 2.0 / 16.0],
    [7.0 / 16.0, 7.0 / 16.0, 2.0 / 16.0, 2.0 / 16.0],
    [11.0 / 16.0, 7.0 / 16.0, 2.0 / 16.0, 2.0 / 16.0],
];

/// The arrow, pointing down: an open angle in the square of 10, normalised.
// `marks.arrow`: kde-more.md K42: (0.5, 3.5), (5, 8), (9.5, 3.5) in `ArrowSize` 10, square ends,
// mitred (breezehelper.cpp `renderArrow` at breeze v6.8.4)
const ARROW_MARK_LINE: [[f32; 2]; 3] = [
    [0.5 / 10.0, 3.5 / 10.0],
    [5.0 / 10.0, 8.0 / 10.0],
    [9.5 / 10.0, 3.5 / 10.0],
];

/// A checkable menu item shows the whole check box or radio button.
// `menu.check_style`: kde-more.md K40: the whole 16 px check box, unchecked an empty box; a radio
// button for an exclusive group (breezestyle.cpp `drawMenuItemControl` at breeze v6.8.4)
const MENU_CHECK_STYLE: MenuCheckStyle = MenuCheckStyle::Indicator;

/// Where a menu's check box stands, and the room it adds to every item.
// `menu.check_column`: kde-more.md K41: the 20 px cell 4 from the item's left edge, the box at 6;
// the icon column at 31 instead of 12, so 19 more (breezestyle.cpp `drawMenuItemControl`,
// breezemetrics.h `MenuItem_*`, `CheckBox_Size` at breeze v6.8.4)
const MENU_CHECK_COLUMN: [f32; 2] = [6.0, 19.0];

/// Where a submenu opens under KWin Wayland: 4 px over its menu's edge, its
/// top edge level with the item's, so its first item 4 px lower, both ways.
/// Plasma 6.8 starts no X11 session
/// (`docs/issues/0004_kde-hand-overrides-rationale.md` §4.1:
/// plasma-workspace v6.8.2 has no X11 session start-up), so this is the place
/// without a reader, and where the reader read no session type.
// `menu.submenu_offset`: kde-more.md K84, K85; probe Q3, K481, K482 (measured, KWin 6.8.4,
// Qt 6.12.1): the positioner anchored at the item's rectangle with no offset, KWin's configure
// at the item's right edge and top (qwaylandxdgshell.cpp `createPositioner` at qtbase v6.12.1;
// breezestyle.cpp `pixelMetric`, `PM_MenuHMargin` 4, at breeze v6.8.4); right to left kde-more.md
// K913 (measured, kwin_wayland 6.8.4 --virtual, default kwinrc, scale 1, light and dark, by key
// and by pointer): the same 4 px over the menu's left edge, the top level with the item's, Qt
// and KWin agreeing
const MENU_SUBMENU_OFFSET: [f32; 2] = [-4.0, 0.0];

/// Where a submenu opens on X11: 5 px over its menu's edge, Qt's `right()`
/// being the item's last pixel, its first item level with the item, so the
/// panel 4 px higher.
// `menu.submenu_offset`: kde-more.md K84, K85; probe Q3, K483 (measured, Xvfb, Qt 6.12.1)
// (qmenu.cpp `QMenu::internalDelayedPopup` at qtbase v6.12.1; breezestyle.cpp `pixelMetric`,
// `PM_MenuHMargin` 4, at breeze v6.8.4)
const MENU_SUBMENU_OFFSET_X11: [f32; 2] = [-5.0, -4.0];

/// Where a submenu opens on X11 from right to left: 4 px over its menu's
/// left edge, its first item level with the item, so the panel 4 px higher.
// `menu.submenu_offset`: kde-more.md K775 (measured, probe Q35, xcb on Xvfb and offscreen, Qt
// 6.12.1, light and dark, scales 1, 1.25, 1.5 and 2, the keyboard and the pointer: the submenu's
// window ends 4 px right of the menu's left edge, where left to right it starts 5 px left of the
// right edge; its top 4 above the item's top, 64 of 64 readings a run)
const MENU_SUBMENU_OFFSET_X11_RTL: [f32; 2] = [-4.0, -4.0];

/// Where a submenu opens in the session the reader read
/// (`SystemOverrides::kde_x11_session`): X11's place on an X11 session, its
/// own from right to left (X11's differs by a pixel between the directions,
/// K775), else KWin Wayland's, the same both ways (K481, K913).
fn submenu_offset(system: Option<&SystemOverrides>, direction: Direction) -> Option<[f32; 2]> {
    let x11 = system.and_then(|s| s.kde_x11_session) == Some(true);
    match (x11, direction) {
        (false, _) => Some(MENU_SUBMENU_OFFSET),
        (true, Direction::Rtl) => Some(MENU_SUBMENU_OFFSET_X11_RTL),
        (true, _) => Some(MENU_SUBMENU_OFFSET_X11),
    }
}

/// The alpha of a menu section's text.
// `menu.section_label`: kde-more.md K89: bold, the text colour at 0.7 (breezestyle.cpp
// `drawMenuItemControl`, `SH_Menu_SupportsSections` at breeze v6.8.4)
const MENU_SECTION_ALPHA: f32 = 0.7;

/// The weight of a menu section's text.
// `menu.section_label`: kde-more.md K89: bold (breezestyle.cpp `drawMenuItemControl` at breeze
// v6.8.4)
const MENU_SECTION_WEIGHT: u16 = 700;

/// A menu section's room: the text and the line inside the item's margin of
/// 4 at each side, the text centred in the box below the extra top padding
/// of 4, 20 high where the text is lower, 28 high in all; the line 6 after
/// the text's advance.
// `menu.section`: kde-more.md K89 (measured 2026-12-15): the section 28 high, its text 4 inside the
// item, the line 6 after the bold text's advance, on the middle row of the box below the top 4,
// (28 - 4 - 20) / 2 = 2 above and below a text box of 20 (breezestyle.cpp
// `menuItemSizeFromContents`, `drawMenuItemControl`; breezemetrics.h `MenuItem_MarginWidth` at breeze v6.8.4)
const MENU_SECTION: MenuSection = MenuSection {
    padding: Edges::new(6.0, 4.0, 2.0, 4.0),
    min_height: 28.0,
    gap: 6.0,
};

/// The column a submenu's arrow is centred in.
// `menu.arrow_column`: kde-more.md K43: the column of 20 whose right edge is 4 from the item's
// (breezestyle.cpp `drawMenuItemControl` at breeze v6.8.4)
const MENU_ARROW_COLUMN: [f32; 2] = [4.0, 20.0];

/// The label's start in a menu without icons.
// `menu.label_inset`: kde-more.md K41, K89: text without icons at 16 from the item's left edge,
// `MenuItem_MarginWidth` 4 + `MenuItem_TextLeftMargin` 8 + `MenuItem_ExtraLeftMargin` 4; measured
// 2026-12-15: a normal item's text ink 16 inside the item (breezestyle.cpp `drawMenuItemControl`,
// breezemetrics.h at breeze v6.8.4; platform-facts.md §2.6)
const MENU_LABEL_INSET: f32 = 16.0;

/// The least space between a menu item's label box and its shortcut.
// `menu.shortcut_gap`: kde-more.md K897, K899 (measured, probe Q40, 1062 of 1062 menus and K903's
// 216 of 216): an item with a shortcut is B + 46 wide, B the label's bounding width (K898), so
// with the label at `MENU_LABEL_INSET` 16 and the key ending at `MENU_ITEM_PADDING_RIGHT` 27 the
// key stands 3 after the label's box (K902; K874's 4 was ink to ink)
const MENU_SHORTCUT_GAP: f32 = 3.0;

/// The trailing room after a menu item's label box where the item has no
/// shortcut.
// `menu.trailing_padding_without_shortcuts`: kde-more.md K897, K899 (measured, probe Q40): an item
// without a shortcut is B + 30 wide, so with the label at `MENU_LABEL_INSET` 16 the room after
// its box is 14 (K902: Q39's "Save as", B 46 against its advance 45, its ink 15 from the row's
// edge, K873), the widest shortcut added in a menu with shortcuts; K875, K876: a submenu row
// adds no width, its arrow's ink ends 14 from the panel's edge, over a widest label's last glyph
// by 2 device px at 1
const MENU_TRAILING_PADDING_WITHOUT_SHORTCUTS: f32 = 14.0;

/// The width a menu adds to every item for its icons and for its check
/// indicators.
// `menu.width_columns`: kde-more.md K900 (measured, probe Q40, 59 menus at 9, 10 and 11 pt, scales
// 1, 1.25 and 2): an icon (16 px) anywhere in the menu adds 22 to every item, a checkable action
// (check box or radio) 22, both 44; a submenu or a separator nothing, a disabled item as an
// enabled one; K901: the panel's 4 a side (`PM_MenuHMargin` 4) the whole frame, no least width
// down to 42
const MENU_WIDTH_COLUMNS: [f32; 2] = [22.0, 22.0];

/// A menu-bar title's padding left and right.
// `menu.bar_padding_horizontal`: platform-facts.md (§2.6): bar_padding_horizontal,
// bar_padding_vertical, MenuBarItem_MarginWidth = 10; MenuBarItem_MarginHeight = 6
// (breezemetrics.h:93-94, breezestyle.cpp:3598 at breeze f0b1d75; measured)
const MENU_BAR_PADDING_HORIZONTAL: f32 = 10.0;

/// A menu-bar title's padding above and below.
// `menu.bar_padding_vertical`: kde.md U63: `MenuBarItem_MarginHeight` 6 (breezemetrics.h:94,
// breezestyle.cpp:3598 at breeze v6.8.2; measured 2026-11-20)
const MENU_BAR_PADDING_VERTICAL: f32 = 6.0;

/// The radius of a hovered or open menu-bar title's fill.
// `menu_bar.item` corners: kde.md B12: 4.5, no pen, so the fill's own radius (breezestyle.cpp:5872-5876
// at breeze v6.8.2)
const MENU_BAR_ITEM_RADIUS: f32 = 4.5;

/// A tab's least width.
// `tab.min_width`: kde.md U64: 80 (breezemetrics.h:131, breezestyle.cpp:3848 at breeze v6.8.2;
// measured); kde-more.md K257: a text-only tab is max(`TabBar_TabMinWidth` 80, its label's natural
// width + `PM_TabBarTabHSpace` 2 x 8) wide (qtabbar.cpp `QTabBar::tabSizeHint` at qtbase v6.12.1;
// breezestyle.cpp `tabBarTabSizeFromContents` at breeze v6.8.4; measured, 8100 of 8100)
const TAB_MIN_WIDTH: f32 = 80.0;

/// A tab's least height.
// `tab.min_height`: kde.md U65: 30, 34 for a static document bar (breezemetrics.h:132-133,
// breezestyle.cpp:3815 at breeze v6.8.2; measured)
const TAB_MIN_HEIGHT: f32 = 30.0;

/// The gap between two tabs.
// `tab.item_gap`: platform-facts.md (§2.11): QTabBar lays the tabs edge to edge
// (qtabbar.cpp:459-468)
const TAB_ITEM_GAP: f32 = 0.0;

/// The label's distance from a tab's left and right edges; the padding is
/// this less the selected tab's line (kde-more.md K252).
// `tab.border.padding.left`: platform-facts.md (§2.11): TabBar_TabMarginWidth = 8;
// TabBar_TabMarginHeight = 4
const TAB_PADDING_HORIZONTAL: f32 = 8.0;

/// The inset of a tab's text rectangle above and below; the tab's padding is
/// what centring the label in it leaves (kde-more.md K252).
// `tab.border.padding.top`: kde.md U66: `TabBar_TabMarginHeight` 4 (breezemetrics.h:129,
// breezestyle.cpp:824 at breeze v6.8.2)
const TAB_PADDING_VERTICAL: f32 = 4.0;

/// The width of the selected tab's outline: Breeze's pen, whose inner edge
/// the tab's padding counts from.
// `tab.border.line_width`: platform-facts.md (§2.11): PenWidth::Frame = 1.001; kde-more.md K440
// (probe G1, recorded at 0.2 to 2): the current tab's pen 1.001 wide on a path 0.5005 inside the
// tab's sides and top, below scale 1 Qt's thin line drawer (qt_pen/tests.rs
// `breeze_s_current_tab_below_scale_1_is_g1_s_recording`)
const TAB_BORDER_WIDTH: f32 = 1.001;

/// The width of the line a tab bar stands on.
// `tab.bar` stroke: kde-more.md K813 (measured, probe Q37): 1 logical px under a framed bar (1
// device px at 1, 2 at 2, two blended rows at 1.25); a document bar's one device px is
// `TabLayout::QTabBar`'s
const TAB_BAR_LINE_WIDTH: f32 = 1.0;

/// The width of a tab bar's scroll button.
// `tab.scroll_button`: kde-more.md K815 (measured, probe Q37): 16 wide, `PM_TabBarScrollButtonWidth`
const TAB_SCROLL_BUTTON_WIDTH: f32 = 16.0;

/// The size of a tab bar's scroll arrow.
// `tab.scroll_arrow` size: kde-more.md K42: Breeze's arrow in its square of `ArrowSize` 10; K815
// (amended 2026-12-25: the pixel-exact fit at 1.25 and 2, the chevron of K817 turned, 9 high and
// 4.5 deep between the pen's middle lines)
const TAB_SCROLL_ARROW_SIZE: f32 = 10.0;

/// A tab's close button's width and height.
// `tab.close_button` size: kde-more.md K1293 (measured): 16 x 16
const TAB_CLOSE_BUTTON_SIZE: f32 = 16.0;

/// A tab's close button's corner radius: a full disc.
// `tab.close_button` corners: kde-more.md K1293 (measured): a disc of radius 8 fits the hovered
// and the pressed fill with no pixel off
const TAB_CLOSE_BUTTON_RADIUS: f32 = 8.0;

/// The room between a tab's label and its close button.
// `tab.close_button` margin: kde-more.md K341 (measured, tabs 60 to 140 wide, both directions): the
// label's box from 8 to W - 28 in a tab W wide, the button from W - 24, so 4 between them, its
// outer side at the tab's 8 of room
const TAB_CLOSE_BUTTON_GAP: f32 = 4.0;

/// The ForegroundNegative in a hovered tab's close button's fill, the rest
/// Window.
// `tab.close_button` HOVER: kde-more.md K1293 (measured): #e59aa2 / #7d343d, half over Window, 0.5
const TAB_CLOSE_HOVER_SHARE: f64 = 0.5;

/// The ForegroundNegative in a pressed close button's fill, the rest Window.
// `tab.close_button` PRESSED: kde-more.md K1293 (measured): #e07882 / #a23a46
const TAB_CLOSE_PRESSED_SHARE: f64 = 0.7;

/// The size of a tab's close icon.
// `tab.close_icon` size: kde-more.md K1292 (measured): the style's own picture, 16 x 16
const TAB_CLOSE_ICON_SIZE: f32 = 16.0;

/// The width of the two lines of a tab's close icon.
// `tab.close_icon` stroke width: kde-more.md K1292 (measured): 1.02, a fit no pixel of which is
// more than 3 of 255 off
const TAB_CLOSE_ICON_STROKE_WIDTH: f32 = 1.02;

/// The WindowText in a tab's close icon at rest, the rest Window.
// `tab.close_icon` colour: kde-more.md K1292 (measured): #898b8d / #8e9091, half over Window, 0.5
const TAB_CLOSE_ICON_SHARE: f64 = 0.5;

/// The WindowText in the close icon of a disabled tab bar, the rest Window.
// `tab.close_icon` DISABLED: kde-more.md K1292 (measured): #c6c8c9 / #4c4e51, which WindowText at
// 0.2 over Window, both of an enabled tab bar, gives in both schemes; the roles it is drawn from
// were not read
const TAB_CLOSE_ICON_DISABLED_SHARE: f64 = 0.2;

/// How far a framed tab bar's first tab stands in from the tab widget's
/// leading edge.
// `tab.bar` padding: kde-more.md K814 (measured, probe Q37, a `QMainWindow` whose central widget
// is a `QTabWidget`): `tabRect(0)` at window x 1 framed (right to left its right end at 639 of
// 640), 0 in document mode
const TAB_BAR_FRAMED_INSET: f32 = 1.0;

/// How far inside the selected tab's outline its pen's path lies.
// `tab.tab` selected stroke inset: kde-more.md K440 (probe G1, recorded at 0.2 to 2,
// `kde-measure/k266-k267/out_g1_rec_*`; reviews/design-g1-pen.md §2.2): the 1.001 pen on a path
// from x 0.5005 to the width less 0.5005, its top 0.5005 down: half the pen, the unstated inset,
// so the tab states none
const TAB_PATH_INSET: f32 = TAB_BORDER_WIDTH / 2.0;

/// The radius of the selected tab's corners.
// `tab.border.corner_radius`: kde.md B11: 5 as the outline's radius, top corners; platform-facts.md
// (§2.11)'s Frame_FrameRadius 5 − 0.5 × int(PenWidth::Frame) = 4.5 is the pen's centre line
// (breezehelper.cpp:1482, :382-400 at breeze v6.8.2; `corner.py`); probe G1 recorded the path's
// corners of radius 4.5, [`TAB_PATH_INSET`] inside the outline
const TAB_CORNER_RADIUS: f32 = FRAME_PATH_RADIUS + TAB_PATH_INSET;

/// The radius of the selected tab's indicator's upper corners.
// `tab.indicator` corners: kde.md B11, kde-more.md K249: 5, the tab's outline radius before probe
// G1; the indicator, a fill without a pen, not recorded (design-pen-inset.md §4.2: unrecorded
// parts keep what they state)
const TAB_INDICATOR_CORNER_RADIUS: f32 = 5.0;

/// The radius of an unselected end tab's outer upper corner, a fill without a
/// pen.
// `tab.tab` corners at `First` and `Last`: kde-more.md K1283 (read from K249's captures at scales
// 1, 1.25 and 2)
const TAB_END_CORNER_RADIUS: f32 = 5.0;

/// The selected tab's corners: the two upper ones round, the two lower ones
/// square, where the tab is open to its page.
// `tab.tab` selected corners: kde-more.md K249 (measured 2026-12-16 at scales 1, 1.25 and 2, framed
// and in document mode; breezehelper.cpp `Helper::renderTabBarTab` at breeze v6.8.4)
const TAB_CORNERS: Corners = Corners {
    radius: CornerRadius::PerCorner {
        top_left: TAB_CORNER_RADIUS,
        top_right: TAB_CORNER_RADIUS,
        bottom_right: 0.0,
        bottom_left: 0.0,
    },
    ..Corners::NONE
};

/// The selected tab's indicator's corners: its two upper ones round.
// `tab.indicator` corners: kde-more.md K249 (measured): the selected tab's own two upper ones
// (breezehelper.cpp `Helper::renderTabBarTab` at breeze v6.8.4)
const TAB_INDICATOR_CORNERS: Corners = Corners {
    radius: CornerRadius::PerCorner {
        top_left: TAB_INDICATOR_CORNER_RADIUS,
        top_right: TAB_INDICATOR_CORNER_RADIUS,
        bottom_right: 0.0,
        bottom_left: 0.0,
    },
    ..Corners::NONE
};

/// The thickness of the selected tab's indicator.
// `tab.active_indicator_width`: kde.md U67: 3 (breezemetrics.h:137, breezehelper.cpp:1473 at
// breeze v6.8.2; measured, 3 rows of #3daee9)
const TAB_INDICATOR_WIDTH: f32 = 3.0;

/// The tab's edge the indicator lies along.
// `tab.active_indicator_side`: kde.md U68: the top for a North bar (breezehelper.cpp:1471-1481 at
// breeze v6.8.2; measured)
const TAB_INDICATOR_SIDE: TabIndicatorSide = TabIndicatorSide::Top;

/// The thickness of the line under a focused selected tab's label.
// `tab.tab` focus stroke: kde-more.md K164: `renderFocusLine` draws with `QPen(color)`, 1 wide, not
// antialiased (breezehelper.cpp `Helper::renderFocusLine`, breezestyle.cpp
// `drawTabBarTabLabelControl` at breeze v6.8.4; measured,
// `kde-measure/design-run-3/`, its `out_t1_{light,dark}_x{1,2}.txt`: 96 readings of 96)
const TAB_FOCUS_LINE_WIDTH: f32 = 1.0;

/// The distance from the lower edge of a tab label's box to the focus
/// line's centre line ([`FocusKind::Underline`]).
// `tab.tab` focus offset: kde-more.md K164: `renderFocusLine` translates by (0, 2) and draws along
// the box's bottom edge, on the third row below the box (breezehelper.cpp `Helper::renderFocusLine`
// at breeze v6.8.4; measured, `kde-measure/design-run-3/`: 96 readings of 96)
const TAB_FOCUS_LINE_OFFSET: f32 = 2.0;

/// The gap between two toolbar items.
// `toolbar.item_gap`: platform-facts.md (§2.13): ToolBar_ItemSpacing = 0
const TOOLBAR_ITEM_GAP: f32 = 0.0;

/// The tool bar separator's room beside its line, none above and below.
// `toolbar.separator` margin: kde-more.md K239: `ToolBar_SeparatorWidth` 8 (measured), the line at
// half of it, `rect.width() / 2` from the left in both directions, as high as the bar's items
// (measured) (breezemetrics.h, breezehelper.cpp `Helper::renderSeparator` at breeze v6.8.4)
const TOOLBAR_SEPARATOR_MARGIN: Edges = Edges::new(0.0, 3.0, 0.0, 4.0);

/// The width of the tool bar separator's line.
// `toolbar.separator` least width: kde-more.md K239: a pen of 1 without antialiasing (measured)
// (breezehelper.cpp `Helper::renderSeparator` at breeze v6.8.4)
const TOOLBAR_SEPARATOR_LINE_WIDTH: f32 = 1.0;

/// The width a menu-button popup adds to a tool button for its arrow.
// `toolbar.menu_arrow_room`: kde-more.md K821 (measured): 48 wide for a 28 button
const TOOLBAR_MENU_ARROW_ROOM: f32 = 20.0;

/// The width of a movable tool bar's handle box, between its two lines'
/// outer edges.
// `toolbar.handle`: kde-more.md K821 (measured): the lines at x 9 and 13, 5 from edge to edge
const TOOLBAR_HANDLE_WIDTH: f32 = 5.0;

/// The width of each of the handle's two lines.
// `toolbar.handle` stroke: kde-more.md K821 (measured): two 1 px lines
const TOOLBAR_HANDLE_LINE_WIDTH: f32 = 1.0;

/// The room left of a movable tool bar's handle, in both directions.
// `toolbar.handle` margin: kde-more.md K821 (measured): left to right the first line at x 9 after
// the padding 6; right to left (amended 2026-12-25) the first line at x 247, the first button
// ending at 244
const TOOLBAR_HANDLE_MARGIN_LEFT: f32 = 3.0;

/// The room right of a movable tool bar's handle, in both directions.
// `toolbar.handle` margin: kde-more.md K821 (measured): left to right the last line at x 13, the
// first button at x 16; right to left (amended 2026-12-25) the last line at x 251, the padding's
// edge at 254 of 260; the handle's extent 3 + 5 + 2 = 10, `PM_ToolBarHandleExtent`
const TOOLBAR_HANDLE_MARGIN_RIGHT: f32 = 2.0;

/// The width of a tool bar's extension button.
// `toolbar.extension_button`: kde-more.md K821 (measured): 28 x 34, `PM_ToolBarExtensionExtent`
const TOOLBAR_EXTENSION_WIDTH: f32 = 28.0;

/// The width of the tools area's line, the window's, at the foot of its
/// top bars.
// `window.tools_area` bottom line width (0.7.2's `toolbar.border.line_width`): kde.md U69: 1, the
// bottom edge (breezestyle.cpp:1349-1350 at breeze v6.8.2; measured); kde.md B21: the bottom edge
// alone, the tools area's last row (breezestyle.cpp `Style::drawWidgetPrimitive`,
// breezetoolsareamanager.cpp `toolsAreaRect` at breeze v6.8.4; measured 2026-12-15,
// `widgets_{light,dark}.png`: line row 75); kde-more.md K950 (measured): width 1, drawn by the
// window, not by the bar
const TOOLBAR_BORDER_WIDTH: f32 = 1.0;

/// The toolbar's padding left and right.
// `toolbar.border.padding.left`: platform-facts.md (§2.13): ToolBar_ItemMargin = 6 on all four
// sides
const TOOLBAR_PADDING_HORIZONTAL: f32 = 6.0;

/// The toolbar's padding above and below.
// `toolbar.border.padding.top`: kde.md U70: `ToolBar_ItemMargin` 6 (breezemetrics.h:110,
// breezestyle.cpp:808 at breeze v6.8.2); `toolbar.bar` padding bottom: kde.md B21:
// `ToolBar_ItemMargin` 6 on all sides, from the bar's outline, a bar of 6 + 34 + 6 = 46
// (qtoolbarlayout.cpp `QToolBarLayout::updateMarginAndSpacing` at qtbase v6.10.1; breezemetrics.h
// at breeze v6.8.4; measured 2026-12-15, `widgets_{light,dark}.png`: rows 30-75); the line in its
// last row is the window's (kde-more.md K950), so the bar states none
const TOOLBAR_PADDING_VERTICAL: f32 = 6.0;

/// The radius of a toolbar button's corners.
// `toolbar.button` corners: Breeze draws a tool button's frame through the push button's
// renderButtonFrame with no round button (drawPanelButtonToolPrimitive,
// breezestyle.cpp:4572-4612), the frame's pen at frameRadius(PenWidth::Frame), Frame_FrameRadius 5
// − 0.5 × int(PenWidth::Frame) = 4.5, on the rect inset by half the 1.001 pen, so its outer edge
// at 5 (breezehelper.cpp:670-671, :737-739, :1747-1757; breezehelper.h:345-348;
// breezemetrics.h:25, :42 at breeze f0b1d75); `docs/facts/kde/button.toml` on `v0.8.0-rc1` at
// `78ee0efd`,
// `button.body.corners.*` 5px in every variant but `circular`; probe FP
// (`kde-measure/batch/frame-pen-rows.md`, rule 4): the path radius 4.5 recorded, the outline
// [`FRAMED_CONTROL_PATH_INSET`] outside it ([`FRAME_OUTLINE_RADIUS`])
const TOOLBAR_BUTTON_CORNER_RADIUS: f32 = FRAME_OUTLINE_RADIUS;

/// The room round a toolbar button's visible box, inside its widget box.
// `toolbar.button` margin: kde-more.md K149: Breeze draws a tool button's frame inside
// `shadowedRect`, the widget's rectangle less 1 a side (breezehelper.cpp
// `Helper::renderButtonFrame`, breezehelper.h `shadowedRect`, breezemetrics.h at breeze v6.8.4);
// measured 2026-12-15: a 34 x 34 widget, a visible 32 x 32 frame 1 px in
// (`docs/evidence/breeze-offscreen/2026-12-15/widgets_light.png`); probe FP
// (`kde-measure/batch/frame-pen-rows.md`, rule 3): both tool buttons' 1.001 pen on a path 1.5015
// inside the widget, the margin 1 and the path's inset [`FRAMED_CONTROL_PATH_INSET`]
const TOOLBAR_BUTTON_MARGIN: f32 = 1.0;

/// How far a toolbar button's content lies inside its widget box.
// `toolbar.button` padding: kde-more.md K149: `ToolButton_MarginWidth` 6 a side round an
// auto-raised tool button's content (breezestyle.cpp `toolButtonSizeFromContents`, breezemetrics.h
// at breeze v6.8.4); measured 2026-12-15: 4 px from the line to the 22 px icon, the line 1 px
// in (`docs/evidence/breeze-offscreen/2026-12-15/widgets_light.png`)
const TOOLBAR_BUTTON_CONTENT_INSET: f32 = 6.0;

/// A toolbar button's padding, from its line's inner edge to its content:
/// the content's inset less the margin and the line.
// `toolbar.button` padding: [`TOOLBAR_BUTTON_CONTENT_INSET`] − [`TOOLBAR_BUTTON_MARGIN`] −
// [`FRAME_PEN`]
const TOOLBAR_BUTTON_PADDING: f32 =
    TOOLBAR_BUTTON_CONTENT_INSET - TOOLBAR_BUTTON_MARGIN - FRAME_PEN;

/// The room a toolbar button keeps beside its label, in advances of the
/// space.
// `toolbar.button_label_spaces`: kde-more.md K258: `QToolButton::sizeHint` adds
// 2 x `QFontMetrics::horizontalAdvance(u' ')` to a text-only label's natural width
// (qtoolbutton.cpp `QToolButton::sizeHint` at qtbase v6.12.1; measured, 8100 of 8100 auto-raised);
// the same `sizeHint` adds them to the text beside or under an icon too, measured 2026-12-22 with
// K258's harness at 10 pt (`kde-measure/natural-width/` `beside.py`, `out_beside_x1.txt`: four
// labels auto-raised, text only W + 2s + 12, beside a 16 px icon 16 + 4 + W + 2s + 12, under it
// max(16, W + 2s) + 12)
const TOOLBAR_BUTTON_LABEL_SPACES: f32 = 2.0;

/// A hovered toolbar button's fill.
// `toolbar.button_hover_background`: platform-facts.md (§2.13): a hovered flat button's fill is
// alphaColor(Highlight, 0), nothing (breezehelper.cpp:688-691 at breeze f0b1d75); its hover
// shows as the outline below
const TOOLBAR_BUTTON_HOVER_BACKGROUND: Color = srgb8(0x0000_0000);

/// The status bar's padding above.
// `status_bar.border.padding.top`: kde.md U71: `vbox->addSpacing(3)` (qstatusbar.cpp:437 at
// qtbase v6.11.0; measured)
const STATUS_BAR_PADDING_TOP: f32 = 3.0;

/// The status bar's padding on its trailing side.
// `status_bar.border.padding.right`: platform-facts.md (§2.14): QStatusBar, 2 left, 3 top / 2
// bottom; 14 right, the size grip's 1 + 13px (qstatusbar.cpp:466-467, qsizegrip.cpp:198-202),
// which Breeze paints as nothing (breezestyle.cpp:1505-1506), in a window that is not maximized
const STATUS_BAR_PADDING_RIGHT: f32 = 14.0;

/// The status bar's padding below.
// `status_bar.border.padding.bottom`: kde.md U72: 2 (qstatusbar.cpp:472 at qtbase v6.11.0;
// measured, 23 = 3 + 18 + 2)
const STATUS_BAR_PADDING_BOTTOM: f32 = 2.0;

/// The status bar's padding on its leading side.
// `status_bar.border.padding.left`: kde.md U73: 2 (qstatusbar.cpp:440 at qtbase v6.11.0;
// measured)
const STATUS_BAR_PADDING_LEFT: f32 = 2.0;

/// The space between a status bar's adjacent items.
// `status_bar.item_gap`: kde-more.md K811 (measured, probe Q37, a `QStatusBar` with two `addWidget`
// labels and one `addPermanentWidget` label, light and dark, 1, 1.25 and 2, both directions): 6
// between the items, a tool button and a label too, and 6 before the trailing padding's 14 (the
// permanent label ends 7 before the 13 px size grip)
const STATUS_BAR_ITEM_GAP: f32 = 6.0;

/// The space between a menu bar's adjacent titles.
// `menu_bar.item_gap`: kde-more.md K809 (measured, probe Q37, a `QMainWindow`'s `QMenuBar` of four
// titles, light and dark, 1, 1.25 and 2, both directions): 0, the titles edge to edge
const MENU_BAR_ITEM_GAP: f32 = 0.0;

/// Where a title's menu opens against its title.
// `menu_bar.menu_offset`: kde-more.md K810 (measured, probe Q37, the menu opened by a click on
// its title, offscreen, light and dark, 1, 1.25 and 2): its left edge on the title's left edge
// and its top on the title's bottom, 0 each way; right to left its right edge on the title's right
// edge
const MENU_BAR_MENU_OFFSET: [f32; 2] = [0.0, 0.0];

/// A popover's padding left and right.
// `popover.border.padding.left`: kde.md D26, B8: the Popup's padding 12 counts from its outer
// edge, the 1 px border the outermost of it, so 11 from the stroke's inner edge (Popup.qml:24,
// :46-51 at qqc2-desktop-style v6.31.0)
const POPOVER_PADDING_HORIZONTAL: f32 = 11.0;

/// A popover's padding above and below.
// `popover.border.padding.top`: kde.md D26, U74: 11, as left and right
const POPOVER_PADDING_VERTICAL: f32 = 11.0;

/// The radius of a popover's corners.
// `popover.border.corner_radius`: qqc2-desktop-style's Popup rounds its background by
// `Kirigami.Units.cornerRadius` (Popup.qml:46-47 at qqc2-desktop-style v6.31.0, Menu.qml:128-129
// the same), 5 (platform-facts.md (§2.26) `border.corner_radius`, units.cpp:46 at Kirigami
// 8319acc7); a Qt Widgets QMenu's frame, drawPanelMenuPrimitive's renderMenuFrame, is rounded by
// Frame_FrameRadius, 5, where the window has an alpha channel (breezestyle.cpp:4695, :4721;
// breezehelper.cpp:568, :587; breezemetrics.h:42 at breeze f0b1d75). 0.7.2 took the uncited 8 of
// `defaults.border.corner_radius_lg`.
const POPOVER_CORNER_RADIUS: f32 = 5.0;

/// The length of a switch's track.
// `switch.track_width`: kde.md U75: 2 x gridUnit 18 (SwitchIndicator.qml:14-15 at
// qqc2-desktop-style v6.31.0; units.cpp:36 at kirigami v6.31.0)
const SWITCH_TRACK_WIDTH: f32 = 36.0;

/// The thickness of a switch's track.
// `switch.track_height`: platform-facts.md (§2.21): the indicator's gridUnit 18 less
// Math.floor(18 / 6) = 3 above and below (SwitchIndicator.qml:15, :41-46)
const SWITCH_TRACK_HEIGHT: f32 = 12.0;

/// The radius of a switch track's corners.
// `switch.track_radius`: platform-facts.md (§2.21): Math.round(12 / 2) (SwitchIndicator.qml:48)
const SWITCH_TRACK_RADIUS: f32 = 6.0;

/// The width of a switch track's outline.
// `switch.track_border_line_width`: platform-facts.md (§2.21): no border.width, Qt Quick's
// default 1 (SwitchIndicator.qml:38-51)
const SWITCH_TRACK_BORDER_WIDTH: f32 = 1.0;

/// The diameter of a switch's handle.
// `switch.thumb_diameter`: platform-facts.md (§2.21): the handle is the indicator's height
// (SwitchIndicator.qml:65-76), overhanging the track by 3 above and below, flush with its ends
// (:68)
const SWITCH_THUMB_DIAMETER: f32 = 18.0;

/// The width of a switch handle's outline.
// `switch.thumb_border_line_width`: platform-facts.md (§2.21): no border.width, Qt Quick's
// default 1 (SwitchIndicator.qml:65-79)
const SWITCH_THUMB_BORDER_WIDTH: f32 = 1.0;

/// The gap between a switch's track and its label.
// `switch.label_gap`: qqc2-desktop-style's Switch `spacing: Kirigami.Units.smallSpacing`
// (Switch.qml:26, the label's left padding the indicator's width plus it, :70, at
// qqc2-desktop-style v6.31.0), `smallSpacing(4)` (units.cpp:37 at Kirigami 8319acc7);
// kde-more.md K911 (measured, probe Q40): `spacing` 4, the indicator's end to the text 4
const SWITCH_LABEL_GAP: f32 = 4.0;

/// The switch's thumb's distance from the track's end it stands at.
// `switch.thumb_inset`: kde-more.md K830 (measured, probe Q37: the handle at x 0 off and x 18 on
// in the indicator 36 wide, the track 36 wide)
const SWITCH_THUMB_INSET: f32 = 0.0;

/// The opacity a disabled switch draws its label at.
// `switch.label`: `opacity: control.enabled ? 1 : 0.6` (Switch.qml:72 at qqc2-desktop-style
// v6.31.0)
const SWITCH_LABEL_DISABLED_OPACITY: f32 = 0.6;

/// The gap between a dialog's buttons.
// `dialog.button_gap`: kde.md U76, kde-more.md K66, K136: 6, Breeze's layout spacing, which
// QDialogButtonBox takes, and Kirigami's dialog's button row (breezemetrics.h:47,
// breezestyle.cpp:762 at breeze v6.8.2; DialogButtonBox.qml at qqc2-desktop-style v6.33.0;
// measured, gap 6)
const DIALOG_BUTTON_GAP: f32 = 6.0;

/// The size of a dialog's icon.
// `dialog.icon_size`: platform-facts.md (§2.22): PM_MessageBoxIconSize, which Breeze leaves to
// KStyle: KIconLoader::SizeHuge, 64 (frameworkintegration src/kstyle/kstyle.cpp:449-451 at
// v6.31.0; measured 64); QMessageBox and KMessageBox use it
const DIALOG_ICON_SIZE: f32 = 64.0;

/// The order of a dialog's buttons.
// `dialog.button_order`: kde.md U77: AcceptRole before RejectRole (khintssettings.cpp:115
// `QDialogButtonBox::KdeLayout` at plasma-integration v6.8.2; qplatformdialoghelper.cpp:66-69 at
// qtbase v6.11.0; measured, OK left of Cancel)
const DIALOG_BUTTON_ORDER: DialogButtonOrder = DialogButtonOrder::PrimaryLeft;

/// Where a dialog's buttons stand in their row.
// `dialog.button_align`: kde-more.md K66: at the row's right end, never centred
// (qplatformdialoghelper.cpp `KdeLayout`; qdialogbuttonbox.cpp `layoutButtons`; breezestyle.cpp
// `styleHint`, `SH_MessageBox_CenterButtons` false; DialogButtonBox.qml: right); Kirigami's dialog
// measured with up to eleven buttons, every one in one block at the right end, 8 from the panel's
// edge, and at the left end right to left, an exact mirror (K375, K376)
const DIALOG_BUTTON_ALIGN: DialogButtonAlign = DialogButtonAlign::End;

/// The order of the roles of a dialog's buttons along their row.
// `dialog.button_roles`: kde-more.md K66, K375, K378: Kirigami's dialog, measured with
// every standard button (Qt 6.12.1, `batch_p20_kdialog.py`): Help, Reset and Restore Defaults,
// Yes, No, OK and Save, Apply, Discard, Close and Cancel, by the roles the dialog reports for them
// (helpRequested, reset, accepted, rejected, applied, discarded), in one block; an action of the
// application's own after every standard button. Qt Widgets' QDialogButtonBox sets Help and Reset
// apart at the other end and puts Action before Accept (K371): not this dialog, not taken
const DIALOG_BUTTON_ROLES: [DialogButtonRole; 9] = [
    DialogButtonRole::Help,
    DialogButtonRole::Reset,
    DialogButtonRole::Yes,
    DialogButtonRole::No,
    DialogButtonRole::Accept,
    DialogButtonRole::Apply,
    DialogButtonRole::Destructive,
    DialogButtonRole::Reject,
    DialogButtonRole::Action,
];

/// A dialog's default button.
// `dialog.default_button`: kde-more.md K66, K377: Kirigami's dialog and PromptDialog,
// measured in 24 cases (Qt 6.12.1, `batch_p20_kdialog.py`): no button `highlighted` or drawn
// apart, the focus on no button as the dialog opens, Return and Enter press no button (also after
// Tab has focused one), Escape rejects and closes. A plain Qt Widgets QDialog makes its first
// AcceptRole button the default (K374): not this dialog, not taken
const DIALOG_DEFAULT_BUTTON: DialogDefaultButton = DialogDefaultButton::None;

/// How a dialog appears.
// `dialog.entrance`: platform-facts.md (§2.22): Kirigami.Dialog fades in while rising 2 grid
// units into place (Dialog.qml:303, :306-311)
const DIALOG_ENTRANCE: DialogEntranceStyle = DialogEntranceStyle::FadeRise;

/// A dialog content's padding, the header's and the footer's being their own
/// (S §2.6): none below it, where the buttons are.
// `dialog.panel` padding: kde-more.md K136: the content of a text dialog (`PromptDialog`) 8 beside
// the 1 px line, 0 below where there are buttons (Dialog.qml `padding`, PromptDialog.qml at
// kirigami v6.33.0);
// `docs/archive/todo_v0.8.3_kde-spec.md` §3.1 takes the dialog from Kirigami, not U78's Qt Widgets 10
const DIALOG_PADDING: Edges = Edges::new(8.0, 8.0, 0.0, 8.0);

/// A dialog header's padding: `largeSpacing` 8, and one row more below for
/// its line.
// `dialog.header_padding`: kde-more.md K136, K142: `padding:
// Platform.Units.largeSpacing` and `bottomPadding: verticalPadding + headerSeparator.implicitHeight`,
// the separator's `implicitHeight: 1`, kept whether the line shows or not (DialogHeader.qml,
// Separator.qml at kirigami v6.33.0)
const DIALOG_HEADER_PADDING: Edges = Edges::new(8.0, 8.0, 9.0, 8.0);

/// A dialog footer's padding: `largeSpacing` 8, its line inside it.
// `dialog.footer_padding`: kde-more.md K136, K142: `footerToolBar`'s `padding:
// !bufferMode ? Platform.Units.largeSpacing : 0`, its separator anchored to its top inside the 8
// (Dialog.qml at kirigami v6.33.0)
const DIALOG_FOOTER_PADDING: f32 = 8.0;

/// A dialog's least distance from the window's edge: `largeSpacing` 8.
// `dialog.window_margin`: kde-more.md K136, K189: `absoluteMaximumWidth` and
// `absoluteMaximumHeight`, the window's width and height less `Platform.Units.largeSpacing * 2`
// (Dialog.qml at kirigami v6.33.0)
const DIALOG_WINDOW_MARGIN: f32 = 8.0;

/// The width of the line under a dialog's header and above its footer.
// `dialog.area_line`: kde-more.md K136 (settled 2026-12-15): 1 px Kirigami `Separator`s, the whole
// width, only while the content scrolls, in the Window set (Separator.qml's interpolation at
// `frameContrast`, kirigami v6.33.0)
const DIALOG_AREA_LINE_WIDTH: f32 = 1.0;

/// The radius of a dialog's corners.
// `dialog.panel` corners: kde-more.md K135: `Kirigami.Units.cornerRadius` 5 (Dialog.qml
// `background` at kirigami v6.33.0)
const DIALOG_CORNER_RADIUS: f32 = 5.0;

/// The space between a dialog's title and its close button.
// `dialog.title_close_gap`: kde-more.md K255 (measured: the heading's box 4 before the close
// button's), K833 (measured, probe Q37: 4 in every case, a long title elided there)
const DIALOG_TITLE_CLOSE_GAP: f32 = 4.0;

/// The width of a dialog's line.
// `dialog.panel` stroke: kde-more.md K135: 1 px (Dialog.qml `__borderWidth` at kirigami v6.33.0)
const DIALOG_BORDER_WIDTH: f32 = 1.0;

/// A combo box's least height.
// `combo_box.min_height`: kde.md U80: the arrow's 20 + 2 x 6 = 32 is the widget, the frame is
// drawn 1 inside it (breezestyle.cpp:3363, :3367; breezehelper.cpp:670 at breeze v6.8.2; measured,
// rows 1..30 of 32); kde-more.md K254 (measured 2026-12-22 at 7 to 14 pt): the frame h - 2 high in
// a widget h = max(text line + 2, 20) + 12, so this floor and the field's line and padding round
// the label's text line give it at every size; the widget's 32 less [`COMBO_BOX_MARGIN`] a side
const COMBO_BOX_MIN_HEIGHT: f32 = 32.0 - 2.0 * COMBO_BOX_MARGIN;

/// The room round a combo box's frame, on every side, inside its box.
// `combo_box.field` margin: kde-more.md K250 (measured 2026-12-16 at scales 1, 1.25 and 2): a
// plain box's and a `KColorCombo`'s visible frame is the widget less 1 at each side; K254 (measured
// 2026-12-22 at 7 to 14 pt): its outline covers rows 1 to h - 2 of a widget h high, the shadow row
// h - 1 in an active window (breezestyle.cpp `drawComboBoxComplexControl`; breezehelper.cpp
// `renderButtonFrame`, breezehelper.h `shadowedRect` at breeze v6.8.4); an editable box's frame is
// the whole widget (`combo_box.edit_height`); probe FP (`kde-measure/batch/frame-pen-rows.md`,
// rule 3): the 1.001 pen's path 1.5015 inside the widget, the margin 1 and the path's inset
// [`FRAMED_CONTROL_PATH_INSET`]
const COMBO_BOX_MARGIN: f32 = 1.0;

/// What Qt adds to a combo box's text line before Breeze's floor and frame.
// `combo_box.edit_height`: kde-more.md K254: `qMax(qCeil(QFontMetricsF(fm).height()), 14) + 2`, the
// float font height rounded up being the text line (K173) (qcombobox.cpp
// `QComboBoxPrivate::recomputeSizeHint` at qtbase v6.12.1; measured, 144 of 144)
const COMBO_BOX_TEXT_MARGIN: f32 = 2.0;

/// Breeze's frame round a combo box's content, above and below.
// `combo_box.edit_height`: kde-more.md K254: `PM_ComboBoxFrameWidth`, `ComboBox_FrameWidth` 6,
// `LineEdit_FrameWidth` 6 when editable, 6 measured in both (breezestyle.cpp
// `comboBoxSizeFromContents`, `pixelMetric`, breezemetrics.h at breeze v6.8.4)
const COMBO_BOX_FRAME_WIDTH: f32 = 6.0;

/// A combo box's least width: none.
// `combo_box.field` least width: kde.md U79: NO SOURCE for a fixed least width (the text + 2 x 6 +
// 20 + 2 + 4: breezestyle.cpp:3367-3371 at breeze v6.8.2; qcombobox.cpp:594-606 at qtbase
// v6.11.0), stated as none (S §2, C5)
const COMBO_BOX_MIN_WIDTH: f32 = 0.0;

/// The padding of a combo box's open list: minus its line, so the rows
/// reach the outer edge and a highlight lies over the line.
// `combo_box.list` padding: kde-more.md K131; S §2.6: no padding at all, the rows lie over the
// 1 px line, and the model's padding counts from the line's inner edge (breezestyle.cpp
// `eventFilterComboBoxContainer`, `polish` at breeze v6.8.4; qcombobox.cpp
// `QComboBoxPrivateContainer` at qtbase v6.12.1)
const COMBO_LIST_PADDING: f32 = -1.0;

/// The margin of a combo box's open list at each side of the field: minus
/// the 1 px between the widget's edge and the field's visible frame, so the
/// list is as wide as the widget.
// `combo_box.list` margin: kde-more.md K132, its measurement of 2026-12-15
// (`kde-measure/lists-tables/` `combo_closed_light_x1.png`, `views_{light,dark}_x{1,2}.txt`
// section 6): column 0 of a 150 px
// widget is the window's colour, the frame columns 1 to 148, the popup's x and width the widget's
// (qcombobox.cpp `QComboBox::showPopup` at qtbase v6.12.1; breezestyle.cpp `SC_ComboBoxListBoxPopup`
// at breeze v6.8.4)
const COMBO_LIST_SIDE_MARGIN: f32 = -1.0;

/// The padding of a row of a combo box's open list, from its outer edge to
/// its text.
// `combo_box.row_padding`: kde-more.md K132: rows of 30, the text 3 px from the edge: the line 18 +
// 6 of the list row + 2 x `ComboBox_ItemMarginWidth` 3 (breezestyle.cpp `ComboBoxItemDelegate`,
// `itemViewItemSizeFromContents` at breeze v6.8.4; measured,
// `docs/evidence/breeze-offscreen/2026-12-14`); kde-more.md K861 (measured, probe Q38, offscreen
// and Xvfb, light and dark, 1, 1.25, 1.5 and 2): rows of 30 at every scale, the first 31
// ([`COMBO_FIRST_ROW_PADDING`]); "Bravo"'s ink 4 from the row's edge, the pen 3 and the glyph's own bearing; the
// text centred down the row
const COMBO_ROW_PADDING: Edges = Edges::symmetric(6.0, 3.0);

/// The padding of a combo box's open list's first row: a row's, 1 more below its text.
// `combo_box.first_row_padding`: kde-more.md K982 (measured, probe Q44, plain and editable, light
// 1, 1.25, 1.5, 2 and dark 1): `visualRect` row 0 31 high, rows 1 to 4 30, the view at the
// container's top; in five rows of one text the ink lies the same distance below every row's top
// (11 at 1, 21 at 2), so the pixel is the first row's own, under its text
const COMBO_FIRST_ROW_PADDING: Edges = Edges::new(
    COMBO_ROW_PADDING.top,
    COMBO_ROW_PADDING.right,
    COMBO_ROW_PADDING.bottom + 1.0,
    COMBO_ROW_PADDING.left,
);

/// The space between the leading icon of a row of a combo box's open list and
/// its text.
// `combo_box.item_icon_text_gap`: kde-more.md K1282 (measured, probe Q79, plain and editable, light
// and dark, 1 and 2): the icon's box 16 wide from 3 of the row's left, the text's pen at 25, 22
// further right than in a row without an icon; a list's is [`LIST_ICON_TEXT_GAP`]
const COMBO_ROW_ICON_TEXT_GAP: f32 = 6.0;

/// The room a leading icon adds to the height of a row of a combo box's open
/// list.
// `combo_box.item_icon_room`: kde-more.md K1282 (measured, probe Q79): a row with a 16 px icon 32
// high, the first 33, where rows without one are 30 and 31: the larger of the line, 18, and the
// icon, plus 2, as a list's row (kde-more.md K154, [`LIST_ICON_ROOM`]); another icon size or font
// size was not measured
const COMBO_ROW_ICON_ROOM: f32 = 2.0;

/// The corner radius of a combo box list's highlighted row.
// `combo_box.item` corners: kde-more.md K132, K143: corners 5, `Frame_FrameRadius` (breezestyle.cpp
// `ComboBoxItemDelegate::paint`, breezemetrics.h at breeze v6.8.4); probe FP
// (`kde-measure/batch/frame-pen-rows.md`): the hovered row's pen 1 on a path of radius 4.4995, half
// the pen inside the row (design-pen-inset.md §4.2)
const COMBO_ROW_RADIUS: f32 = 4.4995 + BORDER_WIDTH / 2.0;

/// How many rows a combo box's open list shows before it scrolls.
// `combo_box.max_rows`: kde-more.md K131: at most 10 rows, then it scrolls (qcombobox.cpp
// `QComboBoxPrivateContainer`, `showPopup` at qtbase v6.12.1)
const COMBO_MAX_ROWS: u32 = 10;

/// A colour combo box's swatch in the field, from the label's room, left to
/// right: the room itself on three sides and 1 px into the arrow's column at
/// the trailing side.
// `combo_box.swatch` field inset: kde-more.md K133 (measured 2026-12-15, a `KColorCombo` 150 x 32,
// `kde-measure/design-run-2/` `out_m5_*`): the swatch (7, 7, 122, 18), x 7 to 128, y 7 to 24, where
// the box's line is 1 and its padding 5 above, below and leading and the arrow's column of 20 at
// x 128 to 147, the label's room x 7 to 127, y 7 to 24 (kcolorcombo.cpp `KColorCombo::paintEvent`
// at kwidgetsaddons v6.32.0: the edit field `adjusted(1, 1, -1, -1)`)
const COMBO_SWATCH_FIELD_INSET: Edges = Edges::new(0.0, -1.0, 0.0, 0.0);

/// A colour combo box's swatch from a list row's edge, on every side.
// `combo_box.swatch` row inset: kde-more.md K133 (measured 2026-12-15): rows 24 high, the colour 3
// inside the row on all four sides, x 3 to 125 of 129, y 3 to 20 (kcolorcombo.cpp
// `KColorComboDelegate::paint`, `FrameMargin` 3, at kwidgetsaddons v6.32.0)
const COMBO_SWATCH_ROW_INSET: f32 = 3.0;

/// The corner radius of a colour combo box's swatch.
// `combo_box.swatch` radius: kde-more.md K133 (measured 2026-12-15, the field's corner pixels fit
// it): `drawRoundedRect(…, 2, 2)` (kcolorcombo.cpp `KColorCombo::paintEvent`,
// `KColorComboDelegate::paint` at kwidgetsaddons v6.32.0); in the open list's rows the same,
// kde-more.md K315 (measured 2026-12-23: 10 of 12 rows equal an antialiased radius 2 exactly)
const COMBO_SWATCH_RADIUS: f32 = 2.0;

/// The distance of a colour combo box's highlighted row from the row's edges.
// `combo_box.swatch.highlight_margin`: kde-more.md K213 (measured 2026-12-16): x 2 to 126, y 1 to
// 22 of a row (0, 0, 129, 24): `PE_PanelItemViewItem` with Breeze's item margins whole, the
// list's view having no frame (kcolorcombo.cpp `KColorComboDelegate::paint` at kwidgetsaddons
// v6.33.0; breezehelper.cpp `itemViewItemMargins` at breeze v6.8.4)
const COMBO_SWATCH_HIGHLIGHT_MARGIN: Edges = Edges::new(1.0, 2.0, 1.0, 2.0);

/// The start of a colour combo box's row text inside its swatch's room.
// `combo_box.swatch.text_inset`: kde-more.md K214 (measured 2026-12-16): the text drawn top left in
// `innerrect.adjusted(1, 1, -1, -1)`, from the row's left in both directions (kcolorcombo.cpp
// `KColorComboDelegate::paint` at kwidgetsaddons v6.33.0)
const COMBO_SWATCH_TEXT_INSET: f32 = 1.0;

/// The HSV value above which the text over a swatch is black.
// `combo_box.swatch.dark_text_above`: kde-more.md K214 (measured 2026-12-16, 128 white, 129 black):
// `v > 128` of 255 (kcolorcombo.cpp `KColorComboDelegate::paint` at kwidgetsaddons v6.33.0)
const COMBO_SWATCH_DARK_TEXT_ABOVE: f32 = 128.0 / 255.0;

/// How many rows a colour combo box's open list shows before it scrolls.
// `combo_box.swatch.max_rows`: kde-more.md K213 (measured 2026-12-16, a list of 312 px):
// `setMaxVisibleItems(13)` (kcolorcombo.cpp `KColorCombo::KColorCombo` at kwidgetsaddons v6.33.0)
const COMBO_SWATCH_MAX_ROWS: u32 = 13;

/// The size of a combo box's arrow.
// `combo_box.arrow_icon_size`: platform-facts.md (§2.24): renderArrow draws min(w, h, ArrowSize =
// 10) in the 20px arrow column
const COMBO_BOX_ARROW_SIZE: f32 = 10.0;

/// The size of a spin box's arrows.
// `input.step_arrow` size: kde-more.md K46: the same shape, 10 (breezestyle.cpp
// `renderSpinBoxArrow`, `ArrowSize` at breeze v6.8.4); measured: strong pixels 10 x 5, as K160's
const SPIN_BOX_ARROW_SIZE: f32 = 10.0;

/// The column a spin box's step buttons stand in.
// `input.step_buttons`: kde-more.md K161 (measured 2026-12-15): `SC_SpinBoxUp` and `SC_SpinBoxDown`
// 20 x 10 each, one column of 20 whose right edge is 2 from the widget's, up above down, the
// arrows centred in it (breezestyle.cpp `spinBoxSubControlRect`, `SpinBox_ArrowButtonWidth` 20 at
// breeze v6.8.4); in the field 32 high the column is 20 high, y 6 to 26, centred vertically
const SPIN_BOX_STEP_BUTTONS: StepButtons = StepButtons::Column {
    inset: 2.0,
    width: 20.0,
    height: 20.0,
};

/// The width of a combo box's arrow column.
// `combo_box.arrow_area_width`: kde.md U81: `MenuButton_IndicatorWidth` 20 (breezemetrics.h:84,
// breezestyle.cpp:2996 at breeze v6.8.2)
const COMBO_BOX_ARROW_AREA_WIDTH: f32 = 20.0;

/// From a drop-down's widest text to its field's trailing edge.
// `combo_box.text_end_room`: kde-more.md K250 (measured 2026-12-16): the visible frame is the text
// + 36 with the text 6 inside it, an editable one's the text + 38 with the text 8 inside it, so 30
// in both (breezestyle.cpp `comboBoxSizeFromContents` at breeze v6.8.4; qcombobox.cpp
// `recomputeSizeHint` at qtbase v6.12.1)
const COMBO_BOX_TEXT_END_ROOM: f32 = 30.0;

/// The distance of an editable combo box's arrow column from its field's
/// trailing edge.
// `combo_box.edit_arrow_inset`: kde-more.md K250, K160 (measured): the column ends 2 from the
// widget's edge, which is the editable field's, the arrow's centre 12 from it (breezestyle.cpp
// `comboBoxSubControlRect`, `Frame_FrameWidth` 2 at breeze v6.8.4)
const COMBO_BOX_EDIT_ARROW_INSET: f32 = 2.0;

/// The distance of a plain combo box's arrow column from its field's
/// trailing edge: Breeze's line of 1, not the 1.001 pen it draws.
// `combo_box.arrow_inset`: kde-more.md K250 (measured): of the 30 from the widest text to the
// visible frame's trailing edge the column and what lies beyond it take 21 in a plain box (20 and
// the line 1), the arrow's centre 11 from that edge; counted from the line's inner edge the 1.001
// pen (probe FP, [`FRAME_PEN`]) would put it 11.001
const COMBO_BOX_ARROW_INSET: f32 = 1.0;

/// How far a combo box's label lies inside its widget box, above and below
/// and on its leading side.
// `combo_box.border.padding`: kde.md U82: (32 - 18) / 2 = 7 from the widget's edge above and
// below (breezestyle.cpp:3009; qcombobox.cpp:633 at qtbase v6.11.0; measured); kde.md B5: the
// label 6 + 1 from the widget's leading edge (breezestyle.cpp:3009, :5828 at breeze v6.8.2;
// measured, ink at 8, the letter's bearing 1)
const COMBO_BOX_CONTENT_INSET: f32 = 7.0;

/// A combo box's padding above and below, from its line's inner edge: the
/// label's inset less the margin and the line.
// `combo_box.border.padding.top`: kde.md U82: 5 inside the visible frame with the 1 px shadow and
// line; [`COMBO_BOX_CONTENT_INSET`] − [`COMBO_BOX_MARGIN`] − [`FRAME_PEN`]
const COMBO_BOX_PADDING_VERTICAL: f32 = COMBO_BOX_CONTENT_INSET - COMBO_BOX_MARGIN - FRAME_PEN;

/// A combo box's padding on its trailing side.
// `combo_box.border.padding.right`: kde.md U83: 0, the label ends at the arrow's column
// (breezestyle.cpp:3009 at breeze v6.8.2)
const COMBO_BOX_PADDING_RIGHT: f32 = 0.0;

/// A combo box's padding on its leading side, from its line's inner edge.
// `combo_box.border.padding.left`: kde.md B5: the label 6 + 1 from the widget's edge, less the
// shadow and the line (breezehelper.cpp:670-671 at breeze v6.8.2); [`COMBO_BOX_CONTENT_INSET`] −
// [`COMBO_BOX_MARGIN`] − [`FRAME_PEN`]
const COMBO_BOX_PADDING_LEFT: f32 = COMBO_BOX_CONTENT_INSET - COMBO_BOX_MARGIN - FRAME_PEN;

/// A segment's padding inside its line.
// `segmented_control.segment` padding: kde-more.md K27: `mediumSpacing` 6 from the outer edge, the
// line included, so 5 from the line's inner edge (SegmentedButton.qml `padding` at kirigami-addons
// v1.16.2)
const SEGMENT_PADDING: f32 = 5.0;

/// The space between two segments: minus one line, so neighbours share it.
// `segmented_control.segment_gap`: kde-more.md K19, K25; S §2.6: `spacing` -1, the highlighted
// segment on top (templates/SegmentedButton.qml `spacing`, `z` at kirigami-addons v1.16.2)
const SEGMENT_GAP: f32 = -1.0;

/// A side panel's width.
// `sidebar.width`: kde-more.md K116; S §2.6: KPageView's flat list, 300, fixed, as the sidebar is
// Qt Widgets' (kpageview_p.cpp `viewWidth`, `updateWidth` at kwidgetsaddons v6.33.0)
const SIDEBAR_WIDTH: f32 = 300.0;

/// A side bar item's leading icon from the item's side, counted as its
/// padding is: one less than the side padding, as the list's.
// `sidebar.icon_inset`: kde-more.md K167 (measured 2026-12-15, KPageView's page list, `FlatList`):
// the icon 5 from the row's edge, x 5 to 20, inside the item's margin 1, so 4 from the item's box
// (kde-more.md K153; breezestyle.cpp `Style::subElementRect`, `SE_ItemViewItemDecoration` at
// breeze v6.8.4)
const SIDEBAR_ICON_INSET: f32 = 4.0;

/// The space between two side bar items.
// `sidebar.item_gap`: kde-more.md K167 (measured 2026-12-15): rows of 26 at y 0, 26, 52, 78, no
// spacing
const SIDEBAR_ITEM_GAP: f32 = 0.0;

/// The opacity of a side bar section's heading, in the view's text.
// `sidebar.section_header` colour: kde-more.md K1298 (measured, Kirigami's `ListSectionHeader` on
// the View set): #5a5c5f / #c2c3c3 on #ffffff / #141618
const SIDEBAR_SECTION_ALPHA: f32 = 0.75;

/// The weight of a side bar section's heading.
// `sidebar.section_header` weight: kde-more.md K1298 (measured): 700, at the general font's 10 pt
const SIDEBAR_SECTION_WEIGHT: u16 = 700;

/// The room above a side bar section's heading, its height and its text's
/// distance from the side bar's side.
// `sidebar.section_header_room_above`, `section_header_height`, `section_header_inset`:
// kde-more.md K1298 (measured): 34 high, the text 18 high, 12 from the top, 4 from the bottom and 10
// from the left: in the middle of its lower 26, with 8 above them
const SIDEBAR_SECTION_ROOM_ABOVE: f32 = 8.0;
const SIDEBAR_SECTION_HEIGHT: f32 = 26.0;
const SIDEBAR_SECTION_INSET: f32 = 10.0;

/// A segment's least height: none.
// `segmented_control.segment` least height: kde-more.md K28: "No fixed least height", the content
// + 12 as tall as the row gives (`Layout.fillHeight` in SegmentedButton.qml at kirigami-addons
// v1.16.2), stated as none (S §2, C5)
const SEGMENT_MIN_HEIGHT: f32 = 0.0;

/// The radius of a segment's outer corners.
// `segmented_control.segment` corners: kde-more.md K26: `mediumSpacing` 6 on the outer corners of
// the first and the last segment, 0 elsewhere, mirrored from right to left (SegmentedButton.qml
// `background.corners` at kirigami-addons v1.16.2)
const SEGMENT_CORNER_RADIUS: f32 = 6.0;

/// The width of a segment's line.
// `segmented_control.segment` stroke: kde-more.md K23, K24: 1 px (SegmentedButton.qml
// `background.border` at kirigami-addons v1.16.2)
const SEGMENT_BORDER_WIDTH: f32 = 1.0;

/// The width of the line between two segments: none is drawn.
// `segmented_control.separator_width`: kde-more.md K19: neighbours overlap by one pixel and share
// one line, so the width between them is 0 (SegmentedButton.qml at kirigami-addons v1.16.2)
const SEGMENT_SEPARATOR_WIDTH: f32 = 0.0;

/// The radius of a card's corners.
// `card.border.corner_radius`: platform-facts.md §2.26 border.corner_radius: Units.cornerRadius,
// 5 (DefaultCardBackground.qml:84, units.cpp:46)
const CARD_CORNER_RADIUS: f32 = 5.0;

/// The width of a card's line.
// `card.border.line_width`: platform-facts.md §2.26 border.line_width: borderWidth: 1
// (DefaultCardBackground.qml:65)
const CARD_BORDER_WIDTH: f32 = 1.0;

/// A card's padding left and right.
// `card.border.padding.left`: platform-facts.md (§2.26): 7 inside the border line on all four
// sides: padding: Units.largeSpacing, 8, from the card's outer edge (templates/AbstractCard.qml:96,
// :100-108, units.cpp:39), less the 1px border drawn inside it
const CARD_PADDING_HORIZONTAL: f32 = 7.0;

/// A card's padding above and below.
// `card.border.padding.top`: kde.md U85: 7 = 8 - 1 (templates/AbstractCard.qml:96 at kirigami
// v6.31.0; units.cpp:39; DefaultCardBackground.qml:65)
const CARD_PADDING_VERTICAL: f32 = 7.0;

/// The least of an expander header's heights: the header is the title's line with its padding
/// above and below ([`EXPANDER_HEADER_PADDING_VERTICAL`]), at least this.
// `expander.header_height`: kde.md D24, U86: the check box's size 20 at least, its contents grown
// by `CheckBox_FocusMarginWidth` 2 above and below, 22 at the default font
// (kcollapsiblegroupbox.cpp:313 at v6.31.0; breezestyle.cpp:3310, :3313; breezemetrics.h:87-88 at
// breeze v6.8.2); kde-more.md K201, measured: the header 22 high with the default font's title
// (line 18) in light, dark and the test scheme
const EXPANDER_HEADER_MIN_HEIGHT: f32 = 20.0;

/// An expander header's padding above and below.
// `expander.header` padding: kde.md D24: `CheckBox_FocusMarginWidth` 2 (breezestyle.cpp:3310,
// breezemetrics.h:88 at breeze v6.8.2)
const EXPANDER_HEADER_PADDING_VERTICAL: f32 = 2.0;

/// An expander header's padding before its arrow, on the leading side: the
/// arrow centred in the indicator's box at the header's edge.
// `expander.header` leading padding: kde-more.md K739, K740, K742 (measured, probe Q31, scales 1
// and 2, both directions): the expanded arrow's ink [4, 16) at 1, [9, 31) device at 2, centred on
// logical 10, the 10 px arrow (U87) centred in D24's 20 px box from the header's edge, so
// (20 - 10) / 2 before it; with U88's gap of 9 the title's origin is 24, as measured
const EXPANDER_HEADER_PADDING_LEADING: f32 = (EXPANDER_CONTENT_INDENT - EXPANDER_ARROW_SIZE) / 2.0;

/// An expander header's padding after its title, on the trailing side.
// `expander.header` trailing padding: kde-more.md K741 (measured, probe Q31): the header ends with
// the title's box (logical 24 + 84.83); at its least width, 105, the title is cut on the box's last
// column, so nothing follows the title
const EXPANDER_HEADER_PADDING_TRAILING: f32 = 0.0;

/// The thickness of the line under a key-focused expander header's title.
// `expander.header` focus stroke: kde-more.md K201 (measured, design run 8): `renderFocusLine`'s 1
// px line, as under a tab's label (K164), drawn by `drawCheckBoxLabelControl` for the title
// (kcollapsiblegroupbox.cpp `paintEvent` at kwidgetsaddons v6.33.0; breezestyle.cpp
// `drawCheckBoxLabelControl`, breezehelper.cpp `Helper::renderFocusLine` at breeze v6.8.4)
const EXPANDER_FOCUS_LINE_WIDTH: f32 = 1.0;

/// The distance from the lower edge of an expander title's box to the focus
/// line's centre line ([`FocusKind::Underline`]).
// `expander.header` focus offset: kde-more.md K201 (measured, design run 8): the line on row 22 of
// a header 22 high whose title's box is rows 2 to 19, the third row below the box, as K164's
const EXPANDER_FOCUS_LINE_OFFSET: f32 = 2.0;

/// The size of an expander's arrow.
// `expander.arrow_icon_size`: kde.md U87: `ArrowSize` 10 (breezemetrics.h:37,
// breezehelper.cpp:1513 at breeze v6.8.2)
const EXPANDER_ARROW_SIZE: f32 = 10.0;

/// The side of the title an expander's arrow is on.
// `expander.arrow_side`: platform-facts.md (§2.27): KCollapsibleGroupBox, the arrow in the
// indicator before the title, 9 from it, the content 20 in (PM_IndicatorWidth), no frame
const EXPANDER_ARROW_SIDE: ArrowSide = ArrowSide::Leading;

/// The gap between an expander's arrow and its title.
// `expander.arrow_gap`: kde.md U88: 9 = (20 - 10) / 2 + 4 (breezestyle.cpp:2224;
// breezehelper.cpp:1567 at breeze v6.8.2)
const EXPANDER_ARROW_GAP: f32 = 9.0;

/// How far an expander's content is indented.
// `expander.content_indent`: kde.md U89: `PM_IndicatorWidth` 20 (kcollapsiblegroupbox.cpp:314 at
// v6.31.0; breezestyle.cpp:852 at breeze v6.8.2)
const EXPANDER_CONTENT_INDENT: f32 = 20.0;

/// Whether an expander draws its frame.
// `expander.frame_enabled`: kde.md U90: arrow and title only (kcollapsiblegroupbox.cpp:153-182 at
// v6.31.0)
const EXPANDER_FRAME_ENABLED: bool = false;

/// `expander.hover_background`: platform-facts.md (§2.27), no fill, transparent.
const EXPANDER_HEADER_HOVER_BACKGROUND: Color = srgb8(0x0000_0000);

/// The column a tree gives each of its levels, the first one's holding the
/// arrow of its rows too: the indentation and the arrow's box.
// `tree.indent`, `tree.arrow_button` width: kde-more.md K1305 (measured): `indentation` 20, the
// first level's column there too; K1308 (measured): a press counts in the whole of the column
const TREE_COLUMN: f32 = 20.0;

/// The size of a tree's arrow.
// `tree.arrow`: kde-more.md K1306 (measured): (5.5, 10.5), (10, 15), (14.5, 10.5) in the column of
// 20 x 24: `marks.arrow` at 10, in the column's middle
const TREE_ARROW_SIZE: f32 = 10.0;

/// The gaps from a tree's column to a row's text and to its icon.
// `tree.arrow_gap`, `tree.arrow_icon_gap`: kde-more.md K1305 (measured): the text 6 after the
// column, an icon 5, as far as each stands from the side of a list's row
const TREE_ARROW_GAP: f32 = 6.0;
const TREE_ARROW_ICON_GAP: f32 = LIST_ICON_INSET;

/// The width of a tree's branch lines, and the room they leave a folder's
/// arrow.
// `tree.branch_line` width, `tree.branch_line_arrow_room`: kde-more.md K1307 (measured): 1 wide
// (one pixel), on column 9 and row 11 of 24; before a folder none from row 5 to 16, 12 rows, and
// up to column 14
const TREE_LINE_WIDTH: f32 = 1.0;
const TREE_LINE_ARROW_ROOM: f32 = 12.0;

/// The slide of a tree's rows as a folder opens and closes.
// `tree.rows_transition`: kde-more.md K1309 (measured): 250 ms, InOutQuad, both ways, as long at
// the factor 2 as at 1, at once at 0, and the arrow turns at once; so as long at any other factor
// (derived)
const TREE_ROWS_SLIDE: Transition = Transition {
    duration_ms: 250,
    delay_ms: 0,
    timing: Timing::QuadInOut,
};

/// A group box's padding, from the line's inner edge to the content.
// kde-more.md K114, settled 2026-12-15: 7 on all four sides, the frame's 2 and the layout's child
// margin 6 less the 1 px line (breezestyle.cpp `SC_GroupBoxContents`, `Layout_ChildMarginWidth` at
// breeze v6.8.4); measured on the offscreen sheets of 2026-12-15
const GROUP_BOX_PADDING: f32 = 7.0;

/// Where a group box's title stands.
// kde-more.md K113: centred whatever alignment the application asks for (breezestyle.cpp
// `groupBoxSubControlRect`, `drawGroupBoxComplexControl` at breeze v6.8.4)
const GROUP_BOX_TITLE_ALIGN: TitleAlign = TitleAlign::Center;

/// A group box title's distances from the line's inner edge, and the content's below it.
// kde-more.md K113, settled 2026-12-15: top 5, sides 1, bottom 10 (2 + 4 - 1 above the title's line
// box, 4 + 6 from it to the content, 2 - 1 at the sides; breezemetrics.h `GroupBox_TitleMarginWidth`
// 4 at breeze v6.8.4); measured on the offscreen sheets of 2026-12-15
const GROUP_BOX_TITLE_PADDING: Edges = Edges::new(5.0, 1.0, 10.0, 1.0);

/// The colour of a day of rest in the month view: Qt's dark red, in no
/// colour scheme.
// `calendar.holiday`: kde-more.md K133, K187: the Sundays of the shown month and the names of the
// days that are not working days `Qt::darkRed`, #800000, in both schemes, also on the chosen
// day's Highlight (measured); the window's text where `isHighContrastColorSchemeInUse` (kdatetable.cpp
// `paintCell` at kwidgetsaddons v6.33.0; highcontrasthelper.cpp)
const CALENDAR_HOLIDAY: Color = srgb8(0x8000_00ff);

/// The points the month's and the year's buttons are larger than the
/// general font.
// `calendar.title`: kde-more.md K187: `d->fontsize++`, "Make a little bigger", over the general
// font's whole point size, set on the month and the year button (kdatepicker.cpp `initWidget`,
// `setFontSize` at kwidgetsaddons v6.33.0; measured 11 pt, 15 px, at the default 10 pt)
const CALENDAR_TITLE_EXTRA_PT: f32 = 1.0;

/// What a day's cell is higher than the text's ascent and descent:
/// `setFontSize` adds 4 and `sizeHint` 2.
// `calendar.cell_min_height`: kde-more.md K187: `m_maxCell` the highest short weekday name's
// `boundingRect` + 4, the row `qRound(m_maxCell.height() + 2)` (kdatetable.cpp `setFontSize`,
// `sizeHint` at kwidgetsaddons v6.33.0; measured 24 at Noto Sans 10 pt)
const CALENDAR_CELL_EXTRA_HEIGHT: f64 = 6.0;

/// What a day's cell is wider than the widest short weekday name.
// `calendar.cell_extra_width`: kde-more.md K187: `m_maxCell.width() + 2`, at least the width of
// "88" (kdatetable.cpp `setFontSize` at kwidgetsaddons v6.33.0)
const CALENDAR_CELL_EXTRA_WIDTH: f32 = 2.0;

/// The chosen or hovered day's fill inside its cell: 1 above, 2 below and at
/// the left, 3 at the right, its size made whole.
// `calendar.highlight_margin`: kde-more.md K242 (measured 36 x 21 at (2, 1) in a cell 40.571 x 24,
// scales 1 to 2) and K265 (measured at tables 283, 284, 287 and 290 wide, scales 1 and 2, both
// directions: the fill x + 2 to x + 2 + round(w - 5) across, 1 to 22 down): `paintCell` paints
// `QRectF(0, 0, w - 1, h - 1).toRect()`, off which Breeze takes 2, 1, 2 and 1, so the fill is the
// cell less 5 across and less 3 down, rounded: 36 = round(40.571 - 5) (kdatetable.cpp `paintCell`
// at kwidgetsaddons v6.33.0; breezemetrics.h `ItemView_ItemMargin*` and breezehelper.cpp
// `itemViewItemMargins` at breeze v6.8.4)
const CALENDAR_HIGHLIGHT_MARGIN: Edges = Edges::new(1.0, 3.0, 2.0, 2.0);

/// The year entry's padding, from its popup's edge to the text.
// `calendar.year_popup` padding: kde-more.md K241: the raised frame's 4, and round the text
// `QLineEdit`'s own 1 above and below and 2 at the sides (kpopupframe.cpp at kwidgetsaddons
// v6.33.0; qlineedit_p.cpp at qtbase v6.12.1)
const CALENDAR_YEAR_PADDING: Edges = Edges::new(5.0, 6.0, 5.0, 6.0);

/// The width of the light and of the dark line of the year entry's raised
/// frame, and of the middle between them.
// `calendar.year_bevel` widths: kde-more.md K241 (measured): `KPopupFrame`, a raised box of lines
// of 1 with `setMidLineWidth(2)` (kpopupframe.cpp at kwidgetsaddons v6.33.0)
const CALENDAR_YEAR_BEVEL_WIDTHS: [f32; 2] = [1.0, 2.0];

/// The width of the year entry's text, in advances of "x".
// `calendar.year_field_chars`: kde-more.md K241: 17 (qlineedit.cpp `QLineEdit::sizeHint` at qtbase
// v6.12.1; measured 123 at Noto Sans 10 pt, 17 x 7 and the margins' 4)
const CALENDAR_YEAR_FIELD_CHARS: f32 = 17.0;

/// The side of a rich-text bullet, a filled disc.
// `rich_text.bullet` size: kde-more.md K743 (measured, probe Q31, `QTextBrowser` with Markdown,
// light and dark, scales 1 and 2): a filled disc 6 x 6 at 1 (12 x 12 at 2), logical rows 6 to 12
// of the item's 18 px line, centred on it; K793 (probe Q35): floor(18 / 3) at Noto Sans 10, its
// font height (`QFontMetrics::height`, K173) 18, and floor(h / 3) of the font height at other
// fonts, which `rich_text.layout` states
const RICH_TEXT_BULLET_SIZE: f32 = 6.0;

/// The body font's size in points the rich-text headings were read at.
// `rich_text.headings`: kde-more.md K834 (measured, probe Q37): the body font Noto Sans 10
const RICH_TEXT_HEADINGS_BODY_POINTS: f32 = 10.0;

/// The sizes of the rich-text headings of levels 1 to 6, in points, at the
/// body font of [`RICH_TEXT_HEADINGS_BODY_POINTS`].
// `rich_text.headings` sizes: kde-more.md K834 (measured, probe Q37, `QTextBrowser.setMarkdown`
// "# …" to "###### …"): h1 20, h2 15, h3 12, h4 10, h5 8, h6 7 pt (`fontSizeAdjustment` 3 to −2)
const RICH_TEXT_HEADING_POINTS: [f32; 6] = [20.0, 15.0, 12.0, 10.0, 8.0, 7.0];

/// The weight of every rich-text heading.
// `rich_text.headings` weight: kde-more.md K834 (measured): all weight 700
const RICH_TEXT_HEADING_WEIGHT: u16 = 700;

/// The thickness of a rich-text rule's line.
// `rich_text.rule`: kde-more.md K835 (measured, probe Q37): a 1 logical px line (2 device px at 2)
const RICH_TEXT_RULE_WIDTH: f32 = 1.0;

/// The width of a rich-text table's lines, its own and its cells'.
// `rich_text.table`, `rich_text.table_cell`: kde-more.md K836 (measured, probe Q37): border 1
const RICH_TEXT_TABLE_LINE_WIDTH: f32 = 1.0;

/// A rich-text table's outer lines, the same in both schemes.
// `rich_text.table`: kde-more.md K836 (measured): the bottom and right outer lines #808080, the
// table's borderBrush, in light and dark
const RICH_TEXT_TABLE_LINE: Color = srgb8(0x8080_80ff);

/// The lines between a rich-text table's rows and columns, the same in both
/// schemes.
// `rich_text.table_cell`: kde-more.md K836 (measured): the lines between rows and columns
// #c0c0c0, in light and dark
const RICH_TEXT_TABLE_CELL_LINE: Color = srgb8(0xc0c0_c0ff);

/// The padding of a rich-text table's cell.
// `rich_text.table_cell` padding: kde-more.md K836 (measured): cellPadding 4, cellSpacing 0
const RICH_TEXT_TABLE_CELL_PADDING: f32 = 4.0;

/// The weight of a rich-text table's header cells.
// `rich_text.table_header`: kde-more.md K836 (measured): header cells bold, K837's bold 700
const RICH_TEXT_TABLE_HEADER_WEIGHT: u16 = 700;

/// The side of a rich-text task's box, between its lines' centres.
// `rich_text.task_box`: kde-more.md K838 (measured, probe Q37; amended 2026-12-25, a redraw
// exact at 1 and 2, light and dark): four lines centred on x 29 and 41 and y 31 and 43, 12
// apart; the ink 14 x 14 at 1 is that box and the half-pixel spread of its lines
const RICH_TEXT_TASK_BOX_SIZE: f32 = 12.0;

/// The room between a rich-text task's box and its text.
// `rich_text.task_box` margin: kde-more.md K838 (amended 2026-12-25): the box centred 9 left of
// the text's x 44, so its right line's centre 3 before it; the row's "2 px" is the ink at 1 alone
// (6 dev, 3 logical, at 2)
const RICH_TEXT_TASK_BOX_GAP: f32 = 3.0;

/// The width of a rich-text task box's lines.
// `rich_text.task_box` stroke: kde-more.md K838 (amended 2026-12-25): a cosmetic pen, 1 device px
// at every scale, which `RichTextLayout::QTextDocument` states; 1 at scale 1
const RICH_TEXT_TASK_BOX_LINE_WIDTH: f32 = 1.0;

/// How far each level of a rich-text list indents its items' text.
// `rich_text.list_indent`: kde-more.md K743, K744 (measured): the item text's cursor at logical 44,
// the document's margin 4 and the list's indent 1 x `indentWidth` 40, bullets and numbers alike
const RICH_TEXT_LIST_INDENT: f32 = 40.0;

/// The distance from a rich-text bullet to its item's text.
// `rich_text.bullet_gap`: kde-more.md K743 (measured): the disc at logical x 35 to 41, the text at
// 44; K793 (probe Q35): the whole advance of a space at Noto Sans 10, 3, and that advance at other
// fonts, which `rich_text.layout` states
const RICH_TEXT_BULLET_GAP: f32 = 3.0;

/// Where a rich-text list's numbers stand in their column.
// `rich_text.number_align`: kde-more.md K744 (measured, left to right): "8.", "9." and "10." end on
// the same device column (39 to 40 at 1, 79 to 80 at 2), "10." starting further left; K792 (probe
// Q35): against the item text's start less a space's whole advance
const RICH_TEXT_NUMBER_ALIGN: TitleAlign = TitleAlign::End;

/// A rich-text block quote's distance from the left and the right edge of the document's text.
// `rich_text.quote` margin: kde-more.md K745 (measured): the block's left and right margin 40, its
// text at logical 44 as a list item's
const RICH_TEXT_QUOTE_INDENT: f32 = 40.0;

/// The share of the status colour in a message's and a badge's fill.
// kde-more.md K117: a message lays the status colour at `opacity: 0.20` over the set's background
// (controls/InlineMessage.qml at kirigami v6.33.0); K123, K536: a badge's fill is a plain colour,
// `ColorUtils.tintWithAlpha(Theme.backgroundColor, S, 0.2)` with no opacity (controls/Badge.qml
// at kirigami v6.33.0; measured round(0.2 S + 0.8 B), 8 of 8)
const STATUS_FILL_ALPHA: f32 = 0.2;

/// A message's padding, from the line's inner edge.
// kde-more.md K118, settled 2026-12-15 (design): the control's padding 4, and at the sides the
// icon's `leftMargin: smallSpacing` 4 before it and the 4 `fixedContentWidth` keeps after the text
// (templates/InlineMessage.qml at kirigami v6.33.0); read, not measured
const MESSAGE_PADDING: Edges = Edges::new(4.0, 8.0, 4.0, 8.0);

/// The size of a message's icon.
// kde-more.md K118: `Units.iconSizes.smallMedium`, 22 (templates/InlineMessage.qml at kirigami
// v6.33.0)
const MESSAGE_ICON_SIZE: f32 = 22.0;

/// The space between a message's icon and its text.
// kde-more.md K118, settled 2026-12-15 (design): the label's `leftMargin: Units.largeSpacing`, 8
// (templates/InlineMessage.qml at kirigami v6.33.0)
const MESSAGE_ICON_TEXT_GAP: f32 = 8.0;

/// The radius of the corners of a message's fill, inside its line.
// `message.fill_corners`: kde-more.md K220 (measured at scales 1 and 2, all four kinds: the fill 1 px
// inside the container of radius 5; InlineMessage.qml at kirigami v6.33.0)
const MESSAGE_FILL_RADIUS: f32 = 3.0;

/// The tallest text beside which a message's icon is centred.
// `message.icon_centred_up_to`: kde-more.md K757 (probe Q34, measured): Kirigami's
// `InlineMessage` centres its icon beside every text up to 37 px high and places it at the
// content's top + 4 beside every text from 38 up, whatever the line count, light and dark, scales
// 1 and 2; read at whole heights only, so 37 is the tallest height read centred; a text's height
// compared rounded up to a whole logical pixel, as K753 and K754 read Qt laying out Kirigami's
// dialog heading (extended to the message's label, not read)
const MESSAGE_ICON_CENTRED_UP_TO: f32 = 37.0;

/// The space between the box a closable tag's text is laid in and its remove button.
// `tag.remove_gap`: kde-more.md K756 (probe Q34, measured): Kirigami's `Chip` starts the remove
// button's box 4 after the text's box, the advance rounded up to a whole logical px, 40 of 40
// closable readings, light and dark, scales 1 and 2 (its `spacing` 4)
const TAG_REMOVE_GAP: f32 = 4.0;

/// A tag's padding, from the line's inner edge.
// kde-more.md K122, settled 2026-12-15: top 4, right 7, bottom 4, left 7 for a tag with no icon
// and no remove button (controls/Chip.qml at kirigami v6.33.0); measured (`quick_light.png`)
const TAG_PADDING: Edges = Edges::new(4.0, 7.0, 4.0, 7.0);

/// The alpha of Highlight in a checked tag's fill and in its line.
// kde-more.md K122: fill 0.2, line 0.9 (private/DefaultChipBackground.qml at kirigami v6.33.0)
const TAG_CHECKED_ALPHA: [f32; 2] = [0.2, 0.9];

/// The alpha of Highlight in a pressed tag's fill and in its line.
// kde-more.md K122: fill 0.3, line 0.7 (private/DefaultChipBackground.qml at kirigami v6.33.0)
const TAG_PRESSED_ALPHA: [f32; 2] = [0.3, 0.7];

/// A badge's padding, from the line's inner edge.
// kde-more.md K123, settled 2026-12-15: 3 and 7 (Kirigami's 4 and 8 from the outer edge;
// templates/Badge.qml at kirigami v6.33.0); measured (`quick_*.png`)
const BADGE_PADDING: Edges = Edges::new(3.0, 7.0, 3.0, 7.0);

/// How far a badge's text colour moves from WindowText towards the badge's fill.
// kde-more.md K123, settled 2026-12-15: ForegroundNormal moved 0.17 towards the fill, interpolated
// in HSV as Kirigami's colorutils.cpp does (controls/Badge.qml at kirigami v6.33.0)
const BADGE_TEXT_BALANCE: f64 = 0.17;

/// A badge's text weight.
// kde-more.md K123: bold (controls/Badge.qml at kirigami v6.33.0)
const BADGE_TEXT_WEIGHT: u16 = 700;

/// The space between a badge's icon and its text.
// kde-more.md K123: "Icon at the label's size, 4 to the text" (controls/Badge.qml,
// templates/Badge.qml at kirigami v6.33.0)
const BADGE_ICON_TEXT_GAP: f32 = 4.0;

/// A breadcrumb bar's least width and height.
// kde-more.md K125, K126, settled 2026-12-15 (design): `setMinimumWidth(100)`, and the height
// fixed at the editable path box's size hint, Breeze's `MenuButton_IndicatorWidth` 20 plus twice
// the frame width 6 (kio kurlnavigator.cpp at kio v6.33.0; breezestyle.cpp
// `comboBoxSizeFromContents` at breeze v6.8.4)
const BREADCRUMB_MIN_SIZE: [f32; 2] = [100.0, 32.0];

/// A breadcrumb item's padding at both ends.
// kde-more.md K126: 5 (kurlnavigatorbutton.cpp `sizeHint`, `paintEvent` at kio v6.33.0)
const BREADCRUMB_ITEM_PADDING_HORIZONTAL: f32 = 5.0;

/// The width of the room between two breadcrumb items that holds the arrow.
// kde-more.md K126, settled 2026-12-15: half the bar's 32 (kurlnavigatorbutton.cpp `arrowWidth`
// at kio v6.33.0)
const BREADCRUMB_ARROW_ROOM: f32 = 16.0;

/// The weight of a breadcrumb's last item.
// kde-more.md K126: the last part bold (kurlnavigatorbutton.cpp `paintEvent` at kio v6.33.0)
const BREADCRUMB_LAST_WEIGHT: u16 = 700;

/// The state precedence of the combo box's field: disabled over open over
/// hover, as the button's (an open combo box is "a pressed button frame
/// whatever the pointer does": `combo_box.open_background`'s citation).
const DISABLED_OPEN_HOVER: &[&[WidgetState]] =
    &[&[WidgetState::DISABLED, WidgetState::OPEN, WidgetState::HOVER]];

/// The state precedence of a part with rules for disabled, pressed and
/// hover: disabled over pressed over hover (spec §3's example; 0.7.2's
/// pressed colours win over its hover colours).
const DISABLED_PRESSED_HOVER: &[&[WidgetState]] = &[&[
    WidgetState::DISABLED,
    WidgetState::PRESSED,
    WidgetState::HOVER,
]];

/// The state precedence of a part with rules for disabled and hover but none
/// for pressed: disabled over hover.
const DISABLED_HOVER: &[&[WidgetState]] = &[&[WidgetState::DISABLED, WidgetState::HOVER]];

/// The state precedence of a part with rules for pressed and hover but none
/// for disabled: pressed over hover.
const PRESSED_HOVER: &[&[WidgetState]] = &[&[WidgetState::PRESSED, WidgetState::HOVER]];

/// The font DPI a point size converts at: 0.7.2's on every desktop but
/// macOS (`ResolutionContext::from_system`, `src/resolve/context.rs`; spec
/// §4, `Typography::font_dpi`).
// `typography.font_dpi`: kde-more.md K1107 (measured): 9 pt 12 px, 10 pt 13 px, 12 pt 16 px at 96
// dpi
const FONT_DPI: f32 = 96.0;

// ---------------------------------------------------------------------------
// The constants of the derivations from the system's colours, each as 0.7.2's
// KDE reader states and cites it (`src/kde/colors.rs`)
// ---------------------------------------------------------------------------

/// Breeze's `Metrics::Blend_Value` (breezemetrics.h:176 at breeze v6.7.5), the
/// alpha of the selection colour over a checked indicator's fill
/// (breezehelper.cpp:40), of the selection colour over a hovered item-view row
/// (breezestyle.cpp:4871-4875 at breeze f0b1d75) and of the selection colour in
/// the keyboard focus band (breezestyle.cpp:6776-6779); kde-more.md K139, K143,
/// K165; docs/platform-facts.md §2.5, §2.15.
const BLEND_VALUE: f32 = 0.3;

/// `kdeglobals` `[KDE] frameContrast` where it is unset, KColorScheme's own
/// default (kcolorscheme.cpp:529-538 at 27066d47; kde.md D1;
/// docs/platform-facts.md §2.11).
const FRAME_CONTRAST_DEFAULT: f64 = 0.2;

/// `kdeglobals` `[KDE] contrast` where it is unset or not an integer,
/// KColorScheme's own default: `contrastF` is `0.1 * readEntry("contrast", 7)`
/// (kcolorscheme.cpp:519-527 at kcolorscheme v6.31.0; docs/platform-facts.md
/// §2.15). The system path keeps it, as 0.7.2's KDE reader does, for a
/// `kdeglobals` that does not state `[KDE] contrast` (`src/kde/colors.rs`,
/// `contrast`).
const CONTRAST_DEFAULT: i32 = 7;

/// Breeze's own `[KDE] contrast`: both of its colour schemes state 4
/// (BreezeLight.colors:195, BreezeDark.colors:202, `colors/` at breeze
/// f0b1d7534aa2356d7336241d0c7051522e8a6b68). The preset's settings carry it,
/// so its static values and every layer-3 recomputation over them read it.
// `list.grid_color`: platform-facts.md (§2.15): the `[KDE] contrast`, 4 in both Breeze schemes
const BREEZE_CONTRAST: i32 = 4;

/// Whether KColorScheme builds an inactive window's selection from the Window
/// set where kdeglobals states neither `[ColorEffects:Inactive]
/// ChangeSelectionColor` nor the group's `Enable`: true
/// (kcolorscheme.cpp:304-316 at kcolorscheme v6.31.0). The KDE reader states
/// it where a file has a `[ColorEffects:*]` group but neither key.
pub(crate) const CHANGE_SELECTION_COLOR_DEFAULT: bool = true;

/// Breeze's `[ColorEffects:Disabled]`, the same in both of its schemes:
/// ContrastEffect Fade 0.65, IntensityEffect Darken 0.1, ColorEffect none,
/// Color 56,56,56 (BreezeLight.colors, BreezeDark.colors at breeze v6.8.4);
/// KColorScheme's defaults for the group are the same numbers
/// (kcolorscheme.cpp:36-49 at v6.31.0; rc1 `kde_config/defaults.rs`,
/// `DISABLED`), so a system that states no such group has them too.
// `defaults.disabled_text_color`: kde.md R3, R5: the fade 0.65, then darken 0.1;
// `[ColorEffects:Disabled]` of both schemes: ColorAmount 0, Color 56,56,56
const BREEZE_DISABLED_EFFECTS: KdeStateEffects = KdeStateEffects {
    enabled: true,
    intensity: KdeIntensityEffect::Darken,
    intensity_amount: 0.1,
    color: KdeColorEffect::None,
    color_amount: 0.0,
    color_color: srgb8(0x3838_38ff),
    contrast: KdeContrastEffect::Fade,
    contrast_amount: 0.65,
};

/// Breeze's `arrowShade`: its arrow is its text mixed 15 % towards its
/// background (breezehelper.cpp `arrowColor` at breeze v6.8.4; kde-more.md
/// K43, K44).
const ARROW_SHADE: f64 = 0.15;

/// How much of the view's Text a tree's branch lines take into its Base: a
/// quarter, 0.25 (kde-more.md K1307).
const TREE_LINE_SHADE: f64 = 0.25;

/// The alpha of the window text in a groove: its 0.2 times the groove's 0.7,
/// 0.14 (breezehelper.cpp:1094, :1216; breezestyle.cpp:6302, :8069 at breeze
/// v6.8.2; kde.md D17, B1).
const GROOVE_ALPHA: f32 = 0.14;

/// The factor of `QColor::darker` an unselected tab is filled with,
/// `Window.darker(120)` (breezehelper.cpp:1495-1496 at breeze v6.8.2; kde.md
/// R6).
const TAB_DARKER: i32 = 120;

/// The factor of `QColor::darker` Kirigami's pressed link takes,
/// `Qt.darker(normalColor)`, `darker(200)` (templates/LinkButton.qml:66 at
/// kirigami v6.31.0; kde.md D11).
const LINK_PRESSED_DARKER: i32 = 200;

/// `radioCheckSunkenDarkeningFactor`, the factor of `QColor::darker` a
/// pressed check box's and radio button's Button fill takes
/// (breezehelper.cpp:42, :862 at breeze f0b1d75).
// `checkbox.indicator`, `radio.indicator` PRESSED: kde-more.md K165 (measured): darker(110)
const CHECK_PRESSED_DARKER: i32 = 110;

/// Kirigami's card's second shadow: its fill at alpha 0.6 made
/// `Qt.darker(…, 1.1)`, `darker(110)` (DefaultCardBackground.qml, the inner
/// rectangle, at kirigami v6.33.0; kde-more.md K14).
const CARD_SHADE_ALPHA: f32 = 0.6;
const CARD_SHADE_DARKER: i32 = 110;

/// How far a checked, non-flat Breeze button's fill moves from `Button`
/// towards `ButtonText`: `KColorUtils::mix(palette.button(),
/// palette.buttonText(), 0.125)` (breezehelper.cpp:695-699 at breeze f0b1d75;
/// docs/platform-facts.md §2.3).
const CHECKED_BUTTON_MIX: f64 = 0.125;

/// How far a pressed, enabled, non-flat Breeze button's fill moves from
/// `Button` towards `Highlight`: `KColorUtils::mix(palette.button().color(),
/// highlightColor, Metrics::Blend_Value)`, the `qreal` 0.3
/// (breezehelper.cpp:694, breezemetrics.h:176 at breeze f0b1d75;
/// docs/platform-facts.md §2.3).
const PRESSED_BUTTON_MIX: f64 = 0.3;

/// How far an active window's default button moves from `Button` towards
/// `Highlight`: `KColorUtils::mix(palette.button().color(), highlightColor,
/// 0.2)` (breezehelper.cpp:700-702 at breeze f0b1d75; docs/platform-facts.md
/// §2.3).
const DEFAULT_BUTTON_MIX: f64 = 0.2;

/// How far the default button's frame moves from `Highlight` towards the
/// plain frame, `mix(Button, ButtonText, frameContrast)`: 0.5
/// (breezehelper.cpp:700-702 at breeze f0b1d75; docs/platform-facts.md §2.3).
const DEFAULT_BUTTON_FRAME_MIX: f64 = 0.5;

/// How far a hovered or pressed header section moves from `Button` towards
/// the hover or the focus colour: `KColorUtils::mix(palette.button(),
/// hoverColor, 0.2)` and `mix(…, focusColor, 0.2)` (breezestyle.cpp:6828-6837
/// at breeze f0b1d75; docs/platform-facts.md §2.15).
const HEADER_SECTION_MIX: f64 = 0.2;

/// The alpha of `Highlight` in a hovered item-view row's 1 px outline
/// (breezestyle.cpp:4880-4884 at breeze f0b1d75; kde-more.md K143;
/// docs/platform-facts.md §2.15).
const LIST_HOVER_OUTLINE_ALPHA: f32 = 0.8;

/// The factor of `QColor::lighter` that fills a hovered, selected item-view
/// row, `Highlight.lighter(110)` (breezestyle.cpp:4876 at breeze f0b1d75;
/// docs/issues/0004_kde-leftovers-rationale.md, L3: #44bfff, measured).
// `list.highlight` SELECTED and HOVER: kde-more.md K213 (measured): `lighter(110)` #44bfff
const LIST_SELECTED_HOVER_LIGHTER: i32 = 110;

/// The alpha a Breeze scroll-bar handle's colour is filled with over the
/// window, `overlayColors(bg, alphaColor(fg, 0.5))` (breezehelper.cpp:1284
/// at breeze f0b1d75; docs/platform-facts.md §2.8).
const SCROLLBAR_HANDLE_ALPHA: f32 = 0.5;

/// The alpha of the window text over the window in a Breeze scroll-bar handle at
/// rest, the pointer off the bar: the handle colour `WindowText` at 0.5
/// (breezehelper.cpp:279), times 0.7 off the bar (breezestyle.cpp:6401-6403),
/// filled at half of that over the window, `overlayColors(Window, alphaColor(fg,
/// 0.5))` (breezehelper.cpp:1284, :349-355; breezestyle.cpp:6405) at breeze
/// f0b1d75, with animations on, their default (breeze.kcfg:45-47);
/// kde-more.md K172; docs/platform-facts.md §2.8.
const SCROLLBAR_IDLE_HANDLE_ALPHA: f32 = 0.175;

/// The alpha of the window text over the window in a Breeze scroll-bar handle
/// with the pointer on the bar but off the handle: the handle colour
/// `WindowText` at 0.5 (breezehelper.cpp:279), times the factor 1 on the bar
/// in place of 0.7 (breezestyle.cpp:6401-6403), filled at half of that over
/// the window (breezehelper.cpp:1284, :349-355; breezestyle.cpp:6405) at
/// breeze f0b1d75; kde-more.md K172; docs/platform-facts.md §2.8.
const SCROLLBAR_BAR_HOVER_HANDLE_ALPHA: f32 = 0.25;

/// The alpha of the idle colour of a Breeze scroll-bar handle, WindowText at
/// 0.5, which `scrollBarHandleColor` mixes premultiplied with the opaque hover
/// or focus colour before `renderScrollBarHandle` sets the pen's alpha
/// absolutely (`transparentize`): the weight of the idle line in the pen's
/// fades, [`ScrollbarWidget::idle_line_weight`] (breezehelper.cpp
/// `scrollBarHandleColor`, `renderScrollBarHandle` at breeze v6.8.4;
/// kde-more.md K199, measured in design run 10 M2).
const SCROLLBAR_IDLE_COLOR_ALPHA: f32 = 0.5;

/// The factor of a Breeze scroll-bar handle's alpha with the pointer off the
/// bar, 0.7 (breezestyle.cpp:6401-6403 at breeze f0b1d75,
/// `drawScrollBarSliderControl` at breeze v6.8.4).
// `scrollbar.thumb` with the pointer off the bar: kde-more.md K199; platform-facts.md (§2.8): 0.7
const SCROLLBAR_OFF_BAR_FACTOR: f32 = 0.7;

/// The alpha of the focus colour over the window in a Breeze scroll-bar handle
/// of the view that has the focus, the pointer off the bar: the handle colour
/// `focusColor()`, View's `DecorationFocus`, at 1.0 (breezehelper.cpp:298-299),
/// times 0.7 off the bar (breezestyle.cpp:6401-6403), filled at half of that
/// over the window (breezehelper.cpp:1284, :349-355; breezestyle.cpp:6405) at
/// breeze f0b1d75, 1.0 × 0.7 × 0.5; platform-facts.md (§2.8). Set as Breeze
/// sets it, in two steps each stored in Qt's 16 bits: 0.7 is 45875 of 65535,
/// halved 22938, where 0.35 at once is 22937 (kde-more.md K199;
/// `drawScrollBarSliderControl`, `renderScrollBarHandle`'s `alphaColor(fg,
/// 0.5)` at breeze v6.8.4). Through `kcu_overlay` it gives the measured
/// #b1d9ef / #2a546b on Breeze's colours and #eaa3a3 on a scheme of its own
/// (`docs/evidence/breeze-offscreen/2026-12-01/`). With the pointer on the bar
/// the factor is 1, [`SCROLLBAR_HANDLE_ALPHA`]. The hovered handle at the
/// factor 0.7, the bar's fade's other end, takes View's `DecorationHover` at
/// the same alpha (kde-more.md K199).
fn scrollbar_focused_handle_alpha() -> f32 {
    alpha_in_steps(&[SCROLLBAR_OFF_BAR_FACTOR, SCROLLBAR_HANDLE_ALPHA])
}

/// The alpha of the button text a checked flat Breeze button is filled
/// with, `alphaColor(palette.buttonText().color(), 0.125)`
/// (breezehelper.cpp:681-684 at breeze f0b1d75; docs/platform-facts.md §2.13).
const FLAT_CHECKED_ALPHA: f32 = 0.125;

/// The alpha of the selection colour a flat Breeze button that is the
/// default one is filled with under the pointer or the keyboard focus,
/// `alphaColor(highlightColor, 0.125)` (breezehelper.cpp:685-687 at breeze
/// 6.8.2; `docs/facts/kde/button.toml` on `v0.8.0-rc1` at `78ee0efd`, row
/// K1.24).
// `button.body` flat and the default one, HOVER: kde-more.md K223 (measured disabled): Highlight
// at 0.125
const FLAT_DEFAULT_ALPHA: f32 = 0.125;

/// How far a palette's alternate row moves from its set's background
/// towards the text: a rule of the palette mapping (S §3.3, backlog 5727 c),
/// the share Breeze's own alternates have, the alternate's distance from the
/// background as a share of the way to the text, per channel, in
/// BreezeLight.colors and BreezeDark.colors at breeze v6.8.4
/// (`tests/fixtures/kde/`): View 3.6 to 4.4 %, Window 4.1 to 5.9 %.
// No platform value: the crate's own share, used under a palette alone, rounded from those
// measured shares.
const PALETTE_ALTERNATE_MIX: f64 = 0.04;

/// How far a Qt Widgets menu's panel moves from `Window` towards `Base`:
/// `frameBackgroundColor()`, `KColorUtils::mix(Window, Base,
/// Metrics::Blend_Value)`, the `qreal` 0.3 (`drawPanelMenuPrimitive`,
/// breezestyle.cpp:4708; breezehelper.cpp:200-203; breezemetrics.h:176 at breeze
/// f0b1d75; docs/platform-facts.md §2.6).
const MENU_PANEL_MIX: f64 = 0.3;

/// How far a hovered menu item's outline moves from the focus colour towards
/// the window text: `focusOutlineColor()`, `KColorUtils::mix(focusColor,
/// WindowText, 0.15)` (breezehelper.cpp:172-175, breezestyle.cpp:6021-6049 at
/// breeze f0b1d75; docs/platform-facts.md §2.6).
const MENU_HOVER_OUTLINE_MIX: f64 = 0.15;

/// The opacity Breeze draws a menu item's shortcut at, in the item label's
/// colour role and font: `WindowText`, `HighlightedText` on a pressed item,
/// the Disabled group's on a disabled one (`drawMenuItemControl`,
/// breezestyle.cpp:6153-6166 at breeze f0b1d75; kde-more.md K124;
/// platform-facts.md (§2.6)).
/// Breeze's shortcut measures 178/255 where [`translucent`] stores 179
/// (`docs/evidence/breeze-offscreen/2026-12-01/`).
const MENU_SHORTCUT_ALPHA: f32 = 0.7;

/// The alpha of the hover decoration a hovered, unselected Breeze tab is
/// filled with, `alphaColor(hoverColor(palette), 0.2)` (breezehelper.cpp:1497
/// at breeze f0b1d75; docs/platform-facts.md §2.11).
const TAB_HOVER_ALPHA: f32 = 0.2;

/// The alpha of the accent over the window in a Breeze progress bar's
/// contents, `alphaColor(fg, 0.7)` (breezehelper.cpp:1216 at breeze f0b1d75;
/// docs/platform-facts.md §2.10).
const PROGRESS_FILL_ALPHA: f32 = 0.7;

/// The alpha qqc2-desktop-style's switch tints its off track's text colour
/// by its background at, `blendBackgroundWithTextColorWithRatio(0.9)`
/// (`org.kde.desktop/private/SwitchIndicator.qml:49` at v6.31.0;
/// docs/platform-facts.md §2.21).
const SWITCH_OFF_TINT_ALPHA: f64 = 0.9;

/// The alpha of the highlight over the switch's on track, `Qt.alpha(
/// highlightColor, 0.5)` (SwitchIndicator.qml:62 at v6.31.0;
/// docs/platform-facts.md §2.21).
const SWITCH_ON_ALPHA: f32 = 0.5;

// ---------------------------------------------------------------------------
// The colours from the constants and the system's settings
// ---------------------------------------------------------------------------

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

/// The colour whose 8-bit premultiplied pixel is `rgba`, `0xRRGGBBAA`, its
/// alpha not 0: each colour channel over the alpha, the alpha over 255,
/// unrounded, as [`raster_fill`] states Qt's raster source. Called only in
/// constants ([`LIGHT`], [`DARK`] and the tests' own), so the check that the
/// alpha is not 0 and no channel exceeds it holds at compile time; a call
/// outside a constant would panic where it fails.
const fn premultiplied8(rgba: u32) -> Color {
    const SCALE: f32 = u8::MAX as f32;
    let [r, g, b, a] = rgba.to_be_bytes();
    assert!(
        a != 0 && r <= a && g <= a && b <= a,
        "a premultiplied pixel: its alpha not 0, no channel above it"
    );
    let alpha = a as f32;
    Color::new(
        r as f32 / alpha,
        g as f32 / alpha,
        b as f32 / alpha,
        alpha / SCALE,
    )
}

/// The system's colours `os` laid over `c` field by field, as 0.7.2's KDE
/// reader lays its result over the preset (`src/kde/colors.rs`,
/// `populate_colors`; spec §8, "The KDE part"): a colour the system states
/// replaces the constant it is the setting of; a colour 0.7.2 derives is
/// derived, with the same inputs, kernel and arguments, only where the system
/// states every colour it reads, else the constant stays. A missing
/// `kde_frame_contrast` or `kde_contrast` is KColorScheme's default, as in
/// 0.7.2's reader (not Breeze's own contrast, which only the preset's
/// settings carry: [`BREEZE_CONTRAST`]), and a
/// missing `kde_effects` changes the selection as KColorScheme's default does
/// ([`CHANGE_SELECTION_COLOR_DEFAULT`]).
fn lay_system_over(c: &mut SchemeColors, os: &OsColors) {
    let surfaces = os.surfaces.clone().unwrap_or_default();
    let window = surfaces.window.unwrap_or_default();
    let view = surfaces.view.unwrap_or_default();
    let button = surfaces.button.unwrap_or_default();
    let tooltip = surfaces.tooltip.unwrap_or_default();
    let header = surfaces.header.unwrap_or_default();
    let title_bar = surfaces.title_bar.unwrap_or_default();
    let title_bar_inactive = surfaces.title_bar_inactive.unwrap_or_default();
    let selection = os.selection.unwrap_or_default();
    let [error, warning, success, info] = os.status.unwrap_or_default();
    let (window_bg, window_fg) = (window.background, window.foreground);
    let (view_bg, view_fg) = (view.background, view.foreground);
    let (button_bg, button_fg) = (button.background, button.foreground);
    let (highlight, highlight_fg) = (selection.background, selection.foreground);
    let (focus, hover) = (os.kde_decoration_focus, os.kde_decoration_hover);
    // KColorScheme takes a key the Header group lacks from `[Colors:Window]`
    // (0.7.2's toolbar colours, `populate_colors`); not where the client's
    // colour is unknown ([`OsColors::kde_header_unread`]).
    let [header_bg_unread, header_fg_unread] = os.kde_header_unread;
    let (header_bg, header_fg) = (
        header
            .background
            .or(window_bg.filter(|_| !header_bg_unread)),
        header
            .foreground
            .or(window_fg.filter(|_| !header_fg_unread)),
    );

    // The settings, each where stated.
    c.frame_contrast = os.kde_frame_contrast.unwrap_or(FRAME_CONTRAST_DEFAULT);
    c.contrast = os.kde_contrast.unwrap_or(CONTRAST_DEFAULT);
    c.change_selection_color = os
        .kde_effects
        .map_or(CHANGE_SELECTION_COLOR_DEFAULT, |e| e.change_selection_color);
    replace(&mut c.window_background, window_bg);
    replace(&mut c.window_foreground, window_fg);
    replace(&mut c.window_foreground_muted, window.foreground_muted);
    replace(&mut c.view_background, view_bg);
    replace(&mut c.view_foreground, view_fg);
    c.view_foreground_muted = view.foreground_muted.or(c.view_foreground_muted);
    replace(&mut c.placeholder, view.foreground_muted);
    replace(&mut c.decoration_hover, hover);
    replace(&mut c.selection_background, highlight);
    replace(&mut c.selection_foreground, highlight_fg);
    replace(&mut c.accent, focus);
    replace(&mut c.link, os.link);
    c.link_visited = os.link_visited.or(c.link_visited);
    replace(&mut c.error, error);
    replace(&mut c.warning, warning);
    replace(&mut c.success, success);
    replace(&mut c.info, info);
    replace(&mut c.button_background, button_bg);
    replace(&mut c.button_foreground, button_fg);
    replace(&mut c.list_alternate_row, os.alternate_row_background);
    replace(&mut c.tooltip_background, tooltip.background);
    replace(&mut c.tooltip_foreground, tooltip.foreground);
    replace(&mut c.title_bar_background, title_bar.background);
    c.title_bar_foreground = title_bar.foreground.or(c.title_bar_foreground);
    replace(
        &mut c.title_bar_inactive_background,
        title_bar_inactive.background,
    );
    replace(
        &mut c.title_bar_inactive_foreground,
        title_bar_inactive.foreground,
    );
    replace(&mut c.toolbar_background, header_bg);
    replace(&mut c.header_foreground, header_fg);
    replace(&mut c.window_alternate, os.kde_window_alternate_background);
    replace(
        &mut c.window_decoration_focus,
        os.kde_window_decoration_focus,
    );
    replace(
        &mut c.window_decoration_hover,
        os.kde_window_decoration_hover,
    );
    replace(
        &mut c.button_decoration_hover,
        os.kde_button_decoration_hover,
    );
    c.disabled_effects = os
        .kde_effects
        .and_then(|e| e.disabled)
        .unwrap_or(BREEZE_DISABLED_EFFECTS);
    c.wm_frames = os.kde_title_bars_from_wm.then(|| {
        let frame = os.kde_wm_frame.unwrap_or(c.window_background);
        [frame, os.kde_wm_inactive_frame.unwrap_or(frame)]
    });
    let frames = c.wm_frames;
    c.wm_title_foregrounds = os
        .kde_title_bars_from_wm
        .then_some([title_bar.foreground, title_bar_inactive.foreground]);
    c.header_group = !(os.kde_no_header_group || os.kde_title_bars_from_wm);
    c.close_negative = os.kde_title_bar_inactive_negative;
    c.title_text_invalid = os.kde_title_text_invalid;
    let [active_invalid, inactive_invalid] = c.title_text_invalid;
    c.invalid_title_ink = [
        title_bar.foreground.filter(|_| active_invalid),
        title_bar_inactive.foreground.filter(|_| inactive_invalid),
    ];
    c.title_bar_unread = os.kde_title_bar_unread;
    c.title_text_unread = os.kde_title_text_unread;
    c.header_background_unread = [header_bg_unread, os.kde_header_inactive_background_unread];
    c.header_foreground_unread = [header_fg_unread, os.kde_header_inactive_foreground_unread];
    c.view_foreground_unread = os.kde_view_foreground_unread;
    c.header_from_window = os.kde_no_header_group;

    derive(
        c,
        &Settings {
            window_bg: Laid::stated(window_bg),
            window_fg: Laid::stated(window_fg),
            window_fg_muted: Laid::stated(window.foreground_muted),
            window_alternate: Laid::stated(os.kde_window_alternate_background),
            window_focus: Laid::stated(os.kde_window_decoration_focus),
            view_bg: Laid::stated(view_bg),
            view_fg: Laid::stated(view_fg),
            view_alternate: Laid::stated(os.alternate_row_background),
            button_bg: Laid::stated(button_bg),
            button_fg: Laid::stated(button_fg),
            highlight: Laid::stated(highlight),
            highlight_fg: Laid::stated(highlight_fg),
            focus: Laid::stated(focus),
            hover: Laid::stated(hover),
            header_bg: Laid::stated(header_bg),
            header_fg: Laid::stated(header_fg),
            tooltip_bg: Laid::stated(tooltip.background),
            tooltip_fg: Laid::stated(tooltip.foreground),
            title_bg: Laid::stated(frames.map_or(title_bar.background, |[active, _]| Some(active))),
            title_inactive_bg: Laid::stated(
                frames.map_or(title_bar_inactive.background, |[_, inactive]| {
                    Some(inactive)
                }),
            ),
            palette_text: Laid::stated(view_fg),
            link: Laid::stated(os.link),
            window_hover: Laid::stated(os.kde_window_decoration_hover),
            button_hover: Laid::stated(os.kde_button_decoration_hover),
            placeholder: Laid::stated(view.foreground_muted),
        },
        Recompute::WhereEveryInputIsLaid,
    );
}

/// The active palette `palette` and the explicit accent `accent` (layer 3,
/// spec §6, resolution step 2) laid over the settings in force in `c`, as
/// spec §8, "The KDE part", *Palette* and *Explicit accent*, state: each
/// setting a slot names replaced by the slot's colour, then the six settings
/// Plasma writes from the accent replaced by what it writes over them
/// ([`lay_accent_over`]); a derived colour that reads a replaced setting, the
/// handle of the view that has the focus (`S3`) among them, is derived again
/// from the settings in force, every other one kept. Kirigami's darker
/// pressed link stays the palette's link where it would not be readable on
/// the palette ([`Palette::link_shade`]).
fn lay_layer_3_over(c: &mut SchemeColors, palette: Option<&Palette>, accent: Option<Color>) {
    let by_palette = palette.is_some();
    if let Some(p) = palette {
        lay_palette_over(c, p);
    }
    if let Some(accent) = accent {
        lay_accent_over(c, accent);
    }
    if !by_palette && accent.is_none() {
        return;
    }
    let laid = |value: Color, by: bool| Laid {
        value: Some(value),
        laid: by,
    };
    let in_force = Settings::in_force(c);
    // The selection's pair, the decorations and the link: both layers state them.
    derive(
        c,
        &Settings {
            window_bg: laid(c.window_background, by_palette),
            window_fg: laid(c.window_foreground, by_palette),
            window_fg_muted: laid(c.window_foreground_muted, by_palette),
            window_alternate: laid(c.window_alternate, by_palette),
            window_focus: laid(c.window_decoration_focus, true),
            view_bg: laid(c.view_background, by_palette),
            view_fg: laid(c.view_foreground, by_palette),
            view_alternate: laid(c.list_alternate_row, by_palette),
            button_bg: laid(c.button_background, by_palette),
            button_fg: laid(c.button_foreground, by_palette),
            highlight: laid(c.selection_background, true),
            highlight_fg: laid(c.selection_foreground, true),
            focus: laid(c.accent, true),
            hover: laid(c.decoration_hover, true),
            header_bg: laid(c.toolbar_background, by_palette),
            header_fg: laid(c.header_foreground, by_palette),
            tooltip_bg: laid(c.tooltip_background, by_palette),
            tooltip_fg: laid(c.tooltip_foreground, by_palette),
            title_bg: Laid {
                laid: by_palette,
                ..in_force.title_bg
            },
            title_inactive_bg: Laid {
                laid: by_palette,
                ..in_force.title_inactive_bg
            },
            palette_text: laid(c.view_foreground, by_palette),
            link: laid(c.link, true),
            window_hover: laid(c.window_decoration_hover, true),
            button_hover: laid(c.button_decoration_hover, true),
            placeholder: laid(c.placeholder, by_palette),
        },
        Recompute::WhereAnInputIsLaid,
    );
    // The palette's border is every line drawn in `defaults.border.color`.
    if let Some(p) = palette {
        c.window_border = p.border;
        c.tab_frame = p.border;
        c.tooltip_frame = p.border;
        c.title_bar_frame = p.border;
        c.title_bar_inactive_frame = p.border;
        if accent.is_none() {
            c.link_pressed = p.link_shade(c.link_pressed);
        }
    }
}

/// The palette `p` laid over the settings in `c` (spec §8, "The KDE part",
/// *Palette*): the Window, View, Tooltip and Header sets' backgrounds, their
/// one text colour, the Window and the View set's muted text (so the
/// placeholder too), the selection's pair, DecorationFocus and
/// DecorationHover from `accent`, the link of the View set (a palette has no
/// colour of a visited link, so none is stated) and the four status
/// colours of the Window set, `error` the negative the close button is lit
/// from too; `[WM]` from the Header set and the text, as Plasma writes it
/// for a scheme that states none; the border, every line drawn in
/// `defaults.border.color`; the caret its own slot. The Button set is
/// `surface_bg` with the text, and the View and the Window set's alternate
/// backgrounds their background mixed [`PALETTE_ALTERNATE_MIX`] towards the
/// text (S §3.3, backlog 5727 c).
fn lay_palette_over(c: &mut SchemeColors, p: &Palette) {
    c.window_background = p.window_bg;
    c.view_background = p.view_bg;
    c.tooltip_background = p.tooltip_bg;
    c.toolbar_background = p.header_bg;
    c.title_bar_background = p.header_bg;
    c.title_bar_inactive_background = p.header_bg;
    c.window_foreground = p.foreground;
    c.view_foreground = p.foreground;
    c.tooltip_foreground = p.foreground;
    c.title_bar_foreground = Some(p.foreground);
    c.title_bar_inactive_foreground = p.foreground;
    c.title_text_invalid = [false; 2];
    c.invalid_title_ink = [None; 2];
    c.title_bar_unread = [false; 2];
    c.title_text_unread = [false; 2];
    c.header_background_unread = [false; 2];
    c.header_foreground_unread = [false; 2];
    c.view_foreground_unread = false;
    c.window_foreground_muted = p.foreground_muted;
    c.view_foreground_muted = Some(p.foreground_muted);
    c.placeholder = p.foreground_muted;
    c.selection_background = p.selection_bg;
    c.selection_foreground = p.selection_fg;
    c.header_foreground = p.foreground;
    c.accent = p.accent;
    c.decoration_hover = p.accent;
    c.button_decoration_hover = p.accent;
    c.window_decoration_focus = p.accent;
    c.window_decoration_hover = p.accent;
    c.link = p.link;
    c.link_visited = None;
    c.error = p.error;
    c.close_negative = Some(p.error);
    c.warning = p.warning;
    c.success = p.success;
    c.info = p.info;
    c.caret = Some(p.caret);
    c.button_background = p.surface_bg;
    c.button_foreground = p.foreground;
    c.list_alternate_row = mix(p.view_bg, p.foreground, PALETTE_ALTERNATE_MIX);
    c.window_alternate = mix(p.window_bg, p.foreground, PALETTE_ALTERNATE_MIX);
    // KWin's `[WM]` title text under a palette was not read (K1143, K1191 read the system's
    // keys): the title bars stay `[WM]`'s, their text unstated
    c.wm_title_foregrounds = c.wm_title_foregrounds.map(|_| [None, None]);
}

/// The explicit accent `accent` laid over the settings in `c` (spec §8, "The
/// KDE part", *Explicit accent*): the six settings Plasma's `applyScheme()`
/// writes from it ([`kde_accent`], the Active group, no tint, no
/// accent-coloured title bar, over each set's background in force), the
/// information colour among them the Window set's as the status colours are,
/// each held in 8 bits as kdeglobals holds it; with them the decorations it
/// writes into the Window and the Button set, which the segment's, the
/// tag's and the switch's lines read.
fn lay_accent_over(c: &mut SchemeColors, accent: Color) {
    let set = |background: Color| AccentSetInput {
        active: AccentKeys {
            background_normal: rgba(background),
            ..AccentKeys::default()
        },
        has_group: true,
        ..AccentSetInput::default()
    };
    let input = KdeAccentInput {
        sets: AccentSets {
            window: set(c.window_background),
            view: set(c.view_background),
            button: set(c.button_background),
            ..AccentSets::default()
        },
        accent: rgba(accent),
        tint_factor: None,
        titlebar_is_accent_colored: false,
    };
    let written = |set, key| eight_bit(kde_accent(&input, set, key, AccentGroup::Active));
    c.accent = written(AccentSet::View, AccentKey::DecorationFocus);
    c.decoration_hover = written(AccentSet::View, AccentKey::DecorationHover);
    c.info = written(AccentSet::Window, AccentKey::ForegroundActive);
    c.link = written(AccentSet::View, AccentKey::ForegroundLink);
    c.selection_background = written(AccentSet::Selection, AccentKey::BackgroundNormal);
    c.selection_foreground = written(AccentSet::Selection, AccentKey::ForegroundNormal);
    c.window_decoration_focus = written(AccentSet::Window, AccentKey::DecorationFocus);
    c.window_decoration_hover = written(AccentSet::Window, AccentKey::DecorationHover);
    c.button_decoration_hover = written(AccentSet::Button, AccentKey::DecorationHover);
}

/// The colours of the scheme file `file` with the accent `accent` laid in as
/// Plasma's `applyScheme()` lays it (kde-more.md K156 to K158;
/// colorsapplicator.cpp `applyScheme` at plasma-workspace v6.8.4): each colour
/// the file states or the accent writes is the entry Plasma writes into
/// kdeglobals ([`kde_accent_written`]), with the file's `TintFactor` and
/// accent-coloured title bar, in 8 bits as kdeglobals holds it; where KWin
/// takes the title bars from `[WM]`, they are the ones Plasma writes there
/// ([`kde_accent_wm`]). Of the `[Inactive]` subgroups the colours hold only
/// the inactive title bar, and its `TintFactor` tint is laid only where the
/// title bar takes the accent.
pub(crate) fn kde_scheme_under_accent(file: &KdeSchemeFile, accent: Color) -> OsColors {
    use AccentKey as K;
    use AccentSet as S;
    let c = &file.colors;
    let surfaces = c.surfaces.clone().unwrap_or_default();
    let selection = c.selection.unwrap_or_default();
    let [negative, neutral, positive, active_text] = c.status.unwrap_or_default();
    let bg = |surface: Option<SurfaceColors>| surface.and_then(|s| s.background);
    let fg = |surface: Option<SurfaceColors>| surface.and_then(|s| s.foreground);
    let muted = |surface: Option<SurfaceColors>| surface.and_then(|s| s.foreground_muted);
    let has_header = !c.kde_title_bars_from_wm;
    let header = if has_header { surfaces.header } else { None };
    let file_values: [(S, K, Option<Color>); 27] = [
        (S::Window, K::BackgroundNormal, bg(surfaces.window)),
        (S::Window, K::ForegroundNormal, fg(surfaces.window)),
        (S::Window, K::ForegroundInactive, muted(surfaces.window)),
        (
            S::Window,
            K::BackgroundAlternate,
            c.kde_window_alternate_background,
        ),
        (S::Window, K::DecorationFocus, c.kde_window_decoration_focus),
        (S::Window, K::DecorationHover, c.kde_window_decoration_hover),
        (S::View, K::BackgroundNormal, bg(surfaces.view)),
        (S::View, K::ForegroundNormal, fg(surfaces.view)),
        (S::View, K::ForegroundInactive, muted(surfaces.view)),
        (S::View, K::BackgroundAlternate, c.alternate_row_background),
        (S::View, K::ForegroundLink, c.link),
        (S::View, K::ForegroundVisited, c.link_visited),
        (S::Window, K::ForegroundNegative, negative),
        (S::Window, K::ForegroundNeutral, neutral),
        (S::Window, K::ForegroundPositive, positive),
        (S::Window, K::ForegroundActive, active_text),
        (S::View, K::DecorationFocus, c.kde_decoration_focus),
        (S::View, K::DecorationHover, c.kde_decoration_hover),
        (S::Button, K::BackgroundNormal, bg(surfaces.button)),
        (S::Button, K::ForegroundNormal, fg(surfaces.button)),
        (S::Button, K::DecorationHover, c.kde_button_decoration_hover),
        (S::Selection, K::BackgroundNormal, selection.background),
        (S::Selection, K::ForegroundNormal, selection.foreground),
        (S::Tooltip, K::BackgroundNormal, bg(surfaces.tooltip)),
        (S::Tooltip, K::ForegroundNormal, fg(surfaces.tooltip)),
        (S::Header, K::BackgroundNormal, bg(header)),
        (S::Header, K::ForegroundNormal, fg(header)),
    ];
    let mut sets = AccentSets::<AccentSetInput>::default();
    for set in [
        S::Window,
        S::View,
        S::Button,
        S::Selection,
        S::Tooltip,
        S::Complementary,
    ] {
        set_unset(&mut sets, set, true);
    }
    set_unset(&mut sets, S::Header, has_header);
    for (set, key, value) in file_values {
        if let Some(value) = value {
            let input = sets.get_mut(set);
            *input.active.get_mut(key) = rgba(value);
            *input.active_unset.get_mut(key) = false;
        }
    }
    // With `TintFactor`, Plasma tints the file's own `[Colors:Header][Inactive]`; where the file
    // has none, KColorScheme reads the tinted active Header colours, which the title bar holds
    // then (kde-more.md K157; colorsapplicator.cpp `applyScheme` at plasma-workspace v6.8.4).
    if has_header && file.tint_factor.is_some() {
        let inactive = surfaces.title_bar_inactive.unwrap_or_default();
        let input = sets.get_mut(S::Header);
        for (key, value) in [
            (K::BackgroundNormal, inactive.background),
            (K::ForegroundNormal, inactive.foreground),
        ] {
            if let Some(value) = value {
                *input.inactive.get_mut(key) = rgba(value);
                *input.inactive_unset.get_mut(key) = false;
                input.has_inactive_group = true;
            }
        }
    }
    let input = KdeAccentInput {
        sets,
        accent: rgba(accent),
        tint_factor: file.tint_factor,
        titlebar_is_accent_colored: file.titlebar_is_accent_colored,
    };
    let written = |set, key, group, file: Option<Color>| {
        kde_accent_written(&input, set, key, group)
            .map(eight_bit)
            .or(file)
    };
    let active = |set, key, file| written(set, key, AccentGroup::Active, file);
    let surface = |set, file: Option<SurfaceColors>| {
        let file = file.unwrap_or_default();
        stated_surface(SurfaceColors {
            background: active(set, K::BackgroundNormal, file.background),
            foreground: active(set, K::ForegroundNormal, file.foreground),
            foreground_muted: if matches!(set, S::Window | S::View) {
                active(set, K::ForegroundInactive, file.foreground_muted)
            } else {
                file.foreground_muted
            },
            ..file
        })
    };
    let title_bars = if has_header {
        let pair = |group, file: Option<SurfaceColors>| {
            let file = file.unwrap_or_default();
            stated_surface(SurfaceColors {
                background: written(S::Header, K::BackgroundNormal, group, file.background),
                foreground: written(S::Header, K::ForegroundNormal, group, file.foreground),
                ..file
            })
        };
        (
            pair(AccentGroup::Active, surfaces.title_bar),
            pair(AccentGroup::Inactive, surfaces.title_bar_inactive),
        )
    } else {
        let [active_bg, active_fg, inactive_bg, inactive_fg] =
            kde_accent_wm(&input).map(|value| value.map(eight_bit));
        let pair =
            |background: Option<Color>, foreground: Option<Color>, file: Option<SurfaceColors>| {
                let file = file.unwrap_or_default();
                stated_surface(SurfaceColors {
                    background: background.or(file.background),
                    foreground: foreground.or(file.foreground),
                    ..file
                })
            };
        (
            pair(active_bg, active_fg, surfaces.title_bar),
            pair(inactive_bg, inactive_fg, surfaces.title_bar_inactive),
        )
    };
    // A title bar colour the file leaves unknown (none, or four numbers kept with their alpha) stays
    // so where the accent writes no other colour over it
    let file_bars = (surfaces.title_bar, surfaces.title_bar_inactive);
    let written_over = |unread: [bool; 2], of: fn(SurfaceColors) -> Option<Color>| {
        let [active_unread, inactive_unread] = unread;
        [
            active_unread && title_bars.0.and_then(of) == file_bars.0.and_then(of),
            inactive_unread && title_bars.1.and_then(of) == file_bars.1.and_then(of),
        ]
    };
    let view = |key, file| active(S::View, key, file);
    let status = [
        active(S::Window, K::ForegroundNegative, negative),
        active(S::Window, K::ForegroundNeutral, neutral),
        active(S::Window, K::ForegroundPositive, positive),
        active(S::Window, K::ForegroundActive, active_text),
    ];
    let written_header = if has_header {
        surface(S::Header, surfaces.header)
    } else {
        surfaces.header
    };
    // A Header colour the file leaves unknown to the client stays so where the accent writes no
    // other colour over it, as the title bars'; the inactive one, which is the inactive title bar's
    // where the file has the Header group, likewise
    let header_written_over = |unread: bool, of: fn(SurfaceColors) -> Option<Color>| {
        unread && written_header.and_then(of) == header.and_then(of)
    };
    let inactive_written_over = |unread: bool, of: fn(SurfaceColors) -> Option<Color>| {
        let [_, inactive] = written_over([false, unread], of);
        unread && (!has_header || inactive)
    };
    let [header_bg_unread, header_fg_unread] = c.kde_header_unread;
    let surfaces = OsSurfaceOverrides {
        window: surface(S::Window, surfaces.window),
        view: surface(S::View, surfaces.view),
        header: written_header,
        tooltip: surface(S::Tooltip, surfaces.tooltip),
        button: surface(S::Button, surfaces.button),
        title_bar: title_bars.0,
        title_bar_inactive: title_bars.1,
        ..surfaces
    };
    let selection = OsSelectionColors {
        background: active(S::Selection, K::BackgroundNormal, selection.background),
        foreground: active(S::Selection, K::ForegroundNormal, selection.foreground),
        ..selection
    };
    OsColors {
        surfaces: (surfaces != OsSurfaceOverrides::default()).then_some(surfaces),
        selection: (selection != OsSelectionColors::default()).then_some(selection),
        link: view(K::ForegroundLink, c.link),
        link_visited: view(K::ForegroundVisited, c.link_visited),
        status: status.iter().any(Option::is_some).then_some(status),
        alternate_row_background: view(K::BackgroundAlternate, c.alternate_row_background),
        kde_decoration_focus: view(K::DecorationFocus, c.kde_decoration_focus),
        kde_decoration_hover: view(K::DecorationHover, c.kde_decoration_hover),
        kde_button_decoration_hover: active(
            S::Button,
            K::DecorationHover,
            c.kde_button_decoration_hover,
        ),
        kde_window_alternate_background: active(
            S::Window,
            K::BackgroundAlternate,
            c.kde_window_alternate_background,
        ),
        kde_window_decoration_focus: active(
            S::Window,
            K::DecorationFocus,
            c.kde_window_decoration_focus,
        ),
        kde_window_decoration_hover: active(
            S::Window,
            K::DecorationHover,
            c.kde_window_decoration_hover,
        ),
        kde_title_bar_unread: written_over(c.kde_title_bar_unread, |bar| bar.background),
        kde_title_text_unread: written_over(c.kde_title_text_unread, |bar| bar.foreground),
        kde_header_unread: [
            header_written_over(header_bg_unread, |set| set.background),
            header_written_over(header_fg_unread, |set| set.foreground),
        ],
        kde_header_inactive_background_unread: inactive_written_over(
            c.kde_header_inactive_background_unread,
            |bar| bar.background,
        ),
        kde_header_inactive_foreground_unread: inactive_written_over(
            c.kde_header_inactive_foreground_unread,
            |bar| bar.foreground,
        ),
        ..c.clone()
    }
}

/// `set` in `sets` with every key unset, its group there where `has_group`.
fn set_unset(sets: &mut AccentSets<AccentSetInput>, set: AccentSet, has_group: bool) {
    let input = sets.get_mut(set);
    input.has_group = has_group;
    for key in AccentKey::ALL {
        *input.active_unset.get_mut(key) = true;
        *input.inactive_unset.get_mut(key) = true;
    }
}

/// `surface`, or `None` where it states no colour.
fn stated_surface(surface: SurfaceColors) -> Option<SurfaceColors> {
    (surface != SurfaceColors::default()).then_some(surface)
}

/// The `[ColorEffects:Inactive]` group `effects` laid over the close
/// button's negative in `c`, active window and inactive alike, where KWin
/// takes the title bars from the Window or the Header set: through
/// KColorScheme's Inactive group as the inactive title's text, against the
/// inactive title bar's background as read (kde-more.md K1190, measured,
/// probe Q66, light and dark, with and without `[Colors:Window][Inactive]`;
/// K1207 to K1209, probe Q69, light and dark, the Header groups: the
/// colours KWin lights the button in within 1 in one channel of K1165's and
/// K1166's rule from it). Without that subgroup the Header group's own key
/// goes through the effects against the Header group's background, the
/// inactive title bar's then (K1213 to K1215, probe Q71, light and dark);
/// where the Header group lacks the key there, the Window set's negative the
/// reader gives, 218,68,83 where Window lacks it too, goes through the
/// effects the same way, over the Header group's background (K1233, probe
/// Q73, light and dark). Where `[Colors:Header][Inactive]` lacks the key
/// the Window set's negative the reader gives stands in and goes through the
/// effects the same way, against the subgroup's background (K1209). Where
/// the title bars are `[WM]`'s KWin takes the negative as written (K1191).
fn lay_close_negative_effects_over(
    c: &mut SchemeColors,
    effects: &KdeStateEffects,
    title_bar_from_wm: bool,
) {
    if title_bar_from_wm {
        return;
    }
    let ground = rgba(c.title_bar_inactive_background);
    c.close_negative = c.close_negative.map(|n| {
        eight_bit(kde_effects(
            rgba(n),
            ground,
            KdeGroup::Inactive,
            KdeRoleKind::Foreground,
            effects,
        ))
    });
}

/// The `[ColorEffects:Inactive]` group `effects` laid over the settings in
/// `c` for a background window (S §3.2): each set's colours through
/// KColorScheme's Inactive group ([`kde_effects`]), its backgrounds as
/// backgrounds, its text as text, its decorations as decorations, the text
/// and decorations against the set's background as read, before the
/// background itself changes; the inactive title bar too, which KWin reads as
/// the Header or the Window set in the inactive state, but not where
/// `title_bar_from_wm`, `[WM]`'s legacy colours, which it takes as written
/// (decorationpalette.cpp `DecorationPalette::color` at kwin v6.8.4); then
/// every derived colour from the settings in force, but three
/// kinds, as KDE builds them (kcolorscheme.cpp `initFromConfig` at
/// kcolorscheme v6.33.0): the colours of the Disabled group stay those of
/// the scheme as read, which the Disabled group is built from; the
/// decoration's outlines mix with the View set's text before any effect
/// (breezedecoration.cpp `Decoration::recalculateBorders` at breeze v6.8.4);
/// and where the selection changes colour, the unfocused selection is the
/// Window set as read tinted by the Selection background as read, then
/// taken through the effects, its text against the tinted background. A
/// palette's `border` (`palette_border`), which states the five lines a
/// derivation would mix from the window's colours, passes through the
/// effects as a decoration of the Window set and is not derived again (S
/// §3.2); where `title_bar_from_wm`, both title bars' frames keep their
/// value as laid, palette or not.
fn lay_inactive_effects_over(
    c: &mut SchemeColors,
    effects: &KdeStateEffects,
    title_bar_from_wm: bool,
    palette_border: Option<Color>,
) {
    let raw = *c;
    let (background, foreground, decoration) = (
        KdeRoleKind::Background,
        KdeRoleKind::Foreground,
        KdeRoleKind::Decoration,
    );
    let inactive = |own: Color, set_bg: Color, kind| {
        eight_bit(kde_effects(
            rgba(own),
            rgba(set_bg),
            KdeGroup::Inactive,
            kind,
            effects,
        ))
    };
    let window = c.window_background;
    let view = c.view_background;
    let button = c.button_background;
    let selection = c.selection_background;
    let tooltip = c.tooltip_background;
    let header = c.toolbar_background;
    let title = c.title_bar_inactive_background;
    for (slot, set_bg, kind) in [
        (&mut c.window_background, window, background),
        (&mut c.window_alternate, window, background),
        (&mut c.window_foreground, window, foreground),
        (&mut c.window_foreground_muted, window, foreground),
        (&mut c.window_decoration_focus, window, decoration),
        (&mut c.window_decoration_hover, window, decoration),
        (&mut c.view_background, view, background),
        (&mut c.list_alternate_row, view, background),
        (&mut c.view_foreground, view, foreground),
        (&mut c.placeholder, view, foreground),
        (&mut c.link, view, foreground),
        (&mut c.error, window, foreground),
        (&mut c.warning, window, foreground),
        (&mut c.success, window, foreground),
        (&mut c.info, window, foreground),
        (&mut c.accent, view, decoration),
        (&mut c.decoration_hover, view, decoration),
        (&mut c.button_background, button, background),
        (&mut c.button_foreground, button, foreground),
        (&mut c.button_decoration_hover, button, decoration),
        (&mut c.selection_background, selection, background),
        (&mut c.selection_foreground, selection, foreground),
        (&mut c.tooltip_background, tooltip, background),
        (&mut c.tooltip_foreground, tooltip, foreground),
        (&mut c.toolbar_background, header, background),
        (&mut c.header_foreground, header, foreground),
        (&mut c.title_bar_inactive_background, title, background),
        (&mut c.title_bar_inactive_foreground, title, foreground),
    ] {
        *slot = inactive(*slot, set_bg, kind);
    }
    for slot in [&mut c.view_foreground_muted, &mut c.link_visited] {
        *slot = slot.map(|own| inactive(own, view, foreground));
    }
    if title_bar_from_wm {
        c.title_bar_inactive_background = raw.title_bar_inactive_background;
        c.title_bar_inactive_foreground = raw.title_bar_inactive_foreground;
    }
    let in_force = Settings {
        palette_text: Laid {
            value: Some(raw.view_foreground),
            laid: true,
        },
        ..Settings::in_force(c)
    };
    derive_enabled(c, &in_force, Recompute::WhereEveryInputIsLaid);
    if let Some(border) = palette_border {
        let border = inactive(border, window, decoration);
        for slot in [
            &mut c.window_border,
            &mut c.tab_frame,
            &mut c.tooltip_frame,
            &mut c.title_bar_frame,
            &mut c.title_bar_inactive_frame,
        ] {
            *slot = border;
        }
    }
    if title_bar_from_wm {
        c.title_bar_frame = raw.title_bar_frame;
        c.title_bar_inactive_frame = raw.title_bar_inactive_frame;
    }
    // the inactive Selection before the effects: the Window set tinted where the selection
    // changes colour, else the Selection as read
    let change = raw.change_selection_color;
    let own = if change {
        raw.window_background
    } else {
        raw.selection_background
    };
    let tinted = kde_selection_inactive(
        rgba(own),
        rgba(own),
        rgba(raw.selection_background),
        background,
        change,
    );
    let highlight = kde_effects(tinted, tinted, KdeGroup::Inactive, background, effects);
    c.selection_unfocused_background = eight_bit(highlight);
    // kde-more.md K307, K317: the row's hover and the checked box's fills from both colours as Qt
    // holds them (16 bits); the pressed Button `darker(110)` of the Button so held, in 8 bits.
    // Where the selection does not change colour, the same path, not measured.
    c.list_selected_unfocused_hover = unfocused_selected_hover_q(highlight);
    c.list_row_unfocused_hover = raster_fill(highlight, BLEND_VALUE);
    c.list_row_unfocused_hover_frame = raster_fill(highlight, LIST_HOVER_OUTLINE_ALPHA);
    let button = kde_effects(
        rgba(raw.button_background),
        rgba(raw.button_background),
        KdeGroup::Inactive,
        background,
        effects,
    );
    let [r, g, b, a] = qt_darker_stored(held(button), CHECK_PRESSED_DARKER);
    c.checkbox_checked_inactive = checked_fill_q(button, highlight);
    c.checkbox_checked_pressed_inactive =
        checked_fill_q(rgba(Color::from_srgb8(r, g, b, a)), highlight);
    if change {
        c.selection_unfocused_foreground = eight_bit(kde_effects(
            rgba(raw.window_foreground),
            tinted,
            KdeGroup::Inactive,
            foreground,
            effects,
        ));
    }
}

/// `[org.kde.kdecoration2] BorderSize` where unset (kde.md R9:
/// `Helper::shouldDrawToolsArea`, breezehelper.cpp at breeze v6.8.4).
const DECORATION_BORDER_SIZE_DEFAULT: &str = "Normal";

/// Whether Breeze draws the tools area under `system`'s window border size
/// (kde.md R9): `Helper::shouldDrawToolsArea` reads `[org.kde.kdecoration2]`
/// `BorderSizeAuto`, default true, and `BorderSize`, default `Normal`, and
/// draws it unless the first is false and the second is neither `None` nor
/// `NoSides`, compared as written (breezehelper.cpp at breeze v6.8.4).
fn tools_area_drawn(system: &SystemOverrides) -> bool {
    let auto = system.kde_decoration_border_size_auto.unwrap_or(true);
    let size = system
        .kde_decoration_border_size
        .as_deref()
        .unwrap_or(DECORATION_BORDER_SIZE_DEFAULT);
    auto || size == "None" || size == "NoSides"
}

/// A setting a derived colour reads: its value in force where known, and
/// whether the layer being laid states it; by default unknown and not laid.
#[derive(Clone, Copy, Default)]
struct Laid {
    value: Option<Color>,
    laid: bool,
}

impl Laid {
    /// `value`, stated by the layer where given.
    fn stated(value: Option<Color>) -> Self {
        Laid {
            value,
            laid: value.is_some(),
        }
    }
}

/// The settings the derived colours read, as [`derive()`] takes them.
#[derive(Default)]
struct Settings {
    window_bg: Laid,
    window_fg: Laid,
    window_fg_muted: Laid,
    window_alternate: Laid,
    window_focus: Laid,
    view_bg: Laid,
    view_fg: Laid,
    view_alternate: Laid,
    button_bg: Laid,
    button_fg: Laid,
    highlight: Laid,
    highlight_fg: Laid,
    focus: Laid,
    hover: Laid,
    header_bg: Laid,
    header_fg: Laid,
    tooltip_bg: Laid,
    tooltip_fg: Laid,
    title_bg: Laid,
    title_inactive_bg: Laid,
    /// The text of KWin's decoration palette, the View set's of the Active
    /// group, before any inactive effect.
    palette_text: Laid,
    link: Laid,
    /// DecorationHover of the Window and the Button set.
    window_hover: Laid,
    button_hover: Laid,
    /// The View set's ForegroundInactive.
    placeholder: Laid,
}

impl Settings {
    /// Every setting in force in `c`, each laid.
    fn in_force(c: &SchemeColors) -> Self {
        let laid = |value: Color| Laid {
            value: Some(value),
            laid: true,
        };
        Settings {
            window_bg: laid(c.window_background),
            window_fg: laid(c.window_foreground),
            window_fg_muted: laid(c.window_foreground_muted),
            window_alternate: laid(c.window_alternate),
            window_focus: laid(c.window_decoration_focus),
            view_bg: laid(c.view_background),
            view_fg: laid(c.view_foreground),
            view_alternate: laid(c.list_alternate_row),
            button_bg: laid(c.button_background),
            button_fg: laid(c.button_foreground),
            highlight: laid(c.selection_background),
            highlight_fg: laid(c.selection_foreground),
            focus: laid(c.accent),
            hover: laid(c.decoration_hover),
            header_bg: laid(c.toolbar_background),
            header_fg: laid(c.header_foreground),
            tooltip_bg: laid(c.tooltip_background),
            tooltip_fg: laid(c.tooltip_foreground),
            title_bg: laid(
                c.wm_frames
                    .map_or(c.title_bar_background, |[active, _]| active),
            ),
            title_inactive_bg: laid(
                c.wm_frames
                    .map_or(c.title_bar_inactive_background, |[_, inactive]| inactive),
            ),
            palette_text: laid(c.view_foreground),
            link: laid(c.link),
            window_hover: laid(c.window_decoration_hover),
            button_hover: laid(c.button_decoration_hover),
            placeholder: laid(c.placeholder),
        }
    }
}

/// Where a layer derives a colour again: the system's colours only where
/// they state every setting it reads (spec §8, *Derived values*), layer 3
/// where it replaced at least one of them, from the settings in force (spec
/// §8, *Palette*, *Derived values*).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Recompute {
    WhereEveryInputIsLaid,
    WhereAnInputIsLaid,
}

impl Recompute {
    /// The values of `inputs` where the derivation that reads them runs.
    fn given<const N: usize>(self, inputs: [Laid; N]) -> Option<[Color; N]> {
        let runs = match self {
            Recompute::WhereEveryInputIsLaid => inputs.iter().all(|input| input.laid),
            Recompute::WhereAnInputIsLaid => inputs.iter().any(|input| input.laid),
        };
        if !runs {
            return None;
        }
        let mut values = [Color::default(); N];
        for (value, input) in values.iter_mut().zip(inputs) {
            *value = input.value?;
        }
        Some(values)
    }
}

/// The colours 0.7.2's KDE reader derives and those S §3.2 derives, each
/// derived from the settings `s` with the same kernel and arguments where
/// `rule` runs it, else kept; the scalars are `c`'s.
fn derive(c: &mut SchemeColors, s: &Settings, rule: Recompute) {
    derive_enabled(c, s, rule);
    derive_disabled_group(c, s, rule);
}

/// The colours [`derive()`] derives but those of the Disabled group.
fn derive_enabled(c: &mut SchemeColors, s: &Settings, rule: Recompute) {
    let (frame_contrast, contrast) = (c.frame_contrast, c.contrast);
    let (background, foreground) = (KdeRoleKind::Background, KdeRoleKind::Foreground);
    let change = c.change_selection_color;
    // The Inactive Highlight as Qt holds it (16 bits): kde-more.md K307 and K317 derive from it,
    // not from the 8-bit `selection_unfocused_background`.
    let highlight_q = |w: Color, hl: Color| {
        if change {
            inactive_selection_q(w, w, hl, background, true)
        } else {
            inactive_selection_q(hl, hl, hl, background, false)
        }
    };
    let (inactive_highlight, unfocused_foreground) = if change {
        (
            rule.given([s.window_bg, s.highlight])
                .map(|[w, hl]| highlight_q(w, hl)),
            rule.given([s.window_fg])
                .map(|[w]| inactive_selection(w, w, w, foreground, true)),
        )
    } else {
        (
            rule.given([s.highlight]).map(|[hl]| highlight_q(hl, hl)),
            rule.given([s.highlight_fg])
                .map(|[fg]| inactive_selection(fg, fg, fg, foreground, false)),
        )
    };
    replace(
        &mut c.focus_ring,
        rule.given([s.highlight]).map(|[hl]| focus_ring_of(hl)),
    );
    replace(
        &mut c.selection_unfocused_background,
        inactive_highlight.map(eight_bit),
    );
    replace(&mut c.selection_unfocused_foreground, unfocused_foreground);
    replace(
        &mut c.list_selected_unfocused_hover,
        inactive_highlight.map(unfocused_selected_hover_q),
    );
    replace(
        &mut c.list_row_unfocused_hover,
        inactive_highlight.map(|hl| raster_fill(hl, BLEND_VALUE)),
    );
    replace(
        &mut c.list_row_unfocused_hover_frame,
        inactive_highlight.map(|hl| raster_fill(hl, LIST_HOVER_OUTLINE_ALPHA)),
    );
    // the fills read the Button too: they run where it or an input of the Highlight is laid
    let checked = if change {
        rule.given([s.button_bg, s.window_bg, s.highlight])
            .map(|[bg, w, hl]| (bg, highlight_q(w, hl)))
    } else {
        rule.given([s.button_bg, s.highlight])
            .map(|[bg, hl]| (bg, highlight_q(hl, hl)))
    };
    if let Some((bg, highlight)) = checked {
        c.checkbox_checked_inactive = checked_fill_q(rgba(bg), highlight);
        c.checkbox_checked_pressed_inactive =
            checked_fill_q(rgba(darker(bg, CHECK_PRESSED_DARKER)), highlight);
    }
    replace(
        &mut c.button_checked,
        rule.given([s.button_bg, s.button_fg])
            .map(|[bg, fg]| mix(bg, fg, CHECKED_BUTTON_MIX)),
    );
    replace(
        &mut c.button_pressed,
        rule.given([s.button_bg, s.highlight])
            .map(|[bg, hl]| mix(bg, hl, PRESSED_BUTTON_MIX)),
    );
    replace(
        &mut c.button_default,
        rule.given([s.button_bg, s.highlight])
            .map(|[bg, hl]| mix(bg, hl, DEFAULT_BUTTON_MIX)),
    );
    replace(
        &mut c.button_default_frame,
        rule.given([s.button_bg, s.button_fg, s.highlight])
            .map(|[bg, fg, hl]| {
                eight_bit(kcu_mix_of_mix(
                    rgba(hl),
                    rgba(bg),
                    rgba(fg),
                    frame_contrast,
                    DEFAULT_BUTTON_FRAME_MIX,
                ))
            }),
    );
    replace(
        &mut c.button_frame,
        rule.given([s.button_bg, s.button_fg])
            .map(|[bg, fg]| mix(bg, fg, frame_contrast)),
    );
    // kde-more.md K37: Breeze paints the Highlight at Blend_Value on the Button through Qt's 8-bit
    // premultiplied raster, as `kcu_overlay` computes it.
    replace(
        &mut c.checkbox_checked,
        rule.given([s.button_bg, s.highlight])
            .map(|[bg, hl]| overlay(bg, hl, BLEND_VALUE)),
    );
    replace(
        &mut c.checkbox_frame,
        rule.given([s.window_bg, s.window_fg])
            .map(|[bg, fg]| mix(bg, fg, frame_contrast)),
    );
    for (slot, role) in [
        (&mut c.list_grid, KdeShadeRole::Mid),
        (&mut c.window_light, KdeShadeRole::Light),
        (&mut c.window_dark, KdeShadeRole::Dark),
    ] {
        replace(
            slot,
            rule.given([s.window_bg])
                .map(|[bg]| eight_bit(kde_shade(rgba(bg), role, contrast as f32))),
        );
    }
    replace(
        &mut c.list_row_hover,
        rule.given([s.highlight])
            .map(|[hl]| raster_fill(rgba(hl), BLEND_VALUE)),
    );
    replace(
        &mut c.list_row_hover_frame,
        rule.given([s.highlight])
            .map(|[hl]| raster_fill(rgba(hl), LIST_HOVER_OUTLINE_ALPHA)),
    );
    replace(
        &mut c.list_header_hover,
        rule.given([s.button_bg, s.hover])
            .map(|[bg, hv]| mix(bg, hv, HEADER_SECTION_MIX)),
    );
    replace(
        &mut c.list_header_pressed,
        rule.given([s.button_bg, s.focus])
            .map(|[bg, fc]| mix(bg, fc, HEADER_SECTION_MIX)),
    );
    replace(
        &mut c.list_header_separator,
        rule.given([s.window_fg])
            .map(|[fg]| raster_fill(rgba(fg), frame_contrast as f32)),
    );
    replace(
        &mut c.scrollbar_thumb_hover,
        rule.given([s.window_bg, s.hover])
            .map(|[bg, hv]| overlay(bg, hv, SCROLLBAR_HANDLE_ALPHA)),
    );
    replace(
        &mut c.scrollbar_thumb_hover_bar_out,
        rule.given([s.window_bg, s.hover])
            .map(|[bg, hv]| overlay(bg, hv, scrollbar_focused_handle_alpha())),
    );
    replace(
        &mut c.scrollbar_thumb,
        rule.given([s.window_bg, s.window_fg])
            .map(|[bg, fg]| overlay(bg, fg, SCROLLBAR_IDLE_HANDLE_ALPHA)),
    );
    // Unstated under the system's colours where they do not state both.
    let bar_hover = rule
        .given([s.window_bg, s.window_fg])
        .map(|[bg, fg]| bar_hover_handle(bg, fg));
    if bar_hover.is_some() || rule == Recompute::WhereEveryInputIsLaid {
        c.scrollbar_thumb_bar_hover = bar_hover;
    }
    // Unstated under the system's colours where they do not state both, so that a system's focus
    // colour is never paired with Breeze's window colour.
    let focused = rule.given([s.window_bg, s.focus]);
    if focused.is_some() || rule == Recompute::WhereEveryInputIsLaid {
        c.scrollbar_thumb_focused =
            focused.map(|[bg, fc]| overlay(bg, fc, scrollbar_focused_handle_alpha()));
        c.scrollbar_thumb_focused_bar_hover =
            focused.map(|[bg, fc]| overlay(bg, fc, SCROLLBAR_HANDLE_ALPHA));
    }
    replace(
        &mut c.progress_fill,
        rule.given([s.window_bg, s.highlight])
            .map(|[bg, hl]| overlay(bg, hl, PROGRESS_FILL_ALPHA)),
    );
    replace(
        &mut c.tab_hover,
        rule.given([s.hover])
            .map(|[hv]| raster_fill(rgba(hv), TAB_HOVER_ALPHA)),
    );
    replace(
        &mut c.toolbar_border,
        rule.given([s.header_bg, s.header_fg])
            .map(|[bg, fg]| mix(bg, fg, frame_contrast)),
    );
    replace(
        &mut c.toolbar_button_pressed,
        rule.given([s.highlight])
            .map(|[hl]| raster_fill(rgba(hl), BLEND_VALUE)),
    );
    replace(
        &mut c.toolbar_button_checked,
        rule.given([s.button_fg])
            .map(|[fg]| raster_fill(rgba(fg), FLAT_CHECKED_ALPHA)),
    );
    replace(
        &mut c.menu_background,
        rule.given([s.window_bg, s.view_bg])
            .map(|[window, base]| mix(window, base, MENU_PANEL_MIX)),
    );
    replace(
        &mut c.menu_hover,
        rule.given([s.focus])
            .map(|[fc]| raster_fill(rgba(fc), BLEND_VALUE)),
    );
    replace(
        &mut c.menu_hover_frame,
        rule.given([s.focus, s.window_fg])
            .map(|[fc, fg]| mix(fc, fg, MENU_HOVER_OUTLINE_MIX)),
    );
    replace(
        &mut c.popover_border,
        rule.given([s.window_bg, s.window_fg])
            .and_then(|[bg, fg]| interpolate(bg, fg, frame_contrast)),
    );
    replace(
        &mut c.card_border,
        rule.given([s.view_bg, s.view_fg])
            .and_then(|[bg, fg]| interpolate(bg, fg, frame_contrast)),
    );
    replace(
        &mut c.switch_frame,
        rule.given([s.button_bg, s.button_fg])
            .and_then(|[bg, fg]| interpolate(bg, fg, frame_contrast)),
    );
    replace(
        &mut c.switch_off,
        rule.given([s.button_bg, s.button_fg]).map(|[bg, fg]| {
            let [r, g, b, a] = qt_tint(fg.to_srgb8(), bg.to_srgb8(), SWITCH_OFF_TINT_ALPHA);
            Color::from_srgb8(r, g, b, a)
        }),
    );
    replace(
        &mut c.switch_on,
        rule.given([s.button_bg, s.button_fg, s.highlight])
            .map(|[bg, fg, hl]| {
                let off = tint_stored(fg.to_srgb8(), bg.to_srgb8(), SWITCH_OFF_TINT_ALPHA);
                switch_on_track(off, held(rgba(hl)))
            }),
    );
    derive_s_3_2(c, s, rule);
}

/// The colours S §3.2 derives from the user's scheme, each by the function
/// its constant's citation states, from the settings `s` where `rule` runs
/// it, else kept; those of the Disabled group [`derive_disabled_group`]
/// derives.
fn derive_s_3_2(c: &mut SchemeColors, s: &Settings, rule: Recompute) {
    let frame_contrast = c.frame_contrast;
    // kde.md D1, U1, D30, R6, R7: frameOutlineColor() and the selected tab's line.
    let window_line = rule
        .given([s.window_bg, s.window_fg])
        .map(|[bg, fg]| mix(bg, fg, frame_contrast));
    replace(&mut c.window_border, window_line);
    replace(&mut c.tab_frame, window_line);
    // kde.md B6: mix(ToolTipBase, ToolTipText, frameIntensityBias()), the frame contrast.
    replace(
        &mut c.tooltip_frame,
        rule.given([s.tooltip_bg, s.tooltip_fg])
            .map(|[bg, fg]| mix(bg, fg, frame_contrast)),
    );
    // kde.md B16: the decoration's outline, active and inactive, its `ColorRole::Frame` mixed with
    // `window()->palette().text()`, the View set's text of the Active group, in both states
    // (breezedecoration.cpp `Decoration::recalculateBorders` at breeze v6.8.4): the title bar's
    // colour, or where the title bars are `[WM]`'s, `[WM] frame` and `inactiveFrame`
    // ([`SchemeColors::wm_frames`]; decorationpalette.cpp at kwin v6.8.4).
    replace(
        &mut c.title_bar_frame,
        rule.given([s.title_bg, s.palette_text])
            .map(|[bg, fg]| mix(bg, fg, frame_contrast)),
    );
    replace(
        &mut c.title_bar_inactive_frame,
        rule.given([s.title_inactive_bg, s.palette_text])
            .map(|[bg, fg]| mix(bg, fg, frame_contrast)),
    );
    // kde.md D17, B1: WindowText at 0.2 × 0.7 overlaid on Window.
    replace(
        &mut c.groove,
        rule.given([s.window_bg, s.window_fg])
            .map(|[bg, fg]| overlay(bg, fg, GROOVE_ALPHA)),
    );
    // kde.md R6: Window.darker(120), Window, WindowText.
    replace(
        &mut c.tab_background,
        rule.given([s.window_bg]).map(|[bg]| darker(bg, TAB_DARKER)),
    );
    replace(
        &mut c.tab_selected_background,
        rule.given([s.window_bg]).map(|[bg]| bg),
    );
    replace(&mut c.tab_text, rule.given([s.window_fg]).map(|[fg]| fg));
    // kde.md D11: Qt.darker(link).
    replace(
        &mut c.link_pressed,
        rule.given([s.link])
            .map(|[link]| darker(link, LINK_PRESSED_DARKER)),
    );
    // kde-more.md K43, K44, kde.md D9, U23: arrowColor(), mix(text, background, arrowShade).
    replace(
        &mut c.arrow,
        rule.given([s.window_bg, s.window_fg])
            .map(|[bg, fg]| mix(fg, bg, ARROW_SHADE)),
    );
    replace(
        &mut c.combo_arrow,
        rule.given([s.button_bg, s.button_fg])
            .map(|[bg, fg]| mix(fg, bg, ARROW_SHADE)),
    );
    replace(
        &mut c.spin_arrow,
        rule.given([s.view_bg, s.view_fg])
            .map(|[bg, fg]| mix(fg, bg, ARROW_SHADE)),
    );
    // kde-more.md K1307: mix(Base, Text, 0.25).
    replace(
        &mut c.tree_line,
        rule.given([s.view_bg, s.view_fg])
            .map(|[bg, fg]| mix(bg, fg, TREE_LINE_SHADE)),
    );
    // kde.md U21, R7: a sidebar's hovered row, Highlight at 0.3 as Qt's raster lays it, outlined
    // at 0.8.
    replace(
        &mut c.sidebar_hover,
        rule.given([s.highlight])
            .map(|[hl]| raster_fill(rgba(hl), BLEND_VALUE)),
    );
    replace(
        &mut c.sidebar_hover_frame,
        rule.given([s.highlight])
            .map(|[hl]| raster_fill(rgba(hl), LIST_HOVER_OUTLINE_ALPHA)),
    );
    // kde-more.md K14: Qt.darker(the View background at 0.6, 1.1), as Qt's raster lays it.
    replace(
        &mut c.card_shade,
        rule.given([s.view_bg])
            .map(|[bg]| card_shade_of(held(rgba(bg)))),
    );
    // S §3.2: Button.darker(110), radioCheckSunkenDarkeningFactor.
    replace(
        &mut c.checkbox_pressed,
        rule.given([s.button_bg])
            .map(|[bg]| darker(bg, CHECK_PRESSED_DARKER)),
    );
    // kde-more.md K165: checked, partial or a checked radio, that fill under the Highlight at
    // Blend_Value, as `checkbox_checked` lays it.
    replace(
        &mut c.checkbox_checked_pressed,
        rule.given([s.button_bg, s.highlight])
            .map(|[bg, hl]| overlay(darker(bg, CHECK_PRESSED_DARKER), hl, BLEND_VALUE)),
    );
}

/// The colours of KColorScheme's Disabled group S §3.2 derives, from the
/// settings `s` where `rule` runs it, else kept, through `c`'s
/// `disabled_effects` in Qt's 16 bits ([`disabled_q`]) where a colour is
/// mixed or overlaid further.
fn derive_disabled_group(c: &mut SchemeColors, s: &Settings, rule: Recompute) {
    let frame_contrast = c.frame_contrast;
    let fx = c.disabled_effects;
    let (background, foreground) = (KdeRoleKind::Background, KdeRoleKind::Foreground);
    // kde.md D2, D3, U2, U16: the groove on the Disabled Window and WindowText.
    replace(
        &mut c.groove_disabled,
        rule.given([s.window_bg, s.window_fg]).map(|[bg, fg]| {
            let [r, g, b, _] = disabled_q(fg, bg, foreground, &fx);
            eight_bit(kcu_overlay(
                disabled_q(bg, bg, background, &fx),
                [r, g, b, GROOVE_ALPHA],
            ))
        }),
    );
    // kde.md R3, U12: Disabled WindowText.
    let disabled_text = rule
        .given([s.window_bg, s.window_fg])
        .map(|[bg, fg]| disabled(fg, bg, foreground, &fx));
    replace(&mut c.disabled_text, disabled_text);
    replace(&mut c.checkbox_disabled_foreground, disabled_text);
    // kde.md R5, U10: Disabled Button and ButtonText.
    replace(
        &mut c.button_disabled_background,
        rule.given([s.button_bg])
            .map(|[bg]| disabled(bg, bg, background, &fx)),
    );
    replace(
        &mut c.button_disabled_foreground,
        rule.given([s.button_bg, s.button_fg])
            .map(|[bg, fg]| disabled(fg, bg, foreground, &fx)),
    );
    // kde.md B13, B15, R5: the button's outline and the switch's line from the Disabled group.
    replace(
        &mut c.button_disabled_frame,
        rule.given([s.button_bg, s.button_fg]).map(|[bg, fg]| {
            eight_bit(kcu_mix_qreal(
                disabled_q(bg, bg, background, &fx),
                disabled_q(fg, bg, foreground, &fx),
                frame_contrast,
            ))
        }),
    );
    replace(
        &mut c.switch_disabled_frame,
        rule.given([s.button_bg, s.button_fg]).and_then(|[bg, fg]| {
            kirigami_lerp(
                disabled_q(bg, bg, background, &fx),
                disabled_q(fg, bg, foreground, &fx),
                frame_contrast,
            )
            .map(eight_bit)
        }),
    );
    // kde.md R5, U13: Disabled Base and Text.
    replace(
        &mut c.view_disabled_background,
        rule.given([s.view_bg])
            .map(|[bg]| disabled(bg, bg, background, &fx)),
    );
    replace(
        &mut c.view_disabled_foreground,
        rule.given([s.view_bg, s.view_fg])
            .map(|[bg, fg]| disabled(fg, bg, foreground, &fx)),
    );
    // kde.md B14, kde-more.md K129: frameOutlineColor() from the Disabled group, in 16 bits.
    replace(
        &mut c.disabled_frame,
        rule.given([s.window_bg, s.window_fg]).map(|[bg, fg]| {
            eight_bit(kcu_mix_qreal(
                disabled_q(bg, bg, background, &fx),
                disabled_q(fg, bg, foreground, &fx),
                frame_contrast,
            ))
        }),
    );
    // The Disabled Highlight: the Disabled Selection set reads the Window set
    // (kcolorscheme.cpp:317-320 at kcolorscheme 27066d4), so Disabled Window's background, in
    // 16 bits.
    let highlight_q = |window: Color| disabled_q(window, window, background, &fx);
    replace(
        &mut c.disabled_highlight,
        rule.given([s.window_bg])
            .map(|[window]| eight_bit(highlight_q(window))),
    );
    // kde-more.md K219, K275: a disabled row's hover box, the Disabled Highlight at Blend_Value as
    // Qt's raster lays it.
    replace(
        &mut c.list_row_disabled_hover,
        rule.given([s.window_bg])
            .map(|[window]| raster_fill(highlight_q(window), BLEND_VALUE)),
    );
    replace(
        &mut c.list_row_disabled_hover_frame,
        rule.given([s.window_bg])
            .map(|[window]| raster_fill(highlight_q(window), LIST_HOVER_OUTLINE_ALPHA)),
    );
    // kde-more.md K223: a disabled checked tag and a disabled progress bar's line, the Disabled
    // Highlight at their alphas as Qt's raster lays it.
    let [tag_fill_alpha, tag_line_alpha] = TAG_CHECKED_ALPHA;
    replace(
        &mut c.tag_disabled_checked,
        rule.given([s.window_bg])
            .map(|[window]| raster_fill(highlight_q(window), tag_fill_alpha)),
    );
    replace(
        &mut c.tag_disabled_checked_frame,
        rule.given([s.window_bg])
            .map(|[window]| raster_fill(highlight_q(window), tag_line_alpha)),
    );
    // Also where the system states no Window but a frameContrast other than the one the
    // constant is laid at: on Breeze's Window, as the line followed the system's frameContrast
    // before core round 26.
    let progress_window = rule
        .given([s.window_bg])
        .map(|[window]| window)
        .or_else(|| (frame_contrast != FRAME_CONTRAST_DEFAULT).then_some(c.window_background));
    replace(
        &mut c.progress_disabled_frame,
        progress_window.map(|window| raster_fill(highlight_q(window), frame_contrast as f32)),
    );
    // A disabled flat default button's fill, a disabled checked flat or tool button's fill and a
    // disabled list header's line beyond its sections: the Disabled Highlight and ButtonText as Qt
    // holds them, in 16 bits, at their alphas as Qt's raster lays them (kde-more.md K223, K227).
    replace(
        &mut c.flat_default_disabled,
        rule.given([s.window_bg])
            .map(|[window]| raster_fill(highlight_q(window), FLAT_DEFAULT_ALPHA)),
    );
    let button_text_q = |[bg, fg]: [Color; 2]| disabled_q(fg, bg, foreground, &fx);
    replace(
        &mut c.flat_checked_disabled,
        rule.given([s.button_bg, s.button_fg])
            .map(|pair| raster_fill(button_text_q(pair), FLAT_CHECKED_ALPHA)),
    );
    replace(
        &mut c.list_header_rest_disabled_line,
        rule.given([s.button_bg, s.button_fg])
            .map(|pair| raster_fill(button_text_q(pair), LIST_HEADER_REST_LINE_ALPHA)),
    );
    // kde.md R5: `checked_background` on the Disabled Button under the Disabled Highlight;
    // kde-more.md K37 (measured #eceded / #24272b): both in Qt's 16 bits, painted through its 8-bit
    // premultiplied raster.
    replace(
        &mut c.checkbox_disabled_checked,
        rule.given([s.window_bg, s.button_bg]).map(|[window, bg]| {
            let [r, g, b, _] = highlight_q(window);
            eight_bit(kcu_overlay(
                disabled_q(bg, bg, background, &fx),
                [r, g, b, BLEND_VALUE],
            ))
        }),
    );
    // kde.md R5, D6: the switch's tracks on the Disabled Button set, `Qt.tint` of the
    // `QColor`s Kirigami.Theme gives the QML, the Disabled group's in Qt's 16 bits
    // (SwitchIndicator.qml `blendBackgroundWithTextColorWithRatio` at qqc2-desktop-style
    // v6.31.0).
    let disabled_off = |bg: Color, fg: Color| {
        tint_stored_wide(
            held(disabled_q(fg, bg, foreground, &fx)),
            held(disabled_q(bg, bg, background, &fx)),
            SWITCH_OFF_TINT_ALPHA,
        )
    };
    replace(
        &mut c.switch_disabled_off,
        rule.given([s.button_bg, s.button_fg]).map(|[bg, fg]| {
            let [r, g, b, a] = disabled_off(bg, fg).map(to_8bit);
            Color::from_srgb8(r, g, b, a)
        }),
    );
    replace(
        &mut c.switch_disabled_on,
        rule.given([s.button_bg, s.button_fg, s.window_bg])
            .map(|[bg, fg, window]| {
                switch_on_track(disabled_off(bg, fg), held(highlight_q(window)))
            }),
    );
    // kde.md R5: the tools area's Disabled WindowText, the Header set's.
    replace(
        &mut c.toolbar_button_disabled_foreground,
        rule.given([s.header_bg, s.header_fg])
            .map(|[bg, fg]| disabled(fg, bg, foreground, &fx)),
    );
    // kde-more.md K239: the Header set's separatorColor() from the Disabled group.
    replace(
        &mut c.toolbar_separator_disabled,
        rule.given([s.header_bg, s.header_fg]).map(|[bg, fg]| {
            eight_bit(kcu_mix_qreal(
                disabled_q(bg, bg, background, &fx),
                disabled_q(fg, bg, foreground, &fx),
                frame_contrast,
            ))
        }),
    );
    replace(
        &mut c.arrow_disabled,
        rule.given([s.window_bg, s.window_fg])
            .map(|[bg, fg]| eight_bit(kde_disabled_mix(rgba(fg), rgba(bg), &fx, ARROW_SHADE))),
    );
    replace(
        &mut c.combo_arrow_disabled,
        rule.given([s.button_bg, s.button_fg])
            .map(|[bg, fg]| eight_bit(kde_disabled_mix(rgba(fg), rgba(bg), &fx, ARROW_SHADE))),
    );
    replace(
        &mut c.spin_arrow_disabled,
        rule.given([s.view_bg, s.view_fg])
            .map(|[bg, fg]| eight_bit(kde_disabled_mix(rgba(fg), rgba(bg), &fx, ARROW_SHADE))),
    );
    // kde-more.md K1307: the same mix of the Disabled group's two.
    replace(
        &mut c.tree_line_disabled,
        rule.given([s.view_bg, s.view_fg]).map(|[bg, fg]| {
            eight_bit(kcu_mix_qreal(
                disabled_q(bg, bg, background, &fx),
                disabled_q(fg, bg, foreground, &fx),
                TREE_LINE_SHADE,
            ))
        }),
    );
    // kde-more.md K222: a disabled view's alternate rows and its scroll bar's handle, and a
    // disabled group box.
    replace(
        &mut c.list_alternate_row_disabled,
        rule.given([s.view_bg, s.view_alternate])
            .map(|[bg, alternate]| disabled(alternate, bg, background, &fx)),
    );
    replace(
        &mut c.list_selected_disabled_hover,
        rule.given([s.window_bg]).map(|[window]| {
            let highlight = held(highlight_q(window));
            let [r, g, b, a] = qt_lighter_stored(highlight, LIST_SELECTED_HOVER_LIGHTER);
            Color::from_srgb8(r, g, b, a)
        }),
    );
    // kde-more.md K222, K226: KColorScheme's MidShade of the Disabled Window.
    let contrast = c.contrast as f32;
    replace(
        &mut c.list_grid_disabled,
        rule.given([s.window_bg]).map(|[window]| {
            let window = disabled_q(window, window, background, &fx);
            eight_bit(kde_shade(window, KdeShadeRole::Mid, contrast))
        }),
    );
    // kde-more.md K236: Breeze lightens the selected row's fill, here the Disabled Base.
    replace(
        &mut c.refused_day_hover,
        rule.given([s.view_bg]).map(|[view]| {
            let base = held(disabled_q(view, view, background, &fx));
            let [r, g, b, a] = qt_lighter_stored(base, LIST_SELECTED_HOVER_LIGHTER);
            Color::from_srgb8(r, g, b, a)
        }),
    );
    let disabled_handle = |alpha: f32| {
        rule.given([s.window_bg, s.window_fg]).map(|[bg, fg]| {
            let [r, g, b, _] = disabled_q(fg, bg, foreground, &fx);
            eight_bit(kcu_overlay(
                disabled_q(bg, bg, background, &fx),
                [r, g, b, alpha],
            ))
        })
    };
    replace(
        &mut c.scrollbar_thumb_disabled,
        disabled_handle(SCROLLBAR_IDLE_HANDLE_ALPHA),
    );
    replace(
        &mut c.scrollbar_thumb_disabled_bar_hover,
        disabled_handle(SCROLLBAR_BAR_HOVER_HANDLE_ALPHA),
    );
    replace(
        &mut c.tab_disabled,
        rule.given([s.window_bg]).map(|[window]| {
            let window = held(disabled_q(window, window, background, &fx));
            let [r, g, b, a] = qt_darker_stored(window, TAB_DARKER);
            Color::from_srgb8(r, g, b, a)
        }),
    );
    replace(
        &mut c.group_box_disabled,
        rule.given([s.window_bg, s.view_bg]).map(|[window, base]| {
            eight_bit(kcu_mix_qreal(
                disabled_q(window, window, background, &fx),
                disabled_q(base, base, background, &fx),
                MENU_PANEL_MIX,
            ))
        }),
    );
    // kde-more.md K223: the push button's default and checked mixes, as the enabled button's, on
    // the Disabled group.
    replace(
        &mut c.button_disabled_default,
        rule.given([s.button_bg, s.window_bg]).map(|[bg, window]| {
            eight_bit(kcu_mix_qreal(
                disabled_q(bg, bg, background, &fx),
                highlight_q(window),
                DEFAULT_BUTTON_MIX,
            ))
        }),
    );
    replace(
        &mut c.button_disabled_default_frame,
        rule.given([s.button_bg, s.button_fg, s.window_bg])
            .map(|[bg, fg, window]| {
                eight_bit(kcu_mix_of_mix(
                    highlight_q(window),
                    disabled_q(bg, bg, background, &fx),
                    disabled_q(fg, bg, foreground, &fx),
                    frame_contrast,
                    DEFAULT_BUTTON_FRAME_MIX,
                ))
            }),
    );
    replace(
        &mut c.button_disabled_checked,
        rule.given([s.button_bg, s.button_fg]).map(|[bg, fg]| {
            eight_bit(kcu_mix_qreal(
                disabled_q(bg, bg, background, &fx),
                disabled_q(fg, bg, foreground, &fx),
                CHECKED_BUTTON_MIX,
            ))
        }),
    );
    // kde-more.md K223: a set's own colours under the effects, each on the set's background.
    for (slot, set_bg, own, kind) in [
        (
            &mut c.button_decoration_hover_disabled,
            s.button_bg,
            s.button_hover,
            KdeRoleKind::Decoration,
        ),
        (
            &mut c.window_decoration_hover_disabled,
            s.window_bg,
            s.window_hover,
            KdeRoleKind::Decoration,
        ),
        (
            &mut c.decoration_hover_disabled,
            s.view_bg,
            s.hover,
            KdeRoleKind::Decoration,
        ),
        (
            &mut c.placeholder_disabled,
            s.view_bg,
            s.placeholder,
            foreground,
        ),
    ] {
        replace(
            slot,
            rule.given([set_bg, own])
                .map(|[bg, own]| disabled(own, bg, kind, &fx)),
        );
    }
    replace(
        &mut c.progress_fill_disabled,
        rule.given([s.window_bg]).map(|[window]| {
            let [r, g, b, _] = highlight_q(window);
            eight_bit(kcu_overlay(
                disabled_q(window, window, background, &fx),
                [r, g, b, PROGRESS_FILL_ALPHA],
            ))
        }),
    );
    replace(
        &mut c.card_border_disabled,
        rule.given([s.view_bg, s.view_fg]).and_then(|[bg, fg]| {
            kirigami_lerp(
                disabled_q(bg, bg, background, &fx),
                disabled_q(fg, bg, foreground, &fx),
                frame_contrast,
            )
            .map(eight_bit)
        }),
    );
    replace(
        &mut c.card_shade_disabled,
        rule.given([s.view_bg])
            .map(|[bg]| card_shade_of(held(disabled_q(bg, bg, background, &fx)))),
    );
    // kde-more.md K32: a disabled segment, every colour the Window set's from the Disabled group.
    replace(
        &mut c.segment_disabled_selected,
        rule.given([s.window_bg, s.window_alternate])
            .map(|[bg, alternate]| disabled(alternate, bg, background, &fx)),
    );
    replace(
        &mut c.segment_disabled_frame,
        rule.given([s.window_bg, s.window_fg]).and_then(|[bg, fg]| {
            kirigami_lerp(
                disabled_q(bg, bg, background, &fx),
                disabled_q(fg, bg, foreground, &fx),
                frame_contrast,
            )
            .map(eight_bit)
        }),
    );
    replace(
        &mut c.segment_disabled_selected_frame,
        rule.given([s.window_bg, s.window_focus])
            .map(|[bg, focus]| disabled(focus, bg, KdeRoleKind::Decoration, &fx)),
    );
    replace(
        &mut c.segment_disabled_foreground,
        rule.given([s.window_bg, s.window_fg_muted])
            .map(|[bg, muted]| disabled(muted, bg, foreground, &fx)),
    );
}

/// Kirigami's `ColorUtils::linearInterpolation(one, two, balance)` in 8 bits
/// ([`kirigami_lerp`]); `None` only for Qt's invalid colour, which no
/// colour of 8-bit channels and no balance clamped to `0.0..=1.0` gives.
fn interpolate(one: Color, two: Color, balance: f64) -> Option<Color> {
    kirigami_lerp(rgba(one), rgba(two), balance).map(eight_bit)
}

/// qqc2-desktop-style's switch on track: `Qt.alpha(highlight, 0.5)` laid
/// over the off track `off`, Qt's 16-bit channels ([`tint_stored`]), both at
/// the precision `QColor` stores them (`highlight` as [`held`] gives it), in
/// exact arithmetic, rounded once to 8 bits (SwitchIndicator.qml:53-63 at
/// v6.31.0; docs/platform-facts.md §2.21; 0.7.2's `switch_on_track`,
/// `src/kde/colors.rs`).
fn switch_on_track(off: [u16; 4], highlight: [u16; 4]) -> Color {
    // `QColor::setAlphaF`'s `qRound(alpha · 65535)` in single precision.
    let alpha = (SWITCH_ON_ALPHA * f32::from(u16::MAX) + 0.5) as u16;
    let (alpha, inverse) = (f64::from(alpha), f64::from(u16::MAX.saturating_sub(alpha)));
    let max = f64::from(u16::MAX);
    // 255 × (h × alpha + o × inverse) is an integer below 2^41, exact in an
    // f64, so dividing by 65535² rounds only once; the result is at most 255.
    let channel = |h: u16, o: u16| {
        let numerator = (f64::from(h) * alpha + f64::from(o) * inverse) * 255.0;
        (numerator / (max * max)).round() as u8
    };
    let [hr, hg, hb, _] = highlight;
    let [or, og, ob, _] = off;
    Color::from_srgb8(channel(hr, or), channel(hg, og), channel(hb, ob), u8::MAX)
}

/// Breeze's handle of a view without the focus with the pointer on the bar
/// but off the handle, over the window `window` with the window text `text`:
/// the idle handle's overlay at the factor 1 ([`SCROLLBAR_BAR_HOVER_HANDLE_ALPHA`];
/// platform-facts.md (§2.8)).
fn bar_hover_handle(window: Color, text: Color) -> Color {
    overlay(window, text, SCROLLBAR_BAR_HOVER_HANDLE_ALPHA)
}

/// `value` in `slot` where given.
fn replace(slot: &mut Color, value: Option<Color>) {
    if let Some(value) = value {
        *slot = value;
    }
}

/// `c` as the kernels take a colour, `[r, g, b, a]`.
pub(crate) fn rgba(c: Color) -> [f32; 4] {
    [c.r, c.g, c.b, c.a]
}

/// A kernel's colour held in 8 bits, as 0.7.2's reader holds every colour it
/// derives (`Rgba::from_f32`: each channel clamped, times 255, rounded).
pub(crate) fn eight_bit([r, g, b, a]: [f32; 4]) -> Color {
    let [r, g, b, a] = Color::new(r, g, b, a).to_srgb8();
    Color::from_srgb8(r, g, b, a)
}

/// A kernel's colour as `QColor` holds it, its 16-bit channels: each channel
/// as read, the held value over 65535, times 65535 and rounded.
fn held(c: [f32; 4]) -> [u16; 4] {
    c.map(|x| (x.clamp(0.0, 1.0) * f32::from(u16::MAX)).round() as u16)
}

/// `KColorUtils::mix(a, b, bias)` in 8 bits.
fn mix(a: Color, b: Color, bias: f64) -> Color {
    eight_bit(kcu_mix_qreal(rgba(a), rgba(b), bias))
}

/// `c` at `alpha`, held in 8 bits.
fn translucent(c: Color, alpha: f32) -> Color {
    eight_bit(rgba(c.with_alpha(alpha)))
}

/// The colour `c` (as Qt holds it, 16 bits) at `alpha` as Qt's raster lays
/// it source-over: its 8-bit premultiplied source as a straight colour,
/// unrounded ([`raster_source`]), which a source-over composite over an
/// opaque ground, rounded once, lays as Qt's pixel at every ground but the 24
/// pairs of an alpha and a ground [`raster_source`] names, where it is one
/// step above: of the alphas the preset states, 26 of 255 at the ground 152
/// and 32 at 251; a system's `frameContrast` may be any alpha. An alpha above
/// 1 is opaque, as [`translucent`] holds it.
fn raster_fill([r, g, b, _]: [f32; 4], alpha: f32) -> Color {
    let alpha = if alpha > 1.0 { 1.0 } else { alpha };
    let [r, g, b, a] = raster_source([r, g, b, alpha]);
    Color::new(r, g, b, a)
}

/// Kirigami's card's second shadow over the background Qt holds as `held`:
/// `Qt.darker(…, 1.1)` of it in Qt's 16 bits at [`CARD_SHADE_ALPHA`], as Qt's
/// raster lays it ([`raster_fill`]; kde-more.md K14, K223).
fn card_shade_of(held: [u16; 4]) -> Color {
    let [r, g, b, _] = qt_darker_held(held, CARD_SHADE_DARKER)
        .map(|channel| f32::from(channel) / f32::from(u16::MAX));
    raster_fill([r, g, b, 1.0], CARD_SHADE_ALPHA)
}

/// `QColor::lighter(factor)` of `c` held in 8 bits ([`qt_lighter`]).
fn lighter(c: Color, factor: i32) -> Color {
    let [r, g, b, a] = qt_lighter(c.to_srgb8(), factor);
    Color::from_srgb8(r, g, b, a)
}

/// `QColor::darker(factor)` of `c` held in 8 bits ([`qt_darker`]).
fn darker(c: Color, factor: i32) -> Color {
    let [r, g, b, a] = qt_darker(c.to_srgb8(), factor);
    Color::from_srgb8(r, g, b, a)
}

/// KColorScheme's Disabled colour of a role of `kind` whose colour is `own`
/// in a set whose background is `set_bg`, under the effects `effects`
/// ([`kde_effects`]), as Qt stores it (16 bits), unrounded.
fn disabled_q(own: Color, set_bg: Color, kind: KdeRoleKind, effects: &KdeStateEffects) -> [f32; 4] {
    kde_effects(rgba(own), rgba(set_bg), KdeGroup::Disabled, kind, effects)
}

/// [`disabled_q`] held in 8 bits.
fn disabled(own: Color, set_bg: Color, kind: KdeRoleKind, effects: &KdeStateEffects) -> Color {
    eight_bit(disabled_q(own, set_bg, kind, effects))
}

/// Breeze's keyboard focus band in the selection colour `highlight`: that
/// colour at [`BLEND_VALUE`] (breezestyle.cpp:6776-6779, breezemetrics.h:176
/// at breeze f0b1d75; docs/platform-facts.md §2.1.5), as Qt's raster lays it
/// ([`raster_fill`]; kde-more.md K139).
fn focus_ring_of(highlight: Color) -> Color {
    raster_fill(rgba(highlight), BLEND_VALUE)
}

/// `top` painted source-over on the opaque `bottom`, in 8 bits.
fn over(top: Color, bottom: Color) -> Color {
    eight_bit(rgba(top.composite_over(bottom)))
}

/// `KColorUtils::overlayColors(under, paint)` of `paint` given the alpha
/// `alpha`, in 8 bits.
fn overlay(under: Color, paint: Color, alpha: f32) -> Color {
    eight_bit(kcu_overlay(rgba(under), rgba(paint.with_alpha(alpha))))
}

/// KColorScheme's inactive Selection colour of a role of `kind`, before any
/// inactive effect ([`kde_selection_inactive`]), held in 8 bits. The kernel
/// reads, on its branch, the role's own colour `own` where `change` is
/// false; else `window`, and for a background role `selection_background`
/// too; a colour the branch does not read is handed a read one in its place
/// (0.7.2's `inactive_selection`).
fn inactive_selection(
    own: Color,
    window: Color,
    selection_background: Color,
    kind: KdeRoleKind,
    change: bool,
) -> Color {
    eight_bit(inactive_selection_q(
        own,
        window,
        selection_background,
        kind,
        change,
    ))
}

/// [`inactive_selection`] as Qt stores it (16 bits), unrounded.
fn inactive_selection_q(
    own: Color,
    window: Color,
    selection_background: Color,
    kind: KdeRoleKind,
    change: bool,
) -> [f32; 4] {
    kde_selection_inactive(
        rgba(own),
        rgba(window),
        rgba(selection_background),
        kind,
        change,
    )
}

/// A checked box's fill in a background window (kde-more.md K317): the
/// Inactive Highlight `highlight`, as Qt holds it (16 bits, unrounded), at
/// [`BLEND_VALUE`] over the Button `button` (as Qt holds it too), as
/// `checkbox_disabled_checked` lays the Disabled Highlight: through Qt's
/// 8-bit premultiplied raster ([`kcu_overlay`]), held in 8 bits.
fn checked_fill_q(button: [f32; 4], [r, g, b, _]: [f32; 4]) -> Color {
    eight_bit(kcu_overlay(button, [r, g, b, BLEND_VALUE]))
}

/// A selected row's highlight under the pointer in a view without the focus
/// (kde-more.md K307): the Inactive Highlight `highlight`, as Qt holds it (16
/// bits), `lighter(110)` in Qt's 16 bits, held in 8 bits.
fn unfocused_selected_hover_q(highlight: [f32; 4]) -> Color {
    let [r, g, b, a] = qt_lighter_stored(held(highlight), LIST_SELECTED_HOVER_LIGHTER);
    Color::from_srgb8(r, g, b, a)
}

// ---------------------------------------------------------------------------
// The builder
// ---------------------------------------------------------------------------

/// The contrast levels the preset defines (spec §1, "Axis values without
/// data"): `Normal` only, as the module documentation says.
pub(crate) const CONTRAST_LEVELS: &[Contrast] = &[Contrast::Normal];

/// The theme of `kde-breeze` for `ctx.scheme`, from the preset's constants,
/// the system's settings, the active palette and the explicit accent in
/// `inputs`, where given, each layer over the one below it (spec §6,
/// resolution step 2). An accent that stores as all zeros (`#00000000`) is
/// Plasma's "accent from the colour scheme": no accent.
pub(crate) fn resolve(ctx: &ThemeContext, inputs: &ResolveInputs<'_>) -> ResolvedTheme {
    let mut scheme_colors = match ctx.scheme {
        Scheme::Light => LIGHT,
        Scheme::Dark => DARK,
    };
    scheme_colors.scrollbar_thumb_bar_hover = Some(bar_hover_handle(
        scheme_colors.window_background,
        scheme_colors.window_foreground,
    ));
    let system = inputs.system;
    let accent = inputs.accent.filter(|accent| kde_has_accent(rgba(*accent)));
    // S §3.3, backlog 5727 b: kdeglobals holds the scheme with the system's accent laid in, so an
    // explicit accent is laid into the scheme's own file where it was found, for the scheme and
    // contrast the system's colours are read for.
    let under_accent = accent.and_then(|accent| {
        system
            .filter(|s| s.colors_for(ctx.scheme, ctx.contrast).is_some())
            .and_then(|s| s.kde_scheme_file(ctx.scheme))
            .map(|file| kde_scheme_under_accent(file, accent))
    });
    let os = under_accent
        .as_ref()
        .or_else(|| system.and_then(|s| s.colors_for(ctx.scheme, ctx.contrast)));
    if let Some(os) = os {
        lay_system_over(&mut scheme_colors, os);
    }
    if let Some(system) = system {
        scheme_colors.tools_area_drawn = tools_area_drawn(system);
    }
    let palette = inputs.palette;
    // An accent the scheme's file took is laid in already, over the file's untinted View set
    // (colorsapplicator.h `accentBackground`, kde-more.md K156); laid again it would be laid over
    // the tinted one. A palette replaces the colours the file's accent went into, so under a
    // palette the accent is laid again over it, whether or not the file was found: layer 3's
    // order, the accent over the palette. Layer 3 lies under a background window's effects, as
    // KColorScheme builds the Inactive group from the colours Plasma wrote (kcolorscheme.cpp
    // `initFromConfig` at kcolorscheme v6.33.0).
    lay_layer_3_over(
        &mut scheme_colors,
        palette,
        accent.filter(|_| under_accent.is_none() || palette.is_some()),
    );
    let as_read = scheme_colors;
    if let Some(os) = os {
        let inactive = os
            .kde_effects
            .and_then(|e| e.inactive)
            .filter(|e| e.enabled);
        if let Some(effects) = inactive {
            lay_close_negative_effects_over(
                &mut scheme_colors,
                &effects,
                os.kde_title_bars_from_wm,
            );
        }
        if let Some(effects) = inactive.filter(|_| !ctx.window_active) {
            lay_inactive_effects_over(
                &mut scheme_colors,
                &effects,
                os.kde_title_bars_from_wm,
                palette.map(|p| p.border),
            );
        }
    }
    let c = &scheme_colors;
    // Layer 3 restates the accent, the focus ring and the text selection.
    let below_layer_3 = palette.is_none() && accent.is_none();
    let colors = roles(
        c,
        os.filter(|_| below_layer_3),
        system.and_then(|s| s.accent).filter(|_| below_layer_3),
        palette,
        accent.is_some(),
        ctx.window_active,
    );
    let units = font_units(system, ctx);
    let typography = typography(&colors, system, units);
    let ui_face = face_of(system.and_then(|s| s.ui_font.as_ref()), FONT_FACE, units);
    let ui_bold_face = bold_face_of(system.and_then(|s| s.ui_font.as_ref()), &ui_face);
    let widget_font = |os: Option<&OsFont>| laid_over(&typography.body, &ui_face, os, units);
    // KDE states no policy of its own for reduced motion: `Reduced` runs as `Full`.
    let motion = KdeMotion {
        motion: motion(ctx.motion, system.and_then(|s| s.animation_scale)),
        breeze_ms: breeze_ms(system),
        breeze_steps: breeze_steps(system),
    };
    let menu_font = widget_font(system.and_then(|s| s.menu_font.as_ref()));
    let menu_bold_face = bold_laid_face(
        &ui_bold_face,
        system.and_then(|s| s.menu_font.as_ref()),
        units,
    );
    let toolbar_font = widget_font(system.and_then(|s| s.toolbar_font.as_ref()));
    let title_font = widget_font(system.and_then(|s| s.title_bar_font.as_ref()));
    let layout = LayoutMetrics {
        widget_gap: Some(WIDGET_GAP),
        container_margin: Some(CONTAINER_MARGIN),
        window_margin: Some(WINDOW_MARGIN),
        section_gap: Some(SECTION_GAP),
        corner_radius: CORNER_RADIUS,
        corner_radius_lg: CORNER_RADIUS_LG,
        border_width: BORDER_WIDTH,
        border_opacity: BORDER_OPACITY,
        shadow_enabled: SHADOW_ENABLED,
        // kde-more.md K91: no fade or shadow at a scrolled area's edge in Qt Widgets, qqc2 and
        // Kirigami (breezeframeshadow.cpp at breeze v6.8.4; ScrollView.qml at qqc2-desktop-style
        // v6.33.0)
        scroll_edge_fade: Some(false),
        // kde-more.md K127: an inner area at its end hands the wheel to the outer one at once
        // (qabstractslider.cpp `wheelEvent`, qabstractscrollarea.cpp `wheelEvent` at qtbase v6.12.1)
        scroll_chaining: Some(true),
        // kde-more.md K80: none with wheel or touch pad, the position is bounded (wheelhandler.cpp
        // at kirigami v6.33.0)
        overscroll: Some(false),
        cursor_size_px: system.and_then(|s| s.cursor_size_px).or(Some(CURSOR_SIZE)),
        cursor_theme: system
            .and_then(|s| s.cursor_theme.clone())
            .or_else(|| Some(Arc::from(CURSOR_THEME))),
        // kde-more.md K558, K559: Qt lays a popup at its global logical position times the scale,
        // rounded halves up, on X11 and on Wayland under KWin (probe Q13, scales 0.75 and 1.25)
        popup_placement: Some(PopupPlacement::GlobalRounded),
        // kde-more.md K705, K706: a right or left press outside an open context menu closes it and
        // is used up, reaching no widget (probe Q27, scales 1 and 1.25, both directions)
        context_menu_dismissal: Some(ContextMenuDismissal::OutsidePressConsumed),
        // kde-more.md K412, K269 (3): Kirigami's dialog in its window's overlay, the overlay the
        // window's size as the window holds it, the dialog at r((overlay − dialog) / 2) on whole
        // logical pixels, its fill from ceil(s × (x + 1)) (48 of 48 each, scales 2 to 0.5, light;
        // the place in dark at 1 and 2, K334)
        overlay_dialog_placement: Some(OverlayDialogPlacement::RoundedHalfUp),
        // kde-more.md K215, K448 (measured: the brush filled to the pen's centre line, scales 1
        // and 2 and 2 to 0.2), K389, K388, K393 to K398 (measured: below 1 Qt's thin pen, one
        // device pixel on floor(s × c) at alpha s aliased, at 0.9 to 0.2), K252, K164 (measured:
        // an aliased pen at 1, 1.25, 1.5 and 2 on the device pixels whose centre lies in the
        // half-open box (s (x0 − 1/2), s (x1 + 1/2)] × (s (Y − 1/2), s (Y + 1/2)]), K386, K508
        // (measured: an aliased rectangle's fill floor(l + 0.5) to floor(r − 0.5)), K409, K413
        // (the widget's device span below 1, fills and pens), K36, K42 (marks: square ends, the
        // mitre cut at 2): Qt's raster paint engine under Breeze
        raster_rule: Some(RasterRule::QtRaster),
    };
    // The system's icon theme with its sizes, in both schemes: KDE has one icon theme setting
    // (backlog 1671; S §3.3, which replaced the 0.8.0 spec §6 step 2's scheme-matched theme); in
    // the scheme the system was not read in, the other global theme's where it names one (K103).
    let other_scheme = system
        .filter(|s| s.scheme.is_some_and(|scheme| scheme != ctx.scheme))
        .and_then(|s| {
            Some((
                s.other_scheme_icon_theme.clone()?,
                s.other_scheme_icon_sizes,
            ))
        });
    // Where `[Icons] Theme` is written empty: the fallback's icons in their files' colours.
    let empty_theme = other_scheme.is_none()
        && system.is_some_and(|s| s.icon_theme.is_none() && s.kde_icon_theme_empty);
    let (icon_theme, icon_sizes) = other_scheme
        .or_else(|| system.and_then(|s| Some((s.icon_theme.clone()?, s.icon_sizes))))
        .unwrap_or_else(|| {
            let preset = if empty_theme {
                EMPTY_ICON_THEME_FALLBACK
            } else {
                c.icon_theme
            };
            (Arc::from(preset), None)
        });
    let icon_size = |pick: fn(&IconSizes) -> Option<f32>, preset: f32| {
        icon_sizes.as_ref().and_then(pick).unwrap_or(preset)
    };
    // S §2.1: the spinner's ring (kde.md D21, D22, U59, U60) and the text on a solid status colour
    // (kde-more.md K121): KDE states none, so the crate's defaults, unstated; the text chosen for a
    // palette's colour is stated.
    let mut unstated = Unstated::default();
    unstated.insert(RequiredValue::SpinnerStrokeWidth);
    unstated.insert(RequiredValue::SpinnerMinDiameter);
    if palette.is_none() {
        for kind in [
            StatusKind::Error,
            StatusKind::Warning,
            StatusKind::Success,
            StatusKind::Information,
        ] {
            unstated.insert(RequiredValue::StatusForeground(kind));
        }
    }
    ResolvedTheme {
        name: Arc::from(Preset::KdeBreeze.display_name()),
        preset: Preset::KdeBreeze,
        context: ctx.clone(),
        icons: IconThemeSpec {
            set: ICON_SET,
            theme: Some(icon_theme),
            // 0.7.2's `Resolved::icon_theme_explicit`: the TOML states the theme
            // (`src/model/resolved.rs`).
            theme_explicit: true,
            sizes: IconSizes::new(
                Some(icon_size(|s| s.toolbar, ICON_TOOLBAR)),
                Some(icon_size(|s| s.small, ICON_SMALL)),
                Some(icon_size(|s| s.large, ICON_LARGE)),
                Some(icon_size(|s| s.dialog, ICON_DIALOG)),
                Some(icon_size(|s| s.panel, ICON_PANEL)),
            ),
            // `icons.follows_scheme`: kde-more.md K985 (measured, probe Q44, `Theme=breeze` light
            // and dark and under a marked scheme): the KDE platform theme's icon engine draws
            // K782's pixels, in the scheme's colours (Highlight, NeutralText, NegativeText, Text);
            // K726: no line written draws the named theme's glyphs; under an empty `Theme=` Qt's
            // own loader draws the files' colours (K726, K844, K985)
            follows_scheme: Some(!empty_theme),
        },
        timings: UiTimings {
            tooltip_show_ms: Some(TOOLTIP_SHOW_MS),
            tooltip_hide_ms: Some(TOOLTIP_HIDE_MS),
            tooltip_hide_per_char: Some(TOOLTIP_HIDE_PER_CHAR),
            tooltip_reshow_ms: Some(TOOLTIP_RESHOW_MS),
            // kde-more.md K98, K931 (measured)
            tooltip_reshow_from: Some(TooltipReshowFrom::Shown),
            tooltip_reshow_delay_ms: Some(TOOLTIP_RESHOW_DELAY_MS),
            tooltip_linger_ms: Some(TOOLTIP_LINGER_MS),
            menu_linger_ms: None,
            double_click_ms: system
                .and_then(|s| s.double_click_ms)
                .or(Some(DOUBLE_CLICK_MS)),
            drag_threshold_px: system
                .and_then(|s| s.drag_threshold_px)
                .or(Some(DRAG_THRESHOLD_PX)),
            // `timings.drag_rule`: kde-more.md K544, K565, K566 (measured): |dx| + |dy| greater
            // than the distance
            drag_rule: Some(DragRule::Manhattan),
            double_click_distance_px: system
                .and_then(|s| s.double_click_distance_px)
                .or(Some(DOUBLE_CLICK_DISTANCE_PX)),
            scrollbar_auto_hide_ms: None,
            menu_hover_open_ms: Some(MENU_HOVER_OPEN_MS),
            menu_hover_close_ms: Some(MENU_HOVER_CLOSE_MS),
            key_repeat_delay_ms: None,
            // `timings.key_repeat_interval_ms`: kde-more.md K823 (measured, probe Q37): offscreen
            // `keyboardAutoRepeatRate` reads 30 a second, Qt's own rate, not the rate a KWin
            // session sends its clients, which the asset run reads (the review of round 62, S2)
            key_repeat_interval_ms: None,
            spin_repeat_delay_ms: Some(SPIN_REPEAT_DELAY_MS),
            spin_repeat_interval_ms: Some(SPIN_REPEAT_INTERVAL_MS),
            row_reveal_extra_ms: Some(ROW_REVEAL_EXTRA_MS),
            // kde-more.md K759 (probe Q34, real X input, measured): a press held 0.1 to 10 s and
            // released inside clicks once, 96 of 96 holds of a push button, a tool button and a
            // check box
            long_press_clicks: Some(true),
            tab_slide: Some(transition(TAB_SLIDE, motion.motion)),
        },
        motion_tokens: motion_tokens(
            MotionTokens {
                fast: Some(Transition {
                    duration_ms: motion.breeze_ms,
                    timing: motion.breeze_steps,
                    ..CONTROL_TRANSITION
                }),
                standard: Some(KIRIGAMI_TRANSITION),
                // kde-more.md K58: Kirigami's `veryLongDuration` 400 has no use and no curve that
                // would make it one: unstated (S §2.5).
                emphasized: None,
                spring_spatial: None,
                spring_effects: None,
                theme_change: None,
            },
            motion.motion,
        ),
        // 0.7.2's `defaults.focus_ring_*`: a ring.
        focus_ring: FocusIndicator {
            // `focus_ring.transition`, `focus_ring.exit_transition`: kde-more.md K51: the 2 px frame
            // comes and goes at once (breezestyle.cpp `drawFocusFrame` at breeze v6.8.4 uses no
            // animation engine)
            transition: Some(transition(NO_TRANSITION, motion.motion)),
            exit_transition: Some(transition(NO_TRANSITION, motion.motion)),
            returns_with_window: Some(FOCUS_RING_RETURNS),
            kept_at_press: Some(FOCUS_RING_KEPT_AT_PRESS),
            ..FocusIndicator::new(
                FocusKind::Ring,
                Stroke::uniform(FOCUS_RING_WIDTH, colors.focus_ring),
                Stroke::None,
                FOCUS_RING_OFFSET,
                None,
                Some(if FOCUS_RING_KEYBOARD_ONLY {
                    FocusTrigger::KeyboardOnly
                } else {
                    FocusTrigger::Always
                }),
            )
        },
        caret: CaretSpec {
            width: Some(CARET_WIDTH),
            blink_on_ms: system
                .and_then(|s| s.caret_blink_on_ms)
                .or(Some(CARET_BLINK_ON_MS)),
            blink_off_ms: system
                .and_then(|s| s.caret_blink_off_ms)
                .or(Some(CARET_BLINK_OFF_MS)),
            blink_timeout_ms: system.and_then(|s| s.caret_blink_timeout_ms),
            fade_ms: None,
            shape: Some(CaretShape::Bar),
            shown_in_read_only: Some(CARET_SHOWN_IN_READ_ONLY),
            // `caret.direction_mark`: kde-more.md K808 (measured, probe Q36): one cursor at every
            // position of a line of Latin and Hebrew, a flag at its top toward the text's
            // direction there
            direction_mark: Some(CaretDirectionMark::QtFlag),
        },
        elevations: Arc::from([]),
        marks: marks(),
        unstated,
        button: button(
            c,
            &as_read,
            &colors,
            &typography,
            icon_size(|s| s.small, ICON_SMALL),
            ctx.window_active,
            motion,
        ),
        checkbox: checkbox(
            c,
            &colors,
            &typography,
            ctx.direction,
            ctx.window_active,
            motion,
        ),
        radio: radio(
            c,
            &colors,
            &typography,
            ctx.direction,
            ctx.window_active,
            motion,
        ),
        scrollbar: scrollbar(c, ctx.direction, motion),
        list: list(
            c,
            &as_read,
            &colors,
            &typography,
            &ui_bold_face,
            &layout,
            icon_size(|s| s.small, ICON_SMALL),
            motion,
            ctx.direction,
        ),
        tree: tree(c, motion),
        tab: tab(
            c,
            &colors,
            &typography,
            // kde-more.md K182, K252: `QTabBar::tabSizeHint` takes `QFontMetrics::height()`
            font_height_px(&ui_face, typography.body.size_px),
            motion,
            ctx.direction,
        ),
        menu: menu(
            c,
            &as_read,
            &colors,
            &menu_font,
            // kde-more.md K184: Breeze's menu section takes the bold font's
            // `QFontMetrics::height()`, of the bold face where the reader read it
            font_height_px(&menu_bold_face, menu_font.size_px),
            &menu_bold_face,
            &layout,
            icon_size(|s| s.small, MENU_ICON_SIZE),
            ctx.direction,
            motion,
            submenu_offset(system, ctx.direction),
        ),
        menu_bar: menu_bar(c, &colors, &menu_font, ctx.window_active),
        sidebar: sidebar(
            c,
            &as_read,
            &colors,
            &typography,
            &ui_bold_face,
            &layout,
            icon_size(|s| s.small, ICON_SMALL),
            ctx.direction,
        ),
        toolbar: toolbar(
            c,
            &as_read,
            &toolbar_font,
            icon_size(|s| s.toolbar, ICON_TOOLBAR),
            motion,
            ctx.window_active,
        ),
        status_bar: status_bar(&colors, &typography, &layout, ctx.direction),
        tooltip: tooltip(c, &colors, &typography, &layout, motion),
        window: window(
            c,
            &colors,
            &title_font,
            kwin_title_bar(system, ctx),
            &layout,
            ctx.window_active,
            ctx.title_bar_direction(),
            system.and_then(|system| system.caption_layout.clone()),
            system.is_some_and(|system| system.caption_layout_unread),
        ),
        input: password_field(step_buttons(
            input(
                c,
                &colors,
                &typography,
                &layout,
                Edges::symmetric(INPUT_PADDING_VERTICAL, INPUT_PADDING_HORIZONTAL),
                Some(INPUT_MIN_HEIGHT),
                // kde-more.md K174: `QLineEdit` and `QSpinBox` lay their text at
                // `QFontMetrics::height()`, the font height
                (font_height_px(&ui_face, typography.body.size_px), None),
                Some(field_text_box_px(&ui_face, typography.body.size_px)),
                // `input.caret_typing`: kde-more.md K806 (measured, probe Q36, `QLineEdit`): solid
                // while typed in, the blink restarting at each key's release; the number field,
                // which `input` holds too, not measured (a `QSpinBox`'s editor not read); K954,
                // K955 (measured, probe Q42): a held key blinks until it repeats, a modifier's
                // press keeps the phase
                CaretTyping::SolidUntilRelease,
                // `input.field` focus: kde-more.md K948, K949 (measured, probe Q42, a `QLineEdit`):
                // the `QFocusFrame`'s band, 2 wide from 1 outside the widget to 1 inside it, its
                // inner edge rounded by 5 and its outer by 7, for a Tab or Shift+Tab focus alone;
                // the frame's line alone shows a click's focus, DecorationFocus (the field's focused
                // rule); K960, K961 (measured, probe Q43): the number field's, which `input` holds
                // too, the same ring on a `QSpinBox` and a `QDoubleSpinBox`, at 1, 1.25, 1.5 and 2
                field_focus_ring(&colors),
                motion,
            ),
            c,
            motion,
        )),
        text_area: input(
            c,
            &colors,
            &typography,
            &layout,
            Edges::symmetric(TEXT_AREA_PADDING_VERTICAL, TEXT_AREA_PADDING_HORIZONTAL),
            None,
            // kde-more.md K174: `QPlainTextEdit`'s blocks are the text line, with the leading of a
            // face that has one
            {
                let (line, gap) = text_area_line_px(&ui_face, typography.body.size_px);
                (line, Some(gap))
            },
            None,
            // `text_area.caret_typing`: kde-more.md K807 (measured, probe Q36, `QTextEdit`): a press
            // shows the caret, the blink keeps its own phase
            CaretTyping::ShownAtPress,
            // `text_area.field` focus: kde-more.md K960, K961 (measured, probe Q43, the parent's
            // render, light and dark, 1 to 2): a `QTextEdit` gets the line edit's ring, for a Tab
            // or Shift+Tab focus alone, its frame's line showing every focus, `[Colors:View]`
            // DecorationFocus (the focused rule; K162 read the widget's own grab, which does not
            // hold the `QFocusFrame`); a `QPlainTextEdit` draws no ring (K960)
            field_focus_ring(&colors),
            motion,
        ),
        link: link(c, &colors, &typography),
        slider: slider(c, &colors, motion),
        progress_bar: progress_bar(c, &typography, stripes_motion(system)),
        splitter: splitter(c),
        separator: separator(c, &layout),
        spinner: spinner(c, motion),
        popover: popover(c, &colors, &typography, &layout, motion),
        switch: switch(c, &colors, &typography, motion),
        dialog: dialog(c, &colors, &typography, motion),
        combo_box: combo_box(
            c,
            &as_read,
            &colors,
            &typography,
            &layout,
            icon_size(|s| s.small, ICON_SMALL),
            ctx.direction,
            ctx.window_active,
            motion,
        ),
        segmented_control: segmented_control(c, &colors, &typography, ctx.direction, motion),
        card: card(c, &colors),
        expander: expander(c, &colors, &typography, &layout, ctx.direction),
        group_box: group_box(c, &typography, &layout),
        message: message(c, &as_read, &typography, &layout),
        tag: tag(c, &typography, &layout),
        badge: badge(c, &as_read, palette, &typography, &layout, &ui_bold_face),
        breadcrumb: breadcrumb(c, &colors, &typography, &layout, &ui_bold_face, motion),
        // highcontrasthelper.cpp `isHighContrastColorSchemeInUse` at kwidgetsaddons v6.33.0: Qt's
        // contrast preference `Qt::ContrastPreference::HighContrast`, the crate's
        // `AccessibilityPreferences::high_contrast`, which detect.rs `accessibility_from_context`
        // sets for every contrast but `Normal`, `Contrast::Increased` included; and
        // `isDefaultColorSchemeInUse`, the application has chosen no colour scheme of its own
        // (`qApp`'s `KDE_COLOR_SCHEME_PATH` unset or empty, which kcolorschememanager.cpp
        // `activateSchemeInternal` sets where it replaces the palette): here a palette laid over
        // the system's colours, not an accent alone (design run 15, Q5)
        calendar: calendar(
            c,
            &typography,
            &layout,
            &ui_face,
            units,
            // Qt's dark red is for Breeze's grounds; a palette states its own red
            palette.map(|p| p.error).or_else(|| {
                (inputs.requested_contrast == Contrast::Normal).then_some(CALENDAR_HOLIDAY)
            }),
            motion,
        ),
        rich_text: rich_text(c, &typography, &ui_bold_face, units),
        custom_colors: BTreeMap::new(),
        custom_metrics: BTreeMap::new(),
        colors,
        typography,
        layout,
    }
}

/// Breeze's marks: the check (kde-more.md K36), the half-checked squares
/// (K37) and the arrow (K42), each in its unit square.
fn marks() -> Marks {
    let line = |points: &[[f32; 2]]| MarkShape::Lines {
        lines: Arc::from([Arc::from(points)]),
        round: false,
    };
    Marks {
        check: Some(line(&CHECK_MARK_LINE)),
        mixed: Some(MarkShape::Boxes {
            boxes: Arc::from(MIXED_MARK_BOXES),
            corner_radius: 0.0,
        }),
        arrow: Some(line(&ARROW_MARK_LINE)),
    }
}

/// The colour roles of one scheme from its colours `c`, the system's colours
/// `os` for the scheme and contrast resolved for and the system's accent
/// `system_accent`, where given. The accent is `os`'s, else `system_accent`
/// (spec §8, "Accent"); a given accent is the accent's fill and the
/// selection's background (and through it the text selection's) and, at
/// [`BLEND_VALUE`], the focus ring's colour (0.7.2's `apply_kde_accent`); the
/// widgets' other colours keep `c`'s KDE colours. A focus ring colour `os`
/// states is the ring's colour as given, and each text selection colour it
/// states replaces the text selection's. The view's and the tooltip's
/// surfaces hold their KDE colour sets' colours (`[Colors:View]`,
/// `[Colors:Tooltip]`), the view's muted foreground and the disabled text's
/// colour `[Colors:View]` ForegroundInactive where the system states it (spec
/// §8, "Disabled text"), else the preset's disabled colour.
///
/// The active palette `palette`, whose settings `c` holds already, states
/// the roles its slots name (spec §7, "The roles a palette states"): the
/// header's, the sidebar's, the card's, the dialog's and the popover's
/// backgrounds with its one text colour, the window's divider, the accent's
/// text and the four status colours' origin. The accent's text is the
/// selection's foreground under an explicit accent (`explicit_accent`), as
/// Plasma writes it (spec §8, *Explicit accent*). In an inactive window
/// (`window_active` false) the header's background is the Header set's
/// inactive one (kde-more.md K916).
fn roles(
    c: &SchemeColors,
    os: Option<&OsColors>,
    system_accent: Option<Color>,
    palette: Option<&Palette>,
    explicit_accent: bool,
    window_active: bool,
) -> ColorRoles {
    let origin = if palette.is_some() {
        RoleOrigin::Custom
    } else {
        RoleOrigin::Native
    };
    // `standalone`: kde-more.md K121: KDE's status colour is a text and line colour, drawn as
    // itself on the window and the view (InlineMessage.qml at kirigami v6.33.0; breezebutton.cpp
    // `foregroundColor` at breeze v6.8.4).
    // `foreground`: kde-more.md K121: NO SOURCE, KDE writes no text on a solid status colour, so the
    // crate's default, left unstated by `resolve` (S §2.1); on a palette's colour it is the crate's
    // choice too ([`Palette::text_on`]).
    let status = |fill, foreground| StatusColors {
        fill,
        foreground: palette.map_or(foreground, |p| p.text_on(fill, foreground)),
        standalone: Some(fill),
        origin,
    };
    let unstated = SurfaceColors::default();
    let surface = |background: fn(&Palette) -> Color| {
        palette.map_or(unstated, |p| {
            SurfaceColors::new(Some(background(p)), Some(p.foreground), None, None, None)
        })
    };
    let accent_foreground = match palette {
        Some(p) if !explicit_accent => p.accent_fg,
        _ => c.selection_foreground,
    };
    let accent = os.and_then(|os| os.accent).or(system_accent);
    let selection_background = accent.unwrap_or(c.selection_background);
    let text_selection = os.and_then(|os| os.text_selection).unwrap_or_default();
    ColorRoles {
        window: SurfaceColors::new(
            Some(c.window_background),
            Some(c.window_foreground),
            Some(c.window_foreground_muted),
            Some(c.window_border),
            palette.map(|p| p.divider),
        ),
        view: SurfaceColors::new(
            Some(c.view_background),
            Some(c.view_foreground),
            c.view_foreground_muted,
            None,
            None,
        ),
        // `colors.header.background`: kde.md D33, B16, B17: [Colors:Header] BackgroundNormal
        // #dee0e2 / #292c30, the tools area's and the title bar's (BreezeLight.colors,
        // BreezeDark.colors `[Colors:Header]` at breeze v6.8.4); kde-more.md K865 (measured,
        // probe Q38), K882 (measured, probe Q39, in an active window): the same background, the
        // text #232629 / #fcfcfc, `header_foreground`. No muted text: Kirigami's `Theme` has no
        // inactive or muted text property (K882: its `disabledTextColor` is the disabled text's);
        // in an inactive window kde-more.md K916 (measured, kwin_wayland 6.8.4 --virtual, default
        // kwinrc, scale 1, another top-level window active): the background #eff0f1 / #202326,
        // the Inactive Header one the tools area takes (kde.md B17), the text as in an active
        // window, Breeze's Inactive Header text being its active one; in an inactive window the
        // Header set's Inactive group as the client has it (`header_pair`: probe Q76's
        // `b_h_hex_raw_light`, its `analysis/client.txt`, the Inactive Header text #8c5a28, the
        // subgroup's); where the system's colours leave the Header set's background or text
        // unknown (`header_background_unread`, `header_foreground_unread`), not stated, the
        // preset's not standing in
        header: palette.map_or(header_pair(c, window_active), |p| {
            SurfaceColors::new(Some(p.header_bg), Some(p.foreground), None, None, None)
        }),
        sidebar: surface(|p| p.sidebar_bg),
        card: surface(|p| p.surface_bg),
        dialog: surface(|p| p.surface_bg),
        popover: surface(|p| p.surface_bg),
        tooltip: SurfaceColors::new(
            Some(c.tooltip_background),
            Some(c.tooltip_foreground),
            None,
            None,
            None,
        ),
        osd: unstated,
        selection: SelectionColors::new(
            selection_background,
            c.selection_foreground,
            Some(c.selection_unfocused_background),
            Some(c.selection_unfocused_foreground),
        ),
        // 0.7.2: `text_selection_background` and `text_selection_color` are the selection's
        // where unstated (`src/resolve/inheritance.rs`, `resolve_defaults_internal`). A text
        // field without the focus selects, as a view's rows do, in the Inactive colour group's
        // Highlight and HighlightedText, which `selection_unfocused_background` and
        // `selection_unfocused_foreground` hold (their citations); GNOME's unfocused text
        // selection is not its view's (docs/todo_v0.8.3_correct-values-facts/gnome.md, 1.7),
        // so no rule of the model's carries it.
        text_selection: SelectionColors::new(
            text_selection.background.unwrap_or(selection_background),
            text_selection.foreground.unwrap_or(c.selection_foreground),
            Some(
                text_selection
                    .unfocused_background
                    .unwrap_or(c.selection_unfocused_background),
            ),
            Some(
                text_selection
                    .unfocused_foreground
                    .unwrap_or(c.selection_unfocused_foreground),
            ),
        ),
        find_highlight: Some(c.find_highlight),
        scrim: Some(SCRIM),
        spelling_error: Some(SPELLING_ERROR),
        // `defaults.accent_text_color`: platform-facts.md (§2.1.3), [Colors:Selection]
        // ForegroundNormal, the selection's foreground.
        accent: AccentColors {
            fill: accent.unwrap_or(c.accent),
            foreground: accent_foreground,
            standalone: None,
        },
        focus_ring: os
            .and_then(|os| os.focus_ring)
            .unwrap_or_else(|| accent.map_or(c.focus_ring, focus_ring_of)),
        // kde.md R4: QLineEdit's cursor is drawn in the Text role, the View set's text.
        caret: c.caret.unwrap_or(c.view_foreground),
        link: c.link,
        link_visited: c.link_visited,
        // kde.md R3: the Disabled group's WindowText.
        disabled_text: c.disabled_text,
        shadow: c.shadow,
        disabled_opacity: DISABLED_OPACITY,
        error: status(c.error, RequiredValue::DEFAULT_ERROR_FOREGROUND),
        warning: status(c.warning, RequiredValue::DEFAULT_WARNING_FOREGROUND),
        success: status(c.success, RequiredValue::DEFAULT_SUCCESS_FOREGROUND),
        info: status(c.info, RequiredValue::DEFAULT_INFORMATION_FOREGROUND),
    }
}

/// How a font size becomes logical pixels: the font DPI and the text scale
/// (spec §6, resolution step 2); and how a face's metrics do.
#[derive(Clone, Copy)]
struct FontUnits {
    /// The font DPI.
    dpi: f32,
    /// The text scale, `effective.text_scale`.
    text_scale: f32,
    /// Whether Qt rounds a face's ascent and descent to whole pixels.
    whole_metrics: bool,
}

/// The font units of `system` in `ctx`: its font DPI, else [`FONT_DPI`], the
/// context's text scale, and whole metrics where the system's hint style is
/// medium or full and the display's scale is 1, as Qt hints at no other
/// scale; a scale that is not told is none (design run 15, Q2, measured:
/// `kde-measure/design-run-15/out_fcfull_x1.txt`, `out_fcmedium_x1.txt`,
/// with nothing rounded in `out_fcfull_x1.25.txt` and `out_fcfull_x2.txt`;
/// qfontconfigdatabase.cpp `defaultHintStyleFromMatch` at qtbase v6.12.1).
fn font_units(system: Option<&SystemOverrides>, ctx: &ThemeContext) -> FontUnits {
    let hinting = system
        .and_then(|s| s.text_rendering)
        .and_then(|rendering| rendering.hinting);
    FontUnits {
        dpi: system.and_then(|s| s.font_dpi).unwrap_or(FONT_DPI),
        text_scale: ctx.text_scale,
        whole_metrics: matches!(hinting, Some(FontHinting::Medium | FontHinting::Full))
            && ctx.display_scale == Some(1.0),
    }
}

/// A font size in logical pixels: converted at the font DPI, times the text
/// scale, linear on KDE (spec §6, resolution step 2), and rounded as Qt
/// rounds it where [`FONT_WHOLE_PIXELS`] (0.7.2: `src/resolve/validate.rs`,
/// the whole-pixel sizes).
fn font_px(size: FontSize, units: FontUnits) -> f32 {
    let whole_pixels: fn(f32) -> f32 = qt_whole_px;
    linear_font_px(
        size,
        units.dpi,
        units.text_scale,
        FONT_WHOLE_PIXELS.then_some(whole_pixels),
    )
}

/// `size` times `factor`, in its unit.
fn scaled(size: FontSize, factor: f32) -> FontSize {
    match size {
        FontSize::Pt(v) => FontSize::Pt(v * factor),
        FontSize::Px(v) => FontSize::Px(v * factor),
    }
}

/// The steps of a point in which Kirigami's `Heading` text is laid, a half
/// point each ([`heading_size`]): measured, K475 (probe Q2), the pixel size
/// the heading's text is laid at, px = r(4/3 × r(2 f b) / 2), 16 of 16
/// readings of levels 1 and 2; not read from Kirigami's source.
// `text_scale.dialog_title.size`, `text_scale.section_heading.size`: kde-more.md K475 (measured)
const HEADING_STEPS_PER_PT: f32 = 2.0;

/// Kirigami's `Heading` of the level whose factor is `factor`
/// ([`HEADING_LEVEL_1_FACTOR`], [`HEADING_LEVEL_2_FACTOR`]) over the body
/// font's size `size`: its point size times `factor`, at the nearest half
/// point ([`HEADING_STEPS_PER_PT`]). Measured (K475): the item's font holds
/// the product unrounded, and its text is laid at the half point; level 1 at
/// bodies of 7 to 14 pt 13, 15, 16, 18, 20, 21, 24 and 25 px, level 2 11, 13,
/// 15, 16, 17, 19, 21 and 23 px, so the titles' heights of kde-more.md K334
/// (4) and K255 and level 2's of K476, where the product itself is 1 px off
/// at level 1's 8 and 12 pt and level 2's 9, 11, 13.5 and 14 pt. A size in
/// pixels is scaled alone (none was measured).
fn heading_size(size: FontSize, factor: f32) -> FontSize {
    match scaled(size, factor) {
        FontSize::Pt(pt) => {
            FontSize::Pt((pt * HEADING_STEPS_PER_PT).round() / HEADING_STEPS_PER_PT)
        }
        px => px,
    }
}

/// Qt's rounding of a font's pixel size: to hundredths, then to a whole
/// number, halves up (0.7.2's `qt_whole_px`, `src/resolve/validate_helpers.rs`;
/// `QFontDatabasePrivate::load`, qtbase v6.12.0 qfontdatabase.cpp:2865-2869).
fn qt_whole_px(px: f32) -> f32 {
    // Every f32 at or above 2^23 is whole already; scaling it by 100 could
    // overflow to infinity.
    if px.abs() >= 8_388_608.0 {
        return px;
    }
    ((px * 100.0).round() / 100.0).round()
}

/// The face a text is laid in.
#[derive(Clone, Debug)]
struct Face {
    /// Its line metrics.
    metrics: FaceLineMetrics,
    /// Whether Qt rounds its ascent and descent to whole pixels
    /// ([`FontUnits::whole_metrics`]).
    whole_metrics: bool,
}

/// A face's metrics at one size as Qt takes them, each in its 1/64 px.
#[derive(Clone, Copy, Debug, PartialEq)]
struct QtMetrics {
    /// The ascent.
    ascent: f64,
    /// The descent.
    descent: f64,
    /// What a paragraph adds between two lines.
    leading: f64,
}

/// The metrics of `face` at `px` pixels, each in Qt's 1/64 px and cut toward
/// zero, as `QFixed::fromReal` cuts `units * px / units_per_em` (kde-more.md
/// K173, K175: qfontengine.cpp `QFontEngine::processHheaTable`,
/// `processOS2Table`, qfixed_p.h at qtbase v6.12.1). Where the face's
/// metrics are whole, the ascent and the descent are each rounded to a whole
/// pixel, halves up, and the leading is what the rounded sum of all three
/// has beyond them, -1, 0 or 1 in a face without a gap (design run 15, Q2,
/// measured). A face with embedded bitmaps has FreeType's metrics instead,
/// hinted or not ([`freetype_metrics`]); one with colour bitmaps those of
/// its strike at the size ([`color_strike_metrics`]).
fn qt_metrics(face: &Face, px: f32) -> QtMetrics {
    let metrics = &face.metrics;
    if let Some(strike) = metrics
        .color_strikes
        .as_deref()
        .and_then(|strikes| color_strike_at(strikes, px))
    {
        return color_strike_metrics(strike, px);
    }
    if let Some(strikes) = &metrics.freetype_strikes {
        return freetype_metrics(metrics, strikes, px);
    }
    let fixed = |units: i32| {
        (f64::from(units) * f64::from(px) / f64::from(metrics.units_per_em) * 64.0).trunc()
    };
    let cut = QtMetrics {
        ascent: fixed(metrics.ascent),
        descent: fixed(metrics.descent),
        leading: fixed(metrics.line_gap),
    };
    if !face.whole_metrics {
        return cut;
    }
    let whole = |fixed: f64| ((fixed + 32.0) / 64.0).floor() * 64.0;
    let (ascent, descent) = (whole(cut.ascent), whole(cut.descent));
    QtMetrics {
        ascent,
        descent,
        leading: whole(cut.ascent + cut.descent + cut.leading) - ascent - descent,
    }
}

/// FreeType's metrics at `px` pixels, in 1/64 px, which Qt keeps for a face
/// with embedded bitmaps: each value scaled and rounded to 1/64 px; the
/// ascent and the descent then rounded up to whole pixels, the leading the
/// sum of all three rounded to the nearest one less both; and at the size of
/// one of `strikes` that strike's ascent and descent, the leading as before
/// (design run 15, Q1, measured on three faces at 14 sizes:
/// `kde-measure/design-run-15/out_bitmap_x1.txt`; `QFontEngineFT::init`,
/// `initializeHeightMetrics` at qtbase v6.12.1).
fn freetype_metrics(
    metrics: &FaceLineMetrics,
    strikes: &[StrikeLineMetrics],
    px: f32,
) -> QtMetrics {
    let scaled = |units: i32| {
        (f64::from(units) * f64::from(px) * 64.0 / f64::from(metrics.units_per_em)).round()
    };
    let up = |fixed: f64| (fixed / 64.0).ceil() * 64.0;
    let ascent = up(scaled(metrics.ascent));
    let descent = up(scaled(metrics.descent));
    let height = scaled(
        metrics
            .ascent
            .saturating_add(metrics.descent)
            .saturating_add(metrics.line_gap),
    );
    let leading = ((height + 32.0) / 64.0).floor() * 64.0 - ascent - descent;
    let strike = strikes.iter().find(|strike| f32::from(strike.ppem) == px);
    QtMetrics {
        ascent: strike.map_or(ascent, |strike| f64::from(strike.ascent) * 64.0),
        descent: strike.map_or(descent, |strike| f64::from(strike.descent) * 64.0),
        leading,
    }
}

/// The colour strike FreeType takes at `px` pixels per em of `strikes`, in
/// order of size ([`FaceLineMetrics::color_strikes`]): the first whose size
/// is at least `px`, else the last; `None` where there are none (kde-more.md
/// K321 and K352, measured on faces of one strike, of six, and of two and
/// three with gaps between their sizes: 16 of 16 sizes in each).
fn color_strike_at(strikes: &[StrikeLineMetrics], px: f32) -> Option<StrikeLineMetrics> {
    strikes
        .iter()
        .find(|strike| f32::from(strike.ppem) >= px)
        .or_else(|| strikes.last())
        .copied()
}

/// FreeType's metrics of a colour strike at `px` pixels, in 1/64 px, which
/// Qt keeps for a face with colour bitmaps: the strike's ascent and descent
/// each times `floor(64 × px / (ascent + descent))`, and no leading
/// (kde-more.md K321, measured: Noto Color Emoji, one strike of 109 px per em
/// whose ascent and descent are 101 and 27, and a face of six strikes, at 9
/// to 24 px, `kde-measure/k266-k267/out_a2a6_m43_table_x1.txt`; K352: the
/// divisor the strike's ascent plus descent also where it is neither its size
/// nor 128; at the default hint style, none, alone). A real colour face of
/// several strikes, and PNG strikes in one, were not measured; the same rule
/// is taken for them.
fn color_strike_metrics(strike: StrikeLineMetrics, px: f32) -> QtMetrics {
    let height = f64::from(strike.ascent.saturating_add(strike.descent));
    let factor = (64.0 * f64::from(px) / height).floor();
    QtMetrics {
        ascent: f64::from(strike.ascent) * factor,
        descent: f64::from(strike.descent) * factor,
        leading: 0.0,
    }
}

/// Qt's text line of `face` at the whole-pixel size `px`, in logical pixels:
/// the ascent and the descent in 1/64 px summed and rounded up
/// (`QTextLine::height()`; kde-more.md K173, measured: Noto Sans 15, 18, 22
/// and 25 at 11, 13, 16 and 18 px, Hack 16 at 13 px).
fn text_line_px(face: &Face, px: f32) -> f32 {
    let QtMetrics {
        ascent, descent, ..
    } = qt_metrics(face, px);
    ((ascent + descent) / 64.0).ceil() as f32
}

/// What Qt adds between two lines of a paragraph of `face` at the whole-pixel
/// size `px`, in whole logical pixels: from one line's top to the next is the
/// ascent, the descent and the leading summed and rounded up, the line itself
/// [`text_line_px`] (kde-more.md K175, measured: a `QLabel` of one to three
/// lines of DejaVu Math TeX Gyre at 13 px 13, 29 and 45; `qt_format_text`).
fn line_gap_px(face: &Face, px: f32) -> f32 {
    let QtMetrics {
        ascent,
        descent,
        leading,
    } = qt_metrics(face, px);
    ((ascent + descent + leading) / 64.0).ceil() as f32 - text_line_px(face, px)
}

/// A text area's line and what it adds between two of them, of `face` at the
/// whole-pixel size `px`, in logical pixels: a leading above 0 is part of
/// every line, the last one's too, one below 0 stands between the lines of
/// one paragraph alone (design run 15, Q3, measured: `QPlainTextEdit` and
/// `QTextEdit` in blocks of 16 in DejaVu Math TeX Gyre at 13 px, with a
/// leading of -1 in blocks of 17 whose wrapped lines lie 16 apart).
fn text_area_line_px(face: &Face, px: f32) -> (f32, f32) {
    let QtMetrics {
        ascent,
        descent,
        leading,
    } = qt_metrics(face, px);
    let line = ((ascent + descent + leading.max(0.0)) / 64.0).ceil() as f32;
    (line, line_gap_px(face, px).min(0.0))
}

/// Qt's font height of `face` at the whole-pixel size `px`, in logical
/// pixels: the ascent and the descent each rounded, halves up, and summed
/// (`QFontMetrics::height()`; kde-more.md K173, measured: Noto Sans 18 at
/// 13 px, 19 at 14 px where the text line is 20).
fn font_height_px(face: &Face, px: f32) -> f32 {
    let QtMetrics {
        ascent, descent, ..
    } = qt_metrics(face, px);
    let round = |fixed: f64| ((fixed + 32.0) / 64.0).floor();
    (round(ascent) + round(descent)) as f32
}

/// How far below the centre of a box Qt puts the baseline of a text of
/// `face` at the whole-pixel size `px` centred in it, before rounding, in
/// logical pixels: half the ascent less half the descent, each in Qt's
/// 1/64 px (kde-more.md K188: `qt_format_text` centres the text's unrounded
/// height, `yoff = (r.height() - height) / 2`, and the raster engine rounds
/// the baseline, `drawCachedGlyphs` `qRound(positions[i].y)`; qpainter.cpp,
/// qpaintengine_raster.cpp at qtbase v6.12.1; measured, 50 of 50: Noto Sans
/// 5.046875 at 13 px, Hack 4.5).
fn centre_baseline_px(face: &Face, px: f32) -> f32 {
    let QtMetrics {
        ascent, descent, ..
    } = qt_metrics(face, px);
    ((ascent - descent) / 128.0) as f32
}

/// The box Qt stands a single-line field's text of `face` at the whole-pixel
/// size `px` in: its height, the larger of the font height and the ascent
/// plus the descent rounded, halves up, and how far below the box's centre
/// the baseline lies, the ascent less half that height, in logical pixels
/// (kde-more.md K240, measured, 3210 of 3210: 18 and 4.890625 for Noto Sans
/// at 13 px, 25 at 18 px, where the font height is 24; qlineedit.cpp
/// `QLineEdit::paintEvent` at qtbase v6.12.1).
fn field_text_box_px(face: &Face, px: f32) -> (f32, f32) {
    let QtMetrics {
        ascent, descent, ..
    } = qt_metrics(face, px);
    let bounds = ((ascent + descent + 32.0) / 64.0).floor() as f32;
    let height = font_height_px(face, px).max(bounds);
    (height, (ascent / 64.0 - f64::from(height) / 2.0) as f32)
}

/// The face of the system's font `os` where it gives its line metrics, else
/// the preset's own face, of `preset` (limits.md, the text line); metrics
/// of 0 units per em, or whose ascent and descent sum to 0 or less, are not
/// taken.
fn face_of(os: Option<&OsFont>, preset: FaceLineMetrics, units: FontUnits) -> Face {
    Face {
        metrics: os
            .and_then(|font| font.line_metrics.clone())
            .filter(usable_face)
            .unwrap_or(preset),
        whole_metrics: units.whole_metrics,
    }
}

/// Whether line metrics can lay a line: units per em above 0, an ascent and
/// a descent that sum to more than 0, and colour strikes, where it has them,
/// of the kind measured ([`crate::reader::usable_color_strikes`]).
fn usable_face(metrics: &FaceLineMetrics) -> bool {
    metrics.units_per_em > 0
        && metrics.ascent.saturating_add(metrics.descent) > 0
        && metrics
            .color_strikes
            .as_deref()
            .is_none_or(crate::reader::usable_color_strikes)
}

/// The face of the UI font's bold: the bold face the reader read for the
/// system's UI font `os` where it gives one ([`OsFont::bold_line_metrics`]),
/// else `regular`, the face the UI font is laid in, whose ascent and descent
/// in 1/64 px the bold face's equal at every font kde-more.md K184 measured
/// (limits.md, the text line).
fn bold_face_of(os: Option<&OsFont>, regular: &Face) -> Face {
    os.and_then(|font| font.bold_line_metrics.clone())
        .filter(usable_face)
        .map_or_else(
            || regular.clone(),
            |metrics| Face {
                metrics,
                whole_metrics: regular.whole_metrics,
            },
        )
}

/// The bold face of a widget's font, as [`laid_face`] gives its regular
/// face: of the system's font `os` for the widget where it names a family
/// ([`bold_face_of`] over that font's regular face), else `base_bold`, the
/// UI font's bold face.
fn bold_laid_face(base_bold: &Face, os: Option<&OsFont>, units: FontUnits) -> Face {
    match os {
        Some(os) if os.family.is_some() => {
            bold_face_of(Some(os), &face_of(Some(os), FONT_FACE, units))
        }
        _ => base_bold.clone(),
    }
}

/// A font as 0.7.2 resolves it: the system's font `os` laid over the
/// preset's `family`, `size`, `weight` and normal style field by field (a
/// field `os` does not give keeps the preset's, 0.7.2's merge); its family,
/// size, weight and style stated, the style normal where neither states one
/// (kde-more.md K863, K864); `color`, where
/// given; and its line height, the text line of `os`'s face, else of `face`,
/// the preset's ([`face_of`], [`text_line_px`]), with that face's baseline
/// offset ([`centre_baseline_px`]) and line gap ([`line_gap_px`]).
fn font(
    os: Option<&OsFont>,
    (family, size, weight, face): (&str, FontSize, u16, FaceLineMetrics),
    color: Option<Color>,
    units: FontUnits,
) -> TextStyle {
    let size = os.and_then(|f| f.size).unwrap_or(size);
    let face = face_of(os, face, units);
    let px = font_px(size, units);
    let mut font = TextStyle {
        family: os
            .and_then(|f| f.family.clone())
            .unwrap_or_else(|| Arc::from(family)),
        size_px: px,
        defined_size: Some(size),
        weight: os.and_then(|f| f.weight).unwrap_or(weight),
        // `typography.body.style`, `typography.monospace.style` where kdeglobals states none:
        // kde-more.md K863, K864 (measured, probe Q38, light and dark, with and without the
        // `[General]` font keys): `QApplication.font()` Noto Sans 10 and the fixed font Hack 10,
        // both `StyleNormal`, not italic, "Regular"
        style: os.and_then(|f| f.style).unwrap_or(FontStyle::Normal),
        line_height: text_line_px(&face, px),
        centre_baseline: Some(centre_baseline_px(&face, px)),
        line_gap: Some(line_gap_px(&face, px)),
        stated: TextStated::FAMILY
            | TextStated::SIZE_PX
            | TextStated::WEIGHT
            | TextStated::STYLE
            | TextStated::LINE_HEIGHT,
        ..TextStyle::default()
    };
    if let Some(color) = color {
        font.color = color;
        font.stated |= TextStated::COLOR;
    }
    font
}

/// The face of a widget's font: of the system's font `os` for the widget
/// where it names a family (the preset's UI face where `os` gives no
/// metrics, [`face_of`]), else `base_face`, the UI font's.
fn laid_face(base_face: &Face, os: Option<&OsFont>, units: FontUnits) -> Face {
    match os {
        Some(os) if os.family.is_some() => face_of(Some(os), FONT_FACE, units),
        _ => base_face.clone(),
    }
}

/// A widget's font as 0.7.2 resolves it: the system's font `os` for the
/// widget laid over the UI font `base` field by field, its family, size,
/// weight and style where `os` gives them (0.7.2's `kde/fonts.rs`,
/// `populate_fonts`; a widget font's unstated fields are `defaults.font`'s,
/// `resolve_font_inheritance`); the size converted in `units`. Its line, its
/// baseline offset and its line gap are those at its size of its face
/// ([`laid_face`]), `base_face` being `base`'s.
fn laid_over(
    base: &TextStyle,
    base_face: &Face,
    os: Option<&OsFont>,
    units: FontUnits,
) -> TextStyle {
    let mut font = base.clone();
    let Some(os) = os else {
        return font;
    };
    let face = laid_face(base_face, Some(os), units);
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
    font.line_height = text_line_px(&face, font.size_px);
    font.centre_baseline = Some(centre_baseline_px(&face, font.size_px));
    font.line_gap = Some(line_gap_px(&face, font.size_px));
    font.stated |= TextStated::LINE_HEIGHT;
    font
}

/// A text-scale entry as 0.7.2 resolves it: its size, weight and line height
/// stated, nothing else (0.7.2's `TextScaleEntry`); the line height the text
/// line of `face`, the face of the UI font it is drawn in, and the baseline
/// offset ([`centre_baseline_px`]) and the line gap ([`line_gap_px`]) of that
/// face.
fn text_scale_entry(size: FontSize, weight: u16, face: &Face, units: FontUnits) -> TextStyle {
    let px = font_px(size, units);
    TextStyle {
        size_px: px,
        defined_size: Some(size),
        weight,
        line_height: text_line_px(face, px),
        centre_baseline: Some(centre_baseline_px(face, px)),
        line_gap: Some(line_gap_px(face, px)),
        stated: TextStated::SIZE_PX | TextStated::WEIGHT | TextStated::LINE_HEIGHT,
        ..TextStyle::default()
    }
}

/// The text styles, with the system's fonts in `system` laid over the
/// preset's (spec §8, "The KDE part"; 0.7.2's `kde/fonts.rs`,
/// `populate_fonts`, merged over the preset). The fonts' colour is the
/// window's foreground (0.7.2: `defaults.font.color` is
/// `defaults.text_color`, and `defaults.mono_font`'s is `defaults.font`'s,
/// where unstated: `resolve_defaults_internal`). The caption takes the
/// caption font's size and weight; where the UI font's size is given, the
/// headline and the first title are Kirigami's headings of it
/// at the nearest half point ([`heading_size`], [`HEADING_WEIGHT`]). Every style states Qt's text line at its size
/// (kde-more.md K173, [`text_line_px`]): the body, the headings and the
/// caption, which are drawn in the UI font's family, of the UI font's face,
/// the monospace font of its own, each the system font's face where the
/// reader gives its metrics, else the preset's ([`FONT_FACE`],
/// [`MONO_FACE`]); `display`, which 0.7.2 resolves from the body font, is `None`
/// and falls back to the body. Sizes convert at the system's font DPI where
/// given, else at [`FONT_DPI`], and scale by `text_scale` (spec §6,
/// resolution step 2); each keeps its unscaled size as its `defined_size`.
fn typography(
    colors: &ColorRoles,
    system: Option<&SystemOverrides>,
    units: FontUnits,
) -> Typography {
    let text = colors.window.foreground;
    let ui = system.and_then(|s| s.ui_font.as_ref());
    let ui_face = face_of(ui, FONT_FACE, units);
    let ui_size = ui.and_then(|f| f.size);
    let body_size = ui_size.unwrap_or(FontSize::Pt(FONT_SIZE_PT));
    let body = font(
        ui,
        (FONT_FAMILY, body_size, FONT_WEIGHT, FONT_FACE),
        text,
        units,
    );
    let heading = |of_ui: Option<FontSize>, (size, weight): (f32, u16)| match of_ui {
        Some(of_ui) => text_scale_entry(of_ui, HEADING_WEIGHT, &ui_face, units),
        None => text_scale_entry(FontSize::Pt(size), weight, &ui_face, units),
    };
    let caption = system.and_then(|s| s.caption_font.as_ref());
    let mono = system.and_then(|s| s.monospace_font.as_ref());
    let mono_size = mono
        .and_then(|f| f.size)
        .unwrap_or(FontSize::Pt(MONO_SIZE_PT));
    let monospace = font(
        mono,
        (MONO_FAMILY, mono_size, MONO_WEIGHT, MONO_FACE),
        text,
        units,
    );
    let mut rendering = system.and_then(|s| s.text_rendering).unwrap_or_default();
    // kde-more.md K1285, K1286 (measured): the coverage is the alpha, whatever the colours; not
    // read: Wayland, a real graphics driver; Qt Quick's QtRendering on OpenGL draws its own shapes
    rendering.coverage = rendering.coverage.or(Some(TextCoverage::Linear));
    Typography {
        display: None,
        title1: Some(heading(
            ui_size.map(|size| heading_size(size, HEADING_LEVEL_1_FACTOR)),
            (TITLE1_SIZE_PT, TITLE1_WEIGHT),
        )),
        title2: None,
        title3: None,
        title4: None,
        headline: Some(heading(
            ui_size.map(|size| heading_size(size, HEADING_LEVEL_2_FACTOR)),
            (HEADLINE_SIZE_PT, HEADLINE_WEIGHT),
        )),
        body,
        callout: None,
        subheadline: None,
        caption: Some(text_scale_entry(
            caption
                .and_then(|f| f.size)
                .unwrap_or(FontSize::Pt(CAPTION_SIZE_PT)),
            caption.and_then(|f| f.weight).unwrap_or(CAPTION_WEIGHT),
            &ui_face,
            units,
        )),
        monospace,
        line_height_multiplier: LINE_HEIGHT,
        fallbacks: Arc::from([]),
        emoji_family: None,
        rendering,
        // kde-more.md K92, K94: one solid line, in the text's own colour, the font's own
        // underline thickness (qwaylandinputmethodeventbuilder.cpp `addPreeditStyling` at qtbase
        // v6.12.1; qpainter.cpp `drawTextItemDecoration` at qtbase v6.12.1)
        composition_underline: Some(TextDecoration {
            kind: DecorationKind::Underline,
            color: None,
            thickness: None,
        }),
        mnemonic_underline: Some(
            system
                .and_then(|s| s.mnemonic_underline)
                .unwrap_or(MNEMONIC_UNDERLINE),
        ),
        font_dpi: units.dpi,
        font_whole_pixels: Some(FONT_WHOLE_PIXELS),
        // kde-more.md K251, K257, K258 (measured: QFontMetrics' bounding width, natural width
        // and the space's advance over FreeType and HarfBuzz, at scales 1, 1.25 and 2): Qt's
        // measure of a label for a combo box's, a tab's and a tool button's size
        text_metrics: Some(TextMetrics::QtFontMetrics),
        // kde-more.md K667 to K673 (measured, probe QU: the band from the face's underline
        // position and thickness under the unrounded baseline, its rows and columns, at scales 1,
        // 1.25, 1.5 and 2), K708 to K710 (probe Q26: the cut at a label's and a push button's
        // rect): Qt's mnemonic line
        mnemonic_line: Some(MnemonicLinePlacement::QtBand),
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

/// A part's outline in `color` at the default border width (0.7.2: a
/// widget's `border.line_width` is `defaults.border.line_width` where
/// unstated, `resolve_border_inheritance`). Breeze's frame: the brush and the
/// `PenWidth::Frame` pen on one path, the fill ending at the pen's centre
/// line (kde-more.md K215).
fn outline(layout: &LayoutMetrics, color: Color) -> PartProp {
    PartProp::Stroke(Stroke::uniform_aligned(
        layout.border_width,
        color,
        StrokeAlign::Center,
    ))
}

/// A part's outline in `color` with Breeze's `PenWidth::Frame` pen
/// ([`FRAME_PEN`]), the fill ending at the pen's centre line, as
/// [`outline`] lays it.
fn frame_line(color: Color) -> PartProp {
    PartProp::Stroke(Stroke::uniform_aligned(
        FRAME_PEN,
        color,
        StrokeAlign::Center,
    ))
}

/// A line `width` wide in `color` round a part that Breeze's Qt Widgets style
/// does not paint: a Qt Quick rectangle's border, Kirigami's
/// `ShadowedRectangle`'s or KWin's outline, beside the fill, which ends at the
/// line's inner edge (kde-more.md K216).
fn quick_line(width: f32, color: Color) -> PartProp {
    PartProp::Stroke(Stroke::uniform_aligned(width, color, StrokeAlign::Outside))
}

/// A text field's keyboard focus ring: the `QFocusFrame`'s band in the focus
/// ring's colour, [`FOCUS_RING_WIDTH`] wide from [`FIELD_FOCUS_OFFSET`]
/// outside the field, rounded by [`BUTTON_FOCUS_RADIUS`], shown for a Tab or
/// Shift+Tab focus alone (kde-more.md K948, K949 on a `QLineEdit`; K960,
/// K961 on a `QSpinBox`, a `QDoubleSpinBox` and a `QTextEdit`).
fn field_focus_ring(roles: &ColorRoles) -> PartProp {
    // `focus` ring: kde-more.md K948 (measured, probe Q42): the `QFocusFrame`'s band round a
    // `QLineEdit`, Highlight at alpha 0x4d, 2 wide from 1 outside the field to 1 inside it, its
    // inner edge rounded by 5; K949 (measured): shown for a Tab or Shift+Tab focus alone; K960,
    // K961 (measured, probe Q43): the same band round a `QSpinBox`, a `QDoubleSpinBox` and a
    // `QTextEdit`
    PartProp::Focus(Some(Arc::new(keyboard_band(
        roles,
        FIELD_FOCUS_OFFSET,
        BUTTON_FOCUS_RADIUS,
    ))))
}

/// The selected tab's line in `color`: on its left, right and top side, none
/// on its bottom, where the tab is open to its page.
// `tab.tab` selected stroke: kde-more.md K249 (measured 2026-12-16): no line under the selected tab
// in any kind of bar; its alignment: kde-more.md K215: the brush and the pen on one path
// (breezehelper.cpp `Helper::renderTabBarTab` at breeze v6.8.4)
fn selected_tab_line(color: Color) -> PartProp {
    let side = || StrokeSide {
        width: TAB_BORDER_WIDTH,
        paint: Paint::Solid(color),
    };
    PartProp::Stroke(Stroke::sides(
        side(),
        side(),
        StrokeSide::default(),
        side(),
        StrokeAlign::Center,
    ))
}

/// How the motion of a kde-breeze resolve runs: every transition under
/// `motion` (spec §6, resolution step 2), and Breeze's own animations of its
/// Qt Widgets controls and tab bars ([`CONTROL_TRANSITION`],
/// [`TAB_BAR_TRANSITION`]) in `breeze_ms` before it ([`breeze_ms`]), the
/// controls' digitized ones on the curve `breeze_steps` ([`breeze_steps`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct KdeMotion {
    motion: Motion,
    breeze_ms: u32,
    breeze_steps: Timing,
}

/// The duration of Breeze's animations of its Qt Widgets controls and tab
/// bars before the user's `AnimationDurationFactor`: 0 where `breezerc`'s
/// `[Style] AnimationsEnabled` is false, which ends them at once (K494's
/// control, a tab's hover fade); else its `AnimationsDuration` where no factor
/// is stated (K497: 50, 100, 200 and 400 ms measured), which the reader
/// reads only where kdeglobals states none and which is ignored here where
/// `animation_scale` holds one (K499); else 100 ms, which the factor
/// multiplies (K499, [`CONTROL_TRANSITION`]). A busy bar's stripes take
/// none of these (K494, K495). Qt Quick's controls Breeze draws (the
/// qqc2-desktop-style check box's check fade) follow both keys, and
/// Kirigami's durations and its switch neither (K512), as the model lays
/// them.
fn breeze_ms(system: Option<&SystemOverrides>) -> u32 {
    if system.and_then(|s| s.kde_style_animations_enabled) == Some(false) {
        return 0;
    }
    // Only a scale `helpers::motion` takes, finite and not below 0, sets the duration aside.
    system
        .filter(|s| {
            !s.animation_scale
                .is_some_and(|scale| scale.is_finite() && scale >= 0.0)
        })
        .and_then(|s| s.kde_style_animations_duration_ms)
        .unwrap_or(CONTROL_TRANSITION.duration_ms)
}

/// The curve of Breeze's digitized control animations: `breezerc`'s
/// `[Style] AnimationSteps` where the reader read it, whatever the factor
/// (K516, K524, K527: a check box's, a field's and a slider handle's
/// fades and a push button's leaving hover and focus line in multiples of 1 /
/// steps at 5, 10 and 20 steps, at the factor 1 and 0.5, their duration
/// unchanged; K526: 1 one jump; K722: a scroll bar's handle, a header
/// section, a spin box's arrow and a tool button's leaving fade at 5 and 10),
/// linear where it is 0 (K526: 0, -3 and -5 not digitized); else
/// [`ANIMATION_STEPS`]. A tab bar's two animations are not digitized (K49).
fn breeze_steps(system: Option<&SystemOverrides>) -> Timing {
    match system.and_then(|s| s.kde_style_animation_steps) {
        Some(0) => Timing::Linear,
        Some(steps) => Timing::Steps(steps),
        None => Timing::Steps(ANIMATION_STEPS),
    }
}

/// A part's transition, `t` under `motion` (spec §6, resolution step 2):
/// one that is not Breeze's own animation ([`engine_fade`]).
fn fade(t: Transition, motion: KdeMotion) -> PartProp {
    PartProp::Transition(Some(transition(t, motion.motion)))
}

/// Breeze's own animation `t` ([`CONTROL_TRANSITION`],
/// [`TAB_BAR_TRANSITION`]) in the duration `breezerc` gives, a stepped one in
/// its steps, then under the motion ([`KdeMotion`]).
fn breeze_transition(t: Transition, motion: KdeMotion) -> Transition {
    let timing = match t.timing {
        Timing::Steps(_) => motion.breeze_steps,
        timing => timing,
    };
    transition(
        Transition {
            duration_ms: motion.breeze_ms,
            timing,
            ..t
        },
        motion.motion,
    )
}

/// A part's transition that is Breeze's own animation `t`
/// ([`breeze_transition`]).
fn engine_fade(t: Transition, motion: KdeMotion) -> PartProp {
    PartProp::Transition(Some(breeze_transition(t, motion)))
}

/// One of Breeze's per-flag animations over its control animation
/// ([`CONTROL_TRANSITION`]): on while the state holds any of `flags` and
/// none of `unless`, drawing `properties` the way `drawn` says; one progress,
/// 0 to 1 while its flag is set and back while it is not, turned round from
/// where it stands (breezewidgetstatedata.cpp `updateState`,
/// breezeanimationdata.h at breeze v6.8.4).
const fn breeze_fade<P>(
    flags: WidgetState,
    unless: WidgetState,
    properties: P,
    drawn: FadeDrawn,
) -> FlagFade<P> {
    FlagFade::new(flags, unless, properties, drawn, CONTROL_TRANSITION)
}

/// `list`, each fade's transition, every one Breeze's own animation, as
/// [`breeze_transition`] makes it.
fn under_motion<P: Copy>(motion: KdeMotion, list: &[FlagFade<P>]) -> Option<Arc<[FlagFade<P>]>> {
    Some(
        list.iter()
            .map(|fade| FlagFade {
                transition: breeze_transition(fade.transition, motion),
                ..*fade
            })
            .collect(),
    )
}

/// A part's fades, in order, each under `motion`.
fn flag_fades(motion: KdeMotion, list: &[FlagFade]) -> PartProp {
    PartProp::Fades(under_motion(motion, list))
}

/// An icon's fades, in order, each under `motion`.
fn icon_fades(motion: KdeMotion, list: &[FlagFade<IconStated>]) -> IconProp {
    IconProp::Fades(under_motion(motion, list))
}

/// The opacity of a disabled control's icon.
// `button.icon`, `menu.icon`, `toolbar.button_icon`, `list.item_icon`, `sidebar.item_icon`,
// `message.icon` DISABLED: kde-more.md K224 (measured): the greyed picture's alpha halved, 0.5
const DISABLED_ICON_OPACITY: f32 = 0.5;

/// A disabled control's icon, which an enabled one shows in `base`: every
/// colour in its grey ([`gray`]), a one-colour icon's stated. `base` is the
/// scheme's as read, before a background window's effects: the Disabled group
/// takes none of them (kde-more.md K222).
fn disabled_icon(base: Color) -> [IconProp; 3] {
    [
        IconProp::Opacity(DISABLED_ICON_OPACITY),
        IconProp::RenderingMode(IconRenderingMode::Grayscale),
        IconProp::Color(gray(base)),
    ]
}

/// The fades of a push button's and a tool button's frame: the pressed fill
/// and the highlighted line each come at once and leave in 100 ms, from the
/// progress they had reached.
// `button.body`, `toolbar.button` fades: kde-more.md K193 (measured, design run 8): the fill on
// `down` (the widget state engine's pressed data) and the line on `hovered || visualFocus ||
// down`, each `mix(colour of the state now, pressed or highlight colour, opacity)`, so whole in
// the first frame and fading out over the animation (breezestyle.cpp
// `drawPanelButtonCommandPrimitive`, `drawPanelButtonToolPrimitive`; breezehelper.cpp
// `renderButtonFrame` at breeze v6.8.4); the line's flags are those whose rules give the
// highlighted line
const BUTTON_FADES: [FlagFade; 2] = [
    breeze_fade(
        WidgetState::PRESSED,
        WidgetState::NONE,
        PartStated::FILL,
        FadeDrawn::Leaving,
    ),
    breeze_fade(
        WidgetState::HOVER
            .union(WidgetState::PRESSED)
            .union(WidgetState::FOCUS_VISIBLE),
        WidgetState::NONE,
        PartStated::STROKE,
        FadeDrawn::Leaving,
    ),
];

/// The fades of a framed field's line (a text field, a spin box, an editable
/// combo box, a framed item view): the focus both ways, the hover both ways
/// while the field has no focus; the focus one mixes the hovered or resting
/// line of that moment with the focused line.
// `input.field`, `text_area.field`, `list.container` fades: kde-more.md K194 (measured, design run
// 8: `QLineEdit`, `QSpinBox`, an editable `QComboBox`): the input widget engine's focus data on
// `hasFocus` and hover data on `mouseOver && !hasFocus`, drawn by `frameOutlineColor`, the focus
// first (breezestyle.cpp `drawFrameLineEditPrimitive`, `drawFramePrimitive`; breezehelper.cpp
// `frameOutlineColor` at breeze v6.8.4); the view's frame by the same calls (K172)
const FIELD_FADES: [FlagFade; 2] = [
    breeze_fade(
        WidgetState::FOCUSED,
        WidgetState::NONE,
        PartStated::STROKE,
        FadeDrawn::Both,
    ),
    breeze_fade(
        WidgetState::HOVER,
        WidgetState::FOCUSED,
        PartStated::STROKE,
        FadeDrawn::Both,
    ),
];

/// A part's shadows, the layers `layers` from the front to the back.
fn shadows(layers: &[ShadowLayer]) -> PartProp {
    PartProp::Shadows(Some(Arc::from(layers)))
}

/// Breeze's keyboard focus band round a part alone: the theme's ring, its
/// width, colour and trigger (platform-facts.md §2.1.5), `offset` from the
/// part's edge, the ring's rectangle (its inner edge) rounded by `radius`.
fn part_focus(roles: &ColorRoles, offset: f32, radius: f32) -> PartProp {
    // `focus` ring: platform-facts.md (§2.1.5), kde-more.md K139: the band `PM_FocusFrameHMargin`
    // 2 wide in the focus colour, shown for the keyboard alone (breezestyle.cpp
    // `Style::drawFocusFrame` at breeze v6.8.4)
    PartProp::Focus(Some(Arc::new(keyboard_band(roles, offset, radius))))
}

/// The `QFocusFrame`'s band, [`FOCUS_RING_WIDTH`] wide in the focus ring's
/// colour from `offset` outside the part, its inner edge rounded by `radius`:
/// for the keyboard alone, kept at a press of its control
/// ([`FOCUS_RING_KEPT_AT_PRESS`]) and gone once the window is made active
/// again ([`FOCUS_RING_RETURNS`]).
fn keyboard_band(roles: &ColorRoles, offset: f32, radius: f32) -> FocusIndicator {
    FocusIndicator {
        returns_with_window: Some(FOCUS_RING_RETURNS),
        kept_at_press: Some(FOCUS_RING_KEPT_AT_PRESS),
        ..FocusIndicator::new(
            FocusKind::Ring,
            // `focus` ring: platform-facts.md (§2.1.5), kde-more.md K139, K948: 2 wide
            Stroke::uniform(FOCUS_RING_WIDTH, roles.focus_ring),
            Stroke::None,
            offset,
            Some(Corners::uniform(radius)),
            Some(FocusTrigger::KeyboardOnly),
        )
    }
}

/// The push button's and the combo box's shadow where the window is active
/// (`window_active`), else a stated "none" (kde.md D31; kde-more.md K7:
/// breezehelper.cpp:729 `if (isActiveWindow && …)` at breeze v6.8.2).
fn button_shadow(window_active: bool) -> PartProp {
    if window_active {
        shadows(&BUTTON_SHADOW)
    } else {
        PartProp::Shadows(None)
    }
}

/// A part's corners at the default radius (0.7.2: a widget's
/// `border.corner_radius` is `defaults.border.corner_radius` where unstated,
/// `resolve_border_inheritance`).
fn corners(layout: &LayoutMetrics) -> PartProp {
    PartProp::Corners(Corners::uniform(layout.corner_radius))
}

/// The helper text's font of `input` and `text_area`: kde-more.md K333 (measured 2026-12-23, light
/// and dark, scale 1): a kirigami-addons `FormTextFieldDelegate`'s description is a `Label` in the
/// body font, Noto Sans 10 pt, 18 high, not smaller; its family, size, weight, slant and line are
/// the body's, and so is its baseline, 5 below the centre of its 18 high box (K333's pixel rows,
/// light and dark: the stem of its 'H' ends on the box's 14th row, the body's 5.046875 rounded).
/// A `FormTextAreaDelegate`'s description is the same, pixel for pixel (kde-more.md K353,
/// measured 2026-12-23: 0 of 6768 px differ at scale 1, light and dark, 0 of 27072 at 2). A Qt
/// Quick `Text` takes no leading (kde-more.md K324): its line gap is 0.
fn helper_text(body: &TextStyle) -> TextStyle {
    item_text(body.clone())
}

/// A widget's label: the UI font (0.7.2: a widget's font is `defaults.font`
/// where unstated, `resolve_font_inheritance`) with its line height, Qt's
/// text line, at which Qt lays a widget's text (kde-more.md K174), in
/// `color` where given, else in the UI font's.
fn label(body: &TextStyle, color: Option<Color>) -> TextStyle {
    let mut label = body.clone();
    if let Some(color) = color {
        label.color = color;
        label.stated |= TextStated::COLOR;
    }
    label
}

/// The props of a rule that draws `text` bold, at `weight` in `bold_face`:
/// the weight, then, where `text` states them, the baseline offset (K188)
/// and the line gap, which the weight clears, from the bold face's metrics
/// at the text's size.
fn bold_props(text: &TextStyle, weight: u16, bold_face: &Face) -> Vec<TextProp> {
    let px = text.size_px;
    [TextProp::Weight(weight)]
        .into_iter()
        .chain(
            text.centre_baseline
                .map(|_| TextProp::CentreBaseline(centre_baseline_px(bold_face, px))),
        )
        .chain(
            text.line_gap
                .map(|_| TextProp::LineGap(line_gap_px(bold_face, px))),
        )
        .collect()
}

/// `text` as a part of one line lays it: a field's, a tool button's, a tab's,
/// a menu item's and a breadcrumb's, with nothing stated between lines (design
/// run 15, Q3).
fn single_line(text: TextStyle) -> TextStyle {
    TextStyle {
        line_gap: None,
        ..text
    }
}

/// `text` as an item view lays its rows' text: its lines follow at the text
/// line, without the face's leading (design run 15, Q3, measured: a row of two
/// lines 32 high in DejaVu Math TeX Gyre at 13 px, 13 + 13 + 6).
fn item_text(text: TextStyle) -> TextStyle {
    TextStyle {
        line_gap: Some(0.0),
        ..text
    }
}

/// The push button. Breeze's button has one look in every variant but the
/// primary one, which 0.7.2 fills with the accent: platform-facts.md (§2.3),
/// "Breeze has no primary variant; the pair inherits the accent and its text,
/// the accent-filled button" (0.7.2: `primary_background` and
/// `primary_text_color` are `defaults.accent_color` and
/// `defaults.accent_text_color` where unstated). Its text is ButtonText in
/// every state but the disabled one (`button.active_background`'s citation),
/// and hover changes only its pen (`button.hover_background`: "no hover fill").
/// Under it lies Breeze's one-row shadow ([`BUTTON_SHADOW`]) where the window
/// is active (`window_active`) and the button neither flat, pressed, checked
/// nor disabled; in an inactive window the default button is a plain one
/// (kde.md D41: breezehelper.cpp:700 `else if (isActiveWindow &&
/// defaultButton)` at breeze v6.8.2; measured in both windows and schemes).
/// Its icon is `icon_size`, the small icon size.
#[allow(
    clippy::too_many_arguments,
    reason = "a disabled icon's colour comes from the scheme as read, before a background window's \
              effects"
)]
fn button(
    c: &SchemeColors,
    as_read: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    icon_size: f32,
    window_active: bool,
    motion: KdeMotion,
) -> ButtonWidget {
    let primary = || {
        RuleSelector::on(WidgetState::NONE).matcher(ButtonMatcher {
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
    let no_fill = || PartProp::Fill(Paint::None);
    let no_stroke = || PartProp::Stroke(Stroke::None);
    // Not `DISABLED_PRESSED_HOVER`: a disabled flat default button keeps a look under the pointer.
    let body = RuleBuilder::with_exclusive(PartStyle::default(), PRESSED_HOVER)
        // `button.body` frame: platform-facts.md (§2.3); kde.md U25, U27: the Button set's face in
        // the `PenWidth::Frame` pen of Button mixed with ButtonText, rounded by
        // `Frame_FrameRadius` 5 (breezehelper.cpp `Helper::renderButtonFrame` at breeze v6.8.4);
        // probe FP: the pen 1.001 on a path of radius 4.5, 1.5015 inside the widget
        // ([`FRAME_PEN`], [`FRAMED_CONTROL_PATH_INSET`], [`FRAME_OUTLINE_RADIUS`],
        // [`BUTTON_MARGIN`])
        .base([
            fill(c.button_background),
            frame_line(c.button_frame),
            PartProp::StrokeInset(FRAMED_CONTROL_PATH_INSET),
            PartProp::Corners(Corners::uniform(FRAME_OUTLINE_RADIUS)),
            PartProp::Padding(Edges::symmetric(
                BUTTON_PADDING_VERTICAL,
                BUTTON_PADDING_HORIZONTAL,
            )),
            PartProp::MinSize([Some(BUTTON_MIN_WIDTH), None]),
            PartProp::Margin(Edges::all(BUTTON_MARGIN)),
            button_shadow(window_active),
            engine_fade(CONTROL_TRANSITION, motion),
            flag_fades(motion, &BUTTON_FADES),
            part_focus(roles, BUTTON_FOCUS_OFFSET, BUTTON_FOCUS_RADIUS),
        ])
        // `button.hover_background`: platform-facts.md (§2.3), "← background_color, no hover
        // fill: a non-flat button's fill is palette.button() unless it is down, checked or the
        // default button, and hover only sets the pen to Highlight", stated for `HOVER` (spec §2,
        // `from_state`), before the rules of the states that replace it.
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            [fill(c.button_background)],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [fill(c.button_checked), PartProp::Shadows(None)],
        )
        .rules(
            window_active.then(|| RuleSelector::on(WidgetState::DEFAULT)),
            // `button.body` in the default button: platform-facts.md (§2.3), kde.md D41: Button
            // mixed towards Highlight in the frame pen, in an active window alone
            // (breezehelper.cpp `Helper::renderButtonFrame` at breeze v6.8.4)
            [fill(c.button_default), frame_line(c.button_default_frame)],
        )
        // `button.hover_border_color`: platform-facts.md (§2.3), "a non-flat button's pen turns
        // Highlight, [Colors:Selection] BackgroundNormal, while hovered, pressed or
        // keyboard-focused": KDE's selection colour, which a portal accent does not replace
        // (0.7.2's `apply_kde_accent` leaves this field on kdeglobals' colour).
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
                RuleSelector::on(WidgetState::FOCUS_VISIBLE),
            ],
            [frame_line(c.selection_background)],
        )
        // Pressed, after CHECKED so that a checked button pressed takes the pressed fill: Breeze
        // tests `down` before `checked` (breezehelper.cpp:693-694, then :695-699 at breeze 6.8.2).
        .rule(
            RuleSelector::on(WidgetState::PRESSED),
            [fill(c.button_pressed), PartProp::Shadows(None)],
        )
        // `button.body` in a primary button: platform-facts.md (§2.3): "Breeze has no primary
        // variant; the pair inherits the accent and its text, the accent-filled button"; the fill
        // stays in every state but the disabled one, as 0.7.2's connectors keep
        // `primary_background` (egui: "regardless of state", gpui: its active colour derived from
        // it).
        .rule(primary(), [fill(roles.accent.fill)])
        // The same fill stated for the states a toolkit gives a fill of its own, so that
        // `from_state` reports it there and a connector lays it: hovered, as Breeze's hover changes
        // only the pen (kde.md D25; platform-facts.md §2.3); pressed and checked by the model's
        // design alone (platform-facts.md §2.3, the fill in every state but the disabled one),
        // Breeze's own pressed fill (kde-more.md K193) and checked fill (the rules above) not
        // applied to the Primary, which Breeze does not have.
        .rules(
            [
                WidgetState::HOVER,
                WidgetState::PRESSED,
                WidgetState::CHECKED,
            ]
            .map(|state| {
                RuleSelector::on(state).matcher(ButtonMatcher {
                    variant: Some(ButtonVariant::Primary),
                    shape: None,
                })
            }),
            [fill(roles.accent.fill)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `button.body` disabled: kde.md B13, R5: the frame from the Disabled group's Button
            // and ButtonText in the same pen (breezehelper.cpp `Helper::renderButtonFrame` at
            // breeze v6.8.4)
            [
                fill(c.button_disabled_background),
                frame_line(c.button_disabled_frame),
                PartProp::Shadows(None),
            ],
        )
        .rules(
            window_active.then(|| RuleSelector::on(WidgetState::DISABLED | WidgetState::DEFAULT)),
            // `button.body` in the default button, disabled: kde-more.md K223 (measured): its
            // mixes from the Disabled group, in an active window alone (breezehelper.cpp
            // `Helper::renderButtonFrame` at breeze v6.8.4)
            [
                fill(c.button_disabled_default),
                frame_line(c.button_disabled_default_frame),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::CHECKED),
            // `button.body` checked, disabled: kde-more.md K223 (measured): the checked mix from
            // the Disabled group, over the default button's too, in the plain disabled line
            // (breezehelper.cpp `Helper::renderButtonFrame` at breeze v6.8.4)
            [
                fill(c.button_disabled_checked),
                frame_line(c.button_disabled_frame),
            ],
        )
        // The flat button (QPushButton::flat, an auto-raised QToolButton), after the push
        // button's rules so that its own win, each from Breeze's flat branch of the button frame
        // (`docs/facts/kde/button.toml` on `v0.8.0-rc1` at `78ee0efd`, row K1.24, breeze 6.8.2,
        // the lines the toolbar's button cites at f0b1d75). At rest and disabled, nothing: "if
        // (flat && !(hovered || down || checked || visualFocus) …) return;"
        // (breezehelper.cpp:665-668).
        .rule(
            flat(WidgetState::NONE),
            [no_fill(), no_stroke(), PartProp::Shadows(None)],
        )
        // Hovered or keyboard-focused, alphaColor(highlightColor, 0), nothing, in a Highlight pen
        // (breezehelper.cpp:688-691, :710-712), as the toolbar's hovered button.
        .rules(
            [flat(WidgetState::HOVER), flat(WidgetState::FOCUS_VISIBLE)],
            // `button.body` in a flat button: platform-facts.md (§2.13), `button_hover_border_color`:
            // the frame pen in Highlight (breezehelper.cpp `Helper::renderButtonFrame` at breeze
            // v6.8.4)
            [
                fill(TOOLBAR_BUTTON_HOVER_BACKGROUND),
                frame_line(c.selection_background),
            ],
        )
        // The default button so, Highlight at FLAT_DEFAULT_ALPHA (breezehelper.cpp:685-687).
        .rules(
            [
                flat(WidgetState::DEFAULT | WidgetState::HOVER),
                flat(WidgetState::DEFAULT | WidgetState::FOCUS_VISIBLE),
            ],
            [fill(raster_fill(
                rgba(c.selection_background),
                FLAT_DEFAULT_ALPHA,
            ))],
        )
        // Checked, ButtonText at FLAT_CHECKED_ALPHA in the plain button pen
        // (breezehelper.cpp:681-684), the pen Highlight under the pointer or the focus
        // (:710-712); as the toolbar's checked button.
        .rule(
            flat(WidgetState::CHECKED),
            // `button.body` in a flat button: platform-facts.md (§2.13), `button_checked_background`
            // and `button_checked_border_color`: checked, the plain button pen
            // (breezehelper.cpp `Helper::renderButtonFrame` at breeze v6.8.4)
            [fill(c.toolbar_button_checked), frame_line(c.button_frame)],
        )
        // `button.body` in a flat button: platform-facts.md (§2.13), `button_hover_border_color`:
        // checked under the pointer or the focus, the pen in Highlight (breezehelper.cpp
        // `Helper::renderButtonFrame` at breeze v6.8.4)
        .rules(
            [
                flat(WidgetState::CHECKED | WidgetState::HOVER),
                flat(WidgetState::CHECKED | WidgetState::FOCUS_VISIBLE),
            ],
            [frame_line(c.selection_background)],
        )
        // Pressed, Highlight at Blend_Value in a Highlight pen (breezehelper.cpp:679-680,
        // :710-712), as the toolbar's pressed button; after the checked rules so that a checked
        // button pressed takes it, as Breeze tests `down` (:679-680) before `checked` (:681-684).
        .rule(
            flat(WidgetState::PRESSED),
            // `button.body` in a flat button: platform-facts.md (§2.13), `button_hover_border_color`
            // and `button_active_background`: pressed, the pen in Highlight (breezehelper.cpp
            // `Helper::renderButtonFrame` at breeze v6.8.4)
            [
                fill(c.toolbar_button_pressed),
                frame_line(c.selection_background),
            ],
        )
        .rule(
            flat(WidgetState::DISABLED).except(WidgetState::CHECKED),
            [no_fill(), no_stroke()],
        )
        .rules(
            window_active.then(|| {
                flat(WidgetState::DISABLED | WidgetState::DEFAULT | WidgetState::HOVER)
                    .except(WidgetState::CHECKED)
            }),
            // `button.body` in a flat default button, disabled and hovered: kde-more.md K223
            // (measured in an active window): the Disabled Highlight at FLAT_DEFAULT_ALPHA in the
            // default button's disabled line (breezehelper.cpp `Helper::renderButtonFrame` at
            // breeze v6.8.4)
            [
                fill(c.flat_default_disabled),
                frame_line(c.button_disabled_default_frame),
            ],
        )
        // Checked and disabled, the checked branch from the Disabled group: ButtonText at
        // FLAT_CHECKED_ALPHA in the mix of Button and ButtonText at the frame contrast
        // (breezehelper.cpp:681-684 at breeze 6.8.2; `docs/facts/kde/button.toml` on `v0.8.0-rc1`
        // at `78ee0efd`, row K1.24, `variants = ["flat"], states = ["checked", "disabled"]`), the
        // Disabled `[Colors:Button]` colours platform-facts.md (§2.1.6) gives.
        .rule(
            flat(WidgetState::DISABLED | WidgetState::CHECKED),
            [
                fill(c.flat_checked_disabled),
                frame_line(mix(
                    c.button_disabled_background,
                    c.button_disabled_foreground,
                    c.frame_contrast,
                )),
            ],
        )
        .build();
    // `button.hover_text_color` and `checked_text_color`: platform-facts.md (§2.3), a non-flat
    // button's label is ButtonText in every state; `default_button_text_color`: platform-facts.md
    // (§2.3), `[Colors:Button]` ForegroundNormal; each stated for its state (spec §2, `from_state`).
    // Pressed, the same: platform-facts.md (§2.3) `active_text_color`, a non-flat button's label
    // is ButtonText in every state (breezestyle.cpp:5350-5362 at breeze f0b1d75).
    let label = RuleBuilder::new(label(&typography.body, Some(c.button_foreground)))
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
                RuleSelector::on(WidgetState::CHECKED),
                RuleSelector::on(WidgetState::DEFAULT),
            ],
            [TextProp::Color(c.button_foreground)],
        )
        // `button.label` in a primary button: platform-facts.md (§2.3), `primary_text_color`:
        // Breeze has no primary variant; the accent's own text on the accent's fill.
        .rule(primary(), [TextProp::Color(roles.accent.foreground)])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.button_disabled_foreground)],
        )
        // The flat button's label is WindowText in every state, "if (flat) { … textRole =
        // QPalette::WindowText; }" (breezestyle.cpp:5349-5362 at breeze 6.8.2), the Disabled
        // group's when disabled (`docs/facts/kde/button.toml` on `v0.8.0-rc1` at `78ee0efd`, row
        // K1.24), each state the push button's label states stated for it too.
        .rules(
            [
                flat(WidgetState::NONE),
                flat(WidgetState::HOVER),
                flat(WidgetState::PRESSED),
                flat(WidgetState::CHECKED),
                flat(WidgetState::DEFAULT),
            ],
            [TextProp::Color(c.window_foreground)],
        )
        .rule(
            flat(WidgetState::DISABLED),
            [TextProp::Color(c.disabled_text)],
        )
        .build();
    // `button.icon` size: the small icon size, `icons.sizes.small`: Breeze leaves
    // `PM_ButtonIconSize` to KStyle, which returns KIconLoader's current Small size
    // (kstyle.cpp `KStyle::pixelMetric` at frameworkintegration v6.33.0; breezestyle.cpp
    // `Style::pixelMetric`, `ParentStyleClass` KStyle in breezestyle.h at breeze v6.8.4)
    let icon = RuleBuilder::new(IconStyle::default())
        .base([IconProp::Size(icon_size)])
        // `button.icon` DISABLED: kde-more.md K224 (measured): the grey of the enabled window text,
        // which a push button, a menu, a view's row and a stand-alone tool button colour it in
        // (breezehelper.cpp `Helper::coloredIcon` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            disabled_icon(as_read.window_foreground),
        )
        .build();
    let mut button = ButtonWidget::new(
        WidgetOrigin::Native,
        body,
        label,
        icon,
        BUTTON_ICON_TEXT_GAP,
        // `button.disabled_opacity`: platform-facts.md (§2.1.6), kde.md D44: 1.0, a disabled button
        // is drawn in the Disabled group's colours, not faded (breezehelper.cpp
        // `Helper::renderButtonFrame` at breeze v6.8.4)
        Some(roles.disabled_opacity),
    );
    // `button.even_label_box`: kde-more.md K180 (measured): the label is measured with
    // `QFontMetrics::size(… | Qt::AlignCenter, …)`, `boundingRect` on the empty rectangle at 0:
    // `qt_format_text` centres the text on it, from -h/2 to +h/2 in height and the same in width,
    // and `boundingRect` returns the whole pixels that hold it, 2 x ceil(h / 2) (breezestyle.cpp
    // `pushButtonSizeFromContents` at breeze v6.8.4; qfontmetrics.cpp, qpainter.cpp at qtbase
    // v6.12.1; `kde-measure/design-run-5/`)
    button.even_label_box = Some(true);
    // `button.interaction`: kde-more.md K177 (measured: Space and Select press, the action at the
    // key's release; Enter and Return press a dialog's push button, and a check box passes them
    // on, only under `QDialog`, K234, where kde-breeze's dialog is Kirigami's, K377, under which
    // they press no button), K166 (measured: Space held draws the press without the hover line),
    // K205, K731 (measured: a press focuses a push button and a check box), K272, K330 (a date
    // picker's tool buttons take no focus), K928 (measured: `KCollapsibleGroupBox`'s header acts at
    // the press, Space, Return and Enter at the key's press, and takes the focus by Tab alone)
    button.interaction = Some(ButtonInteraction::QAbstractButton);
    // `button.takes_tab`: kde-more.md K205, K918 (measured: the check box, the radio button and the
    // slider focused by Tab)
    button.takes_tab = Some(true);
    button
}

/// The box of a check box or the circle of a radio button, which 0.7.2's
/// `checkbox.*` serves both: Button's background in a separator-coloured
/// frame, no shadow; checked, the checked fill in KDE's selection colour
/// (`checkbox.border.color`: platform-facts.md (§2.5), "checked,
/// palette.highlight(), `[Colors:Selection]` BackgroundNormal"); under the
/// pointer, checked or not, the frame in `[Colors:View]` DecorationFocus
/// (`checkbox.hover_border_color`: platform-facts.md (§2.5), "focusColor(),
/// `[Colors:View]` DecorationFocus"), and no fill of its own ("Breeze adds no
/// fill under the pointer"); checked and pressed, that fill laid on Button
/// `darker(110)` (kde-more.md K165); disabled, the disabled button's background, and
/// checked as well, that background under the Disabled Highlight in a frame
/// of it (platform-facts.md (§2.5) `disabled_background`: the palette's
/// Disabled group, `palette.highlight()` for the frame of a checked box or
/// radio, breezehelper.cpp:853-854, :1005-1006 at breeze f0b1d75; the
/// Disabled Highlight #e3e5e7 / #1f2124, platform-facts.md (§2.21)). A
/// portal accent replaces neither frame colour (0.7.2's `apply_kde_accent`
/// leaves both fields on kdeglobals' colours). Each state of `on` (checked,
/// and for the check box mixed) draws the checked look; in a background
/// window (`window_active` false) in the Inactive group's Highlight, the
/// unfocused selection (kde-more.md K317).
fn indicator(
    c: &SchemeColors,
    pen: f32,
    on: &[WidgetState],
    window_active: bool,
    motion: KdeMotion,
) -> RuleBuilder<PartStyle, PartProp> {
    // `checkbox.indicator` and `radio.indicator` alignment: kde-more.md K211: the brush and the
    // `PenWidth::Frame` pen on one path, the fill ending at the pen's centre line
    // (breezehelper.cpp `renderCheckBoxBackground`, `renderRadioButtonBackground` at breeze
    // v6.8.4), the pen `pen` wide
    let line = |color| PartProp::Stroke(Stroke::uniform_aligned(pen, color, StrokeAlign::Center));
    // kde-more.md K317 (measured): in a background window the checked and partly checked box and
    // the checked radio button take the palette's Highlight of the Inactive group, #c2e0f5 /
    // #1b4155 in the line and at Blend_Value over Button in the fill, under the pointer too, as
    // the active window's look takes the Active group's (`palette.highlight()`, breezehelper.cpp
    // `renderCheckBox`, `renderRadioButton` at breeze v6.8.4), the fill from the Inactive
    // Highlight as Qt holds it, in 16 bits; pressed there, not measured, by the same rule over the
    // pressed Button
    let (checked_line, checked_fill, checked_pressed_fill) = if window_active {
        (
            c.selection_background,
            c.checkbox_checked,
            c.checkbox_checked_pressed,
        )
    } else {
        (
            c.selection_unfocused_background,
            c.checkbox_checked_inactive,
            c.checkbox_checked_pressed_inactive,
        )
    };
    RuleBuilder::with_exclusive(PartStyle::default(), DISABLED_HOVER)
        // `checkbox.indicator` and `radio.indicator`: platform-facts.md (§2.5),
        // `unchecked_border_color`, kde.md U27: the Button set's face in a 1 px frame of
        // `separatorColor`, Window mixed with WindowText (breezehelper.cpp `renderCheckBox`,
        // `renderRadioButton` at breeze v6.8.4)
        .base([
            fill(c.button_background),
            line(c.checkbox_frame),
            // `checkbox.border.shadow_enabled`: platform-facts.md (§2.5): no shadow
            PartProp::Shadows(None),
            PartProp::MinSize([Some(CHECKBOX_INDICATOR_SIZE); 2]),
            PartProp::MaxSize([Some(CHECKBOX_INDICATOR_SIZE); 2]),
            // kde-more.md K52, K53, K49: the box's fill and the radio's dot in 100 ms in tenths
            // (breezehelper.cpp `renderCheckBox`, `renderRadioButton` at breeze v6.8.4).
            engine_fade(CONTROL_TRANSITION, motion),
            // kde-more.md K186, K196: the hover line fades in and leaves at once; entered again,
            // it starts from the progress the hover data still holds (breezehelper.cpp
            // `renderCheckBox`, `renderRadioButton`; breezewidgetstatedata.cpp `updateState` at
            // breeze v6.8.4); the check stays the transition's (S §2.5)
            flag_fades(
                motion,
                &[breeze_fade(
                    WidgetState::HOVER,
                    WidgetState::NONE,
                    PartStated::STROKE,
                    FadeDrawn::Entering,
                )],
            ),
        ])
        .rules(
            on.iter().map(|&state| RuleSelector::on(state)),
            // `checkbox.indicator` checked: platform-facts.md (§2.5): the Highlight overlay in a
            // Highlight frame (breezehelper.cpp `renderCheckBox`, `renderRadioButton` at breeze
            // v6.8.4)
            [fill(checked_fill), line(checked_line)],
        )
        // `checkbox.hover_border_color`: platform-facts.md (§2.5): focusColor(), `[Colors:View]`
        // DecorationFocus, never DecorationHover, in any check state and while the pointer
        // presses; a key press, the pointer elsewhere, sets only the pressed fill: the pen is
        // drawn on `mouseOver` alone (kde-more.md K166, measured, c7-open Q10; breezehelper.cpp
        // `renderCheckBox`, `renderRadioButton` at breeze v6.8.4)
        .rule(RuleSelector::on(WidgetState::HOVER), [line(c.accent)])
        // kde-more.md K165: pressed, the checked look's fill on Button `darker(110)`
        // (breezehelper.cpp `renderCheckBoxBackground`, `renderRadioButtonBackground` at breeze
        // v6.8.4)
        .rules(
            on.iter()
                .map(|&state| RuleSelector::on(WidgetState::PRESSED | state)),
            [fill(checked_pressed_fill)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `checkbox.indicator` disabled: kde.md B14: the frame's outline from the Disabled
            // group (breezehelper.cpp:144, :856 at breeze v6.8.2; measured).
            [fill(c.button_disabled_background), line(c.disabled_frame)],
        )
        .rules(
            on.iter()
                .map(|&state| RuleSelector::on(WidgetState::DISABLED | state)),
            // `checkbox.indicator` in a disabled checked box: platform-facts.md (§2.5)
            // `disabled_background`: the Disabled Highlight in a frame of it (breezehelper.cpp
            // `renderCheckBox`, `renderRadioButton` at breeze v6.8.4)
            [
                fill(c.checkbox_disabled_checked),
                line(c.disabled_highlight),
            ],
        )
}

/// The label of a check box or a radio button: the UI font in its colour;
/// disabled, the check box's own disabled text colour, which the system's
/// disabled text does not replace (0.7.2's reader leaves
/// `checkbox.disabled_text_color` on the preset's value).
fn check_label(c: &SchemeColors, typography: &Typography) -> RuleSet<TextStyle, TextProp> {
    RuleBuilder::new(label(&typography.body, None))
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.checkbox_disabled_foreground)],
        )
        .build()
}

/// The box of a whole check box or radio button: its indicator and label
/// inside [`CHECKBOX_PADDING`] on the physical sides of `direction`, at
/// least [`CHECKBOX_MIN_SIZE`] square (kde-more.md K183); with the focus a
/// line under the label, fading both ways (kde-more.md K205).
fn check_container(
    c: &SchemeColors,
    direction: Direction,
    motion: KdeMotion,
) -> RuleSet<PartStyle, PartProp> {
    RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Padding(physical_edges(CHECKBOX_PADDING, direction)),
            PartProp::MinSize([Some(CHECKBOX_MIN_SIZE); 2]),
            // `checkbox.container`, `radio.container` focus: kde-more.md K205 (measured, design run
            // 9 `out_q8_*`): any focus, a click's too, draws a 1 px line in `focusColor`, the View
            // set's DecorationFocus, 2 below the label's text box, clipped to the control (at
            // scale 1 it falls on the first row below the control and shows nothing)
            // (breezestyle.cpp `drawCheckBoxLabelControl`: `hasFocus = enabled &&
            // State_HasFocus`; breezehelper.cpp `Helper::renderFocusLine` at breeze v6.8.4)
            PartProp::Focus(Some(Arc::new(FocusIndicator::new(
                FocusKind::Underline,
                Stroke::uniform(CHECK_FOCUS_LINE_WIDTH, c.accent),
                Stroke::None,
                CHECK_FOCUS_LINE_OFFSET,
                None,
                Some(FocusTrigger::Always),
            )))),
            // kde-more.md K205: the line fades both ways in 100 ms in tenths, turned round
            // (`widgetStateEngine`, `AnimationFocus`, `alphaColor(focusColor, opacity)`)
            flag_fades(
                motion,
                &[breeze_fade(
                    WidgetState::FOCUSED,
                    WidgetState::NONE,
                    PartStated::FOCUS,
                    FadeDrawn::Both,
                )],
            ),
        ])
        .build()
}

/// The check box: [`indicator`] with corners of [`CHECKBOX_RADIUS`], a check
/// mark of [`CHECK_MARK_SIZE`] in the view's text colour, [`check_label`],
/// both in [`check_container`].
fn checkbox(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    direction: Direction,
    window_active: bool,
    motion: KdeMotion,
) -> CheckboxWidget {
    // `checkbox.indicator_color`: platform-facts.md (§2.5), palette.text(), `[Colors:View]`
    // ForegroundNormal, the checked box's mark, stated for `CHECKED` (spec §2, `from_state`);
    // hovered and pressed the same: the mark's pen is `QPen(palette.text(), …)` in every state
    // (breezehelper.cpp:938 at breeze f0b1d75), and renderCheckBox ignores `sunken` (:888); the
    // partial mark's three squares in the same `palette.text()` (:948-952).
    let checkmark = RuleBuilder::new(IconStyle::default())
        .base(roles.view.foreground.map(IconProp::Color))
        .base([
            IconProp::Size(CHECK_MARK_SIZE),
            IconProp::StrokeWidth(Some(CHECK_MARK_STROKE_WIDTH)),
        ])
        // `checkbox.indicator_color`: platform-facts.md (§2.5), checked, partial, hovered and
        // pressed as at rest (breezehelper.cpp `renderCheckBox` at breeze v6.8.4)
        .rules(
            roles.view.foreground.into_iter().flat_map(|_| {
                [
                    RuleSelector::on(WidgetState::CHECKED),
                    RuleSelector::on(WidgetState::INDETERMINATE),
                    RuleSelector::on(WidgetState::HOVER),
                    RuleSelector::on(WidgetState::PRESSED),
                ]
            }),
            roles.view.foreground.map(IconProp::Color),
        )
        // Disabled, the mark and the partial mark (`CheckPartial`'s squares, breezehelper.cpp:948-952)
        // in the same `palette.text()` from the Disabled group: Disabled `[Colors:View]`
        // ForegroundNormal (platform-facts.md (§2.1.6), KColorScheme 6.31.0; breezestyle.cpp:4907
        // passes the widget's palette, :4917-4918 for `State_NoChange`).
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.view_disabled_foreground)],
        )
        .build();
    // `hover_background`: platform-facts.md (§2.5), no hover fill, the box keeps palette.button()
    // (breezehelper.cpp:862 at breeze f0b1d75), stated for `HOVER` (spec §2, `from_state`).
    // Pressed: renderCheckBoxBackground fills `palette.button().darker(sunken ? 110 : 100)`
    // (breezehelper.cpp:862, :42; `sunken` is State_Sunken, breezestyle.cpp:4912), and the hover
    // pen stays over the frame while the pointer presses (breezehelper.cpp:894-907,
    // breezestyle.cpp:4913). A checked box lays its Highlight on that darker fill ([`indicator`],
    // kde-more.md K165); a disabled one keeps its own look. A
    // partial box, enabled or disabled, as a checked one: `CheckPartial` is not `CheckOff`, so the
    // highlight overlay and the highlight frame are drawn (breezehelper.cpp:853-854, :865-869;
    // `State_NoChange` gives `CheckPartial`, breezestyle.cpp:4917-4918; platform-facts.md (§2.5)
    // `disabled_background`).
    let on = WidgetState::CHECKED | WidgetState::INDETERMINATE;
    let indicator = indicator(
        c,
        FRAME_PEN,
        &[WidgetState::CHECKED, WidgetState::INDETERMINATE],
        window_active,
        motion,
    )
    .base([
        PartProp::Corners(Corners::uniform(CHECKBOX_RADIUS)),
        part_focus(roles, INDICATOR_FOCUS_OFFSET, CHECKBOX_FOCUS_RADIUS),
    ])
    .rule(
        RuleSelector::on(WidgetState::HOVER).except(on | WidgetState::DISABLED),
        [fill(c.button_background)],
    )
    .rule(
        RuleSelector::on(WidgetState::PRESSED).except(on | WidgetState::DISABLED),
        [fill(c.checkbox_pressed)],
    )
    .build();
    let mut checkbox = CheckboxWidget::new(
        WidgetOrigin::Native,
        indicator,
        checkmark,
        check_label(c, typography),
        check_container(c, direction, motion),
        CHECKBOX_LABEL_GAP,
        // `checkbox.disabled_opacity`: platform-facts.md (§2.1.6), kde.md D44: 1.0, a disabled
        // check box is drawn in the Disabled group's colours, not faded (breezehelper.cpp
        // `renderCheckBox` at breeze v6.8.4)
        Some(roles.disabled_opacity),
    );
    // `checkbox.checked_fill_alpha`: kde-more.md K208: the checked fill is Highlight laid at
    // `highlightBackgroundAlpha`, `Metrics::Blend_Value`, over the Button fill
    // (breezehelper.cpp `renderCheckBoxBackground` at breeze v6.8.4)
    checkbox.checked_fill_alpha = Some(BLEND_VALUE);
    // `checkbox.hover_line_over`: kde-more.md K211: the hover line is a stroke of its own over the
    // line (breezehelper.cpp `renderCheckBox` at breeze v6.8.4)
    checkbox.hover_line_over = Some(true);
    // `checkbox.check_reveal`: kde-more.md K178 (measured, light at 1; its second run and K318,
    // light and dark at 1 and 2): from unchecked to checked the mark is drawn along its lines and
    // fades in with the fill (coverage 0.10 at 32 ms to 1.00 from 117 ms), from partly checked to
    // checked at once, from unchecked to partly checked only at the end; K52
    checkbox.check_reveal = Some(MarkReveal::DrawnAlong);
    checkbox
}

/// The radio button: [`indicator`] (0.7.2 states no corners for it), a dot
/// in the view's text colour (`checkbox.indicator_color`), [`check_label`],
/// both in [`check_container`].
fn radio(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    direction: Direction,
    window_active: bool,
    motion: KdeMotion,
) -> RadioWidget {
    // `checkbox.indicator_color`: platform-facts.md (§2.5), palette.text(), `[Colors:View]`
    // ForegroundNormal, the checked radio's dot, stated for `CHECKED` (spec §2, `from_state`).
    let dot = RuleBuilder::new(PartStyle::default())
        .base(roles.view.foreground.map(fill))
        .base([
            PartProp::MinSize([Some(RADIO_DOT_SIZE); 2]),
            PartProp::MaxSize([Some(RADIO_DOT_SIZE); 2]),
            // kde-more.md K53, K49: the dot grows from 0 in 100 ms in tenths, and shrinks the same way
            // (breezehelper.cpp `renderRadioButton` at breeze v6.8.4)
            engine_fade(CONTROL_TRANSITION, motion),
        ])
        // `checkbox.indicator_color`: platform-facts.md (§2.5), the checked radio's dot in
        // palette.text() (breezehelper.cpp `renderRadioButton` at breeze v6.8.4)
        .rules(
            roles
                .view
                .foreground
                .map(|_| RuleSelector::on(WidgetState::CHECKED)),
            roles.view.foreground.map(fill),
        )
        // Disabled, the dot in `palette.text()` from the Disabled group (breezehelper.cpp:1059):
        // Disabled `[Colors:View]` ForegroundNormal (platform-facts.md (§2.1.6), KColorScheme 6.31.0).
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(c.view_disabled_foreground)],
        )
        .build();
    // The focus band round the circle, its inner edge the circle's: `drawFocusFrame`'s
    // `innerRadius = innerRect.height() / 2.0` (breezestyle.cpp `Style::drawFocusFrame` at breeze
    // v6.8.4).
    let focus = part_focus(
        roles,
        INDICATOR_FOCUS_OFFSET,
        CHECKBOX_INDICATOR_SIZE / 2.0 + INDICATOR_FOCUS_OFFSET,
    );
    // `hover_background`: platform-facts.md (§2.5), no hover fill, the circle keeps
    // palette.button(), stated for `HOVER` as on the check box. Pressed, unchecked as checked:
    // renderRadioButtonBackground fills `palette.button().darker(sunken ? 110 : 100)`, a checked
    // one laying its Highlight on that ([`indicator`]) (kde-more.md K166, measured;
    // breezehelper.cpp `renderRadioButtonBackground` at breeze v6.8.4).
    // probe FP (`kde-measure/batch/frame-pen-rows.md`): the radio's circle is stroked with the
    // 1.001 pen on a path of radius 7.5, 2.5 inside its 20 px cell, the 16 px box 2 inside it: the
    // path [`RADIO_PATH_INSET`] inside the box (design-pen-inset.md §4.2)
    let indicator = indicator(c, FRAME_PEN, &[WidgetState::CHECKED], window_active, motion)
        .base([focus, PartProp::StrokeInset(RADIO_PATH_INSET)])
        .rule(
            RuleSelector::on(WidgetState::HOVER)
                .except(WidgetState::CHECKED | WidgetState::DISABLED),
            [fill(c.button_background)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED)
                .except(WidgetState::CHECKED | WidgetState::DISABLED),
            [fill(c.checkbox_pressed)],
        )
        .build();
    let mut radio = RadioWidget::new(
        WidgetOrigin::Native,
        indicator,
        dot,
        check_label(c, typography),
        check_container(c, direction, motion),
        CHECKBOX_LABEL_GAP,
        // `radio.disabled_opacity`: platform-facts.md (§2.1.6), kde.md D44: 1.0, a disabled radio
        // button is drawn in the Disabled group's colours, not faded (breezehelper.cpp
        // `renderRadioButton` at breeze v6.8.4)
        Some(roles.disabled_opacity),
    );
    // `radio.checked_fill_alpha`: kde-more.md K208: as the check box's, Highlight laid at
    // `highlightBackgroundAlpha` over the Button fill (breezehelper.cpp
    // `renderRadioButtonBackground` at breeze v6.8.4)
    radio.checked_fill_alpha = Some(BLEND_VALUE);
    // `radio.hover_line_over`: kde-more.md K211: as the check box's (breezehelper.cpp
    // `renderRadioButton` at breeze v6.8.4)
    radio.hover_line_over = Some(true);
    // `radio.dot_reveal`: kde-more.md K179 (measured, light and dark, 1 and 2): both ways the dot
    // drawn at radius 3c and opacity c with the fill's fade (its area c³ within 0.02 where c is
    // 0.37 or more), the line leaving the checked colour in the first frame and taking it with the
    // last; K53
    radio.dot_reveal = Some(DotReveal::BreezeGrow);
    radio
}

/// The fills and lines of an item view's row, as Breeze's
/// `drawPanelItemViewItemPrimitive` draws them for a list's row and a side
/// bar's item: at once, hovered in `hover` with its line `hover_frame`,
/// selected in the selection's colours, lighter under the pointer, and in a
/// view without the focus from the inactive selection colour, a disabled row
/// hovered in the disabled one, which fills a disabled view's selected row;
/// the corners stated only by the rules that draw one.
fn row_highlight<M: Default>(
    c: &SchemeColors,
    roles: &ColorRoles,
    layout: &LayoutMetrics,
    hover: Color,
    hover_frame: Color,
) -> RuleBuilder<PartStyle, PartProp, M> {
    // `L2`: a view without the focus draws its rows from the Inactive group
    // (docs/issues/0004_kde-leftovers-rationale.md, L2), so its hovered row takes the inactive
    // selection colour at the alphas of a focused view's (E5): derived, the outline's measured
    // pixel exact, the fill as Qt's raster lays it, so its measured pixel exact too (the module
    // doc, L2; docs/evidence/breeze-offscreen/2026-12-01/).
    let inactive_highlight = c.selection_unfocused_background;
    let disabled_highlight = c.disabled_highlight;
    let unfocused_selected = WidgetState::SELECTED.union(WidgetState::UNFOCUSED_VIEW);
    let disabled_selected = WidgetState::SELECTED.union(WidgetState::DISABLED);
    // probe FP: a list's and a side bar's row stroked with a pen of 1 on a path of radius 4.5,
    // 1.5005 inside the row, its margin 1 ([`FRAME_PATH_INSET`], [`FRAME_RADIUS`])
    let corners = PartProp::Corners(Corners::uniform(FRAME_RADIUS));
    // A pressed row draws the hovered row's highlight: drawPanelItemViewItemPrimitive reads
    // State_MouseOver, State_Selected, State_Enabled and State_Active, never State_Sunken
    // (breezestyle.cpp:4746-4897, flags :4817-4820 at breeze f0b1d75); the press selects the row.
    let pointer = |states: WidgetState| {
        [
            RuleSelector::on(states.union(WidgetState::HOVER)),
            RuleSelector::on(states.union(WidgetState::PRESSED)),
        ]
    };
    RuleBuilder::new(PartStyle::default())
        // kde-more.md K51: a row's highlight changes at once (breezestyle.cpp
        // `drawPanelItemViewItemPrimitive` at breeze v6.8.4 uses no animation engine)
        .base([
            PartProp::Transition(Some(NO_TRANSITION)),
            PartProp::StrokeInset(FRAME_PATH_INSET),
            // `list.highlight`, `sidebar.item` stroke at rest: kde-more.md K862 (measured): only
            // the selected and the hovered row are drawn, each with its line
            PartProp::Stroke(Stroke::None),
        ])
        .rules(pointer(WidgetState::NONE), [fill(hover), corners.clone()])
        // `list.hover_border_color`: "the 1 px outline of a hovered, unselected row".
        .rules(
            pointer(WidgetState::NONE).map(|s| s.except(WidgetState::SELECTED)),
            [outline(layout, hover_frame)],
        )
        .rules(
            pointer(WidgetState::UNFOCUSED_VIEW),
            [fill(c.list_row_unfocused_hover), corners.clone()],
        )
        // `list.hover_border_color` in a view without the focus: issue #4's L2, E5: the inactive
        // selection at the focused view's outline alpha (breezestyle.cpp
        // `drawPanelItemViewItemPrimitive` at breeze v6.8.4)
        .rules(
            pointer(WidgetState::UNFOCUSED_VIEW).map(|s| s.except(WidgetState::SELECTED)),
            [outline(layout, c.list_row_unfocused_hover_frame)],
        )
        // `list.highlight` on a disabled row, hovered and not selected: kde-more.md K219 (measured
        // on a `KColorCombo`'s list): the Disabled group's Highlight at the hovered row's alphas,
        // in a view with or without the focus; a press adds nothing (breezestyle.cpp
        // `drawPanelItemViewItemPrimitive`, `colorGroup` at breeze v6.8.4)
        .rules(
            pointer(WidgetState::DISABLED).map(|s| s.except(WidgetState::SELECTED)),
            [
                fill(c.list_row_disabled_hover),
                // `list.hover_border_color` on a disabled row: kde-more.md K219 (measured), the
                // hovered row's 1 px outline in the Disabled group's Highlight at 0.8
                outline(layout, c.list_row_disabled_hover_frame),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            // `list.highlight` selected: platform-facts.md (§2.15), the selection's Highlight; its
            // outline 1 px in its own fill's colour (kde.md D38: breezestyle.cpp:4881-4883,
            // `focusColor = color` at alpha 1.0 when selected, at breeze v6.8.2; measured,
            // `docs/evidence/breeze-offscreen/2026-11-13/out_light.txt`).
            [
                fill(roles.selection.background),
                outline(layout, roles.selection.background),
                corners,
            ],
        )
        // `list.highlight` hovered: issue #4's L3: a hovered, selected row is filled with
        // `Highlight.lighter(110)`, its outline the same (breezestyle.cpp
        // `drawPanelItemViewItemPrimitive` at breeze v6.8.4); a view without the focus draws its
        // rows from the Inactive group (L2), whose Highlight is the inactive selection, so its
        // selected row takes that colour, lighter under the pointer.
        .rules(pointer(WidgetState::SELECTED), {
            let hovered = lighter(roles.selection.background, LIST_SELECTED_HOVER_LIGHTER);
            [fill(hovered), outline(layout, hovered)]
        })
        .rule(
            RuleSelector::on(unfocused_selected),
            // `list.highlight` unfocused: issue #4's L2: the Inactive group's Highlight in fill
            // and outline (breezestyle.cpp `drawPanelItemViewItemPrimitive` at breeze v6.8.4)
            [
                fill(inactive_highlight),
                outline(layout, inactive_highlight),
            ],
        )
        // `list.highlight` hovered: issue #4's L2, L3: the inactive selection lighter under the
        // pointer (breezestyle.cpp `drawPanelItemViewItemPrimitive` at breeze v6.8.4)
        .rules(pointer(unfocused_selected), {
            let hovered = c.list_selected_unfocused_hover;
            [fill(hovered), outline(layout, hovered)]
        })
        .rule(
            RuleSelector::on(disabled_selected),
            // `list.highlight` in a disabled view: kde-more.md K222 (measured): the selected row in
            // the Disabled group's Highlight, with or without the view's focus (breezestyle.cpp
            // `drawPanelItemViewItemPrimitive` at breeze v6.8.4)
            [
                fill(disabled_highlight),
                outline(layout, disabled_highlight),
            ],
        )
        .rules(
            pointer(disabled_selected),
            // `list.highlight` in a disabled view, hovered: kde-more.md K222 (measured): that
            // Highlight lighter (breezestyle.cpp `drawPanelItemViewItemPrimitive` at breeze v6.8.4)
            [
                fill(c.list_selected_disabled_hover),
                outline(layout, c.list_selected_disabled_hover),
            ],
        )
}

/// The focus rectangle round an item view's current item, as Breeze's
/// `drawFrameFocusRectPrimitive` draws it for a list's item and a side bar's:
/// on an unselected current item of a focused view alone, a 1 px line 2
/// inside the item's box at the sides and 1 above and below, rounded as the
/// row's highlight, at once; on a disabled item in the Disabled group's
/// colour.
fn item_focus<M: Default>(
    as_read: &SchemeColors,
    layout: &LayoutMetrics,
) -> RuleBuilder<PartStyle, PartProp, M> {
    // kde-more.md K267 (measured 2026-12-22): drawn only while the view has the focus and only on
    // an unselected current item, 2 inside the cell's sides and 1 inside its top and bottom in a
    // list, a tree and a table alike, 1 px, its corners rounded, over a hover box; its colour the
    // Normal group's Window `.lighter(110)`, #23262a in dark, Base #ffffff in light, where nothing
    // shows (breezestyle.cpp `drawFrameFocusRectPrimitive`, breezehelper.cpp `renderFocusRect` and
    // `itemViewItemMargins` at breeze v6.8.4; qcommonstyle.cpp `CE_ItemViewItem` at qtbase
    // v6.12.1); kde-more.md K278 (measured 2026-12-23): the same on KPageView's page list, the
    // side bar's (K167), a `QListView`
    RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Margin(Edges::symmetric(
                LIST_ITEM_FOCUS_MARGIN_VERTICAL,
                LIST_ITEM_FOCUS_MARGIN_HORIZONTAL,
            )),
            PartProp::Corners(Corners::uniform(LIST_ROW_RADIUS)),
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        .rule(
            RuleSelector::on(WidgetState::FOCUSED).except(WidgetState::SELECTED),
            [outline(
                layout,
                lighter(as_read.window_background, LIST_ITEM_FOCUS_LIGHTER),
            )],
        )
        // `list.item_focus` DISABLED: kde-more.md K275 (1), (5) (measured 2026-12-22): drawn on an
        // unselected disabled current item in K267's place, #222528 in dark and #fafcfe in light,
        // K267's rule read in the Disabled group: its Window lightened by
        // `LIST_ITEM_FOCUS_LIGHTER` in Qt's 16 bits, held as `list_selected_disabled_hover` (the
        // Disabled Highlight is the Disabled Window, the factor the same 110), not in 8 bits, which
        // give #222428 in dark (breezestyle.cpp `drawFrameFocusRectPrimitive` at breeze v6.8.4);
        // measured on a list, not on the side bar
        .rule(
            RuleSelector::on(WidgetState::FOCUSED | WidgetState::DISABLED)
                .except(WidgetState::SELECTED),
            [outline(layout, as_read.list_selected_disabled_hover)],
        )
}

/// The colours probe Q32 read in the device row holding a selected alternate row's edge
/// ([`SELECTED_EDGE_FILLS`]), where the view's Base, AlternateBase and selection fills are the ones
/// it read them under; under other colours the colours of probe Q47's shares
/// ([`selected_edge_fills_by_share`]).
fn selected_edge_fills(c: &SchemeColors, roles: &ColorRoles) -> Option<Arc<[SelectedEdgeFill]>> {
    // `list.selected_edge_fills`: kde-more.md K747 (measured, probe Q32): the view's colours the
    // tints were read under, compared with the scheme's, the selection's fill among them
    let laid = [
        c.view_background,
        c.list_alternate_row,
        roles.selection.background,
        c.selection_unfocused_background,
    ]
    .map(|color| u32::from_be_bytes(color.to_srgb8()));
    let Some((_, fills)) = SELECTED_EDGE_FILLS
        .iter()
        .find(|(palette, _)| *palette == laid)
    else {
        // `list.selected_edge_fills` under other colours: kde-more.md K1069 (measured, probe Q47):
        // the selection's fill with the focus and without it, and the alternate row's colour
        return selected_edge_fills_by_share(
            roles.selection.background,
            c.selection_unfocused_background,
            c.list_alternate_row,
        );
    };
    Some(
        fills
            .iter()
            .map(|&(scale, edge, cover, focused, unfocused)| {
                SelectedEdgeFill::new(scale, edge, cover, srgb8(focused), srgb8(unfocused))
            })
            .collect(),
    )
}

/// The colour of the device row holding a selected alternate row's edge at each scale and cover
/// of [`SELECTED_EDGE_SHARES`], from the selection's fill with the view's focus and without it
/// and the alternate row's colour; `None` where one of the three is not opaque, which no probe
/// read.
fn selected_edge_fills_by_share(
    focused: Color,
    unfocused: Color,
    alternate: Color,
) -> Option<Arc<[SelectedEdgeFill]>> {
    let [focused, unfocused, alternate] = [focused, unfocused, alternate].map(Color::to_srgb8);
    if [focused, unfocused, alternate]
        .iter()
        .any(|&[.., alpha]| alpha != u8::MAX)
    {
        return None;
    }
    let mut fills = Vec::with_capacity(SELECTED_EDGE_SHARES.len().saturating_mul(2));
    for &(scale, cover, share) in &SELECTED_EDGE_SHARES {
        let focused = edge_tint(focused, alternate, share)?;
        let unfocused = edge_tint(unfocused, alternate, share)?;
        let edges: &[RowEdge] = if cover > 0.5 {
            &[RowEdge::Top, RowEdge::Bottom]
        } else {
            &[RowEdge::Bottom]
        };
        for &edge in edges {
            fills.push(SelectedEdgeFill::new(
                scale, edge, cover, focused, unfocused,
            ));
        }
    }
    Some(fills.into())
}

/// `fill` plus `share` 255ths of `alternate` less `fill`, each channel rounded to the nearest
/// level, a tie up; opaque.
fn edge_tint(fill: [u8; 4], alternate: [u8; 4], share: u8) -> Option<Color> {
    let kept = u32::from(u8::MAX.checked_sub(share)?);
    let channel = |index: usize| -> Option<u8> {
        let fill = u32::from(*fill.get(index)?);
        let alternate = u32::from(*alternate.get(index)?);
        let sum = fill
            .checked_mul(kept)?
            .checked_add(alternate.checked_mul(u32::from(share))?)?;
        u8::try_from(sum.checked_mul(2)?.checked_add(255)?.checked_div(510)?).ok()
    };
    Some(Color::from_srgb8(
        channel(0)?,
        channel(1)?,
        channel(2)?,
        u8::MAX,
    ))
}

/// The list or table view: the view's background in the default frame
/// (`list.background_color`: platform-facts.md (§2.15), `[Colors:View]`
/// BackgroundNormal, the source of the view role; 0.7.2: `list.border.color`
/// is `defaults.border.color` where unstated), the frame's blank pixel inside
/// its line and no ring with the focus, the line in DecorationFocus instead
/// (kde.md D42, kde-more.md K162); rows counted from the viewport, with the
/// alternate row's fill and Breeze's content padding of a framed view; over
/// them the highlight with Breeze's margins and radius (a table's square), the
/// hovered row's tint and outline,
/// in a view without the focus from the inactive selection colour, and the
/// selection (0.7.2: `list.selection_background` and `selection_text_color`
/// are the selection's where unstated), lighter under the pointer, in a view
/// without the focus the inactive selection with its text; the view's
/// text, which a hovered row keeps (`list.hover_text_color`: "←
/// item_font.color"); headers in Button's colours with their line along
/// the bottom edge and Breeze's margins round the label (kde.md B22), a
/// section over a selected cell pressed. 0.7.2
/// states no row or header height ("sizes to content"). A table shows its
/// grid, no list stripes its rows by default, and the sort arrow points up
/// for an ascending sort (kde-more.md K75, K76, K47), in the header's button
/// mix, 4 after the title's room (K163); a row's icon is
/// `icon_size`, the small icon size, and makes its row 2 higher (K153, K154).
/// A disabled view takes every colour from the Disabled group, whatever its
/// other states (K222). The title of a header section that holds a selected
/// cell is bold, centred by `bold_face` (K248).
#[allow(
    clippy::too_many_arguments,
    reason = "a disabled icon's colour comes from the scheme as read, before a background window's \
              effects, and a bold title's place from the bold face, which the typography does not \
              hold"
)]
fn list(
    c: &SchemeColors,
    as_read: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    bold_face: &Face,
    layout: &LayoutMetrics,
    icon_size: f32,
    motion: KdeMotion,
    direction: Direction,
) -> ListWidget {
    // `list.background_color`: platform-facts.md (§2.15), `[Colors:View]` BackgroundNormal;
    // `list.container` stroke: kde.md D12, U27: the frame's 1 px line in the window's border colour
    // (breezehelper.cpp `renderFrame` at breeze v6.8.4)
    let container = RuleBuilder::with_exclusive(PartStyle::default(), DISABLED_HOVER)
        .base(roles.view.background.map(fill))
        .base(roles.window.border.map(|border| outline(layout, border)))
        // `list.container` shadows: kde.md D14: none, Breeze draws one rounded rectangle
        // (breezehelper.cpp:475-501 at breeze v6.8.2; measured: the pixels beside the frame are
        // the plain window); its corners `Frame_FrameRadius`, 5 (kde.md D13, U25); probe FP: the
        // pen 1 on a path of radius 4.5, [`FRAME_PATH_INSET`] inside the view (K162)
        .base([
            PartProp::Corners(Corners::uniform(FRAME_RADIUS)),
            PartProp::StrokeInset(FRAME_PATH_INSET),
            PartProp::Shadows(None),
        ])
        .base([
            PartProp::Padding(Edges::all(LIST_FRAME_PADDING)),
            // `list.container` focus: kde-more.md K162 (measured 2026-12-15): a focused
            // `QListView`, `QTableView` or `QTreeView` draws no ring, its line alone changes
            PartProp::Focus(None),
            // kde-more.md K50, K49: the frame's line changes in 100 ms in tenths, as a text field's
            engine_fade(CONTROL_TRANSITION, motion),
            flag_fades(motion, &FIELD_FADES),
        ])
        // `list.container` hovered: `kde-measure/design-run-2/` m2 (measured, offscreen Breeze
        // 6.8.4, Qt 6.12.1, a framed `QListView` and `QTableView` under the pointer without the
        // focus, `WA_Hover`): the line #3daee9, at rest #c6c8c9 / #4c4e51; `drawFramePrimitive`
        // takes it from `frameOutlineColor` with `mouseOver`, whose colour is the text field's
        // hovered line, `[Colors:View]` DecorationHover (breezestyle.cpp `drawFramePrimitive`,
        // breezehelper.cpp `frameOutlineColor` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            [outline(layout, c.decoration_hover)],
        )
        // `list.container` focused: kde-more.md K162 (measured 2026-12-15): the line #3daee9 with
        // the focus in all four views; `drawFramePrimitive` takes it from `frameOutlineColor` with
        // `hasFocus`, the text field's function, whose focus colour is the View set's
        // DecorationFocus (kde-more.md K166) (breezestyle.cpp `drawFramePrimitive`,
        // breezehelper.cpp `frameOutlineColor` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::FOCUSED).except(WidgetState::DISABLED),
            [outline(layout, c.accent)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `list.container` disabled: the line from the Disabled group, as a text field's
            // (kde.md B14); `drawFramePrimitive` sets `mouseOver` and `hasFocus` only on an enabled
            // widget and takes `frameOutlineColor` from the widget's own palette group
            // (breezestyle.cpp `drawFramePrimitive`, breezehelper.cpp `frameOutlineColor` at breeze
            // v6.8.4); the fill the Disabled group's Base, kde-more.md K222 (measured)
            [
                fill(c.view_disabled_background),
                outline(layout, c.disabled_frame),
            ],
        )
        .build();
    let alternate = RuleSelector::on(WidgetState::NONE).matcher(ListMatcher {
        variant: None,
        alternate: Some(true),
    });
    let table = RuleSelector::on(WidgetState::NONE).matcher(ListMatcher {
        variant: Some(ListVariant::Table),
        alternate: None,
    });
    // `L4`: a text-only row's content inset from the row's rectangle, the highlight's margin,
    // Breeze's item padding and, left and right, Qt's text margin.
    let row = RuleBuilder::new(PartStyle::default())
        .base([PartProp::Padding(Edges::symmetric(
            LIST_ROW_MARGIN_VERTICAL + LIST_ITEM_PADDING_HEIGHT,
            LIST_ROW_MARGIN_HORIZONTAL + LIST_ITEM_PADDING_WIDTH + LIST_TEXT_MARGIN,
        ))])
        .rule(alternate, [fill(c.list_alternate_row)])
        // `list.row` alternate, DISABLED: kde-more.md K222 (measured in a disabled view): the
        // Disabled group's AlternateBase; a disabled row of an enabled view the same, as Breeze
        // fills it in the row's own group (breezestyle.cpp `drawPanelItemViewItemPrimitive` at
        // breeze v6.8.4), over the view's (qcommonstyle.cpp `drawPrimitive`,
        // `PE_PanelItemViewRow` at qtbase v6.12.1)
        .rule(
            RuleSelector::on(WidgetState::DISABLED).matcher(alternate.matcher),
            [fill(c.list_alternate_row_disabled)],
        )
        // A table's cell: Breeze's item margins doubled and no item padding, the text 6 from the
        // cell's side, the vertical header's rows of 30 (kde-more.md K152).
        .rule(
            table,
            [
                PartProp::Padding(Edges::symmetric(
                    TABLE_CELL_PADDING_VERTICAL,
                    TABLE_CELL_PADDING_HORIZONTAL,
                )),
                PartProp::MinSize([None, Some(TABLE_ROW_HEIGHT)]),
            ],
        )
        .build();
    let unfocused_selected = WidgetState::SELECTED.union(WidgetState::UNFOCUSED_VIEW);
    let hovered_cell = |view: WidgetState| {
        [WidgetState::HOVER, WidgetState::PRESSED].map(|pointer| {
            RuleSelector::on(view.union(pointer))
                .except(WidgetState::SELECTED)
                .matcher(table.matcher)
        })
    };
    // `list.highlight` in a table, hovered and not selected: kde-more.md K217, K449: the pen of 1 on
    // the cell's edge over a fill that covers the whole cell, the clip leaving its inner half
    // (breezestyle.cpp `drawPanelItemViewItemPrimitive`, breezehelper.cpp `renderViewItemPosition`
    // at breeze v6.8.4)
    let cell_line = |color| {
        PartProp::Stroke(Stroke::uniform_aligned(
            TABLE_CELL_PEN_WIDTH,
            color,
            StrokeAlign::Inside,
        ))
    };
    let disabled_selected = WidgetState::SELECTED.union(WidgetState::DISABLED);
    let selected_cell = |states: WidgetState| [RuleSelector::on(states).matcher(table.matcher)];
    let pointer_cell = |states: WidgetState| {
        [WidgetState::HOVER, WidgetState::PRESSED]
            .map(|pointer| RuleSelector::on(states.union(pointer)).matcher(table.matcher))
    };
    // `L4`: the highlight is inset by Breeze's margins; its corners are stated only by the rules
    // that draw one.
    // The list's highlight clipped to its box as whole device pixels: kde-more.md K451 (probe G9:
    // the painter's clip the row less its margin, logical (1, 73, 194, 22) of the viewport,
    // K765), K764 (recomputed from K451's 16 recordings at 0.5 to 2, light and dark:
    // `qt_clip_rect`'s one rounding, halves away from zero, gives all 64 box edges). Those read
    // only the hovered row of an unfocused `QListView`; the clip stands on the highlight's base,
    // so it extends that reading to a focused view's hovered row, the tree view and the selected
    // and pressed rows, which were not read
    let highlight = row_highlight(c, roles, layout, c.list_row_hover, c.list_row_hover_frame)
        .base([
            PartProp::Margin(Edges::symmetric(
                LIST_ROW_MARGIN_VERTICAL,
                LIST_ROW_MARGIN_HORIZONTAL,
            )),
            PartProp::Clip(PartClip::DevicePixelBox),
        ])
        // A table's highlight covers the whole cell with square corners: Breeze insets a
        // `QListView`'s and a `QTreeView`'s by `itemViewItemMargins` and a `QTableView`'s by none
        // (spec §5, the list's `row` and `highlight`; breezestyle.cpp at breeze f0b1d75); measured,
        // kde-more.md K308: a row-selecting table fills each cell of the selected row whole and
        // square, the grid line unchanged, no line of its own, a list 1 inside the cell, rounded.
        // At scale 2 the list's hover box 1 logical px inside the cell, the table's line on the
        // cell's edge, 1 device px (K310: the model's 1 px line and K217's 0.5).
        // A table's cells, not the list rows' 0.5005: probe FP2 recorded Breeze's pen of 1 centred
        // on the cell's edge and clipped to the cell, hovered and selected, so its inner half
        // drawn, 0 to 0.5 inside (K217); probe G8 (K449) and probe Q30 (K734 to K738, at 1.25
        // and 1.5) the clip as a mask of whole device pixels, each edge rounded halves up: a pixel
        // in the mask keeps the pen's and the fill's own coverage, the band beyond the cell's
        // exact edge included where the edge rounds outward (1.25, a left edge at 151.25: the
        // band from 150.625 in pixel 151); a pixel outside gets nothing where it rounds inward
        // (K217 at 0.75: the row the top crosses shows no pen; 1.25, 152.5: pixel 152 untouched).
        .rule(
            table,
            [
                PartProp::Corners(Corners::NONE),
                PartProp::Margin(Edges::ZERO),
                PartProp::StrokeInset(0.0),
                PartProp::Clip(PartClip::DevicePixelBox),
            ],
        )
        .rules(
            hovered_cell(WidgetState::NONE),
            [cell_line(c.list_row_hover_frame)],
        )
        .rules(
            hovered_cell(WidgetState::UNFOCUSED_VIEW),
            [cell_line(c.list_row_unfocused_hover_frame)],
        )
        .rules(
            hovered_cell(WidgetState::DISABLED),
            [cell_line(c.list_row_disabled_hover_frame)],
        )
        // `list.highlight` in a table, selected: kde-more.md K217 and probe FP2: a selected cell's
        // line in its fill's colour, as the list's row (`row_highlight`), half the pen: FP2
        // recorded the selected cell of a focused and of an unfocused view; the hovered and the
        // disabled ones are clipped to the cell as every table cell is (K217).
        .rules(
            selected_cell(WidgetState::SELECTED),
            [cell_line(roles.selection.background)],
        )
        .rules(
            pointer_cell(WidgetState::SELECTED),
            // `list.highlight` in a table, selected and hovered: kde-more.md K217: the selected,
            // hovered row's fill, `Highlight.lighter(110)` (`LIST_SELECTED_HOVER_LIGHTER`), its
            // line half the pen
            [cell_line(lighter(
                roles.selection.background,
                LIST_SELECTED_HOVER_LIGHTER,
            ))],
        )
        .rules(
            selected_cell(unfocused_selected),
            [cell_line(c.selection_unfocused_background)],
        )
        .rules(
            pointer_cell(unfocused_selected),
            [cell_line(c.list_selected_unfocused_hover)],
        )
        .rules(
            selected_cell(disabled_selected),
            [cell_line(c.disabled_highlight)],
        )
        .rules(
            pointer_cell(disabled_selected),
            [cell_line(c.list_selected_disabled_hover)],
        )
        .build();
    // `list.item_font.color`: platform-facts.md (§2.15), `[Colors:View]` ForegroundNormal.
    let item_label = RuleBuilder::new(item_text(label(&typography.body, roles.view.foreground)))
        // `list.hover_text_color`: platform-facts.md (§2.15), "← item_font.color, `[Colors:View]`
        // ForegroundNormal: a hovered row is lettered QPalette::Text", stated for `HOVER` (spec §2,
        // `from_state`), before the rules of the states that replace it.
        .rules(
            roles
                .view
                .foreground
                .map(|_| RuleSelector::on(WidgetState::HOVER)),
            roles.view.foreground.map(TextProp::Color),
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            // `list.selection_text_color`: platform-facts.md (§2.15), ← the selection's text,
            // `[Colors:Selection]` ForegroundNormal
            [TextProp::Color(roles.selection.foreground)],
        )
        .rule(
            RuleSelector::on(unfocused_selected),
            [TextProp::Color(c.selection_unfocused_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.view_disabled_foreground)],
        )
        // `list.item_label` selected in a disabled view: kde-more.md K222 (measured): the Disabled
        // group's HighlightedText, which is its WindowText
        .rule(
            RuleSelector::on(WidgetState::DISABLED.union(WidgetState::SELECTED)),
            [TextProp::Color(c.disabled_text)],
        )
        .build();
    // The header's line in the Disabled group's WindowText at the enabled line's alpha.
    let disabled_header_line = raster_fill(rgba(c.disabled_text), c.frame_contrast as f32);
    let header = RuleBuilder::with_exclusive(PartStyle::default(), PRESSED_HOVER)
        .base([
            fill(c.button_background),
            bottom_line(LIST_HEADER_LINE_WIDTH, c.list_header_separator),
            PartProp::Padding(Edges::new(
                LIST_HEADER_PADDING,
                LIST_HEADER_PADDING,
                LIST_HEADER_PADDING_BOTTOM,
                LIST_HEADER_PADDING,
            )),
            engine_fade(CONTROL_TRANSITION, motion),
            // kde-more.md K200 (measured, design run 8 and c7b on sections never clicked): the
            // section under the pointer fades in over 100 ms and the one it left fades out over
            // 100 ms, from outside the header or from another section; pressed at once
            // (breezestyle.cpp `drawHeaderSectionControl`, breezeheaderviewdata.cpp `updateState`
            // at breeze v6.8.4). Each pass restarts from its end, and of the sections only the
            // one left last fades out (`currentIndexAnimation`, `previousIndexAnimation`
            // `restart()`ed; breezeanimation.h `restart` at breeze v6.8.4; measured, c7b
            // `m5_header_nav.py`)
            flag_fades(
                motion,
                &[breeze_fade(
                    WidgetState::HOVER,
                    WidgetState::NONE,
                    PartStated::FILL,
                    FadeDrawn::Both,
                )
                .restarting()],
            ),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            [fill(c.list_header_hover)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED),
            [fill(c.list_header_pressed)],
        )
        // `list.header` selected: the measurement of 2026-12-15 (`kde-measure/lists-tables/`
        // `views_{light,dark}_x{1,2}.txt` section 3): a section whose column holds a selected cell
        // is drawn pressed, #d6ecf8 / #2d4655: `QTableView` switches `highlightSections` on,
        // `QHeaderView::paintSection` sets `State_On` and Breeze draws it sunken (qtableview.cpp,
        // qheaderview.cpp at qtbase v6.12.1; breezestyle.cpp `drawHeaderSectionControl` at breeze
        // v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            [fill(c.list_header_pressed)],
        )
        // `list.header` in a disabled view: kde-more.md K222 (measured): the Disabled group's Button
        // in every state, under the pointer and over a selected cell too, its line the Disabled
        // WindowText's (breezestyle.cpp `drawHeaderSectionControl` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                fill(c.button_disabled_background),
                bottom_line(LIST_HEADER_LINE_WIDTH, disabled_header_line),
            ],
        )
        .build();
    let header_text = label(&typography.body, Some(c.button_foreground));
    let header_bold = bold_props(&header_text, LIST_HEADER_SELECTED_WEIGHT, bold_face);
    let header_label = RuleBuilder::new(header_text)
        .rule(RuleSelector::on(WidgetState::SELECTED), header_bold)
        // `list.header_label` in a disabled view: kde-more.md K222 (measured): the Disabled group's
        // ButtonText
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.button_disabled_foreground)],
        )
        .build();
    // `list.sort_arrow` colour: kde-more.md K163 (measured 2026-12-15): the strongest pixels
    // #444649 / #dcdddd, K44's colour at rest, the same with the pointer on the section, K47's
    // arrow in the header's button mix (breezestyle.cpp `drawIndicatorHeaderArrowPrimitive` at
    // breeze v6.8.4)
    let sort_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Color(c.combo_arrow),
            IconProp::Size(LIST_SORT_ARROW_SIZE),
            // `list.sort_arrow` stroke width: kde-more.md K42: every Breeze arrow's pen, 1.001;
            // K817 (measured, probe Q37, scale 2: a pixel-exact fit with a pen of 1, square caps,
            // mitred, a fit that cannot tell 1 from 1.001)
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
        ])
        // `list.sort_arrow` in a disabled view: kde-more.md K222 (measured): the same mix from the
        // Disabled group, a disabled combo box's arrow
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.combo_arrow_disabled)],
        )
        .build();
    let item_icon = RuleBuilder::new(IconStyle::default())
        // `list.item_icon` in a disabled view: kde-more.md K224 (measured): as `button.icon`,
        // selected or not
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            disabled_icon(as_read.window_foreground),
        )
        .build();
    let header_separator = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.list_header_separator),
            PartProp::MinSize([Some(LIST_HEADER_SEPARATOR_WIDTH), None]),
        ])
        // `list.header_separator` in a disabled view: kde-more.md K222 (measured): the header's line
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(disabled_header_line)],
        )
        .build();
    // `list.header_rest`: kde-more.md K227 (measured): the header's fill, its line in the group's
    // ButtonText at 0.1, not the sections' WindowText (breezestyle.cpp
    // `drawHeaderEmptyAreaControl` at breeze v6.8.4)
    let header_rest = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.button_background),
            bottom_line(
                LIST_HEADER_LINE_WIDTH,
                raster_fill(rgba(c.button_foreground), LIST_HEADER_REST_LINE_ALPHA),
            ),
        ])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                fill(c.button_disabled_background),
                bottom_line(LIST_HEADER_LINE_WIDTH, c.list_header_rest_disabled_line),
            ],
        )
        .build();
    // `list.item_focus`: kde-more.md K267, K275 (measured 2026-12-22), the rules of `item_focus`
    let item_focus = item_focus(as_read, layout).build();
    let mut list = ListWidget::new(
        WidgetOrigin::Native,
        container,
        row,
        highlight,
        item_label,
        header,
        header_label,
        header_separator,
        c.list_grid,
    );
    // kde-more.md K75: a table's grid is shown by default (qtableview_p.h `showGrid` at qtbase
    // v6.12.1)
    list.grid_shown = Some(true);
    list.grid_width = Some(LIST_GRID_WIDTH);
    // kde-more.md K76: alternate rows are off by default, in Qt Widgets and Kirigami
    // (qabstractitemview.cpp `alternatingColors` at qtbase v6.12.1; DefaultListItemBackground.qml
    // at qqc2-desktop-style v6.33.0)
    list.alternate_rows = Some(false);
    // kde-more.md K47: the sort arrow points up for an ascending sort, `ViewInvertSortIndicator`
    // true by default (breeze.kcfg, breezestyle.cpp `drawIndicatorHeaderArrowPrimitive` at breeze
    // v6.8.4)
    list.ascending_arrow_up = Some(true);
    list.icon_inset = Some(LIST_ICON_INSET);
    list.icon_text_gap = Some(LIST_ICON_TEXT_GAP);
    // `list.icon_size`: kde-more.md K153: the view's `iconSize`, else `PM_SmallIconSize`, the icon
    // theme's small size (kde.md R8), 16 (qabstractitemview.cpp
    // `QAbstractItemView::initViewItemOption` at qtbase v6.12.1; breezestyle.cpp `pixelMetric`,
    // `PM_SmallIconSize` from the parent style, at breeze v6.8.4)
    list.icon_size = Some(icon_size);
    list.icon_room = Some(LIST_ICON_ROOM);
    list.sort_arrow = sort_arrow;
    list.sort_arrow_gap = Some(LIST_SORT_ARROW_GAP);
    list.item_icon = item_icon;
    list.header_rest = header_rest;
    list.item_focus = item_focus;
    list.grid_color_disabled = Some(c.list_grid_disabled);
    // `list.header_align`: kde-more.md K170 (measured 2026-12-15): a `QTableView`'s header centres
    // its title, `defaultAlignment` 132 (AlignHCenter with AlignVCenter), "Head 0" 29 from each
    // side of its 100 (qtableview.cpp, qheaderview.cpp at qtbase v6.12.1)
    list.header_align = Some(TitleAlign::Center);
    // `list.grid_line_after_last_column`, `list.rows_end_at_last_column`: kde-more.md K256
    // (measured 2026-12-22, a 400 x 200 table of three columns of 80, both directions, scales 1 and
    // 2): the grid's vertical line lies on each column's far edge, the last one's too, none on the
    // view's edge; an alternate row's AlternateBase, a selected row's Highlight and the grid's
    // lines end at the last column's far edge and at the last row, the rest of the view Base
    // (qtableview.cpp `QTableView::paintEvent` at qtbase v6.12.1)
    list.grid_line_after_last_column = Some(true);
    list.rows_end_at_last_column = Some(true);
    list.selected_edge_fills = selected_edge_fills(c, roles);
    // `list.header_line_placement`: kde-more.md K721 (measured, probe Q29: above 1 a line on
    // logical column x covers the device pixels whose centre lies in (s (x − 1/2), s (x + 1/2)],
    // cut to the section's device span, at 1.25 to 4, both directions), K454 (measured, probe
    // G10: right to left each section's rect one column right of its mirrored place, at 2 to
    // 0.5), K429 and K458 (measured, probes F5 and H2: below 1 floor(s × c), the separators
    // clipped to their section, the empty rest's line unclipped)
    list.header_line_placement = Some(HeaderLinePlacement::AliasedClipped);
    // `list.header_min_section_size`: kde-more.md K1117 (measured, probe Q56: the header's
    // `minimumSectionSize` 49, an empty label's section 49, at Noto Sans 10 pt, 13 px, scales 1
    // and 0.75, both directions); K1146 (measured, Q56's addendum: 46 under Qt's own default
    // font, so the least size follows the font), so stated at the default font alone
    let body = &typography.body;
    list.header_min_section_size = (&*body.family == FONT_FAMILY
        && body.defined_size == Some(FontSize::Pt(FONT_SIZE_PT))
        && body.size_px == HEADER_MIN_SECTION_FONT_PX
        && body.weight == FONT_WEIGHT
        && body.style == FontStyle::Normal)
        .then_some(HEADER_MIN_SECTION_SIZE);
    // `list.interaction`: kde-more.md K267, K271 to K277, K279, K285 to K298, K300 to K303, K348,
    // K349, K354, K361 to K364, K444, K466 to K469, K474, K500 to K502, K504 to K508, K537 to
    // K554, K569 (measured): the current item, its keys and the pairing of presses of a Qt item
    // view that selects one item
    list.interaction = Some(ListInteraction::QtItemView);
    // `list.item_check`: kde-more.md K822 (measured, probe Q37, a `QListView` with checkable
    // items, light and dark): the box's ink 16 x 16 at x 7, in rows 26 high where a row without
    // one is 24, so 5 above and below it; as amended 2026-12-25 (from K1016's text rect at 29),
    // the text's start 9 after the box's ink. Its sides are stated left to right alone: right to left the probe read no ink of
    // the rows
    let mut item_check = vec![
        PartProp::MinSize([Some(LIST_ITEM_CHECK_SIZE), Some(LIST_ITEM_CHECK_SIZE)]),
        PartProp::MaxSize([Some(LIST_ITEM_CHECK_SIZE), Some(LIST_ITEM_CHECK_SIZE)]),
        PartProp::MarginSides(
            Edges::new(
                LIST_ITEM_CHECK_MARGIN_VERTICAL,
                0.0,
                LIST_ITEM_CHECK_MARGIN_VERTICAL,
                0.0,
            ),
            EdgeFlags::TOP | EdgeFlags::BOTTOM,
        ),
    ];
    if direction == Direction::Ltr {
        item_check.push(PartProp::MarginSides(
            Edges::new(
                0.0,
                LIST_ITEM_CHECK_MARGIN_TEXT,
                0.0,
                LIST_ITEM_CHECK_MARGIN_LEADING,
            ),
            EdgeFlags::LEFT | EdgeFlags::RIGHT,
        ));
    }
    // kde-more.md K1007 (measured, probe Q45, light and dark at 1, light at 2): the box in the check
    // box's colours in every state read: at rest its fill and line, checked or partly checked the
    // Highlight frame on its overlay, the row hovered (the pointer on the text or on the box) the
    // focus colour's line, a disabled row or a disabled view the Disabled group's box, unchanged by
    // the pointer; a selected row's box as an unselected one's. A disabled partly checked box, not
    // read, takes the disabled checked look, as the check box's own model draws it (K1007's rows
    // in the check box's colours). Not read: the box pressed, in a background window, its corners
    let line = |color| {
        PartProp::Stroke(Stroke::uniform_aligned(
            FRAME_PEN,
            color,
            StrokeAlign::Center,
        ))
    };
    item_check.extend([fill(c.button_background), line(c.checkbox_frame)]);
    list.item_check = RuleBuilder::new(PartStyle::default())
        .base(item_check)
        .rules(
            [
                RuleSelector::on(WidgetState::CHECKED),
                RuleSelector::on(WidgetState::INDETERMINATE),
            ],
            [fill(c.checkbox_checked), line(c.selection_background)],
        )
        .rule(RuleSelector::on(WidgetState::HOVER), [line(c.accent)])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(c.button_disabled_background), line(c.disabled_frame)],
        )
        .rules(
            [
                RuleSelector::on(WidgetState::DISABLED | WidgetState::CHECKED),
                RuleSelector::on(WidgetState::DISABLED | WidgetState::INDETERMINATE),
            ],
            [
                fill(c.checkbox_disabled_checked),
                line(c.disabled_highlight),
            ],
        )
        .build();
    // `list.drop_indicator`: kde-more.md K822 (measured, probe Q37, `PE_IndicatorItemViewItemDrop`
    // asked directly, light and dark): a 1 px rectangle on an item, a line between two; as amended
    // 2026-12-25, on `QRect(10, 10, 120, 24)` the ink x 10..130 and y 10..34 at 1 and dev
    // 19..260, 19..68 at 2, the pen centred on the box's edges; between two items, rows 39-40 at
    // 2 round the boundary at 20. Its colour: the text colour, #232629 light and #fcfcfc dark,
    // which K999 (measured, probe Q44) reads in a real drag; the #000000 K822 reads is what the
    // primitive draws when the style is asked directly
    list.drop_indicator = RuleBuilder::new(PartStyle::default())
        .base([PartProp::Stroke(Stroke::uniform_aligned(
            LIST_DROP_INDICATOR_WIDTH,
            c.view_foreground,
            StrokeAlign::Center,
        ))])
        .build();
    list
}

/// The scroll bar: a groove without fill and a handle of exact thicknesses
/// across the bar; the handle at rest is the focused view's handle (spec §5,
/// `S3`) where stated, with 0.7.2's plain handle in a view without the focus,
/// else the plain handle in every view; with the pointer on the bar but off
/// the handle, the handle of `S4` where stated: the focus colour at the factor
/// 1 in the view that has the focus, the window text at the factor 1 in a
/// view without it; the hovered one serves the pressed one too
/// (`scrollbar.thumb_active_color`:
/// platform-facts.md (§2.8), "no pressed colour of its own, the hovered
/// one").
///
/// `S1`: the groove's 1 px line, `Text` at alpha frameContrast, on the bar's
/// own outermost row or column: the top row of a horizontal bar in both
/// directions, the left column of a vertical bar from left to right and the
/// right column from right to left (`Style::drawScrollBarComplexControl`,
/// breezestyle.cpp:8213-8232 at breeze f0b1d75, `QStyle::alignedRect`
/// through `visualAlignment`, qstyle.cpp:2180-2212 and
/// qguiapplication_p.h:176-186 at qtbase v6.11.0; measured from left to right
/// on a vertical bar, docs/evidence/breeze-offscreen/2026-11-13/, and on both
/// bars in both directions, a vertical bar's column `x = 0` from left to
/// right and `x = width - 1` from right to left, a horizontal bar's top row
/// in both, docs/evidence/breeze-offscreen/2026-12-01/). `S2`: the
/// handle's outline, the handle's own colour at alpha frameContrast in every
/// state, inside the handle's box, the fill ending at its centre line
/// (kde-more.md K215): brush and pen draw one path, the handle's rectangle
/// inset by half a pen (`Helper::renderScrollBarHandle`,
/// breezehelper.cpp:1274-1287, `transparentize` :134-139, `strokedRect`
/// :1747-1757 at breeze f0b1d75; measured, the same evidence, and kde.md U39:
/// the handle at columns 7..14, nothing outside): WindowText in a view without the focus,
/// DecorationFocus in the view that has it, DecorationHover on the hovered
/// and the pressed handle (`scrollBarHandleColor`, breezehelper.cpp:277-303);
/// in a disabled view the Disabled group's WindowText in every state
/// (kde-more.md K222).
/// The handle is a pill: its radius is half the least of its width, its
/// length and `ScrollBar_SliderWidth`, the handle's thickness
/// (breezehelper.cpp:1274-1287 at breeze f0b1d75).
fn scrollbar(c: &SchemeColors, direction: Direction, motion: KdeMotion) -> ScrollbarWidget {
    let frame_contrast = c.frame_contrast as f32;
    let line = |color: Color| StrokeSide {
        width: SCROLLBAR_LINE_WIDTH,
        paint: Paint::Solid(raster_fill(rgba(color), frame_contrast)),
    };
    let vertical_line = |color: Color| {
        let (left, right) = match direction {
            Direction::Ltr => (line(color), StrokeSide::default()),
            Direction::Rtl => (StrokeSide::default(), line(color)),
        };
        PartProp::Stroke(Stroke::sides(
            StrokeSide::default(),
            right,
            StrokeSide::default(),
            left,
            StrokeAlign::Inside,
        ))
    };
    let horizontal_line = |color: Color| {
        PartProp::Stroke(Stroke::sides(
            line(color),
            StrokeSide::default(),
            StrokeSide::default(),
            StrokeSide::default(),
            StrokeAlign::Inside,
        ))
    };
    let track = across(
        RuleBuilder::new(PartStyle::default()).base([fill(c.scrollbar_track)]),
        SCROLLBAR_GROOVE_WIDTH,
    )
    .rule(
        RuleSelector::on(WidgetState::NONE).orientation(Orientation::Vertical),
        [vertical_line(c.view_foreground)],
    )
    .rule(
        RuleSelector::on(WidgetState::NONE).orientation(Orientation::Horizontal),
        [horizontal_line(c.view_foreground)],
    )
    // `scrollbar.track` in a disabled view: kde-more.md K222 (measured): the groove's line in the
    // Disabled group's Text (breezestyle.cpp `drawScrollBarComplexControl` at breeze v6.8.4)
    .rule(
        RuleSelector::on(WidgetState::DISABLED).orientation(Orientation::Vertical),
        [vertical_line(c.view_disabled_foreground)],
    )
    .rule(
        RuleSelector::on(WidgetState::DISABLED).orientation(Orientation::Horizontal),
        [horizontal_line(c.view_disabled_foreground)],
    );
    let track = room_at_the_ends(track, SCROLLBAR_ARROW_LENGTH).build();
    let pen = |color: Color| {
        PartProp::Stroke(Stroke::uniform_aligned(
            SCROLLBAR_HANDLE_PEN_WIDTH,
            raster_fill(rgba(color), frame_contrast),
            StrokeAlign::Center,
        ))
    };
    let thumb = across(
        RuleBuilder::with_exclusive(PartStyle::default(), PRESSED_HOVER).base([
            fill(c.scrollbar_thumb_focused.unwrap_or(c.scrollbar_thumb)),
            pen(c.accent),
            // `scrollbar.thumb` corners: probe FP2, one radius of 4.0 on the path, cut across the
            // bar to half the path's width ([`SCROLLBAR_THUMB_PATH_RADIUS`])
            PartProp::Corners(Corners::uniform(SCROLLBAR_THUMB_CORNERS)),
            // `scrollbar.thumb` shadow: none: kde-more.md K215 (measured): the handle is one path
            // with a brush and a pen; K344: the pen's own row the last over the ground
            PartProp::Shadows(None),
            engine_fade(CONTROL_TRANSITION, motion),
            // kde-more.md K199 (measured, design run 8): the pointer on the handle, the view's
            // focus and the pointer on the bar each fade both ways in 100 ms, the handle's hover
            // first (breezestyle.cpp `drawScrollBarSliderControl`, breezehelper.cpp
            // `scrollBarHandleColor` at breeze v6.8.4); the focus is the absence of
            // `UNFOCUSED_VIEW`, which a fade drawn both ways reads the same. The bar's progress
            // multiplies the fill's alpha by `0.7 + 0.3 * progress` over the colour the other two
            // mix, so its fade is layered over theirs and reaches the fill alone (premultiplied
            // `KColorUtils::mix`; the pen's alpha set absolutely by `transparentize`); measured,
            // design run 9 `out_q1_*`: the bilinear product of the four corners within 1.2
            // colour steps of every frame
            flag_fades(
                motion,
                &[
                    breeze_fade(
                        WidgetState::HOVER,
                        WidgetState::NONE,
                        PartStated::FILL.union(PartStated::STROKE),
                        FadeDrawn::Both,
                    ),
                    breeze_fade(
                        WidgetState::UNFOCUSED_VIEW,
                        WidgetState::NONE,
                        PartStated::FILL.union(PartStated::STROKE),
                        FadeDrawn::Both,
                    ),
                    breeze_fade(
                        WidgetState::HOVER_WITHIN,
                        WidgetState::NONE,
                        PartStated::FILL,
                        FadeDrawn::Both,
                    )
                    .layered(),
                ],
            ),
        ]),
        SCROLLBAR_THUMB_WIDTH,
    )
    // `S4` in the view that has the focus: the focus colour at the factor 1, its pen kept.
    .rules(
        c.scrollbar_thumb_focused_bar_hover.map(|_| {
            RuleSelector::on(WidgetState::HOVER_WITHIN).except(WidgetState::UNFOCUSED_VIEW)
        }),
        c.scrollbar_thumb_focused_bar_hover.map(fill),
    )
    // `scrollbar.thumb_color`: platform-facts.md (§2.8), the handle at rest with the pointer off
    // the bar, stated for `UNFOCUSED_VIEW` (spec §2, `from_state`) also where the view with the
    // focus has no handle colour of its own.
    .rule(
        RuleSelector::on(WidgetState::UNFOCUSED_VIEW),
        [fill(c.scrollbar_thumb), pen(c.window_foreground)],
    )
    .rules(
        c.scrollbar_thumb_bar_hover.map(|_| {
            RuleSelector::on(WidgetState::HOVER_WITHIN.union(WidgetState::UNFOCUSED_VIEW))
        }),
        c.scrollbar_thumb_bar_hover.map(fill),
    )
    // The hovered and the pressed handle: DecorationHover, the hover drawn before the focus; at the
    // bar's factor 0.7 without `HOVER_WITHIN`, the end the bar's layered fade mixes from
    // (kde-more.md K199; design run 9, ruling 1), at the factor 1 with it.
    .rules(
        [
            RuleSelector::on(WidgetState::HOVER),
            RuleSelector::on(WidgetState::PRESSED),
        ],
        [
            fill(c.scrollbar_thumb_hover_bar_out),
            pen(c.decoration_hover),
        ],
    )
    .rules(
        [
            RuleSelector::on(WidgetState::HOVER | WidgetState::HOVER_WITHIN),
            RuleSelector::on(WidgetState::PRESSED | WidgetState::HOVER_WITHIN),
        ],
        [fill(c.scrollbar_thumb_hover)],
    )
    // `scrollbar.thumb` in a disabled view: kde-more.md K222 (measured): the idle handle from the
    // Disabled group, its pen too, with the pointer anywhere on the bar, the handle included, at
    // the bar's factor 1 (breezestyle.cpp `drawScrollBarSliderControl`, breezehelper.cpp
    // `scrollBarHandleColor` at breeze v6.8.4)
    .rule(
        RuleSelector::on(WidgetState::DISABLED),
        [fill(c.scrollbar_thumb_disabled), pen(c.disabled_text)],
    )
    .rule(
        RuleSelector::on(WidgetState::DISABLED.union(WidgetState::HOVER_WITHIN)),
        [fill(c.scrollbar_thumb_disabled_bar_hover)],
    )
    .build();
    let mut scrollbar = ScrollbarWidget::new(
        WidgetOrigin::Native,
        track,
        thumb,
        SCROLLBAR_MIN_THUMB_LENGTH,
        SCROLLBAR_OVERLAY,
    );
    // `scrollbar.idle_line_weight`: kde-more.md K199: the pen is the unpremultiplied mix of the
    // idle colour, WindowText at 0.5, and the opaque hover or focus colour, so the opaque end
    // weighs `2 o / (1 + o)` (breezehelper.cpp `scrollBarHandleColor`, `renderScrollBarHandle`
    // at breeze v6.8.4; design run 10 M2, `kde-measure/run10/out_g9_summary.txt`)
    scrollbar.idle_line_weight = Some(SCROLLBAR_IDLE_COLOR_ALPHA);
    // `scrollbar.interaction`: kde-more.md K299, K345, K923 (measured: a press on the groove jumps
    // the handle under the pointer and holds it, Shift, Ctrl, Alt and the middle button the same,
    // the right one a context menu), K212, K345 (measured: the press gives the view the focus where
    // it takes a press's focus), K206, K238, K922 (measured: a held handle stays hovered until the
    // release)
    scrollbar.interaction = Some(ScrollbarInteraction::QScrollBar);
    scrollbar
}

/// The tooltip: the tooltip surface's colours with the default radius, in a
/// line of its own (kde.md B6: `mix(ToolTipBase, ToolTipText, 0.2)`,
/// breezestyle.cpp:4738 at breeze v6.8.2; measured), ToolTip_FrameWidth's
/// padding, Breeze's popup shadow
/// ([`MENU_SHADOW`]) and KWin's fade ([`POPUP_TRANSITION`]).
fn tooltip(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: KdeMotion,
) -> TooltipWidget {
    let mut panel = PartStyle::default();
    // `tooltip.background_color`: platform-facts.md (§2.7), kde.md U14: `[Colors:Tooltip]`
    // BackgroundNormal; `tooltip.border.corner_radius`, `tooltip.border.line_width`: kde.md U25,
    // U27: `Frame_FrameRadius` 5, `PenWidth::Frame` 1; the line kde.md B6:
    // `mix(ToolTipBase, ToolTipText, 0.2)` (breezestyle.cpp:4738 at breeze v6.8.2; measured)
    // probe FP: the tooltip's pen 1 on a path of radius 4.5, [`FRAME_PATH_INSET`] inside the panel
    for prop in roles.tooltip.background.map(fill).into_iter().chain([
        PartProp::Corners(Corners::uniform(FRAME_RADIUS)),
        PartProp::StrokeInset(FRAME_PATH_INSET),
        PartProp::Padding(Edges::symmetric(
            TOOLTIP_PADDING_VERTICAL,
            TOOLTIP_PADDING_HORIZONTAL,
        )),
        PartProp::MaxSize([Some(TOOLTIP_MAX_WIDTH), None]),
        outline(layout, c.tooltip_frame),
        shadows(&MENU_SHADOW),
        fade(POPUP_TRANSITION, motion),
    ]) {
        panel.apply(&prop);
    }
    // `tooltip.font.color`: platform-facts.md (§2.7), `[Colors:Tooltip]` ForegroundNormal in the UI
    // font
    let mut tooltip = TooltipWidget::new(
        WidgetOrigin::Native,
        panel,
        label(&typography.body, roles.tooltip.foreground),
    );
    // kde-more.md K97: it jumps to the next control, the same tip window moved at once
    // (qtooltip.cpp `showText`, `reuseTip`, `placeTip` at qtbase v6.12.1)
    tooltip.glides = Some(false);
    tooltip.exit_transition = Some(transition(POPUP_EXIT_TRANSITION, motion.motion));
    // `tooltip.dismissal`: kde-more.md K98: a click, the wheel, or a change of the focus or the
    // window hides the tooltip at once, and a click, a key, the wheel or a change of the focus
    // ends the quick reshow (qtooltip.cpp `hideTip`, `eventFilter` at qtbase v6.12.1); K930
    // (measured: a key does not hide a shown tooltip), K931 (measured: the reshow counts from the
    // show, a key or a click ends it)
    tooltip.dismissal = Some(TooltipDismissal::QToolTip);
    tooltip
}

/// Whether `font`, the title bar font the system states (`[WM] activeFont`),
/// is KWin's default one, under which the title bar's sizes are stated: Noto
/// Sans 10 pt, upright, at the default weight or bold, which draws the same
/// bar (kde-more.md K1106, K1107, K1111; [`FONT_FAMILY`], [`FONT_SIZE_PT`]).
fn is_kwin_default_title_font(font: &OsFont) -> bool {
    font.family.as_deref() == Some(FONT_FAMILY)
        && font.size == Some(FontSize::Pt(FONT_SIZE_PT))
        && font
            .weight
            .is_none_or(|weight| weight == FONT_WEIGHT || weight == TITLE_FONT_BOLD_WEIGHT)
        && font.style.is_none_or(|style| style == FontStyle::Normal)
}

/// KWin's Breeze title bar's sizes by its title font (kde-more.md K1107 to
/// K1109): the bar's least height; the window icon's box and its margin
/// from the top and the leading side; each minimize, maximize and close
/// button's square and its margin from the top and toward the trailing end;
/// the side border b, which the outermost item of each end stands in by
/// (K1134), where it was read at the bar's s; and whether it is the bar of KWin's default title font at the
/// default button size without side borders, the one bar a maximized window
/// was read under (K988, K1129; review 77, S1: a flag, not the values, which
/// another font's fit can give too).
#[derive(Clone, Copy, Debug, PartialEq)]
struct KwinTitleBar {
    height: f32,
    side: f32,
    margin: f32,
    button_side: f32,
    button_margin: f32,
    border: Option<f32>,
    frame_borders: Option<Edges>,
    default_bar: bool,
}

/// The title bar under KWin's default title font: 28, the box 20 at 4, the
/// buttons 20 at 4, no border (K1106, K952, K1109, K1134; K1107's fit at T
/// 9).
// `window.frame` side borders: kde-more.md K1134 (measured): None 0
const KWIN_DEFAULT_TITLE_BAR: KwinTitleBar = KwinTitleBar {
    height: TITLE_BAR_HEIGHT,
    side: WINDOW_ICON_BOX,
    margin: WINDOW_ICON_MARGIN,
    button_side: CAPTION_BUTTON_SIDE,
    button_margin: CAPTION_BUTTON_MARGIN,
    border: Some(0.0),
    frame_borders: Some(Edges::ZERO),
    default_bar: true,
};

/// The pixel sizes of the title fonts probe Q54 read the "M" height at
/// (kde-more.md K1119, K1120: 6 to 48 px); the fit is taken at no other
/// (review 77, S2).
const TITLE_FONT_MEASURED_PX: std::ops::RangeInclusive<u32> = 6..=48;

/// The display scale probes Q52 and Q54 ran at (kde-more.md K1107, K1119):
/// the only one the title bar's fit from the "M" height was measured at.
const TITLE_BAR_FIT_SCALE: f32 = 1.0;

/// The pixel size KWin's default title font, Noto Sans 10 pt, is drawn at
/// at 96 DPI (kde-more.md K1119: 10 pt at 13 px).
const KWIN_TITLE_FONT_PX: f32 = 13.0;

/// The "M" height T of KWin's default title font (kde-more.md K1107: Noto
/// Sans 10, T 9).
const KWIN_TITLE_FONT_M_HEIGHT: u32 = 9;

/// The font DPI probes Q52, Q54 and Q55 ran at (kde-more.md K1119: px =
/// round(pt · 96 / 72)), the only one the title bar's sizes were read at:
/// a font DPI forced to another (`SystemOverrides::kde_forced_font_dpi`
/// above 0 in an X11 session) states none of them.
const TITLE_FONT_DPI: f32 = 96.0;

/// breezerc's `[Windeco] ButtonSize` as the button's side in half grid
/// units (kde-more.md K1133, probe Q55: B = k g): `ButtonTiny` (or 0) k 1,
/// `ButtonSmall` (1) 1.5, `ButtonDefault` (2) and unset 2, `ButtonLarge` (3)
/// 2.5, `ButtonVeryLarge` (4) 3.5; `ButtonHuge`, `ButtonVeryHuge`,
/// `ButtonOversized`, `Tiny`, `Huge`, 5, 6 and 7 take no effect and leave
/// the default's; `None` for any other value, which was not tried.
fn button_side_halves(value: Option<&str>) -> Option<u32> {
    match value {
        Some("ButtonTiny" | "0") => Some(2),
        Some("ButtonSmall" | "1") => Some(3),
        None | Some("ButtonDefault" | "2") => Some(DEFAULT_BUTTON_SIDE_HALVES),
        Some("ButtonLarge" | "3") => Some(5),
        Some("ButtonVeryLarge" | "4") => Some(7),
        Some(
            "ButtonHuge" | "ButtonVeryHuge" | "ButtonOversized" | "Tiny" | "Huge" | "5" | "6" | "7",
        ) => Some(DEFAULT_BUTTON_SIDE_HALVES),
        Some(_) => None,
    }
}

impl KwinTitleBar {
    /// The title bar of a title font whose "M" is `t` pixels high as Qt
    /// hints it and whose `QFontMetrics::height()` is `height`, under a
    /// button size of `halves` half grid units ([`button_side_halves`]), by
    /// the fit of probes Q52 and Q55 (kde-more.md K1107, K1133, K1135: fits
    /// to their readings, traced in no source): g = 2 · ceil(t / 2),
    /// s = floor(g / 4), the button B = k g; the bar max(B, H) + 4s, H the
    /// font's `height()`, not its `lineSpacing()` (K1154, probe Q60: 17 of
    /// 17 cases, `lineSpacing()` 11), the icon's box and each button B
    /// square with the margin 2s (K1108, K1109); `None` where a figure
    /// leaves 16 bits. The side border is `border.spacings` small spacings s
    /// and the bottom border follows `border.bottom` (K1134, K1136, K1137,
    /// [`side_border`]); both, and so the frame's borders and the outermost
    /// items' margins, are stated where `border` was read at s alone
    /// (`border.measured_at`; review 78, M3).
    fn of_m_height(t: u32, halves: u32, height: f32, border: &SideBorder) -> Option<Self> {
        let g = t.checked_add(1)?.checked_div(2)?.checked_mul(2)?;
        let s = g.checked_div(4)?;
        let pixels = |value: Option<u32>| value.and_then(|v| u16::try_from(v).ok()).map(f32::from);
        let side = pixels(g.checked_mul(halves).and_then(|b| b.checked_div(2)))?;
        let margin = pixels(s.checked_mul(2))?;
        let rows = pixels(s.checked_mul(4))?;
        let measured = border
            .measured_at
            .as_ref()
            .is_none_or(|spacings| spacings.contains(&s));
        let sides = measured
            .then(|| pixels(s.checked_mul(border.spacings)))
            .flatten();
        let bottom = sides.and_then(|sides| match border.bottom {
            BottomBorder::Sides => Some(sides),
            BottomBorder::AtLeastFour => pixels(Some(s.max(4))),
            BottomBorder::SpacingAndThree => pixels(s.checked_add(3)),
        });
        let frame_borders = sides
            .zip(bottom)
            .map(|(sides, bottom)| Edges::new(0.0, sides, bottom, sides));
        let text = if height <= side { side } else { height };
        Some(Self {
            height: text + rows,
            side,
            margin,
            button_side: side,
            button_margin: margin,
            border: sides,
            frame_borders,
            default_bar: false,
        })
    }
}

/// Qt's `QFontMetrics::height()` of the face of `metrics` at the whole pixel
/// size `px`, under slight hinting (the ascent and the descent not rounded
/// to whole pixels, [`qt_metrics`]): the ascent and the descent each
/// rounded, halves up, and summed ([`font_height_px`], K173). KWin lays its
/// title bar by it, not by `lineSpacing()`, where the two differ
/// (kde-more.md K1154, probe Q60: DejaVu Math TeX Gyre, Noto Traditional
/// Nushu and AR PL New Sung Mono at 10 and 14 pt, Qt's leading 1 to 4 and
/// −1, each bar H + 4s).
fn title_font_height(metrics: &FaceLineMetrics, px: f32) -> f32 {
    let face = Face {
        metrics: metrics.clone(),
        whole_metrics: false,
    };
    font_height_px(&face, px)
}

/// The whole pixel size a title font of `size` is drawn at
/// ([`crate::fonts::qt_pixel_size_of_points`], kde-more.md K1119: a point
/// size at round(pt · 96 / 72), halves up; a pixel size as it is), where it
/// lies in [`TITLE_FONT_MEASURED_PX`]; `None` elsewhere and for a pixel
/// size that is not whole.
fn title_font_px(size: FontSize) -> Option<f32> {
    let px = match size {
        FontSize::Pt(points) => crate::fonts::qt_pixel_size_of_points(points)?,
        FontSize::Px(pixels) => {
            if !(pixels.is_finite() && pixels.fract() == 0.0 && pixels >= 0.0) {
                return None;
            }
            u32::try_from(pixels as i64).ok()?
        }
    };
    let px = Some(px).filter(|px| TITLE_FONT_MEASURED_PX.contains(px))?;
    u16::try_from(px).ok().map(f32::from)
}

/// How a window's bottom border follows the small spacing s and its side
/// borders (kde-more.md K1134, K1136, K1137).
#[derive(Clone, Copy, Debug, PartialEq)]
enum BottomBorder {
    /// As wide as the side borders (K1134: `None`, and `Normal` up).
    Sides,
    /// max(s, 4) (K1136: `Tiny`, a fit over s 2 to 6).
    AtLeastFour,
    /// s + 3 (K1137: `NoSides`, a fit over s 2 to 6).
    SpacingAndThree,
}

/// The small spacings probe Q57 read the `Tiny` and `NoSides` borders at
/// (kde-more.md K1136, K1137: s 2 to 6, the bottoms' rules fitted there).
const BOTTOM_BORDER_MEASURED_SPACINGS: std::ops::RangeInclusive<u32> = 2..=6;

/// The small spacings probe Q55 read `Normal`, `Large` and `Oversized` at
/// (kde-more.md K1134: the default font's s 2 and Noto Sans 14's
/// s 3).
const TWO_FONT_MEASURED_SPACINGS: std::ops::RangeInclusive<u32> = 2..=3;

/// The small spacing probe Q55 read `None`, `VeryLarge`, `Huge`,
/// `VeryHuge` and `BorderSizeAuto` false with no size at (kde-more.md
/// K1134: the default font's s 2 alone).
const DEFAULT_FONT_MEASURED_SPACINGS: std::ops::RangeInclusive<u32> = 2..=2;

/// kwinrc's window border size: the side border's width in small spacings
/// s, the bottom border's rule, and the small spacings the two were read
/// at, `None` where no border is drawn whatever s is.
#[derive(Clone, Debug, PartialEq)]
struct SideBorder {
    spacings: u32,
    bottom: BottomBorder,
    measured_at: Option<std::ops::RangeInclusive<u32>>,
}

/// kwinrc's window border size as the side border's width in small
/// spacings s (kde-more.md K1134, probe Q55: b = k s) and the bottom
/// border's rule: `BorderSizeAuto` true or unset (which K1134 read alike)
/// takes no `BorderSize` and draws no border, at every s the title fonts
/// were read at (K1107, K1119, run unset); else `BorderSize` `None` 0, `NoSides` 0 (its bottom
/// s + 3), `Tiny` 1 (its bottom max(s, 4)), `Normal` (and unset, which
/// K1134 read as `Normal`) 2, `Large` 3, `VeryLarge` 4, `Huge` 5, `VeryHuge`
/// 6, `Oversized` 10, each at the small spacings it was read at alone
/// ([`BOTTOM_BORDER_MEASURED_SPACINGS`], [`TWO_FONT_MEASURED_SPACINGS`],
/// [`DEFAULT_FONT_MEASURED_SPACINGS`]; review 78, M3); `None` for any other
/// value, which was not read.
fn side_border(auto: Option<bool>, size: Option<&str>) -> Option<SideBorder> {
    let border = |spacings, bottom, measured_at| {
        Some(SideBorder {
            spacings,
            bottom,
            measured_at: Some(measured_at),
        })
    };
    if auto.is_none_or(|auto| auto) {
        return Some(SideBorder {
            spacings: 0,
            bottom: BottomBorder::Sides,
            measured_at: None,
        });
    }
    match size {
        Some("None") => border(0, BottomBorder::Sides, DEFAULT_FONT_MEASURED_SPACINGS),
        Some("NoSides") => border(
            0,
            BottomBorder::SpacingAndThree,
            BOTTOM_BORDER_MEASURED_SPACINGS,
        ),
        Some("Tiny") => border(
            1,
            BottomBorder::AtLeastFour,
            BOTTOM_BORDER_MEASURED_SPACINGS,
        ),
        None => border(2, BottomBorder::Sides, DEFAULT_FONT_MEASURED_SPACINGS),
        Some("Normal") => border(2, BottomBorder::Sides, TWO_FONT_MEASURED_SPACINGS),
        Some("Large") => border(3, BottomBorder::Sides, TWO_FONT_MEASURED_SPACINGS),
        Some("VeryLarge") => border(4, BottomBorder::Sides, DEFAULT_FONT_MEASURED_SPACINGS),
        Some("Huge") => border(5, BottomBorder::Sides, DEFAULT_FONT_MEASURED_SPACINGS),
        Some("VeryHuge") => border(6, BottomBorder::Sides, DEFAULT_FONT_MEASURED_SPACINGS),
        Some("Oversized") => border(10, BottomBorder::Sides, TWO_FONT_MEASURED_SPACINGS),
        Some(_) => None,
    }
}

/// KWin's title bar under `system` and `ctx`, where its sizes are known: the
/// font DPI not forced to another than [`TITLE_FONT_DPI`]
/// (`SystemOverrides::kde_forced_font_dpi`: Plasma applies it on X11 alone,
/// `SystemOverrides::kde_x11_session`, and a value absent, of 0 or below or
/// no number forces none, docs/platform-facts.md §1.3.7), a side border Q55 read
/// ([`side_border`]; K1134, K1136, K1137), breezerc's `ButtonSize` one Q55 read
/// ([`button_side_halves`]), side borders only at the default button size
/// (Q55 read them at no other), and a `[WM] activeFont` the reader read (one
/// it refused is not known to be the default,
/// `SystemOverrides::kde_title_bar_font_unread`). Under KWin's default title
/// font or none written at the default button size without side borders,
/// [`KWIN_DEFAULT_TITLE_BAR`], and with them its fit with the border; else the
/// fit ([`KwinTitleBar::of_m_height`]) from the font's "M" height, the default
/// font's 9 or the one the reader computed
/// (`SystemOverrides::kde_title_font_m_height`, K1119 to K1123), at a pixel
/// size Q54 read ([`title_font_px`]), and its heights from its line metrics,
/// only where it was measured: the title font's hint style
/// (`SystemOverrides::kde_title_font_hinting` alone, as the reader merges
/// kdeglobals' into it; the system's is the UI font's, review 78, MINOR 1)
/// unread or slight, the antialiasing unread or greyscale (Q54 ran fontconfig's slight
/// hinting with greyscale antialiasing, `rgba` unset; review 77, S3), and the
/// display's scale known and [`TITLE_BAR_FIT_SCALE`]. `None` everywhere
/// else.
fn kwin_title_bar(system: Option<&SystemOverrides>, ctx: &ThemeContext) -> Option<KwinTitleBar> {
    let Some(s) = system else {
        return Some(KWIN_DEFAULT_TITLE_BAR);
    };
    let forced_dpi = s.kde_x11_session == Some(true)
        && s.kde_forced_font_dpi
            .as_deref()
            .and_then(|dpi| dpi.parse::<f32>().ok())
            .is_some_and(|dpi| dpi > 0.0 && dpi != TITLE_FONT_DPI);
    if forced_dpi || s.kde_title_bar_font_unread {
        return None;
    }
    let border = side_border(
        s.kde_decoration_border_size_auto,
        s.kde_decoration_border_size.as_deref(),
    )?;
    let halves = button_side_halves(s.kde_decoration_button_size.as_deref())?;
    let bordered = border.spacings != 0 || border.bottom != BottomBorder::Sides;
    if bordered && halves != DEFAULT_BUTTON_SIDE_HALVES {
        return None;
    }
    let default_font = s
        .title_bar_font
        .as_ref()
        .is_none_or(is_kwin_default_title_font);
    let default_height = || title_font_height(&FONT_FACE, KWIN_TITLE_FONT_PX);
    if default_font && halves == DEFAULT_BUTTON_SIDE_HALVES {
        if !bordered {
            return Some(KWIN_DEFAULT_TITLE_BAR);
        }
        return KwinTitleBar::of_m_height(
            KWIN_TITLE_FONT_M_HEIGHT,
            halves,
            default_height(),
            &border,
        );
    }
    let rendering = s.text_rendering.as_ref();
    let slight = s
        .kde_title_font_hinting
        .is_none_or(|hinting| hinting == FontHinting::Slight);
    let greyscale = rendering
        .and_then(|rendering| rendering.antialiasing)
        .is_none_or(|antialiasing| antialiasing == Antialiasing::Grayscale);
    let measured_scale = ctx
        .display_scale
        .is_some_and(|scale| scale == TITLE_BAR_FIT_SCALE);
    if !(slight && greyscale && measured_scale) {
        return None;
    }
    let (t, height) = if default_font {
        (KWIN_TITLE_FONT_M_HEIGHT, default_height())
    } else {
        let font = s.title_bar_font.as_ref()?;
        let metrics = font.line_metrics.as_ref().filter(|m| usable_face(m))?;
        let px = title_font_px(font.size?)?;
        (s.kde_title_font_m_height?, title_font_height(metrics, px))
    };
    KwinTitleBar::of_m_height(t, halves, height, &border)
}

/// The button size unset or `ButtonDefault`, in half grid units: 2g
/// (kde-more.md K1133; [`button_side_halves`]).
const DEFAULT_BUTTON_SIDE_HALVES: u32 = 4;

/// Where `caption_layout` places `kind`: whether at its leading end, and its margin
/// toward that end, `margin` (2s), or `border + margin` (b + 2s) where it is
/// the end's outermost item (kde-more.md K1131, K1134: every item 2s from
/// its neighbours, the outermost b + 2s from the frame's edge; the leading
/// list's first item and the trailing list's last are outermost). `None`
/// where `caption_layout` holds `kind` at neither end or at both, at places
/// whose margins differ (one outermost, one not, with side borders), or as
/// an outermost item where `border` is not known.
fn caption_side_margin(
    caption_layout: &CaptionLayout,
    kind: CaptionButtonKind,
    margin: f32,
    border: Option<f32>,
) -> Option<(bool, f32)> {
    let margins = |items: &[CaptionButtonKind], outermost: Option<usize>| -> Vec<Option<f32>> {
        items
            .iter()
            .enumerate()
            .filter(|(_, item)| **item == kind)
            .map(|(at, _)| {
                if Some(at) == outermost {
                    border.map(|border| border + margin)
                } else {
                    Some(margin)
                }
            })
            .collect()
    };
    let leading = margins(&caption_layout.leading, Some(0));
    let trailing = margins(
        &caption_layout.trailing,
        caption_layout.trailing.len().checked_sub(1),
    );
    let (at_leading, margins) = match (leading.is_empty(), trailing.is_empty()) {
        (false, true) => (true, leading),
        (true, false) => (false, trailing),
        _ => return None,
    };
    let first = (*margins.first()?)?;
    margins
        .iter()
        .all(|other| *other == Some(first))
        .then_some((at_leading, first))
}

/// The percentage a hovered close button in the active window scales its
/// negative colour's HSV value by (kde-more.md K1151, probe Q60:
/// `QColor::lighter(150)`).
const CLOSE_HOVER_LIGHTER: u32 = 150;

/// The factor, in percent, a pressed close button divides its negative
/// colour's HSV value by (kde-more.md K1151, probe Q60:
/// `QColor::darker(200)`).
const CLOSE_PRESSED_DARKER: u32 = 200;

/// A hovered close button's fill in the active window, from the negative
/// colour `n` (kde-more.md K1151, probe Q60: n.lighter(150), 168 of 168
/// readings with the other two rules; K1125: #ff98a2 from #da4453):
/// [`qcolor_value_scaled`] with the value times 150 / 100, a translucent
/// `n`'s alpha kept (K1243, K1244).
fn close_hover_active(n: Color) -> Option<Color> {
    qcolor_value_scaled(n, |value| {
        value.checked_mul(CLOSE_HOVER_LIGHTER)?.checked_div(100)
    })
}

/// A pressed close button's fill, from the negative colour `n`, active and
/// inactive (kde-more.md K1151, probe Q60: n.darker(200); K1126: #6d2229
/// from #da4453): [`qcolor_value_scaled`] with the value times 100 / 200, a
/// translucent `n`'s alpha kept (K1243, K1244).
fn close_pressed(n: Color) -> Option<Color> {
    qcolor_value_scaled(n, |value| {
        value.checked_mul(100)?.checked_div(CLOSE_PRESSED_DARKER)
    })
}

/// The colour `n` with its HSV value scaled by `scale`, as Qt's
/// `QColor::lighter` and `darker` give it: each 8-bit channel c widened to
/// 16 bits (c · 257); the saturation (max − min) / max · 65535 and the hue
/// in hundredths of a degree, each worked out in single precision and
/// rounded half up; the value `scale(max)`, the part above 65535 taken off
/// the saturation; back to the channels in single precision (the sector's
/// v, v (1 − s), v (1 − s f), v (1 − s (1 − f)), s over 65535), each
/// rounded half up and narrowed to 8 bits by the nearest c / 257. The form
/// is written from Qt's own results, not from its source (D10): it gives
/// each of the 2197 colours of `tests/fixtures/qt-qcolor-lighter-darker.txt`
/// (PySide6 6.12.1) for lighter(150) and darker(200), where the same
/// arithmetic in double precision misses 26. A translucent `n` keeps its
/// alpha (kde-more.md K1243, K1244, measured, probe Q74, light and dark: a
/// negative 0,128,0 at alpha 128 lit as #00c000 and #004000 at alpha 128
/// over the bar, the alpha measured being 128).
fn qcolor_value_scaled(n: Color, scale: impl Fn(u32) -> Option<u32>) -> Option<Color> {
    const FULL: u32 = u16::MAX as u32;
    // No platform value: 65535 / 255, the factor from 8 bits to 16.
    const WIDEN: u32 = 257;
    let [r, g, b, a] = n.to_srgb8();
    let single = |v: u32| u16::try_from(v).ok().map(f32::from);
    let rounded = |x: f32| u32::try_from((f64::from(x) + 0.5).floor() as i64).ok();
    let [r, g, b] = [r, g, b].map(|c| u32::from(c).saturating_mul(WIDEN));
    let max = r.max(g).max(b);
    let delta = max.saturating_sub(r.min(g).min(b));
    let full = single(FULL)?;
    let mut saturation = if max == 0 {
        0
    } else {
        rounded(single(delta)? / single(max)? * full)?
    };
    let hue = if delta == 0 {
        None
    } else {
        let [rf, gf, bf, df] = [single(r)?, single(g)?, single(b)?, single(delta)?];
        let sector = if max == r {
            (gf - bf) / df
        } else if max == g {
            2.0 + (bf - rf) / df
        } else {
            4.0 + (rf - gf) / df
        };
        let mut centi = sector * 6000.0;
        if centi < 0.0 {
            centi += 36000.0;
        }
        rounded(centi)?.checked_rem(36000)
    };
    let mut value = scale(max)?;
    if value > FULL {
        saturation = saturation.saturating_sub(value.saturating_sub(FULL));
        value = FULL;
    }
    let wide = match hue.filter(|_| saturation != 0) {
        None => [value; 3],
        Some(centi) => {
            let at = single(centi)? / 6000.0;
            let whole = at.floor();
            let f = at - whole;
            let s = single(saturation)? / full;
            let v = single(value)?;
            let p = v * (1.0 - s);
            let q = v * (1.0 - s * f);
            let t = v * (1.0 - s * (1.0 - f));
            let channels = match whole as i64 {
                0 => [v, t, p],
                1 => [q, v, p],
                2 => [p, v, t],
                3 => [p, q, v],
                4 => [t, p, v],
                5 => [v, p, q],
                _ => return None,
            };
            let [r, g, b] = channels.map(rounded);
            [r?, g?, b?]
        }
    };
    let [r, g, b] = wide.map(|c| {
        let nearest = c
            .checked_mul(2)?
            .checked_add(WIDEN)?
            .checked_div(2 * WIDEN)?;
        u8::try_from(nearest).ok()
    });
    Some(Color::from_srgb8(r?, g?, b?, a))
}

/// The foreground's alpha over the bar on a pressed minimize, maximize or
/// restore button (kde-more.md K1126: a fit per reading 0.299 to 0.305 over
/// 12 readings; 0.30 reproduces each within 1 per channel); times the
/// foreground's own alpha where it has one (K1243, K1244, probe Q74: a title
/// text at alpha 128 pressed at 0.15 within 1).
const CAPTION_BUTTON_PRESSED_ALPHA: f32 = 0.30;

/// The window's chrome, in the active window or, where `active` is false,
/// in an inactive one: the frame in the window's background with the large
/// radius, in the decoration's line, active or inactive (kde.md B16:
/// `mix(Header background, Text, frameContrast)`, breezedecoration.cpp:478-481
/// at breeze v6.8.2), with KWin's shadow, its alphas halved in an inactive
/// window ([`WINDOW_SHADOW`], [`WINDOW_INACTIVE_SHADOW`]); maximized or full
/// screen, square, with neither line nor shadow (kde-more.md K105:
/// breezedecoration.cpp `bordersFor`, `recalculateBorders`, `paintTitleBar`
/// at breeze v6.8.4; kwin window.cpp `wantsShadowToBeRendered`); the title
/// bar in the Header set's colours, square when maximized; the title in the title font `font`
/// (0.7.2: `window.title_bar_font` is `defaults.font` where unstated), in
/// the Header set's text in an active window where the system states it
/// and in the inactive title colour in an inactive one; the title bar draws
/// no line at its foot (kde-more.md K914). The main window's tools area, a
/// block in the Header colour ([`bar_background`]), which the bars show, with
/// the tools area's line at its foot, is the window's own paint (K950, K951).
/// The title bar's least height, the window icon's box and size with its
/// margin from the top and the leading side, and the minimize, maximize and
/// close buttons' square with its margin from the top and toward the
/// trailing end are `bar`'s ([`kwin_title_bar`]: 28, 20 and 4 under KWin's
/// default title font, Noto Sans 10, K914, K952, K1109; under another title
/// font or button size the fit from its "M" height, K1107 to K1109, K1119
/// to K1123, K1133 to K1135), each item's margin toward the end of the
/// caption layout that holds it, the outermost's b + 2s with side borders
/// (K1131, K1134); the restore button the maximize button's under the
/// default font and button size alone (K1129); none of them where `bar` is
/// `None`. The maximized window's bar is 28 high under the default title
/// font at the default button size without side borders alone (K988; under
/// another it was not read). The caption layout is the system's, else a
/// default kwinrc's, the window's icon leading (K915, K952), both laid
/// out in the title bar's direction `direction`
/// (`ThemeContext::title_bar_direction`), as the bar mirrors with KWin's own
/// locale and not with the application's direction (K972); a monochrome
/// icon's ink (K970; without a Header group K1143, K1144); the
/// buttons' hover and press looks and their glyphs' colours, with no fade
/// (K1124 to K1128).
#[allow(
    clippy::too_many_arguments,
    reason = "the scheme's inputs, the title font and KWin's title bar by it, the window's state and direction, and the system's caption layout with whether it was read"
)]
fn window(
    c: &SchemeColors,
    roles: &ColorRoles,
    font: &TextStyle,
    bar: Option<KwinTitleBar>,
    layout: &LayoutMetrics,
    active: bool,
    direction: Direction,
    caption_layout: Option<CaptionLayout>,
    caption_layout_unread: bool,
) -> WindowChrome {
    let mut frame = PartStyle::default();
    let mut frame_maximized = PartStyle::default();
    let (line, layers) = if active {
        (c.title_bar_frame, &WINDOW_SHADOW)
    } else {
        (c.title_bar_inactive_frame, &WINDOW_INACTIVE_SHADOW)
    };
    // `window.background_color`: platform-facts.md (§2.2), ← `defaults.background_color`, the
    // Window set's BackgroundNormal
    if let Some(background) = roles.window.background.map(fill) {
        frame.apply(&background);
        frame_maximized.apply(&background);
    }
    // The outline mixes the title bar's colour with the View set's text (kde.md B16,
    // [`derive_s_3_2`]): where the system's colours leave either unknown, not stated, the preset's
    // not standing in
    let [active_bar_unread, inactive_bar_unread] = c.title_bar_unread;
    let bar_unread = if active {
        active_bar_unread
    } else {
        inactive_bar_unread
    };
    if !(bar_unread || c.view_foreground_unread) {
        // `window.border.line_width`: platform-facts.md (§2.2), kde.md U27: `PenWidth::Frame` 1
        // (breezemetrics.h:25 at breeze v6.8.2); the line kde.md B16
        frame.apply(&quick_line(layout.border_width, line));
    }
    // `window.border.corner_radius`: platform-facts.md (§2.2), kde.md U26: the window's radius, 5
    // (breeze.h:29, breezedecoration.cpp:875 at breeze v6.8.2)
    for prop in [
        PartProp::Corners(Corners::uniform(layout.corner_radius_lg)),
        shadows(layers),
    ] {
        frame.apply(&prop);
    }
    for prop in [
        PartProp::Stroke(Stroke::None),
        PartProp::Corners(Corners::NONE),
        PartProp::Shadows(None),
    ] {
        frame_maximized.apply(&prop);
    }
    // K1235 (measured, probe Q73, light and dark): under an invalid Window ForegroundNormal KWin
    // draws the minimize, maximize and restore glyphs and fills not at all and, with the inactive
    // effects off, the title black; the title's colour the system's alone there, none with the
    // effects on (not measured)
    let [active_invalid, inactive_invalid] = c.title_text_invalid;
    let [active_invalid_ink, inactive_invalid_ink] = c.invalid_title_ink;
    let (title_bar_fill, title_color, invalid_title) = if active {
        let color = if active_invalid {
            active_invalid_ink
        } else {
            c.title_bar_foreground
        };
        (c.title_bar_background, color, active_invalid)
    } else {
        let color = if inactive_invalid {
            inactive_invalid_ink
        } else {
            Some(c.title_bar_inactive_foreground)
        };
        (c.title_bar_inactive_background, color, inactive_invalid)
    };
    // A title bar's background or text the system's colours leave unknown (an unread value, or an
    // invalid one with the inactive effects on; not measured): not stated, the preset's not
    // standing in; the text's as under an invalid title text whose colour is not stated
    let [active_text_unread, inactive_text_unread] = c.title_text_unread;
    let text_unread = if active {
        active_text_unread
    } else {
        inactive_text_unread
    };
    let title_bar_fill = (!bar_unread).then_some(title_bar_fill);
    let title_color = title_color.filter(|_| !text_unread);
    let invalid_title = invalid_title || text_unread;
    let mut title_bar = PartStyle::default();
    if let Some(bar_fill) = title_bar_fill {
        title_bar.apply(&fill(bar_fill));
    }
    // `window.title_bar` stroke: kde-more.md K914 (measured, kwin_wayland 6.8.4 --virtual, default
    // kwinrc, scale 1, light and dark, active and inactive): every row of the title bar is its
    // fill; the line under it, #b9bbbd / #535659, is the `QMainWindow`'s own first row, the tools
    // area's line below
    title_bar.apply(&PartProp::Stroke(Stroke::None));
    let mut title_bar_maximized = title_bar.clone();
    // `window.title_bar` least height: `bar`'s, [`TITLE_BAR_HEIGHT`] under KWin's default title
    // font (K1106, K1107: Noto Sans 14 draws 40, 2g + 4s); the maximized bar's under that font
    // at the default button size without side borders alone (K988, K1129), as no maximized window
    // was read under another, also where another font's fit gives the same 28 (review 77, S1)
    if let Some(bar) = bar {
        title_bar.apply(&PartProp::MinSize([None, Some(bar.height)]));
    }
    let default_bar = bar.is_some_and(|bar| bar.default_bar);
    if default_bar {
        title_bar_maximized.apply(&PartProp::MinSize([None, Some(TITLE_BAR_HEIGHT)]));
    }
    // kde-more.md K105: corners 0 on the title bar of a maximized window too
    // (breezedecoration.cpp `paintTitleBar` at breeze v6.8.4); K988 (measured, probe Q44, a
    // window maximized under KWin, light and dark, active and inactive; as corrected 2026-12-25):
    // the title bar 28 high and square, its fill the normal window's, #dee0e2 / #292c30 active,
    // #eff0f1 / #202326 inactive; the frame the screen's, no border and no shadow, the client from
    // row 28, the window's own fill to its last row; K1050, K1051 (measured, the desktop pass on a
    // real session): the same look, the frame what the output leaves free (less a panel's rows at
    // its foot), the title bar 28 high
    title_bar_maximized.apply(&PartProp::Corners(Corners::NONE));
    // `window.tools_area`: kde-more.md K950 (measured, probe Q42, light and dark, 1 and 2): the
    // `QMainWindow`'s own paint, a Header-coloured block under its top bars and a 1 px line at its
    // foot, #b9bbbd / #535659, aliased, the bars' own grabs drawing no line; K951 (measured): the
    // same line in an inactive window; K914 (measured): the line under the title bar; kde.md B21:
    // the tools area's last row (breezestyle.cpp `Style::drawWidgetPrimitive`,
    // breezetoolsareamanager.cpp `toolsAreaRect` at breeze v6.8.4), B17: the block's inactive
    // colour (measured M2, the inactive tool bar, which paints nothing of its own, K950), R9: the
    // window's fill where Breeze draws no tools area, the line drawn either way ([`bar_background`])
    let mut tools_area = PartStyle::default();
    if let Some(background) = bar_background(c, active) {
        tools_area.apply(&fill(background));
    }
    // The line mixes the Header set's background and text: where the system's colours leave either
    // unknown or the background translucent, not stated ([`header_line_known`])
    if header_line_known(c, active) {
        tools_area.apply(&bottom_line(TOOLBAR_BORDER_WIDTH, c.toolbar_border));
    }
    // `window.caption_button(WindowIcon)`: kde-more.md K952 (measured, as corrected 2026-12-25):
    // the icon's 20 x 20 box at (4, 4) of a left-to-right title bar; K972 (measured, probe Q43, as
    // corrected): with KWin in C.UTF-8 the same whatever the application's direction, with KWin in
    // he_IL or ar_EG the box at x 616..635 of 640, 4 from the right edge, rows 4..23; both laid out
    // in the title bar's direction; K1108 (measured, probe Q52): under another title font 2g square
    // at (2s, 2s)
    let window_icon =
        || RuleSelector::on(WidgetState::NONE).matcher(Some(CaptionButtonKind::WindowIcon));
    // KWin's own caption layout (kde-more.md K915, K952, K972, K986: see `window.caption_layout`)
    let kwin_layout = CaptionLayout::new(
        Arc::from([CaptionButtonKind::WindowIcon]),
        Arc::from([
            CaptionButtonKind::Minimize,
            CaptionButtonKind::Maximize,
            CaptionButtonKind::Close,
        ]),
    );
    let caption_layout = caption_layout.or_else(|| (!caption_layout_unread).then_some(kwin_layout));
    // `window.caption_button(WindowIcon | Minimize | Maximize | Close)` sizes and margins:
    // kde-more.md K1109 (measured, probe Q52): each button 2g square, 2s below the bar's top and 2s
    // before the next button or the frame's trailing edge, at the trailing end of the title bar's
    // direction (K972); 20 and 4 under KWin's default title font ([`CAPTION_BUTTON_SIDE`],
    // [`CAPTION_BUTTON_MARGIN`]); K1131 (measured, probe Q55): under any kwinrc layout every drawn
    // item B square at the top 2s, 2s from its neighbours on either side and the outermost 2s from
    // the frame's edge, so each item's margin lies toward the end that holds it, the icon's too;
    // K1134: the outermost item of each end b + 2s in with side borders b; K1130: the minimize and
    // close input areas stepped at the button's box. The size and the top margin where `bar` is
    // known (K1107 to K1111, K1119 to K1123, K1133); the side's where the layout places the kind
    // at one end, at places of one margin ([`caption_side_margin`]). K1129 (measured, probe Q55, a
    // window maximized under the default font and button size): the restore button at the
    // maximize button's place, B square at the top 2s, where `bar` is that one alone
    let margin_of = |top: f32, side: Option<(bool, f32)>| match side {
        None => PartProp::MarginSides(Edges::new(top, 0.0, 0.0, 0.0), EdgeFlags::TOP),
        Some((leading, margin)) if leading == (direction == Direction::Ltr) => {
            PartProp::MarginSides(
                Edges::new(top, 0.0, 0.0, margin),
                EdgeFlags::TOP | EdgeFlags::LEFT,
            )
        }
        Some((_, margin)) => PartProp::MarginSides(
            Edges::new(top, margin, 0.0, 0.0),
            EdgeFlags::TOP | EdgeFlags::RIGHT,
        ),
    };
    let mut caption_button = RuleBuilder::new(PartStyle::default());
    if let Some(bar) = bar {
        let placed = [
            (CaptionButtonKind::WindowIcon, CaptionButtonKind::WindowIcon),
            (CaptionButtonKind::Minimize, CaptionButtonKind::Minimize),
            (CaptionButtonKind::Maximize, CaptionButtonKind::Maximize),
            (CaptionButtonKind::Close, CaptionButtonKind::Close),
            (CaptionButtonKind::Restore, CaptionButtonKind::Maximize),
        ];
        for (kind, place) in placed {
            if kind == CaptionButtonKind::Restore && !bar.default_bar {
                continue;
            }
            let (side, margin) = if kind == CaptionButtonKind::WindowIcon {
                (bar.side, bar.margin)
            } else {
                (bar.button_side, bar.button_margin)
            };
            let along = caption_layout
                .as_ref()
                .and_then(|order| caption_side_margin(order, place, margin, bar.border));
            caption_button = caption_button.rule(
                RuleSelector::on(WidgetState::NONE).matcher(Some(kind)),
                [
                    PartProp::MinSize([Some(side), Some(side)]),
                    PartProp::MaxSize([Some(side), Some(side)]),
                    margin_of(margin, along),
                ],
            );
        }
    }
    // `window.caption_button(Minimize | Maximize | Restore | Close)` HOVER and PRESSED: kde-more.md
    // K1124 (measured, probe Q55, light and dark, active and inactive, B 10 to 49): a filled circle
    // 0.9 B across centred in the button's box, no outline (its size `WindowIconRule::
    // KWinDecoration`'s, the corners here a pill); K1125: hovered, minimize, maximize and restore
    // the foreground, opaque, close #ff98a2 in the active window and #da4453 in the inactive one;
    // K1126: pressed, the foreground at 30 % over the bar, close #6d2229, active and inactive, the
    // look kept while the press is held off the button; K1127: no fade, every change in the next
    // frame. The foreground (#232629 / #fcfcfc) is the Header and the Window set's
    // ForegroundNormal alike in both schemes read, the inactive Header's too; K1207, K1208, K1210
    // (measured, probe Q69, light and dark, Header's ForegroundNormal unlike Window's) separate
    // them: the title's text, Header's in the active window, the inactive title's in an inactive
    // one, `[Colors:Header][Inactive]`'s through the inactive effects where they are on; K1213 to
    // K1216 (measured, probe Q71, light and dark, without that subgroup): Header's own in both,
    // through the effects over Header's background where they are on, the glyphs at rest in it
    // too; the title's colour as read, the Header set's text where no title colour was read (the
    // preset's own; review 83, MINOR 2); K1170
    // (measured, probe Q62, light and dark): with the Header groups the Button set's text, `[WM]
    // activeForeground` and a missing Window ForegroundInactive change nothing, nor `[WM]` with
    // the effects on (K1211). K1150 (measured, probe Q60): the close colours come from
    // `[Colors:Header][Inactive] ForegroundNegative` n in the active window too, the Window,
    // Header, Button and View sets' and `[WM]`'s keys changing nothing; K1151, K1165, K1166
    // (probe Q62: darker(200), not floor(n / 2)): hovered active n.lighter(150), hovered inactive
    // n, pressed n.darker(200) ([`close_hover_active`], [`close_pressed`]); stated where the
    // system states n, by the title bars' source ([`OsColors::kde_title_bar_inactive_negative`]:
    // K1152, K1167 to K1169, K1187, K1189, K1191; the built-in values K1225 to K1227, K1232,
    // K1233, K1236, K1237, probe Q73; none for an invalid one, K1235), through the inactive
    // effects under the Window set's and the Header set's ([`lay_close_negative_effects_over`],
    // K1190, K1207 to K1209, K1232, K1233, K1237;
    // K1213 to K1215: without `[Colors:Header][Inactive]` the Header group's own key, over its
    // background).
    // K1152, without both Header groups and with
    // a `[WM]` one: minimize hovered #232629 and pressed #a9acae over the bar #e3e5e7 in the
    // active window, #707d8a and #c9ced2 over #eff0f1 in an inactive one: the foreground and its
    // 30 % over the bar as above; K1191 (probe Q66, light and dark, the inactive effects on and a
    // `[WM]` group whose keys differ from the Window set's) separates the keys: `[WM]
    // activeForeground` and `inactiveForeground`, as written, each where stated, the Window and
    // Button sets' text and the effects changing nothing. K1167 (probe Q62, light) and K1187
    // (probe Q66, dark), with neither Header group nor `[WM]`: the title's text, the Window set's
    // ForegroundNormal; in an inactive window the inactive title's text, `[Colors:Window]
    // [Inactive]`'s where the file has it (K1188) and through the inactive effects where they are
    // on (K1190); the press the same 30 % over the bar (K1192: within 1 over 11 schemes, maximize
    // and restore as minimize). Without the subgroup alone, the inactive window's the active
    // one's (#a6a8ab over Header's #dee0e2), as the inactive Header keys are then
    let title_ink = if c.header_group {
        Some(Some(if active {
            c.title_bar_foreground.unwrap_or(c.header_foreground)
        } else {
            c.title_bar_inactive_foreground
        }))
    } else {
        c.wm_title_foregrounds
            .map(|[active_ink, inactive_ink]| if active { active_ink } else { inactive_ink })
    };
    // K1235: under an invalid Window ForegroundNormal no foreground (`invalid_title` above)
    let foreground = title_ink
        .unwrap_or_else(|| {
            c.title_bar_foreground.map(|ink| {
                if active {
                    ink
                } else {
                    c.title_bar_inactive_foreground
                }
            })
        })
        .filter(|_| !invalid_title);
    let close_colors = c.close_negative.and_then(|n| {
        let lit = close_hover_active(n)?;
        let hover = if active { lit } else { n };
        Some((hover, close_pressed(n)?))
    });
    let pill = PartProp::Corners(Corners {
        radius: CornerRadius::Pill,
        curve: CornerCurve::Circular,
    });
    let lit_kinds = [
        CaptionButtonKind::Minimize,
        CaptionButtonKind::Maximize,
        CaptionButtonKind::Restore,
    ];
    let button_kinds = [
        CaptionButtonKind::Minimize,
        CaptionButtonKind::Maximize,
        CaptionButtonKind::Restore,
        CaptionButtonKind::Close,
    ];
    let on =
        |state: WidgetState, kind: CaptionButtonKind| RuleSelector::on(state).matcher(Some(kind));
    let caption_button = caption_button
        .rules(
            button_kinds.map(|kind| on(WidgetState::NONE, kind)),
            [
                PartProp::Transition(Some(NO_TRANSITION)),
                PartProp::Fades(None),
                // `window.caption_button` stroke: kde-more.md K1124 (measured): the filled circle
                // has no outline; K1128 (measured): at rest the glyph alone
                PartProp::Stroke(Stroke::None),
            ],
        )
        .rules(
            lit_kinds
                .into_iter()
                .filter(|_| foreground.is_some())
                .map(|kind| on(WidgetState::HOVER, kind).except(WidgetState::DISABLED)),
            foreground
                .map(|fg| [fill(fg), pill.clone()])
                .into_iter()
                .flatten(),
        )
        .rules(
            lit_kinds
                .into_iter()
                .filter(|_| foreground.is_some())
                .map(|kind| on(WidgetState::PRESSED, kind).except(WidgetState::DISABLED)),
            foreground
                .map(|fg| {
                    [
                        fill(translucent(fg, CAPTION_BUTTON_PRESSED_ALPHA * fg.a)),
                        pill.clone(),
                    ]
                })
                .into_iter()
                .flatten(),
        )
        .rules(
            close_colors.map(|_| {
                on(WidgetState::HOVER, CaptionButtonKind::Close).except(WidgetState::DISABLED)
            }),
            close_colors
                .map(|(hover, _)| [fill(hover), pill.clone()])
                .into_iter()
                .flatten(),
        )
        .rules(
            close_colors.map(|_| {
                on(WidgetState::PRESSED, CaptionButtonKind::Close).except(WidgetState::DISABLED)
            }),
            close_colors
                .map(|(_, pressed)| [fill(pressed), pill.clone()])
                .into_iter()
                .flatten(),
        )
        .build();
    // `window.caption_icon(WindowIcon)` size: kde-more.md K952 (measured, as corrected 2026-12-25):
    // an icon at least as large drawn at 20, under KWin's default title font (K1106); under another
    // at its box, 2g (K1108, Q42's 64 px pattern read in the box), where `bar` is known alone;
    // colour: K970 (measured, probe Q43, as corrected): a
    // monochrome theme icon's ink the Header set's ForegroundNormal, its Inactive group's in an
    // inactive window (#232629 light, #fcfcfc dark; `cfg-lightmark` #2828fa active, #fafa28
    // inactive), the inactive one being the inactive title's colour (kde.md D35), both the title's
    // text as the caption buttons take it above; kde-more.md
    // K1143 (measured, probe Q58, a virtual KWin on marked schemes, light and dark): with no Header group
    // and a `[WM]` one, `[WM] activeForeground`, its `inactiveForeground` in an inactive window,
    // each where stated; K1144: with neither, the Window set's ForegroundNormal in both states;
    // K953: a colour icon in its own colours
    // (K1235: under an invalid title text not read, none)
    let icon_ink = title_ink
        .unwrap_or(Some(c.window_foreground))
        .filter(|_| !invalid_title);
    let icon_props: Vec<IconProp> = bar
        .map(|bar| IconProp::Size(bar.side))
        .into_iter()
        .chain(icon_ink.map(IconProp::Color))
        .collect();
    // `window.caption_icon(Minimize | Maximize | Restore | Close)` colour: kde-more.md K1128
    // (measured, probe Q55): the glyphs in the foreground at rest, the inactive window's the same,
    // where the foreground is stated above; K1125, K1126: hovered and pressed in the title bar's
    // own fill (its fully covered pixels the bar's colour, over every bar colour read), read with
    // the fill under it alone, so stated where the kind's fill is (review 78, M2); K1127: no fade.
    // The rest and the lit minimize, maximize and restore glyphs read under a Header group alone
    // (K1152 read the fills alone without one); the lit close glyph wherever the close fills are
    // stated: K1164 (read by core round 81 from Q60's and Q62's captures, 264 of them) the X's
    // centre the bar's colour at 0.93 to 0.96 coverage under every n, active and inactive, light
    // and dark, without the inactive Header group, and without both Header groups with and
    // without `[WM]` (K1164 light; K1193, probe Q66: the state's bar fill over the disc at 0.92
    // to 1 in eleven schemes without both Header groups, light and dark, the `[Colors:Window]
    // [Inactive]` subgroup's, the effects' and `[WM]`'s bars among them)
    let glyph_foreground = foreground.filter(|_| c.header_group);
    let lit_glyph = |kind: CaptionButtonKind| match kind {
        CaptionButtonKind::Close => close_colors.is_some(),
        _ => c.header_group && foreground.is_some(),
    };
    // A lit glyph over a bar the system leaves unknown: neither the bar's colour nor the rest's;
    // a disabled button's is not lit, under the pointer either
    let at_rest = |kind: CaptionButtonKind| {
        if lit_glyph(kind) && title_bar_fill.is_none() {
            vec![
                on(WidgetState::NONE, kind).except(WidgetState::HOVER | WidgetState::PRESSED),
                on(WidgetState::DISABLED, kind),
            ]
        } else {
            vec![on(WidgetState::NONE, kind)]
        }
    };
    let caption_icon = RuleBuilder::new(IconStyle::default())
        .rules((!icon_props.is_empty()).then(window_icon), icon_props)
        .rules(
            button_kinds.into_iter().flat_map(at_rest),
            glyph_foreground
                .map(IconProp::Color)
                .into_iter()
                .chain([IconProp::Fades(None)]),
        )
        .rules(
            button_kinds
                .into_iter()
                .filter(|&kind| lit_glyph(kind) && title_bar_fill.is_some())
                .flat_map(|kind| {
                    [WidgetState::HOVER, WidgetState::PRESSED]
                        .map(|state| on(state, kind).except(WidgetState::DISABLED))
                }),
            title_bar_fill.map(IconProp::Color),
        )
        .build();
    // An invalid title text whose colour the system does not state: the title's colour unstated,
    // not the UI font's
    let mut title_label = label(font, title_color);
    if invalid_title && title_color.is_none() {
        title_label.stated = title_label.stated.difference(TextStated::COLOR);
    }
    let mut chrome = WindowChrome::new(
        WidgetOrigin::Native,
        None,
        frame,
        frame_maximized,
        title_bar,
        title_bar_maximized,
        tools_area,
        title_label,
        caption_button,
        caption_icon,
    );
    // `window.tools_area_placement`: kde-more.md K950, K951 (measured, probe Q42): the line at the
    // foot of the menu bar and the top tool bars, on row 0 with neither
    chrome.tools_area_placement = Some(ToolsAreaPlacement::QtMainWindow);
    // `window.window_icon_rule`: kde-more.md K952 (measured: a larger icon scaled to the box, a
    // smaller one centred at its own size, active and inactive alike), K953 (measured: with no icon
    // set, the freedesktop icon `wayland`)
    chrome.window_icon_rule = Some(WindowIconRule::KWinDecoration);
    // `window.frame_borders`: kde-more.md K1134 (measured, probe Q55): no borders with
    // `BorderSizeAuto` true or unset, or `None`; the sides k s, the bottom the sides' from `Normal`
    // up; K1136, K1137 (measured, probe Q57, s 2 to 6): `Tiny`'s bottom max(s, 4), `NoSides`'
    // s + 3, the sides 1 s and 0; K1138: every border pixel the bar's fill; where `bar` is known
    // and the border size was read at its s alone ([`side_border`]; review 78, M3)
    chrome.frame_borders = bar.and_then(|bar| bar.frame_borders);
    // kde-more.md K106: a window tiled to any edge keeps its shadow and squares all four corners:
    // `isTiled` is true for any touched edge, the radii stay 0 and the frame is a plain rectangle
    // (breezedecoration.cpp `recalculateBorders`, `paint` at breeze v6.8.4; kwin
    // decoratedwindow.cpp `adjacentScreenEdges`)
    chrome.tiled = Some(TiledFrame::new(true, true));
    // `window.fullscreen_title_bar`: kde-more.md K107: a full-screen window has no decoration at
    // all: no title bar, no line, no corners, no shadow
    chrome.fullscreen_title_bar = Some(false);
    // `window.caption_layout`: kde-more.md K915 (measured, kwin_wayland 6.8.4 --virtual, default
    // kwinrc, scale 1, light and dark, active and inactive): the window's icon at the leading end,
    // the caption centred, minimise, maximise and close at the trailing end; K952 (measured): the
    // icon the leading end's only item; K972 (measured, probe Q43): read in the title bar's
    // direction, from right to left close, maximise and minimise from the left; K986 (measured,
    // probe Q44): the keys unset lay M / IAX, this layout; the user's kwinrc layout where the
    // reader read one (`reader::kde::caption_layout`); none where the reader found a layout it
    // could not read (`SystemOverrides::caption_layout_unread`), which K986 shows KWin draws as
    // the user wrote it, not as this one
    chrome.caption_layout = caption_layout;
    // `window.title_align`: kde-more.md K915 (measured, default kwinrc): the caption's ink 256 to
    // 381 of a window 640 wide, its middle; K1051 (measured): the same in a maximized window
    chrome.title_align = Some(TitleAlign::Center);
    chrome
}

/// A text field, single-line (`input`) or multi-line (`text_area`), with
/// its own `padding` and least height `min_height`: the view's background
/// and text in the default frame (0.7.2: `input.border` is
/// `defaults.border` where unstated, and `text_area.border`'s colour, width,
/// radius and shadow are `input.border`'s), no shadow, the placeholder in
/// `[Colors:View]` ForegroundInactive; the outline in `[Colors:View]`
/// DecorationHover under the pointer and DecorationFocus with the focus,
/// which wins (platform-facts.md (§2.4), `focus_border_color`: "takes
/// precedence over hover"); disabled, the disabled view's background and
/// text (0.7.2: `input.disabled_opacity` is `defaults.disabled_opacity` where
/// unstated). Its text is laid at the line height and the line gap of `line`,
/// a single-line field's without one, in the `text_box` of
/// [`field_text_box_px`] where it has one. Its helper text is the body
/// font's ([`helper_text`]) in the window's inactive text colour. The
/// field's focus indicator is `focus`.
#[allow(
    clippy::too_many_arguments,
    reason = "the two fields differ in padding, least height, text line, text box, caret and focus"
)]
fn input(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    padding: Edges,
    min_height: Option<f32>,
    line: (f32, Option<f32>),
    text_box: Option<(f32, f32)>,
    caret_typing: CaretTyping,
    focus: PartProp,
    motion: KdeMotion,
) -> InputWidget {
    let field = RuleBuilder::with_exclusive(PartStyle::default(), DISABLED_HOVER)
        .base([fill(c.view_background), PartProp::Padding(padding), focus])
        .base(min_height.map(|height| PartProp::MinSize([None, Some(height)])));
    // probe FP: the line edit's pen 1 on a path of radius 4.5, [`FRAME_PATH_INSET`] inside the
    // widget ([`FRAME_RADIUS`])
    let field = field_frame(field, c, roles, layout, motion)
        .base([
            flag_fades(motion, &FIELD_FADES),
            PartProp::StrokeInset(FRAME_PATH_INSET),
            PartProp::Corners(Corners::uniform(FRAME_RADIUS)),
        ])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `input.disabled_background`: platform-facts.md (§2.4), Disabled `[Colors:View]`
            // BackgroundNormal; the outline from the Disabled group (kde.md B14:
            // breezehelper.cpp:144 at breeze v6.8.2; measured).
            [
                fill(c.view_disabled_background),
                outline(layout, c.disabled_frame),
            ],
        )
        .build();
    // Hovered and pressed, the text as at rest: QLineEdit::paintEvent letters it
    // `pal.text().color()` in every state (qlineedit.cpp:1985 at qtbase v6.12.0).
    let mut text = label(&typography.body, Some(c.view_foreground));
    (text.line_height, text.line_gap) = line;
    // `input.text` baseline: kde-more.md K240 (measured): counted from the centre of the text's box
    if let Some((_, offset)) = text_box {
        text.centre_baseline = Some(offset);
    }
    let text = RuleBuilder::new(text)
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
            ],
            [TextProp::Color(c.view_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.view_disabled_foreground)],
        )
        .build();
    // `input.placeholder` baseline: kde-more.md K240 (measured): centred in the same box by its own
    // unrounded height, the body's (a - d) / 2 from the box's centre. `text_area.placeholder`
    // baseline, line gap: kde-more.md K1302 (measured): every line where the text's stands, 5.046875
    // and 0 at the default font, so as the text's own
    let placeholder = TextStyle {
        centre_baseline: typography.body.centre_baseline,
        line_gap: line.1,
        ..TextStyle::default()
    };
    let placeholder = RuleBuilder::new(placeholder)
        .base([TextProp::Color(c.placeholder)])
        // `input.placeholder` and `text_area.placeholder` DISABLED: kde-more.md K223 (measured)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.placeholder_disabled)],
        )
        .build();
    // `input.helper_text`, `text_area.helper_text` colour: kde-more.md K229 (measured): Kirigami's
    // `disabledTextColor`, the Window set's ForegroundInactive, from the Disabled group in a
    // disabled field, the colour of a disabled segment's label (FormTextFieldDelegate.qml at
    // kirigami-addons v1.16.2; plasmadesktoptheme.cpp `syncColors` at kirigami v6.33.0)
    let helper_text = RuleBuilder::new(helper_text(&typography.body))
        .base([TextProp::Color(c.window_foreground_muted)])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.segment_disabled_foreground)],
        )
        .build();
    let mut input = InputWidget::new(
        WidgetOrigin::Native,
        field,
        text,
        placeholder,
        helper_text,
        // `input.disabled_opacity`: platform-facts.md (§2.1.6), kde.md D44, B14: 1.0, a disabled
        // field is drawn in the Disabled group's colours, not faded
        Some(roles.disabled_opacity),
    );
    // `input.text_box_height`: kde-more.md K240 (measured)
    input.text_box_height = text_box.map(|(height, _)| height);
    // `input.interaction`, `text_area.interaction`: kde-more.md K264, K270 (measured: Escape
    // ignored by the line edit, the text edits `QPlainTextEdit` and `QTextEdit` and the spin box),
    // K243 (measured: the spin box's keys, ends and selection), K246 (measured: the text at the
    // side of its own direction, a text area's alike)
    input.interaction = Some(InputInteraction::QLineEdit);
    input.caret_typing = Some(caret_typing);
    input
}

/// `input` as a spin box's field too, which the wheel steps (K243): Breeze's
/// step buttons, one column at
/// the trailing end, up above down (kde-more.md K161), their arrows in the
/// view's arrow colour, DecorationHover with the pointer on that button,
/// pressed as hovered, the Disabled group's arrow colour at the bound and in
/// a disabled spin box, the pointer on it or not (K46, measured); the hover
/// colour fading both ways (K203).
fn step_buttons(mut input: InputWidget, c: &SchemeColors, motion: KdeMotion) -> InputWidget {
    // `input.step_arrow`: kde-more.md K46 (measured 2026-12-15, offscreen Breeze 6.8.4, Qt
    // 6.12.1): at rest #444749 / #d9dada; the pointer on an arrow that arrow alone in hoverColor(),
    // `[Colors:View]` DecorationHover, #3daee9 (the View set's measured where View, Button and
    // Window differ: core C8b `kde-measure/c8b/out_q2_sets_x1.txt`); pressed the same, the focus without the pointer as
    // at rest; at the bound arrowColor() of the Disabled group, #b5b6b7 / #555658, kept under the
    // pointer, as the hover needs the step enabled (breezestyle.cpp `renderSpinBoxArrow` at breeze
    // v6.8.4); K42's pen
    input.step_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(SPIN_BOX_ARROW_SIZE),
            IconProp::Color(c.spin_arrow),
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
            // kde-more.md K203 (measured, design run 9 `out_q2_*`): the hover colour of the arrow
            // under the pointer fades both ways in 100 ms in tenths, turned round, the arrow left
            // fading out as the other fades in; no change on Tab, press or release; at the bound
            // the Disabled colour at once, and a bound left under the pointer fades from the rest
            // colour to the hover (breezestyle.cpp `renderSpinBoxArrow`: `enabled &= !atLimit`,
            // `spinBoxEngine` at breeze v6.8.4)
            icon_fades(
                motion,
                &[breeze_fade(
                    WidgetState::HOVER | WidgetState::PRESSED,
                    WidgetState::DISABLED,
                    IconStated::COLOR,
                    FadeDrawn::Both,
                )],
            ),
        ])
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
            ],
            [IconProp::Color(c.decoration_hover)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.spin_arrow_disabled)],
        )
        .build();
    input.step_buttons = Some(SPIN_BOX_STEP_BUTTONS);
    // `input.wheel_steps`: kde-more.md K243 (measured): a notch is a step, without the focus too,
    // which the wheel gives the box, and the wheel stays taken at the range's end
    // (qabstractspinbox.cpp `wheelEvent` at qtbase v6.12.1)
    input.wheel_steps = Some(true);
    input
}

/// `input` as a password field: Breeze's mask character, shown at once
/// (kde-more.md K823).
fn password_field(mut input: InputWidget) -> InputWidget {
    // `input.password_mask`, `input.password_reveal_ms`: kde-more.md K823 (measured, probe Q37,
    // the style hints): the mask U+25CF, its delay 0, a typed character masked at once
    input.password_mask = Some(PASSWORD_MASK);
    input.password_reveal_ms = Some(PASSWORD_REVEAL_MS);
    input
}

/// The line edit frame onto `builder`: the line, the corners, no shadow,
/// its transition, and the hovered, pressed and focused lines, the text
/// field's and the breadcrumb bar's (kde-more.md K125: "line, corners, hover
/// and focus as `input.field`").
fn field_frame<M: Default>(
    builder: RuleBuilder<PartStyle, PartProp, M>,
    c: &SchemeColors,
    roles: &ColorRoles,
    layout: &LayoutMetrics,
    motion: KdeMotion,
) -> RuleBuilder<PartStyle, PartProp, M> {
    builder
        // `input.border.color`, `input.border.line_width`: platform-facts.md (§2.4), ← the
        // defaults' border, kde.md U1, U27: the window's border colour in `PenWidth::Frame` 1
        // (breezehelper.cpp `frameOutlineColor` at breeze v6.8.4)
        .base(roles.window.border.map(|border| outline(layout, border)))
        // `input.border.corner_radius`: platform-facts.md (§2.4), ← the default radius, kde.md
        // U25: `Frame_FrameRadius` 5
        .base([
            corners(layout),
            // `input.border.shadow_enabled`: platform-facts.md (§2.4): no shadow
            PartProp::Shadows(None),
            // kde-more.md K50, K49: the hover and focus line in 100 ms in tenths.
            engine_fade(CONTROL_TRANSITION, motion),
        ])
        // `input.hover_border_color`: platform-facts.md (§2.4), `[Colors:View]` DecorationHover;
        // pressed, the hovered outline: the line edit frame reads State_MouseOver and
        // State_HasFocus only, no State_Sunken (breezestyle.cpp:4065-4066, :3991-3992 at breeze
        // f0b1d75), and frameOutlineColor gives hoverColor under the pointer
        // (breezehelper.cpp:142-168); once the press gives the field the focus, the focused
        // outline.
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [outline(layout, c.decoration_hover)],
        )
        // `input.focus_border_color`: platform-facts.md (§2.4), `[Colors:View]` DecorationFocus,
        // which takes precedence over hover (breezehelper.cpp `frameOutlineColor` at breeze
        // v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::FOCUSED),
            [outline(layout, c.accent)],
        )
}

/// The hyperlink, Kirigami's `LinkButton` (kde.md D10, D11, B18: the
/// choice (a)): no background, at rest or hovered; the UI font in the link
/// colour, underlined while enabled (0.7.2: `link.font` is `defaults.font`
/// with `defaults.link_color` where unstated), visited in the visited
/// colour, hovered in the link colour (0.7.2: `link.hover_text_color` is
/// `link.font.color` where unstated), pressed in the link colour darkened
/// (`Qt.darker`), disabled in the Disabled group's text colour and not
/// underlined (templates/LinkButton.qml:66, :73, :87-88,
/// controls/LinkButton.qml:12 at kirigami v6.31.0).
fn link(c: &SchemeColors, roles: &ColorRoles, typography: &Typography) -> LinkWidget {
    let container = RuleBuilder::new(PartStyle::default())
        .base([fill(LINK_BACKGROUND)])
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            [fill(LINK_BACKGROUND)],
        )
        .build();
    // `link.font.color`: platform-facts.md (§2.28), `ForegroundLink`, Kirigami's `normalColor`
    // (templates/LinkButton.qml:66 at kirigami v6.31.0)
    let label = RuleBuilder::with_exclusive(
        label(&typography.body, Some(roles.link)),
        DISABLED_PRESSED_HOVER,
    )
    .base([TextProp::Decoration(TextDecoration {
        kind: LINK_DECORATION,
        color: None,
        thickness: None,
    })])
    // `link.visited_text_color`: platform-facts.md (§2.28), `[Colors:View]` ForegroundVisited
    .rules(
        roles
            .link_visited
            .map(|_| RuleSelector::on(WidgetState::VISITED)),
        roles.link_visited.map(TextProp::Color),
    )
    // `link.hover_text_color`: platform-facts.md (§2.28), ← `font.color`: Kirigami's `LinkButton`
    // changes nothing on hover (templates/LinkButton.qml:66, :73 at kirigami v6.31.0)
    .rule(
        RuleSelector::on(WidgetState::HOVER),
        [TextProp::Color(roles.link)],
    )
    .rule(
        RuleSelector::on(WidgetState::PRESSED),
        [TextProp::Color(c.link_pressed)],
    )
    .rule(
        RuleSelector::on(WidgetState::DISABLED),
        [
            TextProp::Color(c.disabled_text),
            TextProp::Decoration(TextDecoration {
                kind: DecorationKind::None,
                color: None,
                thickness: None,
            }),
        ],
    )
    .build();
    LinkWidget::new(WidgetOrigin::Native, container, label)
}

/// `builder` with the exact `thickness` across its part: the width of a
/// vertical part, the height of a horizontal one.
fn across(
    builder: RuleBuilder<PartStyle, PartProp>,
    thickness: f32,
) -> RuleBuilder<PartStyle, PartProp> {
    builder
        .rule(
            RuleSelector::on(WidgetState::NONE).orientation(Orientation::Vertical),
            [
                PartProp::MinSize([Some(thickness), None]),
                PartProp::MaxSize([Some(thickness), None]),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::NONE).orientation(Orientation::Horizontal),
            [
                PartProp::MinSize([None, Some(thickness)]),
                PartProp::MaxSize([None, Some(thickness)]),
            ],
        )
}

/// The line round a slider's or a progress bar's groove in `color`, inside
/// its box, the fill ending at its centre line (kde-more.md K215):
/// `Helper::renderSliderGroove` and `Helper::renderProgressBarGroove` draw a
/// brush and a `PenWidth::Frame` pen on the groove's rectangle inset by half
/// a pixel (breezehelper.cpp at breeze v6.8.4; kde-more.md K130: the groove
/// at rows 7 to 12, nothing outside).
fn groove_line(color: Color) -> PartProp {
    PartProp::Stroke(Stroke::uniform_aligned(
        GROOVE_LINE_WIDTH,
        color,
        StrokeAlign::Center,
    ))
}

/// The slider: a groove of an exact thickness, a pill in its own colour
/// with a line of WindowText at 0.2 (kde.md B1: breezestyle.cpp:8069, :8091,
/// breezehelper.cpp:1086-1095 at breeze v6.8.2; [`groove_line`]), filled up
/// to the value in the progress bar's fill with a line of the accent at
/// `frameContrast` (B2: breezestyle.cpp:8093); disabled, one groove in its disabled
/// colour and no value part (D2, D3: breezestyle.cpp:8069-8072), its line
/// from the Disabled group's WindowText (D36's `disabled_text`) at 0.2; an
/// 18 px round handle 1 inside its 20 px space ([`SLIDER_THUMB_MARGIN`]),
/// of Button's background in the plain button frame,
/// its outline DecorationFocus with the focus and DecorationHover under
/// the pointer or pressed, hover winning (`slider.thumb_border_color`'s
/// citation: "with the focus, hover winning"), and no fill of its own
/// under the pointer, with its shade ([`SLIDER_HANDLE_SHADOW`]) but while
/// pressed; disabled, the disabled button's fill and line (D4, B15:
/// breezestyle.cpp:8122, breezehelper.cpp:250) (0.7.2:
/// `slider.disabled_opacity` is `defaults.disabled_opacity` where
/// unstated). A tick mark is separatorColor, a passed one Highlight, all
/// of them the Disabled group's separator colour on a disabled slider, 9 px
/// long and 1 px wide with one free row below the groove (kde-more.md K129, K130): written
/// for marks below or right of the groove, a connector mirrors it for marks on
/// the other side, and cuts them to 8 where they are above or left alone
/// (S §3.1).
fn slider(c: &SchemeColors, roles: &ColorRoles, motion: KdeMotion) -> SliderWidget {
    let frame_contrast = c.frame_contrast as f32;
    let disabled_groove = [
        fill(c.groove_disabled),
        groove_line(raster_fill(rgba(c.disabled_text), frame_contrast)),
    ];
    let track = across(
        RuleBuilder::new(PartStyle::default())
            .base([
                fill(c.groove),
                groove_line(c.list_header_separator),
                PartProp::StrokeInset(GROOVE_PATH_INSET),
                PartProp::Corners(Corners::uniform(GROOVE_RADIUS)),
            ])
            .rule(RuleSelector::on(WidgetState::DISABLED), disabled_groove),
        SLIDER_TRACK_HEIGHT,
    )
    .build();
    let active_track = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.progress_fill),
            // kde.md B2: Highlight at `frameContrast` (breezestyle.cpp:8093, breezehelper.cpp:1094
            // at breeze v6.8.2; measured M1, 2026-11-20)
            groove_line(raster_fill(rgba(c.selection_background), frame_contrast)),
            PartProp::StrokeInset(GROOVE_PATH_INSET),
            PartProp::Corners(Corners::uniform(GROOVE_RADIUS)),
        ])
        // kde.md D2: a disabled slider has no value part (breezestyle.cpp:8069-8072 at breeze
        // v6.8.2)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [PartProp::Fill(Paint::None), PartProp::Stroke(Stroke::None)],
        )
        .build();
    // `slider.thumb` alignment: kde-more.md K215: the brush and the pen on one path
    // (breezehelper.cpp `Helper::renderSliderHandle` at breeze v6.8.4)
    let handle_outline = |color| {
        PartProp::Stroke(Stroke::uniform_aligned(
            SLIDER_THUMB_BORDER_WIDTH,
            color,
            StrokeAlign::Center,
        ))
    };
    let thumb = RuleBuilder::with_exclusive(PartStyle::default(), DISABLED_PRESSED_HOVER)
        .base([
            fill(c.button_background),
            handle_outline(c.button_frame),
            PartProp::MinSize([Some(SLIDER_THUMB_DIAMETER); 2]),
            PartProp::MaxSize([Some(SLIDER_THUMB_DIAMETER); 2]),
            // `slider.thumb` corners: kde-more.md K1015 (measured): the knob drawn round; kde.md
            // U50: 18 from edge to edge
            PartProp::Corners(Corners::uniform(SLIDER_THUMB_DIAMETER / 2.0)),
            PartProp::Margin(Edges::all(SLIDER_THUMB_MARGIN)),
            shadows(&SLIDER_HANDLE_SHADOW),
            engine_fade(CONTROL_TRANSITION, motion),
            // kde-more.md K195 (measured, design run 8): the hover and the focus each fade both
            // ways in 100 ms, the hover first (breezestyle.cpp `drawSliderComplexControl`,
            // breezehelper.cpp `sliderOutlineColor` at breeze v6.8.4); K1116 (measured, probe Q53:
            // the hover's fade in and out, none ending before 94 ms, through blended steps)
            flag_fades(
                motion,
                &[
                    breeze_fade(
                        WidgetState::HOVER,
                        WidgetState::NONE,
                        PartStated::STROKE,
                        FadeDrawn::Both,
                    ),
                    breeze_fade(
                        WidgetState::FOCUSED,
                        WidgetState::NONE,
                        PartStated::STROKE,
                        FadeDrawn::Both,
                    ),
                ],
            ),
            // The focus band round the handle, its inner circle `pathForSliderHandleFocusFrame`'s
            // (breezehelper.cpp at breeze v6.8.4).
            part_focus(
                roles,
                SLIDER_THUMB_FOCUS_OFFSET,
                SLIDER_THUMB_DIAMETER / 2.0 + SLIDER_THUMB_FOCUS_OFFSET,
            ),
        ])
        .rule(
            RuleSelector::on(WidgetState::FOCUSED),
            [handle_outline(c.accent)],
        )
        // `thumb_hover_color`: platform-facts.md (§2.9), the handle's fill is QPalette::Button in
        // every state (breezestyle.cpp:8122 at breeze f0b1d75), stated for `HOVER` and `PRESSED`
        // (spec §2, `from_state`); the press only drops the handle's shadow
        // (breezehelper.cpp:1169-1181).
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
            ],
            [
                fill(c.button_background),
                handle_outline(c.decoration_hover),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED),
            [PartProp::Shadows(None)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                fill(c.button_disabled_background),
                handle_outline(c.button_disabled_frame),
            ],
        )
        .build();
    let tick = RuleBuilder::new(PartStyle::default())
        .base([fill(c.window_border)])
        .rule(
            RuleSelector::on(WidgetState::NONE).orientation(Orientation::Horizontal),
            [
                PartProp::Margin(Edges::new(
                    SLIDER_TICK_MARGIN_TOWARD,
                    0.0,
                    SLIDER_TICK_MARGIN_AWAY,
                    0.0,
                )),
                PartProp::MinSize([Some(SLIDER_TICK_WIDTH), None]),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::NONE).orientation(Orientation::Vertical),
            [
                PartProp::Margin(Edges::new(
                    0.0,
                    SLIDER_TICK_MARGIN_AWAY,
                    0.0,
                    SLIDER_TICK_MARGIN_TOWARD,
                )),
                PartProp::MinSize([None, Some(SLIDER_TICK_WIDTH)]),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [fill(c.selection_background)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(c.disabled_frame)],
        )
        .build();
    let mut slider = SliderWidget::new(
        WidgetOrigin::Native,
        track,
        active_track,
        thumb,
        tick,
        SLIDER_TICK_LENGTH,
        // `slider.disabled_opacity`: platform-facts.md (§2.1.6), kde.md D44, D2 to D4: 1.0, a
        // disabled slider is drawn in its disabled colours, not faded (breezestyle.cpp
        // `drawSliderComplexControl` at breeze v6.8.4)
        Some(roles.disabled_opacity),
    );
    slider.tick_length_above_only = Some(SLIDER_TICK_LENGTH_ABOVE_ONLY);
    // `slider.interaction`: kde-more.md K918 (measured: the keys' steps, both directions, K246's
    // swap from right to left), K919 (measured: the wheel, Ctrl and Shift a page), K920 (measured:
    // every press gives the focus, the groove's paging, the middle press's jump), K206, K921
    // (measured: the held handle keeps its pressed look), K1113 to K1116 (measured, probe Q53: the
    // hover on the handle's whole square box and nowhere else, its fade both ways in about 100 ms,
    // the focused handle's look the hovered one)
    slider.interaction = Some(SliderInteraction::QSlider);
    slider
}

/// The progress bar: a groove in WindowText at 0.2 × 0.7 over the window
/// (kde.md D17: breezestyle.cpp:6302, breezehelper.cpp:1216 at breeze
/// v6.8.2; measured), outlined in the window text at the frame contrast, a
/// pill of the 6 px groove (D18: breezehelper.cpp:1211), no shadow and no
/// padding, of an exact thickness and a least length; the fill in the
/// accent over the window with a line of the accent at 0.2, a pill
/// too (B3: breezestyle.cpp:6291, breezehelper.cpp:1211-1217), which moves
/// to a new value at once (kde-more.md K55). The outline lies inside the
/// groove's box, the fill ending at its centre line (K215), as Breeze draws
/// the groove with one path of a translucent pen and a brush on the rectangle
/// inset by half a pixel (`Helper::renderProgressBarGroove`,
/// breezehelper.cpp at breeze v6.8.4).
/// Busy, Breeze's stripes are seen to move one pair in `busy_period_ms`,
/// against the reading direction where `busy_reversed` ([`stripes_motion`]).
fn progress_bar(
    c: &SchemeColors,
    typography: &Typography,
    (busy_period_ms, busy_reversed): (u32, bool),
) -> ProgressBarWidget {
    let track = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.groove),
            // `progress_bar.track` stroke alignment: kde-more.md K215: centred on the fill's edge:
            // `renderProgressBarGroove` draws its brush and its pen on one rectangle, inset by 0.5
            // (breezehelper.cpp `Helper::renderProgressBarGroove` at breeze v6.8.4)
            PartProp::Stroke(Stroke::uniform_aligned(
                PROGRESS_BAR_BORDER_WIDTH,
                c.list_header_separator,
                StrokeAlign::Center,
            )),
            PartProp::StrokeInset(GROOVE_PATH_INSET),
            PartProp::Corners(Corners::uniform(GROOVE_RADIUS)),
            // `progress_bar.border.shadow_enabled`: platform-facts.md (§2.10): no shadow
            PartProp::Shadows(None),
            PartProp::Padding(Edges::symmetric(
                PROGRESS_BAR_PADDING_VERTICAL,
                PROGRESS_BAR_PADDING_HORIZONTAL,
            )),
            PartProp::MinSize([
                Some(PROGRESS_BAR_MIN_WIDTH),
                Some(PROGRESS_BAR_TRACK_HEIGHT),
            ]),
            PartProp::MaxSize([None, Some(PROGRESS_BAR_TRACK_HEIGHT)]),
        ])
        // `progress_bar.track` DISABLED: kde-more.md K223 (measured): the slider's groove and its
        // line from the Disabled group, the line as Qt's raster lays it ([`raster_fill`])
        // (breezehelper.cpp `Helper::renderProgressBarGroove` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                fill(c.groove_disabled),
                groove_line(raster_fill(rgba(c.disabled_text), c.frame_contrast as f32)),
            ],
        )
        .build();
    let progress = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.progress_fill),
            // kde.md B3: Highlight at `frameContrast` (breezestyle.cpp:6291,
            // breezehelper.cpp:1211-1217 at breeze v6.8.2; measured: edge rows #84bcd9 / #457c99)
            groove_line(raster_fill(
                rgba(c.selection_background),
                c.frame_contrast as f32,
            )),
            PartProp::StrokeInset(GROOVE_PATH_INSET),
            PartProp::Corners(Corners::uniform(GROOVE_RADIUS)),
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        // kde-more.md K56: the busy bar's first stripes, the fill, are Highlight itself, #3daee9 in
        // both schemes, not the progress fill's colour, filled without a pen (breezestyle.cpp
        // `drawProgressBarContentsControl` `first = palette.color(HighlightColor)`, breezehelper.cpp
        // `renderProgressBarBusyContents` `setPen(Qt::NoPen)` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::INDETERMINATE),
            [fill(c.selection_background), PartProp::Stroke(Stroke::None)],
        )
        // `progress_bar.fill` DISABLED: kde-more.md K223 (measured): the same from the Disabled
        // group, busy the Disabled Highlight without a line (breezehelper.cpp
        // `Helper::renderProgressBarContents`, `renderProgressBarBusyContents` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                fill(c.progress_fill_disabled),
                groove_line(c.progress_disabled_frame),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::INDETERMINATE),
            [fill(c.disabled_highlight), PartProp::Stroke(Stroke::None)],
        )
        .build();
    let mut bar =
        ProgressBarWidget::new(WidgetOrigin::Native, track, progress, Some(busy_period_ms));
    // kde-more.md K56: 14 px in the accent, 14 px in the accent mixed 70 % towards the window
    // (breezehelper.cpp `renderProgressBarBusyContents` at breeze v6.8.4; computed #badcef /
    // #294d61); measured 2026-12-15: those colours exactly, upright bands, as the stripes are drawn
    // (`ProgressStripes` has no slant), 1 px every 28.55 ms
    let mut stripes = ProgressStripes::new(
        PROGRESS_BUSY_STRIPE_WIDTH,
        mix(
            c.selection_background,
            c.window_background,
            PROGRESS_BUSY_STRIPE_MIX,
        ),
    );
    // `progress_bar.indeterminate_stripes` in a disabled bar: kde-more.md K223 (measured): the
    // Disabled Highlight, which is the Disabled Window, so the mix of the two is that colour too
    // (breezestyle.cpp `drawProgressBarContentsControl` at breeze v6.8.4)
    stripes.disabled_color = Some(c.disabled_highlight);
    bar.indeterminate_stripes = Some(stripes);
    bar.indeterminate_ignores_motion = Some(PROGRESS_BUSY_IGNORES_MOTION);
    // kde-more.md K56: in the reading direction; K532 (measured): backwards where a frame's move
    // is past half a pair ([`seen_stripes_motion`])
    bar.indeterminate_reversed = Some(busy_reversed);
    // `progress_bar.label`: kde-more.md K237 (measured): the general font in Text, the Disabled
    // Text in a disabled bar (breezestyle.cpp `drawProgressBarLabelControl` at breeze v6.8.4)
    bar.label = RuleBuilder::new(label(&typography.body, Some(c.view_foreground)))
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.view_disabled_foreground)],
        )
        .build();
    bar.label_gap = Some(PROGRESS_LABEL_GAP);
    bar.label_end_inset = Some(PROGRESS_LABEL_END_INSET);
    // `progress_bar.label_layout`: kde-more.md K237 (measured): the value's box as wide as the
    // wider of the text and "100%", the text centred in it, mirrored right to left, the room kept
    // empty without a value
    bar.label_layout = Some(ProgressLabelLayout::QProgressBar);
    // `progress_bar.short_fill`: kde-more.md K924 (measured, light and dark, 1 and 2, and right to
    // left in light at 1, mirrored): a fill up to the groove's thickness long is the
    // thickness-long fill cut at its own length, a longer one the plain fill of its own length
    bar.short_fill = Some(ProgressShortFill::BreezeCut);
    bar
}

/// The separator: a line in the default border's colour and width (0.7.2:
/// `separator.line_color` and `line_width` are `defaults.border.color` and
/// `line_width` where unstated); the line across the whole width with 1 px of
/// room above and below it (kde-more.md K866).
fn separator(c: &SchemeColors, layout: &LayoutMetrics) -> SeparatorWidget {
    // `separator.line_color`, `separator.line_width`: platform-facts.md (§2.18), ← the defaults'
    // border colour and width, kde.md U1, U27: the window's border in `PenWidth::Frame` 1
    SeparatorWidget::new(
        WidgetOrigin::Native,
        c.window_border,
        layout.border_width,
        // `separator.inset`, `separator.margin`: kde-more.md K866 (measured, probe Q38, a `QFrame`
        // HLine Sunken 200 wide between two labels, spacing 0, light and dark, 1 and 2): the line
        // over every column, inset 0; the frame 3 high, the line its middle row, 1 logical px of
        // the window's ground above and below it, the labels touching the frame
        Some(SEPARATOR_INSET),
        Some(SEPARATOR_MARGIN),
    )
}

/// The inset of a separator's line from its ends.
// `separator.inset`: kde-more.md K866 (measured, probe Q38): the line across the whole width
const SEPARATOR_INSET: f32 = 0.0;

/// The room on either side of a separator's line.
// `separator.margin`: kde-more.md K866 (measured, probe Q38): a `QFrame` line 3 high, its line
// the middle row
const SEPARATOR_MARGIN: f32 = 1.0;

/// The splitter: a handle in `separatorColor()` in every state, where 0.7.2
/// took the default border's colour (`splitter.divider_color` is
/// `defaults.border.color` where unstated) and its own hover colour.
fn splitter(c: &SchemeColors) -> SplitterWidget {
    // drawSplitterControl fills separatorColor() with no pen and reads no state
    // (breezestyle.cpp:7581-7587 at breeze f0b1d75); separatorColor() = mix(Window, WindowText,
    // frameIntensityBias 0.2) (breezehelper.cpp:329-332); platform-facts.md (§2.17)
    // `hover_color`: separatorColor() in every state; disabled, from the Disabled group
    // (kde-more.md K223, measured).
    let separator = fill(c.checkbox_frame);
    let handle = RuleBuilder::new(PartStyle::default())
        .base([separator.clone()])
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
            ],
            [separator],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(c.disabled_frame)],
        )
        .build();
    SplitterWidget::new(WidgetOrigin::Native, handle, SPLITTER_DIVIDER_WIDTH)
}

/// The weights of red, green and blue in the grey of a disabled `Kirigami.Icon`.
// kde-more.md K244 (read and measured): the luminance in `shaders/icon.frag` at kirigami v6.33.0,
// which every renderer but the software one draws an icon with; the software one takes `qGray`
const KIRIGAMI_GREY_WEIGHTS: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// The grey Kirigami's icon shader turns `color` into, opaque, in 8 bits.
fn kirigami_grey(color: Color) -> Color {
    let [r, g, b, _] = color.to_srgb8();
    let grey: f32 = [r, g, b]
        .into_iter()
        .zip(KIRIGAMI_GREY_WEIGHTS)
        .map(|(channel, weight)| f32::from(channel) * weight)
        .sum();
    let share = grey / f32::from(u8::MAX);
    eight_bit([share, share, share, 1.0])
}

/// Kirigami's spinner: the symbolic icon in the window's text colour
/// (kde.md B9: BusyIndicator.qml:75-84 at qqc2-desktop-style v6.31.0, the
/// icon's `ColorScheme-Text` at breeze-icons v6.31.0), drawn at 32 px in a
/// room of 36, one turn in [`SPINNER_PERIOD_MS`]; its ring's width and least
/// diameter unstated (S §2.1, §2.2).
fn spinner(c: &SchemeColors, motion: KdeMotion) -> SpinnerWidget {
    // `spinner.min_diameter`, `spinner.stroke_width`: kde.md D21, D22, U59, U60: NO SOURCE,
    // BusyIndicator states no floor and KDE's spinner is the filled icon `process-working-symbolic`,
    // so the crate's defaults, left unstated by `resolve` (S §2.1).
    let mut spinner = SpinnerWidget::new(
        WidgetOrigin::Native,
        c.window_foreground,
        SPINNER_DIAMETER,
        RequiredValue::DEFAULT_SPINNER_MIN_DIAMETER,
        RequiredValue::DEFAULT_SPINNER_STROKE_WIDTH,
        Some(SPINNER_PERIOD_MS),
    );
    // `spinner.kind`: S §2.2; kde.md B9, D21; kde-more.md K68: the icon theme's
    // `process-working-symbolic`, turned (BusyIndicator.qml at qqc2-desktop-style v6.33.0)
    spinner.kind = Some(SpinnerKind::Icon);
    // `spinner.disabled_color`: kde-more.md K244 (measured): the Window set's Disabled text in
    // the grey of Kirigami's shader, half opaque
    let shader_grey = kirigami_grey(c.disabled_text);
    spinner.disabled_color = Some(shader_grey.with_alpha(DISABLED_ICON_OPACITY));
    spinner.room = Some(SPINNER_ROOM);
    spinner.icon_sizes = Some(Arc::from(SPINNER_ICON_SIZES));
    spinner.fade = Some(transition(SPINNER_FADE, motion.motion));
    spinner
}

/// A menu panel's fill, its line, its corners and its padding (kde.md D30), the date field's
/// popup's too (kde-more.md K859).
fn menu_panel_frame(c: &SchemeColors, layout: &LayoutMetrics) -> [PartProp; 5] {
    // `menu.panel` stroke: kde.md D30, D1, U27: `frameOutlineColor`, the mix of Window and
    // WindowText at the frame contrast, 1 px (breezestyle.cpp:4709, :4721,
    // breezehelper.cpp:546-611 at breeze v6.8.2; measured)
    [
        fill(c.menu_background),
        outline(layout, c.window_border),
        PartProp::StrokeInset(FRAME_PATH_INSET),
        PartProp::Corners(Corners::uniform(MENU_PANEL_RADIUS)),
        PartProp::Padding(Edges::symmetric(
            MENU_PANEL_PADDING_VERTICAL,
            MENU_PANEL_PADDING_HORIZONTAL,
        )),
    ]
}

/// The menu: Breeze's panel colour with its padding, in separatorColor's
/// 1 px line with corners of [`MENU_PANEL_RADIUS`] (kde.md D30:
/// breezestyle.cpp:4709, :4721, breezehelper.cpp:546-611 at breeze v6.8.2;
/// measured), Breeze's popup shadow ([`MENU_SHADOW`]) and KWin's fade
/// ([`POPUP_TRANSITION`]); items of a least height with Breeze's
/// margins and the highlight's radius, hovered in DecorationFocus at the
/// blend alpha and outlined at the default border width, as 0.7.2's
/// connectors draw `menu.hover_border_color` (gpui: at
/// `defaults.border.line_width`), pressed in the opaque DecorationFocus
/// outlined in itself;
/// the menu font `font` in the window text (0.7.2: `menu.font` is
/// `defaults.font` where unstated), the accent's text on the pressed
/// DecorationFocus (spec §8, *Text on a fill*), the disabled window text
/// when disabled; the shortcut in the menu font and the label's colour of each
/// state at [`MENU_SHORTCUT_ALPHA`]; icons of `icon_size`, the icon theme's
/// small size (kde.md R8); the submenu's arrow in
/// Breeze's arrow colour, HighlightedText on a pressed item, the Disabled
/// group's arrow colour on a disabled one (kde-more.md K43), Breeze's 1 px pen
/// (K42); separators in `separatorColor()` with Breeze's room round them
/// ([`MENU_SEPARATOR_MARGIN`]); a checkable item shows the whole check box or
/// radio button in its column (K40, K41); a submenu overlaps its menu at
/// `submenu_offset`, the session's place, none stated from right to left
/// under KWin Wayland ([`submenu_offset`]; K84, K85, K481 to K483, K775); a
/// section's text is bold at 0.7 (K89), laid at `section_line`, the
/// height of the menu font's bold face (K184), and centred by `section_face`,
/// that bold face (K188). Items change at once (kde-more.md K51). The item's
/// padding is on the physical sides of `direction`.
#[allow(
    clippy::too_many_arguments,
    reason = "the section's line is the menu font's height and its face the bold one, which the \
              font's style does not hold; the submenu's place is the session's"
)]
fn menu(
    c: &SchemeColors,
    as_read: &SchemeColors,
    roles: &ColorRoles,
    font: &TextStyle,
    section_line: f32,
    section_face: &Face,
    layout: &LayoutMetrics,
    icon_size: f32,
    direction: Direction,
    motion: KdeMotion,
    submenu_offset: Option<[f32; 2]>,
) -> MenuWidget {
    let panel = RuleBuilder::new(PartStyle::default())
        .base(menu_panel_frame(c, layout))
        .base([shadows(&MENU_SHADOW), fade(POPUP_TRANSITION, motion)])
        .build();
    let item = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([None, Some(MENU_ROW_MIN_HEIGHT)]),
            PartProp::Padding(physical_edges(
                Edges::new(
                    MENU_ITEM_PADDING_TOP,
                    MENU_ITEM_PADDING_RIGHT,
                    MENU_ITEM_PADDING_BOTTOM,
                    MENU_ITEM_PADDING_LEFT,
                ),
                direction,
            )),
            PartProp::Corners(Corners::uniform(MENU_ITEM_RADIUS)),
            PartProp::StrokeInset(FRAME_PATH_INSET),
            PartProp::Transition(Some(NO_TRANSITION)),
            // `menu.item` margin: none, the rows touch: QMenu lays each item's rect right below
            // the one before (qmenu.cpp `QMenuPrivate::updateActionRects`, `y += sz.height()`, at
            // qtbase v6.12.1), and Breeze's room round the text is inside the item's own size
            // (breezestyle.cpp `menuItemSizeFromContents`, `MenuItem_MarginHeight` at breeze
            // v6.8.4; kde-more.md K41, K89: an item 29 high)
            PartProp::Margin(Edges::ZERO),
            // `menu.item` fill and stroke at rest: kde-more.md K1290 (measured): every edge and corner
            // pixel of a resting row, and its ground, is the panel's own colour
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            // `menu.hover_background`, `menu.hover_border_color`: platform-facts.md (§2.6):
            // DecorationFocus at `Blend_Value` 0.3, outlined 1 px in `focusOutlineColor()`
            // (breezestyle.cpp `drawMenuItemControl` at breeze v6.8.4)
            [fill(c.menu_hover), outline(layout, c.menu_hover_frame)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED),
            // `menu.active_background`: platform-facts.md (§2.6): pressed, the opaque
            // focusColor() outlined in itself at the hover outline's width: Breeze keeps the
            // item's frame and draws its edge in the fill's colour (breezestyle.cpp:6021-6029 at
            // breeze f0b1d75; measured 2026-11-20, `Sunken|Selected`: the fill and its edge
            // #3daee9, docs/issues/0004_kde-leftovers-rationale.md, E2).
            [fill(c.accent), outline(layout, c.accent)],
        )
        // `menu.item` DISABLED: kde-more.md K223 (measured): nothing is drawn behind a disabled
        // item, the pointer on it included (breezestyle.cpp `drawMenuItemControl` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [PartProp::Fill(Paint::None), PartProp::Stroke(Stroke::None)],
        )
        .build();
    // `menu.hover_text_color`: platform-facts.md (§2.6), `[Colors:Window]` ForegroundNormal, "a
    // hovered item keeps the window text; only a pressed one is HighlightedText", stated for
    // `HOVER` (spec §2, `from_state`), before the pressed rule that replaces it.
    let font = &single_line(font.clone());
    let item_label = RuleBuilder::new(label(font, Some(c.window_foreground)))
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            [TextProp::Color(c.window_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED),
            // `menu.active_text_color`: platform-facts.md (§2.6), HighlightedText on the pressed
            // focusColor() (breezestyle.cpp `drawMenuItemControl` at breeze v6.8.4)
            [TextProp::Color(roles.accent.foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.disabled_text)],
        )
        .build();
    // `menu.shortcut`: platform-facts.md (§2.6): the item label's colour of each state at
    // MENU_SHORTCUT_ALPHA, in the label's order of precedence.
    let shortcut_color = |color: Color| translucent(color, MENU_SHORTCUT_ALPHA);
    let shortcut = RuleBuilder::new(label(font, Some(shortcut_color(c.window_foreground))))
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            [TextProp::Color(shortcut_color(c.window_foreground))],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED),
            // `menu.shortcut`: platform-facts.md (§2.6), pressed, HighlightedText at
            // MENU_SHORTCUT_ALPHA (breezestyle.cpp `drawMenuItemControl` at breeze v6.8.4)
            [TextProp::Color(shortcut_color(roles.accent.foreground))],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(shortcut_color(c.disabled_text))],
        )
        .build();
    let icon = RuleBuilder::new(IconStyle::default())
        .base([IconProp::Size(icon_size)])
        // `menu.icon` DISABLED: kde-more.md K224 (measured): as `button.icon`
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            disabled_icon(as_read.window_foreground),
        )
        .build();
    let separator = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.checkbox_frame),
            PartProp::Margin(MENU_SEPARATOR_MARGIN),
            PartProp::MinSize([None, Some(MENU_SEPARATOR_LINE_HEIGHT)]),
        ])
        // `menu.separator` DISABLED, in a menu disabled as a whole: kde-more.md K223 (measured):
        // separatorColor() from the Disabled group
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(c.disabled_frame)],
        )
        .build();
    let submenu_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(MENU_SUBMENU_ARROW_SIZE),
            IconProp::Color(c.arrow),
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
        ])
        .rule(
            RuleSelector::on(WidgetState::PRESSED),
            // `menu.submenu_arrow`: kde-more.md K43: HighlightedText on a pressed item
            // (breezestyle.cpp `drawMenuItemControl` at breeze v6.8.4)
            [IconProp::Color(roles.accent.foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.arrow_disabled)],
        )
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
    menu.submenu_offset = submenu_offset;
    menu.section = Some(MENU_SECTION);
    menu.arrow_column = Some(MENU_ARROW_COLUMN);
    menu.label_inset = Some(MENU_LABEL_INSET);
    // `menu.shortcut_gap`: kde-more.md K816 (measured, probe Q37, `QMenu`s of short and long labels
    // and shortcuts, light and dark, 1, 1.25 and 2, both directions): the shortcuts right-aligned
    // in a column ending 27 from the row's right edge (`menu.item`'s trailing padding; K874: the
    // key's ink 27 from the row's edge in every menu with a key, at 1 and 2), 3 between the key
    // row's label box and its key (K897 to K902)
    menu.shortcut_gap = Some(MENU_SHORTCUT_GAP);
    menu.trailing_padding_without_shortcuts = Some(MENU_TRAILING_PADDING_WITHOUT_SHORTCUTS);
    // `menu.width_columns` and the width rule: kde-more.md K897 to K903 (measured, probe Q40):
    // 8 + max over the items (B + 30, + 16 with a shortcut, + 22 with icons, + 22 with check
    // marks) + the widest shortcut's advance, 1062 of 1062 and 216 of 216 menus; the 8 the panel's
    // line 1 and padding 3 a side, 30 `MENU_LABEL_INSET` + `MENU_TRAILING_PADDING_WITHOUT_SHORTCUTS`,
    // 46 `MENU_LABEL_INSET` + `MENU_SHORTCUT_GAP` + `MENU_ITEM_PADDING_RIGHT`
    menu.width_columns = Some(MENU_WIDTH_COLUMNS);
    menu.exit_transition = Some(transition(POPUP_EXIT_TRANSITION, motion.motion));
    // `menu.interaction`: kde-more.md K555 to K578, K629 to K636, K642 (measured): `QMenu` and the
    // `QMenuBar` it opens from, their keys, focus, letters and titles
    menu.interaction = Some(MenuInteraction::QMenu);
    // `menu.scroll_step_ms`: kde-more.md K1005 (measured, probe Q45): a scroller under the pointer
    // scrolls one item about every 50 ms
    menu.scroll_step_ms = Some(50);
    // `menu.scroller`: kde-more.md K823 (measured, probe Q37, the style hints): `SH_Menu_Scrollable`
    // 1, `PM_MenuScrollerHeight` 10; K1005 (measured, probe Q45, light and dark at 1, light at 2):
    // no ground of its own, the menu's under it
    menu.scroller = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([None, Some(MENU_SCROLLER_HEIGHT)]),
            PartProp::MaxSize([None, Some(MENU_SCROLLER_HEIGHT)]),
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
        ])
        .build();
    // `menu.scroller_arrow`: kde-more.md K1005 (measured, probe Q45): a chevron 9 wide and 4.5
    // high, K42's arrow in its square of 10, pointing up or down, #424447 / #dbdbdc, the arrow
    // colour of K43
    menu.scroller_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Color(c.arrow),
            IconProp::Size(MENU_SCROLLER_ARROW_SIZE),
            // `menu.scroller_arrow` stroke width: kde-more.md K42: every Breeze arrow's pen, 1.001
            // (breezehelper.cpp `renderArrow` at breeze v6.8.4)
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
        ])
        .build();
    // `menu.label_centring`: kde-more.md K181 (measured, twelve fonts of twelve): the line's top
    // 4 + floor((max(L, 20) + 1 − L) / 2) below the item's, the odd pixel under it, which the
    // field's rule gives with `menu.item`'s padding 4 above and 5 below: the room the item as laid
    // (the text line, 20, the check box and the icon, plus 1, plus 4 at each end) less 4 at each
    // end (breezestyle.cpp `menuItemSizeFromContents`, `drawMenuItemControl`, breezestyle.h
    // `centerRect` at breeze v6.8.4)
    menu.label_centring = Some(WholePixelCentring::OddPixelBelow);
    let mut section_label = label(
        font,
        Some(translucent(c.window_foreground, MENU_SECTION_ALPHA)),
    );
    // Bold, the baseline offset (K188) of the bold face's ascent and descent (`section_face`) at
    // the menu font's size.
    section_label.weight = MENU_SECTION_WEIGHT;
    section_label.centre_baseline = section_label
        .centre_baseline
        .map(|_| centre_baseline_px(section_face, section_label.size_px));
    section_label.line_height = section_line;
    section_label.stated |= TextStated::WEIGHT | TextStated::LINE_HEIGHT;
    menu.section_label = section_label;
    menu
}

/// The fill of the window's tools area (`window.tools_area`, its only
/// reader; the tool bar and the menu bar paint none and show it, kde-more.md
/// K950, K968, K971): the Header set's background,
/// its Inactive one in an inactive window (`window_active` false) (kde.md
/// B17: breezestyle.cpp:1341 at breeze v6.8.2; BreezeLight.colors:73,
/// BreezeDark.colors:74; measured), as [`header_pair`] gives it: with the
/// Header group the inactive title bar's colour (K968: a marked
/// `[Colors:Header][Inactive]` BackgroundNormal is the block's and the
/// bars', the window's fill staying its own), without it the active Header
/// background through the inactive effects; the
/// window's background where Breeze does not draw the tools area (kde.md R9:
/// breezestyle.cpp `drawWidgetPrimitive` at breeze v6.8.4 guards the fill
/// alone, the line below it is drawn either way). `None` where the
/// system's colours leave that Header background unknown
/// ([`SchemeColors::header_background_unread`]), the preset's not standing
/// in ([`header_pair`]).
fn bar_background(c: &SchemeColors, window_active: bool) -> Option<Color> {
    if c.tools_area_drawn {
        header_pair(c, window_active).background
    } else {
        Some(c.window_background)
    }
}

/// The Header set's background and text as the client has them in an
/// active window and, `window_active` false, in an inactive one, each
/// `None` where the system's colours leave it unknown
/// ([`SchemeColors::header_background_unread`],
/// [`SchemeColors::header_foreground_unread`]), the preset's not standing
/// in. In an inactive window, where the system's scheme is stated without
/// the Header group ([`SchemeColors::header_from_window`]), the active
/// Header colours through the inactive effects, not the title bar's `[WM]`
/// colours (measured, probe Q73, K1236's `wmnn_raw_nosub_light`, its
/// `analysis/client.txt`: the client's inactive Header background #eff0f1,
/// the Window set's, under `[WM]`'s #ebd7e1); else the Inactive group's
/// (the inactive title bar's, kde.md B17, kde-more.md K916, K968: the
/// `[Colors:Header][Inactive]` subgroup's where the file has it, else the
/// group's, through the inactive effects), the preset's where the system
/// states no scheme, unknown there where `[WM]` states the inactive title
/// bar's ([`OsColors::kde_header_inactive_background_unread`]).
fn header_pair(c: &SchemeColors, window_active: bool) -> SurfaceColors {
    let [active_bg_unread, inactive_bg_unread] = c.header_background_unread;
    let [active_fg_unread, inactive_fg_unread] = c.header_foreground_unread;
    let (background, foreground, bg_unread, fg_unread) = if window_active {
        (
            c.toolbar_background,
            c.header_foreground,
            active_bg_unread,
            active_fg_unread,
        )
    } else if c.header_from_window {
        (
            c.toolbar_background,
            c.header_foreground,
            inactive_bg_unread,
            inactive_fg_unread,
        )
    } else {
        (
            c.title_bar_inactive_background,
            c.title_bar_inactive_foreground,
            inactive_bg_unread,
            inactive_fg_unread,
        )
    };
    SurfaceColors::new(
        (!bg_unread).then_some(background),
        (!fg_unread).then_some(foreground),
        None,
        None,
        None,
    )
}

/// Whether the tools area's foot line and the tool bar's separators, the
/// Header set's separatorColor() (platform-facts.md (§2.13); kde-more.md
/// K239), which mixes the Header set's background and text, are known in an
/// active window and, `window_active` false, in an inactive one: not where
/// the system's colours leave either unknown ([`header_pair`]), the active
/// ones either, of which the line is derived, or where that background is
/// translucent (four numbers, kde-more.md K1254), the mix over it not
/// measured.
fn header_line_known(c: &SchemeColors, window_active: bool) -> bool {
    let [.., alpha] = c.toolbar_background.to_srgb8();
    header_known(c, window_active) && alpha == u8::MAX
}

/// Whether the Header set's background and text, active and in the window's
/// state, are all known: the disabled text of the menu bar's titles and the
/// tool bar's buttons is derived from them ([`header_pair`]).
fn header_known(c: &SchemeColors, window_active: bool) -> bool {
    [true, window_active]
        .map(|state| header_pair(c, state))
        .iter()
        .all(|pair| pair.background.is_some() && pair.foreground.is_some())
}

/// The menu bar's titles: Breeze's margins; a hovered title filled in
/// DecorationHover and an open or pressed one in DecorationFocus, all lettered in the
/// accent's text (spec §8, *Text on a fill*), rounded by
/// [`MENU_BAR_ITEM_RADIUS`] and changed at once (kde-more.md K51). The
/// bar paints no fill: the window's tools area under it is its colour (K950,
/// K968; [`bar_background`]), and it has no line of its own (the line at its
/// foot is the window's tools area's, K950); a title's font has no 0.7.2
/// field, so none is stated, but where the menu font `font`, which letters it
/// (K1297), stands in the title and how far apart two of its lines do. A
/// disabled title is lettered in the Header set's Disabled WindowText over
/// nothing (K222).
fn menu_bar(
    c: &SchemeColors,
    roles: &ColorRoles,
    font: &TextStyle,
    window_active: bool,
) -> MenuBarWidget {
    let bar = RuleBuilder::new(PartStyle::default())
        .base([
            // `menu_bar.bar` fill: kde-more.md K950 (measured, probe Q42): the Header-coloured
            // block under the bars is the window's own paint (`window.tools_area`); K968
            // (measured, probe Q43): with a marked Header Inactive colour the block and the bars
            // read the mark; no menu bar measured off the block, so "paints nothing" is the
            // model's form (datums decision §16.3)
            PartProp::Fill(Paint::None),
            // `menu_bar.bar` stroke: kde-more.md K950 (measured, probe Q42): the bars' own grabs
            // are the Header colour all through and draw no line; the line under the menu bar is
            // the window's (`window.tools_area`), stated so that no toolkit's own bar line doubles
            // it
            PartProp::Stroke(Stroke::None),
            // `menu_bar.bar` padding: kde-more.md K809 (measured, probe Q37): the first title at the
            // bar's x 0 and y 0, the bar as high as its titles, right to left the first title's
            // right end at the bar's
            PartProp::Padding(Edges::ZERO),
        ])
        .build();
    let item = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Padding(Edges::symmetric(
                MENU_BAR_PADDING_VERTICAL,
                MENU_BAR_PADDING_HORIZONTAL,
            )),
            PartProp::Corners(Corners::uniform(MENU_BAR_ITEM_RADIUS)),
            PartProp::Transition(Some(NO_TRANSITION)),
            // `menu_bar.item` stroke: kde-more.md K809 (measured): at rest the bar's colour over
            // the whole bar; K171 (measured): the lit title has no outline
            PartProp::Stroke(Stroke::None),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            [fill(c.decoration_hover)],
        )
        // `menu_bar.item` OPEN and PRESSED: kde-more.md K877 (measured, probe Q39, a `QMainWindow`'s
        // `QMenuBar`, light and dark, 1 and 2): the title under the pointer, with the button held
        // (the menu open), after the release and opened by a click or by Alt+F pixel-identical,
        // #3daee9 over the title's rect
        .rules(
            [
                RuleSelector::on(WidgetState::PRESSED),
                RuleSelector::on(WidgetState::OPEN),
            ],
            [fill(c.accent)],
        )
        // `menu_bar.item` DISABLED: kde-more.md K222 (measured): nothing behind the title, under the
        // pointer either (breezestyle.cpp `drawMenuBarItemControl` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [PartProp::Fill(Paint::None), PartProp::Stroke(Stroke::None)],
        )
        .build();
    // A disabled title takes no other state's colour, so where its own is not stated
    // ([`header_known`]) it states none
    let [active_header, state_header] = [true, window_active].map(|state| header_pair(c, state));
    // `menu_bar.item_label` baseline and line gap: kde-more.md K1297 (measured, a `QMainWindow`'s
    // `QMenuBar` under seven menu fonts, light and dark, 28 of 28): `menuFont` letters the bar, its
    // baseline stands by K188's rule, 5.046875 below the title's centre at the default, and a
    // title's second line follows at the font's own height, nothing added
    let text = item_text(TextStyle {
        centre_baseline: font.centre_baseline,
        ..TextStyle::default()
    });
    let item_label = RuleBuilder::new(text)
        // `menu_bar.item_label` at rest: kde-more.md K809 (measured, probe Q37, an active window):
        // #232629 / #fcfcfc, the colours `header_foreground` holds (the row does not tell which
        // colour set Qt drew them from); where the system's colours leave the Header text unknown,
        // active or in the window's state, not stated, nor in an inactive window whose Inactive
        // Header text is another than the active one (not measured)
        .rules(
            (active_header.foreground.is_some()
                && state_header.foreground == active_header.foreground)
                .then(|| RuleSelector::on(WidgetState::NONE).except(WidgetState::DISABLED)),
            [TextProp::Color(c.header_foreground)],
        )
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::OPEN).except(WidgetState::DISABLED),
            ],
            // `menu.bar_hover_text_color`: platform-facts.md (§2.6), HighlightedText on the
            // hovered and the open title; kde-more.md K171 (measured: #ffffff / #fcfcfc under the
            // pointer and with the menu open, the two grabs pixel-identical); K877 (measured,
            // probe Q39): the title with the button held the same, pixel for pixel
            [TextProp::Color(roles.accent.foreground)],
        )
        // `menu_bar.item_label` DISABLED: kde-more.md K222 (measured): the Header set's Disabled
        // WindowText, a disabled tool bar button's, under the pointer too, derived from the
        // Header set's background and text: where the system's colours leave either unknown,
        // active or in the window's state, not stated
        .rules(
            header_known(c, window_active).then(|| RuleSelector::on(WidgetState::DISABLED)),
            [TextProp::Color(c.toolbar_button_disabled_foreground)],
        )
        .build();
    let mut menu_bar = MenuBarWidget::new(
        WidgetOrigin::Native,
        bar,
        item,
        item_label,
        Some(MENU_BAR_ITEM_GAP),
    );
    menu_bar.menu_offset = Some(MENU_BAR_MENU_OFFSET);
    menu_bar
}

/// An unselected end tab's corners: the upper one at the bar's end round, the
/// left one where `left`, the others square.
fn end_tab_corners(left: bool) -> PartProp {
    let (top_left, top_right) = if left {
        (TAB_END_CORNER_RADIUS, 0.0)
    } else {
        (0.0, TAB_END_CORNER_RADIUS)
    };
    PartProp::Corners(Corners {
        radius: CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right: 0.0,
            bottom_left: 0.0,
        },
        ..Corners::NONE
    })
}

/// The tab bar: the bar in the window's background (0.7.2:
/// `tab.bar_background` is `defaults.background_color` where unstated);
/// tabs of a least size with Breeze's margins, no shadow and no outline, filled
/// `Window.darker(120)`, the outer upper corner of the first and the last one
/// round (kde-more.md K1283), hovered in DecorationHover at alpha 0.2, the
/// selected one in its own fill, outlined at its sides and its top, rounded
/// at its top, open at its bottom (kde-more.md K249); the UI font in the
/// window text (0.7.2: `tab.font` is `defaults.font` where unstated); the
/// selected tab's indicator in the selection colour, of an exact thickness,
/// along the top edge; disabled, each colour from the Disabled group, without
/// a hover look (kde-more.md K222). A tab is max(30, `font_height` + 8) high
/// (K182), its label on the UI font's text line centred in it (K252); every
/// tab keeps the room of the selected tab's line, its padding counted from
/// that line's inner edge, so the box is the resting one's (S §2).
fn tab(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    font_height: f32,
    motion: KdeMotion,
    direction: Direction,
) -> TabWidget {
    // kde-more.md K182, K252 (measured, `kde-measure/tab-underline-field-8pt/`: 128 readings of
    // 128): the tab is max(`TabBar_TabMinHeight` 30, the font height + `PM_TabBarTabVSpace`
    // 2 x 4) high, and the label's box, the text line (K173) high, is centred in Qt's text
    // rectangle, the tab inset 8 and 4 (`QCommonStylePrivate::tabLayout`, qtabbar.cpp
    // `QTabBar::tabSizeHint` at qtbase v6.12.1; breezestyle.cpp `tabBarTabSizeFromContents`,
    // `drawTabBarTabLabelControl` at breeze v6.8.4): so the room above and below it is half of
    // what the height leaves, at 13.5 pt less than the inset (the line 25 in a tab of 32).
    // kde-more.md K259 (measured, `kde-measure/tab-label-rows/`: 540 readings of 540): the label's
    // baseline is centred on the unrounded ascent and descent, not on that line: the body's
    // `centre_baseline` below the box's centre, the tab's centre (qpainter.cpp `qt_format_text`,
    // qpaintengine_raster.cpp `drawCachedGlyphs` at qtbase v6.12.1).
    // The padding counts from the inner edge of the selected tab's line, on each side it lies (S
    // §2, `TabWidget`): K249's line at the left, the right and the top takes its width off the
    // room there, so the label stands 8 from the tab's sides and (H - L) / 2 below its top, as
    // K252 measured, at rest and selected alike.
    let height = TAB_MIN_HEIGHT.max(font_height + 2.0 * TAB_PADDING_VERTICAL);
    let room = (height - typography.body.line_height) / 2.0;
    let beside = TAB_PADDING_HORIZONTAL - TAB_BORDER_WIDTH;
    let padding = Edges::new(room - TAB_BORDER_WIDTH, beside, room, beside);
    // `tab.bar_background`: platform-facts.md (§2.11), ← `defaults.background_color`
    let bar = RuleBuilder::new(PartStyle::default())
        .base(roles.window.background.map(fill))
        // `tab.bar` stroke and padding: kde-more.md K813, K814 (measured, probe Q37, a
        // `QTabWidget` framed and in document mode, light and dark, 1, 1.25 and 2, both
        // directions): the line the tabs stand on in the frame's colour (K249's #c6c8c9 /
        // #4c4e51), open under the selected tab (K249), 1 logical px framed; the first tab 1 in
        // from the widget's leading edge framed, 0 in document mode. K249: in a `QTabWidget` the
        // line stands in the row under the tabs, framed and in document mode, the tabs on it
        // (`TabLayout::QTabBar`'s doc). The inset of 1 is not the frame's line:
        // the pane's left line stands at x 1 too, beside the first tab's start (K814), so the 1
        // is room outside the line and scales as padding
        .base([
            bottom_line(TAB_BAR_LINE_WIDTH, c.tab_frame),
            PartProp::Padding(physical_edges(
                Edges::new(0.0, 0.0, 0.0, TAB_BAR_FRAMED_INSET),
                direction,
            )),
        ])
        .rule(
            RuleSelector::on(WidgetState::NONE).matcher(Some(TabVariant::Document)),
            [PartProp::Padding(Edges::ZERO)],
        )
        // `tab.bar` DISABLED: kde-more.md K881 (measured, probe Q39, a `QTabWidget` disabled as a
        // whole, light and dark, 1 and 2): the line under the tabs #d6d7d9 / #2d3033, the Disabled
        // group's frame line; K879: one disabled tab leaves the line as it is; K980 (measured, probe
        // Q44): the same line under a disabled document-mode bar, light and dark, 1 and 2
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [bottom_line(TAB_BAR_LINE_WIDTH, c.disabled_frame)],
        )
        .build();
    let tab = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.tab_background),
            PartProp::MinSize([Some(TAB_MIN_WIDTH), Some(TAB_MIN_HEIGHT)]),
            PartProp::Padding(padding),
            // `tab.tab` margin: none: platform-facts.md (§2.11): QTabBar lays the tabs edge to
            // edge; kde-more.md K814 (measured): the first tab's room is the bar's
            PartProp::Margin(Edges::ZERO),
            // `tab.border.shadow_enabled`: platform-facts.md (§2.11): no shadow
            PartProp::Shadows(None),
            // `tab.border.color`, `border.line_width`: platform-facts.md (§2.11): Breeze outlines
            // the selected tab only, an unselected one draws no outline
            PartProp::Stroke(Stroke::None),
            // kde-more.md K50, K57, K198: an unselected tab's hover fill fades in 100 ms, linear,
            // not stepped; a chosen tab changes at once.
            engine_fade(TAB_BAR_TRANSITION, motion),
            // kde-more.md K198 (measured, design run 8): an unselected tab's hover fill both ways
            // in 100 ms, what the hover rule below changes; restarted from its end when turned,
            // and of the tabs only the one left last fading out (measured, design run 9
            // `out_q2b_*` `hv_*`) (breezestyle.cpp `drawTabBarTabShapeControl`,
            // breezetabbardata.cpp `TabBarData::updateState` at breeze v6.8.4). kde-more.md
            // K203 (measured, design run 9 `out_q2b_*`): the focus line under the selected tab's
            // label both ways in 100 ms, not stepped, restarted from its end when turned
            // (`TabBarData::updateState`'s `restart()`); a tab that stops being the selected one,
            // or is disabled, loses it at once (`drawTabBarTabLabelControl`: `hasFocus = enabled &&
            // selected && State_HasFocus`, `animated` the same gate) (breezetabbardata.cpp at
            // breeze v6.8.4); K1228 (measured, probe Q70, light and dark, every frame of 120
            // fades): the line's fade-in after a movable tab's release slide, linear over 100 ms
            // from the arriving tick, the only easing within 1.5 colour steps of every sample
            flag_fades(
                motion,
                &[
                    FlagFade::new(
                        WidgetState::HOVER,
                        WidgetState::SELECTED,
                        PartStated::FILL,
                        FadeDrawn::Both,
                        TAB_BAR_TRANSITION,
                    )
                    .restarting(),
                    FlagFade::new(
                        WidgetState::FOCUSED,
                        WidgetState::NONE,
                        PartStated::FOCUS,
                        FadeDrawn::Both,
                        TAB_BAR_TRANSITION,
                    )
                    .restarting(),
                ],
            ),
            // The focus is stated by the rule on `SELECTED` below: an unselected tab has none.
            PartProp::Focus(None),
        ])
        // Pressed, the hovered tab's fill: renderTabBarTab reads `hovered` and `selected` only
        // (breezehelper.cpp:1438-1452, hover fill :1495-1500 at breeze f0b1d75), not the `down`
        // the style passes (breezestyle.cpp:7187, :7357); the press selects the tab. Hovered and
        // pressed, no outline, as at rest: the unselected branch draws with `Qt::NoPen` whether
        // hovered or not (breezehelper.cpp:1488-1506, :1504); a selected tab keeps its frame pen,
        // which reads no `hovered` (:1456-1487, :1468-1470).
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
            ],
            [fill(c.tab_hover), PartProp::Stroke(Stroke::None)],
        )
        // `tab.tab` corners, unselected: kde-more.md K1283 (read from K249's captures): the first
        // tab's and the last one's outer upper corner round, every other corner square; a tab
        // alone in its bar and unselected was not read, nor a bar from right to left, whose
        // corners are these mirrored
        .rule(
            RuleSelector::on(WidgetState::NONE)
                .except(WidgetState::SELECTED)
                .position(GroupPosition::First),
            [end_tab_corners(direction == Direction::Ltr)],
        )
        .rule(
            RuleSelector::on(WidgetState::NONE)
                .except(WidgetState::SELECTED)
                .position(GroupPosition::Last),
            [end_tab_corners(direction == Direction::Rtl)],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            [
                fill(c.tab_selected_background),
                selected_tab_line(c.tab_frame),
                PartProp::Corners(TAB_CORNERS),
                PartProp::Transition(Some(NO_TRANSITION)),
            ],
        )
        // `tab.tab` focus: kde-more.md K164, K168, K203: a line under the selected tab's label in
        // `focusColor`, the View set's DecorationFocus (`_viewFocusBrush`), no ring, on an enabled
        // selected tab alone; a `QTabBar` takes the focus by Tab and by the application's call,
        // never by a click (`Qt::TabFocus`; K1009)
        // (breezestyle.cpp `drawTabBarTabLabelControl`, breezehelper.cpp
        // `Helper::renderFocusLine`, breezehelper.h `focusColor` at breeze v6.8.4; measured,
        // `kde-measure/design-run-3/`, `kde-measure/c7-open/` `out_q2b_*`); K1009 (measured, probe
        // Q45, light and dark at 1): the line drawn for every focus the bar takes, by Tab, by the
        // application and again when the window is made active, a click giving none
        .rule(
            RuleSelector::on(WidgetState::SELECTED).except(WidgetState::DISABLED),
            [PartProp::Focus(Some(Arc::new(FocusIndicator::new(
                FocusKind::Underline,
                Stroke::uniform(TAB_FOCUS_LINE_WIDTH, c.accent),
                Stroke::None,
                TAB_FOCUS_LINE_OFFSET,
                None,
                Some(FocusTrigger::Always),
            ))))],
        )
        // `tab.tab` DISABLED: kde-more.md K222 (measured): the Disabled group's
        // `Window.darker(120)`, the same under the pointer; the selected tab in the Disabled
        // Window, its line the frame's mix of that group (breezehelper.cpp
        // `Helper::renderTabBarTab`, `frameOutlineColor` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(c.tab_disabled)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED.union(WidgetState::SELECTED)),
            [
                fill(c.disabled_highlight),
                selected_tab_line(c.disabled_frame),
            ],
        )
        .build();
    // `tab.font.color`: platform-facts.md (§2.11), ← `defaults.font.color`, WindowText. Its line:
    // kde-more.md K252, the body's text line: Breeze's focus line follows the label's box,
    // `fontMetrics.boundingRect` of the text, the text line high (breezestyle.cpp
    // `drawTabBarTabLabelControl` at breeze v6.8.4; measured, `kde-measure/tab-underline-field-8pt/`).
    let text = single_line(label(&typography.body, roles.window.foreground));
    let label = RuleBuilder::new(text)
        // `tab.font.color` pressed: platform-facts.md (§2.11), the label as at rest:
        // drawTabBarTabLabelControl letters the widget's foreground role, WindowText
        // (breezestyle.cpp:7073-7079 at breeze f0b1d75).
        .rules(
            roles
                .window
                .foreground
                .map(|_| RuleSelector::on(WidgetState::PRESSED)),
            roles.window.foreground.map(TextProp::Color),
        )
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::SELECTED),
            ],
            [TextProp::Color(c.tab_text)],
        )
        // `tab.label` DISABLED: kde-more.md K222 (measured): the Disabled group's WindowText
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.disabled_text)],
        )
        .build();
    let indicator = RuleBuilder::new(PartStyle::default())
        // kde-more.md K57: the new tab at once, no sliding indicator
        .base([PartProp::Transition(Some(NO_TRANSITION))])
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            // `tab.active_indicator_color`: platform-facts.md (§2.11), `QPalette::Highlight`
            // (breezehelper.cpp:1472-1480 at breeze f0b1d75)
            [
                fill(roles.selection.background),
                PartProp::MinSize([None, Some(TAB_INDICATOR_WIDTH)]),
                PartProp::MaxSize([None, Some(TAB_INDICATOR_WIDTH)]),
                // `tab.indicator` corners: kde-more.md K249 (measured): the selected tab's own two
                // upper ones, which the line fills from its first column to its last
                // (breezehelper.cpp `Helper::renderTabBarTab` at breeze v6.8.4)
                PartProp::Corners(TAB_INDICATOR_CORNERS),
            ],
        )
        // `tab.indicator` DISABLED: kde-more.md K222 (measured): the Disabled group's Highlight
        .rule(
            RuleSelector::on(WidgetState::DISABLED.union(WidgetState::SELECTED)),
            [fill(c.disabled_highlight)],
        )
        .build();
    // `tab.close_button`: kde-more.md K1293 (measured, a `QTabWidget` with closable tabs, light and
    // dark): nothing at rest; hovered and pressed a disc, opaque and the same on every tab, no
    // line in any state; the button takes no focus (`NoFocus`). `DISABLED` is the tab bar disabled
    // as a whole, whose button shows nothing under the pointer; one disabled tab's button is
    // enabled and keeps its discs
    let disc = |share: f64| fill(mix(c.window_background, c.error, share));
    let close_button = RuleBuilder::with_exclusive(PartStyle::default(), PRESSED_HOVER)
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Shadows(None),
            PartProp::Focus(None),
            PartProp::Corners(Corners::uniform(TAB_CLOSE_BUTTON_RADIUS)),
            PartProp::MinSize([Some(TAB_CLOSE_BUTTON_SIZE); 2]),
            PartProp::MaxSize([Some(TAB_CLOSE_BUTTON_SIZE); 2]),
            PartProp::Margin(physical_edges(
                Edges::new(0.0, 0.0, 0.0, TAB_CLOSE_BUTTON_GAP),
                direction,
            )),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [disc(TAB_CLOSE_HOVER_SHARE)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [disc(TAB_CLOSE_PRESSED_SHARE)],
        )
        .build();
    // `tab.close_icon`: kde-more.md K1292 (measured, the same): Breeze's own cross, no theme's
    // icon, two diagonals from 4.45 to 11.55 with round ends; opaque, the same on every tab, with
    // the pointer on the tab and on one disabled tab. Hovered and pressed it is a hole in the
    // button's disc: the tab's own fill, the hovered tab's over the window where the tab is not
    // the selected one. `DISABLED` as the button's
    let cross = |share: f64| IconProp::Color(mix(c.window_background, c.window_foreground, share));
    let close_icon = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(TAB_CLOSE_ICON_SIZE),
            IconProp::StrokeWidth(Some(TAB_CLOSE_ICON_STROKE_WIDTH)),
            cross(TAB_CLOSE_ICON_SHARE),
        ])
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [IconProp::Color(over(c.tab_hover, c.window_background))],
        )
        .rules(
            [WidgetState::HOVER, WidgetState::PRESSED].map(|state| {
                RuleSelector::on(WidgetState::SELECTED.union(state)).except(WidgetState::DISABLED)
            }),
            [IconProp::Color(c.tab_selected_background)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [cross(TAB_CLOSE_ICON_DISABLED_SHARE)],
        )
        .build();
    let mut tabs = TabWidget::new(
        WidgetOrigin::Native,
        bar,
        tab,
        label,
        indicator,
        close_button,
        close_icon,
        Some(TAB_ITEM_GAP),
        Some(TAB_INDICATOR_SIDE),
        // `tab.active_outward_corner_radius`: kde-more.md K868 (measured, probe Q38, a
        // `QTabWidget` North, the second of three tabs selected, light and dark, 1 and 2): the
        // selected tab's side lines run straight down to the bar's bottom row, the pane's line
        // meets them square, no blend outside them; `None` is the field's "does not curve out"
        None,
    );
    tabs.padding_from_height = Some([height, TAB_BORDER_WIDTH]);
    // `tab.layout`: kde-more.md K813 (measured, probe Q37): a document bar's line one device px at
    // every scale (rows 30 at 1, 38 at 1.25, 61 at 2), a framed bar's 1 logical px (2 device px at
    // 2); K814: tab 0 at x 1 framed, x 0 in document mode; K249, K440: a bar alone's line on the
    // tabs' last row, under their fills; K815: the overflow's two scroll buttons, no elision
    tabs.layout = Some(TabLayout::QTabBar);
    // `tab.scroll_button`: kde-more.md K815 (measured, probe Q37, a `QTabWidget`'s bar of 15 tabs
    // in 300, light and dark): two `QToolButton`s 16 wide (`PM_TabBarScrollButtonWidth`), the
    // bar's full height, at x 269 and 284; their ground, enabled and disabled, the Window colour
    // #eff0f1 / #202326 at 1, 1.25 and 2 in both directions, opaque over the tabs under them (K815
    // as amended 2026-12-25)
    tabs.scroll_button = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.window_background),
            PartProp::MinSize([Some(TAB_SCROLL_BUTTON_WIDTH), None]),
            PartProp::MaxSize([Some(TAB_SCROLL_BUTTON_WIDTH), None]),
            // `tab.scroll_button` corners: kde-more.md K1000 (measured): painted as a plain rect
            PartProp::Corners(Corners::NONE),
        ])
        .build();
    // `tab.scroll_arrow`: kde-more.md K815 (measured): the enabled arrow #424447 / #dbdbdc, the
    // one at an end of the strip #aaacad / #5d5f61, the Window group's arrowColor() (K43, K44),
    // enabled and from the Disabled group; as amended 2026-12-25 (`an_arrowfit2.py`, exact at 1.25
    // and 2, light and dark, both directions): an open chevron 9 high and 4.5 deep, a pen of 1,
    // square caps, mitred, K817's arrow turned, in K42's square of 10, and K42's pen of 1.001,
    // which the fit does not tell from 1; K1000 (measured, probe Q45, light and dark at 1, light at
    // 2, framed, in document mode and a bar alone): the pen 1.001, the arrow hovered and pressed
    // #3daee9 in both schemes, the button's ground unchanged, a disabled button hovered as at rest.
    // The hover's role is the other Breeze arrows' hoverColor() (K46, the View set's
    // DecorationHover); the default schemes do not tell it from DecorationFocus
    tabs.scroll_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Color(c.arrow),
            IconProp::Size(TAB_SCROLL_ARROW_SIZE),
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
        ])
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
            ],
            [IconProp::Color(c.decoration_hover)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.arrow_disabled)],
        )
        .build();
    // `tab.interaction`: kde-more.md K231 (Left and Right alone choose the next enabled tab, at
    // once, swapped from right to left, stopping at the ends; qtabbar.cpp `keyPressEvent`,
    // `setCurrentNextEnabledIndex` at qtbase v6.12.1), K164 (measured: the Right key, the focus
    // drawn on the current tab only), K936 (measured: Ctrl+Tab and Ctrl+Shift+Tab going round, Home
    // and End nothing), K937 (measured: a notch a tab, a touchpad's pixels sideways the strip)
    tabs.interaction = Some(TabInteraction::QTabBar);
    tabs
}

/// The toolbar: no fill of its own, its ground showing (the window's tools
/// area, [`bar_background`], under a top tool bar, kde-more.md K950; the
/// window's fill under a bottom or side one, K971; kde.md B21), with no line
/// of its own (the line in a top
/// tool bar's last row is the window's tools area's, kde-more.md K950;
/// kde.md B21), no corners (Breeze draws no frame round the tool
/// bar, platform-facts.md (§2.13), where 0.7.2 took
/// `defaults.border.corner_radius`), no shadow and
/// ToolBar_ItemMargin's padding; its items edge to edge. Its buttons are
/// flat, rounded as the push button's frame
/// ([`TOOLBAR_BUTTON_CORNER_RADIUS`]), their box 1 inside the widget's
/// ([`TOOLBAR_BUTTON_MARGIN`]) and their content 4 inside the line
/// ([`TOOLBAR_BUTTON_PADDING`]): nothing at rest; hovered, a transparent fill outlined in Highlight;
/// pressed, Highlight at the blend alpha, outlined so; checked, ButtonText at
/// 0.125 in the plain button pen, outlined in Highlight under the pointer and
/// pressed (0.7.2's `button_checked_border_color`); each outline at the
/// default border width (0.7.2: drawn at `button.border.line_width`, which
/// is `defaults.border.line_width` where unstated). The labels in the
/// toolbar font `font` (0.7.2: `toolbar.font` is `defaults.font` where
/// unstated), disabled in the tool bar's Disabled WindowText, the icons at
/// the toolbar's icon size `icon_size` (0.7.2:
/// `toolbar.icon_size` is `defaults.icon_sizes.toolbar` where unstated). The
/// buttons' Highlight line is that of the scheme as read (`as_read`), before
/// a background window's effects (kde-more.md K343).
fn toolbar(
    c: &SchemeColors,
    as_read: &SchemeColors,
    font: &TextStyle,
    icon_size: f32,
    motion: KdeMotion,
    window_active: bool,
) -> ToolbarWidget {
    let bar = RuleBuilder::new(PartStyle::default())
        .base([
            // `toolbar.bar` fill: kde.md B21: `CE_ToolBar` is `emptyControl`, the tool bar paints
            // nothing; kde-more.md K950 (measured, probe Q42): the Header-coloured block under a
            // top tool bar is the window's (`window.tools_area`); K971 (measured, probe Q43): a
            // bottom or left tool bar shows the Window colour, #eff0f1 / #202326, active and
            // inactive, a marked Header Inactive colour absent
            PartProp::Fill(Paint::None),
            // `toolbar.bar` stroke: kde-more.md K950 (measured, probe Q42): the bars' own grabs
            // draw no line, the tool bar leaving the window's line visible through its last row
            // (`window.tools_area`); kde.md B21: `CE_ToolBar` is `emptyControl`; K951 (measured):
            // a tool bar at the bottom or at the left shows no line
            PartProp::Stroke(Stroke::None),
            // `toolbar.border.corner_radius`: platform-facts.md (§2.13): none, Breeze draws no
            // frame round the tool bar (CE_ToolBar is emptyControl, breezestyle.cpp:1466-1467 at
            // breeze f0b1d75)
            PartProp::Corners(Corners::NONE),
            // `toolbar.border.shadow_enabled`: platform-facts.md §2.13 border.shadow_enabled:
            // CE_ToolBar paints nothing, no shadow
            PartProp::Shadows(None),
            PartProp::Padding(Edges::symmetric(
                TOOLBAR_PADDING_VERTICAL,
                TOOLBAR_PADDING_HORIZONTAL,
            )),
        ])
        .build();
    // `toolbar.button_hover_border_color`: platform-facts.md (§2.13), Highlight, 1 px: the pen of
    // a hovered, keyboard-focused or pressed flat button (breezehelper.cpp
    // `Helper::renderButtonFrame` at breeze v6.8.4); kde-more.md K343 (measured): #3daee9 in a
    // background window under the Inactive effects too, which the effects do not reach, where the
    // bar, the icons and the fills follow them
    let hover_outline = frame_line(as_read.selection_background);
    let highlight = as_read.selection_background;
    let button = RuleBuilder::new(PartStyle::default())
        .base([
            // `toolbar.button` fill at rest: kde-more.md K268 (measured): the button's ground at rest
            // and under the pointer alike, where the hover has no fill (platform-facts.md §2.13);
            // K821 (measured): the bar's own behind the extension button, a tool button too
            PartProp::Fill(Paint::None),
            PartProp::Corners(Corners::uniform(TOOLBAR_BUTTON_CORNER_RADIUS)),
            PartProp::StrokeInset(FRAMED_CONTROL_PATH_INSET),
            PartProp::Margin(Edges::all(TOOLBAR_BUTTON_MARGIN)),
            PartProp::Padding(Edges::all(TOOLBAR_BUTTON_PADDING)),
            // `toolbar.button` stroke: kde-more.md K149: at rest Breeze draws no line but keeps
            // the box 34 in every state (measured 2026-12-15) (breezehelper.cpp
            // `Helper::renderButtonFrame` at breeze v6.8.4). The line here is the model's device
            // for that constant box, not one Breeze draws: the hovered outline's colour at alpha
            // 0, which draws nothing and holds the outline's width at rest.
            frame_line(translucent(highlight, 0.0)),
            engine_fade(CONTROL_TRANSITION, motion),
            // kde-more.md K193: as the push button's (`BUTTON_FADES`), the line on the flags whose
            // rules below give the highlighted line, hovered and pressed
            flag_fades(
                motion,
                &[
                    breeze_fade(
                        WidgetState::PRESSED,
                        WidgetState::NONE,
                        PartStated::FILL,
                        FadeDrawn::Leaving,
                    ),
                    breeze_fade(
                        WidgetState::HOVER | WidgetState::PRESSED,
                        WidgetState::NONE,
                        PartStated::STROKE,
                        FadeDrawn::Leaving,
                    ),
                ],
            ),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            [fill(TOOLBAR_BUTTON_HOVER_BACKGROUND), hover_outline.clone()],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            // `toolbar.button_checked_border_color`: platform-facts.md (§2.13), the plain button
            // pen kept on a checked flat button (breezehelper.cpp `Helper::renderButtonFrame` at
            // breeze v6.8.4)
            [fill(c.toolbar_button_checked), frame_line(c.button_frame)],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER | WidgetState::CHECKED),
            [hover_outline.clone()],
        )
        // Pressed after checked: `renderButtonFrame`'s flat branch tests `down` first, so a
        // checked button pressed takes the pressed fill and the Highlight pen (breezehelper.cpp
        // `Helper::renderButtonFrame` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::PRESSED),
            [fill(c.toolbar_button_pressed), hover_outline.clone()],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `toolbar.button` DISABLED: kde-more.md K223 (measured): nothing, the pointer on it
            // included, the line the undrawn one of the rest (breezehelper.cpp
            // `Helper::renderButtonFrame` at breeze v6.8.4)
            [
                PartProp::Fill(Paint::None),
                frame_line(translucent(highlight, 0.0)),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::CHECKED),
            // `toolbar.button` checked, disabled: kde-more.md K223 (measured): the Disabled
            // ButtonText at FLAT_CHECKED_ALPHA in the push button's disabled line (breezehelper.cpp
            // `Helper::renderButtonFrame` at breeze v6.8.4)
            [
                fill(c.flat_checked_disabled),
                frame_line(c.button_disabled_frame),
            ],
        )
        .build();
    // Where the Header set is unknown, a disabled button's text and icon state no colour: they
    // take no other state's either
    let disabled_known = header_known(c, window_active);
    let [disabled_opacity, disabled_mode, disabled_color] =
        disabled_icon(c.toolbar_button_disabled_foreground);
    let button_icon = RuleBuilder::new(IconStyle::default())
        .base([IconProp::Size(icon_size)])
        // `toolbar.button_icon` HOVER, PRESSED: kde-more.md K268 (measured 2026-12-22): an
        // auto-raised tool button under the pointer, pressed or not, checked or not, draws its
        // icon's `QIcon::Active` pixmap, each channel lightened ([`lightened`]), the alpha kept:
        // Breeze's #232629 as #595d61 in light, #fcfcfc as #fdfdfd in dark; its ground unchanged
        // (breezestyle.cpp `drawToolButtonLabelControl` at breeze v6.8.4)
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [
                IconProp::RenderingMode(IconRenderingMode::Lightened),
                IconProp::Color(lightened(c.window_foreground)),
            ],
        )
        // `toolbar.button_icon` DISABLED: kde-more.md K224 (measured): the grey of the tool bar's
        // Disabled WindowText, the palette Breeze hands the icon engine where the widget's is not
        // the application's (breezehelper.cpp `Helper::coloredIcon` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [disabled_opacity, disabled_mode]
                .into_iter()
                .chain(disabled_known.then_some(disabled_color)),
        )
        .build();
    // Hovered and pressed, the label as at rest: drawToolButtonLabelControl letters an
    // auto-raised (toolbar) button in WindowText whatever the state (breezestyle.cpp:5666-5674 at
    // breeze f0b1d75); disabled, in the tool bar's Disabled WindowText
    // (`toolbar_button_disabled_foreground`): the button's disabled opacity, `DISABLED_OPACITY`,
    // is 1, so no fade draws it.
    let mut button_label = single_line(label(font, None));
    let (mut selectors, color) =
        rest_color_rules(&button_label, [WidgetState::HOVER, WidgetState::PRESSED]);
    if !disabled_known && color.is_some() {
        button_label.stated = button_label.stated.difference(TextStated::COLOR);
        selectors = vec![RuleSelector::on(WidgetState::NONE).except(WidgetState::DISABLED)];
    }
    // `toolbar.separator`: kde-more.md K239 (measured): separatorColor() of the bar's Header set,
    // the colour of the line under the bar, from the Disabled group in a disabled bar; on by
    // default, `ToolBarDrawItemSeparator` (breezestyle.cpp `drawIndicatorToolBarSeparatorPrimitive`
    // at breeze v6.8.4); where the system's colours leave the Header set unknown or its background
    // translucent, its colours not stated ([`header_line_known`])
    let line_known = header_line_known(c, window_active);
    let mut separator = RuleBuilder::new(PartStyle::default()).base([
        PartProp::Margin(TOOLBAR_SEPARATOR_MARGIN),
        PartProp::MinSize([Some(TOOLBAR_SEPARATOR_LINE_WIDTH), None]),
    ]);
    if line_known {
        separator = separator.base([fill(c.toolbar_border)]).rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(c.toolbar_separator_disabled)],
        );
    }
    let separator = separator.build();
    let mut toolbar = ToolbarWidget::new(
        WidgetOrigin::Native,
        bar,
        button,
        RuleBuilder::new(button_label)
            .rules(selectors, color)
            .rules(
                disabled_known.then(|| RuleSelector::on(WidgetState::DISABLED)),
                [TextProp::Color(c.toolbar_button_disabled_foreground)],
            )
            .build(),
        button_icon,
        separator,
        Some(TOOLBAR_ITEM_GAP),
    );
    // backlog 2214; kde-more.md K140: Qt Widgets makes every tool bar button with
    // `button->setFocusPolicy(Qt::NoFocus)`, the overflow button too, and KToolBar keeps it
    // (qtoolbarlayout.cpp `QToolBarLayout::createItem` at qtbase v6.12.1; ktoolbar.cpp at kxmlgui
    // v6.33.0). Kirigami's tool buttons do take the focus (qquickabstractbutton.cpp at qtdeclarative
    // v6.12.1): the toolkits differ, the preset follows Qt Widgets (S §3.1).
    toolbar.button_focus = Some(ToolbarButtonFocus::Never);
    toolbar.button_label_spaces = Some(TOOLBAR_BUTTON_LABEL_SPACES);
    // `toolbar.item_centring`: kde-more.md K266 (measured, scales 1 and 2): a lower item centred
    // in its row, the odd spare pixel below it (29 at y 8 in the row of 34 from y 6; 33 at y 6;
    // the icon button at y 7 in the row of 37)
    toolbar.item_centring = Some(WholePixelCentring::OddPixelBelow);
    // `toolbar.layout`: kde-more.md K821 (measured, probe Q37, a `QToolBar` movable and fixed, 6
    // buttons in 260, light and dark): the handle before the items of a movable bar, the extension
    // button at the trailing end, the popup modes' arrows
    toolbar.layout = Some(ToolbarLayout::QToolBar);
    // `toolbar.menu_arrow_room`: kde-more.md K821 (measured): a `MenuButtonPopup` button 48 wide
    // where the others are 28
    toolbar.menu_arrow_room = Some(TOOLBAR_MENU_ARROW_ROOM);
    // `toolbar.handle`: kde-more.md K821 (measured): two 1 px lines in the Header set's
    // separatorColor() (#b9bbbd / #535659, `toolbar_border`) at x 9 and 13, y 6..40, the items'
    // rows, in a bar whose padding is 6 and whose first button starts at 16 (6 in a fixed bar):
    // a box 5 wide, 3 after the padding and 2 before the items, its extent 10
    // (`PM_ToolBarHandleExtent`). As amended 2026-12-25, right to left the handle stands at the
    // bar's right end, its lines at x 247 and 251 (dev 494-495 and 501-502 at 2) in a bar 260 wide,
    // the first button ending at 244: 2 from the padding's edge on the right and 3 before the items
    // on the left, the same left and right sides as left to right, not mirrored; the lines not
    // stated where the separators' colour is not ([`header_line_known`])
    let handle_lines = line_known.then(|| {
        PartProp::Stroke(Stroke::sides(
            StrokeSide::default(),
            StrokeSide {
                width: TOOLBAR_HANDLE_LINE_WIDTH,
                paint: Paint::Solid(c.toolbar_border),
            },
            StrokeSide::default(),
            StrokeSide {
                width: TOOLBAR_HANDLE_LINE_WIDTH,
                paint: Paint::Solid(c.toolbar_border),
            },
            StrokeAlign::Inside,
        ))
    });
    let handle = [
        PartProp::MinSize([Some(TOOLBAR_HANDLE_WIDTH), None]),
        PartProp::MaxSize([Some(TOOLBAR_HANDLE_WIDTH), None]),
        PartProp::MarginSides(
            Edges::new(
                0.0,
                TOOLBAR_HANDLE_MARGIN_RIGHT,
                0.0,
                TOOLBAR_HANDLE_MARGIN_LEFT,
            ),
            EdgeFlags::LEFT | EdgeFlags::RIGHT,
        ),
    ];
    toolbar.handle = RuleBuilder::new(PartStyle::default())
        .base(handle)
        .base(handle_lines)
        .build();
    // `toolbar.extension_button`: kde-more.md K821 (measured): 28 x 34 at the trailing end, the
    // items' height (`PM_ToolBarExtensionExtent` 28); as amended 2026-12-25, at rest its ground
    // #dee0e2 / #292c30 is the bar's own (`autoRaise`), no box and no fill drawn, at 1, 1.25 and 2
    // in both directions. K1002 (measured, probe Q45, light and dark at 1): hovered and pressed
    // the tool button's look, a rounded line #3daee9 hovered, the fill #4d3daee9 pressed. Not read:
    // the button focused or checked at rest, which states no look of its own
    toolbar.extension_button = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([Some(TOOLBAR_EXTENSION_WIDTH), None]),
            PartProp::MaxSize([Some(TOOLBAR_EXTENSION_WIDTH), None]),
            PartProp::Corners(Corners::uniform(TOOLBAR_BUTTON_CORNER_RADIUS)),
            PartProp::StrokeInset(FRAMED_CONTROL_PATH_INSET),
        ])
        .rule(
            RuleSelector::on(WidgetState::NONE).except(
                WidgetState::HOVER
                    | WidgetState::PRESSED
                    | WidgetState::DISABLED
                    | WidgetState::FOCUSED
                    | WidgetState::CHECKED,
            ),
            [PartProp::Fill(Paint::None), PartProp::Stroke(Stroke::None)],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(TOOLBAR_BUTTON_HOVER_BACKGROUND), hover_outline.clone()],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(c.toolbar_button_pressed), hover_outline],
        )
        .build();
    // `toolbar.extension_arrow`: kde-more.md K1016 (measured, probe Q45, light and dark at 1, 1.25
    // and 2, both directions): the style's own horizontal extension icon, drawn at the bar's icon
    // size, 22, a chevron toward the trailing side, #232629 / #fcfcfc, disabled #a0a1a3 / #686a6c,
    // the Window set's text and its Disabled text
    toolbar.extension_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(icon_size),
            IconProp::Color(c.window_foreground),
        ])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.checkbox_disabled_foreground)],
        )
        .build();
    toolbar
}

/// The status bar: the window's background (0.7.2:
/// `status_bar.background_color` is `defaults.background_color` where
/// unstated) with separatorColor's line at the default width along its top
/// edge only (kde.md B19: breezestyle.cpp:5313-5316 at breeze v6.8.2;
/// measured) and QStatusBar's padding on the physical sides of `direction`;
/// the UI font (0.7.2: `status_bar.font` is `defaults.font` where unstated).
fn status_bar(
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    direction: Direction,
) -> StatusBarWidget {
    let mut bar = PartStyle::default();
    // `status_bar.border.color`, `status_bar.border.line_width`: platform-facts.md (§2.14), ← the
    // defaults' border, kde.md U1, U27, B19: separatorColor's 1 px line along the top edge
    // (breezestyle.cpp:5313-5316 at breeze v6.8.2; measured)
    let top_line = |border: Color| {
        PartProp::Stroke(Stroke::sides(
            StrokeSide {
                // `status_bar.border.line_width`: kde.md U27: `PenWidth::Frame` 1
                width: layout.border_width,
                paint: Paint::Solid(border),
            },
            StrokeSide::default(),
            StrokeSide::default(),
            StrokeSide::default(),
            StrokeAlign::Inside,
        ))
    };
    // `status_bar.background_color`: platform-facts.md (§2.14), ← `defaults.background_color`;
    // `status_bar.border.color`: the same, ← `defaults.border.color`
    for prop in roles
        .window
        .background
        .map(fill)
        .into_iter()
        .chain(roles.window.border.map(top_line))
        .chain([PartProp::Padding(physical_edges(
            Edges::new(
                STATUS_BAR_PADDING_TOP,
                STATUS_BAR_PADDING_RIGHT,
                STATUS_BAR_PADDING_BOTTOM,
                STATUS_BAR_PADDING_LEFT,
            ),
            direction,
        ))])
    {
        bar.apply(&prop);
    }
    let mut status_bar = StatusBarWidget::new(
        WidgetOrigin::Native,
        bar,
        label(&typography.body, None),
        PartStyle::default(),
    );
    status_bar.item_gap = Some(STATUS_BAR_ITEM_GAP);
    status_bar
}

/// The sidebar, KPageView's page list in its `FlatList` face: the sidebar's
/// background where a palette states it, else the view's, its one line on
/// the edge towards the content in the frame's colour, unchanged by the
/// focus (kde-more.md K167, which corrects S2); its items a framed list's
/// rows ([`row_highlight`]): a hovered item in Highlight at 0.3 in a 1 px
/// line of Highlight at 0.8 (kde.md U21: breezestyle.cpp:4873-4874, :4883
/// at breeze v6.8.2; measured), the selected one in the selection's colours
/// (0.7.2: `sidebar.selection_background` and `selection_text_color` are
/// `defaults.selection_background` and `selection_text_color` where
/// unstated), in a side bar without the focus the inactive selection with
/// its text; each item 1 inside its row, its content 2 / 5 inside it, its
/// icon `icon_size`, the rows edge to edge (K167); the UI font in the view's
/// text (0.7.2: `sidebar.font` is `defaults.font` where unstated); disabled,
/// each colour from the Disabled group (K222). A section's heading is
/// Kirigami's, the UI font bold in the view's text at
/// [`SIDEBAR_SECTION_ALPHA`] (K1298).
#[allow(
    clippy::too_many_arguments,
    reason = "a disabled icon's colour comes from the scheme as read, before a background window's \
              effects"
)]
fn sidebar(
    c: &SchemeColors,
    as_read: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    bold_face: &Face,
    layout: &LayoutMetrics,
    icon_size: f32,
    direction: Direction,
) -> SidebarWidget {
    // kde-more.md K167 (measured 2026-12-15, KPageView's page list): one line, 1 px, on the edge
    // towards the content (the right one, the left one from right to left), in the frame's colour,
    // unchanged by the focus and the pointer: the view has `_breeze_borders_sides`, so
    // `drawFramePrimitive` draws it by `renderFrameWithSides` in `frameOutlineColor(palette)` and
    // returns before the side panel branch kde-more.md S2 read (breezestyle.cpp
    // `drawFramePrimitive`, breezehelper.cpp `renderFrameWithSides` at breeze v6.8.4;
    // kpageview_p.cpp at kwidgetsaddons v6.32.0).
    let inner_edge = |color: Color| {
        let line = StrokeSide {
            // `sidebar.border.line_width`: platform-facts.md (§2.12), ← the defaults' line width,
            // kde.md U27: `PenWidth::Frame` 1 (breezehelper.cpp `renderFrameWithSides` at breeze
            // v6.8.4)
            width: layout.border_width,
            paint: Paint::Solid(color),
        };
        let (left, right) = match direction {
            Direction::Ltr => (StrokeSide::default(), line),
            Direction::Rtl => (line, StrokeSide::default()),
        };
        PartProp::Stroke(Stroke::sides(
            StrokeSide::default(),
            right,
            StrokeSide::default(),
            left,
            StrokeAlign::Inside,
        ))
    };
    let container = RuleBuilder::new(PartStyle::default())
        // `sidebar.background_color`: platform-facts.md (§2.12), `[Colors:View]` BackgroundNormal
        // where no palette states the sidebar's
        .base([
            fill(roles.sidebar.background.unwrap_or(c.view_background)),
            // `sidebar.container` focus: kde-more.md K162, K167 (measured 2026-12-15): a focused
            // item view draws no ring, and KDE's side panels are item views (kde.md U21)
            PartProp::Focus(None),
        ])
        // `sidebar.border.color`: kde-more.md K167 (measured 2026-12-15): the frame's colour,
        // `list.container`'s line, the window's border colour (kde.md D12, U27; breezehelper.cpp
        // `frameOutlineColor` at breeze v6.8.4)
        .base(roles.window.border.map(inner_edge))
        // `sidebar.container` DISABLED: kde-more.md K222 (measured): the Disabled group's Base and
        // its frame's line on the same edge, a palette's side bar through the same effects
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                fill(
                    roles
                        .sidebar
                        .background
                        .map_or(c.view_disabled_background, |own| {
                            disabled(own, own, KdeRoleKind::Background, &c.disabled_effects)
                        }),
                ),
                inner_edge(c.disabled_frame),
            ],
        )
        .build();
    // Pressed, the hovered item's fill: KDE's side panels are item views (KIO's Places view draws
    // its rows through PE_PanelItemViewItem, kfileplacesview.cpp:161 at kio v6.30.0), which
    // Breeze draws with no pressed look (breezestyle.cpp:4817-4820 at breeze f0b1d75); the press
    // selects the item.
    // `sidebar.item` hovered: kde.md U21: Highlight at 0.3 in a 1 px line of Highlight at 0.8, as
    // a hovered list row (breezestyle.cpp:4873-4874, :4883 at breeze v6.8.2; measured); selected,
    // `sidebar.selection_background`: platform-facts.md (§2.12), ← `defaults.selection_background`;
    // in a side bar without the focus the list's Inactive colours, kde-more.md K167 (measured
    // 2026-12-15: the selected row #c2e0f5 / #1b4155, a hovered one #ecf5fb / #16232b in a line
    // #cce5f7 / #1a3a4b).
    let item = row_highlight(c, roles, layout, c.sidebar_hover, c.sidebar_hover_frame)
        .base([
            // `sidebar.item` corners: kde.md B11: `Frame_FrameRadius` 5, the list row's primitive
            // (kde.md U21); kde-more.md K167 reads a rounded rectangle; probe FP: the path radius
            // 4.5, [`FRAME_PATH_INSET`] inside the outline ([`FRAME_RADIUS`])
            PartProp::Corners(Corners::uniform(FRAME_RADIUS)),
            // `sidebar.item` margin and padding: kde-more.md K167 (measured 2026-12-15, KPageView's
            // page list in its `FlatList` face): the fill 1 inside the row on every side, the
            // content 3 / 6 from the row's edge, a framed list's (K150, D42); the padding counts
            // from the fill's edge, inside the margin (breezehelper.cpp `itemViewItemMargins`,
            // breezestyle.cpp `drawPanelItemViewItemPrimitive` at breeze v6.8.4)
            PartProp::Margin(Edges::all(LIST_ROW_MARGIN_HORIZONTAL)),
            PartProp::Padding(Edges::symmetric(
                LIST_ITEM_PADDING_HEIGHT,
                LIST_ITEM_PADDING_WIDTH + LIST_TEXT_MARGIN,
            )),
        ])
        .build();
    // Hovered and pressed, the label as at rest: the Places delegate pens `opt.palette.text()`
    // unless the row is selected and active (kfileplacesview.cpp:233-237 at kio v6.30.0).
    let item_label = RuleBuilder::new(item_text(label(&typography.body, Some(c.view_foreground))))
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
            ],
            [TextProp::Color(c.view_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            // `sidebar.selection_text_color`: platform-facts.md (§2.12), ←
            // `defaults.selection_text_color`
            [TextProp::Color(roles.selection.foreground)],
        )
        // `sidebar.item_label` in a side bar without the focus: kde-more.md K167 (measured
        // 2026-12-15): the selected row lettered in the view's text, as `list.item_label`'s
        // (issue #4's L2)
        .rule(
            RuleSelector::on(WidgetState::SELECTED.union(WidgetState::UNFOCUSED_VIEW)),
            [TextProp::Color(c.selection_unfocused_foreground)],
        )
        // `sidebar.item_label` on a disabled row: kde-more.md K219 (measured 2026-12-16): the
        // Disabled Text, as `list.item_label`'s
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.view_disabled_foreground)],
        )
        // `sidebar.item_label` selected in a disabled side bar: kde-more.md K222 (measured): the
        // Disabled group's HighlightedText, as `list.item_label`'s
        .rule(
            RuleSelector::on(WidgetState::DISABLED.union(WidgetState::SELECTED)),
            [TextProp::Color(c.disabled_text)],
        )
        .build();
    // `sidebar.item_icon` size: kde-more.md K167 (measured 2026-12-15): 16 x 16, the view's
    // `iconSize`, else `PM_SmallIconSize`, the icon theme's small size (kde.md R8), as the list's
    // (kde-more.md K153)
    let item_icon = RuleBuilder::new(IconStyle::default())
        .base([IconProp::Size(icon_size)])
        // `sidebar.item_icon` DISABLED: kde-more.md K224 (measured): a view's row, as
        // `list.item_icon`
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            disabled_icon(as_read.window_foreground),
        )
        .build();
    // `sidebar.section_header`: kde-more.md K1298 (measured, Kirigami's `ListSectionHeader` in a
    // `ListView` on the View set, light and dark): the general font, bold, at opacity 0.75, its
    // text 18 high, the bold face's text line; the model states a text's opacity as its colour's
    // alpha. Dolphin's places panel letters its own regular and weaker, on the Window set, where
    // this side bar does not stand. A disabled side bar's heading was not read
    let mut section_header = item_text(label(
        &typography.body,
        Some(c.view_foreground.with_alpha(SIDEBAR_SECTION_ALPHA)),
    ));
    section_header.weight = SIDEBAR_SECTION_WEIGHT;
    section_header.centre_baseline = section_header
        .centre_baseline
        .map(|_| centre_baseline_px(bold_face, section_header.size_px));
    section_header.line_height = text_line_px(bold_face, section_header.size_px);
    section_header.stated |= TextStated::WEIGHT | TextStated::LINE_HEIGHT;
    let mut sidebar = SidebarWidget::new(
        WidgetOrigin::Native,
        container,
        item,
        item_label,
        item_icon,
        RuleBuilder::new(section_header).build(),
        Some(SIDEBAR_ITEM_GAP),
    );
    sidebar.width = Some(SidebarWidth::Fixed(SIDEBAR_WIDTH));
    sidebar.section_header_height = Some(SIDEBAR_SECTION_HEIGHT);
    sidebar.section_header_room_above = Some(SIDEBAR_SECTION_ROOM_ABOVE);
    sidebar.section_header_inset = Some(SIDEBAR_SECTION_INSET);
    sidebar.icon_inset = Some(SIDEBAR_ICON_INSET);
    // `sidebar.icon_text_gap`, `sidebar.icon_room`: kde-more.md K167 (measured 2026-12-15): the text
    // from x 28 after the icon's 5 to 20, rows of 26 with the 16 px icon, the list's (K154)
    sidebar.icon_text_gap = Some(LIST_ICON_TEXT_GAP);
    sidebar.icon_room = Some(LIST_ICON_ROOM);
    // `sidebar.item_focus`: kde-more.md K278 (measured 2026-12-23): KPageView's page list draws
    // K267's rectangle on its current, unselected item while it has the focus, #23262a in dark,
    // nothing showing in light, 2 inside the cell's sides and 1 inside its top and bottom, the
    // leading line at the cell + 24 past the 16 px icon in the `FlatList` face; the rules of
    // `item_focus`, the list's
    sidebar.item_focus = item_focus(as_read, layout).build();
    // `sidebar.interaction`: kde-more.md K278, K301, K360, the page list in K537 and K549
    // (measured): KPageView's page list, the item view's rules and its own on a current,
    // unselected item
    sidebar.interaction = Some(SidebarInteraction::KPageView);
    sidebar
}

/// The popover: the popover's background where a palette states it, else the
/// window's (0.7.2: `popover.background_color` is
/// `defaults.background_color` where unstated, `resolve_safety_nets`) in
/// the Popup's line at the default width (0.7.2: `popover.border`'s width
/// is `defaults.border`'s line width where unstated) with the Popup's own
/// radius, [`POPOVER_CORNER_RADIUS`] (0.7.2's `corner_radius_lg`, 8, has no
/// source), and the Popup's padding, its shadow ([`POPOVER_SHADOW`]) and its
/// fade ([`KIRIGAMI_TRANSITION`], kde-more.md K60); the UI
/// font (0.7.2: `popover.font` is `defaults.font` where unstated).
fn popover(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: KdeMotion,
) -> PopoverWidget {
    let mut panel = PartStyle::default();
    // `popover.background_color`: platform-facts.md (§2.16), ← `defaults.background_color`:
    // qqc2-desktop-style's Popup fills `Kirigami.Theme.backgroundColor` (Popup.qml `background`
    // at qqc2-desktop-style v6.31.0)
    let background = roles.popover.background.or(roles.window.background);
    // `popover.border.color`, `popover.border.line_width`: platform-facts.md (§2.16), kde.md D15:
    // the Popup's `linearInterpolation(backgroundColor, textColor, frameContrast)`, 1
    // (Popup.qml:50-51 at qqc2-desktop-style v6.31.0)
    for prop in background.map(fill).into_iter().chain([
        quick_line(layout.border_width, c.popover_border),
        PartProp::Corners(Corners::uniform(POPOVER_CORNER_RADIUS)),
        PartProp::Padding(Edges::symmetric(
            POPOVER_PADDING_VERTICAL,
            POPOVER_PADDING_HORIZONTAL,
        )),
        shadows(&POPOVER_SHADOW),
        fade(KIRIGAMI_TRANSITION, motion),
    ]) {
        panel.apply(&prop);
    }
    let mut popover = PopoverWidget::new(
        WidgetOrigin::Native,
        panel,
        PartStyle::default(),
        label(&typography.body, None),
    );
    // `popover.exit_transition`: kde-more.md K60: the popover's `exit`, opacity 1 to 0 in 200 ms,
    // ease-in-out quad, the same both ways (Popup.qml at qqc2-desktop-style v6.33.0)
    popover.exit_transition = Some(transition(KIRIGAMI_TRANSITION, motion.motion));
    // `popover.entrance_scale`: kde-more.md K60: its opacity alone changes, both ways, so its size
    // stays 1
    popover.entrance_scale = Some(1.0);
    popover
}

/// The switch's label, qqc2-desktop-style's Switch's own: `control.font`,
/// the General font (Switch.qml:74 at qqc2-desktop-style v6.31.0;
/// qquicktheme.cpp:41, :97 at qtdeclarative v6.11.2; kdeplatformtheme.cpp:140-141,
/// :176-178 at plasma-integration v6.5.3), in `Kirigami.Theme.textColor`
/// (:75), `[Colors:Window]` ForegroundNormal (plasmadesktoptheme.cpp:289 at
/// Kirigami 8319acc7), which hover, press and the on state leave alone
/// (Switch.qml:64-83 reads none of them); disabled, the Disabled group's
/// (plasmadesktoptheme.cpp:273-274), Disabled `[Colors:Window]`
/// ForegroundNormal, at [`SWITCH_LABEL_DISABLED_OPACITY`] (:72), on or off.
fn switch_label(c: &SchemeColors, typography: &Typography) -> RuleSet<TextStyle, TextProp> {
    let same = [
        RuleSelector::on(WidgetState::HOVER),
        RuleSelector::on(WidgetState::PRESSED),
        RuleSelector::on(WidgetState::CHECKED),
    ];
    RuleBuilder::new(label(&typography.body, Some(c.window_foreground)))
        .rules(same, [TextProp::Color(c.window_foreground)])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(
                c.disabled_text.mul_alpha(SWITCH_LABEL_DISABLED_OPACITY),
            )],
        )
        .build()
}

/// The switch: qqc2-desktop-style's SwitchIndicator, a track of an exact
/// size and radius, off in the Button set's tint and on in Highlight laid
/// over it, outlined in handleBorderColor off and in Highlight on; a round
/// handle of an exact diameter in the Button set's background, outlined in
/// handleBorderColor whether on or off (0.7.2: `unchecked_thumb_background`
/// and `unchecked_thumb_diameter` are the on handle's where unstated);
/// disabled, the Disabled group's colours for the track, its outline and the
/// handle, the on track's apart (0.7.2: `switch.disabled_opacity` is
/// `defaults.disabled_opacity` where unstated). No fill reads the pointer;
/// the off track's line and the handle's turn DecorationHover under the
/// pointer or with the keyboard focus (kde.md D39), and a disabled handle's
/// line is the Disabled group's (D40). The handle slides in
/// [`SWITCH_TRANSITION`], the track's colours change at once (kde-more.md
/// K54). Its label [`switch_label`], after the track at
/// [`SWITCH_LABEL_GAP`], keeping to it.
fn switch(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    motion: KdeMotion,
) -> SwitchWidget {
    let track_outline = |color| quick_line(SWITCH_TRACK_BORDER_WIDTH, color);
    let track = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.switch_off),
            track_outline(c.switch_frame),
            PartProp::Corners(Corners::uniform(SWITCH_TRACK_RADIUS)),
            PartProp::MinSize([Some(SWITCH_TRACK_WIDTH), Some(SWITCH_TRACK_HEIGHT)]),
            PartProp::MaxSize([Some(SWITCH_TRACK_WIDTH), Some(SWITCH_TRACK_HEIGHT)]),
            // `switch.track` focus: kde-more.md K1294 (measured, qqc2-desktop-style's `Switch`, off
            // and on, light and dark): no ring, nothing outside the switch's own outline; what
            // shows the keyboard's focus is the handle's outline in #3daee9, and the off track's
            // (`FOCUS_VISIBLE` below)
            PartProp::Focus(None),
            // kde-more.md K54: the line and track colours change at once (SwitchIndicator.qml at
            // qqc2-desktop-style v6.33.0)
            fade(NO_TRANSITION, motion),
        ])
        // `switch.hover_unchecked_background`: platform-facts.md (§2.21), no fill reads `hovered`,
        // "the same, the rest fill", stated for `HOVER` (spec §2, `from_state`), before the rules of
        // the states that replace it; pressed the same: the track's colours read no `pressed`
        // or `hovered`, `pressed` only stops the handle's slide (qqc2-desktop-style
        // SwitchIndicator.qml:49, :62, :81 at v6.31.0).
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
            ],
            [fill(c.switch_off)],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [fill(c.switch_on), track_outline(c.selection_background)],
        )
        // kde.md D39: the off track's line in DecorationHover under the pointer or with the
        // keyboard focus; the on track keeps Highlight (SwitchIndicator.qml:30, :50 at
        // qqc2-desktop-style v6.31.0).
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::CHECKED),
                RuleSelector::on(WidgetState::FOCUS_VISIBLE).except(WidgetState::CHECKED),
            ],
            [track_outline(c.button_decoration_hover)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                fill(c.switch_disabled_off),
                track_outline(c.switch_disabled_frame),
            ],
        )
        // kde-more.md K223 (measured): the pointer keeps its line on a disabled off track and on a
        // disabled handle, DecorationHover from the Disabled group.
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::HOVER)
                .except(WidgetState::CHECKED),
            [track_outline(c.button_decoration_hover_disabled)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::CHECKED),
            [
                fill(c.switch_disabled_on),
                track_outline(c.disabled_highlight),
            ],
        )
        .build();
    let thumb_outline = quick_line(SWITCH_THUMB_BORDER_WIDTH, c.switch_frame);
    let thumb = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.button_background),
            thumb_outline.clone(),
            PartProp::MinSize([Some(SWITCH_THUMB_DIAMETER), Some(SWITCH_THUMB_DIAMETER)]),
            PartProp::MaxSize([Some(SWITCH_THUMB_DIAMETER), Some(SWITCH_THUMB_DIAMETER)]),
            // `switch.thumb` shadow: none: kde-more.md K867 (measured): no ink besides the track,
            // its fill and the handle
            PartProp::Shadows(None),
            fade(SWITCH_TRANSITION, motion),
        ])
        // The on thumb: `switch.thumb_background`, platform-facts.md (§2.21), `[Colors:Button]`
        // BackgroundNormal, `thumb_border_color`, platform-facts.md (§2.21), handleBorderColor,
        // the off track's, and `thumb_diameter` (the constant's citation); stated for `CHECKED`
        // (spec §2, `from_state`), before the disabled rule.
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [
                fill(c.button_background),
                thumb_outline,
                PartProp::MinSize([Some(SWITCH_THUMB_DIAMETER), Some(SWITCH_THUMB_DIAMETER)]),
                PartProp::MaxSize([Some(SWITCH_THUMB_DIAMETER), Some(SWITCH_THUMB_DIAMETER)]),
            ],
        )
        // kde.md D39: the handle's line in DecorationHover under the pointer or with the keyboard
        // focus (SwitchIndicator.qml:78 at qqc2-desktop-style v6.31.0).
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::FOCUS_VISIBLE),
            ],
            [quick_line(
                SWITCH_THUMB_BORDER_WIDTH,
                c.button_decoration_hover,
            )],
        )
        // kde.md D40: disabled, the handle's line from the Disabled group (SwitchIndicator.qml:30,
        // :78 at qqc2-desktop-style v6.31.0).
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                fill(c.button_disabled_background),
                quick_line(SWITCH_THUMB_BORDER_WIDTH, c.switch_disabled_frame),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::HOVER),
            [quick_line(
                SWITCH_THUMB_BORDER_WIDTH,
                c.button_decoration_hover_disabled,
            )],
        )
        .build();
    let mut switch = SwitchWidget::new(
        WidgetOrigin::Native,
        track,
        thumb,
        switch_label(c, typography),
        // `label_side`, `label_gap`, `label_gap_stretches`: qqc2-desktop-style's Switch draws the
        // indicator at the control's left padding and its label after it, the label's left
        // padding the indicator's width plus `spacing` (Switch.qml:31-33, :70 at
        // qqc2-desktop-style v6.31.0), `spacing: Kirigami.Units.smallSpacing` (:26), 4
        // (units.cpp:37 at Kirigami 8319acc7), the label left-aligned (:79), so it keeps to the
        // switch; kde-more.md K911 (measured, probe Q40, both directions, natural and 300 wide):
        // the text after the indicator, 4 from it, beside it at any width.
        Some(LabelSide::Trailing),
        Some(SWITCH_LABEL_GAP),
        Some(false),
        // `switch.show_state_glyphs`: kde-more.md K867 (measured, probe Q38, a qqc2-desktop-style
        // `Switch` without text, off and on, light and dark): the indicator holds the track, its
        // fill and the handle alone, no glyph
        Some(false),
        // `switch.disabled_opacity`: platform-facts.md (§2.1.6), kde.md D44, D6: 1.0, a disabled
        // switch is drawn in the Disabled group's colours, not faded
        Some(roles.disabled_opacity),
    );
    // `switch.thumb_inset`: kde-more.md K830 (measured, probe Q37, a qqc2-desktop-style `Switch`
    // off and on, light and dark, both directions): the 18 x 18 handle flush with the 36 wide
    // indicator's ends, at x 0 off and x 18 on, right to left mirrored
    switch.thumb_inset = Some(SWITCH_THUMB_INSET);
    // `switch.slide_fill`: kde-more.md K190: the checked fill a rectangle from the track's leading
    // end to the thumb's far edge, so it follows the thumb, the lines changing at once
    // (private/SwitchIndicator.qml at qqc2-desktop-style v6.33.0); K337 (measured, light, 1): the
    // fill follows the thumb both ways, right to left mirrored
    switch.slide_fill = Some(SlideFill::BreezeTrack);
    switch
}

/// The dialog: Kirigami's, drawn in the window (`docs/archive/todo_v0.8.3_kde-spec.md`
/// §3.1): the View set's background where a palette states it, else
/// Breeze's (kde-more.md K135: `Dialog.qml` `background` at kirigami
/// v6.33.0), in a card's line, 1 px, the fill beside it (K216), rounded by
/// [`DIALOG_CORNER_RADIUS`], with [`DIALOG_PADDING`] round the content and
/// the header's and the footer's own, their lines in the Window set's
/// interpolation (K136), its shadow ([`DIALOG_SHADOW`]), centred, with icons
/// on its buttons and a close button (K65, K67, K136), with no size limits
/// (spec §5, `Z2`: no source gives KDE's; 0.7.2's 320 / 560 / 140 / 600 are
/// uncited, a listed difference of the parity tests); the title a heading
/// of level 1, the UI font × 1.35 at normal weight (K136), the body in the
/// UI font (0.7.2: `dialog.body_font` is `defaults.font` where unstated);
/// KStyle's message box icon size; the buttons' gap, order, roles' order and
/// place, no default button (K375 to K378), and
/// Kirigami's entrance, 36 px upwards in [`KIRIGAMI_TRANSITION`] (K62), none
/// under `motion` collapsed (spec §6, resolution step 2).
fn dialog(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    motion: KdeMotion,
) -> DialogWidget {
    let mut panel = PartStyle::default();
    // `dialog.panel` fill: kde-more.md K135: the View set's BackgroundNormal (Dialog.qml
    // `background` at kirigami v6.33.0)
    for prop in roles
        .dialog
        .background
        .or(roles.view.background)
        .map(fill)
        .into_iter()
        .chain([
            quick_line(DIALOG_BORDER_WIDTH, c.card_border),
            PartProp::Corners(Corners::uniform(DIALOG_CORNER_RADIUS)),
            PartProp::Padding(DIALOG_PADDING),
            shadows(&DIALOG_SHADOW),
        ])
    {
        panel.apply(&prop);
    }
    let mut icon = IconStyle::default();
    icon.apply(&IconProp::Size(DIALOG_ICON_SIZE));
    let mut title = label(&typography.body, None);
    if let Some(title1) = &typography.title1 {
        title.size_px = title1.size_px;
        title.defined_size = title1.defined_size;
        title.weight = title1.weight;
        title.line_height = title1.line_height;
        title.centre_baseline = title1.centre_baseline;
        title.line_gap = title1.line_gap;
    }
    let mut dialog = DialogWidget::new(
        WidgetOrigin::Native,
        panel,
        title,
        label(&typography.body, None),
        icon,
        DIALOG_BUTTON_GAP,
        Some(DIALOG_BUTTON_ORDER),
        dialog_entrance(Some(DIALOG_ENTRANCE), motion.motion),
    );
    dialog.entrance_distance = Some(DIALOG_ENTRANCE_DISTANCE);
    dialog.entrance_transition = Some(transition(KIRIGAMI_TRANSITION, motion.motion));
    // kde-more.md K62, K189: closing, `opacity` 1 to 0 in 200 ms, ease-in-out quad, `y` bound to
    // `gridUnit * 2 * (1 - opacity)`: the entrance backwards (Dialog.qml at kirigami v6.33.0)
    dialog.exit_transition = Some(transition(KIRIGAMI_TRANSITION, motion.motion));
    dialog.window_margin = Some(DIALOG_WINDOW_MARGIN);
    dialog.button_align = Some(DIALOG_BUTTON_ALIGN);
    dialog.button_roles = Some(Arc::from(DIALOG_BUTTON_ROLES));
    dialog.default_button = Some(DIALOG_DEFAULT_BUTTON);
    // kde-more.md K189: `implicitWidth` the widest of the content, the header and the footer with
    // the paddings (Dialog.qml at kirigami v6.33.0)
    dialog.width_from_content = Some(true);
    // kde-more.md K65: in the window, centred both ways (Dialog.qml at kirigami v6.33.0)
    dialog.placement = Some(DialogPlacement::Centered);
    // kde-more.md K67: OK `dialog-ok`, Cancel `dialog-cancel` (kstyle.cpp `standardIcon`,
    // breezestyle.cpp `styleHint` at breeze v6.8.4; DialogButtonBox.qml at qqc2-desktop-style
    // v6.33.0)
    dialog.button_icons = Some(true);
    dialog.header_padding = Some(DIALOG_HEADER_PADDING);
    dialog.footer_padding = Some(Edges::all(DIALOG_FOOTER_PADDING));
    // kde-more.md K255 (measured): the header, the footer and the panel's background, a
    // `ShadowedRectangle` with a border of 1, share the panel's outer box, so the header's and the
    // footer's paddings count from the outer edge, the 1 px line inside them (a header 51 high
    // with its close button, the button 8 below the outer top and 8 in from the outer right edge)
    dialog.header_footer_from_outer_edge = Some(true);
    dialog.area_line = Some(Stroke::uniform(DIALOG_AREA_LINE_WIDTH, c.popover_border));
    // kde-more.md K136: both, the header's and the footer's, while the content scrolls
    dialog.area_line_placement = Some(DialogAreaLinePlacement::HeaderAndFooter);
    // kde-more.md K136: a flat tool button, `window-close-symbolic`, at the title's right, shown
    // by default (DialogHeaderTopContent.qml at kirigami v6.33.0)
    dialog.close_button = Some(true);
    // kde-more.md K269 (4), K334 (4), K405, K753, K754 (measured): the title `h` high beside the
    // close button's box 34 high stands `r((34 − h) / 2)` below its top, `ceil((34 − ceil(h)) /
    // 2)` alike, a whole logical pixel, the odd one above (25 high: y 13, 5 above and 4 below, at
    // scales 1 and 2; seven title sizes, 18 to 35 high, at 1; whole heights 18 to 33 at 1, 1.25
    // and 1.5, 216 of 216, and fractional ones 24.2 to 30.7, 432 of 432, light and dark)
    dialog.title_placement = Some(DialogTitlePlacement::RoundedHalfUp);
    // `dialog.text_align`: kde-more.md K1296 (measured, a `Kirigami.PromptDialog`, with a width and
    // without, left to right): the text and the title at the content's leading side
    dialog.text_align = Some(DialogTextAlign::Start);
    // `dialog.title_close_gap`, `dialog.button_row_stacks`: kde-more.md K255, K833 (measured, probe
    // Q37, a `Kirigami.Dialog` with a long title and five standard buttons in a 1200 and a 360
    // window, light and dark, 1, 1.25 and 2): the title's end 4 before the close button's box, the
    // title elided there in the narrow window; the five buttons in one row, each narrower (84 to
    // 64), never stacked
    dialog.title_close_gap = Some(DIALOG_TITLE_CLOSE_GAP);
    dialog.button_row_stacks = Some(false);
    // `dialog.button_row_shares`: kde-more.md K1070 (measured, probe Q47, a `Kirigami.Dialog` with
    // five sets of standard buttons and with custom footer actions, the window 1200 wide down to
    // 100, 33 widths, light, 1): each standard button an equal share of the footer less its padding
    // and gaps, at most its natural width, no least width, 33 of 33 widths for each set
    dialog.button_row_shares = Some(DialogButtonShares::EqualUpToNatural);
    // `dialog.interaction`: Kirigami's, as the dialog's look is (K269, K377; the datums decision's
    // §12): kde-more.md K377 (measured: no default button, Return and Enter press nothing, Escape
    // rejects), K234 (measured, Kirigami: the first focus on the dialog, the Tab order, Space at
    // the release, the focus given back), K189 (Kirigami's `CloseOnReleaseOutside`), K939 to K944
    // (measured, probe Q42: the focus on a later opening, Ctrl+Return and the fields' Return,
    // Escape at the press, the scrim's press and release both outside, the whole Tab order going
    // round, the focus given back after every way of closing), K956 (measured: Space at the
    // release), K958 (measured: right to left mirrored, the Tab order kept, Left and Right among
    // the footer's buttons by their side)
    dialog.interaction = Some(DialogInteraction::KirigamiDialog);
    dialog
}

/// The combo box: a field of a least height and no least width (kde.md
/// U79: no source gives one) in the Button set's background, in the push
/// button's line (B4: breezehelper.cpp:705-706 through breezestyle.cpp:7865
/// at breeze v6.8.2; measured) at the default radius, with the push
/// button's shadow in an active window (`window_active`) but while open,
/// pressed or disabled (D31), and the padding inside its visible frame;
/// hovered, outlined in Highlight; open, a pressed button frame in
/// Highlight whatever the pointer does; disabled, the disabled button's
/// background and line (B13). The label in the UI font in ButtonText
/// (0.7.2: `combo_box.font` is `defaults.font` where unstated), the disabled
/// button's text when disabled; the arrow at ArrowSize in its column, in
/// ButtonText mixed towards Button, WindowText with the focus and no
/// pointer on it, the Disabled group's mix when disabled (kde-more.md K44:
/// breezestyle.cpp `drawComboBoxComplexControl` at breeze v6.8.4) (0.7.2:
/// `combo_box.disabled_opacity` is `defaults.disabled_opacity` where
/// unstated). The open list is the menu's panel without padding, its rows
/// over the line, at most 10 of them (kde-more.md K131, K132). A colour combo
/// box's list is at most 13 of the list view's rows, their highlight at
/// Breeze's margins of a view without a frame, a text over a colour black or
/// white (kde-more.md K133, K213, K214). The field's
/// padding is on the physical sides of `direction`. A row's icon is
/// `icon_size`, the icon theme's small size, a disabled row's
/// greyed from `as_read`, the scheme before a background window's effects.
#[allow(
    clippy::too_many_arguments,
    reason = "a disabled icon's colour comes from the scheme as read, before a background window's \
              effects, and an icon's size from the icon theme"
)]
fn combo_box(
    c: &SchemeColors,
    as_read: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    icon_size: f32,
    direction: Direction,
    window_active: bool,
    motion: KdeMotion,
) -> ComboBoxWidget {
    let field = RuleBuilder::with_exclusive(PartStyle::default(), DISABLED_OPEN_HOVER)
        // `combo_box.field` frame: kde.md B4, U25, U27: the push button's frame, the Button set's
        // face in a 1 px line of Button mixed with ButtonText, `Frame_FrameRadius` 5
        // (breezehelper.cpp:705-706 through breezestyle.cpp:7865 at breeze v6.8.2; measured)
        .base([
            fill(c.button_background),
            frame_line(c.button_frame),
            PartProp::StrokeInset(FRAMED_CONTROL_PATH_INSET),
            PartProp::Corners(Corners::uniform(FRAME_OUTLINE_RADIUS)),
            button_shadow(window_active),
            PartProp::Padding(physical_edges(
                Edges::new(
                    COMBO_BOX_PADDING_VERTICAL,
                    COMBO_BOX_PADDING_RIGHT,
                    COMBO_BOX_PADDING_VERTICAL,
                    COMBO_BOX_PADDING_LEFT,
                ),
                direction,
            )),
            PartProp::MinSize([Some(COMBO_BOX_MIN_WIDTH), Some(COMBO_BOX_MIN_HEIGHT)]),
            PartProp::Margin(Edges::all(COMBO_BOX_MARGIN)),
            // kde-more.md K197 (measured, design run 8), K50 corrected: a combo box that is not
            // editable has no fade, its hover line at once both ways; the press and the open list
            // at once too: `drawComboBoxComplexControl` calls the widget state engine's
            // `updateState` and `opacity` for its frame, but `registerWidget` registers a
            // `QComboBox` only with the combo box and input widget engines, so they find no data
            // (breezeanimations.cpp `registerWidget`; breezestyle.cpp `drawComboBoxComplexControl`;
            // breezewidgetstateengine.cpp `updateState` at breeze v6.8.4)
            fade(NO_TRANSITION, motion),
            PartProp::Fades(None),
            part_focus(roles, BUTTON_FOCUS_OFFSET, BUTTON_FOCUS_RADIUS),
        ])
        // `hover_background`: platform-facts.md (§2.24), a non-editable combo box is a button
        // frame whose hover turns only the pen Highlight (breezehelper.cpp:710-712 at breeze
        // f0b1d75), its fill stated for `HOVER` (spec §2, `from_state`).
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            // `combo_box.hover_border_color`: platform-facts.md (§2.24), Highlight
            // (breezehelper.cpp:710-712 at breeze f0b1d75)
            [
                fill(c.button_background),
                frame_line(c.selection_background),
            ],
        )
        .rules(
            [
                RuleSelector::on(WidgetState::OPEN),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            // `combo_box.open_background`, `combo_box.open_border_color`: platform-facts.md
            // (§2.24); pressed, the open combo box's look: drawComboBoxComplexControl passes
            // `down || checked` to renderButtonFrame (breezestyle.cpp:7821, :7823, :7860), which
            // fills mix(button, highlight, Blend_Value) and pens Highlight while down
            // (breezehelper.cpp:693-694, :710).
            [
                fill(c.button_pressed),
                frame_line(c.selection_background),
                PartProp::Shadows(None),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `combo_box.field` disabled: kde.md B13, R5: the disabled button's background and
            // line (breezestyle.cpp `drawComboBoxComplexControl` at breeze v6.8.4)
            [
                fill(c.button_disabled_background),
                frame_line(c.button_disabled_frame),
                PartProp::Shadows(None),
            ],
        )
        .build();
    // `combo_box.item_label`: kde-more.md K132 (measured 2026-12-15, `views_{light,dark}_x{1,2}.txt`
    // section 6: the current row's text #232629 on #bcdff1): the text in the Text colour, the
    // current row's too
    let item_label = RuleBuilder::new(item_text(label(&typography.body, Some(c.view_foreground))))
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
                RuleSelector::on(WidgetState::SELECTED),
            ],
            [TextProp::Color(c.view_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `combo_box.item_label` DISABLED: kde-more.md K219 (measured 2026-12-16): the Disabled
            // group's Text under the pointer, held and current too
            [TextProp::Color(c.view_disabled_foreground)],
        )
        .build();
    // Hovered and pressed, the label as at rest: drawComboBoxLabelControl letters a framed combo
    // box in ButtonText whatever the state (breezestyle.cpp:5789-5795 at breeze f0b1d75).
    let label = RuleBuilder::new(label(&typography.body, Some(c.button_foreground)))
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
            ],
            [TextProp::Color(c.button_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.button_disabled_foreground)],
        )
        .build();
    let chevron = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(COMBO_BOX_ARROW_SIZE),
            IconProp::Color(c.combo_arrow),
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
        ])
        .rule(
            RuleSelector::on(WidgetState::FOCUSED).except(WidgetState::HOVER),
            [IconProp::Color(c.window_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.combo_arrow_disabled)],
        )
        .build();
    // `combo_box.edit_chevron`: kde-more.md K160 (measured 2026-12-15): the editable box's arrow,
    // the same arrow in the same column, WindowText mixed 15 % towards Window at rest and with the
    // focus, hoverColor(), `[Colors:View]` DecorationHover, with the pointer on the arrow (design
    // run 9 M3 and core C8b `kde-measure/c8b/out_q2_sets_x1.txt`: #00ff00, the View set's, where
    // View, Button and Window differ, and Highlight #0000ff), the Disabled group's Text unmixed
    // where the box is disabled; pressed on the arrow as hovered, no pixel apart (K313, measured
    // 2026-12-23, the test scheme's #00ff00 too) (breezestyle.cpp `drawComboBoxComplexControl`:
    // `_helper->hoverColor` at breeze v6.8.4)
    let edit_chevron = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(COMBO_BOX_ARROW_SIZE),
            IconProp::Color(c.arrow),
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
            // kde-more.md K203 (measured, design run 9 `out_q2_*`): the hover colour fades both
            // ways in 100 ms in tenths, turned round; none while disabled or empty
            // (breezestyle.cpp `drawComboBoxComplexControl`, `comboBoxEngine` at breeze v6.8.4)
            icon_fades(
                motion,
                &[breeze_fade(
                    WidgetState::HOVER,
                    WidgetState::DISABLED,
                    IconStated::COLOR,
                    FadeDrawn::Both,
                )],
            ),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            [IconProp::Color(c.decoration_hover)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.view_disabled_foreground)],
        )
        .build();
    let list = RuleBuilder::new(PartStyle::default())
        // `combo_box.list`: kde-more.md K131, K2, K59: the menu's panel, its fill, line, corners,
        // shadow and KWin's fade, without padding.
        .base([
            fill(c.menu_background),
            outline(layout, c.window_border),
            PartProp::StrokeInset(FRAME_PATH_INSET),
            PartProp::Corners(Corners::uniform(MENU_PANEL_RADIUS)),
            shadows(&MENU_SHADOW),
            PartProp::Padding(Edges::all(COMBO_LIST_PADDING)),
            fade(POPUP_TRANSITION, motion),
            // `combo_box.list` margin: kde-more.md K132, its measurement of 2026-12-15
            // (`kde-measure/lists-tables/` `views_{light,dark}_x{1,2}.txt` section 6,
            // `combo_closed_light_x1.png`, `design-run-2/` `m5_combo.py`): the popup's x
            // and width are the widget's, its top the widget's row 31, where the visible frame is
            // rows 1 to 30 and columns 1 to 148 of 150; so the list touches the frame's lower edge
            // and reaches 1 past it at each side (qcombobox.cpp `QComboBox::showPopup` at qtbase
            // v6.12.1; breezestyle.cpp `SC_ComboBoxListBoxPopup` at breeze v6.8.4). Opened above
            // the box, the list's bottom is the box's top + 1, the frame's upper edge, so the
            // bottom margin is 0 too (kde-more.md K132, measured 2026-12-15, `m5_combo.py`).
            // K909 (measured, probe Q40, 1 and 2): for the plain box the same, the popup at the
            // combo's x and of its width, its top 1 above the combo's bottom, the field's lower
            // edge; the editable box's list: `combo_box.edit_list_as_plain`.
            PartProp::MarginSides(
                Edges::new(0.0, COMBO_LIST_SIDE_MARGIN, 0.0, COMBO_LIST_SIDE_MARGIN),
                EdgeFlags::ALL,
            ),
        ])
        .build();
    let item = RuleBuilder::new(PartStyle::default())
        // `combo_box.item` at rest: kde-more.md K132: only the pointer's row, the current one, has a
        // look; K1282 (measured): another row's ground is the panel's #f4f5f5 / #1c1f22; the margin
        // none, K862 (measured): the highlight covers the whole row; it changes at once, a list
        // row's (K51, K143)
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Shadows(None),
            PartProp::Margin(Edges::ZERO),
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::PRESSED),
                RuleSelector::on(WidgetState::SELECTED),
            ]
            .map(|s| s.except(WidgetState::DISABLED)),
            // `combo_box.item`: kde-more.md K132, K143: the pointer's row is the current one,
            // filled with Highlight at Blend_Value 0.3 in an opaque 1 px line of Highlight, where a
            // plain list's hovered row has its line at 0.8; the delegate draws it on
            // `State_Selected`, so the current row the keyboard moves looks the same; a press
            // changes nothing (breezestyle.cpp `ComboBoxItemDelegate::paint`,
            // `drawPanelItemViewItemPrimitive` at breeze v6.8.4); the fill as Qt's raster lays it,
            // the list's hovered row's; kde-more.md K862 (measured, probe Q38): #bcdff1 / #264a5e
            // in a 1 logical px line #3daee9 over the whole row, no inset, where a list view's
            // highlight is inset 1, so the popup's rows are not a list view's rows
            [
                fill(c.list_row_hover),
                outline(layout, c.selection_background),
                PartProp::Corners(Corners::uniform(COMBO_ROW_RADIUS)),
            ],
        )
        // `combo_box.item` DISABLED: kde-more.md K219 (measured): a disabled row draws nothing in any
        // state, which the theme states, so a toolkit's own hover is not left in its place
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                PartProp::Fill(Paint::None),
                PartProp::Stroke(Stroke::None),
                PartProp::Shadows(None),
            ],
        )
        .build();
    let item_icon = RuleBuilder::new(IconStyle::default())
        // `combo_box.item_icon` size: kde-more.md K1282 (measured): a theme's icon 16 x 16, the
        // icon theme's small size
        .base([IconProp::Size(icon_size)])
        // `combo_box.item_icon` DISABLED: kde-more.md K993, K1282 (measured, probes Q44 and Q79,
        // light and dark, 1 and 2): a disabled row draws a theme icon's Disabled pixmap, the
        // pointer on it or not, K224's look: #7f242424 for #232629, #8c8d8d over the row's #f4f5f5,
        // within 1 of K224's grey 37; every other row its Normal one, unchanged
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            disabled_icon(as_read.window_foreground),
        )
        .build();
    let mut combo_box = ComboBoxWidget::new(
        WidgetOrigin::Native,
        field,
        label,
        chevron,
        Some(COMBO_BOX_ARROW_AREA_WIDTH),
        // `combo_box.disabled_opacity`: platform-facts.md (§2.1.6), kde.md D44, B13: 1.0, a
        // disabled combo box is drawn in the Disabled group's colours, not faded
        // (breezestyle.cpp `drawComboBoxComplexControl` at breeze v6.8.4)
        Some(roles.disabled_opacity),
    );
    combo_box.list = list;
    combo_box.item = item;
    combo_box.item_label = item_label;
    combo_box.item_icon = item_icon;
    combo_box.item_icon_text_gap = Some(COMBO_ROW_ICON_TEXT_GAP);
    combo_box.item_icon_room = Some(COMBO_ROW_ICON_ROOM);
    combo_box.edit_chevron = edit_chevron;
    combo_box.text_end_room = Some(COMBO_BOX_TEXT_END_ROOM);
    combo_box.edit_arrow_inset = Some(COMBO_BOX_EDIT_ARROW_INSET);
    combo_box.arrow_inset = Some(COMBO_BOX_ARROW_INSET);
    // `combo_box.edit_height`: kde-more.md K254 (measured 2026-12-22, 288 of 288 frames): an
    // editable `QComboBox` draws `PE_FrameLineEdit` over the whole widget, max(text line + 2,
    // `MenuButton_IndicatorWidth` 20) + 2 x 6 high (breezestyle.cpp `comboBoxSizeFromContents`,
    // `drawFrameLineEditPrimitive` at breeze v6.8.4)
    combo_box.edit_height_from_line = Some([
        COMBO_BOX_ARROW_AREA_WIDTH + 2.0 * COMBO_BOX_FRAME_WIDTH,
        COMBO_BOX_TEXT_MARGIN + 2.0 * COMBO_BOX_FRAME_WIDTH,
    ]);
    combo_box.edit_height = combo_box.edit_height_for(typography.body.line_height);
    combo_box.row_padding = Some(COMBO_ROW_PADDING);
    combo_box.first_row_padding = Some(COMBO_FIRST_ROW_PADDING);
    combo_box.max_rows = Some(COMBO_MAX_ROWS);
    // the trailing side mirrored with the direction, as the field's padding is
    combo_box.swatch = Some(ColorSwatch::new(
        physical_edges(COMBO_SWATCH_FIELD_INSET, direction),
        COMBO_SWATCH_ROW_INSET,
        COMBO_SWATCH_RADIUS,
        COMBO_SWATCH_HIGHLIGHT_MARGIN,
        COMBO_SWATCH_TEXT_INSET,
        COMBO_SWATCH_DARK_TEXT_ABOVE,
        COMBO_SWATCH_MAX_ROWS,
    ));
    combo_box.list_exit_transition = Some(transition(POPUP_EXIT_TRANSITION, motion.motion));
    // `combo_box.list_enter_reaches_parent`: kde-more.md K185 (measured): the press that chose the
    // row and closed the list reaches the parent (qcombobox.cpp
    // `QComboBoxPrivateContainer::eventFilter`, `QComboBox::keyPressEvent` at qtbase v6.12.1)
    combo_box.list_enter_reaches_parent = Some(true);
    // `combo_box.edit_list_as_plain`: kde-more.md K909 (measured, probe Q40, light and dark, 1
    // and 2): a plain and an editable box of one size open the same popup, at the widget's x and
    // width, its top 1 above the widget's bottom; so round the editable field, the whole widget, the
    // list stands 0 at the sides and 1 over its lower edge, where the plain field's margin of 1
    // gives the list's -1 and 0; K981 (measured, probe Q44, light 1 and 2, dark 1): opened above,
    // the editable box's list stands as the plain box's, its bottom 1 below the widget's top
    combo_box.edit_list_as_plain = Some(true);
    // `combo_box.edit_focus`: kde-more.md K948 (measured, probe Q42): the `QFocusFrame`'s band,
    // Highlight at alpha 0x4d, 2 wide from 1 outside the widget to 1 inside it, its inner edge
    // rounded by 5 and its outer by 7 at every scale, the plain box's ring in the same place, so 1
    // inside the editable field, the whole widget; no inner line (K905); the frame at x 0
    // recoloured, the text field's focused line, under the band's inner column (K905's band 1
    // wide was the outer column alone); K949 (measured): shown for a Tab or Shift+Tab focus
    // alone, not for a click's focus nor after the window is made active again
    combo_box.edit_focus = Some(keyboard_band(
        roles,
        FIELD_FOCUS_OFFSET,
        BUTTON_FOCUS_RADIUS,
    ));
    // `combo_box.interaction`: kde-more.md K185 (measured: the keys, closed and open, plain and
    // editable), K132 (measured: the open list's hovered and current row the same)
    combo_box.interaction = Some(ComboBoxInteraction::QComboBox);
    // `combo_box.placeholder`: kde-more.md K820 (measured, probe Q37, `setPlaceholderText` on a
    // plain and an editable `QComboBox`, light and dark): #707d8a / #a1a9b1, the palette's
    // PlaceholderText, a line edit's (`input.placeholder`); DISABLED: kde-more.md K896 (measured,
    // probe Q39, an editable `QComboBox` and a `QLineEdit` with one placeholder, light and dark):
    // #c2c8ce / #42464a in both, the Disabled group's PlaceholderText, K223's
    combo_box.placeholder = RuleBuilder::new(TextStyle::default())
        .base([TextProp::Color(c.placeholder)])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.placeholder_disabled)],
        )
        .build();
    combo_box
}

/// The segmented control, kirigami-addons' `SegmentedButton` whole
/// (`docs/archive/todo_v0.8.3_kde-spec.md` §3.1; kde-more.md K18 to K35, at
/// kirigami-addons v1.16.2): no track (K18); each segment in the Window
/// set's background (K20) in its own 1 px line, Kirigami's interpolation
/// of that set (K23, the popover's line), the outer corners of the first
/// and the last rounded by [`SEGMENT_CORNER_RADIUS`] on the physical sides
/// of `direction` (K26), [`SEGMENT_PADDING`] (K27), no least height and at
/// least as wide as high (K28), on its faint line ([`SEGMENT_SHADOW`], none while pressed or
/// disabled, K31), changing in [`SEGMENT_TRANSITION`] towards a highlighted
/// look and at once back from it (K34); hovered,
/// pressed, selected or with the keyboard focus, the line in DecorationFocus
/// (K24, K33: no ring outside), pressed or selected filled in the Window
/// set's BackgroundAlternate (K21), the hover changing no fill (K22);
/// disabled, the Disabled group's colours (K32). The label in the UI font
/// in the Window set's text in every enabled state, the selected one too
/// (K30), the Disabled group's ForegroundInactive when disabled (K32).
/// No line between segments: their own lines overlap by one, the highlighted
/// one on top (K19, K25) (0.7.2:
/// `segmented_control.disabled_opacity` is `defaults.disabled_opacity`
/// where unstated).
fn segmented_control(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    direction: Direction,
    motion: KdeMotion,
) -> SegmentedControlWidget {
    let track = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            // `segmented_control.border.shadow_enabled`: platform-facts.md (§2.25): no shadow
            PartProp::Shadows(None),
            // kde-more.md K18; exceptions.md 862: no track, the segments side by side with no
            // room round them (templates/SegmentedButton.qml at kirigami-addons v1.16.2)
            PartProp::Padding(Edges::ZERO),
        ])
        .build();
    let line = |color: Color| quick_line(SEGMENT_BORDER_WIDTH, color);
    let r = SEGMENT_CORNER_RADIUS;
    let side_corners = |left: bool| {
        PartProp::Corners(Corners {
            radius: if left {
                CornerRadius::PerCorner {
                    top_left: r,
                    top_right: 0.0,
                    bottom_right: 0.0,
                    bottom_left: r,
                }
            } else {
                CornerRadius::PerCorner {
                    top_left: 0.0,
                    top_right: r,
                    bottom_right: r,
                    bottom_left: 0.0,
                }
            },
            ..Corners::uniform(r)
        })
    };
    let first_is_left = direction == Direction::Ltr;
    let highlighted = [
        RuleSelector::on(WidgetState::HOVER),
        // a disabled one answers the pointer over it alone (kde-more.md K223)
        RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
        RuleSelector::on(WidgetState::SELECTED),
        RuleSelector::on(WidgetState::FOCUS_VISIBLE),
    ];
    let segment = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.window_background),
            line(c.popover_border),
            PartProp::Corners(Corners::uniform(r)),
            PartProp::Padding(Edges::all(SEGMENT_PADDING)),
            // `segmented_control.segment` margin: none: kde-more.md K18: the segments in a row with
            // nothing round them; K19: their overlap is `segmented_control.segment_gap`
            PartProp::Margin(Edges::ZERO),
            PartProp::MinSize([None, Some(SEGMENT_MIN_HEIGHT)]),
            shadows(&SEGMENT_SHADOW),
            PartProp::Focus(None),
            // kde-more.md K34: each `Behavior` is on only while the segment is highlighted, so the
            // way back is at once
            fade(NO_TRANSITION, motion),
        ])
        .rule(
            RuleSelector::on(WidgetState::NONE).position(GroupPosition::First),
            [side_corners(first_is_left)],
        )
        .rule(
            RuleSelector::on(WidgetState::NONE).position(GroupPosition::Middle),
            [PartProp::Corners(Corners::NONE)],
        )
        .rule(
            RuleSelector::on(WidgetState::NONE).position(GroupPosition::Last),
            [side_corners(!first_is_left)],
        )
        .rules(
            highlighted,
            [
                line(c.window_decoration_focus),
                fade(SEGMENT_TRANSITION, motion),
            ],
        )
        .rules(
            [
                RuleSelector::on(WidgetState::PRESSED),
                RuleSelector::on(WidgetState::SELECTED),
            ],
            [fill(c.window_alternate)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED),
            [PartProp::Shadows(None)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                fill(c.disabled_highlight),
                line(c.segment_disabled_frame),
                PartProp::Shadows(None),
            ],
        )
        // `segmented_control.segment` disabled, hovered: kde-more.md K223 (measured): K24's
        // hovered line from the Disabled group, the disabled selected segment's
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::HOVER),
            [line(c.segment_disabled_selected_frame)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::SELECTED),
            [
                fill(c.segment_disabled_selected),
                line(c.segment_disabled_selected_frame),
            ],
        )
        .build();
    let label = RuleBuilder::new(label(&typography.body, Some(c.window_foreground)))
        .rules(highlighted, [TextProp::Color(c.window_foreground)])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.segment_disabled_foreground)],
        )
        .build();
    let mut control = SegmentedControlWidget::new(
        WidgetOrigin::Native,
        track,
        segment,
        label,
        // kde-more.md K19; backlog.md 177: no divider is drawn, the segments' own lines meet
        // (templates/SegmentedButton.qml at kirigami-addons v1.16.2)
        RuleBuilder::new(PartStyle::default())
            .base([PartProp::Fill(Paint::None), PartProp::Stroke(Stroke::None)])
            .build(),
        SEGMENT_SEPARATOR_WIDTH,
        // `segmented_control.disabled_opacity`: platform-facts.md (§2.1.6), kde-more.md K32: 1.0,
        // a disabled segment is drawn in its disabled colours, not faded
        Some(roles.disabled_opacity),
    );
    control.segment_gap = Some(SEGMENT_GAP);
    // `segmented_control.segment_at_least_square`: kde-more.md K28: a segment's width is the content
    // + 12, at least its height, which follows the font and the icon (`Layout.minimumWidth:
    // height`, components/SegmentedButton.qml at kirigami-addons v1.16.2)
    control.segment_at_least_square = Some(true);
    // `segmented_control.wraps`: kde-more.md K829 (measured, probe Q37, a `SegmentedButton` of four
    // actions in 160, light and dark): one row 30 high, its implicit width 361 past the room
    control.wraps = Some(false);
    control
}

/// The card: Kirigami's card in the card's background where a palette
/// states it, else the view's (0.7.2: `card.background_color` is
/// `defaults.surface_color` where unstated) with its own line, radius and
/// padding, and its shadows: Kirigami's faint halo ([`CARD_SHADOW`], K13) in
/// front of the card's fill darker, one row below it (K14).
fn card(c: &SchemeColors, roles: &ColorRoles) -> CardWidget {
    let container = RuleBuilder::new(PartStyle::default())
        // `card.background_color`: platform-facts.md (§2.26), Kirigami's `Card` in the View set's
        // `Kirigami.Theme.backgroundColor` (templates/AbstractCard.qml:92-93)
        .base(roles.card.background.or(roles.view.background).map(fill))
        .base([
            quick_line(CARD_BORDER_WIDTH, c.card_border),
            PartProp::Corners(Corners::uniform(CARD_CORNER_RADIUS)),
            PartProp::Padding(Edges::symmetric(
                CARD_PADDING_VERTICAL,
                CARD_PADDING_HORIZONTAL,
            )),
            // `card.container` focus: kde-more.md K1295 (measured, a `Kirigami.Card` with
            // `showClickFeedback`, light and dark): none: Tab and a click pass it by, and given the
            // focus by the application not one pixel changes
            PartProp::Focus(None),
        ])
        // kde-more.md K13 in front ([`CARD_SHADOW`]), then K14: the card's fill darker by 1.1 at
        // 0.6, a rectangle of the card's size and radius 1 px lower, behind the card
        // (DefaultCardBackground.qml, the inner rectangle, at kirigami v6.33.0)
        .base([shadows(&[
            CARD_SHADOW,
            layer(0.0, 1.0, 0.0, 0.0, c.card_shade),
        ])])
        // `card.container` DISABLED: kde-more.md K223: the same expressions on the Disabled Base
        // and Text, the fill and the line measured
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                fill(c.view_disabled_background),
                quick_line(CARD_BORDER_WIDTH, c.card_border_disabled),
                shadows(&[
                    CARD_SHADOW,
                    layer(0.0, 1.0, 0.0, 0.0, c.card_shade_disabled),
                ]),
            ],
        )
        .build();
    CardWidget::new(WidgetOrigin::Native, container)
}

/// The expander: KCollapsibleGroupBox, its frame (drawn where
/// `frame_enabled`, which Breeze's is not) in the default line and radius
/// (0.7.2: `expander.border`'s colour, width and radius are
/// `defaults.border`'s where unstated) with no shadow; a header of a least
/// height with its padding above and below, no hover fill; the title in the
/// UI font (0.7.2: `expander.font` is `defaults.font` where unstated); the
/// arrow before the title, of the preset's size, in Breeze's arrow colour,
/// DecorationHover under the pointer (kde.md D9), at its gap; the content
/// indented.
fn expander(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    direction: Direction,
) -> ExpanderWidget {
    // `expander.border.line_width`: kde.md U27: the default width
    let line = |color| PartProp::Stroke(Stroke::uniform(layout.border_width, color));
    // `expander.border.color`: kde.md U1: the default line, drawn only where `frame_enabled`,
    // which Breeze's is not (kcollapsiblegroupbox.cpp:153-182 at kwidgetsaddons v6.30.0)
    let container = RuleBuilder::new(PartStyle::default())
        .base(roles.window.border.map(line))
        // `expander.border.corner_radius`: platform-facts.md (§2.27), `Frame_FrameRadius` 5
        .base([
            corners(layout),
            // `expander.border.shadow_enabled`: platform-facts.md (§2.27): no shadow
            PartProp::Shadows(None),
            // `expander.container` fill: none: kde.md U90: the arrow and the title only
            PartProp::Fill(Paint::None),
        ])
        .build();
    // `hover_background`: platform-facts.md (§2.27), no fill under the pointer or pressed:
    // KCollapsibleGroupBox paints the arrow and the title only, sets State_MouseOver alone and
    // never State_Sunken (kcollapsiblegroupbox.cpp:153-182 at kwidgetsaddons v6.30.0), stated
    // for `HOVER` and `PRESSED` (spec §2, `from_state`).
    // `expander.header_height`: kde.md D24: the title's line and 2 above and below, at least 20
    // (22 at the default font, kde-more.md K201)
    let header_height = EXPANDER_HEADER_MIN_HEIGHT
        .max(typography.body.line_height + 2.0 * EXPANDER_HEADER_PADDING_VERTICAL);
    let header = RuleBuilder::new(PartStyle::default())
        .base([
            // `expander.header` fill: none: kde.md D23, U90: the arrow and the title only
            PartProp::Fill(Paint::None),
            PartProp::MinSize([None, Some(header_height)]),
            PartProp::Padding(physical_edges(
                Edges::new(
                    EXPANDER_HEADER_PADDING_VERTICAL,
                    EXPANDER_HEADER_PADDING_TRAILING,
                    EXPANDER_HEADER_PADDING_VERTICAL,
                    EXPANDER_HEADER_PADDING_LEADING,
                ),
                direction,
            )),
            // `expander.header` focus: kde-more.md K201 (measured, design run 8): a line under the
            // title in `focusColor`, the View set's DecorationFocus, at once both ways, no ring;
            // a `KCollapsibleGroupBox` takes the focus by Tab alone (`Qt::TabFocus`), and a
            // collapsed one clips the line away (kcollapsiblegroupbox.cpp `KCollapsibleGroupBox`,
            // `paintEvent` at kwidgetsaddons v6.33.0; breezestyle.cpp `drawCheckBoxLabelControl`
            // at breeze v6.8.4; `kde-measure/design-run-8/` `m4_expander.py`); it is drawn for the
            // focus itself, not by the frame of K949 and K961, and no row reads it after a press or
            // after its window was made active again, so neither is stated
            PartProp::Focus(Some(Arc::new(FocusIndicator::new(
                FocusKind::Underline,
                Stroke::uniform(EXPANDER_FOCUS_LINE_WIDTH, c.accent),
                Stroke::None,
                EXPANDER_FOCUS_LINE_OFFSET,
                None,
                Some(FocusTrigger::KeyboardOnly),
            )))),
        ])
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [fill(EXPANDER_HEADER_HOVER_BACKGROUND)],
        )
        .build();
    let arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(EXPANDER_ARROW_SIZE),
            IconProp::Color(c.arrow),
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
        ])
        // kde.md D9: under the pointer `hoverColor` (breezestyle.cpp:4420-4421 at breeze v6.8.2).
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            [IconProp::Color(c.decoration_hover)],
        )
        // `expander.arrow` DISABLED: kde-more.md K223 (measured): arrowColor() from the Disabled
        // group, the same under the pointer (breezehelper.cpp `arrowColor` at breeze v6.8.4)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.arrow_disabled)],
        )
        .build();
    // Hovered and pressed, the title as at rest: it is CE_CheckBoxLabel
    // (kcollapsiblegroupbox.cpp:178-180), which Breeze letters `QPalette::WindowText` in every
    // state (breezestyle.cpp:5736 at breeze f0b1d75), disabled the Disabled group's (kde-more.md
    // K223, measured).
    let title = label(&typography.body, None);
    let (selectors, color) = rest_color_rules(&title, [WidgetState::HOVER, WidgetState::PRESSED]);
    ExpanderWidget::new(
        WidgetOrigin::Native,
        container,
        header,
        RuleBuilder::new(title)
            .rules(selectors, color)
            .rule(
                RuleSelector::on(WidgetState::DISABLED),
                [TextProp::Color(c.disabled_text)],
            )
            .build(),
        arrow,
        Some(EXPANDER_ARROW_SIDE),
        Some(EXPANDER_ARROW_GAP),
        Some(EXPANDER_CONTENT_INDENT),
        Some(EXPANDER_FRAME_ENABLED),
    )
}

/// `QTreeView` in Breeze (kde-more.md K1304 to K1310): a column of 20 for each
/// level, the arrow in its middle, in Breeze's arrow colour on the view, in
/// DecorationHover with the pointer on the column; the branch lines; the
/// column takes the press, and the row's highlight begins after it; the rows
/// slide, whatever the factor but 0.
fn tree(c: &SchemeColors, motion: KdeMotion) -> TreeWidget {
    let arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(TREE_ARROW_SIZE),
            IconProp::Color(c.spin_arrow),
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
        ])
        // `tree.arrow`: kde-more.md K1306 (measured): hovered #3daee9, selected as at rest; a
        // disabled view's #b5b6b7 / #555658, the same under the pointer, where a disabled row of
        // an enabled view has it as at rest
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            [IconProp::Color(c.decoration_hover)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.spin_arrow_disabled)],
        )
        .build();
    let arrow_button = RuleBuilder::new(PartStyle::default())
        .base([
            // `tree.arrow_button`: kde-more.md K1308 (measured): the column's width and the row's
            // height
            PartProp::MinSize([Some(TREE_COLUMN), None]),
            // kde-more.md K1305 (measured): the first column begins at the view's side
            PartProp::Margin(Edges::ZERO),
        ])
        .build();
    let line = |color| Some(Stroke::uniform(TREE_LINE_WIDTH, color));
    let mut tree = TreeWidget::new(WidgetOrigin::Native, arrow, arrow_button);
    tree.indent = Some(TREE_COLUMN);
    tree.arrow_gap = Some(TREE_ARROW_GAP);
    tree.arrow_icon_gap = Some(TREE_ARROW_ICON_GAP);
    // `tree.arrow_mirrored`: kde-more.md K1310 (measured)
    tree.arrow_mirrored = Some(true);
    // `tree.toggles_at_press`: kde-more.md K1304, K1308 (measured)
    tree.toggles_at_press = Some(true);
    // `tree.highlight_after_arrow`: kde-more.md K1305 (measured)
    tree.highlight_after_arrow = Some(true);
    tree.branch_line = line(c.tree_line);
    tree.branch_line_disabled = line(c.tree_line_disabled);
    tree.branch_line_arrow_room = Some(TREE_LINE_ARROW_ROOM);
    tree.rows_transition = Some(transition(
        TREE_ROWS_SLIDE,
        match motion.motion {
            Motion::Collapsed => Motion::Collapsed,
            Motion::Scaled(_) => Motion::Scaled(1.0),
        },
    ));
    tree
}

/// QGroupBox in Breeze: the frame filled with the menu's fill (Window mixed 30 % towards Base) in
/// the frame's line, the default corners, no shadow, and no hover or focus look (kde-more.md K112:
/// breezestyle.cpp `drawFrameGroupBoxPrimitive`; breezehelper.cpp `frameBackgroundColor`,
/// `frameOutlineColor`, `renderFrame` at breeze v6.8.4); the title centred in the general font at
/// its weight, the palette's Text (K113), and the content 7 inside the line (K114); disabled, each
/// colour from the Disabled group (K222). A checkable box's check box (K113) has no part; Breeze's
/// flat box and Qt Quick's `GroupBox` (K115) are not taken, as Qt Widgets comes first.
fn group_box(c: &SchemeColors, typography: &Typography, layout: &LayoutMetrics) -> GroupBoxWidget {
    let container = RuleBuilder::new(PartStyle::default())
        // `group_box.container`: kde-more.md K112: the menu's fill in a 1 px line of
        // `frameOutlineColor`, corners 5, no shadow (breezestyle.cpp `drawFrameGroupBoxPrimitive`;
        // breezehelper.cpp `frameBackgroundColor`, `frameOutlineColor`, `renderFrame` at breeze
        // v6.8.4); probe FP: the pen 1 on a path of radius 4.5, [`FRAME_PATH_INSET`] inside the
        // frame ([`FRAME_RADIUS`])
        .base([
            fill(c.menu_background),
            outline(layout, c.window_border),
            PartProp::StrokeInset(FRAME_PATH_INSET),
            PartProp::Corners(Corners::uniform(FRAME_RADIUS)),
            PartProp::Shadows(None),
            PartProp::Padding(Edges::all(GROUP_BOX_PADDING)),
        ])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `group_box.container` DISABLED: kde-more.md K222 (measured): both mixes from the
            // Disabled group (breezehelper.cpp `frameBackgroundColor`, `frameOutlineColor` at
            // breeze v6.8.4)
            [
                fill(c.group_box_disabled),
                outline(layout, c.disabled_frame),
            ],
        )
        .build();
    // `group_box.title`: kde-more.md K113: the palette's Text, `SH_GroupBox_TextLabelColor`, which
    // `QGroupBox` hands the style (qgroupbox.cpp `QGroupBox::initStyleOption`, qcommonstyle.cpp
    // `styleHint` at qtbase v6.12.1; breezestyle.cpp `drawGroupBoxComplexControl` at breeze
    // v6.8.4); DISABLED the Disabled group's, kde-more.md K222 (measured)
    let title = RuleBuilder::new(label(&typography.body, Some(c.view_foreground)))
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.view_disabled_foreground)],
        )
        .build();
    GroupBoxWidget::new(
        WidgetOrigin::Native,
        container,
        title,
        Some(GROUP_BOX_TITLE_ALIGN),
        Some(GROUP_BOX_TITLE_PADDING),
    )
}

/// `KDatePicker`'s month view (kde-more.md K133, K187): the days of rest in `holiday`, Qt's dark
/// red ([`CALENDAR_HOLIDAY`]) or a palette's `error`, none where the context asks for high
/// contrast without a palette; the
/// month and the year in the general font's whole point size one point larger
/// ([`CALENDAR_TITLE_EXTRA_PT`]), in WindowText at the font's weight, laid as every text style at
/// its text line in `face`, the general font's; a row the general font's ascent and descent
/// ([`qt_metrics`]) and [`CALENDAR_CELL_EXTRA_HEIGHT`], rounded; a cell
/// [`CALENDAR_CELL_EXTRA_WIDTH`] wider than the widest weekday name; the chosen and the hovered
/// day's fill [`CALENDAR_HIGHLIGHT_MARGIN`] inside the cell, its size made whole; the year's entry
/// a bare field in a raised frame (K241); the date field's popup a menu's panel (K859).
fn calendar(
    c: &SchemeColors,
    typography: &Typography,
    layout: &LayoutMetrics,
    face: &Face,
    units: FontUnits,
    holiday: Option<Color>,
    motion: KdeMotion,
) -> CalendarWidget {
    let body = &typography.body;
    // kdatepicker.cpp `initWidget` at kwidgetsaddons v6.33.0: the general font's `pointSize()`,
    // else `QFontInfo::pointSize()` for a font set in pixels, both whole numbers (`qRound`)
    let points = body.defined_size.map(|size| match size {
        FontSize::Pt(points) => points.round(),
        FontSize::Px(pixels) => (pixels * 72.0 / units.dpi).round(),
    });
    let title = points.map_or_else(TextStyle::default, |points| {
        let size = FontSize::Pt(points + CALENDAR_TITLE_EXTRA_PT);
        let px = font_px(size, units);
        let mut title = label(body, Some(c.window_foreground));
        title.size_px = px;
        title.defined_size = Some(size);
        title.line_height = text_line_px(face, px);
        title.centre_baseline = Some(centre_baseline_px(face, px));
        title.line_gap = Some(line_gap_px(face, px));
        title
    });
    let QtMetrics {
        ascent, descent, ..
    } = qt_metrics(face, body.size_px);
    let cell_min_height = ((ascent + descent) / 64.0 + CALENDAR_CELL_EXTRA_HEIGHT).round() as f32;
    let mut calendar = CalendarWidget::new(
        WidgetOrigin::Native,
        holiday,
        title,
        Some(cell_min_height),
        Some(CALENDAR_CELL_EXTRA_WIDTH),
        Some(CALENDAR_HIGHLIGHT_MARGIN),
    );
    calendar.cell_height_from_font = true;
    // `calendar.refused_day_fill`: kde-more.md K236 (measured): a day outside the date range is
    // painted on the Disabled Base as the chosen day is on the Highlight, its text as it was
    // (kdatetable.cpp `KDateTable::paintCell` at kwidgetsaddons v6.33.0)
    calendar.refused_day_fill = Some(c.view_disabled_background);
    calendar.refused_day_hover_fill = Some(c.refused_day_hover);
    // `calendar.year_popup`: kde-more.md K241 (measured): the field alone, Base, in a raised box of
    // square corners, no shadow (kpopupframe.cpp, kdatepicker.cpp `selectYearClicked` at
    // kwidgetsaddons v6.33.0; breezeshadowhelper.cpp `acceptWidget` at breeze v6.8.4)
    for prop in [
        fill(c.view_background),
        PartProp::Stroke(Stroke::None),
        PartProp::Corners(Corners::NONE),
        PartProp::Shadows(None),
        PartProp::Padding(CALENDAR_YEAR_PADDING),
    ] {
        calendar.year_popup.apply(&prop);
    }
    // `calendar.year_bevel` colours: kde-more.md K241 (measured): the palette's Light, Mid and
    // Dark, Mid the table grid's
    let [line_width, mid_width] = CALENDAR_YEAR_BEVEL_WIDTHS;
    calendar.year_bevel = Some(BevelFrame::new(
        c.window_light,
        c.list_grid,
        c.window_dark,
        line_width,
        mid_width,
    ));
    calendar.year_field_chars = Some(CALENDAR_YEAR_FIELD_CHARS);
    // `calendar.popup`: kde-more.md K859 (measured, probe Q38, a `KDateComboBox`'s popup by
    // `showPopup()`, offscreen, light and dark, scales 1, 1.25, 1.5 and 2): a `KDatePickerPopup`, a
    // `QMenu`, drawn as Breeze's menu panel, its four 8 x 8 device corners ARGB-equal to a plain
    // `QMenu`'s in 16 of 16 cases (line #c6c8c9 / #4c4e51, fill #f4f5f5 / #1c1f22), the picker 4
    // from the panel's outer edge (`PM_MenuHMargin`, `PM_MenuVMargin` 4); K860: square without
    // compositing, as a menu's; K878 (measured, probe Q39): the date table 4 logical px from the
    // popup's left and right edges, the line 1 and 3 of the popup's fill, the padding 3 inside
    // the line. Its shadow and fade: the menu's (`MENU_SHADOW`, `POPUP_TRANSITION`), K859's popup
    // being a `QMenu` with a plain `QMenu`'s window flags (translucent, no system background, no
    // mask), so Breeze's and KWin's menu rules reach it; not read under KWin
    for prop in menu_panel_frame(c, layout)
        .into_iter()
        .chain([shadows(&MENU_SHADOW), fade(POPUP_TRANSITION, motion)])
    {
        calendar.popup.apply(&prop);
    }
    // `calendar.popup_date_actions`: kde-more.md K859 (measured, probe Q38): below the picker a 5
    // high separator and nine `QAction`s 29 high, Next Year, Next Month, Next Week, Tomorrow,
    // Today, Yesterday, Last Week, Last Month, Last Year (`out_q38_pop_date_*`'s action list), as
    // wide as the picker: a menu's separator (`MENU_SEPARATOR_MARGIN` round its line of 1) and
    // its rows (`MENU_ROW_MIN_HEIGHT`)
    calendar.popup_date_actions = Some(true);
    // `calendar.interaction`: kde-more.md K235 (measured: the day table's arrows, both
    // directions), K272, K330 (measured: the navigation buttons take no focus from a press, the
    // table takes it at the release), K925 (measured: Minus, Plus, N and Return, the page keys,
    // Home and End nothing), K927 (measured: the month's menu over its button), K945 to K947
    // (measured, probe Q42: the menu at the screen's bottom, right to left and at 2, the current
    // month its active item, the open menu's keys)
    calendar.interaction = Some(CalendarInteraction::KDatePicker);
    // `calendar.table_placement`: kde-more.md K269 (1), K334 (1), K356, K357 (measured: at 1 and
    // above the names' ground and line paint device column j where j + 0.5 <= s × E, E = x0 + S +
    // c − 0.5, at scales 1, 1.25, 1.5, 2 and 3), K383 to K387 (measured: below 1 each names' cell
    // an aliased drawRect under the scale's transform, the last column floor(fma(s, c − 1, s × (x0
    // + S))), at 0.9 to 0.5), K424, K425 (the line under the names below 0.5), K484 to K487
    // (measured: 7 rows of H / 7)
    calendar.table_placement = Some(DateTablePlacement::KDateTable);
    calendar
}

/// Rich text in a Qt Widgets text view (`QTextBrowser` with Markdown, kde-more.md K192, K743 to
/// K746, measured): inline code in the fixed font on the view's own background, no fill and no
/// frame; a bullet a filled disc in the view's text colour; a number in the body font, its column
/// aligned at its end; a block quote indented 40 from both sides, no line and no fill, its text
/// the view's, regular and upright. Right to left, nested lists and quotes are not measured.
fn rich_text(
    c: &SchemeColors,
    typography: &Typography,
    bold_face: &Face,
    units: FontUnits,
) -> RichTextWidget {
    let mut code = PartStyle::default();
    let mut bullet = PartStyle::default();
    let mut quote = PartStyle::default();
    // `rich_text.code`: kde-more.md K192, K746 (measured): no fill, no frame; every pixel of the
    // code's box with a one-colour neighbourhood is the view's Base, light and dark, scales 1 and 2;
    // no padding at its sides: the fragment's cursor runs from 41 to 72, its text's advance 31.25,
    // its first ink at 41
    for prop in [
        PartProp::Fill(Paint::None),
        PartProp::Stroke(Stroke::None),
        PartProp::PaddingSides(Edges::ZERO, EdgeFlags::LEFT | EdgeFlags::RIGHT),
    ] {
        code.apply(&prop);
    }
    // `rich_text.bullet`: kde-more.md K743 (measured): the disc's core pixels the palette's Text,
    // #232629 light and #fcfcfc dark
    for prop in [
        fill(c.view_foreground),
        PartProp::MinSize([Some(RICH_TEXT_BULLET_SIZE), Some(RICH_TEXT_BULLET_SIZE)]),
        PartProp::Corners(Corners::pill()),
    ] {
        bullet.apply(&prop);
    }
    // `rich_text.quote`: kde-more.md K745 (measured): the left and right margin 40, no line and no
    // fill, the margins' pixels Base; no padding: the block format read holds margins alone, the
    // quote's text stands at logical 44, the margin 40 and the document's own 4 (a list item's
    // text stands there too), and its block rect is one text line high (L(4, 100, 308, 18))
    for prop in [
        PartProp::Fill(Paint::None),
        PartProp::Stroke(Stroke::None),
        PartProp::MarginSides(
            Edges::new(0.0, RICH_TEXT_QUOTE_INDENT, 0.0, RICH_TEXT_QUOTE_INDENT),
            EdgeFlags::LEFT | EdgeFlags::RIGHT,
        ),
        PartProp::Padding(Edges::ZERO),
    ] {
        quote.apply(&prop);
    }
    let mut rich_text = RichTextWidget::new(
        WidgetOrigin::Native,
        code,
        // `rich_text.code_label`: kde-more.md K192, K746 (measured): the system's fixed font, Hack
        // 10, in Text
        label(&typography.monospace, Some(c.view_foreground)),
        bullet,
        // `rich_text.number`: kde-more.md K744 (measured): the item's font in Text
        label(&typography.body, Some(c.view_foreground)),
        quote,
        // `rich_text.quote_label`: kde-more.md K745 (measured): Noto Sans 10, regular, not italic,
        // in Text
        label(&typography.body, Some(c.view_foreground)),
    );
    rich_text.number_align = Some(RICH_TEXT_NUMBER_ALIGN);
    rich_text.list_indent = Some(RICH_TEXT_LIST_INDENT);
    rich_text.bullet_gap = Some(RICH_TEXT_BULLET_GAP);
    // `rich_text.layout`: kde-more.md K792 to K796 (measured, probe Q35, a `QTextBrowser` with
    // Markdown lists and quotes, Noto Sans 8 to 24 pt and Cantarell 8, light and dark, scales 1 and
    // 2): the markers end one space's whole advance before the item's text, the numbers
    // right-aligned there; the bullet a third of the font height (K173); a block in its
    // text's direction, a right-to-left number one space after the line's end; each level 40 more
    rich_text.layout = Some(RichTextLayout::QTextDocument);
    // `rich_text.block_spacing`: kde-more.md K797, K798 (measured, probe Q36, the same browser,
    // Noto Sans 8 to 24 pt, light and dark, scales 1 and 2): one block margin between any two line
    // boxes, floor(pixel size / 2) at 7 of 7 sizes, so the body font's (6 at Noto Sans 10)
    rich_text.block_spacing =
        Some(RichTextLayout::QTextDocument.block_spacing(typography.body.size_px));
    // `rich_text.headings`: kde-more.md K834 (measured, probe Q37, the body font Noto Sans 10 pt):
    // h1 to h6 at 20, 15, 12, 10, 8 and 7 pt, all weight 700, their lines 37, 28, 22, 18, 15 and
    // 13, the bold face's text line at each size (K173). Read at a body font of 10 pt alone, so
    // stated only there: at another body size the levels' sizes were not measured
    if typography.body.defined_size == Some(FontSize::Pt(RICH_TEXT_HEADINGS_BODY_POINTS)) {
        rich_text.headings = RICH_TEXT_HEADING_POINTS.map(|points| {
            text_scale_entry(
                FontSize::Pt(points),
                RICH_TEXT_HEADING_WEIGHT,
                bold_face,
                units,
            )
        });
    }
    // `rich_text.rule`: kde-more.md K835 (measured, probe Q37, light and dark, scales 1 and 2): a
    // block one line high with no margins, its 1 logical px line in Text (#232629 / #fcfcfc)
    // across the text's width on the block's middle row: logical 36.5 to 37.5 of a block from 28
    // to 46 at scale 2, the row 37 to 38 at 1
    for prop in [
        fill(c.view_foreground),
        PartProp::MinSize([None, Some(RICH_TEXT_RULE_WIDTH)]),
        PartProp::MaxSize([None, Some(RICH_TEXT_RULE_WIDTH)]),
        PartProp::Margin(Edges::ZERO),
    ] {
        rich_text.rule.apply(&prop);
    }
    // `rich_text.table`, `rich_text.table_cell`, `rich_text.table_header`: kde-more.md K836
    // (measured, probe Q37, a Markdown table of two columns and a header row, light and dark):
    // `QTextTable` border 1, cellPadding 4, cellSpacing 0, collapsed; the bottom and right outer
    // lines #808080, no top or left outer line; the lines between rows and columns #c0c0c0; the
    // same fixed greys in dark; the header cells bold; K1299 (measured, light and dark): in the
    // palette's Text, as the body, with no ground of their own
    rich_text.table.apply(&PartProp::Stroke(Stroke::sides(
        StrokeSide::default(),
        StrokeSide {
            width: RICH_TEXT_TABLE_LINE_WIDTH,
            paint: Paint::Solid(RICH_TEXT_TABLE_LINE),
        },
        StrokeSide {
            width: RICH_TEXT_TABLE_LINE_WIDTH,
            paint: Paint::Solid(RICH_TEXT_TABLE_LINE),
        },
        StrokeSide::default(),
        StrokeAlign::Inside,
    )));
    for prop in [
        PartProp::Padding(Edges::all(RICH_TEXT_TABLE_CELL_PADDING)),
        PartProp::Stroke(Stroke::sides(
            StrokeSide::default(),
            StrokeSide {
                width: RICH_TEXT_TABLE_LINE_WIDTH,
                paint: Paint::Solid(RICH_TEXT_TABLE_CELL_LINE),
            },
            StrokeSide {
                width: RICH_TEXT_TABLE_LINE_WIDTH,
                paint: Paint::Solid(RICH_TEXT_TABLE_CELL_LINE),
            },
            StrokeSide::default(),
            StrokeAlign::Inside,
        )),
    ] {
        rich_text.table_cell.apply(&prop);
    }
    for prop in [
        TextProp::Color(c.view_foreground),
        TextProp::Weight(RICH_TEXT_TABLE_HEADER_WEIGHT),
    ] {
        rich_text.table_header.apply(&prop);
    }
    // `rich_text.link`: kde-more.md K837 (measured, probe Q37, scales 1 and 2, light and dark): a
    // link in the palette's Link (#2980b9 light), not underlined, no line drawn
    for prop in [
        TextProp::Color(c.link),
        TextProp::Decoration(TextDecoration {
            kind: DecorationKind::None,
            color: None,
            thickness: None,
        }),
    ] {
        rich_text.link.apply(&prop);
    }
    // `rich_text.task_box`: kde-more.md K838 (measured, probe Q37; amended 2026-12-25): four lines
    // in Text (#232629 / #fcfcfc), not joined, one device px each, centred on the edges of a box
    // 12 x 12 whose right line's centre is 3 before the text; the ring's #919394 / #88898a is that
    // line spread over two pixels at half strength
    for prop in [
        PartProp::Stroke(Stroke::uniform_aligned(
            RICH_TEXT_TASK_BOX_LINE_WIDTH,
            c.view_foreground,
            StrokeAlign::Center,
        )),
        PartProp::MinSize([Some(RICH_TEXT_TASK_BOX_SIZE), Some(RICH_TEXT_TASK_BOX_SIZE)]),
        PartProp::MaxSize([Some(RICH_TEXT_TASK_BOX_SIZE), Some(RICH_TEXT_TASK_BOX_SIZE)]),
        PartProp::MarginSides(
            Edges::new(0.0, RICH_TEXT_TASK_BOX_GAP, 0.0, 0.0),
            EdgeFlags::RIGHT,
        ),
    ] {
        rich_text.task_box.apply(&prop);
    }
    rich_text
}

/// The status colour of `kind`: ForegroundNegative, ForegroundNeutral, ForegroundPositive and
/// ForegroundActive (kde-more.md K117).
fn status_color(c: &SchemeColors, kind: StatusKind) -> Color {
    match kind {
        StatusKind::Error => c.error,
        StatusKind::Warning => c.warning,
        StatusKind::Success => c.success,
        StatusKind::Information => c.info,
    }
}

/// The fill of a badge of `kind`: its status colour mixed [`STATUS_FILL_ALPHA`] into the window's
/// background, opaque, a plain colour and not a layer at an opacity (kde-more.md K123, K536:
/// Badge.qml's `tintWithAlpha`, measured round(0.2 S + 0.8 B)).
fn status_fill(c: &SchemeColors, kind: StatusKind) -> Color {
    over(
        translucent(status_color(c, kind), STATUS_FILL_ALPHA),
        c.window_background,
    )
}

/// The status colour of `kind` in the Disabled group and a disabled message's and badge's fill, its
/// fifth over the Disabled Window ([`status_fill`]), both in Qt's 16 bits: from the colours
/// `as_read`, before a background window's effects, which the Disabled group does not take.
fn status_disabled(as_read: &SchemeColors, kind: StatusKind) -> [[u16; 4]; 2] {
    let (window, fx) = (as_read.window_background, &as_read.disabled_effects);
    let status = status_color(as_read, kind);
    let line = held(disabled_q(status, window, KdeRoleKind::Foreground, fx));
    let ground = held(disabled_q(window, window, KdeRoleKind::Background, fx));
    [
        line,
        tint_stored_wide(ground, line, f64::from(STATUS_FILL_ALPHA)),
    ]
}

/// A message's fill: Kirigami's inner rectangle in `ground`, then the status colour `line` over it
/// at the item's opacity [`STATUS_FILL_ALPHA`], both as Qt holds them, as Qt's raster lays a
/// colour at a painter opacity ([`raster_over`]: the opacity folded into the alpha as ⌊256 · o⌋,
/// not the colour's alpha 0.2; kde-more.md K117, K223; probe H4 (b), K462, the eight disabled
/// and the eight enabled fills of the disabled sweep exact). `None` where the raster lays none.
fn message_fill(ground: [f32; 4], line: [f32; 4]) -> Option<Color> {
    raster_over(ground, line, STATUS_FILL_ALPHA).map(eight_bit)
}

/// The fill and the line of a disabled message or badge of `kind` ([`status_disabled`]); a
/// message's fill, `layered`, the line's colour at [`STATUS_FILL_ALPHA`] laid over the Disabled
/// Window ([`message_fill`]), no fill where the raster lays none.
fn status_disabled_look(
    as_read: &SchemeColors,
    layout: &LayoutMetrics,
    kind: StatusKind,
    layered: bool,
) -> impl Iterator<Item = PartProp> {
    let read = |stored: [u16; 4]| stored.map(|channel| f32::from(channel) / f32::from(u16::MAX));
    let [line, ground] = status_disabled(as_read, kind).map(read);
    let fill_colour = if layered {
        let (window, fx) = (as_read.window_background, &as_read.disabled_effects);
        message_fill(
            disabled_q(window, window, KdeRoleKind::Background, fx),
            line,
        )
    } else {
        Some(eight_bit(ground))
    };
    // `message.container` and `badge.container` DISABLED: kde-more.md K223 (measured): the 1 px
    // line of the enabled part in the status role of [Colors:Window] under
    // `[ColorEffects:Disabled]`, round that colour at 0.2 over the Disabled Window, in Qt's 16 bits:
    // 8-bit arithmetic gives #d6e1dd for success's fill in light; the badge's measured pixels. The
    // message lays the line's colour over the Disabled Window at the item's opacity 0.2 through
    // Qt's raster, the message's measured pixels (K462) (controls/InlineMessage.qml,
    // controls/Badge.qml at kirigami v6.33.0; BreezeLight.colors at breeze v6.8.4)
    fill_colour
        .map(fill)
        .into_iter()
        .chain([quick_line(layout.border_width, eight_bit(line))])
}

/// The four status kinds, in the order the rules state them.
const STATUS_KINDS: [StatusKind; 4] = [
    StatusKind::Error,
    StatusKind::Warning,
    StatusKind::Success,
    StatusKind::Information,
];

/// Kirigami's `InlineMessage`: per kind a 1 px line in the status colour round its fifth over the
/// window, the default corners, padding 4 above and below and 8 at the sides (kde-more.md K117,
/// K118: controls/InlineMessage.qml, templates/InlineMessage.qml at kirigami v6.33.0); the text
/// WindowText in every kind, the icon 22 px in its own colours, 8 from the text (K118). Not stated
/// yet: the inner rectangle's corners, 3 where a line inside corners 5 leaves 4 (K220,
/// `fill_corners`). Not in the model: the look as a page's header or footer (no corners, one line);
/// the 200 ms opening.
fn message(
    c: &SchemeColors,
    as_read: &SchemeColors,
    typography: &Typography,
    layout: &LayoutMetrics,
) -> MessageWidget {
    let container = STATUS_KINDS
        .into_iter()
        .fold(
            RuleBuilder::new(PartStyle::default())
                // `message.container` corners: kde-more.md K117: 5 outside
                // (controls/InlineMessage.qml at kirigami v6.33.0)
                .base([corners(layout), PartProp::Padding(MESSAGE_PADDING)]),
            |builder, kind| {
                builder
                    .rule(
                        RuleSelector::on(WidgetState::NONE).matcher(Some(kind)),
                        // `message.container`: kde-more.md K117: the status colour's 1 px line
                        // round the status colour at the opacity 0.2 over the window
                        // (controls/InlineMessage.qml at kirigami v6.33.0); the fill laid as Qt's
                        // raster lays it (K223's run, `disabled-sweep/out_m3_{light,dark}_x1.txt`:
                        // light Error #eaced2, dark Information #263f4c, dark Success #223f31)
                        message_fill(rgba(c.window_background), rgba(status_color(c, kind)))
                            .map(fill)
                            .into_iter()
                            .chain([quick_line(layout.border_width, status_color(c, kind))]),
                    )
                    .rule(
                        RuleSelector::on(WidgetState::DISABLED).matcher(Some(kind)),
                        status_disabled_look(as_read, layout, kind, true),
                    )
            },
        )
        .build();
    let label = RuleBuilder::new(label(&typography.body, Some(c.window_foreground)))
        // `message.label` DISABLED: kde-more.md K223 (measured): the Disabled WindowText
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.disabled_text)],
        )
        .build();
    let icon = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(MESSAGE_ICON_SIZE),
            IconProp::RenderingMode(IconRenderingMode::Multicolor),
        ])
        // `message.icon` DISABLED: kde-more.md K224 (measured): the kind's own picture in its greys,
        // with no colour stated, which would paint over the emblem's white glyph; Kirigami's shader
        // greys it by the weights of K244, a few steps away (limits.md)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                IconProp::Opacity(DISABLED_ICON_OPACITY),
                IconProp::RenderingMode(IconRenderingMode::Grayscale),
            ],
        )
        .build();
    let mut message = MessageWidget::new(
        WidgetOrigin::Native,
        container,
        label,
        icon,
        Some(MESSAGE_ICON_TEXT_GAP),
    );
    message.fill_corners = Some(Corners::uniform(MESSAGE_FILL_RADIUS));
    message.icon_centred_up_to = Some(MESSAGE_ICON_CENTRED_UP_TO);
    // `message.label_align`: kde-more.md K331 (measured): in a box 400 wide the text "Text" starts
    // 8 after the icon
    message.label_align = Some(TitleAlign::Start);
    message
}

/// Kirigami's `Chip` as a tag with no icon and no remove button: the window's fill in Kirigami's
/// line of the Window set, the default corners; hovered, the line DecorationHover, the fill
/// unchanged; checked, Highlight at 0.2 in Highlight at 0.9; pressed, 0.3 in 0.7, after the checked
/// rule as the source tests `down` before `checked`; no look of its own for focus; disabled, the
/// same expressions on the Disabled group's colours (K223); the text WindowText in the general font
/// always (kde-more.md K122: controls/private/DefaultChipBackground.qml, controls/Chip.qml at
/// kirigami v6.33.0). The fills and lines are translucent, as the source draws them over what lies
/// behind.
fn tag(c: &SchemeColors, typography: &Typography, layout: &LayoutMetrics) -> TagWidget {
    // `tag.container` stroke: kde-more.md K122, K216: 1 px, the fill beside it
    // (controls/private/DefaultChipBackground.qml at kirigami v6.33.0)
    let line = |color| quick_line(layout.border_width, color);
    let highlight = |color: Color, [fill_alpha, line_alpha]: [f32; 2]| {
        // `tag.container` in a checked or pressed tag: kde-more.md K122: Highlight at the state's
        // fill and line alphas (controls/private/DefaultChipBackground.qml at kirigami v6.33.0),
        // as Qt's raster lays them ([`raster_fill`]): the probes drew Qt Quick on its software
        // scene graph, which paints through QPainter's raster (K122's, K223's readings)
        [
            fill(raster_fill(rgba(color), fill_alpha)),
            line(raster_fill(rgba(color), line_alpha)),
        ]
    };
    let container = RuleBuilder::new(PartStyle::default())
        // `tag.container`: kde-more.md K122: BackgroundNormal in a 1 px line of Kirigami's
        // interpolation of the Window set, corners 5 (controls/private/DefaultChipBackground.qml
        // at kirigami v6.33.0)
        .base([
            fill(c.window_background),
            line(c.popover_border),
            corners(layout),
            PartProp::Padding(TAG_PADDING),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER),
            // `tag.container` hovered: kde-more.md K122: the line in DecorationHover, the fill
            // unchanged (controls/private/DefaultChipBackground.qml at kirigami v6.33.0)
            [line(c.window_decoration_hover)],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            highlight(c.selection_background, TAG_CHECKED_ALPHA),
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED),
            highlight(c.selection_background, TAG_PRESSED_ALPHA),
        )
        // `tag.container` DISABLED: kde-more.md K223 (measured): the same on the Disabled Window,
        // WindowText, DecorationHover and Highlight
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(c.disabled_highlight), line(c.segment_disabled_frame)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::HOVER),
            [line(c.window_decoration_hover_disabled)],
        )
        // `tag.container` DISABLED | CHECKED: kde-more.md K223 (measured): the Disabled Highlight
        // at the checked tag's alphas, as Qt's raster lays it ([`raster_fill`])
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::CHECKED),
            [
                fill(c.tag_disabled_checked),
                line(c.tag_disabled_checked_frame),
            ],
        )
        .build();
    let text = label(&typography.body, Some(c.window_foreground));
    let (selectors, color) = rest_color_rules(
        &text,
        [
            WidgetState::HOVER,
            WidgetState::CHECKED,
            WidgetState::PRESSED,
        ],
    );
    let mut tag = TagWidget::new(
        WidgetOrigin::Native,
        container,
        RuleBuilder::new(text)
            .rules(selectors, color)
            .rule(
                RuleSelector::on(WidgetState::DISABLED),
                [TextProp::Color(c.disabled_text)],
            )
            .build(),
    );
    tag.remove_gap = Some(TAG_REMOVE_GAP);
    tag
}

/// Kirigami's `Badge`: a pill (radius half the height, for one line) in the message's line and fill
/// of its kind, padding 3 and 7 inside the line; the smallest readable font, bold, WindowText moved
/// 0.17 towards the fill (kde-more.md K123: controls/Badge.qml, templates/Badge.qml at kirigami
/// v6.33.0), centred by `bold_face`, the bold face of the UI font the caption is drawn in (K188).
/// Under a palette a text so moved that is not readable on the fill gives way to another
/// ([`Palette::text_on`]).
/// Not in the model: corners 5 for a badge of more lines, and a badge never narrower than high.
fn badge(
    c: &SchemeColors,
    as_read: &SchemeColors,
    palette: Option<&Palette>,
    typography: &Typography,
    layout: &LayoutMetrics,
    bold_face: &Face,
) -> BadgeWidget {
    let container = STATUS_KINDS
        .into_iter()
        .fold(
            RuleBuilder::new(PartStyle::default()).base([
                PartProp::Corners(Corners::pill()),
                PartProp::Padding(BADGE_PADDING),
            ]),
            |builder, kind| {
                builder
                    .rule(
                        RuleSelector::on(WidgetState::NONE).matcher(Some(kind)),
                        // `badge.container`: kde-more.md K123: the message's 1 px line and fill of
                        // its kind (controls/Badge.qml at kirigami v6.33.0)
                        [
                            fill(status_fill(c, kind)),
                            quick_line(layout.border_width, status_color(c, kind)),
                        ],
                    )
                    .rule(
                        RuleSelector::on(WidgetState::DISABLED).matcher(Some(kind)),
                        status_disabled_look(as_read, layout, kind, false),
                    )
            },
        )
        .build();
    let mut text = typography
        .caption
        .as_ref()
        .map_or_else(TextStyle::default, |caption| label(caption, None));
    // The caption bold: the text line (kde-more.md K173, K184) and the baseline offset (K188) of
    // the bold face's ascent and descent (`bold_face`) at the caption's size, which the regular
    // face's equal at all eleven fonts K184 measured.
    text.weight = BADGE_TEXT_WEIGHT;
    text.centre_baseline = text
        .centre_baseline
        .map(|_| centre_baseline_px(bold_face, text.size_px));
    text.line_gap = text.line_gap.map(|_| line_gap_px(bold_face, text.size_px));
    if text.stated.contains(TextStated::LINE_HEIGHT) {
        text.line_height = text_line_px(bold_face, text.size_px);
    }
    text.stated |= TextStated::WEIGHT;
    let disabled_text = disabled(
        as_read.window_foreground,
        as_read.window_background,
        KdeRoleKind::Foreground,
        &as_read.disabled_effects,
    );
    let label = STATUS_KINDS
        .into_iter()
        .fold(RuleBuilder::new(text), |builder, kind| {
            let builder = match badge_text(
                c.window_foreground,
                c.window_background,
                status_color(c, kind),
            ) {
                Some(color) => builder.rule(
                    RuleSelector::on(WidgetState::NONE).matcher(Some(kind)),
                    [TextProp::Color(palette.map_or(color, |p| {
                        p.text_on(status_fill(c, kind), color)
                    }))],
                ),
                None => builder,
            };
            let [_, ground] = status_disabled(as_read, kind);
            match badge_text_on(disabled_text, ground) {
                // `badge.label` DISABLED: kde-more.md K223 (measured): the same from the Disabled
                // group, black moved towards the fill in light, white in dark
                Some(color) => builder.rule(
                    RuleSelector::on(WidgetState::DISABLED).matcher(Some(kind)),
                    [TextProp::Color(color)],
                ),
                None => builder,
            }
        })
        .build();
    let mut badge = BadgeWidget::new(WidgetOrigin::Native, container, label);
    badge.icon_text_gap = Some(BADGE_ICON_TEXT_GAP);
    badge
}

/// A badge's text colour on the window `window` for the status colour `status`: `text` moved
/// [`BADGE_TEXT_BALANCE`] towards Kirigami's `backgroundColor`, `ColorUtils.tintWithAlpha(window,
/// status, 0.2)`, as `QColor` holds it, in 16 bits, never rounded to 8 (controls/Badge.qml,
/// colorutils.cpp `tintWithAlpha` and `linearInterpolation` at kirigami v6.33.0; kde-more.md K123,
/// whose eight measured colours it gives). Where the fill and `text` are both light or both dark
/// ([`kirigami_is_light`]), the text starts from black on a light fill and white on a dark one, as
/// Badge.qml overrides the theme's text for readability. The badge's own fill is drawn in 8 bits
/// ([`status_fill`]).
fn badge_text(text: Color, window: Color, status: Color) -> Option<Color> {
    let fill = tint_stored(
        window.to_srgb8(),
        status.to_srgb8(),
        f64::from(STATUS_FILL_ALPHA),
    );
    badge_text_on(text, fill)
}

/// [`badge_text`] on the fill of the 16-bit channels `stored`.
fn badge_text_on(text: Color, stored: [u16; 4]) -> Option<Color> {
    let fill = stored.map(|channel| f32::from(channel) / f32::from(u16::MAX));
    let fill_is_light = kirigami_is_light(stored.map(to_8bit));
    let start = if fill_is_light != kirigami_is_light(text.to_srgb8()) {
        rgba(text)
    } else if fill_is_light {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        [1.0, 1.0, 1.0, 1.0]
    };
    kirigami_lerp(start, fill, BADGE_TEXT_BALANCE).map(eight_bit)
}

/// Whether Kirigami counts the colour of the 8-bit channels `[r, g, b, _]` as light:
/// `ColorUtils::brightnessForColor`, its BT.601 luma `(0.299 r + 0.587 g + 0.114 b) / 255` above
/// 0.5, in double precision on `QColor`'s `red()`, `green()` and `blue()` (colorutils.cpp at
/// kirigami v6.33.0).
fn kirigami_is_light([r, g, b, _]: [u8; 4]) -> bool {
    let luma = (0.299 * f64::from(r) + 0.587 * f64::from(g) + 0.114 * f64::from(b)) / 255.0;
    luma > 0.5
}

/// kio's `KUrlNavigator`: the bar is the text field's frame ([`field_frame`]), hovered as a whole,
/// filled with AlternateBase, at least 100 wide and 32 high (kde-more.md K125, K126: kio
/// kurlnavigator.cpp `paintEvent` at kio v6.33.0); a part has 5 at both ends, nothing at rest, and
/// hovered, focused or with its menu open the flat button's hovered look ([`button`]); its text the
/// Text role, the last part bold (K126: kurlnavigatorbutton.cpp, kurlnavigatorbuttonbase.cpp
/// `drawHoverBackground` at kio v6.33.0). The arrow between two parts is `marks.arrow` in the
/// text's colour, in a room half the bar's height. Not in the model: the paler text of a navigator
/// that is not the active one, which the application sets; the fade of a long text.
fn breadcrumb(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    bold_face: &Face,
    motion: KdeMotion,
) -> BreadcrumbWidget {
    let [min_width, min_height] = BREADCRUMB_MIN_SIZE;
    let container = RuleBuilder::new(PartStyle::default()).base([
        fill(c.list_alternate_row),
        PartProp::MinSize([Some(min_width), Some(min_height)]),
    ]);
    // kde-more.md K204 (measured, c7b): the bar's hover and focus line at once both ways, no fade:
    // `registerWidget` puts a `KUrlNavigator` in no engine but the enability one, so the line
    // edit frame its `paintEvent` draws finds no animation (breezeanimations.cpp
    // `registerWidget`, breezestyle.cpp `drawFrameLineEditPrimitive` at breeze v6.8.4;
    // kurlnavigator.cpp `paintEvent` at kio v6.33.0)
    let container = field_frame(container, c, roles, layout, motion)
        .base([fade(NO_TRANSITION, motion), PartProp::Fades(None)])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `breadcrumb.container` DISABLED: kde-more.md K223 (measured): the Disabled
            // AlternateBase in the frame's line from the Disabled group (breezestyle.cpp
            // `drawFrameLineEditPrimitive` at breeze v6.8.4)
            [
                fill(c.list_alternate_row_disabled),
                outline(layout, c.disabled_frame),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::HOVER),
            // `breadcrumb.container` DISABLED, hovered: kde-more.md K223 (measured): the line in
            // the View set's Disabled DecorationHover
            [outline(layout, c.decoration_hover_disabled)],
        )
        .build();
    let item = RuleBuilder::new(PartStyle::default())
        // `breadcrumb.item`: kde-more.md K126: at rest no fill, the flat button's corners,
        // `Frame_FrameRadius` 5 (kurlnavigatorbutton.cpp `paintEvent` at kio v6.33.0)
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            corners(layout),
            PartProp::PaddingSides(
                Edges::symmetric(0.0, BREADCRUMB_ITEM_PADDING_HORIZONTAL),
                EdgeFlags::LEFT | EdgeFlags::RIGHT,
            ),
        ])
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER),
                RuleSelector::on(WidgetState::FOCUS_VISIBLE),
                RuleSelector::on(WidgetState::OPEN),
            ],
            // `breadcrumb.item` hovered: kde-more.md K126: the flat button's hovered look:
            // alphaColor(Highlight, 0), nothing, in a Highlight pen (breezehelper.cpp:688-691,
            // :710-712 at breeze f0b1d75), as `button`'s flat rule.
            [
                fill(TOOLBAR_BUTTON_HOVER_BACKGROUND),
                outline(layout, c.selection_background),
            ],
        )
        // `breadcrumb.item` DISABLED: kde-more.md K223 (measured): nothing in any state
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [PartProp::Fill(Paint::None), PartProp::Stroke(Stroke::None)],
        )
        .build();
    let text = single_line(label(&typography.body, Some(c.view_foreground)));
    // The last part bold.
    let bold = bold_props(&text, BREADCRUMB_LAST_WEIGHT, bold_face);
    let item_label = RuleBuilder::new(text)
        .rule(RuleSelector::on(WidgetState::SELECTED), bold)
        .build();
    BreadcrumbWidget::new(
        WidgetOrigin::Native,
        container,
        item,
        item_label,
        Some(BREADCRUMB_ARROW_ROOM),
    )
}

#[cfg(test)]
mod part_tests;
#[cfg(all(test, feature = "serde"))]
mod snapshots;
#[cfg(test)]
mod tests;
